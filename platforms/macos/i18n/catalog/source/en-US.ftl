journal.mac.admin.terminal.failure.body = couldn't open Terminal. try again.

journal.mac.admin.terminal.failure.terminal.missing = couldn't find Terminal on this mac.

journal.mac.admin.terminal.failure.title = couldn't open the admin terminal

journal.mac.admin.terminal.menu.item.title = open admin terminal

journal.mac.app.journal = journal

journal.mac.backup.setup.hint = backup keeps your journal safe. set it up from your journal.

journal.mac.connection.invalid.response = the journal app couldn't read what came back from your journal.

journal.mac.connection.link.failed = the journal app couldn't open your journal in your browser. try again.

journal.mac.connection.refused = the journal app couldn't connect to your journal on this mac.

journal.mac.connection.timed.out = the journal app waited too long for your journal. try again.

journal.mac.connection.unavailable = your journal isn't ready for the journal app yet. try again shortly.

journal.mac.devices.add.device = pair a device

journal.mac.devices.cancel = cancel

journal.mac.devices.close = close

journal.mac.devices.copied = copied ✓

journal.mac.devices.copy.link = copy link

journal.mac.devices.detail.network = { $network } · { $activity }

journal.mac.devices.detail.network.paired = { $network } · { $activity } · paired { $date }

journal.mac.devices.detail.paired = { $activity } · paired { $date }

journal.mac.devices.empty.body = pair a device and it joins your journal.

journal.mac.devices.empty.title = no devices yet

journal.mac.devices.expires.in = expires in { $minutes }:{ $seconds }

journal.mac.devices.link.expired.body = open a fresh link to pair a device.

journal.mac.devices.link.expired.title = link expired

journal.mac.devices.loading = loading devices...

journal.mac.devices.local.network.closed = closed to devices on your network

journal.mac.devices.local.network.closed.note = devices can still pair through your private network when it is on. to pair a phone or another computer over your own network, open your journal to it.

journal.mac.devices.local.network.closing.note = your journal is closing to devices on your network. reopen it here if you want devices on the same network to pair directly.

journal.mac.devices.local.network.failed = couldn't change whether your journal is open to devices on your network. try again.

journal.mac.devices.local.network.not.reachable = devices can't reach your journal right now.

journal.mac.devices.local.network.open = open to devices on your network

journal.mac.devices.local.network.open.cta = open to devices on your network


journal.mac.devices.model.last.seen = last seen { $time }

journal.mac.devices.model.last.seen.just.now = last seen just now

journal.mac.devices.model.last.seen.unknown = last seen unknown

journal.mac.devices.model.never.connected = never connected

journal.mac.devices.model.status = status { $status }

journal.mac.devices.network.home = this mac

journal.mac.devices.network.local = local network

journal.mac.devices.not.ready.body = couldn't load your devices right now. try again shortly.

journal.mac.devices.not.ready.title = devices are not ready

journal.mac.devices.not.running.body = start the journal, then try again.

journal.mac.devices.not.running.title = journal is not running

journal.mac.devices.open.fresh.link = open a fresh link

journal.mac.devices.paired.done = done

journal.mac.devices.paired.heading = "{ $label }" can now reach your journal

journal.mac.devices.paired.heading.unnamed = a new device can now reach your journal

journal.mac.devices.paired.note = on that device, check it shows this same mark, then answer there. didn't pair it?

journal.mac.devices.paired.note.anywhere = on that device, check it shows this same mark, then answer there. it can reach your journal from anywhere. didn't pair it?

journal.mac.devices.paired.remove.failed = couldn't unpair this device. try again, or remove it under devices.

journal.mac.devices.paired.removed = unpaired. the device can't reach your journal until it's paired again.

journal.mac.devices.paired.unpair = unpair this device

journal.mac.devices.pairing.code = pairing code

journal.mac.devices.pairing.failed.title = couldn't open pairing

journal.mac.devices.pairing.instructions = scan this code or open the link on the device you want to pair.

journal.mac.devices.pairing.link.label = pairing link

journal.mac.devices.pairing.local.network.closed.body = your journal is closed to devices on your network, so another device can't reach it directly yet. open your journal to devices on your network to continue pairing, or turn on your private network in your journal to pair from anywhere.

journal.mac.devices.pairing.local.network.closed.title = closed to devices on your network

journal.mac.devices.pairing.opening = opening pairing...

journal.mac.devices.pairing.title = pair a device

journal.mac.devices.pane.title = devices

journal.mac.devices.peer.journals.header = peer journals

journal.mac.devices.remove = remove

journal.mac.devices.revoke.body = { $name } loses access to your journal. you can pair it again later.{ $space1 }{ $detail }

journal.mac.devices.revoke.failed = couldn't remove this device

journal.mac.devices.revoke.title = remove { $name }?

journal.mac.devices.try.again = try again

journal.mac.devices.unnamed.device = unnamed device

journal.mac.devices.unnamed.journal = unnamed journal

journal.mac.devices.your.devices.header = your devices

journal.mac.events.completed = setup ok

journal.mac.events.completed.duration = setup ok ({ $duration_ms }ms)

journal.mac.events.doctor.check = { $space0 }[{ $label }] { $name } - { $detail }

journal.mac.events.doctor.started = doctor started

journal.mac.events.doctor.status = doctor: { $status }

journal.mac.events.doctor.summary = { $total ->
    [one] doctor: { $total } checks ({ $failed } failed, { $warnings } warnings, { $skipped } skipped)
   *[other] doctor: { $total } checks ({ $failed } failed, { $warnings } warnings, { $skipped } skipped)
}

journal.mac.events.done = step { $step } done ({ $outcome })

journal.mac.events.done.duration = step { $step } done ({ $outcome }, { $duration_ms }ms)

journal.mac.events.fail = fail

journal.mac.events.failed = setup failed

journal.mac.events.failed.step = setup failed at { $failed_step }

journal.mac.events.malformed = [malformed event] { $raw }

journal.mac.events.ok = ok

journal.mac.events.skip = skip

journal.mac.events.skipped = step { $step } skipped

journal.mac.events.skipped.reason = step { $step } skipped ({ $reason })

journal.mac.events.started = setup started

journal.mac.events.started.version = setup started (version { $version }, { $mode })

journal.mac.events.step = step: { $step }

journal.mac.events.step.failed = step { $step } failed: { $message }

journal.mac.events.step.indexed = step { $index }/{ $total }: { $step }

journal.mac.events.unknown = unknown

journal.mac.events.unparseable = [unparseable line] { $raw }

journal.mac.events.unrecognized = [unrecognized event] { $raw }

journal.mac.events.warn = warn

journal.mac.events.warning = { $space0 }warn: { $text }

journal.mac.events.warning.fix = { $space0 }warn: { $text } (fix: { $fix_hint })

journal.mac.first.run.model.setup.did.not.finish = setup did not finish

journal.mac.first.run.model.setup.reported.completion.twice = setup reported completion twice

journal.mac.first.run.model.setup.timed.out = setup timed out

journal.mac.health.check.denied = denied

journal.mac.health.check.granted = granted

journal.mac.health.check.microphone = microphone

journal.mac.health.check.screen.recording = screen recording

journal.mac.health.check.unknown.checking.permissions = unknown, checking permissions

journal.mac.health.microphone.permission.help = open System Settings › Privacy & Security and allow Microphone for { $product }

journal.mac.health.screen.permission.help = open System Settings › Privacy & Security and allow Screen & System Audio Recording for { $product }

journal.mac.home.browser.explanation = this app keeps your journal running on this mac. your journal itself opens in your browser.

journal.mac.home.unconfigured = nothing here yet. creating your journal comes next.

journal.mac.info.cfbundle.display.name = journal

journal.mac.info.cfbundle.name = journal

journal.mac.info.nshuman.readable.copyright = © 2026 { $company }. all rights reserved.

journal.mac.local.endpoint.unavailable = your journal isn't ready for the journal app yet. try again shortly.

journal.mac.location.cancel = cancel

journal.mac.location.leave.setup.confirm = setup stops.

journal.mac.location.new.journal.hosted.share = if you restore this journal's backup there, the new journal takes it over, and this one stops backing up until you turn it on again.

journal.mac.location.other.journals = other journals on this mac

journal.mac.location.same.mark.template = both have the same mark, so your devices reach whichever one is running.

journal.mac.location.shared.hosted.template = the one in { $path } shares this encrypted backup operated by { $company }, and only one can use it. if this journal stops backing up, turn it on again in the backup pane.

journal.mac.location.show.in.finder = show in Finder

journal.mac.location.start.new.journal = start a new journal

journal.mac.location.start.new.journal.confirm.template = your journal in { $path } stops and stays there, unchanged. setup starts next, where you can restore from a backup.

journal.mac.location.start.new.journal.confirm.title = start a new journal?

journal.mac.location.start.new.journal.help = your journal stops and stays in its folder, unchanged. during setup you can restore from a backup, and you can come back to this one here.

journal.mac.location.switch.button = switch

journal.mac.location.switch.confirm.template = your journal in { $path } stops and stays there, unchanged. you can come back to it here.

journal.mac.location.switch.confirm.title.template = switch to the journal in { $path }?

journal.mac.location.switch.to.journal = switch to this journal

journal.mac.lock.action = clear dashboard PIN

journal.mac.lock.body = your memories stay in your journal. the dashboard will open without a PIN on every device.

journal.mac.lock.clear = clear PIN

journal.mac.lock.failed = couldn't clear the dashboard PIN. try again.

journal.mac.lock.off = dashboard PIN is off.

journal.mac.lock.title = clear dashboard PIN?

journal.mac.restart.journal.path.unreadable = restart failed: journal path could not be read

journal.mac.restart.restart.failed.journal.did.not.come.back = restart failed: journal did not come back

journal.mac.restart.restart.failed.journal.did.not.restart = restart failed: journal did not restart

journal.mac.runtime.bundle.missing = bundled native journal runtime is missing at { $path }

journal.mac.runtime.child.admission.failed = journal child admission could not be verified

journal.mac.runtime.child.containment.pending = journal child containment is in progress

journal.mac.runtime.child.unconfigured = journal child is not configured

journal.mac.runtime.couldn.t.get.ready.continuing = couldn't get { $library } ready; continuing

journal.mac.runtime.executable.missing = bundled native { $product } executable is missing at { $path }

journal.mac.runtime.installer.readiness.gate.failed = couldn't get the journal ready for this mac

journal.mac.runtime.journal.child.breaker.tripped = your journal stopped unexpectedly several times within a minute

journal.mac.runtime.journal.child.containment.unresolved = your journal stopped, and not all of its processes could be confirmed closed

journal.mac.runtime.journal.drive.cannot.run = your journal can't run on this drive because the drive can't save files the way your journal needs. use a mac-formatted drive for your journal.

journal.mac.runtime.journal.materialize.failed = couldn't set up your journal. try again, and if it keeps happening, install the journal app again from solstone.app.

journal.mac.runtime.journal.readiness.timeout = journal didn't become ready in time

journal.mac.runtime.journal.setup.needed.before.upgrade = journal setup needed before upgrade can continue

journal.mac.runtime.journal.spawn.blocked.legacy.service = something else is set up to run your journal

journal.mac.runtime.journal.spawn.blocked.ports = journal ports are still in use

journal.mac.runtime.journal.spawn.port.check.failed = couldn't verify journal ports are free

journal.mac.runtime.journal.spawn.port.held.elsewhere = your journal can't start because another app is using the connection it needs on this mac. on a shared mac, this is usually another account's journal.

journal.mac.runtime.journal.spawn.service.check.failed = couldn't tell if something else is running your journal

journal.mac.runtime.release.identity.missing = journal.app is missing a valid release identity

journal.mac.runtime.required.models.failed = { $command } failed (exit { $exit_code }, termination { $reason })

journal.mac.settings.backup = backup

journal.mac.settings.copied = copied

journal.mac.settings.copy = copy

journal.mac.settings.couldn.t.copy.select.the.text.and.copy.it = couldn't copy. select the text and copy it.

journal.mac.settings.disk.used = disk used

journal.mac.settings.health = status

journal.mac.settings.launch.the.journal.when.you.log.in = launch the journal when you log in

journal.mac.settings.location = location

journal.mac.settings.open.backup = open backup

journal.mac.settings.open.your.journal = open your journal

journal.mac.settings.restart = restart

journal.mac.settings.run.state = run state

journal.mac.settings.run.state.link = run state →

journal.mac.settings.start = start

journal.mac.settings.startup = startup

journal.mac.settings.stop = stop

journal.mac.settings.the.journal.app.is.available = the journal app { $version } is available.

journal.mac.settings.the.journal.update.check.failed = the journal update check failed.

journal.mac.settings.update.failed.with.version = the update check failed. the journal app { $version } was found earlier.

journal.mac.settings.update.needs.attention = update needs attention

journal.mac.settings.view.journal.updates = view journal updates

journal.mac.settings.your.journal.at.a.glance = your journal, at a glance

journal.mac.settings.your.journal.mark.not.read.yet = your journal, mark not read yet

journal.mac.setup.adopt.failed = couldn't open this journal

journal.mac.setup.adopt.landing.line = nothing moved. your journal was always here. you know it by its mark.

journal.mac.setup.adopt.opening = opening this journal

journal.mac.setup.adopt.title = journal found

journal.mac.setup.back = back

journal.mac.setup.choose.location = choose

journal.mac.setup.chrome.of = { $done } of { $total }

journal.mac.setup.continue.button = continue

journal.mac.setup.continue.in.the.solstone.app = continue in the { $product } app

journal.mac.setup.download.bytes = { $done } / { $total }

journal.mac.setup.finish.in.browser.line = this window moves on when you finish.

journal.mac.setup.finish.in.browser.title = finish setting up in your browser

journal.mac.setup.folder.holds.another.journal = this folder overlaps another journal on this mac. choose a different folder.

journal.mac.setup.go.back.to.the.journal.in = go back to the journal in { $path }

journal.mac.setup.handoff.choice = to change journals, finish setup in the { $product } app or skip that step. you can pair the app later in devices.

journal.mac.setup.handoff.claimed = setup has already started in the { $product } app. open it to finish.

journal.mac.setup.handoff.competing.setup = the { $product } app is already finishing another setup. finish it there, or open this journal here.

journal.mac.setup.handoff.dismiss = skip app setup

journal.mac.setup.handoff.dismiss.failed = couldn't skip app setup. quit and reopen the journal app to check setup.

journal.mac.setup.handoff.held.pairing = the { $product } app is already connected to a journal. open the { $product } app to change that connection, or open this journal here.

journal.mac.setup.handoff.later = you can pair the { $product } app later in devices.

journal.mac.setup.handoff.locked = finish setup in the { $product } app before changing journals.

journal.mac.setup.handoff.not.delivered = couldn't continue setup in the { $product } app.

journal.mac.setup.handoff.pending = setup hasn't continued in the { $product } app. open it to continue, or try again here.

journal.mac.setup.journal.folder = journal folder

journal.mac.setup.location.field = location

journal.mac.setup.login.item.change.failed = start at login couldn't be changed.

journal.mac.setup.login.item.unavailable = start at login isn't available from this app location.

journal.mac.setup.name.error.invalid = enter your name as plain text.

journal.mac.setup.name.error.required = enter the name you want your journal to use.

journal.mac.setup.name.help = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.

journal.mac.setup.name.label = your name

journal.mac.setup.name.location.title = let's create your journal on this mac

journal.mac.setup.name.placeholder = first name, or what you go by

journal.mac.setup.on.this.mac = on this mac

journal.mac.setup.on.this.mac.description = model requests stay on this mac. continue starts the download.

journal.mac.setup.open.your.journal = open your journal

journal.mac.setup.reopen.in.browser.button = open the setup page

journal.mac.setup.restore.from.backup = restore from a backup

journal.mac.setup.runner.failed = couldn't finish setting up your journal. try again.

journal.mac.setup.set.up.solstone = set up { $product }

journal.mac.setup.setup.progress.not.saved = setup progress couldn't be saved.

journal.mac.setup.setup.subtitle = this can take a minute.

journal.mac.setup.setup.title = setting up your journal

journal.mac.setup.start.automatically.help = start automatically after you sign in to this mac.

journal.mac.setup.start.setup = start setup

journal.mac.setup.step.progress = step { $step } of 7

journal.mac.setup.the.solstone.app = the { $product } app

journal.mac.setup.the.solstone.app.description = runs on this mac. your microphone, screen and computer sound each stay off until you turn them on.

journal.mac.setup.thinking = thinking

journal.mac.setup.thinking.description = helps your journal make sense of what it keeps. you choose where during setup, or later.

journal.mac.setup.thinking.failed = couldn't finish this step. try again.

journal.mac.setup.try.again = try again

journal.mac.setup.what.this.sets.up = what this sets up

journal.mac.setup.what.this.sets.up.journal = lives on this mac and keeps everything that goes into it.

journal.mac.setup.where.does.thinking.happen = where does the thinking happen?

journal.mac.setup.where.does.thinking.happen.description = your journal stays on this mac whatever you choose. this only decides where thinking happens.

journal.mac.setup.where.your.journal.lives = where your journal lives

journal.mac.setup.where.your.journal.lives.description = everything your journal keeps stays in this folder, on this mac.

journal.mac.setup.your.journal = your journal

journal.mac.updates.deferred = your journal update will continue after your journal is ready.

journal.mac.updates.ready.to.install = the journal app { $version } is downloaded and ready to install.

journal.mac.window.model.backup = backup

journal.mac.window.model.blocked = blocked

journal.mac.window.model.devices = devices

journal.mac.window.model.healthy = running

journal.mac.window.model.home = home

journal.mac.window.model.journal = journal

journal.mac.window.model.location = location

journal.mac.window.model.not.set = not set

journal.mac.window.model.run.state = run state

journal.mac.window.model.running = running

journal.mac.window.model.starting = starting…

journal.mac.window.model.startup = startup

journal.mac.window.model.stopped = stopped

journal.mac.window.model.unknown = unknown

journal.mac.window.model.updates = updates

journal.mac.setup.details = technical details

journal.mac.setup.help = get help

journal.mac.setup.directory.failed = couldn't prepare the folders the journal app needs. check that you have space on this mac, then try again.

journal.mac.setup.location.invalid = your journal can't run here. choose a different folder on a mac-formatted drive.

journal.mac.setup.identity.refused = the journal app couldn't confirm that it can use this journal. get help before trying again.

journal.mac.setup.skills = journal skills
