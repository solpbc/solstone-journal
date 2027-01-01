journal.window.entities.accessible.label.dismiss = ignora

journal.window.entities.accessible.name.close = chiudi

journal.window.entities.accessible.name.entity.folders = cartelle delle entità

journal.window.entities.accessible.name.search.detected.entities = cerca le entità rilevate

journal.window.entities.accessible.name.search.entities = cerca le entità

journal.window.entities.accessible.name.search.entity.cards = cerca le schede delle entità

journal.window.entities.accessible.name.sort.entities = ordina le entità

journal.window.entities.button.detail.reattach = aggiungi di nuovo

journal.window.entities.button.label.attach.to.facet = associa alla faccetta

journal.window.entities.button.label.cancel = annulla

journal.window.entities.button.label.detach = tieni fuori

journal.window.entities.button.label.hide = nascondi

journal.window.entities.button.label.next = avanti

journal.window.entities.button.label.previous = precedente

journal.window.entities.button.label.save.changes = salva le modifiche

journal.window.entities.column.heading.description = descrizione

journal.window.entities.column.heading.name = nome

journal.window.entities.connections.calendar.last.day = { $day }

journal.window.entities.connections.evidence.show.more = { $shown_quantity ->
    [one] visualizzati: { $shown } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }. mostra altro
    [many] visualizzati: { $shown } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }. mostra altro
   *[other] visualizzati: { $shown } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }. mostra altro
    }

journal.window.entities.connections.row.attendance = { $total_quantity ->
    [one] 1 evento insieme · { $day }
    [many] { $total } di eventi insieme · { $day }
   *[other] { $total } eventi insieme · { $day }
    }

journal.window.entities.connections.row.direct = { $total_quantity ->
        [one] 1 elemento · { $day }
        [many] { $total } di elementi · { $day }
        *[other] { $total } elementi · { $day }
    }

journal.window.entities.connections.summary = { $direct_quantity ->
    [one] { $direct } con prova diretta · { $shared_quantity ->
        [one] { $shared }
        [many] { $shared }
       *[other] { $shared }
    } solo da eventi condivisi
    [many] { $direct } con prova diretta · { $shared_quantity ->
        [one] { $shared }
        [many] { $shared }
       *[other] { $shared }
    } solo da eventi condivisi
   *[other] { $direct } con prova diretta · { $shared_quantity ->
        [one] { $shared }
        [many] { $shared }
       *[other] { $shared }
    } solo da eventi condivisi
    }

journal.window.entities.connections.summary.with.calendar = { $direct_quantity ->
    [one] { $direct } con prova diretta · { $shared_quantity ->
        [one] { $shared }
        [many] { $shared }
       *[other] { $shared }
    } solo da eventi condivisi · { $calendar_quantity ->
        [one] { $calendar }
        [many] { $calendar }
       *[other] { $calendar }
    } solo dal tuo calendario
    [many] { $direct } con prova diretta · { $shared_quantity ->
        [one] { $shared }
        [many] { $shared }
       *[other] { $shared }
    } solo da eventi condivisi · { $calendar_quantity ->
        [one] { $calendar }
        [many] { $calendar }
       *[other] { $calendar }
    } solo dal tuo calendario
   *[other] { $direct } con prova diretta · { $shared_quantity ->
        [one] { $shared }
        [many] { $shared }
       *[other] { $shared }
    } solo da eventi condivisi · { $calendar_quantity ->
        [one] { $calendar }
        [many] { $calendar }
       *[other] { $calendar }
    } solo dal tuo calendario
    }

journal.window.entities.connections.you.calendar.latest = solo sul tuo calendario · più recente: { $day }

journal.window.entities.copy.cards.empty = ancora nessuna entità in questa faccetta. segna con una stella ciò che vuoi tenere qui sotto, o aggiungine una tu.

journal.window.entities.copy.conn.ambiguous = potrebbe corrispondere a più di un'entità.

journal.window.entities.copy.conn.calendar.only = solo calendario

journal.window.entities.copy.conn.empty = ancora nessuna connessione conservata. compaiono quando questa entità compare con qualcuno o qualcos'altro.

journal.window.entities.copy.conn.events.only = solo eventi

journal.window.entities.copy.conn.evidence.caption = gli elementi alla base di questa connessione: prove, senza conclusioni

journal.window.entities.copy.conn.evidence.failed = non è stato possibile caricare questi elementi. riprova.

journal.window.entities.copy.conn.evidence.more = visualizzati: { $slot1 } di { $slot2 }. mostra altro

journal.window.entities.copy.conn.evidence.view.entity = vedi l'entità →

journal.window.entities.copy.conn.horizon = le connessioni per il tempo passato nello stesso luogo risalgono solo fino a { $slot1 }. i giorni precedenti ({ $slot2 }) restano nel tuo diario; mancano ancora le connessioni.

journal.window.entities.copy.conn.horizon.one = le connessioni per il tempo passato nello stesso luogo risalgono solo fino a { $slot1 }. un giorno precedente resta nel tuo diario; mancano ancora le connessioni.

journal.window.entities.copy.conn.index.action = controlla lo stato del sistema →

journal.window.entities.copy.conn.index.unavailable = le connessioni non sono disponibili in questo momento.

journal.window.entities.copy.conn.kind.chip.words.mentioned = menzioni

journal.window.entities.copy.conn.kind.words.attended.with = eventi

journal.window.entities.copy.conn.kind.words.co.present = nello stesso luogo

journal.window.entities.copy.conn.kind.words.created = creato

journal.window.entities.copy.conn.kind.words.family.of = famiglia

journal.window.entities.copy.conn.kind.words.knows = conosce

journal.window.entities.copy.conn.kind.words.mentioned = menzione

journal.window.entities.copy.conn.kind.words.messaged.with = messaggio

journal.window.entities.copy.conn.kind.words.other = in relazione

journal.window.entities.copy.conn.kind.words.party.of = figura come parte

journal.window.entities.copy.conn.kind.words.reports.to = fa capo a

journal.window.entities.copy.conn.kind.words.scheduled.with = in programma

journal.window.entities.copy.conn.kind.words.spoke.with = parlato

journal.window.entities.copy.conn.kind.words.uses = usa

journal.window.entities.copy.conn.kind.words.works.at = lavora presso

journal.window.entities.copy.conn.kind.words.works.with = lavora con

journal.window.entities.copy.conn.label.fallbacks.co.present = tempo nello stesso luogo

journal.window.entities.copy.conn.label.fallbacks.mentioned = se ne è parlato

journal.window.entities.copy.conn.label.fallbacks.spoke.with = una conversazione

journal.window.entities.copy.conn.load.failed = non è stato possibile caricare le connessioni. riprova.

journal.window.entities.copy.conn.row.meta = { $slot1 } momenti · { $slot2 }

journal.window.entities.copy.conn.row.meta.attendance = { $slot1 } eventi insieme · { $slot2 }

journal.window.entities.copy.conn.row.meta.one = 1 momento · { $slot1 }

journal.window.entities.copy.conn.row.meta.one.attendance = 1 evento insieme · { $slot1 }

journal.window.entities.copy.conn.row.meta.scheduled = { $slot1 }

journal.window.entities.copy.conn.source.words.calendar = eventi del calendario

journal.window.entities.copy.conn.source.words.co.presence = momenti condivisi

journal.window.entities.copy.conn.source.words.document = documenti

journal.window.entities.copy.conn.source.words.event.legacy = eventi del calendario più vecchi

journal.window.entities.copy.conn.source.words.mention = conversazione

journal.window.entities.copy.conn.source.words.messaging = messaggi

journal.window.entities.copy.conn.source.words.participation = voci di attività

journal.window.entities.copy.conn.source.words.speaker = conversazione

journal.window.entities.copy.conn.summary = { $slot1 } con prova diretta · { $slot2 } solo da eventi condivisi

journal.window.entities.copy.conn.summary.calendar = { $slot1 } solo dal tuo calendario

journal.window.entities.copy.conn.with.you.eyebrow = con te

journal.window.entities.copy.conn.with.you.failed = non è stato possibile controllare la tua cronologia con questa entità proprio ora.

journal.window.entities.copy.conn.with.you.toggle = vedi gli elementi ›

journal.window.entities.copy.detach.confirm = tenere { $slot1 } fuori da { $slot2 }? resta nel tuo diario e puoi aggiungerla di nuovo quando vuoi.

journal.window.entities.copy.detach.done = tenuta fuori da { $slot1 }. { $slot2 } è ancora nel tuo diario.

journal.window.entities.copy.detach.find.action = trova nel tuo diario →

journal.window.entities.copy.detach.reattach.action = aggiungi di nuovo →

journal.window.entities.copy.detected.all.hidden = tutto ciò che è stato rilevato qui di recente è nascosto.

journal.window.entities.copy.detected.empty = qui non c'è ancora niente. vedrai persone, luoghi e cose man mano che aggiungi contenuti al tuo diario.

journal.window.entities.copy.detected.hidden.badge = nascosto

journal.window.entities.copy.detected.hidden.count = { $slot1 } nomi nascosti in { $slot2 }

journal.window.entities.copy.detected.hidden.count.one = 1 nome nascosto in { $slot1 }

journal.window.entities.copy.detected.hidden.heading = nascosti in { $slot1 }

journal.window.entities.copy.detected.hidden.last = ultimo rilevamento { $slot1 }

journal.window.entities.copy.detected.hidden.lede = un nome nascosto resta nel tuo diario e rimane nascosto, anche se ricompare più volte. i rilevamenti del nome qui spariscono dalla ricerca e sono inaccessibili agli agenti connessi. il diario non aggiunge il nome a questa faccetta.

journal.window.entities.copy.detected.hidden.show = mostra i nascosti

journal.window.entities.copy.detected.hidden.stop.show = smetti di mostrare i nascosti

journal.window.entities.copy.detected.hide.action = nascondi { $slot1 } in { $slot2 }

journal.window.entities.copy.detected.hide.done = il nome { $slot1 } è nascosto in { $slot2 }.

journal.window.entities.copy.detected.hide.done.detail = il nome resta nascosto, anche se ricompare più volte.

journal.window.entities.copy.detected.hide.failed = non è stato possibile nascondere { $slot1 }. niente è cambiato.

journal.window.entities.copy.detected.hide.no.search = ricerca e agenti connessi potrebbero ancora trovare rilevamenti del nome in questa faccetta.

journal.window.entities.copy.detected.hide.try.again = riprova

journal.window.entities.copy.detected.still.hidden = { $slot1 } corrisponde ancora a { $slot2 }, un'entità nascosta.

journal.window.entities.copy.detected.still.hidden.open = apri { $slot1 }

journal.window.entities.copy.detected.unhide = mostra di nuovo

journal.window.entities.copy.detected.unhide.failed = non è stato possibile mostrare di nuovo { $slot1 }. niente è cambiato.

journal.window.entities.copy.detected.unreadable = qui non si vedono i rilevamenti. il tuo diario non ha potuto leggere quali nomi hai nascosto in questa faccetta.

journal.window.entities.copy.faces.busy = il tuo diario è occupato con i dati dei volti in questo momento, quindi niente è cambiato.

journal.window.entities.copy.faces.change = cambia la foto del profilo

journal.window.entities.copy.faces.changed = è cambiato da quando è stata caricata la pagina, quindi non è stato annullato.

journal.window.entities.copy.faces.chosen.alt = foto del profilo di { $slot1 }

journal.window.entities.copy.faces.confirmed.lede = hai scelto questa foto del profilo per { $slot1 }.

journal.window.entities.copy.faces.disabled = i suggerimenti per la foto del profilo sono disattivati, quindi niente è cambiato.

journal.window.entities.copy.faces.dismissed.lede = hai scelto di lasciare { $slot1 } senza foto del profilo. altri volti che potrebbero essere { $slot2 } potrebbero apparire qui.

journal.window.entities.copy.faces.done.chosen = foto del profilo salvata per { $slot1 }.

journal.window.entities.copy.faces.done.dismissed = nessuna foto del profilo per { $slot1 }.

journal.window.entities.copy.faces.done.rejected = ok, quello non è { $slot1 }.

journal.window.entities.copy.faces.face.alt = un volto da una riunione il { $slot1 } che potrebbe essere { $slot2 }

journal.window.entities.copy.faces.facet.hint = scegli una foto del profilo per { $slot1 }

journal.window.entities.copy.faces.failed = non è stato salvato.

journal.window.entities.copy.faces.from.day = da una riunione il { $slot1 }

journal.window.entities.copy.faces.gone = quel volto non è più disponibile.

journal.window.entities.copy.faces.heading = foto del profilo

journal.window.entities.copy.faces.load.failed = non è stato possibile caricare questi volti.

journal.window.entities.copy.faces.merge.reason = i volti delle tue riunioni suggeriscono che potrebbero essere la stessa persona.

journal.window.entities.copy.faces.none = nessuno di questi

journal.window.entities.copy.faces.not.them = non { $slot1 }

journal.window.entities.copy.faces.possible.lede = questi volti delle tue riunioni potrebbero essere { $slot1 }. nessuno viene usato finché non ne scegli uno.

journal.window.entities.copy.faces.possible.title = scegli una foto del profilo per { $slot1 }

journal.window.entities.copy.faces.refresh = aggiorna

journal.window.entities.copy.faces.remove = non usare una foto del profilo

journal.window.entities.copy.faces.retry = riprova

journal.window.entities.copy.faces.see.others = scegline uno diverso

journal.window.entities.copy.faces.settings.link = attivali nelle impostazioni

journal.window.entities.copy.faces.show.again = annulla

journal.window.entities.copy.faces.source.anchored = accanto al suo nome

journal.window.entities.copy.faces.source.box = nel suo riquadro video

journal.window.entities.copy.faces.stale = è cambiato da quando è stata caricata la pagina, quindi non è stato salvato niente.

journal.window.entities.copy.faces.suggested.badge = suggerito

journal.window.entities.copy.faces.suggested.lede = il tuo diario ha scelto questo volto dalle tue registrazioni delle riunioni. è solo un suggerimento finché non dici di sì.

journal.window.entities.copy.faces.suggested.title = questo è { $slot1 }?

journal.window.entities.copy.faces.unconfirmed.alt = un volto da una riunione che potrebbe essere { $slot1 }, non confermato

journal.window.entities.copy.faces.unconfirmed.badge = non confermato

journal.window.entities.copy.faces.undo = annulla

journal.window.entities.copy.faces.undone = annullato.

journal.window.entities.copy.faces.use = usa questa foto del profilo

journal.window.entities.copy.faces.yes = sì, usa questa foto del profilo

journal.window.entities.copy.grid.clear.range = azzera l'intervallo

journal.window.entities.copy.grid.day.one = giorno

journal.window.entities.copy.grid.day.other = giorni

journal.window.entities.copy.grid.default.day = giorno più recente: { $slot1 }

journal.window.entities.copy.grid.lede = { $slot1 } { $slot2 } su { $slot3 } { $slot4 }

journal.window.entities.copy.grid.range = { $slot1 } – { $slot2 }

journal.window.entities.copy.grid.show.all = mostra tutte le { $slot2 } ({ $slot1 })

journal.window.entities.copy.grid.title = note nel tempo

journal.window.entities.copy.grid.unit.none = ancora niente

journal.window.entities.copy.grid.unit.one = nota

journal.window.entities.copy.grid.unit.other = note

journal.window.entities.copy.hide.pane.help = sposta questa entità tra le nascoste; puoi mostrarla di nuovo. note salvate e rilevamenti del nome nelle faccette escono dalla ricerca, inaccessibili agli agenti connessi.

journal.window.entities.copy.obs.disclosure = mostrate le { $slot1 } note più recenti su { $slot2 }

journal.window.entities.copy.obs.empty = ancora niente con { $slot1 }.

journal.window.entities.copy.obs.heading = note

journal.window.entities.copy.obs.load.failed = non è stato possibile caricare queste note. riprova →

journal.window.entities.copy.obs.source.link.title = vedi questo giorno

journal.window.entities.copy.scope.empty.action = mostra tutto il tuo diario

journal.window.entities.copy.scope.empty.body = le entità compaiono qui quando il tuo diario tiene persone, luoghi e progetti in questa faccetta.

journal.window.entities.copy.scope.empty.title = ancora niente in { $slot1 }.

journal.window.entities.copy.scope.facet.missing = quella faccetta non è più nel tuo diario. ora vedi il diario intero.

journal.window.entities.copy.scope.showing = in mostra

journal.window.entities.copy.trust.action.failed = quella modifica dell'entità non è terminata.

journal.window.entities.copy.trust.heading = unione e alias

journal.window.entities.copy.trust.history.change = { $slot1 } → { $slot2 }

journal.window.entities.copy.trust.history.empty = non è ancora disponibile una cronologia dell'identità.

journal.window.entities.copy.trust.history.heading = cronologia delle versioni

journal.window.entities.copy.trust.history.suggested.by = suggerito da { $slot1 }

journal.window.entities.copy.trust.history.summary = { $slot1 } · { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.identity.none = nessuna identità precedente

journal.window.entities.copy.trust.identity.summary = { $slot1 } · { $slot2 } · alias: { $slot3 }

journal.window.entities.copy.trust.load.failed = non è stato possibile caricare i dettagli dell'unione. riprova.

journal.window.entities.copy.trust.merge.action = mostra l'anteprima dell'unione

journal.window.entities.copy.trust.merge.confirm = unire { $slot1 } a { $slot2 }? l'unione non si può annullare.

journal.window.entities.copy.trust.merge.confirm.action = conferma l'unione

journal.window.entities.copy.trust.merge.done = unito.

journal.window.entities.copy.trust.merge.label = unisci in

journal.window.entities.copy.trust.preview.counts = campioni di voce aggiunti: { $slot1 } · campioni dopo l'unione: { $slot2 } · note sotto il nome di origine: { $slot3 } · etichette dei parlanti modificate: { $slot4 } · voci di attività modificate: { $slot5 }

journal.window.entities.copy.trust.preview.summary = alias aggiunti: { $slot1 } · email aggiunte: { $slot2 }

journal.window.entities.copy.trust.restore.action = ripristina questa versione

journal.window.entities.copy.trust.restore.confirm = ripristinare l'identità di questa versione? l'identità attuale resterà nella cronologia.

journal.window.entities.copy.trust.suggestion.summary = { $slot1 } → { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.suggestions.empty = nessun suggerimento di unione aperto coinvolge questa entità.

journal.window.entities.copy.trust.suggestions.heading = suggerimenti di unione aperti

journal.window.entities.copy.voice.changed = quel campione è cambiato. aggiorna l'elenco prima di rimuoverlo.

journal.window.entities.copy.voice.empty = nessun campione di voce salvato per questa persona.

journal.window.entities.copy.voice.error = non è stato possibile leggere o cambiare quei campioni di voce. riprova.

journal.window.entities.copy.voice.heading = campioni di voce

journal.window.entities.copy.voice.loading = caricamento dei campioni di voce…

journal.window.entities.copy.voice.more = mostra altro

journal.window.entities.copy.voice.open = apri la registrazione

journal.window.entities.copy.voice.remove = rimuovi

journal.window.entities.copy.voice.retry = riprova

journal.window.entities.delete.all.items.gone = { $removed_quantity ->
    [one] non è più in elenco qui.
    [many] non sono più in elenco qui.
   *[other] non sono più in elenco qui.
    }

journal.window.entities.delete.couldn.t.erase.that = non è stato possibile cancellare quell'entità

journal.window.entities.delete.couldn.t.recover.that = non è stato possibile recuperare quell'entità

journal.window.entities.delete.detail.action.help = { $action_start }elimina{ $action_end } { $description_start }sposta questa entità nel cestino, dove puoi recuperarla finché non viene cancellata.{ $description_end }

journal.window.entities.delete.erased.from.your.journal = { $total_quantity ->
    [one] cancellata { $total } entità dal tuo diario
    [many] cancellate { $total } di entità dal tuo diario
   *[other] cancellate { $total } entità dal tuo diario
    }

journal.window.entities.delete.erased.of = { $processed_quantity ->
    [one] cancellata { $processed } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    [many] cancellate { $processed } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
   *[other] cancellate { $processed } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    }

journal.window.entities.delete.facet.many.its.place.and.notes.in = { $facets_quantity ->
        [one] posto e note in { $facets } faccetta
        [many] posto e note in { $facets } di faccette
        *[other] posto e note in { $facets } faccette
    }

journal.window.entities.delete.gone.more.many.more.are.no.longer.listed = { $gone_quantity ->
    [one] { $gone } altro non è più in elenco.
    [many] elementi non più in elenco: altri { $gone }.
   *[other] { $gone } altri non sono più in elenco.
    }

journal.window.entities.delete.items.find.after.failed.erase = { $remaining_quantity ->
        [one] cerca sotto o nel cestino.
        [many] cercale sotto o nel cestino.
        *[other] cercale sotto o nel cestino.
    }

journal.window.entities.delete.many.delete.entities = { $total_quantity ->
    [one] eliminare { $total } entità?
    [many] eliminare { $total } di entità?
   *[other] eliminare { $total } entità?
    }

journal.window.entities.delete.many.erase.entities.now = { $total_quantity ->
    [one] cancellare { $total } entità ora?
    [many] cancellare { $total } di entità ora?
   *[other] cancellare { $total } entità ora?
    }

journal.window.entities.delete.marked.many.couldn.t.be.moved.and = { $remaining_quantity ->
    [one] { $remaining } non si è potuta spostare ed è segnata sotto.
    [many] { $remaining } non si sono potute spostare e sono segnate sotto.
   *[other] { $remaining } non si sono potute spostare e sono segnate sotto.
    }

journal.window.entities.delete.more.and.more = { $more_quantity ->
    [one] e { $more } altra
    [many] e altre { $more }
   *[other] e altre { $more }
    }

journal.window.entities.delete.moved.of.to.the = { $processed_quantity ->
    [one] spostata { $processed } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } nel cestino
    [many] spostate { $processed } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } nel cestino
   *[other] spostate { $processed } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } nel cestino
    }

journal.window.entities.delete.moved.to.the.trash = { $total_quantity ->
    [one] spostata { $total } entità nel cestino
    [many] spostate { $total } di entità nel cestino
   *[other] spostate { $total } entità nel cestino
    }

journal.window.entities.delete.none.still.many.are.still.in.your.journal = { $remaining_quantity ->
    [one] { $remaining } è ancora nel tuo diario, segnata sotto.
    [many] { $remaining } sono ancora nel tuo diario, segnate sotto.
   *[other] { $remaining } sono ancora nel tuo diario, segnate sotto.
    }

journal.window.entities.delete.noun.erased.from.your.journal = entità cancellata dal tuo diario

journal.window.entities.delete.other.items.gone = { $other_quantity ->
    [one] l'altra non è più in elenco qui.
    [many] le altre non sono più in elenco qui.
   *[other] le altre non sono più in elenco qui.
    }

journal.window.entities.delete.partial.items.not.erased = { $remaining_quantity ->
        [one] l'altra non è stata cancellata. cerca sotto o nel cestino.
        [many] le altre non sono state cancellate. cercale sotto o nel cestino.
        *[other] le altre non sono state cancellate. cercale sotto o nel cestino.
    }

journal.window.entities.delete.partial.items.not.recovered = { $remaining_quantity ->
    [one] l'altra è ancora nel cestino. puoi riprovare da lì.
    [many] le altre sono ancora nel cestino. puoi riprovare da lì.
   *[other] le altre sono ancora nel cestino. puoi riprovare da lì.
    }

journal.window.entities.delete.pick.label.select.name = seleziona { $entity_name }

journal.window.entities.delete.recovered.count = { $total_quantity ->
    [one] { $total } entità recuperata
    [many] { $total } di entità recuperate
   *[other] { $total } entità recuperate
    }

journal.window.entities.delete.recovered.of = { $processed_quantity ->
    [one] recuperata { $processed } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    [many] recuperate { $processed } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
   *[other] recuperate { $processed } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    }

journal.window.entities.delete.recovered.one = entità recuperata

journal.window.entities.delete.selected.selected = { $selected_quantity ->
    [one] { $selected } selezionata
    [many] { $selected } selezionate
   *[other] { $selected } selezionate
    }

journal.window.entities.delete.still.many.couldn.t.be.moved.and = { $remaining_quantity ->
    [one] { $remaining } non si è potuta spostare ed è ancora nel tuo diario, segnata sotto.
    [many] { $remaining } non si sono potute spostare e sono ancora nel tuo diario, segnate sotto.
   *[other] { $remaining } non si sono potute spostare e sono ancora nel tuo diario, segnate sotto.
    }

journal.window.entities.detail.aliases.other.names = altri nomi: { $aliases }

journal.window.entities.detail.facets.count = { $facets_quantity ->
    [one] 1 faccetta
    [many] { $facets } di faccette
   *[other] { $facets } faccette
    }

journal.window.entities.detail.hero.clue.title = questo nome aiuta a smistare i momenti in { $facet }.

journal.window.entities.detail.id.description = questo nome sembra un ID.

journal.window.entities.detail.last.mentioned.date = ultima menzione: { $day }

journal.window.entities.detail.last.mentioned.full.day = ultima menzione: { $day }

journal.window.entities.detected.hidden.heading = nascosto in { $facet_name }

journal.window.entities.detected.hidden.in.facet = { $hidden_quantity ->
        [one] 1 nome nascosto in { $facet_name }
        [many] { $hidden } di nomi nascosti in { $facet_name }
       *[other] { $hidden } nomi nascosti in { $facet_name }
    }

journal.window.entities.detected.hidden.last.detected = ultimo rilevamento { $day }

journal.window.entities.detected.hidden.reappeared = { $entity_name } corrisponde ancora a { $matched_name }, un'entità nascosta.

journal.window.entities.detected.hidden.reappeared.open = apri { $matched_name }

journal.window.entities.detected.hide.action = nascondi { $entity_name } in { $facet_name }

journal.window.entities.detected.hide.done = il nome { $entity_name } è nascosto in { $facet_name }.

journal.window.entities.detected.hide.failed = non è stato possibile nascondere { $entity_name }. niente è cambiato.

journal.window.entities.detected.page.range = { $total_quantity ->
        [one] visualizzate: { $first }–{ $last } di { $total } entità rilevata
        [many] visualizzate: { $first }–{ $last } di { $total } di entità rilevate
       *[other] visualizzate: { $first }–{ $last } di { $total } entità rilevate
    }

journal.window.entities.detected.unhide.failed = non è stato possibile mostrare di nuovo { $entity_name }. niente è cambiato.

journal.window.entities.entity.delete.copy.again.if.your.journal.finds.it.again = se il tuo diario ritrova questo nome più avanti, lo aggiunge come nuova entità.

journal.window.entities.entity.delete.copy.again.many.any.of.them.your.journal.finds = qualunque di esse che il tuo diario trova di nuovo più tardi viene aggiunta come nuova entità.

journal.window.entities.entity.delete.copy.back.back = indietro

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.it.right = qualcos'altro sta cambiando questa entità proprio ora. riprova tra un minuto.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right = qualcos'altro sta cambiando questa proprio ora, quindi non è stata spostata. riprova tra un minuto.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right.variant2 = qualcos'altro sta cambiando questa proprio ora, quindi non è stata cancellata. riprova tra un minuto.

journal.window.entities.entity.delete.copy.button.delete = elimina

journal.window.entities.entity.delete.copy.cancel.cancel = annulla

journal.window.entities.entity.delete.copy.delete.delete = elimina

journal.window.entities.entity.delete.copy.details.its.details.and.version.history = dettagli e cronologia delle versioni

journal.window.entities.entity.delete.copy.done.done = fatto

journal.window.entities.entity.delete.copy.erase.now.erase.now = cancella ora

journal.window.entities.entity.delete.copy.facet.one.its.place.and.notes.in.facet = posto e note in 1 faccetta

journal.window.entities.entity.delete.copy.facet.unknown.its.place.and.notes.in.each = posto e note in ogni faccetta

journal.window.entities.entity.delete.copy.gone.it.s.no.longer.in.your = questa entità non è più nel tuo diario.

journal.window.entities.entity.delete.copy.last.facet.your.journal.needs.at.least.one = al tuo diario serve almeno una faccetta non silenziata.

journal.window.entities.entity.delete.copy.lead.this.erases.the.entity.s.own = questi dati dell'entità vengono cancellati:

journal.window.entities.entity.delete.copy.lead.this.moves.the.entity.s.own = questi dati dell'entità vengono spostati:

journal.window.entities.entity.delete.copy.move.to.trash.move.to.trash = sposta nel cestino

journal.window.entities.entity.delete.copy.open.trash.open.trash = apri il cestino

journal.window.entities.entity.delete.copy.other.this.wasn.t.erased.try.again = questa non è stata cancellata. riprova.

journal.window.entities.entity.delete.copy.other.this.wasn.t.moved.try.again = questa non è stata spostata. riprova.

journal.window.entities.entity.delete.copy.own.many.this.erases.each.one.s.own = di ogni entità vengono cancellati dettagli, cronologia delle versioni, posto e note in ciascuna faccetta e ciò che il tuo diario conserva sulla sua voce, se presente.

journal.window.entities.entity.delete.copy.own.many.this.moves.each.one.s.own = di ogni entità vengono spostati dettagli, cronologia delle versioni, posto e note in ciascuna faccetta e ciò che il tuo diario conserva sulla sua voce, se presente.

journal.window.entities.entity.delete.copy.principal.this.is.you.so.it.can = sei tu, e la tua entità non si può eliminare.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and = questa entità esce ora dal tuo diario e non si può recuperare.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and.variant2 = questa entità esce dal tuo diario ora e resta nel cestino in attesa di cancellazione. fino ad allora puoi recuperarla.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and = escono ora dal tuo diario e non si possono recuperare.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and.variant2 = escono dal tuo diario ora e aspettano nel cestino, poi vengono cancellate. puoi recuperare ognuna fino ad allora.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its = non è stato possibile aggiornare il registro delle entità del tuo diario. niente è stato spostato.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant2 = non è stato possibile aggiornare il registro delle entità del tuo diario. niente è stato cancellato.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant3 = non è stato possibile aggiornare il registro delle entità del tuo diario, quindi l'entità non è stata spostata.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant4 = non è stato possibile aggiornare il registro delle entità del tuo diario, quindi l'entità non è stata cancellata.

journal.window.entities.entity.delete.copy.recover.recover = ripristina

journal.window.entities.entity.delete.copy.select.all.page.select.all.on.this.page = seleziona tutto in questa pagina

journal.window.entities.entity.delete.copy.select.all.select.all = seleziona tutto

journal.window.entities.entity.delete.copy.select.select = seleziona

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in = le trascrizioni, i riepiloghi e le attività altrove nel tuo diario non vengono cancellati e potrebbero ancora menzionarle.

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in.variant2 = le trascrizioni, i riepiloghi e le attività altrove nel tuo diario restano dove sono e potrebbero ancora menzionarle.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in = le trascrizioni, i riepiloghi e le attività altrove nel diario non vengono cancellati e potrebbero ancora menzionare questo nome.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in.variant2 = le trascrizioni, i riepiloghi e le attività altrove nel tuo diario restano dove sono e potrebbero ancora menzionare questo nome.

journal.window.entities.entity.delete.copy.voice.unknown.what.your.journal.keeps.about.its = voce salvata, se presente

journal.window.entities.entity.delete.copy.voice.what.your.journal.keeps.about.its = voce salvata

journal.window.entities.faces.chosen.alt = foto del profilo di { $entity_name }

journal.window.entities.faces.confirmed.lede = hai scelto questa foto del profilo per { $entity_name }.

journal.window.entities.faces.dismissed.lede = hai scelto di lasciare { $entity_name } senza foto del profilo. se emergono altri volti che potrebbero essere { $entity_name }, potrebbero apparire qui.

journal.window.entities.faces.done.chosen = foto del profilo salvata per { $entity_name }.

journal.window.entities.faces.done.dismissed = nessuna foto del profilo per { $entity_name }.

journal.window.entities.faces.done.rejected = ok, quello non è { $entity_name }.

journal.window.entities.faces.face.alt = un volto da una riunione del { $day } che potrebbe essere { $entity_name }

journal.window.entities.faces.facet.hint = scegli una foto del profilo per { $entity_name }

journal.window.entities.faces.from.day = da una riunione del { $day }

journal.window.entities.faces.not.them = non { $entity_name }

journal.window.entities.faces.possible.lede = questi volti dalle tue riunioni potrebbero essere { $entity_name }. nessuno viene usato finché non ne scegli uno.

journal.window.entities.faces.possible.title = scegli una foto del profilo per { $entity_name }

journal.window.entities.faces.suggested.title = questo è { $entity_name }?

journal.window.entities.faces.unconfirmed.alt = un volto da una riunione che potrebbe essere { $entity_name }, non confermato

journal.window.entities.facet.detach.confirm = tenere { $entity_name } fuori da { $facet_name }? niente esce dal tuo diario e puoi aggiungere di nuovo { $entity_name } quando vuoi.

journal.window.entities.facet.detach.done = tenuta fuori da { $facet_name }. { $entity_name } è ancora nel tuo diario.

journal.window.entities.facet.empty.heading = non c'è ancora niente in { $facet_name }.

journal.window.entities.facet.membership.list = in { $leading_facets } e { $final_facet }

journal.window.entities.facet.membership.single = in { $facet_name }

journal.window.entities.field.label.alternative.names.akas = nomi alternativi (alias)

journal.window.entities.field.label.description = descrizione

journal.window.entities.field.label.name = nome

journal.window.entities.field.label.type = tipo

journal.window.entities.field.placeholder.alias1.alias2.alias3 = alias1, alias2, alias3

journal.window.entities.field.placeholder.e.g.lead.engineer.on.the = ad es. responsabile tecnico del progetto, contatto principale per le vendite…

journal.window.entities.field.placeholder.enter.description = inserisci la descrizione…

journal.window.entities.field.placeholder.search.entities = cerca entità…

journal.window.entities.field.placeholder.type.a.name.to.find.it = scrivi un nome per trovarla

journal.window.entities.folder.all = tutte

journal.window.entities.folder.companies = organizzazioni

journal.window.entities.folder.duplicates = possibili duplicati

journal.window.entities.folder.hidden = nascoste

journal.window.entities.folder.other = altro

journal.window.entities.folder.people = persone

journal.window.entities.folder.projects = progetti

journal.window.entities.folder.places = luoghi

journal.window.entities.places.folder.note = luoghi che compaiono nel tuo diario, che tu fossi lì o no.

journal.window.entities.connections.came.up.word = negli stessi elementi

journal.window.entities.connections.came.up.you = negli stessi elementi in cui ci sei tu

journal.window.entities.connections.came.up.disclosure = { $names_quantity ->
    [one] { $names } che compare negli stessi elementi
    [many] { $names } che compaiono negli stessi elementi
   *[other] { $names } che compaiono negli stessi elementi
}

journal.window.entities.folder.tools = strumenti

journal.window.entities.heading.couldn.t.load.entities = Non è stato possibile caricare le entità

journal.window.entities.heading.that.search.couldn.t.be.run = non è stato possibile eseguire quella ricerca

journal.window.entities.heading.this.entity.couldn.t.be.loaded = non è stato possibile caricare questa entità

journal.window.entities.hide.already.absent.count = { $existing_quantity ->
        [one] 1 era già nascosta o non c'era più.
        [many] { $existing } erano già nascoste o non c'erano più.
       *[other] { $existing } erano già nascoste o non c'erano più.
    }

journal.window.entities.hide.detail.action.help = { $action_start }nascondi{ $action_end } { $description_start }sposta questa entità tra le entità nascoste, dove puoi mostrarla di nuovo. le note salvate e i rilevamenti del nome nelle faccette spariscono dalla ricerca e sono inaccessibili agli agenti connessi.{ $description_end }

journal.window.entities.hide.done.count = { $hidden_quantity ->
        [one] nascosta 1 entità.
        [many] nascoste { $hidden } di entità.
       *[other] nascoste { $hidden } entità.
    }

journal.window.entities.hide.partial = { $remaining_quantity ->
        [one] { $hidden_quantity ->
            [one] nascosta { $hidden }
            [many] nascoste { $hidden }
           *[other] nascoste { $hidden }
        } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. l'altra non è stata nascosta.
        [many] { $hidden_quantity ->
            [one] nascosta { $hidden }
            [many] nascoste { $hidden }
           *[other] nascoste { $hidden }
        } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. le altre non sono state nascoste.
       *[other] { $hidden_quantity ->
            [one] nascosta { $hidden }
            [many] nascoste { $hidden }
           *[other] nascoste { $hidden }
        } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. le altre non sono state nascoste.
    }

journal.window.entities.hide.paused.records = { $records_quantity ->
        [one] operazione in pausa: un registro nel tuo diario non si può leggere ({ $paths }).
        [many] operazione in pausa: { $records } di registri nel tuo diario non si possono leggere ({ $paths }).
       *[other] operazione in pausa: { $records } registri nel tuo diario non si possono leggere ({ $paths }).
    }

journal.window.entities.hide.progress = { $done_quantity ->
        [one] nascondimento in corso… { $done } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
        [many] nascondimento in corso… { $done } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
       *[other] nascondimento in corso… { $done } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
    }

journal.window.entities.hide.record.error = non è stato possibile nasconderle: un registro nel tuo diario non si può leggere ({ $record_detail }).

journal.window.entities.hide.selection.count = { $selected_quantity ->
        [one] nascondi { $selected }
        [many] nascondi { $selected }
       *[other] nascondi { $selected }
    }

journal.window.entities.hide.selection.progress = { $done_quantity ->
        [one] nascondimento in corso… { $done } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
        [many] nascondimento in corso… { $done } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
       *[other] nascondimento in corso… { $done } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
    }

journal.window.entities.hide.undo.done = { $restored_quantity ->
        [one] rimessa 1 entità.
        [many] rimesse { $restored } di entità.
       *[other] rimesse { $restored } entità.
    }

journal.window.entities.hide.undo.partial = { $failed_quantity ->
        [one] { $restored_quantity ->
        [one] rimessa { $restored }
        [many] rimesse { $restored }
        *[other] rimesse { $restored }
    } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
        *[other] { $total }
    }. 1 non si è potuta rimettere ed è ancora tra le entità nascoste.
        [many] { $restored_quantity ->
        [one] rimessa { $restored }
        [many] rimesse { $restored }
        *[other] rimesse { $restored }
    } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
        *[other] { $total }
    }. { $failed } non si sono potute rimettere; sono ancora tra le entità nascoste.
        *[other] { $restored_quantity ->
        [one] rimessa { $restored }
        [many] rimesse { $restored }
        *[other] rimesse { $restored }
    } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
        *[other] { $total }
    }. { $failed } non si sono potute rimettere; sono ancora tra le entità nascoste.
    }

journal.window.entities.hide.undo.progress = { $restored_quantity ->
        [one] ripristino in corso… { $restored } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
        [many] ripristino in corso… { $restored } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
       *[other] ripristino in corso… { $restored } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
    }

journal.window.entities.hide.undo.records.missing.one.entity = { $records_quantity ->
        [one] alcune faccette potrebbero non essere tornate: un registro nel tuo diario non si può leggere ({ $paths }).
        [many] alcune faccette potrebbero non essere tornate: { $records } di registri nel tuo diario non si possono leggere ({ $paths }).
        *[other] alcune faccette potrebbero non essere tornate: { $records } registri nel tuo diario non si possono leggere ({ $paths }).
    }

journal.window.entities.hide.undo.records.missing.several.entities = { $records_quantity ->
        [one] alcune potrebbero essere tornate senza tutte le loro faccette: un registro nel tuo diario non si può leggere ({ $paths }).
        [many] alcune potrebbero essere tornate senza tutte le loro faccette: { $records } di registri nel tuo diario non si possono leggere ({ $paths }).
       *[other] alcune potrebbero essere tornate senza tutte le loro faccette: { $records } registri nel tuo diario non si possono leggere ({ $paths }).
    }

journal.window.entities.hide.undo.stopped = { $restored_quantity ->
        [one] l'annullamento si è fermato dopo aver rimesso { $restored } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. le altre sono ancora tra le entità nascoste.
        [many] l'annullamento si è fermato dopo aver rimesso { $restored } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. le altre sono ancora tra le entità nascoste.
       *[other] l'annullamento si è fermato dopo aver rimesso { $restored } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. le altre sono ancora tra le entità nascoste.
    }

journal.window.entities.link.label.back.to.entities = ← indietro alle entità

journal.window.entities.link.label.edit = modifica

journal.window.entities.link.label.in.all.facets = in tutte le faccette →

journal.window.entities.list.heading.facet = entità in { $facet_name }

journal.window.entities.list.last.mentioned.short.day = ultima menzione { $day }

journal.window.entities.list.page.range = { $first }–{ $last } di { $total }

journal.window.entities.list.results.count = { $matched_quantity ->
        [one] { $matched } di { $total_quantity ->
            [one] { $total } entità
            [many] { $total } di entità
           *[other] { $total } entità
        }
        [many] { $matched } di { $total_quantity ->
            [one] { $total } entità
            [many] { $total } di entità
           *[other] { $total } entità
        }
       *[other] { $matched } di { $total_quantity ->
            [one] { $total } entità
            [many] { $total } di entità
           *[other] { $total } entità
        }
    }

journal.window.entities.list.select.all.count = { $total_quantity ->
        [one] seleziona tutte ({ $total })
        [many] seleziona tutte ({ $total })
       *[other] seleziona tutte ({ $total })
    }

journal.window.entities.list.selected.count = { $selected_quantity ->
    [one] selezione: { $selected } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    [many] selezione: { $selected } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
   *[other] selezione: { $selected } di { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
}

journal.window.entities.list.sort.name = per nome

journal.window.entities.list.sort.recent = recenti

journal.window.entities.list.sort.type = per tipo

journal.window.entities.merge.confirm.none = unisci

journal.window.entities.merge.confirm.selection = { $selected_quantity ->
        [one] unisci { $selected }
        [many] unisci { $selected }
       *[other] unisci { $selected }
    }

journal.window.entities.merge.evidence.meeting.photos = le foto delle riunioni suggeriscono che possa trattarsi della stessa persona.

journal.window.entities.merge.keep.done = { $total_quantity ->
        [one] tenuta separata 1 coppia.
        [many] tenute separate { $total } di coppie.
       *[other] tenute separate { $total } coppie.
    }

journal.window.entities.merge.keep.none = tieni separati

journal.window.entities.merge.keep.partial = { $failed_quantity ->
        [one] tenute separate { $processed_quantity ->
            [one] { $processed }
            [many] { $processed }
           *[other] { $processed }
        } di { $total_quantity ->
            [one] { $total } coppia
            [many] { $total } di coppie
           *[other] { $total } coppie
        }. 1 è ancora in elenco.
        [many] tenute separate { $processed_quantity ->
            [one] { $processed }
            [many] { $processed }
           *[other] { $processed }
        } di { $total_quantity ->
            [one] { $total } coppia
            [many] { $total } di coppie
           *[other] { $total } coppie
        }. { $failed } sono ancora in elenco.
       *[other] tenute separate { $processed_quantity ->
            [one] { $processed }
            [many] { $processed }
           *[other] { $processed }
        } di { $total_quantity ->
            [one] { $total } coppia
            [many] { $total } di coppie
           *[other] { $total } coppie
        }. { $failed } sono ancora in elenco.
    }

journal.window.entities.merge.keep.selection = { $selected_quantity ->
        [one] tieni { $selected } separati
        [many] tieni { $selected } separati
       *[other] tieni { $selected } separati
    }

journal.window.entities.merge.merge.done = { $total_quantity ->
        [one] unita 1 coppia.
        [many] unite { $total } di coppie.
       *[other] unite { $total } coppie.
    }

journal.window.entities.merge.merge.partial = { $failed_quantity ->
        [one] unite { $processed_quantity ->
            [one] { $processed }
            [many] { $processed }
           *[other] { $processed }
        } di { $total_quantity ->
            [one] { $total } coppia
            [many] { $total } di coppie
           *[other] { $total } coppie
        }. 1 non si è potuta unire.
        [many] unite { $processed_quantity ->
            [one] { $processed }
            [many] { $processed }
           *[other] { $processed }
        } di { $total_quantity ->
            [one] { $total } coppia
            [many] { $total } di coppie
           *[other] { $total } coppie
        }. { $failed } non si sono potute unire.
       *[other] unite { $processed_quantity ->
            [one] { $processed }
            [many] { $processed }
           *[other] { $processed }
        } di { $total_quantity ->
            [one] { $total } coppia
            [many] { $total } di coppie
           *[other] { $total } coppie
        }. { $failed } non si sono potute unire.
    }

journal.window.entities.merge.pair.confirm.aria = { $pairs_quantity ->
        [one] unire 1 coppia?
        [many] unire { $pairs } di coppie?
       *[other] unire { $pairs } coppie?
    }

journal.window.entities.merge.pair.confirm.heading = { $pairs_quantity ->
        [one] unire 1 coppia?
        [many] unire { $pairs } di coppie?
       *[other] unire { $pairs } coppie?
    }

journal.window.entities.merge.preview.direction = { $source_name } si unisce a { $target_name }

journal.window.entities.merge.preview.failed = non è stato possibile caricare l'anteprima dell'unione. non è stato modificato nulla.

journal.window.entities.merge.progress = { $done_quantity ->
        [one] unione in corso… { $done } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
        [many] unione in corso… { $done } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
       *[other] unione in corso… { $done } di { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
    }

journal.window.entities.merge.progress.initial = { $total_quantity ->
        [one] unione in corso… 0 di { $total }
        [many] unione in corso… 0 di { $total }
       *[other] unione in corso… 0 di { $total }
    }

journal.window.entities.merge.unmerged.pair.count = { $pairs_quantity ->
        [one] 1 coppia in più esce dall'elenco senza essere unita: include un'entità assorbita in un'unione precedente dell'elenco.
        [many] { $pairs } di coppie in più escono dall'elenco senza essere unite: ognuna include un'entità assorbita in un'unione precedente dell'elenco.
       *[other] { $pairs } coppie in più escono dall'elenco senza essere unite: ognuna include un'entità assorbita in un'unione precedente dell'elenco.
    }

journal.window.entities.message.it.may.already.be.back.in = potrebbe essere già di nuovo nel tuo diario. ricarica per controllare.

journal.window.entities.message.it.may.already.be.erased.reload = potrebbe essere già stata cancellata. ricarica per controllare.

journal.window.entities.message.it.may.already.be.in.the = potrebbe essere già nel cestino. ricarica per controllare.

journal.window.entities.message.it.s.back.in.your.journal = è di nuovo nel tuo diario.

journal.window.entities.message.it.s.in.the.trash.you = è nel cestino. puoi riprovare da lì.

journal.window.entities.message.it.s.still.in.the.trash = è ancora nel cestino. puoi riprovare da lì.

journal.window.entities.message.it.s.still.in.your.journal = è ancora nel tuo diario.

journal.window.entities.message.they.may.already.be.back.in = potrebbero essere già di nuovo nel tuo diario. ricarica per controllare.

journal.window.entities.message.they.may.already.be.erased.reload = potrebbero essere già state cancellate. ricarica per controllare.

journal.window.entities.message.they.may.already.be.in.the = potrebbero essere già nel cestino. ricarica per controllare.

journal.window.entities.message.they.re.back.in.your.journal = sono di nuovo nel tuo diario.

journal.window.entities.message.they.re.still.in.the.trash = sono ancora nel cestino. puoi riprovare da lì.

journal.window.entities.notes.count = { $notes_quantity ->
        [one] 1 nota
        [many] { $notes } di note
       *[other] { $notes } note
    }

journal.window.entities.notes.none = nessuna nota

journal.window.entities.observation.coverage = { $observations_quantity ->
    [one] { $observations } nota nell'arco di { $days_quantity ->
        [one] { $days } giorno
        [many] { $days } di giorni
       *[other] { $days } giorni
    }
    [many] { $observations } di note nell'arco di { $days_quantity ->
        [one] { $days } giorno
        [many] { $days } di giorni
       *[other] { $days } giorni
    }
   *[other] { $observations } note nell'arco di { $days_quantity ->
        [one] { $days } giorno
        [many] { $days } di giorni
       *[other] { $days } giorni
    }
    }

journal.window.entities.observation.disclosure = { $visible_quantity ->
    [one] mostrata la { $visible } più recente su { $total_quantity ->
        [one] { $total } nota
        [many] { $total } di note
       *[other] { $total } note
    }
    [many] mostrate le { $visible } più recenti su { $total_quantity ->
        [one] { $total } nota
        [many] { $total } di note
       *[other] { $total } note
    }
   *[other] mostrate le { $visible } più recenti su { $total_quantity ->
        [one] { $total } nota
        [many] { $total } di note
       *[other] { $total } note
    }
    }

journal.window.entities.observation.grid.count = { $quantity ->
    [one] 1 nota
    [many] { $count } di note
   *[other] { $count } note
    }

journal.window.entities.observation.latest.day = giorno più recente: { $day }

journal.window.entities.observation.none.with.entity = qui non ci sono ancora note su { $entity_name }.

journal.window.entities.observation.range = { $start_day } – { $end_day }

journal.window.entities.observation.show.all = { $observations_quantity ->
    [one] mostra { $observations } nota
    [many] mostra tutte le note ({ $observations })
   *[other] mostra tutte le { $observations } note
    }

journal.window.entities.response.type.choices = scegli { $choices } o { $last }.

journal.window.entities.response.alias.conflict = L'alias '{ $alias }' è in conflitto con l'entità '{ $conflicting_name }'.

journal.window.entities.response.alias.conflict.rename = L'alias '{ $alias }' è in conflitto con l'entità '{ $conflicting_name }'

journal.window.entities.response.ambiguity.dismiss.status = impossibile ignorare l'ambiguità con stato { $ambiguity_status }

journal.window.entities.response.ambiguity.file.corrupt = il file di ambiguità { $file_path } contiene una riga corrotta

journal.window.entities.response.candidate.facet.already.exists = La faccetta '{ $facet }' esiste già

journal.window.entities.response.candidate.facet.candidate.accept.failed = accettazione della candidata non riuscita

journal.window.entities.response.candidate.facet.candidate.dismiss.failed = non è stato possibile ignorare la candidata

journal.window.entities.response.candidate.facet.candidate.read.failed = lettura della candidata non riuscita

journal.window.entities.response.candidate.facet.facet.creation.failed = creazione della faccetta non riuscita

journal.window.entities.response.candidate.facet.facet.lookup.failed = ricerca della faccetta non riuscita

journal.window.entities.response.candidate.facet.slug.invalid = Nome di faccetta non valido '{ $facet }': deve essere minuscolo, iniziare con una lettera e contenere solo lettere, cifre, trattini o trattini bassi

journal.window.entities.response.candidate.not.found = candidata non trovata

journal.window.entities.response.candidate.record.missing = l'unione della candidata non ha un registro attivo corrispondente

journal.window.entities.response.candidate.status.accept = impossibile accettare la candidata con stato{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.dismiss = impossibile ignorare la candidata con stato{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.preview = impossibile vedere l'anteprima della candidata con stato{ $slot1 }{ $status }

journal.window.entities.response.delete.refusal.ambiguities.unreadable = non è stato possibile leggere i registri di ambiguità del tuo diario

journal.window.entities.response.delete.refusal.bad.request = non è stato possibile leggere la richiesta di eliminazione

journal.window.entities.response.delete.refusal.busy = il tuo diario è occupato; riprova tra un momento

journal.window.entities.response.delete.refusal.failed = il tuo diario non ha potuto spostare questa entità nel cestino

journal.window.entities.response.delete.refusal.gone = quell'entità non è nel tuo diario

journal.window.entities.response.delete.refusal.link.unreadable = non è stato possibile leggere un collegamento di faccetta

journal.window.entities.response.delete.refusal.principal = non puoi eliminarti

journal.window.entities.response.delete.refusal.record.damaged = non è stato possibile aggiornare il registro delle entità eliminate del tuo diario

journal.window.entities.response.detail.access.denied = accesso negato

journal.window.entities.response.detail.after.id.and.offset.cannot.be.used.together = { $slot1 } e offset non si possono usare insieme

journal.window.entities.response.detail.after.id.must.be.a.non.negative.integer = { $slot1 } deve essere un intero non negativo

journal.window.entities.response.detail.aka.is.required = l'alias è obbligatorio

journal.window.entities.response.detail.ambiguity.dismiss.failed = non è stato possibile ignorare l'ambiguità

journal.window.entities.response.detail.ambiguity.id.is.required = { $slot1 } è obbligatorio

journal.window.entities.response.detail.ambiguity.not.found = ambiguità non trovata

journal.window.entities.response.detail.ambiguity.read.failed = lettura dell'ambiguità non riuscita

journal.window.entities.response.detail.ambiguity.resolve.failed = risoluzione dell'ambiguità non riuscita

journal.window.entities.response.detail.batch.block.failed = blocco del lotto non riuscito

journal.window.entities.response.detail.batch.unblock.failed = sblocco del lotto non riuscito

journal.window.entities.response.detail.body.is.not.valid.json = il corpo non è { $slot1 } valido

journal.window.entities.response.detail.body.must.be.a.json.object = il corpo deve essere un oggetto { $slot1 }

journal.window.entities.response.detail.candidate.read.failed = lettura della candidata non riuscita

journal.window.entities.response.detail.content.is.required = il contenuto è obbligatorio

journal.window.entities.response.detail.couldn.t.hide.entity = non è stato possibile nascondere l'entità

journal.window.entities.response.detail.couldn.t.unhide.entity = non è stato possibile mostrare di nuovo l'entità

journal.window.entities.response.detail.day.is.required = il giorno è obbligatorio

journal.window.entities.response.detail.description.is.required = la descrizione è obbligatoria

journal.window.entities.response.detail.detected.entity.activity.is.unavailable = l'attività dell'entità rilevata non è disponibile

journal.window.entities.response.detail.detected.entity.not.found = entità rilevata non trovata

journal.window.entities.response.detail.detected.entity.save.failed = salvataggio dell'entità rilevata non riuscito

journal.window.entities.response.detail.detected.entity.update.failed = aggiornamento dell'entità rilevata non riuscito

journal.window.entities.response.detail.detected.read.failed = impossibile leggere le entità rilevate

journal.window.entities.response.detail.detections.can.t.be.shown.here.which.names.are = i rilevamenti non si possono mostrare qui: non si può leggere quali nomi sono nascosti

journal.window.entities.response.detail.entity.alias.update.failed = aggiornamento dell'alias dell'entità non riuscito

journal.window.entities.response.detail.entity.already.exists = l'entità esiste già

journal.window.entities.response.detail.entity.already.exists.in.destination.facet.use.merge.to = L'entità esiste già nella faccetta di destinazione. Usa { $slot1 } per unire.

journal.window.entities.response.detail.entity.busy = entità occupata

journal.window.entities.response.detail.entity.create.failed = creazione dell'entità non riuscita

journal.window.entities.response.detail.entity.data.directory.not.found.in.source.facet = Directory dei dati dell'entità non trovata nella faccetta di origine.

journal.window.entities.response.detail.entity.description.update.failed = aggiornamento della descrizione dell'entità non riuscito

journal.window.entities.response.detail.entity.detach.failed = non è stato possibile tenere fuori questa entità

journal.window.entities.response.detail.entity.hidden = entità nascosta

journal.window.entities.response.detail.entity.id.is.required = { $slot1 } è obbligatorio

journal.window.entities.response.detail.entity.is.required = l'entità è obbligatoria

journal.window.entities.response.detail.entity.move.failed = spostamento dell'entità non riuscito

journal.window.entities.response.detail.entity.name.is.invalid = il nome dell'entità non è valido

journal.window.entities.response.detail.entity.not.found = entità non trovata

journal.window.entities.response.detail.entity.not.found.in.facet = Entità non trovata nella faccetta

journal.window.entities.response.detail.entity.not.found.variant2 = Entità non trovata

journal.window.entities.response.detail.entity.read.failed = lettura dell'entità non riuscita

journal.window.entities.response.detail.entity.restore.failed = ripristino dell'entità non riuscito

journal.window.entities.response.detail.entity.search.index.is.busy = l'indice di ricerca delle entità è occupato

journal.window.entities.response.detail.entity.search.index.is.stale = l'indice di ricerca delle entità non è aggiornato

journal.window.entities.response.detail.entity.search.index.is.unavailable = l'indice di ricerca delle entità non è disponibile

journal.window.entities.response.detail.entity.update.failed = aggiornamento dell'entità non riuscito

journal.window.entities.response.detail.entity.with.this.name.already.exists.in.facet = Un'entità con questo nome esiste già nella faccetta

journal.window.entities.response.detail.evidence.is.required = la prova è obbligatoria

journal.window.entities.response.detail.exclude.name.is.required = { $slot1 } è obbligatorio

journal.window.entities.response.detail.facet.is.required = la faccetta è obbligatoria

journal.window.entities.response.detail.facet.not.found = faccetta non trovata

journal.window.entities.response.detail.facet.read.failed = lettura della faccetta non riuscita

journal.window.entities.response.detail.from.facet.is.required = { $slot1 } è obbligatorio

journal.window.entities.response.detail.grid.read.failed = lettura della griglia non riuscita

journal.window.entities.response.detail.group.resolve.failed = risoluzione del gruppo non riuscita

journal.window.entities.response.detail.hidden.must.be.include.exclude.or.only = { $slot1 } deve essere { $slot2 }, { $slot3 } o { $slot4 }

journal.window.entities.response.detail.history.read.failed = lettura della cronologia non riuscita

journal.window.entities.response.detail.history.version.was.not.found = la versione della cronologia non è stata trovata

journal.window.entities.response.detail.ids.elements.must.be.strings = gli elementi di ids devono essere stringhe

journal.window.entities.response.detail.ids.is.required = ids è obbligatorio

journal.window.entities.response.detail.ids.must.be.an.array = ids deve essere un array

journal.window.entities.response.detail.index.plate.task.failed = operazione dell'indice non riuscita

journal.window.entities.response.detail.invalid.detected.entity = entità rilevata non valida

journal.window.entities.response.detail.invalid.target.kind = tipo di destinazione non valido

journal.window.entities.response.detail.journal.read.failed = lettura del diario non riuscita

journal.window.entities.response.detail.limit.bounded.two.hundred = il limite deve essere tra 0 e 200

journal.window.entities.response.detail.limit.is.required = il limite è obbligatorio

journal.window.entities.response.detail.limit.must.be.an.integer = il limite deve essere un intero

journal.window.entities.response.detail.member.ids.is.required = { $slot1 } è obbligatorio

journal.window.entities.response.detail.member.ids.must.contain.only.strings = { $slot1 } deve contenere solo stringhe

journal.window.entities.response.detail.member.ids.must.not.be.empty = { $slot1 } non deve essere vuoto

journal.window.entities.response.detail.merge.candidate.accept.failed = non è stato possibile accettare la candidata all'unione

journal.window.entities.response.detail.merge.candidate.dismiss.failed = non è stato possibile ignorare la candidata all'unione

journal.window.entities.response.detail.merge.candidate.record.failed = salvataggio della candidata all'unione non riuscito

journal.window.entities.response.detail.merge.commit.failed = conferma dell'unione non riuscita

journal.window.entities.response.detail.merge.preview.failed = anteprima dell'unione non riuscita

journal.window.entities.response.detail.missing.name.key = Manca { $slot1 }

journal.window.entities.response.detail.name.is.required = il nome è obbligatorio

journal.window.entities.response.detail.no.data.provided = Nessun dato fornito

journal.window.entities.response.detail.observation.content.cannot.be.empty = il contenuto dell'osservazione non può essere vuoto

journal.window.entities.response.detail.observation.entity.lookup.failed = ricerca dell'entità dell'osservazione non riuscita

journal.window.entities.response.detail.offset.must.be.a.non.negative.integer = offset deve essere un intero non negativo

journal.window.entities.response.detail.offset.must.not.be.negative = offset non deve essere negativo

journal.window.entities.response.detail.old.name.and.new.name.are.required = { $slot1 } e { $slot2 } sono obbligatori

journal.window.entities.response.detail.operation.is.required = l'operazione è obbligatoria

journal.window.entities.response.detail.operation.must.be.a.string = l'operazione deve essere una stringa

journal.window.entities.response.detail.recorded.entity.choice.is.absent.from.this.facet = l'entità scelta non è in questa faccetta

journal.window.entities.response.detail.recorded.entity.choice.is.hidden = l'entità scelta è nascosta

journal.window.entities.response.detail.request.body.could.not.be.read = non è stato possibile leggere il corpo della richiesta

journal.window.entities.response.detail.resolution.task.failed = operazione di risoluzione non riuscita

journal.window.entities.response.detail.restore.is.not.available = il ripristino non è disponibile

journal.window.entities.response.detail.review.item.not.found = elemento di revisione non trovato

journal.window.entities.response.detail.review.read.failed = lettura della revisione non riuscita

journal.window.entities.response.detail.review.restore.failed = ripristino della revisione non riuscito

journal.window.entities.response.detail.review.sweep.failed = scansione di revisione non riuscita

journal.window.entities.response.detail.revision.is.required = il campo "revision" è obbligatorio

journal.window.entities.response.detail.since.must.be.a.yyyymmdd.day = since deve essere una data in formato { $slot1 }

journal.window.entities.response.detail.sort.must.be.activity.or.name = { $slot1 } deve essere { $slot2 } o { $slot3 }

journal.window.entities.response.detail.source.and.target.resolve.to.the.same.entity = origine e destinazione indicano la stessa entità.

journal.window.entities.response.detail.source.is.required = l'origine è obbligatoria

journal.window.entities.response.detail.source.slug.is.required = { $slot1 } è obbligatorio

journal.window.entities.response.detail.status.must.be.open.or.resolved = { $slot1 } deve essere { $slot2 } o { $slot3 }

journal.window.entities.response.detail.suggestions.are.busy.try.again = elaborazione dei suggerimenti in corso. riprova

journal.window.entities.response.detail.target.is.required = la destinazione è obbligatoria

journal.window.entities.response.detail.target.slug.is.required = { $slot1 } è obbligatorio

journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed = non è stato possibile cambiare il nome, quindi non è cambiato niente

journal.window.entities.response.detail.the.names.hidden.in.this.facet.can.t.be = i nomi nascosti in questa faccetta non si possono leggere, quindi non è cambiato niente

journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t = questa entità è nascosta. mostrala di nuovo per poterne cambiare i nomi

journal.window.entities.response.detail.this.entity.is.hidden.unhide.it.in.the.entities = questa entità è nascosta. prima mostrala di nuovo nella vista delle entità.

journal.window.entities.response.detail.to.facet.is.required = { $slot1 } è obbligatorio

journal.window.entities.response.detail.type.and.name.are.required = Tipo e nome sono obbligatori

journal.window.entities.response.detail.type.is.required = il tipo è obbligatorio

journal.window.entities.response.detail.type.must.be.a.canonical.entity.type.or.other = il tipo deve essere un tipo di entità canonico o "other"

journal.window.entities.response.detail.version.id.is.required = { $slot1 } è obbligatorio

journal.window.entities.response.entity.exists = L'entità '{ $entity_name }' esiste già

journal.window.entities.response.entity.merged.permanent = '{ $merged_id }' è confluita in '{ $survivor_id }'. L'unione non si può annullare, quindi non puoi aggiungere quel nome come nuova entità. Usa '{ $survivor_id }'.

journal.window.entities.response.entity.missing = Entità '{ $entity_id }' non trovata

journal.window.entities.response.entity.type.invalid = Tipo di entità non valido { $entity_type }

journal.window.entities.response.entity.type.invalid.query = Tipo di entità non valido: { $entity_type }

journal.window.entities.response.entity.type.invalid.write = Tipo di entità non valido '{ $entity_type }'

journal.window.entities.response.facet.entity.missing = '{ $entity_name }' non è in questa faccetta. aggiungi prima il nome qui, poi aggiungi le note.

journal.window.entities.response.ids.count.invalid = numero di ID non valido: { $id_count }

journal.window.entities.response.merge.refusal.both.principal = non puoi unirle: entrambe sono contrassegnate come "tu".

journal.window.entities.response.merge.refusal.person.place = impossibile unire una persona e un luogo.

journal.window.entities.response.merge.refusal.person.type = impossibile unire una persona a qualcosa che non è una persona.

journal.window.entities.response.merge.refusal.principal.type = puoi unire l'entità che ti rappresenta solo a una persona.

journal.window.entities.response.merge.refusal.same.entity = Fonte e destinazione devono essere entità diverse.

journal.window.entities.response.merge.refusal.source.hidden = impossibile unire qualcosa che è nascosto. mostralo di nuovo prima.

journal.window.entities.response.merge.refusal.source.missing = Entità di origine non trovata:{ $slot1 }{ $id }

journal.window.entities.response.merge.refusal.target.hidden = mostra di nuovo l'entità di destinazione prima di unirle.

journal.window.entities.response.merge.refusal.target.missing = Entità di destinazione non trovata:{ $slot1 }{ $id }

journal.window.entities.response.merge.repair = Contatta un operatore per riparare questa unione.

journal.window.entities.response.operation.already.undone = l'operazione { $operation_id } è già stata annullata

journal.window.entities.response.operation.id.invalid = id dell'operazione non valido: { $operation_id }

journal.window.entities.response.operation.limit.invalid = limite non valido: { $limit }

journal.window.entities.response.photo.entity.not.found = non è stato possibile trovare quella persona.

journal.window.entities.response.photo.face.action.changed = questo è cambiato da quando la pagina è stata caricata. ricarica la pagina.

journal.window.entities.response.photo.face.not.found = quella foto non è più disponibile.

journal.window.entities.response.photo.faces.busy = i dati del volto sono in uso. riprova tra poco.

journal.window.entities.response.photo.faces.disabled = attiva i suggerimenti per le foto del profilo prima di cambiarne una.

journal.window.entities.response.photo.faces.enabled = disattiva i suggerimenti di foto del profilo prima di cancellare i dati del volto.

journal.window.entities.response.photo.faces.read.failed = non è stato possibile leggere quelle foto. riprova.

journal.window.entities.response.photo.request.invalid = non è stato possibile leggere quella richiesta di foto.

journal.window.entities.response.principal.protected = questa operazione è bloccata per l'entità che ti rappresenta: { $entity_id }

journal.window.entities.response.query.integer.bounded = { $parameter_name } deve stare tra 0 e { $maximum }

journal.window.entities.response.query.integer.required = { $parameter_name } deve essere un intero

journal.window.entities.response.refused = Richiesta di entità rifiutata

journal.window.entities.response.summary.limit.bounded = il limite deve stare tra 0 e { $maximum }

journal.window.entities.scope.showing.facet = stai vedendo { $facet_name }

journal.window.entities.search.finding.names = ricerca delle entità corrispondenti a "{ $query }"…

journal.window.entities.search.finding.type = ricerca delle entità di tipo { $entity_type }…

journal.window.entities.search.finding.type.and.names = ricerca delle entità di tipo { $entity_type } che corrispondono a "{ $query }"…

journal.window.entities.search.none.match = nessuna entità corrisponde a "{ $query }".

journal.window.entities.search.placeholder.entity.count = { $total_quantity ->
    [one] cerca { $total } entità
    [many] cerca { $total } di entità
   *[other] cerca { $total } entità
    }

journal.window.entities.section.heading.detach = tieni fuori da questa faccetta

journal.window.entities.section.heading.no.entities.yet = ancora nessuna entità

journal.window.entities.state.edit.loading = caricamento…

journal.window.entities.state.edit.unavailable = non disponibile

journal.window.entities.text.couldn.t.hide.them = non è stato possibile nasconderle.

journal.window.entities.text.hiding.stopped.partway.undo.puts.back = operazione interrotta. con "annulla" mostri di nuovo le entità nascoste.

journal.window.entities.text.loading = caricamento…

journal.window.entities.text.loading.entities = caricamento delle entità…

journal.window.entities.text.undo.stopped.before.putting.any.back = nessuna entità ripristinata. sono ancora tra le entità nascoste.

journal.window.entities.tidy.duplicate.count = { $pairs_quantity ->
    [one] { $pairs } possibile duplicato
    [many] { $pairs } di possibili duplicati
   *[other] { $pairs } possibili duplicati
    }

journal.window.entities.tidy.group.load.error = non è stato possibile caricare questo gruppo.

journal.window.entities.tidy.id.count = { $entities_quantity ->
    [one] { $entities } sembra un ID
    [many] { $entities } sembrano un ID
   *[other] { $entities } sembrano un ID
    }

journal.window.entities.title.couldn.t.erase.those = non è stato possibile cancellarle

journal.window.entities.title.couldn.t.move.that.to.the = non è stato possibile spostarla nel cestino

journal.window.entities.title.couldn.t.move.those.to.the = non è stato possibile spostarle nel cestino

journal.window.entities.title.couldn.t.recover.those = non è stato possibile recuperarle

journal.window.entities.title.delete.this.entity = vuoi eliminare questa entità?

journal.window.entities.title.erase.this.entity.now = vuoi cancellare questa entità adesso?

journal.window.entities.title.moved.to.the.trash = spostata nel cestino

journal.window.entities.title.your.journal.didn.t.answer = il tuo diario non ha risposto

journal.window.entities.tooltip.add.to.facet = Aggiungi alla faccetta

journal.window.entities.tooltip.cannot.hide.yourself = impossibile nasconderti

journal.window.entities.tooltip.entity.is.hidden.and.detached.from = nascosta e tenuta fuori da questa faccetta

journal.window.entities.tooltip.entity.type = tipo: { $entity_type }

journal.window.entities.tooltip.facet.name = faccetta: { $facet_name }

journal.window.entities.tooltip.has.voiceprint = Ha un'impronta vocale

journal.window.entities.tooltip.last.mentioned.full.day = ultima menzione: { $day }

journal.window.entities.tooltip.last.mentioned.short.day = ultima menzione { $day }

journal.window.entities.tooltip.mention.days = { $mentions_quantity ->
    [one] { $mentions } giorno con almeno un rilevamento negli ultimi 30 giorni
    [many] { $mentions } di giorni con almeno un rilevamento negli ultimi 30 giorni
   *[other] { $mentions } giorni con almeno un rilevamento negli ultimi 30 giorni
    }

journal.window.entities.tooltip.this.entity.is.hidden = questa entità è nascosta

journal.window.entities.tooltip.this.is.you = questo sei tu

journal.window.entities.tooltip.this.is.your.entity.in.this = Questa è la tua entità in questa faccetta

journal.window.entities.tooltip.unhide.this.entity = mostra di nuovo questa entità

journal.window.entities.tooltip.view.in.facet = Clicca per vedere in { $facet_name }

journal.window.entities.trust.history.change = { $previous_identity } → { $updated_identity }

journal.window.entities.trust.history.event = { $event_kind } · { $event_time } · { $entity_name }

journal.window.entities.trust.history.suggested.by = suggerito da { $agent_name }

journal.window.entities.trust.identity.details = { $entity_name } · { $entity_type } · alias: { $aliases }

journal.window.entities.trust.merge.confirm = vuoi unire { $source_name } a { $target_name }? l'unione non si può annullare.

journal.window.entities.trust.merge.preview.counts = { $voice_samples_quantity ->
    [one] campioni di voce aggiunti: { $voice_samples } · campioni dopo l'unione: { $voice_total_quantity ->
        [one] { $voice_total }
        [many] { $voice_total }
       *[other] { $voice_total }
    } · note associate al nome che confluisce: { $notes_quantity ->
        [one] { $notes }
        [many] { $notes }
       *[other] { $notes }
    } · etichette dei parlanti modificate: { $speaker_labels_quantity ->
        [one] { $speaker_labels }
        [many] { $speaker_labels }
       *[other] { $speaker_labels }
    } · voci di attività modificate: { $activities_quantity ->
        [one] { $activities }
        [many] { $activities }
       *[other] { $activities }
    }
    [many] campioni di voce aggiunti: { $voice_samples } · campioni dopo l'unione: { $voice_total_quantity ->
        [one] { $voice_total }
        [many] { $voice_total }
       *[other] { $voice_total }
    } · note associate al nome che confluisce: { $notes_quantity ->
        [one] { $notes }
        [many] { $notes }
       *[other] { $notes }
    } · etichette dei parlanti modificate: { $speaker_labels_quantity ->
        [one] { $speaker_labels }
        [many] { $speaker_labels }
       *[other] { $speaker_labels }
    } · voci di attività modificate: { $activities_quantity ->
        [one] { $activities }
        [many] { $activities }
       *[other] { $activities }
    }
   *[other] campioni di voce aggiunti: { $voice_samples } · campioni dopo l'unione: { $voice_total_quantity ->
        [one] { $voice_total }
        [many] { $voice_total }
       *[other] { $voice_total }
    } · note associate al nome che confluisce: { $notes_quantity ->
        [one] { $notes }
        [many] { $notes }
       *[other] { $notes }
    } · etichette dei parlanti modificate: { $speaker_labels_quantity ->
        [one] { $speaker_labels }
        [many] { $speaker_labels }
       *[other] { $speaker_labels }
    } · voci di attività modificate: { $activities_quantity ->
        [one] { $activities }
        [many] { $activities }
       *[other] { $activities }
    }
    }

journal.window.entities.trust.merge.preview.item.activities = { $activities_quantity ->
        [one] { $activities } attività aggiornata
        [many] { $activities } di attività aggiornate
       *[other] { $activities } attività aggiornate
    }

journal.window.entities.trust.merge.preview.item.aliases = { $aliases_quantity ->
        [one] { $aliases } alias aggiunto
        [many] { $aliases } di alias aggiunti
       *[other] { $aliases } alias aggiunti
    }

journal.window.entities.trust.merge.preview.item.emails = { $emails_quantity ->
        [one] { $emails } email aggiunta
        [many] { $emails } di email aggiunte
       *[other] { $emails } email aggiunte
    }

journal.window.entities.trust.merge.preview.item.notes = { $notes_quantity ->
        [one] { $notes } nota spostata
        [many] { $notes } di note spostate
       *[other] { $notes } note spostate
    }

journal.window.entities.trust.merge.preview.item.speakers = { $speaker_labels_quantity ->
        [one] { $speaker_labels } etichetta del parlante aggiornata
        [many] { $speaker_labels } di etichette dei parlanti aggiornate
       *[other] { $speaker_labels } etichette dei parlanti aggiornate
    }

journal.window.entities.trust.merge.preview.item.voice = { $voice_samples_quantity ->
        [one] { $voice_samples } campione di voce aggiunto ({ $voice_total } dopo l'unione)
        [many] { $voice_samples } di campioni di voce aggiunti ({ $voice_total } dopo l'unione)
       *[other] { $voice_samples } campioni di voce aggiunti ({ $voice_total } dopo l'unione)
    }

journal.window.entities.trust.merge.preview.no.counts = non ci sono note, campioni di voce, etichette dei parlanti o attività da aggiornare.

journal.window.entities.trust.merge.preview.summary = { $aliases_quantity ->
    [one] alias aggiunti: { $aliases } · indirizzi email aggiunti: { $emails_quantity ->
        [one] { $emails }
        [many] { $emails }
       *[other] { $emails }
    }
    [many] alias aggiunti: { $aliases } · indirizzi email aggiunti: { $emails_quantity ->
        [one] { $emails }
        [many] { $emails }
       *[other] { $emails }
    }
   *[other] alias aggiunti: { $aliases } · indirizzi email aggiunti: { $emails_quantity ->
        [one] { $emails }
        [many] { $emails }
       *[other] { $emails }
    }
    }

journal.window.entities.unhide.done = hai mostrato di nuovo { $entity_name }.

journal.window.entities.visible.text.attach.to = associa a

journal.window.entities.visible.text.attach.to.facet = associa alla faccetta

journal.window.entities.visible.text.attaching = associazione in corso…

journal.window.entities.visible.text.cancel = annulla

journal.window.entities.visible.text.clear.selection = azzera la selezione

journal.window.entities.visible.text.comma.separated.list.of.alternative.names = elenco di nomi alternativi separati da virgole per la trascrizione audio

journal.window.entities.visible.text.connections = connessioni

journal.window.entities.visible.text.couldn.t.load.that.page.of = non è stato possibile caricare quella pagina di entità.

journal.window.entities.visible.text.description = descrizione

journal.window.entities.visible.text.detach = tieni fuori

journal.window.entities.visible.text.detached = tenuta fuori

journal.window.entities.visible.text.detected.entities = entità rilevate

journal.window.entities.visible.text.dots.are.the.facets.a.name = i pallini indicano in quali faccette compare un nome.

journal.window.entities.visible.text.each.pair.below.becomes.one.entity = ogni coppia qui sotto diventa un'entità. un'unione non si può annullare.

journal.window.entities.visible.text.edit.entity = modifica l'entità

journal.window.entities.visible.text.entities = entità

journal.window.entities.visible.text.facets = faccette

journal.window.entities.visible.text.failed.to.save.changes = non è stato possibile salvare le modifiche

journal.window.entities.visible.text.found.by.ai.in.the.last = rilevate dall'IA negli ultimi 30 giorni. usa la stella per aggiungerle al tuo diario

journal.window.entities.visible.text.has.voiceprint = Ha un'impronta vocale

journal.window.entities.visible.text.hidden = nascosta

journal.window.entities.visible.text.hide = nascondi

journal.window.entities.visible.text.hiding = nascondimento in corso…

journal.window.entities.visible.text.how.does.this.entity.relate.to = (che relazione ha questa entità con la faccetta?)

journal.window.entities.visible.text.loading = caricamento…

journal.window.entities.visible.text.loading.entities = caricamento delle entità…

journal.window.entities.visible.text.loading.this.entity = caricamento di questa entità…

journal.window.entities.visible.text.more.about.hidden = sulle entità nascoste

journal.window.entities.visible.text.name.is.required = il nome è obbligatorio

journal.window.entities.visible.text.names.shaped.like.codes.file.names = nomi che sembrano codici, nomi di file o numeri di richiesta. nessuno ha una nota.

journal.window.entities.visible.text.no.description.click.to.add = nessuna descrizione. clicca per aggiungere…

journal.window.entities.visible.text.no.entities.match.your.search = nessuna entità corrisponde alla tua ricerca.

journal.window.entities.visible.text.no.entity.matches.that.name = nessuna entità corrisponde a quel nome.

journal.window.entities.visible.text.not.attached = non associata

journal.window.entities.visible.text.not.attached.to.any.facets.yet = non ancora associata a nessuna faccetta.

journal.window.entities.visible.text.not.now = non ora

journal.window.entities.visible.text.nothing.here = qui non c'è niente.

journal.window.entities.visible.text.only.in.facets.you.muted = solo nelle faccette che hai silenziato.

journal.window.entities.visible.text.pairs.that.might.be.the.same = coppie che potrebbero essere la stessa persona o la stessa cosa. un'unione non si può annullare.

journal.window.entities.visible.text.people.places.and.things.you.re = persone, luoghi e cose di cui ti occupi

journal.window.entities.visible.text.review.the.group = rivedi il gruppo

journal.window.entities.visible.text.save = salva

journal.window.entities.visible.text.save.changes = salva le modifiche

journal.window.entities.visible.text.saved = salvato!

journal.window.entities.visible.text.saving = salvataggio in corso…

journal.window.entities.visible.text.select.a.facet.to.add.entities = Seleziona una faccetta per aggiungere entità al tuo diario.

journal.window.entities.visible.text.still.working = ancora in corso…

journal.window.entities.visible.text.they.move.to.hidden.where.you = passano a "nascoste" e puoi mostrarle di nuovo. gli agenti connessi non possono accedervi. la tua entità non è mai in questo gruppo.

journal.window.entities.visible.text.try.again = riprova

journal.window.entities.visible.text.undo = annulla

journal.window.entities.visible.text.unhide = mostra di nuovo

journal.window.entities.visible.text.unhiding = ripristino della visibilità…

journal.window.entities.visible.text.unticked.ones.stay.as.they.are = gli elementi non selezionati restano come sono.

journal.window.entities.visible.text.worth.a.look = da vedere

journal.window.entities.visible.text.you = tu

journal.window.entities.voice.heading.count = { $samples_quantity ->
    [one] campioni di voce ({ $samples })
    [many] campioni di voce ({ $samples })
   *[other] campioni di voce ({ $samples })
    }

journal.window.entities.voice.invalid.key = chiave del campione di voce non valida

journal.window.entities.window.explanation.couldn.t.keep.it.separate.it = non è stato possibile tenerla separata. è ancora elencata.

journal.window.entities.window.explanation.couldn.t.keep.them.separate.they = non è stato possibile tenerle separate. sono ancora elencate.

journal.window.entities.window.explanation.couldn.t.merge.it.it.s = non è stato possibile unirla. è ancora elencata.

journal.window.entities.window.explanation.couldn.t.merge.them.they.re = non è stato possibile unirle. sono ancora elencate.

journal.window.entities.window.explanation.couldn.t.search.for.a.merge = non è stato possibile cercare una destinazione per l'unione.

journal.window.entities.window.explanation.failed.to.load.observations = non è stato possibile caricare queste note

journal.window.entities.window.explanation.look.like.an.id = sembrano un ID

journal.window.entities.window.explanation.this.entity.couldn.t.be.loaded = non è stato possibile caricare questa entità, quindi non si può modificare.

journal.window.entities.window.state.text.couldn.t.attach.entity = non è stato possibile associare l'entità

journal.window.entities.window.state.text.couldn.t.detach.entity = non è stato possibile tenere fuori questa entità

journal.window.entities.window.state.text.couldn.t.hide.entity = non è stato possibile nascondere l'entità

journal.window.entities.window.state.text.couldn.t.re.attach.entity = non è stato possibile aggiungere di nuovo questa entità

journal.window.entities.window.state.text.couldn.t.save.description = non è stato possibile salvare la descrizione

journal.window.entities.window.state.text.couldn.t.unhide.entity = non è stato possibile mostrare di nuovo l'entità

journal.window.entities.window.state.text.failed.to.attach = Non è stato possibile associare

journal.window.entities.window.state.text.failed.to.attach.variant2 = non è stato possibile associare

journal.window.entities.window.state.text.failed.to.detach = Non è stato possibile separare

journal.window.entities.window.state.text.failed.to.re.attach = Non è stato possibile associare di nuovo

journal.window.entities.window.state.text.failed.to.save = Non è stato possibile salvare

journal.window.entities.window.state.text.finding.entities = ricerca delle entità…

journal.window.entities.window.state.text.loading.this.entity = caricamento di questa entità…

journal.window.entities.window.state.text.next.page = pagina successiva

journal.window.entities.window.state.text.not.set = non impostato

journal.window.entities.window.state.text.previous.page = pagina precedente

journal.window.entities.window.state.text.suggested.match = corrispondenza suggerita

journal.window.entities.window.state.text.try.again = riprova.

journal.window.facets.activities.calendar.scheduled.title = in quel momento sul tuo calendario: { $meeting_title }

journal.window.facets.activities.copy.action.correct = non è corretto

journal.window.facets.activities.copy.action.edit = modifica

journal.window.facets.activities.copy.action.hide = nascondi

journal.window.facets.activities.copy.action.separate = separa

journal.window.facets.activities.copy.action.separate.yes = separala

journal.window.facets.activities.copy.action.unhide = mostra di nuovo

journal.window.facets.activities.copy.back = indietro

journal.window.facets.activities.copy.cancel = annulla

journal.window.facets.activities.copy.correct.title = non è corretto

journal.window.facets.activities.copy.correct.what = cos'è successo davvero

journal.window.facets.activities.copy.correct.who = chi l'ha detto

journal.window.facets.activities.copy.corrected.by.you = corretto da te

journal.window.facets.activities.copy.cue.edited = modificato da te

journal.window.facets.activities.copy.empty.facet.show.all = mostra tutte le faccette

journal.window.facets.activities.copy.empty.today.heading = ancora niente oggi

journal.window.facets.activities.copy.evidence.open = apri in ricordi ›

journal.window.facets.activities.copy.heading.accounts = fonte dell'attività

journal.window.facets.activities.copy.heading.description = descrizione

journal.window.facets.activities.copy.heading.history = cronologia

journal.window.facets.activities.copy.heading.summary = riepilogo

journal.window.facets.activities.copy.hidden.outline = nascosta

journal.window.facets.activities.copy.history.remove = annulla la modifica

journal.window.facets.activities.copy.history.removed = rimossa

journal.window.facets.activities.copy.history.you.hid = l'hai nascosta

journal.window.facets.activities.copy.history.you.unhid = l'hai mostrata di nuovo

journal.window.facets.activities.copy.home.today.link = tutte le attività di oggi →

journal.window.facets.activities.copy.label.description = descrizione

journal.window.facets.activities.copy.label.title = titolo

journal.window.facets.activities.copy.lines.loading = ricerca delle righe pronunciate…

journal.window.facets.activities.copy.lines.only = solo queste righe

journal.window.facets.activities.copy.lines.others = altre righe pronunciate

journal.window.facets.activities.copy.load.error = non è stato possibile caricare le attività

journal.window.facets.activities.copy.loading = caricamento delle attività…

journal.window.facets.activities.copy.now = ora

journal.window.facets.activities.copy.people.loading = caricamento delle persone nel tuo diario…

journal.window.facets.activities.copy.person.search = trova una persona

journal.window.facets.activities.copy.reason.other = nascosta

journal.window.facets.activities.copy.reason.owner = l'hai nascosta

journal.window.facets.activities.copy.save = salva

journal.window.facets.activities.copy.scope.all.option = tutte le faccette

journal.window.facets.activities.copy.sheet.close = chiudi

journal.window.facets.activities.copy.show.hidden = mostra le attività nascoste

journal.window.facets.activities.copy.speaker.me = io

journal.window.facets.activities.copy.speaker.person = una persona

journal.window.facets.activities.copy.state.removed = rimossa

journal.window.facets.activities.copy.state.removed.by.you = rimossa da te

journal.window.facets.activities.copy.stop.showing.hidden = smetti di mostrare le attività nascoste

journal.window.facets.activities.copy.unhide = mostra di nuovo

journal.window.facets.activities.copy.untimed.heading = senza un orario

journal.window.facets.activities.copy.updating = aggiornamento in corso…

journal.window.facets.activities.empty.facet.day = nessuna attività in { $facet_name } quel giorno

journal.window.facets.activities.evidence.duration.minutes = { $quantity ->
    [one] { $count } min
    [many] { $count } min
   *[other] { $count } min
    }

journal.window.facets.activities.evidence.segments.mixed = { $quantity ->
    [one] 1 segmento da più di una fonte, { $time_range }
    [many] { $count } di segmenti da più di una fonte, { $time_range }
   *[other] { $count } segmenti da più di una fonte, { $time_range }
    }

journal.window.facets.activities.evidence.segments.named = { $quantity ->
    [one] 1 segmento da { $stream_name }, { $time_range }
    [many] { $count } di segmenti da { $stream_name }, { $time_range }
   *[other] { $count } segmenti da { $stream_name }, { $time_range }
    }

journal.window.facets.activities.evidence.segments.unknown = { $quantity ->
    [one] 1 segmento da una fonte sconosciuta, { $time_range }
    [many] { $count } di segmenti da una fonte sconosciuta, { $time_range }
   *[other] { $count } segmenti da una fonte sconosciuta, { $time_range }
    }

journal.window.facets.activities.evidence.show.all.count = { $quantity ->
    [one] mostra { $count } segmento
    [many] mostra tutti i segmenti ({ $count })
   *[other] mostra tutti i segmenti ({ $count })
    }

journal.window.facets.activities.hidden.footer.count = { $quantity ->
    [one] { $count } attività nascosta quel giorno
    [many] { $count } di attività nascoste quel giorno
   *[other] { $count } attività nascoste quel giorno
    }

journal.window.facets.activities.hidden.showing.count = { $quantity ->
    [one] attività nascoste visibili: { $count }
    [many] attività nascoste visibili: { $count }
   *[other] attività nascoste visibili: { $count }
    }

journal.window.facets.activities.history.changed.fields = { $field_group ->
        *[title] hai cambiato il titolo
         [description] hai cambiato la descrizione
         [details] hai cambiato il tuo racconto
         [title-description] hai cambiato il titolo e la descrizione
         [title-details] hai cambiato il titolo e il tuo racconto
         [description-details] hai cambiato la descrizione e il tuo racconto
         [title-description-details] hai cambiato il titolo, la descrizione e il tuo racconto
    }

journal.window.facets.activities.history.changed.unclassified = hai cambiato{ $slot1 }

journal.window.facets.activities.history.corrected.lines = { $quantity ->
    [one] hai corretto l'attribuzione di 1 riga
    [many] hai corretto l'attribuzione di { $count } di righe
   *[other] hai corretto l'attribuzione di { $count } righe
    }

journal.window.facets.activities.history.found.stream = trovata nei segmenti da { $stream_name }

journal.window.facets.activities.history.remove.description = rimuovi: { $recorded_change }

journal.window.facets.activities.history.suggested.agent = suggerita da { $agent }

journal.window.facets.activities.line.correction.help = la tua risposta vale per le righe che selezioni e lascia intatte le voci. per insegnare una voce al tuo diario o riordinare quelle che conosce, vai a { $speakers_start }parlanti{ $speakers_end }.

journal.window.facets.activities.line.drawer.count = { $quantity ->
    [one] 1 riga
    [many] { $count } di righe
   *[other] { $count } righe
    }

journal.window.facets.activities.line.play.time = riproduci la riga alle { $time }

journal.window.facets.activities.line.question.selected = { $quantity ->
    [one] chi ha detto la riga che hai spuntato?
    [many] chi ha detto le righe che hai selezionato ({ $count })?
   *[other] chi ha detto le { $count } righe che hai spuntato?
    }

journal.window.facets.activities.months.short.apr = Apr

journal.window.facets.activities.months.short.aug = Ago

journal.window.facets.activities.months.short.dec = Dic

journal.window.facets.activities.months.short.feb = Feb

journal.window.facets.activities.months.short.jan = Gen

journal.window.facets.activities.months.short.jul = Lug

journal.window.facets.activities.months.short.jun = Giu

journal.window.facets.activities.months.short.mar = Mar

journal.window.facets.activities.months.short.may = Mag

journal.window.facets.activities.months.short.nov = Nov

journal.window.facets.activities.months.short.oct = Ott

journal.window.facets.activities.months.short.sep = Set

journal.window.facets.activities.people.recorded.more = { $quantity ->
    [one] con { $first_person }, { $second_person } e 1 persona in più
    [many] con { $first_person }, { $second_person } più altre persone ({ $others })
   *[other] con { $first_person }, { $second_person } e { $others } persone in più
    }

journal.window.facets.activities.people.recorded.one = con { $person }

journal.window.facets.activities.people.recorded.two = con { $first_person } e { $second_person }

journal.window.facets.activities.response.detail.disallowed.fields = il campo "patch" contiene campi non consentiti: { $field_list }

journal.window.facets.activities.response.detail.previous.answer.unreadable = non è possibile leggere la risposta sostituita da questa modifica: { $read_error }

journal.window.facets.activities.response.detail.segment.outside.activity = { $segment_path } non è un segmento di questa attività

journal.window.facets.activities.response.error.detail.activities.couldn.t.be.updated.right = le attività sono in uso e non è stato possibile aggiornarle. riprova tra poco.

journal.window.facets.activities.response.error.detail.day.must.not.be.after.today = il giorno non deve essere dopo oggi

journal.window.facets.activities.response.error.detail.day.not.found = Giorno non trovato

journal.window.facets.activities.response.error.detail.each.line.names.its.stream.segment = ogni riga indica i campi stream, segment, source e sentence_id

journal.window.facets.activities.response.error.detail.facet.must.not.be.empty = la faccetta non deve essere vuota

journal.window.facets.activities.response.error.detail.invalid.month.format.expected.yyyymm = Formato del mese non valido, atteso { $slot1 }

journal.window.facets.activities.response.error.detail.lines.must.be.a.list.of = il campo "lines" deve contenere un elenco di righe

journal.window.facets.activities.response.error.detail.only.a.record.in.a.group = solo una voce in un gruppo di due o più può essere separata

journal.window.facets.activities.response.error.detail.patch.must.be.a.non.empty = "patch" deve essere un oggetto non vuoto

journal.window.facets.activities.response.error.detail.patch.must.not.be.empty = "patch" non può essere vuoto

journal.window.facets.activities.response.error.detail.playback.must.be.true.or.false = "playback" deve essere true o false

journal.window.facets.activities.response.error.detail.position.timestamp.and.actor.name.the = position, timestamp e actor identificano la modifica da rimuovere

journal.window.facets.activities.response.error.detail.removing.an.edit.needs.the.owner = solo chi possiede il diario può rimuovere una modifica

journal.window.facets.activities.response.error.detail.saying.who.said.a.line.needs = solo chi possiede il diario può indicare chi ha detto una riga

journal.window.facets.activities.response.error.detail.separating.a.group.needs.the.owner = solo chi possiede il diario può separare un gruppo

journal.window.facets.activities.response.error.detail.source.must.be.user = "source" deve essere { $slot1 }

journal.window.facets.activities.response.error.detail.speaker.is.kind.owner.kind.person = "speaker" è { $slot1 }, { $slot2 } o { $slot3 }

journal.window.facets.activities.response.error.detail.title.must.not.be.empty = il titolo non deve essere vuoto

journal.window.facets.activities.response.error.message.activities.couldn.t.be.updated.right = le attività sono in uso e non è stato possibile aggiornarle. riprova tra poco.

journal.window.facets.activities.response.error.message.only.you.can.remove.a.correction = solo tu puoi rimuovere una correzione.

journal.window.facets.activities.response.error.message.only.you.can.say.who.said = solo tu puoi dire chi ha detto queste righe.

journal.window.facets.activities.response.error.message.only.you.can.separate.a.group = solo tu puoi separare un gruppo.

journal.window.facets.activities.response.error.message.that.activity.couldn.t.be.created = non è stato possibile creare l'attività perché esiste già.

journal.window.facets.activities.response.error.message.that.activity.isn.t.in.the = quell'attività non è nella faccetta.

journal.window.facets.activities.response.error.message.that.activity.setting.couldn.t.be = non è stato possibile usare quell'impostazione dell'attività.

journal.window.facets.activities.response.error.message.that.day.couldn.t.be.used = non è stato possibile usare quel giorno.

journal.window.facets.activities.response.error.message.that.edit.couldn.t.be.removed = non è stato possibile rimuovere quella modifica.

journal.window.facets.activities.response.error.message.that.month.couldn.t.be.used = non è stato possibile usare quel mese.

journal.window.facets.activities.response.error.message.that.request.didn.t.finish = quella richiesta non è terminata.

journal.window.facets.activities.response.error.message.this.isn.t.grouped.with.anything = questa voce non fa parte di alcun gruppo.

journal.window.facets.activities.response.error.message.this.record.is.being.moved.you = spostamento della voce in corso. potrai modificarla appena termina.

journal.window.facets.activities.response.error.message.who.said.those.lines.couldn.t = non è stato possibile salvare chi ha detto quelle righe.

journal.window.facets.activities.scope.selected.facet = stai vedendo { $facet_name }

journal.window.facets.activities.timeline.item.hidden = { $time_range }, { $facet_name }, attività nascosta: { $activity_title }

journal.window.facets.activities.timeline.item.hidden.source = { $time_range }, { $facet_name }, { $stream_name }, attività nascosta: { $activity_title }

journal.window.facets.activities.timeline.item.visible = { $time_range }, { $facet_name }: { $activity_title }

journal.window.facets.activities.timeline.item.visible.source = { $time_range }, { $facet_name }, { $stream_name }: { $activity_title }

journal.window.facets.activities.window.explanation.a.line.shows.the.wrong.person = una riga è attribuita alla persona sbagliata

journal.window.facets.activities.window.explanation.activities.appear.here.a.little.while = le attività compaiono qui poco dopo la fine e possono ampliarsi man mano che arrivano nuovi elementi.

journal.window.facets.activities.window.explanation.added.with.the.solstone.command = aggiunta con il comando di solstone

journal.window.facets.activities.window.explanation.as.the.day.goes.on.activities = nel corso della giornata qui compaiono le attività basate su ciò che condividi.

journal.window.facets.activities.window.explanation.can.t.be.read.right.now = non si può leggere ora

journal.window.facets.activities.window.explanation.changed.with.the.solstone.command = cambiata con il comando di solstone

journal.window.facets.activities.window.explanation.couldn.t.load.the.people.in = non è stato possibile caricare le persone nel tuo diario.

journal.window.facets.activities.window.explanation.couldn.t.remove.that.try.again = non è stato possibile rimuoverlo. riprova tra poco.

journal.window.facets.activities.window.explanation.couldn.t.save.that.try.again = non è stato possibile salvarlo. riprova tra poco.

journal.window.facets.activities.window.explanation.couldn.t.save.your.changes.are = non è stato possibile salvare. le tue modifiche sono ancora qui, quindi puoi riprovare.

journal.window.facets.activities.window.explanation.found.in.segments.from.an.unknown = trovata in segmenti provenienti da una fonte sconosciuta

journal.window.facets.activities.window.explanation.found.in.segments.from.more.than = trovata in segmenti provenienti da più di una fonte

journal.window.facets.activities.window.explanation.grew.as.more.of.it.came = si è ampliata con l'arrivo di nuovi elementi

journal.window.facets.activities.window.explanation.hidden.it.s.still.in.your = nascosta dalle viste, dalla ricerca e dalle nuove richieste degli agenti. è ancora nel tuo diario.

journal.window.facets.activities.window.explanation.hidden.with.the.solstone.command = nascosta con il comando di solstone

journal.window.facets.activities.window.explanation.it.won.t.join.this.group = resterà separata da questo gruppo. non verrà eliminato nulla.

journal.window.facets.activities.window.explanation.lines.your.journal.credits.to.you = righe che il tuo diario attribuisce a te

journal.window.facets.activities.window.explanation.more.than.one.source = più di una fonte

journal.window.facets.activities.window.explanation.no.activities.on.this.day = nessuna attività quel giorno

journal.window.facets.activities.window.explanation.no.longer.in.your.journal = non più nel tuo diario

journal.window.facets.activities.window.explanation.no.one.in.your.journal.matches = nessuna persona nel tuo diario corrisponde alla ricerca.

journal.window.facets.activities.window.explanation.on.your.calendar.then = sul tuo calendario in quel momento

journal.window.facets.activities.window.explanation.other.facets.have.activities.on.this = quel giorno ci sono attività in altre faccette.

journal.window.facets.activities.window.explanation.part.of.it.removed = rimossa in parte

journal.window.facets.activities.window.explanation.pick.an.activity.to.see.what = scegli un'attività per vedere su quali elementi si basa.

journal.window.facets.activities.window.explanation.say.it.the.way.you.d = dillo come lo diresti a un amico: chi ha fatto cosa, cos'è stato deciso, cos'è ancora aperto.

journal.window.facets.activities.window.explanation.seen.as.cancelled.or.declined = risulta annullata o rifiutata

journal.window.facets.activities.window.explanation.some.of.those.lines.aren.t = alcune di quelle righe non fanno parte di questa attività.

journal.window.facets.activities.window.explanation.someone.i.don.t.know = qualcuno che non conosco

journal.window.facets.activities.window.explanation.tell.your.journal.in.your.own = di' al tuo diario con le tue parole

journal.window.facets.activities.window.explanation.that.changed.since.it.was.shown = la situazione è cambiata da quando l'hai vista. ecco com'è adesso.

journal.window.facets.activities.window.explanation.that.person.can.t.be.chosen = quella persona non può essere scelta. scegli qualcun altro, o qualcuno che non conosci.

journal.window.facets.activities.window.explanation.the.journal.adds.activities.as.it = il diario aggiunge attività mentre elabora ciò che hai condiviso.

journal.window.facets.activities.window.explanation.these.lines.can.t.take.an = per queste righe non puoi indicare chi ha parlato. puoi raccontare al tuo diario cos'è successo.

journal.window.facets.activities.window.explanation.these.lines.have.changed.since.they = queste righe sono cambiate da quando sono state mostrate. torna indietro e aprile di nuovo.

journal.window.facets.activities.window.explanation.this.was.a.recording.or.video = era una registrazione o un video in riproduzione

journal.window.facets.activities.window.explanation.tick.the.lines.you.want.to = spunta prima le righe che vuoi correggere.

journal.window.facets.activities.window.explanation.unhidden.with.the.solstone.command = mostrata di nuovo con il comando di solstone

journal.window.facets.activities.window.explanation.unhide.the.day.on.the.body = mostra di nuovo il giorno nella vista del corpo

journal.window.facets.activities.window.explanation.what.it.s.based.on = su quali elementi si basa

journal.window.facets.activities.window.explanation.who.said.the.lines.you.ticked = chi ha detto le righe che hai spuntato?

journal.window.facets.activities.window.explanation.yes.it.was.playing = sì, era in riproduzione

journal.window.facets.activities.window.explanation.you.hid.this.day.s.body = hai nascosto i dati del corpo di questo giorno

journal.window.facets.activities.window.explanation.you.said.this.was.a.recording = hai detto che era una registrazione o un video in riproduzione

journal.window.facets.activities.window.explanation.you.told.your.journal.what.happened = hai detto al tuo diario cos'è successo

journal.window.facets.activities.window.explanation.your.account.of.it = il tuo racconto

journal.window.facets.activities.window.explanation.your.earlier.answers.about.who.spoke = le tue risposte precedenti su chi ha parlato qui non si possono leggere, quindi questa non è stata salvata.

journal.window.facets.activities.window.explanation.your.journal.doesn.t.know.which = il tuo diario non sa ancora quale persona sei, quindi non può segnare le righe come tue.

journal.window.facets.activities.window.explanation.your.journal.will.think.this.through = il tuo diario ci ragionerà di nuovo, come qualcosa che hai guardato o ascoltato, senza nessun altro che partecipi.

journal.window.facets.awareness.response.detail.multiple.import.answers = fornisci esattamente uno di { $slot1 }; ricevuto { $answer_list }

journal.window.facets.awareness.response.detail.unknown.section = nessuna sezione awareness chiamata '{ $section_name }'

journal.window.facets.awareness.response.detail.unreadable.settings = non è stato possibile leggere il tuo file delle impostazioni in { $settings_path }. le tue impostazioni non sono state cambiate. ripara il file o ripristina { $slot3 } da un backup, poi riprova.

journal.window.facets.awareness.response.error.detail.kind.is.required = il campo "kind" è obbligatorio

journal.window.facets.awareness.response.error.detail.no.request.body = nessun corpo della richiesta

journal.window.facets.awareness.response.error.detail.request.body.must.be.a.json = il corpo della richiesta deve essere un oggetto { $slot1 }

journal.window.facets.awareness.response.error.message.a.required.field.is.missing = manca un campo obbligatorio.

journal.window.facets.awareness.response.error.message.one.of.those.values.couldn.t = non è stato possibile usare uno di quei valori.

journal.window.facets.awareness.response.error.message.that.json.request.couldn.t.be = non è stato possibile leggere quella richiesta { $slot1 }.

journal.window.facets.awareness.response.error.message.that.part.of.your.journal.couldn = non è stato possibile trovare quella parte del tuo diario.

journal.window.facets.awareness.response.error.message.that.request.didn.t.finish = quella richiesta non è terminata.

journal.window.facets.awareness.response.error.message.that.request.had.no.data.in = quella richiesta non conteneva dati.

journal.window.facets.awareness.response.error.message.the.awareness.operation.is.busy = L'operazione awareness è in corso.

journal.window.facets.awareness.response.error.message.your.settings.couldn.t.be.read = non è stato possibile leggere le impostazioni.

journal.window.facets.awareness.response.imports.busy.detail = importazioni in corso. riprova

journal.window.facets.awareness.response.one.import.answer = scegli una sola opzione tra { $slot1 }

journal.window.facets.curation.ambiguity.question = quale elemento corrisponde a "{ $ambiguous_name }"?

journal.window.facets.curation.button.label.try.again = riprova

journal.window.facets.curation.disclosure.label.source.evidence = prova della fonte

journal.window.facets.curation.disclosure.label.technical.details = dettagli tecnici

journal.window.facets.curation.evidence.showing.partial = { $shown_quantity ->
    [one] elementi visibili: { $shown } su { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    [many] elementi visibili: { $shown } su { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
   *[other] elementi visibili: { $shown } su { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    }

journal.window.facets.curation.evidence.total.pieces = { $quantity ->
    [one] 1 momento
    [many] { $count } di momenti
   *[other] { $count } momenti
    }

journal.window.facets.curation.facet.additional.names = compare anche come { $alias_list }.

journal.window.facets.curation.facet.create.question = creare la faccetta "{ $facet_name }"?

journal.window.facets.curation.facet.dismissed.receipt = hai ignorato "{ $facet_name }". questa faccetta non verrà più suggerita.

journal.window.facets.curation.list.items = { $preceding_items } e { $last_item }

journal.window.facets.curation.pair.listen = ascolta

journal.window.facets.curation.placeholder.this.is.a.speaker.label.not = questa è un'etichetta per il parlante, non un nome

journal.window.facets.curation.preview.activities.count = { $quantity ->
    [one] voci di attività modificate: { $count }
    [many] voci di attività modificate: { $count }
   *[other] voci di attività modificate: { $count }
    }

journal.window.facets.curation.preview.aliases = alias aggiunti: { $aliases }

journal.window.facets.curation.preview.emails.count = { $quantity ->
    [one] indirizzi email aggiunti: { $count }
    [many] indirizzi email aggiunti: { $count }
   *[other] indirizzi email aggiunti: { $count }
    }

journal.window.facets.curation.preview.facet.links = { $moved_quantity ->
    [one] collegamenti delle faccette: { $moved } spostato, { $merged_quantity ->
        [one] { $merged } unito
        [many] { $merged } uniti
       *[other] { $merged } uniti
    }
    [many] collegamenti delle faccette: { $moved } spostati, { $merged_quantity ->
        [one] { $merged } unito
        [many] { $merged } uniti
       *[other] { $merged } uniti
    }
   *[other] collegamenti delle faccette: { $moved } spostati, { $merged_quantity ->
        [one] { $merged } unito
        [many] { $merged } uniti
       *[other] { $merged } uniti
    }
    }

journal.window.facets.curation.preview.notes.count = { $quantity ->
    [one] note associate al nome che confluisce: { $count }
    [many] note associate al nome che confluisce: { $count }
   *[other] note associate al nome che confluisce: { $count }
    }

journal.window.facets.curation.preview.observations.count = { $quantity ->
    [one] note spostate: { $count }
    [many] note spostate: { $count }
   *[other] note spostate: { $count }
    }

journal.window.facets.curation.preview.speaker.labels.count = { $quantity ->
    [one] etichette dei parlanti modificate: { $count }
    [many] etichette dei parlanti modificate: { $count }
   *[other] etichette dei parlanti modificate: { $count }
    }

journal.window.facets.curation.preview.speaker.segments = { $labels_quantity ->
    [one] etichette dei parlanti aggiornate: { $labels } etichetta, { $corrections_quantity ->
        [one] { $corrections } correzione
        [many] { $corrections } di correzioni
       *[other] { $corrections } correzioni
    }
    [many] etichette dei parlanti aggiornate: { $labels } di etichette, { $corrections_quantity ->
        [one] { $corrections } correzione
        [many] { $corrections } di correzioni
       *[other] { $corrections } correzioni
    }
   *[other] etichette dei parlanti aggiornate: { $labels } etichette, { $corrections_quantity ->
        [one] { $corrections } correzione
        [many] { $corrections } di correzioni
       *[other] { $corrections } correzioni
    }
    }

journal.window.facets.curation.preview.voice.samples = { $added_quantity ->
    [one] campioni vocali spostati: { $added } aggiunto, { $total_quantity ->
        [one] { $total } in totale
        [many] { $total } in totale
       *[other] { $total } in totale
    }
    [many] campioni vocali spostati: { $added } aggiunti, { $total_quantity ->
        [one] { $total } in totale
        [many] { $total } in totale
       *[other] { $total } in totale
    }
   *[other] campioni vocali spostati: { $added } aggiunti, { $total_quantity ->
        [one] { $total } in totale
        [many] { $total } in totale
       *[other] { $total } in totale
    }
    }

journal.window.facets.curation.response.batch.candidate.identity.missing = alla candidata manca facet, source_slug o target_slug

journal.window.facets.curation.response.candidate.absent = candidata non trovata

journal.window.facets.curation.response.candidate.accept.status = non è possibile accettare la candidata con stato{ $slot1 }{ $status }

journal.window.facets.curation.response.candidate.dismiss.status = non è possibile ignorare la candidata con stato{ $slot1 }{ $status }

journal.window.facets.curation.response.candidate.kept.name.missing = "{ $name }" è già unita a "{ $kept }", senza conservarne il nome. aggiungi "{ $name }" ai nomi alternativi di "{ $kept }" nella pagina delle entità, poi accetta di nuovo.

journal.window.facets.curation.response.candidate.preview.status = non è possibile vedere l'anteprima della candidata con stato{ $slot1 }{ $status }

journal.window.facets.curation.response.copy.action.failed = non è andato a buon fine. riprova.

journal.window.facets.curation.response.copy.ambiguity.body = quale elemento corrisponde a "{ $slot1 }"?

journal.window.facets.curation.response.copy.ambiguity.choose.action = scegli { $slot1 }

journal.window.facets.curation.response.copy.ambiguity.dismiss.action = nessuno di questi

journal.window.facets.curation.response.copy.ambiguity.origin.label = notato in

journal.window.facets.curation.response.copy.empty.state = niente da rivedere al momento.

journal.window.facets.curation.response.copy.entity.batch.confirm.dismiss.action = tieni tutti separati

journal.window.facets.curation.response.copy.entity.batch.confirm.merge.action = unisci tutti

journal.window.facets.curation.response.copy.entity.batch.dismiss.action = tieni separate le coppie selezionate

journal.window.facets.curation.response.copy.entity.batch.dismiss.lead = queste coppie saranno tenute separate:

journal.window.facets.curation.response.copy.entity.batch.dismiss.summary = coppie tenute separate: { $slot1 } su { $slot2 }.

journal.window.facets.curation.response.copy.entity.batch.failed.note = { $slot1 } richiedono ancora attenzione qui sotto.

journal.window.facets.curation.response.copy.entity.batch.merge.action = unisci le coppie selezionate

journal.window.facets.curation.response.copy.entity.batch.merge.lead = queste coppie saranno unite. le unioni non si possono annullare:

journal.window.facets.curation.response.copy.entity.batch.merge.summary = coppie unite: { $slot1 } su { $slot2 }.

journal.window.facets.curation.response.copy.entity.body = "{ $slot1 }" e "{ $slot2 }" sembrano la stessa entità. vuoi unirle?

journal.window.facets.curation.response.copy.entity.cancel.action = annulla

journal.window.facets.curation.response.copy.entity.confirm.action = conferma l'unione

journal.window.facets.curation.response.copy.entity.dismiss.action = tieni separati

journal.window.facets.curation.response.copy.entity.done.for.now.action = per ora ho finito

journal.window.facets.curation.response.copy.entity.facets.label = (in { $slot1 })

journal.window.facets.curation.response.copy.entity.group.lede = queste { $slot1 } coppie si somigliano. uniscile per tenere in ordine i nomi.

journal.window.facets.curation.response.copy.entity.merge.action = unisci

journal.window.facets.curation.response.copy.entity.preview.empty = non servono modifiche al diario per questa unione.

journal.window.facets.curation.response.copy.entity.preview.errors = alcuni aggiornamenti dei segmenti possono richiedere attenzione.

journal.window.facets.curation.response.copy.entity.preview.lead = prima di unire, ecco cosa cambierà. un'unione non si può annullare.

journal.window.facets.curation.response.copy.entity.progress.label = riviste: { $slot1 } · da rivedere: { $slot2 }

journal.window.facets.curation.response.copy.entity.select.all.action = seleziona tutto

journal.window.facets.curation.response.copy.entity.show.rest.action = mostra il resto ({ $slot1 })

journal.window.facets.curation.response.copy.facet.body = l'attività del diario non si adatta alle tue faccette. vuoi creare la faccetta "{ $slot1 }"?

journal.window.facets.curation.response.copy.facet.create.action = crea la faccetta

journal.window.facets.curation.response.copy.facet.dismiss.action = non suggerire più

journal.window.facets.curation.response.copy.heading = suggerimenti

journal.window.facets.curation.response.copy.preview.activities = voci di attività modificate

journal.window.facets.curation.response.copy.preview.akas.label = alias aggiunti

journal.window.facets.curation.response.copy.preview.emails.label = indirizzi email aggiunti

journal.window.facets.curation.response.copy.preview.facets.label = collegamenti delle faccette

journal.window.facets.curation.response.copy.preview.labels = etichette dei parlanti modificate

journal.window.facets.curation.response.copy.preview.notes.source = note associate al nome che confluisce

journal.window.facets.curation.response.copy.preview.observations.label = note spostate

journal.window.facets.curation.response.copy.preview.partial = l'unione comprende anche i collegamenti delle faccette e le foto.

journal.window.facets.curation.response.copy.preview.segments.label = etichette dei parlanti aggiornate

journal.window.facets.curation.response.copy.preview.voiceprints.label = campioni vocali spostati

journal.window.facets.curation.response.copy.repair.required = { $slot1 } { $slot2 }

journal.window.facets.curation.response.copy.review.restore.action = rimetti tra i suggerimenti da rivedere

journal.window.facets.curation.response.copy.speaker.body = "{ $slot1 }" e "{ $slot2 }" potrebbero essere lo stesso parlante. vuoi unirli?

journal.window.facets.curation.response.copy.speaker.candidate.pair.body = due voci nel tuo diario si somigliano. vuoi unirle?

journal.window.facets.curation.response.copy.speaker.candidate.pair.dismiss.action = tieni separate le voci

journal.window.facets.curation.response.copy.speaker.candidate.pair.intervals.label = intervalli

journal.window.facets.curation.response.copy.speaker.candidate.pair.merge.action = unisci le voci

journal.window.facets.curation.response.copy.speaker.candidate.pair.similarity.label = coseno

journal.window.facets.curation.response.copy.speaker.candidate.pair.source.label = voce 1

journal.window.facets.curation.response.copy.speaker.candidate.pair.target.label = voce 2

journal.window.facets.curation.response.copy.speaker.dismiss.action = tieni separate le voci

journal.window.facets.curation.response.copy.speaker.merge.action = rivedi l'unione

journal.window.facets.curation.response.detail.missing.field = Manca { $field_name }

journal.window.facets.curation.response.detail.unknown.group = gruppo di curation sconosciuto: { $group }

journal.window.facets.curation.response.detail.unreadable.settings = non è stato possibile leggere il tuo file delle impostazioni in { $settings_path }. le tue impostazioni non sono state cambiate. ripara il file o ripristina { $slot3 } da un backup, poi riprova.

journal.window.facets.curation.response.entity.busy.detail = unioni suggerite in elaborazione. riprova

journal.window.facets.curation.response.error.detail.key.does.not.match.anchor.a = la chiave non corrisponde a { $slot1 }

journal.window.facets.curation.response.error.detail.key.does.not.match.source.id = la chiave non corrisponde a { $slot1 }

journal.window.facets.curation.response.error.message.a.required.field.is.missing = manca un campo obbligatorio.

journal.window.facets.curation.response.error.message.one.of.those.values.couldn.t = non è stato possibile usare uno di quei valori.

journal.window.facets.curation.response.error.message.that.entity.operation.couldn.t.be = non è stato possibile completare quell'operazione sull'entità.

journal.window.facets.curation.response.error.message.that.list.isn.t.one.curation = questa lista non è consultabile per pagine in curation.

journal.window.facets.curation.response.error.message.the.entity.operation.is.busy = L'operazione sull'entità è in corso.

journal.window.facets.curation.response.error.message.your.settings.couldn.t.be.read = non è stato possibile leggere le impostazioni.

journal.window.facets.curation.response.pair.already.confirmed = non è possibile unire due candidate confermate

journal.window.facets.curation.response.pair.already.merged = la coppia di candidate è già unita

journal.window.facets.curation.response.pair.anchor.absent = riferimento della candidata non trovato

journal.window.facets.curation.response.pair.below.threshold = la coppia di candidate è sotto la soglia di revisione

journal.window.facets.curation.response.pair.rejected = non è possibile unire la candidata rifiutata

journal.window.facets.curation.response.speaker.busy.detail = i suggerimenti sui parlanti sono in elaborazione. riprova

journal.window.facets.curation.speaker.merge.question = "{ $source_name }" e "{ $target_name }" potrebbero essere lo stesso parlante. vuoi unirli?

journal.window.facets.curation.status.text.restore.to.review = riporta in revisione

journal.window.facets.curation.suggestion.display.text.another.change.is.in.progress.try = un'altra modifica è in corso. riprova tra poco.

journal.window.facets.curation.suggestion.display.text.automatic.review = revisione automatica

journal.window.facets.curation.suggestion.display.text.couldn.t.apply.that.choice.refresh = non è stato possibile applicare quella scelta. ricarica i suggerimenti e riprova.

journal.window.facets.curation.suggestion.display.text.couldn.t.save.that.change.try = non è stato possibile salvare quella modifica. riprova.

journal.window.facets.curation.suggestion.display.text.facet.suggestions = suggerimenti di faccette

journal.window.facets.curation.suggestion.display.text.names.to.clarify = nomi da chiarire

journal.window.facets.curation.suggestion.display.text.possible.duplicate.voices = possibili voci duplicate

journal.window.facets.curation.suggestion.display.text.show.more = mostra altro

journal.window.facets.curation.suggestion.display.text.this.suggestion.or.one.of.its = questo suggerimento o una delle sue corrispondenze non è più disponibile. ricarica i suggerimenti.

journal.window.facets.curation.suggestions.accept = accetta

journal.window.facets.curation.suggestions.account.attributed.agent = il tuo racconto, come l'ha scritto { $agent_name }

journal.window.facets.curation.suggestions.basis.agent.journal.shows = { $agent_name } dice di averlo notato nel tuo diario

journal.window.facets.curation.suggestions.basis.agent.my.own.work = { $agent_name } dice di saperlo di prima mano

journal.window.facets.curation.suggestions.basis.agent.outside.source = { $agent_name } dice di averlo trovato fuori dal tuo diario

journal.window.facets.curation.suggestions.basis.agent.owner.said = { $agent_name } dice che glielo hai detto

journal.window.facets.curation.suggestions.cancel = annulla

journal.window.facets.curation.suggestions.dismiss = ignora

journal.window.facets.curation.suggestions.earlier.accepted = l'hai accettato

journal.window.facets.curation.suggestions.earlier.agent = un agente precedente

journal.window.facets.curation.suggestions.earlier.dismissed = l'hai ignorato

journal.window.facets.curation.suggestions.earlier.in.duplicates = nei possibili duplicati

journal.window.facets.curation.suggestions.earlier.not.accepted = non accettato

journal.window.facets.curation.suggestions.earlier.stale = già cambiato

journal.window.facets.curation.suggestions.edit = modifica

journal.window.facets.curation.suggestions.edit.name.label = nome

journal.window.facets.curation.suggestions.filter.empty.agent = non c'è niente in attesa da { $agent_name }.

journal.window.facets.curation.suggestions.filter.only.agent = solo da { $agent_name }.

journal.window.facets.curation.suggestions.group = dai tuoi agenti

journal.window.facets.curation.suggestions.keep.name = nome da usare

journal.window.facets.curation.suggestions.kind.name = un nome

journal.window.facets.curation.suggestions.kind.same.person = la stessa persona

journal.window.facets.curation.suggestions.kind.what.happened = cos'è successo davvero

journal.window.facets.curation.suggestions.kind.who.said.it = chi l'ha detto

journal.window.facets.curation.suggestions.lines.assigned.named =
    { $quantity ->
    [one] questa riga è stata detta da { $speaker }
    [many] queste { $count } righe sono state dette da { $speaker }
   *[other] queste { $count } righe sono state dette da { $speaker }
    }

journal.window.facets.curation.suggestions.lines.assigned.owner =
    { $quantity ->
    [one] questa riga è stata detta da { $speaker_start }te{ $speaker_end }
    [many] queste { $count } righe sono state dette da { $speaker_start }te{ $speaker_end }
   *[other] queste { $count } righe sono state dette da { $speaker_start }te{ $speaker_end }
    }

journal.window.facets.curation.suggestions.lines.assigned.unknown =
    { $quantity ->
    [one] questa riga è stata detta da { $speaker_start }qualcuno che non conosci{ $speaker_end }
    [many] queste { $count } righe sono state dette da { $speaker_start }qualcuno che non conosci{ $speaker_end }
   *[other] queste { $count } righe sono state dette da { $speaker_start }qualcuno che non conosci{ $speaker_end }
    }

journal.window.facets.curation.suggestions.name.alias = { $former_name }, noto anche come { $new_name }

journal.window.facets.curation.suggestions.name.change = { $former_name } → { $new_name }

journal.window.facets.curation.suggestions.now = il tuo diario dice

journal.window.facets.curation.suggestions.now.people = il tuo diario ha

journal.window.facets.curation.suggestions.ok = ok

journal.window.facets.curation.suggestions.open = apri

journal.window.facets.curation.suggestions.open.activity = apri l'attività

journal.window.facets.curation.suggestions.open.duplicates = apri i possibili duplicati

journal.window.facets.curation.suggestions.open.lines = apri le righe

journal.window.facets.curation.suggestions.open.person.name = apri { $person_name }

journal.window.facets.curation.suggestions.person.facet.membership = in { $facet_list }

journal.window.facets.curation.suggestions.person.notes.count = { $quantity ->
    [one] 1 nota
    [many] { $count } di note
   *[other] { $count } note
    }

journal.window.facets.curation.suggestions.receipt.accepted.alias = accettato il suggerimento di { $agent_name }. { $former_name } si chiama anche { $new_name } ora.

journal.window.facets.curation.suggestions.receipt.accepted.ask = accettato il suggerimento di { $agent_name }. il tuo diario ci ragionerà di nuovo.

journal.window.facets.curation.suggestions.receipt.accepted.ask.unconfirmed = accettato il suggerimento di { $agent_name } e salvato, ma il tuo diario non ha potuto confermare che ci ragionerà di nuovo.

journal.window.facets.curation.suggestions.receipt.accepted.merged.people = accettato il suggerimento di { $agent_name }. { $merged_name } e { $kept_name } ora sono una persona sola, di nome { $kept_name }.

journal.window.facets.curation.suggestions.receipt.accepted.partial = accettato il suggerimento di { $agent_name } per questa attività. non è stato possibile aggiornare alcune altre attività.

journal.window.facets.curation.suggestions.receipt.accepted.rename = accettato il suggerimento di { $agent_name }. { $former_name } ora è { $new_name }.

journal.window.facets.curation.suggestions.receipt.accepted.simple = accettato il suggerimento di { $agent_name }.

journal.window.facets.curation.suggestions.receipt.dismissed.agent = ignorato. se { $agent_name } lo suggerisce di nuovo, a { $agent_name } viene detto che hai già detto di no.

journal.window.facets.curation.suggestions.receipt.undone.alias = annullato. { $new_name } non è più un altro nome per { $former_name }.

journal.window.facets.curation.suggestions.receipt.undone.rename = annullato. { $new_name } è di nuovo { $former_name }.

journal.window.facets.curation.suggestions.retry = riprova

journal.window.facets.curation.suggestions.show.all = mostra ogni agente

journal.window.facets.curation.suggestions.show.more = mostra altro

journal.window.facets.curation.suggestions.stale.changed.after.agent = questo è cambiato dopo che { $agent_name } l'ha suggerito, quindi non c'è niente da accettare. ecco com'è ora:

journal.window.facets.curation.suggestions.stale.chip = già cambiato

journal.window.facets.curation.suggestions.stale.pair.changed.after.agent = { $agent_name } ha fatto questa proposta, ma nel frattempo { $first_name } o { $second_name } è cambiato. quindi non c'è niente da accettare.

journal.window.facets.curation.suggestions.stale.pair.journal.candidate = il tuo diario sta già chiedendo se { $first_name } e { $second_name } sono la stessa persona. puoi rispondere nei possibili duplicati.

journal.window.facets.curation.suggestions.stale.pair.journal.question = il tuo diario ha una sua domanda su { $first_name } e { $second_name }, quindi qui non c'è niente da accettare.

journal.window.facets.curation.suggestions.stale.pair.owner.answered = hai già tenuto separati { $first_name } e { $second_name }, quindi non c'è niente da accettare.

journal.window.facets.curation.suggestions.suggested = suggerito

journal.window.facets.curation.suggestions.then = se accetti

journal.window.facets.curation.suggestions.then.account.days = il tuo diario ragiona di nuovo su questa attività con il tuo racconto, e su { $affected_days }.

journal.window.facets.curation.suggestions.then.activities.days =
    { $quantity ->
    [one] il tuo diario ragiona di nuovo su questa attività, e su { $affected_days }.
    [many] il tuo diario ragiona di nuovo su queste { $count } attività, e su { $affected_days }.
   *[other] il tuo diario ragiona di nuovo su queste { $count } attività, e su { $affected_days }.
    }

journal.window.facets.curation.suggestions.then.alias.name = il tuo diario chiama questa persona anche { $new_name }. la versione precedente resta nella cronologia delle versioni, dove puoi ripristinarla.

journal.window.facets.curation.suggestions.then.merge.people = il tuo diario tiene una persona chiamata { $kept_name }, chiamata anche { $merged_name }, e sposta su di lei tutto ciò che è associato a { $merged_name }. un'unione non si può annullare.

journal.window.facets.curation.suggestions.then.retain.previous.name = il tuo diario chiama questa persona { $new_name } d'ora in poi. { $former_name } resta nella cronologia delle versioni, dove puoi ripristinarlo.

journal.window.facets.curation.suggestions.undo = annulla

journal.window.facets.curation.suggestions.undone.plain = annullato.

journal.window.facets.curation.suggestions.updating = aggiornamento in corso…

journal.window.facets.curation.suggestions.why = perché

journal.window.facets.curation.text.loading.suggestions = caricamento dei suggerimenti…

journal.window.facets.curation.visible.text.cluster = raggruppamento:

journal.window.facets.curation.visible.text.could.not.load.suggestions = non è stato possibile caricare i suggerimenti.

journal.window.facets.curation.visible.text.day = giorno:

journal.window.facets.curation.visible.text.loading.suggestions = caricamento dei suggerimenti…

journal.window.facets.curation.visible.text.segment = segmento:

journal.window.facets.curation.visible.text.source = fonte:

journal.window.facets.curation.visible.text.stream = flusso:

journal.window.facets.curation.window.explanation.a.close.spelling.match.was.chosen = è stata scelta automaticamente una corrispondenza con grafia simile

journal.window.facets.curation.window.explanation.couldn.t.accept.that.so.nothing = non è stato possibile accettarlo, quindi non è cambiato niente. riprova tra un momento.

journal.window.facets.curation.window.explanation.couldn.t.load.what.your.agents = non è stato possibile caricare ciò che i tuoi agenti hanno suggerito.

journal.window.facets.curation.window.explanation.couldn.t.undo.that.because.you = non è stato possibile annullarlo, perché l'hai cambiato dopo. la tua modifica resta.

journal.window.facets.curation.window.explanation.earlier.from.your.agents = prima dai tuoi agenti

journal.window.facets.curation.window.explanation.merge.them.into.one.person = uniscili in una persona sola

journal.window.facets.curation.window.explanation.possible.duplicate.speaker.names = possibili nomi di parlante duplicati

journal.window.facets.curation.window.explanation.saved.for.some.activities = salvato per alcune attività

journal.window.facets.curation.window.explanation.that.didn.t.go.through.try = non è andato a buon fine. riprova.

journal.window.facets.curation.window.explanation.the.names.have.little.in.common = i nomi hanno poco in comune

journal.window.facets.curation.window.explanation.the.suggested.entity.is.no.longer = l'entità suggerita non è più qui

journal.window.facets.curation.window.explanation.the.suggested.entity.is.not.a = nessuna delle entità suggerite qui è salvata come persona. se una di queste è una persona, imposta il suo tipo su persona nella vista delle entità.

journal.window.facets.curation.window.explanation.this.can.t.be.accepted.right = questo non si può accettare ora.

journal.window.facets.curation.window.explanation.this.was.a.recording.or.video = era una registrazione o un video in riproduzione

journal.window.facets.curation.window.explanation.undone.but.your.journal.couldn.t = annullato, ma il tuo diario non ha potuto confermare che ci ragionerà di nuovo.

journal.window.facets.curation.window.explanation.undone.your.journal.will.think.about = annullato. il tuo diario ci ragionerà di nuovo senza quella modifica.

journal.window.facets.curation.window.explanation.what.you.accept.is.kept.as = ciò che accetti viene conservato come il tuo racconto personale.

journal.window.facets.curation.window.explanation.you.accepted.it.then.undid.it = l'hai accettato, poi l'hai annullato

journal.window.facets.curation.window.explanation.you.kept.them.separate = li hai tenuti separati

journal.window.facets.curation.window.explanation.your.account.of.it = il tuo racconto

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so = il tuo diario non ha risposto. forse l'operazione è già riuscita. se riprovi, non verrà eseguita due volte.

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so.variant2 = il tuo diario non ha risposto. forse il suggerimento è già stato accettato. se riprovi, non verrà accettato due volte.

journal.window.facets.curation.window.explanation.your.journal.will.think.this.through = il tuo diario ci ragionerà di nuovo, come qualcosa che hai guardato o ascoltato, senza nessun altro che partecipi.

journal.window.facets.experiences.people.empty.detail = quando ti colleghi con qualcuno o crei un gruppo, ciò che condividi con quella persona o quel gruppo compare qui.

journal.window.location.day.area.unnamed = nessuna località identificata nelle vicinanze ({ $area })

journal.window.location.day.checkin = un check-in { $location }, pubblicato: { $time }.

journal.window.location.day.empty = la posizione è stata conservata, ma non è stato possibile dare un nome a nessuna lettura.

journal.window.location.day.heading = posizione del { $date }

journal.window.location.day.instant = alle { $time }

journal.window.location.day.moment = { $date } alle { $clock }

journal.window.location.day.nearby.list = vicino a { $leading } e a { $last }

journal.window.location.day.place.context = { $specific }; { $broader }

journal.window.location.day.place.inside = a { $place } in { $inside }

journal.window.location.day.place.named = nel luogo "{ $owner_name }" (un nome scelto da te); { $location }

journal.window.location.day.readings.area = { $quantity ->
    [one] letture { $area }, { $when }: { $count } lettura; fonte: { $device }.
    [many] letture { $area }, { $when }: { $count } di letture; fonte: { $device }.
   *[other] letture { $area }, { $when }: { $count } letture; fonte: { $device }.
    }

journal.window.location.day.readings.area.approximate = { $quantity ->
    [one] letture { $area }, { $when }: { $count } lettura approssimativa; fonte: { $device }.
    [many] letture { $area }, { $when }: { $count } di letture approssimative; fonte: { $device }.
   *[other] letture { $area }, { $when }: { $count } letture approssimative; fonte: { $device }.
    }

journal.window.location.day.readings.unlocated = { $quantity ->
    [one] letture, { $when }: { $count } lettura; fonte: { $device }.
    [many] letture, { $when }: { $count } di letture; fonte: { $device }.
   *[other] letture, { $when }: { $count } letture; fonte: { $device }.
    }

journal.window.location.day.readings.unlocated.approximate = { $quantity ->
    [one] letture, { $when }: { $count } lettura approssimativa; fonte: { $device }.
    [many] letture, { $when }: { $count } di letture approssimative; fonte: { $device }.
   *[other] letture, { $when }: { $count } letture approssimative; fonte: { $device }.
    }

journal.window.location.day.stay = una permanenza che il tuo diario ha ricavato da { $count } letture { $location }; fonte: { $device }. prima lettura { $first }, ultima { $last }.

journal.window.location.day.visit = una visita che { $device } ha segnalato { $location }: { $arrival }, { $departure }.

journal.window.map.accessible.name.edit.this.place = modifica questo luogo

journal.window.map.accessible.name.location.accuracy = precisione della posizione

journal.window.map.accessible.name.map = mappa

journal.window.map.accessible.name.map.of.the.records.listed.here = mappa delle voci elencate qui, con località e confini

journal.window.map.accessible.name.more.of.your.location = altro dalla tua cronologia delle posizioni

journal.window.map.accessible.name.other.weeks.and.this.month = altre settimane e questo mese

journal.window.map.accessible.name.the.day.in.order = il giorno, in ordine

journal.window.map.accessible.name.the.stops.across.the.day.shown = le soste della giornata, nell'elenco qui sotto

journal.window.map.accessible.name.visits.and.stays.across.the.day = visite e permanenze nell'arco del giorno

journal.window.map.accessible.name.zoom = zoom

journal.window.map.accessible.name.zoom.in = ingrandisci

journal.window.map.accessible.name.zoom.out = riduci

journal.window.map.accuracy.download.button = scarica { $size }

journal.window.map.accuracy.download.explanation = il download è di{ $slot1 }{ $size }{ $slot2 }e viene da { $slot3 }. è lo stesso per tutti, quindi scaricarlo non rivela nulla dei tuoi spostamenti. il tuo computer cerca i nomi.

journal.window.map.accuracy.download.progress = scaricamento della precisione della posizione:{ $slot1 }{ $received }{ $slot2 }di{ $slot3 }{ $total }. puoi continuare a usare il tuo diario mentre si scarica.

journal.window.map.accuracy.explanation.names = una visita che il tuo telefono segnala prende il nome dai luoghi entro il margine di errore del tuo telefono: "vicino a { $slot1 }".

journal.window.map.accuracy.explanation.outlines = una visita segnalata dal tuo telefono prende il nome dall'edificio, parco o campus in cui avviene e dai luoghi nel margine di errore del telefono: "a { $slot1 }", "vicino a { $slot2 }".

journal.window.map.accuracy.offered.names = con la precisione della posizione, una visita che il tuo telefono segnala prende il nome dai luoghi entro il margine di errore del tuo telefono: "vicino a { $slot1 }".

journal.window.map.accuracy.offered.outlines = con la precisione della posizione, una visita che il tuo telefono segnala prende il nome dall'edificio, dal parco o dal campus in cui è avvenuta, e dai luoghi entro il margine di errore del tuo telefono: "a { $slot1 }", "vicino a { $slot2 }".

journal.window.map.accuracy.remove.effect = libera { $storage }. si torna a usare il nome della località vicina.

journal.window.map.accuracy.status.verification.unavailable = non è stato possibile verificare i pacchetti di precisione installati

journal.window.map.accuracy.storage.insufficient = non c'è abbastanza spazio libero: per la precisione della posizione servono { $required_storage } e un po' di spazio in più.

journal.window.map.accuracy.update.available = la precisione della posizione è attiva. un download più recente è pronto da updates.solstone.app: { $size }.

journal.window.map.area.label.at.place = a{ $slot1 }{ $name }

journal.window.map.area.label.inside = in{ $slot1 }{ $place }

journal.window.map.area.label.inside.qualified = in{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near = vicino a{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near.place = vicino a{ $slot1 }{ $name }

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = un luogo senza una località con nome nelle vicinanze

journal.window.map.attribution.base = località da { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · confini da Natural Earth

journal.window.map.attribution.outlines = località da { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · confini da Natural Earth · luoghi e contorni da { $overture_start }Overture Maps{ $overture_end }

journal.window.map.attribution.places = località da { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · confini da Natural Earth · luoghi da { $overture_start }Overture Maps{ $overture_end }

journal.window.map.button.label.clear = svuota

journal.window.map.button.label.download.again = scarica di nuovo

journal.window.map.button.label.fit = adatta

journal.window.map.button.label.remove.location.accuracy = rimuovi la precisione della posizione

journal.window.map.button.label.save = salva

journal.window.map.button.label.show.on.the.map = mostra sulla mappa

journal.window.map.button.label.update = aggiorna

journal.window.map.calendar.day.name = { $state ->
    [stops] { $date }, soste
    [elsewhere] { $date }, soste altrove: { $places }
    [no-stops] { $date }, nessuna sosta
    [no-location] { $date }, nessuna posizione conservata
    [unreadable] { $date }, non è stato possibile leggere la posizione
    [kept] { $date }, posizione conservata
   *[unknown] { $date }, { $state_label }
    }

journal.window.map.calendar.day.name.selected = { $state ->
    [stops] { $date }, soste, almeno una sosta nell'area scelta
    [elsewhere] { $date }, soste altrove: { $places }, almeno una sosta nell'area scelta
    [no-stops] { $date }, nessuna sosta, almeno una sosta nell'area scelta
    [no-location] { $date }, nessuna posizione conservata, almeno una sosta nell'area scelta
    [unreadable] { $date }, non è stato possibile leggere la posizione, almeno una sosta nell'area scelta
    [kept] { $date }, posizione conservata, almeno una sosta nell'area scelta
   *[unknown] { $date }, { $state_label }, almeno una sosta nell'area scelta
    }

journal.window.map.calendar.group.accessible.name = giorni di{ $slot1 }{ $month }. usa i tasti freccia per spostarti tra i giorni.

journal.window.map.calendar.location.kept = posizione conservata

journal.window.map.calendar.location.none = nessuna posizione conservata

journal.window.map.calendar.stops.elsewhere = soste altrove

journal.window.map.calendar.stops.here = soste qui

journal.window.map.calendar.stops.none = nessuna sosta

journal.window.map.count.area = { $quantity ->
    [one] { $count } area
    [many] { $count } di aree
   *[other] { $count } aree
    }

journal.window.map.count.day = { $quantity ->
    [one] { $count } giorno
    [many] { $count } di giorni
   *[other] { $count } giorni
    }

journal.window.map.count.night = { $quantity ->
    [one] { $count } notte
    [many] { $count } di notti
   *[other] { $count } notti
    }

journal.window.map.count.reading = { $quantity ->
    [one] { $count } lettura
    [many] { $count } di letture
   *[other] { $count } letture
    }

journal.window.map.count.spot = { $quantity ->
    [one] { $count } punto
    [many] { $count } di punti
   *[other] { $count } punti
}

journal.window.map.count.visit = { $quantity ->
    [one] { $count } visita
    [many] { $count } di visite
   *[other] { $count } visite
    }

journal.window.map.date.long = { $weekday },{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.map.date.short = { $day }{ $slot1 }{ $month }

journal.window.map.date.short.weekday = { $weekday }{ $slot1 }{ $date }

journal.window.map.date.short.weekday.comma = { $weekday },{ $slot1 }{ $date }

journal.window.map.date.short.year = { $day }{ $slot1 }{ $month }{ $slot2 }{ $year }
journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $first }{ $slot1 }a{ $slot2 }{ $last }

journal.window.map.day.location.none = nel tuo diario non ci sono dati sulla posizione di { $date }. il rilevamento della posizione potrebbe essere stato in pausa o disattivato. oppure il telefono potrebbe non essersi connesso al tuo diario. il tuo diario non sa quale sia il motivo.

journal.window.map.device.android.phone = telefono { $slot1 }

journal.window.map.device.android.tablet = tablet { $slot1 }

journal.window.map.device.detail.tier.balanced = livello di dettaglio nell'app di solstone: { $level_start }luoghi + spostamenti{ $level_end }.

journal.window.map.device.detail.tier.full = livello di dettaglio nell'app di solstone: { $level_start }il quadro completo{ $level_end }.

journal.window.map.device.detail.tier.light = livello di dettaglio nell'app di solstone: { $level_start }solo luoghi{ $level_end }.

journal.window.map.device.from = da{ $slot1 }{ $device }

journal.window.map.device.from.android.phone = dal tuo telefono android

journal.window.map.device.from.android.phone.named = dal tuo telefono android ({ $device_name })

journal.window.map.device.from.android.tablet = dal tuo tablet android

journal.window.map.device.from.android.tablet.named = dal tuo tablet android ({ $device_name })

journal.window.map.device.from.checkin = { $quantity ->
        [one] dal tuo check-in
        [many] dai tuoi check-in
       *[other] dai tuoi check-in
    }

journal.window.map.device.from.ipad = dal tuo ipad

journal.window.map.device.from.ipad.named = dal tuo ipad ({ $device_name })

journal.window.map.device.from.iphone = dal tuo iphone

journal.window.map.device.from.iphone.named = dal tuo iphone ({ $device_name })

journal.window.map.device.from.phone = dal tuo telefono

journal.window.map.device.from.phone.named = dal tuo telefono ({ $device_name })

journal.window.map.device.from.photo = { $quantity ->
        [one] dalla tua foto
        [many] dalle tue foto
       *[other] dalle tue foto
    }

journal.window.map.device.from.tablet = dal tuo tablet

journal.window.map.device.from.tablet.named = dal tuo tablet ({ $device_name })

journal.window.map.device.from.watch = dal tuo orologio

journal.window.map.device.from.watch.named = dal tuo orologio ({ $device_name })

journal.window.map.device.interrupted.android.phone =
    { $quantity ->
    [one] il tuo telefono android ha segnalato che il rilevamento della posizione è stato interrotto una volta quel giorno.
    [many] il tuo telefono android ha segnalato che il rilevamento della posizione è stato interrotto { $count } di volte quel giorno.
   *[other] il tuo telefono android ha segnalato che il rilevamento della posizione è stato interrotto { $count } volte quel giorno.
    }

journal.window.map.device.interrupted.android.phone.twice = il tuo telefono android ha segnalato che il rilevamento della posizione è stato interrotto due volte quel giorno.

journal.window.map.device.interrupted.android.tablet =
    { $quantity ->
    [one] il tuo tablet android ha segnalato che il rilevamento della posizione è stato interrotto una volta quel giorno.
    [many] il tuo tablet android ha segnalato che il rilevamento della posizione è stato interrotto { $count } di volte quel giorno.
   *[other] il tuo tablet android ha segnalato che il rilevamento della posizione è stato interrotto { $count } volte quel giorno.
    }

journal.window.map.device.interrupted.android.tablet.twice = il tuo tablet android ha segnalato che il rilevamento della posizione è stato interrotto due volte quel giorno.

journal.window.map.device.interrupted.ipad =
    { $quantity ->
    [one] il tuo ipad ha segnalato che il rilevamento della posizione è stato interrotto una volta quel giorno.
    [many] il tuo ipad ha segnalato che il rilevamento della posizione è stato interrotto { $count } di volte quel giorno.
   *[other] il tuo ipad ha segnalato che il rilevamento della posizione è stato interrotto { $count } volte quel giorno.
    }

journal.window.map.device.interrupted.ipad.twice = il tuo ipad ha segnalato che il rilevamento della posizione è stato interrotto due volte quel giorno.

journal.window.map.device.interrupted.iphone =
    { $quantity ->
    [one] il tuo iphone ha segnalato che il rilevamento della posizione è stato interrotto una volta quel giorno.
    [many] il tuo iphone ha segnalato che il rilevamento della posizione è stato interrotto { $count } di volte quel giorno.
   *[other] il tuo iphone ha segnalato che il rilevamento della posizione è stato interrotto { $count } volte quel giorno.
    }

journal.window.map.device.interrupted.iphone.twice = il tuo iphone ha segnalato che il rilevamento della posizione è stato interrotto due volte quel giorno.

journal.window.map.device.interrupted.phone =
    { $quantity ->
    [one] il tuo telefono ha segnalato che il rilevamento della posizione è stato interrotto una volta quel giorno.
    [many] il tuo telefono ha segnalato che il rilevamento della posizione è stato interrotto { $count } di volte quel giorno.
   *[other] il tuo telefono ha segnalato che il rilevamento della posizione è stato interrotto { $count } volte quel giorno.
    }

journal.window.map.device.interrupted.phone.twice = il tuo telefono ha segnalato che il rilevamento della posizione è stato interrotto due volte quel giorno.

journal.window.map.device.interrupted.tablet =
    { $quantity ->
    [one] il tuo tablet ha segnalato che il rilevamento della posizione è stato interrotto una volta quel giorno.
    [many] il tuo tablet ha segnalato che il rilevamento della posizione è stato interrotto { $count } di volte quel giorno.
   *[other] il tuo tablet ha segnalato che il rilevamento della posizione è stato interrotto { $count } volte quel giorno.
    }

journal.window.map.device.interrupted.tablet.twice = il tuo tablet ha segnalato che il rilevamento della posizione è stato interrotto due volte quel giorno.

journal.window.map.device.interrupted.unknown =
    { $quantity ->
    [one] il tuo { $device } ha segnalato che il rilevamento della posizione è stato interrotto una volta quel giorno.
    [many] il tuo { $device } ha segnalato che il rilevamento della posizione è stato interrotto { $count } di volte quel giorno.
   *[other] il tuo { $device } ha segnalato che il rilevamento della posizione è stato interrotto { $count } volte quel giorno.
    }

journal.window.map.device.interrupted.unknown.twice = il tuo { $device } ha segnalato che il rilevamento della posizione è stato interrotto due volte quel giorno.

journal.window.map.device.interrupted.watch =
    { $quantity ->
    [one] il tuo orologio ha segnalato che il rilevamento della posizione è stato interrotto una volta quel giorno.
    [many] il tuo orologio ha segnalato che il rilevamento della posizione è stato interrotto { $count } di volte quel giorno.
   *[other] il tuo orologio ha segnalato che il rilevamento della posizione è stato interrotto { $count } volte quel giorno.
    }

journal.window.map.device.interrupted.watch.twice = il tuo orologio ha segnalato che il rilevamento della posizione è stato interrotto due volte quel giorno.

journal.window.map.device.phone = telefono

journal.window.map.device.possessive = il tuo{ $slot1 }{ $device }

journal.window.map.device.possessive.named = il tuo{ $slot1 }{ $device }{ $slot2 }({ $name })

journal.window.map.device.precision.off = la posizione precisa è disattivata per solstone sul tuo { $device }, quindi le sue letture indicano la località, non l'edificio.

journal.window.map.device.precision.off.android.phone = la posizione precisa è disattivata per solstone sul tuo telefono android, quindi le sue letture indicano la località, non l'edificio.

journal.window.map.device.precision.off.android.tablet = la posizione precisa è disattivata per solstone sul tuo tablet android, quindi le sue letture indicano la località, non l'edificio.

journal.window.map.device.precision.off.ipad = la posizione precisa è disattivata per solstone sul tuo ipad, quindi le sue letture indicano la località, non l'edificio.

journal.window.map.device.precision.off.iphone = la posizione precisa è disattivata per solstone sul tuo iphone, quindi le sue letture indicano la località, non l'edificio.

journal.window.map.device.precision.off.phone = la posizione precisa è disattivata per solstone sul tuo telefono, quindi le sue letture indicano la località, non l'edificio.

journal.window.map.device.precision.off.tablet = la posizione precisa è disattivata per solstone sul tuo tablet, quindi le sue letture indicano la località, non l'edificio.

journal.window.map.device.precision.off.watch = la posizione precisa è disattivata per solstone sul tuo orologio, quindi le sue letture indicano la località, non l'edificio.

journal.window.map.device.stay.android.phone = una permanenza che il tuo diario ha ricavato dalle letture del tuo telefono android

journal.window.map.device.stay.android.phone.named = una permanenza che il tuo diario ha ricavato dalle letture del tuo telefono android ({ $device_name })

journal.window.map.device.stay.android.tablet = una permanenza che il tuo diario ha ricavato dalle letture del tuo tablet android

journal.window.map.device.stay.android.tablet.named = una permanenza che il tuo diario ha ricavato dalle letture del tuo tablet android ({ $device_name })

journal.window.map.device.stay.ipad = una permanenza che il tuo diario ha ricavato dalle letture del tuo ipad

journal.window.map.device.stay.ipad.named = una permanenza che il tuo diario ha ricavato dalle letture del tuo ipad ({ $device_name })

journal.window.map.device.stay.iphone = una permanenza che il tuo diario ha ricavato dalle letture del tuo iphone

journal.window.map.device.stay.iphone.named = una permanenza che il tuo diario ha ricavato dalle letture del tuo iphone ({ $device_name })

journal.window.map.device.stay.phone = una permanenza che il tuo diario ha ricavato dalle letture del tuo telefono

journal.window.map.device.stay.phone.named = una permanenza che il tuo diario ha ricavato dalle letture del tuo telefono ({ $device_name })

journal.window.map.device.stay.tablet = una permanenza che il tuo diario ha ricavato dalle letture del tuo tablet

journal.window.map.device.stay.tablet.named = una permanenza che il tuo diario ha ricavato dalle letture del tuo tablet ({ $device_name })

journal.window.map.device.stay.watch = una permanenza che il tuo diario ha ricavato dalle letture del tuo orologio

journal.window.map.device.stay.watch.named = una permanenza che il tuo diario ha ricavato dalle letture del tuo orologio ({ $device_name })

journal.window.map.device.tablet = tablet

journal.window.map.device.visit.android.phone = una visita segnalata dal tuo telefono android

journal.window.map.device.visit.android.phone.named = una visita segnalata dal tuo telefono android ({ $device_name })

journal.window.map.device.visit.android.tablet = una visita segnalata dal tuo tablet android

journal.window.map.device.visit.android.tablet.named = una visita segnalata dal tuo tablet android ({ $device_name })

journal.window.map.device.visit.ipad = una visita segnalata dal tuo ipad

journal.window.map.device.visit.ipad.named = una visita segnalata dal tuo ipad ({ $device_name })

journal.window.map.device.visit.iphone = una visita segnalata dal tuo iphone

journal.window.map.device.visit.iphone.named = una visita segnalata dal tuo iphone ({ $device_name })

journal.window.map.device.visit.phone = una visita segnalata dal tuo telefono

journal.window.map.device.visit.phone.named = una visita segnalata dal tuo telefono ({ $device_name })

journal.window.map.device.visit.tablet = una visita segnalata dal tuo tablet

journal.window.map.device.visit.tablet.named = una visita segnalata dal tuo tablet ({ $device_name })

journal.window.map.device.visit.watch = una visita segnalata dal tuo orologio

journal.window.map.device.visit.watch.named = una visita segnalata dal tuo orologio ({ $device_name })

journal.window.map.disclosure.label.how.places.are.worked.out = come vengono individuati i luoghi

journal.window.map.disclosure.label.how.the.month.is.drawn = come si disegna il mese

journal.window.map.disclosure.label.how.this.is.drawn = come si disegna questo

journal.window.map.disclosure.label.licences = licenze

journal.window.map.disclosure.label.why.these.words = perché queste parole

journal.window.map.entry.area.town.away.reason = { $town } è la località che meglio rappresenta quest'area, a { $distance } di distanza.

journal.window.map.entry.checkin.within.inside.place = la posizione del check-in rientra in un raggio di { $margin }, tutto all'interno di { $place }.

journal.window.map.entry.checkin.within.near.place = { $place } è a { $distance } di distanza; la posizione del check-in rientra in un raggio di { $margin }.

journal.window.map.entry.checkin.within.near.place.category = { $place } ({ $category }) è a { $distance } di distanza; la posizione del check-in rientra in un raggio di { $margin }.

journal.window.map.entry.checkin.margin.too.wide = il luogo di questo check-in può essere un'intera città o zona, troppo ampio per indicare un edificio o i luoghi nelle vicinanze.

journal.window.map.entry.checkin.within = la posizione del check-in, con il suo margine di errore, è all'interno di { $area }.

journal.window.map.entry.lines.unreadable =
    { $quantity ->
    [one] { $count } riga che il tuo diario non è riuscito a leggere
    [many] { $count } di righe che il tuo diario non è riuscito a leggere
   *[other] { $count } righe che il tuo diario non è riuscito a leggere
    }

journal.window.map.entry.margin.within = tutta quell'area è dentro { $area }.

journal.window.map.entry.open.arrival = fino alle { $departure }, arrivo non noto

journal.window.map.entry.open.departure = dalle { $arrival }, nessuna partenza segnalata

journal.window.map.entry.photo.within.inside.place = la posizione della foto rientra in un raggio di { $margin }, tutto all'interno di { $place }.

journal.window.map.entry.photo.within.near.place = { $place } è a { $distance } di distanza; la posizione della foto rientra in un raggio di { $margin }.

journal.window.map.entry.photo.within.near.place.category = { $place } ({ $category }) è a { $distance } di distanza; la posizione della foto rientra in un raggio di { $margin }.

journal.window.map.entry.photo.within.too.wide = la posizione della foto rientra in un raggio di { $margin }, troppo ampio per indicare un edificio o i luoghi nelle vicinanze.

journal.window.map.entry.photo.within = la posizione della foto, con il suo margine di errore, è all'interno di { $area }.

journal.window.map.entry.precision.approximate = approssimativa

journal.window.map.entry.readings.rough = { $quantity ->
    [one] { $count } è imprecisa, con un margine di errore di { $distance } o più
    [many] { $count } sono imprecise, ognuna con un margine di errore di { $distance } o più
   *[other] { $count } sono imprecise, ognuna con un margine di errore di { $distance } o più
}

journal.window.map.entry.readings.within = ogni lettura qui, con il suo margine di errore, è dentro { $area }.

journal.window.map.entry.reported.visit = una visita che{ $slot1 }{ $device }{ $slot2 }ha segnalato

journal.window.map.entry.stay.within.inside.place = queste letture, con i loro margini, rientrano tutte entro { $margin } dal loro centro, e tutto questo è dentro { $place }.

journal.window.map.entry.stay.within.near.place = { $place } è a { $distance }; queste letture, con i loro margini, rientrano tutte entro { $margin } dal loro centro.

journal.window.map.entry.stay.within.near.place.category = { $place } ({ $category }) è a { $distance }; queste letture, con i loro margini, rientrano tutte entro { $margin } dal loro centro.

journal.window.map.entry.stay.precise.within.reason =
    { $quantity ->
    [one] { $count } lettura precisa è elencata per questa permanenza.
    [many] il tuo diario ha ricavato questa permanenza da { $count } di letture precise che sono rimaste entro { $distance } dalla prima di esse per almeno cinque minuti. l'inizio e la fine corrispondono agli orari della prima e dell'ultima lettura.
   *[other] il tuo diario ha ricavato questa permanenza da { $count } letture precise che sono rimaste entro { $distance } dalla prima di esse per almeno cinque minuti. l'inizio e la fine corrispondono agli orari della prima e dell'ultima lettura.
    }

journal.window.map.entry.stay.recorded.device = una permanenza che il tuo diario ha ricavato dalle letture di { $device }

journal.window.map.entry.stay.within = queste letture, con i loro margini, rientrano tutte dentro { $area }.

journal.window.map.entry.time.arrival = arrivo:{ $slot1 }{ $time }

journal.window.map.entry.time.departure = partenza:{ $slot1 }{ $time }

journal.window.map.entry.time.missing.arrival = arrivo non noto

journal.window.map.entry.time.missing.departure = nessuna partenza segnalata

journal.window.map.entry.transcripts.segments = { $quantity ->
    [one] apri in ricordi: { $count } segmento
    [many] apri in ricordi: { $count } di segmenti
   *[other] apri in ricordi: { $count } segmenti
}

journal.window.map.entry.visit.within.inside.place = il tuo dispositivo ha stimato la tua posizione con un margine di { $margin }, e tutto questo è dentro { $place }.

journal.window.map.entry.visit.within.near.place = { $place } è a { $distance }; il tuo dispositivo ha stimato la tua posizione con un margine di { $margin }.

journal.window.map.entry.visit.within.near.place.category = { $place } ({ $category }) è a { $distance }; il tuo dispositivo ha stimato la tua posizione con un margine di { $margin }.

journal.window.map.entry.visit.within.too.wide = il tuo dispositivo ha stimato la tua posizione con un margine di { $margin }. il margine è troppo ampio per indicare un edificio o i luoghi vicini.

journal.window.map.entry.visit.within = la posizione del tuo dispositivo, con il suo margine di errore, è dentro { $area }.

journal.window.map.field.label.call.it = dai un nome al luogo

journal.window.map.field.label.hide.this.place = nascondi questo luogo

journal.window.map.field.label.name = nome

journal.window.map.heading.couldn.t.open.this.day.s = non è stato possibile aprire la posizione di questo giorno.

journal.window.map.heading.no.location.in.your.journal.yet = ancora nessuna posizione nel tuo diario

journal.window.map.heading.no.location.kept.for.this.day = nessuna posizione conservata per questo giorno

journal.window.map.label.about.distance = circa { $distance }

journal.window.map.leaflet.zoom.in = Ingrandisci

journal.window.map.leaflet.zoom.out = Riduci

journal.window.map.link.label.next.month = mese successivo

journal.window.map.link.label.open.in.transcripts = apri in ricordi

journal.window.map.link.label.open.the.day = apri il giorno

journal.window.map.link.label.place = luogo

journal.window.map.link.label.places = luoghi

journal.window.map.link.label.previous.month = mese precedente

journal.window.map.link.label.the.day = il giorno

journal.window.map.link.label.the.week.after = la settimana dopo

journal.window.map.link.label.the.week.before = la settimana prima

journal.window.map.link.label.this.month = questo mese

journal.window.map.link.label.this.week = questa settimana

journal.window.map.month.area.around = intorno a{ $slot1 }{ $name }

journal.window.map.month.area.clipped = solo la parte in { $month } conta.

journal.window.map.month.area.days.in.month = { $quantity ->
    [one] { $count } giorno questo mese
    [many] { $count } di giorni questo mese
   *[other] { $count } giorni questo mese
    }

journal.window.map.month.area.days.ratio = { $days_with_stops } di { $days_in_month }

journal.window.map.month.area.days.show.all =
    { $quantity ->
    [one] mostra { $count } giorno
    [many] mostra tutti i giorni ({ $count })
   *[other] mostra tutti i giorni ({ $count })
    }

journal.window.map.month.area.distance.first = { $direction ->
    *[east] { $distance } a est della prima area elencata
    [north-east] { $distance } a nord-est della prima area elencata
    [north] { $distance } a nord della prima area elencata
    [north-west] { $distance } a nord-ovest della prima area elencata
    [west] { $distance } a ovest della prima area elencata
    [south-west] { $distance } a sud-ovest della prima area elencata
    [south] { $distance } a sud della prima area elencata
    [south-east] { $distance } a sud-est della prima area elencata
    }

journal.window.map.month.area.distance.month =
    { $direction ->
    *[east] { $distance } a est dell'area con più giorni
    [north-east] { $distance } a nord-est dell'area con più giorni
    [north] { $distance } a nord dell'area con più giorni
    [north-west] { $distance } a nord-ovest dell'area con più giorni
    [west] { $distance } a ovest dell'area con più giorni
    [south-west] { $distance } a sud-ovest dell'area con più giorni
    [south] { $distance } a sud dell'area con più giorni
    [south-east] { $distance } a sud-est dell'area con più giorni
    }

journal.window.map.month.area.distance.trip =
    { $direction ->
    *[east] { $distance } a est dell'area con più giorni di questo viaggio
    [north-east] { $distance } a nord-est dell'area con più giorni di questo viaggio
    [north] { $distance } a nord dell'area con più giorni di questo viaggio
    [north-west] { $distance } a nord-ovest dell'area con più giorni di questo viaggio
    [west] { $distance } a ovest dell'area con più giorni di questo viaggio
    [south-west] { $distance } a sud-ovest dell'area con più giorni di questo viaggio
    [south] { $distance } a sud dell'area con più giorni di questo viaggio
    [south-east] { $distance } a sud-est dell'area con più giorni di questo viaggio
    }

journal.window.map.month.area.live.days = { $quantity ->
    [one] { $name }, { $count } giorno questo mese
    [many] { $name }, { $count } di giorni questo mese
   *[other] { $name }, { $count } giorni questo mese
    }

journal.window.map.month.area.open.stops =
    { $quantity ->
    [one] 1 visita non ha un orario di arrivo o di partenza. non incide sul totale delle ore o delle notti, ma il giorno conta comunque.
    [many] { $count } di visite non hanno un orario di arrivo o di partenza. non incidono sul totale delle ore o delle notti, ma i giorni contano comunque.
   *[other] { $count } visite non hanno un orario di arrivo o di partenza. non incidono sul totale delle ore o delle notti, ma i giorni contano comunque.
    }

journal.window.map.month.area.size = un'area larga { $size }

journal.window.map.month.areas.list.region = { $quantity ->
    [one] { $count } area { $area }, prima quelle con più giorni.
    [many] { $count } di aree { $area }, prima quelle con più giorni.
   *[other] { $count } aree { $area }, prima quelle con più giorni.
    }

journal.window.map.month.areas.list.region.home = { $quantity ->
    [one] { $count } area intorno a { $area }, prima quelle con più giorni.
    [many] { $count } di aree intorno a { $area }, prima quelle con più giorni.
   *[other] { $count } aree intorno a { $area }, prima quelle con più giorni.
    }

journal.window.map.month.areas.list.region.shared = { $quantity ->
    [one] { $count } area { $area }, tutta in { $region }, prima quelle con più giorni.
    [many] { $count } di aree { $area }, tutte in { $region }, prima quelle con più giorni.
   *[other] { $count } aree { $area }, tutte in { $region }, prima quelle con più giorni.
    }

journal.window.map.month.areas.list.region.shared.home = { $quantity ->
    [one] { $count } area intorno a { $area }, tutta in { $region }, prima quelle con più giorni.
    [many] { $count } di aree intorno a { $area }, tutte in { $region }, prima quelle con più giorni.
   *[other] { $count } aree intorno a { $area }, tutte in { $region }, prima quelle con più giorni.
    }

journal.window.map.month.areas.list.trip = { $quantity ->
    [one] { $count } area nel viaggio ({ $date }), prima quelle con più giorni.
    [many] { $count } di aree nel viaggio ({ $date }), prima quelle con più giorni.
   *[other] { $count } aree nel viaggio ({ $date }), prima quelle con più giorni.
    }

journal.window.map.month.areas.list.trip.shared = { $quantity ->
    [one] { $count } area nel viaggio ({ $date }), tutta in { $region }, prima quelle con più giorni.
    [many] { $count } di aree nel viaggio ({ $date }), tutte in { $region }, prima quelle con più giorni.
   *[other] { $count } aree nel viaggio ({ $date }), tutte in { $region }, prima quelle con più giorni.
    }

journal.window.map.month.areas.live.zoom = { $quantity ->
    [one] ingrandito su { $count } area
    [many] ingrandito su { $count } di aree
   *[other] ingrandito su { $count } aree
    }

journal.window.map.month.areas.outlined = { $quantity ->
    [one] { $count } area contornata
    [many] { $count } di aree contornate
   *[other] { $count } aree contornate
    }

journal.window.map.month.areas.outside.show.all = { $quantity ->
    [one] { $count } area fuori dalla mappa · mostra tutto
    [many] { $count } di aree fuori dalla mappa · mostra tutto
   *[other] { $count } aree fuori dalla mappa · mostra tutto
    }

journal.window.map.month.areas.show.all =
    { $quantity ->
    [one] mostra { $count } area
    [many] mostra tutte le { $count } aree
   *[other] mostra tutte le { $count } aree
    }

journal.window.map.month.day.location.none = nel tuo diario mancano i dati sulla posizione di{ $slot1 }{ $date }. il rilevamento forse era in pausa o disattivato, o il telefono non si è connesso al tuo diario. il tuo diario non sa perché.

journal.window.map.month.day.stay.readings = { $quantity ->
    [one] { $count } lettura del tuo telefono è elencata per questa permanenza
    [many] una permanenza che il tuo diario ha ricavato da { $count } di letture del tuo telefono
   *[other] una permanenza che il tuo diario ha ricavato da { $count } letture del tuo telefono
    }

journal.window.map.month.days.show.fewer = mostra meno giorni

journal.window.map.month.explanation.midnight = solo il tempo in{ $slot1 }{ $month }{ $slot2 }conta. una visita iniziata il{ $slot3 }{ $day }{ $slot4 }{ $previous }{ $slot5 }conta da mezzanotte.

journal.window.map.month.heading = { $month }{ $slot1 }{ $year }

journal.window.map.month.live.areas.all = vengono mostrate tutte le aree

journal.window.map.month.live.choice.none = niente scelto

journal.window.map.month.live.fit = mappa adattata

journal.window.map.month.live.showing.choice = visualizzazione di{ $slot1 }{ $name }

journal.window.map.month.live.showing.home = visualizzazione dell'area intorno a { $area }

journal.window.map.month.location.gaps = { $quantity ->
    [one] nessuna posizione è stata conservata in { $count } giorno.
    [many] nessuna posizione è stata conservata in { $count } di giorni.
   *[other] nessuna posizione è stata conservata in { $count } giorni.
    }

journal.window.map.month.map.area.summary =
    { $shaded_quantity ->
    [one] mappa di { $area }: { $shaded_areas } area ombreggiata, { $size } di larghezza. la stessa area è elencata sotto le aree di questo mese.
    [many] mappa di { $area }: { $shaded_areas } di aree ombreggiate, ciascuna di { $size } di larghezza. le stesse aree sono elencate sotto le aree di questo mese.
   *[other] mappa di { $area }: { $shaded_areas } aree ombreggiate, ciascuna di { $size } di larghezza. le stesse aree sono elencate sotto le aree di questo mese.
    }

journal.window.map.month.map.area.summary.home =
    { $shaded_quantity ->
    [one] mappa dell'area intorno a { $area }: { $shaded_areas } area ombreggiata, { $size } di larghezza. la stessa area è elencata sotto le aree di questo mese.
    [many] mappa dell'area intorno a { $area }: { $shaded_areas } di aree ombreggiate, ciascuna di { $size } di larghezza. le stesse aree sono elencate sotto le aree di questo mese.
   *[other] mappa dell'area intorno a { $area }: { $shaded_areas } aree ombreggiate, ciascuna di { $size } di larghezza. le stesse aree sono elencate sotto le aree di questo mese.
    }

journal.window.map.month.map.group.summary =
    { $shaded_quantity ->
    [one] { $area_quantity ->
        [one] mappa di { $area }: { $shaded_areas } area ombreggiata, { $size } di larghezza, che contiene { $areas } area elencata sotto le aree di questo mese.
        [many] mappa di { $area }: { $shaded_areas } area ombreggiata, { $size } di larghezza, che contiene { $areas } di aree elencate sotto le aree di questo mese.
       *[other] mappa di { $area }: { $shaded_areas } area ombreggiata, { $size } di larghezza, che contiene { $areas } aree elencate sotto le aree di questo mese.
    }
    [many] { $area_quantity ->
        [one] mappa di { $area }: { $shaded_areas } di aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } area elencata sotto le aree di questo mese.
        [many] mappa di { $area }: { $shaded_areas } di aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } di aree elencate sotto le aree di questo mese.
       *[other] mappa di { $area }: { $shaded_areas } di aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } aree elencate sotto le aree di questo mese.
    }
   *[other] { $area_quantity ->
        [one] mappa di { $area }: { $shaded_areas } aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } area elencata sotto le aree di questo mese.
        [many] mappa di { $area }: { $shaded_areas } aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } di aree elencate sotto le aree di questo mese.
       *[other] mappa di { $area }: { $shaded_areas } aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } aree elencate sotto le aree di questo mese.
    }
    }

journal.window.map.month.map.group.summary.home =
    { $shaded_quantity ->
    [one] { $area_quantity ->
        [one] mappa dell'area intorno a { $area }: { $shaded_areas } area ombreggiata, { $size } di larghezza, che contiene { $areas } area elencata sotto le aree di questo mese.
        [many] mappa dell'area intorno a { $area }: { $shaded_areas } area ombreggiata, { $size } di larghezza, che contiene { $areas } di aree elencate sotto le aree di questo mese.
       *[other] mappa dell'area intorno a { $area }: { $shaded_areas } area ombreggiata, { $size } di larghezza, che contiene { $areas } aree elencate sotto le aree di questo mese.
    }
    [many] { $area_quantity ->
        [one] mappa dell'area intorno a { $area }: { $shaded_areas } di aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } area elencata sotto le aree di questo mese.
        [many] mappa dell'area intorno a { $area }: { $shaded_areas } di aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } di aree elencate sotto le aree di questo mese.
       *[other] mappa dell'area intorno a { $area }: { $shaded_areas } di aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } aree elencate sotto le aree di questo mese.
    }
   *[other] { $area_quantity ->
        [one] mappa dell'area intorno a { $area }: { $shaded_areas } aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } area elencata sotto le aree di questo mese.
        [many] mappa dell'area intorno a { $area }: { $shaded_areas } aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } di aree elencate sotto le aree di questo mese.
       *[other] mappa dell'area intorno a { $area }: { $shaded_areas } aree ombreggiate, ciascuna di { $size } di larghezza, che contengono { $areas } aree elencate sotto le aree di questo mese.
    }
    }

journal.window.map.month.map.nothing.drawn = qui non compare nulla

journal.window.map.month.readings.undrawn = { $quantity ->
    [one] non disegnata: { $count } lettura.
    [many] non disegnate: { $count } di letture.
   *[other] non disegnate: { $count } letture.
    }

journal.window.map.month.stops.calendar = { $stops_quantity ->
    [one] giorni con soste: { $days_with_stops } su { $days_in_month }
    [many] giorni con soste: { $days_with_stops } su { $days_in_month }
   *[other] giorni con soste: { $days_with_stops } su { $days_in_month }
    }

journal.window.map.month.stops.glance = { $stops_quantity ->
    [one] risultano soste in { $days_with_stops } giorno su { $days_in_month }.
    [many] risultano soste in { $days_with_stops } di giorni su { $days_in_month }.
   *[other] risultano soste in { $days_with_stops } giorni su { $days_in_month }.
    }

journal.window.map.month.stops.glance.home.days = { $stops_quantity ->
    [one] risultano soste in { $days_with_stops } giorno su { $days_in_month }: { $home_days } intorno a { $home_area }.
    [many] risultano soste in { $days_with_stops } di giorni su { $days_in_month }: { $home_days } intorno a { $home_area }.
   *[other] risultano soste in { $days_with_stops } giorni su { $days_in_month }: { $home_days } intorno a { $home_area }.
    }

journal.window.map.month.stops.glance.trips.far.days = { $trip_quantity ->
    [one] risultano soste in { $days_with_stops } { $stops_quantity ->
        [one] giorno
        [many] di giorni
       *[other] giorni
    } su { $days_in_month }: { $home_days } intorno a { $home_area }, e { $trips } viaggio a più di { $distance }.
    [many] risultano soste in { $days_with_stops } { $stops_quantity ->
        [one] giorno
        [many] di giorni
       *[other] giorni
    } su { $days_in_month }: { $home_days } intorno a { $home_area }, e { $trips } di viaggi a più di { $distance }.
   *[other] risultano soste in { $days_with_stops } { $stops_quantity ->
        [one] giorno
        [many] di giorni
       *[other] giorni
    } su { $days_in_month }: { $home_days } intorno a { $home_area }, e { $trips } viaggi a più di { $distance }.
    }

journal.window.map.month.stops.undrawn.hidden = { $quantity ->
    [one] un luogo che hai nascosto
    [many] { $count } di luoghi che hai nascosto
   *[other] { $count } luoghi che hai nascosto
    }

journal.window.map.month.stops.undrawn.over.margin =
    { $quantity ->
    [one] { $count } sosta con un margine di errore oltre { $margin } o senza margine segnalato
    [many] { $count } di soste con un margine di errore oltre { $margin } o senza margine segnalato
   *[other] { $count } soste con un margine di errore oltre { $margin } o senza margine segnalato
    }

journal.window.map.month.strip.faded.bar = una barra sfumata indica che manca l'orario di arrivo o di partenza.

journal.window.map.month.strip.visits.and.stays = le barre piene mostrano soste segnalate. le barre contornate mostrano permanenze che il tuo diario ha ricavato.

journal.window.map.month.time.all.day = tutto il giorno

journal.window.map.month.time.from = dalle{ $slot1 }{ $time }

journal.window.map.month.time.until = fino alle{ $slot1 }{ $time }

journal.window.map.month.zoom.notice = ingrandito.

journal.window.map.months.label.april = aprile

journal.window.map.months.label.august = agosto

journal.window.map.months.label.december = dicembre

journal.window.map.months.label.february = febbraio

journal.window.map.months.label.january = gennaio

journal.window.map.months.label.july = luglio

journal.window.map.months.label.june = giugno

journal.window.map.months.label.march = marzo

journal.window.map.months.label.may = maggio

journal.window.map.months.label.november = novembre

journal.window.map.months.label.october = ottobre

journal.window.map.months.label.september = settembre

journal.window.map.navigation.go.day = vai a { $date }

journal.window.map.navigation.go.month = vai a { $month } { $year }

journal.window.map.option.label.home = casa

journal.window.map.option.label.nothing = niente

journal.window.map.option.label.work = lavoro

journal.window.map.place.named.link = un luogo che hai chiamato "{ $name }"

journal.window.map.place.named.reason = hai chiamato questo luogo "{ $name }".

journal.window.map.place.stays.show.more = mostra altro (ancora { $remaining })

journal.window.map.place.visibility.hidden = · nascosto

journal.window.map.response.accuracy.busy = la precisione della posizione è già in fase di download.

journal.window.map.response.accuracy.busy.detail = È in corso un download

journal.window.map.response.accuracy.download.failed = non è stato possibile scaricare la precisione della posizione.

journal.window.map.response.accuracy.not.offered = questa versione del tuo diario non offre il download per la precisione della posizione.

journal.window.map.response.accuracy.not.offered.detail = Nessun download disponibile

journal.window.map.response.accuracy.remove.failed = non è stato possibile rimuovere la precisione della posizione.

journal.window.map.response.area.unavailable = non è stato possibile leggere i nomi dei luoghi inclusi nel tuo diario.

journal.window.map.response.day.invalid = non è stato possibile usare quel giorno.

journal.window.map.response.day.invalid.detail = Giorno non trovato

journal.window.map.response.edit.alias = { $slot1 } deve essere { $slot2 }, { $slot3 } o { $slot4 }

journal.window.map.response.edit.body = Il corpo deve essere un oggetto { $slot1 }

journal.window.map.response.edit.failed = non è stato possibile salvare la modifica.

journal.window.map.response.edit.hidden = { $slot1 } deve essere { $slot2 } o { $slot3 }

journal.window.map.response.edit.invalid = non è stato possibile usare quella modifica.

journal.window.map.response.edit.name = { $slot1 } deve essere una stringa o { $slot2 }

journal.window.map.response.month.invalid = non è stato possibile usare quel mese.

journal.window.map.response.month.invalid.detail = Il mese deve essere { $slot1 }

journal.window.map.response.place.unknown = quel luogo non è nel tuo diario.

journal.window.map.response.place.unknown.detail = Luogo non trovato

journal.window.map.section.heading.areas.this.month = aree di questo mese

journal.window.map.section.heading.day.by.day = giorno per giorno

journal.window.map.section.heading.deleting.any.of.this = eliminare parte di questi dati

journal.window.map.section.heading.edit.this.place = modifica questo luogo

journal.window.map.section.heading.location.accuracy = precisione della posizione

journal.window.map.section.heading.the.day.in.order = il giorno, in ordine

journal.window.map.section.heading.the.map = la mappa

journal.window.map.section.heading.the.month.at.a.glance = il mese a colpo d'occhio

journal.window.map.section.heading.visits.and.stays.here = visite e permanenze qui

journal.window.map.status.text.couldn.t.open.this.month.s = non è stato possibile aprire la posizione di questo mese.

journal.window.map.text.loading = caricamento…

journal.window.map.text.loading.this.day.s.location = caricamento della posizione di questo giorno…

journal.window.map.text.loading.your.journal.s.location = caricamento della posizione del tuo diario…

journal.window.map.time.since = dalle { $start }

journal.window.map.time.until = fino alle { $end }

journal.window.map.visible.text.a.hidden.place.is.off.the = un luogo nascosto non appare sulla mappa. quando il diario scrive dove ti trovavi giorno per giorno, lo omette nella ricerca, per gli agenti connessi e nelle attività. lo omette anche nei nuovi riepiloghi giornalieri.

journal.window.map.visible.text.a.place.is.a.spot.your = un luogo raggruppa visite segnalate dal telefono o permanenze in due date diverse, in punti abbastanza vicini da coincidere. una posizione approssimativa non genera mai un luogo.

journal.window.map.visible.text.a.place.lasts.as.long.as = un luogo resta finché resta un segmento da cui proviene. elimina quei segmenti nella vista ricordi, e anche il luogo e il suo nome spariscono.

journal.window.map.visible.text.a.place.starts.from.visits.within = un luogo ha origine da visite o permanenze in due o più date, tutte entro { $near } l'una dall'altra e a più di { $apart } da ogni altro luogo. le visite e le permanenze successive si aggiungono se avvengono entro { $near } dal luogo. una permanenza o una visita con un margine di errore oltre { $near } non crea mai un luogo né si unisce mai a uno.

journal.window.map.visible.text.a.place.you.hid.isn.t = un luogo che hai nascosto non compare sulla mappa. le sue visite restano nell'elenco del giorno.

journal.window.map.visible.text.a.stay.is.worked.out.within = una permanenza si ricava da letture precise distanti al massimo cinque minuti, entro { $distance } dalla prima per almeno cinque minuti. le letture approssimative non generano permanenze. inizio e fine coincidono con gli orari della prima e dell'ultima lettura.

journal.window.map.visible.text.a.stop.at.one.of.your.places = una sosta presso uno dei tuoi luoghi è disegnata dove si trova il luogo, così un luogo non è mai diviso tra due aree. una sosta il cui margine di errore non è stato segnalato, o è oltre { $margin }, non è disegnata, e non è disegnato nemmeno il tempo tra le soste.

journal.window.map.visible.text.also.in.this.area = anche in quest'area

journal.window.map.visible.text.checking.location.accuracy.before.using.it = si sta controllando la precisione della posizione prima di usarla. puoi continuare a usare il tuo diario.

journal.window.map.visible.text.days.here = giorni qui

journal.window.map.visible.text.days.with.a.stop = giorni con una sosta

journal.window.map.visible.text.each.area.is.about.across = ogni area è larga circa { $distance }. include le soste segnalate e le eventuali permanenze ricavate dal tuo diario.

journal.window.map.visible.text.every.record.above.opens.in.transcripts = ogni voce qui sopra si apre nella vista ricordi, dove ne elimini i segmenti come gli altri. un segmento eliminato esce dalla vista mappa e dalla ricerca.

journal.window.map.visible.text.filled.bars.are.visits.your.phone = le barre piene mostrano soste segnalate. le barre contornate mostrano permanenze che il tuo diario ha ricavato. scegli un giorno per vederne le letture.

journal.window.map.visible.text.for.readings.the.times.are.the = per le letture, gli orari sono quelli della prima e dell'ultima lettura della riga. non indicano quanto tempo hai passato in un luogo.

journal.window.map.visible.text.hidden = nascosto

journal.window.map.visible.text.hours.are.shown.for.one.area = le ore sono mostrate per un'area alla volta, e solo per il tempo con entrambi gli estremi noti. non vengono sommate tra le aree, perché due segnalazioni possono mettere la stessa ora in due aree.

journal.window.map.visible.text.hours.with.both.ends.known = ore con inizio e fine noti

journal.window.map.visible.text.location.accuracy.is.on = la precisione della posizione è attiva.

journal.window.map.visible.text.location.accuracy.is.unavailable = la precisione della posizione non è disponibile.

journal.window.map.visible.text.location.may.have.been.paused.or = il rilevamento era forse in pausa o disattivato. forse il telefono non si è connesso al tuo diario. il diario non sa perché.

journal.window.map.visible.text.location.was.kept.this.day.but = per questo giorno è stata conservata la posizione, ma non ci sono soste.

journal.window.map.visible.text.named.features.only.streets.not.shown = solo elementi con un nome, senza strade.

journal.window.map.visible.text.nights = notti

journal.window.map.visible.text.no.location.kept.for.this.day = nessuna posizione conservata per questo giorno.

journal.window.map.visible.text.no.location.kept.for.this.month = nessuna posizione conservata per questo mese.

journal.window.map.visible.text.no.places.yet = ancora nessun luogo.

journal.window.map.visible.text.no.stops.to.draw.this.month = nessuna sosta da mostrare questo mese.

journal.window.map.visible.text.not.drawn.here = non disegnato qui:

journal.window.map.visible.text.nothing.drawn.here = · niente disegnato qui

journal.window.map.visible.text.on.the.map.a.run.of = sulla mappa ogni serie di letture precise appare come un punto sulla lettura centrale. così la giornata non sembra un percorso. l'elenco conta tutte le letture.

journal.window.map.visible.text.saved = salvato.

journal.window.map.visible.text.shades.run.from.day.lightest.through = le cinque tonalità indicano in quanti giorni hai fatto sosta qui. gli intervalli sono 1 giorno, 2–3 giorni, 4–7 giorni, 8–14 giorni e 15 giorni o più.

journal.window.map.visible.text.show.fewer = mostra meno

journal.window.map.visible.text.stops = soste

journal.window.map.visible.text.stops.in.order = soste, in ordine

journal.window.map.visible.text.that.change.couldn.t.be.saved = non è stato possibile salvare la modifica.

journal.window.map.visible.text.the.shade.counts.days.not.hours = la tonalità indica i giorni, non le ore. ogni giorno conta una volta per area, a prescindere dal numero di segnalazioni. una visita conta anche se manca l'orario di arrivo o di partenza.

journal.window.map.visible.text.the.stops.your.journal.holds.for = le soste che il tuo diario conserva per questo mese. ogni area è ombreggiata in base al numero di giorni con almeno una sosta al suo interno.

journal.window.map.visible.text.there.s.no.street.map.a = non c'è una mappa stradale. una mappa stradale viene caricata a riquadri da un servizio di mappe. chiedere il riquadro giusto rivela al servizio dove ti trovavi.

journal.window.map.visible.text.there.s.no.street.map.the = non c'è una mappa stradale. i nomi sono quelli forniti con il tuo diario o quelli che hai scaricato. non parte alcuna richiesta a servizi di mappe.

journal.window.map.visible.text.to.remove.a.visit.or.stay = per rimuovere una visita o permanenza, apri il suo giorno ed elimina i suoi elementi nella vista ricordi. un luogo resta finché resta una visita o permanenza lì.

journal.window.map.visible.text.what.you.call.a.place.a = il nome che dai a un luogo, anche casa o lavoro, serve alla ricerca e al ragionamento del diario. lo può leggere un agente autorizzato a vedere le trascrizioni di tutto il tuo diario.

journal.window.map.visible.text.where = dove

journal.window.map.visible.text.where.starts.around.the.area.within = "dove" inizia intorno all'area con più giorni: ogni sosta entro { $distance } da essa. ogni serie di giorni con una sosta più lontana è un viaggio, chiamato in base alle sue date.

journal.window.map.visible.text.with.location.accuracy.a.visit.can = con la precisione della posizione, una visita può risultare "vicino a" luoghi nel margine di errore del telefono. ogni voce spiega perché è formulata così.

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = con la precisione della posizione, una visita può risultare "a" un luogo se tutto il margine di errore del telefono è nel suo contorno. "vicino a" indica i luoghi entro quel margine. "in" indica che tutto il margine è in un contorno più ampio, come un quartiere o una località. ogni voce spiega perché è formulata così.

journal.window.map.visible.text.without.it.a.visit.is.named = senza quella precisione, la visita prende il nome dalla località vicina.

journal.window.map.visible.text.without.location.accuracy.each.reading.is = senza la precisione della posizione, ogni lettura prende il nome dalla località che meglio rappresenta la sua area. può essere diversa da quella in cui eri. per questo compare "vicino a".

journal.window.map.visible.text.you.can.name.a.place.hiding.within = puoi dare un nome a un luogo, chiamarlo casa o lavoro oppure nasconderlo. così tutto ciò che è entro { $distance } da lì sparisce dalla mappa. il diario omette il luogo quando scrive dove ti trovavi ogni giorno. l'elenco del giorno lo mostra ancora.

journal.window.map.visible.text.your.journal.couldn.t.read.the = il tuo diario non ha potuto leggere i dati di posizione di quel giorno.

journal.window.map.visible.text.your.journal.draws.this.from.the = il tuo diario disegna la mappa dalle letture del telefono e dai nomi forniti con il diario o che hai scaricato. non invia richieste a servizi di mappe.

journal.window.map.visible.text.your.phone.often.reports.an.arrival = il telefono spesso segnala prima l'arrivo e poi la visita completa. le due segnalazioni si riferiscono alla stessa visita.

journal.window.map.week.heading = la settimana di{ $slot1 }{ $date }

journal.window.map.week.readings.without.stops = { $quantity ->
    [one] { $count } lettura, nessuna visita o permanenza
    [many] { $count } di letture, nessuna visita o permanenza
   *[other] { $count } letture, nessuna visita o permanenza
    }

journal.window.map.window.explanation.a.place.in.your.journal = un luogo nel tuo diario

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = un segmento che il tuo diario non è riuscito a leggere

journal.window.map.window.explanation.a.stay.your.journal.worked.out = una permanenza che il tuo diario ha ricavato

journal.window.map.window.explanation.a.visit.your.device.reported = una visita segnalata dal tuo dispositivo

journal.window.map.window.explanation.a.visit.your.phone.reported = una visita segnalata dal tuo telefono

journal.window.map.window.explanation.approximate.location.each.reading.is.only = posizione approssimativa: ogni lettura è precisa entro pochi chilometri. basta per individuare la località, ma non l'edificio.

journal.window.map.window.explanation.approximate.location.miles = posizione approssimativa: ogni lettura è precisa entro un paio di miglia. basta per individuare la località, ma non l'edificio.

journal.window.map.window.explanation.choose.a.day.in.the.calendar = scegli un giorno nel calendario.

journal.window.map.window.explanation.choose.an.area.on.the.map = scegli un'area sulla mappa o nell'elenco, oppure un giorno nel calendario.

journal.window.map.window.explanation.each.bar.is.a.visit.your = ogni barra mostra una sosta segnalata.

journal.window.map.window.explanation.from.a.checkin = da un check-in

journal.window.map.window.explanation.from.a.photo = da una foto
journal.window.map.window.explanation.hidden.from.the.map = nascosto dalla mappa

journal.window.map.window.explanation.in.the.chosen.area = nell'area scelta

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = non è stato possibile scaricare la precisione della posizione. riprova tra un po'.

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = non è stato possibile salvare la precisione della posizione nella cartella del tuo diario.

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = la precisione della posizione non ha superato il controllo del file. scaricala di nuovo prima di usarla.

journal.window.map.window.explanation.location.comes.from.the.solstone.app = la posizione viene dall'app di solstone sul tuo telefono, dopo che l'attivi lì. ciò che prende va nel tuo diario e compare qui, giorno per giorno.

journal.window.map.window.explanation.location.couldn.t.be.read = non è stato possibile leggere la posizione

journal.window.map.window.explanation.map.fitted.to.these.areas = mappa adattata a queste aree

journal.window.map.window.explanation.margin.of.error.over.or = margine di errore oltre { $margin } o non segnalato

journal.window.map.window.explanation.no.named.town.nearby = nessuna località con un nome nelle vicinanze

journal.window.map.window.explanation.open.it.in.transcripts.to.see = aprilo nella vista ricordi per vederlo o eliminarlo

journal.window.map.window.explanation.the.area.with.the.most.days = l'area con più giorni

journal.window.map.window.explanation.this.trip.s.busiest.area = l'area con più giorni di questo viaggio

journal.window.map.window.explanation.this.version.of.your.journal.has = questa versione del tuo diario non offre il download per la precisione della posizione.

journal.window.map.window.explanation.tied.for.the.most.days = in parità per il maggior numero di giorni

journal.window.map.window.explanation.where.two.reports.cover.the.same = se due segnalazioni si sovrappongono, quel periodo si conta una volta sola.

journal.window.map.window.explanation.your.journal.couldn.t.read.part = il tuo diario non ha potuto leggere parte dei dati di posizione di quel giorno.

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = il tuo orologio dà solo una posizione approssimativa, quindi le sue letture indicano la località, non l'edificio.

journal.window.entities.copy.voice.owner.notice = gestisci la tua voce nella pagina parlanti, separatamente dai campioni di voce delle altre persone.

journal.window.entities.copy.voice.owner.open.speakers = apri parlanti

journal.window.entities.copy.voice.remove.cancel = conserva il campione

journal.window.entities.copy.voice.remove.confirm = rimuovi il campione

journal.window.entities.copy.voice.remove.last.confirm = rimuovi l'ultimo campione

journal.window.entities.copy.voice.remove.title = vuoi rimuovere questo campione di voce?

journal.window.entities.edit.type.leave.person.warning = cambiando il tipo da persona, disattivi per questa entità la corrispondenza automatica della voce e del volto per le foto del profilo. i campioni salvati restano nel diario se torni a persona.

journal.window.entities.facet.detach.confirm.many = { $total_quantity ->
        [one] tenere { $total } entità fuori da { $facet_name }? niente esce dal tuo diario e puoi aggiungere di nuovo il nome quando vuoi.
        [many] tenere { $total } di entità fuori da { $facet_name }? niente esce dal tuo diario e puoi aggiungerle di nuovo quando vuoi.
        *[other] tenere { $total } entità fuori da { $facet_name }? niente esce dal tuo diario e puoi aggiungerle di nuovo quando vuoi.
    }

journal.window.entities.facet.detach.set.done = { $total_quantity ->
        [one] tenuta fuori { $total } entità da { $facet_name }. niente è uscito dal tuo diario.
        [many] tenute fuori { $total } di entità da { $facet_name }. niente è uscito dal tuo diario.
        *[other] tenute fuori { $total } entità da { $facet_name }. niente è uscito dal tuo diario.
    }

journal.window.entities.facet.detach.set.none = non è stato possibile tenere fuori nessuna di queste entità da { $facet_name }.

journal.window.entities.facet.detach.set.part = { $total_quantity ->
        [one] entità tenuta fuori da { $facet_name }: { $done } su { $total }.
        [many] entità tenute fuori da { $facet_name }: { $done } su { $total }.
        *[other] entità tenute fuori da { $facet_name }: { $done } su { $total }.
    }

journal.window.entities.facet.detach.set.still = { $remaining_quantity ->
        [one] { $remaining } non è cambiata ed è ancora selezionata, così puoi riprovare.
        [many] { $remaining } non sono cambiate e sono ancora selezionate, così puoi riprovare.
        *[other] { $remaining } non sono cambiate e sono ancora selezionate, così puoi riprovare.
    }

journal.window.entities.trust.merge.action.named = unisci a "{ $target_name }"

journal.window.entities.trust.merge.cancel = mantieni separati

journal.window.entities.trust.merge.confirm.v2 = vuoi unire "{ $source_name }" a "{ $target_name }"? non puoi annullare l'operazione e il nome resta "{ $target_name }". note, collegamenti alle faccette, campioni di voce e foto confluiscono in "{ $target_name }". "{ $source_name }" resta come altro nome.

journal.window.entities.trust.merge.preview.also.joins = note, collegamenti alle faccette, campioni di voce e foto confluiscono in "{ $target_name }". "{ $source_name }" resta come altro nome.

journal.window.entities.trust.merge.preview.photo.conflict = entrambe le entità hanno una foto del profilo scelta, quindi resta quella di "{ $target_name }".

journal.window.entities.trust.merge.swap.direction = conserva invece "{ $source_name }" come nome

journal.window.entities.voice.remove.body = rimuove definitivamente questo campione dalla voce salvata di { $name }. le etichette dei parlanti nelle registrazioni passate non cambiano. le registrazioni future non lo useranno per riconoscere { $name }.

journal.window.entities.voice.remove.body.unnamed = rimuove definitivamente questo campione dalla voce salvata di questa persona. le etichette dei parlanti nelle registrazioni passate non cambiano. le registrazioni future non useranno il campione per riconoscerla.

journal.window.entities.voice.remove.last.body = rimuove definitivamente l'ultimo campione della voce di { $name }. il riconoscimento automatico della voce di { $name } si interrompe finché non le assegni di nuovo un nome. le etichette dei parlanti passate non cambiano.

journal.window.entities.voice.remove.last.body.unnamed = rimuove definitivamente l'ultimo campione di voce di questa persona. il riconoscimento automatico si interrompe finché non assegni di nuovo un nome alla voce. le etichette dei parlanti passate non cambiano.

journal.window.entities.voice.remove.last.title = vuoi rimuovere l'ultimo campione della voce di { $name }?

journal.window.entities.voice.remove.last.title.unnamed = vuoi rimuovere l'ultimo campione di voce di questa persona?

journal.window.facets.activities.edit.scope.helper = ciò che scrivi qui resta come l'hai scritto. salvando si aggiorna il riepilogo del giorno. "il tuo racconto" si applica anche alle attività sovrapposte nelle altre faccette, e i loro resoconti si aggiornano di conseguenza.

journal.window.facets.activities.edit.scope.helper.body = ciò che scrivi qui resta come l'hai scritto.

journal.window.facets.activities.hide.group.confirm.action = nascondi tutte e { $count }

journal.window.facets.activities.hide.group.confirm.body.multiday = { $others_quantity ->
    [one] questa voce è collegata a 1 altra nell'arco di { $days } giorni. se la nascondi, tutte e { $total } spariscono dalle viste, dalla ricerca e dalle nuove richieste degli agenti. i dati degli allenamenti restano intatti e puoi attivare "mostra le attività nascoste" quando vuoi.
    [many] questa voce è collegata ad altre { $others } voci nell'arco di { $days } giorni. se la nascondi, tutte e { $total } spariscono dalle viste, dalla ricerca e dalle nuove richieste degli agenti. i dati degli allenamenti restano intatti e puoi attivare "mostra le attività nascoste" quando vuoi.
   *[other] questa voce è collegata ad altre { $others } voci nell'arco di { $days } giorni. se la nascondi, tutte e { $total } spariscono dalle viste, dalla ricerca e dalle nuove richieste degli agenti. i dati degli allenamenti restano intatti e puoi attivare "mostra le attività nascoste" quando vuoi.
    }

journal.window.facets.activities.hide.group.confirm.body.sameday = { $others_quantity ->
    [one] questa voce è collegata a 1 altra. se la nascondi, tutte e { $total } spariscono dalle viste, dalla ricerca e dalle nuove richieste degli agenti. i dati degli allenamenti restano intatti e puoi attivare "mostra le attività nascoste" quando vuoi.
    [many] questa voce è collegata ad altre { $others } voci. se la nascondi, tutte e { $total } spariscono dalle viste, dalla ricerca e dalle nuove richieste degli agenti. i dati degli allenamenti restano intatti e puoi attivare "mostra le attività nascoste" quando vuoi.
   *[other] questa voce è collegata ad altre { $others } voci. se la nascondi, tutte e { $total } spariscono dalle viste, dalla ricerca e dalle nuove richieste degli agenti. i dati degli allenamenti restano intatti e puoi attivare "mostra le attività nascoste" quando vuoi.
    }

journal.window.facets.activities.hide.group.confirm.cancel = mantieni visibili

journal.window.facets.activities.hide.group.confirm.title = vuoi nascondere tutte e { $count } le voci di allenamento?

journal.window.facets.activities.history.undo.receipt = modifica annullata. aggiornamento del riepilogo del giorno in corso.

journal.window.facets.activities.history.undo.receipt.body = modifica annullata.

journal.window.facets.activities.history.undo.subline = ripristina anche le attività sovrapposte.

journal.window.facets.curation.facet.create.scope = una parte del tuo diario non si adatta bene alle tue faccette. una nuova faccetta parte vuota e si riempie dai giorni successivi. le attività passate restano dove sono e puoi sempre creare una faccetta più tardi nelle impostazioni.

journal.window.facets.curation.pair.combined.receipt = unite in una sola voce.

journal.window.facets.curation.pair.confirm.action = unisci le voci

journal.window.facets.curation.pair.confirm.body = unisce definitivamente i loro campioni vocali in una sola voce. per ora non cambia nulla nelle trascrizioni o nelle persone.

journal.window.facets.curation.pair.confirm.cancel = mantieni separati

journal.window.facets.curation.pair.confirm.title = vuoi unire queste due voci?

journal.window.facets.curation.suggestions.person.voice.samples.count = { $quantity ->
    [one] { $count } campione di voce
    [many] { $count } di campioni di voce
   *[other] { $count } campioni di voce
    }

journal.window.facets.curation.suggestions.same.person.merge.action = unisci a "{ $kept_name }"

journal.window.facets.experiences.hold.release.confirm.action.moment = riscrivi il momento salvato

journal.window.facets.experiences.hold.release.confirm.action.summary = riscrivi il riepilogo salvato

journal.window.facets.experiences.hold.release.confirm.action.title = riscrivi il titolo salvato

journal.window.facets.experiences.hold.release.confirm.body.moment = sostituisce il testo che hai salvato per questo momento con una nuova versione del diario. non puoi annullare la riscrittura.

journal.window.facets.experiences.hold.release.confirm.body.summary = sostituisce il testo che hai salvato per il riepilogo con un nuovo riepilogo del diario. non puoi annullare la riscrittura.

journal.window.facets.experiences.hold.release.confirm.body.title = sostituisce il titolo che hai salvato con un nuovo titolo del diario. non puoi annullare la riscrittura.

journal.window.facets.experiences.hold.release.confirm.cancel = conserva le mie parole

journal.window.facets.experiences.hold.release.confirm.title.moment = vuoi lasciare che il diario riscriva questo momento?

journal.window.facets.experiences.hold.release.confirm.title.summary = vuoi lasciare che il diario riscriva questo riepilogo?

journal.window.facets.experiences.hold.release.confirm.title.title = vuoi lasciare che il diario riscriva questo titolo?

journal.window.facets.experiences.hold.release.receipt.moment = nuovo momento in coda. si aggiorna in secondo piano.

journal.window.facets.experiences.hold.release.receipt.summary = nuovo riepilogo in coda. si aggiorna in secondo piano.

journal.window.facets.experiences.hold.release.receipt.title = nuovo titolo in coda. si aggiorna in secondo piano.

journal.window.entities.copy.conn.index.status.action = controlla lo stato del diario →

journal.window.entities.merge.evidence.same.email = entrambi hanno lo stesso indirizzo email

journal.window.entities.merge.evidence.shared.alias = entrambi sono noti con lo stesso nome

journal.window.entities.merge.evidence.name.variant = i due nomi sono simili

journal.window.entities.merge.preview.direction.keep.aka = { $source_name } confluisce in { $target_name } · conserva "{ $source_name }" come altro nome

journal.window.entities.detail.last.spoke.or.met.date = ultima conversazione o incontro: { $day }

journal.window.entities.detail.last.message.date = ultimo messaggio: { $day }

journal.window.facets.activities.calendar.standalone.title = sul tuo calendario: { $meeting_title }

journal.window.facets.activities.calendar.standalone.untitled = sul tuo calendario

journal.window.facets.activities.experiences.open = apri l'esperienza

journal.window.facets.activities.experiences.part.of = fa parte di: { $experience_title }

journal.window.facets.activities.experiences.start = avvia un'esperienza da questa attività

journal.window.facets.activities.tip.body = le attività sono singoli intervalli di tempo ricavati da registrazioni, schermate, note e foto. ciascuna appartiene a una faccetta. quando una o più attività fanno parte di una storia più ampia, il diario le raggruppa anche nelle esperienze.

journal.window.facets.activities.tip.dismiss = capito

journal.window.facets.activities.tip.heading = cosa sono le attività

journal.window.facets.activities.tip.schematic.activity = un'attività

journal.window.facets.activities.tip.schematic.activity.sub = intervallo di tempo dedicato a una faccetta

journal.window.facets.activities.tip.schematic.experience = esperienza

journal.window.facets.activities.tip.schematic.experience.sub = raggruppate qui se significative

journal.window.facets.activities.tip.schematic.segments = segmenti

journal.window.facets.activities.tip.schematic.segments.sub = registrazioni, schermate e foto

journal.window.facets.experiences.action.add = aggiungi

journal.window.facets.experiences.action.back.to.list = torna all'elenco

journal.window.facets.experiences.action.cancel = annulla

journal.window.facets.experiences.action.done = fatto

journal.window.facets.experiences.action.edit = modifica

journal.window.facets.experiences.action.edit.activities = aggiungi o rimuovi attività

journal.window.facets.experiences.action.hide = nascondi

journal.window.facets.experiences.action.load.more = carica esperienze precedenti

journal.window.facets.experiences.action.new = nuova esperienza

journal.window.facets.experiences.action.open.in.activities = apri in attività

journal.window.facets.experiences.action.open.photo = apri la foto

journal.window.facets.experiences.action.open.transcripts = apri in ricordi

journal.window.facets.experiences.action.remove = rimuovi

journal.window.facets.experiences.action.save.changes = salva le modifiche

journal.window.facets.experiences.action.show.hidden = mostra nascosti

journal.window.facets.experiences.action.stop.showing.hidden = nascondi di nuovo gli elementi nascosti

journal.window.facets.experiences.action.undo = annulla

journal.window.facets.experiences.action.unhide = mostra di nuovo

journal.window.facets.experiences.activities.alike = alcune di queste attività sembrano uguali, quindi non puoi rimuoverle qui. controlla il giorno per vedere cosa contiene.

journal.window.facets.experiences.activities.cross.helper = mostra le attività vicine nel tempo di altre faccette. questa esperienza resta in { $facet_name }.

journal.window.facets.experiences.activities.cross.toggle = includi attività di altre faccette

journal.window.facets.experiences.activities.heading = attività di questa esperienza

journal.window.facets.experiences.activities.included = incluse

journal.window.facets.experiences.activities.nearby.cross = attività vicine nel tempo nelle tue faccette

journal.window.facets.experiences.activities.nearby.empty.cross = nessun'altra attività vicina nel tempo nelle tue faccette.

journal.window.facets.experiences.activities.nearby.empty.facet = nessun'altra attività vicina nel tempo in { $facet_name }.

journal.window.facets.experiences.activities.nearby.facet = attività vicine nel tempo in { $facet_name }

journal.window.facets.experiences.activities.remove.note = rimuovere un'attività impedisce al diario di aggiungerla di nuovo in automatico.

journal.window.facets.experiences.detail.not.found = questa esperienza non è stata trovata nel tuo diario. puoi sceglierne un'altra dall'elenco.

journal.window.facets.experiences.activities.update.error = non è stato possibile aggiornare le attività. non è cambiato nulla.

journal.window.facets.experiences.create.day = giorno

journal.window.facets.experiences.create.error = non è stato possibile creare l'esperienza. non è cambiato nulla.

journal.window.facets.experiences.create.facet = faccetta

journal.window.facets.experiences.create.heading = nuova esperienza

journal.window.facets.experiences.create.no.activities = nessuna attività in questo giorno.

journal.window.facets.experiences.create.optional.placeholder = lascia vuoto per farlo scrivere al diario

journal.window.facets.experiences.create.pick.activities = scegli le attività da raggruppare

journal.window.facets.experiences.create.submit = crea l'esperienza

journal.window.facets.experiences.create.summary.optional = riepilogo (facoltativo)

journal.window.facets.experiences.create.title.optional = titolo (facoltativo)

journal.window.facets.experiences.create.validation.pick = scegli almeno un'attività per avviare un'esperienza.

journal.window.facets.experiences.cue.edited = modificata da te

journal.window.facets.experiences.cue.hidden = nascosta

journal.window.facets.experiences.day.show.all = mostra tutti i giorni

journal.window.facets.experiences.detail.placeholder = scegli un'esperienza per leggere i suoi momenti e le attività che la compongono.

journal.window.facets.experiences.edit.helper = i campi che modifichi restano come li hai scritti finché le relative attività fanno parte di questa esperienza.

journal.window.facets.experiences.edit.save.error = non è stato possibile salvare le modifiche. non è cambiato nulla.

journal.window.facets.experiences.empty.all.body = il diario raggruppa gli episodi significativi a fine giornata. puoi anche raggruppare tu le tue attività in un'esperienza.

journal.window.facets.experiences.empty.all.heading = ancora nessuna esperienza

journal.window.facets.experiences.empty.day.create = creane una dalle attività di questo giorno

journal.window.facets.experiences.empty.day.heading = nessuna esperienza di questo giorno

journal.window.facets.experiences.empty.day.none.body = quando arriveranno attività per questo giorno, gli eventuali episodi significativi compariranno qui.

journal.window.facets.experiences.empty.day.none.heading = nessuna esperienza o attività in questo giorno

journal.window.facets.experiences.empty.day.view.activities = vedi le attività

journal.window.facets.experiences.empty.day.with.activities = { $quantity ->
    [one] 1 attività è rimasta in attività. il diario trasforma in esperienze solo gli episodi significativi. puoi anche crearne una tu.
    [many] { $count } di attività sono rimaste in attività. il diario trasforma in esperienze solo gli episodi significativi. puoi anche crearne una tu.
   *[other] { $count } attività sono rimaste in attività. il diario trasforma in esperienze solo gli episodi significativi. puoi anche crearne una tu.
    }

journal.window.facets.experiences.empty.facet.body = puoi sfogliare le esperienze delle altre faccette.

journal.window.facets.experiences.empty.facet.heading = nessuna esperienza in { $facet_name }

journal.window.facets.experiences.empty.facet.show.all = mostra tutte le faccette

journal.window.facets.experiences.field.moments = momenti

journal.window.facets.experiences.field.summary = riepilogo

journal.window.facets.experiences.field.time = orario

journal.window.facets.experiences.field.time.end = ora di fine

journal.window.facets.experiences.field.title = titolo

journal.window.facets.experiences.field.what.happened = cosa è successo

journal.window.facets.experiences.heading = esperienze

journal.window.facets.experiences.heading.moments = momenti

journal.window.facets.experiences.hidden.footer.count = { $quantity ->
    [one] 1 nascosta
    [many] { $count } nascoste
   *[other] { $count } nascoste
    }

journal.window.facets.experiences.hidden.showing.count = { $quantity ->
    [one] 1 nascosta visibile
    [many] { $count } nascoste visibili
   *[other] { $count } nascoste visibili
    }

journal.window.facets.experiences.hide.error = non è stato possibile nascondere questa esperienza. non è cambiato nulla.

journal.window.facets.experiences.hold.kept = conservato come l'hai scritto

journal.window.facets.experiences.hold.release = lascia riscrivere al diario

journal.window.facets.experiences.load.error = non è stato possibile caricare le esperienze. ricarica per riprovare.

journal.window.facets.experiences.loading = caricamento delle esperienze...

journal.window.facets.experiences.loading.more = caricamento delle esperienze precedenti...

journal.window.facets.experiences.media.photo.alt = foto di questo momento

journal.window.facets.experiences.meta.moments.count = { $quantity ->
    [one] 1 momento
    [many] { $count } di momenti
   *[other] { $count } momenti
    }

journal.window.facets.experiences.meta.photos.count = { $quantity ->
    [one] 1 foto
    [many] { $count } di foto
   *[other] { $count } foto
    }

journal.window.facets.experiences.meta.about = argomenti: { $names }

journal.window.facets.experiences.meta.with = con { $people }

journal.window.facets.experiences.moment.add = aggiungi un momento

journal.window.facets.experiences.moment.move.down = sposta il momento in basso

journal.window.facets.experiences.moment.move.up = sposta il momento in alto

journal.window.facets.experiences.moment.photo.attach = allega

journal.window.facets.experiences.moment.photo.attached = allegata

journal.window.facets.experiences.moment.photos.empty = nessuna foto allegata alle attività di questa esperienza.

journal.window.facets.experiences.moment.photos.label = foto di questo momento

journal.window.facets.experiences.moment.remove = rimuovi il momento

journal.window.facets.experiences.provenance.helper = apri un'attività per vederne tutti i dettagli o vai direttamente a un segmento della trascrizione.

journal.window.facets.experiences.provenance.summary = { $quantity ->
    [one] basata su 1 attività
    [many] basata su { $count } di attività
   *[other] basata su { $count } attività
    }

journal.window.facets.experiences.scope.all = tutte le faccette

journal.window.facets.experiences.scope.facet = ora vedi { $facet_name }

journal.window.facets.experiences.source.unknown = una fonte sconosciuta

journal.window.facets.experiences.tip.body = un'esperienza riunisce una o più attività di una conversazione significativa, un'uscita o un periodo di lavoro. le altre restano in attività. puoi anche raggrupparle tu in un'esperienza.

journal.window.facets.experiences.tip.dismiss = capito

journal.window.facets.experiences.tip.heading = cosa sono le esperienze

journal.window.facets.experiences.tip.schematic.activities = attività (singoli intervalli in una faccetta)

journal.window.facets.experiences.tip.schematic.ex1 = 17:40 · spesa

journal.window.facets.experiences.tip.schematic.ex2 = 19:15 · chiacchiere a cena

journal.window.facets.experiences.tip.schematic.ex3 = 19:20 · foto del tavolo

journal.window.facets.experiences.tip.schematic.exp.meta = 2 momenti · 1 foto

journal.window.facets.experiences.tip.schematic.exp.title = cena con i vicini

journal.window.facets.experiences.tip.schematic.experience = esperienza

journal.window.facets.experiences.unhide.error = non è stato possibile mostrare di nuovo questa esperienza. non è cambiato nulla.

journal.window.facets.experiences.updating.create = scrittura in corso di una prima bozza dalle attività che hai scelto.

journal.window.facets.experiences.updating.plain = aggiornamento in corso dell'esperienza a partire dalle sue attività.

journal.window.facets.experiences.updating.with.holds = aggiornamento in corso delle parti non modificate a partire dalle attività. le tue modifiche restano finché restano le relative attività.

journal.window.facets.experiences.moment.from = da { $activity }

journal.window.facets.experiences.prov.parts.hide = { $quantity ->
    [one] nascondi il suo segmento
    [many] nascondi i suoi segmenti
   *[other] nascondi i suoi segmenti
    }

journal.window.facets.experiences.prov.parts.show = { $quantity ->
    [one] mostra il suo segmento
    [many] mostra i suoi segmenti ({ $count })
   *[other] mostra i suoi { $count } segmenti
    }

journal.window.facets.experiences.action.share = condividi

journal.window.facets.experiences.cue.shared.by = condivisa da { $name }

journal.window.facets.experiences.group.add = aggiungi persone tramite handle Atmosphere

journal.window.facets.experiences.group.name = nome del gruppo

journal.window.facets.experiences.group.name.help = tutti nel gruppo vedono questo nome.

journal.window.facets.experiences.group.roster.note = tutti nel gruppo possono vedere chi altro ne fa parte e condividere qui le proprie esperienze.

journal.window.facets.experiences.group.submit = crea il gruppo

journal.window.facets.experiences.group.title = crea un gruppo

journal.window.facets.experiences.invite.back = torna alla condivisione di { $title }

journal.window.facets.experiences.invite.body = invialo nel modo in cui vi parlate di solito. si apre nel diario dell'altra persona o in qualsiasi app che legge i ricordi condivisi.

journal.window.facets.experiences.invite.copy = copia il link

journal.window.facets.experiences.invite.heading = invia questo link a { $name }

journal.window.facets.experiences.invite.more = altri modi per aprirlo

journal.window.facets.experiences.invite.more.body = questo è l'indirizzo proprio dello spazio. qualsiasi diario o app che legge i ricordi condivisi può aprirlo da qui.

journal.window.facets.experiences.invite.privacy = il link apre una pagina su solstone.app, ma la parte che identifica lo spazio resta nel browser dell'altra persona. sol pbc non la vede mai.

journal.window.facets.experiences.link.close.group = chiudi questo gruppo

journal.window.facets.experiences.link.close.group.body = tutto ciò che hai condiviso viene rimosso e nessuno potrà più aggiungere altro. le copie che le persone hanno già restano con loro.

journal.window.facets.experiences.link.handle = il suo handle Atmosphere

journal.window.facets.experiences.link.handle.help = chiediglielo. assomiglia a un indirizzo web.

journal.window.facets.experiences.link.handle.placeholder = per esempio, rosaline.verona.example

journal.window.facets.experiences.link.leave.group = esci da questo gruppo

journal.window.facets.experiences.link.leave.group.body = le tue esperienze vengono rimosse e smetti di ricevere quelle degli altri. le copie che le persone hanno già restano con loro.

journal.window.facets.experiences.link.notfound = non è stato possibile trovare { $handle }. controlla con la persona che sia scritto correttamente.

journal.window.facets.experiences.link.shareback = consenti anche a questa persona di condividere qui le proprie esperienze

journal.window.facets.experiences.link.shareback.help = il diario o l'app di questa persona può aggiungere esperienze a questo spazio, così vedi ciò che condivide.

journal.window.facets.experiences.link.shared.list = cosa hai condiviso qui

journal.window.facets.experiences.link.shared.none = ancora niente.

journal.window.facets.experiences.link.title = collega una persona

journal.window.facets.experiences.link.unlink = scollega { $name }

journal.window.facets.experiences.link.unlink.body = tutto ciò che hai condiviso con { $name } viene rimosso dal tuo spazio. le copie che ha già restano con quella persona.

journal.window.facets.experiences.member.add = aggiungi una persona

journal.window.facets.experiences.member.add.help = chi aggiungi può vedere tutto ciò che è già condiviso qui.

journal.window.facets.experiences.member.can.see = può vedere

journal.window.facets.experiences.member.can.share = può vedere e condividere

journal.window.facets.experiences.member.heading = in questo spazio

journal.window.facets.experiences.member.remove = rimuovi

journal.window.facets.experiences.member.remove.body = smette di ricevere le esperienze nuove o aggiornate da questo gruppo. quello che ha già resta con quella persona.

journal.window.facets.experiences.member.remove.title = vuoi rimuovere { $name } da { $group }?

journal.window.facets.experiences.member.you = tu

journal.window.facets.experiences.people.account = il tuo account Atmosphere

journal.window.facets.experiences.people.account.none = la condivisione usa il tuo account Atmosphere. accedi da qui e il diario conserva l'accesso.

journal.window.facets.experiences.people.account.renew = accedi di nuovo entro il { $date } per continuare a condividere.

journal.window.facets.experiences.people.account.signed = accesso come { $handle }

journal.window.facets.experiences.people.account.signin = accedi con Atmosphere

journal.window.facets.experiences.people.account.signout = esci

journal.window.facets.experiences.people.detail.placeholder = scegli una persona o un gruppo per vedere cosa condividi con quella persona o quel gruppo.

journal.window.facets.experiences.people.empty.groups = ancora nessun gruppo.

journal.window.facets.experiences.people.empty.people = non hai ancora collegato nessuno.

journal.window.facets.experiences.people.groups = gruppi

journal.window.facets.experiences.people.link.person = collega una persona

journal.window.facets.experiences.people.people = persone

journal.window.facets.experiences.people.row.invited = invito del { $date }

journal.window.facets.experiences.people.start.group = crea un gruppo

journal.window.facets.experiences.people.unbuilt = persone e gruppi non sono ancora disponibili in questa versione.

journal.window.facets.experiences.preview.made.from = ricavato da

journal.window.facets.experiences.preview.parts = { $quantity ->
    [one] 1 segmento
    [many] { $count } di segmenti
   *[other] { $count } segmenti
    }

journal.window.facets.experiences.preview.with = con { $names }

journal.window.facets.experiences.receipt.copied = link copiato.

journal.window.facets.experiences.receipt.linked = collegamento con { $name } creato. invia il link a questa persona così può trovare ciò che condividi.

journal.window.facets.experiences.receipt.saved = salvata. { $name } riceve la nuova versione.

journal.window.facets.experiences.receipt.shared = condivisa con { $name }. quando l'esperienza cambia, si aggiorna anche la copia che ha ricevuto.

journal.window.facets.experiences.receipt.unshared = condivisione con { $name } revocata.

journal.window.facets.experiences.received.empty.body = quando una persona che hai collegato condivide un'esperienza, questa compare qui con il nome di chi l'ha condivisa.

journal.window.facets.experiences.received.empty.heading = nessuna esperienza ancora condivisa con te

journal.window.facets.experiences.received.footer = { $name } ha condiviso questa esperienza. si aggiorna quando la modifica.

journal.window.facets.experiences.received.from.group = in { $group }

journal.window.facets.experiences.received.lost = non fai più parte dello spazio di { $name }. ciò che avevi già è ancora qui.

journal.window.facets.experiences.received.made.from.help = { $name } ha condiviso quando sono accadute queste cose, senza condividerne il contenuto.

journal.window.facets.experiences.received.no.reshare = dal tuo diario non puoi ricondividere le esperienze condivise con te.

journal.window.facets.experiences.received.private = resta fuori dalle tue esperienze.

journal.window.facets.experiences.received.unbuilt = le esperienze condivise con te non sono ancora disponibili in questa versione.

journal.window.facets.experiences.scope.activities = { $quantity ->
    [one] 1 titolo di attività con i relativi orari
    [many] { $count } di titoli di attività con i relativi orari
   *[other] { $count } titoli di attività con i relativi orari
    }

journal.window.facets.experiences.scope.moments = { $quantity ->
    [one] 1 momento
    [many] { $count } di momenti
   *[other] { $count } momenti
    }

journal.window.facets.experiences.scope.people = { $quantity ->
    [one] 1 persona
    [many] { $count } di persone
   *[other] { $count } persone
    }

journal.window.facets.experiences.scope.photos = { $quantity ->
    [one] 1 foto
    [many] { $count } di foto
   *[other] { $count } foto
    }

journal.window.facets.experiences.scope.places = { $quantity ->
    [one] 1 luogo
    [many] { $count } di luoghi
   *[other] { $count } luoghi
    }

journal.window.facets.experiences.shared.action.another = condividi con un'altra persona

journal.window.facets.experiences.shared.action.change = modifica

journal.window.facets.experiences.shared.action.unshare = revoca la condivisione

journal.window.facets.experiences.shared.heading = condivisa con

journal.window.facets.experiences.shared.left.out = { $quantity ->
    [one] 1 elemento escluso
    [many] { $count } di elementi esclusi
   *[other] { $count } elementi esclusi
    }

journal.window.facets.experiences.shared.state.ok = tutto in pari

journal.window.facets.experiences.shared.state.signin = accedi di nuovo

journal.window.facets.experiences.shared.state.signin.body = accedi all'account Atmosphere che hai usato per questo collegamento per completare la condivisione.

journal.window.facets.experiences.shared.state.updating = aggiornamento in corso

journal.window.facets.experiences.shared.state.updating.body = il diario sta riscrivendo parti di questa esperienza. { $name } riceve la nuova versione quando ha finito.

journal.window.facets.experiences.shared.state.waiting = in attesa di invio

journal.window.facets.experiences.shared.state.waiting.body = le tue scelte sono salvate. il diario riproverà.

journal.window.facets.experiences.shared.tier.full = panoramica, momenti, foto e attività

journal.window.facets.experiences.shared.tier.moments = panoramica, momenti e foto

journal.window.facets.experiences.shared.tier.overview = solo panoramica

journal.window.facets.experiences.sheet.act.goes = va a { $name }

journal.window.facets.experiences.sheet.act.goes.heading = il titolo, "{ $title }"

journal.window.facets.experiences.sheet.act.goes.parts = { $quantity ->
    [one] quando è iniziato e finito il segmento
    [many] quando è iniziato e finito ogni segmento ({ $count } in totale)
   *[other] quando è iniziato e finito ogni segmento ({ $count } in totale)
    }

journal.window.facets.experiences.sheet.act.goes.times = quando si è svolta, { $time }

journal.window.facets.experiences.sheet.act.hide = nascondi cosa viene inviato

journal.window.facets.experiences.sheet.act.show = mostra cosa viene inviato

journal.window.facets.experiences.sheet.act.stays = resta nel tuo diario

journal.window.facets.experiences.sheet.action.retry = riprova

journal.window.facets.experiences.sheet.custody = passa dal tuo diario al tuo account Atmosphere, in uno spazio per le persone che fai entrare. sol pbc non lo vede mai.

journal.window.facets.experiences.sheet.custody.hosts = gli spazi non sono protetti da cifratura end-to-end. chi gestisce l'host del tuo account Atmosphere, e gli host delle persone con cui condividi, possono leggere ciò che è conservato lì, come possono leggere i tuoi post.

journal.window.facets.experiences.sheet.custody.more = come funziona

journal.window.facets.experiences.sheet.custody.signed = il diario scrive la voce direttamente, con il tuo accesso. lungo il percorso non passa niente da sol pbc.

journal.window.facets.experiences.sheet.custody.unshare = quando revochi la condivisione, la voce viene rimossa dallo spazio e le app delle altre persone la tolgono al controllo successivo. una copia che qualcuno ha già può restare con quella persona.

journal.window.facets.experiences.sheet.edit.words = vuoi usare altre parole? { $edit_start }modifica l'esperienza{ $edit_end }. le modifiche arrivano a tutte le persone con cui è condivisa.

journal.window.facets.experiences.sheet.error.send = non è stato possibile confermare se la modifica è arrivata al tuo account Atmosphere. le tue scelte sono ancora qui. riprova.

journal.window.facets.experiences.sheet.group.activities = attività

journal.window.facets.experiences.sheet.group.members = { $quantity ->
    [one] 1 persona
    [many] { $count } di persone
   *[other] { $count } persone
    }

journal.window.facets.experiences.sheet.group.moments = momenti

journal.window.facets.experiences.sheet.group.about = argomenti

journal.window.facets.experiences.sheet.group.people = persone

journal.window.facets.experiences.sheet.group.photos = foto

journal.window.facets.experiences.sheet.group.places = luoghi

journal.window.facets.experiences.sheet.named = il nome { $first } compare ancora qui: { $where }.

journal.window.facets.experiences.sheet.named.fix.activity = per escludere il nome dalle attività, lascia fuori quell'attività.

journal.window.facets.experiences.sheet.named.fix.words = per cambiare il testo, modifica l'esperienza.

journal.window.facets.experiences.sheet.pane.choose = scegli

journal.window.facets.experiences.sheet.pane.preview = anteprima

journal.window.facets.experiences.sheet.photo.help = le foto vengono inviate senza i dati sulla posizione o sulla fotocamera.

journal.window.facets.experiences.sheet.place.help = viene inviato il nome del luogo, senza un punto sulla mappa.

journal.window.facets.experiences.sheet.preview = cosa vedrà { $name }

journal.window.facets.experiences.sheet.preview.help = questo è ciò che va a { $name }, più i dettagli nella voce qui sotto, come nomi completi, orari esatti e il tuo fuso orario. la sua app decide come mostrarlo.

journal.window.facets.experiences.sheet.preview.none = cosa vedranno

journal.window.facets.experiences.sheet.preview.record = vedi la voce stessa

journal.window.facets.experiences.sheet.scope = a { $name } vanno il titolo, il riepilogo e quando è successo, più { $parts }.

journal.window.facets.experiences.sheet.scope.left = { $quantity ->
    [one] 1 elemento escluso.
    [many] { $count } di elementi esclusi.
   *[other] { $count } elementi esclusi.
    }

journal.window.facets.experiences.sheet.scope.only = a { $name } vanno il titolo, il riepilogo e quando è successo.

journal.window.facets.experiences.sheet.signin.action = accedi con Atmosphere

journal.window.facets.experiences.sheet.signin.body = accedi con un account Bluesky o Atmosphere compatibile per condividere esperienze. il tuo diario accede direttamente e conserva l'accesso.

journal.window.facets.experiences.sheet.signin.heading = accedi per condividere

journal.window.facets.experiences.sheet.submit = condividi con { $name }

journal.window.facets.experiences.sheet.submit.none = condividi

journal.window.facets.experiences.sheet.submit.update = salva per { $name }

journal.window.facets.experiences.sheet.them = chi riceve

journal.window.facets.experiences.sheet.tier = quanto condividere

journal.window.facets.experiences.sheet.tier.full = panoramica, momenti, foto e attività

journal.window.facets.experiences.sheet.tier.full.help.times = aggiunge le attività da cui è nata: il titolo di ciascuna, l'inizio e la fine di ogni attività e dei suoi segmenti. il contenuto resta nel tuo diario.

journal.window.facets.experiences.sheet.tier.moments = panoramica, momenti e foto

journal.window.facets.experiences.sheet.tier.moments.help = aggiunge ciascun momento e le foto che hai scelto per quel momento.

journal.window.facets.experiences.sheet.tier.overview = solo panoramica

journal.window.facets.experiences.sheet.tier.overview.help = il titolo, il riepilogo e quando è successo, più le persone e i luoghi che lasci inclusi.

journal.window.facets.experiences.sheet.title = condividi questa esperienza

journal.window.facets.experiences.sheet.validation.pick = scegli prima con chi condividere.

journal.window.facets.experiences.sheet.whats.in = cosa contiene

journal.window.facets.experiences.sheet.whats.in.help = quello che lasci fuori resta fuori, anche quando l'esperienza si aggiorna.

journal.window.facets.experiences.sheet.with = con

journal.window.facets.experiences.sheet.with.already = già condivisa

journal.window.facets.experiences.sheet.with.empty = non hai ancora collegato nessuno. collega una persona o crea un gruppo, poi condividi da qui con quella persona o quel gruppo.

journal.window.facets.experiences.sheet.with.link = collega una persona

journal.window.facets.experiences.sheet.with.unbuilt = il collegamento di persone e gruppi non è ancora disponibile in questa versione. puoi comunque scegliere cosa inviare e vederne l'anteprima.

journal.window.facets.experiences.social.error = non è stato possibile connettersi al tuo account Atmosphere. riprova tra poco.

journal.window.facets.experiences.tab.people = persone e gruppi

journal.window.facets.experiences.tab.received = condivise con te

journal.window.facets.experiences.tab.yours = le tue

journal.window.facets.experiences.unshare.body = viene rimossa dal tuo spazio e l'app dell'altra persona la toglie al prossimo controllo. una copia che ha già può restare con quella persona.

journal.window.facets.experiences.unshare.confirm = revoca la condivisione

journal.window.facets.experiences.unshare.keep = continua a condividere

journal.window.facets.experiences.unshare.title = vuoi revocare la condivisione con { $name }?

journal.window.facets.experiences.where.activity = un'attività

journal.window.facets.experiences.where.moment = un momento

journal.window.facets.experiences.where.summary = il riepilogo

journal.window.facets.experiences.where.title = il titolo

journal.window.entities.faces.from.photo.day = da una foto del { $day }

journal.window.entities.faces.photo.alt = foto del profilo da una foto del { $day } che potrebbe mostrare { $entity_name }

journal.window.entities.faces.meeting.alt.photos = foto del profilo da una riunione del { $day } che potrebbe mostrare { $entity_name }

journal.window.entities.faces.possible.lede.photos = queste foto del profilo dalle tue riunioni o foto potrebbero mostrare { $entity_name }. non ne viene usata nessuna finché non ne scegli una.

journal.window.entities.copy.faces.suggested.lede.photos = il tuo diario ha scelto questa foto del profilo dalle tue riunioni. è solo un suggerimento finché non confermi.

journal.window.entities.faces.unconfirmed.alt.photos = foto del profilo da una riunione o da una foto che potrebbe mostrare { $entity_name }, senza conferma

journal.window.entities.curation.browse.bridge.listed = { $quantity ->
    [one] 1 di questi nomi è un indizio che aiuta a collocare i momenti in { $facet_name }.
    [many] tra questi nomi ci sono { $count } indizi che aiutano a collocare i momenti in { $facet_name }.
   *[other] tra questi nomi ci sono { $count } indizi che aiutano a collocare i momenti in { $facet_name }.
    }

journal.window.entities.curation.browse.bridge.review = rivedi gli indizi

journal.window.entities.curation.browse.bridge.shared = nessun nome da { $facet_name } è ancora usato come indizio.

journal.window.entities.curation.browse.bridge.why = scopri perché

journal.window.entities.curation.browse.bridge.empty = ancora nessun nome in { $facet_name }.

journal.window.entities.curation.browse.bridge.add = aggiungi indizi

journal.window.entities.curation.facets.subtitle = dove compare { $entity_name } nel tuo diario. se una faccetta usa { $entity_name } tra i suoi 20 indizi principali, è indicato qui sotto.

journal.window.entities.curation.facets.clue.pill = indizio per { $facet_name }

journal.window.entities.curation.facets.clues.link = elenco degli indizi

journal.window.entities.curation.facets.edit.context = modifica il contesto

journal.window.entities.curation.facets.add.context = aggiungi contesto

journal.window.entities.curation.facets.move = sposta in…

journal.window.entities.curation.facets.keep.out = tieni fuori

journal.window.entities.curation.facets.add.trigger = + aggiungi a una faccetta

journal.window.entities.curation.facets.context.placeholder = nota facoltativa su come { $entity_name } si collega a questa faccetta

journal.window.entities.curation.facets.add.submit = aggiungi

journal.window.entities.curation.facets.kept.out.label = escluso da:

journal.window.entities.curation.facets.add.back = aggiungi di nuovo

journal.window.entities.curation.facets.add.back.tip.notes = { $quantity ->
    [one] ripristina 1 nota salvata da { $facet_name }
    [many] ripristina { $count } di note salvate da { $facet_name }
   *[other] ripristina { $count } note salvate da { $facet_name }
    }

journal.window.entities.curation.facets.add.back.tip.none = aggiunge di nuovo { $entity_name } a { $facet_name }

journal.window.entities.curation.facets.none.active = al momento non è in alcuna faccetta.

journal.window.entities.curation.notes.filter.all = tutte ({ $count })

journal.window.entities.curation.notes.add.trigger = + aggiungi una nota

journal.window.entities.curation.notes.add.facet.label = in

journal.window.entities.curation.notes.add.placeholder = scrivi una nota su { $entity_name } perché il tuo diario la ricordi

journal.window.entities.curation.notes.add.submit = salva la nota

journal.window.entities.curation.notes.menu.label = azioni sulla nota

journal.window.entities.curation.notes.menu.edit = modifica

journal.window.entities.curation.notes.menu.move = sposta in…

journal.window.entities.curation.notes.menu.hide = nascondi la nota

journal.window.entities.curation.notes.edited.tag = modificata

journal.window.entities.curation.notes.edit.save = salva

journal.window.entities.curation.notes.edit.cancel = annulla

journal.window.entities.curation.notes.edit.helper = gli aggiornamenti giornalieri non sovrascrivono una nota modificata e rileggere i giorni meno recenti non ripristina il testo precedente.

journal.window.entities.curation.notes.move.heading = sposta questa nota in

journal.window.entities.curation.notes.move.effect = sposta questa nota in { $to_facet }. se { $entity_name } non è ancora in { $to_facet }, aggiunge anche il nome.

journal.window.entities.curation.notes.hide.toast = nota nascosta da note, ricerca e indizi.

journal.window.entities.curation.notes.hide.undo = annulla

journal.window.entities.curation.notes.hidden.summary = { $quantity ->
    [one] 1 nota nascosta
    [many] { $count } di note nascoste
   *[other] { $count } note nascoste
    }

journal.window.entities.curation.notes.hidden.restore = ripristina

journal.window.entities.curation.notes.error.save = non è stato possibile salvare la nota. riprova.

journal.window.entities.curation.notes.error.move = non è stato possibile spostare la nota. riprova.

journal.window.entities.curation.notes.error.hide = non è stato possibile nascondere la nota. riprova.

journal.window.entities.curation.notes.error.restore = non è stato possibile ripristinare la nota. riprova.

journal.window.entities.curation.lifecycle.heading = nascondi o elimina

journal.window.entities.curation.lifecycle.hide.title = nascondi dal tuo diario

journal.window.entities.curation.lifecycle.hide.desc = esclude { $entity_name } da tutte le faccette e dagli indizi. le note salvate su { $entity_name } e i rilevamenti del nome nelle faccette non sono più disponibili nella ricerca né agli agenti connessi, e il tuo diario non riproporrà il nome né lo mostrerà in quelle faccette. puoi mostrare di nuovo { $entity_name } in qualsiasi momento, tra le entità nascoste.

journal.window.entities.curation.lifecycle.hide.button = nascondi

journal.window.entities.curation.lifecycle.hidden.banner = { $entity_name } non è visibile. le note salvate su { $entity_name } e i rilevamenti del nome nelle faccette restano fuori dalla ricerca, dagli indizi e dagli agenti connessi finché non mostri di nuovo { $entity_name }.

journal.window.entities.curation.lifecycle.unhide.button = mostra di nuovo

journal.window.entities.curation.lifecycle.delete.title = elimina nel cestino

journal.window.entities.curation.lifecycle.delete.desc = sposta nel cestino { $entity_name } e le eventuali note salvate; da lì puoi recuperare tutto finché non viene cancellato. se il nome ricompare nei prossimi giorni, il tuo diario può rilevarlo di nuovo. per evitarlo, usa invece "nascondi".

journal.window.entities.curation.lifecycle.delete.button = elimina

journal.window.entities.curation.lifecycle.delete.hide.instead = nascondi invece

journal.window.facets.experiences.receipt.photos.omitted = { $count ->
    [one] condivisa con { $name } senza una delle foto che hai scelto.
    [many] condivisa con { $name } senza { $count } delle foto che hai scelto.
   *[other] condivisa con { $name } senza { $count } delle foto che hai scelto.
    }

journal.window.facets.experiences.error.invalid.experience.time.range = intervallo di tempo dell'esperienza non valido.

journal.window.facets.experiences.error.invalid.experience.time = orario dell'esperienza non valido.

journal.window.facets.experiences.error.another.sharing.change.still.progress = è ancora in corso un'altra modifica alla condivisione.

journal.window.facets.experiences.error.choose.group.name.characters.or.fewer = scegli un nome di gruppo lungo al massimo 120 caratteri.

journal.window.facets.experiences.error.choose.between.one.people = scegli da una a 100 persone.

journal.window.facets.experiences.error.choose.one.person.or.give.group.name = scegli una persona o dai un nome al gruppo.

journal.window.facets.experiences.error.choose.someone.other.than.own.account = scegli una persona diversa dal tuo account.

journal.window.facets.experiences.error.choose.someone.remove = scegli chi rimuovere.

journal.window.facets.experiences.error.only.person.started.group.change.members = solo chi ha creato il gruppo può cambiare i membri.

journal.window.facets.experiences.error.space.exists.confirm.group.name = lo spazio esiste. il diario non ha potuto confermare il nome del gruppo. riprova con lo stesso nome e le stesse persone per completare la configurazione del gruppo.

journal.window.facets.experiences.error.space.exists.confirm.access = lo spazio esiste. il diario non ha potuto confermare chi ha accesso. riprova con le stesse persone per completare il collegamento.

journal.window.facets.experiences.error.space.host.different.access.settings = lo spazio sul tuo host ha impostazioni di accesso diverse.

journal.window.facets.experiences.error.access.removed.confirm.shared.memories.came.out.group = l'accesso è stato rimosso. il diario non ha potuto confermare che i ricordi condivisi da questa persona siano stati rimossi dal gruppo. scegli di nuovo "rimuovi" per finire.

journal.window.facets.experiences.error.account.cant.make.change.space = questo account non può apportare quella modifica allo spazio.

journal.window.facets.experiences.error.confirm.shared.memories.were.removed.link.still.here = il diario non ha potuto confermare che i ricordi condivisi siano stati rimossi. il collegamento è ancora qui.

journal.window.facets.experiences.error.confirm.change.account.host = il diario non ha potuto confermare la modifica presso l'host del tuo account.

journal.window.facets.experiences.error.confirm.space.created.try.again.finish.linking = il diario non ha potuto confermare che lo spazio sia stato creato. riprova per completare il collegamento.

journal.window.facets.experiences.error.confirm.access.space = il diario non ha potuto confermare chi ha accesso a questo spazio.

journal.window.facets.experiences.error.find.account = il diario non ha trovato quell'account.

journal.window.facets.experiences.error.find.group.member = il diario non ha trovato quel membro del gruppo.

journal.window.facets.experiences.error.find.link = il diario non ha trovato quel collegamento.

journal.window.facets.experiences.error.open.connection = il diario non ha potuto aprire la connessione.

journal.window.facets.experiences.error.open.sharing.settings = il diario non ha potuto aprire le impostazioni di condivisione.

journal.window.facets.experiences.error.read.or.save.sharing.settings = il diario non ha potuto leggere o salvare le impostazioni di condivisione.

journal.window.facets.experiences.error.verify.account = il diario non ha potuto verificare quell'account.

journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again = un elemento di questa esperienza è cambiato. riapri il foglio di condivisione.

journal.window.facets.experiences.error.choose.much.experience.share = scegli quanta parte dell'esperienza condividere.

journal.window.facets.experiences.error.sign.atmosphere.account.you.used.link.so.finish.removing.shared.copy = accedi all'account Atmosphere che hai usato per questo collegamento, così il diario può finire di rimuovere la copia condivisa.

journal.window.facets.experiences.error.sign.account.you.used.link = accedi all'account che hai usato per questo collegamento.

journal.window.facets.experiences.error.experience.changed.being.shared = l'esperienza è cambiata durante la condivisione.

journal.window.facets.experiences.error.experience.no.visible.activities.share = questa esperienza non ha attività visibili da condividere.

journal.window.facets.experiences.error.link.sharing.access = questo collegamento non dà accesso alla condivisione.

journal.window.facets.experiences.error.check.experience.being.updated = il diario non ha potuto controllare se l'esperienza è in aggiornamento.

journal.window.facets.experiences.error.find.experience = il diario non ha trovato quell'esperienza.

journal.window.facets.experiences.error.read.experience = il diario non ha potuto leggere quell'esperienza.

journal.window.facets.experiences.error.read.share.date = il diario non ha potuto leggere la data della condivisione.

journal.window.facets.experiences.error.read.share.settings = il diario non ha potuto leggere le impostazioni della condivisione.

journal.window.facets.experiences.error.will.retry.confirm.shared.copy.removed = il diario non ha potuto confermare la rimozione. riproverà.

journal.window.facets.experiences.error.received.photo.match.shared.memory = una foto ricevuta non corrispondeva al ricordo condiviso.

journal.window.facets.experiences.error.invite.valid.space.address = questo invito non ha un indirizzo dello spazio valido.

journal.window.facets.experiences.error.invite.name.shared.memory.space = questo invito non indica uno spazio di memoria condivisa.

journal.window.facets.experiences.error.space.publish.access.settings = questo spazio non pubblica le impostazioni di accesso.

journal.window.facets.experiences.error.account.member.space = il tuo account non fa parte di questo spazio.

journal.window.facets.experiences.error.read.received.memories = il diario non ha potuto leggere i ricordi ricevuti.

journal.window.facets.experiences.error.remove.received.copy = il diario non ha potuto rimuovere la copia ricevuta.

journal.window.facets.experiences.error.save.received.memory = il diario non ha potuto salvare un ricordo ricevuto.

journal.window.facets.experiences.error.save.received.photo = il diario non ha potuto salvare una foto ricevuta.

journal.window.facets.experiences.error.verify.member.space = il diario non ha potuto verificare un membro di questo spazio.

journal.window.facets.experiences.error.verify.person.started.space = il diario non ha potuto verificare chi ha creato questo spazio.

journal.window.facets.experiences.error.verify.senders.account.name = il diario non ha potuto verificare il nome dell'account del mittente.

journal.window.facets.experiences.error.verify.read.space = il diario non ha potuto verificare chi può leggere questo spazio.

journal.window.facets.experiences.error.verify.shared.memory = il diario non ha potuto verificare chi ha condiviso questo ricordo.

journal.window.facets.experiences.error.account.host.returned.different.photo = il diario non ha potuto verificare la foto presso l'host del tuo account Atmosphere.

journal.window.facets.experiences.error.confirm.photo.reached.account.host = il diario non ha potuto confermare che la foto sia arrivata all'host del tuo account.

journal.window.facets.experiences.error.prepare.photo.sharing = il diario non ha potuto preparare questa foto per la condivisione.

journal.window.facets.experiences.error.read.selected.photo = il diario non ha potuto leggere la foto selezionata.

journal.window.facets.experiences.error.sign.atmosphere.account.make.change = accedi al tuo account Atmosphere per apportare questa modifica.

journal.window.facets.experiences.error.finish.signing.out = il diario non ha potuto completare la disconnessione.

journal.window.facets.experiences.error.forget.sign = il diario non ha potuto dimenticare il tuo accesso.

journal.window.facets.experiences.error.open.sign.callback = non è stato possibile avviare l'accesso. riprova ad accedere.

journal.window.facets.experiences.error.read.sign = il diario non ha potuto leggere il tuo accesso.

journal.window.facets.experiences.error.renew.sign.account.host = il diario non ha potuto rinnovare l'accesso presso l'host del tuo account.

journal.window.facets.experiences.error.start.sign.account.host = il diario non ha potuto avviare l'accesso con l'host di quell'account.

journal.window.facets.experiences.error.start.sign = il diario non ha potuto avviare l'accesso.

journal.window.facets.experiences.error.page.shared.memories.no.longer.available = questa pagina di ricordi condivisi non è più disponibile.

journal.window.facets.experiences.error.photo.available = questa foto non è disponibile nel diario.

journal.window.facets.experiences.error.find.shared.memory = il diario non ha trovato quel ricordo condiviso.

journal.window.facets.experiences.error.finish.request = il diario non ha potuto completare la richiesta.

journal.window.facets.experiences.join.action = entra

journal.window.facets.experiences.join.body = vedrai ciò che { $name } condivide nella scheda condivise con te. entrando non condividi nessuna delle tue esperienze.

journal.window.facets.experiences.join.body.someone = vedrai ciò che questa persona condivide nella scheda condivise con te. entrando non condividi nessuna delle tue esperienze.

journal.window.facets.experiences.join.done = ora fai parte dello spazio. ciò che { $name } condivide compare nella scheda condivise con te.

journal.window.facets.experiences.join.from = questo invito arriva da { $account }.

journal.window.facets.experiences.join.later = non ora

journal.window.facets.experiences.join.open = apri la scheda condivise con te

journal.window.facets.experiences.join.paste.help = incolla ciò che ti hanno inviato: un link di invito che inizia con { $invite_prefix }, l'indirizzo di uno spazio che inizia con { $space_prefix } o l'handle o il DID di un gruppo.

journal.window.facets.experiences.join.paste.invalid = non è un link di invito, né l'indirizzo di uno spazio, né l'handle o il DID di un gruppo. controlla ciò che ti hanno inviato.

journal.window.facets.experiences.join.paste.label = link di invito, indirizzo dello spazio o handle del gruppo

journal.window.facets.experiences.join.paste.open = apri l'invito

journal.window.facets.experiences.join.shareback = qui puoi anche condividere le tue esperienze con { $name }, quando vuoi.

journal.window.facets.experiences.join.signin = per entrare, accedi prima al tuo account Atmosphere.

journal.window.facets.experiences.join.title = { $name } vuole condividere esperienze con te

journal.window.facets.experiences.join.title.someone = qualcuno vuole condividere esperienze con te

journal.window.facets.experiences.join.who = in questo spazio

journal.window.facets.experiences.people.join.invite = entra con un invito

journal.window.facets.experiences.signin.failed = l'accesso non è stato completato. riprova o controlla il tuo handle o host.

journal.window.facets.experiences.signin.open = riapri la pagina di accesso

journal.window.facets.experiences.signin.paste.body = se il browser è su un altro computer, copia l'indirizzo che compare dopo l'accesso, anche se la pagina non si carica, e incollalo qui.

journal.window.facets.experiences.signin.paste.label = l'indirizzo a cui si torna dopo l'accesso

journal.window.facets.experiences.signin.paste.more = il browser è su un altro computer?

journal.window.facets.experiences.signin.paste.submit = completa l'accesso

journal.window.facets.experiences.signin.waiting = completa l'accesso nella pagina che si è aperta. questa schermata prosegue da sola quando hai finito.

journal.window.facets.experiences.signin.where.help = facoltativo. lascia il campo vuoto per accedere su { $default_host } oppure inserisci il tuo handle o l'indirizzo del tuo server personale.

journal.window.facets.experiences.signin.where.label = il tuo handle o server

journal.window.facets.experiences.review.activities = { $quantity ->
    [one] 1 attività
    [many] { $count } di attività
   *[other] { $count } attività
    }

journal.window.facets.experiences.shared.action.review = rivedi

journal.window.facets.experiences.shared.state.review = in attesa della tua revisione

journal.window.facets.experiences.shared.state.review.body = una parte di questa esperienza è in attesa: { $parts }. nulla di quella parte va a { $name } finché non la rivedi.

journal.window.facets.experiences.sheet.review.heading = in attesa della tua revisione

journal.window.facets.experiences.sheet.review.help = scegli cosa condividere con { $name }. ciò che lasci deselezionato resta fuori.

journal.window.facets.experiences.create.fold.summary = { $quantity ->
    [one] { $count } attività da { $source }, dalle { $start } alle { $end }
    [many] { $count } di attività da { $source }, dalle { $start } alle { $end }
   *[other] { $count } attività da { $source }, dalle { $start } alle { $end }
}

journal.window.facets.experiences.error.group.choose.space = questo gruppo elenca più spazi di ricordi condivisi. usa il link dello spazio desiderato.

journal.window.facets.experiences.error.group.no.listing = questo gruppo non ha ancora elencato uno spazio di ricordi condivisi.

journal.window.facets.experiences.error.group.sign.in = accedi di nuovo ad Atmosphere così il tuo diario potrà controllare chi può leggere i ricordi di questo gruppo.

journal.window.entities.detail.tabs.label = sezioni dell'entità

journal.window.entities.detail.tab.voice = voce

journal.window.entities.detail.tab.manage = gestisci

journal.window.entities.detail.hero.clue.badge = indizio di faccetta

journal.window.entities.detail.hero.hidden.title = l'entità { $entity_name } è nascosta

journal.window.entities.detail.hero.hidden.body = le note salvate e i rilevamenti del nome nelle faccette restano fuori dalla ricerca e gli agenti connessi non possono accedervi. mostrare di nuovo l'entità li riporta indietro.

journal.window.entities.detail.hero.id.title = questo nome sembra un ID

journal.window.entities.detail.hero.id.body = qui non ci sono ancora note. nascondi il nome, oppure

journal.window.entities.detail.hero.duplicate.title = possibile duplicato: { $other_name }

journal.window.entities.detail.hero.duplicate.review = rivedi unione

journal.window.entities.detail.loading.named = caricamento di { $entity_name }…

journal.window.entities.detail.moments.hidden.notice = le note sono nascoste finché l'entità { $entity_name } rimane nascosta. mostrala di nuovo sopra per recuperarle.

journal.window.entities.connections.direct.heading = prova diretta ({ $count })

journal.window.entities.connections.calendar.heading = solo dal tuo calendario ({ $count })

journal.window.entities.connections.events.disclosure = { $events_quantity ->
    [one] { $events } solo da eventi condivisi
    [many] { $events } solo da eventi condivisi
   *[other] { $events } solo da eventi condivisi
}

journal.window.entities.voice.subtitle = l'audio si carica quando riproduci un campione. rimuovi qualsiasi campione che non sia di { $name }.

journal.window.entities.voice.subtitle.unnamed = l'audio si carica quando riproduci un campione. rimuovi qualsiasi campione che non dovrebbe essere qui.

journal.window.entities.voice.play = riproduci campione

journal.window.entities.voice.stop = ferma campione

journal.window.entities.voice.playing = riproduzione campione…

journal.window.entities.voice.recording.removed = registrazione rimossa dal tuo diario

journal.window.entities.voice.audio.unavailable = campione audio non disponibile

journal.window.entities.voice.removed.done = campione di voce rimosso.

journal.window.entities.curation.notes.edit.helper.multi = aggiorna questa nota in { $facets }. gli aggiornamenti giornalieri non sovrascrivono una nota che hai modificato e rileggere i giorni meno recenti non ripristina il testo precedente.

journal.window.entities.curation.notes.hide.toast.multi = nota nascosta in { $facets }.

journal.window.entities.curation.notes.keep.effect = tiene questa nota in { $keep_facet } e la nasconde da { $other_facets }.

journal.window.entities.curation.notes.keep.heading = tieni questa nota in una sola faccetta

journal.window.entities.curation.notes.keep.submit = tieni in { $keep_facet }

journal.window.entities.curation.notes.keep.toast = tenuta in { $keep_facet }; nascosta in { $other_facets }.

journal.window.entities.curation.notes.menu.keep = tieni in una sola faccetta…

journal.window.facets.activities.media.action.move = sposta in…

journal.window.facets.activities.media.action.move.label.photo = sposta in un'altra attività: foto, { $time }

journal.window.facets.activities.media.action.move.label.screenshot = sposta in un'altra attività: screenshot, { $time }

journal.window.facets.activities.media.action.remove = rimuovi

journal.window.facets.activities.media.action.remove.label.photo = rimuovi la foto, { $time }, da questa attività

journal.window.facets.activities.media.action.remove.label.screenshot = rimuovi lo screenshot, { $time }, da questa attività

journal.window.facets.activities.media.action.restore = ripristina

journal.window.facets.activities.media.action.restore.label.photo = ripristina la foto, { $time }, in questa attività

journal.window.facets.activities.media.action.restore.label.screenshot = ripristina lo screenshot, { $time }, in questa attività

journal.window.facets.activities.media.action.undo = annulla

journal.window.facets.activities.media.heading = immagini

journal.window.facets.activities.media.kind.photo = foto

journal.window.facets.activities.media.kind.screenshot = screenshot

journal.window.facets.activities.media.load.failed = non è stato possibile caricare l'immagine

journal.window.facets.activities.media.move.cancel = lascia qui

journal.window.facets.activities.media.move.current = attuale

journal.window.facets.activities.media.move.empty = non ci sono altre attività vicine nel tempo in cui spostare questa immagine.

journal.window.facets.activities.media.move.error = non è stato possibile spostare quell'immagine. riprova.

journal.window.facets.activities.media.move.filter.empty = nessuna attività corrisponde a questa ricerca.

journal.window.facets.activities.media.move.filter.label = filtra le attività

journal.window.facets.activities.media.move.filter.placeholder = cerca per titolo, faccetta o orario

journal.window.facets.activities.media.move.group.nearby = vicine nel tempo

journal.window.facets.activities.media.move.group.other = altre attività

journal.window.facets.activities.media.move.heading.photo = sposta la foto ({ $time }) in un'altra attività

journal.window.facets.activities.media.move.heading.screenshot = sposta lo screenshot ({ $time }) in un'altra attività

journal.window.facets.activities.media.move.receipt = immagine spostata in "{ $activity_title }".

journal.window.facets.activities.media.open.image = mostra a dimensioni reali

journal.window.facets.activities.media.open.label.photo = apri la foto, { $time }

journal.window.facets.activities.media.open.label.photo.described = apri la foto, { $time }: { $description }

journal.window.facets.activities.media.open.label.screenshot = apri lo screenshot, { $time }

journal.window.facets.activities.media.open.label.screenshot.described = apri lo screenshot, { $time }: { $description }

journal.window.facets.activities.media.relation.earlier = precedente

journal.window.facets.activities.media.relation.justafter = poco dopo

journal.window.facets.activities.media.relation.justbefore = poco prima

journal.window.facets.activities.media.relation.nearby = intorno a quell'ora

journal.window.facets.activities.media.relation.ownerpinned = immagine aggiunta da te

journal.window.facets.activities.media.remove.error = non è stato possibile rimuovere quell'immagine. riprova.

journal.window.facets.activities.media.remove.receipt.photo = rimossa da questa attività. la foto resta nel tuo diario.

journal.window.facets.activities.media.remove.receipt.screenshot = rimosso da questa attività. lo screenshot resta nel tuo diario.

journal.window.facets.activities.media.removed.moved.to = immagine spostata in "{ $activity_title }"

journal.window.facets.activities.media.removed.note = le immagini rimosse restano nel tuo diario e non verranno più collegate qui a meno che tu non le ripristini.

journal.window.facets.activities.media.removed.summary = { $quantity ->
    [one] 1 rimossa
    [many] { $count } rimosse
   *[other] { $count } rimosse
    }

journal.window.facets.activities.media.restore.error = non è stato possibile ripristinare quell'immagine. riprova.

journal.window.facets.activities.media.restore.receipt = immagine ripristinata in questa attività.

journal.window.facets.activities.media.show.all = { $quantity ->
    [one] mostra { $count } immagine
    [many] mostra tutte le immagini ({ $count })
   *[other] mostra tutte le { $count } immagini
    }

journal.window.facets.activities.media.show.fewer = mostra meno

journal.window.facets.activities.media.time.unknown = senza data

journal.window.facets.activities.media.viewer.label.photo = visualizzatore di foto

journal.window.facets.activities.media.viewer.label.screenshot = visualizzatore di screenshot

journal.window.entities.merge.keep.progress = { $total_quantity ->
        [one] mantengo separata { $total } coppia…
        [many] mantengo separate { $total } di coppie…
       *[other] mantengo separate { $total } coppie…
    }
journal.window.entities.observation.none.with.entity.shared = qui non ci sono ancora note su { $entity_name }. i collegamenti qui sopra derivano da eventi condivisi.
journal.window.facets.curation.ambiguity.resolved.partial = { $resolved_quantity ->
    [one] hai salvato 1 scelta come { $candidate_name }; { $remaining_quantity ->
        [one] ne resta 1 in questo gruppo.
        [many] ne restano { $remaining } in questo gruppo.
       *[other] ne restano { $remaining } in questo gruppo.
    }
    [many] hai salvato { $resolved } di scelte come { $candidate_name }; { $remaining_quantity ->
        [one] ne resta 1 in questo gruppo.
        [many] ne restano { $remaining } in questo gruppo.
       *[other] ne restano { $remaining } in questo gruppo.
    }
   *[other] hai salvato { $resolved } scelte come { $candidate_name }; { $remaining_quantity ->
        [one] ne resta 1 in questo gruppo.
        [many] ne restano { $remaining } in questo gruppo.
       *[other] ne restano { $remaining } in questo gruppo.
    }
}
journal.window.facets.curation.ambiguity.resolved.receipt = { $resolved_quantity ->
    [one] hai salvato 1 scelta come { $candidate_name }.
    [many] hai salvato { $resolved } di scelte come { $candidate_name }.
   *[other] hai salvato { $resolved } scelte come { $candidate_name }.
}
journal.window.facets.curation.set.aside.subtitle = gestiti o messi da parte automaticamente. qui niente attende una risposta.

journal.window.entities.connections.showing.count = { $shown_quantity ->
    [one] visualizzazione di { $shown } su { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    [many] visualizzazione di { $shown } su { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
   *[other] visualizzazione di { $shown } su { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
}
journal.window.entities.list.select.page.count = { $total_quantity ->
    [one] seleziona { $total } in questa pagina
    [many] seleziona { $total } in questa pagina
   *[other] seleziona { $total } in questa pagina
}
journal.window.facets.experiences.people.signin.required = accedi con Atmosphere sopra per collegare qualcuno o creare un gruppo.

journal.window.entities.linkedin.connected = collegamento su LinkedIn in data { $day }

journal.window.entities.linkedin.failed = non è stato possibile modificarlo. riprova.

journal.window.entities.linkedin.heading = dalla tua importazione di LinkedIn

journal.window.entities.linkedin.listed.both = LinkedIn indicava { $title } presso { $company } in data { $day }

journal.window.entities.linkedin.listed.one = LinkedIn indicava { $value } in data { $day }

journal.window.entities.linkedin.not.them = non è questa persona

journal.window.entities.linkedin.open = apri il giorno del collegamento

journal.window.entities.linkedin.removed = hai detto che il collegamento LinkedIn con questo nome è un'altra persona.

journal.window.entities.linkedin.undo = annulla

journal.window.entities.detail.aliases.more = { $more_quantity ->
    [one] e { $more } altro
    [many] e altri { $more }
   *[other] e altri { $more }
    }

journal.window.entities.detail.aliases.show.fewer = mostra meno

journal.window.entities.merge.suggestion.facets = in { $facets }

journal.window.facets.activities.hide.failed = non è stato possibile nascondere questo elemento. è ancora visibile. riprova.

journal.window.facets.activities.title.show.all = mostra il titolo completo

journal.window.facets.activities.title.show.less = mostra meno

journal.window.facets.activities.unhide.failed = non è stato possibile mostrare di nuovo questo elemento. è ancora nascosto. riprova.

journal.window.facets.curation.pair.more = altre registrazioni e dettagli

journal.window.facets.experiences.empty.day.today = eventuali episodi rilevanti di oggi compaiono a fine giornata, oppure puoi avviarne uno tu.

journal.window.facets.experiences.empty.day.today.heading = ancora nessuna esperienza di oggi

journal.window.map.disclosure.label.how.nights.are.counted = come vengono contate le notti

journal.window.map.place.recorded.range = da { $first } a { $last }

journal.window.map.place.recorded.range.today = da { $first } a oggi

journal.window.map.visible.text.a.night.counts = una notte conta quando una visita o una permanenza in un luogo copre almeno due ore tra le { $from } e le { $to }.

journal.window.map.visible.text.one.stop.one.row = quando più di un tuo dispositivo si trovava nello stesso luogo durante una sosta, risulta una sola riga. le letture effettuate lì in quel momento vengono conteggiate insieme.

journal.window.entities.delete.erases.when = { $when ->
        [today] viene cancellata oggi, a meno che non venga recuperata.
        [tomorrow] viene cancellata domani, a meno che non venga recuperata.
        *[date] viene cancellata { $erase_day }, a meno che non venga recuperata.
    }

journal.window.entities.delete.they.erase.when = { $when ->
    [today] vengono cancellate oggi, a meno che tu non le recuperi.
    [tomorrow] vengono cancellate domani, a meno che tu non le recuperi.
   *[date] vengono cancellate { $erase_day }, a meno che tu non le recuperi.
    }

journal.window.entities.faces.self.chosen.alt = la tua foto del profilo

journal.window.entities.faces.self.confirmed.lede = hai scelto questa come foto del profilo.

journal.window.entities.faces.self.dismissed.lede = hai scelto di non avere una foto del profilo. se emergono altre foto del profilo che potrebbero ritrarti, potrebbero apparire qui.

journal.window.entities.faces.self.done.chosen = la tua foto del profilo è salvata.

journal.window.entities.faces.self.done.dismissed = nessuna foto del profilo salvata per te.

journal.window.entities.faces.self.done.rejected = ok, quella foto non sei tu.

journal.window.entities.faces.self.facet.hint = scegli la tua foto del profilo

journal.window.entities.faces.self.meeting.alt = una foto del profilo che potrebbe ritrarti, da una riunione ({ $day })

journal.window.entities.faces.self.not.them = non sono io

journal.window.entities.faces.self.photo.alt = una foto del profilo che potrebbe ritrarti, da una foto ({ $day })

journal.window.entities.faces.self.possible.lede = queste foto del profilo dalle tue riunioni potrebbero ritrarti. nessuna viene usata finché non ne scegli una.

journal.window.entities.faces.self.possible.lede.photos = queste foto del profilo dalle tue riunioni o foto potrebbero ritrarti. nessuna viene usata finché non ne scegli una.

journal.window.entities.faces.self.possible.lede.photos.only = queste foto del profilo dalle tue foto potrebbero ritrarti. nessuna viene usata finché non ne scegli una.

journal.window.entities.faces.self.possible.title = scegli la tua foto del profilo

journal.window.entities.faces.self.source.anchored = accanto al tuo nome

journal.window.entities.faces.self.source.box = nel tuo riquadro video

journal.window.entities.faces.self.suggested.title = sei tu?

journal.window.facets.activities.place.device.then = { $device_name } in quel momento: { $place }

journal.window.facets.experiences.hide.activities.link = { $quantity ->
    [one] vedi l'attività
    [many] vedi le attività
   *[other] vedi le attività
    }

journal.window.facets.experiences.hide.activities.none = questa esperienza è nascosta.

journal.window.facets.experiences.hide.activities.shown = { $quantity ->
    [one] questa esperienza è nascosta. 1 attività al suo interno compare ancora nella ricerca e per gli agenti connessi. puoi nascondere anche quella.
    [many] questa esperienza è nascosta. { $count } di attività al suo interno compaiono ancora nella ricerca e per gli agenti connessi. puoi nascondere anche quelle.
   *[other] questa esperienza è nascosta. { $count } attività al suo interno compaiono ancora nella ricerca e per gli agenti connessi. puoi nascondere anche quelle.
    }

journal.window.facets.experiences.people.row.counts.both = { $sent_quantity ->
    [one] { $sent } condivisa · { $got_quantity ->
        [one] { $got } ricevuta
        [many] { $got } ricevute
       *[other] { $got } ricevute
    }
    [many] { $sent } condivise · { $got_quantity ->
        [one] { $got } ricevuta
        [many] { $got } ricevute
       *[other] { $got } ricevute
    }
   *[other] { $sent } condivise · { $got_quantity ->
        [one] { $got } ricevuta
        [many] { $got } ricevute
       *[other] { $got } ricevute
    }
    }

journal.window.facets.experiences.people.row.counts.members = { $people_quantity ->
    [one] { $people } persona · { $sent_quantity ->
        [one] { $sent } condivisa
        [many] { $sent } condivise
       *[other] { $sent } condivise
    }
    [many] { $people } di persone · { $sent_quantity ->
        [one] { $sent } condivisa
        [many] { $sent } condivise
       *[other] { $sent } condivise
    }
   *[other] { $people } persone · { $sent_quantity ->
        [one] { $sent } condivisa
        [many] { $sent } condivise
       *[other] { $sent } condivise
    }
    }

journal.window.facets.experiences.story.none = non c'è nessun racconto qui.

journal.window.facets.experiences.story.waiting = il tuo diario non ha ancora scritto questo racconto.

journal.window.map.month.choice.trip.dates = nel viaggio ({ $date })

journal.window.map.month.live.zoomed.in = zoom aumentato

journal.window.map.month.live.zoomed.out = zoom ridotto

journal.window.map.time.since.day = dal giorno { $start }

journal.window.map.time.until.day = fino al giorno { $end }

journal.window.facets.curation.ambiguity.apply = salva

journal.window.facets.curation.ambiguity.no = no

journal.window.facets.curation.ambiguity.origins = dove sono comparsi

journal.window.facets.curation.ambiguity.origins.one = dove è comparso questo nome

journal.window.facets.curation.ambiguity.same = "{ $ambiguous_name }" e { $candidate_name } sono la stessa cosa?

journal.window.facets.curation.ambiguity.same.person = "{ $ambiguous_name }" è la stessa persona di { $candidate_name }?

journal.window.facets.curation.ambiguity.unticked = se ne spunti alcuni, gli altri restano qui per dopo.

journal.window.facets.curation.ambiguity.which.names = quali di questi nomi sono { $candidate_name }?

journal.window.facets.curation.ambiguity.which.ticked = quale corrisponde ai nomi che spunti?

journal.window.facets.curation.ambiguity.yes = sì

journal.window.facets.curation.review.lead = i suggerimenti più forti del tuo diario vengono per primi. il resto può aspettare e non si rompe niente se non rispondi mai.

journal.window.facets.activities.media.fit = adatta alla finestra
journal.window.facets.curation.answered.choice = hai scelto: { $choice }
journal.window.facets.curation.answered.merged = uniti in { $name }.
journal.window.map.count.photo = { $quantity ->
    [one] { $count } foto
    [many] { $count } di foto
   *[other] { $count } foto
}
journal.window.map.count.photo.over = { $quantity ->
    [one] { $count } foto nell'arco di { $duration }
    [many] { $count } di foto nell'arco di { $duration }
   *[other] { $count } foto nell'arco di { $duration }
}

journal.window.entities.connections.you.entries = { $entries_quantity ->
        [one] 1 elemento · più recente: { $day }
        [many] { $entries } di elementi · più recente: { $day }
        *[other] { $entries } elementi · più recente: { $day }
    }

journal.window.facets.curation.ambiguity.waiting = { $waiting_quantity ->
        [one] questi nomi sono le corrispondenze più vicine. ne segue ancora 1.
        [many] questi nomi sono le corrispondenze più vicine. ne seguono altri { $waiting }.
        *[other] questi nomi sono le corrispondenze più vicine. ne seguono altri { $waiting }.
    }

journal.window.facets.experiences.edit.save.changed = questa esperienza è cambiata mentre la stavi modificando, quindi le tue modifiche non sono state salvate. ciò che hai scritto è ancora qui. copia tutto ciò che vuoi conservare, poi annulla e modifica di nuovo.

journal.window.facets.experiences.review.headings = { $quantity ->
        [one] 1 titolo di attività
        [many] { $count } di titoli di attività
        *[other] { $count } titoli di attività
    }

journal.window.facets.experiences.review.summary = il riepilogo

journal.window.facets.experiences.review.title = il titolo

journal.window.facets.experiences.shared.state.review.sent = una versione precedente del tuo diario potrebbe aver già inviato parte di questi contenuti a { $name }.

journal.window.facets.experiences.sheet.named.fix.photo = per escludere il nome dalla descrizione di una foto, lascia fuori quella foto.

journal.window.facets.experiences.sheet.photo.text = ogni foto viene inviata con la descrizione accanto. se in seguito il tuo diario cambia una descrizione, la foto viene inviata senza quella descrizione finché non salvi di nuovo qui.

journal.window.facets.experiences.sheet.review.headings = il titolo di un'attività viene inviato a { $name } quando salvi. per cambiarlo prima, modifica il titolo dell'attività. per non inviarlo, lascia fuori l'attività.

journal.window.facets.experiences.sheet.review.words = queste parole vengono inviate a { $name } quando salvi. per cambiarle prima, modifica l'esperienza.

journal.window.facets.experiences.where.photo = la descrizione di una foto

journal.window.entities.folder.filter = filtro: { $folder }

journal.window.entities.folder.filter.count = filtro: { $folder } ({ $count })

journal.window.facets.activities.journal.now = il diario ora dice: { $text }

journal.window.facets.activities.left.words = ciò che hai scritto

journal.window.facets.activities.linked.day = vedi il giorno

journal.window.facets.activities.linked.missing = non è stato possibile trovare questa attività in questo giorno. potrebbe essere cambiata.

journal.window.facets.activities.linked.reason.facet = è in { $facet }, non nella faccetta che stai guardando

journal.window.facets.activities.linked.reason.muted = è in { $facet }, una faccetta che hai silenziato

journal.window.facets.activities.look.empty = non c'è altro scritto su questa attività.

journal.window.facets.curation.gone = questo ha già avuto risposta, oppure non è più tra i suggerimenti.

journal.window.facets.curation.gone.typed = ciò che avevi scritto qui: { $text }

journal.window.facets.curation.look.person = su { $person_name }

journal.window.facets.experiences.error.share.changed.review = questa condivisione è cambiata. apri di nuovo il foglio di condivisione per rivederla.

journal.window.facets.experiences.error.share.updated.page = il tuo diario è stato aggiornato. ricarica la pagina e scegli ciò che vuoi condividere.

journal.window.facets.experiences.shared.state.review.body.more = una parte di questa esperienza è in attesa: { $parts }. non va più nulla di questa parte a { $name } finché non la rivedi.

journal.window.facets.experiences.shared.state.review.deleted = una parte di questa esperienza potrebbe provenire da qualcosa che è stato eliminato: { $parts }. ora il tuo diario esclude quella parte da ciò che riceve { $name }, finché non riscrive l'esperienza senza ciò che è stato eliminato o finché non rivedi questo.

journal.window.facets.experiences.shared.state.review.deleted.unsent = una parte di questa esperienza potrebbe provenire da qualcosa che è stato eliminato: { $parts }. la copia che ha { $name } potrebbe includere ancora quella parte, finché il tuo diario non potrà inviare di nuovo.

journal.window.facets.experiences.sheet.changed.meanwhile = questa esperienza è cambiata mentre collegavi una persona. tutto ciò che è nuovo o riscritto parte deselezionato. il titolo e il riepilogo vengono inviati sempre, quindi rileggili.

journal.window.facets.experiences.sheet.deleted.heading = potrebbe provenire da ciò che è stato eliminato

journal.window.facets.experiences.sheet.deleted.title = il titolo va sempre a { $name } quando salvi. per trattenere questo, modifica prima il titolo dell'esperienza oppure chiudi senza salvare.

journal.window.facets.experiences.sheet.deleted.why = qualcosa da cui questa esperienza era stata creata è stato eliminato.

journal.window.facets.experiences.sheet.scope.deleted = il titolo potrebbe provenire da qualcosa che è stato eliminato.

journal.window.entities.field.label.label = etichetta

journal.window.entities.folder.labels.common = etichette comuni

journal.window.entities.folder.labels.show.all = mostra tutte e { $count }

journal.window.entities.folder.labels.show.fewer = mostra meno

journal.window.entities.response.label.too.long = limita l'etichetta a { $maximum } caratteri o meno.

journal.window.entities.visible.text.label.hint = una o due parole per indicare chi o cos'è, come amico, gatto o banca. se è vuota, il tuo diario può compilarla, anche con una parola che hai cancellato. il tuo diario non cambia mai quella che hai scritto tu.

journal.window.map.place.reload = ricarica questo luogo

journal.window.map.place.saved.unavailable = salvato. il tuo diario non ha potuto riaprire questo luogo.

journal.window.map.response.places.unavailable = il tuo diario non ha potuto leggere l'elenco dei tuoi luoghi, quindi la mappa non sa quali hai nascosto.

journal.window.entities.delete.rest.unanswered = il tuo diario non ha risposto sul resto, quindi alcune potrebbero essere anche nel cestino. ricarica per controllare.

journal.window.entities.delete.rest.unanswered.erase = il tuo diario non ha risposto sul resto, quindi alcune potrebbero anche essere state cancellate. ricarica per controllare.

journal.window.entities.merge.preview.direction.same.name = due entità chiamate { $target_name } diventano una sola

journal.window.entities.merge.preview.direction.same.name.linked = { $source_name } e { $target_name } diventano una sola. la seconda mantiene i propri dettagli.

journal.window.entities.response.candidate.facet.candidate.restore.accepted = hai già accettato questo suggerimento, quindi non può essere ripristinato.

journal.window.entities.response.candidate.facet.candidate.restore.failed = non è stato possibile ripristinare questo suggerimento. riprova.

journal.window.entities.response.detail.your.own.entity.is.a.person = sei tu, e la tua entità è sempre una persona.

journal.window.entities.response.merge.refusal.name.missing = non è stato trovato il nome { $name }. se intendi { $other }, usa l'id { $id }.

journal.window.entities.response.merge.refusal.no.type = una di queste non ha un tipo, quindi conta come persona. imposta prima il suo tipo.

journal.window.entities.response.name.shared = più di un'entità ha il nome { $name }. apri quella che intendi o usa il suo id: { $ids }

journal.window.entities.trust.merge.action.same.name = unisci in una sola

journal.window.entities.trust.merge.confirm.same.name = vuoi unire le due entità chiamate "{ $target_name }" in una sola? non si può annullare. quella che hai aperto mantiene i propri dettagli. i loro altri nomi, email, note, collegamenti alle faccette, campioni di voce e foto si uniscono.

journal.window.entities.trust.merge.confirm.same.name.picked = vuoi unire le due entità chiamate "{ $target_name }" in una sola? non si può annullare. quella che hai scelto mantiene i propri dettagli. i loro altri nomi, email, note, collegamenti alle faccette, campioni di voce e foto si uniscono.

journal.window.entities.trust.merge.preview.also.joins.same.name = le loro note, i collegamenti alle faccette, i campioni di voce e le foto si uniscono.

journal.window.entities.trust.merge.preview.photo.conflict.same.name = entrambe hanno una foto del profilo scelta, quindi resta quella dell'entità che hai aperto.

journal.window.entities.trust.merge.preview.photo.conflict.same.name.picked = entrambe hanno una foto del profilo scelta, quindi resta quella dell'entità che hai scelto.

journal.window.entities.trust.merge.swap.same.name = mantieni invece i dettagli di questa

journal.window.entities.trust.merge.swap.same.name.picked = mantieni invece i dettagli di quella che hai scelto

journal.window.facets.activities.unnamed.voices = { $count_quantity ->
        [one] { $count } voce senza nome
        [many] { $count } di voci senza nome
       *[other] { $count } voci senza nome
    }

journal.window.map.search.unmatched = il tuo diario non ha potuto far corrispondere quel risultato di ricerca a un unico punto sulla mappa. ecco l'intera giornata.
