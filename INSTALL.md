# Installing solstone

These instructions are for a coding agent and human working together. solstone is a personal journal platform: the solstone app takes in what you share with it, and all of it goes into your journal. Your journal is always private, only yours. It lives on a device you own; see [what material reaches your AI provider](DATA-FLOW.md) for material that leaves it. Open source, made by sol pbc.

**supported platforms:** linux, macos 15 or later on Apple Silicon, and windows 10 (22H2) or 11 on x64, or windows 11 on arm64. On mac, the journal app is the only supported way to run the journal. On windows, the journal has its own installer.

The latest version of these instructions is at https://solstone.app/install.

## Before you begin

### Check whether solstone is already installed on linux

```bash
solstone --version 2>&1 && solstone journal service status 2>&1
```

On linux, a missing PATH command can also mean an install used `--no-path`; check its prefix before installing again. On mac, check for `/Applications/journal.app` instead. On windows, run `solstone journal --version` in a terminal; if windows cannot find `solstone`, see [install on windows](#install-on-windows).
On linux, if both commands succeed and the second command reports `state: running (systemd)`, skip to [install the solstone app on your devices](#install-the-solstone-app-on-your-devices).

For a curl installation, the prefix is `~/.local`, with binary `~/.local/current/bin/solstone` and receipt `~/.local/install-receipt`. For an install made by the journal installer (default prefix `~/.local/solstone-journal`), run the linux `solstone` commands below through that installation's `current/bin/solstone`. The default full path is `~/.local/solstone-journal/current/bin/solstone` (receipt `~/.local/solstone-journal/install-receipt`); use your chosen prefix if it differs. This also covers `--no-path` installations.

### Prerequisites

The journal needs glibc 2.34 or newer and the GCC 11 C++ runtime. Ubuntu 22.04, Debian 12, RHEL 9, Fedora 35 and newer releases of each include both.

The journal also needs the OpenMP runtime (`libgomp.so.1`). Install it if it is missing.

```bash
sudo apt install libgomp1
sudo dnf install libgomp
sudo pacman -S gcc-libs
```

## Install the journal on linux

⚠ **linux only.** the tree is built for `linux-x86_64` and `linux-aarch64`, and the bootstrap refuses any other system. For mac, see [install on mac](#install-on-mac).

### Where the files come from

The release channel is `updates.solstone.app`. The main installer lives in the [solstone repository](https://github.com/solpbc/solstone) and is served at `https://solstone.app/install.sh`. On linux it verifies the platform release, then delegates journal setup to the signed bootstrap versioned with that release. The journal bootstrap lives in this repository at `core/distribution/install.sh`; its compatibility URL is `https://updates.solstone.app/solstone-journal/install.sh`, and it refuses macos.

One command does the whole thing, including signed-manifest verification and `solstone journal setup`. For a human at a terminal:

```bash
curl -fsSL https://solstone.app/install.sh | sh
```

Pressing Enter on a terminal selects the journal. With no terminal and no component, the installer stops and asks you to name one with `--components`. Agents and non-interactive runs use:

```bash
curl -fsSL https://solstone.app/install.sh | sh -s -- --components journal
```

The curl route installs under prefix `~/.local`, with binary `~/.local/current/bin/solstone` and receipt `~/.local/install-receipt`.

That follows the `release` lane's `latest` pointer, fetches the archive and signed release set from `updates.solstone.app`, verifies the manifest signature with the pinned minisign key, then checks the manifest digests for the selected archive, checksum, and release record. It installs and runs setup once. When a desktop is available, the installer opens the setup page; otherwise it prints an SSH tunnel command and the command to print a one-minute setup link for opening from another computer. After setup, run the printed network-page command to make a pairing link for the solstone app. Pass `--version <version>` to pin a version instead of following `latest`. Updates move forward only: if `--version` names a version older than the one installed, the installer refuses without touching your journal.

⚠ **The installer adds `~/.local/current/bin` to PATH in your shell startup files, and names them when it finishes.** To use `solstone` in the terminal you installed from, run:

```bash
. ~/.profile
```

Every release names its files the same way: `solstone-journal-<version>-linux-<arch>`, where `<arch>` is `x86_64` or `aarch64`. The three archives are `.tar.gz`, `.deb` and `.rpm`. Each release also carries a `.sha256`, a `.manifest.json`, a `.manifest.json.minisig`, a `.release` record, and the versioned bootstrap script `solstone-journal-<version>-install.sh`.

### Verify independently

One minisign signature covers every archive in the set. `install.sh` verifies it with the product key pinned in the script. Keep this independent check when you want to verify the release before running any installer; `apt` and `dnf` do not perform it. Replace `<arch>` with `x86_64` or `aarch64` for your machine.

```bash
minisign -Vm solstone-journal-<version>-linux-<arch>.manifest.json \
  -p solstone-journal-release.pub
sha256sum solstone-journal-<version>-linux-<arch>.tar.gz  # or the .deb or .rpm
```

If minisign refuses, stop. Compare the artifact digest printed by `sha256sum` with that artifact's exact entry under `files` in the signed manifest. A matching manifest signature without this digest comparison does not authenticate the package or archive you are about to run.

The public key is in this repository at `packaging/keys/solstone-journal-release.pub`. It is also at `https://updates.solstone.app/solstone-journal/minisign.pub`. Install minisign from your distribution if you do not have it (for example `apt install minisign`, `dnf install minisign` or `pacman -S minisign`).

The installer downloads and checks a pinned copy of minisign if it is missing.

If a completed journal or CLI tree install in the default prefix, `~/.local/solstone-journal`, skipped signature verification, run the [solstone installer](https://solstone.app/install.sh) with `--upgrade`: `curl -fsSL https://solstone.app/install.sh | sh -s -- --upgrade`. It installs the current signed release where the install is and records it as a solstone install, keeping its service settings. If the install is already that release, it checks the installed files against it instead and refuses if they don't match, and the install keeps working as before.

A tree in any other prefix still uses the journal installer: download the [journal installer](https://updates.solstone.app/solstone-journal/install.sh) and run it with the same `--prefix`, `--role` and `--version`. If the installed files match the signed release, it updates the receipt and keeps the installed files and service settings.

### A distribution package

To install the journal with your system's package manager instead, add `--route package`:

```bash
curl -fsSL https://solstone.app/install.sh | sh -s -- --components journal --route package
```

The installer verifies the signed release, then installs the `.deb` with `apt` on Debian or Ubuntu, or the `.rpm` with `dnf` on Fedora or RHEL, using `sudo`. It runs setup and records the package, so `solstone update` and the installer's `--upgrade` update it. The package puts `solstone` on PATH for every account on the machine and installs the OpenMP runtime dependency. `journal <args>` has moved to `solstone journal <args>`; update any commands or scripts that use the old name.

If you installed a standalone `.deb` or `.rpm` yourself without the package repository, run the same command once. The installer checks every file the package installed against the signed release before it records it. If a file doesn't match, it stops and changes nothing. An older package is replaced with the current signed one.

You can also add the signed solstone package repository (`apt` on Debian/Ubuntu, `dnf` on Fedora/RHEL, or `zypper` on openSUSE; OpenPGP fingerprint `BD77BD200A710D13EDF1D2555BF7582BF7EBA751`; setup commands in [`solstone` `INSTALL.md`](https://github.com/solpbc/solstone/blob/main/INSTALL.md) and at https://solstone.app/install#linux-packages) and install `solstone` (both your journal and the desktop app) or `solstone-journal` (your journal and CLI alone), then run `solstone journal setup` under your own account.

On linux, `solstone update --check` checks all installer and signed-repository installs, `solstone update` updates copies recorded by the solstone installer or installed from the signed `apt` or `dnf` repository, and your distribution's package manager (`apt upgrade`, `dnf upgrade`, or `zypper update`) updates any signed-repository install. If the installation cannot be identified, use its original installer.

### One tree, whichever machine

There is no separate download for talking to a journal running elsewhere. The tree carries `solstone` alongside the journal binaries, so one install covers both roles. You carry a few binaries you will not run, and nothing else changes.

## Install on mac

Apple Silicon and macos 15 or later are required. The journal app is the only supported way to run the journal on a mac. Download it from [solstone.app/download/journal](https://solstone.app/download/journal), move it to Applications, and open it. First run helps you choose your journal's mark and location.

To install the journal app from the terminal:

```bash
curl -fsSL https://solstone.app/install.sh | sh -s -- --components journal
```

Use `--components all` to install both the journal app and the solstone app. The installer verifies the signed, notarized app bundles and puts them in `/Applications`. Each app handles its own updates after that. The low-level journal bootstrap in this repository refuses macos so it cannot create a second runtime, PATH wrapper, or launchd service.

### The journal command line on a mac

The journal app doesn't put a `journal` or `solstone` command on your PATH. When you want the command line, choose **open admin terminal** from the journal app's journal menu. It opens a Terminal window in your own shell where `solstone` runs the app's own copy. `journal <args>` has moved to `solstone journal <args>`; update any commands or scripts that use the old name. In zsh (the mac default), bash or fish, that holds even if another `journal` is earlier on your PATH. Nothing is installed, and your shell files stay as they were.

Scripts and agents that can't open that window can call the app's copy by its full path:

```bash
/Applications/journal.app/Contents/Resources/solstone-runtime/bin/solstone journal --version
```

If the app is somewhere other than `/Applications`, use that location instead.

If you have an older command-line journal installation, install the journal app and open it. The app adopts the existing journal only when it can verify the installation it is taking over. If anything is unclear, it stops and tells you what needs attention. Your journal stays where it is. See the [mac migration guidance](https://solstone.app/install#macos-migration) or [contact support](https://support.solstone.app) if you need a hand.

## Install on windows

windows 10 (22H2) or 11 on an Intel or AMD (x64) computer, or windows 11 on an arm64 computer such as a Snapdragon X PC. Settings › System › About shows which you have, under System type (x64-based or ARM-based). No administrator access is needed: the journal installs for you alone, under `%LOCALAPPDATA%\SolstoneJournal`, and it is separate from the solstone app for windows.

1. Download the journal installer and run it: [solstone.app/download/journal/windows/latest](https://solstone.app/download/journal/windows/latest) on x64, or [solstone.app/download/journal/windows/arm64/latest](https://solstone.app/download/journal/windows/arm64/latest) on arm64. It is signed by sol pbc.
2. Open **journal** from the Start menu and follow its first-run steps. It sets up your journal (`%USERPROFILE%\journal` by default) and starts it in the background. It starts again each time you sign in.

For command-line diagnostics after that, open a new terminal window so it picks up the `solstone` command the installer added. If you need to select an existing journal, use the location guidance below.

The journal starts closed to devices on your network, so windows doesn't ask about the network when the journal first starts. To continue in the solstone app on this computer, use the journal window. If the app is installed later, its connect step and settings find your journal, and one press connects. You can still pair from the journal's network page: choose "pair a device", then "pair the solstone app on this computer". Your journal stays closed. To pair a phone or another computer over your own network, choose "open to devices on your network" on that page, or run `solstone call link local-network open`. windows may then ask whether **journal**, from sol pbc, can use public and private networks, and on a standard account an administrator has to allow it. If windows didn't ask and a device still can't reach your journal, an earlier choice in windows may be blocking **journal**: an administrator can allow it in Windows Security, under Firewall & network protection › Allow an app through firewall.

### If something doesn't work on windows

These commands show what happened. They only read, so they are safe to run at any time:

```powershell
solstone journal check
solstone journal service logs
solstone call thinking local bootstrap-status
solstone journal health logs --since 1d --service solstone-core-exe -c 200
```

`check` says whether this computer can run the bundled local models. `service logs` shows the journal's recent output. `bootstrap-status` shows the last local thinking install and the reason it stopped, if it did, and the last command shows the installer's log from the past day. `service logs` works on windows in journal releases after 2.0.38. If you [contact support](https://support.solstone.app), include what they print.

### Verify independently on windows

Each release publishes a checksum file beside the installer, at `https://updates.solstone.app/solstone-journal/release/windows/solstone-journal-<version>-windows-<arch>.sha256`, where `<arch>` is `x86_64` or `aarch64` (arm64). Before you run anything, compare the hash `Get-FileHash` prints with the one in that file:

```powershell
Get-FileHash .\solstone-journal-<version>-windows-<arch>-setup.exe -Algorithm SHA256
Get-AuthenticodeSignature .\solstone-journal-<version>-windows-<arch>-setup.exe | Format-List Status, SignerCertificate
```

The status should read `Valid`, and the signer certificate's subject should start with `CN=sol pbc`. Every file in the journal's program folder is listed in a manifest signed with the same release key as the linux and mac releases. Before it uses its bundled tools and models, the journal checks the program folder against that manifest and refuses them if anything does not match.

## Finish setup on linux

The installer above already runs journal setup. Follow the setup step it prints; do not run setup a second time. If you are repairing setup, run:

```bash
solstone journal setup
```

This runs the setup readiness doctor battery and sets up your selected journal (`~/journal` by default). For an existing journal that uses Parakeet, it fetches the Parakeet model (~1 GB) if it isn't there. It installs the `solstone` skill for Claude Code, Codex, and Gemini when their configuration folders are already present, and installs the journal-side `solstone` and `journal` router skills so your agents can help tend your journal. It then starts a systemd user service listening on http://localhost:5015. The default port is shared across logins. A second journal on that port, including one started under another login, cannot bind it.

Let your human know: **run `solstone journal open /init` on the journal's computer**. It opens the setup page in the browser with a one-time link. The setup page walks them through locking their journal's mark, setting their name, and choosing where thinking happens. If the computer has no browser, use the SSH command the installer or `solstone journal open` prints. It forwards the journal and the port an agent on the journal's computer uses to finish connecting. Then run `solstone journal open /init --print-url` and open the link it prints on the other computer within a minute.

⚠ **the linux release carries the Parakeet transcription helper, not the speech models.** which model your journal needs depends on its spoken language. English, German, Greek, Spanish, French, Italian, Dutch, Polish and Portuguese use a speech pack. the other European languages Parakeet covers, such as Swedish and Czech, use Parakeet. on a new journal, whichever of the two it needs (about 1 GB) starts downloading while your human goes through the setup page. other languages with a speech pack, such as Hindi and Japanese, download theirs when the first recording arrives. to fetch Parakeet whatever the language, run `solstone journal install-models --force`. when your journal uses Parakeet, `solstone journal doctor --readiness` probes the bundled helper against its CPU library before reporting it ready, and on linux it reports when the system OpenMP runtime (`libgomp.so.1`) is missing (see [prerequisites](#prerequisites)).

`solstone journal doctor` reports whether the native speaker-analysis helper and, when your journal uses Parakeet, the Parakeet runtime are ready, with the models they need. settings shows whether a speech pack is ready.

The linux local model provider picks its own GPU backend. On RTX 30, 40 and 50 series NVIDIA GPUs with a CUDA 13 driver it runs natively on CUDA, and the runtime downloads from `updates.solstone.app` as a checksum-pinned artifact. Every other hardware GPU uses Vulkan. CPU and software Vulkan devices are rejected rather than falling back silently. Parakeet runs on the CPU when the GPU cannot hold both it and the model. Speech packs always run on the CPU. Local transcription on linux also needs about 4 GB of free RAM when it runs; with less free, the journal won't choose local transcription on its own.

A new journal keeps running after its owner logs out, and starts when the computer does. For that, setup turns on lingering for the account, which keeps every background service the account has running, including the solstone app. `loginctl disable-linger` turns it off; the journal then runs only while its owner is logged in. If the system doesn't let an account turn lingering on for itself, setup prints the command that does it: `sudo loginctl enable-linger $USER`.

Setup doesn't change this for a journal that was already installed. `solstone journal service status` says if it stops when its owner logs out, and gives the same command. If the home folder is encrypted and opens at login, setup leaves lingering off, because the journal can't start until the folder is open, and neither setup nor `solstone journal service status` says so. If the account's own home folder is a separate mount (a separate `/home` doesn't count), setup prints the command and leaves the choice to the owner.

On some systems, including Ubuntu, Debian and openSUSE, an account can open an amd or intel GPU only while it's logged in at the computer itself. A journal that starts before then runs Parakeet on the CPU and leaves a local model waiting, and moves both to the GPU soon after the login. A running model keeps the GPU after a logout, but once it unloads, as the local model does when idle, it waits for the next login. To let the journal use the GPU with nobody logged in, the owner can add their account to the `render` group with `sudo usermod -aG render $USER`, then restart the computer.

If the service fails to start, check `solstone journal service logs`.

## Choosing a provider

Choose a provider in the journal's thinking view. The available paths have different hardware needs and data flows.

- **local built-in.** running the bundled local model needs at least **6 GB of GPU memory** on linux or windows, or a **16 GB apple silicon mac**. the `solstone journal check` command checks first and tells you what will not fit; on linux it also needs a supported hardware GPU (see [set up on linux](#finish-setup-on-linux)). first-run setup preselects local built-in when your computer fits it comfortably. when memory or GPU headroom is tight, setup preselects **your own model** to keep the computer light and says why; local built-in stays selectable, and you can schedule it for off-hours in the thinking view. when a computer is below the bar or has no supported GPU, setup also preselects **your own model**.

  on windows, arm64 GPU use hasn't been tested. when a windows computer has no supported GPU, its GPU is below the bar, or its GPU memory cannot be checked, a new setup preselects **your own model**, and a local install refuses before downloading and shows the reason in the thinking view; you can still pick confidential processing or choose later.

  on mac and linux, a local install also stops before downloading when the computer is known to be below the bar or has no usable GPU. if memory (on mac) or GPU readiness (on linux) cannot be checked, a new setup defaults to choosing later; in browser setup you can still open **change** to select local built-in (the journal app on mac hides local during setup until the check succeeds). when memory or GPU memory cannot be read or the GPU probe does not finish, installation still starts, with a warning for that attempt in the thinking view; GPU device permission, config, or CUDA integrity errors still stop it.
- **your own model**, a model you bring yourself, if your machine cannot clear that bar, runs local thinking tightly, or you would rather not spend its power. in your journal's thinking view, sign in with **your own ChatGPT plan** (using **Continue with ChatGPT**), or configure Google (Gemini), OpenAI, or Anthropic using **your own developer API key**, created in that provider's developer console (not a consumer chat account at gemini.google.com or claude.ai). you can also point it at your own OpenAI-compatible endpoint: a model you run yourself, on this machine or another one you control. you can switch any time in the thinking view.

- **confidential processing**, if you would rather not run a provider yourself. It is off until you turn it on. While it is active, your journal verifies the service before material leaves; if it cannot verify the service, the material stays in your journal. See [what material reaches your AI provider](DATA-FLOW.md) for the full conditions and data flow.

for what leaves your device, where it goes, and under whose terms across all of these options, see [what material reaches your AI provider](DATA-FLOW.md) (and [provider setup](docs/PROVIDERS.md) for configuration details).

## Install the solstone app on your devices

Your journal works alongside the solstone app: the app takes in what you share with it, and all of it goes into your journal. Each platform ships its own package; install one for each machine where you want the solstone app.

⚠ Each of these has its own install guide and they are the current source of truth. The pip and pipx routes they used to document are legacy builds that no longer receive releases.

**mac:** download the signed app bundle from https://solstone.app/download and drag it to Applications. On first launch it finds the journal running on this machine; click **connect your journal** to pair.

**linux:** Follow `solstone-linux`'s own INSTALL guide. On the computer where your journal runs, the window's `journal` tab finds it, and one press connects. For a journal on another computer, paste a pairing link from that journal, and confirm its mark. From a terminal, installing the service and pairing it are two separate steps: `install-service` writes and starts the unit, and pairing reads a pair link.

**tmux terminal sessions:** part of the solstone app on mac and linux. Turn on terminal in the solstone app's settings and it takes in your tmux sessions, and all of it goes into your journal. Already have solstone for tmux? On a mac, or if you set it up by hand from its guide, add the solstone app and turn on terminal; it asks before moving it in. Otherwise, on linux, run `solstone update --lane release` and it asks before moving it into the solstone app.

## Moving from a pip, uv or pipx install on linux

Earlier releases installed the journal as a set of Python packages (`pip`, `uv tool`, or `pipx`). To move to this version, run the installer, on either route:

```bash
curl -fsSL https://solstone.app/install.sh | sh -s -- --components journal
```

Do not remove the old install first. The installer runs setup, which recognizes the old runtime and service artifacts, preserves your journal, replaces only what it can identify, and saves recovery backups of recognized legacy launchers.

If you are moving specifically from v1.0.22 and already installed this linux native `.deb` or `.rpm` yourself, run this one time instead, even when `~/.local/bin/journal` comes first on your normal PATH:

```bash
/usr/bin/solstone journal setup
```

This exception is only for that v1.0.22 linux package crossover. Then run `curl -fsSL https://solstone.app/install.sh | sh -s -- --upgrade` once, so `solstone update` updates the package.

Setup finds a real prior install, its `solstone`, `journal`, and `sol` binaries wherever `pip`/`uv`/`pipx` put them under `~/.local/bin`, stops its service, and replaces it automatically in one invocation. There is no separate cleanup command to run first. Running `pip uninstall` / `uv tool uninstall` / `pipx uninstall`, or `solstone journal service stop` against the old install, yourself before setup only removes the evidence it needs to find and safely replace the old runtime; let the applicable setup command above do it.

When setup replaces recognized legacy launchers, it keeps durable recovery backups under `~/.local/share/solstone/setup-backups/` before touching those launchers.

⚠ **There is no CUDA build of the tree.** If you were on `solstone-journal-cuda`, speech packs run on the CPU, so long recordings take longer to process. Parakeet uses the GPU through Vulkan when it fits. The local *model* provider still uses your GPU where it can. That path is separate and is described under [set up on linux](#finish-setup-on-linux).

## Upgrading

on windows, the journal app checks once a day and downloads an update in the background when the connection allows it. the update installs the next time the app starts, including when you sign in. you can still check, download, and install from settings. a journal that was running starts again after the update. a journal you had stopped stays stopped.

On mac, each app handles its own updates. The shell installer verifies an existing app and leaves it unchanged; it does not replace or upgrade app bundles.

On linux, use the route that owns the installation:

For a tree install, `sh install.sh --upgrade` is the whole upgrade: it preserves the recorded lane unless `--lane` is explicit, verifies the signed release, flips `current`, and repoints the managed wrapper and service through setup. For a package install, run your distribution's package manager (`sudo apt update && sudo apt upgrade`, `sudo dnf upgrade`, or `sudo zypper update`) if you added the signed package repository, or run `solstone update` or the installer with `--upgrade` on Debian, Ubuntu, Fedora, and RHEL; after a package-manager upgrade, run `solstone journal service restart` so the running journal switches to the new build. If you installed a standalone `.deb` or `.rpm` yourself without the package repository, run `curl -fsSL https://solstone.app/install.sh | sh -s -- --upgrade` once: it checks the installed files against the signed release and records the package, and `solstone update` updates it from then on.

From journal 2.0.82, a tree install from `https://solstone.app/install.sh` also updates itself. Once a day, at a random time after midnight, it checks the signed release catalogue, checks the installer it names against the digest the catalogue carries for it, and installs a newer version in the background. It never restarts your journal: the new version starts the next time your journal does, and your journal's status pane says so. If the solstone app is on the same install, it updates too, and a running app that changed restarts on the new version. If an automatic update doesn't work twice in a row, it stops and tells you, and your journal keeps running the version it has. A new install turns this on and says so, unless it was made with `--no-start` or `--no-auto-update`. In that case, as with an existing install, the status pane asks you once. `solstone update --automatic status` shows where it stands, and `solstone update --automatic off` turns it off.

The new build takes effect when your journal next starts, including after a login or reboot. It checks for updates to models, location data and agent skills you already use. Files that already match the new build stay in place, and optional assets you have not installed stay absent. A failed refresh does not stop your journal; it tries again on a later start.

If a tree install reports `setup-failed`, follow the named correction and rerun the same `install.sh` command. When setup may already have changed a managed wrapper or service, the installer keeps the candidate selected and writes `setup_status=pending` in its receipt; the same command finishes that transaction safely.

### If you already have a journal with history in it

A few more things happen, or need to happen, on top of the install.

**search after an upgrade.** the journal keeps compatible search entries and updates older index tables when it opens them for writing. it queues a background scan if the index is missing or predates speech transcript indexing. if results still seem incomplete, you can scan your journal again:

```bash
solstone journal indexer --rescan-full
```

this scans your journal's history and can take a while on a large journal.

the journal automatically resets the index only after confirming corruption. it rebuilds in the background, starting with the newest days. large rebuilds give newly saved material priority between batches.

**connections/edges backfill.** The relationship layer between entities is derived by a separate pass. It re-reads a file when the file changes. When the people in your journal change, it re-reads only the days that mention a name whose match has changed, newest day first, a little at a time. After an upgrade that changes how connections are read, it re-reads every day once, the same way. To bring every connection up to date at once:

```bash
solstone journal indexer --rebuild-edges
```

Run this if connections you expect are missing from existing days and you would rather not wait. Stopping it partway keeps what it finished.

**if your journal isn't at the default location.** To select an existing journal explicitly, use:

```bash
solstone journal setup --journal /path/to/your/journal --accept-existing-journal
```

Setup keeps the journal in an `adopted` installation record unless you pass `--journal` or set `SOLSTONE_JOURNAL`. If setup was interrupted with a `prepared` record, it resumes that record's journal even with a different explicit location. For a new installation or a `tombstoned` record, setup uses `--journal`, then `SOLSTONE_JOURNAL`, then the `journal` key in `~/.config/solstone/config.toml`, then `~/journal`. For a windows `prepared` record that names a journal inside the program folder, move that journal outside the folder first, then explicitly select its existing new location with `--accept-existing-journal`; setup refuses this recovery while the old path still exists. If setup falls back to `~/journal`, it can create a fresh journal there while your history stays at the old path.

## Uninstall on linux

Your journal stays, including its models, keys, device connections and setup record.

If an install made by the journal installer (default prefix `~/.local/solstone-journal`) was made only with `--role cli` and setup was never run, skip to step 2.

1. Before removing a journal installation, run its setup cleanup. For a package installation, use `solstone journal setup --clean-uninstall --yes`. For a curl installation, use `~/.local/current/bin/solstone journal setup --clean-uninstall --yes`. For an install made by the journal installer (default prefix `~/.local/solstone-journal`), use `~/.local/solstone-journal/current/bin/solstone journal setup --clean-uninstall --yes`, replacing the default prefix if you chose another. This removes its service, its daily update check and owned command wrappers. For the last installation, it also removes the journal-location config, setup backups, package-install receipt and rclone cache outside the journal, and the [speech and text recognition files](#speech-and-text-recognition-files) your journal downloaded. It prints where your journal remains and skips any cleanup directory containing it. If cleanup refuses or any step fails, stop before removing the program so you can retry through the same command.
2. Remove the program through the route that installed it: `sudo apt remove solstone-journal`, `sudo dnf remove solstone-journal`, or remove the installation prefix. Removing a curl installation removes its `current` link, its version directories, and `install-receipt` under `~/.local`, and leaves the rest of `~/.local`. Check that the prefix does not contain your journal before deleting it. The installer's PATH block, marked `# BEGIN solstone-journal PATH` and `# END solstone-journal PATH`, can then be removed from `~/.profile`, and from `~/.bashrc` and `~/.zshrc` where it appears.

If setup turned on lingering for your account, it stays on, because your other background services may use it. `loginctl disable-linger` turns it off.

Small installation records stay to prevent old launchers from starting a removed installation. A small record of the updates your journal has trusted stays under `~/.local/share/solstone/update-auth`, so a reinstalled journal still refuses an older or withdrawn update. For the last installation, cleanup removes agent skill copies that match this runtime from `~/.claude/skills/solstone`, `~/.codex/skills/solstone` and `~/.gemini/skills/solstone`. Modified or unrecognized copies stay; older links pointing into this runtime are removed. The shared `~/.local/bin` PATH lines stay because other commands may use them.

The solstone app is separate. Run `solstone-linux uninstall-service` before removing its package. Its preferences and pairing remain in `~/.config/solstone-linux`, and local app data remains in `~/.local/share/solstone-linux`.

## Uninstall on windows

Setup requires your journal to be outside the program installation folder, normally `%LOCALAPPDATA%\SolstoneJournal`. Reinstalling with Setup or uninstalling through Settings deletes that folder, including any journal placed inside it. If an older installation has your journal there, move it before reinstalling or uninstalling:

1. Quit the journal app. If setup previously completed, run `solstone journal service stop`, then `solstone journal service uninstall` and wait for it to succeed. This removes its old background registration so setup can use the moved folder.
2. Move the whole journal folder outside the program folder.
3. Select the moved journal with `solstone journal setup --accept-existing-journal --journal "D:\journal"`, replacing `D:\journal` with its new location. Always name that location: otherwise setup can fall back to `~/journal` and create a fresh journal while your history stays in the moved folder.

Keep the moved folder. Once it is outside the program folder, these reinstall and uninstall routes leave it in place. An ordinary in-app update replaces only the program's `current` folder; rerunning Setup replaces the whole program folder.

Open Settings → Apps → Installed apps, find **journal**, and choose Uninstall. Settings removes the program. When the recorded installation can be verified and its cleanup succeeds, that cleanup also removes the background task, sign-in resume entry and command PATH entries. For the last installation, it removes the journal-location config, task profiles, app preferences, mark icon and WebView data outside your journal, and the [speech and text recognition files](#speech-and-text-recognition-files) your journal downloaded. WebView data stays if that folder contains your journal. If cleanup refuses or fails, some outside state can remain.

Your journal stays, including its models, keys, device connections and setup record. Small installation records stay under `%LOCALAPPDATA%\solstone-journal\installation-identity` to prevent old launchers from starting a removed installation. A small record of the updates your journal has trusted stays under `%LOCALAPPDATA%\solstone-journal\update-auth`, so a reinstalled journal still refuses an older or withdrawn update. On reinstall, select your existing journal again if it is away from the default location.

For manual setup cleanup while keeping the program installed, run `solstone journal setup --clean-uninstall --yes`.

The solstone app has its own Settings entry and `%LOCALAPPDATA%\Solstone` folder. Journal removal leaves that app alone; its own uninstall removes that folder.

## Uninstall on mac

Quit journal, then run this command before dragging it to Trash:

```bash
/Applications/journal.app/Contents/MacOS/journal setup --clean-uninstall --yes
```

On success, this unregisters journal's login agent and runs its setup cleanup. For the last installation, cleanup removes the journal-location config and setup backups outside your journal, and the [speech and text recognition files](#speech-and-text-recognition-files) your journal downloaded. It prints where the journal remains and skips any cleanup directory containing it. Wait for the command to succeed, then check that your journal is outside `/Applications/journal.app` before dragging the app to Trash.

Your journal stays, including its models, keys, device connections and setup record. Small installation records stay under `~/Library/Application Support/solstone/installation-identity` to prevent old launchers from starting a removed installation. A small record of the updates your journal has trusted stays under `~/Library/Application Support/Solstone/update-auth`, so a reinstalled journal still refuses an older or withdrawn update. Journal preferences, `~/Library/Application Support/SolstoneJournal` and `~/Library/Application Support/sol/journal-handoff.json` stay. For the last installation, cleanup removes agent skill copies that match this app from `~/.claude/skills/solstone`, `~/.codex/skills/solstone` and `~/.gemini/skills/solstone`. Modified or unrecognized copies stay; older links pointing into this app are removed. Reinstall may ask you to select your journal again.

To remove the separate solstone app, turn off its launch-at-login setting, quit it, and drag `/Applications/solstone.app` to Trash. Its preferences, pairing and local app data stay, including `~/Library/Application Support/Solstone` and `~/Library/Application Support/solstone`. Its microphone and screen-sharing permissions stay in macos settings. You can reset those separately in System Settings → Privacy & Security.

## Speech and text recognition files

Your journal keeps the speech packs and text recognition packs it downloads, and the program that runs the speech packs, outside the journal folder. Every journal installation under your login on this computer shares them. The cleanup for the last one removes them, including unfinished downloads. On a mac, it also removes the Parakeet speech model and the copies macos prepares from these models. On linux, the Parakeet model is in your journal, so it stays. On windows, it's part of the program, so it goes when the program does.

These files stay when you update or run Setup again, and while another installation is set up under the same login. An installation you removed without running its cleanup still counts as set up. To clear it, reinstall it in the same place, set it up, then run its cleanup.

Your spoken language and download choices are in your journal, so they stay. If you reinstall, your journal downloads the files again when it needs them. If you turned off automatic downloads, you install the packs again in settings, but Parakeet still downloads if your journal needs it. The speech files can be up to about 1 GB, depending on the language.

## Done

Once it is running, the solstone app takes in what you share with it and all of it goes into your journal. Conversations are transcribed, people and projects are surfaced, a knowledge graph is built, and you can search it in your journal (`solstone journal open`, or the journal app on a mac). Your journal is one folder per day on a device you own. See [what material reaches your AI provider](DATA-FLOW.md) for material that leaves it.

Source code: https://github.com/solpbc/solstone-journal
company: https://solpbc.org

## Feedback

Questions, feedback, or a bug? **Follow and tag [@solstone.app](https://bsky.app/profile/solstone.app) on Bluesky** for discussion and updates, open an issue at https://github.com/solpbc/solstone-journal/issues for bugs, or reach support at https://support.solstone.app. You do not need to know anyone. Those are the front doors.

(running into trouble or want to develop on solstone yourself? See [CONTRIBUTING.md](CONTRIBUTING.md).)

Maintaining the windows package: [winget manifests and channel check](packaging/winget/README.md).
