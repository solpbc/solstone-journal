journal.setup.cancel.admission = Installationszulassung nicht verfügbar

journal.setup.cancel.attempt = Installationsversuch nicht verfügbar

journal.setup.cancel.busy = das Installationsprogramm hält seine Sperre noch

journal.setup.cancel.changed = Installationsversuch geändert

journal.setup.cancel.failed = Abbruch fehlgeschlagen

journal.setup.cancel.identity = Identität des Installationsprogramms nicht verfügbar

journal.setup.cancel.owner = Eigentümer des Installationsprogramms nicht verfügbar

journal.setup.cleanup.legacy.log = Bereinigung des alten Protokoll-Alias fehlgeschlagen: { $error }

journal.setup.cleanup.retired.support = Zustandsbereinigung des stillgelegten Support-Portals ist nicht gelungen: { $error }

journal.setup.doctor.blocked = doctor-Blocker fehlgeschlagen

journal.setup.doctor.failed.status = doctor abgeschlossen mit Status { $status }

journal.setup.doctor.incomplete = der JSONL-Datenstrom von doctor endete ohne { $event }

journal.setup.doctor.silent = doctor meldete { $seconds } s lang keinen Fortschritt

journal.setup.doctor.timeout = doctor hat nach { $seconds } s die Zeit überschritten

journal.setup.doctor.unreadable = das JSON von doctor ließ sich nicht parsen

journal.setup.downloads.cancel = abbrechen

journal.setup.downloads.cancelled = abgebrochen

journal.setup.downloads.complete = bereit

journal.setup.downloads.error = Download fehlgeschlagen. versuch es erneut.

journal.setup.downloads.idle = nicht gestartet

journal.setup.downloads.progress = wird heruntergeladen…

journal.setup.downloads.retry = erneut versuchen

journal.setup.downloads.speech = Spracherkennung

journal.setup.downloads.thinking = lokales Denken

journal.setup.drive.unsupported = dein Journal läuft auf diesem Laufwerk nicht, weil es Dateien nicht wie benötigt speichern kann. verwende für dein Journal ein Mac-formatiertes Laufwerk.

journal.setup.fits.app = läuft auf jedem Gerät, das du wählst, und nimmt entgegen, was du mit ihr teilst. alles davon geht in dein Journal.

journal.setup.fits.app.term = die { $platform_name }-App

journal.setup.fits.journal.computer = liegt auf dem Computer deines Journals und behält alles, was ins Journal gelangt.

journal.setup.fits.journal.phone = liegt auf diesem Telefon und behält alles, was ins Journal gelangt.

journal.setup.fits.thinking = hilft deinem Journal, zu verstehen, was es behält. wähle unten, wo es geschieht, oder später.

journal.setup.fits.thinking.term = Denken

journal.setup.fits.title = wie es zusammenpasst

journal.setup.folder.change = Ordner ändern

journal.setup.folder.continue = fortfahren

journal.setup.folder.help = wo dein Journal auf dem Computer deines Journals aufbewahrt wird.

journal.setup.folder.title = Journalordner

journal.setup.footer.computer = dein Journal liegt auf seinem Computer. das Denken nutzt die Option, die du wählst.

journal.setup.footer.phone = dein Journal liegt auf diesem Telefon. das Denken nutzt die Option, die du wählst.

journal.setup.heading = dein Journal

journal.setup.help.text = hängst du fest, oder hast du eine Frage?

journal.setup.identity.ca.invalid = ungültige lokale CA: { $detail }

journal.setup.identity.ca.randomness.unavailable = System-CSPRNG nicht verfügbar

journal.setup.identity.foreign = diese Installation ließ sich nicht überprüfen.{ $paragraph }Details: { $error }{ $paragraph }die Befehlszeilenwerkzeuge oder die Hintergrunddienste auf diesem Computer wurden von einer anderen { $platform }-Installation eingerichtet, daher wurde nichts geändert.

journal.setup.identity.invalid = ungültiger lokaler Linkstatus: { $detail }

journal.setup.identity.io.error = { $path }: { $error }

journal.setup.identity.locations = diese Installation konnte nicht überprüft werden.{ $paragraph }Details: { $error }{ $paragraph }Wiederherstellungsorte der Ersteinrichtung sind nicht verfügbar: { $location_error }

journal.setup.identity.lock.timeout = Sperre für { $path } konnte nicht innerhalb von { $seconds } s erlangt werden

journal.setup.identity.mark.asset.invalid = ungültige Grafikdatei für die mark: { $detail }

journal.setup.identity.mark.jid.invalid = ungültige Journal-ID: { $detail }

journal.setup.identity.no.candidate = kein vorbereiteter Link-Identitätskandidat vorhanden

journal.setup.identity.program.folder = Eine Neuinstallation oder Deinstallation entfernt diesen Programmordner. Wähle einen Ort für das Journal außerhalb davon. Wenn dein Journal schon dort liegt, beende die Journal-App. Wenn die Ersteinrichtung abgeschlossen ist, führe `solstone journal service stop` aus, dann `solstone journal service uninstall`, und warte, bis es gelingt. Verschiebe den ganzen Journal-Ordner vor dem Neuinstallieren oder Deinstallieren aus dem Programmordner und wähle dann den neuen Ort mit `solstone journal setup --accept-existing-journal --journal "D:\journal"`, wobei du D:\journal durch den neuen Ort ersetzt.

journal.setup.identity.recover = diese Installation konnte nicht überprüft werden.{ $paragraph }Details: { $error }{ $paragraph }zum Wiederherstellen halte den Dienst an, entferne die Artefakte der Ersteinrichtung dieser Installation und führe `{ $setup }` erneut aus:{ $stop_service }{ $steps }{ $paragraph }dein Journal selbst ist unberührt. keines davon hält deine Erinnerungen.

journal.setup.identity.spki.invalid = ungültige Journal-SPKI: { $detail }

journal.setup.identity.state.ca.bundle.is.not.a.directory = ungültiger lokaler Linkstatus: CA-Bundle ist kein Verzeichnis

journal.setup.identity.state.candidate.ca.is.not.a.directory = ungültiger lokaler Linkstatus: Kandidaten-CA ist kein Verzeichnis

journal.setup.identity.state.candidate.cert.pem = ungültiger lokaler Linkstatus: { $candidate_cert }: { $error }

journal.setup.identity.state.candidate.directory = ungültiger lokaler Linkstatus: Kandidatenverzeichnis: { $error }

journal.setup.identity.state.candidate.private.pem = ungültiger lokaler Linkstatus: { $candidate_key }: { $error }

journal.setup.identity.state.cert.pem = ungültiger lokaler Linkstatus: { $cert_file }: { $error }

journal.setup.identity.state.identity.directory = ungültiger lokaler Linkstatus: Identitätsverzeichnis: { $error }

journal.setup.identity.state.private.pem = ungültiger lokaler Linkstatus: { $key_file }: { $error }

journal.setup.identity.state.state.instance.id.does.not.match.the.ca.public.key = ungültiger lokaler Linkstatus: Zustand { $identity_key } passt nicht zum öffentlichen CA-Schlüssel

journal.setup.identity.state.state.json = ungültiger lokaler Linkstatus: { $state_file }: { $error }

journal.setup.identity.state.state.json.instance.id.is.missing = ungültiger lokaler Linkstatus: { $state_file } { $identity_key } fehlt

journal.setup.identity.state.state.json.locked.at.is.missing = ungültiger lokaler Linkstatus: { $state_file } { $locked_key } fehlt

journal.setup.identity.state.state.json.must.be.an.object = ungültiger lokaler Linkstatus: { $state_file } muss ein Objekt sein

journal.setup.identity.uncertain = diese Installation konnte nicht überprüft werden.{ $paragraph }Details: { $error }{ $paragraph }die Ersteinrichtung konnte nicht erkennen, zu welcher Installation die Kommandozeilenwerkzeuge oder die Hintergrunddienste gehören. lass sie an ihrem Ort und nimm diese Details in eine Support-Anfrage auf.

journal.setup.identity.windows = diese Installation ließ sich nicht überprüfen.{ $paragraph }Details: { $error }{ $paragraph }zur Wiederherstellung führe zuerst `{ $uninstall }` aus. schlägt das fehl, halte hier an und nimm diese Details in eine Support-Anfrage auf. gelingt es, führe diese Befehle in { $shell } aus und dann erneut `{ $setup }`:{ $commands }{ $paragraph }dein Journal selbst ist unberührt. keines davon hält deine Erinnerungen.

journal.setup.installer.cleanup.failed = Bereinigung der Zulassung des Installationsprogramms ist nicht gelungen: { $error }

journal.setup.installer.control.timed.out = Zeitüberschreitung bei der Steuerung des Installationsprogramms

journal.setup.installer.control.unavailable = Steuerung des Installationsprogramms nicht verfügbar

journal.setup.installer.directory.unavailable = Installationsverzeichnis nicht verfügbar

journal.setup.installer.exited = das Installationsprogramm wurde vor der Zulassung beendet ({ $code })

journal.setup.installer.identity.unavailable = Identität des Installationsprogramms nicht verfügbar

journal.setup.installer.job.authority = Steuerung des Job-Objekts des Installationsprogramms nicht verfügbar

journal.setup.installer.job.cleanup = Bereinigung des Job-Objekts des Installationsprogramms fehlgeschlagen: { $error }

journal.setup.installer.lease.busy = Sperre des Installationsprogramms ist belegt

journal.setup.installer.process.identity.invalid = Prozessidentität des Installationsprogramms ungültig

journal.setup.installer.process.identity.unavailable = Prozessidentität des Installationsprogramms nicht verfügbar

journal.setup.installer.process.observation.unavailable = Prozessbeobachtung des Installationsprogramms nicht verfügbar

journal.setup.installer.registry.unavailable = Register des Installationsprogramms nicht verfügbar

journal.setup.installer.still.running = Installationsprogramm läuft noch

journal.setup.installer.stopped = Installationsprogramm wurde gestoppt

journal.setup.installer.timed.out = Zeitüberschreitung bei der Zulassung des Installationsprogramms

journal.setup.installer.tree.not.reaped = Prozessbaum konnte nicht vollständig bereinigt werden: { $reason }; verbleibende Prozesse={ $survivors }

journal.setup.journal.aborted = Ersteinrichtung gestoppt

journal.setup.journal.existing = { $setup }: kann im nicht-interaktiven Modus nicht fortfahren - { $path } enthält bereits Journaldaten.{ $line }Die Ersteinrichtung übernimmt ein vorhandenes Journal nicht automatisch.{ $paragraph }Versuch es mit einem dieser Befehle:{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }Für den interaktiven Modus:{ $indent }{ $verb }{ $paragraph }Führe { $explain } für die ganze Schrittliste aus.

journal.setup.journal.existing.installer = { $setup }: kann im nicht-interaktiven Modus nicht fortfahren - { $path } enthält schon Journal-Daten.{ $line }Die Ersteinrichtung übernimmt ein vorhandenes Journal nicht automatisch.{ $paragraph }Versuch es mit einem dieser Befehle:{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }Für den interaktiven Modus:{ $indent }{ $verb }{ $paragraph }Nach jedem davon denselben { $installer }-Befehl erneut ausführen, um die Installation abzuschließen.{ $paragraph }Führe { $explain } für die vollständige Schrittliste aus.

journal.setup.journal.path.file = unter { $path } ein Verzeichnis erwartet, eine reguläre Datei erhalten. Erneut mit { $option }.

journal.setup.login.help = automatisch starten, nachdem du dich am Computer deines Journals angemeldet hast.

journal.setup.login.label = dein Journal starten, wenn du dich anmeldest

journal.setup.mark.error = die mark deines Journals ließ sich nicht laden. versuch es noch einmal.

journal.setup.mark.help = eine eindeutige mark für dein Journal. wenn du ein Telefon oder einen anderen Computer koppelst, erscheint sie auch dort, damit du sie prüfen kannst.

journal.setup.mark.permanence = wenn du fortfährst, bleibt dies dauerhaft die mark deines Journals.

journal.setup.mark.title = die mark deines Journals

journal.setup.mark.try.another = eine andere versuchen

journal.setup.name.error.invalid = gib deinen Namen als reinen Text ein.

journal.setup.name.error.path = gib einen Namen ein, keinen Dateipfad.

journal.setup.name.error.placeholder = gib einen Namen ein, mit dem du angesprochen wirst, keine allgemeine Bezeichnung. dein Journal verwendet ihn, um dich von anderen zu unterscheiden.

journal.setup.name.error.required = gib den Namen ein, den dein Journal verwenden soll.

journal.setup.name.help = dein Journal verwendet diesen Namen in Zusammenfassungen und Transkripten sowie um zu erkennen, welche Stimme deine ist. du kannst ihn jederzeit in den Einstellungen ändern.

journal.setup.name.label = dein Name

journal.setup.name.placeholder = Vorname oder wie du genannt wirst

journal.setup.refusal.action.is.required = Aktion ist erforderlich

journal.setup.refusal.attempt.id.is.required = { $attempt_id_value } ist erforderlich

journal.setup.refusal.bad.request = Ungültige Anfrage

journal.setup.refusal.choice.is.required = Auswahl ist erforderlich

journal.setup.refusal.choose.local.thinking.before.starting.its.download = wähle lokales Denken, bevor du seinen Download startest

journal.setup.refusal.choose.thinking.before.finishing.setup = wähle Denken, bevor du die Ersteinrichtung abschließt

journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model = entferne zuerst deine eigene Adresse, um das mitgelieferte lokale Modell zu starten.

journal.setup.refusal.conflict = Konflikt

journal.setup.refusal.forbidden = Verboten

journal.setup.refusal.identity.proposal.conflict = Konflikt beim Identitätsvorschlag

journal.setup.refusal.internal.server.error = Interner Serverfehler

journal.setup.refusal.invalid.timezone = ungültige Zeitzone

journal.setup.refusal.journal.id.already.locked = Journal-ID ist bereits gesperrt

journal.setup.refusal.journal.id.must.be.locked.before.setup.can.finish = Journal-ID muss vor dem Ende der Ersteinrichtung gesperrt sein

journal.setup.refusal.lane.must.be.one.of.byo.confidential.local = lane muss eines davon sein: { $byo_value }, confidential, local

journal.setup.refusal.local.thinking.is.not.available.on.your.journal.s.computer = lokales Denken ist auf dem Computer deines Journals nicht verfügbar

journal.setup.refusal.malformed.json.request = fehlerhafte JSON-Anfrage

journal.setup.refusal.malformed.lock.request = fehlerhafte Sperranforderung

journal.setup.refusal.not.found = nicht gefunden

journal.setup.refusal.owner.identity.failed = dein Profil für das Journal konnte nicht gespeichert werden

journal.setup.refusal.proposal.id.is.required = { $proposal_id_value } ist erforderlich

journal.setup.refusal.retention.days.must.be.a.positive.integer = retention_days muss eine positive ganze Zahl sein

journal.setup.refusal.retry.continues.the.same.backup.restore = ein erneuter Versuch setzt dieselbe Wiederherstellung der Sicherung fort.

journal.setup.refusal.service.unavailable = Dienst nicht verfügbar

journal.setup.refusal.settings.lock.unavailable = Einstellungssperre nicht verfügbar

journal.setup.refusal.settings.read.failed = Einstellungen ließen sich nicht lesen

journal.setup.refusal.settings.write.failed = Einstellungen konnten nicht gespeichert werden

journal.setup.refusal.setup.routes.require.a.localhost.connection = Ersteinrichtungsrouten brauchen eine localhost-Verbindung

journal.setup.refusal.setup.target.use.was.refused = Nutzung des Ersteinrichtungsziels abgelehnt

journal.setup.refusal.speech.recognition.needs.repair = Spracherkennung muss repariert werden

journal.setup.refusal.the.restore.didn.t.complete = die Wiederherstellung wurde nicht abgeschlossen

journal.setup.refusal.thinking.choice.is.required.before.setup.can.finish = Wahl fürs Denken nötig, bevor die Ersteinrichtung fertig werden kann

journal.setup.refusal.thinking.download.could.not.start = das Herunterladen fürs Denken konnte nicht starten

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.finish.setup = dieses Journal wird noch wiederhergestellt. du kannst die Ersteinrichtung noch nicht abschließen.

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.use = dieses Journal wird noch wiederhergestellt und ist noch nicht einsatzbereit.

journal.setup.refusal.this.journal.isn.t.ready.to.use = dieses Journal ist noch nicht einsatzbereit.

journal.setup.refusal.unknown.action = unbekannte Aktion

journal.setup.refusal.unknown.thinking.choice = unbekannte Wahl fürs Denken

journal.setup.refusal.whole.journal.restore.is.pending = die Wiederherstellung des gesamten Journals steht noch aus

journal.setup.refusal.your.journal.s.identity.couldn.t.be.set.up = die Identität deines Journals ließ sich nicht einrichten.

journal.setup.refusal.your.journal.settings.could.not.be.read = deine Journal-Einstellungen konnten nicht gelesen werden

journal.setup.refusal.your.thinking.choice.changed.review.it.before.trying.again = deine Wahl beim Denken hat sich geändert; prüfe sie vor einem erneuten Versuch

journal.setup.refusal.your.thinking.settings.changed.open.thinking.to.choose.what.to.use = Einstellungen fürs Denken geändert. öffne Denken und wähle, was du nutzen willst

journal.setup.service.failed = Dienststart ist nicht gelungen (exit { $status })

journal.setup.speech.cannot.start = Start der Spracherkennungsinstallation fehlgeschlagen

journal.setup.speech.check.progress = prüfe gleich den Fortschritt der Spracherkennung.

journal.setup.speech.retry.unavailable = die Installation der Spracherkennung lässt sich nicht erneut starten.

journal.setup.speech.starting = Installation der Spracherkennung startet

journal.setup.speech.unavailable = erneuter Versuch nicht verfügbar

journal.setup.step.exit = { $step }-Schritt wurde mit Code { $status } beendet

journal.setup.step.failed = Schritt fehlgeschlagen

journal.setup.step.timeout = { $step }-Schritt hat nach { $seconds } s die Zeit überschritten

journal.setup.step.warning = Schrittwarnung

journal.setup.thinking.change = ändern

journal.setup.thinking.check.unknown = lokale Ersteinrichtung ließ sich nicht prüfen.

journal.setup.thinking.choose.later = wähle das Denken, wenn du bereit bist. dein Journal behält bis dahin alles.

journal.setup.thinking.default.line = auf dem Computer deines Journals · { $size }

journal.setup.thinking.later = später entscheiden

journal.setup.thinking.size.unknown = Downloadgröße nicht verfügbar

journal.setup.welcome.body = die { $platform_name }-App nimmt entgegen, was du mit ihr teilst, und alles davon geht in dein Journal.

journal.setup.welcome.title = willkommen bei { $platform_name }.

journal.setup.wrapper.legacy = der Dienst startet weiterhin über { $path }

journal.setup.wrapper.legacy.retry = die Ersteinrichtung entfernt diesen Wrapper, sobald der Dienst über { $path } startet.

journal.setup.wrapper.provision = { $command }-Wrapper ließ sich unter { $path } nicht bereitstellen ({ $kind }: { $error })

journal.setup.wrapper.provision.remedy = korrigiere die Berechtigungen für ~/.local/bin und führe `solstone journal setup` erneut aus, oder rufe solstone direkt aus der Laufzeitumgebung auf

journal.setup.wrapper.retire.failed = die Befehlszeilenwerkzeuge der älteren Version ließen sich nicht entfernen: { $error }

journal.setup.wrapper.retry = die Ersteinrichtung versucht es beim nächsten Mal erneut.

journal.window.access.notice.removed.body = hat keinen Zugriff mehr.

journal.window.access.notice.still.body = hat weiterhin Zugriff.

journal.window.body.accessible.name.body.views = Körperansichten

journal.window.body.accessible.name.close = schließen

journal.window.body.accessible.name.days.your.journal.holds.body.data = Tage, an denen dein Journal Körperdaten speichert

journal.window.body.accessible.name.empty.day = leerer Tag

journal.window.body.button.label.delete = löschen

journal.window.body.count.day = { $quantity ->
        [one] { $count } Tag
       *[other] { $count } Tage
    }

journal.window.body.count.entry = { $quantity ->
        [one] { $count } Eintrag
       *[other] { $count } Einträge
    }

journal.window.body.count.interval = { $quantity ->
    [one] { $count } Intervall
   *[other] { $count } Intervalle
}

journal.window.body.count.reading = { $quantity ->
    [one] { $count } Messwert
   *[other] { $count } Messwerte
}

journal.window.body.date.clock.afternoon = { $hour }:{ $minute } nachm.

journal.window.body.date.clock.morning = { $hour }:{ $minute } vorm.

journal.window.body.date.clock.range = { $first_clock }–{ $last_clock }

journal.window.body.date.full = {$day}.{ $slot1 }{$month}{ $slot2 }{$year}

journal.window.body.date.month.year = {$month}{ $slot1 }{$year}

journal.window.body.date.time.before = {$date},{ $slot1 }{$time}

journal.window.body.date.with.clock = {$day}.{ $slot1 }{$month}{ $slot2 }{$year},{ $slot3 }{$time}

journal.window.body.day.invalid = dieser Tag konnte nicht verwendet werden.

journal.window.body.day.invalid.detail = Ungültiger Tag

journal.window.body.day.nearby.with.data = benachbarte Tage mit Daten: { $nearby_days }

journal.window.body.document.dated = für dieses Datum: { $name } { $value }

journal.window.body.document.dated.list = { $quantity ->
    [one] Tagesdokument von { $source } für dieses Datum: { $leading } und { $last }
   *[other] Tagesdokumente von { $source } für dieses Datum: { $leading } und { $last }
}

journal.window.body.document.dated.one = { $quantity ->
    [one] Tagesdokument von { $source } für dieses Datum: { $last }
   *[other] Tagesdokumente von { $source } für dieses Datum: { $last }
}

journal.window.body.document.experience.continuing.generic = Erlebnis läuft weiter: { $name }, { $start } bis { $end }

journal.window.body.document.experience.continuing.generic.recorder = Erlebnis läuft weiter: { $name }, { $start } bis { $end } ({ $recorder })

journal.window.body.document.experience.continuing.named = { $kind } läuft weiter: { $name }, { $start } bis { $end }

journal.window.body.document.experience.continuing.named.recorder = { $kind } läuft weiter: { $name }, { $start } bis { $end } ({ $recorder })

journal.window.body.document.experience.generic = Erlebnis: { $name }, { $start } bis { $end }

journal.window.body.document.experience.generic.recorder = Erlebnis: { $name }, { $start } bis { $end } ({ $recorder })

journal.window.body.document.experience.generic.recorder.words = Erlebnis: { $name }, { $start } bis { $end } ({ $recorder }): { $words }

journal.window.body.document.experience.generic.words = Erlebnis: { $name }, { $start } bis { $end }: { $words }

journal.window.body.document.experience.named = { $kind }: { $name }, { $start } bis { $end }

journal.window.body.document.experience.named.recorder = { $kind }: { $name }, { $start } bis { $end } ({ $recorder })

journal.window.body.document.experience.named.recorder.words = { $kind }: { $name }, { $start } bis { $end } ({ $recorder }): { $words }

journal.window.body.document.experience.named.words = { $kind }: { $name }, { $start } bis { $end }: { $words }

journal.window.body.document.heading = Körper am { $weekday }, { $day }. { $month } { $year }

journal.window.body.document.heading.raw = Körper am { $day }

journal.window.body.document.tally.count.plain.at = { $quantity ->
    [one] { $name }: { $count } Intervall, { $start }
   *[other] { $name }: { $count } Intervalle, { $start }
}

journal.window.body.document.tally.count.plain.count = { $quantity ->
    [one] { $name }: { $count } Intervall
   *[other] { $name }: { $count } Intervalle
}

journal.window.body.document.tally.count.plain.range = { $quantity ->
    [one] { $name }: { $count } Intervall, { $start } bis { $end }
   *[other] { $name }: { $count } Intervalle, { $start } bis { $end }
}

journal.window.body.document.tally.count.recorder.at = { $quantity ->
    [one] { $name }: { $count } Intervall, { $start } ({ $recorder })
   *[other] { $name }: { $count } Intervalle, { $start } ({ $recorder })
}

journal.window.body.document.tally.count.recorder.count = { $quantity ->
    [one] { $name }: { $count } Intervall ({ $recorder })
   *[other] { $name }: { $count } Intervalle ({ $recorder })
}

journal.window.body.document.tally.count.recorder.range = { $quantity ->
    [one] { $name }: { $count } Intervall, { $start } bis { $end } ({ $recorder })
   *[other] { $name }: { $count } Intervalle, { $start } bis { $end } ({ $recorder })
}

journal.window.body.document.tally.count.value.plain.at =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Intervall, { $start }
       *[other] { $name }: { $value }, { $count } Intervalle, { $start }
    }

journal.window.body.document.tally.count.value.plain.count =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Intervall
       *[other] { $name }: { $value }, { $count } Intervalle
    }

journal.window.body.document.tally.count.value.plain.range =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Intervall, { $start } bis { $end }
       *[other] { $name }: { $value }, { $count } Intervalle, { $start } bis { $end }
    }

journal.window.body.document.tally.count.value.recorder.at =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Intervall, { $start } ({ $recorder })
       *[other] { $name }: { $value }, { $count } Intervalle, { $start } ({ $recorder })
    }

journal.window.body.document.tally.count.value.recorder.count =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Intervall ({ $recorder })
       *[other] { $name }: { $value }, { $count } Intervalle ({ $recorder })
    }

journal.window.body.document.tally.count.value.recorder.range =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Intervall, { $start } bis { $end } ({ $recorder })
       *[other] { $name }: { $value }, { $count } Intervalle, { $start } bis { $end } ({ $recorder })
    }

journal.window.body.document.tally.logged.owner.at = { $quantity ->
    [one] { $name }: { $count } Eintrag, { $start } (eingetragen von der Person, der das Journal gehört)
   *[other] { $name }: { $count } Einträge, { $start } (eingetragen von der Person, der das Journal gehört)
}

journal.window.body.document.tally.logged.owner.count = { $quantity ->
    [one] { $name }: { $count } Eintrag (eingetragen von der Person, der das Journal gehört)
   *[other] { $name }: { $count } Einträge (eingetragen von der Person, der das Journal gehört)
}

journal.window.body.document.tally.logged.owner.range = { $quantity ->
    [one] { $name }: { $count } Eintrag, { $start } bis { $end } (eingetragen von der Person, der das Journal gehört)
   *[other] { $name }: { $count } Einträge, { $start } bis { $end } (eingetragen von der Person, der das Journal gehört)
}

journal.window.body.document.tally.logged.owner.recorder.at = { $quantity ->
    [one] { $name }: { $count } Eintrag, { $start } (in { $recorder } eingetragen von der Person, der das Journal gehört)
   *[other] { $name }: { $count } Einträge, { $start } (in { $recorder } eingetragen von der Person, der das Journal gehört)
}

journal.window.body.document.tally.logged.owner.recorder.count = { $quantity ->
    [one] { $name }: { $count } Eintrag (in { $recorder } eingetragen von der Person, der das Journal gehört)
   *[other] { $name }: { $count } Einträge (in { $recorder } eingetragen von der Person, der das Journal gehört)
}

journal.window.body.document.tally.logged.owner.recorder.range = { $quantity ->
    [one] { $name }: { $count } Eintrag, { $start } bis { $end } (in { $recorder } eingetragen von der Person, der das Journal gehört)
   *[other] { $name }: { $count } Einträge, { $start } bis { $end } (in { $recorder } eingetragen von der Person, der das Journal gehört)
}

journal.window.body.document.tally.logged.plain.at = { $quantity ->
    [one] { $name }: { $count } Eintrag, { $start }
   *[other] { $name }: { $count } Einträge, { $start }
}

journal.window.body.document.tally.logged.plain.count = { $quantity ->
    [one] { $name }: { $count } Eintrag
   *[other] { $name }: { $count } Einträge
}

journal.window.body.document.tally.logged.plain.range = { $quantity ->
    [one] { $name }: { $count } Eintrag, { $start } bis { $end }
   *[other] { $name }: { $count } Einträge, { $start } bis { $end }
}

journal.window.body.document.tally.logged.recorder.at = { $quantity ->
    [one] { $name }: { $count } Eintrag, { $start } (aufgezeichnet von { $recorder })
   *[other] { $name }: { $count } Einträge, { $start } (aufgezeichnet von { $recorder })
}

journal.window.body.document.tally.logged.recorder.count = { $quantity ->
    [one] { $name }: { $count } Eintrag (aufgezeichnet von { $recorder })
   *[other] { $name }: { $count } Einträge (aufgezeichnet von { $recorder })
}

journal.window.body.document.tally.logged.recorder.range = { $quantity ->
    [one] { $name }: { $count } Eintrag, { $start } bis { $end } (aufgezeichnet von { $recorder })
   *[other] { $name }: { $count } Einträge, { $start } bis { $end } (aufgezeichnet von { $recorder })
}

journal.window.body.document.tally.reading.plain.at = { $quantity ->
    [one] { $name }: { $count } Messwert, { $start }
   *[other] { $name }: { $count } Messwerte, { $start }
}

journal.window.body.document.tally.reading.plain.count = { $quantity ->
    [one] { $name }: { $count } Messwert
   *[other] { $name }: { $count } Messwerte
}

journal.window.body.document.tally.reading.plain.range = { $quantity ->
    [one] { $name }: { $count } Messwert, { $start } bis { $end }
   *[other] { $name }: { $count } Messwerte, { $start } bis { $end }
}

journal.window.body.document.tally.reading.recorder.at = { $quantity ->
    [one] { $name }: { $count } Messwert, { $start } ({ $recorder })
   *[other] { $name }: { $count } Messwerte, { $start } ({ $recorder })
}

journal.window.body.document.tally.reading.recorder.count = { $quantity ->
    [one] { $name }: { $count } Messwert ({ $recorder })
   *[other] { $name }: { $count } Messwerte ({ $recorder })
}

journal.window.body.document.tally.reading.recorder.range = { $quantity ->
    [one] { $name }: { $count } Messwert, { $start } bis { $end } ({ $recorder })
   *[other] { $name }: { $count } Messwerte, { $start } bis { $end } ({ $recorder })
}

journal.window.body.document.tally.reading.value.plain.at =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Messung, { $start }
       *[other] { $name }: { $value }, { $count } Messungen, { $start }
    }

journal.window.body.document.tally.reading.value.plain.count =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Messung
       *[other] { $name }: { $value }, { $count } Messungen
    }

journal.window.body.document.tally.reading.value.plain.range =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Messung, { $start } bis { $end }
       *[other] { $name }: { $value }, { $count } Messungen, { $start } bis { $end }
    }

journal.window.body.document.tally.reading.value.recorder.at =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Messung, { $start } ({ $recorder })
       *[other] { $name }: { $value }, { $count } Messungen, { $start } ({ $recorder })
    }

journal.window.body.document.tally.reading.value.recorder.count =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Messung ({ $recorder })
       *[other] { $name }: { $value }, { $count } Messungen ({ $recorder })
    }

journal.window.body.document.tally.reading.value.recorder.range =
    { $quantity ->
       [one] { $name }: { $value }, { $count } Messung, { $start } bis { $end } ({ $recorder })
       *[other] { $name }: { $value }, { $count } Messungen, { $start } bis { $end } ({ $recorder })
    }

journal.window.body.document.tally.stage.plain.at = { $quantity ->
    [one] Schlafphase { $name }: { $count } Intervall, { $start }
   *[other] Schlafphase { $name }: { $count } Intervalle, { $start }
}

journal.window.body.document.tally.stage.plain.count = { $quantity ->
    [one] Schlafphase { $name }: { $count } Intervall
   *[other] Schlafphase { $name }: { $count } Intervalle
}

journal.window.body.document.tally.stage.plain.range = { $quantity ->
    [one] Schlafphase { $name }: { $count } Intervall, { $start } bis { $end }
   *[other] Schlafphase { $name }: { $count } Intervalle, { $start } bis { $end }
}

journal.window.body.document.tally.stage.recorder.at = { $quantity ->
    [one] Schlafphase { $name }: { $count } Intervall, { $start } ({ $recorder })
   *[other] Schlafphase { $name }: { $count } Intervalle, { $start } ({ $recorder })
}

journal.window.body.document.tally.stage.recorder.count = { $quantity ->
    [one] Schlafphase { $name }: { $count } Intervall ({ $recorder })
   *[other] Schlafphase { $name }: { $count } Intervalle ({ $recorder })
}

journal.window.body.document.tally.stage.recorder.range = { $quantity ->
    [one] Schlafphase { $name }: { $count } Intervall, { $start } bis { $end } ({ $recorder })
   *[other] Schlafphase { $name }: { $count } Intervalle, { $start } bis { $end } ({ $recorder })
}

journal.window.body.document.tally.stage.value.plain.at =
    { $quantity ->
       [one] Schlafphase { $name }: { $value }, { $count } Intervall, { $start }
       *[other] Schlafphase { $name }: { $value }, { $count } Intervalle, { $start }
    }

journal.window.body.document.tally.stage.value.plain.count =
    { $quantity ->
       [one] Schlafphase { $name }: { $value }, { $count } Intervall
       *[other] Schlafphase { $name }: { $value }, { $count } Intervalle
    }

journal.window.body.document.tally.stage.value.plain.range =
    { $quantity ->
       [one] Schlafphase { $name }: { $value }, { $count } Intervall, { $start } bis { $end }
       *[other] Schlafphase { $name }: { $value }, { $count } Intervalle, { $start } bis { $end }
    }

journal.window.body.document.tally.stage.value.recorder.at =
    { $quantity ->
       [one] Schlafphase { $name }: { $value }, { $count } Intervall, { $start } ({ $recorder })
       *[other] Schlafphase { $name }: { $value }, { $count } Intervalle, { $start } ({ $recorder })
    }

journal.window.body.document.tally.stage.value.recorder.count =
    { $quantity ->
       [one] Schlafphase { $name }: { $value }, { $count } Intervall ({ $recorder })
       *[other] Schlafphase { $name }: { $value }, { $count } Intervalle ({ $recorder })
    }

journal.window.body.document.tally.stage.value.recorder.range =
    { $quantity ->
       [one] Schlafphase { $name }: { $value }, { $count } Intervall, { $start } bis { $end } ({ $recorder })
       *[other] Schlafphase { $name }: { $value }, { $count } Intervalle, { $start } bis { $end } ({ $recorder })
    }

journal.window.body.document.words.owner = in den Worten der Person, der das Journal gehört: { $words }

journal.window.body.document.words.source = in den Worten der Quelle: { $words }

journal.window.body.empty.workouts.import.resources = wenn dein Journal auf einem Computer läuft, kannst du auch einen Export von Apple Health in der Ansicht Import oder Daten von Oura über die Befehlszeile dieses Computers hereinholen. { $docs_link_start }über den Import von Körperdaten lesen{ $docs_link_end }.

journal.window.body.error.day.detail = Ungültiger Tag

journal.window.body.error.day.invalid = dieser Tag konnte nicht verwendet werden.

journal.window.body.error.hidden.body = Anfrageinhalt muss ein JSON-Objekt sein

journal.window.body.error.hidden.days.empty = days muss mindestens einen Tag enthalten

journal.window.body.error.hidden.days.list = days muss eine Liste von Tagen sein

journal.window.body.error.hidden.hidden = hidden muss true oder false sein

journal.window.body.error.hidden.unreadable = dein Journal kann nicht lesen, welche Tage du ausgeblendet hast.

journal.window.body.error.hidden.unreadable.detail = die ausgeblendeten Tage mit Körperdaten können nicht gelesen werden

journal.window.body.error.hidden.unsaved = diese Änderung konnte nicht gespeichert werden.

journal.window.body.error.invalid.request = einer dieser Werte konnte nicht verwendet werden.

journal.window.body.error.limit.integer = das Limit muss eine ganze Zahl sein

journal.window.body.error.limit.minimum = limit muss mindestens 1 sein

journal.window.body.error.month.invalid = Ungültiger Monat

journal.window.body.error.unreadable = die Ansicht Körper konnte dein Journal nicht lesen.

journal.window.body.error.window.bounds = für das Zeitfenster müssen from und to gültige ISO-Zeitstempel sein.

journal.window.body.error.window.order = Fensterende muss nach dem Fensteranfang liegen.

journal.window.body.error.window.span = { $quantity ->
    [one] Das Zeitfenster darf höchstens { $maximum_days } Tag umfassen.
   *[other] Das Zeitfenster darf höchstens { $maximum_days } Tage umfassen.
}

journal.window.body.experience.continuing.generic = Erlebnis geht weiter

journal.window.body.experience.continuing.named = { $experience_kind } geht weiter

journal.window.body.experience.fallback = Erlebnis

journal.window.body.grid.empty = {$date}{ $slot1 }· hier ist nichts

journal.window.body.grid.held = {$date}{ $slot1 }· in einem früheren Import gespeichert

journal.window.body.grid.held.month = {$date}{ $slot1 }· in einem Monat aus einem früheren Import

journal.window.body.grid.hidden = {$date}{ $slot1 }· du hast diesen Tag ausgeblendet

journal.window.body.grid.source.all = { $date } · { $slot1 }, { $slot2 } und { $slot3 }

journal.window.body.grid.source.apple = { $date } · { $slot1 }

journal.window.body.grid.source.apple.oura = { $date } · { $slot1 } und { $slot2 }

journal.window.body.grid.source.apple.strava = { $date } · { $slot1 } und { $slot2 }

journal.window.body.grid.source.list = { $date } · { $sources }

journal.window.body.grid.source.oura = { $date } · { $slot1 }

journal.window.body.grid.source.oura.strava = { $date } · { $slot1 } und { $slot2 }

journal.window.body.grid.source.strava = { $date } · { $slot1 }

journal.window.body.hide.copy.grid.foot.striped.days.are.ones.you.hid = gestreifte Tage sind die, die du ausgeblendet hast.

journal.window.body.hide.copy.hide.failed.couldn.t.hide.this.day.nothing = dieser Tag konnte nicht ausgeblendet werden. nichts hat sich geändert.

journal.window.body.hide.copy.hide.hide.this.day = diesen Tag ausblenden

journal.window.body.hide.copy.mark.head.you.hid.this.day.s.body = du hast die Körperdaten dieses Tages ausgeblendet

journal.window.body.hide.copy.mark.line1.it.s.still.in.your.journal = sie sind noch in deinem Journal, und sie bleiben ausgeblendet, wenn du sie erneut importierst oder abgleichst.

journal.window.body.hide.copy.mark.line2.search.and.the.activities.page.leave = die Suche und die Ansicht Aktivitäten lassen sie aus, und verbundene Agenten können sie nicht erreichen. eine Nacht, die an diesem Tag beginnt, wird mit ihnen ausgeblendet, auch nach Mitternacht.

journal.window.body.hide.copy.mark.unhide.unhide.this.day = diesen Tag wieder einblenden

journal.window.body.hide.copy.no.answer.your.journal.didn.t.answer = dein Journal hat nicht geantwortet

journal.window.body.hide.copy.receipt.message.it.stays.hidden.when.you.import = sie bleiben ausgeblendet, wenn du sie erneut importierst oder abgleichst.

journal.window.body.hide.copy.receipt.no.search.search.and.connected.agents.may.still = die Suche und verbundene Agenten können sie noch finden.

journal.window.body.hide.copy.try.again.try.again = erneut versuchen

journal.window.body.hide.copy.unhide.failed.couldn.t.unhide.this.day.nothing = dieser Tag ließ sich nicht wieder einblenden. nichts hat sich geändert.

journal.window.body.hide.copy.unhide.unhide = wieder einblenden

journal.window.body.hide.copy.unreadable.your.journal.can.t.read.which = dein Journal kann nicht lesen, welche Tage du ausgeblendet hast. hier sind alle sichtbar und lassen sich nicht ein- oder ausblenden. Suche und verbundene Agenten lassen bis dahin alle deine Körperdaten aus.

journal.window.body.hide.data.from.day = Körperdaten von { $day } ausblenden

journal.window.body.hide.data.receipt = Körperdaten von { $day } sind ausgeblendet.

journal.window.body.hide.previous.day.carryover = der Rest einer Nacht oder eines Trainings von { $hidden_day_link }, einem Tag, den du ausgeblendet hast, ist hier auch ausgeblendet.

journal.window.body.import.again.apple.health = importiere es erneut aus einem neuen Export von Apple Health.

journal.window.body.import.again.dexcom = es gibt jetzt kein Importprogramm für Dexcom Clarity, also bleibt es, wie es ist.

journal.window.body.import.again.oura = importiere erneut aus deinem Oura-Konto, um es hereinzubringen.

journal.window.body.import.old.day = ein früherer Import aus{ $slot1 }{$source}{ $slot2 }enthält die Körperdaten dieses Tages. sie werden hier nicht gelesen.{ $slot3 }{$action}

journal.window.body.import.old.listing = {$source}{ $slot1 }von{ $slot2 }{$span}, behalten, aber hier nicht gelesen.{ $slot3 }{$action}

journal.window.body.import.old.month = ein früherer Import aus{ $slot1 }{$source}{ $slot2 }hält Körperdaten für{ $slot3 }{$month}, behalten, aber hier nicht gelesen, deshalb erscheinen sie auf dieser Seite nicht.{ $slot4 }{$action}

journal.window.body.import.progress.running.days = { $total_quantity ->
    [one] { $done_quantity ->
        [one] läuft noch: { $done_days } von { $total_days } Tag erledigt.
       *[other] läuft noch: { $done_days } von { $total_days } Tag erledigt.
    }
   *[other] { $done_quantity ->
        [one] läuft noch: { $done_days } von { $total_days } Tagen erledigt.
       *[other] läuft noch: { $done_days } von { $total_days } Tagen erledigt.
    }
}

journal.window.body.import.progress.running.empty = läuft noch, und noch ist nichts gespeichert.

journal.window.body.import.progress.running.entries = { $quantity ->
    [one] läuft noch: { $entry_count } Eintrag bisher gelesen.
   *[other] läuft noch: { $entry_count } Einträge bisher gelesen.
}

journal.window.body.import.progress.stopped.days = { $total_quantity ->
    [one] { $done_quantity ->
        [one] vorzeitig gestoppt: { $done_days } von { $total_days } Tag erledigt.
       *[other] vorzeitig gestoppt: { $done_days } von { $total_days } Tag erledigt.
    }
   *[other] { $done_quantity ->
        [one] vorzeitig gestoppt: { $done_days } von { $total_days } Tagen erledigt.
       *[other] vorzeitig gestoppt: { $done_days } von { $total_days } Tagen erledigt.
    }
}

journal.window.body.import.progress.stopped.empty = vorzeitig gestoppt, und noch ist nichts gespeichert.

journal.window.body.import.progress.stopped.entries = { $quantity ->
    [one] vorzeitig gestoppt: { $entry_count } Eintrag bisher gelesen.
   *[other] vorzeitig gestoppt: { $entry_count } Einträge bisher gelesen.
}

journal.window.body.import.span.counted.days = { $quantity ->
    [one] { $first } bis { $last }, { $count } Tag
   *[other] { $first } bis { $last }, { $count } Tage
}

journal.window.body.import.span.counted.months = { $quantity ->
    [one] { $first } bis { $last } ({ $count } Monat)
   *[other] { $first } bis { $last } ({ $count } Monate)
}

journal.window.body.import.span.month = {$month}{ $slot1 }(monatsweise)

journal.window.body.import.span.unknown = eine unbekannte Spanne

journal.window.body.link.label.body.overview = Körperüberblick →

journal.window.body.link.label.body.overview.variant2 = ← Körperüberblick

journal.window.body.link.label.body.overview.variant3 = Körperüberblick

journal.window.body.logged.who.by = du, in{ $slot1 }{$source}

journal.window.body.logged.who.you = du

journal.window.body.message.it.may.already.be.back.in = es ist vielleicht schon wieder in deinem Journal. neu laden, um zu prüfen.

journal.window.body.message.it.may.already.be.erased.reload = es ist vielleicht schon endgültig gelöscht. lade neu, um zu prüfen.

journal.window.body.message.it.may.already.be.in.the = es kann schon im Papierkorb liegen. lade neu, um zu prüfen.

journal.window.body.message.it.s.back.in.your.journal = es ist wieder in deinem Journal.

journal.window.body.message.it.s.in.the.trash.you = es ist im Papierkorb. du kannst es von dort noch einmal versuchen.

journal.window.body.message.it.s.still.in.the.trash = es ist immer noch im Papierkorb. du kannst es von dort noch einmal versuchen.

journal.window.body.message.it.s.still.in.your.journal = es ist immer noch in deinem Journal.

journal.window.body.section.heading.counts = Anzahl

journal.window.body.section.heading.earlier.imports.kept.but.not.read = frühere Importe, gespeichert und hier nicht gelesen

journal.window.body.section.heading.every.day.held = alle gespeicherten Tage

journal.window.body.section.heading.for.this.date = für dieses Datum

journal.window.body.section.heading.imports = Importe

journal.window.body.section.heading.logged = eingetragen

journal.window.body.section.heading.readings = Messwerte

journal.window.body.section.heading.sources.held = gespeicherte Quellen

journal.window.body.section.heading.strava = Strava

journal.window.body.sleep.stage = Schlafphase{ $slot1 }{$stage}

journal.window.body.status.text.couldn.t.load.body.day = Körperdaten für diesen Tag konnten nicht geladen werden

journal.window.body.status.text.couldn.t.load.your.body.data = deine Körperdaten konnten nicht geladen werden

journal.window.body.strava.commute = Arbeitsweg

journal.window.body.strava.distance = {$distance}{ $slot1 }km

journal.window.body.strava.duration.hours = {$hours}{ $slot1 }h

journal.window.body.strava.duration.minutes = {$minutes}{ $slot1 }min

journal.window.body.strava.duration.time = {$hours}{ $slot1 }h{ $slot2 }{$minutes}{ $slot3 }min

journal.window.body.strava.elevation = Höhengewinn{ $slot1 }{$metres}{ $slot2 }m

journal.window.body.strava.energy = {$value}{ $slot1 }kcal

journal.window.body.strava.heart = Puls Ø{ $slot1 }{$average}, max{ $slot2 }{$maximum}{ $slot3 }bpm

journal.window.body.strava.heart.average = Puls Ø{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.heart.maximum = max. Puls{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.manual = von Hand eingetragen

journal.window.body.strava.moving.hours = in Bewegung { $hours } h

journal.window.body.strava.moving.minutes = in Bewegung { $minutes } min

journal.window.body.strava.moving.time = in Bewegung { $hours } h { $minutes } min

journal.window.body.strava.power = Leistung Ø{ $slot1 }{$average}{ $slot2 }W, gewichtet{ $slot3 }{$weighted}{ $slot4 }W

journal.window.body.strava.power.average = mittlere Leistung{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.power.weighted = gewichtete Leistung{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.workout = Training

journal.window.body.title.couldn.t.erase.that.workout = dieses Training konnte nicht endgültig gelöscht werden

journal.window.body.title.couldn.t.move.that.to.the = das konnte nicht in den Papierkorb verschoben werden

journal.window.body.title.couldn.t.recover.that.workout = dieses Training konnte nicht wiederhergestellt werden

journal.window.body.title.delete.this.workout = dieses Training löschen?

journal.window.body.title.erase.this.workout.now = dieses Training jetzt endgültig löschen?

journal.window.body.title.moved.to.the.trash = in den Papierkorb verschoben

journal.window.body.title.workout.erased.from.your.journal = Training endgültig aus deinem Journal gelöscht

journal.window.body.title.workout.recovered = Training wiederhergestellt

journal.window.body.title.your.journal.didn.t.answer = dein Journal hat nicht geantwortet

journal.window.body.visible.text.nothing.for.this.day = nichts für diesen Tag.

journal.window.body.visible.text.part.of.this.day.couldn.t = ein Teil dieses Tages konnte nicht gelesen werden.

journal.window.body.visible.text.strava = · Strava

journal.window.body.visible.text.strava.variant2 = Strava

journal.window.body.window.explanation.your.body.brought.into.your.journal = dein Körper, in dein Journal gebracht.

journal.window.body.window.state.text.loading.body.data = Körperdaten werden geladen…

journal.window.body.window.state.text.loading.body.day = Körperdaten für diesen Tag werden geladen…

journal.window.body.workout.copy.again.importing.a.strava.download.again.brings = erneuter Import eines Strava-Downloads bringt dieses Training zurück. ein Tag, den du ausblendest, bleibt beim erneuten Import ausgeblendet.

journal.window.body.workout.copy.back.back = zurück

journal.window.body.workout.copy.cancel.cancel = abbrechen

journal.window.body.workout.copy.erase.now.erase.now = jetzt endgültig löschen

journal.window.body.workout.copy.move.to.trash.move.to.trash = in den Papierkorb verschieben

journal.window.body.workout.copy.open.trash.open.trash = Papierkorb öffnen

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and = es verlässt dein Journal jetzt und kann nicht wiederhergestellt werden.

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and.variant2 = es verlässt dein Journal jetzt, wartet im Papierkorb, dann wird es endgültig gelöscht. bis dahin kannst du es wiederherstellen.

journal.window.body.workout.copy.recover.recover = wiederherstellen

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from = Aktivitäten, Zusammenfassungen und Entitäten daraus, anderswo in deinem Journal, werden nicht endgültig gelöscht und können es noch erwähnen.

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from.variant2 = Aktivitäten, Zusammenfassungen und Entitäten, die anderswo in deinem Journal daraus erstellt wurden, bleiben, wo sie sind, und können es noch erwähnen.

journal.window.body.workout.delete.name = { $workout_name } löschen

journal.window.body.workout.strava.additional.count = { $quantity ->
        [one] mehr von Strava · { $count }
       *[other] mehr von Strava · { $count }
    }

journal.window.body.workout.strava.figures = Zahlen von Strava: { $figures }

journal.window.calendar.note.added = Kalendertermin hinzugefügt

journal.window.calendar.note.added.titled = Kalendertermin hinzugefügt: { $title }

journal.window.calendar.note.attendee.owner = { $name }, du

journal.window.calendar.note.attendee.pair = { $attendees }; { $attendee }

journal.window.calendar.note.attendee.status = { $name } ({ $status })

journal.window.calendar.note.calendar = Kalender: { $calendar }

journal.window.calendar.note.calendar.account = Kalender: { $calendar } ({ $account })

journal.window.calendar.note.changed = Kalendertermin geändert

journal.window.calendar.note.changed.titled = Kalendertermin geändert: { $title }

journal.window.calendar.note.date = { $weekday }, { $day }. { $month } { $year }

journal.window.calendar.note.invited = Eingeladen: { $attendees }

journal.window.calendar.note.invited.more = { $remaining ->
    [one] Eingeladen: { $attendees }; und { $remaining } weitere
   *[other] Eingeladen: { $attendees }; und { $remaining } weitere
}

journal.window.calendar.note.notes = Notizen: { $notes }

journal.window.calendar.note.recorded = Aufgezeichnet: { $date }, { $time } ({ $offset })

journal.window.calendar.note.removed = Kalendertermin entfernt

journal.window.calendar.note.removed.titled = Kalendertermin entfernt: { $title }

journal.window.calendar.note.repeats = Wiederholung: { $repeats }

journal.window.calendar.note.when.across.days = Wann: { $start_date }, { $start_time } bis { $end_date }, { $end_time }

journal.window.calendar.note.when.across.days.zoned = Wann: { $start_date }, { $start_time } bis { $end_date }, { $end_time } ({ $zone })

journal.window.calendar.note.when.all.day = Wann: { $date }, ganztägig

journal.window.calendar.note.when.all.days = Wann: { $start_date } bis { $end_date }, ganztägig

journal.window.calendar.note.when.same.day = Wann: { $date }, { $start_time } bis { $end_time }

journal.window.calendar.note.when.same.day.zoned = Wann: { $date }, { $start_time } bis { $end_time } ({ $zone })

journal.window.calendar.note.when.time = Wann: { $date }, { $time }

journal.window.calendar.note.when.time.zoned = Wann: { $date }, { $time } ({ $zone })

journal.window.calendar.note.where = Wo: { $location }

journal.window.chrome.connection.connecting = wird verbunden…

journal.window.chrome.connection.delayed = manche Funktionen können sich verzögern

journal.window.chrome.connection.reconnecting = Verbindung verloren. wird neu verbunden

journal.window.chrome.console.action.clear = leeren

journal.window.chrome.console.action.close = schließen

journal.window.chrome.console.action.send = senden

journal.window.chrome.console.action.send.all = an den Support senden

journal.window.chrome.console.action.show.details = Details anzeigen

journal.window.chrome.console.detail.location.label = Position

journal.window.chrome.console.detail.message.label = Nachricht

journal.window.chrome.console.detail.stack.label = Aufrufstapel

journal.window.chrome.console.empty = keine Systemnachrichten in dieser Sitzung.

journal.window.chrome.console.heading = Systemnachrichten

journal.window.chrome.console.link.label = Systemnachrichten

journal.window.chrome.console.reporting.off = das Senden von Meldungen ist aus.

journal.window.chrome.console.summary.load.failed = ein Teil dieser Seite konnte nicht geladen werden.

journal.window.chrome.console.summary.request.failed = diese Anfrage konnte nicht abgeschlossen werden.

journal.window.chrome.console.summary.unexpected = etwas auf dieser Seite hat nicht funktioniert.

journal.window.chrome.console.tab.all = alle

journal.window.chrome.console.tab.errors = Fehler

journal.window.chrome.console.tab.info = Info

journal.window.chrome.console.tab.warnings = Warnungen

journal.window.chrome.day.zones.all = die Uhrzeiten dieses Tages werden in { $zones } angezeigt

journal.window.chrome.day.zones.part = einige Uhrzeiten dieses Tages werden in { $zones } angezeigt

journal.window.chrome.log.read.failed = dieses Protokoll konnte nicht gelesen werden. lade neu und versuch es noch einmal.

journal.window.chrome.reload.hint = neu laden, um es erneut zu versuchen.

journal.window.chrome.report.action.cancel = abbrechen

journal.window.chrome.report.action.send = weiter zum Support

journal.window.chrome.report.app.label = App

journal.window.chrome.report.button.label = dies melden

journal.window.chrome.report.default.subject = Dashboard-Fehler

journal.window.chrome.report.error.code.label = Fehlercode

journal.window.chrome.report.privacy.note = du beschreibst das Problem auf der Support-Website. nichts verlässt dieses Journal, bis du das Formular dort sendest.

journal.window.chrome.report.recent.label = letzte Fehlerzeilen

journal.window.chrome.report.route.label = Seite

journal.window.chrome.report.title = diese Meldung prüfen

journal.window.chrome.retry = erneut versuchen

journal.window.chrome.section.error = dieser Abschnitt konnte nicht geladen werden

journal.window.chrome.still.working = arbeitet noch…

journal.window.chrome.unknown.error = da ist etwas schiefgelaufen. lade neu und versuch es noch einmal.

journal.window.chrome.view.status.document.title =     { $view ->
       [agents] Agenten - journal
       [activities] Aktivitäten - journal
       [backup] Sicherung - journal
       [body] Körper - journal
       [curation] Vorschläge - journal
       [entities] Entitäten - journal
       [health] Status - journal
       [home] Heute - journal
       [import] Import - journal
       [map] Karte - journal
       [more] mehr - journal
       [network] Netzwerk - journal
       [search] Suche - journal
       [settings] Einstellungen - journal
       [sources] Quellen - journal
       [speakers] Sprecher - journal
       [stats] Statistiken - journal
       [support] Support - journal
       [thinking] Denken - journal
       [transcripts] Transkripte - journal
       [year] Jahr - journal
       *[other] { $fallback_label } - journal
    }

journal.window.chrome.zone.time = { $label }-Zeit

journal.window.content.action.heading = ### { $action } von { $actor }

journal.window.content.action.parameters = **Parameter:**

journal.window.content.action.source = **Quelle:** { $source }

journal.window.content.action.talent = **Talent:** [{ $id }](/app/thinking/#runs/run/{ $id })

journal.window.content.action.time = **Zeit:** { $time }

journal.window.content.action.unknown = unbekannt

journal.window.content.activity.field.activity = - Aktivität: { $value }

journal.window.content.activity.field.day = - Tag: { $value }

journal.window.content.activity.field.description = - Beschreibung: { $value }

journal.window.content.activity.field.details = - Details: { $value }

journal.window.content.activity.field.facet = - Facette: { $value }

journal.window.content.activity.field.kind = - Art: { $value }

journal.window.content.activity.field.level = - Stufe des zuletzt aktiven Segments: { $value }

journal.window.content.activity.field.time = - Zeit: { $value }

journal.window.content.activity.hidden = - Ausgeblendet: ja

journal.window.content.activity.omitted = Dieser Eintrag zeigt nur einen Teil dessen, was zu dieser Aktivität gespeichert wurde. Im vollständigen Aktivitätseintrag findest du alles.

journal.window.content.activity.role.attendee = - Teilnehmende: { $names }

journal.window.content.activity.role.heard = - Im Gespräch: { $names }

journal.window.content.activity.role.mentioned = - Erwähnt: { $names }

journal.window.content.activity.role.other = - Teilnahme: { $names }

journal.window.content.activity.role.visible = - Auf dem Bildschirm: { $names }
journal.window.content.activity.role.photo = - Aus einem Foto: { $names }
journal.window.content.activity.role.camera = - Von der Kamera: { $names }

journal.window.content.activity.saved.relation = Gespeicherte Beziehung: { $value }

journal.window.content.activity.topics = Themen: { $topics }

journal.window.content.activity.untitled = Unbenannte Aktivität

journal.window.content.body.attribution = wie { $source } es aufgezeichnet hat

journal.window.content.body.attribution.from = wie { $source } es aufgezeichnet hat, von { $by }

journal.window.content.body.attribution.values = { $attribution }: { $values }

journal.window.content.body.heading = ## { $source } { $kind }: { $label }

journal.window.content.body.kind.default = Erlebnis

journal.window.content.body.span = { $start } bis { $end }

journal.window.content.browser.app.paused = solstone-App pausiert

journal.window.content.browser.context = Kontext: { $details }

journal.window.content.browser.duration.d = { $days } d

journal.window.content.browser.duration.dh = { $days } d { $hours } h

journal.window.content.browser.duration.h = { $hours } h

journal.window.content.browser.duration.hm = { $hours } h { $minutes } min

journal.window.content.browser.duration.m = { $minutes } min

journal.window.content.browser.duration.s = { $seconds } s

journal.window.content.browser.language = Sprache: { $lang }

journal.window.content.browser.media.playing = Medien werden abgespielt

journal.window.content.browser.media.playing.muted = Medien werden wiedergegeben, stummgeschaltet

journal.window.content.browser.page.default = Browserseite

journal.window.content.browser.tab.age = Tab seit mindestens { $duration } offen

journal.window.content.browser.tab.background = Tab im Hintergrund

journal.window.content.browser.tab.front = Tab im Vordergrund

journal.window.content.browser.tab.front.focused = Tab im Vordergrund, Fenster aktiv

journal.window.content.browser.tab.front.unfocused = Tab im Vordergrund, Fenster inaktiv

journal.window.content.chat.speaker.assistant = Assistent

journal.window.content.chat.speaker.human = Mensch

journal.window.content.chat.speaker.unknown = Unbekannt

journal.window.content.chat.speaker.you = Du

journal.window.content.chat.turn = **{ $speaker }:** { $text }

journal.window.content.desktop.activity.field.app = App: { $value }

journal.window.content.desktop.activity.field.app.id = app_id: { $value }

journal.window.content.desktop.activity.field.capability = Fähigkeit: { $value }

journal.window.content.desktop.activity.field.cwd = cwd: { $value }

journal.window.content.desktop.activity.field.end = end_ms: { $value }

journal.window.content.desktop.activity.field.exe = Programmdatei: { $value }

journal.window.content.desktop.activity.field.kind = Art: { $value }

journal.window.content.desktop.activity.field.method = Methode: { $value }

journal.window.content.desktop.activity.field.pane.title = pane_title: { $value }

journal.window.content.desktop.activity.field.path = Pfad: { $value }

journal.window.content.desktop.activity.field.session = Sitzung: { $value }

journal.window.content.desktop.activity.field.start = start_ms: { $value }

journal.window.content.desktop.activity.field.state = Zustand: { $value }

journal.window.content.desktop.activity.field.status = Status: { $value }

journal.window.content.desktop.activity.field.stream = Datenstrom: { $value }

journal.window.content.desktop.activity.field.title = Titel: { $value }

journal.window.content.desktop.activity.field.url = URL: { $value }

journal.window.content.desktop.activity.field.window = Fenster: { $value }

journal.window.content.desktop.activity.heading = Desktop-Aktivität

journal.window.content.document.absent = Nicht in diesem Dokument angegeben

journal.window.content.document.asset.unnamed = Unbenanntes Asset

journal.window.content.document.detail.applies = Gilt für: { $value }

journal.window.content.document.detail.timing = Zeitangabe: { $value }

journal.window.content.document.party.unnamed = Unbenannte Partei

journal.window.content.document.section.assets = Vermögenswerte und Eigentum

journal.window.content.document.section.conditions = Bedingungen und Auslöser

journal.window.content.document.section.dates = Wichtige Termine

journal.window.content.document.section.overview = Überblick

journal.window.content.document.section.parties = Parteien und Rollen

journal.window.content.document.section.provisions = Wesentliche Bestimmungen

journal.window.content.document.section.summary = Zusammenfassung

journal.window.content.entity.aka = **Auch bekannt als:** { $items }

journal.window.content.entity.description.none = *(Keine Beschreibung verfügbar)*

journal.window.content.entity.name.unnamed = Unbenannt

journal.window.content.entity.tags = **Schlagwörter:** { $items }

journal.window.content.entity.type.unknown = Unbekannt

journal.window.content.event.created = **Erstellt am:** { $date }

journal.window.content.event.heading.occurred = ### { $kind }: { $title }

journal.window.content.event.heading.planned = ### Geplant: { $kind }: { $title }

journal.window.content.event.participants.occurred = **Teilnehmende:** { $names }

journal.window.content.event.participants.planned = **Erwartete Personen:** { $names }

journal.window.content.event.time.occurred = **Zeitpunkt:** { $start }

journal.window.content.event.time.occurred.range = **Zeitpunkt:** { $start } - { $end }

journal.window.content.event.time.scheduled = **Geplante Zeit:** { $start }

journal.window.content.event.time.scheduled.range = **Geplante Zeit:** { $start } - { $end }

journal.window.content.event.type.default = Ereignis

journal.window.content.import.attendees = Teilnehmende: { $attendees }

journal.window.content.import.book.by = ## { $book } von { $author }

journal.window.content.import.book.unknown = Unbekanntes Buch

journal.window.content.import.duration.min = { $minutes } min

journal.window.content.import.event.untitled = Unbenannter Termin

journal.window.content.import.links = Links: { $links }

journal.window.content.import.loc = Position { $location }

journal.window.content.import.location = Ort: { $location }

journal.window.content.import.note.line = Notiz: { $content }

journal.window.content.import.note.untitled = Unbetitelte Notiz

journal.window.content.import.page = Seite { $page }

journal.window.content.import.tags = Tags: { $tags }

journal.window.content.objects.class.bird = Vogel

journal.window.content.objects.class.bottle = Flasche

journal.window.content.objects.class.bowl = Schüssel

journal.window.content.objects.class.car = Auto

journal.window.content.objects.class.cell.phone = Handy

journal.window.content.objects.class.cup = Tasse

journal.window.content.objects.class.laptop = Laptop

journal.window.content.objects.class.person = Person

journal.window.content.objects.class.tie = Krawatte

journal.window.content.objects.class.truck = Lastwagen

journal.window.content.objects.class.tv = Fernseher

journal.window.content.objects.count = { $name } ×{ $count }

journal.window.content.objects.line = **Objekte:** { $summary }

journal.window.content.observation.observed = - { $content } (beobachtet: { $day })

journal.window.content.possible.name = möglicher Name: { $name }

journal.window.content.protected.video.body = Ein Fenster von { $service } war etwa { $duration } lang auf dem Bildschirm, während die Annahme (Bildschirm und Audio) pausiert war.

journal.window.content.protected.video.body.app = Ein Fenster von { $service } war in { $app } etwa { $duration } lang auf dem Bildschirm, während die Annahme (Bildschirm und Audio) pausiert war.

journal.window.content.protected.video.body.app.title = Ein Fenster von { $service } mit dem Titel "{ $title }" war in { $app } etwa { $duration } lang auf dem Bildschirm, während die Annahme (Bildschirm und Audio) pausiert war.

journal.window.content.protected.video.body.title = Ein Fenster von { $service } mit dem Titel "{ $title }" war etwa { $duration } lang auf dem Bildschirm, während die Annahme (Bildschirm und Audio) pausiert war.

journal.window.content.protected.video.heading = ## Geschütztes Video: { $service }

journal.window.content.protected.video.minutes = {
    $quantity ->
        [one] 1 Minute
       *[other] { $quantity } Minuten
}

journal.window.content.raw.screen.category = **Kategorie:** { $category }

journal.window.content.raw.screen.meeting = **Besprechung** ({ $platform })

journal.window.content.raw.screen.participants = **Teilnehmende:**

journal.window.content.raw.screen.share = **Bildschirmfreigabe:**

journal.window.content.raw.screen.share.by = **Bildschirmfreigabe von { $presenter }:**

journal.window.content.raw.screen.unknown = unbekannt

journal.window.content.raw.screen.unknown.title = Unbekannt

journal.window.content.screen.entities.heading = ## Entitäten

journal.window.content.screen.entities.none = Nicht angegeben

journal.window.content.screen.entity.default = Entität

journal.window.content.workout.calories = { $kcal } kcal

journal.window.content.workout.distance = { $km } km

journal.window.content.workout.duration.h = { $hours } h

journal.window.content.workout.duration.hm = { $hours } h { $minutes } min

journal.window.content.workout.duration.m = { $minutes } min

journal.window.content.workout.elapsed = { $duration } vergangen

journal.window.content.workout.elevation = Höhengewinn { $m } m

journal.window.content.workout.flag.commute = Arbeitsweg

journal.window.content.workout.flag.manual = von Hand eingetragen

journal.window.content.workout.heading = ## Strava-Training: { $name }

journal.window.content.workout.hr.avg = durchschnittlicher Puls { $avg } bpm

journal.window.content.workout.hr.avg.max = durchschnittlicher Puls { $avg } bpm, max. { $max } bpm

journal.window.content.workout.hr.max = maximaler Puls { $max } bpm

journal.window.content.workout.more = mehr von Strava:

journal.window.content.workout.moving = { $duration } in Bewegung

journal.window.content.workout.name.default = Training

journal.window.content.workout.power.avg = mittlere Leistung { $avg } W

journal.window.content.workout.power.avg.weighted = Leistungsschnitt { $avg } W, gewichtet { $weighted } W

journal.window.content.workout.power.weighted = gewichtete Leistung { $weighted } W

journal.window.content.workout.recorded = wie Strava es aufgezeichnet hat: { $details }

journal.window.content.workout.started = gestartet { $time }

journal.window.dashboard.lock.delete = löschen

journal.window.dashboard.lock.demo = um dieses Dashboard zu veröffentlichen, bereite eine separate Kopie des Journals ohne PIN vor.

journal.window.dashboard.lock.enter = eingeben

journal.window.dashboard.lock.forgot = PIN vergessen?

journal.window.dashboard.lock.heading = dein Journal-Dashboard ist gesperrt

journal.window.dashboard.lock.import.hint = deine Ansicht Import öffnet sich nach dem Entsperren.

journal.window.dashboard.lock.memories = deine Erinnerungen bleiben in deinem Journal.

journal.window.dashboard.lock.now = sperren

journal.window.dashboard.lock.now.hint = Dashboard jetzt sperren

journal.window.dashboard.lock.prompt = Journal-PIN eingeben

journal.window.dashboard.lock.prompt.switched = PIN dieses Journals eingeben

journal.window.dashboard.lock.recover = wähle auf dem Gerät, auf dem dein Journal liegt, in der Journal-App "Dashboard-PIN löschen". wenn dein Journal auf einem Computer liegt, kannst du diesen Befehl dort ausführen.

journal.window.dashboard.lock.retry = erneut versuchen

journal.window.dashboard.lock.retry.detail = prüfe die Verbindung zu deinem Journal und versuch es noch einmal.

journal.window.dashboard.lock.switched = das ist nicht das Journal, das vorher hier war. gib nur dann eine PIN ein, wenn du dieses öffnen willst.

journal.window.dashboard.lock.switched.check = prüfe, welches Journal das ist, bevor du eine PIN eingibst.

journal.window.dashboard.lock.unavailable = dein Journal ist nicht erreichbar

journal.window.dashboard.lock.wait = zu viele falsche Versuche. warte vor dem nächsten Versuch.

journal.window.dashboard.lock.wrong = falsche PIN. versuch es noch einmal.

journal.window.home.accessible.name.days.of.the.week = Wochentage

journal.window.home.accessible.name.originals.pages = Seiten der Originale

journal.window.home.accessible.name.which.day = welcher Tag

journal.window.home.account.tab.today = heute

journal.window.home.account.tab.yesterday = gestern

journal.window.home.action.all.of.todays.activities = alle Aktivitäten von heute →

journal.window.home.action.all.of.yesterdays.activities = alle Aktivitäten von gestern

journal.window.home.action.check.status = Status prüfen

journal.window.home.action.copy = kopieren

journal.window.home.action.how.this.was.written = wie das geschrieben wurde →

journal.window.home.action.open.experiences = Erlebnisse öffnen

journal.window.home.action.open.it = es öffnen →

journal.window.home.action.open.your.week = deine Woche öffnen →

journal.window.home.action.see.health = Zustand ansehen →

journal.window.home.action.see.status = Status anzeigen →

journal.window.home.action.see.the.run = den Lauf ansehen →

journal.window.home.action.undo = rückgängig machen

journal.window.home.action.what.it.fixes = was es behebt ↗

journal.window.home.activity.source.browser = aus deinem Browser

journal.window.home.activity.source.browser.named = aus deinem Browser ({ $device })

journal.window.home.activity.source.computer = von deinem Computer

journal.window.home.activity.source.computer.named = von deinem Computer ({ $device })

journal.window.home.activity.source.ipad = von deinem iPad

journal.window.home.activity.source.ipad.named = von deinem iPad ({ $device })

journal.window.home.activity.source.iphone = von deinem iPhone

journal.window.home.activity.source.iphone.named = von deinem iPhone ({ $device })

journal.window.home.activity.source.mac = von deinem Mac

journal.window.home.activity.source.mac.named = von deinem Mac ({ $device })

journal.window.home.activity.source.phone = von deinem Telefon

journal.window.home.activity.source.phone.named = von deinem Telefon ({ $device })

journal.window.home.activity.source.phrase = von deinem{ $slot1 }{ $kind }

journal.window.home.activity.source.phrase.named = von deinem{ $slot1 }{ $kind }{ $slot2 }({ $device })

journal.window.home.activity.source.tablet = von deinem Tablet

journal.window.home.activity.source.tablet.named = von deinem Tablet ({ $device })

journal.window.home.activity.source.terminal = von deinem Terminal

journal.window.home.activity.source.terminal.named = von deinem Terminal ({ $device })

journal.window.home.activity.source.watch = von deiner Uhr

journal.window.home.activity.source.watch.named = von deiner Uhr ({ $device })

journal.window.home.activity.title.fallback = unbenannte Aktivität

journal.window.home.attention.agent.errors.count = { $quantity ->
        [one] { $count } Fehler eines Agenten heute. frag, was passiert ist
       *[other] { $count } Fehler von Agenten heute. frag, was passiert ist
    }

journal.window.home.attention.heading = wartet auf dich

journal.window.home.attention.import.complete = Import abgeschlossen.

journal.window.home.body.account.mindfulness = Achtsamkeit

journal.window.home.body.account.sleep = Schlaf

journal.window.home.body.activity.line = { $arrangement ->
       *[untimed-no-distance-no-source-intact] { $activity }.
        [untimed-no-distance-no-source-part-removed] { $activity }, ein Teil davon entfernt.
        [untimed-no-distance-logged-intact] { $activity }, von dir protokolliert.
        [untimed-no-distance-logged-part-removed] { $activity }, von dir protokolliert, ein Teil davon entfernt.
        [untimed-no-distance-recorded-intact] { $activity }, von { $source_names }.
        [untimed-no-distance-recorded-part-removed] { $activity }, von { $source_names }, ein Teil davon entfernt.
        [untimed-distance-no-source-intact] { $activity }, { $distance }.
        [untimed-distance-no-source-part-removed] { $activity }, { $distance }, ein Teil davon entfernt.
        [untimed-distance-logged-intact] { $activity }, { $distance }, von dir protokolliert.
        [untimed-distance-logged-part-removed] { $activity }, { $distance }, von dir protokolliert, ein Teil davon entfernt.
        [untimed-distance-recorded-intact] { $activity }, { $distance }, von { $source_names }.
        [untimed-distance-recorded-part-removed] { $activity }, { $distance }, von { $source_names }, ein Teil davon entfernt.
        [start-no-distance-no-source-intact] { $activity }, ab { $started_at }.
        [start-no-distance-no-source-part-removed] { $activity }, ab { $started_at }, ein Teil davon entfernt.
        [start-no-distance-logged-intact] { $activity }, ab { $started_at }, von dir protokolliert.
        [start-no-distance-logged-part-removed] { $activity }, ab { $started_at }, von dir protokolliert, ein Teil davon entfernt.
        [start-no-distance-recorded-intact] { $activity }, ab { $started_at }, von { $source_names }.
        [start-no-distance-recorded-part-removed] { $activity }, ab { $started_at }, von { $source_names }, ein Teil davon entfernt.
        [start-distance-no-source-intact] { $activity }, ab { $started_at }, { $distance }.
        [start-distance-no-source-part-removed] { $activity }, ab { $started_at }, { $distance }, ein Teil davon entfernt.
        [start-distance-logged-intact] { $activity }, ab { $started_at }, { $distance }, von dir protokolliert.
        [start-distance-logged-part-removed] { $activity }, ab { $started_at }, { $distance }, von dir protokolliert, ein Teil davon entfernt.
        [start-distance-recorded-intact] { $activity }, ab { $started_at }, { $distance }, von { $source_names }.
        [start-distance-recorded-part-removed] { $activity }, ab { $started_at }, { $distance }, von { $source_names }, ein Teil davon entfernt.
        [range-no-distance-no-source-intact] { $activity }, { $started_at } bis { $ended_at }.
        [range-no-distance-no-source-part-removed] { $activity }, { $started_at } bis { $ended_at }, ein Teil davon entfernt.
        [range-no-distance-logged-intact] { $activity }, { $started_at } bis { $ended_at }, von dir protokolliert.
        [range-no-distance-logged-part-removed] { $activity }, { $started_at } bis { $ended_at }, von dir protokolliert, ein Teil davon entfernt.
        [range-no-distance-recorded-intact] { $activity }, { $started_at } bis { $ended_at }, von { $source_names }.
        [range-no-distance-recorded-part-removed] { $activity }, { $started_at } bis { $ended_at }, von { $source_names }, ein Teil davon entfernt.
        [range-distance-no-source-intact] { $activity }, { $started_at } bis { $ended_at }, { $distance }.
        [range-distance-no-source-part-removed] { $activity }, { $started_at } bis { $ended_at }, { $distance }, ein Teil davon entfernt.
        [range-distance-logged-intact] { $activity }, { $started_at } bis { $ended_at }, { $distance }, von dir protokolliert.
        [range-distance-logged-part-removed] { $activity }, { $started_at } bis { $ended_at }, { $distance }, von dir protokolliert, ein Teil davon entfernt.
        [range-distance-recorded-intact] { $activity }, { $started_at } bis { $ended_at }, { $distance }, von { $source_names }.
        [range-distance-recorded-part-removed] { $activity }, { $started_at } bis { $ended_at }, { $distance }, von { $source_names }, ein Teil davon entfernt.
    }

journal.window.home.body.time.with.day = { $time }{ $slot1 }am{ $slot2 }{ $day }

journal.window.home.briefing.expected.time = die Zusammenfassung von gestern ist normalerweise bis 10 Uhr fertig.

journal.window.home.briefing.late.hour.count = { $quantity ->
       [one] es ist { $hours } h im Rückstand.
      *[other] es ist { $hours } h im Rückstand.
    }

journal.window.home.briefing.written.timestamp = geschrieben um { $written_at }

journal.window.home.button.label.show.all = alle anzeigen →

journal.window.home.button.label.try.again = Erneut versuchen

journal.window.home.connections.events.count = { $quantity ->
        [one] 1 Ereignis
       *[other] { $count } Ereignisse
    }

journal.window.home.connections.evidence.transcription = transkribiert als "{ $label }"

journal.window.home.connections.horizon.day = Verbindungen durch Aufenthalte am selben Ort reichen nur bis { $day } zurück.

journal.window.home.connections.horizon.earlier.days = { $quantity ->
        [one] ein früherer Tag ist noch in deinem Journal; diese Verbindungen wurden noch nicht aufgebaut.
       *[other] die { $earlier_days } früheren Tage sind noch in deinem Journal; diese Verbindungen wurden noch nicht aufgebaut.
    }

journal.window.home.connections.mentions.count = { $quantity ->
        [one] 1 Name in deinem Journal erwähnt
       *[other] { $count } Namen in deinem Journal erwähnt
    }

journal.window.home.connections.moments.count = { $quantity ->
        [one] 1 Moment
       *[other] { $count } Momente
    }

journal.window.home.connections.moments.recent.count = { $quantity ->
        [one] 1 Moment · zuletzt { $day }
       *[other] { $count } Momente · zuletzt { $day }
    }

journal.window.home.device.last.added.day = { $quantity ->
       [one] die solstone-App auf { $name } hat zuletzt vor { $count } Tag etwas zu deinem Journal hinzugefügt.
      *[other] die solstone-App auf { $name } hat zuletzt vor { $count } Tagen etwas zu deinem Journal hinzugefügt.
    }

journal.window.home.device.last.added.hour = { $quantity ->
       [one] die solstone-App auf { $name } hat zuletzt vor { $count } Stunde etwas zu deinem Journal hinzugefügt.
      *[other] die solstone-App auf { $name } hat zuletzt vor { $count } Stunden etwas zu deinem Journal hinzugefügt.
    }

journal.window.home.device.last.added.minute = { $quantity ->
       [one] die solstone-App auf { $name } hat deinem Journal zuletzt vor { $count } Minute etwas hinzugefügt.
      *[other] die solstone-App auf { $name } hat deinem Journal zuletzt vor { $count } Minuten etwas hinzugefügt.
    }

journal.window.home.device.last.added.month = { $quantity ->
       [one] die solstone-App auf { $name } hat deinem Journal zuletzt vor { $count } Monat etwas hinzugefügt.
      *[other] die solstone-App auf { $name } hat deinem Journal zuletzt vor { $count } Monaten etwas hinzugefügt.
    }

journal.window.home.device.last.added.second = { $quantity ->
       [one] die solstone-App auf { $name } hat zuletzt vor { $count } Sekunde etwas zu deinem Journal hinzugefügt.
      *[other] die solstone-App auf { $name } hat zuletzt vor { $count } Sekunden etwas zu deinem Journal hinzugefügt.
    }

journal.window.home.device.last.added.week = { $quantity ->
       [one] die solstone-App auf { $name } hat deinem Journal zuletzt vor { $count } Woche etwas hinzugefügt.
      *[other] die solstone-App auf { $name } hat deinem Journal zuletzt vor { $count } Wochen etwas hinzugefügt.
    }

journal.window.home.device.paired = die solstone-App auf{ $slot1 }{ $name }{ $slot2 }ist gekoppelt.

journal.window.home.device.paired.awaiting = die solstone-App auf{ $slot1 }{ $name }{ $slot2 }ist gekoppelt. was du mit ihr teilst, kommt etwa alle 5 Minuten in deinem Journal an.

journal.window.home.disclosure.label.what.this.summary.covers = was diese Zusammenfassung abdeckt

journal.window.home.download.speech.progress = Modell für Spracherkennung wird heruntergeladen · { $downloaded_gb } GB von { $total_gb } GB

journal.window.home.download.thinking.progress = lokales Modell wird heruntergeladen · { $downloaded_gb } GB von { $total_gb } GB

journal.window.home.first.segment.arrived = dein erstes Segment, vom{ $slot1 }{ $time }, ist angekommen.

journal.window.home.first.segment.pending = dein erstes Segment, vom{ $slot1 }{ $time }, ist angekommen. Denken hat es noch nicht gelesen.

journal.window.home.first.segment.read = dein erstes Segment, vom{ $slot1 }{ $time }, ist angekommen, und Denken hat es gelesen.

journal.window.home.health.age.just.now = gerade eben

journal.window.home.health.attention.count = { $quantity ->
        [one] 1 Sache braucht deine Aufmerksamkeit
       *[other] { $count } Sachen brauchen deine Aufmerksamkeit
    }

journal.window.home.health.awaiting.first.headline = die solstone-App auf einem deiner Geräte hat deinem Journal noch nichts hinzugefügt.

journal.window.home.health.backlog.day.needs.help = ein Tag im Journal braucht Hilfe.

journal.window.home.health.device.age = { $device } ({ $age })

journal.window.home.health.device.setup = eins einrichten →

journal.window.home.health.device.sources = { $device } ({ $sources })

journal.window.home.health.devices.view = Geräte anzeigen →

journal.window.home.health.empty.registry.headline = noch läuft die solstone-App auf keinem Gerät. richte eins ein, um dein Journal zu starten.

journal.window.home.health.no.eligible.headline = auf keinem deiner Geräte ist die solstone-App gerade eingerichtet, um deinem Journal etwas hinzuzufügen.

journal.window.home.health.not.yet.active.headline = die solstone-App fügt deinem Journal Inhalte hinzu.

journal.window.home.health.quiet.devices = { $quantity ->
        [one] { $count } Gerät hat deinem Journal in letzter Zeit nichts hinzugefügt: { $devices }.
       *[other] { $count } Geräte haben deinem Journal in letzter Zeit nichts hinzugefügt: { $devices }.
    }

journal.window.home.health.quiet.elapsed.day = { $quantity ->
        [one] { $device } hat deinem Journal seit { $count } Tag nichts hinzugefügt.
       *[other] { $device } hat deinem Journal seit { $count } Tagen nichts hinzugefügt.
    }

journal.window.home.health.quiet.elapsed.hour = { $quantity ->
        [one] { $device } hat seit { $count } Stunde nichts zu deinem Journal hinzugefügt.
       *[other] { $device } hat seit { $count } Stunden nichts zu deinem Journal hinzugefügt.
    }

journal.window.home.health.quiet.elapsed.just.now = { $device } hat deinem Journal zuletzt gerade eben etwas hinzugefügt.

journal.window.home.health.quiet.elapsed.minute = { $quantity ->
        [one] { $device } hat deinem Journal seit { $count } Minute nichts hinzugefügt.
       *[other] { $device } hat deinem Journal seit { $count } Minuten nichts hinzugefügt.
    }

journal.window.home.health.quiet.elapsed.month = { $quantity ->
        [one] { $device } hat seit { $count } Monat nichts zu deinem Journal hinzugefügt.
       *[other] { $device } hat seit { $count } Monaten nichts zu deinem Journal hinzugefügt.
    }

journal.window.home.health.quiet.elapsed.second = { $quantity ->
        [one] { $device } hat seit { $count } Sekunde nichts zu deinem Journal hinzugefügt.
       *[other] { $device } hat seit { $count } Sekunden nichts zu deinem Journal hinzugefügt.
    }

journal.window.home.health.quiet.elapsed.week = { $quantity ->
        [one] { $device } hat seit { $count } Woche nichts zu deinem Journal hinzugefügt.
       *[other] { $device } hat seit { $count } Wochen nichts zu deinem Journal hinzugefügt.
    }

journal.window.home.health.quiet.one.unknown = { $device }{ $slot1 }hat in letzter Zeit nichts zu deinem Journal hinzugefügt.

journal.window.home.health.ready = alles funktioniert

journal.window.home.health.residue.headline = gerade braucht nichts deine Aufmerksamkeit.

journal.window.home.health.unavailable.headline = der Status deiner Geräte ist gerade unklar.

journal.window.home.health.unnamed.idle.issue = die solstone-App auf einem deiner Geräte hat in letzter Zeit nichts zu deinem Journal hinzugefügt.

journal.window.home.health.upload.devices = { $quantity ->
        [one] dein Journal konnte Uploads von { $devices } nicht annehmen.
       *[other] dein Journal konnte Uploads von { $count } Geräten nicht annehmen: { $devices }.
    }

journal.window.home.held.activity.safety.check = die Verarbeitung der Aktivität ist für eine Sicherheitsprüfung ausgesetzt.

journal.window.home.held.all.safety.check = alle Arbeit in der Warteschlange ist für eine Sicherheitsprüfung angehalten.

journal.window.home.held.daily.safety.check = die tägliche Verarbeitung ist für eine Sicherheitsprüfung angehalten.

journal.window.home.held.flush.safety.check = das Abschließen von Aktivitäten ist für eine Sicherheitsprüfung zurückgestellt.

journal.window.home.held.queued.safety.check = die Verarbeitung in der Warteschlange ist für eine Sicherheitsprüfung angehalten.

journal.window.home.held.search.safety.check = Suchaktualisierungen sind für eine Sicherheitsprüfung ausgesetzt.

journal.window.home.held.segment.safety.check = die Verarbeitung des Segments ist für eine Sicherheitsprüfung angehalten.

journal.window.home.held.weekly.safety.check = die wöchentliche Rückschau ist für eine Sicherheitsprüfung angehalten.

journal.window.home.integrity.incomplete.days =
    { $quantity ->
       [one] Integritätsprüfung bei { $checked } von { $total } Tag gestoppt.
       *[other] Integritätsprüfung bei { $checked } von { $total } Tagen gestoppt.
    }

journal.window.home.integrity.incomplete.unreadable =
    { $quantity ->
       [one] 1 Tag konnte bei der Integritätsprüfung nicht gelesen werden.
       *[other] { $count } Tage konnten bei der Integritätsprüfung nicht gelesen werden.
    }

journal.window.home.integrity.issue.checksum.mismatch =
    { $quantity ->
       [one] 1 Originaldatei auf dem Laufwerk hat sich geändert.
       *[other] { $count } Originaldateien auf dem Laufwerk haben sich geändert.
    }

journal.window.home.integrity.issue.damaged.core =
    { $quantity ->
       [one] 1 Datei mit Journal-Datensätzen konnte nicht gelesen werden.
       *[other] { $count } Dateien mit Journal-Datensätzen konnten nicht gelesen werden.
    }

journal.window.home.integrity.issue.damaged.transcript =
    { $quantity ->
       [one] 1 gespeichertes Transkript oder 1 Protokolldatei enthält beschädigte Zeilen.
       *[other] { $count } gespeicherte Transkripte oder Protokolldateien enthalten beschädigte Zeilen.
    }

journal.window.home.integrity.issue.heal.recurrence = dein Journal musste sich diese Woche mehr als einmal selbst reparieren.

journal.window.home.integrity.issue.low.disk = am Speicherort deines Journals wird der Platz knapp.

journal.window.home.integrity.issue.missing.original =
    { $quantity ->
       [one] in 1 Segment fehlt eine Originaldatei, ohne dass eine Löschung vermerkt ist.
       *[other] in { $count } Segmenten fehlen Originaldateien, ohne dass eine Löschung vermerkt ist.
    }

journal.window.home.integrity.issue.quarantined.ingest =
    { $quantity ->
       [one] 1 eingehende Datei wurde beiseitegelegt.
       *[other] { $count } eingehende Dateien wurden beiseitegelegt.
    }

journal.window.home.integrity.issue.search = die Suche konnte ihre Aktualisierung nicht abschließen.

journal.window.home.integrity.issue.search.check.overdue = die tägliche Prüfung der Suche wurde in letzter Zeit nicht abgeschlossen.

journal.window.home.integrity.issue.search.edges.failed = die Verbindungen für die Suche konnten nicht vollständig aktualisiert werden.

journal.window.home.integrity.issue.search.newer.generation = die Suche braucht eine neuere Version des Journals, um sich zu aktualisieren.

journal.window.home.integrity.issue.search.prune.guarded = die Suche hält noch Einträge zu entfernten Tagen.

journal.window.home.integrity.issue.search.repeated.rebuild = die Suche musste sich diese Woche mehr als einmal neu aufbauen.

journal.window.home.integrity.issue.zero.byte =
    { $quantity ->
       [one] 1 Originaldatei auf dem Laufwerk ist leer.
       *[other] { $count } Originaldateien auf dem Laufwerk sind leer.
    }

journal.window.home.integrity.not.checked.yet = es wurde noch keine Integritätsprüfung ausgeführt.

journal.window.home.integrity.unavailable = die letzte Integritätsprüfung konnte nicht gelesen werden.

journal.window.home.languages.unsupported.body = { $language } liegt uns am Herzen, und wir arbeiten daran, es vollständig zu unterstützen. die Schaltflächen und Menüs hier ändern sich nicht mit der Spracheinstellung deines Journals; sie folgen der Sprache deines Computers, wenn du diese Ansicht über die Journal-App oder unter Linux mit "solstone journal open" öffnest. Gesprochenes auf { $language } in Text umzuwandeln, ist noch nicht möglich, deshalb sind Transkripte davon nicht lesbar.

journal.window.home.languages.unsupported.heading = solstone gibt es jetzt auf { $language }

journal.window.home.languages.unsupported.tell = wir möchten wissen, was für dich funktioniert und was nicht. sag es uns jederzeit mit "einen Bericht erstellen" im Support.

journal.window.home.link.label.all.connections = alle Verbindungen →

journal.window.home.link.label.cancel.on.the.thinking.page = abbrechen auf der Seite Denken →

journal.window.home.link.label.check.journal.status = Status deines Journals prüfen →

journal.window.home.link.label.check.system.health = Systemzustand prüfen →

journal.window.home.link.label.health = Zustand →

journal.window.home.link.label.name.voices.in.speakers = Stimmen auf der Seite Sprecher benennen →

journal.window.home.link.label.other.agents.and.pairing.codes = andere Agenten und Kopplungscodes →

journal.window.home.link.label.pair.a.device = Gerät koppeln →

journal.window.home.link.label.try.again.on.the.thinking.page = auf der Seite Denken erneut versuchen →

journal.window.home.narrative.coverage.batch.counts = { $segment_quantity ->
    [one] umfasst { $processed_segments } von { $batch_segments } Eintrag und { $processed_activities } von { $batch_activities } { $activity_quantity ->
        [one] Aktivität
       *[other] Aktivitäten
    } aus dieser Aktualisierung.
   *[other] umfasst { $processed_segments } von { $batch_segments } Einträgen und { $processed_activities } von { $batch_activities } { $activity_quantity ->
        [one] Aktivität
       *[other] Aktivitäten
    } aus dieser Aktualisierung.
    }

journal.window.home.narrative.coverage.clock = das ist der Zeitpunkt, zu dem dein Journal sie verarbeitet hat, nicht der, zu dem sie stattgefunden haben.

journal.window.home.narrative.coverage.overlap = Einträge können sich überschneiden; das ist keine Zusammenfassung des ganzen Tages.

journal.window.home.narrative.coverage.started = enthält Einträge, die seit { $start_time } verarbeitet wurden.

journal.window.home.narrative.updated.timestamp = aktualisiert um { $updated_at }

journal.window.home.needs.device.one = { $name }{ $slot1 }erreicht dein Journal nicht.

journal.window.home.needs.devices.named = { $quantity ->
        [one] { $count } Gerät erreicht dein Journal nicht: { $names }.
       *[other] { $count } Geräte erreichen dein Journal nicht: { $names }.
    }

journal.window.home.needs.devices.unnamed = { $quantity ->
        [one] { $count } Gerät erreicht dein Journal nicht.
       *[other] { $count } Geräte erreichen dein Journal nicht.
    }

journal.window.home.needs.devices.unnamed.count = { $quantity ->
        [one] { $count } unbenanntes Gerät
       *[other] { $count } unbenannte Geräte
    }

journal.window.home.needs.sources.failing = die solstone-App auf einem deiner Geräte hat Mühe beim Hinzufügen von{ $slot1 }{ $sources }{ $slot2 }zu deinem Journal.

journal.window.home.needs.voice.candidate.ready = dein Journal hat deine Stimme vielleicht gefunden. spiel ein paar Stimmproben ab und sag, ob du es bist.

journal.window.home.needs.voice.damaged = deine gespeicherte Stimme ist nicht lesbar. entferne sie auf der Seite Sprecher und lerne sie erneut an.

journal.window.home.needs.voice.declined.template = deine Stimme ist noch nicht eingerichtet. dein Journal schaut nach{ $slot1 }{ $date } erneut, oder du kannst sie jetzt anlernen.

journal.window.home.needs.voice.needs.more.audio = deine Stimme ist noch nicht eingerichtet. dein Journal sucht sie jeden Tag, oder du kannst sie jetzt anlernen.

journal.window.home.needs.voice.next.look.date = { $weekday },{ $slot1 }{ $day }.{ $slot2 }{ $month }

journal.window.home.needs.voice.too.short.or.mixed = deine Stimme ist noch nicht eingerichtet. bisher sind deine Äußerungen meist kurz oder mit anderen Stimmen gemischt, Anlernen hilft deshalb am meisten.

journal.window.home.needs.voice.unusable = deine Stimme lässt sich aus dem Vorhandenen nicht einrichten. lerne sie auf der Seite Sprecher an.

journal.window.home.night.briefing.not.written = die Zusammenfassung von gestern fehlt.

journal.window.home.night.gap.additional = { $quantity ->
        [one] …und { $count } weiterer wurde nicht fertig.
       *[other] …und { $count } weitere wurden nicht fertig.
    }

journal.window.home.night.gap.runs.failed = { $quantity ->
        [one] der { $label }-Lauf wurde nicht fertig.
       *[other] { $count } { $label }-Läufe wurden nicht fertig.
    }

journal.window.home.night.gap.runs.failed.briefing = { $quantity ->
        [one] der tägliche Briefing-Lauf wurde nicht abgeschlossen.
       *[other] { $count } tägliche Briefing-Läufe wurden nicht abgeschlossen.
    }

journal.window.home.night.gap.runs.failed.documents = { $quantity ->
        [one] der Dokumentlauf wurde nicht fertig.
       *[other] { $count } Dokumentläufe wurden nicht fertig.
    }

journal.window.home.night.gap.runs.lost = { $quantity ->
        [one] der { $label }-Lauf konnte nicht starten.
       *[other] { $count } { $label }-Läufe konnten nicht starten.
    }

journal.window.home.night.gap.runs.lost.briefing = { $quantity ->
        [one] der tägliche Briefing-Lauf konnte nicht starten.
       *[other] { $count } tägliche Briefing-Läufe konnten nicht starten.
    }

journal.window.home.night.gap.runs.lost.documents = { $quantity ->
        [one] der Dokument-Lauf konnte nicht starten.
       *[other] { $count } Dokument-Läufe konnten nicht starten.
    }

journal.window.home.night.notes.not.written = die Notizen von gestern wurden nicht alle geschrieben.

journal.window.home.night.processing.did.not.finish = ein Teil der Verarbeitung über Nacht wurde nicht fertig.

journal.window.home.night.review.did.not.finish = die Prüfung über Nacht wurde nicht fertig.

journal.window.home.night.status.unavailable = der Verarbeitungsstatus von gestern ist nicht verfügbar.

journal.window.home.night.work.did.not.finish = ein Teil der Arbeit über Nacht wurde nicht abgeschlossen.

journal.window.home.originals.bulk.limit = wähle bis zu { $selection_limit } Elemente auf einmal. nichts wurde gelöscht.

journal.window.home.originals.bulk.selection.count = { $quantity ->
    [one] 1 ausgewählt
   *[other] { $selected_count } ausgewählt
    }

journal.window.home.originals.bulk.selection.over.cap = { $selected_count } ausgewählt. eine Aktion umfasst bis zu { $selection_limit }.

journal.window.home.originals.card.page.total = { $quantity ->
    [one] auf dieser Seite: 1 Original · { $size }
   *[other] auf dieser Seite: { $original_count } Originale · { $size }
    }

journal.window.home.originals.confirm.bulk.delete.first = das löscht { $original_count } Originale.

journal.window.home.originals.confirm.bulk.delete.third = sonst wird nichts gelöscht.

journal.window.home.originals.confirm.bulk.trash.third = sie warten im Papierkorb, dann löscht der Papierkorb sie endgültig und der belegte Speicherplatz wird dann frei.

journal.window.home.originals.confirm.bulk.trash.until.erase.first = das verschiebt { $original_count } Originale in den Papierkorb.

journal.window.home.originals.confirm.bulk.trash.until.erase.fourth = du kannst sie bis dahin wiederherstellen.

journal.window.home.originals.confirm.bulk.trash.until.erase.third = { $days_quantity ->
    [one] der Papierkorb löscht sie nach 1 Tag endgültig, und der belegte Speicherplatz wird dann frei.
   *[other] der Papierkorb löscht sie nach { $retention_days } Tagen endgültig, und der belegte Speicherplatz wird dann frei.
    }

journal.window.home.originals.confirm.delete.action = { $quantity ->
    [one] es löschen
   *[other] sie löschen
    }

journal.window.home.originals.confirm.delete.default.stream.first = { $quantity ->
    [one] das löscht 1 Original vom { $date_and_time }.
   *[other] das löscht { $original_count } Originale vom { $date_and_time }.
    }

journal.window.home.originals.confirm.delete.heading = { $quantity ->
    [one] dieses Original löschen?
   *[other] diese Originale löschen?
    }

journal.window.home.originals.confirm.delete.named.stream.first = { $quantity ->
    [one] dies löscht 1 Original vom { $date_and_time } · { $stream_name }.
   *[other] dies löscht { $original_count } Originale vom { $date_and_time } · { $stream_name }.
    }

journal.window.home.originals.confirm.delete.named.stream.fourth = das lässt sich nicht rückgängig machen.

journal.window.home.originals.confirm.delete.named.stream.second = deine Sicherung hat eine Kopie, die von hier nicht geprüft werden kann.

journal.window.home.originals.confirm.delete.named.stream.third = { $quantity ->
    [one] sonst wird nichts gelöscht.
   *[other] sonst wird nichts gelöscht.
    }

journal.window.home.originals.confirm.mixed.delete.first = { $quantity ->
    [one] deine Sicherung hat das eine, das gelöscht wird, von deinem Gerät kopiert.
   *[other] deine Sicherung hat diejenigen, die gelöscht werden, von deinem Gerät kopiert.
    }

journal.window.home.originals.confirm.mixed.delete.third = { $quantity ->
    [one] es zu löschen lässt sich nicht rückgängig machen.
   *[other] sie zu löschen lässt sich nicht rückgängig machen.
    }

journal.window.home.originals.confirm.mixed.summary = das löscht { $deleted_count } dieser Originale und verschiebt { $trashed_count } in den Papierkorb. nur diese Originale sind betroffen.

journal.window.home.originals.confirm.mixed.trash.first = { $quantity ->
    [one] das eine, das in den Papierkorb verschoben wird, wartet dort, dann löscht der Papierkorb es endgültig und der belegte Speicherplatz wird frei.
   *[other] die, die in den Papierkorb verschoben werden, warten dort, dann löscht der Papierkorb sie endgültig und der belegte Speicherplatz wird frei.
    }

journal.window.home.originals.confirm.mixed.trash.until.erase.first = { $quantity ->
    [one] das eine, das in den Papierkorb verschoben wird, wird nach { $days_quantity ->
    [one] 1 Tag
   *[other] { $retention_days } Tagen
    } endgültig gelöscht, und der belegte Speicherplatz wird dann frei.
   *[other] die, die in den Papierkorb verschoben werden, werden nach { $days_quantity ->
    [one] 1 Tag
   *[other] { $retention_days } Tagen
    } endgültig gelöscht, und der belegte Speicherplatz wird dann frei.
    }

journal.window.home.originals.confirm.trash.named.stream.third = { $quantity ->
    [one] es wartet im Papierkorb, dann löscht der Papierkorb es endgültig und der belegte Speicherplatz wird dann frei.
   *[other] sie warten im Papierkorb, dann löscht der Papierkorb sie endgültig und der belegte Speicherplatz wird dann frei.
    }

journal.window.home.originals.confirm.trash.until.erase.default.stream.first = { $quantity ->
    [one] das verschiebt 1 Original vom { $date_and_time } in den Papierkorb.
   *[other] das verschiebt { $original_count } Originale vom { $date_and_time } in den Papierkorb.
    }

journal.window.home.originals.confirm.trash.until.erase.named.stream.first = { $quantity ->
    [one] das verschiebt 1 Original vom { $date_and_time } · { $stream_name } in den Papierkorb.
   *[other] das verschiebt { $original_count } Originale vom { $date_and_time } · { $stream_name } in den Papierkorb.
    }

journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth = { $quantity ->
    [one] du kannst es bis dahin wiederherstellen.
   *[other] du kannst sie bis dahin wiederherstellen.
    }

journal.window.home.originals.confirm.trash.until.erase.named.stream.third = { $quantity ->
    [one] der Papierkorb löscht es nach { $days_quantity ->
    [one] 1 Tag
   *[other] { $retention_days } Tagen
    } endgültig, und der belegte Speicherplatz wird dann frei.
   *[other] der Papierkorb löscht sie nach { $days_quantity ->
    [one] 1 Tag
   *[other] { $retention_days } Tagen
    } endgültig, und der belegte Speicherplatz wird dann frei.
    }

journal.window.home.originals.copy.bulk.clear = Auswahl aufheben

journal.window.home.originals.copy.bulk.delete = Ausgewähltes löschen

journal.window.home.originals.copy.bulk.keep = Auswahl behalten

journal.window.home.originals.copy.bulk.select.all = alles auf dieser Seite auswählen

journal.window.home.originals.copy.card.empty = nichts wartet auf dich.

journal.window.home.originals.copy.card.loading = Originale werden geladen…

journal.window.home.originals.copy.card.subhead = Audio- und Video-Originale, zum Löschen markiert, plus alles, was eine Löschung unfertig gelassen hat. nichts, was hier markiert ist, wird gelöscht, bis du es sagst.

journal.window.home.originals.copy.card.support = den Support um Hilfe bitten

journal.window.home.originals.copy.card.too.large = die Löschdetails dieses Elements sind zu groß, um sie hier zu prüfen.

journal.window.home.originals.copy.card.unavailable = die Liste konnte nicht geladen werden.

journal.window.home.originals.copy.confirm.cancel = abbrechen

journal.window.home.originals.copy.confirm.go.trash = in den Papierkorb verschieben

journal.window.home.originals.copy.confirm.recover.body = das schließt jede Löschung ab, die mittendrin anhielt. jedes noch nicht gelöschte Original kehrt in sein Segment zurück. der Rest bleibt gelöscht, und was deine Aufbewahrungseinstellungen markiert haben, ist im Papierkorb.

journal.window.home.originals.copy.confirm.recover.go = sie zu Ende führen

journal.window.home.originals.copy.confirm.recover.heading = die unterbrochenen Löschungen abschließen?

journal.window.home.originals.copy.done.clause.halted = dort hat es angehalten.

journal.window.home.originals.copy.done.clause.nothing.deleted = nichts wurde gelöscht.

journal.window.home.originals.copy.done.declined.failed = es ließ sich nicht von der Liste nehmen, also bleibt es. nichts wurde gelöscht.

journal.window.home.originals.copy.done.declined.unknown = nichts wurde gelöscht. es ist unklar, ob es noch auf der Liste ist.

journal.window.home.originals.copy.done.kept.offload = vorerst behalten. es kommt nach deiner nächsten Sicherung zurück.

journal.window.home.originals.copy.done.kept.policy = vorerst behalten. es kommt wieder, wenn dieser Teil der Liste das nächste Mal neu aufgebaut wird.

journal.window.home.originals.copy.done.open.trash = Papierkorb öffnen

journal.window.home.originals.copy.done.recover.failed = sie konnten nicht fertiggestellt werden. was übrig ist, ist noch da.

journal.window.home.originals.copy.done.recover.unknown = beim Abschließen kam es zum Abbruch, bevor klar war, was passiert ist. es ist unklar, was abgeschlossen wurde.

journal.window.home.originals.copy.done.recovered = die Löschungen, die angehalten hatten, sind jetzt abgeschlossen.

journal.window.home.originals.copy.done.recovered.leftover = einiges ist fertig. mindestens eine Löschung, die stehen geblieben ist, wartet noch.

journal.window.home.originals.copy.done.recovered.none = es war nichts mehr fertigzustellen.

journal.window.home.originals.copy.done.unknown = das Löschen hat aufgehört, bevor sich bestätigen ließ, was geschehen ist. es ist unklar, was gelöscht wurde und was nicht.

journal.window.home.originals.copy.failed.badge = nicht abgeschlossen

journal.window.home.originals.copy.failed.body = eine Löschung, die du gestartet hast, ist auf halbem Weg stehen geblieben. sie zu Ende zu führen legt jedes Original zurück, das sie noch nicht gelöscht hatte, und der Rest bleibt gelöscht.

journal.window.home.originals.copy.failed.finish = die Löschung zu Ende führen

journal.window.home.originals.copy.operation.completed = Löschung ist fertig.

journal.window.home.originals.copy.operation.held = das Löschen ist nicht vollständig abgeschlossen.

journal.window.home.originals.copy.operation.record.unavailable = der Datensatz der Löschung ist nicht verfügbar.

journal.window.home.originals.copy.operation.refused = das Löschen hat nicht begonnen.

journal.window.home.originals.copy.operation.running = die Löschung läuft.

journal.window.home.originals.copy.operation.stop = Löschen stoppen

journal.window.home.originals.copy.operation.stop.pending = Stopp wird angefordert.

journal.window.home.originals.copy.operation.stopping = Stopp angefordert. wartet, bis die Arbeit fertig ist.

journal.window.home.originals.copy.operation.submitting = deine Löschanfrage wird gesendet.

journal.window.home.originals.copy.operation.unavailable = das aktuelle Ergebnis konnte nicht geprüft werden.

journal.window.home.originals.copy.operation.unknown = es ist unklar, was gelöscht wurde und was nicht.

journal.window.home.originals.copy.page.selection = die Auswahl gilt für diese Seite und wird aufgehoben, wenn du die Seite wechselst.

journal.window.home.originals.copy.row.delete = Originale löschen

journal.window.home.originals.copy.row.keep = vorerst behalten

journal.window.home.originals.heading.count = { $quantity ->
        [one] Originale · 1 Element
       *[other] Originale · { $count } Elemente
    }

journal.window.home.originals.page.item.range = Elemente { $first_item }–{ $last_item } von { $total_items }

journal.window.home.originals.receipt.deleted = { $quantity ->
    [one] 1 Original gelöscht.
   *[other] { $original_count } Originale gelöscht.
    }

journal.window.home.originals.receipt.kept = { $quantity ->
    [one] 1 vorerst behalten.
   *[other] { $original_count } vorerst behalten.
    }

journal.window.home.originals.receipt.moved.to.trash = { $quantity ->
    [one] 1 Original in den Papierkorb verschoben.
   *[other] { $original_count } Originale in den Papierkorb verschoben.
    }

journal.window.home.originals.receipt.none.deleted = { $quantity ->
    [one] es konnte nicht gelöscht werden. nichts wurde gelöscht.
   *[other] sie konnten nicht gelöscht werden. nichts wurde gelöscht.
    }

journal.window.home.originals.receipt.not.kept = { $quantity ->
    [one] 1 weiteres ließ sich nicht von der Liste nehmen, also bleibt es.
   *[other] { $remaining_count } weitere ließen sich nicht von der Liste nehmen, also bleiben sie.
    }

journal.window.home.originals.receipt.not.removed = { $quantity ->
    [one] 1 weiteres konnte nicht gelöscht werden.
   *[other] { $remaining_count } weitere konnten nicht gelöscht werden.
    }

journal.window.home.originals.receipt.refused.named = { $original_name }: { $reason }

journal.window.home.originals.receipt.refused.reason = { $reason }

journal.window.home.originals.receipt.space.after.erase = { $quantity ->
    [one] es wird { $erase_day } endgültig gelöscht. dann wird der Speicherplatz frei. du kannst es vorher im Papierkorb endgültig löschen.
   *[other] sie werden { $erase_day } endgültig gelöscht. dann wird der Speicherplatz frei. du kannst sie vorher im Papierkorb endgültig löschen.
}

journal.window.home.originals.receipt.space.without.erase.day = { $quantity ->
    [one] der Speicherplatz wird frei, wenn es im Papierkorb endgültig gelöscht wird.
   *[other] der Speicherplatz wird frei, wenn sie im Papierkorb endgültig gelöscht werden.
}

journal.window.home.originals.row.contents.count = { $quantity ->
    [one] 1 Original · { $size }
   *[other] { $original_count } Originale · { $size }
    }

journal.window.home.originals.row.copied.by.backup = { $quantity ->
    [one] 1 Original durch deine Sicherung von deinem Gerät kopiert.
   *[other] { $original_count } Originale durch deine Sicherung von deinem Gerät kopiert.
    }

journal.window.home.originals.row.copied.by.backup.detail = { $quantity ->
    [one] es gibt keine Möglichkeit zu prüfen, ob es noch da ist.
   *[other] es gibt keine Möglichkeit zu prüfen, ob sie noch da sind.
    }

journal.window.home.originals.row.identity.stream = { $date_and_time } · { $stream_name }

journal.window.home.originals.row.marked.by.retention = { $quantity ->
    [one] 1 Original von deinen Aufbewahrungseinstellungen markiert.
   *[other] { $original_count } Originale von deinen Aufbewahrungseinstellungen markiert.
    }

journal.window.home.originals.row.marked.by.retention.detail = dieser Teil der Liste wird jeden Tag neu aufgebaut.

journal.window.home.originals.row.nothing.else.goes = { $quantity ->
    [one] wenn du es löschst, wird nichts anderes gelöscht.
   *[other] wenn du sie löschst, wird nichts anderes gelöscht.
}

journal.window.home.originals.selection.label = { $checkbox } dieses Element auswählen

journal.window.home.response.briefing.invalid = Fehlerhafte Briefing-Antwort

journal.window.home.response.pulse.failed = Puls konnte nicht geladen werden

journal.window.home.response.pulse.invalid = Fehlerhafte Puls-Antwort

journal.window.home.response.yesterday.failed = der gestrige Tag konnte nicht geladen werden.

journal.window.home.section.heading.connections = Verbindungen

journal.window.home.section.heading.getting.started = erste Schritte

journal.window.home.section.heading.next = nächste Schritte

journal.window.home.section.heading.your.week = deine Woche

journal.window.home.security.device = der solstone-App auf{ $slot1 }{ $device }{ $slot2 }fehlt eine Sicherheitskorrektur. aktualisiere sie auf{ $slot3 }{ $version }{ $slot4 }oder neuer.

journal.window.home.security.journal = deinem Journal fehlt eine Sicherheitskorrektur. aktualisiere es auf{ $slot1 }{ $version }{ $slot2 }oder neuer.

journal.window.home.security.unnamed.device = der solstone-App auf einem deiner Geräte fehlt eine Sicherheitskorrektur. aktualisiere sie auf { $version } oder neuer.

journal.window.home.setup.action.choose = wählen →

journal.window.home.setup.action.finish = fertigstellen →

journal.window.home.setup.agent.choose.connector = in{ $slot1 }{ $agent }, wähle

journal.window.home.setup.agent.description = lass{ $slot1 }{ $agent }{ $slot2 }oder einen anderen Agenten dein Journal lesen.

journal.window.home.setup.phone.download = hol dir solstone auf dein Telefon unter{ $slot1 }{ $site }, dann kopple es mit deinem Journal.

journal.window.home.setup.speech.package.repair = repariere die Journal-App oder installiere sie neu, dann starte dein Journal neu.

journal.window.home.shape.duplicates.count =
    { $quantity ->
       [one] 1 mögliches Duplikat
       *[other] { $count } mögliche Duplikate
    }

journal.window.home.shape.heading = bereit zum Gestalten

journal.window.home.shape.originals.count =
    { $quantity ->
       [one] 1 Original zu prüfen
       *[other] { $count } Originale zu prüfen
    }

journal.window.home.shape.suggestions.count =
    { $quantity ->
       [one] 1 Vorschlag zu prüfen
       *[other] { $count } Vorschläge zu prüfen
    }

journal.window.home.shape.voice.candidate = prüfen, ob das deine Stimme ist

journal.window.home.shape.voice.teach = dem Journal deine Stimme beibringen

journal.window.home.status.backup.attention = die verschlüsselte Sicherung braucht Aufmerksamkeit.

journal.window.home.status.backup.auth.failed = der Sicherungsschlüssel konnte dein Sicherungsziel nicht öffnen. prüfe die Sicherung unter Status.

journal.window.home.status.device.active = { $device } · { $relative }

journal.window.home.status.device.awaiting = { $device } · noch nichts hinzugefügt

journal.window.home.status.device.quiet = { $device } · seit { $age } ruhig

journal.window.home.status.device.turned.away = { $device } · Uploads abgewiesen

journal.window.home.status.devices.awaiting.count = { $quantity ->
    [one] 1 Gerät, von dem noch nichts hinzugefügt wurde
   *[other] { $count } Geräte, von denen noch nichts hinzugefügt wurde
}

journal.window.home.status.devices.none = es sind noch keine Geräte gekoppelt.

journal.window.home.status.devices.pair = Gerät koppeln

journal.window.home.status.headline.quiet = vorerst alles ruhig

journal.window.home.status.headline.ready.empty = dein Journal ist bereit

journal.window.home.status.headline.uncertain = gerade lässt sich nicht alles bestätigen

journal.window.home.status.import.action = prüfen und bestätigen

journal.window.home.status.import.more.count =
    { $quantity ->
       [one] 1 weiterer
       *[other] { $count } weitere
    }

journal.window.home.status.import.ready = { $source } · bereit zum Prüfen

journal.window.home.status.import.swept.note = dein Journal entfernt die wartende Kopie eine Stunde nach ihrer Ankunft.

journal.window.home.status.import.waiting.note = bereit zum Prüfen vor dem Start.

journal.window.home.status.search.attention = die Suche braucht Aufmerksamkeit.

journal.window.home.status.service.restarting = { $service } stoppt immer wieder und startet neu.

journal.window.home.status.service.stopped = { $service } hat angehalten und ist nicht von selbst neu gestartet.

journal.window.home.status.transcripts.today = heute in Erinnerungen ansehen

journal.window.home.text.backup.status.is.unavailable = Status der Sicherung ist nicht verfügbar.

journal.window.home.text.no.time.measured = keine Zeit gemessen

journal.window.home.text.originals.the.list.couldn.t.be = Originale · die Liste konnte nicht geladen werden.

journal.window.home.text.queued.work.status.is.unavailable = Status der Arbeit in der Warteschlange ist nicht verfügbar.

journal.window.home.text.service.status.is.unavailable = Dienststatus ist nicht verfügbar.

journal.window.home.text.the.backup.key.couldn.t.open = der Sicherungsschlüssel konnte dein Sicherungsziel nicht öffnen. prüfe die Sicherung im Zustand.

journal.window.home.time.ago.day = { $quantity ->
        [one] vor { $count } Tag
       *[other] vor { $count } Tagen
    }

journal.window.home.time.ago.hour = { $quantity ->
        [one] vor { $count } Stunde
       *[other] vor { $count } Stunden
    }

journal.window.home.time.ago.minute = { $quantity ->
        [one] vor { $count } Minute
       *[other] vor { $count } Minuten
    }

journal.window.home.time.ago.month = { $quantity ->
        [one] vor { $count } Monat
       *[other] vor { $count } Monaten
    }

journal.window.home.time.ago.second = { $quantity ->
        [one] vor { $count } Sekunde
       *[other] vor { $count } Sekunden
    }

journal.window.home.time.ago.week = { $quantity ->
        [one] vor { $count } Woche
       *[other] vor { $count } Wochen
    }

journal.window.home.today.activity.count = { $quantity ->
        [one] 1 Aktivität
       *[other] { $activity_count } Aktivitäten
    }

journal.window.home.today.activity.preview.count = { $quantity ->
        [one] { $preview_count } von { $activity_count } Aktivität
       *[other] { $preview_count } von { $activity_count } Aktivitäten
    }

journal.window.home.today.duration.hour.and.minute.count = { $quantity ->
       [one] { $hours } h { $minute_quantity ->
       [one] { $minutes } min
      *[other] { $minutes } min
    }
      *[other] { $hours } h { $minute_quantity ->
       [one] { $minutes } min
      *[other] { $minutes } min
    }
    }

journal.window.home.today.duration.hour.count = { $quantity ->
       [one] { $hours } h
      *[other] { $hours } h
    }

journal.window.home.today.duration.minute.count = { $quantity ->
       [one] { $minutes } min
      *[other] { $minutes } min
    }

journal.window.home.today.experiences.note = Erlebnisse von heute werden gruppiert, sobald der Tag zu Ende ist.

journal.window.home.today.facets.measured.count = { $quantity ->
        [one] Zeit in jeder Facette · gemessen für { $measured_count } von 1 Aktivität
       *[other] Zeit in jeder Facette · gemessen für { $measured_count } von { $activity_count } Aktivitäten
    }

journal.window.home.visible.text.add.your.phone = dein Telefon hinzufügen

journal.window.home.visible.text.and.authenticate = und authentifiziere dich.

journal.window.home.visible.text.choose.another.way.when.you.re = wähle einen anderen Weg, wenn du bereit bist. dein Journal behält bis dahin alles.

journal.window.home.visible.text.connect.an.agent = Agenten verbinden

journal.window.home.visible.text.connections.are.unavailable.right.now = Verbindungen sind gerade nicht verfügbar.

journal.window.home.visible.text.connections.found.in.your.journal = in deinem Journal gefundene Verbindungen

journal.window.home.visible.text.couldn.t.be.written.out = konnte nicht transkribiert werden.

journal.window.home.visible.text.downloading.the.local.model = das lokale Modell wird heruntergeladen

journal.window.home.visible.text.downloading.the.speech.model = das Spracherkennungsmodell wird heruntergeladen

journal.window.home.visible.text.from = vom

journal.window.home.visible.text.from.your.devices.and.apps = von deinen Geräten und Apps

journal.window.home.visible.text.hasn.t.been.written.out.yet = wurde noch nicht transkribiert.

journal.window.home.visible.text.it.appears.here.as.text = es erscheint hier als Text.

journal.window.home.visible.text.leave.out.of.this.week = in dieser Woche auslassen

journal.window.home.visible.text.left.out.of.this.week = in dieser Woche ausgelassen ·

journal.window.home.visible.text.loading.your.week = deine Woche wird geladen…

journal.window.home.visible.text.next = weiter

journal.window.home.visible.text.no.direct.connections.yet = noch keine direkten Verbindungen.

journal.window.home.visible.text.no.named.connections.yet = noch keine benannten Verbindungen.

journal.window.home.visible.text.no.speech.was.found.in.the = in diesem Segment wurde nichts Gesprochenes erkannt:

journal.window.home.visible.text.nothing.from.yesterday.to.write.up = nichts von gestern zum Aufschreiben.

journal.window.home.visible.text.nothing.from.yesterday.was.written.up = von gestern wurde nichts aufgeschrieben.

journal.window.home.visible.text.nothing.with.sound.has.reached.your = noch hat nichts mit Ton dein Journal erreicht. schalte das Mikrofon in der solstone-App ein, um das zu versuchen.

journal.window.home.visible.text.often.around.events.only = oft gemeinsam da · nur bei Terminen

journal.window.home.visible.text.on.your.calendar.only = nur in deinem Kalender

journal.window.home.visible.text.on.your.journal.s.computer.run = führe auf dem Computer mit deinem Journal Folgendes aus:

journal.window.home.visible.text.only.this.week.changes.the.memory = nur diese Woche ändert sich. die Erinnerung bleibt in deinem Journal.

journal.window.home.visible.text.opens.where.it.came.from.so = öffnet die Fundstelle, damit du sie prüfen kannst.

journal.window.home.visible.text.previous = zurück

journal.window.home.visible.text.say.a.sentence.out.loud = sag einen Satz laut

journal.window.home.visible.text.some.source.material.was.unavailable = ein Teil des Quellmaterials war nicht verfügbar:

journal.window.home.visible.text.speech.from = Gesprochenes vom

journal.window.home.visible.text.the.local.model.didn.t.finish = das lokale Modell wurde nicht fertig heruntergeladen.

journal.window.home.visible.text.the.segment.from = das Segment vom

journal.window.home.visible.text.the.speech.model.didn.t.finish = das Spracherkennungsmodell wurde nicht fertig heruntergeladen.

journal.window.home.visible.text.then.type = dann tippe

journal.window.home.visible.text.this.isn.t.right = das ist nicht richtig

journal.window.home.visible.text.try.again = erneut versuchen

journal.window.home.visible.text.waiting.for.the.next.segment.this = wartet auf das nächste Segment. das kann ein paar Minuten dauern.

journal.window.home.visible.text.was.written.out = wurde transkribiert.

journal.window.home.visible.text.what.this.summary.covers.wasn.t = was diese Zusammenfassung umfasst, wurde nicht mit ihr gespeichert.

journal.window.home.visible.text.yesterday.is.being.written.up = der gestrige Tag wird gerade aufgeschrieben…

journal.window.home.visible.text.your.journal.keeps.everything.until.you = dein Journal behält bis dahin alles.

journal.window.home.vitals.last.check.timestamp = letzte Prüfung: { $checked_at }.

journal.window.home.vitals.last.known = zuletzt bekannt:{ $slot1 }{ $issue }

journal.window.home.vitals.last.reached.timestamp = zuletzt dein Journal erreicht { $last_reached_at }

journal.window.home.week.card.empty = nichts aus dieser Woche wird angezeigt.

journal.window.home.week.card.first.choose = dein erster Wochenrückblick kommt, sobald du wählst, wo das Denken stattfindet.

journal.window.home.week.card.first.due.friday = dein erster Wochenrückblick kommt am Freitag.

journal.window.home.week.card.first.due.monday = dein erster Wochenrückblick kommt am Montag.

journal.window.home.week.card.first.due.saturday = dein erster Wochenrückblick kommt am Samstag.

journal.window.home.week.card.first.due.sunday = dein erster Wochenrückblick kommt am Sonntag.

journal.window.home.week.card.first.due.thursday = dein erster Wochenrückblick kommt am Donnerstag.

journal.window.home.week.card.first.due.tuesday = dein erster Wochenrückblick kommt am Dienstag.

journal.window.home.week.card.first.due.wednesday = dein erster Wochenrückblick kommt am Mittwoch.

journal.window.home.week.card.next.choose = dein nächster Wochenrückblick kommt, sobald du wählst, wo das Denken stattfindet.

journal.window.home.week.card.next.due.friday = dein nächster Wochenrückblick kommt am Freitag.

journal.window.home.week.card.next.due.monday = dein nächster Wochenrückblick kommt am Montag.

journal.window.home.week.card.next.due.saturday = dein nächster Wochenrückblick kommt am Samstag.

journal.window.home.week.card.next.due.sunday = dein nächster Wochenrückblick kommt am Sonntag.

journal.window.home.week.card.next.due.thursday = dein nächster Wochenrückblick kommt am Donnerstag.

journal.window.home.week.card.next.due.tuesday = dein nächster Wochenrückblick kommt am Dienstag.

journal.window.home.week.card.next.due.wednesday = dein nächster Wochenrückblick kommt am Mittwoch.

journal.window.home.week.card.unchecked = deine Woche konnte nicht geprüft werden.

journal.window.home.week.cell.accessible.left.out = { $weekday } { $day }, in deinem Journal, keine Erinnerung auf dieser Seite

journal.window.home.week.cell.accessible.memory = { $weekday } { $day }, eine Erinnerung von diesem Tag

journal.window.home.week.cell.accessible.not.ready = { $weekday } { $day }, war nicht rechtzeitig bereit

journal.window.home.week.cell.accessible.nothing.shared = { $weekday } { $day }, nichts in deinem Journal

journal.window.home.week.cell.accessible.unknown = { $weekday } { $day },{ $legacy_space }

journal.window.home.week.cell.accessible.unreadable = { $weekday } { $day }, ließ sich nicht lesen

journal.window.home.week.day.activities.summary =
    { $quantity ->
       [one] Aktivitäten an diesem Tag (1)
       *[other] Aktivitäten an diesem Tag ({ $count })
    }

journal.window.home.week.day.long.friday = Freitag

journal.window.home.week.day.long.monday = Montag

journal.window.home.week.day.long.saturday = Samstag

journal.window.home.week.day.long.sunday = Sonntag

journal.window.home.week.day.long.thursday = Donnerstag

journal.window.home.week.day.long.tuesday = Dienstag

journal.window.home.week.day.long.wednesday = Mittwoch

journal.window.home.week.day.open.activities = in Aktivitäten öffnen

journal.window.home.week.day.short.fri = Fr

journal.window.home.week.day.short.mon = Mo

journal.window.home.week.day.short.sat = Sa

journal.window.home.week.day.short.sun = So

journal.window.home.week.day.short.thu = Do

journal.window.home.week.day.short.tue = Di

journal.window.home.week.day.short.wed = Mi

journal.window.home.week.day.short.with.number = { $weekday }{ $slot1 }{ $day }

journal.window.home.week.days.heading = Tag für Tag

journal.window.home.week.days.unreadable = etwas von{ $slot1 }{ $days }{ $slot2 }konnte nicht gelesen werden.

journal.window.home.week.days.unready = { $quantity ->
        [one] { $days } war nicht rechtzeitig bereit.
       *[other] { $days } waren nicht rechtzeitig bereit.
    }

journal.window.home.week.end = das war deine Woche.

journal.window.home.week.intro.empty = nichts aus dieser Woche ist auf dieser Seite.

journal.window.home.week.intro.memories = { $quantity ->
    [one] deine Woche mit einer Erinnerung von einem Tag.
   *[other] deine Woche mit je einer Erinnerung aus { $count } Tagen.
}

journal.window.home.week.leave.out.apply.failed = das konnte nicht ausgelassen werden. nichts hat sich geändert.

journal.window.home.week.leave.out.undo.failed = das ließ sich nicht wieder anzeigen. nichts hat sich geändert.

journal.window.home.week.left.out.unreadable = deine ausgelassenen Erinnerungen ließen sich nicht prüfen, also wird alles angezeigt.

journal.window.home.week.load.failed = diese Woche ließ sich nicht laden. lade neu und versuch es noch einmal.

journal.window.home.week.menu.accessible.name = weitere Optionen für{ $slot1 }{ $day }

journal.window.home.week.month.april = April

journal.window.home.week.month.august = August

journal.window.home.week.month.december = Dezember

journal.window.home.week.month.february = Februar

journal.window.home.week.month.january = Januar

journal.window.home.week.month.july = Juli

journal.window.home.week.month.june = Juni

journal.window.home.week.month.march = März

journal.window.home.week.month.may = Mai

journal.window.home.week.month.november = November

journal.window.home.week.month.october = Oktober

journal.window.home.week.month.september = September

journal.window.home.week.navigation.next = { $week } →

journal.window.home.week.navigation.previous = ← { $week }

journal.window.home.week.navigation.today = Heute

journal.window.home.week.peek.briefing = aus dem Tagesbriefing für{ $slot1 }{ $day }

journal.window.home.week.peek.moment = diesen Moment öffnen →

journal.window.home.week.peek.thinking = es in Denken öffnen →

journal.window.home.week.said.heading = von dir gesagt

journal.window.home.week.said.leave.out.scope = nur diese Woche ändert sich. was du gesagt hast, bleibt in deinem Journal.

journal.window.home.week.said.open = dort öffnen, wo du es gesagt hast →

journal.window.home.week.said.unreadable = die Liste "von dir gesagt" konnte nicht gelesen werden.

journal.window.home.week.source.link = Quelle

journal.window.home.week.title.current = Woche vom{ $slot1 }{ $day }.{ $slot2 }{ $month }

journal.window.home.week.title.with.year = Woche vom{ $slot1 }{ $day }.{ $slot2 }{ $month }{ $slot3 }{ $year }

journal.window.home.week.unreadable.current = die Woche vom{ $slot1 }{ $day }.{ $slot2 }{ $month }{ $slot3 }ließ sich nicht lesen.

journal.window.home.week.unreadable.with.year = die Woche vom{ $slot1 }{ $day }.{ $slot2 }{ $month }{ $slot3 }{ $year } ließ sich nicht lesen.

journal.window.home.welcome.first.week.framing = das meiste, was dein Journal behält, wird nach etwa einer Woche nützlich. dann hat es genug von deinen Tagen, um Muster zu zeigen. hier siehst du, was schon passiert:

journal.window.home.window.explanation.backup.status.is.unavailable.right.now = der Status der Sicherung ist gerade nicht verfügbar.

journal.window.home.window.explanation.choose.where.the.thinking.happens = wähle, wo das Denken stattfindet

journal.window.home.window.explanation.couldn.t.bring.this.back.nothing = das ließ sich nicht wieder anzeigen. nichts hat sich geändert.

journal.window.home.window.explanation.couldn.t.leave.this.out.nothing = das konnte nicht ausgelassen werden. nichts hat sich geändert.

journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last = Erzählung ließ sich nicht aktualisieren. du siehst den letzten bekannten Stand.

journal.window.home.window.explanation.couldn.t.refresh.service.status.showing = Dienststatus konnte nicht aktualisiert werden. letzter bekannter Zustand wird angezeigt.

journal.window.home.window.explanation.finish.setting.up.confidential.processing = die vertrauliche Verarbeitung fertig einrichten

journal.window.home.window.explanation.finish.setting.up.local.thinking = lokales Denken fertig einrichten

journal.window.home.window.explanation.finish.setting.up.your.own.model = dein eigenes Modell fertig einrichten

journal.window.home.window.explanation.queued.work.status.is.unavailable.right = der Status der Arbeit in der Warteschlange ist gerade nicht verfügbar.

journal.window.home.window.explanation.reload.to.try.again = neu laden, um es erneut zu versuchen.

journal.window.home.window.explanation.service.status.is.unavailable.right.now = Dienststatus ist gerade nicht verfügbar.

journal.window.home.window.explanation.this.is.where.your.day.comes = hier findest du deinen Tag: was passiert ist, als Erzählung, und die Menschen und Dinge, die dabei waren. neue Abschnitte erscheinen, sobald das, was du mit der solstone-App teilst, in dein Journal eingeht.

journal.window.home.window.explanation.time.in.each.facet = Zeit in jeder Facette

journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing = der gestrige Tag erscheint hier, sobald die vertrauliche Verarbeitung eingerichtet ist.

journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking = der gestrige Tag erscheint hier, sobald lokales Denken eingerichtet ist.

journal.window.home.window.explanation.yesterday.shows.here.once.you.choose = der gestrige Tag erscheint hier, sobald du wählst, wo das Denken geschieht.

journal.window.home.window.explanation.yesterday.shows.here.once.your.own = der gestrige Tag erscheint hier, sobald dein eigenes Modell eingerichtet ist.

journal.window.home.window.explanation.yesterday.shows.here.the.morning.after = der gestrige Tag erscheint hier am Morgen, nachdem etwas in deinem Journal angekommen ist.

journal.window.home.window.explanation.your.first.day.shows.here.by = dein erster Tag erscheint hier spätestens um 10 Uhr, nach der ersten Nacht deines Journals.

journal.window.home.window.explanation.your.journal.s.computer.can.t = auf dem Computer deines Journals kann das Denken nicht lokal laufen

journal.window.home.yesterday.activities.heading = Aktivitäten

journal.window.home.yesterday.experiences.heading = Erlebnisse

journal.window.items.action.clear.filter = Filter zurücksetzen

journal.window.items.action.show.all = alles anzeigen

journal.window.items.audio.player.label = Audio der Aufnahme

journal.window.items.count.pages = {
        $quantity ->
        [one] 1 Seite
       *[other] { $count } Seiten
    }

journal.window.items.empty.action.import = Import öffnen

journal.window.items.empty.action.sources = Quellen öffnen

journal.window.items.empty.filter = hier passt nichts zu diesem Filter.

journal.window.items.empty.folder.kind.off = { $kind } sind für { $folder } ausgeschaltet. schalte sie für diesen Ordner in der solstone-App auf dem Gerät ein.

journal.window.items.empty.journal.body = Dokumente, Notizen, Transkripte, Fotos und Bildschirmfotos aus deinen Ordnern, Importen und von deinen Geräten erscheinen hier, sobald sie in deinem Journal sind.

journal.window.items.empty.journal.heading = noch nichts nach Art zum Durchsuchen

journal.window.items.empty.kind = noch keine { $kind } in deinem Journal.

journal.window.items.empty.scope.kind = noch keine { $kind } aus { $scope }.

journal.window.items.empty.sub = noch nichts unter "{ $sub }".

journal.window.items.error.item = dieses Element konnte nicht geladen werden.

journal.window.items.error.list = Elemente konnten nicht geladen werden.

journal.window.items.filter.label = Elemente filtern

journal.window.items.filter.placeholder = nach Titel, Datei oder Vorschau filtern

journal.window.items.import.generic = importierte Dateien

journal.window.items.kind.documents = Dokumente

journal.window.items.kind.notes = Notizen

journal.window.items.kind.photos = Fotos

journal.window.items.kind.screenshots = Bildschirmfotos

journal.window.items.kind.transcripts = Transkripte

journal.window.items.list.label = Elementliste

journal.window.items.loading = Elemente werden geladen…

journal.window.items.loading.detail = Element wird geladen…

journal.window.items.notice.degraded = einige Elemente konnten gerade nicht gelesen werden, daher ist diese Liste möglicherweise unvollständig.

journal.window.items.notice.scope.missing = dieser Ordner oder Import ist nicht mehr aufgeführt.

journal.window.items.photo.untitled = Foto

journal.window.items.reader.ai.description = generierte Beschreibung

journal.window.items.reader.choose = wähle ein Element, um es hier zu lesen.

journal.window.items.reader.close = schließen

journal.window.items.reader.jump.to = springen zu

journal.window.items.reader.merged.fallback = mehrere Elemente aus diesem Eintrag konnten nicht getrennt werden und werden daher hier zusammen angezeigt.

journal.window.items.reader.no.description = für dieses Bild ist noch keine Beschreibung gespeichert.

journal.window.items.reader.open.day = in Erinnerungen öffnen

journal.window.items.reader.open.photo.day = diesen Tag öffnen

journal.window.items.reader.screen.text = Text in diesem Bildschirmfoto

journal.window.items.reader.truncated = dieses Element ist groß, daher wird hier nur der erste Teil gezeigt. öffne es in der Ansicht Erinnerungen, um den Rest zu sehen.

journal.window.items.response.error.invalid.item = diese Elementadresse wurde nicht erkannt.

journal.window.items.response.error.invalid.kind = diese Elementart wurde nicht erkannt.

journal.window.items.response.error.invalid.scope = dieser Quellenfilter wurde nicht erkannt.

journal.window.items.response.error.item.not.found = dieses Element ist nicht mehr in deinem Journal.

journal.window.items.response.error.owner.required = diese Ansicht steht nur der Person zur Verfügung, der das Journal gehört.

journal.window.items.retry = erneut versuchen

journal.window.items.scope.all = alles

journal.window.items.scope.group.folders = Ordner

journal.window.items.scope.group.imports = Importe

journal.window.items.scope.label = Quelle

journal.window.items.show.more = mehr anzeigen ({ $remaining } übrig)

journal.window.items.source.email = E-Mail

journal.window.items.source.import = Import

journal.window.items.source.obsidian = Obsidian

journal.window.items.source.photos = Fotos

journal.window.items.source.recording = Aufnahme

journal.window.items.source.screenshots = Bildschirmfotos

journal.window.items.sub.all = alle

journal.window.items.sub.audio = Audio

journal.window.items.sub.devices = Geräte

journal.window.items.sub.folders = Ordner

journal.window.items.sub.imported = importiert

journal.window.items.sub.obsidian = Obsidian

journal.window.items.sub.pdf = PDFs

journal.window.items.sub.text = Text

journal.window.items.sub.text.transcripts = Texttranskripte

journal.window.items.sub.word.other = Word und andere

journal.window.items.subtitle = Dokumente, Notizen, Transkripte, Fotos und Bildschirmfotos in deinem Journal.

journal.window.items.tabs.kind.label = Elementart

journal.window.items.tabs.sub.label = innerhalb der Art filtern

journal.window.items.title = Elemente

journal.window.loading.activities = Aktivitäten werden geladen…

journal.window.loading.agents = Agenten werden geladen…

journal.window.loading.backup = Sicherung wird geladen…

journal.window.loading.day = Tag wird geladen…

journal.window.loading.entities = Entitäten werden geladen…

journal.window.loading.facets = Facetten werden geladen…

journal.window.loading.health = Zustand wird geladen…

journal.window.loading.home = dein Tag wird geladen…

journal.window.loading.import = Importe werden geladen…

journal.window.loading.map = Karte wird geladen…

journal.window.loading.more = Mehr wird geladen…

journal.window.loading.network = Geräte werden geladen…

journal.window.loading.profile = Profil wird geladen…

journal.window.loading.records = Datensätze werden geladen…

journal.window.loading.search = Suche wird geladen…

journal.window.loading.settings = Einstellungen werden geladen…

journal.window.loading.sources = Quellen werden geladen…

journal.window.loading.speakers = Sprecher werden geladen…

journal.window.loading.stats = Statistiken werden geladen…

journal.window.loading.status = Status wird geladen…

journal.window.loading.support = Support wird geladen…

journal.window.loading.thinking = Denkeinstellungen werden geladen…

journal.window.loading.transcripts = Transkripte werden geladen…

journal.window.loading.year = Jahr wird geladen…

journal.window.more.agents.count = { $quantity ->
        [one] { $count } verbunden
       *[other] { $count } verbunden
    }

journal.window.more.coverage.start = seit { $date }

journal.window.more.entities.count = { $quantity ->
        [one] { $count } behalten
       *[other] { $count } behalten
    }

journal.window.more.field.label.filter.views = Ansichten filtern

journal.window.more.field.placeholder.type.to.filter.views = tippen, um Ansichten zu filtern

journal.window.more.group.runs = wie es läuft

journal.window.more.group.shape = was du gestaltest

journal.window.more.imports.count = { $quantity ->
        [one] 1 Import
       *[other] { $count } Importe
    }

journal.window.more.items.count = {
        $quantity ->
        [one] 1 Element
       *[other] { $count } Elemente
    }

journal.window.more.page.heading.more = mehr

journal.window.more.pin.status.action.pin =     { $view ->
       [agents] Agenten an die Seitenleiste anheften
       [activities] Aktivitäten an die Seitenleiste anheften
       [backup] Sicherung an die Seitenleiste anheften
       [body] Körper an die Seitenleiste anheften
       [curation] Vorschläge an die Seitenleiste anheften
       [entities] Entitäten an die Seitenleiste anheften
       [health] Status an die Seitenleiste anheften
       [home] Heute an die Seitenleiste anheften
       [import] Import an die Seitenleiste anheften
       [map] Karte an die Seitenleiste anheften
       [more] Mehr an die Seitenleiste anheften
       [network] Netzwerk an die Seitenleiste anheften
       [search] Suche an die Seitenleiste anheften
       [settings] Einstellungen an die Seitenleiste anheften
       [sources] Quellen an die Seitenleiste anheften
       [speakers] Sprecher an die Seitenleiste anheften
       [stats] Statistiken an die Seitenleiste anheften
       [support] Support an die Seitenleiste anheften
       [thinking] Denken an die Seitenleiste anheften
       [transcripts] Transkripte an die Seitenleiste anheften
       [year] Jahr an die Seitenleiste anheften
       *[other] { $view_name } an die Seitenleiste anheften
    }

journal.window.more.pin.status.action.unpin =     { $view ->
       [agents] Agenten von der Seitenleiste losheften
       [activities] Aktivitäten von der Seitenleiste losheften
       [backup] Sicherung von der Seitenleiste losheften
       [body] Körper von der Seitenleiste losheften
       [curation] Vorschläge von der Seitenleiste losheften
       [entities] Entitäten von der Seitenleiste losheften
       [health] Status von der Seitenleiste losheften
       [home] Heute von der Seitenleiste losheften
       [import] Import von der Seitenleiste losheften
       [map] Karte von der Seitenleiste losheften
       [more] Mehr von der Seitenleiste losheften
       [network] Netzwerk von der Seitenleiste losheften
       [search] Suche von der Seitenleiste losheften
       [settings] Einstellungen von der Seitenleiste losheften
       [sources] Quellen von der Seitenleiste losheften
       [speakers] Sprecher von der Seitenleiste losheften
       [stats] Statistiken von der Seitenleiste losheften
       [support] Support von der Seitenleiste losheften
       [thinking] Denken von der Seitenleiste losheften
       [transcripts] Transkripte von der Seitenleiste losheften
       [year] Jahr von der Seitenleiste losheften
       *[other] { $view_name } von der Seitenleiste losheften
    }

journal.window.more.review.count = { $quantity ->
        [one] { $count } zum Prüfen
       *[other] { $count } zum Prüfen
    }

journal.window.more.suggestions.pending = { $count }{ $slot1 }zum Prüfen

journal.window.more.text.no.devices.yet = noch keine Geräte

journal.window.more.text.none.yet = noch nichts

journal.window.more.text.not.set.up.yet = noch nicht eingerichtet

journal.window.more.text.nothing.to.review = nichts zu prüfen

journal.window.more.text.nothing.yet = noch nichts

journal.window.more.tooltip.always.in.the.side.rail = immer in der Seitenleiste

journal.window.more.visible.text.couldn.t.save.that.try.again = das konnte nicht gespeichert werden. versuch es noch einmal.

journal.window.more.visible.text.every.view.your.journal.has.what = jede Ansicht, die dein Journal hat: was jede zeigt und woher ihre Inhalte kommen.

journal.window.more.visible.text.no.views.match.that = keine Ansichten passen dazu.

journal.window.more.window.explanation.fix.and.tidy.what.it.keeps = korrigieren und aufräumen, was es behält

journal.window.more.window.explanation.set.it.up.and.keep.it = richte es ein und lass es laufen

journal.window.more.window.explanation.what.your.journal.keeps = was dein Journal behält

journal.window.more.window.explanation.your.days.as.your.journal.holds = deine Tage, wie dein Journal sie festhält

journal.window.pin.offer.action.pin = 
    { $view ->
       [body] Ansicht Körper anheften
       [map] Karte anheften
       [speakers] Sprecher anheften
       *[other] { $view_name } anheften
    }

journal.window.pin.offer.body.text = dein Journal hat jetzt Einträge in der Ansicht Körper.

journal.window.pin.offer.experiences.text = dein Journal hat jetzt Erlebnisse.

journal.window.pin.offer.import.apple.text = dein Export aus Apple Health hat der Ansicht Körper Einträge hinzugefügt.

journal.window.pin.offer.import.strava.text = dein Strava-Export hat der Ansicht Körper Einträge hinzugefügt.

journal.window.pin.offer.items.text = dein Journal hat jetzt Elemente nach Art zum Durchsuchen.

journal.window.pin.offer.map.location.text = dein Journal hat jetzt Ortsdaten unter Karte.

journal.window.pin.offer.map.text = dein Journal hat jetzt Orte unter Karte.

journal.window.pin.offer.not.now = jetzt nicht

journal.window.pin.offer.open.body = Ansicht Körper öffnen

journal.window.pin.offer.pinned = 
    { $view ->
       [body] die Ansicht Körper ist angeheftet.
       [map] die Ansicht Karte ist angeheftet.
       [speakers] die Ansicht Sprecher ist angeheftet.
       *[other] die Ansicht { $view_name } ist angeheftet.
    }

journal.window.pin.offer.speakers.named.text = dein Journal hat jetzt Stimmen unter Sprecher.

journal.window.pin.offer.speakers.text = dein Journal hat jetzt unbenannte Stimmen unter Sprecher.

journal.window.pin.offer.undo = rückgängig machen

journal.window.search.agent.action = Aktion

journal.window.search.agent.activity = Aktivität

journal.window.search.agent.audio = Audio

journal.window.search.agent.audio.transcript = Audio-Transkript

journal.window.search.agent.body = Körper

journal.window.search.agent.brief = Kurzfassung

journal.window.search.agent.browser = Browser

journal.window.search.agent.calendar = Kalender

journal.window.search.agent.conversation.transcript = Gesprächstranskript

journal.window.search.agent.describe = Beschreibung

journal.window.search.agent.desktop.activity = Desktop-Aktivität

journal.window.search.agent.document.transcript = Dokument-Transkript

journal.window.search.agent.documents = Dokumente

journal.window.search.agent.entity.attached = aus Personen und Projekten deines Journals

journal.window.search.agent.entity.detected = aus Personen und Projekten deines Journals

journal.window.search.agent.event = Ereignis

journal.window.search.agent.event.transcript = Ereignis-Transkript

journal.window.search.agent.flow = Flow

journal.window.search.agent.granola = Granola

journal.window.search.agent.image.transcript = Bild-Transkript

journal.window.search.agent.import = Import

journal.window.search.agent.imported = importiert

journal.window.search.agent.location = Ort

journal.window.search.agent.memory = Erinnerung

journal.window.search.agent.morning.briefing = Morgenbriefing

journal.window.search.agent.note.transcript = Notiz-Transkript

journal.window.search.agent.objects = Objekte

journal.window.search.agent.observation = aus Personen und Projekten deines Journals

journal.window.search.agent.possible.names = mögliche Namen

journal.window.search.agent.protected.video = geschütztes Video

journal.window.search.agent.pulse = Puls

journal.window.search.agent.reflection = Rückblick

journal.window.search.agent.screen = Bildschirm

journal.window.search.agent.screen.text = Bildschirmtext

journal.window.search.agent.screenshot.transcript = Bildschirmfoto-Transkript

journal.window.search.agent.sense = Segmentanalyse

journal.window.search.agent.session.review = Sitzungsprüfung

journal.window.search.agent.story = Geschichte

journal.window.search.agent.topics = Themen

journal.window.search.banner.absent = dein Journal hat seinen Suchindex noch nicht erstellt.

journal.window.search.banner.absent.waiting =
    { $waiting_quantity ->
       [one] dein Journal hat seinen Suchindex noch nicht erstellt (1 Eintrag wartet).
       *[other] dein Journal hat seinen Suchindex noch nicht erstellt ({ $waiting } Einträge warten).
    }

journal.window.search.banner.behind = die Suche ist noch nicht auf dem Stand deines Journals. einige Ergebnisse können veraltet sein.

journal.window.search.banner.behind.changes =
    { $changes_quantity ->
       [one] die Suche holt 1 Änderung nach. einige Ergebnisse können daher veraltet sein.
       *[other] die Suche holt { $changes } Änderungen nach. einige Ergebnisse können daher veraltet sein.
    }

journal.window.search.banner.build.action = Suchindex erstellen

journal.window.search.banner.failing = es gibt ein Problem mit dem Suchindex. Ergebnisse können unvollständig oder nicht verfügbar sein.

journal.window.search.banner.open.status = Status öffnen

journal.window.search.banner.rebuilding = Suchindex wird erstellt…

journal.window.search.banner.rebuilding.progress = Suchindex wird erstellt… ({ $indexed } von { $discovered } Einträgen indiziert)

journal.window.search.banner.rebuilding.waiting =
    { $waiting_quantity ->
       [one] Suchindex wird erstellt… (1 Eintrag wartet)
       *[other] Suchindex wird erstellt… ({ $waiting } Einträge warten)
    }

journal.window.search.banner.unreadable = der Suchindex konnte nicht gelesen werden. die Suche ist gerade nicht verfügbar.

journal.window.search.banner.update.action = jetzt aktualisieren

journal.window.search.banner.update.busy = wird aktualisiert…

journal.window.search.banner.update.failed = die Aktualisierung des Suchindex konnte nicht gestartet werden. versuch es erneut.

journal.window.search.count.results.across.days = { $match_quantity ->
    [one] { $day_quantity ->
        [one] { $match_count } Treffer über { $day_count } Tag.
       *[other] { $match_count } Treffer über { $day_count } Tage.
    }
   *[other] { $day_quantity ->
        [one] { $match_count } Treffer über { $day_count } Tag.
       *[other] { $match_count } Treffer über { $day_count } Tage.
    }
}

journal.window.search.count.results.shown.for.day = { $match_quantity ->
    [one] { $shown_quantity ->
        [one] bester Treffer für diesen Tag: { $shown_count } von { $match_count }.
       *[other] beste Treffer für diesen Tag: { $shown_count } von { $match_count }.
    }
   *[other] { $shown_quantity ->
        [one] bester Treffer für diesen Tag: { $shown_count } von { $match_count }.
       *[other] beste Treffer für diesen Tag: { $shown_count } von { $match_count }.
    }
}

journal.window.search.date.from = von

journal.window.search.date.invalid = wähle ein Enddatum am oder nach dem Startdatum.

journal.window.search.date.range = Datumsbereich

journal.window.search.date.through = bis

journal.window.search.entry.as.indexed = wie zuletzt indexiert

journal.window.search.entry.close = Eintrag schließen

journal.window.search.entry.loading = Eintrag wird geladen…

journal.window.search.entry.open = passenden Eintrag lesen

journal.window.search.entry.reindexed = diese Datei wurde nach deiner Suche erneut indexiert, deshalb passt das vielleicht nicht zum Ergebnis

journal.window.search.entry.stored.record = der gespeicherte Datensatz

journal.window.search.glow.label = Glow
journal.window.search.glow.modality.front = Frontkamera
journal.window.search.glow.modality.rear = Rückkamera
journal.window.search.glow.modality.typed = getippt
journal.window.search.glow.open = Glow öffnen
journal.window.search.heading = dein Journal durchsuchen

journal.window.search.hit.names = Namen

journal.window.search.link.agents = in Agenten öffnen

journal.window.search.link.day = diesen Tag öffnen →

journal.window.search.link.entity = Entität öffnen

journal.window.search.link.map = auf der Karte öffnen

journal.window.search.link.transcript = in Erinnerungen öffnen

journal.window.search.link.week = diese Woche öffnen →

journal.window.search.message.assistant = Assistent

journal.window.search.message.everyone = alle

journal.window.search.message.meta = { $sender } an { $recipients }

journal.window.search.message.meta.subject = { $base } · { $subject }

journal.window.search.message.sender.subject = { $sender } · { $subject }

journal.window.search.message.unknown = Unbekannt

journal.window.search.message.you = du

journal.window.search.paging.accessible.name = Suchergebnisseiten

journal.window.search.paging.day = mehr von diesem Tag

journal.window.search.paging.first = zurück zu den ersten Ergebnissen

journal.window.search.paging.newer = neuere Tage mit Treffern

journal.window.search.paging.older = ältere Tage mit Treffern

journal.window.search.query.label = Wörter oder Ausdruck

journal.window.search.query.placeholder = was möchtest du finden?

journal.window.search.query.submit = suchen

journal.window.search.response.agent.name = Agentenname darf nicht leer sein und keinen Pfad enthalten

journal.window.search.response.date.format = { $field }{ $slot1 }muss { $slot2 } sein

journal.window.search.response.date.real = { $field }{ $slot1 }muss ein gültiges Datum sein

journal.window.search.response.date.reverse = { $slot1 } muss <= { $slot2 } sein

journal.window.search.response.day.format = { $slot1 } muss { $slot2 } sein

journal.window.search.response.entry.absent = dieser Eintrag ist nicht mehr indexiert. suche erneut, um die Ergebnisse zu aktualisieren.

journal.window.search.response.entry.invalid = ungültige Eintragsreferenz

journal.window.search.response.entry.large = dieser Eintrag ist zu lang, um ihn hier anzuzeigen.

journal.window.search.response.file.not.found = diese Datei ist nicht verfügbar.

journal.window.search.response.file.read.failed = diese Datei konnte nicht gelesen werden.

journal.window.search.response.filter.agent = es gibt keinen Agenten namens{ $slot1 }{ $name }. Agenten:{ $slot2 }{ $available }

journal.window.search.response.filter.facet = es gibt keine Facette namens{ $slot1 }{ $name }. Facetten:{ $slot2 }{ $available }

journal.window.search.response.index.read.detail = der Suchindex konnte nicht gelesen werden. versuch es noch einmal.

journal.window.search.response.invalid.day = dieser Tag konnte nicht verwendet werden.

journal.window.search.response.invalid.path = dieser Pfad konnte nicht verwendet werden.

journal.window.search.response.invalid.value = einer dieser Werte konnte nicht verwendet werden.

journal.window.search.response.read.agent.absent = für diesen Tag wurde keine Ausgabe dieser Art gefunden

journal.window.search.response.read.bound = { $slot1 } muss für { $slot3 }-Lesezugriffe { $slot2 } sein

journal.window.search.response.read.entity = Entitätsergebnisse haben keine Datei zum Lesen

journal.window.search.response.read.entry.fields = ein indexierter Eintrag braucht { $slot1 }, { $slot2 } und { $slot3 } aus demselben Suchergebnis

journal.window.search.response.read.failed = Journaldatei konnte nicht gelesen werden

journal.window.search.response.read.file.absent = Journaldatei nicht gefunden

journal.window.search.response.read.mixed.entry = ein indexierter Eintrag kann nicht mit { $slot1 }, { $slot2 } oder { $slot3 } kombiniert werden

journal.window.search.response.read.mixed.file = { $slot1 } lässt sich nicht mit { $slot2 }, { $slot3 } oder { $slot4 } kombinieren

journal.window.search.response.read.required = { $slot1 } oder { $slot2 } ist erforderlich

journal.window.search.response.read.suffix = entferne das Suchergebnis-Suffix { $slot1 }, bevor du einen Pfad liest

journal.window.search.response.search.failed = dein Journal konnte gerade nicht durchsucht werden.

journal.window.search.response.segment.invalid = ungültiger Segmentschlüssel

journal.window.search.status.details = Details

journal.window.search.status.empty.query = gib ein Wort oder eine Wortgruppe ein, um dein Journal zu durchsuchen.

journal.window.search.status.entry.failed = dieser Eintrag konnte nicht geöffnet werden.{ $slot1 }{ $detail }

journal.window.search.status.entry.failure.details = dieser Eintrag ließ sich nicht öffnen. { $detail } { $diagnostic }

journal.window.search.status.entry.failure.retry = dieser Eintrag ließ sich nicht öffnen. versuch es noch einmal.

journal.window.search.status.entry.failure.retry.diagnostic = dieser Eintrag konnte nicht geöffnet werden. versuch es noch einmal. { $diagnostic }

journal.window.search.status.failure.index.absent = dein Journal ließ sich nicht durchsuchen: dein Journal hat noch keinen Suchindex.

journal.window.search.status.failure.index.empty = dein Journal konnte nicht durchsucht werden: es ist noch nichts indexiert.

journal.window.search.status.failure.index.locked = dein Journal ließ sich nicht durchsuchen: der Suchindex ist gerade belegt.

journal.window.search.status.failure.index.unreadable = dein Journal konnte nicht durchsucht werden: der Suchindex konnte nicht gelesen werden.

journal.window.search.status.failure.retry = dein Journal ließ sich nicht durchsuchen. versuch es noch einmal.

journal.window.search.status.index.rebuilding = die Suche wird neu aufgebaut, daher können ältere Tage vorerst fehlen.

journal.window.search.status.initial = durchsuche dein ganzes Journal. setze "genaue Wortfolge" in Anführungszeichen oder wähle oben einen Zeitraum – das geht schneller.

journal.window.search.status.loading = dein Journal wird durchsucht…

journal.window.search.status.narrow = füge Wörter hinzu, um diese Treffer einzugrenzen.

journal.window.search.status.none = keine Treffer. versuch es mit weniger Wörtern oder einem breiteren Datumsbereich.

journal.window.search.status.progress = Suche läuft noch…{ $slot1 }{ $seconds }{ $slot2 }s.

journal.window.search.status.progress.all.days = Suche läuft noch…{ $slot1 }{ $seconds }{ $slot2 }s. ein einzelner Tag ist meist viel schneller.

journal.window.search.status.relaxed = deine genaue Suche hatte keine Treffer. hier sind Treffer einer breiteren Suche.

journal.window.search.status.retry = erneut versuchen

journal.window.search.status.search.failed.other = dein Journal konnte nicht durchsucht werden.{ $slot1 }{ $detail }

journal.window.shared.api.authentication.required = Authentifizierung erforderlich

journal.window.shared.api.malformed.response = Fehlerhafte Serverantwort

journal.window.shared.api.request.failed = das hat nicht funktioniert. versuch es gleich noch einmal.

journal.window.shared.api.request.failed.http = Anfrage fehlgeschlagen (HTTP{ $slot1 }{ $http_status })

journal.window.shared.api.window.explanation.couldn.t.finish.that.request = diese Anfrage konnte nicht abgeschlossen werden.

journal.window.shared.app.disclosure.label.show.details = Details anzeigen

journal.window.shared.app.label.try.now = Jetzt versuchen

journal.window.shared.app.notice.background.task = Hintergrundaufgabe von{ $slot1 }{ $app_name }

journal.window.shared.app.notification.segments = { $count }{ $slot1 }Segmente

journal.window.shared.app.notification.title = Benachrichtigung

journal.window.shared.app.request.failed = das hat nicht funktioniert. versuch es gleich noch einmal.

journal.window.shared.write.unconfirmed = eine deiner Änderungen konnte nicht bestätigt werden. vielleicht ist sie schon erledigt. prüfe das, bevor du es erneut versuchst.

journal.window.shared.write.not.sent = eine deiner Änderungen wurde nicht gespeichert. versuche es erneut.

journal.window.shared.write.again.question = eine frühere Änderung hier ist vielleicht schon durchgegangen oder könnte noch durchgehen. die neue Änderung trotzdem vornehmen?

journal.window.shared.write.again.action = neue Änderung vornehmen

journal.window.shared.app.visible.text.click.to.copy = (zum Kopieren klicken)

journal.window.shared.app.visible.text.copied = (kopiert)

journal.window.shared.app.visible.text.reason.code = Ursachencode:

journal.window.shared.app.visible.text.reference = Referenz:

journal.window.shared.app.visible.text.server.reason = Grund laut Server:

journal.window.shared.app.visible.text.still.working = arbeitet noch…

journal.window.shared.app.visible.text.time = Zeit:

journal.window.shared.app.window.explanation.also.remove.it.from.your.backups = es auch aus deinen Sicherungen entfernen

journal.window.shared.app.window.explanation.also.remove.them.from.your.backups = sie auch aus deinen Sicherungen entfernen

journal.window.shared.app.window.explanation.backup.is.paused.so.this.happens = die Sicherung ist pausiert, also passiert das, sobald du sie fortsetzt.

journal.window.shared.app.window.explanation.couldn.t.load.this.section = dieser Abschnitt ließ sich nicht laden

journal.window.shared.app.window.explanation.couldn.t.reach.your.journal.some = dein Journal war nicht erreichbar. einige Hintergrundaktualisierungen sind pausiert.

journal.window.shared.app.window.explanation.reload.to.try.again = neu laden, um es erneut zu versuchen.

journal.window.shared.app.window.explanation.removing.it.from.your.backups.next = es wird als Nächstes aus deinen Sicherungen entfernt.

journal.window.shared.app.window.explanation.removing.it.from.your.backups.once = es wird aus deinen Sicherungen entfernt, sobald du die Sicherung fortsetzt.

journal.window.shared.app.window.explanation.removing.them.from.your.backups.next = sie werden als Nächstes aus deinen Sicherungen entfernt.

journal.window.shared.app.window.explanation.removing.them.from.your.backups.once = sie werden aus deinen Sicherungen entfernt, sobald du die Sicherung fortsetzt.

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a = dann kann das Wiederherstellen deines Journals aus einer Sicherung es nicht zurückholen. deine Sicherungen bleiben, mit allem anderen darin.

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a.variant2 = dann kann das Wiederherstellen deines Journals aus einer Sicherung sie nicht zurückbringen. deine Sicherungen bleiben, mit allem anderen darin.

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your = dein Journal konnte deine Sicherungen gerade nicht prüfen, daher bleiben sie unverändert. um es auch aus deinen Sicherungen zu entfernen, warte und lösche es später endgültig.

journal.window.shared.console.link.message.count = { $quantity ->
        [one] Systemnachrichten ({ $count })
       *[other] Systemnachrichten ({ $count })
    }

journal.window.shared.console.link.unread.count = { $quantity ->
        [one] Systemnachrichten, { $count } ungelesen
       *[other] Systemnachrichten, { $count } ungelesen
    }

journal.window.shared.console.snapshot.message.count = { $quantity ->
    [one] Momentaufnahme mit { $count } Systemnachricht
   *[other] Momentaufnahme mit { $count } Systemnachrichten
}

journal.window.shared.date.format.day.time = { $day },{ $slot1 }{ $time }

journal.window.shared.date.format.duration.hour.and.minute.count = { $quantity ->
        [one] { $hours } h { $minutes_quantity ->
        [one] { $minutes } min
       *[other] { $minutes } min
    }
       *[other] { $hours } h { $minutes_quantity ->
        [one] { $minutes } min
       *[other] { $minutes } min
    }
    }

journal.window.shared.date.format.duration.hour.count = { $quantity ->
        [one] { $hours } h
       *[other] { $hours } h
    }

journal.window.shared.date.format.duration.minute.and.second.count = { $quantity ->
        [one] { $minutes } min { $seconds_quantity ->
        [one] { $seconds } s
       *[other] { $seconds } s
    }
       *[other] { $minutes } min { $seconds_quantity ->
        [one] { $seconds } s
       *[other] { $seconds } s
    }
    }

journal.window.shared.date.format.duration.minute.count = { $quantity ->
        [one] { $minutes } min
       *[other] { $minutes } min
    }

journal.window.shared.date.format.duration.second.count = { $quantity ->
        [one] { $seconds } s
       *[other] { $seconds } s
    }

journal.window.shared.date.format.duration.unavailable = Dauer nicht verfügbar

journal.window.shared.date.format.import.audio = Audio

journal.window.shared.date.format.import.document = Dokumente

journal.window.shared.date.format.import.ics = Kalender

journal.window.shared.date.format.import.image = Bilder

journal.window.shared.date.format.import.journal.archive = ein anderes Journal

journal.window.shared.date.format.import.obsidian = Notizen

journal.window.shared.date.format.imported.source.label = { $source_name }{ $slot1 }· importiert

journal.window.shared.date.format.lane.byo = dein eigenes Modell

journal.window.shared.date.format.lane.default = Verarbeitung

journal.window.shared.date.format.lane.local = lokales Denken

journal.window.shared.date.format.lane.spp = vertrauliche Verarbeitung

journal.window.shared.date.format.months.since.apr = Apr

journal.window.shared.date.format.months.since.aug = Aug

journal.window.shared.date.format.months.since.dec = Dez

journal.window.shared.date.format.months.since.feb = Feb

journal.window.shared.date.format.months.since.jan = Jan

journal.window.shared.date.format.months.since.jul = Jul

journal.window.shared.date.format.months.since.jun = Jun

journal.window.shared.date.format.months.since.mar = Mär

journal.window.shared.date.format.months.since.may = Mai

journal.window.shared.date.format.months.since.nov = Nov

journal.window.shared.date.format.months.since.oct = Okt

journal.window.shared.date.format.months.since.sep = Sep

journal.window.shared.date.format.source.browser = dein Browser

journal.window.shared.date.format.source.phone = dein Telefon

journal.window.shared.date.format.source.terminal = dein Terminal

journal.window.shared.date.format.source.unknown = Quelle unbekannt

journal.window.shared.date.format.source.watch = deine Uhr

journal.window.shared.date.format.time.unavailable = Zeit nicht verfügbar

journal.window.shared.date.nav.accessible.name.change.date.level = Zeitebene wechseln

journal.window.shared.date.nav.accessible.name.go.to.today = zu heute springen

journal.window.shared.date.nav.accessible.name.next = weiter

journal.window.shared.date.nav.accessible.name.next.day = nächster Tag

journal.window.shared.date.nav.accessible.name.previous = zurück

journal.window.shared.date.nav.accessible.name.previous.day = vorheriger Tag

journal.window.shared.date.nav.cell.date.and.count = { $day_label }, { $quantity_label }

journal.window.shared.date.nav.days.counting = Tage werden noch gezählt…

journal.window.shared.date.nav.days.loading = Tage werden geladen…

journal.window.shared.date.nav.index.failed.day.count = { $quantity ->
        [one] 1 Tag konnte nicht gezählt werden. die Zählung läuft weiter.
       *[other] { $count } Tage konnten nicht gezählt werden. die Zählung läuft weiter.
    }

journal.window.shared.date.nav.months.label.april = April

journal.window.shared.date.nav.months.label.august = August

journal.window.shared.date.nav.months.label.december = Dezember

journal.window.shared.date.nav.months.label.february = Februar

journal.window.shared.date.nav.months.label.january = Januar

journal.window.shared.date.nav.months.label.july = Juli

journal.window.shared.date.nav.months.label.june = Juni

journal.window.shared.date.nav.months.label.march = März

journal.window.shared.date.nav.months.label.may = Mai

journal.window.shared.date.nav.months.label.november = November

journal.window.shared.date.nav.months.label.october = Oktober

journal.window.shared.date.nav.months.label.september = September

journal.window.shared.date.nav.months.loading = Monate werden geladen…

journal.window.shared.date.nav.visible.text.pick.a.day = wähl einen Tag

journal.window.shared.date.nav.visible.text.today = heute

journal.window.shared.date.nav.visible.text.try.again = erneut versuchen

journal.window.shared.date.nav.week.current = Diese Woche

journal.window.shared.date.nav.week.headline.month.day = Woche ab{ $slot1 }{ $day }.{ $slot2 }{ $month }

journal.window.shared.date.nav.week.option.month.day = Woche ab{ $slot1 }{ $day }.{ $slot2 }{ $month }

journal.window.shared.date.nav.week.previous = Letzte Woche

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.days.have = es ließ sich nicht laden, an welchen Tagen es Inhalte gibt.

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.months.have = es ließ sich nicht laden, in welchen Monaten es Inhalte gibt.

journal.window.shared.day.grid.calendar.year = { $year }{ $slot1 }Kalender

journal.window.shared.day.grid.cell.date.and.count = { $day_label }: { $quantity_label }

journal.window.shared.day.grid.cell.date.and.pending.count = { $day_label }: { $quantity_label }, Zusammenführung steht aus

journal.window.shared.day.grid.range.cleared = Bereich aufgehoben

journal.window.shared.day.grid.visible.text.less = weniger

journal.window.shared.day.grid.visible.text.more = mehr

journal.window.shared.day.grid.visible.text.none = nichts

journal.window.shared.day.grid.visible.text.open = öffnen →

journal.window.shared.day.grid.visible.text.pending.rollup = Zusammenführung steht aus

journal.window.shared.day.grid.visible.text.yes = ja

journal.window.shared.diagnostic.console.reason.code = Ursachencode

journal.window.shared.diagnostic.console.server.reason = Grund laut Server

journal.window.shared.diagnostic.console.visible.text.http = · HTTP

journal.window.shared.error.handler.window.explanation.couldn.t.load.part.of.this = ein Teil dieser Seite konnte nicht geladen werden.

journal.window.shared.error.handler.window.explanation.navigation.aborted.a.read = Navigation hat einen Lesevorgang abgebrochen:

journal.window.shared.error.handler.window.explanation.something.on.this.page.didn.t = etwas auf dieser Seite hat nicht funktioniert.

journal.window.shared.gate.drawer.audio.recordings.count = { $quantity ->
    [one] Aufnahmen mit Audio: { $count }
   *[other] Aufnahmen mit Audio: { $count }
}

journal.window.shared.gate.drawer.manual.tags.count = { $quantity ->
    [one] beigebrachte Äußerung: { $count }
   *[other] beigebrachte Äußerungen: { $count }
}

journal.window.shared.gate.drawer.median.length = Medianlänge

journal.window.shared.gate.drawer.open.label = warum noch nicht?

journal.window.shared.gate.drawer.statement.median.required.seconds = mediane Äußerungslänge { $observed } s, erforderlich: { $minimum } s

journal.window.shared.gate.drawer.statement.median.seconds = mediane Äußerungslänge { $observed } s

journal.window.shared.gate.drawer.statement.median.unavailable = mediane Äußerungslänge k. A.

journal.window.shared.gate.drawer.statement.median.unavailable.required.seconds = mediane Äußerungslänge k. A., erforderlich: { $minimum } s

journal.window.shared.gate.drawer.statements.observed.and.required.count = { $quantity ->
        [one] { $observed } längere Äußerung bisher, erforderlich: { $minimum_quantity ->
        [one] { $minimum }
       *[other] { $minimum }
    }
       *[other] { $observed } längere Äußerungen bisher, erforderlich: { $minimum_quantity ->
        [one] { $minimum }
       *[other] { $minimum }
    }
    }

journal.window.shared.gate.drawer.statements.observed.count = { $quantity ->
        [one] { $observed } längere Äußerung bisher
       *[other] { $observed } längere Äußerungen bisher
    }

journal.window.shared.gate.drawer.threshold = erforderlich: { $threshold }

journal.window.shared.gate.drawer.window.explanation.pick.longer.statements.when.you.teach = wähle längere Äußerungen, wenn du dem Journal deine Stimme beibringst.

journal.window.shared.gate.drawer.window.explanation.pick.statements.where.only.you.are = wähle Äußerungen, in denen nur du sprichst.

journal.window.shared.gate.drawer.window.explanation.teach.a.few.more.of.your = bring noch ein paar deiner längeren Äußerungen bei.

journal.window.shared.gate.drawer.window.explanation.voice.pattern.is.still.too.spread = Stimm-Muster streut noch zu stark

journal.window.shared.gate.drawer.window.explanation.you.ve.taught.enough.to.save = du hast genug beigebracht, um deine Stimme zu speichern.

journal.window.shared.import.item.dated.label = { $label } · { $date }

journal.window.shared.entity.type.person = Person

journal.window.shared.entity.type.company = Firma

journal.window.shared.entity.type.project = Projekt

journal.window.shared.entity.type.tool = Werkzeug

journal.window.shared.entity.type.place = Ort

journal.window.shared.entity.type.other = Sonstiges

journal.window.shared.import.item.kind.conversation = Gespräch

journal.window.shared.import.item.kind.document = Dokument

journal.window.shared.import.item.kind.message = Nachricht

journal.window.shared.import.item.kind.messages = Nachrichten

journal.window.shared.import.item.kind.note = Notiz

journal.window.shared.import.item.kind.photo = Foto

journal.window.shared.import.item.kind.screenshot = Bildschirmfoto

journal.window.shared.import.item.kind.social = soziale Medien

journal.window.shared.import.item.kind.transcript = Transkript

journal.window.shared.import.item.label = { $kind } · { $source }

journal.window.shared.import.item.source.chatgpt = ChatGPT

journal.window.shared.import.item.source.claude = Claude

journal.window.shared.import.item.source.email = E-Mail

journal.window.shared.import.item.source.evernote = Evernote

journal.window.shared.import.item.source.facebook = Facebook

journal.window.shared.import.item.source.gemini = Gemini

journal.window.shared.import.item.source.imported = importiert

journal.window.shared.import.item.source.linkedin = LinkedIn

journal.window.shared.import.item.source.mem = Mem

journal.window.shared.import.item.source.obsidian = Obsidian

journal.window.shared.import.item.source.pdf = PDF

journal.window.shared.import.item.text.unavailable = kein Text verfügbar

journal.window.shared.mount.workspace.button.label.try.again = erneut versuchen

journal.window.shared.mount.workspace.section.heading.couldn.t.load.this.section = dieser Abschnitt konnte nicht geladen werden

journal.window.shared.move.opening.view = die Ansicht { $view } wird geöffnet…

journal.window.shared.move.opening.place = wird geöffnet: { $place }…

journal.window.shared.move.failed.view = die Ansicht { $view } konnte nicht geöffnet werden

journal.window.shared.move.failed.place = öffnen fehlgeschlagen: { $place }

journal.window.shared.move.reload.question = dein Journal wurde aktualisiert, deshalb wird die Seite beim Öffnen neu geladen. alles hier, was nicht gespeichert ist, geht verloren. trotzdem öffnen?

journal.window.shared.move.reload.action = öffnen

journal.window.shared.change.not.saved = das hat nicht geklappt. mach es noch einmal, sobald dein Journal verbunden ist.


journal.window.shared.question.visible.text.cancel = abbrechen

journal.window.shared.question.visible.text.name = Name

journal.window.shared.report.error.journal.version = Journal{ $slot1 }{ $version }

journal.window.shared.report.error.status.text.your.versions = deine Versionen

journal.window.shared.report.error.window.explanation.nothing.leaves.this.journal.until.you = nichts verlässt dieses Journal, bis du das Formular auf der Support-Website sendest.

journal.window.shared.shell.boot.accessible.name.about = über

journal.window.shared.shell.boot.accessible.name.connecting = wird verbunden

journal.window.shared.shell.boot.button.label.try.again = erneut versuchen

journal.window.shared.shell.boot.section.heading.couldn.t.load.this.section = dieser Abschnitt konnte nicht geladen werden

journal.window.shared.shell.boot.tooltip.connecting = wird verbunden

journal.window.shared.shell.boot.visible.text.more = mehr

journal.window.shared.shell.boot.visible.text.reload.to.try.again = neu laden, um es erneut zu versuchen.

journal.window.shared.shell.boot.window.explanation.no.system.messages.this.session = keine Systemnachrichten in dieser Sitzung.

journal.window.shared.shell.boot.window.explanation.sending.reports.is.off = das Senden von Meldungen ist aus.

journal.window.shared.status.pane.accessible.label.browser.notifications.enabled = Browser-Benachrichtigungen aktiviert

journal.window.shared.status.pane.accessible.label.enable.browser.notifications = Browser-Benachrichtigungen aktivieren

journal.window.shared.status.pane.accessible.label.notifications.blocked.update.in.browser.settings = Benachrichtigungen blockiert. ändere das in den Browsereinstellungen

journal.window.shared.status.pane.age.elapsed.day = { $quantity ->
        [one] vor { $count } Tag
       *[other] vor { $count } Tagen
    }

journal.window.shared.status.pane.age.elapsed.hour = { $quantity ->
        [one] vor { $count } Stunde
       *[other] vor { $count } Stunden
    }

journal.window.shared.status.pane.age.elapsed.minute = { $quantity ->
        [one] vor { $count } Minute
       *[other] vor { $count } Minuten
    }

journal.window.shared.status.pane.age.elapsed.month = { $quantity ->
        [one] vor { $count } Monat
       *[other] vor { $count } Monaten
    }

journal.window.shared.status.pane.age.elapsed.second = { $quantity ->
        [one] vor { $count } Sekunde
       *[other] vor { $count } Sekunden
    }

journal.window.shared.status.pane.age.elapsed.week = { $quantity ->
        [one] vor { $count } Woche
       *[other] vor { $count } Wochen
    }

journal.window.shared.status.pane.automatic.decline = nein, danke

journal.window.shared.status.pane.automatic.enable = einschalten

journal.window.shared.status.pane.automatic.held = Aktualisierungen werden zurückgehalten

journal.window.shared.status.pane.automatic.installs = wird automatisch installiert

journal.window.shared.status.pane.automatic.paused = automatische Aktualisierungen wurden nach zwei fehlgeschlagenen Versuchen gestoppt.

journal.window.shared.status.pane.automatic.retry = erneut versuchen

journal.window.shared.status.pane.automatic.updates = wird automatisch aktualisiert

journal.window.shared.status.pane.capture.device.attention = Handlungsbedarf bei { $device }

journal.window.shared.status.pane.capture.last.reached.day = seit { $since_day } ist nichts, was dieses Gerät hinzufügt, in deinem Journal angekommen.

journal.window.shared.status.pane.capture.more.need.attention = { $quantity ->
        [one] und bei { $count } weiterem Gerät besteht Handlungsbedarf
       *[other] und bei { $count } weiteren Geräten besteht Handlungsbedarf
    }

journal.window.shared.status.pane.capture.rejected.upload.count = { $quantity ->
        [one] 1 Upload abgewiesen.
       *[other] { $count } Uploads abgewiesen.
    }

journal.window.shared.status.pane.connected.elapsed.day = { $quantity ->
        [one] verbunden seit { $count } Tag
       *[other] verbunden seit { $count } Tagen
    }

journal.window.shared.status.pane.connected.elapsed.hour = { $quantity ->
        [one] seit { $count } Stunde verbunden
       *[other] seit { $count } Stunden verbunden
    }

journal.window.shared.status.pane.connected.elapsed.minute = { $quantity ->
        [one] seit { $count } Minute verbunden
       *[other] seit { $count } Minuten verbunden
    }

journal.window.shared.status.pane.connected.elapsed.month = { $quantity ->
        [one] seit { $count } Monat verbunden
       *[other] seit { $count } Monaten verbunden
    }

journal.window.shared.status.pane.connected.elapsed.second = { $quantity ->
        [one] seit { $count } Sekunde verbunden
       *[other] seit { $count } Sekunden verbunden
    }

journal.window.shared.status.pane.connected.elapsed.week = { $quantity ->
        [one] seit { $count } Woche verbunden
       *[other] seit { $count } Wochen verbunden
    }

journal.window.shared.status.pane.connection.just.now = gerade eben verbunden

journal.window.shared.status.pane.rejected.elapsed.day = { $quantity ->
        [one] zuletzt vor { $count } Tag abgelehnt
       *[other] zuletzt vor { $count } Tagen abgelehnt
    }

journal.window.shared.status.pane.rejected.elapsed.hour = { $quantity ->
        [one] zuletzt vor { $count } Stunde abgelehnt
       *[other] zuletzt vor { $count } Stunden abgelehnt
    }

journal.window.shared.status.pane.rejected.elapsed.minute = { $quantity ->
        [one] zuletzt vor { $count } Minute abgelehnt
       *[other] zuletzt vor { $count } Minuten abgelehnt
    }

journal.window.shared.status.pane.rejected.elapsed.month = { $quantity ->
        [one] zuletzt vor { $count } Monat abgelehnt
       *[other] zuletzt vor { $count } Monaten abgelehnt
    }

journal.window.shared.status.pane.rejected.elapsed.second = { $quantity ->
        [one] zuletzt vor { $count } Sekunde abgelehnt
       *[other] zuletzt vor { $count } Sekunden abgelehnt
    }

journal.window.shared.status.pane.rejected.elapsed.week = { $quantity ->
        [one] zuletzt vor { $count } Woche abgelehnt
       *[other] zuletzt vor { $count } Wochen abgelehnt
    }

journal.window.shared.status.pane.security.device.update.version = der solstone-App auf { $device_name } fehlt eine Sicherheitskorrektur (aktualisiere auf { $fixed_version }).

journal.window.shared.status.pane.security.journal.update.version = deinem Journal fehlt eine Sicherheitskorrektur (aktualisiere auf { $fixed_version }).

journal.window.shared.status.pane.security.restart = dein Journal neu starten

journal.window.shared.status.pane.security.unnamed.device.update.version = der solstone-App auf einem deiner Geräte fehlt eine Sicherheitskorrektur (aktualisiere auf { $fixed_version }).

journal.window.shared.status.pane.status.text.a.device.isn.t.reaching.your = ein Gerät kann sich nicht mit deinem Journal verbinden.

journal.window.shared.status.pane.status.text.a.device.needs.attention = ein Gerät braucht Aufmerksamkeit

journal.window.shared.status.pane.status.text.update.or.restart.it.on.that = aktualisiere oder starte die App dort neu. ein gültiger Upload entfernt den Hinweis.

journal.window.shared.status.pane.tooltip.browser.notifications.enabled = Browser-Benachrichtigungen aktiviert

journal.window.shared.status.pane.tooltip.enable.browser.notifications = Browser-Benachrichtigungen aktivieren

journal.window.shared.status.pane.tooltip.notifications.blocked.update.in.browser.settings = Benachrichtigungen blockiert. ändere das in den Browsereinstellungen

journal.window.shared.status.pane.update.just.now = gerade eben aktualisiert

journal.window.shared.status.pane.updated.elapsed.day = { $quantity ->
        [one] vor { $count } Tag aktualisiert
       *[other] vor { $count } Tagen aktualisiert
    }

journal.window.shared.status.pane.updated.elapsed.hour = { $quantity ->
        [one] vor { $count } Stunde aktualisiert
       *[other] vor { $count } Stunden aktualisiert
    }

journal.window.shared.status.pane.updated.elapsed.minute = { $quantity ->
        [one] vor { $count } Minute aktualisiert
       *[other] vor { $count } Minuten aktualisiert
    }

journal.window.shared.status.pane.updated.elapsed.month = { $quantity ->
        [one] vor { $count } Monat aktualisiert
       *[other] vor { $count } Monaten aktualisiert
    }

journal.window.shared.status.pane.updated.elapsed.second = { $quantity ->
        [one] vor { $count } Sekunde aktualisiert
       *[other] vor { $count } Sekunden aktualisiert
    }

journal.window.shared.status.pane.updated.elapsed.week = { $quantity ->
        [one] vor { $count } Woche aktualisiert
       *[other] vor { $count } Wochen aktualisiert
    }

journal.window.shared.status.pane.version.current.up.to.date = v{ $current_version } · auf dem neuesten Stand

journal.window.shared.status.pane.version.package.repository.link = aus einem Paket installiert. um Aktualisierungen über das Aktualisierungsprogramm deines Systems zu bekommen, füge das solstone-Repository hinzu: { $repository_link }

journal.window.shared.status.pane.version.unknown.up.to.date = Version unbekannt · auf dem neuesten Stand

journal.window.shared.status.pane.version.update.available = v{ $current_version } · { $notice_start }Aktualisierung verfügbar (v{ $available_version }){ $notice_end }

journal.window.shared.status.pane.version.update.installed = v{ $current_version } · v{ $installed_version } ist installiert und wird beim nächsten Start deines Journals verwendet

journal.window.shared.status.pane.visible.text.a.security.update.is.installed.restart = eine Sicherheitsaktualisierung ist installiert. starte dein Journal neu, um sie abzuschließen.

journal.window.shared.status.pane.visible.text.couldn.t.check.for.security.updates = es konnte nicht nach Sicherheitsaktualisierungen gesucht werden.

journal.window.shared.status.pane.visible.text.device.status.is.unavailable.right.now = Gerätestatus ist gerade nicht verfügbar.

journal.window.shared.status.pane.visible.text.devices.are.adding.to.your.journal = deine Geräte fügen deinem Journal Inhalte hinzu

journal.window.shared.status.pane.visible.text.hide.details = Details ausblenden

journal.window.shared.status.pane.visible.text.just.now = gerade eben

journal.window.shared.status.pane.visible.text.no.devices.are.running.the.solstone = noch läuft die solstone-App auf keinem Gerät. richte eins ein, um dein Journal zu starten.

journal.window.shared.status.pane.visible.text.no.messages.yet = noch keine Nachrichten

journal.window.shared.status.pane.visible.text.no.notifications.held.back = keine Benachrichtigungen zurückgehalten

journal.window.shared.status.pane.visible.text.no.notifications.yet = noch keine Benachrichtigungen

journal.window.shared.status.pane.visible.text.nothing.held.back.nothing.new = nichts zurückgehalten, nichts Neues

journal.window.shared.status.pane.visible.text.show.details = Details anzeigen

journal.window.shared.status.pane.visible.text.solstone.app.install.linux.packages = solstone.app/install#linux-packages

journal.window.shared.status.pane.visible.text.under.a.minute = unter einer Minute

journal.window.shared.status.pane.visible.text.unknown = unbekannt

journal.window.shared.status.pane.visible.text.view.device.health = Gerätezustand ansehen →

journal.window.shared.status.pane.visible.text.view.device.status = Gerätestatus anzeigen →

journal.window.shared.status.pane.window.explanation.a.device.hasn.t.added.to = ein Gerät hat deinem Journal in letzter Zeit nichts hinzugefügt.

journal.window.shared.status.pane.window.explanation.a.device.needs.attention = ein Gerät braucht Aufmerksamkeit

journal.window.shared.status.pane.window.explanation.installed.from.a.package.updates.come = aus einem Paket installiert. Aktualisierungen kommen durchs Aktualisierungsprogramm deines Systems.

journal.window.shared.status.pane.window.explanation.installs.on.a.connection.that.isn = wird über eine nicht getaktete Verbindung installiert

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.and = einmal am Tag suchen dein Journal und die solstone-App nach einer neuen Version und installieren sie im Hintergrund. dein Journal startet nie von selbst neu.

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.checks = einmal am Tag sucht dein Journal nach einer neuen Version und installiert sie im Hintergrund. es startet nie von selbst neu.

journal.window.shared.status.pane.window.explanation.update.your.journal.automatically = dein Journal automatisch aktualisieren?

journal.window.shared.status.pane.window.explanation.what.it.adds.isn.t.reaching = was es hinzufügt, erreicht dein Journal nicht.

journal.window.shared.websocket.label.a.device.hasn.t.added.recently = ein Gerät hat in letzter Zeit nichts hinzugefügt

journal.window.shared.websocket.label.a.device.needs.attention = ein Gerät braucht Aufmerksamkeit

journal.window.shared.websocket.label.attention = Achtung

journal.window.shared.websocket.label.can.t.confirm = lässt sich nicht bestätigen

journal.window.shared.websocket.label.connecting = wird verbunden

journal.window.shared.websocket.label.disconnected = getrennt

journal.window.shared.websocket.label.going.in = Daten gehen ein

journal.window.shared.websocket.label.no.devices.connected = keine Geräte verbunden

journal.window.shared.websocket.label.reconnect.now = Jetzt neu verbinden

journal.window.shared.websocket.label.show.details = Details anzeigen

journal.window.shared.websocket.message.last.reconnect.attempt.failed = letzter Neuverbindungsversuch ist fehlgeschlagen.

journal.window.shared.websocket.message.live.updates.connected = Verbindung für Live-Aktualisierungen hergestellt

journal.window.shared.websocket.message.reconnecting.some.features.may.be.delayed = wird neu verbunden. manche Funktionen können sich verzögern

journal.window.shared.websocket.modal.action.try.now = jetzt versuchen

journal.window.shared.websocket.modal.action.trying = wird versucht…

journal.window.shared.websocket.modal.helper.long = es wird weiter versucht. prüfe, ob dein Journal läuft und dein Netzwerk verfügbar ist.

journal.window.shared.websocket.modal.offline.helper = es wird automatisch erneut versucht, sobald du wieder online bist.

journal.window.shared.websocket.modal.offline.status = dieses Gerät ist offline

journal.window.shared.websocket.modal.sr.lost = Verbindung unterbrochen. Verbindung zu deinem Journal wird wiederhergestellt.

journal.window.shared.websocket.modal.sr.offline = dieses Gerät ist offline. es wird erneut versucht, sobald du wieder online bist.

journal.window.shared.websocket.modal.sr.reconnected = wieder mit deinem Journal verbunden.

journal.window.shared.websocket.modal.sr.still.trying = es wird weiter versucht, die Verbindung zu deinem Journal wiederherzustellen.

journal.window.shared.websocket.modal.status.trying = wird jetzt versucht · Versuch { $attempt }

journal.window.shared.websocket.modal.status.waiting = { $quantity ->
        [one] erneuter Versuch in { $seconds } s · bisher 1 Versuch
       *[other] erneuter Versuch in { $seconds } s · bisher { $attempts } Versuche
    }

journal.window.shared.websocket.modal.title = Verbindung zu deinem Journal wird wiederhergestellt

journal.window.shared.websocket.reconnect.failed.history = letzter Verbindungsversuch ist fehlgeschlagen. letzte Versuche: { $attempt_times }

journal.window.shared.websocket.reconnect.failed.no.history = der letzte Verbindungsversuch ist fehlgeschlagen. noch keine Verbindungsversuche aufgezeichnet.

journal.window.shared.websocket.title.connection.lost = Verbindung verloren

journal.window.shared.websocket.title.reconnected = wieder verbunden

journal.window.shell.badge.attention = ({ $count } brauchen Aufmerksamkeit)

journal.window.shell.badge.review = ({ $count } zu prüfen)

journal.window.shell.badge.uncertain = (Status unbestätigt)

journal.window.shell.connecting = wird verbunden…

journal.window.shell.error.pinned.must.be.a.boolean = pinned muss ein boolescher Wert sein

journal.window.shell.error.pins.request.must.be.an.object = pins-Anfrage muss ein Objekt sein

journal.window.shell.error.that.view.can.t.be.pinned = diese Ansicht lässt sich nicht anheften

journal.window.shell.error.the.pins.request.could.not.be.read = die pins-Anfrage konnte nicht gelesen werden

journal.window.shell.error.unknown.view = unbekannte Ansicht

journal.window.shell.error.view.must.be.a.string = view muss eine Zeichenkette sein

journal.window.shell.error.your.settings.couldn.t.be.read = deine Einstellungen konnten nicht gelesen werden.

journal.window.shell.guard.authorization.revoked = dieses gekoppelte Gerät ließ sich nicht verwenden, weil sein Zugriff widerrufen wurde.

journal.window.shell.guard.authorization.revoked.detail = Zugriff des gekoppelten Geräts widerrufen

journal.window.shell.guard.authorization.unavailable.detail = Autorisierung des gekoppelten Geräts nicht verfügbar

journal.window.shell.guard.authorization.unavailable.mac = dein Journal konnte nicht prüfen, welche Geräte mit ihm gekoppelt sind. wenn das weiter geschieht, öffne das Admin-Terminal aus dem journal-Menü der Journal-App auf dem Mac, auf dem dein Journal läuft, und führe `{ $slot1 }` aus.

journal.window.shell.guard.authorization.unavailable.other = dein Journal konnte nicht prüfen, welche Geräte mit ihm gekoppelt sind. wenn das weiter passiert, führe `{ $slot1 }` auf dem Computer, auf dem dein Journal läuft, aus.

journal.window.shell.guard.form.denied = dein Journal hat diese Anfrage abgewiesen, weil sie nicht von den eigenen Seiten deines Journals gesendet wurde.

journal.window.shell.guard.form.detail = zustandsändernde Anfragen brauchen { $slot1 }

journal.window.shell.guard.host.denied = die Web-App deines Journals lässt sich nur auf dessen Computer unter { $slot1 }, { $slot2 } oder { $slot3 } öffnen.

journal.window.shell.guard.host.detail = Host nicht erlaubt

journal.window.shell.guard.origin.detail = ursprungsübergreifende Anfrage

journal.window.shell.guard.read.only = dieses Journal ist schreibgeschützt.

journal.window.shell.guard.site.denied = die Web-App deines Journals hat diese Anfrage abgewiesen, weil sie von einer anderen Website kam.

journal.window.shell.guard.site.detail = seitenübergreifende Anfrage

journal.window.shell.last.message = letzte Nachricht:

journal.window.shell.loading = wird geladen…

journal.window.shell.notifications.empty = noch keine Benachrichtigungen

journal.window.shell.notifications.enable = Browser-Benachrichtigungen aktivieren

journal.window.shell.notifications.label = Benachrichtigungen

journal.window.shell.notifications.quiet = leise Benachrichtigungen

journal.window.shell.notifications.quiet.explanation = Fehler von Hintergrunddiensten, die nicht als Benachrichtigungen angezeigt wurden.

journal.window.shell.notifications.recent = neueste Benachrichtigungen

journal.window.shell.pin.error.invalid = diese Einstellung konnte nicht gespeichert werden, weil ein Wert ungültig war.

journal.window.shell.pin.error.save = deine Einstellungen konnten nicht gespeichert werden.

journal.window.shell.presentation.banner = Präsentation · Umschalt+P zum Beenden

journal.window.shell.rail.group.keeps = dein Journal

journal.window.shell.rail.group.runs = betreiben

journal.window.shell.rail.group.shape = gestalten

journal.window.shell.redirect.instruction = Du solltest automatisch zur Ziel-URL weitergeleitet werden: { $destination_link }. Falls nicht, klick den Link.

journal.window.shell.redirect.title = Wird weitergeleitet...

journal.window.shell.settings.read.failed = deine Einstellungen konnten nicht gelesen werden.

journal.window.shell.skip.to.workspace = zum Arbeitsbereich springen

journal.window.shell.state = Zustand:

journal.window.shell.status = Status

journal.window.shell.status.details = Details zum Status des Journals

journal.window.shell.status.silent.devices = { $count }{ $slot1 }Geräte haben in letzter Zeit nichts hinzugefügt

journal.window.shell.technical.details = technische Details

journal.window.shell.title = journal

journal.window.shell.update.link = so aktualisierst du dein Journal

journal.window.shell.uptime = Betriebszeit:

journal.window.shell.version = Version

journal.window.shell.version.unknown = Version unbekannt

journal.window.shell.views = Ansichten

journal.window.status.report.failed = Statusbericht fehlgeschlagen

journal.window.status.report.unavailable = Statusbericht nicht verfügbar

journal.window.tiles.err.assetcorrupt = eine gespeicherte Datei dieser Kachel stimmte nicht mit ihrer Prüfsumme überein.

journal.window.tiles.err.assettoolarge = eine Datei in dieser Kachel ist zum Hinzufügen zu groß.

journal.window.tiles.err.blobsizemismatch = eine Datei in dieser Kachel hatte eine andere Größe als angegeben, daher wurde sie nicht hinzugefügt.

journal.window.tiles.err.cidmismatch = diese Kachel stimmte nicht mit ihrer Prüfsumme überein, daher wurde sie nicht hinzugefügt.

journal.window.tiles.err.didresolutionfailed = dein Journal konnte den Herausgeber für diese Kachel-Adresse nicht ermitteln.

journal.window.tiles.err.duplicatetile = diese Kachel ist bereits in deinem Journal.

journal.window.tiles.err.invalidaturi = das ist keine gültige öffentliche Kachel-Adresse.

journal.window.tiles.err.invalidcar = dies ist keine gültige .tile-Datei.

journal.window.tiles.err.invaliddrisl = die Metadaten dieser Kachel konnten nicht gelesen werden.

journal.window.tiles.err.invalidpath = diese Kachel führt einen ungültigen Dateipfad auf, daher wurde sie nicht hinzugefügt.

journal.window.tiles.err.invalidrootmime = die Startseite dieser Kachel ist kein HTML, daher wurde sie nicht hinzugefügt.

journal.window.tiles.err.invalidstate = diese Aktion ist für diese Kachel gerade nicht verfügbar.

journal.window.tiles.err.libraryquotaexceeded = du hast das Limit für Kacheln in deinem Journal erreicht. entferne eine Kachel, bevor du eine weitere hinzufügst.

journal.window.tiles.err.makermismatch = ein Agent kann Aktualisierungen nur für eine Kachel vorschlagen, die er selbst vorgeschlagen hat.

journal.window.tiles.err.manifestcidmismatch = der Header dieser Kachel stimmte nicht mit der Prüfsumme überein, daher wurde sie nicht hinzugefügt.

journal.window.tiles.err.missingresource = dieser Kachel fehlt eine aufgeführte Datei, daher wurde sie nicht hinzugefügt.

journal.window.tiles.err.missingroot = dieser Kachel fehlt die Startseite, daher wurde sie nicht hinzugefügt.

journal.window.tiles.err.packagetoolarge = diese Kachel ist zum Hinzufügen zu groß.

journal.window.tiles.err.payloadtoolarge = diese Nachricht ist zu groß für eine Kachelansicht.

journal.window.tiles.err.pdsfetchfailed = dein Journal konnte diese Kachel gerade nicht herunterladen. versuch es später noch einmal.

journal.window.tiles.err.registrycorrupt = dein Journal konnte seine Kachelliste nicht lesen. die Datei blieb unverändert.

journal.window.tiles.err.reservedpath = diese Kachel verwendet einen reservierten Dateipfad, daher wurde sie nicht hinzugefügt.

journal.window.tiles.err.sessionlimit = in deinem Journal sind zu viele Kacheln geöffnet. schließe eine ungenutzte oder versuch es später erneut.

journal.window.tiles.err.sessionnotfound = diese Kachelansicht wurde beendet. öffne die Kachel erneut, um fortzufahren.

journal.window.tiles.err.ssrfblocked = dein Journal hat diese Adresse abgelehnt, weil sie nicht auf eine übliche öffentliche HTTPS-Adresse verweist.

journal.window.tiles.err.storeunavailable = dein Journal konnte Daten dieser Kachel nicht lesen oder speichern.

journal.window.tiles.err.tilenotfound = diese Kachel wurde in deinem Journal nicht gefunden.

journal.window.tiles.err.toomanyresources = diese Kachel hat zu viele Dateien zum Hinzufügen.

journal.window.tiles.err.unreferencedblock = diese Kachel enthält zusätzliche nicht aufgeführte Daten, daher wurde sie nicht hinzugefügt.

journal.window.tiles.err.unsupportedheader = diese Kachel enthält einen nicht unterstützten Datei-Header, daher wurde sie nicht hinzugefügt.

journal.window.tiles.err.wasmhint = diese Kachel scheint WebAssembly zu verwenden, was in der Kachelansicht nicht unterstützt wird.

journal.window.view.activities.date.count = { $quantity ->
        [one] 1 Aktivität
       *[other] { $count } Aktivitäten
    }

journal.window.view.activities.date.none = keine Aktivitäten

journal.window.view.activities.date.one = Aktivität

journal.window.view.activities.date.other = Aktivitäten

journal.window.view.activities.description = was du an jedem Tag getan hast, nach Facette sortiert

journal.window.view.activities.label = Aktivitäten

journal.window.view.activities.source = dein Journal schreibt sie aus dem auf, was du geteilt hast

journal.window.view.agents.description = verbinde einen Agenten, der dein Journal nach deinen Vorgaben liest und durchsucht

journal.window.view.agents.label = Agenten

journal.window.view.agents.source = Agenten, die du verbindest

journal.window.view.backup.description = eine verschlüsselte Kopie deines Journals, die nur du lesen kannst

journal.window.view.backup.label = Sicherung

journal.window.view.backup.source = dein eigener Speicher oder Speicher, den { $slot1 } betreibt

journal.window.view.body.date.count = { $quantity ->
        [one] 1 Messwert
       *[other] { $count } Messwerte
    }

journal.window.view.body.date.none = keine Messwerte

journal.window.view.body.date.one = Messwert

journal.window.view.body.date.other = Messwerte

journal.window.view.body.description = Schlaf, Trainings und Herzmesswerte

journal.window.view.body.label = Körper

journal.window.view.body.source = aus deinen verbundenen Quellen und Importen

journal.window.view.curation.description = Änderungen, die dein Journal vorschlägt, zum Annehmen oder Überspringen

journal.window.view.curation.label = Vorschläge

journal.window.view.curation.source = dein Journal schlägt sie bei der Verarbeitung vor

journal.window.view.entities.description = Personen, Firmen, Projekte, Werkzeuge und Orte im Journal, zum Bearbeiten, Zusammenführen oder Ausblenden

journal.window.view.entities.label = Entitäten

journal.window.view.entities.source = Namen, die dein Journal in seinen Inhalten gefunden hat

journal.window.view.experiences.date.count =
    { $quantity ->
       [one] 1 Erlebnis
       *[other] { $count } Erlebnisse
    }

journal.window.view.experiences.description = bemerkenswerte Episoden und Momente, gruppiert aus deinen Aktivitäten

journal.window.view.experiences.label = Erlebnisse

journal.window.view.experiences.source = aus deinen Aktivitäten vom Journal gruppiert oder von dir begonnen

journal.window.view.export.description = ein übertragbares ZIP deines Journals zum Behalten oder für den Umzug auf einen anderen Computer vorbereiten

journal.window.view.export.label = Export

journal.window.view.export.source = alles, was derzeit in diesem Journal ist

journal.window.view.health.description = ob dein Journal mithält: Verarbeitung, Geräte, Fehler

journal.window.view.health.label = Zustand

journal.window.view.health.source = die eigenen Prüfungen deines Journals

journal.window.view.home.description = was heute und gestern passiert ist und was dein Journal von dir braucht

journal.window.view.home.label = Heute

journal.window.view.home.source = dein Journal schreibt es aus allem, was es enthält

journal.window.view.import.description = Chats, Kalender, Notizen, Audio und Trainings importieren

journal.window.view.import.label = Import

journal.window.view.import.source = Dateien, die du importierst

journal.window.view.items.description = Dokumente, Notizen, Transkripte, Fotos und Bildschirmfotos in deinem Journal

journal.window.view.items.label = Elemente

journal.window.view.items.source = aus deinen Ordnern, Importen und von deinen Geräten

journal.window.view.map.date.count = { $quantity ->
        [one] 1 Datensatz
       *[other] { $count } Datensätze
    }

journal.window.view.map.date.none = kein Ort

journal.window.view.map.date.one = Datensatz

journal.window.view.map.date.other = Datensätze

journal.window.view.map.description = wo du warst, Tag für Tag, und die Orte, die du benennst

journal.window.view.map.label = Karte

journal.window.view.map.source = von der solstone-App auf deinem Telefon, sobald dort die Ortserfassung aktiv ist

journal.window.view.more.label = mehr

journal.window.view.network.description = koppel ein Telefon oder einen Computer und sieh, wie deine Geräte dein Journal erreichen

journal.window.view.network.label = Netzwerk

journal.window.view.network.source = deine Geräte

journal.window.view.notifications.description = lies Wochenrückblicke, Zugriffshinweise und Warnungen, die in deinem Journal gespeichert sind.

journal.window.view.notifications.label = Benachrichtigungen

journal.window.view.notifications.source = von deinem Journal, auch wenn Mitteilungen aus sind

journal.window.view.search.description = Wörter und Ausdrücke überall in deinem Journal finden

journal.window.view.search.label = Suche

journal.window.view.search.source = alles, was dein Journal behält

journal.window.view.settings.description = dein Profil, Schlüssel, Transkription, Speicher und Facetten

journal.window.view.settings.label = Einstellungen

journal.window.view.sources.description = wann deine Geräte zuletzt etwas zu deinem Journal hinzugefügt haben.

journal.window.view.sources.label = Quellen

journal.window.view.sources.source = deine gekoppelten Geräte

journal.window.view.speakers.date.count = { $quantity ->
        [one] 1 Segment
       *[other] { $count } Segmente
    }

journal.window.view.speakers.date.none = keine Segmente

journal.window.view.speakers.date.one = Segment

journal.window.view.speakers.date.other = Segmente

journal.window.view.speakers.description = Stimmen im Audio: deine beibringen, andere benennen und korrigieren, wer was gesagt hat

journal.window.view.speakers.label = Sprecher

journal.window.view.speakers.source = Stimmen im Audio, das du geteilt hast

journal.window.view.stats.description = wie viel dein Journal speichert und wie viel es verarbeitet hat

journal.window.view.stats.label = Statistiken

journal.window.view.stats.source = die Zählungen deines Journals

journal.window.view.status.label = Status

journal.window.view.support.description = eine Meldung erstellen oder ihren Status verfolgen

journal.window.view.support.label = Support

journal.window.view.thinking.description = wo das Denken stattfindet und welche Läufe es gab

journal.window.view.thinking.label = Denken

journal.window.view.thinking.source = auf dem Computer deines Journals, per vertraulicher Verarbeitung von { $slot1 } oder mit deinem eigenen Modell

journal.window.view.transcripts.date.count = { $quantity ->
        [one] 1 Segment
       *[other] { $count } Segmente
    }

journal.window.view.transcripts.date.none = keine Segmente

journal.window.view.transcripts.date.one = Segment

journal.window.view.transcripts.date.other = Segmente

journal.window.view.transcripts.description = was gesagt und auf dem Bildschirm gezeigt wurde, Moment für Moment, mit Ton

journal.window.view.transcripts.label = Transkripte

journal.window.view.transcripts.source = von deinem Mikrofon und Bildschirm über die solstone-App und aus Importen

journal.window.view.year.description = ein ganzes Jahr im Überblick: alle Tage sowie Orte und Namen nach Wochen

journal.window.view.year.label = Jahr

journal.window.view.year.source = aus den Inhalten deines Journals gezählt

journal.window.year.copy.days.days = Tage

journal.window.year.copy.days.lede.location = jedes Quadrat ist ein Tag, gefärbt nach der Anzahl der Standortdatensätze.

journal.window.year.copy.days.lede.activities = jedes Quadrat ist ein Tag, gefärbt nach der Anzahl der Aktivitäten.

journal.window.year.copy.days.lede.experiences = jedes Quadrat ist ein Tag, gefärbt nach der Anzahl der Erlebnisse.

journal.window.year.copy.empty.action.see.your.sources = deine Quellen ansehen

journal.window.year.copy.empty.detail.once.your.journal.has.activities.places = ein Jahr erscheint hier, sobald dein Journal für einen Tag Aktivitäten, Orte oder Namen enthält.

journal.window.year.copy.empty.nothing.here.yet = hier ist noch nichts.

journal.window.year.copy.error.this.didn.t.load = das wurde nicht geladen.

journal.window.year.copy.find.find.a.place.or.a.name = finde einen Ort oder einen Namen

journal.window.year.copy.layer.label.what.to.count = was gezählt wird

journal.window.year.copy.names.unavailable.names.aren.t.listed.your.journal = Namen sind nicht aufgeführt: dein Journal konnte nicht prüfen, welche auszulassen sind.

journal.window.year.copy.other.names.other.names = andere Namen

journal.window.year.copy.peek.hint.choose.a.row.or.a.week = wähle eine Zeile oder eine Woche in der Zeile, um die Tage zu sehen.

journal.window.year.copy.places.places = Orte auf deiner Karte

journal.window.year.copy.places.unavailable.places.aren.t.listed.the.place = keine Orte aufgeführt: die mit deinem Journal gelieferten Ortsnamen waren nicht lesbar.

journal.window.year.copy.retry.try.again = erneut versuchen

journal.window.year.copy.step.label.other.years = andere Jahre

journal.window.year.copy.switch.label.how.to.see.this.year = Ansicht für dieses Jahr

journal.window.year.copy.threads.lede.each.row.is.a.place.or = jede Zeile ist ein Ort oder Name, den dein Journal gefunden hat, die meisten Tage zuerst. jeder Balken ist eine Woche, eingefärbt danach, an wie vielen Tagen davon dieser Ort oder Name vorkam.

journal.window.year.copy.threads.threads = Verläufe

journal.window.year.copy.title.year = Jahr

journal.window.year.copy.week.after.the.later.week.with.days.on = die spätere Woche mit Tagen in dieser Zeile

journal.window.year.copy.week.before.the.earlier.week.with.days.on = die frühere Woche mit Tagen in dieser Zeile

journal.window.year.days.empty = nichts dieser Art in { $year }.

journal.window.year.months.label.apr = Apr

journal.window.year.months.label.aug = Aug

journal.window.year.months.label.dec = Dez

journal.window.year.months.label.feb = Feb

journal.window.year.months.label.jan = Jan

journal.window.year.months.label.jul = Jul

journal.window.year.months.label.jun = Jun

journal.window.year.months.label.mar = Mär

journal.window.year.months.label.may = Mai

journal.window.year.months.label.nov = Nov

journal.window.year.months.label.oct = Okt

journal.window.year.months.label.sep = Sep

journal.window.year.source.or.date.unit.label.activities = Aktivitäten

journal.window.year.source.or.date.unit.label.activity = Aktivität

journal.window.year.source.or.date.unit.label.experience = Erlebnis

journal.window.year.source.or.date.unit.label.experiences = Erlebnisse

journal.window.year.source.or.date.unit.label.location = Ort

journal.window.year.source.or.date.unit.label.no.activities = keine Aktivitäten

journal.window.year.source.or.date.unit.label.no.experiences = keine Erlebnisse

journal.window.year.source.or.date.unit.label.no.location = kein Ort

journal.window.year.source.or.date.unit.label.record = Datensatz

journal.window.year.source.or.date.unit.label.records = Datensätze

journal.window.year.thread.cell.week.days = { $days_quantity ->
        [one] { $thread_name }, Woche ab { $week_start }: { $days_count } Tag
       *[other] { $thread_name }, Woche ab { $week_start }: { $days_count } Tage
    }

journal.window.year.thread.days.in.year = { $days_quantity ->
        [one] 1 Tag in { $year }, { $first_day }.
       *[other] { $days_count } Tage in { $year }, { $first_day } bis { $last_day }, über { $weeks_quantity ->
        [one] { $weeks_count } Woche.
       *[other] { $weeks_count } Wochen.
    }
    }

journal.window.year.thread.empty = keine Orte oder Namen in { $year }.

journal.window.year.thread.find.empty = nichts in { $year } hat diesen Namen.

journal.window.year.thread.group.name.count = { $total_quantity ->
        [one] { $total_count } Name
       *[other] { $total_count } Namen
    }

journal.window.year.thread.group.place.count = { $total_quantity ->
        [one] { $total_count } Ort
       *[other] { $total_count } Orte
    }

journal.window.year.thread.jump.to.first.day = am { $first_day } beginnen

journal.window.year.thread.list.empty = nichts aufgeführt für { $year }.

journal.window.year.thread.week.day.links = { $days_quantity ->
        [one] { $days_count } Tag dieser Woche: { $day_links }
       *[other] { $days_count } Tage dieser Woche: { $day_links }
    }

journal.window.year.thread.week.range = Woche vom { $start_day } bis { $end_day }

journal.window.year.threads.show.more = mehr anzeigen ({ $remaining } übrig)

journal.window.year.type.labels.company.companies = Firmen

journal.window.year.type.labels.organization.organizations = Organisationen

journal.window.year.type.labels.person.people = Personen

journal.window.year.type.labels.place.named.places = Orte, die im Journal vorkommen

journal.window.year.type.labels.project.projects = Projekte

journal.window.year.type.labels.tool.tools = Werkzeuge

journal.window.year.view.empty = hier ist für { $year } nichts zu zeigen.

journal.window.year.year.invalid = dieses Jahr konnte nicht verwendet werden.

journal.window.year.year.invalid.detail = Ungültiges Jahr, YYYY erwartet
journal.window.chrome.portal.english.notice = die Vertragsschritte im Diensteportal sind auf Englisch. wenn du Fragen hast, frag unter support.solstone.app.


journal.window.home.languages.pilot.local.heading = Sprachtranskription für { $language } ist auf dem Computer deines Journals zum Ausprobieren bereit

journal.window.home.languages.pilot.local.body.model.only = du kannst die Sprachtranskription für { $language } jetzt als lokale Pilotversion auf dem Computer deines Journals ausprobieren. wenn sie noch nicht installiert ist und automatische Downloads erlaubt sind, lädt der Computer deines Journals etwa { $model_size } an Spracherkennungsmodelldateien sowie das lokale Sprach-Hilfsprogramm für wartende oder neue Aufnahmen herunter, die auf { $language } eingestellt sind. die vertrauliche Verarbeitung transkribiert { $language } nicht.

journal.window.home.languages.pilot.local.body.total = du kannst die Sprachtranskription für { $language } jetzt als lokale Pilotversion auf dem Computer deines Journals ausprobieren. wenn sie noch nicht installiert ist und automatische Downloads erlaubt sind, lädt der Computer deines Journals etwa { $total_size } an Sprachdateien für wartende oder neue Aufnahmen herunter, die auf { $language } eingestellt sind. die vertrauliche Verarbeitung transkribiert { $language } nicht.
journal.window.home.languages.pilot.local.body.zero.extra = du kannst die Sprachtranskription für { $language } jetzt als lokale Pilotversion auf dem Computer deines Journals ausprobieren. { $language } nutzt Sprachdateien, die dort bereits vorhanden sind, ohne zusätzlichen Download. die vertrauliche Verarbeitung transkribiert { $language } nicht.
journal.window.home.languages.pilot.local.body.no.estimate = du kannst die Sprachtranskription für { $language } jetzt als lokale Pilotversion auf dem Computer deines Journals ausprobieren. schau in den Transkriptionseinstellungen nach, ob der Computer deines Journals Sprachdateien herunterladen muss. die vertrauliche Verarbeitung transkribiert { $language } nicht.

journal.window.home.languages.pilot.local.action = Transkriptionseinstellungen öffnen

journal.window.home.languages.pilot.local.tell = wir möchten wissen, was für dich funktioniert und was nicht. sag es uns jederzeit mit "einen Bericht erstellen" im Support.

journal.window.home.languages.pilot.hosted.unavailable.heading = Sprachtranskription für { $language } läuft nicht über die vertrauliche Verarbeitung

journal.window.home.languages.pilot.hosted.unavailable.body = eine lokale Pilotversion für { $language } ist auf dem Computer deines Journals verfügbar. Audio, das auf { $language } eingestellt ist, wartet in deinem Journal und wird nicht nach außen gesendet. wenn du die lokale Pilotversion ausprobieren willst, stell auf der Seite Denken die Audio-Transkription auf den Computer deines Journals um.

journal.window.home.languages.pilot.hosted.unavailable.action = Denken öffnen

journal.window.home.languages.pilot.hosted.unavailable.tell = wir möchten wissen, was für dich funktioniert und was nicht. sag es uns jederzeit mit "einen Bericht erstellen" im Support.

journal.window.health.speech.packs.row.title = Sprachdateien für { $language }

journal.window.health.speech.packs.state.downloading = Sprachdateien für { $language } werden heruntergeladen

journal.window.health.speech.packs.state.downloading.received.only = Sprachdateien für { $language } werden heruntergeladen ({ $received } heruntergeladen)

journal.window.health.speech.packs.state.verifying = Sprachdateien für { $language } werden geprüft

journal.window.health.speech.packs.state.offline = wartet auf erneuten Downloadversuch für { $language }

journal.window.health.speech.packs.state.metered = Download für { $language } in getaktetem Netzwerk pausiert

journal.window.health.speech.packs.state.manual = Sprachdateien für { $language } nicht installiert

journal.window.health.speech.packs.state.suppressed = Sprachdateien für { $language } für dieses Journal ausgeschaltet

journal.window.health.speech.packs.state.low.disk = nicht genug Speicherplatz für die Sprachdateien von { $language }

journal.window.health.speech.packs.state.failed = Spracheinrichtung für { $language } konnte nicht abgeschlossen werden

journal.window.health.speech.packs.state.update.failed = Sprachdateien für { $language } funktionieren (Aktualisierung konnte nicht abgeschlossen werden)

journal.window.health.speech.packs.state.update.metered = Sprachdateien für { $language } funktionieren (Aktualisierung in getaktetem Netzwerk pausiert)

journal.window.health.speech.packs.state.hosted.unavailable = vertrauliche Verarbeitung transkribiert { $language } nicht

journal.window.health.speech.packs.state.target.unsupported = der Computer deines Journals kann { $language } nicht lokal transkribieren

journal.window.health.speech.packs.state.unsupported.language = Transkription für { $language } ist nicht verfügbar

journal.window.health.speech.packs.state.unknown = Sprachdateien für { $language } konnten nicht geprüft werden

journal.window.health.speech.packs.state.unknown.generic = Sprachdateien konnten nicht geprüft werden

journal.window.health.speech.packs.explanation.offline = der Computer deines Journals konnte updates.solstone.app nicht erreichen. bisher { $saved } gespeichert; er versucht es automatisch erneut.

journal.window.health.speech.packs.explanation.offline.zero.saved = der Computer deines Journals konnte updates.solstone.app nicht erreichen. er versucht es automatisch erneut.

journal.window.health.speech.packs.explanation.metered = automatische Downloads pausieren bei einer getakteten Verbindung. für wartende oder neue Aufnahmen, die auf { $language } eingestellt sind, lädt der Computer deines Journals die Sprachdateien für { $language } über ein nicht getaktetes Netzwerk herunter, oder du startest den Download in den Transkriptionseinstellungen.

journal.window.health.speech.packs.explanation.manual = automatische Sprachpaket-Downloads sind für dieses Journal ausgeschaltet. installiere { $language } in den Transkriptionseinstellungen.

journal.window.health.speech.packs.explanation.suppressed = { $language } wurde für dieses Journal entfernt oder abgebrochen. installiere es in den Transkriptionseinstellungen oder ändere die Sprache wartender Aufnahmen in der Ansicht Erinnerungen.

journal.window.health.speech.packs.explanation.low.disk = braucht etwa { $required } freien Speicherplatz auf dem Computer deines Journals (derzeit { $free } frei). gib dort Speicherplatz frei und versuch es dann in den Transkriptionseinstellungen erneut.

journal.window.health.speech.packs.explanation.failed = öffne die Transkriptionseinstellungen, um es erneut zu versuchen.

journal.window.health.speech.packs.explanation.update.failed = die installierten Sprachdateien für { $language } transkribieren wie gewohnt weiter. öffne die Transkriptionseinstellungen, um die Aktualisierung erneut zu versuchen.

journal.window.health.speech.packs.explanation.update.metered = die installierten Sprachdateien für { $language } transkribieren wie gewohnt weiter. öffne die Transkriptionseinstellungen, um die Aktualisierung über die getaktete Verbindung herunterzuladen, oder warte auf ein nicht getaktetes Netzwerk.

journal.window.health.speech.packs.explanation.hosted.unavailable.can.local = wartendes Audio bleibt in deinem Journal und wird nicht nach außen gesendet. wechsle in Denken für die Audio-Transkription zum Computer deines Journals, um die lokale Pilotversion für { $language } auszuprobieren.

journal.window.health.speech.packs.explanation.hosted.unavailable.no.local = wartendes Audio bleibt in deinem Journal und wird nicht nach außen gesendet.

journal.window.health.speech.packs.explanation.unsupported.language = die Transkription für { $language } ist in dieser Version nicht verfügbar. wartende Aufnahmen bleiben in deinem Journal.

journal.window.health.speech.packs.explanation.unknown = der lokale Status für { $language } konnte gerade nicht gelesen werden.

journal.window.health.speech.packs.explanation.unknown.generic = der lokale Status der Sprachdateien konnte gerade nicht gelesen werden.

journal.window.health.speech.packs.waiting = { $count ->
    [one] 1 Aufnahme wartet
   *[other] { $count } Aufnahmen warten
}

journal.window.health.speech.packs.open.transcripts = in Erinnerungen anzeigen

journal.window.health.speech.packs.open.settings = Transkriptionseinstellungen öffnen

journal.window.health.speech.packs.open.thinking = Denken öffnen
journal.window.health.ocr.packs.explanation.failed = öffne die Profileinstellungen, um es noch einmal zu versuchen.
journal.window.health.ocr.packs.explanation.low.disk = der Computer deines Journals braucht etwa { $required } freien Speicherplatz ({ $free } derzeit frei). gib dort Speicherplatz frei und versuch es dann in den Profileinstellungen noch einmal.
journal.window.health.ocr.packs.explanation.low.disk.unknown.free = der freie Speicherplatz auf dem Computer deines Journals konnte nicht geprüft werden; etwa { $required } freier Speicherplatz nötig. prüfe dort den freien Speicherplatz und versuch es dann in den Profileinstellungen noch einmal.
journal.window.health.ocr.packs.explanation.offline = der Computer deines Journals konnte updates.solstone.app nicht erreichen. { $saved } bisher gespeichert; er versucht es automatisch noch einmal.
journal.window.health.ocr.packs.explanation.offline.manual = { $saved } bisher gespeichert. öffne die Profileinstellungen, um es noch einmal zu versuchen, sobald der Computer deines Journals wieder online ist.
journal.window.health.ocr.packs.explanation.offline.manual.zero.saved = öffne die Profileinstellungen, um es noch einmal zu versuchen, sobald der Computer deines Journals wieder online ist.
journal.window.health.ocr.packs.explanation.offline.zero.saved = der Computer deines Journals konnte updates.solstone.app nicht erreichen. er versucht es automatisch noch einmal.
journal.window.health.ocr.packs.explanation.unknown = der lokale Status für { $language } konnte gerade nicht gelesen werden.
journal.window.health.ocr.packs.explanation.waiting.metered = automatische Downloads pausieren, wenn der Computer deines Journals eine getaktete Verbindung nutzt. verbinde ihn mit einem nicht getakteten Netzwerk und starte den Download in den Profileinstellungen, oder wähle dort "trotzdem herunterladen".
journal.window.health.ocr.packs.open.settings = Profileinstellungen öffnen
journal.window.health.ocr.packs.row.title = Bildschirm- und PDF-Textdateien für { $language }
journal.window.health.ocr.packs.state.downloading = Bildschirm- und PDF-Textdateien für { $language } werden heruntergeladen
journal.window.health.ocr.packs.state.downloading.received.only = Bildschirm- und PDF-Textdateien für { $language } werden heruntergeladen ({ $received } heruntergeladen)
journal.window.health.ocr.packs.state.failed = der Download der Bildschirm- und PDF-Textdateien für { $language } konnte nicht abgeschlossen werden
journal.window.health.ocr.packs.state.low.disk = nicht genug freier Speicherplatz für Bildschirm- und PDF-Textdateien für { $language }
journal.window.health.ocr.packs.state.offline = wartet darauf, den Text-Download für { $language } erneut zu versuchen
journal.window.health.ocr.packs.state.offline.manual = updates.solstone.app war für die Textdateien für { $language } nicht erreichbar
journal.window.health.ocr.packs.state.unknown = Bildschirm- und PDF-Textdateien für { $language } konnten nicht geprüft werden
journal.window.health.ocr.packs.state.verifying = Bildschirm- und PDF-Textdateien für { $language } werden geprüft
journal.window.health.ocr.packs.state.waiting.metered = Text-Download für { $language } in getaktetem Netzwerk pausiert
journal.window.home.originals.back.today = zurück zu Heute
journal.window.home.originals.card.items.total = { $quantity ->
    [one] { $total_count } Element wartet
   *[other] { $total_count } Elemente warten
}
journal.window.home.originals.page.title = Originale zum Prüfen
journal.window.loading.memories = Erinnerungen werden geladen…
journal.window.loading.threads = Verläufe werden geladen…
journal.window.view.atmosphere.description = mach dein Journal zu deinem persönlichen Datenserver für Atmosphere oder verbinde ein bestehendes Konto.
journal.window.view.atmosphere.label = Atmosphere
journal.window.view.atmosphere.source = dein Journal und öffentliche Atmosphere-Verzeichnisse
journal.window.view.memories.description = Fotos, Gespräche und Orte eines Tages in deinem Journal
journal.window.view.memories.label = Erinnerungen
journal.window.view.memories.source = von deinen Geräten und aus Importen

journal.window.home.visible.text.say.something.next = . sag etwas, und es erscheint im nächsten.
journal.window.items.error.more = weitere Elemente konnten nicht geladen werden. versuch es noch einmal.
journal.window.search.glow.modality.tapped = angetippt
journal.window.shared.app.label.disable = deaktivieren
journal.window.shared.import.item.source.apple.journal = Apple Journal
journal.window.shared.import.item.source.apple.notes = Apple Notizen
journal.window.shared.import.item.source.day.one = Day One
journal.window.shared.import.item.source.daylio = Daylio
journal.window.shared.import.item.source.google.keep = Google Keep
journal.window.shared.import.item.source.old.blogs = alte Blogs
journal.window.shared.status.pane.post.failed = diese Aktion konnte nicht abgeschlossen werden. versuch es noch einmal.
journal.window.shared.status.pane.security.device.update.generic = der solstone-App auf { $device_name } fehlt ein Sicherheitsfix.
journal.window.shared.status.pane.security.journal.update.generic = deinem Journal fehlt ein Sicherheitsfix.
journal.window.shared.status.pane.security.unnamed.device.update.generic = der solstone-App auf einem deiner Geräte fehlt ein Sicherheitsfix.
journal.window.year.days.scroll.earlier = für frühere Monate nach links scrollen

journal.setup.recovery.check = Wiederherstellungsstatus prüfen
journal.setup.recovery.checking = Wiederherstellungsstatus wird geprüft…
journal.setup.recovery.continue = Wiederherstellung fortsetzen
journal.setup.recovery.credentials.incomplete = gib beide Speicher-Zugangsdaten ein.
journal.setup.recovery.credentials.update = Speicher-Zugangsdaten aktualisieren
journal.setup.recovery.details = Details zur Wiederherstellung
journal.setup.recovery.key.hide = Schlüssel verbergen
journal.setup.recovery.key.label = Wiederherstellungsschlüssel
journal.setup.recovery.key.required = gib deinen Wiederherstellungsschlüssel ein.
journal.setup.recovery.key.show = Schlüssel anzeigen
journal.setup.recovery.region = Region (optional)
journal.setup.recovery.restoring = dein Journal wird wiederhergestellt...
journal.setup.recovery.result.unread = das Wiederherstellungsergebnis war nicht lesbar. prüfe den Wiederherstellungsstatus.
journal.setup.recovery.secret.hide = Geheimschlüssel verbergen
journal.setup.recovery.secret.show = Geheimschlüssel anzeigen
journal.setup.recovery.stop = Wiederherstellung stoppen
journal.setup.recovery.stop.unread = das Stoppergebnis war nicht lesbar. prüfe den Wiederherstellungsstatus.
journal.setup.recovery.unavailable = der Wiederherstellungsdatensatz ist nicht nutzbar, daher ist dein Journal nicht bereit. hol dir Hilfe und lass deine Sicherung bis dahin unverändert: sie enthält möglicherweise die einzige Kopie deines Journals.
journal.setup.recovery.unfinished = die Wiederherstellung ist noch nicht fertig. gib zum Fortfahren deinen Wiederherstellungsschlüssel ein.
journal.setup.restore.application.key.id = Anwendungsschlüssel-ID
journal.setup.restore.back = stattdessen neues Journal starten
journal.setup.restore.choose = Sicherung wählen
journal.setup.restore.door = aus Sicherung wiederherstellen
journal.setup.restore.explanation = dein Journal startet mit der Sicherung, die du wählst.
journal.setup.restore.find = Sicherungen suchen
journal.setup.restore.finding = deine Sicherungen werden gesucht...
journal.setup.restore.heading = dein Journal wiederherstellen
journal.setup.restore.latest = · neueste
journal.setup.restore.none = an diesem Ziel gibt es keine Sicherung eines Journals.
journal.setup.restore.older = ältere Sicherungen anzeigen
journal.setup.restore.reason.integrity.failed = die Sicherung hat die Integritätsprüfung nicht bestanden und könnte beschädigt sein – dein Journal ist nicht einsatzbereit. starte stattdessen ein neues Journal oder hole dir Hilfe unter { $support }.
journal.setup.restore.reason.integrity.unverified = dein Journal wurde kopiert, aber die Integritätsprüfung danach konnte nicht bestätigen, dass die Sicherung unversehrt ist. dein Journal ist daher noch nicht einsatzbereit. versuch es noch einmal oder starte stattdessen ein neues Journal.
journal.setup.restore.reason.space = nicht genug Speicherplatz für diese Wiederherstellung, daher wurde nichts geändert. gib etwas Speicherplatz frei und versuch es noch einmal.
journal.setup.restore.reason.stopped = die Wiederherstellung stoppte vorzeitig – dein Journal ist nicht einsatzbereit. versuch es noch einmal oder starte stattdessen ein neues.
journal.setup.restore.start = dein Journal wiederherstellen
journal.setup.restore.starting = Wiederherstellung wird gestartet...
journal.setup.thinking.requirements = Voraussetzungen
journal.window.search.transactions.only = nur Transaktionen

journal.setup.recovery.unfinished.storage = die Wiederherstellung ist noch nicht fertig. gib zum Fortfahren deinen Wiederherstellungsschlüssel und beide Speicher-Zugangsdaten ein.

journal.window.body.empty.choice.apple = Apple Health-Export importieren

journal.window.body.empty.choice.garmin = Garmin verbinden

journal.window.body.empty.choice.oura = Oura verbinden

journal.window.body.empty.choice.strava = Strava-Download importieren

journal.window.body.empty.computer = Apple Health, Oura und Garmin brauchen ein Journal, das auf einem Computer läuft.

journal.window.body.empty.lead = hier ist noch nichts. bringe deine Trainings und anderen Körperdaten herein:

journal.window.home.narrative.coverage.day = { $activity_quantity ->
    [one] geschrieben aus { $count } Aktivität von heute.
   *[other] geschrieben aus { $count } Aktivitäten von heute.
    }

journal.window.home.narrative.coverage.day.since = { $activity_quantity ->
    [one] geschrieben aus { $count } Aktivität von heute und dem, was dein Journal seit { $start_time } verarbeitet hat.
   *[other] geschrieben aus { $count } Aktivitäten von heute und dem, was dein Journal seit { $start_time } verarbeitet hat.
    }

journal.window.home.originals.group.delete.heading = die Originale aus { $group_name } löschen?

journal.window.home.originals.group.delete.permanent = { $quantity ->
    [one] 1 Original ({ $size }) wird jetzt gelöscht, ohne in den Papierkorb verschoben zu werden.
   *[other] { $original_count } Originale ({ $size }) werden jetzt gelöscht, ohne in den Papierkorb verschoben zu werden.
    }

journal.window.home.originals.group.delete.rest = der Text, die Notizen und alles andere bleiben.

journal.window.home.originals.group.delete.trash = { $quantity ->
    [one] 1 Original ({ $size }) wird in den Papierkorb verschoben.
   *[other] { $original_count } Originale ({ $size }) werden in den Papierkorb verschoben.
    }

journal.window.home.originals.group.heading = nach Monat und Gerät

journal.window.home.originals.group.keep.backup = die von deiner Sicherung kopierten Originale erscheinen nach deiner nächsten Sicherung wieder auf dieser Liste.

journal.window.home.originals.group.keep.count = { $quantity ->
    [one] 1 Original ({ $size }) bleibt, wo es ist.
   *[other] { $original_count } Originale ({ $size }) bleiben, wo sie sind.
    }

journal.window.home.originals.group.keep.heading = die Originale aus { $group_name } vorerst behalten?

journal.window.home.originals.group.keep.retention = die von deinen Aufbewahrungseinstellungen markierten Originale erscheinen wieder auf dieser Liste, sobald sie das nächste Mal neu aufgebaut wird, also jeden Tag.

journal.window.home.originals.group.left.count = { $quantity ->
    [one] 1 Original ist noch übrig.
   *[other] { $original_count } Originale sind noch übrig.
    }

journal.window.home.originals.group.left.none = hier gibt es nichts mehr zu entscheiden.

journal.window.home.originals.group.left.out = { $quantity ->
    [one] 1 Aufnahme gehört nicht dazu. prüfe sie einzeln.
   *[other] { $recording_count } Aufnahmen gehören nicht dazu. prüfe sie eine nach der anderen.
    }

journal.window.home.originals.group.nothing.done = nichts wurde gelöscht oder von der Liste genommen.

journal.window.home.originals.group.one.by.one = einzeln

journal.window.home.originals.group.open = nur diese anzeigen

journal.window.home.originals.group.progress.delete = { $quantity ->
    [one] wird gelöscht: bisher { $done_count } von 1 Original.
   *[other] wird gelöscht: bisher { $done_count } von { $original_count } Originalen.
    }

journal.window.home.originals.group.progress.keep = { $quantity ->
    [one] wird behalten: bisher { $done_count } von 1 Original.
   *[other] wird behalten: bisher { $done_count } von { $original_count } Originalen.
    }

journal.window.home.originals.group.show.all = alle Originale anzeigen

journal.window.home.originals.group.show.more = { $group_count } weitere anzeigen

journal.window.home.originals.group.stay.open = lass diese Seite sichtbar, bis es fertig ist. es stoppt, wenn du sie verlässt oder zu etwas anderem wechselst.

journal.window.home.originals.group.stop = stoppen

journal.window.home.originals.group.stopped.changed = der Vorgang hat gestoppt, weil sich eines davon seit deiner Antwort geändert hat.

journal.window.home.originals.group.stopped.days = der Vorgang hat gestoppt, weil sich die Zahl der Tage, die Originale im Papierkorb warten, seit deiner Antwort geändert hat.

journal.window.home.originals.group.stopped.hidden = der Vorgang hat gestoppt, weil diese Seite nicht mehr sichtbar war.

journal.window.home.originals.group.stopped.left = { $group_name }: der Vorgang hat gestoppt, als du diese Seite verlassen hast. die Originale, die er gerade bearbeitet hat, sind möglicherweise fertig. hier steht, was noch übrig ist.

journal.window.home.originals.group.stopped.look = prüfe diese Aufnahme einzeln:

journal.window.home.originals.group.stopped.notkept = der Vorgang hat gestoppt, weil einige davon nicht von der Liste genommen werden konnten.

journal.window.home.originals.group.stopped.owner = du hast es gestoppt.

journal.window.home.originals.group.stopped.partial = der Vorgang hat gestoppt, weil eines davon nicht wie geplant verlaufen ist.

journal.window.home.originals.group.stopped.refused = mit der nächsten Gruppe von Originalen konnte nicht begonnen werden. etwas anderes nutzt diese Originale möglicherweise gerade, etwa eine Sicherung oder dein Journal in einem anderen Fenster.

journal.window.home.originals.group.stopped.unknown = der Vorgang hat gestoppt, weil unklar ist, was mit den letzten passiert ist.

journal.window.home.originals.group.stopped.unread = der Vorgang hat gestoppt, weil die nächsten nicht gelesen werden konnten.

journal.window.home.originals.group.stopping = wird gestoppt. es wird gewartet, bis die aktuellen fertig sind.

journal.window.home.originals.group.unfinished = { $quantity ->
    [one] das Löschen von 1 Aufnahme wurde nicht abgeschlossen. du kannst es in der Liste unten abschließen.
   *[other] das Löschen von { $recording_count } Aufnahmen wurde nicht abgeschlossen. du kannst es in der Liste unten abschließen.
    }

journal.window.home.originals.group.unread = diese Originale konnten nicht gelesen werden. nichts wurde gelöscht.

journal.window.home.originals.group.wait = ein Löschvorgang läuft. du kannst mehr löschen oder behalten, sobald er fertig ist.

journal.window.home.originals.receipt.placed.unknown = { $quantity ->
    [one] 1 Original wurde gelöscht oder in den Papierkorb verschoben. der Papierkorb konnte nicht gelesen werden, daher ist unklar, welches von beidem.
   *[other] { $original_count } Originale wurden gelöscht oder in den Papierkorb verschoben. der Papierkorb konnte nicht gelesen werden, daher ist unklar, welches von beidem.
    }

journal.window.home.originals.row.says.described = Beschreibung: { $words }

journal.window.home.originals.row.says.heard = gehört: "{ $words }"

journal.window.home.originals.row.says.not.read = noch nicht gelesen, daher gibt es keine Wörter anzuzeigen.

journal.window.home.originals.row.says.nothing.heard = nichts Gesprochenes gefunden.

journal.window.home.originals.row.says.nothing.shown = keine Wörter auf dem Bildschirm gefunden.

journal.window.home.originals.row.says.private = du hast dich entschieden, das auszulassen, daher gibt es keine Wörter anzuzeigen.

journal.window.home.originals.row.says.shown = auf dem Bildschirm: "{ $words }"

journal.window.home.originals.row.says.unreadable = die Wörter konnten nicht gelesen werden.

journal.window.home.week.days.no.memory = keine Erinnerung hier von { $days }.

journal.window.home.week.days.nothing.shared = nichts in deinem Journal von { $days }.

journal.window.items.filters.toggle = Filter

journal.window.items.filters.toggle.on = Filter: an

journal.window.items.reader.imported = importiert: { $day }

journal.window.items.screenshot.untitled = Bildschirmfoto

journal.window.shared.list.next = { $items }, { $next }

journal.window.shared.list.and = { $leading } und { $last }

journal.window.year.thread.group.came.up.once = nur an einem Tag vorgekommen

journal.window.year.thread.group.seen.once = einmal gesehen

journal.setup.restore.reason.configuration.unconfirmed = dein Journal wurde wiederhergestellt, aber seine Sicherungseinstellungen konnten nicht bestätigt werden. öffne dein Journal und prüfe, ob die verschlüsselte Sicherung an ist.

journal.window.body.workout.trash.recovers.until.when = { $when ->
    [today] wird heute endgültig gelöscht, wenn du es nicht wiederherstellst.
    [tomorrow] wird morgen endgültig gelöscht, wenn du es nicht wiederherstellst.
   *[date] wird am { $erase_day } endgültig gelöscht, wenn du es nicht wiederherstellst.
    }

journal.window.shared.day.grid.range.first = Zeitraum beginnt am { $start_day }. wähle den letzten Tag.

journal.window.shared.day.grid.range.last = beendet den Zeitraum ab { $start_day }

journal.window.shared.day.grid.range.shown = zeigt { $first_day } bis { $last_day }

journal.window.shared.diagnostic.console.context = Kontext

journal.window.shared.diagnostic.console.reference = Referenz

journal.window.shared.diagnostic.console.time = Zeit

journal.window.shared.gate.drawer.not.measured = k. A.

journal.window.shared.gate.drawer.seconds = { $seconds } s

journal.window.shared.gate.drawer.statements = Äußerungen

journal.window.shared.status.pane.visible.text.update.status.unknown = unklar, ob es eine Aktualisierung gibt

journal.window.shell.connection.details = Verbindungsdetails

journal.window.home.originals.copy.done.declined.gone = das gewählte Element steht nicht mehr auf der Liste. es wurde möglicherweise schon gelöscht oder behalten.

journal.window.home.originals.copy.done.declined.gone.some = einige der gewählten Elemente stehen nicht mehr auf der Liste, daher wurde nichts geändert. wähle neu aus dem, was übrig ist.

journal.window.search.response.segment.several.folders = mehr als ein Segment passt zu { $segment }: { $folders }. lies eine Datei in einem davon über ihren { $slot1 }.

journal.window.search.response.segment.several.streams = mehr als ein Segment passt zu { $segment }: { $folders }. wähle eines mit { $slot1 } ({ $streams }) oder lies eine Datei in einem davon über ihren { $slot2 }.

journal.window.search.response.stream.misplaced = { $slot1 } erfordert { $slot2 } und lässt sich nicht mit { $slot3 } kombinieren

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your.many = dein Journal konnte deine Sicherungen gerade nicht prüfen, daher bleiben sie unverändert. um diese Elemente auch aus deinen Sicherungen zu entfernen, warte und lösche sie später endgültig.

journal.window.view.activities.keywords = Aktivitäten, Tag, Kalender, Facetten, gemacht, getan, Treffen, Besprechungen, Termine

journal.window.view.agents.keywords = Agenten, Claude, ChatGPT, MCP, verbinden, solstone.me, KI, Assistent, Zugriff, Datenschutz

journal.window.view.atmosphere.keywords = Atmosphere, Bluesky, PDS, AT Protocol, Handle, solstone.me, Spaces, Konto

journal.window.view.backup.keywords = Sicherung, Backup, wiederherstellen, Schlüssel, verschlüsselt, Kopie, Wiederherstellung, Cloud

journal.window.view.body.keywords = Körper, Gesundheit, Schlaf, Training, Strava, Oura, Apple, Herz, Puls, Schritte, Gewicht, Fitness

journal.window.view.curation.keywords = Vorschläge, Prüfung, prüfen, Duplikate, doppelt, zusammenführen, aufräumen, kuratieren

journal.window.view.entities.keywords = Entitäten, Personen, Leute, Namen, Firmen, Unternehmen, Projekte, Werkzeuge, Tools, Kontakte, Orte

journal.window.view.experiences.keywords = Erlebnisse, Episoden, Geschichten, Highlights, Momente, Tage, Aktivitäten

journal.window.view.export.keywords = Export, exportieren, ZIP, herunterladen, umziehen, verschieben, portabel, Kopie, Archiv

journal.window.view.health.keywords = Zustand, Status, Fehler, Verarbeitung, läuft, Problem, kaputt, langsam, Aktualisierung, Update, Version

journal.window.view.home.keywords = Heute, Start, gestern, Überblick, Briefing, Woche

journal.window.view.import.keywords = Import, importieren, hochladen, ChatGPT, Claude, Gemini, Kalender, Notizen, Strava, Datei, hinzufügen

journal.window.view.items.keywords = Elemente, Dokumente, Notizen, PDF, Fotos, Bildschirmfotos, Screenshots, Transkripte, Ordner, Importe, Dateien, Bilder

journal.window.view.map.keywords = Karte, Ort, Orte, Standort, wo, GPS, Reisen, Ausflüge

journal.window.view.memories.date.holds = hat Einträge

journal.window.view.memories.keywords = Erinnerungen, Transkripte, Tag, Zeitachse, Fotos, Gespräche, Orte, Audio, Bildschirm, Aufnahme, gesagt, gehört, anhören

journal.window.view.network.keywords = Netzwerk, Geräte, koppeln, Telefon, Handy, Computer, privat, Link, QR, WLAN, Wi-Fi, Internet, Verbindung, Tablet

journal.window.view.notifications.keywords = Benachrichtigungen, Hinweise, Mitteilungen, Verlauf

journal.window.view.search.keywords = Suche, suchen, finden, nachsehen

journal.window.view.settings.keywords = Einstellungen, Profil, Facetten, Schlüssel, Speicher, Aufbewahrung, Transkription, Passwort, Anmeldung, anmelden, Sprache, Zeitzone, Datenschutz, löschen, Papierkorb, Protokolle

journal.window.view.sources.keywords = Quellen, Geräte, Audio, Bildschirm, hinzugefügt, Mikrofon, Kamera, E-Mail, Browser, Telefon, Handy, Datenschutz

journal.window.view.speakers.keywords = Sprecher, Stimme, Stimmen, wer, gesagt

journal.window.view.stats.keywords = Statistiken, Nutzung, Tokens, Festplatte, Stunden, Zahlen, Speicher, Speicherplatz

journal.window.view.support.keywords = Support, Hilfe, melden, Fehler, Bug, Problem, Kontakt, Frage

journal.window.view.thinking.keywords = Denken, Modell, KI, Verarbeitung, lokal, Claude, Gemini, GPT, Läufe, ChatGPT, API-Schlüssel, Datenschutz

journal.window.view.year.keywords = Jahr, Jahre, Kalender, Orte, Personen, Namen, Wochen

journal.window.shared.app.timeout.stalled = die Antwort hat begonnen, dann kam { $seconds } Sekunden lang nichts mehr an.
journal.window.shared.app.timeout.waiting = innerhalb von { $seconds } Sekunden kam keine Antwort zurück.
journal.window.shared.app.window.explanation.checking.the.trash.for.originals = Papierkorb wird auf Originale geprüft…
journal.window.shared.app.window.explanation.couldn.t.check.the.trash.for = der Papierkorb konnte nicht auf Originale geprüft werden, deshalb kannst du das noch nicht endgültig löschen.
journal.window.shared.app.window.explanation.removal.from.your.backups.also.includes = die Entfernung aus deinen Sicherungen umfasst auch Kopien der beschädigten Originale aus der Zeit, bevor sie in den Papierkorb verschoben wurden. diese Kopien können die letzte intakte Kopie enthalten.
journal.window.shared.app.window.explanation.the.damaged.originals.stay.in.the.trash = die beschädigten Originale bleiben bis zu ihrem Löschdatum im Papierkorb. sobald ihr Segment endgültig gelöscht ist, kannst du sie nicht mehr wiederherstellen.

journal.window.home.today.nothing.written.yet = von heute ist noch nichts aufgeschrieben. dein Journal ergänzt das im Laufe des Tages.

journal.window.home.today.summary.not.written.yet = die Zusammenfassung von heute ist noch nicht geschrieben.

journal.window.items.reader.photo.text = Text im Foto

journal.window.items.reader.small.copy = kleine Kopie

journal.window.shared.date.format.source.agent = dein Agent

journal.window.shared.date.format.source.computer = dein Computer

journal.window.shared.date.format.source.device = dein Gerät

journal.window.shared.date.format.source.ipad = dein iPad

journal.window.shared.date.format.source.iphone = dein iPhone

journal.window.shared.date.format.source.mac = dein Mac

journal.window.shared.date.format.source.named = { $source } ({ $name })

journal.window.shared.date.format.source.obsidian.notes = Obsidian-Notizen

journal.window.shared.date.format.source.tablet = dein Tablet

journal.window.shared.date.format.source.with.kind = { $source } · { $kind }

journal.window.activity.type.meeting = Besprechung

journal.window.activity.type.coding = Programmieren

journal.window.activity.type.browsing = Surfen

journal.window.activity.type.email = E-Mail

journal.window.activity.type.messaging = Nachrichten

journal.window.activity.type.ai.conversation = KI-Gespräch

journal.window.activity.type.writing = Schreiben

journal.window.activity.type.reading = Lesen

journal.window.activity.type.video = Video

journal.window.activity.type.media = Medien

journal.window.activity.type.gaming = Spielen

journal.window.activity.type.social = soziale Medien

journal.window.activity.type.planning = Planung

journal.window.activity.type.productivity = Produktivität

journal.window.activity.type.terminal = Terminal

journal.window.activity.type.design = Design

journal.window.activity.type.music = Musik

journal.window.activity.type.idle = Inaktivität

journal.window.activity.type.workout = Training

journal.window.activity.type.sleep = Schlaf

journal.window.activity.type.mindfulness = Achtsamkeit

journal.window.activity.type.nap = Nickerchen

journal.window.body.label.night = Nacht

journal.window.body.label.nap = Nickerchen

journal.window.body.label.session = Sitzung

journal.window.body.label.long.sleep = langer Schlaf

journal.window.body.label.late.nap = spätes Nickerchen

journal.window.body.label.workout = Training

journal.window.body.stage.asleep.core = Kernschlaf

journal.window.body.stage.asleep.deep = Tiefschlaf

journal.window.body.stage.asleep.light = Leichtschlaf

journal.window.body.stage.asleep.rem = REM-Schlaf

journal.window.body.stage.asleep.unspecified = Schlaf (nicht angegeben)

journal.window.body.stage.asleep = schlafend

journal.window.body.stage.awake = wach

journal.window.body.stage.in.bed = im Bett

journal.window.body.metric.heart.rate = Herzfrequenz

journal.window.body.metric.resting.heart.rate = Ruhepuls

journal.window.body.metric.walking.heart.rate.average = durchschnittlicher Gehpuls

journal.window.body.metric.hrv.sdnn = Herzfrequenzvariabilität (SDNN)

journal.window.body.metric.hrv = HFV

journal.window.body.metric.overnight.hrv = nächtliche HFV

journal.window.body.metric.blood.glucose = Blutzucker

journal.window.body.metric.oxygen.saturation = Sauerstoffsättigung

journal.window.body.metric.spo2 = SpO2

journal.window.body.metric.daily.spo2 = täglicher SpO2-Wert

journal.window.body.metric.respiratory.rate = Atemfrequenz

journal.window.body.metric.blood.pressure.systolic = systolischer Blutdruck

journal.window.body.metric.blood.pressure.diastolic = diastolischer Blutdruck

journal.window.body.metric.body.temperature = Körpertemperatur

journal.window.body.metric.basal.body.temperature = Basaltemperatur

journal.window.body.metric.body.mass = Körpermasse

journal.window.body.metric.weight = Gewicht

journal.window.body.metric.body.fat.percentage = Körperfettanteil

journal.window.body.metric.vo2.max = VO2max

journal.window.body.metric.step.count = Schritte

journal.window.body.metric.distance.walking.running = Geh- und Laufstrecke

journal.window.body.metric.distance.cycling = Radfahrstrecke

journal.window.body.metric.distance.swimming = Schwimmstrecke

journal.window.body.metric.flights.climbed = gestiegene Stockwerke

journal.window.body.metric.headache = Kopfschmerzen

journal.window.body.metric.dietary.water = Wasserzufuhr

journal.window.body.metric.dietary.caffeine = Koffeinzufuhr

journal.window.body.metric.dietary.energy.consumed = aufgenommene Energie

journal.window.body.metric.daily.readiness = Tagesform

journal.window.body.metric.daily.sleep = täglicher Schlaf

journal.window.body.metric.daily.movement = tägliche Bewegung

journal.window.body.metric.daily.stress = täglicher Stress

journal.window.body.metric.daily.resilience = tägliche Belastbarkeit

journal.window.body.metric.cardiovascular.age = Herz-Kreislauf-Alter

journal.window.body.metric.daily.summary = Tagesübersicht

journal.window.body.metric.sleep.scores = Schlafwerte

journal.window.body.metric.hydration = Flüssigkeitszufuhr

journal.window.body.metric.fitness.age = Fitnessalter

journal.window.body.metric.menstrual.cycle.summary = Menstruationszyklus-Übersicht

journal.window.body.metric.menstrual.cycle.day = Menstruationszyklus-Tag

journal.window.body.metric.nutrition = Ernährung

journal.setup.welcome.speech.waits = Gesprochenes auf { $language } in Text umzuwandeln, ist noch nicht möglich, deshalb warten alle deine Aufnahmen dort. sie werden automatisch transkribiert, sobald das für dein Journal möglich ist.

journal.window.body.hide.copy.check = prüfen

journal.window.body.hide.copy.no.answer.hide.day = Körperdaten von { $day } sind möglicherweise bereits ausgeblendet.

journal.window.body.hide.copy.no.answer.unhide.day = Körperdaten von { $day } sind möglicherweise bereits wieder eingeblendet.

journal.window.body.hide.data.not.hidden = Körperdaten von { $day } sind nicht ausgeblendet.

journal.window.health.speech.packs.explanation.not.offered.yet = Aufnahmen werden behalten und warten. sie werden automatisch transkribiert, sobald die Transkription für { $language } für dein Journal bereit ist.

journal.window.home.languages.waits.body = { $language } liegt uns am Herzen, und wir arbeiten daran, es vollständig zu unterstützen. die Schaltflächen und Menüs hier ändern sich nicht mit der Spracheinstellung deines Journals; sie folgen der Sprache deines Computers, wenn du diese Ansicht über die Journal-App oder unter Linux mit "solstone journal open" öffnest. Gesprochenes auf { $language } in Text umzuwandeln, ist noch nicht möglich, deshalb warten neue Aufnahmen in deinem Journal. sie werden automatisch transkribiert, sobald das für dein Journal möglich ist.

journal.window.home.originals.row.preview = diesen Moment ansehen

journal.window.more.dock.pins = die untere Leiste zeigt die beiden zuerst angehefteten.

journal.window.more.unfinished.heading = dort weitermachen, wo du aufgehört hast

journal.window.more.unfinished.position = { $at } von { $of }

journal.window.shared.change.page.over = das ist nicht durchgegangen, und diese Seite kann nicht mehr speichern. kopiere alles, was du behalten willst, und öffne die Seite dann erneut.

journal.window.shared.leave.action = verlassen

journal.window.shared.leave.page.question = beim Öffnen wird die Seite neu geladen, und was du noch nicht abgeschlossen hast, geht verloren. trotzdem öffnen?

journal.window.shared.leave.question = wenn du jetzt gehst, geht verloren, was du noch nicht abgeschlossen hast. trotzdem verlassen?

journal.window.shared.look.person.empty = dein Journal hat keine Details zu { $person_name }, oder dieser Name wurde zusammengeführt oder gelöscht.

journal.window.shared.return.label = zurück zu { $view }

journal.window.shared.return.position = { $position } von { $total }

journal.window.shared.typed.discard = Getipptes verwerfen

journal.window.shared.typed.unsaved = du hast das hier getippt, und es ist nicht gespeichert: { $text }
