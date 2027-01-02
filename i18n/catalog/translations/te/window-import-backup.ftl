journal.window.backup.age.backup.failed.clock = బ్యాకప్ ప్రయత్నం విఫలమైంది · { $recorded_at }

journal.window.backup.age.backup.failed.day =
    { $quantity ->
        [one] బ్యాకప్ ప్రయత్నం { $count } రోజు క్రితం విఫలమైంది
       *[other] బ్యాకప్ ప్రయత్నం { $count } రోజుల క్రితం విఫలమైంది
    }

journal.window.backup.age.backup.failed.hour =
    { $quantity ->
        [one] బ్యాకప్ ప్రయత్నం { $count } గంట క్రితం విఫలమైంది
       *[other] బ్యాకప్ ప్రయత్నం { $count } గంటల క్రితం విఫలమైంది
    }

journal.window.backup.age.backup.failed.minute =
    { $quantity ->
        [one] బ్యాకప్ ప్రయత్నం { $count } నిమిషం క్రితం విఫలమైంది
       *[other] బ్యాకప్ ప్రయత్నం { $count } నిమిషాల క్రితం విఫలమైంది
    }

journal.window.backup.age.backup.failed.month =
    { $quantity ->
        [one] బ్యాకప్ ప్రయత్నం { $count } నెల క్రితం విఫలమైంది
       *[other] బ్యాకప్ ప్రయత్నం { $count } నెలల క్రితం విఫలమైంది
    }

journal.window.backup.age.backup.failed.second =
    { $quantity ->
        [one] బ్యాకప్ ప్రయత్నం { $count } సెకను క్రితం విఫలమైంది
       *[other] బ్యాకప్ ప్రయత్నం { $count } సెకన్ల క్రితం విఫలమైంది
    }

journal.window.backup.age.backup.failed.week =
    { $quantity ->
        [one] బ్యాకప్ ప్రయత్నం { $count } వారం క్రితం విఫలమైంది
       *[other] బ్యాకప్ ప్రయత్నం { $count } వారాల క్రితం విఫలమైంది
    }

journal.window.backup.age.elapsed.clock = { $recorded_at }

journal.window.backup.age.elapsed.day = { $quantity ->
    [one] { $count } రోజు క్రితం
   *[other] { $count } రోజుల క్రితం
}

journal.window.backup.age.elapsed.hour = { $quantity ->
    [one] { $count } గంట క్రితం
   *[other] { $count } గంటల క్రితం
}

journal.window.backup.age.elapsed.minute = { $quantity ->
    [one] { $count } నిమిషం క్రితం
   *[other] { $count } నిమిషాల క్రితం
}

journal.window.backup.age.elapsed.month = { $quantity ->
    [one] { $count } నెల క్రితం
   *[other] { $count } నెలల క్రితం
}

journal.window.backup.age.elapsed.second = { $quantity ->
    [one] { $count } సెకను క్రితం
   *[other] { $count } సెకన్ల క్రితం
}

journal.window.backup.age.elapsed.week = { $quantity ->
    [one] { $count } వారం క్రితం
   *[other] { $count } వారాల క్రితం
}

journal.window.backup.capacity.gb = { $amount } { $unit }

journal.window.backup.capacity.gib = { $amount } { $unit }

journal.window.backup.capacity.mb = { $amount } { $unit }

journal.window.backup.capacity.mib = { $amount } { $unit }

journal.window.backup.consent.destination.backup.only.days =
    { $days_quantity ->
        [one] మీ జర్నల్‌లో 1 రోజు ({ $backup_size }) ఆ బ్యాకప్‌లో మాత్రమే ఉంది.
       *[other] మీ జర్నల్‌లో { $days } రోజులు ({ $backup_size }) ఆ బ్యాకప్‌లో మాత్రమే ఉన్నాయి.
    }

journal.window.backup.consent.teardown.backup.only.days = { $days_quantity ->
        [one] { $days } రోజుకు చెందిన పాత అసలు ప్రతుల ({ $backup_size }) ఏకైక కాపీ మీ బ్యాకప్‌లోనే ఉంది, అందువల్ల మీ జర్నల్ బ్యాకప్‌ను ఇంకా తొలగించదు. ముందు వాటిని రీస్టోర్ చేసి, ఆ తర్వాత తిరిగి వచ్చి మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించండి.
       *[other] { $days } రోజులకు చెందిన పాత అసలు ప్రతుల ({ $backup_size }) ఏకైక కాపీ మీ బ్యాకప్‌లోనే ఉంది, అందువల్ల మీ జర్నల్ బ్యాకప్‌ను ఇంకా తొలగించదు. ముందు వాటిని రీస్టోర్ చేసి, ఆ తర్వాత తిరిగి వచ్చి మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించండి.
    }

journal.window.backup.consent.teardown.hosted.backup.only.days = { $days_quantity ->
        [one] { $days } రోజుకు చెందిన పాత అసలు ప్రతుల ({ $backup_size }) ఏకైక కాపీ మీ బ్యాకప్‌లోనే ఉంది, అందువల్ల మీ జర్నల్ బ్యాకప్‌ను ఇంకా తొలగించదు. ముందు వాటిని రీస్టోర్ చేసి, ఆ తర్వాత తిరిగి వచ్చి మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించండి. ఈ బ్యాకప్‌ను ఇక్కడ తొలగిస్తే సేవల పోర్టల్‌లో ఏదీ మారదు.
       *[other] { $days } రోజులకు చెందిన పాత అసలు ప్రతుల ({ $backup_size }) ఏకైక కాపీ మీ బ్యాకప్‌లోనే ఉంది, అందువల్ల మీ జర్నల్ బ్యాకప్‌ను ఇంకా తొలగించదు. ముందు వాటిని రీస్టోర్ చేసి, ఆ తర్వాత తిరిగి వచ్చి మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించండి. ఈ బ్యాకప్‌ను ఇక్కడ తొలగిస్తే సేవల పోర్టల్‌లో ఏదీ మారదు.
    }

journal.window.backup.copy.action.labels.backup.now = ఇప్పుడే బ్యాకప్ చేయండి

journal.window.backup.copy.action.labels.cancel = రద్దు చేయండి

journal.window.backup.copy.action.labels.change.destination = గమ్యం మార్చండి

journal.window.backup.copy.action.labels.check.cleanup = మళ్ళీ తనిఖీ చేయండి

journal.window.backup.copy.action.labels.cleanup.blocked = జర్నల్ పని ఆగిందో లేదో నిర్ధారించలేకపోయాం. బ్యాకప్ చర్యలు కొనసాగాలంటే ఆ పని ఆగాలి.

journal.window.backup.copy.action.labels.cleanup.checking = బ్యాకప్ అందుబాటులో ఉందో లేదో తనిఖీ చేస్తోంది…

journal.window.backup.copy.action.labels.cleanup.contended = ఒక క్షణంలో మళ్ళీ తనిఖీ చేయండి.

journal.window.backup.copy.action.labels.cleanup.waiting = బ్యాకప్ చర్యలు వేచి ఉన్నాయి

journal.window.backup.copy.action.labels.confirm.rotated.key = కొత్త కీని నిర్ధారించండి

journal.window.backup.copy.action.labels.enable = బ్యాకప్ ఆన్ చేయండి

journal.window.backup.copy.action.labels.finish.cleanup = బ్యాకప్ ఆపడం పూర్తి చేయండి

journal.window.backup.copy.action.labels.finish.task = పని ఆపడం పూర్తి చేయండి

journal.window.backup.copy.action.labels.finishing.cleanup = బ్యాకప్ ఆగుతోంది…

journal.window.backup.copy.action.labels.finishing.task = పని ఆగుతోంది…

journal.window.backup.copy.action.labels.pause = బ్యాకప్ పాజ్ చేయండి

journal.window.backup.copy.action.labels.resume = బ్యాకప్ కొనసాగించండి

journal.window.backup.copy.action.labels.rotate.key = రికవరీ కీని మార్చండి

journal.window.backup.copy.action.labels.save.destination = గమ్యం సేవ్ చేయండి

journal.window.backup.copy.action.labels.save.retention = ఈ సంఖ్యలను సేవ్ చేయండి

journal.window.backup.copy.action.labels.start = మొదలుపెట్టండి

journal.window.backup.copy.action.labels.teardown = బ్యాకప్‌ను ఆఫ్ చేసి తొలగించండి

journal.window.backup.copy.action.labels.try.again = మళ్ళీ ప్రయత్నించండి

journal.window.backup.copy.action.labels.understand = నాకు అర్థమైంది

journal.window.backup.copy.action.labels.view.key = రికవరీ కీ చూడండి

journal.window.backup.copy.brand.lock = మీ జర్నల్ ఎప్పుడూ ప్రైవేట్, మీదే.

journal.window.backup.copy.confirm.escape = కీని మళ్ళీ చూడండి

journal.window.backup.copy.confirm.prompt = ఇప్పుడే నమోదు చేసిన రికవరీ కీని ఇవ్వండి.

journal.window.backup.copy.destination.edit.checking = గమ్యాన్ని తనిఖీ చేస్తోంది…

journal.window.backup.copy.destination.edit.confirm.action = కొత్త గమ్యం ఉపయోగించండి

journal.window.backup.copy.destination.edit.confirm.days.unavailable = మీ జర్నల్‌లోని ఎన్ని రోజులు ఆ బ్యాకప్‌లో మాత్రమే ఉన్నాయో ఇప్పుడు తనిఖీ చేయలేం.

journal.window.backup.copy.destination.edit.confirm.lead = మీ ప్రస్తుత బ్యాకప్ అక్కడే ఉంటుంది. దానిలో ఏమీ మారదు. గమ్యం మార్చాక మీ జర్నల్ అక్కడ బ్యాకప్ చేయదు, అక్కడి నుంచి రీస్టోర్ చేయదు.

journal.window.backup.copy.destination.edit.confirm.title = కొత్త చోట బ్యాకప్ చేయాలా?

journal.window.backup.copy.destination.edit.keep.hint = ఇప్పుడు ఉపయోగిస్తున్న క్రెడెన్షియల్స్ ఉంచాలంటే రెండూ ఖాళీగా ఉంచండి.

journal.window.backup.copy.destination.edit.lead = రిపోజిటరీని, క్రెడెన్షియల్స్‌ను, లేదా రెండింటినీ మార్చండి. మీ రికవరీ కీ అలాగే ఉంటుంది.

journal.window.backup.copy.destination.edit.no.change = అది ఇప్పటికే మీ గమ్యం.

journal.window.backup.copy.destination.edit.partial.credentials = రెండూ ఇవ్వండి, లేదా ఇప్పుడు వాడే క్రెడెన్షియల్స్ ఉంచాలంటే రెండూ ఖాళీగా ఉంచండి.

journal.window.backup.copy.destination.edit.refusals.auth.failed = గమ్యం క్రెడెన్షియల్స్‌ను తిరస్కరించింది, కాబట్టి ఏమీ సేవ్ కాలేదు. వాటిని సరిచూసి మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.destination.edit.refusals.bucket.not.found = ఈ క్రెడెన్షియల్స్ ఆ పేరుతో బకెట్‌ను తెరవలేవు, కాబట్టి ఏమీ సేవ్ కాలేదు. రిపోజిటరీలో బకెట్ పేరు సరిచూడండి.

journal.window.backup.copy.destination.edit.refusals.destination.unchanged = అది ఇప్పటికే మీ గమ్యం.

journal.window.backup.copy.destination.edit.refusals.locked = అక్కడి బ్యాకప్ బిజీగా ఉంది, కాబట్టి ఏమీ సేవ్ కాలేదు. కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.destination.edit.refusals.repository.key.refused = మీ రికవరీ కీ తెరవలేని బ్యాకప్ అక్కడ ఇప్పటికే ఉంది, కాబట్టి ఏమీ సేవ్ కాలేదు. మరో గమ్యం ఎంచుకోండి.

journal.window.backup.copy.destination.edit.refusals.timeout = గమ్యం సమయానికి జవాబు ఇవ్వలేదు, కాబట్టి ఏమీ సేవ్ కాలేదు. రిపోజిటరీని, క్రెడెన్షియల్స్‌ను సరిచూసి మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.destination.edit.refusals.unreachable = గమ్యాన్ని తెరవలేకపోయింది, కాబట్టి ఏమీ సేవ్ కాలేదు. రిపోజిటరీని, క్రెడెన్షియల్స్‌ను సరిచూసి మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.destination.edit.saved.credentials = సేవ్ అయింది. కొత్త క్రెడెన్షియల్స్ మీ బ్యాకప్‌ను తెరుస్తాయి.

journal.window.backup.copy.destination.edit.saved.existing = సేవ్ అయింది. అక్కడ ఇప్పటికే ఉన్న బ్యాకప్ నిల్వను మీ జర్నల్ తెరవగలదు, కాబట్టి దాన్నే వాడుతుంది. సేవ్ చేయడం అందులో పూర్తి కాపీ ఉందో లేదో తనిఖీ చేయదు, కాబట్టి మీ వద్ద ఉన్న మరో కాపీని అలాగే ఉంచుకోండి.

journal.window.backup.copy.destination.edit.saved.new = సేవ్ అయింది. అక్కడ ఇంకా బ్యాకప్ లేదు, కాబట్టి మీ జర్నల్ కొత్తది సెటప్ చేసింది.

journal.window.backup.copy.destination.field.labels.access.key.id = యాక్సెస్ కీ ఐడీ

journal.window.backup.copy.destination.field.labels.b2.application.key = అప్లికేషన్ కీ

journal.window.backup.copy.destination.field.labels.b2.key.id = కీ ఐడీ

journal.window.backup.copy.destination.field.labels.backend = backend

journal.window.backup.copy.destination.field.labels.repository = రిపోజిటరీ

journal.window.backup.copy.destination.field.labels.secret.access.key = రహస్య యాక్సెస్ కీ

journal.window.backup.copy.destination.modes.byo.desc = మీ బకెట్, మీ క్రెడెన్షియల్స్. డిఫాల్ట్.

journal.window.backup.copy.destination.modes.byo.note = ఈ ప్రక్రియలో { $slot1 } ఎప్పుడూ భాగం కాదు.

journal.window.backup.copy.destination.modes.byo.title = మీ స్వంతం

journal.window.backup.copy.destination.modes.hosted.cta = బ్యాకప్ సెటప్ చేయండి →

journal.window.backup.copy.destination.modes.hosted.desc = మీ పరికరం బయట జరిగే భాగాన్ని { $slot1 } మీ కోసం నిర్వహిస్తుంది.

journal.window.backup.copy.destination.modes.hosted.note = { $slot1 } ఎప్పుడూ ఉంచేది, మీ పరికరం నుండి బయటకు వెళ్ళే ముందు అక్కడే ఎన్‌క్రిప్ట్ అయిన కాపీ మాత్రమే.

journal.window.backup.copy.destination.modes.hosted.title = { $slot1 } నడుపుతుంది

journal.window.backup.copy.destination.object.lock.summary = బకెట్ సెటప్ గమనికలు

journal.window.backup.copy.destination.object.lock.warning = బకెట్‌పై Compliance-mode Object Lock ఎనేబుల్ చేయకండి. అది బ్యాకప్ ప్రూన్‌కు, లాక్ క్లీనప్‌కు అడ్డు వస్తుంది. మార్చలేనిది కావాలంటే Governance mode వాడండి.

journal.window.backup.copy.destination.reason.labels.auth.failed = గమ్యం కీని లేదా క్రెడెన్షియల్స్‌ను తిరస్కరించింది. గమ్యం వివరాలను సరిచూసి మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.destination.reason.labels.bucket.not.found = ఈ క్రెడెన్షియల్స్ ఆ పేరుతో బకెట్‌ను తెరవలేవు. రిపోజిటరీ బకెట్ పేరును వాడుతోందో సరిచూడండి, మీ నిల్వ కీ పేరును కాదు. బకెట్ ఇంకా లేకపోతే, ముందు మీ నిల్వ ప్రొవైడర్ దగ్గర దాన్ని తయారు చేయండి.

journal.window.backup.copy.destination.reason.labels.locked = గమ్యం బిజీగా ఉంది. కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.destination.reason.labels.repo.exists = గమ్యానికి కనెక్ట్ చేయవచ్చు. అది ఇప్పటికే సెటప్ అయింది.

journal.window.backup.copy.destination.reason.labels.repo.missing = గమ్యానికి కనెక్ట్ చేయవచ్చు. దాన్ని సెటప్ చేయాలి.

journal.window.backup.copy.destination.reason.labels.timeout = గమ్యం స్పందించడానికి ఎక్కువ సేపు పట్టింది. కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.destination.reason.labels.unreachable = గమ్యానికి కనెక్ట్ కాలేకపోయింది. బ్యాకప్ స్థానం సరిచూసి మళ్లీ ప్రయత్నించండి.

journal.window.backup.copy.destination.repository.hint = మీ బకెట్‌కు restic రిపోజిటరీ, ఉదాహరణ { $slot1 }

journal.window.backup.copy.educate.stakes = రీస్టోర్ చేయడానికి మీ రికవరీ కీతో పాటు మీ నిల్వ వివరాలు లేదా సేవల పోర్టల్‌లో సైన్-ఇన్ అవసరం. కీ పోతే మీ బ్యాకప్‌ను ఎవరూ రీస్టోర్ చేయలేరు. { $slot1 } కూడా రీస్టోర్ చేయడం సాధ్యం కాదు.

journal.window.backup.copy.error.intro = ఆ పని పూర్తి కాలేదు. మళ్ళీ ప్రయత్నించండి, మళ్ళీ అలాగే జరిగితే సహాయం పొందండి.

journal.window.backup.copy.hosted.location.detail.summary = ఖచ్చితమైన నిల్వ స్థానం

journal.window.backup.copy.hosted.location.label = { $slot1 } నిర్వహించే నిల్వ

journal.window.backup.copy.hosted.manage.label = సేవల పోర్టల్‌లో మీ బ్యాకప్‌ను నిర్వహించండి →

journal.window.backup.copy.hosted.open.portal = సేవల పోర్టల్ తెరవండి

journal.window.backup.copy.hosted.setup.hint = ఇది { $slot1 } నిర్వహించే ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను సెటప్ చేస్తుంది. తెరుచుకునే సేవల పోర్టల్‌లో దాన్ని ఆన్ చేసి ఇక్కడికి తిరిగి రండి. మీ జర్నల్ మీ పరికరంలోనే ఉంటుంది. ఎన్‌క్రిప్ట్ చేసిన కాపీ మాత్రమే { $slot2 } నిర్వహించే నిల్వకు వెళ్తుంది. { $slot3 } ఆ కాపీని ఎప్పటికీ చదవలేరు.

journal.window.backup.copy.intro.bullets.item1 = కాపీ బయటకు వెళ్లకముందే మీ పరికరంలో ఎన్‌క్రిప్ట్ అవుతుంది

journal.window.backup.copy.intro.bullets.item2 = ఎప్పుడూ ఐచ్ఛికం

journal.window.backup.copy.intro.bullets.item3 = ఎప్పుడైనా తొలగించండి

journal.window.backup.copy.intro.optional = మీ జర్నల్ మీ పరికరంలో ఉంటుంది; బ్యాకప్ ఐచ్ఛికం.

journal.window.backup.copy.intro.steps = మీరు రికవరీ కీని సేవ్ చేసి, తర్వాత మీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఎక్కడ ఉంటుందో ఎంచుకుంటారు. రీస్టోర్‌కు ఆ కీ, ఇంకొకటి కావాలి: మీ నిల్వ వివరాలు, లేదా { $slot1 } మీ నిల్వను నడిపితే సేవల పోర్టల్‌కు సైన్ ఇన్.

journal.window.backup.copy.intro.subtitle = మీ జర్నల్ ఎన్‌క్రిప్ట్ చేసిన కాపీని సురక్షితమైన చోట పెట్టండి. దాన్ని మీరు మాత్రమే చదవగలరు.

journal.window.backup.copy.intro.title = ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్

journal.window.backup.copy.key.clipboard.caveat = కాపీ చేస్తే మీ రికవరీ కీ క్లిప్‌బోర్డ్‌లో ఉంటుంది. కీని సేవ్ చేశాక క్లిప్‌బోర్డ్‌ను ఖాళీ చేయండి.

journal.window.backup.copy.key.continue = కొనసాగించండి

journal.window.backup.copy.key.copy.failed = మీ రికవరీ కీ కాపీ కాలేదు. కొనసాగే ముందు దాన్ని ఫైల్‌లో సేవ్ చేయండి, లేదా రాసి పెట్టండి.

journal.window.backup.copy.key.copy.label = కాపీ చేయండి

journal.window.backup.copy.key.pm.caution = మీరు నమ్మే పాస్‌వర్డ్ మేనేజర్‌లో మాత్రమే మీ రికవరీ కీని ఉంచండి. { $slot1 } ఒకదాన్ని ప్రత్యేకంగా సిఫార్సు చేయదు.

journal.window.backup.copy.key.save.failed = మీ రికవరీ కీ సేవ్ కాలేదు. కొనసాగే ముందు దాన్ని కాపీ చేయండి, లేదా రాసి పెట్టండి.

journal.window.backup.copy.key.save.key = రికవరీ కీ సేవ్ చేయండి

journal.window.backup.copy.key.theft.honesty = మీ రికవరీ కీ ఉన్న ఎవరైనా మీ బ్యాకప్‌లోని అంతా చదవగలరు. దాన్ని మాస్టర్ పాస్‌వర్డ్ లాగా ఉంచండి.

journal.window.backup.copy.management.destructive.action = బ్యాకప్‌ను ఆఫ్ చేసి తొలగించండి

journal.window.backup.copy.management.destructive.caption = ఇది మీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను తొలగిస్తుంది. ఇక కొత్త బ్యాకప్‌లు తయారు కావు. మీ జర్నల్‌లో ఏమీ మారదు.

journal.window.backup.copy.management.pause.caption = మీరు కొనసాగించే వరకు బ్యాకప్‌లు, నమూనా తనిఖీలు, క్లీనప్, మీడియా బయటికి తరలింపు ఆగుతాయి. మీ బ్యాకప్, కీలు, చరిత్ర అలాగే ఉంటాయి.

journal.window.backup.copy.management.pause.title = బ్యాకప్ పాజ్ చేయండి

journal.window.backup.copy.management.paused.body = మీరు కొనసాగించే వరకు బ్యాకప్‌లు నడవవు. మీ బ్యాకప్ అలాగే ఉంటుంది.

journal.window.backup.copy.management.paused.hosted.note = పాజ్ చేయడం సేవల పోర్టల్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను ఆఫ్ చేయదు.

journal.window.backup.copy.management.paused.title = బ్యాకప్ పాజ్ అయి ఉంది

journal.window.backup.copy.management.retention.hint = ప్రతి గంట, రోజు, వారం, నెల నుండి తాజా కాపీని ఈ సంఖ్యల వరకు మీ జర్నల్ ఉంచుతుంది. మిగిలిన వాటిని క్లీనప్ తీసివేయగలదు.

journal.window.backup.copy.management.retention.labels.daily = రోజువారీ

journal.window.backup.copy.management.retention.labels.hourly = గంటకు

journal.window.backup.copy.management.retention.labels.monthly = నెలకు

journal.window.backup.copy.management.retention.labels.weekly = వారానికి

journal.window.backup.copy.management.rotate.confirm.action = కీని భర్తీ చేయండి

journal.window.backup.copy.management.rotate.confirm.body = వెళ్ళే ముందు తర్వాతి స్క్రీన్‌లో కొత్త కీని సేవ్ చేసి నిర్ధారించండి. పాత కీని భర్తీ చేసిన తర్వాత, తర్వాతి బ్యాకప్ పూర్తయ్యే వరకు ఆ రెండు కీలలో ఏదీ కొత్త కంప్యూటర్‌లో మీ జర్నల్‌ను రీస్టోర్ చేయడం సాధ్యం కాదు. బ్యాకప్ పాజ్ అయి ఉంటే, బ్యాకప్ చేయడానికి దాన్ని కొనసాగించండి.

journal.window.backup.copy.management.rotate.confirm.cancel = ప్రస్తుత కీని ఉంచండి

journal.window.backup.copy.management.rotate.confirm.title = మీ రికవరీ కీని భర్తీ చేయాలా?

journal.window.backup.copy.management.rotate.key.caption = మీ కీని భర్తీ చేసిన తర్వాత, పాత కీతో ఇక మీ బ్యాకప్ రీస్టోర్ కాదు. ఇక్కడ కొత్త కీ చేయడానికి పాతది అవసరం లేదు. మీ బ్యాకప్ చెక్కుచెదరకుండా ఉంటుంది; తర్వాతి బ్యాకప్ కొత్త వాటిని మాత్రమే చేర్చుతుంది. మునుపటి నిల్వలో బ్యాకప్ వదిలేసి ఉంటే, అప్పటి కీని ఉంచుకోండి.

journal.window.backup.copy.management.rotate.key.summary = మీ రికవరీ కీని మార్చండి

journal.window.backup.copy.management.status.labels.backup.attempt.unknown = ఇటీవలి బ్యాకప్ ప్రయత్నం తెలియదు.

journal.window.backup.copy.management.status.labels.backup.history.note = ఇది గత ఫలితం. ఇప్పటి బ్యాకప్ గమ్యంలో ఏమి ఉంచబడి ఉందో, అది ధృవీకరించబడిందో లేదో ఇది నిర్ధారించదు.

journal.window.backup.copy.management.status.labels.backup.history.unknown = చివరి విజయవంతమైన బ్యాకప్ తెలియదు.

journal.window.backup.copy.management.status.labels.destination = మీ బ్యాకప్ ఎక్కడ ఉంది

journal.window.backup.copy.management.status.labels.disabled = ఆఫ్

journal.window.backup.copy.management.status.labels.enabled = ఆన్

journal.window.backup.copy.management.status.labels.last.backup = ఇటీవలి బ్యాకప్ ప్రయత్నం

journal.window.backup.copy.management.status.labels.last.prune = చివరి క్లీనప్

journal.window.backup.copy.management.status.labels.last.successful.backup = చివరి విజయవంతమైన బ్యాకప్

journal.window.backup.copy.management.status.labels.last.verification = చివరి నమూనా తనిఖీ

journal.window.backup.copy.management.status.labels.not.available = ఇంకా అందుబాటులో లేదు

journal.window.backup.copy.management.status.labels.not.yet = ఇంకా కాదు

journal.window.backup.copy.management.status.labels.retention = ఎన్ని కాపీలు ఉంచాలి

journal.window.backup.copy.management.status.labels.setup = మీ రికవరీ కీ సెటప్ చేయండి

journal.window.backup.copy.management.teardown.cancel.action = బ్యాకప్‌ను ఉంచండి

journal.window.backup.copy.management.teardown.confirm.action = బ్యాకప్‌ను తొలగించండి

journal.window.backup.copy.management.teardown.confirm.prompt = నిర్ధారించడానికి delete అని టైప్ చేయండి

journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead = పాత అసలు ప్రతులు ఈ బ్యాకప్‌లో మాత్రమే ఉన్నాయేమో మీ జర్నల్ తనిఖీ చేయలేకపోయింది. ఏదైనా తొలగించే ముందు మళ్ళీ తనిఖీ చేస్తుంది; అక్కడ మాత్రమే ఉండే అవకాశం ఉన్నవి దొరికినా లేదా అప్పటికీ తనిఖీ చేయలేకపోయినా ఆగుతుంది. లేకపోతే ఇది మీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను శాశ్వతంగా తొలగిస్తుంది, కొత్త బ్యాకప్‌లు ఆగుతాయి. మీ జర్నల్ అలాగే ఉంటుంది. ఈ బ్యాకప్‌ను ఇక్కడ తొలగిస్తే సేవల పోర్టల్‌లో ఏదీ మారదు.

journal.window.backup.copy.management.teardown.gate.hosted.zero.lead = ఇది మీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను శాశ్వతంగా తొలగిస్తుంది. కొత్త బ్యాకప్‌లు ఆగుతాయి. మీ జర్నల్ అలాగే ఉంటుంది. ఈ బ్యాకప్‌ను ఇక్కడ తొలగిస్తే సేవల పోర్టల్‌లో ఏదీ మారదు.

journal.window.backup.copy.management.teardown.gate.unavailable.lead = పాత అసలు ప్రతులు ఈ బ్యాకప్‌లో మాత్రమే ఉన్నాయేమో మీ జర్నల్ తనిఖీ చేయలేకపోయింది. తొలగించే ముందు మళ్ళీ తనిఖీ చేస్తుంది; అక్కడ మాత్రమే ఉండే అవకాశం ఉన్నవి దొరికినా లేదా అప్పటికీ తనిఖీ చేయలేకపోయినా ఆగుతుంది. లేకపోతే ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను తొలగిస్తుంది, కొత్త బ్యాకప్‌లు ఆగుతాయి. అయితే మీరు అక్కడ తీసివేసే వరకు పాత వెర్షన్‌లు లేదా లాక్ చేసిన కాపీలు మీ నిల్వ ప్రొవైడర్ వద్ద ఉండవచ్చు. మీ జర్నల్ అలాగే ఉంటుంది.

journal.window.backup.copy.management.teardown.gate.zero.lead = ఇది మీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను తొలగిస్తుంది. ఇక కొత్త బ్యాకప్‌లు తయారు కావు. పాత వెర్షన్‌లు లేదా లాక్ చేసిన కాపీలు మీరు అక్కడ తొలగించే వరకు మీ స్టోరేజ్ ప్రొవైడర్ వద్ద ఉండవచ్చు. మీ జర్నల్‌లో ఏమీ మారదు.

journal.window.backup.copy.management.teardown.hosted.done = బ్యాకప్ ఆఫ్ అయింది, తొలగించబడింది. సేవల పోర్టల్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను నిర్వహించండి.

journal.window.backup.copy.management.teardown.restore.first.action = ముందుగా పాత అసలు ప్రతులను రీస్టోర్ చేయండి

journal.window.backup.copy.offload.action.error = మీడియా బయటికి తరలింపు దాన్ని పూర్తి చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి, మళ్ళీ అలాగే జరిగితే సహాయం పొందండి.

journal.window.backup.copy.offload.actions.check.preparation = సిద్ధతను తనిఖీ చేయండి

journal.window.backup.copy.offload.actions.disable = మీడియా బయటికి తరలించడం ఆఫ్ చేయండి

journal.window.backup.copy.offload.actions.enable = మీడియా బయటికి తరలించడం ఆన్ చేయండి

journal.window.backup.copy.offload.actions.prepare = కాపీలు సిద్ధం చేయండి

journal.window.backup.copy.offload.actions.restore.day = ఈ రోజు రీస్టోర్ చేయండి

journal.window.backup.copy.offload.actions.review.originals = అసలు ప్రతులను సమీక్షించండి

journal.window.backup.copy.offload.actions.save = పరిమితులు సేవ్ చేయండి

journal.window.backup.copy.offload.backup.only.label = బ్యాకప్‌లో మాత్రమే ఉంచబడింది

journal.window.backup.copy.offload.disable.note = తీసివేయడానికి పాత అసలు ప్రతుల జాబితా ఇక కనిపించదు. ఇప్పటికే బ్యాకప్‌లో ఉన్న పాత అసలు ప్రతులు ఉన్నచోటే ఉంటాయి.

journal.window.backup.copy.offload.enable.hint = బ్యాకప్ నమూనా తనిఖీ విజయవంతమయ్యాక, పాత మీడియాలో ఎంత మీ జర్నల్ కంప్యూటర్ నుండి వెళ్ళవచ్చో ఎంచుకోండి.

journal.window.backup.copy.offload.help.budget.gb = బ్యాకప్ అయిన పాత అసలు ప్రతులను తీసివేయడానికి జాబితాలో చేర్చే ముందు, మీ జర్నల్ కంప్యూటర్‌లో అసలు మీడియా (ఆడియో, వీడియో, స్క్రీన్ ఫ్రేమ్‌లు) కోసం ఉండే గరిష్ఠ చోటు.

journal.window.backup.copy.offload.help.floor.gb = మీ జర్నల్ డ్రైవ్‌లో ఉంచాల్సిన కనిష్ఠ ఖాళీ చోటు.

journal.window.backup.copy.offload.invalid.limits = ప్రతి పరిమితికి సున్నా కంటే పెద్ద సంఖ్య ఇవ్వండి, తర్వాత మళ్ళీ సేవ్ చేయండి.

journal.window.backup.copy.offload.labels.budget.gb = అసలు మీడియా బడ్జెట్

journal.window.backup.copy.offload.labels.budget.short = బడ్జెట్

journal.window.backup.copy.offload.labels.days = బయటికి తరలించిన రోజులు

journal.window.backup.copy.offload.labels.device.free = ఖాళీ చోటు

journal.window.backup.copy.offload.labels.device.total = మొత్తం చోటు

journal.window.backup.copy.offload.labels.floor.gb = కనిష్ఠ ఖాళీ చోటు

journal.window.backup.copy.offload.labels.floor.short = కనిష్ఠం

journal.window.backup.copy.offload.labels.known = ఇప్పటివరకు లెక్క

journal.window.backup.copy.offload.labels.last.completed = చివరగా పూర్తయింది

journal.window.backup.copy.offload.labels.last.offload = చివరి బయటికి తరలింపు

journal.window.backup.copy.offload.labels.last.restore = చివరి రీస్టోర్

journal.window.backup.copy.offload.labels.last.verify = చివరి నమూనా తనిఖీ

journal.window.backup.copy.offload.labels.raw.media = మీ జర్నల్ ఉన్న కంప్యూటర్‌లోని అసలు మీడియా

journal.window.backup.copy.offload.labels.under.one.mb = 1 { $slot1 } కంటే తక్కువ

journal.window.backup.copy.offload.labels.under.one.mib = 1 { $slot1 } కంటే తక్కువ

journal.window.backup.copy.offload.messages.degraded = మీ బ్యాకప్‌లో ఏముందో చెప్పే నమోదులో కొంత చదవలేకపోయింది. ఈ రోజుల్లో చూపించిన దాని కంటే ఎక్కువ ఉండవచ్చు.

journal.window.backup.copy.offload.messages.empty.days = ఇంకా బయటికి తరలించిన మీడియా లేదు.

journal.window.backup.copy.offload.messages.incomplete = కొన్ని మీడియా మొత్తాలు అందుబాటులో లేవు.

journal.window.backup.copy.offload.messages.saved = సేవ్ అయింది

journal.window.backup.copy.offload.not.ready = మీడియా బయటికి తరలింపు వాడే ముందు ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆన్ చేసి, మీ రికవరీ కీని నిర్ధారించండి.

journal.window.backup.copy.offload.paused.enable.note = మీడియా బయటికి తరలించడం ఆన్ చేయడానికి బ్యాకప్ కొనసాగించండి.

journal.window.backup.copy.offload.paused.note = మీడియా బయటికి తరలింపు బ్యాకప్‌తో పాటు పాజ్ అయి ఉంది. మీరు కొనసాగించే వరకు మీ జర్నల్ కంప్యూటర్ నుండి మీడియా వెళ్ళదు.

journal.window.backup.copy.offload.preparation.checking = సిద్ధతను తనిఖీ చేస్తోంది…

journal.window.backup.copy.offload.preparation.failed = సిద్ధతకు శ్రద్ధ కావాలి. ఇటీవలి బయటికి తరలింపు ఫలితం చూడండి.

journal.window.backup.copy.offload.preparation.finished = ఇటీవలి బయటికి తరలింపు ఫలితం, ప్రతిపాదించిన అసలు ప్రతులను చూడండి.

journal.window.backup.copy.offload.preparation.pending = తుది ఫలితం అందుబాటులో లేదు. మళ్ళీ తనిఖీ చేయండి.

journal.window.backup.copy.offload.preparation.unavailable = సిద్ధం చేయడం ఇప్పుడు నిర్ధారించలేం. మరొకటి స్టార్ట్ చేసే ముందు మళ్ళీ తనిఖీ చేయండి.

journal.window.backup.copy.offload.prepare.hint = సమీక్ష కోసం ఎన్‌క్రిప్ట్ చేసిన కాపీలు సిద్ధం చేయండి. అసలు ప్రతుల వ్యూలో ఏ అసలు ప్రతులు తీసివేయాలో ఎంచుకోండి.

journal.window.backup.copy.offload.reason.unavailable = కారణం ఇక్కడ అందుబాటులో లేదు.

journal.window.backup.copy.offload.restore.reason.labels.archive.unbound = కొన్ని ఫైల్‌లు ఏ బ్యాకప్‌లో ఉన్నాయో మీ జర్నల్ గుర్తించలేకపోతోంది, అందుకే అవి రీస్టోర్ కాలేదు.

journal.window.backup.copy.offload.restore.reason.labels.auth.failed = మీ జర్నల్ వాడే కీ మీ బ్యాకప్‌ను తెరవలేకపోయింది.

journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready = మీ బ్యాకప్ సెటప్ కాలేదు, కాబట్టి దాని నుండి ఏమీ రీస్టోర్ చేయలేం.

journal.window.backup.copy.offload.restore.reason.labels.failed = మీడియా రీస్టోర్ పూర్తి కాకముందే ఆగిపోయింది.

journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space = మీడియా రీస్టోర్ చేయడానికి ముందు మీ జర్నల్ కంప్యూటర్‌లో ఇంకా ఖాళీ చోటు కావాలి.

journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded = మీ బ్యాకప్‌లో ఏముందో చెప్పే నమోదులో కొంత చదవలేకపోయింది, కాబట్టి ఏం రీస్టోర్ చేయాలో మీ జర్నల్ గుర్తించలేకపోతోంది.

journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed = మీ జర్నల్ ముందటి వెర్షన్ బయటికి తరలించిన మీడియా బ్యాకప్ కాపీని చదవలేకపోయింది, కాబట్టి అది రీస్టోర్ కాలేదు.

journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held = మీ జర్నల్ ముందటి వెర్షన్ బయటికి తరలించిన మీడియాను మీ బ్యాకప్‌తో పోల్చి తనిఖీ చేయలేకపోయింది, కాబట్టి అది రీస్టోర్ కాలేదు.

journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed = మీ జర్నల్ ముందటి వెర్షన్ బయటికి తరలించిన మీడియా బ్యాకప్ కాపీ దాని నమోదుతో సరిపోలలేదు, కాబట్టి అది రీస్టోర్ కాలేదు.

journal.window.backup.copy.offload.restore.reason.labels.locked = మీ జర్నల్ లేదా మీ బ్యాకప్ బిజీగా ఉంది, అందుకే మీడియా రీస్టోర్ ఆగిపోయింది. కొన్ని నిమిషాల్లో మళ్ళీ ప్రయత్నించండి, మళ్ళీ అలాగే జరిగితే సహాయం పొందండి.

journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore = మీడియా రీస్టోర్ పూర్తయింది, కానీ ఒక ఫైల్ ఇంకా లేదు.

journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore = ఆ రోజుకు రీస్టోర్ చేయడానికి ఏమీ లేదు.

journal.window.backup.copy.offload.restore.reason.labels.repo.missing = గమ్యంలో మీ జర్నల్ మీ బ్యాకప్‌ను కనుగొనలేకపోయింది.

journal.window.backup.copy.offload.restore.reason.labels.restore.conflict = ఈ మీడియాలో కొంత చెందే చోట మరో ఫైల్ ఇప్పటికే ఉంది, కాబట్టి అక్కడున్న ఫైల్ ఉంచబడింది, బ్యాకప్ కాపీ రీస్టోర్ కాలేదు.

journal.window.backup.copy.offload.restore.reason.labels.restore.held = మీ జర్నల్ మీడియా రీస్టోర్‌ను కొనసాగించలేకపోయింది.

journal.window.backup.copy.offload.restore.reason.labels.restore.not.published = ఈసారి కొంత మీడియాను మీ జర్నల్‌లో తిరిగి పెట్టలేకపోయింది, దాని చోట ఏమీ పెట్టలేదు, కాబట్టి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.offload.restore.reason.labels.segment.missing = కొన్ని ఫైల్‌లు ఏ రికార్డింగ్‌కు చెందినవో ఆ రికార్డింగ్ ఇక మీ జర్నల్‌లో లేదు, అందుకే అవి రీస్టోర్ కాలేదు.

journal.window.backup.copy.offload.restore.reason.labels.timeout = మీ బ్యాకప్ స్పందించడానికి ఎక్కువ సమయం తీసుకుంది, అందుకే మీడియా రీస్టోర్ ఆగిపోయింది.

journal.window.backup.copy.offload.restore.reason.labels.verification.failed = రీస్టోర్ అయిన మీడియా బ్యాకప్ చెక్‌సమ్‌తో సరిపోలలేదు.

journal.window.backup.copy.offload.restore.report.dispositions.already.present = మీ జర్నల్‌లో ఇప్పటికే ఉంది

journal.window.backup.copy.offload.restore.report.dispositions.conflict = ఉన్న ఫైల్ ఉంచబడింది

journal.window.backup.copy.offload.restore.report.dispositions.published = రీస్టోర్ అయింది

journal.window.backup.copy.offload.restore.report.dispositions.unattempted = ప్రయత్నించలేదు

journal.window.backup.copy.offload.restore.report.dispositions.unverified = ఫలితం నిర్ధారణ కాలేదు

journal.window.backup.copy.offload.restore.report.files = ఫైల్ ఫలితాలు

journal.window.backup.copy.offload.restore.report.held = ఇంకా శ్రద్ధ కావాలి

journal.window.backup.copy.offload.result.labels.error = విఫలమైంది

journal.window.backup.copy.offload.result.labels.ok = పూర్తయింది

journal.window.backup.copy.offload.result.labels.partial = పాక్షికంగా పూర్తయింది

journal.window.backup.copy.offload.result.labels.skipped = నడవలేదు

journal.window.backup.copy.offload.result.labels.stalled = పూర్తి చేయలేకపోయింది

journal.window.backup.copy.offload.result.labels.unknown = ఫలితం అందుబాటులో లేదు

journal.window.backup.copy.offload.stakes = ఇది తర్వాత, మీ పాత రోజుల ఏకైక కాపీ మీ బ్యాకప్‌లో ఉంటుంది. రికవరీ కీ పోతే వాటిని ఎవరూ రీస్టోర్ చేయలేరు. { $slot1 } కూడా కాదు.

journal.window.backup.copy.offload.stakes.v2 = మీడియా బయటికి తరలింపు ఆపై అసలు ప్రతుల వీక్షణలో పాత అసలు ప్రతులను జాబితా చేస్తుంది. మీరు అక్కడ ఆమోదించే వరకు మీ జర్నల్ కంప్యూటర్ నుండి ఏదీ తీసివేయబడదు. ఆ తర్వాత ఏకైక కాపీ మీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌లోనే ఉంటుంది, దాన్ని మీ రికవరీ కీతో మాత్రమే తెరవగలరు.

journal.window.backup.copy.offload.stall.reason.labels.archive.failed = మీడియా బయటికి తరలింపు పాత అసలు ప్రతులను మీ బ్యాకప్‌కు చేర్చలేకపోయింది.

journal.window.backup.copy.offload.stall.reason.labels.backup.failing = మీడియాను బయటికి తరలించాలంటే ఇటీవలి ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ విజయవంతమై ఉండాలి.

journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready = మీడియా బయటికి తరలింపు నడిచే ముందు ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ సెటప్ పూర్తి కావాలి.

journal.window.backup.copy.offload.stall.reason.labels.confirm.failed = మీ బ్యాకప్‌లో ఏముందో మీడియా బయటికి తరలింపు నిర్ధారించలేకపోయింది.

journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed = మీడియా బయటికి తరలింపు మీ బ్యాకప్‌ను చదవలేకపోయింది.

journal.window.backup.copy.offload.stall.reason.labels.locked = మీడియా బయటికి తరలింపు, బ్యాకప్ నిర్వహణ పూర్తి కావడానికి వేచి ఉంది.

journal.window.backup.copy.offload.stall.reason.labels.unexpected.error = అనుకోని కారణంతో మీడియా బయటికి తరలింపు ఆగిపోయింది.

journal.window.backup.copy.offload.stall.reason.labels.verification.failed = చివరి బ్యాకప్ నమూనా తనిఖీ విఫలమైంది. మరొకటి విజయవంతమయ్యే వరకు మీడియా బయటికి తరలింపు ఆగి ఉంటుంది.

journal.window.backup.copy.offload.stall.reason.labels.verification.missing = మీడియా బయటికి తరలింపు మొదలవ్వడానికి ముందు బ్యాకప్ నమూనా తనిఖీ విజయవంతం కావాలి.

journal.window.backup.copy.offload.stall.reason.labels.verification.overdue = బ్యాకప్ నమూనా తనిఖీ గడువు దాటింది. మీడియా బయటికి తరలింపు కొత్త దాని కోసం వేచి ఉంటుంది.

journal.window.backup.copy.offload.stalled.lead = బయటికి తరలింపు పూర్తి కాలేదు.

journal.window.backup.copy.offload.title = మీడియా బయటికి తరలింపు

journal.window.backup.copy.offload.unavailable.lead = ఇప్పుడు బయటికి తరలింపు స్థితి చదవలేం.

journal.window.backup.copy.offload.unsupported = ఈ జర్నల్‌కు మీడియా బయటికి తరలింపు అందుబాటులో లేదు.

journal.window.backup.copy.offload.verification.integrity.failed = బ్యాకప్ కాపీ సమగ్రత తనిఖీలో విఫలమైంది. అది పాడై ఉండవచ్చు.

journal.window.backup.copy.operation.reason.labels.auth.failed = ఆ రికవరీ కీతో బ్యాకప్‌ను తెరవలేదు. ముందు కీని సరిచూడండి, తర్వాత గమ్యం వివరాలు.

journal.window.backup.copy.operation.reason.labels.backup.busy = మరో బ్యాకప్ పని ఇప్పటికే నడుస్తోంది. కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.backup.not.confirmed = బ్యాకప్ ఆన్ చేయడానికి ముందు మీ రికవరీ కీని నిర్ధారించండి.

journal.window.backup.copy.operation.reason.labels.backup.only.held = మీ కొంత మీడియా ఏకైక కాపీ మీ బ్యాకప్‌లో ఉంది, కాబట్టి బ్యాకప్‌లో మార్పులు ఏమీ చేయలేదు. ముందు అంతా రీస్టోర్ చేసి, తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.backup.only.unplaced = మీ జర్నల్‌లోని ఏ రికార్డింగ్‌తోనూ సరిపోల్చలేని కొంత పాత మీడియా ఏకైక కాపీ మీ బ్యాకప్‌లో ఉంది, కాబట్టి దాన్ని రీస్టోర్ చేయలేం, బ్యాకప్‌లో ఎలాంటి మార్పులూ చేయలేదు. మీ జర్నల్‌ను తరలించి లేదా కాపీ చేసి ఉంటే, దాని లేని రోజులను తిరిగి తెచ్చి మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.backup.operation.failed = ఆ పని పూర్తి కాలేదు. మళ్ళీ ప్రయత్నించండి, మళ్ళీ అలాగే జరిగితే సహాయం పొందండి.

journal.window.backup.copy.operation.reason.labels.backup.paused = బ్యాకప్ పాజ్ అయి ఉంది. దాన్ని కొనసాగించి, మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.backup.unavailable = బ్యాకప్ సేవకు కనెక్ట్ కాలేకపోయింది. దాన్ని ప్రారంభించి, మళ్లీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.body.rebuild.failed = మీ జర్నల్ రీస్టోర్ అయింది. కానీ దాని నుంచి మీ శరీర డేటా చరిత్రను తిరిగి తయారు చేయలేకపోయింది. రీస్టోర్ పూర్తికాలేదు.

journal.window.backup.copy.operation.reason.labels.broker.error = ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ వాడగలిగే సెట్టింగ్‌లు ఇవ్వలేదు. కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.broker.unreachable = ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌కు కనెక్ట్ కాలేకపోయింది. కనెక్షన్ సరిచూసి, మళ్లీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.cleanup.pending = బ్యాకప్ పని ఆగిందని నిర్ధారించలేకపోయింది. మిగతా బ్యాకప్ చర్యలు వేచి ఉన్నాయి.

journal.window.backup.copy.operation.reason.labels.destination.unsupported = మీ బ్యాకప్ సెట్టింగ్‌లు అసంపూర్తిగా ఉన్నాయి, కాబట్టి మీ జర్నల్ దాంతో కనెక్ట్ కాలేదు, బ్యాకప్‌లో ఎలాంటి మార్పులూ చేయలేదు. దీని కోసం సహాయం పొందండి.

journal.window.backup.copy.operation.reason.labels.expired = ఆమోదం ఎక్కువ సేపు పట్టింది. మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.failed = ఆ పని పూర్తి కాలేదు. మళ్ళీ ప్రయత్నించండి, మళ్ళీ అలాగే జరిగితే సహాయం పొందండి.

journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive = సేవల పోర్టల్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆన్ చేసి, మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.incomplete = బ్యాకప్ చర్య పూర్తి కాలేదు. మళ్ళీ ప్రయత్నించవచ్చు.

journal.window.backup.copy.operation.reason.labels.integrity.failed = మీ జర్నల్ రీస్టోర్ అయింది, కానీ బ్యాకప్ కాపీ సమగ్రత తనిఖీలో విఫలమైంది, పాడై ఉండవచ్చు.

journal.window.backup.copy.operation.reason.labels.integrity.unverified = మీ జర్నల్ రీస్టోర్ అయింది, కానీ తర్వాతి తనిఖీ బ్యాకప్ చెక్కుచెదరకుండా ఉందని నిర్ధారించలేకపోయింది.

journal.window.backup.copy.operation.reason.labels.invalid.config.value = సున్నా లేదా అంతకంటే పెద్ద పూర్ణాంకాలు వాడి, మళ్ళీ సేవ్ చేయండి.

journal.window.backup.copy.operation.reason.labels.invalid.key = ఆ రికవరీ కీతో బ్యాకప్ తెరవలేదు. సేవ్ చేసిన కాపీ నుండి కీని మళ్ళీ ఇవ్వండి.

journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state = ప్రస్తుత బ్యాకప్ సెటప్ దశ పూర్తి చేసి, మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.invalid.request.value = గమ్యం వివరాలు సరిచూసి, మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.locked = గమ్యం బిజీగా ఉంది. కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.malformed = రెస్పాన్స్ చదవలేకపోయింది. మీ జర్నల్ అప్‌డేట్ చేసి మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.missing.required.field = తప్పనిసరి ఫీల్డ్‌లు నింపి, మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.network.error = సేవల పోర్టల్‌కు కనెక్ట్ కాలేకపోయింది. కనెక్షన్ సరిచూసి మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.offload.record.unavailable = మీడియా బయటికి తరలింపు మీ బ్యాకప్‌లోకి ఏమి తరలించిందో ఆ నమోదు లేదు, లేదా చదవలేం, కాబట్టి బ్యాకప్‌లో మార్పులు ఏమీ చేయలేదు. మీ జర్నల్ తరలించబడి లేదా కాపీ అయి ఉంటే, దాని health ఫోల్డర్‌ను తిరిగి తీసుకువచ్చి, మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch = అది మీ రికవరీ కీతో సరిపోలలేదు. సేవ్ చేసిన కాపీ నుండి కీని మళ్ళీ ఇవ్వండి.

journal.window.backup.copy.operation.reason.labels.repo.missing = ఆ గమ్యంలో బ్యాకప్ రిపోజిటరీ దొరకలేదు.

journal.window.backup.copy.operation.reason.labels.repository.unsupported = మీరు ఎంచుకున్న backendకు సరిపోయేలా రిపోజిటరీ { $slot1 } లేదా { $slot2 } తో మొదలుకావాలి (ఉదాహరణకు { $slot3 } లేదా { $slot4 }).

journal.window.backup.copy.operation.reason.labels.restore.prepare.expired = ఆమోదం ఎక్కువ సేపు పట్టింది. మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid = బ్యాకప్ జాబితాను చదవలేకపోయింది, లేదా ఆ బ్యాకప్ ఇప్పుడు దానిలో లేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous = ఒకటి కంటే ఎక్కువ బ్యాకప్‌లు సరిపోలాయి, అందువల్ల ఏదీ రీస్టోర్ కాలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.storage.unreached = మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించడం ఆగిపోయింది, ఈ ప్రయత్నంలో ఏదీ తొలగలేదు. మళ్ళీ ప్రయత్నించండి; ఇలాగే ఆగుతూ ఉంటే, మీ కనెక్షన్, బ్యాకప్ నిల్వను సరిచూడండి.

journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable = మీ జర్నల్‌తో వచ్చే బ్యాకప్ ప్రోగ్రామ్ వాడటానికి వీలు కావడం లేదు, కాబట్టి బ్యాకప్‌లో ఎలాంటి మార్పులూ చేయలేదు. మీ జర్నల్ కంప్యూటర్‌ను రీస్టార్ట్ చేసి మళ్ళీ ప్రయత్నించండి. అది పని చేయకపోతే మీ జర్నల్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.window.backup.copy.operation.reason.labels.timeout = గమ్యం స్పందించడానికి ఎక్కువ సేపు పట్టింది. కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.phase.labels.cleanup.pending = బ్యాకప్‌కు శ్రద్ధ కావాలి

journal.window.backup.copy.phase.labels.degraded = రీస్టోర్ అయింది, కానీ ధృవీకరించబడలేదు

journal.window.backup.copy.phase.labels.done = పూర్తి

journal.window.backup.copy.phase.labels.empty = ఇంకా సెటప్ కాలేదు

journal.window.backup.copy.phase.labels.error = పూర్తి చేయలేకపోయింది

journal.window.backup.copy.phase.labels.loading = లోడ్ అవుతోంది…

journal.window.backup.copy.phase.labels.refused = రీస్టోర్ అందుబాటులో లేదు

journal.window.backup.copy.phase.labels.restoring = మీ జర్నల్‌ను రీస్టోర్ చేస్తోంది…

journal.window.backup.copy.phase.labels.rotating = కొత్త రికవరీ కీ తయారు చేస్తోంది…

journal.window.backup.copy.phase.labels.setting.up = మీ బ్యాకప్ సెటప్ చేస్తోంది…

journal.window.backup.copy.phase.labels.tearing.down = ముందు తనిఖీ చేస్తోంది, తర్వాత ఆఫ్ చేస్తుంది…

journal.window.backup.copy.restore.expectation = పెద్ద రీస్టోర్ కొంత సేపు పట్టవచ్చు. అది నడుస్తున్నప్పుడు ఈ పేజీ తెరిచి ఉంచవచ్చు.

journal.window.backup.copy.restore.hosted.byo.desc = మీ స్వంత నిల్వ. మీరు ఇచ్చే క్రెడెన్షియల్స్‌తో దానికి కనెక్ట్ అవుతుంది.

journal.window.backup.copy.restore.hosted.choose.lane = మీరు రీస్టోర్ చేస్తున్న ఎన్‌క్రిప్ట్ చేసిన కాపీ ఎక్కడ ఉంది?

journal.window.backup.copy.restore.hosted.errors.auth.failed = ఆ రికవరీ కీతో బ్యాకప్ తెరవలేదు. కీని సరిచూసి, మళ్ళీ సైన్ ఇన్ చేయండి.

journal.window.backup.copy.restore.hosted.errors.cancelled = రీస్టోర్ రద్దు అయింది. మళ్ళీ ప్రయత్నించవచ్చు.

journal.window.backup.copy.restore.hosted.key.label = మీ రికవరీ కీ

journal.window.backup.copy.restore.hosted.key.reassurance = ఈ జర్నల్ మీ కీని వాడుతుంది, దాన్ని { $slot1 } కు ఎప్పుడూ పంపదు.

journal.window.backup.copy.restore.hosted.operated.desc = సేవల పోర్టల్ ద్వారా { $slot1 } నిర్వహించే నిల్వకు కనెక్ట్ అవుతుంది.

journal.window.backup.copy.restore.hosted.popup.preflight.failed = సైన్-ఇన్ విండో తెరవలేదు. మళ్ళీ ప్రయత్నించండి, మీ బ్రౌజర్ దాన్ని అడ్డుకుందో లేదో సరిచూడండి.

journal.window.backup.copy.restore.hosted.primary = రీస్టోర్ చేయడానికి సైన్ ఇన్ చేయండి →

journal.window.backup.copy.restore.hosted.state.b = సేవల పోర్టల్‌లో మీరు రీస్టోర్ ఆమోదించడానికి వేచి ఉంది…

journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired = { $slot1 } ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆగిన 30 రోజుల తర్వాత ఆ కాపీని తొలగించింది.

journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup = { $slot1 } వద్ద మీరు వాడిన సైన్-ఇన్‌కు ఎన్‌క్రిప్ట్ చేసిన కాపీ లేదు.

journal.window.backup.copy.restore.hosted.status.retryable = ఏదో తప్పు జరిగింది. మళ్ళీ ప్రయత్నించవచ్చు.

journal.window.backup.copy.service.name = ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్

journal.window.backup.copy.status.last.backup.never.run = మీ జర్నల్ కంప్యూటర్‌లో పూర్తయిన బ్యాకప్ ఏదీ నమోదు కాలేదు

journal.window.backup.detail.bin.directory = ప్రస్తుత ఎగ్జిక్యూటబుల్ { $bin_directory } డైరెక్టరీలో లేదు

journal.window.backup.detail.bin.parent = ప్రస్తుత ఎగ్జిక్యూటబుల్‌కు పేరెంట్ డైరెక్టరీ లేదు

journal.window.backup.detail.package.root = ప్యాకేజీ రూట్ డైరెక్టరీ దొరకలేదు

journal.window.backup.detail.path.line.break = జర్నల్ పాత్‌లో లైన్ బ్రేక్ ఉంది

journal.window.backup.erasure.paused.count =
    { $things_quantity ->
        [one] తుడిచివేసిన 1 అంశం, మీరు కొనసాగించే వరకు, మీ బ్యాకప్‌ల నుండి తీసివేయబడేందుకు వేచి ఉంది.
       *[other] తుడిచివేసిన { $things } అంశాలు, మీరు కొనసాగించే వరకు, మీ బ్యాకప్‌ల నుండి తీసివేయబడేందుకు వేచి ఉన్నాయి.
    }

journal.window.backup.erasure.running.count =
    { $things_quantity ->
        [one] మీ బ్యాకప్‌ల నుండి తుడిచివేసిన 1 అంశం తీసివేస్తోంది…
       *[other] మీ బ్యాకప్‌ల నుండి తుడిచివేసిన { $things } అంశాలు తీసివేస్తోంది…
    }

journal.window.backup.link.label.backup.details.in.health = స్థితిలో బ్యాకప్ వివరాలు →

journal.window.backup.link.label.backup.details.in.status = స్థితిలో బ్యాకప్ వివరాలు →

journal.window.backup.link.label.open.export = ఎగుమతి తెరవండి

journal.window.backup.notice.failure.auth.failed = మీ జర్నల్ కీ, మీ బ్యాకప్ గమ్యంలోని బ్యాకప్‌ను తెరవలేకపోయింది. సరిచూడటానికి బ్యాకప్ తెరవండి.

journal.window.backup.notice.failure.binding.invalid = ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌కు మీ జర్నల్ లింక్ నిరాకరించబడింది. వివరాలకు బ్యాకప్ తెరవండి.

journal.window.backup.notice.failure.broker.unreachable = ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌కు కనెక్ట్ కాలేకపోయింది. వివరాలకు బ్యాకప్ తెరవండి.

journal.window.backup.notice.failure.hosted.entitlement.inactive = సేవల పోర్టల్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆన్ కాలేదు. వివరాలకు బ్యాకప్ తెరవండి.

journal.window.backup.notice.failure.locked = మీ బ్యాకప్ గమ్యం బ్యాకప్ నిర్వహణతో బిజీగా ఉంది. వివరాలకు బ్యాకప్ తెరవండి.

journal.window.backup.notice.failure.rclone.unavailable = మీ జర్నల్ నడిచే చోట ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌కు కావలసిన భాగం లేదు. వివరాలకు బ్యాకప్ తెరవండి.

journal.window.backup.notice.failure.repo.missing = మీ బ్యాకప్ గమ్యంలో బ్యాకప్ కనబడలేదు. సరిచూడటానికి బ్యాకప్ తెరవండి.

journal.window.backup.notice.failure.repository.unsupported = మీ బ్యాకప్ సెట్టింగ్‌లలోని రిపోజిటరీ దాని నిల్వతో సరిపోలడం లేదు. మార్చడానికి బ్యాకప్ తెరవండి.

journal.window.backup.notice.failure.restic.unavailable = మీ జర్నల్ నడిచే చోట ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ నడవలేదు. వివరాలకు బ్యాకప్ తెరవండి.

journal.window.backup.notice.failure.timeout = చివరి ప్రయత్నం సమయం అయిపోయింది. వివరాలకు బ్యాకప్ తెరవండి.

journal.window.backup.notice.failure.unknown = చివరి ప్రయత్నం లోపంతో ఆగింది. వివరాలకు బ్యాకప్ తెరవండి.

journal.window.backup.notice.recovery.complete = చివరి బ్యాకప్ ప్రయత్నం పూర్తయింది. వివరాలకు బ్యాకప్ తెరవండి.

journal.window.backup.notice.recovery.incomplete = చివరి బ్యాకప్ ప్రయత్నం పూర్తయింది, కానీ మీ జర్నల్‌లో కొంత చదవలేకపోయింది. వివరాలకు బ్యాకప్ తెరవండి.

journal.window.backup.notice.title.cleared = బ్యాకప్ మళ్ళీ పని చేస్తోంది

journal.window.backup.notice.title.raised = బ్యాకప్ విఫలమవుతూ ఉంది

journal.window.backup.offload.capacity.suggested = సూచన: { $suggested_size }

journal.window.backup.offload.days.show.all =
    { $days_quantity ->
        [one] { $days } రోజు చూపండి
       *[other] { $days } రోజులన్నీ చూపండి
    }

journal.window.backup.offload.restore.capacity.expectation = మీ బ్యాకప్ నుండి { $restore_size } రీస్టోర్ అవుతోంది. పెద్ద రీస్టోర్ కొంత సేపు పట్టవచ్చు.

journal.window.backup.offload.restore.day.accessible.name = ఈ రోజు రీస్టోర్ చేయండి: { $day }

journal.window.backup.offload.restore.effects = { $files_quantity ->
        [one] రీస్టోర్ అయిన ఫైల్‌లు: { $files } · మీ జర్నల్ కంప్యూటర్‌కు చేరినవి: { $size }
       *[other] రీస్టోర్ అయిన ఫైల్‌లు: { $files } · మీ జర్నల్ కంప్యూటర్‌కు చేరినవి: { $size }
    }

journal.window.backup.response.backup.refusal.a.backup.can.t.start.because = మీ జర్నల్ బ్యాక్‌గ్రౌండ్ సేవ నడవడం లేదు కాబట్టి బ్యాకప్ స్టార్ట్ కాలేదు. మీ జర్నల్ కంప్యూటర్‌ను రీస్టార్ట్ చేసి మళ్ళీ ప్రయత్నించండి. ఇలాగే కొనసాగితే సహాయం పొందండి.

journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set = అక్కడ బ్యాకప్ సెటప్ కాలేదు. ఏమీ సేవ్ కాలేదు.

journal.window.backup.response.backup.refusal.a.required.field.is.missing = తప్పనిసరి ఫీల్డ్ లేదు.

journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on = బ్యాకప్ ఆన్ చేయాలంటే ముందుగా మీ రికవరీ కీని నిర్ధారించండి.

journal.window.backup.response.backup.refusal.detail.backup.is.disabled = బ్యాకప్ డిసేబుల్ అయి ఉంది

journal.window.backup.response.backup.refusal.detail.backup.is.off = బ్యాకప్ ఆఫ్

journal.window.backup.response.backup.refusal.detail.backup.is.paused = బ్యాకప్ పాజ్ అయి ఉంది

journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing = బ్యాకప్ కీలు లేవు

journal.window.backup.response.backup.refusal.detail.configure.a.destination.first = ముందు గమ్యం కాన్ఫిగర్ చేయండి

journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to = హోస్ట్ చేసిన బ్యాకప్‌కు మార్చే గమ్యం లేదు

journal.window.backup.response.backup.refusal.detail.invalid.region = చెల్లని రీజియన్

journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on = ఈ జర్నల్‌కు మీడియా బయటికి తరలింపు అందుబాటులో లేదు

journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet = ఇంకా రికవరీ కీ లేదు

journal.window.backup.response.backup.refusal.detail.nothing.was.saved = ఏమీ సేవ్ కాలేదు

journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on = స్వంత నిల్వ బ్యాకప్ ఆన్‌లో లేదు

journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend = రిపోజిటరీ backend  పేరుతో మొదలు కావాలి

journal.window.backup.response.backup.refusal.detail.unsupported.backend = ఈ backendకు మద్దతు లేదు

journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t = ఆ విలువల్లో ఒకదాన్ని ఉపయోగించలేకపోయింది.

journal.window.backup.response.backup.refusal.restore.couldn.t.start = రీస్టోర్ స్టార్ట్ కాలేదు.

journal.window.backup.response.backup.refusal.that.action.isn.t.available.in = ఆ చర్య ప్రస్తుత స్థితిలో అందుబాటులో లేదు.

journal.window.backup.response.backup.refusal.that.day.couldn.t.be.used = ఆ రోజును ఉపయోగించడం సాధ్యం కాలేదు.

journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery = అది మీ రికవరీ కీతో సరిపోలలేదు.

journal.window.backup.response.backup.refusal.that.request.didn.t.finish = ఆ అభ్యర్థన పూర్తి కాలేదు.

journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm = అది మరో రిపోజిటరీ. దాన్ని వాడాలంటే మార్పు నిర్ధారించండి.

journal.window.backup.response.backup.refusal.that.s.already.your.destination = అది ఇప్పటికే మీ గమ్యం.

journal.window.backup.response.backup.refusal.that.setting.couldn.t.be.saved = ఒక విలువ చెల్లనిది కాబట్టి ఆ సెట్టింగ్‌ను సేవ్ చేయలేకపోయింది.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.couldn = ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ నుండి రీస్టోర్ సిద్ధం కాలేదు.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.didn = ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ నుండి రీస్టోర్ పూర్తి కాలేదు.

journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted = ఈ జర్నల్ ఇప్పటికే sol pbc నిర్వహించే ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌కు లింక్ అయి ఉంది.

journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open = అక్కడి బ్యాకప్ ఈ జర్నల్ కీతో తెరవదు

journal.window.backup.response.destination.result.message.backup.destination.is.reachable.and.needs = బ్యాకప్ గమ్యానికి కనెక్ట్ చేయవచ్చు. దాన్ని సెటప్ చేయాలి

journal.window.backup.response.destination.result.message.backup.repository.is.reachable = బ్యాకప్ రిపోజిటరీకి కనెక్ట్ చేయవచ్చు

journal.window.backup.response.destination.result.message.could.not.reach.the.backup.destination = బ్యాకప్ గమ్యానికి కనెక్ట్ కాలేకపోయింది

journal.window.backup.response.destination.result.message.repository.is.locked.try.again.shortly = రిపోజిటరీ లాక్ అయి ఉంది; కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి

journal.window.backup.response.destination.result.message.repository.password.was.rejected = రిపోజిటరీ పాస్‌వర్డ్ తిరస్కరించబడింది

journal.window.backup.response.destination.result.message.the.destination.rejected.the.credentials = గమ్యం క్రెడెన్షియల్స్‌ను తిరస్కరించింది

journal.window.backup.response.destination.result.message.these.credentials.can.t.open.a = ఈ క్రెడెన్షియల్స్ ఆ పేరుతో బకెట్‌ను తెరవలేవు

journal.window.backup.response.detail.missing.field = { $name }{ $slot1 }లేదు

journal.window.backup.response.detail.missing.request.body = అభ్యర్థన బాడీ లేదు

journal.window.backup.response.hosted.restore.handoff.refusal.detail.a.hosted.restore.handoff.is.already = హోస్ట్ చేసిన రీస్టోర్ హ్యాండాఫ్ ఇప్పటికే సిద్ధం అవుతోంది.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.has = ఆ హోస్ట్ చేసిన రీస్టోర్ హ్యాండాఫ్ సామర్థ్యం గడువు అయిపోయింది.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.is = ఆ హోస్ట్ చేసిన రీస్టోర్ హ్యాండాఫ్ సామర్థ్యం చెల్లదు.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.is.not = ఆ హోస్ట్ చేసిన రీస్టోర్ హ్యాండాఫ్ ఈ దశకు సిద్ధంగా లేదు.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.the.hosted.restore.handoff.is.no = హోస్ట్ చేసిన రీస్టోర్ హ్యాండాఫ్ ఇక తాజాది కాదు.

journal.window.backup.response.offload.change.partial = మీడియా బయటికి తరలింపు మార్పు పూర్తి కాలేదు; మళ్ళీ ప్రయత్నించే ముందు మళ్ళీ లోడ్ చేయండి.

journal.window.backup.response.pause.message = బ్యాకప్ పాజ్ అయి ఉంది. ముందు దాన్ని కొనసాగించండి.

journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted = మీ B2 బకెట్ తొలగించిన ఫైల్‌లను దాచి ఉంచుతుంది, బకెట్ అంతటికీ ఒక లైఫ్‌సైకిల్ నియమం వాటిని తీసివేస్తే తప్ప, కాబట్టి మీరు ఒకటి చేర్చే వరకు, లేదా మీరే తొలగించే వరకు ఈ బ్యాకప్ కాపీలు అక్కడే ఉంటాయి.

journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against = మీ బకెట్ ఫైల్‌లను తొలగించకుండా లాక్ చేయగలదు, కాబట్టి లాక్ అయిపోయి, మీరు ఆ వెర్షన్‌లు తొలగించే వరకు, లేదా మీ ప్రొవైడర్ నియమాలు వాటిని తీసివేసే వరకు ఈ బ్యాకప్ కాపీలు అక్కడే ఉంటాయి.

journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether = మీ నిల్వ తొలగించిన ఫైల్‌లను ఉంచుకుంటుందో లేదో మీ జర్నల్ తనిఖీ చేయలేకపోయింది, కాబట్టి ఈ బ్యాకప్ పోయిందని నిర్ధారించుకోవడానికి బకెట్ వెర్షనింగ్, లైఫ్‌సైకిల్, లాక్ సెట్టింగ్‌లు సరిచూడండి.

journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of = మీ నిల్వ తొలగించిన ఫైల్‌ల ముందటి వెర్షన్‌లను ఉంచుకుంటుంది, కాబట్టి మీరు ఆ వెర్షన్‌లు తొలగించే వరకు, లేదా మీ ప్రొవైడర్ నియమాలు వాటిని తీసివేసే వరకు ఈ బ్యాకప్ కాపీలు మీ బకెట్‌లో ఉంటాయి.

journal.window.backup.response.tool.manifest.invalid = మీ జర్నల్ ఇన్‌స్టాల్‌లో ఒక భాగం పాడైంది; మీ జర్నల్ మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.window.backup.response.tool.manifest.missing = మీ జర్నల్ ఇన్‌స్టాల్‌లో ఒక భాగం లేదు; మీ జర్నల్ మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.window.backup.response.tool.member.unreadable = మీ జర్నల్ ఇన్‌స్టాల్‌లో ఒక భాగాన్ని చదవలేకపోయింది; ఇది కొనసాగితే మీ జర్నల్ మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.window.backup.response.tool.package.mismatch = మీ జర్నల్ ఇన్‌స్టాల్ సరిపోలడం లేదు; ఇప్పుడే అప్‌డేట్ చేసి ఉంటే మీ జర్నల్ రీస్టార్ట్ చేయండి, లేకపోతే మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.window.backup.response.tool.restart.update = అప్‌డేట్ పూర్తి చేయడానికి మీ జర్నల్‌ను రీస్టార్ట్ చేయండి.

journal.window.backup.response.tool.screen.ocr.unavailable = ఈ కంప్యూటర్‌లో స్క్రీన్ వచనం చదవడం అందుబాటులో లేదు.

journal.window.backup.response.tool.unsafe.path = మీ జర్నల్ ఇన్‌స్టాల్‌లో ఒక భాగం ఉండాల్సినట్టు లేదు; మీ జర్నల్ మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.window.backup.response.tool.unsupported.location = ఈ జర్నల్ కాపీ ఇన్‌స్టాల్ అయిన ప్యాకేజీ నుండి నడవడం లేదు, కాబట్టి దాని ఫైల్‌లను తనిఖీ చేయడం సాధ్యం కాదు.

journal.window.backup.response.tool.wrong.product = ఇక్కడ ఇన్‌స్టాల్ అయినది జర్నల్ కాదు; మీ జర్నల్ మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.window.backup.response.tool.wrong.target = మీ జర్నల్ మరో రకం కంప్యూటర్ కోసం తయారైంది; ఈ కంప్యూటర్ వెర్షన్ మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.window.backup.status.activity.active.label =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: జరుగుతోంది
        [rotate] రికవరీ కీ మార్పు: జరుగుతోంది
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: జరుగుతోంది
        [restore] రీస్టోర్: జరుగుతోంది
        [prepare] కాపీ సిద్ధం: జరుగుతోంది
       *[approve] ఆర్కైవ్ ఆమోదం: జరుగుతోంది
    }

journal.window.backup.status.activity.active.sentence =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: జరుగుతోంది.
        [rotate] రికవరీ కీ మార్పు: జరుగుతోంది.
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: జరుగుతోంది.
        [restore] రీస్టోర్: జరుగుతోంది.
        [prepare] కాపీ సిద్ధం: జరుగుతోంది.
       *[approve] ఆర్కైవ్ ఆమోదం: జరుగుతోంది.
    }

journal.window.backup.status.activity.cancelled.label =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: రద్దు అయింది
        [rotate] రికవరీ కీ మార్పు: రద్దు అయింది
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: రద్దు అయింది
        [restore] రీస్టోర్: రద్దు అయింది
        [prepare] కాపీ సిద్ధం: రద్దు అయింది
       *[approve] ఆర్కైవ్ ఆమోదం: రద్దు అయింది
    }

journal.window.backup.status.activity.cancelled.sentence =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: రద్దు అయింది.
        [rotate] రికవరీ కీ మార్పు: రద్దు అయింది.
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: రద్దు అయింది.
        [restore] రీస్టోర్: రద్దు అయింది.
        [prepare] కాపీ సిద్ధం: రద్దు అయింది.
       *[approve] ఆర్కైవ్ ఆమోదం: రద్దు అయింది.
    }

journal.window.backup.status.activity.cancelling.label =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: రద్దు అవుతోంది
        [rotate] రికవరీ కీ మార్పు: రద్దు అవుతోంది
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: రద్దు అవుతోంది
        [restore] రీస్టోర్: రద్దు అవుతోంది
        [prepare] కాపీ సిద్ధం: రద్దు అవుతోంది
       *[approve] ఆర్కైవ్ ఆమోదం: రద్దు అవుతోంది
    }

journal.window.backup.status.activity.cancelling.sentence =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: రద్దు అవుతోంది.
        [rotate] రికవరీ కీ మార్పు: రద్దు అవుతోంది.
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: రద్దు అవుతోంది.
        [restore] రీస్టోర్: రద్దు అవుతోంది.
        [prepare] కాపీ సిద్ధం: రద్దు అవుతోంది.
       *[approve] ఆర్కైవ్ ఆమోదం: రద్దు అవుతోంది.
    }

journal.window.backup.status.activity.cleanup.label =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: క్లీనప్ కోసం వేచి ఉంది
        [rotate] రికవరీ కీ మార్పు: క్లీనప్ కోసం వేచి ఉంది
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: క్లీనప్ కోసం వేచి ఉంది
        [restore] రీస్టోర్: క్లీనప్ కోసం వేచి ఉంది
        [prepare] కాపీ సిద్ధం: క్లీనప్ కోసం వేచి ఉంది
       *[approve] ఆర్కైవ్ ఆమోదం: క్లీనప్ కోసం వేచి ఉంది
    }

journal.window.backup.status.activity.cleanup.sentence =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: క్లీనప్ కోసం వేచి ఉంది.
        [rotate] రికవరీ కీ మార్పు: క్లీనప్ కోసం వేచి ఉంది.
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: క్లీనప్ కోసం వేచి ఉంది.
        [restore] రీస్టోర్: క్లీనప్ కోసం వేచి ఉంది.
        [prepare] కాపీ సిద్ధం: క్లీనప్ కోసం వేచి ఉంది.
       *[approve] ఆర్కైవ్ ఆమోదం: క్లీనప్ కోసం వేచి ఉంది.
    }

journal.window.backup.status.activity.completed.label =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: పూర్తయింది
        [rotate] రికవరీ కీ మార్పు: పూర్తయింది
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: పూర్తయింది
        [restore] రీస్టోర్: పూర్తయింది
        [prepare] కాపీ సిద్ధం: పూర్తయింది
       *[approve] ఆర్కైవ్ ఆమోదం: పూర్తయింది
    }

journal.window.backup.status.activity.degraded.label =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: సమస్యలతో పూర్తయింది
        [rotate] రికవరీ కీ మార్పు: సమస్యలతో పూర్తయింది
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: సమస్యలతో పూర్తయింది
        [restore] రీస్టోర్: సమస్యలతో పూర్తయింది
        [prepare] కాపీ సిద్ధం: సమస్యలతో పూర్తయింది
       *[approve] ఆర్కైవ్ ఆమోదం: సమస్యలతో పూర్తయింది
    }

journal.window.backup.status.activity.degraded.sentence =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: సమస్యలతో పూర్తయింది.
        [rotate] రికవరీ కీ మార్పు: సమస్యలతో పూర్తయింది.
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: సమస్యలతో పూర్తయింది.
        [restore] రీస్టోర్: సమస్యలతో పూర్తయింది.
        [prepare] కాపీ సిద్ధం: సమస్యలతో పూర్తయింది.
       *[approve] ఆర్కైవ్ ఆమోదం: సమస్యలతో పూర్తయింది.
    }

journal.window.backup.status.activity.failed.label =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: పూర్తి కాలేదు
        [rotate] రికవరీ కీ మార్పు: పూర్తి కాలేదు
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: పూర్తి కాలేదు
        [restore] రీస్టోర్: పూర్తి కాలేదు
        [prepare] కాపీ సిద్ధం: పూర్తి కాలేదు
       *[approve] ఆర్కైవ్ ఆమోదం: పూర్తి కాలేదు
    }

journal.window.backup.status.activity.failed.sentence =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: పూర్తి కాలేదు.
        [rotate] రికవరీ కీ మార్పు: పూర్తి కాలేదు.
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: పూర్తి కాలేదు.
        [restore] రీస్టోర్: పూర్తి కాలేదు.
        [prepare] కాపీ సిద్ధం: పూర్తి కాలేదు.
       *[approve] ఆర్కైవ్ ఆమోదం: పూర్తి కాలేదు.
    }

journal.window.backup.status.activity.refused.label =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: స్టార్ట్ కాలేదు
        [rotate] రికవరీ కీ మార్పు: స్టార్ట్ కాలేదు
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: స్టార్ట్ కాలేదు
        [restore] రీస్టోర్: స్టార్ట్ కాలేదు
        [prepare] కాపీ సిద్ధం: స్టార్ట్ కాలేదు
       *[approve] ఆర్కైవ్ ఆమోదం: స్టార్ట్ కాలేదు
    }

journal.window.backup.status.activity.refused.sentence =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: స్టార్ట్ కాలేదు.
        [rotate] రికవరీ కీ మార్పు: స్టార్ట్ కాలేదు.
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: స్టార్ట్ కాలేదు.
        [restore] రీస్టోర్: స్టార్ట్ కాలేదు.
        [prepare] కాపీ సిద్ధం: స్టార్ట్ కాలేదు.
       *[approve] ఆర్కైవ్ ఆమోదం: స్టార్ట్ కాలేదు.
    }

journal.window.backup.status.activity.subscription.label =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది
        [rotate] రికవరీ కీ మార్పు: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది
        [restore] రీస్టోర్: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది
        [prepare] కాపీ సిద్ధం: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది
       *[approve] ఆర్కైవ్ ఆమోదం: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది
    }

journal.window.backup.status.activity.subscription.sentence =
    { $operation_kind ->
        [setup] బ్యాకప్ సెటప్: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది.
        [rotate] రికవరీ కీ మార్పు: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది.
        [stop] బ్యాకప్‌ను ఆఫ్ చేయడం: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది.
        [restore] రీస్టోర్: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది.
        [prepare] కాపీ సిద్ధం: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది.
       *[approve] ఆర్కైవ్ ఆమోదం: సేవల పోర్టల్‌లో పూర్తి కావడానికి వేచి ఉంది.
    }

journal.window.backup.status.attempt.earlier.setup = నమోదైన తాజా ప్రయత్నం బ్యాకప్‌ల కోసం వేరే గమ్యాన్ని లేదా వేరే క్రెడెన్షియల్స్‌ను వాడింది.

journal.window.backup.status.backup.off = బ్యాకప్ ఆఫ్.

journal.window.backup.status.backup.off.superseded = బ్యాకప్ ఆఫ్. మీ జర్నల్ మరో కాపీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను చేపట్టింది.

journal.window.backup.status.check.result.date.known.label =
    { $outcome ->
        [completed] పూర్తయింది, { $recorded_at }
        [failed] విఫలమైంది, { $recorded_at }
        [never-recorded] పూర్తయిన ప్రయత్నం నమోదు కాలేదు, { $recorded_at }
       *[could-not-run] నడవలేదు, { $recorded_at }
    }

journal.window.backup.status.check.result.date.known.sentence =
    { $outcome ->
        [completed] పూర్తయింది, { $recorded_at }.
        [failed] విఫలమైంది, { $recorded_at }.
        [never-recorded] పూర్తయిన ప్రయత్నం నమోదు కాలేదు, { $recorded_at }.
       *[could-not-run] నడవలేదు, { $recorded_at }.
    }

journal.window.backup.status.check.result.date.unknown.label =
    { $outcome ->
        [completed] పూర్తయింది, తేదీ తెలియదు
        [failed] విఫలమైంది, తేదీ తెలియదు
        [never-recorded] పూర్తయిన ప్రయత్నం నమోదు కాలేదు, తేదీ తెలియదు
       *[could-not-run] నడవలేదు, తేదీ తెలియదు
    }

journal.window.backup.status.check.result.date.unknown.sentence =
    { $outcome ->
        [completed] పూర్తయింది, తేదీ తెలియదు.
        [failed] విఫలమైంది, తేదీ తెలియదు.
        [never-recorded] పూర్తయిన ప్రయత్నం నమోదు కాలేదు, తేదీ తెలియదు.
       *[could-not-run] నడవలేదు, తేదీ తెలియదు.
    }

journal.window.backup.status.copy.setup =
    { $state ->
        [current] ఈ కాపీ బ్యాకప్‌ల కోసం మీ ప్రస్తుత గమ్యాన్ని, క్రెడెన్షియల్స్‌ను వాడింది.
        [earlier] ఈ కాపీ బ్యాకప్‌ల కోసం వేరే గమ్యాన్ని లేదా వేరే క్రెడెన్షియల్స్‌ను వాడింది.
       *[unknown] ఈ కాపీ మీ ప్రస్తుత గమ్యాన్ని, క్రెడెన్షియల్స్‌ను వాడిందో మీ జర్నల్ చెప్పలేకపోతోంది.
    }

journal.window.backup.status.fact.last.check = చివరి నమూనా తనిఖీ

journal.window.backup.status.fact.last.success = చివరి విజయవంతమైన కాపీ

journal.window.backup.status.fact.latest.attempt = ఇటీవలి ప్రయత్నం

journal.window.backup.status.fact.name = బ్యాకప్

journal.window.backup.status.fact.off = ఆఫ్

journal.window.backup.status.fact.on = ఆన్

journal.window.backup.status.fact.operation = ఆపరేషన్

journal.window.backup.status.last.attempt.completed.date = మీ చివరి బ్యాకప్ { $completed_at } వద్ద పూర్తయింది.

journal.window.backup.status.outcome.unknown = తెలియదు

journal.window.backup.status.paused.label.date = మీరు పాజ్ చేశారు, { $paused_at }

journal.window.backup.status.paused.on.date = మీరు { $paused_at } న బ్యాకప్ పాజ్ చేశారు.

journal.window.backup.status.schedule.configuration =
    { $state ->
        [scheduled] ఆటోమేటిక్ బ్యాకప్‌లు షెడ్యూల్ అయ్యాయి.
        [off] ఆటోమేటిక్ బ్యాకప్‌లేవీ షెడ్యూల్ కాలేదు.
       *[unknown] ఆటోమేటిక్ బ్యాకప్ షెడ్యూల్ తెలియదు.
    }

journal.window.backup.status.visible.text.technical.details = సాంకేతిక వివరాలు

journal.window.backup.status.window.explanation.another.copy.of.your.journal.took = మీ జర్నల్ యొక్క మరో కాపీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను చేపట్టింది.

journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt = బ్యాకప్ ఆన్‌లో ఉంది. ఇటీవలి ప్రయత్నం తెలియదు.

journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now = బ్యాకప్ స్థితి ఇప్పుడు అందుబాటులో లేదు.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage = మీ జర్నల్ కంప్యూటర్ నుండి ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ నిల్వతో కనెక్ట్ కాలేకపోతోంది.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on = మీ జర్నల్ కంప్యూటర్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ నడవలేదు.

journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached = ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌కు కనెక్ట్ కాలేకపోయింది.

journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable = బ్యాకప్ కోసం అవసరమైన సెట్టింగ్‌లను మీ జర్నల్ పొందలేకపోయింది.

journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on = సేవల పోర్టల్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆన్ కాలేదు.

journal.window.backup.status.window.explanation.it.ran.out.of.time = సమయం అయిపోయింది.

journal.window.backup.status.window.explanation.paused.by.you.date.isn.t = మీరు పాజ్ చేశారు, తేదీ తెలియదు

journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t = మీ జర్నల్‌లో కొంత చదవలేకపోయింది, కాబట్టి ఉంచబడిన కాపీ పూర్తి కాదు.

journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open = బ్యాకప్ కీ గమ్యం తెరవలేకపోయింది.

journal.window.backup.status.window.explanation.the.backup.lock.was.already.held = మరో బ్యాకప్ పని, లేదా మధ్యలో ఆగిపోయిన పని మీ బ్యాకప్‌ను లాక్ చేసింది.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a = బ్యాకప్ టూల్, చెప్పని కారణంతో ఆగింది.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an = బ్యాకప్ టూల్ లోపంతో ఆగింది.

journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check = చివరి నమోదు అయిన బ్యాకప్ నమూనా తనిఖీ విఫలమైంది.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed = ఇటీవలి నమోదు అయిన బ్యాకప్ ప్రయత్నం విఫలమైంది.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is = ఇటీవలి నమోదు అయిన బ్యాకప్ కాపీ అసంపూర్ణం.

journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded = కారణం నమోదు కాలేదు.

journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings = మీ బ్యాకప్ సెట్టింగ్‌లలోని రిపోజిటరీ దాని backendకు సరిపోయేలా { $slot1 } లేదా { $slot2 } తో మొదలవ్వదు, కాబట్టి బ్యాకప్ ఆగింది. { $slot3 } లేదా { $slot4 } తో మొదలయ్యే రిపోజిటరీకి గమ్యం మార్చండి

journal.window.backup.status.window.explanation.these.are.recorded.results.they.don = ఇది మీ జర్నల్ నమోదు చేసినదే, మీ బ్యాకప్‌పై కొత్త తనిఖీ కాదు.

journal.window.backup.status.window.explanation.this.computer.can.t.set.up = మీ జర్నల్ కంప్యూటర్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ సెటప్ లేదా రీస్టోర్ చేయలేం.

journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted = ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌తో మీ జర్నల్ లింక్ నిరాకరించబడింది.

journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn = మీరు బ్యాకప్ పాజ్ చేశారు. తేదీ తెలియదు.

journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be = మీ బ్యాకప్ గమ్యం దొరకలేదు.

journal.window.backup.storage.user.backend = మీ స్వంత నిల్వ · { $storage_backend }

journal.window.backup.verification.parts.checked =
    { $parts_quantity ->
        [one] మీ బ్యాకప్‌లో { $parts } భాగానికి గాను 1 భాగాన్ని తనిఖీ చేసింది.
       *[other] మీ బ్యాకప్‌లో { $parts } భాగాలకు గాను 1 భాగాన్ని తనిఖీ చేసింది.
    }

journal.window.backup.verification.parts.checked.all = ఈ వారం మీ బ్యాకప్ అంతా తనిఖీ చేయబడింది.

journal.window.backup.visible.text.checking.backup.status = బ్యాకప్ స్థితిని తనిఖీ చేస్తోంది…

journal.window.backup.visible.text.loading.backup.settings = బ్యాకప్ సెట్టింగ్‌లు లోడ్ అవుతున్నాయి…

journal.window.backup.visible.text.need.a.one.time.portable.zip = కొనసాగుతున్న బ్యాకప్‌కు బదులు ఒకసారి తీసుకునే తరలించగల ZIP కావాలా?

journal.window.backup.visible.text.older.files.moved.off.this.computer = పాత ఫైల్‌లు మీ జర్నల్ కంప్యూటర్ నుండి తరలించబడ్డాయి. మీ పూర్తి బ్యాకప్‌లో ఇంకా అక్కడ ఉన్న ఫైల్‌లు కూడా ఉంటాయి.

journal.window.backup.window.explanation.a.backup.waits.until.this.finishes = ఇది పూర్తయ్యే వరకు ఒక బ్యాకప్ వేచి ఉంటుంది. ఈ పేజీ వదిలి వెళ్ళవచ్చు.

journal.window.export.action.prepare.full = పూర్తి కాపీని సిద్ధం చేయండి

journal.window.export.action.prepare.light = ప్రాసెస్ అయిన మీడియా లేని కాపీని సిద్ధం చేయండి

journal.window.export.breakdown.always.excluded = ప్రాసెసింగ్ లాగ్‌లు, మళ్ళీ బిల్డ్ చేయగల సెర్చ్ ఇండెక్స్‌లు, కాష్‌లు, లాక్ ఫైళ్లు, తాత్కాలిక ఫైళ్లు మినహాయించబడతాయి.

journal.window.export.breakdown.col.category = వర్గం

journal.window.export.breakdown.col.size = పరిమాణం

journal.window.export.breakdown.col.status = ఈ కాపీలో

journal.window.export.breakdown.counting = లెక్కిస్తోంది…

journal.window.export.breakdown.external.note = మీరు అసలు ప్రతులను ఉంచకూడదని ఎంచుకున్న మూలాల్లో మీ జర్నల్ వెలికితీసినవి, వాటి సూచనలు ఉంటాయి.

journal.window.export.breakdown.intro = ఒక రికార్డింగ్ ట్రాన్స్క్రిప్ట్ లేదా వివరణ మీ జర్నల్‌లో ఉన్నప్పుడే, లేదా అది ఖాళీ అని జర్నల్ నిర్ధారించినప్పుడే ఆ రికార్డింగ్‌ను మినహాయించవచ్చు.

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = ఈ జర్నల్‌లో నిల్వ లేదు. బయటికి తరలించిన వాటి నమోదు, బ్యాకప్ సెట్టింగ్‌లు ZIPలో ఉంటాయి

journal.window.export.breakdown.offloaded.title = ఇప్పటికే బ్యాకప్‌లో మాత్రమే ఉంది

journal.window.export.breakdown.processed.note = { $files }, దిగుమతి చేసిన ఆడియోతో సహా · ట్రాన్స్క్రిప్ట్‌లు, వివరణలు ఉంటాయి

journal.window.export.breakdown.processed.title = ప్రాసెస్ అయిన ఆడియో, వీడియో

journal.window.export.breakdown.rest.note = { $files } · ట్రాన్స్క్రిప్ట్‌లు, సారాంశాలు, ఫోటోలు, ఉంచిన దిగుమతి అసలు ప్రతులు, సెట్టింగ్‌లు, క్రెడెన్షియల్స్

journal.window.export.breakdown.rest.title = మిగిలినవన్నీ

journal.window.export.breakdown.status.backup = బ్యాకప్‌లో మాత్రమే

journal.window.export.breakdown.status.included = చేర్చబడింది

journal.window.export.breakdown.status.none = ఏదీ లేదు

journal.window.export.breakdown.status.omitted = మినహాయించబడింది

journal.window.export.breakdown.status.unreadable = నమోదును చదవలేకపోయింది

journal.window.export.breakdown.summary = ఏవి చేరతాయి, ఏవి మినహాయించబడతాయి

journal.window.export.breakdown.unknown = తెలియదు

journal.window.export.breakdown.unprocessed.note = { $files } · ఇంకా ప్రాసెస్ కానివి, విఫలమైనవి, లేదా మీ జర్నల్ తనిఖీల ఆధారంగా ఉంచినవి

journal.window.export.breakdown.unprocessed.title = ఇతర ఆడియో, వీడియో

journal.window.export.browser.hint = ఈ కాపీని ఎక్కడ సేవ్ చేసినా సుమారు { $size } ఖాళీ కావాలి.

journal.window.export.browser.started.body = ఫైల్ ఎక్కడ సేవ్ అవుతుంది, ఎప్పుడు పూర్తవుతుంది అనేది మీ బ్రౌజర్ లేదా యాప్ చూసుకుంటుంది. ఆగిపోతే అక్కడే కొనసాగించండి లేదా ఈ కాపీ సిద్ధంగా ఉన్నప్పుడే "కాపీని డౌన్‌లోడ్ చేయండి" మళ్ళీ ఎంచుకోండి.

journal.window.export.browser.started.title = డౌన్‌లోడ్ స్టార్ట్ అయింది

journal.window.export.busy.other = ప్రస్తుతం మరో పరికరం మీ జర్నల్ కాపీని సిద్ధం చేస్తోంది లేదా డౌన్‌లోడ్ చేస్తోంది. అది పూర్తయ్యాక మళ్ళీ ప్రయత్నించండి.

journal.window.export.cancelled.body = పాక్షిక కాపీ తీసివేయబడింది. { $drive }లో చోటు ఖాళీ అయింది.

journal.window.export.cancelled.title = సిద్ధం చేయడం రద్దయింది

journal.window.export.check.again = మళ్ళీ తనిఖీ చేయండి

journal.window.export.days.count =
    { $count ->
        [one] { $count } రోజు
       *[other] { $count } రోజులు
    }

journal.window.export.days.formatted = { $quantity ->
        [one] { $count } రోజు
       *[other] { $count } రోజులు
    }

journal.window.export.disambig.backup = బ్యాకప్: షెడ్యూల్ ప్రకారం తీసుకునే ఎన్‌క్రిప్ట్ చేసిన కాపీలు. బ్యాకప్ పేజీలో సెటప్ చేయండి లేదా రీస్టోర్ చేయండి.

journal.window.export.disambig.export = ఎగుమతి: మీ సెట్టింగ్‌లు, క్రెడెన్షియల్స్‌తో సహా ఈ జర్నల్ నుంచి ఒకసారి తీసుకునే తరలించగల ZIP.

journal.window.export.disambig.merge = జత: ఈ జర్నల్ సెట్టింగ్‌లు, కనెక్షన్‌లు మార్చకుండా, మరో జర్నల్ నుండి రోజులు, ఎంటిటీలు, ఫాసెట్‌లు, దిగుమతులను దీనిలో కలపండి. దిగుమతుల వ్యూలో ప్రారంభించండి.

journal.window.export.disambig.summary = ఎగుమతి, బ్యాకప్ లేదా జత?

journal.window.export.drive.journal = మీ జర్నల్ డ్రైవ్

journal.window.export.drive.label.journal = జర్నల్ డ్రైవ్

journal.window.export.drive.label.temp = జర్నల్ తాత్కాలిక డ్రైవ్

journal.window.export.drive.temp = మీ జర్నల్ తాత్కాలిక డ్రైవ్

journal.window.export.err.checksum.action = మళ్ళీ సేవ్ చేయడానికి ప్రయత్నించండి

journal.window.export.err.checksum.body = డౌన్‌లోడ్ అయిన ఫైల్ ధృవీకరణలో విఫలమైంది. అందువల్ల ఆ స్థానంలో ముందే ఉన్న ఫైల్ అలాగే ఉంచబడింది. మళ్ళీ సేవ్ చేయడానికి ప్రయత్నించండి.

journal.window.export.err.checksum.title = సేవ్ చేసిన ఫైల్ మీ జర్నల్‌తో సరిపోలలేదు

journal.window.export.err.copy.unconfirmed.action = ప్రస్తుత కాపీని తనిఖీ చేయండి

journal.window.export.err.copy.unconfirmed.body = సిద్ధం చేసిన కాపీ ఇప్పటికీ అదేనా నిర్ధారించలేకపోయింది. అందువల్ల పూర్తి కాని సేవ్ తీసివేయబడింది. ఆ స్థానంలో ముందే ఉన్న ఫైల్ అలాగే ఉంచబడింది. మళ్ళీ సేవ్ చేసే ముందు ప్రస్తుత కాపీని తనిఖీ చేయండి.

journal.window.export.err.copy.unconfirmed.title = సిద్ధం చేసిన ఈ కాపీని నిర్ధారించలేకపోయింది

journal.window.export.err.dest.write.body = డ్రైవ్ డిస్‌కనెక్ట్ అయింది లేదా రాయడానికి నిరాకరించింది. దాన్ని మళ్ళీ కనెక్ట్ చేసి అక్కడే మళ్ళీ సేవ్ చేయండి, లేదా మరో స్థానాన్ని ఎంచుకోండి.

journal.window.export.err.dest.write.title = ఎంచుకున్న డ్రైవ్‌కు రాయడం పూర్తి చేయలేకపోయింది

journal.window.export.err.erased.body = ట్రాష్ నుండి అంశాలు శాశ్వతంగా తుడిచివేయబడ్డాయి. అందువల్ల ముందు సిద్ధం చేసిన కాపీ తీసివేయబడింది. మీరు సిద్ధంగా ఉన్నప్పుడు కొత్త కాపీ సిద్ధం చేయండి.

journal.window.export.err.erased.title = ట్రాష్ తుడిచివేసిన తర్వాత సిద్ధం చేసిన కాపీ తీసివేయబడింది

journal.window.export.err.expired.action = కొత్త కాపీ సిద్ధం చేయండి

journal.window.export.err.expired.body = ఈ కాపీని 24 గంటలు వాడలేదు. చోటు ఖాళీ చేయడానికి తీసివేయబడింది. మీరు సిద్ధంగా ఉన్నప్పుడు కొత్త కాపీ సిద్ధం చేయండి.

journal.window.export.err.expired.title = సిద్ధం చేసిన కాపీ గడువు అయింది

journal.window.export.err.generic.body = సిద్ధం చేయడంలో అంతరాయం కలిగింది, కాబట్టి పాక్షిక ZIP ఏదీ ఉంచలేదు. మళ్ళీ ప్రయత్నించండి, మళ్ళీ ఆగిపోతే సహాయం పొందండి.

journal.window.export.err.generic.title = ఈ కాపీని సిద్ధం చేయలేకపోయింది

journal.window.export.err.no.space.action = ప్రాసెస్ అయిన మీడియా లేనిది ఎంచుకోండి

journal.window.export.err.no.space.macos = పూర్తి కాని కాపీ తీసివేయబడింది, చోటు ఖాళీ అయింది. ప్రాసెస్ అయిన మీడియా లేని కాపీతో ప్రయత్నించండి లేదా మీ macలోని journal యాప్ అడ్మిన్ టర్మినల్ నుండి నేరుగా ఎక్స్‌టర్నల్ డ్రైవ్‌కు ఎగుమతి చేయండి.

journal.window.export.err.no.space.macos.light = పూర్తి కాని కాపీ తీసివేయబడింది, చోటు ఖాళీ అయింది. { $drive }లో చోటు ఖాళీ చేయండి లేదా మీ macలోని journal యాప్ అడ్మిన్ టర్మినల్ నుండి నేరుగా ఎక్స్‌టర్నల్ డ్రైవ్‌కు ఎగుమతి చేయండి.

journal.window.export.err.no.space.other = పూర్తి కాని కాపీ తీసివేయబడింది, చోటు ఖాళీ అయింది. ప్రాసెస్ అయిన మీడియా లేని కాపీతో ప్రయత్నించండి లేదా మీ జర్నల్ కంప్యూటర్‌లోని టర్మినల్ నుండి నేరుగా ఎక్స్‌టర్నల్ డ్రైవ్‌కు ఎగుమతి చేయండి.

journal.window.export.err.no.space.other.light = పూర్తి కాని కాపీ తీసివేయబడింది, చోటు ఖాళీ అయింది. { $drive }లో చోటు ఖాళీ చేయండి లేదా మీ జర్నల్ కంప్యూటర్‌లోని టర్మినల్ నుండి నేరుగా ఎక్స్‌టర్నల్ డ్రైవ్‌కు ఎగుమతి చేయండి.

journal.window.export.err.no.space.title = { $drive }లో చోటు అయిపోయింది

journal.window.export.err.revoked.body = మీ జర్నల్ ఈ పరికరాన్ని అంగీకరించడం ఆపింది. అందువల్ల బదిలీ ఆగింది, సిద్ధం చేసిన కాపీ తీసివేయబడింది. ఈ పరికరాన్ని మళ్ళీ పెయిరింగ్ చేసి కొత్త కాపీ సిద్ధం చేయండి.

journal.window.export.err.revoked.title = ఈ పరికరం మీ జర్నల్‌తో కనెక్ట్ కాలేదు

journal.window.export.err.source.changed.action = మళ్ళీ సిద్ధం చేయండి

journal.window.export.err.source.changed.body = ప్యాక్ చేయడం పూర్తయ్యే ముందు మీ జర్నల్‌లో ఏదో మారింది. అందువల్ల పాక్షిక ZIP ఏదీ ఉంచబడలేదు. మళ్ళీ సిద్ధం చేయడానికి ప్రయత్నించండి.

journal.window.export.err.source.changed.title = ప్యాక్ చేస్తుండగా మీ జర్నల్ మారింది

journal.window.export.files.count =
    { $count ->
        [one] { $count } ఫైల్
       *[other] { $count } ఫైళ్లు
    }

journal.window.export.files.formatted = { $quantity ->
        [one] { $count } ఫైల్
       *[other] { $count } ఫైళ్లు
    }

journal.window.export.measuring.initial = మీ జర్నల్‌ను లెక్కిస్తోంది. పెద్దదైతే కొంత సమయం పట్టవచ్చు.

journal.window.export.mode.full.label = పూర్తి కాపీ

journal.window.export.mode.full.restore = ఈ కాపీని రీస్టోర్ చేస్తే మీ జర్నల్ ప్రస్తుతం ఉన్నట్టే తిరిగి వస్తుంది. ఈ జర్నల్‌లోని రికార్డింగ్‌ల ప్లేబ్యాక్, మళ్ళీ ప్రాసెస్ చేసే సదుపాయం కూడా వస్తాయి.

journal.window.export.mode.full.summary = ప్రస్తుతం ఈ జర్నల్‌లో ఉన్నదంతా: మీ రోజులు, సారాంశాలు, ఎంటిటీలు, ఫాసెట్‌లు, ట్రాన్స్క్రిప్ట్‌లు, అసలు ఆడియో, వీడియో, ఫోటోలు, దిగుమతులు, సెట్టింగ్‌లు, క్రెడెన్షియల్స్.

journal.window.export.mode.group.label = కాపీ మోడ్

journal.window.export.mode.light.label = ప్రాసెస్ అయిన మీడియా లేకుండా

journal.window.export.mode.light.restore = మినహాయించినది మీ బ్యాకప్‌లో కూడా ఉంటే తప్ప, దాన్ని ప్లే చేయలేరు లేదా మళ్ళీ ప్రాసెస్ చేయలేరు.

journal.window.export.mode.light.summary = మీ జర్నల్ ఇప్పటికే ప్రాసెస్ చేసిన ఆడియో, వీడియోను మినహాయిస్తుంది. మీ సెట్టింగ్‌లు, క్రెడెన్షియల్స్‌తో సహా మిగిలినదంతా ఉంటుంది.

journal.window.export.mode.needs.space = ఇంకా చోటు కావాలి

journal.window.export.mode.savings = ప్రాసెస్ అయిన ఆడియో, వీడియోలో { $size } మినహాయిస్తుంది

journal.window.export.move.step1 = ఈ కాపీని సేవ్ లేదా డౌన్‌లోడ్ చేసి పూర్తయిందని నిర్ధారించండి. మీరు "కాపీని సేవ్ చేయండి" వాడితే అప్‌డేట్ అయిన solstone యాప్‌లు దాన్ని ధృవీకరిస్తాయి. లేకపోతే SHA-256 చెక్‌సమ్‌ను సరిచూడండి.

journal.window.export.move.step2 = కొత్త జర్నల్‌ను ప్రారంభించే ముందు పాత జర్నల్‌ను ఆపండి. రెండింటినీ ఒకేసారి నడపవద్దు.

journal.window.export.move.step3 = మీ కొత్త కంప్యూటర్‌లో ZIPని వెలికితీయండి. మీ జర్నల్ సెటప్ చేసేటప్పుడు ఆ ఫోల్డర్‌ను ఎంచుకోండి. ఇటీవలి కొన్ని రోజులను, నెట్‌వర్క్, బ్యాకప్ స్థితిని సరిచూడండి.

journal.window.export.move.step4 = కొత్త జర్నల్ సరిగా నడుస్తున్నప్పుడు తాత్కాలిక ZIPని తొలగించి, పాత కాపీ వాడటం ఆపండి.

journal.window.export.move.summary = మీ జర్నల్‌ను కొత్త కంప్యూటర్‌కు తరలిస్తున్నారా?

journal.window.export.offload.degraded.body = కొన్ని పాత రికార్డింగ్‌లు ఈ ZIPలో లేకుండా మీ బ్యాకప్‌లో మాత్రమే ఉండవచ్చు. మీ బ్యాకప్‌ను భద్రపరచుకోండి, ఈ జర్నల్‌ను వాడటం ఆపే ముందు సహాయం పొందండి.

journal.window.export.offload.degraded.title = మీడియా బయటికి తరలింపు ఏం తరలించిందో ఆ నమోదును పూర్తిగా చదవలేకపోయింది

journal.window.export.offload.healthy.body = { $size } బయటికి తరలించిన రికార్డింగ్‌లు ఈ జర్నల్‌లో లేవు, ఈ ZIPలో చేరవు. మీ బ్యాకప్ సెట్టింగ్‌లు, బయటికి తరలించిన వాటి నమోదు చేర్చబడతాయి. అందువల్ల మీ బ్యాకప్, రికవరీ కీ ఉంటే, రీస్టోర్ చేసిన జర్నల్ ఆ రోజులను తిరిగి తెచ్చుకోగలదు.

journal.window.export.offload.healthy.link = ముందు బ్యాకప్ నుండి రోజులను రీస్టోర్ చేయండి

journal.window.export.offload.healthy.title = పాత రికార్డింగ్‌లు ({ $days }) మీ బ్యాకప్‌లో మాత్రమే ఉన్నాయి

journal.window.export.offload.paused.body = { $size } బయటికి తరలించిన రికార్డింగ్‌లు ఈ జర్నల్‌లో లేవు, ఈ ZIPలో చేరవు. ప్రస్తుతం మీ బ్యాకప్ పాజ్ అయింది. ఈ జర్నల్ వాడటం ఆపే ముందు బ్యాకప్ కొనసాగించండి లేదా సరిచూడండి.

journal.window.export.offload.paused.title = పాత రికార్డింగ్‌లు ({ $days }) మీ పాజ్ అయిన బ్యాకప్‌లో మాత్రమే ఉన్నాయి

journal.window.export.offload.unreachable.body = { $size } బయటికి తరలించిన రికార్డింగ్‌లు ఈ జర్నల్‌లో లేవు, ఈ ZIPలో చేరవు. ప్రస్తుతం మీ బ్యాకప్‌తో కనెక్ట్ కాలేదు. ఈ జర్నల్ వాడటం ఆపే ముందు బ్యాకప్‌ను సరిచూడండి.

journal.window.export.offload.unreachable.title = పాత రికార్డింగ్‌లు ({ $days }) ప్రస్తుతం కనెక్ట్ కాని మీ బ్యాకప్‌లో మాత్రమే ఉన్నాయి

journal.window.export.open.backup = బ్యాకప్ తెరవండి

journal.window.export.preparing.background = మీ జర్నల్ దీన్ని బ్యాక్‌గ్రౌండ్‌లో సిద్ధం చేస్తుంది. ఈ విండో మూయవచ్చు లేదా ఈ పేజీ నుండి వెళ్ళి కాపీ సిద్ధమైనప్పుడు తిరిగి రావచ్చు.

journal.window.export.preparing.cancel = సిద్ధం చేయడం రద్దు చేయండి

journal.window.export.preparing.cancelling = రద్దు చేసి చోటు ఖాళీ చేస్తోంది…

journal.window.export.preparing.full = మీ పూర్తి కాపీని సిద్ధం చేస్తోంది

journal.window.export.preparing.light = ప్రాసెస్ అయిన మీడియా లేకుండా మీ కాపీని సిద్ధం చేస్తోంది

journal.window.export.preparing.progress = మొత్తం { $total }లో { $done } ప్యాక్ అయింది · మొత్తం { $files_total }లో { $files_done }

journal.window.export.preparing.scanning = ప్యాక్ చేసే ముందు మీ జర్నల్‌ను తనిఖీ చేస్తోంది…

journal.window.export.preparing.verifying = సిద్ధం చేసిన కాపీని తనిఖీ చేస్తోంది…

journal.window.export.ready.changed.body = ఇప్పటికీ ఈ కాపీని డౌన్‌లోడ్ చేయవచ్చు. లేదా దీన్ని వదిలి కొత్త కాపీని సిద్ధం చేయవచ్చు.

journal.window.export.ready.changed.title = ఈ కాపీ సిద్ధమైనప్పటి నుండి మీ జర్నల్ మారింది

journal.window.export.ready.checksum.copied = కాపీ అయింది

journal.window.export.ready.checksum.copy = చెక్‌సమ్‌ను కాపీ చేయండి

journal.window.export.ready.contents.full = చేర్చినవి: { $days }, { $files }, ఈ జర్నల్‌లోని అసలు ఆడియో, వీడియో, ఫోటోలు, ఉంచిన దిగుమతులు, సెట్టింగ్‌లు, క్రెడెన్షియల్స్.

journal.window.export.ready.contents.light = చేర్చినవి: { $days }, { $files }, ట్రాన్స్క్రిప్ట్‌లు, సారాంశాలు, ఫోటోలు, ఉంచిన దిగుమతులు, ప్రాసెస్ కాని మీడియా, సెట్టింగ్‌లు, క్రెడెన్షియల్స్. మినహాయించినవి: ప్రాసెస్ అయిన ఆడియో, వీడియోలో { $omitted_size } ({ $omitted_files }).

journal.window.export.ready.contents.summary = ఈ కాపీలో ఏముందో సరిచూడండి

journal.window.export.ready.credentials = ఈ కాపీలో మీ సెట్టింగ్‌లు, క్రెడెన్షియల్స్ ఉన్నాయి. సేవ్ చేసిన ఫైల్‌ను ప్రైవేట్ కీలా చూసుకోండి. సేవ్ చేశాక సిద్ధం చేసిన కాపీని వదలండి. 24 గంటలు వాడకుండా ఉంటే కాపీ ఆటోమేటిక్‌గా తీసివేయబడుతుంది.

journal.window.export.ready.discard = కాపీని వదలండి

journal.window.export.ready.discard.active = ప్రస్తుతం డౌన్‌లోడ్ జరుగుతోంది. వదిలే ముందు బదిలీని ఆపండి లేదా పూర్తయ్యే వరకు వేచి ఉండండి.

journal.window.export.ready.discard.keep = ఉంచండి

journal.window.export.ready.discard.prompt = సిద్ధం చేసిన ఈ కాపీని వదిలి { $drive }లో { $size } ఖాళీ చేయాలా?

journal.window.export.ready.discarded.body = { $drive }లో { $size } ఖాళీ అయింది.

journal.window.export.ready.discarded.title = సిద్ధం చేసిన కాపీ వదిలివేయబడింది

journal.window.export.ready.download = కాపీని డౌన్‌లోడ్ చేయండి

journal.window.export.ready.meta = { $mode } · { $size } · సిద్ధం అయింది { $when }

journal.window.export.ready.save = కాపీని సేవ్ చేయండి…

journal.window.export.ready.title = కాపీ సిద్ధంగా ఉంది

journal.window.export.space.both.macos = { $drive }లో { $free } ఖాళీ ఉంది. చిన్న కాపీ సిద్ధం చేయడానికి కూడా సుమారు { $light } కావాలి. { $drive }లో చోటు ఖాళీ చేయండి లేదా మీ macలో journal యాప్ అడ్మిన్ టర్మినల్ నుండి నేరుగా ఎక్స్‌టర్నల్ డ్రైవ్‌కు ఎగుమతి చేయండి.

journal.window.export.space.both.other = { $drive }లో { $free } ఖాళీ ఉంది. చిన్న కాపీ సిద్ధం చేయడానికి కూడా సుమారు { $light } కావాలి. { $drive }లో చోటు ఖాళీ చేయండి లేదా మీ జర్నల్ కంప్యూటర్‌లోని టర్మినల్ నుండి నేరుగా ఎక్స్‌టర్నల్ డ్రైవ్‌కు ఎగుమతి చేయండి.

journal.window.export.space.both.title = { $drive }లో సరిపడా ఖాళీ లేదు

journal.window.export.space.choose.another = మరో స్థానాన్ని ఎంచుకోండి

journal.window.export.space.cli.macos = మీ జర్నల్ నడిచే macలో జర్నల్ యాప్ journal మెనూలో "అడ్మిన్ టర్మినల్ తెరవండి" ఎంచుకుని, దీన్ని నడపండి (మీ జర్నల్ కంప్యూటర్‌లో రెండో కాపీని స్టేజ్ చేయకుండా నేరుగా ఎక్స్‌టర్నల్ డ్రైవ్‌కు రాస్తుంది):

journal.window.export.space.cli.other = మీ జర్నల్ నడిచే కంప్యూటర్‌లో టర్మినల్ నుండి దీన్ని నడపండి (మీ జర్నల్ కంప్యూటర్‌లో రెండో కాపీని స్టేజ్ చేయకుండా నేరుగా ఎక్స్‌టర్నల్ డ్రైవ్‌కు రాస్తుంది):

journal.window.export.space.cli.summary = నేరుగా ఎక్స్‌టర్నల్ డ్రైవ్‌కు ఎగుమతి చేయండి

journal.window.export.space.device.desktop.body = ఈ కాపీ పరిమాణం { $needed }, ఆ డ్రైవ్‌లో { $free } ఖాళీ ఉంది. మరో డ్రైవ్ ఎంచుకోండి లేదా ప్రాసెస్ అయిన మీడియా లేని కాపీని ({ $light }) సిద్ధం చేయండి.

journal.window.export.space.device.desktop.body.light = ఈ కాపీ పరిమాణం { $needed }, ఆ డ్రైవ్‌లో { $free } ఖాళీ ఉంది. ఎక్కువ ఖాళీ ఉన్న మరో డ్రైవ్ ఎంచుకోండి.

journal.window.export.space.device.desktop.title = ఎంచుకున్న డ్రైవ్‌లో సరిపడా ఖాళీ లేదు

journal.window.export.space.device.mobile.body = ఈ కాపీ పరిమాణం { $needed }, ఈ పరికరంలో { $free } ఖాళీ ఉంది. ప్రాసెస్ అయిన మీడియా లేని కాపీని ({ $light }) ఎంచుకోండి, ఎక్స్‌టర్నల్ డ్రైవ్‌కు సేవ్ చేయండి లేదా కంప్యూటర్ నుండి డౌన్‌లోడ్ చేయండి.

journal.window.export.space.device.mobile.body.light = ఈ కాపీ పరిమాణం { $needed }, ఈ పరికరంలో { $free } ఖాళీ ఉంది. చోటు ఖాళీ చేయండి, ఎక్స్‌టర్నల్ డ్రైవ్‌కు సేవ్ చేయండి లేదా కంప్యూటర్ నుండి డౌన్‌లోడ్ చేయండి.

journal.window.export.space.device.mobile.title = ఈ పరికరంలో సరిపడా ఖాళీ లేదు

journal.window.export.space.ok = { $drive }: { $free } ఖాళీ · ఈ కాపీ సిద్ధం చేయడానికి సుమారు { $needed } కావాలి

journal.window.export.space.switch.light = ప్రాసెస్ అయిన మీడియా లేని కాపీకి మారండి

journal.window.export.space.tight.macos = పూర్తి కాపీని సిద్ధం చేయడానికి { $drive }లో సుమారు { $needed } కావాలి. { $free } ఖాళీ ఉంది. ఇక్కడ ప్రాసెస్ అయిన మీడియా లేకుండా ({ $light }) కాపీ సిద్ధం చేయవచ్చు, లేదా మీ macలోని journal యాప్ అడ్మిన్ టర్మినల్ నుండి పూర్తి కాపీని నేరుగా ఎక్స్‌టర్నల్ డ్రైవ్‌కు రాయవచ్చు.

journal.window.export.space.tight.other = పూర్తి కాపీని సిద్ధం చేయడానికి { $drive }లో సుమారు { $needed } కావాలి. { $free } ఖాళీ ఉంది. ఇక్కడ ప్రాసెస్ అయిన మీడియా లేకుండా ({ $light }) కాపీ సిద్ధం చేయవచ్చు, లేదా మీ జర్నల్ కంప్యూటర్‌లోని టర్మినల్ నుండి పూర్తి కాపీని నేరుగా ఎక్స్‌టర్నల్ డ్రైవ్‌కు రాయవచ్చు.

journal.window.export.space.tight.title = పూర్తి కాపీకి { $drive }లో సరిపడా ఖాళీ లేదు

journal.window.export.subtitle = ఉంచుకోవడానికి లేదా మరో కంప్యూటర్‌కు తరలించడానికి మీ జర్నల్ నుంచి తరలించగల ZIP సిద్ధం చేయండి.

journal.window.export.title = ఎగుమతి

journal.window.export.transfer.awake = సేవ్ చేస్తుండగా ఈ కంప్యూటర్ మేల్కొని ఉండేలా చూస్తోంది.

journal.window.export.transfer.cancel = సేవ్ చేయడం రద్దు చేయండి

journal.window.export.transfer.cleanup.body = మీరు సేవ్ చేసిన కాపీ ధృవీకరించబడింది. సిద్ధం చేసిన కాపీ తీసివేస్తే డిస్క్‌లో చోటు ఖాళీ అవుతుంది, మీ క్రెడెన్షియల్స్ అదనపు కాపీ తీసివేయబడుతుంది.

journal.window.export.transfer.cleanup.discard = సిద్ధం చేసిన కాపీని వదలండి

journal.window.export.transfer.cleanup.keep = 24 గంటలు ఉంచండి

journal.window.export.transfer.cleanup.title = { $drive }లో ఇప్పుడు { $size } ఖాళీ చేయాలా?

journal.window.export.transfer.destination = గమ్యం: { $dest }

journal.window.export.transfer.handed.body = సేవ్ చేయడం పూర్తయిందో Files యాప్‌లో సరిచూడండి. తర్వాత చోటు ఖాళీ చేయడానికి ఇక్కడ సిద్ధం చేసిన కాపీని వదలండి.

journal.window.export.transfer.handed.provider.body = సేవ్ చేయడం పూర్తయిందో ఆ స్థానంలో సరిచూడండి. తర్వాత చోటు ఖాళీ చేయడానికి ఇక్కడ సిద్ధం చేసిన కాపీని వదలండి.

journal.window.export.transfer.handed.provider.title = మీరు ఎంచుకున్న స్థానానికి కాపీ అప్పగించబడింది

journal.window.export.transfer.handed.title = కాపీ Filesకు అప్పగించబడింది

journal.window.export.transfer.mobile.keep.open = పెద్ద బదిలీలు నడుస్తున్నప్పుడు solstone యాప్‌ను తెరిచి ఉంచండి. లేదా పాజ్ చేసి తర్వాత కొనసాగించండి.

journal.window.export.transfer.pause = పాజ్ చేయండి

journal.window.export.transfer.paused.body = మొత్తం { $total }లో ఇప్పటివరకు { $done } సేవ్ అయింది. మీ ప్రోగ్రెస్ ఈ పరికరంలోనే ఉంచబడుతుంది. ఆగిన చోటు నుండే కొనసాగుతుంది.

journal.window.export.transfer.paused.disconnected = మీ జర్నల్‌తో కనెక్షన్ పోయింది. మళ్ళీ కనెక్ట్ అయ్యాక "బదిలీ కొనసాగించండి" ఎంచుకోండి.

journal.window.export.transfer.paused.relay = రిలేకు మారింది. మీ లోకల్ నెట్‌వర్క్‌కు దూరంగా ఉన్నప్పుడు పెద్ద బదిలీలకు ఎక్కువ సమయం పడుతుంది.

journal.window.export.transfer.paused.title = బదిలీ పాజ్ అయింది

journal.window.export.transfer.progress.lan = మొత్తం { $total }లో { $done } · { $rate } · లోకల్ నెట్‌వర్క్ ద్వారా

journal.window.export.transfer.progress.plain = మొత్తం { $total }లో { $done }

journal.window.export.transfer.progress.relay = మొత్తం { $total }లో { $done } · { $rate } · రిలే ద్వారా

journal.window.export.transfer.resume = బదిలీ కొనసాగించండి

journal.window.export.transfer.reveal.explorer = File Explorerలో చూపండి

journal.window.export.transfer.reveal.files = Filesలో చూపండి

journal.window.export.transfer.reveal.finder = Finderలో చూపండి

journal.window.export.transfer.rolling = మీ బదిలీ యాక్టివ్‌గా ఉన్నంత వరకు ఈ కాపీ సిద్ధంగా ఉంటుంది.

journal.window.export.transfer.saved.body = { $size } సేవ్ అయింది. మీ జర్నల్ చెక్‌సమ్‌తో ధృవీకరించబడింది.

journal.window.export.transfer.saved.title = కాపీ సేవ్ అయింది, ధృవీకరించబడింది

journal.window.export.transfer.saving.computer = ఈ కంప్యూటర్‌లో సేవ్ చేస్తోంది

journal.window.export.transfer.saving.device = ఈ పరికరంలో సేవ్ చేస్తోంది

journal.window.export.transfer.saving.mac = ఈ macలో సేవ్ చేస్తోంది

journal.window.export.transfer.verifying = సేవ్ చేసిన ఫైల్‌ను తనిఖీ చేస్తోంది…

journal.window.handoff.sme.already.enabled.detail = solstone.me ఇప్పటికే ఆన్‌లో ఉంది

journal.window.handoff.sme.consent.link.prepare.failed.detail = solstone.me ఆన్ చేయడం స్టార్ట్ చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.handoff.sme.outcome.guidance.expired = సుమారు పదిహేను నిమిషాల్లో అభ్యర్థన అనుమతించబడలేదు. మీరు సిద్ధంగా ఉన్నప్పుడు solstone.me మళ్ళీ ఆన్ చేయండి.

journal.window.handoff.sme.outcome.guidance.local.error = ఈ కంప్యూటర్ solstone.me ఆన్ చేయడం పూర్తి చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.handoff.sme.outcome.guidance.malformed = services.solstone.app ఈ కంప్యూటర్ ఊహించని విధంగా జవాబు ఇచ్చింది. కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.handoff.sme.outcome.guidance.needs.subscription = సేవల పోర్టల్‌లో దీన్ని ఆన్ చేయడం పూర్తి చేయండి, తర్వాత తిరిగి వచ్చి solstone.me మళ్ళీ ఆన్ చేయండి.

journal.window.handoff.sme.outcome.guidance.network.error = services.solstone.appకు కనెక్ట్ కాలేకపోయింది. ఈ కంప్యూటర్ కనెక్షన్ సరిచూసి, మళ్లీ ప్రయత్నించండి.

journal.window.handoff.sme.outcome.guidance.revoked = మీరు సిద్ధంగా ఉన్నప్పుడు మళ్ళీ ప్రయత్నించండి.

journal.window.handoff.spl.outcome.guidance.expired = ఈ యాక్టివేషన్ లింక్ ఇక పని చేయదు. మళ్లీ యాక్టివేషన్ ప్రారంభించండి.

journal.window.handoff.spl.outcome.guidance.local.error = లోకల్ సేవ స్థితి రాయలేకపోయింది. జర్నల్ అనుమతులు సరిచూసి మళ్ళీ ప్రయత్నించండి.

journal.window.handoff.spl.outcome.guidance.malformed = సేవ రెస్పాన్స్ అర్థం కాలేదు. solstone అప్‌డేట్ చేసి మళ్ళీ ప్రయత్నించండి.

journal.window.handoff.spl.outcome.guidance.network.error = సేవకు కనెక్ట్ కాలేకపోయింది. నెట్‌వర్క్ యాక్సెస్ సరిచూసి, మళ్లీ ప్రయత్నించండి.

journal.window.handoff.spl.outcome.guidance.pending = అభ్యర్థన పూర్తయ్యే వరకు ఆమోదం పేజీని తెరిచి ఉంచండి.

journal.window.handoff.spl.outcome.guidance.relay.identity.conflict = ఈ జర్నల్ మరో గుర్తింపు కింద ఇప్పటికే సెటప్ అయి ఉంది. దాన్ని రీసెట్ చేయడానికి సపోర్ట్‌ను సంప్రదించండి, తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.handoff.spl.outcome.guidance.relay.rotation.unsupported = ఈ జర్నల్ సెక్యూరిటీ కీ మారింది, దాన్ని ఇంకా ఆటోమేటిక్‌గా మళ్ళీ రిజిస్టర్ చేయలేం. సపోర్ట్‌ను సంప్రదించండి.

journal.window.handoff.spl.outcome.guidance.relay.unavailable = ప్రైవేట్ నెట్‌వర్క్ సేవ ఇప్పుడు అందుబాటులో లేదు. కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.handoff.spl.outcome.guidance.revoked = సమ్మతి ఇవ్వలేదు. సిద్ధంగా ఉన్నప్పుడు కొత్త సెటప్ ప్రారంభించండి.

journal.window.handoff.spl.private.link.already.enabled.detail = మీ ప్రైవేట్ నెట్‌వర్క్ ఇప్పటికే ఆన్‌లో ఉంది

journal.window.handoff.spl.private.link.consent.link.prepare.failed.detail = సమ్మతి లింక్ సిద్ధం కాలేదు

journal.window.handoff.spl.relay.rejected.with.status = రిలే మీ ప్రైవేట్ నెట్‌వర్క్ సెటప్ పూర్తి చేయలేకపోయింది (లోపం { $http_status }).

journal.window.handoff.spp.expired = కాన్ఫిడెన్షియల్ ప్రాసెసింగ్ ఆన్‌లో లేదు. మీ బ్రౌజర్‌లో పూర్తి చేసే ముందు దాన్ని ఆన్ చేసే లింక్ గడువు అయిపోయింది. మళ్ళీ మొదలుపెట్టడానికి మళ్ళీ ఆన్ చేయండి.

journal.window.handoff.spp.local.error = కాన్ఫిడెన్షియల్ ప్రాసెసింగ్ ఆన్‌లో లేదు. మీ జర్నల్ సెట్టింగ్ సేవ్ చేయలేకపోయింది. మళ్ళీ ఆన్ చేయండి.

journal.window.handoff.spp.malformed = కాన్ఫిడెన్షియల్ ప్రాసెసింగ్ ఆన్‌లో లేదు. సేవల పోర్టల్ పంపిన జవాబు మీ జర్నల్ చదవలేకపోయింది. మళ్ళీ ఆన్ చేయండి. ఇది కొనసాగితే మీ జర్నల్ అప్‌డేట్ చేయండి.

journal.window.handoff.spp.network.error = కాన్ఫిడెన్షియల్ ప్రాసెసింగ్ ఆన్‌లో లేదు. మీ జర్నల్ సేవల పోర్టల్‌కు కనెక్ట్ కాలేకపోయింది. మీ జర్నల్ ఉన్న కంప్యూటర్ కనెక్షన్ సరిచూసి, మళ్లీ ఆన్ చేయండి.

journal.window.handoff.spp.not.verified = హార్డ్‌వేర్ అటెస్టేషన్ ఇంకా ధృవీకరణ కాలేదు. ధృవీకరణ పూర్తయ్యే వరకు ఆలోచన ఆగి ఉంటుంది.

journal.window.handoff.spp.pending = మీ బ్రౌజర్‌లో దాన్ని ఆన్ చేయడం పూర్తి చేయండి.

journal.window.handoff.spp.revoked = కాన్ఫిడెన్షియల్ ప్రాసెసింగ్ ఆన్‌లో లేదు. మీరు సిద్ధంగా ఉన్నప్పుడు మళ్ళీ ఆన్ చేయండి.

journal.window.import.accessible.label.notebook = నోట్‌బుక్

journal.window.import.accessible.name.choose.file.to.upload = అప్‌లోడ్ చేయడానికి ఫైల్ ఎంచుకోండి

journal.window.import.accessible.name.close = మూసివేయండి

journal.window.import.accessible.name.filter.by.month = నెల వారీగా ఫిల్టర్ చేయండి

journal.window.import.answer.yes = అవును

journal.window.import.apple.export.too.large = ఈ ఎగుమతి 4.3 { $slot1 } కంటే పెద్దది. ఈ పేజీ అప్‌లోడ్ చేసే గరిష్ఠం అది. బదులుగా ఇలా నడపండి: { $slot2 }

journal.window.import.apple.words.cancel.cancel = రద్దు చేయండి

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = ఈ పేజీ మూసివేసినా ఇది నడుస్తూనే ఉంటుంది. పెద్ద చరిత్రకు ఒక గంట లేదా ఎక్కువ పట్టవచ్చు.

journal.window.import.apple.words.reading.reading.your.export = మీ ఎగుమతిని చదువుతోంది…

journal.window.import.body.facet.apple.ask.make.body = మీ వ్యాయామాలు, నిద్ర, ఇతర శరీర డేటా కోసం శరీర ఫాసెట్ తయారు చేయాలా?

journal.window.import.body.facet.apple.ask.named = మీ వ్యాయామాలు, నిద్ర, ఇతర శరీర డేటాను మీరు { $facet_name } అని పేరు పెట్టిన ఫాసెట్‌లో ఉంచాలా?

journal.window.import.body.facet.apple.ask.unmute = మీ శరీర ఫాసెట్ మ్యూట్ అయి ఉంది. మీ వ్యాయామాలు, నిద్ర, ఇతర శరీర డేటా కోసం దాన్ని తిరిగి ఆన్ చేయాలా?

journal.window.import.body.facet.apple.files.named = కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్నవాటితో సహా, ఈ ఎగుమతిలోనిదంతా { $facet_name } ఫాసెట్ కింద చేరుతుంది. వాటిలో గరిష్ఠంగా ఎన్ని తరలవచ్చో ప్రివ్యూ చెబుతుంది.

journal.window.import.body.facet.apple.no.means = మీరు కాదు అంటే, కొత్త వ్యాయామాలు, నిద్ర కార్యకలాపాల వ్యూలో కనిపించవు, కొన్ని ఫాసెట్‌లకే పరిమితమైన ఏజెంట్‌లు వాటిని చూడలేవు. వెతుకులాట, శరీరం వ్యూ వాటిని ఇంకా చూపుతాయి.

journal.window.import.body.facet.apple.none.hint = ఈ దిగుమతిలోని కొత్త వ్యాయామాలు, నిద్ర కార్యకలాపాల వ్యూలో కనిపించవు, కొన్ని ఫాసెట్‌లకే పరిమితమైన ఏజెంట్‌లు వాటిని చూడలేవు. వెతుకులాట, శరీరం వ్యూ వాటిని ఇంకా చూపుతాయి.

journal.window.import.body.facet.shared.answer.failed = మీ సమాధానం సేవ్ కాలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.import.body.facet.shared.ask.make.body = మీ వ్యాయామాలకు శరీర ఫాసెట్ తయారు చేయాలా?

journal.window.import.body.facet.shared.ask.named = మీ వ్యాయామాలను, మీరు { $facet_name } అని పెట్టిన ఫాసెట్ కింద ఉంచాలా?

journal.window.import.body.facet.shared.ask.unmute = మీ శరీర ఫాసెట్ మ్యూట్ అయి ఉంది. మీ వ్యాయామాల కోసం దాన్ని తిరిగి ఆన్ చేయాలా?

journal.window.import.body.facet.shared.files.named = కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్నవాటితో సహా, ఈ డౌన్‌లోడ్‌లోని ప్రతి వ్యాయామం { $facet_name } ఫాసెట్ కింద చేరుతుంది. వాటిలో ఎన్ని తరలుతాయో ప్రివ్యూ చెబుతుంది.

journal.window.import.body.facet.shared.heading = ఫాసెట్

journal.window.import.body.facet.shared.no = కాదు

journal.window.import.body.facet.shared.no.means = మీరు కాదు అంటే, కొత్త వ్యాయామాలు కార్యకలాపాల వ్యూలో కనిపించవు, వాటి నుండి వ్యక్తులు లేదా వస్తువులు రావు, కొన్ని ఫాసెట్‌లకే పరిమితమైన ఏజెంట్‌లు వాటిని చూడలేవు. వెతుకులాట, శరీరం వ్యూ వాటిని ఇంకా చూపుతాయి.

journal.window.import.body.facet.shared.none.hint = ఈ దిగుమతిలోని కొత్త వ్యాయామాలు కార్యకలాపాల వ్యూలో కనిపించవు, వాటి నుండి వ్యక్తులు లేదా వస్తువులు రావు, కొన్ని ఫాసెట్‌లకే పరిమితమైన ఏజెంట్‌లు వాటిని చూడలేవు. వెతుకులాట, శరీరం వ్యూ వాటిని ఇంకా చూపుతాయి.

journal.window.import.body.facet.shared.none.option = ఫాసెట్ లేదు

journal.window.import.body.facet.shared.offer.changed = మీరు చూసిన తర్వాత ఫాసెట్ ప్రశ్న మారింది. అందుకే మీ సమాధానం సేవ్ కాలేదు. ప్రస్తుత స్థితి కార్డులో కనిపిస్తుంది.

journal.window.import.body.facet.shared.this.import = ఈ దిగుమతికి ఫాసెట్

journal.window.import.body.facet.shared.unanswered = ముందు ఫాసెట్ ప్రశ్నకు సమాధానం ఇవ్వండి, తర్వాత మళ్ళీ ప్రివ్యూ చూడండి.

journal.window.import.body.facet.shared.yes = అవును

journal.window.import.body.history.busy = { $reason }{ $slot1 }అది పూర్తయిన తర్వాత ఎగుమతిని మళ్ళీ దిగుమతి చేయండి.

journal.window.import.body.history.carried = పూర్తి కాకముందే ఆగింది. మీ { $time }{ $slot1 }దిగుమతి దీన్ని కొనసాగించింది.

journal.window.import.body.history.carried.running = పూర్తి కాకముందే ఆగింది. మీ { $time }{ $slot1 }దిగుమతి దీన్ని కొనసాగించింది, అది ఇప్పుడు నడుస్తోంది.

journal.window.import.body.history.followed.done = పూర్తి కాకముందే ఆగింది. మీ { $time }{ $slot1 }దిగుమతి{ $slot2 }దాని తర్వాత నడిచింది.

journal.window.import.body.history.followed.running = పూర్తి కాకముందే ఆగింది. మీ { $time }{ $slot1 }దిగుమతి{ $slot2 }ఇప్పుడు నడుస్తోంది.

journal.window.import.body.history.partly.saved.many = మీ జర్నల్‌లో { $count }{ $slot1 }భాగాలు సేవ్ కావడం పూర్తి కాలేదు. ఏ { $slot2 } ఎగుమతినైనా మళ్ళీ దిగుమతి చేస్తే, వాటిని సేవ్ చేయడానికి మళ్ళీ ప్రయత్నం జరుగుతుంది.

journal.window.import.body.history.partly.saved.one = మీ జర్నల్‌లో 1 భాగం సేవ్ కావడం పూర్తి కాలేదు. ఏ { $slot1 } ఎగుమతినైనా మళ్ళీ దిగుమతి చేస్తే, దాన్ని సేవ్ చేయడానికి మళ్ళీ ప్రయత్నం జరుగుతుంది.

journal.window.import.body.history.partly.saved.unknown = మీ జర్నల్‌లో కొన్ని భాగాలు సేవ్ కావడం పూర్తి కాలేదు. ఏ { $slot1 } ఎగుమతినైనా మళ్ళీ దిగుమతి చేస్తే, వాటిని సేవ్ చేయడానికి మళ్ళీ ప్రయత్నం జరుగుతుంది.

journal.window.import.body.history.stopped.default = అది పూర్తి కాకముందే ఆగింది. పూర్తి చేయడానికి ఎగుమతిని మళ్ళీ దిగుమతి చేయండి.

journal.window.import.body.history.time.label = { $month }{ $slot1 }{ $day },{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = మొదలు కాలేదు

journal.window.import.body.label.failed = తీసుకురాలేదు

journal.window.import.body.label.partly.saved = పాక్షికంగా సేవ్ అయింది

journal.window.import.body.label.saved = సేవ్ అయింది

journal.window.import.body.label.stopped = ఆగింది

journal.window.import.body.phase.words.place.sorting.what.it.read = చదివినదాన్ని క్రమబద్ధం చేస్తోంది

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = మునుపటి దిగుమతి వదిలినదాన్ని తనిఖీ చేస్తోంది

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = సేవ్ కానిదాన్ని మళ్ళీ ప్రయత్నిస్తోంది

journal.window.import.body.phase.words.scan.reading.your.export = మీ ఎగుమతిని చదువుతోంది

journal.window.import.body.phase.words.write.saving = సేవ్ చేస్తోంది

journal.window.import.body.status.reason.busy = మరో { $slot1 } దిగుమతి నడుస్తోంది, కాబట్టి ఇది మొదలు కాలేదు.

journal.window.import.body.status.reason.disk.full = మీ జర్నల్ నడిచే కంప్యూటర్ డిస్క్, పూర్తి కాకముందే నిండిపోయింది.

journal.window.import.body.status.reason.export.incomplete = ఈ ఎగుమతి పూర్తి కానట్టు ఉంది, కాబట్టి దానిలో ఏమీ సేవ్ కాలేదు. { $slot1 } నుండి మళ్ళీ ఎగుమతి చేసి, కొత్త కాపీని దిగుమతి చేయండి.

journal.window.import.body.status.reason.export.too.large = ఈ ఎగుమతి విప్పితే 68.7 { $slot1 } కంటే ఎక్కువ అవుతుంది. ఒక దిగుమతి చదివే గరిష్ఠం అది.

journal.window.import.body.status.reason.export.unreadable = ఈ ఎగుమతి చదవలేకపోయింది. { $slot1 } నుండి మళ్ళీ ఎగుమతి చేసి, కొత్త కాపీని దిగుమతి చేయండి.

journal.window.import.body.status.reason.facet = దీనికి ఎంచుకున్న ఫాసెట్ మ్యూట్ అయి ఉంది, లేదా లేదు, కాబట్టి ఏమీ తీసుకురాలేదు.

journal.window.import.body.status.reason.go.ahead = మీ అనుమతి లేదు, కాబట్టి ఏమీ తీసుకురాలేదు.

journal.window.import.body.status.reason.no.room = మీ జర్నల్ నడిచే కంప్యూటర్‌లో దిగుమతి మొదలుపెట్టడానికి ఖాళీ సరిపోలేదు. ఏమీ దిగుమతి కాలేదు. కొంత స్థలం ఖాళీ చేసి ఎగుమతిని మళ్ళీ దిగుమతి చేయండి.

journal.window.import.body.status.reason.not.started = అది మొదలు కాలేదు, కాబట్టి ఏమీ తీసుకురాలేదు.

journal.window.import.body.status.reason.not.this.import = ఈ దిగుమతి ఆ ఎగుమతిని ఉంచలేదు, కాబట్టి ఏమీ తీసుకురాలేదు.

journal.window.import.body.status.reason.other = అది పూర్తి కాకముందే ఆగింది.

journal.window.import.body.status.reason.permission = జర్నల్ ఎగుమతిని తెరవడానికి అనుమతి లేదు.

journal.window.import.body.status.reason.preview.again = ప్రివ్యూ తర్వాత ఫాసెట్, టైమ్‌జోన్, లేదా ఎగుమతి మారింది, కాబట్టి ఏమీ తీసుకురాలేదు. { $slot1 } కార్డు నుండి ఎగుమతిని మళ్ళీ దిగుమతి చేయండి.

journal.window.import.body.status.reason.whole.export = { $slot1 } దిగుమతి ఎప్పుడూ ఎగుమతి అంతా చదువుతుంది, కాబట్టి ఏమీ తీసుకురాలేదు.

journal.window.import.body.status.reason.windows.not.saving = మీ జర్నల్ భాగాలు వరుసగా చాలా సేవ్ కాలేదు, కాబట్టి అది ఆగింది.

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }ఖాళీ చోటు చేసి, ఎగుమతిని మళ్ళీ దిగుమతి చేయండి.

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }పూర్తి చేయడానికి ఎగుమతిని మళ్ళీ దిగుమతి చేయండి.

journal.window.import.body.status.upload.limit.mac = ఈ ఎగుమతి 4.3 { $slot1 } కంటే పెద్దది. ఈ పేజీ అప్‌లోడ్ చేసే గరిష్ఠం అది. బదులుగా, జర్నల్ యాప్‌లోని journal మెనూలో అడ్మిన్ టెర్మినల్ తెరవండి ఎంచుకుని, ఇలా నడపండి: { $slot2 }

journal.window.import.body.status.upload.limit.other = ఈ ఎగుమతి 4.3 { $slot1 } కంటే పెద్దది. ఈ పేజీ అప్‌లోడ్ చేసే గరిష్ఠం అది. బదులుగా, మీ జర్నల్ నడిచే కంప్యూటర్‌లో టెర్మినల్ నుండి ఇలా నడపండి: { $slot2 }

journal.window.import.bulk.keep.file = ఈ ఫైల్ కాపీని ఉంచండి

journal.window.import.bulk.keep.zip = మొత్తం { $slot1 } కాపీని ఉంచండి

journal.window.import.bulk.paused = పాత రోజుల ప్రాసెసింగ్ పాజ్ అయి ఉంది. మీరు కొనసాగించే వరకు ఆ రోజులు వేచి ఉంటాయి.

journal.window.import.bulk.thoughts.zero = 0 ఆలోచనలు

journal.window.import.button.label.check.status = స్థితిని తనిఖీ చేయండి

journal.window.import.button.label.choose.folder = ఫోల్డర్ ఎంచుకోండి

journal.window.import.button.label.next = తర్వాత

journal.window.import.button.label.prev = మునుపటి

journal.window.import.button.label.preview.import = దిగుమతి ప్రివ్యూ

journal.window.import.button.label.validate = తనిఖీ చేయండి

journal.window.import.catalog.empty = "{ $query }" తో దిగుమతి సాధనాలేవీ సరిపోలలేదు.

journal.window.import.catalog.facets.aria = వర్గం వారీగా దిగుమతి సాధనాలను ఫిల్టర్ చేయండి

journal.window.import.catalog.heading = యాప్ లేదా ఎగుమతి నుండి దిగుమతి చేయండి

journal.window.import.catalog.reset = అన్ని దిగుమతి సాధనాలను చూపండి

journal.window.import.catalog.search.aria = దిగుమతి సాధనాలను వెతకండి

journal.window.import.catalog.search.clear = వెతుకులాటను క్లియర్ చేయండి

journal.window.import.catalog.search.placeholder = యాప్‌లు లేదా ఫార్మాట్‌లను వెతకండి…

journal.window.import.column.heading.entries = ఎంట్రీలు

journal.window.import.column.heading.file = ఫైల్

journal.window.import.column.heading.imported.at = దిగుమతి చేసిన తేదీ, సమయం

journal.window.import.column.heading.imported.to = జర్నల్‌లో రోజు

journal.window.import.column.heading.source = మూలం

journal.window.import.column.heading.status = స్థితి

journal.window.import.consent.import.removal.erasenow.erase.now = ఇప్పుడు తుడిచివేయండి

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = గుర్తించిన ఎంటిటీలకు ఈ దిగుమతితో ఉన్న సంబంధం తొలగుతుంది. దీని నుంచి వచ్చిన గొంతు నమూనాలు మీకు తెలిసిన గొంతుల జాబితా నుంచి తొలగిపోతాయి. మీరు చూసుకుంటున్న ఎంటిటీలు ఉంటాయి, మీ జర్నల్ వాటి గురించి రాసింది దీన్ని ఇంకా ప్రస్తావించవచ్చు.

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = గుర్తించిన ఎంటిటీలకు ఈ దిగుమతితో ఉన్న సంబంధం తొలగుతుంది. దీని నుంచి వచ్చిన గొంతు నమూనాలు మీకు తెలిసిన గొంతుల జాబితా నుంచి తొలగిపోతాయి. మీరు చూసుకుంటున్న ఎంటిటీలు తుడిచివేయబడవు, మీ జర్నల్ వాటి గురించి రాసింది దీన్ని ఇంకా ప్రస్తావించవచ్చు.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = గుర్తించిన ఎంటిటీలకు ఈ దిగుమతులతో ఉన్న సంబంధం తొలగుతుంది. వీటి నుంచి వచ్చిన గొంతు నమూనాలు మీకు తెలిసిన గొంతుల జాబితా నుంచి తొలగిపోతాయి. మీరు చూసుకుంటున్న ఎంటిటీలు ఉంటాయి, మీ జర్నల్ వాటి గురించి రాసింది వాటిని ఇంకా ప్రస్తావించవచ్చు.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = గుర్తించిన ఎంటిటీలకు ఈ దిగుమతులతో ఉన్న సంబంధం తొలగుతుంది. వీటి నుంచి వచ్చిన గొంతు నమూనాలు మీకు తెలిసిన గొంతుల జాబితా నుంచి తొలగిపోతాయి. మీరు చూసుకుంటున్న ఎంటిటీలు తుడిచివేయబడవు, మీ జర్నల్ వాటి గురించి రాసింది వాటిని ఇంకా ప్రస్తావించవచ్చు.

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = ఇది దిగుమతి సొంతవాటిని తుడిచివేస్తుంది:

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = ఇది దిగుమతి సొంతవాటిని తరలిస్తుంది:

journal.window.import.consent.import.removal.movetotrash.move.to.trash = ట్రాష్‌కు తరలించండి

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = ఇది ప్రతి దిగుమతి సొంత సెగ్మెంట్‌లను, అది ఉంచిన ఏ అసలు ఫైల్ అయినా, మీ దిగుమతి చరిత్రలో దాని వరుసను తుడిచివేస్తుంది.

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = ఇది ప్రతి దిగుమతి సొంత సెగ్మెంట్‌లను, అది ఉంచిన ఏ అసలు ఫైల్ అయినా, మీ దిగుమతి చరిత్రలో దాని వరుసను తరలిస్తుంది.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = అది ఇప్పుడు మీ జర్నల్‌ను వదిలి వెళ్తుంది, మరియు రీస్టోర్ చేయడం కుదరదు.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = అది ఇప్పుడు మీ జర్నల్‌ను వదిలి ట్రాష్‌లో వేచి ఉంటుంది, తర్వాత తుడిచివేయబడుతుంది. అప్పటి వరకు మీరు దాన్ని రీస్టోర్ చేయవచ్చు.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = అవి ఇప్పుడే మీ జర్నల్ నుంచి తొలగిపోతాయి. వాటిని రీస్టోర్ చేయలేరు.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = అవి ఇప్పుడు మీ జర్నల్‌ను వదిలి ట్రాష్‌లో వేచి ఉంటాయి, తర్వాత తుడిచివేయబడతాయి. అప్పటి వరకు ప్రతిదాన్ని రీస్టోర్ చేయవచ్చు.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = అవి తీసుకువచ్చిన దానిలో కొంత ఉండవచ్చు, ఎందుకంటే మీ జర్నల్‌లో ముందటి దిగుమతి దాన్ని ముందు తీసుకువచ్చింది. అది ఆ దిగుమతితో ఉంటుంది.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = అవి తీసుకువచ్చిన దానిలో కొంత ఉండవచ్చు, తుడిచివేయబడకపోవచ్చు, ఎందుకంటే మీ జర్నల్‌లో ముందటి దిగుమతి దాన్ని ముందు తీసుకువచ్చింది. అది ఆ దిగుమతితో ఉంటుంది.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = అది తీసుకువచ్చిన దానిలో కొంత ఉండవచ్చు, ఎందుకంటే మీ జర్నల్‌లో ముందటి దిగుమతి దాన్ని ముందు తీసుకువచ్చింది. అది ఆ దిగుమతితో ఉంటుంది.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = అది తీసుకువచ్చిన దానిలో కొంత ఉండవచ్చు, తుడిచివేయబడకపోవచ్చు, ఎందుకంటే మీ జర్నల్‌లో ముందటి దిగుమతి దాన్ని ముందు తీసుకువచ్చింది. అది ఆ దిగుమతితో ఉంటుంది.

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = దీని నుంచి ఏర్పడిన కార్యకలాపాలకు ఈ దిగుమతితో ఉన్న సంబంధం ఇప్పుడు తొలగుతుంది. సంబంధిత రోజులు, వారాల రాతలు సెర్చ్‌లో ఇక కనిపించవు. మిగిలిన డేటా ఆధారంగా మీరు ఎంచుకున్న ఆలోచనతో మీ జర్నల్ వాటిని మళ్ళీ రాస్తుంది.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = మీ జర్నల్‌లో మరెక్కడైనా దీని నుండి తయారైన కార్యకలాపాలు, సారాంశాలు, ఎంటిటీలు తుడిచివేయబడవు, దీన్ని ఇంకా ప్రస్తావించవచ్చు.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = మీ జర్నల్‌లో మరెక్కడైనా దీని నుండి తయారైన కార్యకలాపాలు, సారాంశాలు, ఎంటిటీలు అక్కడే ఉంటాయి, దీన్ని ఇంకా ప్రస్తావించవచ్చు.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = మీ జర్నల్‌లో మరెక్కడైనా వాటి నుండి తయారైన కార్యకలాపాలు, సారాంశాలు, ఎంటిటీలు తుడిచివేయబడవు, వాటిని ఇంకా ప్రస్తావించవచ్చు.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = మీ జర్నల్‌లో మరెక్కడైనా వాటి నుండి తయారైన కార్యకలాపాలు, సారాంశాలు, ఎంటిటీలు అక్కడే ఉంటాయి, వాటిని ఇంకా ప్రస్తావించవచ్చు.

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = వీటి నుంచి ఏర్పడిన కార్యకలాపాలకు ఈ దిగుమతులతో ఉన్న సంబంధం ఇప్పుడు తొలగుతుంది. సంబంధిత రోజులు, వారాల రాతలు సెర్చ్‌లో ఇక కనిపించవు. మిగిలిన డేటా ఆధారంగా మీరు ఎంచుకున్న ఆలోచనతో మీ జర్నల్ వాటిని మళ్ళీ రాస్తుంది.

journal.window.import.consent.import.removal.title.delete.this.import = ఈ దిగుమతిని తొలగించాలా?

journal.window.import.consent.import.removal.title.erase.this.import.now = ఈ దిగుమతిని ఇప్పుడే తుడిచివేయాలా?

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = అది తీసుకువచ్చిన అంతా ఉంటుంది, తుడిచివేయబడదు, ఎందుకంటే మీ జర్నల్‌లో ముందటి దిగుమతి దాన్ని ముందు తీసుకువచ్చింది. అది ఆ దిగుమతితో ఉంటుంది.

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = అది తీసుకువచ్చిన అంతా ఉంటుంది, ఎందుకంటే మీ జర్నల్‌లో ముందటి దిగుమతి దాన్ని ముందు తీసుకువచ్చింది. అది ఆ దిగుమతితో ఉంటుంది.

journal.window.import.consent.removal.again.apple.health.erase = ప్రతి Apple Health ఎగుమతి మీ చరిత్ర అంతా ఉంచుతుంది, కాబట్టి ఒకదాన్ని మళ్ళీ దిగుమతి చేయడం ఇది తుడిచివేసినది తిరిగి తెస్తుంది.

journal.window.import.consent.removal.again.apple.health.move = ప్రతి Apple Health ఎగుమతి మీ చరిత్ర అంతా ఉంచుతుంది, కాబట్టి ఒకదాన్ని మళ్ళీ దిగుమతి చేయడం ఇది తొలగించినది తిరిగి తెస్తుంది.

journal.window.import.consent.removal.again.oura.erase = మీరు ఇక్కడ తుడిచివేసిన డేటాను Oura సింక్ వదిలేస్తుంది. దాన్ని తిరిగి పొందడానికి, దిగుమతి చేసిన రోజుల కోసం సింక్ కోరండి.

journal.window.import.consent.removal.again.oura.move = మీరు ఇక్కడ తొలగించిన డేటాను Oura సింక్ వదిలేస్తుంది. దాన్ని తిరిగి పొందడానికి, దిగుమతి చేసిన రోజుల కోసం సింక్ కోరండి.

journal.window.import.consent.removal.again.strava.erase = Strava డౌన్‌లోడ్‌ను మళ్ళీ దిగుమతి చేయడం ఇది తుడిచివేసిన వ్యాయామాలను తిరిగి తెస్తుంది.

journal.window.import.consent.removal.again.strava.move = Strava డౌన్‌లోడ్‌ను మళ్ళీ దిగుమతి చేయడం ఇది తొలగించిన వ్యాయామాలను తిరిగి తెస్తుంది.

journal.window.import.consent.removal.multiple.erase =
    { $quantity ->
        [one] { $import_count } దిగుమతిని ఇప్పుడు తుడిచివేయాలా?
       *[other] { $import_count } దిగుమతులను ఇప్పుడు తుడిచివేయాలా?
    }

journal.window.import.consent.removal.multiple.move =
    { $quantity ->
        [one] { $import_count } దిగుమతిని తొలగించాలా?
       *[other] { $import_count } దిగుమతులను తొలగించాలా?
    }

journal.window.import.consent.removal.storage.total = మొత్తం పరిమాణం: { $storage }

journal.window.import.content.fallback.activity.numbered = కార్యకలాపం { $number }

journal.window.import.content.fallback.audio = ఆడియో దిగుమతి

journal.window.import.content.fallback.conversation.numbered = సంభాషణ { $number }

journal.window.import.content.fallback.conversation.segment = సంభాషణ సెగ్మెంట్

journal.window.import.content.fallback.event.untitled = పేరులేని ఈవెంట్

journal.window.import.content.fallback.image = చిత్రం దిగుమతి

journal.window.import.content.fallback.note = నోట్

journal.window.import.content.month.heading.count =
    { $quantity ->
        [one] { $month } { $year }, { $count } అంశం
       *[other] { $month } { $year }, { $count } అంశాలు
    }

journal.window.import.content.speaker.assistant = అసిస్టెంట్

journal.window.import.content.speaker.human = మనిషి

journal.window.import.content.speaker.unknown = తెలియదు

journal.window.import.content.speaker.you = మీరు

journal.window.import.content.type.audio = ఆడియో

journal.window.import.content.type.conversation = చాట్

journal.window.import.content.type.document = డాక్యుమెంట్

journal.window.import.content.type.event = ఈవెంట్

journal.window.import.content.type.highlight.group = హైలైట్‌లు

journal.window.import.content.type.image = చిత్రం

journal.window.import.content.type.note = నోట్

journal.window.import.content.type.pdf = pdf

journal.window.import.day.one.conflicts = విరుద్ధ వెర్షన్‌లు ఉన్న ఎంట్రీలు

journal.window.import.day.one.damaged = చదవలేకపోయిన జోడింపులు

journal.window.import.day.one.files = ఈ { $slot2 } లోని ఫైళ్లను మీ జర్నల్ చదవలేకపోయింది. కొత్త { $slot1 } ఎగుమతితో ప్రయత్నించండి.

journal.window.import.day.one.future = ఈ రోజు తర్వాతి తేదీ ఉన్న ఎంట్రీలు

journal.window.import.day.one.identity = { $slot1 } ID లేని ఎంట్రీలు

journal.window.import.day.one.invalid = ఈ ఎగుమతిలోని ఎంట్రీలను మీ జర్నల్ చదవలేకపోయింది. కొత్త { $slot1 } ఎగుమతితో ప్రయత్నించండి.

journal.window.import.day.one.matched = మీ జర్నల్‌లో ఇప్పటికే ఉన్న ఎంట్రీలు

journal.window.import.day.one.missing = ఎగుమతిలో లేని జోడింపులు

journal.window.import.day.one.removed = మీరు ఇంతకుముందు తీసివేసిన ఎంట్రీలు

journal.window.import.day.one.saved = { $slot1 } ఎంట్రీని ఎక్కడ సేవ్ చేసిందో మీ జర్నల్ గుర్తించలేకపోయింది.

journal.window.import.day.one.size = ఈ ఎగుమతి చదవడానికి చాలా పెద్దది. చిన్న { $slot1 } ఎగుమతితో ప్రయత్నించండి.

journal.window.import.day.one.unlinked = సరిపోయే ఎంట్రీ లేని ఫైళ్లు

journal.window.import.day.one.unplaced = వాడగల తేదీ లేని ఎంట్రీలు

journal.window.import.day.one.unsupported = మీ జర్నల్ చదవలేని ఫార్మాట్‌లో ఉన్న జోడింపులు

journal.window.import.day.one.verify = ఈ ఎగుమతిలోని జోడింపును మీ జర్నల్ ధృవీకరించలేకపోయింది.

journal.window.import.day.one.version = మీ జర్నల్ ఫార్మాట్ వెర్షన్ 1.0 లో ఉన్న { $slot1 } { $slot2 } ఎగుమతులను చదవగలదు.

journal.window.import.daylio.added =
    { $count ->
        [one] 1 ఎంట్రీ చేరింది.
       *[other] { $count } ఎంట్రీలు చేరాయి.
    }

journal.window.import.daylio.choice.add = { $sample } అనే దాన్ని ప్రత్యేక ఎంట్రీగా చేర్చండి

journal.window.import.daylio.choice.edit = { $sample } అనే దాన్ని ఈ Daylio ఎంట్రీతో అప్‌డేట్ చేయండి

journal.window.import.daylio.choice.include = { $sample } అనే దాన్ని తీసుకురండి

journal.window.import.daylio.choice.keep = { $sample } కోసం మీ జర్నల్‌లో ఇప్పటికే ఉన్న ఎంట్రీని ఉంచండి

journal.window.import.daylio.choice.keep.on = ఈ ఎంట్రీని { $when } వద్దే ఉంచండి

journal.window.import.daylio.choice.move.to = ఈ ఎంట్రీని { $when } సమయానికి తరలించండి

journal.window.import.daylio.choice.omit = { $sample } అనే దాన్ని వదిలేయండి

journal.window.import.daylio.choice.replace = { $sample } అనే దాన్ని ఈ ప్రివ్యూలో చూపిన సమయానికి తరలించండి.

journal.window.import.daylio.conflict = ఆ రోజులు మారాయి. ఏమీ రాయలేదు.

journal.window.import.daylio.days =
    { $count ->
        [one] 1 రోజు.
       *[other] { $count } రోజులు.
    }

journal.window.import.daylio.edited =
    { $count ->
        [one] 1 ఎంట్రీ అప్‌డేట్ అయింది.
       *[other] { $count } ఎంట్రీలు అప్‌డేట్ అయ్యాయి.
    }

journal.window.import.daylio.fold.ask = { $when } రెండుసార్లు వచ్చింది. మీరు ఏది ఉద్దేశించారు?

journal.window.import.daylio.fold.earlier = ముందటిది

journal.window.import.daylio.fold.later = తర్వాతిది

journal.window.import.daylio.interrupted = దిగుమతి పూర్తి కాకముందే ఆగింది. మళ్ళీ ప్రయత్నించడానికి ఫైల్ ఇంకా ఇక్కడే ఉంది.

journal.window.import.daylio.kept = అసలు ఫైల్ మీ జర్నల్‌లో అలాగే ఉంటుంది.

journal.window.import.daylio.moved =
    { $count ->
        [one] 1 ఎంట్రీ తరలింది.
       *[other] { $count } ఎంట్రీలు తరలాయి.
    }

journal.window.import.daylio.page = పేజీ

journal.window.import.daylio.review.add =
    { $count ->
        [one] చేర్చడానికి 1 ఎంట్రీ ఉంది.
       *[other] చేర్చడానికి { $count } ఎంట్రీలు ఉన్నాయి.
    }

journal.window.import.daylio.review.move =
    { $count ->
        [one] తరలించడానికి 1 ఎంట్రీ ఉంది.
       *[other] తరలించడానికి { $count } ఎంట్రీలు ఉన్నాయి.
    }

journal.window.import.daylio.review.omit =
    { $count ->
        [one] వదిలేయడానికి 1 ఎంట్రీ ఉంది.
       *[other] వదిలేయడానికి { $count } ఎంట్రీలు ఉన్నాయి.
    }

journal.window.import.daylio.review.update =
    { $count ->
        [one] అప్‌డేట్ చేయడానికి 1 ఎంట్రీ ఉంది.
       *[other] అప్‌డేట్ చేయడానికి { $count } ఎంట్రీలు ఉన్నాయి.
    }

journal.window.import.daylio.row.date = { $record } ఎంట్రీలోని తేదీని చదవలేకపోయాం.

journal.window.import.daylio.row.fields = { $record } ఎంట్రీలో CSV హెడర్ కంటే భిన్నమైన సంఖ్యలో నిలువు వరుసలు ఉన్నాయి.

journal.window.import.daylio.row.gap = ఎంచుకున్న టైమ్‌జోన్‌లో { $record } ఎంట్రీలోని సమయాన్ని గడియారం దాటివేసింది.

journal.window.import.daylio.row.time = { $record } ఎంట్రీలోని సమయాన్ని చదవలేకపోయాం.

journal.window.import.daylio.selection = మీ దిగుమతి ఎంపికల్లో ఒకటి ఇక అందుబాటులో లేదు. మీ ఎంపికలను సమీక్షించి మళ్ళీ ప్రయత్నించండి.

journal.window.import.daylio.skipped =
    { $count ->
        [one] 1 ఎంట్రీని వదిలేసింది.
       *[other] { $count } ఎంట్రీలను వదిలేసింది.
    }

journal.window.import.daylio.stale = ఈ ప్రివ్యూ ఇక మీ జర్నల్‌తో సరిపోలదు. దిగుమతిని మళ్ళీ సమీక్షించండి.

journal.window.import.daylio.unchanged = కొత్త ఎంట్రీలేవీ చేరలేదు.

journal.window.import.daylio.zone = టైమ్‌జోన్

journal.window.import.daylio.zone.unknown = { $zone } అనే టైమ్‌జోన్ గుర్తు రాలేదు.

journal.window.import.detail.content.attendees = { $quantity ->
        [one] హాజరైన { $count } మంది
       *[other] { $count } మంది హాజరైనవారు
    }

journal.window.import.detail.content.duration.minutes = { $minutes } ని

journal.window.import.detail.content.highlights =
    { $quantity ->
        [one] { $count } హైలైట్
       *[other] { $count } హైలైట్‌లు
    }

journal.window.import.detail.content.messages =
    { $quantity ->
        [one] { $count } సందేశం
       *[other] { $count } సందేశాలు
    }

journal.window.import.detail.content.summary.count =
    { $quantity ->
        [one] { $source_name }, { $count } అంశం
       *[other] { $source_name }, { $count } అంశాలు
    }

journal.window.import.detail.count.entities =
    { $quantity ->
        [one] { $count } ఎంటిటీ
       *[other] { $count } ఎంటిటీలు
    }

journal.window.import.detail.count.entries =
    { $quantity ->
        [one] { $count } ఎంట్రీ
       *[other] { $count } ఎంట్రీలు
    }

journal.window.import.detail.count.files =
    { $quantity ->
        [one] { $count } ఫైల్
       *[other] { $count } ఫైల్‌లు
    }

journal.window.import.detail.duration.completed.day =
    { $quantity ->
        [one] { $count } రోజులో పూర్తయింది
       *[other] { $count } రోజుల్లో పూర్తయింది
    }

journal.window.import.detail.duration.completed.hour =
    { $quantity ->
        [one] { $count } గంటలో పూర్తయింది
       *[other] { $count } గంటల్లో పూర్తయింది
    }

journal.window.import.detail.duration.completed.minute =
    { $quantity ->
        [one] { $count } నిమిషంలో పూర్తయింది
       *[other] { $count } నిమిషాల్లో పూర్తయింది
    }

journal.window.import.detail.duration.completed.short = ఒక నిమిషం లోపు పూర్తయింది

journal.window.import.detail.duration.elapsed.day =
    { $quantity ->
        [one] { $count } రోజు
       *[other] { $count } రోజులు
    }

journal.window.import.detail.duration.elapsed.hour =
    { $quantity ->
        [one] { $count } గంట
       *[other] { $count } గంటలు
    }

journal.window.import.detail.duration.elapsed.minute =
    { $quantity ->
        [one] { $count } నిమిషం
       *[other] { $count } నిమిషాలు
    }

journal.window.import.detail.duration.elapsed.short = ఒక నిమిషం లోపు

journal.window.import.detail.heading.timestamp = దిగుమతి: { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
    [one] ఆర్కైవ్‌లో 1 రోజు శరీర డేటా దాచబడింది, అందుకే ఈ జర్నల్‌లో కూడా అది దాచబడింది.
   *[other] ఆర్కైవ్‌లో { $count } రోజుల శరీర డేటా దాచబడ్డాయి, అందుకే ఈ జర్నల్‌లో కూడా అవి దాచబడ్డాయి.
}

journal.window.import.detail.merge.clock.hours = { $quantity ->
    [one] { $source } నుంచి వచ్చిన 1 గంట డేటా తప్పు సమయంలో కనిపించవచ్చు. ఈ జర్నల్ { $source } కోసం ఉంచిన టైమ్‌జోన్‌లో కాకుండా, వేరే టైమ్‌జోన్‌లో ఆ డేటా సేవ్ అయింది.
   *[other] { $source } నుంచి వచ్చిన { $count } గంటల డేటా తప్పు సమయంలో కనిపించవచ్చు. ఈ జర్నల్ { $source } కోసం ఉంచిన టైమ్‌జోన్‌లో కాకుండా, వేరే టైమ్‌జోన్‌లో ఆ డేటా సేవ్ అయింది.
}

journal.window.import.detail.merge.clock.under.hour = { $source } నుంచి వచ్చిన ఒక గంటలోపు డేటా తప్పు సమయంలో కనిపించవచ్చు. ఈ జర్నల్ { $source } కోసం ఉంచిన టైమ్‌జోన్‌లో కాకుండా, వేరే టైమ్‌జోన్‌లో ఆ డేటా సేవ్ అయింది.

journal.window.import.detail.merge.copied =
    { $quantity ->
        [one] { $count } కాపీ అయింది
       *[other] { $count } కాపీ అయ్యాయి
    }

journal.window.import.detail.merge.errored = { $quantity ->
        [one] { $count } అంశంలో లోపం
       *[other] { $count } అంశాల్లో లోపాలు
    }

journal.window.import.detail.merge.links.left.out =
    { $quantity ->
        [one] { $count } ఎంటిటీ లింక్ మినహాయించబడింది
       *[other] { $count } ఎంటిటీ లింక్‌లు మినహాయించబడ్డాయి
    }

journal.window.import.detail.merge.owner.collision = ఈ జర్నల్ { $journal_owner } కు చెందుతుంది, అది అలాగే ఉంటుంది. దిగుమతి అయిన జర్నల్ తన యజమానిగా { $archive_owner }ను గుర్తించింది. ఆ మరో వ్యక్తి సాధారణ ఎంటిటీగా వచ్చారు.

journal.window.import.detail.merge.owner.collision.staged = ఈ జర్నల్ ఇప్పటికీ { $journal_owner } గారిదే. దిగుమతి చేసిన జర్నల్ { $archive_owner } గారిదని అందులో నమోదై ఉంది. ఆ వ్యక్తి వివరాలు విడిగా నిలిచి ఉన్నాయి; వాటిని ఈ జర్నల్‌లో చేర్చలేదు.

journal.window.import.detail.merge.skipped =
    { $quantity ->
        [one] { $count } దాటవేయబడింది
       *[other] { $count } దాటవేయబడ్డాయి
    }

journal.window.import.detail.merge.staged = { $quantity ->
        [one] { $count } విడిగా నిలిచి ఉంది (చేర్చలేదు)
       *[other] { $count } విడిగా నిలిచి ఉన్నాయి (చేర్చలేదు)
    }

journal.window.import.detail.merge.staged.omitted = { $quantity ->
        [one] మరో { $count } విడిగా నిలిచి ఉంది
       *[other] మరో { $count } విడిగా నిలిచి ఉన్నాయి
    }

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable =
    { $quantity ->
    [one] 1 పేజీని వెలికితీయడం సాధ్యం కాలేదు
   *[other] { $count } పేజీలను వెలికితీయడం సాధ్యం కాలేదు
}

journal.window.import.detail.preview.recordings =
    { $recording_quantity ->
        [one] { $day_quantity ->
            [one] { $days } రోజులో { $recordings } సెగ్మెంట్
           *[other] { $days } రోజుల్లో { $recordings } సెగ్మెంట్
        }
       *[other] { $day_quantity ->
            [one] { $days } రోజులో { $recordings } సెగ్మెంట్‌లు
           *[other] { $days } రోజుల్లో { $recordings } సెగ్మెంట్‌లు
        }
    }

journal.window.import.detail.provenance.importer = { $source_type } దిగుమతి సాధనం

journal.window.import.detail.provenance.processed = { $finished_at } ప్రాసెస్ అయింది

journal.window.import.drop.already.imported = ఇది ఇప్పటికే మీ జర్నల్‌లో ఉంది.

journal.window.import.drop.analyzing = { $filename } ఫైల్‌ను తనిఖీ చేస్తోంది…

journal.window.import.drop.aria = జర్నల్‌లోకి దిగుమతి చేయడానికి ఫైళ్లను డ్రాప్ చేయండి

journal.window.import.drop.choose = ఫైళ్లను ఎంచుకోండి…

journal.window.import.drop.clear = క్లియర్ చేయండి

journal.window.import.drop.confirm.cta = వివరాలను నిర్ధారించండి

journal.window.import.drop.continue.cta = { $source } తో కొనసాగించండి

journal.window.import.drop.error.generic = ఈ ఫైల్‌ను చదవలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = ఫైళ్లను ఇక్కడ డ్రాప్ చేయండి

journal.window.import.drop.open.existing = ఉన్న దిగుమతిని తెరవండి

journal.window.import.drop.override.error = దిగుమతి సాధనాన్ని మార్చలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.import.drop.override.label = తప్పు దిగుమతి సాధనమా?

journal.window.import.drop.override.saving = దిగుమతి సాధనం మారుతోంది…

journal.window.import.drop.paste = టెక్స్ట్ పేస్ట్ చేయండి

journal.window.import.drop.recognized = గుర్తించిన { $source } · { $filename }

journal.window.import.drop.review.cta = దిగుమతి చేసే ముందు సమీక్షించండి

journal.window.import.drop.subtitle = Day One, Google Takeout, ChatGPT, PDF, ఆడియో లేదా చిత్రాలు. మీ జర్నల్ అది ఏమిటో గుర్తిస్తుంది.

journal.window.import.drop.sync.prompt.ics.body = iphone, ipad లేదా android లోని solstone యాప్ నుండి క్యాలెండర్ ఈవెంట్‌లను నిరంతరం తీసుకురావచ్చు, లేదా ఈ ఫైల్‌ను ఒక్కసారి దిగుమతి చేయవచ్చు.

journal.window.import.drop.sync.prompt.ics.heading = క్యాలెండర్ ఈవెంట్‌లను నిరంతరం తీసుకురావాలా, లేదా ఈ ఫైల్‌ను ఒక్కసారి దిగుమతి చేయాలా?

journal.window.import.drop.sync.prompt.ics.once = ఈ ఫైల్‌ను ఒక్కసారి దిగుమతి చేయండి

journal.window.import.drop.sync.prompt.ics.sync = మూలాలలో క్యాలెండర్ చూడండి

journal.window.import.field.label.context = సందర్భం

journal.window.import.field.label.date = తేదీ

journal.window.import.field.label.keep.originals =అసలు ప్రతులను ఉంచండి

journal.window.import.field.label.manifest.filename = మానిఫెస్ట్ ఫైల్ పేరు

journal.window.import.field.label.source = మూలం

journal.window.import.field.label.time.zone.in.recording.filenames = రికార్డింగ్ ఫైళ్ల పేర్లలోని టైమ్‌జోన్

journal.window.import.field.placeholder.e.g.paste.from.notes.app = ఉదాహరణ: నోట్స్ యాప్ నుండి పేస్ట్ చేయండి

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = ఉదాహరణ: rae: joeతో మధ్యాహ్న భోజనం

journal.window.import.field.placeholder.e.g.weekly.planning = ఉదాహరణ: వారపు ప్లానింగ్

journal.window.import.field.placeholder.paste.text.here = ఇక్కడ టెక్స్ట్ పేస్ట్ చేయండి…

journal.window.import.field.placeholder.search.items = అంశాలు వెతకండి…

journal.window.import.guide.apple.health.line1 = మీ { $slot1 } ఎగుమతి తీసుకోండి

journal.window.import.guide.apple.health.line11 = దిగుమతి చేయడానికి ముందు

journal.window.import.guide.apple.health.line13 = ఈ దిగుమతి వ్యాయామాలు, నిద్ర, మైండ్‌ఫుల్ సమయం, గుండె రేటు, ఇతర కొలతలు, అడుగులు, దూరం వంటి రోజువారీ మొత్తాలు, ఆహారం, లక్షణాలు వంటి ఎంట్రీలను చదువుతుంది. ఎగుమతిలో మిగతావి దిగుమతి కావు. దాటవేసిన నమోదు రకాలు సారాంశంలో కనిపిస్తాయి. దిగుమతి అయిన డేటా మీ జర్నల్ ఫోల్డర్‌లో ఉంటుంది. ఫోల్డర్‌తో పాటు అది కాపీ అవుతుంది. ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను మీరు వాడితే అందులోనూ ఉంటుంది. దిగుమతి తర్వాత ఎగుమతి ఫైల్‌ను మాత్రం జర్నల్ ఉంచుకోదు.

journal.window.import.guide.apple.health.line15 = అదే ఎగుమతిని మళ్ళీ దిగుమతి చేస్తే మీరు తొలగించినది మాత్రమే తిరిగి వస్తుంది; కొత్త ఎగుమతి కొత్తవాటిని కూడా చేరుస్తుంది. శరీరం వ్యూలో మీరు దాచిన రోజు దాగి ఉంటుంది.

journal.window.import.guide.apple.health.line3.v2 = మీ iphoneలో **ఆరోగ్యం** యాప్ తెరవండి

journal.window.import.guide.apple.health.line4.v2 = **సారాంశం** నొక్కండి. తర్వాత పైన కుడివైపు మీ ఫోటో లేదా పేరులోని మొదటి అక్షరాలను నొక్కండి

journal.window.import.guide.apple.health.line5.v2 = **ఆరోగ్య డేటా మొత్తాన్ని ఎక్స్‌పోర్ట్ చేయండి** అనే ఎంపికను నొక్కండి, తర్వాత **ఎక్స్‌పోర్ట్**. పెద్ద చరిత్రకు కొంత సేపు పట్టవచ్చు, కాబట్టి అది పూర్తయ్యే వరకు యాప్ తెరిచి ఉంచండి

journal.window.import.guide.apple.health.line6 = { $slot1 }ను మీరు అప్‌లోడ్ చేస్తున్న పరికరానికి పంపండి. macకు { $slot2 } ద్వారా పంపవచ్చు లేదా ఫైల్స్ యాప్‌లో సేవ్ చేసి కాపీ చేయవచ్చు

journal.window.import.guide.apple.health.line7 = దీన్ని ఇక్కడ అప్‌లోడ్ చేయండి

journal.window.import.guide.apple.health.line9 = ఎగుమతి దాదాపు వెంటనే పూర్తయి, ఫైల్ చాలా చిన్నది అయితే, అది పని చేయలేదు. మళ్ళీ ఎగుమతి చేయండి.

journal.window.import.guide.apple.journal.line1 = మీ { $slot1 } ఎగుమతి తీసుకోండి

journal.window.import.guide.apple.journal.line11 = అదే ఎగుమతిని మళ్ళీ దిగుమతి చేస్తే ఇప్పటికే ఉన్న ఎంట్రీలు, ఫోటోలు, రికార్డింగ్‌లు దాటవేస్తుంది; కొత్త ఎగుమతి మారినవి, కొత్తవి చేరుస్తుంది. దిగుమతి తర్వాత ఎగుమతి ఫైల్‌ను మాత్రం జర్నల్ ఉంచుకోదు.

journal.window.import.guide.apple.journal.line3.v2 = మీ iphone లేదా ipad లో **సెట్టింగ్స్** తెరిచి, **యాప్‌లు**, ఆపై **జర్నల్**, తర్వాత **అన్ని జర్నల్ ఎంట్రీలను ఎక్స్‌పోర్ట్ చేయండి** అనే ఎంపికను నొక్కి, { $slot1 } ఫోల్డర్‌ను **ఫైల్స్** యాప్‌లో సేవ్ చేయండి.

journal.window.import.guide.apple.journal.line4.v2 = మీ mac లో **Journal** తెరిచి, **File > Export** ఎంచుకొని, { $slot1 } ఫోల్డర్‌ను సేవ్ చేయండి.

journal.window.import.guide.apple.journal.line5 = ఇక్కడ అప్‌లోడ్ చేయడానికి { $slot1 } ఫోల్డర్‌ను .zipగా కంప్రెస్ చేయండి, లేదా మీ iphone, ipad లేదా macలోని solstone యాప్ ద్వారా ఫోల్డర్‌ను దిగుమతి చేయండి.

journal.window.import.guide.apple.journal.line7 = దిగుమతి చేయడానికి ముందు

journal.window.import.guide.apple.journal.line9 = ఈ దిగుమతి మీ ఎంట్రీలు, ప్రాంప్ట్‌లు, మూడ్‌లు, ప్రదేశాలు, వ్యాయామ కార్డులు, ఫోటోలు, గొంతు రికార్డింగ్‌లను చదువుతుంది. గొంతు రికార్డింగ్‌లు బ్యాక్‌గ్రౌండ్‌లో ట్రాన్స్క్రిప్ట్ అవుతాయి. HEIC ఫోటోలను చేర్చడానికి మీ iphone, ipad లేదా macలోని solstone యాప్ ద్వారా ఫోల్డర్‌ను దిగుమతి చేయండి; అవి మీ జర్నల్‌లోకి వెళ్ళే ముందు అది వాటిని JPEGగా మారుస్తుంది. నేరుగా .zip అప్‌లోడ్ చేస్తే అది HEIC ఫోటోలను మినహాయించి, ఎన్ని మినహాయించిందో చూపిస్తుంది.

journal.window.import.guide.chatgpt.line1 = మీ { $slot1 } చరిత్రను ఎగుమతి చేయండి

journal.window.import.guide.chatgpt.line3 = [{ $slot1 }]({ $slot2 }) తెరవండి

journal.window.import.guide.chatgpt.line4 = కింది ఎడమ మూలలో ఉన్న మీ ప్రొఫైల్ ఐకాన్‌ను క్లిక్ చేయండి

journal.window.import.guide.chatgpt.line5 = { $slot1 } ఎంచుకోండి

journal.window.import.guide.chatgpt.line6 = { $slot1 } కు వెళ్ళండి

journal.window.import.guide.chatgpt.line7 = { $slot1 } క్లిక్ చేయండి

journal.window.import.guide.chatgpt.line8 = మీకు డౌన్‌లోడ్ లింక్‌తో ఈమెయిల్ వస్తుంది. దీనికి కొన్ని నిమిషాలు పట్టవచ్చు

journal.window.import.guide.chatgpt.line9 = ఈమెయిల్ నుండి { $slot1 } ఫైల్‌ను డౌన్‌లోడ్ చేయండి

journal.window.import.guide.claude.line1 = మీ { $slot1 } చరిత్రను ఎగుమతి చేయండి

journal.window.import.guide.claude.line3 = [{ $slot1 }]({ $slot2 }) తెరవండి

journal.window.import.guide.claude.line4 = కింది ఎడమ మూలలో ఉన్న మీ ప్రొఫైల్ ఐకాన్‌ను క్లిక్ చేయండి

journal.window.import.guide.claude.line5 = { $slot1 } ఎంచుకోండి

journal.window.import.guide.claude.line6 = సైడ్‌బార్‌లో { $slot1 } ఎంచుకోండి, తర్వాత { $slot2 } విభాగం వరకు స్క్రోల్ చేయండి

journal.window.import.guide.claude.line7 = { $slot1 } క్లిక్ చేయండి

journal.window.import.guide.claude.line8 = డౌన్‌లోడ్ లింక్‌తో ఒక ఈమెయిల్ వస్తుంది

journal.window.import.guide.claude.line9 = ఈమెయిల్ నుండి { $slot1 } ఫైల్‌ను డౌన్‌లోడ్ చేయండి

journal.window.import.guide.day.one.copy = అసలు ఫైల్ ఉంచుకుంటే మొత్తం { $slot1 } సేవ్ అవుతుంది. మీరు ఎంచుకున్న తేదీలకు బయట ఉన్న ఎంట్రీలు కూడా అందులో ఉంటాయి.

journal.window.import.guide.day.one.export = { $slot1 } లో మీ జర్నల్‌ను { $slot2 } గా ఎగుమతి చేసి, తేవాలనుకున్న మీడియాను చేర్చండి. ఎగుమతి జిప్‌గానే ఉంచండి.

journal.window.import.guide.day.one.review = మీ జర్నల్ { $slot1 } ను తనిఖీ చేశాక, దిగుమతి ఎన్ని రోజులు మారుస్తుందో చూడటానికి తేదీ పరిధిని ఎంచుకోండి.

journal.window.import.guide.daylio.export = { $slot1 } లో { $slot2 }, తర్వాత { $slot3 } తెరిచి, { $slot4 } ఎంచుకోండి.

journal.window.import.guide.daylio.media = ఫోటోలు, గొంతు మెమోలు { $slot1 } లోనే ఉంటాయి. { $slot2 } లో మీ ఎంట్రీలు టెక్స్ట్‌గా వస్తాయి.

journal.window.import.guide.daylio.share = ఫైల్‌ను solstone యాప్‌తో షేర్ చేయండి లేదా ఇక్కడ ఎంచుకోండి.

journal.window.import.guide.daylio.title = మీ { $slot1 } ఎగుమతి తీసుకోండి

journal.window.import.guide.facebook.download = మీ ఫైల్‌లు సిద్ధమైనప్పుడు { $slot1 } మీకు తెలియజేస్తుంది. లింక్‌ల గడువు ముగుస్తుంది కాబట్టి వాటిని త్వరగా డౌన్‌లోడ్ చేయండి.

journal.window.import.guide.facebook.encrypted = ఎండ్-టు-ఎండ్ ఎన్‌క్రిప్ట్ చేసిన { $slot1 } చాట్‌లు వేరే డౌన్‌లోడ్‌లో వస్తాయి. ఈ దిగుమతి ఆ { $slot2 } ను తీసుకురాదు.

journal.window.import.guide.facebook.format = ఫార్మాట్‌గా { $slot1 }, తేదీ పరిధిగా మొత్తం సమయం ఎంచుకోండి. అక్కడ ముందే వేరేవి ఎంచుకుని ఉండవచ్చు.

journal.window.import.guide.facebook.left = మీ జర్నల్ మీ పోస్ట్‌లు, ఆల్బమ్‌లలోని చిత్రాల చిన్న కాపీలను, మీరు ఎంచుకుంటే చాట్‌లలోని చిత్రాల చిన్న కాపీలను ఉంచుతుంది. ఈ దిగుమతి వీడియోలు, { $slot1 } వాయిస్ సందేశాలు లేదా పూర్తి పరిమాణ చిత్రాలను తీసుకురాదు.

journal.window.import.guide.facebook.open = { $slot1 } లో సెట్టింగ్‌లు తెరిచి, మీ సమాచారాన్ని ఎగుమతి చేసే ఎంపిక కోసం చూడండి. దాన్ని మీ పరికరానికి ఎగుమతి చేసేలా ఎంచుకోండి.

journal.window.import.guide.facebook.several = మీకు ఒకటి కంటే ఎక్కువ { $slot1 } ఫైళ్లు వస్తే, మీ పోస్ట్‌లు లేదా చాట్‌లు ఉన్న ఫైల్‌తో ప్రారంభించండి. చిత్రాలు, వీడియోలు మాత్రమే ఉన్న ఫైళ్లను దిగుమతి ప్రారంభించే ముందు దానికి చేర్చవచ్చు.

journal.window.import.guide.facebook.sign.in = దిగుమతి తర్వాత మీ జర్నల్ { $slot1 } ను ఉంచుకోదు. మీరు డౌన్‌లోడ్ చేసినదానిలో సేవ్ అయిన { $slot2 } సైన్ ఇన్ ఉండవచ్చు, కాబట్టి పని పూర్తయ్యాక దాన్ని తొలగించండి.

journal.window.import.guide.gemini.line1 = మీ { $slot1 } చరిత్రను ఎగుమతి చేయండి

journal.window.import.guide.gemini.line10 = సిద్ధమైనప్పుడు { $slot1 } ఫైల్‌ను డౌన్‌లోడ్ చేయండి

journal.window.import.guide.gemini.line3 = [{ $slot1 }]({ $slot2 }) కు వెళ్ళండి

journal.window.import.guide.gemini.line4 = { $slot1 } క్లిక్ చేయండి

journal.window.import.guide.gemini.line5 = కిందకు స్క్రోల్ చేసి { $slot1 } మాత్రమే ఎంచుకోండి

journal.window.import.guide.gemini.line6 = { $slot1 } క్లిక్ చేయండి, తర్వాత { $slot2 } తప్ప అన్నిటి ఎంపిక తీసివేయండి

journal.window.import.guide.gemini.line7 = { $slot1 } క్లిక్ చేసి, కిందకు స్క్రోల్ చేసి { $slot2 } క్లిక్ చేయండి

journal.window.import.guide.gemini.line8 = { $slot1 } ఎంచుకోండి, ఫైల్ రకం { $slot2 }, మీకు కావలసిన పరిమాణం

journal.window.import.guide.gemini.line9 = { $slot1 } క్లిక్ చేయండి. మీ చరిత్రను బట్టి దీనికి నిమిషాల నుండి గంటలు పట్టవచ్చు

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = సైడ్‌బార్‌లో ఎగుమతి చేయాలనుకున్న క్యాలెండర్ ఎంచుకోండి

journal.window.import.guide.ics.line11 = { $slot1 } కు వెళ్ళండి

journal.window.import.guide.ics.line12 = { $slot1 } ఫైల్‌ను సేవ్ చేయండి

journal.window.import.guide.ics.line13 = దీన్ని ఇక్కడ అప్‌లోడ్ చేయండి

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = [{ $slot1 } క్యాలెండర్]({ $slot2 }) తెరవండి

journal.window.import.guide.ics.line18 = { $slot1 } కు వెళ్ళండి

journal.window.import.guide.ics.line19 = { $slot1 } ఎంచుకోండి

journal.window.import.guide.ics.line20 = { $slot1 } కింద క్యాలెండర్ ఎంచుకుని { $slot2 } ఎంచుకోండి

journal.window.import.guide.ics.line21 = డౌన్‌లోడ్ చేయడానికి { $slot1 } లింక్ క్లిక్ చేయండి

journal.window.import.guide.ics.line22 = { $slot1 } ఫైల్‌ను ఇక్కడ అప్‌లోడ్ చేయండి

journal.window.import.guide.ics.line3 = [{ $slot1 } సెట్టింగ్‌లు]({ $slot2 }) తెరవండి

journal.window.import.guide.ics.line4 = { $slot1 } క్లిక్ చేయండి. ఇది ప్రతి క్యాలెండర్‌కు { $slot3 } ఫైల్‌లు ఉన్న { $slot2 } ఫైల్‌ను డౌన్‌లోడ్ చేస్తుంది

journal.window.import.guide.ics.line5 = { $slot1 } ఫైల్‌ను ఇక్కడ అప్‌లోడ్ చేయండి

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = మీ Macలో { $slot1 } యాప్ తెరవండి

journal.window.import.guide.journal.archive.line1 = జర్నల్‌ను తరలించడం

journal.window.import.guide.journal.archive.line3 = తరలించాలనుకున్న జర్నల్‌లో దాని దిగుమతి స్క్రీన్ తెరవండి.

journal.window.import.guide.journal.archive.line4 = { $slot1 } ఎంచుకుని { $slot2 } ఎంచుకోండి.

journal.window.import.guide.journal.archive.line5 = డౌన్‌లోడ్ అయిన { $slot1 } ఈ జర్నల్‌కు తీసుకురండి.

journal.window.import.guide.journal.archive.line6 = { $slot1 } ను ఇక్కడ అప్‌లోడ్ చేయండి, అందులోని రోజులు సరిచూడటానికి { $slot2 } ఎంచుకోండి, తర్వాత దాన్ని జత చేయడానికి { $slot3 } ఎంచుకోండి.

journal.window.import.guide.journal.archive.line8 = మరో జర్నల్ మరో కంప్యూటర్‌లో ఉంటే, ముందు ఆ జర్నల్ దిగుమతి స్క్రీన్ నుండి దాని { $slot1 } డౌన్‌లోడ్ చేయండి, తర్వాత ఇక్కడ అప్‌లోడ్ చేయండి.

journal.window.import.guide.journal.archive.v2.heading = మరో జర్నల్ ఎగుమతిని జత చేయండి

journal.window.import.guide.journal.archive.v2.intro = జత చేయడం ఈ జర్నల్‌కు చేర్చుతుంది. దేనినీ వెనక్కి తీసుకెళ్ళలేదు.

journal.window.import.guide.journal.archive.v2.note = .zip మీ జర్నల్‌ను చదవగల కాపీ. జత పూర్తయ్యాక మీ డౌన్‌లోడ్‌ల నుండి దాన్ని తీసివేయండి.

journal.window.import.guide.journal.archive.v2.step1 = పూర్తి .zip కాపీని సిద్ధం చేయడానికి మరో జర్నల్‌లో ఎగుమతి తెరవండి.

journal.window.import.guide.journal.archive.v2.step2 = ఆ .zip ఫైల్‌ను ఈ కంప్యూటర్‌కు తెచ్చి, కింద అప్‌లోడ్ చేయండి.

journal.window.import.guide.journal.archive.v2.step3 = దానిలో ఏముందో సరిచూడటానికి ప్రివ్యూ ఎంచుకోండి. ఆపై ఈ జర్నల్‌లో జత చేయడానికి నిర్ధారించండి.

journal.window.import.guide.linkedin.also = ఈ దిగుమతి మీ వ్యాసాలు, సిఫార్సులు, ప్రొఫైల్‌తో పాటు మీరు సందేశాలు రాసిన చాట్‌లను కూడా తీసుకువస్తుంది.

journal.window.import.guide.linkedin.choose = పెద్ద డేటా ఆర్కైవ్‌ను ఎంచుకుని, దాన్ని అభ్యర్థించండి. చిన్న ఎంపికల్లో మీ పోస్ట్‌లు, వ్యాఖ్యలు, ప్రతిస్పందనలు ఉండవు.

journal.window.import.guide.linkedin.discard = దిగుమతి తర్వాత మీ జర్నల్ { $slot1 } ను ఉంచుకోదు. మీరు డౌన్‌లోడ్ చేసినదానిలో మీ సందేశాలు, ఖాతా వివరాలు ఇంకా ఉండవచ్చు, కాబట్టి పని పూర్తయ్యాక దాన్ని తొలగించండి.

journal.window.import.guide.linkedin.download = ఆ ఈమెయిల్ వచ్చాక { $slot1 } ను త్వరగా డౌన్‌లోడ్ చేయండి. 72 గంటల తర్వాత లింక్ పనిచేయదు.

journal.window.import.guide.linkedin.left = ఇది చిత్రాలు, వీడియోలు లేదా సందేశాల్లో పంపిన ఫైల్‌లను తీసుకురాదు.

journal.window.import.guide.linkedin.open = కంప్యూటర్‌లో, { $slot1 } లో డేటా గోప్యత సెట్టింగ్‌లు తెరిచి, మీ డేటా కాపీని పొందే ఎంపిక కోసం చూడండి.

journal.window.import.guide.linkedin.wait = { $slot1 } కొన్ని నిమిషాల్లో ఒక ఈమెయిల్‌ను, రెండు రోజుల తర్వాత వరకు మరొకదాన్ని పంపవచ్చు. రెండో దాని కోసం వేచి ఉండండి, అందులో అన్నీ ఉంటాయి.

journal.window.import.guide.mem.open = కంప్యూటర్‌లో { $slot1 } లో సెట్టింగ్‌లు తెరిచి, "{ $slot2 }" ఎంచుకుని, తర్వాత "{ $slot3 }" ఎంచుకోండి.

journal.window.import.guide.mem.choose = "{ $slot1 }" ఎంచుకుని ఎగుమతిని ప్రారంభించండి.

journal.window.import.guide.mem.download = సిద్ధమయ్యాక { $slot1 } ను డౌన్‌లోడ్ చేసి, ఉన్నది ఉన్నట్లుగా తీసుకురండి. దాన్ని అన్‌జిప్ చేయవద్దు.

journal.window.import.guide.mem.also = ప్రతి నోట్ మీరు దాన్ని { $slot1 } లో సృష్టించిన రోజుకు, దాని సేకరణల పేర్లతో పాటు చేరుతుంది. దాని చిత్రాలు కూడా అదే రోజుకు చేరతాయి. మీటింగ్ ట్రాన్స్‌క్రిప్ట్ నోట్‌లో ఉన్నప్పుడు లేదా నోట్ లింక్ చేసిన టెక్స్ట్ ఫైల్‌లో ఉన్నప్పుడు వస్తుంది.

journal.window.import.guide.mem.left = రికార్డింగ్‌లు, PDFలు, ఇతర ఫైల్‌లు ఇంకా రావు. మీ రికార్డింగ్‌లను ఉంచుకోవడానికి, ఆడియో రికార్డింగ్‌లను ఎంచుకుని రెండో ఎగుమతి చేసి, ఆ { $slot1 } ను దాచుకోండి.

journal.window.import.guide.mem.discard = దిగుమతి తర్వాత మీ జర్నల్ తన { $slot1 } కాపీని తొలగిస్తుంది. మీరు డౌన్‌లోడ్ చేసినదాన్ని ఉంచుకోండి. { $slot2 } 2027 జనవరి 15న మూసివేయబడుతుంది, ఆ తర్వాత మీరు మళ్లీ ఎగుమతి చేయలేరు.

journal.window.import.guide.step.number = దశ { $step_number }

journal.window.import.guide.strava.line1 = మీ { $slot1 } డౌన్‌లోడ్ తీసుకోండి

journal.window.import.guide.strava.line10 = డౌన్‌లోడ్ పెద్దది కావచ్చు, ఎందుకంటే అందులో మీ ఫోటోలు, ఇతర వివరాలు కూడా ఉంటాయి. ఈ దిగుమతి దాని లోపల మీ వ్యాయామాల జాబితా మాత్రమే తెరుస్తుంది, { $slot1 }. మిగతాది అప్‌లోడ్ చేయకూడదనుకుంటే, దాన్ని అన్‌జిప్ చేసి ఆ ఫైల్‌ను మాత్రమే అప్‌లోడ్ చేయండి.

journal.window.import.guide.strava.line12 = దిగుమతి చేయడానికి ముందు

journal.window.import.guide.strava.line14 = ఈ వ్యాయామాలు మీ జర్నల్ ఫోల్డర్‌లో ఉంటాయి. ఫోల్డర్‌తో పాటు అవీ కాపీ అవుతాయి. ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను మీరు వాడితే అందులోనూ ఉంటాయి. దిగుమతి తర్వాత { $slot1 } నుంచి డౌన్‌లోడ్ చేసిన ఫైల్‌ను మాత్రం జర్నల్ ఉంచుకోదు.

journal.window.import.guide.strava.line3 = కంప్యూటర్‌లో strava.com లో సైన్ ఇన్ చేయండి. { $slot1 } డౌన్‌లోడ్‌ను తన వెబ్‌సైట్‌లో మాత్రమే ఇస్తుంది, యాప్‌లో కాదు

journal.window.import.guide.strava.line4 = పైన కుడివైపు మీ పేరు మీద కర్సర్ ఉంచి { $slot1 } ఎంచుకోండి

journal.window.import.guide.strava.line5 = { $slot1 } ఎంచుకోండి, తర్వాత { $slot3 } కింద { $slot2 }

journal.window.import.guide.strava.line6 = { $slot1 } ఎంచుకోండి

journal.window.import.guide.strava.line7 = { $slot1 } మీకు లింక్ ఈమెయిల్ చేస్తుంది. దీనికి కొన్ని గంటలు పట్టవచ్చు. { $slot2 } ఫైల్‌ను డౌన్‌లోడ్ చేయండి

journal.window.import.guide.strava.line8 = దీన్ని ఇక్కడ అప్‌లోడ్ చేయండి

journal.window.import.handoff.busy = యాప్ ఇంకా ఫైళ్లు చేరుస్తోంది. కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.import.handoff.cancelled = ఫైళ్లు ఎంచుకోలేదు

journal.window.import.handoff.date = తేదీ ఎంచుకోండి, లేదా మీ జర్నల్ ఎంచుకోవడానికి ఖాళీగా ఉంచండి.

journal.window.import.handoff.delivered = { $name } మీ జర్నల్‌కు చేరింది

journal.window.import.handoff.device = { $device } నుండి

journal.window.import.handoff.health.expiry = మీ జర్నల్ వేచి ఉన్న కాపీని తీసివేసే ముందు, ఒక గంటలోపు ఈ ఎగుమతిని సమీక్షించండి.

journal.window.import.handoff.health.review = Apple Health దిగుమతి సమీక్షించండి

journal.window.import.handoff.health.unavailable = ఈ ఎగుమతి తెరవలేకపోయింది. సమీక్షించడానికి దాన్ని మళ్ళీ ఎంచుకోండి.

journal.window.import.handoff.notebook = నోట్‌బుక్ పేరు (ఐచ్ఛికం)

journal.window.import.handoff.origin.android = android కోసం solstone యాప్ నుండి

journal.window.import.handoff.origin.browser = మీ బ్రౌజర్ నుండి

journal.window.import.handoff.origin.cli = కమాండ్ లైన్ నుండి

journal.window.import.handoff.origin.desktop = ఒక కంప్యూటర్ నుండి

journal.window.import.handoff.origin.ios = iphone, ipad కోసం solstone యాప్ నుండి

journal.window.import.handoff.origin.linux = linux కోసం solstone యాప్ నుండి

journal.window.import.handoff.origin.macos = mac కోసం solstone యాప్ నుండి

journal.window.import.handoff.origin.mobile = ఒక మొబైల్ పరికరం నుండి

journal.window.import.handoff.origin.windows = windows కోసం solstone యాప్ నుండి

journal.window.import.handoff.refused = యాప్ ఈ ఫైల్‌ను చేర్చలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.import.handoff.sending = { $name } పంపుతోంది

journal.window.import.handoff.waiting = { $name } పంపడానికి వేచి ఉంది

journal.window.import.history.archive.left.out = { $quantity ->
        [one] { $count } ఆర్కైవ్ అంశాన్ని వదిలేసింది
       *[other] { $count } ఆర్కైవ్ అంశాలను వదిలేసింది
    }

journal.window.import.history.archive.processing =
    { $quantity ->
        [one] { $count } ప్రాసెస్ కావడానికి వేచి ఉంది
       *[other] { $count } ప్రాసెస్ కావడానికి వేచి ఉన్నాయి
    }

journal.window.import.history.archive.rejected =
    { $quantity ->
        [one] { $count } భాగం తిరస్కరించబడింది
       *[other] { $count } భాగాలు తిరస్కరించబడ్డాయి
    }

journal.window.import.history.archive.remaining =
    { $quantity ->
        [one] { $count } సేవ్ కావడానికి మిగిలింది
       *[other] { $count } సేవ్ కావడానికి మిగిలాయి
    }

journal.window.import.history.archive.saved =
    { $quantity ->
        [one] { $count } భాగం సేవ్ అయింది
       *[other] { $count } భాగాలు సేవ్ అయ్యాయి
    }

journal.window.import.history.archive.unavailable =
    { $quantity ->
        [one] { $count } అందుబాటులో లేదు
       *[other] { $count } అందుబాటులో లేవు
    }

journal.window.import.history.count.entries.unknown = { $import_quantity ->
    [one] { $imports } దిగుమతి, సంఖ్య అందుబాటులో లేదు.
   *[other] { $imports } దిగుమతులు, సంఖ్య అందుబాటులో లేదు.
}

journal.window.import.history.count.summary =
    { $import_quantity ->
        [one] { $entry_quantity ->
            [one] { $imports } దిగుమతి, { $entries } ఎంట్రీ.
           *[other] { $imports } దిగుమతి, { $entries } ఎంట్రీలు.
        }
       *[other] { $entry_quantity ->
            [one] { $imports } దిగుమతులు, { $entries } ఎంట్రీ.
           *[other] { $imports } దిగుమతులు, { $entries } ఎంట్రీలు.
        }
    }

journal.window.import.history.load.more.count = { $total_quantity ->
        [one] { $shown_quantity ->
            [one] ఇంకా లోడ్ చేయండి (మొత్తం { $total_count }లో { $shown_count } కనిపిస్తున్నాయి)
           *[other] ఇంకా లోడ్ చేయండి (మొత్తం { $total_count }లో { $shown_count } కనిపిస్తున్నాయి)
        }
       *[other] { $shown_quantity ->
            [one] ఇంకా లోడ్ చేయండి (మొత్తం { $total_count }లో { $shown_count } కనిపిస్తున్నాయి)
           *[other] ఇంకా లోడ్ చేయండి (మొత్తం { $total_count }లో { $shown_count } కనిపిస్తున్నాయి)
        }
    }

journal.window.import.history.stalled.import = ఇరుక్కుంది: 10 నిమిషాలుగా అప్‌డేట్‌లు లేవు. దిగుమతి ఐడీ: { $import_id }.

journal.window.import.import.delete.copy.back.back = వెనుకకు

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = తీసుకువచ్చిన శరీర డేటా

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = ఇది ఇప్పటికే తరలుతోంది లేదా తుడిచివేయబడుతోంది. ఒక నిమిషం తర్వాత మళ్ళీ లోడ్ చేసి చూడండి.

journal.window.import.import.delete.copy.cancel.cancel = రద్దు చేయండి

journal.window.import.import.delete.copy.delete.delete = తొలగించండి

journal.window.import.import.delete.copy.done.done = పూర్తి

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = ఇది ఇంకా దిగుమతి అవుతోంది, కాబట్టి తుడిచివేయబడలేదు. అది పూర్తయిన తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = ఇది తుడిచివేయబడలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = శరీరం వ్యూలో మీరు దాచిన రోజు మళ్ళీ దిగుమతి చేసినా సింక్ చేసినా దాగి ఉంటుంది.

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = ఇది ఇంకా దిగుమతి అవుతోంది, కాబట్టి తరలించబడలేదు. అది పూర్తయిన తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = ఇది ఇప్పటికే మీ జర్నల్‌లోకి తిరిగి వచ్చి ఉండవచ్చు. సరిచూడటానికి మళ్ళీ లోడ్ చేయండి.

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = ఇది ఇప్పటికే తుడిచివేయబడి ఉండవచ్చు. సరిచూడటానికి మళ్ళీ లోడ్ చేయండి.

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = ఇది ఇప్పటికే ట్రాష్‌లో ఉండవచ్చు. సరిచూడటానికి మళ్ళీ లోడ్ చేయండి.

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = అది మీ జర్నల్‌లో తిరిగి ఉంది.

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = అది ట్రాష్‌లో ఉంది. అక్కడి నుండి మళ్ళీ ప్రయత్నించవచ్చు.

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = అది ఇంకా ట్రాష్‌లో ఉంది. అక్కడి నుండి మళ్ళీ ప్రయత్నించవచ్చు.

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = అది ఇంకా మీ జర్నల్‌లో ఉంది.

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = అవి ఇప్పటికే మీ జర్నల్‌లోకి తిరిగి వచ్చి ఉండవచ్చు. సరిచూడడానికి మళ్ళీ లోడ్ చేయండి.

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = అవి ఇప్పటికే తుడిచివేయబడి ఉండవచ్చు. సరిచూడడానికి మళ్ళీ లోడ్ చేయండి.

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = అవి ఇప్పటికే ట్రాష్‌లో ఉండవచ్చు. సరిచూడడానికి మళ్ళీ లోడ్ చేయండి.

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = అవి మీ జర్నల్‌లోకి తిరిగి వచ్చాయి.

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = అవి ఇంకా ట్రాష్‌లో ఉన్నాయి. అక్కడి నుండి మళ్ళీ ప్రయత్నించవచ్చు.

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = ఈ దిగుమతిలోని సెగ్మెంట్‌లు ఏవైనా విడిగా ట్రాష్‌లో ఉంటే, అవీ దీనితో పాటు తుడిచివేయబడతాయి.

journal.window.import.import.delete.copy.opentrash.open.trash = ట్రాష్ తెరవండి

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = అది ఉంచిన ఏ అసలు ఫైల్ అయినా

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = ఇది తరలించబడలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.import.import.delete.copy.recover.recover = రీస్టోర్ చేయండి

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = మీ దిగుమతి చరిత్రలో దాని వరుస

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = తీసుకువచ్చిన సెగ్మెంట్‌లు

journal.window.import.import.delete.copy.select.select = ఎంచుకోండి

journal.window.import.import.delete.copy.selectall.select.all = అన్నీ ఎంచుకోండి

journal.window.import.import.delete.copy.title.couldn.t.erase.those = వాటిని తుడిచివేయలేకపోయింది

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = దాన్ని ట్రాష్‌కు తరలించలేకపోయింది

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = వాటిని ట్రాష్‌కు తరలించలేకపోయింది

journal.window.import.import.delete.copy.title.couldn.t.recover.those = వాటిని రీస్టోర్ చేయలేకపోయింది

journal.window.import.import.delete.copy.title.moved.to.the.trash = ట్రాష్‌కు తరలించబడింది

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = మీ జర్నల్ సమాధానం ఇవ్వలేదు

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = తీసుకువచ్చిన వ్యాయామాలు

journal.window.import.import.source.names.audio.archive.audio.archive = ఆడియో ఆర్కైవ్

journal.window.import.import.source.names.audio.audio.folder = ఆడియో ఫోల్డర్

journal.window.import.import.source.names.document.document = డాక్యుమెంట్

journal.window.import.import.source.names.ics.calendar = క్యాలెండర్

journal.window.import.import.source.names.image.image = చిత్రం

journal.window.import.import.source.names.journal.archive.journal = జర్నల్

journal.window.import.import.source.names.quick.quick.import = త్వరిత దిగుమతి

journal.window.import.import.source.names.recording.meeting.audio = సమావేశ ఆడియో

journal.window.import.import.source.names.text.text = వచనం

journal.window.import.import.view.choose.the.time.zone.in.the = రికార్డింగ్ ఫైల్ పేర్లలోని టైమ్‌జోన్ ఎంచుకోండి, లేదా మానిఫెస్ట్ ఫైల్ పేరు ఇవ్వండి.

journal.window.import.import.view.could.not.read.the.archive.size = ఆర్కైవ్ పరిమాణం చదవలేకపోయింది

journal.window.import.import.view.could.not.read.the.import.size = దిగుమతి పరిమాణం చదవలేకపోయింది

journal.window.import.import.view.import.failed = దిగుమతి విఫలమైంది

journal.window.import.import.view.import.status.unavailable = దిగుమతి స్థితి అందుబాటులో లేదు

journal.window.import.import.view.import.unconfirmed = దిగుమతి నిర్ధారించబడలేదు

journal.window.import.import.view.nothing.new = కొత్తది ఏమీ లేదు

journal.window.import.import.view.path.not.found = పాత్ దొరకలేదు

journal.window.import.import.view.please.enter.the.path.to.your = దయచేసి మీ ఫోల్డర్ పాత్ ఇవ్వండి.

journal.window.import.import.view.please.select.a.file.to.import = దయచేసి జర్నల్‌లోకి దిగుమతి చేయడానికి ఫైల్ ఎంచుకోండి.

journal.window.import.import.view.recordings.saved = దిగుమతి సేవ్ అయింది

journal.window.import.import.view.recordings.saved.processing.continues = రికార్డింగ్‌లు సేవ్ అయ్యాయి; ప్రాసెసింగ్ కొనసాగుతోంది

journal.window.import.import.view.validation.failed = తనిఖీ విఫలమైంది

journal.window.import.journal.archive.confirm.action = జర్నల్‌లో జత చేయండి

journal.window.import.journal.archive.confirm.body.days =
    { $days_quantity ->
        [one] ఈ జర్నల్‌కు { $days } రోజు, వ్యక్తులు, ఫాసెట్‌లు, దిగుమతులు చేర్చబడతాయి. ఈ జతను అన్‌డూ చేయలేరు, ఒకే దిగుమతిగా తీసివేయలేరు. ఈ జర్నల్ సెట్టింగ్‌లు, కనెక్షన్‌లు, బ్యాకప్ అలాగే ఉంటాయి.
       *[other] ఈ జర్నల్‌కు { $days } రోజులు, వ్యక్తులు, ఫాసెట్‌లు, దిగుమతులు చేర్చబడతాయి. ఈ జతను అన్‌డూ చేయలేరు, ఒకే దిగుమతిగా తీసివేయలేరు. ఈ జర్నల్ సెట్టింగ్‌లు, కనెక్షన్‌లు, బ్యాకప్ అలాగే ఉంటాయి.
    }

journal.window.import.journal.archive.confirm.body.generic = ఈ జర్నల్‌కు రోజులు, వ్యక్తులు, ఫాసెట్‌లు, దిగుమతులు చేర్చబడతాయి. ఈ జతను అన్‌డూ చేయలేరు, ఒకే దిగుమతిగా తీసివేయలేరు. ఈ జర్నల్ సెట్టింగ్‌లు, కనెక్షన్‌లు, బ్యాకప్ అలాగే ఉంటాయి.

journal.window.import.journal.archive.confirm.cancel = వేరుగా ఉంచండి

journal.window.import.journal.archive.confirm.title = ఈ ఎగుమతిని మీ జర్నల్‌లో జత చేయాలా?

journal.window.import.journal.archive.start.merge = జత చేయడం ప్రారంభించండి

journal.window.import.keep.description = Google Takeout ఎగుమతి నుండి మీ Google Keep నోట్‌లు, చెక్‌లిస్ట్‌లు, జోడింపులు, Blogger బ్లాగ్‌లను తీసుకురండి

journal.window.import.keep.guide = Google Takeoutలో Keep, Blogger లేదా రెండింటినీ ఎంచుకొని ZIP గా ఎగుమతి చేయండి. ఏవి వస్తాయో సమీక్షించడానికి ఆ ZIP ఫైల్‌ను ఇక్కడ ఎంచుకోండి. Keep నోట్‌ల విషయంలో, జోడింపుల కాపీలు ఉంచాలో వద్దో కూడా మీరు ఎంచుకోవచ్చు.

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = మీ Google Takeout ZIP ఎంచుకోండి

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.link.label.back.to.imports = ← దిగుమతులకు తిరిగి వెళ్ళండి

journal.window.import.link.label.back.to.sources = ← మూలాలకు తిరిగి వెళ్ళండి

journal.window.import.link.label.browse.by.kind = రకం వారీగా చూడండి

journal.window.import.link.label.browse.what.was.imported = దిగుమతి అయినది బ్రౌజ్ చేయండి →

journal.window.import.link.label.choose.a.source = మూలం ఎంచుకోండి →

journal.window.import.link.label.download.this.journal = ఈ జర్నల్‌ను డౌన్‌లోడ్ చేయండి

journal.window.import.link.label.import.another.source = మరో మూలం దిగుమతి చేయండి

journal.window.import.link.label.open.export = ఎగుమతి తెరవండి

journal.window.import.link.label.see.it.in.the.body.app = శరీరం వ్యూలో చూడండి →

journal.window.import.link.label.see.when.your.devices.last.added.something = మీ పరికరాలు చివరిసారి ఏదైనా చేర్చినప్పుడు చూడండి →

journal.window.import.link.label.view.imported.content = దిగుమతి అయిన కంటెంట్ చూడండి

journal.window.import.option.label.all.months = అన్ని నెలలు

journal.window.import.option.label.all.sources = అన్ని మూలాలు

journal.window.import.option.label.choose.a.time.zone = టైమ్‌జోన్ ఎంచుకోండి

journal.window.import.owner.desc.import.from.any.source.above = పైన ఉన్న ఏ మూలం నుండైనా దిగుమతి చేయండి.

journal.window.import.owner.heading.couldn.t.load.your.import.history = మీ దిగుమతి చరిత్ర లోడ్ కాలేదు

journal.window.import.owner.heading.no.imports.match.this.filter = ఈ ఫిల్టర్‌కు సరిపోయే దిగుమతులు లేవు

journal.window.import.owner.heading.no.imports.yet = ఇంకా దిగుమతులు లేవు

journal.window.import.owner.message.check.your.import.history.before.trying = మళ్ళీ ప్రయత్నించడానికి ముందు మీ దిగుమతి చరిత్ర సరిచూడండి.

journal.window.import.owner.title.upload.interrupted = అప్‌లోడ్‌కు అంతరాయం

journal.window.import.ox.detail.add.zip.adding = ఆ { $slot1 } లోని చిత్రాలను చేరుస్తోంది…

journal.window.import.ox.detail.add.zip.button = మరో { $slot1 } ను చేర్చండి

journal.window.import.ox.detail.add.zip.done = మీరు ఈ దిగుమతికి చిత్రాల { $slot1 } ను చేర్చారు.

journal.window.import.ox.detail.add.zip.hint = { $slot2 } ఒక ఎగుమతిని అనేక { $slot1 } లుగా విభజించవచ్చు. చిత్రాలు, వీడియోలు మాత్రమే ఉన్నవాటిని దిగుమతి ప్రారంభించే ముందు ఇక్కడ చేర్చండి.

journal.window.import.ox.detail.back.to.imports = దిగుమతులకు తిరిగి వెళ్ళండి

journal.window.import.ox.detail.checking = { $name } లోపల ఏముందో తనిఖీ చేస్తోంది…

journal.window.import.ox.detail.context.hint = తర్వాత సులభంగా వెతికేలా, ఇది ఏమిటో చెప్పే ఒక చిన్న గమనిక

journal.window.import.ox.detail.context.label = సందర్భం (ఐచ్ఛికం)

journal.window.import.ox.detail.discard.body = ఇది మీ జర్నల్‌లో వేచి ఉన్న ఫైల్‌ను తీసివేస్తుంది. ఇంకా ఏమీ దిగుమతి కాలేదు.

journal.window.import.ox.detail.discard.button = వేచి ఉన్న కాపీని విస్మరించండి

journal.window.import.ox.detail.discard.cancel = రద్దు చేయండి

journal.window.import.ox.detail.discard.confirm = విస్మరించండి

journal.window.import.ox.detail.discard.title = ఈ వేచి ఉన్న కాపీని విస్మరించాలా?

journal.window.import.ox.detail.expired.badge = గడువు అయింది

journal.window.import.ox.detail.expired.body = గంటలోపు దిగుమతి మొదలు కాలేదు. అందుకే వేచి ఉన్న కాపీ తీసివేయబడింది.

journal.window.import.ox.detail.expired.recovery = solstone యాప్ నుండి చేర్చి ఉంటే, మళ్ళీ పంపడానికి అక్కడ దిగుమతి తెరవండి, లేదా ఫైల్ మళ్ళీ ఎంచుకోవడానికి దిగుమతులకు వెనుకకు వెళ్ళండి.

journal.window.import.ox.detail.expiry.note = దిగుమతి మొదలుపెట్టకుండా వెళ్తే, గంట తర్వాత మీ జర్నల్ వేచి ఉన్న కాపీని తీసివేస్తుంది.

journal.window.import.ox.detail.facet.label = ఇవి ఏ ఫాసెట్‌లోకి వెళ్ళాలి?

journal.window.import.ox.detail.found.heading = మీ జర్నల్ కనుగొన్నది

journal.window.import.ox.detail.keep.originals.hint = ఈ దిగుమతికి, ఇకపై చేసే ఈ రకం దిగుమతులకు వర్తిస్తుంది. ఇది ఆఫ్‌లో ఉంటే, అప్‌లోడ్ చేసిన కాపీలను చదివిన తర్వాత మీ జర్నల్ నుంచి తీసేస్తుంది. మునుపటి దిగుమతులు అలాగే ఉంటాయి.

journal.window.import.ox.detail.no.facet = ఫాసెట్ లేదు

journal.window.import.ox.detail.nothing.new = ఈ ఫైల్‌లో దిగుమతి చేయడానికి కొత్తది ఏమీ లేదు.

journal.window.import.ox.detail.space.available = సుమారు { $need } అవసరం · మీ జర్నల్ ఉన్న చోట { $free } ఖాళీ ఉంది

journal.window.import.ox.detail.space.insufficient = దిగుమతి చేయడానికి మీ జర్నల్ ఉన్న చోట ఖాళీ సరిపోదు. అక్కడ కొంత ఖాళీ చేసి మళ్ళీ ప్రయత్నించండి.

journal.window.import.ox.detail.try.preview.again = ప్రివ్యూ మళ్ళీ ప్రయత్నించండి

journal.window.import.ox.discard.already.started = దిగుమతి ఇప్పటికే మొదలైంది లేదా ప్రాసెస్ అయింది

journal.window.import.ox.discard.import.active = దిగుమతి ఇప్పుడు యాక్టివ్‌గా ఉంది

journal.window.import.ox.discard.import.locked = దిగుమతి లాక్ అయి ఉంది

journal.window.import.ox.discard.journal.busy = జర్నల్ బిజీగా ఉంది

journal.window.import.ox.discard.metadata.unverified = దిగుమతి మెటాడేటా ధృవీకరించలేం

journal.window.import.ox.discard.not.waiting = దిగుమతి మొదలవడానికి ఇక వేచి లేదు

journal.window.import.ox.history.review.link = సమీక్షించి నిర్ధారించండి

journal.window.import.ox.status.ready.to.review = సమీక్షించడానికి సిద్ధంగా ఉంది

journal.window.import.ox.tray.attention.badge = శ్రద్ధ కావాలి

journal.window.import.ox.tray.attention.remove = దాన్ని తీసివేయడానికి solstone యాప్‌లో దిగుమతి తెరవండి.

journal.window.import.ox.tray.attention.retryable = మళ్ళీ ప్రయత్నించడానికి లేదా తీసివేయడానికి solstone యాప్‌లో దిగుమతి తెరవండి.

journal.window.import.ox.tray.completed.summary = పూర్తయింది · { $summary }

journal.window.import.ox.tray.heading = ఈ పరికరం నుండి

journal.window.import.ox.tray.in.journal = మీ జర్నల్‌లో

journal.window.import.ox.tray.in.journal.stage = మీ జర్నల్‌లో · { $stage }

journal.window.import.ox.tray.review.action = సమీక్షించి నిర్ధారించండి

journal.window.import.ox.tray.review.detail = మీ జర్నల్‌లో సేవ్ అయింది. ప్రారంభించడానికి ప్రివ్యూ చూసి నిర్ధారించండి.

journal.window.import.ox.tray.review.heading = మీ సమీక్ష కోసం వేచి ఉంది

journal.window.import.ox.tray.sending.device = మీ { $device } నుండి పంపుతోంది…

journal.window.import.ox.tray.sending.generic = మీ జర్నల్‌కు పంపిస్తోంది…

journal.window.import.ox.tray.view.import = దిగుమతి చూడండి

journal.window.import.ox.tray.waiting = solstone యాప్‌లో వేచి ఉంది

journal.window.import.preview.apple.daily.totals =
    { $quantity ->
        [one] { $count } రోజువారీ మొత్తం
       *[other] { $count } రోజువారీ మొత్తాలు
    }

journal.window.import.preview.apple.daily.totals.label =
    { $quantity ->
        [one] రోజువారీ మొత్తం
       *[other] రోజువారీ మొత్తాలు
    }

journal.window.import.preview.apple.left.out =
    { $quantity ->
        [one] { $count } ఇతర రకం మినహాయించబడింది, సారాంశం దాని పేరు చెబుతుంది
       *[other] { $count } ఇతర రకాలు మినహాయించబడ్డాయి, సారాంశం వాటి పేర్లు చెబుతుంది
    }

journal.window.import.preview.apple.logged =
    { $quantity ->
        [one] { $count } నమోదైన ఎంట్రీ
       *[other] { $count } నమోదైన ఎంట్రీలు
    }

journal.window.import.preview.apple.logged.label =
    { $quantity ->
        [one] నమోదైన ఎంట్రీ
       *[other] నమోదైన ఎంట్రీలు
    }

journal.window.import.preview.apple.mindful =
    { $quantity ->
        [one] { $count } మైండ్‌ఫుల్ సెషన్
       *[other] { $count } మైండ్‌ఫుల్ సెషన్‌లు
    }

journal.window.import.preview.apple.mindful.label =
    { $quantity ->
        [one] మైండ్‌ఫుల్ సెషన్
       *[other] మైండ్‌ఫుల్ సెషన్‌లు
    }

journal.window.import.preview.apple.move.listed = { $quantity ->
    [one] అవును అంటే, కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్న { $count } నమోదు వరకు ఈ దిగుమతి ఫాసెట్‌కు తరలవచ్చు
   *[other] అవును అంటే, కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్న { $count } నమోదుల వరకు ఈ దిగుమతి ఫాసెట్‌కు తరలవచ్చు
}

journal.window.import.preview.apple.nights =
    { $quantity ->
        [one] { $count } రాత్రి, నిద్ర దశల నుండి కూర్చబడింది
       *[other] { $count } రాత్రులు, నిద్ర దశల నుండి కూర్చబడ్డాయి
    }

journal.window.import.preview.apple.nights.label =
    { $quantity ->
        [one] నిద్ర దశల నుండి కూర్చిన రాత్రి
       *[other] నిద్ర దశల నుండి కూర్చిన రాత్రులు
    }

journal.window.import.preview.apple.readings = { $quantity ->
    [one] { $count } కొలత
   *[other] { $count } కొలతలు
}

journal.window.import.preview.apple.readings.label =
    { $quantity ->
        [one] కొలత
       *[other] కొలతలు
    }

journal.window.import.preview.apple.workouts =
    { $quantity ->
        [one] { $count } వ్యాయామం
       *[other] { $count } వ్యాయామాలు
    }

journal.window.import.preview.apple.workouts.label =
    { $quantity ->
        [one] వ్యాయామం
       *[other] వ్యాయామాలు
    }

journal.window.import.preview.archive.days =
    { $quantity ->
        [one] { $count } రోజు
       *[other] { $count } రోజులు
    }

journal.window.import.preview.archive.left.out =
    { $quantity ->
        [one] { $count } మినహాయించబడింది
       *[other] { $count } మినహాయించబడ్డాయి
    }

journal.window.import.preview.archive.recording.bytes =
    { $quantity ->
        [one] { $count } రికార్డింగ్ బైట్
       *[other] { $count } రికార్డింగ్ బైట్‌లు
    }

journal.window.import.preview.archive.saved =
    { $quantity ->
        [one] { $count } ఆడియో భాగం ఇప్పటికే సేవ్ అయింది
       *[other] { $count } ఆడియో భాగాలు ఇప్పటికే సేవ్ అయ్యాయి
    }

journal.window.import.preview.archive.source.files = { $quantity ->
        [one] { $count } మూల ఫైల్
       *[other] { $count } మూల ఫైల్‌లు
    }

journal.window.import.preview.date.range = { $first_date } నుండి { $last_date } వరకు

journal.window.import.preview.skipped =
    { $quantity ->
        [one] { $count } దాటవేయబడింది
       *[other] { $count } దాటవేయబడ్డాయి
    }

journal.window.import.preview.storage.available = సుమారు { $needed } ఖాళీ అవసరం. { $free } ఖాళీ ఉంది

journal.window.import.preview.workouts.move.listed = { $quantity ->
    [one] కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్న { $count } వ్యాయామం { $sources } మూలాల నుండి ఈ దిగుమతి ఫాసెట్‌కు తరలుతుంది
   *[other] కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్న { $count } వ్యాయామాలు { $sources } మూలాల నుండి ఈ దిగుమతి ఫాసెట్‌కు తరలుతాయి
}

journal.window.import.progress.archive.left.out =
    { $quantity ->
        [one] { $count } మినహాయించబడింది
       *[other] { $count } మినహాయించబడ్డాయి
    }

journal.window.import.progress.archive.processed =
    { $quantity ->
        [one] { $count } ప్రాసెస్ అయింది
       *[other] { $count } ప్రాసెస్ అయ్యాయి
    }

journal.window.import.progress.archive.processing =
    { $quantity ->
        [one] { $count } ప్రాసెసింగ్ కోసం వేచి ఉంది
       *[other] { $count } ప్రాసెసింగ్ కోసం వేచి ఉన్నాయి
    }

journal.window.import.progress.archive.remaining =
    { $quantity ->
        [one] { $count } ఇంకా సేవ్ కావడానికి మిగిలింది
       *[other] { $count } ఇంకా సేవ్ కావడానికి మిగిలాయి
    }

journal.window.import.progress.archive.saved =
    { $quantity ->
        [one] { $count } ఆడియో భాగం సేవ్ అయింది
       *[other] { $count } ఆడియో భాగాలు సేవ్ అయ్యాయి
    }

journal.window.import.progress.body.days = రోజు { $days_done } / { $days_total }

journal.window.import.progress.completed.pages =
    { $quantity ->
        [one] కొంత వెలికితీయబడింది (1 పేజీ అందుబాటులో లేదు)
       *[other] కొంత వెలికితీయబడింది ({ $count } పేజీలు అందుబాటులో లేవు)
    }

journal.window.import.progress.completed.time = { $elapsed_time } పట్టింది

journal.window.import.progress.count.entities =
    { $quantity ->
        [one] { $count } ఎంటిటీ
       *[other] { $count } ఎంటిటీలు
    }

journal.window.import.progress.count.entities.found =
    { $quantity ->
        [one] { $count } ఎంటిటీ దొరికింది
       *[other] { $count } ఎంటిటీలు దొరికాయి
    }

journal.window.import.progress.count.entries =
    { $quantity ->
        [one] { $count } ఎంట్రీ
       *[other] { $count } ఎంట్రీలు
    }

journal.window.import.progress.date.end = { $last_date } వరకు

journal.window.import.progress.date.start = { $first_date } నుండి

journal.window.import.progress.items.ratio =
    { $total_quantity ->
        [one] { $processed }/{ $total } అంశం
       *[other] { $processed }/{ $total } అంశాలు
    }

journal.window.import.progress.reading.source = { $source } చదువుతోంది…

journal.window.import.progress.repeat.document = మరో డాక్యుమెంట్ దిగుమతి చేయండి

journal.window.import.progress.repeat.image = మరో చిత్రం దిగుమతి చేయండి

journal.window.import.progress.stage.saving = సేవ్ చేస్తోంది…

journal.window.import.progress.thinking.held = { $quantity ->
    [one] { $count } నిలిచి ఉంది · { $health_link_start }స్థితి వ్యూలో సమీక్షించండి{ $health_link_end }
   *[other] { $count } నిలిచి ఉన్నాయి · { $health_link_start }స్థితి వ్యూలో సమీక్షించండి{ $health_link_end }
}

journal.window.import.progress.thinking.held.status =
    { $quantity ->
        [one] { $count } నిలిచి ఉంది · { $health_link_start }స్థితిలో సమీక్షించండి{ $health_link_end }
       *[other] { $count } నిలిచి ఉన్నాయి · { $health_link_start }స్థితిలో సమీక్షించండి{ $health_link_end }
    }

journal.window.import.progress.thinking.ready =
    { $total_quantity ->
        [one] { $total } సెగ్మెంట్‌లో { $ready } సెగ్మెంట్‌ను ఇప్పుడు వెతికి కనుగొనవచ్చు
       *[other] { $total } సెగ్మెంట్‌లలో { $ready } సెగ్మెంట్‌లను ఇప్పుడు వెతికి కనుగొనవచ్చు
    }

journal.window.import.progress.thinking.unreadable =
    { $quantity ->
    [one] { $count } సెగ్మెంట్‌ను తనిఖీ చేయడం సాధ్యం కాలేదు
   *[other] { $count } సెగ్మెంట్‌లను తనిఖీ చేయడం సాధ్యం కాలేదు
}

journal.window.import.progress.thinking.waiting =
    { $quantity ->
        [one] { $count } వేచి ఉంది
       *[other] { $count } వేచి ఉన్నాయి
    }

journal.window.import.progress.time.elapsed = { $elapsed_time } గడిచింది

journal.window.import.progress.time.hours.minutes = { $hours } గం { $minutes } ని

journal.window.import.progress.time.minutes.seconds = { $minutes } ని { $seconds } సె

journal.window.import.progress.time.seconds = { $seconds } సె

journal.window.import.progress.time.stage.total = { $stage_time } (మొత్తం { $total_time })

journal.window.import.removal.date.imported = దిగుమతి అయింది: { $day }

journal.window.import.removal.items.body.day = { $day } నాటి శరీర డేటా

journal.window.import.removal.items.body.span = { $first_day } నుండి { $last_day } వరకు శరీర డేటా

journal.window.import.removal.items.originals =
    { $quantity ->
        [one] అది ఉంచిన అసలు ఫైల్
       *[other] అది ఉంచిన { $original_count } అసలు ఫైల్‌లు
    }

journal.window.import.removal.items.segment.day =
    { $quantity ->
        [one] { $day } నుండి { $segment_count } సెగ్మెంట్
       *[other] { $day } నుండి { $segment_count } సెగ్మెంట్‌లు
    }

journal.window.import.removal.items.segment.span =
    { $quantity ->
        [one] { $first_day } నుండి { $last_day } వరకు { $segment_count } సెగ్మెంట్
       *[other] { $first_day } నుండి { $last_day } వరకు { $segment_count } సెగ్మెంట్‌లు
    }

journal.window.import.removal.items.workout.day =
    { $quantity ->
        [one] { $day } నుండి { $workout_count } వ్యాయామం
       *[other] { $day } నుండి { $workout_count } వ్యాయామాలు
    }

journal.window.import.removal.items.workout.span =
    { $quantity ->
        [one] { $first_day } నుండి { $last_day } వరకు { $workout_count } వ్యాయామం
       *[other] { $first_day } నుండి { $last_day } వరకు { $workout_count } వ్యాయామాలు
    }

journal.window.import.removal.receipt.erased.import = దిగుమతి మీ జర్నల్ నుండి తుడిచివేయబడింది

journal.window.import.removal.receipt.erased.imports =
    { $quantity ->
        [one] మీ జర్నల్ నుండి { $import_count } దిగుమతి తుడిచివేయబడింది
       *[other] మీ జర్నల్ నుండి { $import_count } దిగుమతులు తుడిచివేయబడ్డాయి
    }

journal.window.import.removal.receipt.gone.more =
    { $quantity ->
        [one] మరో { $no_longer_listed } ఇక జాబితాలో లేదు.
       *[other] మరో { $no_longer_listed } ఇక జాబితాలో లేవు.
    }

journal.window.import.removal.receipt.import.erase.failed = ఆ దిగుమతిని తుడిచివేయలేకపోయింది

journal.window.import.removal.receipt.import.recover.failed = ఆ దిగుమతిని రీస్టోర్ చేయలేకపోయింది

journal.window.import.removal.receipt.marked =
    { $quantity ->
    [one] { $marked_count } దిగుమతిని తరలించడం సాధ్యం కాలేదు, అది కింద గుర్తించబడింది.
   *[other] { $marked_count } దిగుమతులను తరలించడం సాధ్యం కాలేదు, అవి కింద గుర్తించబడ్డాయి.
}

journal.window.import.removal.receipt.moved.imports =
    { $quantity ->
        [one] { $import_count } దిగుమతి ట్రాష్‌కు తరలించబడింది
       *[other] { $import_count } దిగుమతులు ట్రాష్‌కు తరలించబడ్డాయి
    }

journal.window.import.removal.receipt.none.erased.note =
    { $quantity ->
        [one] దాన్ని కింద, లేదా ట్రాష్‌లో చూడండి.
       *[other] వాటిని కింద, లేదా ట్రాష్‌లో చూడండి.
    }

journal.window.import.removal.receipt.none.gone =
    { $quantity ->
        [one] అది ఇక ఇక్కడ జాబితాలో లేదు.
       *[other] అవి ఇక ఇక్కడ జాబితాలో లేవు.
    }

journal.window.import.removal.receipt.none.still =
    { $quantity ->
        [one] { $still_listed } ఇంకా మీ జర్నల్‌లో ఉంది, కింద గుర్తించబడింది.
       *[other] { $still_listed } ఇంకా మీ జర్నల్‌లో ఉన్నాయి, కింద గుర్తించబడ్డాయి.
    }

journal.window.import.removal.receipt.others.gone =
    { $quantity ->
        [one] మరొకటి ఇక ఇక్కడ జాబితాలో లేదు.
       *[other] మిగతావి ఇక ఇక్కడ జాబితాలో లేవు.
    }

journal.window.import.removal.receipt.part.erased.note =
    { $quantity ->
        [one] మరొకటి తుడిచివేయబడలేదు. దాన్ని కింద, లేదా ట్రాష్‌లో చూడండి.
       *[other] మిగతావి తుడిచివేయబడలేదు. వాటిని కింద, లేదా ట్రాష్‌లో చూడండి.
    }

journal.window.import.removal.receipt.part.recovered.note =
    { $quantity ->
        [one] మరొకటి ఇంకా ట్రాష్‌లో ఉంది. అక్కడి నుండి మళ్ళీ ప్రయత్నించవచ్చు.
       *[other] మిగతావి ఇంకా ట్రాష్‌లో ఉన్నాయి. అక్కడి నుండి మళ్ళీ ప్రయత్నించవచ్చు.
    }

journal.window.import.removal.receipt.partial.erase = { $quantity ->
        [one] { $completed_quantity ->
            [one] { $import_count } లో { $completed_count } తుడిచివేయబడింది
           *[other] { $import_count }లో { $completed_count } తుడిచివేయబడ్డాయి
        }
       *[other] { $completed_quantity ->
            [one] { $import_count } లో { $completed_count } తుడిచివేయబడింది
           *[other] { $import_count }లో { $completed_count } తుడిచివేయబడ్డాయి
        }
    }

journal.window.import.removal.receipt.partial.move = { $quantity ->
        [one] { $completed_quantity ->
            [one] { $import_count } లో { $completed_count } ట్రాష్‌కు తరలించబడింది
           *[other] { $import_count }లో { $completed_count } ట్రాష్‌కు తరలించబడ్డాయి
        }
       *[other] { $completed_quantity ->
            [one] { $import_count } లో { $completed_count } ట్రాష్‌కు తరలించబడింది
           *[other] { $import_count }లో { $completed_count } ట్రాష్‌కు తరలించబడ్డాయి
        }
    }

journal.window.import.removal.receipt.partial.recover = { $quantity ->
        [one] { $completed_quantity ->
            [one] { $import_count } లో { $completed_count } రీస్టోర్ అయింది
           *[other] { $import_count }లో { $completed_count } రీస్టోర్ అయ్యాయి
        }
       *[other] { $completed_quantity ->
            [one] { $import_count } లో { $completed_count } రీస్టోర్ అయింది
           *[other] { $import_count }లో { $completed_count } రీస్టోర్ అయ్యాయి
        }
    }

journal.window.import.removal.receipt.recovered.import = దిగుమతి రీస్టోర్ అయింది

journal.window.import.removal.receipt.recovered.imports =
    { $quantity ->
        [one] { $import_count } దిగుమతి రీస్టోర్ అయింది
       *[other] { $import_count } దిగుమతులు రీస్టోర్ అయ్యాయి
    }

journal.window.import.removal.receipt.still =
    { $quantity ->
    [one] { $still_listed } దిగుమతిని తరలించడం సాధ్యం కాలేదు, అది ఇంకా మీ జర్నల్‌లో ఉంది, కింద గుర్తించబడింది.
   *[other] { $still_listed } దిగుమతులను తరలించడం సాధ్యం కాలేదు, అవి ఇంకా మీ జర్నల్‌లో ఉన్నాయి, కింద గుర్తించబడ్డాయి.
}

journal.window.import.removal.shared.erase =
    { $quantity ->
        [one] 1 రోజున, అది తీసుకువచ్చిన దానిలో కొంత ఉంటుంది, తుడిచివేయబడదు, ఎందుకంటే మీ జర్నల్‌లో ముందటి దిగుమతి దాన్ని ముందు తీసుకువచ్చింది. అది ఆ దిగుమతితో ఉంటుంది.
       *[other] { $shared_days } రోజుల్లో, అది తీసుకువచ్చిన దానిలో కొంత ఉంటుంది, తుడిచివేయబడదు, ఎందుకంటే మీ జర్నల్‌లో ముందటి దిగుమతి దాన్ని ముందు తీసుకువచ్చింది. అది ఆ దిగుమతితో ఉంటుంది.
    }

journal.window.import.removal.shared.move =
    { $quantity ->
        [one] 1 రోజున, అది తీసుకువచ్చిన దానిలో కొంత ఉంటుంది, ఎందుకంటే మీ జర్నల్‌లో ముందటి దిగుమతి దాన్ని ముందు తీసుకువచ్చింది. అది ఆ దిగుమతితో ఉంటుంది.
       *[other] { $shared_days } రోజుల్లో, అది తీసుకువచ్చిన దానిలో కొంత ఉంటుంది, ఎందుకంటే మీ జర్నల్‌లో ముందటి దిగుమతి దాన్ని ముందు తీసుకువచ్చింది. అది ఆ దిగుమతితో ఉంటుంది.
    }

journal.window.import.removal.waiting.many.imports = { $quantity ->
        [one] వాటి నుండి వచ్చి, విడిగా ట్రాష్‌లో ఉన్న సెగ్మెంట్ వాటితో పాటు తుడిచివేయబడుతుంది.
       *[other] వాటి నుండి వచ్చి, విడిగా ట్రాష్‌లో ఉన్న { $waiting_segments } సెగ్మెంట్‌లు వాటితో పాటు తుడిచివేయబడతాయి.
    }

journal.window.import.removal.waiting.one.import = { $quantity ->
        [one] దాని నుండి వచ్చి, విడిగా ట్రాష్‌లో ఉన్న సెగ్మెంట్ దానితో పాటు తుడిచివేయబడుతుంది.
       *[other] దాని నుండి వచ్చి, విడిగా ట్రాష్‌లో ఉన్న { $waiting_segments } సెగ్మెంట్‌లు దానితో పాటు తుడిచివేయబడతాయి.
    }

journal.window.import.response.apple.insufficient.space = ఈ దిగుమతికి దాదాపు{ $slot1 }{ $need }{ $slot2 }ఖాళీ కావాలి, ఈ డిస్క్‌లో{ $slot3 }{ $free }{ $slot4 }ఖాళీ ఉంది, సిస్టమ్ చెప్పినట్టు. దాదాపు{ $slot5 }{ $difference } ఖాళీ చేసి, తర్వాత దాన్ని స్టార్ట్ చేయండి.

journal.window.import.response.apple.journal.heic.skipped = { $quantity ->
    [one] 1 HEIC ఫోటో మినహాయించబడింది. HEIC ఫోటోలను చేర్చడానికి మీ iphone, ipad లేదా macలోని solstone యాప్ ద్వారా ఫోల్డర్‌ను దిగుమతి చేయండి.
   *[other] { $count } HEIC ఫోటోలు మినహాయించబడ్డాయి. HEIC ఫోటోలను చేర్చడానికి మీ iphone, ipad లేదా macలోని solstone యాప్ ద్వారా ఫోల్డర్‌ను దిగుమతి చేయండి.
}

journal.window.import.response.error.a.required.field.is.missing = తప్పనిసరి ఫీల్డ్ లేదు.

journal.window.import.response.error.add.already.there = ఆ { $slot1 } లోని చిత్రాలు ఇప్పటికే చేర్చబడ్డాయి.

journal.window.import.response.error.add.encrypted.chats = ఆ { $slot1 } లో విడిగా డౌన్‌లోడ్ చేసిన మీ ఎన్‌క్రిప్ట్ చేసిన చాట్‌లు ఉన్నాయి. ఆ చాట్‌లను ఇంకా దిగుమతి చేయలేము.

journal.window.import.response.error.add.holds.records = ఆ { $slot1 } లో పోస్ట్‌లు, చాట్‌లు లేదా ఇతర కార్యకలాపాలు ఉన్నాయి, కాబట్టి దాన్ని విడిగా దిగుమతి చేయాలి. అందులో ఈ దిగుమతికి సంబంధించిన చిత్రాలు ఉంటే, వాటిని చేర్చలేము.

journal.window.import.response.error.add.no.space = ఆ { $slot1 } ను చేర్చడానికి మీ జర్నల్ నడిచే కంప్యూటర్‌లో సరిపడా ఖాళీ లేదు. కొంత ఖాళీ చేసి, దాన్ని మళ్ళీ చేర్చండి.

journal.window.import.response.error.add.none.wanted = ఆ { $slot1 } లోని చిత్రాలు ఏవీ మీరు దిగుమతి చేయడానికి ఎంచుకున్న పోస్ట్‌లు, చాట్‌లకు సంబంధించినవి కావు.

journal.window.import.response.error.add.not.waiting = ఈ దిగుమతిని వేరే చోట ప్రారంభించారు, తీసివేశారు లేదా మార్చారు, కాబట్టి ఆ { $slot1 } చేర్చబడలేదు. ప్రస్తుత స్థితిని చూడటానికి మీ దిగుమతులకు తిరిగి వెళ్లండి.

journal.window.import.response.error.add.several.folders = ఆ { $slot1 } లో ఒకటి కంటే ఎక్కువ డౌన్‌లోడ్‌లు ఉన్నాయి, కాబట్టి ఏదీ చేర్చలేదు. ప్రతి { $slot1 } ను { $slot2 } మీకు ఇచ్చినట్లుగానే చేర్చండి.

journal.window.import.response.error.add.too.large = ఆ { $slot1 } ను చేరిస్తే దిగుమతి చేయాల్సిన డేటా పరిమాణం మరీ ఎక్కువవుతుంది. ఇక్కడ తేదీల పరిధిని తగ్గించి ఆ { $slot1 } ను మళ్ళీ చేర్చండి, లేదా ఇక్కడ ఉన్న వాటితోనే దిగుమతి ప్రారంభించండి.

journal.window.import.response.error.add.unreadable = ఆ { $slot1 } ను లేదా దానిలోని అవసరమైన చిత్రాలను చదవలేకపోయాము. దాన్ని మళ్ళీ డౌన్‌లోడ్ చేసి, ఇక్కడ చేర్చండి.

journal.window.import.response.error.could.not.read.progress = దిగుమతి ప్రోగ్రెస్ చదవలేకపోయింది

journal.window.import.response.error.one.of.those.values.couldn.t = ఆ విలువల్లో ఒకదాన్ని ఉపయోగించలేకపోయింది.

journal.window.import.response.error.something.changed.so.choose.the.source = ఏదో మారింది, కాబట్టి మూలం మళ్ళీ ఎంచుకోండి.

journal.window.import.response.error.that.action.isn.t.available.in = ఆ చర్య ప్రస్తుత స్థితిలో అందుబాటులో లేదు.

journal.window.import.response.error.that.archive.couldn.t.be.previewed = ఆ ఆర్కైవ్ ప్రివ్యూ చూడలేకపోయింది.

journal.window.import.response.error.that.delete.couldn.t.be.read = తొలగింపు అభ్యర్థనను చదవలేకపోయింది. ఏమీ తొలగించలేదు.

journal.window.import.response.error.that.file.is.too.large.to = ఆ ఫైల్ జర్నల్‌లోకి దిగుమతి చేయడానికి చాలా పెద్దది.

journal.window.import.response.error.that.file.isn.t.available = ఆ ఫైల్ అందుబాటులో లేదు.

journal.window.import.response.error.that.import.couldn.t.be.moved = ఆ దిగుమతిని తరలించడం సాధ్యం కాలేదు, కాబట్టి ఏమీ తొలగలేదు.

journal.window.import.response.error.that.import.couldn.t.be.started = ఆ దిగుమతి ఇప్పటికే ఉంది, కాబట్టి మొదలు కాలేదు.

journal.window.import.response.error.that.import.isn.t.in.your = ఆ దిగుమతి మీ జర్నల్‌లో లేదు.

journal.window.import.response.error.that.import.metadata.couldn.t.be = ఆ దిగుమతి మెటాడేటా అప్‌డేట్ కాలేదు.

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = ఆ దిగుమతి మెటాడేటాను చదవడం సాధ్యం కాలేదు.

journal.window.import.response.error.that.imported.content.couldn.t.be = ఆ దిగుమతి అయిన కంటెంట్‌ను చదవడం సాధ్యం కాలేదు.

journal.window.import.response.error.the.import.could.not.be.prepared = దిగుమతి సిద్ధం కాలేదు.

journal.window.import.response.error.there.are.no.files.to.bring = జర్నల్‌లోకి దిగుమతి చేయడానికి ఫైళ్లు లేవు.

journal.window.import.response.error.there.is.nothing.new.in.this = ఈ మూలంలో దిగుమతి చేయడానికి కొత్తది ఏమీ లేదు.

journal.window.import.response.error.there.s.nothing.to.browse.for = ఈ దిగుమతికి బ్రౌజ్ చేయడానికి ఏమీ లేదు.

journal.window.import.response.error.this.export.is.over.gb.in = ఈ ఎగుమతి 2 { $slot1 } కంటే ఎక్కువ. { $slot2 } లో దాన్ని చిన్న భాగాలుగా మళ్ళీ ఎగుమతి చేయండి.

journal.window.import.response.error.this.import.can.t.be.deleted = ఈ దిగుమతిని ఇక్కడ తొలగించలేం.

journal.window.import.response.error.this.import.has.already.started = ఈ దిగుమతి ఇప్పటికే మొదలైంది.

journal.window.import.response.error.this.import.or.its.source.wasn = ఈ దిగుమతి, లేదా దాని మూలం, కనబడలేదు, కాబట్టి మూలం మళ్ళీ ఎంచుకోండి.

journal.window.import.response.error.this.import.s.source.or.date = ఈ దిగుమతి మూలం లేదా తేదీ చెల్లదు.

journal.window.import.response.error.this.journal.couldn.t.be.exported = ఈ జర్నల్‌ను ఎగుమతి చేయలేకపోయింది.

journal.window.import.response.error.this.looks.like.a.strava.download = ఇది { $slot1 } డౌన్‌లోడ్ లాగా ఉంది, కాబట్టి మీ జర్నల్ దీన్ని ఉంచుకోలేదు. మీ వ్యాయామాలు మాత్రమే చదవబడేలా { $slot2 } కార్డు వాడండి.

journal.window.import.response.error.your.journal.can.t.open.heic = మీ జర్నల్ { $slot1 } లేదా { $slot2 } ఫోటోలను నేరుగా తెరవలేదు. ఫోన్‌లో గానీ కంప్యూటర్‌లో గానీ solstone యాప్ ద్వారా చేర్చండి, లేదా ముందు { $slot3 } గా మార్చండి.

journal.window.import.response.error.your.journal.couldn.t.finish.that = మీ జర్నల్ ఆ తొలగింపు పూర్తి చేయలేకపోయింది. సరిచూడడానికి మళ్ళీ లోడ్ చేయండి.

journal.window.import.response.error.your.journal.couldn.t.move.that = మీ జర్నల్ దాన్ని ట్రాష్‌కు తరలించలేకపోయింది, కాబట్టి ఏమీ తొలగించలేదు.

journal.window.import.response.error.your.journal.s.background.service.isn = మీ జర్నల్ బ్యాక్‌గ్రౌండ్ సేవ నడవడం లేదు. దాన్ని స్టార్ట్ చేసి మళ్ళీ ప్రయత్నించండి.

journal.window.import.response.evernote.count.attachment =
    { $quantity ->
        [one] 1 జోడింపు
       *[other] { $count } జోడింపులు
    }

journal.window.import.response.evernote.count.note =
    { $quantity ->
        [one] 1 నోట్
       *[other] { $count } నోట్‌లు
    }

journal.window.import.response.evernote.empty = ఈ ఎగుమతిలో నోట్‌లు లేవు.

journal.window.import.response.evernote.ended.empty = ఈ ఎగుమతి ముందే ఆగిపోయింది. 0 నోట్‌లు వచ్చాయి.

journal.window.import.response.evernote.finish.already.in.journal = ఈ నోట్స్ ఇప్పటికే మీ జర్నల్‌లో ఉన్నాయి.

journal.window.import.response.evernote.finish.attachments =
    { $quantity ->
        [one] 1 జోడింపు వాటితో పాటు వచ్చింది.
       *[other] { $count } జోడింపులు వాటితో పాటు వచ్చాయి.
    }

journal.window.import.response.evernote.finish.attachments.single.note =
    { $quantity ->
        [one] 1 జోడింపు దానితో పాటు వచ్చింది.
       *[other] { $count } జోడింపులు దానితో పాటు వచ్చాయి.
    }

journal.window.import.response.evernote.finish.brought.in =
    { $quantity ->
        [one] 1 నోట్‌ను తీసుకువచ్చింది.
       *[other] { $count } నోట్‌లను తీసుకువచ్చింది.
    }

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed =
    { $quantity ->
        [one] ఇప్పటికే ఇక్కడ ఉన్న 1 నోట్‌లోని మార్పులను దిగుమతి చేసింది.
       *[other] ఇప్పటికే ఇక్కడ ఉన్న { $count } నోట్‌లలోని మార్పులను దిగుమతి చేసింది.
    }

journal.window.import.response.evernote.finish.dated.after.today =
    { $quantity ->
        [one] 1 నోట్ ఈ రోజు తర్వాత తేదీతో ఉంది, మినహాయించబడింది.
       *[other] { $count } నోట్‌లు ఈ రోజు తర్వాత తేదీతో ఉన్నాయి, మినహాయించబడ్డాయి.
    }

journal.window.import.response.evernote.finish.ended.early =
    { $quantity ->
        [one] ఈ ఎగుమతి ముందే ఆగింది. 1 నోట్ వచ్చింది.
       *[other] ఈ ఎగుమతి ముందే ఆగింది. { $count } నోట్‌లు వచ్చాయి.
    }

journal.window.import.response.evernote.finish.no.date =
    { $quantity ->
        [one] 1 నోట్‌కు తేదీ లేదు, మినహాయించబడింది.
       *[other] { $count } నోట్‌లకు తేదీ లేదు, మినహాయించబడ్డాయి.
    }

journal.window.import.response.evernote.notebook = ఒకే పేరున్న నోట్‌లు కలిసే ఉంటాయి.

journal.window.import.response.evernote.preview.dated = { $notes }, { $first } నుండి { $last } వరకు. { $attachments }.

journal.window.import.response.evernote.preview.encrypted =
    { $quantity ->
        [one] 1 నోట్‌లో ఎన్‌క్రిప్ట్ అయిన భాగం ఉంది, అది మినహాయించబడుతుంది.
       *[other] { $count } నోట్‌లలో ఎన్‌క్రిప్ట్ అయిన భాగం ఉంది, అది మినహాయించబడుతుంది.
    }

journal.window.import.response.evernote.preview.undated = { $notes }. { $attachments }.

journal.window.import.response.evernote.type = ఈ ఫైల్ { $slot1 } ఎగుమతి కాదు.

journal.window.import.response.originals.read = ఈ ఎంపిక లోడ్ కాలేదు.

journal.window.import.response.originals.unknown.source = తెలియని దిగుమతి మూలం

journal.window.import.response.originals.write = ఈ ఎంపికను సేవ్ చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.import.response.preview.apple.go.ahead = { $slot1 } ఎగుమతి సేవ్ చేయడానికి మీ అనుమతి కావాలి, కాబట్టి దాని నుండి ఏమీ తీసుకురాలేదు.{ $slot2 }{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = { $slot1 } నమోదులు

journal.window.import.response.preview.archive.other.files = ఇతర ఆర్కైవ్ ఫైళ్లు

journal.window.import.response.preview.embedded.body = { $slot1 } ఎగుమతులు, { $slot2 } డేటాను కంప్యూటర్‌లోని జర్నల్ దిగుమతి చేస్తుంది. అందుకే ఇక్కడ ఏమీ దిగుమతి కాలేదు.

journal.window.import.response.preview.force.day = గమనిక: ఫైల్ తేదీ{ $slot1 }{ $fileday }. మునుపటి దిగుమతి తేదీ{ $slot2 }{ $previous }. { $slot3 } దిగుమతి తేదీ{ $slot4 }{ $planned }. ఉన్న సెగ్మెంట్‌లు తరలవు.{ $slot5 }

journal.window.import.response.removal.set.failed = మీ జర్నల్ దాన్ని ట్రాష్‌కు తరలించలేకపోయింది.

journal.window.import.response.removal.set.held = { $reason }.

journal.window.import.response.removal.set.not.allowed = ఈ దిగుమతిని ఇక్కడ తొలగించలేం.

journal.window.import.response.removal.set.unreadable = ఈ దిగుమతిలో ఒక భాగాన్ని చదవడం సాధ్యం కాలేదు, కాబట్టి దానిలో ఏమీ తొలగించలేదు

journal.window.import.scope.audio.video = ఆడియో లేదా వీడియో

journal.window.import.scope.blog.export = బ్లాగ్ ఎగుమతి

journal.window.import.scope.calendar.file = క్యాలెండర్ ఫైల్

journal.window.import.scope.desktop.export.zip = ZIP ఎగుమతి · కంప్యూటర్‌లో ఉత్తమం

journal.window.import.scope.document.file = డాక్యుమెంట్

journal.window.import.scope.export.csv = ఎగుమతి CSV

journal.window.import.scope.export.zip = ఎగుమతి ZIP

journal.window.import.scope.export.zip.csv = ఎగుమతి ZIP లేదా CSV

journal.window.import.scope.export.zip.json = ఎగుమతి ZIP లేదా JSON

journal.window.import.scope.image.file = చిత్రం

journal.window.import.scope.local.folder = లోకల్ ఫోల్డర్

journal.window.import.scope.notebook.file = నోట్‌బుక్ ఫైల్

journal.window.import.scope.paste.text = పేస్ట్ చేసిన టెక్స్ట్

journal.window.import.section.heading.confirm.import.details = దిగుమతి వివరాలు నిర్ధారించండి

journal.window.import.section.heading.import.history = దిగుమతి చరిత్ర

journal.window.import.section.heading.quick.import = త్వరిత దిగుమతి

journal.window.import.section.heading.sync.sources = సింక్ మూలాలు

journal.window.import.selection.additional =
    { $quantity ->
        [one] మరియు మరో { $additional_count }
       *[other] మరియు మరో { $additional_count }
    }

journal.window.import.selection.count =
    { $quantity ->
        [one] { $selected_count } ఎంపిక అయింది
       *[other] { $selected_count } ఎంపిక అయ్యాయి
    }

journal.window.import.selection.file.name = { $file_name } ఎంచుకోండి

journal.window.import.source.apple.health.description = { $slot1 } ఎగుమతి నుండి మీ వ్యాయామాలు, నిద్ర, కొలతలు దిగుమతి చేయండి

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = మీ iphoneలోని Health యాప్ నుండి export.zip అప్‌లోడ్ చేయండి

journal.window.import.source.apple.journal.description = { $slot1 } ఎగుమతి నుండి ఎంట్రీలు, ఫోటోలు, గొంతు రికార్డింగ్‌లను తీసుకురండి

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = మీ iphone, ipad లేదా mac నుండి { $slot1 } అప్‌లోడ్ చేయండి

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = అసలు రికార్డింగ్ సమయాలతో { $slot1 } రికార్డింగ్‌లను తీసుకురండి

journal.window.import.source.audio.archive.name = ఆడియో ఆర్కైవ్

journal.window.import.source.audio.archive.upload.prompt = మీ రికార్డింగ్‌ల ఫోల్డర్ పూర్తి పాత్ పేస్ట్ చేయండి

journal.window.import.source.blog.description = పాత బ్లాగ్ నుండి పోస్ట్‌లు, వ్యాఖ్యలను మీ జర్నల్‌లోకి తీసుకురండి

journal.window.import.source.blog.name = పాత బ్లాగులు

journal.window.import.source.blog.upload.prompt = మీ బ్లాగ్ ఎగుమతి ఎంచుకోండి

journal.window.import.source.chatgpt.description = { $slot1 } నుండి మీ సంభాషణ చరిత్రను దిగుమతి చేయండి

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = మీ { $slot1 } ఎగుమతి { $slot2 } ఫైల్‌ను అప్‌లోడ్ చేయండి

journal.window.import.source.claude.description = { $slot1 } నుండి మీ సంభాషణ చరిత్రను దిగుమతి చేయండి

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = మీ { $slot1 } ఎగుమతి { $slot2 } ఫైల్‌ను అప్‌లోడ్ చేయండి

journal.window.import.source.day.one.description = { $slot1 } జర్నల్ నుండి ఎంట్రీలు, జోడింపులు

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = { $slot1 } { $slot2 } ఎగుమతి నుండి { $slot3 } ను ఎంచుకోండి

journal.window.import.source.daylio.choose = మీ { $slot1 } { $slot2 } ఫైల్ ఎంచుకోండి

journal.window.import.source.daylio.description = { $slot1 } లో మీరు సేవ్ చేసిన మూడ్‌లు, కార్యకలాపాలు, నోట్‌లను తీసుకురండి

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = ఒక { $slot1 } డాక్యుమెంట్ దిగుమతి చేయండి

journal.window.import.source.document.name = డాక్యుమెంట్

journal.window.import.source.document.upload.prompt = ఒక { $slot1 } ఫైల్ అప్‌లోడ్ చేయండి

journal.window.import.source.evernote.description = ఒక { $slot1 } ఎగుమతి నుండి నోట్స్ తీసుకురండి

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = ఒక { $slot1 } ఎగుమతి అప్‌లోడ్ చేయండి

journal.window.import.source.facebook.description = { $slot1 } ఎగుమతి నుండి పోస్ట్‌లు, వ్యాఖ్యలు, ఈవెంట్‌లు, చాట్‌లు

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = మీ { $slot1 } ఎగుమతి నుండి { $slot2 } ను ఎంచుకోండి

journal.window.import.source.gemini.description = Google { $slot1 } నుండి మీ కార్యకలాప చరిత్ర దిగుమతి చేయండి

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = మీ { $slot1 } { $slot2 } ఫైల్ అప్‌లోడ్ చేయండి

journal.window.import.source.ics.description = { $slot1 }, { $slot2 }, లేదా { $slot3 } నుండి ఈవెంట్‌లు దిగుమతి చేయండి

journal.window.import.source.ics.name = క్యాలెండర్

journal.window.import.source.ics.upload.prompt = మీ { $slot1 } ఫైల్ లేదా { $slot2 } ఎగుమతి అప్‌లోడ్ చేయండి

journal.window.import.source.image.description = ఫోటో లేదా స్క్రీన్‌షాట్ చేర్చండి, అందులో ఏముందో మోడల్ చెప్పనివ్వండి

journal.window.import.source.image.name = చిత్రం

journal.window.import.source.image.upload.prompt = చిత్రం అప్‌లోడ్ చేయండి ({ $slot1 }, { $slot2 }, { $slot3 }, { $slot4 })

journal.window.import.source.journal.archive.description = మరో జర్నల్ పూర్తి ఎగుమతిని దిగుమతి చేయండి

journal.window.import.source.journal.archive.name = జర్నల్

journal.window.import.source.journal.archive.upload.prompt = మీ జర్నల్ ఎగుమతి { $slot1 } ఫైల్‌ను అప్‌లోడ్ చేయండి

journal.window.import.source.linkedin.description = { $slot1 } ఎగుమతి నుండి పోస్ట్‌లు, వ్యాఖ్యలు, కనెక్షన్‌లు, ఈవెంట్‌లు, సందేశాలు

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = మీ { $slot2 } ఎగుమతి నుండి { $slot1 } ను ఎంచుకోండి

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.description = { $slot1 } ఎగుమతి నుండి నోట్‌లు, చిత్రాలు

journal.window.import.source.mem.upload.prompt = మీ { $slot2 } ఎగుమతి నుండి { $slot1 } ను ఎంచుకోండి

journal.window.import.source.quick.description = త్వరిత దిగుమతి కోసం టెక్స్ట్ పేస్ట్ చేయండి లేదా ఏ ఫైల్ అయినా వదలండి

journal.window.import.source.quick.name = త్వరిత దిగుమతి

journal.window.import.source.quick.upload.prompt = టెక్స్ట్ పేస్ట్ చేయండి లేదా ఫైల్‌ను లాగి వదలండి

journal.window.import.source.recording.description = సమావేశాలు లేదా సంభాషణల నుండి ఆడియో దిగుమతి చేయండి

journal.window.import.source.recording.name = సమావేశ ఆడియో

journal.window.import.source.recording.upload.prompt = ఆడియో, వీడియో, లేదా చిత్రం ఫైల్ అప్‌లోడ్ చేయండి

journal.window.import.source.strava.description = ఒక { $slot1 } డౌన్‌లోడ్ నుండి మీ వ్యాయామాలు దిగుమతి చేయండి

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = మీ { $slot1 } డౌన్‌లోడ్ { $slot2 } అప్‌లోడ్ చేయండి, లేదా దాని లోపలి { $slot3 } మాత్రమే

journal.window.import.stage.names.audio.segmenting.splitting.audio = ఆడియో విడదీస్తోంది…

journal.window.import.stage.names.cleanup.finishing.up = ముగిస్తోంది…

journal.window.import.stage.names.detection.detecting.content.type = కంటెంట్ రకాన్ని గుర్తిస్తోంది…

journal.window.import.stage.names.entities.merging.entities = ఎంటిటీలను కలుపుతోంది…

journal.window.import.stage.names.execution.reading.the.import = దిగుమతిని చదువుతోంది…

journal.window.import.stage.names.facets.merging.facets = ఫాసెట్‌లను కలుపుతోంది…

journal.window.import.stage.names.importing.reading.the.import = దిగుమతిని చదువుతోంది…

journal.window.import.stage.names.imports.copying.prior.imports = మునుపటి దిగుమతులను కాపీ చేస్తోంది…

journal.window.import.stage.names.indexing.building.search.index = సెర్చ్ ఇండెక్స్ తయారవుతోంది…

journal.window.import.stage.names.initialization.preparing = సిద్ధం చేస్తోంది…

journal.window.import.stage.names.processing.processing.entries = ఎంట్రీలు ప్రాసెస్ చేస్తోంది…

journal.window.import.stage.names.segmenting.preparing.segments = సెగ్మెంట్‌లను సిద్ధం చేస్తోంది…

journal.window.import.stage.names.segments.merging.segments = సెగ్మెంట్‌లను కలుపుతోంది…

journal.window.import.stage.names.transcribing.transcribing.audio = ఆడియోను ట్రాన్స్క్రిప్ట్‌గా మారుస్తోంది…

journal.window.import.stage.names.transcription.transcribing.audio = ఆడియోను ట్రాన్స్క్రిప్ట్‌గా మారుస్తోంది…

journal.window.import.stage.names.writing.writing.to.journal = జర్నల్‌కు రాస్తోంది…

journal.window.import.status.completed = పూర్తయింది

journal.window.import.status.conflict.already.imported = ఈ ఫైల్‌ను మీరు ఇప్పటికే దిగుమతి చేశారు. దానిలో ఒక భాగం తొలగించి ఉంటే, దాన్ని ట్రాష్ నుండి రీస్టోర్ చేయండి, లేదా దిగుమతి అంతా తొలగించి ఫైల్‌ను మళ్ళీ దిగుమతి చేయండి.

journal.window.import.status.conflict.already.started = ఈ దిగుమతి ఇప్పటికే మొదలైంది. మీ దిగుమతులలో దాని పురోగతిని చూడండి.

journal.window.import.status.conflict.changed = ఈ దిగుమతి మారింది. పేజీని రిఫ్రెష్ చేసి మళ్ళీ ప్రయత్నించండి.

journal.window.import.status.error.failed = దిగుమతి విఫలమైంది

journal.window.import.status.error.never.completed = దిగుమతి ఎప్పుడూ పూర్తి కాలేదు

journal.window.import.status.error.unavailable = దిగుమతి స్థితి అందుబాటులో లేదు

journal.window.import.status.error.unconfirmed = ఈ దిగుమతి పూర్తయిందో లేదో నిర్ధారించలేకపోయింది.

journal.window.import.status.error.with.stage = { $error } ({ $stage })

journal.window.import.status.failed = విఫలమైంది

journal.window.import.status.pending = వేచి ఉంది

journal.window.import.status.running = నడుస్తోంది

journal.window.import.status.stage.execution = ఫైల్‌ను ప్రాసెస్ చేయడం

journal.window.import.status.stage.finalization = పూర్తి చేయడం

journal.window.import.status.stage.interrupted = అంతరాయం కలిగింది

journal.window.import.status.stage.publication = మీ జర్నల్‌లో సేవ్ చేయడం

journal.window.import.status.stage.storage = సేవ్ చేసిన స్థితిని తనిఖీ చేయడం

journal.window.import.status.stage.timeout = సమయం ముగిసింది

journal.window.import.status.status.unavailable = స్థితి అందుబాటులో లేదు

journal.window.import.status.stopped = ఆగింది

journal.window.import.status.text.any.supported.file = మద్దతు ఉన్న ఏ ఫైల్ అయినా

journal.window.import.status.text.failed = విఫలమైంది

journal.window.import.status.text.paste.the.full.path.to.your = మీ ఫోల్డర్ పూర్తి పాత్ పేస్ట్ చేయండి

journal.window.import.status.text.please.provide.a.file.or.paste = దయచేసి ఫైల్ ఇవ్వండి లేదా టెక్స్ట్ పేస్ట్ చేయండి

journal.window.import.status.text.select.a.file.to.import = జర్నల్‌లోకి దిగుమతి చేయడానికి ఫైల్ ఎంచుకోండి

journal.window.import.status.text.the.date.is.required.before.starting = దిగుమతి స్టార్ట్ చేయడానికి ముందు తేదీ తప్పనిసరి.

journal.window.import.status.text.unknown.error = తెలియని లోపం

journal.window.import.status.text.validation.failed = తనిఖీ విఫలమైంది

journal.window.import.status.unconfirmed = నిర్ధారించబడలేదు

journal.window.import.strings.activities.activities = కార్యకలాపాలు

journal.window.import.strings.artifact.paths.artifact.paths = ఆర్టిఫ్యాక్ట్ పాత్‌లు

journal.window.import.strings.body.didnt.start.didn.t.start = స్టార్ట్ కాలేదు

journal.window.import.strings.body.failed.not.brought.in = దిగుమతి కాలేదు

journal.window.import.strings.body.partly.saved.partly.saved = పాక్షికంగా సేవ్ అయింది

journal.window.import.strings.body.stopped.stopped = ఆగింది

journal.window.import.strings.check.status.check.status = స్థితిని తనిఖీ చేయండి

journal.window.import.strings.checking.status.checking.status = స్థితిని తనిఖీ చేస్తోంది…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = జర్నల్‌ల మధ్య మీ గుర్తింపు వేరు

journal.window.import.strings.completed.at.completed.at = పూర్తయిన సమయం

journal.window.import.strings.completed.completed = పూర్తయింది

journal.window.import.strings.created.files.created.files = సృష్టించిన ఫైళ్లు

journal.window.import.strings.date.range.date.range = తేదీ పరిధి

journal.window.import.strings.date.source.date.source = తేదీ మూలం

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = దిగుమతి సమయం (ఫోటోలో తేదీ లేదు)

journal.window.import.strings.date.source.owner.chosen.by.you = మీరు ఎంచుకున్నది

journal.window.import.strings.date.source.photo.from.photo = ఫోటో నుండి

journal.window.import.strings.decisions.decisions = నిర్ణయాలు

journal.window.import.strings.delete.import.delete.this.import = ఈ దిగుమతిని తొలగించండి

journal.window.import.strings.detected.time.detected.time = గుర్తించిన సమయం

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = దిగుమతి వివరాలు చూపడం సాధ్యం కాలేదు

journal.window.import.strings.entities.entities = ఎంటిటీలు

journal.window.import.strings.entries.entries = ఎంట్రీలు

journal.window.import.strings.error.error = లోపం

journal.window.import.strings.facets.facets = ఫాసెట్‌లు

journal.window.import.strings.failed.at.failed.at = విఫలమైన సమయం

journal.window.import.strings.failed.failed = విఫలమైంది

journal.window.import.strings.failed.line.failed.while.processing = ప్రాసెస్ చేస్తూ విఫలమైంది

journal.window.import.strings.failed.stage.failed.stage = విఫలమైన దశ

journal.window.import.strings.file.file = ఫైల్

journal.window.import.strings.file.size.file.size = ఫైల్ పరిమాణం

journal.window.import.strings.files.created.files.created = ఫైళ్లు సృష్టించబడ్డాయి

journal.window.import.strings.files.files = ఫైల్‌లు

journal.window.import.strings.has.gaps.contains.gaps = ఖాళీలు ఉన్నాయి

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = చిత్రం విజువల్ వివరణ లేకుండా సేవ్ అయింది

journal.window.import.strings.import.time.import.time = దిగుమతి సమయం

journal.window.import.strings.imports.imports = దిగుమతులు

journal.window.import.strings.merge.highlights.merge.highlights = కలిపిన వివరాల్లో ముఖ్యమైనవి

journal.window.import.strings.merge.summary.merge.summary = కలిపిన వివరాల సారాంశం

journal.window.import.strings.mime.type.mime.type = mime రకం

journal.window.import.strings.not.started.not.started = స్టార్ట్ కాలేదు

journal.window.import.strings.nothing.to.import.nothing.to.import = దిగుమతి చేయడానికి ఏమీ లేదు

journal.window.import.strings.original.file.original.file = అసలు ఫైల్

journal.window.import.strings.pending.pending = వేచి ఉంది

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = ఫోటోలో తేదీ లేదు · దిగుమతి సమయాన్ని వాడింది

journal.window.import.strings.preparing.preview.preparing.preview = ప్రివ్యూ సిద్ధం చేస్తోంది…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = ప్రివ్యూ సిద్ధం కాలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.import.strings.preview.import.preview.import = దిగుమతి ప్రివ్యూ

journal.window.import.strings.processing.facts.processing.facts = ప్రాసెసింగ్ వివరాలు

journal.window.import.strings.processing.processing =ప్రాసెస్ అవుతోంది…

journal.window.import.strings.profile.link.review.profile.settings = ప్రొఫైల్ సెట్టింగ్‌లు సమీక్షించండి

journal.window.import.strings.raw.payload.raw.payload = ముడి పేలోడ్

journal.window.import.strings.running.running = నడుస్తోంది

journal.window.import.strings.saved.saved = సేవ్ అయింది

journal.window.import.strings.segments.segments = సెగ్మెంట్‌లు

journal.window.import.strings.setting.setting = సందర్భం

journal.window.import.strings.source.source = మూలం

journal.window.import.strings.staged.entities.staged.entities = విడిగా నిలిచి ఉన్న ఎంటిటీలు (జర్నల్‌లో చేర్చలేదు)

journal.window.import.strings.staging.staging = స్టేజింగ్

journal.window.import.strings.start.import.start.import = దిగుమతి స్టార్ట్ చేయండి

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = దిగుమతి మొదలైందో లేదో నిర్ధారించలేకపోయింది. ఇంకేమైనా చేసే ముందు స్థితిని చూడండి.

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = ఫైల్ సేవ్ అయింది. కానీ దిగుమతి మొదలైందో లేదో దాని చరిత్రలో స్పష్టంగా లేదు.

journal.window.import.strings.start.unknown.start.status.unknown = స్టార్ట్ స్థితి తెలియదు

journal.window.import.strings.starting.starting = స్టార్ట్ అవుతోంది…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = దిగుమతి స్థితి లోడ్ కాలేదు. మళ్ళీ తనిఖీ చేయండి.

journal.window.import.strings.status.unavailable.import.status.unavailable = దిగుమతి స్థితి అందుబాటులో లేదు

journal.window.import.strings.summary.errors.summary.errors = సారాంశ లోపాలు

journal.window.import.strings.target.day.target.day = లక్ష్య రోజు

journal.window.import.strings.unavailable.pages.unavailable.pages = అందుబాటులో లేని పేజీలు

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = ఈ దిగుమతి పూర్తయిందో లేదో నిర్ధారించలేకపోయింది.

journal.window.import.strings.unconfirmed.import.unconfirmed = దిగుమతి నిర్ధారించబడలేదు

journal.window.import.strings.untimed.transcript = ఈ ఫైల్‌లో మాట్లాడిన వంతులకు సమయాలు కనిపించలేదు. అందుకే ప్రతి పంక్తినీ అలాగే ఉంచి, దిగుమతి మొదలైన సమయానికి ఒకే సెగ్మెంట్‌గా చేరింది. మీ ట్రాన్స్క్రిప్ట్‌లలోని సమయాల ఫార్మాట్‌ను జర్నల్ ఇంకా చదవలేకపోతే, { $ask_start }దాన్ని చేర్చమని మమ్మల్ని అడగండి{ $ask_end }.

journal.window.import.strings.upload.facts.upload.facts = అప్‌లోడ్ వివరాలు

journal.window.import.strings.uploaded.at.uploaded.at = అప్‌లోడ్ అయిన సమయం

journal.window.import.strings.view.day.view.that.day = ఆ రోజు చూడండి

journal.window.import.switcher.lede = మీరు తీసుకురావాలని ఎంచుకున్న ఫైళ్లు, ఎగుమతులు.

journal.window.import.switcher.review.sr = ({ $count } సమీక్షించడానికి సిద్ధంగా ఉన్నాయి)

journal.window.import.transfer.action.cancel = రద్దు చేయండి

journal.window.import.transfer.browser.note = పూర్తయ్యే వరకు ఈ పేజీని తెరిచి ఉంచండి. ఆగితే ఈ బ్రౌజర్‌లో అదే ఫైల్‌ను మళ్ళీ ఎంచుకుంటే ఆగిన చోటు నుండే కొనసాగుతుంది.

journal.window.import.transfer.checking = { $filename } · పూర్తి ఫైల్‌ను తనిఖీ చేస్తోంది

journal.window.import.transfer.detail.progress = { $filename } · మొత్తం { $total }లో { $sent } ({ $percent }%)

journal.window.import.transfer.discard.action = అప్‌లోడ్‌ను వదలండి

journal.window.import.transfer.discard.body.device = ఇప్పటివరకు మీ జర్నల్‌కు అప్‌లోడ్ అయిన { $sent } వదిలివేయబడుతుంది. మీరు అప్‌లోడ్‌ను మళ్ళీ మొదలుపెట్టాలి. మీ { $device }లో ఏదీ మారదు.

journal.window.import.transfer.discard.body.empty = ఈ అప్‌లోడ్ ఆగుతుంది. మీరు దీన్ని మళ్ళీ మొదలుపెట్టాలి. మీ పరికరంలో ఏదీ మారదు.

journal.window.import.transfer.discard.body.generic = ఇప్పటివరకు మీ జర్నల్‌కు అప్‌లోడ్ అయిన { $sent } వదిలివేయబడుతుంది. మీరు అప్‌లోడ్‌ను మళ్ళీ మొదలుపెట్టాలి. మీ పరికరంలో ఏదీ మారదు.

journal.window.import.transfer.discard.keep.paused = పాజ్ అయిన అప్‌లోడ్‌ను ఉంచండి

journal.window.import.transfer.discard.keep.uploading = అప్‌లోడ్ కొనసాగించండి

journal.window.import.transfer.discard.title = ఈ అప్‌లోడ్‌ను వదలాలా?

journal.window.import.transfer.error.expired = ఈ పూర్తి కాని దిగుమతి ఇక తెరిచి లేదు. మొదటి నుండి ప్రారంభించడానికి మళ్ళీ ప్రయత్నించండి.

journal.window.import.transfer.error.integrity = ఫైల్ చెక్కుచెదరకుండా చేరలేదు. మళ్ళీ పంపడానికి ప్రయత్నించండి.

journal.window.import.transfer.error.no.space = ఈ { $total } ఫైల్‌కు ప్రస్తుతం సరిపడా చోటు లేదు. మీ జర్నల్ ఉన్న చోట ఖాళీ చేయండి లేదా పూర్తి కాని దిగుమతులను రద్దు చేసి మళ్ళీ ప్రయత్నించండి.

journal.window.import.transfer.paused.device.detail = { $filename } · మొత్తం { $total }లో { $sent } · మీ { $device } నుండి మళ్ళీ పంపినప్పుడు ఇక్కడి నుండే కొనసాగుతుంది

journal.window.import.transfer.paused.device.heading = పాజ్ అయింది · మీ { $device } నుండి

journal.window.import.transfer.paused.generic.detail = { $filename } · మొత్తం { $total }లో { $sent } · మళ్ళీ పంపినప్పుడు ఇక్కడి నుండే కొనసాగుతుంది

journal.window.import.transfer.paused.generic.heading = పాజ్ అయింది · పెయిర్ అయిన పరికరం నుండి

journal.window.import.transfer.paused.other.browser.detail = { $filename } · మొత్తం { $total }లో { $sent } · ఇక్కడి నుండి కొనసాగడానికి ఆ బ్రౌజర్‌లో అదే ఫైల్‌ను మళ్ళీ ఎంచుకోండి

journal.window.import.transfer.paused.other.browser.heading = పాజ్ అయింది · ఒక బ్రౌజర్ నుండి

journal.window.import.transfer.paused.retrying.detail = { $filename } · మొత్తం { $total }లో { $sent } · ఈ పేజీ తెరిచి ఉన్నంత వరకు ప్రయత్నిస్తూనే ఉంటుంది

journal.window.import.transfer.paused.this.browser.detail = { $filename } · మొత్తం { $total }లో { $sent } · ఇక్కడి నుండి కొనసాగడానికి ఈ బ్రౌజర్‌లో అదే ఫైల్‌ను మళ్ళీ ఎంచుకోండి

journal.window.import.transfer.paused.this.browser.heading = పాజ్ అయింది · ఈ బ్రౌజర్ నుండి

journal.window.import.transfer.receiving.browser = బ్రౌజర్ నుండి స్వీకరిస్తోంది

journal.window.import.transfer.receiving.device = మీ { $device } నుండి స్వీకరిస్తోంది

journal.window.import.transfer.receiving.generic = పెయిర్ అయిన పరికరం నుండి స్వీకరిస్తోంది

journal.window.import.transfer.sending.this.browser = ఈ బ్రౌజర్ నుండి పంపుతోంది

journal.window.import.unit.record = నమోదు

journal.window.import.unit.records = నమోదులు

journal.window.import.upload.accepted.formats = { $formats } అంగీకరిస్తుంది

journal.window.import.upload.duplicate.running = ఈ దిగుమతి ఇప్పటికే నడుస్తోంది.

journal.window.import.upload.duplicate.running.named = ఈ దిగుమతి { $import_id } పేరుతో ఇప్పటికే నడుస్తోంది.

journal.window.import.upload.duplicate.saved = ఈ ఫైల్ ఇప్పటికే స్టేజ్ అయింది.

journal.window.import.upload.duplicate.saved.named = ఈ ఫైల్ { $import_id } పేరుతో ఇప్పటికే స్టేజ్ అయింది.

journal.window.import.upload.saved.named = { $name }: సేవ్ అయింది

journal.window.import.upload.saved.setup.unconfirmed = { $name }: సేవ్ అయింది, కానీ దిగుమతి సెటప్ నిర్ధారణ కాలేదు. దీన్ని మళ్ళీ ఎంచుకునే ముందు మీ దిగుమతులు సరిచూడండి.

journal.window.import.visible.text.a.short.note.about.what.this = తర్వాత సులభంగా వెతికేలా, ఇది ఏమిటో చెప్పే ఒక చిన్న గమనిక

journal.window.import.visible.text.checking.import = దిగుమతిని తనిఖీ చేస్తోంది…

journal.window.import.visible.text.completed = పూర్తయింది

journal.window.import.visible.text.configure.and.start = ఆప్షన్‌లు

journal.window.import.visible.text.contains.gaps = ఖాళీలు ఉన్నాయి

journal.window.import.visible.text.content = కంటెంట్

journal.window.import.visible.text.couldn.t.check.status.reload.to = స్థితిని తనిఖీ చేయలేకపోయింది. పేజీని మళ్ళీ లోడ్ చేసి ప్రయత్నించండి.

journal.window.import.visible.text.couldn.t.load.import.details = దిగుమతి వివరాలు లోడ్ కాలేదు.

journal.window.import.visible.text.couldn.t.load.more.imports = ఇంకా దిగుమతులు లోడ్ కాలేదు.

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = ఈ ఎంపిక లోడ్ కాలేదు. మళ్ళీ ప్రయత్నించడానికి దిగుమతిని తిరిగి తెరవండి.

journal.window.import.visible.text.couldn.t.save.this.choice.try = ఈ ఎంపికను సేవ్ చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.import.visible.text.date.range = తేదీ పరిధి:

journal.window.import.visible.text.drop.a.file.here.or.choose = ఇక్కడ ఫైల్ వదలండి లేదా ఒకటి ఎంచుకోండి

journal.window.import.visible.text.duration = నిడివి:

journal.window.import.visible.text.entities.seeded = సృష్టించిన ఎంటిటీలు:

journal.window.import.visible.text.entries.written = రాసిన ఎంట్రీలు:

journal.window.import.visible.text.error = లోపం:

journal.window.import.visible.text.error.loading.content = కంటెంట్ లోడ్ లోపం

journal.window.import.visible.text.error.loading.content.variant2 = కంటెంట్ లోడ్ లోపం

journal.window.import.visible.text.folder.saved.but.import.setup.could = ఫోల్డర్ సేవ్ అయింది, కానీ దిగుమతి సెటప్ నిర్ధారణ కాలేదు. దీన్ని మళ్ళీ ఎంచుకునే ముందు మీ దిగుమతులు సరిచూడండి.

journal.window.import.visible.text.import.id = దిగుమతి ఐడీ:

journal.window.import.visible.text.leave.this.empty.to.use.recording = రికార్డింగ్ ఫైల్ పేర్లు వాడాలంటే దీన్ని ఖాళీగా ఉంచండి. మానిఫెస్ట్, దాని రికార్డింగ్‌లు ఎంచుకున్న ఫోల్డర్‌లో కలిసి ఉండాలి. మానిఫెస్ట్ తన సమయాలు చెప్పవచ్చు.

journal.window.import.visible.text.loading = లోడ్ అవుతోంది…

journal.window.import.visible.text.loading.content = కంటెంట్ లోడ్ అవుతోంది…

journal.window.import.visible.text.loading.imports = దిగుమతులు లోడ్ అవుతున్నాయి…

journal.window.import.visible.text.no.content.available = కంటెంట్ అందుబాటులో లేదు

journal.window.import.visible.text.no.creation.date.was.found.in = ఈ ఫైల్‌లో తయారైన తేదీ కనబడలేదు. దాని తేదీ ఎంచుకోండి, లేదా అప్‌లోడ్ తేదీని ఉంచండి.

journal.window.import.visible.text.no.items.found = అంశాలు దొరకలేదు

journal.window.import.visible.text.optional = (ఐచ్ఛికం)

journal.window.import.visible.text.original.saved.description.unavailable = అసలు సేవ్ అయింది (వివరణ అందుబాటులో లేదు)

journal.window.import.visible.text.overview = అవలోకనం

journal.window.import.visible.text.overview.unavailable = అవలోకనం అందుబాటులో లేదు

journal.window.import.visible.text.paste.text.or.drop.a.file = టెక్స్ట్ పేస్ట్ చేయండి లేదా ఫైల్‌ను లాగి వదలండి. దిగుమతికి ముందు తేదీని నిర్ధారించండి.

journal.window.import.visible.text.preparing.preview = ప్రివ్యూ సిద్ధం చేస్తోంది…

journal.window.import.visible.text.preview.import = దిగుమతి ప్రివ్యూ

journal.window.import.visible.text.preview.then.merge.your.archive = ప్రివ్యూ చూసి, మీ ఆర్కైవ్ జత చేయండి

journal.window.import.visible.text.preview.your.recordings = మీ రికార్డింగ్‌ల ప్రివ్యూ చూడండి

journal.window.import.visible.text.progress = ప్రోగ్రెస్

journal.window.import.visible.text.ready.to.sync.recordings.into.your = రికార్డింగ్‌లను మీ జర్నల్‌లోకి సింక్ చేయడానికి సిద్ధం.

journal.window.import.visible.text.saving.folder.this.can.take.a = ఫోల్డర్ సేవ్ చేస్తోంది… పెద్ద ఫోల్డర్‌కు కాసేపు పట్టవచ్చు.

journal.window.import.visible.text.select.this.tab.to.browse.imported = దిగుమతి అయిన కంటెంట్ బ్రౌజ్ చేయడానికి ఈ ట్యాబ్ ఎంచుకోండి

journal.window.import.visible.text.stalled = ఇరుక్కుంది

journal.window.import.visible.text.stalled.no.updates.in.minutes = ఇరుక్కుంది: 10 నిమిషాలుగా అప్‌డేట్‌లు లేవు.

journal.window.import.visible.text.start.import = దిగుమతి స్టార్ట్ చేయండి

journal.window.import.visible.text.starting = స్టార్ట్ అవుతోంది

journal.window.import.visible.text.status.unavailable = స్థితి అందుబాటులో లేదు

journal.window.import.visible.text.still.working = ఇంకా పని చేస్తోంది…

journal.window.import.visible.text.the.zip.includes.your.settings.and = ZIPలో మీ సెట్టింగ్‌లు, క్రెడెన్షియల్స్ ఉంటాయి. ప్రాసెసింగ్ లాగ్‌లు, తిరిగి తయారు చేయగల ఇండెక్స్‌లు, కాష్‌లు, లాక్‌లు, తాత్కాలిక ఫైళ్లు అందులో ఉండవు. కలిపినప్పుడు, అందుకునే జర్నల్ సెట్టింగ్‌లు, కనెక్షన్‌లు అలాగే ఉంటాయి.

journal.window.import.visible.text.this.import.could.not.be.confirmed = ఈ దిగుమతి నిర్ధారణ కాలేదు. దీన్ని మళ్ళీ ఎంచుకునే ముందు మీ దిగుమతులు సరిచూడండి.

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = ఈ దిగుమతి పూర్తయిందో లేదో నిర్ధారించలేకపోయింది.

journal.window.import.visible.text.this.pdf.uses.its.own.dates = ఈ { $slot1 } కోసం అందులోని తేదీలనే వాడుతుంది. మీరు ఈ ఫైల్‌కు తేదీని ఎంచుకోవచ్చు.

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = ఈ జర్నల్ నుండి కాపీ తీసుకోవడానికి ఎగుమతి పేజీలో దాన్ని సిద్ధం చేయండి.

journal.window.import.visible.text.turn.this.on.if.you.want = ఇది ఈ దిగుమతికీ, ఇకపై చేసే ఈ రకం దిగుమతులకూ వర్తిస్తుంది. ఆఫ్‌లో ఉంటే, అప్‌లోడ్ చేసిన కాపీలను చదివాక మీ జర్నల్ నుంచి తీసేస్తుంది. మునుపటి దిగుమతులు అలాగే ఉంటాయి.

journal.window.import.visible.text.unconfirmed = నిర్ధారించబడలేదు

journal.window.import.visible.text.unknown.import.source = తెలియని దిగుమతి మూలం

journal.window.import.visible.text.upload.your.file = మీ ఫైల్‌ను అప్‌లోడ్ చేయండి

journal.window.import.visible.text.uploading.your.file.keep.this.page = మీ ఫైల్ అప్‌లోడ్ అవుతోంది… అది పూర్తి అయ్యే వరకు ఈ పేజీ తెరిచి ఉంచండి.

journal.window.import.visible.text.validate = తనిఖీ చేయండి

journal.window.import.visible.text.validating = తనిఖీ చేస్తోంది

journal.window.import.waiting.heading = మీ సమీక్ష కోసం వేచి ఉన్నాయి

journal.window.import.waiting.review = సమీక్షించండి

journal.window.import.window.explanation.could.not.preview.this.import = ఈ దిగుమతి ప్రివ్యూ చూడలేకపోయింది

journal.window.import.window.explanation.failed.to.save.import = దిగుమతి సేవ్ కాలేదు

journal.window.import.window.explanation.failed.to.save.import.settings = దిగుమతి సెట్టింగ్‌లు సేవ్ కాలేదు

journal.window.import.window.explanation.failed.to.start.import = దిగుమతి స్టార్ట్ కాలేదు

journal.window.import.window.explanation.malformed.import.history.response = దిగుమతి చరిత్ర రెస్పాన్స్ ఆకృతి తప్పు

journal.window.import.window.explanation.stalled.no.updates.in.minutes = ఇరుక్కుంది: 10 నిమిషాలుగా అప్‌డేట్‌లు లేవు

journal.window.import.window.explanation.thinking.progress.is.unavailable = ఆలోచన ప్రోగ్రెస్ అందుబాటులో లేదు

journal.window.ingest.notice.app.newer = దాని solstone యాప్ మీ జర్నల్ కంటే కొత్తది. మీ జర్నల్ అప్‌డేట్ చేయండి.

journal.window.ingest.notice.app.older = దాని solstone యాప్ మీ జర్నల్‌కు చాలా పాతది. దానిపై solstone యాప్ అప్‌డేట్ చేయండి.

journal.window.ingest.notice.cleared.named = మీ జర్నల్ { $device_name } నుండి అప్‌లోడ్‌లను మళ్ళీ తీసుకుంటోంది

journal.window.ingest.notice.cleared.unnamed = మీ జర్నల్ మీ పరికరాల్లో ఒకదాని నుండి అప్‌లోడ్‌లను మళ్ళీ తీసుకుంటోంది

journal.window.ingest.notice.raised.named = మీ జర్నల్ { $device_name } నుండి వచ్చే అప్‌లోడ్‌లను తిరస్కరిస్తోంది

journal.window.ingest.notice.raised.unnamed = మీ జర్నల్ మీ పరికరాల్లో ఒకదాని నుండి వచ్చే అప్‌లోడ్‌లను తిరస్కరిస్తోంది

journal.window.ingest.notice.tmux.newer = దానిపై solstone for tmux మీ జర్నల్ కంటే కొత్తది. మీ జర్నల్ అప్‌డేట్ చేయండి.

journal.window.ingest.notice.tmux.older = దానిపై solstone for tmux మీ జర్నల్‌కు చాలా పాతది. solstone for tmux అప్‌డేట్ చేయండి.

journal.window.link.absent = అది మీ జర్నల్‌లో లేదు.

journal.window.link.back = ← వెనుకకు

journal.window.link.heading = ఈ మూలం తెరవలేం

journal.window.link.invalid = మీ జర్నల్ ఈ లింక్‌ను అనుసరించదు.

journal.window.link.open.journal = మీ జర్నల్‌ను తెరవండి

journal.window.link.read.error = మీ జర్నల్ ఈ మూలాన్ని తనిఖీ చేయలేకపోయింది.

journal.window.link.try.again = మళ్ళీ ప్రయత్నించండి

journal.window.link.unsupported = మీ జర్నల్ ఈ రకం మూలం చూపలేదు.

journal.window.link.wrong.journal.detail = అది మరో జర్నల్‌ది కావచ్చు, లేదా లింక్ మారి ఉండవచ్చు.

journal.window.link.wrong.journal.heading = ఈ లింక్ ఇక్కడ తెరవలేం.

journal.window.stored.attachment.entry.numbered.audio = { $title } (రికార్డింగ్ { $index })

journal.window.stored.attachment.entry.numbered.pdf = { $title } (PDF { $index })

journal.window.stored.attachment.entry.numbered.video = { $title } (వీడియో { $index })

journal.window.stored.body.summary.activities.no.facet = { $quantity ->
    [one] మీ జర్నల్‌లోని ఆ భాగానికి ఫాసెట్ లేనందున, 1 వ్యాయామం, నిద్ర రాత్రి లేదా మైండ్‌ఫుల్ సెషన్ కార్యకలాపాల వ్యూలో కనిపించదు.
   *[other] మీ జర్నల్‌లోని ఆ భాగాలకు ఫాసెట్ లేనందున, వ్యాయామాలు, నిద్ర రాత్రులు, మైండ్‌ఫుల్ సెషన్‌లలో { $count } కార్యకలాపాల వ్యూలో కనిపించవు.
}

journal.window.stored.body.summary.activities.refreshed =
    { $quantity ->
        [one] 1 వ్యాయామం, నిద్ర రాత్రి లేదా మైండ్‌ఫుల్ సెషన్ ఈ దిగుమతిలో మారిన సమయాలు లేదా రకంతో ఇప్పుడు కనిపిస్తోంది.
       *[other] వ్యాయామాలు, నిద్ర రాత్రులు, మైండ్‌ఫుల్ సెషన్‌లలో { $count } ఈ దిగుమతిలో మారిన సమయాలు లేదా రకాలతో ఇప్పుడు కనిపిస్తున్నాయి.
    }

journal.window.stored.body.summary.activities.refused = కొన్ని వ్యాయామాలు, నిద్ర రాత్రులు, లేదా మైండ్‌ఫుల్‌నెస్ సెషన్‌లను చూపడం సాధ్యం కాలేదు. అవి కనిపించాల్సిన చోటు: { $facets }. తర్వాతి దిగుమతి మళ్ళీ ప్రయత్నిస్తుంది.

journal.window.stored.body.summary.activities.shown =
    { $quantity ->
        [one] 1 వ్యాయామం, నిద్ర రాత్రి లేదా మైండ్‌ఫుల్ సెషన్ ఇప్పుడు తన రోజున కనిపిస్తుంది.
       *[other] వ్యాయామాలు, నిద్ర రాత్రులు, మైండ్‌ఫుల్ సెషన్‌లలో { $count } ఇప్పుడు తమ రోజుల్లో కనిపిస్తాయి.
    }

journal.window.stored.body.summary.counts.base = { $written } రాయబడ్డాయి, { $unchanged } మారలేదు, { $unreadable } చదవలేనివి, వదిలివేయబడ్డాయి.

journal.window.stored.body.summary.counts.stayed = { $written } రాయబడ్డాయి, { $unchanged } మారలేదు, { $stayed_deleted } తొలగించినవిగా ఉన్నాయి, { $unreadable } చదవలేనివి, వదిలివేయబడ్డాయి.

journal.window.stored.body.summary.deferred =
    { $quantity ->
        [one] { $source } 1 ఎంట్రీని అర్ధరాత్రి అవతలి వైపుకు తరలించింది; మీ జర్నల్ మొదట సేవ్ చేసిన సమయాన్ని ఉంచుకుంటుంది.
       *[other] { $source } { $count } ఎంట్రీలను అర్ధరాత్రి అవతలి వైపుకు తరలించింది; మీ జర్నల్ మొదట సేవ్ చేసిన సమయాలను ఉంచుకుంటుంది.
    }

journal.window.stored.body.summary.earlier.waiting =
    { $quantity ->
        [one] ముందటి 1 Strava వ్యాయామం ఇంకా అప్‌డేట్ కాలేదు, కాబట్టి అది అప్‌డేట్ అయ్యే వరకు ఈ దిగుమతి చేర్చిన దాని పక్కన రెండుసార్లు కనిపించవచ్చు.
       *[other] ముందటి { $count } Strava వ్యాయామాలు ఇంకా అప్‌డేట్ కాలేదు, కాబట్టి అవి అప్‌డేట్ అయ్యే వరకు ఈ దిగుమతి చేర్చిన దాని పక్కన రెండుసార్లు కనిపించవచ్చు.
    }

journal.window.stored.body.summary.entries.stayed.deleted =
    { $quantity ->
        [one] 1 ఎంట్రీ చేర్చబడలేదు, ఎందుకంటే అది చెందిన జర్నల్ భాగాన్ని మీరు తొలగించారు.
       *[other] { $count } ఎంట్రీలు చేర్చబడలేదు, ఎందుకంటే అవి చెందిన జర్నల్ భాగాన్ని మీరు తొలగించారు.
    }

journal.window.stored.body.summary.facet.chosen = కొత్త నమోదులు { $facet } ఫాసెట్‌లో ఉంచబడ్డాయి.

journal.window.stored.body.summary.facet.none = ఈ దిగుమతికి ఫాసెట్ ఎంచుకోలేదు. మీ జర్నల్ మొత్తాన్ని చదవగల ఏజెంట్ మాత్రమే ఫాసెట్ లేని నమోదులను చదవగలదు. ఎంచుకున్న ఫాసెట్‌లకే పరిమితమైన ఏజెంట్‌కు వాటిని చదవడం సాధ్యం కాదు.

journal.window.stored.body.summary.facets.another = మరో ఫాసెట్

journal.window.stored.body.summary.facets.earlier.only = ముందటి నమోదు

journal.window.stored.body.summary.facets.many = మీ { $rest }, { $last } ఫాసెట్‌లు

journal.window.stored.body.summary.facets.one = మీ { $facet } ఫాసెట్

journal.window.stored.body.summary.facets.with.earlier = { $named }, ముందటి నమోదు

journal.window.stored.body.summary.heading = # { $source } దిగుమతి

journal.window.stored.body.summary.held.back.reading =
    { $quantity ->
        [one] 1 కొలత చేర్చబడలేదు, ఎందుకంటే అది చెందిన జర్నల్ భాగాన్ని చదవడం సాధ్యం కాలేదు.
       *[other] { $count } కొలతలు చేర్చబడలేదు, ఎందుకంటే అవి చెందిన జర్నల్ భాగాన్ని చదవడం సాధ్యం కాలేదు.
    }

journal.window.stored.body.summary.hole.converging = - { $endpoint }, { $place }: ఆ తర్వాత Oura లో మారింది, జర్నల్ దాన్ని కొత్త సమయానికి తరలించడం పూర్తి కాలేదు; ఆ రోజును మళ్ళీ అడిగే దిగుమతి దాన్ని పూర్తి చేస్తుంది

journal.window.stored.body.summary.hole.deferred = - { $endpoint }, { $place }: Oura దీన్ని అర్ధరాత్రి అవతలికి తరలించింది; మీ జర్నల్ మొదట సేవ్ చేసిన సమయం ఉంచుకుంటుంది

journal.window.stored.body.summary.hole.held.back = - { $endpoint }, { $place }: ఇంకా చేర్చలేదు: జర్నల్‌లో చదవలేని భాగంలో ఇది ఇప్పటికే ఉండవచ్చు; ఆ రోజును మళ్ళీ అడిగే దిగుమతి మళ్ళీ ప్రయత్నిస్తుంది

journal.window.stored.body.summary.hole.moved.far = - { $endpoint }, { $place }: Oura దీన్ని ఒక రోజు కంటే ఎక్కువ తరలించింది; మీ జర్నల్ దీన్ని మొదట సేవ్ అయిన చోటే ఉంచుకుంటుంది

journal.window.stored.body.summary.hole.record.refused = - { $endpoint }, { $place }: దాని రోజున చూపలేకపోయింది; ఆ రోజును మళ్ళీ అడిగే దిగుమతి మళ్ళీ ప్రయత్నిస్తుంది

journal.window.stored.body.summary.hole.unreadable = - { $endpoint }, { $place }: ఇది చెందే జర్నల్ భాగాన్ని చదవడం సాధ్యం కాలేదు; ఆ రోజును మళ్ళీ అడిగే దిగుమతి మళ్ళీ ప్రయత్నిస్తుంది

journal.window.stored.body.summary.joined.hidden =
    { $quantity ->
        [one] 1 నమోదు మీరు దాచిన వ్యాయామంలో చేరింది, కాబట్టి అది కూడా దాచబడింది.
       *[other] { $count } నమోదులు మీరు దాచిన వ్యాయామంలో చేరాయి, కాబట్టి అవి కూడా దాచబడ్డాయి.
    }

journal.window.stored.body.summary.kept.facet =
    { $quantity ->
        [one] మీ జర్నల్‌లో 1 భాగం ముందటి దిగుమతి నుండి ఫాసెట్‌ను ఇప్పటికే కలిగి ఉంది, కాబట్టి ఈ దిగుమతి చేర్చినది ఆ ఫాసెట్ కింద కూడా చదవవచ్చు.
       *[other] మీ జర్నల్‌లో { $count } భాగాలు ముందటి దిగుమతి నుండి ఫాసెట్‌ను ఇప్పటికే కలిగి ఉన్నాయి, కాబట్టి ఈ దిగుమతి చేర్చినది ఆ ఫాసెట్ కింద కూడా చదవవచ్చు.
    }

journal.window.stored.body.summary.kept.unfiled = కొన్ని ముందటి నమోదులు ఫాసెట్ లేకుండా ఉండిపోయాయి. మీ జర్నల్ అంతా చదవగల ఏజెంట్ మాత్రమే వాటిని చదవగలదు.

journal.window.stored.body.summary.listed.moved = { $quantity ->
    [one] కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్న 1 నమోదు ఈ దిగుమతి ఫాసెట్‌కు తరలింది. ఇంతకుముందు ఉన్న చోటు: { $facets }.
   *[other] కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్న { $count } నమోదులు ఈ దిగుమతి ఫాసెట్‌కు తరలాయి. ఇంతకుముందు ఉన్న చోటు: { $facets }.
}

journal.window.stored.body.summary.listed.over.none.none.shown =
    { $quantity ->
        [one] ఇప్పటికే జాబితాలో ఉన్నది ఏదీ తరలలేదు: 1 నమోదు తరలి ఉండేది, మీకు ఏదీ చూపలేదు.
       *[other] ఇప్పటికే జాబితాలో ఉన్నది ఏదీ తరలలేదు: { $count } నమోదులు తరలి ఉండేవి, మీకు ఏదీ చూపలేదు.
    }

journal.window.stored.body.summary.listed.over.none.shown =
    { $quantity ->
        [one] ఇప్పటికే జాబితాలో ఉన్నది ఏదీ తరలలేదు: 1 నమోదు తరలి ఉండేది, మీకు { $shown } చెప్పబడింది.
       *[other] ఇప్పటికే జాబితాలో ఉన్నది ఏదీ తరలలేదు: { $count } నమోదులు తరలి ఉండేవి, మీకు { $shown } చెప్పబడింది.
    }

journal.window.stored.body.summary.listed.over.some.none.shown =
    { $quantity ->
        [one] ఇప్పటికే జాబితాలో ఉన్న మిగిలినది అక్కడే ఉంది: మొత్తం 1 నమోదు తరలి ఉండేది, మీకు ఏదీ చూపలేదు.
       *[other] ఇప్పటికే జాబితాలో ఉన్న మిగిలినది అక్కడే ఉంది: మొత్తం { $count } నమోదులు తరలి ఉండేవి, మీకు ఏదీ చూపలేదు.
    }

journal.window.stored.body.summary.listed.over.some.shown =
    { $quantity ->
        [one] ఇప్పటికే జాబితాలో ఉన్న మిగిలినది అక్కడే ఉంది: మొత్తం 1 నమోదు తరలి ఉండేది, మీకు { $shown } చెప్పబడింది.
       *[other] ఇప్పటికే జాబితాలో ఉన్న మిగిలినది అక్కడే ఉంది: మొత్తం { $count } నమోదులు తరలి ఉండేవి, మీకు { $shown } చెప్పబడింది.
    }

journal.window.stored.body.summary.metric.daily.activity = రోజువారీ కార్యకలాపం

journal.window.stored.body.summary.metric.daily.cardiovascular.age = గుండె-రక్తనాళాల వయసు

journal.window.stored.body.summary.metric.daily.readiness = సిద్ధత

journal.window.stored.body.summary.metric.daily.resilience = తట్టుకునే శక్తి

journal.window.stored.body.summary.metric.daily.sleep = నిద్ర స్కోర్‌లు

journal.window.stored.body.summary.metric.daily.spo2 = రక్తంలో ఆక్సిజన్

journal.window.stored.body.summary.metric.daily.stress = ఒత్తిడి

journal.window.stored.body.summary.metric.heartrate = గుండె రేటు

journal.window.stored.body.summary.metric.rest.mode.period = విశ్రాంతి కాలాలు

journal.window.stored.body.summary.metric.ring.configuration = రింగ్ వివరాలు

journal.window.stored.body.summary.metric.session = సెషన్‌లు

journal.window.stored.body.summary.metric.sleep.time = సూచించిన పడుకునే సమయాలు

journal.window.stored.body.summary.metric.tags = ట్యాగ్‌లు

journal.window.stored.body.summary.metric.vo2.max = VO2 max

journal.window.stored.body.summary.metric.workout = వ్యాయామాలు

journal.window.stored.body.summary.moved =
    { $quantity ->
        [one] { $source } తర్వాత 1 ఎంట్రీ సమయం మార్చింది; జర్నల్ ఇప్పుడు కొత్త సమయంలో దాన్ని చూపుతుంది.
       *[other] { $source } తర్వాత { $count } ఎంట్రీల సమయాలు మార్చింది; జర్నల్ ఇప్పుడు కొత్త సమయాల్లో వాటిని చూపుతుంది.
    }

journal.window.stored.body.summary.moved.far =
    { $quantity ->
        [one] { $source } 1 ఎంట్రీని ఒక రోజు కంటే ఎక్కువ తరలించింది; మీ జర్నల్ దాన్ని మొదట సేవ్ అయిన చోటే ఉంచుకుంటుంది.
       *[other] { $source } { $count } ఎంట్రీలను ఒక రోజు కంటే ఎక్కువ తరలించింది; మీ జర్నల్ వాటిని మొదట సేవ్ అయిన చోటే ఉంచుకుంటుంది.
    }

journal.window.stored.body.summary.oura.days.heartrate = { $from } నుండి { $to } వరకు

journal.window.stored.body.summary.oura.days.other = Oura రోజులు { $from } నుండి { $to } వరకు

journal.window.stored.body.summary.oura.empty = - { $endpoint }: ఖాళీ: { $days } కోసం ఏమీ లేదు

journal.window.stored.body.summary.oura.failed = - { $endpoint }: విఫలమైంది: { $error }

journal.window.stored.body.summary.oura.failed.part.way = - { $endpoint }: సగంలో విఫలమైంది: { $through } వరకు పూర్తిగా చదివింది, తర్వాత { $error }

journal.window.stored.body.summary.oura.read.entries =
    { $quantity ->
        [one] - { $endpoint }: చదివింది: { $days } కోసం 1 ఎంట్రీ
       *[other] - { $endpoint }: చదివింది: { $days } కోసం { $count } ఎంట్రీలు
    }

journal.window.stored.body.summary.oura.read.heartrate =
    { $quantity ->
        [one] - { $endpoint }: చదివింది: { $days } కోసం 1 కొలత
       *[other] - { $endpoint }: చదివింది: { $days } కోసం { $count } కొలతలు
    }

journal.window.stored.body.summary.oura.refusal.documented = దీనికి "{ $scope }" అనుమతి కావాలి; దీన్ని తీసుకురావడానికి Oura ను మళ్ళీ కనెక్ట్ చేసి అనుమతించండి

journal.window.stored.body.summary.oura.refusal.named = Oura చెప్పేది దీనికి { $scopes } అనుమతి కావాలని; దీన్ని తీసుకురావడానికి Oura ను మళ్ళీ కనెక్ట్ చేసి అనుమతించండి

journal.window.stored.body.summary.oura.refusal.not.named = దీనికి ఏ అనుమతి కావాలో Oura చెప్పలేదు

journal.window.stored.body.summary.oura.refusal.said = Oura చెప్పింది: { $detail }

journal.window.stored.body.summary.oura.refused = - { $endpoint }: నిరాకరించింది: { $why }

journal.window.stored.body.summary.oura.refused.part.way = - { $endpoint }: సగంలో నిరాకరించింది: { $through } వరకు పూర్తిగా చదివింది, తర్వాత { $why }

journal.window.stored.body.summary.oura.through.day = Oura రోజు { $day }

journal.window.stored.body.summary.overlapping.nights = ఈ దిగుమతిలో Oura రాత్రుల్లో { $count } మరొకదాని సమయంతో కలుస్తున్నాయి. ప్రతిదీ Oura ఇచ్చినట్టే ఉంచబడుతుంది, కాబట్టి Oura మారిన రాత్రిని కొత్తదిగా పెట్టి ఉంటే రెండూ కనిపిస్తాయి.

journal.window.stored.body.summary.placed.zone = రోజులు, సమయాలు { $zone } ప్రకారం కేటాయించబడ్డాయి.

journal.window.stored.body.summary.refiled =
    { $quantity ->
        [one] మీ జర్నల్‌లో 1 భాగం ఇప్పటికే నమోదులు ఉంచుకుంది, అవి ఇప్పుడు వాటికి ఇంతకుముందు ఉన్న ఫాసెట్ బదులు ఈ ఫాసెట్ కింద ఉంచబడ్డాయి.
       *[other] మీ జర్నల్‌లో { $count } భాగాలు ఇప్పటికే నమోదులు ఉంచుకున్నాయి, అవి ఇప్పుడు వాటికి ఇంతకుముందు ఉన్న ఫాసెట్ బదులు ఈ ఫాసెట్ కింద ఉంచబడ్డాయి.
    }

journal.window.stored.body.summary.replaced = ఈ దిగుమతి పూర్తి కాకముందే తర్వాతది దీన్ని భర్తీ చేసింది.

journal.window.stored.body.summary.retained.revisions =
    { $quantity ->
        [one] అప్‌డేట్ అయిన 1 ఎంట్రీ ఇంతకుముందు ఉంచబడిన చోటే ఉంది: { $facets }.
       *[other] అప్‌డేట్ అయిన { $count } ఎంట్రీలు ఇంతకుముందు ఉంచబడిన చోటే ఉన్నాయి: { $facets }.
    }

journal.window.stored.body.summary.section.couldnt.be.read = ## చదవలేకపోయింది

journal.window.stored.body.summary.section.from.oura = ## Oura నుండి

journal.window.stored.body.summary.section.held.back = ## ఇంకా చేర్చనివి

journal.window.stored.body.summary.section.held.back.intro = ఇంకా చేర్చలేదు: ప్రతిదీ, చదవలేని జర్నల్ భాగంలో ఇప్పటికే ఉండవచ్చు. తర్వాతి దిగుమతి మళ్ళీ ప్రయత్నిస్తుంది.

journal.window.stored.body.summary.section.not.read = ## చదవలేదు

journal.window.stored.body.summary.section.not.saved.yet = ## ఇంకా సేవ్ కాలేదు

journal.window.stored.body.summary.section.not.written.in.full = ## పూర్తిగా రాయలేదు

journal.window.stored.body.summary.section.not.written.in.full.intro = Oura ఈ డేటాను ఇచ్చింది. కానీ జర్నల్ దానినంతా రాయలేకపోయింది.

journal.window.stored.body.summary.section.read = ## చదివింది

journal.window.stored.body.summary.split.rows =
    { $quantity ->
        [one] ఒకే సమయ వ్యవధిలోని ముందటి ఎంట్రీల నుండి విడిగా 1 కొత్త ఎంట్రీ సేవ్ అయింది, కాబట్టి ప్రతీది తన ఫాసెట్‌ను ఉంచుకుంటుంది.
       *[other] ఒకే సమయ వ్యవధిలోని ముందటి ఎంట్రీల నుండి విడిగా { $count } కొత్త ఎంట్రీలు సేవ్ అయ్యాయి, కాబట్టి ప్రతీది తన ఫాసెట్‌ను ఉంచుకుంటుంది.
    }

journal.window.stored.body.summary.stage.end.before.start = మొదలవ్వకముందే అయిపోయింది

journal.window.stored.body.summary.stage.row.too.large = ఉంచుకోవడానికి చాలా పెద్దది

journal.window.stored.body.summary.stage.span.too.long = చాలా ఎక్కువ కాలానికి సంబంధించినది

journal.window.stored.body.summary.stage.time = జర్నల్ చదవగలిగే సమయం లేదు

journal.window.stored.body.summary.stage.type = జర్నల్ చదవగలిగే రకం లేదు

journal.window.stored.body.summary.strava.added.and.updated =
    { $quantity ->
        [one] { $added }, చివరి దిగుమతి తర్వాత 1 వ్యాయామం మారింది, అప్‌డేట్ అయింది.
       *[other] { $added }, చివరి దిగుమతి తర్వాత { $updated } వ్యాయామాలు మారాయి, అప్‌డేట్ అయ్యాయి.
    }

journal.window.stored.body.summary.strava.added.count =
    { $quantity ->
        [one] 1 వ్యాయామం చేర్చబడింది
       *[other] { $count } వ్యాయామాలు చేర్చబడ్డాయి
    }

journal.window.stored.body.summary.strava.added.none = కొత్త వ్యాయామాలు లేవు.

journal.window.stored.body.summary.strava.added.only =
    { $quantity ->
        [one] 1 వ్యాయామం చేర్చబడింది.
       *[other] { $count } వ్యాయామాలు చేర్చబడ్డాయి.
    }

journal.window.stored.body.summary.strava.conversion.moves.open =
    { $quantity ->
        [one] 1 నమోదు తరలించడం ఇంకా పూర్తి కాలేదు. మీ జర్నల్ తర్వాతి సారి స్టార్ట్ అయినప్పుడు మళ్ళీ ప్రయత్నిస్తుంది, ఆ తర్వాత మీరు దాన్ని ఎడిట్ చేయవచ్చు.
       *[other] { $count } నమోదులు తరలించడం ఇంకా పూర్తి కాలేదు. మీ జర్నల్ తర్వాతి సారి స్టార్ట్ అయినప్పుడు మళ్ళీ ప్రయత్నిస్తుంది, ఆ తర్వాత మీరు వాటిని ఎడిట్ చేయవచ్చు.
    }

journal.window.stored.body.summary.strava.conversion.no.workout =
    { $quantity ->
        [one] 1 ముందటి నమోదు మారకుండా ఉంచబడింది, ఎందుకంటే మీ జర్నల్ అది ఏ వ్యాయామానికి చెందుతుందో నిర్ధారించలేకపోయింది.
       *[other] { $count } ముందటి నమోదులు మారకుండా ఉంచబడ్డాయి, ఎందుకంటే మీ జర్నల్ అవి ఏ వ్యాయామాలకు చెందుతాయో నిర్ధారించలేకపోయింది.
    }

journal.window.stored.body.summary.strava.conversion.waiting = కొన్ని ముందటి వ్యాయామాలు ఇంకా అప్‌డేట్ కాలేదు. మీ జర్నల్ తర్వాత స్టార్ట్ అయినప్పుడు మళ్ళీ ప్రయత్నిస్తుంది.

journal.window.stored.body.summary.strava.facet.chosen = ఈ దిగుమతికి మీరు { $facet } ఫాసెట్ ఎంచుకున్నారు.

journal.window.stored.body.summary.strava.facet.chosen.none = ఈ దిగుమతికి మీరు ఫాసెట్ ఎంచుకోలేదు: ఫాసెట్ లేని వ్యాయామం కార్యకలాపాల వ్యూలో కనిపించదు, దాని నుండి వ్యక్తులు లేదా వస్తువులు రావు, కొన్ని ఫాసెట్‌లకే పరిమితమైన ఏజెంట్‌లు దాన్ని చూడలేవు. వెతుకులాట, శరీరం వ్యూ దాన్ని ఇంకా చూపుతాయి.

journal.window.stored.body.summary.strava.facet.default = కొత్త వ్యాయామాలు { $facet } ఫాసెట్ కింద ఉంచబడతాయి, Strava దిగుమతులకు మీరు ఎంచుకున్నది అది.

journal.window.stored.body.summary.strava.facet.unset = కొత్త వ్యాయామాలకు ఫాసెట్ లేదు, ఎందుకంటే ఈ దిగుమతికి ఏదీ ఎంచుకోలేదు, Strava దిగుమతులకు ఏదీ సెట్ కాలేదు, లేదా సెట్ చేసింది మ్యూట్ అయి ఉంది లేదా లేదు: ఫాసెట్ లేని వ్యాయామం కార్యకలాపాల వ్యూలో కనిపించదు, దాని నుండి వ్యక్తులు లేదా వస్తువులు రావు, కొన్ని ఫాసెట్‌లకే పరిమితమైన ఏజెంట్‌లు దాన్ని చూడలేవు. వెతుకులాట, శరీరం వ్యూ దాన్ని ఇంకా చూపుతాయి.

journal.window.stored.body.summary.strava.filed =
    { $quantity ->
        [one] 1 వ్యాయామం ఇప్పుడు { $facet } కింద ఉంది.
       *[other] { $count } వ్యాయామాలు ఇప్పుడు { $facet } కింద ఉన్నాయి.
    }

journal.window.stored.body.summary.strava.filed.one.moved = 1 వ్యాయామం ఇప్పుడు { $facet } కింద ఉంది. అది మరో ఫాసెట్ నుండి తరలింది.

journal.window.stored.body.summary.strava.filed.some.moved =
    { $quantity ->
        [one] 1 వ్యాయామం ఇప్పుడు { $facet } కింద ఉంది. వాటిలో { $moved } మరో ఫాసెట్ నుండి తరలింది.
       *[other] { $count } వ్యాయామాలు ఇప్పుడు { $facet } కింద ఉన్నాయి. వాటిలో మరో ఫాసెట్ నుండి తరలినవి: { $moved }.
    }

journal.window.stored.body.summary.strava.kept.filed =
    { $quantity ->
        [one] 1 వ్యాయామం { $facet } కిందే ఉంది, అక్కడ అది ఇప్పటికే ఉంచబడి ఉంది.
       *[other] { $count } వ్యాయామాలు { $facet } కిందే ఉన్నాయి, అక్కడ అవి ఇప్పటికే ఉంచబడి ఉన్నాయి.
    }

journal.window.stored.body.summary.strava.kept.sensed = { $quantity ->
    [one] కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్నందున 1 వ్యాయామం ఉన్న చోటే ఉండిపోయింది.
   *[other] కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్నందున { $count } వ్యాయామాలు ఉన్న చోటే ఉండిపోయాయి.
}

journal.window.stored.body.summary.strava.kept.unreadable = { $quantity ->
    [one] దాని రోజున కార్యకలాపాల వ్యూలో జాబితాలో ఉన్నది మీ జర్నల్ చదవలేకపోయింది, అందువల్ల 1 వ్యాయామం ఉన్న చోటే ఉండిపోయింది. మళ్ళీ దిగుమతి చేస్తే మరోసారి ప్రయత్నిస్తుంది.
   *[other] వాటి రోజున కార్యకలాపాల వ్యూలో జాబితాలో ఉన్నది మీ జర్నల్ చదవలేకపోయింది, అందువల్ల { $count } వ్యాయామాలు ఉన్న చోటే ఉండిపోయాయి. మళ్ళీ దిగుమతి చేస్తే మరోసారి ప్రయత్నిస్తుంది.
}

journal.window.stored.body.summary.strava.listed.moved =
    { $quantity ->
        [one] 1 వ్యాయామం ఈ దిగుమతి ఫాసెట్‌కు తరలింది. ఇంతకుముందు ఉన్న చోటు: { $facets }.
       *[other] { $count } వ్యాయామాలు ఈ దిగుమతి ఫాసెట్‌కు తరలాయి. ఇంతకుముందు ఉన్న చోటు: { $facets }.
    }

journal.window.stored.body.summary.strava.listed.over.none.shown =
    { $quantity ->
        [one] ఇప్పటికే ఫాసెట్ కింద ఉన్నది ఏదీ తరలలేదు: 1 వ్యాయామం తరలి ఉండేది, మీకు ఏదీ చూపలేదు.
       *[other] ఇప్పటికే ఫాసెట్ కింద ఉన్నది ఏదీ తరలలేదు: { $count } వ్యాయామాలు తరలి ఉండేవి, మీకు ఏదీ చూపలేదు.
    }

journal.window.stored.body.summary.strava.listed.over.shown =
    { $quantity ->
        [one] ఇప్పటికే ఫాసెట్ కింద ఉన్నది ఏదీ తరలలేదు: 1 వ్యాయామం తరలి ఉండేది, మీకు { $shown } చెప్పబడింది.
       *[other] ఇప్పటికే ఫాసెట్ కింద ఉన్నది ఏదీ తరలలేదు: { $count } వ్యాయామాలు తరలి ఉండేవి, మీకు { $shown } చెప్పబడింది.
    }

journal.window.stored.body.summary.strava.names.cached =
    { $quantity ->
        [one] ముందటి దిగుమతిలో 1 వ్యాయామానికి సంబంధించిన పదాలు చదవబడ్డాయి.
       *[other] ముందటి దిగుమతిలో { $count } వ్యాయామాలకు సంబంధించిన పదాలు చదవబడ్డాయి.
    }

journal.window.stored.body.summary.strava.names.created =
    { $quantity ->
        [one] మీ వ్యాయామాల నుండి 1 వ్యక్తి లేదా వస్తువు చేర్చబడింది.
       *[other] మీ వ్యాయామాల నుండి { $count } వ్యక్తులు, వస్తువులు చేర్చబడ్డాయి.
    }

journal.window.stored.body.summary.strava.names.elsewhere =
    { $quantity ->
        [one] 1 వ్యాయామం పదాలు చదవబడలేదు, ఎందుకంటే మరో దిగుమతి ఇప్పుడు వ్యాయామాల పదాలు చదువుతోంది. మీరు మళ్ళీ దిగుమతి చేసినప్పుడు అవి చదవబడతాయి.
       *[other] { $count } వ్యాయామాల పదాలు చదవబడలేదు, ఎందుకంటే మరో దిగుమతి ఇప్పుడు వ్యాయామాల పదాలు చదువుతోంది. మీరు మళ్ళీ దిగుమతి చేసినప్పుడు అవి చదవబడతాయి.
    }

journal.window.stored.body.summary.strava.names.failed =
    { $quantity ->
        [one] 1 వ్యాయామాన్ని చదవడం సాధ్యం కాలేదు. మీరు మళ్ళీ దిగుమతి చేస్తే, జర్నల్ మరోసారి ప్రయత్నిస్తుంది.
       *[other] { $count } వ్యాయామాలను చదవడం సాధ్యం కాలేదు. మీరు మళ్ళీ దిగుమతి చేస్తే, జర్నల్ మరోసారి ప్రయత్నిస్తుంది.
    }

journal.window.stored.body.summary.strava.names.none.created = ఈసారి వ్యక్తులూ, వస్తువులూ చేర్చబడలేదు.

journal.window.stored.body.summary.strava.names.promotion.unavailable = ఈసారి వ్యక్తులను, వస్తువులను చేర్చడం సాధ్యం కాలేదు, ఎందుకంటే మీ జర్నల్ మీ ఫాసెట్‌లను చదవలేకపోయింది. మీరు మళ్ళీ దిగుమతి చేస్తే, జర్నల్ మరోసారి ప్రయత్నిస్తుంది.

journal.window.stored.body.summary.strava.names.read =
    { $quantity ->
        [one] పేర్కొన్న వ్యక్తులు, గేర్‌ను గుర్తించడానికి జర్నల్ 1 వ్యాయామం టెక్స్ట్‌ను చదివింది.
       *[other] పేర్కొన్న వ్యక్తులు, గేర్‌ను గుర్తించడానికి జర్నల్ { $count } వ్యాయామాల టెక్స్ట్‌ను చదివింది.
    }

journal.window.stored.body.summary.strava.names.set.aside =
    { $quantity ->
        [one] 1 వ్యాయామం పదాలు చదవబడలేదు, ఎందుకంటే అది మ్యూట్ అయి ఉన్న లేదా పోయిన ఫాసెట్ కింద ఉంది. ఆ ఫాసెట్ తిరిగి ఆన్ అయిన తర్వాత, లేదా దిగుమతి వాటిని మరో ఫాసెట్ కింద ఉంచితే, అవి చదవబడతాయి.
       *[other] { $count } వ్యాయామాల పదాలు చదవబడలేదు, ఎందుకంటే అవి మ్యూట్ అయి ఉన్న లేదా పోయిన ఫాసెట్ కింద ఉన్నాయి. ఆ ఫాసెట్ తిరిగి ఆన్ అయిన తర్వాత, లేదా దిగుమతి వాటిని మరో ఫాసెట్ కింద ఉంచితే, అవి చదవబడతాయి.
    }

journal.window.stored.body.summary.strava.names.store.unavailable = మీ వ్యాయామాల నుండి నోట్ చేసినది మీ జర్నల్ తెరవలేకపోయింది, లేదా సేవ్ చేయలేకపోయింది, కాబట్టి వాటిలోని కొంతమంది వ్యక్తులు, కొంత గేర్ ఈసారి చదవబడలేదు, లేదా చేర్చబడలేదు. మీరు మళ్ళీ దిగుమతి చేస్తే, జర్నల్ మరోసారి ప్రయత్నిస్తుంది.

journal.window.stored.body.summary.strava.names.waiting.lane =
    { $quantity ->
        [one] ఈసారి 1 వ్యాయామం పదాలు చదవబడలేదు: వాటిని చదవడానికి అనుమతి ఉన్న ఆలోచన ఏదీ సెట్ కాలేదు. దాన్ని సెట్ చేసి మళ్ళీ దిగుమతి చేస్తే జర్నల్ వాటిని చదువుతుంది.
       *[other] ఈసారి { $count } వ్యాయామాల పదాలు చదవబడలేదు: వాటిని చదవడానికి అనుమతి ఉన్న ఆలోచన ఏదీ సెట్ కాలేదు. దాన్ని సెట్ చేసి మళ్ళీ దిగుమతి చేస్తే జర్నల్ వాటిని చదువుతుంది.
    }

journal.window.stored.body.summary.strava.names.waiting.no.condition =
    { $quantity ->
        [one] ఈసారి 1 వ్యాయామం పదాలు చదవబడలేదు: మీ జర్నల్ ప్రాసెసింగ్ విండో కోసం వేచి ఉంది, ఏదీ సెట్ కాలేదు, కాబట్టి ఒకటి సెట్ అయిన తర్వాత మీరు మళ్ళీ దిగుమతి చేస్తే అవి చదవబడతాయి.
       *[other] ఈసారి { $count } వ్యాయామాల పదాలు చదవబడలేదు: మీ జర్నల్ ప్రాసెసింగ్ విండో కోసం వేచి ఉంది, ఏదీ సెట్ కాలేదు, కాబట్టి ఒకటి సెట్ అయిన తర్వాత మీరు మళ్ళీ దిగుమతి చేస్తే అవి చదవబడతాయి.
    }

journal.window.stored.body.summary.strava.names.waiting.settings =
    { $quantity ->
        [one] ఈసారి 1 వ్యాయామం పదాలు చదవబడలేదు: మీ జర్నల్ సెట్టింగ్‌లను చదవడం సాధ్యం కాలేదు, కాబట్టి మీరు మళ్ళీ దిగుమతి చేసినప్పుడు ఆ పదాలు చదవబడతాయి.
       *[other] ఈసారి { $count } వ్యాయామాల పదాలు చదవబడలేదు: మీ జర్నల్ సెట్టింగ్‌లను చదవడం సాధ్యం కాలేదు, కాబట్టి మీరు మళ్ళీ దిగుమతి చేసినప్పుడు ఆ పదాలు చదవబడతాయి.
    }

journal.window.stored.body.summary.strava.names.waiting.stopped =
    { $quantity ->
        [one] ఈసారి 1 వ్యాయామం పదాలు చదవబడలేదు: మీరు మళ్ళీ దిగుమతి చేసినప్పుడు అవి చదవబడతాయి.
       *[other] ఈసారి { $count } వ్యాయామాల పదాలు చదవబడలేదు: మీరు మళ్ళీ దిగుమతి చేసినప్పుడు అవి చదవబడతాయి.
    }

journal.window.stored.body.summary.strava.names.waiting.window =
    { $quantity ->
        [one] ఈసారి 1 వ్యాయామం పదాలు చదవబడలేదు: మీ ప్రాసెసింగ్ విండోలో మీరు దిగుమతి చేసినప్పుడు అవి చదవబడతాయి.
       *[other] ఈసారి { $count } వ్యాయామాల పదాలు చదవబడలేదు: మీ ప్రాసెసింగ్ విండోలో మీరు దిగుమతి చేసినప్పుడు అవి చదవబడతాయి.
    }

journal.window.stored.body.summary.strava.records.no.facet = { $quantity ->
    [one] 1 వ్యాయామానికి ఫాసెట్ లేదు, కాబట్టి అది కార్యకలాపాల వ్యూలో జాబితాలో లేదు.
   *[other] { $count } వ్యాయామాలకు ఫాసెట్ లేదు, కాబట్టి అవి కార్యకలాపాల వ్యూలో జాబితాలో లేవు.
}

journal.window.stored.body.summary.strava.records.refused = ఈసారి ప్రతి వ్యాయామాన్ని కార్యకలాపాల వ్యూలో జాబితా చేయడం సాధ్యం కాలేదు. మళ్ళీ దిగుమతి చేస్తే మరోసారి ప్రయత్నిస్తుంది.

journal.window.stored.body.summary.strava.records.written = { $quantity ->
    [one] 1 వ్యాయామం దాని రోజు కోసం కార్యకలాపాల వ్యూలో కొత్తగా జాబితా అయింది.
   *[other] { $count } వ్యాయామాలు వాటి రోజుల కోసం కార్యకలాపాల వ్యూలో కొత్తగా జాబితా అయ్యాయి.
}

journal.window.stored.body.summary.strava.replaced =
    { $quantity ->
        [one] 1 వ్యాయామం సరైన సమయంలో మళ్ళీ ఉంచబడింది, మీ జర్నల్ ముందటి వెర్షన్ దాన్ని తప్పు సమయంలో ఉంచింది.
       *[other] { $count } వ్యాయామాలు సరైన సమయంలో మళ్ళీ ఉంచబడ్డాయి, మీ జర్నల్ ముందటి వెర్షన్ వాటిని తప్పు సమయంలో ఉంచింది.
    }

journal.window.stored.body.summary.strava.section.activities = ## కార్యకలాపాలు

journal.window.stored.body.summary.strava.section.facet = ## ఫాసెట్

journal.window.stored.body.summary.strava.section.people.and.gear = ## వ్యక్తులు, గేర్

journal.window.stored.body.summary.strava.updated.only =
    { $quantity ->
        [one] కొత్త వ్యాయామాలు లేవు, చివరి దిగుమతి తర్వాత 1 వ్యాయామం మారింది, అప్‌డేట్ అయింది.
       *[other] కొత్త వ్యాయామాలు లేవు, చివరి దిగుమతి తర్వాత { $updated } వ్యాయామాలు మారాయి, అప్‌డేట్ అయ్యాయి.
    }

journal.window.stored.body.summary.took.facet =
    { $quantity ->
        [one] మీ జర్నల్‌లో 1 భాగం, Oura దానిలోకి తరలించిన ఎంట్రీ ఫాసెట్‌ను తీసుకుంది, కాబట్టి దానిలో ఉన్నది ఆ ఫాసెట్ కింద చదవవచ్చు.
       *[other] మీ జర్నల్‌లో { $count } భాగాలు ఒక్కోటీ, Oura దానిలోకి తరలించిన ఎంట్రీ ఫాసెట్‌ను తీసుకున్నాయి, కాబట్టి వాటిలో ఉన్నది ఆ ఫాసెట్ కింద చదవవచ్చు.
    }

journal.window.stored.body.summary.unsure.bullet =
    { $quantity ->
        [one] - { $endpoint }: 1 చేర్చబడలేదు; { $days } నుండి మీరు తొలగించిన దాంట్లో అది ఉందో లేదో జర్నల్ చెప్పలేకపోతోంది
       *[other] - { $endpoint }: { $count } చేర్చబడలేదు; { $days } నుండి మీరు తొలగించిన దాంట్లో అవి ఉన్నాయో లేదో జర్నల్ చెప్పలేకపోతోంది
    }

journal.window.stored.body.summary.windows.count =
    { $quantity ->
        [one] మీ జర్నల్‌లో 1 భాగం
       *[other] మీ జర్నల్‌లో { $count } భాగాలు
    }

journal.window.stored.daylio.activities.line = { $daylio } లో కార్యకలాపాలు · { $activities }

journal.window.stored.daylio.field = { $name }: { $value }

journal.window.stored.daylio.mood.line = { $daylio } లో మూడ్ · { $mood }

journal.window.stored.document.calls.count =
    { $quantity ->
        [one] 1 మోడల్ కాల్
       *[other] { $count } మోడల్ కాల్‌లు
    }

journal.window.stored.document.date = **తేదీ:** { $date } ({ $source })

journal.window.stored.document.engine.unknown = తెలియదు

journal.window.stored.document.extraction = **వెలికితీత:** { $engine } ({ $pages }): టెక్స్ట్ లేయర్ నుండి { $text_layer }, మోడల్ వెలికితీసినవి { $model_extracted }, అందుబాటులో లేనివి { $unavailable }, చిత్రం వివరించినవి { $image_described }. { $model_calls }.

journal.window.stored.document.extraction.recognized = **వెలికితీత:** { $engine } — { $pages }: { $text_layer } వచన లేయర్ ఉన్నవి, { $recognized } వచనం గుర్తించినవి, { $model_extracted } మోడల్‌తో వెలికితీసినవి, { $unavailable } అందుబాటులో లేనివి. చిత్ర వివరణ ఉన్నవి { $image_described }. { $model_calls }

journal.window.stored.document.marker.image.description = > [చిత్రం వివరణ — మోడల్ తయారు చేసింది]

journal.window.stored.document.marker.image.description.raster = > [చిత్రం వివరణ — మోడల్ తయారు చేసింది; అసలు: { $path }]

journal.window.stored.document.marker.image.description.unavailable.no.raster = > [చిత్రం వివరణ అందుబాటులో లేదు — { $reason }; పేజీ చిత్రం తయారు కాలేదు]

journal.window.stored.document.marker.image.description.unavailable.raster = > [చిత్రం వివరణ అందుబాటులో లేదు — { $reason }; పేజీ చిత్రం { $path } వద్ద ఉంచబడింది]

journal.window.stored.document.marker.image.description.unavailable.stripped = > [చిత్రం వివరణ అందుబాటులో లేదు — { $reason }]

journal.window.stored.document.marker.model.extracted = > [పేజీ చిత్రం నుండి మోడల్ వెలికితీసింది — తప్పులు ఉండవచ్చు]

journal.window.stored.document.marker.model.extracted.raster = > [పేజీ చిత్రం నుండి మోడల్ వెలికితీసింది — తప్పులు ఉండవచ్చు; అసలు: { $path }]

journal.window.stored.document.marker.page.text.unavailable.no.raster = > [పేజీ పాఠ్యం అందుబాటులో లేదు — { $reason }; పేజీ చిత్రం తయారు కాలేదు]

journal.window.stored.document.marker.page.text.unavailable.raster = > [పేజీ పాఠ్యం అందుబాటులో లేదు — { $reason }; పేజీ చిత్రం { $path } వద్ద ఉంచబడింది]

journal.window.stored.document.marker.page.text.unavailable.stripped = > [పేజీ పాఠ్యం అందుబాటులో లేదు — { $reason }]

journal.window.stored.document.page.heading = ## పేజీ { $page }

journal.window.stored.document.pages = **పేజీలు:** { $count }

journal.window.stored.document.pages.count =
    { $quantity ->
        [one] 1 పేజీ
       *[other] { $count } పేజీలు
    }

journal.window.stored.document.type = **రకం:** డాక్యుమెంట్

journal.window.stored.document.worker.warnings = **వర్కర్ హెచ్చరికలు:**

journal.window.stored.event.all.day.multi =
    { $quantity ->
        [one] **{ $date }** ({ $days } రోజు)
       *[other] **{ $date }** ({ $days } రోజులు)
    }

journal.window.stored.event.all.day.single = **{ $date }** (రోజంతా)

journal.window.stored.event.preview.all.day = రోజంతా

journal.window.stored.event.preview.days =
    { $quantity ->
        [one] { $days } రోజు
       *[other] { $days } రోజులు
    }

journal.window.stored.event.repeats = పునరావృతం: { $rule }

journal.window.stored.event.rrule.count =
    { $quantity ->
        [one] { $base }, 1 సారి
       *[other] { $base }, { $count } సార్లు
    }

journal.window.stored.event.rrule.daily = రోజువారీ

journal.window.stored.event.rrule.every.days = ప్రతి { $interval } రోజులు

journal.window.stored.event.rrule.every.months = ప్రతి { $interval } నెలలు

journal.window.stored.event.rrule.every.weeks = ప్రతి { $interval } వారాలు

journal.window.stored.event.rrule.every.years = ప్రతి { $interval } సంవత్సరాలు

journal.window.stored.event.rrule.in.months = { $base }, { $months } నెలల్లో

journal.window.stored.event.rrule.month.apr = ఏప్రి

journal.window.stored.event.rrule.month.aug = ఆగ

journal.window.stored.event.rrule.month.dec = డిసెం

journal.window.stored.event.rrule.month.feb = ఫిబ్ర

journal.window.stored.event.rrule.month.jan = జన

journal.window.stored.event.rrule.month.jul = జూలై

journal.window.stored.event.rrule.month.jun = జూన్

journal.window.stored.event.rrule.month.mar = మార్చి

journal.window.stored.event.rrule.month.may = మే

journal.window.stored.event.rrule.month.nov = నవం

journal.window.stored.event.rrule.month.oct = అక్టో

journal.window.stored.event.rrule.month.sep = సెప్టెం

journal.window.stored.event.rrule.monthly = నెలవారీ

journal.window.stored.event.rrule.on.days = { $base }, { $days } రోజుల్లో

journal.window.stored.event.rrule.on.monthday = { $base }, తేదీ { $days }

journal.window.stored.event.rrule.until = { $base }, { $until } వరకు

journal.window.stored.event.rrule.weekday.fri = శుక్ర

journal.window.stored.event.rrule.weekday.mon = సోమ

journal.window.stored.event.rrule.weekday.sat = శని

journal.window.stored.event.rrule.weekday.sun = ఆది

journal.window.stored.event.rrule.weekday.thu = గురు

journal.window.stored.event.rrule.weekday.tue = మంగళ

journal.window.stored.event.rrule.weekday.wed = బుధ

journal.window.stored.event.rrule.weekly = ప్రతి వారం

journal.window.stored.event.rrule.yearly = ప్రతి సంవత్సరం

journal.window.stored.event.timed.duration = **{ $when }** ({ $minutes } ని)

journal.window.stored.event.where = ఎక్కడ: { $location }

journal.window.stored.event.with = ఎవరితో: { $names }

journal.window.stored.evernote.attachment.missing = ఈ ఎగుమతిలో ఒక జోడింపు లేదు.

journal.window.stored.evernote.attachment.oversized = ఒక జోడింపు 25 MB కంటే పెద్దది, అందుకే మినహాయించబడింది.

journal.window.stored.evernote.attachment.unmatched = ఒక జోడింపు ఈ నోట్‌కు సరిపోలేదు, అందుకే మినహాయించబడింది.

journal.window.stored.evernote.author = రచయిత: { $author }

journal.window.stored.evernote.encrypted = ఈ నోట్‌లో ఒక భాగం Evernoteలో ఎన్‌క్రిప్ట్ అయి ఉంది. ఆ భాగం దిగుమతి కాలేదు.

journal.window.stored.evernote.tags = ట్యాగ్‌లు: { $tags }

journal.window.stored.evernote.task.due = { $title }, గడువు { $due }

journal.window.stored.evernote.url = url: { $url }

journal.window.stored.image.caption = **క్యాప్షన్:**

journal.window.stored.image.date = **తేదీ:** { $date }

journal.window.stored.image.description.header = > [చిత్రం వివరణ — మోడల్ రూపొందించింది]

journal.window.stored.image.description.unavailable = > అందుబాటులో లేదు — { $reason }

journal.window.stored.image.dimensions = **కొలతలు:** { $width }×{ $height }

journal.window.stored.image.entry.numbered = { $title } (ఫోటో { $index })

journal.window.stored.image.entry.untitled = { $source } · { $date }

journal.window.stored.image.format = **ఫార్మాట్:** { $format }

journal.window.stored.image.type = **రకం:** చిత్రం

journal.window.import.takeoutphotos.action.cancel = దిగుమతి రద్దు చేయండి
journal.window.import.takeoutphotos.action.confirm = { $quantity ->
    [one] 1 ఫోటో తీసుకురండి
   *[other] { $display } ఫోటోలు తీసుకురండి
}
journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
    [one] మిగిలిన 1 ఫోటో తీసుకురండి
   *[other] మిగిలిన { $display } ఫోటోలు తీసుకురండి
}
journal.window.import.takeoutphotos.action.finish = దిగుమతి పూర్తి చేయండి
journal.window.import.takeoutphotos.action.tryagain = మళ్ళీ ప్రయత్నించండి
journal.window.import.takeoutphotos.action.viewimport = ఈ దిగుమతి చూడండి
journal.window.import.takeoutphotos.back = దిగుమతులకు తిరిగి వెళ్ళండి
journal.window.import.takeoutphotos.cancelled.heading = దిగుమతి రద్దయింది
journal.window.import.takeoutphotos.cancelled.nomore = ఇక ఏ ఫోటోలూ రావు. మీ ఎగుమతి ఉన్న చోటే ఉంటుంది.
journal.window.import.takeoutphotos.cancelled.none = మీ జర్నల్‌లో ఏమీ చేర్చలేదు. మీ ఎగుమతి ఉన్న చోటే ఉంటుంది.
journal.window.import.takeoutphotos.checked = { $quantity ->
    [one] 1 ఫోటోను ఉన్న చోటే తనిఖీ చేసింది.
   *[other] { $display } ఫోటోలను ఉన్న చోటే తనిఖీ చేసింది.
}
journal.window.import.takeoutphotos.confirmed.body = నిర్ధారణ అయింది. మీ కంప్యూటర్‌లోని solstone యాప్ ఎంపికైన మీ ఫోటోలను ఇప్పుడు తీసుకురాగలదు. ప్రోగ్రెస్ చూడటానికి solstone యాప్‌కు తిరిగి వెళ్ళండి. మీ ఎగుమతి ఉన్న చోటే మీ ప్రధాన కాపీగా ఉంటుంది.
journal.window.import.takeoutphotos.confirmed.bodydevice = నిర్ధారణ అయింది. { $device } పరికరంలోని solstone యాప్ ఎంపికైన మీ ఫోటోలను ఇప్పుడు తీసుకురాగలదు. ప్రోగ్రెస్ చూడటానికి solstone యాప్‌కు తిరిగి వెళ్ళండి. మీ ఎగుమతి ఉన్న చోటే మీ ప్రధాన కాపీగా ఉంటుంది.
journal.window.import.takeoutphotos.confirmed.heading = మీ Google Takeout ఫోటోలను తీసుకొస్తోంది
journal.window.import.takeoutphotos.confirmed.waitingclaim = solstone యాప్ వాటిని తీసుకురావడం మొదలుపెట్టే వరకు వేచి ఉంది.
journal.window.import.takeoutphotos.fromdevice = { $device } నుండి
journal.window.import.takeoutphotos.heading = Google Takeout ఫోటోలను సమీక్షించండి
journal.window.import.takeoutphotos.heading.finish = Google Takeout ఫోటోల దిగుమతి పూర్తి చేయండి
journal.window.import.takeoutphotos.heading.resuming = మిగిలిన Google Takeout ఫోటోలను నిర్ధారించండి
journal.window.import.takeoutphotos.idle.body = మీ కంప్యూటర్‌లోని solstone యాప్‌లో దిగుమతి నుండి స్కాన్ మొదలుపెట్టి, అక్కడి నుండి సమీక్ష లింక్‌ను తెరవండి.
journal.window.import.takeoutphotos.idle.heading = సమీక్ష కోసం వేచి ఉన్న Google Takeout ఫోటోలు లేవు
journal.window.import.takeoutphotos.leftout.ambiguous = స్పష్టంగా లేని తేదీ లేదా సరిపోలిక
journal.window.import.takeoutphotos.leftout.busymoments = ఎక్కువ ఫోటోలు తీసిన క్షణాల్లోని అదనపు ఫోటోలు
journal.window.import.takeoutphotos.leftout.footer = మినహాయించిన దేనికీ ఫోటో కంటెంట్ ఉంచదు. మీ ఎగుమతి ఏ మార్పూ లేకుండా అలాగే ఉంటుంది.
journal.window.import.takeoutphotos.leftout.localdups = ఈ ఎగుమతిలోని నకలు కాపీలు
journal.window.import.takeoutphotos.leftout.localdupsnote = ఎగుమతిలో ఒకే ఫోటోకు ఉన్న కాపీలన్నింటినీ లోకల్‌గా ఒక్కటిగానే పరిగణించింది
journal.window.import.takeoutphotos.leftout.neardups = దాదాపు ఒకేలా ఉన్న ఫోటోలు
journal.window.import.takeoutphotos.leftout.noise = మినహాయించిన ఇతర ఫోటోలు
journal.window.import.takeoutphotos.leftout.other = మినహాయించిన ఇతర అంశాలు
journal.window.import.takeoutphotos.leftout.outsiderange = ఎంచుకున్న తేదీ పరిధి బయట
journal.window.import.takeoutphotos.leftout.rejected = ట్రాష్‌లో ఉన్నవి లేదా మినహాయించినవి
journal.window.import.takeoutphotos.leftout.screenshots = స్క్రీన్‌షాట్‌లు
journal.window.import.takeoutphotos.leftout.shared = పంచుకున్న ఫోటోలు
journal.window.import.takeoutphotos.leftout.sharednote = పంచుకున్న ఫోటోల్లో లేదా పార్ట్‌నర్ ఫోటోల్లో మీరు ఫేవరెట్‌గా గుర్తించనివి
journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
    [one] 1 అంశం మినహాయించబడింది
   *[other] { $display } అంశాలు మినహాయించబడ్డాయి
}
journal.window.import.takeoutphotos.leftout.uncertain = ఖచ్చితంగా తెలియని మూలం లేదా వివరాలు
journal.window.import.takeoutphotos.leftout.undated = తీసిన తేదీ లేదు
journal.window.import.takeoutphotos.leftout.undatednote = తీసిన తేదీపై నమ్మదగిన సమాచారం లేని అంశాలు చేరవు
journal.window.import.takeoutphotos.leftout.unreadable = చదవలేని అంశాలు
journal.window.import.takeoutphotos.leftout.unsupportedformat = మద్దతు లేని ఫార్మాట్‌లలోని ఫోటోలు
journal.window.import.takeoutphotos.leftout.unsupportedformatnote = JPEG, PNG కాకుండా HEIC లాంటి ఇతర ఫార్మాట్‌లు
journal.window.import.takeoutphotos.leftout.videos = వీడియోలు
journal.window.import.takeoutphotos.localdups = { $quantity ->
    [one] ఈ ఎగుమతిలో 1 నకలు కాపీ ఉంది. ఆ ఫోటోకు ఉన్న కాపీలను లోకల్‌గా ఒక్కటిగానే పరిగణించింది.
   *[other] ఈ ఎగుమతిలో { $display } నకలు కాపీలు ఉన్నాయి. ఒక్కో ఫోటోకు ఉన్న కాపీలను లోకల్‌గా ఒక్కటిగానే పరిగణించింది.
}
journal.window.import.takeoutphotos.pinnedrange = మీరు ఇంతకుముందు ఎంచుకున్న తేదీ పరిధి అలాగే ఉంది: { $range }.
journal.window.import.takeoutphotos.range.all = అంతా
journal.window.import.takeoutphotos.range.allsince = అంతా ({ $earliest } నుండి)
journal.window.import.takeoutphotos.range.empty = ఈ తేదీ పరిధిలో ఎంచుకున్న ఫోటోలు లేవు. ఫోటోలు తీసుకురావడానికి ఇంకా పెద్ద పరిధి ఎంచుకోండి.
journal.window.import.takeoutphotos.range.heading = ఏ తేదీల్లో తీసిన ఫోటోలను తీసుకురావాలి
journal.window.import.takeoutphotos.range.oneyear = గత సంవత్సరం
journal.window.import.takeoutphotos.range.sixmonths = గత 6 నెలలు
journal.window.import.takeoutphotos.range.thirtydays = గత 30 రోజులు
journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
    [one] ఎంచుకున్న 1 ఫోటో ఇంతకుముందు మీ జర్నల్‌లో మినహాయించబడింది, ఈసారీ చేరలేదు.
   *[other] ఎంచుకున్న { $display } ఫోటోలు ఇంతకుముందు మీ జర్నల్‌లో మినహాయించబడ్డాయి, ఈసారీ చేరలేదు.
}
journal.window.import.takeoutphotos.recap.matched = { $quantity ->
    [one] ఎంచుకున్న 1 ఫోటో మీ జర్నల్‌లో ఇప్పటికే ఉన్న ఫోటోతో సరిపోయింది, లింక్ అయి ఉంటుంది.
   *[other] ఎంచుకున్న { $display } ఫోటోలు మీ జర్నల్‌లో ఇప్పటికే ఉన్న ఫోటోలతో సరిపోయాయి, లింక్ అయి ఉంటాయి.
}
journal.window.import.takeoutphotos.recap.received = { $quantity ->
    [one] 1 ఫోటో ఇప్పటికే మీ జర్నల్‌కు చేరింది, అక్కడే ఉంటుంది.
   *[other] { $display } ఫోటోలు ఇప్పటికే మీ జర్నల్‌కు చేరాయి, అక్కడే ఉంటాయి.
}
journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
    [one] ఎంచుకున్న వాటిలో ఇంతకుముందు మీ జర్నల్ నుండి తీసివేసిన 1 ఫోటో తిరిగి చేరలేదు.
   *[other] ఎంచుకున్న వాటిలో ఇంతకుముందు మీ జర్నల్ నుండి తీసివేసిన { $display } ఫోటోలు తిరిగి చేరలేదు.
}
journal.window.import.takeoutphotos.resuming.lostack = ఎంచుకున్న ఫోటోలన్నీ మీ జర్నల్‌లో ఇప్పటికే లెక్కలోకి వచ్చాయి. ఇక ఏ ఫోటోలూ పంపకుండానే ఈ దిగుమతి పూర్తి చేయడానికి నిర్ధారించండి.
journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
    [one] తీసుకురావడానికి 1 ఫోటో మిగిలి ఉంది.
   *[other] తీసుకురావడానికి { $display } ఫోటోలు మిగిలి ఉన్నాయి.
}
journal.window.import.takeoutphotos.stale.body = ఈ సమీక్ష పూర్తయి ఉండవచ్చు, రద్దయి ఉండవచ్చు, లేదా గడువు అయి ఉండవచ్చు. మీ కంప్యూటర్‌లోని solstone యాప్‌లో దిగుమతి నుండి స్కాన్ మొదలుపెట్టండి లేదా మళ్ళీ స్కాన్ చేయండి.
journal.window.import.takeoutphotos.stale.heading = ఈ సమీక్ష లింక్ ఇక యాక్టివ్‌గా లేదు
journal.window.import.takeoutphotos.stalenotice = ఈ సమీక్ష మారింది, కాబట్టి తాజా సంఖ్యలు కింద కనిపిస్తున్నాయి.
journal.window.import.takeoutphotos.summary.plain = { $quantity ->
    [one] మీ జర్నల్ గుర్తుండిపోయే 1 ఫోటోను ఎంచుకుంది.
   *[other] మీ జర్నల్ గుర్తుండిపోయే { $display } ఫోటోలను ఎంచుకుంది.
}
journal.window.import.takeoutphotos.summary.single = { $quantity ->
    [one] మీ జర్నల్ గుర్తుండిపోయే 1 ఫోటోను ఎంచుకుంది ({ $date }).
   *[other] మీ జర్నల్ గుర్తుండిపోయే { $display } ఫోటోలను ఎంచుకుంది ({ $date }).
}
journal.window.import.takeoutphotos.summary.span = మీ జర్నల్ గుర్తుండిపోయే { $display } ఫోటోలను ఎంచుకుంది ({ $earliest } నుండి { $latest } వరకు).
journal.window.import.takeoutphotos.tgznote = మీరు నిర్ధారించాక మీ కంప్యూటర్‌లో TGZ ఆర్కైవ్‌లను లోకల్‌గా రెండోసారి చదవాల్సి ఉంటుంది.
journal.window.import.takeoutphotos.thinkingnotsetup = ఆలోచన ఇంకా సెటప్ కాలేదు. అయినా ఈ ఫోటోలు ఇప్పుడే వచ్చి వివరణ కోసం వేచి ఉండవచ్చు.
journal.window.import.takeoutphotos.unavailable.body = మీ జర్నల్ ఇంకా Google Takeout ఫోటో సమీక్షకు మద్దతు ఇవ్వదు. మీ జర్నల్‌ను అప్‌డేట్ చేసి, తర్వాత మీ కంప్యూటర్‌లోని solstone యాప్‌లో దిగుమతి నుండి స్కాన్ మొదలుపెట్టండి.
journal.window.import.takeoutphotos.unavailable.heading = Google Takeout ఫోటోలను సమీక్షించడానికి మీ జర్నల్‌ను అప్‌డేట్ చేయండి
journal.window.import.takeoutphotos.units.days = { $quantity ->
    [one] 1 రోజు
   *[other] { $display } రోజులు
}
journal.window.import.takeoutphotos.units.gloss = మీరు వెతకగలిగేలా మీ జర్నల్ ప్రతి కొత్త ఫోటోను ఒకసారి వివరిస్తుంది. ఇప్పటికే ఉన్న కాపీతో సరిగ్గా సరిపోయే ఫోటో రాగానే, మరో కాపీ చేర్చకుండా దాన్ని లింక్ చేస్తుంది. ముందుగా ఇటీవలి రోజులను ప్రాసెస్ చేస్తుంది. ఆ తర్వాత పాత రోజులను తాజా తేదీ నుండి పాత తేదీ వరకు వరుసగా ప్రాసెస్ చేస్తుంది. మీ ఎగుమతి ఉన్న చోటే మీ ప్రధాన కాపీగా ఉంటుంది.
journal.window.import.takeoutphotos.units.heading = ఈ దిగుమతి ప్రాసెస్ చేసేవి
journal.window.import.takeoutphotos.units.photos = { $quantity ->
    [one] 1 ఫోటో
   *[other] { $display } ఫోటోలు
}
journal.window.import.takeoutphotos.units.segments = { $quantity ->
    [one] ~1 సెగ్మెంట్
   *[other] ~{ $display } సెగ్మెంట్‌లు
}
journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
    [one] ~1 ఆలోచన
   *[other] ~{ $display } ఆలోచనలు
}
journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
    [one] స్కాన్‌లో 1 అంశాన్ని చదవలేక దాటవేసింది.
   *[other] స్కాన్‌లో { $display } అంశాలను చదవలేక దాటవేసింది.
}
journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
    [one] స్కాన్‌లో మద్దతు లేని ఫార్మాట్‌లోని 1 ఫోటోను దాటవేసింది.
   *[other] స్కాన్‌లో మద్దతు లేని ఫార్మాట్‌లలోని { $display } ఫోటోలను దాటవేసింది.
}
journal.window.import.takeoutphotos.updateerror = ఈ సమీక్షను అప్‌డేట్ చేయడానికి మీ జర్నల్‌తో కనెక్ట్ కాలేదు. మళ్ళీ ప్రయత్నించండి.
journal.window.import.status.stage.detect = ఫైల్‌ను తనిఖీ చేయడం
journal.window.import.status.stage.unknown = ప్రాసెస్ చేయడం
journal.window.import.strings.stage.stage = దశ
journal.window.import.status.failed.line.execution = ఫైల్‌ను ప్రాసెస్ చేస్తున్నప్పుడు దిగుమతి విఫలమైంది
journal.window.import.status.failed.line.publication = మీ జర్నల్‌లో సేవ్ చేస్తున్నప్పుడు దిగుమతి విఫలమైంది
journal.window.import.status.unconfirmed.line.publication = మీ జర్నల్‌లో సేవ్ అయిందో లేదో నిర్ధారించలేకపోయింది
journal.window.import.status.unconfirmed.line.finalization = పూర్తయిందో లేదో నిర్ధారించలేకపోయింది
journal.window.import.status.failed.line.timeout = పూర్తయ్యేలోపే సమయం ముగిసింది
journal.window.import.status.unconfirmed.line.timeout = నిర్ధారణ లేకుండానే సమయం ముగిసింది
journal.window.import.status.unconfirmed.line.interrupted = పూర్తయ్యేలోపే అంతరాయం కలిగింది
journal.window.import.status.unavailable.line.storage = సేవ్ చేసిన స్థితిని తనిఖీ చేయలేకపోయింది
journal.window.import.status.failed.line.detect = ఫైల్‌ను తనిఖీ చేస్తున్నప్పుడు దిగుమతి విఫలమైంది
journal.window.import.detail.failed.lead.execution = ఫైల్‌ను ప్రాసెస్ చేస్తున్నప్పుడు ఈ దిగుమతి విఫలమైంది.
journal.window.import.detail.failed.lead.publication = మీ జర్నల్‌లో సేవ్ చేస్తున్నప్పుడు ఈ దిగుమతి విఫలమైంది.
journal.window.import.detail.unconfirmed.lead.publication = ఈ దిగుమతి సేవ్ చేయడం పూర్తయిందో లేదో మీ జర్నల్ నిర్ధారించలేకపోయింది.
journal.window.import.detail.unconfirmed.lead.finalization = ఈ దిగుమతి పూర్తయిందో లేదో మీ జర్నల్ నిర్ధారించలేకపోయింది.
journal.window.import.detail.failed.lead.timeout = పూర్తయ్యేలోపే ఈ దిగుమతి సమయం ముగిసింది.
journal.window.import.detail.unconfirmed.lead.timeout = ఈ దిగుమతి పూర్తయిందో లేదో మీ జర్నల్ నిర్ధారించేలోపే సమయం ముగిసింది.
journal.window.import.detail.unconfirmed.lead.interrupted = పూర్తయ్యేలోపే ఈ దిగుమతికి అంతరాయం కలిగింది.
journal.window.import.detail.unavailable.lead.storage = ఈ దిగుమతి సేవ్ చేసిన స్థితిని మీ జర్నల్ తనిఖీ చేయలేకపోయింది.
journal.window.import.detail.failed.lead.detect = ఫైల్‌ను తనిఖీ చేస్తున్నప్పుడు ఈ దిగుమతి విఫలమైంది.
journal.window.import.detail.failed.lead.generic = ప్రాసెస్ చేస్తున్నప్పుడు ఈ దిగుమతి విఫలమైంది.
journal.window.import.detail.outcome.next.execution = ఫైల్ మామూలుగా తెరుచుకుంటోందో లేదో, మద్దతు ఉన్న ఫార్మాట్‌లో ఉందో లేదో సరిచూడండి, అలాగే దాన్ని మళ్ళీ దిగుమతి చేసే ముందు మీ జర్నల్‌ను సరిచూడండి.
journal.window.import.detail.outcome.next.detect = ఫైల్ మామూలుగా తెరుచుకుంటోందో లేదో, మద్దతు ఉన్న ఫార్మాట్‌లో ఉందో లేదో సరిచూసి, ఆపై దాన్ని మళ్ళీ దిగుమతి చేయడానికి ప్రయత్నించండి.
journal.window.import.detail.outcome.next.publication.failed = మీ జర్నల్‌లో ఖాళీ చోటు ఉందో లేదో సరిచూసి, దీన్ని మళ్ళీ దిగుమతి చేసే ముందు ఈ ఫైల్‌లోనివి ఏవైనా ఇప్పటికే ఉన్నాయో లేదో సరిచూడండి.
journal.window.import.detail.outcome.next.check.before.reimport = ఈ ఫైల్‌లోనివి ఏవైనా ఇప్పటికే ఉన్నాయో లేదో తెలుసుకోవడానికి దాన్ని మళ్ళీ దిగుమతి చేసే ముందు మీ జర్నల్‌ను సరిచూడండి.
journal.window.import.detail.outcome.next.timeout = మళ్ళీ ప్రయత్నించే ముందు ఈ ఫైల్‌లోనివి ఏవైనా ఇప్పటికే ఉన్నాయో లేదో తెలుసుకోవడానికి మీ జర్నల్‌ను సరిచూడండి.
journal.window.import.detail.outcome.next.interrupted = ఈ దిగుమతి నడుస్తున్నప్పుడు మీ జర్నల్ రీస్టార్ట్ అయి ఉండవచ్చు. దీన్ని మళ్ళీ దిగుమతి చేసే ముందు ఈ ఫైల్‌లోనివి ఏవైనా ఇప్పటికే ఉన్నాయో లేదో సరిచూడండి.
journal.window.import.detail.outcome.next.reload.or.check = ఈ పేజీని మళ్ళీ లోడ్ చేయండి, లేదా ఈ ఫైల్‌లోనివి ఏవైనా ఇప్పటికే ఉన్నాయో లేదో చూడడానికి మీ జర్నల్‌ను సరిచూడండి.
journal.window.import.detail.outcome.next.failed.generic = ఫైల్‌ను, మీ జర్నల్‌ను సరిచూసి, ఆపై దాన్ని మళ్ళీ దిగుమతి చేయడానికి ప్రయత్నించండి.
journal.window.import.link.label.view.import.details = దిగుమతి వివరాలు చూడండి
journal.window.backup.history.details = ఈ బ్యాకప్ గురించి
journal.window.backup.verification.passed = తనిఖీ చేసిన డేటాలో సమస్యలు ఏవీ కనిపించలేదు

journal.window.import.history.label.added = చేర్చినది

journal.window.backup.copy.operation.reason.labels.backup.running = బ్యాకప్ పని నడుస్తోంది, కాబట్టి ఏదీ ఆఫ్ కాలేదు లేదా తొలగలేదు. అది పూర్తయ్యే వరకు వేచి ఉండి, మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.teardown.not.started = మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించడం స్టార్ట్ కాలేదు. బ్యాకప్‌లో ఎలాంటి మార్పులూ చేయలేదు. మళ్ళీ ప్రయత్నించండి, అయినా స్టార్ట్ కాకపోతే సహాయం పొందండి.

journal.window.backup.copy.operation.reason.labels.teardown.partial = మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించడం మధ్యలోనే ఆగిపోయింది, కాబట్టి అందులో కొంత లేదా అంతా తొలగిపోయి ఉండవచ్చు. బ్యాకప్ ఇంకా ఆన్‌లో ఉంటే పూర్తి చేయడానికి మళ్ళీ ప్రయత్నించండి. మళ్ళీ ఆగిపోతే సహాయం పొందండి.

journal.window.import.detail.merge.entities.created = { $quantity ->
    [one] { $count } సృష్టించబడింది
   *[other] { $count } సృష్టించబడ్డాయి
    }

journal.window.import.detail.merge.entities.merged = { $quantity ->
    [one] { $count } జత అయింది
   *[other] { $count } జత అయ్యాయి
    }

journal.window.import.detail.merge.facets.created = { $quantity ->
    [one] { $count } సృష్టించబడింది
   *[other] { $count } సృష్టించబడ్డాయి
    }

journal.window.import.detail.merge.facets.merged = { $quantity ->
    [one] { $count } జత అయింది
   *[other] { $count } జత అయ్యాయి
    }

journal.window.import.detail.merge.imports.copied = { $quantity ->
    [one] { $count } కాపీ అయింది
   *[other] { $count } కాపీ అయ్యాయి
    }

journal.window.import.detail.merge.imports.skipped = { $quantity ->
    [one] { $count } దాటవేయబడింది
   *[other] { $count } దాటవేయబడ్డాయి
    }

journal.window.stored.body.summary.retained.unfiled = { $quantity ->
    [one] అప్‌డేట్ చేసిన 1 ఎంట్రీ ఫాసెట్ లేకుండానే ఉంది.
   *[other] అప్‌డేట్ చేసిన { $count } ఎంట్రీలు ఫాసెట్ లేకుండానే ఉన్నాయి.
    }

journal.window.stored.body.summary.strava.kept.unfiled = { $quantity ->
    [one] 1 వ్యాయామం ఫాసెట్ లేకుండానే ఉంది.
   *[other] { $count } వ్యాయామాలు ఫాసెట్ లేకుండానే ఉన్నాయి.
    }

journal.window.stored.event.rrule.nth.fri = { $position ->
    [first] మొదటి శుక్రవారం
    [second] రెండో శుక్రవారం
    [third] మూడో శుక్రవారం
    [fourth] నాలుగో శుక్రవారం
    [fifth] ఐదో శుక్రవారం
   *[last] చివరి శుక్రవారం
    }

journal.window.stored.event.rrule.nth.mon = { $position ->
    [first] మొదటి సోమవారం
    [second] రెండో సోమవారం
    [third] మూడో సోమవారం
    [fourth] నాలుగో సోమవారం
    [fifth] ఐదో సోమవారం
   *[last] చివరి సోమవారం
    }

journal.window.stored.event.rrule.nth.sat = { $position ->
    [first] మొదటి శనివారం
    [second] రెండో శనివారం
    [third] మూడో శనివారం
    [fourth] నాలుగో శనివారం
    [fifth] ఐదో శనివారం
   *[last] చివరి శనివారం
    }

journal.window.stored.event.rrule.nth.sun = { $position ->
    [first] మొదటి ఆదివారం
    [second] రెండో ఆదివారం
    [third] మూడో ఆదివారం
    [fourth] నాలుగో ఆదివారం
    [fifth] ఐదో ఆదివారం
   *[last] చివరి ఆదివారం
    }

journal.window.stored.event.rrule.nth.thu = { $position ->
    [first] మొదటి గురువారం
    [second] రెండో గురువారం
    [third] మూడో గురువారం
    [fourth] నాలుగో గురువారం
    [fifth] ఐదో గురువారం
   *[last] చివరి గురువారం
    }

journal.window.stored.event.rrule.nth.tue = { $position ->
    [first] మొదటి మంగళవారం
    [second] రెండో మంగళవారం
    [third] మూడో మంగళవారం
    [fourth] నాలుగో మంగళవారం
    [fifth] ఐదో మంగళవారం
   *[last] చివరి మంగళవారం
    }

journal.window.stored.event.rrule.nth.wed = { $position ->
    [first] మొదటి బుధవారం
    [second] రెండో బుధవారం
    [third] మూడో బుధవారం
    [fourth] నాలుగో బుధవారం
    [fifth] ఐదో బుధవారం
   *[last] చివరి బుధవారం
    }

journal.window.stored.event.rrule.on.nth = { $base }, { $days } నాడు

journal.window.backup.copy.destination.edit.refusals.setup.cut.short = అక్కడ మునుపటి సెటప్ మధ్యలోనే ఆగిపోయింది, దాన్ని పూర్తి చేయలేము. అందుకే ఏదీ సేవ్ కాలేదు. మీ bucket లో ఖాళీ ఫోల్డర్‌ను వాడండి.

journal.window.backup.copy.destination.existing.action = ఈ బ్యాకప్ వాడండి

journal.window.backup.copy.destination.existing.back = వేరే గమ్యం నమోదు చేయండి

journal.window.backup.copy.destination.existing.lead = మీ జర్నల్‌కు అక్కడ ఇప్పటికే బ్యాకప్ ఉంది. దీన్ని వాడితే, కొత్త కాపీలు అందులో ఉన్న వాటికి చేరతాయి.

journal.window.backup.copy.destination.existing.saved = సేవ్ అయింది. మీ జర్నల్‌కు అక్కడ ఇప్పటికే బ్యాకప్ ఉంది, కాబట్టి మీరు బ్యాకప్ ఆన్ చేసినప్పుడు దాని గురించి మిమ్మల్ని అడుగుతుంది.

journal.window.backup.copy.destination.existing.shared = మరో కంప్యూటర్‌లోని మీ జర్నల్ కాపీ కూడా అక్కడే బ్యాకప్ చేస్తే, రెండు కంప్యూటర్‌లూ ఒకే బ్యాకప్‌ను పంచుకుంటాయి: రెండింటిలో దేనిపైనైనా బ్యాకప్ ఆఫ్ చేసి తొలగిస్తే రెండింటికీ తొలగిపోతుంది.

journal.window.backup.copy.destination.existing.title = అక్కడ ఇప్పటికే ఉన్న బ్యాకప్ వాడాలా?

journal.window.backup.copy.destination.in.use.saved = బ్యాకప్ ఆన్ చేస్తే మీరు సేవ్ చేసిన గమ్యాన్ని వాడుతుంది:

journal.window.backup.copy.destination.in.use.unsaved = బ్యాకప్ ఆన్ చేసే ముందు ఈ గమ్యాన్ని సేవ్ చేయండి, లేదా మీరు సేవ్ చేసిన దాన్ని వాడటానికి ఈ ఫీల్డ్‌లను ఖాళీ చేయండి:

journal.window.backup.copy.destination.in.use.unsaved.first = బ్యాకప్ ఆన్ చేసే ముందు ఈ గమ్యాన్ని సేవ్ చేయండి.

journal.window.backup.copy.destination.reason.labels.repository.key.refused = అక్కడ ఇప్పటికే మీ రికవరీ కీతో తెరవలేని బ్యాకప్ ఉంది. వేరే గమ్యం ఎంచుకోండి.

journal.window.backup.copy.destination.reason.labels.setup.cut.short = అక్కడ మునుపటి సెటప్ మధ్యలోనే ఆగిపోయింది, దాన్ని పూర్తి చేయలేము. మీ bucket లో ఖాళీ ఫోల్డర్‌ను వాడండి.

journal.window.backup.copy.operation.reason.labels.backup.changed = ఇది నడుస్తున్నప్పుడు మీ బ్యాకప్ లేదా జర్నల్‌లో ఏదో మారింది, కాబట్టి ఈ ప్రయత్నం ఏమీ తొలగించలేదు. మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.backup.unread = మీడియా బయటికి తరలింపు బ్యాకప్‌లోకి ఏం తరలించిందో మీ జర్నల్ తన నమోదు నుండి తెలుసుకోలేకపోయింది, తెలుసుకోవడానికి బ్యాకప్‌ను పరిశీలించలేకపోయింది, కాబట్టి ఈ ప్రయత్నం ఏమీ తొలగించలేదు. మళ్ళీ ప్రయత్నించండి; ఇదే ఆగుతూ ఉంటే మీ కనెక్షన్, బ్యాకప్ నిల్వను సరిచూడండి.

journal.window.backup.copy.operation.reason.labels.portal.error = మీ జర్నల్ వాడగల సమాధానాన్ని సేవల పోర్టల్ ఇవ్వలేదు. కొద్ది సేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.restored.unconfirmed = మీ జర్నల్ రీస్టోర్ అయింది, కానీ దాని బ్యాకప్ సెట్టింగ్‌లను నిర్ధారించలేకపోయింది. ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆన్‌లో ఉందో సరిచూడండి.

journal.window.backup.offload.restore.unreadable.file = మీ బ్యాకప్ నుండి చదవలేకపోయింది

journal.window.backup.offload.restore.unreadable.files = { $files_quantity ->
        [one] మీ బ్యాకప్ నుండి { $files } ఫైల్‌ను చదవలేకపోయింది.
       *[other] మీ బ్యాకప్ నుండి { $files } ఫైళ్లను చదవలేకపోయింది.
    }

journal.window.backup.offload.restore.unreadable.heading = అన్నీ రీస్టోర్ చేయడం సాధ్యం కాలేదు

journal.window.backup.offload.restore.unreadable.step = మళ్ళీ ప్రయత్నించడానికి "ఈ రోజు రీస్టోర్ చేయండి" ఎంచుకోండి. దానితో అన్నీ తిరిగి రాకపోతే సహాయం పొందండి. అన్నీ తిరిగి వచ్చే వరకు మీ బ్యాకప్‌ను అలాగే ఉంచండి: దాన్ని ఆఫ్ చేయవద్దు, గమ్యం మార్చవద్దు. తిరిగి రాని వాటి ఏకైక కాపీ అందులో ఉండవచ్చు.

journal.window.backup.response.backup.refusal.your.destination.changed.since = మిమ్మల్ని అడిగిన తర్వాత మీ బ్యాకప్ గమ్యం మారింది, కాబట్టి ఏదీ ఆన్ కాలేదు, సేవ్ కాలేదు.

journal.window.backup.response.destination.result.message.saved.without.being.checked = సేవ్ అయింది, కానీ తనిఖీ కాలేదు: బ్యాకప్ ప్రోగ్రామ్ స్టార్ట్ కాలేదు

journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup = మీ జర్నల్‌కు అక్కడ ఇప్పటికే బ్యాకప్ ఉంది

journal.window.backup.status.check.unfinished.date.known = పూర్తి కాలేదు, { $recorded_at }

journal.window.backup.status.check.unfinished.date.unknown = పూర్తి కాలేదు, తేదీ తెలియదు

journal.window.backup.status.check.unfinished.weekly.date.known = పూర్తి కాలేదు, { $recorded_at }. మీ జర్నల్ ప్రతి వారం మళ్ళీ తనిఖీ చేస్తుంది.

journal.window.backup.status.check.unfinished.weekly.date.unknown = పూర్తి కాలేదు, తేదీ తెలియదు. మీ జర్నల్ ప్రతి వారం మళ్ళీ తనిఖీ చేస్తుంది.

journal.window.backup.status.last.attempt.completed.next.due = { $state ->
    [passed] మీ చివరి బ్యాకప్ { $completed_at } వద్ద పూర్తయింది. తదుపరిది { $due_at } సమయానికి జరగాల్సింది, కానీ ఇంకా పూర్తి కాలేదు.
   *[ahead] మీ చివరి బ్యాకప్ { $completed_at } వద్ద పూర్తయింది. తదుపరిది { $due_at } సమయానికి జరగాలి.
    }

journal.window.backup.status.no.message = దీనితో పాటు లోపం సందేశమేదీ సేవ్ కాలేదు.

journal.window.backup.status.schedule.next.due = { $state ->
    [passed] తదుపరి బ్యాకప్ { $due_at } సమయానికి జరగాల్సింది, కానీ ఇంకా పూర్తి కాలేదు.
   *[ahead] తదుపరి బ్యాకప్ { $due_at } సమయానికి జరగాలి.
    }

journal.window.backup.status.step.check.cannot.finish = తనిఖీ పూర్తి కాలేకపోయింది. అంటే మీ బ్యాకప్ పాడైందని కాదు, కానీ దీని కోసం సహాయం పొందండి.

journal.window.backup.status.step.check.computer.online = మీ జర్నల్ కంప్యూటర్ ఆన్‌లైన్‌లో ఉందో సరిచూడండి. అలాగే ఉంటే సహాయం పొందండి.

journal.window.backup.status.step.check.not.explained = ఈ తనిఖీ ఎందుకు విఫలమైందో మీ జర్నల్ పాత వెర్షన్ సేవ్ చేయలేదు, కాబట్టి మీ బ్యాకప్ పాడైందో లేదో ఇది చెప్పదు. తదుపరి వారపు తనిఖీ విజయవంతమైతే ఈ హెచ్చరిక పోతుంది. ఆ తర్వాత కూడా కనిపిస్తే సహాయం పొందండి.

journal.window.backup.status.step.check.storage = మీ నిల్వ లేదా దాని క్రెడెన్షియల్స్ మారి ఉంటే, బ్యాకప్‌లో "గమ్యం మార్చండి" ఎంచుకోండి. మిగతా దేనికైనా సహాయం పొందండి.

journal.window.backup.status.step.find.storage = మీ bucket, ఫోల్డర్ ఇంకా అక్కడే ఉన్నాయో సరిచూడండి. అవి వేరే చోటుకు తరలి ఉంటే, బ్యాకప్‌లో "గమ్యం మార్చండి" ఎంచుకోండి. అవి పోయుంటే, కొత్తది సెటప్ చేసే ముందు సహాయం పొందండి.

journal.window.backup.status.step.get.help = దీని కోసం సహాయం పొందండి.

journal.window.backup.status.step.key.is.kept = ఈ కీని మీ జర్నల్ తానే ఉంచుకుంటుంది. ఇది మీ రికవరీ కీ కాదు, కాబట్టి మీరు సరిచూడాల్సింది లేదా భర్తీ చేయాల్సింది ఏమీ లేదు. దీని కోసం సహాయం పొందండి.

journal.window.backup.status.step.leave.damaged = తనిఖీలో బ్యాకప్ కాపీ పాడైనట్లు తేలింది. దీని కోసం సహాయం పొందండి, అప్పటి వరకు బ్యాకప్‌ను అలాగే ఉంచండి: దాన్ని ఆఫ్ చేయవద్దు, గమ్యం మార్చవద్దు. మీ జర్నల్‌లో ఇంకా ఉన్నదాని వేరే కాపీ కోసం, జర్నల్ నుంచి కాపీని ఎగుమతి చేయండి.

journal.window.backup.status.step.leave.replaced.storage = ఈ తనిఖీ మీరు ముందు వాడిన నిల్వపై జరిగింది. కొన్ని పాత అసలు ప్రతులు అక్కడ మాత్రమే ఉండవచ్చు, కాబట్టి దాన్ని అలాగే ఉంచి దీని కోసం సహాయం పొందండి.

journal.window.backup.status.step.link.again = ఇది మీ జర్నల్ పాత కాపీ అయితే దాన్ని ఆపి, లింక్ చేయకండి. లేకపోతే బ్యాకప్ తెరిచి, "బ్యాకప్ సెటప్ చేయండి" ఎంచుకుని మళ్ళీ లింక్ చేయండి. sol pbc వద్ద మీ పాత బ్యాకప్ ఇక లేకపోతే ఇది కొత్తది స్టార్ట్ చేస్తుంది. లింక్ మళ్ళీ తిరస్కరణకు గురైతే సహాయం పొందండి.

journal.window.backup.status.step.moved.computer = మీ జర్నల్‌ను మరో కంప్యూటర్‌కు తరలించి ఉంటే, ఇక్కడ చేయాల్సిందేమీ లేదు. దీని నుండే బ్యాకప్ చేయాలనుకున్నా లేదా మరో కాపీ గురించి తెలియకపోయినా, బ్యాకప్‌ను మళ్ళీ సెటప్ చేసే ముందు సహాయం పొందండి.

journal.window.backup.status.step.reload = మళ్ళీ ప్రయత్నించడానికి ఈ పేజీని మళ్ళీ లోడ్ చేయండి. ఇదే కొనసాగితే సహాయం పొందండి.

journal.window.backup.status.step.restart.computer = మీ జర్నల్ కంప్యూటర్‌ను రీస్టార్ట్ చేయండి. ఇదే కొనసాగితే సహాయం పొందండి.

journal.window.backup.status.step.stay.online = బ్యాకప్ పూర్తయ్యే వరకు మీ జర్నల్‌ను ఆన్‌లైన్‌లో ఉంచండి. అప్పటికీ సమయం మించిపోతే సహాయం పొందండి.

journal.window.backup.status.step.try.by.hand = మళ్ళీ ప్రయత్నించడానికి బ్యాకప్‌లో "ఇప్పుడే బ్యాకప్ చేయండి" ఎంచుకోండి. ఇదే మళ్ళీ జరిగితే సహాయం పొందండి.

journal.window.backup.status.step.turn.on.in.portal = అక్కడ దీన్ని ఆన్ చేస్తే బ్యాకప్ తనంతట తానే మళ్ళీ మొదలవుతుంది. ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆగిపోయిన 30 రోజులకు sol pbc తన వద్ద ఉన్న బ్యాకప్‌ను తొలగిస్తుంది.

journal.window.backup.status.step.turn.on.in.portal.then.try = అక్కడ ఆన్ చేసి, బ్యాకప్‌లో "ఇప్పుడే బ్యాకప్ చేయండి" ఎంచుకోండి. ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆగిపోయిన 30 రోజులకు sol pbc తన వద్ద ఉన్న బ్యాకప్‌ను తొలగిస్తుంది.

journal.window.backup.status.step.wait = మీ జర్నల్ తనంతట తానే మళ్ళీ ప్రయత్నిస్తుంది. ఇదే కొనసాగితే సహాయం పొందండి.

journal.window.backup.teardown.question.again = మీ జర్నల్ కనుగొన్నది మీరు నిర్ధారించిన దానితో సరిపోలడం లేదు, కాబట్టి దీన్ని మళ్ళీ సరిచూడండి. మీ బ్యాకప్‌లో ఉన్న వాటిలో కొన్ని ఇంకెక్కడా ఉండకపోవచ్చు. ఈ ప్రయత్నం ఏమీ తొలగించలేదు.

journal.window.backup.teardown.question.copies = { $files_quantity ->
        [one] మీడియా బయటికి తరలింపు { $files } పాత అసలు ప్రతిని ({ $details }) మీ బ్యాకప్‌కు కాపీ చేసింది, కానీ దాన్ని తన వద్ద ఉన్న రికార్డింగ్‌తో మీ జర్నల్ సరిపోల్చలేకపోయింది.
       *[other] మీడియా బయటికి తరలింపు { $files } పాత అసలు ప్రతులను ({ $details }) మీ బ్యాకప్‌కు కాపీ చేసింది, కానీ వాటిని తన వద్ద ఉన్న రికార్డింగ్‌లతో మీ జర్నల్ సరిపోల్చలేకపోయింది.
    }

journal.window.backup.teardown.question.details.day = { $size }, { $date } నాడు అప్‌లోడ్ అయింది

journal.window.backup.teardown.question.details.range = { $size }, { $first } నుండి { $last } వరకు అప్‌లోడ్ అయింది

journal.window.backup.teardown.question.details.undated = { $size }, అప్‌లోడ్ తేదీ తెలియదు

journal.window.backup.teardown.question.keep = మీ బ్యాకప్ తొలగిస్తే ఇదంతా కూడా తొలగిపోతుంది. దీన్ని మీ బ్యాకప్ నుండి మీ జర్నల్ రీస్టోర్ చేయలేకపోతుంది, కాబట్టి ముందు అన్నీ రీస్టోర్ చేసినా ఇది సేవ్ కాదు. దీన్ని ఉంచుకోవాలంటే మీ బ్యాకప్‌ను ఉంచండి. ఏమీ తొలగించకుండా కొత్త బ్యాకప్‌లు ఆపాలంటే, బదులుగా బ్యాకప్‌ను పాజ్ చేయండి.

journal.window.backup.teardown.question.lead = మీ బ్యాకప్‌లో ఉన్న వాటిలో కొన్ని ఇంకెక్కడా ఉండకపోవచ్చు, కాబట్టి మిమ్మల్ని అడగడానికి మీ జర్నల్ ఆగింది. ఈ ప్రయత్నం ఏమీ తొలగించలేదు.

journal.window.backup.teardown.question.others = { $backups_quantity ->
        [one] మీ జర్నల్ గుర్తించని { $backups } బ్యాకప్ ({ $details }) కూడా మీ బ్యాకప్ నిల్వలో ఉంది.
       *[other] మీ జర్నల్ గుర్తించని { $backups } బ్యాకప్‌లు ({ $details }) కూడా మీ బ్యాకప్ నిల్వలో ఉన్నాయి.
    }

journal.window.backup.teardown.question.size.unknown = పరిమాణం తెలియదు

journal.window.backup.teardown.question.unlooked = మీ జర్నల్ మీ బ్యాకప్ మొత్తాన్ని చూడలేకపోయింది, కాబట్టి దానికి తెలియని అంశాలు అక్కడ ఉండవచ్చు.

journal.window.export.offload.unconfirmed.body = బయటికి తరలించిన { $size } రికార్డింగ్‌లు ఈ జర్నల్‌లో లేవు, ఈ ZIP లోనూ రావు. మీ బ్యాకప్ వాటిని రీస్టోర్ చేయగలదో మీ జర్నల్ నిర్ధారించలేకపోతోంది. ఈ జర్నల్‌ను నిలిపివేసే ముందు బ్యాకప్ తెరిచి రీస్టోర్ ప్రయత్నించండి.

journal.window.export.offload.unconfirmed.title = పాత రికార్డింగ్‌లు ({ $days }) రీస్టోర్ అవుతాయో నిర్ధారించలేకపోయింది

journal.window.export.ready.meta.dated = { $mode } · { $size } · { $day } { $time } వద్ద సిద్ధం అయింది

journal.window.export.sized.counting.again = { $measured_at } వద్ద లెక్కించింది · { $days } · { $files }. ఇప్పుడు మళ్ళీ లెక్కిస్తోంది.

journal.window.export.sized.on.date = { $measured_at } వద్ద లెక్కించింది · { $days } · { $files }

journal.window.import.removal.receipt.erase.when.many = { $when ->
        [today] మీరు వీటిని రీస్టోర్ చేయకపోతే ఈ రోజు తుడిచివేయబడతాయి.
        [tomorrow] మీరు వీటిని రీస్టోర్ చేయకపోతే రేపు తుడిచివేయబడతాయి.
       *[date] మీరు వీటిని రీస్టోర్ చేయకపోతే { $erase_day } నాడు తుడిచివేయబడతాయి.
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
        [today] మీరు దీన్ని రీస్టోర్ చేయకపోతే ఈ రోజు తుడిచివేయబడుతుంది.
        [tomorrow] మీరు దీన్ని రీస్టోర్ చేయకపోతే రేపు తుడిచివేయబడుతుంది.
       *[date] మీరు దీన్ని రీస్టోర్ చేయకపోతే { $erase_day } నాడు తుడిచివేయబడుతుంది.
    }

journal.window.backup.copy.destination.edit.refusals.access = మీ నిల్వ యాక్సెస్‌ను నిరాకరించింది, కాబట్టి ఏదీ సేవ్ కాలేదు. బకెట్ పేరును, ఈ క్రెడెన్షియల్స్‌తో అక్కడ చదవడానికి, రాయడానికి, తొలగించడానికి వీలుందో లేదో సరిచూడండి.

journal.window.backup.copy.destination.edit.refusals.backup.key.refused = మీ నిల్వ ఈ క్రెడెన్షియల్స్‌ను అంగీకరించింది, కానీ అక్కడి బ్యాకప్‌ను మీ జర్నల్ సొంత కీ తెరవలేకపోయింది, కాబట్టి ఏదీ సేవ్ కాలేదు. దీని కోసం సహాయం పొందండి.

journal.window.backup.copy.destination.reason.labels.access = మీ నిల్వ యాక్సెస్‌ను నిరాకరించింది. బకెట్ పేరును, ఈ క్రెడెన్షియల్స్‌తో అక్కడ చదవడానికి, రాయడానికి, తొలగించడానికి వీలుందో లేదో సరిచూడండి.

journal.window.backup.copy.destination.reason.labels.credentials.refused = గమ్యం క్రెడెన్షియల్స్‌ను తిరస్కరించింది. వాటిని సరిచూసి మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.management.rotate.failed.changing = కొత్త రికవరీ కీకి మారడం పూర్తి కాలేదు. "రికవరీ కీ చూడండి" ఎంచుకుని కొత్త కీని సేవ్ చేయండి, పాత కీని కూడా అలాగే ఉంచుకోండి. అదే కొత్త కీతో పూర్తి చేయడానికి మళ్ళీ కీని భర్తీ చేయండి. అది పని చేయకపోతే సహాయం పొందండి.

journal.window.backup.copy.management.rotate.failed.replaced = "రికవరీ కీ చూడండి" ఎంచుకుని అది చూపే కీని సేవ్ చేయండి. ఇప్పుడు అదే మీ రికవరీ కీ; దానితో చేసిన బ్యాకప్ పూర్తయ్యాక అది రీస్టోర్ చేయగలదు.

journal.window.backup.copy.management.rotate.failed.unchanged = మీ రికవరీ కీ భర్తీ కాలేదు. మీరు సేవ్ చేసిన కీనే ఉంచుకోండి.

journal.window.backup.copy.management.status.labels.last.prune.failed = పూర్తి కాలేదు

journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed = మీ జర్నల్ మీ బ్యాకప్‌ను తెరవలేకపోయింది.

journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive = సేవల పోర్టల్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆన్ కాలేదు, అందుకే మీడియా రీస్టోర్ ఆగిపోయింది.

journal.window.backup.copy.offload.restore.reason.labels.segment.identity = మీ జర్నల్ కొన్ని ఫైల్‌లను తన రికార్డింగ్‌లలో ఏదానితోనూ సరిపోల్చలేకపోయింది, అందుకే అవి రీస్టోర్ కాలేదు.

journal.window.backup.copy.operation.reason.labels.backup.setup.changed = కొత్త రికవరీ కీకి మారడం పూర్తి కాకముందే మీ బ్యాకప్ సెటప్ మారిపోయింది, కాబట్టి కీని మళ్ళీ భర్తీ చేసినా ఇది పూర్తి కాదు. "రికవరీ కీ చూడండి" ఎంచుకుని కొత్త కీని సేవ్ చేయండి, పాత కీని కూడా అలాగే ఉంచుకోండి. తర్వాత సహాయం పొందండి.

journal.window.backup.copy.operation.reason.labels.destination.changed = ఇది నడుస్తున్నప్పుడే మీ బ్యాకప్ సెట్టింగ్‌లు మారిపోయాయి, అందుకే ఆగిపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.journal.busy = మీ జర్నల్‌లో మరో మార్పు ఇంకా నడుస్తోంది. కొద్దిసేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.window.backup.copy.operation.reason.labels.pds.recovery.bound = మీ జర్నల్ పర్సనల్ డేటా సర్వర్ దీనిపై ఆధారపడి ఉంది కాబట్టి, మీ రికవరీ కీని భర్తీ చేయలేరు.

journal.window.backup.copy.operation.reason.labels.recovery.key.refused = మీ జర్నల్ వద్ద ఉన్న రికవరీ కీ ఈ బ్యాకప్‌ను తెరవడం లేదు, కాబట్టి ఇక్కడ కీని భర్తీ చేయలేం. దీని కోసం సహాయం పొందండి.

journal.window.backup.copy.operation.reason.labels.teardown.unknown = ఆఫ్ చేయడం ఎంతవరకు జరిగిందో మీ జర్నల్ గుర్తించలేకపోతోంది, కాబట్టి మీ బ్యాకప్‌లో కొంత లేదా అంతా తొలగిపోయి ఉండవచ్చు. మీ జర్నల్‌ను రీస్టార్ట్ చేసి, మళ్ళీ బ్యాకప్ తెరవండి. బ్యాకప్ ఇంకా ఆన్‌లో ఉంటే పూర్తి చేయడానికి మళ్ళీ ప్రయత్నించండి.

journal.window.backup.offload.restore.step.again = మీ బ్యాకప్ నుండి ఏదీ తీసివేయలేదు. మళ్ళీ ప్రయత్నించండి, మళ్ళీ అలాగే జరిగితే సహాయం పొందండి.

journal.window.backup.offload.restore.step.conflict = మీ జర్నల్‌లో ఉన్న ఫైల్ మీకు కావలసింది కాకపోతే సహాయం పొందండి. అప్పటి వరకు మీ బ్యాకప్‌ను అలాగే ఉంచండి.

journal.window.backup.offload.restore.step.keep = దీని కోసం సహాయం పొందండి. అప్పటి వరకు మీ బ్యాకప్‌ను అలాగే ఉంచండి: దాన్ని ఆఫ్ చేయకండి, దాని గమ్యాన్ని మార్చకండి. తిరిగి రాని వాటి ఏకైక కాపీ అందులో ఉండవచ్చు.

journal.window.backup.offload.restore.step.online = మీ బ్యాకప్ నుండి ఏదీ తీసివేయలేదు. మీ జర్నల్ కంప్యూటర్ ఆన్‌లైన్‌లో ఉందో లేదో సరిచూసి మళ్ళీ ప్రయత్నించండి. మళ్ళీ అలాగే జరిగితే సహాయం పొందండి.

journal.window.backup.offload.restore.step.portal = అక్కడ దాన్ని ఆన్ చేసి మళ్ళీ ప్రయత్నించండి. ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆగిన 30 రోజుల తర్వాత, sol pbc తన వద్ద ఉన్న బ్యాకప్‌ను తొలగిస్తుంది.

journal.window.backup.offload.restore.step.restart = మీ బ్యాకప్ నుండి ఏదీ తీసివేయలేదు. మీ జర్నల్‌ను రీస్టార్ట్ చేసి మళ్ళీ ప్రయత్నించండి. మళ్ళీ అలాగే జరిగితే సహాయం పొందండి.

journal.window.backup.offload.restore.step.space = మీ బ్యాకప్ నుండి ఏదీ తీసివేయలేదు. మీ జర్నల్ కంప్యూటర్‌లో కొంత చోటు ఖాళీ చేసి మళ్ళీ ప్రయత్నించండి. మళ్ళీ అలాగే జరిగితే సహాయం పొందండి.

journal.window.backup.offload.stopped.step.daily = మీ బ్యాకప్‌లోని దాని కాపీని తనిఖీ చేసే వరకు అది అసలు ప్రతిని తీసివేయదు. అది ప్రతి రోజూ మళ్ళీ ప్రయత్నిస్తుంది. ఇది అలాగే కొనసాగితే సహాయం పొందండి.

journal.window.backup.offload.stopped.step.once = మీ బ్యాకప్‌లోని దాని కాపీని తనిఖీ చేసే వరకు అది అసలు ప్రతిని తీసివేయదు. మళ్ళీ అలాగే జరిగితే సహాయం పొందండి.

journal.window.backup.response.destination.result.message.the.destination.refused.access = గమ్యం యాక్సెస్‌ను నిరాకరించింది

journal.window.backup.restored.aside = { $files_quantity ->
        [one] మీ జర్నల్ రీస్టోర్ చేస్తున్నప్పుడు ఏ రికార్డింగ్‌తోనూ సరిపోల్చలేని { $files } ఫైల్‌ను పక్కన పెట్టింది. అది మీకు తిరిగి కావలసిన రికార్డింగ్ కావచ్చు, లేదా మీరు ఆ తర్వాత తుడిచివేసిన దాని కాపీ కావచ్చు.
       *[other] మీ జర్నల్ రీస్టోర్ చేస్తున్నప్పుడు ఏ రికార్డింగ్‌తోనూ సరిపోల్చలేని { $files } ఫైల్‌లను పక్కన పెట్టింది. అవి మీకు తిరిగి కావలసిన రికార్డింగ్‌లు కావచ్చు, లేదా మీరు ఆ తర్వాత తుడిచివేసిన వాటి కాపీలు కావచ్చు.
    }

journal.window.backup.restored.aside.step = { $files_quantity ->
        [one] దాన్ని తిరిగి ఉంచడానికి లేదా తీసివేయడానికి సహాయం పొందండి.
       *[other] వాటిని తిరిగి ఉంచడానికి లేదా తీసివేయడానికి సహాయం పొందండి.
    }

journal.window.backup.restored.aside.stored = { $files_quantity ->
        [one] మీ బ్యాకప్ నిల్వలో అది కూడా ఇంకా ఉండవచ్చు.
       *[other] మీ బ్యాకప్ నిల్వలో అవి కూడా ఇంకా ఉండవచ్చు.
    }

journal.window.backup.restored.hide = దీన్ని దాచండి

journal.window.backup.restored.untold = { $files_quantity ->
        [one] మీ జర్నల్ రీస్టోర్ అయినప్పుడు { $files } ఫైల్ తిరిగి రాలేదు, దాన్ని కావాలనే తీసివేశారో లేదో మీ జర్నల్ గుర్తించలేకపోతోంది. దాని కోసం వెతకడానికి సహాయం పొందండి, వెతికే వరకు మీ బ్యాకప్ నిల్వను అలాగే ఉంచుకోండి: అది ఇంకా అక్కడ ఉండవచ్చు.
       *[other] మీ జర్నల్ రీస్టోర్ అయినప్పుడు { $files } ఫైల్‌లు తిరిగి రాలేదు, వాటిని కావాలనే తీసివేశారో లేదో మీ జర్నల్ గుర్తించలేకపోతోంది. వాటి కోసం వెతకడానికి సహాయం పొందండి, వెతికే వరకు మీ బ్యాకప్ నిల్వను అలాగే ఉంచుకోండి: అవి ఇంకా అక్కడ ఉండవచ్చు.
    }

journal.window.backup.restored.untold.unknown = మీ జర్నల్ రీస్టోర్ అయినప్పుడు ఏవైనా ఫైల్‌లు లోపించాయో లేదో తనిఖీ చేయలేకపోయింది. వాటి కోసం వెతకడానికి సహాయం పొందండి, వెతికే వరకు మీ బ్యాకప్ నిల్వను అలాగే ఉంచుకోండి: అవి ఇంకా అక్కడ ఉండవచ్చు.

journal.window.export.err.busy.body = మరో కాపీ ఇప్పటికే సిద్ధమవుతోంది లేదా డౌన్‌లోడ్ అవుతోంది. అది పూర్తయ్యాక మళ్ళీ ప్రయత్నించండి.

journal.window.export.err.busy.title = మరో కాపీ ప్రక్రియ జరుగుతోంది

journal.window.export.err.download.body = సిద్ధం చేసిన ZIP లేదు లేదా చదవడం సాధ్యం కావడం లేదు. కొత్త కాపీని సిద్ధం చేయండి, మళ్ళీ అలాగే జరిగితే సహాయం పొందండి.

journal.window.export.err.download.title = ఈ కాపీని డౌన్‌లోడ్ చేయలేకపోయింది

journal.window.import.consent.removal.never.started.many = అవి ఎప్పుడూ స్టార్ట్ కాలేదు, కాబట్టి మీ జర్నల్‌లోకి ఏమీ తీసుకురాలేదు.

journal.window.import.consent.removal.never.started.one = అది ఎప్పుడూ స్టార్ట్ కాలేదు, కాబట్టి మీ జర్నల్‌లోకి ఏమీ తీసుకురాలేదు.

journal.window.import.consent.removal.never.started.own.erase = ఇది ప్రతి దిగుమతి ఉంచిన అసలు ఫైల్‌ను, మీ దిగుమతి చరిత్రలోని దాని వరుసను తుడిచివేస్తుంది.

journal.window.import.consent.removal.never.started.own.move = ఇది ప్రతి దిగుమతి ఉంచిన అసలు ఫైల్‌ను, మీ దిగుమతి చరిత్రలోని దాని వరుసను తరలిస్తుంది.

journal.window.import.detail.audio.gap.part = రికార్డింగ్‌లో { $start } నుండి { $end } వరకు

journal.window.import.detail.audio.gap.recording = { $recorded } నాటి రికార్డింగ్‌లో { $start } నుండి { $end } వరకు

journal.window.import.detail.audio.gap.said = { $quantity ->
    [one] ఒక రికార్డింగ్‌లోని కొంత భాగం చదవలేకపోయింది, కాబట్టి అది మీ జర్నల్‌లో లేదు. మిగతా రికార్డింగ్ ఉంది.
   *[other] { $count } రికార్డింగ్‌లలోని కొన్ని భాగాలు చదవలేకపోయింది, కాబట్టి అవి మీ జర్నల్‌లో లేవు. ప్రతి రికార్డింగ్ మిగతా భాగం ఉంది.
}

journal.window.import.detail.audio.gap.step.app = అసలు ప్రతి ఇంకా { $app } యాప్‌లో ఉంటే, ఏం లోపించిందో సరిచూడటానికి దాన్ని అక్కడ ప్లే చేయండి. మీ జర్నల్ మళ్ళీ ప్రయత్నించదు.

journal.window.import.detail.audio.gap.step.file = అసలు ప్రతి ఇంకా మీ దగ్గర ఉంటే, ఏం లోపించిందో సరిచూడటానికి దాన్ని ప్లే చేయండి. మీ జర్నల్ మళ్ళీ ప్రయత్నించదు.

journal.window.import.detail.details.label = వివరాలు

journal.window.import.history.count.imports = { $import_quantity ->
    [one] { $imports } దిగుమతి
   *[other] { $imports } దిగుమతులు
}

journal.window.import.import.delete.copy.waits.erase = దిగుమతి లేదా మరో తొలగింపు ఇంకా నడుస్తోంది కాబట్టి దీన్ని తుడిచివేయలేదు. అది పూర్తయ్యాక మళ్ళీ ప్రయత్నించండి.

journal.window.import.import.delete.copy.waits.move = దిగుమతి లేదా మరో తొలగింపు ఇంకా నడుస్తోంది కాబట్టి దీన్ని తరలించలేదు. అది పూర్తయ్యాక మళ్ళీ ప్రయత్నించండి.

journal.window.import.removal.date.added = చేర్చిన తేదీ: { $day }

journal.window.import.import.delete.copy.originals.go.many = ట్రాష్‌లో ఉన్న వాటి సెగ్మెంట్‌ల అసలు మీడియా కూడా వాటితో పాటే తుడిచివేయబడుతుంది.

journal.window.import.import.delete.copy.originals.go.one = ట్రాష్‌లో ఉన్న దీని సెగ్మెంట్‌ల అసలు మీడియా కూడా దీనితో పాటే తుడిచివేయబడుతుంది.

journal.window.import.import.delete.copy.originals.stay.many = వాటి సెగ్మెంట్‌లలోని పాడైన అసలు ప్రతులు వాటి తుడిచివేత తేదీ వరకు ట్రాష్‌లో ఉంటాయి. దిగుమతులు తుడిచివేయబడిన తర్వాత, ఆ అసలు ప్రతులను మీరు రీస్టోర్ చేయలేరు.

journal.window.import.import.delete.copy.originals.stay.one = దీని సెగ్మెంట్‌లలోని పాడైన అసలు ప్రతులు వాటి తుడిచివేత తేదీ వరకు ట్రాష్‌లో ఉంటాయి. ఆ దిగుమతి తుడిచివేయబడిన తర్వాత, మీరు వాటిని రీస్టోర్ చేయలేరు.

journal.window.import.import.delete.copy.shared.note = { $day }, { $time } సమయంలోని దీని ఎంట్రీకి సంబంధించిన మీ జర్నల్ నమోదు పాడవడంతో ఇది ఇక్కడే ఉండిపోయింది. మరో దిగుమతితో పంచుకున్న ఆ ఎంట్రీయే మిగిలిన చివరి కాపీ కావచ్చు. దాన్ని జ్ఞాపకాల వ్యూలో తొలగించి మళ్ళీ ప్రయత్నించండి.

journal.window.import.leave.file.question = మీరు ఎంచుకున్న ఫైల్ ఇంకా దిగుమతి కాలేదు. ఇప్పుడు వదిలి వెళ్తే, దాన్ని మళ్ళీ ఎంచుకోవాల్సి ఉంటుంది. అయినా వదిలి వెళ్ళాలా?

journal.window.backup.offload.storage.elsewhere = మీ జర్నల్ కొన్ని రికార్డింగ్‌లను ({ $dates }) పాత నిల్వలో బ్యాకప్ చేసింది. ఆ నిల్వను అలాగే ఉంచుకోండి. మీరు దానికి తిరిగి మారగలిగితే, ఆ రికార్డింగ్‌లను అక్కడ రీస్టోర్ చేయడానికి ప్రయత్నించవచ్చు.

journal.window.backup.offload.storage.restore = మీ జర్నల్ ఇప్పుడు వాడుతున్న బ్యాకప్‌లోని రికార్డింగ్‌లను రీస్టోర్ చేయడానికి ప్రయత్నిస్తుంది.

journal.window.backup.offload.storage.skipped = మీ జర్నల్ పాత నిల్వలో బ్యాకప్ చేసిన కొన్ని రికార్డింగ్‌లు తిరిగి రాలేదు.

journal.window.backup.offload.storage.unknown = కొన్ని రికార్డింగ్‌లు ({ $dates }) ఏ బ్యాకప్‌లో ఉన్నాయో మీ జర్నల్ చెప్పలేకపోతోంది. మీకు తెలిసే వరకు పాత బ్యాకప్ నిల్వ దేన్నైనా అలాగే ఉంచుకోండి.

journal.window.backup.offload.storage.elsewhere.days = { $days_quantity ->
    [one] మీ జర్నల్ { $days } రోజుకు చెందిన కొన్ని రికార్డింగ్‌లను పాత నిల్వలో బ్యాకప్ చేసింది. ఆ నిల్వను అలాగే ఉంచుకోండి. మీరు దానికి తిరిగి మారగలిగితే, ఆ రికార్డింగ్‌లను అక్కడ రీస్టోర్ చేయడానికి ప్రయత్నించవచ్చు.
   *[other] మీ జర్నల్ { $days } వేర్వేరు రోజులకు చెందిన కొన్ని రికార్డింగ్‌లను పాత నిల్వలో బ్యాకప్ చేసింది. ఆ నిల్వను అలాగే ఉంచుకోండి. మీరు దానికి తిరిగి మారగలిగితే, ఆ రికార్డింగ్‌లను అక్కడ రీస్టోర్ చేయడానికి ప్రయత్నించవచ్చు.
}

journal.window.backup.offload.storage.unknown.days = { $days_quantity ->
    [one] { $days } రోజుకు చెందిన కొన్ని రికార్డింగ్‌లు ఏ బ్యాకప్‌లో ఉన్నాయో మీ జర్నల్ చెప్పలేకపోతోంది. మీకు తెలిసే వరకు పాత బ్యాకప్ నిల్వ దేన్నైనా అలాగే ఉంచుకోండి.
   *[other] { $days } వేర్వేరు రోజులకు చెందిన కొన్ని రికార్డింగ్‌లు ఏ బ్యాకప్‌లో ఉన్నాయో మీ జర్నల్ చెప్పలేకపోతోంది. మీకు తెలిసే వరకు పాత బ్యాకప్ నిల్వ దేన్నైనా అలాగే ఉంచుకోండి.
}

journal.window.import.ox.detail.document.choice = ఈ ఫైల్ మీ జర్నల్ గుర్తించే ఎగుమతి కాదు. చదవడానికి, వెతకడానికి దీన్ని డాక్యుమెంట్‌గా తీసుకురావచ్చు.

journal.window.backup.linked.chronicle = chronicle లింక్ చేసిన ఫోల్డర్ కాబట్టి బ్యాకప్ ఆగింది. దాని కంటెంట్‌ను బ్యాకప్‌లో చేర్చడం సాధ్యం కాదు.

journal.window.backup.linked.folders = చివరి బ్యాకప్ ఈ ఫోల్డర్‌ల లింక్‌లను సేవ్ చేసింది, కానీ వాటి కంటెంట్‌ను మినహాయించింది: { $folders }

journal.window.import.detail.merge.choices.hidden = ఆర్కైవ్‌లో మీరు దాచిన ప్రదేశాలు లేదా పేర్లు ఇక్కడ కూడా దాచి ఉంటాయి.

journal.window.backup.copy.action.labels.confirm.key = కీని నిర్ధారించండి

journal.window.backup.copy.management.rotate.confirm.leak = మీ బ్యాకప్‌ను ఇప్పటికే తెరిచిన లేదా కాపీ చేసిన వారు, కాపీ చేసుకున్నదాన్ని ఇంకా చదవగలరు. అది నిల్వ ఉన్న చోటును కూడా వారు యాక్సెస్ చేయగలిగితే, మిగిలిన బ్యాకప్‌ను, ఆ తర్వాత వచ్చే ప్రతి కొత్త బ్యాకప్‌ను చదవగలరు; అదంతా తొలగించగలిగే అవకాశం కూడా ఉంది.

journal.window.backup.copy.management.rotate.confirm.leak.hosted = మీ పేరుతో సేవల పోర్టల్‌లో సైన్ ఇన్ చేయగల ఎవరైనా మీ బ్యాకప్ నిల్వ ఉన్న చోటుకు చేరుకోగలరు. మరెవరైనా అలా చేయగలిగితే, మీ కీని భర్తీ చేసే ముందు అక్కడ వారికి యాక్సెస్ లేకుండా చేయండి. సైన్-ఇన్ కోడ్‌లు మీ ఈమెయిల్‌కు వెళ్తాయి కాబట్టి, దాన్ని మీరు మాత్రమే తెరవగలరని నిర్ధారించుకోండి. ఆ తర్వాత పోర్టల్‌లో మీది కాని ఏదైనా ఈమెయిల్ లేదా పాస్‌కీని తీసివేసి, మిగిలిన ప్రతి పరికరాన్ని సైన్ అవుట్ చేయండి. ఏదైనా తీసివేయలేకపోతే, అయినా సరే మీ కీని భర్తీ చేసి సహాయం పొందండి. ఈ దశలకు ముందే భర్తీ చేసి ఉన్నా, ఇప్పుడు మీ కీని భర్తీ చేయండి. మీ బ్యాకప్‌ను ఇప్పటికే తెరిచిన వారు మరో మూడు రోజుల వరకు అది నిల్వ ఉన్న చోటుకు చేరుకోవచ్చు, మీ తర్వాతి బ్యాకప్‌లో మీ కొత్త కీని కనుగొనవచ్చు. ఎవరైనా దాన్ని తెరిచి ఉండవచ్చని అనిపిస్తే, మూడు రోజుల తర్వాత మీ కీని మరోసారి భర్తీ చేయండి.

journal.window.backup.copy.management.rotate.confirm.leak.own = మీ నిల్వలోకి వారు రాకుండా ఆపడానికి, ముందు మీ కీ భర్తీని పూర్తి చేసి కొత్త కీని సేవ్ చేయండి. ఆ తర్వాత మీ స్టోరేజ్ ప్రొవైడర్ వద్ద కొత్త క్రెడెన్షియల్స్ రూపొందించి, "గమ్యం మార్చండి" ద్వారా వాటిని ఇక్కడ నమోదు చేసి, పాత వాటిని అక్కడ వెంటనే తొలగించండి.

journal.window.backup.copy.management.rotate.confirm.leak.title = మీ పాత కీ మరెవరి వద్దైనా ఉండే అవకాశం ఉంటే, దాన్ని భర్తీ చేయడం సరిపోకపోవచ్చు

journal.window.backup.copy.management.rotate.confirm.leak.wait = ముందు దీన్ని పూర్తి చేయండి. అది పూర్తయ్యాక, మీ నిల్వలోకి ఎవరూ రాకుండా ఎలా ఆపాలో ఇక్కడ చదవవచ్చు.

journal.window.backup.copy.management.rotate.failed.left = మీ బ్యాకప్ సెటప్ మారడం వల్ల లేదా దాన్ని తనిఖీ చేయడం సాధ్యం కాకపోవడం వల్ల మీ రికవరీ కీ భర్తీ కాలేదు. మళ్ళీ "రికవరీ కీని మార్చండి" ఎంచుకుని, ముందు అక్కడ చెప్పేది చదవండి. ఇది మళ్ళీ జరిగితే సహాయం పొందండి.

journal.window.backup.copy.management.rotate.left.at = మీ మునుపటి నిల్వ "{ $where }" వద్ద కీ మార్పు అసలు పూర్తి కాలేదు.

journal.window.backup.copy.management.rotate.left.body = మీరు ఇక్కడ మీ కీని భర్తీ చేయవచ్చు. మీ మునుపటి బ్యాకప్ ఇంకా ఉంటే, ఆ తర్వాత మీ జర్నల్ దాన్ని వదులుకుంటుంది: అది ఆ బ్యాకప్‌ను మళ్ళీ వాడటం సాధ్యం కాదు, మీ కొత్త కీ దాన్ని తెరవదు, పాత కీ ఉన్న వారు మాత్రం ఇంకా తెరవగలరు. అది మీకు ఇంకా అవసరం కావచ్చనిపిస్తే, ముందు సహాయం పొందండి.

journal.window.backup.copy.management.rotate.left.earlier = మీ మునుపటి నిల్వ వద్ద కీ మార్పు అసలు పూర్తి కాలేదు.

journal.window.backup.copy.management.rotate.left.hosted = sol pbc నడిపే మీ మునుపటి ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌లో కీ మార్పు అసలు పూర్తి కాలేదు.

journal.window.backup.copy.management.rotate.left.refused = మీ జర్నల్ ఈ నిల్వకు బ్యాకప్ చేయలేకపోతోంది, కాబట్టి ఏదీ సేవ్ కాలేదు. ఇందులో మునుపటి రికవరీ కీ అవసరమయ్యే బ్యాకప్ ఉండవచ్చు, లేదా దాన్ని తనిఖీ చేయడం సాధ్యం కాలేదు. మళ్ళీ ప్రయత్నించండి, లేదా మరో బకెట్ లేదా ఫోల్డర్‌ను ఎంచుకోండి. అది పని చేయకపోతే సహాయం పొందండి.

journal.window.backup.copy.management.rotate.left.refused.enable = మీ జర్నల్ ఈ నిల్వకు బ్యాకప్ చేయలేకపోతోంది. మీరు రికవరీ కీని భర్తీ చేసినప్పుడు మీ జర్నల్ వదులుకున్న బ్యాకప్ ఇందులో ఉంది. మరో బకెట్ లేదా ఫోల్డర్‌ను ఎంచుకోండి.

journal.window.backup.copy.management.rotate.left.refused.hosted = మీ జర్నల్ sol pbc నడిపే మీ మునుపటి ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌కు తిరిగి వెళ్ళలేకపోతోంది, లేదా దాన్ని తనిఖీ చేయడం సాధ్యం కాలేదు. మళ్ళీ ప్రయత్నించండి; అది పని చేయకపోతే సహాయం పొందండి.
