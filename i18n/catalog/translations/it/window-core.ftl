journal.setup.cancel.admission = ammissione del programma di installazione non disponibile

journal.setup.cancel.attempt = tentativo del programma di installazione non disponibile

journal.setup.cancel.busy = il programma di installazione detiene ancora il lease

journal.setup.cancel.changed = tentativo di installazione cambiato

journal.setup.cancel.failed = non è stato possibile annullare

journal.setup.cancel.identity = identità del programma di installazione non disponibile

journal.setup.cancel.owner = titolare del programma di installazione non disponibile

journal.setup.cleanup.legacy.log = pulizia dell'alias di registro obsoleto non riuscita: { $error }

journal.setup.cleanup.retired.support = pulizia dello stato del portale di supporto dismesso non riuscita: { $error }

journal.setup.doctor.blocked = controllo bloccante di doctor non superato

journal.setup.doctor.failed.status = doctor completato con stato { $status }

journal.setup.doctor.incomplete = il flusso JSONL di doctor è terminato senza { $event }

journal.setup.doctor.silent = doctor non ha segnalato progressi per { $seconds } s

journal.setup.doctor.timeout = doctor ha superato il limite di { $seconds } s

journal.setup.doctor.unreadable = analisi JSON di doctor non riuscita

journal.setup.downloads.cancel = annulla

journal.setup.downloads.cancelled = annullato

journal.setup.downloads.complete = pronto

journal.setup.downloads.error = non è stato possibile scaricare. riprova.

journal.setup.downloads.idle = non avviato

journal.setup.downloads.progress = download in corso…

journal.setup.downloads.retry = riprova

journal.setup.downloads.speech = riconoscimento vocale

journal.setup.downloads.thinking = ragionamento in locale

journal.setup.drive.unsupported = il tuo diario non può funzionare su questo disco perché il disco non può salvare i file come serve al tuo diario. usa un disco formattato per mac per il tuo diario.

journal.setup.fits.app = funziona su ogni dispositivo che scegli e prende ciò che condividi con lei. tutto va nel tuo diario.

journal.setup.fits.app.term = l'app di { $platform_name }

journal.setup.fits.journal.computer = vive sul computer del tuo diario e conserva tutto quello che entra nel diario.

journal.setup.fits.journal.phone = vive su questo telefono e tiene tutto ciò che entra nel tuo diario.

journal.setup.fits.thinking = aiuta il tuo diario a dare un senso a ciò che tiene. scegli sotto dove avviene, o più tardi.

journal.setup.fits.thinking.term = ragionamento

journal.setup.fits.title = come si incastra tutto

journal.setup.folder.change = cambia cartella

journal.setup.folder.continue = continua

journal.setup.folder.help = dove viene conservato il diario sul suo computer.

journal.setup.folder.title = cartella del diario

journal.setup.footer.computer = il tuo diario è conservato sul suo computer. il ragionamento usa l'opzione che scegli.

journal.setup.footer.phone = il tuo diario è conservato su questo telefono. il ragionamento usa l'opzione che scegli.

journal.setup.heading = il tuo diario

journal.setup.help.text = qualcosa non va, o hai una domanda?

journal.setup.identity.ca.invalid = CA locale non valida: { $detail }

journal.setup.identity.ca.randomness.unavailable = CSPRNG di sistema non disponibile

journal.setup.identity.foreign = non è stato possibile verificare questa installazione.{ $paragraph }dettagli: { $error }{ $paragraph }gli strumenti da riga di comando o il supporto in secondo piano su questo computer sono stati configurati da un'installazione diversa di { $platform }, quindi non è stato cambiato niente.

journal.setup.identity.invalid = stato del link locale non valido: { $detail }

journal.setup.identity.io.error = { $path }: { $error }

journal.setup.identity.locations = non è stato possibile verificare questa installazione.{ $paragraph }dettagli: { $error }{ $paragraph }le posizioni di ripristino della configurazione iniziale non sono disponibili: { $location_error }

journal.setup.identity.lock.timeout = non è stato possibile acquisire il blocco per { $path } entro { $seconds } s

journal.setup.identity.mark.asset.invalid = risorsa della marca non valida: { $detail }

journal.setup.identity.mark.jid.invalid = ID del diario non valido: { $detail }

journal.setup.identity.no.candidate = non esiste una candidata preparata per l'identità del link

journal.setup.identity.program.folder = Reinstallare o disinstallare rimuove questa cartella del programma. Scegli una posizione del diario al di fuori di essa. Se il tuo diario è già lì, esci dall'app del diario. Se la configurazione iniziale è completata, esegui `solstone journal service stop`, poi `solstone journal service uninstall` e attendi che riesca. Sposta l'intera cartella del diario fuori dalla cartella del programma prima di reinstallare o disinstallare, poi seleziona la nuova posizione con `solstone journal setup --accept-existing-journal --journal "D:\journal"`, sostituendo D:\journal con la nuova posizione.

journal.setup.identity.recover = non è stato possibile verificare questa installazione.{ $paragraph }dettagli: { $error }{ $paragraph }per il ripristino, ferma il servizio, rimuovi gli artefatti della configurazione iniziale di questa installazione ed esegui di nuovo `{ $setup }`:{ $stop_service }{ $steps }{ $paragraph }il tuo diario stesso non è stato toccato. nessuno di questi tiene i tuoi ricordi.

journal.setup.identity.spki.invalid = SPKI del diario non valido: { $detail }

journal.setup.identity.state.ca.bundle.is.not.a.directory = stato del link locale non valido: il bundle CA non è una directory

journal.setup.identity.state.candidate.ca.is.not.a.directory = stato del link locale non valido: la CA candidata non è una directory

journal.setup.identity.state.candidate.cert.pem = stato del link locale non valido: { $candidate_cert }: { $error }

journal.setup.identity.state.candidate.directory = stato del link locale non valido: directory candidata: { $error }

journal.setup.identity.state.candidate.private.pem = stato del link locale non valido: { $candidate_key }: { $error }

journal.setup.identity.state.cert.pem = stato del link locale non valido: { $cert_file }: { $error }

journal.setup.identity.state.identity.directory = stato del link locale non valido: directory dell'identità: { $error }

journal.setup.identity.state.private.pem = stato del link locale non valido: { $key_file }: { $error }

journal.setup.identity.state.state.instance.id.does.not.match.the.ca.public.key = stato del link locale non valido: lo stato { $identity_key } non corrisponde alla chiave pubblica della CA

journal.setup.identity.state.state.json = stato del link locale non valido: { $state_file }: { $error }

journal.setup.identity.state.state.json.instance.id.is.missing = stato del link locale non valido: manca { $identity_key } in { $state_file }

journal.setup.identity.state.state.json.locked.at.is.missing = stato del link locale non valido: manca { $locked_key } in { $state_file }

journal.setup.identity.state.state.json.must.be.an.object = stato del link locale non valido: { $state_file } deve essere un oggetto

journal.setup.identity.uncertain = non è stato possibile verificare questa installazione.{ $paragraph }dettagli: { $error }{ $paragraph }la configurazione iniziale non è riuscita a stabilire a quale installazione appartengono gli strumenti da riga di comando o il supporto in secondo piano. lasciali al loro posto e includi questi dettagli in una richiesta di supporto.

journal.setup.identity.windows = non è stato possibile verificare questa installazione.{ $paragraph }dettagli: { $error }{ $paragraph }per il ripristino, esegui prima `{ $uninstall }`. se non riesce, fermati qui e includi questi dettagli in una richiesta di supporto. se riesce, esegui questi comandi in { $shell }, poi esegui di nuovo `{ $setup }`:{ $commands }{ $paragraph }il tuo diario stesso non è stato toccato. nessuno di questi tiene i tuoi ricordi.

journal.setup.installer.cleanup.failed = pulizia dell'ammissione del programma di installazione non riuscita: { $error }

journal.setup.installer.control.timed.out = tempo scaduto per il controllo del programma di installazione

journal.setup.installer.control.unavailable = controllo del programma di installazione non disponibile

journal.setup.installer.directory.unavailable = directory del programma di installazione non disponibile

journal.setup.installer.exited = il programma di installazione è terminato prima dell'ammissione ({ $code })

journal.setup.installer.identity.unavailable = identità del programma di installazione non disponibile

journal.setup.installer.job.authority = controllo dell'oggetto Job del programma di installazione non disponibile

journal.setup.installer.job.cleanup = pulizia dell'oggetto Job del programma di installazione non riuscita: { $error }

journal.setup.installer.lease.busy = il lease del programma di installazione è ancora in uso

journal.setup.installer.process.identity.invalid = identità del processo del programma di installazione non valida

journal.setup.installer.process.identity.unavailable = identità del processo del programma di installazione non disponibile

journal.setup.installer.process.observation.unavailable = osservazione del processo del programma di installazione non disponibile

journal.setup.installer.registry.unavailable = registro del programma di installazione non disponibile

journal.setup.installer.still.running = il programma di installazione è ancora in esecuzione

journal.setup.installer.stopped = il programma di installazione è stato fermato

journal.setup.installer.timed.out = tempo scaduto per l'ammissione del programma di installazione

journal.setup.installer.tree.not.reaped = pulizia dell'albero dei processi non completata: { $reason }; processi rimasti={ $survivors }

journal.setup.journal.aborted = configurazione iniziale interrotta

journal.setup.journal.existing = { $setup }: impossibile procedere in modalità non interattiva - { $path } contiene già dati del diario.{ $line }La configurazione iniziale non acquisisce automaticamente un diario esistente.{ $paragraph }Riprova con uno di questi comandi:{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }Per usare la modalità interattiva:{ $indent }{ $verb }{ $paragraph }Esegui { $explain } per l'elenco completo dei passaggi.

journal.setup.journal.existing.installer = { $setup }: impossibile procedere in modalità non interattiva - { $path } contiene già dati del diario.{ $line }La configurazione iniziale non acquisisce automaticamente un diario esistente.{ $paragraph }Riprova con uno di questi comandi:{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }Per usare la modalità interattiva:{ $indent }{ $verb }{ $paragraph }Poi esegui di nuovo lo stesso comando { $installer } per completare l'installazione.{ $paragraph }Esegui { $explain } per l'elenco completo dei passaggi.

journal.setup.journal.path.file = attesa una directory in { $path }; ottenuto un file regolare. Esegui di nuovo con { $option }.

journal.setup.login.help = si avvia in automatico dopo che accedi al computer del tuo diario.

journal.setup.login.label = avvia il tuo diario quando accedi

journal.setup.mark.error = non è stato possibile caricare la marca del tuo diario. riprova.

journal.setup.mark.help = una marca unica per il tuo diario. un telefono o un altro computer che abbini la mostra anche, così puoi controllarla.

journal.setup.mark.permanence = se continui, questa sarà per sempre la marca del tuo diario.

journal.setup.mark.title = la marca del tuo diario

journal.setup.mark.try.another = prova un'altra

journal.setup.name.error.invalid = inserisci il tuo nome come testo semplice.

journal.setup.name.error.path = inserisci un nome, non il percorso di un file.

journal.setup.name.error.placeholder = inserisci un nome con cui ti fai chiamare, non un'etichetta generica. il tuo diario lo usa per distinguerti dagli altri.

journal.setup.name.error.required = inserisci il nome che vuoi far usare al tuo diario.

journal.setup.name.help = il tuo diario lo usa nei riepiloghi e nelle trascrizioni, e per capire quale voce è la tua. puoi cambiarlo in qualsiasi momento nelle impostazioni.

journal.setup.name.label = il tuo nome

journal.setup.name.placeholder = nome, o come ti fai chiamare

journal.setup.refusal.action.is.required = un'azione è richiesta

journal.setup.refusal.attempt.id.is.required = { $attempt_id_value } è richiesto

journal.setup.refusal.bad.request = Richiesta non valida

journal.setup.refusal.choice.is.required = la scelta è richiesta

journal.setup.refusal.choose.local.thinking.before.starting.its.download = scegli il ragionamento in locale prima di scaricarlo

journal.setup.refusal.choose.thinking.before.finishing.setup = scegli il ragionamento prima di finire la configurazione iniziale

journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model = cancella prima il tuo endpoint per eseguire il modello locale incluso.

journal.setup.refusal.conflict = Conflitto

journal.setup.refusal.forbidden = Vietato

journal.setup.refusal.identity.proposal.conflict = conflitto nella proposta di identità

journal.setup.refusal.internal.server.error = Errore interno del server

journal.setup.refusal.invalid.timezone = fuso orario non valido

journal.setup.refusal.journal.id.already.locked = id del diario già bloccato

journal.setup.refusal.journal.id.must.be.locked.before.setup.can.finish = l'id del diario deve essere bloccato prima di finire la configurazione iniziale

journal.setup.refusal.lane.must.be.one.of.byo.confidential.local = lane deve essere uno di: { $byo_value }, confidential, local

journal.setup.refusal.local.thinking.is.not.available.on.your.journal.s.computer = il ragionamento in locale non è disponibile sul computer del tuo diario

journal.setup.refusal.malformed.json.request = richiesta json malformata

journal.setup.refusal.malformed.lock.request = richiesta di blocco malformata

journal.setup.refusal.not.found = non trovato

journal.setup.refusal.owner.identity.failed = non è stato possibile salvare il tuo profilo nel diario

journal.setup.refusal.proposal.id.is.required = { $proposal_id_value } è richiesto

journal.setup.refusal.retention.days.must.be.a.positive.integer = retention_days deve essere un intero positivo

journal.setup.refusal.retry.continues.the.same.backup.restore = il nuovo tentativo prosegue lo stesso ripristino del backup.

journal.setup.refusal.service.unavailable = Servizio non disponibile

journal.setup.refusal.settings.lock.unavailable = blocco delle impostazioni non disponibile

journal.setup.refusal.settings.read.failed = non è stato possibile leggere le impostazioni

journal.setup.refusal.settings.write.failed = non è stato possibile scrivere le impostazioni

journal.setup.refusal.setup.routes.require.a.localhost.connection = i percorsi di configurazione iniziale richiedono localhost

journal.setup.refusal.setup.target.use.was.refused = l'uso della destinazione della configurazione iniziale è stato rifiutato

journal.setup.refusal.speech.recognition.needs.repair = il riconoscimento vocale va riparato

journal.setup.refusal.the.restore.didn.t.complete = il ripristino non si è completato

journal.setup.refusal.thinking.choice.is.required.before.setup.can.finish = scegli il ragionamento prima di finire la configurazione iniziale

journal.setup.refusal.thinking.download.could.not.start = non è stato possibile avviare il download del ragionamento

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.finish.setup = questo diario è ancora in ripristino e non è pronto a finire la configurazione iniziale.

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.use = questo diario è ancora in ripristino e non è pronto per l'uso.

journal.setup.refusal.this.journal.isn.t.ready.to.use = questo diario non è pronto per l'uso.

journal.setup.refusal.unknown.action = azione sconosciuta

journal.setup.refusal.unknown.thinking.choice = scelta di ragionamento sconosciuta

journal.setup.refusal.whole.journal.restore.is.pending = il ripristino dell'intero diario è in sospeso

journal.setup.refusal.your.journal.s.identity.couldn.t.be.set.up = non è stato possibile configurare l'identità del tuo diario.

journal.setup.refusal.your.journal.settings.could.not.be.read = non è stato possibile leggere le impostazioni del tuo diario

journal.setup.refusal.your.thinking.choice.changed.review.it.before.trying.again = la tua scelta di ragionamento è cambiata; rivedila prima di riprovare

journal.setup.refusal.your.thinking.settings.changed.open.thinking.to.choose.what.to.use = le impostazioni del ragionamento sono cambiate. apri ragionamento per scegliere cosa usare

journal.setup.service.failed = avvio del servizio non riuscito (codice di uscita { $status })

journal.setup.speech.cannot.start = installazione del riconoscimento vocale non avviata

journal.setup.speech.check.progress = tra poco controlla l'avanzamento del riconoscimento vocale.

journal.setup.speech.retry.unavailable = non puoi riprovare il riconoscimento vocale.

journal.setup.speech.starting = installazione del riconoscimento vocale in avvio

journal.setup.speech.unavailable = nuovo tentativo non disponibile

journal.setup.step.exit = il passaggio { $step } è terminato con codice { $status }

journal.setup.step.failed = passaggio non riuscito

journal.setup.step.timeout = il passaggio { $step } ha superato il limite di { $seconds } s

journal.setup.step.warning = avviso del passaggio

journal.setup.thinking.change = cambia

journal.setup.thinking.check.unknown = non è stato possibile controllare la configurazione locale.

journal.setup.thinking.choose.later = scegli il ragionamento quando te la senti. il tuo diario conserva tutto fino ad allora.

journal.setup.thinking.default.line = sul computer del tuo diario · { $size }

journal.setup.thinking.later = decidi più tardi

journal.setup.thinking.size.unknown = dimensione dello scaricamento non disponibile

journal.setup.welcome.body = l'app di { $platform_name } prende ciò che condividi con lei, e tutto va nel tuo diario.

journal.setup.welcome.title = ti diamo il benvenuto in { $platform_name }.

journal.setup.wrapper.legacy = il servizio si avvia ancora tramite { $path }

journal.setup.wrapper.legacy.retry = dopo l'avvio del servizio tramite { $path }, la configurazione iniziale rimuove il wrapper.

journal.setup.wrapper.provision = non è stato possibile predisporre il wrapper di { $command } in { $path } ({ $kind }: { $error })

journal.setup.wrapper.provision.remedy = correggi i permessi su ~/.local/bin ed esegui di nuovo `solstone journal setup`, oppure invoca solstone direttamente dall'ambiente di esecuzione

journal.setup.wrapper.retire.failed = non è stato possibile rimuovere gli strumenti da riga di comando della versione precedente: { $error }

journal.setup.wrapper.retry = la configurazione iniziale riprova alla prossima esecuzione.

journal.window.access.notice.removed.body = non ha più accesso.

journal.window.access.notice.still.body = ha ancora accesso.

journal.window.body.accessible.name.body.views = viste del corpo

journal.window.body.accessible.name.close = chiudi

journal.window.body.accessible.name.days.your.journal.holds.body.data = giorni in cui il tuo diario tiene dati del corpo

journal.window.body.accessible.name.empty.day = giorno vuoto

journal.window.body.button.label.delete = elimina

journal.window.body.count.day = { $quantity ->
    [one] { $count } giorno
    [many] { $count } di giorni
   *[other] { $count } giorni
}

journal.window.body.count.entry = { $quantity ->
    [one] { $count } elemento
    [many] { $count } di elementi
   *[other] { $count } elementi
}

journal.window.body.count.interval = { $quantity ->
    [one] { $count } intervallo
    [many] { $count } di intervalli
   *[other] { $count } intervalli
}

journal.window.body.count.reading = { $quantity ->
    [one] { $count } misurazione
    [many] { $count } di misurazioni
   *[other] { $count } misurazioni
}

journal.window.body.date.clock.afternoon = { $hour }:{ $minute } PM

journal.window.body.date.clock.morning = { $hour }:{ $minute } AM

journal.window.body.date.clock.range = { $first_clock }–{ $last_clock }

journal.window.body.date.full = {$day}{ $slot1 }{$month}{ $slot2 }{$year}

journal.window.body.date.month.year = {$month}{ $slot1 }{$year}

journal.window.body.date.time.before = {$date},{ $slot1 }{$time}

journal.window.body.date.with.clock = {$day}{ $slot1 }{$month}{ $slot2 }{$year},{ $slot3 }{$time}

journal.window.body.day.invalid = non è stato possibile usare quel giorno.

journal.window.body.day.invalid.detail = Giorno non valido

journal.window.body.day.nearby.with.data = giorni vicini con dati: { $nearby_days }

journal.window.body.document.dated = per questa data: { $name } { $value }

journal.window.body.document.dated.list = { $quantity ->
    [one] documento giornaliero di { $source } per questa data: { $leading } e { $last }
    [many] documenti giornalieri di { $source } per questa data: { $leading } e { $last }
   *[other] documenti giornalieri di { $source } per questa data: { $leading } e { $last }
}

journal.window.body.document.dated.one = { $quantity ->
    [one] documento giornaliero di { $source } per questa data: { $last }
    [many] documenti giornalieri di { $source } per questa data: { $last }
   *[other] documenti giornalieri di { $source } per questa data: { $last }
}

journal.window.body.document.experience.continuing.generic = esperienza che continua: { $name }, { $start } a { $end }

journal.window.body.document.experience.continuing.generic.recorder = esperienza che continua: { $name }, { $start } a { $end } ({ $recorder })

journal.window.body.document.experience.continuing.named = { $kind } che continua: { $name }, { $start } a { $end }

journal.window.body.document.experience.continuing.named.recorder = { $kind } che continua: { $name }, { $start } a { $end } ({ $recorder })

journal.window.body.document.experience.generic = esperienza: { $name }, { $start } a { $end }

journal.window.body.document.experience.generic.recorder = esperienza: { $name }, { $start } a { $end } ({ $recorder })

journal.window.body.document.experience.generic.recorder.words = esperienza: { $name }, { $start } a { $end } ({ $recorder }): { $words }

journal.window.body.document.experience.generic.words = esperienza: { $name }, { $start } a { $end }: { $words }

journal.window.body.document.experience.named = { $kind }: { $name }, { $start } a { $end }

journal.window.body.document.experience.named.recorder = { $kind }: { $name }, { $start } a { $end } ({ $recorder })

journal.window.body.document.experience.named.recorder.words = { $kind }: { $name }, { $start } a { $end } ({ $recorder }): { $words }

journal.window.body.document.experience.named.words = { $kind }: { $name }, { $start } a { $end }: { $words }

journal.window.body.document.heading = corpo di { $weekday } { $day } { $month } { $year }

journal.window.body.document.heading.raw = corpo del { $day }

journal.window.body.document.tally.count.plain.at = { $quantity ->
    [one] { $name }: { $count } intervallo, { $start }
    [many] { $name }: { $count } di intervalli, { $start }
   *[other] { $name }: { $count } intervalli, { $start }
}

journal.window.body.document.tally.count.plain.count = { $quantity ->
    [one] { $name }: { $count } intervallo
    [many] { $name }: { $count } di intervalli
   *[other] { $name }: { $count } intervalli
}

journal.window.body.document.tally.count.plain.range = { $quantity ->
    [one] { $name }: { $count } intervallo, dalle { $start } alle { $end }
    [many] { $name }: { $count } di intervalli, dalle { $start } alle { $end }
   *[other] { $name }: { $count } intervalli, dalle { $start } alle { $end }
}

journal.window.body.document.tally.count.recorder.at = { $quantity ->
    [one] { $name }: { $count } intervallo, { $start } ({ $recorder })
    [many] { $name }: { $count } di intervalli, { $start } ({ $recorder })
   *[other] { $name }: { $count } intervalli, { $start } ({ $recorder })
}

journal.window.body.document.tally.count.recorder.count = { $quantity ->
    [one] { $name }: { $count } intervallo ({ $recorder })
    [many] { $name }: { $count } di intervalli ({ $recorder })
   *[other] { $name }: { $count } intervalli ({ $recorder })
}

journal.window.body.document.tally.count.recorder.range = { $quantity ->
    [one] { $name }: { $count } intervallo, dalle { $start } alle { $end } ({ $recorder })
    [many] { $name }: { $count } di intervalli, dalle { $start } alle { $end } ({ $recorder })
   *[other] { $name }: { $count } intervalli, dalle { $start } alle { $end } ({ $recorder })
}

journal.window.body.document.tally.logged.owner.at = { $quantity ->
    [one] { $name }: { $count } elemento, { $start } (inserito da chi possiede il diario)
    [many] { $name }: { $count } di elementi, { $start } (inserito da chi possiede il diario)
   *[other] { $name }: { $count } elementi, { $start } (inserito da chi possiede il diario)
}

journal.window.body.document.tally.logged.owner.count = { $quantity ->
    [one] { $name }: { $count } elemento (inserito da chi possiede il diario)
    [many] { $name }: { $count } di elementi (inserito da chi possiede il diario)
   *[other] { $name }: { $count } elementi (inserito da chi possiede il diario)
}

journal.window.body.document.tally.logged.owner.range = { $quantity ->
    [one] { $name }: { $count } elemento, dalle { $start } alle { $end } (inserito da chi possiede il diario)
    [many] { $name }: { $count } di elementi, dalle { $start } alle { $end } (inserito da chi possiede il diario)
   *[other] { $name }: { $count } elementi, dalle { $start } alle { $end } (inserito da chi possiede il diario)
}

journal.window.body.document.tally.logged.owner.recorder.at = { $quantity ->
    [one] { $name }: { $count } elemento, { $start } (inserito in { $recorder } da chi possiede il diario)
    [many] { $name }: { $count } di elementi, { $start } (inserito in { $recorder } da chi possiede il diario)
   *[other] { $name }: { $count } elementi, { $start } (inserito in { $recorder } da chi possiede il diario)
}

journal.window.body.document.tally.logged.owner.recorder.count = { $quantity ->
    [one] { $name }: { $count } elemento (inserito in { $recorder } da chi possiede il diario)
    [many] { $name }: { $count } di elementi (inserito in { $recorder } da chi possiede il diario)
   *[other] { $name }: { $count } elementi (inserito in { $recorder } da chi possiede il diario)
}

journal.window.body.document.tally.logged.owner.recorder.range = { $quantity ->
    [one] { $name }: { $count } elemento, dalle { $start } alle { $end } (inserito in { $recorder } da chi possiede il diario)
    [many] { $name }: { $count } di elementi, dalle { $start } alle { $end } (inserito in { $recorder } da chi possiede il diario)
   *[other] { $name }: { $count } elementi, dalle { $start } alle { $end } (inserito in { $recorder } da chi possiede il diario)
}

journal.window.body.document.tally.logged.plain.at = { $quantity ->
    [one] { $name }: { $count } elemento, { $start }
    [many] { $name }: { $count } di elementi, { $start }
   *[other] { $name }: { $count } elementi, { $start }
}

journal.window.body.document.tally.logged.plain.count = { $quantity ->
    [one] { $name }: { $count } elemento
    [many] { $name }: { $count } di elementi
   *[other] { $name }: { $count } elementi
}

journal.window.body.document.tally.logged.plain.range = { $quantity ->
    [one] { $name }: { $count } elemento, dalle { $start } alle { $end }
    [many] { $name }: { $count } di elementi, dalle { $start } alle { $end }
   *[other] { $name }: { $count } elementi, dalle { $start } alle { $end }
}

journal.window.body.document.tally.logged.recorder.at = { $quantity ->
    [one] { $name }: { $count } elemento, { $start } (registrato da { $recorder })
    [many] { $name }: { $count } di elementi, { $start } (registrato da { $recorder })
   *[other] { $name }: { $count } elementi, { $start } (registrato da { $recorder })
}

journal.window.body.document.tally.logged.recorder.count = { $quantity ->
    [one] { $name }: { $count } elemento (registrato da { $recorder })
    [many] { $name }: { $count } di elementi (registrato da { $recorder })
   *[other] { $name }: { $count } elementi (registrato da { $recorder })
}

journal.window.body.document.tally.logged.recorder.range = { $quantity ->
    [one] { $name }: { $count } elemento, dalle { $start } alle { $end } (registrato da { $recorder })
    [many] { $name }: { $count } di elementi, dalle { $start } alle { $end } (registrato da { $recorder })
   *[other] { $name }: { $count } elementi, dalle { $start } alle { $end } (registrato da { $recorder })
}

journal.window.body.document.tally.reading.plain.at = { $quantity ->
    [one] { $name }: { $count } misurazione, { $start }
    [many] { $name }: { $count } di misurazioni, { $start }
   *[other] { $name }: { $count } misurazioni, { $start }
}

journal.window.body.document.tally.reading.plain.count = { $quantity ->
    [one] { $name }: { $count } misurazione
    [many] { $name }: { $count } di misurazioni
   *[other] { $name }: { $count } misurazioni
}

journal.window.body.document.tally.reading.plain.range = { $quantity ->
    [one] { $name }: { $count } misurazione, dalle { $start } alle { $end }
    [many] { $name }: { $count } di misurazioni, dalle { $start } alle { $end }
   *[other] { $name }: { $count } misurazioni, dalle { $start } alle { $end }
}

journal.window.body.document.tally.reading.recorder.at = { $quantity ->
    [one] { $name }: { $count } misurazione, { $start } ({ $recorder })
    [many] { $name }: { $count } di misurazioni, { $start } ({ $recorder })
   *[other] { $name }: { $count } misurazioni, { $start } ({ $recorder })
}

journal.window.body.document.tally.reading.recorder.count = { $quantity ->
    [one] { $name }: { $count } misurazione ({ $recorder })
    [many] { $name }: { $count } di misurazioni ({ $recorder })
   *[other] { $name }: { $count } misurazioni ({ $recorder })
}

journal.window.body.document.tally.reading.recorder.range = { $quantity ->
    [one] { $name }: { $count } misurazione, dalle { $start } alle { $end } ({ $recorder })
    [many] { $name }: { $count } di misurazioni, dalle { $start } alle { $end } ({ $recorder })
   *[other] { $name }: { $count } misurazioni, dalle { $start } alle { $end } ({ $recorder })
}

journal.window.body.document.tally.stage.plain.at = { $quantity ->
    [one] fase del sonno { $name }: { $count } intervallo, { $start }
    [many] fase del sonno { $name }: { $count } di intervalli, { $start }
   *[other] fase del sonno { $name }: { $count } intervalli, { $start }
}

journal.window.body.document.tally.stage.plain.count = { $quantity ->
    [one] fase del sonno { $name }: { $count } intervallo
    [many] fase del sonno { $name }: { $count } di intervalli
   *[other] fase del sonno { $name }: { $count } intervalli
}

journal.window.body.document.tally.stage.plain.range = { $quantity ->
    [one] fase del sonno { $name }: { $count } intervallo, dalle { $start } alle { $end }
    [many] fase del sonno { $name }: { $count } di intervalli, dalle { $start } alle { $end }
   *[other] fase del sonno { $name }: { $count } intervalli, dalle { $start } alle { $end }
}

journal.window.body.document.tally.stage.recorder.at = { $quantity ->
    [one] fase del sonno { $name }: { $count } intervallo, { $start } ({ $recorder })
    [many] fase del sonno { $name }: { $count } di intervalli, { $start } ({ $recorder })
   *[other] fase del sonno { $name }: { $count } intervalli, { $start } ({ $recorder })
}

journal.window.body.document.tally.stage.recorder.count = { $quantity ->
    [one] fase del sonno { $name }: { $count } intervallo ({ $recorder })
    [many] fase del sonno { $name }: { $count } di intervalli ({ $recorder })
   *[other] fase del sonno { $name }: { $count } intervalli ({ $recorder })
}

journal.window.body.document.tally.stage.recorder.range = { $quantity ->
    [one] fase del sonno { $name }: { $count } intervallo, dalle { $start } alle { $end } ({ $recorder })
    [many] fase del sonno { $name }: { $count } di intervalli, dalle { $start } alle { $end } ({ $recorder })
   *[other] fase del sonno { $name }: { $count } intervalli, dalle { $start } alle { $end } ({ $recorder })
}

journal.window.body.document.words.owner = nelle parole di chi possiede il diario: { $words }

journal.window.body.document.words.source = nelle parole della fonte: { $words }

journal.window.body.empty.workouts.import.resources = se il tuo diario funziona su un computer, puoi anche importare un'esportazione di Apple Health dalla vista delle importazioni o dati Oura dalla riga di comando di quel computer. { $docs_link_start }leggi come importare i dati del corpo{ $docs_link_end }.

journal.window.body.error.day.detail = Giorno non valido

journal.window.body.error.day.invalid = non è stato possibile usare quel giorno.

journal.window.body.error.hidden.body = Il corpo della richiesta deve essere un oggetto JSON

journal.window.body.error.hidden.days.empty = days deve contenere almeno un giorno

journal.window.body.error.hidden.days.list = days deve essere un elenco di giorni

journal.window.body.error.hidden.hidden = hidden deve essere true o false

journal.window.body.error.hidden.unreadable = il tuo diario non può leggere quali giorni hai nascosto.

journal.window.body.error.hidden.unreadable.detail = i giorni del corpo nascosti non si possono leggere

journal.window.body.error.hidden.unsaved = non è stato possibile salvare la modifica.

journal.window.body.error.invalid.request = non è stato possibile usare uno di quei valori.

journal.window.body.error.limit.integer = limit deve essere un intero

journal.window.body.error.limit.minimum = limit deve essere almeno 1

journal.window.body.error.month.invalid = Mese non valido

journal.window.body.error.unreadable = la vista del corpo non ha potuto leggere il tuo diario.

journal.window.body.error.window.bounds = La finestra richiede timestamp ISO validi per from e to.

journal.window.body.error.window.order = La fine della finestra deve essere dopo l'inizio.

journal.window.body.error.window.span = { $quantity ->
    [one] L'intervallo della finestra deve essere di { $maximum_days } giorno o meno.
    [many] L'intervallo della finestra deve essere di { $maximum_days } di giorni o meno.
   *[other] L'intervallo della finestra deve essere di { $maximum_days } giorni o meno.
}

journal.window.body.experience.continuing.generic = esperienza che continua

journal.window.body.experience.continuing.named = { $experience_kind } che continua

journal.window.body.experience.fallback = esperienza

journal.window.body.grid.empty = {$date}{ $slot1 }· qui non c'è niente

journal.window.body.grid.held = {$date}{ $slot1 }· conservato in un'importazione precedente

journal.window.body.grid.held.month = {$date}{ $slot1 }· in un mese coperto da un'importazione precedente

journal.window.body.grid.hidden = {$date}{ $slot1 }· hai nascosto questo giorno

journal.window.body.grid.source.all = { $date } · { $slot1 }, { $slot2 } e { $slot3 }

journal.window.body.grid.source.apple = { $date } · { $slot1 }

journal.window.body.grid.source.apple.oura = { $date } · { $slot1 } e { $slot2 }

journal.window.body.grid.source.apple.strava = { $date } · { $slot1 } e { $slot2 }

journal.window.body.grid.source.oura = { $date } · { $slot1 }

journal.window.body.grid.source.oura.strava = { $date } · { $slot1 } e { $slot2 }

journal.window.body.grid.source.strava = { $date } · { $slot1 }

journal.window.body.hide.copy.grid.foot.striped.days.are.ones.you.hid = i giorni a strisce sono quelli che hai nascosto.

journal.window.body.hide.copy.hide.failed.couldn.t.hide.this.day.nothing = non è stato possibile nascondere questo giorno. niente è cambiato.

journal.window.body.hide.copy.hide.hide.this.day = nascondi questo giorno

journal.window.body.hide.copy.mark.head.you.hid.this.day.s.body = hai nascosto i dati del corpo di questo giorno

journal.window.body.hide.copy.mark.line1.it.s.still.in.your.journal = è ancora nel tuo diario, e resta nascosto quando lo importi o lo sincronizzi di nuovo.

journal.window.body.hide.copy.mark.line2.search.and.the.activities.page.leave = la ricerca e la vista delle attività lo escludono, e gli agenti connessi non possono raggiungerlo. con esso resta nascosta anche la notte che inizia quel giorno, anche dopo mezzanotte.

journal.window.body.hide.copy.mark.unhide.unhide.this.day = mostra di nuovo questo giorno

journal.window.body.hide.copy.no.answer.your.journal.didn.t.answer = il tuo diario non ha risposto

journal.window.body.hide.copy.receipt.message.it.stays.hidden.when.you.import = resta nascosto quando lo importi o lo sincronizzi di nuovo.

journal.window.body.hide.copy.receipt.no.search.search.and.connected.agents.may.still = la ricerca e gli agenti connessi potrebbero ancora trovarlo.

journal.window.body.hide.copy.try.again.try.again = riprova

journal.window.body.hide.copy.unhide.failed.couldn.t.unhide.this.day.nothing = non è stato possibile mostrare di nuovo questo giorno. niente è cambiato.

journal.window.body.hide.copy.unhide.unhide = mostra di nuovo

journal.window.body.hide.copy.unreadable.your.journal.can.t.read.which = il tuo diario non riesce a leggere quali giorni hai nascosto. qui li vedi tutti e non puoi nasconderli né mostrarli di nuovo. nel frattempo, la ricerca e gli agenti connessi escludono tutti i tuoi dati del corpo.

journal.window.body.hide.data.from.day = nascondi i dati del corpo di { $day }

journal.window.body.hide.data.receipt = i dati del corpo di { $day } sono nascosti.

journal.window.body.hide.previous.day.carryover = il resto di una notte o di un allenamento da { $hidden_day_link }, un giorno che hai nascosto, è nascosto anche qui.

journal.window.body.import.again.apple.health = per includerlo, importa di nuovo da una nuova esportazione di Apple Health.

journal.window.body.import.again.dexcom = non c'è un importatore per Dexcom Clarity ora, quindi resta com'è.

journal.window.body.import.again.oura = per includerlo, importa di nuovo dal tuo account Oura.

journal.window.body.import.old.day = i dati del corpo di quel giorno sono in un'importazione{ $slot1 }{$source}{ $slot2 }precedente. qui non vengono letti.{ $slot3 }{$action}

journal.window.body.import.old.listing = {$source}{ $slot1 }da{ $slot2 }{$span}, dati conservati ma non letti qui.{ $slot3 }{$action}

journal.window.body.import.old.month = un'importazione{ $slot1 }{$source}{ $slot2 }precedente tiene i dati del corpo per{ $slot3 }{$month}, conservati ma non letti qui, quindi non compare in questa pagina.{ $slot4 }{$action}

journal.window.body.import.progress.running.days = { $total_quantity ->
    [one] { $done_quantity ->
        [one] ancora in esecuzione: { $done_days } di { $total_days } giorno completato.
        [many] ancora in esecuzione: { $done_days } di { $total_days } giorno completato.
       *[other] ancora in esecuzione: { $done_days } di { $total_days } giorno completato.
    }
    [many] { $done_quantity ->
        [one] ancora in esecuzione: { $done_days } di { $total_days } di giorni completati.
        [many] ancora in esecuzione: { $done_days } di { $total_days } di giorni completati.
       *[other] ancora in esecuzione: { $done_days } di { $total_days } di giorni completati.
    }
   *[other] { $done_quantity ->
        [one] ancora in esecuzione: { $done_days } di { $total_days } giorni completati.
        [many] ancora in esecuzione: { $done_days } di { $total_days } giorni completati.
       *[other] ancora in esecuzione: { $done_days } di { $total_days } giorni completati.
    }
}

journal.window.body.import.progress.running.empty = ancora in esecuzione, e non c'è ancora niente di salvato.

journal.window.body.import.progress.running.entries = { $quantity ->
    [one] ancora in esecuzione: { $entry_count } elemento letto finora.
    [many] ancora in esecuzione: { $entry_count } di elementi letti finora.
   *[other] ancora in esecuzione: { $entry_count } elementi letti finora.
}

journal.window.body.import.progress.stopped.days = { $total_quantity ->
    [one] { $done_quantity ->
        [one] interrotta prima della fine: { $done_days } di { $total_days } giorno completato.
        [many] interrotta prima della fine: { $done_days } di { $total_days } giorno completato.
       *[other] interrotta prima della fine: { $done_days } di { $total_days } giorno completato.
    }
    [many] { $done_quantity ->
        [one] interrotta prima della fine: { $done_days } di { $total_days } di giorni completati.
        [many] interrotta prima della fine: { $done_days } di { $total_days } di giorni completati.
       *[other] interrotta prima della fine: { $done_days } di { $total_days } di giorni completati.
    }
   *[other] { $done_quantity ->
        [one] interrotta prima della fine: { $done_days } di { $total_days } giorni completati.
        [many] interrotta prima della fine: { $done_days } di { $total_days } giorni completati.
       *[other] interrotta prima della fine: { $done_days } di { $total_days } giorni completati.
    }
}

journal.window.body.import.progress.stopped.empty = interrotta prima della fine, e non c'è ancora niente di salvato.

journal.window.body.import.progress.stopped.entries = { $quantity ->
    [one] interrotta prima della fine: { $entry_count } elemento letto finora.
    [many] interrotta prima della fine: { $entry_count } di elementi letti finora.
   *[other] interrotta prima della fine: { $entry_count } elementi letti finora.
}

journal.window.body.import.span.counted.days = { $quantity ->
    [one] dal { $first } al { $last }, { $count } giorno
    [many] dal { $first } al { $last }, { $count } di giorni
   *[other] dal { $first } al { $last }, { $count } giorni
}

journal.window.body.import.span.counted.months = { $quantity ->
    [one] { $first } a { $last } ({ $count } mese)
    [many] { $first } a { $last } ({ $count } di mesi)
   *[other] { $first } a { $last } ({ $count } mesi)
}

journal.window.body.import.span.month = {$month}{ $slot1 }(per mese)

journal.window.body.import.span.unknown = un intervallo sconosciuto

journal.window.body.link.label.body.overview = panoramica del corpo →

journal.window.body.link.label.body.overview.variant2 = ← panoramica del corpo

journal.window.body.link.label.body.overview.variant3 = panoramica del corpo

journal.window.body.logged.who.by = tu, in{ $slot1 }{$source}

journal.window.body.logged.who.you = tu

journal.window.body.message.it.may.already.be.back.in = potrebbe essere già di nuovo nel tuo diario. ricarica per controllare.

journal.window.body.message.it.may.already.be.erased.reload = potrebbe essere già cancellato. ricarica per controllare.

journal.window.body.message.it.may.already.be.in.the = potrebbe essere già nel cestino. ricarica per controllare.

journal.window.body.message.it.s.back.in.your.journal = è di nuovo nel tuo diario.

journal.window.body.message.it.s.in.the.trash.you = è nel cestino. puoi riprovare da lì.

journal.window.body.message.it.s.still.in.the.trash = è ancora nel cestino. puoi riprovare da lì.

journal.window.body.message.it.s.still.in.your.journal = è ancora nel tuo diario.

journal.window.body.section.heading.counts = conteggi

journal.window.body.section.heading.earlier.imports.kept.but.not.read = importazioni precedenti, conservate ma non lette qui

journal.window.body.section.heading.every.day.held = tutti i giorni conservati

journal.window.body.section.heading.for.this.date = per questa data

journal.window.body.section.heading.imports = importazioni

journal.window.body.section.heading.logged = annotati

journal.window.body.section.heading.readings = misurazioni

journal.window.body.section.heading.sources.held = fonti conservate

journal.window.body.section.heading.strava = Strava

journal.window.body.sleep.stage = fase del sonno{ $slot1 }{$stage}

journal.window.body.status.text.couldn.t.load.body.day = non è stato possibile caricare i dati del corpo di quel giorno

journal.window.body.status.text.couldn.t.load.your.body.data = non è stato possibile caricare i tuoi dati del corpo

journal.window.body.strava.commute = casa-lavoro

journal.window.body.strava.distance = {$distance}{ $slot1 }km

journal.window.body.strava.duration.hours = {$hours}{ $slot1 }h

journal.window.body.strava.duration.minutes = {$minutes}{ $slot1 }min

journal.window.body.strava.duration.time = {$hours}{ $slot1 }h{ $slot2 }{$minutes}{ $slot3 }min

journal.window.body.strava.elevation = dislivello{ $slot1 }{$metres}{ $slot2 }m

journal.window.body.strava.energy = {$value}{ $slot1 }kcal

journal.window.body.strava.heart = frequenza cardiaca media{ $slot1 }{$average}, max{ $slot2 }{$maximum}{ $slot3 }bpm

journal.window.body.strava.heart.average = frequenza cardiaca media{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.heart.maximum = frequenza cardiaca max{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.manual = inserito a mano

journal.window.body.strava.moving.hours = in movimento { $hours } h

journal.window.body.strava.moving.minutes = in movimento { $minutes } min

journal.window.body.strava.moving.time = in movimento { $hours } h { $minutes } min

journal.window.body.strava.power = potenza media{ $slot1 }{$average}{ $slot2 }W, ponderata{ $slot3 }{$weighted}{ $slot4 }W

journal.window.body.strava.power.average = potenza media{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.power.weighted = potenza ponderata{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.workout = allenamento

journal.window.body.title.couldn.t.erase.that.workout = non è stato possibile cancellare quell'allenamento

journal.window.body.title.couldn.t.move.that.to.the = non è stato possibile spostare quello nel cestino

journal.window.body.title.couldn.t.recover.that.workout = non è stato possibile ripristinare quell'allenamento

journal.window.body.title.delete.this.workout = eliminare questo allenamento?

journal.window.body.title.erase.this.workout.now = cancellare questo allenamento ora?

journal.window.body.title.moved.to.the.trash = spostato nel cestino

journal.window.body.title.workout.erased.from.your.journal = allenamento cancellato dal tuo diario

journal.window.body.title.workout.recovered = allenamento ripristinato

journal.window.body.title.your.journal.didn.t.answer = il tuo diario non ha risposto

journal.window.body.visible.text.nothing.for.this.day = niente per questo giorno.

journal.window.body.visible.text.part.of.this.day.couldn.t = non è stato possibile leggere una parte di questo giorno.

journal.window.body.visible.text.strava = · Strava

journal.window.body.visible.text.strava.variant2 = Strava

journal.window.body.window.explanation.your.body.brought.into.your.journal = il tuo corpo, portato nel tuo diario.

journal.window.body.window.state.text.loading.body.data = caricamento dei dati del corpo…

journal.window.body.window.state.text.loading.body.day = caricamento dei dati del corpo del giorno…

journal.window.body.workout.copy.again.importing.a.strava.download.again.brings = importare di nuovo un download di Strava riporta questo allenamento. un giorno che nascondi resta nascosto quando lo importi di nuovo.

journal.window.body.workout.copy.back.back = indietro

journal.window.body.workout.copy.cancel.cancel = annulla

journal.window.body.workout.copy.erase.now.erase.now = cancella ora

journal.window.body.workout.copy.move.to.trash.move.to.trash = sposta nel cestino

journal.window.body.workout.copy.open.trash.open.trash = apri il cestino

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and = esce ora dal tuo diario e non si può recuperare.

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and.variant2 = viene rimosso dal diario ora e resta nel cestino fino alla cancellazione. fino ad allora puoi ripristinarlo.

journal.window.body.workout.copy.recover.recover = ripristina

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from = le attività, i riepiloghi e le entità che ne derivano altrove nel tuo diario non vengono cancellati e possono ancora citarlo.

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from.variant2 = le attività, i riepiloghi e le entità che ne derivano altrove nel tuo diario restano dove sono e possono ancora citarlo.

journal.window.body.workout.delete.name = elimina { $workout_name }

journal.window.body.workout.strava.additional.count = { $quantity ->
    [one] altro da Strava · { $count }
    [many] altri da Strava · { $count }
   *[other] altri da Strava · { $count }
}

journal.window.body.workout.strava.figures = le cifre di Strava: { $figures }

journal.window.calendar.note.added = Evento del calendario aggiunto

journal.window.calendar.note.added.titled = Evento del calendario aggiunto: { $title }

journal.window.calendar.note.attendee.owner = { $name }, tu

journal.window.calendar.note.attendee.pair = { $attendees }; { $attendee }

journal.window.calendar.note.attendee.status = { $name } ({ $status })

journal.window.calendar.note.calendar = Calendario: { $calendar }

journal.window.calendar.note.calendar.account = Calendario: { $calendar } ({ $account })

journal.window.calendar.note.changed = Evento del calendario cambiato

journal.window.calendar.note.changed.titled = Evento del calendario cambiato: { $title }

journal.window.calendar.note.date = { $weekday }, { $day } { $month } { $year }

journal.window.calendar.note.invited = Invitati: { $attendees }

journal.window.calendar.note.invited.more = { $remaining ->
    [one] Invitati: { $attendees }; e { $remaining } altro invitato
    [many] Invitati: { $attendees }; e { $remaining } di altri invitati
   *[other] Invitati: { $attendees }; e { $remaining } altri invitati
}

journal.window.calendar.note.notes = Note: { $notes }

journal.window.calendar.note.recorded = Registrato: { $date }, { $time } ({ $offset })

journal.window.calendar.note.removed = Evento del calendario rimosso

journal.window.calendar.note.removed.titled = Evento del calendario rimosso: { $title }

journal.window.calendar.note.repeats = Si ripete: { $repeats }

journal.window.calendar.note.when.across.days = Quando: { $start_date }, { $start_time } a { $end_date }, { $end_time }

journal.window.calendar.note.when.across.days.zoned = Quando: { $start_date }, { $start_time } a { $end_date }, { $end_time } ({ $zone })

journal.window.calendar.note.when.all.day = Quando: { $date }, tutto il giorno

journal.window.calendar.note.when.all.days = Quando: { $start_date } a { $end_date }, tutto il giorno

journal.window.calendar.note.when.same.day = Quando: { $date }, dalle { $start_time } alle { $end_time }

journal.window.calendar.note.when.same.day.zoned = Quando: { $date }, dalle { $start_time } alle { $end_time } ({ $zone })

journal.window.calendar.note.when.time = Quando: { $date }, { $time }

journal.window.calendar.note.when.time.zoned = Quando: { $date }, { $time } ({ $zone })

journal.window.calendar.note.where = Dove: { $location }

journal.window.chrome.connection.connecting = connessione in corso…

journal.window.chrome.connection.delayed = alcune funzionalità potrebbero essere in ritardo

journal.window.chrome.connection.reconnecting = connessione persa. riconnessione in corso

journal.window.chrome.console.action.clear = svuota

journal.window.chrome.console.action.close = chiudi

journal.window.chrome.console.action.send = invia

journal.window.chrome.console.action.send.all = invia al supporto

journal.window.chrome.console.action.show.details = mostra i dettagli

journal.window.chrome.console.detail.location.label = posizione

journal.window.chrome.console.detail.message.label = messaggio

journal.window.chrome.console.detail.stack.label = stack

journal.window.chrome.console.empty = nessun messaggio di sistema in questa sessione.

journal.window.chrome.console.heading = messaggi di sistema

journal.window.chrome.console.link.label = messaggi di sistema

journal.window.chrome.console.reporting.off = l'invio delle segnalazioni è disattivato.

journal.window.chrome.console.summary.load.failed = non è stato possibile caricare una parte di questa pagina.

journal.window.chrome.console.summary.request.failed = non è stato possibile completare la richiesta.

journal.window.chrome.console.summary.unexpected = qualcosa in questa pagina non ha funzionato.

journal.window.chrome.console.tab.all = tutti

journal.window.chrome.console.tab.errors = errori

journal.window.chrome.console.tab.info = info

journal.window.chrome.console.tab.warnings = avvisi

journal.window.chrome.day.zones.all = gli orari di questo giorno sono indicati in { $zones }

journal.window.chrome.day.zones.part = alcuni orari di questo giorno sono indicati in { $zones }

journal.window.chrome.log.read.failed = non è stato possibile leggere quel registro. ricarica per riprovare.

journal.window.chrome.reload.hint = ricarica per riprovare.

journal.window.chrome.report.action.cancel = annulla

journal.window.chrome.report.action.send = vai al sito di supporto

journal.window.chrome.report.app.label = app

journal.window.chrome.report.button.label = segnala il problema

journal.window.chrome.report.default.subject = errore del pannello

journal.window.chrome.report.error.code.label = codice errore

journal.window.chrome.report.privacy.note = descriverai il problema sul sito di supporto. nulla esce da questo diario finché non invii il modulo lì.

journal.window.chrome.report.recent.label = righe di errore recenti

journal.window.chrome.report.route.label = pagina

journal.window.chrome.report.title = rivedi questa segnalazione

journal.window.chrome.retry = riprova

journal.window.chrome.section.error = non è stato possibile caricare questa sezione

journal.window.chrome.still.working = ancora in corso…

journal.window.chrome.unknown.error = qualcosa è andato storto. ricarica per riprovare.

journal.window.chrome.zone.time = ora di { $label }

journal.window.content.action.heading = ### { $action } da { $actor }

journal.window.content.action.parameters = **Parametri:**

journal.window.content.action.source = **Fonte:** { $source }

journal.window.content.action.talent = **Talento:** [{ $id }](/app/thinking/#runs/run/{ $id })

journal.window.content.action.time = **Ora:** { $time }

journal.window.content.action.unknown = sconosciuto

journal.window.content.activity.field.activity = - Attività: { $value }

journal.window.content.activity.field.day = - Giorno: { $value }

journal.window.content.activity.field.description = - Descrizione: { $value }

journal.window.content.activity.field.details = - Dettagli: { $value }

journal.window.content.activity.field.facet = - Faccetta: { $value }

journal.window.content.activity.field.kind = - Tipo: { $value }

journal.window.content.activity.field.level = - Livello dell'ultimo segmento attivo: { $value }

journal.window.content.activity.field.time = - Ora: { $value }

journal.window.content.activity.hidden = - Nascosta: sì

journal.window.content.activity.omitted = Qui trovi solo una parte di ciò che è stato salvato con questa attività. Nella voce completa dell'attività trovi tutto.

journal.window.content.activity.role.attendee = - Partecipanti: { $names }

journal.window.content.activity.role.heard = - In conversazione: { $names }

journal.window.content.activity.role.mentioned = - Menzionati: { $names }

journal.window.content.activity.role.other = - Partecipazione: { $names }

journal.window.content.activity.role.visible = - Sullo schermo: { $names }
journal.window.content.activity.role.photo = - Da una foto: { $names }
journal.window.content.activity.role.camera = - Dalla fotocamera: { $names }

journal.window.content.activity.saved.relation = Relazione salvata: { $value }

journal.window.content.activity.topics = Argomenti: { $topics }

journal.window.content.activity.untitled = Attività senza titolo

journal.window.content.body.attribution = come { $source } l'ha registrato

journal.window.content.body.attribution.from = come { $source } l'ha registrato, da { $by }

journal.window.content.body.attribution.values = { $attribution }: { $values }

journal.window.content.body.heading = ## { $source } { $kind }: { $label }

journal.window.content.body.kind.default = esperienza

journal.window.content.body.span = { $start } a { $end }

journal.window.content.browser.app.paused = l'app di solstone in pausa

journal.window.content.browser.context = contesto: { $details }

journal.window.content.browser.duration.d = { $days } d

journal.window.content.browser.duration.dh = { $days } d { $hours } h

journal.window.content.browser.duration.h = { $hours } h

journal.window.content.browser.duration.hm = { $hours } h { $minutes } min

journal.window.content.browser.duration.m = { $minutes } min

journal.window.content.browser.duration.s = { $seconds } s

journal.window.content.browser.language = lingua { $lang }

journal.window.content.browser.media.playing = contenuti multimediali in riproduzione

journal.window.content.browser.media.playing.muted = contenuti multimediali in riproduzione, audio disattivato

journal.window.content.browser.page.default = Pagina del browser

journal.window.content.browser.tab.age = scheda aperta da almeno { $duration }

journal.window.content.browser.tab.background = scheda in secondo piano

journal.window.content.browser.tab.front = scheda in primo piano

journal.window.content.browser.tab.front.focused = scheda in primo piano, finestra attiva

journal.window.content.browser.tab.front.unfocused = scheda in primo piano, finestra inattiva

journal.window.content.chat.speaker.assistant = Assistente

journal.window.content.chat.speaker.human = Umano

journal.window.content.chat.speaker.unknown = Sconosciuto

journal.window.content.chat.speaker.you = Tu

journal.window.content.chat.turn = **{ $speaker }:** { $text }

journal.window.content.desktop.activity.field.app = app: { $value }

journal.window.content.desktop.activity.field.app.id = app_id: { $value }

journal.window.content.desktop.activity.field.capability = funzionalità: { $value }

journal.window.content.desktop.activity.field.cwd = cwd: { $value }

journal.window.content.desktop.activity.field.end = end_ms: { $value }

journal.window.content.desktop.activity.field.exe = eseguibile: { $value }

journal.window.content.desktop.activity.field.kind = tipo: { $value }

journal.window.content.desktop.activity.field.method = metodo: { $value }

journal.window.content.desktop.activity.field.pane.title = pane_title: { $value }

journal.window.content.desktop.activity.field.path = percorso: { $value }

journal.window.content.desktop.activity.field.session = sessione: { $value }

journal.window.content.desktop.activity.field.start = start_ms: { $value }

journal.window.content.desktop.activity.field.state = condizione: { $value }

journal.window.content.desktop.activity.field.status = stato: { $value }

journal.window.content.desktop.activity.field.stream = flusso: { $value }

journal.window.content.desktop.activity.field.title = titolo: { $value }

journal.window.content.desktop.activity.field.url = url: { $value }

journal.window.content.desktop.activity.field.window = finestra: { $value }

journal.window.content.desktop.activity.heading = attività sul desktop

journal.window.content.document.absent = Non specificato in questo documento

journal.window.content.document.asset.unnamed = Bene senza nome

journal.window.content.document.detail.applies = Si applica a: { $value }

journal.window.content.document.detail.timing = Tempistica: { $value }

journal.window.content.document.party.unnamed = Parte senza nome

journal.window.content.document.section.assets = Beni e proprietà

journal.window.content.document.section.conditions = Condizioni ed eventi che le attivano

journal.window.content.document.section.dates = Date importanti

journal.window.content.document.section.overview = Panoramica

journal.window.content.document.section.parties = Parti e ruoli

journal.window.content.document.section.provisions = Disposizioni principali

journal.window.content.document.section.summary = Riepilogo

journal.window.content.entity.aka = **Noto anche come:** { $items }

journal.window.content.entity.description.none = *(Nessuna descrizione disponibile)*

journal.window.content.entity.name.unnamed = Senza nome

journal.window.content.entity.tags = **Tag:** { $items }

journal.window.content.entity.type.unknown = Sconosciuto

journal.window.content.event.created = **Creato il:** { $date }

journal.window.content.event.heading.occurred = ### { $kind }: { $title }

journal.window.content.event.heading.planned = ### { $kind } in programma: { $title }

journal.window.content.event.participants.occurred = **Partecipanti:** { $names }

journal.window.content.event.participants.planned = **Partecipanti previsti:** { $names }

journal.window.content.event.time.occurred = **Quando è avvenuto:** { $start }

journal.window.content.event.time.occurred.range = **Quando è avvenuto:** { $start } - { $end }

journal.window.content.event.time.scheduled = **Orario previsto:** { $start }

journal.window.content.event.time.scheduled.range = **Orario previsto:** { $start } - { $end }

journal.window.content.event.type.default = Evento

journal.window.content.import.attendees = Partecipanti: { $attendees }

journal.window.content.import.book.by = ## { $book } di { $author }

journal.window.content.import.book.unknown = Libro sconosciuto

journal.window.content.import.duration.min = { $minutes } min

journal.window.content.import.event.untitled = Evento senza titolo

journal.window.content.import.links = Link: { $links }

journal.window.content.import.loc = Posizione nel libro { $location }

journal.window.content.import.location = Luogo: { $location }

journal.window.content.import.note.line = Nota: { $content }

journal.window.content.import.note.untitled = Nota senza titolo

journal.window.content.import.page = Pagina { $page }

journal.window.content.import.tags = Tag: { $tags }

journal.window.content.objects.class.bird = uccello

journal.window.content.objects.class.bottle = bottiglia

journal.window.content.objects.class.bowl = ciotola

journal.window.content.objects.class.car = auto

journal.window.content.objects.class.cell.phone = cellulare

journal.window.content.objects.class.cup = tazza

journal.window.content.objects.class.laptop = portatile

journal.window.content.objects.class.person = persona

journal.window.content.objects.class.tie = cravatta

journal.window.content.objects.class.truck = camion

journal.window.content.objects.class.tv = televisore

journal.window.content.objects.count = { $name } ×{ $count }

journal.window.content.objects.line = **Oggetti:** { $summary }

journal.window.content.observation.observed = - { $content } (osservato: { $day })

journal.window.content.possible.name = possibile nome: { $name }

journal.window.content.protected.video.body = Una finestra di { $service } era sullo schermo per circa { $duration } mentre la ricezione (schermo e audio) era in pausa.

journal.window.content.protected.video.body.app = Una finestra di { $service } era sullo schermo in { $app } per circa { $duration } mentre la ricezione (schermo e audio) era in pausa.

journal.window.content.protected.video.body.app.title = Una finestra di { $service } era sullo schermo in { $app }, con titolo "{ $title }", per circa { $duration } mentre la ricezione (schermo e audio) era in pausa.

journal.window.content.protected.video.body.title = Una finestra di { $service } era sullo schermo, con titolo "{ $title }", per circa { $duration } mentre la ricezione (schermo e audio) era in pausa.

journal.window.content.protected.video.heading = ## Video protetto: { $service }

journal.window.content.protected.video.minutes = { $quantity ->
    [one] 1 minuto
    [many] { $quantity } di minuti
   *[other] { $quantity } minuti
}

journal.window.content.raw.screen.category = **Categoria:** { $category }

journal.window.content.raw.screen.meeting = **Riunione** ({ $platform })

journal.window.content.raw.screen.participants = **Partecipanti:**

journal.window.content.raw.screen.share = **Condivisione dello schermo:**

journal.window.content.raw.screen.share.by = **Condivisione dello schermo di { $presenter }:**

journal.window.content.raw.screen.unknown = sconosciuto

journal.window.content.raw.screen.unknown.title = Sconosciuto

journal.window.content.screen.entities.heading = ## Entità

journal.window.content.screen.entities.none = Non specificato

journal.window.content.screen.entity.default = Entità

journal.window.content.workout.calories = { $kcal } kcal

journal.window.content.workout.distance = { $km } km

journal.window.content.workout.duration.h = { $hours } h

journal.window.content.workout.duration.hm = { $hours } h { $minutes } min

journal.window.content.workout.duration.m = { $minutes } min

journal.window.content.workout.elapsed = { $duration } trascorso

journal.window.content.workout.elevation = dislivello positivo { $m } m

journal.window.content.workout.flag.commute = casa-lavoro

journal.window.content.workout.flag.manual = inserito a mano

journal.window.content.workout.heading = ## Allenamento Strava: { $name }

journal.window.content.workout.hr.avg = frequenza cardiaca media { $avg } bpm

journal.window.content.workout.hr.avg.max = frequenza cardiaca media { $avg } bpm, massima { $max } bpm

journal.window.content.workout.hr.max = frequenza cardiaca massima { $max } bpm

journal.window.content.workout.more = altro da Strava:

journal.window.content.workout.moving = { $duration } in movimento

journal.window.content.workout.name.default = allenamento

journal.window.content.workout.power.avg = potenza media { $avg } W

journal.window.content.workout.power.avg.weighted = potenza media { $avg } W, ponderata { $weighted } W

journal.window.content.workout.power.weighted = potenza ponderata { $weighted } W

journal.window.content.workout.recorded = come risulta su Strava: { $details }

journal.window.content.workout.started = inizio: { $time }

journal.window.home.accessible.name.days.of.the.week = giorni della settimana

journal.window.home.accessible.name.originals.pages = pagine degli originali

journal.window.home.accessible.name.which.day = quale giorno

journal.window.home.account.tab.today = oggi

journal.window.home.account.tab.yesterday = ieri

journal.window.home.action.all.of.todays.activities = tutte le attività di oggi →

journal.window.home.action.check.status = controlla lo stato

journal.window.home.action.copy = copia

journal.window.home.action.how.this.was.written = come è stato scritto →

journal.window.home.action.open.it = aprilo →

journal.window.home.action.open.your.week = apri la tua settimana →

journal.window.home.action.see.health = vedi lo stato →

journal.window.home.action.see.the.run = vedi l'esecuzione →

journal.window.home.action.undo = annulla

journal.window.home.action.what.it.fixes = che cosa corregge ↗

journal.window.home.activity.source.browser = dal tuo browser

journal.window.home.activity.source.browser.named = dal tuo browser ({ $device })

journal.window.home.activity.source.computer = dal tuo computer

journal.window.home.activity.source.computer.named = dal tuo computer ({ $device })

journal.window.home.activity.source.ipad = dal tuo ipad

journal.window.home.activity.source.ipad.named = dal tuo ipad ({ $device })

journal.window.home.activity.source.iphone = dal tuo iphone

journal.window.home.activity.source.iphone.named = dal tuo iphone ({ $device })

journal.window.home.activity.source.mac = dal tuo mac

journal.window.home.activity.source.mac.named = dal tuo mac ({ $device })

journal.window.home.activity.source.phone = dal tuo telefono

journal.window.home.activity.source.phone.named = dal tuo telefono ({ $device })

journal.window.home.activity.source.phrase = dal tuo{ $slot1 }{ $kind }

journal.window.home.activity.source.phrase.named = dal tuo{ $slot1 }{ $kind }{ $slot2 }({ $device })

journal.window.home.activity.source.tablet = dal tuo tablet

journal.window.home.activity.source.tablet.named = dal tuo tablet ({ $device })

journal.window.home.activity.source.terminal = dal tuo terminale

journal.window.home.activity.source.terminal.named = dal tuo terminale ({ $device })

journal.window.home.activity.source.watch = dal tuo orologio

journal.window.home.activity.source.watch.named = dal tuo orologio ({ $device })

journal.window.home.activity.title.fallback = attività senza titolo

journal.window.home.attention.agent.errors.count = { $quantity ->
    [one] 1 errore di un agente oggi. chiedi che cosa è successo
    [many] { $count } di errori di agenti oggi. chiedi che cosa è successo
   *[other] { $count } errori di agenti oggi. chiedi che cosa è successo
}

journal.window.home.attention.heading = attende un tuo intervento

journal.window.home.attention.import.complete = importazione completata.

journal.window.home.body.account.mindfulness = consapevolezza

journal.window.home.body.account.sleep = sonno

journal.window.home.body.activity.line = { $arrangement ->
       *[untimed-no-distance-no-source-intact] { $activity }.
        [untimed-no-distance-no-source-part-removed] { $activity }, una parte è stata rimossa.
        [untimed-no-distance-logged-intact] { $activity }, che hai annotato.
        [untimed-no-distance-logged-part-removed] { $activity }, che hai annotato, una parte è stata rimossa.
        [untimed-no-distance-recorded-intact] { $activity }, da { $source_names }.
        [untimed-no-distance-recorded-part-removed] { $activity }, da { $source_names }, una parte è stata rimossa.
        [untimed-distance-no-source-intact] { $activity }, { $distance }.
        [untimed-distance-no-source-part-removed] { $activity }, { $distance }, una parte è stata rimossa.
        [untimed-distance-logged-intact] { $activity }, { $distance }, che hai annotato.
        [untimed-distance-logged-part-removed] { $activity }, { $distance }, che hai annotato, una parte è stata rimossa.
        [untimed-distance-recorded-intact] { $activity }, { $distance }, da { $source_names }.
        [untimed-distance-recorded-part-removed] { $activity }, { $distance }, da { $source_names }, una parte è stata rimossa.
        [start-no-distance-no-source-intact] { $activity }, dalle { $started_at }.
        [start-no-distance-no-source-part-removed] { $activity }, dalle { $started_at }, una parte è stata rimossa.
        [start-no-distance-logged-intact] { $activity }, dalle { $started_at }, che hai annotato.
        [start-no-distance-logged-part-removed] { $activity }, dalle { $started_at }, che hai annotato, una parte è stata rimossa.
        [start-no-distance-recorded-intact] { $activity }, dalle { $started_at }, da { $source_names }.
        [start-no-distance-recorded-part-removed] { $activity }, dalle { $started_at }, da { $source_names }, una parte è stata rimossa.
        [start-distance-no-source-intact] { $activity }, dalle { $started_at }, { $distance }.
        [start-distance-no-source-part-removed] { $activity }, dalle { $started_at }, { $distance }, una parte è stata rimossa.
        [start-distance-logged-intact] { $activity }, dalle { $started_at }, { $distance }, che hai annotato.
        [start-distance-logged-part-removed] { $activity }, dalle { $started_at }, { $distance }, che hai annotato, una parte è stata rimossa.
        [start-distance-recorded-intact] { $activity }, dalle { $started_at }, { $distance }, da { $source_names }.
        [start-distance-recorded-part-removed] { $activity }, dalle { $started_at }, { $distance }, da { $source_names }, una parte è stata rimossa.
        [range-no-distance-no-source-intact] { $activity }, dalle { $started_at } alle { $ended_at }.
        [range-no-distance-no-source-part-removed] { $activity }, dalle { $started_at } alle { $ended_at }, una parte è stata rimossa.
        [range-no-distance-logged-intact] { $activity }, dalle { $started_at } alle { $ended_at }, che hai annotato.
        [range-no-distance-logged-part-removed] { $activity }, dalle { $started_at } alle { $ended_at }, che hai annotato, una parte è stata rimossa.
        [range-no-distance-recorded-intact] { $activity }, dalle { $started_at } alle { $ended_at }, da { $source_names }.
        [range-no-distance-recorded-part-removed] { $activity }, dalle { $started_at } alle { $ended_at }, da { $source_names }, una parte è stata rimossa.
        [range-distance-no-source-intact] { $activity }, dalle { $started_at } alle { $ended_at }, { $distance }.
        [range-distance-no-source-part-removed] { $activity }, dalle { $started_at } alle { $ended_at }, { $distance }, una parte è stata rimossa.
        [range-distance-logged-intact] { $activity }, dalle { $started_at } alle { $ended_at }, { $distance }, che hai annotato.
        [range-distance-logged-part-removed] { $activity }, dalle { $started_at } alle { $ended_at }, { $distance }, che hai annotato, una parte è stata rimossa.
        [range-distance-recorded-intact] { $activity }, dalle { $started_at } alle { $ended_at }, { $distance }, da { $source_names }.
        [range-distance-recorded-part-removed] { $activity }, dalle { $started_at } alle { $ended_at }, { $distance }, da { $source_names }, una parte è stata rimossa.
    }

journal.window.home.body.time.with.day = { $time }{ $slot1 }del{ $slot2 }{ $day }

journal.window.home.briefing.expected.time = di solito il riepilogo di ieri è pronto entro le 10 del mattino.

journal.window.home.briefing.late.hour.count = { $quantity ->
    [one] è in ritardo di 1 h.
    [many] è in ritardo di { $hours } h.
   *[other] è in ritardo di { $hours } h.
}

journal.window.home.briefing.written.timestamp = scritto alle { $written_at }

journal.window.home.button.label.show.all = mostra tutto →

journal.window.home.button.label.try.again = Riprova

journal.window.home.connections.events.count = { $quantity ->
    [one] 1 evento
    [many] { $count } di eventi
   *[other] { $count } eventi
}

journal.window.home.connections.evidence.transcription = trascritto come "{ $label }"

journal.window.home.connections.horizon.day = i collegamenti basati sul tempo passato nello stesso luogo risalgono solo fino a { $day }.

journal.window.home.connections.horizon.earlier.days = { $quantity ->
    [one] un giorno precedente è ancora nel tuo diario; quei collegamenti non sono ancora stati generati.
    [many] i { $earlier_days } di giorni precedenti sono ancora nel tuo diario; quei collegamenti non sono ancora stati generati.
   *[other] i { $earlier_days } giorni precedenti sono ancora nel tuo diario; quei collegamenti non sono ancora stati generati.
}

journal.window.home.connections.mentions.count = { $quantity ->
    [one] 1 nome citato nel tuo diario
    [many] { $count } di nomi citati nel tuo diario
   *[other] { $count } nomi citati nel tuo diario
}

journal.window.home.connections.moments.count = { $quantity ->
    [one] 1 momento
    [many] { $count } di momenti
   *[other] { $count } momenti
}

journal.window.home.connections.moments.recent.count = { $quantity ->
    [one] 1 momento · il più recente: { $day }
    [many] { $count } di momenti · il più recente: { $day }
   *[other] { $count } momenti · il più recente: { $day }
}

journal.window.home.device.last.added.day = { $quantity ->
    [one] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } giorno fa.
    [many] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } di giorni fa.
   *[other] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } giorni fa.
}

journal.window.home.device.last.added.hour = { $quantity ->
    [one] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } ora fa.
    [many] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } di ore fa.
   *[other] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } ore fa.
}

journal.window.home.device.last.added.minute = { $quantity ->
    [one] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } minuto fa.
    [many] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } di minuti fa.
   *[other] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } minuti fa.
}

journal.window.home.device.last.added.month = { $quantity ->
    [one] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } mese fa.
    [many] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } di mesi fa.
   *[other] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } mesi fa.
}

journal.window.home.device.last.added.second = { $quantity ->
    [one] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } secondo fa.
    [many] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } di secondi fa.
   *[other] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } secondi fa.
}

journal.window.home.device.last.added.week = { $quantity ->
    [one] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } settimana fa.
    [many] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } di settimane fa.
   *[other] l'app di solstone su { $name } ha aggiunto qualcosa al tuo diario l'ultima volta { $count } settimane fa.
}

journal.window.home.device.paired = l'app di solstone su{ $slot1 }{ $name }{ $slot2 }è abbinata.

journal.window.home.device.paired.awaiting = l'app di solstone su{ $slot1 }{ $name }{ $slot2 }è abbinata. ciò che condividi con lei arriva nel tuo diario circa ogni 5 minuti.

journal.window.home.disclosure.label.what.this.summary.covers = che cosa copre questo riepilogo

journal.window.home.download.speech.progress = scaricamento del modello del parlato · { $downloaded_gb } GB di { $total_gb } GB

journal.window.home.download.thinking.progress = scaricamento del modello locale · { $downloaded_gb } GB di { $total_gb } GB

journal.window.home.first.segment.arrived = il tuo primo segmento,{ $slot1 }({ $time }), è arrivato.

journal.window.home.first.segment.pending = il tuo primo segmento,{ $slot1 }({ $time }), è arrivato. il ragionamento non è ancora in pari.

journal.window.home.first.segment.read = il tuo primo segmento,{ $slot1 }({ $time }), è arrivato, e il ragionamento l'ha letto.

journal.window.home.health.age.just.now = proprio ora

journal.window.home.health.attention.count = { $quantity ->
    [one] 1 cosa richiede la tua attenzione
    [many] { $count } di cose richiedono la tua attenzione
   *[other] { $count } cose richiedono la tua attenzione
}

journal.window.home.health.awaiting.first.headline = l'app di solstone su uno dei tuoi dispositivi non ha ancora aggiunto niente al tuo diario.

journal.window.home.health.backlog.day.needs.help = un giorno del diario ha bisogno di una mano.

journal.window.home.health.device.age = { $device } ({ $age })

journal.window.home.health.device.setup = configurane uno →

journal.window.home.health.device.sources = { $device } ({ $sources })

journal.window.home.health.devices.view = vedi i dispositivi →

journal.window.home.health.empty.registry.headline = nessun dispositivo esegue ancora l'app di solstone. configurane uno per avviare il tuo diario.

journal.window.home.health.no.eligible.headline = nessuno dei tuoi dispositivi ha l'app di solstone configurata per aggiungere contenuti al tuo diario in questo momento.

journal.window.home.health.not.yet.active.headline = l'app di solstone sta aggiungendo contenuti al tuo diario.

journal.window.home.health.quiet.devices = { $quantity ->
    [one] 1 dispositivo non ha aggiunto nulla al tuo diario di recente: { $devices }.
    [many] { $count } di dispositivi non hanno aggiunto nulla al tuo diario di recente: { $devices }.
   *[other] { $count } dispositivi non hanno aggiunto nulla al tuo diario di recente: { $devices }.
}

journal.window.home.health.quiet.elapsed.day = { $quantity ->
    [one] { $device } non ha aggiunto nulla al tuo diario da { $count } giorno.
    [many] { $device } non ha aggiunto nulla al tuo diario da { $count } di giorni.
   *[other] { $device } non ha aggiunto nulla al tuo diario da { $count } giorni.
}

journal.window.home.health.quiet.elapsed.hour = { $quantity ->
    [one] { $device } non ha aggiunto nulla al tuo diario da { $count } ora.
    [many] { $device } non ha aggiunto nulla al tuo diario da { $count } di ore.
   *[other] { $device } non ha aggiunto nulla al tuo diario da { $count } ore.
}

journal.window.home.health.quiet.elapsed.just.now = { $device } ha aggiunto qualcosa al tuo diario l'ultima volta proprio ora.

journal.window.home.health.quiet.elapsed.minute = { $quantity ->
    [one] { $device } non ha aggiunto nulla al tuo diario da { $count } minuto.
    [many] { $device } non ha aggiunto nulla al tuo diario da { $count } di minuti.
   *[other] { $device } non ha aggiunto nulla al tuo diario da { $count } minuti.
}

journal.window.home.health.quiet.elapsed.month = { $quantity ->
    [one] { $device } non ha aggiunto nulla al tuo diario da { $count } mese.
    [many] { $device } non ha aggiunto nulla al tuo diario da { $count } di mesi.
   *[other] { $device } non ha aggiunto nulla al tuo diario da { $count } mesi.
}

journal.window.home.health.quiet.elapsed.second = { $quantity ->
    [one] { $device } non ha aggiunto nulla al tuo diario da { $count } secondo.
    [many] { $device } non ha aggiunto nulla al tuo diario da { $count } di secondi.
   *[other] { $device } non ha aggiunto nulla al tuo diario da { $count } secondi.
}

journal.window.home.health.quiet.elapsed.week = { $quantity ->
    [one] { $device } non ha aggiunto nulla al tuo diario da { $count } settimana.
    [many] { $device } non ha aggiunto nulla al tuo diario da { $count } di settimane.
   *[other] { $device } non ha aggiunto nulla al tuo diario da { $count } settimane.
}

journal.window.home.health.quiet.one.unknown = { $device }{ $slot1 }non ha aggiunto nulla al tuo diario di recente.

journal.window.home.health.ready = tutto funziona

journal.window.home.health.residue.headline = niente richiede la tua attenzione in questo momento.

journal.window.home.health.unavailable.headline = lo stato dei tuoi dispositivi non è chiaro in questo momento.

journal.window.home.health.unnamed.idle.issue = l'app di solstone su uno dei tuoi dispositivi non ha aggiunto niente al tuo diario di recente.

journal.window.home.health.upload.devices = { $quantity ->
    [one] non è stato possibile accettare nel tuo diario i caricamenti da { $devices }.
    [many] non è stato possibile accettare nel tuo diario i caricamenti da { $count } di dispositivi: { $devices }.
   *[other] non è stato possibile accettare nel tuo diario i caricamenti da { $count } dispositivi: { $devices }.
}

journal.window.home.held.activity.safety.check = l'elaborazione dell'attività è in sospeso per un controllo di sicurezza.

journal.window.home.held.all.safety.check = tutto il lavoro in coda è in sospeso per un controllo di sicurezza.

journal.window.home.held.daily.safety.check = l'elaborazione giornaliera è in sospeso per un controllo di sicurezza.

journal.window.home.held.flush.safety.check = il completamento delle attività è in sospeso per un controllo di sicurezza.

journal.window.home.held.queued.safety.check = l'elaborazione in coda è in sospeso per un controllo di sicurezza.

journal.window.home.held.search.safety.check = l'aggiornamento della ricerca è in sospeso per un controllo di sicurezza.

journal.window.home.held.segment.safety.check = l'elaborazione del segmento è in sospeso per un controllo di sicurezza.

journal.window.home.held.weekly.safety.check = la riflessione settimanale è in sospeso per un controllo di sicurezza.

journal.window.home.languages.unsupported.body = { $language } ci sta a cuore e stiamo lavorando per supportarlo completamente. i pulsanti e i menu qui non cambiano con l'impostazione della lingua del tuo diario; seguono la lingua del tuo computer quando apri questa vista dall'app del diario o, su linux, eseguendo "solstone journal open". trasformare in testo il parlato in { $language } non è ancora pronto, quindi le relative trascrizioni non saranno leggibili.

journal.window.home.languages.unsupported.heading = solstone ora è in { $language }

journal.window.home.languages.unsupported.tell = vorremmo sapere cosa funziona per te e cosa no. faccelo sapere quando vuoi con "crea una segnalazione" nel supporto.

journal.window.home.link.label.all.connections = tutte le entità →

journal.window.home.link.label.cancel.on.the.thinking.page = annulla nella pagina di ragionamento →

journal.window.home.link.label.check.system.health = controlla lo stato del sistema →

journal.window.home.link.label.health = stato →

journal.window.home.link.label.name.voices.in.speakers = dai un nome alle voci nella pagina dei parlanti →

journal.window.home.link.label.other.agents.and.pairing.codes = altri agenti e codici di abbinamento →

journal.window.home.link.label.pair.a.device = abbina un dispositivo →

journal.window.home.link.label.try.again.on.the.thinking.page = riprova nella pagina di ragionamento →

journal.window.home.narrative.coverage.batch.counts = { $segment_quantity ->
    [one] copre { $processed_segments } di { $batch_segments } elemento e { $processed_activities } di { $batch_activities } { $activity_quantity ->
        [one] attività
        [many] di attività
       *[other] attività
    } di questo aggiornamento.
    [many] copre { $processed_segments } di { $batch_segments } di elementi e { $processed_activities } di { $batch_activities } { $activity_quantity ->
        [one] attività
        [many] di attività
       *[other] attività
    } di questo aggiornamento.
   *[other] copre { $processed_segments } di { $batch_segments } elementi e { $processed_activities } di { $batch_activities } { $activity_quantity ->
        [one] attività
        [many] di attività
       *[other] attività
    } di questo aggiornamento.
    }

journal.window.home.narrative.coverage.clock = è l'ora in cui il tuo diario li ha elaborati, non quella in cui sono avvenuti.

journal.window.home.narrative.coverage.overlap = gli elementi possono sovrapporsi; questo non è un riepilogo dell'intera giornata.

journal.window.home.narrative.coverage.started = include gli elementi elaborati a partire dal { $start_time }.

journal.window.home.narrative.updated.timestamp = ultimo aggiornamento: { $updated_at }

journal.window.home.needs.device.one = { $name }{ $slot1 }non riesce a inviare dati al tuo diario.

journal.window.home.needs.devices.named = { $quantity ->
    [one] { $count } dispositivo non riesce a inviare dati al tuo diario: { $names }.
    [many] { $count } di dispositivi non riescono a inviare dati al tuo diario: { $names }.
   *[other] { $count } dispositivi non riescono a inviare dati al tuo diario: { $names }.
}

journal.window.home.needs.devices.unnamed = { $quantity ->
    [one] { $count } dispositivo non riesce a inviare dati al tuo diario.
    [many] { $count } di dispositivi non riescono a inviare dati al tuo diario.
   *[other] { $count } dispositivi non riescono a inviare dati al tuo diario.
}

journal.window.home.needs.devices.unnamed.count = { $quantity ->
    [one] { $count } dispositivo senza nome
    [many] { $count } di dispositivi senza nome
   *[other] { $count } dispositivi senza nome
}

journal.window.home.needs.sources.failing = l'app di solstone su uno dei tuoi dispositivi ha difficoltà ad aggiungere{ $slot1 }{ $sources }{ $slot2 }al tuo diario.

journal.window.home.needs.voice.candidate.ready = il tuo diario potrebbe aver trovato la tua voce. riproduci qualche campione e di' se sei tu.

journal.window.home.needs.voice.damaged = la tua voce salvata non è leggibile. rimuovila dalla pagina parlanti e insegnala di nuovo al diario.

journal.window.home.needs.voice.declined.template = la tua voce non è ancora configurata. il tuo diario la cerca di nuovo dopo{ $slot1 }{ $date }, oppure puoi insegnarla ora.

journal.window.home.needs.voice.needs.more.audio = la tua voce non è ancora configurata. il tuo diario la cerca ogni giorno, oppure puoi insegnarla ora.

journal.window.home.needs.voice.next.look.date = { $weekday }{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.home.needs.voice.too.short.or.mixed = la tua voce non è ancora configurata. finora le tue frasi sono per lo più brevi o mescolate con altre voci, quindi insegnarla aiuta di più.

journal.window.home.needs.voice.unusable = la tua voce non si può configurare da ciò che c'è. insegnala nella pagina dei parlanti.

journal.window.home.night.briefing.not.written = il riepilogo di ieri non è stato scritto.

journal.window.home.night.gap.additional = { $quantity ->
    [one] …e { $count } altro non ha finito.
    [many] …e { $count } di altri non hanno finito.
   *[other] …e { $count } altri non hanno finito.
}

journal.window.home.night.gap.runs.failed = { $quantity ->
    [one] l'esecuzione di { $label } non è finita.
    [many] { $count } di esecuzioni di { $label } non sono finite.
   *[other] { $count } esecuzioni di { $label } non sono finite.
}

journal.window.home.night.gap.runs.failed.briefing = { $quantity ->
    [one] l'esecuzione del riepilogo del giorno non è finita.
    [many] { $count } di esecuzioni del riepilogo del giorno non sono finite.
   *[other] { $count } esecuzioni del riepilogo del giorno non sono finite.
}

journal.window.home.night.gap.runs.failed.documents = { $quantity ->
    [one] l'esecuzione dei documenti non è finita.
    [many] { $count } di esecuzioni dei documenti non sono finite.
   *[other] { $count } esecuzioni dei documenti non sono finite.
}

journal.window.home.night.gap.runs.lost = { $quantity ->
    [one] non è stato possibile avviare l'esecuzione di { $label }.
    [many] non è stato possibile avviare { $count } di esecuzioni di { $label }.
   *[other] non è stato possibile avviare { $count } esecuzioni di { $label }.
}

journal.window.home.night.gap.runs.lost.briefing = { $quantity ->
    [one] non è stato possibile avviare l'esecuzione del riepilogo del giorno.
    [many] non è stato possibile avviare { $count } di esecuzioni del riepilogo del giorno.
   *[other] non è stato possibile avviare { $count } esecuzioni del riepilogo del giorno.
}

journal.window.home.night.gap.runs.lost.documents = { $quantity ->
    [one] non è stato possibile avviare l'esecuzione dei documenti.
    [many] non è stato possibile avviare { $count } di esecuzioni dei documenti.
   *[other] non è stato possibile avviare { $count } esecuzioni dei documenti.
}

journal.window.home.night.notes.not.written = non tutte le note di ieri sono state redatte.

journal.window.home.night.processing.did.not.finish = parte dell'elaborazione notturna non è finita.

journal.window.home.night.review.did.not.finish = la revisione notturna non è finita.

journal.window.home.night.status.unavailable = lo stato di elaborazione di ieri non è disponibile.

journal.window.home.night.work.did.not.finish = parte del lavoro notturno non è finito.

journal.window.home.originals.bulk.limit = scegli fino a { $selection_limit } elementi alla volta. non è stato eliminato niente.

journal.window.home.originals.bulk.selection.count = { $quantity ->
    [one] 1 elemento selezionato
    [many] { $selected_count } di elementi selezionati
   *[other] { $selected_count } elementi selezionati
}

journal.window.home.originals.bulk.selection.over.cap = { $selected_count } selezionati. un'azione copre fino a { $selection_limit }.

journal.window.home.originals.card.page.total = { $quantity ->
    [one] in questa pagina: 1 originale · { $size }
    [many] in questa pagina: { $original_count } di originali · { $size }
   *[other] in questa pagina: { $original_count } originali · { $size }
}

journal.window.home.originals.confirm.bulk.delete.first = questo elimina { $original_count } originali.

journal.window.home.originals.confirm.bulk.delete.third = non viene eliminato nient'altro.

journal.window.home.originals.confirm.bulk.trash.third = restano nel cestino, poi il cestino li cancella e lo spazio occupato si libera.

journal.window.home.originals.confirm.bulk.trash.until.erase.first = questo sposta { $original_count } originali nel cestino.

journal.window.home.originals.confirm.bulk.trash.until.erase.fourth = puoi ripristinarli fino ad allora.

journal.window.home.originals.confirm.bulk.trash.until.erase.third = { $days_quantity ->
    [one] il cestino li cancella dopo 1 giorno e lo spazio occupato si libera.
    [many] il cestino li cancella dopo { $retention_days } di giorni e lo spazio occupato si libera.
   *[other] il cestino li cancella dopo { $retention_days } giorni e lo spazio occupato si libera.
}

journal.window.home.originals.confirm.delete.action = { $quantity ->
    [one] eliminalo
    [many] eliminali
   *[other] eliminali
}

journal.window.home.originals.confirm.delete.default.stream.first = { $quantity ->
    [one] questo elimina 1 originale di { $date_and_time }.
    [many] questo elimina { $original_count } di originali di { $date_and_time }.
   *[other] questo elimina { $original_count } originali di { $date_and_time }.
}

journal.window.home.originals.confirm.delete.heading = { $quantity ->
    [one] eliminare questo originale?
    [many] eliminare questi originali?
   *[other] eliminare questi originali?
}

journal.window.home.originals.confirm.delete.named.stream.first = { $quantity ->
    [one] questo elimina 1 originale di { $date_and_time } · { $stream_name }.
    [many] questo elimina { $original_count } di originali di { $date_and_time } · { $stream_name }.
   *[other] questo elimina { $original_count } originali di { $date_and_time } · { $stream_name }.
}

journal.window.home.originals.confirm.delete.named.stream.fourth = non si può annullare.

journal.window.home.originals.confirm.delete.named.stream.second = il tuo backup ha una copia che da qui non si può controllare.

journal.window.home.originals.confirm.delete.named.stream.third = { $quantity ->
    [one] non viene eliminato nient'altro.
    [many] non viene eliminato nient'altro.
   *[other] non viene eliminato nient'altro.
}

journal.window.home.originals.confirm.mixed.delete.first = { $quantity ->
    [one] quello che viene eliminato è stato copiato fuori dal tuo dispositivo dal tuo backup.
    [many] quelli che vengono eliminati sono stati copiati fuori dal tuo dispositivo dal tuo backup.
   *[other] quelli che vengono eliminati sono stati copiati fuori dal tuo dispositivo dal tuo backup.
}

journal.window.home.originals.confirm.mixed.delete.third = { $quantity ->
    [one] l'eliminazione non si può annullare.
    [many] le eliminazioni non si possono annullare.
   *[other] le eliminazioni non si possono annullare.
}

journal.window.home.originals.confirm.mixed.summary = questo elimina { $deleted_count } di questi originali e ne sposta { $trashed_count } nel cestino. l'operazione riguarda solo questi originali.

journal.window.home.originals.confirm.mixed.trash.first = { $quantity ->
    [one] quello che viene spostato nel cestino resta lì, poi il cestino lo cancella e lo spazio occupato si libera.
    [many] quelli che vengono spostati nel cestino restano lì, poi il cestino li cancella e lo spazio occupato si libera.
   *[other] quelli che vengono spostati nel cestino restano lì, poi il cestino li cancella e lo spazio occupato si libera.
}

journal.window.home.originals.confirm.mixed.trash.until.erase.first = { $quantity ->
    [one] quello che viene spostato nel cestino viene cancellato { $days_quantity ->
        [one] dopo 1 giorno
        [many] dopo { $retention_days } di giorni
       *[other] dopo { $retention_days } giorni
    } e lo spazio occupato si libera.
    [many] quelli che vengono spostati nel cestino vengono cancellati { $days_quantity ->
        [one] dopo 1 giorno
        [many] dopo { $retention_days } di giorni
       *[other] dopo { $retention_days } giorni
    } e lo spazio occupato si libera.
   *[other] quelli che vengono spostati nel cestino vengono cancellati { $days_quantity ->
        [one] dopo 1 giorno
        [many] dopo { $retention_days } di giorni
       *[other] dopo { $retention_days } giorni
    } e lo spazio occupato si libera.
}

journal.window.home.originals.confirm.trash.named.stream.third = { $quantity ->
    [one] resta nel cestino, poi il cestino lo cancella e lo spazio occupato si libera.
    [many] restano nel cestino, poi il cestino li cancella e lo spazio occupato si libera.
   *[other] restano nel cestino, poi il cestino li cancella e lo spazio occupato si libera.
}

journal.window.home.originals.confirm.trash.until.erase.default.stream.first = { $quantity ->
    [one] questo sposta 1 originale di { $date_and_time } nel cestino.
    [many] questo sposta { $original_count } di originali di { $date_and_time } nel cestino.
   *[other] questo sposta { $original_count } originali di { $date_and_time } nel cestino.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.first = { $quantity ->
    [one] questo sposta 1 originale di { $date_and_time } · { $stream_name } nel cestino.
    [many] questo sposta { $original_count } di originali di { $date_and_time } · { $stream_name } nel cestino.
   *[other] questo sposta { $original_count } originali di { $date_and_time } · { $stream_name } nel cestino.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth = { $quantity ->
    [one] puoi ripristinarlo fino ad allora.
    [many] puoi ripristinarli fino ad allora.
   *[other] puoi ripristinarli fino ad allora.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.third = { $quantity ->
    [one] il cestino lo cancella { $days_quantity ->
        [one] dopo 1 giorno
        [many] dopo { $retention_days } di giorni
       *[other] dopo { $retention_days } giorni
    } e lo spazio occupato si libera.
    [many] il cestino li cancella { $days_quantity ->
        [one] dopo 1 giorno
        [many] dopo { $retention_days } di giorni
       *[other] dopo { $retention_days } giorni
    } e lo spazio occupato si libera.
   *[other] il cestino li cancella { $days_quantity ->
        [one] dopo 1 giorno
        [many] dopo { $retention_days } di giorni
       *[other] dopo { $retention_days } giorni
    } e lo spazio occupato si libera.
}

journal.window.home.originals.copy.bulk.clear = azzera la selezione

journal.window.home.originals.copy.bulk.delete = elimina gli elementi selezionati

journal.window.home.originals.copy.bulk.keep = conserva gli elementi selezionati

journal.window.home.originals.copy.bulk.select.all = seleziona tutto in questa pagina

journal.window.home.originals.copy.card.empty = non c'è nulla da fare qui.

journal.window.home.originals.copy.card.loading = caricamento degli originali…

journal.window.home.originals.copy.card.subhead = audio e video originali segnati per l'eliminazione ed elementi di eliminazioni interrotte. niente di ciò che è segnato viene eliminato senza il tuo assenso.

journal.window.home.originals.copy.card.support = contatta il supporto per un aiuto

journal.window.home.originals.copy.card.too.large = i dettagli di eliminazione di questo elemento sono troppo grandi per rivederli qui.

journal.window.home.originals.copy.card.unavailable = non è stato possibile caricare l'elenco.

journal.window.home.originals.copy.confirm.cancel = annulla

journal.window.home.originals.copy.confirm.go.trash = sposta nel cestino

journal.window.home.originals.copy.confirm.recover.body = questo completa ogni eliminazione che si era fermata a metà. ogni originale non ancora eliminato torna nel suo segmento. il resto resta eliminato, e quelli segnati dalle tue impostazioni di conservazione sono nel cestino.

journal.window.home.originals.copy.confirm.recover.go = completale

journal.window.home.originals.copy.confirm.recover.heading = completare le eliminazioni interrotte?

journal.window.home.originals.copy.done.clause.halted = si è fermato lì.

journal.window.home.originals.copy.done.clause.nothing.deleted = non è stato eliminato niente.

journal.window.home.originals.copy.done.declined.failed = non è stato possibile toglierlo dall'elenco, quindi resta. non è stato eliminato niente.

journal.window.home.originals.copy.done.declined.unknown = non è stato eliminato niente. non è chiaro se è ancora nell'elenco.

journal.window.home.originals.copy.done.kept.offload = tenuto per ora. torna dopo il tuo prossimo backup.

journal.window.home.originals.copy.done.kept.policy = tenuto per ora. torna la prossima volta che questa parte dell'elenco si ricostruisce.

journal.window.home.originals.copy.done.open.trash = apri il cestino

journal.window.home.originals.copy.done.recover.failed = non è stato possibile completarle. ciò che resta è ancora lì.

journal.window.home.originals.copy.done.recover.unknown = il completamento si è fermato prima di poter confermare che cosa è successo. non è chiaro che cosa è stato completato.

journal.window.home.originals.copy.done.recovered = le eliminazioni che si erano fermate ora sono completate.

journal.window.home.originals.copy.done.recovered.leftover = alcune sono completate. almeno un'eliminazione che si era fermata è ancora in attesa.

journal.window.home.originals.copy.done.recovered.none = non restava niente da finire.

journal.window.home.originals.copy.done.unknown = l'eliminazione si è fermata prima di poter confermare che cosa è successo. non è chiaro che cosa è stato eliminato e che cosa no.

journal.window.home.originals.copy.failed.badge = non ha finito

journal.window.home.originals.copy.failed.body = un'eliminazione che hai avviato si è fermata a metà. completarla rimette ogni originale non ancora eliminato, e il resto resta eliminato.

journal.window.home.originals.copy.failed.finish = completa l'eliminazione

journal.window.home.originals.copy.operation.completed = eliminazione completata.

journal.window.home.originals.copy.operation.held = l'eliminazione non è del tutto finita.

journal.window.home.originals.copy.operation.record.unavailable = il registro dell'eliminazione non è disponibile.

journal.window.home.originals.copy.operation.refused = l'eliminazione non è partita.

journal.window.home.originals.copy.operation.running = l'eliminazione è in corso.

journal.window.home.originals.copy.operation.stop = interrompi l'eliminazione

journal.window.home.originals.copy.operation.stop.pending = invio della richiesta di interruzione.

journal.window.home.originals.copy.operation.stopping = interruzione richiesta. in attesa che il lavoro finisca.

journal.window.home.originals.copy.operation.submitting = invio della tua richiesta di eliminazione.

journal.window.home.originals.copy.operation.unavailable = non è stato possibile controllare il risultato attuale.

journal.window.home.originals.copy.operation.unknown = non è chiaro che cosa è stato eliminato e che cosa no.

journal.window.home.originals.copy.page.selection = la selezione vale per questa pagina e si azzera quando cambi pagina.

journal.window.home.originals.copy.row.delete = elimina gli originali

journal.window.home.originals.copy.row.keep = tieni per ora

journal.window.home.originals.heading.count = { $quantity ->
    [one] originali · 1 elemento
    [many] originali · { $count } di elementi
   *[other] originali · { $count } elementi
}

journal.window.home.originals.page.item.range = elementi { $first_item }–{ $last_item } di { $total_items }

journal.window.home.originals.receipt.deleted = { $quantity ->
    [one] eliminato 1 originale.
    [many] eliminati { $original_count } di originali.
   *[other] eliminati { $original_count } originali.
}

journal.window.home.originals.receipt.kept = { $quantity ->
    [one] tenuto 1 per ora.
    [many] tenuti { $original_count } per ora.
   *[other] tenuti { $original_count } per ora.
}

journal.window.home.originals.receipt.moved.to.trash = { $quantity ->
    [one] spostato 1 originale nel cestino.
    [many] spostati { $original_count } di originali nel cestino.
   *[other] spostati { $original_count } originali nel cestino.
}

journal.window.home.originals.receipt.none.deleted = { $quantity ->
    [one] non è stato possibile eliminarlo. non è stato eliminato niente.
    [many] non è stato possibile eliminarli. non è stato eliminato niente.
   *[other] non è stato possibile eliminarli. non è stato eliminato niente.
}

journal.window.home.originals.receipt.not.kept = { $quantity ->
    [one] non è stato possibile togliere 1 altro dall'elenco, quindi resta.
    [many] non è stato possibile togliere { $remaining_count } di altri dall'elenco, quindi restano.
   *[other] non è stato possibile togliere { $remaining_count } altri dall'elenco, quindi restano.
}

journal.window.home.originals.receipt.not.removed = { $quantity ->
    [one] non è stato possibile eliminare 1 altro.
    [many] non è stato possibile eliminare { $remaining_count } di altri.
   *[other] non è stato possibile eliminare { $remaining_count } altri.
}

journal.window.home.originals.receipt.refused.named = { $original_name }: { $reason }

journal.window.home.originals.receipt.refused.reason = { $reason }

journal.window.home.originals.receipt.space.after.erase = { $quantity ->
    [one] { $erase_day } l'originale verrà cancellato e lo spazio che occupa si libererà. puoi cancellarlo prima dal cestino.
    [many] { $erase_day } gli originali verranno cancellati e lo spazio che occupano si libererà. puoi cancellarli prima dal cestino.
   *[other] { $erase_day } gli originali verranno cancellati e lo spazio che occupano si libererà. puoi cancellarli prima dal cestino.
}

journal.window.home.originals.receipt.space.without.erase.day = { $quantity ->
    [one] lo spazio che occupa si libera quando viene cancellato dal cestino.
    [many] lo spazio che occupano si libera quando vengono cancellati dal cestino.
   *[other] lo spazio che occupano si libera quando vengono cancellati dal cestino.
}

journal.window.home.originals.row.contents.count = { $quantity ->
    [one] 1 originale · { $size }
    [many] { $original_count } di originali · { $size }
   *[other] { $original_count } originali · { $size }
}

journal.window.home.originals.row.copied.by.backup = { $quantity ->
    [one] 1 originale copiato fuori dal tuo dispositivo dal tuo backup.
    [many] { $original_count } di originali copiati fuori dal tuo dispositivo dal tuo backup.
   *[other] { $original_count } originali copiati fuori dal tuo dispositivo dal tuo backup.
}

journal.window.home.originals.row.copied.by.backup.detail = { $quantity ->
    [one] non c'è modo di controllare che sia ancora lì.
    [many] non c'è modo di controllare che siano ancora lì.
   *[other] non c'è modo di controllare che siano ancora lì.
}

journal.window.home.originals.row.identity.stream = { $date_and_time } · { $stream_name }

journal.window.home.originals.row.marked.by.retention = { $quantity ->
    [one] 1 originale segnato dalle tue impostazioni di conservazione.
    [many] { $original_count } di originali segnati dalle tue impostazioni di conservazione.
   *[other] { $original_count } originali segnati dalle tue impostazioni di conservazione.
}

journal.window.home.originals.row.marked.by.retention.detail = questa parte dell'elenco si ricostruisce ogni giorno.

journal.window.home.originals.row.nothing.else.goes = { $quantity ->
    [one] se lo elimini, non viene eliminato altro.
    [many] se li elimini, non viene eliminato altro.
   *[other] se li elimini, non viene eliminato altro.
}

journal.window.home.originals.selection.label = { $checkbox } seleziona questo elemento

journal.window.home.response.briefing.invalid = questa pagina non è riuscita a leggere la risposta su ieri.

journal.window.home.response.pulse.failed = non è stato possibile caricare la vista "oggi".

journal.window.home.response.pulse.invalid = questa pagina non è riuscita a leggere ciò che ha inviato il tuo diario.

journal.window.home.response.yesterday.failed = non è stato possibile caricare la giornata di ieri.

journal.window.home.section.heading.connections = connessioni

journal.window.home.section.heading.getting.started = per iniziare

journal.window.home.section.heading.next = prossimi passi

journal.window.home.section.heading.your.week = la tua settimana

journal.window.home.security.device = all'app di solstone su{ $slot1 }{ $device }{ $slot2 }manca una correzione di sicurezza. aggiornala a{ $slot3 }{ $version }{ $slot4 }o successiva.

journal.window.home.security.journal = al tuo diario manca una correzione di sicurezza. aggiornalo a{ $slot1 }{ $version }{ $slot2 }o successiva.

journal.window.home.security.unnamed.device = all'app di solstone su uno dei tuoi dispositivi manca una correzione di sicurezza. aggiornala a { $version } o successiva.

journal.window.home.setup.action.choose = scegli →

journal.window.home.setup.action.finish = completa →

journal.window.home.setup.agent.choose.connector = in{ $slot1 }{ $agent }, scegli

journal.window.home.setup.agent.description = lascia che{ $slot1 }{ $agent }{ $slot2 }o un altro agente legga il tuo diario.

journal.window.home.setup.phone.download = scarica solstone sul telefono da{ $slot1 }{ $site }, poi abbinalo al tuo diario.

journal.window.home.setup.speech.package.repair = ripara o reinstalla l'app del diario, poi riavvia il tuo diario.

journal.window.home.status.devices.awaiting.count = { $quantity ->
    [one] 1 dispositivo da cui non è stato ancora aggiunto nulla
    [many] { $count } di dispositivi da cui non è stato ancora aggiunto nulla
   *[other] { $count } dispositivi da cui non è stato ancora aggiunto nulla
}

journal.window.home.text.backup.status.is.unavailable = lo stato del backup non è disponibile.

journal.window.home.text.no.time.measured = nessun tempo misurato

journal.window.home.text.originals.the.list.couldn.t.be = originali · non è stato possibile caricare l'elenco.

journal.window.home.text.queued.work.status.is.unavailable = lo stato del lavoro in coda non è disponibile.

journal.window.home.text.service.status.is.unavailable = lo stato del servizio non è disponibile.

journal.window.home.text.the.backup.key.couldn.t.open = la chiave del backup non ha aperto la destinazione. controlla il backup nello stato.

journal.window.home.time.ago.day = { $quantity ->
    [one] { $count } giorno fa
    [many] { $count } di giorni fa
   *[other] { $count } giorni fa
}

journal.window.home.time.ago.hour = { $quantity ->
    [one] { $count } ora fa
    [many] { $count } di ore fa
   *[other] { $count } ore fa
}

journal.window.home.time.ago.minute = { $quantity ->
    [one] { $count } minuto fa
    [many] { $count } di minuti fa
   *[other] { $count } minuti fa
}

journal.window.home.time.ago.month = { $quantity ->
    [one] { $count } mese fa
    [many] { $count } di mesi fa
   *[other] { $count } mesi fa
}

journal.window.home.time.ago.second = { $quantity ->
    [one] { $count } secondo fa
    [many] { $count } di secondi fa
   *[other] { $count } secondi fa
}

journal.window.home.time.ago.week = { $quantity ->
    [one] { $count } settimana fa
    [many] { $count } di settimane fa
   *[other] { $count } settimane fa
}

journal.window.home.today.activity.count = { $quantity ->
    [one] 1 attività
    [many] { $activity_count } di attività
   *[other] { $activity_count } attività
}

journal.window.home.today.activity.preview.count = { $quantity ->
    [one] { $preview_count } su { $activity_count } attività
    [many] { $preview_count } su { $activity_count } di attività
   *[other] { $preview_count } su { $activity_count } attività
}

journal.window.home.today.duration.hour.and.minute.count = { $quantity ->
    [one] { $hours } h { $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
    [many] { $hours } h { $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
   *[other] { $hours } h { $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
}

journal.window.home.today.duration.hour.count = { $quantity ->
    [one] { $hours } h
    [many] { $hours } h
   *[other] { $hours } h
}

journal.window.home.today.duration.minute.count = { $quantity ->
    [one] { $minutes } min
    [many] { $minutes } min
   *[other] { $minutes } min
}

journal.window.home.today.facets.measured.count = { $quantity ->
    [one] tempo in ogni faccetta · misurato per { $measured_count } attività su 1
    [many] tempo in ogni faccetta · misurato per { $measured_count } attività su { $activity_count }
   *[other] tempo in ogni faccetta · misurato per { $measured_count } attività su { $activity_count }
}

journal.window.home.visible.text.add.your.phone = aggiungi il tuo telefono

journal.window.home.visible.text.and.authenticate = e autenticati.

journal.window.home.visible.text.choose.another.way.when.you.re = quando te la senti, scegli un altro modo. fino ad allora il tuo diario conserva tutto.

journal.window.home.visible.text.connect.an.agent = connetti un agente

journal.window.home.visible.text.connections.are.unavailable.right.now = le connessioni non sono disponibili ora.

journal.window.home.visible.text.connections.found.in.your.journal = connessioni trovate nel tuo diario

journal.window.home.visible.text.couldn.t.be.written.out = non è stato possibile trascriverlo.

journal.window.home.visible.text.downloading.the.local.model = scaricamento del modello in locale

journal.window.home.visible.text.downloading.the.speech.model = scaricamento del modello del parlato

journal.window.home.visible.text.from = in data

journal.window.home.visible.text.from.your.devices.and.apps = dai tuoi dispositivi e dalle tue app

journal.window.home.visible.text.hasn.t.been.written.out.yet = non è stato ancora trascritto.

journal.window.home.visible.text.it.appears.here.as.text = compare qui come testo.

journal.window.home.visible.text.leave.out.of.this.week = lascia fuori da questa settimana

journal.window.home.visible.text.left.out.of.this.week = fuori da questa settimana ·

journal.window.home.visible.text.loading.your.week = caricamento della tua settimana…

journal.window.home.visible.text.next = avanti

journal.window.home.visible.text.no.direct.connections.yet = ancora nessuna connessione diretta.

journal.window.home.visible.text.no.named.connections.yet = ancora nessuna connessione con un nome.

journal.window.home.visible.text.no.speech.was.found.in.the = nessun parlato rilevato in questo segmento:

journal.window.home.visible.text.nothing.from.yesterday.to.write.up = niente di ieri da redigere.

journal.window.home.visible.text.nothing.from.yesterday.was.written.up = niente di ieri è stato redatto.

journal.window.home.visible.text.nothing.with.sound.has.reached.your = non è ancora arrivato niente con audio nel tuo diario. attiva il microfono nell'app di solstone per provare.

journal.window.home.visible.text.often.around.events.only = spesso insieme · solo agli eventi

journal.window.home.visible.text.on.your.calendar.only = solo sul tuo calendario

journal.window.home.visible.text.on.your.journal.s.computer.run = sul computer dove si trova il tuo diario, esegui:

journal.window.home.visible.text.only.this.week.changes.the.memory = cambia solo questa settimana. il ricordo resta nel tuo diario.

journal.window.home.visible.text.opens.where.it.came.from.so = si apre alla fonte, così puoi controllarla.

journal.window.home.visible.text.previous = precedente

journal.window.home.visible.text.say.a.sentence.out.loud = di' una frase ad alta voce

journal.window.home.visible.text.some.source.material.was.unavailable = parte del materiale di origine non era disponibile:

journal.window.home.visible.text.speech.from = il parlato in data

journal.window.home.visible.text.the.local.model.didn.t.finish = il modello in locale non ha finito di scaricarsi.

journal.window.home.visible.text.the.segment.from = il segmento in data

journal.window.home.visible.text.the.speech.model.didn.t.finish = il modello del parlato non ha finito di scaricarsi.

journal.window.home.visible.text.then.type = poi digita

journal.window.home.visible.text.this.isn.t.right = non è corretto

journal.window.home.visible.text.try.again = riprova

journal.window.home.visible.text.waiting.for.the.next.segment.this = in attesa del prossimo segmento. può volerci qualche minuto.

journal.window.home.visible.text.was.written.out = è stato trascritto.

journal.window.home.visible.text.what.this.summary.covers.wasn.t = il riepilogo è stato salvato senza i dati su cosa include.

journal.window.home.visible.text.yesterday.is.being.written.up = il riepilogo di ieri è in preparazione…

journal.window.home.visible.text.your.journal.keeps.everything.until.you = il tuo diario tiene tutto finché non lo fai.

journal.window.home.vitals.last.check.timestamp = ultimo controllo: { $checked_at }.

journal.window.home.vitals.last.known = ultimo stato noto:{ $slot1 }{ $issue }

journal.window.home.vitals.last.reached.timestamp = ultimo arrivo nel tuo diario: { $last_reached_at }

journal.window.home.week.card.empty = non compare niente di questa settimana.

journal.window.home.week.card.first.choose = il tuo primo riepilogo settimanale arriva quando scegli dove avviene il ragionamento.

journal.window.home.week.card.first.due.friday = il tuo primo riepilogo settimanale arriva venerdì.

journal.window.home.week.card.first.due.monday = il tuo primo riepilogo settimanale arriva lunedì.

journal.window.home.week.card.first.due.saturday = il tuo primo riepilogo settimanale arriva sabato.

journal.window.home.week.card.first.due.sunday = il tuo primo riepilogo settimanale arriva domenica.

journal.window.home.week.card.first.due.thursday = il tuo primo riepilogo settimanale arriva giovedì.

journal.window.home.week.card.first.due.tuesday = il tuo primo riepilogo settimanale arriva martedì.

journal.window.home.week.card.first.due.wednesday = il tuo primo riepilogo settimanale arriva mercoledì.

journal.window.home.week.card.next.choose = il tuo prossimo riepilogo settimanale arriva quando scegli dove avviene il ragionamento.

journal.window.home.week.card.next.due.friday = il tuo prossimo riepilogo settimanale arriva venerdì.

journal.window.home.week.card.next.due.monday = il tuo prossimo riepilogo settimanale arriva lunedì.

journal.window.home.week.card.next.due.saturday = il tuo prossimo riepilogo settimanale arriva sabato.

journal.window.home.week.card.next.due.sunday = il tuo prossimo riepilogo settimanale arriva domenica.

journal.window.home.week.card.next.due.thursday = il tuo prossimo riepilogo settimanale arriva giovedì.

journal.window.home.week.card.next.due.tuesday = il tuo prossimo riepilogo settimanale arriva martedì.

journal.window.home.week.card.next.due.wednesday = il tuo prossimo riepilogo settimanale arriva mercoledì.

journal.window.home.week.card.unchecked = non è stato possibile controllare la tua settimana.

journal.window.home.week.cell.accessible.left.out = { $weekday } { $day }, nel tuo diario, nessun ricordo in questa pagina

journal.window.home.week.cell.accessible.memory = { $weekday } { $day }, un ricordo di questo giorno

journal.window.home.week.cell.accessible.not.ready = { $weekday } { $day }, non era pronto in tempo

journal.window.home.week.cell.accessible.nothing.shared = { $weekday } { $day }, niente nel tuo diario

journal.window.home.week.cell.accessible.unknown = { $weekday } { $day },{ $legacy_space }

journal.window.home.week.cell.accessible.unreadable = { $weekday } { $day }, non è stato possibile leggerlo

journal.window.home.week.day.long.friday = venerdì

journal.window.home.week.day.long.monday = lunedì

journal.window.home.week.day.long.saturday = sabato

journal.window.home.week.day.long.sunday = domenica

journal.window.home.week.day.long.thursday = giovedì

journal.window.home.week.day.long.tuesday = martedì

journal.window.home.week.day.long.wednesday = mercoledì

journal.window.home.week.day.short.fri = ven

journal.window.home.week.day.short.mon = lun

journal.window.home.week.day.short.sat = sab

journal.window.home.week.day.short.sun = dom

journal.window.home.week.day.short.thu = gio

journal.window.home.week.day.short.tue = mar

journal.window.home.week.day.short.wed = mer

journal.window.home.week.day.short.with.number = { $weekday }{ $slot1 }{ $day }

journal.window.home.week.days.unreadable = qualcosa di{ $slot1 }{ $days },{ $slot2 }non è stato possibile leggerlo.

journal.window.home.week.days.unready = { $quantity ->
    [one] { $days } non era pronto in tempo.
    [many] { $days } non erano pronti in tempo.
   *[other] { $days } non erano pronti in tempo.
}

journal.window.home.week.end = ecco com'è andata la settimana.

journal.window.home.week.intro.empty = niente di questa settimana è in questa pagina.

journal.window.home.week.intro.memories = { $quantity ->
    [one] la tua settimana, con un ricordo di un giorno.
    [many] la tua settimana, con un ricordo per ogni giorno. giorni: { $count }.
   *[other] la tua settimana, con un ricordo per ciascuno dei { $count } giorni.
}

journal.window.home.week.leave.out.apply.failed = non è stato possibile lasciarlo fuori. non è cambiato niente.

journal.window.home.week.leave.out.undo.failed = non è stato possibile mostrarlo di nuovo. non è cambiato niente.

journal.window.home.week.left.out.unreadable = non è stato possibile controllare i ricordi lasciati fuori, quindi li vedi tutti.

journal.window.home.week.load.failed = non è stato possibile caricare questa settimana. ricarica per riprovare.

journal.window.home.week.menu.accessible.name = altre opzioni per{ $slot1 }{ $day }

journal.window.home.week.month.april = aprile

journal.window.home.week.month.august = agosto

journal.window.home.week.month.december = dicembre

journal.window.home.week.month.february = febbraio

journal.window.home.week.month.january = gennaio

journal.window.home.week.month.july = luglio

journal.window.home.week.month.june = giugno

journal.window.home.week.month.march = marzo

journal.window.home.week.month.may = maggio

journal.window.home.week.month.november = novembre

journal.window.home.week.month.october = ottobre

journal.window.home.week.month.september = settembre

journal.window.home.week.navigation.next = { $week } →

journal.window.home.week.navigation.previous = ← { $week }

journal.window.home.week.navigation.today = oggi

journal.window.home.week.peek.briefing = dal riepilogo del giorno per{ $slot1 }{ $day }

journal.window.home.week.peek.moment = apri quel momento →

journal.window.home.week.peek.thinking = aprilo nel ragionamento →

journal.window.home.week.said.heading = detto da te

journal.window.home.week.said.leave.out.scope = cambia solo questa settimana. ciò che hai detto resta nel tuo diario.

journal.window.home.week.said.open = apri dove l'hai detto →

journal.window.home.week.said.unreadable = non è stato possibile leggere l'elenco "detto da te".

journal.window.home.week.source.link = fonte

journal.window.home.week.title.current = settimana del{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.home.week.title.with.year = settimana del{ $slot1 }{ $day }{ $slot2 }{ $month }{ $slot3 }{ $year }

journal.window.home.week.unreadable.current = non è stato possibile leggere{ $slot3 }la settimana del{ $slot1 }{ $day }{ $slot2 }{ $month }.

journal.window.home.week.unreadable.with.year = non è stato possibile leggere la settimana del{ $slot1 }{ $day }{ $slot2 }{ $month }{ $slot3 }{ $year }.

journal.window.home.welcome.first.week.framing = gran parte di ciò che il tuo diario conserva diventa utile dopo circa una settimana, quando ha raccolto abbastanza delle tue giornate da mostrare cosa si ripete. per ora, ecco cosa succede già:

journal.window.home.window.explanation.backup.status.is.unavailable.right.now = lo stato del backup non è disponibile adesso.

journal.window.home.window.explanation.choose.where.the.thinking.happens = scegli dove avviene il ragionamento

journal.window.home.window.explanation.couldn.t.bring.this.back.nothing = non è stato possibile mostrarlo di nuovo. non è cambiato niente.

journal.window.home.window.explanation.couldn.t.leave.this.out.nothing = non è stato possibile lasciarlo fuori. non è cambiato niente.

journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last = non è stato possibile aggiornare il racconto. vedi l'ultimo stato noto.

journal.window.home.window.explanation.couldn.t.refresh.service.status.showing = non è stato possibile aggiornare lo stato del servizio. si mostra l'ultimo stato noto.

journal.window.home.window.explanation.finish.setting.up.confidential.processing = finisci di configurare l'elaborazione confidenziale

journal.window.home.window.explanation.finish.setting.up.local.thinking = finisci di configurare il ragionamento in locale

journal.window.home.window.explanation.finish.setting.up.your.own.model = finisci di configurare il tuo modello

journal.window.home.window.explanation.queued.work.status.is.unavailable.right = lo stato del lavoro in coda non è disponibile in questo momento.

journal.window.home.window.explanation.reload.to.try.again = ricarica per riprovare.

journal.window.home.window.explanation.service.status.is.unavailable.right.now = lo stato del servizio non è disponibile in questo momento.

journal.window.home.window.explanation.this.is.where.your.day.comes = qui ritrovi la tua giornata: il racconto di cosa è successo, con le persone e le cose che ne hanno fatto parte. le sezioni compaiono man mano che ciò che condividi con l'app di solstone arriva nel tuo diario.

journal.window.home.window.explanation.time.in.each.facet = tempo in ogni faccetta

journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing = il riepilogo di ieri compare qui quando l'elaborazione confidenziale è configurata.

journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking = il riepilogo di ieri compare qui quando il ragionamento in locale è configurato.

journal.window.home.window.explanation.yesterday.shows.here.once.you.choose = il riepilogo di ieri compare qui quando scegli dove avviene il ragionamento.

journal.window.home.window.explanation.yesterday.shows.here.once.your.own = qui vedrai il riepilogo di ieri quando il tuo modello sarà configurato.

journal.window.home.window.explanation.yesterday.shows.here.the.morning.after = qui vedrai il riepilogo di ieri il mattino dopo che qualcosa arriva nel tuo diario.

journal.window.home.window.explanation.your.first.day.shows.here.by = il tuo primo giorno compare qui entro le 10 di mattina, dopo la prima notte del tuo diario.

journal.window.home.window.explanation.your.journal.s.computer.can.t = il computer del tuo diario non può eseguire il ragionamento in locale

journal.window.items.import.generic = file importati

journal.window.items.photo.untitled = foto

journal.window.items.reader.open.photo.day = apri questo giorno

journal.window.loading.activities = caricamento delle attività…

journal.window.loading.agents = caricamento degli agenti in corso…

journal.window.loading.backup = caricamento del backup…

journal.window.loading.day = caricamento del giorno…

journal.window.loading.entities = caricamento delle entità…

journal.window.loading.facets = caricamento delle faccette…

journal.window.loading.health = caricamento dello stato…

journal.window.loading.home = caricamento della tua giornata…

journal.window.loading.import = caricamento delle importazioni…

journal.window.loading.map = caricamento della mappa…

journal.window.loading.more = caricamento di altro…

journal.window.loading.network = caricamento dei dispositivi in corso…

journal.window.loading.profile = caricamento del profilo…

journal.window.loading.records = caricamento dei registri…

journal.window.loading.search = caricamento della ricerca…

journal.window.loading.settings = caricamento delle impostazioni…

journal.window.loading.sources = caricamento delle fonti…

journal.window.loading.speakers = caricamento dei parlanti in corso…

journal.window.loading.stats = caricamento delle statistiche…

journal.window.loading.support = caricamento del supporto…

journal.window.loading.thinking = caricamento delle impostazioni di ragionamento…

journal.window.loading.transcripts = caricamento delle trascrizioni…

journal.window.loading.year = caricamento dell'anno…

journal.window.more.agents.count = { $quantity ->
    [one] { $count } connesso
    [many] { $count } connessi
   *[other] { $count } connessi
}

journal.window.more.coverage.start = dal { $date }

journal.window.more.entities.count = { $quantity ->
    [one] { $count } conservata
    [many] { $count } conservate
   *[other] { $count } conservate
}

journal.window.more.field.label.filter.views = filtra le viste

journal.window.more.field.placeholder.type.to.filter.views = digita per filtrare le viste

journal.window.more.group.runs = come funziona

journal.window.more.group.shape = ciò a cui dai forma

journal.window.more.imports.count = { $quantity ->
    [one] 1 importazione
    [many] { $count } di importazioni
   *[other] { $count } importazioni
}

journal.window.more.page.heading.more = altro

journal.window.more.review.count = { $quantity ->
    [one] { $count } da rivedere
    [many] { $count } da rivedere
   *[other] { $count } da rivedere
}

journal.window.more.suggestions.pending = { $count }{ $slot1 }da rivedere

journal.window.more.text.no.devices.yet = ancora nessun dispositivo

journal.window.more.text.none.yet = ancora niente

journal.window.more.text.not.set.up.yet = non ancora configurato

journal.window.more.text.nothing.to.review = niente da rivedere

journal.window.more.text.nothing.yet = ancora niente

journal.window.more.tooltip.always.in.the.side.rail = sempre nella barra laterale

journal.window.more.visible.text.couldn.t.save.that.try.again = non è stato possibile salvare. riprova.

journal.window.more.visible.text.every.view.your.journal.has.what = ogni vista del tuo diario: cosa mostra ciascuna, e da dove arrivano i suoi contenuti.

journal.window.more.visible.text.no.views.match.that = nessuna vista corrisponde a quello.

journal.window.more.window.explanation.fix.and.tidy.what.it.keeps = sistema e riordina ciò che conserva

journal.window.more.window.explanation.set.it.up.and.keep.it = configuralo e mantienilo in esecuzione

journal.window.more.window.explanation.what.your.journal.keeps = ciò che il tuo diario conserva

journal.window.more.window.explanation.your.days.as.your.journal.holds = i tuoi giorni, come li tiene il tuo diario

journal.window.search.agent.action = azione

journal.window.search.agent.activity = attività

journal.window.search.agent.audio = audio

journal.window.search.agent.audio.transcript = trascrizione dell'audio

journal.window.search.agent.body = corpo

journal.window.search.agent.brief = sintesi

journal.window.search.agent.browser = browser

journal.window.search.agent.calendar = calendario

journal.window.search.agent.conversation.transcript = trascrizione della conversazione

journal.window.search.agent.describe = descrizione

journal.window.search.agent.desktop.activity = attività sul desktop

journal.window.search.agent.document.transcript = trascrizione del documento

journal.window.search.agent.documents = documenti

journal.window.search.agent.entity.attached = dalle persone e dai progetti del tuo diario

journal.window.search.agent.entity.detected = dalle persone e dai progetti del tuo diario

journal.window.search.agent.event = evento

journal.window.search.agent.event.transcript = trascrizione dell'evento

journal.window.search.agent.flow = flusso

journal.window.search.agent.granola = granola

journal.window.search.agent.image.transcript = trascrizione dell'immagine

journal.window.search.agent.import = importazione

journal.window.search.agent.imported = importato

journal.window.search.agent.location = posizione

journal.window.search.agent.memory = ricordo

journal.window.search.agent.morning.briefing = riepilogo del mattino

journal.window.search.agent.note.transcript = trascrizione della nota

journal.window.search.agent.objects = oggetti

journal.window.search.agent.observation = dalle persone e dai progetti del tuo diario

journal.window.search.agent.possible.names = nomi possibili

journal.window.search.agent.protected.video = video protetto

journal.window.search.agent.pulse = riepilogo

journal.window.search.agent.reflection = riflessione

journal.window.search.agent.screen = schermo

journal.window.search.agent.screen.text = testo dello schermo

journal.window.search.agent.screenshot.transcript = trascrizione dello screenshot

journal.window.search.agent.sense = analisi del segmento

journal.window.search.agent.session.review = revisione della sessione

journal.window.search.agent.story = racconto

journal.window.search.agent.topics = argomenti

journal.window.search.count.results.across.days = { $match_quantity ->
    [one] { $day_quantity ->
        [one] { $match_count } corrispondenza in { $day_count } giorno.
        [many] { $match_count } corrispondenza in { $day_count } di giorni.
       *[other] { $match_count } corrispondenza in { $day_count } giorni.
    }
    [many] { $day_quantity ->
        [one] { $match_count } di corrispondenze in { $day_count } giorno.
        [many] { $match_count } di corrispondenze in { $day_count } di giorni.
       *[other] { $match_count } di corrispondenze in { $day_count } giorni.
    }
   *[other] { $day_quantity ->
        [one] { $match_count } corrispondenze in { $day_count } giorno.
        [many] { $match_count } corrispondenze in { $day_count } di giorni.
       *[other] { $match_count } corrispondenze in { $day_count } giorni.
    }
}

journal.window.search.count.results.shown.for.day = { $match_quantity ->
    [one] { $shown_quantity ->
        [one] miglior risultato del giorno: { $shown_count } su { $match_count }.
        [many] migliori risultati del giorno: { $shown_count } su { $match_count }.
       *[other] migliori risultati del giorno: { $shown_count } su { $match_count }.
    }
    [many] { $shown_quantity ->
        [one] miglior risultato del giorno: { $shown_count } su { $match_count }.
        [many] migliori risultati del giorno: { $shown_count } su { $match_count }.
       *[other] migliori risultati del giorno: { $shown_count } su { $match_count }.
    }
   *[other] { $shown_quantity ->
        [one] miglior risultato del giorno: { $shown_count } su { $match_count }.
        [many] migliori risultati del giorno: { $shown_count } su { $match_count }.
       *[other] migliori risultati del giorno: { $shown_count } su { $match_count }.
    }
}

journal.window.search.date.from = da

journal.window.search.date.invalid = scegli una data di fine uguale o successiva alla data di inizio.

journal.window.search.date.range = intervallo di date

journal.window.search.date.through = fino a

journal.window.search.entry.close = chiudi l'elemento

journal.window.search.entry.loading = caricamento dell'elemento…

journal.window.search.entry.open = leggi di più

journal.window.search.entry.reindexed = questo file è stato indicizzato di nuovo dopo la tua ricerca, quindi potrebbe non corrispondere al risultato

journal.window.search.entry.stored.record = il registro salvato

journal.window.search.glow.label = glow
journal.window.search.glow.modality.front = fotocamera anteriore
journal.window.search.glow.modality.rear = fotocamera posteriore
journal.window.search.glow.modality.typed = digitato
journal.window.search.glow.open = apri il glow
journal.window.search.heading = cerca nel tuo diario

journal.window.search.hit.names = nomi

journal.window.search.link.agents = apri negli agenti

journal.window.search.link.day = apri quel giorno →

journal.window.search.link.entity = apri l'entità

journal.window.search.link.map = apri sulla mappa

journal.window.search.link.transcript = apri in ricordi

journal.window.search.link.week = apri quella settimana →

journal.window.search.message.assistant = Assistente

journal.window.search.message.everyone = tutti

journal.window.search.message.meta = { $sender } a { $recipients }

journal.window.search.message.unknown = Sconosciuto

journal.window.search.message.you = tu

journal.window.search.paging.accessible.name = pagine dei risultati di ricerca

journal.window.search.paging.day = altri risultati di questo giorno

journal.window.search.paging.first = torna ai primi risultati

journal.window.search.paging.newer = giorni più recenti con risultati

journal.window.search.paging.older = giorni meno recenti con risultati

journal.window.search.query.label = parole o frase

journal.window.search.query.placeholder = cosa vorresti trovare?

journal.window.search.query.submit = cerca

journal.window.search.response.agent.name = il nome dell'agente non può essere vuoto né contenere un percorso

journal.window.search.response.date.format = { $field }{ $slot1 }deve essere { $slot2 }

journal.window.search.response.date.real = { $field }{ $slot1 }deve essere una data valida

journal.window.search.response.date.reverse = { $slot1 } deve essere <= { $slot2 }

journal.window.search.response.day.format = { $slot1 } deve essere { $slot2 }

journal.window.search.response.entry.absent = questo elemento non è più indicizzato. cerca di nuovo per aggiornare i risultati.

journal.window.search.response.entry.invalid = riferimento non valido all'elemento

journal.window.search.response.entry.large = questo elemento è troppo lungo da mostrare qui.

journal.window.search.response.file.not.found = quel file non è disponibile.

journal.window.search.response.file.read.failed = non è stato possibile leggere quel file.

journal.window.search.response.filter.agent = non esiste un agente di nome{ $slot1 }{ $name }. agenti:{ $slot2 }{ $available }

journal.window.search.response.filter.facet = non esiste una faccetta di nome{ $slot1 }{ $name }. faccette:{ $slot2 }{ $available }

journal.window.search.response.index.read.detail = non è stato possibile leggere l'indice di ricerca. riprova.

journal.window.search.response.invalid.day = non è stato possibile usare quel giorno.

journal.window.search.response.invalid.path = non è stato possibile usare quel percorso.

journal.window.search.response.invalid.value = non è stato possibile usare uno di quei valori.

journal.window.search.response.read.agent.absent = non è stato trovato nessun output di quel tipo per quel giorno

journal.window.search.response.read.bound = { $slot1 } deve essere { $slot2 } per le letture { $slot3 }

journal.window.search.response.read.entity = i risultati dell'entità non hanno un file da leggere

journal.window.search.response.read.entry.fields = un elemento indicizzato richiede { $slot1 }, { $slot2 } e { $slot3 } dallo stesso risultato di ricerca

journal.window.search.response.read.failed = non è stato possibile leggere il file del diario

journal.window.search.response.read.file.absent = file del diario non trovato

journal.window.search.response.read.mixed.entry = un elemento indicizzato non può essere combinato con { $slot1 }, { $slot2 } o { $slot3 }

journal.window.search.response.read.mixed.file = { $slot1 } non può essere combinato con { $slot2 }, { $slot3 } o { $slot4 }

journal.window.search.response.read.required = { $slot1 } o { $slot2 } è richiesto

journal.window.search.response.read.suffix = rimuovi il suffisso { $slot1 } del risultato di ricerca prima di leggere un percorso

journal.window.search.response.search.failed = non è stato possibile cercare nel tuo diario in questo momento.

journal.window.search.response.segment.invalid = chiave del segmento non valida

journal.window.search.status.details = dettagli

journal.window.search.status.empty.query = digita una parola o una frase per cercare nel tuo diario.

journal.window.search.status.entry.failed = non è stato possibile aprire questo elemento.{ $slot1 }{ $detail }

journal.window.search.status.entry.failure.details = non è stato possibile aprire questo elemento. { $detail } { $diagnostic }

journal.window.search.status.entry.failure.retry = non è stato possibile aprire questo elemento. riprova.

journal.window.search.status.entry.failure.retry.diagnostic = non è stato possibile aprire questo elemento. riprova. { $diagnostic }

journal.window.search.status.failure.index.absent = non è stato possibile cercare nel tuo diario: il tuo diario non ha ancora un indice di ricerca.

journal.window.search.status.failure.index.empty = non è stato possibile cercare nel tuo diario: non c'è ancora niente nell'indice.

journal.window.search.status.failure.index.locked = non è stato possibile cercare nel tuo diario: l'indice di ricerca è occupato in questo momento.

journal.window.search.status.failure.index.unreadable = non è stato possibile cercare nel tuo diario: non è stato possibile leggere l'indice di ricerca.

journal.window.search.status.failure.retry = non è stato possibile cercare nel tuo diario. riprova.

journal.window.search.status.index.rebuilding = l'indice si sta ricostruendo. per ora potrebbero mancare i giorni meno recenti.

journal.window.search.status.initial = cerca in tutto il tuo diario. usa le virgolette per una "frase esatta" o restringi le date qui sopra per risultati più rapidi.

journal.window.search.status.loading = ricerca nel tuo diario in corso…

journal.window.search.status.narrow = aggiungi parole per restringere queste corrispondenze.

journal.window.search.status.none = nessuna corrispondenza. prova con meno parole o un intervallo di date più ampio.

journal.window.search.status.progress = ricerca ancora in corso…{ $slot1 }{ $seconds }{ $slot2 }s.

journal.window.search.status.progress.all.days = ricerca ancora in corso…{ $slot1 }{ $seconds }{ $slot2 }s. un solo giorno di solito è molto più veloce.

journal.window.search.status.relaxed = nessun risultato per la ricerca esatta. questi risultati vengono da una ricerca più ampia.

journal.window.search.status.retry = riprova

journal.window.search.status.search.failed.other = non è stato possibile cercare nel tuo diario.{ $slot1 }{ $detail }

journal.window.shared.api.authentication.required = Autenticazione richiesta

journal.window.shared.api.malformed.response = Risposta del server non valida

journal.window.shared.api.request.failed = non ha funzionato. riprova tra un momento.

journal.window.shared.api.request.failed.http = Richiesta non riuscita (HTTP{ $slot1 }{ $http_status })

journal.window.shared.api.window.explanation.couldn.t.finish.that.request = non è stato possibile completare la richiesta.

journal.window.shared.app.disclosure.label.show.details = mostra i dettagli

journal.window.shared.app.label.try.now = Prova ora

journal.window.shared.app.notice.background.task = compito in secondo piano di{ $slot1 }{ $app_name }

journal.window.shared.app.notification.segments = { $count }{ $slot1 }segmenti

journal.window.shared.app.notification.title = Notifica

journal.window.shared.app.request.failed = non ha funzionato. riprova tra un momento.

journal.window.shared.write.unconfirmed = non è stato possibile confermare una tua modifica. forse è già stata eseguita, quindi controlla prima di riprovare.

journal.window.shared.write.not.sent = una tua modifica non è stata salvata. riprova.

journal.window.shared.write.again.question = forse una modifica precedente qui è già stata eseguita, o potrebbe ancora esserlo. fare comunque la nuova modifica?

journal.window.shared.write.again.action = fai la nuova modifica

journal.window.shared.app.visible.text.click.to.copy = (clicca per copiare)

journal.window.shared.app.visible.text.copied = (copiato)

journal.window.shared.app.visible.text.reason.code = codice del motivo:

journal.window.shared.app.visible.text.reference = riferimento:

journal.window.shared.app.visible.text.server.reason = Motivo del server:

journal.window.shared.app.visible.text.still.working = ancora in corso…

journal.window.shared.app.visible.text.time = ora:

journal.window.shared.app.window.explanation.also.remove.it.from.your.backups = rimuovilo anche dai tuoi backup

journal.window.shared.app.window.explanation.also.remove.them.from.your.backups = rimuovili anche dai tuoi backup

journal.window.shared.app.window.explanation.backup.is.paused.so.this.happens = il backup è in pausa, quindi questo avviene quando lo riprendi.

journal.window.shared.app.window.explanation.couldn.t.load.this.section = non è stato possibile caricare questa sezione

journal.window.shared.app.window.explanation.couldn.t.reach.your.journal.some = connessione al tuo diario non riuscita. alcuni aggiornamenti in secondo piano sono in pausa.

journal.window.shared.app.window.explanation.reload.to.try.again = ricarica per riprovare.

journal.window.shared.app.window.explanation.removing.it.from.your.backups.next = verrà rimosso dai tuoi backup come prossimo passo.

journal.window.shared.app.window.explanation.removing.it.from.your.backups.once = verrà rimosso dai tuoi backup quando riprenderai il backup.

journal.window.shared.app.window.explanation.removing.them.from.your.backups.next = verranno rimossi dai tuoi backup come prossimo passo.

journal.window.shared.app.window.explanation.removing.them.from.your.backups.once = verranno rimossi dai tuoi backup quando riprenderai il backup.

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a = se ripristini il tuo diario da un backup, non lo ritroverai. i tuoi backup restano, con tutto il resto.

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a.variant2 = se ripristini il tuo diario da un backup, non li ritroverai. i tuoi backup restano, con tutto il resto.

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your = il tuo diario non ha potuto controllare i backup proprio ora, quindi li lascia come sono. per rimuoverlo anche dai backup, aspetta e cancellalo più tardi.

journal.window.shared.console.link.message.count = { $quantity ->
    [one] messaggio di sistema ({ $count })
    [many] messaggi di sistema ({ $count })
   *[other] messaggi di sistema ({ $count })
}

journal.window.shared.console.link.unread.count = { $quantity ->
    [one] messaggi di sistema, { $count } non letto
    [many] messaggi di sistema, { $count } non letti
   *[other] messaggi di sistema, { $count } non letti
}

journal.window.shared.console.snapshot.message.count = { $quantity ->
    [one] istantanea di { $count } messaggio di sistema
    [many] istantanea di { $count } di messaggi di sistema
   *[other] istantanea di { $count } messaggi di sistema
}

journal.window.shared.date.format.day.time = { $day },{ $slot1 }{ $time }

journal.window.shared.date.format.duration.hour.and.minute.count = { $quantity ->
    [one] { $hours } h { $minutes_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
    [many] { $hours } h { $minutes_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
   *[other] { $hours } h { $minutes_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
}

journal.window.shared.date.format.duration.hour.count = { $quantity ->
    [one] { $hours } h
    [many] { $hours } h
   *[other] { $hours } h
}

journal.window.shared.date.format.duration.minute.and.second.count = { $quantity ->
    [one] { $minutes } min { $seconds_quantity ->
        [one] { $seconds } s
        [many] { $seconds } s
       *[other] { $seconds } s
    }
    [many] { $minutes } min { $seconds_quantity ->
        [one] { $seconds } s
        [many] { $seconds } s
       *[other] { $seconds } s
    }
   *[other] { $minutes } min { $seconds_quantity ->
        [one] { $seconds } s
        [many] { $seconds } s
       *[other] { $seconds } s
    }
}

journal.window.shared.date.format.duration.minute.count = { $quantity ->
    [one] { $minutes } min
    [many] { $minutes } min
   *[other] { $minutes } min
}

journal.window.shared.date.format.duration.second.count = { $quantity ->
    [one] { $seconds } s
    [many] { $seconds } s
   *[other] { $seconds } s
}

journal.window.shared.date.format.duration.unavailable = durata non disponibile

journal.window.shared.date.format.import.audio = audio

journal.window.shared.date.format.import.document = documenti

journal.window.shared.date.format.import.ics = calendario

journal.window.shared.date.format.import.image = immagini

journal.window.shared.date.format.import.journal.archive = un altro diario

journal.window.shared.date.format.import.obsidian = note

journal.window.shared.date.format.imported.source.label = { $source_name }{ $slot1 }· importato

journal.window.shared.date.format.lane.byo = il tuo modello

journal.window.shared.date.format.lane.default = elaborazione

journal.window.shared.date.format.lane.local = ragionamento in locale

journal.window.shared.date.format.lane.spp = elaborazione confidenziale

journal.window.shared.date.format.months.since.apr = apr

journal.window.shared.date.format.months.since.aug = ago

journal.window.shared.date.format.months.since.dec = dic

journal.window.shared.date.format.months.since.feb = feb

journal.window.shared.date.format.months.since.jan = gen

journal.window.shared.date.format.months.since.jul = lug

journal.window.shared.date.format.months.since.jun = giu

journal.window.shared.date.format.months.since.mar = mar

journal.window.shared.date.format.months.since.may = mag

journal.window.shared.date.format.months.since.nov = nov

journal.window.shared.date.format.months.since.oct = ott

journal.window.shared.date.format.months.since.sep = set

journal.window.shared.date.format.source.browser = il tuo browser

journal.window.shared.date.format.source.phone = il tuo telefono

journal.window.shared.date.format.source.terminal = il tuo terminale

journal.window.shared.date.format.source.unknown = fonte sconosciuta

journal.window.shared.date.format.source.watch = il tuo orologio

journal.window.shared.date.format.time.unavailable = ora non disponibile

journal.window.shared.date.nav.accessible.name.change.date.level = cambia la scala temporale

journal.window.shared.date.nav.accessible.name.go.to.today = vai a oggi

journal.window.shared.date.nav.accessible.name.next = avanti

journal.window.shared.date.nav.accessible.name.next.day = giorno successivo

journal.window.shared.date.nav.accessible.name.previous = precedente

journal.window.shared.date.nav.accessible.name.previous.day = giorno precedente

journal.window.shared.date.nav.cell.date.and.count = { $day_label }, { $quantity_label }

journal.window.shared.date.nav.days.counting = conteggio dei giorni ancora in corso…

journal.window.shared.date.nav.days.loading = caricamento dei giorni…

journal.window.shared.date.nav.index.failed.day.count = { $quantity ->
    [one] non è stato possibile contare 1 giorno. si sta ancora provando.
    [many] non è stato possibile contare { $count } di giorni. si sta ancora provando.
   *[other] non è stato possibile contare { $count } giorni. si sta ancora provando.
}

journal.window.shared.date.nav.months.label.april = Aprile

journal.window.shared.date.nav.months.label.august = Agosto

journal.window.shared.date.nav.months.label.december = Dicembre

journal.window.shared.date.nav.months.label.february = Febbraio

journal.window.shared.date.nav.months.label.january = Gennaio

journal.window.shared.date.nav.months.label.july = Luglio

journal.window.shared.date.nav.months.label.june = Giugno

journal.window.shared.date.nav.months.label.march = Marzo

journal.window.shared.date.nav.months.label.may = Maggio

journal.window.shared.date.nav.months.label.november = Novembre

journal.window.shared.date.nav.months.label.october = Ottobre

journal.window.shared.date.nav.months.label.september = Settembre

journal.window.shared.date.nav.months.loading = caricamento dei mesi…

journal.window.shared.date.nav.visible.text.pick.a.day = scegli un giorno

journal.window.shared.date.nav.visible.text.today = oggi

journal.window.shared.date.nav.visible.text.try.again = riprova

journal.window.shared.date.nav.week.current = Questa settimana

journal.window.shared.date.nav.week.headline.month.day = settimana del{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.shared.date.nav.week.option.month.day = settimana del{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.shared.date.nav.week.previous = La settimana scorsa

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.days.have = non è stato possibile caricare l'elenco dei giorni con contenuti.

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.months.have = non è stato possibile caricare l'elenco dei mesi con contenuti.

journal.window.shared.day.grid.calendar.year = calendario{ $slot1 }{ $year }

journal.window.shared.day.grid.cell.date.and.count = { $day_label }: { $quantity_label }

journal.window.shared.day.grid.cell.date.and.pending.count = { $day_label }: { $quantity_label }, in attesa di aggregazione

journal.window.shared.day.grid.range.cleared = selezione dell'intervallo rimossa

journal.window.shared.day.grid.visible.text.less = meno

journal.window.shared.day.grid.visible.text.more = più

journal.window.shared.day.grid.visible.text.none = nessuno

journal.window.shared.day.grid.visible.text.open = apri →

journal.window.shared.day.grid.visible.text.pending.rollup = in attesa di aggregazione

journal.window.shared.day.grid.visible.text.yes = sì

journal.window.shared.diagnostic.console.reason.code = codice del motivo

journal.window.shared.diagnostic.console.server.reason = Motivo del server

journal.window.shared.diagnostic.console.visible.text.http = · HTTP

journal.window.shared.error.handler.window.explanation.couldn.t.load.part.of.this = non è stato possibile caricare una parte di questa pagina.

journal.window.shared.error.handler.window.explanation.navigation.aborted.a.read = la navigazione ha interrotto una lettura:

journal.window.shared.error.handler.window.explanation.something.on.this.page.didn.t = qualcosa in questa pagina non ha funzionato.

journal.window.shared.gate.drawer.audio.recordings.count = { $quantity ->
    [one] registrazione con audio: { $count }
    [many] registrazioni con audio: { $count }
   *[other] registrazioni con audio: { $count }
}

journal.window.shared.gate.drawer.manual.tags.count = { $quantity ->
    [one] frase che hai insegnato: { $count }
    [many] frasi che hai insegnato: { $count }
   *[other] frasi che hai insegnato: { $count }
}

journal.window.shared.gate.drawer.median.length = durata mediana

journal.window.shared.gate.drawer.open.label = perché non è ancora pronto?

journal.window.shared.gate.drawer.statement.median.required.seconds = durata mediana della frase { $observed } s, servono { $minimum } s

journal.window.shared.gate.drawer.statement.median.seconds = durata mediana della frase { $observed } s

journal.window.shared.gate.drawer.statement.median.unavailable = durata mediana della frase n/d

journal.window.shared.gate.drawer.statement.median.unavailable.required.seconds = durata mediana della frase n/d, servono { $minimum } s

journal.window.shared.gate.drawer.statements.observed.and.required.count = { $quantity ->
    [one] { $observed } frase più lunga finora, { $minimum_quantity ->
        [one] ne serve { $minimum }
        [many] ne servono { $minimum }
       *[other] ne servono { $minimum }
    }
    [many] { $observed } di frasi più lunghe finora, { $minimum_quantity ->
        [one] ne serve { $minimum }
        [many] ne servono { $minimum }
       *[other] ne servono { $minimum }
    }
   *[other] { $observed } frasi più lunghe finora, { $minimum_quantity ->
        [one] ne serve { $minimum }
        [many] ne servono { $minimum }
       *[other] ne servono { $minimum }
    }
}

journal.window.shared.gate.drawer.statements.observed.count = { $quantity ->
    [one] { $observed } frase più lunga finora
    [many] { $observed } di frasi più lunghe finora
   *[other] { $observed } frasi più lunghe finora
}

journal.window.shared.gate.drawer.threshold = minimo richiesto: { $threshold }

journal.window.shared.gate.drawer.window.explanation.pick.longer.statements.when.you.teach = scegli frasi più lunghe quando insegni al diario la tua voce.

journal.window.shared.gate.drawer.window.explanation.pick.statements.where.only.you.are = scegli frasi in cui parli solo tu.

journal.window.shared.gate.drawer.window.explanation.teach.a.few.more.of.your = insegna ancora qualche frase più lunga.

journal.window.shared.gate.drawer.window.explanation.voice.pattern.is.still.too.spread = il pattern vocale è ancora troppo variabile

journal.window.shared.gate.drawer.window.explanation.you.ve.taught.enough.to.save = hai insegnato abbastanza per salvare la tua voce.

journal.window.shared.import.item.dated.label = { $label } · { $date }

journal.window.shared.entity.type.person = persona

journal.window.shared.entity.type.company = organizzazione

journal.window.shared.entity.type.project = progetto

journal.window.shared.entity.type.tool = strumento

journal.window.shared.entity.type.place = luogo

journal.window.shared.entity.type.other = altro

journal.window.shared.import.item.kind.conversation = conversazione

journal.window.shared.import.item.kind.document = documento

journal.window.shared.import.item.kind.messages = messaggi

journal.window.shared.import.item.kind.note = nota

journal.window.shared.import.item.kind.photo = foto

journal.window.shared.import.item.kind.screenshot = screenshot

journal.window.shared.import.item.kind.social = social media

journal.window.shared.import.item.kind.transcript = trascrizione

journal.window.shared.import.item.label = { $kind } · { $source }

journal.window.shared.import.item.source.chatgpt = ChatGPT

journal.window.shared.import.item.source.claude = Claude

journal.window.shared.import.item.source.evernote = Evernote

journal.window.shared.import.item.source.facebook = Facebook

journal.window.shared.import.item.source.gemini = Gemini

journal.window.shared.import.item.source.imported = da un'importazione

journal.window.shared.import.item.source.obsidian = Obsidian

journal.window.shared.import.item.source.pdf = PDF

journal.window.shared.import.item.text.unavailable = nessun testo disponibile

journal.window.shared.mount.workspace.button.label.try.again = riprova

journal.window.shared.mount.workspace.section.heading.couldn.t.load.this.section = non è stato possibile caricare questa sezione

journal.window.shared.move.opening.view = apertura della vista { $view }…

journal.window.shared.move.opening.place = apertura in corso: { $place }…

journal.window.shared.move.failed.view = non è stato possibile aprire la vista { $view }

journal.window.shared.move.failed.place = non è stato possibile aprire { $place }

journal.window.shared.move.reload.question = il tuo diario è stato aggiornato, quindi la pagina si ricaricherà se apri questa vista. tutto ciò che non è salvato qui andrà perso. aprire comunque?

journal.window.shared.move.reload.action = apri

journal.window.shared.change.not.saved = non è andato a buon fine. rifallo quando il tuo diario sarà connesso.


journal.window.shared.question.visible.text.cancel = annulla

journal.window.shared.question.visible.text.name = nome

journal.window.shared.report.error.journal.version = diario{ $slot1 }{ $version }

journal.window.shared.report.error.status.text.your.versions = le tue versioni

journal.window.shared.report.error.window.explanation.nothing.leaves.this.journal.until.you = non esce niente da questo diario finché non invii il modulo sul sito di supporto.

journal.window.shared.shell.boot.accessible.name.about = informazioni

journal.window.shared.shell.boot.accessible.name.connecting = connessione in corso

journal.window.shared.shell.boot.button.label.try.again = riprova

journal.window.shared.shell.boot.section.heading.couldn.t.load.this.section = non è stato possibile caricare questa sezione

journal.window.shared.shell.boot.tooltip.connecting = connessione in corso

journal.window.shared.shell.boot.visible.text.more = altro

journal.window.shared.shell.boot.visible.text.reload.to.try.again = ricarica per riprovare.

journal.window.shared.shell.boot.window.explanation.no.system.messages.this.session = nessun messaggio di sistema in questa sessione.

journal.window.shared.shell.boot.window.explanation.sending.reports.is.off = l'invio delle segnalazioni è disattivato.

journal.window.shared.status.pane.accessible.label.browser.notifications.enabled = notifiche del browser attive

journal.window.shared.status.pane.accessible.label.enable.browser.notifications = attiva le notifiche del browser

journal.window.shared.status.pane.accessible.label.notifications.blocked.update.in.browser.settings = notifiche bloccate. modificale nelle impostazioni del browser

journal.window.shared.status.pane.age.elapsed.day = { $quantity ->
    [one] { $count } giorno fa
    [many] { $count } di giorni fa
   *[other] { $count } giorni fa
}

journal.window.shared.status.pane.age.elapsed.hour = { $quantity ->
    [one] { $count } ora fa
    [many] { $count } di ore fa
   *[other] { $count } ore fa
}

journal.window.shared.status.pane.age.elapsed.minute = { $quantity ->
    [one] { $count } minuto fa
    [many] { $count } di minuti fa
   *[other] { $count } minuti fa
}

journal.window.shared.status.pane.age.elapsed.month = { $quantity ->
    [one] { $count } mese fa
    [many] { $count } di mesi fa
   *[other] { $count } mesi fa
}

journal.window.shared.status.pane.age.elapsed.second = { $quantity ->
    [one] { $count } secondo fa
    [many] { $count } di secondi fa
   *[other] { $count } secondi fa
}

journal.window.shared.status.pane.age.elapsed.week = { $quantity ->
    [one] { $count } settimana fa
    [many] { $count } di settimane fa
   *[other] { $count } settimane fa
}

journal.window.shared.status.pane.automatic.decline = no grazie

journal.window.shared.status.pane.automatic.enable = attiva

journal.window.shared.status.pane.automatic.held = aggiornamenti bloccati

journal.window.shared.status.pane.automatic.installs = si installa automaticamente

journal.window.shared.status.pane.automatic.paused = gli aggiornamenti automatici si sono fermati dopo due tentativi non riusciti.

journal.window.shared.status.pane.automatic.retry = riprova

journal.window.shared.status.pane.automatic.updates = si aggiorna automaticamente

journal.window.shared.status.pane.capture.device.attention = { $device } richiede attenzione

journal.window.shared.status.pane.capture.last.reached.day = ciò che aggiunge non è arrivato nel tuo diario dal { $since_day }.

journal.window.shared.status.pane.capture.more.need.attention = { $quantity ->
    [one] e { $count } altro richiede attenzione
    [many] e { $count } di altri richiedono attenzione
   *[other] e { $count } altri richiedono attenzione
}

journal.window.shared.status.pane.capture.rejected.upload.count = { $quantity ->
    [one] 1 caricamento respinto.
    [many] { $count } di caricamenti respinti.
   *[other] { $count } caricamenti respinti.
}

journal.window.shared.status.pane.connected.elapsed.day = { $quantity ->
    [one] connesso da { $count } giorno
    [many] connesso da { $count } di giorni
   *[other] connesso da { $count } giorni
}

journal.window.shared.status.pane.connected.elapsed.hour = { $quantity ->
    [one] connesso da { $count } ora
    [many] connesso da { $count } di ore
   *[other] connesso da { $count } ore
}

journal.window.shared.status.pane.connected.elapsed.minute = { $quantity ->
    [one] connesso da { $count } minuto
    [many] connesso da { $count } di minuti
   *[other] connesso da { $count } minuti
}

journal.window.shared.status.pane.connected.elapsed.month = { $quantity ->
    [one] connesso da { $count } mese
    [many] connesso da { $count } di mesi
   *[other] connesso da { $count } mesi
}

journal.window.shared.status.pane.connected.elapsed.second = { $quantity ->
    [one] connesso da { $count } secondo
    [many] connesso da { $count } di secondi
   *[other] connesso da { $count } secondi
}

journal.window.shared.status.pane.connected.elapsed.week = { $quantity ->
    [one] connesso da { $count } settimana
    [many] connesso da { $count } di settimane
   *[other] connesso da { $count } settimane
}

journal.window.shared.status.pane.connection.just.now = connesso proprio ora

journal.window.shared.status.pane.rejected.elapsed.day = { $quantity ->
    [one] ultimo rifiuto { $count } giorno fa
    [many] ultimo rifiuto { $count } di giorni fa
   *[other] ultimo rifiuto { $count } giorni fa
}

journal.window.shared.status.pane.rejected.elapsed.hour = { $quantity ->
    [one] ultimo rifiuto { $count } ora fa
    [many] ultimo rifiuto { $count } di ore fa
   *[other] ultimo rifiuto { $count } ore fa
}

journal.window.shared.status.pane.rejected.elapsed.minute = { $quantity ->
    [one] ultimo rifiuto { $count } minuto fa
    [many] ultimo rifiuto { $count } di minuti fa
   *[other] ultimo rifiuto { $count } minuti fa
}

journal.window.shared.status.pane.rejected.elapsed.month = { $quantity ->
    [one] ultimo rifiuto { $count } mese fa
    [many] ultimo rifiuto { $count } di mesi fa
   *[other] ultimo rifiuto { $count } mesi fa
}

journal.window.shared.status.pane.rejected.elapsed.second = { $quantity ->
    [one] ultimo rifiuto { $count } secondo fa
    [many] ultimo rifiuto { $count } di secondi fa
   *[other] ultimo rifiuto { $count } secondi fa
}

journal.window.shared.status.pane.rejected.elapsed.week = { $quantity ->
    [one] ultimo rifiuto { $count } settimana fa
    [many] ultimo rifiuto { $count } di settimane fa
   *[other] ultimo rifiuto { $count } settimane fa
}

journal.window.shared.status.pane.security.device.update.version = all'app di solstone su { $device_name } manca una correzione di sicurezza (aggiorna a { $fixed_version }).

journal.window.shared.status.pane.security.journal.update.version = al tuo diario manca una correzione di sicurezza (aggiorna a { $fixed_version }).

journal.window.shared.status.pane.security.restart = riavvia il tuo diario

journal.window.shared.status.pane.security.unnamed.device.update.version = all'app di solstone su uno dei tuoi dispositivi manca una correzione di sicurezza (aggiorna a { $fixed_version }).

journal.window.shared.status.pane.status.text.a.device.isn.t.reaching.your = un dispositivo non si connette al tuo diario.

journal.window.shared.status.pane.status.text.a.device.needs.attention = un dispositivo richiede attenzione

journal.window.shared.status.pane.status.text.update.or.restart.it.on.that = aggiorna o riavvia l'app sul dispositivo. Un caricamento valido rimuove l'avviso.

journal.window.shared.status.pane.tooltip.browser.notifications.enabled = notifiche del browser attive

journal.window.shared.status.pane.tooltip.enable.browser.notifications = attiva le notifiche del browser

journal.window.shared.status.pane.tooltip.notifications.blocked.update.in.browser.settings = notifiche bloccate. modificale nelle impostazioni del browser

journal.window.shared.status.pane.update.just.now = aggiornato proprio ora

journal.window.shared.status.pane.updated.elapsed.day = { $quantity ->
    [one] aggiornato { $count } giorno fa
    [many] aggiornato { $count } di giorni fa
   *[other] aggiornato { $count } giorni fa
}

journal.window.shared.status.pane.updated.elapsed.hour = { $quantity ->
    [one] aggiornato { $count } ora fa
    [many] aggiornato { $count } di ore fa
   *[other] aggiornato { $count } ore fa
}

journal.window.shared.status.pane.updated.elapsed.minute = { $quantity ->
    [one] aggiornato { $count } minuto fa
    [many] aggiornato { $count } di minuti fa
   *[other] aggiornato { $count } minuti fa
}

journal.window.shared.status.pane.updated.elapsed.month = { $quantity ->
    [one] aggiornato { $count } mese fa
    [many] aggiornato { $count } di mesi fa
   *[other] aggiornato { $count } mesi fa
}

journal.window.shared.status.pane.updated.elapsed.second = { $quantity ->
    [one] aggiornato { $count } secondo fa
    [many] aggiornato { $count } di secondi fa
   *[other] aggiornato { $count } secondi fa
}

journal.window.shared.status.pane.updated.elapsed.week = { $quantity ->
    [one] aggiornato { $count } settimana fa
    [many] aggiornato { $count } di settimane fa
   *[other] aggiornato { $count } settimane fa
}

journal.window.shared.status.pane.version.current.up.to.date = v{ $current_version } · aggiornato

journal.window.shared.status.pane.version.package.repository.link = installato da un pacchetto. per ricevere gli aggiornamenti tramite il programma di aggiornamento del sistema, aggiungi il repository di solstone: { $repository_link }

journal.window.shared.status.pane.version.unknown.up.to.date = versione sconosciuta · aggiornato

journal.window.shared.status.pane.version.update.available = v{ $current_version } · { $notice_start }aggiornamento disponibile (v{ $available_version }){ $notice_end }

journal.window.shared.status.pane.version.update.installed = v{ $current_version } · la v{ $installed_version } è installata e sarà in uso al prossimo avvio del diario

journal.window.shared.status.pane.visible.text.a.security.update.is.installed.restart = aggiornamento di sicurezza installato. riavvia il tuo diario per completarlo.

journal.window.shared.status.pane.visible.text.couldn.t.check.for.security.updates = non è stato possibile cercare aggiornamenti di sicurezza.

journal.window.shared.status.pane.visible.text.device.status.is.unavailable.right.now = lo stato del dispositivo non è disponibile in questo momento.

journal.window.shared.status.pane.visible.text.devices.are.adding.to.your.journal = i dispositivi aggiungono contenuti al tuo diario

journal.window.shared.status.pane.visible.text.hide.details = nascondi i dettagli

journal.window.shared.status.pane.visible.text.just.now = proprio ora

journal.window.shared.status.pane.visible.text.no.devices.are.running.the.solstone = nessun dispositivo esegue ancora l'app di solstone. configurane uno per avviare il tuo diario.

journal.window.shared.status.pane.visible.text.no.messages.yet = ancora nessun messaggio

journal.window.shared.status.pane.visible.text.no.notifications.held.back = nessuna notifica trattenuta

journal.window.shared.status.pane.visible.text.no.notifications.yet = ancora nessuna notifica

journal.window.shared.status.pane.visible.text.nothing.held.back.nothing.new = niente trattenuto, niente di nuovo

journal.window.shared.status.pane.visible.text.show.details = mostra i dettagli

journal.window.shared.status.pane.visible.text.solstone.app.install.linux.packages = solstone.app/install#linux-packages

journal.window.shared.status.pane.visible.text.under.a.minute = meno di un minuto

journal.window.shared.status.pane.visible.text.unknown = sconosciuta

journal.window.shared.status.pane.visible.text.view.device.health = vedi lo stato del dispositivo →

journal.window.shared.status.pane.window.explanation.a.device.hasn.t.added.to = un dispositivo non ha aggiunto nulla al tuo diario di recente.

journal.window.shared.status.pane.window.explanation.a.device.needs.attention = un dispositivo richiede attenzione

journal.window.shared.status.pane.window.explanation.installed.from.a.package.updates.come = installato da un pacchetto. gli aggiornamenti passano dal gestore del sistema.

journal.window.shared.status.pane.window.explanation.installs.on.a.connection.that.isn = si installa su una connessione che non è a consumo

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.and = una volta al giorno il tuo diario e l'app di solstone cercano una nuova versione e la installano in secondo piano. il tuo diario non si riavvia mai da solo.

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.checks = una volta al giorno il tuo diario cerca una nuova versione e la installa in secondo piano. non si riavvia mai da solo.

journal.window.shared.status.pane.window.explanation.update.your.journal.automatically = aggiornare il tuo diario automaticamente?

journal.window.shared.status.pane.window.explanation.what.it.adds.isn.t.reaching = ciò che aggiunge non arriva nel tuo diario.

journal.window.shared.websocket.label.a.device.hasn.t.added.recently = un dispositivo non ha aggiunto nulla di recente

journal.window.shared.websocket.label.a.device.needs.attention = un dispositivo richiede attenzione

journal.window.shared.websocket.label.attention = attenzione

journal.window.shared.websocket.label.can.t.confirm = impossibile confermare

journal.window.shared.websocket.label.connecting = connessione in corso

journal.window.shared.websocket.label.disconnected = disconnesso

journal.window.shared.websocket.label.going.in = ricezione in corso

journal.window.shared.websocket.label.no.devices.connected = nessun dispositivo connesso

journal.window.shared.websocket.label.reconnect.now = Riconnetti ora

journal.window.shared.websocket.label.show.details = Mostra i dettagli

journal.window.shared.websocket.message.last.reconnect.attempt.failed = l'ultimo tentativo di riconnessione non è riuscito.

journal.window.shared.websocket.message.live.updates.connected = connessione agli aggiornamenti in tempo reale attiva

journal.window.shared.websocket.message.reconnecting.some.features.may.be.delayed = riconnessione in corso. alcune funzioni possono essere in ritardo

journal.window.shared.websocket.modal.action.try.now = prova ora

journal.window.shared.websocket.modal.action.trying = tentativo in corso…

journal.window.shared.websocket.modal.helper.long = tentativi ancora in corso. controlla che il tuo diario sia in esecuzione e che la rete sia attiva.

journal.window.shared.websocket.modal.offline.helper = riproverà automaticamente quando tornerai in linea.

journal.window.shared.websocket.modal.offline.status = questo dispositivo non è in linea

journal.window.shared.websocket.modal.sr.lost = connessione persa. riconnessione al tuo diario in corso.

journal.window.shared.websocket.modal.sr.offline = questo dispositivo non è in linea. riproverà quando tornerai in linea.

journal.window.shared.websocket.modal.sr.reconnected = riconnessione al tuo diario riuscita.

journal.window.shared.websocket.modal.sr.still.trying = tentativi di riconnessione al tuo diario ancora in corso.

journal.window.shared.websocket.modal.status.trying = tentativo in corso ora · tentativo { $attempt }

journal.window.shared.websocket.modal.status.waiting = { $quantity ->
        [one] nuovo tentativo tra { $seconds } s · 1 tentativo finora
        [many] nuovo tentativo tra { $seconds } s · { $attempts } di tentativi finora
       *[other] nuovo tentativo tra { $seconds } s · { $attempts } tentativi finora
    }

journal.window.shared.websocket.modal.title = riconnessione al tuo diario in corso

journal.window.shared.websocket.reconnect.failed.history = l'ultimo tentativo di riconnessione non è riuscito. tentativi recenti: { $attempt_times }

journal.window.shared.websocket.reconnect.failed.no.history = l'ultimo tentativo di riconnessione non è riuscito. ancora nessun tentativo di riconnessione registrato.

journal.window.shared.websocket.title.connection.lost = connessione persa

journal.window.shared.websocket.title.reconnected = riconnesso

journal.window.shell.connecting = connessione in corso…

journal.window.shell.error.pinned.must.be.a.boolean = pinned deve essere un valore booleano

journal.window.shell.error.pins.request.must.be.an.object = la richiesta di fissaggio deve essere un oggetto

journal.window.shell.error.that.view.can.t.be.pinned = non è possibile fissare quella vista

journal.window.shell.error.the.pins.request.could.not.be.read = non è stato possibile leggere la richiesta di fissaggio

journal.window.shell.error.unknown.view = vista sconosciuta

journal.window.shell.error.view.must.be.a.string = view deve essere una stringa

journal.window.shell.error.your.settings.couldn.t.be.read = non è stato possibile leggere le impostazioni.

journal.window.shell.guard.authorization.revoked = impossibile usare il dispositivo abbinato perché il suo accesso è stato revocato.

journal.window.shell.guard.authorization.revoked.detail = accesso del dispositivo abbinato revocato

journal.window.shell.guard.authorization.unavailable.detail = autorizzazione del dispositivo abbinato non disponibile

journal.window.shell.guard.authorization.unavailable.mac = non è stato possibile controllare quali dispositivi sono abbinati al tuo diario. se continua a succedere, apri il terminale di amministrazione dal menu journal dell'app del diario, sul mac su cui il tuo diario è in esecuzione, ed esegui `{ $slot1 }`.

journal.window.shell.guard.authorization.unavailable.other = non è stato possibile controllare quali dispositivi sono abbinati al tuo diario. se continua a succedere, esegui `{ $slot1 }` sul computer su cui il tuo diario è in esecuzione.

journal.window.shell.guard.form.denied = il tuo diario ha respinto questa richiesta perché non è stata inviata dalle pagine del tuo diario.

journal.window.shell.guard.form.detail = le richieste che modificano lo stato richiedono { $slot1 }

journal.window.shell.guard.host.denied = l'app web del tuo diario si può aprire solo su { $slot1 }, { $slot2 } o { $slot3 }, sul computer su cui è in esecuzione.

journal.window.shell.guard.host.detail = host non consentito

journal.window.shell.guard.origin.detail = richiesta cross-origin

journal.window.shell.guard.site.denied = l'app web del tuo diario ha respinto questa richiesta perché proveniva da un altro sito.

journal.window.shell.guard.site.detail = richiesta cross-site

journal.window.shell.last.message = ultimo messaggio:

journal.window.shell.loading = caricamento…

journal.window.shell.notifications.empty = ancora nessuna notifica

journal.window.shell.notifications.enable = attiva le notifiche del browser

journal.window.shell.notifications.label = notifiche

journal.window.shell.notifications.quiet = notifiche silenziose

journal.window.shell.notifications.quiet.explanation = errori dei servizi in secondo piano che non sono comparsi come notifiche.

journal.window.shell.notifications.recent = notifiche recenti

journal.window.shell.pin.error.invalid = non è stato possibile salvare quell'impostazione perché un valore non era valido.

journal.window.shell.pin.error.save = non è stato possibile salvare le tue impostazioni.

journal.window.shell.presentation.banner = presentazione in corso · Maiusc+P per uscire

journal.window.shell.redirect.instruction = Reindirizzamento automatico all'URL di destinazione: { $destination_link }. Se non succede, clicca il link.

journal.window.shell.redirect.title = Reindirizzamento...

journal.window.shell.settings.read.failed = non è stato possibile leggere le impostazioni.

journal.window.shell.skip.to.workspace = salta all'area di lavoro

journal.window.shell.state = stato:

journal.window.shell.status = stato

journal.window.shell.status.details = dettagli dello stato del diario

journal.window.shell.status.silent.devices = { $count }{ $slot1 }dispositivi non hanno aggiunto nulla di recente

journal.window.shell.technical.details = dettagli tecnici

journal.window.shell.title = journal

journal.window.shell.update.link = come aggiornare il tuo diario

journal.window.shell.uptime = tempo di attività:

journal.window.shell.version = versione

journal.window.shell.version.unknown = versione sconosciuta

journal.window.shell.views = viste

journal.window.view.activities.date.count = { $quantity ->
    [one] 1 attività
    [many] { $count } di attività
   *[other] { $count } attività
}

journal.window.view.activities.date.none = nessuna attività

journal.window.view.activities.date.one = attività

journal.window.view.activities.date.other = attività

journal.window.view.activities.description = cosa hai fatto ogni giorno, in ordine

journal.window.view.activities.label = attività

journal.window.view.activities.source = redatto dal tuo diario a partire da ciò che hai condiviso

journal.window.view.agents.description = connetti un agente per consentirgli di leggere e cercare nel tuo diario entro i limiti che scegli

journal.window.view.agents.label = agenti

journal.window.view.agents.source = agenti che connetti

journal.window.view.backup.description = un backup cifrato del tuo diario che solo tu puoi leggere

journal.window.view.backup.label = backup

journal.window.view.backup.source = il tuo spazio di archiviazione, o quello che { $slot1 } gestisce

journal.window.view.body.date.count = { $quantity ->
    [one] 1 misurazione
    [many] { $count } di misurazioni
   *[other] { $count } misurazioni
}

journal.window.view.body.date.none = nessuna misurazione

journal.window.view.body.date.one = misurazione

journal.window.view.body.date.other = misurazioni

journal.window.view.body.description = sonno, allenamenti e misurazioni cardiache

journal.window.view.body.label = corpo

journal.window.view.body.source = dalle tue fonti connesse e dalle importazioni

journal.window.view.curation.description = modifiche che il tuo diario suggerisce, da accettare o saltare

journal.window.view.curation.label = suggerimenti

journal.window.view.curation.source = suggeriti dal tuo diario mentre lavora

journal.window.view.entities.description = le persone, le organizzazioni, i progetti, gli strumenti e i luoghi che il tuo diario tiene, da modificare, unire o nascondere

journal.window.view.entities.label = entità

journal.window.view.entities.source = nomi che il tuo diario ha trovato in ciò che tiene

journal.window.view.health.description = se il tuo diario sta al passo: elaborazione, dispositivi, errori

journal.window.view.health.label = stato

journal.window.view.health.source = i controlli del tuo diario

journal.window.view.home.description = il resoconto di oggi e ieri e tutto ciò che il tuo diario ti chiede

journal.window.view.home.label = oggi

journal.window.view.home.source = scritto dal tuo diario a partire da tutto ciò che contiene

journal.window.view.import.description = importa chat, calendari, note, audio e allenamenti

journal.window.view.import.label = importazione

journal.window.view.import.source = file che importi

journal.window.view.map.date.count = { $quantity ->
    [one] 1 voce
    [many] { $count } di voci
   *[other] { $count } voci
}

journal.window.view.map.date.none = nessuna posizione

journal.window.view.map.date.one = voce

journal.window.view.map.date.other = voci

journal.window.view.map.description = dove ti trovavi giorno per giorno e i luoghi a cui dai un nome

journal.window.view.map.label = mappa

journal.window.view.map.source = dall'app di solstone sul tuo telefono, dopo che attivi la posizione

journal.window.view.more.label = altro

journal.window.view.network.description = abbina telefono o computer e vedi come i dispositivi si connettono al tuo diario

journal.window.view.network.label = rete

journal.window.view.network.source = i tuoi dispositivi

journal.window.view.notifications.description = leggi riflessioni settimanali, notifiche di accesso e avvisi salvati nel tuo diario.

journal.window.view.notifications.label = notifiche

journal.window.view.notifications.source = dal tuo diario, anche quando gli avvisi sono disattivati

journal.window.view.search.description = trova parole e frasi ovunque nel tuo diario

journal.window.view.search.label = ricerca

journal.window.view.search.source = tutto ciò che il tuo diario tiene

journal.window.view.settings.description = profilo, chiavi, trascrizione, spazio di archiviazione e faccette

journal.window.view.settings.label = impostazioni

journal.window.view.sources.description = quando i tuoi dispositivi hanno aggiunto qualcosa al tuo diario l'ultima volta.

journal.window.view.sources.label = fonti

journal.window.view.sources.source = i tuoi dispositivi abbinati

journal.window.view.speakers.date.count = { $quantity ->
    [one] 1 segmento
    [many] { $count } di segmenti
   *[other] { $count } segmenti
}

journal.window.view.speakers.date.none = nessun segmento

journal.window.view.speakers.date.one = segmento

journal.window.view.speakers.date.other = segmenti

journal.window.view.speakers.description = le voci nel tuo audio: insegna la tua, nomina le altre, correggi chi ha detto cosa

journal.window.view.speakers.label = parlanti

journal.window.view.speakers.source = voci nell'audio che hai condiviso

journal.window.view.stats.description = quanto tiene il tuo diario e quanto ha elaborato

journal.window.view.stats.label = statistiche

journal.window.view.stats.source = i conteggi del tuo diario

journal.window.view.support.description = crea una segnalazione o consulta lo stato di una già inviata

journal.window.view.support.label = supporto

journal.window.view.thinking.description = dove avviene il ragionamento e le singole esecuzioni

journal.window.view.thinking.label = ragionamento

journal.window.view.thinking.source = sul computer del tuo diario, con l'elaborazione confidenziale gestita da { $slot1 } o con il tuo modello

journal.window.view.transcripts.date.count = { $quantity ->
    [one] 1 segmento
    [many] { $count } di segmenti
   *[other] { $count } segmenti
}

journal.window.view.transcripts.date.none = nessun segmento

journal.window.view.transcripts.date.one = segmento

journal.window.view.transcripts.date.other = segmenti

journal.window.view.transcripts.description = ciò che è stato detto e ciò che c'era sullo schermo, momento per momento, con l'audio

journal.window.view.transcripts.label = trascrizioni

journal.window.view.transcripts.source = dal tuo microfono e dallo schermo tramite l'app di solstone, e dalle importazioni

journal.window.view.year.description = un anno a colpo d'occhio: ogni giorno, e luoghi e nomi per settimana

journal.window.view.year.label = anno

journal.window.view.year.source = contato da ciò che il tuo diario tiene

journal.window.year.copy.days.days = giorni

journal.window.year.copy.empty.action.see.your.sources = vedi le tue fonti

journal.window.year.copy.empty.detail.once.your.journal.has.activities.places = un anno appare qui appena il diario ha attività, luoghi o nomi per almeno un giorno.

journal.window.year.copy.empty.nothing.here.yet = qui non c'è ancora niente.

journal.window.year.copy.error.this.didn.t.load = questo non si è caricato.

journal.window.year.copy.find.find.a.place.or.a.name = trova un luogo o un nome

journal.window.year.copy.layer.label.what.to.count = cosa contare

journal.window.year.copy.names.unavailable.names.aren.t.listed.your.journal = i nomi non sono elencati: non è stato possibile controllare quali lasciare fuori.

journal.window.year.copy.other.names.other.names = altri nomi

journal.window.year.copy.peek.hint.choose.a.row.or.a.week = scegli una riga o una delle sue settimane per vederne i giorni.

journal.window.year.copy.places.places = luoghi sulla tua mappa

journal.window.year.copy.places.unavailable.places.aren.t.listed.the.place = i luoghi non sono elencati: non è stato possibile leggere i nomi dei luoghi forniti con il tuo diario.

journal.window.year.copy.retry.try.again = riprova

journal.window.year.copy.step.label.other.years = altri anni

journal.window.year.copy.switch.label.how.to.see.this.year = come vedere quest'anno

journal.window.year.copy.threads.lede.each.row.is.a.place.or = ogni riga è un luogo o un nome trovato dal tuo diario, partendo da quelli con più giorni. ogni barra è una settimana, colorata in base a quanti dei suoi giorni hanno quel luogo o nome.

journal.window.year.copy.threads.threads = tracce

journal.window.year.copy.title.year = anno

journal.window.year.copy.week.after.the.later.week.with.days.on = la prossima settimana con giorni su questa riga

journal.window.year.copy.week.before.the.earlier.week.with.days.on = la settimana precedente con giorni su questa riga

journal.window.year.days.empty = niente di questo tipo nel { $year }.

journal.window.year.months.label.apr = Apr

journal.window.year.months.label.aug = Ago

journal.window.year.months.label.dec = Dic

journal.window.year.months.label.feb = Feb

journal.window.year.months.label.jan = Gen

journal.window.year.months.label.jul = Lug

journal.window.year.months.label.jun = Giu

journal.window.year.months.label.mar = Mar

journal.window.year.months.label.may = Mag

journal.window.year.months.label.nov = Nov

journal.window.year.months.label.oct = Ott

journal.window.year.months.label.sep = Set

journal.window.year.source.or.date.unit.label.activities = attività

journal.window.year.source.or.date.unit.label.activity = attività

journal.window.year.source.or.date.unit.label.location = posizione

journal.window.year.source.or.date.unit.label.no.activities = nessuna attività

journal.window.year.source.or.date.unit.label.no.location = nessuna posizione

journal.window.year.source.or.date.unit.label.record = voce

journal.window.year.source.or.date.unit.label.records = voci

journal.window.year.thread.cell.week.days = { $days_quantity ->
    [one] { $thread_name }, settimana del { $week_start }: { $days_count } giorno
    [many] { $thread_name }, settimana del { $week_start }: { $days_count } di giorni
   *[other] { $thread_name }, settimana del { $week_start }: { $days_count } giorni
}

journal.window.year.thread.days.in.year = { $days_quantity ->
    [one] 1 giorno nel { $year }, { $first_day }.
    [many] { $days_count } di giorni nel { $year }, dal { $first_day } al { $last_day }, nell'arco di { $weeks_quantity ->
        [one] { $weeks_count } settimana.
        [many] { $weeks_count } di settimane.
       *[other] { $weeks_count } settimane.
    }
   *[other] { $days_count } giorni nel { $year }, dal { $first_day } al { $last_day }, nell'arco di { $weeks_quantity ->
        [one] { $weeks_count } settimana.
        [many] { $weeks_count } di settimane.
       *[other] { $weeks_count } settimane.
    }
}

journal.window.year.thread.empty = nessun luogo o nome nel { $year }.

journal.window.year.thread.find.empty = niente nel { $year } ha quel nome.

journal.window.year.thread.group.name.count = { $total_quantity ->
    [one] { $total_count } nome
    [many] { $total_count } di nomi
   *[other] { $total_count } nomi
}

journal.window.year.thread.group.place.count = { $total_quantity ->
    [one] { $total_count } luogo
    [many] { $total_count } di luoghi
   *[other] { $total_count } luoghi
}

journal.window.year.thread.jump.to.first.day = inizia da questa data: { $first_day }

journal.window.year.thread.list.empty = niente in elenco per il { $year }.

journal.window.year.thread.week.day.links = { $days_quantity ->
    [one] { $days_count } giorno di questa settimana: { $day_links }
    [many] { $days_count } di giorni di questa settimana: { $day_links }
   *[other] { $days_count } giorni di questa settimana: { $day_links }
}

journal.window.year.thread.week.range = settimana dal { $start_day } al { $end_day }

journal.window.year.threads.show.more = mostra altro (ancora { $remaining })

journal.window.year.type.labels.organization.organizations = organizzazioni

journal.window.year.type.labels.person.people = persone

journal.window.year.type.labels.place.named.places = luoghi che compaiono nel tuo diario

journal.window.year.type.labels.project.projects = progetti

journal.window.year.type.labels.tool.tools = strumenti

journal.window.year.view.empty = niente da mostrare qui per il { $year }.

journal.window.year.year.invalid = non è stato possibile usare quell'anno.

journal.window.year.year.invalid.detail = Anno non valido. Usa il formato YYYY

journal.window.search.message.meta.subject = { $base } · { $subject }

journal.window.search.message.sender.subject = { $sender } · { $subject }

journal.window.shared.import.item.kind.message = messaggio

journal.window.shared.import.item.source.email = email

journal.window.shared.import.item.source.linkedin = LinkedIn

journal.window.shared.import.item.source.mem = Mem

journal.window.shell.guard.read.only = questo diario è in sola lettura.

journal.window.body.document.tally.count.value.plain.at = { $quantity ->
    [one] { $name }: { $value }, { $count } intervallo, { $start }
    [many] { $name }: { $value }, { $count } di intervalli, { $start }
   *[other] { $name }: { $value }, { $count } intervalli, { $start }
    }

journal.window.body.document.tally.count.value.plain.count = { $quantity ->
    [one] { $name }: { $value }, { $count } intervallo
    [many] { $name }: { $value }, { $count } di intervalli
   *[other] { $name }: { $value }, { $count } intervalli
    }

journal.window.body.document.tally.count.value.plain.range = { $quantity ->
    [one] { $name }: { $value }, { $count } intervallo, dalle { $start } alle { $end }
    [many] { $name }: { $value }, { $count } di intervalli, dalle { $start } alle { $end }
   *[other] { $name }: { $value }, { $count } intervalli, dalle { $start } alle { $end }
    }

journal.window.body.document.tally.count.value.recorder.at = { $quantity ->
    [one] { $name }: { $value }, { $count } intervallo, { $start } ({ $recorder })
    [many] { $name }: { $value }, { $count } di intervalli, { $start } ({ $recorder })
   *[other] { $name }: { $value }, { $count } intervalli, { $start } ({ $recorder })
    }

journal.window.body.document.tally.count.value.recorder.count = { $quantity ->
    [one] { $name }: { $value }, { $count } intervallo ({ $recorder })
    [many] { $name }: { $value }, { $count } di intervalli ({ $recorder })
   *[other] { $name }: { $value }, { $count } intervalli ({ $recorder })
    }

journal.window.body.document.tally.count.value.recorder.range = { $quantity ->
    [one] { $name }: { $value }, { $count } intervallo, dalle { $start } alle { $end } ({ $recorder })
    [many] { $name }: { $value }, { $count } di intervalli, dalle { $start } alle { $end } ({ $recorder })
   *[other] { $name }: { $value }, { $count } intervalli, dalle { $start } alle { $end } ({ $recorder })
    }

journal.window.body.document.tally.reading.value.plain.at = { $quantity ->
    [one] { $name }: { $value }, { $count } misurazione, { $start }
    [many] { $name }: { $value }, { $count } di misurazioni, { $start }
   *[other] { $name }: { $value }, { $count } misurazioni, { $start }
    }

journal.window.body.document.tally.reading.value.plain.count = { $quantity ->
    [one] { $name }: { $value }, { $count } misurazione
    [many] { $name }: { $value }, { $count } di misurazioni
   *[other] { $name }: { $value }, { $count } misurazioni
    }

journal.window.body.document.tally.reading.value.plain.range = { $quantity ->
    [one] { $name }: { $value }, { $count } misurazione, dalle { $start } alle { $end }
    [many] { $name }: { $value }, { $count } di misurazioni, dalle { $start } alle { $end }
   *[other] { $name }: { $value }, { $count } misurazioni, dalle { $start } alle { $end }
    }

journal.window.body.document.tally.reading.value.recorder.at = { $quantity ->
    [one] { $name }: { $value }, { $count } misurazione, { $start } ({ $recorder })
    [many] { $name }: { $value }, { $count } di misurazioni, { $start } ({ $recorder })
   *[other] { $name }: { $value }, { $count } misurazioni, { $start } ({ $recorder })
    }

journal.window.body.document.tally.reading.value.recorder.count = { $quantity ->
    [one] { $name }: { $value }, { $count } misurazione ({ $recorder })
    [many] { $name }: { $value }, { $count } di misurazioni ({ $recorder })
   *[other] { $name }: { $value }, { $count } misurazioni ({ $recorder })
    }

journal.window.body.document.tally.reading.value.recorder.range = { $quantity ->
    [one] { $name }: { $value }, { $count } misurazione, dalle { $start } alle { $end } ({ $recorder })
    [many] { $name }: { $value }, { $count } di misurazioni, dalle { $start } alle { $end } ({ $recorder })
   *[other] { $name }: { $value }, { $count } misurazioni, dalle { $start } alle { $end } ({ $recorder })
    }

journal.window.body.document.tally.stage.value.plain.at = { $quantity ->
    [one] fase del sonno { $name }: { $value }, { $count } intervallo, { $start }
    [many] fase del sonno { $name }: { $value }, { $count } di intervalli, { $start }
   *[other] fase del sonno { $name }: { $value }, { $count } intervalli, { $start }
    }

journal.window.body.document.tally.stage.value.plain.count = { $quantity ->
    [one] fase del sonno { $name }: { $value }, { $count } intervallo
    [many] fase del sonno { $name }: { $value }, { $count } di intervalli
   *[other] fase del sonno { $name }: { $value }, { $count } intervalli
    }

journal.window.body.document.tally.stage.value.plain.range = { $quantity ->
    [one] fase del sonno { $name }: { $value }, { $count } intervallo, dalle { $start } alle { $end }
    [many] fase del sonno { $name }: { $value }, { $count } di intervalli, dalle { $start } alle { $end }
   *[other] fase del sonno { $name }: { $value }, { $count } intervalli, dalle { $start } alle { $end }
    }

journal.window.body.document.tally.stage.value.recorder.at = { $quantity ->
    [one] fase del sonno { $name }: { $value }, { $count } intervallo, { $start } ({ $recorder })
    [many] fase del sonno { $name }: { $value }, { $count } di intervalli, { $start } ({ $recorder })
   *[other] fase del sonno { $name }: { $value }, { $count } intervalli, { $start } ({ $recorder })
    }

journal.window.body.document.tally.stage.value.recorder.count = { $quantity ->
    [one] fase del sonno { $name }: { $value }, { $count } intervallo ({ $recorder })
    [many] fase del sonno { $name }: { $value }, { $count } di intervalli ({ $recorder })
   *[other] fase del sonno { $name }: { $value }, { $count } intervalli ({ $recorder })
    }

journal.window.body.document.tally.stage.value.recorder.range = { $quantity ->
    [one] fase del sonno { $name }: { $value }, { $count } intervallo, dalle { $start } alle { $end } ({ $recorder })
    [many] fase del sonno { $name }: { $value }, { $count } di intervalli, dalle { $start } alle { $end } ({ $recorder })
   *[other] fase del sonno { $name }: { $value }, { $count } intervalli, dalle { $start } alle { $end } ({ $recorder })
    }

journal.window.body.grid.source.list = { $date } · { $sources }

journal.window.shell.rail.group.keeps = il tuo diario

journal.window.shell.rail.group.shape = da sistemare

journal.window.shell.rail.group.runs = in esecuzione

journal.window.shell.badge.attention = ({ $count } a cui serve attenzione)

journal.window.shell.badge.review = ({ $count } da rivedere)

journal.window.shell.badge.uncertain = (stato non confermato)

journal.window.pin.offer.body.text = ora il tuo diario contiene elementi nella vista "corpo".

journal.window.pin.offer.map.text = ora il tuo diario contiene luoghi in mappa.

journal.window.pin.offer.map.location.text = ora il tuo diario contiene posizioni in mappa.

journal.window.pin.offer.speakers.text = il tuo diario ora ha voci senza nome nei parlanti.

journal.window.pin.offer.speakers.named.text = ora il tuo diario contiene voci in parlanti.

journal.window.pin.offer.import.apple.text = l'esportazione da Apple Health ha aggiunto elementi alla vista "corpo".

journal.window.pin.offer.import.strava.text = l'esportazione da Strava ha aggiunto elementi alla vista "corpo".

journal.window.pin.offer.open.body = apri la vista "corpo"

journal.window.pin.offer.not.now = non ora

journal.window.pin.offer.undo = annulla

journal.window.pin.offer.action.pin = { $view ->
    [body] fissa la vista "corpo"
    [map] fissa mappa
    [speakers] fissa parlanti
   *[other] fissa { $view_name }
    }

journal.window.pin.offer.pinned = { $view ->
    [body] la vista "corpo" è fissata nella barra laterale.
    [map] la vista "mappa" è fissata nella barra laterale.
    [speakers] la vista "parlanti" è fissata nella barra laterale.
   *[other] la vista "{ $view_name }" è fissata nella barra laterale.
    }

journal.window.view.status.label = stato

journal.window.chrome.view.status.document.title = { $view ->
    [agents] agenti - journal
    [activities] attività - journal
    [backup] backup - journal
    [body] corpo - journal
    [curation] suggerimenti - journal
    [entities] entità - journal
    [health] stato - journal
    [home] oggi - journal
    [import] importazione - journal
    [map] mappa - journal
    [more] altro - journal
    [network] rete - journal
    [search] ricerca - journal
    [settings] impostazioni - journal
    [sources] fonti - journal
    [speakers] parlanti - journal
    [stats] statistiche - journal
    [support] supporto - journal
    [thinking] ragionamento - journal
    [transcripts] trascrizioni - journal
    [year] anno - journal
   *[other] { $fallback_label } - journal
    }

journal.window.more.pin.status.action.pin = { $view ->
    [agents] fissa gli agenti alla barra laterale
    [activities] fissa le attività alla barra laterale
    [backup] fissa il backup alla barra laterale
    [body] fissa il corpo alla barra laterale
    [curation] fissa i suggerimenti alla barra laterale
    [entities] fissa le entità alla barra laterale
    [health] fissa lo stato alla barra laterale
    [home] fissa oggi alla barra laterale
    [import] fissa l'importazione alla barra laterale
    [map] fissa la mappa alla barra laterale
    [more] fissa altro alla barra laterale
    [network] fissa la rete alla barra laterale
    [search] fissa la ricerca alla barra laterale
    [settings] fissa le impostazioni alla barra laterale
    [sources] fissa le fonti alla barra laterale
    [speakers] fissa i parlanti alla barra laterale
    [stats] fissa le statistiche alla barra laterale
    [support] fissa il supporto alla barra laterale
    [thinking] fissa il ragionamento alla barra laterale
    [transcripts] fissa le trascrizioni alla barra laterale
    [year] fissa l'anno alla barra laterale
   *[other] fissa { $view_name } alla barra laterale
}

journal.window.more.pin.status.action.unpin = { $view ->
    [agents] togli gli agenti dalla barra laterale
    [activities] togli le attività dalla barra laterale
    [backup] togli il backup dalla barra laterale
    [body] togli il corpo dalla barra laterale
    [curation] togli i suggerimenti dalla barra laterale
    [entities] togli le entità dalla barra laterale
    [health] togli lo stato dalla barra laterale
    [home] togli oggi dalla barra laterale
    [import] togli l'importazione dalla barra laterale
    [map] togli la mappa dalla barra laterale
    [more] togli altro dalla barra laterale
    [network] togli la rete dalla barra laterale
    [search] togli la ricerca dalla barra laterale
    [settings] togli le impostazioni dalla barra laterale
    [sources] togli le fonti dalla barra laterale
    [speakers] togli i parlanti dalla barra laterale
    [stats] togli le statistiche dalla barra laterale
    [support] togli il supporto dalla barra laterale
    [thinking] togli il ragionamento dalla barra laterale
    [transcripts] togli le trascrizioni dalla barra laterale
    [year] togli l'anno dalla barra laterale
   *[other] togli { $view_name } dalla barra laterale
}

journal.window.loading.status = caricamento dello stato…

journal.window.shared.status.pane.visible.text.view.device.status = vedi lo stato del dispositivo →

journal.window.search.banner.absent.waiting = { $waiting_quantity ->
    [one] il tuo diario non ha ancora creato il suo indice di ricerca (1 elemento in attesa).
    [many] il tuo diario non ha ancora creato il suo indice di ricerca ({ $waiting } di elementi in attesa).
   *[other] il tuo diario non ha ancora creato il suo indice di ricerca ({ $waiting } elementi in attesa).
    }

journal.window.search.banner.absent = il tuo diario non ha ancora creato il suo indice di ricerca.

journal.window.search.banner.build.action = crea l'indice di ricerca

journal.window.search.banner.rebuilding = creazione dell'indice di ricerca…

journal.window.search.banner.rebuilding.progress = creazione dell'indice di ricerca… ({ $indexed } elementi indicizzati su { $discovered })

journal.window.search.banner.rebuilding.waiting = { $waiting_quantity ->
    [one] creazione dell'indice di ricerca… (1 elemento in attesa)
    [many] creazione dell'indice di ricerca… ({ $waiting } di elementi in attesa)
   *[other] creazione dell'indice di ricerca… ({ $waiting } elementi in attesa)
    }

journal.window.search.banner.behind.changes = { $changes_quantity ->
    [one] la ricerca si sta aggiornando con 1 modifica, quindi alcuni risultati potrebbero non essere ancora aggiornati.
    [many] la ricerca si sta aggiornando con { $changes } di modifiche, quindi alcuni risultati potrebbero non essere ancora aggiornati.
   *[other] la ricerca si sta aggiornando con { $changes } modifiche, quindi alcuni risultati potrebbero non essere ancora aggiornati.
    }

journal.window.search.banner.behind = la ricerca non è ancora al passo con il tuo diario, quindi alcuni risultati potrebbero non essere aggiornati.

journal.window.search.banner.update.action = aggiorna ora

journal.window.search.banner.update.busy = aggiornamento…

journal.window.search.banner.update.failed = non è stato possibile avviare l'aggiornamento dell'indice di ricerca. riprova.

journal.window.search.banner.failing = l'indice di ricerca ha un problema, quindi i risultati potrebbero essere incompleti o non disponibili.

journal.window.search.banner.unreadable = non è stato possibile leggere l'indice di ricerca. al momento la ricerca non è disponibile.

journal.window.search.banner.open.status = apri stato

journal.window.home.action.see.status = vedi lo stato →

journal.window.home.link.label.check.journal.status = controlla lo stato del diario →

journal.window.home.status.backup.auth.failed = la chiave del backup non ha potuto aprire la destinazione del backup. controlla il backup nella pagina stato.

journal.window.home.status.backup.attention = il backup cifrato richiede attenzione.

journal.window.home.status.search.attention = la ricerca richiede attenzione.

journal.window.home.status.headline.quiet = tutto tranquillo per ora

journal.window.home.status.headline.ready.empty = il tuo diario è pronto

journal.window.home.status.headline.uncertain = al momento non è possibile confermare tutto

journal.window.home.status.devices.none = non hai ancora abbinato alcun dispositivo.

journal.window.home.status.devices.pair = abbina un dispositivo

journal.window.home.status.device.active = { $device } · { $relative }

journal.window.home.status.device.quiet = { $device } · nessuna attività da { $age }

journal.window.home.status.device.awaiting = { $device } · ancora niente di aggiunto

journal.window.home.status.device.turned.away = { $device } · caricamenti rifiutati

journal.window.home.status.transcripts.today = vedi oggi in ricordi

journal.window.home.status.service.stopped = { $service } si è interrotto e non si è riavviato da solo.

journal.window.home.status.service.restarting = { $service } continua a interrompersi e a riavviarsi.

journal.window.home.status.import.ready = { $source } · da rivedere

journal.window.home.status.import.swept.note = il tuo diario rimuove la copia in attesa un'ora dopo che è arrivata.

journal.window.home.status.import.waiting.note = da rivedere prima di iniziare.

journal.window.home.status.import.action = rivedi e conferma

journal.window.home.status.import.more.count = { $quantity ->
    [one] 1 in più
    [many] { $count } in più
   *[other] { $count } in più
    }

journal.window.home.shape.heading = da sistemare

journal.window.home.shape.originals.count = { $quantity ->
    [one] 1 originale da rivedere
    [many] { $count } di originali da rivedere
   *[other] { $count } originali da rivedere
    }

journal.window.home.shape.suggestions.count = { $quantity ->
    [one] 1 suggerimento da rivedere
    [many] { $count } di suggerimenti da rivedere
   *[other] { $count } suggerimenti da rivedere
    }

journal.window.home.shape.duplicates.count = { $quantity ->
    [one] 1 possibile duplicato
    [many] { $count } di possibili duplicati
   *[other] { $count } possibili duplicati
    }

journal.window.home.shape.voice.teach = insegna al diario a riconoscere la tua voce

journal.window.home.shape.voice.candidate = controlla se questa voce è la tua

journal.window.status.report.failed = rapporto sullo stato non riuscito

journal.window.status.report.unavailable = rapporto sullo stato non disponibile

journal.window.home.integrity.not.checked.yet = non è ancora stato eseguito alcun controllo di integrità.

journal.window.home.integrity.incomplete.days = { $quantity ->
    [one] controllo di integrità interrotto dopo { $checked } giorno su { $total }.
    [many] controllo di integrità interrotto dopo { $checked } giorni su { $total }.
   *[other] controllo di integrità interrotto dopo { $checked } giorni su { $total }.
    }

journal.window.home.integrity.incomplete.unreadable = { $quantity ->
    [one] non è stato possibile leggere 1 giorno durante il controllo di integrità.
    [many] non è stato possibile leggere { $count } di giorni durante il controllo di integrità.
   *[other] non è stato possibile leggere { $count } giorni durante il controllo di integrità.
    }

journal.window.home.integrity.unavailable = non è stato possibile leggere l'ultimo controllo di integrità.

journal.window.home.integrity.issue.damaged.transcript = { $quantity ->
    [one] 1 file di trascrizione o di registro salvato contiene righe danneggiate.
    [many] { $count } di file di trascrizione o di registro salvati contengono righe danneggiate.
   *[other] { $count } file di trascrizione o di registro salvati contengono righe danneggiate.
    }

journal.window.home.integrity.issue.missing.original = { $quantity ->
    [one] in 1 segmento manca un file originale senza traccia di eliminazione.
    [many] in { $count } di segmenti mancano file originali senza traccia di eliminazione.
   *[other] in { $count } segmenti mancano file originali senza traccia di eliminazione.
    }

journal.window.home.integrity.issue.zero.byte = { $quantity ->
    [one] 1 file originale è vuoto sul disco.
    [many] { $count } di file originali sono vuoti sul disco.
   *[other] { $count } file originali sono vuoti sul disco.
    }

journal.window.home.integrity.issue.checksum.mismatch = { $quantity ->
    [one] 1 file originale è cambiato sul disco.
    [many] { $count } di file originali sono cambiati sul disco.
   *[other] { $count } file originali sono cambiati sul disco.
    }

journal.window.home.integrity.issue.quarantined.ingest = { $quantity ->
    [one] 1 file in arrivo è stato messo da parte.
    [many] { $count } di file in arrivo sono stati messi da parte.
   *[other] { $count } file in arrivo sono stati messi da parte.
    }

journal.window.home.integrity.issue.damaged.core = { $quantity ->
    [one] non è stato possibile leggere 1 file dei registri del diario.
    [many] non è stato possibile leggere { $count } di file dei registri del diario.
   *[other] non è stato possibile leggere { $count } file dei registri del diario.
    }

journal.window.home.integrity.issue.heal.recurrence = il tuo diario ha dovuto ripararsi più di una volta questa settimana.

journal.window.home.integrity.issue.low.disk = lo spazio dove tieni il diario sta finendo.

journal.window.home.integrity.issue.search = la ricerca non ha potuto completare l'aggiornamento.

journal.window.home.integrity.issue.search.prune.guarded = la ricerca conserva ancora voci di giorni rimossi.

journal.window.home.integrity.issue.search.edges.failed = non è stato possibile completare l'aggiornamento dei collegamenti per la ricerca.

journal.window.home.integrity.issue.search.newer.generation = per aggiornare la ricerca serve una versione più recente del diario.

journal.window.home.integrity.issue.search.repeated.rebuild = la ricerca ha dovuto ricostruirsi più di una volta questa settimana.

journal.window.home.integrity.issue.search.check.overdue = il controllo giornaliero della ricerca non si è concluso di recente.

journal.window.home.action.all.of.yesterdays.activities = tutte le attività di ieri

journal.window.home.action.open.experiences = apri esperienze

journal.window.home.today.experiences.note = le esperienze di oggi vengono raggruppate al termine della giornata.

journal.window.home.week.day.activities.summary = { $quantity ->
    [one] attività di questo giorno (1)
    [many] attività di questo giorno ({ $count })
   *[other] attività di questo giorno ({ $count })
    }

journal.window.home.week.day.open.activities = apri in attività

journal.window.home.week.days.heading = giorno per giorno

journal.window.home.yesterday.activities.heading = attività

journal.window.home.yesterday.experiences.heading = esperienze

journal.window.pin.offer.experiences.text = ora il tuo diario contiene esperienze.

journal.window.view.experiences.date.count = { $quantity ->
    [one] 1 esperienza
    [many] { $count } di esperienze
   *[other] { $count } esperienze
    }

journal.window.view.experiences.description = episodi e momenti significativi raggruppati a partire dalle tue attività

journal.window.view.experiences.label = esperienze

journal.window.view.experiences.source = raggruppate dal tuo diario a partire dalle tue attività, o avviate da te

journal.window.year.copy.days.lede.location = ogni quadrato è un giorno, colorato in base al numero di dati sulla posizione che contiene.

journal.window.year.copy.days.lede.activities = ogni quadrato è un giorno, colorato in base al numero di attività che contiene.

journal.window.year.copy.days.lede.experiences = ogni quadrato è un giorno, colorato in base al numero di esperienze che contiene.

journal.window.year.source.or.date.unit.label.experience = esperienza

journal.window.year.source.or.date.unit.label.experiences = esperienze

journal.window.year.source.or.date.unit.label.no.experiences = nessuna esperienza

journal.window.view.export.label = esportazione

journal.window.view.export.description = prepara uno ZIP portatile del tuo diario da conservare o spostare su un altro computer

journal.window.view.export.source = tutto quello che si trova ora in questo diario

journal.window.dashboard.lock.delete = cancella

journal.window.dashboard.lock.demo = per pubblicare questo pannello, prepara una copia separata del diario senza PIN.

journal.window.dashboard.lock.enter = conferma

journal.window.dashboard.lock.forgot = hai dimenticato il PIN?

journal.window.dashboard.lock.heading = il pannello del tuo diario è bloccato

journal.window.dashboard.lock.import.hint = la tua vista delle importazioni si apre dopo lo sblocco.

journal.window.dashboard.lock.memories = i tuoi ricordi restano nel tuo diario.

journal.window.dashboard.lock.now = blocca

journal.window.dashboard.lock.now.hint = blocca subito il pannello

journal.window.dashboard.lock.prompt = inserisci il PIN del tuo diario

journal.window.dashboard.lock.prompt.switched = inserisci il PIN di questo diario

journal.window.dashboard.lock.recover = sul dispositivo in cui si trova il tuo diario, scegli 'rimuovi PIN del pannello' nell'app del diario. se il diario è su un computer, puoi eseguire questo comando lì.

journal.window.dashboard.lock.retry = riprova

journal.window.dashboard.lock.retry.detail = controlla la connessione al tuo diario e riprova.

journal.window.dashboard.lock.switched = questo non è il diario che era qui prima. inserisci un PIN solo se vuoi aprire questo.

journal.window.dashboard.lock.switched.check = controlla quale diario è questo prima di inserire un PIN.

journal.window.dashboard.lock.unavailable = non è stato possibile connettersi al tuo diario

journal.window.dashboard.lock.wait = troppi tentativi errati. attendi prima di riprovare.

journal.window.dashboard.lock.wrong = PIN errato. riprova.

journal.window.items.action.clear.filter = azzera il filtro

journal.window.items.action.show.all = mostra tutto

journal.window.items.audio.player.label = audio della registrazione

journal.window.items.count.pages = { $quantity ->
    [one] 1 pagina
    [many] { $count } di pagine
   *[other] { $count } pagine
}

journal.window.items.empty.action.import = apri importazione

journal.window.items.empty.action.sources = apri fonti

journal.window.items.empty.filter = nulla qui corrisponde a quel filtro.

journal.window.items.empty.folder.kind.off = il tipo { $kind } è disattivato per { $folder }. attivalo per questa cartella nell'app di solstone su quel dispositivo.

journal.window.items.empty.journal.body = documenti, note, trascrizioni, foto e screenshot dalle tue cartelle, importazioni e dispositivi compaiono qui una volta entrati nel tuo diario.

journal.window.items.empty.journal.heading = ancora nulla da sfogliare per tipo

journal.window.items.empty.kind = non ci sono ancora { $kind } nel tuo diario.

journal.window.items.empty.scope.kind = non ci sono ancora { $kind } da { $scope }.

journal.window.items.empty.sub = ancora nulla in { $sub }.

journal.window.items.error.item = non è stato possibile caricare questo elemento.

journal.window.items.error.list = non è stato possibile caricare gli elementi.

journal.window.items.filter.label = filtra elementi

journal.window.items.filter.placeholder = filtra per titolo, file o anteprima

journal.window.items.kind.documents = documenti

journal.window.items.kind.notes = note

journal.window.items.kind.photos = foto

journal.window.items.kind.screenshots = screenshot

journal.window.items.kind.transcripts = trascrizioni

journal.window.items.list.label = elenco degli elementi

journal.window.items.loading = caricamento degli elementi…

journal.window.items.loading.detail = caricamento dell'elemento…

journal.window.items.notice.degraded = non è stato possibile leggere alcuni elementi in questo momento, quindi questo elenco potrebbe essere incompleto.

journal.window.items.notice.scope.missing = quella cartella o importazione non è più elencata.

journal.window.items.reader.ai.description = descrizione generata

journal.window.items.reader.choose = scegli un elemento per leggerlo qui.

journal.window.items.reader.close = chiudi

journal.window.items.reader.jump.to = vai a

journal.window.items.reader.merged.fallback = non è stato possibile separare più elementi di questa voce, quindi qui sono mostrati insieme.

journal.window.items.reader.no.description = ancora nessuna descrizione salvata per questa immagine.

journal.window.items.reader.open.day = apri in ricordi

journal.window.items.reader.screen.text = testo in questo screenshot

journal.window.items.reader.truncated = questo elemento è grande, quindi qui viene mostrata solo la prima parte. aprilo nella vista ricordi per vedere il resto.

journal.window.items.response.error.invalid.item = l'indirizzo dell'elemento non è stato riconosciuto.

journal.window.items.response.error.invalid.kind = quel tipo di elemento non è stato riconosciuto.

journal.window.items.response.error.invalid.scope = quel filtro di fonte non è stato riconosciuto.

journal.window.items.response.error.item.not.found = quell'elemento non è più nel tuo diario.

journal.window.items.response.error.owner.required = questa vista è disponibile solo per il titolare del diario.

journal.window.items.retry = riprova

journal.window.items.scope.all = tutto

journal.window.items.scope.group.folders = cartelle

journal.window.items.scope.group.imports = importazioni

journal.window.items.scope.label = fonte

journal.window.items.show.more = mostra altro (ancora { $remaining })

journal.window.items.source.email = email

journal.window.items.source.import = importazione

journal.window.items.source.obsidian = Obsidian

journal.window.items.source.photos = Foto

journal.window.items.source.recording = registrazione

journal.window.items.source.screenshots = screenshot

journal.window.items.sub.all = tutto

journal.window.items.sub.audio = audio

journal.window.items.sub.devices = dispositivi

journal.window.items.sub.folders = cartelle

journal.window.items.sub.imported = importazioni

journal.window.items.sub.obsidian = Obsidian

journal.window.items.sub.pdf = PDF

journal.window.items.sub.text = testo

journal.window.items.sub.text.transcripts = trascrizioni di testo

journal.window.items.sub.word.other = Word e altri

journal.window.items.subtitle = documenti, note, trascrizioni, foto e screenshot in tutto il diario.

journal.window.items.tabs.kind.label = tipo di elemento

journal.window.items.tabs.sub.label = filtra nel tipo

journal.window.items.title = elementi

journal.window.more.items.count = { $quantity ->
    [one] 1 elemento
    [many] { $count } di elementi
   *[other] { $count } elementi
}

journal.window.pin.offer.items.text = ora il tuo diario ha elementi da sfogliare per tipo.

journal.window.view.items.description = documenti, note, trascrizioni, foto e screenshot in tutto il diario

journal.window.view.items.label = elementi

journal.window.view.items.source = dalle tue cartelle, importazioni e dispositivi

journal.window.tiles.err.assetcorrupt = un file salvato per questo riquadro non corrispondeva alla sua somma di controllo.

journal.window.tiles.err.assettoolarge = un file in questo riquadro è troppo grande da aggiungere.

journal.window.tiles.err.blobsizemismatch = un file in questo riquadro aveva una dimensione diversa da quella indicata, quindi non è stato aggiunto.

journal.window.tiles.err.cidmismatch = questo riquadro non corrispondeva alla sua somma di controllo, quindi non è stato aggiunto.

journal.window.tiles.err.didresolutionfailed = il tuo diario non ha potuto cercare l'editore di quell'indirizzo di riquadro.

journal.window.tiles.err.duplicatetile = questo riquadro è già nel tuo diario.

journal.window.tiles.err.invalidaturi = quello non è un indirizzo pubblico valido per un riquadro.

journal.window.tiles.err.invalidcar = questo non è un file .tile valido.

journal.window.tiles.err.invaliddrisl = non è stato possibile leggere i metadati di questo riquadro.

journal.window.tiles.err.invalidpath = questo riquadro elenca un percorso file non valido, quindi non è stato aggiunto.

journal.window.tiles.err.invalidrootmime = la pagina iniziale di questo riquadro non è HTML, quindi non è stato aggiunto.

journal.window.tiles.err.invalidstate = quell'azione non è disponibile per questo riquadro in questo momento.

journal.window.tiles.err.libraryquotaexceeded = hai raggiunto il limite di riquadri nel tuo diario. rimuovi un riquadro prima di aggiungerne un altro.

journal.window.tiles.err.makermismatch = un agente può suggerire aggiornamenti solo per un riquadro che ha suggerito.

journal.window.tiles.err.manifestcidmismatch = l'intestazione di questo riquadro non corrispondeva alla sua somma di controllo, quindi non è stato aggiunto.

journal.window.tiles.err.missingresource = a questo riquadro manca un file elencato, quindi non è stato aggiunto.

journal.window.tiles.err.missingroot = a questo riquadro manca la pagina iniziale, quindi non è stato aggiunto.

journal.window.tiles.err.packagetoolarge = questo riquadro è troppo grande da aggiungere.

journal.window.tiles.err.payloadtoolarge = quel messaggio è troppo grande per la vista del riquadro.

journal.window.tiles.err.pdsfetchfailed = il tuo diario non ha potuto scaricare quel riquadro in questo momento. riprova più tardi.

journal.window.tiles.err.registrycorrupt = il tuo diario non ha potuto leggere l'elenco dei riquadri. il file è rimasto invariato.

journal.window.tiles.err.reservedpath = questo riquadro usa un percorso file riservato, quindi non è stato aggiunto.

journal.window.tiles.err.sessionlimit = ci sono troppi riquadri aperti nel tuo diario. chiudine uno che non usi o riprova più tardi.

journal.window.tiles.err.sessionnotfound = questa vista del riquadro è terminata. riapri il riquadro per continuare.

journal.window.tiles.err.ssrfblocked = il tuo diario ha rifiutato quell'indirizzo perché non punta a un indirizzo HTTPS pubblico standard.

journal.window.tiles.err.storeunavailable = il tuo diario non ha potuto leggere o salvare dati per questo riquadro.

journal.window.tiles.err.tilenotfound = quel riquadro non è stato trovato nel tuo diario.

journal.window.tiles.err.toomanyresources = questo riquadro ha troppi file da aggiungere.

journal.window.tiles.err.unreferencedblock = questo riquadro contiene altri dati non elencati, quindi non è stato aggiunto.

journal.window.tiles.err.unsupportedheader = questo riquadro include un'intestazione file non supportata, quindi non è stato aggiunto.

journal.window.tiles.err.wasmhint = questo riquadro sembra usare WebAssembly, che non è supportato nella vista del riquadro.

journal.window.more.tiles.state.counts = { $quantity ->
        [one] 1 riquadro
        [many] { $count } di riquadri
       *[other] { $count } riquadri
    }

journal.window.more.tiles.state.empty = ancora nessuno

journal.window.more.tiles.state.suggested = { $quantity ->
        [one] 1 in attesa
        [many] { $count } in attesa
       *[other] { $count } in attesa
    }

journal.window.more.tiles.state.updates = { $quantity ->
        [one] 1 aggiornamento
        [many] { $count } di aggiornamenti
       *[other] { $count } aggiornamenti
    }

journal.window.tiles.action.add = aggiungi riquadro

journal.window.tiles.action.cancel = annulla

journal.window.tiles.action.check.update = cerca aggiornamenti

journal.window.tiles.action.checking.update = ricerca in corso…

journal.window.tiles.action.close = chiudi

journal.window.tiles.action.copied = copiato

journal.window.tiles.action.copy.prompt = copia prompt

journal.window.tiles.action.more.aria = altre azioni per { $name }

journal.window.tiles.action.open = apri

journal.window.tiles.action.pin = fissa nella schermata di inizio

journal.window.tiles.action.pin.aria = fissa { $name } nella schermata di inizio dell'app di solstone

journal.window.tiles.action.pinned = fissato nella schermata di inizio

journal.window.tiles.action.remove = rimuovi

journal.window.tiles.action.retry = riprova

journal.window.tiles.action.unpin.aria = togli { $name } dalla schermata di inizio dell'app di solstone

journal.window.tiles.action.update.file = aggiorna da file

journal.window.tiles.add.address.helper = incolla l'indirizzo pubblico completo di un riquadro, come at://handle/ing.dasl.masl/... il tuo diario scarica quel pacchetto esatto una sola volta.

journal.window.tiles.add.address.invalid = inserisci l'indirizzo pubblico completo di un riquadro, come at://handle/ing.dasl.masl/...

journal.window.tiles.add.address.label = indirizzo pubblico del riquadro

journal.window.tiles.add.address.placeholder = at://handle/ing.dasl.masl/...

journal.window.tiles.add.address.submit = scarica e aggiungi

journal.window.tiles.add.address.submitting = scaricamento in corso…

journal.window.tiles.add.duplicate.jump = mostra il riquadro esistente

journal.window.tiles.add.error.heading = non è stato possibile aggiungere questo riquadro.

journal.window.tiles.add.file.button = scegli file .tile

journal.window.tiles.add.file.drop = oppure rilascia qui un file .tile.


journal.window.tiles.add.file.missing = scegli prima un file .tile.

journal.window.tiles.add.file.selected = selezionato: { $filename } ({ $size })

journal.window.tiles.add.file.submit = aggiungi riquadro

journal.window.tiles.add.file.submitting = aggiunta in corso…

journal.window.tiles.add.file.too.large = quel file supera il limite di 6 MB. scegli un file .tile più piccolo.


journal.window.tiles.add.heading = aggiungi un riquadro

journal.window.tiles.add.intro = i riquadri vengono eseguiti in sola lettura nell'app di solstone. non parte nulla finché non lo apri.

journal.window.tiles.add.pin.checkbox = fissa anche nella schermata di inizio dell'app di solstone

journal.window.tiles.add.receipt = aggiunto { $name }.

journal.window.tiles.add.receipt.pinned = aggiunto { $name } e fissato nella schermata di inizio dell'app di solstone.

journal.window.tiles.add.tab.address = indirizzo pubblico

journal.window.tiles.add.tab.file = file .tile

journal.window.tiles.add.tabs.aria = come aggiungere un riquadro

journal.window.tiles.added.count = { $quantity ->
        [one] 1 riquadro
        [many] { $count } di riquadri
       *[other] { $count } riquadri
    }

journal.window.tiles.added.heading = nel tuo diario

journal.window.tiles.detail.address = indirizzo pubblico: { $uri }

journal.window.tiles.detail.readonly = in sola lettura. aperto nell'app di solstone, questo riquadro può leggere il tuo diario e non può aggiungervi nulla, né modificarlo o eliminarlo. tiene una piccola raccolta di impostazioni proprie.

journal.window.tiles.detail.version = versione { $cid }

journal.window.tiles.empty.body = chiedi a un agente connesso di creare una vista per il tuo diario, aggiungi un file .tile dal tuo dispositivo oppure incolla un indirizzo pubblico di riquadro.

journal.window.tiles.empty.heading = ancora nessun riquadro

journal.window.tiles.heading = riquadri

journal.window.tiles.lede = apri un riquadro del tuo diario, o fissalo nella schermata di inizio dell'app di solstone.

journal.window.tiles.load.error.fallback = non è stato possibile connettersi al tuo diario in questo momento. riprova tra un momento.

journal.window.tiles.load.error.heading = non è stato possibile caricare i tuoi riquadri

journal.window.tiles.loading = caricamento dei riquadri…

journal.window.tiles.origin.agent = creato da { $agent }

journal.window.tiles.origin.atproto.handle = da @{ $handle }

journal.window.tiles.origin.atproto.nohandle = un riquadro pubblico

journal.window.tiles.origin.file = aggiunto da un file

journal.window.tiles.origin.file.named = aggiunto da { $filename }

journal.window.tiles.placeholder.browser.open.mac = apri nell'app di solstone

journal.window.tiles.placeholder.offline.body = il tuo diario non è raggiungibile in questo momento. riconnettiti per aprire questo riquadro.

journal.window.tiles.placeholder.remove = rimuovi riquadro

journal.window.tiles.placeholder.unavailable.body = l'app di solstone non ha potuto aprire la vista del riquadro proprio ora. riprova, oppure continua a gestire questo riquadro qui.

journal.window.tiles.placeholder.unavailable.heading = non è stato possibile aprire { $name } in questo momento.

journal.window.tiles.placeholder.unsupported.body = questo dispositivo o questa versione dell'app non ha ancora la vista isolata del riquadro. puoi ancora fissare, aggiornare o rimuovere { $name } qui.

journal.window.tiles.placeholder.unsupported.heading = questo dispositivo o questa versione dell'app non può ancora aprire i riquadri.

journal.window.tiles.readonly.banner = questo diario è in sola lettura in questo momento. puoi guardare l'elenco dei riquadri; aprire, aggiungere, fissare, aggiornare o rimuovere è disattivato.

journal.window.tiles.receipt.opened = aperto { $name } nell'app di solstone.

journal.window.tiles.receipt.pinned = fissato { $name } nella schermata di inizio dell'app di solstone.

journal.window.tiles.receipt.unpinned = tolto { $name } dalla schermata di inizio.

journal.window.tiles.receipt.up.to.date = { $name } è già aggiornato.

journal.window.tiles.receipt.update.found = trovata una versione più recente di { $name }. non è ancora cambiato nulla.

journal.window.tiles.remove.body = i tuoi ricordi restano intatti. rimuovere { $name } lo toglie dalla schermata di inizio dell'app di solstone e cancella le impostazioni salvate.

journal.window.tiles.remove.confirm = rimuovi riquadro

journal.window.tiles.remove.heading = rimuovere questo riquadro?

journal.window.tiles.remove.keep = tieni il riquadro

journal.window.tiles.remove.receipt = rimosso { $name }. i tuoi ricordi non sono stati toccati.

journal.window.tiles.standard.note = i riquadri si basano su Web Tiles, uno standard aperto.

journal.window.tiles.starter.heading = chiedi un riquadro al tuo agente

journal.window.tiles.starter.prompt.people = "fammi un riquadro che mostra con chi ho parlato di più questo mese."

journal.window.tiles.starter.prompt.places = "fammi un riquadro che elenca i posti che ho visitato questa settimana."

journal.window.tiles.starter.prompt.sleep = "fammi un riquadro che mostra il mio sonno e i passi a piedi, affiancati, per gli ultimi 14 giorni."

journal.window.tiles.suggested.action.add = aggiungi

journal.window.tiles.suggested.action.add.pin = aggiungi e fissa

journal.window.tiles.suggested.action.dismiss = ignora

journal.window.tiles.suggested.count = { $quantity ->
        [one] 1 in attesa
        [many] { $count } in attesa
       *[other] { $count } in attesa
    }

journal.window.tiles.suggested.heading = suggeriti dai tuoi agenti

journal.window.tiles.suggested.meta = suggerito da { $agent } · non ancora aggiunto

journal.window.tiles.suggested.note = non parte nulla finché non lo aggiungi e lo apri. gli agenti non possono aggiungere o fissare riquadri da soli.

journal.window.tiles.suggested.receipt.added = aggiunto { $name }.

journal.window.tiles.suggested.receipt.added.pinned = aggiunto { $name } e fissato nella schermata di inizio dell'app di solstone.

journal.window.tiles.suggested.receipt.dismissed = ignorato il riquadro suggerito. il tuo diario non è stato toccato.

journal.window.tiles.update.action.apply = aggiorna

journal.window.tiles.update.action.dismiss = ignora

journal.window.tiles.update.banner = è disponibile una versione più recente. non cambia nulla finché non la aggiorni. le impostazioni salvate restano.

journal.window.tiles.update.file.loaded = caricata una versione più recente di { $name }. scegli aggiorna quando vuoi.

journal.window.tiles.update.meta.agent = inviato da { $agent } · versione { $cid }

journal.window.tiles.update.meta.atproto = nuova versione pubblica · { $cid }

journal.window.tiles.update.meta.file = nuova versione da file · { $cid }

journal.window.tiles.update.receipt.applied = aggiornato { $name }. le impostazioni salvate sono rimaste.

journal.window.tiles.update.receipt.dismissed = ignorata la versione più recente di { $name }.

journal.window.tiles.update.wasm.hint = questa versione più recente sembra usare WebAssembly, che non è supportato nella vista del riquadro dell'app di solstone.

journal.window.tiles.wasm.hint = sembra usare WebAssembly, che non è supportato nella vista del riquadro dell'app di solstone.

journal.window.view.tiles.description = vedi, aggiungi e gestisci i riquadri nel tuo diario

journal.window.view.tiles.label = riquadri

journal.window.view.tiles.source = basato su Web Tiles, uno standard aperto


journal.window.home.languages.hosted.unavailable.heading = il parlato in { $language } non passa dall'elaborazione confidenziale

journal.window.home.languages.hosted.unavailable.action = apri il ragionamento

journal.window.home.languages.hosted.unavailable.tell = vorremmo sapere cosa funziona per te e cosa no. faccelo sapere quando vuoi con "crea una segnalazione" nel supporto.

journal.window.health.speech.packs.row.title = file del parlato per { $language }

journal.window.health.speech.packs.state.downloading = download in corso dei file del parlato per { $language }

journal.window.health.speech.packs.state.downloading.received.only = download in corso dei file del parlato per { $language } ({ $received } scaricati)

journal.window.health.speech.packs.state.verifying = controllo in corso dei file del parlato per { $language }

journal.window.health.speech.packs.state.offline = in attesa di riprovare il download per { $language }

journal.window.health.speech.packs.state.metered = download per { $language } in pausa su rete a consumo

journal.window.health.speech.packs.state.manual = file del parlato per { $language } non installati

journal.window.health.speech.packs.state.suppressed = file del parlato per { $language } disattivati per questo diario

journal.window.health.speech.packs.state.low.disk = spazio su disco insufficiente per i file del parlato per { $language }

journal.window.health.speech.packs.state.failed = non è stato possibile terminare la configurazione del parlato per { $language }

journal.window.health.speech.packs.state.update.failed = i file del parlato per { $language } funzionano (aggiornamento non riuscito)

journal.window.health.speech.packs.state.update.metered = i file del parlato per { $language } funzionano (aggiornamento in pausa su rete a consumo)

journal.window.health.speech.packs.state.hosted.unavailable = l'elaborazione confidenziale non trascrive in { $language }

journal.window.health.speech.packs.state.target.unsupported = il computer del tuo diario non può eseguire la trascrizione locale in { $language }

journal.window.health.speech.packs.state.unsupported.language = la trascrizione in { $language } non è disponibile

journal.window.health.speech.packs.state.unknown = non è stato possibile controllare i file del parlato per { $language }

journal.window.health.speech.packs.state.unknown.generic = non è stato possibile controllare i file del parlato

journal.window.health.speech.packs.explanation.offline = il computer del tuo diario non è riuscito a raggiungere updates.solstone.app. { $saved } salvati finora; riproverà automaticamente.

journal.window.health.speech.packs.explanation.offline.zero.saved = il computer del tuo diario non è riuscito a raggiungere updates.solstone.app. riproverà automaticamente.

journal.window.health.speech.packs.explanation.metered = i download automatici si mettono in pausa su una connessione a consumo. il computer del tuo diario scaricherà i file del parlato per { $language } su una rete non a consumo per le registrazioni in attesa o nuove impostate su { $language }, oppure puoi avviare il download nelle impostazioni di trascrizione.

journal.window.health.speech.packs.explanation.manual = i download automatici dei pacchetti del parlato sono disattivati per questo diario. installa { $language } nelle impostazioni di trascrizione.

journal.window.health.speech.packs.explanation.suppressed = { $language } è stato rimosso o annullato per questo diario. installalo nelle impostazioni di trascrizione, oppure cambia la lingua delle registrazioni in attesa nella vista ricordi.

journal.window.health.speech.packs.explanation.low.disk = servono circa { $required } liberi sul computer del tuo diario ({ $free } liberi in questo momento). libera spazio lì, poi riprova nelle impostazioni di trascrizione.

journal.window.health.speech.packs.explanation.failed = apri le impostazioni di trascrizione per riprovare.

journal.window.health.speech.packs.explanation.update.failed = i file del parlato già installati per { $language } continuano a trascrivere come al solito. apri le impostazioni di trascrizione per riprovare l'aggiornamento.

journal.window.health.speech.packs.explanation.update.metered = i file del parlato già installati per { $language } continuano a trascrivere come al solito. apri le impostazioni di trascrizione per scaricare l'aggiornamento sulla connessione a consumo, oppure attendi una rete non a consumo.

journal.window.health.speech.packs.explanation.hosted.unavailable.can.local = l'audio in attesa resta nel tuo diario e non viene inviato fuori. per trascrivere in { $language } sul computer del tuo diario, disattiva "trascrivi l'audio tramite il servizio" nella vista di ragionamento.

journal.window.health.speech.packs.explanation.hosted.unavailable.no.local = l'audio in attesa resta nel tuo diario e non viene inviato fuori.

journal.window.health.speech.packs.explanation.unsupported.language = la trascrizione in { $language } non è disponibile in questa versione. le registrazioni in attesa restano nel tuo diario.

journal.window.health.speech.packs.explanation.unknown = non è stato possibile leggere lo stato locale per { $language } in questo momento.

journal.window.health.speech.packs.explanation.unknown.generic = non è stato possibile leggere lo stato locale dei file del parlato in questo momento.

journal.window.health.speech.packs.waiting = { $count ->
    [one] 1 registrazione in attesa
    [many] { $count } di registrazioni in attesa
   *[other] { $count } registrazioni in attesa
}

journal.window.health.speech.packs.open.transcripts = vedi in ricordi

journal.window.health.speech.packs.open.settings = apri le impostazioni di trascrizione

journal.window.health.speech.packs.open.thinking = apri il ragionamento
journal.window.health.ocr.packs.explanation.failed = apri le impostazioni del profilo per riprovare.
journal.window.health.ocr.packs.explanation.low.disk = il computer del tuo diario ha bisogno di circa { $required } liberi ({ $free } liberi in questo momento). libera spazio lì, poi riprova nelle impostazioni del profilo.
journal.window.health.ocr.packs.explanation.low.disk.unknown.free = non è stato possibile controllare lo spazio libero sul computer del tuo diario; servono circa { $required } liberi. controlla lo spazio libero lì, poi riprova nelle impostazioni del profilo.
journal.window.health.ocr.packs.explanation.offline = il computer del tuo diario non ha potuto connettersi a updates.solstone.app. { $saved } salvati finora; riproverà automaticamente.
journal.window.health.ocr.packs.explanation.offline.manual = { $saved } salvati finora. apri le impostazioni del profilo per riprovare quando il computer del tuo diario sarà di nuovo in linea.
journal.window.health.ocr.packs.explanation.offline.manual.zero.saved = apri le impostazioni del profilo per riprovare quando il computer del tuo diario sarà di nuovo in linea.
journal.window.health.ocr.packs.explanation.offline.zero.saved = il computer del tuo diario non ha potuto connettersi a updates.solstone.app. riproverà automaticamente.
journal.window.health.ocr.packs.explanation.unknown = non è stato possibile leggere lo stato locale per { $language } in questo momento.
journal.window.health.ocr.packs.explanation.waiting.metered = i download automatici si mettono in pausa quando il computer del tuo diario è su una connessione a consumo. connettilo a una rete non a consumo e avvia il download nelle impostazioni del profilo, oppure scegli scarica comunque lì.
journal.window.health.ocr.packs.open.settings = apri le impostazioni del profilo
journal.window.health.ocr.packs.row.title = file di testo dello schermo e dei PDF per { $language }
journal.window.health.ocr.packs.state.downloading = download in corso dei file di testo dello schermo e dei PDF per { $language }
journal.window.health.ocr.packs.state.downloading.received.only = download in corso dei file di testo dello schermo e dei PDF per { $language } ({ $received } scaricati)
journal.window.health.ocr.packs.state.failed = non è stato possibile completare il download del testo dello schermo e dei PDF per { $language }
journal.window.health.ocr.packs.state.low.disk = spazio libero insufficiente per i file di testo dello schermo e dei PDF per { $language }
journal.window.health.ocr.packs.state.offline = in attesa di riprovare il download del testo per { $language }
journal.window.health.ocr.packs.state.offline.manual = non è stato possibile connettersi a updates.solstone.app per i file di testo per { $language }
journal.window.health.ocr.packs.state.unknown = non è stato possibile controllare i file di testo dello schermo e dei PDF per { $language }
journal.window.health.ocr.packs.state.verifying = controllo in corso dei file di testo dello schermo e dei PDF per { $language }
journal.window.health.ocr.packs.state.waiting.metered = download del testo per { $language } in pausa su rete a consumo
journal.window.home.originals.back.today = torna a oggi
journal.window.home.originals.card.items.total = { $quantity ->
    [one] { $total_count } elemento in attesa
    [many] { $total_count } di elementi in attesa
   *[other] { $total_count } elementi in attesa
}
journal.window.home.originals.page.title = originali da rivedere
journal.window.loading.memories = caricamento dei ricordi…
journal.window.loading.threads = caricamento delle tracce…
journal.window.view.atmosphere.description = fai del tuo diario il tuo server di dati personali Atmosphere, oppure connetti un account esistente.
journal.window.view.atmosphere.label = Atmosphere
journal.window.view.atmosphere.source = il tuo diario e le directory pubbliche di Atmosphere
journal.window.view.memories.description = foto, conversazioni e luoghi di un giorno nel tuo diario
journal.window.view.memories.label = ricordi
journal.window.view.memories.source = dai tuoi dispositivi e dalle importazioni
journal.window.tiles.offers.dismissed = suggerimento ignorato.
journal.window.tiles.offers.heading = riquadri da provare
journal.window.tiles.offers.note = scegli un riquadro da aggiungere al tuo diario. viene eseguito solo quando lo apri.
journal.window.tiles.offers.public = il tuo diario scarica questo riquadro pubblico quando lo aggiungi.
journal.window.tiles.offers.unavailable = non è stato possibile caricare i riquadri da provare.

journal.window.home.visible.text.say.something.next = . di' qualcosa e apparirà nel prossimo.
journal.window.items.error.more = non è stato possibile caricare altri elementi. riprova.
journal.window.search.glow.modality.tapped = toccato
journal.window.shared.app.label.disable = disattiva
journal.window.shared.import.item.source.apple.journal = Apple Journal
journal.window.shared.import.item.source.apple.notes = Note di Apple
journal.window.shared.import.item.source.day.one = Day One
journal.window.shared.import.item.source.daylio = Daylio
journal.window.shared.import.item.source.google.keep = Google Keep
journal.window.shared.import.item.source.old.blogs = vecchi blog
journal.window.shared.status.pane.post.failed = non è stato possibile completare l'azione. riprova.
journal.window.shared.status.pane.security.device.update.generic = all'app di solstone su { $device_name } manca una correzione di sicurezza.
journal.window.shared.status.pane.security.journal.update.generic = al tuo diario manca una correzione di sicurezza.
journal.window.shared.status.pane.security.unnamed.device.update.generic = all'app di solstone su uno dei tuoi dispositivi manca una correzione di sicurezza.
journal.window.year.days.scroll.earlier = scorri a sinistra per i mesi precedenti

journal.setup.recovery.check = controlla stato del ripristino
journal.setup.recovery.checking = controllo stato del ripristino in corso…
journal.setup.recovery.continue = continua il ripristino
journal.setup.recovery.credentials.incomplete = inserisci entrambe le credenziali di archiviazione.
journal.setup.recovery.credentials.update = aggiorna le credenziali di archiviazione
journal.setup.recovery.details = dettagli del ripristino
journal.setup.recovery.key.hide = nascondi chiave
journal.setup.recovery.key.label = chiave di ripristino
journal.setup.recovery.key.required = inserisci la tua chiave di ripristino.
journal.setup.recovery.key.show = mostra chiave
journal.setup.recovery.region = regione (facoltativa)
journal.setup.recovery.restoring = ripristino del tuo diario in corso...
journal.setup.recovery.result.unread = non è stato possibile leggere l'esito del ripristino. controlla stato del ripristino.
journal.setup.recovery.secret.hide = nascondi segreto
journal.setup.recovery.secret.show = mostra segreto
journal.setup.recovery.stop = interrompi ripristino
journal.setup.recovery.stop.unread = non è stato possibile leggere l'esito dell'arresto. controlla stato del ripristino.
journal.setup.recovery.unavailable = il registro del ripristino non può essere usato, quindi il tuo diario non è pronto. chiedi aiuto e fino ad allora lascia il backup com'è: potrebbe contenere l'unica copia del tuo diario.
journal.setup.recovery.unfinished = il ripristino non è terminato. inserisci la tua chiave di ripristino per continuare.
journal.setup.restore.application.key.id = ID della chiave di applicazione
journal.setup.restore.back = avvia invece un nuovo diario
journal.setup.restore.choose = scegli un backup
journal.setup.restore.door = ripristina da un backup
journal.setup.restore.explanation = il tuo diario inizia con il backup che scegli.
journal.setup.restore.find = trova backup
journal.setup.restore.finding = ricerca dei tuoi backup in corso...
journal.setup.restore.heading = ripristino del tuo diario
journal.setup.restore.latest = · più recente
journal.setup.restore.none = non c'è nessun backup di un diario in quella destinazione.
journal.setup.restore.older = mostra backup meno recenti
journal.setup.restore.reason.integrity.failed = il backup non ha superato il controllo di integrità e potrebbe essere danneggiato, quindi il tuo diario non è pronto per l'uso. avvia invece un nuovo diario o chiedi aiuto su { $support }.
journal.setup.restore.reason.integrity.unverified = il tuo diario è stato copiato, ma il controllo successivo non ha potuto confermare che il backup sia integro, quindi il tuo diario non è ancora pronto per l'uso. riprova oppure avvia un nuovo diario.
journal.setup.restore.reason.space = non c'è abbastanza spazio libero per questo ripristino, quindi non è cambiato niente. libera un po' di spazio, poi riprova.
journal.setup.restore.reason.stopped = il ripristino si è fermato a metà, quindi il tuo diario non è pronto per l'uso. riprova o avvia invece un nuovo diario.
journal.setup.restore.start = ripristina il tuo diario
journal.setup.restore.starting = avvio del ripristino in corso...
journal.setup.thinking.requirements = requisiti
journal.window.search.transactions.only = solo transazioni

journal.setup.recovery.unfinished.storage = ripristino non ancora terminato. inserisci la chiave di ripristino ed entrambe le credenziali di archiviazione per continuare.

journal.window.body.empty.choice.apple = importa un'esportazione di Apple Health

journal.window.body.empty.choice.garmin = connetti Garmin

journal.window.body.empty.choice.oura = connetti Oura

journal.window.body.empty.choice.strava = importa un download di Strava

journal.window.body.empty.computer = Apple Health, Oura e Garmin richiedono un diario in esecuzione su un computer.

journal.window.body.empty.lead = qui non c'è ancora niente. importa i tuoi allenamenti e gli altri dati del corpo:

journal.window.home.narrative.coverage.day = { $activity_quantity ->
    [one] scritto a partire da { $count } attività di oggi.
    [many] scritto a partire da { $count } di attività di oggi.
   *[other] scritto a partire da { $count } attività di oggi.
    }

journal.window.home.narrative.coverage.day.since = { $activity_quantity ->
    [one] scritto a partire da { $count } attività di oggi e da ciò che il tuo diario ha elaborato dal { $start_time }.
    [many] scritto a partire da { $count } di attività di oggi e da ciò che il tuo diario ha elaborato dal { $start_time }.
   *[other] scritto a partire da { $count } attività di oggi e da ciò che il tuo diario ha elaborato dal { $start_time }.
    }

journal.window.home.originals.group.delete.heading = eliminare gli originali di { $group_name }?

journal.window.home.originals.group.delete.permanent = { $quantity ->
    [one] 1 originale ({ $size }) viene eliminato ora, senza passare dal cestino.
    [many] { $original_count } di originali ({ $size }) vengono eliminati ora, senza passare dal cestino.
   *[other] { $original_count } originali ({ $size }) vengono eliminati ora, senza passare dal cestino.
    }

journal.window.home.originals.group.delete.rest = il testo, le note e tutto il resto restano.

journal.window.home.originals.group.delete.trash = { $quantity ->
    [one] 1 originale ({ $size }) va nel cestino.
    [many] { $original_count } di originali ({ $size }) vanno nel cestino.
   *[other] { $original_count } originali ({ $size }) vanno nel cestino.
    }

journal.window.home.originals.group.heading = per mese e dispositivo

journal.window.home.originals.group.keep.backup = quelli che il tuo backup ha copiato torneranno in questo elenco dopo il prossimo backup.

journal.window.home.originals.group.keep.count = { $quantity ->
    [one] 1 originale ({ $size }) resta dov'è.
    [many] { $original_count } di originali ({ $size }) restano dove sono.
   *[other] { $original_count } originali ({ $size }) restano dove sono.
    }

journal.window.home.originals.group.keep.heading = tenere per ora gli originali di { $group_name }?

journal.window.home.originals.group.keep.retention = quelli contrassegnati dalle impostazioni di conservazione torneranno in questo elenco la prossima volta che viene ricostruito, cioè ogni giorno.

journal.window.home.originals.group.left.count = { $quantity ->
    [one] resta 1 originale.
    [many] restano { $original_count } di originali.
   *[other] restano { $original_count } originali.
    }

journal.window.home.originals.group.left.none = qui non resta niente da decidere.

journal.window.home.originals.group.left.out = { $quantity ->
    [one] 1 registrazione non fa parte di questa azione. rivedila da sola.
    [many] { $recording_count } di registrazioni non fanno parte di questa azione. rivedile una alla volta.
   *[other] { $recording_count } registrazioni non fanno parte di questa azione. rivedile una alla volta.
    }

journal.window.home.originals.group.nothing.done = non è stato eliminato nulla né tolto dall'elenco.

journal.window.home.originals.group.one.by.one = uno alla volta

journal.window.home.originals.group.open = mostra solo questi

journal.window.home.originals.group.progress.delete = { $quantity ->
    [one] eliminazione in corso: { $done_count } su 1 originale finora.
    [many] eliminazione in corso: { $done_count } su { $original_count } di originali finora.
   *[other] eliminazione in corso: { $done_count } su { $original_count } originali finora.
    }

journal.window.home.originals.group.progress.keep = { $quantity ->
    [one] conservazione in corso: { $done_count } su 1 originale finora.
    [many] conservazione in corso: { $done_count } su { $original_count } di originali finora.
   *[other] conservazione in corso: { $done_count } su { $original_count } originali finora.
    }

journal.window.home.originals.group.show.all = mostra tutti gli originali

journal.window.home.originals.group.show.more = mostra altro ({ $group_count })

journal.window.home.originals.group.stay.open = tieni questa pagina visibile finché non termina. si ferma se la lasci o passi ad altro.

journal.window.home.originals.group.stop = ferma

journal.window.home.originals.group.stopped.changed = si è fermata perché uno di questi è cambiato dopo la tua risposta.

journal.window.home.originals.group.stopped.days = si è fermata perché il numero di giorni in cui gli originali restano nel cestino è cambiato dopo la tua risposta.

journal.window.home.originals.group.stopped.hidden = si è fermata perché questa pagina non era visibile.

journal.window.home.originals.group.stopped.left = { $group_name }: si è fermata quando hai lasciato questa pagina. potrebbe aver finito gli originali su cui stava già lavorando. ciò che è elencato qui è quello che resta.

journal.window.home.originals.group.stopped.look = rivedi a parte questa registrazione:

journal.window.home.originals.group.stopped.notkept = si è fermata perché non è stato possibile togliere alcuni di questi dall'elenco.

journal.window.home.originals.group.stopped.owner = l'hai fermata tu.

journal.window.home.originals.group.stopped.partial = si è fermata perché uno di questi non è andato come previsto.

journal.window.home.originals.group.stopped.refused = non è stato possibile iniziare con il gruppo successivo di originali. qualcos'altro potrebbe usare questi originali, come un backup o il tuo diario aperto in un'altra finestra.

journal.window.home.originals.group.stopped.unknown = si è fermata perché non è chiaro cosa sia successo agli ultimi.

journal.window.home.originals.group.stopped.unread = si è fermata perché non è stato possibile leggere i prossimi.

journal.window.home.originals.group.stopping = arresto in corso. in attesa che finisca quelli su cui sta lavorando.

journal.window.home.originals.group.unfinished = { $quantity ->
    [one] l'eliminazione di 1 registrazione non è terminata. puoi completarla dall'elenco qui sotto.
    [many] l'eliminazione di { $recording_count } di registrazioni non è terminata. puoi completarle dall'elenco qui sotto.
   *[other] l'eliminazione di { $recording_count } registrazioni non è terminata. puoi completarle dall'elenco qui sotto.
    }

journal.window.home.originals.group.unread = non è stato possibile leggere questi originali. non è stato eliminato nulla.

journal.window.home.originals.group.wait = è in corso un'eliminazione. potrai eliminare o tenere altri elementi quando finisce.

journal.window.home.originals.receipt.placed.unknown = { $quantity ->
    [one] 1 originale è stato eliminato o spostato nel cestino. non è stato possibile leggere il cestino, quindi non è chiaro quale delle due cose sia avvenuta.
    [many] { $original_count } di originali sono stati eliminati o spostati nel cestino. non è stato possibile leggere il cestino, quindi non è chiaro quale delle due cose sia avvenuta.
   *[other] { $original_count } originali sono stati eliminati o spostati nel cestino. non è stato possibile leggere il cestino, quindi non è chiaro quale delle due cose sia avvenuta.
    }

journal.window.home.originals.row.says.described = descrizione: { $words }

journal.window.home.originals.row.says.heard = sentito: "{ $words }"

journal.window.home.originals.row.says.not.read = non ancora letto, quindi non ci sono parole da mostrare.

journal.window.home.originals.row.says.nothing.heard = nessun parlato trovato.

journal.window.home.originals.row.says.nothing.shown = nessuna parola trovata sullo schermo.

journal.window.home.originals.row.says.private = hai scelto di lasciare fuori questo elemento, quindi non ci sono parole da mostrare.

journal.window.home.originals.row.says.shown = sullo schermo: "{ $words }"

journal.window.home.originals.row.says.unreadable = non è stato possibile leggere le parole.

journal.window.home.week.days.no.memory = nessun ricordo qui per { $days }.

journal.window.home.week.days.nothing.shared = niente nel tuo diario per { $days }.

journal.window.items.filters.toggle = filtra

journal.window.items.filters.toggle.on = filtro: attivo

journal.window.items.reader.imported = importato { $day }

journal.window.items.screenshot.untitled = screenshot

journal.window.shared.list.next = { $items }, { $next }

journal.window.shared.list.and = { $leading } e { $last }

journal.window.tiles.lede.browser = i riquadri si aprono nell'app di solstone. qui puoi aggiungerli, fissarli e rimuoverli.

journal.window.year.thread.group.came.up.once = compaiono un solo giorno

journal.window.year.thread.group.seen.once = visti una volta

journal.setup.restore.reason.configuration.unconfirmed = il tuo diario è stato ripristinato, ma non è stato possibile confermare le impostazioni di backup. apri il tuo diario e controlla che il backup cifrato sia attivo.

journal.window.body.workout.trash.recovers.until.when = { $when ->
    [today] viene cancellato oggi, a meno che tu non lo recuperi.
    [tomorrow] viene cancellato domani, a meno che tu non lo recuperi.
   *[date] viene cancellato { $erase_day }, a meno che tu non lo recuperi.
    }

journal.window.shared.day.grid.range.first = l'intervallo inizia { $start_day }. scegli l'ultimo giorno.

journal.window.shared.day.grid.range.last = chiude l'intervallo da { $start_day }

journal.window.shared.day.grid.range.shown = visualizzazione da { $first_day } a { $last_day }

journal.window.shared.diagnostic.console.context = contesto

journal.window.shared.diagnostic.console.reference = riferimento

journal.window.shared.diagnostic.console.time = ora

journal.window.shared.gate.drawer.not.measured = n/d

journal.window.shared.gate.drawer.seconds = { $seconds } s

journal.window.shared.gate.drawer.statements = frasi

journal.window.shared.status.pane.visible.text.update.status.unknown = non è possibile sapere se c'è un aggiornamento

journal.window.shell.connection.details = dettagli della connessione

journal.window.home.originals.copy.done.declined.gone = l'elemento scelto non è più nell'elenco. potrebbe essere già stato eliminato o conservato.

journal.window.home.originals.copy.done.declined.gone.some = alcuni degli elementi scelti non sono più nell'elenco, quindi non è cambiato niente. scegli di nuovo tra quelli rimasti.

journal.window.search.response.segment.several.folders = più di un segmento corrisponde a { $segment }: { $folders }. leggi un file in uno di questi tramite il suo { $slot1 }.

journal.window.search.response.segment.several.streams = più di un segmento corrisponde a { $segment }: { $folders }. scegline uno con { $slot1 } ({ $streams }), oppure leggi un file in uno di questi tramite il suo { $slot2 }.

journal.window.search.response.stream.misplaced = { $slot1 } richiede { $slot2 } e non può essere combinato con { $slot3 }

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your.many = il tuo diario non ha potuto controllare i backup proprio ora, quindi li lascia come sono. per rimuovere questi elementi anche dai backup, aspetta e cancellali più tardi.

journal.window.view.activities.keywords = attività, giorno, calendario, faccette, fatto, riunioni, impegni

journal.window.view.agents.keywords = agenti, claude, chatgpt, mcp, connetti, solstone.me, ia, assistente, accesso, privacy

journal.window.view.atmosphere.keywords = Atmosphere, Bluesky, PDS, AT Protocol, handle, solstone.me, Spaces

journal.window.view.backup.keywords = backup, ripristino, ripristina, chiave, cifrato, copia, recupero, cloud

journal.window.view.body.keywords = corpo, salute, sonno, allenamento, strava, oura, apple, cuore, passi, peso, fitness

journal.window.view.curation.keywords = suggerimenti, revisione, rivedi, duplicati, unisci, cura

journal.window.view.entities.keywords = entità, persone, nomi, organizzazioni, aziende, progetti, strumenti, contatti, luoghi

journal.window.view.experiences.keywords = esperienze, episodi, racconti, in evidenza, momenti, giorni, attività

journal.window.view.export.keywords = esportazione, esporta, zip, scarica, sposta, portabile, copia

journal.window.view.health.keywords = stato, errori, elaborazione, funzionamento, problema, guasto, lento, aggiornamento, versione

journal.window.view.home.keywords = oggi, inizio, ieri, riepilogo, settimana

journal.window.view.import.keywords = importazione, importa, carica, chatgpt, claude, gemini, calendario, note, strava, file, aggiungi

journal.window.view.items.keywords = elementi, documenti, note, pdf, foto, screenshot, trascrizioni, cartelle, importazioni, file, immagini

journal.window.view.map.keywords = mappa, posizione, luoghi, dove, gps, viaggi, spostamenti

journal.window.view.memories.date.holds = contiene elementi

journal.window.view.memories.keywords = ricordi, trascrizioni, giorno, cronologia, foto, conversazioni, luoghi, audio, schermo, registrazione, detto, sentito, ascolto

journal.window.view.network.keywords = rete, dispositivi, abbina, telefono, computer, privata, link, qr, wifi, wi-fi, internet, connessione, tablet

journal.window.view.notifications.keywords = notifiche, avvisi, cronologia, aggiornamenti

journal.window.view.search.keywords = ricerca, cerca, trova

journal.window.view.settings.keywords = impostazioni, profilo, faccette, chiavi, archiviazione, conservazione, trascrizione, password, accesso, lingua, fuso orario, privacy, elimina, cestino, registri

journal.window.view.sources.keywords = fonti, dispositivi, audio, schermo, aggiunte, microfono, fotocamera, email, browser, telefono, privacy

journal.window.view.speakers.keywords = parlanti, voce, voci, chi, parlato, parlante

journal.window.view.stats.keywords = statistiche, utilizzo, token, disco, ore, numeri, spazio, archiviazione

journal.window.view.support.keywords = supporto, aiuto, segnala, bug, problema, contatto, domanda

journal.window.view.thinking.keywords = ragionamento, modello, ia, elaborazione, locale, claude, gemini, gpt, esecuzioni, chatgpt, chiave api, privacy

journal.window.view.tiles.keywords = riquadri, web tiles, viste, app, dasl

journal.window.view.year.keywords = anno, anni, calendario, luoghi, persone, nomi, settimane

journal.window.shared.app.timeout.stalled = la risposta è iniziata, poi non è arrivato più niente per { $seconds } secondi.
journal.window.shared.app.timeout.waiting = non è arrivata nessuna risposta entro { $seconds } secondi.
journal.window.shared.app.window.explanation.checking.the.trash.for.originals = controllo della presenza di originali nel cestino in corso…
journal.window.shared.app.window.explanation.couldn.t.check.the.trash.for = non è stato possibile controllare la presenza di originali nel cestino, quindi non puoi ancora cancellare questo elemento.
journal.window.shared.app.window.explanation.removal.from.your.backups.also.includes = la rimozione dai tuoi backup include anche le copie degli originali danneggiati risalenti a prima che finissero nel cestino. quelle copie possono includere l'ultima integra.
journal.window.shared.app.window.explanation.the.damaged.originals.stay.in.the.trash = gli originali danneggiati restano nel cestino fino alla loro data di cancellazione. una volta cancellato il loro segmento, non puoi più recuperarli.

journal.window.home.today.nothing.written.yet = ancora nessun resoconto per oggi. il tuo diario aggiunge contenuti man mano che la giornata prosegue.

journal.window.home.today.summary.not.written.yet = il riepilogo di oggi non è ancora stato scritto.

journal.window.items.reader.photo.text = testo nella foto

journal.window.items.reader.small.copy = piccola copia

journal.window.shared.date.format.source.agent = il tuo agente

journal.window.shared.date.format.source.computer = il tuo computer

journal.window.shared.date.format.source.device = il tuo dispositivo

journal.window.shared.date.format.source.ipad = il tuo ipad

journal.window.shared.date.format.source.iphone = il tuo iphone

journal.window.shared.date.format.source.mac = il tuo mac

journal.window.shared.date.format.source.named = { $source } ({ $name })

journal.window.shared.date.format.source.obsidian.notes = note di Obsidian

journal.window.shared.date.format.source.tablet = il tuo tablet

journal.window.shared.date.format.source.with.kind = { $source } · { $kind }

journal.window.activity.type.meeting = riunione

journal.window.activity.type.coding = programmazione

journal.window.activity.type.browsing = navigazione

journal.window.activity.type.email = email

journal.window.activity.type.messaging = messaggi

journal.window.activity.type.ai.conversation = conversazione IA

journal.window.activity.type.writing = scrittura

journal.window.activity.type.reading = lettura

journal.window.activity.type.video = video

journal.window.activity.type.media = media

journal.window.activity.type.gaming = giochi

journal.window.activity.type.social = social

journal.window.activity.type.planning = pianificazione

journal.window.activity.type.productivity = produttività

journal.window.activity.type.terminal = terminale

journal.window.activity.type.design = design

journal.window.activity.type.music = musica

journal.window.activity.type.idle = inattivo

journal.window.activity.type.workout = allenamento

journal.window.activity.type.sleep = sonno

journal.window.activity.type.mindfulness = consapevolezza

journal.window.activity.type.nap = pisolino

journal.window.body.label.night = notte

journal.window.body.label.nap = pisolino

journal.window.body.label.session = sessione

journal.window.body.label.long.sleep = sonno lungo

journal.window.body.label.late.nap = pisolino tardivo

journal.window.body.label.workout = allenamento

journal.window.body.stage.asleep.core = sonno leggero (Core)

journal.window.body.stage.asleep.deep = sonno profondo

journal.window.body.stage.asleep.light = sonno leggero

journal.window.body.stage.asleep.rem = sonno REM

journal.window.body.stage.asleep.unspecified = sonno non specificato

journal.window.body.stage.asleep = addormentato

journal.window.body.stage.awake = sveglio

journal.window.body.stage.in.bed = a letto

journal.window.body.metric.heart.rate = frequenza cardiaca

journal.window.body.metric.resting.heart.rate = frequenza cardiaca a riposo

journal.window.body.metric.walking.heart.rate.average = frequenza cardiaca media camminando

journal.window.body.metric.hrv.sdnn = variabilità della frequenza cardiaca (SDNN)

journal.window.body.metric.hrv = HRV

journal.window.body.metric.overnight.hrv = HRV notturna

journal.window.body.metric.blood.glucose = glicemia

journal.window.body.metric.oxygen.saturation = saturazione di ossigeno

journal.window.body.metric.spo2 = SpO2

journal.window.body.metric.daily.spo2 = SpO2 giornaliera

journal.window.body.metric.respiratory.rate = frequenza respiratoria

journal.window.body.metric.blood.pressure.systolic = pressione arteriosa sistolica

journal.window.body.metric.blood.pressure.diastolic = pressione arteriosa diastolica

journal.window.body.metric.body.temperature = temperatura corporea

journal.window.body.metric.basal.body.temperature = temperatura basale

journal.window.body.metric.body.mass = massa corporea

journal.window.body.metric.weight = peso

journal.window.body.metric.body.fat.percentage = percentuale di grasso corporeo

journal.window.body.metric.vo2.max = VO2 max

journal.window.body.metric.step.count = conteggio passi

journal.window.body.metric.distance.walking.running = distanza camminata e corsa

journal.window.body.metric.distance.cycling = distanza in bici

journal.window.body.metric.distance.swimming = distanza a nuoto

journal.window.body.metric.flights.climbed = piani saliti

journal.window.body.metric.headache = mal di testa

journal.window.body.metric.dietary.water = assunzione di acqua

journal.window.body.metric.dietary.caffeine = assunzione di caffeina

journal.window.body.metric.dietary.energy.consumed = energia alimentare assunta

journal.window.body.metric.daily.readiness = prontezza giornaliera

journal.window.body.metric.daily.sleep = sonno giornaliero

journal.window.body.metric.daily.movement = movimento giornaliero

journal.window.body.metric.daily.stress = stress giornaliero

journal.window.body.metric.daily.resilience = resilienza giornaliera

journal.window.body.metric.cardiovascular.age = età cardiovascolare

journal.window.body.metric.daily.summary = riepilogo giornaliero

journal.window.body.metric.sleep.scores = punteggi del sonno

journal.window.body.metric.hydration = idratazione

journal.window.body.metric.fitness.age = età di fitness

journal.window.body.metric.menstrual.cycle.summary = riepilogo ciclo mestruale

journal.window.body.metric.menstrual.cycle.day = giorno del ciclo mestruale

journal.window.body.metric.nutrition = nutrizione

journal.setup.welcome.speech.waits = la trasformazione del parlato in { $language } in testo non è ancora pronta, quindi le tue registrazioni audio restano in attesa nel tuo diario. vengono trascritte automaticamente non appena sarà pronta per il tuo diario.

journal.window.body.hide.copy.check = controlla

journal.window.body.hide.copy.no.answer.hide.day = i dati del corpo di { $day } potrebbero essere già nascosti.

journal.window.body.hide.copy.no.answer.unhide.day = i dati del corpo di { $day } potrebbero essere già mostrati di nuovo.

journal.window.body.hide.data.not.hidden = i dati del corpo di { $day } non sono nascosti.

journal.window.health.speech.packs.explanation.not.offered.yet = il tuo diario conserva le registrazioni audio e le trascrive automaticamente non appena la trascrizione in { $language } sarà pronta per il tuo diario.

journal.window.home.languages.waits.body = { $language } ci sta a cuore e stiamo lavorando per supportarlo completamente. i pulsanti e i menu qui non cambiano con l'impostazione della lingua del tuo diario; seguono la lingua del tuo computer quando apri questa vista dall'app del diario o, su linux, eseguendo "solstone journal open". la trasformazione del parlato in { $language } in testo non è ancora pronta, quindi le nuove registrazioni audio restano in attesa nel tuo diario. vengono trascritte automaticamente non appena sarà pronta per il tuo diario.

journal.window.home.originals.row.preview = vedi questo momento

journal.window.more.dock.pins = la barra in basso mostra le prime due fissate.

journal.window.more.unfinished.heading = riprendi da dove avevi lasciato

journal.window.more.unfinished.position = { $at } di { $of }

journal.window.shared.change.page.over = non è andato a buon fine e questa pagina non può più salvare. copia ciò che vuoi tenere, poi riapri la pagina.

journal.window.shared.leave.action = abbandona

journal.window.shared.leave.page.question = se apri questa vista, la pagina si ricarica e ciò che non hai finito andrà perso. aprire comunque?

journal.window.shared.leave.question = se esci ora, ciò che non hai finito andrà perso. abbandonare comunque?

journal.window.shared.look.person.empty = il tuo diario non ha dettagli su { $person_name }, oppure quel nome è stato unito o eliminato.

journal.window.shared.return.label = torna alla vista "{ $view }"

journal.window.shared.return.position = { $position } di { $total }

journal.window.shared.typed.discard = scarta ciò che hai scritto

journal.window.shared.typed.unsaved = hai scritto questo qui e non è salvato: { $text }

journal.window.tiles.add.file.limits = fino a 4 MB di contenuto, 6 MB in caricamento.

journal.window.tiles.suggested.action.add.named = aggiungi { $name }

journal.window.tiles.suggested.action.add.pin.named = aggiungi e fissa { $name }

journal.window.tiles.suggested.action.dismiss.named = ignora { $name }

journal.setup.request.failed = non è stato possibile completare quel passaggio. riprova.

journal.setup.request.unanswered = nessuna risposta

journal.window.home.languages.hosted.unavailable.body = l'audio impostato su { $language } resta in attesa nel tuo diario e non viene inviato fuori. per trascriverlo sul computer del tuo diario, disattiva "trascrivi l'audio tramite il servizio" nella vista di ragionamento.

journal.window.items.notice.degraded.days = non è stato possibile leggere qualcosa di { $days }, quindi questo elenco potrebbe essere incompleto.

journal.window.search.hit.also = anche { $times }

journal.window.search.hit.also.more = { $quantity ->
    [one] { $count } in più
    [many] { $count } in più
   *[other] { $count } in più
}

journal.window.search.status.none.transactions = nessuna transazione corrisponde.

journal.window.search.transactions.everything = cerca tutto

journal.window.home.narrative.coverage.day.part = { $activity_quantity ->
    [one] scritto a partire da { $count } su { $total } attività di oggi, la più lunga e la più recente.
    [many] scritto a partire da { $count } su { $total } di attività di oggi, le più lunghe e le più recenti.
   *[other] scritto a partire da { $count } su { $total } attività di oggi, le più lunghe e le più recenti.
}

journal.window.home.narrative.coverage.day.part.since =
    { $activity_quantity ->
        [one] scritto a partire da { $count } su { $total } attività di oggi, la più lunga e la più recente, e da ciò che il tuo diario ha elaborato dal { $start_time }.
        [many] scritto a partire da { $count } su { $total } di attività di oggi, le più lunghe e le più recenti, e da ciò che il tuo diario ha elaborato dal { $start_time }.
       *[other] scritto a partire da { $count } su { $total } attività di oggi, le più lunghe e le più recenti, e da ciò che il tuo diario ha elaborato dal { $start_time }.
    }

journal.window.home.originals.copy.card.subhead.retention = le tue { $settings_start }impostazioni di conservazione{ $settings_end } hanno contrassegnato questo audio e video originali per l'eliminazione. è elencato anche ciò che un'eliminazione non ha completato. niente di ciò che è segnato viene eliminato senza il tuo assenso.

journal.window.home.shape.suggestions.review = suggerimenti da rivedere

journal.window.home.week.peek.open.briefing = apri il riepilogo →

journal.window.home.week.peek.open.briefing.accessible.name = apri il riepilogo per { $day }

journal.window.search.hit.also.matched = trovato anche qui: { $kinds }
