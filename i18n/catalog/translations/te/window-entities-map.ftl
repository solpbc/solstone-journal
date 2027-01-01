journal.window.entities.accessible.label.dismiss = వదిలివేయండి

journal.window.entities.accessible.name.close = మూసివేయండి

journal.window.entities.accessible.name.entity.folders = ఎంటిటీ ఫోల్డర్‌లు

journal.window.entities.accessible.name.search.detected.entities = గుర్తించిన ఎంటిటీలను వెతకండి

journal.window.entities.accessible.name.search.entities = ఎంటిటీలను వెతకండి

journal.window.entities.accessible.name.search.entity.cards = ఎంటిటీ కార్డులను వెతకండి

journal.window.entities.accessible.name.sort.entities = ఎంటిటీలను క్రమబద్ధం చేయండి

journal.window.entities.button.detail.reattach = మళ్ళీ చేర్చండి

journal.window.entities.button.label.attach.to.facet = ఫాసెట్‌కు జోడించండి

journal.window.entities.button.label.cancel = రద్దు చేయండి

journal.window.entities.button.label.detach = మినహాయించండి

journal.window.entities.button.label.hide = దాచండి

journal.window.entities.button.label.next = తర్వాత

journal.window.entities.button.label.previous = మునుపటి

journal.window.entities.button.label.save.changes = మార్పులు సేవ్ చేయండి

journal.window.entities.column.heading.description = వివరణ

journal.window.entities.column.heading.name = పేరు

journal.window.entities.connections.calendar.last.day = { $day }

journal.window.entities.connections.evidence.show.more = { $shown_quantity ->
    [one] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $shown } చూపిస్తోంది. మరిన్ని చూపండి
   *[other] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $shown } చూపిస్తోంది. మరిన్ని చూపండి
}

journal.window.entities.connections.row.attendance = { $total_quantity ->
    [one] కలిసి పాల్గొన్న 1 ఈవెంట్ · { $day }
   *[other] కలిసి పాల్గొన్న { $total } ఈవెంట్‌లు · { $day }
}

journal.window.entities.connections.row.direct = { $total_quantity ->
        [one] 1 ఎంట్రీ · { $day }
        *[other] { $total } ఎంట్రీలు · { $day }
    }

journal.window.entities.connections.summary = { $direct_quantity ->
    [one] { $direct } ప్రత్యక్ష ఆధారంతో · { $shared_quantity ->
        [one] { $shared }
       *[other] { $shared }
    } ఉమ్మడి ఈవెంట్‌ల నుండి మాత్రమే
   *[other] { $direct } ప్రత్యక్ష ఆధారంతో · { $shared_quantity ->
        [one] { $shared }
       *[other] { $shared }
    } ఉమ్మడి ఈవెంట్‌ల నుండి మాత్రమే
}

journal.window.entities.connections.summary.with.calendar = { $direct_quantity ->
    [one] { $direct } ప్రత్యక్ష ఆధారంతో · { $shared_quantity ->
        [one] { $shared }
       *[other] { $shared }
    } ఉమ్మడి ఈవెంట్‌ల నుండి మాత్రమే · { $calendar_quantity ->
        [one] { $calendar }
       *[other] { $calendar }
    } మీ క్యాలెండర్ నుండి మాత్రమే
   *[other] { $direct } ప్రత్యక్ష ఆధారంతో · { $shared_quantity ->
        [one] { $shared }
       *[other] { $shared }
    } ఉమ్మడి ఈవెంట్‌ల నుండి మాత్రమే · { $calendar_quantity ->
        [one] { $calendar }
       *[other] { $calendar }
    } మీ క్యాలెండర్ నుండి మాత్రమే
}

journal.window.entities.connections.you.calendar.latest = మీ క్యాలెండర్‌లో మాత్రమే · ఇటీవలి { $day }

journal.window.entities.copy.cards.empty = ఈ ఫాసెట్‌లో ఇంకా ఎంటిటీలు లేవు. కింద మీరు ఉంచుకోవాలనుకునేవాటిని స్టార్ చేయండి, లేదా మీరే ఒకటి చేర్చండి.

journal.window.entities.copy.conn.ambiguous = ఇది ఒకటి కంటే ఎక్కువ ఎంటిటీలతో సరిపోవచ్చు.

journal.window.entities.copy.conn.calendar.only = క్యాలెండర్ మాత్రమే

journal.window.entities.copy.conn.empty = ఇంకా కనెక్షన్‌లు నమోదు అవ్వలేదు. ఈ ఎంటిటీ మరెవరితోనైనా లేదా మరేదానితోనైనా కలిసి కనిపించినప్పుడు అవి కనిపిస్తాయి.

journal.window.entities.copy.conn.events.only = ఈవెంట్‌లు మాత్రమే

journal.window.entities.copy.conn.evidence.caption = దీని వెనుక ఉన్న ఎంట్రీలు: ఆధారం, తీర్మానం కాదు

journal.window.entities.copy.conn.evidence.failed = ఈ ఎంట్రీలను లోడ్ చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.copy.conn.evidence.more = { $slot2 } లో { $slot1 } చూపిస్తోంది. మరిన్ని చూపండి

journal.window.entities.copy.conn.evidence.view.entity = ఎంటిటీని చూడండి →

journal.window.entities.copy.conn.horizon = ఒకే చోట గడిపిన సమయం ఆధారంగా ఏర్పడిన కనెక్షన్‌లు { $slot1 } వరకే ఉన్నాయి. అంతకు ముందరి { $slot2 } రోజులు మీ జర్నల్‌లోనే ఉన్నాయి. వాటికి కనెక్షన్‌లు ఇంకా ఏర్పడలేదు.

journal.window.entities.copy.conn.horizon.one = ఒకే చోట గడిపిన సమయం ఆధారంగా ఏర్పడిన కనెక్షన్‌లు { $slot1 } వరకే ఉన్నాయి. అంతకు ముందరి ఒక రోజు మీ జర్నల్‌లోనే ఉంది. దానికి కనెక్షన్‌లు ఇంకా ఏర్పడలేదు.

journal.window.entities.copy.conn.index.action = సిస్టమ్ స్థితి సరిచూడండి →

journal.window.entities.copy.conn.index.status.action = జర్నల్ స్థితిని సరిచూడండి →

journal.window.entities.copy.conn.index.unavailable = కనెక్షన్‌లు ఇప్పుడు అందుబాటులో లేవు.

journal.window.entities.copy.conn.kind.chip.words.mentioned = ప్రస్తావనలు

journal.window.entities.copy.conn.kind.words.attended.with = ఈవెంట్‌లు

journal.window.entities.copy.conn.kind.words.co.present = ఒకే చోట

journal.window.entities.copy.conn.kind.words.created = సృష్టించిన

journal.window.entities.copy.conn.kind.words.family.of = కుటుంబం

journal.window.entities.copy.conn.kind.words.knows = తెలుసు

journal.window.entities.copy.conn.kind.words.mentioned = ప్రస్తావించిన

journal.window.entities.copy.conn.kind.words.messaged.with = సందేశం

journal.window.entities.copy.conn.kind.words.other = సంబంధం

journal.window.entities.copy.conn.kind.words.party.of = పాలుదారు

journal.window.entities.copy.conn.kind.words.reports.to = నివేదిస్తుంది

journal.window.entities.copy.conn.kind.words.scheduled.with = షెడ్యూల్

journal.window.entities.copy.conn.kind.words.spoke.with = మాట్లాడారు

journal.window.entities.copy.conn.kind.words.uses = వాడుతుంది

journal.window.entities.copy.conn.kind.words.works.at = పని చేసే సంస్థ

journal.window.entities.copy.conn.kind.words.works.with = కలిసి పనిచేస్తారు

journal.window.entities.copy.conn.label.fallbacks.co.present = ఒకే చోట గడిపిన సమయం

journal.window.entities.copy.conn.label.fallbacks.mentioned = సంభాషణలో ప్రస్తావన వచ్చింది

journal.window.entities.copy.conn.label.fallbacks.spoke.with = ఒక సంభాషణ

journal.window.entities.copy.conn.load.failed = కనెక్షన్‌లను లోడ్ చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.copy.conn.row.meta = { $slot1 } క్షణాలు · { $slot2 }

journal.window.entities.copy.conn.row.meta.attendance = కలిసి పాల్గొన్న { $slot1 } ఈవెంట్‌లు · { $slot2 }

journal.window.entities.copy.conn.row.meta.one = 1 క్షణం · { $slot1 }

journal.window.entities.copy.conn.row.meta.one.attendance = కలిసి పాల్గొన్న 1 ఈవెంట్ · { $slot1 }

journal.window.entities.copy.conn.row.meta.scheduled = { $slot1 }

journal.window.entities.copy.conn.source.words.calendar = క్యాలెండర్ ఈవెంట్‌లు

journal.window.entities.copy.conn.source.words.co.presence = ఉమ్మడి క్షణాలు

journal.window.entities.copy.conn.source.words.document = డాక్యుమెంట్‌లు

journal.window.entities.copy.conn.source.words.event.legacy = పాత క్యాలెండర్ ఈవెంట్‌లు

journal.window.entities.copy.conn.source.words.mention = సంభాషణ

journal.window.entities.copy.conn.source.words.messaging = సందేశాలు

journal.window.entities.copy.conn.source.words.participation = కార్యకలాప నమోదులు

journal.window.entities.copy.conn.source.words.speaker = సంభాషణ

journal.window.entities.copy.conn.summary = { $slot1 } ప్రత్యక్ష ఆధారంతో · { $slot2 } ఉమ్మడి ఈవెంట్‌ల నుంచే

journal.window.entities.copy.conn.summary.calendar = { $slot1 } మీ క్యాలెండర్ నుండి మాత్రమే

journal.window.entities.copy.conn.with.you.eyebrow = మీతో

journal.window.entities.copy.conn.with.you.failed = ఈ ఎంటిటీతో మీ సొంత చరిత్రను ఇప్పుడే తనిఖీ చేయలేకపోయింది.

journal.window.entities.copy.conn.with.you.toggle = ఎంట్రీలు చూడండి ›

journal.window.entities.copy.detach.confirm = { $slot2 } ఫాసెట్ బయట { $slot1 } ఉంచాలా? అది మీ జర్నల్‌లో ఉంటుంది, మీరు ఎప్పుడైనా మళ్ళీ చేర్చవచ్చు.

journal.window.entities.copy.detach.done = { $slot1 } ఫాసెట్ బయట ఉంచారు. { $slot2 } ఇంకా మీ జర్నల్‌లో ఉంది.

journal.window.entities.copy.detach.find.action = మీ జర్నల్‌లో కనుక్కోండి →

journal.window.entities.copy.detach.reattach.action = మళ్ళీ చేర్చండి →

journal.window.entities.copy.detected.all.hidden = ఇటీవల ఇక్కడ గుర్తించినదంతా దాచబడింది.

journal.window.entities.copy.detected.empty = ఇక్కడ ఇంకా ఏమీ లేదు. మీరు మీ జర్నల్‌కు చేర్చేకొద్దీ వ్యక్తులు, ప్రదేశాలు, వస్తువులు ఇక్కడ కనిపిస్తాయి.

journal.window.entities.copy.detected.hidden.badge = దాచబడింది

journal.window.entities.copy.detected.hidden.count = { $slot2 } లో { $slot1 } పేర్లు దాచబడ్డాయి

journal.window.entities.copy.detected.hidden.count.one = { $slot1 } లో 1 పేరు దాచబడింది

journal.window.entities.copy.detected.hidden.heading = { $slot1 } లో దాచబడింది

journal.window.entities.copy.detected.hidden.last = చివరిసారి గుర్తించినది { $slot1 }

journal.window.entities.copy.detected.hidden.lede = దాచిన పేరు మీ జర్నల్‌లో ఉంటుంది, మళ్ళీ ఎన్నిసార్లు కనిపించినా దాచబడి ఉంటుంది. ఇక్కడ ఆ పేరుతో గుర్తించినవి శోధనలో కనిపించవు, కనెక్ట్ అయిన ఏజెంట్‌లకు అందవు. మీ జర్నల్ ఆ పేరును ఈ ఫాసెట్‌కు చేర్చదు.

journal.window.entities.copy.detected.hidden.show = దాచబడినవి చూపండి

journal.window.entities.copy.detected.hidden.stop.show = దాచబడినవి చూపడం ఆపండి

journal.window.entities.copy.detected.hide.action = { $slot2 } లో { $slot1 } దాచండి

journal.window.entities.copy.detected.hide.done = { $slot1 } { $slot2 } లో దాచబడింది.

journal.window.entities.copy.detected.hide.done.detail = మళ్ళీ ఎన్నిసార్లు కనిపించినా ఆ పేరు దాచబడి ఉంటుంది.

journal.window.entities.copy.detected.hide.failed = { $slot1 } దాచలేకపోయింది. ఏమీ మారలేదు.

journal.window.entities.copy.detected.hide.no.search = శోధనలో, కనెక్ట్ అయిన ఏజెంట్‌లకు ఈ ఫాసెట్‌లో ఆ పేరుతో గుర్తించినవి ఇంకా కనిపించవచ్చు.

journal.window.entities.copy.detected.hide.try.again = మళ్ళీ ప్రయత్నించండి

journal.window.entities.copy.detected.still.hidden = { $slot1 } ఇప్పటికీ దాచిన ఎంటిటీ { $slot2 }తో సరిపోతోంది.

journal.window.entities.copy.detected.still.hidden.open = { $slot1 } తెరవండి

journal.window.entities.copy.detected.unhide = మళ్ళీ చూపండి

journal.window.entities.copy.detected.unhide.failed = { $slot1 } మళ్ళీ చూపలేకపోయింది. ఏమీ మారలేదు.

journal.window.entities.copy.detected.unreadable = ఇక్కడ గుర్తించినవి చూపబడలేవు. ఈ ఫాసెట్‌లో మీరు ఏ పేర్లు దాచారో మీ జర్నల్ చదవలేకపోయింది.

journal.window.entities.copy.faces.busy = మీ జర్నల్ ఇప్పుడు ముఖ డేటాతో బిజీగా ఉంది, కాబట్టి ఏమీ మారలేదు.

journal.window.entities.copy.faces.change = ప్రొఫైల్ చిత్రం మార్చండి

journal.window.entities.copy.faces.changed = పేజీ లోడ్ అయిన తర్వాత ఇది మారింది, కాబట్టి అన్‌డూ కాలేదు.

journal.window.entities.copy.faces.chosen.alt = ప్రొఫైల్ చిత్రం: { $slot1 }

journal.window.entities.copy.faces.confirmed.lede = మీరు { $slot1 } కోసం ఈ ప్రొఫైల్ చిత్రం ఎంచుకున్నారు.

journal.window.entities.copy.faces.disabled = ప్రొఫైల్ చిత్ర సూచనలు ఆఫ్‌లో ఉన్నాయి, కాబట్టి ఏమీ మారలేదు.

journal.window.entities.copy.faces.dismissed.lede = { $slot1 } కోసం ప్రొఫైల్ చిత్రం వద్దని మీరు ఎంచుకున్నారు. { $slot2 } కావచ్చని అనిపించే ఇతర ముఖాలు దొరికితే ఇక్కడ కనిపించవచ్చు.

journal.window.entities.copy.faces.done.chosen = { $slot1 } కోసం ప్రొఫైల్ చిత్రం సేవ్ అయింది.

journal.window.entities.copy.faces.done.dismissed = { $slot1 } కోసం ప్రొఫైల్ చిత్రం లేదు.

journal.window.entities.copy.faces.done.rejected = సరే, అది { $slot1 } కాదు.

journal.window.entities.copy.faces.face.alt = { $slot1 } నాటి సమావేశం నుండి ఒక ముఖం, { $slot2 } కావచ్చు

journal.window.entities.copy.faces.facet.hint = { $slot1 } కోసం ప్రొఫైల్ చిత్రం ఎంచుకోండి

journal.window.entities.copy.faces.failed = అది సేవ్ కాలేదు.

journal.window.entities.copy.faces.from.day = { $slot1 } నాటి సమావేశం నుండి

journal.window.entities.copy.faces.gone = ఆ ముఖం ఇక అందుబాటులో లేదు.

journal.window.entities.copy.faces.heading = ప్రొఫైల్ చిత్రం

journal.window.entities.copy.faces.load.failed = ఈ ముఖాలను లోడ్ చేయలేకపోయింది.

journal.window.entities.copy.faces.merge.reason = మీ సమావేశాల్లో కనిపించిన ముఖాలను బట్టి ఇవి ఒకే వ్యక్తివి కావచ్చని తెలుస్తోంది.

journal.window.entities.copy.faces.none = వీటిలో ఏదీ కాదు

journal.window.entities.copy.faces.not.them = { $slot1 } కాదు

journal.window.entities.copy.faces.possible.lede = మీ సమావేశాల నుండి ఈ ముఖాలు { $slot1 } కావచ్చు. మీరు ఒకటి ఎంచుకునే వరకు ఏదీ వాడబడదు.

journal.window.entities.copy.faces.possible.title = { $slot1 } కోసం ప్రొఫైల్ చిత్రం ఎంచుకోండి

journal.window.entities.copy.faces.refresh = రిఫ్రెష్ చేయండి

journal.window.entities.copy.faces.remove = ప్రొఫైల్ చిత్రం వాడకండి

journal.window.entities.copy.faces.retry = మళ్ళీ ప్రయత్నించండి

journal.window.entities.copy.faces.see.others = వేరొకటి ఎంచుకోండి

journal.window.entities.copy.faces.settings.link = సెట్టింగ్‌లలో ఆన్ చేయండి

journal.window.entities.copy.faces.show.again = అన్‌డూ చేయండి

journal.window.entities.copy.faces.source.anchored = పేరు పక్కన

journal.window.entities.copy.faces.source.box = వీడియో టైల్‌లో

journal.window.entities.copy.faces.stale = పేజీ లోడ్ అయిన తర్వాత ఇది మారింది, కాబట్టి ఏమీ సేవ్ కాలేదు.

journal.window.entities.copy.faces.suggested.badge = సూచన

journal.window.entities.copy.faces.suggested.lede = మీ సమావేశాల రికార్డింగ్‌ల నుంచి మీ జర్నల్ ఈ ముఖాన్ని ఎంచుకుంది. మీరు ఒప్పుకునే వరకు ఇది సూచన మాత్రమే.

journal.window.entities.copy.faces.suggested.lede.photos = మీ జర్నల్ మీ సమావేశాల నుండి ఈ ప్రొఫైల్ చిత్రాన్ని ఎంచుకుంది. మీరు సరే అనే వరకు ఇది సూచన మాత్రమే.

journal.window.entities.copy.faces.suggested.title = ఇది { $slot1 } అవునా?

journal.window.entities.copy.faces.unconfirmed.alt = ఒక సమావేశం నుండి ఒక ముఖం, { $slot1 } కావచ్చు, నిర్ధారణ కాలేదు

journal.window.entities.copy.faces.unconfirmed.badge = నిర్ధారణ కాలేదు

journal.window.entities.copy.faces.undo = అన్‌డూ చేయండి

journal.window.entities.copy.faces.undone = అన్‌డూ అయింది.

journal.window.entities.copy.faces.use = ఈ ప్రొఫైల్ చిత్రం వాడండి

journal.window.entities.copy.faces.yes = అవును, ఈ ప్రొఫైల్ చిత్రం వాడండి

journal.window.entities.copy.grid.clear.range = కాల పరిధి క్లియర్ చేయండి

journal.window.entities.copy.grid.day.one = రోజు

journal.window.entities.copy.grid.day.other = రోజులు

journal.window.entities.copy.grid.default.day = ఇటీవలి రోజు: { $slot1 }

journal.window.entities.copy.grid.lede = { $slot3 } { $slot4 } అంతటా { $slot1 } { $slot2 }

journal.window.entities.copy.grid.range = { $slot1 } – { $slot2 }

journal.window.entities.copy.grid.show.all = అన్ని { $slot1 } { $slot2 } చూపండి

journal.window.entities.copy.grid.title = కాలక్రమంలో నోట్‌లు

journal.window.entities.copy.grid.unit.none = ఇంకా ఏమీ లేదు

journal.window.entities.copy.grid.unit.one = నోట్

journal.window.entities.copy.grid.unit.other = నోట్‌లు

journal.window.entities.copy.hide.pane.help = ఈ ఎంటిటీని దాచిన వాటి జాబితాకు తరలిస్తుంది. అక్కడ మళ్ళీ చూపవచ్చు. సేవ్ చేసిన నోట్‌లు, ఫాసెట్‌లలో ఆ పేరుతో గుర్తించినవి శోధనలో కనిపించవు. కనెక్ట్ అయిన ఏజెంట్‌లకు అవి అందవు.

journal.window.entities.copy.obs.disclosure = { $slot2 } నోట్‌లలో ఇటీవలి { $slot1 } చూపిస్తోంది

journal.window.entities.copy.obs.empty = { $slot1 } తో ఇంకా ఏమీ లేదు.

journal.window.entities.copy.obs.heading = నోట్‌లు

journal.window.entities.copy.obs.load.failed = ఈ నోట్‌లను లోడ్ చేయడం సాధ్యం కాలేదు. మళ్ళీ ప్రయత్నించండి →

journal.window.entities.copy.obs.source.link.title = ఈ రోజు చూడండి

journal.window.entities.copy.scope.empty.action = మీ జర్నల్ మొత్తం చూపండి

journal.window.entities.copy.scope.empty.body = ఈ ఫాసెట్‌లో వ్యక్తులను, ప్రదేశాలను, ప్రాజెక్ట్‌లను మీ జర్నల్ ఉంచుకున్న కొద్దీ ఎంటిటీలు ఇక్కడ కనిపిస్తాయి.

journal.window.entities.copy.scope.empty.title = { $slot1 } లో ఇంకా ఏమీ లేదు.

journal.window.entities.copy.scope.facet.missing = ఆ ఫాసెట్ ఇక మీ జర్నల్‌లో లేదు. ఇప్పుడు మీ జర్నల్ మొత్తం కనిపిస్తోంది.

journal.window.entities.copy.scope.showing = చూపిస్తోంది

journal.window.entities.copy.trust.action.failed = ఆ ఎంటిటీ మార్పు పూర్తి కాలేదు.

journal.window.entities.copy.trust.heading = జత, అలియాస్‌లు

journal.window.entities.copy.trust.history.change = { $slot1 } → { $slot2 }

journal.window.entities.copy.trust.history.empty = ఇంకా గుర్తింపు చరిత్ర అందుబాటులో లేదు.

journal.window.entities.copy.trust.history.heading = వెర్షన్ చరిత్ర

journal.window.entities.copy.trust.history.suggested.by = సూచన ఇచ్చినవారు: { $slot1 }

journal.window.entities.copy.trust.history.summary = { $slot1 } · { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.identity.none = ముందటి గుర్తింపు లేదు

journal.window.entities.copy.trust.identity.summary = { $slot1 } · { $slot2 } · ఇలా కూడా: { $slot3 }

journal.window.entities.copy.trust.load.failed = జత వివరాలను లోడ్ చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.copy.trust.merge.action = జత ప్రివ్యూ చూడండి

journal.window.entities.copy.trust.merge.confirm = { $slot2 } లోకి { $slot1 } జత చేయాలా? జతను అన్‌డూ చేయడం సాధ్యం కాదు.

journal.window.entities.copy.trust.merge.confirm.action = జతను నిర్ధారించండి

journal.window.entities.copy.trust.merge.done = జత అయింది.

journal.window.entities.copy.trust.merge.label = దీన్ని ఏ ఎంటిటీలో జత చేయాలి

journal.window.entities.copy.trust.preview.counts = చేర్చిన గొంతు నమూనాలు: { $slot1 } · జత తర్వాత నమూనాలు: { $slot2 } · జత అవుతున్న పేరు కింద నోట్‌లు: { $slot3 } · మారిన మాట్లాడిన వారి లేబుల్‌లు: { $slot4 } · మారిన కార్యకలాప నమోదులు: { $slot5 }

journal.window.entities.copy.trust.preview.summary = చేర్చిన అలియాస్‌లు: { $slot1 } · చేర్చిన ఈమెయిల్‌లు: { $slot2 }

journal.window.entities.copy.trust.restore.action = ఈ వెర్షన్‌ను రీస్టోర్ చేయండి

journal.window.entities.copy.trust.restore.confirm = ఈ వెర్షన్ నుండి గుర్తింపును రీస్టోర్ చేయాలా? ప్రస్తుత గుర్తింపు చరిత్రలో ఉంటుంది.

journal.window.entities.copy.trust.suggestion.summary = { $slot1 } → { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.suggestions.empty = ఈ ఎంటిటీకి సంబంధించిన పెండింగ్ జత సూచనలు లేవు.

journal.window.entities.copy.trust.suggestions.heading = పెండింగ్ జత సూచనలు

journal.window.entities.copy.voice.changed = ఆ నమూనా మారింది. దాన్ని తీసివేయడానికి ముందు జాబితాను రిఫ్రెష్ చేయండి.

journal.window.entities.copy.voice.empty = ఈ వ్యక్తి కోసం గొంతు నమూనాలు సేవ్ అయి లేవు.

journal.window.entities.copy.voice.error = ఆ గొంతు నమూనాలను చదవలేకపోయింది లేదా మార్చలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.copy.voice.heading = గొంతు నమూనాలు

journal.window.entities.copy.voice.loading = గొంతు నమూనాలు లోడ్ అవుతున్నాయి…

journal.window.entities.copy.voice.more = మరిన్ని చూపండి

journal.window.entities.copy.voice.open = రికార్డింగ్ తెరవండి

journal.window.entities.copy.voice.owner.notice = ఇతరుల గొంతు నమూనాలకు వేరుగా, మాట్లాడిన వారి పేజీలో మీ గొంతును నిర్వహించవచ్చు.

journal.window.entities.copy.voice.owner.open.speakers = మాట్లాడిన వారి విభాగాన్ని తెరవండి

journal.window.entities.copy.voice.remove = తీసివేయండి

journal.window.entities.copy.voice.remove.cancel = నమూనాను ఉంచండి

journal.window.entities.copy.voice.remove.confirm = నమూనాను తీసివేయండి

journal.window.entities.copy.voice.remove.last.confirm = చివరి నమూనాను తీసివేయండి

journal.window.entities.copy.voice.remove.title = ఈ గొంతు నమూనాను తీసివేయాలా?

journal.window.entities.copy.voice.retry = మళ్ళీ ప్రయత్నించండి

journal.window.entities.curation.browse.bridge.add = ఆధారాలను చేర్చండి

journal.window.entities.curation.browse.bridge.empty = { $facet_name }లో ఇంకా పేర్లు లేవు.

journal.window.entities.curation.browse.bridge.listed =
    { $quantity ->
        [one] ఈ పేర్లలో 1, { $facet_name }లో క్షణాలను ఉంచడానికి తోడ్పడే ఆధారం.
       *[other] ఈ పేర్లలో { $count }, { $facet_name }లో క్షణాలను ఉంచడానికి తోడ్పడే ఆధారాలు.
    }

journal.window.entities.curation.browse.bridge.review = ఆధారాలను సమీక్షించండి

journal.window.entities.curation.browse.bridge.shared = { $facet_name }లోని పేర్లేవీ ఇంకా ఆధారాలుగా వాడటం లేదు.

journal.window.entities.curation.browse.bridge.why = ఎందుకో చూడండి

journal.window.entities.curation.facets.add.back = తిరిగి చేర్చండి

journal.window.entities.curation.facets.add.back.tip.none = { $entity_name } తిరిగి { $facet_name } ఫాసెట్‌కు చేర్చబడుతుంది

journal.window.entities.curation.facets.add.back.tip.notes =
    { $quantity ->
        [one] { $facet_name } నుండి సేవ్ చేసిన 1 నోట్‌ను రీస్టోర్ చేస్తుంది
       *[other] { $facet_name } నుండి సేవ్ చేసిన { $count } నోట్‌లను రీస్టోర్ చేస్తుంది
    }

journal.window.entities.curation.facets.add.context = సందర్భాన్ని చేర్చండి

journal.window.entities.curation.facets.add.submit = చేర్చండి

journal.window.entities.curation.facets.add.trigger = + ఒక ఫాసెట్‌కు చేర్చండి

journal.window.entities.curation.facets.clue.pill = { $facet_name } కోసం ఆధారం

journal.window.entities.curation.facets.clues.link = ఆధారాల జాబితా

journal.window.entities.curation.facets.context.placeholder = ఈ ఫాసెట్‌కు { $entity_name } ఎలా సంబంధించిందో ఐచ్ఛిక నోట్

journal.window.entities.curation.facets.edit.context = సందర్భాన్ని ఎడిట్ చేయండి

journal.window.entities.curation.facets.keep.out = మినహాయించండి

journal.window.entities.curation.facets.kept.out.label = వీటి నుండి మినహాయించబడింది:

journal.window.entities.curation.facets.move = దీనికి తరలించండి…

journal.window.entities.curation.facets.none.active = ప్రస్తుతం ఏ ఫాసెట్‌లోనూ లేదు.

journal.window.entities.curation.facets.subtitle = మీ జర్నల్‌లో { $entity_name } ఉన్న ఫాసెట్‌లను ఇక్కడ చూడండి. ఒక ఫాసెట్ తన ముఖ్యమైన 20 ఆధారాల్లో ఒకటిగా { $entity_name } పేరును వాడితే కింద గుర్తు ఉంటుంది.

journal.window.entities.curation.lifecycle.delete.button = తొలగించండి

journal.window.entities.curation.lifecycle.delete.desc = { $entity_name } ఎంటిటీని, సేవ్ చేసిన నోట్‌లు ఏవైనా ఉంటే వాటినీ ట్రాష్‌కు తరలిస్తుంది. తుడిచివేసే వరకు అక్కడి నుండి రీస్టోర్ చేయవచ్చు. భవిష్యత్తు రోజుల్లో ఆ పేరు మళ్ళీ కనిపిస్తే మీ జర్నల్ దాన్ని తిరిగి గుర్తించగలదు. దాన్ని ఆపాలంటే, బదులుగా "దాచండి" వాడండి.

journal.window.entities.curation.lifecycle.delete.hide.instead = బదులుగా దాచండి

journal.window.entities.curation.lifecycle.delete.title = తొలగించి ట్రాష్‌కు పంపండి

journal.window.entities.curation.lifecycle.heading = దాచండి లేదా తొలగించండి

journal.window.entities.curation.lifecycle.hidden.banner = { $entity_name } దాచబడింది. మీరు మళ్ళీ చూపే వరకు దీని గురించి సేవ్ చేసిన నోట్‌లు, ఫాసెట్‌లలో ఆ పేరుతో గుర్తించిన సందర్భాలు వెతుకులాటలో, ఆధారాల్లో, కనెక్ట్ అయిన ఏజెంట్‌లకు కనిపించవు.

journal.window.entities.curation.lifecycle.hide.button = దాచండి

journal.window.entities.curation.lifecycle.hide.desc = { $entity_name } అన్ని ఫాసెట్‌లు, ఆధారాల నుండి తీసివేయబడుతుంది. దీని గురించి సేవ్ చేసిన నోట్‌లు, ఫాసెట్‌లలో ఆ పేరుతో గుర్తించిన సందర్భాలు వెతుకులాటలో, కనెక్ట్ అయిన ఏజెంట్‌లకు ఇక కనిపించవు. మీ జర్నల్ ఆ పేరును తిరిగి తీసుకురాదు, ఆ ఫాసెట్‌లలో చూపదు. దాచినవి విభాగంలో దీన్ని ఎప్పుడైనా మళ్ళీ చూపవచ్చు.

journal.window.entities.curation.lifecycle.hide.title = మీ జర్నల్ నుండి దాచండి

journal.window.entities.curation.lifecycle.unhide.button = మళ్ళీ చూపండి

journal.window.entities.curation.notes.add.facet.label = దీనిలో

journal.window.entities.curation.notes.add.placeholder = { $entity_name } గురించి మీ జర్నల్ గుర్తుంచుకోవడానికి ఒక నోట్ రాయండి

journal.window.entities.curation.notes.add.submit = నోట్‌ను సేవ్ చేయండి

journal.window.entities.curation.notes.add.trigger = + నోట్ చేర్చండి

journal.window.entities.curation.notes.edit.cancel = రద్దు చేయండి

journal.window.entities.curation.notes.edit.helper = మీరు ఎడిట్ చేసిన నోట్‌ను రోజువారీ అప్‌డేట్‌లు మార్చవు. పాత రోజులను మళ్ళీ చదివినా పాత మాటలు తిరిగి రావు.

journal.window.entities.curation.notes.edit.save = సేవ్ చేయండి

journal.window.entities.curation.notes.edited.tag = ఎడిట్ చేయబడింది

journal.window.entities.curation.notes.error.hide = నోట్‌ను దాచలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.curation.notes.error.move = నోట్‌ను తరలించలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.curation.notes.error.restore = నోట్‌ను రీస్టోర్ చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.curation.notes.error.save = నోట్‌ను సేవ్ చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.curation.notes.filter.all = అన్నీ ({ $count })

journal.window.entities.curation.notes.hidden.restore = రీస్టోర్ చేయండి

journal.window.entities.curation.notes.hidden.summary =
    { $quantity ->
        [one] దాచిన 1 నోట్
       *[other] దాచిన { $count } నోట్‌లు
    }

journal.window.entities.curation.notes.hide.toast = నోట్‌ల నుండి, వెతుకులాట నుండి, ఆధారాల నుండి నోట్ దాచబడింది.

journal.window.entities.curation.notes.hide.undo = అన్‌డూ చేయండి

journal.window.entities.curation.notes.menu.edit = ఎడిట్ చేయండి

journal.window.entities.curation.notes.menu.hide = నోట్‌ను దాచండి

journal.window.entities.curation.notes.menu.label = నోట్ చర్యలు

journal.window.entities.curation.notes.menu.move = దీనికి తరలించండి…

journal.window.entities.curation.notes.move.effect = ఈ నోట్‌ను { $to_facet } ఫాసెట్‌లోకి తరలిస్తుంది. { $entity_name } ఇంకా { $to_facet } ఫాసెట్‌లో లేకపోతే ఆ పేరు కూడా అక్కడ చేర్చబడుతుంది.

journal.window.entities.curation.notes.move.heading = ఈ నోట్‌ను దీనికి తరలించండి

journal.window.entities.delete.all.items.gone = { $removed_quantity ->
        [one] ఇక ఇక్కడ జాబితాలో లేదు.
        *[other] ఇవి ఇక ఇక్కడ జాబితాలో లేవు.
    }

journal.window.entities.delete.couldn.t.erase.that = ఆ ఎంటిటీని తుడిచివేయలేకపోయింది

journal.window.entities.delete.couldn.t.recover.that = ఆ ఎంటిటీని రీస్టోర్ చేయలేకపోయింది

journal.window.entities.delete.detail.action.help = { $action_start }తొలగించండి{ $action_end } { $description_start }ఈ ఎంటిటీని ట్రాష్‌కు తరలిస్తుంది, తుడిచివేయబడే వరకు అక్కడ మీరు రీస్టోర్ చేయవచ్చు.{ $description_end }

journal.window.entities.delete.erased.from.your.journal = { $total_quantity ->
    [one] మీ జర్నల్ నుండి { $total } ఎంటిటీని తుడిచివేసింది
   *[other] మీ జర్నల్ నుండి { $total } ఎంటిటీలను తుడిచివేసింది
}

journal.window.entities.delete.erased.of = { $processed_quantity ->
    [one] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $processed } తుడిచివేయబడింది
   *[other] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $processed } తుడిచివేయబడ్డాయి
}

journal.window.entities.delete.facet.many.its.place.and.notes.in = { $facets_quantity ->
        [one] { $facets } ఫాసెట్‌లో స్థానం, నోట్‌లు
        *[other] { $facets } ఫాసెట్‌లలో స్థానం, నోట్‌లు
    }

journal.window.entities.delete.gone.more.many.more.are.no.longer.listed = { $gone_quantity ->
    [one] మరో { $gone } ఇక జాబితాలో లేదు.
   *[other] మరో { $gone } ఇక జాబితాలో లేవు.
}

journal.window.entities.delete.items.find.after.failed.erase = { $remaining_quantity ->
        [one] కింద లేదా ట్రాష్‌లో వెతకండి.
        *[other] కింద లేదా ట్రాష్‌లో వాటిని వెతకండి.
    }

journal.window.entities.delete.many.delete.entities = { $total_quantity ->
    [one] { $total } ఎంటిటీని తొలగించాలా?
   *[other] { $total } ఎంటిటీలను తొలగించాలా?
}

journal.window.entities.delete.many.erase.entities.now = { $total_quantity ->
    [one] { $total } ఎంటిటీని ఇప్పుడు తుడిచివేయాలా?
   *[other] { $total } ఎంటిటీలను ఇప్పుడు తుడిచివేయాలా?
}

journal.window.entities.delete.marked.many.couldn.t.be.moved.and = { $remaining_quantity ->
    [one] { $remaining } ఎంటిటీని తరలించలేకపోయాం, కింద గుర్తు పెట్టాం.
   *[other] { $remaining } ఎంటిటీలను తరలించలేకపోయాం, కింద గుర్తు పెట్టాం.
}

journal.window.entities.delete.more.and.more = { $more_quantity ->
    [one] మరియు మరో { $more }
   *[other] మరియు మరో { $more }
}

journal.window.entities.delete.moved.of.to.the = { $processed_quantity ->
    [one] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $processed } ట్రాష్‌కు తరలించబడింది
   *[other] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $processed } ట్రాష్‌కు తరలించబడ్డాయి
}

journal.window.entities.delete.moved.to.the.trash = { $total_quantity ->
    [one] { $total } ఎంటిటీని ట్రాష్‌కు తరలించింది
   *[other] { $total } ఎంటిటీలను ట్రాష్‌కు తరలించింది
}

journal.window.entities.delete.none.still.many.are.still.in.your.journal = { $remaining_quantity ->
    [one] { $remaining } ఇంకా మీ జర్నల్‌లో ఉంది, కింద గుర్తు ఉంది.
   *[other] { $remaining } ఇంకా మీ జర్నల్‌లో ఉన్నాయి, కింద గుర్తు ఉంది.
}

journal.window.entities.delete.noun.erased.from.your.journal = మీ జర్నల్ నుండి ఎంటిటీ తుడిచివేయబడింది

journal.window.entities.delete.other.items.gone = { $other_quantity ->
    [one] మరొకటి ఇక ఇక్కడ జాబితాలో లేదు.
   *[other] మిగతావి ఇక ఇక్కడ జాబితాలో లేవు.
}

journal.window.entities.delete.partial.items.not.erased = { $remaining_quantity ->
        [one] మిగతాది తుడిచివేయబడలేదు. కింద లేదా ట్రాష్‌లో వెతకండి.
        *[other] మిగతావి తుడిచివేయబడలేదు. వాటిని కింద లేదా ట్రాష్‌లో వెతకండి.
    }

journal.window.entities.delete.partial.items.not.recovered = { $remaining_quantity ->
    [one] మిగతాది ఇంకా ట్రాష్‌లో ఉంది. అక్కడి నుండి మీరు మళ్ళీ ప్రయత్నించవచ్చు.
   *[other] మిగతావి ఇంకా ట్రాష్‌లో ఉన్నాయి. అక్కడి నుండి మీరు మళ్ళీ ప్రయత్నించవచ్చు.
}

journal.window.entities.delete.pick.label.select.name = { $entity_name } ఎంచుకోండి

journal.window.entities.delete.recovered.count = { $total_quantity ->
    [one] { $total } ఎంటిటీ రీస్టోర్ అయింది
   *[other] { $total } ఎంటిటీలు రీస్టోర్ అయ్యాయి
}

journal.window.entities.delete.recovered.of = { $processed_quantity ->
    [one] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $processed } రీస్టోర్ అయింది
   *[other] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $processed } రీస్టోర్ అయ్యాయి
}

journal.window.entities.delete.recovered.one = ఎంటిటీ రీస్టోర్ అయింది

journal.window.entities.delete.selected.selected = { $selected_quantity ->
    [one] { $selected } ఎంచుకోబడింది
   *[other] { $selected } ఎంచుకోబడ్డాయి
}

journal.window.entities.delete.still.many.couldn.t.be.moved.and = { $remaining_quantity ->
    [one] { $remaining } ఎంటిటీని తరలించలేకపోయాం, ఇంకా మీ జర్నల్‌లో ఉంది, కింద గుర్తు పెట్టాం.
   *[other] { $remaining } ఎంటిటీలను తరలించలేకపోయాం, ఇంకా మీ జర్నల్‌లో ఉన్నాయి, కింద గుర్తు పెట్టాం.
}

journal.window.entities.detail.aliases.other.names = ఇతర పేర్లు: { $aliases }

journal.window.entities.detail.facets.count = { $facets_quantity ->
    [one] 1 ఫాసెట్
   *[other] { $facets } ఫాసెట్‌లు
}

journal.window.entities.detail.hero.clue.title = ఈ పేరు క్షణాలను { $facet } ఫాసెట్‌లోకి వర్గీకరించడానికి సహాయపడుతుంది.

journal.window.entities.detail.id.description = ఈ పేరు ID లాగా కనిపిస్తోంది.

journal.window.entities.detail.last.mentioned.date = చివరిసారి ప్రస్తావన: { $day }

journal.window.entities.detail.last.mentioned.full.day = చివరిసారి ప్రస్తావన: { $day }

journal.window.entities.detail.last.message.date = చివరి సందేశం: { $day }

journal.window.entities.detail.last.spoke.or.met.date = చివరిగా మాట్లాడిన లేదా కలిసిన రోజు: { $day }

journal.window.entities.detected.hidden.heading = { $facet_name } లో దాచబడింది

journal.window.entities.detected.hidden.in.facet = { $hidden_quantity ->
    [one] { $facet_name } లో 1 పేరు దాచబడింది
   *[other] { $facet_name } లో { $hidden } పేర్లు దాచబడ్డాయి
}

journal.window.entities.detected.hidden.last.detected = చివరిసారి గుర్తించిన తేదీ: { $day }

journal.window.entities.detected.hidden.reappeared = { $entity_name } ఇంకా దాచిన ఎంటిటీతో సరిపోతోంది: { $matched_name }.

journal.window.entities.detected.hidden.reappeared.open = { $matched_name } తెరవండి

journal.window.entities.detected.hide.action = { $facet_name } లో { $entity_name } దాచండి

journal.window.entities.detected.hide.done = { $entity_name } { $facet_name } లో దాచబడింది.

journal.window.entities.detected.hide.failed = { $entity_name } దాచలేకపోయింది. ఏమీ మారలేదు.

journal.window.entities.detected.page.range = { $total_quantity ->
    [one] మొత్తం { $total }లో { $first }–{ $last } గుర్తించిన ఎంటిటీ కనిపిస్తోంది
   *[other] మొత్తం { $total }లో { $first }–{ $last } గుర్తించిన ఎంటిటీలు కనిపిస్తున్నాయి
}

journal.window.entities.detected.unhide.failed = { $entity_name } మళ్ళీ చూపలేకపోయింది. ఏమీ మారలేదు.

journal.window.entities.edit.type.leave.person.warning = ఈ ఎంట్రీని వ్యక్తి రకం నుండి మార్చితే, ఆటోమేటిక్‌గా మాట్లాడిన వారి సరిపోలిక, ప్రొఫైల్ చిత్రాల కోసం ముఖ సరిపోలిక ఆగుతాయి. మీరు తిరిగి మార్చితే సేవ్ చేసిన నమూనాలు మీ జర్నల్‌లో ఉంటాయి.

journal.window.entities.entity.delete.copy.again.if.your.journal.finds.it.again = మీ జర్నల్ తర్వాత ఈ పేరును మళ్ళీ కనుక్కుంటే, అది కొత్త ఎంటిటీగా చేర్చబడుతుంది.

journal.window.entities.entity.delete.copy.again.many.any.of.them.your.journal.finds = వాటిలో మీ జర్నల్ తర్వాత మళ్ళీ కనుక్కునేది కొత్త ఎంటిటీగా చేర్చబడుతుంది.

journal.window.entities.entity.delete.copy.back.back = వెనుకకు

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.it.right =మరేదో దీన్ని ఇప్పుడే మారుస్తోంది. ఒక నిమిషం తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right = మరేదో దీన్ని ఇప్పుడు మారుస్తోంది, కాబట్టి ఇది తరలించబడలేదు. ఒక నిమిషం తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right.variant2 = మరేదో దీన్ని ఇప్పుడు మారుస్తోంది, కాబట్టి ఇది తుడిచివేయబడలేదు. ఒక నిమిషం తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.entities.entity.delete.copy.button.delete = తొలగించండి

journal.window.entities.entity.delete.copy.cancel.cancel = రద్దు చేయండి

journal.window.entities.entity.delete.copy.delete.delete = తొలగించండి

journal.window.entities.entity.delete.copy.details.its.details.and.version.history = వివరాలు, వెర్షన్ చరిత్ర

journal.window.entities.entity.delete.copy.done.done = పూర్తి

journal.window.entities.entity.delete.copy.erase.now.erase.now = ఇప్పుడు తుడిచివేయండి

journal.window.entities.entity.delete.copy.facet.one.its.place.and.notes.in.facet = 1 ఫాసెట్‌లో స్థానం, నోట్‌లు

journal.window.entities.entity.delete.copy.facet.unknown.its.place.and.notes.in.each = ప్రతి ఫాసెట్‌లో స్థానం, నోట్‌లు

journal.window.entities.entity.delete.copy.gone.it.s.no.longer.in.your = ఇది ఇక మీ జర్నల్‌లో లేదు.

journal.window.entities.entity.delete.copy.last.facet.your.journal.needs.at.least.one = మీ జర్నల్‌కు మ్యూట్ కాని ఫాసెట్ కనీసం ఒకటి కావాలి.

journal.window.entities.entity.delete.copy.lead.this.erases.the.entity.s.own = ఎంటిటీకి చెందిన ఇవి తుడిచివేయబడతాయి:

journal.window.entities.entity.delete.copy.lead.this.moves.the.entity.s.own = ఎంటిటీకి చెందిన ఇవి తరలించబడతాయి:

journal.window.entities.entity.delete.copy.move.to.trash.move.to.trash = ట్రాష్‌కు తరలించండి

journal.window.entities.entity.delete.copy.open.trash.open.trash = ట్రాష్ తెరవండి

journal.window.entities.entity.delete.copy.other.this.wasn.t.erased.try.again = ఇది తుడిచివేయబడలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.entity.delete.copy.other.this.wasn.t.moved.try.again = ఇది తరలించబడలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.entity.delete.copy.own.many.this.erases.each.one.s.own = ప్రతి ఎంటిటీ వివరాలు, వెర్షన్ చరిత్ర, ప్రతి ఫాసెట్‌లో దాని స్థానం, నోట్‌లు, వాటి గొంతుల గురించి మీ జర్నల్ ఉంచిన సమాచారం ఏదైనా ఉంటే అదీ తుడిచివేయబడతాయి.

journal.window.entities.entity.delete.copy.own.many.this.moves.each.one.s.own = ప్రతి ఎంటిటీ వివరాలు, వెర్షన్ చరిత్ర, ప్రతి ఫాసెట్‌లో దాని స్థానం, నోట్‌లు, వాటి గొంతుల గురించి మీ జర్నల్ ఉంచిన సమాచారం ఏదైనా ఉంటే అదీ తరలించబడతాయి.

journal.window.entities.entity.delete.copy.principal.this.is.you.so.it.can = ఇది మీరు; మీ సొంత ఎంటిటీని తొలగించలేం.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and = ఈ ఎంటిటీ ఇప్పుడు మీ జర్నల్‌ను వదిలి వెళ్తుంది, రీస్టోర్ చేయడం కుదరదు.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and.variant2 = ఈ ఎంటిటీ ఇప్పుడు మీ జర్నల్‌ను వదిలి ట్రాష్‌లో వేచి ఉంటుంది, తర్వాత తుడిచివేయబడుతుంది. అప్పటి వరకు మీరు దీన్ని రీస్టోర్ చేయవచ్చు.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and = అవి ఇప్పుడే మీ జర్నల్ నుంచి తొలగిపోతాయి. వాటిని రీస్టోర్ చేయలేరు.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and.variant2 = అవి ఇప్పుడు మీ జర్నల్‌ను వదిలి ట్రాష్‌లో వేచి ఉంటాయి, తర్వాత తుడిచివేయబడతాయి. అప్పటి వరకు ప్రతిదాన్ని రీస్టోర్ చేయవచ్చు.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its = ఎంటిటీల నమోదును మీ జర్నల్ అప్‌డేట్ చేయలేకపోయింది. ఏమీ తరలలేదు.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant2 = ఎంటిటీల నమోదును మీ జర్నల్ అప్‌డేట్ చేయలేకపోయింది. ఏమీ తుడిచివేయబడలేదు.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant3 = ఎంటిటీల నమోదును మీ జర్నల్ అప్‌డేట్ చేయలేకపోయింది, కాబట్టి ఇది తరలించబడలేదు.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant4 = ఎంటిటీల నమోదును మీ జర్నల్ అప్‌డేట్ చేయలేకపోయింది, కాబట్టి ఇది తుడిచివేయబడలేదు.

journal.window.entities.entity.delete.copy.recover.recover = రీస్టోర్ చేయండి

journal.window.entities.entity.delete.copy.select.all.page.select.all.on.this.page = ఈ పేజీలో అన్నీ ఎంచుకోండి

journal.window.entities.entity.delete.copy.select.all.select.all = అన్నీ ఎంచుకోండి

journal.window.entities.entity.delete.copy.select.select = ఎంచుకోండి

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in = మీ జర్నల్‌లోని ఇతర ట్రాన్స్‌క్రిప్ట్‌లు, సారాంశాలు, కార్యకలాపాలు తుడిచివేయబడవు. వాటిలో ఈ ఎంటిటీల ప్రస్తావన ఇంకా ఉండవచ్చు.

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in.variant2 = మీ జర్నల్‌లోని ఇతర ట్రాన్స్‌క్రిప్ట్‌లు, సారాంశాలు, కార్యకలాపాలు అలాగే ఉంటాయి. వాటిలో ఈ ఎంటిటీల ప్రస్తావన ఇంకా ఉండవచ్చు.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in = మీ జర్నల్‌లోని ఇతర ట్రాన్స్క్రిప్ట్‌లు, సారాంశాలు, కార్యకలాపాలు తుడిచివేయబడవు. వాటిలో ఈ పేరు ప్రస్తావన ఇంకా ఉండవచ్చు.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in.variant2 = మీ జర్నల్‌లోని ఇతర ట్రాన్స్క్రిప్ట్‌లు, సారాంశాలు, కార్యకలాపాలు అలాగే ఉంటాయి. వాటిలో ఈ పేరు ప్రస్తావన ఇంకా ఉండవచ్చు.

journal.window.entities.entity.delete.copy.voice.unknown.what.your.journal.keeps.about.its = సేవ్ చేసిన గొంతు, ఏదైనా ఉంటే

journal.window.entities.entity.delete.copy.voice.what.your.journal.keeps.about.its = సేవ్ చేసిన గొంతు

journal.window.entities.faces.chosen.alt = { $entity_name } ప్రొఫైల్ చిత్రం

journal.window.entities.faces.confirmed.lede = మీరు { $entity_name } కోసం ఈ ప్రొఫైల్ చిత్రం ఎంచుకున్నారు.

journal.window.entities.faces.dismissed.lede = ప్రొఫైల్ చిత్రం వద్దని మీరు ఎంచుకున్న పేరు: { $entity_name }. { $entity_name } కావచ్చని అనిపించే ఇతర ముఖాలు దొరికితే ఇక్కడ కనిపించవచ్చు.

journal.window.entities.faces.done.chosen = { $entity_name } కోసం ప్రొఫైల్ చిత్రం సేవ్ అయింది.

journal.window.entities.faces.done.dismissed = { $entity_name } కోసం ప్రొఫైల్ చిత్రం లేదు.

journal.window.entities.faces.done.rejected = సరే, అది { $entity_name } కాదు.

journal.window.entities.faces.face.alt = { $day } నాటి సమావేశం నుండి ఒక ముఖం, అది { $entity_name } కావచ్చు

journal.window.entities.faces.facet.hint = { $entity_name } కోసం ప్రొఫైల్ చిత్రం ఎంచుకోండి

journal.window.entities.faces.from.day = { $day } నాటి సమావేశం నుండి

journal.window.entities.faces.from.photo.day = { $day } నాటి ఫోటో నుండి

journal.window.entities.faces.meeting.alt.photos = { $day } నాటి సమావేశం నుండి ప్రొఫైల్ చిత్రం. అది { $entity_name } అయి ఉండవచ్చు

journal.window.entities.faces.not.them = { $entity_name } కాదు

journal.window.entities.faces.photo.alt = { $day } నాటి ఫోటో నుండి ప్రొఫైల్ చిత్రం. అది { $entity_name } అయి ఉండవచ్చు

journal.window.entities.faces.possible.lede = మీ సమావేశాల నుండి ఈ ముఖాలు { $entity_name } కావచ్చు. మీరు ఒకదాన్ని ఎంచుకునే వరకు ఏదీ వాడబడదు.

journal.window.entities.faces.possible.lede.photos = మీ సమావేశాలు లేదా ఫోటోల నుండి వచ్చిన ఈ ప్రొఫైల్ చిత్రాలు { $entity_name }వి అయి ఉండవచ్చు. మీరు ఒకటి ఎంచుకునే వరకు ఏదీ వాడబడదు.

journal.window.entities.faces.possible.title = { $entity_name } కోసం ప్రొఫైల్ చిత్రం ఎంచుకోండి

journal.window.entities.faces.suggested.title = ఇది { $entity_name } అవునా?

journal.window.entities.faces.unconfirmed.alt = ఒక సమావేశం నుండి ఒక ముఖం, అది { $entity_name } కావచ్చు, నిర్ధారణ కాలేదు

journal.window.entities.faces.unconfirmed.alt.photos = సమావేశం లేదా ఫోటో నుండి వచ్చిన ప్రొఫైల్ చిత్రం. అది { $entity_name } అయి ఉండవచ్చు. నిర్ధారణ కాలేదు

journal.window.entities.facet.detach.confirm = { $entity_name } పేరును { $facet_name } ఫాసెట్ నుండి మినహాయించాలా? మీ జర్నల్ నుండి ఏదీ బయటకు వెళ్ళదు, ఎప్పుడైనా మళ్ళీ చేర్చవచ్చు.

journal.window.entities.facet.detach.confirm.many = { $total_quantity ->
        [one] { $total } ఎంటిటీని { $facet_name } ఫాసెట్ నుండి మినహాయించాలా? మీ జర్నల్ నుండి ఏదీ బయటకు వెళ్ళదు, ఆ పేరును ఎప్పుడైనా మళ్ళీ చేర్చవచ్చు.
        *[other] { $total } ఎంటిటీలను { $facet_name } ఫాసెట్ నుండి మినహాయించాలా? మీ జర్నల్ నుండి ఏదీ బయటకు వెళ్ళదు, వాటిని ఎప్పుడైనా మళ్ళీ చేర్చవచ్చు.
    }

journal.window.entities.facet.detach.done = { $facet_name } ఫాసెట్ నుండి మినహాయించబడింది. { $entity_name } ఇంకా మీ జర్నల్‌లో ఉంది.

journal.window.entities.facet.detach.set.done = { $total_quantity ->
        [one] { $total } ఎంటిటీని { $facet_name } ఫాసెట్ నుండి మినహాయించాం. మీ జర్నల్ నుండి ఏదీ బయటకు వెళ్ళలేదు.
        *[other] { $total } ఎంటిటీలను { $facet_name } ఫాసెట్ నుండి మినహాయించాం. మీ జర్నల్ నుండి ఏదీ బయటకు వెళ్ళలేదు.
    }

journal.window.entities.facet.detach.set.none = { $facet_name } ఫాసెట్ నుండి వేటినీ మినహాయించలేకపోయింది.

journal.window.entities.facet.detach.set.part = { $total_quantity ->
        [one] { $facet_name } ఫాసెట్ నుండి మొత్తం { $total } ఎంటిటీలో { $done } మినహాయించాం.
        *[other] { $facet_name } ఫాసెట్ నుండి మొత్తం { $total } ఎంటిటీలలో { $done } మినహాయించాం.
    }

journal.window.entities.facet.detach.set.still =
    { $remaining_quantity ->
            [one] { $remaining } మారలేదు, ఇంకా ఎంచుకోబడి ఉంది. మళ్ళీ ప్రయత్నించవచ్చు.
            *[other] { $remaining } మారలేదు, ఇంకా ఎంచుకోబడి ఉన్నాయి. మళ్ళీ ప్రయత్నించవచ్చు.
        }

journal.window.entities.facet.empty.heading = { $facet_name } లో ఇంకా ఏమీ లేదు.

journal.window.entities.facet.membership.list = { $leading_facets } లో, { $final_facet } లో

journal.window.entities.facet.membership.single = { $facet_name } లో

journal.window.entities.field.label.alternative.names.akas = ప్రత్యామ్నాయ పేర్లు (అలియాస్‌లు)

journal.window.entities.field.label.description = వివరణ

journal.window.entities.field.label.name = పేరు

journal.window.entities.field.label.type = రకం

journal.window.entities.field.placeholder.alias1.alias2.alias3 = అలియాస్1, అలియాస్2, అలియాస్3

journal.window.entities.field.placeholder.e.g.lead.engineer.on.the = ఉదా., ప్రాజెక్ట్‌లో ప్రధాన ఇంజనీర్, అమ్మకాలకు ప్రధాన సంప్రదింపు…

journal.window.entities.field.placeholder.enter.description = వివరణ ఇవ్వండి…

journal.window.entities.field.placeholder.search.entities = ఎంటిటీలు వెతకండి…

journal.window.entities.field.placeholder.type.a.name.to.find.it = కనుక్కోవడానికి పేరు టైప్ చేయండి

journal.window.entities.folder.all = అన్నీ

journal.window.entities.folder.companies = సంస్థలు

journal.window.entities.folder.duplicates = నకళ్లు కావచ్చు

journal.window.entities.folder.hidden = దాచినవి

journal.window.entities.folder.other = ఇతరాలు

journal.window.entities.folder.people = వ్యక్తులు

journal.window.entities.folder.projects = ప్రాజెక్ట్‌లు

journal.window.entities.folder.places = ప్రదేశాలు

journal.window.entities.places.folder.note = మీ జర్నల్‌లో కనిపించిన ప్రదేశాలు, మీరు అక్కడ ఉన్నా లేకపోయినా.

journal.window.entities.connections.came.up.word = అవే ఎంట్రీలలో

journal.window.entities.connections.came.up.you = మీరు ఉన్న ఎంట్రీలలోనే

journal.window.entities.connections.came.up.disclosure = { $names_quantity ->
    [one] అవే ఎంట్రీలలో కనిపించిన పేరు: { $names }
   *[other] అవే ఎంట్రీలలో కనిపించిన పేర్లు: { $names }
}

journal.window.entities.folder.tools = టూల్స్

journal.window.entities.heading.couldn.t.load.entities = ఎంటిటీలు లోడ్ చేయలేకపోయింది

journal.window.entities.heading.that.search.couldn.t.be.run = ఆ శోధన నడపలేకపోయింది

journal.window.entities.heading.this.entity.couldn.t.be.loaded = ఈ ఎంటిటీని లోడ్ చేయలేకపోయింది

journal.window.entities.hide.already.absent.count = { $existing_quantity ->
    [one] 1 ఇప్పటికే దాచబడింది లేదా పోయింది.
   *[other] { $existing } ఇప్పటికే దాచబడ్డాయి లేదా పోయాయి.
}

journal.window.entities.hide.detail.action.help = { $action_start }దాచండి{ $action_end } { $description_start }ఈ ఎంటిటీని దాచిన వాటి జాబితాకు తరలిస్తుంది. అక్కడ మళ్ళీ చూపవచ్చు. సేవ్ చేసిన నోట్‌లు, ఫాసెట్‌లలో ఆ పేరుతో గుర్తించినవి శోధనలో కనిపించవు. కనెక్ట్ అయిన ఏజెంట్‌లకు అవి అందవు.{ $description_end }

journal.window.entities.hide.done.count = { $hidden_quantity ->
    [one] 1 ఎంటిటీ దాచబడింది.
   *[other] { $hidden } ఎంటిటీలు దాచబడ్డాయి.
}

journal.window.entities.hide.partial = { $remaining_quantity ->
    [one] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $hidden_quantity ->
        [one] { $hidden } దాచబడింది
       *[other] { $hidden } దాచబడ్డాయి
    }. మిగిలినది దాచబడలేదు.
   *[other] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $hidden_quantity ->
        [one] { $hidden } దాచబడింది
       *[other] { $hidden } దాచబడ్డాయి
    }. మిగిలినవి దాచబడలేదు.
}

journal.window.entities.hide.paused.records = { $records_quantity ->
    [one] దాచడం పాజ్ అయి ఉంది: మీ జర్నల్‌లోని ఒక నమోదును చదవలేకపోయింది ({ $paths }).
   *[other] దాచడం పాజ్ అయి ఉంది: మీ జర్నల్‌లోని { $records } నమోదులను చదవలేకపోయింది ({ $paths }).
}

journal.window.entities.hide.progress = { $done_quantity ->
    [one] దాస్తోంది… { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $done }
   *[other] దాస్తోంది… { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $done }
}

journal.window.entities.hide.record.error = వాటిని దాచలేకపోయింది: మీ జర్నల్‌లోని ఒక నమోదును చదవలేకపోయింది ({ $record_detail }).

journal.window.entities.hide.selection.count = { $selected_quantity ->
    [one] { $selected } దాచండి
   *[other] { $selected } దాచండి
}

journal.window.entities.hide.selection.progress = { $done_quantity ->
    [one] దాస్తోంది… { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $done }
   *[other] దాస్తోంది… { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $done }
}

journal.window.entities.hide.undo.done = { $restored_quantity ->
    [one] 1 ఎంటిటీ తిరిగి పెట్టబడింది.
   *[other] { $restored } ఎంటిటీలు తిరిగి పెట్టబడ్డాయి.
}

journal.window.entities.hide.undo.partial = { $failed_quantity ->
        [one] { $total_quantity ->
        [one] { $total }
        *[other] { $total }
    } లో { $restored_quantity ->
        [one] { $restored } తిరిగి పెట్టబడింది
        *[other] { $restored } తిరిగి పెట్టబడ్డాయి
    }. 1 తిరిగి పెట్టలేకపోయింది, అది ఇంకా దాచిన వాటి జాబితాలో ఉంది.
        *[other] { $total_quantity ->
        [one] { $total }
        *[other] { $total }
    } లో { $restored_quantity ->
        [one] { $restored } తిరిగి పెట్టబడింది
        *[other] { $restored } తిరిగి పెట్టబడ్డాయి
    }. { $failed } తిరిగి పెట్టలేకపోయింది; అవి ఇంకా దాచిన వాటి జాబితాలో ఉన్నాయి.
    }

journal.window.entities.hide.undo.progress = { $restored_quantity ->
    [one] తిరిగి పెడుతోంది… { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $restored }
   *[other] తిరిగి పెడుతోంది… { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $restored }
}

journal.window.entities.hide.undo.records.missing.one.entity = { $records_quantity ->
        [one] కొన్ని ఫాసెట్‌లు తిరిగి వచ్చి ఉండకపోవచ్చు: మీ జర్నల్‌లోని ఒక నమోదును చదవలేకపోయింది ({ $paths }).
        *[other] కొన్ని ఫాసెట్‌లు తిరిగి వచ్చి ఉండకపోవచ్చు: మీ జర్నల్‌లోని { $records } నమోదులను చదవలేకపోయింది ({ $paths }).
    }

journal.window.entities.hide.undo.records.missing.several.entities = { $records_quantity ->
    [one] ఫాసెట్‌లు అన్నీ లేకుండా కొన్ని తిరిగి వచ్చి ఉండవచ్చు: మీ జర్నల్‌లోని ఒక నమోదును చదవలేకపోయింది ({ $paths }).
   *[other] ఫాసెట్‌లు అన్నీ లేకుండా కొన్ని తిరిగి వచ్చి ఉండవచ్చు: మీ జర్నల్‌లోని { $records } నమోదులను చదవలేకపోయింది ({ $paths }).
}

journal.window.entities.hide.undo.stopped = { $restored_quantity ->
    [one] అన్‌డూ { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $restored } తిరిగి పెట్టాక ఆగింది. మిగిలినవి ఇంకా దాచిన వాటి జాబితాలో ఉన్నాయి.
   *[other] అన్‌డూ { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $restored } తిరిగి పెట్టాక ఆగింది. మిగిలినవి ఇంకా దాచిన వాటి జాబితాలో ఉన్నాయి.
}

journal.window.entities.link.label.back.to.entities = ← ఎంటిటీలకు వెనుకకు

journal.window.entities.link.label.edit = సవరించండి

journal.window.entities.link.label.in.all.facets = ఫాసెట్‌లన్నిటిలో →

journal.window.entities.list.heading.facet = { $facet_name } లో ఎంటిటీలు

journal.window.entities.list.last.mentioned.short.day = చివరిసారి ప్రస్తావన { $day }

journal.window.entities.list.page.range = { $total } లో { $first }–{ $last }

journal.window.entities.list.results.count = { $matched_quantity ->
    [one] { $total_quantity ->
        [one] { $total } ఎంటిటీలో
       *[other] { $total } ఎంటిటీలలో
    } { $matched }
   *[other] { $total_quantity ->
        [one] { $total } ఎంటిటీలో
       *[other] { $total } ఎంటిటీలలో
    } { $matched }
}

journal.window.entities.list.select.all.count = { $total_quantity ->
    [one] అన్నీ ఎంచుకోండి ({ $total })
   *[other] అన్నీ ఎంచుకోండి ({ $total })
}

journal.window.entities.list.selected.count = { $selected_quantity ->
    [one] మొత్తం { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $selected } ఎంచుకున్నారు
   *[other] మొత్తం { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $selected } ఎంచుకున్నారు
}

journal.window.entities.list.sort.name = పేరు ప్రకారం

journal.window.entities.list.sort.recent = ఇటీవలి

journal.window.entities.list.sort.type = రకం ప్రకారం

journal.window.entities.merge.confirm.none = జత చేయండి

journal.window.entities.merge.confirm.selection = { $selected_quantity ->
    [one] { $selected } జత చేయండి
   *[other] { $selected } జత చేయండి
}

journal.window.entities.merge.evidence.meeting.photos = సమావేశాల ఫోటోలను బట్టి ఇవి ఒకే వ్యక్తివి కావచ్చని తెలుస్తోంది.

journal.window.entities.merge.evidence.name.variant = రెండు పేర్లు పోలి ఉన్నాయి

journal.window.entities.merge.evidence.same.email = రెండింటికీ ఒకే ఈమెయిల్ చిరునామా ఉంది

journal.window.entities.merge.evidence.shared.alias = రెండింటినీ ఒకే పేరుతో పిలుస్తారు

journal.window.entities.merge.keep.done = { $total_quantity ->
    [one] 1 జత వేరుగా ఉంచబడింది.
   *[other] { $total } జతలు వేరుగా ఉంచబడ్డాయి.
}

journal.window.entities.merge.keep.none = వేరుగా ఉంచండి

journal.window.entities.merge.keep.partial = { $failed_quantity ->
    [one] { $total_quantity ->
        [one] { $total } జతలో
       *[other] { $total } జతలలో
    } { $processed_quantity ->
        [one] { $processed } వేరుగా ఉంచబడింది
       *[other] { $processed } వేరుగా ఉంచబడ్డాయి
    }. 1 ఇంకా జాబితాలో ఉంది.
   *[other] { $total_quantity ->
        [one] { $total } జతలో
       *[other] { $total } జతలలో
    } { $processed_quantity ->
        [one] { $processed } వేరుగా ఉంచబడింది
       *[other] { $processed } వేరుగా ఉంచబడ్డాయి
    }. { $failed } ఇంకా జాబితాలో ఉన్నాయి.
}

journal.window.entities.merge.keep.selection = { $selected_quantity ->
    [one] { $selected } వేరుగా ఉంచండి
   *[other] { $selected } వేరుగా ఉంచండి
}

journal.window.entities.merge.merge.done = { $total_quantity ->
    [one] జత చేయడం పూర్తయింది: 1 జత.
   *[other] జత చేయడం పూర్తయింది: { $total } జతలు.
}

journal.window.entities.merge.merge.partial = { $failed_quantity ->
    [one] { $total_quantity ->
        [one] { $total } జతలో
       *[other] { $total } జతలలో
    } { $processed_quantity ->
        [one] { $processed } జత చేయబడింది
       *[other] { $processed } జత చేయబడ్డాయి
    }. 1 జత చేయలేకపోయింది.
   *[other] { $total_quantity ->
        [one] { $total } జతలో
       *[other] { $total } జతలలో
    } { $processed_quantity ->
        [one] { $processed } జత చేయబడింది
       *[other] { $processed } జత చేయబడ్డాయి
    }. { $failed } జత చేయలేకపోయింది.
}

journal.window.entities.merge.pair.confirm.aria = { $pairs_quantity ->
    [one] 1 జతను జత చేయాలా?
   *[other] { $pairs } జతలను జత చేయాలా?
}

journal.window.entities.merge.pair.confirm.heading = { $pairs_quantity ->
    [one] 1 జతను జత చేయాలా?
   *[other] { $pairs } జతలను జత చేయాలా?
}

journal.window.entities.merge.preview.direction = { $source_name } { $target_name } లోకి జత అవుతుంది

journal.window.entities.merge.preview.direction.keep.aka = { $source_name } అనేది { $target_name }లో జత అవుతుంది · "{ $source_name }" మరో పేరుగా ఉంటుంది

journal.window.entities.merge.preview.failed = జత ప్రివ్యూను లోడ్ చేయలేకపోయింది. ఏమీ మారలేదు.

journal.window.entities.merge.progress = { $done_quantity ->
    [one] జత చేస్తోంది… { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $done }
   *[other] జత చేస్తోంది… { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $done }
}

journal.window.entities.merge.progress.initial = { $total_quantity ->
    [one] జత చేస్తోంది… { $total } లో 0
   *[other] జత చేస్తోంది… { $total } లో 0
}

journal.window.entities.merge.unmerged.pair.count = { $pairs_quantity ->
    [one] మరో 1 జత జత చేయకుండా జాబితా నుండి వెళ్తుంది: అందులో పైన మరొక ఎంటిటీలో కలిసిపోయిన ఎంటిటీ ఉంది.
   *[other] మరో { $pairs } జతలు జత చేయకుండా జాబితా నుండి వెళ్తాయి: ప్రతిదాంట్లో పైన మరొక ఎంటిటీలో కలిసిపోయిన ఎంటిటీ ఉంది.
}

journal.window.entities.message.it.may.already.be.back.in = ఇది ఇప్పటికే మీ జర్నల్‌లోకి తిరిగి వచ్చి ఉండవచ్చు. సరిచూడటానికి మళ్ళీ లోడ్ చేయండి.

journal.window.entities.message.it.may.already.be.erased.reload = ఇది ఇప్పటికే తుడిచివేయబడి ఉండవచ్చు. సరిచూడటానికి మళ్ళీ లోడ్ చేయండి.

journal.window.entities.message.it.may.already.be.in.the = ఇది ఇప్పటికే ట్రాష్‌లో ఉండవచ్చు. సరిచూడటానికి మళ్ళీ లోడ్ చేయండి.

journal.window.entities.message.it.s.back.in.your.journal = మీ జర్నల్‌లో తిరిగి ఉంది.

journal.window.entities.message.it.s.in.the.trash.you = ఇది ట్రాష్‌లో ఉంది. అక్కడి నుండి మళ్ళీ ప్రయత్నించవచ్చు.

journal.window.entities.message.it.s.still.in.the.trash = ఇంకా ట్రాష్‌లో ఉంది. అక్కడి నుండి మళ్ళీ ప్రయత్నించవచ్చు.

journal.window.entities.message.it.s.still.in.your.journal = ఇంకా మీ జర్నల్‌లో ఉంది.

journal.window.entities.message.they.may.already.be.back.in = అవి ఇప్పటికే మీ జర్నల్‌లోకి తిరిగి వచ్చి ఉండవచ్చు. సరిచూడడానికి మళ్ళీ లోడ్ చేయండి.

journal.window.entities.message.they.may.already.be.erased.reload = అవి ఇప్పటికే తుడిచివేయబడి ఉండవచ్చు. సరిచూడడానికి మళ్ళీ లోడ్ చేయండి.

journal.window.entities.message.they.may.already.be.in.the = అవి ఇప్పటికే ట్రాష్‌లో ఉండవచ్చు. సరిచూడడానికి మళ్ళీ లోడ్ చేయండి.

journal.window.entities.message.they.re.back.in.your.journal = అవి మీ జర్నల్‌లోకి తిరిగి వచ్చాయి.

journal.window.entities.message.they.re.still.in.the.trash = అవి ఇంకా ట్రాష్‌లో ఉన్నాయి. అక్కడి నుండి మళ్ళీ ప్రయత్నించవచ్చు.

journal.window.entities.notes.count = { $notes_quantity ->
    [one] 1 నోట్
   *[other] { $notes } నోట్‌లు
}

journal.window.entities.notes.none = నోట్‌లు లేవు

journal.window.entities.observation.coverage = { $observations_quantity ->
    [one] { $days_quantity ->
        [one] { $days } రోజులో
       *[other] { $days } రోజుల్లో
    } { $observations } నోట్
   *[other] { $days_quantity ->
        [one] { $days } రోజులో
       *[other] { $days } రోజుల్లో
    } { $observations } నోట్‌లు
    }

journal.window.entities.observation.disclosure = { $visible_quantity ->
    [one] { $total_quantity ->
        [one] { $total } నోట్‌లో
       *[other] { $total } నోట్‌లలో
    } ఇటీవలి { $visible } చూపిస్తోంది
   *[other] { $total_quantity ->
        [one] { $total } నోట్‌లో
       *[other] { $total } నోట్‌లలో
    } ఇటీవలి { $visible } చూపిస్తోంది
    }

journal.window.entities.observation.grid.count = { $quantity ->
    [one] 1 నోట్
   *[other] { $count } నోట్‌లు
    }

journal.window.entities.observation.latest.day = ఇటీవలి రోజు: { $day }

journal.window.entities.observation.none.with.entity = { $entity_name } గురించి ఇక్కడ ఇంకా నోట్‌లు లేవు.

journal.window.entities.observation.range = { $start_day } – { $end_day }

journal.window.entities.observation.show.all = { $observations_quantity ->
    [one] { $observations } నోట్ చూపండి
   *[other] అన్ని { $observations } నోట్‌లను చూపండి
    }

journal.window.entities.response.type.choices = { $choices } లేదా { $last } ఎంచుకోండి.

journal.window.entities.response.alias.conflict = అలియాస్ '{ $alias }' ఇప్పటికే ఉన్న ఎంటిటీకి సరిపోతోంది: '{ $conflicting_name }'.

journal.window.entities.response.alias.conflict.rename = అలియాస్ '{ $alias }' ఇప్పటికే ఉన్న ఎంటిటీకి సరిపోతోంది: '{ $conflicting_name }'

journal.window.entities.response.ambiguity.dismiss.status = స్థితి { $ambiguity_status } ఉన్న అస్పష్టతను వదిలివేయలేం

journal.window.entities.response.ambiguity.file.corrupt = అస్పష్టతల ఫైల్ { $file_path } లో ఒక వరుస దెబ్బతింది

journal.window.entities.response.candidate.facet.already.exists = ఫాసెట్ '{ $facet }' ఇప్పటికే ఉంది

journal.window.entities.response.candidate.facet.candidate.accept.failed = అభ్యర్థిని అంగీకరించలేకపోయింది

journal.window.entities.response.candidate.facet.candidate.dismiss.failed = అభ్యర్థిని వదిలివేయలేకపోయింది

journal.window.entities.response.candidate.facet.candidate.read.failed = అభ్యర్థిని చదవలేకపోయింది

journal.window.entities.response.candidate.facet.facet.creation.failed = ఫాసెట్‌ను సృష్టించలేకపోయింది

journal.window.entities.response.candidate.facet.facet.lookup.failed = ఫాసెట్ కోసం వెతకడం సాధ్యం కాలేదు

journal.window.entities.response.candidate.facet.slug.invalid = ఫాసెట్ పేరు '{ $facet }' చెల్లదు: అంతా చిన్న అక్షరాలే అయి ఉండాలి, అక్షరంతో మొదలవ్వాలి, అక్షరాలు, అంకెలు, హైఫన్‌లు లేదా అండర్‌స్కోర్‌లు మాత్రమే ఉండాలి

journal.window.entities.response.candidate.not.found = అభ్యర్థి దొరకలేదు

journal.window.entities.response.candidate.record.missing = జత అభ్యర్థికి సరిపోయే క్రియాశీల నమోదు లేదు

journal.window.entities.response.candidate.status.accept = స్థితి{ $slot1 }{ $status } ఉన్న అభ్యర్థిని అంగీకరించలేం

journal.window.entities.response.candidate.status.dismiss = స్థితి{ $slot1 }{ $status } ఉన్న అభ్యర్థిని వదిలివేయలేం

journal.window.entities.response.candidate.status.preview = స్థితి{ $slot1 }{ $status } ఉన్న అభ్యర్థి ప్రివ్యూ చూడలేం

journal.window.entities.response.delete.refusal.ambiguities.unreadable = మీ జర్నల్ అస్పష్టత నమోదులను చదవలేకపోయింది

journal.window.entities.response.delete.refusal.bad.request = తొలగింపు అభ్యర్థనను చదవలేకపోయింది

journal.window.entities.response.delete.refusal.busy = మీ జర్నల్ బిజీగా ఉంది. కాసేపటికి మళ్ళీ ప్రయత్నించండి

journal.window.entities.response.delete.refusal.failed = మీ జర్నల్ దీన్ని ట్రాష్‌కు తరలించలేకపోయింది

journal.window.entities.response.delete.refusal.gone = ఆ ఎంటిటీ మీ జర్నల్‌లో లేదు

journal.window.entities.response.delete.refusal.link.unreadable = ఒక ఫాసెట్ లింక్‌ను చదవలేకపోయింది

journal.window.entities.response.delete.refusal.principal = మిమ్మల్ని మీరు తొలగించలేరు

journal.window.entities.response.delete.refusal.record.damaged = తొలగించిన ఎంటిటీల నమోదును మీ జర్నల్ అప్‌డేట్ చేయలేకపోయింది

journal.window.entities.response.detail.access.denied = యాక్సెస్ నిరాకరించబడింది

journal.window.entities.response.detail.after.id.and.offset.cannot.be.used.together = { $slot1 }, offset రెండింటినీ ఒకేసారి వాడలేం

journal.window.entities.response.detail.after.id.must.be.a.non.negative.integer = { $slot1 } 0 కంటే తక్కువ కాని పూర్ణాంకం అయి ఉండాలి

journal.window.entities.response.detail.aka.is.required = అలియాస్ అవసరం

journal.window.entities.response.detail.ambiguity.dismiss.failed = అస్పష్టతను వదిలివేయలేకపోయింది

journal.window.entities.response.detail.ambiguity.id.is.required = { $slot1 } అవసరం

journal.window.entities.response.detail.ambiguity.not.found = అస్పష్టత దొరకలేదు

journal.window.entities.response.detail.ambiguity.read.failed = అస్పష్టతను చదవలేకపోయింది

journal.window.entities.response.detail.ambiguity.resolve.failed = అస్పష్టతను పరిష్కరించలేకపోయింది

journal.window.entities.response.detail.batch.block.failed = బ్యాచ్ బ్లాక్ సాధ్యం కాలేదు

journal.window.entities.response.detail.batch.unblock.failed = బ్యాచ్ బ్లాక్ తీసివేయడం సాధ్యం కాలేదు

journal.window.entities.response.detail.body.is.not.valid.json = బాడీ చెల్లుబాటు అయ్యే { $slot1 } కాదు

journal.window.entities.response.detail.body.must.be.a.json.object = బాడీ { $slot1 } ఆబ్జెక్ట్ అయి ఉండాలి

journal.window.entities.response.detail.candidate.read.failed = అభ్యర్థిని చదవలేకపోయింది

journal.window.entities.response.detail.content.is.required = కంటెంట్ అవసరం

journal.window.entities.response.detail.couldn.t.hide.entity = ఎంటిటీని దాచలేకపోయింది

journal.window.entities.response.detail.couldn.t.unhide.entity = ఎంటిటీని మళ్ళీ చూపలేకపోయింది

journal.window.entities.response.detail.day.is.required = రోజు అవసరం

journal.window.entities.response.detail.description.is.required = వివరణ అవసరం

journal.window.entities.response.detail.detected.entity.activity.is.unavailable = గుర్తించిన ఎంటిటీ కార్యకలాపం అందుబాటులో లేదు

journal.window.entities.response.detail.detected.entity.not.found = గుర్తించిన ఎంటిటీ దొరకలేదు

journal.window.entities.response.detail.detected.entity.save.failed = గుర్తించిన ఎంటిటీని సేవ్ చేయలేకపోయింది

journal.window.entities.response.detail.detected.entity.update.failed = గుర్తించిన ఎంటిటీని అప్‌డేట్ చేయలేకపోయింది

journal.window.entities.response.detail.detected.read.failed = గుర్తించిన ఎంటిటీలను చదవలేకపోయింది

journal.window.entities.response.detail.detections.can.t.be.shown.here.which.names.are = గుర్తించినవి ఇక్కడ చూపలేం: ఏ పేర్లు దాచారో చదవలేకపోయింది

journal.window.entities.response.detail.entity.alias.update.failed = ఎంటిటీ అలియాస్‌ను అప్‌డేట్ చేయలేకపోయింది

journal.window.entities.response.detail.entity.already.exists = ఎంటిటీ ఇప్పటికే ఉంది

journal.window.entities.response.detail.entity.already.exists.in.destination.facet.use.merge.to = గమ్యమైన ఫాసెట్‌లో ఎంటిటీ ఇప్పటికే ఉంది. జత చేయడానికి { $slot1 } వాడండి.

journal.window.entities.response.detail.entity.busy = ఎంటిటీ బిజీగా ఉంది

journal.window.entities.response.detail.entity.create.failed = ఎంటిటీని సృష్టించలేకపోయింది

journal.window.entities.response.detail.entity.data.directory.not.found.in.source.facet = మూలం ఫాసెట్‌లో ఎంటిటీ డేటా డైరెక్టరీ దొరకలేదు.

journal.window.entities.response.detail.entity.description.update.failed = ఎంటిటీ వివరణను అప్‌డేట్ చేయలేకపోయింది

journal.window.entities.response.detail.entity.detach.failed = ఈ ఎంటిటీని మినహాయించలేకపోయింది

journal.window.entities.response.detail.entity.hidden = ఎంటిటీ దాచబడింది

journal.window.entities.response.detail.entity.id.is.required = { $slot1 } అవసరం

journal.window.entities.response.detail.entity.is.required = ఎంటిటీ అవసరం

journal.window.entities.response.detail.entity.move.failed = ఎంటిటీని తరలించలేకపోయింది

journal.window.entities.response.detail.entity.name.is.invalid = ఎంటిటీ పేరు చెల్లదు

journal.window.entities.response.detail.entity.not.found = ఎంటిటీ దొరకలేదు

journal.window.entities.response.detail.entity.not.found.in.facet = ఫాసెట్‌లో ఎంటిటీ దొరకలేదు

journal.window.entities.response.detail.entity.not.found.variant2 = ఎంటిటీ దొరకలేదు

journal.window.entities.response.detail.entity.read.failed = ఎంటిటీని చదవలేకపోయింది

journal.window.entities.response.detail.entity.restore.failed = ఎంటిటీని రీస్టోర్ చేయలేకపోయింది

journal.window.entities.response.detail.entity.search.index.is.busy = ఎంటిటీ శోధన ఇండెక్స్ బిజీగా ఉంది

journal.window.entities.response.detail.entity.search.index.is.stale = ఎంటిటీ శోధన ఇండెక్స్ పాతబడింది

journal.window.entities.response.detail.entity.search.index.is.unavailable = ఎంటిటీ శోధన ఇండెక్స్ అందుబాటులో లేదు

journal.window.entities.response.detail.entity.update.failed = ఎంటిటీని అప్‌డేట్ చేయలేకపోయింది

journal.window.entities.response.detail.entity.with.this.name.already.exists.in.facet = ఈ పేరుతో ఎంటిటీ ఫాసెట్‌లో ఇప్పటికే ఉంది

journal.window.entities.response.detail.evidence.is.required = ఆధారం అవసరం

journal.window.entities.response.detail.exclude.name.is.required = { $slot1 } అవసరం

journal.window.entities.response.detail.facet.is.required = ఫాసెట్ అవసరం

journal.window.entities.response.detail.facet.not.found = ఫాసెట్ దొరకలేదు

journal.window.entities.response.detail.facet.read.failed = ఫాసెట్‌ను చదవలేకపోయింది

journal.window.entities.response.detail.from.facet.is.required = { $slot1 } అవసరం

journal.window.entities.response.detail.grid.read.failed = గ్రిడ్‌ను చదవలేకపోయింది

journal.window.entities.response.detail.group.resolve.failed = సమూహాన్ని పరిష్కరించలేకపోయింది

journal.window.entities.response.detail.hidden.must.be.include.exclude.or.only = { $slot1 } { $slot2 }, { $slot3 } లేదా { $slot4 } అయి ఉండాలి

journal.window.entities.response.detail.history.read.failed = చరిత్రను చదవలేకపోయింది

journal.window.entities.response.detail.history.version.was.not.found = చరిత్ర వెర్షన్ దొరకలేదు

journal.window.entities.response.detail.ids.elements.must.be.strings = ids అంశాలు స్ట్రింగ్‌లు అయి ఉండాలి

journal.window.entities.response.detail.ids.is.required = ids అవసరం

journal.window.entities.response.detail.ids.must.be.an.array = ids అర్రే అయి ఉండాలి

journal.window.entities.response.detail.index.plate.task.failed = ఇండెక్స్ పని పూర్తి కాలేదు

journal.window.entities.response.detail.invalid.detected.entity = గుర్తించిన ఎంటిటీ చెల్లదు

journal.window.entities.response.detail.invalid.target.kind = టార్గెట్ రకం చెల్లదు

journal.window.entities.response.detail.journal.read.failed = జర్నల్‌ను చదవలేకపోయింది

journal.window.entities.response.detail.limit.bounded.two.hundred = పరిమితి 0 నుండి 200 మధ్య ఉండాలి

journal.window.entities.response.detail.limit.is.required = పరిమితి అవసరం

journal.window.entities.response.detail.limit.must.be.an.integer = పరిమితి పూర్ణాంకం అయి ఉండాలి

journal.window.entities.response.detail.member.ids.is.required = { $slot1 } అవసరం

journal.window.entities.response.detail.member.ids.must.contain.only.strings = { $slot1 } లో స్ట్రింగ్‌లు మాత్రమే ఉండాలి

journal.window.entities.response.detail.member.ids.must.not.be.empty = { $slot1 } ఖాళీగా ఉండకూడదు

journal.window.entities.response.detail.merge.candidate.accept.failed = జత అభ్యర్థిని అంగీకరించడం విఫలమైంది

journal.window.entities.response.detail.merge.candidate.dismiss.failed = జత అభ్యర్థిని వదిలివేయడం విఫలమైంది

journal.window.entities.response.detail.merge.candidate.record.failed = జత అభ్యర్థి నమోదు విఫలమైంది

journal.window.entities.response.detail.merge.commit.failed = జతను వర్తింపజేయలేకపోయింది

journal.window.entities.response.detail.merge.preview.failed = జత ప్రివ్యూ విఫలమైంది

journal.window.entities.response.detail.missing.name.key = { $slot1 } లేదు

journal.window.entities.response.detail.name.is.required = పేరు అవసరం

journal.window.entities.response.detail.no.data.provided = డేటా ఇవ్వలేదు

journal.window.entities.response.detail.observation.content.cannot.be.empty = పరిశీలనలోని విషయం ఖాళీగా ఉండకూడదు

journal.window.entities.response.detail.observation.entity.lookup.failed = పరిశీలనకు సంబంధించిన ఎంటిటీ దొరకలేదు

journal.window.entities.response.detail.offset.must.be.a.non.negative.integer = ఆఫ్‌సెట్ సున్నా లేదా ధన పూర్ణాంకం కావాలి

journal.window.entities.response.detail.offset.must.not.be.negative = ఆఫ్‌సెట్ సున్నా కంటే తక్కువ ఉండకూడదు

journal.window.entities.response.detail.old.name.and.new.name.are.required = { $slot1 } మరియు { $slot2 } అవసరం

journal.window.entities.response.detail.operation.is.required = ఆపరేషన్ అవసరం

journal.window.entities.response.detail.operation.must.be.a.string = ఆపరేషన్ స్ట్రింగ్ అయి ఉండాలి

journal.window.entities.response.detail.recorded.entity.choice.is.absent.from.this.facet = ఎంచుకున్న ఎంటిటీ ఈ ఫాసెట్‌లో లేదు

journal.window.entities.response.detail.recorded.entity.choice.is.hidden = ఎంచుకున్న ఎంటిటీ దాచబడింది

journal.window.entities.response.detail.request.body.could.not.be.read = అభ్యర్థనలోని డేటాను చదవడం సాధ్యం కాలేదు

journal.window.entities.response.detail.resolution.task.failed = పరిష్కారం విఫలమైంది

journal.window.entities.response.detail.restore.is.not.available = రీస్టోర్ అందుబాటులో లేదు

journal.window.entities.response.detail.review.item.not.found = సమీక్ష అంశం దొరకలేదు

journal.window.entities.response.detail.review.read.failed = సమీక్ష చదవడం విఫలమైంది

journal.window.entities.response.detail.review.restore.failed = సమీక్ష రీస్టోర్ విఫలమైంది

journal.window.entities.response.detail.review.sweep.failed = స్వయంచాలక సమీక్ష విఫలమైంది

journal.window.entities.response.detail.revision.is.required = రివిజన్ (revision) అవసరం

journal.window.entities.response.detail.since.must.be.a.yyyymmdd.day = since విలువ { $slot1 } ఫార్మాట్‌లో తేదీ అయి ఉండాలి

journal.window.entities.response.detail.sort.must.be.activity.or.name = { $slot1 } { $slot2 } లేదా { $slot3 } అయి ఉండాలి

journal.window.entities.response.detail.source.and.target.resolve.to.the.same.entity = మూలం, గమ్యం రెండూ ఒకే ఎంటిటీని సూచిస్తున్నాయి.

journal.window.entities.response.detail.source.is.required = మూలం అవసరం

journal.window.entities.response.detail.source.slug.is.required = { $slot1 } అవసరం

journal.window.entities.response.detail.status.must.be.open.or.resolved = { $slot1 } { $slot2 } లేదా { $slot3 } అయి ఉండాలి

journal.window.entities.response.detail.suggestions.are.busy.try.again = సూచనలను ప్రాసెస్ చేస్తున్నారు. మళ్ళీ ప్రయత్నించండి

journal.window.entities.response.detail.target.is.required = గమ్యం అవసరం

journal.window.entities.response.detail.target.slug.is.required = { $slot1 } అవసరం

journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed = పేరు మార్చలేకపోయింది, అందుకే ఏమీ మారలేదు

journal.window.entities.response.detail.the.names.hidden.in.this.facet.can.t.be = ఈ ఫాసెట్‌లో దాచిన పేర్లు చదవలేకపోయాం. ఏమీ మారలేదు

journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t = ఈ ఎంటిటీ దాచబడింది, అందుకే దాన్ని మళ్ళీ చూపే వరకు పేర్లు మారవు

journal.window.entities.response.detail.this.entity.is.hidden.unhide.it.in.the.entities = ఈ ఎంటిటీ దాచబడింది. ముందు ఎంటిటీల వ్యూలో దాన్ని మళ్ళీ చూపండి.

journal.window.entities.response.detail.to.facet.is.required = { $slot1 } అవసరం

journal.window.entities.response.detail.type.and.name.are.required = రకం, పేరు అవసరం

journal.window.entities.response.detail.type.is.required = రకం అవసరం

journal.window.entities.response.detail.type.must.be.a.canonical.entity.type.or.other = రకం ప్రామాణిక ఎంటిటీ రకం లేదా "other" అయి ఉండాలి

journal.window.entities.response.detail.version.id.is.required = { $slot1 } అవసరం

journal.window.entities.response.entity.exists = ఎంటిటీ '{ $entity_name }' ఇప్పటికే ఉంది

journal.window.entities.response.entity.merged.permanent = పేరు '{ $merged_id }' మరొక ఎంటిటీలో జత అయింది: '{ $survivor_id }'. ఈ జతను అన్‌డూ చేయలేరు. కాబట్టి ఆ పేరును కొత్త ఎంటిటీగా చేర్చలేరు. బదులుగా '{ $survivor_id }' వాడండి.

journal.window.entities.response.entity.missing = ఎంటిటీ '{ $entity_id }' దొరకలేదు

journal.window.entities.response.entity.type.invalid = చెల్లని ఎంటిటీ రకం { $entity_type }

journal.window.entities.response.entity.type.invalid.query = చెల్లని ఎంటిటీ రకం: { $entity_type }

journal.window.entities.response.entity.type.invalid.write = చెల్లని ఎంటిటీ రకం '{ $entity_type }'

journal.window.entities.response.facet.entity.missing = '{ $entity_name }' ఈ ఫాసెట్‌లో లేదు. ముందు ఆ పేరును ఇక్కడ చేర్చండి, ఆపై నోట్‌లు చేర్చండి.

journal.window.entities.response.ids.count.invalid = IDల సంఖ్య చెల్లదు: { $id_count }

journal.window.entities.response.merge.refusal.both.principal = రెండూ మిమ్మల్ని సూచిస్తున్నాయి. వాటిని జత చేయలేరు.

journal.window.entities.response.merge.refusal.person.place = ఒక వ్యక్తిని ప్రదేశంతో జత చేయలేరు.

journal.window.entities.response.merge.refusal.person.type = ఒక వ్యక్తిని మరో వ్యక్తితో మాత్రమే జత చేయగలరు.

journal.window.entities.response.merge.refusal.principal.type = మీ ఎంటిటీని ఒక వ్యక్తితో మాత్రమే జత చేయగలరు.

journal.window.entities.response.merge.refusal.same.entity = మూలం, గమ్యం వేర్వేరు ఎంటిటీలు అయి ఉండాలి.

journal.window.entities.response.merge.refusal.source.hidden = దాచబడిన దాన్ని జత చేయలేం. ముందు దాన్ని మళ్ళీ చూపండి.

journal.window.entities.response.merge.refusal.source.missing = మూల ఎంటిటీ దొరకలేదు:{ $slot1 }{ $id }

journal.window.entities.response.merge.refusal.target.hidden = దాచబడిన దానిలోకి జత చేయలేం. ముందు దాన్ని మళ్ళీ చూపండి.

journal.window.entities.response.merge.refusal.target.missing = గమ్య ఎంటిటీ దొరకలేదు:{ $slot1 }{ $id }

journal.window.entities.response.merge.repair = ఈ జతను బాగుచేయడానికి ఆపరేటర్‌ను సంప్రదించండి.

journal.window.entities.response.operation.already.undone = ఆపరేషన్ { $operation_id } ఇప్పటికే అన్‌డూ అయింది

journal.window.entities.response.operation.id.invalid = చెల్లని ఆపరేషన్ ID: { $operation_id }

journal.window.entities.response.operation.limit.invalid = చెల్లని పరిమితి: { $limit }

journal.window.entities.response.photo.entity.not.found = ఆ వ్యక్తి దొరకలేదు.

journal.window.entities.response.photo.face.action.changed = పేజీ లోడ్ అయిన తర్వాత ఇది మారింది. పేజీని రిఫ్రెష్ చేయండి.

journal.window.entities.response.photo.face.not.found = ఆ ఫోటో ఇక అందుబాటులో లేదు.

journal.window.entities.response.photo.faces.busy = ముఖ డేటా వాడుకలో ఉంది. కాసేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.window.entities.response.photo.faces.disabled = ప్రొఫైల్ చిత్రం మార్చే ముందు ప్రొఫైల్ చిత్ర సూచనలను ఆన్ చేయండి.

journal.window.entities.response.photo.faces.enabled = ముఖ డేటాను తుడిచివేసే ముందు ప్రొఫైల్ చిత్ర సూచనలను ఆఫ్ చేయండి.

journal.window.entities.response.photo.faces.read.failed = ఆ ఫోటోలు చదవడం సాధ్యం కాలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.response.photo.request.invalid = ఆ ఫోటో అభ్యర్థనను చదవడం సాధ్యం కాలేదు.

journal.window.entities.response.principal.protected = మిమ్మల్ని సూచించే ఎంటిటీపై ఈ ఆపరేషన్ చేయలేరు: { $entity_id }

journal.window.entities.response.query.integer.bounded = { $parameter_name } 0 నుండి { $maximum } మధ్య ఉండాలి

journal.window.entities.response.query.integer.required = { $parameter_name } పూర్ణాంకం అయి ఉండాలి

journal.window.entities.response.refused = ఎంటిటీ అభ్యర్థన నిరాకరించబడింది

journal.window.entities.response.summary.limit.bounded = పరిమితి 0 నుండి { $maximum } మధ్య ఉండాలి

journal.window.entities.scope.showing.facet = { $facet_name } చూపిస్తోంది

journal.window.entities.search.finding.names = "{ $query }" అనే శోధనకు సరిపోయే ఎంటిటీల కోసం వెతుకుతోంది…

journal.window.entities.search.finding.type = { $entity_type } ఎంటిటీలను వెతుకుతోంది…

journal.window.entities.search.finding.type.and.names = "{ $query }" అనే శోధనకు సరిపోయే { $entity_type } ఎంటిటీల కోసం వెతుకుతోంది…

journal.window.entities.search.none.match = "{ $query }" అనే శోధనకు సరిపోయే ఎంటిటీలు లేవు.

journal.window.entities.search.placeholder.entity.count = { $total_quantity ->
        [one] { $total } ఎంటిటీని వెతకండి
       *[other] { $total } ఎంటిటీలను వెతకండి
    }

journal.window.entities.section.heading.detach = ఈ ఫాసెట్ నుండి మినహాయించండి

journal.window.entities.section.heading.no.entities.yet = ఇంకా ఎంటిటీలు లేవు

journal.window.entities.state.edit.loading = లోడ్ అవుతోంది…

journal.window.entities.state.edit.unavailable = అందుబాటులో లేదు

journal.window.entities.text.couldn.t.hide.them = వాటిని దాచలేకపోయింది.

journal.window.entities.text.hiding.stopped.partway.undo.puts.back = దాచడం మధ్యలో ఆగింది. అన్‌డూ చేస్తే దాచినవన్నీ మళ్ళీ కనిపిస్తాయి.

journal.window.entities.text.loading = లోడ్ అవుతోంది…

journal.window.entities.text.loading.entities = ఎంటిటీలు లోడ్ అవుతున్నాయి…

journal.window.entities.text.undo.stopped.before.putting.any.back = అన్‌డూ ఆగిపోయింది. ఎంటిటీలన్నీ ఇంకా దాచినవాటి జాబితాలోనే ఉన్నాయి.

journal.window.entities.tidy.duplicate.count = { $pairs_quantity ->
        [one] { $pairs } నకలు కావచ్చు
       *[other] { $pairs } నకళ్లు కావచ్చు
    }

journal.window.entities.tidy.group.load.error = ఈ సమూహం లోడ్ కాలేదు.

journal.window.entities.tidy.id.count = { $entities_quantity ->
        [one] { $entities } ID లాగా ఉంది
       *[other] { $entities } ID లాగా ఉన్నాయి
    }

journal.window.entities.title.couldn.t.erase.those = వాటిని తుడిచివేయలేకపోయింది

journal.window.entities.title.couldn.t.move.that.to.the = దాన్ని ట్రాష్‌కు తరలించలేకపోయింది

journal.window.entities.title.couldn.t.move.those.to.the = వాటిని ట్రాష్‌కు తరలించలేకపోయింది

journal.window.entities.title.couldn.t.recover.those = వాటిని రీస్టోర్ చేయలేకపోయింది

journal.window.entities.title.delete.this.entity = ఈ ఎంటిటీని తొలగించాలా?

journal.window.entities.title.erase.this.entity.now = ఈ ఎంటిటీని ఇప్పుడే తుడిచివేయాలా?

journal.window.entities.title.moved.to.the.trash = ట్రాష్‌కు తరలించబడింది

journal.window.entities.title.your.journal.didn.t.answer = మీ జర్నల్ సమాధానం ఇవ్వలేదు

journal.window.entities.tooltip.add.to.facet = ఫాసెట్‌కు చేర్చండి

journal.window.entities.tooltip.cannot.hide.yourself = మిమ్మల్ని మీరు దాచలేరు

journal.window.entities.tooltip.entity.is.hidden.and.detached.from = దాచబడింది, ఈ ఫాసెట్ నుండి మినహాయించబడింది

journal.window.entities.tooltip.entity.type = రకం: { $entity_type }

journal.window.entities.tooltip.facet.name = ఫాసెట్: { $facet_name }

journal.window.entities.tooltip.has.voiceprint = వాయిస్‌ప్రింట్ ఉంది

journal.window.entities.tooltip.last.mentioned.full.day = చివరి ప్రస్తావన: { $day }

journal.window.entities.tooltip.last.mentioned.short.day = చివరి ప్రస్తావన: { $day }

journal.window.entities.tooltip.mention.days = { $mentions_quantity ->
        [one] గత 30 రోజుల్లో ఈ ఎంటిటీ { $mentions } రోజు గుర్తించబడింది
       *[other] గత 30 రోజుల్లో ఈ ఎంటిటీ { $mentions } రోజులు గుర్తించబడింది
    }

journal.window.entities.tooltip.this.entity.is.hidden = ఈ ఎంటిటీ దాచబడింది

journal.window.entities.tooltip.this.is.you = ఇది మీరు

journal.window.entities.tooltip.this.is.your.entity.in.this = ఇది ఈ ఫాసెట్‌లో మీ ఎంటిటీ

journal.window.entities.tooltip.unhide.this.entity = ఈ ఎంటిటీని మళ్ళీ చూపండి

journal.window.entities.tooltip.view.in.facet = { $facet_name } లో చూడటానికి క్లిక్ చేయండి

journal.window.entities.trust.history.change = { $previous_identity } → { $updated_identity }

journal.window.entities.trust.history.event = { $event_kind } · { $event_time } · { $entity_name }

journal.window.entities.trust.history.suggested.by = { $agent_name } సూచించారు

journal.window.entities.trust.identity.details = { $entity_name } · { $entity_type } · ఇలా కూడా: { $aliases }

journal.window.entities.trust.merge.action.named = "{ $target_name }"లో జత చేయండి

journal.window.entities.trust.merge.cancel = వేరుగా ఉంచండి

journal.window.entities.trust.merge.confirm = { $source_name } ఎంటిటీని { $target_name } ఎంటిటీలో జత చేయాలా? జతను అన్‌డూ చేయలేం.

journal.window.entities.trust.merge.confirm.v2 = "{ $source_name }" ఎంటిటీని "{ $target_name }" ఎంటిటీలో జత చేయాలా? దీన్ని అన్‌డూ చేయలేరు. పేరు "{ $target_name }"గానే ఉంటుంది. నోట్‌లు, ఫాసెట్ లింక్‌లు, గొంతు నమూనాలు, ఫోటోలు "{ $target_name }" కింద చేరతాయి. "{ $source_name }" మరో పేరుగా ఉంచబడుతుంది.

journal.window.entities.trust.merge.preview.also.joins = నోట్‌లు, ఫాసెట్ లింక్‌లు, గొంతు నమూనాలు, ఫోటోలు "{ $target_name }" కింద చేరతాయి. "{ $source_name }" మరో పేరుగా ఉంచబడుతుంది.

journal.window.entities.trust.merge.preview.counts = { $voice_samples_quantity ->
        [one] చేర్చిన గొంతు నమూనాలు: { $voice_samples } · జత తర్వాత నమూనాలు: { $voice_total_quantity ->
        [one] { $voice_total }
       *[other] { $voice_total }
    } · జత చేస్తున్న పేరుకు సంబంధించిన నోట్‌లు: { $notes_quantity ->
        [one] { $notes }
       *[other] { $notes }
    } · మాట్లాడిన వారి లేబుల్‌లు మారాయి: { $speaker_labels_quantity ->
        [one] { $speaker_labels }
       *[other] { $speaker_labels }
    } · మారిన కార్యకలాపాల నమోదులు: { $activities_quantity ->
        [one] { $activities }
       *[other] { $activities }
    }
       *[other] చేర్చిన గొంతు నమూనాలు: { $voice_samples } · జత తర్వాత నమూనాలు: { $voice_total_quantity ->
        [one] { $voice_total }
       *[other] { $voice_total }
    } · జత చేస్తున్న పేరుకు సంబంధించిన నోట్‌లు: { $notes_quantity ->
        [one] { $notes }
       *[other] { $notes }
    } · మాట్లాడిన వారి లేబుల్‌లు మారాయి: { $speaker_labels_quantity ->
        [one] { $speaker_labels }
       *[other] { $speaker_labels }
    } · మారిన కార్యకలాపాల నమోదులు: { $activities_quantity ->
        [one] { $activities }
       *[other] { $activities }
    }
    }

journal.window.entities.trust.merge.preview.item.activities = { $activities_quantity ->
        [one] { $activities } కార్యకలాపం అప్‌డేట్ అవుతుంది
       *[other] { $activities } కార్యకలాపాలు అప్‌డేట్ అవుతాయి
    }

journal.window.entities.trust.merge.preview.item.aliases = { $aliases_quantity ->
        [one] { $aliases } అలియాస్ చేరుతుంది
       *[other] { $aliases } అలియాస్‌లు చేరతాయి
    }

journal.window.entities.trust.merge.preview.item.emails = { $emails_quantity ->
        [one] { $emails } ఈమెయిల్ చేరుతుంది
       *[other] { $emails } ఈమెయిల్‌లు చేరతాయి
    }

journal.window.entities.trust.merge.preview.item.notes = { $notes_quantity ->
        [one] { $notes } నోట్ తరలుతుంది
       *[other] { $notes } నోట్‌లు తరలుతాయి
    }

journal.window.entities.trust.merge.preview.item.speakers = { $speaker_labels_quantity ->
        [one] { $speaker_labels } మాట్లాడిన వారి లేబుల్ అప్‌డేట్ అవుతుంది
       *[other] { $speaker_labels } మాట్లాడిన వారి లేబుల్‌లు అప్‌డేట్ అవుతాయి
    }

journal.window.entities.trust.merge.preview.item.voice = { $voice_samples_quantity ->
        [one] { $voice_samples } గొంతు నమూనా చేరుతుంది (జత తర్వాత { $voice_total })
       *[other] { $voice_samples } గొంతు నమూనాలు చేరతాయి (జత తర్వాత { $voice_total })
    }

journal.window.entities.trust.merge.preview.no.counts = అప్‌డేట్ చేయాల్సిన నోట్‌లు, గొంతు నమూనాలు, మాట్లాడిన వారి లేబుల్‌లు లేదా కార్యకలాపాలు ఏవీ లేవు.

journal.window.entities.trust.merge.preview.photo.conflict = రెండింటికీ ఎంచుకున్న ప్రొఫైల్ చిత్రాలు ఉన్నాయి. అందువల్ల "{ $target_name }"లో ఉన్నదే ఉంటుంది.

journal.window.entities.trust.merge.preview.summary = { $aliases_quantity ->
        [one] చేర్చిన అలియాస్‌లు: { $aliases } · చేర్చిన ఈమెయిల్ చిరునామాలు: { $emails_quantity ->
        [one] { $emails }
       *[other] { $emails }
    }
       *[other] చేర్చిన అలియాస్‌లు: { $aliases } · చేర్చిన ఈమెయిల్ చిరునామాలు: { $emails_quantity ->
        [one] { $emails }
       *[other] { $emails }
    }
    }

journal.window.entities.trust.merge.swap.direction = బదులుగా "{ $source_name }" పేరునే ఉంచండి

journal.window.entities.unhide.done = { $entity_name } ఎంటిటీని మళ్ళీ చూపారు.

journal.window.entities.visible.text.attach.to = జోడించండి

journal.window.entities.visible.text.attach.to.facet = ఫాసెట్‌కు జోడించండి

journal.window.entities.visible.text.attaching = జోడిస్తోంది…

journal.window.entities.visible.text.cancel = రద్దు చేయండి

journal.window.entities.visible.text.clear.selection = ఎంపికను క్లియర్ చేయండి

journal.window.entities.visible.text.comma.separated.list.of.alternative.names = ఆడియో ట్రాన్స్క్రిప్ట్ కోసం ప్రత్యామ్నాయ పేర్లు కామాలతో వేరు చేయండి

journal.window.entities.visible.text.connections = కనెక్షన్‌లు

journal.window.entities.visible.text.couldn.t.load.that.page.of = ఎంటిటీల ఆ పేజీ లోడ్ కాలేదు.

journal.window.entities.visible.text.description = వివరణ

journal.window.entities.visible.text.detach = మినహాయించండి

journal.window.entities.visible.text.detached = మినహాయించబడింది

journal.window.entities.visible.text.detected.entities = గుర్తించిన ఎంటిటీలు

journal.window.entities.visible.text.dots.are.the.facets.a.name = పేరు ఏ ఫాసెట్‌లలో ఉందో చుక్కలు చూపుతాయి.

journal.window.entities.visible.text.each.pair.below.becomes.one.entity = కింద ప్రతి జంట ఒక ఎంటిటీగా మారుతుంది. జతను అన్‌డూ చేయలేం.

journal.window.entities.visible.text.edit.entity = ఎంటిటీని సవరించండి

journal.window.entities.visible.text.entities = ఎంటిటీలు

journal.window.entities.visible.text.facets = ఫాసెట్‌లు

journal.window.entities.visible.text.failed.to.save.changes = మార్పులను సేవ్ చేయడం సాధ్యం కాలేదు

journal.window.entities.visible.text.found.by.ai.in.the.last = గత 30 రోజుల్లో AI కనుగొన్నవి. మీ జర్నల్‌కు చేర్చడానికి స్టార్ చేయండి

journal.window.entities.visible.text.has.voiceprint = వాయిస్‌ప్రింట్ ఉంది

journal.window.entities.visible.text.hidden = దాచబడింది

journal.window.entities.visible.text.hide = దాచండి

journal.window.entities.visible.text.hiding = దాస్తోంది…

journal.window.entities.visible.text.how.does.this.entity.relate.to = (ఈ ఎంటిటీకి ఈ ఫాసెట్‌తో సంబంధం ఏమిటి?)

journal.window.entities.visible.text.loading = లోడ్ అవుతోంది…

journal.window.entities.visible.text.loading.entities = ఎంటిటీలు లోడ్ అవుతున్నాయి…

journal.window.entities.visible.text.loading.this.entity = ఈ ఎంటిటీ లోడ్ అవుతోంది…

journal.window.entities.visible.text.more.about.hidden = దాచిన ఎంటిటీల గురించి మరింత

journal.window.entities.visible.text.name.is.required = పేరు అవసరం

journal.window.entities.visible.text.names.shaped.like.codes.file.names = కోడ్‌లు, ఫైల్ పేర్లు లేదా అభ్యర్థన సంఖ్యల లాగా ఉన్న పేర్లు. దేనికీ నోట్ లేదు.

journal.window.entities.visible.text.no.description.click.to.add = వివరణ లేదు. చేర్చడానికి క్లిక్ చేయండి…

journal.window.entities.visible.text.no.entities.match.your.search = మీ శోధనకు సరిపోయే ఎంటిటీలు లేవు.

journal.window.entities.visible.text.no.entity.matches.that.name = ఆ పేరుకు ఏ ఎంటిటీ సరిపోలేదు.

journal.window.entities.visible.text.not.attached = జోడించబడలేదు

journal.window.entities.visible.text.not.attached.to.any.facets.yet = ఇంకా ఏ ఫాసెట్‌కూ జోడించబడలేదు.

journal.window.entities.visible.text.not.now = ఇప్పుడు కాదు

journal.window.entities.visible.text.nothing.here = ఇక్కడ ఏమీ లేదు.

journal.window.entities.visible.text.only.in.facets.you.muted = మీరు మ్యూట్ చేసిన ఫాసెట్‌లలో మాత్రమే.

journal.window.entities.visible.text.pairs.that.might.be.the.same = ఒకే వ్యక్తి లేదా వస్తువును సూచించే జంటలు కావచ్చు. జతను అన్‌డూ చేయలేం.

journal.window.entities.visible.text.people.places.and.things.you.re = మీరు చూసుకుంటున్న వ్యక్తులు, ప్రదేశాలు, వస్తువులు

journal.window.entities.visible.text.review.the.group = సమూహాన్ని సమీక్షించండి

journal.window.entities.visible.text.save = సేవ్ చేయండి

journal.window.entities.visible.text.save.changes = మార్పులు సేవ్ చేయండి

journal.window.entities.visible.text.saved = సేవ్ అయింది!

journal.window.entities.visible.text.saving = సేవ్ అవుతోంది…

journal.window.entities.visible.text.select.a.facet.to.add.entities = మీ జర్నల్‌కు ఎంటిటీలను చేర్చడానికి ఒక ఫాసెట్‌ను ఎంచుకోండి.

journal.window.entities.visible.text.still.working = ఇంకా పని చేస్తోంది…

journal.window.entities.visible.text.they.move.to.hidden.where.you = అవి దాచినవాటి జాబితాలోకి వెళ్తాయి. అక్కడ మళ్ళీ చూపవచ్చు. కనెక్ట్ అయిన ఏజెంట్‌లకు అవి అందవు. మీ ఎంటిటీ ఈ సమూహంలో ఎప్పుడూ ఉండదు.

journal.window.entities.visible.text.try.again = మళ్ళీ ప్రయత్నించండి

journal.window.entities.visible.text.undo = అన్‌డూ చేయండి

journal.window.entities.visible.text.unhide = మళ్ళీ చూపండి

journal.window.entities.visible.text.unhiding = మళ్ళీ చూపిస్తోంది…

journal.window.entities.visible.text.unticked.ones.stay.as.they.are = ఎంచుకోనివి ఉన్నట్లే ఉంటాయి.

journal.window.entities.visible.text.worth.a.look = చూడదగ్గవి

journal.window.entities.visible.text.you = మీరు

journal.window.entities.voice.heading.count = { $samples_quantity ->
        [one] గొంతు నమూనాలు ({ $samples })
       *[other] గొంతు నమూనాలు ({ $samples })
    }

journal.window.entities.voice.invalid.key = చెల్లని గొంతు నమూనా కీ

journal.window.entities.voice.remove.body = సేవ్ చేసిన { $name } గొంతు నుండి ఈ నమూనాను శాశ్వతంగా తీసివేస్తుంది. పాత మాట్లాడిన వారి లేబుల్‌లు అలాగే ఉంటాయి. భవిష్యత్తు రికార్డింగ్‌లలో { $name }తో సరిపోల్చడానికి దాన్ని వాడదు.

journal.window.entities.voice.remove.body.unnamed = సేవ్ చేసిన ఈ వ్యక్తి గొంతు నుండి ఈ నమూనాను శాశ్వతంగా తీసివేస్తుంది. పాత మాట్లాడిన వారి లేబుల్‌లు అలాగే ఉంటాయి. భవిష్యత్తు రికార్డింగ్‌లలో ఈ వ్యక్తిని సరిపోల్చడానికి దాన్ని వాడదు.

journal.window.entities.voice.remove.last.body = { $name } చివరి గొంతు నమూనాను శాశ్వతంగా తీసివేస్తుంది. మీరు వారి గొంతుకు మళ్ళీ పేరు పెట్టే వరకు { $name } కోసం ఆటోమేటిక్ గొంతు సరిపోలిక ఆగుతుంది. పాత మాట్లాడిన వారి లేబుల్‌లు అలాగే ఉంటాయి.

journal.window.entities.voice.remove.last.body.unnamed = ఈ వ్యక్తి చివరి గొంతు నమూనా శాశ్వతంగా తీసివేయబడుతుంది. మీరు వారి గొంతుకు మళ్ళీ పేరు పెట్టే వరకు ఆటోమేటిక్ గొంతు సరిపోలిక ఆగుతుంది. పాత మాట్లాడిన వారి లేబుల్‌లు అలాగే ఉంటాయి.

journal.window.entities.voice.remove.last.title = చివరి గొంతు నమూనాను తీసివేయాలా: { $name }?

journal.window.entities.voice.remove.last.title.unnamed = ఈ వ్యక్తి చివరి గొంతు నమూనాను తీసివేయాలా?

journal.window.entities.window.explanation.couldn.t.keep.it.separate.it = దాన్ని వేరుగా ఉంచలేకపోయింది. అది ఇంకా జాబితాలో ఉంది.

journal.window.entities.window.explanation.couldn.t.keep.them.separate.they = వాటిని వేరుగా ఉంచలేకపోయింది. అవి ఇంకా జాబితాలో ఉన్నాయి.

journal.window.entities.window.explanation.couldn.t.merge.it.it.s = దాన్ని జత చేయలేకపోయింది. అది ఇంకా జాబితాలో ఉంది.

journal.window.entities.window.explanation.couldn.t.merge.them.they.re = వాటిని జత చేయలేకపోయింది. అవి ఇంకా జాబితాలో ఉన్నాయి.

journal.window.entities.window.explanation.couldn.t.search.for.a.merge = జత చేసేందుకు గమ్య ఎంటిటీ కోసం వెతకడం సాధ్యం కాలేదు.

journal.window.entities.window.explanation.failed.to.load.observations = ఈ నోట్‌లను లోడ్ చేయడం సాధ్యం కాలేదు

journal.window.entities.window.explanation.look.like.an.id = ID లాగా ఉన్నాయి

journal.window.entities.window.explanation.this.entity.couldn.t.be.loaded = ఈ ఎంటిటీని లోడ్ చేయలేకపోయింది, అందుకే దాన్ని సవరించలేం.

journal.window.entities.window.state.text.couldn.t.attach.entity = ఎంటిటీని జోడించలేకపోయింది

journal.window.entities.window.state.text.couldn.t.detach.entity = ఈ ఎంటిటీని మినహాయించలేకపోయింది

journal.window.entities.window.state.text.couldn.t.hide.entity = ఎంటిటీని దాచలేకపోయింది

journal.window.entities.window.state.text.couldn.t.re.attach.entity = ఈ ఎంటిటీని మళ్ళీ చేర్చలేకపోయింది

journal.window.entities.window.state.text.couldn.t.save.description = వివరణను సేవ్ చేయలేకపోయింది

journal.window.entities.window.state.text.couldn.t.unhide.entity = ఎంటిటీని మళ్ళీ చూపలేకపోయింది

journal.window.entities.window.state.text.failed.to.attach = జోడించలేకపోయింది

journal.window.entities.window.state.text.failed.to.attach.variant2 = జోడించలేకపోయింది

journal.window.entities.window.state.text.failed.to.detach = విడదీయలేకపోయింది

journal.window.entities.window.state.text.failed.to.re.attach = మళ్ళీ జోడించలేకపోయింది

journal.window.entities.window.state.text.failed.to.save = సేవ్ చేయలేకపోయింది

journal.window.entities.window.state.text.finding.entities = ఎంటిటీలను వెతుకుతోంది…

journal.window.entities.window.state.text.loading.this.entity = ఈ ఎంటిటీ లోడ్ అవుతోంది…

journal.window.entities.window.state.text.next.page = తర్వాతి పేజీ

journal.window.entities.window.state.text.not.set = సెట్ కాలేదు

journal.window.entities.window.state.text.previous.page = మునుపటి పేజీ

journal.window.entities.window.state.text.suggested.match = సరిపోలిక సూచన

journal.window.entities.window.state.text.try.again = మళ్ళీ ప్రయత్నించండి.

journal.window.facets.activities.calendar.scheduled.title = అప్పుడు మీ క్యాలెండర్‌లో: { $meeting_title }

journal.window.facets.activities.calendar.standalone.title = మీ క్యాలెండర్‌లో: { $meeting_title }

journal.window.facets.activities.calendar.standalone.untitled = మీ క్యాలెండర్‌లో

journal.window.facets.activities.copy.action.correct = అది సరైనది కాదు

journal.window.facets.activities.copy.action.edit = సవరించండి

journal.window.facets.activities.copy.action.hide = దాచండి

journal.window.facets.activities.copy.action.separate = వేరు చేయండి

journal.window.facets.activities.copy.action.separate.yes = దాన్ని వేరు చేయండి

journal.window.facets.activities.copy.action.unhide = మళ్ళీ చూపండి

journal.window.facets.activities.copy.back = వెనుకకు

journal.window.facets.activities.copy.cancel = రద్దు చేయండి

journal.window.facets.activities.copy.correct.title = అది సరైనది కాదు

journal.window.facets.activities.copy.correct.what = నిజంగా ఏమి జరిగింది

journal.window.facets.activities.copy.correct.who = ఎవరు చెప్పారు

journal.window.facets.activities.copy.corrected.by.you = మీరు సరిచేశారు

journal.window.facets.activities.copy.cue.edited = మీరు సవరించారు

journal.window.facets.activities.copy.empty.facet.show.all = అన్ని ఫాసెట్‌లు చూపండి

journal.window.facets.activities.copy.empty.today.heading = ఈ రోజు ఇంకా ఏమీ లేదు

journal.window.facets.activities.copy.evidence.open = జ్ఞాపకాలలో తెరవండి ›

journal.window.facets.activities.copy.heading.accounts = దేనివల్ల నమోదు అయింది

journal.window.facets.activities.copy.heading.description = వివరణ

journal.window.facets.activities.copy.heading.history = చరిత్ర

journal.window.facets.activities.copy.heading.summary = సారాంశం

journal.window.facets.activities.copy.hidden.outline = దాచబడింది

journal.window.facets.activities.copy.history.remove = సవరణను అన్‌డూ చేయండి

journal.window.facets.activities.copy.history.removed = తీసివేయబడింది

journal.window.facets.activities.copy.history.you.hid = మీరు దీన్ని దాచారు

journal.window.facets.activities.copy.history.you.unhid = మీరు దీన్ని మళ్ళీ చూపారు

journal.window.facets.activities.copy.home.today.link = ఈ రోజు కార్యకలాపాలన్నీ →

journal.window.facets.activities.copy.label.description = వివరణ

journal.window.facets.activities.copy.label.title = శీర్షిక

journal.window.facets.activities.copy.lines.loading = మాట్లాడిన లైన్‌ల కోసం వెతుకుతోంది…

journal.window.facets.activities.copy.lines.only = ఈ లైన్‌లు మాత్రమే

journal.window.facets.activities.copy.lines.others = మాట్లాడిన ఇతర లైన్‌లు

journal.window.facets.activities.copy.load.error = కార్యకలాపాలు లోడ్ కాలేదు

journal.window.facets.activities.copy.loading = కార్యకలాపాలు లోడ్ అవుతున్నాయి…

journal.window.facets.activities.copy.now = ఇప్పుడు

journal.window.facets.activities.copy.people.loading = మీ జర్నల్‌లోని వ్యక్తులు లోడ్ అవుతున్నారు…

journal.window.facets.activities.copy.person.search = వ్యక్తిని వెతకండి

journal.window.facets.activities.copy.reason.other = దాచబడింది

journal.window.facets.activities.copy.reason.owner = మీరు దీన్ని దాచారు

journal.window.facets.activities.copy.save = సేవ్ చేయండి

journal.window.facets.activities.copy.scope.all.option = అన్ని ఫాసెట్‌లు

journal.window.facets.activities.copy.sheet.close = మూసివేయండి

journal.window.facets.activities.copy.show.hidden = దాచబడినవి చూపండి

journal.window.facets.activities.copy.speaker.me = నేను

journal.window.facets.activities.copy.speaker.person = ఒక వ్యక్తి

journal.window.facets.activities.copy.state.removed = తీసివేయబడింది

journal.window.facets.activities.copy.state.removed.by.you = మీరు తీసివేశారు

journal.window.facets.activities.copy.stop.showing.hidden = దాచబడినవి చూపడం ఆపండి

journal.window.facets.activities.copy.unhide = మళ్ళీ చూపండి

journal.window.facets.activities.copy.untimed.heading = సమయం లేనివి

journal.window.facets.activities.copy.updating = అప్‌డేట్ అవుతోంది…

journal.window.facets.activities.edit.scope.helper = ఇక్కడ రాసినవి రాసినట్టే ఉంటాయి. సేవ్ చేస్తే ఆ రోజు రోజువారీ సారాంశం అప్‌డేట్ అవుతుంది. "దాని గురించి మీ వృత్తాంతం" ఇతర ఫాసెట్‌లలో సమయం కలిసే కార్యకలాపాలకూ వర్తిస్తుంది, వాటి వ్రాతలూ అప్‌డేట్ అవుతాయి.

journal.window.facets.activities.edit.scope.helper.body = మీరు ఇక్కడ రాసినవి మీరు రాసినట్టే ఉంటాయి.

journal.window.facets.activities.empty.facet.day = ఆ రోజు { $facet_name } ఫాసెట్‌లో ఏమీ లేదు

journal.window.facets.activities.evidence.duration.minutes = { $quantity ->
    [one] { $count } ని
   *[other] { $count } ని
}

journal.window.facets.activities.evidence.segments.mixed = { $quantity ->
    [one] ఒకటి కంటే ఎక్కువ మూలాల నుండి 1 సెగ్మెంట్, { $time_range }
   *[other] ఒకటి కంటే ఎక్కువ మూలాల నుండి { $count } సెగ్మెంట్‌లు, { $time_range }
}

journal.window.facets.activities.evidence.segments.named = { $quantity ->
    [one] { $stream_name } నుండి 1 సెగ్మెంట్, { $time_range }
   *[other] { $stream_name } నుండి { $count } సెగ్మెంట్‌లు, { $time_range }
}

journal.window.facets.activities.evidence.segments.unknown = { $quantity ->
    [one] తెలియని మూలం నుండి 1 సెగ్మెంట్, { $time_range }
   *[other] తెలియని మూలం నుండి { $count } సెగ్మెంట్‌లు, { $time_range }
}

journal.window.facets.activities.evidence.show.all.count = { $quantity ->
    [one] { $count } సెగ్మెంట్‌ను చూపండి
   *[other] { $count } సెగ్మెంట్‌లన్నీ చూపండి
}

journal.window.facets.activities.experiences.open = అనుభవాన్ని తెరవండి

journal.window.facets.activities.experiences.part.of = దీనిలో భాగం: { $experience_title }

journal.window.facets.activities.experiences.start = ఈ కార్యకలాపం నుండి అనుభవం మొదలుపెట్టండి

journal.window.facets.activities.hidden.footer.count = { $quantity ->
    [one] ఆ రోజు { $count } కార్యకలాపం దాచబడింది
   *[other] ఆ రోజు { $count } కార్యకలాపాలు దాచబడ్డాయి
}

journal.window.facets.activities.hidden.showing.count = { $quantity ->
    [one] దాచిన { $count } కార్యకలాపాన్ని చూపిస్తోంది
   *[other] దాచిన { $count } కార్యకలాపాలను చూపిస్తోంది
}

journal.window.facets.activities.hide.group.confirm.action = మొత్తం { $count } దాచండి

journal.window.facets.activities.hide.group.confirm.body.multiday =
    { $others_quantity ->
        [one] ఈ నమోదు { $days } రోజుల్లో మరో 1 నమోదుకు లింక్ అయింది. దాన్ని దాచితే మొత్తం { $total } వ్యూస్, వెతుకులాట, కొత్త ఏజెంట్ అభ్యర్థనల నుండి దాచబడతాయి. మీ వ్యాయామ డేటా అలాగే ఉంటుంది. "దాచినవి చూపండి" ఎప్పుడైనా ఆన్ చేయవచ్చు.
       *[other] ఈ నమోదు { $days } రోజుల్లో మరో { $others } నమోదులకు లింక్ అయింది. దాన్ని దాచితే మొత్తం { $total } వ్యూస్, వెతుకులాట, కొత్త ఏజెంట్ అభ్యర్థనల నుండి దాచబడతాయి. మీ వ్యాయామ డేటా అలాగే ఉంటుంది. "దాచినవి చూపండి" ఎప్పుడైనా ఆన్ చేయవచ్చు.
    }

journal.window.facets.activities.hide.group.confirm.body.sameday =
    { $others_quantity ->
        [one] ఈ నమోదు మరో 1 నమోదుకు లింక్ అయింది. దాన్ని దాచితే మొత్తం { $total } వ్యూస్, వెతుకులాట, కొత్త ఏజెంట్ అభ్యర్థనల నుండి దాచబడతాయి. మీ వ్యాయామ డేటా అలాగే ఉంటుంది. "దాచినవి చూపండి" ఎప్పుడైనా ఆన్ చేయవచ్చు.
       *[other] ఈ నమోదు మరో { $others } నమోదులకు లింక్ అయింది. దాన్ని దాచితే మొత్తం { $total } వ్యూస్, వెతుకులాట, కొత్త ఏజెంట్ అభ్యర్థనల నుండి దాచబడతాయి. మీ వ్యాయామ డేటా అలాగే ఉంటుంది. "దాచినవి చూపండి" ఎప్పుడైనా ఆన్ చేయవచ్చు.
    }

journal.window.facets.activities.hide.group.confirm.cancel = కనిపించేలా ఉంచండి

journal.window.facets.activities.hide.group.confirm.title = మొత్తం { $count } వ్యాయామ నమోదులను దాచాలా?

journal.window.facets.activities.history.changed.fields = { $field_group ->
   *[title] మీరు శీర్షికను మార్చారు
    [description] మీరు వివరణను మార్చారు
    [details] మీరు దాని గురించి మీ వృత్తాంతాన్ని మార్చారు
    [title-description] మీరు శీర్షికను, వివరణను మార్చారు
    [title-details] మీరు శీర్షికను, దాని గురించి మీ వృత్తాంతాన్ని మార్చారు
    [description-details] మీరు వివరణను, దాని గురించి మీ వృత్తాంతాన్ని మార్చారు
    [title-description-details] మీరు శీర్షికను, వివరణను, దాని గురించి మీ వృత్తాంతాన్ని మార్చారు
}

journal.window.facets.activities.history.changed.unclassified = మీరు మార్చారు{ $slot1 }

journal.window.facets.activities.history.corrected.lines = { $quantity ->
    [one] 1 లైన్‌ను ఎవరు అన్నారో మీరు సరిచేశారు
   *[other] { $count } లైన్‌లను ఎవరు అన్నారో మీరు సరిచేశారు
}

journal.window.facets.activities.history.found.stream = { $stream_name } నుండి వచ్చిన సెగ్మెంట్‌లలో దొరికింది

journal.window.facets.activities.history.remove.description = తీసివేయండి: { $recorded_change }

journal.window.facets.activities.history.suggested.agent = { $agent } సూచించారు

journal.window.facets.activities.history.undo.receipt = ఎడిట్ అన్‌డూ అయింది. ఈ రోజు రోజువారీ సారాంశం అప్‌డేట్ అవుతోంది.

journal.window.facets.activities.history.undo.receipt.body = ఎడిట్ అన్‌డూ అయింది.

journal.window.facets.activities.history.undo.subline = సమయం కలిసే కార్యకలాపాలను కూడా మునుపటి స్థితికి తీసుకెళ్తుంది.

journal.window.facets.activities.line.correction.help = మీరు ఎంచుకున్న లైన్‌లకే మీ సమాధానం వర్తిస్తుంది. వాటి గొంతులకు కాదు. మీ జర్నల్‌కు ఒక గొంతు నేర్పడానికి లేదా తెలిసిన గొంతులను చక్కబెట్టడానికి { $speakers_start }మాట్లాడిన వారు{ $speakers_end } పేజీకి వెళ్ళండి.

journal.window.facets.activities.line.drawer.count = { $quantity ->
    [one] 1 లైన్
   *[other] { $count } లైన్‌లు
}

journal.window.facets.activities.line.play.time = { $time } వద్ద లైన్‌ను ప్లే చేయండి

journal.window.facets.activities.line.question.selected = { $quantity ->
    [one] మీరు ఎంచుకున్న లైన్‌ను ఎవరు అన్నారు?
   *[other] మీరు ఎంచుకున్న { $count } లైన్‌లను ఎవరు అన్నారు?
}

journal.window.facets.activities.months.short.apr = ఏప్రి

journal.window.facets.activities.months.short.aug = ఆగ

journal.window.facets.activities.months.short.dec = డిసెం

journal.window.facets.activities.months.short.feb = ఫిబ్ర

journal.window.facets.activities.months.short.jan = జన

journal.window.facets.activities.months.short.jul = జూలై

journal.window.facets.activities.months.short.jun = జూన్

journal.window.facets.activities.months.short.mar = మార్చి

journal.window.facets.activities.months.short.may = మే

journal.window.facets.activities.months.short.nov = నవం

journal.window.facets.activities.months.short.oct = అక్టో

journal.window.facets.activities.months.short.sep = సెప్టెం

journal.window.facets.activities.people.recorded.more = { $quantity ->
    [one] { $first_person }, { $second_person } మరియు మరో 1 వ్యక్తితో
   *[other] { $first_person }, { $second_person } మరియు మరో { $others } వ్యక్తులతో
}

journal.window.facets.activities.people.recorded.one = { $person } తో

journal.window.facets.activities.people.recorded.two = { $first_person } మరియు { $second_person } తో

journal.window.facets.activities.response.detail.disallowed.fields = ప్యాచ్ ("patch")లో అనుమతి లేని ఫీల్డ్‌లు ఉన్నాయి: { $field_list }

journal.window.facets.activities.response.detail.previous.answer.unreadable = ఈ సవరణకు ముందు ఉన్న సమాధానం చదవడం సాధ్యం కాలేదు: { $read_error }

journal.window.facets.activities.response.detail.segment.outside.activity = { $segment_path } ఈ కార్యకలాపానికి చెందిన సెగ్మెంట్ కాదు

journal.window.facets.activities.response.error.detail.activities.couldn.t.be.updated.right = కార్యకలాపాలు వాడుకలో ఉన్నాయి. ఇప్పుడు అప్‌డేట్ చేయలేం. కాసేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.window.facets.activities.response.error.detail.day.must.not.be.after.today = రోజు ఈ రోజు కంటే తర్వాత ఉండకూడదు

journal.window.facets.activities.response.error.detail.day.not.found = రోజు దొరకలేదు

journal.window.facets.activities.response.error.detail.each.line.names.its.stream.segment = ప్రతి లైన్‌లో ప్రవాహం, సెగ్మెంట్, మూలం, sentence_id ఉండాలి

journal.window.facets.activities.response.error.detail.facet.must.not.be.empty = ఫాసెట్ ఖాళీగా ఉండకూడదు

journal.window.facets.activities.response.error.detail.invalid.month.format.expected.yyyymm = చెల్లని నెల ఆకృతి, { $slot1 } అయి ఉండాలి

journal.window.facets.activities.response.error.detail.lines.must.be.a.list.of = lines ఫీల్డ్‌లో లైన్‌ల జాబితా ఉండాలి

journal.window.facets.activities.response.error.detail.only.a.record.in.a.group = కనీసం రెండు నమోదులు ఉన్న సమూహం నుంచే ఒక నమోదును వేరు చేయవచ్చు

journal.window.facets.activities.response.error.detail.patch.must.be.a.non.empty = ప్యాచ్ ("patch") ఖాళీ కాని ఆబ్జెక్ట్ అయి ఉండాలి

journal.window.facets.activities.response.error.detail.patch.must.not.be.empty = ప్యాచ్ ("patch") ఖాళీగా ఉండకూడదు

journal.window.facets.activities.response.error.detail.playback.must.be.true.or.false = playback విలువ true లేదా false అయి ఉండాలి

journal.window.facets.activities.response.error.detail.position.timestamp.and.actor.name.the = తీసివేయాల్సిన సవరణను position, timestamp, actor గుర్తిస్తాయి

journal.window.facets.activities.response.error.detail.removing.an.edit.needs.the.owner = సవరణను మీరే తీసివేయగలరు

journal.window.facets.activities.response.error.detail.saying.who.said.a.line.needs = లైన్‌ను ఎవరు అన్నారో మీరే చెప్పగలరు

journal.window.facets.activities.response.error.detail.separating.a.group.needs.the.owner = సమూహాన్ని మీరే వేరు చేయగలరు

journal.window.facets.activities.response.error.detail.source.must.be.user = మూలం { $slot1 } అయి ఉండాలి

journal.window.facets.activities.response.error.detail.speaker.is.kind.owner.kind.person = మాట్లాడిన వారు { $slot1 }, { $slot2 } లేదా { $slot3 }

journal.window.facets.activities.response.error.detail.title.must.not.be.empty = శీర్షిక ఖాళీగా ఉండకూడదు

journal.window.facets.activities.response.error.message.activities.couldn.t.be.updated.right = కార్యకలాపాలు వాడుకలో ఉన్నాయి. ఇప్పుడు అప్‌డేట్ చేయలేం. కాసేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.window.facets.activities.response.error.message.only.you.can.remove.a.correction = ఒక దిద్దుబాటును మీరు మాత్రమే తీసివేయగలరు.

journal.window.facets.activities.response.error.message.only.you.can.say.who.said = ఈ లైన్‌లను ఎవరు అన్నారో మీరు మాత్రమే చెప్పగలరు.

journal.window.facets.activities.response.error.message.only.you.can.separate.a.group = ఒక సమూహాన్ని మీరు మాత్రమే వేరు చేయగలరు.

journal.window.facets.activities.response.error.message.that.activity.couldn.t.be.created = ఆ కార్యకలాపం ఇప్పటికే ఉంది. అందుకే సృష్టించలేకపోయాం.

journal.window.facets.activities.response.error.message.that.activity.isn.t.in.the = ఆ కార్యకలాపం ఆ ఫాసెట్‌లో లేదు.

journal.window.facets.activities.response.error.message.that.activity.setting.couldn.t.be = ఆ కార్యకలాపం సెట్టింగ్‌ను ఉపయోగించడం సాధ్యం కాలేదు.

journal.window.facets.activities.response.error.message.that.day.couldn.t.be.used = ఆ రోజును ఉపయోగించడం సాధ్యం కాలేదు.

journal.window.facets.activities.response.error.message.that.edit.couldn.t.be.removed = ఆ సవరణను తీసివేయడం సాధ్యం కాలేదు.

journal.window.facets.activities.response.error.message.that.month.couldn.t.be.used = ఆ నెలను ఉపయోగించలేకపోయింది.

journal.window.facets.activities.response.error.message.that.request.didn.t.finish = ఆ అభ్యర్థన పూర్తి కాలేదు.

journal.window.facets.activities.response.error.message.this.isn.t.grouped.with.anything = ఇది ఏ సమూహంలోనూ లేదు.

journal.window.facets.activities.response.error.message.this.record.is.being.moved.you = ఈ నమోదును తరలిస్తున్నారు. అది పూర్తయ్యాక సవరించవచ్చు.

journal.window.facets.activities.response.error.message.who.said.those.lines.couldn.t = ఆ లైన్‌లను ఎవరు అన్నారో సేవ్ చేయడం సాధ్యం కాలేదు.

journal.window.facets.activities.scope.selected.facet = { $facet_name } చూపిస్తోంది

journal.window.facets.activities.timeline.item.hidden = { $time_range }, { $facet_name }, దాచబడింది: { $activity_title }

journal.window.facets.activities.timeline.item.hidden.source = { $time_range }, { $facet_name }, { $stream_name }, దాచబడింది: { $activity_title }

journal.window.facets.activities.timeline.item.visible = { $time_range }, { $facet_name }: { $activity_title }

journal.window.facets.activities.timeline.item.visible.source = { $time_range }, { $facet_name }, { $stream_name }: { $activity_title }

journal.window.facets.activities.tip.body = మీ రికార్డింగ్‌లు, స్క్రీన్‌లు, నోట్‌లు, ఫోటోల నుండి వచ్చిన విడివిడి కాలవ్యవధులే కార్యకలాపాలు. ఒక్కోటి ఒక ఫాసెట్‌లో ఉంటుంది. ఒకటి లేదా ఎక్కువ కార్యకలాపాలు పెద్ద కథలో భాగమైతే మీ జర్నల్ వాటిని అనుభవాల కింద కూడా సమూహం చేస్తుంది.

journal.window.facets.activities.tip.dismiss = అర్థమైంది

journal.window.facets.activities.tip.heading = కార్యకలాపాలు అంటే ఏమిటి

journal.window.facets.activities.tip.schematic.activity = ఒక కార్యకలాపం

journal.window.facets.activities.tip.schematic.activity.sub = ఒక ఫాసెట్‌లో ఒక పనిపై గడిపిన సమయం

journal.window.facets.activities.tip.schematic.experience = అనుభవం

journal.window.facets.activities.tip.schematic.experience.sub = ముఖ్యమైనవైతే ఇక్కడ సమూహం అవుతాయి

journal.window.facets.activities.tip.schematic.segments = సెగ్మెంట్‌లు

journal.window.facets.activities.tip.schematic.segments.sub = రికార్డింగ్‌లు, స్క్రీన్‌లు, ఫోటోలు

journal.window.facets.activities.window.explanation.a.line.shows.the.wrong.person = ఒక లైన్‌ను తప్పు వ్యక్తికి ఆపాదించారు

journal.window.facets.activities.window.explanation.activities.appear.here.a.little.while = కార్యకలాపాలు ముగిసిన కాసేపటికి ఇక్కడ కనిపిస్తాయి. మరింత సమాచారం వచ్చేకొద్దీ అవి విస్తరించవచ్చు.

journal.window.facets.activities.window.explanation.added.with.the.solstone.command = solstone కమాండ్‌తో చేర్చబడింది

journal.window.facets.activities.window.explanation.as.the.day.goes.on.activities = రోజు సాగేకొద్దీ, మీరు పంచుకునేదాని నుండి కార్యకలాపాలు ఇక్కడ కనిపిస్తాయి.

journal.window.facets.activities.window.explanation.can.t.be.read.right.now = ఇప్పుడు చదవలేం

journal.window.facets.activities.window.explanation.changed.with.the.solstone.command = solstone కమాండ్‌తో మార్చబడింది

journal.window.facets.activities.window.explanation.couldn.t.load.the.people.in = మీ జర్నల్‌లోని వ్యక్తుల జాబితా లోడ్ కాలేదు.

journal.window.facets.activities.window.explanation.couldn.t.remove.that.try.again = దాన్ని తీసివేయలేకపోయింది. కాసేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.window.facets.activities.window.explanation.couldn.t.save.that.try.again = దాన్ని సేవ్ చేయలేకపోయింది. కాసేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.window.facets.activities.window.explanation.couldn.t.save.your.changes.are = సేవ్ కాలేదు. మీ మార్పులు ఇక్కడే ఉన్నాయి. మళ్ళీ ప్రయత్నించండి.

journal.window.facets.activities.window.explanation.found.in.segments.from.an.unknown = తెలియని మూలం నుండి వచ్చిన సెగ్మెంట్‌లలో దొరికింది

journal.window.facets.activities.window.explanation.found.in.segments.from.more.than = ఒకటి కంటే ఎక్కువ మూలాల నుండి వచ్చిన సెగ్మెంట్‌లలో దొరికింది

journal.window.facets.activities.window.explanation.grew.as.more.of.it.came = మరింత సమాచారం రావడంతో విస్తరించింది

journal.window.facets.activities.window.explanation.hidden.it.s.still.in.your = వ్యూలు, సెర్చ్, కొత్త ఏజెంట్ అభ్యర్థనల నుండి దాచబడింది. ఇది ఇంకా మీ జర్నల్‌లో ఉంది.

journal.window.facets.activities.window.explanation.hidden.with.the.solstone.command = solstone కమాండ్‌తో దాచబడింది

journal.window.facets.activities.window.explanation.it.won.t.join.this.group = ఇది ఈ సమూహంలో మళ్ళీ చేరదు. ఏమీ తొలగించబడదు.

journal.window.facets.activities.window.explanation.lines.your.journal.credits.to.you = మీ జర్నల్ మీకు ఆపాదించే లైన్‌లు

journal.window.facets.activities.window.explanation.more.than.one.source = ఒకటి కంటే ఎక్కువ మూలాలు

journal.window.facets.activities.window.explanation.no.activities.on.this.day = ఆ రోజు కార్యకలాపాలు లేవు

journal.window.facets.activities.window.explanation.no.longer.in.your.journal = మీ జర్నల్‌లో ఇక లేదు

journal.window.facets.activities.window.explanation.no.one.in.your.journal.matches = మీ శోధనకు సరిపోయే వ్యక్తి మీ జర్నల్‌లో లేరు.

journal.window.facets.activities.window.explanation.on.your.calendar.then = అప్పుడు మీ క్యాలెండర్‌లో

journal.window.facets.activities.window.explanation.other.facets.have.activities.on.this = ఆ రోజు ఇతర ఫాసెట్‌లలో కార్యకలాపాలు ఉన్నాయి.

journal.window.facets.activities.window.explanation.part.of.it.removed = దానిలో కొంత తీసివేయబడింది

journal.window.facets.activities.window.explanation.pick.an.activity.to.see.what = దేనిపై ఆధారపడి ఉందో చూడటానికి ఒక కార్యకలాపాన్ని ఎంచుకోండి.

journal.window.facets.activities.window.explanation.say.it.the.way.you.d = స్నేహితుడికి చెప్పినట్లు చెప్పండి: ఎవరు ఏం చేశారు, ఏం నిర్ణయించారు, ఇంకా ఏం తేలలేదు.

journal.window.facets.activities.window.explanation.seen.as.cancelled.or.declined = రద్దు అయినట్టు లేదా నిరాకరించినట్టు కనిపించింది

journal.window.facets.activities.window.explanation.some.of.those.lines.aren.t = ఆ లైన్‌లలో కొన్ని ఈ కార్యకలాపానికి చెందినవి కావు.

journal.window.facets.activities.window.explanation.someone.i.don.t.know =నాకు తెలియని వ్యక్తి

journal.window.facets.activities.window.explanation.tell.your.journal.in.your.own = మీ మాటల్లో మీ జర్నల్‌కు చెప్పండి

journal.window.facets.activities.window.explanation.that.changed.since.it.was.shown = చూపించిన తర్వాత అది మారింది. ఇప్పుడు ఇలా ఉంది.

journal.window.facets.activities.window.explanation.that.person.can.t.be.chosen = ఆ వ్యక్తిని ఎంచుకోలేం. వేరొకరిని ఎంచుకోండి, లేదా మీకు తెలియని వ్యక్తిని ఎంచుకోండి.

journal.window.facets.activities.window.explanation.the.journal.adds.activities.as.it = మీరు పంచుకున్న సమాచారాన్ని పరిశీలిస్తూ జర్నల్ కార్యకలాపాలను చేర్చుతుంది.

journal.window.facets.activities.window.explanation.these.lines.can.t.take.an = ఈ లైన్‌లను ఎవరు అన్నారో నమోదు చేయలేరు. బదులుగా ఏమి జరిగిందో మీ జర్నల్‌కు చెప్పవచ్చు.

journal.window.facets.activities.window.explanation.these.lines.have.changed.since.they = చూపించిన తర్వాత ఈ లైన్‌లు మారాయి. వెనక్కి వెళ్లి వాటిని మళ్ళీ తెరవండి.

journal.window.facets.activities.window.explanation.this.was.a.recording.or.video = ఇది ప్లే అవుతున్న రికార్డింగ్ లేదా వీడియో

journal.window.facets.activities.window.explanation.tick.the.lines.you.want.to = ముందు సరిచేయాలనుకున్న లైన్‌లను ఎంచుకోండి.

journal.window.facets.activities.window.explanation.unhidden.with.the.solstone.command = solstone కమాండ్‌తో మళ్ళీ చూపబడింది

journal.window.facets.activities.window.explanation.unhide.the.day.on.the.body = శరీరం వ్యూలో ఆ రోజును మళ్ళీ చూపండి

journal.window.facets.activities.window.explanation.what.it.s.based.on = దేనిపై ఆధారపడి ఉంది

journal.window.facets.activities.window.explanation.who.said.the.lines.you.ticked = మీరు ఎంచుకున్న లైన్‌లను ఎవరు అన్నారు?

journal.window.facets.activities.window.explanation.yes.it.was.playing = అవును, అది ప్లే అవుతోంది

journal.window.facets.activities.window.explanation.you.hid.this.day.s.body = మీరు ఎంచుకున్న రోజు శరీర డేటాను దాచారు

journal.window.facets.activities.window.explanation.you.said.this.was.a.recording = ఇది ప్లే అవుతున్న రికార్డింగ్ లేదా వీడియో అని మీరు చెప్పారు

journal.window.facets.activities.window.explanation.you.told.your.journal.what.happened = ఏమి జరిగిందో మీరు మీ జర్నల్‌కు చెప్పారు

journal.window.facets.activities.window.explanation.your.account.of.it = దాని గురించి మీ వృత్తాంతం

journal.window.facets.activities.window.explanation.your.earlier.answers.about.who.spoke = గత సమాధానాలు చదవడం సాధ్యం కాలేదు. ఈ సమాధానం సేవ్ కాలేదు.

journal.window.facets.activities.window.explanation.your.journal.doesn.t.know.which = మీరు ఎవరనేది మీ జర్నల్‌కు ఇంకా తెలియదు. అందుకే ఈ లైన్‌లను మీవిగా గుర్తించలేకపోతుంది.

journal.window.facets.activities.window.explanation.your.journal.will.think.this.through = మీరు చూసిన లేదా విన్న దానిగా, వేరే ఎవరూ పాల్గొనకుండా, మీ జర్నల్ దీన్ని మళ్ళీ ఆలోచిస్తుంది.

journal.window.facets.awareness.response.detail.multiple.import.answers = { $slot1 }లో ఒక్కటే ఇవ్వండి. అందినవి: { $answer_list }

journal.window.facets.awareness.response.detail.unknown.section = awarenessలో '{ $section_name }' విభాగం లేదు

journal.window.facets.awareness.response.detail.unreadable.settings = { $settings_path } వద్ద ఉన్న మీ సెట్టింగ్‌ల ఫైల్ చదవలేకపోయింది. మీ సెట్టింగ్‌లు మారలేదు. ఫైల్‌ను బాగుచేయండి, లేదా బ్యాకప్ నుండి { $slot3 } రీస్టోర్ చేయండి, తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.facets.awareness.response.error.detail.kind.is.required = kind ఫీల్డ్ తప్పనిసరి

journal.window.facets.awareness.response.error.detail.no.request.body = అభ్యర్థనలో డేటా లేదు

journal.window.facets.awareness.response.error.detail.request.body.must.be.a.json = అభ్యర్థనలోని డేటా { $slot1 } ఆబ్జెక్ట్ అయి ఉండాలి

journal.window.facets.awareness.response.error.message.a.required.field.is.missing = తప్పనిసరి ఫీల్డ్ లేదు.

journal.window.facets.awareness.response.error.message.one.of.those.values.couldn.t = ఆ విలువల్లో ఒకదాన్ని ఉపయోగించలేకపోయింది.

journal.window.facets.awareness.response.error.message.that.json.request.couldn.t.be = ఆ { $slot1 } అభ్యర్థన చదవడం సాధ్యం కాలేదు.

journal.window.facets.awareness.response.error.message.that.part.of.your.journal.couldn = మీ జర్నల్‌లో ఆ భాగం దొరకలేదు.

journal.window.facets.awareness.response.error.message.that.request.didn.t.finish = ఆ అభ్యర్థన పూర్తి కాలేదు.

journal.window.facets.awareness.response.error.message.that.request.had.no.data.in = ఆ అభ్యర్థనలో డేటా లేదు.

journal.window.facets.awareness.response.error.message.the.awareness.operation.is.busy = awareness ఆపరేషన్ జరుగుతోంది.

journal.window.facets.awareness.response.error.message.your.settings.couldn.t.be.read = మీ సెట్టింగ్‌లను చదవడం సాధ్యం కాలేదు.

journal.window.facets.awareness.response.imports.busy.detail = దిగుమతులు జరుగుతున్నాయి. మళ్ళీ ప్రయత్నించండి

journal.window.facets.awareness.response.one.import.answer = { $slot1 }లో ఒక్కటే ఇవ్వండి

journal.window.facets.curation.ambiguity.question = "{ $ambiguous_name }" అనే పేరుకు సరిపోయేది ఏది?

journal.window.facets.curation.button.label.try.again = మళ్ళీ ప్రయత్నించండి

journal.window.facets.curation.disclosure.label.source.evidence = మూల ఆధారం

journal.window.facets.curation.disclosure.label.technical.details = సాంకేతిక వివరాలు

journal.window.facets.curation.evidence.showing.partial = { $shown_quantity ->
    [one] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $shown } చూపిస్తోంది
   *[other] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $shown } చూపిస్తోంది
}

journal.window.facets.curation.evidence.total.pieces = { $quantity ->
    [one] 1 క్షణం
   *[other] { $count } క్షణాలు
    }

journal.window.facets.curation.facet.additional.names = ఇలా కూడా కనిపించింది: { $alias_list }.

journal.window.facets.curation.facet.create.question = "{ $facet_name }" ఫాసెట్‌ను సృష్టించాలా?

journal.window.facets.curation.facet.create.scope = మీ జర్నల్‌లో కొంత భాగం మీ ఫాసెట్‌లకు సరిగా సరిపోవడం లేదు. కొత్త ఫాసెట్ ఖాళీగా మొదలై భవిష్యత్తు రోజుల నుండి నిండుతుంది. పాత కార్యకలాపాలు ఉన్నచోటే ఉంటాయి, మీరు తర్వాత సెట్టింగ్‌లలో కూడా దాన్ని సృష్టించవచ్చు.

journal.window.facets.curation.facet.dismissed.receipt = "{ $facet_name }" ఫాసెట్‌ను వదిలివేశారు. ఇది మళ్ళీ సూచించబడదు.

journal.window.facets.curation.list.items = { $preceding_items } మరియు { $last_item }

journal.window.facets.curation.pair.combined.receipt = ఒకే గొంతుగా కలపబడింది.

journal.window.facets.curation.pair.confirm.action = గొంతులను కలపండి

journal.window.facets.curation.pair.confirm.body = ఇది వారి గొంతు నమూనాలను శాశ్వతంగా ఒకే గొంతుగా కలుపుతుంది. ప్రస్తుతం మీ ట్రాన్స్క్రిప్ట్‌లలో లేదా వ్యక్తుల్లో ఏదీ మారదు.

journal.window.facets.curation.pair.confirm.cancel = వేరుగా ఉంచండి

journal.window.facets.curation.pair.confirm.title = ఈ రెండు గొంతులను కలపాలా?

journal.window.facets.curation.pair.listen = వినండి

journal.window.facets.curation.placeholder.this.is.a.speaker.label.not = ఇది మాట్లాడిన వారి లేబుల్, పేరు కాదు

journal.window.facets.curation.preview.activities.count = { $quantity ->
    [one] మారిన కార్యకలాపాల నమోదులు: { $count }
   *[other] మారిన కార్యకలాపాల నమోదులు: { $count }
}

journal.window.facets.curation.preview.aliases = అలియాస్‌లు చేర్చబడ్డాయి: { $aliases }

journal.window.facets.curation.preview.emails.count = { $quantity ->
    [one] చేర్చిన ఈమెయిల్ చిరునామాలు: { $count }
   *[other] చేర్చిన ఈమెయిల్ చిరునామాలు: { $count }
}

journal.window.facets.curation.preview.facet.links = { $moved_quantity ->
    [one] ఫాసెట్ లింక్‌లు: { $moved } తరలించబడింది, { $merged_quantity ->
        [one] { $merged } జత అయింది
       *[other] { $merged } జత అయ్యాయి
    }
   *[other] ఫాసెట్ లింక్‌లు: { $moved } తరలించబడ్డాయి, { $merged_quantity ->
        [one] { $merged } జత అయింది
       *[other] { $merged } జత అయ్యాయి
    }
}

journal.window.facets.curation.preview.notes.count = { $quantity ->
    [one] జత చేస్తున్న పేరుకు సంబంధించిన నోట్‌లు: { $count }
   *[other] జత చేస్తున్న పేరుకు సంబంధించిన నోట్‌లు: { $count }
}

journal.window.facets.curation.preview.observations.count = { $quantity ->
    [one] నోట్‌లు తరలించబడ్డాయి: { $count }
   *[other] నోట్‌లు తరలించబడ్డాయి: { $count }
}

journal.window.facets.curation.preview.speaker.labels.count = { $quantity ->
    [one] మాట్లాడిన వారి లేబుల్‌లు మార్చబడ్డాయి: { $count }
   *[other] మాట్లాడిన వారి లేబుల్‌లు మార్చబడ్డాయి: { $count }
}

journal.window.facets.curation.preview.speaker.segments = { $labels_quantity ->
    [one] మాట్లాడిన వారి లేబుల్‌లు అప్‌డేట్ అయ్యాయి: { $labels } లేబుల్, { $corrections_quantity ->
        [one] { $corrections } దిద్దుబాటు
       *[other] { $corrections } దిద్దుబాట్లు
    }
   *[other] మాట్లాడిన వారి లేబుల్‌లు అప్‌డేట్ అయ్యాయి: { $labels } లేబుల్‌లు, { $corrections_quantity ->
        [one] { $corrections } దిద్దుబాటు
       *[other] { $corrections } దిద్దుబాట్లు
    }
}

journal.window.facets.curation.preview.voice.samples = { $added_quantity ->
    [one] గొంతు నమూనాలు తరలించబడ్డాయి: { $added } చేర్చబడింది, { $total_quantity ->
        [one] { $total } మొత్తం
       *[other] { $total } మొత్తం
    }
   *[other] గొంతు నమూనాలు తరలించబడ్డాయి: { $added } చేర్చబడ్డాయి, { $total_quantity ->
        [one] { $total } మొత్తం
       *[other] { $total } మొత్తం
    }
}

journal.window.facets.curation.response.batch.candidate.identity.missing = అభ్యర్థిలో facet, source_slug, లేదా target_slug లేదు

journal.window.facets.curation.response.candidate.absent = అభ్యర్థి దొరకలేదు

journal.window.facets.curation.response.candidate.accept.status = స్థితి{ $slot1 }{ $status } ఉన్న అభ్యర్థిని అంగీకరించలేం

journal.window.facets.curation.response.candidate.dismiss.status = స్థితి{ $slot1 }{ $status } ఉన్న అభ్యర్థిని వదిలివేయలేం

journal.window.facets.curation.response.candidate.kept.name.missing = "{ $name }" ఎంటిటీని "{ $kept }"లో జత చేశారు. ఆ పేరు ఉంచలేదు. ఎంటిటీల పేజీలో "{ $kept }" ఎంటిటీకి "{ $name }" పేరును ప్రత్యామ్నాయంగా చేర్చండి. మళ్ళీ అంగీకరించండి.

journal.window.facets.curation.response.candidate.preview.status = స్థితి{ $slot1 }{ $status } ఉన్న అభ్యర్థి ప్రివ్యూ చూడలేరు

journal.window.facets.curation.response.copy.action.failed = ఆ చర్య పూర్తి కాలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.facets.curation.response.copy.ambiguity.body = "{ $slot1 }" అనే పేరుకు సరిపోయేది ఏది?

journal.window.facets.curation.response.copy.ambiguity.choose.action = "{ $slot1 }" పేరును ఎంచుకోండి

journal.window.facets.curation.response.copy.ambiguity.dismiss.action = వీటిలో ఏదీ కాదు

journal.window.facets.curation.response.copy.ambiguity.origin.label = కనబడిన చోటు

journal.window.facets.curation.response.copy.empty.state = ఇప్పుడు సమీక్షించడానికి ఏమీ లేదు.

journal.window.facets.curation.response.copy.entity.batch.confirm.dismiss.action = అన్నిటినీ వేరుగా ఉంచండి

journal.window.facets.curation.response.copy.entity.batch.confirm.merge.action = అన్నిటినీ జత చేయండి

journal.window.facets.curation.response.copy.entity.batch.dismiss.action = ఎంచుకున్నవాటిని వేరుగా ఉంచండి

journal.window.facets.curation.response.copy.entity.batch.dismiss.lead = ఈ జతలు వేరుగా ఉంచబడతాయి:

journal.window.facets.curation.response.copy.entity.batch.dismiss.summary = { $slot2 }లో { $slot1 } వేరుగా ఉంచారు.

journal.window.facets.curation.response.copy.entity.batch.failed.note = కింద ఇంకా { $slot1 } చూడాల్సి ఉన్నాయి.

journal.window.facets.curation.response.copy.entity.batch.merge.action = ఎంచుకున్నవాటిని జత చేయండి

journal.window.facets.curation.response.copy.entity.batch.merge.lead = ఈ జంటలను జత చేస్తారు. జతలను అన్‌డూ చేయలేం:

journal.window.facets.curation.response.copy.entity.batch.merge.summary = { $slot2 }లో { $slot1 } జత అయ్యాయి.

journal.window.facets.curation.response.copy.entity.body = "{ $slot1 }" మరియు "{ $slot2 }" ఒకే ఎంటిటీలా కనిపిస్తున్నాయి. వాటిని జత చేయాలా?

journal.window.facets.curation.response.copy.entity.cancel.action = రద్దు చేయండి

journal.window.facets.curation.response.copy.entity.confirm.action = జతను నిర్ధారించండి

journal.window.facets.curation.response.copy.entity.dismiss.action = వేరుగా ఉంచండి

journal.window.facets.curation.response.copy.entity.done.for.now.action = ఇప్పటికి పూర్తి

journal.window.facets.curation.response.copy.entity.facets.label = ({ $slot1 } లో)

journal.window.facets.curation.response.copy.entity.group.lede = ఈ { $slot1 } జంటలు ఒకేలా ఉన్నాయి. వాటిని జత చేస్తే పేర్ల విషయంలో స్పష్టత వస్తుంది.

journal.window.facets.curation.response.copy.entity.merge.action = జత చేయండి

journal.window.facets.curation.response.copy.entity.preview.empty = ఈ జత కోసం జర్నల్‌లో మార్పులు అవసరం లేదు.

journal.window.facets.curation.response.copy.entity.preview.errors = కొన్ని సెగ్మెంట్ అప్‌డేట్‌లను చూడాల్సి రావచ్చు.

journal.window.facets.curation.response.copy.entity.preview.lead = జత చేస్తే జరిగే మార్పులు ఇవి. జతను అన్‌డూ చేయలేం.

journal.window.facets.curation.response.copy.entity.progress.label = సమీక్షించినవి: { $slot1 } · మిగిలినవి: { $slot2 }

journal.window.facets.curation.response.copy.entity.select.all.action = అన్నీ ఎంచుకోండి

journal.window.facets.curation.response.copy.entity.show.rest.action = మిగిలినవి చూపండి ({ $slot1 })

journal.window.facets.curation.response.copy.facet.body = ఈ కార్యకలాపానికి మీ ఫాసెట్‌లు సరిగా సరిపోవడం లేదు. "{ $slot1 }" ఫాసెట్‌ను సృష్టించాలా?

journal.window.facets.curation.response.copy.facet.create.action = ఫాసెట్‌ను సృష్టించండి

journal.window.facets.curation.response.copy.facet.dismiss.action = మళ్ళీ సూచించవద్దు

journal.window.facets.curation.response.copy.heading = సూచనలు

journal.window.facets.curation.response.copy.preview.activities = మారిన కార్యకలాపాల నమోదులు

journal.window.facets.curation.response.copy.preview.akas.label = అలియాస్‌లు చేర్చబడ్డాయి

journal.window.facets.curation.response.copy.preview.emails.label = చేర్చిన ఈమెయిల్ చిరునామాలు

journal.window.facets.curation.response.copy.preview.facets.label = ఫాసెట్ లింక్‌లు

journal.window.facets.curation.response.copy.preview.labels = మాట్లాడిన వారి లేబుల్‌లు మార్చబడ్డాయి

journal.window.facets.curation.response.copy.preview.notes.source = జత చేస్తున్న పేరుకు సంబంధించిన నోట్‌లు

journal.window.facets.curation.response.copy.preview.observations.label = నోట్‌లు తరలించబడ్డాయి

journal.window.facets.curation.response.copy.preview.partial = ఈ జత ఫాసెట్ లింక్‌లను, ఫోటోలను కూడా కలుపుతుంది.

journal.window.facets.curation.response.copy.preview.segments.label = మాట్లాడిన వారి లేబుల్‌లు అప్‌డేట్ అయ్యాయి

journal.window.facets.curation.response.copy.preview.voiceprints.label = గొంతు నమూనాలు తరలించబడ్డాయి

journal.window.facets.curation.response.copy.repair.required = { $slot1 } { $slot2 }

journal.window.facets.curation.response.copy.review.restore.action = సమీక్షకు రీస్టోర్ చేయండి

journal.window.facets.curation.response.copy.speaker.body = "{ $slot1 }", "{ $slot2 }" ఒకరే మాట్లాడి ఉండవచ్చు. జత చేయాలా?

journal.window.facets.curation.response.copy.speaker.candidate.pair.body = మీ జర్నల్‌లో రెండు గొంతులు ఒకేలా వినిపిస్తున్నాయి. వాటిని కలపాలా?

journal.window.facets.curation.response.copy.speaker.candidate.pair.dismiss.action = వేరుగా ఉంచండి

journal.window.facets.curation.response.copy.speaker.candidate.pair.intervals.label = కాలవ్యవధులు

journal.window.facets.curation.response.copy.speaker.candidate.pair.merge.action = గొంతులను జత చేయండి

journal.window.facets.curation.response.copy.speaker.candidate.pair.similarity.label = కొసైన్ సారూప్యత

journal.window.facets.curation.response.copy.speaker.candidate.pair.source.label = గొంతు 1

journal.window.facets.curation.response.copy.speaker.candidate.pair.target.label = గొంతు 2

journal.window.facets.curation.response.copy.speaker.dismiss.action = వేరుగా ఉంచండి

journal.window.facets.curation.response.copy.speaker.merge.action = జతను సమీక్షించండి

journal.window.facets.curation.response.detail.missing.field = { $field_name } లేదు

journal.window.facets.curation.response.detail.unknown.group = తెలియని క్యూరేషన్ సమూహం: { $group }

journal.window.facets.curation.response.detail.unreadable.settings = { $settings_path } వద్ద ఉన్న మీ సెట్టింగ్‌ల ఫైల్ చదవలేకపోయింది. మీ సెట్టింగ్‌లు మారలేదు. ఫైల్‌ను బాగుచేయండి, లేదా బ్యాకప్ నుండి { $slot3 } రీస్టోర్ చేయండి, తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.facets.curation.response.entity.busy.detail = ఎంటిటీ జత అభ్యర్థులను ప్రాసెస్ చేస్తున్నారు. మళ్ళీ ప్రయత్నించండి

journal.window.facets.curation.response.error.detail.key.does.not.match.anchor.a = కీ, { $slot1 } విలువతో సరిపోలడం లేదు

journal.window.facets.curation.response.error.detail.key.does.not.match.source.id = కీ, { $slot1 } విలువతో సరిపోలడం లేదు

journal.window.facets.curation.response.error.message.a.required.field.is.missing = తప్పనిసరి ఫీల్డ్ లేదు.

journal.window.facets.curation.response.error.message.one.of.those.values.couldn.t = ఆ విలువల్లో ఒకదాన్ని ఉపయోగించలేకపోయింది.

journal.window.facets.curation.response.error.message.that.entity.operation.couldn.t.be = ఆ ఎంటిటీ ఆపరేషన్ పూర్తి కాలేదు.

journal.window.facets.curation.response.error.message.that.list.isn.t.one.curation = క్యూరేషన్‌లో ఈ జాబితాను పేజీలుగా చూడలేరు.

journal.window.facets.curation.response.error.message.the.entity.operation.is.busy = ఎంటిటీ ఆపరేషన్ జరుగుతోంది.

journal.window.facets.curation.response.error.message.your.settings.couldn.t.be.read = మీ సెట్టింగ్‌లను చదవడం సాధ్యం కాలేదు.

journal.window.facets.curation.response.pair.already.confirmed = నిర్ధారించిన రెండు అభ్యర్థులను జత చేయలేం

journal.window.facets.curation.response.pair.already.merged = ఈ ఇద్దరు అభ్యర్థులను ఇప్పటికే జత చేశారు

journal.window.facets.curation.response.pair.anchor.absent = అభ్యర్థి యాంకర్ దొరకలేదు

journal.window.facets.curation.response.pair.below.threshold = అభ్యర్థుల జంట సమీక్ష పరిమితి కంటే దిగువన ఉంది

journal.window.facets.curation.response.pair.rejected = నిరాకరించిన అభ్యర్థిని జత చేయలేం

journal.window.facets.curation.response.speaker.busy.detail = మాట్లాడిన వారి సూచనలపై పని జరుగుతోంది. మళ్ళీ ప్రయత్నించండి

journal.window.facets.curation.speaker.merge.question = "{ $source_name }" మరియు "{ $target_name }" పేర్లు ఒకే వ్యక్తివి కావచ్చు. వారిని జత చేయాలా?

journal.window.facets.curation.status.text.restore.to.review = మళ్ళీ సమీక్షకు పంపండి

journal.window.facets.curation.suggestion.display.text.another.change.is.in.progress.try = మరో మార్పు జరుగుతోంది. కొద్ది సేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.window.facets.curation.suggestion.display.text.automatic.review = స్వయంచాలక సమీక్ష

journal.window.facets.curation.suggestion.display.text.couldn.t.apply.that.choice.refresh = ఆ ఎంపికను అమలు చేయలేకపోయింది. సూచనలు రిఫ్రెష్ చేసి మళ్ళీ ప్రయత్నించండి.

journal.window.facets.curation.suggestion.display.text.couldn.t.save.that.change.try = ఆ మార్పును సేవ్ చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.facets.curation.suggestion.display.text.facet.suggestions = ఫాసెట్ సూచనలు

journal.window.facets.curation.suggestion.display.text.names.to.clarify = స్పష్టం చేయాల్సిన పేర్లు

journal.window.facets.curation.suggestion.display.text.possible.duplicate.voices = ఒకే గొంతు మళ్ళీ నమోదై ఉండవచ్చు

journal.window.facets.curation.suggestion.display.text.show.more = మరిన్ని చూపండి

journal.window.facets.curation.suggestion.display.text.this.suggestion.or.one.of.its = ఈ సూచన లేదా దీనికి సరిపోలిన వాటిలో ఒకటి ఇక అందుబాటులో లేదు. సూచనలను రిఫ్రెష్ చేయండి.

journal.window.facets.curation.suggestions.accept = అంగీకరించండి

journal.window.facets.curation.suggestions.account.attributed.agent = మీ వృత్తాంతం, { $agent_name } రాసినట్లుగా

journal.window.facets.curation.suggestions.basis.agent.journal.shows = { $agent_name } దీన్ని మీ జర్నల్‌లో గమనించిందని చెబుతోంది

journal.window.facets.curation.suggestions.basis.agent.my.own.work = { $agent_name } తనకు ఇది నేరుగా తెలుసని చెబుతోంది

journal.window.facets.curation.suggestions.basis.agent.outside.source = { $agent_name } దీన్ని మీ జర్నల్ బయట కనుగొందని చెబుతోంది

journal.window.facets.curation.suggestions.basis.agent.owner.said = { $agent_name } మీరు దానికి చెప్పారని చెబుతోంది

journal.window.facets.curation.suggestions.cancel = రద్దు చేయండి

journal.window.facets.curation.suggestions.dismiss = వదిలివేయండి

journal.window.facets.curation.suggestions.earlier.accepted = మీరు దీన్ని అంగీకరించారు

journal.window.facets.curation.suggestions.earlier.agent = మునుపటి ఏజెంట్

journal.window.facets.curation.suggestions.earlier.dismissed = మీరు దీన్ని వదిలివేశారు

journal.window.facets.curation.suggestions.earlier.in.duplicates = "నకళ్లు కావచ్చు" విభాగంలో

journal.window.facets.curation.suggestions.earlier.not.accepted = అంగీకరించబడలేదు

journal.window.facets.curation.suggestions.earlier.stale = ఇప్పటికే మారింది

journal.window.facets.curation.suggestions.edit = సవరించండి

journal.window.facets.curation.suggestions.edit.name.label = పేరు

journal.window.facets.curation.suggestions.filter.empty.agent = { $agent_name } నుంచి పెండింగ్‌లో ఏదీ లేదు.

journal.window.facets.curation.suggestions.filter.only.agent = { $agent_name } నుండి మాత్రమే.

journal.window.facets.curation.suggestions.group = మీ ఏజెంట్‌ల నుంచి

journal.window.facets.curation.suggestions.keep.name = వాడాల్సిన పేరు

journal.window.facets.curation.suggestions.kind.name = ఒక పేరు

journal.window.facets.curation.suggestions.kind.same.person = ఒకే వ్యక్తి

journal.window.facets.curation.suggestions.kind.what.happened = నిజంగా ఏమి జరిగింది

journal.window.facets.curation.suggestions.kind.who.said.it = ఎవరు చెప్పారు

journal.window.facets.curation.suggestions.lines.assigned.named = { $quantity ->
    [one] { $speaker } ఈ లైన్ చెప్పారు
   *[other] { $speaker } ఈ { $count } లైన్‌లు చెప్పారు
}

journal.window.facets.curation.suggestions.lines.assigned.owner = { $quantity ->
    [one] { $speaker_start }మీరు{ $speaker_end } ఈ లైన్ చెప్పారు
   *[other] { $speaker_start }మీరు{ $speaker_end } ఈ { $count } లైన్‌లు చెప్పారు
}

journal.window.facets.curation.suggestions.lines.assigned.unknown = { $quantity ->
    [one] { $speaker_start }మీకు తెలియని ఎవరో{ $speaker_end } ఈ లైన్ చెప్పారు
   *[other] { $speaker_start }మీకు తెలియని ఎవరో{ $speaker_end } ఈ { $count } లైన్‌లు చెప్పారు
}

journal.window.facets.curation.suggestions.name.alias = { $former_name } అనే వ్యక్తిని { $new_name } అని కూడా పిలుస్తారు

journal.window.facets.curation.suggestions.name.change = { $former_name } → { $new_name }

journal.window.facets.curation.suggestions.now = మీ జర్నల్ చెబుతోంది

journal.window.facets.curation.suggestions.now.people = మీ జర్నల్‌లో ఉంది

journal.window.facets.curation.suggestions.ok = సరే

journal.window.facets.curation.suggestions.open = తెరవండి

journal.window.facets.curation.suggestions.open.activity = కార్యకలాపం తెరవండి

journal.window.facets.curation.suggestions.open.duplicates = "నకళ్లు కావచ్చు" తెరవండి

journal.window.facets.curation.suggestions.open.lines = లైన్‌లు తెరవండి

journal.window.facets.curation.suggestions.open.person.name = { $person_name } తెరవండి

journal.window.facets.curation.suggestions.person.facet.membership = { $facet_list } లో

journal.window.facets.curation.suggestions.person.notes.count = { $quantity ->
    [one] 1 నోట్
   *[other] { $count } నోట్‌లు
}

journal.window.facets.curation.suggestions.person.voice.samples.count =
    { $quantity ->
        [one] { $count } గొంతు నమూనా
       *[other] { $count } గొంతు నమూనాలు
    }

journal.window.facets.curation.suggestions.receipt.accepted.alias = { $agent_name } సూచన అంగీకరించబడింది. ఇకపై { $former_name } అనే వ్యక్తిని { $new_name } అని కూడా పిలుస్తారు.

journal.window.facets.curation.suggestions.receipt.accepted.ask = { $agent_name } సూచన అంగీకరించబడింది. మీ జర్నల్ దీని గురించి మళ్ళీ ఆలోచిస్తుంది.

journal.window.facets.curation.suggestions.receipt.accepted.ask.unconfirmed = { $agent_name } సూచన అంగీకరించి సేవ్ చేయబడింది, కాని దీని గురించి మళ్ళీ ఆలోచిస్తుందని మీ జర్నల్ నిర్ధారించలేకపోయింది.

journal.window.facets.curation.suggestions.receipt.accepted.merged.people = { $agent_name } సూచన అంగీకరించబడింది. { $merged_name } మరియు { $kept_name } ఇప్పుడు ఒకే వ్యక్తి, పేరు { $kept_name }.

journal.window.facets.curation.suggestions.receipt.accepted.partial = ఈ కార్యకలాపానికి { $agent_name } సూచన అంగీకరించబడింది. మరికొన్ని కార్యకలాపాలను అప్‌డేట్ చేయలేకపోయాం.

journal.window.facets.curation.suggestions.receipt.accepted.rename = { $agent_name } సూచన అంగీకరించబడింది. { $former_name } ఇప్పుడు { $new_name }.

journal.window.facets.curation.suggestions.receipt.accepted.simple = { $agent_name } సూచన అంగీకరించబడింది.

journal.window.facets.curation.suggestions.receipt.dismissed.agent = వదిలివేయబడింది. { $agent_name } దీన్ని మళ్ళీ సూచిస్తే, మీరు ఇప్పటికే నిరాకరించారని { $agent_name } కు చెప్పబడుతుంది.

journal.window.facets.curation.suggestions.receipt.undone.alias = అన్‌డూ అయింది. { $new_name } ఇక { $former_name } కు మరో పేరు కాదు.

journal.window.facets.curation.suggestions.receipt.undone.rename = అన్‌డూ అయింది. { $new_name } మళ్ళీ { $former_name }.

journal.window.facets.curation.suggestions.retry = మళ్ళీ ప్రయత్నించండి

journal.window.facets.curation.suggestions.same.person.merge.action = "{ $kept_name }"లో జత చేయండి

journal.window.facets.curation.suggestions.show.all = ప్రతి ఏజెంట్‌ను చూపండి

journal.window.facets.curation.suggestions.show.more = మరిన్ని చూపండి

journal.window.facets.curation.suggestions.stale.changed.after.agent = { $agent_name } సూచించిన తర్వాత ఇది మారింది, కాబట్టి అంగీకరించేందుకు ఏమీ లేదు. ఇప్పుడు ఇలా ఉంది:

journal.window.facets.curation.suggestions.stale.chip = ఇప్పటికే మారింది

journal.window.facets.curation.suggestions.stale.pair.changed.after.agent = { $agent_name } దీన్ని సూచించిన తర్వాత { $first_name } లేదా { $second_name } మారింది, కాబట్టి అంగీకరించేందుకు ఏమీ లేదు.

journal.window.facets.curation.suggestions.stale.pair.journal.candidate = { $first_name } మరియు { $second_name } ఒకే వ్యక్తేనా అని మీ జర్నల్ ఇప్పటికే అడుగుతోంది. మీరు "నకళ్లు కావచ్చు" విభాగంలో దీనికి సమాధానం ఇవ్వవచ్చు.

journal.window.facets.curation.suggestions.stale.pair.journal.question = { $first_name } మరియు { $second_name } గురించి మీ జర్నల్‌కు సొంత ప్రశ్న ఉంది, కాబట్టి ఇక్కడ అంగీకరించేందుకు ఏమీ లేదు.

journal.window.facets.curation.suggestions.stale.pair.owner.answered = మీరు ఇప్పటికే { $first_name } మరియు { $second_name } విడివిడిగా ఉంచారు, కాబట్టి అంగీకరించేందుకు ఏమీ లేదు.

journal.window.facets.curation.suggestions.suggested = సూచన

journal.window.facets.curation.suggestions.then = మీరు అంగీకరిస్తే

journal.window.facets.curation.suggestions.then.account.days = మీ వృత్తాంతాన్ని పరిగణనలోకి తీసుకుని మీ జర్నల్ ఈ కార్యకలాపం గురించి, అలాగే { $affected_days } గురించి మళ్ళీ ఆలోచిస్తుంది.

journal.window.facets.curation.suggestions.then.activities.days =
    { $quantity ->
    [one] మీ జర్నల్ ఈ కార్యకలాపం గురించి, అలాగే { $affected_days } గురించి మళ్ళీ ఆలోచిస్తుంది.
   *[other] మీ జర్నల్ ఈ { $count } కార్యకలాపాల గురించి, అలాగే { $affected_days } గురించి మళ్ళీ ఆలోచిస్తుంది.
}

journal.window.facets.curation.suggestions.then.alias.name = మీ జర్నల్ ఈ వ్యక్తిని { $new_name } అని కూడా పిలుస్తుంది. మునుపటి వెర్షన్ వెర్షన్ చరిత్రలోనే ఉంటుంది. అక్కడ దాన్ని రీస్టోర్ చేయవచ్చు.

journal.window.facets.curation.suggestions.then.merge.people = మీ జర్నల్ { $kept_name } పేరుతో ఒకే వ్యక్తిని ఉంచుతుంది. { $merged_name } కూడా ఆ వ్యక్తి పేరుగా ఉంటుంది. { $merged_name } పేరుతో జతగా ఉన్నవన్నీ ఆ వ్యక్తికి తరలిస్తుంది. ఈ జతను అన్‌డూ చేయలేం.

journal.window.facets.curation.suggestions.then.retain.previous.name = ఇకపై మీ జర్నల్ ఈ వ్యక్తిని { $new_name } అని పిలుస్తుంది. { $former_name } వెర్షన్ చరిత్రలో ఉంటుంది, అక్కడ మీరు దాన్ని రీస్టోర్ చేయవచ్చు.

journal.window.facets.curation.suggestions.undo = అన్‌డూ చేయండి

journal.window.facets.curation.suggestions.undone.plain = అన్‌డూ అయింది.

journal.window.facets.curation.suggestions.updating = అప్‌డేట్ అవుతోంది…

journal.window.facets.curation.suggestions.why = ఎందుకు

journal.window.facets.curation.text.loading.suggestions = సూచనలు లోడ్ అవుతున్నాయి…

journal.window.facets.curation.visible.text.cluster = సమూహం:

journal.window.facets.curation.visible.text.could.not.load.suggestions = సూచనలు లోడ్ చేయలేకపోయింది.

journal.window.facets.curation.visible.text.day = రోజు:

journal.window.facets.curation.visible.text.loading.suggestions = సూచనలు లోడ్ అవుతున్నాయి…

journal.window.facets.curation.visible.text.segment = సెగ్మెంట్:

journal.window.facets.curation.visible.text.source = మూలం:

journal.window.facets.curation.visible.text.stream = ప్రవాహం:

journal.window.facets.curation.window.explanation.a.close.spelling.match.was.chosen = స్పెల్లింగ్ దగ్గరగా ఉండటంతో స్వయంచాలకంగా ఎంచుకుంది

journal.window.facets.curation.window.explanation.couldn.t.accept.that.so.nothing = దాన్ని అంగీకరించలేకపోయింది, కాబట్టి ఏమీ మారలేదు. కాసేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.window.facets.curation.window.explanation.couldn.t.load.what.your.agents = మీ ఏజెంట్‌లు సూచించినది లోడ్ చేయలేకపోయింది.

journal.window.facets.curation.window.explanation.couldn.t.undo.that.because.you = మీరు ఆ తర్వాత దాన్ని మార్చారు కాబట్టి అన్‌డూ చేయలేకపోయాం. మీ మార్పు అలాగే ఉంటుంది.

journal.window.facets.curation.window.explanation.earlier.from.your.agents = మీ ఏజెంట్‌ల నుండి ముందటివి

journal.window.facets.curation.window.explanation.merge.them.into.one.person = వారిని ఒకే వ్యక్తిగా జత చేయండి

journal.window.facets.curation.window.explanation.possible.duplicate.speaker.names = ఒకటే కావచ్చని గుర్తించిన మాట్లాడిన వారి పేర్లు

journal.window.facets.curation.window.explanation.saved.for.some.activities = కొన్ని కార్యకలాపాలకు సేవ్ అయింది

journal.window.facets.curation.window.explanation.that.didn.t.go.through.try = అది జరగలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.facets.curation.window.explanation.the.names.have.little.in.common = పేర్ల మధ్య పోలిక తక్కువగా ఉంది

journal.window.facets.curation.window.explanation.the.suggested.entity.is.no.longer = సూచించిన ఎంటిటీ ఇక ఇక్కడ లేదు

journal.window.facets.curation.window.explanation.the.suggested.entity.is.not.a = ఇక్కడ సూచించిన వాటిలో ఏదీ వ్యక్తిగా సేవ్ కాలేదు. వాటిలో ఏదైనా వ్యక్తి అయితే, ఎంటిటీల వ్యూలో దాని రకాన్ని వ్యక్తిగా సెట్ చేయండి.

journal.window.facets.curation.window.explanation.this.can.t.be.accepted.right = దీన్ని ఇప్పుడు అంగీకరించలేం.

journal.window.facets.curation.window.explanation.this.was.a.recording.or.video = ఇది ప్లే అవుతున్న రికార్డింగ్ లేదా వీడియో

journal.window.facets.curation.window.explanation.undone.but.your.journal.couldn.t = అన్‌డూ అయింది, కాని దీని గురించి మళ్ళీ ఆలోచిస్తుందని మీ జర్నల్ నిర్ధారించలేకపోయింది.

journal.window.facets.curation.window.explanation.undone.your.journal.will.think.about = అన్‌డూ అయింది. ఆ మార్పు లేకుండా మీ జర్నల్ దీని గురించి మళ్ళీ ఆలోచిస్తుంది.

journal.window.facets.curation.window.explanation.what.you.accept.is.kept.as = మీరు అంగీకరించింది మీ సొంత వృత్తాంతంగా ఉంచబడుతుంది.

journal.window.facets.curation.window.explanation.you.accepted.it.then.undid.it = మీరు దీన్ని అంగీకరించి, తర్వాత అన్‌డూ చేశారు

journal.window.facets.curation.window.explanation.you.kept.them.separate = మీరు వారిని విడివిడిగా ఉంచారు

journal.window.facets.curation.window.explanation.your.account.of.it = దాని గురించి మీ వృత్తాంతం

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so = మీ జర్నల్ స్పందించలేదు. పని ఇప్పటికే పూర్తయి ఉండవచ్చు. మళ్ళీ ప్రయత్నించినా రెండుసార్లు జరగదు.

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so.variant2 = మీ జర్నల్ సమాధానం ఇవ్వలేదు, కాబట్టి ఇది ఇప్పటికే అంగీకరించబడి ఉండవచ్చు. మళ్ళీ ప్రయత్నిస్తే రెండుసార్లు అంగీకరించదు.

journal.window.facets.curation.window.explanation.your.journal.will.think.this.through = మీరు చూసిన లేదా విన్న దానిగా, వేరే ఎవరూ పాల్గొనకుండా, మీ జర్నల్ దీని గురించి మళ్ళీ ఆలోచిస్తుంది.

journal.window.facets.experiences.action.add = చేర్చండి

journal.window.facets.experiences.action.back.to.list = జాబితాకు తిరిగి వెళ్ళండి

journal.window.facets.experiences.action.cancel = రద్దు చేయండి

journal.window.facets.experiences.action.done = పూర్తి

journal.window.facets.experiences.action.edit = ఎడిట్ చేయండి

journal.window.facets.experiences.action.edit.activities = కార్యకలాపాలను చేర్చండి లేదా తీసివేయండి

journal.window.facets.experiences.action.hide = దాచండి

journal.window.facets.experiences.action.load.more = పాత అనుభవాలను లోడ్ చేయండి

journal.window.facets.experiences.action.new = కొత్త అనుభవం

journal.window.facets.experiences.action.open.in.activities = కార్యకలాపాల్లో తెరవండి

journal.window.facets.experiences.action.open.photo = ఫోటో తెరవండి

journal.window.facets.experiences.action.open.transcripts = జ్ఞాపకాలలో తెరవండి

journal.window.facets.experiences.action.remove = తీసివేయండి

journal.window.facets.experiences.action.save.changes = మార్పులను సేవ్ చేయండి

journal.window.facets.experiences.action.share = పంచుకోండి

journal.window.facets.experiences.action.show.hidden = దాచినవి చూపండి

journal.window.facets.experiences.action.stop.showing.hidden = దాచినవి చూపడం ఆపండి

journal.window.facets.experiences.action.undo = అన్‌డూ చేయండి

journal.window.facets.experiences.action.unhide = మళ్ళీ చూపండి

journal.window.facets.experiences.activities.alike = వీటిలో కొన్ని కార్యకలాపాలు ఒకేలా కనిపిస్తున్నాయి, కాబట్టి వాటిని ఇక్కడ తీసివేయలేరు. అక్కడ ఏముందో చూడటానికి ఆ రోజును చూడండి.

journal.window.facets.experiences.activities.cross.helper = ఇతర ఫాసెట్‌లలో సమయానికి దగ్గరగా ఉన్న కార్యకలాపాలను చూపుతుంది. ఈ అనుభవం { $facet_name }లోనే ఉంటుంది.

journal.window.facets.experiences.activities.cross.toggle = ఇతర ఫాసెట్‌ల కార్యకలాపాలను చేర్చండి

journal.window.facets.experiences.activities.heading = ఈ అనుభవంలోని కార్యకలాపాలు

journal.window.facets.experiences.activities.included = చేర్చబడినవి

journal.window.facets.experiences.activities.nearby.cross = మీ ఫాసెట్‌లలో సమయానికి దగ్గరగా ఉన్న కార్యకలాపాలు

journal.window.facets.experiences.activities.nearby.empty.cross = మీ ఫాసెట్‌లలో సమయానికి దగ్గరగా ఉన్న ఇతర కార్యకలాపాలు లేవు.

journal.window.facets.experiences.activities.nearby.empty.facet = { $facet_name }లో సమయానికి దగ్గరగా ఉన్న ఇతర కార్యకలాపాలు లేవు.

journal.window.facets.experiences.activities.nearby.facet = { $facet_name }లో సమయానికి దగ్గరగా ఉన్న కార్యకలాపాలు

journal.window.facets.experiences.activities.remove.note = కార్యకలాపాన్ని తీసివేస్తే మీ జర్నల్ దాన్ని ఆటోమేటిక్‌గా మళ్ళీ చేర్చదు.

journal.window.facets.experiences.detail.not.found = ఈ అనుభవం మీ జర్నల్‌లో కనబడలేదు. మీరు జాబితా నుండి మరొకటి ఎంచుకోవచ్చు.

journal.window.facets.experiences.activities.update.error = కార్యకలాపాలను అప్‌డేట్ చేయలేకపోయింది. ఏదీ మారలేదు.

journal.window.facets.experiences.create.day = రోజు

journal.window.facets.experiences.create.error = ఈ అనుభవాన్ని సృష్టించలేకపోయింది. ఏదీ మారలేదు.

journal.window.facets.experiences.create.facet = ఫాసెట్

journal.window.facets.experiences.create.fold.summary = { $quantity ->
    [one] { $source } మూలం నుండి { $count } కార్యకలాపం, { $start } నుండి { $end } వరకు
   *[other] { $source } మూలం నుండి { $count } కార్యకలాపాలు, { $start } నుండి { $end } వరకు
}

journal.window.facets.experiences.create.heading = కొత్త అనుభవం

journal.window.facets.experiences.create.no.activities = ఈ రోజు కార్యకలాపాలు ఏవీ కనబడలేదు.

journal.window.facets.experiences.create.optional.placeholder = మీ జర్నల్ రాయాలంటే ఖాళీగా ఉంచండి

journal.window.facets.experiences.create.pick.activities = సమూహం చేయాల్సిన కార్యకలాపాలను ఎంచుకోండి

journal.window.facets.experiences.create.submit = అనుభవాన్ని సృష్టించండి

journal.window.facets.experiences.create.summary.optional = సారాంశం (ఐచ్ఛికం)

journal.window.facets.experiences.create.title.optional = శీర్షిక (ఐచ్ఛికం)

journal.window.facets.experiences.create.validation.pick = అనుభవం మొదలుపెట్టడానికి కనీసం ఒక కార్యకలాపాన్ని ఎంచుకోండి.

journal.window.facets.experiences.cue.edited = మీరు ఎడిట్ చేశారు

journal.window.facets.experiences.cue.hidden = దాచబడింది

journal.window.facets.experiences.cue.shared.by = పంచుకున్నవారు: { $name }

journal.window.facets.experiences.day.show.all = అన్ని రోజులు చూపండి

journal.window.facets.experiences.detail.placeholder = క్షణాలు, వాటికి ఆధారమైన కార్యకలాపాలను చదవడానికి ఒక అనుభవాన్ని ఎంచుకోండి.

journal.window.facets.experiences.edit.helper = ఈ అనుభవంలో ఆయా కార్యకలాపాలు ఉన్నంత వరకు, మీరు ఎడిట్ చేసిన ఫీల్డ్‌లు మీరు రాసినట్టే ఉంటాయి.

journal.window.facets.experiences.edit.save.error = మీ మార్పులను సేవ్ చేయలేకపోయింది. ఏదీ మారలేదు.

journal.window.facets.experiences.empty.all.body = రోజు ముగిశాక మీ జర్నల్ ముఖ్యమైన సందర్భాలను సమూహం చేస్తుంది. లేదా మీ కార్యకలాపాల్లో దేన్నైనా మీరే ఒక అనుభవంగా సమూహం చేయవచ్చు.

journal.window.facets.experiences.empty.all.heading = ఇంకా అనుభవాలు లేవు

journal.window.facets.experiences.empty.day.create = ఈ రోజు కార్యకలాపాల నుండి ఒకటి సృష్టించండి

journal.window.facets.experiences.empty.day.heading = ఈ రోజు నుండి అనుభవాలు లేవు

journal.window.facets.experiences.empty.day.none.body = ఈ రోజుకు కార్యకలాపాలు వచ్చినప్పుడు ముఖ్యమైన సందర్భాలు ఇక్కడ కనిపిస్తాయి.

journal.window.facets.experiences.empty.day.none.heading = ఈ రోజు అనుభవాలు, కార్యకలాపాలు ఏవీ లేవు

journal.window.facets.experiences.empty.day.view.activities = కార్యకలాపాలు చూడండి

journal.window.facets.experiences.empty.day.with.activities =
    { $quantity ->
        [one] 1 కార్యకలాపం కార్యకలాపాల విభాగంలోనే ఉంది. ముఖ్యమైన సందర్భాలను మాత్రమే మీ జర్నల్ అనుభవాలుగా మారుస్తుంది. లేదా మీరే ఒకటి మొదలుపెట్టవచ్చు.
       *[other] { $count } కార్యకలాపాలు కార్యకలాపాల విభాగంలోనే ఉన్నాయి. ముఖ్యమైన సందర్భాలను మాత్రమే మీ జర్నల్ అనుభవాలుగా మారుస్తుంది. లేదా మీరే ఒకటి మొదలుపెట్టవచ్చు.
    }

journal.window.facets.experiences.empty.facet.body = మీరు చూడగల అనుభవాలు ఇతర ఫాసెట్‌లలో ఉన్నాయి.

journal.window.facets.experiences.empty.facet.heading = { $facet_name }లో అనుభవాలు లేవు

journal.window.facets.experiences.empty.facet.show.all = అన్ని ఫాసెట్‌లు చూపండి

journal.window.facets.experiences.error.access.removed.confirm.shared.memories.came.out.group = వారి యాక్సెస్ తీసివేయబడింది. వారు పంచుకున్న జ్ఞాపకాలు సమూహం నుండి తీసివేయబడ్డాయో మీ జర్నల్ నిర్ధారించలేకపోయింది. పూర్తి చేయడానికి "తీసివేయండి" మళ్ళీ ఎంచుకోండి.

journal.window.facets.experiences.error.account.cant.make.change.space = ఈ ఖాతా ఈ స్పేస్‌కు ఆ మార్పు చేయలేదు.

journal.window.facets.experiences.error.account.host.returned.different.photo = మీ Atmosphere ఖాతా హోస్ట్‌తో ఫోటోను మీ జర్నల్ ధృవీకరించలేకపోయింది.

journal.window.facets.experiences.error.account.member.space = మీ ఖాతా ఈ స్పేస్‌లో సభ్యత్వం పొందలేదు.

journal.window.facets.experiences.error.another.sharing.change.still.progress = పంచుకునే మరో మార్పు ఇంకా జరుగుతోంది.

journal.window.facets.experiences.error.check.experience.being.updated = అనుభవం అప్‌డేట్ అవుతోందో మీ జర్నల్ తనిఖీ చేయలేకపోయింది.

journal.window.facets.experiences.error.choose.between.one.people = ఒకరి నుండి 100 మంది వరకు ఎంచుకోండి.

journal.window.facets.experiences.error.choose.group.name.characters.or.fewer = 120 అక్షరాలు లేదా అంతకంటే తక్కువ ఉన్న సమూహ పేరును ఎంచుకోండి.

journal.window.facets.experiences.error.choose.much.experience.share = అనుభవంలో ఎంత భాగం పంచుకోవాలో ఎంచుకోండి.

journal.window.facets.experiences.error.choose.one.person.or.give.group.name = ఒక వ్యక్తిని ఎంచుకోండి లేదా సమూహానికి పేరు ఇవ్వండి.

journal.window.facets.experiences.error.choose.someone.other.than.own.account = మీ సొంత ఖాతా కాకుండా మరొకరిని ఎంచుకోండి.

journal.window.facets.experiences.error.choose.someone.remove = తీసివేయడానికి ఒకరిని ఎంచుకోండి.

journal.window.facets.experiences.error.confirm.access.space = ఈ స్పేస్‌కు ఎవరికి యాక్సెస్ ఉందో మీ జర్నల్ నిర్ధారించలేకపోయింది.

journal.window.facets.experiences.error.confirm.change.account.host = మీ ఖాతా హోస్ట్‌తో మార్పును మీ జర్నల్ నిర్ధారించలేకపోయింది.

journal.window.facets.experiences.error.confirm.photo.reached.account.host = ఫోటో మీ ఖాతా హోస్ట్‌కు చేరిందో మీ జర్నల్ నిర్ధారించలేకపోయింది.

journal.window.facets.experiences.error.confirm.shared.memories.were.removed.link.still.here = మీరు పంచుకున్న జ్ఞాపకాలు తీసివేయబడ్డాయో మీ జర్నల్ నిర్ధారించలేకపోయింది. లింక్ ఇంకా ఇక్కడే ఉంది.

journal.window.facets.experiences.error.confirm.space.created.try.again.finish.linking = స్పేస్ సృష్టించబడిందో మీ జర్నల్ నిర్ధారించలేకపోయింది. లింక్ పూర్తి చేయడానికి మళ్ళీ ప్రయత్నించండి.

journal.window.facets.experiences.error.experience.changed.being.shared = పంచుకుంటుండగా అనుభవం మారింది.

journal.window.facets.experiences.error.experience.no.visible.activities.share = ఈ అనుభవంలో పంచుకోవడానికి కనిపించే కార్యకలాపాలు లేవు.

journal.window.facets.experiences.error.find.account = మీ జర్నల్ ఆ ఖాతాను కనుగొనలేకపోయింది.

journal.window.facets.experiences.error.find.experience = మీ జర్నల్ ఆ అనుభవాన్ని కనుగొనలేకపోయింది.

journal.window.facets.experiences.error.find.group.member = మీ జర్నల్ ఆ సమూహ సభ్యుడిని కనుగొనలేకపోయింది.

journal.window.facets.experiences.error.find.link = మీ జర్నల్ ఆ లింక్‌ను కనుగొనలేకపోయింది.

journal.window.facets.experiences.error.find.shared.memory = పంచుకున్న ఆ జ్ఞాపకాన్ని మీ జర్నల్ కనుగొనలేకపోయింది.

journal.window.facets.experiences.error.finish.request = అభ్యర్థనను మీ జర్నల్ పూర్తి చేయలేకపోయింది.

journal.window.facets.experiences.error.finish.signing.out = సైన్ అవుట్ పూర్తి చేయలేకపోయింది.

journal.window.facets.experiences.error.forget.sign = మీ సైన్-ఇన్‌ను మీ జర్నల్ మర్చిపోలేకపోయింది.

journal.window.facets.experiences.error.group.choose.space = ఈ సమూహంలో ఒకటి కంటే ఎక్కువ పంచుకున్న జ్ఞాపకాల స్పేస్‌లు ఉన్నాయి. మీకు కావాల్సిన స్పేస్ లింక్ వాడండి.

journal.window.facets.experiences.error.group.no.listing = ఈ సమూహం ఇంకా పంచుకున్న జ్ఞాపకాల స్పేస్‌ను జాబితా చేయలేదు.

journal.window.facets.experiences.error.group.sign.in = ఈ సమూహం జ్ఞాపకాలను ఎవరు చదవగలరో మీ జర్నల్ తనిఖీ చేయడానికి మళ్ళీ Atmosphereలోకి సైన్ ఇన్ చేయండి.

journal.window.facets.experiences.error.invalid.experience.time = అనుభవ సమయం చెల్లదు.

journal.window.facets.experiences.error.invalid.experience.time.range = అనుభవ సమయ పరిధి చెల్లదు.

journal.window.facets.experiences.error.invite.name.shared.memory.space = ఈ ఆహ్వానం పంచుకున్న జ్ఞాపకాల స్పేస్‌ను పేర్కొనలేదు.

journal.window.facets.experiences.error.invite.valid.space.address = ఈ ఆహ్వానంలో చెల్లుబాటు అయ్యే స్పేస్ చిరునామా లేదు.

journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again = ఈ అనుభవంలో ఒక అంశం మారింది. పంచుకునే షీట్‌ను మళ్ళీ తెరవండి.

journal.window.facets.experiences.error.link.sharing.access = ఈ లింక్‌కు పంచుకునే యాక్సెస్ లేదు.

journal.window.facets.experiences.error.only.person.started.group.change.members = ఈ సమూహాన్ని ప్రారంభించిన వ్యక్తి మాత్రమే దాని సభ్యులను మార్చగలరు.

journal.window.facets.experiences.error.open.connection = మీ జర్నల్ తన కనెక్షన్‌ను తెరవలేకపోయింది.

journal.window.facets.experiences.error.open.sharing.settings = మీ జర్నల్ తన పంచుకునే సెట్టింగ్‌లను తెరవలేకపోయింది.

journal.window.facets.experiences.error.open.sign.callback = సైన్-ఇన్ ప్రారంభించలేకపోయింది. మళ్ళీ సైన్ ఇన్ చేయడానికి ప్రయత్నించండి.

journal.window.facets.experiences.error.page.shared.memories.no.longer.available = పంచుకున్న జ్ఞాపకాల ఈ పేజీ ఇక అందుబాటులో లేదు.

journal.window.facets.experiences.error.photo.available = ఈ ఫోటో మీ జర్నల్‌లో అందుబాటులో లేదు.

journal.window.facets.experiences.error.prepare.photo.sharing = పంచుకోవడానికి ఈ ఫోటోను మీ జర్నల్ సిద్ధం చేయలేకపోయింది.

journal.window.facets.experiences.error.read.experience = మీ జర్నల్ ఆ అనుభవాన్ని చదవలేకపోయింది.

journal.window.facets.experiences.error.read.or.save.sharing.settings = మీ జర్నల్ మీ పంచుకునే సెట్టింగ్‌లను చదవలేకపోయింది లేదా సేవ్ చేయలేకపోయింది.

journal.window.facets.experiences.error.read.received.memories = మీ జర్నల్ తనకు అందిన జ్ఞాపకాలను చదవలేకపోయింది.

journal.window.facets.experiences.error.read.selected.photo = ఎంచుకున్న ఫోటోను మీ జర్నల్ చదవలేకపోయింది.

journal.window.facets.experiences.error.read.share.date = మీ జర్నల్ పంచుకున్న తేదీని చదవలేకపోయింది.

journal.window.facets.experiences.error.read.share.settings = మీ జర్నల్ పంచుకునే సెట్టింగ్‌లను చదవలేకపోయింది.

journal.window.facets.experiences.error.read.sign = మీ సైన్-ఇన్‌ను మీ జర్నల్ చదవలేకపోయింది.

journal.window.facets.experiences.error.received.photo.match.shared.memory = అందిన ఒక ఫోటో పంచుకున్న జ్ఞాపకంతో సరిపోలలేదు.

journal.window.facets.experiences.error.remove.received.copy = మీ జర్నల్ తనకు అందిన కాపీని తీసివేయలేకపోయింది.

journal.window.facets.experiences.error.renew.sign.account.host = మీ ఖాతా హోస్ట్‌తో మీ సైన్-ఇన్‌ను మీ జర్నల్ రెన్యూ చేయలేకపోయింది.

journal.window.facets.experiences.error.save.received.memory = మీ జర్నల్ అందిన ఒక జ్ఞాపకాన్ని సేవ్ చేయలేకపోయింది.

journal.window.facets.experiences.error.save.received.photo = మీ జర్నల్ అందిన ఒక ఫోటోను సేవ్ చేయలేకపోయింది.

journal.window.facets.experiences.error.sign.account.you.used.link = ఈ లింక్ కోసం వాడిన ఖాతాలో సైన్ ఇన్ చేయండి.

journal.window.facets.experiences.error.sign.atmosphere.account.make.change = ఈ మార్పు చేయడానికి మీ Atmosphere ఖాతాలో సైన్ ఇన్ చేయండి.

journal.window.facets.experiences.error.sign.atmosphere.account.you.used.link.so.finish.removing.shared.copy = పంచుకున్న కాపీ తొలగింపును మీ జర్నల్ పూర్తి చేయడానికి, ఈ లింక్ కోసం వాడిన Atmosphere ఖాతాలో సైన్ ఇన్ చేయండి.

journal.window.facets.experiences.error.space.exists.confirm.access = స్పేస్ ఉంది. ఎవరికి యాక్సెస్ ఉందో మీ జర్నల్ నిర్ధారించలేకపోయింది. లింక్ పూర్తి చేయడానికి అదే వ్యక్తులతో మళ్ళీ ప్రయత్నించండి.

journal.window.facets.experiences.error.space.exists.confirm.group.name = స్పేస్ ఉంది. మీ జర్నల్ దాని సమూహ పేరును నిర్ధారించలేకపోయింది. సమూహ సెటప్ పూర్తి చేయడానికి అదే పేరు, వ్యక్తులతో మళ్ళీ ప్రయత్నించండి.

journal.window.facets.experiences.error.space.host.different.access.settings = మీ హోస్ట్‌లోని స్పేస్‌కు వేరే యాక్సెస్ సెట్టింగ్‌లు ఉన్నాయి.

journal.window.facets.experiences.error.space.publish.access.settings = ఈ స్పేస్ తన యాక్సెస్ సెట్టింగ్‌లను ప్రచురించదు.

journal.window.facets.experiences.error.start.sign = సైన్-ఇన్‌ను మీ జర్నల్ ప్రారంభించలేకపోయింది.

journal.window.facets.experiences.error.start.sign.account.host = ఆ ఖాతా హోస్ట్‌తో సైన్-ఇన్‌ను మీ జర్నల్ ప్రారంభించలేకపోయింది.

journal.window.facets.experiences.error.verify.account = మీ జర్నల్ ఆ ఖాతాను ధృవీకరించలేకపోయింది.

journal.window.facets.experiences.error.verify.member.space = ఈ స్పేస్‌లో ఒక సభ్యుడిని మీ జర్నల్ ధృవీకరించలేకపోయింది.

journal.window.facets.experiences.error.verify.person.started.space = ఈ స్పేస్‌ను ప్రారంభించిన వ్యక్తిని మీ జర్నల్ ధృవీకరించలేకపోయింది.

journal.window.facets.experiences.error.verify.read.space = ఈ స్పేస్‌ను ఎవరు చదవగలరో మీ జర్నల్ ధృవీకరించలేకపోయింది.

journal.window.facets.experiences.error.verify.senders.account.name = పంపినవారి ఖాతా పేరును మీ జర్నల్ ధృవీకరించలేకపోయింది.

journal.window.facets.experiences.error.verify.shared.memory = ఈ జ్ఞాపకాన్ని ఎవరు పంచుకున్నారో మీ జర్నల్ ధృవీకరించలేకపోయింది.

journal.window.facets.experiences.error.will.retry.confirm.shared.copy.removed = తీసివేతను మీ జర్నల్ నిర్ధారించలేకపోయింది. మళ్ళీ ప్రయత్నిస్తుంది.

journal.window.facets.experiences.field.moments = క్షణాలు

journal.window.facets.experiences.field.summary = సారాంశం

journal.window.facets.experiences.field.time = సమయం

journal.window.facets.experiences.field.time.end = ముగింపు సమయం

journal.window.facets.experiences.field.title = శీర్షిక

journal.window.facets.experiences.field.what.happened = ఏం జరిగింది

journal.window.facets.experiences.group.add = Atmosphere హ్యాండిల్‌తో వ్యక్తులను చేర్చండి

journal.window.facets.experiences.group.name = సమూహం పేరు

journal.window.facets.experiences.group.name.help = సమూహంలో అందరికీ ఈ పేరు కనిపిస్తుంది.

journal.window.facets.experiences.group.roster.note = సమూహంలో ఉన్నవారు మిగతా సభ్యులందరినీ చూడగలరు. తమ సొంత అనుభవాలను కూడా ఇక్కడ పంచుకోగలరు.

journal.window.facets.experiences.group.submit = సమూహాన్ని ప్రారంభించండి

journal.window.facets.experiences.group.title = ఒక సమూహాన్ని ప్రారంభించండి

journal.window.facets.experiences.heading = అనుభవాలు

journal.window.facets.experiences.heading.moments = క్షణాలు

journal.window.facets.experiences.hidden.footer.count =
    { $quantity ->
        [one] 1 దాచబడింది
       *[other] { $count } దాచబడ్డాయి
    }

journal.window.facets.experiences.hidden.showing.count =
    { $quantity ->
        [one] దాచిన 1 చూపుతోంది
       *[other] దాచిన { $count } చూపుతోంది
    }

journal.window.facets.experiences.hide.error = ఈ అనుభవాన్ని దాచలేకపోయింది. ఏదీ మారలేదు.

journal.window.facets.experiences.hold.kept = మీరు రాసినట్టే ఉంచబడింది

journal.window.facets.experiences.hold.release = మీ జర్నల్‌ను తిరిగి రాయనివ్వండి

journal.window.facets.experiences.hold.release.confirm.action.moment = సేవ్ చేసిన క్షణాన్ని తిరిగి రాయండి

journal.window.facets.experiences.hold.release.confirm.action.summary = సేవ్ చేసిన సారాంశాన్ని తిరిగి రాయండి

journal.window.facets.experiences.hold.release.confirm.action.title = సేవ్ చేసిన శీర్షికను తిరిగి రాయండి

journal.window.facets.experiences.hold.release.confirm.body.moment = మీరు సేవ్ చేసిన క్షణం వచనాన్ని మీ జర్నల్ కొత్త వచనంతో భర్తీ చేస్తుంది. ఈ తిరిగి రాసినదాన్ని అన్‌డూ చేయలేరు.

journal.window.facets.experiences.hold.release.confirm.body.summary = మీరు సేవ్ చేసిన సారాంశం వచనాన్ని మీ జర్నల్ కొత్త సారాంశంతో భర్తీ చేస్తుంది. ఈ తిరిగి రాసినదాన్ని అన్‌డూ చేయలేరు.

journal.window.facets.experiences.hold.release.confirm.body.title = మీరు సేవ్ చేసిన శీర్షికను మీ జర్నల్ కొత్త శీర్షికతో భర్తీ చేస్తుంది. ఈ తిరిగి రాసినదాన్ని అన్‌డూ చేయలేరు.

journal.window.facets.experiences.hold.release.confirm.cancel = నా వచనాన్ని ఉంచండి

journal.window.facets.experiences.hold.release.confirm.title.moment = ఈ క్షణాన్ని మీ జర్నల్ తిరిగి రాయనివ్వాలా?

journal.window.facets.experiences.hold.release.confirm.title.summary = ఈ సారాంశాన్ని మీ జర్నల్ తిరిగి రాయనివ్వాలా?

journal.window.facets.experiences.hold.release.confirm.title.title = ఈ శీర్షికను మీ జర్నల్ తిరిగి రాయనివ్వాలా?

journal.window.facets.experiences.hold.release.receipt.moment = కొత్త క్షణం వరుసలో పెట్టబడింది. బ్యాక్‌గ్రౌండ్‌లో అప్‌డేట్ అవుతుంది.

journal.window.facets.experiences.hold.release.receipt.summary = కొత్త సారాంశం వరుసలో పెట్టబడింది. బ్యాక్‌గ్రౌండ్‌లో అప్‌డేట్ అవుతుంది.

journal.window.facets.experiences.hold.release.receipt.title = కొత్త శీర్షిక వరుసలో పెట్టబడింది. బ్యాక్‌గ్రౌండ్‌లో అప్‌డేట్ అవుతుంది.

journal.window.facets.experiences.invite.back = { $title } పంచుకునే చోటుకు తిరిగి వెళ్ళండి

journal.window.facets.experiences.invite.body = మీరు ఇద్దరూ సాధారణంగా మాట్లాడే పద్ధతిలోనే దాన్ని పంపండి. అది వారి జర్నల్‌లో లేదా పంచుకున్న జ్ఞాపకాలను చదివే ఏ యాప్‌లోనైనా తెరుచుకుంటుంది.

journal.window.facets.experiences.invite.copy = లింక్‌ను కాపీ చేయండి

journal.window.facets.experiences.invite.heading = ఈ లింక్ పంపండి: { $name }

journal.window.facets.experiences.invite.more = దీన్ని తెరవడానికి ఇతర పద్ధతులు

journal.window.facets.experiences.invite.more.body = ఇది స్పేస్ సొంత చిరునామా. పంచుకున్న జ్ఞాపకాలను చదివే ఏ జర్నల్ లేదా యాప్ అయినా దీన్ని ఇక్కడి నుండి తెరవగలదు.

journal.window.facets.experiences.invite.privacy = లింక్ solstone.appలో ఒక పేజీని తెరుస్తుంది. మీ స్పేస్‌ను తెలిపే భాగం మాత్రం వారి బ్రౌజర్‌లోనే ఉంటుంది. అందువల్ల sol pbcకి అది ఎప్పుడూ తెలియదు.

journal.window.facets.experiences.join.action = చేరండి

journal.window.facets.experiences.join.body = { $name } పంచుకున్నవి మీతో పంచుకున్నవి కింద కనిపిస్తాయి. చేరడం వల్ల మీ అనుభవాలేవీ పంచుకోబడవు.

journal.window.facets.experiences.join.body.someone = వారు పంచుకున్నవి మీతో పంచుకున్నవి కింద కనిపిస్తాయి. చేరడం వల్ల మీ అనుభవాలేవీ పంచుకోబడవు.

journal.window.facets.experiences.join.done = మీరు చేరారు. { $name } పంచుకున్నవి మీతో పంచుకున్నవి కింద కనిపిస్తాయి.

journal.window.facets.experiences.join.from = ఈ ఆహ్వానం { $account } నుండి వచ్చింది.

journal.window.facets.experiences.join.later = ఇప్పుడు వద్దు

journal.window.facets.experiences.join.open = మీతో పంచుకున్నవి తెరవండి

journal.window.facets.experiences.join.paste.help = మీకు పంపినదాన్ని పేస్ట్ చేయండి: { $invite_prefix } తో మొదలయ్యే ఆహ్వాన లింక్, { $space_prefix } తో మొదలయ్యే స్పేస్ చిరునామా, లేదా సమూహం హ్యాండిల్ లేదా DID.

journal.window.facets.experiences.join.paste.invalid = అది ఆహ్వాన లింక్, స్పేస్ చిరునామా, సమూహం హ్యాండిల్ లేదా DID కాదు. మీకు పంపినదాన్ని సరిచూడండి.

journal.window.facets.experiences.join.paste.label = ఆహ్వాన లింక్, స్పేస్ చిరునామా లేదా సమూహం హ్యాండిల్

journal.window.facets.experiences.join.paste.open = ఆహ్వానాన్ని తెరవండి

journal.window.facets.experiences.join.shareback = మీరు ఎప్పుడైనా ఇక్కడ మీ అనుభవాలను { $name }తో కూడా పంచుకోవచ్చు.

journal.window.facets.experiences.join.signin = చేరడానికి ముందు మీ Atmosphere ఖాతాతో సైన్ ఇన్ చేయండి.

journal.window.facets.experiences.join.title = { $name } మీతో అనుభవాలను పంచుకోవాలనుకుంటున్నారు

journal.window.facets.experiences.join.title.someone = ఒకరు మీతో అనుభవాలను పంచుకోవాలనుకుంటున్నారు

journal.window.facets.experiences.join.who = ఈ స్పేస్‌లో

journal.window.facets.experiences.link.close.group = ఈ సమూహాన్ని మూసివేయండి

journal.window.facets.experiences.link.close.group.body = మీరు పంచుకున్నవన్నీ దాని నుండి తీసివేయబడతాయి. ఇకపై ఎవరూ దానికి చేర్చలేరు. వ్యక్తుల వద్ద ఇప్పటికే ఉన్న కాపీలు వారి దగ్గరే ఉంటాయి.

journal.window.facets.experiences.link.handle = వారి Atmosphere హ్యాండిల్

journal.window.facets.experiences.link.handle.help = వారిని అడగండి. అది వెబ్ చిరునామాలా కనిపిస్తుంది.

journal.window.facets.experiences.link.handle.placeholder = ఉదాహరణకు, rosaline.verona.example

journal.window.facets.experiences.link.leave.group = ఈ సమూహం నుండి బయటకు వెళ్ళండి

journal.window.facets.experiences.link.leave.group.body = మీ అనుభవాలు దాని నుండి తీసివేయబడతాయి. వారి అనుభవాలు మీకు ఇక రావు. వ్యక్తుల వద్ద ఇప్పటికే ఉన్న కాపీలు వారి దగ్గరే ఉంటాయి.

journal.window.facets.experiences.link.notfound = { $handle } కనబడలేదు. అక్షరాలు సరిగ్గా ఉన్నాయో వారితో సరిచూడండి.

journal.window.facets.experiences.link.shareback = వారి అనుభవాలను కూడా ఇక్కడ పంచుకోనివ్వండి

journal.window.facets.experiences.link.shareback.help = వారి జర్నల్ లేదా యాప్ ఈ స్పేస్‌కు చేర్చగలదు. తద్వారా వారు పంచుకున్నవి మీకు కనిపిస్తాయి.

journal.window.facets.experiences.link.shared.list = మీరు ఇక్కడ పంచుకున్నవి

journal.window.facets.experiences.link.shared.none = ఇంకా ఏమీ లేదు.

journal.window.facets.experiences.link.title = ఒకరితో లింక్ చేయండి

journal.window.facets.experiences.link.unlink = లింక్ తీసివేయండి: { $name }

journal.window.facets.experiences.link.unlink.body = మీరు { $name }తో పంచుకున్నవన్నీ మీ స్పేస్ నుండి తీసివేయబడతాయి. వారి దగ్గర ఇప్పటికే ఉన్న కాపీలు వారి వద్దే ఉంటాయి.

journal.window.facets.experiences.load.error = అనుభవాలను లోడ్ చేయలేకపోయింది. మళ్ళీ లోడ్ చేసి ప్రయత్నించండి.

journal.window.facets.experiences.loading = అనుభవాలు లోడ్ అవుతున్నాయి...

journal.window.facets.experiences.loading.more = పాత అనుభవాలు లోడ్ అవుతున్నాయి...

journal.window.facets.experiences.media.photo.alt = ఈ క్షణం నుండి ఫోటో

journal.window.facets.experiences.member.add = ఒకరిని చేర్చండి

journal.window.facets.experiences.member.add.help = మీరు చేర్చిన వ్యక్తి ఇప్పటికే ఇక్కడ పంచుకున్నవన్నీ చూడగలరు.

journal.window.facets.experiences.member.can.see = చూడగలరు

journal.window.facets.experiences.member.can.share = చూడగలరు, పంచుకోగలరు

journal.window.facets.experiences.member.heading = ఈ స్పేస్‌లో

journal.window.facets.experiences.member.remove = తీసివేయండి

journal.window.facets.experiences.member.remove.body = ఈ సమూహం నుండి కొత్త, అప్‌డేట్ అయిన అనుభవాలు వారికి రావడం ఆగుతుంది. వారి వద్ద ఇప్పటికే ఉన్నవి అలాగే ఉంటాయి.

journal.window.facets.experiences.member.remove.title = { $group } నుండి { $name } సభ్యత్వాన్ని తీసివేయాలా?

journal.window.facets.experiences.member.you = మీరు

journal.window.facets.experiences.meta.moments.count =
    { $quantity ->
        [one] 1 క్షణం
       *[other] { $count } క్షణాలు
    }

journal.window.facets.experiences.meta.photos.count =
    { $quantity ->
        [one] 1 ఫోటో
       *[other] { $count } ఫోటోలు
    }

journal.window.facets.experiences.meta.about = విషయాలు: { $names }

journal.window.facets.experiences.meta.with = తోడుగా: { $people }

journal.window.facets.experiences.moment.add = ఒక క్షణాన్ని చేర్చండి

journal.window.facets.experiences.moment.from = { $activity } నుండి

journal.window.facets.experiences.moment.move.down = క్షణాన్ని కిందకు తరలించండి

journal.window.facets.experiences.moment.move.up = క్షణాన్ని పైకి తరలించండి

journal.window.facets.experiences.moment.photo.attach = జోడించండి

journal.window.facets.experiences.moment.photo.attached = జోడించబడింది

journal.window.facets.experiences.moment.photos.empty = ఈ అనుభవం కార్యకలాపాలకు జోడించిన ఫోటోలు లేవు.

journal.window.facets.experiences.moment.photos.label = ఈ క్షణంలోని ఫోటోలు

journal.window.facets.experiences.moment.remove = క్షణాన్ని తీసివేయండి

journal.window.facets.experiences.people.account = మీ Atmosphere ఖాతా

journal.window.facets.experiences.people.account.none = పంచుకోవడానికి మీ Atmosphere ఖాతా ఉపయోగపడుతుంది. ఇక్కడి నుండి సైన్ ఇన్ చేయండి. మీ జర్నల్ సైన్-ఇన్‌ను ఉంచుతుంది.

journal.window.facets.experiences.people.account.renew = పంచుకోవడం కొనసాగించడానికి { $date } లోగా మళ్ళీ సైన్ ఇన్ చేయండి.

journal.window.facets.experiences.people.account.signed = సైన్ ఇన్ అయింది: { $handle }

journal.window.facets.experiences.people.account.signin = Atmosphereతో సైన్ ఇన్ చేయండి

journal.window.facets.experiences.people.account.signout = సైన్ అవుట్ చేయండి

journal.window.facets.experiences.people.detail.placeholder = మీరు వారితో పంచుకునేవి చూడటానికి ఒక వ్యక్తి లేదా సమూహాన్ని ఎంచుకోండి.

journal.window.facets.experiences.people.empty.detail = మీరు ఎవరితోనైనా లింక్ అయిన తర్వాత లేదా సమూహాన్ని ప్రారంభించిన తర్వాత, వారితో పంచుకునేవి ఇక్కడ కనిపిస్తాయి.

journal.window.facets.experiences.people.empty.groups = ఇంకా సమూహాలు లేవు.

journal.window.facets.experiences.people.empty.people = ఇంకా ఎవరితోనూ లింక్ కాలేదు.

journal.window.facets.experiences.people.groups = సమూహాలు

journal.window.facets.experiences.people.join.invite = ఆహ్వానంతో చేరండి

journal.window.facets.experiences.people.link.person = ఒకరితో లింక్ చేయండి

journal.window.facets.experiences.people.people = వ్యక్తులు

journal.window.facets.experiences.people.row.invited = ఆహ్వానించిన తేదీ { $date }

journal.window.facets.experiences.people.start.group = ఒక సమూహాన్ని ప్రారంభించండి

journal.window.facets.experiences.people.unbuilt = ఈ బిల్డ్‌లో వ్యక్తులు, సమూహాలు ఇంకా లేవు.

journal.window.facets.experiences.preview.made.from = వీటి నుండి రూపొందించబడింది

journal.window.facets.experiences.preview.parts =
    { $quantity ->
        [one] 1 సెగ్మెంట్
       *[other] { $count } సెగ్మెంట్‌లు
    }

journal.window.facets.experiences.preview.with = తోడుగా: { $names }

journal.window.facets.experiences.prov.parts.hide =
    { $quantity ->
        [one] దాని సెగ్మెంట్‌ను దాచండి
       *[other] దాని సెగ్మెంట్‌లను దాచండి
    }

journal.window.facets.experiences.prov.parts.show =
    { $quantity ->
        [one] దాని సెగ్మెంట్‌ను చూపండి
       *[other] దాని { $count } సెగ్మెంట్‌లను చూపండి
    }

journal.window.facets.experiences.provenance.helper = పూర్తి వివరాలు చూడటానికి ఒక కార్యకలాపాన్ని తెరవండి. లేదా నేరుగా ట్రాన్స్క్రిప్ట్ సెగ్మెంట్‌కు వెళ్ళండి.

journal.window.facets.experiences.provenance.summary =
    { $quantity ->
        [one] 1 కార్యకలాపం ఆధారంగా
       *[other] { $count } కార్యకలాపాల ఆధారంగా
    }

journal.window.facets.experiences.receipt.copied = లింక్ కాపీ అయింది.

journal.window.facets.experiences.receipt.linked = { $name }తో లింక్ అయింది. మీరు పంచుకున్నవి కనుగొనడానికి వారికి లింక్ పంపండి.

journal.window.facets.experiences.receipt.photos.omitted =
    { $count ->
        [one] మీరు ఎంచుకున్న ఫోటోలలో ఒకటి లేకుండా { $name }తో పంచుకోబడింది.
       *[other] మీరు ఎంచుకున్న ఫోటోలలో { $count } లేకుండా { $name }తో పంచుకోబడింది.
    }

journal.window.facets.experiences.receipt.saved = సేవ్ అయింది. కొత్త వెర్షన్ అందుకునేవారు: { $name }.

journal.window.facets.experiences.receipt.shared = { $name }తో పంచుకోబడింది. ఈ అనుభవం మారినప్పుడు వారి కాపీ కూడా అప్‌డేట్ అవుతుంది.

journal.window.facets.experiences.receipt.unshared = { $name }తో పంచుకోవడం ఆగింది.

journal.window.facets.experiences.received.empty.body = మీరు లింక్ అయినవారు ఒక అనుభవాన్ని పంచుకున్నప్పుడు, పంచుకున్నవారి పేరుతో అది ఇక్కడ కనిపిస్తుంది.

journal.window.facets.experiences.received.empty.heading = మీతో ఇంకా ఏమీ పంచుకోలేదు

journal.window.facets.experiences.received.footer = పంచుకున్నవారు: { $name }. వారు మార్చినప్పుడు ఇది అప్‌డేట్ అవుతుంది.

journal.window.facets.experiences.received.from.group = { $group }లో

journal.window.facets.experiences.received.lost = మీరు ఇక { $name } స్పేస్‌లో లేరు. మీ దగ్గర ఇప్పటికే ఉన్నది ఇంకా ఇక్కడే ఉంది.

journal.window.facets.experiences.received.made.from.help = ఇవి ఎప్పుడు జరిగాయో { $name } పంచుకున్నారు. వాటిలో ఏముందో పంచుకోలేదు.

journal.window.facets.experiences.received.no.reshare = మీతో పంచుకున్న అనుభవాలను మీ జర్నల్ నుండి మరొకరితో పంచుకోలేరు.

journal.window.facets.experiences.received.private = ఇది మీ సొంత అనుభవాల్లో చేరదు.

journal.window.facets.experiences.received.unbuilt = మీతో పంచుకున్న అనుభవాలు ఈ బిల్డ్‌లో ఇంకా లేవు.

journal.window.facets.experiences.review.activities =
    { $quantity ->
        [one] 1 కార్యకలాపం
       *[other] { $count } కార్యకలాపాలు
    }

journal.window.facets.experiences.scope.activities =
    { $quantity ->
        [one] సమయాలతో 1 కార్యకలాప శీర్షిక
       *[other] సమయాలతో { $count } కార్యకలాప శీర్షికలు
    }

journal.window.facets.experiences.scope.all = అన్ని ఫాసెట్‌లు

journal.window.facets.experiences.scope.facet = చూపుతోంది: { $facet_name }

journal.window.facets.experiences.scope.moments =
    { $quantity ->
        [one] 1 క్షణం
       *[other] { $count } క్షణాలు
    }

journal.window.facets.experiences.scope.people =
    { $quantity ->
        [one] 1 వ్యక్తి
       *[other] { $count } వ్యక్తులు
    }

journal.window.facets.experiences.scope.photos =
    { $quantity ->
        [one] 1 ఫోటో
       *[other] { $count } ఫోటోలు
    }

journal.window.facets.experiences.scope.places =
    { $quantity ->
        [one] 1 ప్రదేశం
       *[other] { $count } ప్రదేశాలు
    }

journal.window.facets.experiences.shared.action.another = మరొకరితో పంచుకోండి

journal.window.facets.experiences.shared.action.change = మార్చండి

journal.window.facets.experiences.shared.action.review = సమీక్షించండి

journal.window.facets.experiences.shared.action.unshare = పంచుకోవడం ఆపండి

journal.window.facets.experiences.shared.heading = పంచుకున్నవారు

journal.window.facets.experiences.shared.left.out =
    { $quantity ->
        [one] 1 మినహాయించబడింది
       *[other] { $count } మినహాయించబడ్డాయి
    }

journal.window.facets.experiences.shared.state.ok = తాజాగా ఉంది

journal.window.facets.experiences.shared.state.review = మీ సమీక్ష కోసం వేచి ఉంది

journal.window.facets.experiences.shared.state.review.body = ఈ అనుభవంలో ఒక భాగం వేచి ఉంది: { $parts }. మీరు సమీక్షించే వరకు ఆ భాగంలోనిది ఏదీ { $name } వద్దకు వెళ్ళదు.

journal.window.facets.experiences.shared.state.signin = మళ్ళీ సైన్ ఇన్ చేయండి

journal.window.facets.experiences.shared.state.signin.body = పంచుకోవడం పూర్తి చేయడానికి ఈ లింక్ కోసం వాడిన Atmosphere ఖాతాలో సైన్ ఇన్ చేయండి.

journal.window.facets.experiences.shared.state.updating = అప్‌డేట్ అవుతోంది

journal.window.facets.experiences.shared.state.updating.body = మీ జర్నల్ ఈ అనుభవంలోని భాగాలను తిరిగి రాస్తోంది. పూర్తయ్యాక కొత్త వెర్షన్ అందుకునేవారు: { $name }.

journal.window.facets.experiences.shared.state.waiting = పంపడానికి వేచి ఉంది

journal.window.facets.experiences.shared.state.waiting.body = మీ ఎంపికలు సేవ్ అయ్యాయి. మీ జర్నల్ మళ్ళీ ప్రయత్నిస్తుంది.

journal.window.facets.experiences.shared.tier.full = అవలోకనం, క్షణాలు, ఫోటోలు, కార్యకలాపాలు

journal.window.facets.experiences.shared.tier.moments = అవలోకనం, క్షణాలు, ఫోటోలు

journal.window.facets.experiences.shared.tier.overview = అవలోకనం మాత్రమే

journal.window.facets.experiences.sheet.act.goes = వీరికి వెళ్తాయి: { $name }

journal.window.facets.experiences.sheet.act.goes.heading = దాని శీర్షిక, "{ $title }"

journal.window.facets.experiences.sheet.act.goes.parts =
    { $quantity ->
        [one] దాని సెగ్మెంట్ మొదలైన, ముగిసిన సమయాలు
       *[other] దాని { $count } సెగ్మెంట్‌లలో ఒక్కోటి మొదలైన, ముగిసిన సమయాలు
    }

journal.window.facets.experiences.sheet.act.goes.times = అది జరిగిన సమయం, { $time }

journal.window.facets.experiences.sheet.act.hide = వెళ్ళేవి దాచండి

journal.window.facets.experiences.sheet.act.show = వెళ్ళేవి చూపండి

journal.window.facets.experiences.sheet.act.stays = మీ జర్నల్‌లోనే ఉంటాయి

journal.window.facets.experiences.sheet.action.retry = మళ్ళీ ప్రయత్నించండి

journal.window.facets.experiences.sheet.custody = ఇది మీ జర్నల్ నుండి మీ Atmosphere ఖాతాకు, మీరు అనుమతించిన వ్యక్తుల స్పేస్‌లోకి వెళ్తుంది. sol pbc దీన్ని ఎప్పుడూ చూడదు.

journal.window.facets.experiences.sheet.custody.hosts = స్పేస్‌లకు ఎండ్-టు-ఎండ్ ఎన్‌క్రిప్షన్ లేదు. మీ Atmosphere ఖాతా హోస్ట్‌ను నడిపేవారు, మీరు పంచుకునే వ్యక్తుల హోస్ట్‌లను నడిపేవారు, మీ పోస్ట్‌లను చదివినట్టే అక్కడ నిల్వ ఉన్నవాటిని చదవగలరు.

journal.window.facets.experiences.sheet.custody.more = ఇది ఎలా పనిచేస్తుంది

journal.window.facets.experiences.sheet.custody.signed = మీ జర్నల్ మీ పేరుతో సైన్ ఇన్ అయి నమోదును స్వయంగా రాస్తుంది. దారిలో sol pbc ద్వారా ఏదీ వెళ్ళదు.

journal.window.facets.experiences.sheet.custody.unshare = మీరు పంచుకోవడం ఆపితే నమోదు స్పేస్ నుండి తీసివేయబడుతుంది. వారి యాప్‌లు మళ్ళీ తనిఖీ చేసినప్పుడు దాన్ని తీసివేస్తాయి. ఒకరి దగ్గర ఇప్పటికే ఉన్న కాపీ వారి దగ్గరే ఉండవచ్చు.

journal.window.facets.experiences.sheet.edit.words = వేరే మాటలు కావాలా? { $edit_start }అనుభవాన్ని ఎడిట్ చేయండి{ $edit_end }. ఎవరితో పంచుకున్నారో వారందరికీ మార్పులు చేరతాయి.

journal.window.facets.experiences.sheet.error.send = మార్పు మీ Atmosphere ఖాతాకు చేరిందో నిర్ధారించలేకపోయింది. మీ ఎంపికలు ఇంకా ఇక్కడే ఉన్నాయి. మళ్ళీ ప్రయత్నించండి.

journal.window.facets.experiences.sheet.group.activities = కార్యకలాపాలు

journal.window.facets.experiences.sheet.group.members =
    { $quantity ->
        [one] 1 వ్యక్తి
       *[other] { $count } వ్యక్తులు
    }

journal.window.facets.experiences.sheet.group.moments = క్షణాలు

journal.window.facets.experiences.sheet.group.about = విషయాలు

journal.window.facets.experiences.sheet.group.people = వ్యక్తులు

journal.window.facets.experiences.sheet.group.photos = ఫోటోలు

journal.window.facets.experiences.sheet.group.places = ప్రదేశాలు

journal.window.facets.experiences.sheet.named = { $where }లో { $first } పేరు ఇంకా ఉంది.

journal.window.facets.experiences.sheet.named.fix.activity = ఆ పేరు కార్యకలాపాల్లో రాకూడదంటే, ఆ కార్యకలాపాన్ని మినహాయించండి.

journal.window.facets.experiences.sheet.named.fix.words = మాటలు మార్చడానికి అనుభవాన్ని ఎడిట్ చేయండి.

journal.window.facets.experiences.sheet.pane.choose = ఎంచుకోండి

journal.window.facets.experiences.sheet.pane.preview = ప్రివ్యూ

journal.window.facets.experiences.sheet.photo.help = ఫోటోల లొకేషన్ లేదా కెమెరా వివరాలు వెళ్ళవు.

journal.window.facets.experiences.sheet.place.help = పేరు మాత్రమే వెళ్తుంది. మ్యాప్‌లో స్థానం వెళ్ళదు.

journal.window.facets.experiences.sheet.preview = వీరికి కనిపించేవి: { $name }

journal.window.facets.experiences.sheet.preview.help = { $name } వద్దకు వెళ్ళేది ఇదే, దీంతో పాటు కింది నమోదులో పూర్తి పేర్లు, ఖచ్చితమైన సమయాలు, మీ టైమ్‌జోన్ వంటి వివరాలు కూడా వెళ్తాయి. అది ఎలా కనిపిస్తుందో వారి యాప్ నిర్ణయిస్తుంది.

journal.window.facets.experiences.sheet.preview.none = వారికి కనిపించేవి

journal.window.facets.experiences.sheet.preview.record = నమోదునే చూడండి

journal.window.facets.experiences.sheet.review.heading = మీ సమీక్ష కోసం వేచి ఉన్నవి

journal.window.facets.experiences.sheet.review.help = { $name } తో పంచుకోవాల్సినవి ఎంచుకోండి. మీరు ఎంచుకోనివి బయటే ఉంటాయి.

journal.window.facets.experiences.sheet.scope = { $name } వద్దకు వెళ్ళేవి: శీర్షిక, సారాంశం, అది జరిగిన సమయం, అలాగే { $parts }.

journal.window.facets.experiences.sheet.scope.left =
    { $quantity ->
        [one] 1 మినహాయించబడింది.
       *[other] { $count } మినహాయించబడ్డాయి.
    }

journal.window.facets.experiences.sheet.scope.only = { $name } వద్దకు వెళ్ళేవి: శీర్షిక, సారాంశం, అది జరిగిన సమయం.

journal.window.facets.experiences.sheet.signin.action = Atmosphereతో సైన్ ఇన్ చేయండి

journal.window.facets.experiences.sheet.signin.body = అనుభవాలను పంచుకోవడానికి Bluesky లేదా అనుకూలమైన Atmosphere ఖాతాతో సైన్ ఇన్ చేయండి. మీ జర్నల్ నేరుగా సైన్ ఇన్ అయి, సైన్-ఇన్‌ను ఉంచుతుంది.

journal.window.facets.experiences.sheet.signin.heading = పంచుకోవడానికి సైన్ ఇన్ చేయండి

journal.window.facets.experiences.sheet.submit = { $name }తో పంచుకోండి

journal.window.facets.experiences.sheet.submit.none = పంచుకోండి

journal.window.facets.experiences.sheet.submit.update = { $name } కోసం సేవ్ చేయండి

journal.window.facets.experiences.sheet.them = వారు

journal.window.facets.experiences.sheet.tier = ఎంత వరకు

journal.window.facets.experiences.sheet.tier.full = అవలోకనం, క్షణాలు, ఫోటోలు, కార్యకలాపాలు

journal.window.facets.experiences.sheet.tier.full.help.times = దీనికి ఆధారమైన కార్యకలాపాలను చేర్చుతుంది: ఒక్కో దాని శీర్షిక, అది, దాని సెగ్మెంట్‌లు మొదలైన, ముగిసిన సమయాలు. వాటిలోని మాటలు మీ జర్నల్‌లోనే ఉంటాయి.

journal.window.facets.experiences.sheet.tier.moments = అవలోకనం, క్షణాలు, ఫోటోలు

journal.window.facets.experiences.sheet.tier.moments.help = ప్రతి క్షణాన్ని, దానికి మీరు ఎంచుకున్న ఫోటోలను చేర్చుతుంది.

journal.window.facets.experiences.sheet.tier.overview = అవలోకనం మాత్రమే

journal.window.facets.experiences.sheet.tier.overview.help = శీర్షిక, సారాంశం, అది జరిగిన సమయం, అలాగే మీరు చేర్చిన వ్యక్తులు, ప్రదేశాలు.

journal.window.facets.experiences.sheet.title = ఈ అనుభవాన్ని పంచుకోండి

journal.window.facets.experiences.sheet.validation.pick = ముందు ఎవరితో పంచుకోవాలో ఎంచుకోండి.

journal.window.facets.experiences.sheet.whats.in = ఇందులో ఉన్నవి

journal.window.facets.experiences.sheet.whats.in.help = ఈ అనుభవం అప్‌డేట్ అయినా, మీరు మినహాయించినవి మినహాయించబడే ఉంటాయి.

journal.window.facets.experiences.sheet.with = ఎవరితో

journal.window.facets.experiences.sheet.with.already = ఇప్పటికే పంచుకున్నారు

journal.window.facets.experiences.sheet.with.empty = మీరు ఇంకా ఎవరితోనూ లింక్ కాలేదు. ఒకరితో లింక్ చేయండి లేదా ఒక సమూహాన్ని ప్రారంభించండి. తర్వాత వారితో ఇక్కడ పంచుకోండి.

journal.window.facets.experiences.sheet.with.link = ఒకరితో లింక్ చేయండి

journal.window.facets.experiences.sheet.with.unbuilt = వ్యక్తులు, సమూహాలతో లింక్ చేయడం ఈ బిల్డ్‌లో ఇంకా లేదు. వెళ్ళేవి ఎంచుకుని ప్రివ్యూ మాత్రం చూడవచ్చు.

journal.window.facets.experiences.signin.failed = సైన్ ఇన్ పూర్తి కాలేదు. మళ్ళీ ప్రయత్నించండి లేదా మీ హ్యాండిల్ లేదా హోస్ట్‌ను సరిచూడండి.

journal.window.facets.experiences.signin.open = సైన్-ఇన్ పేజీని మళ్ళీ తెరవండి

journal.window.facets.experiences.signin.paste.body = మీ బ్రౌజర్ మరో కంప్యూటర్‌లో ఉంటే, సైన్ ఇన్ తర్వాత అది చేరిన చిరునామాను కాపీ చేయండి. ఆ పేజీ లోడ్ కాకపోయినా చిరునామాను ఇక్కడ పేస్ట్ చేయండి.

journal.window.facets.experiences.signin.paste.label = మిమ్మల్ని తిరిగి పంపిన చిరునామా

journal.window.facets.experiences.signin.paste.more = మీ బ్రౌజర్ మరో కంప్యూటర్‌లో ఉందా?

journal.window.facets.experiences.signin.paste.submit = సైన్ ఇన్ పూర్తి చేయండి

journal.window.facets.experiences.signin.waiting = తెరుచుకున్న పేజీలో సైన్ ఇన్ పూర్తి చేయండి. మీరు పూర్తి చేయగానే ఈ స్క్రీన్ దానంతట అదే కొనసాగుతుంది.

journal.window.facets.experiences.signin.where.help = ఐచ్ఛికం. { $default_host } వద్ద సైన్ ఇన్ చేయడానికి ఖాళీగా ఉంచండి, లేదా మీ హ్యాండిల్ లేదా మీ సొంత సర్వర్ చిరునామాను ఇవ్వండి.

journal.window.facets.experiences.signin.where.label = మీ హ్యాండిల్ లేదా సర్వర్

journal.window.facets.experiences.social.error = మీ Atmosphere ఖాతాతో కనెక్ట్ కాలేదు. కాసేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.window.facets.experiences.source.unknown = తెలియని మూలం

journal.window.facets.experiences.tab.people = వ్యక్తులు, సమూహాలు

journal.window.facets.experiences.tab.received = మీతో పంచుకున్నవి

journal.window.facets.experiences.tab.yours = మీవి

journal.window.facets.experiences.tip.body = ముఖ్యమైన సంభాషణ, బయటకు వెళ్ళడం లేదా పని చేసిన కాలం నుండి ఒకటి లేదా ఎక్కువ కార్యకలాపాలను ఒక అనుభవం కలుపుతుంది. ఇతర కార్యకలాపాలు కార్యకలాపాల విభాగంలోనే ఉంటాయి. లేదా వాటిలో దేన్నైనా మీరు ఒక అనుభవంగా సమూహం చేయవచ్చు.

journal.window.facets.experiences.tip.dismiss = అర్థమైంది

journal.window.facets.experiences.tip.heading = అనుభవాలు అంటే ఏమిటి

journal.window.facets.experiences.tip.schematic.activities = కార్యకలాపాలు (ఒక ఫాసెట్‌లో విడివిడి కాలవ్యవధులు)

journal.window.facets.experiences.tip.schematic.ex1 = సాయంత్రం 5:40 · సరుకుల కోసం వెళ్ళడం

journal.window.facets.experiences.tip.schematic.ex2 = రాత్రి 7:15 · భోజనం దగ్గర కబుర్లు

journal.window.facets.experiences.tip.schematic.ex3 = రాత్రి 7:20 · బల్ల ఫోటో

journal.window.facets.experiences.tip.schematic.exp.meta = 2 క్షణాలు · 1 ఫోటో

journal.window.facets.experiences.tip.schematic.exp.title = పొరుగువారితో రాత్రి భోజనం

journal.window.facets.experiences.tip.schematic.experience = అనుభవం

journal.window.facets.experiences.unhide.error = ఈ అనుభవాన్ని మళ్ళీ చూపలేకపోయింది. ఏదీ మారలేదు.

journal.window.facets.experiences.unshare.body = ఇది మీ స్పేస్ నుండి తీసివేయబడుతుంది. వారి యాప్ మళ్ళీ తనిఖీ చేసినప్పుడు దాన్ని తీసివేస్తుంది. వారి దగ్గర ఇప్పటికే ఉన్న కాపీ వారి దగ్గరే ఉండవచ్చు.

journal.window.facets.experiences.unshare.confirm = పంచుకోవడం ఆపండి

journal.window.facets.experiences.unshare.keep = పంచుకోవడం కొనసాగించండి

journal.window.facets.experiences.unshare.title = { $name }తో పంచుకోవడం ఆపాలా?

journal.window.facets.experiences.updating.create = మీరు ఎంచుకున్న కార్యకలాపాల నుండి మొదటి ముసాయిదా రాస్తోంది.

journal.window.facets.experiences.updating.plain = ఈ అనుభవాన్ని దాని కార్యకలాపాల నుండి అప్‌డేట్ చేస్తోంది.

journal.window.facets.experiences.updating.with.holds = ఎడిట్ చేయని భాగాలను వాటి కార్యకలాపాల నుండి అప్‌డేట్ చేస్తోంది. ఆయా కార్యకలాపాలు ఉన్నంత వరకు మీ ఎడిట్‌లు అలాగే ఉంటాయి.

journal.window.facets.experiences.where.activity = ఒక కార్యకలాపం

journal.window.facets.experiences.where.moment = ఒక క్షణం

journal.window.facets.experiences.where.summary = సారాంశం

journal.window.facets.experiences.where.title = శీర్షిక

journal.window.location.day.area.unnamed = దగ్గర పేరున్న పట్టణం లేదు ({ $area })

journal.window.location.day.checkin = చెక్-ఇన్ { $location }, పోస్ట్ చేసిన సమయం: { $time }.

journal.window.location.day.empty = లొకేషన్ ఉంచబడింది, కాని ఏ కొలతకు పేరు పెట్టలేకపోయింది.

journal.window.location.day.heading = { $date } నాటి లొకేషన్

journal.window.location.day.instant = { $time } కు

journal.window.location.day.moment = { $date } నాడు { $clock } కు

journal.window.location.day.nearby.list = { $leading } మరియు { $last } దగ్గర

journal.window.location.day.place.context = { $specific }; { $broader }

journal.window.location.day.place.inside = { $inside } లో { $place } వద్ద

journal.window.location.day.place.named = { $owner_name } వద్ద (మీరు పేరు పెట్టిన ప్రదేశం); { $location }

journal.window.location.day.readings.area = { $quantity ->
    [one] కొలతలు { $area }, { $when }: { $device } నుండి { $count } కొలత.
   *[other] కొలతలు { $area }, { $when }: { $device } నుండి { $count } కొలతలు.
}

journal.window.location.day.readings.area.approximate =
    { $quantity ->
    [one] కొలతలు { $area }, { $when }: { $device } నుండి { $count } ఉజ్జాయింపు కొలత.
   *[other] కొలతలు { $area }, { $when }: { $device } నుండి { $count } ఉజ్జాయింపు కొలతలు.
}

journal.window.location.day.readings.unlocated = { $quantity ->
    [one] కొలతలు, { $when }: { $device } నుండి { $count } కొలత.
   *[other] కొలతలు, { $when }: { $device } నుండి { $count } కొలతలు.
}

journal.window.location.day.readings.unlocated.approximate =
    { $quantity ->
    [one] కొలతలు, { $when }: { $device } నుండి { $count } ఉజ్జాయింపు కొలత.
   *[other] కొలతలు, { $when }: { $device } నుండి { $count } ఉజ్జాయింపు కొలతలు.
}

journal.window.location.day.stay = { $device } పంపిన { $count } కొలతల ఆధారంగా మీ జర్నల్ తేల్చిన ఆగిన చోటు { $location }: మొదటి కొలత { $first }, చివరిది { $last }.

journal.window.location.day.visit = { $device } నివేదించిన సందర్శన { $location }: { $arrival }, { $departure }.

journal.window.map.accessible.name.edit.this.place = ఈ ప్రదేశాన్ని సవరించండి

journal.window.map.accessible.name.location.accuracy = లొకేషన్ ఖచ్చితత్వం

journal.window.map.accessible.name.map = మ్యాప్

journal.window.map.accessible.name.map.of.the.records.listed.here = ఇక్కడి నమోదుల మ్యాప్. పట్టణాలు, సరిహద్దులు కూడా ఉన్నాయి

journal.window.map.accessible.name.more.of.your.location = మీ లొకేషన్ చరిత్రలో మరిన్ని వివరాలు

journal.window.map.accessible.name.other.weeks.and.this.month = ఇతర వారాలు మరియు ఈ నెల

journal.window.map.accessible.name.the.day.in.order = రోజు, క్రమంలో

journal.window.map.accessible.name.the.stops.across.the.day.shown = రోజంతా మీరు ఆగిన చోట్లు కింది జాబితాలో ఉన్నాయి

journal.window.map.accessible.name.visits.and.stays.across.the.day = రోజంతా సందర్శనలు మరియు ఆగిన చోట్లు

journal.window.map.accessible.name.zoom = జూమ్

journal.window.map.accessible.name.zoom.in = జూమ్ పెంచండి

journal.window.map.accessible.name.zoom.out = జూమ్ తగ్గించండి

journal.window.map.accuracy.download.button = { $size } డౌన్‌లోడ్ చేయండి

journal.window.map.accuracy.download.explanation = డౌన్‌లోడ్ పరిమాణం{ $slot1 }{ $size }{ $slot2 }(మూలం: { $slot3 }). అందరికీ ఇదే డౌన్‌లోడ్. దీన్ని డౌన్‌లోడ్ చేయడం వల్ల మీరు ఎక్కడ ఉన్నారో తెలియదు. పేర్ల కోసం మీ కంప్యూటర్‌లోనే వెతుకుతుంది.

journal.window.map.accuracy.download.progress = లొకేషన్ ఖచ్చితత్వం డౌన్‌లోడ్ అవుతోంది:{ $slot1 }{ $total }{ $slot2 }లో{ $slot3 }{ $received }. డౌన్‌లోడ్ అవుతున్నప్పుడు మీరు మీ జర్నల్ వాడవచ్చు.

journal.window.map.accuracy.explanation.names = మీ ఫోన్ నివేదించిన సందర్శనకు, ఫోన్ దోష పరిధిలోని ప్రదేశాల ఆధారంగా పేరు పెడుతుంది: "{ $slot1 } దగ్గర".

journal.window.map.accuracy.explanation.outlines = మీ ఫోన్ నివేదించిన సందర్శనకు, అది జరిగిన భవనం, పార్క్ లేదా క్యాంపస్‌, అలాగే ఫోన్ దోష పరిధిలోని ప్రదేశాల ఆధారంగా పేరు పెడుతుంది: "{ $slot1 } వద్ద", "{ $slot2 } దగ్గర".

journal.window.map.accuracy.offered.names = లొకేషన్ ఖచ్చితత్వం ఉంటే, ఫోన్ దోష పరిధిలోని ప్రదేశాల ఆధారంగా మీ ఫోన్ నివేదించిన సందర్శనకు పేరు పెడుతుంది: "{ $slot1 } దగ్గర".

journal.window.map.accuracy.offered.outlines = లొకేషన్ ఖచ్చితత్వం ఉంటే, మీ ఫోన్ నివేదించిన సందర్శనకు, అది జరిగిన భవనం, పార్క్ లేదా క్యాంపస్‌, అలాగే ఫోన్ దోష పరిధిలోని ప్రదేశాల ఆధారంగా పేరు పెడుతుంది: "{ $slot1 } వద్ద", "{ $slot2 } దగ్గర".

journal.window.map.accuracy.remove.effect = { $storage } ఖాళీ అవుతుంది. పేర్ల కోసం మళ్ళీ దగ్గరి పట్టణం పేరునే వాడుతుంది.

journal.window.map.accuracy.status.verification.unavailable = ఇన్‌స్టాల్ చేసిన ఖచ్చితత్వ ప్యాక్‌లను ధృవీకరించలేకపోయింది

journal.window.map.accuracy.storage.insufficient = తగినంత ఖాళీ లేదు. లొకేషన్ ఖచ్చితత్వానికి { $required_storage } కంటే కొంచెం ఎక్కువ ఖాళీ కావాలి.

journal.window.map.accuracy.update.available = లొకేషన్ ఖచ్చితత్వం ఆన్‌లో ఉంది. updates.solstone.app నుండి కొత్త డౌన్‌లోడ్ సిద్ధంగా ఉంది: { $size }.

journal.window.map.area.label.at.place = { $name }{ $slot1 }వద్ద

journal.window.map.area.label.inside = { $place }{ $slot1 }లో

journal.window.map.area.label.inside.qualified = { $place }{ $slot2 }{ $qualifier }{ $slot1 }లో

journal.window.map.area.label.near = { $place }{ $slot2 }{ $qualifier }{ $slot1 }దగ్గర

journal.window.map.area.label.near.place = { $name }{ $slot1 }దగ్గర

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = దగ్గర పేరున్న పట్టణం లేని ప్రదేశం

journal.window.map.attribution.base = పట్టణాలు { $geonames_start }GeoNames{ $geonames_end } నుండి ({ $licence_start }CC BY 4.0{ $licence_end }) · సరిహద్దులు Natural Earth నుండి

journal.window.map.attribution.outlines = పట్టణాలు { $geonames_start }GeoNames{ $geonames_end } నుండి ({ $licence_start }CC BY 4.0{ $licence_end }) · సరిహద్దులు Natural Earth నుండి · ప్రదేశాలు మరియు అవుట్‌లైన్‌లు { $overture_start }Overture Maps{ $overture_end } నుండి

journal.window.map.attribution.places = పట్టణాలు { $geonames_start }GeoNames{ $geonames_end } నుండి ({ $licence_start }CC BY 4.0{ $licence_end }) · సరిహద్దులు Natural Earth నుండి · ప్రదేశాలు { $overture_start }Overture Maps{ $overture_end } నుండి

journal.window.map.button.label.clear = క్లియర్ చేయండి

journal.window.map.button.label.download.again = మళ్ళీ డౌన్‌లోడ్ చేయండి

journal.window.map.button.label.fit = మ్యాప్‌ను సరిపెట్టండి

journal.window.map.button.label.remove.location.accuracy = లొకేషన్ ఖచ్చితత్వం తీసివేయండి

journal.window.map.button.label.save = సేవ్ చేయండి

journal.window.map.button.label.show.on.the.map = మ్యాప్‌లో చూపండి

journal.window.map.button.label.update = అప్‌డేట్ చేయండి

journal.window.map.calendar.day.name =
    { $state ->
    [stops] { $date }, ఆగిన చోట్లు
    [elsewhere] { $date }, వేరే చోట ఆగిన చోట్లు: { $places }
    [no-stops] { $date }, ఆగిన చోట్లు లేవు
    [no-location] { $date }, లొకేషన్ నిల్వ కాలేదు
    [unreadable] { $date }, లొకేషన్ చదవలేకపోయింది
    [kept] { $date }, లొకేషన్ నిల్వ అయింది
   *[unknown] { $date }, { $state_label }
}

journal.window.map.calendar.day.name.selected =
    { $state ->
    [stops] { $date }, ఆగిన చోట్లు, ఎంచుకున్న ప్రాంతంలో ఆగిన చోటు ఉంది
    [elsewhere] { $date }, వేరే చోట ఆగిన చోట్లు: { $places }, ఎంచుకున్న ప్రాంతంలో ఆగిన చోటు ఉంది
    [no-stops] { $date }, ఆగిన చోట్లు లేవు, ఎంచుకున్న ప్రాంతంలో ఆగిన చోటు ఉంది
    [no-location] { $date }, లొకేషన్ నిల్వ కాలేదు, ఎంచుకున్న ప్రాంతంలో ఆగిన చోటు ఉంది
    [unreadable] { $date }, లొకేషన్ చదవలేకపోయింది, ఎంచుకున్న ప్రాంతంలో ఆగిన చోటు ఉంది
    [kept] { $date }, లొకేషన్ నిల్వ అయింది, ఎంచుకున్న ప్రాంతంలో ఆగిన చోటు ఉంది
   *[unknown] { $date }, { $state_label }, ఎంచుకున్న ప్రాంతంలో ఆగిన చోటు ఉంది
}

journal.window.map.calendar.group.accessible.name = { $month }{ $slot1 }రోజులు. రోజుల మధ్య వెళ్ళడానికి బాణం కీలు వాడండి.

journal.window.map.calendar.location.kept = లొకేషన్ నిల్వ అయింది

journal.window.map.calendar.location.none = లొకేషన్ నిల్వ కాలేదు

journal.window.map.calendar.stops.elsewhere = వేరే చోట ఆగిన చోట్లు

journal.window.map.calendar.stops.here = ఇక్కడ ఆగిన చోట్లు

journal.window.map.calendar.stops.none = ఆగిన చోట్లు లేవు

journal.window.map.count.area = { $quantity ->
    [one] { $count } ప్రాంతం
   *[other] { $count } ప్రాంతాలు
}

journal.window.map.count.day =
    { $quantity ->
        [one] { $count } రోజు
       *[other] { $count } రోజులు
    }

journal.window.map.count.night = { $quantity ->
    [one] { $count } రాత్రి
   *[other] { $count } రాత్రులు
}

journal.window.map.count.reading = { $quantity ->
    [one] { $count } కొలత
   *[other] { $count } కొలతలు
}

journal.window.map.count.spot = { $quantity ->
    [one] { $count } చోటు
   *[other] { $count } చోట్లు
}

journal.window.map.count.visit = { $quantity ->
    [one] { $count } సందర్శన
   *[other] { $count } సందర్శనలు
}

journal.window.map.date.long = { $weekday },{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.map.date.short = { $day }{ $slot1 }{ $month }

journal.window.map.date.short.weekday = { $weekday }{ $slot1 }{ $date }

journal.window.map.date.short.weekday.comma = { $weekday },{ $slot1 }{ $date }

journal.window.map.date.short.year = { $day }{ $slot1 }{ $month },{ $slot2 }{ $year }
journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $first }{ $slot1 }నుండి{ $slot2 }{ $last } వరకు

journal.window.map.day.location.none = { $date } నాటి లొకేషన్ మీ జర్నల్‌లో లేదు. లొకేషన్ పాజ్ అయి ఉండవచ్చు, ఆఫ్‌లో ఉండవచ్చు, లేదా ఫోన్ మీ జర్నల్‌కు కనెక్ట్ కాలేకపోయి ఉండవచ్చు. ఏది జరిగిందో మీ జర్నల్ తెలుసుకోలేదు.

journal.window.map.device.android.phone = { $slot1 } ఫోన్

journal.window.map.device.android.tablet = { $slot1 } టాబ్లెట్

journal.window.map.device.detail.tier.balanced = solstone యాప్‌లో వివరాల స్థాయి: { $level_start }ప్రదేశాలు + రాకపోకలు{ $level_end }.

journal.window.map.device.detail.tier.full = solstone యాప్‌లో వివరాల స్థాయి: { $level_start }పూర్తి చిత్రం{ $level_end }.

journal.window.map.device.detail.tier.light = solstone యాప్‌లో వివరాల స్థాయి: { $level_start }ప్రదేశాలు మాత్రమే{ $level_end }.

journal.window.map.device.from = { $device }{ $slot1 }నుండి

journal.window.map.device.from.android.phone = మీ android ఫోన్ నుండి

journal.window.map.device.from.android.phone.named = మీ android ఫోన్ ({ $device_name }) నుండి

journal.window.map.device.from.android.tablet = మీ android టాబ్లెట్ నుండి

journal.window.map.device.from.android.tablet.named = మీ android టాబ్లెట్ ({ $device_name }) నుండి

journal.window.map.device.from.checkin = { $quantity ->
        [one] మీ చెక్-ఇన్ నుండి
       *[other] మీ చెక్-ఇన్‌ల నుండి
    }

journal.window.map.device.from.ipad = మీ ipad నుండి

journal.window.map.device.from.ipad.named = మీ ipad ({ $device_name }) నుండి

journal.window.map.device.from.iphone = మీ iphone నుండి

journal.window.map.device.from.iphone.named = మీ iphone ({ $device_name }) నుండి

journal.window.map.device.from.phone = మీ ఫోన్ నుండి

journal.window.map.device.from.phone.named = మీ ఫోన్ ({ $device_name }) నుండి

journal.window.map.device.from.photo = { $quantity ->
        [one] మీ ఫోటో నుండి
       *[other] మీ ఫోటోల నుండి
    }

journal.window.map.device.from.tablet = మీ టాబ్లెట్ నుండి

journal.window.map.device.from.tablet.named = మీ టాబ్లెట్ ({ $device_name }) నుండి

journal.window.map.device.from.watch = మీ వాచ్ నుండి

journal.window.map.device.from.watch.named = మీ వాచ్ ({ $device_name }) నుండి

journal.window.map.device.interrupted.android.phone =
    { $quantity ->
    [one] ఆ రోజు లొకేషన్‌కు ఒకసారి అంతరాయం కలిగిందని మీ android ఫోన్ చెప్పింది.
   *[other] ఆ రోజు లొకేషన్‌కు { $count } సార్లు అంతరాయం కలిగిందని మీ android ఫోన్ చెప్పింది.
}

journal.window.map.device.interrupted.android.phone.twice = ఆ రోజు లొకేషన్‌కు రెండుసార్లు అంతరాయం కలిగిందని మీ android ఫోన్ చెప్పింది.

journal.window.map.device.interrupted.android.tablet =
    { $quantity ->
    [one] ఆ రోజు లొకేషన్‌కు ఒకసారి అంతరాయం కలిగిందని మీ android టాబ్లెట్ చెప్పింది.
   *[other] ఆ రోజు లొకేషన్‌కు { $count } సార్లు అంతరాయం కలిగిందని మీ android టాబ్లెట్ చెప్పింది.
}

journal.window.map.device.interrupted.android.tablet.twice = ఆ రోజు లొకేషన్‌కు రెండుసార్లు అంతరాయం కలిగిందని మీ android టాబ్లెట్ చెప్పింది.

journal.window.map.device.interrupted.ipad =
    { $quantity ->
    [one] ఆ రోజు లొకేషన్‌కు ఒకసారి అంతరాయం కలిగిందని మీ ipad చెప్పింది.
   *[other] ఆ రోజు లొకేషన్‌కు { $count } సార్లు అంతరాయం కలిగిందని మీ ipad చెప్పింది.
}

journal.window.map.device.interrupted.ipad.twice = ఆ రోజు లొకేషన్‌కు రెండుసార్లు అంతరాయం కలిగిందని మీ ipad చెప్పింది.

journal.window.map.device.interrupted.iphone =
    { $quantity ->
    [one] ఆ రోజు లొకేషన్‌కు ఒకసారి అంతరాయం కలిగిందని మీ iphone చెప్పింది.
   *[other] ఆ రోజు లొకేషన్‌కు { $count } సార్లు అంతరాయం కలిగిందని మీ iphone చెప్పింది.
}

journal.window.map.device.interrupted.iphone.twice = ఆ రోజు లొకేషన్‌కు రెండుసార్లు అంతరాయం కలిగిందని మీ iphone చెప్పింది.

journal.window.map.device.interrupted.phone =
    { $quantity ->
    [one] ఆ రోజు లొకేషన్‌కు ఒకసారి అంతరాయం కలిగిందని మీ ఫోన్ చెప్పింది.
   *[other] ఆ రోజు లొకేషన్‌కు { $count } సార్లు అంతరాయం కలిగిందని మీ ఫోన్ చెప్పింది.
}

journal.window.map.device.interrupted.phone.twice = ఆ రోజు లొకేషన్‌కు రెండుసార్లు అంతరాయం కలిగిందని మీ ఫోన్ చెప్పింది.

journal.window.map.device.interrupted.tablet =
    { $quantity ->
    [one] ఆ రోజు లొకేషన్‌కు ఒకసారి అంతరాయం కలిగిందని మీ టాబ్లెట్ చెప్పింది.
   *[other] ఆ రోజు లొకేషన్‌కు { $count } సార్లు అంతరాయం కలిగిందని మీ టాబ్లెట్ చెప్పింది.
}

journal.window.map.device.interrupted.tablet.twice = ఆ రోజు లొకేషన్‌కు రెండుసార్లు అంతరాయం కలిగిందని మీ టాబ్లెట్ చెప్పింది.

journal.window.map.device.interrupted.unknown =
    { $quantity ->
    [one] ఆ రోజు లొకేషన్‌కు ఒకసారి అంతరాయం కలిగిందని మీ { $device } చెప్పింది.
   *[other] ఆ రోజు లొకేషన్‌కు { $count } సార్లు అంతరాయం కలిగిందని మీ { $device } చెప్పింది.
}

journal.window.map.device.interrupted.unknown.twice = ఆ రోజు లొకేషన్‌కు రెండుసార్లు అంతరాయం కలిగిందని మీ { $device } చెప్పింది.

journal.window.map.device.interrupted.watch =
    { $quantity ->
    [one] ఆ రోజు లొకేషన్‌కు ఒకసారి అంతరాయం కలిగిందని మీ వాచ్ చెప్పింది.
   *[other] ఆ రోజు లొకేషన్‌కు { $count } సార్లు అంతరాయం కలిగిందని మీ వాచ్ చెప్పింది.
}

journal.window.map.device.interrupted.watch.twice = ఆ రోజు లొకేషన్‌కు రెండుసార్లు అంతరాయం కలిగిందని మీ వాచ్ చెప్పింది.

journal.window.map.device.phone = ఫోన్

journal.window.map.device.possessive = మీ{ $slot1 }{ $device }

journal.window.map.device.possessive.named = మీ{ $slot1 }{ $device }{ $slot2 }({ $name })

journal.window.map.device.precision.off = మీ { $device } లో solstone కోసం ఖచ్చితమైన లొకేషన్ ఆఫ్‌లో ఉంది, కాబట్టి దాని కొలతలు పట్టణాన్ని మాత్రమే గుర్తిస్తాయి, భవనాన్ని కాదు.

journal.window.map.device.precision.off.android.phone = మీ android ఫోన్‌లో solstone కోసం ఖచ్చితమైన లొకేషన్ ఆఫ్‌లో ఉంది, కాబట్టి దాని కొలతలు పట్టణాన్ని మాత్రమే గుర్తిస్తాయి, భవనాన్ని కాదు.

journal.window.map.device.precision.off.android.tablet = మీ android టాబ్లెట్‌లో solstone కోసం ఖచ్చితమైన లొకేషన్ ఆఫ్‌లో ఉంది, కాబట్టి దాని కొలతలు పట్టణాన్ని మాత్రమే గుర్తిస్తాయి, భవనాన్ని కాదు.

journal.window.map.device.precision.off.ipad = మీ ipad లో solstone కోసం ఖచ్చితమైన లొకేషన్ ఆఫ్‌లో ఉంది, కాబట్టి దాని కొలతలు పట్టణాన్ని మాత్రమే గుర్తిస్తాయి, భవనాన్ని కాదు.

journal.window.map.device.precision.off.iphone = మీ iphone లో solstone కోసం ఖచ్చితమైన లొకేషన్ ఆఫ్‌లో ఉంది, కాబట్టి దాని కొలతలు పట్టణాన్ని మాత్రమే గుర్తిస్తాయి, భవనాన్ని కాదు.

journal.window.map.device.precision.off.phone = మీ ఫోన్‌లో solstone కోసం ఖచ్చితమైన లొకేషన్ ఆఫ్‌లో ఉంది, కాబట్టి దాని కొలతలు పట్టణాన్ని మాత్రమే గుర్తిస్తాయి, భవనాన్ని కాదు.

journal.window.map.device.precision.off.tablet = మీ టాబ్లెట్‌లో solstone కోసం ఖచ్చితమైన లొకేషన్ ఆఫ్‌లో ఉంది, కాబట్టి దాని కొలతలు పట్టణాన్ని మాత్రమే గుర్తిస్తాయి, భవనాన్ని కాదు.

journal.window.map.device.precision.off.watch = మీ వాచ్‌లో solstone కోసం ఖచ్చితమైన లొకేషన్ ఆఫ్‌లో ఉంది, కాబట్టి దాని కొలతలు పట్టణాన్ని మాత్రమే గుర్తిస్తాయి, భవనాన్ని కాదు.

journal.window.map.device.stay.android.phone = మీ android ఫోన్ కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.android.phone.named = మీ android ఫోన్ ({ $device_name }) కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.android.tablet = మీ android టాబ్లెట్ కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.android.tablet.named = మీ android టాబ్లెట్ ({ $device_name }) కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.ipad = మీ ipad కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.ipad.named = మీ ipad ({ $device_name }) కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.iphone = మీ iphone కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.iphone.named = మీ iphone ({ $device_name }) కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.phone = మీ ఫోన్ కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.phone.named = మీ ఫోన్ ({ $device_name }) కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.tablet = మీ టాబ్లెట్ కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.tablet.named = మీ టాబ్లెట్ ({ $device_name }) కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.watch = మీ వాచ్ కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.stay.watch.named = మీ వాచ్ ({ $device_name }) కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.device.tablet = టాబ్లెట్

journal.window.map.device.visit.android.phone = మీ android ఫోన్ నివేదించిన సందర్శన

journal.window.map.device.visit.android.phone.named = మీ android ఫోన్ ({ $device_name }) నివేదించిన సందర్శన

journal.window.map.device.visit.android.tablet = మీ android టాబ్లెట్ నివేదించిన సందర్శన

journal.window.map.device.visit.android.tablet.named = మీ android టాబ్లెట్ ({ $device_name }) నివేదించిన సందర్శన

journal.window.map.device.visit.ipad = మీ ipad నివేదించిన సందర్శన

journal.window.map.device.visit.ipad.named = మీ ipad ({ $device_name }) నివేదించిన సందర్శన

journal.window.map.device.visit.iphone = మీ iphone నివేదించిన సందర్శన

journal.window.map.device.visit.iphone.named = మీ iphone ({ $device_name }) నివేదించిన సందర్శన

journal.window.map.device.visit.phone = మీ ఫోన్ నివేదించిన సందర్శన

journal.window.map.device.visit.phone.named = మీ ఫోన్ ({ $device_name }) నివేదించిన సందర్శన

journal.window.map.device.visit.tablet = మీ టాబ్లెట్ నివేదించిన సందర్శన

journal.window.map.device.visit.tablet.named = మీ టాబ్లెట్ ({ $device_name }) నివేదించిన సందర్శన

journal.window.map.device.visit.watch = మీ వాచ్ నివేదించిన సందర్శన

journal.window.map.device.visit.watch.named = మీ వాచ్ ({ $device_name }) నివేదించిన సందర్శన

journal.window.map.disclosure.label.how.places.are.worked.out = ప్రదేశాలను ఎలా గుర్తిస్తారు

journal.window.map.disclosure.label.how.the.month.is.drawn = నెల ఎలా గీయబడుతుంది

journal.window.map.disclosure.label.how.this.is.drawn = ఇది ఎలా గీయబడుతుంది

journal.window.map.disclosure.label.licences = లైసెన్స్‌లు

journal.window.map.disclosure.label.why.these.words = ఈ మాటలు ఎందుకు

journal.window.map.entry.area.town.away.reason = ఈ ప్రాంతాన్ని సూచించడానికి { $town } అన్నింటికంటే సరైన పట్టణం. అది { $distance } దూరంలో ఉంది.

journal.window.map.entry.checkin.within.inside.place = చెక్-ఇన్ లొకేషన్ { $margin } పరిధిలో ఉంది, ఆ పరిధి అంతా { $place } లోపలే ఉంది.

journal.window.map.entry.checkin.within.near.place = { $place } { $distance } దూరంలో ఉంది; చెక్-ఇన్ లొకేషన్ { $margin } పరిధిలో ఉంది.

journal.window.map.entry.checkin.within.near.place.category = { $place } ({ $category }) { $distance } దూరంలో ఉంది; చెక్-ఇన్ లొకేషన్ { $margin } పరిధిలో ఉంది.

journal.window.map.entry.checkin.margin.too.wide = ఈ చెక్-ఇన్ స్థలం మొత్తం పట్టణం లేదా ప్రాంతం కావచ్చు, భవనాన్ని లేదా దగ్గరలోని ప్రదేశాలను పేర్కొనడానికి ఇది చాలా పెద్దది.

journal.window.map.entry.checkin.within = చెక్-ఇన్ లొకేషన్, దాని లోప పరిధితో సహా, { $area } లోపల ఉంది.

journal.window.map.entry.lines.unreadable = { $quantity ->
    [one] మీ జర్నల్ చదవలేకపోయిన { $count } లైన్
   *[other] మీ జర్నల్ చదవలేకపోయిన { $count } లైన్‌లు
}

journal.window.map.entry.margin.within = ఆ ప్రాంతం మొత్తం { $area } లోపల ఉంది.

journal.window.map.entry.open.arrival = { $departure } వరకు, రాక తెలియదు

journal.window.map.entry.open.departure = { $arrival } నుండి, బయలుదేరడం నివేదించబడలేదు

journal.window.map.entry.photo.within.inside.place = ఫోటో లొకేషన్ { $margin } పరిధిలో ఉంది, ఆ పరిధి అంతా { $place } లోపలే ఉంది.

journal.window.map.entry.photo.within.near.place = { $place } { $distance } దూరంలో ఉంది; ఫోటో లొకేషన్ { $margin } పరిధిలో ఉంది.

journal.window.map.entry.photo.within.near.place.category = { $place } ({ $category }) { $distance } దూరంలో ఉంది; ఫోటో లొకేషన్ { $margin } పరిధిలో ఉంది.

journal.window.map.entry.photo.within.too.wide = ఫోటో లొకేషన్ { $margin } పరిధిలో ఉంది, భవనాన్ని లేదా దగ్గరలోని ప్రదేశాలను పేర్కొనడానికి ఇది చాలా పెద్ద పరిధి.

journal.window.map.entry.photo.within = ఫోటో లొకేషన్, దాని లోప పరిధితో సహా, { $area } లోపల ఉంది.

journal.window.map.entry.precision.approximate = ఉజ్జాయింపు

journal.window.map.entry.readings.rough = { $quantity ->
    [one] { $count } కొలత ఖచ్చితంగా లేదు, దోష పరిధి { $distance } లేదా అంతకంటే ఎక్కువ
   *[other] { $count } కొలతలు ఖచ్చితంగా లేవు, ఒక్కోదాని దోష పరిధి { $distance } లేదా అంతకంటే ఎక్కువ
}

journal.window.map.entry.readings.within = ఇక్కడి ప్రతి కొలత, దాని దోష పరిధితో సహా, { $area } లోపల ఉంది.

journal.window.map.entry.reported.visit = { $device }{ $slot1 }నివేదించిన{ $slot2 }సందర్శన

journal.window.map.entry.stay.within.inside.place = ఈ కొలతలు, వాటి దోష పరిధులతో సహా, అన్నీ వాటి కేంద్రం నుండి { $margin } లోపలే ఉన్నాయి, అదంతా { $place } లోపల ఉంది.

journal.window.map.entry.stay.within.near.place = { $place } { $distance } దూరంలో ఉంది; ఈ కొలతలు, వాటి దోష పరిధులతో సహా, అన్నీ వాటి కేంద్రం నుండి { $margin } లోపలే ఉన్నాయి.

journal.window.map.entry.stay.within.near.place.category = { $place } ({ $category }) { $distance } దూరంలో ఉంది; ఈ కొలతలు, వాటి దోష పరిధులతో సహా, అన్నీ వాటి కేంద్రం నుండి { $margin } లోపలే ఉన్నాయి.

journal.window.map.entry.stay.precise.within.reason =
    { $quantity ->
    [one] ఈ ఆగిన చోటుకు { $count } ఖచ్చితమైన కొలత జాబితాలో ఉంది.
   *[other] మీ జర్నల్ ఈ ఆగిన చోటును { $count } ఖచ్చితమైన కొలతల నుండి తేల్చింది. అవి మొదటిది నుండి { $distance } లోపల కనీసం ఐదు నిమిషాలు ఉన్నాయి. దీని ప్రారంభం, ముగింపు మొదటి, చివరి కొలతల సమయాలే.
}

journal.window.map.entry.stay.recorded.device = { $device } కొలతల నుండి మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.entry.stay.within = ఈ కొలతలు, వాటి దోష పరిధులతో సహా, అన్నీ { $area } లోపలే ఉన్నాయి.

journal.window.map.entry.time.arrival = రాక:{ $slot1 }{ $time }

journal.window.map.entry.time.departure = బయలుదేరిన సమయం:{ $slot1 }{ $time }

journal.window.map.entry.time.missing.arrival = రాక తెలియదు

journal.window.map.entry.time.missing.departure = బయలుదేరడం నివేదించబడలేదు

journal.window.map.entry.transcripts.segments = { $quantity ->
    [one] జ్ఞాపకాలలో తెరవండి: { $count } సెగ్మెంట్
   *[other] జ్ఞాపకాలలో తెరవండి: { $count } సెగ్మెంట్‌లు
}

journal.window.map.entry.visit.within.inside.place = మీ పరికరం మీ స్థానాన్ని { $margin } దోష పరిధితో అంచనా వేసింది, అదంతా { $place } లోపల ఉంది.

journal.window.map.entry.visit.within.near.place = { $place } { $distance } దూరంలో ఉంది; మీ పరికరం మీ స్థానాన్ని { $margin } దోష పరిధితో అంచనా వేసింది.

journal.window.map.entry.visit.within.near.place.category = { $place } ({ $category }) { $distance } దూరంలో ఉంది; మీ పరికరం మీ స్థానాన్ని { $margin } దోష పరిధితో అంచనా వేసింది.

journal.window.map.entry.visit.within.too.wide = మీ పరికరం మీ స్థానాన్ని { $margin } దోష పరిధితో అంచనా వేసింది. భవనాన్ని లేదా దగ్గరి ప్రదేశాలను గుర్తించడానికి ఆ పరిధి చాలా పెద్దది.

journal.window.map.entry.visit.within = మీ పరికరం స్థానం, దాని దోష పరిధితో సహా, { $area } లోపల ఉంది.

journal.window.map.field.label.call.it = ఈ ప్రదేశానికి పేరు పెట్టండి

journal.window.map.field.label.hide.this.place = ఈ ప్రదేశాన్ని దాచండి

journal.window.map.field.label.name = పేరు

journal.window.map.heading.couldn.t.open.this.day.s = ఈ రోజు లొకేషన్‌ను తెరవలేకపోయింది.

journal.window.map.heading.no.location.in.your.journal.yet = మీ జర్నల్‌లో ఇంకా లొకేషన్ లేదు

journal.window.map.heading.no.location.kept.for.this.day = ఆ రోజుకు లొకేషన్ నిల్వ కాలేదు

journal.window.map.label.about.distance = సుమారు { $distance }

journal.window.map.leaflet.zoom.in = జూమ్ పెంచండి

journal.window.map.leaflet.zoom.out = జూమ్ తగ్గించండి

journal.window.map.link.label.next.month = తర్వాతి నెల

journal.window.map.link.label.open.in.transcripts = జ్ఞాపకాలలో తెరవండి

journal.window.map.link.label.open.the.day = రోజును తెరవండి

journal.window.map.link.label.place = ప్రదేశం

journal.window.map.link.label.places = ప్రదేశాలు

journal.window.map.link.label.previous.month = మునుపటి నెల

journal.window.map.link.label.the.day = రోజు

journal.window.map.link.label.the.week.after = తర్వాతి వారం

journal.window.map.link.label.the.week.before = మునుపటి వారం

journal.window.map.link.label.this.month = ఈ నెల

journal.window.map.link.label.this.week = ఈ వారం

journal.window.map.month.area.around = { $name }{ $slot1 }చుట్టూ

journal.window.map.month.area.clipped = { $month } లోపలి భాగం మాత్రమే లెక్క.

journal.window.map.month.area.days.in.month = { $quantity ->
    [one] ఈ నెలలో { $count } రోజు
   *[other] ఈ నెలలో { $count } రోజులు
}

journal.window.map.month.area.days.ratio = { $days_in_month } లో { $days_with_stops }

journal.window.map.month.area.days.show.all = { $quantity ->
    [one] { $count } రోజు చూపండి
   *[other] { $count } రోజులు అన్నీ చూపండి
}

journal.window.map.month.area.distance.first = { $direction ->
   *[east] జాబితాలో మొదటి ప్రాంతం నుండి { $distance } తూర్పు
    [north-east] జాబితాలో మొదటి ప్రాంతం నుండి { $distance } ఈశాన్యం
    [north] జాబితాలో మొదటి ప్రాంతం నుండి { $distance } ఉత్తరం
    [north-west] జాబితాలో మొదటి ప్రాంతం నుండి { $distance } వాయవ్యం
    [west] జాబితాలో మొదటి ప్రాంతం నుండి { $distance } పడమర
    [south-west] జాబితాలో మొదటి ప్రాంతం నుండి { $distance } నైరుతి
    [south] జాబితాలో మొదటి ప్రాంతం నుండి { $distance } దక్షిణం
    [south-east] జాబితాలో మొదటి ప్రాంతం నుండి { $distance } ఆగ్నేయం
}

journal.window.map.month.area.distance.month = { $direction ->
   *[east] ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } తూర్పు
    [north-east] ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } ఈశాన్యం
    [north] ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } ఉత్తరం
    [north-west] ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } వాయవ్యం
    [west] ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } పడమర
    [south-west] ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } నైరుతి
    [south] ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } దక్షిణం
    [south-east] ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } ఆగ్నేయం
}

journal.window.map.month.area.distance.trip = { $direction ->
   *[east] ఈ ప్రయాణంలో ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } తూర్పు
    [north-east] ఈ ప్రయాణంలో ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } ఈశాన్యం
    [north] ఈ ప్రయాణంలో ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } ఉత్తరం
    [north-west] ఈ ప్రయాణంలో ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } వాయవ్యం
    [west] ఈ ప్రయాణంలో ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } పడమర
    [south-west] ఈ ప్రయాణంలో ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } నైరుతి
    [south] ఈ ప్రయాణంలో ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } దక్షిణం
    [south-east] ఈ ప్రయాణంలో ఎక్కువ రోజులున్న ప్రాంతం నుండి { $distance } ఆగ్నేయం
}

journal.window.map.month.area.live.days = { $quantity ->
    [one] { $name }, ఈ నెలలో { $count } రోజు
   *[other] { $name }, ఈ నెలలో { $count } రోజులు
}

journal.window.map.month.area.open.stops =
    { $quantity ->
    [one] 1 సందర్శనకు రాక లేదా బయలుదేరిన సమయం తెలియదు. అందువల్ల దాని వ్యవధి గంటలు లేదా రాత్రుల లెక్కలో చేరదు. ఆ రోజు మాత్రం లెక్కలో చేరుతుంది.
   *[other] { $count } సందర్శనలకు రాక లేదా బయలుదేరిన సమయం తెలియదు. అందువల్ల వాటి వ్యవధి గంటలు లేదా రాత్రుల లెక్కలో చేరదు. ఆ రోజులు మాత్రం లెక్కలో చేరుతాయి.
}

journal.window.map.month.area.size = { $size } వెడల్పు ప్రాంతం

journal.window.map.month.areas.list.region =
    { $quantity ->
    [one] { $count } ప్రాంతం { $area }, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
   *[other] { $count } ప్రాంతాలు { $area }, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
}

journal.window.map.month.areas.list.region.home =
    { $quantity ->
    [one] { $area } చుట్టూ { $count } ప్రాంతం, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
   *[other] { $area } చుట్టూ { $count } ప్రాంతాలు, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
}

journal.window.map.month.areas.list.region.shared =
    { $quantity ->
    [one] { $count } ప్రాంతం { $area }, అన్నీ { $region } లో, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
   *[other] { $count } ప్రాంతాలు { $area }, అన్నీ { $region } లో, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
}

journal.window.map.month.areas.list.region.shared.home =
    { $quantity ->
    [one] { $area } చుట్టూ { $count } ప్రాంతం, అన్నీ { $region } లో, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
   *[other] { $area } చుట్టూ { $count } ప్రాంతాలు, అన్నీ { $region } లో, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
}

journal.window.map.month.areas.list.trip =
    { $quantity ->
    [one] { $date } ప్రయాణంలో { $count } ప్రాంతం, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
   *[other] { $date } ప్రయాణంలో { $count } ప్రాంతాలు, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
}

journal.window.map.month.areas.list.trip.shared =
    { $quantity ->
    [one] { $date } ప్రయాణంలో { $count } ప్రాంతం, అన్నీ { $region } లో, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
   *[other] { $date } ప్రయాణంలో { $count } ప్రాంతాలు, అన్నీ { $region } లో, ఎక్కువ రోజులున్న ప్రాంతాలు ముందు.
}

journal.window.map.month.areas.live.zoom = { $quantity ->
    [one] { $count } ప్రాంతం మీద దగ్గరకు జూమ్ అయింది
   *[other] { $count } ప్రాంతాల మీద దగ్గరకు జూమ్ అయింది
}

journal.window.map.month.areas.outlined = { $quantity ->
    [one] { $count } ప్రాంతం అవుట్‌లైన్ అయింది
   *[other] { $count } ప్రాంతాలు అవుట్‌లైన్ అయ్యాయి
}

journal.window.map.month.areas.outside.show.all = { $quantity ->
    [one] మ్యాప్ బయట { $count } ప్రాంతం · అన్నీ చూపండి
   *[other] మ్యాప్ బయట { $count } ప్రాంతాలు · అన్నీ చూపండి
}

journal.window.map.month.areas.show.all = { $quantity ->
    [one] { $count } ప్రాంతం చూపండి
   *[other] { $count } ప్రాంతాలు అన్నీ చూపండి
}

journal.window.map.month.day.location.none = { $date }{ $slot1 }నాటి లొకేషన్ మీ జర్నల్‌లో లేదు. లొకేషన్ పాజ్ అయి ఉండవచ్చు లేదా ఆఫ్‌లో ఉండవచ్చు. లేదా ఫోన్ మీ జర్నల్‌కు కనెక్ట్ కాలేకపోయి ఉండవచ్చు. కారణమేదో మీ జర్నల్‌కు తెలియదు.

journal.window.map.month.day.stay.readings =
    { $quantity ->
    [one] ఈ ఆగిన చోటుకు మీ ఫోన్ పంపిన { $count } కొలత జాబితాలో ఉంది
   *[other] మీ ఫోన్ పంపిన { $count } కొలతల ఆధారంగా మీ జర్నల్ తేల్చిన ఆగిన చోటు
}

journal.window.map.month.days.show.fewer = తక్కువ రోజులు చూపండి

journal.window.map.month.explanation.midnight = { $month }{ $slot1 }లోపలి{ $slot2 }సమయం మాత్రమే లెక్క. { $previous }{ $slot3 }{ $day }{ $slot4 }న మొదలైన సందర్శన{ $slot5 }అర్ధరాత్రి నుండి లెక్క.

journal.window.map.month.heading = { $month }{ $slot1 }{ $year }

journal.window.map.month.live.areas.all = అన్ని ప్రాంతాలను చూపుతోంది

journal.window.map.month.live.choice.none = ఏమీ ఎంచుకోలేదు

journal.window.map.month.live.fit = మ్యాప్ అమర్చబడింది

journal.window.map.month.live.showing.choice = { $name }{ $slot1 }చూపిస్తోంది

journal.window.map.month.live.showing.home = { $area } చుట్టూ చూపిస్తోంది

journal.window.map.month.location.gaps =
    { $quantity ->
    [one] { $count } రోజున లొకేషన్ నిల్వ కాలేదు.
   *[other] { $count } రోజుల్లో లొకేషన్ నిల్వ కాలేదు.
}

journal.window.map.month.map.area.summary = { $shaded_quantity ->
    [one] { $area } మ్యాప్: { $shaded_areas } మసక ప్రాంతం, { $size } వెడల్పు. అదే ప్రాంతం ఈ నెల ప్రాంతాల కింద జాబితాలో ఉంది.
   *[other] { $area } మ్యాప్: { $shaded_areas } మసక ప్రాంతాలు, ఒక్కొక్కటి { $size } వెడల్పు. అవే ప్రాంతాలు ఈ నెల ప్రాంతాల కింద జాబితాలో ఉన్నాయి.
}

journal.window.map.month.map.area.summary.home = { $shaded_quantity ->
    [one] { $area } చుట్టూ ఉన్న ప్రాంతం మ్యాప్: { $shaded_areas } మసక ప్రాంతం, { $size } వెడల్పు. అదే ప్రాంతం ఈ నెల ప్రాంతాల కింద జాబితాలో ఉంది.
   *[other] { $area } చుట్టూ ఉన్న ప్రాంతం మ్యాప్: { $shaded_areas } మసక ప్రాంతాలు, ఒక్కొక్కటి { $size } వెడల్పు. అవే ప్రాంతాలు ఈ నెల ప్రాంతాల కింద జాబితాలో ఉన్నాయి.
}

journal.window.map.month.map.group.summary =
    { $shaded_quantity ->
    [one] { $area_quantity ->
        [one] { $area } మ్యాప్: { $shaded_areas } మసక ప్రాంతం, { $size } వెడల్పు, ఈ నెల ప్రాంతాల కింద జాబితాలో ఉన్న { $areas } ప్రాంతాన్ని కలిగి ఉంది.
       *[other] { $area } మ్యాప్: { $shaded_areas } మసక ప్రాంతం, { $size } వెడల్పు, ఈ నెల ప్రాంతాల కింద జాబితాలో ఉన్న { $areas } ప్రాంతాలను కలిగి ఉంది.
    }
   *[other] { $area_quantity ->
        [one] { $area } మ్యాప్: { $shaded_areas } మసక ప్రాంతాలు, ఒక్కొక్కటి { $size } వెడల్పు, ఈ నెల ప్రాంతాల కింద జాబితాలో ఉన్న { $areas } ప్రాంతాన్ని కలిగి ఉన్నాయి.
       *[other] { $area } మ్యాప్: { $shaded_areas } మసక ప్రాంతాలు, ఒక్కొక్కటి { $size } వెడల్పు, ఈ నెల ప్రాంతాల కింద జాబితాలో ఉన్న { $areas } ప్రాంతాలను కలిగి ఉన్నాయి.
    }
}

journal.window.map.month.map.group.summary.home =
    { $shaded_quantity ->
    [one] { $area_quantity ->
        [one] { $area } చుట్టూ ఉన్న ప్రాంతం మ్యాప్: { $shaded_areas } మసక ప్రాంతం, { $size } వెడల్పు, ఈ నెల ప్రాంతాల కింద జాబితాలో ఉన్న { $areas } ప్రాంతాన్ని కలిగి ఉంది.
       *[other] { $area } చుట్టూ ఉన్న ప్రాంతం మ్యాప్: { $shaded_areas } మసక ప్రాంతం, { $size } వెడల్పు, ఈ నెల ప్రాంతాల కింద జాబితాలో ఉన్న { $areas } ప్రాంతాలను కలిగి ఉంది.
    }
   *[other] { $area_quantity ->
        [one] { $area } చుట్టూ ఉన్న ప్రాంతం మ్యాప్: { $shaded_areas } మసక ప్రాంతాలు, ఒక్కొక్కటి { $size } వెడల్పు, ఈ నెల ప్రాంతాల కింద జాబితాలో ఉన్న { $areas } ప్రాంతాన్ని కలిగి ఉన్నాయి.
       *[other] { $area } చుట్టూ ఉన్న ప్రాంతం మ్యాప్: { $shaded_areas } మసక ప్రాంతాలు, ఒక్కొక్కటి { $size } వెడల్పు, ఈ నెల ప్రాంతాల కింద జాబితాలో ఉన్న { $areas } ప్రాంతాలను కలిగి ఉన్నాయి.
    }
}

journal.window.map.month.map.nothing.drawn = ఇక్కడ ఏమీ గీయలేదు

journal.window.map.month.readings.undrawn = { $quantity ->
    [one] గీయలేదు: { $count } కొలత.
   *[other] గీయలేదు: { $count } కొలతలు.
}

journal.window.map.month.stops.calendar =
    { $stops_quantity ->
    [one] { $days_in_month } రోజుల్లో { $days_with_stops } రోజున ఆగిన చోట్లు ఉన్నాయి
   *[other] { $days_in_month } రోజుల్లో { $days_with_stops } రోజుల్లో ఆగిన చోట్లు ఉన్నాయి
}

journal.window.map.month.stops.glance =
    { $stops_quantity ->
    [one] { $days_in_month } రోజుల్లో { $days_with_stops } రోజున ఆగిన చోట్లు ఉన్నాయి.
   *[other] { $days_in_month } రోజుల్లో { $days_with_stops } రోజుల్లో ఆగిన చోట్లు ఉన్నాయి.
}

journal.window.map.month.stops.glance.home.days =
    { $stops_quantity ->
    [one] { $days_in_month } రోజుల్లో { $days_with_stops } రోజున ఆగిన చోట్లు ఉన్నాయి: { $home_days } { $home_area } చుట్టూ.
   *[other] { $days_in_month } రోజుల్లో { $days_with_stops } రోజుల్లో ఆగిన చోట్లు ఉన్నాయి: { $home_days } { $home_area } చుట్టూ.
}

journal.window.map.month.stops.glance.trips.far.days =
    { $trip_quantity ->
    [one] { $days_in_month } రోజుల్లో { $days_with_stops } రోజుల్లో { $stops_quantity ->
        [one] ఆగిన చోటు ఉంది
       *[other] ఆగిన చోట్లు ఉన్నాయి
    }: { $home_days } రోజులు { $home_area } చుట్టూ, మరియు { $distance } కంటే దూరంగా { $trips } ప్రయాణం.
   *[other] { $days_in_month } రోజుల్లో { $days_with_stops } రోజుల్లో { $stops_quantity ->
        [one] ఆగిన చోటు ఉంది
       *[other] ఆగిన చోట్లు ఉన్నాయి
    }: { $home_days } రోజులు { $home_area } చుట్టూ, మరియు { $distance } కంటే దూరంగా { $trips } ప్రయాణాలు.
}

journal.window.map.month.stops.undrawn.hidden = { $quantity ->
    [one] మీరు దాచిన ప్రదేశం
   *[other] మీరు దాచిన { $count } ప్రదేశాలు
}

journal.window.map.month.stops.undrawn.over.margin = { $quantity ->
    [one] { $count } ఆగిన చోటు, దోష పరిధి { $margin } కంటే ఎక్కువ లేదా నివేదించబడలేదు
   *[other] { $count } ఆగిన చోట్లు, దోష పరిధి { $margin } కంటే ఎక్కువ లేదా నివేదించబడలేదు
}

journal.window.map.month.strip.faded.bar = మసక బార్‌లో రాక లేదా బయలుదేరిన సమయం లేదు.

journal.window.map.month.strip.visits.and.stays = నిండిన బార్‌లు నివేదించిన స్టాప్‌లను చూపుతాయి. అవుట్‌లైన్ బార్‌లు మీ జర్నల్ తేల్చిన ఆగిన చోట్లను చూపుతాయి.

journal.window.map.month.time.all.day = రోజంతా

journal.window.map.month.time.from = { $time }{ $slot1 }నుండి

journal.window.map.month.time.until = { $time }{ $slot1 }వరకు

journal.window.map.month.zoom.notice = దగ్గరకు జూమ్ అయింది.

journal.window.map.months.label.april = ఏప్రిల్

journal.window.map.months.label.august = ఆగస్టు

journal.window.map.months.label.december = డిసెంబర్

journal.window.map.months.label.february = ఫిబ్రవరి

journal.window.map.months.label.january = జనవరి

journal.window.map.months.label.july = జూలై

journal.window.map.months.label.june = జూన్

journal.window.map.months.label.march = మార్చి

journal.window.map.months.label.may = మే

journal.window.map.months.label.november = నవంబర్

journal.window.map.months.label.october = అక్టోబర్

journal.window.map.months.label.september = సెప్టెంబర్

journal.window.map.navigation.go.day = { $date } కు వెళ్ళండి

journal.window.map.navigation.go.month = { $month } { $year } కు వెళ్ళండి

journal.window.map.option.label.home = ఇల్లు

journal.window.map.option.label.nothing = ఏమీ

journal.window.map.option.label.work = పని

journal.window.map.place.named.link = మీరు "{ $name }" అని పేరు పెట్టిన ప్రదేశం

journal.window.map.place.named.reason = మీరు ఈ ప్రదేశానికి "{ $name }" అని పేరు పెట్టారు.

journal.window.map.place.stays.show.more = మరిన్ని చూపండి (ఇంకా { $remaining })

journal.window.map.place.visibility.hidden = · దాచబడింది

journal.window.map.response.accuracy.busy = లొకేషన్ ఖచ్చితత్వం ఇప్పటికే డౌన్‌లోడ్ అవుతోంది.

journal.window.map.response.accuracy.busy.detail = డౌన్‌లోడ్ నడుస్తోంది

journal.window.map.response.accuracy.download.failed = లొకేషన్ ఖచ్చితత్వాన్ని డౌన్‌లోడ్ చేయడం సాధ్యం కాలేదు.

journal.window.map.response.accuracy.not.offered = మీ జర్నల్ ఈ వెర్షన్‌లో లొకేషన్ ఖచ్చితత్వం డౌన్‌లోడ్ లేదు.

journal.window.map.response.accuracy.not.offered.detail = ఏమీ ఇవ్వబడలేదు

journal.window.map.response.accuracy.remove.failed = లొకేషన్ ఖచ్చితత్వాన్ని తీసివేయడం సాధ్యం కాలేదు.

journal.window.map.response.area.unavailable = మీ జర్నల్‌తో వచ్చే ప్రదేశాల పేర్లను చదవడం సాధ్యం కాలేదు.

journal.window.map.response.day.invalid = ఆ రోజును ఉపయోగించడం సాధ్యం కాలేదు.

journal.window.map.response.day.invalid.detail = రోజు దొరకలేదు

journal.window.map.response.edit.alias = { $slot1 } { $slot2 }, { $slot3 } లేదా { $slot4 } అయి ఉండాలి

journal.window.map.response.edit.body = అభ్యర్థన బాడీ ఒక { $slot1 } ఆబ్జెక్ట్ అయి ఉండాలి

journal.window.map.response.edit.failed = ఆ మార్పును సేవ్ చేయడం సాధ్యం కాలేదు.

journal.window.map.response.edit.hidden = { $slot1 } { $slot2 } లేదా { $slot3 } అయి ఉండాలి

journal.window.map.response.edit.invalid = ఆ మార్పును ఉపయోగించడం సాధ్యం కాలేదు.

journal.window.map.response.edit.name = { $slot1 } స్ట్రింగ్ లేదా { $slot2 } అయి ఉండాలి

journal.window.map.response.month.invalid =ఆ నెలను ఉపయోగించలేకపోయింది.

journal.window.map.response.month.invalid.detail = నెల { $slot1 } అయి ఉండాలి

journal.window.map.response.place.unknown = ఆ ప్రదేశం మీ జర్నల్‌లో లేదు.

journal.window.map.response.place.unknown.detail = ప్రదేశం దొరకలేదు

journal.window.map.section.heading.areas.this.month = ఈ నెల ప్రాంతాలు

journal.window.map.section.heading.day.by.day = రోజువారీ వివరాలు

journal.window.map.section.heading.deleting.any.of.this = వీటిలో దేన్నైనా తొలగించడం

journal.window.map.section.heading.edit.this.place = ఈ ప్రదేశాన్ని సవరించండి

journal.window.map.section.heading.location.accuracy = లొకేషన్ ఖచ్చితత్వం

journal.window.map.section.heading.the.day.in.order = రోజు, క్రమంలో

journal.window.map.section.heading.the.map = మ్యాప్

journal.window.map.section.heading.the.month.at.a.glance = ఒక్క చూపులో నెల

journal.window.map.section.heading.visits.and.stays.here = ఇక్కడి సందర్శనలు, ఆగిన చోట్లు

journal.window.map.status.text.couldn.t.open.this.month.s = ఈ నెల లొకేషన్‌ను తెరవలేకపోయింది.

journal.window.map.text.loading = లోడ్ అవుతోంది…

journal.window.map.text.loading.this.day.s.location = ఈ రోజు లొకేషన్ లోడ్ అవుతోంది…

journal.window.map.text.loading.your.journal.s.location = మీ జర్నల్ లొకేషన్ లోడ్ అవుతోంది…

journal.window.map.time.since = { $start } నుండి

journal.window.map.time.until = { $end } వరకు

journal.window.map.visible.text.a.hidden.place.is.off.the = దాచిన ప్రదేశం మ్యాప్‌లో కనిపించదు. మీరు ఏ రోజు ఎక్కడ ఉన్నారో జర్నల్ రాసేటప్పుడు ఈ ప్రదేశాన్ని శోధనలో, కనెక్ట్ అయిన ఏజెంట్‌లకు, కార్యకలాపాల్లో మినహాయిస్తుంది. కొత్త రోజువారీ సారాంశాలలోనూ మినహాయిస్తుంది.

journal.window.map.visible.text.a.place.is.a.spot.your = రెండు వేర్వేరు తేదీల్లో ఫోన్ నివేదించిన సందర్శనలు లేదా ఆగిన చోట్లు ఒకే చోటుగా పరిగణించేంత దగ్గరగా ఉంటే అది ఒక ప్రదేశం. ఉజ్జాయింపు లొకేషన్‌తో ప్రదేశం ఏర్పడదు.

journal.window.map.visible.text.a.place.lasts.as.long.as = ప్రదేశం ఏర్పడటానికి మూలమైన సెగ్మెంట్ ఉన్నంతకాలం ఆ ప్రదేశం ఉంటుంది. ఆ సెగ్మెంట్‌లను జ్ఞాపకాల వ్యూలో తొలగిస్తే ప్రదేశం, దాని పేరు కూడా పోతాయి.

journal.window.map.visible.text.a.place.starts.from.visits.within = కనీసం రెండు తేదీల్లో సందర్శనలు లేదా ఆగిన చోట్లు ఒకదానికొకటి { $near } లోపల, మరే ప్రదేశం నుంచైనా { $apart } కంటే ఎక్కువ దూరంలో ఉంటే ప్రదేశం ఏర్పడుతుంది. తరువాత { $near } లోపలివి దానిలో చేరతాయి. దోష పరిధి { $near } దాటితే అవి ప్రదేశాన్ని ఏర్పరచవు, దానిలో చేరవు.

journal.window.map.visible.text.a.place.you.hid.isn.t = మీరు దాచిన ప్రదేశం మ్యాప్‌లో కనిపించదు. దాని సందర్శనలు ఆయా రోజుల జాబితాల్లో కనిపిస్తాయి.

journal.window.map.visible.text.a.stay.is.worked.out.within = వరుసగా తీసిన ఖచ్చితమైన కొలతలకు మధ్య ఐదు నిమిషాలకు మించకుండా, మొదటి కొలతకు { $distance } లోపల కనీసం ఐదు నిమిషాలు ఉంటే ఆగిన చోటు తేలుతుంది. ఉజ్జాయింపు కొలతలతో అది తేలదు. మొదటి, చివరి కొలతల సమయాలే ప్రారంభం, ముగింపు.

journal.window.map.visible.text.a.stop.at.one.of.your.places = మీ ప్రదేశాల్లో ఎక్కడైనా ఆగితే మ్యాప్‌లో అక్కడే చూపుతుంది. అందువల్ల ఒక ప్రదేశం రెండు ప్రాంతాలుగా విడిపోదు. దోష పరిధి తెలియకపోతే లేదా { $margin } దాటితే ఆగిన చోటు కనిపించదు. ఆగిన చోట్ల మధ్య సమయమూ కనిపించదు.

journal.window.map.visible.text.also.in.this.area = ఈ ప్రాంతంలో ఇంకా

journal.window.map.visible.text.checking.location.accuracy.before.using.it = లొకేషన్ ఖచ్చితత్వం కోసం డౌన్‌లోడ్ చేసిన ఫైళ్లను వాడే ముందు తనిఖీ చేస్తోంది. మీరు మీ జర్నల్ వాడుతూనే ఉండవచ్చు.

journal.window.map.visible.text.days.here = ఇక్కడి రోజులు

journal.window.map.visible.text.days.with.a.stop = ఆగిన చోటు ఉన్న రోజులు

journal.window.map.visible.text.each.area.is.about.across = ప్రతి ప్రాంతం దాదాపు { $distance } వెడల్పు. ఇందులో నివేదించిన స్టాప్‌లు, మీ జర్నల్ తేల్చిన ఏవైనా ఆగిన చోట్లు ఉంటాయి.

journal.window.map.visible.text.every.record.above.opens.in.transcripts = పైనున్న ప్రతి నమోదును జ్ఞాపకాల వ్యూలో తెరవవచ్చు, అక్కడ దాని సెగ్మెంట్‌లను మిగతా వాటిలాగే తొలగించవచ్చు. తొలగించిన సెగ్మెంట్ మ్యాప్ వ్యూలో, వెతుకులాటలో ఇక కనిపించదు.

journal.window.map.visible.text.filled.bars.are.visits.your.phone = నిండిన బార్‌లు నివేదించిన స్టాప్‌లను చూపుతాయి. అవుట్‌లైన్ బార్‌లు మీ జర్నల్ తేల్చిన ఆగిన చోట్లను చూపుతాయి. దాని కొలతలు చూడడానికి ఒక రోజును ఎంచుకోండి.

journal.window.map.visible.text.for.readings.the.times.are.the = వరుసలో చూపే సమయాలు మొదటి, చివరి కొలతలవి. మీరు ఎక్కడ ఎంతసేపు ఉన్నారో అవి చెప్పవు.

journal.window.map.visible.text.hidden = దాచబడింది

journal.window.map.visible.text.hours.are.shown.for.one.area = గంటలు ఒకేసారి ఒక ప్రాంతానికి చూపబడతాయి, రెండు చివరలు తెలిసిన సమయానికి మాత్రమే. ప్రాంతాల మధ్య అవి కలపబడవు, ఎందుకంటే రెండు నివేదికలు ఒకే గంటను రెండు ప్రాంతాల్లో పెట్టవచ్చు.

journal.window.map.visible.text.hours.with.both.ends.known = ప్రారంభం, ముగింపు తెలిసిన గంటలు

journal.window.map.visible.text.location.accuracy.is.on = లొకేషన్ ఖచ్చితత్వం ఆన్.

journal.window.map.visible.text.location.accuracy.is.unavailable = లొకేషన్ ఖచ్చితత్వం అందుబాటులో లేదు.

journal.window.map.visible.text.location.may.have.been.paused.or = లొకేషన్ పాజ్ అయి ఉండవచ్చు లేదా ఆఫ్‌లో ఉండవచ్చు. లేదా ఫోన్ మీ జర్నల్‌కు కనెక్ట్ కాలేకపోయి ఉండవచ్చు. కారణమేదో జర్నల్‌కు తెలియదు.

journal.window.map.visible.text.location.was.kept.this.day.but = ఆ రోజు లొకేషన్ నిల్వ అయింది, కానీ ఆగిన చోట్లు లేవు.

journal.window.map.visible.text.named.features.only.streets.not.shown = పేరు ఉన్న ఫీచర్‌లు మాత్రమే; వీధులు చూపబడవు.

journal.window.map.visible.text.nights = రాత్రులు

journal.window.map.visible.text.no.location.kept.for.this.day = ఈ రోజుకు లొకేషన్ నిల్వ కాలేదు.

journal.window.map.visible.text.no.location.kept.for.this.month = ఈ నెలకు లొకేషన్ నిల్వ కాలేదు.

journal.window.map.visible.text.no.places.yet = ఇంకా ప్రదేశాలు లేవు.

journal.window.map.visible.text.no.stops.to.draw.this.month = ఈ నెల మ్యాప్‌లో చూపడానికి ఆగిన చోట్లు లేవు.

journal.window.map.visible.text.not.drawn.here = ఇక్కడ గీయలేదు:

journal.window.map.visible.text.nothing.drawn.here = · ఇక్కడ ఏమీ గీయలేదు

journal.window.map.visible.text.on.the.map.a.run.of = ఖచ్చితమైన కొలతల వరుసను మ్యాప్‌లో మధ్య కొలత దగ్గర ఒక చుక్కగా చూపుతుంది. దాంతో ఆ రోజు ఒక మార్గంలా కనిపించదు. జాబితా ప్రతి కొలతనూ లెక్కిస్తుంది.

journal.window.map.visible.text.saved = సేవ్ అయింది.

journal.window.map.visible.text.shades.run.from.day.lightest.through = ఈ ఐదు రంగు ఛాయలు మీరు ఇక్కడ ఎన్ని రోజులు ఆగారో చూపుతాయి. పరిధులు: 1 రోజు, 2 నుండి 3 రోజులు, 4 నుండి 7 రోజులు, 8 నుండి 14 రోజులు, 15 లేదా అంతకంటే ఎక్కువ రోజులు.

journal.window.map.visible.text.show.fewer = తక్కువ చూపండి

journal.window.map.visible.text.stops = ఆగిన చోట్లు

journal.window.map.visible.text.stops.in.order = ఆగిన చోట్లు, క్రమంలో

journal.window.map.visible.text.that.change.couldn.t.be.saved = ఆ మార్పును సేవ్ చేయడం సాధ్యం కాలేదు.

journal.window.map.visible.text.the.shade.counts.days.not.hours = రంగు గంటల్ని కాదు, రోజుల్ని సూచిస్తుంది. ఎన్ని నివేదికలున్నా ఒక్కో ప్రాంతంలో రోజుకు ఒక్కసారే లెక్క. రాక లేదా బయలుదేరిన సమయం తెలియకున్నా సందర్శన జరిగిన రోజు లెక్కలోకి వస్తుంది.

journal.window.map.visible.text.the.stops.your.journal.holds.for = ఈ నెల మీ జర్నల్‌లో నిల్వైన ఆగిన చోట్లు. ప్రాంతం రంగు అక్కడ ఆగిన రోజుల సంఖ్యను సూచిస్తుంది.

journal.window.map.visible.text.there.s.no.street.map.a = వీధి మ్యాప్ లేదు. వీధి మ్యాప్ ఒక మ్యాప్ సేవ నుండి ముక్క ముక్కగా లోడ్ అవుతుంది, సరైన ముక్క అడిగితే ఆ సేవకు మీరు ఎక్కడ ఉన్నారో తెలుస్తుంది.

journal.window.map.visible.text.there.s.no.street.map.the = వీధి మ్యాప్ లేదు. పేర్లు మీ జర్నల్‌తో వచ్చినవి, లేదా మీరు డౌన్‌లోడ్ చేసినవి. ఏ మ్యాప్ సేవనూ ఏమీ అడగదు.

journal.window.map.visible.text.to.remove.a.visit.or.stay = సందర్శనను లేదా ఆగిన చోటును తీసివేయాలంటే ఆ రోజును తెరిచి, దాని ఎంట్రీలను జ్ఞాపకాల వ్యూలో తొలగించండి. అక్కడ సందర్శన లేదా ఆగిన చోటు ఉన్నంతకాలం ఆ ప్రదేశం ఉంటుంది.

journal.window.map.visible.text.what.you.call.a.place.a = ప్రదేశానికి మీరు పెట్టిన పేరు, అది ఇల్లు లేదా పని అయినా, శోధనలో, మీ జర్నల్ సొంత ఆలోచనలో వాడుతుంది. మీ జర్నల్ మొత్తంలోని ట్రాన్స్క్రిప్ట్‌లను చూసే అనుమతి ఉన్న ఏజెంట్ ఆ పేరును చదవగలదు.

journal.window.map.visible.text.where = ఎక్కడ

journal.window.map.visible.text.where.starts.around.the.area.within = "ఎక్కడ" ఎక్కువ రోజులున్న ప్రాంతం చుట్టూ మొదలవుతుంది: దానికి { $distance } దూరంలోపు ఉన్న ప్రతి ఆగిన చోటు. అంతకంటే దూరంగా ఆగిన చోటు ఉన్న రోజుల వరుస ఒక ప్రయాణం, దాని తేదీల పేరుతో.

journal.window.map.visible.text.with.location.accuracy.a.visit.can = లొకేషన్ ఖచ్చితత్వం ఉంటే, ఫోన్ దోష పరిధిలోని ప్రదేశాల "దగ్గర" అని సందర్శనను చూపవచ్చు. ఆ పేరు ఎలా వచ్చిందో ప్రతి నమోదు చెబుతుంది.

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = లొకేషన్ ఖచ్చితత్వం ఉంటే, ఫోన్ దోష పరిధి అంతా ఒక ప్రదేశం అవుట్‌లైన్‌లో ఉన్నప్పుడు సందర్శన ఆ ప్రదేశం "వద్ద" అని కనిపిస్తుంది. ఆ పరిధిలోని ప్రదేశాలు "దగ్గర" అని కనిపిస్తాయి. పరిధి అంతా బస్తీ లేదా పట్టణం వంటి పెద్ద అవుట్‌లైన్‌లో ఉంటే "లో" అని కనిపిస్తుంది. ప్రతి నమోదు పేరుకు కారణం చెబుతుంది.

journal.window.map.visible.text.without.it.a.visit.is.named = ఆ ఖచ్చితత్వం లేకపోతే, సందర్శనకు దగ్గరి పట్టణం పేరు వస్తుంది.

journal.window.map.visible.text.without.location.accuracy.each.reading.is = లొకేషన్ ఖచ్చితత్వం లేకపోతే, కొలతకు ఆ ప్రాంతాన్ని సూచించే పట్టణం పేరు వస్తుంది. మీరు ఉన్న పట్టణం అదే కాకపోవచ్చు. అందుకే "దగ్గర" అని కనిపిస్తుంది.

journal.window.map.visible.text.you.can.name.a.place.hiding.within = ప్రదేశానికి పేరు పెట్టవచ్చు, ఇల్లు లేదా పని అనవచ్చు, లేదా దాచవచ్చు. దాచితే దాని చుట్టూ { $distance } లోపల ఉన్నదేదీ మ్యాప్‌లో కనిపించదు. రోజూ మీరు ఎక్కడ ఉన్నారో రాసేటప్పుడు జర్నల్ దాన్ని మినహాయిస్తుంది. ఆ రోజు జాబితాలో మాత్రం కనిపిస్తుంది.

journal.window.map.visible.text.your.journal.couldn.t.read.the = ఆ రోజు నిల్వ చేసిన లొకేషన్‌ను మీ జర్నల్ చదవలేకపోయింది.

journal.window.map.visible.text.your.journal.draws.this.from.the = మీ ఫోన్ పంపిన కొలతలు, జర్నల్‌తో వచ్చిన లేదా మీరు డౌన్‌లోడ్ చేసిన పేర్లతో జర్నల్ ఈ మ్యాప్‌ను గీస్తుంది. ఏ మ్యాప్ సేవకూ అభ్యర్థన పంపదు.

journal.window.map.visible.text.your.phone.often.reports.an.arrival = మీ ఫోన్ తరచు ముందు రాకను, తర్వాత సందర్శన మొత్తాన్ని నివేదిస్తుంది. రెండు నివేదికలూ ఒకే సందర్శనకు సంబంధించినవి.

journal.window.map.week.heading = { $date }{ $slot1 }వారం

journal.window.map.week.readings.without.stops = { $quantity ->
    [one] { $count } కొలత, సందర్శనలు లేదా ఆగిన చోట్లు లేవు
   *[other] { $count } కొలతలు, సందర్శనలు లేదా ఆగిన చోట్లు లేవు
}

journal.window.map.window.explanation.a.place.in.your.journal = మీ జర్నల్‌లో ఒక ప్రదేశం

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = మీ జర్నల్ చదవలేకపోయిన సెగ్మెంట్

journal.window.map.window.explanation.a.stay.your.journal.worked.out = మీ జర్నల్ తేల్చిన ఆగిన చోటు

journal.window.map.window.explanation.a.visit.your.device.reported = మీ పరికరం నివేదించిన సందర్శన

journal.window.map.window.explanation.a.visit.your.phone.reported = మీ ఫోన్ నివేదించిన సందర్శన

journal.window.map.window.explanation.approximate.location.each.reading.is.only = ఉజ్జాయింపు లొకేషన్: ప్రతి కొలతలో కొన్ని కిలోమీటర్ల తేడా ఉండవచ్చు. పట్టణం గుర్తించడానికి అది చాలు, భవనం గుర్తించడానికి కాదు.

journal.window.map.window.explanation.approximate.location.miles = ఉజ్జాయింపు లొకేషన్: ప్రతి కొలతలో కొన్ని మైళ్ల తేడా ఉండవచ్చు. పట్టణం గుర్తించడానికి అది చాలు, భవనం గుర్తించడానికి కాదు.

journal.window.map.window.explanation.choose.a.day.in.the.calendar = క్యాలెండర్‌లో ఒక రోజు ఎంచుకోండి.

journal.window.map.window.explanation.choose.an.area.on.the.map = మ్యాప్‌పై లేదా జాబితాలో ఒక ప్రాంతం ఎంచుకోండి, లేదా క్యాలెండర్‌లో ఒక రోజు.

journal.window.map.window.explanation.each.bar.is.a.visit.your = ప్రతి బార్ నివేదించిన స్టాప్‌ను చూపుతుంది.

journal.window.map.window.explanation.from.a.checkin = చెక్-ఇన్ నుండి

journal.window.map.window.explanation.from.a.photo = ఫోటో నుండి
journal.window.map.window.explanation.hidden.from.the.map = మ్యాప్ నుండి దాచబడింది

journal.window.map.window.explanation.in.the.chosen.area = ఎంచుకున్న ప్రాంతంలో

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = లొకేషన్ ఖచ్చితత్వం డౌన్‌లోడ్ చేయలేకపోయింది. కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = లొకేషన్ ఖచ్చితత్వం మీ జర్నల్ ఫోల్డర్‌లో సేవ్ చేయలేకపోయింది.

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = లొకేషన్ ఖచ్చితత్వం కోసం ఉన్న ఫైల్ తనిఖీలో విఫలమైంది. వాడే ముందు దాన్ని మళ్ళీ డౌన్‌లోడ్ చేయండి.

journal.window.map.window.explanation.location.comes.from.the.solstone.app = లొకేషన్ మీ ఫోన్‌లోని solstone యాప్ నుండి వస్తుంది, మీరు అక్కడ దాన్ని ఆన్ చేసిన తర్వాత. అది స్వీకరించేదంతా మీ జర్నల్‌లోకి వెళ్తుంది, రోజు రోజుకు ఇక్కడ కనిపిస్తుంది.

journal.window.map.window.explanation.location.couldn.t.be.read = లొకేషన్ చదవలేకపోయింది

journal.window.map.window.explanation.map.fitted.to.these.areas = ఈ ప్రాంతాలకు సరిపోయేలా అమర్చిన మ్యాప్

journal.window.map.window.explanation.margin.of.error.over.or = దోష పరిధి { $margin } కంటే ఎక్కువ లేదా నివేదించబడలేదు

journal.window.map.window.explanation.no.named.town.nearby = దగ్గరలో పేరున్న పట్టణం లేదు

journal.window.map.window.explanation.open.it.in.transcripts.to.see = చూడటానికి లేదా తొలగించడానికి జ్ఞాపకాల వ్యూలో తెరవండి

journal.window.map.window.explanation.the.area.with.the.most.days = అత్యధిక రోజులున్న ప్రాంతం

journal.window.map.window.explanation.this.trip.s.busiest.area = ఈ ప్రయాణంలో అత్యధిక రోజులున్న ప్రాంతం

journal.window.map.window.explanation.this.version.of.your.journal.has = మీ జర్నల్ ఈ వెర్షన్‌లో లొకేషన్ ఖచ్చితత్వం డౌన్‌లోడ్ లేదు.

journal.window.map.window.explanation.tied.for.the.most.days = అత్యధిక రోజులున్న ప్రాంతాల్లో ఒకటి

journal.window.map.window.explanation.where.two.reports.cover.the.same = రెండు నివేదికల్లో ఒకే సమయం ఉంటే, గంటల లెక్కలో ఆ సమయం ఒక్కసారే చేరుతుంది.

journal.window.map.window.explanation.your.journal.couldn.t.read.part = మీ జర్నల్ ఈ రోజు లొకేషన్‌లోని కొంత భాగాన్ని చదవలేకపోయింది.

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = మీ వాచ్ ఉజ్జాయింపు లొకేషన్ మాత్రమే ఇస్తుంది. దాని కొలతలు పట్టణాన్ని గుర్తిస్తాయి, భవనాన్ని కాదు.

journal.window.entities.detail.tabs.label = ఎంటిటీ విభాగాలు

journal.window.entities.detail.tab.voice = గొంతు

journal.window.entities.detail.tab.manage = నిర్వహించండి

journal.window.entities.detail.hero.clue.badge = ఫాసెట్ ఆధారం

journal.window.entities.detail.hero.hidden.title = { $entity_name } దాచబడింది

journal.window.entities.detail.hero.hidden.body = సేవ్ చేసిన నోట్‌లు, ఫాసెట్‌లలో ఆ పేరుతో గుర్తించిన సందర్భాలు శోధనలో కనిపించవు, కనెక్ట్ అయిన ఏజెంట్‌లకు అందవు. మళ్ళీ చూపిస్తే అవి తిరిగి వస్తాయి.

journal.window.entities.detail.hero.id.title = ఈ పేరు ఒక ID లా కనిపిస్తోంది

journal.window.entities.detail.hero.id.body = ఇక్కడ ఇంకా నోట్‌లు లేవు. ఆ పేరును దాచండి, లేదా

journal.window.entities.detail.hero.duplicate.title = నకలు కావచ్చు: { $other_name }

journal.window.entities.detail.hero.duplicate.review = జతను సమీక్షించండి

journal.window.entities.detail.loading.named = { $entity_name } లోడ్ అవుతోంది…

journal.window.entities.detail.moments.hidden.notice = { $entity_name } దాచబడి ఉన్నంత వరకు నోట్‌లు కనిపించవు. వాటిని తిరిగి తీసుకురావడానికి పైన మళ్ళీ చూపండి.

journal.window.entities.connections.direct.heading = ప్రత్యక్ష ఆధారం ({ $count })

journal.window.entities.connections.calendar.heading = మీ క్యాలెండర్ నుండి మాత్రమే ({ $count })

journal.window.entities.connections.events.disclosure = { $events_quantity ->
    [one] { $events } ఉమ్మడి ఈవెంట్‌ల నుండి మాత్రమే
   *[other] { $events } ఉమ్మడి ఈవెంట్‌ల నుండి మాత్రమే
}

journal.window.entities.voice.subtitle = మీరు నమూనాను ప్లే చేసినప్పుడు మాత్రమే ఆడియో లోడ్ అవుతుంది. { $name } ది కాని ఏ నమూనానైనా తీసివేయండి.

journal.window.entities.voice.subtitle.unnamed = మీరు నమూనాను ప్లే చేసినప్పుడు మాత్రమే ఆడియో లోడ్ అవుతుంది. ఇక్కడికి చెందని ఏ నమూనానైనా తీసివేయండి.

journal.window.entities.voice.play = నమూనా ప్లే చేయండి

journal.window.entities.voice.stop = నమూనా ఆపండి

journal.window.entities.voice.playing = నమూనా ప్లే అవుతోంది…

journal.window.entities.voice.recording.removed = రికార్డింగ్ మీ జర్నల్ నుండి తీసివేయబడింది

journal.window.entities.voice.audio.unavailable = ఆడియో నమూనా అందుబాటులో లేదు

journal.window.entities.voice.removed.done = గొంతు నమూనా తీసివేయబడింది.

journal.window.entities.curation.notes.edit.helper.multi = { $facets } ఫాసెట్‌లలో ఈ నోట్‌ను అప్‌డేట్ చేస్తుంది. మీరు ఎడిట్ చేసిన నోట్‌ను రోజువారీ అప్‌డేట్‌లు మార్చవు. పాత రోజులను మళ్ళీ చదివినా పాత మాటలు తిరిగి రావు.

journal.window.entities.curation.notes.hide.toast.multi = { $facets } ఫాసెట్‌ల నుండి నోట్ దాచబడింది.

journal.window.entities.curation.notes.keep.effect = ఈ నోట్‌ను { $keep_facet } ఫాసెట్‌లో ఉంచి, { $other_facets } నుండి దాస్తుంది.

journal.window.entities.curation.notes.keep.heading = ఈ నోట్‌ను ఒకే ఫాసెట్‌లో ఉంచండి

journal.window.entities.curation.notes.keep.submit = { $keep_facet } ఫాసెట్‌లో ఉంచండి

journal.window.entities.curation.notes.keep.toast = నోట్ { $keep_facet } ఫాసెట్‌లో అలాగే ఉంది; { $other_facets } నుండి దాచబడింది.

journal.window.entities.curation.notes.menu.keep = ఒకే ఫాసెట్‌లో ఉంచండి…

journal.window.facets.activities.media.action.move = తరలించండి…

journal.window.facets.activities.media.action.move.label.photo = తరలించండి: ఫోటో ({ $time }), మరో కార్యకలాపానికి

journal.window.facets.activities.media.action.move.label.screenshot = తరలించండి: స్క్రీన్‌షాట్ ({ $time }), మరో కార్యకలాపానికి

journal.window.facets.activities.media.action.remove = తీసివేయండి

journal.window.facets.activities.media.action.remove.label.photo = తీసివేయండి: ఫోటో ({ $time }), ఈ కార్యకలాపం నుండి

journal.window.facets.activities.media.action.remove.label.screenshot = తీసివేయండి: స్క్రీన్‌షాట్ ({ $time }), ఈ కార్యకలాపం నుండి

journal.window.facets.activities.media.action.restore = రీస్టోర్ చేయండి

journal.window.facets.activities.media.action.restore.label.photo = రీస్టోర్ చేయండి: ఫోటో ({ $time }), ఈ కార్యకలాపానికి

journal.window.facets.activities.media.action.restore.label.screenshot = రీస్టోర్ చేయండి: స్క్రీన్‌షాట్ ({ $time }), ఈ కార్యకలాపానికి

journal.window.facets.activities.media.action.undo = అన్‌డూ చేయండి

journal.window.facets.activities.media.heading = చిత్రాలు

journal.window.facets.activities.media.kind.photo = ఫోటో

journal.window.facets.activities.media.kind.screenshot = స్క్రీన్‌షాట్

journal.window.facets.activities.media.load.failed = చిత్రాన్ని లోడ్ చేయలేకపోయింది

journal.window.facets.activities.media.move.cancel = ఇక్కడే ఉంచండి

journal.window.facets.activities.media.move.current = ప్రస్తుత కార్యకలాపం

journal.window.facets.activities.media.move.empty = దీన్ని తరలించడానికి ఆ సమయం చుట్టూ మరే కార్యకలాపమూ లేదు.

journal.window.facets.activities.media.move.error = ఆ చిత్రాన్ని తరలించలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.facets.activities.media.move.filter.empty = ఆ వెతుకులాటకు సరిపోలే కార్యకలాపాలు లేవు.

journal.window.facets.activities.media.move.filter.label = కార్యకలాపాలను ఫిల్టర్ చేయండి

journal.window.facets.activities.media.move.filter.placeholder = శీర్షిక, ఫాసెట్ లేదా సమయం ద్వారా వెతకండి

journal.window.facets.activities.media.move.group.nearby = చిత్రం సమయానికి దగ్గరగా

journal.window.facets.activities.media.move.group.other = ఇతర కార్యకలాపాలు

journal.window.facets.activities.media.move.heading.photo = ఫోటోను ({ $time }) మరో కార్యకలాపానికి తరలించండి

journal.window.facets.activities.media.move.heading.screenshot = స్క్రీన్‌షాట్‌ను ({ $time }) మరో కార్యకలాపానికి తరలించండి

journal.window.facets.activities.media.move.receipt = "{ $activity_title }" కార్యకలాపానికి తరలింది.

journal.window.facets.activities.media.open.image = పూర్తి పరిమాణంలో చూపండి

journal.window.facets.activities.media.open.label.photo = ఫోటోను తెరవండి, { $time }

journal.window.facets.activities.media.open.label.photo.described = ఫోటోను తెరవండి, { $time }: { $description }

journal.window.facets.activities.media.open.label.screenshot = స్క్రీన్‌షాట్‌ను తెరవండి, { $time }

journal.window.facets.activities.media.open.label.screenshot.described = స్క్రీన్‌షాట్‌ను తెరవండి, { $time }: { $description }

journal.window.facets.activities.media.relation.earlier = అంతకుముందు నాటిది

journal.window.facets.activities.media.relation.justafter = కొద్దిసేపటి తర్వాత

journal.window.facets.activities.media.relation.justbefore = కొద్దిసేపటి ముందు

journal.window.facets.activities.media.relation.nearby = ఆ సమయానికి దగ్గరగా

journal.window.facets.activities.media.relation.ownerpinned = మీరు చేర్చారు

journal.window.facets.activities.media.remove.error = ఆ చిత్రాన్ని తీసివేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.facets.activities.media.remove.receipt.photo = ఈ కార్యకలాపం నుండి తీసివేయబడింది. ఫోటో మీ జర్నల్‌లో ఉంటుంది.

journal.window.facets.activities.media.remove.receipt.screenshot = ఈ కార్యకలాపం నుండి తీసివేయబడింది. స్క్రీన్‌షాట్ మీ జర్నల్‌లో ఉంటుంది.

journal.window.facets.activities.media.removed.moved.to = "{ $activity_title }" కార్యకలాపానికి తరలింది

journal.window.facets.activities.media.removed.note = తీసివేసిన చిత్రాలు మీ జర్నల్‌లో ఉంటాయి. మీరు వాటిని రీస్టోర్ చేస్తే తప్ప ఇక్కడ మళ్ళీ లింక్ కావు.

journal.window.facets.activities.media.removed.summary = { $quantity ->
    [one] తీసివేసిన 1 చిత్రం
   *[other] తీసివేసిన { $count } చిత్రాలు
    }

journal.window.facets.activities.media.restore.error = ఆ చిత్రాన్ని రీస్టోర్ చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.facets.activities.media.restore.receipt = ఈ కార్యకలాపానికి రీస్టోర్ అయింది.

journal.window.facets.activities.media.show.all = { $quantity ->
    [one] { $count } చిత్రాన్ని చూపండి
   *[other] { $count } చిత్రాలన్నీ చూపండి
    }

journal.window.facets.activities.media.show.fewer = తక్కువ చూపండి

journal.window.facets.activities.media.time.unknown = తేదీ లేదు

journal.window.facets.activities.media.viewer.label.photo = ఫోటో వ్యూయర్

journal.window.facets.activities.media.viewer.label.screenshot = స్క్రీన్‌షాట్ వ్యూయర్

journal.window.entities.merge.keep.progress = { $total_quantity ->
        [one] { $total } జతను వేరుగా ఉంచుతోంది…
       *[other] { $total } జతలను వేరుగా ఉంచుతోంది…
    }
journal.window.entities.observation.none.with.entity.shared = { $entity_name } గురించి ఇక్కడ ఇంకా నోట్‌లు లేవు. పైనున్న కనెక్షన్‌లు ఉమ్మడి ఈవెంట్‌ల నుండి వచ్చాయి.
journal.window.facets.curation.ambiguity.resolved.partial = { $resolved_quantity ->
        [one] 1 ఎంపిక "{ $candidate_name }" పేరుగా సేవ్ అయింది; ఈ సమూహంలో { $remaining_quantity ->
            [one] 1 మిగిలింది.
           *[other] { $remaining } మిగిలాయి.
        }
       *[other] { $resolved } ఎంపికలు "{ $candidate_name }" పేరుగా సేవ్ అయ్యాయి; ఈ సమూహంలో { $remaining_quantity ->
            [one] 1 మిగిలింది.
           *[other] { $remaining } మిగిలాయి.
        }
    }
journal.window.facets.curation.ambiguity.resolved.receipt = { $resolved_quantity ->
        [one] 1 ఎంపిక "{ $candidate_name }" పేరుగా సేవ్ అయింది.
       *[other] { $resolved } ఎంపికలు "{ $candidate_name }" పేరుగా సేవ్ అయ్యాయి.
    }
journal.window.facets.curation.set.aside.subtitle = ఆటోమేటిక్‌గా నిర్వహించినవి లేదా పక్కన పెట్టినవి. ఇక్కడ ఏదీ మీ జవాబు కోసం వేచి లేదు.

journal.window.entities.connections.showing.count = { $shown_quantity ->
    [one] మొత్తం { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $shown } చూపిస్తోంది
   *[other] మొత్తం { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } లో { $shown } చూపిస్తోంది
}
journal.window.entities.list.select.page.count = { $total_quantity ->
    [one] ఈ పేజీలో { $total } ఎంచుకోండి
   *[other] ఈ పేజీలో { $total } ఎంచుకోండి
}
journal.window.facets.experiences.people.signin.required = ఒకరిని లింక్ చేయడానికి లేదా గ్రూప్ ప్రారంభించడానికి పైన Atmosphereతో సైన్ ఇన్ చేయండి.

journal.window.entities.linkedin.connected = LinkedIn లో కనెక్ట్ అయిన తేదీ: { $day }

journal.window.entities.linkedin.failed = దాన్ని మార్చలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.linkedin.heading = మీ LinkedIn దిగుమతి నుండి

journal.window.entities.linkedin.listed.both = { $day } నాటికి LinkedIn లో ఉన్నది: { $company } లో { $title }

journal.window.entities.linkedin.listed.one = { $day } నాటికి LinkedIn లో ఉన్నది: { $value }

journal.window.entities.linkedin.not.them = ఈ వ్యక్తి కాదు

journal.window.entities.linkedin.open = మీరు కనెక్ట్ అయిన రోజును తెరవండి

journal.window.entities.linkedin.removed = ఈ పేరుతో ఉన్న LinkedIn కనెక్షన్ వేరే వ్యక్తి అని మీరు చెప్పారు.

journal.window.entities.linkedin.undo = అన్‌డూ చేయండి

journal.window.entities.detail.aliases.more = { $more_quantity ->
    [one] మరో { $more }
   *[other] మరో { $more }
    }

journal.window.entities.detail.aliases.show.fewer = తక్కువ చూపండి

journal.window.entities.merge.suggestion.facets = { $facets } లో

journal.window.facets.activities.hide.failed = దీన్ని దాచడం సాధ్యం కాలేదు. ఇది ఇంకా కనిపిస్తోంది. మళ్ళీ ప్రయత్నించండి.

journal.window.facets.activities.title.show.all = పూర్తి శీర్షిక చూపండి

journal.window.facets.activities.title.show.less = తక్కువ చూపండి

journal.window.facets.activities.unhide.failed = దీన్ని మళ్ళీ చూపడం సాధ్యం కాలేదు. ఇది ఇంకా దాచబడి ఉంది. మళ్ళీ ప్రయత్నించండి.

journal.window.facets.curation.pair.more = మరిన్ని రికార్డింగ్‌లు, వివరాలు

journal.window.facets.experiences.empty.day.today = ఈ రోజు ముఖ్యమైన సంఘటనలు ఏవైనా ఉంటే, రోజు ముగిసిన తర్వాత కనిపిస్తాయి, లేదా మీరే ఒకదాన్ని స్టార్ట్ చేయవచ్చు.

journal.window.facets.experiences.empty.day.today.heading = ఈ రోజు అనుభవాలు ఇంకా ఏవీ లేవు

journal.window.map.disclosure.label.how.nights.are.counted = రాత్రులు ఎలా లెక్కిస్తారు

journal.window.map.place.recorded.range = { $first } నుండి { $last } వరకు

journal.window.map.place.recorded.range.today = { $first } నుండి ఈ రోజు వరకు

journal.window.map.visible.text.a.night.counts = { $from }, { $to } మధ్య ఒక ప్రదేశంలో కనీసం రెండు గంటలు గడిపితే అది ఒక రాత్రిగా లెక్కించబడుతుంది.

journal.window.map.visible.text.one.stop.one.row = మీ పరికరాలలో ఒకటి కంటే ఎక్కువ ఒకే స్టాప్ వద్ద ఉన్నప్పుడు, అది ఒకే వరుసగా కనిపిస్తుంది. అప్పుడు అక్కడ తీసిన కొలతలు దానితోనే లెక్కిస్తారు.

journal.window.entities.delete.erases.when = { $when ->
        [today] రీస్టోర్ చేయకపోతే ఈ రోజు తుడిచివేయబడుతుంది.
        [tomorrow] రీస్టోర్ చేయకపోతే రేపు తుడిచివేయబడుతుంది.
        *[date] రీస్టోర్ చేయకపోతే { $erase_day } నాడు తుడిచివేయబడుతుంది.
    }

journal.window.entities.delete.they.erase.when = { $when ->
        [today] మీరు వీటిని రీస్టోర్ చేయకపోతే ఈ రోజు తుడిచివేయబడతాయి.
        [tomorrow] మీరు వీటిని రీస్టోర్ చేయకపోతే రేపు తుడిచివేయబడతాయి.
       *[date] మీరు వీటిని రీస్టోర్ చేయకపోతే { $erase_day } నాడు తుడిచివేయబడతాయి.
    }

journal.window.entities.faces.self.chosen.alt = మీ ప్రొఫైల్ చిత్రం

journal.window.entities.faces.self.confirmed.lede = దీన్ని మీ ప్రొఫైల్ చిత్రంగా ఎంచుకున్నారు.

journal.window.entities.faces.self.dismissed.lede = మీ కోసం ప్రొఫైల్ చిత్రమేదీ ఎంచుకోలేదు. మీరు కాగల ఇతర ప్రొఫైల్ చిత్రాలు దొరికితే, అవి ఇక్కడ కనిపించవచ్చు.

journal.window.entities.faces.self.done.chosen = మీ ప్రొఫైల్ చిత్రం సేవ్ అయింది.

journal.window.entities.faces.self.done.dismissed = మీ కోసం ప్రొఫైల్ చిత్రమేదీ సేవ్ కాలేదు.

journal.window.entities.faces.self.done.rejected = సరే, అది మీరు కాదు.

journal.window.entities.faces.self.facet.hint = మీ ప్రొఫైల్ చిత్రాన్ని ఎంచుకోండి

journal.window.entities.faces.self.meeting.alt = { $day } నాటి సమావేశం నుండి, మీరు కాగల ప్రొఫైల్ చిత్రం

journal.window.entities.faces.self.not.them = నేను కాదు

journal.window.entities.faces.self.photo.alt = { $day } నాటి ఫోటో నుండి, మీరు కాగల ప్రొఫైల్ చిత్రం

journal.window.entities.faces.self.possible.lede = మీ సమావేశాలలోని ఈ ప్రొఫైల్ చిత్రాలు మీరు కావచ్చు. మీరు ఒకదాన్ని ఎంచుకునే వరకు ఏదీ వాడబడదు.

journal.window.entities.faces.self.possible.lede.photos = మీ సమావేశాలు లేదా ఫోటోలలోని ఈ ప్రొఫైల్ చిత్రాలు మీరు కావచ్చు. మీరు ఒకదాన్ని ఎంచుకునే వరకు ఏదీ వాడబడదు.

journal.window.entities.faces.self.possible.lede.photos.only = మీ ఫోటోలలోని ఈ ప్రొఫైల్ చిత్రాలు మీరు కావచ్చు. మీరు ఒకదాన్ని ఎంచుకునే వరకు ఏదీ వాడబడదు.

journal.window.entities.faces.self.possible.title = మీ ప్రొఫైల్ చిత్రాన్ని ఎంచుకోండి

journal.window.entities.faces.self.source.anchored = మీ పేరు పక్కన

journal.window.entities.faces.self.source.box = మీ వీడియో టైల్‌లో

journal.window.entities.faces.self.suggested.title = ఇది మీరా?

journal.window.facets.activities.place.device.then = { $device_name } అప్పుడు: { $place }

journal.window.facets.experiences.hide.activities.link = { $quantity ->
        [one] కార్యకలాపాన్ని చూడండి
       *[other] కార్యకలాపాలను చూడండి
    }

journal.window.facets.experiences.hide.activities.none = ఈ అనుభవం దాచి ఉంది.

journal.window.facets.experiences.hide.activities.shown = { $quantity ->
        [one] ఈ అనుభవం దాచి ఉంది. ఇందులోని 1 కార్యకలాపం ఇంకా సెర్చ్‌లోనూ, కనెక్ట్ అయిన ఏజెంట్‌లకూ కనిపిస్తోంది. దాన్నీ దాచవచ్చు.
       *[other] ఈ అనుభవం దాచి ఉంది. ఇందులోని { $count } కార్యకలాపాలు ఇంకా సెర్చ్‌లోనూ, కనెక్ట్ అయిన ఏజెంట్‌లకూ కనిపిస్తున్నాయి. వాటినీ దాచవచ్చు.
    }

journal.window.facets.experiences.people.row.counts.both = { $sent_quantity ->
        [one] మీరు { $sent } పంచుకున్నారు · { $got_quantity ->
        [one] వారి నుండి { $got }
       *[other] వారి నుండి { $got }
    }
       *[other] మీరు { $sent } పంచుకున్నారు · { $got_quantity ->
        [one] వారి నుండి { $got }
       *[other] వారి నుండి { $got }
    }
    }

journal.window.facets.experiences.people.row.counts.members = { $people_quantity ->
        [one] { $people } వ్యక్తి · { $sent_quantity ->
        [one] మీరు { $sent } పంచుకున్నారు
       *[other] మీరు { $sent } పంచుకున్నారు
    }
       *[other] { $people } వ్యక్తులు · { $sent_quantity ->
        [one] మీరు { $sent } పంచుకున్నారు
       *[other] మీరు { $sent } పంచుకున్నారు
    }
    }

journal.window.facets.experiences.story.none = ఇక్కడ కథ ఏదీ లేదు.

journal.window.facets.experiences.story.waiting = మీ జర్నల్ ఈ కథను ఇంకా రాయలేదు.

journal.window.map.month.choice.trip.dates = ప్రయాణంలో ({ $date })

journal.window.map.month.live.zoomed.in = జూమ్ ఇన్ అయింది

journal.window.map.month.live.zoomed.out = జూమ్ అవుట్ అయింది

journal.window.map.time.since.day = { $start } నుండి

journal.window.map.time.until.day = { $end } వరకు

journal.window.facets.curation.ambiguity.apply = సేవ్ చేయండి

journal.window.facets.curation.ambiguity.no = కాదు

journal.window.facets.curation.ambiguity.origins = అవి కనిపించిన చోట్లు

journal.window.facets.curation.ambiguity.origins.one = ఈ పేరు కనిపించిన చోట్లు

journal.window.facets.curation.ambiguity.same = "{ $ambiguous_name }", { $candidate_name } రెండూ ఒకటేనా?

journal.window.facets.curation.ambiguity.same.person = "{ $ambiguous_name }", { $candidate_name } ఇద్దరూ ఒకే వ్యక్తా?

journal.window.facets.curation.ambiguity.unticked = మీరు కొన్నింటిని టిక్ చేస్తే, మిగిలినవి తర్వాత కోసం ఇక్కడే ఉంటాయి.

journal.window.facets.curation.ambiguity.which.names = వీటిలో { $candidate_name } ఏవి?

journal.window.facets.curation.ambiguity.which.ticked = మీరు టిక్ చేసిన పేర్లకు వీటిలో ఏది సరిపోతుంది?

journal.window.facets.curation.ambiguity.yes = అవును

journal.window.facets.curation.review.lead = మీ జర్నల్ బలమైన సూచనలు ముందుగా వస్తాయి. మిగిలినవి వేచి ఉండవచ్చు, వాటికి మీరు ఎప్పటికీ జవాబివ్వకపోయినా ఏమీ పాడుకాదు.

journal.window.facets.activities.media.fit = విండోకు సరిపోయేలా చూపండి
journal.window.facets.curation.answered.choice = మీరు ఎంచుకున్నది: { $choice }
journal.window.facets.curation.answered.merged = "{ $name }" పేరుతో జత అయింది.
journal.window.map.count.photo = { $quantity ->
    [one] { $count } ఫోటో
   *[other] { $count } ఫోటోలు
}
journal.window.map.count.photo.over = { $quantity ->
    [one] { $duration } వ్యవధిలో { $count } ఫోటో
   *[other] { $duration } వ్యవధిలో { $count } ఫోటోలు
}

journal.window.entities.connections.you.entries = { $entries_quantity ->
        [one] 1 ఎంట్రీ · ఇటీవలి { $day }
        *[other] { $entries } ఎంట్రీలు · ఇటీవలి { $day }
    }

journal.window.facets.curation.ambiguity.waiting = { $waiting_quantity ->
        [one] ఈ పేర్లు దగ్గరగా సరిపోతున్నాయి. తర్వాత ఇంకో 1 వస్తుంది.
        *[other] ఈ పేర్లు దగ్గరగా సరిపోతున్నాయి. తర్వాత ఇంకో { $waiting } వస్తాయి.
    }

journal.window.facets.experiences.edit.save.changed = మీరు ఎడిట్ చేస్తున్నప్పుడు ఈ అనుభవం మారిపోయింది, కాబట్టి మీ మార్పులు సేవ్ కాలేదు. మీరు రాసినవి ఇంకా ఇక్కడే ఉన్నాయి. ఉంచుకోవాలనుకున్నది కాపీ చేసి, "రద్దు చేయండి" నొక్కి మళ్ళీ "ఎడిట్ చేయండి" ఎంచుకోండి.

journal.window.facets.experiences.review.headings = { $quantity ->
        [one] 1 కార్యకలాప శీర్షిక
        *[other] { $count } కార్యకలాప శీర్షికలు
    }

journal.window.facets.experiences.review.summary = సారాంశం

journal.window.facets.experiences.review.title = శీర్షిక

journal.window.facets.experiences.shared.state.review.sent = మీ జర్నల్ పాత వెర్షన్ ఇందులో కొంత భాగాన్ని ఇప్పటికే { $name } వద్దకు పంపి ఉండవచ్చు.

journal.window.facets.experiences.sheet.named.fix.photo = ఫోటో వివరణలో ఆ పేరు రాకూడదంటే, ఆ ఫోటోను మినహాయించండి.

journal.window.facets.experiences.sheet.photo.text = ప్రతి ఫోటో దాని పక్కన ఉన్న వివరణతో వెళ్తుంది. తర్వాత మీ జర్నల్ ఆ వివరణను మారిస్తే, మీరు మళ్ళీ ఇక్కడ సేవ్ చేసే వరకు ఆ ఫోటో వివరణ లేకుండానే వెళ్తుంది.

journal.window.facets.experiences.sheet.review.headings = మీరు సేవ్ చేసినప్పుడు కార్యకలాప శీర్షిక { $name } వద్దకు వెళ్తుంది. దాన్ని ముందుగా మార్చాలంటే, కార్యకలాప శీర్షికను ఎడిట్ చేయండి. దాన్ని పంపకుండా ఉంచాలంటే, ఆ కార్యకలాపాన్ని మినహాయించండి.

journal.window.facets.experiences.sheet.review.words = మీరు సేవ్ చేసినప్పుడు ఈ మాటలు { $name } వద్దకు వెళ్తాయి. వాటిని ముందుగా మార్చాలంటే, అనుభవాన్ని ఎడిట్ చేయండి.

journal.window.facets.experiences.where.photo = ఫోటో వివరణ

journal.window.entities.folder.filter = ఫిల్టర్: { $folder }

journal.window.entities.folder.filter.count = ఫిల్టర్: { $folder } ({ $count })

journal.window.facets.activities.journal.now = జర్నల్‌లో ఇప్పుడు ఉన్నది: { $text }

journal.window.facets.activities.left.words = మీరు టైప్ చేసినది

journal.window.facets.activities.linked.day = ఆ రోజును చూడండి

journal.window.facets.activities.linked.missing = ఆ రోజున ఈ కార్యకలాపం దొరకలేదు. అది మారి ఉండవచ్చు.

journal.window.facets.activities.linked.reason.facet = ఇది మీరు చూస్తున్న ఫాసెట్‌లో లేదు, { $facet } ఫాసెట్‌లో ఉంది

journal.window.facets.activities.linked.reason.muted = ఇది మీరు మ్యూట్ చేసిన { $facet } ఫాసెట్‌లో ఉంది

journal.window.facets.activities.look.empty = ఈ కార్యకలాపం గురించి ఇంతకంటే ఎక్కువ ఏమీ రాయలేదు.

journal.window.facets.curation.gone = దీనికి సమాధానం ఇచ్చారు లేదా ఇది ఇక సూచనలలో లేదు.

journal.window.facets.curation.gone.typed = మీరు ఇక్కడ టైప్ చేసినది: { $text }

journal.window.facets.curation.look.person = { $person_name } గురించి

journal.window.facets.experiences.error.share.changed.review = ఈ షేర్ మారింది. సమీక్షించడానికి షేర్ షీట్‌ను మళ్ళీ తెరవండి.

journal.window.facets.experiences.error.share.updated.page = మీ జర్నల్ అప్‌డేట్ అయింది. పేజీని మళ్ళీ లోడ్ చేసి, మీరు ఏమి పంచుకోవాలనుకుంటున్నారో ఎంచుకోండి.

journal.window.facets.experiences.shared.state.review.body.more = ఈ అనుభవంలో ఒక భాగం వేచి ఉంది: { $parts }. మీరు సమీక్షించే వరకు ఈ భాగం నుండి ఇంకేదీ { $name } వద్దకు వెళ్ళదు.

journal.window.facets.experiences.shared.state.review.deleted = ఈ అనుభవంలోని కొన్ని వివరాలు తొలగించిన దాని నుండి వచ్చి ఉండవచ్చు: { $parts }. తొలగించినది లేకుండా మీ జర్నల్ ఆ అనుభవాన్ని మళ్ళీ రాసే వరకు లేదా మీరు దీన్ని సమీక్షించే వరకు, { $name } పొందే దాని నుండి మీ జర్నల్ దాన్ని మినహాయిస్తుంది.

journal.window.facets.experiences.shared.state.review.deleted.unsent = ఈ అనుభవంలోని కొన్ని వివరాలు తొలగించిన దాని నుండి వచ్చి ఉండవచ్చు: { $parts }. మీ జర్నల్ మళ్ళీ పంపగలిగే వరకు, { $name } వద్ద ఉన్న కాపీలో అది ఇంకా ఉండవచ్చు.

journal.window.facets.experiences.sheet.changed.meanwhile = మీరు ఒకరిని లింక్ చేస్తున్నప్పుడు ఈ అనుభవం మారింది. కొత్తగా చేరినవి లేదా మార్చి రాసినవి ఏవైనా ఎంచుకోకుండా మొదలవుతాయి. శీర్షిక, సారాంశం ఎప్పుడూ వెళ్తాయి, కాబట్టి వాటిని మళ్ళీ చదవండి.

journal.window.facets.experiences.sheet.deleted.heading = తొలగించిన దాని నుండి వచ్చి ఉండవచ్చు

journal.window.facets.experiences.sheet.deleted.title = మీరు సేవ్ చేసినప్పుడు శీర్షిక ఎప్పుడూ { $name } వద్దకు వెళ్తుంది. ఈ శీర్షికను పంపకుండా ఆపాలంటే, ముందు అనుభవం శీర్షికను మార్చండి లేదా సేవ్ చేయకుండా మూసివేయండి.

journal.window.facets.experiences.sheet.deleted.why = ఈ అనుభవం రూపొందడానికి ఆధారమైన ఏదో ఒకటి తొలగించబడింది.

journal.window.facets.experiences.sheet.scope.deleted = శీర్షిక తొలగించిన దాని నుండి వచ్చి ఉండవచ్చు.

journal.window.entities.field.label.label = లేబుల్

journal.window.entities.folder.labels.common = ఉమ్మడి లేబుల్‌లు

journal.window.entities.folder.labels.show.all = మొత్తం { $count } చూపండి

journal.window.entities.folder.labels.show.fewer = తక్కువ చూపండి

journal.window.entities.response.label.too.long = లేబుల్‌ను { $maximum } లేదా అంతకంటే తక్కువ అక్షరాలలో ఉంచండి.

journal.window.entities.visible.text.label.hint = ఇది ఎవరో లేదా ఏమిటో చెప్పే ఒకటి రెండు పదాలు, ఉదాహరణకు స్నేహితులు, పిల్లి లేదా బ్యాంక్. ఇది ఖాళీగా ఉంటే, మీరు తీసివేసిన పదంతోనైనా మీ జర్నల్ దీన్ని నింపవచ్చు. మీరు టైప్ చేసినదాన్ని మీ జర్నల్ ఎప్పుడూ మార్చదు.

journal.window.map.place.reload = ఈ ప్రదేశాన్ని మళ్ళీ లోడ్ చేయండి

journal.window.map.place.saved.unavailable = సేవ్ అయింది. మీ జర్నల్ ఈ ప్రదేశాన్ని మళ్ళీ తెరవలేకపోయింది.

journal.window.map.response.places.unavailable = మీ ప్రదేశాల జాబితాను మీ జర్నల్ చదవలేకపోయింది, కాబట్టి మీరు ఏ ప్రదేశాలను దాచారో మ్యాప్ చెప్పలేకపోతోంది.

journal.window.entities.delete.rest.unanswered = మిగిలిన వాటి గురించి మీ జర్నల్ స్పందించలేదు, కాబట్టి వాటిలో కొన్ని ట్రాష్‌లో కూడా ఉండవచ్చు. సరిచూడటానికి మళ్ళీ లోడ్ చేయండి.

journal.window.entities.delete.rest.unanswered.erase = మిగిలిన వాటి గురించి మీ జర్నల్ స్పందించలేదు, కాబట్టి వాటిలో కొన్నింటిని తుడిచివేసి కూడా ఉండవచ్చు. సరిచూడటానికి మళ్ళీ లోడ్ చేయండి.

journal.window.entities.merge.preview.direction.same.name = "{ $target_name }" పేరు ఉన్న రెండు ఎంటిటీలు ఒకటి అవుతాయి

journal.window.entities.merge.preview.direction.same.name.linked = { $source_name }, { $target_name } ఒకటి అవుతాయి. రెండో దాని వివరాలు ఉంటాయి.

journal.window.entities.response.candidate.facet.candidate.restore.accepted = మీరు ఈ సూచనను ఇప్పటికే అంగీకరించారు, కాబట్టి దీన్ని రీస్టోర్ చేయడం సాధ్యం కాదు.

journal.window.entities.response.candidate.facet.candidate.restore.failed = ఈ సూచనను రీస్టోర్ చేయడం సాధ్యం కాలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.entities.response.detail.your.own.entity.is.a.person = ఇది మీరే. మీ సొంత ఎంటిటీ ఎప్పుడూ వ్యక్తి.

journal.window.entities.response.merge.refusal.name.missing = { $name } పేరు దొరకలేదు. మీరు { $other } గురించి చెబుతుంటే, { $id } id వాడండి.

journal.window.entities.response.merge.refusal.no.type = వీటిలో ఒకదానికి రకం లేదు, కాబట్టి అది వ్యక్తి కిందే వస్తుంది. ముందు దాని రకాన్ని సెట్ చేయండి.

journal.window.entities.response.name.shared = { $name } పేరుతో ఒకటి కంటే ఎక్కువ ఎంటిటీలు ఉన్నాయి. మీరు అనుకుంటున్న దాన్ని తెరవండి, లేదా దాని id వాడండి: { $ids }

journal.window.entities.trust.merge.action.same.name = ఒకటిగా జత చేయండి

journal.window.entities.trust.merge.confirm.same.name = "{ $target_name }" పేరు ఉన్న రెండు ఎంటిటీలను ఒకటిగా జత చేయాలా? దీన్ని అన్‌డూ చేయలేం. మీరు తెరిచి ఉంచిన దాని వివరాలు ఉంటాయి. వాటి ఇతర పేర్లు, ఈమెయిల్‌లు, నోట్‌లు, ఫాసెట్ లింక్‌లు, గొంతు నమూనాలు, ఫోటోలు కలిసిపోతాయి.

journal.window.entities.trust.merge.confirm.same.name.picked = "{ $target_name }" పేరు ఉన్న రెండు ఎంటిటీలను ఒకటిగా జత చేయాలా? దీన్ని అన్‌డూ చేయలేం. మీరు ఎంచుకున్న దాని వివరాలు ఉంటాయి. వాటి ఇతర పేర్లు, ఈమెయిల్‌లు, నోట్‌లు, ఫాసెట్ లింక్‌లు, గొంతు నమూనాలు, ఫోటోలు కలిసిపోతాయి.

journal.window.entities.trust.merge.preview.also.joins.same.name = వాటి నోట్‌లు, ఫాసెట్ లింక్‌లు, గొంతు నమూనాలు, ఫోటోలు కలిసిపోతాయి.

journal.window.entities.trust.merge.preview.photo.conflict.same.name = రెండింటికీ ఎంచుకున్న ప్రొఫైల్ చిత్రం ఉంది, కాబట్టి మీరు తెరిచి ఉంచిన దాని చిత్రమే ఉంటుంది.

journal.window.entities.trust.merge.preview.photo.conflict.same.name.picked = రెండింటికీ ఎంచుకున్న ప్రొఫైల్ చిత్రం ఉంది, కాబట్టి మీరు ఎంచుకున్న దాని చిత్రమే ఉంటుంది.

journal.window.entities.trust.merge.swap.same.name = బదులుగా దీని వివరాలను ఉంచండి

journal.window.entities.trust.merge.swap.same.name.picked = బదులుగా మీరు ఎంచుకున్న దాని వివరాలను ఉంచండి

journal.window.facets.activities.unnamed.voices = { $count_quantity ->
    [one] { $count } పేరు లేని గొంతు
   *[other] { $count } పేరు లేని గొంతులు
}

journal.window.map.search.unmatched = ఆ సెర్చ్ ఫలితాన్ని మ్యాప్‌లో ఒకే ప్రదేశానికి మీ జర్నల్ సరిపోల్చలేకపోయింది. ఇది మొత్తం రోజు.
