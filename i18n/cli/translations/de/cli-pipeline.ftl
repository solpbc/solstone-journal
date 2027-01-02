journal.cli.backup.config.canonical.recovery.characters = kanonischer Wiederherstellungsschlüssel enthält ungültige { $Crockford }-Zeichen

journal.cli.backup.config.canonical.recovery.length = kanonischer Wiederherstellungsschlüssel muss genau 64 Zeichen lang sein

journal.cli.backup.config.entropy = Sicherungsschlüssel konnte nicht erzeugt werden.

journal.cli.backup.config.hosted.delete = die gespeicherten Angaben zu deiner verschlüsselten Sicherung konnten nicht gelöscht werden.

journal.cli.backup.config.hosted.read = die gespeicherten Angaben zu deiner verschlüsselten Sicherung konnten nicht gelesen werden.

journal.cli.backup.config.hosted.write = die Angaben zu deiner verschlüsselten Sicherung konnten nicht gespeichert werden.

journal.cli.backup.config.invalid.destination.shape = Sicherungsziel muss ein { $JSON }-Objekt sein

journal.cli.backup.config.invalid.mode = Sicherungsmodus muss { $byo } oder { $operated } sein

journal.cli.backup.config.invalid.offload.bytes = Byte-Werte der Sicherungsauslagerung müssen positive ganze Zahlen oder null sein

journal.cli.backup.config.invalid.offload.enabled = bei der Sicherungsauslagerung muss enabled ein boolescher Wert sein

journal.cli.backup.config.invalid.offload.shape = Sicherungsauslagerung muss { $enabled }, { $budget_bytes }, { $floor_bytes } enthalten

journal.cli.backup.config.invalid.offload.status = Status der Sicherungsauslagerung muss { $ok_value }, { $skipped_value }, { $stalled_value } oder { $error_value } sein

journal.cli.backup.config.invalid.restore.counters = Zähler der Sicherungswiederherstellung müssen nichtnegative ganze Zahlen sein

journal.cli.backup.config.invalid.restore.scope = Umfang der Sicherungswiederherstellung muss { $day_value }, { $all_value } oder { $journal_value } sein

journal.cli.backup.config.invalid.restore.status = Status der Sicherungswiederherstellung muss { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value } oder { $error_value } sein

journal.cli.backup.config.invalid.retention.shape = Aufbewahrung der Sicherung muss { $hourly }, { $daily }, { $weekly }, { $monthly } enthalten

journal.cli.backup.config.invalid.retention.value = Aufbewahrungswerte der Sicherung müssen nichtnegative ganze Zahlen sein

journal.cli.backup.config.invalid.verification.status = Prüfstatus der Sicherung muss { $ok_value }, { $skipped_value } oder { $error_value } sein

journal.cli.backup.config.lock.timeout = Sperre für { $path } konnte nicht innerhalb von { $seconds } s erlangt werden

journal.cli.backup.config.missing.credential = fehlende Sicherungszugangsdaten: { $key }

journal.cli.backup.config.recovery.parse = Wiederherstellungsschlüssel muss nach dem Bereinigen genau 64 { $Crockford }-Zeichen enthalten

journal.cli.backup.config.stored.keys = Sicherungsschlüssel müssen Zeichenketten sein, wenn sie vorhanden sind

journal.cli.backup.config.teardown.recovery.corrupt = der Datensatz zum Ausschalten und Löschen deiner Sicherung ist beschädigt oder ungültig.

journal.cli.backup.config.teardown.recovery.delete = der Datensatz zum Ausschalten und Löschen deiner Sicherung konnte nicht gelöscht werden.

journal.cli.backup.config.teardown.recovery.read = der Datensatz zum Ausschalten und Löschen deiner Sicherung konnte nicht gelesen werden.

journal.cli.backup.config.teardown.recovery.write = der Datensatz zum Ausschalten und Löschen deiner Sicherung konnte nicht gespeichert werden.

journal.cli.backup.config.unsupported.backend = nicht unterstütztes Sicherungs-Backend

journal.cli.backup.destination.backend.prefix = Das Repository muss mit { $backend }: beginnen (zum Beispiel { $example }).

journal.cli.backup.destination.hosted = { $company } betreibt deinen Sicherungsspeicher, hier gibt es also kein Ziel zum Ändern. verwalte ihn im Diensteportal.

journal.cli.backup.destination.refused.auth.failed = das Ziel hat die Zugangsdaten abgelehnt. nichts wurde gespeichert.

journal.cli.backup.destination.refused.bucket.not.found = diese Zugangsdaten können keinen Bucket mit diesem Namen öffnen. prüfe den Bucket-Namen im Repository. nichts wurde gespeichert.

journal.cli.backup.destination.refused.locked = die Sicherung dort ist in Benutzung. versuch es gleich noch einmal. nichts wurde gespeichert.

journal.cli.backup.destination.refused.other = das Ziel konnte nicht geöffnet werden. prüfe das Repository und die Zugangsdaten, dann versuch es noch einmal. nichts wurde gespeichert.

journal.cli.backup.destination.refused.repo.missing = mit diesen Zugangsdaten wurde dort keine Sicherung gefunden. nichts wurde gespeichert.

journal.cli.backup.destination.refused.repository.key.refused = es gibt dort bereits eine Sicherung, die dein Wiederherstellungsschlüssel nicht öffnen kann. wähle ein anderes Ziel. nichts wurde gespeichert.

journal.cli.backup.destination.refused.timeout = das Ziel hat nicht rechtzeitig geantwortet. prüfe das Repository und die Zugangsdaten, dann versuch es noch einmal. nichts wurde gespeichert.

journal.cli.backup.destination.setup.failed = eine Sicherung konnte dort nicht eingerichtet werden ({ $reason }). nichts wurde gespeichert.

journal.cli.backup.destination.switch.confirm = zum Wechseln führ es erneut mit { $confirm_new_repository_flag } aus.

journal.cli.backup.destination.switch.lead = das ist ein anderes Repository. deine bestehende Sicherung bleibt dort unverändert. dein Journal sichert nicht mehr dorthin und stellt daraus nichts wieder her.

journal.cli.backup.enable.complete = Sicherung aktiviert.

journal.cli.backup.enable.complete.key = Sicherung aktiviert. Dein Wiederherstellungsschlüssel:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = Dein Wiederherstellungsschlüssel (schreib ihn auf: nur damit kannst du wiederherstellen):{ $line_break }{ $key_grid }{ $line_break }Bestätige per Pipe mit dem Schlüssel: { $command_enable }

journal.cli.backup.enable.destination.required = Lege zuerst ein Ziel fest: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = Wiederherstellungsschlüssel stimmte nicht überein.

journal.cli.backup.enable.repository.missing = Repository nicht gefunden; initialisiere es vorher oder setze { $recovery_setting } in der Konfiguration.

journal.cli.backup.error = Fehler: { $message }

journal.cli.backup.help.destination = Verwendung: { $syntax }

journal.cli.backup.help.offload = Verwendung: { $syntax }

journal.cli.backup.help.recovery.key = Verwendung: { $syntax }

journal.cli.backup.help.root = Verwendung: { $syntax }

journal.cli.backup.hosted.field = { $name } fehlt.

journal.cli.backup.init.code = Initialisierung des Repositorys fehlgeschlagen ({ $code_field }{ $returncode }).

journal.cli.backup.init.failed = Initialisierung des Repositorys fehlgeschlagen.

journal.cli.backup.init.retained = Initialisierung des Repositorys fehlgeschlagen. prüfe den gespeicherten Status des Vorgangs.

journal.cli.backup.input.io = { $stdin_stream }: I/O-Fehler.

journal.cli.backup.input.json = ungültiges { $json_format } auf { $stdin_stream }: { $error }

journal.cli.backup.input.limit = { $stdin_stream }-Anfrage überschreitet das { $json_format }-Eingabelimit.

journal.cli.backup.input.object = { $json_format }-Objekt auf { $stdin_stream } erwartet.

journal.cli.backup.offload.media.byte.overflow = Überlauf der Medienbyte-Summe

journal.cli.backup.offload.media.file.overflow = Überlauf der Mediendatei-Summe

journal.cli.backup.offload.preview.held = die schreibgeschützte Auslagerungsvorschau ist nicht verfügbar. keine Auslagerung gestartet.

journal.cli.backup.offload.restore.day.invalid = Ungültiger Tag.

journal.cli.backup.offload.restore.day.or.all = Verwende entweder einen Tag oder { $all_flag }, nicht beides.

journal.cli.backup.offload.restore.day.required = Gib einen Tag oder { $all_flag } an.

journal.cli.backup.offload.restore.heading = ausgelagerte Dateien wiederherstellen:

journal.cli.backup.offload.restore.reason.archive.unbound = dein Journal kann nicht erkennen, in welcher Sicherung manche Dateien liegen, daher wurden sie nicht wiederhergestellt

journal.cli.backup.offload.restore.reason.backup.not.ready = deine Sicherung ist nicht eingerichtet, die ausgelagerten Dateien können also nicht zurückgeholt werden

journal.cli.backup.offload.restore.reason.destination.admission.failed = dein Journal konnte deine Sicherung nicht öffnen

journal.cli.backup.offload.restore.reason.failed = die Wiederherstellung hat gestoppt, bevor sie fertig war

journal.cli.backup.offload.restore.reason.insufficient.free.space = auf diesem Computer ist nicht genug freier Speicherplatz, um die Dateien zurückzuholen

journal.cli.backup.offload.restore.reason.ledger.degraded = ein Teil des Datensatzes zum Inhalt deiner Sicherung konnte nicht gelesen werden, daher kann dein Journal nicht erkennen, was wiederhergestellt werden soll

journal.cli.backup.offload.restore.reason.legacy.read.failed = die Sicherungskopie von Medien, die eine frühere Version deines Journals ausgelagert hat, konnte nicht gelesen werden und wurde deshalb nicht wiederhergestellt

journal.cli.backup.offload.restore.reason.legacy.review.held = Medien, die eine frühere Version deines Journals ausgelagert hatte, konnten nicht mit deiner Sicherung abgeglichen werden. sie wurden deshalb nicht wiederhergestellt

journal.cli.backup.offload.restore.reason.legacy.verification.failed = die Sicherungskopie von Medien, die eine frühere Version deines Journals ausgelagert hat, stimmte nicht mit ihrem Datensatz überein und wurde deshalb nicht wiederhergestellt

journal.cli.backup.offload.restore.reason.locked = dein Journal oder deine Sicherung war beschäftigt, daher hat die Wiederherstellung gestoppt. versuch es in ein paar Minuten noch einmal, und falls es erneut passiert, hol dir Hilfe

journal.cli.backup.offload.restore.reason.missing.file.after.restore = eine Datei, die mit der Wiederherstellung hätte zurückkommen sollen, fehlt

journal.cli.backup.offload.restore.reason.nothing.to.restore = es gab nichts Ausgelagertes zum Wiederherstellen

journal.cli.backup.offload.restore.reason.rclone.unavailable = das Programm { $rclone_program } ist nicht verfügbar

journal.cli.backup.offload.restore.reason.repo.missing = dein Journal konnte deine Sicherung am Ziel nicht finden

journal.cli.backup.offload.restore.reason.restic.unavailable = das Sicherungsprogramm { $restic_program } ist nicht verfügbar

journal.cli.backup.offload.restore.reason.restore.conflict = eine andere Datei liegt bereits dort, wo mindestens eine dieser Dateien hingehört, also wurde die bereits vorhandene Datei behalten und die Sicherungskopie nicht wiederhergestellt

journal.cli.backup.offload.restore.reason.restore.held = dein Journal konnte mit der Wiederherstellung nicht fortfahren

journal.cli.backup.offload.restore.reason.restore.not.published = mindestens eine Datei konnte diesmal nicht in dein Journal zurückgebracht werden, und an ihre Stelle kam nichts, also versuch es später noch einmal

journal.cli.backup.offload.restore.reason.segment.identity = dein Journal konnte manche Dateien keiner seiner Aufnahmen zuordnen, daher wurden sie nicht wiederhergestellt

journal.cli.backup.offload.restore.reason.segment.missing = die Aufnahme, zu der manche Dateien gehören, ist nicht mehr in deinem Journal, daher wurden sie nicht wiederhergestellt

journal.cli.backup.offload.restore.reason.stream.marker.failed = die Dateien wurden wiederhergestellt, aber die anschließende Aktualisierung der Datensätze des Journals ist nicht gelungen

journal.cli.backup.offload.restore.reason.timeout = deine Sicherung hat zu lange nicht geantwortet, daher hat die Wiederherstellung gestoppt

journal.cli.backup.offload.restore.reason.unknown.code = ohne Grund aufgehört ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = eine wiederhergestellte Datei entspricht nicht dem erwarteten Stand und ist möglicherweise beschädigt

journal.cli.backup.offload.restore.unfinished = die Wiederherstellung wurde nicht sauber abgeschlossen, also versuch es später noch einmal.

journal.cli.backup.offload.status.heading = Sicherungsauslagerung:

journal.cli.backup.offload.status.invalid = ungültiger Auslagerungsstatus.

journal.cli.backup.offload.status.overflow = Überlauf der Medienstatus-Summe

journal.cli.backup.offload.use.installed = führ `{ $command_offload_run }` mit dem installierten Befehl { $program } aus.

journal.cli.backup.output.json = Ausgabe in { $json_format } konnte nicht erzeugt werden.

journal.cli.backup.pause.already = Sicherung ist bereits pausiert.

journal.cli.backup.pause.complete = Sicherung pausiert. führ `{ $command_resume }` aus, um sie wieder zu starten.

journal.cli.backup.pause.off = Sicherung ist aus, es gibt also nichts zu pausieren.

journal.cli.backup.payload.backend = Backend fehlt.

journal.cli.backup.payload.credential = Zugangsdaten fehlen: { $key }.

journal.cli.backup.payload.credentials = Zugangsdaten fehlen.

journal.cli.backup.payload.recovery.key = { $key_field } fehlt.

journal.cli.backup.payload.repository = Repository fehlt.

journal.cli.backup.payload.unsupported = Nicht unterstützter Speichertyp.

journal.cli.backup.prune.complete = Ausdünnen gemäß Aufbewahrungsregeln abgeschlossen.

journal.cli.backup.prune.detail.failure.rclone.unavailable = Ausdünnen ist nicht gelungen: das Programm { $rclone_program } ist nicht verfügbar. { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = Ausdünnen ist nicht gelungen: das Sicherungsprogramm { $restic_program } ist nicht verfügbar. { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = Ausdünnen ist nicht gelungen: das Ziel hat die Berechtigung für diesen Schreibvorgang verweigert.

journal.cli.backup.prune.failure.auth.failed = Ausdünnen fehlgeschlagen: der Sicherungsschlüssel konnte das Ziel nicht öffnen.

journal.cli.backup.prune.failure.binding.invalid = Ausdünnen fehlgeschlagen: Verknüpfung deines Journals mit der verschlüsselten Sicherung abgelehnt.

journal.cli.backup.prune.failure.binding.superseded = Ausdünnen fehlgeschlagen: eine andere Kopie deines Journals hat die verschlüsselte Sicherung übernommen.

journal.cli.backup.prune.failure.broker.error = Ausdünnen ist nicht gelungen: der Sicherungsdienst, den { $company } betreibt, konnte die Anfrage nicht abschließen.

journal.cli.backup.prune.failure.broker.unreachable = Ausdünnen ist nicht gelungen: der Sicherungsdienst, den { $company } betreibt, konnte nicht erreicht werden.

journal.cli.backup.prune.failure.bucket.not.found = Ausdünnen ist nicht gelungen: deine Zugangsdaten können den Bucket nicht öffnen, den das Repository nennt.

journal.cli.backup.prune.failure.failed = Ausdünnen fehlgeschlagen: es hat mit einem Fehler gestoppt.

journal.cli.backup.prune.failure.journal.path.unresolved = Ausdünnen ist nicht gelungen: dein Journal konnte nicht gefunden werden.

journal.cli.backup.prune.failure.locked = Ausdünnen ist nicht gelungen: die Sicherung am Ziel ist gesperrt, meist durch einen Lauf, der noch läuft, oder einen, der unterbrochen wurde.

journal.cli.backup.prune.failure.rclone.unavailable = Ausdünnen ist nicht gelungen: das Programm { $rclone_program } ist nicht verfügbar.

journal.cli.backup.prune.failure.repo.exists = Ausdünnen ist nicht gelungen: es gibt dort bereits eine Sicherung.

journal.cli.backup.prune.failure.repo.missing = Ausdünnen fehlgeschlagen: dein Sicherungsziel konnte nicht gefunden werden.

journal.cli.backup.prune.failure.repository.unsupported = Ausdünnen fehlgeschlagen: das Repository in deinen Sicherungseinstellungen beginnt nicht mit dem passenden Speichertyp-Präfix ({ $s3_backend } oder { $b2_backend }).

journal.cli.backup.prune.failure.restic.unavailable = Ausdünnen ist nicht gelungen: das Sicherungsprogramm { $restic_program } ist nicht verfügbar.

journal.cli.backup.prune.failure.timeout = Ausdünnen ist nicht gelungen: der Vorgang dauerte zu lange und wurde beendet.

journal.cli.backup.prune.failure.unknown.code = Ausdünnen ist nicht gelungen: ohne Grund aufgehört ({ $code }).

journal.cli.backup.prune.failure.unreachable = Ausdünnen ist nicht gelungen: das Ziel konnte nicht erreicht werden.

journal.cli.backup.prune.skipped = Ausdünnen übersprungen (nicht aktiviert oder nicht konfiguriert).

journal.cli.backup.recovery.key.missing = Kein Wiederherstellungsschlüssel ist festgelegt.

journal.cli.backup.restore.already.set.up = Wiederherstellung nicht gestartet: dein Journal ist schon eingerichtet und kann nicht überschrieben werden. nutze die Sicherung über "Wiederherstellen" beim Einrichten eines neuen Journals.

journal.cli.backup.restore.complete = Wiederherstellung abgeschlossen: { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }.

journal.cli.backup.restore.degraded.integrity.failed = Wiederherstellung mit einem Problem beendet: { $counters }. die Sicherung hat die Integritätsprüfung nicht bestanden und ist möglicherweise beschädigt. dein Journal wurde nicht auf diese Sicherung umgestellt ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.integrity.unverified = Wiederherstellung mit einem Problem beendet: { $counters }; die Integritätsprüfung danach konnte nicht bestätigen, dass die Sicherung unversehrt ist, daher wurde dein Journal nicht auf diese Sicherung umgestellt ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.other = Wiederherstellung mit einem Problem beendet: { $counters }. die Wiederherstellung wurde abgeschlossen, ist aber nur eingeschränkt belegt ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.restore.summary.missing = Wiederherstellung mit einem Problem abgeschlossen: { $counters }; die Zusammenfassung der Wiederherstellung hat gefehlt oder war fehlerhaft ({ $reason_field }{ $code }).

journal.cli.backup.restore.failed.counters = Wiederherstellung ist nicht gelungen: { $counters }.

journal.cli.backup.restore.failure.body.rebuild.failed = Wiederherstellung ist nicht gelungen: dein Journal konnte nicht aus den wiederhergestellten Dateien neu aufgebaut werden; { $counters }.

journal.cli.backup.restore.failure.destination.admission.failed = Wiederherstellung ist nicht gelungen: das Sicherungsziel konnte nicht erreicht werden; { $counters }.

journal.cli.backup.restore.failure.destination.invalid = Wiederherstellung ist nicht gelungen: das Sicherungsziel ist nicht gültig; { $counters }.

journal.cli.backup.restore.failure.destination.publish.failed = Wiederherstellung ist nicht gelungen: das wiederhergestellte Journal konnte nicht an seinem Ziel gespeichert werden; { $counters }.

journal.cli.backup.restore.failure.full.scan.failed = Wiederherstellung ist nicht gelungen: ein vollständiger Scan des wiederhergestellten Journals ist nicht gelungen; { $counters }.

journal.cli.backup.restore.failure.insufficient.free.space = Wiederherstellung ist nicht gelungen: es gibt nicht genug freien Speicherplatz für diese Wiederherstellung, es hat sich also nichts geändert; { $counters }.

journal.cli.backup.restore.failure.integrity.check.io.failed = Wiederherstellung ist nicht gelungen: die wiederhergestellten Dateien konnten nicht geprüft werden; { $counters }.

journal.cli.backup.restore.failure.integrity.failed = Wiederherstellung fehlgeschlagen: die Sicherung hat die Integritätsprüfung nicht bestanden und ist möglicherweise beschädigt. dein Journal wurde nicht auf diese Sicherung umgestellt; { $counters }.

journal.cli.backup.restore.failure.integrity.unverified = Wiederherstellung fehlgeschlagen: die Integritätsprüfung danach konnte nicht bestätigen, dass die Sicherung unversehrt ist, daher ist dein Journal noch nicht einsatzbereit; { $counters }. führe dieselbe Wiederherstellung erneut aus oder starte stattdessen ein neues Journal.

journal.cli.backup.restore.failure.invalid.key = Wiederherstellung ist nicht gelungen: der eingegebene Wiederherstellungsschlüssel stimmt nicht mit dieser Sicherung überein; { $counters }.

journal.cli.backup.restore.failure.journal.already.set.up = Wiederherstellung fehlgeschlagen: dein Journal ist schon eingerichtet und kann nicht überschrieben werden. nutze die Sicherung über "Wiederherstellen" beim Einrichten eines neuen Journals; { $counters }.

journal.cli.backup.restore.failure.journal.snapshot.not.found = Wiederherstellung ist nicht gelungen: es wurde keine Sicherung deines Journals gefunden; { $counters }.

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = Wiederherstellung ist nicht gelungen: die Wiederherstellungsbestätigung konnte nicht gespeichert werden; { $counters }.

journal.cli.backup.restore.failure.recovery.key.publish.failed = Wiederherstellung ist nicht gelungen: der Wiederherstellungsschlüssel konnte nicht gespeichert werden; { $counters }.

journal.cli.backup.restore.failure.restic.unavailable = Wiederherstellung ist nicht gelungen: das Sicherungsprogramm { $restic_program } ist nicht verfügbar; { $counters }.

journal.cli.backup.restore.failure.restore.failed = Wiederherstellung ist nicht gelungen: die Wiederherstellung wurde nicht abgeschlossen; { $counters }.

journal.cli.backup.restore.failure.restore.io.failed = Wiederherstellung ist nicht gelungen: Dateien konnten während der Wiederherstellung nicht geschrieben werden; { $counters }.

journal.cli.backup.restore.failure.restore.record.failed = Wiederherstellung ist nicht gelungen: das Ergebnis der Wiederherstellung konnte nicht festgehalten werden; { $counters }.

journal.cli.backup.restore.failure.restore.summary.missing = Wiederherstellung ist nicht gelungen: die Wiederherstellung wurde abgeschlossen, aber ihre Zusammenfassung fehlt; { $counters }.

journal.cli.backup.restore.failure.snapshot.catalog.invalid = Wiederherstellung ist nicht gelungen: die Liste der Sicherungen ist ungültig; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.failed = Wiederherstellung ist nicht gelungen: die Liste der Sicherungen konnte nicht abgerufen werden; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.io.failed = Wiederherstellung ist nicht gelungen: die Liste der Sicherungen konnte nicht gelesen werden; { $counters }.

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = Wiederherstellung ist nicht gelungen: mehr als eine Sicherung hat gepasst und keine konnte automatisch gewählt werden; { $counters }.

journal.cli.backup.restore.failure.unknown.code = Wiederherstellung ist nicht gelungen: ohne Grund aufgehört ({ $code }); { $counters }.

journal.cli.backup.restore.hosted.choose.ambiguous = Abbild '{ $snapshot }' passte zu mehr als einer Sicherung und kann nicht zur Wiederherstellung gewählt werden.

journal.cli.backup.restore.hosted.choose.cancelled = Wiederherstellung vor der Auswahl einer Sicherung abgebrochen.

journal.cli.backup.restore.hosted.choose.empty = für diese Wiederherstellung wurden keine Sicherungen gefunden.

journal.cli.backup.restore.hosted.choose.heading = verfügbare Sicherungen:

journal.cli.backup.restore.hosted.choose.invalid = gib eine Nummer aus der Liste, eine Abbild-ID oder { $quit } zum Abbrechen ein.

journal.cli.backup.restore.hosted.choose.missing = keine passende Sicherung für Abbild '{ $snapshot }' gefunden.

journal.cli.backup.restore.hosted.choose.noninteractive = mehrere Sicherungen sind verfügbar. führe den Befehl erneut mit { $flag } aus, um eine zu wählen.

journal.cli.backup.restore.hosted.choose.prompt = Sicherungsnummer oder Abbild-ID eingeben (oder { $quit } zum Abbrechen):

journal.cli.backup.restore.hosted.done = Wiederherstellung abgeschlossen.

journal.cli.backup.restore.hosted.done.snapshot = Sicherung { $snapshot } wiederhergestellt.

journal.cli.backup.restore.hosted.error.capability = dein Journal konnte die Wiederherstellungssitzung nicht starten.

journal.cli.backup.restore.hosted.error.degraded = die Wiederherstellung wurde mit einem Problem beendet und erfordert Aufmerksamkeit.

journal.cli.backup.restore.hosted.error.failed = Wiederherstellung fehlgeschlagen.

journal.cli.backup.restore.hosted.error.operation.missing = die Wiederherstellung hat vor dem Abschluss keinen Status mehr gemeldet.

journal.cli.backup.restore.hosted.error.portal.url = dein Journal hat eine unsichere oder fehlende Bestätigungsadresse zurückgegeben.

journal.cli.backup.restore.hosted.error.recovery.mismatch = das angeforderte Abbild oder der angeforderte Teilbaum stimmt nicht mit der ausstehenden Wiederherstellung überein ({ $snapshot }, { $subtree }).

journal.cli.backup.restore.hosted.error.recovery.not.hosted = dein Journal ist bei der Wiederherstellung aus deinem eigenen Speicher pausiert, nicht aus einer von { $company } betriebenen verschlüsselten Sicherung. führe stattdessen { $cmd } aus.

journal.cli.backup.restore.hosted.error.recovery.state = dein Journal ist in der Wiederherstellung pausiert ({ $state }) und kann die Wiederherstellung einer von { $company } betriebenen verschlüsselten Sicherung gerade nicht starten. führe { $cmd } aus, um den Status zu prüfen.

journal.cli.backup.restore.hosted.error.refused = Wiederherstellung wurde abgelehnt.

journal.cli.backup.restore.hosted.error.subscription = die verschlüsselte Sicherung ist noch nicht eingeschaltet. schließe das Einschalten im Diensteportal ab und versuche die Wiederherstellung dann erneut.

journal.cli.backup.restore.hosted.error.timeout = Zeitüberschreitung beim Warten auf die Bestätigung der Wiederherstellung.

journal.cli.backup.restore.hosted.help = Verwendung: { $cmd }{ $line_break }{ $line_break }stelle eine von { $company } betriebene verschlüsselte Sicherung während der Ersteinrichtung oder einer pausierten Wiederherstellung dieser Sicherung über die lokale Verbindung des laufenden Journals wieder her.{ $line_break }{ $line_break }Optionen:{ $line_break }  { $flag_file }  Wiederherstellungsschlüssel aus einer Datei lesen{ $line_break }  { $flag_stdin }        Wiederherstellungsschlüssel aus der Standardeingabe lesen{ $line_break }  { $flag_snap }           Abbild-ID zum Wiederherstellen (oder Prüfen bei der Wiederherstellung){ $line_break }  { $flag_sub }       erwarteten Teilbaum prüfen{ $line_break }  { $flag_wait }       Sekunden für die Bestätigung im Diensteportal warten (Standard: 900){ $line_break }  { $flag_poll }      Sekunden zwischen Statusprüfungen (Standard: 2){ $line_break }  { $flag_no_qr }                     keinen Terminal-QR-Code ausgeben{ $line_break }  { $flag_ascii }                  Terminal-QR-Code in einfachem ASCII zeichnen{ $line_break }  { $flag_json }                      ein JSON-Ergebnis ausgeben (Bestätigungslink geht nach stderr)

journal.cli.backup.restore.hosted.portal = bestätige die Wiederherstellung im Diensteportal (in einem beliebigen Browser): { $url }

journal.cli.backup.restore.hosted.prompt.key = Wiederherstellungsschlüssel:

journal.cli.backup.restore.hosted.usage.missing.value = Wert für { $flag } fehlt.

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } muss eine positive ganze Zahl in Sekunden sein.

journal.cli.backup.restore.hosted.usage.unknown = unbekannte Option oder unbekanntes Argument für { $cmd }: { $arg }

journal.cli.backup.restore.hosted.waiting = wird auf die Bestätigung im Diensteportal gewartet…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: dein Journal konnte nicht aus den wiederhergestellten Dateien neu aufgebaut werden.

journal.cli.backup.restore.recording.failure.destination.admission.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: das Sicherungsziel konnte nicht erreicht werden.

journal.cli.backup.restore.recording.failure.destination.invalid = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: das Sicherungsziel ist nicht gültig.

journal.cli.backup.restore.recording.failure.destination.publish.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: das wiederhergestellte Journal konnte nicht an seinem Ziel gespeichert werden.

journal.cli.backup.restore.recording.failure.full.scan.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: ein vollständiger Scan des wiederhergestellten Journals ist nicht gelungen.

journal.cli.backup.restore.recording.failure.insufficient.free.space = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: es gibt nicht genug freien Speicherplatz für diese Wiederherstellung, es hat sich also nichts geändert.

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: die wiederhergestellten Dateien konnten nicht geprüft werden.

journal.cli.backup.restore.recording.failure.integrity.failed = Auch das Ergebnis ließ sich nicht festhalten: die Sicherung hat die Integritätsprüfung nicht bestanden und ist möglicherweise beschädigt. dein Journal wurde nicht auf diese Sicherung umgestellt.

journal.cli.backup.restore.recording.failure.integrity.unverified = Festhalten des Ergebnisses ist ebenfalls fehlgeschlagen: die Integritätsprüfung danach konnte nicht bestätigen, dass die Sicherung unversehrt ist, daher ist dein Journal noch nicht einsatzbereit.

journal.cli.backup.restore.recording.failure.invalid.key = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: der eingegebene Wiederherstellungsschlüssel stimmt nicht mit dieser Sicherung überein.

journal.cli.backup.restore.recording.failure.journal.already.set.up = Auch das Ergebnis wurde nicht gespeichert: dein Journal ist schon eingerichtet und kann nicht überschrieben werden. nutze die Sicherung über "Wiederherstellen" beim Einrichten eines neuen Journals.

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: es wurde keine Sicherung deines Journals gefunden.

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: die Wiederherstellungsbestätigung konnte nicht gespeichert werden.

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: der Wiederherstellungsschlüssel konnte nicht gespeichert werden.

journal.cli.backup.restore.recording.failure.restic.unavailable = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: das Sicherungsprogramm { $restic_program } ist nicht verfügbar.

journal.cli.backup.restore.recording.failure.restore.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: die Wiederherstellung wurde nicht abgeschlossen.

journal.cli.backup.restore.recording.failure.restore.io.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: Dateien konnten während der Wiederherstellung nicht geschrieben werden.

journal.cli.backup.restore.recording.failure.restore.record.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: das Ergebnis der Wiederherstellung konnte nicht festgehalten werden.

journal.cli.backup.restore.recording.failure.restore.summary.missing = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: die Wiederherstellung wurde abgeschlossen, aber ihre Zusammenfassung fehlt.

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: die Liste der Sicherungen ist ungültig.

journal.cli.backup.restore.recording.failure.snapshot.list.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: die Liste der Sicherungen konnte nicht abgerufen werden.

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: die Liste der Sicherungen konnte nicht gelesen werden.

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: mehr als eine Sicherung hat gepasst und keine konnte automatisch gewählt werden.

journal.cli.backup.restore.recording.failure.unknown.code = Festhalten des Ergebnisses ist ebenfalls nicht gelungen: ohne Grund aufgehört ({ $code }).

journal.cli.backup.restore.unrecorded = Wiederherstellung abgeschlossen, aber das Festhalten des Ergebnisses ist nicht gelungen: { $counters } ({ $reason_field }{ $restore_record }).

journal.cli.backup.resume.complete = Sicherung fortgesetzt. die nächste Sicherung läuft nach ihrem üblichen Zeitplan.

journal.cli.backup.resume.not.paused = Sicherung ist nicht pausiert.

journal.cli.backup.rotation.failed = Wiederherstellungsschlüssel konnte nicht ersetzt werden.

journal.cli.backup.rotation.failure.access = Auswechslung ist nicht gelungen: das Ziel hat die Berechtigung für diesen Schreibvorgang verweigert.

journal.cli.backup.rotation.failure.auth.failed = Auswechslung fehlgeschlagen: der Sicherungsschlüssel konnte das Ziel nicht öffnen.

journal.cli.backup.rotation.failure.binding.invalid = Auswechslung fehlgeschlagen: Verknüpfung deines Journals mit der verschlüsselten Sicherung abgelehnt.

journal.cli.backup.rotation.failure.binding.superseded = Auswechslung fehlgeschlagen: eine andere Kopie deines Journals hat die verschlüsselte Sicherung übernommen.

journal.cli.backup.rotation.failure.broker.error = Auswechslung ist nicht gelungen: der Sicherungsdienst, den { $company } betreibt, konnte die Anfrage nicht abschließen.

journal.cli.backup.rotation.failure.broker.unreachable = Auswechslung ist nicht gelungen: der Sicherungsdienst, den { $company } betreibt, konnte nicht erreicht werden.

journal.cli.backup.rotation.failure.bucket.not.found = Auswechslung fehlgeschlagen: deine Zugangsdaten öffnen den im Repository angegebenen Bucket nicht.

journal.cli.backup.rotation.failure.failed = Auswechslung fehlgeschlagen: sie hat mit einem Fehler gestoppt.

journal.cli.backup.rotation.failure.journal.path.unresolved = Auswechslung ist nicht gelungen: dein Journal konnte nicht gefunden werden.

journal.cli.backup.rotation.failure.locked = Auswechslung ist nicht gelungen: die Sicherung am Ziel ist gesperrt, meist durch einen Lauf, der noch läuft, oder einen, der unterbrochen wurde.

journal.cli.backup.rotation.failure.rclone.unavailable = Auswechslung ist nicht gelungen: das Programm { $rclone_program } ist nicht verfügbar.

journal.cli.backup.rotation.failure.repo.exists = Auswechslung ist nicht gelungen: es gibt dort bereits eine Sicherung.

journal.cli.backup.rotation.failure.repo.missing = Auswechslung fehlgeschlagen: dein Sicherungsziel konnte nicht gefunden werden.

journal.cli.backup.rotation.failure.repository.unsupported = Auswechslung fehlgeschlagen: das Repository in deinen Sicherungseinstellungen beginnt nicht mit dem passenden Speichertyp-Präfix ({ $s3_backend } oder { $b2_backend }).

journal.cli.backup.rotation.failure.restic.unavailable = Auswechslung ist nicht gelungen: das Sicherungsprogramm { $restic_program } ist nicht verfügbar.

journal.cli.backup.rotation.failure.timeout = Auswechslung ist nicht gelungen: der Vorgang dauerte zu lange und wurde beendet.

journal.cli.backup.rotation.failure.unknown.code = Auswechslung ist nicht gelungen: ohne Grund aufgehört ({ $code }).

journal.cli.backup.rotation.failure.unreachable = Auswechslung ist nicht gelungen: das Ziel konnte nicht erreicht werden.

journal.cli.backup.rotation.key = Neuer Wiederherstellungsschlüssel (schreib ihn auf):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.skipped = Auswechslung des Wiederherstellungsschlüssels übersprungen (Sicherung nicht konfiguriert).

journal.cli.backup.run.complete = Sicherung abgeschlossen (Abbild { $snapshot }).

journal.cli.backup.run.failure.access = Sicherung ist nicht gelungen: das Ziel hat die Berechtigung für diesen Schreibvorgang verweigert.

journal.cli.backup.run.failure.auth.failed = Sicherung fehlgeschlagen: der Sicherungsschlüssel konnte das Ziel nicht öffnen.

journal.cli.backup.run.failure.binding.invalid = Sicherung fehlgeschlagen: die Verknüpfung deines Journals mit der verschlüsselten Sicherung wurde abgelehnt.

journal.cli.backup.run.failure.binding.superseded = Sicherung fehlgeschlagen: eine andere Kopie deines Journals hat die verschlüsselte Sicherung übernommen.

journal.cli.backup.run.failure.broker.error = Sicherung ist nicht gelungen: der Sicherungsdienst, den { $company } betreibt, konnte die Anfrage nicht abschließen.

journal.cli.backup.run.failure.broker.unreachable = Sicherung ist nicht gelungen: der Sicherungsdienst, den { $company } betreibt, konnte nicht erreicht werden.

journal.cli.backup.run.failure.bucket.not.found = Sicherung fehlgeschlagen: deine Zugangsdaten öffnen den im Repository angegebenen Bucket nicht.

journal.cli.backup.run.failure.failed = Sicherung fehlgeschlagen: sie hat mit einem Fehler gestoppt.


journal.cli.backup.run.failure.journal.path.unresolved = Sicherung ist nicht gelungen: dein Journal konnte nicht gefunden werden.

journal.cli.backup.run.failure.locked = Sicherung ist nicht gelungen: die Sicherung am Ziel ist gesperrt, meist durch einen Lauf, der noch läuft, oder einen, der unterbrochen wurde.

journal.cli.backup.run.failure.rclone.unavailable = Sicherung ist nicht gelungen: das Programm { $rclone_program } ist nicht verfügbar.

journal.cli.backup.run.failure.repo.exists = Sicherung ist nicht gelungen: es gibt dort bereits eine Sicherung.

journal.cli.backup.run.failure.repo.missing = Sicherung fehlgeschlagen: dein Sicherungsziel konnte nicht gefunden werden.

journal.cli.backup.run.failure.repository.unsupported = Sicherung fehlgeschlagen: das Repository in deinen Sicherungseinstellungen beginnt nicht mit dem passenden Speichertyp-Präfix ({ $s3_backend } oder { $b2_backend }).

journal.cli.backup.run.failure.restic.unavailable = Sicherung ist nicht gelungen: das Sicherungsprogramm { $restic_program } ist nicht verfügbar.

journal.cli.backup.run.failure.timeout = Sicherung ist nicht gelungen: der Vorgang dauerte zu lange und wurde beendet.

journal.cli.backup.run.failure.unknown.code = Sicherung ist nicht gelungen: ohne Grund aufgehört ({ $code }).

journal.cli.backup.run.failure.unreachable = Sicherung ist nicht gelungen: das Ziel konnte nicht erreicht werden.

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
    [one] Sicherung unvollständig (Abbild { $snapshot }). 1 Datei konnte nicht gelesen werden und ist deshalb nicht darin. Führ `{ $command }` erneut aus, sobald das behoben ist.
   *[other] Sicherung unvollständig (Abbild { $snapshot }). { $count } Dateien konnten nicht gelesen werden und sind deshalb nicht darin. Führ `{ $command }` erneut aus, sobald das behoben ist.
}

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
    [one] Sicherung unvollständig (Abbild { $snapshot }). 1 Datei konnte nicht gelesen werden und ist deshalb nicht darin. Die erste: { $reason }. Führ `{ $command }` erneut aus, sobald das behoben ist.
   *[other] Sicherung unvollständig (Abbild { $snapshot }). { $count } Dateien konnten nicht gelesen werden und sind deshalb nicht darin. Die erste: { $reason }. Führ `{ $command }` erneut aus, sobald das behoben ist.
}

journal.cli.backup.run.partial.snapshot.unmeasured = Sicherung unvollständig (Abbild { $snapshot }). einige Dateien konnten nicht gelesen werden und sind deshalb nicht darin. Führ `{ $command_run }` erneut aus, sobald das behoben ist.

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
    [one] Sicherung unvollständig. 1 Datei konnte nicht gelesen werden und ist deshalb nicht darin. Das Abbild ließ sich ebenfalls nicht bestätigen. Führ `{ $command }` erneut aus, sobald das behoben ist.
   *[other] Sicherung unvollständig. { $count } Dateien konnten nicht gelesen werden und sind deshalb nicht darin. Das Abbild ließ sich ebenfalls nicht bestätigen. Führ `{ $command }` erneut aus, sobald das behoben ist.
}

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
    [one] Sicherung unvollständig. 1 Datei konnte nicht gelesen werden und ist deshalb nicht darin. Das Abbild ließ sich ebenfalls nicht bestätigen. Die erste: { $reason }. Führ `{ $command }` erneut aus, sobald das behoben ist.
   *[other] Sicherung unvollständig. { $count } Dateien konnten nicht gelesen werden und sind deshalb nicht darin. Das Abbild ließ sich ebenfalls nicht bestätigen. Die erste: { $reason }. Führ `{ $command }` erneut aus, sobald das behoben ist.
}

journal.cli.backup.run.partial.unconfirmed.unmeasured = Sicherung unvollständig. einige Dateien konnten nicht gelesen werden und sind deshalb nicht darin. das Abbild ließ sich ebenfalls nicht bestätigen. Führ `{ $command_run }` erneut aus, sobald das behoben ist.

journal.cli.backup.run.skipped = Sicherung übersprungen (nicht aktiviert oder nicht konfiguriert).

journal.cli.backup.teardown.backup.only.held = deine Sicherung hält die einzige Kopie mancher deiner Medien, es wurden also keine Sicherungsänderungen vorgenommen. stelle zuerst auf der Sicherungsseite alles wieder her, dann versuch es noch einmal.

journal.cli.backup.teardown.confirm = Ausschalten und Löschen der Sicherung ohne { $yes_flag } verweigert. Dieser Vorgang entfernt alle Abbilder.

journal.cli.backup.teardown.prelaunch.held = das Ausschalten und Löschen deiner Sicherung ist hier nicht verfügbar. es wurden keine Sicherungsänderungen vorgenommen.

journal.cli.backup.usage.destination = { $command }: Fehler: unbekannte Argumente: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: Fehler: die folgenden Argumente sind erforderlich: { $required }

journal.cli.backup.usage.missing.offload = { $command }: Fehler: die folgenden Argumente sind erforderlich: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: Fehler: die folgenden Argumente sind erforderlich: { $required }

journal.cli.backup.usage.missing.root = { $command }: Fehler: die folgenden Argumente sind erforderlich: { $required }

journal.cli.backup.usage.offload = { $command }: Fehler: unbekannte Argumente: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: Fehler: unbekannte Argumente: { $arguments }

journal.cli.backup.usage.root = { $command }: Fehler: unbekannte Argumente: { $arguments }

journal.cli.client.date.short = { $weekday }, { $day }. { $month }

journal.cli.client.date.short.year = { $weekday }, { $day }. { $month } '{ $year }

journal.cli.client.erase.backups.conflict = Fehler: wähle { $from_backups } oder { $skip_backups }, nicht beides.

journal.cli.client.erase.backups.missing = Fehler: die Sicherung ist nicht eingerichtet, also gibt es keine Sicherungen, aus denen es entfernt werden kann.

journal.cli.client.erase.backups.next = Wird als Nächstes aus deinen Sicherungen entfernt.

journal.cli.client.erase.backups.resume = Wird aus deinen Sicherungen entfernt, sobald du die Sicherung fortsetzt.

journal.cli.client.erase.backups.unchecked = Fehler: dein Journal konnte deine Sicherungen gerade nicht prüfen. Versuch es noch einmal oder übergib { $skip_backups }, um es endgültig zu löschen, ohne es aus deinen Sicherungen zu entfernen.

journal.cli.client.error.detail = Fehler: { $detail }

journal.cli.client.error.malformed = die Antwort des Journals konnte nicht gelesen werden.

journal.cli.client.error.not.set.up = dein Journal ist noch nicht eingerichtet. schließe die Ersteinrichtung ab und versuch es dann erneut.

journal.cli.client.error.target.unavailable = das ausgewählte Journal war nicht erreichbar. prüfe, ob es läuft und ob der Socket oder Port zu ihm gehört. um einen TCP-Port auszuwählen, setze { $variable }.

journal.cli.client.error.target.unavailable.v2 = das ausgewählte Journal war nicht erreichbar. stelle sicher, dass dein Journal läuft (führe { $up_cmd } aus, öffne die Journal-App oder prüfe das mit { $doctor_cmd }), oder setze { $variable }, um einen TCP-Port auszuwählen. führe { $mcp_cmd } aus, um einen Coding-Agenten zu verbinden.

journal.cli.client.error.timeout = Das Journal hat nicht rechtzeitig geantwortet.

journal.cli.client.error.unreachable = dein Journal war über { $http } nicht erreichbar.

journal.cli.client.error.unreachable.v2 = dein Journal war über { $http } nicht erreichbar. stelle sicher, dass dein Journal läuft (führe { $up_cmd } aus, öffne die Journal-App oder prüfe das mit { $doctor_cmd }). führe { $mcp_cmd } aus, um einen Coding-Agenten zu verbinden.

journal.cli.client.error.unreadable = Das Journal hat einen unlesbaren Fehler zurückgegeben.

journal.cli.client.lock.acquire = die Sidecar-Sperre konnte nicht erlangt werden: { $error }

journal.cli.client.lock.open = die Sperrdatei kann nicht geöffnet werden: { $error }

journal.cli.client.missing.argument = Fehler: fehlendes Argument { $argument }

journal.cli.client.network.cli.pair.join.hint = kopple dieses Gerät mit:

journal.cli.client.network.cli.pair.local.network.closed = die Kopplung kann nicht gestartet werden. dein Journal ist für Geräte in deinem Netzwerk geschlossen. führ `{ $call_open }` aus, um ein weiteres Gerät über dein Netzwerk zu koppeln, oder schalte dein privates Netzwerk ein, um über das Relay zu koppeln.

journal.cli.client.network.cli.pair.no.lan.address = die Kopplung kann nicht gestartet werden. dein Journal ist noch unter keiner Netzwerkadresse erreichbar. schalte dein privates Netzwerk ein, um von überall zu koppeln, oder verbinde dieses Gerät mit deinem Netzwerk zu Hause.

journal.cli.client.network.clients.empty = Keine autorisierten Clients.

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  zuletzt gesehen { $when }

journal.cli.client.network.device.fingerprint.absent = Kein gekoppeltes Gerät mit Fingerabdruck { $fingerprint }

journal.cli.client.network.device.label.absent = Kein gekoppeltes Gerät mit der Bezeichnung { $label }

journal.cli.client.network.device.label.cleared = Gerätebezeichnung entfernt.

journal.cli.client.network.device.label.set = Gerätebezeichnung gesetzt auf: { $label }

journal.cli.client.network.devices.empty = Noch keine Geräte gekoppelt.

journal.cli.client.network.devices.seen = - { $label } · hinzugefügt { $added } · zuletzt gesehen { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = Gekoppelte Geräte: { $total }

journal.cli.client.network.journal.id = Journal-ID:     { $id }

journal.cli.client.network.label.options = Fehler: gib entweder { $label } oder { $clear } an

journal.cli.client.network.linked.systems.heading = Gekoppelte Systeme:

journal.cli.client.network.listen.state = { $protocol }-Zustand: (frage { $convey } { $path } für den Live-Zustand ab)

journal.cli.client.network.local.network.open = dein Journal ist für Geräte in deinem Netzwerk offen. Geräte im selben Netzwerk können sich direkt mit deinem Journal koppeln.

journal.cli.client.network.local.network.this.pc = dein Journal ist für Geräte in deinem Netzwerk geschlossen. die { $brand }-App auf diesem Computer lässt sich weiterhin koppeln. sobald dein privates Netzwerk eingeschaltet ist, lassen sich Geräte auch über das Relay koppeln.

journal.cli.client.network.local.network.windows.asks = Windows fragt vielleicht, ob journal dein Netzwerk verwenden darf. bei einem Standardkonto muss jemand mit Administratorrechten es erlauben. wenn Windows nicht gefragt hat und ein Gerät dein Journal immer noch nicht erreichen kann, blockiert eine frühere Auswahl in Windows vielleicht journal. jemand mit Administratorrechten kann es in { $security } unter { $firewall } erlauben.

journal.cli.client.network.mark.none = die Identität deines Journals entsteht, wenn seine mark bei der Ersteinrichtung festgelegt wird.

journal.cli.client.network.mark.unavailable = die mark deines Journals: gerade nicht verfügbar

journal.cli.client.network.observer.pause = { $verb } ist noch nicht verfügbar.

journal.cli.client.network.operation = Vorgang: { $phase }

journal.cli.client.network.option.float = Fehler: die Option braucht einen Gleitkommawert.

journal.cli.client.network.pair.complete = Kopplungsanfrage abgeschlossen; das Gerät sollte in `{ $command }` erscheinen.

journal.cli.client.network.pair.device = Gerät: { $device }

journal.cli.client.network.pair.expired = Zeitüberschreitung. Kopplungscode abgelaufen.

journal.cli.client.network.pair.fingerprint = { $ca }-Fingerabdruck: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = mark: { $mark }

journal.cli.client.network.pair.paired = Gekoppelt: { $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent } { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }Fingerabdruck: { $fingerprint }

journal.cli.client.network.pair.wait = Wartet auf ein gekoppeltes System…

journal.cli.client.network.portal.approve = fahr fort, um zuzustimmen → { $url }

journal.cli.client.network.posture.direct = Verbindungsmodus: direkt

journal.cli.client.network.posture.private = Verbindungsmodus: privates Netzwerk

journal.cli.client.network.private.enrolled = registriert: ja

journal.cli.client.network.private.link.needs.subscription = dein privates Netzwerk ist noch nicht eingeschaltet. deine Einwilligung ist gespeichert. schließe die Aktivierung im Diensteportal ab und schalte das Netzwerk hier erneut ein:

journal.cli.client.network.private.link.setting.up = dein privates Netzwerk wird eingerichtet...

journal.cli.client.network.private.link.subscribing = dein privates Netzwerk ist noch nicht eingeschaltet. deine Einwilligung ist gespeichert. schließe die Aktivierung innerhalb einer Stunde im Diensteportal ab. dein Journal erkennt die Änderung automatisch:

journal.cli.client.network.private.state.enabled = Zustand: aktiviert

journal.cli.client.network.private.state.inconsistent = Zustand: Reparatur nötig

journal.cli.client.network.private.state.not.enabled = Zustand: nicht aktiviert

journal.cli.client.network.private.state.other = Zustand: { $state }

journal.cli.client.network.private.state.unknown = Zustand: unbekannt

journal.cli.client.network.private.unenrolled = registriert: nein

journal.cli.client.network.reach.direct = Verbindungsmodus: direkt

journal.cli.client.network.reach.private = Verbindungsmodus: privates Netzwerk

journal.cli.client.network.relay.url = Relay-URL: { $url }

journal.cli.client.network.role.invalid = ungültige Rolle; erwartet wird eine von: { $phone }, { $observer }

journal.cli.client.network.status.enrolled = Registriert:      ja

journal.cli.client.network.status.network.enabled = Privates Netzwerk: aktiviert

journal.cli.client.network.status.network.inconsistent = Privates Netzwerk: Reparatur nötig

journal.cli.client.network.status.network.not.enabled = Privates Netzwerk: nicht aktiviert

journal.cli.client.network.status.network.other = Privates Netzwerk: { $state }

journal.cli.client.network.status.network.unknown = Privates Netzwerk: unbekannt

journal.cli.client.network.status.relay = Relay-URL:     { $url }

journal.cli.client.network.status.relay.absent = Relay-URL:     keine

journal.cli.client.network.status.unenrolled = Registriert:      nein

journal.cli.client.network.time.day = { $quantity ->
    [one] vor { $quantity } Tag
   *[other] vor { $quantity } Tagen
    }

journal.cli.client.network.time.hour = { $quantity ->
    [one] vor { $quantity } Stunde
   *[other] vor { $quantity } Stunden
    }

journal.cli.client.network.time.minute = { $quantity ->
    [one] vor { $quantity } Minute
   *[other] vor { $quantity } Minuten
    }

journal.cli.client.network.time.month = { $quantity ->
    [one] vor { $quantity } Monat
   *[other] vor { $quantity } Monaten
    }

journal.cli.client.network.time.second = { $quantity ->
    [one] vor { $quantity } Sekunde
   *[other] vor { $quantity } Sekunden
    }

journal.cli.client.network.time.week = { $quantity ->
    [one] vor { $quantity } Woche
   *[other] vor { $quantity } Wochen
    }

journal.cli.client.network.timeout.integer = Fehler: die Option { $flag } braucht eine ganze Zahl.

journal.cli.client.network.unpaired = Entkoppelt.

journal.cli.client.option.required = Fehler: die Option { $option } ist erforderlich.

journal.cli.client.option.unknown = Fehler: unbekannte Option { $option }.

journal.cli.client.option.value = Fehler: die Option { $option } braucht ein Argument.

journal.cli.client.port.invalid = { $variable } muss eine ganze Zahl von 1 bis 65535 sein.

journal.cli.client.qr.too.large = der Link ist zu lang für einen Terminal-{ $qr }-Code; kopiere den Link oben.

journal.cli.client.stdin.read = Lesen von { $input } in der nativen { $brand }-Anwendung fehlgeschlagen: { $error }

journal.cli.client.transport.timeout = { $method } { $path } hat das lokale Zeitlimit von { $service } überschritten (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } hat das lokale Zeitlimit von { $service } überschritten (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = '{ $name }' wurde in den Papierkorb verschoben.

journal.cli.client.trash.moved.day = '{ $name }' wurde in den Papierkorb verschoben. Es wird am { $day } endgültig gelöscht, außer es wird wiederhergestellt.

journal.cli.client.trash.moved.failed = '{ $name }' wurde in den Papierkorb verschoben. Es konnte jetzt nicht endgültig gelöscht werden.

journal.cli.client.trash.moved.failed.day = '{ $name }' wurde in den Papierkorb verschoben. Es konnte jetzt nicht endgültig gelöscht werden. Es wird am { $day } endgültig gelöscht, außer es wird wiederhergestellt.

journal.cli.importer.arg.archive.conflict.commands = unbekannte Argumente: widersprüchliche Audio-Archiv-Befehle

journal.cli.importer.arg.archive.conflict.flags = unbekannte Argumente: widersprüchliche Audio-Archiv-Flags

journal.cli.importer.arg.archive.identity.scope = --archive-identity gilt nur mit --audio-archive

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity muss eine SHA-256-Kennung sein

journal.cli.importer.arg.error = solstone journal importer: Fehler: { $detail }

journal.cli.importer.arg.expected.one = Argument { $argument }: ein Wert erwartet

journal.cli.importer.arg.facet.scope = --facet gilt nur beim Importieren einer einzelnen Audio- oder Textdatei oder eines Körper-Imports

journal.cli.importer.arg.invalid.int = Argument { $flag }: ungültiger int-Wert: '{ $value }'

journal.cli.importer.arg.media.required = die folgenden Argumente sind erforderlich: media

journal.cli.importer.arg.offset.limit.scope = unbekannte Argumente: --offset/--limit gelten nur mit --audio-archive-members

journal.cli.importer.arg.resume.scope = unbekannte Argumente: --resume gilt nur mit --audio-archive

journal.cli.importer.arg.source.zone.scope = unbekannte Argumente: --source-zone gilt nur mit --audio-archive

journal.cli.importer.arg.unrecognized = unbekannte Argumente: { $arguments }

journal.cli.importer.arg.usage = Aufruf: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = Archiv { $run_id }: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.changed = das Archiv hat sich nach der Vorschau geändert; zeig die Vorschau erneut an

journal.cli.importer.audio.archive.complete.line2 = { $parts } in { $tiles } gespeichert; noch zu verarbeiten: { $pending }, verarbeitet: { $processed }, nicht verfügbar: { $unavailable }, abgelehnt: { $rejected }

journal.cli.importer.audio.archive.dry.run.resume = nutze --audio-archive-status, um den Status eines angenommenen Laufs zu prüfen

journal.cli.importer.audio.archive.failed = Audio-Archiv ist fehlgeschlagen: { $error }

journal.cli.importer.audio.archive.folder.needs.zone = ein Ordner erfordert --source-zone

journal.cli.importer.audio.archive.left.out.header = ausgelassen:

journal.cli.importer.audio.archive.left.out.inline = ausgelassen: { $counts }

journal.cli.importer.audio.archive.members.failed = Einträge des Audio-Archivs konnten nicht aufgelistet werden: { $error }

journal.cli.importer.audio.archive.members.summary = Audio-Archiv-Einträge: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = Audio-Archiv-Vorschau: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.progress.saved = { $total }, davon { $saved } gespeichert ({ $tiles })

journal.cli.importer.audio.archive.span.line = Zeitspanne: { $span }

journal.cli.importer.audio.archive.span.none = nichts

journal.cli.importer.audio.archive.span.range = { $first } bis { $last }

journal.cli.importer.audio.archive.status.failed = der Status des Audio-Archivs konnte nicht abgerufen werden: { $error }

journal.cli.importer.audio.archive.status.summary = Audio-Archiv-Status: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = die Zeitzone hat sich nach der Vorschau geändert; zeig die Vorschau erneut an

journal.cli.importer.audio.complete = Allgemeiner Audio-Import abgeschlossen: { $outcome }

journal.cli.importer.audio.dropped.notice = ein Teil dieser Aufnahme konnte nicht importiert werden: { $ranges } ab Beginn der Aufnahme. die anderen Teile sind in deinem Journal. ein erneuter Import würde sie ein zweites Mal hinzufügen.

journal.cli.importer.audio.dropped.range = { $start } bis { $end }

journal.cli.importer.audio.failed = Audio-Import ist fehlgeschlagen: { $error }

journal.cli.importer.audio.manifest.failed = der Audio-Import wurde in deinem Journal gespeichert, aber diese Datei konnte nicht als importiert gekennzeichnet werden, daher würde ein erneuter Import sie ein zweites Mal hinzufügen: { $error }

journal.cli.importer.audio.processing.failed = Verarbeitung des Audio-Imports ist fehlgeschlagen: { $segments }

journal.cli.importer.audio.processing.stalled = der Audio-Import wurde noch verarbeitet, als der Importer aufgehört hat zu warten: { $segments }

journal.cli.importer.audio.runtime.failed = Laufzeitumgebung des Audio-Imports ist fehlgeschlagen: { $error }

journal.cli.importer.backends.header = Abgleichbare Backends:

journal.cli.importer.blog.by = von { $value }

journal.cli.importer.blog.choose = wählen…

journal.cli.importer.blog.clock = wenn die Uhren zurückgestellt wurden, welche der beiden Uhrzeiten sollen diese Einträge verwenden?

journal.cli.importer.blog.comments = Kommentare mit Autorenangabe einbeziehen

journal.cli.importer.blog.conflict = diese Version von { $value } ebenfalls deinem Journal hinzufügen?

journal.cli.importer.blog.current.mood = angegebene Stimmung: { $value }

journal.cli.importer.blog.current.music = Musik: { $value }

journal.cli.importer.blog.description = Beiträge und Kommentare aus einem alten Blog in dein Journal übernehmen

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = die erste Uhrzeit

journal.cli.importer.blog.future = Einträge mit Datum nach heute

journal.cli.importer.blog.kept = dein Journal hat eine Kopie deines Blog-Exports behalten

journal.cli.importer.blog.later = die zweite Uhrzeit

journal.cli.importer.blog.links = als Links behaltene Medienverweise: { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = Einträge ohne nutzbares Datum

journal.cli.importer.blog.missingid = Einträge ohne ID

journal.cli.importer.blog.name = Name dieses Blogs (verwende denselben Namen für seine anderen Exporte)

journal.cli.importer.blog.no = nein

journal.cli.importer.blog.on = Antwort auf Beitrag { $value }

journal.cli.importer.blog.originals = Kopien der angehängten Medien behalten

journal.cli.importer.blog.orphans = Antworten ohne passenden Beitrag in diesem Export: { $value }

journal.cli.importer.blog.other = eine andere Blog-Website

journal.cli.importer.blog.partial = ohne die oben aufgeführten Einträge fortfahren?

journal.cli.importer.blog.platform = woher stammt dieses Blog?

journal.cli.importer.blog.reply = Antwort

journal.cli.importer.blog.revised = eine weitere Version dieses Eintrags

journal.cli.importer.blog.revision = diese Version hinzufügen

journal.cli.importer.blog.skip = diese Version überspringen

journal.cli.importer.blog.skipped = übersprungene Einträge: { $value }

journal.cli.importer.blog.undated = Antwortdatum unbekannt, beim Datum des Beitrags angezeigt

journal.cli.importer.blog.unplacedmedia = Medien ohne passenden Beitrag

journal.cli.importer.blog.untitled = Beitrag ohne Titel

journal.cli.importer.blog.yes = ja

journal.cli.importer.blog.zone = vom Blog verwendete Zeitzone

journal.cli.importer.body.apple.already.ran = dieser Import ist bereits gelaufen, daher wurde nichts hereingeholt. starte einen neuen über die Karte von Apple Health.

journal.cli.importer.body.apple.card.only = --import-id gilt nur zum Speichern eines Exports von Apple Health über seine Karte, daher wurde nichts hereingeholt.

journal.cli.importer.body.apple.preview.intro = das sieht nach einem Export von Apple Health aus. beim Speichern werden { $head } und { $tail } gelesen.

journal.cli.importer.body.apple.preview.moves = { $quantity ->
    [one] ja zu sagen kann bis zu 1 Datensatz verschieben, der bereits unter einer anderen Facette aufgeführt ist.
   *[other] ja zu sagen kann bis zu { $count } Datensätze verschieben, die bereits unter einer anderen Facette aufgeführt sind.
}

journal.cli.importer.body.apple.preview.span = der Export reicht vom { $first } bis zum { $last }: { $workouts }, { $nights } aus Schlafphasen, { $mindful }, { $readings }, { $daily } und { $logged }.

journal.cli.importer.body.apple.reads.daily = Tagessummen wie Schritte und Strecke

journal.cli.importer.body.apple.reads.logged = protokollierte Einträge wie Essen und Symptome

journal.cli.importer.body.apple.reads.mindful = Achtsamkeitszeit

journal.cli.importer.body.apple.reads.readings = Herzfrequenz und andere Messwerte

journal.cli.importer.body.apple.reads.sleep = Schlaf

journal.cli.importer.body.apple.reads.workouts = Trainings

journal.cli.importer.body.apple.unknown.import = zu --import-id gibt es keinen Import. es wurde nichts importiert.

journal.cli.importer.body.apple.whole = ein Import von Apple Health liest immer den gesamten Export. --date-from, --date-to und --force werden dabei nicht akzeptiert. es wurde nichts gespeichert; führ den Import ohne diese Optionen erneut aus.

journal.cli.importer.body.apple.wrong.export = dieser Import enthält den Export nicht. es wurde nichts importiert.

journal.cli.importer.body.days.hidden = { $quantity ->
    [one] 1 Tag mit Körperdaten wurde im Archiv ausgeblendet, daher ist er auch in diesem Journal ausgeblendet.
   *[other] { $count } Tage mit Körperdaten wurden im Archiv ausgeblendet, daher sind sie auch in diesem Journal ausgeblendet.
}

journal.cli.importer.body.facet.ask.existing = deine Trainings, deinen Schlaf und andere Körperdaten unter der Facette einordnen, die du { $facet } genannt hast?

journal.cli.importer.body.facet.ask.make.body = eine Körperfacette für deine Trainings, deinen Schlaf und andere Körperdaten anlegen?

journal.cli.importer.body.facet.ask.unmute = deine Körperfacette ist stummgeschaltet. für Trainings, Schlaf- und andere Körperdaten wieder einschalten?

journal.cli.importer.body.facet.moves.body = { $quantity ->
    [one] ein Ja kann bis zu 1 Datensatz, der bereits in der Ansicht Aktivitäten aufgeführt ist, von { $from } verschieben.
   *[other] ein Ja kann bis zu { $count } Datensätze, die bereits in der Ansicht Aktivitäten aufgeführt sind, von { $from } verschieben.
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
    [one] ein Ja verschiebt 1 bereits eingeordnetes Training, von { $from }.
   *[other] ein Ja verschiebt { $count } bereits eingeordnete Trainings, von { $from }.
}

journal.cli.importer.body.facet.no.means.body = wenn du Nein sagst, werden neue Trainings und Schlafdaten nicht in der Ansicht Aktivitäten aufgeführt, und Agenten, die auf bestimmte Facetten beschränkt sind, sehen sie nicht. Suche und Ansicht Körper zeigen sie weiter.

journal.cli.importer.body.facet.no.means.strava = wenn du Nein sagst, werden neue Trainings nicht in der Ansicht Aktivitäten aufgeführt, es entstehen daraus keine Personen oder Dinge, und Agenten, die auf bestimmte Facetten beschränkt sind, sehen sie nicht. Suche und Ansicht Körper zeigen sie weiter.

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = deine Antwort konnte nicht gespeichert werden: { $error }

journal.cli.importer.body.oura.bad.date = { $flag } erwartet ein Datum wie 2026-01-31, und { $text } ist keines. nichts wurde gelesen.

journal.cli.importer.body.oura.date.to.needs.from = --date-to braucht ein --date-from dazu. nichts wurde gelesen.

journal.cli.importer.body.oura.range.future = der Zeitraum reicht über heute hinaus. Oura hat dafür noch keine Daten, daher wurde nichts gelesen.

journal.cli.importer.body.oura.window.conflict = nutze --window-days oder Datumsangaben, nicht beides. nichts wurde gelesen.

journal.cli.importer.body.oura.window.zero = --window-days braucht mindestens einen Tag. nichts wurde gelesen.

journal.cli.importer.body.zones.hours = { $quantity ->
    [one] 1 Stunde von { $source } kann zur falschen Zeit erscheinen: sie wurde in einer anderen Zeitzone gespeichert als in der, die dieses Journal für { $source } gespeichert hat.
   *[other] { $count } Stunden von { $source } können zur falschen Zeit erscheinen: sie wurden in einer anderen Zeitzone gespeichert als in der, die dieses Journal für { $source } gespeichert hat.
}

journal.cli.importer.body.zones.under.hour = Daten aus weniger als einer Stunde von { $source } können zur falschen Zeit angezeigt werden. sie wurden in einer anderen Zeitzone gespeichert als der im Journal für { $source } hinterlegten.

journal.cli.importer.connect.available = Backends zum Verbinden: oura, plaud

journal.cli.importer.connect.oura.both.required = Oura braucht sowohl die Client-ID als auch das Client-Geheimnis, daher wurde nichts gespeichert.

journal.cli.importer.connect.oura.done = Oura ist verbunden, und die Verbindung ist in den Einstellungen dieses Journals gespeichert.

journal.cli.importer.connect.oura.scopes = angefragte Berechtigungen: { $scopes }

journal.cli.importer.connect.unknown.backend = Unbekanntes Verbindungs-Backend: { $backend }

journal.cli.importer.count.attendee = { $quantity ->
    [one] 1 teilnehmende Person
   *[other] { $count } verschiedene teilnehmende Personen
}

journal.cli.importer.count.calendar.event = { $quantity ->
    [one] 1 Kalendertermin
   *[other] { $count } Kalendertermine
}

journal.cli.importer.count.conversation = { $quantity ->
    [one] 1 Unterhaltung
   *[other] { $count } Unterhaltungen
}

journal.cli.importer.count.daily.total = { $quantity ->
    [one] 1 Tagessumme
   *[other] { $count } Tagessummen
}

journal.cli.importer.count.day = { $quantity ->
    [one] 1 Tag
   *[other] { $count } Tage
}

journal.cli.importer.count.entity = { $quantity ->
    [one] 1 Entität
   *[other] { $count } Entitäten
}

journal.cli.importer.count.event = { $quantity ->
    [one] 1 Ereignis
   *[other] { $count } Ereignisse
}

journal.cli.importer.count.facet = { $quantity ->
    [one] 1 Facette
   *[other] { $count } Facetten
}

journal.cli.importer.count.logged.entry = { $quantity ->
    [one] 1 protokollierter Eintrag
   *[other] { $count } protokollierte Einträge
}

journal.cli.importer.count.member = { $quantity ->
    [one] 1 Eintrag
   *[other] { $count } Einträge
}

journal.cli.importer.count.message = { $quantity ->
    [one] 1 Nachricht
   *[other] { $count } Nachrichten
}

journal.cli.importer.count.mindful.session = { $quantity ->
    [one] 1 Achtsamkeitssitzung
   *[other] { $count } Achtsamkeitssitzungen
}

journal.cli.importer.count.night = { $quantity ->
    [one] 1 Nacht
   *[other] { $count } Nächte
}

journal.cli.importer.count.part = { $quantity ->
    [one] 1 Teil
   *[other] { $count } Teile
}

journal.cli.importer.count.pdf.document = { $quantity ->
    [one] 1 Dokument
   *[other] { $count } Dokumente
}

journal.cli.importer.count.reading = { $quantity ->
    [one] 1 Messwert
   *[other] { $count } Messwerte
}

journal.cli.importer.count.recording = { $quantity ->
    [one] 1 Aufnahme
   *[other] { $count } Aufnahmen
}

journal.cli.importer.count.segment = { $quantity ->
    [one] 1 Segment
   *[other] { $count } Segmente
}

journal.cli.importer.count.source.byte = { $quantity ->
    [one] 1 Quell-Byte
   *[other] { $count } Quell-Bytes
}

journal.cli.importer.count.tile = { $quantity ->
    [one] 1 Kachel
   *[other] { $count } Kacheln
}

journal.cli.importer.count.total.page = { $quantity ->
    [one] 1 Seite insgesamt
   *[other] { $count } Seiten insgesamt
}

journal.cli.importer.count.warning = { $quantity ->
    [one] 1 Warnung
   *[other] { $count } Warnungen
}

journal.cli.importer.count.workout = { $quantity ->
    [one] 1 Training
   *[other] { $count } Trainings
}

journal.cli.importer.desktop.exe.no.parent = die aktuelle Programmdatei hat kein übergeordnetes Verzeichnis

journal.cli.importer.desktop.missing.sibling = Programmdatei im selben Verzeichnis fehlt: { $path }

journal.cli.importer.embedded.body.refusal = ein Journal auf einem Computer importiert Exporte von Apple Health und Daten von Oura. hier wurde nichts importiert.

journal.cli.importer.error.apple.inspect = der Export von Apple Health konnte nicht geprüft werden; versuch es erneut mit einem gültigen Export

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" ist keine deiner nicht stummgeschalteten Facetten, daher wurde nichts importiert. deine nicht stummgeschalteten Facetten: { $enabled }

journal.cli.importer.error.facet.scope = --facet gilt nur für eine Audiodatei, eine reine Textdatei oder einen Körper-Import, daher wurde nichts importiert; starte diesen Import ohne die Option

journal.cli.importer.error.facets.unreadable = deine Facetten konnten nicht gelesen werden, daher wurde nichts importiert: { $error }

journal.cli.importer.error.no.facet.conflict = Argument --no-facet: nicht zusammen mit dem Argument --facet erlaubt

journal.cli.importer.error.no.facet.scope = --no-facet gilt nur für einen Körper-Import, daher wurde nichts importiert; starte diesen Import ohne die Option

journal.cli.importer.error.preview.failed = der Import konnte nicht als Vorschau angezeigt werden: { $error }

journal.cli.importer.error.stopped = Import gestoppt

journal.cli.importer.error.timestamp.format = der Zeitstempel muss das Format YYYYMMDD_HHMMSS haben

journal.cli.importer.error.timestamp.format.offset = der Zeitstempel muss YYYYMMDD_HHMMSS sein oder ein Datum und eine Uhrzeit mit Offset, zum Beispiel 2025-11-02T01:30:00-07:00

journal.cli.importer.error.unknown.source = unbekannte Importer-Quelle: { $source }

journal.cli.importer.error.zone.changed.preview = die Zeitzone hat sich nach der Vorschau geändert; zeig die Vorschau erneut an, bevor du importierst

journal.cli.importer.facebook.added = hinzugefügte Elemente: { $value }

journal.cli.importer.facebook.album = zu Facebook hinzugefügte Bilder

journal.cli.importer.facebook.albumpicturesadded = übernommene Bilder, die nur in deinen Alben sind (jedes Bild ist im Journal dem Tag zugeordnet, an dem es zu Facebook hinzugefügt wurde): { $value }

journal.cli.importer.facebook.albumpicturesleft = ausgelassene Bilder aus deinen Alben, weil dein Journal nicht feststellen konnte, welche davon auch in deinen Beiträgen sind: { $value }

journal.cli.importer.facebook.already = bereits früher übernommen: { $value }

journal.cli.importer.facebook.archived = archivierter Facebook-Beitrag

journal.cli.importer.facebook.chatpicturesadded = mit deinen Chats übernommene Bilder: { $value }

journal.cli.importer.facebook.chatpicturesheld = nicht hinzugefügte Bilder aus Chats, weil sie oder ihre Nachrichten schon früher übernommen wurden: { $value }

journal.cli.importer.facebook.chatpicturesleft = ausgelassene Bilder aus Chats, weil dein Journal nicht sicher erkennt, zu welchem Chat oder welcher Nachricht sie gehören: { $value }

journal.cli.importer.facebook.chatpicturesover = ausgelassene Bilder, weil aus fünf Minuten eines Chats nur 20 übernommen werden können: { $value }

journal.cli.importer.facebook.chats = Messenger-Chats, nicht übernommen: { $value }

journal.cli.importer.facebook.comment = Facebook-Kommentar

journal.cli.importer.facebook.dated = von dir angegebenes Datum: { $value }

journal.cli.importer.facebook.description = Beiträge, Kommentare, Veranstaltungen und Messenger-Chats aus einem Facebook-Export übernehmen

journal.cli.importer.facebook.edited = seit der ersten Übernahme bearbeitet, unverändert beibehalten: { $value }

journal.cli.importer.facebook.event = Facebook-Veranstaltung

journal.cli.importer.facebook.friend = neue Facebook-Freundschaft

journal.cli.importer.facebook.going = du hast zugesagt

journal.cli.importer.facebook.group = Gruppe: { $value }

journal.cli.importer.facebook.groupcomment = Kommentar in einer Facebook-Gruppe

journal.cli.importer.facebook.groupjoin = einer Facebook-Gruppe beigetreten

journal.cli.importer.facebook.grouppost = Beitrag in einer Facebook-Gruppe

journal.cli.importer.facebook.held = ist das ein Chat, den du schon übernommen hast, oder ein anderer Chat in diesem Export? { $value }

journal.cli.importer.facebook.heldchoose = nicht beantwortet, auslassen

journal.cli.importer.facebook.heldlater = weitere Chats mit offener Frage, vorerst ausgelassen: { $value }. importiere diesen Export noch einmal, um sie zu beantworten.

journal.cli.importer.facebook.heldseparate = nein, ein eigener Chat

journal.cli.importer.facebook.heldthat = ja, derselbe Chat wie { $value }

journal.cli.importer.facebook.heldwaiting = Chats, die ausgelassen werden, bis du die Frage dazu beantwortest: { $value }

journal.cli.importer.facebook.hosted = du hast diese Veranstaltung organisiert

journal.cli.importer.facebook.html = dieser Export ist im HTML-Format. exportiere deine Informationen noch einmal und wähle JSON als Format.

journal.cli.importer.facebook.inalbum = Album: { $value }

journal.cli.importer.facebook.media = Bilder, Videos und Audiodateien, nicht übernommen: { $value }

journal.cli.importer.facebook.mediaonly = dieses ZIP enthält nur Bilder und Videos. beginne in der Ansicht Import mit dem ZIP, das deine Beiträge oder Chats enthält, und füge dann das ZIP mit den Bildern und Videos hinzu, bevor du den Import startest.

journal.cli.importer.facebook.messages = Nachrichten zum Hinzufügen: { $value }

journal.cli.importer.facebook.messagesadded = hinzugefügte Nachrichten: { $value }

journal.cli.importer.facebook.messagesalready = bereits früher übernommene Nachrichten: { $value }

journal.cli.importer.facebook.messagesedited = seit der ersten Übernahme bearbeitete Nachrichten, unverändert beibehalten: { $value }

journal.cli.importer.facebook.messagesundated = ausgelassene Nachrichten ohne nutzbares Datum: { $value }

journal.cli.importer.facebook.newchats = Messenger-Chats mit neuen Nachrichten: { $value }

journal.cli.importer.facebook.nothing = in diesem Export gibt es keine Beiträge, Kommentare, Veranstaltungen oder Chats zum Übernehmen.

journal.cli.importer.facebook.notyours = Chats, in denen du nie geschrieben hast, ausgelassen: { $value }

journal.cli.importer.facebook.otherpage = Facebook-Beitrag auf einer anderen Seite oder in einem anderen Profil

journal.cli.importer.facebook.otherpeople = Beiträge anderer Personen in deiner Chronik, ausgelassen: { $value }

journal.cli.importer.facebook.partial = ohne die Dateien fortfahren, die nicht gelesen werden konnten

journal.cli.importer.facebook.picturechoice = Bilder in deinen Beiträgen und Alben

journal.cli.importer.facebook.picturechoicechats = Bilder in diesem Export

journal.cli.importer.facebook.pictures = nicht übernommene Bilder und Videos: { $value }

journal.cli.importer.facebook.picturesadded = mit deinen Beiträgen übernommene Bilder: { $value }

journal.cli.importer.facebook.pictureselsewhere = nicht gefundene Bilder, die in einem anderen ZIP dieses Exports sein könnten: { $value }

journal.cli.importer.facebook.picturesheld = nicht hinzugefügte Bilder, weil ihre Beiträge schon früher übernommen wurden: { $value }

journal.cli.importer.facebook.picturesinchats = kleine Kopien der Bilder in deinen Beiträgen, deinen Alben und den Chats übernehmen, die du importierst

journal.cli.importer.facebook.picturesmissing = Bilder, die nicht gefunden und deshalb ausgelassen wurden: { $value }

journal.cli.importer.facebook.picturesnone = auslassen

journal.cli.importer.facebook.picturesnoroom = auf dem Computer mit deinem Journal ist nicht genug Platz für diese Bilder. gib Speicherplatz frei oder lass die Bilder aus.

journal.cli.importer.facebook.picturesonposts = kleine Kopien der Bilder in deinen Beiträgen und Alben übernehmen

journal.cli.importer.facebook.picturesover = ausgelassene Bilder, weil aus fünf Minuten Beiträgen nur 20 übernommen werden können: { $value }

journal.cli.importer.facebook.picturesposts = kleine Kopien übernehmen

journal.cli.importer.facebook.picturesunusable = ausgelassene Bilder, weil sie zu groß, animiert oder unlesbar sind: { $value }

journal.cli.importer.facebook.place = Ort: { $value }

journal.cli.importer.facebook.post = Facebook-Beitrag

journal.cli.importer.facebook.reach = wie weit zurück Messenger-Chats übernommen werden

journal.cli.importer.facebook.reachall = alles

journal.cli.importer.facebook.reachchoose = Zeitraum wählen

journal.cli.importer.facebook.reachfive = die letzten 5 Jahre

journal.cli.importer.facebook.reachnone = keine Chats übernehmen

journal.cli.importer.facebook.reachone = das letzte Jahr

journal.cli.importer.facebook.reachthree = die letzten 3 Jahre

journal.cli.importer.facebook.reaction = Facebook-Reaktion

journal.cli.importer.facebook.reel = Facebook-Reel

journal.cli.importer.facebook.several = dieses ZIP enthält mehr als einen Facebook-Export. importiere jeden Export als eigenes ZIP.

journal.cli.importer.facebook.small = Reaktionen, neue Freundschaften und Gruppenbeitritte einbeziehen

journal.cli.importer.facebook.smallfound = Reaktionen, neue Freundschaften und Gruppenbeitritte, ausgelassen: { $value }

journal.cli.importer.facebook.span = Zeitraum in diesem Export: { $value }

journal.cli.importer.facebook.story = Facebook-Story

journal.cli.importer.facebook.trash = Beiträge in deinem Facebook-Papierkorb, ausgelassen: { $value }

journal.cli.importer.facebook.twoyou = Chat ausgelassen, weil zwei Personen darin deinen Namen haben: { $value }

journal.cli.importer.facebook.undated = ausgelassene Elemente ohne nutzbares Datum: { $value }

journal.cli.importer.facebook.unnamed = Chat ohne Namen

journal.cli.importer.facebook.unreadable = diese Dateien konnten nicht gelesen werden: { $value }

journal.cli.importer.facebook.unrecognized = ausgelassene Elemente, die das Journal noch nicht lesen kann: { $value }

journal.cli.importer.facebook.unsent = zurückgerufene Nachrichten, ausgelassen: { $value }

journal.cli.importer.facebook.upcoming = noch bevorstehende Veranstaltungen, ausgelassen: { $value }. importiere einen späteren Export, um sie hinzuzufügen.

journal.cli.importer.facebook.who = welcher Name in diesen Chats ist deiner?

journal.cli.importer.facebook.whochoose = wähle deinen Namen

journal.cli.importer.facebook.whosure = { $value } (in jedem Chat)

journal.cli.importer.facebook.with = markiert: { $value }

journal.cli.importer.facebook.wordless = Nachrichten ohne Text, etwa Bilder und Sticker, ausgelassen: { $value }

journal.cli.importer.facebook.yourname = dein Name in diesen Chats: { $value }

journal.cli.importer.force.day.notice = Hinweis: diese Datei stammt vom { $fresh }, ein früherer Import nutzte { $stored }. dieser Import mit --force nutzt { $planned }. bestehende Segmente werden nicht verschoben.

journal.cli.importer.force.pdf.day.notice = Hinweis: der Dateiname gibt { $fresh } an, ein früherer Import nutzte { $stored }. die Datumsangaben in der PDF-Datei können einen anderen Tag bestimmen. gib das Datum mit --timestamp an. bestehende Segmente werden nicht verschoben.

journal.cli.importer.generic.text.complete = Allgemeiner Text-Import abgeschlossen: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = keine Zeiten für Redebeiträge in dieser Datei gefunden, daher ist sie als ein Segment zur Startzeit des Imports gelandet, jede Zeile wie geschrieben.

journal.cli.importer.generic.text.untimed.line2 = wenn deine Transkripte Zeiten auf eine Art markieren, die das Journal noch nicht liest, bitte uns, das zu ergänzen: { $url }

journal.cli.importer.help.opt.archive.members = { $indent }Einträge eines Audio-Archiv-Laufs auflisten (mit --offset und --limit)

journal.cli.importer.help.opt.archive.status = { $indent }Kompakten Status eines Audio-Archiv-Laufs ausgeben

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  Einen Ordner mit Aufnahmen in Ogg Opus oder ein JSON-Manifest importieren

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }Ordner: Limitless-Dateinamen und --source-zone sind erforderlich.

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }Manifest: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }Oder nutze local_civil und source_zone für die Zeit eines Eintrags.

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }Pfade sind absolut oder relativ zum Manifest.

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }Explizite Zeitangaben im Manifest haben Vorrang vor Dateinamen.

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }Unterstützt Ogg Opus mit einem Stream, Mono oder Stereo; andere Container werden ausgelassen.

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }Zeigt die Größe vor dem Speichern; --dry-run speichert nichts.

journal.cli.importer.help.opt.auto = { $indent }--auto                den erkannten Zeitstempel verwenden

journal.cli.importer.help.opt.backends = { $indent }--backends            Abgleichbare Importer-Backends auflisten

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   Bestätigen, dass dieser Lauf sensible Ausgabe des Körper-Importers speichern darf

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            Debug-Protokollierung aktivieren

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  Wenn kein Datum aus der Datei gelesen werden kann, sie überspringen (exit 0)

journal.cli.importer.help.opt.deterministic.line2 = { $indent }statt fehlzuschlagen

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             Anzeigen, was importiert würde, ohne ins Journal zu schreiben

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         Diese Audio- oder Textdatei oder diesen Körper-Import unter FACET einordnen,

journal.cli.importer.help.opt.facet.line2 = { $indent }eine deiner nicht stummgeschalteten Facetten, statt dein Journal wählen zu lassen

journal.cli.importer.help.opt.facet.line3 = { $indent }(bei einem Körper-Import: deine gemerkte Facette, oder keine)

journal.cli.importer.help.opt.force = { $indent }--force               Erneut importieren. Frühere Segmente einer Aufnahme bleiben erhalten, die Aufnahme wird also doppelt gespeichert. Quellen für Körperdaten erzeugen einen separaten Import

journal.cli.importer.help.opt.help = { $indent }-h, --help            diese Hilfemeldung anzeigen und beenden

journal.cli.importer.help.opt.json.line1 = { $indent }--json                Ergebnisse als JSON ausgeben. Beim Speichern eines Audio-Archivs gibt der Importer Fortschrittsobjekte

journal.cli.importer.help.opt.json.line2 = { $indent }und ein Endergebnis aus, ein JSON-Objekt pro Zeile.

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         Höchstzahl aufzulistender Einträge (Vorgabe 100, höchstens 1000)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      Verfügbare Datei-Importer auflisten

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            Diesen Import von Körperdaten keiner Facette zuordnen,

journal.cli.importer.help.opt.no.facet.line2 = { $indent }unabhängig von der gespeicherten Vorgabe

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       Anfangs-Offset für das Auflisten der Einträge

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    Nicht gespeicherte Teile des festen Plans für ein Audioarchiv ergänzen

journal.cli.importer.help.opt.save = { $indent }--save                Mit --sync: neue Dateien herunterladen und importieren (Vorgabe ist der Probelauf)

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       Bei diesen Formaten muss die Quelle angegeben werden (ics, Chat-Export, Bild, PDF)

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    Zeitzone für Audioarchive aus Ordnern oder für Ortszeiten (z. B. America/New_York)

journal.cli.importer.help.opt.timestamp = { $indent }Gib für allgemeine .txt/.md-Dateien --timestamp YYYYMMDD_HHMMSS oder Datum und Uhrzeit mit Offset an, etwa 2025-11-02T01:30:00-07:00. Mit --auto übernimmst du den erkannten Zeitstempel.

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         Ausführliche Ausgabe aktivieren

journal.cli.importer.help.options.header = Optionen:

journal.cli.importer.help.positional.header = Positionsargumente:

journal.cli.importer.help.positional.media = { $indent }media                 Pfad zu einer Audio- oder Textdatei

journal.cli.importer.help.summary = Eine Mediendatei ins Journal importieren

journal.cli.importer.help.usage = Aufruf: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.keep.added = hinzugefügte Notizen und Einträge: { $value }

journal.cli.importer.keep.additional = weitere Details in diesen Notizen: { $value }

journal.cli.importer.keep.already = Notizen bereits in deinem Journal: { $value }

journal.cli.importer.keep.archived = archivierte Notizen einbeziehen

journal.cli.importer.keep.calendar = um Kalender zu übernehmen, wähle den Kalender-Import.

journal.cli.importer.keep.description = Google Keep-Notizen aus einem Google Takeout-ZIP übernehmen

journal.cli.importer.keep.keep.attachments = Kopie der Anhänge behalten

journal.cli.importer.keep.labels = Labels in diesem Export: { $value }

journal.cli.importer.keep.match = wie soll das Journal { $value } hinzufügen?

journal.cli.importer.keep.media.failed = { $value } konnte nicht gelesen werden. dein Upload ist noch verfügbar.

journal.cli.importer.keep.missing = diese Dateien konnten nicht übernommen werden: { $value }

journal.cli.importer.keep.no = nein

journal.cli.importer.keep.other = andere bei diesem Import ausgelassene Ordner: { $value }

journal.cli.importer.keep.partial = mit den verfügbaren Notizen und Anhängen fortfahren

journal.cli.importer.keep.pending = ein vorheriger Import wird noch abgeschlossen. versuch es noch einmal, wenn er fertig ist.

journal.cli.importer.keep.product = Google Keep einbeziehen

journal.cli.importer.keep.retained = behaltene Anhangs-Originale: { $value }

journal.cli.importer.keep.retention = diese Auswahl gilt für die Anhänge der in diesem Import enthaltenen Notizen. die übrigen Dateien im ZIP lässt das Journal aus.

journal.cli.importer.keep.revision.of = als Bearbeitung von { $value } hinzufügen

journal.cli.importer.keep.separate = als eigene Notiz hinzufügen

journal.cli.importer.keep.stale = dein Import hat sich geändert. prüfe ihn erneut, bevor du startest.

journal.cli.importer.keep.trash = Notizen aus dem Papierkorb einbeziehen

journal.cli.importer.keep.untitled = Notiz ohne Titel

journal.cli.importer.keep.yes = ja

journal.cli.importer.linkedin.added = hinzugefügte Elemente: { $value }

journal.cli.importer.linkedin.already = bereits früher übernommen: { $value }

journal.cli.importer.linkedin.article = LinkedIn-Artikel

journal.cli.importer.linkedin.articleundated = der Export gibt nicht an, wann das veröffentlicht wurde

journal.cli.importer.linkedin.badrows = ausgelassene Elemente, die nicht gelesen werden konnten: { $value }

journal.cli.importer.linkedin.basic = dieser Export enthält keine Beiträge, Kommentare oder Reaktionen. wenn du das größere Datenarchiv angefordert hast, schickt LinkedIn sie in einer zweiten E-Mail, bis zu zwei Tage später. importiere auch dieses ZIP, dann wird nur das Neue hinzugefügt.

journal.cli.importer.linkedin.career = dein LinkedIn-Profil

journal.cli.importer.linkedin.careernote = was dein Profil am { $value } enthielt, nicht etwas, das an diesem Tag passiert ist

journal.cli.importer.linkedin.chats = LinkedIn-Chats, nicht übernommen: { $value }

journal.cli.importer.linkedin.comment = LinkedIn-Kommentar

journal.cli.importer.linkedin.companyfollow = einem Unternehmen auf LinkedIn gefolgt

journal.cli.importer.linkedin.connectedwith = auf LinkedIn mit { $value } vernetzt

journal.cli.importer.linkedin.connections = neue LinkedIn-Kontakte: { $value }

journal.cli.importer.linkedin.course = abgeschlossener LinkedIn Learning-Kurs

journal.cli.importer.linkedin.description = Beiträge, Kommentare, Kontakte, Veranstaltungen und Nachrichten aus einem LinkedIn-Export übernehmen

journal.cli.importer.linkedin.drafts = Artikelentwürfe, ausgelassen: { $value }

journal.cli.importer.linkedin.edited = seit der ersten Übernahme bearbeitet, unverändert beibehalten: { $value }

journal.cli.importer.linkedin.endorsementgiven = LinkedIn-Kenntnisbestätigung, die du gegeben hast

journal.cli.importer.linkedin.endorsementreceived = LinkedIn-Kenntnisbestätigung, die du erhalten hast

journal.cli.importer.linkedin.event = LinkedIn-Veranstaltung

journal.cli.importer.linkedin.eventnote = in deinen LinkedIn-Veranstaltungen aufgeführt. der Export gibt nicht an, ob du dort warst.

journal.cli.importer.linkedin.facts = auf den Seiten von Personen anzeigen, wann du dich mit ihnen vernetzt hast, und den Job, den LinkedIn nannte, falls der Export ihn enthält

journal.cli.importer.linkedin.jobapplication = LinkedIn-Bewerbung

journal.cli.importer.linkedin.jobs = Jobs einbeziehen, auf die du dich beworben oder die du gespeichert hast

journal.cli.importer.linkedin.jobsfound = Jobs, auf die du dich beworben oder die du gespeichert hast, ausgelassen: { $value }

journal.cli.importer.linkedin.left = andere Dateien in diesem Export, nicht geöffnet: { $value }

journal.cli.importer.linkedin.listedthen = LinkedIn nannte { $value }, Stand { $day }

journal.cli.importer.linkedin.matched = Personen in deinem Journal mit demselben vollständigen Namen wie ein Kontakt: { $value }. das ändert sich, wenn sich die Personen in deinem Journal ändern.

journal.cli.importer.linkedin.media = das zugehörige Bild oder Video wurde nicht übernommen

journal.cli.importer.linkedin.memberfollow = auf LinkedIn gefolgt

journal.cli.importer.linkedin.messagedrafts = Nachrichtenentwürfe, ausgelassen: { $value }

journal.cli.importer.linkedin.messagesadded = hinzugefügte Nachrichten: { $value }

journal.cli.importer.linkedin.namelessnotes = Einladungstexte ausgelassen, weil im Export nicht steht, zu welchem Chat sie gehören: { $value }

journal.cli.importer.linkedin.newchats = LinkedIn-Chats mit hinzuzufügenden Nachrichten: { $value }

journal.cli.importer.linkedin.nothing = das sieht nicht nach dem größeren Datenarchiv von LinkedIn aus. fordere dieses an und importiere das ZIP.

journal.cli.importer.linkedin.partial = ohne die Dateien fortfahren, die nicht gelesen werden konnten

journal.cli.importer.linkedin.post = LinkedIn-Beitrag

journal.cli.importer.linkedin.reach = wie weit zurück LinkedIn-Nachrichten übernommen werden sollen

journal.cli.importer.linkedin.reaction = LinkedIn-Reaktion

journal.cli.importer.linkedin.reactioncelebrate = Reaktion: Applaus

journal.cli.importer.linkedin.reactioncurious = Reaktion: neugierig

journal.cli.importer.linkedin.reactionfunny = Reaktion: lustig

journal.cli.importer.linkedin.reactioninsightful = Reaktion: inspirierend

journal.cli.importer.linkedin.reactionlike = Reaktion: gefällt mir

journal.cli.importer.linkedin.reactionlove = Reaktion: wunderbar

journal.cli.importer.linkedin.reactionsupport = Reaktion: unterstütze ich

journal.cli.importer.linkedin.receivedfrom = von { $value } über dich geschrieben:

journal.cli.importer.linkedin.recommendationgiven = LinkedIn-Empfehlung, die du geschrieben hast

journal.cli.importer.linkedin.recommendationreceived = LinkedIn-Empfehlung über dich

journal.cli.importer.linkedin.repost = geteilter LinkedIn-Beitrag

journal.cli.importer.linkedin.savedjob = gespeicherter LinkedIn-Job

journal.cli.importer.linkedin.sectioncertification = Zertifikate

journal.cli.importer.linkedin.sectioneducation = Ausbildung

journal.cli.importer.linkedin.sectionheadline = Profilslogan

journal.cli.importer.linkedin.sectionposition = Positionen

journal.cli.importer.linkedin.sectionproject = Projekte

journal.cli.importer.linkedin.sectionpublication = Veröffentlichungen

journal.cli.importer.linkedin.sectionskill = Kenntnisse

journal.cli.importer.linkedin.sectionsummary = Zusammenfassung

journal.cli.importer.linkedin.several = dieses ZIP enthält mehr als einen LinkedIn-Export. importiere jeden Export als eigenes ZIP.

journal.cli.importer.linkedin.small = Reaktionen, Umfragestimmen, gefolgte Mitglieder und Unternehmen, Kenntnisbestätigungen und abgeschlossene Kurse einbeziehen

journal.cli.importer.linkedin.smallfound = Reaktionen, Umfragestimmen, gefolgte Mitglieder und Unternehmen, Kenntnisbestätigungen und abgeschlossene Kurse, ausgelassen: { $value }

journal.cli.importer.linkedin.span = Zeitraum in diesem Export: { $value }

journal.cli.importer.linkedin.twoyou = Chat ausgelassen, weil zwei Profile darin deins sein könnten: { $value }

journal.cli.importer.linkedin.undated = ausgelassene Elemente ohne nutzbares Datum: { $value }

journal.cli.importer.linkedin.unfollowed = inzwischen nicht mehr gefolgt

journal.cli.importer.linkedin.unnamed = ausgelassene Kontakte, deren Namen der Export nicht nennt: { $value }

journal.cli.importer.linkedin.unplaced = Beiträge, Kommentare, Reaktionen, Stimmen und geteilte Beiträge, ausgelassen, weil ihre Zeitangaben nicht verlässlich sind: { $value }

journal.cli.importer.linkedin.unplacedmessages = Nachrichten ausgelassen, weil im Export nicht steht, zu welchem Chat sie gehören: { $value }

journal.cli.importer.linkedin.unreadable = diese Dateien konnten nicht gelesen werden: { $value }

journal.cli.importer.linkedin.upcoming = noch bevorstehende Veranstaltungen, ausgelassen: { $value }. importiere einen späteren Export, um sie hinzuzufügen.

journal.cli.importer.linkedin.vote = Stimme in einer LinkedIn-Umfrage

journal.cli.importer.mem.description = Notizen und Bilder aus einem Mem-Export übernehmen

journal.cli.importer.mem.nothing = das sieht nicht nach dem ZIP aus, das Mem beim Export auf deinen Computer erstellt. starte in Mem einen neuen Export, wähle "My Computer" und importiere dieses ZIP unverändert.

journal.cli.importer.mem.added = hinzugefügte Notizen: { $value }

journal.cli.importer.mem.span = Daten dieser Notizen: { $value }

journal.cli.importer.mem.incomplete = Mem konnte nicht alles in diesen Export aufnehmen. wenn das ZIP eine export-report.md enthält, steht dort, was fehlt.

journal.cli.importer.mem.already = Notizen bereits in deinem Journal: { $value }

journal.cli.importer.mem.undated = ausgelassene Notizen ohne nutzbares Datum: { $value }

journal.cli.importer.mem.unread = ausgelassene Notizen, die nicht gelesen werden konnten: { $value }

journal.cli.importer.mem.recordings = ausgelassene Audio- und Videoaufnahmen: { $value }

journal.cli.importer.mem.files = andere ausgelassene Dateien: { $value }

journal.cli.importer.mem.absent = in deinen Notizen verlinkte Dateien, die im ZIP fehlen: { $value }

journal.cli.importer.mem.untitled = Notiz ohne Titel

journal.cli.importer.mem.linked = aus der verlinkten Datei { $value }:

journal.cli.importer.mem.collections = Sammlungen: { $value }

journal.cli.importer.mem.texts = ausgelassene Textdateien, auf die keine Notiz verlinkt: { $value }

journal.cli.importer.list.desc.apple.health = Daten aus export.xml von Apple Health als Vorschau anzeigen, ohne ins Journal zu schreiben

journal.cli.importer.list.desc.apple.journal = Einträge aus einem Apple Journal-Export

journal.cli.importer.list.desc.chatgpt = Unterhaltungen aus einem ChatGPT-Export importieren

journal.cli.importer.list.desc.claude = Unterhaltungen aus einem Claude-Chat-Export importieren

journal.cli.importer.list.desc.day.one = Einträge und Anhänge aus einem { $slot1 }-{ $slot2 }-Export

journal.cli.importer.list.desc.daylio = Stimmungen, Aktivitäten und Notizen aus einem { $slot1 }-{ $slot2 }-Export

journal.cli.importer.list.desc.document = Dokumente importieren und Text und Rasterbilder über einen Hilfsprozess extrahieren

journal.cli.importer.list.desc.evernote = Notizen aus einem Evernote-Export

journal.cli.importer.list.desc.gemini = Unterhaltungen aus einem Gemini- oder Bard-Export von Google Takeout importieren

journal.cli.importer.list.desc.ics = Ereignisse aus ICS-Kalenderdateien oder einem ZIP-Export von Google Kalender importieren

journal.cli.importer.list.desc.image = Ein einzelnes Bild importieren und den Inhalt mit einem Bildmodell beschreiben

journal.cli.importer.list.desc.journal.archive = Ein exportiertes Journalarchiv mit dem aktuellen Journal zusammenführen

journal.cli.importer.list.desc.oura = JSON-Dokumente der Oura API v2 als Vorschau anzeigen (synthetische Testdaten; Speichern erst in einer späteren, freigabepflichtigen Phase)

journal.cli.importer.list.desc.strava = Trainings aus einem Strava-Download (gelesen wird nur activities.csv)

journal.cli.importer.list.header = Datei-Importer:

journal.cli.importer.notes.folder.retired = das Importieren eines Ordners mit Notizen gibt es nicht mehr; ein Obsidian-Vault kommt in dein Journal, wenn du ihn in der solstone-App auf dem Computer einschaltest, auf dem der Vault liegt

journal.cli.importer.oura.app.needed = dieses Journal ist noch nicht mit einer App verbunden, die du bei Oura registriert hast. registriere eine, führe dann `solstone journal importer --connect oura` in einem Terminal aus und füge ihre Client-ID und ihr Client-Geheimnis ein. Anleitung: { $how }

journal.cli.importer.oura.app.prompt.client.id = Client-ID:

journal.cli.importer.oura.app.prompt.client.secret = Client-Geheimnis:

journal.cli.importer.oura.app.prompt.intro = dieses Journal ist noch nicht mit einer App verbunden, die du bei Oura registriert hast. so verbindest du eine:

journal.cli.importer.oura.app.prompt.note = sie werden in den Einstellungen dieses Journals hinterlegt und nur für die Verbindung mit Oura verwendet. gespeichert wird erst, wenn Oura zustimmt. Anleitung: { $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. melde dich unter https://developer.ouraring.com an und erstelle eine App

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. füge die Redirect-URI http://localhost:8765/callback hinzu

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. füge unten die Client-ID und das Client-Geheimnis der App ein

journal.cli.importer.oura.connect.failed.browser = ein Browser konnte hier nicht geöffnet werden. führe das auf dem Computer des Journals aus, nicht über eine entfernte Sitzung.

journal.cli.importer.oura.connect.failed.callback = die Anmeldung bei Oura verwendet auf diesem Computer Port 8765, den gerade ein anderes Programm belegt. schließe das Programm und führe den Befehl erneut aus.

journal.cli.importer.oura.connect.failed.declined = Oura hat die Verbindung nicht hergestellt, daher wurde nichts gespeichert.

journal.cli.importer.oura.connect.failed.exchange = Oura hat die Verbindung nicht angenommen, daher wurde nichts gespeichert. prüfe das Client-Geheimnis auf der Seite deiner App bei Oura und führe den Befehl erneut aus.

journal.cli.importer.oura.connect.failed.timeout = die Anmeldung bei Oura wurde nicht innerhalb von fünf Minuten abgeschlossen. es wurde nichts gespeichert. führe den Befehl erneut aus.

journal.cli.importer.plaud.begin.invalid.redirect = ungültige Plaud-Callback-Redirect-URI

journal.cli.importer.plaud.begin.loopback.bind = der lokale Listener für den Anmelderückruf konnte nicht gestartet werden

journal.cli.importer.plaud.begin.random.failed = die Anmeldekennung konnte nicht erzeugt werden

journal.cli.importer.plaud.connect.detail.busy = eine andere Anmeldung oder ein anderer Abgleich läuft bereits

journal.cli.importer.plaud.connect.detail.callback.invalid = die Anmeldeadresse war ungültig

journal.cli.importer.plaud.connect.detail.cancelled = Anmeldung abgebrochen

journal.cli.importer.plaud.connect.detail.denied = die Anmeldung wurde nicht genehmigt

journal.cli.importer.plaud.connect.detail.exchange.failed = die Anmeldung konnte nicht abgeschlossen werden

journal.cli.importer.plaud.connect.detail.expired = die Zeit für den Anmeldeversuch ist abgelaufen

journal.cli.importer.plaud.connect.detail.storage = die Anmeldung konnte in diesem Journal nicht gespeichert werden

journal.cli.importer.plaud.connect.done = { $provider } ist verbunden, und deine Anmeldung ist in diesem Journal gespeichert.

journal.cli.importer.plaud.connect.done.account = { $provider } ist als { $account } verbunden und deine Anmeldung ist in diesem Journal gespeichert.

journal.cli.importer.plaud.connect.failed = { $provider } konnte nicht verbunden werden: { $detail }

journal.cli.importer.plaud.connect.next = führe { $command } aus, um Aufnahmen jetzt zu importieren, oder schalte den stündlichen Abgleich in den Einstellungen ein.

journal.cli.importer.plaud.connect.open = öffne diesen Link, um dich mit { $provider } anzumelden:

journal.cli.importer.plaud.connect.retry.url = das war nicht die Anmeldeadresse von { $provider }. füge die vollständige Adresse aus der Adressleiste deines Browsers ein oder schließe die Anmeldung im Browser ab.

journal.cli.importer.plaud.connect.waiting = die Anmeldung bei { $provider } läuft. wenn du den Browser auf einem anderen Gerät verwendest, füge die endgültige Adresse aus der Adressleiste ein und drücke die Eingabetaste:

journal.cli.importer.plaud.failure.audio.not.ready = der Audio-Download-Link ist noch nicht bereit; beim nächsten Abgleich wird es erneut versucht

journal.cli.importer.plaud.failure.catalogue = der Katalog konnte nicht abgerufen werden

journal.cli.importer.plaud.failure.download = Download ist fehlgeschlagen

journal.cli.importer.plaud.failure.manifest = Import-Zuordnung ist fehlgeschlagen

journal.cli.importer.plaud.failure.pipeline = Import fehlgeschlagen

journal.cli.importer.plaud.failure.temporary.url = die Download-URL konnte nicht geholt werden

journal.cli.importer.plaud.failure.token.refused = die Anmeldung ist abgelaufen oder wurde widerrufen; melde dich in den Einstellungen erneut an

journal.cli.importer.plaud.preview.complete = Plaud-Abgleich-Vorschau abgeschlossen: files={ $files }

journal.cli.importer.plaud.sync.busy = dein Journal prüft { $provider } schon. versuch es noch einmal, wenn es fertig ist.

journal.cli.importer.plaud.sync.missing.credential = Plaud-Zugangsdaten sind nicht konfiguriert

journal.cli.importer.plaud.sync.operation = Plaud: { $detail }

journal.cli.importer.plaud.sync.state.failed = der Status des Plaud-Abgleichs konnte nicht gespeichert werden: { $message }

journal.cli.importer.preview.chatgpt = { $messages } aus einem ChatGPT-Export

journal.cli.importer.preview.claude = { $messages } aus einem Claude-Chat-Export

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.none = Keine Dokumente gefunden

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages }; { $unreadable } unlesbar ({ $failures })

journal.cli.importer.preview.gemini = { $messages } aus einem Gemini-Export

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.preview.ics.no.events = Keine Ereignisse in ICS-Daten gefunden

journal.cli.importer.preview.ics.none = Keine ICS-Daten gefunden

journal.cli.importer.preview.image.one = 1 Bild ({ $format }, { $width }×{ $height })

journal.cli.importer.registry.archive.error.and.record.failed = { $source }-Import ist fehlgeschlagen: { $error }; der Versuch konnte nicht protokolliert werden: { $record_error }

journal.cli.importer.registry.archive.missing.facts = { $source }-Import ist fehlgeschlagen: die Angaben zu Versuch { $attempt } fehlen

journal.cli.importer.registry.archive.missing.provenance = { $source }-Import ist fehlgeschlagen: fehlende Herkunft für Versuch { $attempt }

journal.cli.importer.registry.archive.record.attempt.failed = { $source }-Import ist fehlgeschlagen: der Versuch konnte nicht protokolliert werden: { $error }

journal.cli.importer.registry.archive.record.completed.failed = { $source }-Import ist fehlgeschlagen: der abgeschlossene Versuch konnte nicht protokolliert werden: { $error }

journal.cli.importer.registry.archive.record.merge.failed = { $source }-Import ist fehlgeschlagen: die Ergebnisse der Zusammenführung konnten nicht protokolliert werden: { $error }

journal.cli.importer.registry.attempt.superseded = { $source }-Import ist fehlgeschlagen: Versuch { $import_id }:{ $generation } wurde abgelöst

journal.cli.importer.registry.evernote.attachments.failed = Evernote-Import ist fehlgeschlagen. { $error }

journal.cli.importer.registry.found.nothing = { $source }-Import ist fehlgeschlagen: nichts zum Importieren gefunden

journal.cli.importer.registry.gemini.folder.unreadable = Gemini-Import ist fehlgeschlagen. der gespeicherte Export-Ordner konnte nicht gelesen werden.

journal.cli.importer.registry.originals.choice.unreadable = die Auswahl, Originale zu behalten, konnte nicht gelesen werden. öffne den Import erneut, um es noch einmal zu versuchen.

journal.cli.importer.registry.originals.cleanup.failed = in deinem Journal gespeichert. die zusätzliche Kopie konnte nicht entfernt werden.

journal.cli.importer.registry.originals.keep.failed = eine Kopie des Originals konnte nicht behalten werden. versuch es noch einmal.

journal.cli.importer.registry.preview.failed = Import-Vorschau ist fehlgeschlagen: { $error }

journal.cli.importer.registry.strava.discard.failed = der vorgemerkte Strava-Download konnte nicht entfernt werden: { $error }

journal.cli.importer.registry.strava.filing.failed = { $source }-Import ist fehlgeschlagen: die Trainings konnten nicht eingeordnet werden: { $error }

journal.cli.importer.registry.strava.release.failed = Trainings, die zur falschen Zeit liegen, konnten nicht freigegeben werden

journal.cli.importer.registry.summary.image = importiert: 1 Bild

journal.cli.importer.registry.summary.pdf = importiert: { $documents }

journal.cli.importer.registry.unconfirmed = der { $source }-Import wurde in deinem Journal gespeichert, aber es ließ sich nicht bestätigen, dass die Einträge in der Suche verfügbar sind; führe den Befehl erneut aus

journal.cli.importer.size.listed.moves = { $quantity ->
    [one] 1 Training, das bereits in der Ansicht Aktivitäten aufgeführt ist, würde von { $from } zur Facette dieses Imports wechseln
   *[other] { $count } Trainings, die bereits in der Ansicht Aktivitäten aufgeführt sind, würden von { $from } zur Facette dieses Imports wechseln
}

journal.cli.importer.size.recordings.across = { $recordings } über { $days }

journal.cli.importer.size.skipped = { $count } übersprungen

journal.cli.importer.skipped.already = Import übersprungen: diese Datei wurde bereits importiert; nutze --force, um sie erneut zu importieren

journal.cli.importer.skipped.confirm.date = Import übersprungen: das Datum der Datei muss bestätigt werden; führe ihn erneut aus mit --timestamp oder --auto

journal.cli.importer.skipped.no.date = Import übersprungen: aus der Datei konnte kein Datum gelesen werden; gib mit --timestamp YYYYMMDD_HHMMSS ein Datum an

journal.cli.importer.source.archive.already.present = { $source }-Import hat nichts zusammengeführt: der Archivinhalt ist bereits vorhanden

journal.cli.importer.source.archive.complete = { $source }-Import abgeschlossen: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = { $source }-Import unvollständig: { $detail }

journal.cli.importer.source.complete = { $source }-Import abgeschlossen: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = { $source }-Import ist fehlgeschlagen: { $detail }

journal.cli.importer.source.preview = { $source }-Vorschau: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = Export des Journals: { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.summary.conversations = importiert: { $messages } aus { $conversations } über { $days }

journal.cli.importer.summary.document = importiert: { $documents } über { $days } in { $segments }

journal.cli.importer.summary.ics.base = importiert: { $events } über { $days }

journal.cli.importer.summary.ics.over.limit = ; { $count } nicht am jeweiligen Datum aufgeführt, weil das Limit von { $limit } Terminen pro Import überschritten wurde

journal.cli.importer.summary.ics.reason.invalid = { $count } unlesbar

journal.cli.importer.summary.ics.reason.no.change = { $count } ohne Änderungszeitstempel

journal.cli.importer.summary.ics.reason.unknown.zone = { $count } in einer unbekannten Zeitzone

journal.cli.importer.summary.ics.skipped = ; { $skipped } nicht nach dem Tag aufgeführt, an dem sie stattfinden ({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
    [one] ; 1 sich wiederholende Serie nur für ihre letzten { $limit } Datumsangaben aufgeführt
   *[other] ; { $count } sich wiederholende Serien nur für ihre letzten { $limit } Datumsangaben aufgeführt
}

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
    [one] ; 1 sich wiederholende Serie nur für ihr erstes Datum aufgeführt
   *[other] ; { $count } sich wiederholende Serien nur für ihr erstes Datum aufgeführt
}

journal.cli.importer.summary.image.none = Kein lesbares Bild gefunden

journal.cli.importer.sync.available = Verfügbare Backends: { $backends }

journal.cli.importer.sync.complete = { $backend }-Abgleich abgeschlossen: saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = Unbekanntes Abgleich-Backend: { $backend }

journal.cli.importer.text.failed = Text-Import ist fehlgeschlagen: { $error }

journal.cli.importer.text.unconfirmed = der Textimport wurde in deinem Journal gespeichert, aber es ließ sich nicht bestätigen, dass die Einträge in der Suche verfügbar sind; führe den Befehl erneut aus

journal.cli.importer.timestamp.confirm = erkannter Zeitstempel { $timestamp }; führe den Befehl erneut mit --timestamp { $timestamp } oder --auto aus

journal.cli.oauth.callback.failure = Anmeldung nicht abgeschlossen. zurück zum Journal und erneut versuchen

journal.cli.oauth.callback.success = angemeldet. du kannst diesen Tab schließen und zu deinem Journal zurückgehen

journal.cli.oauth.oura.callback.allowed = du hast bei Oura zugestimmt. du kannst diesen Tab schließen. das Terminal meldet die Verbindung.

journal.cli.oauth.oura.callback.declined = Oura wurde nicht verbunden. du kannst diesen Tab schließen.

journal.cli.oauth.oura.callback.rejected = Oura-Autorisierung abgelehnt.

journal.cli.setup.clean.changed.during.service = die Installation hat sich geändert, während ihr Dienst entfernt wurde

journal.cli.setup.clean.child.exited = Deinstallation des Dienstes beendet mit { $code }

journal.cli.setup.clean.child.exited.detail = Deinstallation des Dienstes beendet mit { $code }: { $detail }

journal.cli.setup.clean.child.timed.out = Deinstallation des Dienstes beendet mit { $code } (Zeitüberschreitung)

journal.cli.setup.clean.child.timed.out.detail = Deinstallation des Dienstes beendet mit { $code } (Zeitüberschreitung): { $detail }

journal.cli.setup.clean.config.invalid.toml = Konfiguration ist kein gültiges TOML

journal.cli.setup.clean.config.io = Konfiguration konnte nicht gelesen werden: { $error }

journal.cli.setup.clean.config.missing.journal = Konfiguration hat keinen Schlüssel journal

journal.cli.setup.clean.config.not.absolute = journal-Pfad der Konfiguration ist nicht absolut

journal.cli.setup.clean.config.not.string = journal-Wert der Konfiguration ist keine Zeichenkette

journal.cli.setup.clean.confirm.keep.header = wird nicht entfernt:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- dein Journal: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- macOS-Berechtigungen für Mikrofon oder Bildschirmaufnahme

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/, außer dem, was oben zum Entfernen markiert ist

journal.cli.setup.clean.confirm.keep.python = { $indent }- eine übrig gebliebene pip-, uv- oder pipx-Installation von journal

journal.cli.setup.clean.confirm.marker.absent = nicht vorhanden

journal.cli.setup.clean.confirm.service.unavailable = { $indent }Speicherort des Dienstes nicht verfügbar: { $error }

journal.cli.setup.clean.journal.line = Journal: { $path }

journal.cli.setup.clean.no.binding = saubere Deinstallation abgelehnt: keine übernommene Installationsidentität

journal.cli.setup.clean.no.owned.path = kein eigener Pfad

journal.cli.setup.clean.outcome.already.complete = die saubere Deinstallation ist bereits abgeschlossen

journal.cli.setup.clean.outcome.cancelled = abgebrochen

journal.cli.setup.clean.outcome.complete = saubere Deinstallation abgeschlossen: { $removed } entfernt, { $already_absent } bereits nicht vorhanden, { $preserved } erhalten, { $skipped } übersprungen, { $failed } fehlgeschlagen

journal.cli.setup.clean.outcome.no.eligible = keine geeigneten Dateien der Ersteinrichtung zum Entfernen

journal.cli.setup.clean.outcome.not.tty = kein tty; mit --yes erneut ausführen, um ohne Rückfrage fortzufahren (abgebrochen)

journal.cli.setup.clean.outcome.service.unavailable = Speicherort des Dienstes nicht verfügbar: { $error }

journal.cli.setup.clean.outcome.stopped.failed = saubere Deinstallation nach einem fehlgeschlagenen Schritt angehalten

journal.cli.setup.clean.preflight.census.error = Verzeichnis der Installationsidentitäten kann nicht gelesen werden: { $error }

journal.cli.setup.clean.preflight.census.unreadable = Verzeichnis der Installationsidentitäten kann nicht gelesen werden

journal.cli.setup.clean.preflight.config.mismatch = das Journal der Konfiguration passt nicht zur Installationsidentität

journal.cli.setup.clean.preflight.failed = Vorprüfung der sauberen Deinstallation fehlgeschlagen: { $error }

journal.cli.setup.clean.preflight.overlap = der Identitätsspeicher überlappt ein geschütztes Journal

journal.cli.setup.clean.preflight.prepared = die Installationsidentität ist vorbereitet

journal.cli.setup.clean.readmit.failed = die Installation konnte nach dem Entfernen ihres Dienstes nicht erneut zugelassen werden: { $error }

journal.cli.setup.clean.reason.manifest.preserved = Journal-Manifest bleibt erhalten

journal.cli.setup.clean.reason.no.owned.path.known = kein eigener Pfad ist bekannt

journal.cli.setup.clean.reason.no.owned.path.platform = kein eigener Pfad auf dieser Plattform

journal.cli.setup.clean.reason.preserved.mark = erhalten: { $mark }

journal.cli.setup.clean.reason.preserved.non.dir = Ziel erhalten, das kein Verzeichnis ist

journal.cli.setup.clean.reason.preserved.symlink = Symlink erhalten

journal.cli.setup.clean.reason.service.guard.mismatch = Dienst- oder Wrapper-Guard passt nicht zu dieser Installation, wird nicht entfernt

journal.cli.setup.clean.reason.skill.foreign = Symlink-Ziel ist fremd

journal.cli.setup.clean.reason.skill.preserved = dein eigener skill-Inhalt bleibt erhalten

journal.cli.setup.clean.reason.skipped.after.failure = der Schritt wurde nach einem früheren Fehler nicht ausgeführt

journal.cli.setup.clean.reason.wrapper.cross.repo = Alias zeigt auf { $target }, wird nicht entfernt

journal.cli.setup.clean.reason.wrapper.dangling = Alias zeigt ins Leere (Ziel { $target } fehlt), wird nicht entfernt

journal.cli.setup.clean.reason.wrapper.foreign = Alias ist kein verwalteter Symlink, wird nicht entfernt

journal.cli.setup.clean.reason.wrapper.guard.mismatch = Wrapper-Guard passt nicht zu dieser Installation, wird nicht entfernt

journal.cli.setup.clean.reason.wrapper.unexpected = unerwarteter Alias-Zustand: { $state }

journal.cli.setup.clean.reason.wrapper.unknown = unbekannt

journal.cli.setup.clean.reason.wrapper.worktree = Ausführung aus einem git-Worktree verweigert

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall lässt sich nicht mit { $flags } kombinieren

journal.cli.setup.clean.refusal.jsonl = JSONL-Ausgabe wird für --clean-uninstall in dieser Version nicht unterstützt.

journal.cli.setup.clean.refused = saubere Deinstallation abgelehnt: { $reason }

journal.cli.setup.clean.step.running = [Schritt { $step }/{ $total }] Deinstallation von { $name } läuft...

journal.cli.setup.error.home.dir = Ersteinrichtung konnte dein Home-Verzeichnis nicht bestimmen

journal.cli.setup.error.refused.before.mutation = solstone journal setup: vor der Änderung abgelehnt: { $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-in gibt es nur unter Windows

journal.cli.setup.host.journal.binding.changed = Journal-Bindung geändert

journal.cli.setup.host.packaged.speech.unavailable = Nachweis für mitgelieferte Spracherkennung fehlt

journal.cli.setup.identity.adopted.no.marker = übernommener Datensatz hat keine Übernahme-Markierung

journal.cli.setup.identity.changed.retry = die Installation hat sich geändert, während ihr Journal-Ordner geändert wurde; versuch es noch einmal

journal.cli.setup.identity.executable.unavailable = aktuelle Programmdatei ist nicht verfügbar

journal.cli.setup.identity.finish.recovery.first = schließ die Ersteinrichtung oder die Wiederherstellung ab, bevor du den Journal-Ordner änderst

journal.cli.setup.identity.finish.setup.first = schließ die Ersteinrichtung des Journals ab, bevor du seinen Ordner änderst

journal.cli.setup.identity.foreign.artifacts = vorhandene Wrapper- oder Dienst-Artefakte sind an eine andere Installation gebunden

journal.cli.setup.identity.generation.decimal = Generation ist keine kanonische Dezimalzahl

journal.cli.setup.identity.generation.nonzero = Generation muss ungleich null sein

journal.cli.setup.identity.generation.overflow = Generationsüberlauf

journal.cli.setup.identity.generation.range = Generation liegt außerhalb des Bereichs

journal.cli.setup.identity.guard.duplicate = doppelter Identitäts-Guard { $field }

journal.cli.setup.identity.guard.incomplete = Artefakt-Guard ist keine vollständig passende Identität

journal.cli.setup.identity.guard.invalid = ungültiger Identitäts-Guard { $field }

journal.cli.setup.identity.guard.mismatch = Artefakt-Guard passt nicht zur Identität

journal.cli.setup.identity.guard.missing = Felder des Identitäts-Guards sind unvollständig

journal.cli.setup.identity.guard.root.mismatch = Artefakt-Guard passt nicht zur zugelassenen Wurzel

journal.cli.setup.identity.guarded.no.record = vorhandene Wrapper- oder Dienst-Artefakte haben einen Guard, aber im Identitätsspeicher liegt kein passender Installationsdatensatz

journal.cli.setup.identity.home.unset = HOME ist nicht gesetzt

journal.cli.setup.identity.io.create.home = Home-Verzeichnis der Ersteinrichtung anlegen: { $error }

journal.cli.setup.identity.legacy.manifest.invalid = Nachweis zum älteren Manifest ist fehlerhaft oder nicht lesbar

journal.cli.setup.identity.legacy.needs.manifest = ältere Artefakte brauchen ein gültiges schema-v1-Manifest ohne Anbieter

journal.cli.setup.identity.namespace.mismatch = Namensraum-Datensatz passt nicht zu seinem Wurzel-Namensraum

journal.cli.setup.identity.no.bootstrap.evidence = vorhandene Artefakte haben keinen gültigen Bootstrap-Nachweis

journal.cli.setup.identity.not.found = die Installationsidentität existiert nicht

journal.cli.setup.identity.owner.root.changed = die Zulassungswurzel des Benutzerkontos hat sich während der Sperre geändert

journal.cli.setup.identity.path.outside = PATH wird außerhalb der V2-Installation aufgelöst

journal.cli.setup.identity.prepared.uninstall = eine vorbereitete Identität kann nicht deinstalliert werden

journal.cli.setup.identity.provider.app.dir = Basis des Installationsanbieters hat kein Anwendungsverzeichnis

journal.cli.setup.identity.provider.parent = Basis des Installationsanbieters hat kein übergeordnetes Verzeichnis

journal.cli.setup.identity.record.stage.malformed = fehlerhafte Zwischendatei für den Datensatz

journal.cli.setup.identity.record.stage.stale = veraltete Zwischendatei für den Datensatz passt nicht zu ihrem Namen

journal.cli.setup.identity.root.unavailable = Installationswurzel ist nicht verfügbar

journal.cli.setup.identity.tombstoned.no.marker = Tombstone-Datensatz hat keine Übernahme-Markierung

journal.cli.setup.identity.uncertain.artifacts = Artefakt-Bindung ist fehlerhaft oder mehrdeutig

journal.cli.setup.identity.windows.path.odd = Windows-Pfad hat eine ungerade Byte-Anzahl

journal.cli.setup.identity.windows.platform.mismatch = die Plattform des Benutzerkontos passt nicht zu diesem Windows-Build

journal.cli.setup.identity.wrapper.journal.unsafe = wirksamer Journal-Pfad lässt sich in verwalteten Wrappern nicht sicher darstellen

journal.cli.setup.narrate.artifacts.header = Artefakte:

journal.cli.setup.narrate.artifacts.none = { $indent }keine

journal.cli.setup.narrate.close.finish.unix = Ersteinrichtung abschließen: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = Ersteinrichtung abschließen: { $url }/init

journal.cli.setup.narrate.close.open.unix = dein Journal öffnen: solstone journal open

journal.cli.setup.narrate.close.open.url = dein Journal öffnen: { $url }

journal.cli.setup.narrate.close.skip.service.unix = sobald dein Journal läuft, öffne es mit: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = sobald dein Journal läuft, öffne es unter { $url }

journal.cli.setup.narrate.complete.counts = { $skipped } von { $total } Schritten schon erledigt; { $ran } ausgeführt

journal.cli.setup.narrate.complete.installed = solstone ist installiert.

journal.cli.setup.narrate.complete.set.up = solstone ist eingerichtet.

journal.cli.setup.narrate.model.recovery.direct = die Modellinstallation wurde nicht abgeschlossen. führ { $journal } install-models --variant { $variant } aus, dann { $journal } setup.

journal.cli.setup.narrate.model.recovery.installer = die Modellinstallation wurde nicht abgeschlossen. führ { $journal } install-models --variant { $variant } aus.

journal.cli.setup.narrate.prior.clean.force = solstone journal setup lief zuletzt sauber am { $completed_at }; alle Schritte werden erneut ausgeführt (--force).

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup lief zuletzt sauber am { $completed_at }; der aktuelle Zustand wird geprüft.

journal.cli.setup.narrate.prior.force.hint = Benutze --force, um alle Schritte bedingungslos erneut auszuführen.

journal.cli.setup.narrate.prior.incomplete.header = der letzte Lauf von solstone journal setup am { $started_at } hat diese Schritte unvollständig gelassen:

journal.cli.setup.narrate.prior.incomplete.hint = Ein erneuter Lauf prüft den Zustand und führt unvollständige Schritte erneut aus.

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (fehlgeschlagen)

journal.cli.setup.narrate.sol.keeps.journal = solstone auf diesem Mac hält dieses Journal schon, deshalb hat die Ersteinrichtung keinen Hintergrund-Starter installiert.{ $line_break }Führ solstone journal doctor aus, wenn etwas falsch aussieht.

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name } fehlgeschlagen: { $message }

journal.cli.setup.narrate.step.running = [Schritt { $index }/{ $total }] { $name } läuft...

journal.cli.setup.narrate.step.running.command = [Schritt { $index }/{ $total }] { $name } läuft: { $command }

journal.cli.setup.narrate.step.skipped = [Schritt { $index }/{ $total }] { $name } übersprungen: { $reason }

journal.cli.setup.parser.cwd = aktuelles Verzeichnis konnte nicht bestimmt werden: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } darf nicht leer sein

journal.cli.setup.parser.path.encoding = { $journal_flag } konnte nicht aufgelöst werden: der Pfad ist nicht { $encoding }

journal.cli.setup.parser.path.resolve = { $journal_flag } konnte nicht aufgelöst werden: { $error }

journal.cli.setup.parser.port = { $port_flag } muss in { $range } liegen (war { $value })

journal.cli.setup.parser.sign.in.encoding = Argument { $sign_in_flag }: erwartet { $on_value } oder { $off_value }

journal.cli.setup.parser.sign.in.invalid = Argument { $sign_in_flag }: ungültige Auswahl: { $value } (wähle aus { $choices })

journal.cli.setup.parser.sign.in.repeated = Argument { $sign_in_flag }: darf nicht wiederholt werden

journal.cli.setup.parser.timeout = Argument { $timeout_flag }: ungültiger Ganzzahlwert

journal.cli.setup.parser.unknown = nicht erkannte Argumente

journal.cli.setup.parser.variant = Argument { $variant_flag }: ungültige Auswahl: { $value } (wähle aus { $choices })

journal.cli.setup.path.added = Pfad: ~/.local/bin zum Shell-PATH hinzugefügt

journal.cli.setup.path.added.restart = Pfad: ~/.local/bin zum Shell-PATH hinzugefügt — starte deine Shell neu oder führ 'exec $SHELL -l' aus, damit sie es übernimmt

journal.cli.setup.path.already = Pfad: ~/.local/bin ist schon im PATH

journal.cli.setup.path.manual = Pfad: ~/.local/bin konnte nicht automatisch zum PATH hinzugefügt werden — füge diese Zeile von Hand in deine Shell-rc ein: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = Windows-Pakete stellen solstone direkt bereit; kein POSIX-PATH-Wrapper wurde installiert.

journal.cli.setup.plan.brain = würde den lokalen Anbieter auswählen, wenn dieser Computer das lokale Modell ausführen kann, und ihn initialisieren, sofern nichts dagegensteht

journal.cli.setup.plan.doctor = würde ausführen: { $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = Probelauf der Ersteinrichtung:

journal.cli.setup.plan.heading.explain = Plan der Ersteinrichtung:

journal.cli.setup.plan.identity.admission = Identitätszulassung: würde vor verändernden Schritten der Ersteinrichtung laufen

journal.cli.setup.plan.install.models = würde ausführen: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }Journal: { $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }Modus: { $mode }

journal.cli.setup.plan.model.download.default = { $indent }Modell-Download: kein Zeitlimit der Ersteinrichtung (Vorgabe)

journal.cli.setup.plan.port = { $indent }Port: { $value } ({ $source })

journal.cli.setup.plan.service = würde den Journal-Dienst installieren und starten

journal.cli.setup.plan.skills.journal = würde ausführen: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = würde ausführen: { $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }Quell-Checkout: False

journal.cli.setup.plan.source.checkout.true = { $indent }Quell-Checkout: True

journal.cli.setup.plan.step.header = [Schritt { $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }Variante: { $value } ({ $source })

journal.cli.setup.plan.wrapper.unix = würde verwaltete Wrapper für solstone und journal im Prozess bereitstellen

journal.cli.setup.plan.wrapper.windows = würde die Bereitstellung von POSIX-Wrappern überspringen; das Windows-Paket stellt die Befehle direkt bereit

journal.cli.setup.plan.write.config = würde schreiben: { $path }

journal.cli.setup.prompt.existing.journal = { $path } enthält schon Journaldaten; fortfahren? [y/N]:

journal.cli.setup.prompt.proceed = fortfahren? [y/N]:

journal.cli.setup.retarget.config.unreadable = gespeicherte Journal-Einstellungen konnten nicht gelesen werden: { $error }

journal.cli.setup.retarget.rollback.failed = die Ersteinrichtung ist fehlgeschlagen, und die vorherige gespeicherte Journalbindung konnte nicht wiederhergestellt werden: { $error }

journal.cli.setup.service.restart.exited = Neustart des Dienstes beendet mit { $code }

journal.cli.setup.warning.launcher.ownership = Warnung: Zugehörigkeit des solstone-Starters konnte nicht geprüft werden: { $error }

journal.cli.setup.warning.manifest = Warnung: Manifest der Ersteinrichtung konnte nicht geschrieben werden: { $error }

journal.cli.setup.warning.package.receipt = solstone journal setup: Warnung: Paketbeleg wurde nicht geschrieben: { $error }

journal.cli.setup.wrapper.retired.note = die Befehlszeilenwerkzeuge der älteren Version wurden entfernt; ihre Sicherungen liegen in ~/.local/share/solstone/setup-backups

journal.cli.setup.wrapper.skip.path = die Login-Dateien der Shell wurden unverändert gelassen, weil --skip-path gewählt wurde

journal.cli.think.activity.blocked = Aktivität blockiert

journal.cli.think.activity.body.data = diese Aktivität stammt von einem { $provider }-Training und besteht aus Körperdaten; sie wird nicht weiter verarbeitet.

journal.cli.think.activity.day.missing = Tagesdatei der Aktivität fehlt: { $path }

journal.cli.think.activity.fingerprint.failed = Fingerabdruck der Aktivitätseingaben kann nicht erstellt werden

journal.cli.think.activity.malformed = die Facetten-Deklaration ist fehlerhaft. korrigiere sie und versuch es dann erneut mit { $reactivate_flag }.

journal.cli.think.activity.missing = die Zielfacette fehlt. nach der Wiederherstellung ihrer Deklaration versuch es erneut mit { $reactivate_flag }; sonst ordne das Quellsegment neu ein.

journal.cli.think.activity.muted.blocked = Zielfacette ist stummgeschaltet. hebe die Stummschaltung auf und versuch die blockierte Aktivität erneut mit { $reactivate_flag }.

journal.cli.think.activity.muted.retry = Zielfacette ist stummgeschaltet. hebe die Stummschaltung auf, um die unfertige Aktivitätsverarbeitung fortzusetzen.

journal.cli.think.activity.owner.field.held = die Person, der das Journal gehört, hat das Aktivitätsergebnis gesperrt

journal.cli.think.activity.pending = erneuter Aktivitätsversuch ausstehend

journal.cli.think.activity.read.blocked = Facetten-Deklaration konnte nicht gelesen werden. stell den Zugriff wieder her und versuch die blockierte Aktivität erneut mit { $reactivate_flag }.

journal.cli.think.activity.read.retry = die Facettendeklaration war nicht lesbar. die Aktivität wird automatisch erneut verarbeitet.

journal.cli.think.activity.record.missing = für diese Einordnung gibt es keinen Aktivitätsdatensatz. nach der Korrektur der Deklaration verarbeite das Quellsegment erneut.

journal.cli.think.activity.repair.required = erfordert Reparatur

journal.cli.think.activity.replaced = die Zielfacette wurde ersetzt. ordne das Quellsegment neu ein; ein altes Ergebnis kann nicht auf den Ersatz angewendet werden.

journal.cli.think.activity.retry.identity = Identität der Aktivitätsarbeit stimmt nicht überein

journal.cli.think.activity.retry.kind = keine Aktivitätsarbeit

journal.cli.think.activity.retry.muted = die Facette der Aktivität ist stummgeschaltet

journal.cli.think.activity.routing = korrigiere die Deklaration und verarbeite dann dieses Quellsegment erneut.

journal.cli.think.activity.row.missing = Aktivitätszeile fehlt: { $path }

journal.cli.think.activity.settled = { $facet }/{ $activity } abgeschlossen: diese Aktivität stammt von einem { $provider }-Training und besteht aus Körperdaten; sie wird nicht weiter verarbeitet.

journal.cli.think.activity.state = Aktivitätszustand nicht gespeichert: { $error }

journal.cli.think.activity.state.segment = { $segment }: Aktivitätszustand nicht gespeichert: { $error }

journal.cli.think.activity.work.malformed = fehlerhafte Aktivitätsarbeit: { $path }

journal.cli.think.activity.work.pending = Aktivitätsarbeit ausstehend: { $failures }

journal.cli.think.activity.work.running = die vorherige Aktivitätseingabe läuft noch

journal.cli.think.activity.work.unreadable = Aktivitätsarbeit { $path } kann nicht gelesen werden: { $error }

journal.cli.think.activity.work.version = nicht unterstützte Version der Aktivitätsarbeit

journal.cli.think.argument.integer = Argument { $option }: ungültiger Ganzzahlwert

journal.cli.think.argument.unknown = nicht erkannte Argumente: { $argument }

journal.cli.think.argument.value = Argument { $option }: erwartet ein Argument

journal.cli.think.cancelled = Denken abgebrochen

journal.cli.think.daily.blockers.more = { $names }, +{ $count } mehr

journal.cli.think.daily.incomplete = { $units ->
    [one] { $blockers ->
        [one] { $phase } ({ $units } Tageseinheit nicht abgeschlossen; { $blockers } Segmentblocker bleibt{ $details })
        *[other] { $phase } ({ $units } Tageseinheit nicht abgeschlossen; { $blockers } Segmentblocker bleiben{ $details })
        }
    *[other] { $blockers ->
        [one] { $phase } ({ $units } Tageseinheiten nicht abgeschlossen; { $blockers } Segmentblocker bleibt{ $details })
        *[other] { $phase } ({ $units } Tageseinheiten nicht abgeschlossen; { $blockers } Segmentblocker bleiben{ $details })
        }
    }

journal.cli.think.daily.incomplete.record = { $phase } (nicht abgeschlossene Tageseinheiten: { $units }; verbleibende Segmentblocker: { $blockers }{ $details })

journal.cli.think.daily.inputs.changed = Roheingabe hat sich während der ganztägigen Verarbeitung geändert

journal.cli.think.daily.location.packet = zur Wiederverwendung des Tagesorts fehlt ein gespeichertes Paket

journal.cli.think.daily.location.read = Tagesort konnte nicht gelesen werden

journal.cli.think.daily.snapshot.changed = Tagesnachweis hat sich vor der Vorbereitung geändert

journal.cli.think.daily.snapshot.changed.after = Tagesnachweis oder Kontrakt hat sich während der Vorbereitung geändert

journal.cli.think.daily.snapshot.freeze = Vorbereitung der Tageseingabe: { $error }

journal.cli.think.daily.snapshot.parent = Talent-Wurzel hat kein übergeordnetes Verzeichnis

journal.cli.think.daily.snapshot.removed = Tages-Talent wurde während der Vorbereitung entfernt

journal.cli.think.error = { $command }: { $message }

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.health.day.invalid = ungültiger Tag { $day }; erwartet { $date_format }

journal.cli.think.health.directory = Verzeichnis { $path } kann nicht gelesen werden: { $detail }

journal.cli.think.health.marker = Fehler des Zustands-Markers: { $detail }

journal.cli.think.health.marker.atomic = Zustands-Marker konnte nicht veröffentlicht werden: { $error }

journal.cli.think.health.marker.fingerprint = Fingerabdruck des Zustands-Markers konnte nicht gelesen werden: { $detail }

journal.cli.think.health.marker.io = E/A des Zustands-Markers bei { $path } fehlgeschlagen: { $error }

journal.cli.think.health.marker.lock = Sperre des Zustands-Markers fehlgeschlagen: { $error }

journal.cli.think.health.marker.malformed = Zustands-Marker ist fehlerhaft: { $path }

journal.cli.think.health.marker.stream = Zustands-Marker des Datenstroms ist fehlerhaft

journal.cli.think.health.metadata = Dateimetadaten { $path } können nicht gelesen werden: { $detail }

journal.cli.think.health.progress.unreadable = Segmentfortschritt enthält unlesbare Datensätze

journal.cli.think.health.read = E/A-Fehler des Journals: { $detail }

journal.cli.think.health.source = Fehler der Zustandsprotokoll-Quelle: { $detail }

journal.cli.think.help = Verwendung: { $syntax }

journal.cli.think.host.sense.missing = gehosteter Sense-Executor ist nicht verfügbar

journal.cli.think.intent.gone = destruktive Anfrage wartet nicht mehr

journal.cli.think.log.activity.join = { $command }: verspätetes Segment { $day }/{ $segment } wurde in seine offene Aktivität aufgenommen

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } bringt den laufenden Aktivitätszustand nicht voran

journal.cli.think.log.activity.replay = { $command }: spätes Segment { $day }/{ $segment } wird mit dem Tag seines Datenstroms erneut verarbeitet

journal.cli.think.log.activity.turn = Aktivitätszustand von { $stream } wird fortgeschrieben, ohne an der Reihe zu sein: { $error }

journal.cli.think.log.budget = Denkergebnis überschreitet die zulässige Größe eines Betriebsprotokolleintrags

journal.cli.think.log.cadence.read = Kadenzzustand konnte nicht geladen werden: { $error }

journal.cli.think.log.cadence.set.aside = Kadenzzustand konnte nicht geladen werden: beschädigtes Artefakt beiseitegelegt

journal.cli.think.log.daily.search = Sucharbeit konnte vor dem täglichen Denken nicht untersucht werden: { $error }

journal.cli.think.log.day.format = Tag muss { $date_format } sein

journal.cli.think.log.day.local = ungültiger lokaler Tag

journal.cli.think.log.display.metadata = Anzeigemetadaten für { $path } konnten nicht gespeichert werden: { $error }

journal.cli.think.log.failed = Denk-Laufprotokoll { $path } fehlgeschlagen: { $detail }

journal.cli.think.log.failure.lock = Fehlersperre des Denk-Laufprotokolls ist ungültig geworden

journal.cli.think.log.held.release = das zurückgehaltene Talent { $name } konnte für { $segment } nicht freigegeben werden: { $error }

journal.cli.think.log.lock = Sperre des Denk-Laufprotokolls ist ungültig geworden

journal.cli.think.log.name.answers = Namensantworten: { $answers } geändert, { $judged } Aktivitäten erneut beurteilt, { $changed } geändert, { $waiting } wartend

journal.cli.think.log.provider = { $left ->
    [one] der Anbieter fürs Denken ist nicht verfügbar; { $left } Segment wartet auf den nächsten Lauf
    *[other] der Anbieter fürs Denken ist nicht verfügbar; { $left } Segmente warten auf den nächsten Lauf
    }

journal.cli.think.log.provider.record = der Anbieter fürs Denken ist nicht verfügbar; { $left } Segmente warten auf den nächsten Lauf

journal.cli.think.log.reconciliation = Abstimmung des erneuten Versuchs fehlgeschlagen: { $error }

journal.cli.think.log.segment.turn = Denken für { $day }/{ $segment }, ohne an der Reihe zu sein: { $error }

journal.cli.think.log.work.discovery = work discovery: pass took { $elapsed } ms over { $inspected } of { $days } days; ranked { $handed } tasks for the queue

journal.cli.think.markdown.entities = Sense-Entitäten

journal.cli.think.markdown.entity = { $kind } — { $name } (Rolle={ $role }, Quelle={ $source }) — { $context }

journal.cli.think.markdown.object.both = { $frames ->
    [one] { $photos ->
        [one] { $class }: in { $frames } Bildschirmbild und { $photos } Foto
        *[other] { $class }: in { $frames } Bildschirmbild und { $photos } Fotos
        }
    *[other] { $photos ->
        [one] { $class }: in { $frames } Bildschirmbildern und { $photos } Foto
        *[other] { $class }: in { $frames } Bildschirmbildern und { $photos } Fotos
        }
    }

journal.cli.think.markdown.object.both.maximum = { $frames ->
    [one] { $photos ->
        [one] { $class }: in { $frames } Bildschirmbild und { $photos } Foto, bis zu { $most } auf einmal
        *[other] { $class }: in { $frames } Bildschirmbild und { $photos } Fotos, bis zu { $most } auf einmal
        }
    *[other] { $photos ->
        [one] { $class }: in { $frames } Bildschirmbildern und { $photos } Foto, bis zu { $most } auf einmal
        *[other] { $class }: in { $frames } Bildschirmbildern und { $photos } Fotos, bis zu { $most } auf einmal
        }
    }

journal.cli.think.markdown.object.frames = { $frames ->
    [one] { $class }: in { $frames } Bildschirmbild
    *[other] { $class }: in { $frames } Bildschirmbildern
    }

journal.cli.think.markdown.object.frames.maximum = { $frames ->
    [one] { $class }: in { $frames } Bildschirmbild, bis zu { $most } auf einmal
    *[other] { $class }: in { $frames } Bildschirmbildern, bis zu { $most } auf einmal
    }

journal.cli.think.markdown.object.photos = { $photos ->
    [one] { $class }: in { $photos } Foto
    *[other] { $class }: in { $photos } Fotos
    }

journal.cli.think.markdown.object.photos.maximum = { $photos ->
    [one] { $class }: in { $photos } Foto, bis zu { $most } auf einmal
    *[other] { $class }: in { $photos } Fotos, bis zu { $most } auf einmal
    }

journal.cli.think.markdown.objects = Objekte

journal.cli.think.markdown.partial.counts = Ausgelassen: { $details }

journal.cli.think.markdown.partial.input = Ausgelassen: Ein Teil der Eingabe passte nicht. Dieses Ergebnis wurde aus einem Teil der Eingabe geschrieben.

journal.cli.think.markdown.partial.story = Diese Geschichte und alles mit ihr Gespeicherte wurde aus einem Teil der Aktivität geschrieben, nicht aus der ganzen.

journal.cli.think.markdown.quotes = Zitate

journal.cli.think.markdown.sense.entities = ### Entitäten

journal.cli.think.markdown.sense.facets = ### Facetten

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **Sprecher:** { $names }

journal.cli.think.markdown.speaker = Sprecher { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · Terminal

journal.cli.think.markdown.terminal.notice = Text aus deinem Terminal. er zeigt, was sichtbar war, nicht was du gelesen, getippt oder getan hast. Passwörter und andere Geheimnisse werden nach Möglichkeit maskiert; was du aus Bildschirmbeschreibungen auslässt, wird aus diesem Text nicht entfernt.

journal.cli.think.markdown.topics = Themen

journal.cli.think.outcome.completed = { $command }: { $count } abgeschlossen

journal.cli.think.outcome.failed = { $command }: { $count } fehlgeschlagen

journal.cli.think.phase.daily.prerequisites = die tägliche Arbeit wartet auf ihre Segmentvoraussetzungen

journal.cli.think.phase.exit = Exit-Code { $code }

journal.cli.think.phase.segment.prerequisites = Segmentvoraussetzungen haben sich geändert

journal.cli.think.plan.activity.count = Segmente: { $segments }

journal.cli.think.plan.activity.empty = Keine Agenten passen zum Aktivitätstyp '{ $kind }'

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] Tag { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (Aktualisierung)
    *[ordinary] Tag { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
    }

journal.cli.think.plan.activity.missing = Aktivität nicht gefunden: { $activity } in der Facette '{ $facet }' am { $day }

journal.cli.think.plan.activity.type = Typ:     { $kind }

journal.cli.think.plan.cadence = Tag { $day } — Kadenzagenten

journal.cli.think.plan.cadence.fire = { $segments ->
    [one] { $activities ->
        [one] Auslösung  { $name } — Fenster: { $segments } Segment, { $activities } Aktivität
        *[other] Auslösung  { $name } — Fenster: { $segments } Segment, { $activities } Aktivitäten
        }
    *[other] { $activities ->
        [one] Auslösung  { $name } — Fenster: { $segments } Segmente, { $activities } Aktivität
        *[other] Auslösung  { $name } — Fenster: { $segments } Segmente, { $activities } Aktivitäten
        }
    }

journal.cli.think.plan.cadence.fire.record = Auslösung  { $name } — Fenster: Segmente: { $segments }, Aktivitäten: { $activities }

journal.cli.think.plan.cadence.idle = no-op { $name } — keine neue Arbeit seit dem letzten Kadenzlauf

journal.cli.think.plan.cadence.skip = überspringen  { $name } — Intervall noch nicht abgelaufen ({ $seconds } s < { $minutes } min)

journal.cli.think.plan.day = Tag { $day }

journal.cli.think.plan.day.refresh = Tag { $day } (Aktualisierung)

journal.cli.think.plan.day.segment = Tag { $day } Segment { $segment }

journal.cli.think.plan.day.segment.refresh = Tag { $day } Segment { $segment } (Aktualisierung)

journal.cli.think.plan.empty.cadence = Keine Prompts für den Zeitplan: { $cadence }

journal.cli.think.plan.empty.weekly = Keine Prompts für den Zeitplan: { $weekly }

journal.cli.think.plan.flush = Tag { $day } { $flush_flag } Segment { $segment }

journal.cli.think.plan.flush.empty = Keine für den Segmentabschluss geeigneten Agenten

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] gen  { $name }
    *[agent] Agent  { $name }
    }

journal.cli.think.plan.idle = Segmente im Leerlauf: nur Stubs schreiben (außer bei { $refresh_flag })

journal.cli.think.plan.orchestrator = Sense-Orchestrator (linear):

journal.cli.think.plan.post.indexer = Nachphase: { $command }

journal.cli.think.plan.post.stats = Nachphase: { $command }

journal.cli.think.plan.pre = Vorphase:  { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = Priorität { $priority }:

journal.cli.think.plan.reprocess = { $count ->
    [one] Tag { $day } — { $count } Segment erneut verarbeiten
    *[other] Tag { $day } — { $count } Segmente erneut verarbeiten
    }

journal.cli.think.plan.reprocess.record = Tag { $day } — { $count } Segmente erneut verarbeiten

journal.cli.think.plan.schedule.empty = Keine Prompts für den Zeitplan: { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) Datenstrom={ $stream }

journal.cli.think.plan.skip = überspringen { $name } — keine Aktivität: { $facets }

journal.cli.think.plan.state = Zustandsmaschine der Aktivität: Aktualisierungen je Segment

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (vorhanden) — immer, wenn nicht im Leerlauf
    [new] { $step }. { $name } ({ $kind }/{ $format }) (neu) — immer, wenn nicht im Leerlauf
    *[plain] { $step }. { $name } ({ $kind }/{ $format }) — immer, wenn nicht im Leerlauf
    }

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (vorhanden) — bei einem Transkript von Gesprochenem (sperrt das Segment nie)
    [new] { $step }. { $name } ({ $kind }/{ $format }) (neu) — bei einem Transkript von Gesprochenem (sperrt das Segment nie)
    *[plain] { $step }. { $name } ({ $kind }/{ $format }) — bei einem Transkript von Gesprochenem (sperrt das Segment nie)
    }

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (vorhanden) — wenn { $recommend_screen_record }
    [new] { $step }. { $name } ({ $kind }/{ $format }) (neu) — wenn { $recommend_screen_record }
    *[plain] { $step }. { $name } ({ $kind }/{ $format }) — wenn { $recommend_screen_record }
    }

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (vorhanden) — verpflichtend
    [new] { $step }. { $name } ({ $kind }/{ $format }) (neu) — verpflichtend
    *[plain] { $step }. { $name } ({ $kind }/{ $format }) — verpflichtend
    }

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (vorhanden), bei Audio-Einbettungen
    [new] { $step }. { $name } ({ $kind }/{ $format }) (neu), bei Audio-Einbettungen
    *[plain] { $step }. { $name } ({ $kind }/{ $format }), bei Audio-Einbettungen
    }

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] gen  { $name }/{ $facet } (vorhanden)
    [generator_new] gen  { $name }/{ $facet } (neu)
    [generator_plain] gen  { $name }/{ $facet }
    [agent_existing] Agent  { $name }/{ $facet } (vorhanden)
    [agent_new] Agent  { $name }/{ $facet } (neu)
    *[agent_plain] Agent  { $name }/{ $facet }
    }

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] gen  { $name } (vorhanden)
    [generator_new] gen  { $name } (neu)
    [generator_plain] gen  { $name }
    [agent_existing] Agent  { $name } (vorhanden)
    [agent_new] Agent  { $name } (neu)
    *[agent_plain] Agent  { $name }
    }

journal.cli.think.plan.total = { $total ->
    [one] Gesamt: { $total } Agent
    *[other] Gesamt: { $total } Agenten
    }

journal.cli.think.plan.total.record = Gesamt: { $total } Agenten

journal.cli.think.plan.weekly = Tag { $day } — Wochenagenten

journal.cli.think.preflight.disk = Auf dem Laufwerk deines Journals ist kein Platz mehr ({ $detail }). Gib dort Platz frei und starte dein Journal neu.

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }; nutze den betreuten Pfad oder beende diesen Prozess sauber

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }; nutze den betreuten Pfad oder beende den aktuellen Prozess sauber

journal.cli.think.priority.environment = ungültige Arbeitspriorität: { $error }

journal.cli.think.priority.syntax = ungültige Arbeitspriorität; Stufe 1–6 und eine Quellzeit erwartet

journal.cli.think.repair.segment.missing = Reparatursegment fehlt

journal.cli.think.reprocess.record = Ergebnis erneuter Verarbeitung konnte nicht aufgezeichnet werden: { $error }

journal.cli.think.retry.activity.changed = Berechtigung zum erneuten Aktivitätsversuch geändert

journal.cli.think.retry.activity.released = Aktivität ist nicht mehr beiseitegelegt

journal.cli.think.retry.daily.changed = Berechtigung zum erneuten Tagesversuch geändert

journal.cli.think.retry.daily.missing = Tagesberechtigung fehlt

journal.cli.think.retry.daily.released = Tageseinheit ist nicht mehr zurückgehalten

journal.cli.think.retry.daily.terminal.missing = täglicher Abschlussdatensatz fehlt

journal.cli.think.retry.daily.unresolved = erneuter Tagesversuch ist noch ungeklärt

journal.cli.think.retry.daily.unused = der tägliche Schreibprozess hat die Berechtigung zum erneuten Versuch nicht verbraucht

journal.cli.think.retry.day.mismatch = Tag des erneuten Versuchs stimmt nicht überein

journal.cli.think.retry.evidence.missing = Nachweis für den erneuten Versuch fehlt

journal.cli.think.retry.permission.changed = Berechtigung zum erneuten Versuch geändert

journal.cli.think.retry.raw.coordinate.invalid = ungültige native Koordinate des erneuten Versuchs

journal.cli.think.retry.raw.coordinate.utf8 = Koordinate des erneuten Versuchs ist nicht UTF-8

journal.cli.think.retry.raw.fingerprint.invalid = Fingerabdruck der nativen Fehlereingabe ist fehlerhaft

journal.cli.think.retry.raw.handler.missing = nativer Fehler hat keinen Handler

journal.cli.think.retry.raw.header.incomplete = Header der nativen Verarbeitung ist unvollständig

journal.cli.think.retry.raw.header.kind = Header der nativen Verarbeitung ist kein Objekt

journal.cli.think.retry.raw.kind = keine native Analyse

journal.cli.think.retry.raw.parent.missing = native Ausgabe hat kein übergeordnetes Verzeichnis

journal.cli.think.retry.raw.permission.unused = der native Schreibprozess hat die Berechtigung zum erneuten Versuch nicht verbraucht

journal.cli.think.retry.raw.receipt.changed = nativer Abschlussbeleg geändert

journal.cli.think.retry.raw.receipt.missing = nativer Abschlussbeleg fehlt

journal.cli.think.retry.raw.receipt.unpublished = der native Schreibprozess hat den Abschlussbeleg dieses erneuten Versuchs nicht veröffentlicht

journal.cli.think.retry.raw.receipt.unreadable = nativer Abschlussbeleg ist nicht lesbar

journal.cli.think.retry.raw.record.malformed = nativer Verarbeitungsdatensatz ist fehlerhaft

journal.cli.think.retry.raw.released = native Ausgabe ist nicht mehr zurückgehalten

journal.cli.think.retry.raw.schema.unknown = natives Verarbeitungsschema wird nicht erkannt

journal.cli.think.retry.raw.source.invalid = nativer Fehler hat keinen sicheren Quelldateinamen

journal.cli.think.retry.raw.source.mismatch = Quelle und Ausgabe des nativen Fehlers stimmen nicht überein

journal.cli.think.retry.segment.changed = Berechtigung für den erneuten Versuch am Segment geändert

journal.cli.think.retry.talent.disabled = zurückgehaltenes Talent ist nicht mehr aktiviert

journal.cli.think.retry.talent.dispatch = zurückgehaltenes Talent konnte nicht zur Ausführung übergeben werden

journal.cli.think.retry.talent.segment.missing = Segment existiert nicht mehr

journal.cli.think.retry.talent.skipped = zurückgehaltenes Talent konnte nicht erneut ausgeführt werden

journal.cli.think.routing.log.malformed = Weiterleitungswiederherstellung ist aus fehlerhaften Zustandsprotokollen nicht lesbar

journal.cli.think.routing.source.invalid = aufbewahrte Weiterleitungsquelle ist ungültig

journal.cli.think.segment.ambiguous = { $count ->
    [one] Segment { $day }/{ $segment } nicht eindeutig: { $count } Datenstrom hat diesen Namen
   *[other] Segment { $day }/{ $segment } nicht eindeutig: { $count } Datenströme haben diesen Namen
    }

journal.cli.think.sense.complete = Stapelverarbeitung abgeschlossen

journal.cli.think.sense.config.concurrency = sense: ungültig { $handler }.{ $setting }; Vorgabe ist 1

journal.cli.think.sense.config.read = sense: Journal-Konfiguration nicht verfügbar: { $error }

journal.cli.think.sense.config.runtime = sense: ungültig { $handler }.{ $setting }; Vorgabe ist { $seconds } s

journal.cli.think.sense.conflict = { $sense_batch_flag } ist nicht vereinbar mit { $options }

journal.cli.think.sense.day = { $sense_batch_flag } erfordert { $day_flag }

journal.cli.think.sense.day.missing = Tagesverzeichnis nicht gefunden: { $path }

journal.cli.think.sense.deferred = { $quantity ->
    [one] Stapelverarbeitung zurückgestellt: { $deferred } von { $ran } Handler wartet; ausstehende Dateien werden erneut verarbeitet
    *[other] Stapelverarbeitung zurückgestellt: { $deferred } von { $ran } Handlern warten; ausstehende Dateien werden erneut verarbeitet
    }

journal.cli.think.sense.dry.empty = Keine unverarbeiteten Dateien gefunden

journal.cli.think.sense.dry.would.process = { $quantity ->
    [one] würde { $count } Datei verarbeiten ({ $breakdown }):
    *[other] würde { $count } Dateien verarbeiten ({ $breakdown }):
    }

journal.cli.think.sense.error.delete = { $path } konnte nicht gelöscht werden: { $error }

journal.cli.think.sense.error.deleted.dirty = erneute Verarbeitung entfernte { $path }; Tag { $day } konnte nicht dauerhaft als geändert markiert werden: { $detail }

journal.cli.think.sense.error.failed = { $failed } von { $ran } Ausführungen fehlgeschlagen

journal.cli.think.sense.error.held = sense-Stapel-Lease für Tag { $day } wird von einem anderen Prozess gehalten

journal.cli.think.sense.error.join = Sense-Worker wurde nicht sauber beendet

journal.cli.think.sense.error.lease = Fehler der sense-Stapel-Lease: { $error }

journal.cli.think.sense.error.runtime = Stapel-callosum-Laufzeitumgebung nicht verfügbar

journal.cli.think.sense.error.scan = { $path } konnte nicht durchsucht werden: { $error }

journal.cli.think.sense.error.timeout = Zeitüberschreitung des sense-Stapels nach { $duration }

journal.cli.think.sense.files = { $quantity ->
    [one] { $count } noch zu verarbeitende Datei gefunden ({ $extensions })
    *[other] { $count } noch zu verarbeitende Dateien gefunden ({ $extensions })
    }

journal.cli.think.sense.interrupted.write = { $event }-Ereignis konnte nicht in { $path } aufgezeichnet werden: { $error }

journal.cli.think.sense.lease.skip = Sense-Stapel-Lease für Tag { $day } ist belegt; Durchlauf wird übersprungen

journal.cli.think.sense.nothing = Keine unverarbeiteten Dateien in { $path } gefunden

journal.cli.think.sense.priority.encoding = { $variable } enthält ungültiges UTF-8

journal.cli.think.sense.processing.day = { $quantity ->
    [one] Dateien von Tag { $day } werden mit { $jobs } parallelem Auftrag verarbeitet
    *[other] Dateien von Tag { $day } werden mit { $jobs } parallelen Aufträgen verarbeitet
    }

journal.cli.think.sense.processing.segment = { $quantity ->
    [one] Dateien von Tag { $day } (Segment: { $segment }) werden mit { $jobs } parallelem Auftrag verarbeitet
    *[other] Dateien von Tag { $day } (Segment: { $segment }) werden mit { $jobs } parallelen Aufträgen verarbeitet
    }

journal.cli.think.sense.refused = sense-Stapel abgelehnt: { $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
    [one] { $count } Ausgabedatei gelöscht
    *[other] { $count } Ausgabedateien gelöscht
    }

journal.cli.think.sense.reprocess.deleted.file = gelöscht: { $path }

journal.cli.think.sense.reprocess.dry.empty = keine Dateien zum Löschen

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
    [one] würde { $count } Ausgabedatei löschen:
    *[other] würde { $count } Ausgabedateien löschen:
    }

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
    [one] { $count } Transkript behalten, das erstellt wurde, bevor "andere Stimmen auslassen" an war: schalte die Einstellung aus, um dieses Transkript erneut zu verarbeiten
    *[other] { $count } Transkripte behalten, die erstellt wurden, bevor "andere Stimmen auslassen" an war: schalte die Einstellung aus, um sie erneut zu verarbeiten
    }

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
    [one] { $count } Ausgabedatei behalten, die erstellt wurde, während "andere Stimmen auslassen" an war: sie wird nicht erneut verarbeitet
    *[other] { $count } Ausgabedateien behalten, die erstellt wurden, während "andere Stimmen auslassen" an war: sie werden nicht erneut verarbeitet
    }

journal.cli.think.sense.retry.changed = Eingaben für den nativen Wiederholungsversuch geändert

journal.cli.think.sense.retry.handler = unbekannter Handler für den nativen Wiederholungsversuch

journal.cli.think.sense.retry.kind = erneuter Versuch ist keine native Analyse

journal.cli.think.sense.retry.mismatch = nativer Fehlerhandler stimmt nicht mit seiner Quelle überein

journal.cli.think.sense.worker.authority = Startberechtigung von { $handler } wurde nicht verwaltet

journal.cli.think.sense.worker.deferred = zurückgestellt (Exit { $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } Exit { $code }

journal.cli.think.sense.worker.failed = fehlgeschlagen (Exit { $code })

journal.cli.think.sense.worker.launch = Start von { $handler } fehlgeschlagen

journal.cli.think.sense.worker.launch.failed = sense: Start von { $handler } fehlgeschlagen: { $error }

journal.cli.think.sense.worker.log.tail = sense: Handler-Diagnose log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: Handler-Diagnose log={ $log } nicht lesbar: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } endete mit Code 0 und unfertiger Ausgabe (Analyseausgabe unvollständig): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } endete mit Code 0 ohne reguläre Ausgabedatei: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } endete mit Code 0 und unfertiger Ausgabe ({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } endete mit Code 0 ohne lesbare Ausgabe { $path }: { $error }

journal.cli.think.sense.worker.pool = Pool von { $handler } nicht verfügbar

journal.cli.think.sense.worker.program.executable = { $handler }-Dispatcher: current_exe fehlgeschlagen: { $error }

journal.cli.think.sense.worker.program.missing = { $handler }-Dispatcher fehlt: { $path }

journal.cli.think.sense.worker.program.nonexecutable = { $handler }-Dispatcher ist nicht ausführbar: { $path }

journal.cli.think.sense.worker.program.nonregular = { $handler }-Dispatcher ist keine Datei: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: Prozessbaum nicht vollständig beendet handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: verwaltete Beendigung fehlgeschlagen handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler } watchdog_timeout nach { $seconds } s

journal.cli.think.sense.worker.watchdog = Watchdog oder Warten auf den Prozess fehlgeschlagen

journal.cli.think.settle.save = Festschreibungszustand der Aktivität nicht gespeichert: { $error }

journal.cli.think.updated.capability = Aufholen auf dieser Plattform nicht verfügbar

journal.cli.think.updated.conflict = { $updated_flag } ist nicht vereinbar mit { $options }

journal.cli.think.updated.io = E/A-Fehler beim Aufholen unter { $path }: { $error }

journal.cli.think.updated.marker = Fehler des Aufhol-Markers: { $error }

journal.cli.think.updated.path = Fehler im Journal-Pfad fürs Aufholen: { $error }

journal.cli.think.updated.state = Aufholzustand ist fehlerhaft: { $detail }

journal.cli.think.usage.error = Verwendung: { $syntax }{ $line_break }{ $command }: Fehler: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } ist nicht vereinbar mit { $segment_flag }, { $segments_flag } und { $flush_flag }

journal.cli.think.validation.activity.requires.day = { $activity_flag } erfordert { $day_flag }

journal.cli.think.validation.activity.requires.facet = { $activity_flag } erfordert { $facet_flag }

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } ist nicht vereinbar mit { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag } und { $weekly_flag }

journal.cli.think.validation.daily.only = { $daily_only_flag } erfordert { $day_flag } und lässt sich nicht mit einem anderen Denkmodus kombinieren

journal.cli.think.validation.facet.requires.activity = { $facet_flag } erfordert { $activity_flag }

journal.cli.think.validation.flush.incompatible = { $flush_flag } ist nicht vereinbar mit { $segments_flag } und { $refresh_flag }

journal.cli.think.validation.flush.requires.segment = { $flush_flag } erfordert { $segment_flag }

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0 ist nicht vereinbar mit { $segments_flag } mit mehreren Workern; setze { $jobs_flag } auf eine positive Grenze oder { $segment_workers_flag } 1

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } lässt sich nicht mit { $activity_flag } kombinieren

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } ist nicht vereinbar mit { $refresh_flag }

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } erfordert { $activity_flag }

journal.cli.think.validation.repair.segment = { $repair_segment_flag } erfordert { $day_flag } und { $segment_flag } und lässt sich nicht mit einem anderen Denkmodus kombinieren

journal.cli.think.validation.retry.unit = { $retry_unit_flag } erfordert { $day_flag } und { $retry_cause_flag } ohne einen anderen Denkmodus

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } muss zwischen 1 und 32 liegen

journal.cli.think.validation.segments.incompatible = { $segments_flag } ist nicht vereinbar mit { $segment_flag } und { $facet_flag }

journal.cli.think.validation.settle.incompatible = { $settle_flag } ist nicht vereinbar mit { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag } und { $cadence_flag }

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } ist nicht vereinbar mit { $segment_flag }, { $segments_flag }, { $activity_flag } und { $flush_flag }

journal.cli.think.validation.work.intent = { $work_intent_flag } erfordert einen Tageslauf von Grund auf

journal.cli.think.wait.cortex = Warten auf cortex fehlgeschlagen: { $error }

journal.cli.think.wait.failed = Warten fehlgeschlagen: { $error }

journal.cli.transcribe.audio.directory = Audiodatei muss in einem Segmentverzeichnis ({ $pattern }) liegen, aber übergeordnetes Verzeichnis ist: { $parent }

journal.cli.transcribe.audio.format = Nicht unterstütztes Audioformat: { $extension }. Unterstützte Formate: { $formats }

journal.cli.transcribe.audio.missing = Audiodatei nicht gefunden.{ $line_break }  Absoluter Suchpfad:       { $absolute }{ $line_break }  Suchpfad relativ zum Journal: { $relative }

journal.cli.transcribe.backend.choice = Argument { $backend_flag }: ungültige Auswahl: '{ $backend }' (wähle aus { $choices })

journal.cli.transcribe.backend.duplicate = Argument { $backend_flag }: darf nur einmal angegeben werden

journal.cli.transcribe.batch.day = { $count ->
    [one] { $verb }: { $count } Tag konnte nicht gelesen werden
   *[other] { $verb }: { $count } Tage konnten nicht gelesen werden
    }

journal.cli.transcribe.batch.day.record = { $verb }: { $count } Tage konnten nicht gelesen werden

journal.cli.transcribe.batch.failed = Transkription: { $failed } fehlgeschlagen

journal.cli.transcribe.claim.input.cancelled = Überprüfung der Verarbeitungseingabe abgebrochen

journal.cli.transcribe.claim.input.changed.commit = Verarbeitungseingabe hat sich vor der Veröffentlichung geändert

journal.cli.transcribe.claim.input.changed.open = Verarbeitungseingabe hat sich beim Öffnen geändert

journal.cli.transcribe.claim.input.changed.read = Verarbeitungseingabe hat sich beim Lesen geändert

journal.cli.transcribe.claim.input.no.attempt = für die Eingabe fehlt ein Versuch zur Ausgabeerzeugung

journal.cli.transcribe.claim.input.not.file = Verarbeitungseingabe ist keine reguläre Datei

journal.cli.transcribe.claim.lock.invalid = ungültiger dauerhafter Sperreintrag { $name }

journal.cli.transcribe.claim.lock.missing = übergeordnetes Verzeichnis der dauerhaften Sperre fehlt: { $path }

journal.cli.transcribe.claim.lock.mode = dauerhafter Sperreintrag hat Modus { $mode }, erwartet 600: { $path }

journal.cli.transcribe.claim.lock.namespace = dauerhafter Sperreintrag hat sich beim Erwerb geändert: { $path }

journal.cli.transcribe.claim.lock.parent.changed = übergeordnetes Verzeichnis der dauerhaften Sperre hat sich beim Erwerb geändert: { $path }

journal.cli.transcribe.claim.parent.missing = übergeordnetes Verzeichnis fehlt

journal.cli.transcribe.claim.root.absent = Journal-Wurzel existiert nicht

journal.cli.transcribe.claim.root.absolute = Pfad zum Journal-Wurzelverzeichnis muss absolut sein

journal.cli.transcribe.claim.root.ancestor = ein Oberverzeichnis der kanonischen Journal-Wurzel ist nicht UTF-8

journal.cli.transcribe.claim.root.canonical.absolute = kanonische Journal-Wurzel ist nicht absolut

journal.cli.transcribe.claim.root.changed = Journal-Quelle hat sich beim Öffnen geändert

journal.cli.transcribe.claim.root.component = kanonische Journal-Wurzel hat keine letzte Komponente

journal.cli.transcribe.claim.root.directory = Journal-Wurzel ist kein Verzeichnis

journal.cli.transcribe.claim.root.invalid = ungültige Journal-Wurzel { $path }: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = nicht unterstützte Journal-Wurzel { $path }: { $detail }

journal.cli.transcribe.claim.segment.not.covered = Segment ist nicht von diesen Ausgabeversuchen abgedeckt

journal.cli.transcribe.claim.target.name = Name des Sperrziels fehlt

journal.cli.transcribe.config.backend = ungültiger Wert für { $key } in der Journal-Konfiguration; wähle aus: { $backends }

journal.cli.transcribe.error.asset.absent = nicht leeres Modell-Asset { $asset } konnte nicht gefunden werden; gesucht in { $paths }

journal.cli.transcribe.error.asset.digest = Modell-Asset { $asset } unter { $path } hat { $code_sha256 } { $actual }, erwartet { $expected }

journal.cli.transcribe.error.asset.executable = aktuelle Programmdatei konnte nicht ermittelt werden: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } stellt das nicht leere Modell-Asset { $asset } nicht bereit

journal.cli.transcribe.error.audio.budget = Grenze von { $limit } dekodierten Abtastwerten für { $path } überschritten

journal.cli.transcribe.error.audio.corrupt = beschädigte Audioeingabe { $path }: { $detail }

journal.cli.transcribe.error.audio.empty = Audioeingabe ist leer: { $path }

journal.cli.transcribe.error.audio.ffmpeg = { $code_ffmpeg }-Fehler für { $path }: { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
    [one] { $flushed ->
        [one] Resampler-Puffer für { $path } nach { $iterations } Durchlauf nicht vollständig geleert ({ $flushed } Abtastwert ausgegeben; { $remaining } noch im Puffer)
        *[other] Resampler-Puffer für { $path } nach { $iterations } Durchlauf nicht vollständig geleert ({ $flushed } Abtastwerte ausgegeben; { $remaining } noch im Puffer)
    }
    *[other] { $flushed ->
        [one] Resampler-Puffer für { $path } nach { $iterations } Durchläufen nicht vollständig geleert ({ $flushed } Abtastwert ausgegeben; { $remaining } noch im Puffer)
        *[other] Resampler-Puffer für { $path } nach { $iterations } Durchläufen nicht vollständig geleert ({ $flushed } Abtastwerte ausgegeben; { $remaining } noch im Puffer)
    }
}

journal.cli.transcribe.error.audio.io = { $code_i_o }-Fehler für { $path }: { $error }

journal.cli.transcribe.error.audio.sample.rate = ungültige { $code_wav }-Abtastrate: { $rate }

journal.cli.transcribe.error.audio.samples = keine Audio-Abtastwerte aus { $path } dekodiert

journal.cli.transcribe.error.audio.sidecar.create = { $code_f32le }-Sidecar { $path } kann nicht erstellt werden: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = { $code_f32le }-Sidecar { $path } kann nicht mit dem Datenträger synchronisiert werden: { $error }

journal.cli.transcribe.error.audio.sidecar.write = { $code_f32le }-Sidecar { $path } kann nicht geschrieben werden: { $error }

journal.cli.transcribe.error.audio.stream = kein Audio-Datenstrom in { $path }

journal.cli.transcribe.error.audio.wav.size = { $samples ->
    [one] WAV-Daten sind für ein { $riff_u32 }-Feld zu groß: { $samples } Abtastwert
   *[other] WAV-Daten sind für ein { $riff_u32 }-Feld zu groß: { $samples } Abtastwerte
    }

journal.cli.transcribe.error.backend.memory = kein nutzbares { $code_stt }-Backend (verfügbarer Arbeitsspeicher: { $available }, lokale Untergrenze: { $floor })

journal.cli.transcribe.error.backend.platform = { $code_stt }-Backend ist auf dieser Host-Plattform nicht verfügbar: { $backend }

journal.cli.transcribe.error.cancelled = eingebettete Transkription vor der Veröffentlichung abgebrochen

journal.cli.transcribe.error.claim = Transkription für { $path } konnte nicht exklusiv übernommen werden: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = vertrauliche Audioverarbeitung ist deaktiviert

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = vertraulicher Verarbeitungsweg blockiert { $code_stt }-Backend { $backend }; Roh-Audio muss lokal bleiben

journal.cli.transcribe.error.confidential.failure = vertrauliche Transkription { $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = { $code_stt } (gehostet) hat { $code_http } { $status } zurückgegeben

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = { $code_stt } (gehostet) hat { $code_http } 401 zurückgegeben

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = Zulassungsprüfung für vertrauliche Verarbeitung fehlgeschlagen

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = der vertrauliche Attestierungskanal ist nicht bereit

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = der vertrauliche Endpoint hat keine Zugangsdaten

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = die vertrauliche Lane hat keinen vertraulichen { $code_byo }-Endpoint

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = die vertrauliche Lane ist nicht mehr aktiv

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = ein Worteintrag war leer

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = einem Worteintrag fehlte ein erforderlicher Schlüssel

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = einem Worteintrag fehlte `end`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = einem Worteintrag fehlte `start`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = einem Worteintrag fehlte `word`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = ein Worteintrag war kein Objekt

journal.cli.transcribe.error.confidential.word.contract = Antwort von { $code_stt } (gehostet) hat den ausführlichen { $code_json }-Vertrag verletzt: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = Antwort hatte kein Wörter-Array

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = Antwort hatte Text, aber keine Wort-Zeitangaben

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = Antwort war kein Objekt

journal.cli.transcribe.error.confidential.word.response.was.not.json = Antwort war nicht { $code_json }

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = Feld `{ $key }` des Wortes war keine endliche Zahl (gefunden: { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = Helfer-{ $code_json } war kein Objekt

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = Helfer-Antwort: { $key } ist ungültig

journal.cli.transcribe.error.coreml.helper.response.missing.key = Helfer-Antwort: { $key } fehlt

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = Helfer-Antwort: { $code_token_timings } fehlt

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = Helfer hat Transkripttext ohne Token-Zeitangaben zurückgegeben

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = aus den Token-Zeitangaben des Helfers ergaben sich keine Wörter

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = Versions-{ $code_json } des Helfers war kein Objekt

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = Antwort der Helfer-Version: { $field } fehlt

journal.cli.transcribe.error.coreml.missing.stderr.pipe = { $code_stderr }-Pipe fehlt

journal.cli.transcribe.error.coreml.missing.stdout.pipe = { $code_stdout }-Pipe fehlt

journal.cli.transcribe.error.coreml.name.reader.panicked = Leser für { $name } hat eine Panic ausgelöst

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = { $code_parakeet }-{ $code_coreml }-Modell ist noch nicht installiert: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = { $code_parakeet }-Helfer wurde mit { $status } beendet

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = { $code_parakeet }-Helfer fehlt: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = { $code_parakeet }-Helfer ist keine Datei: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = { $code_parakeet }-Helfer ist nicht ausführbar: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = { $code_parakeet }-Helfer hat die Zeit überschritten

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = { $code_parakeet }-Helfer hat nach { $seconds } s die Zeit überschritten

journal.cli.transcribe.error.coreml.publication.busy = { $code_parakeet }-{ $code_coreml }-Veröffentlichungssperre belegt

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = Token-Zeitangabe muss ein Objekt sein

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = zulässige Geräteoptionen: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } wird nur auf Linux und Windows unterstützt

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = { $code_parakeet }-Hilfsprogramm ist noch nicht bereit.

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = Antwort hat Text, aber keine Wort-Zeitangaben

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = Wort-Zeitangabe enthält einen ungültigen Zahlenwert

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = Text der Wort-Zeitangabe war leer

journal.cli.transcribe.error.input.inspect = Eingabe { $path } konnte nicht untersucht werden: { $detail }

journal.cli.transcribe.error.orphan = verwaiste { $code_npz }-Datei { $path } konnte nicht entfernt werden: { $detail }

journal.cli.transcribe.error.payload.parent = Transkriptziel hat kein übergeordnetes Verzeichnis

journal.cli.transcribe.error.process.admission = Start des gehosteten Prozesses nicht zugelassen: { $reason }

journal.cli.transcribe.error.process.capability = Host-Fähigkeit nicht verfügbar: { $needed }

journal.cli.transcribe.error.process.command = ein leerer Befehl kann nicht gestartet werden

journal.cli.transcribe.error.process.confirm = Bestätigung nach dem Start für pid { $pid } fehlgeschlagen: { $error }

journal.cli.transcribe.error.process.explicit = diese Startberechtigung ist nicht als unverwaltet ausgewiesen

journal.cli.transcribe.error.process.identity = an den Start gebundene Identität von pid { $pid } konnte nicht erfasst werden

journal.cli.transcribe.error.process.log = betriebliches Protokoll konnte nicht vorbereitet werden: { $error }

journal.cli.transcribe.error.process.output = Ausgabe des Kindprozesses ist nicht verfügbar

journal.cli.transcribe.error.process.spawn = Kindprozess konnte nicht erzeugt werden: { $error }

journal.cli.transcribe.error.process.terminate = Kindprozess konnte nicht beendet werden: { $error }

journal.cli.transcribe.error.process.unowned.reason = { $code_explicitlyunowned }-Grund darf nicht leer sein

journal.cli.transcribe.error.speaker.analysis = Sprecheranalyse ist fehlgeschlagen: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = vollständige Transkript-Äußerung: kein gültiger Wert für { $field }

journal.cli.transcribe.error.terminal.payload = Nutzdaten für den Abschluss konnten nicht vorbereitet werden: { $detail }

journal.cli.transcribe.error.terminal.payload.path = Abschluss-Nutzdaten { $path } konnten nicht vorbereitet oder entfernt werden: { $detail }

journal.cli.transcribe.error.terminal.request = Schreibanfrage für den Abschluss konnte nicht serialisiert werden: { $detail }

journal.cli.transcribe.error.transcript.payload = Transkript-Nutzdaten konnten nicht vorbereitet werden: { $detail }

journal.cli.transcribe.error.transcript.payload.path = Transkript-Nutzdaten { $path } konnten nicht vorbereitet oder entfernt werden: { $detail }

journal.cli.transcribe.error.transcript.request = Transkript-Schreibanfrage konnte nicht serialisiert werden: { $detail }

journal.cli.transcribe.error.vad.contract.exit = { $code_vad }-Helfer-Vertragsfehler (Exit { $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = { $code_vad }-Helfer-Vertragsfehler (Exit { $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = { $code_vad }-Helfer-Vertragsfehler (kein Exit-Code): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = { $code_vad }-Helfer-Vertragsfehler (kein Exit-Code): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = { $code_vad }-Eingabeverzeichnis konnte nicht erstellt werden: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = { $code_vad }-Eingabeverzeichnis konnte nicht entfernt werden: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = { $code_vad }-Eingabeverzeichnis konnte nicht entfernt werden: Eingabe wird noch verwendet

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = die { $code_vad }-Anfrage konnte nicht gesendet werden: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = die { $code_vad }-Anfrage konnte nicht serialisiert werden: { $error }

journal.cli.transcribe.error.vad.error.empty = { $code_vad }-Fehlerantwort war leer

journal.cli.transcribe.error.vad.error.many = { $code_vad }-Fehlerantwort enthielt mehr als eine Zeile

journal.cli.transcribe.error.vad.error.utf8 = { $code_vad }-Fehlerantwort war nicht { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.helper = { $code_vad }-Helfer { $reason } (Exit { $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = { $code_vad }-Helfer { $path } konnte nicht gestartet werden: { $detail }

journal.cli.transcribe.error.vad.response.empty = { $code_vad }-Antwort war leer

journal.cli.transcribe.error.vad.response.many = { $code_vad }-Antwort enthielt mehr als eine Zeile

journal.cli.transcribe.error.vad.response.utf8 = { $code_vad }-Antwort war nicht { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = { $code_vad }-Fehlerantwort ohne Schema, Grund oder Detail

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = { $code_vad }-Fehlerantwort muss ein Objekt sein

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = { $code_vad }-Fehlerantwort verletzt ihr Schema

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = { $code_vad }-Fehlerantwort war nicht { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = { $code_vad }-Helfer: { $code_stdin } war nicht verfügbar

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = { $code_vad }-Helfer wurde ohne Exit-Code beendet

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = { $code_vad }-Antwort hat ein unbekanntes Schema

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = { $code_vad }-Antwort hat keinen booleschen Wert für { $code_has_speech }

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = { $code_vad }-Antwort hat keinen nicht leeren Wert für { $field }

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = { $code_vad }-Antwort hat keinen nicht-negativen endlichen Wert für { $field }

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = { $code_vad }-Antwort enthält kein Array mit Sprechabschnitten

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = { $code_vad }-Antwort muss ein Objekt sein

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = { $code_vad }-Antwort war nicht { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = Sprechabschnitt in { $code_vad } endet vor seinem Beginn

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = { $code_vad }-Eintrag für Gesprochenes hat keinen gültigen { $field }-Abtastwert-Index

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = { $code_vad }-Eintrag für Gesprochenes muss ein Objekt sein

journal.cli.transcribe.error.vad.wait.failed = auf den { $code_vad }-Helfer konnte nicht gewartet werden: { $detail }

journal.cli.transcribe.error.vad.write = { $code_vad }-Eingabe konnte nicht geschrieben werden: { $detail }

journal.cli.transcribe.error.voice.wait = Transkription nur deiner Stimme wartet: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = Frist für Zulassung des Helfers mit Ressourcenlimits überschritten

journal.cli.transcribe.error.windows.blocked = { $detail }; vorheriges Aufräumen des Helfers blockiert die Zulassung: { $blockers }

journal.cli.transcribe.error.windows.cancelled = begrenzter Helfer wurde abgebrochen

journal.cli.transcribe.error.windows.cleanup = { $detail }; Bereinigung bei der Rückgabe noch unvollständig: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }; Bereinigung bei Rückgabe unvollständig: { $cleanup }; frühere Helfer-Bereinigung blockiert die Zulassung: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = Zulassung zur Bereinigung des begrenzten Helfers ist belegt

journal.cli.transcribe.error.windows.cleanup.pending = Bereinigung eines früheren begrenzten Helfers blockiert die Zulassung

journal.cli.transcribe.error.windows.current.directory.not.directory = aktuelles Verzeichnis des begrenzten Helfers ist kein Verzeichnis

journal.cli.transcribe.error.windows.current.directory.outside.package = aktuelles Verzeichnis des begrenzten Helfers liegt außerhalb seiner Paketwurzel

journal.cli.transcribe.error.windows.current.directory.unavailable = aktuelles Verzeichnis des begrenzten Helfers konnte nicht kanonisiert werden

journal.cli.transcribe.error.windows.deadline.exceeded = begrenzter Helfer wurde nicht vor seiner Frist abgeschlossen

journal.cli.transcribe.error.windows.executable.not.file = Programmdatei des begrenzten Helfers ist keine reguläre Datei

journal.cli.transcribe.error.windows.executable.outside.package = Programmdatei des begrenzten Helfers liegt außerhalb seiner Paketwurzel

journal.cli.transcribe.error.windows.executable.unavailable = Programmdatei des begrenzten Helfers konnte nicht kanonisiert werden

journal.cli.transcribe.error.windows.input.limit.exceeded = Eingabe des begrenzten Helfers überschreitet das angegebene Byte-Limit

journal.cli.transcribe.error.windows.input.write.failed = Eingabe für den begrenzten Helfer konnte nicht geschrieben werden

journal.cli.transcribe.error.windows.io.worker.start.failed = { $stream }-{ $code_i_o }-Worker des begrenzten Helfers konnte nicht gestartet werden

journal.cli.transcribe.error.windows.job.not.quiescent = nach Abschluss des begrenzten Helfers ist unklar, ob im Job noch Prozesse laufen

journal.cli.transcribe.error.windows.launch.failed = begrenzter Helfer schlug fehl, bevor sein verwalteter Kindprozess identifiziert wurde

journal.cli.transcribe.error.windows.launch.finalization.failed = nativer Startabschluss ist fehlgeschlagen: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = Umgebung des begrenzten Helfers muss { $code_systemroot } enthalten, und das darf nicht leer sein

journal.cli.transcribe.error.windows.output.limit.exceeded = Ausgabe { $stream } des begrenzten Helfers hat das angegebene Bytelimit überschritten

journal.cli.transcribe.error.windows.output.read.failed = Ausgabe { $stream } des begrenzten Helfers konnte nicht gelesen werden

journal.cli.transcribe.error.windows.package.root.unavailable = Paketwurzel des begrenzten Helfers konnte nicht kanonisiert werden

journal.cli.transcribe.error.windows.path.environment.refused = Umgebung des begrenzten Helfers darf { $code_path } nicht enthalten

journal.cli.transcribe.error.windows.path.not.representable = Pfad des begrenzten Helfers lässt sich im verwalteten Windows-Befehl nicht darstellen

journal.cli.transcribe.error.windows.process.observation.failed = Prozessbeobachtung des begrenzten Helfers ist fehlgeschlagen

journal.cli.transcribe.error.windows.zero.limit = Bytelimit { $stream } des begrenzten Helfers muss ungleich null sein

journal.cli.transcribe.error.windows.zero.timeout = Zeitüberschreitung des begrenzten Helfers muss ungleich null sein

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } liegt außerhalb eines Tages

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } passt nicht zu den Dimensionen

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } ist zu groß

journal.cli.transcribe.error.writer.cancelled = Veröffentlichung des Transkripts wurde vor der Zulassung abgebrochen

journal.cli.transcribe.error.writer.destination = Ziel ist bereits vorhanden: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } muss { $code_float32_le } sein

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = duration und noisy müssen zusammen angegeben werden

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = Anzahl in { $code_durations_s } passt nicht zu den Dimensionen

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } muss endliche { $code_f32 }-Werte enthalten

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = Encoder darf nicht leer sein

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } muss ein Wahrheitswert sein

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } muss eine endliche Zahl sein

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } muss eine Zeichenkette sein

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } muss ein Array sein

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } muss eine Ganzzahl sein

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } muss eine vorzeichenlose Ganzzahl sein

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = Header-Zahlen müssen endlich sein

journal.cli.transcribe.error.writer.id.range = ID muss in { $code_1_i32_max } liegen

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = ungültiger { $code_f32 }-Nutzdatenblock

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } und { $code_npz_path } brauchen dasselbe Verzeichnis und denselben Basisnamen

journal.cli.transcribe.error.writer.missing.required.field.key = erforderliches Feld { $key } fehlt

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_s } ist erforderlich, wenn { $code_noisy_rms } vorhanden ist

journal.cli.transcribe.error.writer.npz.cancelled = abgebrochen

journal.cli.transcribe.error.writer.npz.count = { $code_npz } hat eine unerwartete Anzahl an Einträgen

journal.cli.transcribe.error.writer.npz.members = { $code_npz }-Einträge entsprechen nicht den Vorgaben für das Transkript-Sidecar

journal.cli.transcribe.error.writer.npz.missing = { $code_npz }-Eintrag { $name } fehlt

journal.cli.transcribe.error.writer.npz.parent = npz-Ziel hat kein übergeordnetes Verzeichnis

journal.cli.transcribe.error.writer.npz.readback = { $code_npz }-Eintrag { $name } stimmte beim Einlesen nicht überein

journal.cli.transcribe.error.writer.output.path.has.no.parent = Ausgabepfad hat kein übergeordnetes Verzeichnis

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = Ausgabepfade dürfen nicht leer sein

journal.cli.transcribe.error.writer.payload.finite = nicht endlicher Wert in den Einbettungsdaten (Zeile { $row }, Spalte { $column })

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } muss { $code_raw_f32le_row_major_v1 } sein

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = Nutzdatengröße stimmt nicht mit { $code_byte_count } überein

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = vorheriges jsonl-Abbild fehlt

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = vorheriges npz-Abbild fehlt

journal.cli.transcribe.error.writer.prior.restore.refused = Wiederherstellung des vorherigen Stands abgelehnt

journal.cli.transcribe.error.writer.private.stage.is.missing = privates Staging-Verzeichnis fehlt

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = private Transkriptkopie stimmte nicht mit der bereitgestellten Datei überein

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = private Transkript-jsonl fehlt

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = gerundete Header-Zahl ist nicht { $code_json }-darstellbar

journal.cli.transcribe.error.writer.schema = unbekanntes Schema: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } muss ein Objekt sein

journal.cli.transcribe.error.writer.shape.byte.count.overflows = Überlauf bei der Byteberechnung aus den Dimensionen

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = Dimensionen müssen { $code_row_count_256 } entsprechen

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = Zeilenanzahl überschreitet das Limit

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence_multi_fraction } ist erforderlich mit { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence_version } ist erforderlich mit { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker muss Zeichenkette, Ganzzahl oder null sein oder fehlen

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_speech_loud_windows } ist erforderlich, wenn { $code_loud_windows } positiv ist

journal.cli.transcribe.error.writer.stage.path.already.exists = Staging-Pfad ist bereits vorhanden

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = Staging-Pfad ist ein symbolischer Link

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = Staging-Pfad ist kein privates Verzeichnis

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = Entfernen der veralteten npz-Datei abgelehnt

journal.cli.transcribe.error.writer.statement = Äußerung { $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = Äußerung { $index } dupliziert ID { $id }

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = Äußerungs-ID gehört zu keiner Äußerung im Transkript

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = Äußerungs-ID liegt außerhalb von { $code_i32 }

journal.cli.transcribe.error.writer.statement.id.missing = bei Äußerung { $index } fehlt die ID

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = Anzahl in { $code_statement_ids } passt nicht zu den Dimensionen

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = Äußerungs-IDs müssen eindeutig sein

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = Äußerungstext endet vor der erwarteten Länge nach dem Kürzen

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = Äußerungstext ist kein gültiges { $code_utf_8 }

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = Text muss eine nicht leere Zeichenkette sein

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } darf nicht negativ sein

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } muss true sein, wenn vorhanden

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = erwartete Version { $expected }, erhalten { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = { $field } fehlt

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } muss endlich sein

journal.cli.transcribe.error.writer.turn.invalid = { $code_speaker_turn_evidence } ungültig: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = Bereich { $index } { $code_end_s } { $end_s } überschreitet { $code_audio_duration_s } { $audio_duration_s }

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = Bereich { $index } hat unerwartete Schlüssel

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = Bereich { $index } ist ein exaktes Duplikat

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = Bereich { $index } ist invertiert: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = Bereich { $index } muss ein Objekt sein

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = Bereich { $index } { $code_start_s } darf nicht negativ sein

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = ranges muss ein Array sein

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = Bereiche müssen sortiert sein: Bereich { $index } steht an der falschen Stelle

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = Nachweis der Sprecherwechsel enthält unerwartete Schlüssel

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = Nachweis der Sprecherwechsel muss ein Objekt sein

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = Version muss eine Zeichenkette sein

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = Zusatzfeld im Zentralverzeichnis bei { $extra_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = Header im Zentralverzeichnis bei { $central_header_start }: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = zentraler Name bei { $name_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = zentraler Datensatz reicht über das Archiv hinaus

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = zentrale Signatur bei { $central_header_start }

journal.cli.transcribe.error.writer.zip.cp437.scalar = { $code_cp437 }-Skalar

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = markierter Name ist nicht { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = lokaler Header bei { $header_start }: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = lokale Signatur bei { $header_start }

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = rohes Zentralverzeichnis und ZIP-Index stimmen nicht überein

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = roher zentraler Eintrag ging aus dem ZIP-Index verloren

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = Position im Zentralverzeichnis im ZIP-Index doppelt

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = CRC des Unicode-Pfad-Zusatzfelds stimmt nicht überein

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = Unicode-Pfad-Zusatzfeld ist nicht { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = Unicode-Pfad-Zusatzfeld zu klein

journal.cli.transcribe.error.writer.zip.unproved = Name des zip-Eintrags { $index } nicht verifiziert: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = zip-Archiv nicht lesbar: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = Kollision beim Namen des zip-Eintrags: { $name }

journal.cli.transcribe.feed.failure = Einspeisung des Sprecher-Kandidatenpools ist für { $path } fehlgeschlagen: { $detail }

journal.cli.transcribe.feed.parse = Transkript konnte nicht geparst werden: { $detail }

journal.cli.transcribe.feed.pool.lock = Sperre des Kandidatenpools ist fehlgeschlagen: { $detail }

journal.cli.transcribe.feed.pool.read = Lesen des Kandidatenpools ist fehlgeschlagen: { $detail }

journal.cli.transcribe.feed.pool.width = Schwerpunkt im Kandidatenpool hat eine andere Dimension

journal.cli.transcribe.feed.pool.write = Schreiben des Kandidatenpools ist fehlgeschlagen: { $detail }

journal.cli.transcribe.feed.read = Transkript konnte nicht gelesen werden: { $detail }

journal.cli.transcribe.feed.unreadable = abgeschlossenes Transkript oder Einbettungen konnten nicht gelesen werden

journal.cli.transcribe.file.failed = { $file }: Transkription ist fehlgeschlagen ({ $reason }); Details: { $output }

journal.cli.transcribe.help = Aufruf: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }Audio mit austauschbarem { $stt }-Backend und nativer Sprecheranalyse transkribieren{ $line_break }{ $line_break }Positionsargumente:{ $line_break }  { $input }            Audiopfad in einem Journal-Segment, z. B.{ $line_break }                        { $sample }{ $line_break }{ $line_break }Optionen:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }Hilfe anzeigen und beenden{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }Alle unbearbeiteten Audio-Segmente im{ $line_break }                        Journal im Stapel transkribieren{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }Datei neu verarbeiten und Ausgaben überschreiben{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        { $stt }-Backend (überschreibt Konfiguration und ressourcenabhängige{ $line_break }                        Vorauswahl){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Ausführliche Ausgabe aktivieren{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Debug-Protokoll aktivieren

journal.cli.transcribe.installation.capability.mismatch = Generationsberechtigung stimmt nicht mit der aktuellen Installation überein

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: nicht unterstützte Plattform

journal.cli.transcribe.installation.grant.kind = unerwarteter Typ der Berechtigung für diese Generation

journal.cli.transcribe.installation.grant.required = authentifizierte Berechtigung für diese Generation fehlt oder ist doppelt vorhanden

journal.cli.transcribe.installation.helper.parent = { $helper }: aktuelle Programmdatei hat kein übergeordnetes Verzeichnis

journal.cli.transcribe.installation.id.encoding = Nicht-{ $unicode }-Generations-ID

journal.cli.transcribe.installation.lock.kind = Generationssperre ist keine reguläre Datei

journal.cli.transcribe.installation.metadata.malformed = fehlerhafte Generationsmetadaten

journal.cli.transcribe.installation.metadata.partial = unvollständige Generationsmetadaten

journal.cli.transcribe.installation.metadata.required = Generationsmetadaten fehlen

journal.cli.transcribe.installation.metadata.unverified = Generationsmetadaten haben keine authentifizierte Startberechtigung

journal.cli.transcribe.installation.obsolete = veraltetes Kennzeichen des { $windows }-Generationsdeskriptors

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = Herkunft des Generationsstarts stimmt nicht mit dieser Wurzel überein

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = Nicht-{ $unicode }-Generations-Token

journal.cli.transcribe.owner.running = dein Journal läuft und transkribiert Aufnahmen selbst. importiere die Aufnahme stattdessen mit '{ $import }'.

journal.cli.transcribe.owner.stopped = dein Journal läuft nicht. starte es mit '{ $up }' und importiere die Aufnahme mit '{ $import }'. dein Journal transkribiert sie.

journal.cli.transcribe.selection.conflict = { $all_flag } und { $input } schließen sich gegenseitig aus

journal.cli.transcribe.selection.missing = gib { $input } oder { $all_flag } an

journal.cli.transcribe.sound.all.windows.failed = Klangmarkierung für alle Analysefenster fehlgeschlagen: { $detail }

journal.cli.transcribe.sound.engine.absent = ced-Engine ist nicht installiert

journal.cli.transcribe.sound.failed = Klangmarkierung ist fehlgeschlagen: { $error }

journal.cli.transcribe.sound.helper.executable = ced-Helfer-Binärdatei ist nicht ausführbar: { $path }

journal.cli.transcribe.sound.helper.io = I/O des ced-Helfers ist fehlgeschlagen: { $detail }

journal.cli.transcribe.sound.helper.large = ced-Antwort hat 64 MiB überschritten

journal.cli.transcribe.sound.helper.missing = ced-Helfer-Binärdatei fehlt: { $path }

journal.cli.transcribe.sound.helper.parent = aktuelle Programmdatei hat kein übergeordnetes Verzeichnis

journal.cli.transcribe.sound.helper.response = Antwort des ced-Helfers war kein gültiges JSON: { $detail }

journal.cli.transcribe.sound.helper.spawn = ced-Helfer konnte nicht gestartet werden: { $detail }

journal.cli.transcribe.sound.helper.unresolved = ced-Helfer nicht aufgelöst: { $detail }

journal.cli.transcribe.sound.helper.windows = CED erfordert den Windows-Host als Aufrufer

journal.cli.transcribe.sound.package.platform = nicht unterstützte CED-Plattform { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = Windows-CED-Paketprüfung erfordert eine Windows-Laufzeitumgebung

journal.cli.transcribe.sound.prepare = Klangmarkierung konnte Audio nicht vorbereiten: { $error }

journal.cli.transcribe.sound.probe.helper.unexpected = ced-Sonden-Helfer hat eine unerwartete Antwort zurückgegeben: { $response }

journal.cli.transcribe.sound.probe.unexpected = ced-Sonde hat eine unerwartete Antwort zurückgegeben: { $response }

journal.cli.transcribe.sound.schema = Klangmarkierung hat ein unerwartetes Antwortschema zurückgegeben

journal.cli.transcribe.sound.unsupported = Klangmarkierer deaktiviert: ced-Assets auf { $os }/{ $arch } nicht unterstützt

journal.cli.transcribe.sound.window.count = Klangmarkierung lieferte eine unerwartete Anzahl an Analysefenstern

journal.cli.transcribe.sound.window.ok = Klangmarkierung lieferte ein Analysefenster ohne das Feld { $field }

journal.cli.transcribe.sound.windows.launch = Start des CED-Helfers ist fehlgeschlagen: { $error }

journal.cli.transcribe.sound.windows.library = CED-Anfragebibliothek stimmt nicht mit dem signierten Paket überein

journal.cli.transcribe.sound.windows.package.bin = laufende Programmdatei ist nicht im bin-Verzeichnis des Pakets

journal.cli.transcribe.sound.windows.package.member = signierte CED-App-Nutzdaten lehnen { $member } ab: { $error }

journal.cli.transcribe.sound.windows.package.parent = laufende Programmdatei hat kein umschließendes Verzeichnis

journal.cli.transcribe.sound.windows.package.root = das bin-Verzeichnis des Pakets hat keine Paketwurzel

journal.cli.transcribe.sound.windows.probe = CED-Helfer hat eine ungültige Sondenantwort zurückgegeben

journal.cli.transcribe.sound.windows.root = { $variable } ist nicht gesetzt

journal.cli.transcribe.sound.windows.signed = Windows-CED erfordert den signierten Paket-Helfer und seinen angegebenen Befehl

journal.cli.transcribe.stage.confidential.cap = Audio dauert { $seconds } s. es würden { $bytes } Bytes gesendet; vertrauliche STT akzeptiert höchstens { $limit } Bytes.

journal.cli.transcribe.stage.confidential.verification.clear = Prüfvermerk zur vertraulichen Transkription für { $path } wurde nicht entfernt: { $error }

journal.cli.transcribe.stage.confidential.verification.record = Prüfung der vertraulichen Transkription wurde für { $path } nicht aufgezeichnet: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = vorläufiger Spool für den Erkennungslauf fehlt

journal.cli.transcribe.stage.embedded.range.missing = Bereich des zusammengeführten Sprecherwechsels fehlt

journal.cli.transcribe.stage.embedded.scratch = Temp-Bereich für integrierte Transkription nicht erstellt: { $error }

journal.cli.transcribe.stage.output.parent = Transkriptpfad hat kein übergeordnetes Verzeichnis

journal.cli.transcribe.stage.owner.deleted.unrecorded = Original nach Stimmfilterung gelöscht, Löschereignis aber nicht aufgezeichnet

journal.cli.transcribe.stage.owner.helper.outdated = der Sprecheranalyse-Helfer stammt aus der Zeit vor Überlappungsbereichen oder Sprecherwechseln

journal.cli.transcribe.stage.owner.not.deleted = Original der stimmgefilterten Aufnahme jetzt nicht gelöscht: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = speichere eine Stimme in "Sprecher" oder schalte { $setting } aus

journal.cli.transcribe.stage.owner.save.to.finish = speichere eine Stimme in "Sprecher", um diese gefilterte Aufnahme abzuschließen

journal.cli.transcribe.summary = { $processed } verarbeitet, { $skipped } übersprungen (bereits transkribiert)

journal.cli.transcribe.summary.deferred = { $processed } verarbeitet, { $skipped } übersprungen (bereits transkribiert), { $deferred } zurückgestellt (Anbieter nicht bereit, wird wiederholt)

journal.cli.transcribe.summary.deferred.failed = { $processed } verarbeitet, { $skipped } übersprungen (bereits transkribiert), { $deferred } zurückgestellt (Anbieter nicht bereit, wird wiederholt), { $failed } fehlgeschlagen

journal.cli.transcribe.summary.failed = { $processed } verarbeitet, { $skipped } übersprungen (bereits transkribiert), { $failed } fehlgeschlagen

journal.cli.transcribe.usage.error = Aufruf: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: Fehler: { $message }

journal.cli.client.error.port.closed = der lokale Zugriff über diesen Port ist gesperrt. verwende das Konto, unter dem dein Journal läuft. prüfe, ob das richtige Journal ausgewählt ist, und versuche es ohne { $variable } erneut.

journal.cli.backup.restore.begun.backup.not.found = Wiederherstellung fehlgeschlagen: eine frühere Wiederherstellung hat unterwegs gestoppt, und die Sicherung, die sie kopiert hat, ist nicht an dem eingegebenen Speicherort. falls du beim ersten Mal Speicherdetails eingegeben hast, gib dieselben ein. falls nicht, führe `solstone journal recovery retry` aus. oder starte ein neues Journal und wähle bei der Ersteinrichtung Wiederherstellen.

journal.cli.backup.skipped.turning.off = deine Sicherung wird gerade ausgeschaltet und gelöscht, daher lief dies nicht.

journal.cli.backup.destination.refused.setup.cut.short = eine frühere Einrichtung dort wurde abgebrochen und lässt sich nicht abschließen. nutze einen leeren Ordner in deinem Bucket. nichts wurde gespeichert.

journal.cli.backup.enable.refused.auth.failed = das Ziel hat die Zugangsdaten abgelehnt. nichts wurde eingeschaltet.

journal.cli.backup.enable.refused.bucket.not.found = diese Zugangsdaten können keinen Bucket mit diesem Namen öffnen. prüfe den Bucket-Namen im Repository. nichts wurde eingeschaltet.

journal.cli.backup.enable.refused.locked = die Sicherung dort ist beschäftigt. versuch es gleich noch einmal. nichts wurde eingeschaltet.

journal.cli.backup.enable.refused.other = das Ziel konnte nicht geöffnet werden. prüfe das Repository und die Zugangsdaten, dann versuch es noch einmal. nichts wurde eingeschaltet.

journal.cli.backup.enable.refused.repository.key.refused = es gibt dort bereits eine Sicherung, die dein Wiederherstellungsschlüssel nicht öffnen kann. wähle ein anderes Ziel. nichts wurde eingeschaltet.

journal.cli.backup.enable.refused.setup.cut.short = eine frühere Einrichtung dort wurde abgebrochen und lässt sich nicht abschließen. nutze einen leeren Ordner in deinem Bucket. nichts wurde eingeschaltet.

journal.cli.backup.enable.refused.timeout = das Ziel hat nicht rechtzeitig geantwortet. prüfe das Repository und die Zugangsdaten, dann versuch es noch einmal. nichts wurde eingeschaltet.

journal.cli.backup.existing.enable = die Sicherung ist noch aus. um diese Sicherung zu nutzen, führe { $command_enable } { $use_existing_backup_flag } aus.

journal.cli.backup.existing.lead = dein Journal hat dort schon eine Sicherung. wenn du sie nutzt, kommen neue Kopien zu den vorhandenen hinzu. sichert eine Kopie deines Journals auf einem anderen Computer ebenfalls dorthin, teilen sich beide eine Sicherung: schaltest du sie auf einem aus und löschst sie, ist sie für beide weg.

journal.cli.backup.existing.switch = nichts wurde gespeichert. um diese Sicherung zu nutzen, führe den Befehl erneut mit { $confirm_new_repository_flag } { $use_existing_backup_flag } aus.

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
    [one] { $count } Datei konnte nicht aus deiner Sicherung gelesen werden
   *[other] { $count } Dateien konnten nicht aus deiner Sicherung gelesen werden
}

journal.cli.backup.offload.restore.step.unreadable = führe dieselbe Wiederherstellung erneut aus. bringt das nicht alles zurück, hol dir Hilfe. lass deine Sicherung unverändert, bis alles zurück ist: schalte sie nicht aus und ändere ihr Ziel nicht. sie enthält möglicherweise die einzige Kopie dessen, was nicht zurückkam.

journal.cli.backup.paused = die Sicherung ist pausiert, also ist nichts gelaufen. führe `{ $resume }` aus, um sie wieder zu starten.

journal.cli.backup.prune.busy = eine Sicherungsprüfung oder ein anderes Aufräumen läuft gerade, daher lief dies nicht. versuch es später noch einmal.

journal.cli.backup.prune.damaged = eine Prüfung fand Schäden in deiner Sicherung, daher ist das Aufräumen pausiert. hol dir dazu Hilfe und lass die Sicherung bis dahin unverändert: schalte sie nicht aus und ändere ihr Ziel nicht.

journal.cli.backup.run.failure.not.turned.on.in.portal = Sicherung fehlgeschlagen: die verschlüsselte Sicherung ist im Diensteportal nicht eingeschaltet.

journal.cli.backup.run.taken.over = Sicherung fehlgeschlagen: eine andere Kopie deines Journals hat die verschlüsselte Sicherung übernommen, daher ist sie hier aus.

journal.cli.backup.step.check.storage = falls sich dein Speicher oder seine Zugangsdaten geändert haben, wähle in deinem Journal "Ziel ändern". bei allem anderen hol dir Hilfe.

journal.cli.backup.step.find.storage = prüfe, ob Bucket und Ordner noch da sind. falls sie verschoben wurden, wähle in deinem Journal "Ziel ändern". falls sie weg sind, hol dir Hilfe, bevor du ein neues Ziel einrichtest.

journal.cli.backup.step.if.this.stays = bleibt das so, hol dir Hilfe.

journal.cli.backup.step.link.again = ist das eine alte Journal-Kopie, stoppe sie und verknüpfe sie nicht. öffne sonst Sicherung in deinem Journal und wähle "Sicherung einrichten" zum Neuverknüpfen. hält sol pbc deine alte Sicherung nicht mehr, startet eine neue. Verknüpfung erneut abgelehnt? hol dir Hilfe.

journal.cli.backup.step.support = Hilfe: { $support_link }

journal.cli.backup.step.try.by.hand = führe `{ $command_run }` aus, um es erneut zu versuchen. passiert das wieder, hol dir Hilfe.

journal.cli.backup.step.turn.on.in.portal.then.try = schalte sie dort ein und wähle dann in deinem Journal "jetzt eine Sicherung anlegen". 30 Tage nach Ende der verschlüsselten Sicherung löscht sol pbc die Sicherung, die es hält.

journal.cli.backup.teardown.question.command = um deine Sicherung auszuschalten und all das ebenfalls zu löschen, führe aus: { $command }

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] neuer Audio-Archiv-Lauf: { $run_id }
    [resume] Audio-Archiv-Lauf fortgesetzt: { $run_id }
   *[unchanged] Audio-Archiv-Lauf, nichts mehr zu speichern: { $run_id }
}

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] die Datei konnte nicht verwendet werden
    [unreadable] die Datei konnte nicht gelesen werden
    [unsupported] beschädigt oder kein von diesem Import unterstützter Dateityp
    [changed] die Datei hat sich nach dem ersten Lesen geändert
    [bad_duration] die Aufnahme ist leer
    [unsettled_time] die Startzeit ist nicht bekannt
    [nonexistent_local_time] die Startzeit wurde durch eine Zeitumstellung übersprungen
    [conflicting_evidence] die Startzeiten stimmen nicht überein
    [interval_conflict] überschneidet sich mit einer anderen Aufnahme
    [held_by_existing_run] bereits in einem anderen Lauf
    [duplicate_member] dieselbe Aufnahme ist bereits in diesem Lauf
    [published_tile] für diese Zeit ist bereits etwas gespeichert
   *[other] ein anderer Grund
}

journal.cli.importer.audio.archive.members.included = enthalten

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes } Bytes, { $duration } ms): { $state }

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] dauerhafter Sperreintrag muss eine reguläre Datei sein, ist aber ein Verzeichnis: { $path }
    [symlink] dauerhafter Sperreintrag muss eine reguläre Datei sein, ist aber ein symbolischer Link: { $path }
    [fifo] dauerhafter Sperreintrag muss eine reguläre Datei sein, ist aber eine benannte Pipe: { $path }
    [socket] dauerhafter Sperreintrag muss eine reguläre Datei sein, ist aber ein Socket: { $path }
    [reparse_point] dauerhafter Sperreintrag muss eine reguläre Datei sein, ist aber ein Analysepunkt: { $path }
   *[other] dauerhafter Sperreintrag ist keine reguläre Datei: { $path }
}

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] übergeordnetes Element einer dauerhaften Sperre muss ein Verzeichnis sein, ist aber eine reguläre Datei: { $path }
    [symlink] übergeordnetes Element einer dauerhaften Sperre muss ein Verzeichnis sein, ist aber ein symbolischer Link: { $path }
    [fifo] übergeordnetes Element einer dauerhaften Sperre muss ein Verzeichnis sein, ist aber eine benannte Pipe: { $path }
    [socket] übergeordnetes Element einer dauerhaften Sperre muss ein Verzeichnis sein, ist aber ein Socket: { $path }
    [reparse_point] übergeordnetes Element einer dauerhaften Sperre muss ein Verzeichnis sein, ist aber ein Analysepunkt: { $path }
   *[other] übergeordnetes Element einer dauerhaften Sperre ist kein Verzeichnis: { $path }
}

journal.cli.transcribe.sound.helper.exit.code = ced-Helfer wurde mit Code { $code } beendet: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = ced-Helfer wurde gestoppt, bevor er fertig war: { $stderr }

journal.cli.transcribe.sound.helper.timeout.seconds = ced-Helfer wurde nicht innerhalb von { $seconds } Sekunden beendet

journal.cli.transcribe.sound.probe.helper.exit.code = ced-Prüfhelfer wurde mit Code { $code } beendet: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = ced-Prüfhelfer wurde gestoppt, bevor er fertig war: { $stderr }

journal.cli.backup.destination.refused.access = dein Speicher hat den Zugriff verweigert. prüfe den Bucket-Namen und ob diese Zugangsdaten dort lesen, schreiben und löschen dürfen. nichts wurde gespeichert.

journal.cli.backup.destination.refused.backup.key.refused = dein Speicher hat diese Zugangsdaten akzeptiert, aber der eigene Schlüssel deines Journals konnte die Sicherung dort nicht öffnen, daher wurde nichts gespeichert. hol dir dabei Hilfe.

journal.cli.backup.enable.refused.access = dein Speicher hat den Zugriff verweigert. prüfe den Bucket-Namen und ob diese Zugangsdaten dort lesen, schreiben und löschen dürfen. nichts wurde eingeschaltet.

journal.cli.backup.offload.restore.reason.auth.failed = der Schlüssel, den dein Journal verwendet, konnte deine Sicherung nicht öffnen

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = die verschlüsselte Sicherung ist im Diensteportal nicht eingeschaltet, daher hat die Wiederherstellung gestoppt

journal.cli.backup.prune.failure.not.turned.on.in.portal = Ausdünnen fehlgeschlagen: die verschlüsselte Sicherung ist im Diensteportal nicht eingeschaltet.

journal.cli.backup.restore.failure.access = Wiederherstellung fehlgeschlagen: das Ziel hat den Zugriff mit diesen Zugangsdaten verweigert; { $counters }.

journal.cli.backup.restore.failure.auth.failed = Wiederherstellung fehlgeschlagen: der eingegebene Wiederherstellungsschlüssel öffnet diese Sicherung nicht; { $counters }.

journal.cli.backup.restore.failure.bucket.not.found = Wiederherstellung fehlgeschlagen: diese Zugangsdaten können den im Repository angegebenen Bucket nicht öffnen; { $counters }.

journal.cli.backup.restore.failure.credentials.refused = Wiederherstellung fehlgeschlagen: das Ziel hat die Zugangsdaten abgelehnt; { $counters }.

journal.cli.backup.restore.failure.locked = Wiederherstellung fehlgeschlagen: die Sicherung am Ziel ist beschäftigt; { $counters }.

journal.cli.backup.restore.failure.repo.missing = Wiederherstellung fehlgeschlagen: am Ziel gibt es keine Sicherung; { $counters }.

journal.cli.backup.restore.failure.timeout = Wiederherstellung fehlgeschlagen: sie lief zu lange und hat gestoppt; { $counters }.

journal.cli.backup.rotation.failure.backup.setup.changed = die Einrichtung deiner Sicherung hat sich geändert, bevor der Wechsel zu einem neuen Wiederherstellungsschlüssel abgeschlossen war; daher lässt sich der Wechsel auch durch erneutes Auswechseln nicht abschließen. führe `{ $command_show }` aus, speichere den neuen Schlüssel und behalte den alten auch. hol dir dann Hilfe.

journal.cli.backup.rotation.failure.credentials.refused = Auswechslung fehlgeschlagen: das Ziel hat die Zugangsdaten abgelehnt.

journal.cli.backup.rotation.failure.journal.busy = eine andere Änderung an deinem Journal läuft noch. versuch es gleich noch einmal.

journal.cli.backup.rotation.failure.not.turned.on.in.portal = Auswechslung fehlgeschlagen: die verschlüsselte Sicherung ist im Diensteportal nicht eingeschaltet.

journal.cli.backup.rotation.failure.pds.recovery.bound = dein Wiederherstellungsschlüssel kann nicht ausgewechselt werden, weil der persönliche Datenserver deines Journals von ihm abhängt.

journal.cli.backup.rotation.failure.recovery.key.refused = der Wiederherstellungsschlüssel, den dein Journal hat, öffnet diese Sicherung nicht, daher kann er hier nicht ausgewechselt werden. hol dir dabei Hilfe.

journal.cli.backup.rotation.keys.changing = der Wechsel zu einem neuen Wiederherstellungsschlüssel wurde nicht abgeschlossen. führe `{ $command_show }` aus und speichere den neuen Schlüssel; behalte den alten auch. wechsle den Schlüssel erneut aus, um mit demselben neuen Schlüssel abzuschließen. klappt das nicht, hol dir Hilfe.

journal.cli.backup.rotation.keys.replaced = führe `{ $command_show }` aus und speichere den angezeigten Schlüssel. er öffnet jetzt deine Sicherung.

journal.cli.backup.rotation.keys.unchanged = dein Wiederherstellungsschlüssel wurde nicht ausgewechselt. behalte den gespeicherten.

journal.cli.backup.teardown.already.off = die Sicherung ist schon aus, es gibt also nichts auszuschalten.

journal.cli.client.erase.backups.unavailable.here = Fehler: dein Journal kann nichts aus deinen Sicherungen entfernen. übergib { $skip_backups }, um nur aus deinem Journal endgültig zu löschen.

journal.cli.importer.instagram.archived = archivierter Instagram-Beitrag
journal.cli.importer.instagram.chats = Instagram-Chats, ausgelassen: { $value }
journal.cli.importer.instagram.comment = Instagram-Kommentar
journal.cli.importer.instagram.left = andere Dateien in diesem Export, nicht geöffnet: { $value }
journal.cli.importer.instagram.mediaonly = wähle das ZIP mit deiner Instagram-Aktivität im JSON-Format.
journal.cli.importer.instagram.newchats = Instagram-Chats mit neuen Nachrichten: { $value }
journal.cli.importer.instagram.nothing = keine Instagram-Beiträge, -Storys, -Reels, -Kommentare oder -Chats gefunden. wähle ein ZIP mit deiner Instagram-Aktivität im JSON-Format.
journal.cli.importer.instagram.omitted = ausgelassene Nachrichtenteile wie Reaktionen oder Sticker: { $value }
journal.cli.importer.instagram.picturechoice = Bilder in deinen Beiträgen und Storys
journal.cli.importer.instagram.picturesinchats = kleine Kopien aus Beiträgen, Storys und Chats übernehmen, die du importierst
journal.cli.importer.instagram.picturesonposts = kleine Kopien aus Beiträgen und Storys übernehmen
journal.cli.importer.instagram.post = Instagram-Beitrag
journal.cli.importer.instagram.reach = wie weit zurück Instagram-Chats übernommen werden
journal.cli.importer.instagram.reaction = Instagram-Like
journal.cli.importer.instagram.reel = Instagram-Reel
journal.cli.importer.instagram.several = dieses ZIP enthält mehr als einen Instagram-Export. wähle jeweils einen Export aus.
journal.cli.importer.instagram.small = Likes einbeziehen
journal.cli.importer.instagram.smallfound = Likes, ausgelassen: { $value }
journal.cli.importer.instagram.story = Instagram-Story
journal.cli.importer.instagram.videos = Videos und Audio aus Beiträgen, Storys und Reels, ausgelassen: { $value }
journal.cli.importer.telegram.actions = Hinweise von Telegram, etwa wenn jemand einer Gruppe beitritt, ausgelassen: { $value }
journal.cli.importer.telegram.edits = wenn dieselbe Nachricht unterschiedlich lautet, behält dein Journal beide Versionen.
journal.cli.importer.telegram.extra = weitere Details, die dein Journal nicht erkannt hat: { $value }
journal.cli.importer.telegram.format = exportiere deine Chats in Telegram Desktop als JSON. wähle result.json aus, oder packe den Exportordner als ZIP und wähle das ZIP, um Bilder einzubeziehen.
journal.cli.importer.telegram.limits = Telegram lässt geheime Chats aus. in einigen Gruppen und Kanälen werden möglicherweise nur deine Nachrichten angezeigt.
journal.cli.importer.telegram.local = Nachrichten ohne Zeitzone, datiert mit der Zeitzone deines Journals: { $value }
journal.cli.importer.telegram.loose = um Bilder einzubeziehen, packe den Ordner mit result.json als ZIP und wähle das ZIP.
journal.cli.importer.telegram.media = Videos, Sprachnachrichten, Sticker und andere Dateien, ausgelassen: { $value }
journal.cli.importer.telegram.missingowner = diese Datei enthält keinen Absender, den du als dich selbst wählen kannst. versuche, deine Chats mit deinen Kontoinformationen zu exportieren.
journal.cli.importer.telegram.omitted = bewusst ausgelassene Bilder: { $value }
journal.cli.importer.telegram.oneside = Gruppen und Kanäle, in denen die Datei nur deine Nachrichten zeigt: { $value }
journal.cli.importer.telegram.other = andere Abschnitte und Dateien, ausgelassen: { $value }
journal.cli.importer.telegram.outside = Nachrichten außerhalb des Zeitraums, den du übernimmst: { $value }
journal.cli.importer.telegram.pictures = kleine Kopien von Bildern in diesen Chats übernehmen
journal.cli.importer.telegram.reach = wie weit zurück Telegram-Chats übernommen werden
journal.cli.importer.telegram.reactions = Nachrichten, deren Reaktionen nicht im Text erscheinen: { $value }
journal.cli.importer.telegram.unread = Chats oder Nachrichten, die dein Journal nicht lesen konnte: { $value }
journal.cli.importer.telegram.unwritten = Chats, ausgelassen, weil weder diese Datei noch ein früherer Import eine Nachricht von dir enthält: { $value }
journal.cli.importer.tiktok.activity = Kommentare und Links zum Hinzufügen: { $value }
journal.cli.importer.tiktok.chats = ausgelassene TikTok-Chats: { $value }
journal.cli.importer.tiktok.comment = dein Kommentar
journal.cli.importer.tiktok.favorites = Links zu deinen Favoriten übernehmen: { $value }
journal.cli.importer.tiktok.fields = Felder, die dein Journal ausgelassen hat: { $value }
journal.cli.importer.tiktok.files = andere ausgelassene Dateien, darunter etwaige Bilder und Videos: { $value }
journal.cli.importer.tiktok.json = wähle die JSON-Datei von TikTok oder das ZIP, das sie enthält. falls du Textdateien hast, fordere deine Daten erneut bei TikTok an und wähle JSON.
journal.cli.importer.tiktok.liked = Video, das dir gefallen hat
journal.cli.importer.tiktok.likes = Links zu Videos übernehmen, die dir gefallen haben: { $value }
journal.cli.importer.tiktok.newchats = TikTok-Chats mit neuen Nachrichten: { $value }
journal.cli.importer.tiktok.outside = Einträge nach heute, ausgelassen: { $value }
journal.cli.importer.tiktok.post = Video, das du gepostet hast
journal.cli.importer.tiktok.reach = wie weit zurück TikTok-Chats übernommen werden
journal.cli.importer.tiktok.saved = Favorit
journal.cli.importer.tiktok.sections = Abschnitte, die dein Journal ausgelassen hat: { $value }
journal.cli.importer.tiktok.several = dieses ZIP enthält mehr als einen TikTok-Export. wähle jeweils eine JSON-Datei aus.
journal.cli.importer.tiktok.unreadable = Einträge, die dein Journal nicht lesen konnte: { $value }
journal.cli.importer.tiktok.watch = deinen Wiedergabeverlauf übernehmen: { $value }
journal.cli.importer.tiktok.watched = Video, das du angesehen hast
journal.cli.importer.tiktok.zone = einige Uhrzeiten haben keine Zeitzone. dein Journal behandelt sie als UTC, sodass manche Einträge auf einen anderen Tag fallen können.
journal.cli.importer.whatsapp.dates = wie sind Datumsangaben in diesem Chat geschrieben?
journal.cli.importer.whatsapp.held = hast du diesen Chat schon einmal in dein Journal übernommen? { $value }
journal.cli.importer.whatsapp.invalid = wähle einen einzelnen aus WhatsApp exportierten Chat als Textdatei oder als ZIP mit einem Chat.
journal.cli.importer.whatsapp.legacy = ist das derselbe Chat, den du als Text übernommen hast? wenn ja, bleiben übereinstimmende Nachrichten, wo sie sind, ohne ihre ursprüngliche Sendezeit.
journal.cli.importer.whatsapp.mixed = bei manchen Datumsangaben steht der Tag vorn, bei anderen der Monat. wähle eine Reihenfolge für alle. Nachrichten mit Datumsangaben, die nicht dazu passen, werden ausgelassen.
journal.cli.importer.whatsapp.notices = Chat-Hinweise, ausgelassen: { $value }
journal.cli.importer.whatsapp.omitted = Nachrichten, deren Medien im Export fehlen: { $value }
journal.cli.importer.whatsapp.partial = nur Nachrichten in dieser Datei können übernommen werden. frühere Nachrichten fehlen möglicherweise.
journal.cli.importer.whatsapp.photos = in diesem Chat enthaltene Bilder: { $value }
journal.cli.importer.whatsapp.skipped = Nachrichten außerhalb deines gewählten Zeitraums oder nach heute: { $value }
journal.cli.importer.whatsapp.untimed = Nachrichten, die bereits ohne ursprüngliche Sendezeit in deinem Journal sind: { $value }
journal.cli.importer.whatsapp.who = welcher Name in diesem Chat ist deiner?
journal.cli.importer.whatsapp.zone = diese Datei hat keine Zeitzone. dein Journal verwendet { $value }.

journal.cli.setup.after.logout.keeps.running = dein Journal läuft nach dem Abmelden weiter und startet, wenn dieser Computer startet. dafür hat die Einrichtung Lingering für dein Konto eingeschaltet, sodass auch deine anderen Hintergrunddienste weiterlaufen, einschließlich der solstone-App. um Lingering auszuschalten: { $command }

journal.cli.setup.after.logout.stops = dein Journal stoppt, wenn du dich von diesem Computer abmeldest, und bleibt nach einem Neustart aus, bis du dich anmeldest. damit es weiterläuft: { $command }

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
        [one] { $count } Ausgabedatei behalten, die dieser Lauf nicht noch einmal erzeugen würde
        *[other] { $count } Ausgabedateien behalten, die dieser Lauf nicht noch einmal erzeugen würde
    }

journal.cli.backup.step.guide = wenn die Sicherung nicht funktioniert: { $guide_link }

journal.cli.setup.clean.confirm.detail.clear.if.present = wird geleert, falls vorhanden

journal.cli.setup.clean.confirm.detail.service.check = prüft auf einen laufenden Dienst und stoppt ihn

journal.cli.setup.clean.confirm.detail.service.linux = stoppt und deaktiviert den Dienst

journal.cli.setup.clean.confirm.detail.service.macos = entlädt den Dienst, falls er geladen ist, und entfernt seine plist-Datei

journal.cli.setup.clean.confirm.detail.updates.off = schaltet automatische Aktualisierungen aus

journal.cli.setup.clean.confirm.detail.windows.task = stoppt und löscht die Aufgabe

journal.cli.setup.clean.confirm.header.none = { $command } hat keine zu entfernenden Elemente für diese Installation gefunden; alles unten fehlt bereits oder ist mit [{ $keep_marker }] markiert.

journal.cli.setup.clean.confirm.header.remove = { $command } entfernt die unten mit [{ $remove_marker }] markierten Elemente und behält die mit [{ $keep_marker }] markierten.

journal.cli.setup.clean.confirm.label.agent.skill = Agenten-skill

journal.cli.setup.clean.confirm.label.config = Konfiguration

journal.cli.setup.clean.confirm.label.launcher = Befehlsstarter

journal.cli.setup.clean.confirm.label.launcher.older = älterer Befehlsstarter

journal.cli.setup.clean.confirm.label.package.receipt = Paket-Installationsbeleg

journal.cli.setup.clean.confirm.label.rclone.cache = { $tool }-Zwischenspeicher

journal.cli.setup.clean.confirm.label.service = Hintergrunddienst

journal.cli.setup.clean.confirm.label.setup.backups = Sicherungen alter Befehlsstarter

journal.cli.setup.clean.confirm.label.setup.state = Einrichtungsstatus des Journals

journal.cli.setup.clean.confirm.label.skills.lock = skill-Sperrdatei

journal.cli.setup.clean.confirm.label.skills.state = skill-Status

journal.cli.setup.clean.confirm.label.update.service = Dienst für automatische Aktualisierungen

journal.cli.setup.clean.confirm.label.update.timer = Timer für automatische Aktualisierungen

journal.cli.setup.clean.confirm.label.windows.app.icon = Symbol der Journal-App

journal.cli.setup.clean.confirm.label.windows.app.settings = Einstellungen der Journal-App

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = temporäre Einstellungen der Journal-App

journal.cli.setup.clean.confirm.label.windows.app.window = Fensterdaten der Journal-App

journal.cli.setup.clean.confirm.label.windows.resume.entry = Eintrag zum Fortsetzen bei der Anmeldung

journal.cli.setup.clean.confirm.label.windows.resume.script = Skript zum Fortsetzen bei der Anmeldung

journal.cli.setup.clean.confirm.label.windows.task = geplante Aufgabe

journal.cli.setup.clean.confirm.label.windows.task.xml = Definition der Hintergrundaufgabe

journal.cli.setup.clean.confirm.label.windows.update.receipt = Aktualisierungsbeleg

journal.cli.setup.clean.confirm.marker.keep = behalten

journal.cli.setup.clean.confirm.marker.remove = entfernen

journal.cli.setup.clean.confirm.note.none = dein Journal selbst bleibt unberührt. schlägt ein Schritt fehl, stoppt die Bereinigung und spätere Schritte werden übersprungen; gelingen alle Schritte, wird diese Installation als deinstalliert markiert.

journal.cli.setup.clean.confirm.note.remove = dein Journal selbst bleibt unberührt. schlägt ein Schritt fehl, stoppt die Bereinigung und spätere Schritte werden übersprungen.

journal.cli.setup.clean.confirm.reason.journal = Teil deines Journals

journal.cli.setup.clean.confirm.reason.launcher.other = nicht der Befehlsstarter dieser Installation

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = zusammen mit dem Befehlsstarter übersprungen

journal.cli.setup.clean.confirm.reason.mismatch = Installationsprüfung stimmte nicht überein

journal.cli.setup.clean.confirm.reason.not.file = hier wurde eine Datei erwartet

journal.cli.setup.clean.confirm.reason.not.folder = kein regulärer Ordner

journal.cli.setup.clean.confirm.reason.other.install = wird noch von einer anderen Installation genutzt

journal.cli.setup.clean.confirm.reason.other.install.unknown = andere Installationen konnten nicht geprüft werden

journal.cli.setup.clean.confirm.reason.service.step.skipped = zusammen mit dem Hintergrunddienst übersprungen

journal.cli.setup.clean.confirm.reason.skill.modified = weicht vom skill dieser Installation ab

journal.cli.setup.clean.confirm.reason.skill.other = nicht der skill dieser Installation

journal.cli.setup.clean.confirm.reason.unverified = Element konnte nicht überprüft werden; Schritt schlägt eventuell fehl

journal.cli.setup.clean.confirm.reason.worktree = in einem Git-Worktree übersprungen

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.target.windows.task = Windows-Hintergrundaufgabe

journal.cli.backup.offload.restore.storage.elsewhere = dein Journal hat einige Aufnahmen ({ $dates }) in einem früheren Speicher gesichert. behalte diesen Speicher. wenn du wieder dorthin wechseln kannst, kannst du versuchen, diese Aufnahmen dort wiederherzustellen.

journal.cli.backup.offload.restore.storage.skipped = einige Aufnahmen, die dein Journal in einem früheren Speicher gesichert hat, wurden nicht wiederhergestellt.

journal.cli.backup.offload.restore.storage.unknown = dein Journal kann nicht feststellen, welche Sicherung einige Aufnahmen ({ $dates }) enthält. behalte jeden früheren Sicherungsspeicher, bis du es weißt.

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
    [one] dein Journal hat einige Aufnahmen von { $days } Tag in einem früheren Speicher gesichert. behalte diesen Speicher. wenn du wieder dorthin wechseln kannst, kannst du versuchen, diese Aufnahmen dort wiederherzustellen.
   *[other] dein Journal hat einige Aufnahmen von { $days } verschiedenen Tagen in einem früheren Speicher gesichert. behalte diesen Speicher. wenn du wieder dorthin wechseln kannst, kannst du versuchen, diese Aufnahmen dort wiederherzustellen.
}

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
    [one] dein Journal kann nicht feststellen, welche Sicherung einige Aufnahmen von { $days } Tag enthält. behalte jeden früheren Sicherungsspeicher, bis du es weißt.
   *[other] dein Journal kann nicht feststellen, welche Sicherung einige Aufnahmen von { $days } verschiedenen Tagen enthält. behalte jeden früheren Sicherungsspeicher, bis du es weißt.
}

journal.cli.setup.narrate.step.warning = solstone journal setup: { $name } Warnung: { $message }

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
    [one] { $count } Transkript behalten, das noch nicht erneut transkribiert werden kann. die Transkriptionseinstellungen zeigen, worauf es wartet. führe das erneut aus, sobald es bereit ist
   *[other] { $count } Transkripte behalten, die noch nicht erneut transkribiert werden können. die Transkriptionseinstellungen zeigen, worauf sie warten. führe das erneut aus, sobald sie bereit sind
}

journal.cli.backup.destination.concurrent = die Sicherung wurde während der Prüfung eingeschaltet, daher wurde dieses Ziel nicht gespeichert. { $error }

journal.cli.backup.destination.saved.unchecked = dein Sicherungsziel wurde gespeichert, aber dein Journal konnte es nicht prüfen. { $error }

journal.cli.importer.body.apple.space.estimate = dieser Import braucht vielleicht etwa { $need } freien Speicherplatz. auf dem Datenträger sind { $free } frei. der Import läuft trotzdem.

journal.cli.signin.store.locked = der Schlüsselbund auf dem Computer, auf dem dein Journal läuft, ist gesperrt. entsperre ihn und versuch es noch einmal.

journal.cli.signin.store.unavailable = dein Journal kann den Schlüsselspeicher auf dem Computer, auf dem dein Journal läuft, gerade nicht öffnen. versuch es in einem Moment noch einmal.

journal.cli.think.plan.muted = { $name } wegen stummgeschalteter Facetten überspringen: { $facets }

journal.cli.think.plan.no.active = { $name } überspringen, weil keine Facette aktiv ist

journal.cli.transcribe.parakeet.not.installed = die Sprachdateien von Parakeet sind nicht auf diesem Computer vorhanden. lade sie mit { $command } herunter und führe das dann erneut aus.

journal.cli.setup.clean.confirm.label.recognition.files = Dateien für Sprach- und Texterkennung

journal.cli.setup.clean.reason.journal.running = dein Journal läuft noch. beende die Journal-App, oder stoppe dein Journal, falls du es in einem Terminal gestartet hast, und führe diesen Befehl dann erneut aus
