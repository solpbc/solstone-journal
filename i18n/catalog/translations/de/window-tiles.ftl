journal.window.agents.name.tiles.run = Tiles (tiles.run)

journal.window.agents.pair.tiles.authenticate.disambiguated = mit installiertem solstone-Plugin hat Tiles (tiles.run) die Adresse schon. tippe im Chat von Tiles (tiles.run) { $command } { $copy_button }

journal.window.agents.pair.tiles.helper = lokaler KI-Assistent auf tiles.run, getrennt von den Kacheln in deinem Journal.

journal.window.agents.tiles.disabled = über diese Verbindung kann { $agent_name } weder Kacheldateien lesen noch Kacheln vorschlagen. frühere Vorschläge bleiben in der Ansicht "Kacheln".

journal.window.agents.tiles.enabled = bis du das ausschaltest, kann { $agent_name } die Dateien jeder Kachel lesen, aber nicht die Daten, die sie speichert. der Agent kann neue Kacheln, Änderungen an eigenen Kacheln und Kopien anderer Kacheln vorschlagen. nur du kannst Kacheln hinzufügen, aktualisieren oder öffnen.

journal.window.agents.tiles.heading = vorgeschlagene Kacheln

journal.window.agents.tiles.open.link = Kacheln öffnen

journal.window.agents.tiles.toggle.label = Kachelvorschläge erlauben

journal.window.agents.tiles.waiting.count = { $quantity ->
        [one] { $agent_name } hat 1 Kachel vorgeschlagen
       *[other] { $agent_name } hat { $count } Kacheln vorgeschlagen
    }

journal.window.more.tiles.state.counts = { $quantity ->
        [one] 1 Kachel
       *[other] { $count } Kacheln
    }

journal.window.more.tiles.state.empty = noch keine

journal.window.more.tiles.state.suggested = { $quantity ->
        [one] 1 wartet
       *[other] { $count } warten
    }

journal.window.more.tiles.state.updates = { $quantity ->
        [one] 1 Aktualisierung
       *[other] { $count } Aktualisierungen
    }

journal.window.tiles.action.add = Kachel hinzufügen

journal.window.tiles.action.cancel = abbrechen

journal.window.tiles.action.check.update = nach Aktualisierung suchen

journal.window.tiles.action.checking.update = wird geprüft…

journal.window.tiles.action.close = schließen

journal.window.tiles.action.copied = kopiert

journal.window.tiles.action.copy.prompt = Prompt kopieren

journal.window.tiles.action.more.aria = weitere Aktionen für { $name }

journal.window.tiles.action.open = öffnen

journal.window.tiles.action.pin = auf Start anheften

journal.window.tiles.action.pin.aria = { $name } auf Start in der solstone-App anheften

journal.window.tiles.action.pinned = auf Start angeheftet

journal.window.tiles.action.remove = entfernen

journal.window.tiles.action.retry = erneut versuchen

journal.window.tiles.action.unpin.aria = { $name } in der solstone-App von Start lösen

journal.window.tiles.action.update.file = aus Datei aktualisieren

journal.window.tiles.add.address.helper = füge eine vollständige öffentliche Kachel-Adresse wie at://handle/ing.dasl.masl/... ein. dein Journal ruft genau dieses Paket einmal ab.

journal.window.tiles.add.address.invalid = gib eine vollständige öffentliche Kachel-Adresse wie at://handle/ing.dasl.masl/... ein.

journal.window.tiles.add.address.label = öffentliche Kachel-Adresse

journal.window.tiles.add.address.placeholder = at://handle/ing.dasl.masl/...

journal.window.tiles.add.address.submit = abrufen und hinzufügen

journal.window.tiles.add.address.submitting = wird abgerufen…

journal.window.tiles.add.duplicate.jump = vorhandene Kachel anzeigen

journal.window.tiles.add.error.heading = diese Kachel konnte nicht hinzugefügt werden.

journal.window.tiles.add.file.button = .tile-Datei wählen

journal.window.tiles.add.file.drop = oder lege hier eine .tile-Datei ab.


journal.window.tiles.add.file.missing = wähle zuerst eine .tile-Datei.

journal.window.tiles.add.file.selected = ausgewählt: { $filename } ({ $size })

journal.window.tiles.add.file.submit = Kachel hinzufügen

journal.window.tiles.add.file.submitting = wird hinzugefügt…

journal.window.tiles.add.file.too.large = diese Datei liegt über dem Limit von 6 MB. wähle eine kleinere .tile-Datei.


journal.window.tiles.add.heading = Kachel hinzufügen

journal.window.tiles.add.intro = eine Kachel kann dein Journal lesen, aber nicht ändern, und läuft nur, wenn du sie in der solstone-App öffnest.

journal.window.tiles.add.pin.checkbox = auch auf Start in der solstone-App anheften

journal.window.tiles.add.receipt = { $name } hinzugefügt.

journal.window.tiles.add.receipt.pinned = { $name } hinzugefügt und auf Start in der solstone-App angeheftet.

journal.window.tiles.add.tab.address = öffentliche Adresse

journal.window.tiles.add.tab.file = .tile-Datei

journal.window.tiles.add.tabs.aria = wie du eine Kachel hinzufügst

journal.window.tiles.added.count = { $quantity ->
        [one] 1 Kachel
       *[other] { $count } Kacheln
    }

journal.window.tiles.added.heading = in deinem Journal

journal.window.tiles.detail.address = öffentliche Adresse: { $uri }

journal.window.tiles.detail.readonly = schreibgeschützt. in der solstone-App geöffnet, kann diese Kachel dein Journal lesen und ihm nichts hinzufügen, es nicht ändern und nichts löschen. sie behält einen kleinen Speicher für ihre eigenen Einstellungen.

journal.window.tiles.detail.version = Version { $cid }

journal.window.tiles.empty.body = bitte einen verbundenen Agenten, eine Ansicht für dein Journal zu bauen, füge eine .tile-Datei von deinem Gerät hinzu, oder füge eine öffentliche Kachel-Adresse ein.

journal.window.tiles.empty.heading = noch keine Kacheln

journal.window.tiles.heading = Kacheln

journal.window.tiles.lede = öffne eine Kachel aus deinem Journal, oder hefte sie auf Start in der solstone-App an.

journal.window.tiles.load.error.fallback = dein Journal konnte gerade nicht erreicht werden. versuch es gleich noch einmal.

journal.window.tiles.load.error.heading = deine Kacheln konnten nicht geladen werden

journal.window.tiles.loading = Kacheln werden geladen…

journal.window.tiles.origin.agent = von { $agent }

journal.window.tiles.origin.atproto.handle = von @{ $handle }

journal.window.tiles.origin.atproto.nohandle = eine öffentliche Kachel

journal.window.tiles.origin.file = aus einer Datei hinzugefügt

journal.window.tiles.origin.file.named = aus { $filename } hinzugefügt

journal.window.tiles.placeholder.browser.open.mac = in der solstone-App öffnen

journal.window.tiles.placeholder.offline.body = dein Journal ist gerade nicht erreichbar. verbinde dich erneut, um diese Kachel zu öffnen.

journal.window.tiles.placeholder.remove = Kachel entfernen

journal.window.tiles.placeholder.unavailable.body = die solstone-App konnte die Kachelansicht gerade nicht öffnen. versuch es noch einmal, oder verwalte diese Kachel weiter hier.

journal.window.tiles.placeholder.unavailable.heading = { $name } konnte gerade nicht geöffnet werden.

journal.window.tiles.placeholder.unsupported.body = dieses Gerät oder diese App-Version hat die abgeschottete Kachelansicht noch nicht. { $name } kannst du hier weiter anheften, aktualisieren oder entfernen.

journal.window.tiles.placeholder.unsupported.heading = dieses Gerät oder diese App-Version kann Kacheln noch nicht öffnen.

journal.window.tiles.readonly.banner = dieses Journal ist gerade schreibgeschützt. du kannst deine Kachelliste ansehen. öffnen, hinzufügen, anheften, aktualisieren und entfernen sind aus.

journal.window.tiles.receipt.opened = { $name } in der solstone-App geöffnet.

journal.window.tiles.receipt.pinned = { $name } auf Start in der solstone-App angeheftet.

journal.window.tiles.receipt.unpinned = { $name } von Start gelöst.

journal.window.tiles.receipt.up.to.date = { $name } ist schon auf dem neuesten Stand.

journal.window.tiles.receipt.update.found = neuere Version von { $name } gefunden. noch hat sich nichts geändert.

journal.window.tiles.remove.body = deine Erinnerungen bleiben unberührt. wenn du { $name } entfernst, verschwindet sie von Start in der solstone-App, und ihre gespeicherten Einstellungen werden gelöscht.

journal.window.tiles.remove.confirm = Kachel entfernen

journal.window.tiles.remove.heading = diese Kachel entfernen?

journal.window.tiles.remove.keep = Kachel behalten

journal.window.tiles.remove.receipt = { $name } entfernt. deine Erinnerungen sind unberührt geblieben.

journal.window.tiles.standard.note = Kacheln bauen auf Web Tiles auf, einem offenen Standard.

journal.window.tiles.starter.heading = frag deinen Agenten nach einer Kachel

journal.window.tiles.starter.prompt.people = "mach mir eine Kachel, die zeigt, mit wem ich diesen Monat am meisten gesprochen habe."

journal.window.tiles.starter.prompt.places = "mach mir eine Kachel, die die Orte aufführt, die ich diese Woche besucht habe."

journal.window.tiles.starter.prompt.sleep = "mach mir eine Kachel, die Schlaf und gelaufene Schritte der letzten 14 Tage nebeneinander zeigt."

journal.window.tiles.suggested.action.add = hinzufügen

journal.window.tiles.suggested.action.add.pin = hinzufügen und anheften

journal.window.tiles.suggested.action.dismiss = verwerfen

journal.window.tiles.suggested.count = { $quantity ->
        [one] 1 wartet
       *[other] { $count } warten
    }

journal.window.tiles.suggested.heading = von deinen Agenten vorgeschlagen

journal.window.tiles.suggested.meta = vorgeschlagen von { $agent } · noch nicht hinzugefügt

journal.window.tiles.suggested.note = eine Kachel kann dein Journal lesen, aber nicht ändern, und läuft nur, wenn du sie öffnest. Agenten können Kacheln nicht selbst hinzufügen oder anheften.

journal.window.tiles.suggested.receipt.added = { $name } hinzugefügt.

journal.window.tiles.suggested.receipt.added.pinned = { $name } hinzugefügt und auf Start in der solstone-App angeheftet.

journal.window.tiles.suggested.receipt.dismissed = vorgeschlagene Kachel verworfen. dein Journal wurde nicht verändert.

journal.window.tiles.update.action.apply = aktualisieren

journal.window.tiles.update.action.dismiss = verwerfen

journal.window.tiles.update.banner = eine neuere Version ist verfügbar. es ändert sich nichts, bis du sie aktualisierst. deine gespeicherten Einstellungen bleiben.

journal.window.tiles.update.file.loaded = neuere Version von { $name } geladen. wähle aktualisieren, wenn du so weit bist.

journal.window.tiles.update.meta.agent = eingereicht von { $agent } · Version { $cid }

journal.window.tiles.update.meta.atproto = neue öffentliche Version · { $cid }

journal.window.tiles.update.meta.file = neue Version aus einer Datei · { $cid }

journal.window.tiles.update.receipt.applied = { $name } aktualisiert. deine gespeicherten Einstellungen sind geblieben.

journal.window.tiles.update.receipt.dismissed = die neuere Version von { $name } verworfen.

journal.window.tiles.update.wasm.hint = diese neuere Version scheint WebAssembly zu verwenden, was in der Kachelansicht der solstone-App nicht unterstützt wird.

journal.window.tiles.wasm.hint = scheint WebAssembly zu verwenden, was in der Kachelansicht der solstone-App nicht unterstützt wird.

journal.window.view.tiles.description = Kacheln in deinem Journal ansehen, hinzufügen und verwalten

journal.window.view.tiles.label = Kacheln

journal.window.view.tiles.source = auf Web Tiles aufgebaut, einem offenen Standard
journal.window.tiles.offers.dismissed = Vorschlag verworfen.
journal.window.tiles.offers.heading = Kacheln zum Ausprobieren
journal.window.tiles.offers.note = eine Kachel kann dein Journal lesen, aber nicht ändern, und läuft nur, wenn du sie öffnest.
journal.window.tiles.offers.public = dein Journal lädt diese öffentliche Kachel herunter, wenn du sie hinzufügst.
journal.window.tiles.offers.unavailable = Kacheln zum Ausprobieren konnten nicht geladen werden.

journal.window.tiles.lede.browser = Kacheln öffnen sich in der solstone-App. hier kannst du sie hinzufügen, anheften und entfernen.

journal.window.view.tiles.keywords = Kacheln, Web-Kacheln, Ansichten, Apps, dasl

journal.window.tiles.add.file.limits = bis 4 MB Inhalt, 6 MB Upload.

journal.window.tiles.suggested.action.add.named = { $name } hinzufügen

journal.window.tiles.suggested.action.add.pin.named = { $name } hinzufügen und anheften

journal.window.tiles.suggested.action.dismiss.named = { $name } verwerfen

journal.window.tiles.offers.action.restore = zurückholen

journal.window.tiles.offers.action.restore.named = { $name } zurückholen

journal.window.tiles.offers.dismissed.heading = verworfen

journal.window.tiles.offers.restored = { $name } steht wieder unter "Kacheln zum Ausprobieren".
