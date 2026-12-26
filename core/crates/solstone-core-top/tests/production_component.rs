// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use serde_json::{Map, json};
use solstone_core_callosum::{CallosumEnvelope, CallosumReceiveEvent, CallosumSocketServer};
use solstone_core_top::{
    ProcessObserver, ProcessSample, ProductionCallosum, ProductionReceive, ProductionTerminal,
    ReductionSample, TopInput, TopReceiveTransport, TopState, TopTerminal, apply_receive_event,
};

static NEXT_SOCKET: AtomicUsize = AtomicUsize::new(0);

#[tokio::test]
async fn production_receive_is_driven_while_the_sync_consumer_polls() {
    let ordinal = NEXT_SOCKET.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("solstone-top-production-{ordinal}"));
    std::fs::create_dir_all(&root).unwrap();
    let socket = root.join("callosum.sock");
    let server = CallosumSocketServer::bind(&socket).await.unwrap();
    let shared = ProductionCallosum::new(&socket).unwrap();
    let mut receive = ProductionReceive::new(shared);
    receive.start().unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        while server.client_count() != 1 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
    assert!(server.broadcast(CallosumEnvelope {
        tract: "supervisor".to_owned(),
        event: "status".to_owned(),
        ts: None,
        extra: Map::new(),
    }));
    let event = tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if let Some(event @ CallosumReceiveEvent::Envelope { .. }) = receive.next().unwrap() {
                return event;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
    assert!(matches!(event, CallosumReceiveEvent::Envelope { .. }));
    std::thread::spawn(move || receive.stop().unwrap())
        .join()
        .unwrap();
    server.stop().await;
    let _ = std::fs::remove_dir_all(root);
}

fn key(code: KeyCode, kind: KeyEventKind, modifiers: KeyModifiers) -> Event {
    Event::Key(KeyEvent::new_with_kind(code, modifiers, kind))
}

fn feed(events: impl Into<VecDeque<Event>>) -> ProductionTerminal {
    ProductionTerminal::from_events(events.into())
}

#[test]
fn terminal_input_maps_crossterm_events_from_the_scripted_source() {
    let mut terminal = feed([
        key(KeyCode::Up, KeyEventKind::Press, KeyModifiers::NONE),
        key(KeyCode::Up, KeyEventKind::Repeat, KeyModifiers::NONE),
        key(KeyCode::Down, KeyEventKind::Press, KeyModifiers::NONE),
        key(KeyCode::Char('q'), KeyEventKind::Press, KeyModifiers::NONE),
        key(KeyCode::Char('q'), KeyEventKind::Repeat, KeyModifiers::NONE),
        key(
            KeyCode::Char('c'),
            KeyEventKind::Press,
            KeyModifiers::CONTROL,
        ),
        key(
            KeyCode::Char('d'),
            KeyEventKind::Press,
            KeyModifiers::CONTROL,
        ),
        Event::Resize(120, 40),
        Event::FocusGained,
        Event::FocusLost,
        Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE,
        }),
        key(KeyCode::Up, KeyEventKind::Release, KeyModifiers::NONE),
    ]);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::Up);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::Up);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::Down);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::Quit);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::None);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::Interrupt);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::EndOfFile);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::None);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::None);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::None);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::None);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::None);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::None);
}

#[test]
fn retired_restart_shortcut_maps_to_none_while_navigation_and_quit_hold() {
    let mut terminal = feed([
        key(KeyCode::Char('r'), KeyEventKind::Press, KeyModifiers::NONE),
        key(KeyCode::Char('R'), KeyEventKind::Press, KeyModifiers::SHIFT),
        key(KeyCode::Down, KeyEventKind::Press, KeyModifiers::NONE),
        key(KeyCode::Up, KeyEventKind::Press, KeyModifiers::NONE),
        key(KeyCode::Char('q'), KeyEventKind::Press, KeyModifiers::NONE),
    ]);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::None);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::None);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::Down);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::Up);
    assert_eq!(terminal.input(0.0).unwrap(), TopInput::Quit);
}

struct MissingObserver;
impl ProcessObserver for MissingObserver {
    fn sample(&mut self, _: u32, _: f64) -> ProcessSample {
        ProcessSample::Missing
    }
}

#[tokio::test]
async fn production_receive_reduces_server_stamped_legacy_and_native_think_completions() {
    let ordinal = NEXT_SOCKET.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("solstone-top-think-socket-{ordinal}"));
    std::fs::create_dir_all(&root).unwrap();
    let socket = root.join("callosum.sock");
    let server = CallosumSocketServer::bind(&socket).await.unwrap();
    let shared = ProductionCallosum::new(&socket).unwrap();
    let mut receive = ProductionReceive::new(shared);
    receive.start().unwrap();

    tokio::time::timeout(Duration::from_secs(2), async {
        while server.client_count() != 1 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();

    let mut state = TopState::default();
    let sample = ReductionSample::fixture(100.0, "2026-12-26T12:00:00");
    let mut observer = MissingObserver;

    // Drain continuity until Connected so subsequent envelopes reduce.
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if let Some(event) = receive.next().unwrap() {
                apply_receive_event(&mut state, &event, &sample, &mut observer);
                if matches!(
                    state.continuity.connection,
                    solstone_core_callosum::CallosumConnectionPhase::Connected
                ) {
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();

    // 1. Legacy ts: None pair stamped by CallosumSocketServer (T1 <= T2).
    assert!(server.broadcast(CallosumEnvelope {
        tract: "think".to_owned(),
        event: "started".to_owned(),
        ts: None,
        extra: Map::new(),
    }));
    tokio::time::sleep(Duration::from_millis(10)).await;
    assert!(server.broadcast(CallosumEnvelope {
        tract: "think".to_owned(),
        event: "completed".to_owned(),
        ts: None,
        extra: Map::from_iter([
            ("success".to_owned(), json!(2)),
            ("failed".to_owned(), json!(0)),
            ("duration_ms".to_owned(), json!(2_500)),
            ("failed_names".to_owned(), json!([])),
        ]),
    }));

    // 2. Native helpers::emit-shaped daily + segment density_idle double completion.
    assert!(server.broadcast(CallosumEnvelope {
        tract: "think".to_owned(),
        event: "started".to_owned(),
        ts: Some(1_766_750_100_000),
        extra: Map::from_iter([
            ("mode".to_owned(), json!("daily")),
            ("day".to_owned(), json!("2026-12-26")),
            ("agents_total".to_owned(), json!(2)),
            ("agents_completed".to_owned(), json!(0)),
        ]),
    }));
    assert!(server.broadcast(CallosumEnvelope {
        tract: "think".to_owned(),
        event: "completed".to_owned(),
        ts: Some(1_766_750_100_000),
        extra: Map::from_iter([
            ("mode".to_owned(), json!("daily")),
            ("day".to_owned(), json!("2026-12-26")),
            ("success".to_owned(), json!(2)),
            ("failed".to_owned(), json!(0)),
        ]),
    }));
    assert!(server.broadcast(CallosumEnvelope {
        tract: "think".to_owned(),
        event: "started".to_owned(),
        ts: Some(1_766_750_200_000),
        extra: Map::from_iter([
            ("mode".to_owned(), json!("segment")),
            ("day".to_owned(), json!("2026-12-26")),
            ("segment".to_owned(), json!("090000_300")),
            ("count".to_owned(), json!(1)),
            ("groups".to_owned(), json!(1)),
        ]),
    }));
    assert!(server.broadcast(CallosumEnvelope {
        tract: "think".to_owned(),
        event: "completed".to_owned(),
        ts: Some(1_766_750_200_000),
        extra: Map::from_iter([
            ("mode".to_owned(), json!("segment")),
            ("day".to_owned(), json!("2026-12-26")),
            ("segment".to_owned(), json!("090000_300")),
            ("success".to_owned(), json!(0)),
            ("failed".to_owned(), json!(0)),
            ("density".to_owned(), json!("idle")),
        ]),
    }));
    assert!(server.broadcast(CallosumEnvelope {
        tract: "think".to_owned(),
        event: "completed".to_owned(),
        ts: Some(1_766_750_200_000),
        extra: Map::from_iter([
            ("mode".to_owned(), json!("segment")),
            ("day".to_owned(), json!("2026-12-26")),
            ("segment".to_owned(), json!("090000_300")),
            ("success".to_owned(), json!(0)),
            ("failed".to_owned(), json!(0)),
            ("failed_names".to_owned(), json!([])),
        ]),
    }));

    let mut received_envelopes = 0usize;
    let mut refreshes = Vec::new();
    let mut legacy_timestamps = Vec::new();
    tokio::time::timeout(Duration::from_secs(2), async {
        while received_envelopes < 7 {
            if let Some(event) = receive.next().unwrap() {
                if let CallosumReceiveEvent::Envelope { ref envelope, .. } = event {
                    received_envelopes += 1;
                    if received_envelopes <= 2 {
                        legacy_timestamps.push(envelope.ts);
                    }
                }
                let effects = apply_receive_event(&mut state, &event, &sample, &mut observer);
                refreshes.push(effects.refresh_brain);
            } else {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        }
    })
    .await
    .unwrap();

    assert!(
        matches!(legacy_timestamps.as_slice(), [Some(t1), Some(t2)] if t1 <= t2),
        "expected server-stamped timestamps T1 <= T2: {legacy_timestamps:?}"
    );
    assert_eq!(state.malformed_events, 0);
    assert!(!state.think_running);
    // 3 genuine completions (legacy, daily, first segment idle) trigger refresh; duplicate segment idle does not.
    assert_eq!(refreshes.iter().filter(|flag| **flag).count(), 3);
    assert_eq!(refreshes.last(), Some(&false));

    std::thread::spawn(move || receive.stop().unwrap())
        .join()
        .unwrap();
    server.stop().await;
    let _ = std::fs::remove_dir_all(root);
}
