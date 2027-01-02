journal.cli.backup.config.canonical.recovery.characters = la chiave di ripristino canonica contiene caratteri { $Crockford } non validi

journal.cli.backup.config.canonical.recovery.length = la chiave di ripristino canonica deve essere lunga esattamente 64 caratteri

journal.cli.backup.config.entropy = non è stato possibile generare la chiave di backup.

journal.cli.backup.config.hosted.delete = non è stato possibile eliminare i dettagli salvati per il tuo backup cifrato.

journal.cli.backup.config.hosted.read = non è stato possibile leggere i dettagli salvati per il tuo backup cifrato.

journal.cli.backup.config.hosted.write = non è stato possibile salvare i dettagli del tuo backup cifrato.

journal.cli.backup.config.invalid.destination.shape = la destinazione del backup deve essere un oggetto { $JSON }

journal.cli.backup.config.invalid.mode = la modalità del backup deve essere { $byo } o { $operated }

journal.cli.backup.config.invalid.offload.bytes = i valori in byte del trasferimento del backup devono essere interi positivi o null

journal.cli.backup.config.invalid.offload.enabled = il valore enabled del trasferimento del backup deve essere un booleano

journal.cli.backup.config.invalid.offload.shape = il trasferimento del backup deve includere { $enabled }, { $budget_bytes }, { $floor_bytes }

journal.cli.backup.config.invalid.offload.status = lo stato del trasferimento del backup deve essere { $ok_value }, { $skipped_value }, { $stalled_value } o { $error_value }

journal.cli.backup.config.invalid.restore.counters = i contatori del ripristino del backup devono essere interi non negativi

journal.cli.backup.config.invalid.restore.scope = l'ambito del ripristino del backup deve essere { $day_value }, { $all_value } o { $journal_value }

journal.cli.backup.config.invalid.restore.status = lo stato del ripristino del backup deve essere { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value } o { $error_value }

journal.cli.backup.config.invalid.retention.shape = la conservazione del backup deve includere { $hourly }, { $daily }, { $weekly }, { $monthly }

journal.cli.backup.config.invalid.retention.value = i valori di conservazione del backup devono essere interi non negativi

journal.cli.backup.config.invalid.verification.status = lo stato di verifica del backup deve essere { $ok_value }, { $skipped_value } o { $error_value }

journal.cli.backup.config.lock.timeout = non è stato possibile acquisire il blocco per { $path } entro { $seconds } s

journal.cli.backup.config.missing.credential = manca la credenziale di backup: { $key }

journal.cli.backup.config.recovery.parse = dopo la normalizzazione, la chiave di ripristino deve avere esattamente 64 caratteri { $Crockford }

journal.cli.backup.config.stored.keys = le chiavi del backup devono essere stringhe se presenti

journal.cli.backup.config.teardown.recovery.corrupt = il registro della disattivazione e dell'eliminazione del tuo backup è danneggiato o non valido.

journal.cli.backup.config.teardown.recovery.delete = non è stato possibile eliminare il registro della disattivazione e dell'eliminazione del tuo backup.

journal.cli.backup.config.teardown.recovery.read = non è stato possibile leggere il registro della disattivazione e dell'eliminazione del tuo backup.

journal.cli.backup.config.teardown.recovery.write = non è stato possibile salvare il registro della disattivazione e dell'eliminazione del tuo backup.

journal.cli.backup.config.unsupported.backend = backend di backup non supportato

journal.cli.backup.destination.backend.prefix = Il repository deve iniziare con { $backend }: (per esempio { $example }).

journal.cli.backup.destination.hosted = { $company } gestisce lo spazio di archiviazione del tuo backup, quindi non c'è una destinazione da cambiare qui. gestiscilo nel portale dei servizi.

journal.cli.backup.destination.refused.auth.failed = la destinazione ha rifiutato le credenziali. non è stato salvato niente.

journal.cli.backup.destination.refused.bucket.not.found = queste credenziali non possono aprire un bucket con quel nome. controlla il nome del bucket nel repository. non è stato salvato niente.

journal.cli.backup.destination.refused.locked = il backup lì è occupato. riprova tra poco. non è stato salvato niente.

journal.cli.backup.destination.refused.other = non è stato possibile aprire la destinazione. controlla il repository e le credenziali, poi riprova. non è stato salvato niente.

journal.cli.backup.destination.refused.repo.missing = non è stato trovato nessun backup lì con queste credenziali. non è stato salvato niente.

journal.cli.backup.destination.refused.repository.key.refused = c'è già un backup lì che la tua chiave di ripristino non può aprire. scegli un'altra destinazione. non è stato salvato niente.

journal.cli.backup.destination.refused.timeout = la destinazione non ha risposto in tempo. controlla il repository e le credenziali, poi riprova. non è stato salvato niente.

journal.cli.backup.destination.setup.failed = non è stato possibile configurare un backup lì ({ $reason }). non è stato salvato niente.

journal.cli.backup.destination.switch.confirm = per passare, esegui di nuovo con { $confirm_new_repository_flag }.

journal.cli.backup.destination.switch.lead = è un altro repository. il tuo backup attuale resta dov'è, intatto. il tuo diario non userà più quel repository per il backup o il ripristino.

journal.cli.backup.enable.complete = Backup attivato.

journal.cli.backup.enable.complete.key = Backup attivato. La tua chiave di ripristino:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = La tua chiave di ripristino (annotala: è l'unico modo per ripristinare):{ $line_break }{ $key_grid }{ $line_break }Conferma passando la chiave al comando tramite pipe: { $command_enable }

journal.cli.backup.enable.destination.required = Imposta prima una destinazione: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = La chiave di ripristino non corrispondeva.

journal.cli.backup.enable.repository.missing = Repository non trovato; preinizializzalo o imposta { $recovery_setting } nella configurazione.

journal.cli.backup.error = Errore: { $message }

journal.cli.backup.help.destination = uso: { $syntax }

journal.cli.backup.help.offload = uso: { $syntax }

journal.cli.backup.help.recovery.key = uso: { $syntax }

journal.cli.backup.help.root = uso: { $syntax }

journal.cli.backup.hosted.field = Manca { $name }.

journal.cli.backup.init.code = L'inizializzazione del repository non è riuscita ({ $code_field }{ $returncode }).

journal.cli.backup.init.failed = l'inizializzazione del repository non è riuscita.

journal.cli.backup.init.retained = l'inizializzazione del repository non è riuscita; controlla lo stato salvato dell'operazione.

journal.cli.backup.input.io = { $stdin_stream }: errore di I/O.

journal.cli.backup.input.json = { $json_format } non valido su { $stdin_stream }: { $error }

journal.cli.backup.input.limit = la richiesta di { $stdin_stream } supera il limite di input { $json_format }.

journal.cli.backup.input.object = atteso un oggetto { $json_format } su { $stdin_stream }.

journal.cli.backup.offload.media.byte.overflow = overflow del totale dei byte dei contenuti multimediali

journal.cli.backup.offload.media.file.overflow = overflow del totale dei file dei contenuti multimediali

journal.cli.backup.offload.preview.held = l'anteprima in sola lettura del trasferimento non è disponibile. nessun trasferimento avviato.

journal.cli.backup.offload.restore.day.invalid = Giorno non valido.

journal.cli.backup.offload.restore.day.or.all = Usa un giorno o { $all_flag }, non entrambi.

journal.cli.backup.offload.restore.day.required = Fornisci un giorno o { $all_flag }.

journal.cli.backup.offload.restore.heading = ripristino dei file trasferiti nel backup:

journal.cli.backup.offload.restore.reason.archive.unbound = il tuo diario non sa in quale backup si trovino alcuni file, quindi non li ha ripristinati

journal.cli.backup.offload.restore.reason.backup.not.ready = il tuo backup non è configurato, quindi non è possibile recuperare i file trasferiti

journal.cli.backup.offload.restore.reason.destination.admission.failed = il tuo diario non ha potuto aprire il backup

journal.cli.backup.offload.restore.reason.failed = il ripristino si è fermato prima di finire

journal.cli.backup.offload.restore.reason.insufficient.free.space = non c'è abbastanza spazio libero su questo computer per riportare i file

journal.cli.backup.offload.restore.reason.ledger.degraded = non è stato possibile leggere parte del registro di ciò che c'è nel backup, quindi il tuo diario non sa cosa ripristinare

journal.cli.backup.offload.restore.reason.legacy.read.failed = non è stato possibile leggere la copia di backup dei contenuti multimediali trasferiti da una versione precedente del tuo diario, quindi non è stata ripristinata

journal.cli.backup.offload.restore.reason.legacy.review.held = non è stato possibile confrontare con il tuo backup i contenuti multimediali trasferiti da una versione precedente del tuo diario, quindi non sono stati ripristinati

journal.cli.backup.offload.restore.reason.legacy.verification.failed = la copia di backup dei contenuti multimediali trasferiti da una versione precedente del tuo diario non corrispondeva al suo registro, quindi non è stata ripristinata

journal.cli.backup.offload.restore.reason.locked = il tuo diario o il backup era occupato, quindi il ripristino si è fermato. riprova tra qualche minuto e, se succede di nuovo, chiedi aiuto

journal.cli.backup.offload.restore.reason.missing.file.after.restore = manca un file che sarebbe dovuto tornare con il ripristino

journal.cli.backup.offload.restore.reason.nothing.to.restore = non ci sono file trasferiti da ripristinare

journal.cli.backup.offload.restore.reason.rclone.unavailable = il programma { $rclone_program } non è disponibile

journal.cli.backup.offload.restore.reason.repo.missing = il tuo diario non ha trovato il backup alla sua destinazione

journal.cli.backup.offload.restore.reason.restic.unavailable = il programma di backup { $restic_program } non è disponibile

journal.cli.backup.offload.restore.reason.restore.conflict = almeno uno dei file da ripristinare ha già un altro file al suo posto. il file presente è stato conservato e la copia di backup non è stata ripristinata

journal.cli.backup.offload.restore.reason.restore.held = il tuo diario non ha potuto procedere con il ripristino

journal.cli.backup.offload.restore.reason.restore.not.published = non è stato possibile rimettere almeno un file nel tuo diario questa volta e non è stato messo niente al suo posto, quindi riprova più tardi

journal.cli.backup.offload.restore.reason.segment.identity = il tuo diario non ha potuto far corrispondere alcuni file a una delle sue registrazioni, quindi non sono stati ripristinati

journal.cli.backup.offload.restore.reason.segment.missing = la registrazione a cui appartengono alcuni file non è più nel tuo diario, quindi non sono stati ripristinati

journal.cli.backup.offload.restore.reason.stream.marker.failed = i file sono stati ripristinati, ma l'aggiornamento successivo dei registri del diario non è riuscito

journal.cli.backup.offload.restore.reason.timeout = il tuo backup ha impiegato troppo a rispondere, quindi il ripristino si è fermato

journal.cli.backup.offload.restore.reason.unknown.code = si è fermato senza un motivo ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = un file ripristinato non corrispondeva a ciò che avrebbe dovuto essere, quindi potrebbe essere danneggiato

journal.cli.backup.offload.restore.unfinished = il ripristino non si è concluso correttamente. riprova più tardi.

journal.cli.backup.offload.status.heading = trasferimento del backup:

journal.cli.backup.offload.status.invalid = stato del trasferimento non valido.

journal.cli.backup.offload.status.overflow = overflow del totale dello stato dei contenuti multimediali

journal.cli.backup.offload.use.installed = esegui `{ $command_offload_run }` con il comando { $program } installato.

journal.cli.backup.output.json = non è stato possibile generare l'output { $json_format }.

journal.cli.backup.pause.already = il backup è già in pausa.

journal.cli.backup.pause.complete = backup in pausa. esegui `{ $command_resume }` per avviarlo di nuovo.

journal.cli.backup.pause.off = il backup è disattivato, quindi non c'è niente da mettere in pausa.

journal.cli.backup.payload.backend = Manca il backend.

journal.cli.backup.payload.credential = Manca la credenziale: { $key }.

journal.cli.backup.payload.credentials = Mancano le credenziali.

journal.cli.backup.payload.recovery.key = Manca { $key_field }.

journal.cli.backup.payload.repository = Manca il repository.

journal.cli.backup.payload.unsupported = Backend non supportato.

journal.cli.backup.prune.complete = Sfoltimento secondo le regole di conservazione completato.

journal.cli.backup.prune.detail.failure.rclone.unavailable = Sfoltimento non riuscito: il programma { $rclone_program } non è disponibile. { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = Sfoltimento non riuscito: il programma di backup { $restic_program } non è disponibile. { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = Sfoltimento non riuscito: la destinazione ha rifiutato il permesso per questa scrittura.

journal.cli.backup.prune.failure.auth.failed = Sfoltimento non riuscito: la chiave di backup non ha potuto aprire la destinazione.

journal.cli.backup.prune.failure.binding.invalid = sfoltimento non riuscito: il collegamento del tuo diario al backup cifrato è stato rifiutato.

journal.cli.backup.prune.failure.binding.superseded = Sfoltimento non riuscito: un'altra copia del diario ha preso in carico il backup cifrato.

journal.cli.backup.prune.failure.broker.error = Sfoltimento non riuscito: il servizio di backup gestito da { $company } non ha potuto completare la richiesta.

journal.cli.backup.prune.failure.broker.unreachable = Sfoltimento non riuscito: non è stato possibile connettersi al servizio di backup che { $company } gestisce.

journal.cli.backup.prune.failure.bucket.not.found = Sfoltimento non riuscito: le tue credenziali non consentono di aprire il bucket indicato nel repository.

journal.cli.backup.prune.failure.failed = Sfoltimento non riuscito: si è fermato con un errore.

journal.cli.backup.prune.failure.journal.path.unresolved = Sfoltimento non riuscito: non è stato possibile trovare il tuo diario.

journal.cli.backup.prune.failure.locked = Sfoltimento non riuscito: il backup alla destinazione è bloccato, di solito da un'esecuzione ancora in corso o da una che è stata interrotta.

journal.cli.backup.prune.failure.rclone.unavailable = Sfoltimento non riuscito: il programma { $rclone_program } non è disponibile.

journal.cli.backup.prune.failure.repo.exists = Sfoltimento non riuscito: c'è già un backup lì.

journal.cli.backup.prune.failure.repo.missing = Sfoltimento non riuscito: non è stato possibile trovare la destinazione del backup.

journal.cli.backup.prune.failure.repository.unsupported = Sfoltimento non riuscito: nelle impostazioni di backup, il repository non ha il prefisso del backend corrispondente ({ $s3_backend } o { $b2_backend }).

journal.cli.backup.prune.failure.restic.unavailable = Sfoltimento non riuscito: il programma di backup { $restic_program } non è disponibile.

journal.cli.backup.prune.failure.timeout = Sfoltimento non riuscito: è durato troppo e si è fermato.

journal.cli.backup.prune.failure.unknown.code = Sfoltimento non riuscito: si è fermato senza un motivo ({ $code }).

journal.cli.backup.prune.failure.unreachable = Sfoltimento non riuscito: non è stato possibile connettersi alla destinazione.

journal.cli.backup.prune.skipped = Sfoltimento saltato (non attivo o non configurato).

journal.cli.backup.recovery.key.missing = Nessuna chiave di ripristino è impostata.

journal.cli.backup.restore.already.set.up = non è stato possibile avviare il ripristino: il tuo diario è già configurato e il ripristino non può sovrascriverlo. per usare un backup, avvia un nuovo diario e scegli il ripristino durante la configurazione iniziale.

journal.cli.backup.restore.complete = ripristino completato: { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }.

journal.cli.backup.restore.degraded.integrity.failed = ripristino terminato con un problema: { $counters }. il backup non ha superato il controllo di integrità e potrebbe essere danneggiato. il tuo diario non è stato configurato per usarlo ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.integrity.unverified = ripristino terminato con un problema: { $counters }; il controllo successivo non ha potuto confermare che il backup sia integro, quindi il tuo diario non è stato configurato per usarlo ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.other = ripristino terminato con un problema: { $counters }. il ripristino è completo, ma le prove sono parziali ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.restore.summary.missing = ripristino finito con un problema: { $counters }; il riepilogo del ripristino era mancante o malformato ({ $reason_field }{ $code }).

journal.cli.backup.restore.failed.counters = ripristino non riuscito: { $counters }.

journal.cli.backup.restore.failure.body.rebuild.failed = ripristino non riuscito: non è stato possibile ricostruire il tuo diario dai file ripristinati; { $counters }.

journal.cli.backup.restore.failure.destination.admission.failed = ripristino non riuscito: non è stato possibile connettersi alla destinazione del backup; { $counters }.

journal.cli.backup.restore.failure.destination.invalid = ripristino non riuscito: la destinazione del backup non è valida; { $counters }.

journal.cli.backup.restore.failure.destination.publish.failed = ripristino non riuscito: non è stato possibile salvare il diario ripristinato nella sua destinazione; { $counters }.

journal.cli.backup.restore.failure.full.scan.failed = ripristino non riuscito: una scansione completa del diario ripristinato non è riuscita; { $counters }.

journal.cli.backup.restore.failure.insufficient.free.space = ripristino non riuscito: non c'è abbastanza spazio libero per questo ripristino, quindi non è cambiato niente; { $counters }.

journal.cli.backup.restore.failure.integrity.check.io.failed = ripristino non riuscito: non è stato possibile controllare i file ripristinati; { $counters }.

journal.cli.backup.restore.failure.integrity.failed = ripristino non riuscito: il backup non ha superato il controllo di integrità e potrebbe essere danneggiato. il tuo diario non è stato configurato per usarlo; { $counters }.

journal.cli.backup.restore.failure.integrity.unverified = ripristino non riuscito: il controllo successivo non ha potuto confermare che il backup sia integro, quindi il tuo diario non è ancora pronto per l'uso; { $counters }. esegui di nuovo lo stesso ripristino, oppure avvia un nuovo diario.

journal.cli.backup.restore.failure.invalid.key = ripristino non riuscito: la chiave di ripristino inserita non corrisponde a questo backup; { $counters }.

journal.cli.backup.restore.failure.journal.already.set.up = ripristino non riuscito: il tuo diario è già configurato e il ripristino non può sovrascriverlo. per usare un backup, avvia un nuovo diario e scegli il ripristino durante la configurazione iniziale; { $counters }.

journal.cli.backup.restore.failure.journal.snapshot.not.found = ripristino non riuscito: non è stato trovato nessun backup del tuo diario; { $counters }.

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = ripristino non riuscito: non è stato possibile salvare la conferma di ripristino; { $counters }.

journal.cli.backup.restore.failure.recovery.key.publish.failed = ripristino non riuscito: non è stato possibile salvare la chiave di ripristino; { $counters }.

journal.cli.backup.restore.failure.restic.unavailable = ripristino non riuscito: il programma di backup { $restic_program } non è disponibile; { $counters }.

journal.cli.backup.restore.failure.restore.failed = ripristino non riuscito: il ripristino non è stato completato; { $counters }.

journal.cli.backup.restore.failure.restore.io.failed = ripristino non riuscito: non è stato possibile scrivere i file durante il ripristino; { $counters }.

journal.cli.backup.restore.failure.restore.record.failed = ripristino non riuscito: non è stato possibile registrare il risultato del ripristino; { $counters }.

journal.cli.backup.restore.failure.restore.summary.missing = ripristino non riuscito: il ripristino è finito ma manca il suo riepilogo; { $counters }.

journal.cli.backup.restore.failure.snapshot.catalog.invalid = ripristino non riuscito: l'elenco dei backup non è valido; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.failed = ripristino non riuscito: non è stato possibile recuperare l'elenco dei backup; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.io.failed = ripristino non riuscito: non è stato possibile leggere l'elenco dei backup; { $counters }.

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = ripristino non riuscito: più di un backup corrispondeva e non è stato possibile sceglierne uno automaticamente; { $counters }.

journal.cli.backup.restore.failure.unknown.code = ripristino non riuscito: si è fermato senza un motivo ({ $code }); { $counters }.

journal.cli.backup.restore.hosted.choose.ambiguous = l'istantanea '{ $snapshot }' corrisponde a più di un backup e non può essere scelta per il ripristino.

journal.cli.backup.restore.hosted.choose.cancelled = ripristino annullato prima di scegliere un backup.

journal.cli.backup.restore.hosted.choose.empty = non è stato trovato nessun backup per questo ripristino.

journal.cli.backup.restore.hosted.choose.heading = backup disponibili:

journal.cli.backup.restore.hosted.choose.invalid = inserisci un numero dall'elenco, l'ID di un'istantanea oppure { $quit } per annullare.

journal.cli.backup.restore.hosted.choose.missing = nessun backup corrispondente trovato per l'istantanea '{ $snapshot }'.

journal.cli.backup.restore.hosted.choose.noninteractive = sono disponibili più backup. esegui di nuovo con { $flag } per sceglierne uno.

journal.cli.backup.restore.hosted.choose.prompt = inserisci il numero del backup o l'ID dell'istantanea (oppure { $quit } per annullare):

journal.cli.backup.restore.hosted.done = ripristino completato.

journal.cli.backup.restore.hosted.done.snapshot = backup { $snapshot } ripristinato.

journal.cli.backup.restore.hosted.error.capability = il tuo diario non ha potuto avviare la sessione di ripristino.

journal.cli.backup.restore.hosted.error.degraded = il ripristino è finito con un problema e richiede attenzione.

journal.cli.backup.restore.hosted.error.failed = ripristino non riuscito.

journal.cli.backup.restore.hosted.error.operation.missing = il ripristino ha smesso di segnalare lo stato prima di essere completato.

journal.cli.backup.restore.hosted.error.portal.url = il tuo diario ha restituito un URL di approvazione mancante o non sicuro.

journal.cli.backup.restore.hosted.error.recovery.mismatch = l'istantanea o il sottoalbero richiesti non corrispondono al ripristino in sospeso ({ $snapshot }, { $subtree }).

journal.cli.backup.restore.hosted.error.recovery.not.hosted = il tuo diario è in pausa durante il ripristino dal tuo spazio di archiviazione, non dal backup cifrato gestito da { $company }. esegui invece { $cmd }.

journal.cli.backup.restore.hosted.error.recovery.state = il tuo diario è in pausa in ripristino ({ $state }) e al momento non può avviare il ripristino di un backup cifrato gestito da { $company }. esegui { $cmd } per controllarlo.

journal.cli.backup.restore.hosted.error.refused = il ripristino è stato rifiutato.

journal.cli.backup.restore.hosted.error.subscription = il backup cifrato non è ancora attivo. finisci di attivarlo nel portale dei servizi, poi riprova il ripristino.

journal.cli.backup.restore.hosted.error.timeout = tempo scaduto durante l'attesa dell'approvazione del ripristino.

journal.cli.backup.restore.hosted.help = uso: { $cmd }{ $line_break }{ $line_break }ripristina un backup cifrato gestito da { $company } durante la configurazione iniziale o il ripristino in pausa di quel backup, tramite la connessione locale del diario in esecuzione.{ $line_break }{ $line_break }opzioni:{ $line_break }  { $flag_file }  leggi la chiave di ripristino da un file{ $line_break }  { $flag_stdin }        leggi la chiave di ripristino dallo standard input{ $line_break }  { $flag_snap }           ID dell'istantanea da ripristinare (o verificare nel ripristino){ $line_break }  { $flag_sub }       verifica il sottoalbero atteso{ $line_break }  { $flag_wait }       secondi di attesa per l'approvazione nel portale dei servizi (predefinito 900){ $line_break }  { $flag_poll }      secondi tra i controlli di stato (predefinito 2){ $line_break }  { $flag_no_qr }                     salta la stampa di un codice QR nel terminale{ $line_break }  { $flag_ascii }                  disegna il codice QR nel terminale con ASCII semplice{ $line_break }  { $flag_json }                      stampa un solo risultato JSON (il link di approvazione va su stderr)

journal.cli.backup.restore.hosted.portal = approva il ripristino nel portale dei servizi (qualsiasi browser): { $url }

journal.cli.backup.restore.hosted.prompt.key = chiave di ripristino:

journal.cli.backup.restore.hosted.usage.missing.value = valore mancante per { $flag }.

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } deve essere un numero intero positivo di secondi.

journal.cli.backup.restore.hosted.usage.unknown = opzione o argomento sconosciuto per { $cmd }: { $arg }

journal.cli.backup.restore.hosted.waiting = in attesa di approvazione nel portale dei servizi…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = Non è riuscita nemmeno la registrazione del risultato: non è stato possibile ricostruire il tuo diario dai file ripristinati.

journal.cli.backup.restore.recording.failure.destination.admission.failed = Non è riuscita nemmeno la registrazione del risultato: non è stato possibile connettersi alla destinazione del backup.

journal.cli.backup.restore.recording.failure.destination.invalid = Non è riuscita nemmeno la registrazione del risultato: la destinazione del backup non è valida.

journal.cli.backup.restore.recording.failure.destination.publish.failed = Non è riuscita nemmeno la registrazione del risultato: non è stato possibile salvare il diario ripristinato nella sua destinazione.

journal.cli.backup.restore.recording.failure.full.scan.failed = Non è riuscita nemmeno la registrazione del risultato: una scansione completa del diario ripristinato non è riuscita.

journal.cli.backup.restore.recording.failure.insufficient.free.space = Non è riuscita nemmeno la registrazione del risultato: non c'è abbastanza spazio libero per questo ripristino, quindi non è cambiato niente.

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = Non è riuscita nemmeno la registrazione del risultato: non è stato possibile controllare i file ripristinati.

journal.cli.backup.restore.recording.failure.integrity.failed = Non è riuscita nemmeno la registrazione del risultato: il backup non ha superato il controllo di integrità e potrebbe essere danneggiato, quindi il tuo diario non è stato configurato per usarlo.

journal.cli.backup.restore.recording.failure.integrity.unverified = Non è riuscita nemmeno la registrazione del risultato: il controllo successivo non ha potuto confermare che il backup sia integro, quindi il tuo diario non è ancora pronto per l'uso.

journal.cli.backup.restore.recording.failure.invalid.key = Non è riuscita nemmeno la registrazione del risultato: la chiave di ripristino inserita non corrisponde a questo backup.

journal.cli.backup.restore.recording.failure.journal.already.set.up = Non è riuscita nemmeno la registrazione del risultato: il tuo diario è già configurato e il ripristino non può sovrascriverlo. per usare un backup, avvia un nuovo diario e scegli il ripristino durante la configurazione iniziale.

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = Non è riuscita nemmeno la registrazione del risultato: non è stato trovato nessun backup del tuo diario.

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = Non è riuscita nemmeno la registrazione del risultato: non è stato possibile salvare la conferma di ripristino.

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = Non è riuscita nemmeno la registrazione del risultato: non è stato possibile salvare la chiave di ripristino.

journal.cli.backup.restore.recording.failure.restic.unavailable = Non è riuscita nemmeno la registrazione del risultato: il programma di backup { $restic_program } non è disponibile.

journal.cli.backup.restore.recording.failure.restore.failed = Non è riuscita nemmeno la registrazione del risultato: il ripristino non è stato completato.

journal.cli.backup.restore.recording.failure.restore.io.failed = Non è riuscita nemmeno la registrazione del risultato: non è stato possibile scrivere i file durante il ripristino.

journal.cli.backup.restore.recording.failure.restore.record.failed = Non è riuscita nemmeno la registrazione del risultato: non è stato possibile registrare il risultato del ripristino.

journal.cli.backup.restore.recording.failure.restore.summary.missing = Non è riuscita nemmeno la registrazione del risultato: il ripristino è finito ma manca il suo riepilogo.

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = Non è riuscita nemmeno la registrazione del risultato: l'elenco dei backup non è valido.

journal.cli.backup.restore.recording.failure.snapshot.list.failed = Non è riuscita nemmeno la registrazione del risultato: non è stato possibile recuperare l'elenco dei backup.

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = Non è riuscita nemmeno la registrazione del risultato: non è stato possibile leggere l'elenco dei backup.

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = Non è riuscita nemmeno la registrazione del risultato: più di un backup corrispondeva e non è stato possibile sceglierne uno automaticamente.

journal.cli.backup.restore.recording.failure.unknown.code = Non è riuscita nemmeno la registrazione del risultato: il ripristino si è interrotto senza indicare il motivo ({ $code }).

journal.cli.backup.restore.unrecorded = ripristino completato, ma registrare il risultato non è riuscito: { $counters } ({ $reason_field }{ $restore_record }).

journal.cli.backup.resume.complete = backup ripreso. il prossimo backup viene eseguito secondo la sua pianificazione abituale.

journal.cli.backup.resume.not.paused = il backup non è in pausa.

journal.cli.backup.rotation.failed = Rotazione della chiave di ripristino non riuscita.

journal.cli.backup.rotation.failure.access = Rotazione non riuscita: la destinazione ha rifiutato il permesso per questa scrittura.

journal.cli.backup.rotation.failure.auth.failed = Rotazione non riuscita: la chiave di backup non ha potuto aprire la destinazione.

journal.cli.backup.rotation.failure.binding.invalid = rotazione non riuscita: il collegamento del tuo diario al backup cifrato è stato rifiutato.

journal.cli.backup.rotation.failure.binding.superseded = Rotazione non riuscita: un'altra copia del diario ha preso in carico il backup cifrato.

journal.cli.backup.rotation.failure.broker.error = Rotazione non riuscita: il servizio di backup gestito da { $company } non ha potuto completare la richiesta.

journal.cli.backup.rotation.failure.broker.unreachable = Rotazione non riuscita: non è stato possibile connettersi al servizio di backup che { $company } gestisce.

journal.cli.backup.rotation.failure.bucket.not.found = Rotazione non riuscita: le tue credenziali non consentono di aprire il bucket indicato nel repository.

journal.cli.backup.rotation.failure.failed = Rotazione non riuscita: si è fermata con un errore.

journal.cli.backup.rotation.failure.journal.path.unresolved = Rotazione non riuscita: non è stato possibile trovare il tuo diario.

journal.cli.backup.rotation.failure.locked = Rotazione non riuscita: il backup alla destinazione è bloccato, di solito da un'esecuzione ancora in corso o da una che è stata interrotta.

journal.cli.backup.rotation.failure.rclone.unavailable = Rotazione non riuscita: il programma { $rclone_program } non è disponibile.

journal.cli.backup.rotation.failure.repo.exists = Rotazione non riuscita: c'è già un backup lì.

journal.cli.backup.rotation.failure.repo.missing = Rotazione non riuscita: non è stato possibile trovare la destinazione del backup.

journal.cli.backup.rotation.failure.repository.unsupported = Rotazione non riuscita: nelle impostazioni di backup, il repository non ha il prefisso del backend corrispondente ({ $s3_backend } o { $b2_backend }).

journal.cli.backup.rotation.failure.restic.unavailable = Rotazione non riuscita: il programma di backup { $restic_program } non è disponibile.

journal.cli.backup.rotation.failure.timeout = Rotazione non riuscita: è durata troppo e si è fermata.

journal.cli.backup.rotation.failure.unknown.code = Rotazione non riuscita: si è fermata senza un motivo ({ $code }).

journal.cli.backup.rotation.failure.unreachable = Rotazione non riuscita: non è stato possibile connettersi alla destinazione.

journal.cli.backup.rotation.key = Nuova chiave di ripristino (annotala):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.skipped = Rotazione della chiave di ripristino saltata (backup non configurato).

journal.cli.backup.run.complete = Backup completato (istantanea { $snapshot }).

journal.cli.backup.run.failure.access = Backup non riuscito: la destinazione ha rifiutato il permesso per questa scrittura.

journal.cli.backup.run.failure.auth.failed = Backup non riuscito: la chiave di backup non ha potuto aprire la destinazione.

journal.cli.backup.run.failure.binding.invalid = backup non riuscito: il collegamento del tuo diario al backup cifrato è stato rifiutato.

journal.cli.backup.run.failure.binding.superseded = Backup non riuscito: un'altra copia del diario ha preso in carico il backup cifrato.

journal.cli.backup.run.failure.broker.error = Backup non riuscito: il servizio di backup gestito da { $company } non ha potuto completare la richiesta.

journal.cli.backup.run.failure.broker.unreachable = Backup non riuscito: non è stato possibile connettersi al servizio di backup che { $company } gestisce.

journal.cli.backup.run.failure.bucket.not.found = Backup non riuscito: le tue credenziali non consentono di aprire il bucket indicato nel repository.

journal.cli.backup.run.failure.failed = Backup non riuscito: si è fermato con un errore.


journal.cli.backup.run.failure.journal.path.unresolved = Backup non riuscito: non è stato possibile trovare il tuo diario.

journal.cli.backup.run.failure.locked = Backup non riuscito: il backup alla destinazione è bloccato, di solito da un'esecuzione ancora in corso o da una che è stata interrotta.

journal.cli.backup.run.failure.rclone.unavailable = Backup non riuscito: il programma { $rclone_program } non è disponibile.

journal.cli.backup.run.failure.repo.exists = Backup non riuscito: c'è già un backup lì.

journal.cli.backup.run.failure.repo.missing = Backup non riuscito: non è stato possibile trovare la destinazione del backup.

journal.cli.backup.run.failure.repository.unsupported = Backup non riuscito: nelle impostazioni di backup, il repository non ha il prefisso del backend corrispondente ({ $s3_backend } o { $b2_backend }).

journal.cli.backup.run.failure.restic.unavailable = Backup non riuscito: il programma di backup { $restic_program } non è disponibile.

journal.cli.backup.run.failure.timeout = Backup non riuscito: è durato troppo e si è fermato.

journal.cli.backup.run.failure.unknown.code = Backup non riuscito: si è fermato senza un motivo ({ $code }).

journal.cli.backup.run.failure.unreachable = Backup non riuscito: non è stato possibile connettersi alla destinazione.

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
    [one] Backup parziale (istantanea { $snapshot }). Non è stato possibile leggere 1 file, quindi non è incluso. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
    [many] Backup parziale (istantanea { $snapshot }). Non è stato possibile leggere { $count } di file, quindi non sono inclusi. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
   *[other] Backup parziale (istantanea { $snapshot }). Non è stato possibile leggere { $count } file, quindi non sono inclusi. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
}

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
    [one] Backup parziale (istantanea { $snapshot }). Non è stato possibile leggere 1 file, quindi non è incluso. Il primo: { $reason }. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
    [many] Backup parziale (istantanea { $snapshot }). Non è stato possibile leggere { $count } di file, quindi non sono inclusi. Il primo: { $reason }. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
   *[other] Backup parziale (istantanea { $snapshot }). Non è stato possibile leggere { $count } file, quindi non sono inclusi. Il primo: { $reason }. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
}

journal.cli.backup.run.partial.snapshot.unmeasured = Backup parziale (istantanea { $snapshot }). non è stato possibile leggere alcuni file, quindi non sono inclusi. Esegui di nuovo `{ $command_run }` quando avrai risolto il problema.

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
    [one] Backup parziale. Non è stato possibile leggere 1 file, quindi non è incluso, e non è stato possibile confermare l'istantanea. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
    [many] Backup parziale. Non è stato possibile leggere { $count } di file, quindi non sono inclusi, e non è stato possibile confermare l'istantanea. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
   *[other] Backup parziale. Non è stato possibile leggere { $count } file, quindi non sono inclusi, e non è stato possibile confermare l'istantanea. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
}

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
    [one] Backup parziale. Non è stato possibile leggere 1 file, quindi non è incluso, e non è stato possibile confermare l'istantanea. Il primo: { $reason }. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
    [many] Backup parziale. Non è stato possibile leggere { $count } di file, quindi non sono inclusi, e non è stato possibile confermare l'istantanea. Il primo: { $reason }. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
   *[other] Backup parziale. Non è stato possibile leggere { $count } file, quindi non sono inclusi, e non è stato possibile confermare l'istantanea. Il primo: { $reason }. Esegui di nuovo `{ $command }` quando avrai risolto il problema.
}

journal.cli.backup.run.partial.unconfirmed.unmeasured = Backup parziale. non è stato possibile leggere alcuni file, quindi non sono inclusi, e non è stato possibile confermare l'istantanea. Esegui di nuovo `{ $command_run }` quando avrai risolto il problema.

journal.cli.backup.run.skipped = Backup saltato (non attivo o non configurato).

journal.cli.backup.teardown.backup.only.held = il tuo backup tiene l'unica copia di alcuni dei tuoi contenuti multimediali, quindi non è stata fatta nessuna modifica al backup. ripristina prima tutto dalla pagina del backup, poi riprova.

journal.cli.backup.teardown.confirm = Per disattivare ed eliminare il backup usa { $yes_flag }. Verranno rimosse tutte le istantanee.

journal.cli.backup.teardown.prelaunch.held = disattivare ed eliminare il tuo backup non è disponibile qui. non è stata fatta nessuna modifica al backup.

journal.cli.backup.usage.destination = { $command }: errore: argomenti non riconosciuti: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: errore: i seguenti argomenti sono obbligatori: { $required }

journal.cli.backup.usage.missing.offload = { $command }: errore: i seguenti argomenti sono obbligatori: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: errore: i seguenti argomenti sono obbligatori: { $required }

journal.cli.backup.usage.missing.root = { $command }: errore: i seguenti argomenti sono obbligatori: { $required }

journal.cli.backup.usage.offload = { $command }: errore: argomenti non riconosciuti: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: errore: argomenti non riconosciuti: { $arguments }

journal.cli.backup.usage.root = { $command }: errore: argomenti non riconosciuti: { $arguments }

journal.cli.client.date.short = { $weekday } { $day } { $month }

journal.cli.client.date.short.year = { $weekday } { $day } { $month } '{ $year }

journal.cli.client.erase.backups.conflict = Errore: scegli { $from_backups } o { $skip_backups }, non entrambi.

journal.cli.client.erase.backups.missing = Errore: il backup non è configurato, quindi non ci sono backup da cui rimuoverlo.

journal.cli.client.erase.backups.next = La rimozione dai tuoi backup è il prossimo passo.

journal.cli.client.erase.backups.resume = Verrà rimosso dai tuoi backup quando riprenderai il backup.

journal.cli.client.erase.backups.unchecked = Errore: non è stato possibile controllare i tuoi backup proprio ora. Riprova, oppure passa { $skip_backups } per cancellare senza rimuoverlo dai tuoi backup.

journal.cli.client.error.detail = Errore: { $detail }

journal.cli.client.error.malformed = non è stato possibile leggere la risposta del diario.

journal.cli.client.error.not.set.up = il tuo diario non è ancora configurato. completa la configurazione iniziale e riprova.

journal.cli.client.error.target.unavailable = non è stato possibile connettersi al diario selezionato. controlla che sia in esecuzione e che il socket o la porta gli appartengano. per selezionare una porta TCP, imposta { $variable }.

journal.cli.client.error.target.unavailable.v2 = non è stato possibile connettersi al diario selezionato. assicurati che il tuo diario sia in esecuzione (esegui { $up_cmd }, apri l'app del diario o controlla { $doctor_cmd }), oppure imposta { $variable } per selezionare una porta TCP. per connettere un agente di programmazione, esegui { $mcp_cmd }.

journal.cli.client.error.timeout = Il diario non ha risposto in tempo.

journal.cli.client.error.unreachable = non è stato possibile connettersi al tuo diario tramite { $http }.

journal.cli.client.error.unreachable.v2 = non è stato possibile connettersi al tuo diario tramite { $http }. assicurati che il tuo diario sia in esecuzione (esegui { $up_cmd }, apri l'app del diario o controlla { $doctor_cmd }). per connettere un agente di programmazione, esegui { $mcp_cmd }.

journal.cli.client.error.unreadable = Il diario ha restituito un errore illeggibile.

journal.cli.client.lock.acquire = non è stato possibile acquisire il blocco sidecar: { $error }

journal.cli.client.lock.open = non è possibile aprire il file di blocco: { $error }

journal.cli.client.missing.argument = Errore: argomento mancante { $argument }

journal.cli.client.network.cli.pair.join.hint = abbina questo dispositivo con:

journal.cli.client.network.cli.pair.local.network.closed = non è possibile avviare l'abbinamento. il tuo diario è chiuso ai dispositivi sulla tua rete. esegui `{ $call_open }` per abbinare un altro dispositivo sulla tua rete, oppure attiva la tua rete privata per abbinare tramite il relay.

journal.cli.client.network.cli.pair.no.lan.address = non è possibile avviare l'abbinamento. il tuo diario non è ancora raggiungibile su un indirizzo di rete. attiva la tua rete privata per abbinare da qualsiasi luogo, oppure connetti questo dispositivo alla tua rete di casa.

journal.cli.client.network.clients.empty = Nessun client autorizzato.

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  visto l'ultima volta { $when }

journal.cli.client.network.device.fingerprint.absent = Nessun dispositivo abbinato con impronta { $fingerprint }

journal.cli.client.network.device.label.absent = Nessun dispositivo abbinato con etichetta { $label }

journal.cli.client.network.device.label.cleared = Etichetta del dispositivo rimossa.

journal.cli.client.network.device.label.set = Etichetta del dispositivo impostata su: { $label }

journal.cli.client.network.devices.empty = Ancora nessun dispositivo abbinato.

journal.cli.client.network.devices.seen = - { $label } · aggiunto { $added } · visto l'ultima volta { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = Dispositivi abbinati: { $total }

journal.cli.client.network.journal.id = id del diario:     { $id }

journal.cli.client.network.label.options = Errore: specifica { $label } oppure { $clear }

journal.cli.client.network.linked.systems.heading = Sistemi collegati:

journal.cli.client.network.listen.state = stato { $protocol }: (interroga { $convey } { $path } per lo stato in tempo reale)

journal.cli.client.network.local.network.open = il tuo diario è aperto ai dispositivi sulla tua rete. i dispositivi sulla stessa rete possono abbinarsi direttamente al tuo diario.

journal.cli.client.network.local.network.this.pc = il tuo diario è chiuso ai dispositivi sulla tua rete. puoi ancora abbinare l'app di { $brand } su questo computer. puoi abbinare dispositivi tramite il relay una volta attivata la tua rete privata.

journal.cli.client.network.local.network.windows.asks = windows potrebbe chiedere se journal può usare la tua rete. con un account standard, un amministratore deve consentirlo. se windows non ha chiesto e da un dispositivo non è ancora stato possibile connettersi al tuo diario, una scelta precedente in windows potrebbe bloccare journal. un amministratore può consentirlo in { $security }, sotto { $firewall }.

journal.cli.client.network.mark.none = l'identità del tuo diario viene creata quando la sua marca viene fissata durante la configurazione iniziale.

journal.cli.client.network.mark.unavailable = marca del tuo diario: non disponibile ora

journal.cli.client.network.observer.pause = { $verb } non è ancora disponibile.

journal.cli.client.network.operation = operazione: { $phase }

journal.cli.client.network.option.float = Errore: l'opzione richiede un valore in virgola mobile.

journal.cli.client.network.pair.complete = Richiesta di abbinamento completata; il dispositivo dovrebbe comparire in `{ $command }`.

journal.cli.client.network.pair.device = Dispositivo: { $device }

journal.cli.client.network.pair.expired = Tempo scaduto. Codice di abbinamento scaduto.

journal.cli.client.network.pair.fingerprint = impronta { $ca }: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = Marca: { $mark }

journal.cli.client.network.pair.paired = Abbinato: { $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent } { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }impronta: { $fingerprint }

journal.cli.client.network.pair.wait = In attesa del sistema collegato…

journal.cli.client.network.portal.approve = continua per approvare → { $url }

journal.cli.client.network.posture.direct = modalità di connessione: diretta

journal.cli.client.network.posture.private = modalità di connessione: rete privata

journal.cli.client.network.private.enrolled = iscrizione: sì

journal.cli.client.network.private.link.needs.subscription = la tua rete privata non è ancora attiva. il tuo consenso è salvato. finisci di attivarla nel portale dei servizi, poi attivala di nuovo qui:

journal.cli.client.network.private.link.setting.up = configurazione della tua rete privata in corso...

journal.cli.client.network.private.link.subscribing = la tua rete privata non è ancora attiva. il tuo consenso è salvato. completa l'attivazione nel portale dei servizi entro un'ora e il tuo diario rileverà il cambiamento automaticamente:

journal.cli.client.network.private.state.enabled = stato: attivo

journal.cli.client.network.private.state.inconsistent = stato: da riparare

journal.cli.client.network.private.state.not.enabled = stato: non attivo

journal.cli.client.network.private.state.other = stato: { $state }

journal.cli.client.network.private.state.unknown = stato: sconosciuto

journal.cli.client.network.private.unenrolled = iscrizione: no

journal.cli.client.network.reach.direct = Modalità di connessione: diretta

journal.cli.client.network.reach.private = Modalità di connessione: rete privata

journal.cli.client.network.relay.url = URL del relay: { $url }

journal.cli.client.network.role.invalid = ruolo non valido; è atteso uno tra: { $phone }, { $observer }

journal.cli.client.network.status.enrolled = Iscrizione:      sì

journal.cli.client.network.status.network.enabled = Rete privata: attiva

journal.cli.client.network.status.network.inconsistent = Rete privata: da riparare

journal.cli.client.network.status.network.not.enabled = Rete privata: non attiva

journal.cli.client.network.status.network.other = Rete privata: { $state }

journal.cli.client.network.status.network.unknown = Rete privata: sconosciuta

journal.cli.client.network.status.relay = URL del relay:     { $url }

journal.cli.client.network.status.relay.absent = URL del relay:     assente

journal.cli.client.network.status.unenrolled = Iscrizione:      no

journal.cli.client.network.time.day = { $quantity ->
    [one] { $quantity } giorno fa
    [many] { $quantity } di giorni fa
   *[other] { $quantity } giorni fa
}

journal.cli.client.network.time.hour = { $quantity ->
    [one] { $quantity } ora fa
    [many] { $quantity } di ore fa
   *[other] { $quantity } ore fa
}

journal.cli.client.network.time.minute = { $quantity ->
    [one] { $quantity } minuto fa
    [many] { $quantity } di minuti fa
   *[other] { $quantity } minuti fa
}

journal.cli.client.network.time.month = { $quantity ->
    [one] { $quantity } mese fa
    [many] { $quantity } di mesi fa
   *[other] { $quantity } mesi fa
}

journal.cli.client.network.time.second = { $quantity ->
    [one] { $quantity } secondo fa
    [many] { $quantity } di secondi fa
   *[other] { $quantity } secondi fa
}

journal.cli.client.network.time.week = { $quantity ->
    [one] { $quantity } settimana fa
    [many] { $quantity } di settimane fa
   *[other] { $quantity } settimane fa
}

journal.cli.client.network.timeout.integer = Errore: l'opzione { $flag } richiede un intero.

journal.cli.client.network.unpaired = Dissociato.

journal.cli.client.option.required = Errore: l'opzione { $option } è obbligatoria.

journal.cli.client.option.unknown = Errore: opzione sconosciuta { $option }.

journal.cli.client.option.value = Errore: l'opzione { $option } richiede un argomento.

journal.cli.client.port.invalid = { $variable } deve essere un intero da 1 a 65535.

journal.cli.client.qr.too.large = il link è troppo lungo per essere mostrato come codice { $qr } da terminale; copia il link qui sopra.

journal.cli.client.stdin.read = non è stato possibile leggere { $input } dal client nativo di { $brand }: { $error }

journal.cli.client.transport.timeout = { $method } { $path } ha superato il timeout locale di { $service } (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } ha superato il timeout locale di { $service } (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = Spostato '{ $name }' nel cestino.

journal.cli.client.trash.moved.day = Spostato '{ $name }' nel cestino. Verrà cancellato { $day } se non lo ripristini.

journal.cli.client.trash.moved.failed = Spostato '{ $name }' nel cestino. Non è stato possibile cancellarlo ora.

journal.cli.client.trash.moved.failed.day = Spostato '{ $name }' nel cestino. Non è stato possibile cancellarlo ora. Verrà cancellato { $day } se non lo ripristini.

journal.cli.importer.arg.archive.conflict.commands = argomenti non riconosciuti: comandi dell'archivio audio in conflitto

journal.cli.importer.arg.archive.conflict.flags = argomenti non riconosciuti: flag dell'archivio audio in conflitto

journal.cli.importer.arg.archive.identity.scope = --archive-identity è valido solo con --audio-archive

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity deve essere un identificatore SHA-256

journal.cli.importer.arg.error = solstone journal importer: errore: { $detail }

journal.cli.importer.arg.expected.one = argomento { $argument }: manca un valore

journal.cli.importer.arg.facet.scope = --facet è valido solo quando si importa un solo file audio o di testo oppure un'importazione del corpo

journal.cli.importer.arg.invalid.int = argomento { $flag }: valore int non valido: '{ $value }'

journal.cli.importer.arg.media.required = i seguenti argomenti sono obbligatori: media

journal.cli.importer.arg.offset.limit.scope = argomenti non riconosciuti: --offset/--limit sono validi solo con --audio-archive-members

journal.cli.importer.arg.resume.scope = argomenti non riconosciuti: --resume è valido solo con --audio-archive

journal.cli.importer.arg.source.zone.scope = argomenti non riconosciuti: --source-zone è valido solo con --audio-archive

journal.cli.importer.arg.unrecognized = argomenti non riconosciuti: { $arguments }

journal.cli.importer.arg.usage = uso: solstone journal importer [-h] [opzioni] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = archivio audio { $run_id }: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.changed = l'archivio audio è cambiato dopo l'anteprima; mostra di nuovo l'anteprima

journal.cli.importer.audio.archive.complete.line2 = salvato: { $parts } in { $tiles }; in attesa di elaborazione: { $pending }, elaborate: { $processed }, non disponibili: { $unavailable }, rifiutate: { $rejected }

journal.cli.importer.audio.archive.dry.run.resume = usa --audio-archive-status per controllare lo stato di un'esecuzione già ammessa

journal.cli.importer.audio.archive.failed = archivio audio non riuscito: { $error }

journal.cli.importer.audio.archive.folder.needs.zone = una cartella richiede --source-zone

journal.cli.importer.audio.archive.left.out.header = esclusi:

journal.cli.importer.audio.archive.left.out.inline = esclusi: { $counts }

journal.cli.importer.audio.archive.members.failed = non è stato possibile elencare gli elementi dell'archivio audio: { $error }

journal.cli.importer.audio.archive.members.summary = elementi dell'archivio audio: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = anteprima dell'archivio audio: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.progress.saved = salvataggio: { $saved } su { $total } ({ $tiles })

journal.cli.importer.audio.archive.span.line = intervallo: { $span }

journal.cli.importer.audio.archive.span.none = nessuno

journal.cli.importer.audio.archive.span.range = da { $first } a { $last }

journal.cli.importer.audio.archive.status.failed = non è stato possibile leggere lo stato dell'archivio audio: { $error }

journal.cli.importer.audio.archive.status.summary = stato dell'archivio audio: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = il fuso orario è cambiato dopo l'anteprima; mostra di nuovo l'anteprima

journal.cli.importer.audio.complete = Importazione audio generica completata: { $outcome }

journal.cli.importer.audio.dropped.notice = non è stato possibile importare parte di questa registrazione: { $ranges } dall'inizio. le altre parti sono nel tuo diario. importare di nuovo il file le aggiungerebbe una seconda volta.

journal.cli.importer.audio.dropped.range = da { $start } a { $end }

journal.cli.importer.audio.failed = importazione audio non riuscita: { $error }

journal.cli.importer.audio.manifest.failed = l'importazione audio è stata salvata nel tuo diario, ma non è stato possibile segnare questo file come importato, quindi importarlo di nuovo lo aggiungerebbe una seconda volta: { $error }

journal.cli.importer.audio.processing.failed = elaborazione dell'importazione audio non riuscita: { $segments }

journal.cli.importer.audio.processing.stalled = l'importazione audio era ancora in elaborazione quando l'importatore ha smesso di aspettare: { $segments }

journal.cli.importer.audio.runtime.failed = ambiente di esecuzione dell'importazione audio non riuscito: { $error }

journal.cli.importer.backends.header = Backend sincronizzabili:

journal.cli.importer.blog.by = di { $value }

journal.cli.importer.blog.choose = scegli…

journal.cli.importer.blog.clock = quando gli orologi sono tornati indietro, quale occorrenza dell'ora devono usare queste voci?

journal.cli.importer.blog.comments = includi i commenti con i rispettivi autori

journal.cli.importer.blog.conflict = aggiungere questa versione di { $value } anche al tuo diario?

journal.cli.importer.blog.current.mood = umore annotato: { $value }

journal.cli.importer.blog.current.music = musica: { $value }

journal.cli.importer.blog.description = porta post e commenti di un vecchio blog nel tuo diario

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = la prima occorrenza

journal.cli.importer.blog.future = voci con data futura

journal.cli.importer.blog.kept = il tuo diario ha conservato una copia dell'esportazione del tuo blog

journal.cli.importer.blog.later = la seconda occorrenza

journal.cli.importer.blog.links = riferimenti a contenuti multimediali tenuti come link: { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = voci senza una data utilizzabile

journal.cli.importer.blog.missingid = voci senza un ID

journal.cli.importer.blog.name = nome di questo blog (usa lo stesso nome per le altre sue esportazioni)

journal.cli.importer.blog.no = no

journal.cli.importer.blog.on = risposta al post { $value }

journal.cli.importer.blog.originals = conserva copie dei contenuti multimediali allegati

journal.cli.importer.blog.orphans = risposte senza un post corrispondente in questa esportazione: { $value }

journal.cli.importer.blog.other = un altro sito di blog

journal.cli.importer.blog.partial = continuare senza gli elementi elencati sopra?

journal.cli.importer.blog.platform = da dove proviene questo blog?

journal.cli.importer.blog.reply = risposta

journal.cli.importer.blog.revised = un'altra versione di questa voce

journal.cli.importer.blog.revision = aggiungi questa versione

journal.cli.importer.blog.skip = salta questa versione

journal.cli.importer.blog.skipped = voci saltate: { $value }

journal.cli.importer.blog.undated = data della risposta sconosciuta, mostrata alla data del post

journal.cli.importer.blog.unplacedmedia = contenuti multimediali senza un post corrispondente

journal.cli.importer.blog.untitled = post senza titolo

journal.cli.importer.blog.yes = sì

journal.cli.importer.blog.zone = fuso orario usato dal blog

journal.cli.importer.body.apple.already.ran = questa importazione è già stata eseguita, quindi non è stato importato niente. avviane una nuova dalla scheda di Apple Health.

journal.cli.importer.body.apple.card.only = --import-id serve solo a salvare un'esportazione di Apple Health dalla sua scheda, quindi non è stato importato niente.

journal.cli.importer.body.apple.preview.intro = sembra un'esportazione di Apple Health. il salvataggio legge questi dati: { $head } e { $tail }.

journal.cli.importer.body.apple.preview.moves = { $quantity ->
    [one] dire di sì può spostare fino a 1 voce già elencata sotto un'altra faccetta.
    [many] dire di sì può spostare fino a { $count } di voci già elencate sotto un'altra faccetta.
   *[other] dire di sì può spostare fino a { $count } voci già elencate sotto un'altra faccetta.
}

journal.cli.importer.body.apple.preview.span = va da { $first } a { $last }: { $workouts }, { $nights } (dalle fasi del sonno), { $mindful }, { $readings }, { $daily } e { $logged }.

journal.cli.importer.body.apple.reads.daily = totali del giorno come passi e distanza

journal.cli.importer.body.apple.reads.logged = elementi annotati come cibo e sintomi

journal.cli.importer.body.apple.reads.mindful = tempo di consapevolezza

journal.cli.importer.body.apple.reads.readings = frequenza cardiaca e altre misurazioni

journal.cli.importer.body.apple.reads.sleep = sonno

journal.cli.importer.body.apple.reads.workouts = allenamenti

journal.cli.importer.body.apple.unknown.import = --import-id non corrisponde a nessuna importazione. non è stato importato niente.

journal.cli.importer.body.apple.whole = un'importazione di Apple Health legge sempre l'intera esportazione e non accetta --date-from, --date-to o --force. non è stato salvato niente; avvia di nuovo l'importazione senza queste opzioni.

journal.cli.importer.body.apple.wrong.export = quell'importazione non contiene questa esportazione. non è stato importato niente.

journal.cli.importer.body.days.hidden = { $quantity ->
    [one] 1 giorno di dati del corpo è stato nascosto nell'archivio compresso, quindi è nascosto anche in questo diario.
    [many] { $count } di giorni di dati del corpo sono stati nascosti nell'archivio compresso, quindi sono nascosti anche in questo diario.
   *[other] { $count } giorni di dati del corpo sono stati nascosti nell'archivio compresso, quindi sono nascosti anche in questo diario.
}

journal.cli.importer.body.facet.ask.existing = vuoi archiviare i tuoi allenamenti, il sonno e gli altri dati del corpo nella faccetta che hai chiamato { $facet }?

journal.cli.importer.body.facet.ask.make.body = vuoi creare una faccetta del corpo per i tuoi allenamenti, il sonno e gli altri dati del corpo?

journal.cli.importer.body.facet.ask.unmute = la tua faccetta del corpo è silenziata. vuoi riattivarla per i tuoi allenamenti, il sonno e gli altri dati del corpo?

journal.cli.importer.body.facet.moves.body = { $quantity ->
    [one] un sì può spostare fino a 1 voce già elencata nella vista delle attività, da { $from }.
    [many] un sì può spostare fino a { $count } di voci già elencate nella vista delle attività, da { $from }.
   *[other] un sì può spostare fino a { $count } voci già elencate nella vista delle attività, da { $from }.
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
    [one] un sì sposta 1 allenamento già archiviato, da { $from }.
    [many] un sì sposta { $count } di allenamenti già archiviati, da { $from }.
   *[other] un sì sposta { $count } allenamenti già archiviati, da { $from }.
}

journal.cli.importer.body.facet.no.means.body = se dici no, i nuovi allenamenti e il sonno non vengono elencati nella vista delle attività, e gli agenti limitati ad alcune faccette non li vedranno. la ricerca e la vista del corpo li mostrano comunque.

journal.cli.importer.body.facet.no.means.strava = se dici no, i nuovi allenamenti non vengono elencati nella vista delle attività, non ne derivano persone o cose, e gli agenti limitati ad alcune faccette non li vedranno. la ricerca e la vista del corpo li mostrano comunque.

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = non è stato possibile salvare la tua risposta: { $error }

journal.cli.importer.body.oura.bad.date = { $flag } accetta una data come 2026-01-31, e { $text } non lo è. non è stato letto niente.

journal.cli.importer.body.oura.date.to.needs.from = per usare --date-to, indica anche --date-from. non è stato letto niente.

journal.cli.importer.body.oura.range.future = l'intervallo va oltre oggi. Oura non ha ancora dati per quei giorni e non è stato letto niente.

journal.cli.importer.body.oura.window.conflict = usa --window-days o le date, non entrambi. non è stato letto niente.

journal.cli.importer.body.oura.window.zero = --window-days ha bisogno di almeno un giorno. non è stato letto niente.

journal.cli.importer.body.zones.hours = { $quantity ->
    [one] 1 ora di { $source } può comparire all'ora sbagliata: è stata salvata in un fuso orario diverso da quello che questo diario tiene per { $source }.
    [many] { $count } di ore di { $source } possono comparire all'ora sbagliata: sono state salvate in un fuso orario diverso da quello che questo diario tiene per { $source }.
   *[other] { $count } ore di { $source } possono comparire all'ora sbagliata: sono state salvate in un fuso orario diverso da quello che questo diario tiene per { $source }.
}

journal.cli.importer.body.zones.under.hour = meno di un'ora di { $source } può comparire all'ora sbagliata: è stata salvata in un fuso orario diverso da quello che questo diario ha per { $source }.

journal.cli.importer.connect.available = Backend collegabili: oura, plaud

journal.cli.importer.connect.oura.both.required = Oura ha bisogno sia del client ID sia del client secret, quindi non è stato salvato niente.

journal.cli.importer.connect.oura.done = La connessione a Oura è attiva e salvata nelle impostazioni di questo diario.

journal.cli.importer.connect.oura.scopes = permessi richiesti: { $scopes }

journal.cli.importer.connect.unknown.backend = Backend di connessione sconosciuto: { $backend }

journal.cli.importer.count.attendee = { $quantity ->
    [one] 1 partecipante distinto
    [many] { $count } di partecipanti distinti
   *[other] { $count } partecipanti distinti
}

journal.cli.importer.count.calendar.event = { $quantity ->
    [one] 1 evento del calendario
    [many] { $count } di eventi del calendario
   *[other] { $count } eventi del calendario
}

journal.cli.importer.count.conversation = { $quantity ->
    [one] 1 conversazione
    [many] { $count } di conversazioni
   *[other] { $count } conversazioni
}

journal.cli.importer.count.daily.total = { $quantity ->
    [one] 1 totale del giorno
    [many] { $count } di totali del giorno
   *[other] { $count } totali del giorno
}

journal.cli.importer.count.day = { $quantity ->
    [one] 1 giorno
    [many] { $count } di giorni
   *[other] { $count } giorni
}

journal.cli.importer.count.entity = { $quantity ->
    [one] 1 entità
    [many] { $count } di entità
   *[other] { $count } entità
}

journal.cli.importer.count.event = { $quantity ->
    [one] 1 evento
    [many] { $count } di eventi
   *[other] { $count } eventi
}

journal.cli.importer.count.facet = { $quantity ->
    [one] 1 faccetta
    [many] { $count } di faccette
   *[other] { $count } faccette
}

journal.cli.importer.count.logged.entry = { $quantity ->
    [one] 1 elemento annotato
    [many] { $count } di elementi annotati
   *[other] { $count } elementi annotati
}

journal.cli.importer.count.member = { $quantity ->
    [one] 1 elemento
    [many] { $count } di elementi
   *[other] { $count } elementi
}

journal.cli.importer.count.message = { $quantity ->
    [one] 1 messaggio
    [many] { $count } di messaggi
   *[other] { $count } messaggi
}

journal.cli.importer.count.mindful.session = { $quantity ->
    [one] 1 sessione di consapevolezza
    [many] { $count } di sessioni di consapevolezza
   *[other] { $count } sessioni di consapevolezza
}

journal.cli.importer.count.night = { $quantity ->
    [one] 1 notte
    [many] { $count } di notti
   *[other] { $count } notti
}

journal.cli.importer.count.part = { $quantity ->
    [one] 1 parte
    [many] { $count } di parti
   *[other] { $count } parti
}

journal.cli.importer.count.pdf.document = { $quantity ->
    [one] 1 documento
    [many] { $count } di documenti
   *[other] { $count } documenti
}

journal.cli.importer.count.reading = { $quantity ->
    [one] 1 misurazione
    [many] { $count } di misurazioni
   *[other] { $count } misurazioni
}

journal.cli.importer.count.recording = { $quantity ->
    [one] 1 registrazione
    [many] { $count } di registrazioni
   *[other] { $count } registrazioni
}

journal.cli.importer.count.segment = { $quantity ->
    [one] 1 segmento
    [many] { $count } di segmenti
   *[other] { $count } segmenti
}

journal.cli.importer.count.source.byte = { $quantity ->
    [one] 1 byte di origine
    [many] { $count } di byte di origine
   *[other] { $count } byte di origine
}

journal.cli.importer.count.tile = { $quantity ->
    [one] 1 blocco audio
    [many] { $count } di blocchi audio
   *[other] { $count } blocchi audio
}

journal.cli.importer.count.total.page = { $quantity ->
    [one] 1 pagina in totale
    [many] { $count } di pagine in totale
   *[other] { $count } pagine in totale
}

journal.cli.importer.count.warning = { $quantity ->
    [one] 1 avviso
    [many] { $count } di avvisi
   *[other] { $count } avvisi
}

journal.cli.importer.count.workout = { $quantity ->
    [one] 1 allenamento
    [many] { $count } di allenamenti
   *[other] { $count } allenamenti
}

journal.cli.importer.desktop.exe.no.parent = l'eseguibile corrente non ha una directory superiore

journal.cli.importer.desktop.missing.sibling = manca il file eseguibile nella stessa directory: { $path }

journal.cli.importer.embedded.body.refusal = Le esportazioni di Apple Health e i dati di Oura vengono importati da un diario su un computer, quindi non è stato importato niente.

journal.cli.importer.error.apple.inspect = non è stato possibile esaminare l'esportazione di Apple Health; riprova con un'esportazione valida

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" non è una delle tue faccette non silenziate, quindi non è stato importato niente. le tue faccette non silenziate: { $enabled }

journal.cli.importer.error.facet.scope = --facet si applica solo a un file audio, a un file di testo semplice o a un'importazione di dati del corpo. non è stato importato niente. ripeti l'importazione senza questa opzione

journal.cli.importer.error.facets.unreadable = non è stato possibile leggere le tue faccette, quindi non è stato importato niente: { $error }

journal.cli.importer.error.no.facet.conflict = argomento --no-facet: non consentito con l'argomento --facet

journal.cli.importer.error.no.facet.scope = --no-facet si applica solo all'importazione dei dati del corpo. non è stato importato niente. ripeti l'importazione senza questa opzione.

journal.cli.importer.error.preview.failed = non è stato possibile mostrare l'anteprima dell'importazione: { $error }

journal.cli.importer.error.stopped = importazione fermata

journal.cli.importer.error.timestamp.format = il timestamp deve essere nel formato YYYYMMDD_HHMMSS

journal.cli.importer.error.timestamp.format.offset = il timestamp deve essere YYYYMMDD_HHMMSS, oppure una data e un'ora con il suo offset, come 2025-11-02T01:30:00-07:00

journal.cli.importer.error.unknown.source = fonte dell'importatore sconosciuta: { $source }

journal.cli.importer.error.zone.changed.preview = il fuso orario è cambiato dopo l'anteprima; mostra di nuovo l'anteprima prima di importare

journal.cli.importer.facebook.added = elementi aggiunti: { $value }

journal.cli.importer.facebook.album = foto aggiunte a Facebook

journal.cli.importer.facebook.albumpicturesadded = foto incluse che si trovano solo nei tuoi album, ciascuna registrata nel diario con la data in cui è stata aggiunta a Facebook: { $value }

journal.cli.importer.facebook.albumpicturesleft = foto dei tuoi album escluse perché il tuo diario non ha potuto stabilire quali sono anche nei tuoi post: { $value }

journal.cli.importer.facebook.already = già importati in precedenza: { $value }

journal.cli.importer.facebook.archived = post di Facebook archiviato

journal.cli.importer.facebook.chatpicturesadded = foto incluse con le tue chat: { $value }

journal.cli.importer.facebook.chatpicturesheld = foto delle chat non aggiunte perché queste o i loro messaggi erano già stati importati: { $value }

journal.cli.importer.facebook.chatpicturesleft = foto delle chat lasciate fuori perché il tuo diario non sa con certezza a quale chat o messaggio appartengono: { $value }

journal.cli.importer.facebook.chatpicturesover = foto lasciate fuori perché da cinque minuti di una chat se ne possono importare solo 20: { $value }

journal.cli.importer.facebook.chats = chat di Messenger, non importate: { $value }

journal.cli.importer.facebook.comment = commento di Facebook

journal.cli.importer.facebook.dated = data indicata da te: { $value }

journal.cli.importer.facebook.description = importa i tuoi post, commenti, eventi e chat di Messenger da un'esportazione di Facebook

journal.cli.importer.facebook.edited = modificati dopo la prima importazione, lasciati com'erano: { $value }

journal.cli.importer.facebook.event = evento di Facebook

journal.cli.importer.facebook.friend = nuova amicizia su Facebook

journal.cli.importer.facebook.going = hai detto che avresti partecipato

journal.cli.importer.facebook.group = gruppo: { $value }

journal.cli.importer.facebook.groupcomment = commento in un gruppo Facebook

journal.cli.importer.facebook.groupjoin = iscrizione a un gruppo Facebook

journal.cli.importer.facebook.grouppost = post in un gruppo Facebook

journal.cli.importer.facebook.held = è una chat che hai già importato, o un'altra chat di questa esportazione? { $value }

journal.cli.importer.facebook.heldchoose = nessuna risposta, lasciala fuori

journal.cli.importer.facebook.heldlater = altre chat su cui chiederti, lasciate fuori per ora: { $value }. importa di nuovo questa esportazione per rispondere.

journal.cli.importer.facebook.heldseparate = no, una chat distinta

journal.cli.importer.facebook.heldthat = sì, la stessa chat di { $value }

journal.cli.importer.facebook.heldwaiting = chat lasciate fuori finché non rispondi: { $value }

journal.cli.importer.facebook.hosted = hai organizzato questo evento

journal.cli.importer.facebook.html = questa esportazione è in formato HTML. esporta di nuovo le tue informazioni e scegli JSON come formato.

journal.cli.importer.facebook.inalbum = album: { $value }

journal.cli.importer.facebook.media = foto, video e file audio, non importati: { $value }

journal.cli.importer.facebook.mediaonly = questo ZIP contiene solo foto e video. nella vista delle importazioni, inizia dallo ZIP che contiene i tuoi post o le tue chat, poi aggiungi questo prima di avviare l'importazione.

journal.cli.importer.facebook.messages = messaggi da aggiungere: { $value }

journal.cli.importer.facebook.messagesadded = messaggi aggiunti: { $value }

journal.cli.importer.facebook.messagesalready = messaggi già importati in precedenza: { $value }

journal.cli.importer.facebook.messagesedited = messaggi modificati dopo la prima importazione, lasciati com'erano: { $value }

journal.cli.importer.facebook.messagesundated = messaggi lasciati fuori perché senza una data utilizzabile: { $value }

journal.cli.importer.facebook.newchats = chat di Messenger con messaggi da aggiungere: { $value }

journal.cli.importer.facebook.nothing = in questa esportazione non ci sono post, commenti, eventi o chat da importare.

journal.cli.importer.facebook.notyours = chat in cui non hai mai scritto, lasciate fuori: { $value }

journal.cli.importer.facebook.otherpage = post di Facebook su un'altra pagina o un altro profilo

journal.cli.importer.facebook.otherpeople = post scritti da altre persone sul tuo profilo, lasciati fuori: { $value }

journal.cli.importer.facebook.partial = continua senza i file che non è stato possibile leggere

journal.cli.importer.facebook.picturechoice = foto dei tuoi post e dei tuoi album

journal.cli.importer.facebook.picturechoicechats = foto in questa esportazione

journal.cli.importer.facebook.pictures = foto e video non importati: { $value }

journal.cli.importer.facebook.picturesadded = foto incluse con i tuoi post: { $value }

journal.cli.importer.facebook.pictureselsewhere = foto non trovate che potrebbero essere in un altro ZIP di questa esportazione: { $value }

journal.cli.importer.facebook.picturesheld = foto non aggiunte perché i loro post erano già stati importati: { $value }

journal.cli.importer.facebook.picturesinchats = importa piccole copie di quelle nei tuoi post, nei tuoi album e nelle chat che importi

journal.cli.importer.facebook.picturesmissing = foto escluse perché non sono state trovate: { $value }

journal.cli.importer.facebook.picturesnone = non importarle

journal.cli.importer.facebook.picturesnoroom = sul computer del tuo diario non c'è abbastanza spazio libero per queste foto. libera spazio o non importare le foto.

journal.cli.importer.facebook.picturesonposts = importa piccole copie di quelle nei tuoi post e nei tuoi album

journal.cli.importer.facebook.picturesover = foto escluse perché da cinque minuti di post se ne possono importare solo 20: { $value }

journal.cli.importer.facebook.picturesposts = importa copie piccole

journal.cli.importer.facebook.picturesunusable = foto escluse perché troppo grandi, animate o illeggibili: { $value }

journal.cli.importer.facebook.place = luogo: { $value }

journal.cli.importer.facebook.post = post di Facebook

journal.cli.importer.facebook.reach = da quando importare le chat di Messenger

journal.cli.importer.facebook.reachall = tutto

journal.cli.importer.facebook.reachchoose = scegli da quando

journal.cli.importer.facebook.reachfive = gli ultimi 5 anni

journal.cli.importer.facebook.reachnone = non importare le chat

journal.cli.importer.facebook.reachone = l'ultimo anno

journal.cli.importer.facebook.reachthree = gli ultimi 3 anni

journal.cli.importer.facebook.reaction = reazione di Facebook

journal.cli.importer.facebook.reel = reel di Facebook

journal.cli.importer.facebook.several = questo ZIP contiene più di un'esportazione di Facebook. importa ogni esportazione come ZIP separato.

journal.cli.importer.facebook.small = includi le reazioni, le nuove amicizie e le iscrizioni a gruppi

journal.cli.importer.facebook.smallfound = reazioni, nuove amicizie e iscrizioni a gruppi, lasciate fuori: { $value }

journal.cli.importer.facebook.span = date in questa esportazione: { $value }

journal.cli.importer.facebook.story = storia di Facebook

journal.cli.importer.facebook.trash = post nel tuo cestino di Facebook, lasciati fuori: { $value }

journal.cli.importer.facebook.twoyou = chat lasciata fuori perché due persone hanno il tuo nome: { $value }

journal.cli.importer.facebook.undated = elementi lasciati fuori perché senza una data utilizzabile: { $value }

journal.cli.importer.facebook.unnamed = chat senza nome

journal.cli.importer.facebook.unreadable = non è stato possibile leggere questi file: { $value }

journal.cli.importer.facebook.unrecognized = elementi lasciati fuori perché il diario non sa ancora leggerli: { $value }

journal.cli.importer.facebook.unsent = messaggi annullati, lasciati fuori: { $value }

journal.cli.importer.facebook.upcoming = eventi non ancora avvenuti, lasciati fuori: { $value }. importa un'esportazione successiva per aggiungerli.

journal.cli.importer.facebook.who = qual è il tuo nome in queste chat?

journal.cli.importer.facebook.whochoose = scegli il tuo nome

journal.cli.importer.facebook.whosure = { $value } (in ogni chat)

journal.cli.importer.facebook.with = persone taggate: { $value }

journal.cli.importer.facebook.wordless = messaggi senza parole, come foto e adesivi, lasciati fuori: { $value }

journal.cli.importer.facebook.yourname = il tuo nome in queste chat: { $value }

journal.cli.importer.force.day.notice = avviso: questo file è datato { $fresh } e un'importazione precedente ha usato { $stored }. questa importazione con --force userà { $planned }. i segmenti esistenti non vengono spostati.

journal.cli.importer.force.pdf.day.notice = avviso: il nome del file indica { $fresh } e un'importazione precedente ha usato { $stored }. le date interne al PDF possono determinare un altro giorno. usa --timestamp per impostare la data. i segmenti esistenti non vengono spostati.

journal.cli.importer.generic.text.complete = Importazione di testo generica completata: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = nel file non ci sono orari per i turni di parola. è stato importato in un unico segmento all'ora di avvio dell'importazione, mantenendo ogni riga così com'è.

journal.cli.importer.generic.text.untimed.line2 = se le tue trascrizioni segnano gli orari in un modo che il diario non legge ancora, chiedici di aggiungerlo: { $url }

journal.cli.importer.help.opt.archive.members = { $indent }Elenca gli elementi di un'esecuzione di archivio audio (da usare con --offset e --limit)

journal.cli.importer.help.opt.archive.status = { $indent }Stampa lo stato compatto di un'esecuzione di archivio audio

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  Importa una cartella di registrazioni Ogg Opus o un manifest JSON

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }Cartella: i nomi dei file Limitless e --source-zone sono obbligatori.

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }Manifest: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }Oppure usa local_civil e source_zone per indicare l'orario di un elemento.

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }I percorsi sono assoluti o relativi al manifest.

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }Gli orari indicati nel manifest hanno la precedenza su quelli nei nomi dei file.

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }Supporta Ogg Opus mono/stereo a flusso singolo; gli altri contenitori sono esclusi.

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }Mostra la dimensione prima di salvare; --dry-run non salva niente.

journal.cli.importer.help.opt.auto = { $indent }--auto                usa il timestamp rilevato

journal.cli.importer.help.opt.backends = { $indent }--backends            Elenca i backend sincronizzabili dell'importatore

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   Conferma che questa esecuzione può salvare i risultati sensibili dell'importazione di dati del corpo

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            Attiva il registro di debug

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  Quando non si può leggere una data dal file, saltalo (exit 0)

journal.cli.importer.help.opt.deterministic.line2 = { $indent }invece di fallire

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             Mostra che cosa verrebbe importato senza scrivere nel diario

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         Archivia questo file audio o di testo, o questa importazione del corpo, sotto FACET,

journal.cli.importer.help.opt.facet.line2 = { $indent }una delle tue faccette non silenziate, invece di lasciare che il tuo diario scelga

journal.cli.importer.help.opt.facet.line3 = { $indent }(per i dati del corpo: la faccetta che il diario ha memorizzato, oppure nessuna)

journal.cli.importer.help.opt.force = { $indent }--force               Importa di nuovo. I segmenti precedenti di una registrazione vengono conservati, quindi la registrazione è presente due volte. Le fonti di dati del corpo creano un'importazione separata

journal.cli.importer.help.opt.help = { $indent }-h, --help            mostra questo messaggio di aiuto ed esci

journal.cli.importer.help.opt.json.line1 = { $indent }--json                Scrivi i risultati come JSON; i salvataggi dell'archivio audio emettono oggetti di avanzamento

journal.cli.importer.help.opt.json.line2 = { $indent }e un risultato finale, un oggetto JSON per riga.

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         Numero massimo di elementi da elencare (100 per impostazione predefinita, massimo 1000)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      Elenca gli importatori di file disponibili

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            Archivia questa importazione di dati del corpo senza faccetta,

journal.cli.importer.help.opt.no.facet.line2 = { $indent }qualunque sia la faccetta predefinita salvata

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       Posizione da cui iniziare a elencare gli elementi

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    Completa le parti non salvate del piano già fissato per un archivio audio

journal.cli.importer.help.opt.save = { $indent }--save                Con --sync: scarica e importa i nuovi file (per impostazione predefinita esegue una simulazione)

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       Obbligatorio con questi formati (ics, esportazione di chat, immagine, PDF)

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    Fuso orario per gli archivi audio in cartella o per gli orari locali (es. America/New_York)

journal.cli.importer.help.opt.timestamp = { $indent }Per i file .txt/.md generici, usa --timestamp YYYYMMDD_HHMMSS oppure indica data e ora con il relativo scostamento, come 2025-11-02T01:30:00-07:00. Usa --auto per usare il timestamp rilevato.

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         Attiva l'output dettagliato

journal.cli.importer.help.options.header = opzioni:

journal.cli.importer.help.positional.header = argomenti posizionali:

journal.cli.importer.help.positional.media = { $indent }media                 Percorso di un file audio o di testo

journal.cli.importer.help.summary = Importa un file multimediale nel diario

journal.cli.importer.help.usage = uso: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.keep.added = note e voci aggiunte: { $value }

journal.cli.importer.keep.additional = altri dettagli trovati in queste note: { $value }

journal.cli.importer.keep.already = note già presenti nel tuo diario: { $value }

journal.cli.importer.keep.archived = includi le note archiviate

journal.cli.importer.keep.calendar = per importare i calendari, scegli l'importazione del calendario.

journal.cli.importer.keep.description = importa le note di Google Keep da uno ZIP di Google Takeout

journal.cli.importer.keep.keep.attachments = conserva una copia degli allegati

journal.cli.importer.keep.labels = etichette in questa esportazione: { $value }

journal.cli.importer.keep.match = come deve aggiungere { $value } il tuo diario?

journal.cli.importer.keep.media.failed = non è stato possibile leggere { $value }. il tuo caricamento è ancora disponibile.

journal.cli.importer.keep.missing = non è stato possibile importare questi file: { $value }

journal.cli.importer.keep.no = no

journal.cli.importer.keep.other = altre cartelle lasciate fuori da questa importazione: { $value }

journal.cli.importer.keep.partial = continua con le note e gli allegati disponibili

journal.cli.importer.keep.pending = un'importazione precedente si sta ancora concludendo. riprova quando sarà finita.

journal.cli.importer.keep.product = includi Google Keep

journal.cli.importer.keep.retained = originali degli allegati conservati: { $value }

journal.cli.importer.keep.retention = questa scelta vale per gli allegati nelle note incluse in questa importazione. il diario lascia fuori gli altri file nello ZIP.

journal.cli.importer.keep.revision.of = aggiungi come modifica a { $value }

journal.cli.importer.keep.separate = aggiungi come nota separata

journal.cli.importer.keep.stale = la tua importazione è cambiata. rivedila di nuovo prima di iniziare.

journal.cli.importer.keep.trash = includi le note dal cestino

journal.cli.importer.keep.untitled = nota senza titolo

journal.cli.importer.keep.yes = sì

journal.cli.importer.linkedin.added = elementi aggiunti: { $value }

journal.cli.importer.linkedin.already = già importati in precedenza: { $value }

journal.cli.importer.linkedin.article = articolo di LinkedIn

journal.cli.importer.linkedin.articleundated = l'esportazione non dice quando è stato pubblicato

journal.cli.importer.linkedin.badrows = elementi lasciati fuori perché non è stato possibile leggerli: { $value }

journal.cli.importer.linkedin.basic = questa esportazione non contiene post, commenti o reazioni. se hai richiesto l'archivio dati più grande, LinkedIn li invia in una seconda email, fino a due giorni dopo. importa anche quello ZIP: verrà aggiunto solo ciò che è nuovo.

journal.cli.importer.linkedin.career = il tuo profilo LinkedIn

journal.cli.importer.linkedin.careernote = ciò che il tuo profilo riportava in data { $value }, non qualcosa che è successo quel giorno

journal.cli.importer.linkedin.chats = chat di LinkedIn, non importate: { $value }

journal.cli.importer.linkedin.comment = commento di LinkedIn

journal.cli.importer.linkedin.companyfollow = azienda seguita su LinkedIn

journal.cli.importer.linkedin.connectedwith = collegamento su LinkedIn con { $value }

journal.cli.importer.linkedin.connections = nuovi collegamenti LinkedIn: { $value }

journal.cli.importer.linkedin.course = corso di LinkedIn Learning completato

journal.cli.importer.linkedin.description = importa i tuoi post, commenti, collegamenti, eventi e messaggi da un'esportazione di LinkedIn

journal.cli.importer.linkedin.drafts = bozze di articoli, lasciate fuori: { $value }

journal.cli.importer.linkedin.edited = modificati dopo la prima importazione, lasciati com'erano: { $value }

journal.cli.importer.linkedin.endorsementgiven = conferma di una competenza data da te su LinkedIn

journal.cli.importer.linkedin.endorsementreceived = conferma di una tua competenza ricevuta su LinkedIn

journal.cli.importer.linkedin.event = evento di LinkedIn

journal.cli.importer.linkedin.eventnote = presente nei tuoi eventi LinkedIn. l'esportazione non dice se hai partecipato.

journal.cli.importer.linkedin.facts = nelle pagine delle persone, mostra la data del collegamento e, se l'esportazione lo contiene, il lavoro indicato da LinkedIn

journal.cli.importer.linkedin.jobapplication = candidatura a un lavoro su LinkedIn

journal.cli.importer.linkedin.jobs = includi le offerte di lavoro a cui hai inviato una candidatura o che hai salvato

journal.cli.importer.linkedin.jobsfound = offerte di lavoro a cui hai inviato una candidatura o che hai salvato, lasciate fuori: { $value }

journal.cli.importer.linkedin.left = altri file in questa esportazione, non aperti: { $value }

journal.cli.importer.linkedin.listedthen = LinkedIn indicava { $value } in data { $day }

journal.cli.importer.linkedin.matched = persone nel tuo diario con lo stesso nome completo di un collegamento: { $value }. questo numero cambia al cambiare delle persone nel tuo diario.

journal.cli.importer.linkedin.media = la foto o il video che lo accompagnava non è stato importato

journal.cli.importer.linkedin.memberfollow = seguito su LinkedIn

journal.cli.importer.linkedin.messagedrafts = bozze di messaggi, lasciate fuori: { $value }

journal.cli.importer.linkedin.messagesadded = messaggi aggiunti: { $value }

journal.cli.importer.linkedin.namelessnotes = note di invito lasciate fuori perché l'esportazione non dice a quale chat appartengono: { $value }

journal.cli.importer.linkedin.newchats = chat di LinkedIn con messaggi da aggiungere: { $value }

journal.cli.importer.linkedin.nothing = questo non sembra l'archivio dati più grande di LinkedIn. richiedi quello e importa il suo ZIP.

journal.cli.importer.linkedin.partial = continua senza i file che non è stato possibile leggere

journal.cli.importer.linkedin.post = post di LinkedIn

journal.cli.importer.linkedin.reach = da quando importare i messaggi di LinkedIn

journal.cli.importer.linkedin.reaction = reazione di LinkedIn

journal.cli.importer.linkedin.reactioncelebrate = reazione: festeggia

journal.cli.importer.linkedin.reactioncurious = reazione: curiosità

journal.cli.importer.linkedin.reactionfunny = reazione: divertente

journal.cli.importer.linkedin.reactioninsightful = reazione: geniale

journal.cli.importer.linkedin.reactionlike = reazione: consiglia

journal.cli.importer.linkedin.reactionlove = reazione: cuore

journal.cli.importer.linkedin.reactionsupport = reazione: sostegno

journal.cli.importer.linkedin.receivedfrom = scritto su di te da { $value }:

journal.cli.importer.linkedin.recommendationgiven = referenza LinkedIn scritta da te

journal.cli.importer.linkedin.recommendationreceived = referenza LinkedIn su di te

journal.cli.importer.linkedin.repost = post diffuso su LinkedIn

journal.cli.importer.linkedin.savedjob = offerta di lavoro salvata su LinkedIn

journal.cli.importer.linkedin.sectioncertification = certificazioni

journal.cli.importer.linkedin.sectioneducation = formazione

journal.cli.importer.linkedin.sectionheadline = sommario

journal.cli.importer.linkedin.sectionposition = posizioni lavorative

journal.cli.importer.linkedin.sectionproject = progetti

journal.cli.importer.linkedin.sectionpublication = pubblicazioni

journal.cli.importer.linkedin.sectionskill = competenze

journal.cli.importer.linkedin.sectionsummary = riepilogo

journal.cli.importer.linkedin.several = questo ZIP contiene più di un'esportazione di LinkedIn. importa ogni esportazione come ZIP separato.

journal.cli.importer.linkedin.small = includi reazioni, voti nei sondaggi, account seguiti, conferme di competenze e corsi completati

journal.cli.importer.linkedin.smallfound = reazioni, voti nei sondaggi, account seguiti, conferme di competenze e corsi completati, lasciati fuori: { $value }

journal.cli.importer.linkedin.span = date in questa esportazione: { $value }

journal.cli.importer.linkedin.twoyou = chat lasciata fuori perché due profili al suo interno potrebbero essere tuoi: { $value }

journal.cli.importer.linkedin.undated = elementi lasciati fuori perché senza una data utilizzabile: { $value }

journal.cli.importer.linkedin.unfollowed = in seguito hai smesso di seguire

journal.cli.importer.linkedin.unnamed = collegamenti lasciati fuori perché l'esportazione non ne indica il nome: { $value }

journal.cli.importer.linkedin.unplaced = post, commenti, reazioni, voti e post diffusi lasciati fuori perché i loro orari non sono affidabili: { $value }

journal.cli.importer.linkedin.unplacedmessages = messaggi lasciati fuori perché l'esportazione non dice a quale chat appartengono: { $value }

journal.cli.importer.linkedin.unreadable = non è stato possibile leggere questi file: { $value }

journal.cli.importer.linkedin.upcoming = eventi non ancora avvenuti, lasciati fuori: { $value }. importa un'esportazione successiva per aggiungerli.

journal.cli.importer.linkedin.vote = voto in un sondaggio di LinkedIn

journal.cli.importer.mem.description = importa le tue note e immagini da un'esportazione di Mem

journal.cli.importer.mem.nothing = questo non sembra lo ZIP che Mem crea quando esporti sul computer. in Mem, avvia una nuova esportazione, scegli "My Computer" e importa quello ZIP così com'è.

journal.cli.importer.mem.added = note aggiunte: { $value }

journal.cli.importer.mem.span = date di queste note: { $value }

journal.cli.importer.mem.incomplete = Mem non è riuscito a includere tutto in questa esportazione. se lo ZIP contiene un file export-report.md, lì c'è scritto cosa manca.

journal.cli.importer.mem.already = note già presenti nel tuo diario: { $value }

journal.cli.importer.mem.undated = note lasciate fuori perché senza una data utilizzabile: { $value }

journal.cli.importer.mem.unread = note lasciate fuori perché non è stato possibile leggerle: { $value }

journal.cli.importer.mem.recordings = registrazioni audio e video lasciate fuori: { $value }

journal.cli.importer.mem.files = altri file lasciati fuori: { $value }

journal.cli.importer.mem.absent = file collegati nelle tue note che non sono nello ZIP: { $value }

journal.cli.importer.mem.untitled = nota senza titolo

journal.cli.importer.mem.linked = dal file collegato { $value }:

journal.cli.importer.mem.collections = raccolte: { $value }

journal.cli.importer.mem.texts = file di testo lasciati fuori perché nessuna nota li collega: { $value }

journal.cli.importer.list.desc.apple.health = Mostra l'anteprima dei dati export.xml di Apple Health senza scrivere nel diario

journal.cli.importer.list.desc.apple.journal = voci da un'esportazione di Apple Journal

journal.cli.importer.list.desc.chatgpt = Importa le conversazioni da un'esportazione di ChatGPT

journal.cli.importer.list.desc.claude = Importa le conversazioni da un'esportazione di chat di Claude

journal.cli.importer.list.desc.day.one = voci e allegati da un'esportazione { $slot2 } di { $slot1 }

journal.cli.importer.list.desc.daylio = umori, attività e note da un'esportazione { $slot2 } di { $slot1 }

journal.cli.importer.list.desc.document = Importa documenti ed estrai testo e immagini raster tramite un processo ausiliario

journal.cli.importer.list.desc.evernote = Note da un'esportazione di Evernote

journal.cli.importer.list.desc.gemini = Importa le conversazioni da un'esportazione Gemini o Bard di Google Takeout

journal.cli.importer.list.desc.ics = Importa eventi da file di calendario ICS o da uno ZIP di esportazione di Google Calendar

journal.cli.importer.list.desc.image = Importa una sola immagine e descrivine il contenuto con un modello di visione

journal.cli.importer.list.desc.journal.archive = Integra nel diario attuale un archivio compresso esportato da un diario

journal.cli.importer.list.desc.oura = Mostra l'anteprima di documenti JSON dell'API v2 di Oura (dati di prova sintetici; il salvataggio sarà abilitato in una fase successiva)

journal.cli.importer.list.desc.strava = Allenamenti dai dati scaricati da Strava (viene letto solo activities.csv)

journal.cli.importer.list.header = Importatori di file:

journal.cli.importer.notes.folder.retired = l'importazione di cartelle di note non è più disponibile. per far arrivare un vault di Obsidian nel tuo diario, attivalo nell'app di solstone sul computer in cui si trova

journal.cli.importer.oura.app.needed = questo diario non è ancora connesso a un'app che hai registrato con Oura. registrane una, poi esegui `solstone journal importer --connect oura` in un terminale e incolla il suo ID client e il suo segreto client. come: { $how }

journal.cli.importer.oura.app.prompt.client.id = ID client:

journal.cli.importer.oura.app.prompt.client.secret = segreto client:

journal.cli.importer.oura.app.prompt.intro = questo diario non è ancora connesso a un'app che hai registrato con Oura. per connetterne una:

journal.cli.importer.oura.app.prompt.note = vengono conservati nelle impostazioni di questo diario e usati solo per connettersi a Oura. non viene salvato nulla finché Oura non dà il consenso. come: { $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. accedi a https://developer.ouraring.com e crea un'app

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. aggiungi l'URI di reindirizzamento http://localhost:8765/callback

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. incolla sotto l'ID client e il segreto client dell'app

journal.cli.importer.oura.connect.failed.browser = non è stato possibile aprire un browser qui. eseguilo sul computer del diario, non in una sessione remota.

journal.cli.importer.oura.connect.failed.callback = L'accesso di Oura usa la porta 8765 su questo computer, ma un altro programma la sta già usando. chiudilo ed esegui di nuovo il comando.

journal.cli.importer.oura.connect.failed.declined = Oura non si è connesso, quindi non è stato salvato niente.

journal.cli.importer.oura.connect.failed.exchange = Oura non ha accettato la connessione, quindi non è stato salvato niente. controlla il segreto client nella pagina della tua app su Oura e rieseguilo.

journal.cli.importer.oura.connect.failed.timeout = L'accesso a Oura non è stato completato entro cinque minuti, quindi non è stato salvato nulla. esegui di nuovo il comando.

journal.cli.importer.plaud.begin.invalid.redirect = URI di reindirizzamento di Plaud non valido

journal.cli.importer.plaud.begin.loopback.bind = non è stato possibile avviare il listener locale per la risposta di accesso

journal.cli.importer.plaud.begin.random.failed = non è stato possibile generare l'identificatore di accesso

journal.cli.importer.plaud.connect.detail.busy = un altro accesso o un'altra sincronizzazione è già in esecuzione

journal.cli.importer.plaud.connect.detail.callback.invalid = l'indirizzo di accesso non era valido

journal.cli.importer.plaud.connect.detail.cancelled = accesso annullato

journal.cli.importer.plaud.connect.detail.denied = l'accesso non è stato approvato

journal.cli.importer.plaud.connect.detail.exchange.failed = non è stato possibile completare l'accesso

journal.cli.importer.plaud.connect.detail.expired = il tentativo di accesso è scaduto

journal.cli.importer.plaud.connect.detail.storage = non è stato possibile salvare l'accesso in questo diario

journal.cli.importer.plaud.connect.done = { $provider } è connesso, e il tuo accesso è salvato in questo diario.

journal.cli.importer.plaud.connect.done.account = { $provider } è connesso come { $account }, e il tuo accesso è salvato in questo diario.

journal.cli.importer.plaud.connect.failed = non è stato possibile connettere { $provider }: { $detail }

journal.cli.importer.plaud.connect.next = esegui { $command } per importare subito le registrazioni, oppure attiva la sincronizzazione oraria nelle impostazioni.

journal.cli.importer.plaud.connect.open = apri questo link per accedere con { $provider }:

journal.cli.importer.plaud.connect.retry.url = quello non era l'indirizzo di accesso di { $provider }. incolla l'indirizzo completo dalla barra degli indirizzi o completa l'accesso nel browser.

journal.cli.importer.plaud.connect.waiting = in attesa che { $provider } finisca l'accesso. se il tuo browser è su un altro dispositivo, incolla l'indirizzo finale dalla barra del browser e premi invio:

journal.cli.importer.plaud.failure.audio.not.ready = il link per scaricare l'audio non è ancora pronto; verrà fatto un nuovo tentativo alla prossima sincronizzazione

journal.cli.importer.plaud.failure.catalogue = impossibile consultare il catalogo

journal.cli.importer.plaud.failure.download = download non riuscito

journal.cli.importer.plaud.failure.manifest = non è stato possibile trovare una corrispondenza per l'importazione

journal.cli.importer.plaud.failure.pipeline = importazione non riuscita

journal.cli.importer.plaud.failure.temporary.url = non è stato possibile ottenere l'URL per il download

journal.cli.importer.plaud.failure.token.refused = l'accesso è scaduto o è stato revocato; accedi di nuovo nelle impostazioni

journal.cli.importer.plaud.preview.complete = Anteprima della sincronizzazione Plaud completa: files={ $files }

journal.cli.importer.plaud.sync.busy = il tuo diario sta già controllando { $provider }. riprova quando finisce.

journal.cli.importer.plaud.sync.missing.credential = La credenziale di Plaud non è configurata

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = Non è stato possibile salvare lo stato della sincronizzazione Plaud: { $message }

journal.cli.importer.preview.chatgpt = { $messages } dall'esportazione di ChatGPT

journal.cli.importer.preview.claude = { $messages } dall'esportazione di chat di Claude

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.none = Nessun documento trovato

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages }; illeggibili: { $unreadable } ({ $failures })

journal.cli.importer.preview.gemini = { $messages } dall'esportazione di Gemini

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.preview.ics.no.events = Nessun evento trovato nei dati ICS

journal.cli.importer.preview.ics.none = Nessun dato ICS trovato

journal.cli.importer.preview.image.one = 1 immagine ({ $format }, { $width }×{ $height })

journal.cli.importer.registry.archive.error.and.record.failed = importazione di { $source } non riuscita: { $error }; non è stato possibile annotare il tentativo: { $record_error }

journal.cli.importer.registry.archive.missing.facts = importazione di { $source } non riuscita: mancano i dati del tentativo { $attempt }

journal.cli.importer.registry.archive.missing.provenance = importazione di { $source } non riuscita: provenienza mancante per il tentativo { $attempt }

journal.cli.importer.registry.archive.record.attempt.failed = importazione di { $source } non riuscita: non è stato possibile annotare il tentativo: { $error }

journal.cli.importer.registry.archive.record.completed.failed = importazione di { $source } non riuscita: non è stato possibile annotare il tentativo completato: { $error }

journal.cli.importer.registry.archive.record.merge.failed = importazione di { $source } non riuscita: non è stato possibile annotare i risultati dell'unione: { $error }

journal.cli.importer.registry.attempt.superseded = importazione di { $source } non riuscita: il tentativo { $import_id }:{ $generation } è stato sostituito

journal.cli.importer.registry.evernote.attachments.failed = Importazione di Evernote non riuscita. { $error }

journal.cli.importer.registry.found.nothing = importazione di { $source } non riuscita: non si è trovato niente da importare

journal.cli.importer.registry.gemini.folder.unreadable = Importazione di Gemini non riuscita. non è stato possibile leggere la cartella di esportazione salvata.

journal.cli.importer.registry.originals.choice.unreadable = non è stato possibile leggere la scelta di conservare gli originali. riapri l'importazione per riprovare.

journal.cli.importer.registry.originals.cleanup.failed = salvataggio nel tuo diario completato. non è stato possibile rimuovere la copia extra.

journal.cli.importer.registry.originals.keep.failed = non è stato possibile conservare una copia dell'originale. riprova.

journal.cli.importer.registry.preview.failed = anteprima dell'importazione non riuscita: { $error }

journal.cli.importer.registry.strava.discard.failed = non è stato possibile rimuovere il file di Strava preparato per l'importazione: { $error }

journal.cli.importer.registry.strava.filing.failed = importazione di { $source } non riuscita: non è stato possibile archiviare gli allenamenti: { $error }

journal.cli.importer.registry.strava.release.failed = non è stato possibile rilasciare gli allenamenti collocati all'ora sbagliata

journal.cli.importer.registry.summary.image = importata 1 immagine

journal.cli.importer.registry.summary.pdf = importazione completata: { $documents }

journal.cli.importer.registry.unconfirmed = l'importazione di { $source } è stata salvata nel tuo diario, ma non è stato possibile confermare che gli elementi siano disponibili nella ricerca; esegui di nuovo il comando

journal.cli.importer.size.listed.moves = { $quantity ->
    [one] 1 allenamento già elencato nella vista delle attività passerebbe alla faccetta di questa importazione da { $from }
    [many] { $count } di allenamenti già elencati nella vista delle attività passerebbero alla faccetta di questa importazione da { $from }
   *[other] { $count } allenamenti già elencati nella vista delle attività passerebbero alla faccetta di questa importazione da { $from }
}

journal.cli.importer.size.recordings.across = { $recordings } nell'arco di { $days }

journal.cli.importer.size.skipped = omissioni: { $count }

journal.cli.importer.skipped.already = Importazione omessa: questo file è già stato importato; usa --force per importarlo di nuovo

journal.cli.importer.skipped.confirm.date = Importazione omessa: la data del file va confermata; rieseguilo con --timestamp o --auto

journal.cli.importer.skipped.no.date = Importazione omessa: non è stato possibile leggere una data dal file; indicane una con --timestamp YYYYMMDD_HHMMSS

journal.cli.importer.source.archive.already.present = l'importazione di { $source } non ha unito niente: il contenuto dell'archivio compresso è già presente

journal.cli.importer.source.archive.complete = importazione di { $source } completa: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = importazione di { $source } incompleta: { $detail }

journal.cli.importer.source.complete = importazione di { $source } completa: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = importazione di { $source } non riuscita: { $detail }

journal.cli.importer.source.preview = anteprima di { $source }: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = esportazione del diario: { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.summary.conversations = importazione completata: { $messages } da { $conversations } nell'arco di { $days }

journal.cli.importer.summary.document = importazione completata: { $documents } nell'arco di { $days } in { $segments }

journal.cli.importer.summary.ics.base = importazione completata: { $events } nell'arco di { $days }

journal.cli.importer.summary.ics.over.limit = ; { $count } senza indicazione del giorno in cui si svolgono, oltre il limite di { $limit } date per importazione

journal.cli.importer.summary.ics.reason.invalid = illeggibili: { $count }

journal.cli.importer.summary.ics.reason.no.change = { $count } senza data e ora di modifica

journal.cli.importer.summary.ics.reason.unknown.zone = { $count } in un fuso orario sconosciuto

journal.cli.importer.summary.ics.skipped = ; { $skipped } non elencati per il giorno in cui avvengono ({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
    [one] ; 1 serie ricorrente elencata solo per le sue ultime { $limit } date
    [many] ; { $count } di serie ricorrenti elencate solo per le loro ultime { $limit } date
   *[other] ; { $count } serie ricorrenti elencate solo per le loro ultime { $limit } date
}

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
    [one] ; 1 serie ricorrente elencata solo per la sua prima data
    [many] ; { $count } di serie ricorrenti elencate solo per la loro prima data
   *[other] ; { $count } serie ricorrenti elencate solo per la loro prima data
}

journal.cli.importer.summary.image.none = Nessuna immagine leggibile trovata

journal.cli.importer.sync.available = Backend disponibili: { $backends }

journal.cli.importer.sync.complete = sincronizzazione di { $backend } completa: saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = Backend di sincronizzazione sconosciuto: { $backend }

journal.cli.importer.text.failed = importazione di testo non riuscita: { $error }

journal.cli.importer.text.unconfirmed = l'importazione di testo è stata salvata nel tuo diario, ma non è stato possibile confermare che gli elementi siano disponibili nella ricerca; esegui di nuovo il comando

journal.cli.importer.timestamp.confirm = timestamp rilevato { $timestamp }; rieseguilo con --timestamp { $timestamp } o --auto

journal.cli.oauth.callback.failure = l'accesso non è stato completato. torna al tuo diario e riprova

journal.cli.oauth.callback.success = accesso eseguito. puoi chiudere questa scheda e tornare al tuo diario

journal.cli.oauth.oura.callback.allowed = hai dato il consenso su Oura. puoi chiudere la scheda. il terminale ti avvisa quando Oura si connette.

journal.cli.oauth.oura.callback.declined = Oura non è stato connesso. puoi chiudere questa scheda.

journal.cli.oauth.oura.callback.rejected = Autorizzazione di Oura rifiutata.

journal.cli.setup.clean.changed.during.service = l'installazione è cambiata mentre il suo servizio veniva rimosso

journal.cli.setup.clean.child.exited = la disinstallazione del servizio è terminata con codice { $code }

journal.cli.setup.clean.child.exited.detail = la disinstallazione del servizio è terminata con codice { $code }: { $detail }

journal.cli.setup.clean.child.timed.out = la disinstallazione del servizio è terminata con codice { $code } (tempo scaduto)

journal.cli.setup.clean.child.timed.out.detail = la disinstallazione del servizio è terminata con codice { $code } (tempo scaduto): { $detail }

journal.cli.setup.clean.config.invalid.toml = la configurazione non è un TOML valido

journal.cli.setup.clean.config.io = non è stato possibile leggere la configurazione: { $error }

journal.cli.setup.clean.config.missing.journal = la configurazione non ha la chiave journal

journal.cli.setup.clean.config.not.absolute = il percorso journal della configurazione non è assoluto

journal.cli.setup.clean.config.not.string = il valore journal della configurazione non è una stringa

journal.cli.setup.clean.confirm.keep.header = non rimuoverà:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- il tuo diario: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- permessi del microfono o della registrazione dello schermo di macos

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/, tranne quanto contrassegnato sopra per la rimozione

journal.cli.setup.clean.confirm.keep.python = { $indent }- un'installazione residua di journal con pip, uv o pipx

journal.cli.setup.clean.confirm.marker.absent = assente

journal.cli.setup.clean.confirm.service.unavailable = { $indent }posizione del servizio non disponibile: { $error }

journal.cli.setup.clean.journal.line = diario: { $path }

journal.cli.setup.clean.no.binding = disinstallazione pulita rifiutata: nessuna identità di installazione adottata

journal.cli.setup.clean.no.owned.path = nessun percorso proprio

journal.cli.setup.clean.outcome.already.complete = la disinstallazione pulita è già completa

journal.cli.setup.clean.outcome.cancelled = annullato

journal.cli.setup.clean.outcome.complete = disinstallazione pulita completa: { $removed } rimossi, { $already_absent } già assenti, { $preserved } conservati, { $skipped } omessi, { $failed } non riusciti

journal.cli.setup.clean.outcome.no.eligible = nessun file idoneo della configurazione iniziale da rimuovere

journal.cli.setup.clean.outcome.not.tty = non è un tty; riesegui con --yes per procedere senza interazione (annullato)

journal.cli.setup.clean.outcome.service.unavailable = posizione del servizio non disponibile: { $error }

journal.cli.setup.clean.outcome.stopped.failed = la disinstallazione pulita si è fermata dopo un passo non riuscito

journal.cli.setup.clean.preflight.census.error = impossibile leggere l'inventario dell'identità di installazione: { $error }

journal.cli.setup.clean.preflight.census.unreadable = impossibile leggere l'inventario delle identità di installazione

journal.cli.setup.clean.preflight.config.mismatch = il journal della configurazione non corrisponde all'identità di installazione

journal.cli.setup.clean.preflight.failed = controllo preliminare della disinstallazione pulita non riuscito: { $error }

journal.cli.setup.clean.preflight.overlap = l'archiviazione dell'identità si sovrappone a un diario protetto

journal.cli.setup.clean.preflight.prepared = l'identità di installazione è preparata

journal.cli.setup.clean.readmit.failed = non è stato possibile riammettere l'installazione dopo la rimozione del suo servizio: { $error }

journal.cli.setup.clean.reason.manifest.preserved = il manifest del diario è conservato

journal.cli.setup.clean.reason.no.owned.path.known = non si conosce alcun percorso proprio

journal.cli.setup.clean.reason.no.owned.path.platform = nessun percorso proprio su questa piattaforma

journal.cli.setup.clean.reason.preserved.mark = conservato: { $mark }

journal.cli.setup.clean.reason.preserved.non.dir = destinazione conservata che non è una directory

journal.cli.setup.clean.reason.preserved.symlink = collegamento simbolico conservato

journal.cli.setup.clean.reason.service.guard.mismatch = i dati di verifica del servizio o del wrapper non corrispondono a questa installazione; l'elemento viene conservato

journal.cli.setup.clean.reason.skill.foreign = la destinazione del collegamento simbolico è estranea

journal.cli.setup.clean.reason.skill.preserved = il contenuto delle tue skill è conservato

journal.cli.setup.clean.reason.skipped.after.failure = il passo non è stato eseguito dopo un fallimento precedente

journal.cli.setup.clean.reason.wrapper.cross.repo = l'alias punta a { $target }, non si rimuove

journal.cli.setup.clean.reason.wrapper.dangling = l'alias punta a { $target }, che non esiste; viene conservato

journal.cli.setup.clean.reason.wrapper.foreign = l'alias non è un collegamento simbolico gestito, non si rimuove

journal.cli.setup.clean.reason.wrapper.guard.mismatch = i dati di verifica del wrapper non corrispondono a questa installazione; il wrapper viene conservato

journal.cli.setup.clean.reason.wrapper.unexpected = stato dell'alias imprevisto: { $state }

journal.cli.setup.clean.reason.wrapper.unknown = sconosciuto

journal.cli.setup.clean.reason.wrapper.worktree = si rifiuta di agire da un worktree di git

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall non può essere combinato con { $flags }

journal.cli.setup.clean.refusal.jsonl = JSONL non è supportato come output per --clean-uninstall in questa versione.

journal.cli.setup.clean.refused = disinstallazione pulita rifiutata: { $reason }

journal.cli.setup.clean.step.running = [passo { $step }/{ $total }] disinstallazione di { $name } in corso...

journal.cli.setup.error.home.dir = configurazione iniziale: non è stato possibile determinare la tua directory home

journal.cli.setup.error.refused.before.mutation = solstone journal setup: rifiutato prima della modifica: { $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-in è disponibile solo su Windows

journal.cli.setup.host.journal.binding.changed = l'associazione del diario è cambiata

journal.cli.setup.host.packaged.speech.unavailable = prova del riconoscimento vocale incluso non disponibile

journal.cli.setup.identity.adopted.no.marker = il registro adottato non ha un marcatore di adozione

journal.cli.setup.identity.changed.retry = l'installazione è cambiata durante il cambio della cartella del suo diario; riprova

journal.cli.setup.identity.executable.unavailable = l'eseguibile attuale non è disponibile

journal.cli.setup.identity.finish.recovery.first = finisci la configurazione iniziale o il ripristino prima di cambiare la cartella del diario

journal.cli.setup.identity.finish.setup.first = finisci la configurazione iniziale del diario prima di cambiare la sua cartella

journal.cli.setup.identity.foreign.artifacts = gli artefatti esistenti di wrapper o di servizio sono legati a un'installazione diversa

journal.cli.setup.identity.generation.decimal = la generazione non è un decimale canonico

journal.cli.setup.identity.generation.nonzero = la generazione deve essere diversa da zero

journal.cli.setup.identity.generation.overflow = overflow della generazione

journal.cli.setup.identity.generation.range = la generazione è fuori intervallo

journal.cli.setup.identity.guard.duplicate = campo di verifica dell'identità duplicato: { $field }

journal.cli.setup.identity.guard.incomplete = i dati di verifica dell'artefatto non contengono un'identità completa corrispondente

journal.cli.setup.identity.guard.invalid = campo di verifica dell'identità non valido: { $field }

journal.cli.setup.identity.guard.mismatch = i dati di verifica dell'artefatto non corrispondono all'identità

journal.cli.setup.identity.guard.missing = i dati di verifica dell'identità hanno campi mancanti

journal.cli.setup.identity.guard.root.mismatch = i dati di verifica dell'artefatto non corrispondono alla directory radice ammessa

journal.cli.setup.identity.guarded.no.record = i componenti del wrapper o del servizio hanno dati di verifica, ma nell'archivio delle identità manca il record di installazione corrispondente

journal.cli.setup.identity.home.unset = HOME non è impostato

journal.cli.setup.identity.io.create.home = creazione della directory home della configurazione iniziale: { $error }

journal.cli.setup.identity.legacy.manifest.invalid = la prova del manifest legacy è malformata o illeggibile

journal.cli.setup.identity.legacy.needs.manifest = gli artefatti legacy richiedono un manifest schema-v1 valido senza fornitore

journal.cli.setup.identity.namespace.mismatch = il registro dello spazio dei nomi non corrisponde al suo spazio dei nomi radice

journal.cli.setup.identity.no.bootstrap.evidence = gli artefatti esistenti non hanno una prova di bootstrap valida

journal.cli.setup.identity.not.found = l'identità di installazione non esiste

journal.cli.setup.identity.owner.root.changed = la directory radice di ammissione dell'account del sistema operativo è cambiata durante il blocco

journal.cli.setup.identity.path.outside = PATH si risolve fuori dall'installazione V2

journal.cli.setup.identity.prepared.uninstall = l'identità preparata non può essere disinstallata

journal.cli.setup.identity.provider.app.dir = la base del fornitore di installazione non ha una directory dell'applicazione

journal.cli.setup.identity.provider.parent = la base del fornitore di installazione non ha una directory superiore

journal.cli.setup.identity.record.stage.malformed = file temporaneo del registro non valido

journal.cli.setup.identity.record.stage.stale = il file temporaneo non aggiornato del registro non corrisponde al suo nome

journal.cli.setup.identity.root.unavailable = la radice di installazione non è disponibile

journal.cli.setup.identity.tombstoned.no.marker = il registro contrassegnato come eliminato non ha un marcatore di adozione

journal.cli.setup.identity.uncertain.artifacts = l'associazione dell'artefatto è malformata o ambigua

journal.cli.setup.identity.windows.path.odd = Il percorso di Windows ha un numero dispari di byte

journal.cli.setup.identity.windows.platform.mismatch = la piattaforma dell'account del sistema operativo non corrisponde a questa compilazione di Windows

journal.cli.setup.identity.wrapper.journal.unsafe = il percorso effettivo del diario non può essere rappresentato in modo sicuro nei wrapper gestiti

journal.cli.setup.narrate.artifacts.header = artefatti:

journal.cli.setup.narrate.artifacts.none = { $indent }nessuno

journal.cli.setup.narrate.close.finish.unix = finisci la configurazione iniziale: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = finisci la configurazione iniziale: { $url }/init

journal.cli.setup.narrate.close.open.unix = apri il tuo diario: solstone journal open

journal.cli.setup.narrate.close.open.url = apri il tuo diario: { $url }

journal.cli.setup.narrate.close.skip.service.unix = una volta che il tuo diario è in esecuzione, aprilo con: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = una volta che il tuo diario è in esecuzione, aprilo su { $url }

journal.cli.setup.narrate.complete.counts = { $skipped } di { $total } passi già fatti; eseguiti: { $ran }

journal.cli.setup.narrate.complete.installed = solstone è installato.

journal.cli.setup.narrate.complete.set.up = solstone è configurato.

journal.cli.setup.narrate.model.recovery.direct = l'installazione del modello non è terminata. esegui { $journal } install-models --variant { $variant }, poi { $journal } setup.

journal.cli.setup.narrate.model.recovery.installer = l'installazione del modello non è terminata. esegui { $journal } install-models --variant { $variant }.

journal.cli.setup.narrate.prior.clean.force = solstone journal setup è stato eseguito senza errori l'ultima volta il { $completed_at }; nuova esecuzione di tutti i passi (--force).

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup è stato eseguito senza errori l'ultima volta il { $completed_at }; verifica dello stato attuale.

journal.cli.setup.narrate.prior.force.hint = Usa --force per eseguire di nuovo tutti i passi senza condizioni.

journal.cli.setup.narrate.prior.incomplete.header = l'ultima esecuzione di solstone journal setup il { $started_at } ha lasciato questi passi incompleti:

journal.cli.setup.narrate.prior.incomplete.hint = Una nuova esecuzione verificherà lo stato e ripeterà i passi incompleti.

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (non riuscito)

journal.cli.setup.narrate.sol.keeps.journal = solstone su questo Mac si occupa già di questo diario, quindi la configurazione iniziale non ha installato un programma di avvio in secondo piano.{ $line_break }Esegui solstone journal doctor se qualcosa non va.

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name } non riuscito: { $message }

journal.cli.setup.narrate.step.running = [passo { $index }/{ $total }] { $name } in esecuzione...

journal.cli.setup.narrate.step.running.command = [passo { $index }/{ $total }] { $name } in esecuzione: { $command }

journal.cli.setup.narrate.step.skipped = [passo { $index }/{ $total }] { $name } saltato: { $reason }

journal.cli.setup.parser.cwd = non è stato possibile determinare la directory corrente: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } non deve essere vuoto

journal.cli.setup.parser.path.encoding = non è stato possibile risolvere { $journal_flag }: il percorso non è { $encoding }

journal.cli.setup.parser.path.resolve = non è stato possibile risolvere { $journal_flag }: { $error }

journal.cli.setup.parser.port = { $port_flag } deve essere compreso in { $range } (ricevuto { $value })

journal.cli.setup.parser.sign.in.encoding = argomento { $sign_in_flag }: atteso { $on_value } o { $off_value }

journal.cli.setup.parser.sign.in.invalid = argomento { $sign_in_flag }: scelta non valida: { $value } (scegli tra { $choices })

journal.cli.setup.parser.sign.in.repeated = argomento { $sign_in_flag }: non deve essere ripetuto

journal.cli.setup.parser.timeout = argomento { $timeout_flag }: numero intero non valido

journal.cli.setup.parser.unknown = argomenti non riconosciuti

journal.cli.setup.parser.variant = argomento { $variant_flag }: scelta non valida: { $value } (scegli tra { $choices })

journal.cli.setup.path.added = percorso: aggiunto ~/.local/bin al PATH della shell

journal.cli.setup.path.added.restart = percorso: aggiunto ~/.local/bin al PATH della shell — riavvia la shell o esegui 'exec $SHELL -l' per applicarlo

journal.cli.setup.path.already = percorso: ~/.local/bin è già nel PATH

journal.cli.setup.path.manual = percorso: non è stato possibile aggiungere in automatico ~/.local/bin al PATH — aggiungi a mano questa riga nel rc della shell: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = I pacchetti Windows rendono solstone disponibile direttamente; non è stato installato alcun wrapper POSIX del PATH.

journal.cli.setup.plan.brain = imposterebbe il fornitore locale se questo computer può eseguire il modello locale e lo inizializzerebbe se nulla lo impedisce

journal.cli.setup.plan.doctor = eseguirebbe: { $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = simulazione della configurazione iniziale:

journal.cli.setup.plan.heading.explain = piano della configurazione iniziale:

journal.cli.setup.plan.identity.admission = ammissione dell'identità: verrebbe eseguita prima dei passi di modifica della configurazione iniziale

journal.cli.setup.plan.install.models = eseguirebbe: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }diario: { $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }modalità: { $mode }

journal.cli.setup.plan.model.download.default = { $indent }download del modello: nessun limite di tempo della configurazione iniziale (predefinito)

journal.cli.setup.plan.port = { $indent }porta: { $value } ({ $source })

journal.cli.setup.plan.service = installerebbe e avvierebbe il servizio del diario

journal.cli.setup.plan.skills.journal = eseguirebbe: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = eseguirebbe: { $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }checkout dei sorgenti: False

journal.cli.setup.plan.source.checkout.true = { $indent }checkout dei sorgenti: True

journal.cli.setup.plan.step.header = [passo { $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }variante: { $value } ({ $source })

journal.cli.setup.plan.wrapper.unix = predisporrebbe nel processo i wrapper gestiti solstone e journal

journal.cli.setup.plan.wrapper.windows = salterebbe la predisposizione del wrapper POSIX; il pacchetto Windows espone i comandi direttamente

journal.cli.setup.plan.write.config = scriverebbe: { $path }

journal.cli.setup.prompt.existing.journal = { $path } contiene già dati del diario; procedi? [y/N]:

journal.cli.setup.prompt.proceed = procedi? [y/N]:

journal.cli.setup.retarget.config.unreadable = non è stato possibile leggere le impostazioni salvate del diario: { $error }

journal.cli.setup.retarget.rollback.failed = la configurazione iniziale non è riuscita e non è stato possibile ripristinare l'associazione salvata precedente del diario: { $error }

journal.cli.setup.service.restart.exited = il riavvio del servizio è terminato con codice { $code }

journal.cli.setup.warning.launcher.ownership = avviso: non è stato possibile esaminare la proprietà del programma di avvio di solstone: { $error }

journal.cli.setup.warning.manifest = avviso: non è stato possibile scrivere il manifest della configurazione iniziale: { $error }

journal.cli.setup.warning.package.receipt = solstone journal setup: avviso: non è stato scritto il registro di installazione del pacchetto: { $error }

journal.cli.setup.wrapper.retired.note = rimossi gli strumenti da riga di comando della versione precedente; i loro backup sono in ~/.local/share/solstone/setup-backups

journal.cli.setup.wrapper.skip.path = lasciati invariati i file di login della shell perché è stato selezionato --skip-path

journal.cli.think.activity.blocked = attività bloccata

journal.cli.think.activity.body.data = questa attività proviene da un allenamento { $provider } e riguarda dati del corpo; non viene elaborata ulteriormente.

journal.cli.think.activity.day.missing = manca il file del giorno dell'attività: { $path }

journal.cli.think.activity.fingerprint.failed = non è possibile calcolare l'impronta degli input dell'attività

journal.cli.think.activity.malformed = la dichiarazione della faccetta è malformata. correggila, poi riprova con { $reactivate_flag }.

journal.cli.think.activity.missing = manca la faccetta di destinazione. dopo aver ripristinato la sua dichiarazione, riprova con { $reactivate_flag }; altrimenti riclassifica il segmento di origine.

journal.cli.think.activity.muted.blocked = la faccetta di destinazione è silenziata. riattivala, poi riprova l'attività bloccata con { $reactivate_flag }.

journal.cli.think.activity.muted.retry = la faccetta di destinazione è silenziata. riattivala per riprendere l'elaborazione dell'attività non finita.

journal.cli.think.activity.owner.field.held = chi possiede il diario ha bloccato il risultato dell'attività

journal.cli.think.activity.pending = nuovo tentativo dell'attività in attesa

journal.cli.think.activity.read.blocked = non è stato possibile leggere la dichiarazione della faccetta. dopo aver ripristinato l'accesso, riprova l'attività bloccata con { $reactivate_flag }.

journal.cli.think.activity.read.retry = impossibile leggere la dichiarazione della faccetta. l'elaborazione dell'attività verrà ritentata automaticamente.

journal.cli.think.activity.record.missing = non esiste una voce di attività per questa classificazione. dopo aver corretto la dichiarazione, rielabora il segmento di origine.

journal.cli.think.activity.repair.required = richiede una riparazione

journal.cli.think.activity.replaced = la faccetta di destinazione è stata sostituita. riclassifica il segmento di origine. i risultati precedenti non si applicano alla nuova faccetta.

journal.cli.think.activity.retry.identity = mancata corrispondenza dell'identità del lavoro dell'attività

journal.cli.think.activity.retry.kind = non è un lavoro dell'attività

journal.cli.think.activity.retry.muted = la faccetta dell'attività è silenziata

journal.cli.think.activity.routing = correggi la dichiarazione, poi rielabora questo segmento di origine.

journal.cli.think.activity.row.missing = manca la riga dell'attività: { $path }

journal.cli.think.activity.settled = { $facet }/{ $activity } conclusa: questa attività proviene da un allenamento { $provider } e riguarda dati del corpo; non viene elaborata ulteriormente.

journal.cli.think.activity.state = stato dell'attività non salvato: { $error }

journal.cli.think.activity.state.segment = { $segment }: stato dell'attività non salvato: { $error }

journal.cli.think.activity.work.malformed = lavoro dell'attività malformato: { $path }

journal.cli.think.activity.work.pending = lavoro dell'attività in attesa: { $failures }

journal.cli.think.activity.work.running = l'input precedente dell'attività è ancora in esecuzione

journal.cli.think.activity.work.unreadable = non è possibile leggere il lavoro dell'attività { $path }: { $error }

journal.cli.think.activity.work.version = versione non supportata del lavoro dell'attività

journal.cli.think.argument.integer = argomento { $option }: numero intero non valido

journal.cli.think.argument.unknown = argomenti non riconosciuti: { $argument }

journal.cli.think.argument.value = l'opzione { $option } richiede un argomento

journal.cli.think.cancelled = ragionamento annullato

journal.cli.think.daily.blockers.more = { $names }, +{ $count } in più

journal.cli.think.daily.incomplete = { $units ->
    [one] { $blockers ->
        [one] { $phase } ({ $units } unità giornaliera non conclusa; { $blockers } blocco di segmento ancora presente{ $details })
        [many] { $phase } ({ $units } unità giornaliera non conclusa; { $blockers } di blocchi di segmento ancora presenti{ $details })
       *[other] { $phase } ({ $units } unità giornaliera non conclusa; { $blockers } blocchi di segmento ancora presenti{ $details })
    }
    [many] { $blockers ->
        [one] { $phase } ({ $units } di unità giornaliere non concluse; { $blockers } blocco di segmento ancora presente{ $details })
        [many] { $phase } ({ $units } di unità giornaliere non concluse; { $blockers } di blocchi di segmento ancora presenti{ $details })
       *[other] { $phase } ({ $units } di unità giornaliere non concluse; { $blockers } blocchi di segmento ancora presenti{ $details })
    }
   *[other] { $blockers ->
        [one] { $phase } ({ $units } unità giornaliere non concluse; { $blockers } blocco di segmento ancora presente{ $details })
        [many] { $phase } ({ $units } unità giornaliere non concluse; { $blockers } di blocchi di segmento ancora presenti{ $details })
       *[other] { $phase } ({ $units } unità giornaliere non concluse; { $blockers } blocchi di segmento ancora presenti{ $details })
    }
    }

journal.cli.think.daily.incomplete.record = { $phase } (unità giornaliere non concluse: { $units }; blocchi di segmento ancora presenti: { $blockers }{ $details })

journal.cli.think.daily.inputs.changed = l'input grezzo è cambiato durante l'elaborazione dell'intera giornata

journal.cli.think.daily.location.packet = manca il pacchetto di dati salvato per riusare la posizione del giorno

journal.cli.think.daily.location.read = non è stato possibile leggere la posizione giornaliera

journal.cli.think.daily.snapshot.changed = la prova giornaliera è cambiata prima della preparazione

journal.cli.think.daily.snapshot.changed.after = la prova giornaliera o il contratto sono cambiati durante la preparazione

journal.cli.think.daily.snapshot.freeze = preparazione dell'input giornaliero: { $error }

journal.cli.think.daily.snapshot.parent = la radice del talento non ha una directory superiore

journal.cli.think.daily.snapshot.removed = talento giornaliero rimosso durante la preparazione

journal.cli.think.error = { $command }: { $message }

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.health.day.invalid = giorno non valido { $day }; atteso { $date_format }

journal.cli.think.health.directory = non è possibile leggere la directory { $path }: { $detail }

journal.cli.think.health.marker = errore del marcatore di stato: { $detail }

journal.cli.think.health.marker.atomic = non è stato possibile pubblicare il marcatore di stato: { $error }

journal.cli.think.health.marker.fingerprint = non è stato possibile leggere l'impronta del marcatore di stato: { $detail }

journal.cli.think.health.marker.io = l'I/O del marcatore di stato non è riuscito in { $path }: { $error }

journal.cli.think.health.marker.lock = blocco del marcatore di stato non riuscito: { $error }

journal.cli.think.health.marker.malformed = il marcatore di stato è malformato: { $path }

journal.cli.think.health.marker.stream = il marcatore di stato del flusso è malformato

journal.cli.think.health.metadata = non è possibile leggere i metadati del file { $path }: { $detail }

journal.cli.think.health.progress.unreadable = l'avanzamento del segmento contiene registri illeggibili

journal.cli.think.health.read = errore di I/O del diario: { $detail }

journal.cli.think.health.source = errore della fonte del registro di stato: { $detail }

journal.cli.think.help = uso: { $syntax }

journal.cli.think.host.sense.missing = l'esecutore Sense ospitato non è disponibile

journal.cli.think.intent.gone = la richiesta distruttiva non è più in attesa

journal.cli.think.log.activity.join = { $command }: { $day }/{ $segment } in ritardo si è unito alla sua attività aperta

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } non fa avanzare lo stato in corso dell'attività

journal.cli.think.log.activity.replay = { $command }: il segmento in ritardo { $day }/{ $segment } viene rielaborato col giorno del suo flusso

journal.cli.think.log.activity.turn = avanzamento dello stato dell'attività di { $stream } senza il suo turno: { $error }

journal.cli.think.log.budget = l'esito del ragionamento supera il limite di un record del registro operativo

journal.cli.think.log.cadence.read = Non è stato possibile caricare lo stato della cadenza: { $error }

journal.cli.think.log.cadence.set.aside = Impossibile caricare lo stato di cadenza: file danneggiato accantonato

journal.cli.think.log.daily.search = impossibile esaminare il lavoro di ricerca prima del ragionamento giornaliero: { $error }

journal.cli.think.log.day.format = il giorno deve essere { $date_format }

journal.cli.think.log.day.local = giorno locale non valido

journal.cli.think.log.display.metadata = non è stato possibile salvare i metadati di visualizzazione per { $path }: { $error }

journal.cli.think.log.failed = errore nel registro di esecuzione del ragionamento { $path }: { $detail }

journal.cli.think.log.failure.lock = blocco errori del registro del ragionamento compromesso

journal.cli.think.log.held.release = non è stato possibile rilasciare il trattenimento di { $name } per { $segment }: { $error }

journal.cli.think.log.lock = blocco del registro del ragionamento compromesso

journal.cli.think.log.name.answers = risposte sui nomi: { $answers } modificate, { $judged } attività rivalutate, { $changed } con modifiche, { $waiting } in attesa

journal.cli.think.log.provider = { $left ->
    [one] il fornitore di ragionamento non è disponibile; { $left } segmento attende la prossima esecuzione
    [many] il fornitore di ragionamento non è disponibile; { $left } di segmenti attendono la prossima esecuzione
   *[other] il fornitore di ragionamento non è disponibile; { $left } segmenti attendono la prossima esecuzione
    }

journal.cli.think.log.provider.record = il fornitore di ragionamento non è disponibile; { $left } segmenti attendono la prossima esecuzione

journal.cli.think.log.reconciliation = riconciliazione del nuovo tentativo non riuscita: { $error }

journal.cli.think.log.segment.turn = ragionamento di { $day }/{ $segment } senza il suo turno: { $error }

journal.cli.think.log.work.discovery = work discovery: pass took { $elapsed } ms over { $inspected } of { $days } days; ranked { $handed } tasks for the queue

journal.cli.think.markdown.entities = Entità Sense

journal.cli.think.markdown.entity = { $kind } — { $name } (ruolo={ $role }, fonte={ $source }) — { $context }

journal.cli.think.markdown.object.both = { $frames ->
    [one] { $photos ->
        [one] { $class }: in { $frames } fotogramma e { $photos } foto
        [many] { $class }: in { $frames } fotogramma e { $photos } di foto
       *[other] { $class }: in { $frames } fotogramma e { $photos } foto
    }
    [many] { $photos ->
        [one] { $class }: in { $frames } di fotogrammi e { $photos } foto
        [many] { $class }: in { $frames } di fotogrammi e { $photos } di foto
       *[other] { $class }: in { $frames } di fotogrammi e { $photos } foto
    }
   *[other] { $photos ->
        [one] { $class }: in { $frames } fotogrammi e { $photos } foto
        [many] { $class }: in { $frames } fotogrammi e { $photos } di foto
       *[other] { $class }: in { $frames } fotogrammi e { $photos } foto
    }
    }

journal.cli.think.markdown.object.both.maximum = { $frames ->
    [one] { $photos ->
        [one] { $class }: in { $frames } fotogramma e { $photos } foto, fino a { $most } alla volta
        [many] { $class }: in { $frames } fotogramma e { $photos } di foto, fino a { $most } alla volta
       *[other] { $class }: in { $frames } fotogramma e { $photos } foto, fino a { $most } alla volta
    }
    [many] { $photos ->
        [one] { $class }: in { $frames } di fotogrammi e { $photos } foto, fino a { $most } alla volta
        [many] { $class }: in { $frames } di fotogrammi e { $photos } di foto, fino a { $most } alla volta
       *[other] { $class }: in { $frames } di fotogrammi e { $photos } foto, fino a { $most } alla volta
    }
   *[other] { $photos ->
        [one] { $class }: in { $frames } fotogrammi e { $photos } foto, fino a { $most } alla volta
        [many] { $class }: in { $frames } fotogrammi e { $photos } di foto, fino a { $most } alla volta
       *[other] { $class }: in { $frames } fotogrammi e { $photos } foto, fino a { $most } alla volta
    }
    }

journal.cli.think.markdown.object.frames = { $frames ->
    [one] { $class }: in { $frames } fotogramma
    [many] { $class }: in { $frames } di fotogrammi
   *[other] { $class }: in { $frames } fotogrammi
    }

journal.cli.think.markdown.object.frames.maximum = { $frames ->
    [one] { $class }: in { $frames } fotogramma, fino a { $most } alla volta
    [many] { $class }: in { $frames } di fotogrammi, fino a { $most } alla volta
   *[other] { $class }: in { $frames } fotogrammi, fino a { $most } alla volta
    }

journal.cli.think.markdown.object.photos = { $photos ->
    [one] { $class }: in { $photos } foto
    [many] { $class }: in { $photos } di foto
   *[other] { $class }: in { $photos } foto
    }

journal.cli.think.markdown.object.photos.maximum = { $photos ->
    [one] { $class }: in { $photos } foto, fino a { $most } alla volta
    [many] { $class }: in { $photos } di foto, fino a { $most } alla volta
   *[other] { $class }: in { $photos } foto, fino a { $most } alla volta
    }

journal.cli.think.markdown.objects = Oggetti

journal.cli.think.markdown.partial.counts = Omesso: { $details }

journal.cli.think.markdown.partial.input = Parte dell'input non è rientrata nei limiti. Questo risultato è stato scritto usando solo la parte inclusa.

journal.cli.think.markdown.partial.story = Questo racconto, e tutto ciò che è stato salvato con esso, è stato scritto a partire da una parte dell'attività, non dall'intera attività.

journal.cli.think.markdown.quotes = Citazioni

journal.cli.think.markdown.sense.entities = ### Entità

journal.cli.think.markdown.sense.facets = ### Faccette

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **Parlanti:** { $names }

journal.cli.think.markdown.speaker = Parlante { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · terminale

journal.cli.think.markdown.terminal.notice = testo mostrato nel tuo terminale. indica ciò che era visibile, non ciò che hai letto, digitato o fatto. la mascheratura di password e altri segreti è fatta al meglio possibile; ciò che lasci fuori dalle descrizioni degli schermi non viene rimosso da questo testo.

journal.cli.think.markdown.topics = Temi

journal.cli.think.outcome.completed = { $command }: { $count } completati

journal.cli.think.outcome.failed = { $command }: { $count } non riusciti

journal.cli.think.phase.daily.prerequisites = il lavoro giornaliero è in attesa dei prerequisiti dei suoi segmenti

journal.cli.think.phase.exit = codice di uscita { $code }

journal.cli.think.phase.segment.prerequisites = i prerequisiti del segmento sono cambiati

journal.cli.think.plan.activity.count = segmenti: { $segments }

journal.cli.think.plan.activity.empty = Nessun agente corrisponde al tipo di attività '{ $kind }'

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] Giorno { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (aggiornamento)
   *[ordinary] Giorno { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
    }

journal.cli.think.plan.activity.missing = Attività non trovata: { $activity } nella faccetta '{ $facet }' il { $day }

journal.cli.think.plan.activity.type = tipo:     { $kind }

journal.cli.think.plan.cadence = Giorno { $day } — agenti di cadenza

journal.cli.think.plan.cadence.fire = { $segments ->
    [one] { $activities ->
        [one] avvia  { $name } — finestra: { $segments } segmento, { $activities } attività
        [many] avvia  { $name } — finestra: { $segments } segmento, { $activities } di attività
       *[other] avvia  { $name } — finestra: { $segments } segmento, { $activities } attività
    }
    [many] { $activities ->
        [one] avvia  { $name } — finestra: { $segments } di segmenti, { $activities } attività
        [many] avvia  { $name } — finestra: { $segments } di segmenti, { $activities } di attività
       *[other] avvia  { $name } — finestra: { $segments } di segmenti, { $activities } attività
    }
   *[other] { $activities ->
        [one] avvia  { $name } — finestra: { $segments } segmenti, { $activities } attività
        [many] avvia  { $name } — finestra: { $segments } segmenti, { $activities } di attività
       *[other] avvia  { $name } — finestra: { $segments } segmenti, { $activities } attività
    }
    }

journal.cli.think.plan.cadence.fire.record = avvia  { $name } — finestra: segmenti: { $segments }, attività: { $activities }

journal.cli.think.plan.cadence.idle = no-op { $name } — nessun nuovo lavoro dall'ultima esecuzione della cadenza

journal.cli.think.plan.cadence.skip = salta  { $name } — intervallo non trascorso ({ $seconds }s < { $minutes }m)

journal.cli.think.plan.day = Giorno { $day }

journal.cli.think.plan.day.refresh = Giorno { $day } (aggiornamento)

journal.cli.think.plan.day.segment = Giorno { $day } segmento { $segment }

journal.cli.think.plan.day.segment.refresh = Giorno { $day } segmento { $segment } (aggiornamento)

journal.cli.think.plan.empty.cadence = Nessun prompt per la pianificazione: { $cadence }

journal.cli.think.plan.empty.weekly = Nessun prompt per la pianificazione: { $weekly }

journal.cli.think.plan.flush = Giorno { $day } { $flush_flag } segmento { $segment }

journal.cli.think.plan.flush.empty = Nessun agente idoneo alla chiusura del segmento

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] gen  { $name }
   *[agent] agent  { $name }
    }

journal.cli.think.plan.idle = segmenti inattivi: scrivi solo stub (a meno di { $refresh_flag })

journal.cli.think.plan.orchestrator = Orchestratore di Sense (lineare):

journal.cli.think.plan.post.indexer = Fase successiva: { $command }

journal.cli.think.plan.post.stats = Fase successiva: { $command }

journal.cli.think.plan.pre = Fase precedente:  { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = Priorità { $priority }:

journal.cli.think.plan.reprocess = { $count ->
    [one] Giorno { $day } — rielabora { $count } segmento
    [many] Giorno { $day } — rielabora { $count } di segmenti
   *[other] Giorno { $day } — rielabora { $count } segmenti
    }

journal.cli.think.plan.reprocess.record = Giorno { $day } — rielabora { $count } segmenti

journal.cli.think.plan.schedule.empty = Nessun prompt per la pianificazione: { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) flusso={ $stream }

journal.cli.think.plan.skip = salta { $name } — nessuna attività: { $facets }

journal.cli.think.plan.state = macchina a stati dell'attività: aggiornamenti per segmento

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (esiste) — sempre se il segmento è attivo
    [new] { $step }. { $name } ({ $kind }/{ $format }) (nuovo) — sempre se il segmento è attivo
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — sempre se il segmento è attivo
    }

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (esiste) — se c'è una trascrizione del parlato (non blocca mai il segmento)
    [new] { $step }. { $name } ({ $kind }/{ $format }) (nuovo) — se c'è una trascrizione del parlato (non blocca mai il segmento)
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — se c'è una trascrizione del parlato (non blocca mai il segmento)
    }

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (esiste) — se { $recommend_screen_record }
    [new] { $step }. { $name } ({ $kind }/{ $format }) (nuovo) — se { $recommend_screen_record }
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — se { $recommend_screen_record }
    }

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (esiste) — obbligatorio
    [new] { $step }. { $name } ({ $kind }/{ $format }) (nuovo) — obbligatorio
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — obbligatorio
    }

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (esiste), se ci sono embedding audio
    [new] { $step }. { $name } ({ $kind }/{ $format }) (nuovo), se ci sono embedding audio
   *[plain] { $step }. { $name } ({ $kind }/{ $format }), se ci sono embedding audio
    }

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] gen  { $name }/{ $facet } (esiste)
    [generator_new] gen  { $name }/{ $facet } (nuovo)
    [generator_plain] gen  { $name }/{ $facet }
    [agent_existing] agent  { $name }/{ $facet } (esiste)
    [agent_new] agent  { $name }/{ $facet } (nuovo)
   *[agent_plain] agent  { $name }/{ $facet }
    }

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] gen  { $name } (esiste)
    [generator_new] gen  { $name } (nuovo)
    [generator_plain] gen  { $name }
    [agent_existing] agent  { $name } (esiste)
    [agent_new] agent  { $name } (nuovo)
   *[agent_plain] agent  { $name }
    }

journal.cli.think.plan.total = { $total ->
    [one] Totale: { $total } agente
    [many] Totale: { $total } di agenti
   *[other] Totale: { $total } agenti
    }

journal.cli.think.plan.total.record = Totale: { $total } agenti

journal.cli.think.plan.weekly = Giorno { $day } — agenti settimanali

journal.cli.think.preflight.disk = Il disco del tuo diario è pieno ({ $detail }). Libera spazio su quel disco e riavvia il diario.

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }; usa il percorso supervisionato o arresta quel processo in modo pulito

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }; usa il percorso supervisionato o arresta il processo attuale in modo pulito

journal.cli.think.priority.environment = priorità del lavoro non valida: { $error }

journal.cli.think.priority.syntax = priorità del lavoro non valida; attesi la fascia 1–6 e un orario della fonte

journal.cli.think.repair.segment.missing = segmento di riparazione mancante

journal.cli.think.reprocess.record = non è stato possibile registrare l'esito della rielaborazione: { $error }

journal.cli.think.retry.activity.changed = permesso del nuovo tentativo dell'attività cambiato

journal.cli.think.retry.activity.released = l'attività non è più messa da parte

journal.cli.think.retry.daily.changed = permesso del nuovo tentativo giornaliero cambiato

journal.cli.think.retry.daily.missing = permesso giornaliero mancante

journal.cli.think.retry.daily.released = l'unità giornaliera non è più trattenuta

journal.cli.think.retry.daily.terminal.missing = registro finale giornaliero mancante

journal.cli.think.retry.daily.unresolved = il nuovo tentativo giornaliero non è ancora risolto

journal.cli.think.retry.daily.unused = lo scrittore giornaliero non ha consumato il permesso del nuovo tentativo

journal.cli.think.retry.day.mismatch = il giorno del nuovo tentativo non corrisponde

journal.cli.think.retry.evidence.missing = manca la prova del nuovo tentativo

journal.cli.think.retry.permission.changed = permesso del nuovo tentativo cambiato

journal.cli.think.retry.raw.coordinate.invalid = coordinata nativa del nuovo tentativo non valida

journal.cli.think.retry.raw.coordinate.utf8 = coordinata di nuovo tentativo non-UTF8

journal.cli.think.retry.raw.fingerprint.invalid = l'impronta dell'input dell'errore nativo è malformata

journal.cli.think.retry.raw.handler.missing = l'errore nativo non ha un gestore

journal.cli.think.retry.raw.header.incomplete = l'intestazione dell'elaborazione nativa è incompleta

journal.cli.think.retry.raw.header.kind = l'intestazione dell'elaborazione nativa non è un oggetto

journal.cli.think.retry.raw.kind = non è un'analisi nativa

journal.cli.think.retry.raw.parent.missing = l'output nativo non ha una directory superiore

journal.cli.think.retry.raw.permission.unused = lo scrittore nativo non ha consumato il permesso del nuovo tentativo

journal.cli.think.retry.raw.receipt.changed = è cambiata l'attestazione finale dell'elaborazione nativa

journal.cli.think.retry.raw.receipt.missing = manca l'attestazione finale dell'elaborazione nativa

journal.cli.think.retry.raw.receipt.unpublished = il processo nativo non ha pubblicato l'attestazione finale di questo tentativo

journal.cli.think.retry.raw.receipt.unreadable = l'attestazione finale dell'elaborazione nativa è illeggibile

journal.cli.think.retry.raw.record.malformed = il registro di elaborazione nativo è malformato

journal.cli.think.retry.raw.released = l'output nativo non è più in sospeso

journal.cli.think.retry.raw.schema.unknown = lo schema di elaborazione nativo non è riconosciuto

journal.cli.think.retry.raw.source.invalid = l'errore nativo non ha un nome di file sorgente sicuro

journal.cli.think.retry.raw.source.mismatch = l'origine dell'errore nativo non corrisponde al suo output

journal.cli.think.retry.segment.changed = il permesso di riprovare per il segmento è cambiato

journal.cli.think.retry.talent.disabled = il talento trattenuto non è più attivo

journal.cli.think.retry.talent.dispatch = non è stato possibile inviare il talento trattenuto

journal.cli.think.retry.talent.segment.missing = il segmento non esiste più

journal.cli.think.retry.talent.skipped = non è stato possibile eseguire di nuovo il talento trattenuto

journal.cli.think.routing.log.malformed = ripristino dell'instradamento illeggibile: registri di stato malformati

journal.cli.think.routing.source.invalid = la fonte di instradamento conservata non è valida

journal.cli.think.segment.ambiguous = { $count ->
    [one] segmento { $day }/{ $segment } ambiguo: { $count } flusso ha questo nome
    [many] segmento { $day }/{ $segment } ambiguo: { $count } di flussi hanno questo nome
   *[other] segmento { $day }/{ $segment } ambiguo: { $count } flussi hanno questo nome
}

journal.cli.think.sense.complete = Elaborazione batch completata

journal.cli.think.sense.config.concurrency = sense: valore non valido per { $handler }.{ $setting }; si usa 1

journal.cli.think.sense.config.read = sense: la configurazione del diario non è disponibile: { $error }

journal.cli.think.sense.config.runtime = sense: valore non valido per { $handler }.{ $setting }; si usa { $seconds } s

journal.cli.think.sense.conflict = { $sense_batch_flag } è incompatibile con { $options }

journal.cli.think.sense.day = { $sense_batch_flag } richiede { $day_flag }

journal.cli.think.sense.day.missing = Directory del giorno non trovata: { $path }

journal.cli.think.sense.deferred = { $quantity ->
    [one] Elaborazione batch rinviata: { $deferred } gestore in attesa su { $ran }; verrà ritentata l'elaborazione dei file in sospeso
    [many] Elaborazione batch rinviata: { $deferred } gestori in attesa su { $ran }; verrà ritentata l'elaborazione dei file in sospeso
   *[other] Elaborazione batch rinviata: { $deferred } gestori in attesa su { $ran }; verrà ritentata l'elaborazione dei file in sospeso
}

journal.cli.think.sense.dry.empty = Nessun file in attesa di elaborazione

journal.cli.think.sense.dry.would.process = { $quantity ->
    [one] verrebbe elaborato { $count } file ({ $breakdown }):
    [many] verrebbero elaborati { $count } di file ({ $breakdown }):
   *[other] verrebbero elaborati { $count } file ({ $breakdown }):
}

journal.cli.think.sense.error.delete = non è stato possibile eliminare { $path }: { $error }

journal.cli.think.sense.error.deleted.dirty = rielaborazione: { $path } rimosso; impossibile salvare il flag di rielaborazione per { $day }: { $detail }

journal.cli.think.sense.error.failed = esecuzioni fallite: { $failed } su { $ran }

journal.cli.think.sense.error.held = un altro processo detiene il lease del batch di sense per { $day }

journal.cli.think.sense.error.join = Il worker di Sense non si è arrestato correttamente

journal.cli.think.sense.error.lease = errore del lease del batch di sense: { $error }

journal.cli.think.sense.error.runtime = l'ambiente di esecuzione di callosum del batch non è disponibile

journal.cli.think.sense.error.scan = non è stato possibile scansionare { $path }: { $error }

journal.cli.think.sense.error.timeout = il batch di sense ha superato il limite di { $duration }

journal.cli.think.sense.files = { $quantity ->
    [one] Trovato { $count } file da elaborare ({ $extensions })
    [many] Trovati { $count } di file da elaborare ({ $extensions })
   *[other] Trovati { $count } file da elaborare ({ $extensions })
}

journal.cli.think.sense.interrupted.write = non è stato possibile scrivere l'evento { $event } in { $path }: { $error }

journal.cli.think.sense.lease.skip = Il lease di Sense per il batch del { $day } è occupato; scansione saltata

journal.cli.think.sense.nothing = Non ci sono file ancora da elaborare in { $path }

journal.cli.think.sense.priority.encoding = { $variable } contiene UTF-8 non valido

journal.cli.think.sense.processing.day = { $quantity ->
    [one] Elaborazione in corso dei file del giorno { $day } con { $jobs } attività in parallelo
    [many] Elaborazione in corso dei file del giorno { $day } con { $jobs } di attività in parallelo
   *[other] Elaborazione in corso dei file del giorno { $day } con { $jobs } attività in parallelo
}

journal.cli.think.sense.processing.segment = { $quantity ->
    [one] Elaborazione in corso dei file del giorno { $day } (segmento: { $segment }) con { $jobs } attività in parallelo
    [many] Elaborazione in corso dei file del giorno { $day } (segmento: { $segment }) con { $jobs } di attività in parallelo
   *[other] Elaborazione in corso dei file del giorno { $day } (segmento: { $segment }) con { $jobs } attività in parallelo
}

journal.cli.think.sense.refused = batch di sense rifiutato: { $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
    [one] eliminato { $count } file di output
    [many] eliminati { $count } di file di output
   *[other] eliminati { $count } file di output
}

journal.cli.think.sense.reprocess.deleted.file = eliminato: { $path }

journal.cli.think.sense.reprocess.dry.empty = nessun file da eliminare

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
    [one] verrebbe eliminato { $count } file di output:
    [many] verrebbero eliminati { $count } di file di output:
   *[other] verrebbero eliminati { $count } file di output:
}

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
    [one] conservata { $count } trascrizione creata prima che "lascia fuori le altre voci" fosse attivo: disattivalo per rielaborare quella trascrizione
    [many] conservate { $count } di trascrizioni create prima che "lascia fuori le altre voci" fosse attivo: disattivalo per rielaborarle
   *[other] conservate { $count } trascrizioni create prima che "lascia fuori le altre voci" fosse attivo: disattivalo per rielaborarle
}

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
    [one] conservato { $count } file di output creato con "lascia fuori le altre voci" attivo: non viene rielaborato
    [many] conservati { $count } di file di output creati con "lascia fuori le altre voci" attivo: non vengono rielaborati
   *[other] conservati { $count } file di output creati con "lascia fuori le altre voci" attivo: non vengono rielaborati
}

journal.cli.think.sense.retry.changed = gli input del nuovo tentativo nativo sono cambiati

journal.cli.think.sense.retry.handler = gestore del tentativo nativo sconosciuto

journal.cli.think.sense.retry.kind = il nuovo tentativo non è un'analisi nativa

journal.cli.think.sense.retry.mismatch = il gestore dell'errore nativo non corrisponde alla sua origine

journal.cli.think.sense.worker.authority = l'autorizzazione ad avviare { $handler } non era in gestione

journal.cli.think.sense.worker.deferred = rinviato (codice di uscita { $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } è terminato con codice { $code }

journal.cli.think.sense.worker.failed = errore (codice di uscita { $code })

journal.cli.think.sense.worker.launch = avvio di { $handler } non riuscito

journal.cli.think.sense.worker.launch.failed = sense: avvio di { $handler } non riuscito: { $error }

journal.cli.think.sense.worker.log.tail = sense: la diagnostica del gestore log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: la diagnostica del gestore log={ $log } illeggibile: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } è terminato con codice 0 lasciando l'output incompleto (analisi): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } è terminato con codice 0 senza un file di output regolare: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } è terminato con codice 0 lasciando l'output incompleto ({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } è terminato con codice 0, ma l'output { $path } è illeggibile: { $error }

journal.cli.think.sense.worker.pool = pool di { $handler } non disponibile

journal.cli.think.sense.worker.program.executable = current_exe del dispatcher di { $handler } non riuscito: { $error }

journal.cli.think.sense.worker.program.missing = dispatcher di { $handler } mancante: { $path }

journal.cli.think.sense.worker.program.nonexecutable = il dispatcher di { $handler } non è eseguibile: { $path }

journal.cli.think.sense.worker.program.nonregular = il dispatcher di { $handler } non è un file: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: albero dei processi non terminato handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: la terminazione gestita non è riuscita handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler } watchdog_timeout dopo { $seconds } s

journal.cli.think.sense.worker.watchdog = errore del watchdog o durante l'attesa del processo

journal.cli.think.settle.save = lo stato di assestamento dell'attività non è salvato: { $error }

journal.cli.think.updated.capability = la messa in pari non è disponibile su questa piattaforma

journal.cli.think.updated.conflict = { $updated_flag } è incompatibile con { $options }

journal.cli.think.updated.io = l'I/O di messa in pari non è riuscito in { $path }: { $error }

journal.cli.think.updated.marker = errore del marcatore di messa in pari: { $error }

journal.cli.think.updated.path = errore del percorso del diario per la messa in pari: { $error }

journal.cli.think.updated.state = lo stato di messa in pari è malformato: { $detail }

journal.cli.think.usage.error = uso: { $syntax }{ $line_break }{ $command }: errore: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } è incompatibile con { $segment_flag }, { $segments_flag } e { $flush_flag }

journal.cli.think.validation.activity.requires.day = { $activity_flag } richiede { $day_flag }

journal.cli.think.validation.activity.requires.facet = { $activity_flag } richiede { $facet_flag }

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } è incompatibile con { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag } e { $weekly_flag }

journal.cli.think.validation.daily.only = { $daily_only_flag } richiede { $day_flag } e non può essere combinato con un'altra modalità di ragionamento

journal.cli.think.validation.facet.requires.activity = { $facet_flag } richiede { $activity_flag }

journal.cli.think.validation.flush.incompatible = { $flush_flag } è incompatibile con { $segments_flag } e { $refresh_flag }

journal.cli.think.validation.flush.requires.segment = { $flush_flag } richiede { $segment_flag }

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0 è incompatibile con più worker di { $segments_flag }; usa un limite positivo per { $jobs_flag } o specifica { $segment_workers_flag } 1

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } non può essere combinato con { $activity_flag }

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } è incompatibile con { $refresh_flag }

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } richiede { $activity_flag }

journal.cli.think.validation.repair.segment = { $repair_segment_flag } richiede { $day_flag } e { $segment_flag } e non può essere combinato con un'altra modalità di ragionamento

journal.cli.think.validation.retry.unit = { $retry_unit_flag } richiede { $day_flag } e { $retry_cause_flag } e va usato senza altre modalità di ragionamento

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } deve essere compreso tra 1 e 32

journal.cli.think.validation.segments.incompatible = { $segments_flag } è incompatibile con { $segment_flag } e { $facet_flag }

journal.cli.think.validation.settle.incompatible = { $settle_flag } è incompatibile con { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag } e { $cadence_flag }

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } è incompatibile con { $segment_flag }, { $segments_flag }, { $activity_flag } e { $flush_flag }

journal.cli.think.validation.work.intent = { $work_intent_flag } richiede una rielaborazione giornaliera da zero

journal.cli.think.wait.cortex = l'attesa di cortex non è riuscita: { $error }

journal.cli.think.wait.failed = l'attesa non è riuscita: { $error }

journal.cli.transcribe.audio.directory = Il file audio deve essere in una directory di segmento ({ $pattern }), ma la directory superiore è: { $parent }

journal.cli.transcribe.audio.format = Il formato audio non è supportato: { $extension }. I formati supportati: { $formats }

journal.cli.transcribe.audio.missing = File audio non trovato.{ $line_break }  Provato il percorso assoluto:      { $absolute }{ $line_break }  Provato il percorso relativo al diario: { $relative }

journal.cli.transcribe.backend.choice = l'argomento { $backend_flag }: scelta non valida: '{ $backend }' (scegli tra { $choices })

journal.cli.transcribe.backend.duplicate = l'argomento { $backend_flag }: può essere specificato solo una volta

journal.cli.transcribe.batch.day = { $count ->
    [one] { $verb }: non è stato possibile leggere { $count } giorno
    [many] { $verb }: non è stato possibile leggere { $count } di giorni
   *[other] { $verb }: non è stato possibile leggere { $count } giorni
}

journal.cli.transcribe.batch.day.record = { $verb }: non è stato possibile leggere { $count } giorni

journal.cli.transcribe.batch.failed = trascrizione: errori: { $failed }

journal.cli.transcribe.claim.input.cancelled = la verifica dell'input di elaborazione è stata annullata

journal.cli.transcribe.claim.input.changed.commit = l'input di elaborazione è cambiato prima della pubblicazione

journal.cli.transcribe.claim.input.changed.open = l'input di elaborazione è cambiato durante l'apertura

journal.cli.transcribe.claim.input.changed.read = l'input di elaborazione è cambiato durante la lettura

journal.cli.transcribe.claim.input.no.attempt = nessun tentativo di generare un output per questo input

journal.cli.transcribe.claim.input.not.file = l'input di elaborazione non è un file regolare

journal.cli.transcribe.claim.lock.invalid = elemento del blocco persistente non valido: { $name }

journal.cli.transcribe.claim.lock.missing = manca la directory superiore del blocco persistente: { $path }

journal.cli.transcribe.claim.lock.mode = permessi della voce di blocco persistente: { $mode }, atteso 600: { $path }

journal.cli.transcribe.claim.lock.namespace = l'elemento del blocco persistente è cambiato durante l'acquisizione: { $path }

journal.cli.transcribe.claim.lock.parent.changed = la directory superiore del blocco persistente è cambiata durante l'acquisizione: { $path }

journal.cli.transcribe.claim.parent.missing = manca la directory superiore

journal.cli.transcribe.claim.root.absent = la radice del diario non esiste

journal.cli.transcribe.claim.root.absolute = il percorso radice del diario deve essere assoluto

journal.cli.transcribe.claim.root.ancestor = una directory superiore della radice canonica del diario non è in UTF-8

journal.cli.transcribe.claim.root.canonical.absolute = il percorso radice canonico del diario non è assoluto

journal.cli.transcribe.claim.root.changed = l'origine del diario è cambiata durante l'apertura

journal.cli.transcribe.claim.root.component = la radice canonica del diario non ha un componente finale

journal.cli.transcribe.claim.root.directory = la radice del diario non è una directory

journal.cli.transcribe.claim.root.invalid = radice del diario non valida { $path }: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = radice del diario non supportata { $path }: { $detail }

journal.cli.transcribe.claim.segment.not.covered = il segmento non è coperto da questi tentativi di output

journal.cli.transcribe.claim.target.name = manca il nome di destinazione del blocco

journal.cli.transcribe.config.backend = { $key } non valido nella configurazione del diario; scegli uno tra: { $backends }

journal.cli.transcribe.error.asset.absent = risorsa del modello { $asset } assente o vuota; ricerca in { $paths }

journal.cli.transcribe.error.asset.digest = la risorsa del modello { $asset } in { $path } ha { $code_sha256 } { $actual }, atteso { $expected }

journal.cli.transcribe.error.asset.executable = non è stato possibile determinare l'eseguibile corrente: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } non fornisce la risorsa del modello non vuota { $asset }

journal.cli.transcribe.error.audio.budget = superato il limite di { $limit } campioni decodificati per { $path }

journal.cli.transcribe.error.audio.corrupt = input audio corrotto { $path }: { $detail }

journal.cli.transcribe.error.audio.empty = l'input audio è vuoto: { $path }

journal.cli.transcribe.error.audio.ffmpeg = errore di { $code_ffmpeg } per { $path }: { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
    [one] { $flushed ->
        [one] buffer del ricampionatore per { $path } ancora occupato dopo { $iterations } iterazione ({ $flushed } campione recuperato; { $remaining } ancora nel buffer)
        [many] buffer del ricampionatore per { $path } ancora occupato dopo { $iterations } iterazione ({ $flushed } di campioni recuperati; { $remaining } ancora nel buffer)
        *[other] buffer del ricampionatore per { $path } ancora occupato dopo { $iterations } iterazione ({ $flushed } campioni recuperati; { $remaining } ancora nel buffer)
    }
    [many] { $flushed ->
        [one] buffer del ricampionatore per { $path } ancora occupato dopo { $iterations } di iterazioni ({ $flushed } campione recuperato; { $remaining } ancora nel buffer)
        [many] buffer del ricampionatore per { $path } ancora occupato dopo { $iterations } di iterazioni ({ $flushed } di campioni recuperati; { $remaining } ancora nel buffer)
        *[other] buffer del ricampionatore per { $path } ancora occupato dopo { $iterations } di iterazioni ({ $flushed } campioni recuperati; { $remaining } ancora nel buffer)
    }
    *[other] { $flushed ->
        [one] buffer del ricampionatore per { $path } ancora occupato dopo { $iterations } iterazioni ({ $flushed } campione recuperato; { $remaining } ancora nel buffer)
        [many] buffer del ricampionatore per { $path } ancora occupato dopo { $iterations } iterazioni ({ $flushed } di campioni recuperati; { $remaining } ancora nel buffer)
        *[other] buffer del ricampionatore per { $path } ancora occupato dopo { $iterations } iterazioni ({ $flushed } campioni recuperati; { $remaining } ancora nel buffer)
    }
}

journal.cli.transcribe.error.audio.io = errore di { $code_i_o } per { $path }: { $error }

journal.cli.transcribe.error.audio.sample.rate = la frequenza di campionamento { $code_wav } non è valida: { $rate }

journal.cli.transcribe.error.audio.samples = nessun campione audio decodificato da { $path }

journal.cli.transcribe.error.audio.sidecar.create = non è possibile creare il sidecar { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = non è possibile sincronizzare su disco il sidecar { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.sidecar.write = non è possibile scrivere il sidecar { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.stream = nessun flusso audio in { $path }

journal.cli.transcribe.error.audio.wav.size = { $samples ->
    [one] I dati WAV sono troppo grandi per un campo { $riff_u32 }: { $samples } campione
    [many] I dati WAV sono troppo grandi per un campo { $riff_u32 }: { $samples } di campioni
   *[other] I dati WAV sono troppo grandi per un campo { $riff_u32 }: { $samples } campioni
}

journal.cli.transcribe.error.backend.memory = nessun backend { $code_stt } utilizzabile (memoria disponibile: { $available }, minimo locale: { $floor })

journal.cli.transcribe.error.backend.platform = il backend { $code_stt } non è disponibile su questa piattaforma host: { $backend }

journal.cli.transcribe.error.cancelled = trascrizione integrata annullata prima della pubblicazione

journal.cli.transcribe.error.claim = non è stato possibile riservare in esclusiva la trascrizione per { $path }: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = la gestione dell'audio confidenziale è disattivata

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = la modalità confidenziale blocca il backend { $code_stt } { $backend }; l'audio grezzo deve restare in locale

journal.cli.transcribe.error.confidential.failure = la trascrizione confidenziale { $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = { $code_stt } ospitato ha restituito { $code_http } { $status }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = { $code_stt } ospitato ha restituito { $code_http } 401

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = verifica di ammissione all'elaborazione confidenziale non riuscita

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = il canale di attestazione confidenziale non è pronto

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = l'endpoint confidenziale non ha una credenziale

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = la modalità confidenziale non ha un endpoint { $code_byo } confidenziale

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = la modalità confidenziale non è più attiva

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = una voce relativa a una parola era vuota

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = mancava una chiave obbligatoria nella voce di una parola

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = mancava `end` nella voce di una parola

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = mancava `start` nella voce di una parola

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = mancava `word` nella voce di una parola

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = la voce di una parola non era un oggetto

journal.cli.transcribe.error.confidential.word.contract = la risposta { $code_stt } ospitata ha violato il contratto { $code_json } dettagliato: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = la risposta non aveva un array di parole

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = la risposta conteneva testo, ma senza tempi per parola

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = la risposta non era un oggetto

journal.cli.transcribe.error.confidential.word.response.was.not.json = la risposta non era { $code_json }

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = il campo `{ $key }` della parola non era un numero finito (trovato: { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = il { $code_json } dell'ausiliario non era un oggetto

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = la risposta dell'ausiliario ha { $key } non valido

journal.cli.transcribe.error.coreml.helper.response.missing.key = manca { $key } nella risposta dell'ausiliario

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = manca { $code_token_timings } nella risposta dell'ausiliario

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = l'ausiliario ha restituito la trascrizione senza tempi dei token

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = i tempi dei token dell'ausiliario non hanno prodotto parole

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = il { $code_json } della versione dell'ausiliario non era un oggetto

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = manca { $field } nella risposta della versione dell'ausiliario

journal.cli.transcribe.error.coreml.missing.stderr.pipe = manca la pipe { $code_stderr }

journal.cli.transcribe.error.coreml.missing.stdout.pipe = manca la pipe { $code_stdout }

journal.cli.transcribe.error.coreml.name.reader.panicked = il lettore { $name } è andato in panic

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = il modello { $code_parakeet } { $code_coreml } non è ancora installato: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = l'ausiliario { $code_parakeet } è terminato con { $status }

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = manca l'ausiliario { $code_parakeet }: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = l'ausiliario { $code_parakeet } non è un file: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = l'ausiliario { $code_parakeet } non è eseguibile: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = tempo scaduto per l'ausiliario { $code_parakeet }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = tempo scaduto per l'ausiliario { $code_parakeet } dopo { $seconds } s

journal.cli.transcribe.error.coreml.publication.busy = il blocco di pubblicazione { $code_parakeet } { $code_coreml } è occupato

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = la temporizzazione del token deve essere un oggetto

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = valori ammessi per il dispositivo: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } è supportato solo su linux e windows

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = l'ausiliario { $code_parakeet } non è ancora pronto.

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = la risposta contiene testo, ma senza tempi per parola

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = la temporizzazione della parola contiene un valore numerico non valido

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = il testo associato al tempo della parola era vuoto

journal.cli.transcribe.error.input.inspect = non è stato possibile ispezionare l'input { $path }: { $detail }

journal.cli.transcribe.error.orphan = non è stato possibile rimuovere il file { $code_npz } orfano { $path }: { $detail }

journal.cli.transcribe.error.payload.parent = la destinazione della trascrizione non ha una directory superiore

journal.cli.transcribe.error.process.admission = avvio del processo ospitato non autorizzato: { $reason }

journal.cli.transcribe.error.process.capability = la funzionalità dell'host non è disponibile: { $needed }

journal.cli.transcribe.error.process.command = non è possibile avviare un comando vuoto

journal.cli.transcribe.error.process.confirm = conferma dopo l'avvio non riuscita per il pid { $pid }: { $error }

journal.cli.transcribe.error.process.explicit = l'autorizzazione all'avvio non è dichiarata come non gestita

journal.cli.transcribe.error.process.identity = non è stato possibile rilevare l'identità legata all'avvio del processo con pid { $pid }

journal.cli.transcribe.error.process.log = non è stato possibile preparare il registro operativo: { $error }

journal.cli.transcribe.error.process.output = l'output del processo figlio non è disponibile

journal.cli.transcribe.error.process.spawn = non è stato possibile avviare il processo figlio: { $error }

journal.cli.transcribe.error.process.terminate = non è stato possibile terminare il processo figlio: { $error }

journal.cli.transcribe.error.process.unowned.reason = il motivo di { $code_explicitlyunowned } deve essere non vuoto

journal.cli.transcribe.error.speaker.analysis = l'analisi del parlante non è riuscita: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = l'enunciato della trascrizione completa non ha { $field } valido

journal.cli.transcribe.error.terminal.payload = non è stato possibile preparare il payload finale: { $detail }

journal.cli.transcribe.error.terminal.payload.path = non è stato possibile preparare o rimuovere il payload finale { $path }: { $detail }

journal.cli.transcribe.error.terminal.request = non è stato possibile serializzare la richiesta di scrittura del risultato finale: { $detail }

journal.cli.transcribe.error.transcript.payload = non è stato possibile preparare il payload della trascrizione: { $detail }

journal.cli.transcribe.error.transcript.payload.path = non è stato possibile preparare o rimuovere il payload della trascrizione { $path }: { $detail }

journal.cli.transcribe.error.transcript.request = non è stato possibile serializzare la richiesta di scrittura della trascrizione: { $detail }

journal.cli.transcribe.error.vad.contract.exit = errore di contratto dell'ausiliario { $code_vad } (uscita { $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = errore di contratto dell'ausiliario { $code_vad } (uscita { $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = errore di contratto dell'ausiliario { $code_vad } (nessun codice di uscita): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = errore di contratto dell'ausiliario { $code_vad } (nessun codice di uscita): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = non è stato possibile creare la directory di input di { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = non è stato possibile rimuovere la directory di input di { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = non è stato possibile rimuovere la directory di input di { $code_vad }: l'input è ancora in uso

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = non è stato possibile inviare la richiesta di { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = non è stato possibile serializzare la richiesta di { $code_vad }: { $error }

journal.cli.transcribe.error.vad.error.empty = la risposta di errore di { $code_vad } era vuota

journal.cli.transcribe.error.vad.error.many = la risposta di errore di { $code_vad } conteneva più di una riga

journal.cli.transcribe.error.vad.error.utf8 = la risposta di errore di { $code_vad } non era in { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.helper = ausiliario { $code_vad }: { $reason } (codice di uscita { $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = non è stato possibile avviare l'ausiliario { $code_vad } { $path }: { $detail }

journal.cli.transcribe.error.vad.response.empty = la risposta di { $code_vad } era vuota

journal.cli.transcribe.error.vad.response.many = la risposta di { $code_vad } conteneva più di una riga

journal.cli.transcribe.error.vad.response.utf8 = la risposta di { $code_vad } non era in { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = la risposta di errore di { $code_vad } non ha schema, motivo o dettaglio

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = la risposta di errore di { $code_vad } deve essere un oggetto

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = la risposta di errore di { $code_vad } viola il suo schema

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = la risposta di errore di { $code_vad } non era { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = { $code_stdin } non era disponibile per l'ausiliario { $code_vad }

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = l'ausiliario { $code_vad } è terminato senza codice di uscita

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = la risposta di { $code_vad } ha uno schema sconosciuto

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = la risposta di { $code_vad } non ha il booleano { $code_has_speech }

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = la risposta di { $code_vad } non ha { $field } non vuoto

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = la risposta di { $code_vad } non ha { $field } finito non negativo

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = la risposta di { $code_vad } non contiene un array di segmenti di parlato

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = la risposta di { $code_vad } deve essere un oggetto

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = la risposta di { $code_vad } non era { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = un segmento di parlato di { $code_vad } finisce prima di iniziare

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = l'elemento del parlato di { $code_vad } non ha un indice di campione { $field } valido

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = l'elemento del parlato di { $code_vad } deve essere un oggetto

journal.cli.transcribe.error.vad.wait.failed = non è stato possibile attendere l'ausiliario { $code_vad }: { $detail }

journal.cli.transcribe.error.vad.write = non è stato possibile scrivere l'input di { $code_vad }: { $detail }

journal.cli.transcribe.error.voice.wait = la trascrizione della sola tua voce è in attesa: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = tempo scaduto per l'ammissione dell'ausiliario con limiti di risorse

journal.cli.transcribe.error.windows.blocked = { $detail }; la pulizia dell'ausiliario precedente blocca l'ammissione: { $blockers }

journal.cli.transcribe.error.windows.cancelled = l'ausiliario con limiti di risorse è stato annullato

journal.cli.transcribe.error.windows.cleanup = { $detail }; la pulizia era ancora incompleta al termine: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }; pulizia incompleta al termine: { $cleanup }; la pulizia dell'ausiliario precedente blocca l'ammissione: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = accesso alla pulizia dell'ausiliario con limiti già occupato

journal.cli.transcribe.error.windows.cleanup.pending = la pulizia di un ausiliario con limiti precedente blocca l'ammissione

journal.cli.transcribe.error.windows.current.directory.not.directory = il percorso di lavoro dell'ausiliario con limiti non è una directory

journal.cli.transcribe.error.windows.current.directory.outside.package = la directory di lavoro dell'ausiliario con limiti è fuori dalla radice del suo pacchetto

journal.cli.transcribe.error.windows.current.directory.unavailable = non è stato possibile risolvere il percorso canonico della directory dell'ausiliario con limiti

journal.cli.transcribe.error.windows.deadline.exceeded = l'ausiliario con limiti di risorse non ha finito entro la scadenza

journal.cli.transcribe.error.windows.executable.not.file = l'eseguibile dell'ausiliario con limiti non è un file regolare

journal.cli.transcribe.error.windows.executable.outside.package = l'eseguibile dell'ausiliario con limiti è fuori dalla radice del suo pacchetto

journal.cli.transcribe.error.windows.executable.unavailable = percorso canonico dell'eseguibile dell'ausiliario con limiti non risolto

journal.cli.transcribe.error.windows.input.limit.exceeded = l'input dell'ausiliario con limiti supera il limite di byte dichiarato

journal.cli.transcribe.error.windows.input.write.failed = non è stato possibile scrivere l'input dell'ausiliario con limiti

journal.cli.transcribe.error.windows.io.worker.start.failed = avvio del worker { $stream } { $code_i_o } dell'ausiliario con limiti non riuscito

journal.cli.transcribe.error.windows.job.not.quiescent = l'ausiliario con limiti è terminato senza confermare la fine dei processi nel Job

journal.cli.transcribe.error.windows.launch.failed = ausiliario con limiti fallito prima di identificare il processo figlio gestito

journal.cli.transcribe.error.windows.launch.finalization.failed = la finalizzazione dell'avvio nativo non è riuscita: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = l'ambiente dell'ausiliario con limiti richiede un valore { $code_systemroot } non vuoto

journal.cli.transcribe.error.windows.output.limit.exceeded = l'output { $stream } dell'ausiliario con limiti ha superato il limite di byte dichiarato

journal.cli.transcribe.error.windows.output.read.failed = non è stato possibile leggere l'output { $stream } dell'ausiliario con limiti

journal.cli.transcribe.error.windows.package.root.unavailable = non è stato possibile risolvere il percorso canonico della radice del pacchetto dell'ausiliario con limiti

journal.cli.transcribe.error.windows.path.environment.refused = l'ambiente dell'ausiliario con limiti non può contenere { $code_path }

journal.cli.transcribe.error.windows.path.not.representable = il percorso dell'ausiliario con limiti non è rappresentabile nel comando gestito di Windows

journal.cli.transcribe.error.windows.process.observation.failed = non è stato possibile osservare il processo dell'ausiliario con limiti

journal.cli.transcribe.error.windows.zero.limit = il limite di byte { $stream } dell'ausiliario con limiti non può essere zero

journal.cli.transcribe.error.windows.zero.timeout = il timeout dell'ausiliario con limiti non può essere zero

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } non rientra nell'intervallo di un giorno

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } non corrisponde alle dimensioni

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } è troppo grande

journal.cli.transcribe.error.writer.cancelled = la pubblicazione della trascrizione è stata annullata prima dell'ammissione

journal.cli.transcribe.error.writer.destination = la destinazione esiste già: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } deve essere { $code_float32_le }

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = duration e noisy devono essere forniti insieme

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = il numero di valori in { $code_durations_s } non corrisponde alle dimensioni

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } deve avere valori { $code_f32 } finiti

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = encoder deve essere non vuoto

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } deve essere un booleano

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } deve essere un numero finito

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } deve essere una stringa

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } deve essere un array

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } deve essere un intero

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } deve essere un intero senza segno

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = i numeri dell'intestazione devono essere finiti

journal.cli.transcribe.error.writer.id.range = l'id deve essere in { $code_1_i32_max }

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = frammento di payload { $code_f32 } non valido

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } e { $code_npz_path } devono avere la stessa directory e lo stesso nome base

journal.cli.transcribe.error.writer.missing.required.field.key = manca il campo obbligatorio { $key }

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_s } è obbligatorio quando { $code_noisy_rms } è presente

journal.cli.transcribe.error.writer.npz.cancelled = annullato

journal.cli.transcribe.error.writer.npz.count = { $code_npz } contiene un numero inatteso di voci

journal.cli.transcribe.error.writer.npz.members = le voci di { $code_npz } non rispettano il contratto del sidecar della trascrizione

journal.cli.transcribe.error.writer.npz.missing = manca la voce { $name } in { $code_npz }

journal.cli.transcribe.error.writer.npz.parent = la destinazione npz non ha una directory superiore

journal.cli.transcribe.error.writer.npz.readback = la voce { $name } di { $code_npz } non corrisponde alla rilettura

journal.cli.transcribe.error.writer.output.path.has.no.parent = il percorso di output non ha una directory superiore

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = i percorsi di output devono essere non vuoti

journal.cli.transcribe.error.writer.payload.finite = valore non finito nel payload dell'embedding alla riga { $row }, colonna { $column }

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } deve essere { $code_raw_f32le_row_major_v1 }

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = la dimensione del payload non corrisponde a { $code_byte_count }

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = manca l'istantanea jsonl precedente

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = manca l'istantanea npz precedente

journal.cli.transcribe.error.writer.prior.restore.refused = ripristino dello stato precedente rifiutato

journal.cli.transcribe.error.writer.private.stage.is.missing = manca la directory di preparazione privata

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = la copia privata della trascrizione non corrispondeva al file preparato

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = manca il jsonl privato della trascrizione

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = il numero arrotondato dell'intestazione non è { $code_json }-rappresentabile

journal.cli.transcribe.error.writer.schema = schema sconosciuto: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } deve essere un oggetto

journal.cli.transcribe.error.writer.shape.byte.count.overflows = overflow nel calcolo dei byte dalle dimensioni

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = le dimensioni devono essere { $code_row_count_256 }

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = il numero di righe supera il limite

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence_multi_fraction } è obbligatorio con { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence_version } è obbligatorio con { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker deve essere una stringa, un intero o null, oppure essere assente

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_speech_loud_windows } è obbligatorio quando { $code_loud_windows } è positivo

journal.cli.transcribe.error.writer.stage.path.already.exists = il percorso di preparazione esiste già

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = il percorso di preparazione è un collegamento simbolico

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = il percorso di preparazione non è una directory privata

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = la rimozione del file npz non aggiornato è stata rifiutata

journal.cli.transcribe.error.writer.statement = enunciato { $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = l'enunciato { $index } duplica l'id { $id }

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = l'ID dell'enunciato non è un ID di enunciato della trascrizione

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = l'ID dell'enunciato è fuori dall'intervallo di { $code_i32 }

journal.cli.transcribe.error.writer.statement.id.missing = all'enunciato { $index } manca l'id

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = il numero di { $code_statement_ids } non corrisponde alle dimensioni

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = gli ID degli enunciati devono essere unici

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = testo dell'enunciato più corto del previsto dopo il ritaglio

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = il testo dell'enunciato non è { $code_utf_8 } valido

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = text deve essere una stringa non vuota

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } deve essere non negativo

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } deve essere true se presente

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = versione attesa { $expected }, ottenuta { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = manca { $field }

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } deve essere finito

journal.cli.transcribe.error.writer.turn.invalid = { $code_speaker_turn_evidence } non valido: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = l'intervallo { $index } { $code_end_s } { $end_s } supera { $code_audio_duration_s } { $audio_duration_s }

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = l'intervallo { $index } ha chiavi inattese

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = l'intervallo { $index } è un duplicato esatto

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = l'intervallo { $index } è invertito: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = l'intervallo { $index } deve essere un oggetto

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = l'intervallo { $index } { $code_start_s } deve essere non negativo

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = ranges deve essere un array

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = gli intervalli devono essere ordinati: l'intervallo { $index } è fuori ordine

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = la prova dei turni di parlante ha chiavi inattese

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = la prova dei turni di parlante deve essere un oggetto

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = version deve essere una stringa

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = campo extra della directory centrale a { $extra_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = intestazione centrale a { $central_header_start }: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = nome nella directory centrale a { $name_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = il record della directory centrale va oltre la fine dell'archivio

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = firma della directory centrale a { $central_header_start }

journal.cli.transcribe.error.writer.zip.cp437.scalar = { $code_cp437 } scalare

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = il nome contrassegnato non è { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = intestazione locale a { $header_start }: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = firma locale a { $header_start }

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = la directory centrale e l'indice del lettore ZIP non coincidono

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = nell'indice ZIP manca una voce della directory centrale

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = posizione della directory centrale ripetuta nell'indice ZIP

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = il CRC del campo extra del percorso Unicode non corrisponde

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = il campo extra del percorso Unicode non è in { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = campo extra del percorso Unicode troppo corto

journal.cli.transcribe.error.writer.zip.unproved = nome della voce zip { $index } non verificato: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = l'archivio compresso zip è illeggibile: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = più voci zip con lo stesso nome: { $name }

journal.cli.transcribe.feed.failure = non è stato possibile aggiungere candidati parlanti al pool per { $path }: { $detail }

journal.cli.transcribe.feed.parse = non è stato possibile analizzare la trascrizione: { $detail }

journal.cli.transcribe.feed.pool.lock = il blocco del pool di candidati non è riuscito: { $detail }

journal.cli.transcribe.feed.pool.read = la lettura del pool di candidati non è riuscita: { $detail }

journal.cli.transcribe.feed.pool.width = discrepanza nella larghezza del centroide del pool di candidati

journal.cli.transcribe.feed.pool.write = la scrittura del pool di candidati non è riuscita: { $detail }

journal.cli.transcribe.feed.read = non è stato possibile leggere la trascrizione: { $detail }

journal.cli.transcribe.feed.unreadable = non è stato possibile leggere la trascrizione completata o gli embedding

journal.cli.transcribe.file.failed = { $file }: la trascrizione non è riuscita ({ $reason }); dettagli: { $output }

journal.cli.transcribe.help = uso: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }Trascrivi i file audio con { $stt } intercambiabile e analisi nativa dei parlanti{ $line_break }{ $line_break }argomenti posizionali:{ $line_break }  { $input }            Percorso dell'audio in un segmento del diario, ad es.{ $line_break }                        { $sample }{ $line_break }{ $line_break }opzioni:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }mostra l'aiuto ed esci{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }Trascrivi in batch l'audio del diario ancora{ $line_break }                        da elaborare{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }Rielabora il file e sovrascrivi l'output{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        Backend { $stt } (sostituisce la configurazione e la scelta{ $line_break }                        automatica in base alle risorse){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Attiva l'output dettagliato{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Attiva il registro di debug

journal.cli.transcribe.installation.capability.mismatch = l'autorizzazione di generazione non corrisponde all'installazione attuale

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: piattaforma non supportata

journal.cli.transcribe.installation.grant.kind = tipo di concessione di generazione inatteso

journal.cli.transcribe.installation.grant.required = la concessione di generazione autenticata è mancante o duplicata

journal.cli.transcribe.installation.helper.parent = { $helper }: l'eseguibile corrente non ha una directory superiore

journal.cli.transcribe.installation.id.encoding = ID di generazione non-{ $unicode }

journal.cli.transcribe.installation.lock.kind = il blocco di generazione non è un file regolare

journal.cli.transcribe.installation.metadata.malformed = metadati di generazione malformati

journal.cli.transcribe.installation.metadata.partial = metadati di generazione incompleti

journal.cli.transcribe.installation.metadata.required = mancano i metadati di generazione

journal.cli.transcribe.installation.metadata.unverified = i metadati di generazione non hanno un'autorizzazione di avvio autenticata

journal.cli.transcribe.installation.obsolete = marcatore obsoleto del descrittore di generazione { $windows }

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = la provenienza di avvio della generazione non corrisponde a questa radice

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = token di generazione non-{ $unicode }

journal.cli.transcribe.owner.running = il tuo diario è in funzione e trascrive le registrazioni da sé. importa invece la registrazione con '{ $import }'.

journal.cli.transcribe.owner.stopped = il tuo diario è fermo. avvialo con '{ $up }' e poi importa la registrazione con '{ $import }'. il diario la trascriverà.

journal.cli.transcribe.selection.conflict = { $all_flag } e { $input } si escludono a vicenda

journal.cli.transcribe.selection.missing = fornisci { $input } o { $all_flag }

journal.cli.transcribe.sound.all.windows.failed = etichettatura audio non riuscita in tutte le finestre di analisi: { $detail }

journal.cli.transcribe.sound.engine.absent = il motore ced non è installato

journal.cli.transcribe.sound.failed = l'etichettatura del suono non è riuscita: { $error }

journal.cli.transcribe.sound.helper.executable = il binario dell'ausiliario ced non è eseguibile: { $path }

journal.cli.transcribe.sound.helper.io = l'I/O dell'ausiliario ced non è riuscito: { $detail }

journal.cli.transcribe.sound.helper.large = la risposta di ced ha superato 64 MiB

journal.cli.transcribe.sound.helper.missing = manca il binario dell'ausiliario ced: { $path }

journal.cli.transcribe.sound.helper.parent = l'eseguibile attuale non ha una directory superiore

journal.cli.transcribe.sound.helper.response = la risposta dell'ausiliario ced non era JSON valido: { $detail }

journal.cli.transcribe.sound.helper.spawn = non è stato possibile avviare l'ausiliario ced: { $detail }

journal.cli.transcribe.sound.helper.unresolved = non è stato possibile risolvere l'ausiliario ced: { $detail }

journal.cli.transcribe.sound.helper.windows = CED deve essere chiamato dall'host Windows

journal.cli.transcribe.sound.package.platform = piattaforma CED non supportata { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = la verifica del pacchetto CED di Windows richiede un ambiente di esecuzione Windows

journal.cli.transcribe.sound.prepare = non è stato possibile preparare l'audio per l'etichettatura del suono: { $error }

journal.cli.transcribe.sound.probe.helper.unexpected = l'ausiliario di sonda ced ha restituito una risposta inattesa: { $response }

journal.cli.transcribe.sound.probe.unexpected = la sonda ced ha restituito una risposta inattesa: { $response }

journal.cli.transcribe.sound.schema = l'etichettatura del suono ha restituito uno schema di risposta inatteso

journal.cli.transcribe.sound.unsupported = etichettatore del suono disattivato: risorse ced non supportate su { $os }/{ $arch }

journal.cli.transcribe.sound.window.count = l'etichettatura del suono ha restituito un numero inatteso di finestre di analisi

journal.cli.transcribe.sound.window.ok = l'etichettatura del suono ha restituito una finestra di analisi senza il campo { $field }

journal.cli.transcribe.sound.windows.launch = l'avvio dell'ausiliario CED non è riuscito: { $error }

journal.cli.transcribe.sound.windows.library = la libreria della richiesta CED non corrisponde al pacchetto firmato

journal.cli.transcribe.sound.windows.package.bin = l'eseguibile in esecuzione non è nella directory bin del pacchetto

journal.cli.transcribe.sound.windows.package.member = il payload firmato dell'app CED rifiuta { $member }: { $error }

journal.cli.transcribe.sound.windows.package.parent = l'eseguibile in esecuzione non ha una directory che lo contiene

journal.cli.transcribe.sound.windows.package.root = la directory bin del pacchetto non ha una radice del pacchetto

journal.cli.transcribe.sound.windows.probe = l'ausiliario CED ha restituito una risposta di sonda non valida

journal.cli.transcribe.sound.windows.root = { $variable } non è impostato

journal.cli.transcribe.sound.windows.signed = Windows CED richiede l'ausiliario del pacchetto firmato e il suo comando dichiarato

journal.cli.transcribe.stage.confidential.cap = l'audio dura { $seconds } s. verrebbero inviati { $bytes } byte e lo STT confidenziale ne accetta al massimo { $limit }.

journal.cli.transcribe.stage.confidential.verification.clear = verifica della trascrizione confidenziale per { $path } non rimossa: { $error }

journal.cli.transcribe.stage.confidential.verification.record = la verifica della trascrizione confidenziale non è stata annotata per { $path }: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = manca lo spool provvisorio per il passaggio di riconoscimento

journal.cli.transcribe.stage.embedded.range.missing = manca l'intervallo del turno unito

journal.cli.transcribe.stage.embedded.scratch = spazio temporaneo del trascrittore integrato non creato: { $error }

journal.cli.transcribe.stage.output.parent = il percorso della trascrizione non ha una directory superiore

journal.cli.transcribe.stage.owner.deleted.unrecorded = originale eliminato dopo il filtro della voce; evento di eliminazione non annotato

journal.cli.transcribe.stage.owner.helper.outdated = l'ausiliario precede il supporto per sovrapposizioni o turni nell'analisi dei parlanti

journal.cli.transcribe.stage.owner.not.deleted = originale della registrazione filtrata ora non eliminato: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = salva una voce in "parlanti" o disattiva { $setting }

journal.cli.transcribe.stage.owner.save.to.finish = salva una voce in "parlanti" per completare questa registrazione filtrata

journal.cli.transcribe.summary = { $processed } elaborati, { $skipped } saltati (già trascritti)

journal.cli.transcribe.summary.deferred = { $processed } elaborati, { $skipped } saltati (già trascritti), { $deferred } rinviati (il fornitore non è pronto, si riproverà)

journal.cli.transcribe.summary.deferred.failed = { $processed } elaborati, { $skipped } saltati (già trascritti), { $deferred } rinviati (il fornitore non è pronto, si riproverà), { $failed } falliti

journal.cli.transcribe.summary.failed = { $processed } elaborati, { $skipped } saltati (già trascritti), { $failed } falliti

journal.cli.transcribe.usage.error = uso: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: errore: { $message }

journal.cli.client.error.port.closed = l'accesso locale tramite questa porta è chiuso. usa l'account su cui è in esecuzione il tuo diario, verifica che sia selezionato il diario giusto e riprova senza { $variable }.

journal.cli.backup.restore.begun.backup.not.found = ripristino non riuscito: un ripristino precedente si è fermato a metà e il backup che stava copiando non si trova nell'archiviazione che hai inserito. se avevi inserito i dettagli di archiviazione la prima volta, inserisci gli stessi. altrimenti esegui `solstone journal recovery retry`. oppure avvia un nuovo diario e scegli il ripristino durante la configurazione iniziale.

journal.cli.backup.skipped.turning.off = il tuo backup si sta disattivando e viene eliminato, quindi questa operazione non è stata eseguita.

journal.cli.backup.destination.refused.setup.cut.short = una configurazione precedente lì è stata interrotta e non può essere completata. usa una cartella vuota nel tuo bucket. non è stato salvato nulla.

journal.cli.backup.enable.refused.auth.failed = la destinazione ha rifiutato le credenziali. non è stato attivato nulla.

journal.cli.backup.enable.refused.bucket.not.found = queste credenziali non aprono un bucket con quel nome. controlla il nome del bucket nel repository. non è stato attivato nulla.

journal.cli.backup.enable.refused.locked = il backup lì è occupato. riprova tra poco. non è stato attivato nulla.

journal.cli.backup.enable.refused.other = non è stato possibile aprire la destinazione. controlla repository e credenziali, poi riprova. non è stato attivato nulla.

journal.cli.backup.enable.refused.repository.key.refused = lì c'è già un backup che la tua chiave di ripristino non può aprire. scegli un'altra destinazione. non è stato attivato nulla.

journal.cli.backup.enable.refused.setup.cut.short = una configurazione precedente lì è stata interrotta e non può essere completata. usa una cartella vuota nel tuo bucket. non è stato attivato nulla.

journal.cli.backup.enable.refused.timeout = la destinazione non ha risposto in tempo. controlla repository e credenziali, poi riprova. non è stato attivato nulla.

journal.cli.backup.existing.enable = il backup è ancora disattivato. per usare quel backup, esegui { $command_enable } { $use_existing_backup_flag }.

journal.cli.backup.existing.lead = il tuo diario ha già un backup lì. se lo usi, le nuove copie vengono aggiunte a quelle già presenti. se un'altra copia del diario su un altro computer esegue il backup lì, entrambi condividono un solo backup: disattivarlo ed eliminarlo su uno lo elimina per entrambi.

journal.cli.backup.existing.switch = non è stato salvato nulla. per usare quel backup, esegui di nuovo con { $confirm_new_repository_flag } { $use_existing_backup_flag }.

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
    [one] non è stato possibile leggere { $count } file dal backup
    [many] non è stato possibile leggere { $count } di file dal backup
   *[other] non è stato possibile leggere { $count } file dal backup
}

journal.cli.backup.offload.restore.step.unreadable = esegui di nuovo lo stesso ripristino. se non riporta tutto indietro, chiedi aiuto. finché non è tornato tutto, lascia il backup com'è: non disattivarlo e non cambiare la destinazione. potrebbe contenere l'unica copia di ciò che non è tornato.

journal.cli.backup.paused = il backup è in pausa, quindi non è stato eseguito nulla. esegui `{ $resume }` per avviarlo di nuovo.

journal.cli.backup.prune.busy = è in corso un controllo del backup o un'altra pulizia, quindi questa non è stata eseguita. riprova più tardi.

journal.cli.backup.prune.damaged = un controllo ha trovato danni nel backup, quindi la pulizia è sospesa. chiedi aiuto per questo e fino ad allora lascia il backup com'è: non disattivarlo e non cambiare la destinazione.

journal.cli.backup.run.failure.not.turned.on.in.portal = Backup non riuscito: il backup cifrato non è attivo nel portale dei servizi.

journal.cli.backup.run.taken.over = Backup non riuscito: un'altra copia del diario ha preso in carico il backup cifrato, quindi qui è disattivato.

journal.cli.backup.step.check.storage = se il tuo spazio di archiviazione o le sue credenziali sono cambiati, scegli "cambia la destinazione" nel diario. per il resto, chiedi aiuto.

journal.cli.backup.step.find.storage = controlla che il bucket e la cartella siano ancora lì. se sono stati spostati, scegli "cambia la destinazione" nel diario. se non ci sono più, chiedi aiuto prima di configurarne uno nuovo.

journal.cli.backup.step.if.this.stays = se resta così, chiedi aiuto.

journal.cli.backup.step.link.again = se è una vecchia copia del diario, fermala e non collegarla. altrimenti apri backup nel diario e scegli "configura il backup" per ricollegarlo. se sol pbc non conserva più il vecchio backup, questo ne avvia uno nuovo. se il collegamento viene rifiutato di nuovo, chiedi aiuto.

journal.cli.backup.step.support = chiedi aiuto: { $support_link }

journal.cli.backup.step.try.by.hand = esegui `{ $command_run }` per riprovare. se succede di nuovo, chiedi aiuto.

journal.cli.backup.step.turn.on.in.portal.then.try = attivalo lì, poi scegli "fai il backup ora" nel diario. 30 giorni dopo l'interruzione del backup cifrato, sol pbc elimina il backup che conserva.

journal.cli.backup.teardown.question.command = per disattivare il backup ed eliminare anche tutto questo, esegui: { $command }

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] nuova esecuzione dell'archivio audio: { $run_id }
    [resume] esecuzione dell'archivio audio ripresa: { $run_id }
   *[unchanged] esecuzione dell'archivio audio, nulla da salvare: { $run_id }
}

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] non è stato possibile usare il file
    [unreadable] non è stato possibile leggere il file
    [unsupported] danneggiato, o di un tipo non supportato da questa importazione
    [changed] il file è cambiato dopo la prima lettura
    [bad_duration] la registrazione è vuota
    [unsettled_time] l'ora di inizio non è nota
    [nonexistent_local_time] ora di inizio saltata per cambio dell'ora
    [conflicting_evidence] le ore di inizio non coincidono
    [interval_conflict] si sovrappone a un'altra registrazione
    [held_by_existing_run] già presente in un'altra esecuzione
    [duplicate_member] stessa registrazione già presente in questa esecuzione
    [published_tile] c'è già qualcosa di salvato per quel momento
   *[other] altro motivo
}

journal.cli.importer.audio.archive.members.included = inclusa

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes } byte, { $duration } ms): { $state }

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] l'elemento del blocco persistente deve essere un file normale, ma è una directory: { $path }
    [symlink] l'elemento del blocco persistente deve essere un file normale, ma è un collegamento simbolico: { $path }
    [fifo] l'elemento del blocco persistente deve essere un file normale, ma è una pipe con nome: { $path }
    [socket] l'elemento del blocco persistente deve essere un file normale, ma è un socket: { $path }
    [reparse_point] l'elemento del blocco persistente deve essere un file normale, ma è un reparse point: { $path }
   *[other] l'elemento del blocco persistente non è un file normale: { $path }
}

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] l'elemento superiore del blocco persistente deve essere una directory, ma è un file normale: { $path }
    [symlink] l'elemento superiore del blocco persistente deve essere una directory, ma è un collegamento simbolico: { $path }
    [fifo] l'elemento superiore del blocco persistente deve essere una directory, ma è una pipe con nome: { $path }
    [socket] l'elemento superiore del blocco persistente deve essere una directory, ma è un socket: { $path }
    [reparse_point] l'elemento superiore del blocco persistente deve essere una directory, ma è un reparse point: { $path }
   *[other] l'elemento superiore del blocco persistente non è una directory: { $path }
}

journal.cli.transcribe.sound.helper.exit.code = l'ausiliario ced è terminato con codice { $code }: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = l'ausiliario ced è stato interrotto prima del completamento: { $stderr }

journal.cli.transcribe.sound.helper.timeout.seconds = l'ausiliario ced non è terminato entro { $seconds } secondi

journal.cli.transcribe.sound.probe.helper.exit.code = l'ausiliario di sonda ced è terminato con codice { $code }: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = l'ausiliario di sonda ced è stato interrotto prima del completamento: { $stderr }

journal.cli.backup.destination.refused.access = il tuo spazio di archiviazione ha rifiutato l'accesso. controlla il nome del bucket e che queste credenziali possano leggere, scrivere ed eliminare lì. non è stato salvato niente.

journal.cli.backup.destination.refused.backup.key.refused = il tuo spazio di archiviazione ha accettato queste credenziali, ma la chiave del tuo diario non ha potuto aprire il backup lì, quindi non è stato salvato niente. chiedi aiuto per questo.

journal.cli.backup.enable.refused.access = il tuo spazio di archiviazione ha rifiutato l'accesso. controlla il nome del bucket e che queste credenziali possano leggere, scrivere ed eliminare lì. non è stato attivato niente.

journal.cli.backup.offload.restore.reason.auth.failed = la chiave usata dal tuo diario non ha potuto aprire il backup

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = il backup cifrato non è attivo nel portale dei servizi, quindi il ripristino si è fermato

journal.cli.backup.prune.failure.not.turned.on.in.portal = Sfoltimento non riuscito: il backup cifrato non è attivo nel portale dei servizi.

journal.cli.backup.restore.failure.access = ripristino non riuscito: la destinazione ha rifiutato l'accesso con queste credenziali; { $counters }.

journal.cli.backup.restore.failure.auth.failed = ripristino non riuscito: la chiave di ripristino inserita non apre questo backup; { $counters }.

journal.cli.backup.restore.failure.bucket.not.found = ripristino non riuscito: queste credenziali non possono aprire il bucket indicato nel repository; { $counters }.

journal.cli.backup.restore.failure.credentials.refused = ripristino non riuscito: la destinazione ha rifiutato le credenziali; { $counters }.

journal.cli.backup.restore.failure.locked = ripristino non riuscito: il backup alla destinazione è occupato; { $counters }.

journal.cli.backup.restore.failure.repo.missing = ripristino non riuscito: non c'è nessun backup alla destinazione; { $counters }.

journal.cli.backup.restore.failure.timeout = ripristino non riuscito: è durato troppo e si è fermato; { $counters }.

journal.cli.backup.rotation.failure.backup.setup.changed = la configurazione del backup è cambiata prima che finisse la sostituzione della chiave di ripristino, quindi sostituire di nuovo la chiave non può completare l'operazione. esegui `{ $command_show }`, salva la nuova chiave e tieni anche quella vecchia. poi chiedi aiuto.

journal.cli.backup.rotation.failure.credentials.refused = Rotazione non riuscita: la destinazione ha rifiutato le credenziali.

journal.cli.backup.rotation.failure.journal.busy = un'altra modifica al tuo diario è ancora in corso. riprova tra poco.

journal.cli.backup.rotation.failure.not.turned.on.in.portal = Rotazione non riuscita: il backup cifrato non è attivo nel portale dei servizi.

journal.cli.backup.rotation.failure.pds.recovery.bound = la tua chiave di ripristino non si può sostituire perché il server di dati personali del tuo diario dipende da essa.

journal.cli.backup.rotation.failure.recovery.key.refused = la chiave di ripristino del tuo diario non apre questo backup, quindi non si può sostituire qui. chiedi aiuto per questo.

journal.cli.backup.rotation.keys.changing = la sostituzione della chiave di ripristino non è finita. esegui `{ $command_show }`, salva la nuova chiave e tieni anche quella vecchia. sostituisci di nuovo la chiave per finire con la stessa nuova chiave. se non funziona, chiedi aiuto.

journal.cli.backup.rotation.keys.replaced = esegui `{ $command_show }` e salva la chiave mostrata. è quella che apre il tuo backup ora.

journal.cli.backup.rotation.keys.unchanged = la tua chiave di ripristino non è stata sostituita. tieni quella che hai salvato.

journal.cli.backup.teardown.already.off = il backup è già disattivato, quindi non c'è niente da disattivare.

journal.cli.client.erase.backups.unavailable.here = errore: il tuo diario non può rimuovere elementi dai tuoi backup. passa { $skip_backups } per cancellare solo dal tuo diario.

journal.cli.importer.instagram.archived = post di Instagram archiviato
journal.cli.importer.instagram.chats = chat di Instagram lasciate fuori: { $value }
journal.cli.importer.instagram.comment = commento di Instagram
journal.cli.importer.instagram.left = altri file in questa esportazione non aperti: { $value }
journal.cli.importer.instagram.mediaonly = scegli lo ZIP con la tua attività di Instagram in formato JSON.
journal.cli.importer.instagram.newchats = chat di Instagram con messaggi da aggiungere: { $value }
journal.cli.importer.instagram.nothing = non sono stati trovati post, storie, reel, commenti o chat di Instagram. scegli uno ZIP con la tua attività di Instagram in formato JSON.
journal.cli.importer.instagram.omitted = parti di messaggi lasciate fuori, come reazioni o sticker: { $value }
journal.cli.importer.instagram.picturechoice = immagini dei tuoi post e delle tue storie
journal.cli.importer.instagram.picturesinchats = importa piccole copie da post, storie e chat che importi
journal.cli.importer.instagram.picturesonposts = importa piccole copie da post e storie
journal.cli.importer.instagram.post = post di Instagram
journal.cli.importer.instagram.reach = da quando importare le chat di Instagram
journal.cli.importer.instagram.reaction = mi piace di Instagram
journal.cli.importer.instagram.reel = reel di Instagram
journal.cli.importer.instagram.several = questo ZIP contiene più di un'esportazione di Instagram. scegli un'esportazione alla volta.
journal.cli.importer.instagram.small = includi i mi piace
journal.cli.importer.instagram.smallfound = mi piace lasciati fuori: { $value }
journal.cli.importer.instagram.story = storia di Instagram
journal.cli.importer.instagram.videos = video e audio lasciati fuori da post, storie e reel: { $value }
journal.cli.importer.telegram.actions = avvisi di Telegram, come l'ingresso di qualcuno in un gruppo, lasciati fuori: { $value }
journal.cli.importer.telegram.edits = quando lo stesso messaggio ha una formulazione diversa, il tuo diario conserva entrambe le versioni.
journal.cli.importer.telegram.extra = altri dettagli che il tuo diario non ha riconosciuto: { $value }
journal.cli.importer.telegram.format = in Telegram Desktop, esporta le tue chat in formato JSON. scegli result.json oppure comprimi in ZIP la cartella dell'esportazione e scegli lo ZIP per includere le immagini.
journal.cli.importer.telegram.limits = Telegram lascia fuori le chat segrete. alcuni gruppi e canali possono mostrare solo i tuoi messaggi.
journal.cli.importer.telegram.local = messaggi senza fuso orario, datati con il fuso orario del tuo diario: { $value }
journal.cli.importer.telegram.loose = per includere le immagini, comprimi in ZIP la cartella che contiene result.json e scegli lo ZIP.
journal.cli.importer.telegram.media = video, messaggi vocali, sticker e altri file lasciati fuori: { $value }
journal.cli.importer.telegram.missingowner = in questo file non c'è un mittente che tu possa scegliere per identificarti. prova a esportare le tue chat con le informazioni del tuo account.
journal.cli.importer.telegram.omitted = immagini lasciate fuori per scelta: { $value }
journal.cli.importer.telegram.oneside = gruppi e canali in cui il file mostra solo i tuoi messaggi: { $value }
journal.cli.importer.telegram.other = altre sezioni e altri file lasciati fuori: { $value }
journal.cli.importer.telegram.outside = messaggi fuori dalle date che stai importando: { $value }
journal.cli.importer.telegram.pictures = importa piccole copie delle immagini in queste chat
journal.cli.importer.telegram.reach = da quando importare le chat di Telegram
journal.cli.importer.telegram.reactions = messaggi le cui reazioni non compariranno nel testo: { $value }
journal.cli.importer.telegram.unread = chat o messaggi che il tuo diario non ha potuto leggere: { $value }
journal.cli.importer.telegram.unwritten = chat lasciate fuori perché non c'è nessun tuo messaggio in questo file né in un'importazione precedente: { $value }
journal.cli.importer.tiktok.activity = commenti e link da aggiungere: { $value }
journal.cli.importer.tiktok.chats = chat di TikTok lasciate fuori: { $value }
journal.cli.importer.tiktok.comment = il tuo commento
journal.cli.importer.tiktok.favorites = importa i link ai tuoi preferiti: { $value }
journal.cli.importer.tiktok.fields = campi che il tuo diario ha lasciato fuori: { $value }
journal.cli.importer.tiktok.files = altri file lasciati fuori, tra cui eventuali immagini e video: { $value }
journal.cli.importer.tiktok.json = scegli il file JSON di TikTok o lo ZIP che lo contiene. se hai file di testo, richiedi di nuovo i tuoi dati a TikTok e scegli JSON.
journal.cli.importer.tiktok.liked = video a cui hai messo mi piace
journal.cli.importer.tiktok.likes = importa i link ai video a cui hai messo mi piace: { $value }
journal.cli.importer.tiktok.newchats = chat di TikTok con messaggi da aggiungere: { $value }
journal.cli.importer.tiktok.outside = voci successive a oggi, lasciate fuori: { $value }
journal.cli.importer.tiktok.post = video che hai pubblicato
journal.cli.importer.tiktok.reach = da quando importare le chat di TikTok
journal.cli.importer.tiktok.saved = preferito
journal.cli.importer.tiktok.sections = sezioni che il tuo diario ha lasciato fuori: { $value }
journal.cli.importer.tiktok.several = questo ZIP contiene più di un'esportazione di TikTok. scegli un file JSON alla volta.
journal.cli.importer.tiktok.unreadable = voci che il tuo diario non ha potuto leggere: { $value }
journal.cli.importer.tiktok.watch = importa la tua cronologia delle visualizzazioni: { $value }
journal.cli.importer.tiktok.watched = video che hai guardato
journal.cli.importer.tiktok.zone = alcuni orari non hanno un fuso orario. il tuo diario li considera UTC, quindi alcune voci possono cadere in un giorno diverso.
journal.cli.importer.whatsapp.dates = come sono scritte le date in questa chat?
journal.cli.importer.whatsapp.held = hai già importato questa chat nel tuo diario? { $value }
journal.cli.importer.whatsapp.invalid = scegli una chat esportata da WhatsApp come file di testo o come ZIP con una sola chat.
journal.cli.importer.whatsapp.legacy = è la stessa chat che hai importato come testo? se sì, i messaggi corrispondenti resteranno dove sono, senza l'orario di invio originale.
journal.cli.importer.whatsapp.mixed = alcune date iniziano con il giorno, altre con il mese. scegli un ordine per tutte. i messaggi con date che non lo seguono verranno lasciati fuori.
journal.cli.importer.whatsapp.notices = avvisi della chat lasciati fuori: { $value }
journal.cli.importer.whatsapp.omitted = messaggi con contenuti multimediali mancanti dall'esportazione: { $value }
journal.cli.importer.whatsapp.partial = possono entrare solo i messaggi presenti in questo file. potrebbero mancare messaggi precedenti.
journal.cli.importer.whatsapp.photos = immagini incluse con questa chat: { $value }
journal.cli.importer.whatsapp.skipped = messaggi fuori dalle date che hai scelto o successivi a oggi: { $value }
journal.cli.importer.whatsapp.untimed = messaggi già nel tuo diario senza l'orario di invio originale: { $value }
journal.cli.importer.whatsapp.who = qual è il tuo nome in questa chat?
journal.cli.importer.whatsapp.zone = questo file non ha un fuso orario. il tuo diario userà { $value }.

journal.cli.setup.after.logout.keeps.running = il tuo diario continua a essere eseguito dopo che termini la sessione e si avvia con questo computer. per farlo, la configurazione iniziale ha attivato il lingering per il tuo account, quindi anche gli altri servizi in secondo piano restano in esecuzione, inclusa l'app di solstone. per disattivare il lingering: { $command }

journal.cli.setup.after.logout.stops = il tuo diario si ferma quando termini la sessione su questo computer e dopo un riavvio resta fermo finché non accedi. per lasciarlo in esecuzione: { $command }

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
        [one] conservato { $count } file di output che questa esecuzione non creerebbe di nuovo
        [many] conservati { $count } di file di output che questa esecuzione non creerebbe di nuovo
        *[other] conservati { $count } file di output che questa esecuzione non creerebbe di nuovo
    }

journal.cli.backup.step.guide = quando il backup non funziona: { $guide_link }

journal.cli.setup.clean.confirm.detail.clear.if.present = cancella se presente

journal.cli.setup.clean.confirm.detail.service.check = controlla e ferma un eventuale servizio in esecuzione

journal.cli.setup.clean.confirm.detail.service.linux = ferma e disabilita il servizio

journal.cli.setup.clean.confirm.detail.service.macos = scarica il servizio se è caricato e rimuove il suo file plist

journal.cli.setup.clean.confirm.detail.updates.off = disattiva gli aggiornamenti automatici

journal.cli.setup.clean.confirm.detail.windows.task = ferma ed elimina l'attività pianificata

journal.cli.setup.clean.confirm.header.none = { $command } non ha trovato elementi da rimuovere per questa installazione; tutto ciò che segue è già assente o contrassegnato [{ $keep_marker }].

journal.cli.setup.clean.confirm.header.remove = { $command } rimuoverà gli elementi contrassegnati [{ $remove_marker }] qui sotto e manterrà quelli contrassegnati [{ $keep_marker }].

journal.cli.setup.clean.confirm.label.agent.skill = skill dell'agente

journal.cli.setup.clean.confirm.label.config = configurazione

journal.cli.setup.clean.confirm.label.launcher = programma di avvio dei comandi

journal.cli.setup.clean.confirm.label.launcher.older = programma di avvio dei comandi meno recente

journal.cli.setup.clean.confirm.label.package.receipt = ricevuta di installazione del pacchetto

journal.cli.setup.clean.confirm.label.rclone.cache = cache di { $tool }

journal.cli.setup.clean.confirm.label.service = servizio in secondo piano

journal.cli.setup.clean.confirm.label.setup.backups = backup dei programmi di avvio della configurazione iniziale

journal.cli.setup.clean.confirm.label.setup.state = stato della configurazione iniziale del diario

journal.cli.setup.clean.confirm.label.skills.lock = blocco delle skill

journal.cli.setup.clean.confirm.label.skills.state = stato delle skill

journal.cli.setup.clean.confirm.label.update.service = servizio degli aggiornamenti automatici

journal.cli.setup.clean.confirm.label.update.timer = timer degli aggiornamenti automatici

journal.cli.setup.clean.confirm.label.windows.app.icon = icona dell'app del diario

journal.cli.setup.clean.confirm.label.windows.app.settings = impostazioni dell'app del diario

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = impostazioni temporanee dell'app del diario

journal.cli.setup.clean.confirm.label.windows.app.window = dati della finestra dell'app del diario

journal.cli.setup.clean.confirm.label.windows.resume.entry = voce di ripresa all'accesso

journal.cli.setup.clean.confirm.label.windows.resume.script = script di ripresa all'accesso

journal.cli.setup.clean.confirm.label.windows.task = attività pianificata

journal.cli.setup.clean.confirm.label.windows.task.xml = definizione dell'attività pianificata in secondo piano

journal.cli.setup.clean.confirm.label.windows.update.receipt = ricevuta di aggiornamento

journal.cli.setup.clean.confirm.marker.keep = mantieni

journal.cli.setup.clean.confirm.marker.remove = rimuovi

journal.cli.setup.clean.confirm.note.none = il tuo diario non viene toccato. se un passaggio non riesce, la pulizia si ferma e i passaggi successivi vengono saltati; se ogni passaggio riesce, questa installazione viene contrassegnata come disinstallata.

journal.cli.setup.clean.confirm.note.remove = il tuo diario non viene toccato. se un passaggio non riesce, la pulizia si ferma e i passaggi successivi vengono saltati.

journal.cli.setup.clean.confirm.reason.journal = parte del tuo diario

journal.cli.setup.clean.confirm.reason.launcher.other = non è il programma di avvio di questa installazione

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = saltato insieme al programma di avvio dei comandi

journal.cli.setup.clean.confirm.reason.mismatch = il controllo dell'installazione non corrisponde

journal.cli.setup.clean.confirm.reason.not.file = qui era previsto un file

journal.cli.setup.clean.confirm.reason.not.folder = non è una cartella normale

journal.cli.setup.clean.confirm.reason.other.install = un'altra installazione lo usa ancora

journal.cli.setup.clean.confirm.reason.other.install.unknown = non è stato possibile controllare le altre installazioni

journal.cli.setup.clean.confirm.reason.service.step.skipped = saltato insieme al servizio in secondo piano

journal.cli.setup.clean.confirm.reason.skill.modified = diversa dalla skill di questa installazione

journal.cli.setup.clean.confirm.reason.skill.other = non è la skill di questa installazione

journal.cli.setup.clean.confirm.reason.unverified = non è stato possibile verificare questo elemento; il passaggio potrebbe fallire

journal.cli.setup.clean.confirm.reason.worktree = saltato in un git worktree

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.target.windows.task = attività pianificata di Windows

journal.cli.backup.offload.restore.storage.elsewhere = il tuo diario ha eseguito il backup di alcune registrazioni di { $dates } in uno spazio di archiviazione precedente. conserva quello spazio di archiviazione. se puoi tornarci, puoi provare a ripristinare lì quelle registrazioni.

journal.cli.backup.offload.restore.storage.skipped = alcune registrazioni di cui il tuo diario ha eseguito il backup in uno spazio di archiviazione precedente non sono tornate.

journal.cli.backup.offload.restore.storage.unknown = il tuo diario non sa quale backup contenga alcune registrazioni di { $dates }. conserva ogni spazio di archiviazione di backup precedente finché non lo sai.

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
    [one] il tuo diario ha eseguito il backup di alcune registrazioni di { $days } giorno in uno spazio di archiviazione precedente. conserva quello spazio di archiviazione. se puoi tornarci, puoi provare a ripristinare lì quelle registrazioni.
    [many] il tuo diario ha eseguito il backup di alcune registrazioni di { $days } di giorni diversi in uno spazio di archiviazione precedente. conserva quello spazio di archiviazione. se puoi tornarci, puoi provare a ripristinare lì quelle registrazioni.
   *[other] il tuo diario ha eseguito il backup di alcune registrazioni di { $days } giorni diversi in uno spazio di archiviazione precedente. conserva quello spazio di archiviazione. se puoi tornarci, puoi provare a ripristinare lì quelle registrazioni.
}

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
    [one] il tuo diario non sa quale backup contenga alcune registrazioni di { $days } giorno. conserva ogni spazio di archiviazione di backup precedente finché non lo sai.
    [many] il tuo diario non sa quale backup contenga alcune registrazioni di { $days } di giorni diversi. conserva ogni spazio di archiviazione di backup precedente finché non lo sai.
   *[other] il tuo diario non sa quale backup contenga alcune registrazioni di { $days } giorni diversi. conserva ogni spazio di archiviazione di backup precedente finché non lo sai.
}

journal.cli.setup.narrate.step.warning = solstone journal setup: avviso per { $name }: { $message }

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
    [one] conservata { $count } trascrizione che non può ancora essere trascritta di nuovo. le impostazioni di trascrizione mostrano cosa sta aspettando. esegui di nuovo questo comando quando sarà pronta
    [many] conservate { $count } di trascrizioni che non possono ancora essere trascritte di nuovo. le impostazioni di trascrizione mostrano cosa stanno aspettando. esegui di nuovo questo comando quando saranno pronte
   *[other] conservate { $count } trascrizioni che non possono ancora essere trascritte di nuovo. le impostazioni di trascrizione mostrano cosa stanno aspettando. esegui di nuovo questo comando quando saranno pronte
}

journal.cli.backup.destination.concurrent = il backup è stato attivato durante il controllo, quindi questa destinazione non è stata salvata. { $error }

journal.cli.backup.destination.saved.unchecked = la tua destinazione del backup è stata salvata, ma il tuo diario non ha potuto controllarla. { $error }

journal.cli.importer.body.apple.space.estimate = questa importazione potrebbe richiedere circa { $need } liberi. il disco ha { $free } liberi. l'importazione verrà comunque eseguita.

journal.cli.signin.store.locked = il portachiavi sul computer che esegue il tuo diario è bloccato. sbloccalo e riprova.

journal.cli.signin.store.unavailable = il tuo diario ora non riesce ad aprire l'archivio delle chiavi sul computer che lo esegue. riprova tra un momento.

journal.cli.think.plan.muted = salta { $name } per le faccette silenziate: { $facets }

journal.cli.think.plan.no.active = salta { $name } perché nessuna faccetta è attiva

journal.cli.transcribe.parakeet.not.installed = i file del parlato di Parakeet non sono su questo computer. scaricali con { $command }, poi esegui di nuovo questo comando.

journal.cli.setup.clean.confirm.label.recognition.files = file di riconoscimento vocale e del testo

journal.cli.setup.clean.reason.journal.running = il tuo diario è ancora in esecuzione. esci dall'app del diario, oppure ferma il tuo diario se lo hai avviato in un terminale, poi esegui di nuovo questo comando
