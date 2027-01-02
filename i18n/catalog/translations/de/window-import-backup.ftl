journal.window.backup.age.backup.failed.clock = Sicherungsversuch ist nicht gelungen · { $recorded_at }

journal.window.backup.age.backup.failed.day = { $quantity ->
        [one] Sicherungsversuch ist vor { $count } Tag nicht gelungen
       *[other] Sicherungsversuch ist vor { $count } Tagen nicht gelungen
    }

journal.window.backup.age.backup.failed.hour = { $quantity ->
        [one] Sicherungsversuch ist vor { $count } Stunde nicht gelungen
       *[other] Sicherungsversuch ist vor { $count } Stunden nicht gelungen
    }

journal.window.backup.age.backup.failed.minute = { $quantity ->
        [one] Sicherungsversuch ist vor { $count } Minute nicht gelungen
       *[other] Sicherungsversuch ist vor { $count } Minuten nicht gelungen
    }

journal.window.backup.age.backup.failed.month = { $quantity ->
        [one] Sicherungsversuch ist vor { $count } Monat nicht gelungen
       *[other] Sicherungsversuch ist vor { $count } Monaten nicht gelungen
    }

journal.window.backup.age.backup.failed.second = { $quantity ->
        [one] Sicherungsversuch ist vor { $count } Sekunde nicht gelungen
       *[other] Sicherungsversuch ist vor { $count } Sekunden nicht gelungen
    }

journal.window.backup.age.backup.failed.week = { $quantity ->
        [one] Sicherungsversuch ist vor { $count } Woche nicht gelungen
       *[other] Sicherungsversuch ist vor { $count } Wochen nicht gelungen
    }

journal.window.backup.age.elapsed.clock = { $recorded_at }

journal.window.backup.age.elapsed.day = { $quantity ->
        [one] vor { $count } Tag
       *[other] vor { $count } Tagen
    }

journal.window.backup.age.elapsed.hour = { $quantity ->
        [one] vor { $count } Stunde
       *[other] vor { $count } Stunden
    }

journal.window.backup.age.elapsed.minute = { $quantity ->
        [one] vor { $count } Minute
       *[other] vor { $count } Minuten
    }

journal.window.backup.age.elapsed.month = { $quantity ->
        [one] vor { $count } Monat
       *[other] vor { $count } Monaten
    }

journal.window.backup.age.elapsed.second = { $quantity ->
        [one] vor { $count } Sekunde
       *[other] vor { $count } Sekunden
    }

journal.window.backup.age.elapsed.week = { $quantity ->
        [one] vor { $count } Woche
       *[other] vor { $count } Wochen
    }

journal.window.backup.capacity.gb = { $amount } { $unit }

journal.window.backup.capacity.gib = { $amount } { $unit }

journal.window.backup.capacity.mb = { $amount } { $unit }

journal.window.backup.capacity.mib = { $amount } { $unit }

journal.window.backup.consent.destination.backup.only.days = { $days_quantity ->
        [one] 1 Tag deines Journals ({ $backup_size }) liegt nur in der bisherigen Sicherung.
       *[other] { $days } Tage deines Journals ({ $backup_size }) liegen nur in der bisherigen Sicherung.
    }

journal.window.backup.consent.teardown.backup.only.days =
    { $days_quantity ->
        [one] deine Sicherung enthält die einzige Kopie von { $days } Tag ({ $backup_size }) mit älteren Originalen, deshalb löscht dein Journal die Sicherung noch nicht. stell die Originale zuerst wieder her und komm dann zurück, um deine Sicherung auszuschalten und zu löschen.
       *[other] deine Sicherung enthält die einzige Kopie von { $days } Tagen ({ $backup_size }) mit älteren Originalen, deshalb löscht dein Journal die Sicherung noch nicht. stell die Originale zuerst wieder her und komm dann zurück, um deine Sicherung auszuschalten und zu löschen.
    }

journal.window.backup.consent.teardown.hosted.backup.only.days = { $days_quantity ->
        [one] deine Sicherung enthält die einzige Kopie von { $days } Tag ({ $backup_size }) mit älteren Originalen, deshalb löscht dein Journal die Sicherung noch nicht. stell die Originale zuerst wieder her und komm dann zurück, um deine Sicherung auszuschalten und zu löschen. durch das Löschen dieser Sicherung hier ändert sich im Diensteportal nichts.
       *[other] deine Sicherung enthält die einzige Kopie von { $days } Tagen ({ $backup_size }) mit älteren Originalen, deshalb löscht dein Journal die Sicherung noch nicht. stell die Originale zuerst wieder her und komm dann zurück, um deine Sicherung auszuschalten und zu löschen. durch das Löschen dieser Sicherung hier ändert sich im Diensteportal nichts.
    }

journal.window.backup.copy.action.labels.backup.now = jetzt eine Sicherung anlegen

journal.window.backup.copy.action.labels.cancel = abbrechen

journal.window.backup.copy.action.labels.change.destination = Ziel ändern

journal.window.backup.copy.action.labels.check.cleanup = erneut prüfen

journal.window.backup.copy.action.labels.cleanup.blocked = es ließ sich nicht bestätigen, dass eine Journal-Aufgabe gestoppt ist. sie muss stoppen, bevor Sicherungsaktionen weitergehen können.

journal.window.backup.copy.action.labels.cleanup.checking = Verfügbarkeit der Sicherung wird geprüft

journal.window.backup.copy.action.labels.cleanup.contended = prüf gleich noch einmal.

journal.window.backup.copy.action.labels.cleanup.waiting = Sicherungsaktionen warten

journal.window.backup.copy.action.labels.confirm.rotated.key = neuen Schlüssel bestätigen

journal.window.backup.copy.action.labels.enable = Sicherung einschalten

journal.window.backup.copy.action.labels.finish.cleanup = Stoppen der Sicherung abschließen

journal.window.backup.copy.action.labels.finish.task = Stoppen der Aufgabe abschließen

journal.window.backup.copy.action.labels.finishing.cleanup = Sicherung wird gestoppt…

journal.window.backup.copy.action.labels.finishing.task = Aufgabe wird gestoppt…

journal.window.backup.copy.action.labels.pause = Sicherung pausieren

journal.window.backup.copy.action.labels.resume = Sicherung fortsetzen

journal.window.backup.copy.action.labels.rotate.key = Wiederherstellungsschlüssel ersetzen

journal.window.backup.copy.action.labels.save.destination = Ziel speichern

journal.window.backup.copy.action.labels.save.retention = diese Zahlen speichern

journal.window.backup.copy.action.labels.start = loslegen

journal.window.backup.copy.action.labels.teardown = Sicherung ausschalten und löschen

journal.window.backup.copy.action.labels.try.again = erneut versuchen

journal.window.backup.copy.action.labels.understand = ich verstehe

journal.window.backup.copy.action.labels.view.key = Wiederherstellungsschlüssel anzeigen

journal.window.backup.copy.brand.lock = dein Journal ist immer privat, nur deins.

journal.window.backup.copy.confirm.escape = Schlüssel erneut anzeigen

journal.window.backup.copy.confirm.prompt = gib den Wiederherstellungsschlüssel ein, den du gerade notiert hast.

journal.window.backup.copy.destination.edit.checking = Ziel wird geprüft…

journal.window.backup.copy.destination.edit.confirm.action = neues Ziel verwenden

journal.window.backup.copy.destination.edit.confirm.days.unavailable = gerade lässt sich nicht prüfen, wie viele Tage deines Journals nur in der bisherigen Sicherung liegen.

journal.window.backup.copy.destination.edit.confirm.lead = deine bestehende Sicherung bleibt, wo sie ist, unberührt. nach dem Wechsel legt dein Journal dort keine mehr an und stellt von dort nicht wieder her.

journal.window.backup.copy.destination.edit.confirm.title = woanders eine Sicherung anlegen?

journal.window.backup.copy.destination.edit.keep.hint = lass beide leer, um die Zugangsdaten zu behalten, die du jetzt verwendest.

journal.window.backup.copy.destination.edit.lead = ändere das Repository, die Zugangsdaten oder beides. dein Wiederherstellungsschlüssel bleibt gleich.

journal.window.backup.copy.destination.edit.no.change = das ist schon dein Ziel.

journal.window.backup.copy.destination.edit.partial.credentials = gib beide ein, oder lass beide leer, um die Zugangsdaten zu behalten, die du jetzt verwendest.

journal.window.backup.copy.destination.edit.refusals.auth.failed = das Ziel hat die Zugangsdaten abgelehnt, also wurde nichts gespeichert. prüfe sie und versuch es noch einmal.

journal.window.backup.copy.destination.edit.refusals.bucket.not.found = diese Zugangsdaten können keinen Bucket mit diesem Namen öffnen, also wurde nichts gespeichert. prüfe den Bucket-Namen im Repository.

journal.window.backup.copy.destination.edit.refusals.destination.unchanged = das ist schon dein Ziel.

journal.window.backup.copy.destination.edit.refusals.locked = die Sicherung dort ist beschäftigt und nichts wurde gespeichert. versuch es gleich noch einmal.

journal.window.backup.copy.destination.edit.refusals.repository.key.refused = dort liegt schon eine Sicherung, die dein Wiederherstellungsschlüssel nicht öffnen kann, also wurde nichts gespeichert. wähle ein anderes Ziel.

journal.window.backup.copy.destination.edit.refusals.timeout = das Ziel hat nicht rechtzeitig geantwortet, also wurde nichts gespeichert. prüfe Repository und Zugangsdaten, dann versuch es noch einmal.

journal.window.backup.copy.destination.edit.refusals.unreachable = das Ziel ließ sich nicht öffnen, also wurde nichts gespeichert. prüfe das Repository und die Zugangsdaten, dann versuch es noch einmal.

journal.window.backup.copy.destination.edit.saved.credentials = gespeichert. die neuen Zugangsdaten öffnen deine Sicherung.

journal.window.backup.copy.destination.edit.saved.existing = gespeichert. dein Journal kann den vorhandenen Sicherungsspeicher öffnen und nutzt ihn. beim Speichern wird nicht geprüft, ob eine vollständige Kopie darin liegt; behalte also jede andere Kopie.

journal.window.backup.copy.destination.edit.saved.new = gespeichert. dort war noch keine Sicherung, also hat dein Journal eine neue eingerichtet.

journal.window.backup.copy.destination.field.labels.access.key.id = Zugriffsschlüssel-ID

journal.window.backup.copy.destination.field.labels.b2.application.key = Anwendungsschlüssel

journal.window.backup.copy.destination.field.labels.b2.key.id = Schlüssel-ID

journal.window.backup.copy.destination.field.labels.backend = Speichertyp

journal.window.backup.copy.destination.field.labels.repository = Repository

journal.window.backup.copy.destination.field.labels.secret.access.key = geheimer Zugriffsschlüssel

journal.window.backup.copy.destination.modes.byo.desc = dein Bucket, deine Zugangsdaten. der Standard.

journal.window.backup.copy.destination.modes.byo.note = { $slot1 } ist daran nie beteiligt.

journal.window.backup.copy.destination.modes.byo.title = dein eigenes

journal.window.backup.copy.destination.modes.hosted.cta = Sicherung einrichten →

journal.window.backup.copy.destination.modes.hosted.desc = { $slot1 } betreibt den Teil außerhalb des Geräts für dich.

journal.window.backup.copy.destination.modes.hosted.note = { $slot1 } speichert nur eine Kopie, die vor der Übertragung auf deinem Gerät verschlüsselt wird.

journal.window.backup.copy.destination.modes.hosted.title = von { $slot1 } betrieben

journal.window.backup.copy.destination.object.lock.summary = Hinweise zur Bucket-Einrichtung

journal.window.backup.copy.destination.object.lock.warning = aktiviere Compliance-mode Object Lock am Bucket nicht. es verträgt sich nicht mit dem Ausdünnen der Sicherung und dem Lock-Aufräumen. brauchst du Unveränderlichkeit, verwende Governance mode.

journal.window.backup.copy.destination.reason.labels.auth.failed = das Ziel hat den Schlüssel oder die Zugangsdaten abgelehnt. prüfe die Angaben zum Ziel und versuch es noch einmal.

journal.window.backup.copy.destination.reason.labels.bucket.not.found = diese Zugangsdaten können keinen Bucket dieses Namens öffnen. prüfe, ob das Repository den Bucket-Namen nutzt, nicht den deines Speicherschlüssels. fehlt der Bucket noch, erstelle ihn zuerst bei deinem Speicheranbieter.

journal.window.backup.copy.destination.reason.labels.locked = das Ziel ist beschäftigt. versuch es gleich noch einmal.

journal.window.backup.copy.destination.reason.labels.repo.exists = Ziel ist erreichbar und schon eingerichtet.

journal.window.backup.copy.destination.reason.labels.repo.missing = Ziel ist erreichbar und muss eingerichtet werden.

journal.window.backup.copy.destination.reason.labels.timeout = das Ziel hat zu lange gebraucht, um zu antworten. versuch es gleich noch einmal.

journal.window.backup.copy.destination.reason.labels.unreachable = das Ziel war nicht erreichbar. prüfe den Speicherort der Sicherung und versuch es noch einmal.

journal.window.backup.copy.destination.repository.hint = das restic-Repository für deinen Bucket, z. B. { $slot1 }

journal.window.backup.copy.educate.stakes = du brauchst deinen Wiederherstellungsschlüssel und entweder die Speicherangaben oder eine Anmeldung am Diensteportal. ohne den Schlüssel kann niemand deine Sicherung wiederherstellen, auch { $slot1 } nicht.

journal.window.backup.copy.error.intro = das konnte nicht abgeschlossen werden. versuch es noch einmal, und falls es erneut passiert, hol dir Hilfe.

journal.window.backup.copy.hosted.location.detail.summary = exakter Speicherort

journal.window.backup.copy.hosted.location.label = Speicher, den { $slot1 } betreibt

journal.window.backup.copy.hosted.manage.label = deine Sicherung im Diensteportal verwalten →

journal.window.backup.copy.hosted.open.portal = Diensteportal öffnen

journal.window.backup.copy.hosted.setup.hint = damit richtest du die verschlüsselte Sicherung von { $slot1 } ein. aktiviere sie im Diensteportal, das sich öffnet, und komm zurück. dein Journal bleibt auf deinem Gerät. nur die verschlüsselte Kopie geht an den von { $slot2 } betriebenen Speicher. { $slot3 } kann sie nie lesen.

journal.window.backup.copy.intro.bullets.item1 = auf deinem Gerät verschlüsselt, bevor es das Gerät verlässt

journal.window.backup.copy.intro.bullets.item2 = optional, immer

journal.window.backup.copy.intro.bullets.item3 = jederzeit löschen

journal.window.backup.copy.intro.optional = dein Journal liegt auf deinem Gerät; die Sicherung ist optional.

journal.window.backup.copy.intro.steps = du speicherst einen Wiederherstellungsschlüssel und wählst, wo die verschlüsselte Sicherung liegt. zum Wiederherstellen brauchst du ihn und noch etwas: deine Speicherangaben oder eine Anmeldung am Diensteportal, wenn { $slot1 } deinen Speicher betreibt.

journal.window.backup.copy.intro.subtitle = mach eine verschlüsselte Kopie deines Journals an einem sicheren Ort. nur du kannst sie lesen.

journal.window.backup.copy.intro.title = verschlüsselte Sicherung

journal.window.backup.copy.key.clipboard.caveat = das Kopieren legt deinen Wiederherstellungsschlüssel in die Zwischenablage. leere sie nach dem Speichern.

journal.window.backup.copy.key.continue = fortfahren

journal.window.backup.copy.key.copy.failed = Wiederherstellungsschlüssel nicht kopiert. speichere ihn als Datei oder schreib ihn vor dem Fortfahren auf.

journal.window.backup.copy.key.copy.label = kopieren

journal.window.backup.copy.key.pm.caution = speichere deinen Wiederherstellungsschlüssel nur in einem Passwortmanager, dem du vertraust. { $slot1 } empfiehlt keinen bestimmten.

journal.window.backup.copy.key.save.failed = dein Wiederherstellungsschlüssel ließ sich nicht speichern. kopiere oder notiere ihn vor dem Fortfahren.

journal.window.backup.copy.key.save.key = Wiederherstellungsschlüssel speichern

journal.window.backup.copy.key.theft.honesty = wer deinen Wiederherstellungsschlüssel hat, kann alles in deiner Sicherung lesen. bewahre ihn auf wie ein Hauptpasswort.

journal.window.backup.copy.management.destructive.action = Sicherung ausschalten und löschen

journal.window.backup.copy.management.destructive.caption = damit löschst du deine verschlüsselte Sicherung und stoppst neue Sicherungen. dein Journal bleibt unverändert.

journal.window.backup.copy.management.pause.caption = stoppt Sicherungen, Stichproben, Aufräumen und Medienauslagerung, bis du die Sicherung fortsetzt. deine Sicherung, Schlüssel und Verlauf bleiben, wie sie sind.

journal.window.backup.copy.management.pause.title = Sicherung pausieren

journal.window.backup.copy.management.paused.body = keine Sicherungen laufen, bis du sie fortsetzt. deine Sicherung bleibt, wie sie war.

journal.window.backup.copy.management.paused.hosted.note = Pausieren schaltet die verschlüsselte Sicherung im Diensteportal nicht aus.

journal.window.backup.copy.management.paused.title = Sicherung ist pausiert

journal.window.backup.copy.management.retention.hint = dein Journal behält die neueste Kopie aus jeder Stunde, jedem Tag, jeder Woche und jedem Monat bis zu diesen Zahlen. das Aufräumen kann den Rest entfernen.

journal.window.backup.copy.management.retention.labels.daily = täglich

journal.window.backup.copy.management.retention.labels.hourly = stündlich

journal.window.backup.copy.management.retention.labels.monthly = monatlich

journal.window.backup.copy.management.retention.labels.weekly = wöchentlich

journal.window.backup.copy.management.rotate.confirm.action = Schlüssel ersetzen

journal.window.backup.copy.management.rotate.confirm.body = speichere und bestätige den neuen Schlüssel auf dem nächsten Bildschirm, bevor du den Bildschirm verlässt. sobald der alte Schlüssel ersetzt ist, kann keiner der beiden Schlüssel dein Journal auf einem neuen Computer wiederherstellen, bis deine nächste Sicherung abgeschlossen ist. falls die Sicherung pausiert ist, setze sie fort, um eine zu erstellen.

journal.window.backup.copy.management.rotate.confirm.cancel = aktuellen Schlüssel behalten

journal.window.backup.copy.management.rotate.confirm.title = deinen Wiederherstellungsschlüssel ersetzen?

journal.window.backup.copy.management.rotate.key.caption = sobald du deinen Schlüssel ersetzt, kann der alte deine Sicherung nicht mehr wiederherstellen. du brauchst ihn nicht, um hier einen neuen zu erstellen. deine Sicherung bleibt intakt, und die nächste fügt nur hinzu, was neu ist. falls in einem früheren Speicher noch eine liegt, behalte den Schlüssel von damals.

journal.window.backup.copy.management.rotate.key.summary = Wiederherstellungsschlüssel ersetzen

journal.window.backup.copy.management.status.labels.backup.attempt.unknown = der jüngste Sicherungsversuch ist nicht bekannt.

journal.window.backup.copy.management.status.labels.backup.history.note = das ist ein früheres Ergebnis. es bestätigt nicht, was an deinem aktuellen Sicherungsziel gespeichert ist oder ob es überprüft wurde.

journal.window.backup.copy.management.status.labels.backup.history.unknown = die letzte erfolgreiche Sicherung ist nicht bekannt.

journal.window.backup.copy.management.status.labels.destination = wo deine Sicherung liegt

journal.window.backup.copy.management.status.labels.disabled = aus

journal.window.backup.copy.management.status.labels.enabled = an

journal.window.backup.copy.management.status.labels.last.backup = jüngster Sicherungsversuch

journal.window.backup.copy.management.status.labels.last.prune = letztes Aufräumen

journal.window.backup.copy.management.status.labels.last.successful.backup = letzte erfolgreiche Sicherung

journal.window.backup.copy.management.status.labels.last.verification = letzte Stichprobe

journal.window.backup.copy.management.status.labels.not.available = noch nicht verfügbar

journal.window.backup.copy.management.status.labels.not.yet = noch nicht

journal.window.backup.copy.management.status.labels.retention = wie viele Kopien behalten werden

journal.window.backup.copy.management.status.labels.setup = Wiederherstellungsschlüssel einrichten

journal.window.backup.copy.management.teardown.cancel.action = Sicherung behalten

journal.window.backup.copy.management.teardown.confirm.action = Sicherung löschen

journal.window.backup.copy.management.teardown.confirm.prompt = tippe zur Bestätigung delete ein

journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead = dein Journal konnte nicht prüfen, ob ältere Originale nur in dieser Sicherung liegen. es prüft erneut, bevor es etwas löscht, und stoppt, falls möglicherweise welche nur dort liegen oder es weiter nicht prüfen kann. sonst löscht dies deine verschlüsselte Sicherung endgültig und stoppt neue Sicherungen. dein Journal bleibt unverändert. das Löschen hier ändert im Diensteportal nichts.

journal.window.backup.copy.management.teardown.gate.hosted.zero.lead = damit löschst du deine verschlüsselte Sicherung endgültig und stoppst neue Sicherungen. dein Journal bleibt unverändert. durch das Löschen dieser Sicherung hier ändert sich im Diensteportal nichts.

journal.window.backup.copy.management.teardown.gate.unavailable.lead = dein Journal konnte nicht prüfen, ob ältere Originale nur in dieser Sicherung liegen. es prüft vor dem Löschen erneut und stoppt, falls welche möglicherweise nur dort liegen oder es weiter nicht prüfen kann. sonst löscht dies deine verschlüsselte Sicherung und stoppt neue Sicherungen; ältere Versionen oder gesperrte Kopien können bei deinem Speicheranbieter bleiben, bis du sie dort entfernst. dein Journal bleibt unverändert.

journal.window.backup.copy.management.teardown.gate.zero.lead = damit löschst du deine verschlüsselte Sicherung und stoppst neue Sicherungen. ältere Versionen oder gesperrte Kopien können bei deinem Speicheranbieter bleiben, bis du sie dort entfernst. dein Journal bleibt unverändert.

journal.window.backup.copy.management.teardown.hosted.done = die Sicherung ist ausgeschaltet und gelöscht. verwalte die verschlüsselte Sicherung im Diensteportal.

journal.window.backup.copy.management.teardown.restore.first.action = zuerst ältere Originale wiederherstellen

journal.window.backup.copy.offload.action.error = die Medienauslagerung konnte das nicht abschließen. versuch es noch einmal und hol dir Hilfe, falls es erneut passiert.

journal.window.backup.copy.offload.actions.check.preparation = Vorbereitung prüfen

journal.window.backup.copy.offload.actions.disable = Medienauslagerung ausschalten

journal.window.backup.copy.offload.actions.enable = Medienauslagerung einschalten

journal.window.backup.copy.offload.actions.prepare = Kopien vorbereiten

journal.window.backup.copy.offload.actions.restore.day = diesen Tag wiederherstellen

journal.window.backup.copy.offload.actions.review.originals = Originale prüfen

journal.window.backup.copy.offload.actions.save = Grenzwerte speichern

journal.window.backup.copy.offload.backup.only.label = nur in der Sicherung gespeichert

journal.window.backup.copy.offload.disable.note = ältere Originale werden nicht mehr zum Entfernen aufgelistet. ältere Originale, die bereits in der Sicherung liegen, bleiben dort, wo sie sind.

journal.window.backup.copy.offload.enable.hint = wähle, wie viel ältere Medien den Computer deines Journals verlassen können, sobald eine Sicherungsstichprobe bestanden ist.

journal.window.backup.copy.offload.help.budget.gb = maximaler Speicherplatz auf dem Computer deines Journals für Originalmedien (Audio, Video und Bildschirmbilder), bevor ältere gesicherte Originale zum Entfernen aufgeführt werden.

journal.window.backup.copy.offload.help.floor.gb = Speicherplatz, der auf dem Laufwerk deines Journals mindestens frei bleiben soll.

journal.window.backup.copy.offload.invalid.limits = gib für jeden Grenzwert eine positive Zahl ein, dann speichere erneut.

journal.window.backup.copy.offload.labels.budget.gb = Budget für Originalmedien

journal.window.backup.copy.offload.labels.budget.short = Budget

journal.window.backup.copy.offload.labels.days = ausgelagerte Tage

journal.window.backup.copy.offload.labels.device.free = freier Speicherplatz

journal.window.backup.copy.offload.labels.device.total = gesamter Speicherplatz

journal.window.backup.copy.offload.labels.floor.gb = Untergrenze für freien Speicherplatz

journal.window.backup.copy.offload.labels.floor.short = Untergrenze

journal.window.backup.copy.offload.labels.known = bisher gezählt

journal.window.backup.copy.offload.labels.last.completed = zuletzt abgeschlossen

journal.window.backup.copy.offload.labels.last.offload = letzte Auslagerung

journal.window.backup.copy.offload.labels.last.restore = letzte Wiederherstellung

journal.window.backup.copy.offload.labels.last.verify = letzte Stichprobe

journal.window.backup.copy.offload.labels.raw.media = Originalmedien auf dem Computer deines Journals

journal.window.backup.copy.offload.labels.under.one.mb = unter 1 { $slot1 }

journal.window.backup.copy.offload.labels.under.one.mib = unter 1 { $slot1 }

journal.window.backup.copy.offload.messages.degraded = ein Teil des Verzeichnisses deiner Sicherung war nicht lesbar. diese Tage können mehr enthalten als angezeigt.

journal.window.backup.copy.offload.messages.empty.days = noch keine ausgelagerten Medien.

journal.window.backup.copy.offload.messages.incomplete = einige Summen der Medien sind nicht verfügbar.

journal.window.backup.copy.offload.messages.saved = gespeichert

journal.window.backup.copy.offload.not.ready = schalte die verschlüsselte Sicherung ein und bestätige deinen Wiederherstellungsschlüssel vor der Medienauslagerung.

journal.window.backup.copy.offload.paused.enable.note = setze die Sicherung fort, um die Medienauslagerung einzuschalten.

journal.window.backup.copy.offload.paused.note = die Medienauslagerung ist mit der Sicherung pausiert. keine Medien verlassen den Computer deines Journals, bis du die Sicherung fortsetzt.

journal.window.backup.copy.offload.preparation.checking = Vorbereitung wird geprüft…

journal.window.backup.copy.offload.preparation.failed = Vorbereitung braucht Aufmerksamkeit. sieh dir das letzte Ergebnis der Auslagerung an.

journal.window.backup.copy.offload.preparation.finished = sieh dir das letzte Ergebnis der Auslagerung und die vorgeschlagenen Originale an.

journal.window.backup.copy.offload.preparation.pending = ein endgültiges Ergebnis ist nicht verfügbar. prüfe erneut.

journal.window.backup.copy.offload.preparation.unavailable = die Vorbereitung lässt sich gerade nicht bestätigen. prüfe erneut, bevor du eine weitere startest.

journal.window.backup.copy.offload.prepare.hint = bereite verschlüsselte Kopien zur Prüfung vor. wähle in der Ansicht Originale, welche Originale du entfernst.

journal.window.backup.copy.offload.reason.unavailable = der Grund ist hier nicht verfügbar.

journal.window.backup.copy.offload.restore.reason.labels.archive.unbound = dein Journal kann nicht erkennen, in welcher Sicherung manche Dateien liegen, daher wurden sie nicht wiederhergestellt.

journal.window.backup.copy.offload.restore.reason.labels.auth.failed = der Schlüssel, den dein Journal verwendet, konnte deine Sicherung nicht öffnen.

journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready = deine Sicherung ist nicht eingerichtet, daher kann nichts daraus wiederhergestellt werden.

journal.window.backup.copy.offload.restore.reason.labels.failed = die Medienwiederherstellung hat gestoppt, bevor sie fertig war.

journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space = der Computer deines Journals braucht mehr freien Speicherplatz, bevor Medien wiederhergestellt werden.

journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded = ein Teil des Datensatzes darüber, was in deiner Sicherung liegt, konnte nicht gelesen werden, daher kann dein Journal nicht erkennen, was wiederhergestellt werden soll.

journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed = die Sicherungskopie der Medien, die eine frühere Version deines Journals ausgelagert hat, ließ sich nicht lesen und wurde nicht wiederhergestellt.

journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held = Medien, die eine frühere Version deines Journals auslagerte, ließen sich nicht gegen deine Sicherung prüfen und wurden nicht wiederhergestellt.

journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed = die Sicherungskopie der Medien, die eine frühere Version deines Journals ausgelagert hat, passte nicht zu ihrem Datensatz und wurde nicht wiederhergestellt.

journal.window.backup.copy.offload.restore.reason.labels.locked = dein Journal oder deine Sicherung war beschäftigt, daher hat die Medienwiederherstellung gestoppt. versuch es in ein paar Minuten noch einmal, und falls es erneut passiert, hol dir Hilfe.

journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore = die Medienwiederherstellung wurde abgeschlossen, aber eine Datei fehlte noch.

journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore = für diesen Tag gibt es nichts wiederherzustellen.

journal.window.backup.copy.offload.restore.reason.labels.repo.missing = dein Journal konnte deine Sicherung am Ziel nicht finden.

journal.window.backup.copy.offload.restore.reason.labels.restore.conflict = eine andere Datei liegt schon dort, wo ein Teil dieser Medien hingehört, deshalb wurde die Datei dort behalten und die Sicherungskopie nicht wiederhergestellt.

journal.window.backup.copy.offload.restore.reason.labels.restore.held = dein Journal konnte mit der Medienwiederherstellung nicht fortfahren.

journal.window.backup.copy.offload.restore.reason.labels.restore.not.published = einige Medien ließen sich diesmal nicht in dein Journal zurückbringen, und an ihre Stelle kam nichts. versuch es später noch einmal.

journal.window.backup.copy.offload.restore.reason.labels.segment.missing = die Aufnahme, zu der manche Dateien gehören, ist nicht mehr in deinem Journal, daher wurden sie nicht wiederhergestellt.

journal.window.backup.copy.offload.restore.reason.labels.timeout = deine Sicherung hat zu lange nicht geantwortet, daher hat die Medienwiederherstellung gestoppt.

journal.window.backup.copy.offload.restore.reason.labels.verification.failed = wiederhergestellte Medien passten nicht zur Prüfsumme der Sicherung.

journal.window.backup.copy.offload.restore.report.dispositions.already.present = schon in deinem Journal

journal.window.backup.copy.offload.restore.report.dispositions.conflict = vorhandene Datei behalten

journal.window.backup.copy.offload.restore.report.dispositions.published = wiederhergestellt

journal.window.backup.copy.offload.restore.report.dispositions.unattempted = nicht versucht

journal.window.backup.copy.offload.restore.report.dispositions.unverified = Ergebnis unbestätigt

journal.window.backup.copy.offload.restore.report.files = Dateiergebnisse

journal.window.backup.copy.offload.restore.report.held = braucht noch Aufmerksamkeit

journal.window.backup.copy.offload.result.labels.error = nicht gelungen

journal.window.backup.copy.offload.result.labels.ok = abgeschlossen

journal.window.backup.copy.offload.result.labels.partial = teilweise abgeschlossen

journal.window.backup.copy.offload.result.labels.skipped = nicht gelaufen

journal.window.backup.copy.offload.result.labels.stalled = nicht abgeschlossen

journal.window.backup.copy.offload.result.labels.unknown = Ergebnis nicht verfügbar

journal.window.backup.copy.offload.stakes = danach hält deine Sicherung die einzige Kopie deiner älteren Tage. verlierst du deinen Wiederherstellungsschlüssel, holt sie niemand zurück, nicht einmal { $slot1 }.

journal.window.backup.copy.offload.stakes.v2 = die Medienauslagerung listet dann ältere Originale in der Ansicht Originale auf. vom Computer deines Journals wird nichts entfernt, bis du es dort genehmigst. danach hält deine verschlüsselte Sicherung die einzige Kopie, und nur dein Wiederherstellungsschlüssel kann sie öffnen.

journal.window.backup.copy.offload.stall.reason.labels.archive.failed = die Medienauslagerung konnte ältere Originale nicht zu deiner Sicherung hinzufügen.

journal.window.backup.copy.offload.stall.reason.labels.backup.failing = für die Medienauslagerung ist eine aktuelle, erfolgreiche verschlüsselte Sicherung nötig.

journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready = verschlüsselte Sicherung muss die Einrichtung beenden, bevor die Medienauslagerung laufen kann.

journal.window.backup.copy.offload.stall.reason.labels.confirm.failed = die Medienauslagerung konnte nicht bestätigen, was in deiner Sicherung liegt.

journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed = die Medienauslagerung konnte deine Sicherung nicht lesen.

journal.window.backup.copy.offload.stall.reason.labels.locked = die Medienauslagerung wartet, bis die Sicherungswartung fertig ist.

journal.window.backup.copy.offload.stall.reason.labels.unexpected.error = etwas Unerwartetes hat die Medienauslagerung gestoppt.

journal.window.backup.copy.offload.stall.reason.labels.verification.failed = die letzte Sicherungsstichprobe ist fehlgeschlagen. die Medienauslagerung wartet auf eine bestandene.

journal.window.backup.copy.offload.stall.reason.labels.verification.missing = vor der Medienauslagerung muss eine Sicherungsstichprobe bestanden sein.

journal.window.backup.copy.offload.stall.reason.labels.verification.overdue = eine Sicherungsstichprobe ist überfällig. die Medienauslagerung wartet auf eine neue.

journal.window.backup.copy.offload.stalled.lead = die Auslagerung konnte nicht abgeschlossen werden.

journal.window.backup.copy.offload.title = Medienauslagerung

journal.window.backup.copy.offload.unavailable.lead = der Auslagerungsstatus kann gerade nicht gelesen werden.

journal.window.backup.copy.offload.unsupported = Medienauslagerung ist für dieses Journal nicht verfügbar.

journal.window.backup.copy.offload.verification.integrity.failed = die Sicherungskopie hat die Integritätsprüfung nicht bestanden und könnte beschädigt sein.

journal.window.backup.copy.operation.reason.labels.auth.failed = dieser Wiederherstellungsschlüssel hat die Sicherung nicht entsperrt. prüfe zuerst den Schlüssel, dann die Angaben zum Ziel.

journal.window.backup.copy.operation.reason.labels.backup.busy = eine andere Sicherungsaufgabe läuft schon. versuch es in einem Moment noch einmal.

journal.window.backup.copy.operation.reason.labels.backup.not.confirmed = bestätige deinen Wiederherstellungsschlüssel vor dem Einschalten der Sicherung.

journal.window.backup.copy.operation.reason.labels.backup.only.held = deine Sicherung hält die einzige Kopie einiger deiner Medien. nichts wurde an ihr geändert. stelle zuerst alles wieder her, dann versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.backup.only.unplaced = deine Sicherung enthält die einzige Kopie älterer Medien, die keiner Aufnahme in deinem Journal zugeordnet werden können; sie lassen sich nicht wiederherstellen, und an der Sicherung wurde nichts geändert. wurde dein Journal verschoben oder kopiert, hole fehlende Tage zurück und versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.backup.operation.failed = das konnte nicht abgeschlossen werden. versuch es noch einmal, und falls es erneut passiert, hol dir Hilfe.

journal.window.backup.copy.operation.reason.labels.backup.paused = Sicherung ist pausiert. setze sie fort, dann versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.backup.unavailable = der Sicherungsdienst war nicht erreichbar. starte ihn, dann versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.body.rebuild.failed = dein Journal wurde wiederhergestellt, doch der Körperverlauf ließ sich daraus nicht neu aufbauen. die Wiederherstellung blieb offen.

journal.window.backup.copy.operation.reason.labels.broker.error = verschlüsselte Sicherung lieferte keine nutzbaren Einstellungen. versuch es gleich noch einmal.

journal.window.backup.copy.operation.reason.labels.broker.unreachable = die verschlüsselte Sicherung war nicht erreichbar. prüfe deine Verbindung, dann versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.cleanup.pending = es ließ sich nicht bestätigen, dass die Sicherungsaufgabe gestoppt ist. andere Sicherungsaktionen warten.

journal.window.backup.copy.operation.reason.labels.destination.unsupported = die Einstellungen deiner Sicherung sind unvollständig, daher kann dein Journal die Sicherung nicht erreichen, und an der Sicherung wurde nichts geändert. hol dir dabei Hilfe.

journal.window.backup.copy.operation.reason.labels.expired = die Freigabe hat zu lange gedauert. versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.failed = das konnte nicht abgeschlossen werden. versuch es noch einmal, und falls es erneut passiert, hol dir Hilfe.

journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive = schalte die verschlüsselte Sicherung im Diensteportal ein, dann versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.incomplete = die Sicherungsaktion wurde nicht fertig. du kannst es noch einmal versuchen.

journal.window.backup.copy.operation.reason.labels.integrity.failed = dein Journal wurde wiederhergestellt, aber die Sicherungskopie hat die Integritätsprüfung nicht bestanden und ist möglicherweise beschädigt.

journal.window.backup.copy.operation.reason.labels.integrity.unverified = dein Journal wurde wiederhergestellt, aber die Prüfung danach konnte nicht bestätigen, dass die Sicherung unversehrt ist.

journal.window.backup.copy.operation.reason.labels.invalid.config.value = verwende nichtnegative ganze Zahlen, dann speichere erneut.

journal.window.backup.copy.operation.reason.labels.invalid.key = dieser Wiederherstellungsschlüssel entsperrt die Sicherung nicht. gib ihn aus deiner gespeicherten Kopie erneut ein.

journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state = beende diesen Einrichtungsschritt der Sicherung, dann versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.invalid.request.value = prüfe die Angaben zum Ziel und versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.locked = das Ziel ist beschäftigt. versuch es gleich noch einmal.

journal.window.backup.copy.operation.reason.labels.malformed = die Antwort konnte nicht gelesen werden. aktualisiere dein Journal, dann versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.missing.required.field = füll die Pflichtfelder aus, dann versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.network.error = das Diensteportal war nicht erreichbar. prüfe deine Verbindung, dann versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.offload.record.unavailable = das Verzeichnis der ausgelagerten Medien in deiner Sicherung fehlt oder ist unlesbar. deine Sicherung blieb unverändert. wurde dein Journal verschoben oder kopiert, hol den Ordner health zurück und versuch es erneut.

journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch = das passt nicht zu deinem Wiederherstellungsschlüssel. gib ihn aus deiner gespeicherten Kopie erneut ein.

journal.window.backup.copy.operation.reason.labels.repo.missing = an diesem Ziel wurde kein Sicherungs-Repository gefunden.

journal.window.backup.copy.operation.reason.labels.repository.unsupported = das Repository muss mit { $slot1 } oder { $slot2 } beginnen, passend zum gewählten Speichertyp (zum Beispiel { $slot3 } oder { $slot4 }).

journal.window.backup.copy.operation.reason.labels.restore.prepare.expired = die Freigabe hat zu lange gedauert. versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid = die Sicherungsliste konnte nicht gelesen werden, oder diese Sicherung fehlt dort. versuch es erneut.

journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous = mehr als eine Sicherung passte, daher wurde keine wiederhergestellt. versuch es erneut.

journal.window.backup.copy.operation.reason.labels.storage.unreached = das Ausschalten und Löschen deiner Sicherung wurde gestoppt, und dieser Versuch hat nichts gelöscht. versuch es noch einmal. falls es weiter stoppt, prüfe deine Verbindung und den Speicher deiner Sicherung.

journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable = das Sicherungsprogramm, das zu deinem Journal gehört, kann nicht verwendet werden, daher wurde an der Sicherung nichts geändert. starte den Computer deines Journals neu und versuch es noch einmal. hilft das nicht, installiere dein Journal neu.

journal.window.backup.copy.operation.reason.labels.timeout = das Ziel hat zu lange gebraucht, um zu antworten. versuch es gleich noch einmal.

journal.window.backup.copy.phase.labels.cleanup.pending = Sicherung braucht Aufmerksamkeit

journal.window.backup.copy.phase.labels.degraded = wiederhergestellt, aber nicht überprüft

journal.window.backup.copy.phase.labels.done = fertig

journal.window.backup.copy.phase.labels.empty = noch nicht eingerichtet

journal.window.backup.copy.phase.labels.error = nicht abgeschlossen

journal.window.backup.copy.phase.labels.loading = wird geladen…

journal.window.backup.copy.phase.labels.refused = Wiederherstellung war nicht verfügbar

journal.window.backup.copy.phase.labels.restoring = dein Journal wird wiederhergestellt…

journal.window.backup.copy.phase.labels.rotating = neuer Wiederherstellungsschlüssel wird erstellt…

journal.window.backup.copy.phase.labels.setting.up = deine Sicherung wird eingerichtet…

journal.window.backup.copy.phase.labels.tearing.down = wird zuerst geprüft, dann ausgeschaltet…

journal.window.backup.copy.restore.expectation = eine große Wiederherstellung kann eine Weile dauern. du kannst diese Seite offen lassen, während sie läuft.

journal.window.backup.copy.restore.hosted.byo.desc = dein eigener Speicher, mit den Zugangsdaten, die du angibst.

journal.window.backup.copy.restore.hosted.choose.lane = wo ist die verschlüsselte Kopie, aus der du wiederherstellst?

journal.window.backup.copy.restore.hosted.errors.auth.failed = dieser Wiederherstellungsschlüssel entsperrt die Sicherung nicht. prüfe den Schlüssel, dann melde dich erneut an.

journal.window.backup.copy.restore.hosted.errors.cancelled = Wiederherstellung abgebrochen. du kannst es erneut versuchen.

journal.window.backup.copy.restore.hosted.key.label = dein Wiederherstellungsschlüssel

journal.window.backup.copy.restore.hosted.key.reassurance = dieses Journal nutzt deinen Schlüssel und sendet ihn nie an { $slot1 }.

journal.window.backup.copy.restore.hosted.operated.desc = Speicher, den { $slot1 } betreibt, erreichbar über das Diensteportal.

journal.window.backup.copy.restore.hosted.popup.preflight.failed = das Anmeldungsfenster hat sich nicht geöffnet. versuch es noch einmal und prüfe, ob dein Browser es blockiert hat.

journal.window.backup.copy.restore.hosted.primary = zum Wiederherstellen anmelden →

journal.window.backup.copy.restore.hosted.state.b = wartet auf deine Freigabe der Wiederherstellung im Diensteportal…

journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired = { $slot1 } hat diese Kopie 30 Tage nach dem Ende der verschlüsselten Sicherung gelöscht.

journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup = { $slot1 } hält keine verschlüsselte Kopie für die Anmeldung, die du verwendet hast.

journal.window.backup.copy.restore.hosted.status.retryable = da ist etwas schiefgelaufen. du kannst es noch einmal versuchen.

journal.window.backup.copy.service.name = verschlüsselte Sicherung

journal.window.backup.copy.status.last.backup.never.run = keine abgeschlossene Sicherung auf dem Computer deines Journals verzeichnet

journal.window.backup.detail.bin.directory = aktuelle Programmdatei ist nicht in einem { $bin_directory }-Verzeichnis

journal.window.backup.detail.bin.parent = aktuelle Programmdatei hat kein übergeordnetes Verzeichnis

journal.window.backup.detail.package.root = Stammverzeichnis des Pakets nicht gefunden

journal.window.backup.detail.path.line.break = Journal-Pfad enthält einen Zeilenumbruch

journal.window.backup.erasure.paused.count = { $things_quantity ->
        [one] 1 endgültig gelöschtes Element wird erst aus deinen Sicherungen entfernt, wenn du die Sicherung fortsetzt.
       *[other] { $things } endgültig gelöschte Elemente werden erst aus deinen Sicherungen entfernt, wenn du die Sicherung fortsetzt.
    }

journal.window.backup.erasure.running.count = { $things_quantity ->
        [one] 1 endgültig gelöschtes Element wird aus deinen Sicherungen entfernt…
       *[other] { $things } endgültig gelöschte Elemente werden aus deinen Sicherungen entfernt…
    }

journal.window.backup.link.label.backup.details.in.health = Sicherungsdetails im Zustand →

journal.window.backup.link.label.backup.details.in.status = Sicherungsdetails unter Status →

journal.window.backup.link.label.open.export = Export öffnen

journal.window.backup.notice.failure.auth.failed = der Schlüssel deines Journals konnte die Sicherung an deinem Sicherungsziel nicht entsperren. öffne die Sicherung zum Prüfen.

journal.window.backup.notice.failure.binding.invalid = Verknüpfung deines Journals zur verschlüsselten Sicherung abgelehnt. öffne die Sicherung für Einzelheiten.

journal.window.backup.notice.failure.broker.unreachable = die verschlüsselte Sicherung war nicht erreichbar. öffne die Sicherung für Einzelheiten.

journal.window.backup.notice.failure.hosted.entitlement.inactive = die verschlüsselte Sicherung ist im Diensteportal nicht eingeschaltet. öffne die Sicherung für Einzelheiten.

journal.window.backup.notice.failure.locked = dein Sicherungsziel war mit der Sicherungswartung beschäftigt. öffne die Sicherung für Einzelheiten.

journal.window.backup.notice.failure.rclone.unavailable = der verschlüsselten Sicherung fehlt ein Teil, den sie braucht, wo dein Journal läuft. öffne die Sicherung für Einzelheiten.

journal.window.backup.notice.failure.repo.missing = an deinem Sicherungsziel wurde keine Sicherung gefunden. öffne die Sicherung, um sie zu prüfen.

journal.window.backup.notice.failure.repository.unsupported = das Repository in deinen Sicherungseinstellungen passt nicht zu seinem Speicher. öffne die Sicherung, um es zu ändern.

journal.window.backup.notice.failure.restic.unavailable = die verschlüsselte Sicherung kann nicht laufen, wo dein Journal läuft. öffne die Sicherung für Einzelheiten.

journal.window.backup.notice.failure.timeout = dem letzten Versuch ist die Zeit ausgegangen. öffne die Sicherung für Einzelheiten.

journal.window.backup.notice.failure.unknown = der letzte Versuch ist mit einem Fehler gestoppt. öffne die Sicherung für Einzelheiten.

journal.window.backup.notice.recovery.complete = der letzte Sicherungsversuch ist fertig. öffne die Sicherung für Einzelheiten.

journal.window.backup.notice.recovery.incomplete = der letzte Sicherungsversuch ist fertig, aber ein Teil deines Journals ließ sich nicht lesen. öffne die Sicherung für Einzelheiten.

journal.window.backup.notice.title.cleared = Sicherung funktioniert wieder

journal.window.backup.notice.title.raised = Sicherung ist wiederholt nicht gelungen

journal.window.backup.offload.capacity.suggested = vorgeschlagen: { $suggested_size }

journal.window.backup.offload.days.show.all = { $days_quantity ->
        [one] { $days } Tag anzeigen
       *[other] alle { $days } Tage anzeigen
    }

journal.window.backup.offload.restore.capacity.expectation = { $restore_size } wird aus deiner Sicherung wiederhergestellt. eine große Wiederherstellung kann eine Weile dauern.

journal.window.backup.offload.restore.day.accessible.name = diesen Tag wiederherstellen: { $day }

journal.window.backup.offload.restore.effects = { $files_quantity ->
    [one] Datei wiederhergestellt: { $files } · zum Computer deines Journals hinzugefügt: { $size }
   *[other] Dateien wiederhergestellt: { $files } · zum Computer deines Journals hinzugefügt: { $size }
}

journal.window.backup.response.backup.refusal.a.backup.can.t.start.because = eine Sicherung kann nicht starten, weil der Hintergrunddienst deines Journals nicht läuft. starte den Computer deines Journals neu und versuch es noch einmal. bleibt das so, hol dir Hilfe.

journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set = eine Sicherung konnte dort nicht eingerichtet werden. nichts wurde gespeichert.

journal.window.backup.response.backup.refusal.a.required.field.is.missing = ein erforderliches Feld fehlt.

journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on = Sicherung lässt sich nicht einschalten, bis du deinen Wiederherstellungsschlüssel bestätigst.

journal.window.backup.response.backup.refusal.detail.backup.is.disabled = Sicherung ist deaktiviert

journal.window.backup.response.backup.refusal.detail.backup.is.off = Sicherung ist aus

journal.window.backup.response.backup.refusal.detail.backup.is.paused = Sicherung ist pausiert

journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing = Sicherungsschlüssel fehlen

journal.window.backup.response.backup.refusal.detail.configure.a.destination.first = konfiguriere zuerst ein Ziel

journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to = gehostete Sicherung hat kein Ziel zum Ändern

journal.window.backup.response.backup.refusal.detail.invalid.region = ungültige Region

journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on = Medienauslagerung ist für dieses Journal nicht verfügbar

journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet = noch kein Wiederherstellungsschlüssel

journal.window.backup.response.backup.refusal.detail.nothing.was.saved = nichts wurde gespeichert

journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on = Sicherung auf eigenem Speicher ist nicht an

journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend = Repository muss mit dem Namen des Speichertyps beginnen

journal.window.backup.response.backup.refusal.detail.unsupported.backend = nicht unterstützter Speichertyp

journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t = einer dieser Werte konnte nicht verwendet werden.

journal.window.backup.response.backup.refusal.restore.couldn.t.start = Wiederherstellung konnte nicht starten.

journal.window.backup.response.backup.refusal.that.action.isn.t.available.in = diese Aktion ist im aktuellen Zustand nicht verfügbar.

journal.window.backup.response.backup.refusal.that.day.couldn.t.be.used = dieser Tag konnte nicht verwendet werden.

journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery = das hat nicht zu deinem Wiederherstellungsschlüssel gepasst.

journal.window.backup.response.backup.refusal.that.request.didn.t.finish = diese Anfrage wurde nicht abgeschlossen.

journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm = das ist ein anderes Repository. bestätige die Änderung, um es zu verwenden.

journal.window.backup.response.backup.refusal.that.s.already.your.destination = das ist schon dein Ziel.

journal.window.backup.response.backup.refusal.that.setting.couldn.t.be.saved = diese Einstellung konnte nicht gespeichert werden, weil ein Wert ungültig war.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.couldn = Wiederherstellung aus verschlüsselter Sicherung konnte nicht vorbereitet werden.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.didn = die Wiederherstellung aus der verschlüsselten Sicherung wurde nicht fertig.

journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted = dieses Journal ist schon mit der verschlüsselten Sicherung verknüpft, die sol pbc betreibt.

journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open = eine Sicherung dort lässt sich mit dem Schlüssel dieses Journals nicht öffnen

journal.window.backup.response.destination.result.message.backup.destination.is.reachable.and.needs = Sicherungsziel ist erreichbar und muss eingerichtet werden

journal.window.backup.response.destination.result.message.backup.repository.is.reachable = Sicherungs-Repository ist erreichbar

journal.window.backup.response.destination.result.message.could.not.reach.the.backup.destination = das Sicherungsziel konnte nicht erreicht werden

journal.window.backup.response.destination.result.message.repository.is.locked.try.again.shortly = Repository ist gesperrt; versuch es gleich noch einmal

journal.window.backup.response.destination.result.message.repository.password.was.rejected = Repository-Passwort wurde abgelehnt

journal.window.backup.response.destination.result.message.the.destination.rejected.the.credentials = das Ziel hat die Zugangsdaten abgelehnt

journal.window.backup.response.destination.result.message.these.credentials.can.t.open.a = diese Zugangsdaten können keinen Bucket mit diesem Namen öffnen

journal.window.backup.response.detail.missing.field = fehlt{ $slot1 }{ $name }

journal.window.backup.response.detail.missing.request.body = Anfragetext fehlt

journal.window.backup.response.hosted.restore.handoff.refusal.detail.a.hosted.restore.handoff.is.already = Eine Übergabe der gehosteten Wiederherstellung wird schon vorbereitet.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.has = Diese Berechtigung für die Übergabe der gehosteten Wiederherstellung ist abgelaufen.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.is = Diese Berechtigung für die Übergabe der gehosteten Wiederherstellung ist nicht gültig.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.is.not = Diese gehostete Wiederherstellungsübergabe ist für diesen Schritt nicht bereit.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.the.hosted.restore.handoff.is.no = Die gehostete Wiederherstellungsübergabe ist nicht mehr aktuell.

journal.window.backup.response.offload.change.partial = die Änderung der Medienauslagerung konnte nicht abgeschlossen werden; lade neu, bevor du es noch einmal versuchst.

journal.window.backup.response.pause.message = Sicherung ist pausiert. setz die Sicherung zuerst fort.

journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted = dein B2-Bucket verbirgt gelöschte Dateien nur, außer eine Lebenszyklusregel für den ganzen Bucket entfernt sie, daher bleiben Kopien dieser Sicherung dort, bis du eine hinzufügst oder sie selbst löschst.

journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against = dein Bucket kann Dateien gegen Löschung sperren, daher bleiben Kopien dieser Sicherung dort, bis jede Sperre endet und du diese Versionen löschst oder die eigenen Regeln deines Anbieters sie entfernen.

journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether = dein Journal konnte nicht prüfen, ob dein Speicher gelöschte Dateien behält, prüfe also Versionierung, Lebenszyklus und Sperre deines Buckets, damit du sicher bist, dass diese Sicherung weg ist.

journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of = dein Speicher behält frühere Versionen gelöschter Dateien, daher bleiben Kopien dieser Sicherung in deinem Bucket, bis du diese Versionen löschst oder die eigenen Regeln deines Anbieters sie entfernen.

journal.window.backup.response.tool.manifest.invalid = ein Teil der Installation deines Journals ist beschädigt; installiere dein Journal neu.

journal.window.backup.response.tool.manifest.missing = ein Teil der Installation deines Journals fehlt; installiere dein Journal neu.

journal.window.backup.response.tool.member.unreadable = ein Teil der Installation deines Journals konnte nicht gelesen werden; wenn es weiter passiert, installiere dein Journal neu.

journal.window.backup.response.tool.package.mismatch = die Installation deines Journals passt nicht; wenn du gerade aktualisiert hast, starte dein Journal neu, sonst installiere es neu.

journal.window.backup.response.tool.restart.update = starte dein Journal neu, um die Aktualisierung abzuschließen.

journal.window.backup.response.tool.screen.ocr.unavailable = Bildschirm-Texterkennung ist auf diesem Computer nicht verfügbar.

journal.window.backup.response.tool.unsafe.path = ein Teil der Installation deines Journals ist nicht so, wie er sein sollte; installiere dein Journal neu.

journal.window.backup.response.tool.unsupported.location = diese Kopie des Journals läuft nicht aus einem installierten Paket, daher können deren Dateien nicht geprüft werden.

journal.window.backup.response.tool.wrong.product = was hier installiert ist, ist nicht das Journal; installiere dein Journal neu.

journal.window.backup.response.tool.wrong.target = dein Journal wurde für eine andere Art von Computer gebaut; installiere die Version für diesen neu.

journal.window.backup.status.activity.active.label = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: läuft
        [rotate] Änderung des Wiederherstellungsschlüssels: läuft
        [stop] Ausschalten der Sicherung: läuft
        [restore] Wiederherstellung: läuft
        [prepare] Vorbereitung der Kopie: läuft
       *[approve] Freigabe des Archivs: läuft
    }

journal.window.backup.status.activity.active.sentence = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: läuft.
        [rotate] Änderung des Wiederherstellungsschlüssels: läuft.
        [stop] Ausschalten der Sicherung: läuft.
        [restore] Wiederherstellung: läuft.
        [prepare] Vorbereitung der Kopie: läuft.
       *[approve] Freigabe des Archivs: läuft.
    }

journal.window.backup.status.activity.cancelled.label = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: abgebrochen
        [rotate] Änderung des Wiederherstellungsschlüssels: abgebrochen
        [stop] Ausschalten der Sicherung: abgebrochen
        [restore] Wiederherstellung: abgebrochen
        [prepare] Vorbereitung der Kopie: abgebrochen
       *[approve] Freigabe des Archivs: abgebrochen
    }

journal.window.backup.status.activity.cancelled.sentence = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: abgebrochen.
        [rotate] Änderung des Wiederherstellungsschlüssels: abgebrochen.
        [stop] Ausschalten der Sicherung: abgebrochen.
        [restore] Wiederherstellung: abgebrochen.
        [prepare] Vorbereitung der Kopie: abgebrochen.
       *[approve] Freigabe des Archivs: abgebrochen.
    }

journal.window.backup.status.activity.cancelling.label = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: wird abgebrochen
        [rotate] Änderung des Wiederherstellungsschlüssels: wird abgebrochen
        [stop] Ausschalten der Sicherung: wird abgebrochen
        [restore] Wiederherstellung: wird abgebrochen
        [prepare] Vorbereitung der Kopie: wird abgebrochen
       *[approve] Freigabe des Archivs: wird abgebrochen
    }

journal.window.backup.status.activity.cancelling.sentence = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: wird abgebrochen.
        [rotate] Änderung des Wiederherstellungsschlüssels: wird abgebrochen.
        [stop] Ausschalten der Sicherung: wird abgebrochen.
        [restore] Wiederherstellung: wird abgebrochen.
        [prepare] Vorbereitung der Kopie: wird abgebrochen.
       *[approve] Freigabe des Archivs: wird abgebrochen.
    }

journal.window.backup.status.activity.cleanup.label = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: wartet auf das Aufräumen
        [rotate] Änderung des Wiederherstellungsschlüssels: wartet auf das Aufräumen
        [stop] Ausschalten der Sicherung: wartet auf das Aufräumen
        [restore] Wiederherstellung: wartet auf das Aufräumen
        [prepare] Vorbereitung der Kopie: wartet auf das Aufräumen
       *[approve] Freigabe des Archivs: wartet auf das Aufräumen
    }

journal.window.backup.status.activity.cleanup.sentence = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: wartet auf das Aufräumen.
        [rotate] Änderung des Wiederherstellungsschlüssels: wartet auf das Aufräumen.
        [stop] Ausschalten der Sicherung: wartet auf das Aufräumen.
        [restore] Wiederherstellung: wartet auf das Aufräumen.
        [prepare] Vorbereitung der Kopie: wartet auf das Aufräumen.
       *[approve] Freigabe des Archivs: wartet auf das Aufräumen.
    }

journal.window.backup.status.activity.completed.label = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: abgeschlossen
        [rotate] Änderung des Wiederherstellungsschlüssels: abgeschlossen
        [stop] Ausschalten der Sicherung: abgeschlossen
        [restore] Wiederherstellung: abgeschlossen
        [prepare] Vorbereitung der Kopie: abgeschlossen
       *[approve] Freigabe des Archivs: abgeschlossen
    }

journal.window.backup.status.activity.degraded.label = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: mit Problemen abgeschlossen
        [rotate] Änderung des Wiederherstellungsschlüssels: mit Problemen abgeschlossen
        [stop] Ausschalten der Sicherung: mit Problemen abgeschlossen
        [restore] Wiederherstellung: mit Problemen abgeschlossen
        [prepare] Vorbereitung der Kopie: mit Problemen abgeschlossen
       *[approve] Freigabe des Archivs: mit Problemen abgeschlossen
    }

journal.window.backup.status.activity.degraded.sentence = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: mit Problemen abgeschlossen.
        [rotate] Änderung des Wiederherstellungsschlüssels: mit Problemen abgeschlossen.
        [stop] Ausschalten der Sicherung: mit Problemen abgeschlossen.
        [restore] Wiederherstellung: mit Problemen abgeschlossen.
        [prepare] Vorbereitung der Kopie: mit Problemen abgeschlossen.
       *[approve] Freigabe des Archivs: mit Problemen abgeschlossen.
    }

journal.window.backup.status.activity.failed.label = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: nicht gelungen
        [rotate] Änderung des Wiederherstellungsschlüssels: nicht gelungen
        [stop] Ausschalten der Sicherung: nicht gelungen
        [restore] Wiederherstellung: nicht gelungen
        [prepare] Vorbereitung der Kopie: nicht gelungen
       *[approve] Freigabe des Archivs: nicht gelungen
    }

journal.window.backup.status.activity.failed.sentence = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: nicht gelungen.
        [rotate] Änderung des Wiederherstellungsschlüssels: nicht gelungen.
        [stop] Ausschalten der Sicherung: nicht gelungen.
        [restore] Wiederherstellung: nicht gelungen.
        [prepare] Vorbereitung der Kopie: nicht gelungen.
       *[approve] Freigabe des Archivs: nicht gelungen.
    }

journal.window.backup.status.activity.refused.label = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: konnte nicht starten
        [rotate] Änderung des Wiederherstellungsschlüssels: konnte nicht starten
        [stop] Ausschalten der Sicherung: konnte nicht starten
        [restore] Wiederherstellung: konnte nicht starten
        [prepare] Vorbereitung der Kopie: konnte nicht starten
       *[approve] Freigabe des Archivs: konnte nicht starten
    }

journal.window.backup.status.activity.refused.sentence = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: konnte nicht starten.
        [rotate] Änderung des Wiederherstellungsschlüssels: konnte nicht starten.
        [stop] Ausschalten der Sicherung: konnte nicht starten.
        [restore] Wiederherstellung: konnte nicht starten.
        [prepare] Vorbereitung der Kopie: konnte nicht starten.
       *[approve] Freigabe des Archivs: konnte nicht starten.
    }

journal.window.backup.status.activity.subscription.label = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: wartet auf den Abschluss im Diensteportal
        [rotate] Änderung des Wiederherstellungsschlüssels: wartet auf den Abschluss im Diensteportal
        [stop] Ausschalten der Sicherung: wartet auf den Abschluss im Diensteportal
        [restore] Wiederherstellung: wartet auf den Abschluss im Diensteportal
        [prepare] Vorbereitung der Kopie: wartet auf den Abschluss im Diensteportal
       *[approve] Freigabe des Archivs: wartet auf den Abschluss im Diensteportal
    }

journal.window.backup.status.activity.subscription.sentence = { $operation_kind ->
        [setup] Ersteinrichtung der Sicherung: wartet auf den Abschluss im Diensteportal.
        [rotate] Änderung des Wiederherstellungsschlüssels: wartet auf den Abschluss im Diensteportal.
        [stop] Ausschalten der Sicherung: wartet auf den Abschluss im Diensteportal.
        [restore] Wiederherstellung: wartet auf den Abschluss im Diensteportal.
        [prepare] Vorbereitung der Kopie: wartet auf den Abschluss im Diensteportal.
       *[approve] Freigabe des Archivs: wartet auf den Abschluss im Diensteportal.
    }

journal.window.backup.status.attempt.earlier.setup = beim letzten protokollierten Versuch wurden für die Sicherung ein anderes Ziel oder andere Zugangsdaten verwendet.

journal.window.backup.status.backup.off = Sicherung ist aus.

journal.window.backup.status.backup.off.superseded = Sicherung ist aus. eine andere Kopie deines Journals hat die verschlüsselte Sicherung übernommen.

journal.window.backup.status.check.result.date.known.label = { $outcome ->
        [completed] abgeschlossen, { $recorded_at }
        [failed] nicht gelungen, { $recorded_at }
        [never-recorded] kein abgeschlossener Versuch verzeichnet, { $recorded_at }
       *[could-not-run] konnte nicht laufen, { $recorded_at }
    }

journal.window.backup.status.check.result.date.known.sentence = { $outcome ->
        [completed] abgeschlossen, { $recorded_at }.
        [failed] nicht gelungen, { $recorded_at }.
        [never-recorded] kein abgeschlossener Versuch verzeichnet, { $recorded_at }.
       *[could-not-run] konnte nicht laufen, { $recorded_at }.
    }

journal.window.backup.status.check.result.date.unknown.label = { $outcome ->
        [completed] abgeschlossen, Datum ist nicht bekannt
        [failed] nicht gelungen, Datum ist nicht bekannt
        [never-recorded] kein abgeschlossener Versuch verzeichnet, Datum ist nicht bekannt
       *[could-not-run] konnte nicht laufen, Datum ist nicht bekannt
    }

journal.window.backup.status.check.result.date.unknown.sentence = { $outcome ->
        [completed] abgeschlossen, Datum ist nicht bekannt.
        [failed] nicht gelungen, Datum ist nicht bekannt.
        [never-recorded] kein abgeschlossener Versuch verzeichnet, Datum ist nicht bekannt.
       *[could-not-run] konnte nicht laufen, Datum ist nicht bekannt.
    }

journal.window.backup.status.copy.setup =
    { $state ->
        [current] diese Kopie wurde mit deinem aktuellen Ziel und deinen aktuellen Zugangsdaten für Sicherungen gespeichert.
        [earlier] diese Kopie wurde mit einem anderen Ziel oder anderen Zugangsdaten für Sicherungen gespeichert.
       *[unknown] dein Journal kann nicht feststellen, ob diese Kopie mit deinem aktuellen Ziel und deinen aktuellen Zugangsdaten gespeichert wurde.
    }

journal.window.backup.status.fact.last.check = letzte Stichprobe

journal.window.backup.status.fact.last.success = letzte erfolgreiche Kopie

journal.window.backup.status.fact.latest.attempt = letzter Versuch

journal.window.backup.status.fact.name = Sicherung

journal.window.backup.status.fact.off = aus

journal.window.backup.status.fact.on = an

journal.window.backup.status.fact.operation = Vorgang

journal.window.backup.status.last.attempt.completed.date = deine letzte Sicherung wurde abgeschlossen: { $completed_at }.

journal.window.backup.status.outcome.unknown = ist nicht bekannt

journal.window.backup.status.paused.label.date = von dir pausiert, { $paused_at }

journal.window.backup.status.paused.on.date = du hast die Sicherung pausiert ({ $paused_at }).

journal.window.backup.status.schedule.configuration =
    { $state ->
        [scheduled] automatische Sicherungen sind eingeplant.
        [off] es sind keine automatischen Sicherungen eingeplant.
       *[unknown] der Zeitplan für automatische Sicherungen ist nicht bekannt.
    }

journal.window.backup.status.visible.text.technical.details = technische Details

journal.window.backup.status.window.explanation.another.copy.of.your.journal.took = eine andere Kopie deines Journals hat die verschlüsselte Sicherung übernommen.

journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt = Sicherung ist an. der letzte Versuch ist nicht bekannt.

journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now = der Status der Sicherung ist gerade nicht verfügbar.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage = die verschlüsselte Sicherung erreicht den Speicher vom Computer deines Journals nicht.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on = die verschlüsselte Sicherung kann auf dem Computer deines Journals nicht laufen.

journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached = die verschlüsselte Sicherung war nicht erreichbar.

journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable = dein Journal bekam nicht die nötigen Einstellungen für die Sicherung.

journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on = die verschlüsselte Sicherung ist im Diensteportal nicht eingeschaltet.

journal.window.backup.status.window.explanation.it.ran.out.of.time = die Zeit ist abgelaufen.

journal.window.backup.status.window.explanation.paused.by.you.date.isn.t = von dir pausiert, Datum ist nicht bekannt

journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t = einiges von deinem Journal konnte nicht gelesen werden, daher ist die gespeicherte Kopie unvollständig.

journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open = der Sicherungsschlüssel konnte das Ziel nicht öffnen.

journal.window.backup.status.window.explanation.the.backup.lock.was.already.held = deine Sicherung war von einer anderen oder abgebrochenen Sicherungsaufgabe gesperrt.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a = das Sicherungswerkzeug ist aus einem Grund gestoppt, den es nicht genannt hat.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an = das Sicherungswerkzeug hat mit einem Fehler gestoppt.

journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check = die letzte verzeichnete Stichprobe der Sicherung ist nicht gelungen.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed = der letzte verzeichnete Sicherungsversuch ist nicht gelungen.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is = die letzte verzeichnete Sicherungskopie ist unvollständig.

journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded = der Grund wurde nicht verzeichnet.

journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings = dein Sicherungs-Repository beginnt nicht mit { $slot1 } oder { $slot2 } wie vom Speichertyp verlangt. Sicherung ist daher gestoppt. ändere das Ziel in ein Repository mit { $slot3 } oder { $slot4 }

journal.window.backup.status.window.explanation.these.are.recorded.results.they.don = das hat dein Journal festgehalten, keine neue Prüfung deiner Sicherung.

journal.window.backup.status.window.explanation.this.computer.can.t.set.up = der Computer deines Journals kann keine verschlüsselte Sicherung einrichten oder wiederherstellen.

journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted = die Verknüpfung deines Journals mit der verschlüsselten Sicherung wurde abgelehnt.

journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn = du hast die Sicherung pausiert. das Datum ist nicht bekannt.

journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be = dein Sicherungsziel wurde nicht gefunden.

journal.window.backup.storage.user.backend = dein eigener Speicher · { $storage_backend }

journal.window.backup.verification.parts.checked = { $parts_quantity ->
        [one] 1 von { $parts } Teil deiner Sicherung geprüft.
       *[other] 1 von { $parts } Teilen deiner Sicherung geprüft.
    }

journal.window.backup.verification.parts.checked.all = diese Woche deine ganze Sicherung geprüft.

journal.window.backup.visible.text.checking.backup.status = Status der Sicherung wird geprüft…

journal.window.backup.visible.text.loading.backup.settings = Sicherungseinstellungen werden geladen…

journal.window.backup.visible.text.need.a.one.time.portable.zip = brauchst du ein einmaliges, übertragbares ZIP statt regelmäßiger Sicherungen?

journal.window.backup.visible.text.older.files.moved.off.this.computer = ältere Dateien wurden vom Computer deines Journals ausgelagert. deine ganze Sicherung enthält auch Dateien, die noch dort sind.

journal.window.backup.window.explanation.a.backup.waits.until.this.finishes = eine Sicherung wartet, bis das fertig ist. du kannst diese Seite verlassen.

journal.window.export.action.prepare.full = vollständige Kopie vorbereiten

journal.window.export.action.prepare.light = Kopie ohne verarbeitete Medien vorbereiten

journal.window.export.breakdown.always.excluded = Verarbeitungsprotokolle, neu erstellbare Suchindizes, Zwischenspeicher, Sperrdateien und temporäre Dateien werden ausgelassen.

journal.window.export.breakdown.col.category = Kategorie

journal.window.export.breakdown.col.size = Größe

journal.window.export.breakdown.col.status = in dieser Kopie

journal.window.export.breakdown.counting = wird gezählt…

journal.window.export.breakdown.external.note = bei Quellen, deren Originale du nicht behalten wolltest, sind die vom Journal extrahierten Inhalte und Verweise enthalten.

journal.window.export.breakdown.intro = eine Aufnahme kann erst ausgelassen werden, wenn dein Journal ein Transkript oder eine Beschreibung davon hat oder bestätigt hat, dass sie leer ist.

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = nicht in diesem Journal gespeichert. Das Auslagerungsprotokoll und die Sicherungseinstellungen bleiben im ZIP.

journal.window.export.breakdown.offloaded.title = bereits nur in der Sicherung

journal.window.export.breakdown.processed.note = { $files }, importiertes Audio eingeschlossen · Transkripte und Beschreibungen bleiben erhalten

journal.window.export.breakdown.processed.title = verarbeitete Audio- und Videodaten

journal.window.export.breakdown.rest.note = { $files } · Transkripte, Zusammenfassungen, Fotos, behaltene Importoriginale, Einstellungen, Zugangsdaten

journal.window.export.breakdown.rest.title = alles andere

journal.window.export.breakdown.status.backup = nur in der Sicherung

journal.window.export.breakdown.status.included = enthalten

journal.window.export.breakdown.status.none = keine

journal.window.export.breakdown.status.omitted = ausgelassen

journal.window.export.breakdown.status.unreadable = Protokoll nicht lesbar

journal.window.export.breakdown.summary = was enthalten ist und was ausgelassen wird

journal.window.export.breakdown.unknown = unbekannt

journal.window.export.breakdown.unprocessed.note = { $files } · noch nicht verarbeitet, fehlgeschlagen oder nach den Prüfungen deines Journals behalten

journal.window.export.breakdown.unprocessed.title = andere Audio- und Videodaten

journal.window.export.browser.hint = am Speicherort dieser Kopie brauchst du etwa { $size } freien Platz.

journal.window.export.browser.started.body = dein Browser oder deine App bestimmt, wo die Datei gespeichert wird und wann der Download fertig ist. Falls er stoppt, setze ihn dort fort oder wähle erneut "Kopie herunterladen", solange diese Kopie bereitsteht.

journal.window.export.browser.started.title = Download gestartet

journal.window.export.busy.other = ein anderes Gerät bereitet gerade eine Kopie deines Journals vor oder lädt sie herunter. Versuch es erneut, sobald es fertig ist.

journal.window.export.cancelled.body = die unvollständige Kopie wurde entfernt und Speicherplatz auf { $drive } freigegeben.

journal.window.export.cancelled.title = Vorbereitung abgebrochen

journal.window.export.check.again = erneut prüfen

journal.window.export.days.count =
    { $count ->
        [one] { $count } Tag
       *[other] { $count } Tage
    }

journal.window.export.days.formatted = { $quantity ->
        [one] { $count } Tag
       *[other] { $count } Tage
    }

journal.window.export.disambig.backup = Sicherung: regelmäßige verschlüsselte Kopien nach Zeitplan. Auf der Seite Sicherung kannst du sie einrichten oder wiederherstellen.

journal.window.export.disambig.export = Export: ein einmaliges, übertragbares ZIP dieses Journals, einschließlich deiner Einstellungen und Zugangsdaten.

journal.window.export.disambig.merge = zusammenführen: Tage, Entitäten, Facetten und Importe aus einem anderen Journal in dieses übernehmen, ohne die Einstellungen und Verbindungen dieses Journals zu ändern. beginne in der Ansicht Import.

journal.window.export.disambig.summary = Export, Sicherung oder Zusammenführen?

journal.window.export.drive.journal = dem Laufwerk deines Journals

journal.window.export.drive.label.journal = Journal-Laufwerk

journal.window.export.drive.label.temp = temporäres Journal-Laufwerk

journal.window.export.drive.temp = dem temporären Laufwerk deines Journals

journal.window.export.err.checksum.action = erneut speichern

journal.window.export.err.checksum.body = die heruntergeladene Datei hat die Prüfung nicht bestanden. Eine vorhandene Datei an diesem Ort blieb unverändert. Versuch, erneut zu speichern.

journal.window.export.err.checksum.title = die gespeicherte Datei stimmt nicht mit der Kopie im Journal überein

journal.window.export.err.copy.unconfirmed.action = aktuelle Kopie prüfen

journal.window.export.err.copy.unconfirmed.body = es ließ sich nicht bestätigen, ob es noch dieselbe vorbereitete Kopie ist. deshalb wurde die unvollständig gespeicherte Datei entfernt. eine vorhandene Datei an diesem Ort blieb unverändert. prüfe die aktuelle Kopie, bevor du erneut speicherst.

journal.window.export.err.copy.unconfirmed.title = diese vorbereitete Kopie konnte nicht bestätigt werden

journal.window.export.err.dest.write.body = das Laufwerk wurde getrennt oder hat den Schreibvorgang abgelehnt. Verbinde es erneut und speichere noch einmal dort, oder wähle einen anderen Speicherort.

journal.window.export.err.dest.write.title = Schreiben auf das gewählte Laufwerk nicht abgeschlossen

journal.window.export.err.erased.body = Elemente wurden endgültig aus dem Papierkorb gelöscht. Deshalb wurde auch die zuvor vorbereitete Kopie entfernt. Bereite eine neue Kopie vor, wenn du bereit bist.

journal.window.export.err.erased.title = vorbereitete Kopie nach endgültiger Löschung aus dem Papierkorb entfernt

journal.window.export.err.expired.action = neue Kopie vorbereiten

journal.window.export.err.expired.body = diese Kopie blieb 24 Stunden ungenutzt und wurde entfernt, um Speicherplatz freizugeben. Bereite eine neue Kopie vor, wenn du bereit bist.

journal.window.export.err.expired.title = vorbereitete Kopie abgelaufen

journal.window.export.err.generic.body = etwas hat die Vorbereitung unterbrochen, daher wurde kein unvollständiges ZIP behalten. versuch es noch einmal, und falls es wieder stoppt, hol dir Hilfe.

journal.window.export.err.generic.title = diese Kopie konnte nicht vorbereitet werden

journal.window.export.err.no.space.action = "ohne verarbeitete Medien" wählen

journal.window.export.err.no.space.macos = die unvollständige Kopie wurde entfernt und Speicherplatz freigegeben. Versuche es mit einer Kopie ohne verarbeitete Medien oder exportiere aus dem Admin-Terminal der Journal-App auf deinem Mac direkt auf ein externes Laufwerk.

journal.window.export.err.no.space.macos.light = die unvollständige Kopie wurde entfernt und Speicherplatz freigegeben. Gib Speicherplatz auf { $drive } frei oder exportiere aus dem Admin-Terminal der Journal-App auf deinem Mac direkt auf ein externes Laufwerk.

journal.window.export.err.no.space.other = die unvollständige Kopie wurde entfernt und Speicherplatz freigegeben. Versuche es mit einer Kopie ohne verarbeitete Medien oder exportiere aus einem Terminal auf dem Computer deines Journals direkt auf ein externes Laufwerk.

journal.window.export.err.no.space.other.light = die unvollständige Kopie wurde entfernt und Speicherplatz freigegeben. Gib Speicherplatz auf { $drive } frei oder exportiere aus einem Terminal auf dem Computer deines Journals direkt auf ein externes Laufwerk.

journal.window.export.err.no.space.title = auf { $drive } ist kein Platz mehr

journal.window.export.err.revoked.body = dein Journal akzeptiert dieses Gerät nicht mehr. Deshalb wurde die Übertragung gestoppt und die vorbereitete Kopie entfernt. Kopple das Gerät erneut und bereite dann eine neue Kopie vor.

journal.window.export.err.revoked.title = dieses Gerät kann dein Journal nicht erreichen

journal.window.export.err.source.changed.action = erneut vorbereiten

journal.window.export.err.source.changed.body = vor Abschluss des Packens hat sich etwas in deinem Journal geändert. Deshalb wurde kein unvollständiges ZIP behalten. Versuche erneut, die Kopie vorzubereiten.

journal.window.export.err.source.changed.title = dein Journal hat sich beim Packen geändert

journal.window.export.files.count =
    { $count ->
        [one] { $count } Datei
       *[other] { $count } Dateien
    }

journal.window.export.files.formatted = { $quantity ->
        [one] { $count } Datei
       *[other] { $count } Dateien
    }

journal.window.export.measuring.initial = dein Journal wird gezählt. bei einem großen kann das etwas dauern.

journal.window.export.mode.full.label = vollständige Kopie

journal.window.export.mode.full.restore = wenn du diese Kopie wiederherstellst, bekommst du dein Journal im aktuellen Zustand zurück. Aufnahmen in diesem Journal lassen sich weiterhin abspielen und neu verarbeiten.

journal.window.export.mode.full.summary = alles, was derzeit in diesem Journal ist: deine Tage, Zusammenfassungen, Entitäten, Facetten, Transkripte, Audio- und Videooriginale, Fotos, Importe, Einstellungen und Zugangsdaten.

journal.window.export.mode.group.label = Kopiermodus

journal.window.export.mode.light.label = ohne verarbeitete Medien

journal.window.export.mode.light.restore = du kannst Ausgelassenes nur abspielen oder neu verarbeiten, wenn es auch in deiner Sicherung ist.

journal.window.export.mode.light.summary = lässt Audio- und Videodaten aus, die dein Journal bereits verarbeitet hat. alles andere bleibt, einschließlich Einstellungen und Zugangsdaten.

journal.window.export.mode.needs.space = braucht mehr Speicherplatz

journal.window.export.mode.savings = lässt { $size } an verarbeiteten Audio- und Videodaten aus

journal.window.export.move.step1 = speichere diese Kopie oder lade sie herunter und bestätige, dass der Vorgang abgeschlossen ist. Aktuelle solstone-Apps prüfen sie, wenn du "Kopie speichern" verwendest. Prüfe andernfalls die SHA-256-Prüfsumme.

journal.window.export.move.step2 = stoppe das alte Journal, bevor du das neue startest. Lass sie nie gleichzeitig laufen.

journal.window.export.move.step3 = entpacke das ZIP auf deinem neuen Computer. Wähle diesen Ordner bei der Ersteinrichtung deines Journals. Prüfe einige der letzten Tage sowie den Netzwerk- und Sicherungsstatus.

journal.window.export.move.step4 = sobald das neue Journal einwandfrei läuft, lösche das temporäre ZIP und nimm die alte Kopie außer Betrieb.

journal.window.export.move.summary = ziehst du mit deinem Journal auf einen neuen Computer um?

journal.window.export.offload.degraded.body = einige ältere Aufnahmen liegen möglicherweise nur in deiner Sicherung und nicht in diesem ZIP. behalte deine Sicherung und hol dir Hilfe, bevor du dieses Journal außer Betrieb nimmst.

journal.window.export.offload.degraded.title = der vollständige Datensatz darüber, was die Medienauslagerung verschoben hat, konnte nicht gelesen werden

journal.window.export.offload.healthy.body = { $size } an ausgelagerten Aufnahmen liegen weder in diesem Journal noch in diesem ZIP. Die Sicherungseinstellungen und das Auslagerungsprotokoll sind enthalten. Ein wiederhergestelltes Journal kann diese Tage zurückholen, wenn du die Sicherung und den Wiederherstellungsschlüssel hast.

journal.window.export.offload.healthy.link = Tage zuerst aus der Sicherung wiederherstellen

journal.window.export.offload.healthy.title = ältere Aufnahmen ({ $days }) liegen nur in deiner Sicherung

journal.window.export.offload.paused.body = { $size } an ausgelagerten Aufnahmen liegen weder in diesem Journal noch in diesem ZIP. Deine Sicherung ist gerade pausiert. Setze sie fort oder prüfe sie, bevor du dieses Journal außer Betrieb nimmst.

journal.window.export.offload.paused.title = ältere Aufnahmen ({ $days }) liegen nur in deiner pausierten Sicherung

journal.window.export.offload.unreachable.body = { $size } an ausgelagerten Aufnahmen liegen weder in diesem Journal noch in diesem ZIP. Weil deine Sicherung gerade nicht erreichbar ist, prüfe sie, bevor du dieses Journal außer Betrieb nimmst.

journal.window.export.offload.unreachable.title = ältere Aufnahmen ({ $days }) liegen nur in deiner nicht erreichbaren Sicherung

journal.window.export.open.backup = Sicherung öffnen

journal.window.export.preparing.background = dein Journal bereitet die Kopie im Hintergrund vor. Du kannst dieses Fenster schließen oder die Seite verlassen und zurückkommen, wenn die Kopie bereit ist.

journal.window.export.preparing.cancel = Vorbereitung abbrechen

journal.window.export.preparing.cancelling = wird abgebrochen, Speicherplatz wird freigegeben…

journal.window.export.preparing.full = deine vollständige Kopie wird vorbereitet

journal.window.export.preparing.light = deine Kopie ohne verarbeitete Medien wird vorbereitet

journal.window.export.preparing.progress = { $done } von { $total } gepackt · { $files_done } von { $files_total }

journal.window.export.preparing.scanning = dein Journal wird vor dem Packen geprüft…

journal.window.export.preparing.verifying = die vorbereitete Kopie wird geprüft…

journal.window.export.ready.changed.body = du kannst diese Kopie noch herunterladen oder sie verwerfen und eine neue vorbereiten.

journal.window.export.ready.changed.title = dein Journal hat sich geändert, seit diese Kopie vorbereitet wurde

journal.window.export.ready.checksum.copied = kopiert

journal.window.export.ready.checksum.copy = Prüfsumme kopieren

journal.window.export.ready.contents.full = enthalten: { $days }, { $files }, Audio- und Videooriginale in diesem Journal, Fotos, behaltene Importe, Einstellungen und Zugangsdaten.

journal.window.export.ready.contents.light = enthalten: { $days }, { $files }, Transkripte, Zusammenfassungen, Fotos, behaltene Importe, unverarbeitete Medien, Einstellungen und Zugangsdaten. Ausgelassen: { $omitted_size } an verarbeiteten Audio- und Videodaten ({ $omitted_files }).

journal.window.export.ready.contents.summary = Inhalt dieser Kopie prüfen

journal.window.export.ready.credentials = diese Kopie enthält deine Einstellungen und Zugangsdaten. Behandle die gespeicherte Datei wie einen privaten Schlüssel. Verwirf die vorbereitete Kopie, sobald du sie gespeichert hast. Eine ungenutzte Kopie wird nach 24 Stunden ohne Aktivität automatisch entfernt.

journal.window.export.ready.discard = Kopie verwerfen

journal.window.export.ready.discard.active = gerade läuft ein Download. Stoppe die Übertragung zuerst oder warte, bis sie fertig ist, bevor du die Kopie verwirfst.

journal.window.export.ready.discard.keep = behalten

journal.window.export.ready.discard.prompt = diese vorbereitete Kopie verwerfen und { $size } auf { $drive } freigeben?

journal.window.export.ready.discarded.body = { $size } wurden auf { $drive } freigegeben.

journal.window.export.ready.discarded.title = vorbereitete Kopie verworfen

journal.window.export.ready.download = Kopie herunterladen

journal.window.export.ready.meta = { $mode } · { $size } · vorbereitet: { $when }

journal.window.export.ready.save = Kopie speichern…

journal.window.export.ready.title = Kopie bereit

journal.window.export.space.both.macos = auf { $drive } sind { $free } frei. Selbst die kleinere Kopie braucht etwa { $light }. Gib Speicherplatz auf { $drive } frei oder exportiere aus dem Admin-Terminal der Journal-App auf deinem Mac direkt auf ein externes Laufwerk.

journal.window.export.space.both.other = auf { $drive } sind { $free } frei. Selbst die kleinere Kopie braucht etwa { $light }. Gib Speicherplatz auf { $drive } frei oder exportiere aus einem Terminal auf dem Computer deines Journals direkt auf ein externes Laufwerk.

journal.window.export.space.both.title = nicht genug freier Speicherplatz auf { $drive }

journal.window.export.space.choose.another = anderen Speicherort wählen

journal.window.export.space.cli.macos = wähle im Menü journal der Journal-App auf dem Mac, auf dem dein Journal läuft, "Admin-Terminal öffnen". Führe dort diesen Befehl aus. Er schreibt direkt auf das externe Laufwerk, ohne eine zweite Kopie auf dem Computer deines Journals zwischenzuspeichern:

journal.window.export.space.cli.other = führe den folgenden Befehl in einem Terminal auf dem Computer aus, auf dem dein Journal läuft. Er schreibt direkt auf das externe Laufwerk, ohne eine zweite Kopie auf diesem Computer zwischenzuspeichern:

journal.window.export.space.cli.summary = direkt auf ein externes Laufwerk exportieren

journal.window.export.space.device.desktop.body = diese Kopie ist { $needed } groß. Auf dem Laufwerk sind { $free } frei. Wähle ein anderes Laufwerk oder bereite eine Kopie ohne verarbeitete Medien ({ $light }) vor.

journal.window.export.space.device.desktop.body.light = diese Kopie ist { $needed } groß. Auf dem Laufwerk sind { $free } frei. Wähle ein anderes Laufwerk mit mehr freiem Speicherplatz.

journal.window.export.space.device.desktop.title = nicht genug freier Speicherplatz auf dem gewählten Laufwerk

journal.window.export.space.device.mobile.body = diese Kopie ist { $needed } groß. Auf diesem Gerät sind { $free } frei. Wähle eine Kopie ohne verarbeitete Medien ({ $light }), speichere auf einem externen Laufwerk oder lade die Kopie auf einem Computer herunter.

journal.window.export.space.device.mobile.body.light = diese Kopie ist { $needed } groß. Auf diesem Gerät sind { $free } frei. Gib Speicherplatz frei, speichere auf einem externen Laufwerk oder lade die Kopie auf einem Computer herunter.

journal.window.export.space.device.mobile.title = nicht genug freier Speicherplatz auf diesem Gerät

journal.window.export.space.ok = { $drive }: { $free } frei · diese Kopie braucht etwa { $needed } zur Vorbereitung

journal.window.export.space.switch.light = zu "ohne verarbeitete Medien" wechseln

journal.window.export.space.tight.macos = eine vollständige Kopie braucht etwa { $needed } auf { $drive }. Frei sind { $free }. Du kannst hier eine Kopie ohne verarbeitete Medien ({ $light }) vorbereiten oder eine vollständige Kopie vom Admin-Terminal der Journal-App auf deinem Mac direkt auf ein externes Laufwerk schreiben.

journal.window.export.space.tight.other = eine vollständige Kopie braucht etwa { $needed } auf { $drive }. Frei sind { $free }. Du kannst hier eine Kopie ohne verarbeitete Medien ({ $light }) vorbereiten oder eine vollständige Kopie aus einem Terminal auf dem Computer deines Journals direkt auf ein externes Laufwerk schreiben.

journal.window.export.space.tight.title = nicht genug freier Speicherplatz auf { $drive } für eine vollständige Kopie

journal.window.export.subtitle = bereite ein übertragbares ZIP deines Journals vor, das du behalten oder auf einen anderen Computer mitnehmen kannst.

journal.window.export.title = Export

journal.window.export.transfer.awake = dieser Computer bleibt während des Speicherns wach.

journal.window.export.transfer.cancel = Speichern abbrechen

journal.window.export.transfer.cleanup.body = deine gespeicherte Kopie wurde überprüft. Wenn du die vorbereitete Kopie entfernst, wird Speicherplatz frei, und die zusätzliche Kopie deiner Zugangsdaten wird entfernt.

journal.window.export.transfer.cleanup.discard = vorbereitete Kopie verwerfen

journal.window.export.transfer.cleanup.keep = 24 Stunden behalten

journal.window.export.transfer.cleanup.title = jetzt { $size } auf { $drive } freigeben?

journal.window.export.transfer.destination = Ziel: { $dest }

journal.window.export.transfer.handed.body = prüfe in der App Dateien, ob das Speichern abgeschlossen ist. Verwirf danach hier die vorbereitete Kopie, um Speicherplatz freizugeben.

journal.window.export.transfer.handed.provider.body = prüfe an diesem Speicherort, ob das Speichern abgeschlossen ist. Verwirf danach hier die vorbereitete Kopie, um Speicherplatz freizugeben.

journal.window.export.transfer.handed.provider.title = Kopie an den gewählten Speicherort übergeben

journal.window.export.transfer.handed.title = Kopie an die App Dateien übergeben

journal.window.export.transfer.mobile.keep.open = lass die solstone-App geöffnet, solange große Übertragungen laufen, oder pausiere sie und setze sie später fort.

journal.window.export.transfer.pause = pausieren

journal.window.export.transfer.paused.body = bisher sind { $done } von { $total } gespeichert. Der Fortschritt bleibt auf diesem Gerät erhalten. Es geht an derselben Stelle weiter.

journal.window.export.transfer.paused.disconnected = die Verbindung zu deinem Journal ist abgebrochen. Sobald sie wieder da ist, wähle "Übertragung fortsetzen".

journal.window.export.transfer.paused.relay = auf das Relay gewechselt. Außerhalb deines lokalen Netzwerks dauern große Übertragungen länger.

journal.window.export.transfer.paused.title = Übertragung pausiert

journal.window.export.transfer.progress.lan = { $done } von { $total } · { $rate } · über das lokale Netzwerk

journal.window.export.transfer.progress.plain = { $done } von { $total }

journal.window.export.transfer.progress.relay = { $done } von { $total } · { $rate } · über das Relay

journal.window.export.transfer.resume = Übertragung fortsetzen

journal.window.export.transfer.reveal.explorer = im Datei-Explorer anzeigen

journal.window.export.transfer.reveal.files = in Dateien anzeigen

journal.window.export.transfer.reveal.finder = im Finder anzeigen

journal.window.export.transfer.rolling = diese Kopie bleibt bereit, solange deine Übertragung läuft.

journal.window.export.transfer.saved.body = { $size } gespeichert und mit der Prüfsumme deines Journals abgeglichen.

journal.window.export.transfer.saved.title = Kopie gespeichert und geprüft

journal.window.export.transfer.saving.computer = wird auf diesem Computer gespeichert

journal.window.export.transfer.saving.device = wird auf diesem Gerät gespeichert

journal.window.export.transfer.saving.mac = wird auf diesem Mac gespeichert

journal.window.export.transfer.verifying = gespeicherte Datei wird geprüft…

journal.window.handoff.sme.already.enabled.detail = solstone.me ist bereits an

journal.window.handoff.sme.consent.link.prepare.failed.detail = Einschalten von solstone.me konnte nicht beginnen. versuch es noch einmal.

journal.window.handoff.sme.outcome.guidance.expired = die Anfrage wurde innerhalb von etwa fünfzehn Minuten nicht erlaubt. schalte solstone.me wieder ein, wenn du bereit bist.

journal.window.handoff.sme.outcome.guidance.local.error = dieser Computer konnte solstone.me nicht fertig einschalten. versuch es noch einmal.

journal.window.handoff.sme.outcome.guidance.malformed = services.solstone.app hat so geantwortet, wie dieser Computer es nicht erwartet hat. versuch es in Kürze noch einmal.

journal.window.handoff.sme.outcome.guidance.needs.subscription = schließ das Einschalten im Diensteportal ab, komm dann zurück und schalte solstone.me erneut ein.

journal.window.handoff.sme.outcome.guidance.network.error = services.solstone.app war nicht erreichbar. prüfe die Verbindung dieses Computers und versuch es noch einmal.

journal.window.handoff.sme.outcome.guidance.revoked = versuch es noch einmal, wenn du bereit bist.

journal.window.handoff.spl.outcome.guidance.expired = Dieser Aktivierungslink ist nicht mehr aktiv. Starte einen neuen Aktivierungsablauf.

journal.window.handoff.spl.outcome.guidance.local.error = Lokaler Dienstzustand ließ sich nicht schreiben. Prüfe die Journal-Berechtigungen und versuch es noch einmal.

journal.window.handoff.spl.outcome.guidance.malformed = Die Antwort des Dienstes wurde nicht verstanden. Aktualisiere solstone und versuch es noch einmal.

journal.window.handoff.spl.outcome.guidance.network.error = Der Dienst war nicht erreichbar. Prüfe den Netzwerkzugang und versuch es noch einmal.

journal.window.handoff.spl.outcome.guidance.pending = lass die Freigabeseite offen, während die Anfrage abgeschlossen wird.

journal.window.handoff.spl.outcome.guidance.relay.identity.conflict = dieses Journal ist schon unter einer anderen Identität eingerichtet. bitte den Support, sie zurückzusetzen, und versuch es noch einmal.

journal.window.handoff.spl.outcome.guidance.relay.rotation.unsupported = der Sicherheitsschlüssel dieses Journals änderte sich und ist noch nicht automatisch neu registrierbar. wend dich an den Support.

journal.window.handoff.spl.outcome.guidance.relay.unavailable = der Dienst für das private Netzwerk ist gerade nicht verfügbar. versuch es in Kürze noch einmal.

journal.window.handoff.spl.outcome.guidance.revoked = die Einwilligung wurde nicht erteilt. starte eine neue Einrichtung, wenn du bereit bist.

journal.window.handoff.spl.private.link.already.enabled.detail = dein privates Netzwerk ist bereits an

journal.window.handoff.spl.private.link.consent.link.prepare.failed.detail = der Einwilligungslink konnte nicht vorbereitet werden.

journal.window.handoff.spl.relay.rejected.with.status = das Relay konnte die Einrichtung deines privaten Netzwerks nicht abschließen (Fehler { $http_status }).

journal.window.handoff.spp.expired = vertrauliche Verarbeitung ist nicht an. der Link zum Einschalten ist abgelaufen, bevor du im Browser fertig warst. schalte sie erneut ein, um von vorn zu beginnen.

journal.window.handoff.spp.local.error = vertrauliche Verarbeitung ist nicht an. dein Journal konnte die Einstellung nicht speichern. schalte sie erneut ein.

journal.window.handoff.spp.malformed = vertrauliche Verarbeitung ist nicht an. das Diensteportal sandte eine Antwort, die dein Journal nicht lesen konnte. schalte sie erneut ein. wenn das weiterhin passiert, aktualisiere dein Journal.

journal.window.handoff.spp.network.error = vertrauliche Verarbeitung ist nicht an. dein Journal konnte das Diensteportal nicht erreichen. prüfe die Verbindung des Computers, auf dem dein Journal läuft, und schalte sie dann erneut ein.

journal.window.handoff.spp.not.verified = Die Hardware-Attestierung ist noch nicht überprüft. Das Denken bleibt gesperrt, bis die Überprüfung abgeschlossen ist.

journal.window.handoff.spp.pending = schließ das Einschalten in deinem Browser ab.

journal.window.handoff.spp.revoked = vertrauliche Verarbeitung ist nicht an. schalte sie wieder ein, wenn du bereit bist.

journal.window.import.accessible.label.notebook = Notizbuch

journal.window.import.accessible.name.choose.file.to.upload = Datei zum Hochladen wählen

journal.window.import.accessible.name.close = schließen

journal.window.import.accessible.name.filter.by.month = nach Monat filtern

journal.window.import.answer.yes = ja

journal.window.import.apple.export.too.large = dieser Export überschreitet das Upload-Limit dieser Seite von 4,3 { $slot1 }. führe stattdessen diesen Befehl aus: { $slot2 }

journal.window.import.apple.words.cancel.cancel = abbrechen

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = das läuft weiter, wenn du diese Seite schließt. ein langer Verlauf kann eine Stunde oder mehr dauern.

journal.window.import.apple.words.reading.reading.your.export = dein Export wird gelesen…

journal.window.import.body.facet.apple.ask.make.body = leg eine Körperfacette für deine Trainings, deinen Schlaf und andere Körperdaten an?

journal.window.import.body.facet.apple.ask.named = leg deine Trainings, deinen Schlaf und andere Körperdaten unter der Facette ab, die du { $facet_name } genannt hast?

journal.window.import.body.facet.apple.ask.unmute = deine Körperfacette ist stummgeschaltet. für Trainings, Schlaf- und andere Körperdaten wieder einschalten?

journal.window.import.body.facet.apple.files.named = das legt alles in diesem Export unter { $facet_name } ab, auch was schon in der Ansicht Aktivitäten steht. die Vorschau sagt, wie viele davon sich höchstens verschieben könnten.

journal.window.import.body.facet.apple.no.means = wenn du Nein sagst, werden neue Trainings und Schlafdaten nicht in der Ansicht Aktivitäten aufgeführt, und Agenten, die auf bestimmte Facetten beschränkt sind, sehen sie nicht. Suche und Ansicht Körper zeigen sie weiter.

journal.window.import.body.facet.apple.none.hint = neue Trainings und Schlafdaten aus diesem Import werden nicht in der Ansicht Aktivitäten aufgeführt, und Agenten, die auf bestimmte Facetten beschränkt sind, sehen sie nicht. Suche und Ansicht Körper zeigen sie weiter.

journal.window.import.body.facet.shared.answer.failed = deine Antwort konnte nicht gespeichert werden. versuch es noch einmal.

journal.window.import.body.facet.shared.ask.make.body = eine Körperfacette für deine Trainings anlegen?

journal.window.import.body.facet.shared.ask.named = deine Trainings in der Facette ablegen, die du { $facet_name } genannt hast?

journal.window.import.body.facet.shared.ask.unmute = deine Körperfacette ist stummgeschaltet. für deine Trainings wieder einschalten?

journal.window.import.body.facet.shared.files.named = das legt jedes Training in diesem Download unter { $facet_name } ab, auch solche, die schon in der Ansicht Aktivitäten stehen. die Vorschau sagt, wie viele davon sich verschieben würden.

journal.window.import.body.facet.shared.heading = Facette

journal.window.import.body.facet.shared.no = nein

journal.window.import.body.facet.shared.no.means = wenn du Nein sagst, werden neue Trainings nicht in der Ansicht Aktivitäten aufgeführt, es entstehen daraus keine Personen oder Dinge, und Agenten, die auf bestimmte Facetten beschränkt sind, sehen sie nicht. Suche und Ansicht Körper zeigen sie weiter.

journal.window.import.body.facet.shared.none.hint = neue Trainings aus diesem Import werden nicht in der Ansicht Aktivitäten aufgeführt, es entstehen daraus keine Personen oder Dinge, und Agenten, die auf bestimmte Facetten beschränkt sind, sehen sie nicht. Suche und Ansicht Körper zeigen sie weiter.

journal.window.import.body.facet.shared.none.option = keine Facette

journal.window.import.body.facet.shared.offer.changed = die Facettenfrage änderte sich, nachdem du sie gesehen hast, daher wurde deine Antwort nicht gespeichert. die Karte zeigt jetzt den Stand.

journal.window.import.body.facet.shared.this.import = Facette für diesen Import

journal.window.import.body.facet.shared.unanswered = beantworte zuerst die Facettenfrage, zeig die Vorschau dann erneut an.

journal.window.import.body.facet.shared.yes = ja

journal.window.import.body.history.busy = { $reason }{ $slot1 }sobald es fertig ist, importiere den Export erneut.

journal.window.import.body.history.carried = gestoppt, bevor es fertig war. weitergeführt von deinem Import vom{ $slot1 }{ $time }.

journal.window.import.body.history.carried.running = gestoppt, bevor es fertig war. weitergeführt von deinem Import vom{ $slot1 }{ $time }, der jetzt läuft.

journal.window.import.body.history.followed.done = gestoppt, bevor es fertig war. dein Import vom{ $slot1 }{ $time }{ $slot2 }lief danach.

journal.window.import.body.history.followed.running = gestoppt, bevor es fertig war. dein Import vom{ $slot1 }{ $time }{ $slot2 }läuft jetzt.

journal.window.import.body.history.partly.saved.many = { $count }{ $slot1 }Teile deines Journals blieben ungespeichert. mit einem neuen { $slot2 }-Import versuchst du es erneut.

journal.window.import.body.history.partly.saved.one = 1 Teil deines Journals blieb ungespeichert. mit einem neuen { $slot1 }-Import versuchst du es erneut.

journal.window.import.body.history.partly.saved.unknown = einige Teile deines Journals blieben ungespeichert. mit einem neuen { $slot1 }-Import versuchst du es erneut.

journal.window.import.body.history.stopped.default = es wurde gestoppt, bevor es fertig war. importiere den Export erneut, um den Vorgang abzuschließen.

journal.window.import.body.history.time.label = { $day }.{ $slot1 }{ $month },{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = nicht gestartet

journal.window.import.body.label.failed = nicht hereingeholt

journal.window.import.body.label.partly.saved = teilweise gespeichert

journal.window.import.body.label.saved = gespeichert

journal.window.import.body.label.stopped = gestoppt

journal.window.import.body.phase.words.place.sorting.what.it.read = gelesene Daten werden sortiert

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = wird geprüft, was ein früherer Import hinterlassen hat

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = ungespeicherte Teile werden erneut gespeichert

journal.window.import.body.phase.words.scan.reading.your.export = dein Export wird gelesen

journal.window.import.body.phase.words.write.saving = wird gespeichert

journal.window.import.body.status.reason.busy = ein anderer { $slot1 }-Import lief bereits, daher ist dieser nicht gestartet.

journal.window.import.body.status.reason.disk.full = die Festplatte des Computers, auf dem dein Journal läuft, ist vollgelaufen, bevor der Import fertig war.

journal.window.import.body.status.reason.export.incomplete = dieser Export wirkt unvollständig, daher wurde nichts davon gespeichert. exportiere ihn erneut aus { $slot1 } und importiere die neue Kopie.

journal.window.import.body.status.reason.export.too.large = entpackt ist dieser Export größer als 68,7 { $slot1 }. das ist die Obergrenze pro Import.

journal.window.import.body.status.reason.export.unreadable = dieser Export konnte nicht gelesen werden. exportiere ihn erneut aus { $slot1 } und importiere die neue Kopie.

journal.window.import.body.status.reason.facet = die dafür gewählte Facette ist stummgeschaltet oder weg, daher wurde nichts hereingeholt.

journal.window.import.body.status.reason.go.ahead = dem Import fehlte deine Freigabe, daher wurde nichts hereingeholt.

journal.window.import.body.status.reason.no.room = auf dem Computer, auf dem dein Journal läuft, war kein Platz, um zu starten, daher wurde nichts hereingeholt. schaff Platz und importiere den Export dann erneut.

journal.window.import.body.status.reason.not.started = der Import ist nicht gestartet, daher wurde nichts hereingeholt.

journal.window.import.body.status.reason.not.this.import = dieser Import enthält jenen Export nicht, daher wurde nichts hereingeholt.

journal.window.import.body.status.reason.other = der Import hat angehalten, bevor er fertig war.

journal.window.import.body.status.reason.permission = das Journal durfte den Export nicht öffnen.

journal.window.import.body.status.reason.preview.again = die Facette, die Zeitzone oder der Export hat sich nach der Vorschau geändert, daher wurde nichts hereingeholt. importiere den Export erneut von der { $slot1 }-Karte.

journal.window.import.body.status.reason.whole.export = ein { $slot1 }-Import liest immer den ganzen Export, daher wurde nichts hereingeholt.

journal.window.import.body.status.reason.windows.not.saving = zu viele Teile deines Journals nacheinander konnten nicht gespeichert werden, daher hat der Import angehalten.

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }schaff Platz und importiere den Export dann erneut.

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }importiere den Export erneut, um den Vorgang abzuschließen.

journal.window.import.body.status.upload.limit.mac = dieser Export überschreitet das Uploadlimit von 4,3 { $slot1 }. wähle in der App journal im Menü journal "Admin-Terminal öffnen" und führe Folgendes aus: { $slot2 }

journal.window.import.body.status.upload.limit.other = dieser Export überschreitet das Uploadlimit von 4,3 { $slot1 }. führe stattdessen im Terminal auf dem Computer mit deinem Journal Folgendes aus: { $slot2 }

journal.window.import.bulk.keep.file = Kopie dieser Datei behalten

journal.window.import.bulk.keep.zip = Kopie der ganzen { $slot1 }-Datei behalten

journal.window.import.bulk.paused = das Verarbeiten älterer Tage ist pausiert. diese Tage warten, bis du es fortsetzt.

journal.window.import.bulk.thoughts.zero = 0 Gedanken

journal.window.import.button.label.check.status = Status prüfen

journal.window.import.button.label.choose.folder = Ordner wählen

journal.window.import.button.label.next = weiter

journal.window.import.button.label.prev = zurück

journal.window.import.button.label.preview.import = Importvorschau anzeigen

journal.window.import.button.label.validate = überprüfen

journal.window.import.catalog.empty = keine Importer passen zu "{ $query }".

journal.window.import.catalog.facets.aria = Importer nach Kategorie filtern

journal.window.import.catalog.heading = aus einer App oder einem Export importieren

journal.window.import.catalog.reset = alle Importer anzeigen

journal.window.import.catalog.search.aria = Importer suchen

journal.window.import.catalog.search.clear = Suche leeren

journal.window.import.catalog.search.placeholder = Apps oder Formate suchen…

journal.window.import.column.heading.entries = Einträge

journal.window.import.column.heading.file = Datei

journal.window.import.column.heading.imported.at = Importzeitpunkt

journal.window.import.column.heading.imported.to = Tag im Journal

journal.window.import.column.heading.source = Quelle

journal.window.import.column.heading.status = Status

journal.window.import.consent.import.removal.erasenow.erase.now = jetzt endgültig löschen

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = erkannte Entitäten verlieren den Bezug zu diesem Import. Stimmproben daraus werden aus deinen bekannten Stimmen entfernt. die Entitäten, die du pflegst, bleiben. in Texten, die dein Journal über sie geschrieben hat, kann der Import weiter vorkommen.

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = erkannte Entitäten verlieren den Bezug zu diesem Import. Stimmproben daraus werden aus deinen bekannten Stimmen entfernt. die Entitäten, die du pflegst, werden nicht endgültig gelöscht. in Texten, die dein Journal über sie geschrieben hat, kann der Import weiter vorkommen.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = erkannte Entitäten verlieren den Bezug zu diesen Importen. Stimmproben daraus werden aus deinen bekannten Stimmen entfernt. die Entitäten, die du pflegst, bleiben, und was dein Journal über sie geschrieben hat, kann sie noch erwähnen.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = erkannte Entitäten verlieren den Bezug zu diesen Importen. Stimmproben daraus werden aus deinen bekannten Stimmen entfernt. Entitäten, die du pflegst, werden nicht endgültig gelöscht, und was dein Journal über sie schrieb, kann sie noch erwähnen.

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = das wird aus diesem Import endgültig gelöscht:

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = das wird verschoben, weil es nur zu diesem Import gehört:

journal.window.import.consent.import.removal.movetotrash.move.to.trash = in den Papierkorb verschieben

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = endgültig gelöscht werden die eigenen Segmente jedes Imports, die jeweils behaltene Originaldatei und der Eintrag im Importverlauf.

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = verschoben werden die eigenen Segmente jedes Imports, die jeweils behaltene Originaldatei und der Eintrag im Importverlauf.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = es verlässt dein Journal jetzt und kann nicht wiederhergestellt werden.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = es verlässt dein Journal jetzt, wartet im Papierkorb und wird dann endgültig gelöscht. du kannst es bis dahin wiederherstellen.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = sie verlassen dein Journal jetzt und können nicht wiederhergestellt werden.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = sie verlassen dein Journal jetzt, warten im Papierkorb und werden dann endgültig gelöscht. du kannst jedes einzelne bis dahin wiederherstellen.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = einiges, was sie hereingeholt haben, kann bleiben, weil ein früherer Import in deinem Journal es zuerst hereingeholt hat. es bleibt bei diesem Import.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = einiges, was sie hereingeholt haben, kann bleiben und wird nicht endgültig gelöscht, weil ein früherer Import in deinem Journal es zuerst hereingeholt hat. es bleibt bei diesem Import.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = einiges, was er hereingeholt hat, kann bleiben, weil ein früherer Import in deinem Journal es zuerst hereingeholt hat. es bleibt bei diesem Import.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = einiges, was er hereingeholt hat, kann bleiben und wird nicht endgültig gelöscht, weil ein früherer Import in deinem Journal es zuerst hereingeholt hat. es bleibt bei diesem Import.

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = die daraus erstellten Aktivitäten verlieren den Bezug zum Import. Tages- und Wochenberichte dazu erscheinen nicht mehr in der Suche. dein Journal schreibt sie mit dem gewählten Denken aus den übrigen Daten neu.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = Aktivitäten, Zusammenfassungen und Entitäten daraus, anderswo in deinem Journal, werden nicht endgültig gelöscht und können es noch erwähnen.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = Aktivitäten, Zusammenfassungen und Entitäten, die anderswo in deinem Journal daraus erstellt wurden, bleiben, wo sie sind, und können es noch erwähnen.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = Aktivitäten, Zusammenfassungen und Entitäten, die anderswo in deinem Journal aus ihnen erstellt wurden, werden nicht endgültig gelöscht und können sie noch erwähnen.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = Aktivitäten, Zusammenfassungen und Entitäten, die anderswo in deinem Journal aus ihnen erstellt wurden, bleiben, wo sie sind, und können sie noch erwähnen.

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = die daraus erstellten Aktivitäten verlieren den Bezug zu den Importen. Tages- und Wochenberichte dazu erscheinen nicht mehr in der Suche. dein Journal schreibt sie mit dem gewählten Denken aus den übrigen Daten neu.

journal.window.import.consent.import.removal.title.delete.this.import = diesen Import löschen?

journal.window.import.consent.import.removal.title.erase.this.import.now = diesen Import jetzt endgültig löschen?

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = alles, was er hereingeholt hat, bleibt und wird nicht endgültig gelöscht, weil ein früherer Import in deinem Journal es zuerst hereingeholt hat. es bleibt bei diesem Import.

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = alles, was er hereingeholt hat, bleibt, weil ein früherer Import in deinem Journal es zuerst hereingeholt hat. es bleibt bei diesem Import.

journal.window.import.consent.removal.again.apple.health.erase = jeder Export aus Apple Health enthält deinen ganzen Verlauf, also bringt ein erneuter Import davon zurück, was dies endgültig löscht.

journal.window.import.consent.removal.again.apple.health.move = jeder Export aus Apple Health enthält deinen ganzen Verlauf, also bringt ein erneuter Import davon zurück, was dies löscht.

journal.window.import.consent.removal.again.oura.erase = der Oura-Abgleich lässt aus, was du hier endgültig löschst. um es zurückzuholen, fordere einen Abgleich für die Tage dieses Imports an.

journal.window.import.consent.removal.again.oura.move = der Oura-Abgleich lässt aus, was du hier löschst. um es zurückzuholen, fordere einen Abgleich für die Tage dieses Imports an.

journal.window.import.consent.removal.again.strava.erase = einen Strava-Download erneut zu importieren bringt die Trainings zurück, die dies endgültig löscht.

journal.window.import.consent.removal.again.strava.move = einen Strava-Download erneut zu importieren bringt die Trainings zurück, die dies löscht.

journal.window.import.consent.removal.multiple.erase = { $quantity ->
        [one] { $import_count } Import jetzt endgültig löschen?
       *[other] { $import_count } Importe jetzt endgültig löschen?
    }

journal.window.import.consent.removal.multiple.move = { $quantity ->
        [one] { $import_count } Import löschen?
       *[other] { $import_count } Importe löschen?
    }

journal.window.import.consent.removal.storage.total = Gesamtgröße: { $storage }

journal.window.import.content.fallback.activity.numbered = Aktivität { $number }

journal.window.import.content.fallback.audio = Audio-Import

journal.window.import.content.fallback.conversation.numbered = Gespräch { $number }

journal.window.import.content.fallback.conversation.segment = Gesprächssegment

journal.window.import.content.fallback.event.untitled = Termin ohne Titel

journal.window.import.content.fallback.image = Bildimport

journal.window.import.content.fallback.note = Notiz

journal.window.import.content.month.heading.count = { $quantity ->
        [one] { $month } { $year }, { $count } Element
       *[other] { $month } { $year }, { $count } Elemente
    }

journal.window.import.content.speaker.assistant = Assistent

journal.window.import.content.speaker.human = Mensch

journal.window.import.content.speaker.unknown = Unbekannt

journal.window.import.content.speaker.you = Du

journal.window.import.content.type.audio = Audio

journal.window.import.content.type.conversation = Gespräch

journal.window.import.content.type.document = Dokument

journal.window.import.content.type.event = Termin

journal.window.import.content.type.highlight.group = Hervorhebungen

journal.window.import.content.type.image = Bild

journal.window.import.content.type.note = Notiz

journal.window.import.content.type.pdf = pdf

journal.window.import.day.one.conflicts = Einträge mit widersprüchlichen Versionen

journal.window.import.day.one.damaged = Anhänge, die nicht gelesen werden konnten

journal.window.import.day.one.files = dein Journal konnte die Dateien in dieser { $slot2 }-Datei nicht lesen. versuch einen neuen { $slot1 }-Export.

journal.window.import.day.one.future = Einträge mit Datum nach heute

journal.window.import.day.one.identity = Einträge ohne { $slot1 }-ID

journal.window.import.day.one.invalid = dein Journal konnte die Einträge in diesem Export nicht lesen. versuch einen neuen { $slot1 }-Export.

journal.window.import.day.one.matched = Einträge, die schon in deinem Journal sind

journal.window.import.day.one.missing = im Export fehlende Anhänge

journal.window.import.day.one.removed = Einträge, die du zuvor entfernt hast

journal.window.import.day.one.saved = dein Journal konnte nicht erkennen, wo ein { $slot1 }-Eintrag gespeichert war.

journal.window.import.day.one.size = dieser Export ist zum Lesen zu groß. versuch einen kleineren { $slot1 }-Export.

journal.window.import.day.one.unlinked = Dateien ohne passenden Eintrag

journal.window.import.day.one.unplaced = Einträge ohne nutzbares Datum

journal.window.import.day.one.unsupported = Anhänge in einem Format, das dein Journal nicht lesen kann

journal.window.import.day.one.verify = dein Journal konnte einen Anhang in diesem Export nicht überprüfen.

journal.window.import.day.one.version = dein Journal kann { $slot1 }-{ $slot2 }-Exporte in Formatversion 1.0 lesen.

journal.window.import.daylio.added = {
        $count ->
        [one] { $count } Eintrag hinzugefügt.
       *[other] { $count } Einträge hinzugefügt.
    }

journal.window.import.daylio.choice.add = { $sample } als eigenen Eintrag hinzufügen

journal.window.import.daylio.choice.edit = { $sample } mit diesem Daylio-Eintrag aktualisieren

journal.window.import.daylio.choice.include = { $sample } übernehmen

journal.window.import.daylio.choice.keep = bereits vorhandenen Eintrag für { $sample } in deinem Journal behalten

journal.window.import.daylio.choice.keep.on = diesen Eintrag am { $when } behalten

journal.window.import.daylio.choice.move.to = diesen Eintrag auf { $when } verschieben

journal.window.import.daylio.choice.omit = { $sample } auslassen

journal.window.import.daylio.choice.replace = { $sample } auf die in dieser Vorschau gezeigte Uhrzeit verschieben.

journal.window.import.daylio.conflict = diese Tage haben sich geändert. nichts wurde geschrieben.

journal.window.import.daylio.days = {
        $count ->
        [one] { $count } Tag.
       *[other] { $count } Tage.
    }

journal.window.import.daylio.edited = {
        $count ->
        [one] { $count } Eintrag aktualisiert.
       *[other] { $count } Einträge aktualisiert.
    }

journal.window.import.daylio.fold.ask = { $when } kam zweimal vor. welchen Zeitpunkt hast du gemeint?

journal.window.import.daylio.fold.earlier = der frühere

journal.window.import.daylio.fold.later = der spätere

journal.window.import.daylio.interrupted = der Import hat vor dem Ende angehalten. die Datei ist noch hier, um es erneut zu versuchen.

journal.window.import.daylio.kept = die Originaldatei bleibt in deinem Journal.

journal.window.import.daylio.moved = {
        $count ->
        [one] { $count } Eintrag verschoben.
       *[other] { $count } Einträge verschoben.
    }

journal.window.import.daylio.page = Seite

journal.window.import.daylio.review.add = {
        $count ->
        [one] { $count } Eintrag zum Hinzufügen.
       *[other] { $count } Einträge zum Hinzufügen.
    }

journal.window.import.daylio.review.move = {
        $count ->
        [one] { $count } Eintrag zum Verschieben.
       *[other] { $count } Einträge zum Verschieben.
    }

journal.window.import.daylio.review.omit = {
        $count ->
        [one] { $count } Eintrag zum Auslassen.
       *[other] { $count } Einträge zum Auslassen.
    }

journal.window.import.daylio.review.update = {
        $count ->
        [one] { $count } Eintrag zum Aktualisieren.
       *[other] { $count } Einträge zum Aktualisieren.
    }

journal.window.import.daylio.row.date = das Datum in Eintrag { $record } konnte nicht gelesen werden.

journal.window.import.daylio.row.fields = Eintrag { $record } hat eine andere Spaltenanzahl als die CSV-Kopfzeile.

journal.window.import.daylio.row.gap = die Uhren haben die Uhrzeit in Eintrag { $record } in der gewählten Zeitzone übersprungen.

journal.window.import.daylio.row.time = die Uhrzeit in Eintrag { $record } konnte nicht gelesen werden.

journal.window.import.daylio.selection = eine deiner Importauswahlen ist nicht mehr verfügbar. prüfe deine Auswahl und versuch es noch einmal.

journal.window.import.daylio.skipped = {
        $count ->
        [one] { $count } Eintrag ausgelassen.
       *[other] { $count } Einträge ausgelassen.
    }

journal.window.import.daylio.stale = diese Vorschau passt nicht mehr zu deinem Journal. prüfe den Import noch einmal.

journal.window.import.daylio.unchanged = keine neuen Einträge hinzugefügt.

journal.window.import.daylio.zone = Zeitzone

journal.window.import.daylio.zone.unknown = die Zeitzone { $zone } wird nicht erkannt.

journal.window.import.detail.content.attendees = { $quantity ->
        [one] { $count } teilnehmende Person
       *[other] { $count } teilnehmende Personen
    }

journal.window.import.detail.content.duration.minutes = { $minutes } min

journal.window.import.detail.content.highlights = { $quantity ->
        [one] { $count } Hervorhebung
       *[other] { $count } Hervorhebungen
    }

journal.window.import.detail.content.messages = { $quantity ->
        [one] { $count } Nachricht
       *[other] { $count } Nachrichten
    }

journal.window.import.detail.content.summary.count = { $quantity ->
        [one] { $source_name }, { $count } Element
       *[other] { $source_name }, { $count } Elemente
    }

journal.window.import.detail.count.entities = { $quantity ->
        [one] { $count } Entität
       *[other] { $count } Entitäten
    }

journal.window.import.detail.count.entries = { $quantity ->
        [one] { $count } Eintrag
       *[other] { $count } Einträge
    }

journal.window.import.detail.count.files = { $quantity ->
        [one] { $count } Datei
       *[other] { $count } Dateien
    }

journal.window.import.detail.duration.completed.day = { $quantity ->
        [one] abgeschlossen in { $count } Tag
       *[other] abgeschlossen in { $count } Tagen
    }

journal.window.import.detail.duration.completed.hour = { $quantity ->
        [one] abgeschlossen in { $count } Stunde
       *[other] abgeschlossen in { $count } Stunden
    }

journal.window.import.detail.duration.completed.minute = { $quantity ->
        [one] abgeschlossen in { $count } Minute
       *[other] abgeschlossen in { $count } Minuten
    }

journal.window.import.detail.duration.completed.short = abgeschlossen in unter einer Minute

journal.window.import.detail.duration.elapsed.day = { $quantity ->
        [one] { $count } Tag
       *[other] { $count } Tage
    }

journal.window.import.detail.duration.elapsed.hour = { $quantity ->
        [one] { $count } Stunde
       *[other] { $count } Stunden
    }

journal.window.import.detail.duration.elapsed.minute = { $quantity ->
        [one] { $count } Minute
       *[other] { $count } Minuten
    }

journal.window.import.detail.duration.elapsed.short = unter einer Minute

journal.window.import.detail.heading.timestamp = Import: { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
    [one] 1 Tag mit Körperdaten wurde im Archiv ausgeblendet, daher ist er auch in diesem Journal ausgeblendet.
   *[other] { $count } Tage mit Körperdaten wurden im Archiv ausgeblendet, daher sind sie auch in diesem Journal ausgeblendet.
}

journal.window.import.detail.merge.clock.hours = { $quantity ->
    [one] 1 Stunde von { $source } kann zur falschen Zeit erscheinen: sie wurde in einer anderen Zeitzone gespeichert als der im Journal für { $source } hinterlegten.
   *[other] { $count } Stunden von { $source } können zur falschen Zeit erscheinen: sie wurden in einer anderen Zeitzone gespeichert als der im Journal für { $source } hinterlegten.
}

journal.window.import.detail.merge.clock.under.hour = Daten aus weniger als einer Stunde von { $source } können zur falschen Zeit angezeigt werden. sie wurden in einer anderen Zeitzone gespeichert als der im Journal für { $source } hinterlegten.

journal.window.import.detail.merge.copied = { $quantity ->
        [one] { $count } kopiert
       *[other] { $count } kopiert
    }

journal.window.import.detail.merge.errored = { $quantity ->
        [one] { $count } mit Fehler
       *[other] { $count } mit Fehler
    }

journal.window.import.detail.merge.links.left.out = { $quantity ->
        [one] { $count } Entitätsverknüpfung ausgelassen
       *[other] { $count } Entitätsverknüpfungen ausgelassen
    }

journal.window.import.detail.merge.owner.collision = dieses Journal gehört { $journal_owner }, und das importierte Journal markiert { $archive_owner } als die Person, der es gehört. wem dieses Journal gehört, ändert sich nicht; die andere Person wurde als normale Entität übernommen.

journal.window.import.detail.merge.owner.collision.staged = dieses Journal gehört { $journal_owner }. im importierten Journal ist vermerkt, dass es { $archive_owner } gehört. daran, wem dieses Journal gehört, ändert sich nichts. die Angaben zur anderen Person wurden zurückgehalten und nicht hinzugefügt.

journal.window.import.detail.merge.skipped = { $quantity ->
        [one] { $count } übersprungen
       *[other] { $count } übersprungen
    }

journal.window.import.detail.merge.staged = { $quantity ->
        [one] { $count } zurückgehalten, nicht hinzugefügt
       *[other] { $count } zurückgehalten, nicht hinzugefügt
    }

journal.window.import.detail.merge.staged.omitted = { $quantity ->
        [one] { $count } weitere zurückgehalten
       *[other] { $count } weitere zurückgehalten
    }

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable = { $quantity ->
        [one] 1 Seite konnte nicht extrahiert werden
       *[other] { $count } Seiten konnten nicht extrahiert werden
    }

journal.window.import.detail.preview.recordings = { $recording_quantity ->
        [one] { $day_quantity ->
                [one] { $recordings } Segment an { $days } Tag
               *[other] { $recordings } Segment an { $days } Tagen
            }
       *[other] { $day_quantity ->
                [one] { $recordings } Segmente an { $days } Tag
               *[other] { $recordings } Segmente an { $days } Tagen
            }
    }

journal.window.import.detail.provenance.importer = { $source_type }-Importer

journal.window.import.detail.provenance.processed = verarbeitet { $finished_at }

journal.window.import.drop.already.imported = schon in deinem Journal.

journal.window.import.drop.analyzing = { $filename } wird geprüft…

journal.window.import.drop.aria = Dateien zum Importieren ablegen

journal.window.import.drop.choose = Dateien wählen…

journal.window.import.drop.clear = leeren

journal.window.import.drop.confirm.cta = Details bestätigen

journal.window.import.drop.continue.cta = mit { $source } fortfahren

journal.window.import.drop.error.generic = diese Datei konnte nicht gelesen werden. versuch es noch einmal.

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = Dateien hier ablegen

journal.window.import.drop.open.existing = bestehenden Import öffnen

journal.window.import.drop.override.error = der Importer konnte nicht gewechselt werden. versuch es noch einmal.

journal.window.import.drop.override.label = falscher Importer?

journal.window.import.drop.override.saving = Importer wird gewechselt…

journal.window.import.drop.paste = Text einfügen

journal.window.import.drop.recognized = erkannt: { $source } · { $filename }

journal.window.import.drop.review.cta = vor dem Importieren prüfen

journal.window.import.drop.subtitle = Day One, Google Takeout, ChatGPT, PDF, Audio oder Bilder. dein Journal erkennt selbst, was es ist.

journal.window.import.drop.sync.prompt.ics.body = du kannst Kalendertermine fortlaufend über die solstone-App auf iPhone, iPad oder Android übernehmen oder diese Datei einmalig importieren.

journal.window.import.drop.sync.prompt.ics.heading = Kalendertermine fortlaufend übernehmen oder diese Datei einmalig importieren?

journal.window.import.drop.sync.prompt.ics.once = diese Datei einmalig importieren

journal.window.import.drop.sync.prompt.ics.sync = Kalender unter Quellen ansehen

journal.window.import.field.label.context = Kontext

journal.window.import.field.label.date = Datum

journal.window.import.field.label.keep.originals = Originale behalten

journal.window.import.field.label.manifest.filename = Manifest-Dateiname

journal.window.import.field.label.source = Quelle

journal.window.import.field.label.time.zone.in.recording.filenames = Zeitzone in den Dateinamen der Aufnahmen

journal.window.import.field.placeholder.e.g.paste.from.notes.app = z. B. aus der Notizen-App einfügen

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = z. B. rae Mittagessen mit joe

journal.window.import.field.placeholder.e.g.weekly.planning = z. B. Wochenplanung

journal.window.import.field.placeholder.paste.text.here = hier Text einfügen…

journal.window.import.field.placeholder.search.items = nach Elementen suchen…

journal.window.import.guide.apple.health.line1 = hol dir deinen { $slot1 }-Export

journal.window.import.guide.apple.health.line11 = bevor du importierst

journal.window.import.guide.apple.health.line13 = dieser Import liest Trainings, Schlaf, Achtsamkeitszeit, Herzfrequenz und andere Messwerte, Tagessummen wie Schritte und Distanz sowie Einträge zu Essen und Symptomen. alles Übrige im Export wird ausgelassen. die Zusammenfassung nennt die ausgelassenen Datentypen. die importierten Daten bleiben im Journalordner und werden mit ihm kopiert. falls du eine verschlüsselte Sicherung nutzt, enthält sie auch diese Daten. die Exportdatei selbst bleibt nach dem Import nicht erhalten.

journal.window.import.guide.apple.health.line15 = denselben Export erneut zu importieren bringt nur zurück, was du gelöscht hast, und ein neuerer Export fügt auch hinzu, was neu ist. ein Tag, den du in der Ansicht Körper verborgen hast, bleibt verborgen.

journal.window.import.guide.apple.health.line3.v2 = auf deinem iPhone öffne die **Health**-App

journal.window.import.guide.apple.health.line4.v2 = tippe auf **Übersicht**, dann auf dein Foto oder deine Initialen oben rechts

journal.window.import.guide.apple.health.line5.v2 = tippe auf **Alle Gesundheitsdaten exportieren**, dann auf **Exportieren**. ein langer Verlauf kann eine Weile dauern, lass die App also offen, bis sie fertig ist

journal.window.import.guide.apple.health.line6 = sende { $slot1 } an das Gerät, von dem du hochlädst. du kannst { $slot2 } für einen Mac nutzen oder die Datei in "Dateien" sichern und dorthin kopieren

journal.window.import.guide.apple.health.line7 = lade es hier hoch

journal.window.import.guide.apple.health.line9 = wenn der Export fast sofort fertig ist und die Datei winzig ist, hat es nicht geklappt. exportiere ihn erneut.

journal.window.import.guide.apple.journal.line1 = hol dir deinen { $slot1 }-Export

journal.window.import.guide.apple.journal.line11 = denselben Export erneut zu importieren überspringt Einträge, Fotos und Aufnahmen, die schon da sind, und ein neuerer Export fügt hinzu, was neu ist oder sich geändert hat. der Export selbst bleibt nach dem Import nicht erhalten.

journal.window.import.guide.apple.journal.line3.v2 = öffne auf deinem iPhone oder iPad **Einstellungen**, tippe auf **Apps**, tippe auf **Journal**, dann auf **Alle Journaleinträge exportieren** und speichere den Ordner { $slot1 } in **Dateien**.

journal.window.import.guide.apple.journal.line4.v2 = öffne auf deinem Mac **Journal**, wähle **Ablage > Exportieren** und speichere den Ordner { $slot1 }.

journal.window.import.guide.apple.journal.line5 = komprimiere den Ordner { $slot1 } zu einer .zip-Datei, um ihn hier hochzuladen, oder importiere den Ordner über die solstone-App auf deinem iPhone, iPad oder Mac.

journal.window.import.guide.apple.journal.line7 = bevor du importierst

journal.window.import.guide.apple.journal.line9 = dieser Import liest deine Einträge, Anregungen, Stimmungen, Orte, Trainingskarten, Fotos und Sprachaufnahmen. Sprachaufnahmen werden im Hintergrund transkribiert. um HEIC-Fotos einzubeziehen, importiere den Ordner über die solstone-App auf deinem iPhone, iPad oder Mac, die sie in JPEG umwandelt, bevor sie in dein Journal gehen. direktes Hochladen einer .zip-Datei überspringt HEIC-Fotos und sagt dir, wie viele ausgelassen wurden.

journal.window.import.guide.chatgpt.line1 = exportiere deinen { $slot1 }-Verlauf

journal.window.import.guide.chatgpt.line3 = öffne [{ $slot1 }]({ $slot2 })

journal.window.import.guide.chatgpt.line4 = klicke auf dein Profilsymbol in der unteren linken Ecke

journal.window.import.guide.chatgpt.line5 = wähle { $slot1 }

journal.window.import.guide.chatgpt.line6 = geh zu { $slot1 }

journal.window.import.guide.chatgpt.line7 = klicke auf { $slot1 }

journal.window.import.guide.chatgpt.line8 = du erhältst eine E-Mail mit einem Link zum Herunterladen. das kann ein paar Minuten dauern

journal.window.import.guide.chatgpt.line9 = lade die { $slot1 }-Datei aus der E-Mail herunter

journal.window.import.guide.claude.line1 = exportiere deinen { $slot1 }-Verlauf

journal.window.import.guide.claude.line3 = öffne [{ $slot1 }]({ $slot2 })

journal.window.import.guide.claude.line4 = klicke auf dein Profilsymbol in der unteren linken Ecke

journal.window.import.guide.claude.line5 = wähle { $slot1 }

journal.window.import.guide.claude.line6 = wähle { $slot1 } in der Seitenleiste, dann scrolle zum Abschnitt { $slot2 }

journal.window.import.guide.claude.line7 = klicke auf { $slot1 }

journal.window.import.guide.claude.line8 = du erhältst eine E-Mail mit einem Link zum Herunterladen

journal.window.import.guide.claude.line9 = lade die { $slot1 }-Datei aus der E-Mail herunter

journal.window.import.guide.day.one.copy = das Original zu behalten speichert das ganze { $slot1 }, auch Einträge außerhalb des Zeitraums, den du wählst.

journal.window.import.guide.day.one.export = exportiere in { $slot1 } dein Journal als { $slot2 } samt gewünschten Medien. lass den Export gezippt.

journal.window.import.guide.day.one.review = sobald dein Journal das { $slot1 } geprüft hat, wähle einen Zeitraum, um zu sehen, wie viele Tage der Import ändert.

journal.window.import.guide.daylio.export = öffne in { $slot1 } { $slot2 }, dann { $slot3 }, und wähle { $slot4 }.

journal.window.import.guide.daylio.media = Fotos und Sprachmemos bleiben in { $slot1 }. die { $slot2 }-Datei enthält deine Einträge als Text.

journal.window.import.guide.daylio.share = teile die Datei mit der solstone-App oder wähle sie hier.

journal.window.import.guide.daylio.title = hol dir deinen { $slot1 }-Export

journal.window.import.guide.facebook.download = { $slot1 } sagt dir Bescheid, wenn deine Dateien bereit sind. lade sie bald herunter, denn die Links laufen ab.

journal.window.import.guide.facebook.encrypted = Ende-zu-Ende-verschlüsselte { $slot1 }-Chats kommen in einem separaten Download. dieses { $slot2 } kann dieser Import nicht übernehmen.

journal.window.import.guide.facebook.format = wähle { $slot1 } als Format und den gesamten Zeitraum als Datumsbereich. vielleicht ist dort etwas anderes eingestellt.

journal.window.import.guide.facebook.left = dein Journal behält kleine Kopien der Bilder in deinen Beiträgen und Alben und auf Wunsch auch in deinen Chats. dieser Import übernimmt keine Videos, { $slot1 }-Sprachnachrichten oder Bilder in Originalgröße.

journal.window.import.guide.facebook.open = öffne auf { $slot1 } die Einstellungen und such nach der Option, deine Informationen zu exportieren. wähle den Export auf dein Gerät.

journal.window.import.guide.facebook.several = wenn du mehr als ein { $slot1 } bekommst, beginne mit dem, das deine Beiträge oder Chats enthält. die, die nur Bilder und Videos enthalten, kannst du dazu hinzufügen, bevor du den Import startest.

journal.window.import.guide.facebook.sign.in = dein Journal behält das { $slot1 } nach dem Import nicht. das heruntergeladene kann eine gespeicherte { $slot2 }-Anmeldung enthalten, also lösche es, wenn du fertig bist.

journal.window.import.guide.gemini.line1 = exportiere deinen { $slot1 }-Verlauf

journal.window.import.guide.gemini.line10 = lade die { $slot1 }-Datei herunter, wenn sie bereit ist

journal.window.import.guide.gemini.line3 = geh zu [{ $slot1 }]({ $slot2 })

journal.window.import.guide.gemini.line4 = klicke auf { $slot1 }

journal.window.import.guide.gemini.line5 = scrolle nach unten und wähle nur { $slot1 }

journal.window.import.guide.gemini.line6 = klicke auf { $slot1 }, dann wähle alles ab außer { $slot2 }

journal.window.import.guide.gemini.line7 = klicke auf { $slot1 }, dann scrolle nach unten und klicke auf { $slot2 }

journal.window.import.guide.gemini.line8 = wähle { $slot1 }, Dateityp { $slot2 } und deine bevorzugte Größe

journal.window.import.guide.gemini.line9 = klicke auf { $slot1 }. das kann je nach deinem Verlauf Minuten bis Stunden dauern

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = wähle in der Seitenleiste den Kalender, den du exportieren willst

journal.window.import.guide.ics.line11 = geh zu { $slot1 }

journal.window.import.guide.ics.line12 = speichere die { $slot1 }-Datei

journal.window.import.guide.ics.line13 = lade es hier hoch

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = öffne [{ $slot1 }-Kalender]({ $slot2 })

journal.window.import.guide.ics.line18 = geh zu { $slot1 }

journal.window.import.guide.ics.line19 = wähle { $slot1 }

journal.window.import.guide.ics.line20 = unter { $slot1 } wähle den Kalender und wähle { $slot2 }

journal.window.import.guide.ics.line21 = klicke auf den { $slot1 }-Link, um herunterzuladen

journal.window.import.guide.ics.line22 = lade die { $slot1 }-Datei hier hoch

journal.window.import.guide.ics.line3 = öffne [{ $slot1 }-Einstellungen]({ $slot2 })

journal.window.import.guide.ics.line4 = klicke auf { $slot1 }. das lädt eine { $slot2 }-Datei herunter, die { $slot3 }-Dateien für jeden Kalender enthält

journal.window.import.guide.ics.line5 = lade die { $slot1 }-Datei hier hoch

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = öffne die { $slot1 }-App auf deinem Mac

journal.window.import.guide.journal.archive.line1 = ein Journal verschieben

journal.window.import.guide.journal.archive.line3 = öffne den Importbildschirm des Journals, das du verschieben willst.

journal.window.import.guide.journal.archive.line4 = wähle { $slot1 } und wähle { $slot2 }.

journal.window.import.guide.journal.archive.line5 = bring die heruntergeladene { $slot1 } zu diesem Journal.

journal.window.import.guide.journal.archive.line6 = lade die { $slot1 } hier hoch, wähle { $slot2 }, um die Tage darin zu prüfen, und wähle dann { $slot3 }, um sie zusammenzuführen.

journal.window.import.guide.journal.archive.line8 = wenn das andere Journal auf einem anderen Rechner ist, lade seine { $slot1 } zuerst von dessen Importbildschirm herunter, dann lade sie hier hoch.

journal.window.import.guide.journal.archive.v2.heading = Export eines anderen Journals zusammenführen

journal.window.import.guide.journal.archive.v2.intro = das Zusammenführen ergänzt dieses Journal und kann nichts auf einen früheren Stand zurücksetzen.

journal.window.import.guide.journal.archive.v2.note = die .zip-Datei ist eine lesbare Kopie deines Journals. entferne sie nach dem Zusammenführen aus deinen Downloads.

journal.window.import.guide.journal.archive.v2.step1 = öffne im anderen Journal die Seite Export, um eine vollständige .zip-Kopie vorzubereiten.

journal.window.import.guide.journal.archive.v2.step2 = übertrage diese .zip-Datei auf diesen Computer und lade sie unten hoch.

journal.window.import.guide.journal.archive.v2.step3 = wähle "Vorschau", um den Inhalt zu prüfen. bestätige dann, um ihn mit diesem Journal zusammenzuführen.

journal.window.import.guide.linkedin.also = dieser Import übernimmt auch deine Artikel, Empfehlungen, dein Profil und die Chats, in denen du geschrieben hast.

journal.window.import.guide.linkedin.choose = wähle das größere Datenarchiv und fordere es an. bei den kleineren Optionen fehlen deine Beiträge, Kommentare und Reaktionen.

journal.window.import.guide.linkedin.discard = dein Journal behält das { $slot1 } nach dem Import nicht. das heruntergeladene kann noch deine Nachrichten und Kontodaten enthalten, also lösche es, wenn du fertig bist.

journal.window.import.guide.linkedin.download = lade das { $slot1 } bald nach dieser E-Mail herunter. der Link funktioniert nach 72 Stunden nicht mehr.

journal.window.import.guide.linkedin.left = er übernimmt keine Bilder oder Videos und keine Dateien, die in Nachrichten gesendet wurden.

journal.window.import.guide.linkedin.open = öffne an einem Computer die Datenschutzeinstellungen auf { $slot1 } und suche nach der Option, eine Kopie deiner Daten zu erhalten.

journal.window.import.guide.linkedin.wait = { $slot1 } schickt vielleicht eine E-Mail innerhalb von Minuten und eine weitere bis zu zwei Tage später. warte auf die zweite, die alles enthält.

journal.window.import.guide.mem.open = öffne in { $slot1 } an einem Computer die Einstellungen, wähle "{ $slot2 }" und dann "{ $slot3 }".

journal.window.import.guide.mem.choose = wähle "{ $slot1 }" und starte den Export.

journal.window.import.guide.mem.download = wenn er fertig ist, lade das { $slot1 } herunter und importiere es unverändert. entpacke es nicht.

journal.window.import.guide.mem.also = jede Notiz kommt auf den Tag, an dem du sie in { $slot1 } erstellt hast, mit den Namen ihrer Sammlungen. ihre Bilder kommen auf denselben Tag. ein Meeting-Transkript wird übernommen, wenn es in der Notiz steht oder in einer Textdatei, auf die sie verlinkt.

journal.window.import.guide.mem.left = Aufnahmen, PDFs und andere Dateien werden noch nicht übernommen. um deine Aufnahmen zu behalten, mach einen zweiten Export mit ausgewählten Audioaufnahmen und bewahre dieses { $slot1 } auf.

journal.window.import.guide.mem.discard = dein Journal löscht seine Kopie des { $slot1 } nach dem Import. behalte die, die du heruntergeladen hast. { $slot2 } schließt am 15. Januar 2027, danach kannst du nicht mehr exportieren.

journal.window.import.guide.step.number = Schritt { $step_number }

journal.window.import.guide.strava.line1 = hol dir deinen { $slot1 }-Download

journal.window.import.guide.strava.line10 = der Download kann groß sein, denn er enthält deine Fotos und mehr. dieser Import öffnet darin nur die Liste deiner Trainings, { $slot1 }. wenn du den Rest lieber nicht hochladen willst, entpacke ihn und lade nur diese Datei hoch.

journal.window.import.guide.strava.line12 = bevor du importierst

journal.window.import.guide.strava.line14 = deine Trainings bleiben im Journalordner und werden mit ihm kopiert. nutzt du eine verschlüsselte Sicherung, sind sie darin enthalten. die von { $slot1 } geladene Datei bleibt nach dem Import nicht erhalten.

journal.window.import.guide.strava.line3 = melde dich bei strava.com auf einem Computer an. { $slot1 } bietet den Download nur auf seiner Website an, nicht in seiner App

journal.window.import.guide.strava.line4 = bewege den Mauszeiger oben rechts über deinen Namen und wähle { $slot1 }

journal.window.import.guide.strava.line5 = wähle { $slot1 }, dann { $slot2 } unter { $slot3 }

journal.window.import.guide.strava.line6 = wähle { $slot1 }

journal.window.import.guide.strava.line7 = { $slot1 } schickt dir per E-Mail einen Link. das kann ein paar Stunden dauern. lade die { $slot2 }-Datei herunter

journal.window.import.guide.strava.line8 = lade es hier hoch

journal.window.import.handoff.busy = die App fügt noch Dateien hinzu. versuch es gleich noch einmal.

journal.window.import.handoff.cancelled = keine Dateien gewählt

journal.window.import.handoff.date = wähle ein Datum, oder lass es leer, damit dein Journal wählt.

journal.window.import.handoff.delivered = { $name } ist in deinem Journal angekommen

journal.window.import.handoff.device = von { $device }

journal.window.import.handoff.health.expiry = prüfe diesen Export innerhalb einer Stunde, bevor dein Journal die wartende Kopie entfernt.

journal.window.import.handoff.health.review = Apple Health-Import prüfen

journal.window.import.handoff.health.unavailable = das Öffnen dieses Exports ist nicht gelungen. wähle ihn erneut, um ihn zu prüfen.

journal.window.import.handoff.notebook = Notizbuchname (optional)

journal.window.import.handoff.origin.android = von der solstone-App für Android

journal.window.import.handoff.origin.browser = aus deinem Browser

journal.window.import.handoff.origin.cli = von der Befehlszeile

journal.window.import.handoff.origin.desktop = von einem Computer

journal.window.import.handoff.origin.ios = von der solstone-App für iPhone und iPad

journal.window.import.handoff.origin.linux = von der solstone-App für Linux

journal.window.import.handoff.origin.macos = von der solstone-App für den Mac

journal.window.import.handoff.origin.mobile = von einem mobilen Gerät

journal.window.import.handoff.origin.windows = von der solstone-App für Windows

journal.window.import.handoff.refused = die App konnte diese Datei nicht hinzufügen. versuch es noch einmal.

journal.window.import.handoff.sending = { $name } wird gesendet

journal.window.import.handoff.waiting = wartet darauf, { $name } zu senden

journal.window.import.history.archive.left.out = { $quantity ->
        [one] { $count } Archiveintrag ausgelassen
       *[other] { $count } Archiveinträge ausgelassen
    }

journal.window.import.history.archive.processing = { $quantity ->
        [one] { $count } wartet auf die Verarbeitung
       *[other] { $count } warten auf die Verarbeitung
    }

journal.window.import.history.archive.rejected = { $quantity ->
        [one] { $count } Teil abgelehnt
       *[other] { $count } Teile abgelehnt
    }

journal.window.import.history.archive.remaining = { $quantity ->
        [one] { $count } noch zu speichern
       *[other] { $count } noch zu speichern
    }

journal.window.import.history.archive.saved = { $quantity ->
        [one] { $count } Teil gespeichert
       *[other] { $count } Teile gespeichert
    }

journal.window.import.history.archive.unavailable = { $quantity ->
        [one] { $count } nicht verfügbar
       *[other] { $count } nicht verfügbar
    }

journal.window.import.history.count.entries.unknown = { $import_quantity ->
    [one] { $imports } Import, Anzahl nicht verfügbar.
   *[other] { $imports } Importe, Anzahl nicht verfügbar.
}

journal.window.import.history.count.summary = { $import_quantity ->
        [one] { $entry_quantity ->
            [one] { $imports } Import, { $entries } Eintrag.
           *[other] { $imports } Import, { $entries } Einträge.
        }
       *[other] { $entry_quantity ->
            [one] { $imports } Importe, { $entries } Eintrag.
           *[other] { $imports } Importe, { $entries } Einträge.
        }
    }

journal.window.import.history.load.more.count = { $total_quantity ->
        [one] { $shown_quantity ->
            [one] mehr laden ({ $shown_count } von { $total_count } angezeigt)
           *[other] mehr laden ({ $shown_count } von { $total_count } angezeigt)
        }
       *[other] { $shown_quantity ->
            [one] mehr laden ({ $shown_count } von { $total_count } angezeigt)
           *[other] mehr laden ({ $shown_count } von { $total_count } angezeigt)
        }
    }

journal.window.import.history.stalled.import = stockt: seit 10 Minuten keine Aktualisierungen. Import-ID: { $import_id }.

journal.window.import.import.delete.copy.back.back = zurück

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = die Körperdaten, die er hereingeholt hat

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = das wird schon verschoben oder endgültig gelöscht. lade in einer Minute neu, um zu prüfen.

journal.window.import.import.delete.copy.cancel.cancel = abbrechen

journal.window.import.import.delete.copy.delete.delete = löschen

journal.window.import.import.delete.copy.done.done = fertig

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = das wurde nicht endgültig gelöscht: der Import läuft noch. versuch es noch einmal, sobald er fertig ist.

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = das wurde nicht endgültig gelöscht. versuch es noch einmal.

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = ein Tag, den du in der Ansicht Körper verbirgst, bleibt beim erneuten Import oder Abgleich verborgen.

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = das wurde nicht verschoben, weil es noch importiert wird. versuch es noch einmal, sobald es fertig ist.

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = es ist vielleicht schon wieder in deinem Journal. lade neu, um zu prüfen.

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = es ist vielleicht schon endgültig gelöscht. lade neu, um zu prüfen.

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = es ist vielleicht schon im Papierkorb. lade neu, um zu prüfen.

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = es ist wieder in deinem Journal.

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = es ist im Papierkorb. du kannst es von dort noch einmal versuchen.

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = es ist noch im Papierkorb. du kannst es von dort noch einmal versuchen.

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = es ist noch in deinem Journal.

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = sie sind vielleicht schon wieder in deinem Journal. lade neu, um zu prüfen.

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = sie sind vielleicht schon endgültig gelöscht. lade neu, um zu prüfen.

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = sie sind vielleicht schon im Papierkorb. lade neu, um zu prüfen.

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = sie sind wieder in deinem Journal.

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = sie sind noch im Papierkorb. du kannst es von dort noch einmal versuchen.

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = Segmente des Imports, die schon einzeln im Papierkorb liegen, werden ebenfalls endgültig gelöscht.

journal.window.import.import.delete.copy.opentrash.open.trash = Papierkorb öffnen

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = jede Originaldatei, die er behalten hat

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = das wurde nicht verschoben. versuch es noch einmal.

journal.window.import.import.delete.copy.recover.recover = wiederherstellen

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = seine Zeile in deinem Importverlauf

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = die Segmente, die er hereingeholt hat

journal.window.import.import.delete.copy.select.select = auswählen

journal.window.import.import.delete.copy.selectall.select.all = alle auswählen

journal.window.import.import.delete.copy.title.couldn.t.erase.those = die konnten nicht endgültig gelöscht werden

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = das konnte nicht in den Papierkorb verschoben werden

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = die konnten nicht in den Papierkorb verschoben werden

journal.window.import.import.delete.copy.title.couldn.t.recover.those = die konnten nicht wiederhergestellt werden

journal.window.import.import.delete.copy.title.moved.to.the.trash = in den Papierkorb verschoben

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = dein Journal hat nicht geantwortet

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = die Trainings, die er hereingeholt hat

journal.window.import.import.source.names.audio.archive.audio.archive = Audio-Archiv

journal.window.import.import.source.names.audio.audio.folder = Audio-Ordner

journal.window.import.import.source.names.document.document = Dokument

journal.window.import.import.source.names.ics.calendar = Kalender

journal.window.import.import.source.names.image.image = Bild

journal.window.import.import.source.names.journal.archive.journal = Journal

journal.window.import.import.source.names.quick.quick.import = Schnellimport

journal.window.import.import.source.names.recording.meeting.audio = Besprechungs-Audio

journal.window.import.import.source.names.text.text = Text

journal.window.import.import.view.choose.the.time.zone.in.the = wähle die Zeitzone in den Dateinamen der Aufnahmen, oder gib den Manifest-Dateinamen ein.

journal.window.import.import.view.could.not.read.the.archive.size = die Archivgröße ließ sich nicht lesen

journal.window.import.import.view.could.not.read.the.import.size = die Importgröße ließ sich nicht lesen

journal.window.import.import.view.import.failed = Import fehlgeschlagen

journal.window.import.import.view.import.status.unavailable = Importstatus nicht verfügbar

journal.window.import.import.view.import.unconfirmed = Import unbestätigt

journal.window.import.import.view.nothing.new = nichts Neues

journal.window.import.import.view.path.not.found = Pfad nicht gefunden

journal.window.import.import.view.please.enter.the.path.to.your = Bitte gib den Pfad zu deinem Ordner ein.

journal.window.import.import.view.please.select.a.file.to.import = Bitte wähle eine Datei zum Importieren aus.

journal.window.import.import.view.recordings.saved = Import gespeichert

journal.window.import.import.view.recordings.saved.processing.continues = Aufnahmen gespeichert; Verarbeitung läuft weiter

journal.window.import.import.view.validation.failed = Validierung ist nicht gelungen

journal.window.import.journal.archive.confirm.action = mit Journal zusammenführen

journal.window.import.journal.archive.confirm.body.days =
    { $days_quantity ->
        [one] dadurch kommen { $days } Tag, Personen, Facetten und Importe in dieses Journal. du kannst das Zusammenführen weder rückgängig machen noch als einzelnen Import entfernen. die Einstellungen, Verbindungen und die Sicherung dieses Journals bleiben unverändert.
       *[other] dadurch kommen { $days } Tage, Personen, Facetten und Importe in dieses Journal. du kannst das Zusammenführen weder rückgängig machen noch als einzelnen Import entfernen. die Einstellungen, Verbindungen und die Sicherung dieses Journals bleiben unverändert.
    }

journal.window.import.journal.archive.confirm.body.generic = dadurch kommen Tage, Personen, Facetten und Importe in dieses Journal. du kannst das Zusammenführen weder rückgängig machen noch als einzelnen Import entfernen. die Einstellungen, Verbindungen und die Sicherung dieses Journals bleiben unverändert.

journal.window.import.journal.archive.confirm.cancel = getrennt lassen

journal.window.import.journal.archive.confirm.title = diesen Export mit deinem Journal zusammenführen?

journal.window.import.journal.archive.start.merge = Zusammenführen starten

journal.window.import.keep.description = deine Google Keep-Notizen, Checklisten, Anhänge und Blogger-Blogs aus einem Google Takeout-Export übernehmen

journal.window.import.keep.guide = wähle in Google Takeout ("Google Datenexport") Google Keep ("Google Notizen"), Blogger oder beides aus und exportiere als ZIP. wähle die ZIP-Datei hier aus, um zu prüfen, was übernommen wird. bei Google Keep-Notizen kannst du außerdem wählen, ob Kopien von Anhängen behalten werden.

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = Google Takeout-ZIP wählen

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.link.label.back.to.imports = ← zurück zu den Importen

journal.window.import.link.label.back.to.sources = ← zurück zu den Quellen

journal.window.import.link.label.browse.by.kind = nach Art durchsuchen

journal.window.import.link.label.browse.what.was.imported = durchsehen, was importiert wurde →

journal.window.import.link.label.choose.a.source = Quelle wählen →

journal.window.import.link.label.download.this.journal = dieses Journal herunterladen

journal.window.import.link.label.import.another.source = eine weitere Quelle importieren

journal.window.import.link.label.open.export = Export öffnen

journal.window.import.link.label.see.it.in.the.body.app = in der Ansicht Körper ansehen →

journal.window.import.link.label.see.when.your.devices.last.added.something = sehen, wann deine Geräte zuletzt etwas hinzufügten →

journal.window.import.link.label.view.imported.content = importierten Inhalt ansehen

journal.window.import.option.label.all.months = alle Monate

journal.window.import.option.label.all.sources = alle Quellen

journal.window.import.option.label.choose.a.time.zone = Zeitzone wählen

journal.window.import.owner.desc.import.from.any.source.above = importiere aus einer beliebigen Quelle oben.

journal.window.import.owner.heading.couldn.t.load.your.import.history = dein Importverlauf ließ sich nicht laden

journal.window.import.owner.heading.no.imports.match.this.filter = keine Importe passen zu diesem Filter

journal.window.import.owner.heading.no.imports.yet = noch keine Importe

journal.window.import.owner.message.check.your.import.history.before.trying = prüfe deinen Importverlauf, bevor du es noch einmal versuchst.

journal.window.import.owner.title.upload.interrupted = Hochladen unterbrochen

journal.window.import.ox.detail.add.zip.adding = Bilder aus diesem { $slot1 } werden hinzugefügt…

journal.window.import.ox.detail.add.zip.button = weiteres { $slot1 } hinzufügen

journal.window.import.ox.detail.add.zip.done = du hast diesem Import ein { $slot1 } mit Bildern hinzugefügt.

journal.window.import.ox.detail.add.zip.hint = { $slot2 } kann einen Export auf mehrere { $slot1 }s aufteilen. füge die, die nur Bilder und Videos enthalten, hier hinzu, bevor du den Import startest.

journal.window.import.ox.detail.back.to.imports = zurück zu den Importen

journal.window.import.ox.detail.checking = wird geprüft, was in { $name } ist…

journal.window.import.ox.detail.context.hint = eine kurze Notiz, worum es geht, damit du es später leichter findest

journal.window.import.ox.detail.context.label = Kontext (optional)

journal.window.import.ox.detail.discard.body = damit entfernst du die wartende Datei aus deinem Journal. es wurde noch nichts importiert.

journal.window.import.ox.detail.discard.button = wartende Kopie verwerfen

journal.window.import.ox.detail.discard.cancel = abbrechen

journal.window.import.ox.detail.discard.confirm = verwerfen

journal.window.import.ox.detail.discard.title = diese wartende Kopie verwerfen?

journal.window.import.ox.detail.expired.badge = abgelaufen

journal.window.import.ox.detail.expired.body = diese wartende Kopie wurde nach einer Stunde entfernt, weil der Import noch nicht begonnen hatte.

journal.window.import.ox.detail.expired.recovery = wenn du sie aus einer solstone-App hinzugefügt hast, öffne dort den Import, um sie erneut zu senden, oder geh zurück zu den Importen und wähle die Datei erneut.

journal.window.import.ox.detail.expiry.note = wenn du gehst, ohne zu starten, entfernt dein Journal die wartende Kopie nach einer Stunde.

journal.window.import.ox.detail.facet.label = in welche Facette sollen diese gehen?

journal.window.import.ox.detail.found.heading = was dein Journal gefunden hat

journal.window.import.ox.detail.keep.originals.hint = gilt für diesen und für künftige Importe dieser Art. wenn du die Option ausschaltest, werden hochgeladene Kopien nach dem Lesen aus deinem Journal entfernt. frühere Importe bleiben unverändert.

journal.window.import.ox.detail.no.facet = keine Facette

journal.window.import.ox.detail.nothing.new = nichts Neues aus dieser Datei hereinzuholen.

journal.window.import.ox.detail.space.available = etwa { $need } benötigt · { $free } am Speicherort deines Journals frei

journal.window.import.ox.detail.space.insufficient = nicht genug freier Speicherplatz, wo dein Journal liegt, um das hereinzuholen. mach dort Speicherplatz frei und versuch es noch einmal.

journal.window.import.ox.detail.try.preview.again = erneut die Vorschau versuchen

journal.window.import.ox.discard.already.started = der Import ist schon gestartet oder verarbeitet

journal.window.import.ox.discard.import.active = der Import ist derzeit aktiv

journal.window.import.ox.discard.import.locked = der Import ist gesperrt

journal.window.import.ox.discard.journal.busy = das Journal ist beschäftigt

journal.window.import.ox.discard.metadata.unverified = Import-Metadaten lassen sich nicht überprüfen

journal.window.import.ox.discard.not.waiting = der Import wartet nicht mehr auf den Start

journal.window.import.ox.history.review.link = prüfen und bestätigen

journal.window.import.ox.status.ready.to.review = bereit zum Prüfen

journal.window.import.ox.tray.attention.badge = braucht Aufmerksamkeit

journal.window.import.ox.tray.attention.remove = öffne den Import in der solstone-App, um ihn zu entfernen.

journal.window.import.ox.tray.attention.retryable = öffne den Import in der solstone-App, um es noch einmal zu versuchen oder zu entfernen.

journal.window.import.ox.tray.completed.summary = abgeschlossen · { $summary }

journal.window.import.ox.tray.heading = von diesem Gerät

journal.window.import.ox.tray.in.journal = in deinem Journal

journal.window.import.ox.tray.in.journal.stage = in deinem Journal · { $stage }

journal.window.import.ox.tray.review.action = prüfen und bestätigen

journal.window.import.ox.tray.review.detail = in deinem Journal gespeichert. Vorschau anzeigen und bestätigen, um zu starten.

journal.window.import.ox.tray.review.heading = wartet auf deine Prüfung

journal.window.import.ox.tray.sending.device = wird von deinem { $device } gesendet…

journal.window.import.ox.tray.sending.generic = wird an dein Journal gesendet…

journal.window.import.ox.tray.view.import = Import ansehen

journal.window.import.ox.tray.waiting = wartet in der solstone-App

journal.window.import.preview.apple.daily.totals = { $quantity ->
        [one] { $count } Tagessumme
       *[other] { $count } Tagessummen
    }

journal.window.import.preview.apple.daily.totals.label = { $quantity ->
        [one] Tagessumme
       *[other] Tagessummen
    }

journal.window.import.preview.apple.left.out = { $quantity ->
        [one] { $count } andere Art ausgelassen, in der Zusammenfassung genannt
       *[other] { $count } andere Arten ausgelassen, in der Zusammenfassung genannt
    }

journal.window.import.preview.apple.logged = { $quantity ->
        [one] { $count } protokollierter Eintrag
       *[other] { $count } protokollierte Einträge
    }

journal.window.import.preview.apple.logged.label = { $quantity ->
        [one] protokollierter Eintrag
       *[other] protokollierte Einträge
    }

journal.window.import.preview.apple.mindful = { $quantity ->
        [one] { $count } Achtsamkeitssitzung
       *[other] { $count } Achtsamkeitssitzungen
    }

journal.window.import.preview.apple.mindful.label = { $quantity ->
        [one] Achtsamkeitssitzung
       *[other] Achtsamkeitssitzungen
    }

journal.window.import.preview.apple.move.listed = { $quantity ->
    [one] wenn du Ja sagst, kann bis zu { $count } Datensatz, der bereits in der Ansicht Aktivitäten aufgeführt ist, in die Facette dieses Imports wechseln
   *[other] wenn du Ja sagst, können bis zu { $count } Datensätze, die bereits in der Ansicht Aktivitäten aufgeführt sind, in die Facette dieses Imports wechseln
}

journal.window.import.preview.apple.nights = { $quantity ->
        [one] { $count } Nacht aus Schlafphasen zusammengesetzt
       *[other] { $count } Nächte aus Schlafphasen zusammengesetzt
    }

journal.window.import.preview.apple.nights.label = { $quantity ->
        [one] Nacht aus Schlafphasen zusammengesetzt
       *[other] Nächte aus Schlafphasen zusammengesetzt
    }

journal.window.import.preview.apple.readings = { $quantity ->
    [one] { $count } Messwert
   *[other] { $count } Messwerte
    }

journal.window.import.preview.apple.readings.label = { $quantity ->
        [one] Messwert
       *[other] Messwerte
    }

journal.window.import.preview.apple.workouts = { $quantity ->
        [one] { $count } Training
       *[other] { $count } Trainings
    }

journal.window.import.preview.apple.workouts.label = { $quantity ->
        [one] Training
       *[other] Trainings
    }

journal.window.import.preview.archive.days = { $quantity ->
        [one] { $count } Tag
       *[other] { $count } Tage
    }

journal.window.import.preview.archive.left.out = { $quantity ->
        [one] { $count } ausgelassen
       *[other] { $count } ausgelassen
    }

journal.window.import.preview.archive.recording.bytes = { $quantity ->
        [one] { $count } Aufnahme-Byte
       *[other] { $count } Aufnahme-Bytes
    }

journal.window.import.preview.archive.saved = { $quantity ->
        [one] { $count } Audio-Teil schon gespeichert
       *[other] { $count } Audio-Teile schon gespeichert
    }

journal.window.import.preview.archive.source.files = { $quantity ->
        [one] { $count } Ursprungsdatei
       *[other] { $count } Ursprungsdateien
    }

journal.window.import.preview.date.range = { $first_date } bis { $last_date }

journal.window.import.preview.skipped = { $quantity ->
        [one] { $count } übersprungen
       *[other] { $count } übersprungen
    }

journal.window.import.preview.storage.available = etwa { $needed } freier Speicherplatz nötig, { $free } verfügbar

journal.window.import.preview.workouts.move.listed = { $quantity ->
    [one] { $count } Training, das schon in der Ansicht Aktivitäten aufgeführt ist, würde von { $sources } in die Facette dieses Imports wechseln
   *[other] { $count } Trainings, die schon in der Ansicht Aktivitäten aufgeführt sind, würden von { $sources } in die Facette dieses Imports wechseln
}

journal.window.import.progress.archive.left.out = { $quantity ->
        [one] { $count } ausgelassen
       *[other] { $count } ausgelassen
    }

journal.window.import.progress.archive.processed = { $quantity ->
        [one] { $count } verarbeitet
       *[other] { $count } verarbeitet
    }

journal.window.import.progress.archive.processing = { $quantity ->
        [one] { $count } wartet auf die Verarbeitung
       *[other] { $count } warten auf die Verarbeitung
    }

journal.window.import.progress.archive.remaining = { $quantity ->
        [one] { $count } noch zu speichern
       *[other] { $count } noch zu speichern
    }

journal.window.import.progress.archive.saved = { $quantity ->
        [one] { $count } Audio-Teil gespeichert
       *[other] { $count } Audio-Teile gespeichert
    }

journal.window.import.progress.body.days = Tag { $days_done } von { $days_total }

journal.window.import.progress.completed.pages = { $quantity ->
        [one] teilweise extrahiert (1 Seite nicht verfügbar)
       *[other] teilweise extrahiert ({ $count } Seiten nicht verfügbar)
    }

journal.window.import.progress.completed.time = dauerte { $elapsed_time }

journal.window.import.progress.count.entities = { $quantity ->
        [one] { $count } Entität
       *[other] { $count } Entitäten
    }

journal.window.import.progress.count.entities.found = { $quantity ->
        [one] { $count } Entität gefunden
       *[other] { $count } Entitäten gefunden
    }

journal.window.import.progress.count.entries = { $quantity ->
        [one] { $count } Eintrag
       *[other] { $count } Einträge
    }

journal.window.import.progress.date.end = bis { $last_date }

journal.window.import.progress.date.start = von { $first_date }

journal.window.import.progress.items.ratio = { $total_quantity ->
        [one] { $processed }/{ $total } Element
       *[other] { $processed }/{ $total } Elemente
    }

journal.window.import.progress.reading.source = { $source } wird gelesen…

journal.window.import.progress.repeat.document = ein weiteres Dokument importieren

journal.window.import.progress.repeat.image = ein weiteres Bild importieren

journal.window.import.progress.stage.saving = Wird gespeichert…

journal.window.import.progress.thinking.held = { $quantity ->
    [one] { $count } zurückgehalten · { $health_link_start }unter Status prüfen{ $health_link_end }
   *[other] { $count } zurückgehalten · { $health_link_start }unter Status prüfen{ $health_link_end }
}

journal.window.import.progress.thinking.held.status =
    { $quantity ->
        [one] { $count } zurückgehalten · { $health_link_start }unter Status prüfen{ $health_link_end }
       *[other] { $count } zurückgehalten · { $health_link_start }unter Status prüfen{ $health_link_end }
    }

journal.window.import.progress.thinking.ready =
    { $total_quantity ->
        [one] { $ready } von { $total } Segment auffindbar
       *[other] { $ready } von { $total } Segmenten auffindbar
    }

journal.window.import.progress.thinking.unreadable = { $quantity ->
        [one] { $count } konnte nicht geprüft werden
       *[other] { $count } konnten nicht geprüft werden
    }

journal.window.import.progress.thinking.waiting = { $quantity ->
        [one] { $count } wartet
       *[other] { $count } warten
    }

journal.window.import.progress.time.elapsed = { $elapsed_time } vergangen

journal.window.import.progress.time.hours.minutes = { $hours } h { $minutes } min

journal.window.import.progress.time.minutes.seconds = { $minutes } min { $seconds } s

journal.window.import.progress.time.seconds = { $seconds } s

journal.window.import.progress.time.stage.total = { $stage_time } ({ $total_time } gesamt)

journal.window.import.removal.date.imported = importiert: { $day }

journal.window.import.removal.items.body.day = Körperdaten von { $day }

journal.window.import.removal.items.body.span = Körperdaten von { $first_day } bis { $last_day }

journal.window.import.removal.items.originals = { $quantity ->
        [one] die Originaldatei, die er behalten hat
       *[other] die { $original_count } Originaldateien, die er behalten hat
    }

journal.window.import.removal.items.segment.day = { $quantity ->
        [one] { $segment_count } Segment von { $day }
       *[other] { $segment_count } Segmente von { $day }
    }

journal.window.import.removal.items.segment.span = { $quantity ->
        [one] { $segment_count } Segment von { $first_day } bis { $last_day }
       *[other] { $segment_count } Segmente von { $first_day } bis { $last_day }
    }

journal.window.import.removal.items.workout.day = { $quantity ->
        [one] { $workout_count } Training von { $day }
       *[other] { $workout_count } Trainings von { $day }
    }

journal.window.import.removal.items.workout.span = { $quantity ->
        [one] { $workout_count } Training von { $first_day } bis { $last_day }
       *[other] { $workout_count } Trainings von { $first_day } bis { $last_day }
    }

journal.window.import.removal.receipt.erased.import = Import aus deinem Journal endgültig gelöscht

journal.window.import.removal.receipt.erased.imports = { $quantity ->
        [one] { $import_count } Import aus deinem Journal endgültig gelöscht
       *[other] { $import_count } Importe aus deinem Journal endgültig gelöscht
    }

journal.window.import.removal.receipt.gone.more = { $quantity ->
        [one] { $no_longer_listed } weiterer ist nicht mehr aufgeführt.
       *[other] { $no_longer_listed } weitere sind nicht mehr aufgeführt.
    }

journal.window.import.removal.receipt.import.erase.failed = dieser Import konnte nicht endgültig gelöscht werden

journal.window.import.removal.receipt.import.recover.failed = dieser Import konnte nicht wiederhergestellt werden

journal.window.import.removal.receipt.marked = { $quantity ->
        [one] { $marked_count } ließ sich nicht verschieben und ist unten markiert.
       *[other] { $marked_count } ließen sich nicht verschieben und sind unten markiert.
    }

journal.window.import.removal.receipt.moved.imports = { $quantity ->
        [one] { $import_count } Import in den Papierkorb verschoben
       *[other] { $import_count } Importe in den Papierkorb verschoben
    }

journal.window.import.removal.receipt.none.erased.note = { $quantity ->
        [one] such ihn unten oder im Papierkorb.
       *[other] such sie unten oder im Papierkorb.
    }

journal.window.import.removal.receipt.none.gone = { $quantity ->
        [one] er ist hier nicht mehr aufgeführt.
       *[other] sie sind hier nicht mehr aufgeführt.
    }

journal.window.import.removal.receipt.none.still = { $quantity ->
        [one] { $still_listed } ist noch in deinem Journal, unten markiert.
       *[other] { $still_listed } sind noch in deinem Journal, unten markiert.
    }

journal.window.import.removal.receipt.others.gone = { $quantity ->
        [one] der andere ist hier nicht mehr aufgeführt.
       *[other] die anderen sind hier nicht mehr aufgeführt.
    }

journal.window.import.removal.receipt.part.erased.note = { $quantity ->
        [one] der andere wurde nicht endgültig gelöscht. such ihn unten oder im Papierkorb.
       *[other] die anderen wurden nicht endgültig gelöscht. such sie unten oder im Papierkorb.
    }

journal.window.import.removal.receipt.part.recovered.note = { $quantity ->
        [one] der andere ist noch im Papierkorb. von dort kannst du es noch einmal versuchen.
       *[other] die anderen sind noch im Papierkorb. von dort kannst du es noch einmal versuchen.
    }

journal.window.import.removal.receipt.partial.erase = { $quantity ->
        [one] { $completed_quantity ->
        [one] { $completed_count } von { $import_count } endgültig gelöscht
       *[other] { $completed_count } von { $import_count } endgültig gelöscht
    }
       *[other] { $completed_quantity ->
        [one] { $completed_count } von { $import_count } endgültig gelöscht
       *[other] { $completed_count } von { $import_count } endgültig gelöscht
    }
    }

journal.window.import.removal.receipt.partial.move = { $quantity ->
        [one] { $completed_quantity ->
        [one] { $completed_count } von { $import_count } in den Papierkorb verschoben
       *[other] { $completed_count } von { $import_count } in den Papierkorb verschoben
    }
       *[other] { $completed_quantity ->
        [one] { $completed_count } von { $import_count } in den Papierkorb verschoben
       *[other] { $completed_count } von { $import_count } in den Papierkorb verschoben
    }
    }

journal.window.import.removal.receipt.partial.recover = { $quantity ->
        [one] { $completed_quantity ->
        [one] { $completed_count } von { $import_count } wiederhergestellt
       *[other] { $completed_count } von { $import_count } wiederhergestellt
    }
       *[other] { $completed_quantity ->
        [one] { $completed_count } von { $import_count } wiederhergestellt
       *[other] { $completed_count } von { $import_count } wiederhergestellt
    }
    }

journal.window.import.removal.receipt.recovered.import = Import wiederhergestellt

journal.window.import.removal.receipt.recovered.imports = { $quantity ->
        [one] { $import_count } Import wiederhergestellt
       *[other] { $import_count } Importe wiederhergestellt
    }

journal.window.import.removal.receipt.still = { $quantity ->
        [one] { $still_listed } ließ sich nicht verschieben und ist noch in deinem Journal, unten markiert.
       *[other] { $still_listed } ließen sich nicht verschieben und sind noch in deinem Journal, unten markiert.
    }

journal.window.import.removal.shared.erase = { $quantity ->
        [one] an einem Tag bleibt ein Teil der importierten Daten erhalten, ohne endgültig gelöscht zu werden. ein früherer Import hat sie zuerst in dein Journal gebracht. sie gehören weiter zu diesem früheren Import.
       *[other] an { $shared_days } Tagen bleibt ein Teil der importierten Daten erhalten, ohne endgültig gelöscht zu werden. ein früherer Import hat sie zuerst in dein Journal gebracht. sie gehören weiter zu diesem früheren Import.
    }

journal.window.import.removal.shared.move = { $quantity ->
        [one] an einem Tag bleibt ein Teil der importierten Daten erhalten. ein früherer Import hat sie zuerst in dein Journal gebracht. sie gehören weiter zu diesem früheren Import.
       *[other] an { $shared_days } Tagen bleibt ein Teil der importierten Daten erhalten. ein früherer Import hat sie zuerst in dein Journal gebracht. sie gehören weiter zu diesem früheren Import.
    }

journal.window.import.removal.waiting.many.imports = { $quantity ->
        [one] das Segment von ihnen, das bereits einzeln im Papierkorb liegt, wird mit ihnen endgültig gelöscht.
       *[other] die { $waiting_segments } Segmente von ihnen, die bereits einzeln im Papierkorb liegen, werden mit ihnen endgültig gelöscht.
    }

journal.window.import.removal.waiting.one.import = { $quantity ->
        [one] das Segment von ihm, das bereits einzeln im Papierkorb liegt, wird mit ihm endgültig gelöscht.
       *[other] die { $waiting_segments } Segmente von ihm, die bereits einzeln im Papierkorb liegen, werden mit ihm endgültig gelöscht.
    }

journal.window.import.response.apple.insufficient.space = dieser Import braucht etwa{ $slot1 }{ $need }{ $slot2 }frei, und diese Festplatte hat{ $slot3 }{ $free }{ $slot4 }frei, wie das System es meldet. gib etwa{ $slot5 }{ $difference } frei, dann starte ihn.

journal.window.import.response.apple.journal.heic.skipped = { $quantity ->
    [one] 1 HEIC-Foto wurde ausgelassen. importiere den Ordner über die solstone-App auf deinem iPhone, iPad oder Mac, um HEIC-Fotos einzubeziehen.
   *[other] { $count } HEIC-Fotos wurden ausgelassen. importiere den Ordner über die solstone-App auf deinem iPhone, iPad oder Mac, um HEIC-Fotos einzubeziehen.
}

journal.window.import.response.error.a.required.field.is.missing = ein erforderliches Feld fehlt.

journal.window.import.response.error.add.already.there = die Bilder in diesem { $slot1 } sind bereits hinzugefügt.

journal.window.import.response.error.add.encrypted.chats = dieses { $slot1 } ist der separate Download deiner verschlüsselten Chats. diese können noch nicht übernommen werden.

journal.window.import.response.error.add.holds.records = dieses { $slot1 } enthält Beiträge, Chats oder andere Aktivitäten und muss deshalb separat importiert werden. Bilder darin, die zu diesem Import gehören, können nicht hinzugefügt werden.

journal.window.import.response.error.add.no.space = auf dem Computer, auf dem dein Journal läuft, ist nicht genug Speicherplatz frei, um dieses { $slot1 } hinzuzufügen. gib Speicherplatz frei und füge es dann noch einmal hinzu.

journal.window.import.response.error.add.none.wanted = keines der Bilder in diesem { $slot1 } gehört zu den Beiträgen und Chats, die du für den Import ausgewählt hast.

journal.window.import.response.error.add.not.waiting = dieses { $slot1 } wurde nicht hinzugefügt, weil dieser Import woanders gestartet, verworfen oder geändert wurde. geh zurück zu deinen Importen, um den aktuellen Stand zu sehen.

journal.window.import.response.error.add.several.folders = dieses { $slot1 } enthält mehr als einen Download, deshalb wurde nichts hinzugefügt. füge jedes { $slot1 } so hinzu, wie du es von { $slot2 } bekommen hast.

journal.window.import.response.error.add.too.large = mit diesem { $slot1 } wäre dieser Import zu groß. wähle hier einen kürzeren Zeitraum und füge das { $slot1 } noch einmal hinzu, oder starte mit dem, was schon da ist.

journal.window.import.response.error.add.unreadable = dieses { $slot1 } oder die daraus benötigten Bilder konnten nicht gelesen werden. lade es noch einmal herunter und füge es dann hier hinzu.

journal.window.import.response.error.could.not.read.progress = das Lesen des Importfortschritts ist nicht gelungen

journal.window.import.response.error.one.of.those.values.couldn.t = einer dieser Werte konnte nicht verwendet werden.

journal.window.import.response.error.something.changed.so.choose.the.source = etwas hat sich geändert, also wähle die Quelle erneut.

journal.window.import.response.error.that.action.isn.t.available.in = diese Aktion ist im aktuellen Zustand nicht verfügbar.

journal.window.import.response.error.that.archive.couldn.t.be.previewed = die Vorschau dieses Archivs ist nicht gelungen.

journal.window.import.response.error.that.delete.couldn.t.be.read = die Löschanfrage war nicht lesbar. es wurde nichts gelöscht.

journal.window.import.response.error.that.file.is.too.large.to = diese Datei ist zu groß für den Import.

journal.window.import.response.error.that.file.isn.t.available = diese Datei ist nicht verfügbar.

journal.window.import.response.error.that.import.couldn.t.be.moved = dieser Import ließ sich nicht verschieben, also wurde nichts gelöscht.

journal.window.import.response.error.that.import.couldn.t.be.started = das Starten dieses Imports ist nicht gelungen, weil er schon vorhanden ist.

journal.window.import.response.error.that.import.isn.t.in.your = dieser Import ist nicht in deinem Journal.

journal.window.import.response.error.that.import.metadata.couldn.t.be = das Aktualisieren dieser Import-Metadaten ist nicht gelungen.

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = das Lesen dieser Import-Metadaten ist nicht gelungen.

journal.window.import.response.error.that.imported.content.couldn.t.be = das Lesen dieses importierten Inhalts ist nicht gelungen.

journal.window.import.response.error.the.import.could.not.be.prepared = die Vorbereitung des Imports ist nicht gelungen.

journal.window.import.response.error.there.are.no.files.to.bring = es gibt keine Dateien zum Importieren.

journal.window.import.response.error.there.is.nothing.new.in.this = in dieser Quelle gibt es nichts Neues zu importieren.

journal.window.import.response.error.there.s.nothing.to.browse.for = für diesen Import gibt es nichts zum Durchsehen.

journal.window.import.response.error.this.export.is.over.gb.in = dieser Export ist über 2 { $slot1 }. in { $slot2 } exportiere ihn erneut in kleineren Teilen.

journal.window.import.response.error.this.import.can.t.be.deleted = dieser Import lässt sich hier nicht löschen.

journal.window.import.response.error.this.import.has.already.started = dieser Import ist schon gestartet.

journal.window.import.response.error.this.import.or.its.source.wasn = dieser Import oder seine Quelle wurde nicht gefunden, also wähle die Quelle erneut.

journal.window.import.response.error.this.import.s.source.or.date = die Quelle oder das Datum dieses Imports ist nicht gültig.

journal.window.import.response.error.this.journal.couldn.t.be.exported = dieses Journal konnte nicht exportiert werden.

journal.window.import.response.error.this.looks.like.a.strava.download = das wirkt wie ein { $slot1 }-Download. dein Journal hat ihn nicht behalten. nutze die { $slot2 }-Karte, damit es nur deine Trainings liest.

journal.window.import.response.error.your.journal.can.t.open.heic = dein Journal öffnet keine { $slot1 }- oder { $slot2 }-Fotos direkt. füge das Foto über die solstone-App auf deinem Telefon oder Computer hinzu, oder konvertiere es zuerst in { $slot3 }.

journal.window.import.response.error.your.journal.couldn.t.finish.that = dein Journal konnte das Löschen nicht abschließen. lade neu und prüfe den Status.

journal.window.import.response.error.your.journal.couldn.t.move.that = dein Journal konnte das nicht in den Papierkorb verschieben, also wurde nichts gelöscht.

journal.window.import.response.error.your.journal.s.background.service.isn = der Hintergrunddienst deines Journals läuft nicht. starte ihn, dann versuch es noch einmal.

journal.window.import.response.evernote.count.attachment = { $quantity ->
        [one] 1 Anhang
       *[other] { $count } Anhänge
    }

journal.window.import.response.evernote.count.note = { $quantity ->
        [one] 1 Notiz
       *[other] { $count } Notizen
    }

journal.window.import.response.evernote.empty = dieser Export hat keine Notizen.

journal.window.import.response.evernote.ended.empty = dieser Export endete vorzeitig. 0 Notizen kamen an.

journal.window.import.response.evernote.finish.already.in.journal = diese Notizen sind schon in deinem Journal.

journal.window.import.response.evernote.finish.attachments = { $quantity ->
        [one] 1 Anhang kam mit ihnen an.
       *[other] { $count } Anhänge kamen mit ihnen an.
    }

journal.window.import.response.evernote.finish.attachments.single.note = { $quantity ->
        [one] 1 Anhang kam mit ihr an.
       *[other] { $count } Anhänge kamen mit ihr an.
    }

journal.window.import.response.evernote.finish.brought.in = { $quantity ->
        [one] 1 Notiz hereingeholt.
       *[other] { $count } Notizen hereingeholt.
    }

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed = { $quantity ->
        [one] Änderungen an 1 Notiz, die schon hier war, hereingeholt.
       *[other] Änderungen an { $count } Notizen, die schon hier waren, hereingeholt.
    }

journal.window.import.response.evernote.finish.dated.after.today = { $quantity ->
        [one] 1 Notiz ist nach heute datiert und wurde ausgelassen.
       *[other] { $count } Notizen sind nach heute datiert und wurden ausgelassen.
    }

journal.window.import.response.evernote.finish.ended.early = { $quantity ->
        [one] dieser Export endete vorzeitig. 1 Notiz kam an.
       *[other] dieser Export endete vorzeitig. { $count } Notizen kamen an.
    }

journal.window.import.response.evernote.finish.no.date = { $quantity ->
        [one] 1 Notiz hat kein Datum und wurde ausgelassen.
       *[other] { $count } Notizen haben kein Datum und wurden ausgelassen.
    }

journal.window.import.response.evernote.notebook = Notizen, die diesen Namen teilen, bleiben zusammen.

journal.window.import.response.evernote.preview.dated = { $notes }, von { $first } bis { $last }. { $attachments }.

journal.window.import.response.evernote.preview.encrypted = { $quantity ->
        [one] 1 Notiz hat einen verschlüsselten Teil, der ausgelassen wird.
       *[other] { $count } Notizen haben einen verschlüsselten Teil, der ausgelassen wird.
    }

journal.window.import.response.evernote.preview.undated = { $notes }. { $attachments }.

journal.window.import.response.evernote.type = diese Datei ist kein { $slot1 }-Export.

journal.window.import.response.originals.read = diese Auswahl ließ sich nicht laden.

journal.window.import.response.originals.unknown.source = unbekannte Importquelle

journal.window.import.response.originals.write = diese Auswahl ließ sich nicht speichern. versuch es noch einmal.

journal.window.import.response.preview.apple.go.ahead = das Speichern eines { $slot1 }-Exports braucht deine Freigabe, also wurde nichts daraus hereingeholt.{ $slot2 }{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = { $slot1 }-Datensätze

journal.window.import.response.preview.archive.other.files = andere Archivdateien

journal.window.import.response.preview.embedded.body = ein Journal auf einem Computer importiert { $slot1 }-Exporte und { $slot2 }-Daten. deshalb wurde hier nichts importiert.

journal.window.import.response.preview.force.day = Hinweis: Datei vom{ $slot1 }{ $fileday }, früherer Import mit dem Datum{ $slot2 }{ $previous }. Import mit { $slot3 } nutzt{ $slot4 }{ $planned }. vorhandene Segmente bleiben am alten Datum.{ $slot5 }

journal.window.import.response.removal.set.failed = dein Journal konnte es nicht in den Papierkorb verschieben.

journal.window.import.response.removal.set.held = { $reason }.

journal.window.import.response.removal.set.not.allowed = dieser Import lässt sich hier nicht löschen.

journal.window.import.response.removal.set.unreadable = ein Teil dieses Imports ließ sich nicht lesen, also wurde nichts davon gelöscht

journal.window.import.scope.audio.video = Audio oder Video

journal.window.import.scope.blog.export = Blog-Export

journal.window.import.scope.calendar.file = Kalenderdatei

journal.window.import.scope.desktop.export.zip = Export-ZIP · am besten am Computer

journal.window.import.scope.document.file = Dokument

journal.window.import.scope.export.csv = Export-CSV

journal.window.import.scope.export.zip = Export-ZIP

journal.window.import.scope.export.zip.csv = Export-ZIP oder CSV

journal.window.import.scope.export.zip.json = Export-ZIP oder JSON

journal.window.import.scope.image.file = Bild

journal.window.import.scope.local.folder = lokaler Ordner

journal.window.import.scope.notebook.file = Notizbuch-Datei

journal.window.import.scope.paste.text = eingefügter Text

journal.window.import.section.heading.confirm.import.details = Importdetails bestätigen

journal.window.import.section.heading.import.history = Importverlauf

journal.window.import.section.heading.quick.import = Schnellimport

journal.window.import.section.heading.sync.sources = Abgleichquellen

journal.window.import.selection.additional = { $quantity ->
        [one] und { $additional_count } mehr
       *[other] und { $additional_count } mehr
    }

journal.window.import.selection.count = { $quantity ->
        [one] { $selected_count } ausgewählt
       *[other] { $selected_count } ausgewählt
    }

journal.window.import.selection.file.name = { $file_name } auswählen

journal.window.import.source.apple.health.description = importiere deine Trainings, deinen Schlaf und deine Messwerte aus einem { $slot1 }-Export

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = lade export.zip aus der Health-App auf deinem iPhone hoch

journal.window.import.source.apple.journal.description = Einträge, Fotos und Sprachaufnahmen aus einem { $slot1 }-Export übernehmen

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = { $slot1 } von deinem iPhone, iPad oder Mac hochladen

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = importiere { $slot1 }-Aufnahmen mit ihrer ursprünglichen Aufnahmezeit

journal.window.import.source.audio.archive.name = Audio-Archiv

journal.window.import.source.audio.archive.upload.prompt = füge den vollständigen Pfad zu deinem Aufnahmeordner ein

journal.window.import.source.blog.description = Beiträge und Kommentare aus einem alten Blog in dein Journal übernehmen

journal.window.import.source.blog.name = alte Blogs

journal.window.import.source.blog.upload.prompt = Blog-Export wählen

journal.window.import.source.chatgpt.description = importiere deinen Gesprächsverlauf aus { $slot1 }

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = lade deine { $slot1 }-Export-{ $slot2 }-Datei hoch

journal.window.import.source.claude.description = importiere deinen Gesprächsverlauf aus { $slot1 }

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = lade deine { $slot1 }-Export-{ $slot2 }-Datei hoch

journal.window.import.source.day.one.description = Einträge und Anhänge aus einem { $slot1 }-Journal

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = { $slot3 } aus einem { $slot1 }-{ $slot2 }-Export wählen

journal.window.import.source.daylio.choose = { $slot1 }-{ $slot2 }-Datei wählen

journal.window.import.source.daylio.description = in { $slot1 } gespeicherte Stimmungen, Aktivitäten und Notizen übernehmen

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = importiere ein { $slot1 }-Dokument

journal.window.import.source.document.name = Dokument

journal.window.import.source.document.upload.prompt = lade eine { $slot1 }-Datei hoch

journal.window.import.source.evernote.description = importiere Notizen aus einem { $slot1 }-Export

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = lade einen { $slot1 }-Export hoch

journal.window.import.source.facebook.description = Beiträge, Kommentare, Veranstaltungen und Chats aus einem { $slot1 }-Export

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = { $slot2 } aus deinem { $slot1 }-Export wählen

journal.window.import.source.gemini.description = importiere deinen Aktivitätsverlauf aus Google { $slot1 }

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = lade deine { $slot1 }-{ $slot2 }-Datei hoch

journal.window.import.source.ics.description = importiere Termine aus { $slot1 }, { $slot2 } oder { $slot3 }

journal.window.import.source.ics.name = Kalender

journal.window.import.source.ics.upload.prompt = lade deine { $slot1 }-Datei oder den { $slot2 }-Export hoch

journal.window.import.source.image.description = füge ein Foto oder Bildschirmfoto hinzu und lass ein Modell beschreiben, was darin ist

journal.window.import.source.image.name = Bild

journal.window.import.source.image.upload.prompt = lade ein Bild hoch ({ $slot1 }, { $slot2 }, { $slot3 }, { $slot4 })

journal.window.import.source.journal.archive.description = importiere den vollständigen Export eines anderen Journals

journal.window.import.source.journal.archive.name = Journal

journal.window.import.source.journal.archive.upload.prompt = lade deine Journal-Export-{ $slot1 }-Datei hoch

journal.window.import.source.linkedin.description = Beiträge, Kommentare, Kontakte, Veranstaltungen und Nachrichten aus einem { $slot1 }-Export

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = { $slot1 } aus deinem { $slot2 }-Export wählen

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.description = Notizen und Bilder aus einem { $slot1 }-Export

journal.window.import.source.mem.upload.prompt = { $slot1 } aus deinem { $slot2 }-Export wählen

journal.window.import.source.quick.description = füge Text ein oder leg eine beliebige Datei für den Schnellimport ab

journal.window.import.source.quick.name = Schnellimport

journal.window.import.source.quick.upload.prompt = füge Text ein oder zieh eine Datei und leg sie ab

journal.window.import.source.recording.description = importiere Audio aus Besprechungen oder Gesprächen

journal.window.import.source.recording.name = Besprechungs-Audio

journal.window.import.source.recording.upload.prompt = lade eine Audio-, Video- oder Bilddatei hoch

journal.window.import.source.strava.description = importiere deine Trainings aus einem { $slot1 }-Download

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = lade deinen { $slot1 }-Download { $slot2 } hoch, oder nur { $slot3 } daraus

journal.window.import.stage.names.audio.segmenting.splitting.audio = Audio wird aufgeteilt…

journal.window.import.stage.names.cleanup.finishing.up = wird abgeschlossen…

journal.window.import.stage.names.detection.detecting.content.type = Inhaltstyp wird erkannt…

journal.window.import.stage.names.entities.merging.entities = Entitäten werden zusammengeführt…

journal.window.import.stage.names.execution.reading.the.import = Import wird gelesen…

journal.window.import.stage.names.facets.merging.facets = Facetten werden zusammengeführt…

journal.window.import.stage.names.importing.reading.the.import = Import wird gelesen…

journal.window.import.stage.names.imports.copying.prior.imports = vorherige Importe werden kopiert…

journal.window.import.stage.names.indexing.building.search.index = Suchindex wird aufgebaut…

journal.window.import.stage.names.initialization.preparing = wird vorbereitet…

journal.window.import.stage.names.processing.processing.entries = Einträge werden verarbeitet…

journal.window.import.stage.names.segmenting.preparing.segments = Segmente werden vorbereitet…

journal.window.import.stage.names.segments.merging.segments = Segmente werden zusammengeführt…

journal.window.import.stage.names.transcribing.transcribing.audio = Audio wird transkribiert…

journal.window.import.stage.names.transcription.transcribing.audio = Audio wird transkribiert…

journal.window.import.stage.names.writing.writing.to.journal = wird ins Journal geschrieben…

journal.window.import.status.completed = abgeschlossen

journal.window.import.status.conflict.already.imported = diese Datei hast du schon importiert. gelöschte Teile kannst du aus dem Papierkorb wiederherstellen. oder lösche den ganzen Import und importiere die Datei erneut.

journal.window.import.status.conflict.already.started = dieser Import ist schon gestartet. prüfe den Fortschritt in deinen Importen.

journal.window.import.status.conflict.changed = dieser Import hat sich geändert. lade die Seite neu und versuch es noch einmal.

journal.window.import.status.error.failed = Import fehlgeschlagen

journal.window.import.status.error.never.completed = Import wurde nie abgeschlossen

journal.window.import.status.error.unavailable = Importstatus nicht verfügbar

journal.window.import.status.error.unconfirmed = ob dieser Import abgeschlossen ist, ließ sich nicht bestätigen.

journal.window.import.status.error.with.stage = { $error } ({ $stage })

journal.window.import.status.failed = nicht gelungen

journal.window.import.status.pending = ausstehend

journal.window.import.status.running = läuft

journal.window.import.status.stage.execution = Verarbeiten der Datei

journal.window.import.status.stage.finalization = Abschließen

journal.window.import.status.stage.interrupted = unterbrochen

journal.window.import.status.stage.publication = Speichern in deinem Journal

journal.window.import.status.stage.storage = Prüfen des gespeicherten Status

journal.window.import.status.stage.timeout = Zeitüberschreitung

journal.window.import.status.status.unavailable = Status nicht verfügbar

journal.window.import.status.stopped = gestoppt

journal.window.import.status.text.any.supported.file = jede unterstützte Datei

journal.window.import.status.text.failed = nicht gelungen

journal.window.import.status.text.paste.the.full.path.to.your = füge den vollständigen Pfad zu deinem Ordner ein

journal.window.import.status.text.please.provide.a.file.or.paste = Bitte gib eine Datei an oder füge Text ein

journal.window.import.status.text.select.a.file.to.import = wähle eine Datei zum Importieren

journal.window.import.status.text.the.date.is.required.before.starting = das Datum ist erforderlich, bevor der Import gestartet wird.

journal.window.import.status.text.unknown.error = unbekannter Fehler

journal.window.import.status.text.validation.failed = Validierung ist nicht gelungen

journal.window.import.status.unconfirmed = unbestätigt

journal.window.import.strings.activities.activities = Aktivitäten

journal.window.import.strings.artifact.paths.artifact.paths = Artefaktpfade

journal.window.import.strings.body.didnt.start.didn.t.start = nicht gestartet

journal.window.import.strings.body.failed.not.brought.in = nicht importiert

journal.window.import.strings.body.partly.saved.partly.saved = teilweise gespeichert

journal.window.import.strings.body.stopped.stopped = gestoppt

journal.window.import.strings.check.status.check.status = Status prüfen

journal.window.import.strings.checking.status.checking.status = Status wird geprüft…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = wem die Journale gehören, ist unterschiedlich angegeben

journal.window.import.strings.completed.at.completed.at = abgeschlossen am

journal.window.import.strings.completed.completed = abgeschlossen

journal.window.import.strings.created.files.created.files = erstellte Dateien

journal.window.import.strings.date.range.date.range = Datumsbereich

journal.window.import.strings.date.source.date.source = Datumsquelle

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = Importzeit (kein Datum im Foto)

journal.window.import.strings.date.source.owner.chosen.by.you = von dir gewählt

journal.window.import.strings.date.source.photo.from.photo = vom Foto

journal.window.import.strings.decisions.decisions = Entscheidungen

journal.window.import.strings.delete.import.delete.this.import = diesen Import löschen

journal.window.import.strings.detected.time.detected.time = erkannte Zeit

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = Importdetails können nicht angezeigt werden

journal.window.import.strings.entities.entities = Entitäten

journal.window.import.strings.entries.entries = Einträge

journal.window.import.strings.error.error = Fehler

journal.window.import.strings.facets.facets = Facetten

journal.window.import.strings.failed.at.failed.at = nicht gelungen am

journal.window.import.strings.failed.failed = nicht gelungen

journal.window.import.strings.failed.line.failed.while.processing = bei der Verarbeitung nicht gelungen

journal.window.import.strings.failed.stage.failed.stage = fehlgeschlagene Phase

journal.window.import.strings.file.file = Datei

journal.window.import.strings.file.size.file.size = Dateigröße

journal.window.import.strings.files.created.files.created = Dateien erstellt

journal.window.import.strings.files.files = Dateien

journal.window.import.strings.has.gaps.contains.gaps = enthält Lücken

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = Bild ohne visuelle Beschreibung gespeichert

journal.window.import.strings.import.time.import.time = Importzeit

journal.window.import.strings.imports.imports = Importe

journal.window.import.strings.merge.highlights.merge.highlights = wichtige Ergebnisse der Zusammenführung

journal.window.import.strings.merge.summary.merge.summary = Zusammenfassung der Zusammenführung

journal.window.import.strings.mime.type.mime.type = MIME-Typ

journal.window.import.strings.not.started.not.started = nicht gestartet

journal.window.import.strings.nothing.to.import.nothing.to.import = nichts zu importieren

journal.window.import.strings.original.file.original.file = Originaldatei

journal.window.import.strings.pending.pending = ausstehend

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = kein Datum im Foto · zur Importzeit platziert

journal.window.import.strings.preparing.preview.preparing.preview = Vorschau wird vorbereitet…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = eine Vorschau ließ sich nicht vorbereiten. versuch es noch einmal.

journal.window.import.strings.preview.import.preview.import = Importvorschau anzeigen

journal.window.import.strings.processing.facts.processing.facts = Details zur Verarbeitung

journal.window.import.strings.processing.processing = wird verarbeitet…

journal.window.import.strings.profile.link.review.profile.settings = Profileinstellungen prüfen

journal.window.import.strings.raw.payload.raw.payload = rohe Nutzdaten

journal.window.import.strings.running.running = läuft

journal.window.import.strings.saved.saved = gespeichert

journal.window.import.strings.segments.segments = Segmente

journal.window.import.strings.setting.setting = Kontext

journal.window.import.strings.source.source = Quelle

journal.window.import.strings.staged.entities.staged.entities = zurückgehaltene Entitäten, nicht hinzugefügt

journal.window.import.strings.staging.staging = Vormerkungen

journal.window.import.strings.start.import.start.import = Import starten

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = es ließ sich nicht bestätigen, ob der Import gestartet wurde. prüfe den Status, bevor du etwas anderes tust.

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = diese Datei ist gespeichert, aber ihr Verlauf bestätigt nicht, ob der Import gestartet wurde.

journal.window.import.strings.start.unknown.start.status.unknown = Startstatus unbekannt

journal.window.import.strings.starting.starting = wird gestartet…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = der Status des Imports ließ sich nicht laden. prüfe erneut.

journal.window.import.strings.status.unavailable.import.status.unavailable = Importstatus nicht verfügbar

journal.window.import.strings.summary.errors.summary.errors = Fehler der Zusammenfassung

journal.window.import.strings.target.day.target.day = Zieltag

journal.window.import.strings.unavailable.pages.unavailable.pages = Seiten nicht verfügbar

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = ob dieser Import abgeschlossen ist, ließ sich nicht bestätigen.

journal.window.import.strings.unconfirmed.import.unconfirmed = Import unbestätigt

journal.window.import.strings.untimed.transcript = keine Zeiten zu Redebeiträgen in dieser Datei gefunden, daher ist sie als ein Segment zum Importbeginn gelandet, jede Zeile wie geschrieben. wenn deine Transkripte Zeiten in einem Format markieren, das das Journal noch nicht liest, { $ask_start }bitte uns, es hinzuzufügen{ $ask_end }.

journal.window.import.strings.upload.facts.upload.facts = Details zum Upload

journal.window.import.strings.uploaded.at.uploaded.at = hochgeladen am

journal.window.import.strings.view.day.view.that.day = diesen Tag ansehen

journal.window.import.switcher.lede = Dateien und Exporte, die du zur Übernahme ausgewählt hast.

journal.window.import.switcher.review.sr = ({ $count } bereit zum Prüfen)

journal.window.import.transfer.action.cancel = abbrechen

journal.window.import.transfer.browser.note = lass diese Seite geöffnet, bis die Übertragung fertig ist. falls sie stoppt, wähle dieselbe Datei in diesem Browser erneut aus. dann geht es an derselben Stelle weiter.

journal.window.import.transfer.checking = { $filename } · die vollständige Datei wird geprüft

journal.window.import.transfer.detail.progress = { $filename } · { $sent } von { $total } ({ $percent } %)

journal.window.import.transfer.discard.action = Upload verwerfen

journal.window.import.transfer.discard.body.device = die bisher in dein Journal hochgeladenen { $sent } werden verworfen. du musst den Upload neu starten. auf deinem Gerät ({ $device }) ändert sich nichts.

journal.window.import.transfer.discard.body.empty = dieser Upload wird gestoppt. du musst ihn neu starten. auf deinem Gerät ändert sich nichts.

journal.window.import.transfer.discard.body.generic = die bisher in dein Journal hochgeladenen { $sent } werden verworfen. du musst den Upload neu starten. auf deinem Gerät ändert sich nichts.

journal.window.import.transfer.discard.keep.paused = pausierten Upload behalten

journal.window.import.transfer.discard.keep.uploading = weiter hochladen

journal.window.import.transfer.discard.title = diesen Upload verwerfen?

journal.window.import.transfer.error.expired = dieser unvollständige Import ist nicht mehr offen. versuch es erneut, um von vorn zu beginnen.

journal.window.import.transfer.error.integrity = die Datei ist nicht unversehrt angekommen. versuche, sie erneut zu senden.

journal.window.import.transfer.error.no.space = für diese Datei mit { $total } reicht der Platz gerade nicht aus. gib am Speicherort deines Journals Platz frei oder brich unvollständige Importe ab. versuch es dann erneut.

journal.window.import.transfer.paused.device.detail = { $filename } · { $sent } von { $total } · hier geht es weiter, sobald dein Gerät ({ $device }) wieder sendet

journal.window.import.transfer.paused.device.heading = pausiert · von deinem Gerät ({ $device })

journal.window.import.transfer.paused.generic.detail = { $filename } · { $sent } von { $total } · hier geht es weiter, sobald wieder gesendet wird

journal.window.import.transfer.paused.generic.heading = pausiert · von einem gekoppelten Gerät

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $sent } von { $total } · wähle dieselbe Datei im ursprünglichen Browser erneut aus, um an dieser Stelle weiterzumachen

journal.window.import.transfer.paused.other.browser.heading = pausiert · von einem Browser

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $sent } von { $total } · wird weiter versucht, solange diese Seite geöffnet ist

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $sent } von { $total } · wähle dieselbe Datei in diesem Browser erneut aus, um hier weiterzumachen

journal.window.import.transfer.paused.this.browser.heading = pausiert · von diesem Browser

journal.window.import.transfer.receiving.browser = Empfang von einem Browser

journal.window.import.transfer.receiving.device = Empfang von deinem Gerät ({ $device })

journal.window.import.transfer.receiving.generic = Empfang von einem gekoppelten Gerät

journal.window.import.transfer.sending.this.browser = wird von diesem Browser gesendet

journal.window.import.unit.record = Datensatz

journal.window.import.unit.records = Datensätze

journal.window.import.upload.accepted.formats = akzeptiert { $formats }

journal.window.import.upload.duplicate.running = dieser Import läuft bereits.

journal.window.import.upload.duplicate.running.named = dieser Import läuft bereits als { $import_id }.

journal.window.import.upload.duplicate.saved = diese Datei war bereits vorgemerkt.

journal.window.import.upload.duplicate.saved.named = diese Datei war bereits als { $import_id } vorgemerkt.

journal.window.import.upload.saved.named = { $name }: gespeichert

journal.window.import.upload.saved.setup.unconfirmed = { $name }: gespeichert, aber die Import-Einrichtung ließ sich nicht bestätigen. prüfe deine Importe, bevor du es erneut wählst.

journal.window.import.visible.text.a.short.note.about.what.this = eine kurze Notiz, worum es geht, damit du es später leichter findest

journal.window.import.visible.text.checking.import = Import wird geprüft…

journal.window.import.visible.text.completed = abgeschlossen

journal.window.import.visible.text.configure.and.start = Optionen

journal.window.import.visible.text.contains.gaps = enthält Lücken

journal.window.import.visible.text.content = Inhalt

journal.window.import.visible.text.couldn.t.check.status.reload.to = der Status ließ sich nicht prüfen. lade neu und versuch es erneut.

journal.window.import.visible.text.couldn.t.load.import.details = die Importdetails ließen sich nicht laden.

journal.window.import.visible.text.couldn.t.load.more.imports = weitere Importe ließen sich nicht laden.

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = diese Auswahl ließ sich nicht laden. öffne den Import erneut und versuch es noch einmal.

journal.window.import.visible.text.couldn.t.save.this.choice.try = diese Auswahl ließ sich nicht speichern. versuch es noch einmal.

journal.window.import.visible.text.date.range = Datumsbereich:

journal.window.import.visible.text.drop.a.file.here.or.choose = lege eine Datei hier ab oder wähle eine aus

journal.window.import.visible.text.duration = Dauer:

journal.window.import.visible.text.entities.seeded = Entitäten angelegt:

journal.window.import.visible.text.entries.written = Einträge geschrieben:

journal.window.import.visible.text.error = Fehler:

journal.window.import.visible.text.error.loading.content = Fehler beim Laden des Inhalts

journal.window.import.visible.text.error.loading.content.variant2 = Fehler beim Laden des Inhalts

journal.window.import.visible.text.folder.saved.but.import.setup.could = Ordner gespeichert, aber die Import-Einrichtung ließ sich nicht bestätigen. prüfe deine Importe, bevor du ihn erneut wählst.

journal.window.import.visible.text.import.id = Import-ID:

journal.window.import.visible.text.leave.this.empty.to.use.recording = lass das leer, um die Dateinamen der Aufnahmen zu verwenden. ein Manifest und seine Aufnahmen müssen zusammen im ausgewählten Ordner liegen. das Manifest kann eigene Zeiten angeben.

journal.window.import.visible.text.loading = wird geladen…

journal.window.import.visible.text.loading.content = Inhalt wird geladen…

journal.window.import.visible.text.loading.imports = Importe werden geladen…

journal.window.import.visible.text.no.content.available = Kein Inhalt verfügbar

journal.window.import.visible.text.no.creation.date.was.found.in = in dieser Datei wurde kein Erstellungsdatum gefunden. wähle ihr Datum oder behalte das Hochladedatum.

journal.window.import.visible.text.no.items.found = keine Elemente gefunden

journal.window.import.visible.text.optional = (optional)

journal.window.import.visible.text.original.saved.description.unavailable = Original gespeichert (Beschreibung nicht verfügbar)

journal.window.import.visible.text.overview = Überblick

journal.window.import.visible.text.overview.unavailable = Übersicht nicht verfügbar

journal.window.import.visible.text.paste.text.or.drop.a.file = füge Text ein oder lege eine Datei ab. vor dem Import bestätigst du das Datum.

journal.window.import.visible.text.preparing.preview = Vorschau wird vorbereitet…

journal.window.import.visible.text.preview.import = Importvorschau anzeigen

journal.window.import.visible.text.preview.then.merge.your.archive = Vorschau anzeigen, dann dein Archiv zusammenführen

journal.window.import.visible.text.preview.your.recordings = Vorschau deiner Aufnahmen

journal.window.import.visible.text.progress = Fortschritt

journal.window.import.visible.text.ready.to.sync.recordings.into.your = die Aufnahmen sind für den Abgleich mit deinem Journal bereit.

journal.window.import.visible.text.saving.folder.this.can.take.a = Ordner wird gespeichert… das kann bei einem großen Ordner eine Weile dauern.

journal.window.import.visible.text.select.this.tab.to.browse.imported = wähle diesen Tab, um importierten Inhalt durchzusehen

journal.window.import.visible.text.stalled = stockt

journal.window.import.visible.text.stalled.no.updates.in.minutes = stockt: seit 10 Minuten keine Aktualisierung.

journal.window.import.visible.text.start.import = Import starten

journal.window.import.visible.text.starting = wird gestartet

journal.window.import.visible.text.status.unavailable = Status nicht verfügbar

journal.window.import.visible.text.still.working = arbeitet noch…

journal.window.import.visible.text.the.zip.includes.your.settings.and = die ZIP-Datei enthält deine Einstellungen und Zugangsdaten. ohne Verarbeitungsprotokolle, neu aufbaubare Indizes und Zwischenspeicher, Sperren und temporäre Dateien. beim Zusammenführen behält das Zieljournal Einstellungen und Verbindungen.

journal.window.import.visible.text.this.import.could.not.be.confirmed = dieser Import ließ sich nicht bestätigen. prüfe deine Importe, bevor du ihn erneut wählst.

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = ob dieser Import abgeschlossen ist, ließ sich nicht bestätigen.

journal.window.import.visible.text.this.pdf.uses.its.own.dates = dieses { $slot1 } nutzt eigene Datumsangaben. du kannst ein Datum für diese Datei wählen.

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = wenn du eine Kopie dieses Journals mitnehmen möchtest, bereite sie auf der Seite Export vor.

journal.window.import.visible.text.turn.this.on.if.you.want = gilt für diesen und für künftige Importe dieser Art. wenn du die Option ausschaltest, werden hochgeladene Kopien nach dem Lesen aus deinem Journal entfernt. frühere Importe bleiben unverändert.

journal.window.import.visible.text.unconfirmed = unbestätigt

journal.window.import.visible.text.unknown.import.source = unbekannte Importquelle

journal.window.import.visible.text.upload.your.file = deine Datei hochladen

journal.window.import.visible.text.uploading.your.file.keep.this.page = deine Datei wird hochgeladen… lass die Seite bis zum Ende des Uploads offen.

journal.window.import.visible.text.validate = überprüfen

journal.window.import.visible.text.validating = wird überprüft

journal.window.import.waiting.heading = wartet auf deine Prüfung

journal.window.import.waiting.review = prüfen

journal.window.import.window.explanation.could.not.preview.this.import = dieser Import ließ sich nicht in der Vorschau anzeigen

journal.window.import.window.explanation.failed.to.save.import = Import ließ sich nicht speichern

journal.window.import.window.explanation.failed.to.save.import.settings = Importeinstellungen ließen sich nicht speichern

journal.window.import.window.explanation.failed.to.start.import = Import ließ sich nicht starten

journal.window.import.window.explanation.malformed.import.history.response = Fehlerhafte Antwort des Importverlaufs

journal.window.import.window.explanation.stalled.no.updates.in.minutes = stockt: seit 10 Minuten keine Aktualisierung

journal.window.import.window.explanation.thinking.progress.is.unavailable = Fortschritt des Denkens ist nicht verfügbar

journal.window.ingest.notice.app.newer = die solstone-App auf diesem Gerät ist neuer als dein Journal. aktualisiere dein Journal.

journal.window.ingest.notice.app.older = die solstone-App auf diesem Gerät ist zu alt für dein Journal. aktualisiere die App auf dem Gerät.

journal.window.ingest.notice.cleared.named = dein Journal nimmt wieder Uploads von { $device_name } entgegen

journal.window.ingest.notice.cleared.unnamed = dein Journal nimmt wieder Uploads von einem deiner Geräte entgegen

journal.window.ingest.notice.raised.named = dein Journal weist Uploads von { $device_name } ab

journal.window.ingest.notice.raised.unnamed = dein Journal weist Uploads von einem deiner Geräte ab

journal.window.ingest.notice.tmux.newer = solstone für tmux darauf ist neuer als dein Journal. aktualisiere dein Journal.

journal.window.ingest.notice.tmux.older = solstone für tmux darauf ist zu alt für dein Journal. aktualisiere solstone für tmux.

journal.window.link.absent = es ist nicht in deinem Journal.

journal.window.link.back = ← zurück

journal.window.link.heading = diese Quelle lässt sich nicht öffnen

journal.window.link.invalid = dein Journal folgt diesem Link nicht.

journal.window.link.open.journal = dein Journal öffnen

journal.window.link.read.error = dein Journal konnte diese Quelle nicht prüfen.

journal.window.link.try.again = erneut versuchen

journal.window.link.unsupported = dein Journal kann diese Art von Quelle nicht anzeigen.

journal.window.link.wrong.journal.detail = der Link kann für ein anderes Journal bestimmt sein oder sich geändert haben.

journal.window.link.wrong.journal.heading = dieser Link lässt sich hier nicht öffnen.

journal.window.stored.attachment.entry.numbered.audio = { $title } (Aufnahme { $index })

journal.window.stored.attachment.entry.numbered.pdf = { $title } (PDF { $index })

journal.window.stored.attachment.entry.numbered.video = { $title } (Video { $index })

journal.window.stored.body.summary.activities.no.facet = { $quantity ->
    [one] 1 Training, eine Schlafnacht oder eine Achtsamkeitssitzung ist nicht in der Ansicht Aktivitäten aufgeführt, weil dieser Teil deines Journals keine Facette hat.
   *[other] { $count } der Trainings, Schlafnächte und Achtsamkeitssitzungen sind nicht in der Ansicht Aktivitäten aufgeführt, weil diese Teile deines Journals keine Facette haben.
}

journal.window.stored.body.summary.activities.refreshed =     { $quantity ->
        [one] 1 Training, eine Schlafnacht oder eine Achtsamkeitssitzung hat in diesem Import die Zeiten oder die Art geändert und zeigt jetzt die neuen.
       *[other] { $count } der Trainings, Schlafnächte und Achtsamkeitssitzungen haben in diesem Import die Zeiten oder die Art geändert und zeigen jetzt die neuen.
    }

journal.window.stored.body.summary.activities.refused = Einige Trainings, Schlafnächte oder Achtsamkeitssitzungen ließen sich unter { $facets } nicht anzeigen. Beim nächsten Import versucht das Journal es erneut.

journal.window.stored.body.summary.activities.shown =     { $quantity ->
        [one] 1 Training, eine Schlafnacht oder eine Achtsamkeitssitzung ist jetzt am zugehörigen Tag zu sehen.
       *[other] { $count } der Trainings, Schlafnächte und Achtsamkeitssitzungen sind jetzt an den zugehörigen Tagen zu sehen.
    }

journal.window.stored.body.summary.counts.base = { $written } geschrieben, { $unchanged } unverändert, { $unreadable } unlesbar und unangetastet.

journal.window.stored.body.summary.counts.stayed = { $written } geschrieben, { $unchanged } unverändert, { $stayed_deleted } gelöscht geblieben, { $unreadable } unlesbar und unangetastet.

journal.window.stored.body.summary.deferred =     { $quantity ->
        [one] { $source } hat 1 Eintrag über Mitternacht hinweg verschoben. dein Journal behält die ursprünglich gespeicherte Zeit.
       *[other] { $source } hat { $count } Einträge über Mitternacht hinweg verschoben. dein Journal behält die ursprünglich gespeicherten Zeiten.
    }

journal.window.stored.body.summary.earlier.waiting =     { $quantity ->
        [one] 1 früheres Strava-Training ließ sich noch nicht aktualisieren, daher kann es zweimal neben dem, was dieser Import hinzugefügt hat, erscheinen, bis es aktualisiert ist.
       *[other] { $count } frühere Strava-Trainings ließen sich noch nicht aktualisieren, daher können sie zweimal neben dem, was dieser Import hinzugefügt hat, erscheinen, bis sie aktualisiert sind.
    }

journal.window.stored.body.summary.entries.stayed.deleted =     { $quantity ->
        [one] 1 Eintrag wurde nicht hinzugefügt, weil du den Teil des Journals, zu dem er gehört, gelöscht hast.
       *[other] { $count } Einträge wurden nicht hinzugefügt, weil du den Teil des Journals, zu dem sie gehören, gelöscht hast.
    }

journal.window.stored.body.summary.facet.chosen = neue Einträge werden unter der Facette { $facet } eingeordnet.

journal.window.stored.body.summary.facet.none = für diesen Import wurde keine Facette gewählt. nur Agenten mit Zugriff auf dein ganzes Journal können Einträge ohne Facette lesen. Agenten mit Zugriff auf ausgewählte Facetten können sie nicht lesen.

journal.window.stored.body.summary.facets.another = einer anderen Facette

journal.window.stored.body.summary.facets.earlier.only = einer früheren Einordnung

journal.window.stored.body.summary.facets.many = deinen Facetten { $rest } und { $last }

journal.window.stored.body.summary.facets.one = deiner Facette { $facet }

journal.window.stored.body.summary.facets.with.earlier = { $named } und einer früheren Einordnung

journal.window.stored.body.summary.heading = # { $source }-Import

journal.window.stored.body.summary.held.back.reading =     { $quantity ->
        [one] 1 Messwert wurde nicht hinzugefügt, weil der Teil des Journals, zu dem er gehört, nicht gelesen werden konnte.
       *[other] { $count } Messwerte wurden nicht hinzugefügt, weil der Teil des Journals, zu dem sie gehören, nicht gelesen werden konnte.
    }

journal.window.stored.body.summary.hole.converging = - { $endpoint }, { $place }: seitdem in Oura geändert, und das Journal hat das Verschieben an die neue Zeit noch nicht abgeschlossen; ein Import, der diesen Tag erneut anfordert, schließt es ab

journal.window.stored.body.summary.hole.deferred = - { $endpoint }, { $place }: Oura hat das auf die andere Seite der Mitternacht verschoben; dein Journal behält die Zeit, die es zuerst gespeichert hat

journal.window.stored.body.summary.hole.held.back = - { $endpoint }, { $place }: noch nicht hinzugefügt: es könnte schon in einem Teil des Journals sein, der nicht gelesen werden konnte; ein Import, der diesen Tag erneut anfordert, versucht es noch einmal

journal.window.stored.body.summary.hole.moved.far = - { $endpoint }, { $place }: Oura hat das um mehr als einen Tag verschoben; dein Journal behält es dort, wo es zuerst gespeichert wurde

journal.window.stored.body.summary.hole.record.refused = - { $endpoint }, { $place }: es konnte an seinem Tag nicht angezeigt werden; ein Import, der diesen Tag erneut anfordert, versucht es noch einmal

journal.window.stored.body.summary.hole.unreadable = - { $endpoint }, { $place }: der Teil des Journals, in den es gehört, konnte nicht gelesen werden; ein Import, der diesen Tag erneut anfordert, versucht es noch einmal

journal.window.stored.body.summary.joined.hidden =     { $quantity ->
        [one] 1 Datensatz ist zu einem Training dazugekommen, das du verborgen hattest, also ist er auch verborgen.
       *[other] { $count } Datensätze sind zu einem Training dazugekommen, das du verborgen hattest, also sind sie auch verborgen.
    }

journal.window.stored.body.summary.kept.facet =     { $quantity ->
        [one] 1 Teil deines Journals trägt schon eine Facette aus einem früheren Import, also ist das, was dieser Import hinzugefügt hat, auch unter dieser Facette lesbar.
       *[other] { $count } Teile deines Journals tragen schon eine Facette aus einem früheren Import, also ist das, was dieser Import hinzugefügt hat, auch unter dieser Facette lesbar.
    }

journal.window.stored.body.summary.kept.unfiled = einige frühere Einträge blieben ohne Facette. nur ein Agent, der dein ganzes Journal lesen kann, kann sie lesen.

journal.window.stored.body.summary.listed.moved = { $quantity ->
    [one] 1 Datensatz, der schon in der Ansicht Aktivitäten aufgelistet war, wurde von { $facets } zur Facette dieses Imports verschoben.
   *[other] { $count } Datensätze, die schon in der Ansicht Aktivitäten aufgelistet waren, wurden von { $facets } zur Facette dieses Imports verschoben.
}

journal.window.stored.body.summary.listed.over.none.none.shown =     { $quantity ->
        [one] nichts, was schon aufgelistet war, wurde verschoben: 1 Datensatz wäre verschoben worden, und dir wurde keiner angezeigt.
       *[other] nichts, was schon aufgelistet war, wurde verschoben: { $count } Datensätze wären verschoben worden, und dir wurde keiner angezeigt.
    }

journal.window.stored.body.summary.listed.over.none.shown =     { $quantity ->
        [one] nichts, was schon aufgelistet war, wurde verschoben: 1 Datensatz wäre verschoben worden, und dir wurde { $shown } mitgeteilt.
       *[other] nichts, was schon aufgelistet war, wurde verschoben: { $count } Datensätze wären verschoben worden, und dir wurde { $shown } mitgeteilt.
    }

journal.window.stored.body.summary.listed.over.some.none.shown =     { $quantity ->
        [one] der Rest dessen, was schon aufgelistet ist, blieb, wo er war: insgesamt wäre 1 Datensatz verschoben worden, und dir wurde keiner angezeigt.
       *[other] der Rest dessen, was schon aufgelistet ist, blieb, wo er war: insgesamt wären { $count } Datensätze verschoben worden, und dir wurde keiner angezeigt.
    }

journal.window.stored.body.summary.listed.over.some.shown =     { $quantity ->
        [one] der Rest dessen, was schon aufgelistet ist, blieb, wo er war: insgesamt wäre 1 Datensatz verschoben worden, und dir wurde { $shown } mitgeteilt.
       *[other] der Rest dessen, was schon aufgelistet ist, blieb, wo er war: insgesamt wären { $count } Datensätze verschoben worden, und dir wurde { $shown } mitgeteilt.
    }

journal.window.stored.body.summary.metric.daily.activity = tägliche Aktivität

journal.window.stored.body.summary.metric.daily.cardiovascular.age = kardiovaskuläres Alter

journal.window.stored.body.summary.metric.daily.readiness = Tagesform

journal.window.stored.body.summary.metric.daily.resilience = Resilienz

journal.window.stored.body.summary.metric.daily.sleep = Schlafwerte

journal.window.stored.body.summary.metric.daily.spo2 = Blutsauerstoff

journal.window.stored.body.summary.metric.daily.stress = Stress

journal.window.stored.body.summary.metric.heartrate = Herzfrequenz

journal.window.stored.body.summary.metric.rest.mode.period = Ruhephasen

journal.window.stored.body.summary.metric.ring.configuration = Ringdetails

journal.window.stored.body.summary.metric.session = Sitzungen

journal.window.stored.body.summary.metric.sleep.time = vorgeschlagene Schlafenszeiten

journal.window.stored.body.summary.metric.tags = Schlagwörter

journal.window.stored.body.summary.metric.vo2.max = VO2 max

journal.window.stored.body.summary.metric.workout = Trainings

journal.window.stored.body.summary.moved =     { $quantity ->
        [one] { $source } hat seitdem die Zeit von 1 Eintrag geändert; das Journal zeigt ihn jetzt zur neuen Zeit.
       *[other] { $source } hat seitdem die Zeiten von { $count } Einträgen geändert; das Journal zeigt sie jetzt zu den neuen Zeiten.
    }

journal.window.stored.body.summary.moved.far =     { $quantity ->
        [one] { $source } hat 1 Eintrag um mehr als einen Tag verschoben; dein Journal behält ihn dort, wo er zuerst gespeichert wurde.
       *[other] { $source } hat { $count } Einträge um mehr als einen Tag verschoben; dein Journal behält sie dort, wo sie zuerst gespeichert wurden.
    }

journal.window.stored.body.summary.oura.days.heartrate = { $from } bis { $to }

journal.window.stored.body.summary.oura.days.other = Ouras Tage { $from } bis { $to }

journal.window.stored.body.summary.oura.empty = - { $endpoint }: leer: nichts für { $days }

journal.window.stored.body.summary.oura.failed = - { $endpoint }: nicht gelungen: { $error }

journal.window.stored.body.summary.oura.failed.part.way = - { $endpoint }: auf halbem Weg nicht gelungen: vollständig gelesen bis { $through }, dann { $error }

journal.window.stored.body.summary.oura.read.entries =     { $quantity ->
        [one] - { $endpoint }: gelesen: 1 Eintrag für { $days }
       *[other] - { $endpoint }: gelesen: { $count } Einträge für { $days }
    }

journal.window.stored.body.summary.oura.read.heartrate =     { $quantity ->
        [one] - { $endpoint }: gelesen: 1 Messwert für { $days }
       *[other] - { $endpoint }: gelesen: { $count } Messwerte für { $days }
    }

journal.window.stored.body.summary.oura.refusal.documented = dafür ist die Berechtigung "{ $scope }" nötig. verbinde Oura erneut und erteile die Berechtigung, um die Daten zu importieren

journal.window.stored.body.summary.oura.refusal.named = laut Oura ist dafür die Berechtigung { $scopes } nötig. verbinde Oura erneut und erteile sie, um die Daten zu importieren

journal.window.stored.body.summary.oura.refusal.not.named = Oura hat nicht gesagt, welche Berechtigung das braucht

journal.window.stored.body.summary.oura.refusal.said = Oura hat gesagt: { $detail }

journal.window.stored.body.summary.oura.refused = - { $endpoint }: abgelehnt: { $why }

journal.window.stored.body.summary.oura.refused.part.way = - { $endpoint }: auf halbem Weg abgelehnt: vollständig gelesen bis { $through }, dann { $why }

journal.window.stored.body.summary.oura.through.day = Ouras Tag { $day }

journal.window.stored.body.summary.overlapping.nights = { $count } von Ouras Nächten in diesem Import überlappen sich mit einer anderen. jede wird so behalten, wie Oura sie gegeben hat, also werden beide angezeigt, wenn Oura eine geänderte Nacht als neue abgelegt hat.

journal.window.stored.body.summary.placed.zone = Tage und Uhrzeiten wurden anhand von { $zone } zugeordnet.

journal.window.stored.body.summary.refiled =     { $quantity ->
        [one] 1 Teil deines Journals hielt schon Datensätze, und die sind jetzt unter dieser Facette abgelegt statt unter der, die sie hatten.
       *[other] { $count } Teile deines Journals hielten schon Datensätze, und die sind jetzt unter dieser Facette abgelegt statt unter der, die sie hatten.
    }

journal.window.stored.body.summary.replaced = Dieser Import wurde von einem späteren ersetzt, bevor er fertig war.

journal.window.stored.body.summary.retained.revisions =     { $quantity ->
        [one] 1 aktualisierter Eintrag blieb unter { $facets }, wo er schon abgelegt war.
       *[other] { $count } aktualisierte Einträge blieben unter { $facets }, wo sie schon abgelegt waren.
    }

journal.window.stored.body.summary.section.couldnt.be.read = ## konnte nicht gelesen werden

journal.window.stored.body.summary.section.from.oura = ## Von Oura

journal.window.stored.body.summary.section.held.back = ## Zurückgehalten

journal.window.stored.body.summary.section.held.back.intro = Noch nicht hinzugefügt: jedes könnte schon in einem Teil des Journals sein, der nicht gelesen werden konnte. Der nächste Import versucht es noch einmal.

journal.window.stored.body.summary.section.not.read = ## nicht gelesen

journal.window.stored.body.summary.section.not.saved.yet = ## noch nicht gespeichert

journal.window.stored.body.summary.section.not.written.in.full = ## Nicht vollständig geschrieben

journal.window.stored.body.summary.section.not.written.in.full.intro = Oura hat diese Daten geliefert, aber das Journal konnte sie nicht vollständig speichern.

journal.window.stored.body.summary.section.read = ## gelesen

journal.window.stored.body.summary.split.rows =     { $quantity ->
        [one] 1 neuer Eintrag wurde getrennt von früheren Einträgen im selben Zeitraum gespeichert, sodass jeder seine eigene Facette behält.
       *[other] { $count } neue Einträge wurden getrennt von früheren Einträgen im selben Zeitraum gespeichert, sodass jeder seine eigene Facette behält.
    }

journal.window.stored.body.summary.stage.end.before.start = endete, bevor es begann

journal.window.stored.body.summary.stage.row.too.large = zu groß zum Behalten

journal.window.stored.body.summary.stage.span.too.long = deckt eine zu lange Zeitspanne ab

journal.window.stored.body.summary.stage.time = keine Zeit, die das Journal lesen konnte

journal.window.stored.body.summary.stage.type = keine Art, die das Journal lesen konnte

journal.window.stored.body.summary.strava.added.and.updated =     { $quantity ->
        [one] { $added }, 1 Training seit dem letzten Import geändert und auf den neuesten Stand gebracht.
       *[other] { $added }, { $updated } Trainings seit dem letzten Import geändert und auf den neuesten Stand gebracht.
    }

journal.window.stored.body.summary.strava.added.count =     { $quantity ->
        [one] 1 Training hinzugefügt
       *[other] { $count } Trainings hinzugefügt
    }

journal.window.stored.body.summary.strava.added.none = keine neuen Trainings.

journal.window.stored.body.summary.strava.added.only =     { $quantity ->
        [one] 1 Training hinzugefügt.
       *[other] { $count } Trainings hinzugefügt.
    }

journal.window.stored.body.summary.strava.conversion.moves.open =     { $quantity ->
        [one] 1 Datensatz konnte noch nicht vollständig verschoben werden. dein Journal versucht es beim nächsten Start erneut, und danach kannst du ihn bearbeiten.
       *[other] { $count } Datensätze konnten noch nicht vollständig verschoben werden. dein Journal versucht es beim nächsten Start erneut, und danach kannst du sie bearbeiten.
    }

journal.window.stored.body.summary.strava.conversion.no.workout =     { $quantity ->
        [one] 1 früherer Datensatz blieb unverändert, weil dein Journal nicht bestätigen konnte, zu welchem Training er gehört.
       *[other] { $count } frühere Datensätze blieben unverändert, weil dein Journal nicht bestätigen konnte, zu welchen Trainings sie gehören.
    }

journal.window.stored.body.summary.strava.conversion.waiting = einige frühere Trainings konnten noch nicht aktualisiert werden. dein Journal versucht es beim nächsten Start erneut.

journal.window.stored.body.summary.strava.facet.chosen = du hast die Facette { $facet } für diesen Import gewählt.

journal.window.stored.body.summary.strava.facet.chosen.none = du hast keine Facette für diesen Import gewählt: ein Training ohne Facette wird nicht in der Ansicht Aktivitäten aufgelistet, es entstehen daraus keine Personen oder Dinge, und Agenten, die auf bestimmte Facetten beschränkt sind, sehen es nicht. Suche und Ansicht Körper zeigen es weiter.

journal.window.stored.body.summary.strava.facet.default = neue Trainings werden unter der Facette { $facet } abgelegt, die du für Strava-Importe gewählt hast.

journal.window.stored.body.summary.strava.facet.unset = neue Trainings haben keine Facette, weil für diesen Import keine gewählt wurde und für Strava-Importe keine gesetzt ist, oder die gesetzte stummgeschaltet oder weg ist: ein Training ohne Facette wird nicht in der Ansicht Aktivitäten aufgelistet, es entstehen daraus keine Personen oder Dinge, und Agenten, die auf bestimmte Facetten beschränkt sind, sehen es nicht. Suche und Ansicht Körper zeigen es weiter.

journal.window.stored.body.summary.strava.filed =     { $quantity ->
        [one] 1 Training ist jetzt unter { $facet } abgelegt.
       *[other] { $count } Trainings sind jetzt unter { $facet } abgelegt.
    }

journal.window.stored.body.summary.strava.filed.one.moved = 1 Training ist jetzt unter { $facet } abgelegt. es wurde aus einer anderen Facette verschoben.

journal.window.stored.body.summary.strava.filed.some.moved = { $quantity ->
        [one] 1 Training ist jetzt unter { $facet } abgelegt. { $moved } davon wurden aus einer anderen Facette verschoben.
       *[other] { $count } Trainings sind jetzt unter { $facet } abgelegt. aus einer anderen Facette verschoben: { $moved }.
    }

journal.window.stored.body.summary.strava.kept.filed =     { $quantity ->
        [one] 1 Training blieb unter { $facet }, wo es schon abgelegt war.
       *[other] { $count } Trainings blieben unter { $facet }, wo sie schon abgelegt waren.
    }

journal.window.stored.body.summary.strava.kept.sensed = { $quantity ->
    [one] 1 Training wurde dort gelassen, wo es war, weil es schon in der Ansicht Aktivitäten aufgelistet ist.
   *[other] { $count } Trainings wurden dort gelassen, wo sie waren, weil sie schon in der Ansicht Aktivitäten aufgelistet sind.
}

journal.window.stored.body.summary.strava.kept.unreadable = { $quantity ->
    [one] 1 Training wurde dort gelassen, wo es war, weil dein Journal nicht lesen konnte, was an seinem Tag in der Ansicht Aktivitäten aufgelistet ist. ein erneuter Import versucht es noch einmal.
   *[other] { $count } Trainings wurden dort gelassen, wo sie waren, weil dein Journal nicht lesen konnte, was an ihrem Tag in der Ansicht Aktivitäten aufgelistet ist. ein erneuter Import versucht es noch einmal.
}

journal.window.stored.body.summary.strava.listed.moved =     { $quantity ->
        [one] 1 Training wurde zur Facette dieses Imports verschoben, von { $facets }.
       *[other] { $count } Trainings wurden zur Facette dieses Imports verschoben, von { $facets }.
    }

journal.window.stored.body.summary.strava.listed.over.none.shown =     { $quantity ->
        [one] nichts, was schon abgelegt war, wurde verschoben: 1 Training wäre verschoben worden, und dir wurde keines angezeigt.
       *[other] nichts, was schon abgelegt war, wurde verschoben: { $count } Trainings wären verschoben worden, und dir wurde keines angezeigt.
    }

journal.window.stored.body.summary.strava.listed.over.shown =     { $quantity ->
        [one] nichts, was schon abgelegt war, wurde verschoben: 1 Training wäre verschoben worden, und dir wurde { $shown } mitgeteilt.
       *[other] nichts, was schon abgelegt war, wurde verschoben: { $count } Trainings wären verschoben worden, und dir wurde { $shown } mitgeteilt.
    }

journal.window.stored.body.summary.strava.names.cached =     { $quantity ->
        [one] die Wörter von 1 Training wurden bei einem früheren Import gelesen.
       *[other] die Wörter von { $count } Trainings wurden bei einem früheren Import gelesen.
    }

journal.window.stored.body.summary.strava.names.created =     { $quantity ->
        [one] 1 Person oder Ding wurde aus deinen Trainings hinzugefügt.
       *[other] { $count } Personen und Dinge wurden aus deinen Trainings hinzugefügt.
    }

journal.window.stored.body.summary.strava.names.elsewhere =     { $quantity ->
        [one] die Wörter von 1 Training wurden nicht gelesen, weil ein anderer Import gerade die Wörter von Trainings liest. sie werden gelesen, wenn du erneut importierst.
       *[other] die Wörter von { $count } Trainings wurden nicht gelesen, weil ein anderer Import gerade die Wörter von Trainings liest. sie werden gelesen, wenn du erneut importierst.
    }

journal.window.stored.body.summary.strava.names.failed =     { $quantity ->
        [one] 1 Training konnte nicht gelesen werden, und ein erneuter Import versucht es noch einmal.
       *[other] { $count } Trainings konnten nicht gelesen werden, und ein erneuter Import versucht es noch einmal.
    }

journal.window.stored.body.summary.strava.names.none.created = diesmal wurden keine Personen oder Dinge hinzugefügt.

journal.window.stored.body.summary.strava.names.promotion.unavailable = diesmal konnten keine Personen oder Dinge hinzugefügt werden, weil dein Journal deine Facetten nicht lesen konnte. ein erneuter Import versucht es noch einmal.

journal.window.stored.body.summary.strava.names.read =     { $quantity ->
        [one] der Text von 1 Training wurde auf erwähnte Personen und Ausrüstung geprüft.
       *[other] der Text von { $count } Trainings wurde auf erwähnte Personen und Ausrüstung geprüft.
    }

journal.window.stored.body.summary.strava.names.set.aside =     { $quantity ->
        [one] die Wörter von 1 Training wurden nicht gelesen, weil es unter einer Facette abgelegt ist, die stummgeschaltet oder weg ist. sie werden gelesen, sobald diese Facette wieder an ist oder ein Import sie unter einer anderen ablegt.
       *[other] die Wörter von { $count } Trainings wurden nicht gelesen, weil sie unter einer Facette abgelegt sind, die stummgeschaltet oder weg ist. sie werden gelesen, sobald diese Facette wieder an ist oder ein Import sie unter einer anderen ablegt.
    }

journal.window.stored.body.summary.strava.names.store.unavailable = dein Journal konnte nicht öffnen oder speichern, was es aus deinen Trainings notiert hat, also wurde diesmal nicht jede Person oder jedes Stück Ausrüstung darin gelesen oder hinzugefügt. ein erneuter Import versucht es noch einmal.

journal.window.stored.body.summary.strava.names.waiting.lane =     { $quantity ->
        [one] die Wörter von 1 Training wurden diesmal nicht gelesen: es ist kein Denken eingerichtet, das sie lesen darf, also werden sie gelesen, sobald es eingerichtet ist und du erneut importierst.
       *[other] die Wörter von { $count } Trainings wurden diesmal nicht gelesen: es ist kein Denken eingerichtet, das sie lesen darf, also werden sie gelesen, sobald es eingerichtet ist und du erneut importierst.
    }

journal.window.stored.body.summary.strava.names.waiting.no.condition =     { $quantity ->
        [one] die Wörter von 1 Training wurden diesmal nicht gelesen: dein Journal wartet auf ein Verarbeitungsfenster, und keines ist eingerichtet, also werden sie gelesen, sobald eines eingerichtet ist und du erneut importierst.
       *[other] die Wörter von { $count } Trainings wurden diesmal nicht gelesen: dein Journal wartet auf ein Verarbeitungsfenster, und keines ist eingerichtet, also werden sie gelesen, sobald eines eingerichtet ist und du erneut importierst.
    }

journal.window.stored.body.summary.strava.names.waiting.settings =     { $quantity ->
        [one] die Wörter von 1 Training wurden diesmal nicht gelesen: die Einstellungen deines Journals konnten nicht gelesen werden, also werden sie gelesen, wenn du erneut importierst.
       *[other] die Wörter von { $count } Trainings wurden diesmal nicht gelesen: die Einstellungen deines Journals konnten nicht gelesen werden, also werden sie gelesen, wenn du erneut importierst.
    }

journal.window.stored.body.summary.strava.names.waiting.stopped =     { $quantity ->
        [one] die Wörter von 1 Training wurden diesmal nicht gelesen: sie werden gelesen, wenn du erneut importierst.
       *[other] die Wörter von { $count } Trainings wurden diesmal nicht gelesen: sie werden gelesen, wenn du erneut importierst.
    }

journal.window.stored.body.summary.strava.names.waiting.window =     { $quantity ->
        [one] die Wörter von 1 Training wurden diesmal nicht gelesen: sie werden gelesen, wenn du während deines Verarbeitungsfensters importierst.
       *[other] die Wörter von { $count } Trainings wurden diesmal nicht gelesen: sie werden gelesen, wenn du während deines Verarbeitungsfensters importierst.
    }

journal.window.stored.body.summary.strava.records.no.facet = { $quantity ->
    [one] 1 Training hat keine Facette, also wird es nicht in der Ansicht Aktivitäten aufgelistet.
   *[other] { $count } Trainings haben keine Facette, also werden sie nicht in der Ansicht Aktivitäten aufgelistet.
}

journal.window.stored.body.summary.strava.records.refused = nicht jedes Training konnte diesmal in der Ansicht Aktivitäten aufgelistet werden. ein erneuter Import versucht es noch einmal.

journal.window.stored.body.summary.strava.records.written = { $quantity ->
    [one] 1 Training ist neu in der Ansicht Aktivitäten für seinen Tag aufgelistet.
   *[other] { $count } Trainings sind neu in der Ansicht Aktivitäten für ihre Tage aufgelistet.
}

journal.window.stored.body.summary.strava.replaced = { $quantity ->
        [one] 1 Training wurde erneut zur richtigen Zeit platziert. eine frühere Version deines Journals hatte es zur falschen Zeit gesetzt.
       *[other] { $count } Trainings wurden erneut zur richtigen Zeit platziert. eine frühere Version deines Journals hatte sie zur falschen Zeit gesetzt.
    }

journal.window.stored.body.summary.strava.section.activities = ## Aktivitäten

journal.window.stored.body.summary.strava.section.facet = ## Facette

journal.window.stored.body.summary.strava.section.people.and.gear = ## Personen und Ausrüstung

journal.window.stored.body.summary.strava.updated.only =     { $quantity ->
        [one] keine neuen Trainings, 1 Training seit dem letzten Import geändert und auf den neuesten Stand gebracht.
       *[other] keine neuen Trainings, { $updated } Trainings seit dem letzten Import geändert und auf den neuesten Stand gebracht.
    }

journal.window.stored.body.summary.took.facet =     { $quantity ->
        [one] 1 Teil deines Journals hat die Facette des Eintrags übernommen, den Oura in ihn verschoben hat, sodass das, was darin ist, unter dieser Facette lesbar ist.
       *[other] { $count } Teile deines Journals haben jeweils die Facette des Eintrags übernommen, den Oura in sie verschoben hat, sodass das, was darin ist, unter dieser Facette lesbar ist.
    }

journal.window.stored.body.summary.unsure.bullet =     { $quantity ->
        [one] - { $endpoint }: 1 nicht hinzugefügt; das Journal kann nicht erkennen, ob es in dem war, was du für { $days } gelöscht hast
       *[other] - { $endpoint }: { $count } nicht hinzugefügt; das Journal kann nicht erkennen, ob sie in dem waren, was du für { $days } gelöscht hast
    }

journal.window.stored.body.summary.windows.count =     { $quantity ->
        [one] 1 Teil deines Journals
       *[other] { $count } Teile deines Journals
    }

journal.window.stored.daylio.activities.line = Aktivitäten in { $daylio } · { $activities }

journal.window.stored.daylio.field = { $name }: { $value }

journal.window.stored.daylio.mood.line = Stimmung in { $daylio } · { $mood }

journal.window.stored.document.calls.count =     { $quantity ->
        [one] 1 Modellaufruf
       *[other] { $count } Modellaufrufe
    }

journal.window.stored.document.date = **Datum:** { $date } ({ $source })

journal.window.stored.document.engine.unknown = unbekannt

journal.window.stored.document.extraction = **Extraktion:** { $engine } ({ $pages }): { $text_layer } aus der Textebene, { $model_extracted } vom Modell extrahiert, { $unavailable } nicht verfügbar, { $image_described } mit Bildbeschreibung. { $model_calls }.

journal.window.stored.document.extraction.recognized = **Extraktion:** { $engine } — { $text_layer } mit Textebene, { $recognized } mit Texterkennung, { $model_extracted } per Modell extrahiert, { $unavailable } nicht verfügbar von { $pages }; { $image_described } mit Bildbeschreibung; { $model_calls }

journal.window.stored.document.marker.image.description = > [Bildbeschreibung — vom Modell erzeugt]

journal.window.stored.document.marker.image.description.raster = > [Bildbeschreibung — vom Modell erzeugt; Original: { $path }]

journal.window.stored.document.marker.image.description.unavailable.no.raster = > [Bildbeschreibung nicht verfügbar — { $reason }; es konnte kein Seitenbild erzeugt werden]

journal.window.stored.document.marker.image.description.unavailable.raster = > [Bildbeschreibung nicht verfügbar — { $reason }; Seitenbild bewahrt unter { $path }]

journal.window.stored.document.marker.image.description.unavailable.stripped = > [Bildbeschreibung nicht verfügbar — { $reason }]

journal.window.stored.document.marker.model.extracted = > [vom Modell aus dem Seitenbild extrahiert — kann Fehler enthalten]

journal.window.stored.document.marker.model.extracted.raster = > [vom Modell aus dem Seitenbild extrahiert — kann Fehler enthalten; Original: { $path }]

journal.window.stored.document.marker.page.text.unavailable.no.raster = > [Seitentext nicht verfügbar — { $reason }; es konnte kein Seitenbild erzeugt werden]

journal.window.stored.document.marker.page.text.unavailable.raster = > [Seitentext nicht verfügbar — { $reason }; Seitenbild bewahrt unter { $path }]

journal.window.stored.document.marker.page.text.unavailable.stripped = > [Seitentext nicht verfügbar — { $reason }]

journal.window.stored.document.page.heading = ## Seite { $page }

journal.window.stored.document.pages = **Seiten:** { $count }

journal.window.stored.document.pages.count =     { $quantity ->
        [one] 1 Seite
       *[other] { $count } Seiten
    }

journal.window.stored.document.type = **Typ:** Dokument

journal.window.stored.document.worker.warnings = **Worker-Warnungen:**

journal.window.stored.event.all.day.multi =     { $quantity ->
        [one] **{ $date }** ({ $days } Tag)
       *[other] **{ $date }** ({ $days } Tage)
    }

journal.window.stored.event.all.day.single = **{ $date }** (ganztägig)

journal.window.stored.event.preview.all.day = ganztägig

journal.window.stored.event.preview.days =     { $quantity ->
        [one] { $days } Tag
       *[other] { $days } Tage
    }

journal.window.stored.event.repeats = Wiederholt sich: { $rule }

journal.window.stored.event.rrule.count =     { $quantity ->
        [one] { $base }, 1 Mal
       *[other] { $base }, { $count } Mal
    }

journal.window.stored.event.rrule.daily = täglich

journal.window.stored.event.rrule.every.days = Alle { $interval } Tage

journal.window.stored.event.rrule.every.months = Alle { $interval } Monate

journal.window.stored.event.rrule.every.weeks = Alle { $interval } Wochen

journal.window.stored.event.rrule.every.years = Alle { $interval } Jahre

journal.window.stored.event.rrule.in.months = { $base } in { $months }

journal.window.stored.event.rrule.month.apr = Apr

journal.window.stored.event.rrule.month.aug = Aug

journal.window.stored.event.rrule.month.dec = Dez

journal.window.stored.event.rrule.month.feb = Feb

journal.window.stored.event.rrule.month.jan = Jan

journal.window.stored.event.rrule.month.jul = Jul

journal.window.stored.event.rrule.month.jun = Jun

journal.window.stored.event.rrule.month.mar = Mär

journal.window.stored.event.rrule.month.may = Mai

journal.window.stored.event.rrule.month.nov = Nov

journal.window.stored.event.rrule.month.oct = Okt

journal.window.stored.event.rrule.month.sep = Sep

journal.window.stored.event.rrule.monthly = Monatlich

journal.window.stored.event.rrule.on.days = { $base } an { $days }

journal.window.stored.event.rrule.on.monthday = { $base }, am Monatstag { $days }

journal.window.stored.event.rrule.until = { $base }, bis { $until }

journal.window.stored.event.rrule.weekday.fri = Fr

journal.window.stored.event.rrule.weekday.mon = Mo

journal.window.stored.event.rrule.weekday.sat = Sa

journal.window.stored.event.rrule.weekday.sun = So

journal.window.stored.event.rrule.weekday.thu = Do

journal.window.stored.event.rrule.weekday.tue = Di

journal.window.stored.event.rrule.weekday.wed = Mi

journal.window.stored.event.rrule.weekly = wöchentlich

journal.window.stored.event.rrule.yearly = Jährlich

journal.window.stored.event.timed.duration = **{ $when }** ({ $minutes } min)

journal.window.stored.event.where = Wo: { $location }

journal.window.stored.event.with = Mit: { $names }

journal.window.stored.evernote.attachment.missing = ein Anhang fehlt in diesem Export.

journal.window.stored.evernote.attachment.oversized = ein Anhang ist über 25 MB, also wurde er ausgelassen.

journal.window.stored.evernote.attachment.unmatched = ein Anhang passte nicht zu dieser Notiz, also wurde er ausgelassen.

journal.window.stored.evernote.author = Autor: { $author }

journal.window.stored.evernote.encrypted = ein Teil dieser Notiz ist in Evernote verschlüsselt. dieser Teil wurde nicht importiert.

journal.window.stored.evernote.tags = Schlagwörter: { $tags }

journal.window.stored.evernote.task.due = { $title }, fällig am { $due }

journal.window.stored.evernote.url = URL: { $url }

journal.window.stored.image.caption = **Bildunterschrift:**

journal.window.stored.image.date = **Datum:** { $date }

journal.window.stored.image.description.header = > [Bildbeschreibung — vom Modell abgeleitet]

journal.window.stored.image.description.unavailable = > nicht verfügbar — { $reason }

journal.window.stored.image.dimensions = **Abmessungen:** { $width }×{ $height }

journal.window.stored.image.entry.numbered = { $title } (Foto { $index })

journal.window.stored.image.entry.untitled = { $source } · { $date }

journal.window.stored.image.format = **Format:** { $format }

journal.window.stored.image.type = **Typ:** Bild

journal.window.import.takeoutphotos.action.cancel = Import abbrechen
journal.window.import.takeoutphotos.action.confirm = { $quantity ->
    [one] 1 Foto übernehmen
   *[other] { $display } Fotos übernehmen
}
journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
    [one] 1 verbleibendes Foto übernehmen
   *[other] { $display } verbleibende Fotos übernehmen
}
journal.window.import.takeoutphotos.action.finish = Import abschließen
journal.window.import.takeoutphotos.action.tryagain = erneut versuchen
journal.window.import.takeoutphotos.action.viewimport = diesen Import anzeigen
journal.window.import.takeoutphotos.back = zurück zu den Importen
journal.window.import.takeoutphotos.cancelled.heading = Import abgebrochen
journal.window.import.takeoutphotos.cancelled.nomore = es werden keine weiteren Fotos übernommen. dein Export bleibt, wo er ist.
journal.window.import.takeoutphotos.cancelled.none = deinem Journal wurde nichts hinzugefügt. dein Export bleibt, wo er ist.
journal.window.import.takeoutphotos.checked = { $quantity ->
    [one] 1 Foto direkt am Speicherort geprüft.
   *[other] { $display } Fotos direkt am Speicherort geprüft.
}
journal.window.import.takeoutphotos.confirmed.body = bestätigt. die solstone-App auf deinem Computer kann jetzt deine gewählten Fotos übernehmen. kehre zur solstone-App zurück, um den Fortschritt zu verfolgen. dein Export bleibt als deine Hauptkopie, wo er ist.
journal.window.import.takeoutphotos.confirmed.bodydevice = bestätigt. die solstone-App auf { $device } kann jetzt deine gewählten Fotos übernehmen. kehre zur solstone-App zurück, um den Fortschritt zu verfolgen. dein Export bleibt als deine Hauptkopie, wo er ist.
journal.window.import.takeoutphotos.confirmed.heading = deine Google-Takeout-Fotos werden übernommen
journal.window.import.takeoutphotos.confirmed.waitingclaim = wartet darauf, dass die solstone-App mit dem Übernehmen beginnt.
journal.window.import.takeoutphotos.fromdevice = von { $device }
journal.window.import.takeoutphotos.heading = Google-Takeout-Fotos prüfen
journal.window.import.takeoutphotos.heading.finish = Import von Google-Takeout-Fotos abschließen
journal.window.import.takeoutphotos.heading.resuming = verbleibende Google-Takeout-Fotos bestätigen
journal.window.import.takeoutphotos.idle.body = starte einen Scan unter "Import" in der solstone-App auf deinem Computer und öffne von dort den Link zur Prüfung.
journal.window.import.takeoutphotos.idle.heading = keine Google-Takeout-Fotos warten auf Prüfung
journal.window.import.takeoutphotos.leftout.ambiguous = unklares Datum oder unklare Zuordnung
journal.window.import.takeoutphotos.leftout.busymoments = zusätzliche Aufnahmen in lebhaften Momenten
journal.window.import.takeoutphotos.leftout.footer = für Ausgelassenes wird kein Fotoinhalt behalten. dein Export bleibt unverändert.
journal.window.import.takeoutphotos.leftout.localdups = doppelte Kopien in diesem Export
journal.window.import.takeoutphotos.leftout.localdupsnote = zusätzliche Kopien im Export lokal zusammengefasst
journal.window.import.takeoutphotos.leftout.neardups = nahezu identische Bilder
journal.window.import.takeoutphotos.leftout.noise = andere ausgelassene Fotos
journal.window.import.takeoutphotos.leftout.other = andere ausgelassene Elemente
journal.window.import.takeoutphotos.leftout.outsiderange = außerhalb des gewählten Zeitraums
journal.window.import.takeoutphotos.leftout.rejected = im Papierkorb oder ausgeschlossen
journal.window.import.takeoutphotos.leftout.screenshots = Bildschirmfotos
journal.window.import.takeoutphotos.leftout.shared = geteilte Fotos
journal.window.import.takeoutphotos.leftout.sharednote = geteilte Fotos oder Partnerfotos, die du nicht als Favoriten markiert hast
journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
    [one] 1 Element ausgelassen
   *[other] { $display } Elemente ausgelassen
}
journal.window.import.takeoutphotos.leftout.uncertain = unklare Herkunft oder Angaben
journal.window.import.takeoutphotos.leftout.undated = kein Aufnahmedatum
journal.window.import.takeoutphotos.leftout.undatednote = Elemente ohne verlässliches Aufnahmedatum bleiben draußen
journal.window.import.takeoutphotos.leftout.unreadable = unlesbare Elemente
journal.window.import.takeoutphotos.leftout.unsupportedformat = Fotos in nicht unterstützten Formaten
journal.window.import.takeoutphotos.leftout.unsupportedformatnote = andere Formate als JPEG und PNG, wie etwa HEIC
journal.window.import.takeoutphotos.leftout.videos = Videos
journal.window.import.takeoutphotos.localdups = { $quantity ->
    [one] 1 doppelte Kopie in diesem Export wurde lokal zusammengefasst.
   *[other] { $display } doppelte Kopien in diesem Export wurden lokal zusammengefasst.
}
journal.window.import.takeoutphotos.pinnedrange = Zeitraum aus deiner früheren Auswahl beibehalten: { $range }.
journal.window.import.takeoutphotos.range.all = alles
journal.window.import.takeoutphotos.range.allsince = alles (seit { $earliest })
journal.window.import.takeoutphotos.range.empty = keine gewählten Fotos in diesem Zeitraum. wähle einen größeren Zeitraum, um Fotos zu übernehmen.
journal.window.import.takeoutphotos.range.heading = welcher Zeitraum übernommen wird
journal.window.import.takeoutphotos.range.oneyear = das letzte Jahr
journal.window.import.takeoutphotos.range.sixmonths = die letzten 6 Monate
journal.window.import.takeoutphotos.range.thirtydays = die letzten 30 Tage
journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
    [one] 1 gewähltes Foto wurde zuvor in deinem Journal ausgelassen und blieb draußen.
   *[other] { $display } gewählte Fotos wurden zuvor in deinem Journal ausgelassen und blieben draußen.
}
journal.window.import.takeoutphotos.recap.matched = { $quantity ->
    [one] 1 gewähltes Foto stimmte mit einem Foto überein, das schon in deinem Journal ist, und bleibt verknüpft.
   *[other] { $display } gewählte Fotos stimmten mit Fotos überein, die schon in deinem Journal sind, und bleiben verknüpft.
}
journal.window.import.takeoutphotos.recap.received = { $quantity ->
    [one] 1 Foto ist bereits in deinem Journal angekommen und bleibt dort.
   *[other] { $display } Fotos sind bereits in deinem Journal angekommen und bleiben dort.
}
journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
    [one] 1 gewähltes Foto wurde zuvor aus deinem Journal entfernt und blieb draußen.
   *[other] { $display } gewählte Fotos wurden zuvor aus deinem Journal entfernt und blieben draußen.
}
journal.window.import.takeoutphotos.resuming.lostack = alle gewählten Fotos wurden in deinem Journal bereits berücksichtigt. bestätige, um diesen Import abzuschließen, ohne weitere Fotos zu senden.
journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
    [one] 1 Foto ist noch zu übernehmen.
   *[other] { $display } Fotos sind noch zu übernehmen.
}
journal.window.import.takeoutphotos.stale.body = diese Prüfung ist vielleicht beendet, abgebrochen oder abgelaufen. starte unter "Import" in der solstone-App auf deinem Computer einen neuen Scan oder scanne erneut.
journal.window.import.takeoutphotos.stale.heading = dieser Link zur Prüfung ist nicht mehr aktiv
journal.window.import.takeoutphotos.stalenotice = diese Prüfung hat sich geändert, daher werden unten die aktuellen Zahlen angezeigt.
journal.window.import.takeoutphotos.summary.plain = { $quantity ->
    [one] dein Journal hat 1 erinnerungswürdiges Foto ausgewählt.
   *[other] dein Journal hat { $display } erinnerungswürdige Fotos ausgewählt.
}
journal.window.import.takeoutphotos.summary.single = { $quantity ->
    [one] dein Journal hat 1 erinnerungswürdiges Foto ausgewählt ({ $date }).
   *[other] dein Journal hat { $display } erinnerungswürdige Fotos ausgewählt ({ $date }).
}
journal.window.import.takeoutphotos.summary.span = dein Journal hat { $display } erinnerungswürdige Fotos ausgewählt ({ $earliest } bis { $latest }).
journal.window.import.takeoutphotos.tgznote = TGZ-Archive brauchen nach deiner Bestätigung einen zweiten lokalen Lesedurchlauf auf deinem Computer.
journal.window.import.takeoutphotos.thinkingnotsetup = Denken ist noch nicht eingerichtet. diese Fotos können trotzdem schon übernommen werden und warten dann auf ihre Beschreibung.
journal.window.import.takeoutphotos.unavailable.body = dein Journal unterstützt die Prüfung von Google-Takeout-Fotos noch nicht. aktualisiere dein Journal und starte dann einen Scan unter "Import" in der solstone-App auf deinem Computer.
journal.window.import.takeoutphotos.unavailable.heading = aktualisiere dein Journal, um Google-Takeout-Fotos zu prüfen
journal.window.import.takeoutphotos.units.days = { $quantity ->
    [one] 1 Tag
   *[other] { $display } Tage
}
journal.window.import.takeoutphotos.units.gloss = jedes neue Foto wird einmal beschrieben, damit du danach suchen kannst. wenn dein Journal eine Übereinstimmung mit einer exakten Kopie findet, die schon dort ist, verknüpft es das Foto bei der Ankunft, ohne eine weitere Kopie hinzuzufügen. ältere Tage werden nach den letzten Tagen verarbeitet, die neuesten zuerst. dein Export bleibt als deine Hauptkopie, wo er ist.
journal.window.import.takeoutphotos.units.heading = was dieser Import verarbeitet
journal.window.import.takeoutphotos.units.photos = { $quantity ->
    [one] 1 Foto
   *[other] { $display } Fotos
}
journal.window.import.takeoutphotos.units.segments = { $quantity ->
    [one] ~1 Segment
   *[other] ~{ $display } Segmente
}
journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
    [one] ~1 Gedanke
   *[other] ~{ $display } Gedanken
}
journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
    [one] 1 Element konnte während des Scans nicht gelesen werden und wurde übersprungen.
   *[other] { $display } Elemente konnten während des Scans nicht gelesen werden und wurden übersprungen.
}
journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
    [one] 1 Foto in einem nicht unterstützten Format wurde während des Scans übersprungen.
   *[other] { $display } Fotos in nicht unterstützten Formaten wurden während des Scans übersprungen.
}
journal.window.import.takeoutphotos.updateerror = dein Journal war nicht erreichbar, um diese Prüfung zu aktualisieren. versuch es noch einmal.
journal.window.import.status.stage.detect = Prüfen der Datei
journal.window.import.status.stage.unknown = Verarbeitung
journal.window.import.strings.stage.stage = Phase
journal.window.import.status.failed.line.execution = beim Verarbeiten der Datei fehlgeschlagen
journal.window.import.status.failed.line.publication = beim Speichern in deinem Journal fehlgeschlagen
journal.window.import.status.unconfirmed.line.publication = Speichern in deinem Journal ließ sich nicht bestätigen
journal.window.import.status.unconfirmed.line.finalization = Abschluss ließ sich nicht bestätigen
journal.window.import.status.failed.line.timeout = Zeitüberschreitung vor dem Abschluss
journal.window.import.status.unconfirmed.line.timeout = Zeitüberschreitung ohne Bestätigung
journal.window.import.status.unconfirmed.line.interrupted = vor dem Abschluss unterbrochen
journal.window.import.status.unavailable.line.storage = gespeicherter Status ließ sich nicht prüfen
journal.window.import.status.failed.line.detect = beim Prüfen der Datei fehlgeschlagen
journal.window.import.detail.failed.lead.execution = dieser Import ist beim Verarbeiten der Datei fehlgeschlagen.
journal.window.import.detail.failed.lead.publication = dieser Import ist beim Speichern in deinem Journal fehlgeschlagen.
journal.window.import.detail.unconfirmed.lead.publication = dein Journal konnte nicht bestätigen, ob das Speichern dieses Imports abgeschlossen ist.
journal.window.import.detail.unconfirmed.lead.finalization = dein Journal konnte nicht bestätigen, ob dieser Import abgeschlossen ist.
journal.window.import.detail.failed.lead.timeout = bei diesem Import ist vor dem Abschluss eine Zeitüberschreitung aufgetreten.
journal.window.import.detail.unconfirmed.lead.timeout = bei diesem Import ist eine Zeitüberschreitung aufgetreten, bevor dein Journal den Abschluss bestätigen konnte.
journal.window.import.detail.unconfirmed.lead.interrupted = dieser Import wurde vor dem Abschluss unterbrochen.
journal.window.import.detail.unavailable.lead.storage = dein Journal konnte den gespeicherten Status dieses Imports nicht prüfen.
journal.window.import.detail.failed.lead.detect = dieser Import ist beim Prüfen der Datei fehlgeschlagen.
journal.window.import.detail.failed.lead.generic = dieser Import ist beim Verarbeiten fehlgeschlagen.
journal.window.import.detail.outcome.next.execution = prüfe, ob sich die Datei normal öffnen lässt und ein unterstütztes Format hat, und prüfe dein Journal, bevor du sie erneut importierst.
journal.window.import.detail.outcome.next.detect = prüfe, ob sich die Datei normal öffnen lässt und ein unterstütztes Format hat, und versuch dann erneut, sie zu importieren.
journal.window.import.detail.outcome.next.publication.failed = prüfe, ob dein Journal freien Speicherplatz hat, und prüfe, ob schon etwas aus dieser Datei dort ist, bevor du sie erneut importierst.
journal.window.import.detail.outcome.next.check.before.reimport = prüfe in deinem Journal, ob schon etwas aus dieser Datei dort ist, bevor du sie erneut importierst.
journal.window.import.detail.outcome.next.timeout = prüfe in deinem Journal, ob schon etwas aus dieser Datei dort ist, bevor du es erneut versuchst.
journal.window.import.detail.outcome.next.interrupted = dein Journal wurde möglicherweise neu gestartet, während dieser Import lief. prüfe, ob schon etwas aus dieser Datei dort ist, bevor du sie erneut importierst.
journal.window.import.detail.outcome.next.reload.or.check = lade diese Seite neu oder prüfe in deinem Journal, ob schon etwas aus dieser Datei dort ist.
journal.window.import.detail.outcome.next.failed.generic = prüfe die Datei und dein Journal und versuch dann erneut, sie zu importieren.
journal.window.import.link.label.view.import.details = Importdetails anzeigen
journal.window.backup.history.details = über diese Sicherung
journal.window.backup.verification.passed = in den geprüften Daten wurden keine Probleme gefunden

journal.window.import.history.label.added = hinzugefügt

journal.window.backup.copy.operation.reason.labels.backup.running = eine Sicherungsaufgabe läuft gerade, daher wurde nichts ausgeschaltet oder gelöscht. warte, bis sie fertig ist, und versuch es dann noch einmal.

journal.window.backup.copy.operation.reason.labels.teardown.not.started = das Ausschalten und Löschen deiner Sicherung konnte nicht starten. an der Sicherung wurde nichts geändert. versuch es noch einmal, und falls es weiter nicht startet, hol dir Hilfe.

journal.window.backup.copy.operation.reason.labels.teardown.partial = das Ausschalten und Löschen deiner Sicherung hat unterwegs gestoppt; ein Teil davon oder alles ist möglicherweise gelöscht. falls die Sicherung noch an ist, versuch es noch einmal, um abzuschließen. stoppt es wieder, hol dir Hilfe.

journal.window.import.detail.merge.entities.created = { $quantity ->
    [one] { $count } erstellt
   *[other] { $count } erstellt
    }

journal.window.import.detail.merge.entities.merged = { $quantity ->
    [one] { $count } zusammengeführt
   *[other] { $count } zusammengeführt
    }

journal.window.import.detail.merge.facets.created = { $quantity ->
    [one] { $count } erstellt
   *[other] { $count } erstellt
    }

journal.window.import.detail.merge.facets.merged = { $quantity ->
    [one] { $count } zusammengeführt
   *[other] { $count } zusammengeführt
    }

journal.window.import.detail.merge.imports.copied = { $quantity ->
    [one] { $count } kopiert
   *[other] { $count } kopiert
    }

journal.window.import.detail.merge.imports.skipped = { $quantity ->
    [one] { $count } übersprungen
   *[other] { $count } übersprungen
    }

journal.window.stored.body.summary.retained.unfiled = { $quantity ->
    [one] 1 aktualisierter Eintrag blieb ohne Facette.
   *[other] { $count } aktualisierte Einträge blieben ohne Facette.
    }

journal.window.stored.body.summary.strava.kept.unfiled = { $quantity ->
    [one] 1 Training blieb ohne Facette.
   *[other] { $count } Trainings blieben ohne Facette.
    }

journal.window.stored.event.rrule.nth.fri = { $position ->
    [first] ersten Freitag
    [second] zweiten Freitag
    [third] dritten Freitag
    [fourth] vierten Freitag
    [fifth] fünften Freitag
   *[last] letzten Freitag
    }

journal.window.stored.event.rrule.nth.mon = { $position ->
    [first] ersten Montag
    [second] zweiten Montag
    [third] dritten Montag
    [fourth] vierten Montag
    [fifth] fünften Montag
   *[last] letzten Montag
    }

journal.window.stored.event.rrule.nth.sat = { $position ->
    [first] ersten Samstag
    [second] zweiten Samstag
    [third] dritten Samstag
    [fourth] vierten Samstag
    [fifth] fünften Samstag
   *[last] letzten Samstag
    }

journal.window.stored.event.rrule.nth.sun = { $position ->
    [first] ersten Sonntag
    [second] zweiten Sonntag
    [third] dritten Sonntag
    [fourth] vierten Sonntag
    [fifth] fünften Sonntag
   *[last] letzten Sonntag
    }

journal.window.stored.event.rrule.nth.thu = { $position ->
    [first] ersten Donnerstag
    [second] zweiten Donnerstag
    [third] dritten Donnerstag
    [fourth] vierten Donnerstag
    [fifth] fünften Donnerstag
   *[last] letzten Donnerstag
    }

journal.window.stored.event.rrule.nth.tue = { $position ->
    [first] ersten Dienstag
    [second] zweiten Dienstag
    [third] dritten Dienstag
    [fourth] vierten Dienstag
    [fifth] fünften Dienstag
   *[last] letzten Dienstag
    }

journal.window.stored.event.rrule.nth.wed = { $position ->
    [first] ersten Mittwoch
    [second] zweiten Mittwoch
    [third] dritten Mittwoch
    [fourth] vierten Mittwoch
    [fifth] fünften Mittwoch
   *[last] letzten Mittwoch
    }

journal.window.stored.event.rrule.on.nth = { $base } am { $days }

journal.window.backup.copy.destination.edit.refusals.setup.cut.short = eine frühere Einrichtung dort wurde abgebrochen und lässt sich nicht abschließen, also wurde nichts gespeichert. nutze einen leeren Ordner in deinem Bucket.

journal.window.backup.copy.destination.existing.action = diese Sicherung verwenden

journal.window.backup.copy.destination.existing.back = anderes Ziel eingeben

journal.window.backup.copy.destination.existing.lead = dein Journal hat dort schon eine Sicherung. wenn du sie verwendest, kommen neue Kopien zu den vorhandenen hinzu.

journal.window.backup.copy.destination.existing.saved = gespeichert. dein Journal hat dort schon eine Sicherung, daher wirst du beim Einschalten der Sicherung danach gefragt.

journal.window.backup.copy.destination.existing.shared = sichert eine Kopie deines Journals auf einem anderen Computer ebenfalls dorthin, teilen sich beide eine Sicherung: schaltest du sie auf einem aus und löschst sie, ist sie für beide weg.

journal.window.backup.copy.destination.existing.title = vorhandene Sicherung dort verwenden?

journal.window.backup.copy.destination.in.use.saved = beim Einschalten wird das gespeicherte Ziel verwendet:

journal.window.backup.copy.destination.in.use.unsaved = speichere dieses Ziel, bevor du die Sicherung einschaltest, oder leere diese Felder, um das gespeicherte Ziel zu verwenden:

journal.window.backup.copy.destination.in.use.unsaved.first = speichere dieses Ziel, bevor du die Sicherung einschaltest.

journal.window.backup.copy.destination.reason.labels.repository.key.refused = dort liegt schon eine Sicherung, die dein Wiederherstellungsschlüssel nicht öffnen kann. wähle ein anderes Ziel.

journal.window.backup.copy.destination.reason.labels.setup.cut.short = eine frühere Einrichtung dort wurde abgebrochen und lässt sich nicht abschließen. nutze einen leeren Ordner in deinem Bucket.

journal.window.backup.copy.operation.reason.labels.backup.changed = während dies lief, hat sich etwas in deiner Sicherung oder deinem Journal geändert, daher wurde bei diesem Versuch nichts gelöscht. versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.backup.unread = dein Journal kann anhand seiner eigenen Aufzeichnungen nicht sagen, was die Medienauslagerung in deine Sicherung verschoben hat, und konnte diese nicht durchsuchen, um es herauszufinden; daher hat dieser Versuch nichts gelöscht. versuch es noch einmal; stoppt es weiter, prüfe Verbindung und Sicherungsspeicher.

journal.window.backup.copy.operation.reason.labels.portal.error = das Diensteportal hat keine Antwort geliefert, die dein Journal nutzen konnte. versuch es gleich noch einmal.

journal.window.backup.copy.operation.reason.labels.restored.unconfirmed = dein Journal wurde wiederhergestellt, aber seine Sicherungseinstellungen konnten nicht bestätigt werden. prüfe, ob die verschlüsselte Sicherung an ist.

journal.window.backup.offload.restore.unreadable.file = konnte nicht aus deiner Sicherung gelesen werden

journal.window.backup.offload.restore.unreadable.files = { $files_quantity ->
    [one] { $files } Datei konnte nicht aus deiner Sicherung gelesen werden.
   *[other] { $files } Dateien konnten nicht aus deiner Sicherung gelesen werden.
    }

journal.window.backup.offload.restore.unreadable.heading = es konnte nicht alles wiederhergestellt werden

journal.window.backup.offload.restore.unreadable.step = wähle "diesen Tag wiederherstellen", um es erneut zu versuchen. falls nicht alles zurückkommt, hol dir Hilfe. lass deine Sicherung unverändert, bis alles zurück ist: schalte sie nicht aus und ändere das Ziel nicht. sie enthält möglicherweise die einzige Kopie dessen, was nicht zurückkam.

journal.window.backup.response.backup.refusal.your.destination.changed.since = dein Sicherungsziel hat sich geändert, seit du gefragt wurdest, also wurde nichts eingeschaltet oder gespeichert.

journal.window.backup.response.destination.result.message.saved.without.being.checked = gespeichert, aber nicht geprüft: das Sicherungsprogramm startete nicht

journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup = dein Journal hat dort schon eine Sicherung

journal.window.backup.status.check.unfinished.date.known = nicht abgeschlossen, { $recorded_at }

journal.window.backup.status.check.unfinished.date.unknown = nicht abgeschlossen, Datum unbekannt

journal.window.backup.status.check.unfinished.weekly.date.known = nicht abgeschlossen, { $recorded_at }. dein Journal prüft jede Woche erneut.

journal.window.backup.status.check.unfinished.weekly.date.unknown = nicht abgeschlossen, Datum unbekannt. dein Journal prüft jede Woche erneut.

journal.window.backup.status.last.attempt.completed.next.due = { $state ->
    [passed] deine letzte Sicherung wurde abgeschlossen: { $completed_at }. die nächste war fällig: { $due_at }. sie ist noch nicht fertig.
   *[ahead] deine letzte Sicherung wurde abgeschlossen: { $completed_at }. die nächste ist fällig: { $due_at }.
    }

journal.window.backup.status.no.message = dazu wurde keine Fehlermeldung gespeichert.

journal.window.backup.status.schedule.next.due = { $state ->
    [passed] die nächste Sicherung war fällig: { $due_at }. sie ist noch nicht fertig.
   *[ahead] die nächste Sicherung ist fällig: { $due_at }.
    }

journal.window.backup.status.step.check.cannot.finish = die Stichprobe konnte nicht abgeschlossen werden. das heißt nicht, dass deine Sicherung beschädigt ist, aber hol dir dazu Hilfe.

journal.window.backup.status.step.check.computer.online = prüfe, ob der Computer deines Journals online ist. falls ja, hol dir Hilfe.

journal.window.backup.status.step.check.not.explained = eine ältere Version deines Journals hat nicht gespeichert, warum diese Stichprobe fehlschlug, daher zeigt sie nicht, ob deine Sicherung beschädigt ist. besteht die nächste wöchentliche Stichprobe, verschwindet diese Warnung. steht sie danach noch hier, hol dir Hilfe.

journal.window.backup.status.step.check.storage = falls sich dein Speicher oder seine Zugangsdaten geändert haben, wähle unter Sicherung "Ziel ändern". bei allem anderen hol dir Hilfe.

journal.window.backup.status.step.find.storage = prüfe, ob Bucket und Ordner noch da sind. falls sie verschoben wurden, wähle unter Sicherung "Ziel ändern". falls sie weg sind, hol dir Hilfe, bevor du ein neues Ziel einrichtest.

journal.window.backup.status.step.get.help = hol dir dazu Hilfe.

journal.window.backup.status.step.key.is.kept = dein Journal bewahrt diesen Schlüssel selbst auf. er ist nicht dein Wiederherstellungsschlüssel, daher musst du nichts prüfen oder ersetzen. hol dir dazu Hilfe.

journal.window.backup.status.step.leave.damaged = die Stichprobe fand Schäden in der Sicherungskopie. hol dir dazu Hilfe und lass die Sicherung bis dahin unverändert: schalte sie nicht aus und ändere das Ziel nicht. exportiere dein Journal für eine separate Kopie dessen, was noch darin ist.

journal.window.backup.status.step.leave.replaced.storage = diese Stichprobe betraf den Speicher, den du früher genutzt hast. manche ältere Originale liegen möglicherweise nur dort, also lass ihn unverändert und hol dir dazu Hilfe.

journal.window.backup.status.step.link.again = ist das eine alte Kopie deines Journals, stoppe sie und verknüpfe sie nicht. öffne sonst Sicherung und wähle "Sicherung einrichten" zum Neuverknüpfen. hält sol pbc die alte Sicherung nicht mehr, startet eine neue. Verknüpfung erneut abgelehnt? hol dir Hilfe.

journal.window.backup.status.step.moved.computer = wenn du dein Journal auf einen anderen Computer verschoben hast, ist hier nichts zu tun. willst du von diesem aus sichern oder kennst du keine andere Kopie, hol dir Hilfe, bevor du die Sicherung erneut einrichtest.

journal.window.backup.status.step.reload = lade diese Seite neu, um es noch einmal zu versuchen. bleibt das so, hol dir Hilfe.

journal.window.backup.status.step.restart.computer = starte den Computer deines Journals neu. bleibt das so, hol dir Hilfe.

journal.window.backup.status.step.stay.online = lass dein Journal online, bis eine Sicherung fertig ist. läuft sie weiter in eine Zeitüberschreitung, hol dir Hilfe.

journal.window.backup.status.step.try.by.hand = wähle unter Sicherung "jetzt eine Sicherung anlegen", um es erneut zu versuchen. passiert das wieder, hol dir Hilfe.

journal.window.backup.status.step.turn.on.in.portal = schalte sie dort ein, dann läuft die Sicherung von selbst weiter. 30 Tage nach Ende der verschlüsselten Sicherung löscht sol pbc die Sicherung, die es hält.

journal.window.backup.status.step.turn.on.in.portal.then.try = schalte sie dort ein und wähle dann unter Sicherung "jetzt eine Sicherung anlegen". 30 Tage nach Ende der verschlüsselten Sicherung löscht sol pbc die Sicherung, die es hält.

journal.window.backup.status.step.wait = dein Journal versucht es von selbst erneut. bleibt das so, hol dir Hilfe.

journal.window.backup.teardown.question.again = was dein Journal gefunden hat, stimmt nicht mit dem überein, was du bestätigt hast, prüfe das also erneut. einiges in deiner Sicherung existiert möglicherweise nirgendwo sonst. bei diesem Versuch wurde nichts gelöscht.

journal.window.backup.teardown.question.copies = { $files_quantity ->
    [one] die Medienauslagerung hat { $files } älteres Original ({ $details }) in deine Sicherung kopiert, und dein Journal kann es keiner noch vorhandenen Aufnahme zuordnen.
   *[other] die Medienauslagerung hat { $files } ältere Originale ({ $details }) in deine Sicherung kopiert, und dein Journal kann sie keinen noch vorhandenen Aufnahmen zuordnen.
    }

journal.window.backup.teardown.question.details.day = { $size }, hochgeladen am { $date }

journal.window.backup.teardown.question.details.range = { $size }, hochgeladen vom { $first } bis { $last }

journal.window.backup.teardown.question.details.undated = { $size }, Datum des Hochladens unbekannt

journal.window.backup.teardown.question.keep = das Löschen deiner Sicherung löscht auch all das. dein Journal kann es nicht aus deiner Sicherung wiederherstellen, und eine vollständige Wiederherstellung vorher rettet es auch nicht. um es zu behalten, behalte deine Sicherung. um neue Sicherungen ohne Löschen zu stoppen, pausiere die Sicherung stattdessen.

journal.window.backup.teardown.question.lead = einiges in deiner Sicherung existiert möglicherweise nirgendwo sonst, daher hat dein Journal angehalten, um bei dir nachzufragen. bei diesem Versuch wurde nichts gelöscht.

journal.window.backup.teardown.question.others = { $backups_quantity ->
    [one] der Speicher deiner Sicherung enthält außerdem { $backups } Sicherung ({ $details }), die dein Journal nicht erkennt.
   *[other] der Speicher deiner Sicherung enthält außerdem { $backups } Sicherungen ({ $details }), die dein Journal nicht erkennt.
    }

journal.window.backup.teardown.question.size.unknown = Größe unbekannt

journal.window.backup.teardown.question.unlooked = dein Journal konnte deine gesamte Sicherung nicht durchsuchen, daher kann dort etwas liegen, wovon es nichts weiß.

journal.window.export.offload.unconfirmed.body = { $size } an ausgelagerten Aufnahmen sind nicht in diesem Journal und werden nicht in diesem ZIP sein. dein Journal kann nicht bestätigen, dass deine Sicherung sie wiederherstellen kann. bevor du dieses Journal außer Betrieb nimmst, öffne Sicherung und versuche, sie wiederherzustellen.

journal.window.export.offload.unconfirmed.title = nicht bestätigt, dass sich ältere Aufnahmen ({ $days }) wiederherstellen lassen

journal.window.export.ready.meta.dated = { $mode } · { $size } · vorbereitet: { $day } um { $time }

journal.window.export.sized.counting.again = gezählt: { $measured_at } · { $days } · { $files }. wird gerade erneut gezählt.

journal.window.export.sized.on.date = gezählt: { $measured_at } · { $days } · { $files }

journal.window.import.removal.receipt.erase.when.many = { $when ->
    [today] sie werden heute endgültig gelöscht, wenn du sie nicht wiederherstellst.
    [tomorrow] sie werden morgen endgültig gelöscht, wenn du sie nicht wiederherstellst.
   *[date] sie werden am { $erase_day } endgültig gelöscht, wenn du sie nicht wiederherstellst.
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
    [today] wird heute endgültig gelöscht, wenn du ihn nicht wiederherstellst.
    [tomorrow] wird morgen endgültig gelöscht, wenn du ihn nicht wiederherstellst.
   *[date] wird am { $erase_day } endgültig gelöscht, wenn du ihn nicht wiederherstellst.
    }

journal.window.backup.copy.destination.edit.refusals.access = dein Speicher hat den Zugriff verweigert, daher wurde nichts gespeichert. prüfe den Bucket-Namen und ob diese Zugangsdaten dort lesen, schreiben und löschen dürfen.

journal.window.backup.copy.destination.edit.refusals.backup.key.refused = dein Speicher hat diese Zugangsdaten akzeptiert, aber der eigene Schlüssel deines Journals konnte die Sicherung dort nicht öffnen, daher wurde nichts gespeichert. hol dir dabei Hilfe.

journal.window.backup.copy.destination.reason.labels.access = dein Speicher hat den Zugriff verweigert. prüfe den Bucket-Namen und ob diese Zugangsdaten dort lesen, schreiben und löschen dürfen.

journal.window.backup.copy.destination.reason.labels.credentials.refused = das Ziel hat die Zugangsdaten abgelehnt. prüfe sie und versuch es noch einmal.

journal.window.backup.copy.management.rotate.failed.changing = der Wechsel zu einem neuen Wiederherstellungsschlüssel wurde nicht abgeschlossen. wähle "Wiederherstellungsschlüssel anzeigen" und speichere den neuen; behalte den alten auch. wechsle den Schlüssel erneut aus, um mit demselben neuen Schlüssel abzuschließen. klappt das nicht, hol dir Hilfe.

journal.window.backup.copy.management.rotate.failed.replaced = wähle "Wiederherstellungsschlüssel anzeigen" und speichere ihn. er ist jetzt dein Wiederherstellungsschlüssel und kann dein Journal wiederherstellen, sobald eine Sicherung damit fertig ist.

journal.window.backup.copy.management.rotate.failed.unchanged = dein Wiederherstellungsschlüssel wurde nicht ausgewechselt. behalte den gespeicherten.

journal.window.backup.copy.management.status.labels.last.prune.failed = nicht abgeschlossen

journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed = dein Journal konnte deine Sicherung nicht öffnen.

journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive = die verschlüsselte Sicherung ist im Diensteportal nicht eingeschaltet, daher hat die Medienwiederherstellung gestoppt.

journal.window.backup.copy.offload.restore.reason.labels.segment.identity = dein Journal konnte manche Dateien keiner seiner Aufnahmen zuordnen, daher wurden sie nicht wiederhergestellt.

journal.window.backup.copy.operation.reason.labels.backup.setup.changed = die Einrichtung deiner Sicherung hat sich geändert, bevor der Wechsel zu einem neuen Wiederherstellungsschlüssel abgeschlossen war; daher lässt sich der Wechsel auch durch erneutes Auswechseln nicht abschließen. wähle "Wiederherstellungsschlüssel anzeigen", speichere den neuen Schlüssel und behalte den alten auch. hol dir dann Hilfe.

journal.window.backup.copy.operation.reason.labels.destination.changed = die Sicherungseinstellungen haben sich währenddessen geändert, daher wurde der Vorgang gestoppt. versuch es noch einmal.

journal.window.backup.copy.operation.reason.labels.journal.busy = eine andere Änderung an deinem Journal läuft noch. versuch es gleich noch einmal.

journal.window.backup.copy.operation.reason.labels.pds.recovery.bound = dein Wiederherstellungsschlüssel kann nicht ausgewechselt werden, weil der persönliche Datenserver deines Journals von ihm abhängt.

journal.window.backup.copy.operation.reason.labels.recovery.key.refused = der Wiederherstellungsschlüssel, den dein Journal hat, öffnet diese Sicherung nicht, daher kann er hier nicht ausgewechselt werden. hol dir dabei Hilfe.

journal.window.backup.copy.operation.reason.labels.teardown.unknown = dein Journal kann nicht erkennen, wie weit das Ausschalten gekommen ist; ein Teil deiner Sicherung oder die ganze Sicherung ist möglicherweise gelöscht. starte dein Journal neu und öffne dann Sicherung erneut. falls die Sicherung noch an ist, versuch es noch einmal, um abzuschließen.

journal.window.backup.offload.restore.step.again = aus deiner Sicherung wurde nichts entfernt. versuch es noch einmal, und falls es erneut passiert, hol dir Hilfe.

journal.window.backup.offload.restore.step.conflict = falls die Datei in deinem Journal nicht die gewünschte ist, hol dir Hilfe. lass deine Sicherung bis dahin unverändert.

journal.window.backup.offload.restore.step.keep = hol dir dabei Hilfe. lass deine Sicherung bis dahin unverändert: schalte sie nicht aus und ändere ihr Ziel nicht. sie enthält möglicherweise die einzige Kopie dessen, was nicht zurückkam.

journal.window.backup.offload.restore.step.online = aus deiner Sicherung wurde nichts entfernt. prüfe, ob der Computer deines Journals online ist, und versuch es noch einmal. falls es erneut passiert, hol dir Hilfe.

journal.window.backup.offload.restore.step.portal = schalte sie dort ein und versuch es noch einmal. 30 Tage nachdem die verschlüsselte Sicherung beendet wurde, löscht sol pbc die Sicherung, die es hält.

journal.window.backup.offload.restore.step.restart = aus deiner Sicherung wurde nichts entfernt. starte dein Journal neu und versuch es noch einmal. falls es erneut passiert, hol dir Hilfe.

journal.window.backup.offload.restore.step.space = aus deiner Sicherung wurde nichts entfernt. schaffe auf dem Computer deines Journals etwas Speicherplatz frei und versuch es noch einmal. falls es erneut passiert, hol dir Hilfe.

journal.window.backup.offload.stopped.step.daily = sie entfernt kein Original, bevor seine Kopie in deiner Sicherung überprüft wurde. sie versucht es jeden Tag erneut. bleibt das so, hol dir Hilfe.

journal.window.backup.offload.stopped.step.once = sie entfernt kein Original, bevor seine Kopie in deiner Sicherung überprüft wurde. hol dir Hilfe, falls es erneut passiert.

journal.window.backup.response.destination.result.message.the.destination.refused.access = das Ziel hat den Zugriff verweigert

journal.window.backup.restored.aside = { $files_quantity ->
    [one] beim Wiederherstellen deines Journals wurde { $files } Datei beiseitegelegt, die sich keiner Aufnahme zuordnen ließ. sie ist vielleicht eine Aufnahme, die du zurückhaben willst, oder eine Kopie von etwas, das du seitdem endgültig gelöscht hast.
   *[other] beim Wiederherstellen deines Journals wurden { $files } Dateien beiseitegelegt, die sich keiner Aufnahme zuordnen ließen. sie sind vielleicht Aufnahmen, die du zurückhaben willst, oder Kopien von etwas, das du seitdem endgültig gelöscht hast.
}

journal.window.backup.restored.aside.step = { $files_quantity ->
    [one] hol dir Hilfe, um sie zurückzulegen oder zu entfernen.
   *[other] hol dir Hilfe, um sie zurückzulegen oder zu entfernen.
}

journal.window.backup.restored.aside.stored = { $files_quantity ->
    [one] im Speicher deiner Sicherung liegt sie möglicherweise auch noch.
   *[other] im Speicher deiner Sicherung liegen sie möglicherweise auch noch.
}

journal.window.backup.restored.hide = ausblenden

journal.window.backup.restored.untold = { $files_quantity ->
    [one] beim Wiederherstellen deines Journals kam { $files } Datei nicht zurück, und dein Journal kann nicht erkennen, ob sie absichtlich entfernt wurde. hol dir Hilfe, um nach ihr zu suchen, und behalte den Speicher deiner Sicherung, bis dir jemand bei der Suche geholfen hat: die Datei liegt möglicherweise noch dort.
   *[other] beim Wiederherstellen deines Journals kamen { $files } Dateien nicht zurück, und dein Journal kann nicht erkennen, ob sie absichtlich entfernt wurden. hol dir Hilfe, um nach ihnen zu suchen, und behalte den Speicher deiner Sicherung, bis dir jemand bei der Suche geholfen hat: sie liegen möglicherweise noch dort.
}

journal.window.backup.restored.untold.unknown = beim Wiederherstellen deines Journals konnte es nicht prüfen, ob Dateien fehlen. hol dir Hilfe, um nach fehlenden Dateien zu suchen, und behalte den Speicher deiner Sicherung, bis dir jemand bei der Suche geholfen hat: sie liegen möglicherweise noch dort.

journal.window.export.err.busy.body = eine andere Kopie wird bereits vorbereitet oder heruntergeladen. versuch es noch einmal, sobald sie fertig ist.

journal.window.export.err.busy.title = eine andere Kopie ist in Arbeit

journal.window.export.err.download.body = das vorbereitete ZIP fehlt oder ist nicht lesbar. bereite eine neue Kopie vor, und falls es erneut passiert, hol dir Hilfe.

journal.window.export.err.download.title = diese Kopie ließ sich nicht herunterladen

journal.window.import.consent.removal.never.started.many = sie sind nie gestartet und haben daher nichts in dein Journal gebracht.

journal.window.import.consent.removal.never.started.one = er ist nie gestartet und hat daher nichts in dein Journal gebracht.

journal.window.import.consent.removal.never.started.own.erase = dadurch werden jede Originaldatei, die ein Import behalten hat, und dessen Zeile in deinem Importverlauf endgültig gelöscht.

journal.window.import.consent.removal.never.started.own.move = dadurch werden jede Originaldatei, die ein Import behalten hat, und dessen Zeile in deinem Importverlauf verschoben.

journal.window.import.detail.audio.gap.part = { $start } bis { $end } in der Aufnahme

journal.window.import.detail.audio.gap.recording = { $start } bis { $end } in der Aufnahme vom { $recorded }

journal.window.import.detail.audio.gap.said = { $quantity ->
    [one] ein Teil einer Aufnahme konnte nicht gelesen werden und ist daher nicht in deinem Journal. der Rest der Aufnahme schon.
   *[other] Teile von { $count } Aufnahmen konnten nicht gelesen werden und sind daher nicht in deinem Journal. der Rest jeder Aufnahme schon.
}

journal.window.import.detail.audio.gap.step.app = falls das Original noch in { $app } ist, spiele es dort ab, um zu prüfen, was fehlt. dein Journal versucht es nicht erneut.

journal.window.import.detail.audio.gap.step.file = falls du das Original noch hast, spiele es ab, um zu prüfen, was fehlt. dein Journal versucht es nicht erneut.

journal.window.import.detail.details.label = Details

journal.window.import.history.count.imports = { $import_quantity ->
    [one] { $imports } Import
   *[other] { $imports } Importe
}

journal.window.import.import.delete.copy.waits.erase = das wurde nicht endgültig gelöscht, weil noch ein Import oder ein anderer Löschvorgang läuft. versuch es noch einmal, sobald das fertig ist.

journal.window.import.import.delete.copy.waits.move = das wurde nicht verschoben, weil noch ein Import oder ein anderer Löschvorgang läuft. versuch es noch einmal, sobald das fertig ist.

journal.window.import.removal.date.added = hinzugefügt: { $day }

journal.window.import.import.delete.copy.originals.go.many = die Originalmedien ihrer Segmente im Papierkorb werden mit ihnen endgültig gelöscht.

journal.window.import.import.delete.copy.originals.go.one = die Originalmedien seiner Segmente im Papierkorb werden mit ihm endgültig gelöscht.

journal.window.import.import.delete.copy.originals.stay.many = die beschädigten Originale ihrer Segmente bleiben bis zu ihrem Löschdatum im Papierkorb. sobald die Importe endgültig gelöscht sind, kannst du diese Originale nicht mehr wiederherstellen.

journal.window.import.import.delete.copy.originals.stay.one = die beschädigten Originale seiner Segmente bleiben bis zu ihrem Löschdatum im Papierkorb. sobald der Import endgültig gelöscht ist, kannst du sie nicht mehr wiederherstellen.

journal.window.import.import.delete.copy.shared.note = das blieb erhalten, weil der Datensatz deines Journals zu seinem Eintrag von { $day } um { $time } beschädigt ist. dieser mit einem anderen Import geteilte Eintrag ist vielleicht die einzige verbliebene Kopie. lösche den Eintrag in der Ansicht Erinnerungen und versuch es noch einmal.

journal.window.import.leave.file.question = die gewählte Datei wurde noch nicht importiert. wenn du jetzt gehst, musst du sie erneut auswählen. trotzdem verlassen?

journal.window.backup.offload.storage.elsewhere = dein Journal hat einige Aufnahmen ({ $dates }) in einem früheren Speicher gesichert. behalte diesen Speicher. wenn du wieder dorthin wechseln kannst, kannst du versuchen, diese Aufnahmen dort wiederherzustellen.

journal.window.backup.offload.storage.restore = dein Journal wird versuchen, die Aufnahmen in der Sicherung wiederherzustellen, die es jetzt verwendet.

journal.window.backup.offload.storage.skipped = einige Aufnahmen, die dein Journal in einem früheren Speicher gesichert hat, wurden nicht wiederhergestellt.

journal.window.backup.offload.storage.unknown = dein Journal kann nicht feststellen, welche Sicherung einige Aufnahmen ({ $dates }) enthält. behalte jeden früheren Sicherungsspeicher, bis du es weißt.

journal.window.backup.offload.storage.elsewhere.days = { $days_quantity ->
    [one] dein Journal hat einige Aufnahmen von { $days } Tag in einem früheren Speicher gesichert. behalte diesen Speicher. wenn du wieder dorthin wechseln kannst, kannst du versuchen, diese Aufnahmen dort wiederherzustellen.
   *[other] dein Journal hat einige Aufnahmen von { $days } verschiedenen Tagen in einem früheren Speicher gesichert. behalte diesen Speicher. wenn du wieder dorthin wechseln kannst, kannst du versuchen, diese Aufnahmen dort wiederherzustellen.
}

journal.window.backup.offload.storage.unknown.days = { $days_quantity ->
    [one] dein Journal kann nicht feststellen, welche Sicherung einige Aufnahmen von { $days } Tag enthält. behalte jeden früheren Sicherungsspeicher, bis du es weißt.
   *[other] dein Journal kann nicht feststellen, welche Sicherung einige Aufnahmen von { $days } verschiedenen Tagen enthält. behalte jeden früheren Sicherungsspeicher, bis du es weißt.
}

journal.window.import.ox.detail.document.choice = diese Datei ist kein Export, den dein Journal erkennt. du kannst sie trotzdem als Dokument zum Lesen und Durchsuchen übernehmen.

journal.window.backup.linked.chronicle = die Sicherung wurde gestoppt, weil chronicle ein verknüpfter Ordner ist. die Sicherung kann seinen Inhalt nicht einbeziehen.

journal.window.backup.linked.folders = die letzte Sicherung hat die Links zu diesen Ordnern gespeichert, ihren Inhalt aber ausgelassen: { $folders }

journal.window.import.detail.merge.choices.hidden = Orte oder Namen, die du im Archiv ausgeblendet hast, sind hier auch ausgeblendet.

journal.window.backup.copy.action.labels.confirm.key = Schlüssel bestätigen

journal.window.backup.copy.management.rotate.confirm.leak = wer deine Sicherung bereits geöffnet oder kopiert hat, kann weiterhin lesen, was kopiert wurde. falls diese Person auch auf den Speicherort zugreifen kann, kann sie den Rest deiner Sicherung und jede neuere Sicherung lesen und möglicherweise alles löschen.

journal.window.backup.copy.management.rotate.confirm.leak.hosted = der Speicherort deiner Sicherung ist für alle erreichbar, die sich im Diensteportal als du anmelden können. falls jemand anderes das könnte, sperre diese Person dort aus, bevor du deinen Schlüssel ersetzt. stelle sicher, dass nur du deine E-Mails öffnen kannst, da die Anmeldecodes dorthin gehen. entferne dann im Diensteportal jede E-Mail-Adresse und jeden Passkey, die nicht dir gehören, und melde jedes andere Gerät ab. falls du etwas davon nicht entfernen kannst, ersetze deinen Schlüssel trotzdem und hol dir Hilfe. ersetze jetzt deinen Schlüssel, auch wenn du das vor diesen Schritten schon getan hast. wer deine Sicherung bereits geöffnet hat, kann möglicherweise noch bis zu drei weitere Tage lang auf den Speicherort zugreifen und in deiner nächsten Sicherung deinen neuen Schlüssel finden. falls jemand sie möglicherweise geöffnet hat, ersetze deinen Schlüssel nach drei Tagen noch einmal.

journal.window.backup.copy.management.rotate.confirm.leak.own = um sie von deinem Speicher fernzuhalten, schließe zuerst das Ersetzen deines Schlüssels ab und speichere den neuen. erstelle dann bei deinem Speicheranbieter neue Zugangsdaten, gib sie hier über "Ziel ändern" ein und lösche die alten dort sofort.

journal.window.backup.copy.management.rotate.confirm.leak.title = falls jemand anderes deinen alten Schlüssel haben könnte, reicht das Ersetzen möglicherweise nicht aus

journal.window.backup.copy.management.rotate.confirm.leak.wait = schließe das zuerst ab. sobald das erledigt ist, kannst du hier nachlesen, wie du jemanden von deinem Speicher fernhältst.

journal.window.backup.copy.management.rotate.failed.left = dein Wiederherstellungsschlüssel wurde nicht ersetzt, weil sich die Einrichtung deiner Sicherung geändert hat oder nicht geprüft werden konnte. wähle erneut "Wiederherstellungsschlüssel ersetzen" und lies zuerst, was dort steht. falls das wieder passiert, hol dir Hilfe.

journal.window.backup.copy.management.rotate.left.at = ein Schlüsselwechsel wurde in deinem früheren Speicher, "{ $where }", nicht abgeschlossen.

journal.window.backup.copy.management.rotate.left.body = du kannst deinen Schlüssel hier ersetzen. falls deine frühere Sicherung noch existiert, gibt dein Journal sie dann auf: es kann diese Sicherung nicht mehr nutzen, dein neuer Schlüssel öffnet sie nicht, und jemand mit einem alten Schlüssel könnte es noch. falls du sie vielleicht noch brauchst, hol dir zuerst Hilfe.

journal.window.backup.copy.management.rotate.left.earlier = ein Schlüsselwechsel wurde in deinem früheren Speicher nicht abgeschlossen.

journal.window.backup.copy.management.rotate.left.hosted = ein Schlüsselwechsel wurde in deiner früheren, von sol pbc betriebenen verschlüsselten Sicherung nicht abgeschlossen.

journal.window.backup.copy.management.rotate.left.refused = dein Journal kann nicht in diesen Speicher sichern, daher wurde nichts gespeichert. möglicherweise liegt dort eine Sicherung, die einen früheren Wiederherstellungsschlüssel braucht, oder der Speicher konnte nicht geprüft werden. versuch es noch einmal oder wähle einen anderen Bucket oder Ordner. falls das nicht klappt, hol dir Hilfe.

journal.window.backup.copy.management.rotate.left.refused.enable = dein Journal kann nicht in diesen Speicher sichern. dort liegt eine Sicherung, die dein Journal aufgegeben hat, als du deinen Wiederherstellungsschlüssel ersetzt hast. wähle einen anderen Bucket oder Ordner.

journal.window.backup.copy.management.rotate.left.refused.hosted = dein Journal kann nicht zu deiner früheren, von sol pbc betriebenen verschlüsselten Sicherung zurückkehren, oder sie konnte nicht geprüft werden. versuch es noch einmal, und falls das nicht klappt, hol dir Hilfe.
