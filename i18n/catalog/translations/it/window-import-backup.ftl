journal.window.backup.age.backup.failed.clock = tentativo di backup non riuscito · { $recorded_at }

journal.window.backup.age.backup.failed.day = { $quantity ->
    [one] tentativo di backup non riuscito { $count } giorno fa
    [many] tentativo di backup non riuscito { $count } di giorni fa
   *[other] tentativo di backup non riuscito { $count } giorni fa
}

journal.window.backup.age.backup.failed.hour = { $quantity ->
    [one] tentativo di backup non riuscito { $count } ora fa
    [many] tentativo di backup non riuscito { $count } di ore fa
   *[other] tentativo di backup non riuscito { $count } ore fa
}

journal.window.backup.age.backup.failed.minute = { $quantity ->
    [one] tentativo di backup non riuscito { $count } minuto fa
    [many] tentativo di backup non riuscito { $count } di minuti fa
   *[other] tentativo di backup non riuscito { $count } minuti fa
}

journal.window.backup.age.backup.failed.month = { $quantity ->
    [one] tentativo di backup non riuscito { $count } mese fa
    [many] tentativo di backup non riuscito { $count } di mesi fa
   *[other] tentativo di backup non riuscito { $count } mesi fa
}

journal.window.backup.age.backup.failed.second = { $quantity ->
    [one] tentativo di backup non riuscito { $count } secondo fa
    [many] tentativo di backup non riuscito { $count } di secondi fa
   *[other] tentativo di backup non riuscito { $count } secondi fa
}

journal.window.backup.age.backup.failed.week = { $quantity ->
    [one] tentativo di backup non riuscito { $count } settimana fa
    [many] tentativo di backup non riuscito { $count } di settimane fa
   *[other] tentativo di backup non riuscito { $count } settimane fa
}

journal.window.backup.age.elapsed.clock = { $recorded_at }

journal.window.backup.age.elapsed.day = { $quantity ->
    [one] { $count } giorno fa
    [many] { $count } di giorni fa
   *[other] { $count } giorni fa
}

journal.window.backup.age.elapsed.hour = { $quantity ->
    [one] { $count } ora fa
    [many] { $count } di ore fa
   *[other] { $count } ore fa
}

journal.window.backup.age.elapsed.minute = { $quantity ->
    [one] { $count } minuto fa
    [many] { $count } di minuti fa
   *[other] { $count } minuti fa
}

journal.window.backup.age.elapsed.month = { $quantity ->
    [one] { $count } mese fa
    [many] { $count } di mesi fa
   *[other] { $count } mesi fa
}

journal.window.backup.age.elapsed.second = { $quantity ->
    [one] { $count } secondo fa
    [many] { $count } di secondi fa
   *[other] { $count } secondi fa
}

journal.window.backup.age.elapsed.week = { $quantity ->
    [one] { $count } settimana fa
    [many] { $count } di settimane fa
   *[other] { $count } settimane fa
}

journal.window.backup.capacity.gb = { $amount } { $unit }

journal.window.backup.capacity.gib = { $amount } { $unit }

journal.window.backup.capacity.mb = { $amount } { $unit }

journal.window.backup.capacity.mib = { $amount } { $unit }

journal.window.backup.consent.destination.backup.only.days = { $days_quantity ->
    [one] 1 giorno del tuo diario ({ $backup_size }) esiste solo in quel backup.
    [many] { $days } di giorni del tuo diario ({ $backup_size }) esistono solo in quel backup.
   *[other] { $days } giorni del tuo diario ({ $backup_size }) esistono solo in quel backup.
}

journal.window.backup.consent.teardown.backup.only.days = { $days_quantity ->
        [one] il tuo backup tiene l'unica copia di { $days } giorno ({ $backup_size }) di originali meno recenti, quindi il tuo diario non lo elimina ancora. ripristinali prima, poi torna per disattivare ed eliminare il tuo backup.
        [many] il tuo backup tiene l'unica copia di { $days } di giorni ({ $backup_size }) di originali meno recenti, quindi il tuo diario non lo elimina ancora. ripristinali prima, poi torna per disattivare ed eliminare il tuo backup.
       *[other] il tuo backup tiene l'unica copia di { $days } giorni ({ $backup_size }) di originali meno recenti, quindi il tuo diario non lo elimina ancora. ripristinali prima, poi torna per disattivare ed eliminare il tuo backup.
    }

journal.window.backup.copy.action.labels.backup.now = fai il backup ora

journal.window.backup.copy.action.labels.cancel = annulla

journal.window.backup.copy.action.labels.change.destination = cambia la destinazione

journal.window.backup.copy.action.labels.check.cleanup = controlla di nuovo

journal.window.backup.copy.action.labels.cleanup.blocked = non è stato possibile confermare che un'attività del diario si sia fermata. deve fermarsi prima che le azioni di backup continuino.

journal.window.backup.copy.action.labels.cleanup.checking = controllo della disponibilità del backup…

journal.window.backup.copy.action.labels.cleanup.contended = prova a controllare di nuovo tra un momento.

journal.window.backup.copy.action.labels.cleanup.waiting = le azioni di backup sono in attesa

journal.window.backup.copy.action.labels.enable = attiva il backup

journal.window.backup.copy.action.labels.finish.cleanup = finisci di fermare il backup

journal.window.backup.copy.action.labels.finish.task = finisci di fermare l'attività

journal.window.backup.copy.action.labels.finishing.cleanup = arresto del backup…

journal.window.backup.copy.action.labels.finishing.task = arresto dell'attività…

journal.window.backup.copy.action.labels.pause = metti in pausa il backup

journal.window.backup.copy.action.labels.resume = riprendi il backup

journal.window.backup.copy.action.labels.rotate.key = sostituisci la chiave di ripristino

journal.window.backup.copy.action.labels.save.destination = salva la destinazione

journal.window.backup.copy.action.labels.save.retention = salva questi numeri

journal.window.backup.copy.action.labels.start = inizia

journal.window.backup.copy.action.labels.teardown = disattiva ed elimina il backup

journal.window.backup.copy.action.labels.try.again = riprova

journal.window.backup.copy.action.labels.understand = ho capito

journal.window.backup.copy.action.labels.view.key = vedi la chiave di ripristino

journal.window.backup.copy.brand.lock = il tuo diario è sempre privato, solo tuo.

journal.window.backup.copy.confirm.escape = rivedi la chiave

journal.window.backup.copy.confirm.prompt = inserisci la chiave di ripristino che hai appena annotato.

journal.window.backup.copy.destination.edit.checking = controllo della destinazione…

journal.window.backup.copy.destination.edit.confirm.action = usa la nuova destinazione

journal.window.backup.copy.destination.edit.confirm.days.unavailable = non è possibile controllare ora quanti giorni del tuo diario esistono solo in quel backup.

journal.window.backup.copy.destination.edit.confirm.lead = il backup attuale resta intatto dov’è. dopo il cambio, il tuo diario non userà più quella destinazione per i backup o il ripristino.

journal.window.backup.copy.destination.edit.confirm.title = fare il backup in un posto nuovo?

journal.window.backup.copy.destination.edit.keep.hint = lascia tutti e due vuoti per tenere le credenziali che usi ora.

journal.window.backup.copy.destination.edit.lead = cambia il repository, le credenziali o tutti e due. la tua chiave di ripristino resta la stessa.

journal.window.backup.copy.destination.edit.no.change = è già la tua destinazione.

journal.window.backup.copy.destination.edit.partial.credentials = inserisci tutti e due, oppure lascia tutti e due vuoti per tenere le credenziali che usi ora.

journal.window.backup.copy.destination.edit.refusals.auth.failed = la destinazione ha rifiutato le credenziali, quindi non è stato salvato niente. controllale e riprova.

journal.window.backup.copy.destination.edit.refusals.bucket.not.found = queste credenziali non possono aprire un bucket con quel nome, quindi non è stato salvato niente. controlla il nome del bucket nel repository.

journal.window.backup.copy.destination.edit.refusals.destination.unchanged = è già la tua destinazione.

journal.window.backup.copy.destination.edit.refusals.locked = il backup lì è occupato, quindi non è stato salvato niente. riprova tra poco.

journal.window.backup.copy.destination.edit.refusals.repository.key.refused = c'è già un backup lì che la tua chiave di ripristino non può aprire, quindi non è stato salvato niente. scegli un'altra destinazione.

journal.window.backup.copy.destination.edit.refusals.timeout = la destinazione non ha risposto in tempo, quindi non è stato salvato niente. controlla il repository e le credenziali, poi riprova.

journal.window.backup.copy.destination.edit.refusals.unreachable = non è stato possibile aprire la destinazione, quindi non è stato salvato niente. controlla il repository e le credenziali, poi riprova.

journal.window.backup.copy.destination.edit.saved.credentials = salvato. le nuove credenziali aprono il tuo backup.

journal.window.backup.copy.destination.edit.saved.existing = salvato. il tuo diario può aprire lo spazio di backup già lì, quindi userà quello. il salvataggio non controlla se contenga una copia completa, quindi conserva ogni altra copia che hai.

journal.window.backup.copy.destination.edit.saved.new = salvato. lì non c'era ancora un backup, quindi il tuo diario ne ha configurato uno nuovo.

journal.window.backup.copy.destination.field.labels.access.key.id = id della chiave di accesso

journal.window.backup.copy.destination.field.labels.b2.application.key = chiave dell'applicazione

journal.window.backup.copy.destination.field.labels.b2.key.id = id della chiave

journal.window.backup.copy.destination.field.labels.backend = tipo di archiviazione

journal.window.backup.copy.destination.field.labels.repository = repository

journal.window.backup.copy.destination.field.labels.secret.access.key = chiave di accesso segreta

journal.window.backup.copy.destination.modes.byo.desc = il tuo bucket, le tue credenziali. il predefinito.

journal.window.backup.copy.destination.modes.byo.note = { $slot1 } non interviene mai nel processo.

journal.window.backup.copy.destination.modes.byo.title = tuo

journal.window.backup.copy.destination.modes.hosted.cta = configura il backup →

journal.window.backup.copy.destination.modes.hosted.desc = { $slot1 } gestisce per te la parte fuori dal dispositivo.

journal.window.backup.copy.destination.modes.hosted.note = { $slot1 } conserva solo una copia che viene cifrata sul tuo dispositivo prima di essere inviata.

journal.window.backup.copy.destination.modes.hosted.title = gestito da { $slot1 }

journal.window.backup.copy.destination.object.lock.summary = note di configurazione del bucket

journal.window.backup.copy.destination.object.lock.warning = non attivare Compliance-mode Object Lock sul bucket. è in conflitto con la potatura del backup e la pulizia dei lock. se ti serve l'immutabilità, usa Governance mode.

journal.window.backup.copy.destination.reason.labels.auth.failed = la destinazione ha rifiutato la chiave o le credenziali. controlla i dettagli della destinazione e riprova.

journal.window.backup.copy.destination.reason.labels.bucket.not.found = queste credenziali non possono aprire un bucket con quel nome. controlla che il repository usi il nome del bucket, non della tua chiave di archiviazione. se non c'è ancora, crealo con il tuo fornitore dello spazio di archiviazione.

journal.window.backup.copy.destination.reason.labels.locked = la destinazione è occupata. riprova tra poco.

journal.window.backup.copy.destination.reason.labels.repo.exists = la destinazione è raggiungibile e già configurata.

journal.window.backup.copy.destination.reason.labels.repo.missing = la destinazione è raggiungibile e va configurata.

journal.window.backup.copy.destination.reason.labels.timeout = la destinazione ha impiegato troppo tempo a rispondere. riprova tra poco.

journal.window.backup.copy.destination.reason.labels.unreachable = non è stato possibile connettersi alla destinazione. controlla la posizione del backup e riprova.

journal.window.backup.copy.destination.repository.hint = il repository restic per il tuo bucket, per esempio { $slot1 }

journal.window.backup.copy.educate.stakes = per il ripristino servono la tua chiave di ripristino e, in più, i dati del tuo spazio di archiviazione o l’accesso al portale dei servizi. se perdi la chiave, nessuno può ripristinare il tuo backup. nemmeno { $slot1 }.

journal.window.backup.copy.error.intro = non è stato possibile completare l'operazione. riprova e, se succede di nuovo, chiedi aiuto.

journal.window.backup.copy.hosted.location.detail.summary = posizione esatta dello spazio di archiviazione

journal.window.backup.copy.hosted.location.label = archiviazione che { $slot1 } gestisce

journal.window.backup.copy.hosted.manage.label = gestisci il tuo backup nel portale dei servizi →

journal.window.backup.copy.hosted.setup.hint = questo configura il backup cifrato, gestito da { $slot1 }. finisci di attivarlo nel portale dei servizi che si apre, poi torna qui. il tuo diario resta sul tuo dispositivo; solo la copia cifrata va nello spazio di archiviazione che { $slot2 } gestisce, e { $slot3 } non può mai leggerla.

journal.window.backup.copy.intro.bullets.item1 = cifrato sul tuo dispositivo prima di uscire

journal.window.backup.copy.intro.bullets.item2 = opzionale, sempre

journal.window.backup.copy.intro.bullets.item3 = elimina quando vuoi

journal.window.backup.copy.intro.optional = il tuo diario vive sul tuo dispositivo; il backup è opzionale.

journal.window.backup.copy.intro.steps = salverai una chiave di ripristino, poi scegli dove vive il tuo backup cifrato. per il ripristino servono quella chiave e un'altra cosa: i dettagli del tuo spazio di archiviazione, oppure un accesso al portale dei servizi se { $slot1 } gestisce il tuo spazio di archiviazione.

journal.window.backup.copy.intro.subtitle = fai una copia cifrata del tuo diario in un posto sicuro. solo tu puoi leggerla.

journal.window.backup.copy.intro.title = backup cifrato

journal.window.backup.copy.key.clipboard.caveat = se copi la chiave di ripristino, finisce negli appunti. svuota gli appunti dopo averla salvata.

journal.window.backup.copy.key.continue = continua

journal.window.backup.copy.key.copy.failed = non è stato possibile copiare la tua chiave di ripristino. salvala in un file o scrivila prima di continuare.

journal.window.backup.copy.key.copy.label = copia

journal.window.backup.copy.key.pm.caution = conserva la tua chiave di ripristino solo in un gestore di password di cui ti fidi. { $slot1 } non ne consiglia uno specifico.

journal.window.backup.copy.key.save.failed = non è stato possibile salvare la tua chiave di ripristino. copiala o scrivila prima di continuare.

journal.window.backup.copy.key.save.key = salva la chiave di ripristino

journal.window.backup.copy.key.theft.honesty = chiunque abbia la tua chiave di ripristino può leggere tutto ciò che è nel tuo backup. conservala come una password principale.

journal.window.backup.copy.management.destructive.action = disattiva ed elimina il backup

journal.window.backup.copy.management.destructive.caption = questo elimina il tuo backup cifrato e interrompe i nuovi backup. il tuo diario resta intatto.

journal.window.backup.copy.management.pause.caption = interrompe backup, controlli a campione, pulizia e trasferimento dei contenuti multimediali finché non riprendi. il tuo backup, le chiavi e la cronologia restano come sono.

journal.window.backup.copy.management.pause.title = metti in pausa il backup

journal.window.backup.copy.management.paused.body = non parte alcun backup finché non riprendi. il tuo backup resta com'era.

journal.window.backup.copy.management.paused.hosted.note = mettere in pausa non disattiva il backup cifrato nel portale dei servizi.

journal.window.backup.copy.management.paused.title = il backup è in pausa

journal.window.backup.copy.management.retention.hint = il tuo diario conserva la copia più recente di ogni ora, giorno, settimana e mese, fino a questi numeri. la pulizia può rimuovere il resto.

journal.window.backup.copy.management.retention.labels.daily = ogni giorno

journal.window.backup.copy.management.retention.labels.hourly = ogni ora

journal.window.backup.copy.management.retention.labels.monthly = ogni mese

journal.window.backup.copy.management.retention.labels.weekly = ogni settimana

journal.window.backup.copy.management.rotate.key.caption = una volta sostituita la chiave, la vecchia non ripristina più il tuo backup. non ti serve per crearne una nuova qui. il tuo backup resta intatto e il prossimo aggiunge solo ciò che è nuovo. se ne hai lasciato uno in uno spazio di archiviazione precedente, conserva la chiave che avevi allora.

journal.window.backup.copy.management.rotate.key.summary = sostituisci la tua chiave di ripristino

journal.window.backup.copy.management.status.labels.backup.attempt.unknown = l'ultimo tentativo di backup non è noto.

journal.window.backup.copy.management.status.labels.backup.history.note = questo è un risultato passato. non conferma ciò che è conservato nella destinazione attuale del tuo backup, né se è stato verificato.

journal.window.backup.copy.management.status.labels.backup.history.unknown = l'ultimo backup riuscito non è noto.

journal.window.backup.copy.management.status.labels.destination = dove si trova il tuo backup

journal.window.backup.copy.management.status.labels.disabled = disattivato

journal.window.backup.copy.management.status.labels.enabled = attivo

journal.window.backup.copy.management.status.labels.last.backup = ultimo tentativo di backup

journal.window.backup.copy.management.status.labels.last.prune = ultima pulizia

journal.window.backup.copy.management.status.labels.last.successful.backup = ultimo backup riuscito

journal.window.backup.copy.management.status.labels.last.verification = ultimo controllo a campione

journal.window.backup.copy.management.status.labels.not.available = non ancora disponibile

journal.window.backup.copy.management.status.labels.not.yet = non ancora

journal.window.backup.copy.management.status.labels.retention = quante copie tenere

journal.window.backup.copy.management.status.labels.setup = configura la tua chiave di ripristino

journal.window.backup.copy.management.teardown.confirm.prompt = digita delete per confermare

journal.window.backup.copy.management.teardown.gate.unavailable.lead = il tuo diario non ha potuto controllare se ci sono originali meno recenti solo in questo backup. ricontrolla prima di eliminare qualsiasi cosa e si ferma se ne trova che potrebbero essere solo lì, o se non può ancora controllare. altrimenti, questo elimina il tuo backup cifrato e ferma i nuovi backup; versioni precedenti o copie bloccate possono però restare presso il tuo fornitore dello spazio finché non le rimuovi. il tuo diario resta intatto.

journal.window.backup.copy.management.teardown.gate.zero.lead = questo elimina il tuo backup cifrato e interrompe i nuovi backup. il tuo fornitore di spazio di archiviazione può conservare le versioni precedenti o le copie bloccate finché non le rimuovi da lì. il tuo diario resta intatto.

journal.window.backup.copy.management.teardown.restore.first.action = ripristina prima gli originali meno recenti

journal.window.backup.copy.offload.action.error = il trasferimento multimediale non ha potuto completarlo. riprova e, se succede di nuovo, chiedi aiuto.

journal.window.backup.copy.offload.actions.check.preparation = controlla la preparazione

journal.window.backup.copy.offload.actions.disable = disattiva il trasferimento dei contenuti multimediali

journal.window.backup.copy.offload.actions.enable = attiva il trasferimento dei contenuti multimediali

journal.window.backup.copy.offload.actions.prepare = prepara le copie

journal.window.backup.copy.offload.actions.restore.day = ripristina questo giorno

journal.window.backup.copy.offload.actions.review.originals = rivedi gli originali

journal.window.backup.copy.offload.actions.save = salva i limiti

journal.window.backup.copy.offload.backup.only.label = conservato solo nel backup

journal.window.backup.copy.offload.disable.note = gli originali meno recenti non compaiono più nell'elenco dei file da rimuovere. quelli già nel backup restano dove sono.

journal.window.backup.copy.offload.enable.hint = scegli quanti contenuti multimediali meno recenti possono lasciare il computer del tuo diario dopo il superamento di un controllo a campione del backup.

journal.window.backup.copy.offload.help.budget.gb = spazio massimo sul computer del tuo diario per i contenuti multimediali originali (audio, video e fotogrammi) prima che gli originali più vecchi di cui è stato fatto il backup vengano elencati per la rimozione.

journal.window.backup.copy.offload.help.floor.gb = spazio libero minimo da mantenere sull'unità del tuo diario.

journal.window.backup.copy.offload.invalid.limits = inserisci un numero positivo per ogni limite, poi salva di nuovo.

journal.window.backup.copy.offload.labels.budget.gb = limite per i contenuti multimediali originali

journal.window.backup.copy.offload.labels.budget.short = limite

journal.window.backup.copy.offload.labels.days = giorni trasferiti

journal.window.backup.copy.offload.labels.device.free = spazio libero

journal.window.backup.copy.offload.labels.device.total = spazio totale

journal.window.backup.copy.offload.labels.floor.gb = minimo di spazio libero

journal.window.backup.copy.offload.labels.floor.short = minimo

journal.window.backup.copy.offload.labels.known = contati finora

journal.window.backup.copy.offload.labels.last.completed = ultimo completato

journal.window.backup.copy.offload.labels.last.offload = ultimo trasferimento

journal.window.backup.copy.offload.labels.last.restore = ultimo ripristino

journal.window.backup.copy.offload.labels.last.verify = ultimo controllo a campione

journal.window.backup.copy.offload.labels.raw.media = contenuti multimediali originali sul computer del tuo diario

journal.window.backup.copy.offload.labels.under.one.mb = meno di 1 { $slot1 }

journal.window.backup.copy.offload.labels.under.one.mib = meno di 1 { $slot1 }

journal.window.backup.copy.offload.messages.degraded = non è stato possibile leggere parte del registro del tuo backup. questi giorni possono contenere più di quanto mostrato.

journal.window.backup.copy.offload.messages.empty.days = non ci sono ancora contenuti multimediali trasferiti.

journal.window.backup.copy.offload.messages.incomplete = alcuni totali dei contenuti multimediali non sono disponibili.

journal.window.backup.copy.offload.messages.saved = salvato

journal.window.backup.copy.offload.not.ready = attiva il backup cifrato e conferma la tua chiave di ripristino prima di usare il trasferimento dei contenuti multimediali.

journal.window.backup.copy.offload.paused.enable.note = riprendi il backup per attivare il trasferimento dei contenuti multimediali.

journal.window.backup.copy.offload.paused.note = il trasferimento dei contenuti multimediali è in pausa insieme al backup. nessun contenuto multimediale lascia il computer del tuo diario finché non riprendi.

journal.window.backup.copy.offload.preparation.checking = controllo della preparazione…

journal.window.backup.copy.offload.preparation.failed = la preparazione richiede attenzione. vedi l'ultimo risultato del trasferimento.

journal.window.backup.copy.offload.preparation.finished = vedi l'ultimo risultato del trasferimento e gli originali proposti.

journal.window.backup.copy.offload.preparation.pending = un risultato finale non è disponibile. controlla di nuovo.

journal.window.backup.copy.offload.preparation.unavailable = non è possibile confermare la preparazione ora. controlla di nuovo prima di avviarne un'altra.

journal.window.backup.copy.offload.prepare.hint = prepara copie cifrate da rivedere. scegli quali originali rimuovere nella vista originali.

journal.window.backup.copy.offload.reason.unavailable = il motivo non è disponibile qui.

journal.window.backup.copy.offload.restore.reason.labels.archive.unbound = il tuo diario non sa in quale backup si trovino alcuni file, quindi non li ha ripristinati.

journal.window.backup.copy.offload.restore.reason.labels.auth.failed = la chiave usata dal tuo diario non ha potuto aprire il backup.

journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready = il tuo backup non è configurato, quindi non è possibile ripristinare nulla.

journal.window.backup.copy.offload.restore.reason.labels.failed = il ripristino multimediale si è fermato prima di finire.

journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space = al computer del diario serve più spazio libero per ripristinare i contenuti multimediali.

journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded = non è stato possibile leggere parte del registro di ciò che c'è nel backup, quindi il tuo diario non sa cosa ripristinare.

journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed = non è stato possibile leggere la copia di backup dei contenuti multimediali trasferiti da una versione precedente del tuo diario, quindi non è stata ripristinata.

journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held = non è stato possibile confrontare con il tuo backup i contenuti multimediali trasferiti da una versione precedente del tuo diario, quindi non sono stati ripristinati.

journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed = la copia di backup dei contenuti multimediali trasferiti da una versione precedente del tuo diario non corrispondeva al suo registro, quindi non è stata ripristinata.

journal.window.backup.copy.offload.restore.reason.labels.locked = il tuo diario o il backup era occupato, quindi il ripristino multimediale si è fermato. riprova tra qualche minuto e, se succede di nuovo, chiedi aiuto.

journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore = il ripristino dei contenuti multimediali è finito, ma mancava ancora un file.

journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore = niente da ripristinare per quel giorno.

journal.window.backup.copy.offload.restore.reason.labels.repo.missing = il tuo diario non ha trovato il backup alla sua destinazione.

journal.window.backup.copy.offload.restore.reason.labels.restore.conflict = c'è già un file diverso dove dovrebbe stare parte di questi contenuti multimediali, quindi il file già presente è stato conservato e la copia di backup non è stata ripristinata.

journal.window.backup.copy.offload.restore.reason.labels.restore.held = il tuo diario non ha potuto procedere con il ripristino multimediale.

journal.window.backup.copy.offload.restore.reason.labels.restore.not.published = non è stato possibile rimettere alcuni contenuti multimediali nel tuo diario. al loro posto non è finito nulla. riprova più tardi.

journal.window.backup.copy.offload.restore.reason.labels.segment.missing = la registrazione a cui appartengono alcuni file non è più nel tuo diario, quindi non sono stati ripristinati.

journal.window.backup.copy.offload.restore.reason.labels.timeout = il tuo backup ha impiegato troppo a rispondere, quindi il ripristino multimediale si è fermato.

journal.window.backup.copy.offload.restore.reason.labels.verification.failed = i contenuti multimediali ripristinati non corrispondevano alla somma di controllo del backup.

journal.window.backup.copy.offload.restore.report.dispositions.already.present = già nel tuo diario

journal.window.backup.copy.offload.restore.report.dispositions.conflict = file esistente conservato

journal.window.backup.copy.offload.restore.report.dispositions.published = ripristinato

journal.window.backup.copy.offload.restore.report.dispositions.unattempted = non tentato

journal.window.backup.copy.offload.restore.report.dispositions.unverified = risultato non confermato

journal.window.backup.copy.offload.restore.report.files = risultati dei file

journal.window.backup.copy.offload.restore.report.held = richiede ancora attenzione

journal.window.backup.copy.offload.result.labels.error = non riuscito

journal.window.backup.copy.offload.result.labels.ok = completato

journal.window.backup.copy.offload.result.labels.partial = completato in parte

journal.window.backup.copy.offload.result.labels.skipped = non eseguito

journal.window.backup.copy.offload.result.labels.stalled = non è stato possibile finire

journal.window.backup.copy.offload.result.labels.unknown = risultato non disponibile

journal.window.backup.copy.offload.stakes = dopo questo, il tuo backup tiene l'unica copia dei tuoi giorni più vecchi. se perdi la chiave di ripristino, nessuno può ripristinarli. nemmeno { $slot1 }.

journal.window.backup.copy.offload.stall.reason.labels.archive.failed = il trasferimento non ha potuto aggiungere originali meno recenti al backup.

journal.window.backup.copy.offload.stall.reason.labels.backup.failing = il trasferimento dei contenuti multimediali richiede un backup cifrato recente e riuscito.

journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready = il backup cifrato deve finire la configurazione prima che il trasferimento dei contenuti multimediali possa partire.

journal.window.backup.copy.offload.stall.reason.labels.confirm.failed = il trasferimento non ha potuto confermare cosa c'è nel tuo backup.

journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed = il trasferimento non ha potuto leggere il tuo backup.

journal.window.backup.copy.offload.stall.reason.labels.locked = il trasferimento dei contenuti multimediali è in attesa che finisca la manutenzione del backup.

journal.window.backup.copy.offload.stall.reason.labels.unexpected.error = qualcosa di imprevisto ha fermato il trasferimento dei contenuti multimediali.

journal.window.backup.copy.offload.stall.reason.labels.verification.failed = l'ultimo controllo a campione del backup non è riuscito. il trasferimento attenderà un controllo riuscito.

journal.window.backup.copy.offload.stall.reason.labels.verification.missing = serve un controllo a campione riuscito del backup prima che il trasferimento possa iniziare.

journal.window.backup.copy.offload.stall.reason.labels.verification.overdue = un controllo a campione del backup è in ritardo. il trasferimento attenderà un nuovo controllo.

journal.window.backup.copy.offload.stalled.lead = non è stato possibile finire il trasferimento.

journal.window.backup.copy.offload.title = trasferimento dei contenuti multimediali

journal.window.backup.copy.offload.unavailable.lead = non è possibile leggere lo stato del trasferimento ora.

journal.window.backup.copy.offload.unsupported = il trasferimento multimediale non è disponibile per questo diario.

journal.window.backup.copy.offload.verification.integrity.failed = la copia di backup non ha superato il controllo di integrità e potrebbe essere danneggiata.

journal.window.backup.copy.operation.reason.labels.auth.failed = quella chiave di ripristino non ha sbloccato il backup. controlla prima la chiave, poi i dettagli della destinazione.

journal.window.backup.copy.operation.reason.labels.backup.busy = un'altra attività di backup è già in esecuzione. riprova tra un momento.

journal.window.backup.copy.operation.reason.labels.backup.not.confirmed = conferma la tua chiave di ripristino prima di attivare il backup.

journal.window.backup.copy.operation.reason.labels.backup.only.held = il tuo backup tiene l'unica copia di alcuni dei tuoi contenuti multimediali, quindi il backup non è stato modificato. ripristina prima tutto, poi riprova.

journal.window.backup.copy.operation.reason.labels.backup.only.unplaced = il backup contiene l'unica copia di alcuni contenuti multimediali meno recenti non associabili a una registrazione del diario, quindi non si possono ripristinare e il backup non è stato modificato. se il diario è stato spostato o copiato, riporta i giorni mancanti e riprova.

journal.window.backup.copy.operation.reason.labels.backup.operation.failed = non è stato possibile completare l'operazione. riprova e, se succede di nuovo, chiedi aiuto.

journal.window.backup.copy.operation.reason.labels.backup.paused = il backup è in pausa. riprendilo, poi riprova.

journal.window.backup.copy.operation.reason.labels.backup.unavailable = non è stato possibile connettersi al servizio di backup. avvialo, poi riprova.

journal.window.backup.copy.operation.reason.labels.body.rebuild.failed = il tuo diario è stato ripristinato, ma non si è potuta ricostruire la cronologia dei dati del corpo. il ripristino resta incompleto.

journal.window.backup.copy.operation.reason.labels.broker.error = il backup cifrato non ha restituito impostazioni utilizzabili. riprova tra poco.

journal.window.backup.copy.operation.reason.labels.broker.unreachable = non è stato possibile connettersi al backup cifrato. controlla la connessione, poi riprova.

journal.window.backup.copy.operation.reason.labels.cleanup.pending = non è stato possibile confermare che l'attività di backup si è fermata. le altre azioni di backup sono in attesa.

journal.window.backup.copy.operation.reason.labels.destination.unsupported = le impostazioni del backup sono incomplete, quindi il diario non può connettersi a esso e il backup non è stato modificato. chiedi aiuto per questo.

journal.window.backup.copy.operation.reason.labels.expired = l'approvazione ha impiegato troppo tempo. riprova.

journal.window.backup.copy.operation.reason.labels.failed = non è stato possibile completare l'operazione. riprova e, se succede di nuovo, chiedi aiuto.

journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive = attiva il backup cifrato nel portale dei servizi, poi riprova.

journal.window.backup.copy.operation.reason.labels.incomplete = l'azione di backup non è finita. puoi riprovare.

journal.window.backup.copy.operation.reason.labels.integrity.failed = il tuo diario è stato ripristinato, ma la copia di backup non ha superato il controllo di integrità e potrebbe essere danneggiata.

journal.window.backup.copy.operation.reason.labels.integrity.unverified = il tuo diario è stato ripristinato, ma il controllo successivo non ha potuto confermare che il backup sia integro.

journal.window.backup.copy.operation.reason.labels.invalid.config.value = usa numeri interi non negativi, poi salva di nuovo.

journal.window.backup.copy.operation.reason.labels.invalid.key = quella chiave di ripristino non ha sbloccato il backup. reinserisci la chiave dalla copia che hai salvato.

journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state = finisci il passaggio attuale della configurazione del backup, poi riprova.

journal.window.backup.copy.operation.reason.labels.invalid.request.value = controlla i dettagli della destinazione e riprova.

journal.window.backup.copy.operation.reason.labels.locked = la destinazione è occupata. riprova tra poco.

journal.window.backup.copy.operation.reason.labels.malformed = non è stato possibile leggere la risposta. aggiorna il tuo diario, poi riprova.

journal.window.backup.copy.operation.reason.labels.missing.required.field = compila i campi obbligatori, poi riprova.

journal.window.backup.copy.operation.reason.labels.network.error = non è stato possibile connettersi al portale dei servizi. controlla la connessione, poi riprova.

journal.window.backup.copy.operation.reason.labels.offload.record.unavailable = manca il registro dei contenuti multimediali trasferiti nel backup oppure non si può leggere, quindi il backup non è stato modificato. se il diario è stato spostato o copiato, recupera la cartella health e riprova.

journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch = non corrispondeva alla tua chiave di ripristino. reinserisci la chiave dalla copia che hai salvato.

journal.window.backup.copy.operation.reason.labels.repo.missing = non è stato trovato nessun repository di backup a quella destinazione.

journal.window.backup.copy.operation.reason.labels.repository.unsupported = il repository deve iniziare con { $slot1 } o { $slot2 }, in base al tipo di archiviazione che hai scelto (per esempio { $slot3 } o { $slot4 }).

journal.window.backup.copy.operation.reason.labels.restore.prepare.expired = l'approvazione ha impiegato troppo tempo. riprova.

journal.window.backup.copy.operation.reason.labels.storage.unreached = la disattivazione e l'eliminazione del backup si sono fermate e questo tentativo non ha eliminato nulla. riprova e, se continua a fermarsi, controlla la connessione e lo spazio di archiviazione del backup.

journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable = non è possibile usare il programma di backup incluso nel diario, quindi il backup non è stato modificato. riavvia il computer del diario e riprova. se non aiuta, reinstalla il diario.

journal.window.backup.copy.operation.reason.labels.timeout = la destinazione ha impiegato troppo tempo a rispondere. riprova tra poco.

journal.window.backup.copy.phase.labels.cleanup.pending = il backup richiede attenzione

journal.window.backup.copy.phase.labels.degraded = ripristinato, ma non verificato

journal.window.backup.copy.phase.labels.done = fatto

journal.window.backup.copy.phase.labels.empty = non ancora configurato

journal.window.backup.copy.phase.labels.error = non è stato possibile finire

journal.window.backup.copy.phase.labels.loading = caricamento…

journal.window.backup.copy.phase.labels.refused = il ripristino non era disponibile

journal.window.backup.copy.phase.labels.restoring = ripristino del tuo diario in corso…

journal.window.backup.copy.phase.labels.rotating = creazione di una nuova chiave di ripristino in corso…

journal.window.backup.copy.phase.labels.setting.up = configurazione del tuo backup in corso…

journal.window.backup.copy.phase.labels.tearing.down = controllo in corso, poi disattivazione…

journal.window.backup.copy.restore.expectation = un ripristino grande può richiedere un po'. puoi lasciare aperta questa pagina mentre è in esecuzione.

journal.window.backup.copy.restore.hosted.byo.desc = il tuo spazio di archiviazione, accessibile con le credenziali che fornisci.

journal.window.backup.copy.restore.hosted.choose.lane = dov'è la copia cifrata da cui stai ripristinando?

journal.window.backup.copy.restore.hosted.errors.auth.failed = quella chiave di ripristino non ha sbloccato il backup. controlla la chiave, poi riprova ad accedere.

journal.window.backup.copy.restore.hosted.errors.cancelled = ripristino annullato. puoi riprovare.

journal.window.backup.copy.restore.hosted.key.label = la tua chiave di ripristino

journal.window.backup.copy.restore.hosted.key.reassurance = questo diario usa la tua chiave e non la invia mai a { $slot1 }.

journal.window.backup.copy.restore.hosted.operated.desc = spazio di archiviazione che { $slot1 } gestisce, a cui ti connetti dal portale dei servizi.

journal.window.backup.copy.restore.hosted.popup.preflight.failed = la finestra di accesso non si è aperta. riprova, e controlla se il tuo browser l'ha bloccata.

journal.window.backup.copy.restore.hosted.primary = accedi per ripristinare →

journal.window.backup.copy.restore.hosted.state.b = in attesa che tu approvi il ripristino nel portale dei servizi…

journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired = { $slot1 } ha eliminato quella copia 30 giorni dopo l'interruzione del backup cifrato.

journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup = { $slot1 } non tiene una copia cifrata per l'accesso che hai usato.

journal.window.backup.copy.restore.hosted.status.retryable = qualcosa è andato storto. puoi riprovare.

journal.window.backup.copy.service.name = backup cifrato

journal.window.backup.copy.status.last.backup.never.run = nessun backup completato registrato sul computer del tuo diario

journal.window.backup.detail.bin.directory = l'eseguibile attuale non è in una cartella { $bin_directory }

journal.window.backup.detail.bin.parent = l'eseguibile attuale non ha una cartella superiore

journal.window.backup.detail.package.root = cartella radice del pacchetto non trovata

journal.window.backup.detail.path.line.break = il percorso del diario contiene un'interruzione di riga

journal.window.backup.erasure.paused.count = { $things_quantity ->
    [one] 1 cosa cancellata è in attesa di essere rimossa dai tuoi backup finché non riprendi.
    [many] { $things } di cose cancellate sono in attesa di essere rimosse dai tuoi backup finché non riprendi.
   *[other] { $things } cose cancellate sono in attesa di essere rimosse dai tuoi backup finché non riprendi.
}

journal.window.backup.erasure.running.count = { $things_quantity ->
    [one] 1 cosa cancellata in corso di rimozione dai tuoi backup…
    [many] { $things } di cose cancellate in corso di rimozione dai tuoi backup…
   *[other] { $things } cose cancellate in corso di rimozione dai tuoi backup…
}

journal.window.backup.link.label.backup.details.in.health = dettagli del backup nello stato →

journal.window.backup.notice.failure.auth.failed = non è stato possibile sbloccare il backup alla tua destinazione con la chiave del tuo diario. apri il backup per controllarlo.

journal.window.backup.notice.failure.binding.invalid = il collegamento del tuo diario al backup cifrato è stato rifiutato. apri il backup per i dettagli.

journal.window.backup.notice.failure.broker.unreachable = non è stato possibile connettersi al backup cifrato. apri il backup per i dettagli.

journal.window.backup.notice.failure.hosted.entitlement.inactive = il backup cifrato non è attivo nel portale dei servizi. apri il backup per i dettagli.

journal.window.backup.notice.failure.locked = la destinazione del backup era occupata dalla manutenzione del backup. apri il backup per i dettagli.

journal.window.backup.notice.failure.rclone.unavailable = al backup cifrato manca una parte che gli serve dove gira il tuo diario. apri il backup per i dettagli.

journal.window.backup.notice.failure.repo.missing = non è stato trovato nessun backup alla destinazione del backup. apri il backup per controllarlo.

journal.window.backup.notice.failure.repository.unsupported = il repository nelle impostazioni del backup non corrisponde al suo spazio di archiviazione. apri il backup per cambiarlo.

journal.window.backup.notice.failure.restic.unavailable = il backup cifrato non può essere eseguito dove gira il tuo diario. apri il backup per i dettagli.

journal.window.backup.notice.failure.timeout = l'ultimo tentativo ha esaurito il tempo. apri il backup per i dettagli.

journal.window.backup.notice.failure.unknown = l'ultimo tentativo si è fermato con un errore. apri il backup per i dettagli.

journal.window.backup.notice.recovery.complete = l'ultimo tentativo di backup è finito. apri il backup per i dettagli.

journal.window.backup.notice.recovery.incomplete = l'ultimo tentativo di backup è finito, ma non è stato possibile leggere parte del tuo diario. apri il backup per i dettagli.

journal.window.backup.notice.title.cleared = il backup funziona di nuovo

journal.window.backup.notice.title.raised = il backup continua a non riuscire

journal.window.backup.offload.capacity.suggested = suggerito: { $suggested_size }

journal.window.backup.offload.days.show.all = { $days_quantity ->
    [one] mostra { $days } giorno
    [many] mostra tutti i giorni ({ $days })
   *[other] mostra tutti i giorni ({ $days })
}

journal.window.backup.offload.restore.capacity.expectation = ripristino di { $restore_size } dal tuo backup. un ripristino grande può richiedere un po'.

journal.window.backup.offload.restore.day.accessible.name = ripristina questo giorno: { $day }

journal.window.backup.offload.restore.effects = { $files_quantity ->
    [one] file ripristinato: { $files } · dati aggiunti al computer del tuo diario: { $size }
    [many] file ripristinati: { $files } · dati aggiunti al computer del tuo diario: { $size }
   *[other] file ripristinati: { $files } · dati aggiunti al computer del tuo diario: { $size }
}

journal.window.backup.response.backup.refusal.a.backup.can.t.start.because = un backup non può avviarsi perché il servizio in secondo piano del tuo diario non è in esecuzione. riavvia il computer del diario e riprova. se persiste, chiedi aiuto.

journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set = non è stato possibile configurare un backup lì. non è stato salvato niente.

journal.window.backup.response.backup.refusal.a.required.field.is.missing = manca un campo obbligatorio.

journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on = il backup non si può attivare finché non confermi la tua chiave di ripristino.

journal.window.backup.response.backup.refusal.detail.backup.is.disabled = il backup è disabilitato

journal.window.backup.response.backup.refusal.detail.backup.is.off = il backup è disattivato

journal.window.backup.response.backup.refusal.detail.backup.is.paused = il backup è in pausa

journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing = mancano le chiavi del backup

journal.window.backup.response.backup.refusal.detail.configure.a.destination.first = configura prima una destinazione

journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to = il backup ospitato non ha una destinazione da cambiare

journal.window.backup.response.backup.refusal.detail.invalid.region = regione non valida

journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on = il trasferimento multimediale non è disponibile per questo diario

journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet = non c'è ancora una chiave di ripristino

journal.window.backup.response.backup.refusal.detail.nothing.was.saved = non è stato salvato niente

journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on = il backup sul tuo spazio di archiviazione non è attivo

journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend = il repository deve iniziare con il nome del tipo di archiviazione

journal.window.backup.response.backup.refusal.detail.unsupported.backend = tipo di archiviazione non supportato

journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t = non è stato possibile usare uno di quei valori.

journal.window.backup.response.backup.refusal.restore.couldn.t.start = non è stato possibile avviare il ripristino.

journal.window.backup.response.backup.refusal.that.action.isn.t.available.in = quell'azione non è disponibile nello stato attuale.

journal.window.backup.response.backup.refusal.that.day.couldn.t.be.used = non è stato possibile usare quel giorno.

journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery = non corrispondeva alla tua chiave di ripristino.

journal.window.backup.response.backup.refusal.that.request.didn.t.finish = quella richiesta non è terminata.

journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm = è un repository diverso. conferma la modifica per usarlo.

journal.window.backup.response.backup.refusal.that.s.already.your.destination = è già la tua destinazione.

journal.window.backup.response.backup.refusal.that.setting.couldn.t.be.saved = non è stato possibile salvare quell'impostazione perché un valore non era valido.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.couldn = non è stato possibile preparare il ripristino dal backup cifrato.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.didn = il ripristino dal backup cifrato non è finito.

journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted = questo diario è già collegato al backup cifrato, gestito da sol pbc.

journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open = un backup lì non si apre con la chiave di questo diario

journal.window.backup.response.destination.result.message.backup.destination.is.reachable.and.needs = è possibile connettersi alla destinazione del backup e va configurata

journal.window.backup.response.destination.result.message.backup.repository.is.reachable = è possibile connettersi al repository di backup

journal.window.backup.response.destination.result.message.could.not.reach.the.backup.destination = non è stato possibile connettersi alla destinazione del backup

journal.window.backup.response.destination.result.message.repository.is.locked.try.again.shortly = il repository è bloccato; riprova tra poco

journal.window.backup.response.destination.result.message.repository.password.was.rejected = la password del repository è stata rifiutata

journal.window.backup.response.destination.result.message.the.destination.rejected.the.credentials = la destinazione ha rifiutato le credenziali

journal.window.backup.response.destination.result.message.these.credentials.can.t.open.a = queste credenziali non possono aprire un bucket con quel nome

journal.window.backup.response.detail.missing.field = manca{ $slot1 }{ $name }

journal.window.backup.response.detail.missing.request.body = manca il corpo della richiesta

journal.window.backup.response.hosted.restore.handoff.refusal.detail.a.hosted.restore.handoff.is.already = Un passaggio del ripristino ospitato è già in preparazione.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.has = L'autorizzazione per il passaggio del ripristino ospitato è scaduta.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.is = L'autorizzazione per il passaggio del ripristino ospitato non è valida.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.is.not = Quel passaggio del ripristino ospitato non è pronto per questo passo.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.the.hosted.restore.handoff.is.no = Il passaggio del ripristino ospitato non è più attuale.

journal.window.backup.response.offload.change.partial = non è stato possibile finire la modifica del trasferimento dei contenuti multimediali; ricarica prima di riprovare.

journal.window.backup.response.pause.message = il backup è in pausa. riprendilo prima.

journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted = il tuo bucket B2 si limita a nascondere i file eliminati, a meno che una regola del ciclo di vita per l'intero bucket non li rimuova, quindi le copie di questo backup restano lì finché non ne aggiungi una o non le elimini tu.

journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against = il tuo bucket può bloccare i file contro l'eliminazione, quindi le copie di questo backup restano lì finché un blocco non finisce e non elimini quelle versioni, o finché le regole del tuo fornitore non le rimuovono.

journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether = non è stato possibile controllare se il tuo spazio di archiviazione conserva i file eliminati, quindi controlla le impostazioni di versioning, ciclo di vita e blocco del tuo bucket per accertarti che questo backup non ci sia più.

journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of = il tuo spazio di archiviazione conserva le versioni precedenti dei file eliminati, quindi le copie di questo backup restano nel tuo bucket finché non elimini quelle versioni o le regole del tuo fornitore non le rimuovono.

journal.window.backup.response.tool.manifest.invalid = una parte dell'installazione del tuo diario è danneggiata; reinstalla il tuo diario.

journal.window.backup.response.tool.manifest.missing = una parte dell'installazione del tuo diario manca; reinstalla il tuo diario.

journal.window.backup.response.tool.member.unreadable = non è stato possibile leggere una parte dell'installazione del tuo diario; se si ripete, reinstalla il tuo diario.

journal.window.backup.response.tool.package.mismatch = l'installazione del tuo diario non corrisponde; se hai appena aggiornato, riavvia il tuo diario, altrimenti reinstallalo.

journal.window.backup.response.tool.restart.update = riavvia il tuo diario per finire l'aggiornamento.

journal.window.backup.response.tool.screen.ocr.unavailable = lettura del testo sullo schermo non disponibile su questo computer.

journal.window.backup.response.tool.unsafe.path = una parte dell'installazione del tuo diario non è come dovrebbe; reinstalla il tuo diario.

journal.window.backup.response.tool.unsupported.location = questa copia del diario non è in esecuzione da un pacchetto installato, quindi i suoi file non si possono controllare.

journal.window.backup.response.tool.wrong.product = ciò che è installato qui non è il diario; reinstalla il tuo diario.

journal.window.backup.response.tool.wrong.target = il tuo diario è stato compilato per un altro tipo di computer; reinstalla la versione per questo.

journal.window.backup.status.activity.active.label = { $operation_kind ->
    [setup] configurazione del backup: in corso
    [rotate] cambio della chiave di ripristino: in corso
    [stop] disattivazione del backup: in corso
    [restore] ripristino: in corso
    [prepare] preparazione della copia: in corso
   *[approve] approvazione dell'archivio: in corso
}

journal.window.backup.status.activity.active.sentence = { $operation_kind ->
    [setup] configurazione del backup: in corso.
    [rotate] cambio della chiave di ripristino: in corso.
    [stop] disattivazione del backup: in corso.
    [restore] ripristino: in corso.
    [prepare] preparazione della copia: in corso.
   *[approve] approvazione dell'archivio: in corso.
}

journal.window.backup.status.activity.cancelled.label = { $operation_kind ->
    [setup] configurazione del backup: annullata
    [rotate] cambio della chiave di ripristino: annullato
    [stop] disattivazione del backup: annullata
    [restore] ripristino: annullato
    [prepare] preparazione della copia: annullata
   *[approve] approvazione dell'archivio: annullata
}

journal.window.backup.status.activity.cancelled.sentence = { $operation_kind ->
    [setup] configurazione del backup: annullata.
    [rotate] cambio della chiave di ripristino: annullato.
    [stop] disattivazione del backup: annullata.
    [restore] ripristino: annullato.
    [prepare] preparazione della copia: annullata.
   *[approve] approvazione dell'archivio: annullata.
}

journal.window.backup.status.activity.cancelling.label = { $operation_kind ->
    [setup] configurazione del backup: in annullamento
    [rotate] cambio della chiave di ripristino: in annullamento
    [stop] disattivazione del backup: in annullamento
    [restore] ripristino: in annullamento
    [prepare] preparazione della copia: in annullamento
   *[approve] approvazione dell'archivio: in annullamento
}

journal.window.backup.status.activity.cancelling.sentence = { $operation_kind ->
    [setup] configurazione del backup: in annullamento.
    [rotate] cambio della chiave di ripristino: in annullamento.
    [stop] disattivazione del backup: in annullamento.
    [restore] ripristino: in annullamento.
    [prepare] preparazione della copia: in annullamento.
   *[approve] approvazione dell'archivio: in annullamento.
}

journal.window.backup.status.activity.cleanup.label = { $operation_kind ->
    [setup] configurazione del backup: in attesa della pulizia
    [rotate] cambio della chiave di ripristino: in attesa della pulizia
    [stop] disattivazione del backup: in attesa della pulizia
    [restore] ripristino: in attesa della pulizia
    [prepare] preparazione della copia: in attesa della pulizia
   *[approve] approvazione dell'archivio: in attesa della pulizia
}

journal.window.backup.status.activity.cleanup.sentence = { $operation_kind ->
    [setup] configurazione del backup: in attesa della pulizia.
    [rotate] cambio della chiave di ripristino: in attesa della pulizia.
    [stop] disattivazione del backup: in attesa della pulizia.
    [restore] ripristino: in attesa della pulizia.
    [prepare] preparazione della copia: in attesa della pulizia.
   *[approve] approvazione dell'archivio: in attesa della pulizia.
}

journal.window.backup.status.activity.completed.label = { $operation_kind ->
    [setup] configurazione del backup: completata
    [rotate] cambio della chiave di ripristino: completato
    [stop] disattivazione del backup: completata
    [restore] ripristino: completato
    [prepare] preparazione della copia: completata
   *[approve] approvazione dell'archivio: completata
}

journal.window.backup.status.activity.degraded.label = { $operation_kind ->
    [setup] configurazione del backup: completata con problemi
    [rotate] cambio della chiave di ripristino: completato con problemi
    [stop] disattivazione del backup: completata con problemi
    [restore] ripristino: completato con problemi
    [prepare] preparazione della copia: completata con problemi
   *[approve] approvazione dell'archivio: completata con problemi
}

journal.window.backup.status.activity.degraded.sentence = { $operation_kind ->
    [setup] configurazione del backup: completata con problemi.
    [rotate] cambio della chiave di ripristino: completato con problemi.
    [stop] disattivazione del backup: completata con problemi.
    [restore] ripristino: completato con problemi.
    [prepare] preparazione della copia: completata con problemi.
   *[approve] approvazione dell'archivio: completata con problemi.
}

journal.window.backup.status.activity.failed.label = { $operation_kind ->
    [setup] configurazione del backup: non è stato possibile finire
    [rotate] cambio della chiave di ripristino: non è stato possibile finire
    [stop] disattivazione del backup: non è stato possibile finire
    [restore] ripristino: non è stato possibile finire
    [prepare] preparazione della copia: non è stato possibile finire
   *[approve] approvazione dell'archivio: non è stato possibile finire
}

journal.window.backup.status.activity.failed.sentence = { $operation_kind ->
    [setup] configurazione del backup: non è stato possibile finire.
    [rotate] cambio della chiave di ripristino: non è stato possibile finire.
    [stop] disattivazione del backup: non è stato possibile finire.
    [restore] ripristino: non è stato possibile finire.
    [prepare] preparazione della copia: non è stato possibile finire.
   *[approve] approvazione dell'archivio: non è stato possibile finire.
}

journal.window.backup.status.activity.refused.label = { $operation_kind ->
    [setup] configurazione del backup: non è stato possibile avviare
    [rotate] cambio della chiave di ripristino: non è stato possibile avviare
    [stop] disattivazione del backup: non è stato possibile avviare
    [restore] ripristino: non è stato possibile avviare
    [prepare] preparazione della copia: non è stato possibile avviare
   *[approve] approvazione dell'archivio: non è stato possibile avviare
}

journal.window.backup.status.activity.refused.sentence = { $operation_kind ->
    [setup] configurazione del backup: non è stato possibile avviare.
    [rotate] cambio della chiave di ripristino: non è stato possibile avviare.
    [stop] disattivazione del backup: non è stato possibile avviare.
    [restore] ripristino: non è stato possibile avviare.
    [prepare] preparazione della copia: non è stato possibile avviare.
   *[approve] approvazione dell'archivio: non è stato possibile avviare.
}

journal.window.backup.status.activity.subscription.label = { $operation_kind ->
    [setup] configurazione del backup: in attesa di finire nel portale dei servizi
    [rotate] cambio della chiave di ripristino: in attesa di finire nel portale dei servizi
    [stop] disattivazione del backup: in attesa di finire nel portale dei servizi
    [restore] ripristino: in attesa di finire nel portale dei servizi
    [prepare] preparazione della copia: in attesa di finire nel portale dei servizi
   *[approve] approvazione dell'archivio: in attesa di finire nel portale dei servizi
}

journal.window.backup.status.activity.subscription.sentence = { $operation_kind ->
    [setup] configurazione del backup: in attesa di finire nel portale dei servizi.
    [rotate] cambio della chiave di ripristino: in attesa di finire nel portale dei servizi.
    [stop] disattivazione del backup: in attesa di finire nel portale dei servizi.
    [restore] ripristino: in attesa di finire nel portale dei servizi.
    [prepare] preparazione della copia: in attesa di finire nel portale dei servizi.
   *[approve] approvazione dell'archivio: in attesa di finire nel portale dei servizi.
}

journal.window.backup.status.backup.off = il backup è disattivato.

journal.window.backup.status.backup.off.superseded = il backup è disattivato. un'altra copia del tuo diario ha preso in carico il backup cifrato.

journal.window.backup.status.check.result.date.known.label = { $outcome ->
    [completed] completato, { $recorded_at }
    [failed] non riuscito, { $recorded_at }
    [never-recorded] nessun tentativo completato registrato, { $recorded_at }
   *[could-not-run] non è stato possibile eseguirlo, { $recorded_at }
}

journal.window.backup.status.check.result.date.known.sentence = { $outcome ->
    [completed] completato, { $recorded_at }.
    [failed] non riuscito, { $recorded_at }.
    [never-recorded] nessun tentativo completato registrato, { $recorded_at }.
   *[could-not-run] non è stato possibile eseguirlo, { $recorded_at }.
}

journal.window.backup.status.check.result.date.unknown.label = { $outcome ->
    [completed] completato, la data non è nota
    [failed] non riuscito, la data non è nota
    [never-recorded] nessun tentativo completato registrato, la data non è nota
   *[could-not-run] non è stato possibile eseguirlo, la data non è nota
}

journal.window.backup.status.check.result.date.unknown.sentence = { $outcome ->
    [completed] completato, la data non è nota.
    [failed] non riuscito, la data non è nota.
    [never-recorded] nessun tentativo completato registrato, la data non è nota.
   *[could-not-run] non è stato possibile eseguirlo, la data non è nota.
}

journal.window.backup.status.fact.last.check = ultimo controllo a campione

journal.window.backup.status.fact.last.success = ultima copia riuscita

journal.window.backup.status.fact.latest.attempt = ultimo tentativo

journal.window.backup.status.fact.name = backup

journal.window.backup.status.fact.off = disattivato

journal.window.backup.status.fact.on = attivo

journal.window.backup.status.fact.operation = operazione

journal.window.backup.status.last.attempt.completed.date = il tuo ultimo backup è finito { $completed_at }.

journal.window.backup.status.outcome.unknown = non è noto

journal.window.backup.status.paused.label.date = messo in pausa da te, { $paused_at }

journal.window.backup.status.paused.on.date = hai messo in pausa il backup ({ $paused_at }).

journal.window.backup.status.visible.text.technical.details = dettagli tecnici

journal.window.backup.status.window.explanation.another.copy.of.your.journal.took = un'altra copia del tuo diario ha preso in carico il backup cifrato.

journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt = il backup è attivo. l'ultimo tentativo non è noto.

journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now = lo stato del backup non è disponibile adesso.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage = il backup cifrato non raggiunge lo spazio di archiviazione dal computer del diario.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on = il backup cifrato non può essere eseguito sul computer del tuo diario.

journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached = non è stato possibile connettersi al backup cifrato.

journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable = il diario non ha ottenuto le impostazioni per il backup.

journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on = il backup cifrato non è attivo nel portale dei servizi.

journal.window.backup.status.window.explanation.it.ran.out.of.time = è scaduto il tempo.

journal.window.backup.status.window.explanation.paused.by.you.date.isn.t = messo in pausa da te, la data non è nota

journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t = non è stato possibile leggere una parte del tuo diario, quindi la copia salvata è incompleta.

journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open = non è stato possibile aprire la destinazione con la chiave del backup.

journal.window.backup.status.window.explanation.the.backup.lock.was.already.held = il tuo backup era bloccato da un altro compito di backup o da uno interrotto.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a = lo strumento di backup si è fermato senza indicare il motivo.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an = lo strumento di backup si è fermato con un errore.

journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check = l'ultimo controllo a campione registrato del backup non è riuscito.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed = l'ultimo tentativo di backup registrato non è riuscito.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is = l'ultima copia di backup registrata è incompleta.

journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded = il motivo non è stato registrato.

journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings = il repository nelle impostazioni del backup non inizia con { $slot1 } o { $slot2 } come richiesto dal tipo di archiviazione scelto, quindi il backup è fermo. cambia la destinazione in un repository che inizia con { $slot3 } o { $slot4 }

journal.window.backup.status.window.explanation.these.are.recorded.results.they.don = questo è ciò che il tuo diario ha registrato, non un nuovo controllo del backup.

journal.window.backup.status.window.explanation.this.computer.can.t.set.up = il computer del tuo diario non può configurare o ripristinare il backup cifrato.

journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted = il collegamento del tuo diario al backup cifrato è stato rifiutato.

journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn = hai messo in pausa il backup. la data non è nota.

journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be = non è stato possibile trovare la destinazione del tuo backup.

journal.window.backup.storage.user.backend = il tuo spazio di archiviazione · { $storage_backend }

journal.window.backup.verification.parts.checked = { $parts_quantity ->
    [one] controllata 1 di { $parts } parte del tuo backup.
    [many] controllata 1 di { $parts } di parti del tuo backup.
   *[other] controllata 1 di { $parts } parti del tuo backup.
}

journal.window.backup.verification.parts.checked.all = controllato tutto il tuo backup questa settimana.

journal.window.backup.visible.text.checking.backup.status = controllo dello stato del backup in corso…

journal.window.backup.visible.text.loading.backup.settings = caricamento delle impostazioni del backup…

journal.window.backup.visible.text.older.files.moved.off.this.computer = i file più vecchi sono stati spostati dal computer del tuo diario. il tuo backup completo include anche i file ancora lì.

journal.window.backup.window.explanation.a.backup.waits.until.this.finishes = un backup aspetta che questo finisca. puoi lasciare questa pagina.

journal.window.export.days.formatted = { $quantity ->
        [one] { $count } giorno
        [many] { $count } di giorni
       *[other] { $count } giorni
    }

journal.window.export.files.formatted = { $quantity ->
        [one] { $count } file
        [many] { $count } di file
       *[other] { $count } file
    }

journal.window.handoff.sme.already.enabled.detail = solstone.me è già attivo

journal.window.handoff.sme.consent.link.prepare.failed.detail = non è stato possibile iniziare ad attivare solstone.me. riprova.

journal.window.handoff.sme.outcome.guidance.expired = la richiesta non è stata consentita entro circa quindici minuti. attiva di nuovo solstone.me quando vuoi.

journal.window.handoff.sme.outcome.guidance.local.error = non è stato possibile finire di attivare solstone.me su questo computer. riprova.

journal.window.handoff.sme.outcome.guidance.malformed = services.solstone.app ha risposto in un modo che questo computer non si aspettava. riprova tra poco.

journal.window.handoff.sme.outcome.guidance.needs.subscription = finisci l'attivazione nel portale dei servizi, poi torna e attiva di nuovo solstone.me.

journal.window.handoff.sme.outcome.guidance.network.error = non è stato possibile connettersi a services.solstone.app. controlla la connessione di questo computer e riprova.

journal.window.handoff.sme.outcome.guidance.revoked = riprova quando vuoi.

journal.window.handoff.spl.outcome.guidance.expired = Questo link di attivazione non è più attivo. Avvia di nuovo l'attivazione.

journal.window.handoff.spl.outcome.guidance.local.error = Non è stato possibile scrivere lo stato del servizio locale. Controlla i permessi del diario e riprova.

journal.window.handoff.spl.outcome.guidance.malformed = La risposta del servizio non è stata compresa. Aggiorna solstone e riprova.

journal.window.handoff.spl.outcome.guidance.network.error = Non è stato possibile connettersi al servizio. Controlla l'accesso alla rete e riprova.

journal.window.handoff.spl.outcome.guidance.pending = tieni aperta la pagina di approvazione mentre la richiesta termina.

journal.window.handoff.spl.outcome.guidance.relay.identity.conflict = questo diario è già configurato con un'identità diversa. contatta il supporto per reimpostare quell'identità, poi riprova.

journal.window.handoff.spl.outcome.guidance.relay.rotation.unsupported = la chiave di sicurezza di questo diario è cambiata e non si può ancora registrare di nuovo in automatico. contatta il supporto.

journal.window.handoff.spl.outcome.guidance.relay.unavailable = il servizio di rete privata non è disponibile adesso. riprova tra poco.

journal.window.handoff.spl.outcome.guidance.revoked = il consenso non è stato concesso. avvia una nuova configurazione quando vuoi.

journal.window.handoff.spl.private.link.already.enabled.detail = la tua rete privata è già attiva

journal.window.handoff.spl.private.link.consent.link.prepare.failed.detail = non è stato possibile preparare il link di consenso

journal.window.handoff.spl.relay.rejected.with.status = il relay non ha potuto completare la configurazione della tua rete privata (errore { $http_status }).

journal.window.handoff.spp.expired = l'elaborazione confidenziale non è attiva. il link per attivarla è scaduto prima che finissi nel tuo browser. riattivala per ricominciare.

journal.window.handoff.spp.local.error = l'elaborazione confidenziale non è attiva. non è stato possibile salvare l'impostazione nel tuo diario. riattivala.

journal.window.handoff.spp.malformed = l'elaborazione confidenziale non è attiva. il portale dei servizi ha inviato una risposta che non è stato possibile leggere. riattivala. se si ripete, aggiorna il tuo diario.

journal.window.handoff.spp.network.error = l'elaborazione confidenziale non è attiva. non è stato possibile connettersi al portale dei servizi. controlla la connessione sul computer su cui si trova il tuo diario, poi attivala di nuovo.

journal.window.handoff.spp.not.verified = L'attestazione hardware non è ancora verificata. Il ragionamento resta bloccato finché la verifica non finisce.

journal.window.handoff.spp.pending = finisci di attivarla nel tuo browser.

journal.window.handoff.spp.revoked = l'elaborazione confidenziale non è attiva. riattivala quando vuoi.

journal.window.import.accessible.label.notebook = quaderno

journal.window.import.accessible.name.choose.file.to.upload = scegli il file da caricare

journal.window.import.accessible.name.close = chiudi

journal.window.import.accessible.name.filter.by.month = filtra per mese

journal.window.import.answer.yes = sì

journal.window.import.apple.export.too.large = questa esportazione supera il limite di caricamento della pagina di 4,3 { $slot1 }. esegui invece: { $slot2 }

journal.window.import.apple.words.cancel.cancel = annulla

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = resta in esecuzione anche se chiudi questa pagina. una cronologia lunga può richiedere un'ora o più.

journal.window.import.apple.words.reading.reading.your.export = lettura della tua esportazione…

journal.window.import.body.facet.apple.ask.make.body = crea una faccetta corpo per i tuoi allenamenti, il sonno e gli altri dati del corpo?

journal.window.import.body.facet.apple.ask.named = vuoi archiviare i tuoi allenamenti, il sonno e gli altri dati del corpo nella faccetta che hai chiamato { $facet_name }?

journal.window.import.body.facet.apple.ask.unmute = la tua faccetta del corpo è silenziata. vuoi riattivarla per i tuoi allenamenti, il sonno e gli altri dati del corpo?

journal.window.import.body.facet.apple.files.named = questo archivia tutto ciò che è in questa esportazione sotto { $facet_name }, compreso ciò che è già nella vista delle attività. l'anteprima indica quanti, al massimo, potrebbero spostarsi.

journal.window.import.body.facet.apple.no.means = se dici no, i nuovi allenamenti e il sonno non compaiono nella vista delle attività, e gli agenti limitati ad alcune faccette non li vedranno. la ricerca e la vista del corpo li mostrano comunque.

journal.window.import.body.facet.apple.none.hint = i nuovi allenamenti e il sonno in questa importazione non compaiono nella vista delle attività, e gli agenti limitati ad alcune faccette non li vedranno. la ricerca e la vista del corpo li mostrano comunque.

journal.window.import.body.facet.shared.answer.failed = non è stato possibile salvare la tua risposta. riprova.

journal.window.import.body.facet.shared.ask.make.body = crea una faccetta del corpo per i tuoi allenamenti?

journal.window.import.body.facet.shared.ask.named = archivia i tuoi allenamenti sotto la faccetta a cui hai dato il nome { $facet_name }?

journal.window.import.body.facet.shared.ask.unmute = la tua faccetta del corpo è silenziata. riattivala per i tuoi allenamenti?

journal.window.import.body.facet.shared.files.named = questo archivia ogni allenamento di questo download sotto { $facet_name }, compresi quelli già nella vista delle attività. l'anteprima indica quanti si sposterebbero.

journal.window.import.body.facet.shared.heading = faccetta

journal.window.import.body.facet.shared.no = no

journal.window.import.body.facet.shared.no.means = se dici no, i nuovi allenamenti non compaiono nella vista delle attività, non ne derivano persone o cose, e gli agenti limitati ad alcune faccette non li vedranno. la ricerca e la vista del corpo li mostrano comunque.

journal.window.import.body.facet.shared.none.hint = i nuovi allenamenti in questa importazione non compaiono nella vista delle attività, non ne derivano persone o cose, e gli agenti limitati ad alcune faccette non li vedranno. la ricerca e la vista del corpo li mostrano comunque.

journal.window.import.body.facet.shared.none.option = nessuna faccetta

journal.window.import.body.facet.shared.offer.changed = la domanda sulla faccetta è cambiata dopo che l'hai vista, quindi la tua risposta non è stata salvata. la scheda ora mostra a che punto è.

journal.window.import.body.facet.shared.this.import = faccetta per questa importazione

journal.window.import.body.facet.shared.unanswered = rispondi prima alla domanda sulla faccetta, poi mostra di nuovo l'anteprima.

journal.window.import.body.facet.shared.yes = sì

journal.window.import.body.history.busy = { $reason }{ $slot1 }quando finisce, importa di nuovo l'esportazione.

journal.window.import.body.history.carried = fermata prima di finire. proseguita dalla tua importazione in data{ $slot1 }{ $time }.

journal.window.import.body.history.carried.running = fermata prima di finire. proseguita dalla tua importazione in data{ $slot1 }{ $time }, che è in esecuzione ora.

journal.window.import.body.history.followed.done = fermata prima di finire. la tua importazione in data{ $slot1 }{ $time }{ $slot2 }è partita dopo.

journal.window.import.body.history.followed.running = fermata prima di finire. la tua importazione in data{ $slot1 }{ $time }{ $slot2 }è in esecuzione ora.

journal.window.import.body.history.partly.saved.many = { $count }{ $slot1 }parti del tuo diario non hanno finito di salvarsi. reimportare qualsiasi esportazione di { $slot2 } le ritenta.

journal.window.import.body.history.partly.saved.one = 1 parte del tuo diario non ha finito di salvarsi. reimportare qualsiasi esportazione di { $slot1 } la ritenta.

journal.window.import.body.history.partly.saved.unknown = alcune parti del tuo diario non hanno finito di salvarsi. reimportare qualsiasi esportazione di { $slot1 } le ritenta.

journal.window.import.body.history.stopped.default = si è fermata prima di finire. importa di nuovo l'esportazione per finire.

journal.window.import.body.history.time.label = { $day }{ $slot1 }{ $month },{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = non avviato

journal.window.import.body.label.failed = non importato

journal.window.import.body.label.partly.saved = salvato in parte

journal.window.import.body.label.saved = salvato

journal.window.import.body.label.stopped = fermato

journal.window.import.body.phase.words.place.sorting.what.it.read = ordinamento di ciò che ha letto

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = controllo di ciò che un'importazione precedente ha lasciato

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = nuovo tentativo di ciò che non si è salvato

journal.window.import.body.phase.words.scan.reading.your.export = lettura della tua esportazione

journal.window.import.body.phase.words.write.saving = salvataggio

journal.window.import.body.status.reason.busy = un'altra importazione di { $slot1 } era in esecuzione, quindi questa non si è avviata.

journal.window.import.body.status.reason.disk.full = il disco del computer su cui gira il tuo diario si è riempito prima della fine.

journal.window.import.body.status.reason.export.incomplete = questa esportazione sembra incompleta, quindi non ne è stato salvato niente. esportala di nuovo da { $slot1 } e importa la nuova copia.

journal.window.import.body.status.reason.export.too.large = una volta decompressa, questa esportazione supera i 68,7 { $slot1 }, il limite per importazione.

journal.window.import.body.status.reason.export.unreadable = non è stato possibile leggere questa esportazione. esportala di nuovo da { $slot1 } e importa la nuova copia.

journal.window.import.body.status.reason.facet = la faccetta scelta è silenziata o assente, quindi non è stato importato niente.

journal.window.import.body.status.reason.go.ahead = non aveva il tuo via libera, quindi non è stato importato niente.

journal.window.import.body.status.reason.no.room = non c'era spazio sul computer su cui gira il tuo diario per avviarla, quindi non è stato importato niente. libera spazio, poi importa di nuovo l'esportazione.

journal.window.import.body.status.reason.not.started = non si è avviata, quindi non è stato importato niente.

journal.window.import.body.status.reason.not.this.import = questa importazione non contiene quell'esportazione, quindi non è stato importato niente.

journal.window.import.body.status.reason.other = si è fermata prima di finire.

journal.window.import.body.status.reason.permission = non è stato consentito al diario di aprire l'esportazione.

journal.window.import.body.status.reason.preview.again = la faccetta, il fuso orario o l'esportazione sono cambiati dopo l'anteprima, quindi non è stato importato niente. importa di nuovo l'esportazione dalla scheda { $slot1 }.

journal.window.import.body.status.reason.whole.export = un'importazione di { $slot1 } legge sempre tutta l'esportazione, quindi non è stato importato niente.

journal.window.import.body.status.reason.windows.not.saving = non è stato possibile salvare troppe parti di fila del tuo diario, quindi si è fermata.

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }libera spazio, poi importa di nuovo l'esportazione.

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }importa di nuovo l'esportazione per finire.

journal.window.import.body.status.upload.limit.mac = questa esportazione è più grande di 4,3 { $slot1 }, il massimo che questa pagina carica. invece, nel menu journal dell'app del diario, scegli apri il terminale di amministrazione ed esegui: { $slot2 }

journal.window.import.body.status.upload.limit.other = questa esportazione è più grande di 4,3 { $slot1 }, il massimo che questa pagina carica. invece, da un terminale sul computer su cui gira il tuo diario, esegui: { $slot2 }

journal.window.import.button.label.check.status = controlla lo stato

journal.window.import.button.label.choose.folder = scegli la cartella

journal.window.import.button.label.next = avanti

journal.window.import.button.label.prev = precedente

journal.window.import.button.label.preview.import = mostra l'anteprima dell'importazione

journal.window.import.button.label.validate = valida

journal.window.import.column.heading.entries = elementi

journal.window.import.column.heading.file = file

journal.window.import.column.heading.imported.at = data e ora di importazione

journal.window.import.column.heading.imported.to = giorno nel diario

journal.window.import.column.heading.source = fonte

journal.window.import.column.heading.status = stato

journal.window.import.consent.import.removal.erasenow.erase.now = cancella ora

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = le entità rilevate perdono il legame con l'importazione. i campioni vocali importati vengono rimossi dalle tue voci conosciute. le entità che curi restano, e ciò che il tuo diario ha scritto su di loro può ancora menzionarla.

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = le entità rilevate perdono il legame con l'importazione. i campioni vocali importati vengono rimossi dalle tue voci conosciute. le entità che curi non si cancellano, e ciò che il tuo diario ha scritto su di loro può ancora menzionarla.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = le entità rilevate perdono il legame con le importazioni. i relativi campioni vocali vengono rimossi dalle tue voci conosciute. le entità che curi restano, e ciò che il tuo diario ha scritto su di loro può ancora menzionarle.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = le entità rilevate perdono il legame con le importazioni. i relativi campioni vocali vengono rimossi dalle tue voci conosciute. le entità che curi non si cancellano, e ciò che il tuo diario ha scritto su di loro può ancora menzionarle.

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = questo cancella ciò che è proprio dell'importazione:

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = questo sposta ciò che è proprio dell'importazione:

journal.window.import.consent.import.removal.movetotrash.move.to.trash = sposta nel cestino

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = questo cancella i segmenti propri di ogni importazione, ogni file originale che ha conservato e la sua riga nella tua cronologia delle importazioni.

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = questo sposta i segmenti propri di ogni importazione, ogni file originale che ha conservato e la sua riga nella tua cronologia delle importazioni.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = esce ora dal tuo diario e non si può recuperare.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = esce ora dal tuo diario e aspetta nel cestino, poi viene cancellata. puoi recuperarla fino ad allora.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = escono ora dal tuo diario e non si possono recuperare.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = escono ora dal tuo diario e aspettano nel cestino, poi vengono cancellate. puoi recuperare ognuna fino ad allora.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = parte di ciò che hanno portato può restare, perché un'importazione precedente nel tuo diario l'ha portata per prima. va con quell'importazione.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = parte di ciò che hanno portato può restare e non essere cancellata, perché un'importazione precedente nel tuo diario l'ha portata per prima. va con quell'importazione.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = parte di ciò che ha portato può restare, perché un'importazione precedente nel tuo diario l'ha portata per prima. va con quell'importazione.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = parte di ciò che ha portato può restare e non essere cancellata, perché un'importazione precedente nel tuo diario l'ha portata per prima. va con quell'importazione.

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = le attività derivate perdono il legame con l'importazione. i resoconti giornalieri e settimanali spariscono dalla ricerca. il tuo diario li riscrive da ciò che resta con il ragionamento che hai scelto.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = attività, riepiloghi ed entità ricavati da essa altrove nel tuo diario non vengono cancellati e possono ancora menzionarla.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = attività, riepiloghi ed entità ricavati da essa altrove nel tuo diario restano dove sono e possono ancora menzionarla.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = attività, riepiloghi ed entità ricavati da esse altrove nel tuo diario non vengono cancellati e possono ancora menzionarle.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = attività, riepiloghi ed entità ricavati da esse altrove nel tuo diario restano dove sono e possono ancora menzionarle.

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = le attività derivate perdono il legame con le importazioni. i resoconti giornalieri e settimanali spariscono dalla ricerca. il tuo diario li riscrive da ciò che resta con il ragionamento che hai scelto.

journal.window.import.consent.import.removal.title.delete.this.import = eliminare questa importazione?

journal.window.import.consent.import.removal.title.erase.this.import.now = cancellare questa importazione ora?

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = tutto ciò che ha portato resta e non viene cancellato, perché un'importazione precedente nel tuo diario l'ha portato per prima. va con quell'importazione.

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = tutto ciò che ha portato resta, perché un'importazione precedente nel tuo diario l'ha portato per prima. va con quell'importazione.

journal.window.import.consent.removal.again.apple.health.erase = ogni esportazione Apple Health contiene tutta la tua cronologia, quindi importarne una di nuovo riporta ciò che questo cancella.

journal.window.import.consent.removal.again.apple.health.move = ogni esportazione Apple Health contiene tutta la tua cronologia, quindi importarne una di nuovo riporta ciò che questo elimina.

journal.window.import.consent.removal.again.oura.erase = la sincronizzazione Oura esclude ciò che cancelli qui. per recuperarlo, richiedi una sincronizzazione per i giorni coperti dall'importazione.

journal.window.import.consent.removal.again.oura.move = la sincronizzazione Oura esclude ciò che elimini qui. per recuperarlo, richiedi una sincronizzazione per i giorni coperti dall'importazione.

journal.window.import.consent.removal.again.strava.erase = importare di nuovo un download Strava riporta gli allenamenti che questo cancella.

journal.window.import.consent.removal.again.strava.move = importare di nuovo un download Strava riporta gli allenamenti che questo elimina.

journal.window.import.consent.removal.multiple.erase = { $quantity ->
    [one] cancellare { $import_count } importazione ora?
    [many] cancellare { $import_count } di importazioni ora?
   *[other] cancellare { $import_count } importazioni ora?
}

journal.window.import.consent.removal.multiple.move = { $quantity ->
    [one] eliminare { $import_count } importazione?
    [many] eliminare { $import_count } di importazioni?
   *[other] eliminare { $import_count } importazioni?
}

journal.window.import.consent.removal.storage.total = dimensione totale: { $storage }

journal.window.import.content.fallback.activity.numbered = Attività { $number }

journal.window.import.content.fallback.audio = Importazione audio

journal.window.import.content.fallback.conversation.numbered = Conversazione { $number }

journal.window.import.content.fallback.conversation.segment = Segmento di conversazione

journal.window.import.content.fallback.event.untitled = Evento senza titolo

journal.window.import.content.fallback.image = Importazione immagine

journal.window.import.content.fallback.note = Nota

journal.window.import.content.month.heading.count = { $quantity ->
    [one] { $month } { $year }, { $count } elemento
    [many] { $month } { $year }, { $count } di elementi
   *[other] { $month } { $year }, { $count } elementi
}

journal.window.import.content.speaker.assistant = Assistente

journal.window.import.content.speaker.human = Umano

journal.window.import.content.speaker.unknown = Sconosciuto

journal.window.import.content.speaker.you = Tu

journal.window.import.content.type.audio = audio

journal.window.import.content.type.conversation = chat

journal.window.import.content.type.document = documento

journal.window.import.content.type.event = evento

journal.window.import.content.type.highlight.group = evidenziazioni

journal.window.import.content.type.image = immagine

journal.window.import.content.type.note = nota

journal.window.import.content.type.pdf = pdf

journal.window.import.detail.content.attendees = { $quantity ->
    [one] { $count } partecipante
    [many] { $count } di partecipanti
   *[other] { $count } partecipanti
}

journal.window.import.detail.content.duration.minutes = { $minutes } min

journal.window.import.detail.content.highlights = { $quantity ->
    [one] { $count } evidenziazione
    [many] { $count } di evidenziazioni
   *[other] { $count } evidenziazioni
}

journal.window.import.detail.content.messages = { $quantity ->
    [one] { $count } messaggio
    [many] { $count } di messaggi
   *[other] { $count } messaggi
}

journal.window.import.detail.content.summary.count = { $quantity ->
    [one] { $source_name }, { $count } elemento
    [many] { $source_name }, { $count } di elementi
   *[other] { $source_name }, { $count } elementi
}

journal.window.import.detail.count.entities = { $quantity ->
    [one] { $count } entità
    [many] { $count } di entità
   *[other] { $count } entità
}

journal.window.import.detail.count.entries = { $quantity ->
    [one] { $count } elemento
    [many] { $count } di elementi
   *[other] { $count } elementi
}

journal.window.import.detail.count.files = { $quantity ->
    [one] { $count } file
    [many] { $count } di file
   *[other] { $count } file
}

journal.window.import.detail.duration.completed.day = { $quantity ->
    [one] completata in { $count } giorno
    [many] completata in { $count } di giorni
   *[other] completata in { $count } giorni
}

journal.window.import.detail.duration.completed.hour = { $quantity ->
    [one] completata in { $count } ora
    [many] completata in { $count } di ore
   *[other] completata in { $count } ore
}

journal.window.import.detail.duration.completed.minute = { $quantity ->
    [one] completata in { $count } minuto
    [many] completata in { $count } di minuti
   *[other] completata in { $count } minuti
}

journal.window.import.detail.duration.completed.short = completata in meno di un minuto

journal.window.import.detail.duration.elapsed.day = { $quantity ->
    [one] { $count } giorno
    [many] { $count } di giorni
   *[other] { $count } giorni
}

journal.window.import.detail.duration.elapsed.hour = { $quantity ->
    [one] { $count } ora
    [many] { $count } di ore
   *[other] { $count } ore
}

journal.window.import.detail.duration.elapsed.minute = { $quantity ->
    [one] { $count } minuto
    [many] { $count } di minuti
   *[other] { $count } minuti
}

journal.window.import.detail.duration.elapsed.short = meno di un minuto

journal.window.import.detail.heading.timestamp = importazione: { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
    [one] 1 giorno di dati del corpo era nascosto nell'archivio compresso, quindi è nascosto anche in questo diario.
    [many] { $count } di giorni di dati del corpo erano nascosti nell'archivio compresso, quindi sono nascosti anche in questo diario.
   *[other] { $count } giorni di dati del corpo erano nascosti nell'archivio compresso, quindi sono nascosti anche in questo diario.
}

journal.window.import.detail.merge.clock.hours = { $quantity ->
    [one] 1 ora di { $source } può comparire all'ora sbagliata: è stata salvata in un fuso orario diverso da quello che questo diario ha per { $source }.
    [many] { $count } di ore di { $source } possono comparire all'ora sbagliata: sono state salvate in un fuso orario diverso da quello che questo diario ha per { $source }.
   *[other] { $count } ore di { $source } possono comparire all'ora sbagliata: sono state salvate in un fuso orario diverso da quello che questo diario ha per { $source }.
}

journal.window.import.detail.merge.clock.under.hour = meno di un'ora di { $source } può comparire all'ora sbagliata: è stata salvata in un fuso orario diverso da quello che questo diario ha per { $source }.

journal.window.import.detail.merge.copied = { $quantity ->
    [one] { $count } copiato
    [many] { $count } copiati
   *[other] { $count } copiati
}

journal.window.import.detail.merge.errored = { $quantity ->
    [one] { $count } in errore
    [many] { $count } in errore
   *[other] { $count } in errore
}

journal.window.import.detail.merge.links.left.out = { $quantity ->
    [one] { $count } collegamento di entità lasciato fuori
    [many] { $count } di collegamenti di entità lasciati fuori
   *[other] { $count } collegamenti di entità lasciati fuori
}

journal.window.import.detail.merge.owner.collision = questo diario appartiene a { $journal_owner }, e il diario importato indica { $archive_owner } come suo titolare. il titolare di questo diario non cambia; l'altra persona è entrata come entità normale.

journal.window.import.detail.merge.owner.collision.staged = questo diario appartiene a { $journal_owner } e quello importato indica { $archive_owner } come titolare. chi possiede questo diario resta la stessa persona. i dati dell'altra persona sono stati trattenuti e non sono stati aggiunti.

journal.window.import.detail.merge.skipped = { $quantity ->
    [one] { $count } saltato
    [many] { $count } saltati
   *[other] { $count } saltati
}

journal.window.import.detail.merge.staged = { $quantity ->
        [one] { $count } trattenuta, non aggiunta
        [many] { $count } trattenute, non aggiunte
       *[other] { $count } trattenute, non aggiunte
    }

journal.window.import.detail.merge.staged.omitted = { $quantity ->
        [one] { $count } altra trattenuta
        [many] { $count } altre trattenute
       *[other] { $count } altre trattenute
    }

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable = { $quantity ->
    [one] non è stato possibile estrarre 1 pagina
    [many] non è stato possibile estrarre { $count } di pagine
   *[other] non è stato possibile estrarre { $count } pagine
}

journal.window.import.detail.preview.recordings = { $recording_quantity ->
    [one] { $day_quantity ->
        [one] { $recordings } segmento in { $days } giorno
        [many] { $recordings } segmento in { $days } di giorni
       *[other] { $recordings } segmento in { $days } giorni
    }
    [many] { $day_quantity ->
        [one] { $recordings } di segmenti in { $days } giorno
        [many] { $recordings } di segmenti in { $days } di giorni
       *[other] { $recordings } di segmenti in { $days } giorni
    }
   *[other] { $day_quantity ->
        [one] { $recordings } segmenti in { $days } giorno
        [many] { $recordings } segmenti in { $days } di giorni
       *[other] { $recordings } segmenti in { $days } giorni
    }
}

journal.window.import.detail.provenance.importer = importatore di { $source_type }

journal.window.import.detail.provenance.processed = elaborata { $finished_at }

journal.window.import.field.label.context = contesto

journal.window.import.field.label.date = data

journal.window.import.field.label.keep.originals = conserva gli originali

journal.window.import.field.label.manifest.filename = nome file del manifest

journal.window.import.field.label.source = fonte

journal.window.import.field.label.time.zone.in.recording.filenames = fuso orario nei nomi dei file delle registrazioni

journal.window.import.field.placeholder.e.g.paste.from.notes.app = es. incolla dall'app note

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = es. rae pranzo con joe

journal.window.import.field.placeholder.e.g.weekly.planning = es. pianificazione settimanale

journal.window.import.field.placeholder.paste.text.here = incolla qui il testo…

journal.window.import.field.placeholder.search.items = cerca elementi…

journal.window.import.guide.apple.health.line1 = ottieni la tua esportazione { $slot1 }

journal.window.import.guide.apple.health.line11 = prima di importare

journal.window.import.guide.apple.health.line13 = questa importazione legge allenamenti, sonno, tempo di consapevolezza, frequenza cardiaca e altre misurazioni, totali giornalieri come passi e distanza, e annotazioni come alimenti e sintomi. il resto viene escluso e il riepilogo indica i tipi di dati saltati. i dati importati restano nella cartella del diario e vengono copiati con essa. se usi il backup cifrato, sono inclusi. il file esportato non viene conservato dopo l'importazione.

journal.window.import.guide.apple.health.line15 = se importi di nuovo la stessa esportazione ritrovi solo ciò che hai eliminato, e un'esportazione più recente aggiunge anche le novità. un giorno nascosto nella vista del corpo resta nascosto.

journal.window.import.guide.apple.health.line3.v2 = sul tuo iphone, apri l'app **Salute**

journal.window.import.guide.apple.health.line4.v2 = tocca **Riepilogo**, poi la tua foto o le iniziali in alto a destra

journal.window.import.guide.apple.health.line5.v2 = tocca **Esporta tutti i dati sanitari**, poi **Esporta**. una cronologia lunga può metterci un po', quindi lascia l'app aperta finché non finisce

journal.window.import.guide.apple.health.line6 = invia { $slot1 } al dispositivo da cui stai caricando. puoi usare { $slot2 } verso un mac oppure salvare il file nell'app File e copiarlo

journal.window.import.guide.apple.health.line7 = caricalo qui

journal.window.import.guide.apple.health.line9 = se l'esportazione finisce quasi subito e il file è minuscolo, non ha funzionato. esportala di nuovo.

journal.window.import.guide.chatgpt.line1 = esporta la tua cronologia { $slot1 }

journal.window.import.guide.chatgpt.line3 = apri [{ $slot1 }]({ $slot2 })

journal.window.import.guide.chatgpt.line4 = fai clic sull'icona del profilo nell'angolo in basso a sinistra

journal.window.import.guide.chatgpt.line5 = seleziona { $slot1 }

journal.window.import.guide.chatgpt.line6 = vai a { $slot1 }

journal.window.import.guide.chatgpt.line7 = fai clic su { $slot1 }

journal.window.import.guide.chatgpt.line8 = riceverai un'email con un link per il download. può richiedere qualche minuto

journal.window.import.guide.chatgpt.line9 = scarica il file { $slot1 } dall'email

journal.window.import.guide.claude.line1 = esporta la tua cronologia { $slot1 }

journal.window.import.guide.claude.line3 = apri [{ $slot1 }]({ $slot2 })

journal.window.import.guide.claude.line4 = fai clic sull'icona del profilo nell'angolo in basso a sinistra

journal.window.import.guide.claude.line5 = seleziona { $slot1 }

journal.window.import.guide.claude.line6 = seleziona { $slot1 } nella barra laterale, poi scorri fino alla sezione { $slot2 }

journal.window.import.guide.claude.line7 = fai clic su { $slot1 }

journal.window.import.guide.claude.line8 = riceverai un'email con un link per il download

journal.window.import.guide.claude.line9 = scarica il file { $slot1 } dall'email

journal.window.import.guide.facebook.download = { $slot1 } ti avvisa quando i tuoi file sono pronti. scaricali presto, perché i link scadono.

journal.window.import.guide.facebook.encrypted = le chat di { $slot1 } crittografate end-to-end arrivano in un download separato. questa importazione non può includere quel { $slot2 }.

journal.window.import.guide.facebook.format = scegli { $slot1 } come formato e tutto il periodo come intervallo di date. potrebbero essere impostati diversamente.

journal.window.import.guide.facebook.left = il tuo diario conserva copie piccole delle foto dei tuoi post e dei tuoi album e, se lo scegli, delle tue chat. questa importazione non include video, messaggi vocali di { $slot1 } o foto a grandezza originale.

journal.window.import.guide.facebook.open = su { $slot1 }, apri le impostazioni e cerca l'opzione per esportare le tue informazioni. scegli di esportarle sul tuo dispositivo.

journal.window.import.guide.facebook.several = se ricevi più di un file { $slot1 }, inizia da quello che contiene i tuoi post o le tue chat. puoi aggiungergli quelli che contengono solo foto e video prima di avviare l'importazione.

journal.window.import.guide.facebook.sign.in = il tuo diario non conserva il file { $slot1 } dopo l'importazione. quello che hai scaricato può contenere un accesso a { $slot2 } salvato, quindi eliminalo quando hai finito.

journal.window.import.guide.gemini.line1 = esporta la tua cronologia { $slot1 }

journal.window.import.guide.gemini.line10 = scarica il file { $slot1 } quando è pronto

journal.window.import.guide.gemini.line3 = vai a [{ $slot1 }]({ $slot2 })

journal.window.import.guide.gemini.line4 = fai clic su { $slot1 }

journal.window.import.guide.gemini.line5 = scorri giù e seleziona solo { $slot1 }

journal.window.import.guide.gemini.line6 = fai clic su { $slot1 }, poi deseleziona tutto tranne { $slot2 }

journal.window.import.guide.gemini.line7 = fai clic su { $slot1 }, poi scorri giù e fai clic su { $slot2 }

journal.window.import.guide.gemini.line8 = scegli { $slot1 }, tipo di file { $slot2 } e la dimensione che preferisci

journal.window.import.guide.gemini.line9 = fai clic su { $slot1 }. può richiedere da minuti a ore, in base alla tua cronologia

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = seleziona nella barra laterale il calendario che vuoi esportare

journal.window.import.guide.ics.line11 = vai a { $slot1 }

journal.window.import.guide.ics.line12 = salva il file { $slot1 }

journal.window.import.guide.ics.line13 = caricalo qui

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = apri [Calendario di { $slot1 }]({ $slot2 })

journal.window.import.guide.ics.line18 = vai a { $slot1 }

journal.window.import.guide.ics.line19 = seleziona { $slot1 }

journal.window.import.guide.ics.line20 = sotto { $slot1 }, seleziona il calendario e scegli { $slot2 }

journal.window.import.guide.ics.line21 = fai clic sul link { $slot1 } per scaricare

journal.window.import.guide.ics.line22 = carica qui il file { $slot1 }

journal.window.import.guide.ics.line3 = apri le [impostazioni di { $slot1 }]({ $slot2 })

journal.window.import.guide.ics.line4 = fai clic su { $slot1 }. questo scarica un file { $slot2 } che contiene i file { $slot3 } per ogni calendario

journal.window.import.guide.ics.line5 = carica qui il file { $slot1 }

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = apri l'app { $slot1 } sul tuo Mac

journal.window.import.guide.journal.archive.line1 = spostare un diario

journal.window.import.guide.journal.archive.line3 = sul diario che vuoi spostare, apri la sua schermata di importazione.

journal.window.import.guide.journal.archive.line4 = scegli { $slot1 } e seleziona { $slot2 }.

journal.window.import.guide.journal.archive.line5 = porta lo { $slot1 } scaricato in questo diario.

journal.window.import.guide.journal.archive.line6 = carica qui lo { $slot1 }, seleziona { $slot2 } per controllare i giorni che contiene, poi seleziona { $slot3 } per unirlo.

journal.window.import.guide.journal.archive.line8 = se l'altro diario è su un'altra macchina, scarica prima lo { $slot1 } dalla schermata di importazione di quel diario, poi caricalo qui.

journal.window.import.guide.step.number = passo { $step_number }

journal.window.import.guide.strava.line1 = ottieni il tuo download { $slot1 }

journal.window.import.guide.strava.line10 = il download può essere grande, perché contiene le tue foto e altro. questa importazione apre solo l'elenco dei tuoi allenamenti al suo interno, { $slot1 }. se preferisci non caricare il resto, decomprimilo e carica solo quel file.

journal.window.import.guide.strava.line12 = prima di importare

journal.window.import.guide.strava.line14 = gli allenamenti restano nella cartella del tuo diario e vengono copiati con essa. se usi il backup cifrato, sono inclusi. il file scaricato da { $slot1 } non viene conservato dopo l'importazione.

journal.window.import.guide.strava.line3 = accedi su strava.com da un computer. { $slot1 } offre il download solo sul suo sito, non nella sua app

journal.window.import.guide.strava.line4 = passa con il puntatore sul tuo nome in alto a destra e scegli { $slot1 }

journal.window.import.guide.strava.line5 = scegli { $slot1 }, poi { $slot2 } sotto { $slot3 }

journal.window.import.guide.strava.line6 = scegli { $slot1 }

journal.window.import.guide.strava.line7 = { $slot1 } ti invia un link via email. può volerci qualche ora. scarica il file { $slot2 }

journal.window.import.guide.strava.line8 = caricalo qui

journal.window.import.handoff.busy = l'app sta ancora aggiungendo file. riprova tra un momento.

journal.window.import.handoff.cancelled = nessun file scelto

journal.window.import.handoff.date = scegli una data, oppure lasciala vuota per far scegliere al tuo diario.

journal.window.import.handoff.delivered = { $name } ha raggiunto il tuo diario

journal.window.import.handoff.device = da { $device }

journal.window.import.handoff.health.expiry = rivedi questa esportazione entro un'ora, prima che il tuo diario rimuova la copia in attesa.

journal.window.import.handoff.health.review = rivedi l'importazione Apple Health

journal.window.import.handoff.health.unavailable = non è stato possibile aprire questa esportazione. sceglila di nuovo per rivederla.

journal.window.import.handoff.notebook = nome del taccuino (facoltativo)

journal.window.import.handoff.origin.android = dall'app di solstone per android

journal.window.import.handoff.origin.browser = dal tuo browser

journal.window.import.handoff.origin.cli = dalla riga di comando

journal.window.import.handoff.origin.desktop = da un computer

journal.window.import.handoff.origin.ios = dall'app di solstone per iphone e ipad

journal.window.import.handoff.origin.linux = dall'app di solstone per linux

journal.window.import.handoff.origin.macos = dall'app di solstone per mac

journal.window.import.handoff.origin.mobile = da un dispositivo mobile

journal.window.import.handoff.origin.windows = dall'app di solstone per windows

journal.window.import.handoff.refused = non è stato possibile aggiungere questo file. riprova.

journal.window.import.handoff.sending = invio di { $name } in corso

journal.window.import.handoff.waiting = in attesa di inviare { $name }

journal.window.import.history.archive.left.out = { $quantity ->
    [one] { $count } elemento dell'archivio escluso
    [many] { $count } di elementi dell'archivio esclusi
   *[other] { $count } elementi dell'archivio esclusi
}

journal.window.import.history.archive.processing = { $quantity ->
    [one] { $count } in attesa di elaborazione
    [many] { $count } in attesa di elaborazione
   *[other] { $count } in attesa di elaborazione
}

journal.window.import.history.archive.rejected = { $quantity ->
    [one] { $count } parte rifiutata
    [many] { $count } di parti rifiutate
   *[other] { $count } parti rifiutate
}

journal.window.import.history.archive.remaining = { $quantity ->
    [one] { $count } da salvare
    [many] { $count } da salvare
   *[other] { $count } da salvare
}

journal.window.import.history.archive.saved = { $quantity ->
    [one] { $count } parte salvata
    [many] { $count } di parti salvate
   *[other] { $count } parti salvate
}

journal.window.import.history.archive.unavailable = { $quantity ->
    [one] { $count } non disponibile
    [many] { $count } non disponibili
   *[other] { $count } non disponibili
}

journal.window.import.history.count.entries.unknown = { $import_quantity ->
    [one] { $imports } importazione, conteggio non disponibile.
    [many] { $imports } di importazioni, conteggio non disponibile.
   *[other] { $imports } importazioni, conteggio non disponibile.
}

journal.window.import.history.count.summary = { $import_quantity ->
    [one] { $entry_quantity ->
        [one] { $imports } importazione, { $entries } elemento.
        [many] { $imports } importazione, { $entries } di elementi.
       *[other] { $imports } importazione, { $entries } elementi.
    }
    [many] { $entry_quantity ->
        [one] { $imports } di importazioni, { $entries } elemento.
        [many] { $imports } di importazioni, { $entries } di elementi.
       *[other] { $imports } di importazioni, { $entries } elementi.
    }
   *[other] { $entry_quantity ->
        [one] { $imports } importazioni, { $entries } elemento.
        [many] { $imports } importazioni, { $entries } di elementi.
       *[other] { $imports } importazioni, { $entries } elementi.
    }
}

journal.window.import.history.load.more.count = { $total_quantity ->
    [one] { $shown_quantity ->
        [one] mostra altre ({ $shown_count } di { $total_count } mostrata)
        [many] mostra altre ({ $shown_count } di { $total_count } mostrate)
       *[other] mostra altre ({ $shown_count } di { $total_count } mostrate)
    }
    [many] { $shown_quantity ->
        [one] mostra altre ({ $shown_count } di { $total_count } mostrata)
        [many] mostra altre ({ $shown_count } di { $total_count } mostrate)
       *[other] mostra altre ({ $shown_count } di { $total_count } mostrate)
    }
   *[other] { $shown_quantity ->
        [one] mostra altre ({ $shown_count } di { $total_count } mostrata)
        [many] mostra altre ({ $shown_count } di { $total_count } mostrate)
       *[other] mostra altre ({ $shown_count } di { $total_count } mostrate)
    }
}

journal.window.import.history.stalled.import = in stallo: nessun aggiornamento da 10 minuti. id dell'importazione: { $import_id }.

journal.window.import.import.delete.copy.back.back = indietro

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = i dati del corpo che ha importato

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = è già in spostamento o in cancellazione. ricarica tra un minuto per controllare.

journal.window.import.import.delete.copy.cancel.cancel = annulla

journal.window.import.import.delete.copy.delete.delete = elimina

journal.window.import.import.delete.copy.done.done = fatto

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = non è stato cancellato perché l'importazione è ancora in corso. riprova quando è finita.

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = non è stato cancellato. riprova.

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = un giorno che nascondi nella vista del corpo resta nascosto quando lo importi o lo sincronizzi di nuovo.

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = non è stato spostato perché l'importazione è ancora in corso. riprova quando è finita.

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = potrebbe essere già di nuovo nel tuo diario. ricarica per controllare.

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = potrebbe essere già cancellato. ricarica per controllare.

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = potrebbe essere già nel cestino. ricarica per controllare.

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = è di nuovo nel tuo diario.

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = è nel cestino. puoi riprovare da lì.

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = è ancora nel cestino. puoi riprovare da lì.

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = è ancora nel tuo diario.

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = potrebbero essere già di nuovo nel tuo diario. ricarica per controllare.

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = potrebbero essere già stati cancellati. ricarica per controllare.

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = potrebbero essere già nel cestino. ricarica per controllare.

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = sono di nuovo nel tuo diario.

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = sono ancora nel cestino. puoi riprovare da lì.

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = cancelli anche i suoi segmenti che hai già spostato singolarmente nel cestino.

journal.window.import.import.delete.copy.opentrash.open.trash = apri il cestino

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = ogni file originale che ha conservato

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = non è stato spostato. riprova.

journal.window.import.import.delete.copy.recover.recover = ripristina

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = la sua riga nella cronologia delle importazioni

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = i segmenti che ha importato

journal.window.import.import.delete.copy.select.select = seleziona

journal.window.import.import.delete.copy.selectall.select.all = seleziona tutto

journal.window.import.import.delete.copy.title.couldn.t.erase.those = non è stato possibile cancellare queste importazioni

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = non è stato possibile spostarlo nel cestino

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = non è stato possibile spostare queste importazioni nel cestino

journal.window.import.import.delete.copy.title.couldn.t.recover.those = non è stato possibile ripristinare queste importazioni

journal.window.import.import.delete.copy.title.moved.to.the.trash = spostato nel cestino

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = il tuo diario non ha risposto

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = gli allenamenti che ha importato

journal.window.import.import.source.names.audio.archive.audio.archive = archivio audio

journal.window.import.import.source.names.audio.audio.folder = cartella audio

journal.window.import.import.source.names.document.document = documento

journal.window.import.import.source.names.ics.calendar = calendario

journal.window.import.import.source.names.image.image = immagine

journal.window.import.import.source.names.journal.archive.journal = diario

journal.window.import.import.source.names.quick.quick.import = importazione rapida

journal.window.import.import.source.names.recording.meeting.audio = audio della riunione

journal.window.import.import.source.names.text.text = testo

journal.window.import.import.view.choose.the.time.zone.in.the = scegli il fuso orario nei nomi dei file delle registrazioni, oppure inserisci il nome del file manifest.

journal.window.import.import.view.could.not.read.the.archive.size = non è stato possibile leggere la dimensione dell'archivio compresso

journal.window.import.import.view.could.not.read.the.import.size = non è stato possibile leggere la dimensione dell'importazione

journal.window.import.import.view.import.failed = importazione non riuscita

journal.window.import.import.view.import.status.unavailable = stato dell'importazione non disponibile

journal.window.import.import.view.import.unconfirmed = importazione non confermata

journal.window.import.import.view.nothing.new = niente di nuovo

journal.window.import.import.view.path.not.found = Percorso non trovato

journal.window.import.import.view.please.enter.the.path.to.your = Inserisci il percorso della tua cartella.

journal.window.import.import.view.please.select.a.file.to.import = Seleziona un file da importare.

journal.window.import.import.view.recordings.saved = importazione salvata

journal.window.import.import.view.recordings.saved.processing.continues = registrazioni salvate; l'elaborazione continua

journal.window.import.import.view.validation.failed = Validazione non riuscita

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.link.label.back.to.imports = ← indietro alle importazioni

journal.window.import.link.label.back.to.sources = ← indietro alle fonti

journal.window.import.link.label.browse.what.was.imported = sfoglia ciò che è stato importato →

journal.window.import.link.label.choose.a.source = scegli una fonte →

journal.window.import.link.label.download.this.journal = scarica questo diario

journal.window.import.link.label.import.another.source = importa un'altra fonte

journal.window.import.link.label.see.it.in.the.body.app = vedilo nella vista del corpo →

journal.window.import.link.label.see.when.your.devices.last.added.something = vedi l'ultima aggiunta dei tuoi dispositivi →

journal.window.import.link.label.view.imported.content = vedi i contenuti importati

journal.window.import.option.label.all.months = tutti i mesi

journal.window.import.option.label.all.sources = tutte le fonti

journal.window.import.option.label.choose.a.time.zone = scegli un fuso orario

journal.window.import.owner.desc.import.from.any.source.above = importa da qualsiasi fonte qui sopra.

journal.window.import.owner.heading.couldn.t.load.your.import.history = non è stato possibile caricare la cronologia delle importazioni

journal.window.import.owner.heading.no.imports.match.this.filter = nessuna importazione corrisponde a questo filtro

journal.window.import.owner.heading.no.imports.yet = ancora nessuna importazione

journal.window.import.owner.message.check.your.import.history.before.trying = controlla la cronologia delle importazioni prima di riprovare.

journal.window.import.owner.title.upload.interrupted = caricamento interrotto

journal.window.import.ox.detail.add.zip.adding = aggiunta delle foto di quello { $slot1 } in corso…

journal.window.import.ox.detail.add.zip.button = aggiungi un altro { $slot1 }

journal.window.import.ox.detail.add.zip.done = hai aggiunto uno { $slot1 } di foto a questa importazione.

journal.window.import.ox.detail.add.zip.hint = { $slot2 } può dividere un'esportazione in più { $slot1 }. aggiungi qui quelli che contengono solo foto e video prima di avviare l'importazione.

journal.window.import.ox.detail.back.to.imports = indietro alle importazioni

journal.window.import.ox.detail.checking = controllo del contenuto di { $name }…

journal.window.import.ox.detail.context.hint = una breve nota su che cos'è, così è più facile ritrovarla più tardi

journal.window.import.ox.detail.context.label = contesto (opzionale)

journal.window.import.ox.detail.discard.body = questa azione rimuove dal diario il file in attesa. non è stato ancora importato niente.

journal.window.import.ox.detail.discard.button = scarta la copia in attesa

journal.window.import.ox.detail.discard.cancel = annulla

journal.window.import.ox.detail.discard.confirm = scarta

journal.window.import.ox.detail.discard.title = scartare questa copia in attesa?

journal.window.import.ox.detail.expired.badge = scaduto

journal.window.import.ox.detail.expired.body = la copia in attesa è stata rimossa perché l'importazione non è partita entro un'ora.

journal.window.import.ox.detail.expired.recovery = se l'hai aggiunto da un'app di solstone, apri l'importazione lì per inviarlo di nuovo, oppure torna alle importazioni per scegliere di nuovo il file.

journal.window.import.ox.detail.expiry.note = se esci senza avviare, il tuo diario rimuove la copia in attesa dopo un'ora.

journal.window.import.ox.detail.facet.label = in quale faccetta devono andare?

journal.window.import.ox.detail.found.heading = che cosa ha trovato il tuo diario

journal.window.import.ox.detail.keep.originals.hint = vale per questa importazione e per quelle future dello stesso tipo. se disattivi l'opzione, le copie caricate vengono rimosse dal tuo diario dopo la lettura. le importazioni precedenti restano come sono.

journal.window.import.ox.detail.no.facet = nessuna faccetta

journal.window.import.ox.detail.nothing.new = niente di nuovo da importare da questo file.

journal.window.import.ox.detail.space.available = spazio necessario: circa { $need } · spazio libero dove si trova il diario: { $free }

journal.window.import.ox.detail.space.insufficient = non c'è abbastanza spazio libero dove si trova il tuo diario per importarlo. libera spazio lì e riprova.

journal.window.import.ox.detail.try.preview.again = riprova l'anteprima

journal.window.import.ox.discard.already.started = l'importazione è già avviata o elaborata

journal.window.import.ox.discard.import.active = l'importazione è attualmente attiva

journal.window.import.ox.discard.import.locked = l'importazione è bloccata

journal.window.import.ox.discard.journal.busy = il diario è occupato

journal.window.import.ox.discard.metadata.unverified = non è stato possibile verificare i metadati dell'importazione

journal.window.import.ox.discard.not.waiting = l'importazione non è più in attesa di avvio

journal.window.import.ox.history.review.link = rivedi e conferma

journal.window.import.ox.status.ready.to.review = pronta da rivedere

journal.window.import.ox.tray.attention.badge = richiede attenzione

journal.window.import.ox.tray.attention.remove = apri l'importazione nell'app di solstone per rimuoverla.

journal.window.import.ox.tray.attention.retryable = apri l'importazione nell'app di solstone per riprovare o rimuovere.

journal.window.import.ox.tray.completed.summary = completato · { $summary }

journal.window.import.ox.tray.heading = da questo dispositivo

journal.window.import.ox.tray.in.journal = nel tuo diario

journal.window.import.ox.tray.in.journal.stage = nel tuo diario · { $stage }

journal.window.import.ox.tray.review.action = rivedi e conferma

journal.window.import.ox.tray.review.detail = salvato nel tuo diario. mostra l'anteprima e conferma per iniziare.

journal.window.import.ox.tray.review.heading = in attesa della tua revisione

journal.window.import.ox.tray.sending.device = invio dal tuo { $device } in corso…

journal.window.import.ox.tray.sending.generic = invio al tuo diario in corso…

journal.window.import.ox.tray.view.import = vedi l'importazione

journal.window.import.ox.tray.waiting = in attesa nell'app di solstone

journal.window.import.preview.apple.daily.totals = { $quantity ->
    [one] { $count } totale giornaliero
    [many] { $count } di totali giornalieri
   *[other] { $count } totali giornalieri
}

journal.window.import.preview.apple.daily.totals.label = { $quantity ->
    [one] totale giornaliero
    [many] totali giornalieri
   *[other] totali giornalieri
}

journal.window.import.preview.apple.left.out = { $quantity ->
    [one] { $count } altro tipo escluso (vedi riepilogo)
    [many] { $count } di altri tipi esclusi (vedi riepilogo)
   *[other] { $count } altri tipi esclusi (vedi riepilogo)
}

journal.window.import.preview.apple.logged = { $quantity ->
    [one] { $count } elemento registrato
    [many] { $count } di elementi registrati
   *[other] { $count } elementi registrati
}

journal.window.import.preview.apple.logged.label = { $quantity ->
    [one] elemento registrato
    [many] elementi registrati
   *[other] elementi registrati
}

journal.window.import.preview.apple.mindful = { $quantity ->
    [one] { $count } sessione di consapevolezza
    [many] { $count } di sessioni di consapevolezza
   *[other] { $count } sessioni di consapevolezza
}

journal.window.import.preview.apple.mindful.label = { $quantity ->
    [one] sessione di consapevolezza
    [many] sessioni di consapevolezza
   *[other] sessioni di consapevolezza
}

journal.window.import.preview.apple.move.listed = { $quantity ->
    [one] dire sì può spostare nella faccetta di questa importazione fino a { $count } voce già elencata nella vista delle attività
    [many] dire sì può spostare nella faccetta di questa importazione fino a { $count } di voci già elencate nella vista delle attività
   *[other] dire sì può spostare nella faccetta di questa importazione fino a { $count } voci già elencate nella vista delle attività
}

journal.window.import.preview.apple.nights = { $quantity ->
    [one] { $count } notte composta dalle fasi del sonno
    [many] { $count } di notti composte dalle fasi del sonno
   *[other] { $count } notti composte dalle fasi del sonno
}

journal.window.import.preview.apple.nights.label = { $quantity ->
    [one] notte composta dalle fasi del sonno
    [many] notti composte dalle fasi del sonno
   *[other] notti composte dalle fasi del sonno
}

journal.window.import.preview.apple.readings = { $quantity ->
    [one] { $count } misurazione
    [many] { $count } di misurazioni
   *[other] { $count } misurazioni
}

journal.window.import.preview.apple.readings.label = { $quantity ->
    [one] misurazione
    [many] misurazioni
   *[other] misurazioni
}

journal.window.import.preview.apple.workouts = { $quantity ->
    [one] { $count } allenamento
    [many] { $count } di allenamenti
   *[other] { $count } allenamenti
}

journal.window.import.preview.apple.workouts.label = { $quantity ->
    [one] allenamento
    [many] allenamenti
   *[other] allenamenti
}

journal.window.import.preview.archive.days = { $quantity ->
    [one] { $count } giorno
    [many] { $count } di giorni
   *[other] { $count } giorni
}

journal.window.import.preview.archive.left.out = { $quantity ->
    [one] { $count } lasciato fuori
    [many] { $count } lasciati fuori
   *[other] { $count } lasciati fuori
}

journal.window.import.preview.archive.recording.bytes = { $quantity ->
    [one] { $count } byte di registrazione
    [many] { $count } di byte di registrazione
   *[other] { $count } byte di registrazione
}

journal.window.import.preview.archive.saved = { $quantity ->
    [one] { $count } parte audio già salvata
    [many] { $count } di parti audio già salvate
   *[other] { $count } parti audio già salvate
}

journal.window.import.preview.archive.source.files = { $quantity ->
    [one] { $count } file di origine
    [many] { $count } di file di origine
   *[other] { $count } file di origine
}

journal.window.import.preview.date.range = dal { $first_date } al { $last_date }

journal.window.import.preview.skipped = { $quantity ->
    [one] { $count } saltato
    [many] { $count } saltati
   *[other] { $count } saltati
}

journal.window.import.preview.storage.available = servono circa { $needed } di spazio. ne hai { $free } disponibili

journal.window.import.preview.workouts.move.listed = { $quantity ->
    [one] { $count } allenamento già elencato nella vista delle attività si sposterebbe nella faccetta di questa importazione da { $sources }
    [many] { $count } di allenamenti già elencati nella vista delle attività si sposterebbero nella faccetta di questa importazione da { $sources }
   *[other] { $count } allenamenti già elencati nella vista delle attività si sposterebbero nella faccetta di questa importazione da { $sources }
}

journal.window.import.progress.archive.left.out = { $quantity ->
    [one] { $count } lasciato fuori
    [many] { $count } lasciati fuori
   *[other] { $count } lasciati fuori
}

journal.window.import.progress.archive.processed = { $quantity ->
    [one] { $count } elaborato
    [many] { $count } elaborati
   *[other] { $count } elaborati
}

journal.window.import.progress.archive.processing = { $quantity ->
    [one] { $count } in attesa di elaborazione
    [many] { $count } in attesa di elaborazione
   *[other] { $count } in attesa di elaborazione
}

journal.window.import.progress.archive.remaining = { $quantity ->
    [one] { $count } ancora da salvare
    [many] { $count } ancora da salvare
   *[other] { $count } ancora da salvare
}

journal.window.import.progress.archive.saved = { $quantity ->
    [one] { $count } parte audio salvata
    [many] { $count } di parti audio salvate
   *[other] { $count } parti audio salvate
}

journal.window.import.progress.body.days = giorno { $days_done } di { $days_total }

journal.window.import.progress.completed.pages = { $quantity ->
    [one] parzialmente estratto (1 pagina non disponibile)
    [many] parzialmente estratto ({ $count } di pagine non disponibili)
   *[other] parzialmente estratto ({ $count } pagine non disponibili)
}

journal.window.import.progress.completed.time = ha impiegato { $elapsed_time }

journal.window.import.progress.count.entities = { $quantity ->
    [one] { $count } entità
    [many] { $count } di entità
   *[other] { $count } entità
}

journal.window.import.progress.count.entities.found = { $quantity ->
    [one] { $count } entità trovata
    [many] { $count } di entità trovate
   *[other] { $count } entità trovate
}

journal.window.import.progress.count.entries = { $quantity ->
    [one] { $count } elemento
    [many] { $count } di elementi
   *[other] { $count } elementi
}

journal.window.import.progress.date.end = al { $last_date }

journal.window.import.progress.date.start = dal { $first_date }

journal.window.import.progress.items.ratio = { $total_quantity ->
    [one] { $processed }/{ $total } elemento
    [many] { $processed }/{ $total } di elementi
   *[other] { $processed }/{ $total } elementi
}

journal.window.import.progress.reading.source = lettura di { $source }…

journal.window.import.progress.repeat.document = importa un altro documento

journal.window.import.progress.repeat.image = importa un'altra immagine

journal.window.import.progress.stage.saving = Salvataggio…

journal.window.import.progress.thinking.held = { $quantity ->
    [one] { $count } trattenuto · { $health_link_start }rivedi nella pagina stato{ $health_link_end }
    [many] { $count } trattenuti · { $health_link_start }rivedi nella pagina stato{ $health_link_end }
   *[other] { $count } trattenuti · { $health_link_start }rivedi nella pagina stato{ $health_link_end }
}

journal.window.import.progress.thinking.ready =
    { $total_quantity ->
        [one] { $ready } su { $total } segmento disponibile nella ricerca
        [many] { $ready } su { $total } di segmenti disponibili nella ricerca
       *[other] { $ready } su { $total } segmenti disponibili nella ricerca
    }

journal.window.import.progress.thinking.unreadable = { $quantity ->
    [one] { $count } che non è stato possibile controllare
    [many] { $count } che non è stato possibile controllare
   *[other] { $count } che non è stato possibile controllare
}

journal.window.import.progress.thinking.waiting = { $quantity ->
    [one] { $count } in attesa
    [many] { $count } in attesa
   *[other] { $count } in attesa
}

journal.window.import.progress.time.elapsed = { $elapsed_time } trascorso

journal.window.import.progress.time.hours.minutes = { $hours } h { $minutes } min

journal.window.import.progress.time.minutes.seconds = { $minutes } min { $seconds } s

journal.window.import.progress.time.seconds = { $seconds } s

journal.window.import.progress.time.stage.total = { $stage_time } ({ $total_time } in totale)

journal.window.import.removal.date.imported = importato { $day }

journal.window.import.removal.items.body.day = dati del corpo di { $day }

journal.window.import.removal.items.body.span = dati del corpo da { $first_day } a { $last_day }

journal.window.import.removal.items.originals = { $quantity ->
    [one] il file originale che ha conservato
    [many] i file originali che ha conservato ({ $original_count })
   *[other] i file originali che ha conservato ({ $original_count })
}

journal.window.import.removal.items.segment.day = { $quantity ->
    [one] { $segment_count } segmento di { $day }
    [many] { $segment_count } di segmenti di { $day }
   *[other] { $segment_count } segmenti di { $day }
}

journal.window.import.removal.items.segment.span = { $quantity ->
    [one] { $segment_count } segmento da { $first_day } a { $last_day }
    [many] { $segment_count } di segmenti da { $first_day } a { $last_day }
   *[other] { $segment_count } segmenti da { $first_day } a { $last_day }
}

journal.window.import.removal.items.workout.day = { $quantity ->
    [one] { $workout_count } allenamento di { $day }
    [many] { $workout_count } di allenamenti di { $day }
   *[other] { $workout_count } allenamenti di { $day }
}

journal.window.import.removal.items.workout.span = { $quantity ->
    [one] { $workout_count } allenamento da { $first_day } a { $last_day }
    [many] { $workout_count } di allenamenti da { $first_day } a { $last_day }
   *[other] { $workout_count } allenamenti da { $first_day } a { $last_day }
}

journal.window.import.removal.receipt.erased.import = importazione cancellata dal tuo diario

journal.window.import.removal.receipt.erased.imports = { $quantity ->
    [one] { $import_count } importazione cancellata dal tuo diario
    [many] { $import_count } di importazioni cancellate dal tuo diario
   *[other] { $import_count } importazioni cancellate dal tuo diario
}

journal.window.import.removal.receipt.gone.more = { $quantity ->
    [one] { $no_longer_listed } in più non è più in elenco.
    [many] { $no_longer_listed } in più non sono più in elenco.
   *[other] { $no_longer_listed } in più non sono più in elenco.
}

journal.window.import.removal.receipt.import.erase.failed = non è stato possibile cancellare quell'importazione

journal.window.import.removal.receipt.import.recover.failed = non è stato possibile ripristinare quell'importazione

journal.window.import.removal.receipt.marked = { $quantity ->
    [one] non è stato possibile spostarne { $marked_count } ed è segnata qui sotto.
    [many] non è stato possibile spostarne { $marked_count } e sono segnate qui sotto.
   *[other] non è stato possibile spostarne { $marked_count } e sono segnate qui sotto.
}

journal.window.import.removal.receipt.moved.imports = { $quantity ->
    [one] { $import_count } importazione spostata nel cestino
    [many] { $import_count } di importazioni spostate nel cestino
   *[other] { $import_count } importazioni spostate nel cestino
}

journal.window.import.removal.receipt.none.erased.note = { $quantity ->
    [one] cercala sotto o nel cestino.
    [many] cercale sotto o nel cestino.
   *[other] cercale sotto o nel cestino.
}

journal.window.import.removal.receipt.none.gone = { $quantity ->
    [one] non è più in elenco qui.
    [many] non sono più in elenco qui.
   *[other] non sono più in elenco qui.
}

journal.window.import.removal.receipt.none.still = { $quantity ->
    [one] { $still_listed } è ancora nel tuo diario, segnata qui sotto.
    [many] { $still_listed } sono ancora nel tuo diario, segnate qui sotto.
   *[other] { $still_listed } sono ancora nel tuo diario, segnate qui sotto.
}

journal.window.import.removal.receipt.others.gone = { $quantity ->
    [one] l'altra non è più in elenco qui.
    [many] le altre non sono più in elenco qui.
   *[other] le altre non sono più in elenco qui.
}

journal.window.import.removal.receipt.part.erased.note = { $quantity ->
    [one] l'altra non è stata cancellata. cercala sotto o nel cestino.
    [many] le altre non sono state cancellate. cercale sotto o nel cestino.
   *[other] le altre non sono state cancellate. cercale sotto o nel cestino.
}

journal.window.import.removal.receipt.part.recovered.note = { $quantity ->
    [one] l'altra è ancora nel cestino. puoi riprovare da lì.
    [many] le altre sono ancora nel cestino. puoi riprovare da lì.
   *[other] le altre sono ancora nel cestino. puoi riprovare da lì.
}

journal.window.import.removal.receipt.partial.erase = { $quantity ->
    [one] { $completed_quantity ->
        [one] { $completed_count } su { $import_count } cancellata
        [many] { $completed_count } su { $import_count } cancellate
       *[other] { $completed_count } su { $import_count } cancellate
    }
    [many] { $completed_quantity ->
        [one] { $completed_count } su { $import_count } cancellata
        [many] { $completed_count } su { $import_count } cancellate
       *[other] { $completed_count } su { $import_count } cancellate
    }
   *[other] { $completed_quantity ->
        [one] { $completed_count } su { $import_count } cancellata
        [many] { $completed_count } su { $import_count } cancellate
       *[other] { $completed_count } su { $import_count } cancellate
    }
}

journal.window.import.removal.receipt.partial.move = { $quantity ->
    [one] { $completed_quantity ->
        [one] { $completed_count } su { $import_count } spostata nel cestino
        [many] { $completed_count } su { $import_count } spostate nel cestino
       *[other] { $completed_count } su { $import_count } spostate nel cestino
    }
    [many] { $completed_quantity ->
        [one] { $completed_count } su { $import_count } spostata nel cestino
        [many] { $completed_count } su { $import_count } spostate nel cestino
       *[other] { $completed_count } su { $import_count } spostate nel cestino
    }
   *[other] { $completed_quantity ->
        [one] { $completed_count } su { $import_count } spostata nel cestino
        [many] { $completed_count } su { $import_count } spostate nel cestino
       *[other] { $completed_count } su { $import_count } spostate nel cestino
    }
}

journal.window.import.removal.receipt.partial.recover = { $quantity ->
    [one] { $completed_quantity ->
        [one] { $completed_count } su { $import_count } ripristinata
        [many] { $completed_count } su { $import_count } ripristinate
       *[other] { $completed_count } su { $import_count } ripristinate
    }
    [many] { $completed_quantity ->
        [one] { $completed_count } su { $import_count } ripristinata
        [many] { $completed_count } su { $import_count } ripristinate
       *[other] { $completed_count } su { $import_count } ripristinate
    }
   *[other] { $completed_quantity ->
        [one] { $completed_count } su { $import_count } ripristinata
        [many] { $completed_count } su { $import_count } ripristinate
       *[other] { $completed_count } su { $import_count } ripristinate
    }
}

journal.window.import.removal.receipt.recovered.import = importazione ripristinata

journal.window.import.removal.receipt.recovered.imports = { $quantity ->
    [one] { $import_count } importazione ripristinata
    [many] { $import_count } di importazioni ripristinate
   *[other] { $import_count } importazioni ripristinate
}

journal.window.import.removal.receipt.still = { $quantity ->
    [one] non è stato possibile spostare { $still_listed }, che è ancora nel tuo diario, segnata qui sotto.
    [many] non è stato possibile spostare { $still_listed }, che sono ancora nel tuo diario, segnate qui sotto.
   *[other] non è stato possibile spostare { $still_listed }, che sono ancora nel tuo diario, segnate qui sotto.
}

journal.window.import.removal.shared.erase = { $quantity ->
    [one] una parte di ciò che ha importato, relativa a 1 giorno, resta e non viene cancellata, perché un'importazione precedente nel tuo diario lo ha importato per prima. va con quell'importazione.
    [many] una parte di ciò che ha importato, relativa a { $shared_days } di giorni, resta e non viene cancellata, perché un'importazione precedente nel tuo diario lo ha importato per prima. va con quell'importazione.
   *[other] una parte di ciò che ha importato, relativa a { $shared_days } giorni, resta e non viene cancellata, perché un'importazione precedente nel tuo diario lo ha importato per prima. va con quell'importazione.
}

journal.window.import.removal.shared.move = { $quantity ->
    [one] una parte di ciò che ha importato, relativa a 1 giorno, resta, perché un'importazione precedente nel tuo diario lo ha importato per prima. va con quell'importazione.
    [many] una parte di ciò che ha importato, relativa a { $shared_days } di giorni, resta, perché un'importazione precedente nel tuo diario lo ha importato per prima. va con quell'importazione.
   *[other] una parte di ciò che ha importato, relativa a { $shared_days } giorni, resta, perché un'importazione precedente nel tuo diario lo ha importato per prima. va con quell'importazione.
}

journal.window.import.removal.waiting.many.imports = { $quantity ->
    [one] il segmento che viene da esse e che era già stato spostato singolarmente nel cestino viene cancellato con esse.
    [many] i segmenti ({ $waiting_segments }) che vengono da esse e che erano già stati spostati singolarmente nel cestino vengono cancellati con esse.
   *[other] i segmenti ({ $waiting_segments }) che vengono da esse e che erano già stati spostati singolarmente nel cestino vengono cancellati con esse.
}

journal.window.import.removal.waiting.one.import = { $quantity ->
    [one] il segmento che viene da essa e che era già stato spostato singolarmente nel cestino viene cancellato con essa.
    [many] i segmenti ({ $waiting_segments }) che vengono da essa e che erano già stati spostati singolarmente nel cestino vengono cancellati con essa.
   *[other] i segmenti ({ $waiting_segments }) che vengono da essa e che erano già stati spostati singolarmente nel cestino vengono cancellati con essa.
}

journal.window.import.response.apple.insufficient.space = servono circa{ $slot1 }{ $need }{ $slot2 }liberi e il disco ha{ $slot3 }{ $free }{ $slot4 }liberi, come riporta il sistema. libera circa{ $slot5 }{ $difference }, poi avvia l'importazione.

journal.window.import.response.error.a.required.field.is.missing = manca un campo obbligatorio.

journal.window.import.response.error.add.already.there = le foto di quello { $slot1 } sono già state aggiunte.

journal.window.import.response.error.add.encrypted.chats = quello { $slot1 } è il download separato delle tue chat crittografate, che non si possono ancora importare.

journal.window.import.response.error.add.holds.records = quello { $slot1 } contiene post, chat o altre attività, quindi deve essere importato a parte. se contiene foto associate a questa importazione, non è possibile aggiungerle.

journal.window.import.response.error.add.no.space = sul computer su cui gira il tuo diario non c'è abbastanza spazio per aggiungere quello { $slot1 }. libera spazio, poi aggiungilo di nuovo.

journal.window.import.response.error.add.none.wanted = nessuna delle foto di quello { $slot1 } corrisponde ai post e alle chat che hai scelto di importare.

journal.window.import.response.error.add.not.waiting = quello { $slot1 } non è stato aggiunto, perché questa importazione è stata avviata, scartata o modificata altrove. torna alle tue importazioni per vedere la situazione attuale.

journal.window.import.response.error.add.several.folders = quello { $slot1 } contiene più di un download, quindi non è stato aggiunto nulla. aggiungi ogni { $slot1 } così come te lo ha dato { $slot2 }.

journal.window.import.response.error.add.too.large = con quello { $slot1 } questa importazione sarebbe troppo grande. scegli qui un periodo più breve e aggiungi di nuovo quello { $slot1 }, oppure avvia l'importazione con quello che c'è già.

journal.window.import.response.error.add.unreadable = non è stato possibile leggere quello { $slot1 } o le foto necessarie al suo interno. scaricalo di nuovo, poi aggiungilo qui.

journal.window.import.response.error.could.not.read.progress = non è stato possibile leggere l'avanzamento dell'importazione

journal.window.import.response.error.one.of.those.values.couldn.t = non è stato possibile usare uno di quei valori.

journal.window.import.response.error.something.changed.so.choose.the.source = qualcosa è cambiato, quindi scegli di nuovo la fonte.

journal.window.import.response.error.that.action.isn.t.available.in = quell'azione non è disponibile nello stato attuale.

journal.window.import.response.error.that.archive.couldn.t.be.previewed = non è stato possibile mostrare l'anteprima dell'archivio.

journal.window.import.response.error.that.delete.couldn.t.be.read = impossibile leggere la richiesta di eliminazione. non è stato eliminato niente.

journal.window.import.response.error.that.file.is.too.large.to = quel file è troppo grande per importarlo.

journal.window.import.response.error.that.file.isn.t.available = quel file non è disponibile.

journal.window.import.response.error.that.import.couldn.t.be.moved = non è stato possibile spostare quell'importazione, quindi niente è stato eliminato.

journal.window.import.response.error.that.import.couldn.t.be.started = non è stato possibile avviare quell'importazione perché esiste già.

journal.window.import.response.error.that.import.isn.t.in.your = quell'importazione non è nel tuo diario.

journal.window.import.response.error.that.import.metadata.couldn.t.be = non è stato possibile aggiornare i metadati di quell'importazione.

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = non è stato possibile leggere i metadati di quell'importazione.

journal.window.import.response.error.that.imported.content.couldn.t.be = non è stato possibile leggere quel contenuto importato.

journal.window.import.response.error.the.import.could.not.be.prepared = non è stato possibile preparare l'importazione.

journal.window.import.response.error.there.are.no.files.to.bring = non ci sono file da importare.

journal.window.import.response.error.there.is.nothing.new.in.this = non c'è niente di nuovo in questa fonte da importare.

journal.window.import.response.error.there.s.nothing.to.browse.for = non c'è niente da sfogliare per questa importazione.

journal.window.import.response.error.this.export.is.over.gb.in = questa esportazione supera i 2 { $slot1 }. in { $slot2 }, esportala di nuovo in parti più piccole.

journal.window.import.response.error.this.import.can.t.be.deleted = questa importazione non si può eliminare qui.

journal.window.import.response.error.this.import.has.already.started = questa importazione è già avviata.

journal.window.import.response.error.this.import.or.its.source.wasn = questa importazione o la sua fonte non è stata trovata, quindi scegli di nuovo la fonte.

journal.window.import.response.error.this.import.s.source.or.date = la fonte o la data di questa importazione non è valida.

journal.window.import.response.error.this.journal.couldn.t.be.exported = non è stato possibile esportare questo diario.

journal.window.import.response.error.this.looks.like.a.strava.download = questo sembra un download { $slot1 }, quindi il tuo diario non l'ha conservato. usa la scheda { $slot2 } così si leggono solo i tuoi allenamenti.

journal.window.import.response.error.your.journal.can.t.open.heic = il tuo diario non può aprire direttamente le foto { $slot1 } o { $slot2 }. aggiungila con l'app di solstone sul telefono o sul computer, o convertila prima in { $slot3 }.

journal.window.import.response.error.your.journal.couldn.t.finish.that = il tuo diario non ha potuto completare l'eliminazione. ricarica per controllare.

journal.window.import.response.error.your.journal.couldn.t.move.that = il tuo diario non ha potuto spostarla nel cestino, quindi non ha eliminato nulla.

journal.window.import.response.error.your.journal.s.background.service.isn = il servizio in background del tuo diario non è in esecuzione. avvialo, poi riprova.

journal.window.import.response.evernote.count.attachment = { $quantity ->
    [one] 1 allegato
    [many] { $count } di allegati
   *[other] { $count } allegati
}

journal.window.import.response.evernote.count.note = { $quantity ->
    [one] 1 nota
    [many] { $count } di note
   *[other] { $count } note
}

journal.window.import.response.evernote.empty = questa esportazione non ha note.

journal.window.import.response.evernote.ended.empty = questa esportazione è terminata in anticipo. sono arrivate 0 note.

journal.window.import.response.evernote.finish.already.in.journal = queste note sono già nel tuo diario.

journal.window.import.response.evernote.finish.attachments = { $quantity ->
    [one] 1 allegato è arrivato con esse.
    [many] { $count } di allegati sono arrivati con esse.
   *[other] { $count } allegati sono arrivati con esse.
}

journal.window.import.response.evernote.finish.attachments.single.note = { $quantity ->
    [one] 1 allegato è arrivato con essa.
    [many] { $count } di allegati sono arrivati con essa.
   *[other] { $count } allegati sono arrivati con essa.
}

journal.window.import.response.evernote.finish.brought.in = { $quantity ->
    [one] importata 1 nota.
    [many] importate { $count } di note.
   *[other] importate { $count } note.
}

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed = { $quantity ->
    [one] importate le modifiche a 1 nota già presente.
    [many] importate le modifiche a { $count } di note già presenti.
   *[other] importate le modifiche a { $count } note già presenti.
}

journal.window.import.response.evernote.finish.dated.after.today = { $quantity ->
    [one] 1 nota è datata dopo oggi ed è stata lasciata fuori.
    [many] { $count } di note sono datate dopo oggi e sono state lasciate fuori.
   *[other] { $count } note sono datate dopo oggi e sono state lasciate fuori.
}

journal.window.import.response.evernote.finish.ended.early = { $quantity ->
    [one] questa esportazione è terminata in anticipo. è arrivata 1 nota.
    [many] questa esportazione è terminata in anticipo. sono arrivate { $count } di note.
   *[other] questa esportazione è terminata in anticipo. sono arrivate { $count } note.
}

journal.window.import.response.evernote.finish.no.date = { $quantity ->
    [one] 1 nota non ha una data ed è stata lasciata fuori.
    [many] { $count } di note non hanno una data e sono state lasciate fuori.
   *[other] { $count } note non hanno una data e sono state lasciate fuori.
}

journal.window.import.response.evernote.notebook = le note che condividono questo nome restano insieme.

journal.window.import.response.evernote.preview.dated = { $notes }, dal { $first } al { $last }. { $attachments }.

journal.window.import.response.evernote.preview.encrypted = { $quantity ->
    [one] 1 nota ha una parte cifrata che verrà lasciata fuori.
    [many] { $count } di note hanno una parte cifrata che verrà lasciata fuori.
   *[other] { $count } note hanno una parte cifrata che verrà lasciata fuori.
}

journal.window.import.response.evernote.preview.undated = { $notes }. { $attachments }.

journal.window.import.response.evernote.type = questo file non è un'esportazione { $slot1 }.

journal.window.import.response.originals.read = non è stato possibile caricare questa scelta.

journal.window.import.response.originals.unknown.source = fonte di importazione sconosciuta

journal.window.import.response.originals.write = non è stato possibile salvare questa scelta. riprova.

journal.window.import.response.preview.apple.go.ahead = per salvare un'esportazione di { $slot1 } serve il tuo via libera, quindi non è stato importato nulla.{ $slot2 }{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = voci di { $slot1 }

journal.window.import.response.preview.archive.other.files = altri file dell'archivio compresso

journal.window.import.response.preview.embedded.body = le esportazioni { $slot1 } e i dati { $slot2 } vengono importati da un diario su un computer, quindi non è stato importato niente.

journal.window.import.response.preview.force.day = avviso: file del{ $slot1 }{ $fileday }, già importato con data{ $slot2 }{ $previous }. con { $slot3 } la data sarà{ $slot4 }{ $planned }. i segmenti esistenti non si spostano.{ $slot5 }

journal.window.import.response.removal.set.failed = il tuo diario non ha potuto spostarla nel cestino.

journal.window.import.response.removal.set.held = { $reason }.

journal.window.import.response.removal.set.not.allowed = questa importazione non si può eliminare qui.

journal.window.import.response.removal.set.unreadable = una parte di questa importazione è illeggibile, quindi non ne è stato eliminato nulla

journal.window.import.section.heading.confirm.import.details = conferma i dettagli dell'importazione

journal.window.import.section.heading.import.history = cronologia delle importazioni

journal.window.import.section.heading.quick.import = importazione rapida

journal.window.import.section.heading.sync.sources = fonti di sincronizzazione

journal.window.import.selection.additional = { $quantity ->
    [one] e { $additional_count } altra
    [many] e altre { $additional_count }
   *[other] e altre { $additional_count }
}

journal.window.import.selection.count = { $quantity ->
    [one] { $selected_count } selezionato
    [many] { $selected_count } selezionati
   *[other] { $selected_count } selezionati
}

journal.window.import.selection.file.name = seleziona { $file_name }

journal.window.import.source.apple.health.description = importa i tuoi dati su allenamenti, sonno e misurazioni da un'esportazione di { $slot1 }

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = carica export.zip dall'app Salute sul tuo iphone

journal.window.import.source.audio.archive.description = importa le registrazioni { $slot1 } con gli orari di registrazione originali

journal.window.import.source.audio.archive.name = archivio audio

journal.window.import.source.audio.archive.upload.prompt = incolla il percorso completo della cartella delle registrazioni

journal.window.import.source.chatgpt.description = importa la cronologia delle tue conversazioni da { $slot1 }

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = carica il file { $slot2 } della tua esportazione { $slot1 }

journal.window.import.source.claude.description = importa la cronologia delle tue conversazioni da { $slot1 }

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = carica il file { $slot2 } della tua esportazione { $slot1 }

journal.window.import.source.document.description = importa un documento { $slot1 }

journal.window.import.source.document.name = documento

journal.window.import.source.document.upload.prompt = carica un file { $slot1 }

journal.window.import.source.evernote.description = importa le note da un'esportazione { $slot1 }

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = carica un'esportazione { $slot1 }

journal.window.import.source.facebook.description = post, commenti, eventi e chat da un'esportazione di { $slot1 }

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = scegli il file { $slot2 } della tua esportazione di { $slot1 }

journal.window.import.source.gemini.description = importa la cronologia delle tue attività da Google { $slot1 }

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = carica il tuo file { $slot1 } { $slot2 }

journal.window.import.source.ics.description = importa eventi da { $slot1 }, { $slot2 } o { $slot3 }

journal.window.import.source.ics.name = calendario

journal.window.import.source.ics.upload.prompt = carica il tuo file { $slot1 } o l'esportazione { $slot2 }

journal.window.import.source.image.description = aggiungi una foto o uno screenshot e lascia che un modello descriva cosa contiene

journal.window.import.source.image.name = immagine

journal.window.import.source.image.upload.prompt = carica un'immagine ({ $slot1 }, { $slot2 }, { $slot3 }, { $slot4 })

journal.window.import.source.journal.archive.description = importa l'esportazione completa di un altro diario

journal.window.import.source.journal.archive.name = diario

journal.window.import.source.journal.archive.upload.prompt = carica il file { $slot1 } della tua esportazione del diario

journal.window.import.source.quick.description = incolla del testo o rilascia un file qualsiasi per l'importazione rapida

journal.window.import.source.quick.name = importazione rapida

journal.window.import.source.quick.upload.prompt = incolla del testo o trascina e rilascia un file

journal.window.import.source.recording.description = importa l'audio di riunioni o conversazioni

journal.window.import.source.recording.name = audio della riunione

journal.window.import.source.recording.upload.prompt = carica un file audio, video o immagine

journal.window.import.source.strava.description = importa i tuoi allenamenti da un download { $slot1 }

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = carica il download { $slot2 } di { $slot1 } o solo il file { $slot3 } che contiene

journal.window.import.stage.names.audio.segmenting.splitting.audio = divisione dell'audio in corso…

journal.window.import.stage.names.cleanup.finishing.up = completamento in corso…

journal.window.import.stage.names.detection.detecting.content.type = rilevamento del tipo di contenuto in corso…

journal.window.import.stage.names.entities.merging.entities = unione delle entità in corso…

journal.window.import.stage.names.execution.reading.the.import = lettura dell'importazione in corso…

journal.window.import.stage.names.facets.merging.facets = unione delle faccette in corso…

journal.window.import.stage.names.importing.reading.the.import = lettura dell'importazione in corso…

journal.window.import.stage.names.imports.copying.prior.imports = copia delle importazioni precedenti in corso…

journal.window.import.stage.names.indexing.building.search.index = creazione dell'indice di ricerca in corso…

journal.window.import.stage.names.initialization.preparing = preparazione in corso…

journal.window.import.stage.names.processing.processing.entries = elaborazione degli elementi in corso…

journal.window.import.stage.names.segmenting.preparing.segments = preparazione dei segmenti in corso…

journal.window.import.stage.names.segments.merging.segments = unione dei segmenti in corso…

journal.window.import.stage.names.transcribing.transcribing.audio = trascrizione dell'audio in corso…

journal.window.import.stage.names.transcription.transcribing.audio = trascrizione dell'audio in corso…

journal.window.import.stage.names.writing.writing.to.journal = scrittura nel diario in corso…

journal.window.import.status.completed = completato

journal.window.import.status.conflict.already.imported = hai già importato questo file. se ne hai eliminato una parte, recuperala dal cestino, oppure elimina l'intera importazione e importa di nuovo il file.

journal.window.import.status.conflict.already.started = questa importazione è già avviata. controlla l'avanzamento nelle tue importazioni.

journal.window.import.status.conflict.changed = questa importazione è cambiata. ricarica la pagina e riprova.

journal.window.import.status.error.failed = importazione non riuscita

journal.window.import.status.error.never.completed = Importazione mai completata

journal.window.import.status.error.unavailable = stato dell'importazione non disponibile

journal.window.import.status.error.unconfirmed = non è stato possibile confermare il completamento dell'importazione.

journal.window.import.status.error.with.stage = { $error } ({ $stage })

journal.window.import.status.failed = non riuscito

journal.window.import.status.pending = in attesa

journal.window.import.status.running = in esecuzione

journal.window.import.status.stage.execution = elaborazione del file

journal.window.import.status.stage.finalization = completamento

journal.window.import.status.stage.interrupted = interrotta

journal.window.import.status.stage.publication = salvataggio nel tuo diario

journal.window.import.status.stage.storage = controllo dello stato salvato

journal.window.import.status.stage.timeout = tempo scaduto

journal.window.import.status.status.unavailable = stato non disponibile

journal.window.import.status.stopped = fermato

journal.window.import.status.text.any.supported.file = qualsiasi file supportato

journal.window.import.status.text.failed = non riuscito

journal.window.import.status.text.paste.the.full.path.to.your = incolla il percorso completo della tua cartella

journal.window.import.status.text.please.provide.a.file.or.paste = Per favore, scegli un file o incolla del testo

journal.window.import.status.text.select.a.file.to.import = seleziona un file da importare

journal.window.import.status.text.the.date.is.required.before.starting = la data è obbligatoria prima di avviare l'importazione.

journal.window.import.status.text.unknown.error = errore sconosciuto

journal.window.import.status.text.validation.failed = Validazione non riuscita

journal.window.import.status.unconfirmed = non confermato

journal.window.import.strings.activities.activities = attività

journal.window.import.strings.artifact.paths.artifact.paths = percorsi degli artefatti

journal.window.import.strings.body.didnt.start.didn.t.start = non avviato

journal.window.import.strings.body.failed.not.brought.in = non importato

journal.window.import.strings.body.partly.saved.partly.saved = salvato in parte

journal.window.import.strings.body.stopped.stopped = fermato

journal.window.import.strings.check.status.check.status = controlla lo stato

journal.window.import.strings.checking.status.checking.status = controllo dello stato in corso…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = l'identità del titolare è diversa tra i diari

journal.window.import.strings.completed.at.completed.at = completato il

journal.window.import.strings.completed.completed = completato

journal.window.import.strings.created.files.created.files = file creati

journal.window.import.strings.date.range.date.range = intervallo di date

journal.window.import.strings.date.source.date.source = fonte della data

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = ora di importazione (nessuna data nella foto)

journal.window.import.strings.date.source.owner.chosen.by.you = scelta da te

journal.window.import.strings.date.source.photo.from.photo = dalla foto

journal.window.import.strings.decisions.decisions = decisioni

journal.window.import.strings.delete.import.delete.this.import = elimina questa importazione

journal.window.import.strings.detected.time.detected.time = ora rilevata

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = impossibile mostrare i dettagli dell'importazione

journal.window.import.strings.entities.entities = entità

journal.window.import.strings.entries.entries = elementi

journal.window.import.strings.error.error = errore

journal.window.import.strings.facets.facets = faccette

journal.window.import.strings.failed.at.failed.at = non riuscito il

journal.window.import.strings.failed.failed = non riuscito

journal.window.import.strings.failed.line.failed.while.processing = non riuscito durante l'elaborazione

journal.window.import.strings.failed.stage.failed.stage = fase non riuscita

journal.window.import.strings.file.file = file

journal.window.import.strings.file.size.file.size = dimensione del file

journal.window.import.strings.files.created.files.created = file creati

journal.window.import.strings.files.files = file

journal.window.import.strings.has.gaps.contains.gaps = contiene lacune

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = immagine salvata senza descrizione visiva

journal.window.import.strings.import.time.import.time = ora di importazione

journal.window.import.strings.imports.imports = importazioni

journal.window.import.strings.merge.highlights.merge.highlights = punti salienti dell'unione

journal.window.import.strings.merge.summary.merge.summary = riepilogo dell'unione

journal.window.import.strings.mime.type.mime.type = tipo MIME

journal.window.import.strings.not.started.not.started = non avviato

journal.window.import.strings.nothing.to.import.nothing.to.import = niente da importare

journal.window.import.strings.original.file.original.file = file originale

journal.window.import.strings.pending.pending = in attesa

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = nessuna data nella foto · collocata all'ora di importazione

journal.window.import.strings.preparing.preview.preparing.preview = preparazione dell'anteprima in corso…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = non è stato possibile preparare un'anteprima. riprova.

journal.window.import.strings.preview.import.preview.import = mostra l'anteprima dell'importazione

journal.window.import.strings.processing.facts.processing.facts = dettagli dell'elaborazione

journal.window.import.strings.processing.processing = elaborazione in corso…

journal.window.import.strings.profile.link.review.profile.settings = rivedi le impostazioni del profilo

journal.window.import.strings.raw.payload.raw.payload = payload grezzo

journal.window.import.strings.running.running = in esecuzione

journal.window.import.strings.saved.saved = salvato

journal.window.import.strings.segments.segments = segmenti

journal.window.import.strings.setting.setting = contesto

journal.window.import.strings.source.source = fonte

journal.window.import.strings.staged.entities.staged.entities = entità trattenute, non aggiunte

journal.window.import.strings.staging.staging = preparazione

journal.window.import.strings.start.import.start.import = avvia l'importazione

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = non è stato possibile confermare se l'importazione è avviata. controlla lo stato prima di fare altro.

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = il file è stato salvato, ma dalla cronologia non risulta se l'importazione è partita.

journal.window.import.strings.start.unknown.start.status.unknown = stato di avvio sconosciuto

journal.window.import.strings.starting.starting = avvio in corso…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = impossibile caricare lo stato dell'importazione. controlla di nuovo.

journal.window.import.strings.status.unavailable.import.status.unavailable = stato dell'importazione non disponibile

journal.window.import.strings.summary.errors.summary.errors = errori del riepilogo

journal.window.import.strings.target.day.target.day = giorno di destinazione

journal.window.import.strings.unavailable.pages.unavailable.pages = pagine non disponibili

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = non è stato possibile confermare il completamento dell'importazione.

journal.window.import.strings.unconfirmed.import.unconfirmed = importazione non confermata

journal.window.import.strings.untimed.transcript = non sono stati trovati orari dei turni in questo file, quindi è stato importato come un solo segmento all'ora di inizio dell'importazione, con ogni riga così com'è scritta. se le tue trascrizioni indicano gli orari in un formato che il diario non legge ancora, { $ask_start }chiedici di aggiungerlo{ $ask_end }.

journal.window.import.strings.upload.facts.upload.facts = dettagli del caricamento

journal.window.import.strings.uploaded.at.uploaded.at = caricato il

journal.window.import.strings.view.day.view.that.day = vedi quel giorno

journal.window.import.unit.record = voce

journal.window.import.unit.records = voci

journal.window.import.upload.accepted.formats = accetta { $formats }

journal.window.import.upload.duplicate.running = questa importazione è già in corso.

journal.window.import.upload.duplicate.running.named = questa importazione è già in corso come { $import_id }.

journal.window.import.upload.duplicate.saved = questo file era già stato preparato.

journal.window.import.upload.duplicate.saved.named = questo file era già stato preparato come { $import_id }.

journal.window.import.upload.saved.named = { $name }: salvato

journal.window.import.upload.saved.setup.unconfirmed = { $name }: salvato, ma non è stato possibile confermare la configurazione dell'importazione. controlla le tue importazioni prima di sceglierlo di nuovo.

journal.window.import.visible.text.a.short.note.about.what.this = una breve nota su cosa stai importando, per ritrovarlo più facilmente

journal.window.import.visible.text.checking.import = controllo dell'importazione in corso…

journal.window.import.visible.text.completed = completato

journal.window.import.visible.text.configure.and.start = opzioni

journal.window.import.visible.text.contains.gaps = contiene lacune

journal.window.import.visible.text.content = contenuto

journal.window.import.visible.text.couldn.t.check.status.reload.to = non è stato possibile controllare lo stato. ricarica per riprovare.

journal.window.import.visible.text.couldn.t.load.import.details = non è stato possibile caricare i dettagli dell'importazione.

journal.window.import.visible.text.couldn.t.load.more.imports = non è stato possibile caricare altre importazioni.

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = non è stato possibile caricare questa scelta. riapri l'importazione per riprovare.

journal.window.import.visible.text.couldn.t.save.this.choice.try = non è stato possibile salvare questa scelta. riprova.

journal.window.import.visible.text.date.range = intervallo di date:

journal.window.import.visible.text.drop.a.file.here.or.choose = rilascia un file qui o scegline uno

journal.window.import.visible.text.duration = durata:

journal.window.import.visible.text.entities.seeded = entità create:

journal.window.import.visible.text.entries.written = elementi scritti:

journal.window.import.visible.text.error = errore:

journal.window.import.visible.text.error.loading.content = errore nel caricamento del contenuto

journal.window.import.visible.text.error.loading.content.variant2 = Errore nel caricamento del contenuto

journal.window.import.visible.text.folder.saved.but.import.setup.could = cartella salvata, ma la configurazione dell'importazione non è confermata. controlla le tue importazioni prima di riselezionarla.

journal.window.import.visible.text.import.id = id dell'importazione:

journal.window.import.visible.text.leave.this.empty.to.use.recording = lascia vuoto il campo per usare i nomi dei file delle registrazioni. il manifest e le registrazioni devono trovarsi nella cartella selezionata. il manifest può indicare orari propri.

journal.window.import.visible.text.loading = caricamento in corso…

journal.window.import.visible.text.loading.content = caricamento del contenuto in corso…

journal.window.import.visible.text.loading.imports = caricamento delle importazioni in corso…

journal.window.import.visible.text.no.content.available = Nessun contenuto disponibile

journal.window.import.visible.text.no.creation.date.was.found.in = non è stata trovata una data di creazione in questo file. scegli la sua data, o tieni la data di caricamento.

journal.window.import.visible.text.no.items.found = nessun elemento trovato

journal.window.import.visible.text.optional = (opzionale)

journal.window.import.visible.text.original.saved.description.unavailable = originale salvato (descrizione non disponibile)

journal.window.import.visible.text.overview = panoramica

journal.window.import.visible.text.overview.unavailable = panoramica non disponibile

journal.window.import.visible.text.paste.text.or.drop.a.file = incolla del testo o rilascia un file. confermerai la data prima dell'importazione.

journal.window.import.visible.text.preparing.preview = preparazione dell'anteprima in corso…

journal.window.import.visible.text.preview.import = mostra l'anteprima dell'importazione

journal.window.import.visible.text.preview.then.merge.your.archive = mostra l'anteprima, poi unisci il tuo archivio compresso

journal.window.import.visible.text.preview.your.recordings = mostra l'anteprima delle tue registrazioni

journal.window.import.visible.text.progress = avanzamento

journal.window.import.visible.text.ready.to.sync.recordings.into.your = le registrazioni sono pronte per la sincronizzazione con il tuo diario.

journal.window.import.visible.text.saving.folder.this.can.take.a = salvataggio della cartella in corso… può volerci un po' per una cartella grande.

journal.window.import.visible.text.select.this.tab.to.browse.imported = seleziona questa scheda per sfogliare il contenuto importato

journal.window.import.visible.text.stalled = in stallo

journal.window.import.visible.text.stalled.no.updates.in.minutes = in stallo: nessun aggiornamento da 10 minuti.

journal.window.import.visible.text.start.import = avvia l'importazione

journal.window.import.visible.text.starting = avvio in corso

journal.window.import.visible.text.status.unavailable = stato non disponibile

journal.window.import.visible.text.still.working = ancora in corso…

journal.window.import.visible.text.the.zip.includes.your.settings.and = il file ZIP include le tue impostazioni e le tue credenziali. restano fuori log di elaborazione, indici e cache ricostruibili, blocchi e file temporanei. l'unione mantiene impostazioni e connessioni del diario di destinazione.

journal.window.import.visible.text.this.import.could.not.be.confirmed = importazione non confermata. controlla le tue importazioni prima di selezionarla di nuovo.

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = non è stato possibile confermare il completamento dell'importazione.

journal.window.import.visible.text.this.pdf.uses.its.own.dates = questo { $slot1 } usa le sue date. puoi scegliere una data per questo file.

journal.window.import.visible.text.turn.this.on.if.you.want = vale per questa importazione e per quelle future dello stesso tipo. se disattivi l'opzione, le copie caricate vengono rimosse dal tuo diario dopo la lettura. le importazioni precedenti restano come sono.

journal.window.import.visible.text.unconfirmed = non confermato

journal.window.import.visible.text.unknown.import.source = fonte di importazione sconosciuta

journal.window.import.visible.text.upload.your.file = carica il tuo file

journal.window.import.visible.text.uploading.your.file.keep.this.page = caricamento del tuo file… tieni aperta questa pagina fino alla fine del caricamento.

journal.window.import.visible.text.validate = valida

journal.window.import.visible.text.validating = validazione in corso

journal.window.import.window.explanation.could.not.preview.this.import = impossibile mostrare l'anteprima di questa importazione

journal.window.import.window.explanation.failed.to.save.import = Non è stato possibile salvare l'importazione

journal.window.import.window.explanation.failed.to.save.import.settings = Non è stato possibile salvare le impostazioni d'importazione

journal.window.import.window.explanation.failed.to.start.import = Non è stato possibile avviare l'importazione

journal.window.import.window.explanation.malformed.import.history.response = Risposta malformata della cronologia di importazione

journal.window.import.window.explanation.stalled.no.updates.in.minutes = in stallo: nessun aggiornamento da 10 minuti

journal.window.import.window.explanation.thinking.progress.is.unavailable = avanzamento del ragionamento non disponibile

journal.window.ingest.notice.app.newer = l'app di solstone su quel dispositivo è più recente del tuo diario. aggiorna il tuo diario.

journal.window.ingest.notice.app.older = l'app di solstone su quel dispositivo è troppo vecchia per il tuo diario. aggiornala su quel dispositivo.

journal.window.ingest.notice.cleared.named = il tuo diario accetta di nuovo i caricamenti da { $device_name }

journal.window.ingest.notice.cleared.unnamed = il tuo diario accetta di nuovo i caricamenti da uno dei tuoi dispositivi

journal.window.ingest.notice.raised.named = il tuo diario respinge i caricamenti da { $device_name }

journal.window.ingest.notice.raised.unnamed = il tuo diario respinge i caricamenti da uno dei tuoi dispositivi

journal.window.ingest.notice.tmux.newer = solstone per tmux su quel dispositivo è più recente del tuo diario. aggiorna il tuo diario.

journal.window.ingest.notice.tmux.older = solstone per tmux su quel dispositivo è troppo vecchio per il tuo diario. aggiorna solstone per tmux.

journal.window.link.absent = non è nel tuo diario.

journal.window.link.back = ← indietro

journal.window.link.heading = questa fonte non si può aprire

journal.window.link.invalid = il tuo diario non segue questo link.

journal.window.link.open.journal = apri il tuo diario

journal.window.link.read.error = il tuo diario non ha potuto controllare questa fonte.

journal.window.link.try.again = riprova

journal.window.link.unsupported = il tuo diario non può mostrare questo tipo di fonte.

journal.window.link.wrong.journal.detail = potrebbe essere per un altro diario, o il link potrebbe essere cambiato.

journal.window.link.wrong.journal.heading = questo link non si può aprire qui.

journal.window.stored.body.summary.activities.no.facet = { $quantity ->
    [one] 1 allenamento, una notte di sonno o una sessione di consapevolezza non compare nella vista delle attività, perché quella parte del tuo diario non ha nessuna faccetta.
    [many] { $count } degli allenamenti, delle notti di sonno e delle sessioni di consapevolezza non compaiono nella vista delle attività, perché quelle parti del tuo diario non hanno nessuna faccetta.
   *[other] { $count } degli allenamenti, delle notti di sonno e delle sessioni di consapevolezza non compaiono nella vista delle attività, perché quelle parti del tuo diario non hanno nessuna faccetta.
}

journal.window.stored.body.summary.activities.refreshed = { $quantity ->
    [one] 1 allenamento, una notte di sonno o una sessione di consapevolezza ha cambiato gli orari o il tipo in questa importazione, e ora mostra quelli nuovi.
    [many] { $count } di allenamenti, notti di sonno e sessioni di consapevolezza hanno cambiato gli orari o il tipo in questa importazione, e ora mostrano quelli nuovi.
   *[other] { $count } degli allenamenti, delle notti di sonno e delle sessioni di consapevolezza hanno cambiato gli orari o il tipo in questa importazione, e ora mostrano quelli nuovi.
}

journal.window.stored.body.summary.activities.refused = Non è stato possibile mostrare alcuni allenamenti, notti di sonno o sessioni di consapevolezza sotto { $facets }. La prossima importazione riprova.

journal.window.stored.body.summary.activities.shown = { $quantity ->
    [one] 1 allenamento, una notte di sonno o una sessione di consapevolezza ora compare nel suo giorno.
    [many] { $count } di allenamenti, notti di sonno e sessioni di consapevolezza ora compaiono nei loro giorni.
   *[other] { $count } degli allenamenti, delle notti di sonno e delle sessioni di consapevolezza ora compaiono nei loro giorni.
}

journal.window.stored.body.summary.counts.base = scritto in { $written }, senza modifiche: { $unchanged }, illeggibili e lasciati intatti: { $unreadable }.

journal.window.stored.body.summary.counts.stayed = scritto in { $written }, senza modifiche: { $unchanged }, rimasti eliminati: { $stayed_deleted }, illeggibili e lasciati intatti: { $unreadable }.

journal.window.stored.body.summary.deferred = { $quantity ->
    [one] { $source } ha spostato 1 elemento facendogli cambiare giorno a cavallo della mezzanotte. il tuo diario conserva l'orario salvato in origine.
    [many] { $source } ha spostato { $count } di elementi facendogli cambiare giorno a cavallo della mezzanotte. il tuo diario conserva gli orari salvati in origine.
   *[other] { $source } ha spostato { $count } elementi facendogli cambiare giorno a cavallo della mezzanotte. il tuo diario conserva gli orari salvati in origine.
}

journal.window.stored.body.summary.earlier.waiting = { $quantity ->
    [one] non è stato ancora possibile aggiornare 1 allenamento Strava precedente, quindi può comparire due volte accanto a ciò che questa importazione ha aggiunto, finché non viene aggiornato.
    [many] non è stato ancora possibile aggiornare { $count } di allenamenti Strava precedenti, quindi possono comparire due volte accanto a ciò che questa importazione ha aggiunto, finché non vengono aggiornati.
   *[other] non è stato ancora possibile aggiornare { $count } allenamenti Strava precedenti, quindi possono comparire due volte accanto a ciò che questa importazione ha aggiunto, finché non vengono aggiornati.
}

journal.window.stored.body.summary.entries.stayed.deleted = { $quantity ->
    [one] 1 elemento non è stato aggiunto, perché hai eliminato la parte del diario a cui appartiene.
    [many] { $count } di elementi non sono stati aggiunti, perché hai eliminato la parte del diario a cui appartengono.
   *[other] { $count } elementi non sono stati aggiunti, perché hai eliminato la parte del diario a cui appartengono.
}

journal.window.stored.body.summary.facet.chosen = i nuovi elementi sono archiviati sotto la faccetta { $facet }.

journal.window.stored.body.summary.facet.none = per questa importazione non è stata scelta una faccetta. solo gli agenti con accesso a tutto il tuo diario possono leggere gli elementi senza faccetta. gli agenti con accesso limitato a determinate faccette non possono leggerli.

journal.window.stored.body.summary.facets.another = un'altra faccetta

journal.window.stored.body.summary.facets.earlier.only = un'archiviazione precedente

journal.window.stored.body.summary.facets.many = le tue faccette { $rest } e { $last }

journal.window.stored.body.summary.facets.one = la tua faccetta { $facet }

journal.window.stored.body.summary.facets.with.earlier = { $named } e un'archiviazione precedente

journal.window.stored.body.summary.heading = # importazione { $source }

journal.window.stored.body.summary.held.back.reading = { $quantity ->
    [one] 1 misurazione non è stata aggiunta, perché non è stato possibile leggere la parte del diario a cui appartiene.
    [many] { $count } di misurazioni non sono state aggiunte, perché non è stato possibile leggere la parte del diario a cui appartengono.
   *[other] { $count } misurazioni non sono state aggiunte, perché non è stato possibile leggere la parte del diario a cui appartengono.
}

journal.window.stored.body.summary.hole.converging = - { $endpoint }, { $place }: cambiato in Oura da allora, e il diario non ha finito di spostarlo al suo nuovo orario; un'importazione che richiede di nuovo questo giorno lo finisce

journal.window.stored.body.summary.hole.deferred = - { $endpoint }, { $place }: Oura lo ha spostato dall'altra parte della mezzanotte; il tuo diario conserva l'orario che ha salvato la prima volta

journal.window.stored.body.summary.hole.held.back = - { $endpoint }, { $place }: non ancora aggiunto: può essere già in una parte del diario che non è stato possibile leggere; un'importazione che richiede di nuovo questo giorno riprova

journal.window.stored.body.summary.hole.moved.far = - { $endpoint }, { $place }: Oura lo ha spostato di più di un giorno; il tuo diario lo conserva dove è stato salvato la prima volta

journal.window.stored.body.summary.hole.record.refused = - { $endpoint }, { $place }: non è stato possibile mostrarlo nel suo giorno; un'importazione che richiede di nuovo questo giorno riprova

journal.window.stored.body.summary.hole.unreadable = - { $endpoint }, { $place }: non è stato possibile leggere la parte del diario in cui va; un'importazione che richiede di nuovo questo giorno riprova

journal.window.stored.body.summary.joined.hidden = { $quantity ->
    [one] 1 voce si è unita a un allenamento che avevi nascosto, quindi anche la voce risulta nascosta.
    [many] { $count } di voci si sono unite a un allenamento che avevi nascosto, quindi anche queste voci risultano nascoste.
   *[other] { $count } voci si sono unite a un allenamento che avevi nascosto, quindi anche queste voci risultano nascoste.
}

journal.window.stored.body.summary.kept.facet = { $quantity ->
    [one] 1 parte del tuo diario porta già una faccetta da un'importazione precedente, quindi ciò che questa importazione ha aggiunto è leggibile anche sotto quella faccetta.
    [many] { $count } di parti del tuo diario portano già una faccetta da un'importazione precedente, quindi ciò che questa importazione ha aggiunto è leggibile anche sotto quella faccetta.
   *[other] { $count } parti del tuo diario portano già una faccetta da un'importazione precedente, quindi ciò che questa importazione ha aggiunto è leggibile anche sotto quella faccetta.
}

journal.window.stored.body.summary.kept.unfiled = alcuni elementi precedenti sono rimasti senza una faccetta. solo un agente che può leggere tutto il tuo diario può leggerli.

journal.window.stored.body.summary.listed.moved = { $quantity ->
    [one] 1 voce già in elenco nella vista delle attività si è spostata nella faccetta di questa importazione, lasciando { $facets }.
    [many] { $count } di voci già in elenco nella vista delle attività si sono spostate nella faccetta di questa importazione, lasciando { $facets }.
   *[other] { $count } voci già in elenco nella vista delle attività si sono spostate nella faccetta di questa importazione, lasciando { $facets }.
}

journal.window.stored.body.summary.listed.over.none.none.shown = { $quantity ->
    [one] niente di già in elenco si è spostato: 1 voce avrebbe cambiato posto, e non te ne è stata mostrata nessuna.
    [many] niente di già in elenco si è spostato: { $count } di voci avrebbero cambiato posto, e non te ne è stata mostrata nessuna.
   *[other] niente di già in elenco si è spostato: { $count } voci avrebbero cambiato posto, e non te ne è stata mostrata nessuna.
}

journal.window.stored.body.summary.listed.over.none.shown = { $quantity ->
    [one] niente di già in elenco si è spostato: 1 voce avrebbe cambiato posto, e ti è stato detto { $shown }.
    [many] niente di già in elenco si è spostato: { $count } di voci avrebbero cambiato posto, e ti è stato detto { $shown }.
   *[other] niente di già in elenco si è spostato: { $count } voci avrebbero cambiato posto, e ti è stato detto { $shown }.
}

journal.window.stored.body.summary.listed.over.some.none.shown = { $quantity ->
    [one] il resto di ciò che è già in elenco è rimasto dov'era: in tutto si sarebbe spostata una voce, e non te ne è stata mostrata nessuna.
    [many] il resto di ciò che è già in elenco è rimasto dov'era: in tutto si sarebbero spostate { $count } di voci, e non te ne è stata mostrata nessuna.
   *[other] il resto di ciò che è già in elenco è rimasto dov'era: in tutto si sarebbero spostate { $count } voci, e non te ne è stata mostrata nessuna.
}

journal.window.stored.body.summary.listed.over.some.shown = { $quantity ->
    [one] il resto di ciò che è già in elenco è rimasto dov'era: in tutto si sarebbe spostata una voce, e ti è stato detto { $shown }.
    [many] il resto di ciò che è già in elenco è rimasto dov'era: in tutto si sarebbero spostate { $count } di voci, e ti è stato detto { $shown }.
   *[other] il resto di ciò che è già in elenco è rimasto dov'era: in tutto si sarebbero spostate { $count } voci, e ti è stato detto { $shown }.
}

journal.window.stored.body.summary.metric.daily.activity = attività giornaliera

journal.window.stored.body.summary.metric.daily.cardiovascular.age = età cardiovascolare

journal.window.stored.body.summary.metric.daily.readiness = prontezza

journal.window.stored.body.summary.metric.daily.resilience = resilienza

journal.window.stored.body.summary.metric.daily.sleep = punteggi del sonno

journal.window.stored.body.summary.metric.daily.spo2 = ossigeno nel sangue

journal.window.stored.body.summary.metric.daily.stress = stress

journal.window.stored.body.summary.metric.heartrate = frequenza cardiaca

journal.window.stored.body.summary.metric.rest.mode.period = periodi di riposo

journal.window.stored.body.summary.metric.ring.configuration = dettagli dell'anello

journal.window.stored.body.summary.metric.session = sessioni

journal.window.stored.body.summary.metric.sleep.time = orari consigliati per andare a letto

journal.window.stored.body.summary.metric.tags = tag

journal.window.stored.body.summary.metric.vo2.max = VO2 max

journal.window.stored.body.summary.metric.workout = allenamenti

journal.window.stored.body.summary.moved = { $quantity ->
    [one] { $source } da allora ha cambiato l'orario di 1 elemento; il diario ora lo mostra al nuovo orario.
    [many] { $source } da allora ha cambiato gli orari di { $count } di elementi; il diario ora li mostra ai nuovi orari.
   *[other] { $source } da allora ha cambiato gli orari di { $count } elementi; il diario ora li mostra ai nuovi orari.
}

journal.window.stored.body.summary.moved.far = { $quantity ->
    [one] { $source } ha spostato 1 elemento di più di un giorno; il tuo diario lo conserva dove è stato salvato la prima volta.
    [many] { $source } ha spostato { $count } di elementi di più di un giorno; il tuo diario li conserva dove sono stati salvati la prima volta.
   *[other] { $source } ha spostato { $count } elementi di più di un giorno; il tuo diario li conserva dove sono stati salvati la prima volta.
}

journal.window.stored.body.summary.oura.days.heartrate = il periodo dal { $from } al { $to }

journal.window.stored.body.summary.oura.days.other = i giorni di Oura dal { $from } al { $to }

journal.window.stored.body.summary.oura.empty = - { $endpoint }: vuoto: niente per { $days }

journal.window.stored.body.summary.oura.failed = - { $endpoint }: non riuscito: { $error }

journal.window.stored.body.summary.oura.failed.part.way = - { $endpoint }: non riuscito a metà: letto per intero fino al { $through }, poi { $error }

journal.window.stored.body.summary.oura.read.entries = { $quantity ->
    [one] - { $endpoint }: letto: 1 elemento per { $days }
    [many] - { $endpoint }: letti: { $count } di elementi per { $days }
   *[other] - { $endpoint }: letti: { $count } elementi per { $days }
}

journal.window.stored.body.summary.oura.read.heartrate = { $quantity ->
    [one] - { $endpoint }: letta: 1 misurazione per { $days }
    [many] - { $endpoint }: lette: { $count } di misurazioni per { $days }
   *[other] - { $endpoint }: lette: { $count } misurazioni per { $days }
}

journal.window.stored.body.summary.oura.refusal.documented = serve il permesso "{ $scope }"; per importare questi dati, connetti di nuovo Oura e consentilo

journal.window.stored.body.summary.oura.refusal.named = Oura dice che serve il permesso { $scopes }; per importare questi dati, connetti di nuovo Oura e consentilo

journal.window.stored.body.summary.oura.refusal.not.named = Oura non ha detto quale permesso serve

journal.window.stored.body.summary.oura.refusal.said = Oura ha detto: { $detail }

journal.window.stored.body.summary.oura.refused = - { $endpoint }: rifiutato: { $why }

journal.window.stored.body.summary.oura.refused.part.way = - { $endpoint }: rifiutato a metà: letto per intero fino al { $through }, poi { $why }

journal.window.stored.body.summary.oura.through.day = giorno di Oura { $day }

journal.window.stored.body.summary.overlapping.nights = { $count } notti di Oura in questa importazione si sovrappongono a un'altra. ognuna è conservata come l'ha data Oura, quindi se Oura ha archiviato una notte cambiata come nuova, si vedono entrambe.

journal.window.stored.body.summary.placed.zone = Giorni e orari assegnati in base a { $zone }.

journal.window.stored.body.summary.refiled = { $quantity ->
    [one] 1 parte del tuo diario conteneva già delle voci, e queste voci ora sono archiviate sotto questa faccetta invece di quella che avevano.
    [many] { $count } di parti del tuo diario contenevano già delle voci, e queste voci ora sono archiviate sotto questa faccetta invece di quella che avevano.
   *[other] { $count } parti del tuo diario contenevano già delle voci, e queste voci ora sono archiviate sotto questa faccetta invece di quella che avevano.
}

journal.window.stored.body.summary.replaced = Questa importazione è stata sostituita da una successiva prima che finisse.

journal.window.stored.body.summary.retained.revisions = { $quantity ->
    [one] 1 elemento aggiornato è rimasto sotto { $facets }, dove era già archiviato.
    [many] { $count } di elementi aggiornati sono rimasti sotto { $facets }, dove erano già archiviati.
   *[other] { $count } elementi aggiornati sono rimasti sotto { $facets }, dove erano già archiviati.
}

journal.window.stored.body.summary.section.couldnt.be.read = ## non è stato possibile leggere

journal.window.stored.body.summary.section.from.oura = ## Da Oura

journal.window.stored.body.summary.section.held.back = ## Trattenuti

journal.window.stored.body.summary.section.held.back.intro = Non ancora aggiunto: ognuno può essere già in una parte del diario che non è stato possibile leggere. La prossima importazione riprova.

journal.window.stored.body.summary.section.not.read = ## non letti

journal.window.stored.body.summary.section.not.saved.yet = ## non ancora salvati

journal.window.stored.body.summary.section.not.written.in.full = ## Non scritti per intero

journal.window.stored.body.summary.section.not.written.in.full.intro = Oura ha restituito questi dati, ma il diario non ha potuto salvarli tutti.

journal.window.stored.body.summary.section.read = ## letti

journal.window.stored.body.summary.split.rows = { $quantity ->
    [one] 1 nuovo elemento è stato salvato separatamente dagli elementi precedenti nello stesso intervallo di tempo, così ognuno conserva la propria faccetta.
    [many] { $count } di nuovi elementi sono stati salvati separatamente dagli elementi precedenti nello stesso intervallo di tempo, così ognuno conserva la propria faccetta.
   *[other] { $count } nuovi elementi sono stati salvati separatamente dagli elementi precedenti nello stesso intervallo di tempo, così ognuno conserva la propria faccetta.
}

journal.window.stored.body.summary.stage.end.before.start = finito prima di iniziare

journal.window.stored.body.summary.stage.row.too.large = troppo grande da conservare

journal.window.stored.body.summary.stage.span.too.long = copre un arco di tempo troppo lungo

journal.window.stored.body.summary.stage.time = nessun orario che il diario potesse leggere

journal.window.stored.body.summary.stage.type = nessun tipo che il diario potesse leggere

journal.window.stored.body.summary.strava.added.and.updated = { $quantity ->
    [one] { $added }, 1 allenamento cambiato dall'ultima importazione e aggiornato.
    [many] { $added }, { $updated } di allenamenti cambiati dall'ultima importazione e aggiornati.
   *[other] { $added }, { $updated } allenamenti cambiati dall'ultima importazione e aggiornati.
}

journal.window.stored.body.summary.strava.added.count = { $quantity ->
    [one] 1 allenamento aggiunto
    [many] { $count } di allenamenti aggiunti
   *[other] { $count } allenamenti aggiunti
}

journal.window.stored.body.summary.strava.added.none = nessun nuovo allenamento.

journal.window.stored.body.summary.strava.added.only = { $quantity ->
    [one] 1 allenamento aggiunto.
    [many] { $count } di allenamenti aggiunti.
   *[other] { $count } allenamenti aggiunti.
}

journal.window.stored.body.summary.strava.conversion.moves.open = { $quantity ->
    [one] non è ancora stato possibile finire di spostare 1 voce. il tuo diario riprova la prossima volta che si avvia, e dopo puoi modificarla.
    [many] non è ancora stato possibile finire di spostare { $count } di voci. il tuo diario riprova la prossima volta che si avvia, e dopo puoi modificarle.
   *[other] non è ancora stato possibile finire di spostare { $count } voci. il tuo diario riprova la prossima volta che si avvia, e dopo puoi modificarle.
}

journal.window.stored.body.summary.strava.conversion.no.workout = { $quantity ->
    [one] 1 voce precedente è stata lasciata invariata perché non è stato possibile confermare a quale allenamento appartenesse.
    [many] { $count } di voci precedenti sono state lasciate invariate perché non è stato possibile confermare a quali allenamenti appartenessero.
   *[other] { $count } voci precedenti sono state lasciate invariate perché non è stato possibile confermare a quali allenamenti appartenessero.
}

journal.window.stored.body.summary.strava.conversion.waiting = non è ancora stato possibile aggiornare alcuni allenamenti precedenti. il tuo diario riprova la prossima volta che si avvia.

journal.window.stored.body.summary.strava.facet.chosen = hai scelto la faccetta { $facet } per questa importazione.

journal.window.stored.body.summary.strava.facet.chosen.none = non hai scelto nessuna faccetta per questa importazione: un allenamento senza faccetta non è in elenco nella vista delle attività, non ne derivano persone o cose, e gli agenti limitati ad alcune faccette non lo vedono. la ricerca e la vista del corpo lo mostrano ancora.

journal.window.stored.body.summary.strava.facet.default = i nuovi allenamenti sono archiviati sotto la faccetta { $facet }, quella che hai scelto per le importazioni da Strava.

journal.window.stored.body.summary.strava.facet.unset = i nuovi allenamenti non hanno una faccetta, perché non ne è stata scelta una per questa importazione e non ne è impostata una per le importazioni da Strava, oppure quella impostata è silenziata o assente: un allenamento senza faccetta non è in elenco nella vista delle attività, non ne derivano persone o cose, e gli agenti limitati ad alcune faccette non lo vedono. la ricerca e la vista del corpo lo mostrano ancora.

journal.window.stored.body.summary.strava.filed = { $quantity ->
    [one] 1 allenamento è ora archiviato sotto { $facet }.
    [many] { $count } di allenamenti sono ora archiviati sotto { $facet }.
   *[other] { $count } allenamenti sono ora archiviati sotto { $facet }.
}

journal.window.stored.body.summary.strava.filed.one.moved = 1 allenamento è ora archiviato sotto { $facet }. si è spostato da un'altra faccetta.

journal.window.stored.body.summary.strava.filed.some.moved = { $quantity ->
    [one] 1 allenamento è ora archiviato sotto { $facet }. { $moved } di essi si sono spostati da un'altra faccetta.
    [many] { $count } di allenamenti sono ora archiviati sotto { $facet }. numero di allenamenti spostati da un'altra faccetta: { $moved }.
   *[other] { $count } allenamenti sono ora archiviati sotto { $facet }. numero di allenamenti spostati da un'altra faccetta: { $moved }.
}

journal.window.stored.body.summary.strava.kept.filed = { $quantity ->
    [one] 1 allenamento è rimasto sotto { $facet }, dove era già archiviato.
    [many] { $count } di allenamenti sono rimasti sotto { $facet }, dove erano già archiviati.
   *[other] { $count } allenamenti sono rimasti sotto { $facet }, dove erano già archiviati.
}

journal.window.stored.body.summary.strava.kept.sensed = { $quantity ->
    [one] 1 allenamento è stato lasciato dov'era, perché è già in elenco nella vista delle attività.
    [many] { $count } di allenamenti sono stati lasciati dov'erano, perché sono già in elenco nella vista delle attività.
   *[other] { $count } allenamenti sono stati lasciati dov'erano, perché sono già in elenco nella vista delle attività.
}

journal.window.stored.body.summary.strava.kept.unreadable = { $quantity ->
    [one] 1 allenamento è stato lasciato dov'era, perché il tuo diario non ha potuto leggere ciò che è in elenco nella vista delle attività nel suo giorno. una nuova importazione riproverà.
    [many] { $count } di allenamenti sono stati lasciati dov'erano, perché il tuo diario non ha potuto leggere ciò che è in elenco nella vista delle attività nel loro giorno. una nuova importazione riproverà.
   *[other] { $count } allenamenti sono stati lasciati dov'erano, perché il tuo diario non ha potuto leggere ciò che è in elenco nella vista delle attività nel loro giorno. una nuova importazione riproverà.
}

journal.window.stored.body.summary.strava.listed.moved = { $quantity ->
    [one] 1 allenamento si è spostato nella faccetta di questa importazione, lasciando { $facets }.
    [many] { $count } di allenamenti si sono spostati nella faccetta di questa importazione, lasciando { $facets }.
   *[other] { $count } allenamenti si sono spostati nella faccetta di questa importazione, lasciando { $facets }.
}

journal.window.stored.body.summary.strava.listed.over.none.shown = { $quantity ->
    [one] niente di già archiviato si è spostato: 1 allenamento lo avrebbe fatto, e non te ne è stato mostrato nessuno.
    [many] niente di già archiviato si è spostato: { $count } di allenamenti lo avrebbero fatto, e non te ne è stato mostrato nessuno.
   *[other] niente di già archiviato si è spostato: { $count } allenamenti lo avrebbero fatto, e non te ne è stato mostrato nessuno.
}

journal.window.stored.body.summary.strava.listed.over.shown = { $quantity ->
    [one] niente di già archiviato si è spostato: 1 allenamento lo avrebbe fatto, e ti è stato detto { $shown }.
    [many] niente di già archiviato si è spostato: { $count } di allenamenti lo avrebbero fatto, e ti è stato detto { $shown }.
   *[other] niente di già archiviato si è spostato: { $count } allenamenti lo avrebbero fatto, e ti è stato detto { $shown }.
}

journal.window.stored.body.summary.strava.names.cached = { $quantity ->
    [one] il testo di 1 allenamento è stato letto in un'importazione precedente.
    [many] i testi di { $count } di allenamenti sono stati letti in un'importazione precedente.
   *[other] i testi di { $count } allenamenti sono stati letti in un'importazione precedente.
}

journal.window.stored.body.summary.strava.names.created = { $quantity ->
    [one] 1 persona o cosa è stata aggiunta dai tuoi allenamenti.
    [many] { $count } di persone e cose sono state aggiunte dai tuoi allenamenti.
   *[other] { $count } persone e cose sono state aggiunte dai tuoi allenamenti.
}

journal.window.stored.body.summary.strava.names.elsewhere = { $quantity ->
    [one] le parole di 1 allenamento non sono state lette, perché un'altra importazione sta leggendo le parole degli allenamenti in questo momento. vengono lette quando importi di nuovo.
    [many] le parole di { $count } di allenamenti non sono state lette, perché un'altra importazione sta leggendo le parole degli allenamenti in questo momento. vengono lette quando importi di nuovo.
   *[other] le parole di { $count } allenamenti non sono state lette, perché un'altra importazione sta leggendo le parole degli allenamenti in questo momento. vengono lette quando importi di nuovo.
}

journal.window.stored.body.summary.strava.names.failed = { $quantity ->
    [one] non è stato possibile leggere 1 allenamento. il diario riproverà alla prossima importazione.
    [many] non è stato possibile leggere { $count } di allenamenti. il diario riproverà alla prossima importazione.
   *[other] non è stato possibile leggere { $count } allenamenti. il diario riproverà alla prossima importazione.
}

journal.window.stored.body.summary.strava.names.none.created = non sono state aggiunte persone o cose questa volta.

journal.window.stored.body.summary.strava.names.promotion.unavailable = non è stato possibile aggiungere persone o cose questa volta, perché non è stato possibile leggere le tue faccette. il diario riproverà alla prossima importazione.

journal.window.stored.body.summary.strava.names.read = { $quantity ->
    [one] il testo di 1 allenamento è stato letto per individuare le persone e l'attrezzatura citate.
    [many] il testo di { $count } di allenamenti è stato letto per individuare le persone e l'attrezzatura citate.
   *[other] il testo di { $count } allenamenti è stato letto per individuare le persone e l'attrezzatura citate.
}

journal.window.stored.body.summary.strava.names.set.aside = { $quantity ->
    [one] le parole di 1 allenamento non sono state lette, perché è archiviato sotto una faccetta silenziata o assente. vengono lette una volta che quella faccetta è di nuovo attiva, oppure un'importazione le archivia sotto un'altra faccetta.
    [many] le parole di { $count } di allenamenti non sono state lette, perché sono archiviati sotto una faccetta silenziata o assente. vengono lette una volta che quella faccetta è di nuovo attiva, oppure un'importazione le archivia sotto un'altra faccetta.
   *[other] le parole di { $count } allenamenti non sono state lette, perché sono archiviati sotto una faccetta silenziata o assente. vengono lette una volta che quella faccetta è di nuovo attiva, oppure un'importazione le archivia sotto un'altra faccetta.
}

journal.window.stored.body.summary.strava.names.store.unavailable = il tuo diario non ha potuto aprire o salvare quanto aveva annotato dai tuoi allenamenti. per questo, alcune persone o attrezzature non sono state lette o aggiunte. il diario riproverà alla prossima importazione.

journal.window.stored.body.summary.strava.names.waiting.lane = { $quantity ->
    [one] le parole di 1 allenamento non sono state lette questa volta: non è configurato un ragionamento autorizzato a leggerle. saranno lette dopo che lo avrai configurato e avrai importato di nuovo.
    [many] le parole di { $count } di allenamenti non sono state lette questa volta: non è configurato un ragionamento autorizzato a leggerle. saranno lette dopo che lo avrai configurato e avrai importato di nuovo.
   *[other] le parole di { $count } allenamenti non sono state lette questa volta: non è configurato un ragionamento autorizzato a leggerle. saranno lette dopo che lo avrai configurato e avrai importato di nuovo.
}

journal.window.stored.body.summary.strava.names.waiting.no.condition = { $quantity ->
    [one] le parole di 1 allenamento non sono state lette questa volta: il tuo diario aspetta una finestra di elaborazione, e non ne è configurata nessuna, quindi vengono lette una volta che ce n'è una e importi di nuovo.
    [many] le parole di { $count } di allenamenti non sono state lette questa volta: il tuo diario aspetta una finestra di elaborazione, e non ne è configurata nessuna, quindi vengono lette una volta che ce n'è una e importi di nuovo.
   *[other] le parole di { $count } allenamenti non sono state lette questa volta: il tuo diario aspetta una finestra di elaborazione, e non ne è configurata nessuna, quindi vengono lette una volta che ce n'è una e importi di nuovo.
}

journal.window.stored.body.summary.strava.names.waiting.settings = { $quantity ->
    [one] le parole di 1 allenamento non sono state lette questa volta: non è stato possibile leggere le impostazioni del tuo diario, quindi vengono lette quando importi di nuovo.
    [many] le parole di { $count } di allenamenti non sono state lette questa volta: non è stato possibile leggere le impostazioni del tuo diario, quindi vengono lette quando importi di nuovo.
   *[other] le parole di { $count } allenamenti non sono state lette questa volta: non è stato possibile leggere le impostazioni del tuo diario, quindi vengono lette quando importi di nuovo.
}

journal.window.stored.body.summary.strava.names.waiting.stopped = { $quantity ->
    [one] le parole di 1 allenamento non sono state lette questa volta: vengono lette quando importi di nuovo.
    [many] le parole di { $count } di allenamenti non sono state lette questa volta: vengono lette quando importi di nuovo.
   *[other] le parole di { $count } allenamenti non sono state lette questa volta: vengono lette quando importi di nuovo.
}

journal.window.stored.body.summary.strava.names.waiting.window = { $quantity ->
    [one] le parole di 1 allenamento non sono state lette questa volta: vengono lette quando importi durante la tua finestra di elaborazione.
    [many] le parole di { $count } di allenamenti non sono state lette questa volta: vengono lette quando importi durante la tua finestra di elaborazione.
   *[other] le parole di { $count } allenamenti non sono state lette questa volta: vengono lette quando importi durante la tua finestra di elaborazione.
}

journal.window.stored.body.summary.strava.records.no.facet = { $quantity ->
    [one] 1 allenamento non ha una faccetta, quindi non è in elenco nella vista delle attività.
    [many] { $count } di allenamenti non hanno una faccetta, quindi non sono in elenco nella vista delle attività.
   *[other] { $count } allenamenti non hanno una faccetta, quindi non sono in elenco nella vista delle attività.
}

journal.window.stored.body.summary.strava.records.refused = non è stato possibile mettere in elenco ogni allenamento nella vista delle attività questa volta. una nuova importazione riproverà.

journal.window.stored.body.summary.strava.records.written = { $quantity ->
    [one] 1 allenamento è stato aggiunto all'elenco nella vista delle attività per il suo giorno.
    [many] { $count } di allenamenti sono stati aggiunti all'elenco nella vista delle attività per i loro giorni.
   *[other] { $count } allenamenti sono stati aggiunti all'elenco nella vista delle attività per i loro giorni.
}

journal.window.stored.body.summary.strava.replaced = { $quantity ->
    [one] 1 allenamento è stato collocato di nuovo all'orario giusto. una versione precedente del tuo diario lo aveva messo all'orario sbagliato.
    [many] { $count } di allenamenti sono stati collocati di nuovo all'orario giusto. una versione precedente del tuo diario li aveva messi all'orario sbagliato.
   *[other] { $count } allenamenti sono stati collocati di nuovo all'orario giusto. una versione precedente del tuo diario li aveva messi all'orario sbagliato.
}

journal.window.stored.body.summary.strava.section.activities = ## attività

journal.window.stored.body.summary.strava.section.facet = ## faccetta

journal.window.stored.body.summary.strava.section.people.and.gear = ## persone e attrezzatura

journal.window.stored.body.summary.strava.updated.only = { $quantity ->
    [one] nessun nuovo allenamento, 1 allenamento cambiato dall'ultima importazione e aggiornato.
    [many] nessun nuovo allenamento, { $updated } di allenamenti cambiati dall'ultima importazione e aggiornati.
   *[other] nessun nuovo allenamento, { $updated } allenamenti cambiati dall'ultima importazione e aggiornati.
}

journal.window.stored.body.summary.took.facet = { $quantity ->
    [one] 1 parte del tuo diario ha preso la faccetta dell'elemento che Oura ha spostato al suo interno, quindi ciò che contiene è leggibile sotto quella faccetta.
    [many] { $count } di parti del tuo diario hanno preso ciascuna la faccetta dell'elemento che Oura ha spostato al loro interno, quindi ciò che contengono è leggibile sotto quella faccetta.
   *[other] { $count } parti del tuo diario hanno preso ciascuna la faccetta dell'elemento che Oura ha spostato al loro interno, quindi ciò che contengono è leggibile sotto quella faccetta.
}

journal.window.stored.body.summary.unsure.bullet = { $quantity ->
    [one] - { $endpoint }: 1 non aggiunto; il diario non può dire se era in ciò che hai eliminato da { $days }
    [many] - { $endpoint }: { $count } non aggiunti; il diario non può dire se erano in ciò che hai eliminato da { $days }
   *[other] - { $endpoint }: { $count } non aggiunti; il diario non può dire se erano in ciò che hai eliminato da { $days }
}

journal.window.stored.body.summary.windows.count = { $quantity ->
    [one] 1 parte del tuo diario
    [many] { $count } di parti del tuo diario
   *[other] { $count } parti del tuo diario
}

journal.window.stored.document.calls.count =  { $quantity ->
    [one] 1 chiamata al modello
    [many] { $count } di chiamate al modello
   *[other] { $count } chiamate al modello
}

journal.window.stored.document.date = **Data:** { $date } ({ $source })

journal.window.stored.document.engine.unknown = sconosciuto

journal.window.stored.document.extraction = **Estrazione:** { $engine } ({ $pages }). dal livello di testo: { $text_layer }, estratte dal modello: { $model_extracted }, non disponibili: { $unavailable }, con descrizione dell'immagine: { $image_described }. { $model_calls }.

journal.window.stored.document.marker.image.description = > [descrizione dell'immagine — generata dal modello]

journal.window.stored.document.marker.image.description.raster = > [descrizione dell'immagine — generata dal modello; originale: { $path }]

journal.window.stored.document.marker.image.description.unavailable.no.raster = > [descrizione dell'immagine non disponibile — { $reason }; non è stato possibile produrre l'immagine della pagina]

journal.window.stored.document.marker.image.description.unavailable.raster = > [descrizione dell'immagine non disponibile — { $reason }; immagine della pagina conservata in { $path }]

journal.window.stored.document.marker.image.description.unavailable.stripped = > [descrizione dell'immagine non disponibile — { $reason }]

journal.window.stored.document.marker.model.extracted = > [estratto dal modello dall'immagine della pagina — può contenere errori]

journal.window.stored.document.marker.model.extracted.raster = > [estratto dal modello dall'immagine della pagina — può contenere errori; originale: { $path }]

journal.window.stored.document.marker.page.text.unavailable.no.raster = > [testo della pagina non disponibile — { $reason }; non è stato possibile produrre l'immagine della pagina]

journal.window.stored.document.marker.page.text.unavailable.raster = > [testo della pagina non disponibile — { $reason }; immagine della pagina conservata in { $path }]

journal.window.stored.document.marker.page.text.unavailable.stripped = > [testo della pagina non disponibile — { $reason }]

journal.window.stored.document.page.heading = ## Pagina { $page }

journal.window.stored.document.pages = **Pagine:** { $count }

journal.window.stored.document.pages.count =  { $quantity ->
    [one] 1 pagina
    [many] { $count } di pagine
   *[other] { $count } pagine
}

journal.window.stored.document.type = **Tipo:** Documento

journal.window.stored.document.worker.warnings = **Avvisi del worker:**

journal.window.stored.event.all.day.multi =  { $quantity ->
    [one] **{ $date }** ({ $days } giorno)
    [many] **{ $date }** ({ $days } di giorni)
   *[other] **{ $date }** ({ $days } giorni)
}

journal.window.stored.event.all.day.single = **{ $date }** (tutto il giorno)

journal.window.stored.event.preview.all.day = tutto il giorno

journal.window.stored.event.preview.days =  { $quantity ->
    [one] { $days } giorno
    [many] { $days } di giorni
   *[other] { $days } giorni
}

journal.window.stored.event.repeats = Si ripete: { $rule }

journal.window.stored.event.rrule.count =  { $quantity ->
    [one] { $base }, 1 volta
    [many] { $base }, { $count } di volte
   *[other] { $base }, { $count } volte
}

journal.window.stored.event.rrule.daily = ogni giorno

journal.window.stored.event.rrule.every.days = Ogni { $interval } giorni

journal.window.stored.event.rrule.every.months = Ogni { $interval } mesi

journal.window.stored.event.rrule.every.weeks = Ogni { $interval } settimane

journal.window.stored.event.rrule.every.years = Ogni { $interval } anni

journal.window.stored.event.rrule.in.months = { $base } in { $months }

journal.window.stored.event.rrule.month.apr = Apr

journal.window.stored.event.rrule.month.aug = Ago

journal.window.stored.event.rrule.month.dec = Dic

journal.window.stored.event.rrule.month.feb = Feb

journal.window.stored.event.rrule.month.jan = Gen

journal.window.stored.event.rrule.month.jul = Lug

journal.window.stored.event.rrule.month.jun = Giu

journal.window.stored.event.rrule.month.mar = Mar

journal.window.stored.event.rrule.month.may = Mag

journal.window.stored.event.rrule.month.nov = Nov

journal.window.stored.event.rrule.month.oct = Ott

journal.window.stored.event.rrule.month.sep = Set

journal.window.stored.event.rrule.monthly = Ogni mese

journal.window.stored.event.rrule.on.days = { $base } di { $days }

journal.window.stored.event.rrule.on.monthday = { $base } il giorno { $days }

journal.window.stored.event.rrule.until = { $base }, fino al { $until }

journal.window.stored.event.rrule.weekday.fri = Ven

journal.window.stored.event.rrule.weekday.mon = Lun

journal.window.stored.event.rrule.weekday.sat = Sab

journal.window.stored.event.rrule.weekday.sun = Dom

journal.window.stored.event.rrule.weekday.thu = Gio

journal.window.stored.event.rrule.weekday.tue = Mar

journal.window.stored.event.rrule.weekday.wed = Mer

journal.window.stored.event.rrule.weekly = ogni settimana

journal.window.stored.event.rrule.yearly = Ogni anno

journal.window.stored.event.timed.duration = **{ $when }** ({ $minutes } min)

journal.window.stored.event.where = Dove: { $location }

journal.window.stored.event.with = Con: { $names }

journal.window.stored.evernote.attachment.missing = manca un allegato in questa esportazione.

journal.window.stored.evernote.attachment.oversized = un allegato supera i 25 MB ed è stato escluso.

journal.window.stored.evernote.attachment.unmatched = un allegato non corrispondeva a questa nota, quindi è stato lasciato fuori.

journal.window.stored.evernote.author = autore: { $author }

journal.window.stored.evernote.encrypted = una parte di questa nota è cifrata in Evernote. non è stata importata.

journal.window.stored.evernote.tags = tag: { $tags }

journal.window.stored.evernote.task.due = { $title }, scade il { $due }

journal.window.stored.evernote.url = url: { $url }

journal.window.stored.image.caption = **Didascalia:**

journal.window.stored.image.date = **Data:** { $date }

journal.window.stored.image.description.header = > [descrizione dell'immagine — derivata dal modello]

journal.window.stored.image.description.unavailable = > non disponibile — { $reason }

journal.window.stored.image.dimensions = **Dimensioni:** { $width }×{ $height }

journal.window.stored.image.format = **Formato:** { $format }

journal.window.stored.image.type = **Tipo:** Immagine

journal.window.backup.consent.teardown.hosted.backup.only.days = { $days_quantity ->
        [one] il tuo backup tiene l'unica copia di { $days } giorno ({ $backup_size }) di originali meno recenti, quindi il tuo diario non lo elimina ancora. ripristinali prima, poi torna per disattivare ed eliminare il tuo backup. eliminare questo backup qui non cambia nulla nel portale dei servizi.
        [many] il tuo backup tiene l'unica copia di { $days } di giorni ({ $backup_size }) di originali meno recenti, quindi il tuo diario non lo elimina ancora. ripristinali prima, poi torna per disattivare ed eliminare il tuo backup. eliminare questo backup qui non cambia nulla nel portale dei servizi.
       *[other] il tuo backup tiene l'unica copia di { $days } giorni ({ $backup_size }) di originali meno recenti, quindi il tuo diario non lo elimina ancora. ripristinali prima, poi torna per disattivare ed eliminare il tuo backup. eliminare questo backup qui non cambia nulla nel portale dei servizi.
    }

journal.window.backup.copy.action.labels.confirm.rotated.key = conferma la nuova chiave

journal.window.backup.copy.hosted.open.portal = apri il portale dei servizi

journal.window.backup.copy.management.rotate.confirm.action = sostituisci la chiave

journal.window.backup.copy.management.rotate.confirm.body = salva e conferma la nuova chiave nella prossima schermata prima di uscire. una volta sostituita la vecchia chiave, nessuna delle due chiavi potrà ripristinare il tuo diario su un nuovo computer finché non sarà terminato il prossimo backup. se il backup è in pausa, riprendilo per eseguirne uno.

journal.window.backup.copy.management.rotate.confirm.cancel = conserva la chiave attuale

journal.window.backup.copy.management.rotate.confirm.title = vuoi sostituire la chiave di ripristino?

journal.window.backup.copy.management.teardown.cancel.action = conserva il backup

journal.window.backup.copy.management.teardown.confirm.action = elimina il backup

journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead = il tuo diario non ha potuto controllare se alcuni originali meno recenti esistono solo in questo backup. prima di eliminare qualsiasi cosa, il diario controlla di nuovo e si ferma se ne trova alcuni che potrebbero essere solo lì, o se non riesce ancora a controllare. altrimenti, questo elimina per sempre il tuo backup cifrato e ferma i nuovi backup. il tuo diario resta intatto. eliminare questo backup qui non cambia nulla nel portale dei servizi.

journal.window.backup.copy.management.teardown.gate.hosted.zero.lead = questa operazione elimina definitivamente il tuo backup cifrato e interrompe i nuovi backup. il tuo diario resta intatto. eliminare questo backup qui non cambia nulla nel portale dei servizi.

journal.window.backup.copy.management.teardown.hosted.done = il backup è disattivato ed eliminato. gestisci il backup cifrato nel portale dei servizi.

journal.window.backup.copy.offload.stakes.v2 = il trasferimento dei contenuti multimediali elenca quindi gli originali meno recenti nella vista originali. nulla viene rimosso dal computer del tuo diario finché non lo approvi lì. dopo, il backup cifrato conserva l'unica copia, e solo la tua chiave di ripristino può aprirla.

journal.window.import.guide.journal.archive.v2.heading = unisci l'esportazione di un altro diario

journal.window.import.guide.journal.archive.v2.intro = l'unione aggiunge dati a questo diario. non può riportarlo a uno stato precedente.

journal.window.import.guide.journal.archive.v2.note = il file .zip è una copia leggibile del diario. rimuovilo dai download al termine dell'unione.

journal.window.import.guide.journal.archive.v2.step1 = nell'altro diario, apri esporta per preparare una copia .zip completa.

journal.window.import.guide.journal.archive.v2.step2 = porta quel file .zip su questo computer e caricalo qui sotto.

journal.window.import.guide.journal.archive.v2.step3 = scegli anteprima per controllare cosa contiene, poi conferma per unirlo a questo diario.

journal.window.import.journal.archive.confirm.action = unisci al diario

journal.window.import.journal.archive.confirm.body.days = { $days_quantity ->
    [one] aggiunge { $days } giorno, persone, faccette e importazioni a questo diario. non puoi annullare l'unione né rimuoverla come un'unica importazione. impostazioni, connessioni e backup di questo diario restano come sono.
    [many] aggiunge { $days } di giorni, persone, faccette e importazioni a questo diario. non puoi annullare l'unione né rimuoverla come un'unica importazione. impostazioni, connessioni e backup di questo diario restano come sono.
   *[other] aggiunge { $days } giorni, persone, faccette e importazioni a questo diario. non puoi annullare l'unione né rimuoverla come un'unica importazione. impostazioni, connessioni e backup di questo diario restano come sono.
    }

journal.window.import.journal.archive.confirm.body.generic = aggiunge giorni, persone, faccette e importazioni a questo diario. non puoi annullare l'unione né rimuoverla come un'unica importazione. impostazioni, connessioni e backup di questo diario restano come sono.

journal.window.import.journal.archive.confirm.cancel = mantieni separati

journal.window.import.journal.archive.confirm.title = vuoi unire questa esportazione al tuo diario?

journal.window.import.journal.archive.start.merge = avvia l'unione

journal.window.import.transfer.discard.action = scarta il caricamento

journal.window.import.transfer.discard.body.device = verrà scartato ciò che è stato caricato finora nel tuo diario ({ $sent }), quindi dovrai ricominciare il caricamento. sul tuo { $device } non cambia nulla.

journal.window.import.transfer.discard.body.empty = il caricamento verrà interrotto, quindi dovrai ricominciarlo. sul tuo dispositivo non cambia nulla.

journal.window.import.transfer.discard.body.generic = verrà scartato ciò che è stato caricato finora nel tuo diario ({ $sent }), quindi dovrai ricominciare il caricamento. sul tuo dispositivo non cambia nulla.

journal.window.import.transfer.discard.keep.paused = conserva il caricamento in pausa

journal.window.import.transfer.discard.keep.uploading = continua il caricamento

journal.window.import.transfer.discard.title = vuoi scartare questo caricamento?

journal.window.stored.document.extraction.recognized = **Estrazione:** { $engine } — { $pages }; con livello di testo: { $text_layer }, con testo riconosciuto: { $recognized }, con testo estratto dal modello: { $model_extracted }, non disponibili: { $unavailable }, con immagine descritta: { $image_described }; { $model_calls }

journal.window.import.switcher.lede = file ed esportazioni che hai scelto di importare.

journal.window.import.switcher.review.sr = ({ $count } da rivedere)

journal.window.backup.link.label.backup.details.in.status = dettagli del backup nella pagina stato →

journal.window.import.progress.thinking.held.status = { $quantity ->
    [one] { $count } trattenuto · { $health_link_start }rivedi nella pagina stato{ $health_link_end }
    [many] { $count } trattenuti · { $health_link_start }rivedi nella pagina stato{ $health_link_end }
   *[other] { $count } trattenuti · { $health_link_start }rivedi nella pagina stato{ $health_link_end }
    }

journal.window.import.transfer.receiving.device = ricezione dal tuo { $device } in corso

journal.window.import.transfer.receiving.generic = ricezione da un dispositivo abbinato in corso

journal.window.import.transfer.sending.this.browser = invio da questo browser in corso

journal.window.import.transfer.receiving.browser = ricezione da un browser in corso

journal.window.import.transfer.detail.progress = { $filename } · { $sent } su { $total } ({ $percent }%)

journal.window.import.transfer.browser.note = tieni aperta questa pagina fino al termine. se il trasferimento si interrompe, scegli di nuovo lo stesso file in questo browser per riprendere da dove si era interrotto.

journal.window.import.transfer.checking = { $filename } · controllo del file completo in corso

journal.window.import.transfer.paused.device.heading = in pausa · dal tuo { $device }

journal.window.import.transfer.paused.device.detail = { $filename } · { $sent } su { $total } · riprenderà da qui quando riparte l'invio dal tuo { $device }

journal.window.import.transfer.paused.generic.heading = in pausa · da un dispositivo abbinato

journal.window.import.transfer.paused.generic.detail = { $filename } · { $sent } su { $total } · riprenderà da qui quando riparte l'invio

journal.window.import.transfer.paused.this.browser.heading = in pausa · da questo browser

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $sent } su { $total } · scegli di nuovo lo stesso file in questo browser per riprendere da qui

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $sent } su { $total } · continuerà a riprovare finché questa pagina resta aperta

journal.window.import.transfer.paused.other.browser.heading = in pausa · da un browser

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $sent } su { $total } · scegli di nuovo lo stesso file in quel browser per riprendere da qui

journal.window.import.transfer.action.cancel = annulla

journal.window.import.transfer.error.no.space = al momento non c'è spazio per questo file da { $total }. libera spazio dove tieni il diario o annulla le importazioni incomplete, poi riprova.

journal.window.import.transfer.error.integrity = il file non è arrivato integro. prova a inviarlo di nuovo.

journal.window.import.transfer.error.expired = questa importazione incompleta non è più aperta. riprova per ricominciare.

journal.window.backup.status.attempt.earlier.setup = l'ultimo tentativo registrato ha usato un'altra destinazione o altre credenziali per i backup.

journal.window.backup.status.copy.setup = { $state ->
    [current] questa copia ha usato la destinazione e le credenziali attuali dei backup.
    [earlier] questa copia ha usato un'altra destinazione o altre credenziali per i backup.
   *[unknown] il diario non sa se la copia ha usato la destinazione e le credenziali attuali.
    }

journal.window.backup.status.schedule.configuration = { $state ->
    [scheduled] i backup automatici sono pianificati.
    [off] non è pianificato alcun backup automatico.
   *[unknown] la pianificazione dei backup automatici non è nota.
    }

journal.window.backup.visible.text.need.a.one.time.portable.zip = ti serve uno ZIP portatile una tantum invece di un backup periodico?

journal.window.backup.link.label.open.export = apri esporta

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = per portare via una copia di questo diario, preparala nella pagina esporta.

journal.window.import.link.label.open.export = apri esporta

journal.window.export.title = esporta

journal.window.export.subtitle = prepara uno ZIP portatile del tuo diario da conservare o spostare su un altro computer.

journal.window.export.disambig.summary = esportazione, backup o unione?

journal.window.export.disambig.export = esportazione: uno ZIP portatile una tantum di questo diario, con le tue impostazioni e credenziali.

journal.window.export.disambig.backup = backup: copie cifrate periodiche secondo una pianificazione. configura il backup o ripristina dalla pagina backup.

journal.window.export.disambig.merge = unione: unisci giorni, entità, faccette e importazioni di un altro diario in questo senza cambiare impostazioni e connessioni di questo diario. inizia dalla vista delle importazioni.

journal.window.export.measuring.initial = conteggio del tuo diario in corso. se è grande, può richiedere un po'.

journal.window.export.check.again = controlla di nuovo

journal.window.export.days.count = { $count ->
    [one] { $count } giorno
    [many] { $count } di giorni
   *[other] { $count } giorni
    }

journal.window.export.files.count = { $count ->
    [one] { $count } file
    [many] { $count } di file
   *[other] { $count } file
    }

journal.window.export.mode.group.label = tipo di copia

journal.window.export.mode.full.label = copia completa

journal.window.export.mode.full.summary = tutto ciò che è ora in questo diario: giorni, riepiloghi, entità, faccette, trascrizioni, audio e video originali, foto, importazioni, impostazioni e credenziali.

journal.window.export.mode.full.restore = ripristinando questa copia riavrai il diario com'è ora, con la possibilità di riprodurre e rielaborare le registrazioni che contiene.

journal.window.export.mode.light.label = senza contenuti multimediali elaborati

journal.window.export.mode.light.summary = esclude audio e video che il tuo diario ha già elaborato. tutto il resto resta, comprese le tue impostazioni e credenziali.

journal.window.export.mode.light.restore = non puoi riprodurre o rielaborare ciò che viene escluso, a meno che non sia anche nel tuo backup.

journal.window.export.mode.savings = esclude { $size } di audio e video elaborati

journal.window.export.mode.needs.space = serve più spazio

journal.window.export.breakdown.summary = cosa è incluso e cosa è escluso

journal.window.export.breakdown.intro = una registrazione può essere esclusa solo quando il tuo diario ne ha una trascrizione o una descrizione, oppure ha confermato che è vuota.

journal.window.export.breakdown.col.category = categoria

journal.window.export.breakdown.col.size = dimensione

journal.window.export.breakdown.col.status = in questa copia

journal.window.export.breakdown.counting = conteggio…

journal.window.export.breakdown.processed.title = audio e video elaborati

journal.window.export.breakdown.processed.note = { $files }, audio importato incluso · trascrizioni e descrizioni restano

journal.window.export.breakdown.offloaded.title = già presenti solo nel backup

journal.window.export.breakdown.offloaded.note = assenti da questo diario. il registro del trasferimento e le impostazioni di backup restano nello ZIP

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.unprocessed.title = altri audio e video

journal.window.export.breakdown.unprocessed.note = { $files } · non ancora elaborati, falliti o conservati in base ai controlli del diario

journal.window.export.breakdown.rest.title = tutto il resto

journal.window.export.breakdown.rest.note = { $files } · trascrizioni, riepiloghi, foto, originali importati tenuti, impostazioni e credenziali

journal.window.export.breakdown.status.included = incluso

journal.window.export.breakdown.status.omitted = escluso

journal.window.export.breakdown.status.backup = solo nel backup

journal.window.export.breakdown.status.unreadable = registro illeggibile

journal.window.export.breakdown.status.none = nessuno

journal.window.export.breakdown.unknown = sconosciuto

journal.window.export.breakdown.always.excluded = sono esclusi i registri di elaborazione, gli indici di ricerca ricostruibili, le cache, i file di blocco e quelli temporanei.

journal.window.export.breakdown.external.note = le fonti per cui hai scelto di non conservare gli originali contengono ciò che il diario ha estratto, insieme ai riferimenti.

journal.window.export.offload.healthy.title = il tuo backup tiene l'unica copia di { $days } di registrazioni meno recenti

journal.window.export.offload.healthy.body = { $size } di registrazioni trasferite non sono in questo diario e non saranno nello ZIP. le impostazioni del backup e il registro dei trasferimenti sono inclusi, quindi un diario ripristinato può ancora recuperare quei giorni se hai il backup e la chiave di ripristino.

journal.window.export.offload.healthy.link = ripristina prima i giorni dal backup

journal.window.export.offload.paused.title = il tuo backup in pausa tiene l'unica copia di { $days } di registrazioni meno recenti

journal.window.export.offload.paused.body = { $size } di registrazioni trasferite non sono in questo diario e non saranno nello ZIP. il backup è in pausa. riprendilo o controllalo prima di ritirare questo diario.

journal.window.export.offload.unreachable.title = il tuo backup non raggiungibile tiene l'unica copia di { $days } di registrazioni meno recenti

journal.window.export.offload.unreachable.body = { $size } di registrazioni trasferite non sono in questo diario e non saranno nello ZIP. al momento non è possibile connettersi al backup. controllalo prima di ritirare questo diario.

journal.window.export.offload.degraded.title = non è stato possibile leggere tutto il registro dei trasferimenti multimediali

journal.window.export.offload.degraded.body = alcune registrazioni meno recenti potrebbero essere solo nel backup e non in questo ZIP. tieni il backup e chiedi aiuto prima di ritirare questo diario.

journal.window.export.open.backup = apri backup

journal.window.export.space.ok = { $drive }: { $free } liberi · servono circa { $needed } per preparare questa copia

journal.window.export.space.tight.title = spazio libero insufficiente sull'{ $drive } per una copia completa

journal.window.export.space.tight.macos = per preparare una copia completa servono circa { $needed } sull'{ $drive }, che ha { $free } liberi. qui puoi preparare una copia senza contenuti multimediali elaborati ({ $light }) o scrivere una copia completa direttamente su un'unità esterna dal terminale di amministrazione dell'app del diario sul mac.

journal.window.export.space.tight.other = per preparare una copia completa servono circa { $needed } sull'{ $drive }, che ha { $free } liberi. qui puoi preparare una copia senza contenuti multimediali elaborati ({ $light }) o scrivere una copia completa direttamente su un'unità esterna da un terminale sul computer del diario.

journal.window.export.space.switch.light = passa alla copia senza contenuti multimediali elaborati

journal.window.export.space.cli.summary = esporta direttamente su un'unità esterna

journal.window.export.space.cli.macos = sul mac su cui gira il diario, scegli "apri il terminale di amministrazione" dal menu journal dell'app del diario ed esegui il comando qui sotto. scrive direttamente sull'unità esterna senza preparare una seconda copia sul computer del diario:

journal.window.export.space.cli.other = da un terminale sul computer su cui gira il diario, esegui il comando qui sotto. scrive direttamente sull'unità esterna senza preparare una seconda copia sul computer del diario:

journal.window.export.space.both.title = spazio libero insufficiente sull'{ $drive }

journal.window.export.space.both.macos = sull'{ $drive } ci sono { $free } liberi. anche la copia più piccola richiede circa { $light }. libera spazio sull'{ $drive } o esporta direttamente su un'unità esterna dal terminale di amministrazione dell'app del diario sul mac.

journal.window.export.space.both.other = sull'{ $drive } ci sono { $free } liberi. anche la copia più piccola richiede circa { $light }. libera spazio sull'{ $drive } o esporta direttamente su un'unità esterna da un terminale sul computer del diario.

journal.window.export.space.device.mobile.title = spazio libero insufficiente su questo dispositivo

journal.window.export.space.device.mobile.body = questa copia occupa { $needed } e il dispositivo ha { $free } liberi. scegli una copia senza contenuti multimediali elaborati ({ $light }), salva su un'unità esterna o scarica da un computer.

journal.window.export.space.device.desktop.title = spazio libero insufficiente sull'unità scelta

journal.window.export.space.device.desktop.body = questa copia occupa { $needed } e l'unità ha { $free } liberi. scegli un'altra unità o prepara una copia senza contenuti multimediali elaborati ({ $light }).

journal.window.export.space.choose.another = scegli un'altra posizione

journal.window.export.browser.hint = ti serviranno circa { $size } liberi dove salvi questa copia.

journal.window.export.action.prepare.full = prepara una copia completa

journal.window.export.action.prepare.light = prepara una copia senza contenuti multimediali elaborati

journal.window.export.preparing.full = preparazione della copia completa

journal.window.export.preparing.light = preparazione della copia senza contenuti multimediali elaborati

journal.window.export.preparing.scanning = controllo del diario prima della compressione…

journal.window.export.preparing.verifying = controllo della copia preparata…

journal.window.export.preparing.progress = compressi { $done } su { $total } · { $files_done } su { $files_total }

journal.window.export.preparing.background = il diario prepara la copia in secondo piano. puoi chiudere questa finestra o lasciare questa pagina e tornare quando è pronta.

journal.window.export.preparing.cancel = annulla la preparazione

journal.window.export.preparing.cancelling = annullamento e liberazione dello spazio…

journal.window.export.cancelled.title = preparazione annullata

journal.window.export.cancelled.body = la copia parziale è stata rimossa e lo spazio sull'{ $drive } è stato liberato.

journal.window.export.busy.other = un altro dispositivo sta preparando o scaricando una copia del tuo diario. riprova quando ha finito.

journal.window.export.ready.title = copia pronta

journal.window.export.ready.meta = { $mode } · { $size } · preparata { $when }

journal.window.export.ready.credentials = questa copia include impostazioni e credenziali. tratta il file salvato come una chiave privata e scarta la copia preparata una volta salvata. una copia inutilizzata viene rimossa automaticamente dopo 24 ore di inattività.

journal.window.export.ready.changed.title = il diario è cambiato da quando è stata preparata questa copia

journal.window.export.ready.changed.body = puoi ancora scaricare questa copia o scartarla per prepararne una nuova.

journal.window.export.ready.contents.summary = controlla cosa contiene questa copia

journal.window.export.ready.contents.full = inclusi: { $days }, { $files }, audio e video originali di questo diario, foto, importazioni conservate, impostazioni e credenziali.

journal.window.export.ready.contents.light = inclusi: { $days }, { $files }, trascrizioni, riepiloghi, foto, importazioni conservate, contenuti multimediali non elaborati, impostazioni e credenziali. esclusi: { $omitted_size } di audio e video elaborati ({ $omitted_files }).

journal.window.export.ready.checksum.copy = copia la somma di controllo

journal.window.export.ready.checksum.copied = copiato

journal.window.export.ready.download = scarica la copia

journal.window.export.ready.save = salva copia…

journal.window.export.ready.discard = scarta la copia

journal.window.export.ready.discard.prompt = vuoi scartare la copia preparata e liberare { $size } sull'{ $drive }?

journal.window.export.ready.discard.keep = conserva

journal.window.export.ready.discarded.title = copia preparata scartata

journal.window.export.ready.discarded.body = sono stati liberati { $size } sull'{ $drive }.

journal.window.export.ready.discard.active = c'è un download in corso. prima di scartare la copia, interrompi il trasferimento o aspetta che termini.

journal.window.export.browser.started.title = download avviato

journal.window.export.browser.started.body = il browser o l'app gestisce dove finisce il file e quando termina il salvataggio. se si interrompe, riprendilo da lì o scegli scarica copia di nuovo finché questa copia è pronta.

journal.window.export.transfer.saving.mac = salvataggio su questo mac

journal.window.export.transfer.saving.computer = salvataggio su questo computer

journal.window.export.transfer.saving.device = salvataggio su questo dispositivo

journal.window.export.transfer.destination = destinazione: { $dest }

journal.window.export.transfer.progress.lan = { $done } su { $total } · { $rate } · via rete locale

journal.window.export.transfer.progress.relay = { $done } su { $total } · { $rate } · via relay

journal.window.export.transfer.progress.plain = { $done } su { $total }

journal.window.export.transfer.rolling = la copia resta pronta mentre il trasferimento è attivo.

journal.window.export.transfer.awake = il computer resta attivo durante il salvataggio.

journal.window.export.transfer.mobile.keep.open = tieni aperta l'app di solstone durante i trasferimenti di grandi dimensioni oppure mettili in pausa e riprendili dopo.

journal.window.export.transfer.pause = pausa

journal.window.export.transfer.resume = riprendi il trasferimento

journal.window.export.transfer.cancel = annulla il salvataggio

journal.window.export.transfer.paused.title = trasferimento in pausa

journal.window.export.transfer.paused.body = finora salvati { $done } su { $total }. i progressi restano su questo dispositivo e il salvataggio riprenderà da dove si era interrotto.

journal.window.export.transfer.paused.disconnected = la connessione al diario si è interrotta. quando torna, scegli "riprendi il trasferimento".

journal.window.export.transfer.paused.relay = passaggio al relay. fuori dalla rete locale i trasferimenti di grandi dimensioni richiedono più tempo.

journal.window.export.transfer.verifying = controllo del file salvato…

journal.window.export.transfer.saved.title = copia salvata e verificata

journal.window.export.transfer.saved.body = { $size } salvati e verificati con la somma di controllo del diario.

journal.window.export.transfer.handed.title = copia passata all'app File

journal.window.export.transfer.handed.body = controlla nell'app File che il salvataggio sia terminato, poi scarta qui la copia preparata per liberare spazio.

journal.window.export.transfer.handed.provider.title = copia consegnata alla posizione che hai scelto

journal.window.export.transfer.handed.provider.body = controlla nella posizione scelta che il salvataggio sia terminato, poi scarta qui la copia preparata per liberare spazio.

journal.window.export.transfer.reveal.finder = mostra nel Finder

journal.window.export.transfer.reveal.explorer = mostra in Esplora file

journal.window.export.transfer.reveal.files = mostra in File

journal.window.export.transfer.cleanup.title = vuoi liberare ora { $size } sull'{ $drive }?

journal.window.export.transfer.cleanup.body = la copia salvata è stata verificata. rimuovere la copia preparata libera spazio su disco ed elimina la copia in più delle tue credenziali.

journal.window.export.transfer.cleanup.discard = scarta la copia preparata

journal.window.export.transfer.cleanup.keep = conserva per 24 ore

journal.window.export.move.summary = vuoi spostare il diario su un nuovo computer?

journal.window.export.move.step1 = salva o scarica questa copia e conferma che sia completa. le app di solstone aggiornate la verificano se usi salva copia. altrimenti controlla la somma di controllo SHA-256.

journal.window.export.move.step2 = ferma il vecchio diario prima di avviare quello nuovo. non tenerli in esecuzione insieme.

journal.window.export.move.step3 = estrai lo ZIP sul nuovo computer, scegli quella cartella quando configuri il diario e controlla alcuni giorni recenti, la rete e lo stato del backup.

journal.window.export.move.step4 = quando il nuovo diario funziona senza problemi, elimina lo ZIP temporaneo e ritira la vecchia copia.

journal.window.export.err.source.changed.title = il diario è cambiato durante la compressione

journal.window.export.err.source.changed.body = qualcosa nel diario è cambiato prima del termine della compressione. non è stato conservato alcuno ZIP parziale. prova a prepararlo di nuovo.

journal.window.export.err.source.changed.action = prepara di nuovo

journal.window.export.err.no.space.title = spazio esaurito sull'{ $drive }

journal.window.export.err.no.space.macos = la copia incompleta è stata rimossa e lo spazio è stato liberato. prova una copia senza contenuti multimediali elaborati o esporta direttamente su un'unità esterna dal terminale di amministrazione dell'app del diario sul mac.

journal.window.export.err.no.space.other = la copia incompleta è stata rimossa e lo spazio è stato liberato. prova una copia senza contenuti multimediali elaborati o esporta direttamente su un'unità esterna da un terminale sul computer del diario.

journal.window.export.err.no.space.action = scegli senza contenuti multimediali elaborati

journal.window.export.err.expired.title = copia preparata scaduta

journal.window.export.err.expired.body = questa copia è rimasta inutilizzata per 24 ore ed è stata rimossa per liberare spazio. prepara una nuova copia quando vuoi.

journal.window.export.err.expired.action = prepara una nuova copia

journal.window.export.err.erased.title = copia preparata rimossa dopo la cancellazione dal cestino

journal.window.export.err.erased.body = alcuni elementi sono stati cancellati definitivamente dal cestino, quindi la copia preparata in precedenza è stata rimossa. prepara una nuova copia quando vuoi.

journal.window.export.err.checksum.title = il file salvato non corrispondeva al diario

journal.window.export.err.checksum.body = il file scaricato non ha superato la verifica, quindi qualsiasi file già presente in quella posizione è rimasto intatto. riprova a salvare.

journal.window.export.err.checksum.action = riprova a salvare

journal.window.export.err.revoked.title = questo dispositivo non riesce a connettersi al tuo diario

journal.window.export.err.revoked.body = il diario non accetta più questo dispositivo. il trasferimento si è interrotto e la copia preparata è stata rimossa. abbina di nuovo questo dispositivo, poi prepara una nuova copia.

journal.window.export.err.dest.write.title = non è stato possibile terminare la scrittura sull'unità scelta

journal.window.export.err.dest.write.body = l'unità si è disconnessa o ha rifiutato la scrittura. riconnettila e salva di nuovo lì, o scegli un'altra posizione.

journal.window.export.err.generic.title = non è stato possibile preparare questa copia

journal.window.export.err.generic.body = qualcosa ha interrotto la preparazione, quindi nessuno ZIP parziale è stato conservato. riprova e, se si ferma di nuovo, chiedi aiuto.

journal.window.export.space.device.mobile.body.light = questa copia occupa { $needed } e il dispositivo ha { $free } liberi. libera spazio, salva su un'unità esterna o scarica da un computer.

journal.window.export.space.device.desktop.body.light = questa copia occupa { $needed } e l'unità ha { $free } liberi. scegli un'altra unità con più spazio libero.

journal.window.export.err.no.space.macos.light = la copia incompleta è stata rimossa e lo spazio è stato liberato. libera spazio sull'{ $drive } o esporta direttamente su un'unità esterna dal terminale di amministrazione dell'app del diario sul mac.

journal.window.export.err.no.space.other.light = la copia incompleta è stata rimossa e lo spazio è stato liberato. libera spazio sull'{ $drive } o esporta direttamente su un'unità esterna da un terminale sul computer del diario.

journal.window.export.drive.journal = unità del tuo diario

journal.window.export.drive.temp = unità temporanea del tuo diario

journal.window.export.drive.label.journal = unità del diario

journal.window.export.drive.label.temp = unità temporanea del diario

journal.window.export.err.copy.unconfirmed.title = non è stato possibile confermare questa copia preparata

journal.window.export.err.copy.unconfirmed.body = non è stato possibile confermare che fosse ancora la stessa copia preparata. il salvataggio incompleto è stato cancellato e i file già presenti in quella posizione sono rimasti intatti. controlla la copia attuale prima di riprovare.

journal.window.export.err.copy.unconfirmed.action = controlla la copia attuale

journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid = non è stato possibile leggere l'elenco dei backup o quel backup non è più presente. riprova.

journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous = più backup corrispondevano alla scelta, quindi nessuno è stato ripristinato. riprova.

journal.window.import.bulk.keep.file = conserva una copia di questo file

journal.window.import.bulk.keep.zip = conserva una copia dell'intero file { $slot1 }

journal.window.import.bulk.paused = l'elaborazione dei giorni meno recenti è in pausa. quei giorni attenderanno finché non la riprendi.

journal.window.import.bulk.thoughts.zero = 0 ragionamenti

journal.window.import.catalog.empty = nessun importatore corrisponde a "{ $query }".

journal.window.import.catalog.facets.aria = filtra importatori per categoria

journal.window.import.catalog.heading = importa da un'app o da un'esportazione

journal.window.import.catalog.reset = mostra tutti gli importatori

journal.window.import.catalog.search.aria = cerca importatori

journal.window.import.catalog.search.clear = svuota ricerca

journal.window.import.catalog.search.placeholder = cerca app o formati…

journal.window.import.day.one.conflicts = voci con versioni in conflitto

journal.window.import.day.one.damaged = allegati che non è stato possibile leggere

journal.window.import.day.one.files = al tuo diario non è stato possibile leggere i file in questo { $slot2 }. prova una nuova esportazione di { $slot1 }.

journal.window.import.day.one.future = voci con data successiva a oggi

journal.window.import.day.one.identity = voci senza un ID di { $slot1 }

journal.window.import.day.one.invalid = al tuo diario non è stato possibile leggere le voci in questa esportazione. prova una nuova esportazione di { $slot1 }.

journal.window.import.day.one.matched = voci già nel tuo diario

journal.window.import.day.one.missing = allegati mancanti dall'esportazione

journal.window.import.day.one.removed = voci che hai rimosso in precedenza

journal.window.import.day.one.saved = il tuo diario non ha potuto stabilire dove aveva salvato una voce di { $slot1 }.

journal.window.import.day.one.size = questa esportazione è troppo grande da leggere. prova un'esportazione di { $slot1 } più piccola.

journal.window.import.day.one.unlinked = file senza una voce corrispondente

journal.window.import.day.one.unplaced = voci senza una data utilizzabile

journal.window.import.day.one.unsupported = allegati in un formato che il tuo diario non può leggere

journal.window.import.day.one.verify = al tuo diario non è stato possibile verificare un allegato in questa esportazione.

journal.window.import.day.one.version = il tuo diario può leggere esportazioni { $slot1 } { $slot2 } nella versione di formato 1.0.

journal.window.import.daylio.added = { $count ->
    [one] { $count } voce aggiunta.
    [many] { $count } di voci aggiunte.
   *[other] { $count } voci aggiunte.
}

journal.window.import.daylio.choice.add = aggiungi { $sample } come voce a sé

journal.window.import.daylio.choice.edit = aggiorna { $sample } con questa voce di Daylio

journal.window.import.daylio.choice.include = includi { $sample }

journal.window.import.daylio.choice.keep = conserva la voce già presente nel tuo diario per { $sample }

journal.window.import.daylio.choice.keep.on = lascia questa voce a { $when }

journal.window.import.daylio.choice.move.to = sposta questa voce a { $when }

journal.window.import.daylio.choice.omit = lascia fuori { $sample }

journal.window.import.daylio.choice.replace = sposta { $sample } all'orario mostrato in questa anteprima.

journal.window.import.daylio.conflict = quei giorni sono cambiati. non è stato scritto nulla.

journal.window.import.daylio.days = { $count ->
    [one] { $count } giorno.
    [many] { $count } di giorni.
   *[other] { $count } giorni.
}

journal.window.import.daylio.edited = { $count ->
    [one] { $count } voce aggiornata.
    [many] { $count } di voci aggiornate.
   *[other] { $count } voci aggiornate.
}

journal.window.import.daylio.fold.ask = { $when } è successo due volte. quale intendevi?

journal.window.import.daylio.fold.earlier = quello di prima

journal.window.import.daylio.fold.later = quello di dopo

journal.window.import.daylio.interrupted = l'importazione si è fermata prima di finire. il file è ancora qui per riprovare.

journal.window.import.daylio.kept = il file originale resta nel tuo diario.

journal.window.import.daylio.moved = { $count ->
    [one] { $count } voce spostata.
    [many] { $count } di voci spostate.
   *[other] { $count } voci spostate.
}

journal.window.import.daylio.page = pagina

journal.window.import.daylio.review.add = { $count ->
    [one] { $count } voce da aggiungere.
    [many] { $count } di voci da aggiungere.
   *[other] { $count } voci da aggiungere.
}

journal.window.import.daylio.review.move = { $count ->
    [one] { $count } voce da spostare.
    [many] { $count } di voci da spostare.
   *[other] { $count } voci da spostare.
}

journal.window.import.daylio.review.omit = { $count ->
    [one] { $count } voce da lasciare fuori.
    [many] { $count } di voci da lasciare fuori.
   *[other] { $count } voci da lasciare fuori.
}

journal.window.import.daylio.review.update = { $count ->
    [one] { $count } voce da aggiornare.
    [many] { $count } di voci da aggiornare.
   *[other] { $count } voci da aggiornare.
}

journal.window.import.daylio.row.date = non è stato possibile leggere la data nella voce { $record }.

journal.window.import.daylio.row.fields = la voce { $record } ha un numero di colonne diverso dall'intestazione del CSV.

journal.window.import.daylio.row.gap = gli orologi hanno saltato l'orario nella voce { $record } nel fuso orario selezionato.

journal.window.import.daylio.row.time = non è stato possibile leggere l'ora nella voce { $record }.

journal.window.import.daylio.selection = una delle tue scelte di importazione non è più disponibile. rivedi le tue scelte e riprova.

journal.window.import.daylio.skipped = { $count ->
    [one] { $count } voce lasciata fuori.
    [many] { $count } di voci lasciate fuori.
   *[other] { $count } voci lasciate fuori.
}

journal.window.import.daylio.stale = questa anteprima non corrisponde più al tuo diario. rivedi di nuovo l'importazione.

journal.window.import.daylio.unchanged = non è stata aggiunta alcuna nuova voce.

journal.window.import.daylio.zone = fuso orario

journal.window.import.daylio.zone.unknown = il fuso orario { $zone } non è riconosciuto.

journal.window.import.drop.already.imported = già nel tuo diario.

journal.window.import.drop.analyzing = controllo di { $filename } in corso…

journal.window.import.drop.aria = rilascia i file da importare

journal.window.import.drop.choose = scegli file…

journal.window.import.drop.clear = svuota

journal.window.import.drop.confirm.cta = conferma i dettagli

journal.window.import.drop.continue.cta = continua con { $source }

journal.window.import.drop.error.generic = non è stato possibile leggere questo file. riprova.

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = rilascia i file qui

journal.window.import.drop.open.existing = apri importazione esistente

journal.window.import.drop.override.error = non è stato possibile cambiare importatore. riprova.

journal.window.import.drop.override.label = importatore sbagliato?

journal.window.import.drop.override.saving = cambio dell'importatore in corso…

journal.window.import.drop.paste = incolla testo

journal.window.import.drop.recognized = riconosciuto { $source } · { $filename }

journal.window.import.drop.review.cta = rivedi prima di importare

journal.window.import.drop.subtitle = Day One, Google Takeout, ChatGPT, PDF, audio o immagini. il tuo diario capisce di cosa si tratta.

journal.window.import.drop.sync.prompt.ics.body = puoi importare gli eventi del calendario in modo continuo dall'app di solstone su iphone, ipad o android, oppure importare questo file una volta.

journal.window.import.drop.sync.prompt.ics.heading = importare gli eventi del calendario in continuo, o importare questo file una volta?

journal.window.import.drop.sync.prompt.ics.once = importa questo file una sola volta

journal.window.import.drop.sync.prompt.ics.sync = vedi calendario in fonti

journal.window.import.guide.apple.journal.line1 = ottieni la tua esportazione di { $slot1 }

journal.window.import.guide.apple.journal.line11 = importare di nuovo la stessa esportazione salta voci, foto e registrazioni già presenti, mentre un'esportazione più recente aggiunge ciò che è nuovo o cambiato. l'esportazione non viene conservata dopo l'importazione.

journal.window.import.guide.apple.journal.line3.v2 = su iphone o ipad, apri **Impostazioni**, tocca **App**, tocca **Diario**, poi tocca **Esporta tutte le annotazioni del diario** e salva la cartella { $slot1 } in **File**.

journal.window.import.guide.apple.journal.line4.v2 = sul tuo mac, apri **Diario**, scegli **File > Esporta** e salva la cartella { $slot1 }.

journal.window.import.guide.apple.journal.line5 = comprimi la cartella { $slot1 } in un file .zip da caricare qui, oppure importa la cartella tramite l'app di solstone su iphone, ipad o mac.

journal.window.import.guide.apple.journal.line7 = prima di importare

journal.window.import.guide.apple.journal.line9 = questa importazione legge le tue voci, gli spunti, gli umori, i luoghi, le schede di allenamento, le foto e le registrazioni vocali. le registrazioni vocali vengono trascritte in secondo piano. per includere le foto HEIC, importa la cartella tramite l'app di solstone su iphone, ipad o mac, che le converte in JPEG prima che entrino nel tuo diario. caricare direttamente un .zip salta le foto HEIC e ti dice quante ne sono rimaste fuori.

journal.window.import.guide.day.one.copy = conservando l'originale salvi l'intero file { $slot1 }, incluse le voci fuori dalle date scelte.

journal.window.import.guide.day.one.export = in { $slot1 }, esporta il tuo diario come { $slot2 } e includi i contenuti multimediali che vuoi importare. lascia l'esportazione compressa.

journal.window.import.guide.day.one.review = una volta che il tuo diario ha controllato il file { $slot1 }, scegli un intervallo di date per vedere quanti giorni cambierà l'importazione.

journal.window.import.guide.daylio.export = in { $slot1 }, apri { $slot2 }, poi { $slot3 } e scegli { $slot4 }.

journal.window.import.guide.daylio.media = foto e memo vocali restano in { $slot1 }. il file { $slot2 } include le tue voci come testo.

journal.window.import.guide.daylio.share = condividi il file con l'app di solstone oppure sceglilo qui.

journal.window.import.guide.daylio.title = ottieni la tua esportazione { $slot1 }

journal.window.import.guide.linkedin.also = questa importazione include anche i tuoi articoli, le referenze, il profilo e le chat in cui hai scritto.

journal.window.import.guide.linkedin.choose = scegli l'archivio dati più grande, poi richiedilo. le scelte più piccole lasciano fuori i tuoi post, i commenti e le reazioni.

journal.window.import.guide.linkedin.discard = il tuo diario non conserva il file { $slot1 } dopo l'importazione. quello che hai scaricato può ancora contenere i tuoi messaggi e i dettagli del tuo account, quindi eliminalo quando hai finito.

journal.window.import.guide.linkedin.download = scarica il file { $slot1 } subito dopo quell'email. il link smette di funzionare dopo 72 ore.

journal.window.import.guide.linkedin.left = non include foto o video, né file inviati nei messaggi.

journal.window.import.guide.linkedin.open = su un computer, apri le impostazioni sulla privacy dei dati su { $slot1 } e cerca l'opzione per ottenere una copia dei tuoi dati.

journal.window.import.guide.linkedin.wait = { $slot1 } può inviare un'email entro pochi minuti e un'altra fino a due giorni dopo. aspetta la seconda, che contiene tutto.

journal.window.import.guide.mem.open = in { $slot1 }, su un computer, apri le impostazioni, scegli "{ $slot2 }", poi "{ $slot3 }".

journal.window.import.guide.mem.choose = scegli "{ $slot1 }" e avvia l'esportazione.

journal.window.import.guide.mem.download = quando è pronta, scarica il file { $slot1 } e importalo così com'è. non decomprimerlo.

journal.window.import.guide.mem.also = ogni nota va nel giorno in cui l'hai creata in { $slot1 }, con i nomi delle sue raccolte. le sue immagini vanno nello stesso giorno. la trascrizione di una riunione viene importata quando è nella nota o in un file di testo collegato nella nota.

journal.window.import.guide.mem.left = registrazioni, PDF e altri file non vengono ancora importati. per conservare le tue registrazioni, fai una seconda esportazione con le registrazioni audio selezionate e conserva quel file { $slot1 }.

journal.window.import.guide.mem.discard = il tuo diario elimina la sua copia del file { $slot1 } dopo l'importazione. conserva quello che hai scaricato. { $slot2 } chiude il 15 gennaio 2027 e dopo non potrai più esportare.

journal.window.import.keep.description = importa note, elenchi di controllo, allegati di Google Keep e blog di Blogger da un'esportazione di Google Takeout

journal.window.import.keep.guide = in Google Takeout, seleziona Keep, Blogger o entrambi ed esporta come ZIP. scegli lo ZIP qui per rivedere cosa arriva. per le note di Keep, puoi anche scegliere se conservare copie degli allegati.

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = scegli lo ZIP di Google Takeout

journal.window.import.link.label.browse.by.kind = sfoglia per tipo

journal.window.import.response.apple.journal.heic.skipped = { $quantity ->
    [one] 1 foto HEIC è rimasta fuori. importa la cartella tramite l'app di solstone su iphone, ipad o mac per includere le foto HEIC.
    [many] { $count } di foto HEIC sono rimaste fuori. importa la cartella tramite l'app di solstone su iphone, ipad o mac per includere le foto HEIC.
   *[other] { $count } foto HEIC sono rimaste fuori. importa la cartella tramite l'app di solstone su iphone, ipad o mac per includere le foto HEIC.
}

journal.window.import.scope.audio.video = audio o video

journal.window.import.scope.blog.export = esportazione blog

journal.window.import.scope.calendar.file = file di calendario

journal.window.import.scope.desktop.export.zip = esportazione ZIP · meglio dal computer

journal.window.import.scope.document.file = documento

journal.window.import.scope.export.csv = esportazione CSV

journal.window.import.scope.export.zip = esportazione ZIP

journal.window.import.scope.export.zip.csv = esportazione ZIP o CSV

journal.window.import.scope.export.zip.json = esportazione ZIP o JSON

journal.window.import.scope.image.file = immagine

journal.window.import.scope.local.folder = cartella locale

journal.window.import.scope.notebook.file = file di taccuino

journal.window.import.scope.paste.text = testo incollato

journal.window.import.source.apple.journal.description = importa voci, foto e registrazioni vocali da un'esportazione di { $slot1 }

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = carica { $slot1 } da iphone, ipad o mac

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.blog.description = porta post e commenti di un vecchio blog nel tuo diario

journal.window.import.source.blog.name = vecchi blog

journal.window.import.source.blog.upload.prompt = scegli l'esportazione del blog

journal.window.import.source.day.one.description = voci e allegati di un diario di { $slot1 }

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = scegli il file { $slot3 } da un'esportazione { $slot2 } di { $slot1 }

journal.window.import.source.daylio.choose = scegli il tuo file { $slot2 } di { $slot1 }

journal.window.import.source.daylio.description = importa umori, attività e note salvati in { $slot1 }

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.linkedin.description = post, commenti, collegamenti, eventi e messaggi da un'esportazione di { $slot1 }

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = scegli il file { $slot1 } dalla tua esportazione di { $slot2 }

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.description = note e immagini da un'esportazione di { $slot1 }

journal.window.import.source.mem.upload.prompt = scegli il file { $slot1 } della tua esportazione di { $slot2 }

journal.window.import.waiting.heading = in attesa della tua revisione

journal.window.import.waiting.review = rivedi

journal.window.stored.attachment.entry.numbered.audio = { $title } (registrazione { $index })

journal.window.stored.attachment.entry.numbered.pdf = { $title } (PDF { $index })

journal.window.stored.attachment.entry.numbered.video = { $title } (video { $index })

journal.window.stored.daylio.activities.line = attività in { $daylio } · { $activities }

journal.window.stored.daylio.field = { $name }: { $value }

journal.window.stored.daylio.mood.line = umore in { $daylio } · { $mood }

journal.window.stored.image.entry.numbered = { $title } (foto { $index })

journal.window.stored.image.entry.untitled = { $source } · { $date }

journal.window.import.takeoutphotos.action.cancel = annulla l'importazione
journal.window.import.takeoutphotos.action.confirm = { $quantity ->
    [one] importa 1 foto
    [many] importa { $display } di foto
   *[other] importa { $display } foto
}
journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
    [one] importa 1 foto rimanente
    [many] importa { $display } di foto rimanenti
   *[other] importa { $display } foto rimanenti
}
journal.window.import.takeoutphotos.action.finish = completa l'importazione
journal.window.import.takeoutphotos.action.tryagain = riprova
journal.window.import.takeoutphotos.action.viewimport = vedi questa importazione
journal.window.import.takeoutphotos.back = torna alle importazioni
journal.window.import.takeoutphotos.cancelled.heading = importazione annullata
journal.window.import.takeoutphotos.cancelled.nomore = non verranno importate altre foto. la tua esportazione resta dov'è.
journal.window.import.takeoutphotos.cancelled.none = non è stato aggiunto nulla al tuo diario. la tua esportazione resta dov'è.
journal.window.import.takeoutphotos.checked = { $quantity ->
    [one] 1 foto controllata direttamente nell'esportazione.
    [many] { $display } di foto controllate direttamente nell'esportazione.
   *[other] { $display } foto controllate direttamente nell'esportazione.
}
journal.window.import.takeoutphotos.confirmed.body = confermato. l'app di solstone sul tuo computer ora può importare le tue foto selezionate. torna all'app di solstone per seguire l'avanzamento. la tua esportazione resta dov'è e rimane la tua copia principale.
journal.window.import.takeoutphotos.confirmed.bodydevice = confermato. l'app di solstone su { $device } ora può importare le tue foto selezionate. torna all'app di solstone per seguire l'avanzamento. la tua esportazione resta dov'è e rimane la tua copia principale.
journal.window.import.takeoutphotos.confirmed.heading = importazione delle tue foto di Google Takeout in corso
journal.window.import.takeoutphotos.confirmed.waitingclaim = in attesa che l'app di solstone inizi a importarle.
journal.window.import.takeoutphotos.fromdevice = da { $device }
journal.window.import.takeoutphotos.heading = rivedi le foto di Google Takeout
journal.window.import.takeoutphotos.heading.finish = completa l'importazione delle foto di Google Takeout
journal.window.import.takeoutphotos.heading.resuming = conferma le foto di Google Takeout rimanenti
journal.window.import.takeoutphotos.idle.body = avvia una scansione dalla sezione "importazione" dell'app di solstone sul tuo computer, poi apri il link di revisione da lì.
journal.window.import.takeoutphotos.idle.heading = nessuna foto di Google Takeout in attesa di revisione
journal.window.import.takeoutphotos.leftout.ambiguous = data o corrispondenza poco chiara
journal.window.import.takeoutphotos.leftout.busymoments = scatti in più nei momenti più intensi
journal.window.import.takeoutphotos.leftout.footer = per ciò che viene escluso non viene conservato alcun contenuto fotografico. la tua esportazione resta intatta.
journal.window.import.takeoutphotos.leftout.localdups = copie duplicate in questa esportazione
journal.window.import.takeoutphotos.leftout.localdupsnote = copie aggiuntive nell'esportazione accorpate in locale
journal.window.import.takeoutphotos.leftout.neardups = foto quasi identiche
journal.window.import.takeoutphotos.leftout.noise = altre foto escluse
journal.window.import.takeoutphotos.leftout.other = altri elementi esclusi
journal.window.import.takeoutphotos.leftout.outsiderange = fuori dall'intervallo di date scelto
journal.window.import.takeoutphotos.leftout.rejected = nel cestino o esclusi
journal.window.import.takeoutphotos.leftout.screenshots = screenshot
journal.window.import.takeoutphotos.leftout.shared = foto condivise
journal.window.import.takeoutphotos.leftout.sharednote = foto condivise o del partner che non hai aggiunto ai preferiti
journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
    [one] 1 elemento escluso
    [many] { $display } di elementi esclusi
   *[other] { $display } elementi esclusi
}
journal.window.import.takeoutphotos.leftout.uncertain = origine o dettagli incerti
journal.window.import.takeoutphotos.leftout.undated = senza data di scatto
journal.window.import.takeoutphotos.leftout.undatednote = gli elementi senza una data di scatto affidabile restano esclusi
journal.window.import.takeoutphotos.leftout.unreadable = elementi illeggibili
journal.window.import.takeoutphotos.leftout.unsupportedformat = foto in formati non supportati
journal.window.import.takeoutphotos.leftout.unsupportedformatnote = formati diversi da JPEG e PNG, come HEIC
journal.window.import.takeoutphotos.leftout.videos = video
journal.window.import.takeoutphotos.localdups = { $quantity ->
    [one] 1 copia duplicata in questa esportazione è stata accorpata in locale.
    [many] { $display } di copie duplicate in questa esportazione sono state accorpate in locale.
   *[other] { $display } copie duplicate in questa esportazione sono state accorpate in locale.
}
journal.window.import.takeoutphotos.pinnedrange = è stato mantenuto l'intervallo di date che avevi scelto: { $range }.
journal.window.import.takeoutphotos.range.all = tutto
journal.window.import.takeoutphotos.range.allsince = tutto (da { $earliest })
journal.window.import.takeoutphotos.range.empty = nessuna foto scelta in questo intervallo di date. scegli un intervallo più ampio per importare foto.
journal.window.import.takeoutphotos.range.heading = quali date importare
journal.window.import.takeoutphotos.range.oneyear = l'ultimo anno
journal.window.import.takeoutphotos.range.sixmonths = gli ultimi 6 mesi
journal.window.import.takeoutphotos.range.thirtydays = gli ultimi 30 giorni
journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
    [one] 1 foto scelta era già stata esclusa nel tuo diario ed è rimasta esclusa.
    [many] { $display } di foto scelte erano già state escluse nel tuo diario e sono rimaste escluse.
   *[other] { $display } foto scelte erano già state escluse nel tuo diario e sono rimaste escluse.
}
journal.window.import.takeoutphotos.recap.matched = { $quantity ->
    [one] 1 foto scelta corrispondeva a una foto già nel tuo diario e resta collegata.
    [many] { $display } di foto scelte corrispondevano a foto già nel tuo diario e restano collegate.
   *[other] { $display } foto scelte corrispondevano a foto già nel tuo diario e restano collegate.
}
journal.window.import.takeoutphotos.recap.received = { $quantity ->
    [one] 1 foto è già arrivata nel tuo diario e resta lì.
    [many] { $display } di foto sono già arrivate nel tuo diario e restano lì.
   *[other] { $display } foto sono già arrivate nel tuo diario e restano lì.
}
journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
    [one] 1 foto scelta era già stata rimossa dal tuo diario ed è rimasta esclusa.
    [many] { $display } di foto scelte erano già state rimosse dal tuo diario e sono rimaste escluse.
   *[other] { $display } foto scelte erano già state rimosse dal tuo diario e sono rimaste escluse.
}
journal.window.import.takeoutphotos.resuming.lostack = tutte le foto scelte risultano già gestite nel tuo diario. conferma per completare questa importazione senza inviare altre foto.
journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
    [one] resta 1 foto da importare.
    [many] restano { $display } di foto da importare.
   *[other] restano { $display } foto da importare.
}
journal.window.import.takeoutphotos.stale.body = questa revisione potrebbe essersi conclusa, essere stata annullata o essere scaduta. avvia o ripeti una scansione dalla sezione "importazione" dell'app di solstone sul tuo computer.
journal.window.import.takeoutphotos.stale.heading = questo link di revisione non è più attivo
journal.window.import.takeoutphotos.stalenotice = questa revisione è cambiata, quindi qui sotto sono mostrati i conteggi più recenti.
journal.window.import.takeoutphotos.summary.plain = { $quantity ->
    [one] il tuo diario ha scelto 1 foto memorabile.
    [many] il tuo diario ha scelto { $display } di foto memorabili.
   *[other] il tuo diario ha scelto { $display } foto memorabili.
}
journal.window.import.takeoutphotos.summary.single = { $quantity ->
    [one] il tuo diario ha scelto 1 foto memorabile ({ $date }).
    [many] il tuo diario ha scelto { $display } di foto memorabili ({ $date }).
   *[other] il tuo diario ha scelto { $display } foto memorabili ({ $date }).
}
journal.window.import.takeoutphotos.summary.span = il tuo diario ha scelto { $display } foto memorabili (da { $earliest } a { $latest }).
journal.window.import.takeoutphotos.tgznote = gli archivi compressi TGZ richiedono un secondo passaggio di lettura in locale sul tuo computer dopo la tua conferma.
journal.window.import.takeoutphotos.thinkingnotsetup = il ragionamento non è ancora configurato. queste foto possono comunque arrivare ora e restare in attesa di essere descritte.
journal.window.import.takeoutphotos.unavailable.body = il tuo diario non supporta ancora la revisione delle foto di Google Takeout. aggiorna il tuo diario, poi avvia una scansione dalla sezione "importazione" dell'app di solstone sul tuo computer.
journal.window.import.takeoutphotos.unavailable.heading = aggiorna il tuo diario per rivedere le foto di Google Takeout
journal.window.import.takeoutphotos.units.days = { $quantity ->
    [one] 1 giorno
    [many] { $display } di giorni
   *[other] { $display } giorni
}
journal.window.import.takeoutphotos.units.gloss = ogni nuova foto viene descritta una volta, così puoi trovarla con la ricerca. quando il tuo diario trova una copia identica già presente, collega la foto all'arrivo senza aggiungere un'altra copia. i giorni meno recenti vengono elaborati in ordine cronologico inverso, dopo quelli recenti. la tua esportazione resta dov'è e rimane la tua copia principale.
journal.window.import.takeoutphotos.units.heading = cosa elaborerà questa importazione
journal.window.import.takeoutphotos.units.photos = { $quantity ->
    [one] 1 foto
    [many] { $display } di foto
   *[other] { $display } foto
}
journal.window.import.takeoutphotos.units.segments = { $quantity ->
    [one] circa 1 segmento
    [many] circa { $display } di segmenti
   *[other] circa { $display } segmenti
}
journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
    [one] circa 1 ragionamento
    [many] circa { $display } di ragionamenti
   *[other] circa { $display } ragionamenti
}
journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
    [one] 1 elemento è stato saltato perché non è stato possibile leggerlo durante la scansione.
    [many] { $display } di elementi sono stati saltati perché non è stato possibile leggerli durante la scansione.
   *[other] { $display } elementi sono stati saltati perché non è stato possibile leggerli durante la scansione.
}
journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
    [one] 1 foto in un formato non supportato è stata saltata durante la scansione.
    [many] { $display } di foto in formati non supportati sono state saltate durante la scansione.
   *[other] { $display } foto in formati non supportati sono state saltate durante la scansione.
}
journal.window.import.takeoutphotos.updateerror = non è stato possibile connettersi al tuo diario per aggiornare questa revisione. riprova.
journal.window.import.status.stage.detect = controllo del file
journal.window.import.status.stage.unknown = elaborazione
journal.window.import.strings.stage.stage = fase
journal.window.import.status.failed.line.execution = non riuscita durante l'elaborazione del file
journal.window.import.status.failed.line.publication = non riuscita durante il salvataggio nel tuo diario
journal.window.import.status.unconfirmed.line.publication = non è stato possibile confermare il salvataggio nel tuo diario
journal.window.import.status.unconfirmed.line.finalization = non è stato possibile confermare il completamento
journal.window.import.status.failed.line.timeout = tempo scaduto prima del completamento
journal.window.import.status.unconfirmed.line.timeout = tempo scaduto senza conferma
journal.window.import.status.unconfirmed.line.interrupted = interrotta prima del completamento
journal.window.import.status.unavailable.line.storage = non è stato possibile controllare lo stato salvato
journal.window.import.status.failed.line.detect = non riuscita durante il controllo del file
journal.window.import.detail.failed.lead.execution = questa importazione non è riuscita durante l'elaborazione del file.
journal.window.import.detail.failed.lead.publication = questa importazione non è riuscita durante il salvataggio nel tuo diario.
journal.window.import.detail.unconfirmed.lead.publication = il tuo diario non ha potuto confermare che il salvataggio di questa importazione sia terminato.
journal.window.import.detail.unconfirmed.lead.finalization = il tuo diario non ha potuto confermare che questa importazione sia terminata.
journal.window.import.detail.failed.lead.timeout = il tempo di questa importazione è scaduto prima che finisse.
journal.window.import.detail.unconfirmed.lead.timeout = il tempo per questa importazione è scaduto prima che il tuo diario potesse confermarne il completamento.
journal.window.import.detail.unconfirmed.lead.interrupted = questa importazione è stata interrotta prima che finisse.
journal.window.import.detail.unavailable.lead.storage = il tuo diario non ha potuto controllare lo stato salvato di questa importazione.
journal.window.import.detail.failed.lead.detect = questa importazione non è riuscita durante il controllo del file.
journal.window.import.detail.failed.lead.generic = questa importazione non è riuscita durante l'elaborazione.
journal.window.import.detail.outcome.next.execution = controlla che il file si apra normalmente e sia in un formato supportato, e controlla il tuo diario prima di importarlo di nuovo.
journal.window.import.detail.outcome.next.detect = controlla che il file si apra normalmente e sia in un formato supportato, poi prova a importarlo di nuovo.
journal.window.import.detail.outcome.next.publication.failed = controlla che il tuo diario abbia spazio libero, e controlla se è già presente qualcosa di questo file prima di importarlo di nuovo.
journal.window.import.detail.outcome.next.check.before.reimport = controlla nel tuo diario se è già presente qualcosa di questo file prima di importarlo di nuovo.
journal.window.import.detail.outcome.next.timeout = controlla nel tuo diario se è già presente qualcosa di questo file prima di riprovare.
journal.window.import.detail.outcome.next.interrupted = il tuo diario potrebbe essersi riavviato mentre questa importazione era in corso. controlla se è già presente qualcosa di questo file prima di importarlo di nuovo.
journal.window.import.detail.outcome.next.reload.or.check = ricarica questa pagina, o controlla nel tuo diario se è già presente qualcosa di questo file.
journal.window.import.detail.outcome.next.failed.generic = controlla il file e il tuo diario, poi prova a importarlo di nuovo.
journal.window.import.link.label.view.import.details = vedi i dettagli dell'importazione
journal.window.backup.history.details = informazioni su questo backup
journal.window.backup.verification.passed = nessun problema trovato nei dati controllati

journal.window.import.history.label.added = aggiunto

journal.window.backup.copy.operation.reason.labels.backup.running = un compito di backup è in esecuzione, quindi nulla è stato disattivato né eliminato. attendi che finisca, poi riprova.

journal.window.backup.copy.operation.reason.labels.teardown.not.started = non è stato possibile avviare la disattivazione e l'eliminazione del backup. il backup non è stato modificato. riprova e, se ancora non parte, chiedi aiuto.

journal.window.backup.copy.operation.reason.labels.teardown.partial = la disattivazione e l'eliminazione del backup si sono fermate a metà, quindi parte o tutto il backup potrebbe essere stato eliminato. se il backup è ancora attivo, riprova per finire. se si ferma ancora, chiedi aiuto.

journal.window.import.detail.merge.entities.created = { $quantity ->
    [one] { $count } creata
    [many] { $count } create
   *[other] { $count } create
    }

journal.window.import.detail.merge.entities.merged = { $quantity ->
    [one] { $count } unita
    [many] { $count } unite
   *[other] { $count } unite
    }

journal.window.import.detail.merge.facets.created = { $quantity ->
    [one] { $count } creata
    [many] { $count } create
   *[other] { $count } create
    }

journal.window.import.detail.merge.facets.merged = { $quantity ->
    [one] { $count } unita
    [many] { $count } unite
   *[other] { $count } unite
    }

journal.window.import.detail.merge.imports.copied = { $quantity ->
    [one] { $count } copiata
    [many] { $count } copiate
   *[other] { $count } copiate
    }

journal.window.import.detail.merge.imports.skipped = { $quantity ->
    [one] { $count } saltata
    [many] { $count } saltate
   *[other] { $count } saltate
    }

journal.window.stored.body.summary.retained.unfiled = { $quantity ->
    [one] 1 elemento aggiornato è rimasto senza faccetta.
    [many] { $count } di elementi aggiornati sono rimasti senza faccetta.
   *[other] { $count } elementi aggiornati sono rimasti senza faccetta.
    }

journal.window.stored.body.summary.strava.kept.unfiled = { $quantity ->
    [one] 1 allenamento è rimasto senza faccetta.
    [many] { $count } di allenamenti sono rimasti senza faccetta.
   *[other] { $count } allenamenti sono rimasti senza faccetta.
    }

journal.window.stored.event.rrule.nth.fri = { $position ->
    [first] il primo venerdì
    [second] il secondo venerdì
    [third] il terzo venerdì
    [fourth] il quarto venerdì
    [fifth] il quinto venerdì
   *[last] l'ultimo venerdì
    }

journal.window.stored.event.rrule.nth.mon = { $position ->
    [first] il primo lunedì
    [second] il secondo lunedì
    [third] il terzo lunedì
    [fourth] il quarto lunedì
    [fifth] il quinto lunedì
   *[last] l'ultimo lunedì
    }

journal.window.stored.event.rrule.nth.sat = { $position ->
    [first] il primo sabato
    [second] il secondo sabato
    [third] il terzo sabato
    [fourth] il quarto sabato
    [fifth] il quinto sabato
   *[last] l'ultimo sabato
    }

journal.window.stored.event.rrule.nth.sun = { $position ->
    [first] la prima domenica
    [second] la seconda domenica
    [third] la terza domenica
    [fourth] la quarta domenica
    [fifth] la quinta domenica
   *[last] l'ultima domenica
    }

journal.window.stored.event.rrule.nth.thu = { $position ->
    [first] il primo giovedì
    [second] il secondo giovedì
    [third] il terzo giovedì
    [fourth] il quarto giovedì
    [fifth] il quinto giovedì
   *[last] l'ultimo giovedì
    }

journal.window.stored.event.rrule.nth.tue = { $position ->
    [first] il primo martedì
    [second] il secondo martedì
    [third] il terzo martedì
    [fourth] il quarto martedì
    [fifth] il quinto martedì
   *[last] l'ultimo martedì
    }

journal.window.stored.event.rrule.nth.wed = { $position ->
    [first] il primo mercoledì
    [second] il secondo mercoledì
    [third] il terzo mercoledì
    [fourth] il quarto mercoledì
    [fifth] il quinto mercoledì
   *[last] l'ultimo mercoledì
    }

journal.window.stored.event.rrule.on.nth = { $base }: { $days }

journal.window.backup.copy.destination.edit.refusals.setup.cut.short = una configurazione precedente lì è stata interrotta e non può essere completata, quindi non è stato salvato nulla. usa una cartella vuota nel tuo bucket.

journal.window.backup.copy.destination.existing.action = usa questo backup

journal.window.backup.copy.destination.existing.back = inserisci un'altra destinazione

journal.window.backup.copy.destination.existing.lead = il tuo diario ha già un backup lì. se lo usi, le nuove copie vengono aggiunte a quelle già presenti.

journal.window.backup.copy.destination.existing.saved = salvato. il tuo diario ha già un backup lì, quindi ti verrà chiesto che cosa fare quando attiverai il backup.

journal.window.backup.copy.destination.existing.shared = se un'altra copia del diario su un altro computer esegue il backup lì, entrambi condividono un solo backup: disattivarlo ed eliminarlo su uno lo elimina per entrambi.

journal.window.backup.copy.destination.existing.title = usare il backup già presente?

journal.window.backup.copy.destination.in.use.saved = attivare il backup usa la destinazione salvata:

journal.window.backup.copy.destination.in.use.unsaved = salva questa destinazione prima di attivare il backup, oppure svuota questi campi per usare quella salvata:

journal.window.backup.copy.destination.in.use.unsaved.first = salva questa destinazione prima di attivare il backup.

journal.window.backup.copy.destination.reason.labels.repository.key.refused = lì c'è già un backup che la tua chiave di ripristino non può aprire. scegli un'altra destinazione.

journal.window.backup.copy.destination.reason.labels.setup.cut.short = una configurazione precedente lì è stata interrotta e non può essere completata. usa una cartella vuota nel tuo bucket.

journal.window.backup.copy.operation.reason.labels.backup.changed = qualcosa è cambiato nel backup o nel diario durante l'esecuzione, quindi questo tentativo non ha eliminato nulla. riprova.

journal.window.backup.copy.operation.reason.labels.backup.unread = il tuo diario non sa stabilire dal proprio registro che cosa il trasferimento dei contenuti multimediali abbia spostato nel backup, e non ha potuto esaminarlo per scoprirlo, quindi questo tentativo non ha eliminato nulla. riprova e, se si ferma ancora, controlla la connessione e lo spazio di archiviazione del backup.

journal.window.backup.copy.operation.reason.labels.portal.error = il portale dei servizi non ha fornito una risposta utilizzabile dal tuo diario. riprova tra poco.

journal.window.backup.copy.operation.reason.labels.restored.unconfirmed = il tuo diario è stato ripristinato, ma non è stato possibile confermare le impostazioni di backup. controlla che il backup cifrato sia attivo.

journal.window.backup.offload.restore.unreadable.file = non è stato possibile leggerlo dal backup

journal.window.backup.offload.restore.unreadable.files = { $files_quantity ->
    [one] non è stato possibile leggere { $files } file dal backup.
    [many] non è stato possibile leggere { $files } di file dal backup.
   *[other] non è stato possibile leggere { $files } file dal backup.
    }

journal.window.backup.offload.restore.unreadable.heading = non è stato possibile ripristinare tutto

journal.window.backup.offload.restore.unreadable.step = scegli "ripristina questo giorno" per riprovare. se non torna tutto, chiedi aiuto. finché non è tornato tutto, lascia il backup com'è: non disattivarlo e non cambiare la destinazione. potrebbe contenere l'unica copia di ciò che non è tornato.

journal.window.backup.response.backup.refusal.your.destination.changed.since = la destinazione del backup è cambiata da quando ti è stato chiesto, quindi non è stato attivato né salvato nulla.

journal.window.backup.response.destination.result.message.saved.without.being.checked = salvato, ma non controllato: il programma di backup non si è avviato

journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup = il tuo diario ha già un backup lì

journal.window.backup.status.check.unfinished.date.known = non si è potuto concludere, { $recorded_at }

journal.window.backup.status.check.unfinished.date.unknown = non si è potuto concludere, data sconosciuta

journal.window.backup.status.check.unfinished.weekly.date.known = non si è potuto concludere, { $recorded_at }. il tuo diario controlla di nuovo ogni settimana.

journal.window.backup.status.check.unfinished.weekly.date.unknown = non si è potuto concludere, data sconosciuta. il tuo diario controlla di nuovo ogni settimana.

journal.window.backup.status.last.attempt.completed.next.due = { $state ->
    [passed] il tuo ultimo backup è finito { $completed_at }. il prossimo era previsto { $due_at } e non è ancora finito.
   *[ahead] il tuo ultimo backup è finito { $completed_at }. il prossimo è previsto { $due_at }.
    }

journal.window.backup.status.no.message = non è stato salvato nessun messaggio di errore per questo.

journal.window.backup.status.schedule.next.due = { $state ->
    [passed] il prossimo backup era previsto { $due_at } e non è ancora finito.
   *[ahead] il prossimo backup è previsto { $due_at }.
    }

journal.window.backup.status.step.check.cannot.finish = il controllo non è riuscito a concludersi. questo non significa che il backup sia danneggiato, ma chiedi aiuto per questo.

journal.window.backup.status.step.check.computer.online = controlla che il computer del diario sia in linea. se lo è, chiedi aiuto.

journal.window.backup.status.step.check.not.explained = una versione precedente del tuo diario non ha salvato il motivo per cui questo controllo non è riuscito, quindi non dice se il backup sia danneggiato. se il prossimo controllo settimanale riesce, questo avviso scompare. se resta qui anche dopo, chiedi aiuto.

journal.window.backup.status.step.check.storage = se il tuo spazio di archiviazione o le sue credenziali sono cambiati, scegli "cambia la destinazione" in backup. per il resto, chiedi aiuto.

journal.window.backup.status.step.find.storage = controlla che il bucket e la cartella siano ancora lì. se sono stati spostati, scegli "cambia la destinazione" in backup. se non ci sono più, chiedi aiuto prima di configurarne uno nuovo.

journal.window.backup.status.step.get.help = chiedi aiuto per questo.

journal.window.backup.status.step.key.is.kept = questa chiave è tenuta dal tuo diario stesso. non è la tua chiave di ripristino, quindi non devi controllarla né sostituirla. chiedi aiuto per questo.

journal.window.backup.status.step.leave.damaged = il controllo ha trovato danni nella copia di backup. chiedi aiuto e fino ad allora lascia il backup com'è: non disattivarlo e non cambiare la destinazione. per avere una copia separata di ciò che è ancora nel diario, esportalo.

journal.window.backup.status.step.leave.replaced.storage = questo controllo riguardava lo spazio di archiviazione che usavi prima. alcuni originali meno recenti potrebbero essere solo lì, quindi lascialo com'è e chiedi aiuto per questo.

journal.window.backup.status.step.link.again = se è una vecchia copia del diario, fermala e non collegarla. altrimenti apri backup e scegli "configura il backup" per ricollegarlo. se sol pbc non conserva più il tuo vecchio backup, questo ne avvia uno nuovo. se il collegamento viene rifiutato di nuovo, chiedi aiuto.

journal.window.backup.status.step.moved.computer = se hai spostato il diario su un altro computer, qui non c'è nulla da fare. se vuoi eseguire il backup da questo computer o non conosci un'altra copia, chiedi aiuto prima di configurare di nuovo il backup.

journal.window.backup.status.step.reload = ricarica la pagina per riprovare. se resta così, chiedi aiuto.

journal.window.backup.status.step.restart.computer = riavvia il computer del tuo diario. se resta così, chiedi aiuto.

journal.window.backup.status.step.stay.online = tieni il tuo diario in linea finché un backup non finisce. se scade comunque il tempo, chiedi aiuto.

journal.window.backup.status.step.try.by.hand = scegli "fai il backup ora" in backup per riprovare. se succede di nuovo, chiedi aiuto.

journal.window.backup.status.step.turn.on.in.portal = attivalo lì e il backup riprenderà da solo. 30 giorni dopo l'interruzione del backup cifrato, sol pbc elimina il backup che conserva.

journal.window.backup.status.step.turn.on.in.portal.then.try = attivalo lì, poi scegli "fai il backup ora" in backup. 30 giorni dopo l'interruzione del backup cifrato, sol pbc elimina il backup che conserva.

journal.window.backup.status.step.wait = il tuo diario riprova da solo. se resta così, chiedi aiuto.

journal.window.backup.teardown.question.again = ciò che il tuo diario ha trovato non corrisponde a quanto hai confermato, quindi controlla di nuovo. parte di ciò che è nel backup potrebbe non esistere altrove. questo tentativo non ha eliminato nulla.

journal.window.backup.teardown.question.copies = { $files_quantity ->
    [one] il trasferimento dei contenuti multimediali ha copiato { $files } originale meno recente ({ $details }) nel backup e il tuo diario non riesce a collegarlo a una registrazione che ha ancora.
    [many] il trasferimento dei contenuti multimediali ha copiato { $files } di originali meno recenti ({ $details }) nel backup e il tuo diario non riesce a collegarli a registrazioni che ha ancora.
   *[other] il trasferimento dei contenuti multimediali ha copiato { $files } originali meno recenti ({ $details }) nel backup e il tuo diario non riesce a collegarli a registrazioni che ha ancora.
    }

journal.window.backup.teardown.question.details.day = { $size }, data di caricamento: { $date }

journal.window.backup.teardown.question.details.range = { $size }, date di caricamento: { $first } – { $last }

journal.window.backup.teardown.question.details.undated = { $size }, data di caricamento sconosciuta

journal.window.backup.teardown.question.keep = eliminare il backup elimina anche tutto questo. il tuo diario non può ripristinarlo dal backup, quindi ripristinare tutto prima non lo salverà. per conservarlo, tieni il backup. per fermare i nuovi backup senza eliminare nulla, metti invece in pausa il backup.

journal.window.backup.teardown.question.lead = parte di ciò che è nel backup potrebbe non esistere altrove, quindi il tuo diario si è fermato per chiedertelo. questo tentativo non ha eliminato nulla.

journal.window.backup.teardown.question.others = { $backups_quantity ->
    [one] lo spazio di archiviazione del backup contiene anche { $backups } backup ({ $details }) che il tuo diario non riconosce.
    [many] lo spazio di archiviazione del backup contiene anche { $backups } di backup ({ $details }) che il tuo diario non riconosce.
   *[other] lo spazio di archiviazione del backup contiene anche { $backups } backup ({ $details }) che il tuo diario non riconosce.
    }

journal.window.backup.teardown.question.size.unknown = dimensione sconosciuta

journal.window.backup.teardown.question.unlooked = il tuo diario non ha potuto controllare tutto il backup, quindi potrebbero esserci cose di cui non sa nulla.

journal.window.export.offload.unconfirmed.body = { $size } di registrazioni trasferite non sono in questo diario e non saranno in questo ZIP. il tuo diario non può confermare che il backup possa ripristinarle. prima di dismettere questo diario, apri backup e prova a ripristinarle.

journal.window.export.offload.unconfirmed.title = non è stato possibile confermare che il backup possa ripristinare { $days } di registrazioni meno recenti

journal.window.export.ready.meta.dated = { $mode } · { $size } · preparata { $day } alle { $time }

journal.window.export.sized.counting.again = conteggio: { $measured_at } · { $days } · { $files }. nuovo conteggio in corso.

journal.window.export.sized.on.date = conteggio: { $measured_at } · { $days } · { $files }

journal.window.import.removal.receipt.erase.when.many = { $when ->
    [today] vengono cancellate oggi, a meno che tu non le recuperi.
    [tomorrow] vengono cancellate domani, a meno che tu non le recuperi.
   *[date] vengono cancellate { $erase_day }, a meno che tu non le recuperi.
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
    [today] viene cancellata oggi, a meno che tu non la recuperi.
    [tomorrow] viene cancellata domani, a meno che tu non la recuperi.
   *[date] viene cancellata { $erase_day }, a meno che tu non la recuperi.
    }

journal.window.backup.copy.destination.edit.refusals.access = il tuo spazio di archiviazione ha rifiutato l'accesso, quindi non è stato salvato niente. controlla il nome del bucket e che queste credenziali possano leggere, scrivere ed eliminare lì.

journal.window.backup.copy.destination.edit.refusals.backup.key.refused = il tuo spazio di archiviazione ha accettato queste credenziali, ma la chiave del tuo diario non ha potuto aprire il backup lì, quindi non è stato salvato niente. chiedi aiuto per questo.

journal.window.backup.copy.destination.reason.labels.access = il tuo spazio di archiviazione ha rifiutato l'accesso. controlla il nome del bucket e che queste credenziali possano leggere, scrivere ed eliminare lì.

journal.window.backup.copy.destination.reason.labels.credentials.refused = la destinazione ha rifiutato le credenziali. controllale e riprova.

journal.window.backup.copy.management.rotate.failed.changing = la sostituzione della chiave di ripristino non è finita. scegli "vedi la chiave di ripristino", salva la nuova chiave e tieni anche quella vecchia. sostituisci di nuovo la chiave per finire con la stessa nuova chiave. se non funziona, chiedi aiuto.

journal.window.backup.copy.management.rotate.failed.replaced = scegli "vedi la chiave di ripristino" e salva quella mostrata. ora è la tua chiave e può ripristinare il tuo diario al termine di un backup fatto con essa.

journal.window.backup.copy.management.rotate.failed.unchanged = la tua chiave di ripristino non è stata sostituita. tieni quella che hai salvato.

journal.window.backup.copy.management.status.labels.last.prune.failed = non completata

journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed = il tuo diario non ha potuto aprire il backup.

journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive = il backup cifrato non è attivo nel portale dei servizi, quindi il ripristino multimediale si è fermato.

journal.window.backup.copy.offload.restore.reason.labels.segment.identity = il tuo diario non ha potuto far corrispondere alcuni file a una delle sue registrazioni, quindi non sono stati ripristinati.

journal.window.backup.copy.operation.reason.labels.backup.setup.changed = la configurazione del backup è cambiata prima che finisse la sostituzione della chiave di ripristino, quindi sostituire di nuovo la chiave non può completare l'operazione. scegli "vedi la chiave di ripristino", salva la nuova chiave e tieni anche quella vecchia. poi chiedi aiuto.

journal.window.backup.copy.operation.reason.labels.destination.changed = le impostazioni del backup sono cambiate mentre l'operazione era in corso, quindi si è fermata. riprova.

journal.window.backup.copy.operation.reason.labels.journal.busy = un'altra modifica al tuo diario è ancora in corso. riprova tra poco.

journal.window.backup.copy.operation.reason.labels.pds.recovery.bound = la tua chiave di ripristino non si può sostituire perché il server di dati personali del tuo diario dipende da essa.

journal.window.backup.copy.operation.reason.labels.recovery.key.refused = la chiave di ripristino del tuo diario non apre questo backup, quindi non si può sostituire qui. chiedi aiuto per questo.

journal.window.backup.copy.operation.reason.labels.teardown.unknown = il tuo diario non sa a che punto sia arrivata la disattivazione, quindi parte o tutto il backup potrebbe essere stato eliminato. riavvia il diario, poi apri di nuovo backup. se il backup è ancora attivo, riprova per finire.

journal.window.backup.offload.restore.step.again = non è stato rimosso nulla dal tuo backup. riprova e, se succede di nuovo, chiedi aiuto.

journal.window.backup.offload.restore.step.conflict = se il file nel tuo diario non è quello che vuoi, chiedi aiuto. fino ad allora, lascia il backup com'è.

journal.window.backup.offload.restore.step.keep = chiedi aiuto per questo. fino ad allora, lascia il backup com'è: non disattivarlo e non cambiare la sua destinazione. potrebbe contenere l'unica copia di ciò che non è tornato.

journal.window.backup.offload.restore.step.online = non è stato rimosso nulla dal tuo backup. controlla che il computer del diario sia in linea, poi riprova. se succede di nuovo, chiedi aiuto.

journal.window.backup.offload.restore.step.portal = attivalo lì, poi riprova. 30 giorni dopo l'interruzione del backup cifrato, sol pbc elimina il backup che conserva.

journal.window.backup.offload.restore.step.restart = non è stato rimosso nulla dal tuo backup. riavvia il diario, poi riprova. se succede di nuovo, chiedi aiuto.

journal.window.backup.offload.restore.step.space = non è stato rimosso nulla dal tuo backup. libera spazio sul computer del diario, poi riprova. se succede di nuovo, chiedi aiuto.

journal.window.backup.offload.stopped.step.daily = non rimuoverà un originale finché la sua copia nel backup non è stata controllata. ci riprova ogni giorno. se persiste, chiedi aiuto.

journal.window.backup.offload.stopped.step.once = non rimuoverà un originale finché la sua copia nel backup non è stata controllata. chiedi aiuto se succede di nuovo.

journal.window.backup.response.destination.result.message.the.destination.refused.access = la destinazione ha rifiutato l'accesso

journal.window.backup.restored.aside = { $files_quantity ->
    [one] il ripristino del tuo diario ha messo da parte { $files } file, senza poterlo far corrispondere a una registrazione. potrebbe essere una registrazione che vuoi riavere, o una copia di qualcosa che hai cancellato da allora.
    [many] il ripristino del tuo diario ha messo da parte { $files } di file, senza poterli far corrispondere a una registrazione. potrebbero essere registrazioni che vuoi riavere, o copie di qualcosa che hai cancellato da allora.
   *[other] il ripristino del tuo diario ha messo da parte { $files } file, senza poterli far corrispondere a una registrazione. potrebbero essere registrazioni che vuoi riavere, o copie di qualcosa che hai cancellato da allora.
}

journal.window.backup.restored.aside.step = { $files_quantity ->
    [one] chiedi aiuto per rimetterlo a posto o rimuoverlo.
    [many] chiedi aiuto per rimetterli a posto o rimuoverli.
   *[other] chiedi aiuto per rimetterli a posto o rimuoverli.
}

journal.window.backup.restored.aside.stored = { $files_quantity ->
    [one] anche lo spazio di archiviazione del tuo backup potrebbe ancora conservarlo.
    [many] anche lo spazio di archiviazione del tuo backup potrebbe ancora conservarli.
   *[other] anche lo spazio di archiviazione del tuo backup potrebbe ancora conservarli.
}

journal.window.backup.restored.hide = nascondi

journal.window.backup.restored.untold = { $files_quantity ->
    [one] quando il tuo diario è stato ripristinato, { $files } file non è tornato e il tuo diario non può sapere se è stato rimosso di proposito. chiedi aiuto per cercarlo e conserva lo spazio di archiviazione del tuo backup finché qualcuno non ti avrà aiutato a cercarlo: potrebbe essere ancora lì.
    [many] quando il tuo diario è stato ripristinato, { $files } di file non sono tornati e il tuo diario non può sapere se siano stati rimossi di proposito. chiedi aiuto per cercarli e conserva lo spazio di archiviazione del tuo backup finché qualcuno non ti avrà aiutato a cercarli: potrebbero essere ancora lì.
   *[other] quando il tuo diario è stato ripristinato, { $files } file non sono tornati e il tuo diario non può sapere se siano stati rimossi di proposito. chiedi aiuto per cercarli e conserva lo spazio di archiviazione del tuo backup finché qualcuno non ti avrà aiutato a cercarli: potrebbero essere ancora lì.
}

journal.window.backup.restored.untold.unknown = quando il tuo diario è stato ripristinato, non ha potuto controllare se mancano file. chiedi aiuto per cercare eventuali file mancanti e conserva lo spazio di archiviazione del tuo backup finché qualcuno non ti avrà aiutato a cercare: potrebbero essere ancora lì.

journal.window.export.err.busy.body = un'altra copia è già in preparazione o in scaricamento. riprova quando finisce.

journal.window.export.err.busy.title = un'altra copia è in corso

journal.window.export.err.download.body = lo ZIP preparato non c'è più o non si può leggere. prepara una nuova copia e, se succede di nuovo, chiedi aiuto.

journal.window.export.err.download.title = non è stato possibile scaricare la copia

journal.window.import.consent.removal.never.started.many = non sono mai partite, quindi non hanno portato niente nel tuo diario.

journal.window.import.consent.removal.never.started.one = non è mai partita, quindi non ha portato niente nel tuo diario.

journal.window.import.consent.removal.never.started.own.erase = questo cancella ogni file originale conservato da ciascuna importazione e la sua riga nella cronologia delle importazioni.

journal.window.import.consent.removal.never.started.own.move = questo sposta ogni file originale conservato da ciascuna importazione e la sua riga nella cronologia delle importazioni.

journal.window.import.detail.audio.gap.part = da { $start } a { $end } nella registrazione

journal.window.import.detail.audio.gap.recording = da { $start } a { $end } nella registrazione ({ $recorded })

journal.window.import.detail.audio.gap.said = { $quantity ->
    [one] non è stato possibile leggere parte di una registrazione, quindi non è nel tuo diario. il resto della registrazione c'è.
    [many] non è stato possibile leggere parti di { $count } di registrazioni, quindi non sono nel tuo diario. il resto di ciascuna c'è.
   *[other] non è stato possibile leggere parti di { $count } registrazioni, quindi non sono nel tuo diario. il resto di ciascuna c'è.
}

journal.window.import.detail.audio.gap.step.app = se l'originale è ancora in { $app }, riproducilo lì per controllare cosa manca. il tuo diario non riproverà.

journal.window.import.detail.audio.gap.step.file = se hai ancora l'originale, riproducilo per controllare cosa manca. il tuo diario non riproverà.

journal.window.import.detail.details.label = dettagli

journal.window.import.history.count.imports = { $import_quantity ->
    [one] { $imports } importazione
    [many] { $imports } di importazioni
   *[other] { $imports } importazioni
}

journal.window.import.import.delete.copy.waits.erase = questo non è stato cancellato perché è ancora in corso un'importazione o un'altra eliminazione. riprova quando finisce.

journal.window.import.import.delete.copy.waits.move = questo non è stato spostato perché è ancora in corso un'importazione o un'altra eliminazione. riprova quando finisce.

journal.window.import.removal.date.added = aggiunto { $day }

journal.window.import.import.delete.copy.originals.go.many = i contenuti multimediali originali dei loro segmenti nel cestino vengono cancellati con queste importazioni.

journal.window.import.import.delete.copy.originals.go.one = i contenuti multimediali originali dei suoi segmenti nel cestino vengono cancellati con questa importazione.

journal.window.import.import.delete.copy.originals.stay.many = gli originali danneggiati dei loro segmenti restano nel cestino fino alla data di cancellazione. una volta cancellate le importazioni, non puoi più recuperarli.

journal.window.import.import.delete.copy.originals.stay.one = gli originali danneggiati dei suoi segmenti restano nel cestino fino alla data di cancellazione. una volta cancellata l'importazione, non puoi più recuperarli.

journal.window.import.import.delete.copy.shared.note = questa importazione è rimasta perché il registro del tuo diario per la sua voce di { $day } alle { $time } è danneggiato. quella voce, condivisa con un'altra importazione, potrebbe essere l'unica copia rimasta. elimina quella voce nella vista ricordi, poi riprova.

journal.window.import.leave.file.question = il file che hai scelto non è stato importato. se esci ora, dovrai sceglierlo di nuovo. abbandonare comunque?

journal.window.backup.offload.storage.elsewhere = il tuo diario ha eseguito il backup di alcune registrazioni di { $dates } in uno spazio di archiviazione precedente. conserva quello spazio di archiviazione. se puoi tornarci, puoi provare a ripristinare lì quelle registrazioni.

journal.window.backup.offload.storage.restore = il tuo diario proverà a ripristinare le registrazioni presenti nel backup che usa ora.

journal.window.backup.offload.storage.skipped = alcune registrazioni di cui il tuo diario ha eseguito il backup in uno spazio di archiviazione precedente non sono tornate.

journal.window.backup.offload.storage.unknown = il tuo diario non sa quale backup contenga alcune registrazioni di { $dates }. conserva ogni spazio di archiviazione di backup precedente finché non lo sai.

journal.window.backup.offload.storage.elsewhere.days = { $days_quantity ->
    [one] il tuo diario ha eseguito il backup di alcune registrazioni di { $days } giorno in uno spazio di archiviazione precedente. conserva quello spazio di archiviazione. se puoi tornarci, puoi provare a ripristinare lì quelle registrazioni.
    [many] il tuo diario ha eseguito il backup di alcune registrazioni di { $days } di giorni diversi in uno spazio di archiviazione precedente. conserva quello spazio di archiviazione. se puoi tornarci, puoi provare a ripristinare lì quelle registrazioni.
   *[other] il tuo diario ha eseguito il backup di alcune registrazioni di { $days } giorni diversi in uno spazio di archiviazione precedente. conserva quello spazio di archiviazione. se puoi tornarci, puoi provare a ripristinare lì quelle registrazioni.
}

journal.window.backup.offload.storage.unknown.days = { $days_quantity ->
    [one] il tuo diario non sa quale backup contenga alcune registrazioni di { $days } giorno. conserva ogni spazio di archiviazione di backup precedente finché non lo sai.
    [many] il tuo diario non sa quale backup contenga alcune registrazioni di { $days } di giorni diversi. conserva ogni spazio di archiviazione di backup precedente finché non lo sai.
   *[other] il tuo diario non sa quale backup contenga alcune registrazioni di { $days } giorni diversi. conserva ogni spazio di archiviazione di backup precedente finché non lo sai.
}

journal.window.import.ox.detail.document.choice = questo file non è un'esportazione riconosciuta dal tuo diario. puoi comunque importarlo come documento per leggerlo e cercarvi dentro.

journal.window.backup.linked.chronicle = il backup si è interrotto perché chronicle è una cartella collegata. il backup non può includerne i contenuti.

journal.window.backup.linked.folders = l'ultimo backup ha salvato i collegamenti a queste cartelle, ma ha lasciato fuori i loro contenuti: { $folders }

journal.window.import.detail.merge.choices.hidden = luoghi o nomi che hai nascosto nell'archivio compresso sono nascosti anche qui.

journal.window.backup.copy.action.labels.confirm.key = conferma la chiave

journal.window.backup.copy.management.rotate.confirm.leak = chi ha già aperto o copiato il tuo backup può ancora leggere ciò che ha copiato. se riesce anche ad accedere al luogo in cui è archiviato, può leggere il resto e ogni backup successivo, e potrebbe riuscire a eliminare tutto.

journal.window.backup.copy.management.rotate.confirm.leak.hosted = chiunque possa accedere al portale dei servizi come te può raggiungere il luogo in cui è archiviato il tuo backup. se qualcun altro potesse farlo, bloccagli l'accesso lì prima di sostituire la chiave. assicurati che solo tu possa aprire la tua email, perché i codici di accesso arrivano lì. poi rimuovi qualsiasi email o passkey nel portale dei servizi che non sia tua ed esci da ogni altro dispositivo. se non riesci a rimuoverne una, sostituisci comunque la chiave e chiedi aiuto. ora sostituisci la chiave, anche se lo hai già fatto prima di questi passaggi. chi ha già aperto il tuo backup potrebbe ancora, per un massimo di altri tre giorni, riuscire a raggiungere il luogo in cui è archiviato e potrebbe trovare la nuova chiave nel prossimo backup. se è possibile che qualcuno lo abbia aperto, sostituisci la chiave ancora una volta dopo tre giorni.

journal.window.backup.copy.management.rotate.confirm.leak.own = per impedirgli di accedere al tuo spazio di archiviazione, prima finisci di sostituire la chiave e salva quella nuova. poi crea nuove credenziali presso il tuo fornitore di archiviazione, inseriscile qui con "cambia la destinazione" ed elimina subito quelle vecchie lì.

journal.window.backup.copy.management.rotate.confirm.leak.title = se qualcun altro potesse avere la tua vecchia chiave, sostituirla potrebbe non bastare

journal.window.backup.copy.management.rotate.confirm.leak.wait = finisci prima questo. una volta fatto, potrai leggere qui come impedire a qualcuno di accedere al tuo spazio di archiviazione.

journal.window.backup.copy.management.rotate.failed.left = la tua chiave di ripristino non è stata sostituita perché la configurazione del tuo backup è cambiata o non è stato possibile controllarla. scegli di nuovo "sostituisci la chiave di ripristino" e leggi prima cosa dice. se succede di nuovo, chiedi aiuto.

journal.window.backup.copy.management.rotate.left.at = un cambio di chiave non è mai terminato nel tuo spazio di archiviazione precedente, "{ $where }".

journal.window.backup.copy.management.rotate.left.body = puoi sostituire la chiave qui. se il tuo backup precedente esiste ancora, a quel punto il tuo diario lo abbandona: non potrà più usare quel backup, la nuova chiave non lo aprirà e chi ha una vecchia chiave potrebbe ancora farlo. se è possibile che tu ne abbia ancora bisogno, chiedi prima aiuto.

journal.window.backup.copy.management.rotate.left.earlier = un cambio di chiave non è mai terminato nel tuo spazio di archiviazione precedente.

journal.window.backup.copy.management.rotate.left.hosted = un cambio di chiave non è mai terminato nel tuo backup cifrato precedente, gestito da sol pbc.

journal.window.backup.copy.management.rotate.left.refused = il tuo diario non può eseguire il backup su questo spazio di archiviazione, quindi non è stato salvato nulla. questo spazio potrebbe contenere un backup che richiede una chiave di ripristino precedente, oppure non è stato possibile controllarlo. riprova o scegli un altro bucket o un'altra cartella. se non funziona, chiedi aiuto.

journal.window.backup.copy.management.rotate.left.refused.enable = il tuo diario non può eseguire il backup su questo spazio di archiviazione. questo spazio contiene un backup che il tuo diario ha abbandonato quando hai sostituito la chiave di ripristino. scegli un altro bucket o un'altra cartella.

journal.window.backup.copy.management.rotate.left.refused.hosted = il tuo diario non può tornare al tuo backup cifrato precedente, gestito da sol pbc, oppure non è stato possibile controllarlo. riprova e, se non funziona, chiedi aiuto.
