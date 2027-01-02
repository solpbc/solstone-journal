// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use solstone_core_bundles::{Ask, Disks, DriveKind, JournalKey, Room, Step, Workspace};
use solstone_core_bundles_journal::work;
use solstone_core_bundles_web::{Tools, routes_with};
use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};
use tempfile::TempDir;
use tower::ServiceExt;

pub const KEY: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub struct Plenty;

impl Room for Plenty {
    fn spare(&self) -> io::Result<i64> {
        Ok(1 << 40)
    }
}

/// Folders that are drives for as long as they're plugged in.
#[derive(Default)]
pub struct Drives {
    plugged_in: Mutex<Vec<PathBuf>>,
    /// No drive answers while this is so.
    quiet: Mutex<bool>,
    again: Condvar,
    /// What can't be read.
    pub bad: Mutex<Vec<PathBuf>>,
    /// What's mounted there calls itself this.
    pub called: Mutex<BTreeMap<PathBuf, String>>,
    /// Nothing more can be written in there.
    pub full: Mutex<Option<PathBuf>>,
    /// This much is free on all of them, when it's said.
    pub free: Mutex<Option<u64>>,
    /// The computer can't tell what any of them is.
    pub unknown: AtomicBool,
}

impl Drives {
    pub fn are_quiet(&self, quiet: bool) {
        *self.quiet.lock().unwrap() = quiet;
        self.again.notify_all();
    }

    fn answers(&self) {
        let quiet = self.quiet.lock().unwrap();
        drop(self.again.wait_while(quiet, |quiet| *quiet).unwrap());
    }
}

impl Disks for Drives {
    fn share(&self, _: &Path, _: &Path) -> Option<bool> {
        Some(false)
    }

    fn free(&self, _: &Path) -> io::Result<u64> {
        self.answers();
        Ok(self.free.lock().unwrap().unwrap_or(700 << 30))
    }

    fn size(&self, _: &Path) -> io::Result<u64> {
        self.answers();
        Ok(1 << 40)
    }

    fn kind(&self, _: &Path) -> Option<DriveKind> {
        let is_known = !self.unknown.load(Ordering::Relaxed);
        is_known.then_some(DriveKind::External)
    }

    fn volumes(&self) -> Vec<PathBuf> {
        self.plugged_in.lock().unwrap().clone()
    }

    /// Wherever this computer has its folder for temporary files.
    fn is_drive(&self, _: &Path) -> bool {
        true
    }

    fn volume(&self, path: &Path) -> Option<String> {
        self.answers();
        let called = self.called.lock().unwrap();
        let on = called.iter().find(|(volume, _)| path.starts_with(volume));
        on.map(|(_, called)| called.clone())
    }

    fn step(&self, step: Step, path: &Path) -> io::Result<()> {
        let full = self.full.lock().unwrap();
        if step == Step::Write && full.as_ref().is_some_and(|full| path.starts_with(full)) {
            return Err(io::ErrorKind::StorageFull.into());
        }
        let is_bad = self.bad.lock().unwrap().iter().any(|bad| path == bad);
        match step == Step::Source && is_bad {
            true => Err(io::ErrorKind::PermissionDenied.into()),
            false => Ok(()),
        }
    }
}

pub struct Desk {
    all: TempDir,
    pub drives: Arc<Drives>,
    pub begun: Arc<AtomicUsize>,
    recovery: JournalKey,
    router: Router,
}

/// An answer, and whether it was a yes.
pub type Answered = (u16, Value);

impl Desk {
    pub fn new() -> Self {
        Self::with_key(KEY)
    }

    pub fn with_key(key: &str) -> Self {
        let desk = Self::without_a_key();
        let key = json!({"recovery_key": key, "confirmed_recovery_key": true});
        let settings = json!({"backup": key}).to_string();
        put(&desk.journal(), &[("config/journal.json", &settings)]);
        desk
    }

    /// Its owner never made a recovery key.
    pub fn without_a_key() -> Self {
        // A Mac's own folder for them is behind a link, and a place's path isn't.
        let within = std::env::temp_dir().canonicalize().unwrap();
        let all = tempfile::tempdir_in(within).unwrap();
        for folder in ["journal", "home/Downloads", "drives"] {
            fs::create_dir_all(all.path().join(folder)).unwrap();
        }
        let (drives, begun) = (Arc::new(Drives::default()), Arc::new(AtomicUsize::new(0)));
        let recovery = JournalKey(all.path().join("journal"));
        let mut desk = Self {
            all,
            drives,
            begun,
            recovery,
            router: Router::new(),
        };
        desk.start();
        desk
    }

    /// The journal starts, or starts again.
    pub fn start(&mut self) {
        let count = Arc::clone(&self.begun);
        let tools = Tools {
            disks: Arc::clone(&self.drives) as _,
            recovery: Arc::new(JournalKey(self.journal())),
            room: Arc::new(Plenty),
            begin: Arc::new(move || {
                count.fetch_add(1, Ordering::Relaxed);
            }),
            home: Some(self.home()),
        };
        self.router = routes_with(self.journal(), tools);
    }

    pub fn journal(&self) -> PathBuf {
        self.all.path().join("journal")
    }

    pub fn home(&self) -> PathBuf {
        self.all.path().join("home")
    }

    /// A drive with these files on it.
    pub fn plug_in(&self, name: &str, files: &[(&str, &str)]) -> PathBuf {
        let drive = self.all.path().join("drives").join(name);
        fs::create_dir_all(&drive).unwrap();
        put(&drive, files);
        self.drives.plugged_in.lock().unwrap().push(drive.clone());
        self.calls(&drive, &format!("volume {name}"));
        drive
    }

    /// The drive is at this computer now, and at no other one.
    pub fn takes(&self, drive: &Path, from: &Self) {
        let mut there = from.drives.plugged_in.lock().unwrap();
        there.retain(|one| one != drive);
        self.drives.plugged_in.lock().unwrap().push(drive.into());
        self.calls(drive, "volume BLUE");
    }

    /// Another one is there now, when that isn't what it was called.
    pub fn calls(&self, drive: &Path, volume: &str) {
        let mut called = self.drives.called.lock().unwrap();
        called.insert(drive.to_path_buf(), volume.to_owned());
    }

    pub fn pull_out(&self, drive: &Path) {
        let mut all = self.drives.plugged_in.lock().unwrap();
        all.retain(|one| one != drive);
        let away = drive.with_extension("away");
        fs::rename(drive, away).unwrap();
    }

    pub fn plug_in_again(&self, drive: &Path) {
        fs::rename(drive.with_extension("away"), drive).unwrap();
        let mut all = self.drives.plugged_in.lock().unwrap();
        all.push(drive.to_path_buf());
    }

    /// Does all there is to do, as the background work does.
    pub fn work(&self) {
        let tools = solstone_core_bundles_journal::Tools {
            room: &Plenty,
            disks: &*self.drives,
            recovery: &self.recovery,
        };
        // It's a program of its own, and not part of the web server.
        let all = || work(&self.journal(), &tools, Arc::default());
        std::thread::scope(|scope| scope.spawn(all).join().unwrap()).unwrap();
        assert!(self.workspace().asks().unwrap().is_empty());
    }

    pub fn workspace(&self) -> Workspace<'_> {
        Workspace::new(&self.journal(), &Plenty, Arc::default())
            .with_places(&*self.drives, &self.recovery)
    }

    async fn ask(&self, request: Request<Body>, basis: AccessBasis) -> (StatusCode, Bytes) {
        let mut request = request;
        request.extensions_mut().insert(basis);
        let answer = self.router.clone().oneshot(request).await.unwrap();
        let status = answer.status();
        (status, to_bytes(answer.into_body(), 1 << 24).await.unwrap())
    }

    pub async fn bytes(&self, path: &str) -> (u16, Bytes) {
        let request = asked(Method::GET, path, Body::empty());
        let (status, bytes) = self.ask(request, AccessBasis::Localhost).await;
        (status.as_u16(), bytes)
    }

    pub async fn get(&self, path: &str) -> Answered {
        let request = asked(Method::GET, path, Body::empty());
        answered(self.ask(request, AccessBasis::Localhost).await)
    }

    pub async fn post(&self, path: &str, body: Value) -> Answered {
        let request = asked(Method::POST, path, Body::from(body.to_string()));
        answered(self.ask(request, AccessBasis::Localhost).await)
    }

    /// From a phone of the owner's, or the app's own window.
    pub async fn on_a_phone(&self, method: Method, path: &str, body: Value) -> Answered {
        let request = asked(method, path, Body::from(body.to_string()));
        let basis = AccessBasis::LinkedDevice {
            carrier: Carrier::ViaSpl,
            cid: LinkedDeviceCid::try_from(&*format!("sha256:{}", "a".repeat(64))).unwrap(),
            leaf_spki: vec![0x30, 0x00],
        };
        answered(self.ask(request, basis).await)
    }

    /// What's there, and nothing else will do.
    pub async fn read(&self, path: &str) -> Value {
        let (status, answer) = self.get(path).await;
        assert_eq!(status, 200, "{path}: {answer}");
        answer
    }

    /// The same, for a question that takes more than a path.
    pub async fn read_with(&self, path: &str, body: Value) -> Value {
        let (status, answer) = self.post(path, body).await;
        assert_eq!(status, 200, "{path}: {answer}");
        answer
    }

    /// Has everything that was asked for listed, and nothing saved yet.
    pub fn work_up_to_saving(&self) {
        let workspace = self.workspace();
        for asked in workspace.asks().unwrap() {
            let Ask::TakeOn(handed) = &asked.ask else {
                panic!("{asked:?}");
            };
            workspace.take_on(handed.clone()).unwrap();
            workspace.resume(&handed.id).unwrap();
            workspace.is_done(&asked, Ok(None)).unwrap();
        }
    }

    pub async fn does(&self, path: &str, body: Value) -> Value {
        let (status, answer) = self.post(path, body).await;
        assert_eq!(status, 202, "{path}: {answer}");
        answer
    }

    /// Nothing of what was asked for is done, and this is why.
    pub async fn refuses(&self, path: &str, body: Value, status: u16, code: &str) -> Value {
        let (said, answer) = self.post(path, body).await;
        assert_eq!(
            (said, &answer["reason_code"]),
            (status, &json!(code)),
            "{path}: {answer}"
        );
        assert_eq!(answer["success"], false);
        answer
    }

    /// What the drive with this name is called in an answer.
    pub async fn number_of(&self, name: &str) -> String {
        let drives = self.read("drives").await;
        let all = drives["drives"].as_array().unwrap();
        let drive = all.iter().find(|drive| drive["name"] == name).unwrap();
        drive["drive"].as_str().unwrap().to_owned()
    }

    /// Archive, turned on with this drive.
    pub async fn turn_on(&self, name: &str) -> String {
        let drive = self.number_of(name).await;
        self.does("places", json!({"drive": drive, "kind": "external"}))
            .await;
        self.work();
        let newest = self.read("places/new").await;
        assert_eq!(newest["state"], "done", "{newest}");
        newest["place"].as_str().unwrap().to_owned()
    }

    /// Hands a whole drive over.
    pub async fn bring(&self, name: &str) -> String {
        let drive = self.number_of(name).await;
        let taken = self.does("bundles", json!({"drive": drive})).await;
        taken["id"].as_str().unwrap().to_owned()
    }

    pub async fn bundle(&self, id: &str) -> Value {
        self.read(&format!("bundles/{id}")).await
    }
}

fn asked(method: Method, path: &str, body: Body) -> Request<Body> {
    let request = Request::builder().method(method);
    let request = request.uri(format!("/app/archive/api/{path}"));
    request.body(body).unwrap()
}

fn answered((status, bytes): (StatusCode, Bytes)) -> Answered {
    let answer = serde_json::from_slice(&bytes);
    (status.as_u16(), answer.unwrap_or(Value::Null))
}

pub fn put(folder: &Path, files: &[(&str, &str)]) {
    for (path, contents) in files {
        let path = folder.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
}

/// The codes of everything in a list.
pub fn each<'a>(all: &'a Value, field: &str) -> Vec<&'a str> {
    let all = all.as_array().unwrap().iter();
    all.map(|one| one[field].as_str().unwrap_or_default())
        .collect()
}
