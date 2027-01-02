journal.cli.client.error.malformed = జర్నల్ స్పందనను చదవడం సాధ్యం కాలేదు.

journal.cli.client.error.target.unavailable = ఎంచుకున్న జర్నల్‌ను చేరుకోలేకపోయింది. అది నడుస్తోందని, సాకెట్ లేదా పోర్ట్ దానికే చెందినవని సరిచూడండి. TCP పోర్ట్ ఎంచుకోవడానికి, { $variable } సెట్ చేయండి.

journal.cli.client.error.target.unavailable.v2 = ఎంచుకున్న జర్నల్‌తో కనెక్ట్ కాలేదు. మీ జర్నల్ నడుస్తోందని నిర్ధారించుకోండి ({ $up_cmd } రన్ చేయండి, జర్నల్ యాప్‌ను తెరవండి లేదా { $doctor_cmd } రన్ చేసి తనిఖీ చేయండి), లేదా TCP పోర్ట్ ఎంచుకోవడానికి { $variable } సెట్ చేయండి. కోడింగ్ ఏజెంట్‌ను కనెక్ట్ చేయడానికి { $mcp_cmd } రన్ చేయండి.

journal.cli.client.error.timeout = జర్నల్ సమయానికి సమాధానం ఇవ్వలేదు.

journal.cli.client.error.unreachable = మీ జర్నల్‌తో { $http } ద్వారా కనెక్ట్ కాలేదు.

journal.cli.client.error.unreachable.v2 = మీ జర్నల్‌తో { $http } ద్వారా కనెక్ట్ కాలేదు. మీ జర్నల్ నడుస్తోందని నిర్ధారించుకోండి ({ $up_cmd } రన్ చేయండి, జర్నల్ యాప్‌ను తెరవండి లేదా { $doctor_cmd } రన్ చేసి తనిఖీ చేయండి). కోడింగ్ ఏజెంట్‌ను కనెక్ట్ చేయడానికి { $mcp_cmd } రన్ చేయండి.

journal.cli.client.error.unreadable = జర్నల్ చదవలేని లోపం ఇచ్చింది.

journal.cli.client.error.not.set.up = మీ జర్నల్ సెటప్ ఇంకా కాలేదు. సెటప్ పూర్తి చేసి మళ్ళీ ప్రయత్నించండి.

journal.cli.client.port.invalid = { $variable } 1 నుండి 65535 వరకు పూర్ణాంకం అయి ఉండాలి.

journal.cli.backup.destination.backend.prefix = రిపోజిటరీ { $backend }: తో మొదలవ్వాలి (ఉదాహరణకు { $example }).

journal.cli.backup.destination.hosted = { $company } మీ బ్యాకప్ నిల్వను నడుపుతుంది, అందుకే ఇక్కడ మార్చడానికి గమ్యం లేదు. సేవల పోర్టల్‌లో దాన్ని నిర్వహించండి.

journal.cli.backup.destination.refused.auth.failed = గమ్యం క్రెడెన్షియల్స్‌ను తిరస్కరించింది. ఏదీ సేవ్ కాలేదు.

journal.cli.backup.destination.refused.bucket.not.found = ఈ క్రెడెన్షియల్స్ ఆ పేరుతో ఉన్న bucket‌ను తెరవలేవు. రిపోజిటరీలో bucket పేరు సరిచూడండి. ఏదీ సేవ్ కాలేదు.

journal.cli.backup.destination.refused.locked = అక్కడి బ్యాకప్ బిజీగా ఉంది. కొద్ది సేపట్లో మళ్ళీ ప్రయత్నించండి. ఏదీ సేవ్ కాలేదు.

journal.cli.backup.destination.refused.other = గమ్యం తెరవలేకపోయింది. రిపోజిటరీని, క్రెడెన్షియల్స్‌ను సరిచూడండి, ఆపై మళ్ళీ ప్రయత్నించండి. ఏదీ సేవ్ కాలేదు.

journal.cli.backup.destination.refused.repo.missing = ఈ క్రెడెన్షియల్స్‌తో అక్కడ బ్యాకప్ కనుగొనబడలేదు. ఏదీ సేవ్ కాలేదు.

journal.cli.backup.destination.refused.repository.key.refused = అక్కడ ఇప్పటికే ఒక బ్యాకప్ ఉంది. మీ రికవరీ కీతో దాన్ని తెరవడం సాధ్యం కాదు. వేరే గమ్యం ఎంచుకోండి. ఏదీ సేవ్ కాలేదు.

journal.cli.backup.destination.refused.timeout = గమ్యం సమయానికి స్పందించలేదు. రిపోజిటరీని, క్రెడెన్షియల్స్‌ను సరిచూడండి, ఆపై మళ్ళీ ప్రయత్నించండి. ఏదీ సేవ్ కాలేదు.

journal.cli.backup.destination.setup.failed = అక్కడ బ్యాకప్ సెటప్ చేయలేకపోయింది ({ $reason }). ఏదీ సేవ్ కాలేదు.

journal.cli.backup.destination.switch.confirm = మార్చాలంటే { $confirm_new_repository_flag } వాడి మళ్ళీ రన్ చేయండి.

journal.cli.backup.destination.switch.lead = అది వేరే రిపోజిటరీ. మీ ప్రస్తుత బ్యాకప్ ఏ మార్పూ లేకుండా అక్కడే ఉంటుంది, మీ జర్నల్ దానికి బ్యాకప్ చేయదు, దాని నుండి రీస్టోర్ చేయదు.

journal.cli.backup.enable.complete = బ్యాకప్ ఎనేబుల్ అయింది.

journal.cli.backup.enable.complete.key = బ్యాకప్ ఎనేబుల్ అయింది. మీ రికవరీ కీ:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = మీ రికవరీ కీ (రాసి పెట్టుకోండి: రీస్టోర్ చేయడానికి ఇదే ఏకైక మార్గం):{ $line_break }{ $key_grid }{ $line_break }నిర్ధారించడానికి కీని కమాండ్‌కు పైప్ చేయండి: { $command_enable }

journal.cli.backup.enable.destination.required = ముందు గమ్యం సెట్ చేయండి: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = రికవరీ కీ సరిపోలేదు.

journal.cli.backup.enable.repository.missing = రిపోజిటరీ కనుగొనబడలేదు; దాన్ని ముందే ఇనిషియలైజ్ చేయండి లేదా కాన్ఫిగ్‌లో { $recovery_setting } సెట్ చేయండి.

journal.cli.backup.error = లోపం: { $message }

journal.cli.backup.help.destination = usage: { $syntax }

journal.cli.backup.help.offload = usage: { $syntax }

journal.cli.backup.help.recovery.key = usage: { $syntax }

journal.cli.backup.help.root = usage: { $syntax }

journal.cli.backup.hosted.field = { $name } లేదు.

journal.cli.backup.init.code = రిపోజిటరీ ఇనిషియలైజేషన్ విఫలమైంది ({ $code_field }{ $returncode }).

journal.cli.backup.init.failed = రిపోజిటరీ ఇనిషియలైజేషన్ విఫలమైంది.

journal.cli.backup.init.retained = రిపోజిటరీ ఇనిషియలైజేషన్ విఫలమైంది. సేవ్ చేసిన ఆపరేషన్ స్థితిని సమీక్షించండి.

journal.cli.backup.input.io = { $stdin_stream } I/O లోపం.

journal.cli.backup.input.json = { $stdin_stream }లో చెల్లని { $json_format }: { $error }

journal.cli.backup.input.limit = { $stdin_stream } అభ్యర్థన { $json_format } ఇన్‌పుట్ పరిమితిని మించింది.

journal.cli.backup.input.object = { $stdin_stream }లో { $json_format } ఆబ్జెక్ట్ ఉండాలి.

journal.cli.backup.offload.preview.held = బయటికి తరలించే ప్రివ్యూ (చదవడానికి మాత్రమే) అందుబాటులో లేదు. తరలించే పని ఏదీ మొదలు కాలేదు.

journal.cli.backup.offload.restore.day.invalid = చెల్లని రోజు.

journal.cli.backup.offload.restore.day.or.all = ఒక రోజు లేదా { $all_flag } వాడండి, రెండూ కాదు.

journal.cli.backup.offload.restore.day.required = ఒక రోజు లేదా { $all_flag } ఇవ్వండి.

journal.cli.backup.offload.restore.heading = బ్యాకప్‌కు బయటికి తరలించిన ఫైల్‌ల రీస్టోర్:

journal.cli.backup.offload.restore.reason.archive.unbound = కొన్ని ఫైల్‌లు ఏ బ్యాకప్‌లో ఉన్నాయో మీ జర్నల్ గుర్తించలేకపోతోంది, అందుకే అవి రీస్టోర్ కాలేదు

journal.cli.backup.offload.restore.reason.backup.not.ready = మీ బ్యాకప్ సెటప్ కాలేదు, అందుకే బయటికి తరలించిన ఫైల్‌లను తిరిగి తీసుకురాలేం

journal.cli.backup.offload.restore.reason.destination.admission.failed = మీ జర్నల్ మీ బ్యాకప్‌ను తెరవలేకపోయింది

journal.cli.backup.offload.restore.reason.failed = రీస్టోర్ పూర్తి కాకముందే ఆగిపోయింది

journal.cli.backup.offload.restore.reason.insufficient.free.space = ఫైల్‌లను తిరిగి తీసుకురావడానికి ఈ కంప్యూటర్‌లో చాలినంత ఖాళీ చోటు లేదు

journal.cli.backup.offload.restore.reason.ledger.degraded = మీ బ్యాకప్‌లో ఏముందో చెప్పే నమోదులో కొంత చదవలేకపోయింది, కాబట్టి ఏం రీస్టోర్ చేయాలో మీ జర్నల్ గుర్తించలేకపోతోంది

journal.cli.backup.offload.restore.reason.legacy.read.failed = మీ జర్నల్ యొక్క మునుపటి వెర్షన్ బయటికి తరలించిన మీడియా బ్యాకప్ కాపీని చదవలేకపోయింది, అందుకే అది రీస్టోర్ కాలేదు

journal.cli.backup.offload.restore.reason.legacy.review.held = మీ జర్నల్ యొక్క మునుపటి వెర్షన్ బయటికి తరలించిన మీడియాను మీ బ్యాకప్‌తో పోల్చి తనిఖీ చేయలేకపోయింది, అందుకే అది రీస్టోర్ కాలేదు

journal.cli.backup.offload.restore.reason.legacy.verification.failed = మీ జర్నల్ యొక్క మునుపటి వెర్షన్ బయటికి తరలించిన మీడియా బ్యాకప్ కాపీ దాని నమోదుతో సరిపోలేదు, అందుకే అది రీస్టోర్ కాలేదు

journal.cli.backup.offload.restore.reason.locked = మీ జర్నల్ లేదా మీ బ్యాకప్ బిజీగా ఉంది, అందుకే రీస్టోర్ ఆగిపోయింది. కొన్ని నిమిషాల్లో మళ్ళీ ప్రయత్నించండి, మళ్ళీ అలాగే జరిగితే సహాయం పొందండి

journal.cli.backup.offload.restore.reason.missing.file.after.restore = రీస్టోర్‌తో తిరిగి రావలసిన ఫైల్ లేదు

journal.cli.backup.offload.restore.reason.nothing.to.restore = రీస్టోర్ చేయడానికి బయటికి తరలించినది ఏమీ లేదు

journal.cli.backup.offload.restore.reason.rclone.unavailable = { $rclone_program } ప్రోగ్రామ్ అందుబాటులో లేదు

journal.cli.backup.offload.restore.reason.repo.missing = గమ్యంలో మీ జర్నల్ మీ బ్యాకప్‌ను కనుగొనలేకపోయింది

journal.cli.backup.offload.restore.reason.restic.unavailable = { $restic_program } బ్యాకప్ ప్రోగ్రామ్ అందుబాటులో లేదు

journal.cli.backup.offload.restore.reason.restore.conflict = ఈ ఫైల్‌లలో కనీసం ఒకటి ఉండాల్సిన చోట ఇప్పటికే వేరే ఫైల్ ఉంది, అందుకే అక్కడున్న ఫైల్‌ను అలాగే ఉంచి, బ్యాకప్ కాపీని రీస్టోర్ చేయలేదు

journal.cli.backup.offload.restore.reason.restore.held = మీ జర్నల్ రీస్టోర్‌ను కొనసాగించలేకపోయింది

journal.cli.backup.offload.restore.reason.restore.not.published = ఈసారి కనీసం ఒక ఫైల్‌ను మీ జర్నల్‌లో తిరిగి పెట్టడం సాధ్యం కాలేదు. దాని స్థానంలో ఏదీ పెట్టలేదు. తర్వాత మళ్ళీ ప్రయత్నించండి

journal.cli.backup.offload.restore.reason.segment.identity = మీ జర్నల్ కొన్ని ఫైల్‌లను తన రికార్డింగ్‌లలో ఏదానితోనూ సరిపోల్చలేకపోయింది, అందుకే అవి రీస్టోర్ కాలేదు

journal.cli.backup.offload.restore.reason.segment.missing = కొన్ని ఫైల్‌లు ఏ రికార్డింగ్‌కు చెందినవో ఆ రికార్డింగ్ ఇక మీ జర్నల్‌లో లేదు, అందుకే అవి రీస్టోర్ కాలేదు

journal.cli.backup.offload.restore.reason.stream.marker.failed = ఫైల్‌లు రీస్టోర్ అయ్యాయి, కానీ ఆ తర్వాత జర్నల్ నమోదులను అప్‌డేట్ చేయడం విఫలమైంది

journal.cli.backup.offload.restore.reason.timeout = మీ బ్యాకప్ స్పందించడానికి ఎక్కువ సమయం తీసుకుంది, అందుకే రీస్టోర్ ఆగిపోయింది

journal.cli.backup.offload.restore.reason.unknown.code = కారణం లేకుండా ఆగింది ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = రీస్టోర్ అయిన ఫైల్ ఉండవలసినదానితో సరిపోలేదు, అందుకే అది దెబ్బతిని ఉండవచ్చు

journal.cli.backup.offload.restore.unfinished = రీస్టోర్ సరిగా పూర్తి కాలేదు. తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.cli.backup.offload.status.heading = బ్యాకప్ బయటికి తరలించడం:

journal.cli.backup.offload.status.invalid = బయటికి తరలించే స్థితి చెల్లదు.

journal.cli.backup.offload.use.installed = ఇన్‌స్టాల్ అయిన { $program } కమాండ్‌తో `{ $command_offload_run }` రన్ చేయండి.

journal.cli.backup.output.json = { $json_format } అవుట్‌పుట్‌ను రూపొందించడం సాధ్యం కాలేదు.

journal.cli.backup.pause.already = బ్యాకప్ ఇప్పటికే పాజ్ అయి ఉంది.

journal.cli.backup.pause.complete = బ్యాకప్ పాజ్ అయింది. దాన్ని మళ్ళీ ప్రారంభించడానికి `{ $command_resume }` రన్ చేయండి.

journal.cli.backup.pause.off = బ్యాకప్ ఆఫ్‌లో ఉంది, అందుకే పాజ్ చేయడానికి ఏమీ లేదు.

journal.cli.backup.payload.backend = backend లేదు.

journal.cli.backup.payload.credential = క్రెడెన్షియల్ లేదు: { $key }.

journal.cli.backup.payload.credentials = క్రెడెన్షియల్స్ లేవు.

journal.cli.backup.payload.recovery.key = { $key_field } లేదు.

journal.cli.backup.payload.repository = రిపోజిటరీ లేదు.

journal.cli.backup.payload.unsupported = మద్దతు లేని backend.

journal.cli.backup.prune.complete = నిలుపుదల ప్రూన్ పూర్తయింది.

journal.cli.backup.prune.detail.failure.rclone.unavailable = ప్రూన్ విఫలమైంది: { $rclone_program } ప్రోగ్రామ్ అందుబాటులో లేదు. { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = ప్రూన్ విఫలమైంది: { $restic_program } బ్యాకప్ ప్రోగ్రామ్ అందుబాటులో లేదు. { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = ప్రూన్ విఫలమైంది: ఈ మార్పును రాయడానికి గమ్యం అనుమతి ఇవ్వలేదు.

journal.cli.backup.prune.failure.auth.failed = ప్రూన్ విఫలమైంది: బ్యాకప్ కీతో గమ్యం తెరవలేకపోయింది.

journal.cli.backup.prune.failure.binding.invalid = ప్రూన్ విఫలమైంది: ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌తో మీ జర్నల్ లింక్ నిరాకరించబడింది.

journal.cli.backup.prune.failure.binding.superseded = ప్రూన్ విఫలమైంది: మీ జర్నల్ మరో కాపీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను తన ఆధీనంలోకి తీసుకుంది.

journal.cli.backup.prune.failure.broker.error = ప్రూన్ విఫలమైంది: { $company } నడిపే బ్యాకప్ సేవ అభ్యర్థనను పూర్తి చేయలేకపోయింది.

journal.cli.backup.prune.failure.broker.unreachable = ప్రూన్ విఫలమైంది: { $company } నడిపే బ్యాకప్ సేవతో కనెక్ట్ కాలేదు.

journal.cli.backup.prune.failure.bucket.not.found = ప్రూన్ విఫలమైంది: మీ క్రెడెన్షియల్స్ రిపోజిటరీ పేర్కొన్న bucket‌ను తెరవలేవు.

journal.cli.backup.prune.failure.failed = ప్రూన్ విఫలమైంది: అది ఒక లోపంతో ఆగింది.

journal.cli.backup.prune.failure.journal.path.unresolved = ప్రూన్ విఫలమైంది: మీ జర్నల్‌ను కనుగొనలేకపోయింది.

journal.cli.backup.prune.failure.locked = ప్రూన్ విఫలమైంది: గమ్యంలోని బ్యాకప్ లాక్ అయి ఉంది, సాధారణంగా ఇంకా నడుస్తున్న రన్ వల్ల లేదా అంతరాయం కలిగిన రన్ వల్ల.

journal.cli.backup.prune.failure.rclone.unavailable = ప్రూన్ విఫలమైంది: { $rclone_program } ప్రోగ్రామ్ అందుబాటులో లేదు.

journal.cli.backup.prune.failure.repo.exists = ప్రూన్ విఫలమైంది: అక్కడ ఇప్పటికే బ్యాకప్ ఉంది.

journal.cli.backup.prune.failure.repo.missing = ప్రూన్ విఫలమైంది: మీ బ్యాకప్ గమ్యాన్ని కనుగొనలేకపోయింది.

journal.cli.backup.prune.failure.repository.unsupported = ప్రూన్ విఫలమైంది: మీ బ్యాకప్ సెట్టింగ్‌లలోని రిపోజిటరీ సంబంధిత backend‌కు సరిపోయే { $s3_backend } లేదా { $b2_backend }తో మొదలవడం లేదు.

journal.cli.backup.prune.failure.restic.unavailable = ప్రూన్ విఫలమైంది: { $restic_program } బ్యాకప్ ప్రోగ్రామ్ అందుబాటులో లేదు.

journal.cli.backup.prune.failure.timeout = ప్రూన్ విఫలమైంది: ఎక్కువ సేపు నడిచి ఆగింది.

journal.cli.backup.prune.failure.unknown.code = ప్రూన్ విఫలమైంది: కారణం లేకుండా ఆగింది ({ $code }).

journal.cli.backup.prune.failure.unreachable = ప్రూన్ విఫలమైంది: గమ్యంతో కనెక్ట్ కాలేదు.

journal.cli.backup.prune.skipped = ప్రూన్ చేయలేదు (ఎనేబుల్ చేయలేదు లేదా సెటప్ కాలేదు).

journal.cli.backup.recovery.key.missing = రికవరీ కీ సెట్ కాలేదు.

journal.cli.backup.restore.already.set.up = రీస్టోర్ ప్రారంభం కాలేదు: మీ జర్నల్ ఇప్పటికే సెటప్ అయింది. రీస్టోర్‌తో దాన్ని భర్తీ చేయడం సాధ్యం కాదు. బ్యాకప్ వాడాలంటే కొత్త జర్నల్ ప్రారంభించి, ప్రారంభ సెటప్‌లో రీస్టోర్ ఎంచుకోండి.

journal.cli.backup.restore.complete = రీస్టోర్ పూర్తయింది: { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }.

journal.cli.backup.restore.degraded.integrity.failed = రీస్టోర్ సమస్యతో ముగిసింది: { $counters }. బ్యాకప్ సమగ్రత తనిఖీలో విఫలమైంది. అది దెబ్బతిని ఉండవచ్చు. మీ జర్నల్‌ను ఆ బ్యాకప్ వాడేలా సెటప్ చేయలేదు ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.integrity.unverified = రీస్టోర్ సమస్యతో ముగిసింది: { $counters }; తర్వాతి తనిఖీ బ్యాకప్ చెక్కుచెదరకుండా ఉందని నిర్ధారించలేకపోయింది, కాబట్టి మీ జర్నల్‌ను ఆ బ్యాకప్‌కు సెట్ చేయలేదు ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.other = రీస్టోర్ సమస్యతో ముగిసింది: { $counters }. రీస్టోర్ పూర్తయింది, కానీ దాని ఆధారాలు బలహీనంగా ఉన్నాయి ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.restore.summary.missing = రీస్టోర్ సమస్యతో ముగిసింది: { $counters }. రీస్టోర్ సారాంశం లేదు లేదా దాని ఫార్మాట్ చెల్లదు ({ $reason_field }{ $code }).

journal.cli.backup.restore.failed.counters = రీస్టోర్ విఫలమైంది: { $counters }.

journal.cli.backup.restore.failure.body.rebuild.failed = రీస్టోర్ విఫలమైంది: రీస్టోర్ అయిన ఫైల్‌లతో మీ జర్నల్‌ను మళ్ళీ నిర్మించడం సాధ్యం కాలేదు; { $counters }.

journal.cli.backup.restore.failure.destination.admission.failed = రీస్టోర్ విఫలమైంది: బ్యాకప్ గమ్యంతో కనెక్ట్ కాలేదు; { $counters }.

journal.cli.backup.restore.failure.destination.invalid = రీస్టోర్ విఫలమైంది: బ్యాకప్ గమ్యం చెల్లదు; { $counters }.

journal.cli.backup.restore.failure.destination.publish.failed = రీస్టోర్ విఫలమైంది: రీస్టోర్ అయిన జర్నల్‌ను దాని గమ్యానికి సేవ్ చేయలేకపోయింది; { $counters }.

journal.cli.backup.restore.failure.full.scan.failed = రీస్టోర్ విఫలమైంది: రీస్టోర్ అయిన జర్నల్ మొత్తం స్కాన్ విఫలమైంది; { $counters }.

journal.cli.backup.restore.failure.insufficient.free.space = రీస్టోర్ విఫలమైంది: ఈ రీస్టోర్‌కు చాలినంత ఖాళీ చోటు లేదు, అందుకే ఏ మార్పూ లేదు; { $counters }.

journal.cli.backup.restore.failure.integrity.check.io.failed = రీస్టోర్ విఫలమైంది: రీస్టోర్ అయిన ఫైల్‌లను తనిఖీ చేయలేకపోయింది; { $counters }.

journal.cli.backup.restore.failure.integrity.failed = రీస్టోర్ విఫలమైంది: బ్యాకప్ సమగ్రత తనిఖీలో విఫలమైంది. అది దెబ్బతిని ఉండవచ్చు. మీ జర్నల్‌ను ఆ బ్యాకప్ వాడేలా సెటప్ చేయలేదు; { $counters }.

journal.cli.backup.restore.failure.integrity.unverified = రీస్టోర్ విఫలమైంది: తర్వాతి తనిఖీ బ్యాకప్ చెక్కుచెదరకుండా ఉందని నిర్ధారించలేకపోయింది, కాబట్టి మీ జర్నల్ ఇంకా వాడుకకు సిద్ధంగా లేదు; { $counters }. అదే రీస్టోర్‌ను మళ్ళీ నడపండి, లేదా బదులుగా కొత్త జర్నల్ స్టార్ట్ చేయండి.

journal.cli.backup.restore.failure.invalid.key = రీస్టోర్ విఫలమైంది: ఇచ్చిన రికవరీ కీ ఈ బ్యాకప్‌తో సరిపోలేదు; { $counters }.

journal.cli.backup.restore.failure.journal.already.set.up = రీస్టోర్ విఫలమైంది: మీ జర్నల్ ఇప్పటికే సెటప్ అయింది. రీస్టోర్‌తో దాన్ని భర్తీ చేయడం సాధ్యం కాదు. బ్యాకప్ వాడాలంటే కొత్త జర్నల్ ప్రారంభించి, ప్రారంభ సెటప్‌లో రీస్టోర్ ఎంచుకోండి; { $counters }.

journal.cli.backup.restore.failure.journal.snapshot.not.found = రీస్టోర్ విఫలమైంది: మీ జర్నల్ బ్యాకప్ కనుగొనబడలేదు; { $counters }.

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = రీస్టోర్ విఫలమైంది: రికవరీ నిర్ధారణను సేవ్ చేయలేకపోయింది; { $counters }.

journal.cli.backup.restore.failure.recovery.key.publish.failed = రీస్టోర్ విఫలమైంది: రికవరీ కీని సేవ్ చేయలేకపోయింది; { $counters }.

journal.cli.backup.restore.failure.restic.unavailable = రీస్టోర్ విఫలమైంది: { $restic_program } బ్యాకప్ ప్రోగ్రామ్ అందుబాటులో లేదు; { $counters }.

journal.cli.backup.restore.failure.restore.failed = రీస్టోర్ విఫలమైంది: రీస్టోర్ పూర్తి కాలేదు; { $counters }.

journal.cli.backup.restore.failure.restore.io.failed = రీస్టోర్ విఫలమైంది: రీస్టోర్‌లో ఫైల్‌లను రాయలేకపోయింది; { $counters }.

journal.cli.backup.restore.failure.restore.record.failed = రీస్టోర్ విఫలమైంది: రీస్టోర్ ఫలితాన్ని నమోదు చేయలేకపోయింది; { $counters }.

journal.cli.backup.restore.failure.restore.summary.missing = రీస్టోర్ విఫలమైంది: రీస్టోర్ ముగిసింది, కానీ దాని సారాంశం లేదు; { $counters }.

journal.cli.backup.restore.failure.snapshot.catalog.invalid = రీస్టోర్ విఫలమైంది: బ్యాకప్‌ల జాబితా చెల్లదు; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.failed = రీస్టోర్ విఫలమైంది: బ్యాకప్‌ల జాబితాను తీసుకురాలేకపోయింది; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.io.failed = రీస్టోర్ విఫలమైంది: బ్యాకప్‌ల జాబితాను చదవలేకపోయింది; { $counters }.

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = రీస్టోర్ విఫలమైంది: ఒకటి కంటే ఎక్కువ బ్యాకప్‌లు సరిపోయాయి, ఏదీ స్వయంచాలకంగా ఎంచుకోలేకపోయింది; { $counters }.

journal.cli.backup.restore.failure.unknown.code = రీస్టోర్ విఫలమైంది: కారణం లేకుండా ఆగింది ({ $code }); { $counters }.

journal.cli.backup.restore.recording.failure.body.rebuild.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: రీస్టోర్ అయిన ఫైల్‌లతో మీ జర్నల్‌ను మళ్ళీ నిర్మించడం సాధ్యం కాలేదు.

journal.cli.backup.restore.recording.failure.destination.admission.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: బ్యాకప్ గమ్యంతో కనెక్ట్ కాలేదు.

journal.cli.backup.restore.recording.failure.destination.invalid = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: బ్యాకప్ గమ్యం చెల్లదు.

journal.cli.backup.restore.recording.failure.destination.publish.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: రీస్టోర్ అయిన జర్నల్‌ను దాని గమ్యానికి సేవ్ చేయలేకపోయింది.

journal.cli.backup.restore.recording.failure.full.scan.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: రీస్టోర్ అయిన జర్నల్ మొత్తం స్కాన్ విఫలమైంది.

journal.cli.backup.restore.recording.failure.insufficient.free.space = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: ఈ రీస్టోర్‌కు చాలినంత ఖాళీ చోటు లేదు, అందుకే ఏ మార్పూ లేదు.

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: రీస్టోర్ అయిన ఫైల్‌లను తనిఖీ చేయలేకపోయింది.

journal.cli.backup.restore.recording.failure.integrity.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: బ్యాకప్ సమగ్రత తనిఖీలో విఫలమైంది. అది దెబ్బతిని ఉండవచ్చు. మీ జర్నల్‌ను ఆ బ్యాకప్ వాడేలా సెటప్ చేయలేదు.

journal.cli.backup.restore.recording.failure.integrity.unverified = ఫలితాన్ని నమోదు చేయడం కూడా విఫలమైంది: తర్వాతి తనిఖీ బ్యాకప్ చెక్కుచెదరకుండా ఉందని నిర్ధారించలేకపోయింది, కాబట్టి మీ జర్నల్ ఇంకా వాడుకకు సిద్ధంగా లేదు.

journal.cli.backup.restore.recording.failure.invalid.key = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: ఇచ్చిన రికవరీ కీ ఈ బ్యాకప్‌తో సరిపోలేదు.

journal.cli.backup.restore.recording.failure.journal.already.set.up = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: మీ జర్నల్ ఇప్పటికే సెటప్ అయింది. రీస్టోర్‌తో దాన్ని భర్తీ చేయడం సాధ్యం కాదు. బ్యాకప్ వాడాలంటే కొత్త జర్నల్ ప్రారంభించి, ప్రారంభ సెటప్‌లో రీస్టోర్ ఎంచుకోండి.

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: మీ జర్నల్ బ్యాకప్ కనుగొనబడలేదు.

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: రికవరీ నిర్ధారణను సేవ్ చేయలేకపోయింది.

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: రికవరీ కీని సేవ్ చేయలేకపోయింది.

journal.cli.backup.restore.recording.failure.restic.unavailable = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: { $restic_program } బ్యాకప్ ప్రోగ్రామ్ అందుబాటులో లేదు.

journal.cli.backup.restore.recording.failure.restore.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: రీస్టోర్ పూర్తి కాలేదు.

journal.cli.backup.restore.recording.failure.restore.io.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: రీస్టోర్‌లో ఫైల్‌లను రాయలేకపోయింది.

journal.cli.backup.restore.recording.failure.restore.record.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: రీస్టోర్ ఫలితాన్ని నమోదు చేయలేకపోయింది.

journal.cli.backup.restore.recording.failure.restore.summary.missing = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: రీస్టోర్ ముగిసింది కానీ దాని సారాంశం లేదు.

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: బ్యాకప్‌ల జాబితా చెల్లదు.

journal.cli.backup.restore.recording.failure.snapshot.list.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: బ్యాకప్‌ల జాబితాను తీసుకురాలేకపోయింది.

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: బ్యాకప్‌ల జాబితాను చదవలేకపోయింది.

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: ఒకటి కంటే ఎక్కువ బ్యాకప్‌లు సరిపోయాయి, ఏదీ స్వయంచాలకంగా ఎంచుకోలేకపోయింది.

journal.cli.backup.restore.recording.failure.unknown.code = ఫలితాన్ని నమోదు చేయడం కూడా సాధ్యం కాలేదు: కారణం లేకుండా ఆగింది ({ $code }).

journal.cli.backup.restore.unrecorded = రీస్టోర్ పూర్తయింది, కానీ ఫలితాన్ని నమోదు చేయడం సాధ్యం కాలేదు: { $counters } ({ $reason_field }{ $restore_record }).

journal.cli.backup.resume.complete = బ్యాకప్ కొనసాగింది. తర్వాతి బ్యాకప్ ఎప్పటి షెడ్యూల్‌లోనే నడుస్తుంది.

journal.cli.backup.resume.not.paused = బ్యాకప్ పాజ్ అయి లేదు.

journal.cli.backup.rotation.failed = రికవరీ కీ రొటేషన్ విఫలమైంది.

journal.cli.backup.rotation.failure.access = రొటేషన్ విఫలమైంది: ఈ మార్పును రాయడానికి గమ్యం అనుమతి ఇవ్వలేదు.

journal.cli.backup.rotation.failure.auth.failed = రొటేషన్ విఫలమైంది: బ్యాకప్ కీ గమ్యాన్ని తెరవలేకపోయింది.

journal.cli.backup.rotation.failure.binding.invalid = రొటేషన్ విఫలమైంది: ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌తో మీ జర్నల్ లింక్ నిరాకరించబడింది.

journal.cli.backup.rotation.failure.binding.superseded = రొటేషన్ విఫలమైంది: మీ జర్నల్ మరో కాపీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను తన ఆధీనంలోకి తీసుకుంది.

journal.cli.backup.rotation.failure.broker.error = రొటేషన్ విఫలమైంది: { $company } నడిపే బ్యాకప్ సేవ అభ్యర్థనను పూర్తి చేయలేకపోయింది.

journal.cli.backup.rotation.failure.broker.unreachable = రొటేషన్ విఫలమైంది: { $company } నడిపే బ్యాకప్ సేవతో కనెక్ట్ కాలేదు.

journal.cli.backup.rotation.failure.bucket.not.found = రొటేషన్ విఫలమైంది: మీ క్రెడెన్షియల్స్ రిపోజిటరీ పేర్కొన్న bucket‌ను తెరవలేవు.

journal.cli.backup.rotation.failure.failed = రొటేషన్ విఫలమైంది: అది ఒక లోపంతో ఆగింది.

journal.cli.backup.rotation.failure.journal.path.unresolved = రొటేషన్ విఫలమైంది: మీ జర్నల్‌ను కనుగొనలేకపోయింది.

journal.cli.backup.rotation.failure.locked = రొటేషన్ విఫలమైంది: గమ్యంలోని బ్యాకప్ లాక్ అయి ఉంది, సాధారణంగా ఇంకా నడుస్తున్న రన్ వల్ల లేదా అంతరాయం కలిగిన రన్ వల్ల.

journal.cli.backup.rotation.failure.rclone.unavailable = రొటేషన్ విఫలమైంది: { $rclone_program } ప్రోగ్రామ్ అందుబాటులో లేదు.

journal.cli.backup.rotation.failure.repo.exists = రొటేషన్ విఫలమైంది: అక్కడ ఇప్పటికే బ్యాకప్ ఉంది.

journal.cli.backup.rotation.failure.repo.missing = రొటేషన్ విఫలమైంది: మీ బ్యాకప్ గమ్యాన్ని కనుగొనలేకపోయింది.

journal.cli.backup.rotation.failure.repository.unsupported = రొటేషన్ విఫలమైంది: మీ బ్యాకప్ సెట్టింగ్‌లలోని రిపోజిటరీ సంబంధిత backend‌కు సరిపోయే { $s3_backend } లేదా { $b2_backend }తో మొదలవడం లేదు.

journal.cli.backup.rotation.failure.restic.unavailable = రొటేషన్ విఫలమైంది: { $restic_program } బ్యాకప్ ప్రోగ్రామ్ అందుబాటులో లేదు.

journal.cli.backup.rotation.failure.timeout = రొటేషన్ విఫలమైంది: ఎక్కువ సేపు నడిచి ఆగింది.

journal.cli.backup.rotation.failure.unknown.code = రొటేషన్ విఫలమైంది: కారణం లేకుండా ఆగింది ({ $code }).

journal.cli.backup.rotation.failure.unreachable = రొటేషన్ విఫలమైంది: గమ్యంతో కనెక్ట్ కాలేదు.

journal.cli.backup.rotation.key = కొత్త రికవరీ కీ (రాసి పెట్టుకోండి):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.skipped = రికవరీ కీ రొటేషన్ చేయలేదు (బ్యాకప్ సెటప్ కాలేదు).

journal.cli.backup.run.complete = బ్యాకప్ పూర్తయింది (స్నాప్‌షాట్ { $snapshot }).

journal.cli.backup.run.failure.access = బ్యాకప్ విఫలమైంది: ఈ మార్పును రాయడానికి గమ్యం అనుమతి ఇవ్వలేదు.

journal.cli.backup.run.failure.auth.failed = బ్యాకప్ విఫలమైంది: బ్యాకప్ కీతో గమ్యం తెరవలేకపోయింది.

journal.cli.backup.run.failure.binding.invalid = బ్యాకప్ విఫలమైంది: ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌తో మీ జర్నల్ లింక్ తిరస్కరణకు గురైంది.

journal.cli.backup.run.failure.binding.superseded = బ్యాకప్ విఫలమైంది: మీ జర్నల్ మరో కాపీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను చేపట్టింది.

journal.cli.backup.run.failure.broker.error = బ్యాకప్ విఫలమైంది: { $company } నడిపే బ్యాకప్ సేవ అభ్యర్థనను పూర్తి చేయలేకపోయింది.

journal.cli.backup.run.failure.broker.unreachable = బ్యాకప్ విఫలమైంది: { $company } నడిపే బ్యాకప్ సేవతో కనెక్ట్ కాలేదు.

journal.cli.backup.run.failure.bucket.not.found = బ్యాకప్ విఫలమైంది: మీ క్రెడెన్షియల్స్ రిపోజిటరీ పేర్కొన్న bucket‌ను తెరవలేవు.

journal.cli.backup.run.failure.failed = బ్యాకప్ విఫలమైంది: అది ఒక లోపంతో ఆగింది.


journal.cli.backup.run.failure.journal.path.unresolved = బ్యాకప్ విఫలమైంది: మీ జర్నల్‌ను కనుగొనలేకపోయింది.

journal.cli.backup.run.failure.locked = బ్యాకప్ విఫలమైంది: గమ్యంలోని బ్యాకప్ లాక్ అయి ఉంది, సాధారణంగా ఇంకా నడుస్తున్న రన్ వల్ల లేదా అంతరాయం కలిగిన రన్ వల్ల.

journal.cli.backup.run.failure.rclone.unavailable = బ్యాకప్ విఫలమైంది: { $rclone_program } ప్రోగ్రామ్ అందుబాటులో లేదు.

journal.cli.backup.run.failure.repo.exists = బ్యాకప్ విఫలమైంది: అక్కడ ఇప్పటికే బ్యాకప్ ఉంది.

journal.cli.backup.run.failure.repo.missing = బ్యాకప్ విఫలమైంది: మీ బ్యాకప్ గమ్యం కనబడలేదు.

journal.cli.backup.run.failure.repository.unsupported = బ్యాకప్ విఫలమైంది: మీ బ్యాకప్ సెట్టింగ్‌లలోని రిపోజిటరీ సంబంధిత backend‌కు సరిపోయే { $s3_backend } లేదా { $b2_backend }తో మొదలవడం లేదు.

journal.cli.backup.run.failure.restic.unavailable = బ్యాకప్ విఫలమైంది: { $restic_program } బ్యాకప్ ప్రోగ్రామ్ అందుబాటులో లేదు.

journal.cli.backup.run.failure.timeout = బ్యాకప్ విఫలమైంది: ఎక్కువ సేపు నడిచి ఆగింది.

journal.cli.backup.run.failure.unknown.code = బ్యాకప్ విఫలమైంది: కారణం లేకుండా ఆగింది ({ $code }).

journal.cli.backup.run.failure.unreachable = బ్యాకప్ విఫలమైంది: గమ్యంతో కనెక్ట్ కాలేదు.

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
    [one] బ్యాకప్ పాక్షికం (స్నాప్‌షాట్ { $snapshot }). 1 ఫైల్‌ను చదవడం సాధ్యం కాలేదు. అందుకే అది బ్యాకప్‌లో లేదు. సమస్యను బాగుచేసిన తర్వాత `{ $command }` మళ్ళీ రన్ చేయండి.
   *[other] బ్యాకప్ పాక్షికం (స్నాప్‌షాట్ { $snapshot }). { $count } ఫైల్‌లను చదవడం సాధ్యం కాలేదు. అందుకే అవి బ్యాకప్‌లో లేవు. సమస్యను బాగుచేసిన తర్వాత `{ $command }` మళ్ళీ రన్ చేయండి.
}

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
    [one] బ్యాకప్ పాక్షికం (స్నాప్‌షాట్ { $snapshot }). 1 ఫైల్‌ను చదవడం సాధ్యం కాలేదు. అందుకే అది బ్యాకప్‌లో లేదు. మొదటిది: { $reason }. సమస్యను బాగుచేసిన తర్వాత `{ $command }` మళ్ళీ రన్ చేయండి.
   *[other] బ్యాకప్ పాక్షికం (స్నాప్‌షాట్ { $snapshot }). { $count } ఫైల్‌లను చదవడం సాధ్యం కాలేదు. అందుకే అవి బ్యాకప్‌లో లేవు. మొదటిది: { $reason }. సమస్యను బాగుచేసిన తర్వాత `{ $command }` మళ్ళీ రన్ చేయండి.
}

journal.cli.backup.run.partial.snapshot.unmeasured = బ్యాకప్ పాక్షికం (స్నాప్‌షాట్ { $snapshot }). కొన్ని ఫైల్‌లను చదవడం సాధ్యం కాలేదు. అందుకే అవి బ్యాకప్‌లో లేవు. సమస్యను బాగుచేసిన తర్వాత `{ $command_run }` మళ్ళీ రన్ చేయండి.

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
    [one] బ్యాకప్ పాక్షికం. 1 ఫైల్‌ను చదవడం సాధ్యం కాలేదు. అందుకే అది బ్యాకప్‌లో లేదు. స్నాప్‌షాట్‌ను నిర్ధారించడం కూడా సాధ్యం కాలేదు. సమస్యను బాగుచేసిన తర్వాత `{ $command }` మళ్ళీ రన్ చేయండి.
   *[other] బ్యాకప్ పాక్షికం. { $count } ఫైల్‌లను చదవడం సాధ్యం కాలేదు. అందుకే అవి బ్యాకప్‌లో లేవు. స్నాప్‌షాట్‌ను నిర్ధారించడం కూడా సాధ్యం కాలేదు. సమస్యను బాగుచేసిన తర్వాత `{ $command }` మళ్ళీ రన్ చేయండి.
}

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
    [one] బ్యాకప్ పాక్షికం. 1 ఫైల్‌ను చదవడం సాధ్యం కాలేదు. అందుకే అది బ్యాకప్‌లో లేదు. స్నాప్‌షాట్‌ను నిర్ధారించడం కూడా సాధ్యం కాలేదు. మొదటిది: { $reason }. సమస్యను బాగుచేసిన తర్వాత `{ $command }` మళ్ళీ రన్ చేయండి.
   *[other] బ్యాకప్ పాక్షికం. { $count } ఫైల్‌లను చదవడం సాధ్యం కాలేదు. అందుకే అవి బ్యాకప్‌లో లేవు. స్నాప్‌షాట్‌ను నిర్ధారించడం కూడా సాధ్యం కాలేదు. మొదటిది: { $reason }. సమస్యను బాగుచేసిన తర్వాత `{ $command }` మళ్ళీ రన్ చేయండి.
}

journal.cli.backup.run.partial.unconfirmed.unmeasured = బ్యాకప్ పాక్షికం. కొన్ని ఫైల్‌లను చదవడం సాధ్యం కాలేదు. అందుకే అవి బ్యాకప్‌లో లేవు. స్నాప్‌షాట్‌ను నిర్ధారించడం కూడా సాధ్యం కాలేదు. సమస్యను బాగుచేసిన తర్వాత `{ $command_run }` మళ్ళీ రన్ చేయండి.

journal.cli.backup.run.skipped = బ్యాకప్ చేయలేదు (ఎనేబుల్ చేయలేదు లేదా సెటప్ కాలేదు).

journal.cli.backup.teardown.backup.only.held = మీ మీడియాలో కొన్నింటికి ఏకైక కాపీ మీ బ్యాకప్‌లోనే ఉంది, అందుకే బ్యాకప్ మార్పులు ఏవీ చేయలేదు. ముందు బ్యాకప్ పేజీ నుండి అన్నీ రీస్టోర్ చేసి, ఆపై మళ్ళీ ప్రయత్నించండి.

journal.cli.backup.teardown.confirm = { $yes_flag } లేకుండా బ్యాకప్‌ను ఆఫ్ చేసి తొలగించడం సాధ్యం కాదు. ఈ చర్య అన్ని స్నాప్‌షాట్‌లను తీసివేస్తుంది.

journal.cli.backup.teardown.prelaunch.held = మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించడం ఇక్కడ అందుబాటులో లేదు. బ్యాకప్ మార్పులు ఏవీ చేయలేదు.

journal.cli.backup.usage.destination = { $command }: లోపం: గుర్తించని ఆర్గ్యుమెంట్‌లు: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: లోపం: ఈ కింది ఆర్గ్యుమెంట్‌లు అవసరం: { $required }

journal.cli.backup.usage.missing.offload = { $command }: లోపం: ఈ కింది ఆర్గ్యుమెంట్‌లు అవసరం: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: లోపం: ఈ కింది ఆర్గ్యుమెంట్‌లు అవసరం: { $required }

journal.cli.backup.usage.missing.root = { $command }: లోపం: ఈ కింది ఆర్గ్యుమెంట్‌లు అవసరం: { $required }

journal.cli.backup.usage.offload = { $command }: లోపం: గుర్తించని ఆర్గ్యుమెంట్‌లు: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: లోపం: గుర్తించని ఆర్గ్యుమెంట్‌లు: { $arguments }

journal.cli.backup.usage.root = { $command }: లోపం: గుర్తించని ఆర్గ్యుమెంట్‌లు: { $arguments }

journal.cli.backup.config.canonical.recovery.characters = క్యానానికల్ రికవరీ కీలో చెల్లని { $Crockford } అక్షరాలు ఉన్నాయి

journal.cli.backup.config.canonical.recovery.length = క్యానానికల్ రికవరీ కీ ఖచ్చితంగా 64 అక్షరాలు ఉండాలి

journal.cli.backup.config.entropy = బ్యాకప్ కీని రూపొందించడం సాధ్యం కాలేదు.

journal.cli.backup.config.hosted.delete = మీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌కు సంబంధించి సేవ్ అయిన వివరాలను తొలగించలేకపోయింది.

journal.cli.backup.config.hosted.read = మీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌కు సంబంధించి సేవ్ అయిన వివరాలను చదవలేకపోయింది.

journal.cli.backup.config.hosted.write = మీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ వివరాలను సేవ్ చేయలేకపోయింది.

journal.cli.backup.config.invalid.destination.shape = బ్యాకప్ గమ్యం { $JSON } ఆబ్జెక్ట్ అయి ఉండాలి

journal.cli.backup.config.invalid.mode = బ్యాకప్ మోడ్ { $byo } లేదా { $operated } అయి ఉండాలి

journal.cli.backup.config.invalid.offload.bytes = బ్యాకప్ బయటికి తరలించే బైట్ విలువలు ధనాత్మక పూర్ణాంకాలు లేదా null అయి ఉండాలి

journal.cli.backup.config.invalid.offload.enabled = బ్యాకప్ బయటికి తరలించే సెట్టింగ్‌లో enabled విలువ బూలియన్ అయి ఉండాలి

journal.cli.backup.config.invalid.offload.shape = బ్యాకప్ బయటికి తరలించడంలో { $enabled }, { $budget_bytes }, { $floor_bytes } ఉండాలి

journal.cli.backup.config.invalid.offload.status = బ్యాకప్ బయటికి తరలించే స్థితి { $ok_value }, { $skipped_value }, { $stalled_value } లేదా { $error_value } అయి ఉండాలి

journal.cli.backup.config.invalid.restore.counters = బ్యాకప్ రీస్టోర్ కౌంటర్‌లు ఋణాత్మకం కాని పూర్ణాంకాలు అయి ఉండాలి

journal.cli.backup.config.invalid.restore.scope = బ్యాకప్ రీస్టోర్ స్కోప్ { $day_value }, { $all_value }, లేదా { $journal_value } అయి ఉండాలి

journal.cli.backup.config.invalid.restore.status = బ్యాకప్ రీస్టోర్ స్థితి { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value }, లేదా { $error_value } అయి ఉండాలి

journal.cli.backup.config.invalid.retention.shape = బ్యాకప్ నిలుపుదలలో { $hourly }, { $daily }, { $weekly }, { $monthly } ఉండాలి

journal.cli.backup.config.invalid.retention.value = బ్యాకప్ నిలుపుదల విలువలు ఋణాత్మకం కాని పూర్ణాంకాలు అయి ఉండాలి

journal.cli.backup.config.invalid.verification.status = బ్యాకప్ ధృవీకరణ స్థితి { $ok_value }, { $skipped_value }, లేదా { $error_value } అయి ఉండాలి

journal.cli.backup.config.lock.timeout = { $path } కోసం { $seconds } సె లోపు లాక్ తీసుకోలేకపోయింది

journal.cli.backup.config.missing.credential = బ్యాకప్ క్రెడెన్షియల్ లేదు: { $key }

journal.cli.backup.config.recovery.parse = క్లీనప్ తర్వాత రికవరీ కీలో ఖచ్చితంగా 64 { $Crockford } అక్షరాలు ఉండాలి

journal.cli.backup.config.stored.keys = ఉన్నప్పుడు బ్యాకప్ కీలు స్ట్రింగ్‌లు అయి ఉండాలి

journal.cli.backup.config.teardown.recovery.corrupt = మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించే ప్రక్రియ నమోదు పాడైంది లేదా చెల్లదు.

journal.cli.backup.config.teardown.recovery.delete = మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించే ప్రక్రియ నమోదును తొలగించలేకపోయింది.

journal.cli.backup.config.teardown.recovery.read = మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించే ప్రక్రియ నమోదును చదవలేకపోయింది.

journal.cli.backup.config.teardown.recovery.write = మీ బ్యాకప్‌ను ఆఫ్ చేసి తొలగించే ప్రక్రియ నమోదును సేవ్ చేయలేకపోయింది.

journal.cli.backup.config.unsupported.backend = మద్దతు లేని బ్యాకప్ backend

journal.cli.backup.offload.status.overflow = మీడియా స్థితి మొత్తం ఓవర్‌ఫ్లో

journal.cli.backup.offload.media.byte.overflow = మీడియా బైట్ మొత్తం ఓవర్‌ఫ్లో

journal.cli.backup.offload.media.file.overflow = మీడియా ఫైల్ మొత్తం ఓవర్‌ఫ్లో

journal.cli.importer.facebook.added = చేర్చిన అంశాలు: { $value }

journal.cli.importer.facebook.album = Facebookకు జోడించిన చిత్రాలు

journal.cli.importer.facebook.albumpicturesadded = మీ ఆల్బమ్‌లలో మాత్రమే ఉన్న చిత్రాల్లో మీ జర్నల్‌లో చేర్చినవి (ప్రతి చిత్రం దాన్ని Facebookకు జోడించిన తేదీతో కనిపిస్తుంది): { $value }

journal.cli.importer.facebook.albumpicturesleft = మీ ఆల్బమ్‌ల నుంచి వదిలేసిన చిత్రాలు (వీటిలో ఏవి మీ పోస్ట్‌లలో కూడా ఉన్నాయో మీ జర్నల్ తేల్చలేకపోయింది): { $value }

journal.cli.importer.facebook.already = ఇంతకు ముందే తీసుకువచ్చినవి: { $value }

journal.cli.importer.facebook.archived = ఆర్కైవ్ చేసిన Facebook పోస్ట్

journal.cli.importer.facebook.chatpicturesadded = మీ చాట్‌లతో చేర్చిన చిత్రాలు: { $value }

journal.cli.importer.facebook.chatpicturesheld = వాటిని లేదా వాటి సందేశాలను ముందే తీసుకువచ్చినందున చేర్చని చాట్ చిత్రాలు: { $value }

journal.cli.importer.facebook.chatpicturesleft = ఏ చాట్‌కు లేదా సందేశానికి చెందినవో మీ జర్నల్ ఖచ్చితంగా చెప్పలేనందున వదిలేసిన చాట్ చిత్రాలు: { $value }

journal.cli.importer.facebook.chatpicturesover = ఒక చాట్‌లో ఏ ఐదు నిమిషాల వ్యవధిలోనైనా 20 చిత్రాలు మాత్రమే రాగలవు కాబట్టి మినహాయించిన చిత్రాలు: { $value }

journal.cli.importer.facebook.chats = తీసుకురాని Messenger చాట్‌లు: { $value }

journal.cli.importer.facebook.comment = Facebook వ్యాఖ్య

journal.cli.importer.facebook.dated = మీరు ఇచ్చిన తేదీ: { $value }

journal.cli.importer.facebook.description = Facebook ఎగుమతి నుండి మీ పోస్ట్‌లు, వ్యాఖ్యలు, ఈవెంట్‌లు, Messenger చాట్‌లను తీసుకురండి

journal.cli.importer.facebook.edited = మొదటిసారి తీసుకువచ్చిన తర్వాత సవరించినవి, ఉన్నవి ఉన్నట్లే ఉంచాం: { $value }

journal.cli.importer.facebook.event = Facebook ఈవెంట్

journal.cli.importer.facebook.friend = కొత్త Facebook స్నేహితులు

journal.cli.importer.facebook.going = మీరు వెళ్తున్నట్లు చెప్పారు

journal.cli.importer.facebook.group = గ్రూప్: { $value }

journal.cli.importer.facebook.groupcomment = Facebook గ్రూప్ వ్యాఖ్య

journal.cli.importer.facebook.groupjoin = Facebook గ్రూప్‌లో చేరారు

journal.cli.importer.facebook.grouppost = Facebook గ్రూప్ పోస్ట్

journal.cli.importer.facebook.held = ఇది మీరు ఇంతకు ముందే తీసుకువచ్చిన చాటా, లేక ఈ ఎగుమతిలోని మరో చాటా? { $value }

journal.cli.importer.facebook.heldchoose = సమాధానం ఇవ్వలేదు, దీన్ని చేర్చవద్దు

journal.cli.importer.facebook.heldlater = మిమ్మల్ని అడగాల్సిన మరిన్ని చాట్‌లు, ప్రస్తుతానికి చేర్చలేదు: { $value }. సమాధానం ఇవ్వడానికి ఈ ఎగుమతిని మళ్ళీ దిగుమతి చేయండి.

journal.cli.importer.facebook.heldseparate = కాదు, వేరే చాట్

journal.cli.importer.facebook.heldthat = అవును, అదే చాట్: { $value }

journal.cli.importer.facebook.heldwaiting = మీరు సమాధానం ఇచ్చే వరకు చేర్చని చాట్‌లు: { $value }

journal.cli.importer.facebook.hosted = ఈ ఈవెంట్‌ను మీరు నిర్వహించారు

journal.cli.importer.facebook.html = ఈ ఎగుమతి HTML ఫార్మాట్‌లో ఉంది. మీ సమాచారాన్ని మళ్ళీ ఎగుమతి చేసి, ఫార్మాట్‌గా JSON ఎంచుకోండి.

journal.cli.importer.facebook.inalbum = ఆల్బమ్: { $value }

journal.cli.importer.facebook.media = తీసుకురాని చిత్రాలు, వీడియోలు, ఆడియో ఫైల్‌లు: { $value }

journal.cli.importer.facebook.mediaonly = ఈ ZIP లో చిత్రాలు, వీడియోలు మాత్రమే ఉన్నాయి. దిగుమతుల వ్యూలో, మీ పోస్ట్‌లు లేదా చాట్‌లు ఉన్న ZIP తో ప్రారంభించండి. దిగుమతిని ప్రారంభించే ముందు దానికి ఈ ZIP ను జోడించండి.

journal.cli.importer.facebook.messages = చేర్చాల్సిన సందేశాలు: { $value }

journal.cli.importer.facebook.messagesadded = చేర్చిన సందేశాలు: { $value }

journal.cli.importer.facebook.messagesalready = ఇంతకు ముందే తీసుకువచ్చిన సందేశాలు: { $value }

journal.cli.importer.facebook.messagesedited = మొదటిసారి తీసుకువచ్చిన తర్వాత సవరించిన సందేశాలు, ఉన్నవి ఉన్నట్లే ఉంచాం: { $value }

journal.cli.importer.facebook.messagesundated = వాడగల తేదీ లేనందున చేర్చని సందేశాలు: { $value }

journal.cli.importer.facebook.newchats = చేర్చాల్సిన సందేశాలు ఉన్న Messenger చాట్‌లు: { $value }

journal.cli.importer.facebook.nothing = ఈ ఎగుమతి నుండి తీసుకురావడానికి పోస్ట్‌లు, వ్యాఖ్యలు, ఈవెంట్‌లు లేదా చాట్‌లు ఏవీ లేవు.

journal.cli.importer.facebook.notyours = మీరు ఎప్పుడూ రాయని, చేర్చని చాట్‌లు: { $value }

journal.cli.importer.facebook.otherpage = మరో పేజీ లేదా ప్రొఫైల్‌లో Facebook పోస్ట్

journal.cli.importer.facebook.otherpeople = మీ టైమ్‌లైన్‌లో ఇతరులు రాసిన, చేర్చని పోస్ట్‌లు: { $value }

journal.cli.importer.facebook.partial = చదవలేకపోయిన ఫైల్‌లు లేకుండా కొనసాగించండి

journal.cli.importer.facebook.picturechoice = మీ పోస్ట్‌లు, ఆల్బమ్‌లలోని చిత్రాలు

journal.cli.importer.facebook.picturechoicechats = ఈ ఎగుమతిలోని చిత్రాలు

journal.cli.importer.facebook.pictures = తీసుకురాని చిత్రాలు, వీడియోలు: { $value }

journal.cli.importer.facebook.picturesadded = మీ పోస్ట్‌లతో చేర్చిన చిత్రాలు: { $value }

journal.cli.importer.facebook.pictureselsewhere = దొరకని చిత్రాలు (ఈ ఎగుమతిలోని మరో ZIP లో ఉండవచ్చు): { $value }

journal.cli.importer.facebook.picturesheld = వాటి పోస్ట్‌లను ముందే తీసుకువచ్చినందున చేర్చని చిత్రాలు: { $value }

journal.cli.importer.facebook.picturesinchats = మీ పోస్ట్‌లు, ఆల్బమ్‌లు, మీరు తీసుకువచ్చే చాట్‌లలో ఉన్న చిత్రాల చిన్న కాపీలను తీసుకురండి

journal.cli.importer.facebook.picturesmissing = దొరకకపోవడంతో వదిలేసిన చిత్రాలు: { $value }

journal.cli.importer.facebook.picturesnone = వాటిని వదిలేయండి

journal.cli.importer.facebook.picturesnoroom = మీ జర్నల్ ఉన్న కంప్యూటర్‌లో ఈ చిత్రాలకు తగినంత ఖాళీ లేదు. ఖాళీ చేయండి లేదా చిత్రాలను వదిలేయండి.

journal.cli.importer.facebook.picturesonposts = మీ పోస్ట్‌లు, ఆల్బమ్‌లలోని చిత్రాల చిన్న కాపీలను తీసుకురండి

journal.cli.importer.facebook.picturesover = ఐదు నిమిషాల పోస్ట్‌ల నుండి 20 మాత్రమే తేగలిగినందున వదిలేసిన చిత్రాలు: { $value }

journal.cli.importer.facebook.picturesposts = చిన్న కాపీలను తీసుకురండి

journal.cli.importer.facebook.picturesunusable = చాలా పెద్దవి, యానిమేటెడ్ లేదా చదవలేనివి కావడంతో వదిలేసిన చిత్రాలు: { $value }

journal.cli.importer.facebook.place = ప్రదేశం: { $value }

journal.cli.importer.facebook.post = Facebook పోస్ట్

journal.cli.importer.facebook.reach = Messenger చాట్‌లను ఎంత వెనుకటి నుండి తీసుకురావాలి

journal.cli.importer.facebook.reachall = అన్నీ

journal.cli.importer.facebook.reachchoose = ఎంత వెనుకటి నుండో ఎంచుకోండి

journal.cli.importer.facebook.reachfive = గత 5 ఏళ్లు

journal.cli.importer.facebook.reachnone = చాట్‌లను తీసుకురావద్దు

journal.cli.importer.facebook.reachone = గత ఏడాది

journal.cli.importer.facebook.reachthree = గత 3 ఏళ్లు

journal.cli.importer.facebook.reaction = Facebook ప్రతిస్పందన

journal.cli.importer.facebook.reel = Facebook రీల్

journal.cli.importer.facebook.several = ఈ ZIP లో ఒకటి కంటే ఎక్కువ Facebook ఎగుమతులు ఉన్నాయి. ప్రతి ఎగుమతిని విడి ZIP గా దిగుమతి చేయండి.

journal.cli.importer.facebook.small = ప్రతిస్పందనలు, కొత్త స్నేహితులు, మీరు చేరిన గ్రూప్‌లను చేర్చండి

journal.cli.importer.facebook.smallfound = చేర్చని ప్రతిస్పందనలు, కొత్త స్నేహితులు, చేరిన గ్రూప్‌లు: { $value }

journal.cli.importer.facebook.span = ఈ ఎగుమతిలోని తేదీలు: { $value }

journal.cli.importer.facebook.story = Facebook స్టోరీ

journal.cli.importer.facebook.trash = మీ Facebook ట్రాష్‌లో ఉన్నందున చేర్చని పోస్ట్‌లు: { $value }

journal.cli.importer.facebook.twoyou = ఇద్దరికి మీ పేరే ఉన్నందున చేర్చని చాట్: { $value }

journal.cli.importer.facebook.undated = వాడగల తేదీ లేనందున చేర్చని అంశాలు: { $value }

journal.cli.importer.facebook.unnamed = పేరు లేని చాట్

journal.cli.importer.facebook.unreadable = ఈ ఫైల్‌లను చదవలేకపోయాం: { $value }

journal.cli.importer.facebook.unrecognized = జర్నల్ ఇంకా చదవలేనందున చేర్చని అంశాలు: { $value }

journal.cli.importer.facebook.unsent = పంపడం రద్దు చేసిన, చేర్చని సందేశాలు: { $value }

journal.cli.importer.facebook.upcoming = ఇంకా జరగనందున చేర్చని ఈవెంట్‌లు: { $value }. వాటిని చేర్చడానికి తర్వాతి ఎగుమతిని దిగుమతి చేయండి.

journal.cli.importer.facebook.who = ఈ చాట్‌లలో మీ పేరు ఏది?

journal.cli.importer.facebook.whochoose = మీ పేరును ఎంచుకోండి

journal.cli.importer.facebook.whosure = { $value } (ప్రతి చాట్‌లో)

journal.cli.importer.facebook.with = ట్యాగ్ చేసినవారు: { $value }

journal.cli.importer.facebook.wordless = చిత్రాలు, స్టిక్కర్‌ల వంటి మాటలు లేని, చేర్చని సందేశాలు: { $value }

journal.cli.importer.facebook.yourname = ఈ చాట్‌లలో మీ పేరు: { $value }

journal.cli.think.argument.integer = ఆర్గ్యుమెంట్ { $option }: చెల్లని పూర్ణాంకం విలువ

journal.cli.think.argument.unknown = గుర్తించని ఆర్గ్యుమెంట్‌లు: { $argument }

journal.cli.think.argument.value = { $option } ఆప్షన్‌కు ఒక విలువ ఇవ్వండి

journal.cli.think.error = { $command }: { $message }

journal.cli.think.help = usage: { $syntax }

journal.cli.think.host.sense.missing = హోస్ట్ చేసిన Sense ఎగ్జిక్యూటర్ అందుబాటులో లేదు

journal.cli.think.sense.conflict = { $sense_batch_flag } { $options } తో అనుకూలం కాదు

journal.cli.think.sense.day = { $sense_batch_flag } కోసం { $day_flag } అవసరం

journal.cli.think.updated.conflict = { $updated_flag } { $options } తో అనుకూలం కాదు

journal.cli.think.usage.error = usage: { $syntax }{ $line_break }{ $command }: లోపం: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } వీటితో అనుకూలం కాదు: { $segment_flag }, { $segments_flag }, { $flush_flag }

journal.cli.think.validation.activity.requires.day = { $activity_flag } కోసం { $day_flag } అవసరం

journal.cli.think.validation.activity.requires.facet = { $activity_flag } కోసం { $facet_flag } అవసరం

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } వీటితో అనుకూలం కాదు: { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $weekly_flag }

journal.cli.think.validation.daily.only = { $daily_only_flag } కోసం { $day_flag } అవసరం, మరో ఆలోచన మోడ్‌తో కలపలేం

journal.cli.think.validation.facet.requires.activity = { $facet_flag } కోసం { $activity_flag } అవసరం

journal.cli.think.validation.flush.incompatible = { $flush_flag } వీటితో అనుకూలం కాదు: { $segments_flag }, { $refresh_flag }

journal.cli.think.validation.flush.requires.segment = { $flush_flag } కోసం { $segment_flag } అవసరం

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0ని { $segments_flag }తో బహుళ వర్కర్లకు వాడలేరు; { $jobs_flag }కి ధనాత్మక విలువ లేదా { $segment_workers_flag } 1 ఇవ్వండి

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } { $activity_flag } తో కలపలేం

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } { $refresh_flag } తో అనుకూలం కాదు

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } కోసం { $activity_flag } అవసరం

journal.cli.think.validation.repair.segment = { $repair_segment_flag } కోసం { $day_flag } మరియు { $segment_flag } అవసరం, మరో ఆలోచన మోడ్‌తో కలపలేం

journal.cli.think.validation.retry.unit = { $retry_unit_flag } కోసం { $day_flag } మరియు { $retry_cause_flag } అవసరం, మరో ఆలోచన మోడ్ లేకుండా

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } 1 నుండి 32 మధ్య ఉండాలి

journal.cli.think.validation.segments.incompatible = { $segments_flag } వీటితో అనుకూలం కాదు: { $segment_flag }, { $facet_flag }

journal.cli.think.validation.settle.incompatible = { $settle_flag } వీటితో అనుకూలం కాదు: { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag }, { $cadence_flag }

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } వీటితో అనుకూలం కాదు: { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }

journal.cli.think.validation.work.intent = { $work_intent_flag } కోసం మొదటి నుండి రోజువారీ అభ్యర్థన అవసరం

journal.cli.think.plan.activity.count = సెగ్మెంట్‌లు: { $segments }

journal.cli.think.plan.activity.empty = '{ $kind }' కార్యకలాప రకానికి ఏజెంట్‌లు సరిపోవు

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] రోజు { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (రిఫ్రెష్)
   *[ordinary] రోజు { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
}

journal.cli.think.plan.activity.missing = కార్యకలాపం దొరకలేదు: { $activity }, ఫాసెట్ '{ $facet }', రోజు { $day }

journal.cli.think.plan.activity.type = రకం:     { $kind }

journal.cli.think.plan.cadence = రోజు { $day } — లయ ఏజెంట్‌లు

journal.cli.think.plan.cadence.fire = { $segments ->
    [one] { $activities ->
        [one] రన్  { $name } — సమయ పరిధి: { $segments } సెగ్మెంట్, { $activities } కార్యకలాపం
       *[other] రన్  { $name } — సమయ పరిధి: { $segments } సెగ్మెంట్, { $activities } కార్యకలాపాలు
    }
   *[other] { $activities ->
        [one] రన్  { $name } — సమయ పరిధి: { $segments } సెగ్మెంట్‌లు, { $activities } కార్యకలాపం
       *[other] రన్  { $name } — సమయ పరిధి: { $segments } సెగ్మెంట్‌లు, { $activities } కార్యకలాపాలు
    }
}

journal.cli.think.plan.cadence.idle = no-op { $name } — చివరి లయ రన్ తర్వాత కొత్త పని లేదు

journal.cli.think.plan.cadence.skip = దాటవేయడం  { $name } — విరామం గడవలేదు ({ $seconds } సె < { $minutes } ని)

journal.cli.think.plan.day = రోజు { $day }

journal.cli.think.plan.day.refresh = రోజు { $day } (రిఫ్రెష్)

journal.cli.think.plan.day.segment = రోజు { $day } సెగ్మెంట్ { $segment }

journal.cli.think.plan.day.segment.refresh = రోజు { $day } సెగ్మెంట్ { $segment } (రిఫ్రెష్)

journal.cli.think.plan.empty.cadence = షెడ్యూల్‌కు ప్రాంప్ట్‌లు లేవు: { $cadence }

journal.cli.think.plan.empty.weekly = షెడ్యూల్‌కు ప్రాంప్ట్‌లు లేవు: { $weekly }

journal.cli.think.plan.flush = రోజు { $day } { $flush_flag } సెగ్మెంట్ { $segment }

journal.cli.think.plan.flush.empty = ఫ్లష్‌కు అర్హమైన ఏజెంట్‌లు లేవు

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] జెన్  { $name }
   *[agent] ఏజెంట్  { $name }
}

journal.cli.think.plan.idle = పని లేని సెగ్మెంట్‌లు: స్టబ్‌లు మాత్రమే రాస్తుంది ({ $refresh_flag } తప్ప)

journal.cli.think.plan.orchestrator = Sense ఆర్కెస్ట్రేటర్ (లీనియర్):

journal.cli.think.plan.post.indexer = తర్వాతి దశ: { $command }

journal.cli.think.plan.post.stats = తర్వాతి దశ: { $command }

journal.cli.think.plan.pre = ముందు దశ:  { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = ప్రాధాన్యత { $priority }:

journal.cli.think.plan.reprocess = { $count ->
    [one] రోజు { $day } — { $count } సెగ్మెంట్ మళ్ళీ ప్రాసెస్
   *[other] రోజు { $day } — { $count } సెగ్మెంట్‌లు మళ్ళీ ప్రాసెస్
}

journal.cli.think.plan.schedule.empty = షెడ్యూల్‌కు ప్రాంప్ట్‌లు లేవు: { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = దాటవేయడం { $name } — కార్యకలాపం లేదు: { $facets }

journal.cli.think.plan.state = కార్యకలాప స్టేట్ మెషిన్: ప్రతి సెగ్మెంట్‌కు అప్‌డేట్‌లు

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (ఉంది) — పని ఉన్న సెగ్మెంట్‌లకు ఎప్పుడూ
    [new] { $step }. { $name } ({ $kind }/{ $format }) (కొత్త) — పని ఉన్న సెగ్మెంట్‌లకు ఎప్పుడూ
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — పని ఉన్న సెగ్మెంట్‌లకు ఎప్పుడూ
}

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (ఉంది) — మాట ట్రాన్స్క్రిప్ట్ ఉంటే (సెగ్మెంట్‌ను ఎప్పుడూ అడ్డుకోదు)
    [new] { $step }. { $name } ({ $kind }/{ $format }) (కొత్త) — మాట ట్రాన్స్క్రిప్ట్ ఉంటే (సెగ్మెంట్‌ను ఎప్పుడూ అడ్డుకోదు)
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — మాట ట్రాన్స్క్రిప్ట్ ఉంటే (సెగ్మెంట్‌ను ఎప్పుడూ అడ్డుకోదు)
}

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (ఉంది) — { $recommend_screen_record } ఉంటే
    [new] { $step }. { $name } ({ $kind }/{ $format }) (కొత్త) — { $recommend_screen_record } ఉంటే
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — { $recommend_screen_record } ఉంటే
}

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (ఉంది) — తప్పనిసరి
    [new] { $step }. { $name } ({ $kind }/{ $format }) (కొత్త) — తప్పనిసరి
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — తప్పనిసరి
}

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (ఉంది), ఆడియో ఎంబెడ్డింగ్‌లు ఉంటే
    [new] { $step }. { $name } ({ $kind }/{ $format }) (కొత్త), ఆడియో ఎంబెడ్డింగ్‌లు ఉంటే
   *[plain] { $step }. { $name } ({ $kind }/{ $format }), ఆడియో ఎంబెడ్డింగ్‌లు ఉంటే
}

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] జెన్  { $name }/{ $facet } (ఉంది)
    [generator_new] జెన్  { $name }/{ $facet } (కొత్త)
    [generator_plain] జెన్  { $name }/{ $facet }
    [agent_existing] ఏజెంట్  { $name }/{ $facet } (ఉంది)
    [agent_new] ఏజెంట్  { $name }/{ $facet } (కొత్త)
   *[agent_plain] ఏజెంట్  { $name }/{ $facet }
}

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] జెన్  { $name } (ఉంది)
    [generator_new] జెన్  { $name } (కొత్త)
    [generator_plain] జెన్  { $name }
    [agent_existing] ఏజెంట్  { $name } (ఉంది)
    [agent_new] ఏజెంట్  { $name } (కొత్త)
   *[agent_plain] ఏజెంట్  { $name }
}

journal.cli.think.plan.total = { $total ->
    [one] మొత్తం: { $total } ఏజెంట్
   *[other] మొత్తం: { $total } ఏజెంట్‌లు
}

journal.cli.think.plan.weekly = రోజు { $day } — వారపు ఏజెంట్‌లు

journal.cli.think.sense.complete = బ్యాచ్ ప్రాసెస్ పూర్తయింది

journal.cli.think.sense.day.missing = రోజు డైరెక్టరీ దొరకలేదు: { $path }

journal.cli.think.sense.deferred = { $quantity ->
    [one] బ్యాచ్ ప్రాసెస్ వాయిదాలో ఉంది: { $ran } లో { $deferred } హ్యాండ్లర్ వేచి ఉంది; మిగిలిన ఫైల్‌లను మళ్ళీ ప్రాసెస్ చేస్తుంది
   *[other] బ్యాచ్ ప్రాసెస్ వాయిదాలో ఉంది: { $ran } లో { $deferred } హ్యాండ్లర్‌లు వేచి ఉన్నాయి; మిగిలిన ఫైల్‌లను మళ్ళీ ప్రాసెస్ చేస్తుంది
}

journal.cli.think.sense.files = { $quantity ->
    [one] ఇంకా ప్రాసెస్ చేయని ఫైల్ దొరికింది: { $count } ({ $extensions })
   *[other] ఇంకా ప్రాసెస్ చేయని ఫైల్‌లు దొరికాయి: { $count } ({ $extensions })
}

journal.cli.think.sense.nothing = { $path } పాత్‌లో ప్రాసెస్ కాని ఫైల్‌లు ఏవీ దొరకలేదు

journal.cli.think.sense.processing.day = { $quantity ->
    [one] రోజు { $day } నుండి ఫైల్‌లు { $jobs } ఏకకాల జాబ్‌తో ప్రాసెస్ అవుతున్నాయి
   *[other] రోజు { $day } నుండి ఫైల్‌లు { $jobs } ఏకకాల జాబ్‌లతో ప్రాసెస్ అవుతున్నాయి
}

journal.cli.think.sense.processing.segment = { $quantity ->
    [one] రోజు { $day } (సెగ్మెంట్: { $segment }) నుండి ఫైల్‌లు { $jobs } ఏకకాల జాబ్‌తో ప్రాసెస్ అవుతున్నాయి
   *[other] రోజు { $day } (సెగ్మెంట్: { $segment }) నుండి ఫైల్‌లు { $jobs } ఏకకాల జాబ్‌లతో ప్రాసెస్ అవుతున్నాయి
}

journal.cli.think.outcome.completed = { $command }: { $count } పూర్తయింది

journal.cli.think.outcome.failed = { $command }: { $count } విఫలమైంది

journal.cli.think.reprocess.record = మళ్ళీ ప్రాసెస్ ఫలితాన్ని నమోదు చేయలేకపోయింది: { $error }

journal.cli.think.activity.blocked = కార్యకలాపం అడ్డుకోబడింది

journal.cli.think.activity.body.data = ఈ కార్యకలాపం { $provider } వ్యాయామం నుండి వచ్చింది. ఇది శరీర డేటా కాబట్టి దీనిపై మరే ప్రాసెసింగ్ జరగదు.

journal.cli.think.activity.malformed = ఫాసెట్ డిక్లరేషన్ ఆకృతి తప్పు. దాన్ని సరిచేసి, { $reactivate_flag } తో మళ్ళీ ప్రయత్నించండి.

journal.cli.think.activity.missing = గమ్యం ఫాసెట్ లేదు. దాని డిక్లరేషన్‌ను రీస్టోర్ చేసిన తర్వాత { $reactivate_flag } తో మళ్ళీ ప్రయత్నించండి; లేకపోతే మూలం సెగ్మెంట్‌ను మళ్ళీ వర్గీకరించండి.

journal.cli.think.activity.muted.blocked = గమ్యం ఫాసెట్ మ్యూట్ అయి ఉంది. దాని మ్యూట్ తీసివేసి, అడ్డుకున్న కార్యకలాపాన్ని { $reactivate_flag } తో మళ్ళీ ప్రయత్నించండి.

journal.cli.think.activity.muted.retry = గమ్యం ఫాసెట్ మ్యూట్ అయి ఉంది. కార్యకలాప ప్రాసెసింగ్‌ను కొనసాగించడానికి మ్యూట్ తీసివేయండి.

journal.cli.think.activity.owner.field.held = కార్యకలాప ఫలితాన్ని జర్నల్ యజమాని లాక్ చేశారు

journal.cli.think.activity.pending = కార్యకలాప మళ్ళీ ప్రయత్నం వేచి ఉంది

journal.cli.think.activity.read.blocked = ఫాసెట్ డిక్లరేషన్‌ను చదవలేకపోయింది. యాక్సెస్ రీస్టోర్ చేసిన తర్వాత అడ్డుకున్న కార్యకలాపాన్ని { $reactivate_flag } తో మళ్ళీ ప్రయత్నించండి.

journal.cli.think.activity.read.retry = ఫాసెట్ డిక్లరేషన్ చదవలేకపోయింది. కార్యకలాపాన్ని ప్రాసెస్ చేయడానికి ఆటోమేటిక్‌గా మళ్ళీ ప్రయత్నిస్తుంది.

journal.cli.think.activity.record.missing = ఈ వర్గీకరణకు కార్యకలాప నమోదు లేదు. డిక్లరేషన్‌ను సరిచేసిన తర్వాత మూలం సెగ్మెంట్‌ను మళ్ళీ ప్రాసెస్ చేయండి.

journal.cli.think.activity.replaced = గమ్యం ఫాసెట్ భర్తీ అయింది. మూలం సెగ్మెంట్‌ను మళ్ళీ వర్గీకరించండి; పాత ఫలితం ఆ భర్తీకి అమలు కాదు.

journal.cli.think.activity.settled = { $facet }/{ $activity } పూర్తయింది: ఈ కార్యకలాపం { $provider } వ్యాయామం నుండి వచ్చింది. ఇది శరీర డేటా కాబట్టి దీనిపై మరే ప్రాసెసింగ్ జరగదు.

journal.cli.think.activity.routing = డిక్లరేషన్‌ను సరిచేసి, ఈ మూలం సెగ్మెంట్‌ను మళ్ళీ ప్రాసెస్ చేయండి.

journal.cli.think.daily.blockers.more = { $names }, +{ $count } మరిన్ని

journal.cli.think.daily.incomplete = { $units ->
    [one] { $blockers ->
        [one] { $phase } ({ $units } రోజువారీ యూనిట్ తుది స్థితికి చేరలేదు; { $blockers } సెగ్మెంట్ బ్లాకర్ మిగిలి ఉంది{ $details })
       *[other] { $phase } ({ $units } రోజువారీ యూనిట్ తుది స్థితికి చేరలేదు; { $blockers } సెగ్మెంట్ బ్లాకర్‌లు మిగిలి ఉన్నాయి{ $details })
    }
   *[other] { $blockers ->
        [one] { $phase } ({ $units } రోజువారీ యూనిట్‌లు తుది స్థితికి చేరలేదు; { $blockers } సెగ్మెంట్ బ్లాకర్ మిగిలి ఉంది{ $details })
       *[other] { $phase } ({ $units } రోజువారీ యూనిట్‌లు తుది స్థితికి చేరలేదు; { $blockers } సెగ్మెంట్ బ్లాకర్‌లు మిగిలి ఉన్నాయి{ $details })
    }
}

journal.cli.think.daily.incomplete.record = { $phase } (తుది స్థితికి చేరని రోజువారీ యూనిట్‌లు: { $units }; మిగిలిన సెగ్మెంట్ బ్లాకర్‌లు: { $blockers }{ $details })

journal.cli.think.log.name.answers = పేర్ల సమాధానాలు: { $answers } మారాయి, { $judged } కార్యకలాపాలను మళ్ళీ పరిశీలించింది, { $changed } మారాయి, { $waiting } వేచి ఉన్నాయి

journal.cli.think.log.provider = { $left ->
    [one] ఆలోచన ప్రొవైడర్ అందుబాటులో లేదు; { $left } సెగ్మెంట్ తర్వాతి రన్ కోసం వేచి ఉంది
   *[other] ఆలోచన ప్రొవైడర్ అందుబాటులో లేదు; { $left } సెగ్మెంట్‌లు తర్వాతి రన్ కోసం వేచి ఉన్నాయి
}

journal.cli.think.log.work.discovery = work discovery: pass took { $elapsed } ms over { $inspected } of { $days } days; ranked { $handed } tasks for the queue

journal.cli.think.preflight.disk = మీ జర్నల్ డిస్క్‌లో ఖాళీ లేదు ({ $detail }). ఆ డిస్క్‌లో చోటు ఖాళీ చేసి, మీ జర్నల్‌ను మళ్ళీ ప్రారంభించండి.

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }; పర్యవేక్షిత పాత్ ఉపయోగించండి లేదా ఆ ప్రాసెస్‌ను శుభ్రంగా ఆపండి

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }; పర్యవేక్షిత పాత్ ఉపయోగించండి లేదా ప్రస్తుత ప్రాసెస్‌ను శుభ్రంగా ఆపండి

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.plan.cadence.fire.record = రన్  { $name } — సమయ పరిధి: సెగ్మెంట్‌లు: { $segments }, కార్యకలాపాలు: { $activities }

journal.cli.think.plan.reprocess.record = రోజు { $day } — { $count } సెగ్మెంట్‌లు మళ్ళీ ప్రాసెస్

journal.cli.think.plan.total.record = మొత్తం: { $total } ఏజెంట్‌లు

journal.cli.think.retry.activity.changed = కార్యకలాప మళ్ళీ ప్రయత్న అనుమతి మారింది

journal.cli.think.retry.activity.released = కార్యకలాపాన్ని ఇక పక్కన పెట్టి ఉంచలేదు

journal.cli.think.retry.daily.changed = రోజువారీ మళ్ళీ ప్రయత్న అనుమతి మారింది

journal.cli.think.retry.daily.missing = రోజువారీ అనుమతి లేదు

journal.cli.think.retry.daily.released = రోజువారీ యూనిట్ ఇక నిలిచి లేదు

journal.cli.think.retry.daily.terminal.missing = రోజువారీ తుది స్థితి నమోదు లేదు

journal.cli.think.retry.daily.unresolved = రోజువారీ మళ్ళీ ప్రయత్నం ఇంకా పరిష్కారం కాలేదు

journal.cli.think.retry.daily.unused = రోజువారీ రైటర్ మళ్ళీ ప్రయత్న అనుమతిని వినియోగించలేదు

journal.cli.think.retry.day.mismatch = మళ్ళీ ప్రయత్న రోజు సరిపోలేదు

journal.cli.think.retry.evidence.missing = మళ్ళీ ప్రయత్న ఆధారం లేదు

journal.cli.think.retry.permission.changed = మళ్ళీ ప్రయత్న అనుమతి మారింది

journal.cli.think.retry.raw.released = స్థానిక అవుట్‌పుట్ ఇక నిలిచి లేదు

journal.cli.think.retry.segment.changed = సెగ్మెంట్‌ను మళ్ళీ ప్రయత్నించడానికి అనుమతి మారింది

journal.cli.think.activity.retry.identity = కార్యకలాప పని గుర్తింపు సరిపోలేదు

journal.cli.think.activity.retry.kind = కార్యకలాప పని కాదు

journal.cli.think.activity.retry.muted = ఈ కార్యకలాప ఫాసెట్ మ్యూట్ అయి ఉంది

journal.cli.think.log.budget = ఆలోచన ఫలితం ఆపరేషన్ లాగ్ నమోదు పరిమితిని మించింది

journal.cli.think.log.day.format = రోజు { $date_format } అయి ఉండాలి

journal.cli.think.log.day.local = చెల్లని లోకల్ రోజు

journal.cli.think.log.failed = ఆలోచన రన్ లాగ్ { $path } విఫలమైంది: { $detail }

journal.cli.think.log.failure.lock = ఆలోచన రన్ లాగ్‌లో లోపాల లాక్ చెల్లని స్థితిలో ఉంది

journal.cli.think.log.lock = ఆలోచన రన్ లాగ్ లాక్ చెల్లని స్థితిలో ఉంది

journal.cli.think.log.reconciliation = మళ్ళీ ప్రయత్న సమన్వయం విఫలమైంది: { $error }

journal.cli.think.priority.environment = చెల్లని పని ప్రాధాన్యత: { $error }

journal.cli.think.priority.syntax = చెల్లని పని ప్రాధాన్యత; బ్యాండ్ 1–6, మూలం సమయం కావాలి

journal.cli.think.cancelled = ఆలోచన రద్దు అయింది

journal.cli.think.repair.segment.missing = బాగుచేసే సెగ్మెంట్ లేదు

journal.cli.think.sense.error.delete = { $path } తొలగించలేకపోయింది: { $error }

journal.cli.think.sense.error.deleted.dirty = { $path } తీసివేసింది; { $day } రోజును మళ్ళీ ప్రాసెస్ చేయాలనే గుర్తు సేవ్ కాలేదు: { $detail }

journal.cli.think.sense.error.failed = నడిపినవి { $ran }, విఫలమైనవి { $failed }

journal.cli.think.sense.error.held = { $day } రోజు sense బ్యాచ్ లీజ్ మరో ప్రాసెస్ వద్ద ఉంది

journal.cli.think.sense.error.join = Sense వర్కర్ సరిగా ఆగలేదు

journal.cli.think.sense.error.lease = sense బ్యాచ్ లీజ్ లోపం: { $error }

journal.cli.think.sense.error.runtime = బ్యాచ్ callosum రన్‌టైమ్ అందుబాటులో లేదు

journal.cli.think.sense.error.scan = { $path } స్కాన్ చేయలేకపోయింది: { $error }

journal.cli.think.sense.error.timeout = sense బ్యాచ్ { $duration } తర్వాత టైమ్‌అవుట్ అయింది

journal.cli.think.sense.refused = sense బ్యాచ్ నిరాకరించబడింది: { $reason }

journal.cli.think.sense.retry.changed = స్థానిక మళ్ళీ ప్రయత్నం ఇన్‌పుట్‌లు మారాయి

journal.cli.think.sense.retry.handler = స్థానిక మళ్ళీ ప్రయత్నానికి హ్యాండ్లర్ తెలియదు

journal.cli.think.sense.retry.kind = మళ్ళీ ప్రయత్నం స్థానిక విశ్లేషణ కాదు

journal.cli.think.sense.retry.mismatch = స్థానిక వైఫల్యం హ్యాండ్లర్ దాని మూలంతో సరిపోలేదు

journal.cli.think.wait.cortex = cortex కోసం వేచి ఉండటం విఫలమైంది: { $error }

journal.cli.think.wait.failed = వేచి ఉండటం విఫలమైంది: { $error }

journal.cli.think.health.day.invalid = చెల్లని రోజు { $day }; { $date_format } కావాలి

journal.cli.think.health.directory = డైరెక్టరీ { $path } చదవలేకపోయింది: { $detail }

journal.cli.think.health.marker = స్థితి గుర్తు లోపం: { $detail }

journal.cli.think.health.marker.atomic = స్థితి గుర్తు ప్రచురణ విఫలమైంది: { $error }

journal.cli.think.health.marker.fingerprint = స్థితి గుర్తు ఫింగర్‌ప్రింట్ చదవడం విఫలమైంది: { $detail }

journal.cli.think.health.marker.io = { $path } వద్ద స్థితి గుర్తు I/O విఫలమైంది: { $error }

journal.cli.think.health.marker.lock = స్థితి గుర్తు లాక్ విఫలమైంది: { $error }

journal.cli.think.health.marker.malformed = స్థితి గుర్తు ఆకృతి తప్పు: { $path }

journal.cli.think.health.metadata = ఫైల్ మెటాడేటా { $path } చదవలేకపోయింది: { $detail }

journal.cli.think.health.read = జర్నల్ I/O లోపం: { $detail }

journal.cli.think.health.source = స్థితి-లాగ్ మూలం లోపం: { $detail }

journal.cli.think.phase.exit = ఎగ్జిట్ కోడ్ { $code }

journal.cli.think.phase.segment.prerequisites = సెగ్మెంట్ ముందస్తు షరతులు మారాయి

journal.cli.think.activity.day.missing = కార్యకలాప రోజు ఫైల్ లేదు: { $path }

journal.cli.think.activity.row.missing = కార్యకలాప వరుస లేదు: { $path }

journal.cli.think.health.progress.unreadable = సెగ్మెంట్ ప్రోగ్రెస్‌లో చదవలేని నమోదులు ఉన్నాయి

journal.cli.think.intent.gone = తొలగింపు అభ్యర్థన ఇక పెండింగ్‌లో లేదు

journal.cli.think.retry.talent.disabled = నిలిచి ఉన్న టాలెంట్ ఇక ఎనేబుల్ అయి లేదు

journal.cli.think.retry.talent.dispatch = నిలిచి ఉన్న టాలెంట్‌ను డిస్పాచ్ చేయలేకపోయింది

journal.cli.think.retry.talent.segment.missing = సెగ్మెంట్ ఇక లేదు

journal.cli.think.retry.talent.skipped = నిలిచి ఉన్న టాలెంట్‌ను మళ్ళీ ప్రయత్నించలేకపోయింది

journal.cli.think.activity.state = కార్యకలాప స్థితి సేవ్ కాలేదు: { $error }

journal.cli.think.activity.state.segment = { $segment }: కార్యకలాప స్థితి సేవ్ కాలేదు: { $error }

journal.cli.think.activity.work.pending = కార్యకలాప పని వేచి ఉంది: { $failures }

journal.cli.think.health.marker.stream = ప్రవాహం స్థితి గుర్తు ఆకృతి తప్పు

journal.cli.think.phase.daily.prerequisites = రోజువారీ పని తన సెగ్మెంట్ ముందస్తు షరతుల కోసం వేచి ఉంది

journal.cli.think.settle.save = కార్యకలాపాల సెటిల్ స్థితి సేవ్ కాలేదు: { $error }

journal.cli.think.markdown.entities = Sense ఎంటిటీలు

journal.cli.think.markdown.objects = వస్తువులు

journal.cli.think.markdown.partial.input = మినహాయించబడింది: కొంత ఇన్‌పుట్ ఇమడలేదు. ఈ ఫలితం ఇన్‌పుట్‌లో కొంత భాగం నుండి రాయబడింది.

journal.cli.think.markdown.partial.story = ఈ కథ, దానితో సేవ్ అయినది, కార్యకలాపంలో కొంత భాగం నుండి రాయబడింది, మొత్తం నుండి కాదు.

journal.cli.think.markdown.quotes = కోట్‌లు

journal.cli.think.markdown.speaker = మాట్లాడిన వారు { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · టర్మినల్

journal.cli.think.markdown.terminal.notice = మీ టర్మినల్‌లో చూపిన వచనం. ఇది కనిపించినది చెబుతుంది; మీరు చదివినది, టైప్ చేసినది లేదా చేసినది చెప్పదు. పాస్‌వర్డ్‌లు, ఇతర రహస్యాలను మాస్క్ చేయడం వీలైనంతవరకు మాత్రమే; స్క్రీన్ వివరణల నుండి మీరు మినహాయించేవి ఈ వచనం నుండి తొలగవు.

journal.cli.think.markdown.topics = విషయాలు

journal.cli.think.markdown.object.both = { $frames ->
    [one] { $photos ->
        [one] { $class }: { $frames } ఫ్రేమ్‌లో మరియు { $photos } ఫోటోలో
       *[other] { $class }: { $frames } ఫ్రేమ్‌లో మరియు { $photos } ఫోటోలలో
    }
   *[other] { $photos ->
        [one] { $class }: { $frames } ఫ్రేమ్‌లలో మరియు { $photos } ఫోటోలో
       *[other] { $class }: { $frames } ఫ్రేమ్‌లలో మరియు { $photos } ఫోటోలలో
    }
}

journal.cli.think.markdown.object.both.maximum = { $frames ->
    [one] { $photos ->
        [one] { $class }: { $frames } ఫ్రేమ్‌లో మరియు { $photos } ఫోటోలో, ఒకేసారి { $most } వరకు
       *[other] { $class }: { $frames } ఫ్రేమ్‌లో మరియు { $photos } ఫోటోలలో, ఒకేసారి { $most } వరకు
    }
   *[other] { $photos ->
        [one] { $class }: { $frames } ఫ్రేమ్‌లలో మరియు { $photos } ఫోటోలో, ఒకేసారి { $most } వరకు
       *[other] { $class }: { $frames } ఫ్రేమ్‌లలో మరియు { $photos } ఫోటోలలో, ఒకేసారి { $most } వరకు
    }
}

journal.cli.think.markdown.object.frames = { $frames ->
    [one] { $class }: { $frames } ఫ్రేమ్‌లో
   *[other] { $class }: { $frames } ఫ్రేమ్‌లలో
}

journal.cli.think.markdown.object.frames.maximum = { $frames ->
    [one] { $class }: { $frames } ఫ్రేమ్‌లో, ఒకేసారి { $most } వరకు
   *[other] { $class }: { $frames } ఫ్రేమ్‌లలో, ఒకేసారి { $most } వరకు
}

journal.cli.think.markdown.object.photos = { $photos ->
    [one] { $class }: { $photos } ఫోటోలో
   *[other] { $class }: { $photos } ఫోటోలలో
}

journal.cli.think.markdown.object.photos.maximum = { $photos ->
    [one] { $class }: { $photos } ఫోటోలో, ఒకేసారి { $most } వరకు
   *[other] { $class }: { $photos } ఫోటోలలో, ఒకేసారి { $most } వరకు
}

journal.cli.think.markdown.partial.counts = మినహాయించబడింది: { $details }

journal.cli.think.markdown.entity = { $kind } — { $name } (role={ $role }, source={ $source }) — { $context }

journal.cli.think.markdown.sense.entities = ### ఎంటిటీలు

journal.cli.think.markdown.sense.facets = ### ఫాసెట్‌లు

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **మాట్లాడిన వారు:** { $names }

journal.cli.think.retry.raw.coordinate.invalid = చెల్లని స్థానిక మళ్ళీ ప్రయత్న నిర్దేశాంకం

journal.cli.think.retry.raw.coordinate.utf8 = UTF8 కాని మళ్ళీ ప్రయత్న నిర్దేశాంకం

journal.cli.think.retry.raw.fingerprint.invalid = స్థానిక వైఫల్య ఇన్‌పుట్ ఫింగర్‌ప్రింట్ ఆకృతి తప్పు

journal.cli.think.retry.raw.handler.missing = స్థానిక వైఫల్యానికి హ్యాండ్లర్ లేదు

journal.cli.think.retry.raw.header.incomplete = స్థానిక ప్రాసెస్ హెడర్ అసంపూర్ణం

journal.cli.think.retry.raw.header.kind = స్థానిక ప్రాసెస్ హెడర్ ఆబ్జెక్ట్ కాదు

journal.cli.think.retry.raw.kind = స్థానిక విశ్లేషణ కాదు

journal.cli.think.retry.raw.parent.missing = స్థానిక అవుట్‌పుట్‌కు పేరెంట్ లేదు

journal.cli.think.retry.raw.permission.unused = స్థానిక రైటర్ మళ్ళీ ప్రయత్న అనుమతిని వినియోగించలేదు

journal.cli.think.retry.raw.receipt.changed = స్థానిక ప్రాసెసింగ్ తుది స్థితి ఆధారం మారింది

journal.cli.think.retry.raw.receipt.missing = స్థానిక ప్రాసెసింగ్ తుది స్థితి ఆధారం లేదు

journal.cli.think.retry.raw.receipt.unpublished = స్థానిక రైటర్ ఈ మళ్ళీ ప్రయత్నం తుది స్థితి ఆధారాన్ని ప్రచురించలేదు

journal.cli.think.retry.raw.receipt.unreadable = స్థానిక ప్రాసెసింగ్ తుది ఆధారం చదవలేకపోయింది

journal.cli.think.retry.raw.record.malformed = స్థానిక ప్రాసెస్ నమోదు ఆకృతి తప్పు

journal.cli.think.retry.raw.schema.unknown = స్థానిక ప్రాసెస్ స్కీమా గుర్తించబడలేదు

journal.cli.think.retry.raw.source.invalid = స్థానిక వైఫల్యానికి సురక్షిత మూలం ఫైల్ పేరు లేదు

journal.cli.think.retry.raw.source.mismatch = స్థానిక వైఫల్యం మూలం దాని అవుట్‌పుట్‌తో సరిపోలడం లేదు

journal.cli.think.activity.fingerprint.failed = కార్యకలాప ఇన్‌పుట్‌లను ఫింగర్‌ప్రింట్ చేయలేకపోయింది

journal.cli.think.activity.repair.required = బాగుచేయడం అవసరం

journal.cli.think.activity.work.malformed = ఆకృతి తప్పు కార్యకలాప పని: { $path }

journal.cli.think.activity.work.running = మునుపటి కార్యకలాప ఇన్‌పుట్ ఇంకా నడుస్తోంది

journal.cli.think.activity.work.unreadable = కార్యకలాప పని { $path } చదవలేకపోయింది: { $error }

journal.cli.think.activity.work.version = మద్దతు లేని కార్యకలాప పని వెర్షన్

journal.cli.think.daily.inputs.changed = రోజంతా ప్రాసెసింగ్ జరుగుతుండగా ముడి ఇన్‌పుట్ మారింది

journal.cli.think.daily.location.packet = రోజువారీ లొకేషన్ మళ్ళీ వాడటానికి నిల్వ చేసిన ప్యాకెట్ లేదు

journal.cli.think.daily.location.read = రోజువారీ లొకేషన్‌ను చదవలేకపోయింది

journal.cli.think.daily.snapshot.changed = తయారీకి ముందు రోజువారీ ఆధారం మారింది

journal.cli.think.daily.snapshot.changed.after = తయారీలో రోజువారీ ఆధారం లేదా ఒప్పందం మారింది

journal.cli.think.daily.snapshot.freeze = రోజువారీ ఇన్‌పుట్ తయారీ: { $error }

journal.cli.think.daily.snapshot.parent = టాలెంట్ రూట్‌కు పేరెంట్ లేదు

journal.cli.think.daily.snapshot.removed = తయారీలో రోజువారీ టాలెంట్ తీసివేయబడింది

journal.cli.think.routing.log.malformed = స్థితి లాగ్‌ల ఆకృతి తప్పు: రూటింగ్ రికవరీని చదవలేకపోయింది

journal.cli.think.routing.source.invalid = ఉంచిన రూటింగ్ మూలం చెల్లదు

journal.cli.think.segment.ambiguous = { $count ->
    [one] { $day }/{ $segment } సెగ్మెంట్ ఏదో స్పష్టం కాదు: { $count } ప్రవాహానికి ఈ పేరు ఉంది
   *[other] { $day }/{ $segment } సెగ్మెంట్ ఏదో స్పష్టం కాదు: { $count } ప్రవాహాలకు ఈ పేరు ఉంది
}

journal.cli.think.sense.config.concurrency = sense: { $handler }.{ $setting } చెల్లదు; డిఫాల్ట్‌గా 1 వాడుతుంది

journal.cli.think.sense.config.read = sense: జర్నల్ కాన్ఫిగ్ అందుబాటులో లేదు: { $error }

journal.cli.think.sense.config.runtime = sense: చెల్లని { $handler }.{ $setting }; డిఫాల్ట్‌గా { $seconds } సె

journal.cli.think.sense.priority.encoding = { $variable } చెల్లని UTF-8 కలిగి ఉంది

journal.cli.think.sense.worker.authority = { $handler }ను ప్రారంభించే అధికారం నిర్వహణలో లేదు

journal.cli.think.sense.worker.deferred = వాయిదాలో ఉంది (ఎగ్జిట్ { $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } ఎగ్జిట్ { $code }

journal.cli.think.sense.worker.failed = విఫలమైంది (ఎగ్జిట్ { $code })

journal.cli.think.sense.worker.launch = { $handler }ను ప్రారంభించలేకపోయింది

journal.cli.think.sense.worker.log.tail = sense: హ్యాండ్లర్ డయాగ్నస్టిక్ log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: హ్యాండ్లర్ డయాగ్నస్టిక్ log={ $log } చదవలేనిది: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } పూర్తి కాని అవుట్‌పుట్‌తో ఎగ్జిట్ 0 అయింది (విశ్లేషణ అవుట్‌పుట్ అసంపూర్ణం): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } కోడ్ 0తో ముగిసింది; అవుట్‌పుట్ సాధారణ ఫైల్ కాదు: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } పూర్తి కాని అవుట్‌పుట్‌తో ఎగ్జిట్ 0 అయింది ({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } చదవగలిగే అవుట్‌పుట్ లేకుండా ఎగ్జిట్ 0 అయింది { $path }: { $error }

journal.cli.think.sense.worker.pool = { $handler } పూల్ అందుబాటులో లేదు

journal.cli.think.sense.worker.program.executable = { $handler } డిస్పాచర్ current_exe విఫలమైంది: { $error }

journal.cli.think.sense.worker.program.missing = { $handler } డిస్పాచర్ లేదు: { $path }

journal.cli.think.sense.worker.program.nonexecutable = { $handler } డిస్పాచర్ ఎగ్జిక్యూటబుల్ కాదు: { $path }

journal.cli.think.sense.worker.program.nonregular = { $handler } డిస్పాచర్ ఫైల్ కాదు: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: process-tree-not-reaped handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: ప్రాసెస్‌ను ఆపలేకపోయింది handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler } watchdog_timeout { $seconds } సె తర్వాత

journal.cli.think.sense.worker.watchdog = వాచ్‌డాగ్ లేదా ప్రాసెస్ కోసం వేచి ఉండటం విఫలమైంది

journal.cli.think.updated.capability = ఈ ప్లాట్‌ఫారమ్‌లో క్యాచప్ సామర్థ్యం అందుబాటులో లేదు

journal.cli.think.updated.io = { $path } పాత్ వద్ద క్యాచప్ I/O విఫలమైంది: { $error }

journal.cli.think.updated.marker = క్యాచప్ గుర్తు లోపం: { $error }

journal.cli.think.updated.path = క్యాచప్ జర్నల్ పాత్ లోపం: { $error }

journal.cli.think.updated.state = క్యాచప్ స్థితి ఆకృతి తప్పు: { $detail }

journal.cli.think.sense.interrupted.write = { $event } ఈవెంట్‌ను { $path } కు నమోదు చేయలేకపోయింది: { $error }

journal.cli.think.sense.lease.skip = { $day } రోజు Sense బ్యాచ్ లీజ్ వాడుకలో ఉంది; బ్యాచ్ స్కాన్ దాటవేస్తోంది

journal.cli.think.sense.worker.launch.failed = sense: { $handler } లాంచ్ విఫలమైంది: { $error }

journal.cli.think.log.activity.join = { $command }: ఆలస్య { $day }/{ $segment } తన తెరిచి ఉన్న కార్యకలాపంలో చేరింది

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } లైవ్ కార్యకలాప స్థితిని ముందుకు తీసుకెళ్ళదు

journal.cli.think.log.activity.replay = { $command }: ఆలస్యమైన { $day }/{ $segment }ను దాని ప్రవాహం రోజుతో మళ్ళీ ప్రాసెస్ చేస్తోంది

journal.cli.think.log.activity.turn = { $stream } కార్యకలాప స్థితిని దాని వంతు లేకుండా ముందుకు తీసుకెళుతోంది: { $error }

journal.cli.think.log.cadence.read = లయ స్థితిని లోడ్ చేయలేకపోయింది: { $error }

journal.cli.think.log.cadence.set.aside = లయ స్థితిని లోడ్ చేయలేకపోయింది: పాడైన ఫైల్‌ను పక్కన పెట్టింది

journal.cli.think.log.daily.search = రోజువారీ ఆలోచనకు ముందు సెర్చ్ పనిని పరిశీలించలేకపోయింది: { $error }

journal.cli.think.log.display.metadata = { $path } కోసం స్క్రీన్ మెటాడేటాను సేవ్ చేయలేకపోయింది: { $error }

journal.cli.think.log.held.release = నిలిచి ఉన్న { $name } { $segment } కోసం విడుదల చేయలేకపోయింది: { $error }

journal.cli.think.log.segment.turn = { $day }/{ $segment } దాని వంతు లేకుండా ఆలోచిస్తోంది: { $error }

journal.cli.think.log.provider.record = ఆలోచన ప్రొవైడర్ అందుబాటులో లేదు; { $left } సెగ్మెంట్‌లు తర్వాతి రన్ కోసం వేచి ఉన్నాయి

journal.cli.transcribe.batch.day = { $count ->
    [one] { $verb }: { $count } రోజును చదవలేకపోయింది
   *[other] { $verb }: { $count } రోజులను చదవలేకపోయింది
}

journal.cli.transcribe.batch.day.record = { $verb }: చదవలేకపోయిన రోజుల సంఖ్య: { $count }

journal.cli.transcribe.batch.failed = ట్రాన్స్క్రిప్ట్: విఫలమైనవి { $failed }

journal.cli.transcribe.config.backend = జర్నల్ కాన్ఫిగ్‌లో చెల్లని { $key }; వీటిలో ఒకటి ఎంచుకోండి: { $backends }

journal.cli.transcribe.file.failed = { $file }: ట్రాన్స్క్రిప్ట్ విఫలమైంది ({ $reason }); వివరాలు: { $output }

journal.cli.transcribe.owner.running = మీ జర్నల్ నడుస్తోంది, రికార్డింగ్‌లను తానే ట్రాన్స్క్రిప్ట్ చేస్తుంది. బదులుగా '{ $import }' ద్వారా రికార్డింగ్‌ను తీసుకురండి.

journal.cli.transcribe.owner.stopped = మీ జర్నల్ నడవడం లేదు. '{ $up }' ద్వారా స్టార్ట్ చేయండి, తర్వాత '{ $import }' ద్వారా రికార్డింగ్‌ను తీసుకురండి; మీ జర్నల్ దాన్ని ట్రాన్స్క్రిప్ట్ చేస్తుంది.

journal.cli.transcribe.summary = ప్రాసెస్ చేసినవి: { $processed }, దాటవేసినవి: { $skipped } (ఇప్పటికే ట్రాన్స్క్రిప్ట్ అయ్యాయి)

journal.cli.transcribe.summary.deferred = ప్రాసెస్: { $processed }, దాటినవి: { $skipped } (ఇప్పటికే ట్రాన్స్క్రిప్ట్ అయ్యాయి), వాయిదా: { $deferred } (ప్రొవైడర్ సిద్ధం కాలేదు, మళ్ళీ ప్రయత్నిస్తుంది)

journal.cli.transcribe.summary.deferred.failed = ప్రాసెస్: { $processed }, దాటినవి: { $skipped } (ఇప్పటికే ట్రాన్స్క్రిప్ట్ అయ్యాయి), వాయిదా: { $deferred } (ప్రొవైడర్ సిద్ధంగా లేదు, మళ్ళీ ప్రయత్నిస్తుంది), విఫలం: { $failed }

journal.cli.transcribe.summary.failed = ప్రాసెస్ చేసినవి: { $processed }, దాటవేసినవి: { $skipped } (ఇప్పటికే ట్రాన్స్క్రిప్ట్ అయ్యాయి), విఫలమైనవి: { $failed }

journal.cli.transcribe.feed.failure = మాట్లాడిన వారి అభ్యర్థి పూల్ ఫీడ్ { $path } కోసం విఫలమైంది: { $detail }

journal.cli.transcribe.feed.parse = ట్రాన్స్క్రిప్ట్ పార్స్ చేయలేకపోయింది: { $detail }

journal.cli.transcribe.feed.pool.lock = అభ్యర్థి పూల్ లాక్ విఫలమైంది: { $detail }

journal.cli.transcribe.feed.pool.read = అభ్యర్థి పూల్ చదవడం విఫలమైంది: { $detail }

journal.cli.transcribe.feed.pool.width = అభ్యర్థి పూల్ సెంట్రాయిడ్ డైమెన్షన్ సరిపోలేదు

journal.cli.transcribe.feed.pool.write = అభ్యర్థి పూల్ రాయడం విఫలమైంది: { $detail }

journal.cli.transcribe.feed.read = ట్రాన్స్క్రిప్ట్ చదవలేకపోయింది: { $detail }

journal.cli.transcribe.feed.unreadable = పూర్తయిన ట్రాన్స్క్రిప్ట్ లేదా ఎంబెడ్డింగ్‌లు చదవలేకపోయాయి

journal.cli.transcribe.audio.directory = ఆడియో ఫైల్ సెగ్మెంట్ డైరెక్టరీలో ({ $pattern }) ఉండాలి; పై డైరెక్టరీ: { $parent }

journal.cli.transcribe.audio.format = మద్దతు లేని ఆడియో ఫార్మాట్: { $extension }. మద్దతు ఉన్న ఫార్మాట్‌లు: { $formats }

journal.cli.transcribe.audio.missing = ఆడియో ఫైల్ దొరకలేదు.{ $line_break }  చూసిన పూర్తి పాత్: { $absolute }{ $line_break }  జర్నల్‌కు సాపేక్షంగా చూసిన పాత్: { $relative }

journal.cli.transcribe.backend.choice = ఆర్గ్యుమెంట్ { $backend_flag }: చెల్లని ఎంపిక: '{ $backend }' ({ $choices } నుండి ఎంచుకోండి)

journal.cli.transcribe.backend.duplicate = ఆర్గ్యుమెంట్ { $backend_flag }: ఒకసారి మాత్రమే పేర్కొనవచ్చు

journal.cli.transcribe.claim.input.cancelled = ప్రాసెస్ ఇన్‌పుట్ ధృవీకరణ రద్దు అయింది

journal.cli.transcribe.claim.input.changed.commit = ప్రాసెస్ ఇన్‌పుట్ ప్రచురణకు ముందు మారింది

journal.cli.transcribe.claim.input.changed.open = ప్రాసెస్ ఇన్‌పుట్ తెరుస్తుండగా మారింది

journal.cli.transcribe.claim.input.changed.read = ప్రాసెస్ ఇన్‌పుట్ చదువుతుండగా మారింది

journal.cli.transcribe.claim.input.no.attempt = ఇన్‌పుట్‌కు అవుట్‌పుట్ ప్రయత్నం లేదు

journal.cli.transcribe.claim.input.not.file = ప్రాసెస్ ఇన్‌పుట్ సాధారణ ఫైల్ కాదు

journal.cli.transcribe.claim.lock.invalid = చెల్లని నిలిచి ఉండే లాక్ ఎంట్రీ { $name }

journal.cli.transcribe.claim.lock.missing = నిలిచి ఉండే లాక్ పై డైరెక్టరీ లేదు: { $path }

journal.cli.transcribe.claim.lock.mode = నిలిచి ఉండే లాక్ ఎంట్రీ మోడ్ { $mode }, 600 ఉండాలి: { $path }

journal.cli.transcribe.claim.lock.namespace = లాక్ తీసుకునే సమయంలో నిలిచి ఉండే లాక్ ఎంట్రీ మారింది: { $path }

journal.cli.transcribe.claim.lock.parent.changed = నిలిచి ఉండే లాక్ తీసుకుంటుండగా దాని పై డైరెక్టరీ మారింది: { $path }

journal.cli.transcribe.claim.parent.missing = పై డైరెక్టరీ లేదు

journal.cli.transcribe.claim.root.absent = జర్నల్ రూట్ లేదు

journal.cli.transcribe.claim.root.absolute = జర్నల్ రూట్ పాత్ తప్పనిసరిగా అబ్సల్యూట్ పాత్ అయి ఉండాలి

journal.cli.transcribe.claim.root.ancestor = క్యానానికల్ జర్నల్ రూట్ పై డైరెక్టరీలలో ఒకటి UTF-8లో లేదు

journal.cli.transcribe.claim.root.canonical.absolute = క్యానానికల్ జర్నల్ రూట్ అబ్సల్యూట్ పాత్ కాదు

journal.cli.transcribe.claim.root.changed = జర్నల్ మూలాన్ని పొందుతున్న సమయంలో అది మారింది

journal.cli.transcribe.claim.root.component = క్యానానికల్ జర్నల్ రూట్‌కు చివరి కాంపోనెంట్ లేదు

journal.cli.transcribe.claim.root.directory = జర్నల్ రూట్ డైరెక్టరీ కాదు

journal.cli.transcribe.claim.root.invalid = చెల్లని జర్నల్ రూట్ { $path }: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = మద్దతు లేని జర్నల్ రూట్ { $path }: { $detail }

journal.cli.transcribe.claim.segment.not.covered = ఈ అవుట్‌పుట్ ప్రయత్నాలు సెగ్మెంట్‌కు వర్తించవు

journal.cli.transcribe.claim.target.name = లాక్ టార్గెట్ పేరు లేదు

journal.cli.transcribe.error.asset.absent = { $asset } మోడల్ అసెట్ ఖాళీ కానిది దొరకలేదు; వెతికిన చోటులు: { $paths }

journal.cli.transcribe.error.asset.digest = { $path }లోని మోడల్ అసెట్ { $asset }: { $code_sha256 } { $actual }; ఉండాల్సింది { $expected }

journal.cli.transcribe.error.asset.executable = ప్రస్తుత ఎగ్జిక్యూటబుల్ నిర్ణయించలేకపోయింది: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } ఖాళీ కాని మోడల్ అసెట్ { $asset } అందించదు

journal.cli.transcribe.error.audio.budget = { $path }లో డీకోడ్ చేసిన నమూనాలు { $limit } పరిమితిని దాటాయి

journal.cli.transcribe.error.audio.corrupt = పాడైన ఆడియో ఇన్‌పుట్ { $path }: { $detail }

journal.cli.transcribe.error.audio.empty = ఆడియో ఇన్‌పుట్ ఖాళీగా ఉంది: { $path }

journal.cli.transcribe.error.audio.ffmpeg = { $code_ffmpeg } లోపం, { $path } కోసం: { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
    [one] { $flushed ->
        [one] { $path }: { $iterations } ఇటరేషన్ తర్వాత కూడా రీశాంప్లర్ బఫర్ ఖాళీ కాలేదు ({ $flushed } నమూనా వచ్చింది; { $remaining } ఇంకా బఫర్‌లో)
        *[other] { $path }: { $iterations } ఇటరేషన్ తర్వాత కూడా రీశాంప్లర్ బఫర్ ఖాళీ కాలేదు ({ $flushed } నమూనాలు వచ్చాయి; { $remaining } ఇంకా బఫర్‌లో)
    }
    *[other] { $flushed ->
        [one] { $path }: { $iterations } ఇటరేషన్ల తర్వాత కూడా రీశాంప్లర్ బఫర్ ఖాళీ కాలేదు ({ $flushed } నమూనా వచ్చింది; { $remaining } ఇంకా బఫర్‌లో)
        *[other] { $path }: { $iterations } ఇటరేషన్ల తర్వాత కూడా రీశాంప్లర్ బఫర్ ఖాళీ కాలేదు ({ $flushed } నమూనాలు వచ్చాయి; { $remaining } ఇంకా బఫర్‌లో)
    }
}

journal.cli.transcribe.error.audio.io = { $code_i_o } లోపం, { $path } కోసం: { $error }

journal.cli.transcribe.error.audio.sample.rate = చెల్లని { $code_wav } నమూనా రేటు: { $rate }

journal.cli.transcribe.error.audio.samples = { $path } నుండి ఆడియో నమూనాలు ఏవీ డీకోడ్ కాలేదు

journal.cli.transcribe.error.audio.sidecar.create = { $code_f32le } sidecar { $path } సృష్టించలేకపోయింది: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = { $code_f32le } sidecar { $path }ను డిస్కుకు సింక్ చేయలేకపోయింది: { $error }

journal.cli.transcribe.error.audio.sidecar.write = { $code_f32le } sidecar { $path } రాయలేకపోయింది: { $error }

journal.cli.transcribe.error.audio.stream = { $path } లో ఆడియో ప్రవాహం లేదు

journal.cli.transcribe.error.audio.wav.size = { $samples ->
    [one] { $riff_u32 } ఫీల్డ్‌కు WAV డేటా చాలా పెద్దది: { $samples } నమూనా
   *[other] { $riff_u32 } ఫీల్డ్‌కు WAV డేటా చాలా పెద్దది: { $samples } నమూనాలు
}

journal.cli.transcribe.error.backend.memory = పనికివచ్చే { $code_stt } backend లేదు (అందుబాటులో ఉన్న మెమరీ: { $available }, లోకల్ కనిష్ఠం: { $floor })

journal.cli.transcribe.error.backend.platform = ఈ హోస్ట్ ప్లాట్‌ఫారమ్‌లో { $code_stt } backend అందుబాటులో లేదు: { $backend }

journal.cli.transcribe.error.cancelled = ఎంబెడ్ చేసిన ట్రాన్స్క్రిప్ట్ ప్రచురణకు ముందు రద్దు అయింది

journal.cli.transcribe.error.claim = { $path }ను ట్రాన్స్క్రిప్ట్ చేయడానికి ప్రత్యేక హక్కు పొందలేకపోయింది: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = కాన్ఫిడెన్షియల్ ఆడియో నిర్వహణ డిసేబుల్ అయి ఉంది

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = కాన్ఫిడెన్షియల్ లేన్ { $code_stt } backend { $backend } ను అడ్డుకుంటుంది; ముడి ఆడియో లోకల్‌గా ఉండాలి

journal.cli.transcribe.error.confidential.failure = కాన్ఫిడెన్షియల్ ట్రాన్స్క్రిప్ట్ { $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = హోస్ట్ చేసిన { $code_stt } { $code_http } { $status } ఇచ్చింది

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = హోస్ట్ చేసిన { $code_stt } { $code_http } 401 ఇచ్చింది

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = కాన్ఫిడెన్షియల్ ప్రాసెసింగ్ ప్రవేశ తనిఖీ విఫలమైంది

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = కాన్ఫిడెన్షియల్ అటెస్టేషన్ ఛానెల్ సిద్ధంగా లేదు

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = కాన్ఫిడెన్షియల్ endpointకు క్రెడెన్షియల్స్ లేవు

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = కాన్ఫిడెన్షియల్ లేన్‌కు కాన్ఫిడెన్షియల్ { $code_byo } endpoint లేదు

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = కాన్ఫిడెన్షియల్ లేన్ ఇక యాక్టివ్ కాదు

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = ఒక పదం ఎంట్రీ ఖాళీగా ఉంది

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = ఒక పదం ఎంట్రీకి అవసరమైన కీ లేదు

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = ఒక పదం ఎంట్రీకి `end` లేదు

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = ఒక పదం ఎంట్రీకి `start` లేదు

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = ఒక పదం ఎంట్రీకి `word` లేదు

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = ఒక పదం ఎంట్రీ ఆబ్జెక్ట్ కాదు

journal.cli.transcribe.error.confidential.word.contract = హోస్ట్ చేసిన { $code_stt } జవాబు వివరమైన { $code_json } ఆకృతికి సరిపోలలేదు: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = రెస్పాన్స్‌లో పదాల అర్రే లేదు

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = జవాబులో వచనం ఉంది, కానీ ఒక్కో పదానికి టైమింగ్‌లు లేవు

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = రెస్పాన్స్ ఆబ్జెక్ట్ కాదు

journal.cli.transcribe.error.confidential.word.response.was.not.json = రెస్పాన్స్ { $code_json } కాదు

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = పదంలోని `{ $key }` ఫైనైట్ సంఖ్య కాదు (దొరికింది: { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = సహాయకం ఇచ్చిన { $code_json } ఆబ్జెక్ట్ కాదు

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = సహాయకం రెస్పాన్స్‌లో చెల్లని { $key } ఉంది

journal.cli.transcribe.error.coreml.helper.response.missing.key = సహాయకం రెస్పాన్స్‌లో { $key } లేదు

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = సహాయకం రెస్పాన్స్‌లో { $code_token_timings } లేదు

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = సహాయకం టోకెన్ టైమింగ్‌లు లేకుండా ట్రాన్స్క్రిప్ట్ వచనం ఇచ్చింది

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = సహాయకం ఇచ్చిన టోకెన్ టైమింగ్‌ల నుంచి పదాలేవీ రాలేదు

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = సహాయకం వెర్షన్ { $code_json } ఆబ్జెక్ట్ కాదు

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = సహాయకం వెర్షన్ రెస్పాన్స్‌లో { $field } లేదు

journal.cli.transcribe.error.coreml.missing.stderr.pipe = { $code_stderr } పైప్ లేదు

journal.cli.transcribe.error.coreml.missing.stdout.pipe = { $code_stdout } పైప్ లేదు

journal.cli.transcribe.error.coreml.name.reader.panicked = { $name } రీడర్ పానిక్ అయింది

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = { $code_parakeet } { $code_coreml } మోడల్ ఇంకా ఇన్‌స్టాల్ కాలేదు: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = { $code_parakeet } సహాయకం { $status } తో ఎగ్జిట్ అయింది

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = { $code_parakeet } సహాయకం లేదు: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = { $code_parakeet } సహాయకం ఫైల్ కాదు: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = { $code_parakeet } సహాయకం ఎగ్జిక్యూటబుల్ కాదు: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = { $code_parakeet } సహాయకం టైమ్‌అవుట్ అయింది

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = { $code_parakeet } సహాయకం { $seconds } సె తర్వాత టైమ్‌అవుట్ అయింది

journal.cli.transcribe.error.coreml.publication.busy = { $code_parakeet } { $code_coreml } ప్రచురణ లాక్ బిజీగా ఉంది

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = టోకెన్ టైమింగ్ ఆబ్జెక్ట్ అయి ఉండాలి

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = పరికరం వీటిలో ఒకటి అయి ఉండాలి: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } కు linux మరియు windows లో మాత్రమే మద్దతు ఉంది

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = { $code_parakeet } సహాయకం ఇంకా సిద్ధంగా లేదు.

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = జవాబులో వచనం ఉంది, కానీ ఒక్కో పదానికి టైమింగ్‌లు లేవు

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = పదం టైమింగ్‌లో చెల్లని సంఖ్యా విలువ ఉంది

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = పదం టైమింగ్ వచనం ఖాళీగా ఉంది

journal.cli.transcribe.error.input.inspect = ఇన్‌పుట్ { $path } పరిశీలించలేకపోయింది: { $detail }

journal.cli.transcribe.error.orphan = అనాథ { $code_npz } { $path } తీసివేయలేకపోయింది: { $detail }

journal.cli.transcribe.error.payload.parent = ట్రాన్స్క్రిప్ట్ గమ్యానికి పై డైరెక్టరీ లేదు

journal.cli.transcribe.error.process.admission = హోస్ట్ చేసిన లాంచ్ అంగీకారం విఫలమైంది: { $reason }

journal.cli.transcribe.error.process.capability = హోస్ట్ సామర్థ్యం అందుబాటులో లేదు: { $needed }

journal.cli.transcribe.error.process.command = ఖాళీ కమాండ్‌ను ప్రారంభించలేరు

journal.cli.transcribe.error.process.confirm = pid { $pid } కోసం స్పాన్ తర్వాత నిర్ధారణ విఫలమైంది: { $error }

journal.cli.transcribe.error.process.explicit = ఈ ప్రారంభ అధికారాన్ని నిర్వహణ లేనిదిగా స్పష్టంగా ప్రకటించలేదు

journal.cli.transcribe.error.process.identity = ప్రారంభించిన pid { $pid }కు స్టార్ట్ సమయంతో ముడిపడిన గుర్తింపును పొందలేకపోయింది

journal.cli.transcribe.error.process.log = ఆపరేషన్ లాగ్ సిద్ధం చేయలేకపోయింది: { $error }

journal.cli.transcribe.error.process.output = చైల్డ్ ప్రాసెస్ అవుట్‌పుట్ అందుబాటులో లేదు

journal.cli.transcribe.error.process.spawn = చైల్డ్ ప్రాసెస్‌ను ప్రారంభించలేకపోయింది: { $error }

journal.cli.transcribe.error.process.terminate = చైల్డ్ ప్రాసెస్‌ను ఆపలేకపోయింది: { $error }

journal.cli.transcribe.error.process.unowned.reason = { $code_explicitlyunowned } కారణం ఖాళీ కాకూడదు

journal.cli.transcribe.error.speaker.analysis = మాట్లాడిన వారిని విశ్లేషించడం విఫలమైంది: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = పూర్తి ట్రాన్స్క్రిప్ట్ మాటకు చెల్లిన { $field } లేదు

journal.cli.transcribe.error.terminal.payload = తుది పేలోడ్ సిద్ధం చేయలేకపోయింది: { $detail }

journal.cli.transcribe.error.terminal.payload.path = తుది పేలోడ్ { $path } సిద్ధం చేయడం లేదా తీసివేయడం సాధ్యం కాలేదు: { $detail }

journal.cli.transcribe.error.terminal.request = తుది ఫలితాన్ని రాయాలనే అభ్యర్థనను సీరియలైజ్ చేయలేకపోయింది: { $detail }

journal.cli.transcribe.error.transcript.payload = ట్రాన్స్క్రిప్ట్ పేలోడ్ సిద్ధం చేయలేకపోయింది: { $detail }

journal.cli.transcribe.error.transcript.payload.path = ట్రాన్స్క్రిప్ట్ పేలోడ్ { $path } సిద్ధం చేయలేకపోయింది లేదా తీసివేయలేకపోయింది: { $detail }

journal.cli.transcribe.error.transcript.request = ట్రాన్స్క్రిప్ట్ రైటర్ అభ్యర్థన సీరియలైజ్ చేయలేకపోయింది: { $detail }

journal.cli.transcribe.error.vad.contract.exit = { $code_vad } సహాయకం ఒప్పంద లోపం (ఎగ్జిట్ { $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = { $code_vad } సహాయకం ఒప్పంద లోపం (ఎగ్జిట్ { $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = { $code_vad } సహాయకం ఒప్పంద లోపం (ఎగ్జిట్ కోడ్ లేదు): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = { $code_vad } సహాయకం ఒప్పంద లోపం (ఎగ్జిట్ కోడ్ లేదు): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = { $code_vad } ఇన్‌పుట్ డైరెక్టరీ తయారు చేయలేకపోయింది: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = { $code_vad } ఇన్‌పుట్ డైరెక్టరీ తీసివేయలేకపోయింది: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = { $code_vad } ఇన్‌పుట్ డైరెక్టరీ తీసివేయలేకపోయింది: ఇన్‌పుట్ వాడుకలో ఉంది

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = { $code_vad } అభ్యర్థన పంపలేకపోయింది: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = { $code_vad } అభ్యర్థన సీరియలైజ్ చేయలేకపోయింది: { $error }

journal.cli.transcribe.error.vad.error.empty = { $code_vad } లోపం రెస్పాన్స్ ఖాళీగా ఉంది

journal.cli.transcribe.error.vad.error.many = { $code_vad } లోపం రెస్పాన్స్‌లో ఒక పంక్తి కంటే ఎక్కువ ఉంది

journal.cli.transcribe.error.vad.error.utf8 = { $code_vad } లోపం రెస్పాన్స్ { $code_utf_8 } కాదు: { $error }

journal.cli.transcribe.error.vad.helper = { $code_vad } సహాయకం { $reason } (ఎగ్జిట్ { $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = { $code_vad } సహాయకం { $path } లాంచ్ చేయలేకపోయింది: { $detail }

journal.cli.transcribe.error.vad.response.empty = { $code_vad } రెస్పాన్స్ ఖాళీగా ఉంది

journal.cli.transcribe.error.vad.response.many = { $code_vad } రెస్పాన్స్‌లో ఒక పంక్తి కంటే ఎక్కువ ఉంది

journal.cli.transcribe.error.vad.response.utf8 = { $code_vad } రెస్పాన్స్ { $code_utf_8 } కాదు: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = { $code_vad } లోపం రెస్పాన్స్‌లో స్కీమా, కారణం, లేదా వివరం లేదు

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = { $code_vad } లోపం రెస్పాన్స్ ఆబ్జెక్ట్ అయి ఉండాలి

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = { $code_vad } లోపం రెస్పాన్స్ దాని స్కీమాను ఉల్లంఘిస్తుంది

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = { $code_vad } లోపం రెస్పాన్స్ { $code_json } కాదు: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = { $code_vad } సహాయకం { $code_stdin } అందుబాటులో లేదు

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = { $code_vad } సహాయకం ఎగ్జిట్ కోడ్ లేకుండా ఆగింది

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = { $code_vad } రెస్పాన్స్‌లో తెలియని స్కీమా ఉంది

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = { $code_vad } రెస్పాన్స్‌లో బూలియన్ { $code_has_speech } లేదు

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = { $code_vad } రెస్పాన్స్‌లో ఖాళీ కాని { $field } లేదు

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = { $code_vad } రెస్పాన్స్‌లో ఋణాత్మకం కాని ఫైనైట్ { $field } లేదు

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = { $code_vad } జవాబులో మాటల సెగ్మెంట్‌ల అర్రే లేదు

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = { $code_vad } రెస్పాన్స్ ఆబ్జెక్ట్ అయి ఉండాలి

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = { $code_vad } రెస్పాన్స్ { $code_json } కాదు: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = { $code_vad } మాట ఎంట్రీ మొదలుకు ముందే అయిపోతుంది

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = { $code_vad } మాట ఎంట్రీలో చెల్లుబాటు అయ్యే { $field } నమూనా ఇండెక్స్ లేదు

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = { $code_vad } మాట ఎంట్రీ ఆబ్జెక్ట్ అయి ఉండాలి

journal.cli.transcribe.error.vad.wait.failed = { $code_vad } సహాయకం కోసం వేచి ఉండలేకపోయింది: { $detail }

journal.cli.transcribe.error.vad.write = { $code_vad } ఇన్‌పుట్ రాయలేకపోయింది: { $detail }

journal.cli.transcribe.error.voice.wait = మీ గొంతును మాత్రమే ట్రాన్స్క్రిప్ట్ చేసే పని వేచి ఉంది: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = గడువు లోపు పరిమితులతో నడిచే సహాయకాన్ని అనుమతించలేకపోయింది

journal.cli.transcribe.error.windows.blocked = { $detail }; మునుపటి సహాయకం క్లీనప్ అంగీకారాన్ని అడ్డుకుంటుంది: { $blockers }

journal.cli.transcribe.error.windows.cancelled = పరిమితులతో నడిచే సహాయకం రద్దు అయింది

journal.cli.transcribe.error.windows.cleanup = { $detail }; ఫలితం ఇచ్చే సమయానికి క్లీనప్ పూర్తి కాలేదు: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }; ఫలితం ఇచ్చే సమయానికి క్లీనప్ పూర్తి కాలేదు: { $cleanup }; ముందు సహాయకం క్లీనప్ వల్ల అనుమతి లేదు: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = పరిమితులతో నడిచే సహాయకం క్లీనప్‌కు లాక్ బిజీగా ఉంది

journal.cli.transcribe.error.windows.cleanup.pending = ముందు పరిమితులతో నడిచిన సహాయకం క్లీనప్ వల్ల అనుమతి లేదు

journal.cli.transcribe.error.windows.current.directory.not.directory = పరిమిత సహాయకం ప్రస్తుత డైరెక్టరీ డైరెక్టరీ కాదు

journal.cli.transcribe.error.windows.current.directory.outside.package = పరిమిత సహాయకం ప్రస్తుత డైరెక్టరీ దాని ప్యాకేజీ రూట్ బయట ఉంది

journal.cli.transcribe.error.windows.current.directory.unavailable = పరిమిత సహాయకం ప్రస్తుత డైరెక్టరీ క్యానానికల్ పాత్ పొందలేకపోయింది

journal.cli.transcribe.error.windows.deadline.exceeded = పరిమిత సహాయకం గడువుకు ముందు పూర్తి కాలేదు

journal.cli.transcribe.error.windows.executable.not.file = పరిమిత సహాయకం ఎగ్జిక్యూటబుల్ సాధారణ ఫైల్ కాదు

journal.cli.transcribe.error.windows.executable.outside.package = పరిమిత సహాయకం ఎగ్జిక్యూటబుల్ దాని ప్యాకేజీ రూట్ బయట ఉంది

journal.cli.transcribe.error.windows.executable.unavailable = పరిమిత సహాయకం ఎగ్జిక్యూటబుల్ క్యానానికల్ పాత్ పొందలేకపోయింది

journal.cli.transcribe.error.windows.input.limit.exceeded = పరిమిత సహాయకం ఇన్‌పుట్ ప్రకటించిన బైట్ పరిమితిని మించింది

journal.cli.transcribe.error.windows.input.write.failed = పరిమిత సహాయకం ఇన్‌పుట్ రాయలేకపోయింది

journal.cli.transcribe.error.windows.io.worker.start.failed = పరిమిత సహాయకం { $stream } { $code_i_o } వర్కర్ స్టార్ట్ కాలేకపోయింది

journal.cli.transcribe.error.windows.job.not.quiescent = పరిమిత సహాయకం ముగిసింది; Jobలో ప్రాసెస్‌లన్నీ ఆగాయో నిర్ధారణ కాలేదు

journal.cli.transcribe.error.windows.launch.failed = పరిమిత సహాయకం విఫలమైంది; నిర్వహించే చైల్డ్ ప్రాసెస్ గుర్తింపు ఇంకా రాలేదు

journal.cli.transcribe.error.windows.launch.finalization.failed = స్థానిక లాంచ్ ముగింపు విఫలమైంది: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = పరిమిత సహాయకం ఎన్విరాన్మెంట్‌లో ఖాళీ కాని { $code_systemroot } ఉండాలి

journal.cli.transcribe.error.windows.output.limit.exceeded = పరిమిత సహాయకం { $stream } అవుట్‌పుట్ ప్రకటించిన బైట్ పరిమితిని మించింది

journal.cli.transcribe.error.windows.output.read.failed = పరిమిత సహాయకం { $stream } అవుట్‌పుట్ చదవలేకపోయింది

journal.cli.transcribe.error.windows.package.root.unavailable = పరిమిత సహాయకం ప్యాకేజీ రూట్ క్యానానికల్ పాత్ పొందలేకపోయింది

journal.cli.transcribe.error.windows.path.environment.refused = పరిమిత సహాయకం ఎన్విరాన్మెంట్‌లో { $code_path } ఉండకూడదు

journal.cli.transcribe.error.windows.path.not.representable = పరిమిత సహాయకం పాత్‌ను నిర్వహించే Windows కమాండ్‌లో చూపలేం

journal.cli.transcribe.error.windows.process.observation.failed = పరిమిత సహాయకం ప్రాసెస్ పరిశీలన విఫలమైంది

journal.cli.transcribe.error.windows.zero.limit = పరిమిత సహాయకం { $stream } బైట్ పరిమితి సున్నా కాకూడదు

journal.cli.transcribe.error.windows.zero.timeout = పరిమిత సహాయకం టైమ్‌అవుట్ సున్నా కాకూడదు

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } ఒక రోజు సమయ పరిధిలో లేదు

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } షేప్‌తో సరిపోలేదు

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } చాలా పెద్దది

journal.cli.transcribe.error.writer.cancelled = ట్రాన్స్క్రిప్ట్ ప్రచురణ అంగీకారానికి ముందు రద్దు అయింది

journal.cli.transcribe.error.writer.destination = గమ్యం ఇప్పటికే ఉంది: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } { $code_float32_le } అయి ఉండాలి

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = duration, noisy రెండింటినీ కలిపి ఇవ్వాలి

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = { $code_durations_s } సంఖ్య షేప్‌తో సరిపోలేదు

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } ఫైనైట్ { $code_f32 } విలువలు అయి ఉండాలి

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = ఎన్‌కోడర్ ఖాళీ కాకూడదు

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } బూలియన్ అయి ఉండాలి

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } ఫైనైట్ సంఖ్య అయి ఉండాలి

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } స్ట్రింగ్ అయి ఉండాలి

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } అర్రే అయి ఉండాలి

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } పూర్ణాంకం అయి ఉండాలి

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } అన్‌సైన్డ్ పూర్ణాంకం అయి ఉండాలి

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = హెడర్ సంఖ్యలు ఫైనైట్ అయి ఉండాలి

journal.cli.transcribe.error.writer.id.range = id { $code_1_i32_max } లో ఉండాలి

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = చెల్లని { $code_f32 } పేలోడ్ చంక్

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path }, { $code_npz_path } ఒకే డైరెక్టరీలో ఉండాలి; బేస్ పేరు ఒకటే అయి ఉండాలి

journal.cli.transcribe.error.writer.missing.required.field.key = తప్పనిసరి ఫీల్డ్ { $key } లేదు

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_s } తప్పనిసరి, { $code_noisy_rms } ఉన్నప్పుడు

journal.cli.transcribe.error.writer.npz.cancelled = రద్దు అయింది

journal.cli.transcribe.error.writer.npz.count = { $code_npz } లో ఊహించని అంశాల సంఖ్య ఉంది

journal.cli.transcribe.error.writer.npz.members = { $code_npz } అంశాలు ట్రాన్స్క్రిప్ట్ sidecar ఒప్పందంతో సరిపోలేదు

journal.cli.transcribe.error.writer.npz.missing = { $code_npz } అంశం { $name } లేదు

journal.cli.transcribe.error.writer.npz.parent = npz గమ్యానికి పై డైరెక్టరీ లేదు

journal.cli.transcribe.error.writer.npz.readback = { $code_npz }లోని { $name } రాసిన విలువతో మళ్ళీ చదివిన విలువ సరిపోలలేదు

journal.cli.transcribe.error.writer.output.path.has.no.parent = అవుట్‌పుట్ పాత్‌కు పై డైరెక్టరీ లేదు

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = అవుట్‌పుట్ పాత్‌లు ఖాళీ కాకూడదు

journal.cli.transcribe.error.writer.payload.finite = ఎంబెడ్డింగ్ పేలోడ్‌లో వరుస { $row }, కాలమ్ { $column } వద్ద ఫైనైట్ కాని విలువ ఉంది

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } { $code_raw_f32le_row_major_v1 } అయి ఉండాలి

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = పేలోడ్ పరిమాణం { $code_byte_count } తో సరిపోలేదు

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = మునుపటి jsonl స్నాప్‌షాట్ లేదు

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = మునుపటి npz స్నాప్‌షాట్ లేదు

journal.cli.transcribe.error.writer.prior.restore.refused = మునుపటి స్థితిని రీస్టోర్ చేయడం నిరాకరించబడింది

journal.cli.transcribe.error.writer.private.stage.is.missing = ప్రైవేట్ స్టేజ్ లేదు

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = ప్రైవేట్ ట్రాన్స్క్రిప్ట్ కాపీ స్టేజ్ చేయబడిన ఫైల్‌తో సరిపోలేదు

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = ప్రైవేట్ ట్రాన్స్క్రిప్ట్ jsonl లేదు

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = రౌండ్ చేసిన హెడర్ సంఖ్యను { $code_json }లో చూపలేం

journal.cli.transcribe.error.writer.schema = తెలియని స్కీమా: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } ఆబ్జెక్ట్ అయి ఉండాలి

journal.cli.transcribe.error.writer.shape.byte.count.overflows = షేప్ బైట్ సంఖ్య ఓవర్‌ఫ్లో అవుతుంది

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = షేప్ { $code_row_count_256 } అయి ఉండాలి

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = షేప్ వరుస సంఖ్య చాలా పెద్దది

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence } ఉంటే { $code_speaker_evidence_multi_fraction } తప్పనిసరి

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence } ఉంటే { $code_speaker_evidence_version } తప్పనిసరి

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker స్ట్రింగ్, పూర్ణాంకం లేదా null అయి ఉండాలి; ఇవ్వకపోయినా సరే

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_speech_loud_windows } తప్పనిసరి, { $code_loud_windows } ధనాత్మకం అయినప్పుడు

journal.cli.transcribe.error.writer.stage.path.already.exists = స్టేజ్ పాత్ ఇప్పటికే ఉంది

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = స్టేజ్ పాత్ సింలింక్

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = స్టేజ్ పాత్ ప్రైవేట్ డైరెక్టరీ కాదు

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = పాతబడిన npz unlink నిరాకరించబడింది

journal.cli.transcribe.error.writer.statement = మాట { $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = మాట { $index } id { $id } నకలు

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = మాట ID ట్రాన్స్క్రిప్ట్ మాట ID కాదు

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = మాట ID { $code_i32 } పరిధిలో లేదు

journal.cli.transcribe.error.writer.statement.id.missing = మాట { $index } లో id లేదు

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = { $code_statement_ids } సంఖ్య షేప్‌తో సరిపోలేదు

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = మాట ID‌లు ప్రత్యేకంగా ఉండాలి

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = మాట వచనం ట్రిమ్ చేసిన పొడవు కంటే ముందే అయిపోయింది

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = మాట వచనం చెల్లుబాటు అయ్యే { $code_utf_8 } కాదు

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = వచనం ఖాళీ కాని స్ట్రింగ్ అయి ఉండాలి

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } ఋణాత్మకం కాకూడదు

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } ఉంటే true అయి ఉండాలి

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = ఊహించిన వెర్షన్ { $expected }, వచ్చింది { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = { $field } లేదు

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } ఫైనైట్ అయి ఉండాలి

journal.cli.transcribe.error.writer.turn.invalid = చెల్లని { $code_speaker_turn_evidence }: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = పరిధి { $index } { $code_end_s } { $end_s } విలువ { $code_audio_duration_s } { $audio_duration_s } కంటే ఎక్కువ

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = పరిధి { $index } లో ఊహించని కీలు ఉన్నాయి

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = పరిధి { $index } ఖచ్చితమైన నకలు

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = పరిధి { $index } విలోమం: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = పరిధి { $index } ఆబ్జెక్ట్ అయి ఉండాలి

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = పరిధి { $index } { $code_start_s } ఋణాత్మకం కాకూడదు

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = పరిధులు అర్రే అయి ఉండాలి

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = పరిధులు క్రమంలో ఉండాలి: పరిధి { $index } క్రమం తప్పింది

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = మాట్లాడిన వారి వంతుల ఆధారంలో ఊహించని కీలు ఉన్నాయి

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = మాట్లాడిన వారి వంతుల ఆధారం ఆబ్జెక్ట్ అయి ఉండాలి

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = వెర్షన్ స్ట్రింగ్ అయి ఉండాలి

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = సెంట్రల్ డైరెక్టరీ అదనపు ఫీల్డ్ { $extra_at } వద్ద: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = సెంట్రల్ హెడర్ { $central_header_start } వద్ద: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = సెంట్రల్ పేరు { $name_at } వద్ద: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = సెంట్రల్ డైరెక్టరీ నమోదు ఆర్కైవ్ ముగింపును దాటింది

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = సెంట్రల్ సిగ్నేచర్ { $central_header_start } వద్ద

journal.cli.transcribe.error.writer.zip.cp437.scalar = { $code_cp437 } స్కేలార్

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = ఫ్లాగ్ చేసిన పేరు { $code_utf_8 } కాదు

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = లోకల్ హెడర్ { $header_start } వద్ద: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = లోకల్ సిగ్నేచర్ { $header_start } వద్ద

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = సెంట్రల్ డైరెక్టరీ నమోదులు ZIP రీడర్ ఇండెక్స్‌తో సరిపోలలేదు

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = సెంట్రల్ డైరెక్టరీలోని ఒక అంశం ZIP ఇండెక్స్‌లో లేదు

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = ZIP ఇండెక్స్‌లో సెంట్రల్ డైరెక్టరీ స్థానం పునరావృతమైంది

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = unicode పాత్ ఎక్స్‌ట్రా crc సరిపోలేదు

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = unicode పాత్ ఎక్స్‌ట్రా { $code_utf_8 } కాదు

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = unicode పాత్ ఎక్స్‌ట్రా చాలా చిన్నది

journal.cli.transcribe.error.writer.zip.unproved = zip అంశం { $index } పేరు నిరూపితం కాలేదు: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = zip ఆర్కైవ్ చదవలేనిది: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = zipలో ఒకే పేరుతో రెండు అంశాలు ఉన్నాయి: { $name }

journal.cli.transcribe.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }మార్చుకోగల { $stt }, స్థానిక గొంతు విశ్లేషణతో ఆడియో ఫైల్‌లను ట్రాన్స్క్రిప్ట్ చేయండి{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }  { $input }            జర్నల్ సెగ్మెంట్‌లోని ఆడియో పాత్, ఉదా.{ $line_break }                        { $sample }{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }జర్నల్‌లో మిగిలిన ఆడియో సెగ్మెంట్‌లను{ $line_break }                        బ్యాచ్‌గా ట్రాన్స్క్రిప్ట్ చేయండి{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }మళ్ళీ ప్రాసెస్ చేసి పాత అవుట్‌పుట్‌లపై రాయండి{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        { $stt } backend (కాన్ఫిగ్‌కు బదులు;{ $line_break }                        వనరులను బట్టి ఆటో ఎంపికకు బదులు){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }వివరమైన అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }డీబగ్ లాగ్ ఎనేబుల్ చేయండి

journal.cli.transcribe.installation.capability.mismatch = జనరేషన్ సామర్థ్యం ప్రస్తుత ఇన్‌స్టాలేషన్‌తో సరిపోలేదు

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: మద్దతు లేని ప్లాట్‌ఫారమ్

journal.cli.transcribe.installation.grant.kind = ఊహించని జనరేషన్ అనుమతి రకం

journal.cli.transcribe.installation.grant.required = అథెంటికేట్ చేసిన జనరేషన్ అనుమతి లేదు, లేదా నకలు అయింది

journal.cli.transcribe.installation.helper.parent = { $helper }: ప్రస్తుత ఎగ్జిక్యూటబుల్‌కు పై డైరెక్టరీ లేదు

journal.cli.transcribe.installation.id.encoding = { $unicode } కాని జనరేషన్ ID

journal.cli.transcribe.installation.lock.kind = జనరేషన్ లాక్ సాధారణ ఫైల్ కాదు

journal.cli.transcribe.installation.metadata.malformed = ఆకృతి తప్పు జనరేషన్ మెటాడేటా

journal.cli.transcribe.installation.metadata.partial = పాక్షిక జనరేషన్ మెటాడేటా

journal.cli.transcribe.installation.metadata.required = జనరేషన్ మెటాడేటా లేదు

journal.cli.transcribe.installation.metadata.unverified = జనరేషన్ మెటాడేటాలో అథెంటికేట్ చేసిన లాంచ్ సామర్థ్యం లేదు

journal.cli.transcribe.installation.obsolete = వాడుకలో లేని { $windows } జనరేషన్ డిస్క్రిప్టర్ గుర్తు

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = జనరేషన్ లాంచ్ ప్రావెనెన్స్ ఈ రూట్‌తో సరిపోలేదు

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = { $unicode } కాని జనరేషన్ టోకెన్

journal.cli.transcribe.selection.conflict = { $all_flag }, { $input } పరస్పర విరుద్ధం

journal.cli.transcribe.selection.missing = { $input } లేదా { $all_flag } ఇవ్వండి

journal.cli.transcribe.sound.all.windows.failed = ధ్వని ట్యాగింగ్ అన్ని విశ్లేషణ విండోలకు విఫలమైంది: { $detail }

journal.cli.transcribe.sound.engine.absent = ced ఇంజిన్ ఇన్‌స్టాల్ కాలేదు

journal.cli.transcribe.sound.failed = ధ్వని ట్యాగింగ్ విఫలమైంది: { $error }

journal.cli.transcribe.sound.helper.executable = ced సహాయకం బైనరీ ఎగ్జిక్యూటబుల్ కాదు: { $path }

journal.cli.transcribe.sound.helper.io = ced సహాయకం I/O విఫలమైంది: { $detail }

journal.cli.transcribe.sound.helper.large = ced రెస్పాన్స్ 64 MiB మించింది

journal.cli.transcribe.sound.helper.missing = ced సహాయకం బైనరీ లేదు: { $path }

journal.cli.transcribe.sound.helper.parent = ప్రస్తుత ఎగ్జిక్యూటబుల్‌కు పేరెంట్ డైరెక్టరీ లేదు

journal.cli.transcribe.sound.helper.response = ced సహాయకం రెస్పాన్స్ చెల్లుబాటు అయ్యే JSON కాదు: { $detail }

journal.cli.transcribe.sound.helper.spawn = ced సహాయకం స్టార్ట్ కాలేకపోయింది: { $detail }

journal.cli.transcribe.sound.helper.unresolved = ced సహాయకాన్ని రిజల్వ్ చేయలేకపోయింది: { $detail }

journal.cli.transcribe.sound.helper.windows = CED కోసం Windows హోస్ట్ కాలర్ కావాలి

journal.cli.transcribe.sound.package.platform = మద్దతు లేని CED ప్లాట్‌ఫారమ్ { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = Windows CED ప్యాకేజీ ధృవీకరణకు Windows రన్‌టైమ్ కావాలి

journal.cli.transcribe.sound.prepare = ధ్వని ట్యాగింగ్ ఆడియోను సిద్ధం చేయలేకపోయింది: { $error }

journal.cli.transcribe.sound.probe.helper.unexpected = ced ప్రోబ్ సహాయకం ఊహించని రెస్పాన్స్ ఇచ్చింది: { $response }

journal.cli.transcribe.sound.probe.unexpected = ced ప్రోబ్ ఊహించని రెస్పాన్స్ ఇచ్చింది: { $response }

journal.cli.transcribe.sound.schema = ధ్వని ట్యాగింగ్ ఊహించని రెస్పాన్స్ స్కీమా ఇచ్చింది

journal.cli.transcribe.sound.unsupported = ధ్వని ట్యాగర్ డిసేబుల్ అయి ఉంది: ced అసెట్‌లకు { $os }/{ $arch } మీద మద్దతు లేదు

journal.cli.transcribe.sound.window.count = ధ్వని ట్యాగింగ్ ఊహించని విశ్లేషణ విండో సంఖ్య ఇచ్చింది

journal.cli.transcribe.sound.window.ok = ధ్వని ట్యాగింగ్ ఇచ్చిన విశ్లేషణ విండోలో { $field } ఫీల్డ్ లేదు

journal.cli.transcribe.sound.windows.launch = CED సహాయకం లాంచ్ విఫలమైంది: { $error }

journal.cli.transcribe.sound.windows.library = CED అభ్యర్థన లైబ్రరీ సంతకం చేసిన ప్యాకేజీతో సరిపోలేదు

journal.cli.transcribe.sound.windows.package.bin = నడుస్తున్న ఎగ్జిక్యూటబుల్ ప్యాకేజీ bin డైరెక్టరీలో లేదు

journal.cli.transcribe.sound.windows.package.member = సంతకం చేసిన CED యాప్ పేలోడ్ { $member } నిరాకరిస్తుంది: { $error }

journal.cli.transcribe.sound.windows.package.parent = నడుస్తున్న ఎగ్జిక్యూటబుల్‌ను ఉంచే డైరెక్టరీ లేదు

journal.cli.transcribe.sound.windows.package.root = ప్యాకేజీ bin డైరెక్టరీకి ప్యాకేజీ రూట్ లేదు

journal.cli.transcribe.sound.windows.probe = CED సహాయకం చెల్లని ప్రోబ్ రెస్పాన్స్ ఇచ్చింది

journal.cli.transcribe.sound.windows.root = { $variable } సెట్ కాలేదు

journal.cli.transcribe.sound.windows.signed = Windows CED కోసం సంతకం చేసిన ప్యాకేజీ సహాయకం, అది డిక్లేర్ చేసిన కమాండ్ కావాలి

journal.cli.transcribe.stage.confidential.cap = ఆడియో నిడివి { $seconds } సె; పంపాల్సినవి { $bytes } బైట్‌లు. కాన్ఫిడెన్షియల్ STT గరిష్ఠంగా { $limit } బైట్‌లు తీసుకుంటుంది.

journal.cli.transcribe.stage.confidential.verification.clear = కాన్ఫిడెన్షియల్ ట్రాన్స్క్రిప్ట్ ధృవీకరణ { $path } కోసం క్లియర్ కాలేదు: { $error }

journal.cli.transcribe.stage.confidential.verification.record = కాన్ఫిడెన్షియల్ ట్రాన్స్క్రిప్ట్ ధృవీకరణ { $path } కోసం నమోదు కాలేదు: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = గుర్తింపు దశకు డ్రాఫ్ట్ స్పూల్ లేదు

journal.cli.transcribe.stage.embedded.range.missing = జత అయిన వంతు పరిధి లేదు

journal.cli.transcribe.stage.embedded.scratch = అంతర్నిర్మిత ట్రాన్స్క్రిప్ట్‌కు తాత్కాలిక చోటు దొరకలేదు: { $error }

journal.cli.transcribe.stage.output.parent = ట్రాన్స్క్రిప్ట్ పాత్‌కు పై డైరెక్టరీ లేదు

journal.cli.transcribe.stage.owner.deleted.unrecorded = గొంతు ఫిల్టర్ తర్వాత అసలు రికార్డింగ్ తొలగించబడింది; తొలగింపు ఈవెంట్ నమోదు కాలేదు

journal.cli.transcribe.stage.owner.helper.outdated = మాట్లాడిన వారి విశ్లేషణ సహాయకం ఓవర్‌ల్యాప్ పరిధులు లేదా మాట్లాడిన వారి వంతుల కంటే ముందుది

journal.cli.transcribe.stage.owner.not.deleted = గొంతు ఫిల్టర్ చేసిన రికార్డింగ్ అసలు ఇప్పుడు తొలగించబడలేదు: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = "మాట్లాడిన వారు"లో గొంతును సేవ్ చేయండి, లేదా { $setting } ఆఫ్ చేయండి

journal.cli.transcribe.stage.owner.save.to.finish = ఈ ఫిల్టర్ చేసిన రికార్డింగ్ పూర్తి చేయడానికి "మాట్లాడిన వారు"లో గొంతును సేవ్ చేయండి

journal.cli.transcribe.usage.error = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: లోపం: { $message }

journal.cli.importer.plaud.connect.open = { $provider } తో సైన్ ఇన్ చేయడానికి ఈ లింక్ తెరవండి:

journal.cli.importer.plaud.connect.waiting = { $provider } సైన్-ఇన్ పూర్తయ్యే వరకు వేచి ఉంది. వేరే పరికరంలో బ్రౌజర్ వాడుతుంటే, దాని అడ్రస్ బార్‌లో కనిపించే చివరి చిరునామాను పేస్ట్ చేసి enter నొక్కండి:

journal.cli.importer.plaud.connect.retry.url = అది { $provider } నుండి వచ్చిన సైన్-ఇన్ చిరునామా కాదు. బ్రౌజర్ బార్ నుండి పూర్తి చిరునామాను పేస్ట్ చేయండి, లేదా బ్రౌజర్‌లో పూర్తి చేయండి.

journal.cli.importer.plaud.connect.done = { $provider } కనెక్ట్ అయి ఉంది, మీ సైన్-ఇన్ ఈ జర్నల్‌లో సేవ్ అయింది.

journal.cli.importer.plaud.connect.done.account = { $provider } { $account } గా కనెక్ట్ అయి ఉంది, మీ సైన్-ఇన్ ఈ జర్నల్‌లో సేవ్ అయింది.

journal.cli.importer.plaud.connect.next = రికార్డింగ్‌లను ఇప్పుడు తీసుకురావడానికి { $command } రన్ చేయండి, లేదా సెట్టింగ్‌లలో గంటకు ఒకసారి సింక్ ఆన్ చేయండి.

journal.cli.importer.plaud.connect.failed = { $provider } కనెక్ట్ చేయలేకపోయింది: { $detail }

journal.cli.importer.plaud.sync.busy = మీ జర్నల్ ఇప్పటికే { $provider } ప్రొవైడర్‌ను తనిఖీ చేస్తోంది. పూర్తయ్యాక మళ్ళీ ప్రయత్నించండి.

journal.cli.client.date.short = { $weekday }, { $day } { $month }

journal.cli.client.date.short.year = { $weekday }, { $day } { $month } '{ $year }

journal.cli.client.erase.backups.conflict = లోపం: { $from_backups } లేదా { $skip_backups } ఎంచుకోండి, రెండూ కాదు.

journal.cli.client.erase.backups.missing = లోపం: బ్యాకప్ సెటప్ కాలేదు, అందుకే దాన్ని తీసివేయడానికి బ్యాకప్‌లు లేవు.

journal.cli.client.erase.backups.next = తర్వాత దాన్ని మీ బ్యాకప్‌ల నుంచి తీసివేస్తుంది.

journal.cli.client.erase.backups.resume = మీరు బ్యాకప్‌ను కొనసాగించిన తర్వాత దాన్ని మీ బ్యాకప్‌ల నుంచి తీసివేస్తుంది.

journal.cli.client.erase.backups.unchecked = లోపం: మీ జర్నల్ ఇప్పుడే మీ బ్యాకప్‌లను తనిఖీ చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి, లేదా మీ బ్యాకప్‌ల నుండి తీసివేయకుండా తుడిచివేయడానికి { $skip_backups } పాస్ చేయండి.

journal.cli.client.error.detail = లోపం: { $detail }

journal.cli.client.lock.acquire = sidecar లాక్ పొందలేకపోయింది: { $error }

journal.cli.client.lock.open = లాక్ ఫైల్ తెరవలేకపోయింది: { $error }

journal.cli.client.missing.argument = లోపం: ఆర్గ్యుమెంట్ { $argument } లేదు

journal.cli.client.network.cli.pair.join.hint = ఈ పరికరాన్ని దీనితో పెయిర్ చేయండి:

journal.cli.client.network.cli.pair.local.network.closed = పెయిరింగ్ ప్రారంభం కాలేదు. మీ జర్నల్ మీ నెట్‌వర్క్‌లోని పరికరాలకు మూసి ఉంది. మీ నెట్‌వర్క్ ద్వారా మరో పరికరాన్ని పెయిర్ చేయడానికి `{ $call_open }` రన్ చేయండి, లేదా రిలే ద్వారా పెయిర్ చేయడానికి మీ ప్రైవేట్ నెట్‌వర్క్‌ను ఆన్ చేయండి.

journal.cli.client.network.cli.pair.no.lan.address = పెయిరింగ్ ప్రారంభం కాలేదు. నెట్‌వర్క్ చిరునామా ద్వారా మీ జర్నల్‌తో ఇంకా కనెక్ట్ కావడం సాధ్యం కాదు. ఎక్కడి నుంచైనా పెయిర్ చేయడానికి మీ ప్రైవేట్ నెట్‌వర్క్‌ను ఆన్ చేయండి లేదా ఈ పరికరాన్ని మీ ఇంటి నెట్‌వర్క్‌కు కనెక్ట్ చేయండి.

journal.cli.client.network.clients.empty = అనుమతి ఉన్న క్లయింట్‌లు లేవు.

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  చివరిసారి కనిపించింది { $when }

journal.cli.client.network.device.fingerprint.absent = ఫింగర్‌ప్రింట్ { $fingerprint } ఉన్న పెయిర్ అయిన పరికరం లేదు

journal.cli.client.network.device.label.absent = లేబుల్ { $label } ఉన్న పెయిర్ అయిన పరికరం లేదు

journal.cli.client.network.device.label.cleared = పరికరం లేబుల్ తీసివేయబడింది.

journal.cli.client.network.device.label.set = పరికరం లేబుల్: { $label }

journal.cli.client.network.devices.empty = ఇంకా ఏ పరికరాన్నీ పెయిర్ చేయలేదు.

journal.cli.client.network.devices.seen = - { $label } · చేర్చబడింది { $added } · చివరిసారి కనిపించింది { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = పెయిర్ అయిన పరికరాలు: { $total }

journal.cli.client.network.journal.id = జర్నల్ ఐడి:     { $id }

journal.cli.client.network.label.options = లోపం: { $label } లేదా { $clear } ఒకటి ఇవ్వండి

journal.cli.client.network.linked.systems.heading = లింక్ అయిన సిస్టమ్‌లు:

journal.cli.client.network.listen.state = { $protocol } స్థితి: (లైవ్ స్థితి కోసం { $convey } { $path } అడగండి)

journal.cli.client.network.local.network.open = మీ జర్నల్ మీ నెట్‌వర్క్‌లోని పరికరాలకు తెరిచి ఉంది. అదే నెట్‌వర్క్‌లోని పరికరాలు దానితో నేరుగా పెయిరింగ్ చేయగలవు.

journal.cli.client.network.local.network.this.pc = మీ జర్నల్ మీ నెట్‌వర్క్‌లోని పరికరాలకు మూసి ఉంది. ఈ కంప్యూటర్‌లోని { $brand } యాప్ ఇంకా పెయిరింగ్ అవుతుంది, మీ ప్రైవేట్ నెట్‌వర్క్ ఆన్ అయిన తర్వాత రిలే ద్వారా పరికరాలు కూడా పెయిరింగ్ అవుతాయి.

journal.cli.client.network.local.network.windows.asks = journal మీ నెట్‌వర్క్‌ను వాడవచ్చా అని windows అడగవచ్చు. సాధారణ ఖాతా అయితే అడ్మినిస్ట్రేటర్ అనుమతి ఇవ్వాలి. windows అడగకపోయినా పరికరం మీ జర్నల్‌కు కనెక్ట్ కాలేకపోతే, windowsలో గతంలో ఎంచుకున్న సెట్టింగ్ journalను అడ్డుకుంటూ ఉండవచ్చు. అడ్మినిస్ట్రేటర్ { $security }లో { $firewall } కింద అనుమతి ఇవ్వవచ్చు.

journal.cli.client.network.mark.none = మీ జర్నల్ గుర్తింపు సెటప్‌లో దాని మార్క్ లాక్ అయినప్పుడు ఏర్పడుతుంది.

journal.cli.client.network.mark.unavailable = మీ జర్నల్ మార్క్: ఇప్పుడు అందుబాటులో లేదు

journal.cli.client.network.observer.pause = { $verb } ఇంకా అందుబాటులో లేదు.

journal.cli.client.network.operation = ఆపరేషన్: { $phase }

journal.cli.client.network.option.float = లోపం: ఆప్షన్‌కు ఫ్లోటింగ్-పాయింట్ విలువ అవసరం.

journal.cli.client.network.pair.complete = పెయిర్ అభ్యర్థన పూర్తయింది; పరికరం `{ $command }` లో కనిపించాలి.

journal.cli.client.network.pair.device = పరికరం: { $device }

journal.cli.client.network.pair.expired = టైమ్‌అవుట్ అయింది. పెయిరింగ్ కోడ్ గడువు అయింది.

journal.cli.client.network.pair.fingerprint = { $ca } ఫింగర్‌ప్రింట్: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.paired = పెయిర్ అయింది: { $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent } { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }ఫింగర్‌ప్రింట్: { $fingerprint }

journal.cli.client.network.pair.wait = లింక్ అయిన సిస్టమ్ కోసం వేచి ఉంది…

journal.cli.client.network.portal.approve = ఆమోదించడానికి కొనసాగించండి → { $url }

journal.cli.client.network.posture.direct = కనెక్షన్ మోడ్: నేరుగా

journal.cli.client.network.posture.private = కనెక్షన్ మోడ్: ప్రైవేట్ నెట్‌వర్క్

journal.cli.client.network.private.enrolled = చేరిక: అవును

journal.cli.client.network.private.link.needs.subscription = మీ ప్రైవేట్ నెట్‌వర్క్ ఇంకా ఆన్ కాలేదు. మీ సమ్మతి సేవ్ అయి ఉంది. సేవల పోర్టల్‌లో దాన్ని ఆన్ చేయడం పూర్తి చేయండి, తర్వాత ఇక్కడ మళ్ళీ ఆన్ చేయండి:

journal.cli.client.network.private.link.setting.up = మీ ప్రైవేట్ నెట్‌వర్క్‌ను సెటప్ చేస్తోంది...

journal.cli.client.network.private.link.subscribing = మీ ప్రైవేట్ నెట్‌వర్క్ ఇంకా ఆన్ కాలేదు. మీ సమ్మతి సేవ్ అయింది. ఒక గంటలోపు సేవల పోర్టల్‌లో దాన్ని ఆన్ చేయడం పూర్తి చేయండి. మీ జర్నల్ ఆ మార్పును దానంతట అదే గుర్తిస్తుంది:

journal.cli.client.network.private.state.enabled = స్థితి: ఎనేబుల్ అయి ఉంది

journal.cli.client.network.private.state.inconsistent = స్థితి: బాగుచేయాలి

journal.cli.client.network.private.state.not.enabled = స్థితి: ఎనేబుల్ అయి లేదు

journal.cli.client.network.private.state.other = స్థితి: { $state }

journal.cli.client.network.private.state.unknown = స్థితి: తెలియదు

journal.cli.client.network.private.unenrolled = చేరిక: కాదు

journal.cli.client.network.reach.direct = కనెక్షన్ మోడ్: నేరుగా

journal.cli.client.network.reach.private = కనెక్షన్ మోడ్: ప్రైవేట్ నెట్‌వర్క్

journal.cli.client.network.relay.url = రిలే URL: { $url }

journal.cli.client.network.role.invalid = చెల్లని రోల్; వీటిలో ఒకటి అయి ఉండాలి: { $phone }, { $observer }

journal.cli.client.network.status.enrolled = చేరిక:      అవును

journal.cli.client.network.status.network.enabled = ప్రైవేట్ నెట్‌వర్క్: ఎనేబుల్ అయి ఉంది

journal.cli.client.network.status.network.inconsistent = ప్రైవేట్ నెట్‌వర్క్: బాగుచేయాలి

journal.cli.client.network.status.network.not.enabled = ప్రైవేట్ నెట్‌వర్క్: ఎనేబుల్ అయి లేదు

journal.cli.client.network.status.network.other = ప్రైవేట్ నెట్‌వర్క్: { $state }

journal.cli.client.network.status.network.unknown = ప్రైవేట్ నెట్‌వర్క్: తెలియదు

journal.cli.client.network.status.relay = రిలే URL:     { $url }

journal.cli.client.network.status.relay.absent = రిలే URL:     లేదు

journal.cli.client.network.status.unenrolled = చేరిక:      కాదు

journal.cli.client.network.time.day = { $quantity ->
    [one] { $quantity } రోజు క్రితం
   *[other] { $quantity } రోజుల క్రితం
}

journal.cli.client.network.time.hour = { $quantity ->
    [one] { $quantity } గంట క్రితం
   *[other] { $quantity } గంటల క్రితం
}

journal.cli.client.network.time.minute = { $quantity ->
    [one] { $quantity } నిమిషం క్రితం
   *[other] { $quantity } నిమిషాల క్రితం
}

journal.cli.client.network.time.month = { $quantity ->
    [one] { $quantity } నెల క్రితం
   *[other] { $quantity } నెలల క్రితం
}

journal.cli.client.network.time.second = { $quantity ->
    [one] { $quantity } సెకను క్రితం
   *[other] { $quantity } సెకన్ల క్రితం
}

journal.cli.client.network.time.week = { $quantity ->
    [one] { $quantity } వారం క్రితం
   *[other] { $quantity } వారాల క్రితం
}

journal.cli.client.network.timeout.integer = లోపం: ఆప్షన్ { $flag } కు పూర్ణాంకం అవసరం.

journal.cli.client.network.unpaired = పెయిరింగ్ తీసివేశారు.

journal.cli.client.option.required = లోపం: ఆప్షన్ { $option } అవసరం.

journal.cli.client.option.unknown = లోపం: తెలియని ఆప్షన్ { $option }.

journal.cli.client.option.value = లోపం: ఆప్షన్ { $option } కు ఆర్గ్యుమెంట్ అవసరం.

journal.cli.client.stdin.read = స్థానిక { $brand } { $input } చదవడం విఫలమైంది: { $error }

journal.cli.client.transport.timeout = { $method } { $path } లోకల్ { $service } టైమ్‌అవుట్ దాటింది (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } లోకల్ { $service } టైమ్‌అవుట్ దాటింది (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = '{ $name }' ట్రాష్‌కు తరలించబడింది.

journal.cli.client.trash.moved.day = '{ $name }' ట్రాష్‌కు తరలించబడింది. రీస్టోర్ చేయకపోతే { $day } దాన్ని తుడిచివేస్తుంది.

journal.cli.client.trash.moved.failed = '{ $name }' ట్రాష్‌కు తరలించబడింది. ఇప్పుడు దాన్ని తుడిచివేయడం సాధ్యం కాలేదు.

journal.cli.client.trash.moved.failed.day = '{ $name }' ట్రాష్‌కు తరలించబడింది. ఇప్పుడు దాన్ని తుడిచివేయడం సాధ్యం కాలేదు. రీస్టోర్ చేయకపోతే { $day } దాన్ని తుడిచివేస్తుంది.

journal.cli.setup.parser.cwd = ప్రస్తుత డైరెక్టరీని నిర్ణయించలేకపోయింది: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } ఖాళీగా ఉండకూడదు

journal.cli.setup.parser.path.encoding = { $journal_flag } రిజల్వ్ కాలేదు: పాత్ { $encoding } కాదు

journal.cli.setup.parser.path.resolve = { $journal_flag } రిజల్వ్ కాలేదు: { $error }

journal.cli.setup.parser.port = { $port_flag } { $range } లో ఉండాలి (వచ్చింది { $value })

journal.cli.setup.parser.sign.in.encoding = ఆర్గ్యుమెంట్ { $sign_in_flag }: { $on_value } లేదా { $off_value } కావాలి

journal.cli.setup.parser.sign.in.invalid = ఆర్గ్యుమెంట్ { $sign_in_flag }: చెల్లని ఎంపిక: { $value } ({ $choices } నుండి ఎంచుకోండి)

journal.cli.setup.parser.sign.in.repeated = ఆర్గ్యుమెంట్ { $sign_in_flag }: పునరావృతం కాకూడదు

journal.cli.setup.parser.timeout = ఆర్గ్యుమెంట్ { $timeout_flag }: చెల్లని పూర్ణాంకం విలువ

journal.cli.setup.parser.unknown = గుర్తించని ఆర్గ్యుమెంట్‌లు

journal.cli.setup.parser.variant = ఆర్గ్యుమెంట్ { $variant_flag }: చెల్లని ఎంపిక: { $value } ({ $choices } నుండి ఎంచుకోండి)

journal.cli.setup.host.journal.binding.changed = జర్నల్ బైండింగ్ మారింది

journal.cli.setup.host.packaged.speech.unavailable = ప్యాకేజీలోని మాట గుర్తింపు రుజువు అందుబాటులో లేదు

journal.cli.oauth.callback.success = సైన్ ఇన్ అయింది. ఈ ట్యాబ్ మూసివేసి మీ జర్నల్‌కు తిరిగి వెళ్ళవచ్చు

journal.cli.oauth.callback.failure = సైన్-ఇన్ పూర్తి కాలేదు. మీ జర్నల్‌కు తిరిగి వెళ్ళి మళ్ళీ ప్రయత్నించండి

journal.cli.oauth.oura.callback.rejected = Oura అథారైజేషన్ నిరాకరించబడింది.

journal.cli.oauth.oura.callback.declined = Oura కనెక్ట్ కాలేదు. ఈ ట్యాబ్ మూసివేయవచ్చు.

journal.cli.oauth.oura.callback.allowed = Ouraలో అనుమతి ఇచ్చారు. ఈ ట్యాబ్ మూసేయవచ్చు. కనెక్షన్ ఏర్పడితే టర్మినల్‌లో తెలుస్తుంది.

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
    [one] "ఇతర గొంతులను మినహాయించండి" ఆన్‌తో చేసిన { $count } అవుట్‌పుట్ ఫైల్ ఉంచబడింది: అది మళ్ళీ ప్రాసెస్ కాదు
   *[other] "ఇతర గొంతులను మినహాయించండి" ఆన్‌తో చేసిన { $count } అవుట్‌పుట్ ఫైల్‌లు ఉంచబడ్డాయి: అవి మళ్ళీ ప్రాసెస్ కావు
}

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
    [one] "ఇతర గొంతులను మినహాయించండి" ఆన్ కాకముందు చేసిన { $count } ట్రాన్స్క్రిప్ట్ ఉంచబడింది: ఆ ట్రాన్స్క్రిప్ట్‌ను మళ్ళీ ప్రాసెస్ చేయడానికి దాన్ని ఆఫ్ చేయండి
   *[other] "ఇతర గొంతులను మినహాయించండి" ఆన్ కాకముందు చేసిన { $count } ట్రాన్స్క్రిప్ట్‌లు ఉంచబడ్డాయి: వాటిని మళ్ళీ ప్రాసెస్ చేయడానికి దాన్ని ఆఫ్ చేయండి
}

journal.cli.think.sense.reprocess.dry.empty = తొలగించడానికి ఫైల్‌లు లేవు

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
    [one] తొలగించే అవుట్‌పుట్ ఫైల్: { $count }:
   *[other] తొలగించే అవుట్‌పుట్ ఫైల్‌లు: { $count }:
}

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
    [one] { $count } అవుట్‌పుట్ ఫైల్ తొలగించబడింది
   *[other] { $count } అవుట్‌పుట్ ఫైల్‌లు తొలగించబడ్డాయి
}

journal.cli.think.sense.reprocess.deleted.file = తొలగించబడింది: { $path }

journal.cli.think.sense.dry.empty = ప్రాసెస్ కాని ఫైల్‌లు ఏవీ దొరకలేదు

journal.cli.think.sense.dry.would.process = { $quantity ->
    [one] ప్రాసెస్ చేయాల్సిన ఫైల్: { $count } ({ $breakdown }):
   *[other] ప్రాసెస్ చేయాల్సిన ఫైల్‌లు: { $count } ({ $breakdown }):
}

journal.cli.setup.identity.io.create.home = సెటప్ హోమ్ డైరెక్టరీ తయారు చేయడం: { $error }

journal.cli.setup.identity.guard.missing = గుర్తింపు గార్డ్ ఫీల్డ్‌లు పూర్తి కావు

journal.cli.setup.identity.guard.duplicate = నకలు గుర్తింపు గార్డ్ { $field }

journal.cli.setup.identity.guard.invalid = చెల్లని గుర్తింపు గార్డ్ { $field }

journal.cli.setup.identity.foreign.artifacts = ఉన్న ర్యాపర్ లేదా సర్వీస్ ఆర్టిఫ్యాక్ట్‌లు వేరే ఇన్‌స్టాల్‌కు బైండ్ అయి ఉన్నాయి

journal.cli.setup.identity.uncertain.artifacts = ఆర్టిఫ్యాక్ట్ బైండింగ్ ఆకృతి తప్పు లేదా అయోమయంగా ఉంది

journal.cli.setup.identity.home.unset = HOME సెట్ కాలేదు

journal.cli.setup.identity.path.outside = PATH V2 ఇన్‌స్టాల్ బయటికి రిజల్వ్ అవుతోంది

journal.cli.setup.identity.windows.path.odd = Windows పాత్ బైట్ సంఖ్య బేసి

journal.cli.setup.identity.adopted.no.marker = అడాప్ట్ చేసిన నమోదులో అడాప్షన్ గుర్తు లేదు

journal.cli.setup.identity.guard.mismatch = ఆర్టిఫ్యాక్ట్ గార్డ్ గుర్తింపుతో సరిపోలేదు

journal.cli.setup.identity.guard.root.mismatch = ఆర్టిఫ్యాక్ట్ గార్డ్ అంగీకరించబడిన రూట్‌తో సరిపోలేదు

journal.cli.setup.identity.guard.incomplete = ఆర్టిఫ్యాక్ట్ గార్డ్ పూర్తిగా సరిపోయే గుర్తింపు కాదు

journal.cli.setup.identity.executable.unavailable = ప్రస్తుత ఎగ్జిక్యూటబుల్ అందుబాటులో లేదు

journal.cli.setup.identity.wrapper.journal.unsafe = అమలులో ఉన్న జర్నల్ పాత్‌ను నిర్వహించబడే ర్యాపర్‌లలో సురక్షితంగా చూపలేం

journal.cli.setup.identity.no.bootstrap.evidence = ఉన్న ఆర్టిఫ్యాక్ట్‌లకు చెల్లుబాటు అయ్యే బూట్‌స్ట్రాప్ ఆధారం లేదు

journal.cli.setup.identity.guarded.no.record = ఉన్న ర్యాపర్ లేదా సర్వీస్ ఆర్టిఫ్యాక్ట్‌లకు గార్డ్ ఉంది, కానీ గుర్తింపు నిల్వలో సరిపోయే ఇన్‌స్టాల్ నమోదు లేదు

journal.cli.setup.identity.finish.setup.first = దాని ఫోల్డర్‌ను మార్చే ముందు జర్నల్ సెటప్ పూర్తి చేయండి

journal.cli.setup.identity.finish.recovery.first = జర్నల్ ఫోల్డర్‌ను మార్చే ముందు సెటప్ లేదా రికవరీ పూర్తి చేయండి

journal.cli.setup.identity.generation.decimal = జనరేషన్ క్యానానికల్ దశాంశం కాదు

journal.cli.setup.identity.generation.range = జనరేషన్ పరిధిలో లేదు

journal.cli.setup.identity.generation.nonzero = జనరేషన్ సున్నా కాకూడదు

journal.cli.setup.identity.generation.overflow = జనరేషన్ ఓవర్‌ఫ్లో

journal.cli.setup.identity.not.found = ఇన్‌స్టాల్ గుర్తింపు లేదు

journal.cli.setup.identity.provider.app.dir = ఇన్‌స్టాల్ ప్రొవైడర్ బేస్‌కు అప్లికేషన్ డైరెక్టరీ లేదు

journal.cli.setup.identity.provider.parent = ఇన్‌స్టాల్ ప్రొవైడర్ బేస్‌కు పేరెంట్ లేదు

journal.cli.setup.identity.root.unavailable = ఇన్‌స్టాల్ రూట్ అందుబాటులో లేదు

journal.cli.setup.identity.legacy.needs.manifest = లెగసీ ఆర్టిఫ్యాక్ట్‌లకు చెల్లుబాటు అయ్యే ప్రొవైడర్ లేని schema-v1 మానిఫెస్ట్ కావాలి

journal.cli.setup.identity.legacy.manifest.invalid = లెగసీ మానిఫెస్ట్ ఆధారం ఆకృతి తప్పు లేదా చదవలేనిది

journal.cli.setup.identity.record.stage.malformed = నమోదు స్టేజ్ ఫైల్ ఆకృతి తప్పు

journal.cli.setup.identity.namespace.mismatch = నేమ్‌స్పేస్ నమోదు దాని రూట్ నేమ్‌స్పేస్‌తో సరిపోలేదు

journal.cli.setup.identity.owner.root.changed = లాక్ సమయంలో యూజర్ ఖాతా అంగీకార రూట్ మారింది

journal.cli.setup.identity.windows.platform.mismatch = యూజర్ ఖాతా ప్లాట్‌ఫారమ్ ఈ Windows బిల్డ్‌తో సరిపోలేదు

journal.cli.setup.identity.prepared.uninstall = సిద్ధం చేయబడిన గుర్తింపును అన్‌ఇన్‌స్టాల్ చేయలేం

journal.cli.setup.identity.record.stage.stale = పాతబడిన నమోదు స్టేజ్ ఫైల్ దాని పేరుతో సరిపోలేదు

journal.cli.setup.identity.changed.retry = జర్నల్ ఫోల్డర్‌ను మారుస్తుండగా ఇన్‌స్టాల్ మారింది; మళ్ళీ ప్రయత్నించండి

journal.cli.setup.identity.tombstoned.no.marker = తొలగించినట్లు గుర్తు పెట్టిన నమోదులో అడాప్షన్ గుర్తు లేదు

journal.cli.setup.prompt.existing.journal = { $path } ఇప్పటికే జర్నల్ డేటాను కలిగి ఉంది; కొనసాగాలా? [y/N]:

journal.cli.setup.prompt.proceed = కొనసాగాలా? [y/N]:

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-in కేవలం Windows‌లో అందుబాటులో ఉంది

journal.cli.setup.error.refused.before.mutation = solstone journal setup: మార్పులు చేయకముందే నిలిపివేసింది: { $error }

journal.cli.setup.error.home.dir = సెటప్ మీ హోమ్ డైరెక్టరీని కనుక్కోలేకపోయింది

journal.cli.setup.warning.package.receipt = solstone journal setup: హెచ్చరిక: ప్యాకేజీ రసీదు రాయబడలేదు: { $error }

journal.cli.setup.warning.manifest = హెచ్చరిక: సెటప్ మానిఫెస్ట్‌ను రాయలేకపోయింది: { $error }

journal.cli.setup.warning.launcher.ownership = హెచ్చరిక: solstone లాంచర్ యాజమాన్యాన్ని పరిశీలించలేకపోయింది: { $error }

journal.cli.setup.service.restart.exited = సర్వీస్ రీస్టార్ట్ ముగిసింది, ఎగ్జిట్ కోడ్ { $code }

journal.cli.setup.plan.heading.dry.run = సెటప్ డ్రై-రన్:

journal.cli.setup.plan.heading.explain = సెటప్ ప్లాన్:

journal.cli.setup.plan.mode = { $indent }మోడ్: { $mode }

journal.cli.setup.plan.journal = { $indent }జర్నల్: { $path } ({ $source })

journal.cli.setup.plan.port = { $indent }పోర్ట్: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }వేరియంట్: { $value } ({ $source })

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.model.download.default = { $indent }మోడల్ డౌన్‌లోడ్: సెటప్ సమయ పరిమితి లేదు (డిఫాల్ట్)

journal.cli.setup.plan.source.checkout.true = { $indent }సోర్స్ చెక్‌అవుట్: True

journal.cli.setup.plan.source.checkout.false = { $indent }సోర్స్ చెక్‌అవుట్: False

journal.cli.setup.plan.step.header = [స్టెప్ { $index }/{ $total }] { $name }

journal.cli.setup.plan.identity.admission = గుర్తింపు అంగీకారం: మార్పు చేసే సెటప్ స్టెప్‌లకు ముందు రన్ అయ్యేది

journal.cli.setup.plan.doctor = రన్ చేసేది: { $binary } journal doctor --readiness

journal.cli.setup.plan.write.config = రాసేది: { $path }

journal.cli.setup.plan.install.models = రన్ చేసేది: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.skills.user = రన్ చేసేది: { $binary } skills install --agent all

journal.cli.setup.plan.skills.journal = రన్ చేసేది: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.wrapper.windows = POSIX ర్యాపర్ ఏర్పాటును దాటవేసేది; Windows ప్యాకేజీ కమాండ్‌లను నేరుగా అందిస్తుంది

journal.cli.setup.plan.wrapper.unix = నిర్వహించబడే solstone మరియు journal ర్యాపర్‌లను అదే ప్రాసెస్‌లో ఏర్పాటు చేసేది

journal.cli.setup.plan.service = జర్నల్ సర్వీస్‌ను ఇన్‌స్టాల్ చేసి ప్రారంభించేది

journal.cli.setup.plan.brain = ఈ కంప్యూటర్ లోకల్ మోడల్‌ను నడపగలిగితే లోకల్ ప్రొవైడర్ లేన్‌ను సెట్ చేసేది. ఏదీ అడ్డుకోకపోతే దాన్ని బూట్‌స్ట్రాప్ చేసేది

journal.cli.setup.narrate.sol.keeps.journal = ఈ Mac లోని solstone ఈ జర్నల్‌ను ఇప్పటికే ఉంచుకుంటుంది, కాబట్టి సెటప్ బ్యాక్‌గ్రౌండ్ లాంచర్‌ను ఇన్‌స్టాల్ చేయలేదు.{ $line_break }ఏదైనా తప్పుగా కనిపిస్తే solstone journal doctor రన్ చేయండి.

journal.cli.setup.narrate.step.running.command = [స్టెప్ { $index }/{ $total }] { $name } నడుస్తోంది: { $command }

journal.cli.setup.narrate.step.running = [స్టెప్ { $index }/{ $total }] { $name } నడుస్తోంది...

journal.cli.setup.narrate.model.recovery.installer = మోడల్ ఇన్‌స్టాల్ పూర్తి కాలేదు. { $journal } install-models --variant { $variant } రన్ చేయండి.

journal.cli.setup.narrate.model.recovery.direct = మోడల్ ఇన్‌స్టాల్ పూర్తి కాలేదు. { $journal } install-models --variant { $variant } రన్ చేయండి, తర్వాత { $journal } setup.

journal.cli.setup.narrate.prior.clean.force = solstone journal setup చివరిసారి { $completed_at }న లోపాలు లేకుండా పూర్తయింది. అన్ని స్టెప్‌లు మళ్ళీ రన్ అవుతున్నాయి (--force).

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup చివరిసారి { $completed_at }న లోపాలు లేకుండా పూర్తయింది. ప్రస్తుత స్థితిని ధృవీకరిస్తోంది.

journal.cli.setup.narrate.prior.force.hint = అన్ని స్టెప్‌లను షరతు లేకుండా మళ్ళీ రన్ చేయడానికి --force ఉపయోగించండి.

journal.cli.setup.narrate.prior.incomplete.header = solstone journal setup చివరి రన్, సమయం { $started_at }, ఈ స్టెప్‌లను అసంపూర్ణంగా వదిలింది:

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (విఫలమైంది)

journal.cli.setup.narrate.prior.incomplete.hint = మళ్ళీ రన్ స్థితిని ధృవీకరించి, అసంపూర్ణ స్టెప్‌లను మళ్ళీ రన్ చేస్తుంది.

journal.cli.setup.narrate.step.skipped = [స్టెప్ { $index }/{ $total }] { $name } దాటవేయబడింది: { $reason }

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name } విఫలమైంది: { $message }

journal.cli.setup.narrate.complete.set.up = solstone సెటప్ అయి ఉంది.

journal.cli.setup.narrate.complete.installed = solstone ఇన్‌స్టాల్ అయి ఉంది.

journal.cli.setup.narrate.complete.counts = { $skipped } / { $total } స్టెప్‌లు ఇప్పటికే పూర్తయ్యాయి; { $ran } రన్ అయ్యాయి

journal.cli.setup.narrate.artifacts.header = ఆర్టిఫ్యాక్ట్‌లు:

journal.cli.setup.narrate.artifacts.none = { $indent }ఏమీ లేదు

journal.cli.setup.narrate.close.skip.service.unix = మీ జర్నల్ నడుస్తున్న తర్వాత దీనితో తెరవండి: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = మీ జర్నల్ నడుస్తున్న తర్వాత { $url } వద్ద తెరవండి

journal.cli.setup.narrate.close.open.unix = మీ జర్నల్ తెరవండి: solstone journal open

journal.cli.setup.narrate.close.open.url = మీ జర్నల్ తెరవండి: { $url }

journal.cli.setup.narrate.close.finish.unix = సెటప్ పూర్తి చేయండి: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = సెటప్ పూర్తి చేయండి: { $url }/init

journal.cli.setup.wrapper.retired.note = పాత వెర్షన్ కమాండ్ లైన్ టూల్స్ తీసివేయబడ్డాయి; వాటి బ్యాకప్‌లు ~/.local/share/solstone/setup-backups లో ఉన్నాయి

journal.cli.setup.wrapper.skip.path = --skip-path ఎంచుకోబడినందున షెల్ లాగిన్ ఫైల్‌లు మారకుండా ఉన్నాయి

journal.cli.setup.path.manual = పాత్: PATH లోకి ~/.local/bin ఆటోమేటిక్‌గా చేర్చలేకపోయింది — ఈ పంక్తిని మీ షెల్ rc లో మాన్యువల్‌గా చేర్చండి: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.already = పాత్: ~/.local/bin ఇప్పటికే PATH లో ఉంది

journal.cli.setup.path.added.restart = పాత్: షెల్ PATH లోకి ~/.local/bin చేర్చబడింది — దాన్ని వర్తింపజేయడానికి మీ షెల్‌ను రీస్టార్ట్ చేయండి లేదా 'exec $SHELL -l' రన్ చేయండి

journal.cli.setup.path.added = పాత్: షెల్ PATH లోకి ~/.local/bin చేర్చబడింది

journal.cli.setup.path.windows = Windows ప్యాకేజీలు solstone‌ను నేరుగా అందిస్తాయి; POSIX PATH ర్యాపర్ ఇన్‌స్టాల్ కాలేదు.

journal.cli.setup.clean.config.io = కాన్ఫిగ్ చదవలేకపోయింది: { $error }

journal.cli.setup.clean.config.invalid.toml = కాన్ఫిగ్ చెల్లుబాటు అయ్యే TOML కాదు

journal.cli.setup.clean.config.missing.journal = కాన్ఫిగ్‌లో journal కీ లేదు

journal.cli.setup.clean.config.not.string = కాన్ఫిగ్‌లోని journal విలువ స్ట్రింగ్ కాదు

journal.cli.setup.clean.config.not.absolute = కాన్ఫిగ్‌లోని journal పాత్ సంపూర్ణం కాదు

journal.cli.setup.clean.preflight.failed = క్లీన్ అన్‌ఇన్‌స్టాల్ ప్రీఫ్లైట్ విఫలమైంది: { $error }

journal.cli.setup.clean.refused = క్లీన్ అన్‌ఇన్‌స్టాల్ నిరాకరించబడింది: { $reason }

journal.cli.setup.clean.no.binding = క్లీన్ అన్‌ఇన్‌స్టాల్ నిరాకరించబడింది: అడాప్ట్ చేసిన ఇన్‌స్టాల్ గుర్తింపు లేదు

journal.cli.setup.clean.journal.line = జర్నల్: { $path }

journal.cli.setup.clean.no.owned.path = సొంత పాత్ లేదు

journal.cli.setup.clean.readmit.failed = సర్వీస్‌ను తీసివేసిన తర్వాత ఇన్‌స్టాల్‌ను మళ్ళీ అంగీకరించలేకపోయింది: { $error }

journal.cli.setup.clean.changed.during.service = సర్వీస్‌ను తీసివేస్తుండగా ఇన్‌స్టాల్ మారింది

journal.cli.setup.clean.step.running = [స్టెప్ { $step }/{ $total }] { $name } అన్‌ఇన్‌స్టాల్ నడుస్తోంది...

journal.cli.setup.clean.preflight.overlap = గుర్తింపు నిల్వ రక్షించబడిన జర్నల్‌తో ఓవర్‌ల్యాప్ అవుతుంది

journal.cli.setup.clean.preflight.census.error = ఇన్‌స్టాలేషన్ గుర్తింపు జాబితాను చదవలేకపోయాం: { $error }

journal.cli.setup.clean.preflight.census.unreadable = ఇన్‌స్టాలేషన్ గుర్తింపు జాబితాను చదవలేకపోయాం

journal.cli.setup.clean.preflight.config.mismatch = కాన్ఫిగ్‌లోని journal ఇన్‌స్టాల్ గుర్తింపుతో సరిపోలేదు

journal.cli.setup.clean.preflight.prepared = ఇన్‌స్టాల్ గుర్తింపు సిద్ధం చేయబడింది

journal.cli.setup.clean.refusal.jsonl = ఈ వెర్షన్‌లో --clean-uninstall కోసం JSONL అవుట్‌పుట్‌కు మద్దతు లేదు.

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall { $flags } తో కలపలేం

journal.cli.setup.clean.confirm.service.unavailable = { $indent }సర్వీస్ స్థానం అందుబాటులో లేదు: { $error }

journal.cli.setup.clean.confirm.marker.absent = లేదు

journal.cli.setup.clean.confirm.keep.header = తీసివేయదు:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- మీ జర్నల్: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/, పైన తీసివేయాలని గుర్తించినవి తప్ప

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- macos మైక్రోఫోన్ లేదా స్క్రీన్ రికార్డింగ్ అనుమతులు

journal.cli.setup.clean.confirm.keep.python = { $indent }- మిగిలిన pip, uv లేదా pipx journal ఇన్‌స్టాల్

journal.cli.setup.clean.child.exited = సర్వీస్ అన్‌ఇన్‌స్టాల్ ముగిసింది, ఎగ్జిట్ కోడ్ { $code }

journal.cli.setup.clean.child.exited.detail = సర్వీస్ అన్‌ఇన్‌స్టాల్ ముగిసింది, ఎగ్జిట్ కోడ్ { $code }: { $detail }

journal.cli.setup.clean.child.timed.out = సర్వీస్ అన్‌ఇన్‌స్టాల్ ముగిసింది, ఎగ్జిట్ కోడ్ { $code } (సమయం ముగిసింది)

journal.cli.setup.clean.child.timed.out.detail = సర్వీస్ అన్‌ఇన్‌స్టాల్ ముగిసింది, ఎగ్జిట్ కోడ్ { $code } (సమయం ముగిసింది): { $detail }

journal.cli.setup.clean.reason.preserved.mark = కాపాడబడింది: { $mark }

journal.cli.setup.clean.reason.service.guard.mismatch = సర్వీస్ లేదా ర్యాపర్ గార్డ్ ఈ ఇన్‌స్టాల్‌తో సరిపోలలేదు. దాన్ని తీసివేయదు

journal.cli.setup.clean.reason.wrapper.guard.mismatch = ర్యాపర్ గార్డ్ ఈ ఇన్‌స్టాల్‌తో సరిపోలేదు, తీసివేయడం లేదు

journal.cli.setup.clean.reason.wrapper.worktree = git worktree నుండి పని చేయడం నిరాకరించబడింది

journal.cli.setup.clean.reason.wrapper.cross.repo = అలియాస్ { $target } వైపు చూపుతోంది, తీసివేయడం లేదు

journal.cli.setup.clean.reason.wrapper.dangling = అలియాస్ సూచించే { $target } లేదు. అలియాస్‌ను తీసివేయదు

journal.cli.setup.clean.reason.wrapper.unknown = తెలియదు

journal.cli.setup.clean.reason.wrapper.foreign = అలియాస్ నిర్వహించబడిన సింలింక్ కాదు, తీసివేయడం లేదు

journal.cli.setup.clean.reason.wrapper.unexpected = ఊహించని అలియాస్ స్థితి: { $state }

journal.cli.setup.clean.reason.preserved.symlink = సింలింక్ కాపాడబడింది

journal.cli.setup.clean.reason.preserved.non.dir = డైరెక్టరీ కాని టార్గెట్ కాపాడబడింది

journal.cli.setup.clean.reason.manifest.preserved = జర్నల్ మానిఫెస్ట్ కాపాడబడింది

journal.cli.setup.clean.reason.skill.preserved = మీ సొంత skill కంటెంట్ కాపాడబడింది

journal.cli.setup.clean.reason.skill.foreign = సింలింక్ టార్గెట్ పరాయిది

journal.cli.setup.clean.reason.skipped.after.failure = ముందటి వైఫల్యం తర్వాత స్టెప్ రన్ కాలేదు

journal.cli.setup.clean.reason.no.owned.path.known = సొంత పాత్ తెలియదు

journal.cli.setup.clean.reason.no.owned.path.platform = ఈ ప్లాట్‌ఫారమ్‌లో సొంత పాత్ లేదు

journal.cli.setup.clean.outcome.already.complete = క్లీన్ అన్‌ఇన్‌స్టాల్ ఇప్పటికే పూర్తయింది

journal.cli.setup.clean.outcome.stopped.failed = విఫలమైన స్టెప్ తర్వాత క్లీన్ అన్‌ఇన్‌స్టాల్ ఆగింది

journal.cli.setup.clean.outcome.service.unavailable = సర్వీస్ స్థానం అందుబాటులో లేదు: { $error }

journal.cli.setup.clean.outcome.no.eligible = తీసివేయగల సెటప్ ఫైల్‌లు లేవు

journal.cli.setup.clean.outcome.not.tty = tty కాదు; ఇంటరాక్టివ్ కాకుండా కొనసాగడానికి --yes తో మళ్ళీ రన్ చేయండి (రద్దు అయింది)

journal.cli.setup.clean.outcome.cancelled = రద్దు అయింది

journal.cli.setup.clean.outcome.complete = క్లీన్ అన్‌ఇన్‌స్టాల్ పూర్తయింది: { $removed } తీసివేయబడ్డాయి, { $already_absent } ఇప్పటికే లేవు, { $preserved } కాపాడబడ్డాయి, { $skipped } దాటవేయబడ్డాయి, { $failed } విఫలమయ్యాయి

journal.cli.importer.count.recording = { $quantity ->
    [one] 1 రికార్డింగ్
   *[other] { $count } రికార్డింగ్‌లు
}

journal.cli.importer.count.day = { $quantity ->
    [one] 1 రోజు
   *[other] { $count } రోజులు
}

journal.cli.importer.count.entity = { $quantity ->
    [one] 1 ఎంటిటీ
   *[other] { $count } ఎంటిటీలు
}

journal.cli.importer.count.facet = { $quantity ->
    [one] 1 ఫాసెట్
   *[other] { $count } ఫాసెట్‌లు
}

journal.cli.importer.count.warning = { $quantity ->
    [one] 1 హెచ్చరిక
   *[other] { $count } హెచ్చరికలు
}

journal.cli.importer.count.message = { $quantity ->
    [one] 1 సందేశం
   *[other] { $count } సందేశాలు
}

journal.cli.importer.count.conversation = { $quantity ->
    [one] 1 సంభాషణ
   *[other] { $count } సంభాషణలు
}

journal.cli.importer.count.event = { $quantity ->
    [one] 1 ఈవెంట్
   *[other] { $count } ఈవెంట్‌లు
}

journal.cli.importer.count.attendee = { $quantity ->
    [one] హాజరైనవారు: 1 వ్యక్తి
   *[other] హాజరైన వేర్వేరు వ్యక్తులు: { $count }
}

journal.cli.importer.count.calendar.event = { $quantity ->
    [one] 1 క్యాలెండర్ ఈవెంట్
   *[other] { $count } క్యాలెండర్ ఈవెంట్‌లు
}

journal.cli.importer.count.pdf.document = { $quantity ->
    [one] 1 డాక్యుమెంట్
   *[other] { $count } డాక్యుమెంట్‌లు
}

journal.cli.importer.count.total.page = { $quantity ->
    [one] మొత్తం 1 పేజీ
   *[other] మొత్తం { $count } పేజీలు
}

journal.cli.importer.count.segment = { $quantity ->
    [one] 1 సెగ్మెంట్
   *[other] { $count } సెగ్మెంట్‌లు
}

journal.cli.importer.count.member = { $quantity ->
    [one] 1 అంశం
   *[other] { $count } అంశాలు
}

journal.cli.importer.count.source.byte = { $quantity ->
    [one] మూల డేటా: 1 బైట్
   *[other] మూల డేటా: { $count } బైట్‌లు
}

journal.cli.importer.count.tile = { $quantity ->
    [one] 1 టైల్
   *[other] { $count } టైల్‌లు
}

journal.cli.importer.count.part = { $quantity ->
    [one] 1 భాగం
   *[other] { $count } భాగాలు
}

journal.cli.importer.count.workout = { $quantity ->
    [one] 1 వ్యాయామం
   *[other] { $count } వ్యాయామాలు
}

journal.cli.importer.count.night = { $quantity ->
    [one] 1 రాత్రి
   *[other] { $count } రాత్రులు
}

journal.cli.importer.count.mindful.session = { $quantity ->
    [one] 1 మైండ్‌ఫుల్ సెషన్
   *[other] { $count } మైండ్‌ఫుల్ సెషన్‌లు
}

journal.cli.importer.count.reading = { $quantity ->
    [one] 1 కొలత
   *[other] { $count } కొలతలు
}

journal.cli.importer.count.daily.total = { $quantity ->
    [one] 1 రోజు మొత్తం
   *[other] { $count } రోజు మొత్తాలు
}

journal.cli.importer.count.logged.entry = { $quantity ->
    [one] 1 నమోదు చేసిన ఎంట్రీ
   *[other] { $count } నమోదు చేసిన ఎంట్రీలు
}

journal.cli.importer.desktop.exe.no.parent = ప్రస్తుత ఎగ్జిక్యూటబుల్‌కు పై స్థాయి డైరెక్టరీ లేదు

journal.cli.importer.desktop.missing.sibling = అదే డైరెక్టరీలో ఉండాల్సిన ఎగ్జిక్యూటబుల్ లేదు: { $path }

journal.cli.importer.size.recordings.across = { $recordings } ({ $days })

journal.cli.importer.size.skipped = { $count } దాటవేయబడ్డాయి

journal.cli.importer.size.listed.moves = { $quantity ->
    [one] కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్న 1 వ్యాయామం { $from } ఫాసెట్ నుండి ఈ దిగుమతి ఫాసెట్‌కు తరలుతుంది
   *[other] కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్న { $count } వ్యాయామాలు { $from } ఫాసెట్ నుండి ఈ దిగుమతి ఫాసెట్‌కు తరలుతాయి
}

journal.cli.importer.force.day.notice = గమనిక: ఈ ఫైల్ తేదీ { $fresh }. మునుపటి దిగుమతి { $stored } తేదీని వాడింది. ఈ --force దిగుమతి { $planned } తేదీని వాడుతుంది. ఇప్పటికే ఉన్న సెగ్మెంట్‌లు తరలించబడవు.

journal.cli.importer.embedded.body.refusal = Apple Health ఎగుమతులను, Oura డేటాను కంప్యూటర్‌లోని జర్నల్ దిగుమతి చేస్తుంది. ఇక్కడ ఏమీ దిగుమతి కాలేదు.

journal.cli.importer.notes.folder.retired = నోట్‌ల ఫోల్డర్‌ను ఇక దిగుమతి చేయలేరు. Obsidian వాల్ట్‌ను మీ జర్నల్‌లోకి తీసుకురావాలంటే, అది ఉన్న కంప్యూటర్‌లో solstone యాప్‌లో దాన్ని ఆన్ చేయండి

journal.cli.importer.help.usage = usage: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.help.summary = జర్నల్‌లోకి మీడియా ఫైల్‌ను దిగుమతి చేయండి

journal.cli.importer.help.positional.header = స్థాన ఆర్గ్యుమెంట్‌లు:

journal.cli.importer.help.positional.media = { $indent }media                 ఆడియో లేదా వచన ఫైల్ పాత్

journal.cli.importer.help.options.header = ఆప్షన్‌లు:

journal.cli.importer.help.opt.help = { $indent }-h, --help            ఈ సహాయ సందేశాన్ని చూపి ఎగ్జిట్ అవ్వండి

journal.cli.importer.help.opt.timestamp = { $indent }సాధారణ .txt/.md ఫైల్‌లకు --timestamp YYYYMMDD_HHMMSS వాడండి లేదా 2025-11-02T01:30:00-07:00 వంటి ఆఫ్‌సెట్‌తో తేదీ, సమయం ఇవ్వండి. గుర్తించిన టైమ్‌స్టాంప్‌ను వాడటానికి --auto ఎంచుకోండి.

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         ఈ ఆడియో లేదా వచన ఫైల్‌ను లేదా ఈ శరీర డేటా దిగుమతిని FACET కింద ఫైల్ చేయండి,

journal.cli.importer.help.opt.facet.line2 = { $indent }మీ జర్నల్ ఎంచుకోవడానికి బదులు, మీ మ్యూట్ కాని ఫాసెట్‌లలో ఒకదాన్ని వాడండి

journal.cli.importer.help.opt.facet.line3 = { $indent }(శరీర డేటా దిగుమతికి: మీ జర్నల్ గుర్తుంచుకున్న ఫాసెట్ లేదా ఏ ఫాసెట్ లేకుండా)

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            ఈ శరీర డేటా దిగుమతిని ఏ ఫాసెట్‌కూ కేటాయించదు,

journal.cli.importer.help.opt.no.facet.line2 = { $indent }సేవ్ చేసిన డిఫాల్ట్ ఫాసెట్ ఏదైనా సరే

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       ఈ ఫార్మాట్‌లకు సోర్స్‌ను పేర్కొనడం తప్పనిసరి (ics, చాట్ ఎగుమతి, చిత్రం, PDF)

journal.cli.importer.help.opt.force = { $indent }--force               మళ్ళీ దిగుమతి చేయండి. రికార్డింగ్ పాత సెగ్మెంట్‌లు అలాగే ఉంటాయి. అందుకే రికార్డింగ్ రెండుసార్లు ఉంటుంది. శరీర డేటా మూలాలు వేరే దిగుమతిని సృష్టిస్తాయి

journal.cli.importer.help.opt.auto = { $indent }--auto                గుర్తించిన టైమ్‌స్టాంప్‌ను వాడండి

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             జర్నల్‌లో రాయకుండా ఏమి దిగుమతి అవుతుందో చూపండి

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   ఈ రన్ సున్నితమైన శరీరం దిగుమతి సాధనం అవుట్‌పుట్‌ను సేవ్ చేయవచ్చని నిర్ధారించండి

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  ఫైల్ నుంచి తేదీ చదవడం సాధ్యం కాకపోతే దాన్ని దాటవేయండి (exit 0)

journal.cli.importer.help.opt.deterministic.line2 = { $indent }విఫలమవ్వడానికి బదులు

journal.cli.importer.help.opt.backends = { $indent }--backends            సింక్ అయ్యే దిగుమతి సాధనాల backendలను జాబితా చేయండి

journal.cli.importer.help.opt.save = { $indent }--save                --sync తో: కొత్త ఫైల్‌లను డౌన్‌లోడ్ చేసి దిగుమతి చేస్తుంది (డిఫాల్ట్ డ్రై-రన్)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      అందుబాటులో ఉన్న ఫైల్ దిగుమతి సాధనాలను జాబితా చేయండి

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  Ogg Opus రికార్డింగ్‌ల ఫోల్డర్‌ను లేదా JSON మానిఫెస్ట్‌ను దిగుమతి చేయండి

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }ఫోల్డర్: Limitless ఫైల్ పేర్లు, --source-zone అవసరం.

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }మానిఫెస్ట్: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }లేదా ఒక అంశం సమయానికి local_civil, source_zone వాడండి.

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }పాత్‌లు సంపూర్ణం, లేదా మానిఫెస్ట్‌కు సాపేక్షం.

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }స్పష్టమైన మానిఫెస్ట్ సమయాలకు ఫైల్ పేర్ల కంటే ప్రాధాన్యం ఉంటుంది.

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }ఒకే ప్రవాహం మోనో/స్టీరియో Ogg Opus కు మద్దతు ఉంది; ఇతర కంటైనర్‌లు మినహాయించబడ్డాయి.

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }సేవ్ చేయడానికి ముందు పరిమాణం చూపిస్తుంది; --dry-run ఏమీ సేవ్ చేయదు.

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    ఫోల్డర్‌లలోని ఆడియో ఆర్కైవ్‌లు లేదా స్థానిక సమయాల కోసం టైమ్‌జోన్ (ఉదా. America/New_York)

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    ఆడియో ఆర్కైవ్‌కు ముందే నిర్ణయించిన ప్లాన్‌లో సేవ్ కాని భాగాలను పూర్తి చేస్తుంది

journal.cli.importer.help.opt.archive.status = { $indent }ఆడియో ఆర్కైవ్ రన్ కోసం సంక్షిప్త స్థితిని ప్రింట్ చేయండి

journal.cli.importer.help.opt.archive.members = { $indent }ఆడియో ఆర్కైవ్ రన్ కోసం అంశాలను జాబితా చేయండి (--offset, --limit తో వాడండి)

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       అంశాల జాబితా కోసం ప్రారంభ అంశం ఆఫ్‌సెట్

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         జాబితా చేయాల్సిన గరిష్ఠ అంశాలు (డిఫాల్ట్ 100, గరిష్ఠం 1000)

journal.cli.importer.help.opt.json.line1 = { $indent }--json                ఫలితాలను JSON‌గా అవుట్‌పుట్ చేయండి; ఆర్కైవ్ సేవ్‌లు ప్రోగ్రెస్ ఆబ్జెక్ట్‌లను ఇస్తాయి

journal.cli.importer.help.opt.json.line2 = { $indent }మరియు చివరి ఫలితం, పంక్తికి ఒక JSON ఆబ్జెక్ట్.

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         వివరమైన అవుట్‌పుట్‌ను చూపిస్తుంది

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            డీబగ్ లాగ్ ఎనేబుల్ చేయండి

journal.cli.importer.list.header = ఫైల్ దిగుమతి సాధనాలు:

journal.cli.importer.list.desc.ics = ICS క్యాలెండర్ ఫైల్‌లు లేదా Google Calendar ఎగుమతి ZIP నుండి ఈవెంట్‌లను దిగుమతి చేయండి

journal.cli.importer.list.desc.claude = Claude చాట్ ఎగుమతి నుండి సంభాషణలను దిగుమతి చేయండి

journal.cli.importer.list.desc.chatgpt = ChatGPT ఎగుమతి నుండి సంభాషణలను దిగుమతి చేయండి

journal.cli.importer.list.desc.gemini = Google Takeout Gemini లేదా Bard ఎగుమతి నుండి సంభాషణలను దిగుమతి చేయండి

journal.cli.importer.list.desc.document = డాక్యుమెంట్‌లను దిగుమతి చేసి, సహాయక ప్రాసెస్ ద్వారా వచనాన్ని, రాస్టర్ చిత్రాలను వెలికితీయండి

journal.cli.importer.list.desc.image = ఒక చిత్రాన్ని దిగుమతి చేసి, అందులో ఉన్నదాన్ని విజన్ మోడల్‌తో వివరించండి

journal.cli.importer.list.desc.journal.archive = ఎగుమతి చేసిన జర్నల్ ఆర్కైవ్‌ను ప్రస్తుత జర్నల్‌లోకి జత చేయండి

journal.cli.importer.list.desc.apple.health = జర్నల్‌లో రాయకుండా Apple Health export.xml డేటా ప్రివ్యూ

journal.cli.importer.list.desc.oura = Oura API v2 JSON డాక్యుమెంట్‌లను ప్రివ్యూ చేయండి (కృత్రిమ పరీక్షా డేటా; సేవ్ చేసే సదుపాయం తర్వాతి దశలో అందుబాటులోకి వస్తుంది)

journal.cli.importer.list.desc.strava = Strava డౌన్‌లోడ్ నుండి వ్యాయామాలు (దాని activities.csv మాత్రమే చదవబడుతుంది)

journal.cli.importer.list.desc.evernote = Evernote ఎగుమతి నుండి నోట్‌లు

journal.cli.importer.backends.header = సింక్ అయ్యే backend‌లు:

journal.cli.importer.skipped.already = దిగుమతి దాటవేయబడింది: ఈ ఫైల్ ఇప్పటికే దిగుమతి అయింది; మళ్ళీ దిగుమతి చేయడానికి --force ఉపయోగించండి

journal.cli.importer.skipped.no.date = దిగుమతి దాటవేయబడింది: ఫైల్‌లో తేదీని చదవలేకపోయింది; --timestamp YYYYMMDD_HHMMSS తో తేదీని ఇవ్వండి

journal.cli.importer.skipped.confirm.date = దిగుమతి దాటవేయబడింది: ఫైల్ తేదీని నిర్ధారించాలి; --timestamp లేదా --auto తో మళ్ళీ రన్ చేయండి

journal.cli.importer.timestamp.confirm = గుర్తించిన టైమ్‌స్టాంప్ { $timestamp }; --timestamp { $timestamp } లేదా --auto తో మళ్ళీ రన్ చేయండి

journal.cli.importer.generic.text.complete = జెనరిక్ వచన దిగుమతి పూర్తయింది: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = ఈ ఫైల్‌లో మాట్లాడిన వంతుల సమయాలు దొరకలేదు. అందుకే ప్రతి పంక్తినీ ఉన్నట్టే, దిగుమతి ప్రారంభ సమయానికి ఒకే సెగ్మెంట్‌గా చేర్చింది.

journal.cli.importer.generic.text.untimed.line2 = మీ ట్రాన్స్క్రిప్ట్‌లు జర్నల్ ఇంకా చదవని విధంగా సమయాలను గుర్తిస్తే, దాన్ని చేర్చమని మమ్మల్ని అడగండి: { $url }

journal.cli.importer.sync.complete = { $backend } సింక్ పూర్తయింది: saved={ $saved } errors={ $errors }

journal.cli.importer.plaud.preview.complete = Plaud సింక్ ప్రివ్యూ పూర్తయింది: files={ $files }

journal.cli.importer.source.preview = { $source } ప్రివ్యూ: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.source.complete = { $source } దిగుమతి పూర్తయింది: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = { $source } దిగుమతి విఫలమైంది: { $detail }

journal.cli.importer.source.archive.complete = { $source } దిగుమతి పూర్తయింది: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.body.zones.under.hour = { $source } నుంచి వచ్చిన ఒక గంటలోపు డేటా తప్పు సమయంలో కనిపించవచ్చు. ఈ జర్నల్ { $source } కోసం ఉంచిన టైమ్‌జోన్‌లో కాకుండా, వేరే టైమ్‌జోన్‌లో ఆ డేటా సేవ్ అయింది.

journal.cli.importer.body.zones.hours = { $quantity ->
    [one] { $source } నుంచి వచ్చిన 1 గంట డేటా తప్పు సమయంలో కనిపించవచ్చు. ఈ జర్నల్ { $source } కోసం ఉంచిన టైమ్‌జోన్‌లో కాకుండా, వేరే టైమ్‌జోన్‌లో ఆ డేటా సేవ్ అయింది.
   *[other] { $source } నుంచి వచ్చిన { $count } గంటల డేటా తప్పు సమయంలో కనిపించవచ్చు. ఈ జర్నల్ { $source } కోసం ఉంచిన టైమ్‌జోన్‌లో కాకుండా, వేరే టైమ్‌జోన్‌లో ఆ డేటా సేవ్ అయింది.
}

journal.cli.importer.body.days.hidden = { $quantity ->
    [one] ఆర్కైవ్‌లో 1 రోజు శరీర డేటా దాచబడింది, అందుకే ఈ జర్నల్‌లో కూడా అది దాచబడింది.
   *[other] ఆర్కైవ్‌లో { $count } రోజుల శరీర డేటా దాచబడ్డాయి, అందుకే ఈ జర్నల్‌లో కూడా అవి దాచబడ్డాయి.
}

journal.cli.importer.source.archive.already.present = { $source } దిగుమతి ఏదీ జత చేయలేదు: ఆర్కైవ్ కంటెంట్ ఇప్పటికే ఉంది

journal.cli.importer.source.archive.incomplete = { $source } దిగుమతి పూర్తి కాలేదు: { $detail }

journal.cli.importer.plaud.begin.invalid.redirect = చెల్లని Plaud కాల్‌బ్యాక్ రీడైరెక్ట్ URI

journal.cli.importer.plaud.begin.loopback.bind = సైన్-ఇన్ స్పందనను స్వీకరించే లోకల్ లిజనర్‌ను ప్రారంభించలేకపోయింది

journal.cli.importer.plaud.begin.random.failed = సైన్-ఇన్ ఐడెంటిఫయర్‌ను జనరేట్ చేయలేకపోయింది

journal.cli.importer.plaud.failure.token.refused = సైన్-ఇన్ గడువు అయింది లేదా రివోక్ అయింది; సెట్టింగ్‌లలో మళ్ళీ సైన్ ఇన్ చేయండి

journal.cli.importer.plaud.failure.catalogue = కేటలాగ్‌ను పొందలేకపోయింది

journal.cli.importer.plaud.failure.manifest = దిగుమతి సరిపోలిక విఫలమైంది

journal.cli.importer.plaud.failure.temporary.url = డౌన్‌లోడ్ URL పొందలేకపోయింది

journal.cli.importer.plaud.failure.audio.not.ready = ఆడియో డౌన్‌లోడ్ లింక్ ఇంకా సిద్ధంగా లేదు; తర్వాతి సింక్‌లో మళ్ళీ ప్రయత్నిస్తుంది

journal.cli.importer.plaud.failure.download = డౌన్‌లోడ్ విఫలమైంది

journal.cli.importer.plaud.failure.pipeline = దిగుమతి విఫలమైంది

journal.cli.importer.plaud.sync.missing.credential = Plaud క్రెడెన్షియల్స్ కాన్ఫిగర్ చేయలేదు

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = Plaud సింక్ స్థితిని సేవ్ చేయలేకపోయింది: { $message }

journal.cli.importer.plaud.connect.detail.denied = సైన్-ఇన్ ఆమోదించబడలేదు

journal.cli.importer.plaud.connect.detail.callback.invalid = సైన్-ఇన్ చిరునామా చెల్లనిది

journal.cli.importer.plaud.connect.detail.exchange.failed = సైన్ ఇన్ పూర్తి చేయలేకపోయింది

journal.cli.importer.plaud.connect.detail.cancelled = సైన్-ఇన్ రద్దు అయింది

journal.cli.importer.plaud.connect.detail.expired = సైన్-ఇన్ ప్రయత్నం టైమ్‌అవుట్ అయింది

journal.cli.importer.plaud.connect.detail.busy = మరో సైన్-ఇన్ లేదా సింక్ ఇప్పటికే నడుస్తోంది

journal.cli.importer.plaud.connect.detail.storage = ఈ జర్నల్‌లో సైన్-ఇన్‌ను సేవ్ చేయలేకపోయింది

journal.cli.importer.oura.app.needed = ఈ జర్నల్ ఇంకా మీరు Oura తో రిజిస్టర్ చేసిన యాప్‌కు కనెక్ట్ కాలేదు. ఒకదాన్ని రిజిస్టర్ చేయండి, తర్వాత టర్మినల్‌లో `solstone journal importer --connect oura` రన్ చేసి దాని క్లయింట్ ఐడి మరియు క్లయింట్ సీక్రెట్‌ను పేస్ట్ చేయండి. ఎలా: { $how }

journal.cli.importer.oura.app.prompt.intro = ఈ జర్నల్ ఇంకా మీరు Oura తో రిజిస్టర్ చేసిన యాప్‌కు కనెక్ట్ కాలేదు. ఒకదాన్ని కనెక్ట్ చేయడానికి:

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. https://developer.ouraring.com లో సైన్ ఇన్ చేసి యాప్‌ను తయారు చేయండి

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. రీడైరెక్ట్ URI http://localhost:8765/callback చేర్చండి

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. యాప్ క్లయింట్ ఐడి మరియు క్లయింట్ సీక్రెట్‌ను కింద పేస్ట్ చేయండి

journal.cli.importer.oura.app.prompt.note = వాటిని ఈ జర్నల్ సెట్టింగ్‌లలో ఉంచుతారు. Ouraకు కనెక్ట్ చేయడానికి మాత్రమే ఉపయోగిస్తారు. Oura ఆమోదించే వరకు ఏదీ సేవ్ కాదు. ఎలా: { $how }

journal.cli.importer.oura.app.prompt.client.id = క్లయింట్ ఐడి:

journal.cli.importer.oura.app.prompt.client.secret = క్లయింట్ సీక్రెట్:

journal.cli.importer.oura.connect.failed.timeout = Oura సైన్-ఇన్ ఐదు నిమిషాల్లో పూర్తి కాలేదు, కాబట్టి ఏమీ సేవ్ కాలేదు. కమాండ్‌ను మళ్లీ రన్ చేయండి.

journal.cli.importer.oura.connect.failed.declined = Oura కనెక్ట్ కాలేదు, కాబట్టి ఏమీ సేవ్ కాలేదు.

journal.cli.importer.oura.connect.failed.exchange = Oura కనెక్షన్‌ను అంగీకరించలేదు, కాబట్టి ఏమీ సేవ్ కాలేదు. Oura లో మీ యాప్ పేజీలో క్లయింట్ సీక్రెట్‌ను సరిచూడండి, మళ్ళీ రన్ చేయండి.

journal.cli.importer.oura.connect.failed.callback = Oura సైన్-ఇన్ ఈ కంప్యూటర్‌లో 8765 పోర్ట్‌ను వాడుతుంది. ప్రస్తుతం మరో ప్రోగ్రామ్ ఆ పోర్ట్‌ను వాడుతోంది. దాన్ని మూసి, కమాండ్‌ను మళ్లీ రన్ చేయండి.

journal.cli.importer.oura.connect.failed.browser = ఇక్కడ బ్రౌజర్‌ను తెరవలేకపోయింది. దీన్ని రిమోట్ సెషన్‌లో కాకుండా, జర్నల్ ఉన్న కంప్యూటర్‌లో రన్ చేయండి.

journal.cli.importer.body.facet.no.means.strava = మీరు కాదు అంటే, కొత్త వ్యాయామాలు కార్యకలాపాల వ్యూలో కనిపించవు, వాటి నుండి వ్యక్తులు లేదా వస్తువులు రావు, కొన్ని ఫాసెట్‌లకే పరిమితమైన ఏజెంట్‌లు వాటిని చూడలేవు. వెతుకులాట, శరీరం వ్యూ వాటిని ఇంకా చూపుతాయి.

journal.cli.importer.body.facet.no.means.body = మీరు కాదు అంటే, కొత్త వ్యాయామాలు, నిద్ర కార్యకలాపాల వ్యూలో కనిపించవు, కొన్ని ఫాసెట్‌లకే పరిమితమైన ఏజెంట్‌లు వాటిని చూడలేవు. వెతుకులాట, శరీరం వ్యూ వాటిని ఇంకా చూపుతాయి.

journal.cli.importer.body.facet.ask.existing = మీ వ్యాయామాలు, నిద్ర, ఇతర శరీర డేటాను మీరు { $facet } అని పేరు పెట్టిన ఫాసెట్ కింద ఫైల్ చేయాలా?

journal.cli.importer.body.facet.ask.make.body = మీ వ్యాయామాలు, నిద్ర, ఇతర శరీర డేటా కోసం శరీర ఫాసెట్ తయారు చేయాలా?

journal.cli.importer.body.facet.ask.unmute = మీ శరీర ఫాసెట్ మ్యూట్ అయి ఉంది. మీ వ్యాయామాలు, నిద్ర, ఇతర శరీర డేటా కోసం దాన్ని తిరిగి ఆన్ చేయాలా?

journal.cli.importer.body.facet.moves.strava = { $quantity ->
    [one] అవును అంటే ఇప్పటికే ఫైల్ చేసిన 1 వ్యాయామం { $from } నుండి తరలుతుంది.
   *[other] అవును అంటే ఇప్పటికే ఫైల్ చేసిన { $count } వ్యాయామాలు { $from } నుండి తరలుతాయి.
}

journal.cli.importer.body.facet.moves.body = { $quantity ->
    [one] అవును అంటే { $from } నుండి కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్న 1 నమోదు వరకు తరలవచ్చు.
   *[other] అవును అంటే { $from } నుండి కార్యకలాపాల వ్యూలో ఇప్పటికే జాబితాలో ఉన్న { $count } నమోదుల వరకు తరలవచ్చు.
}

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = మీ సమాధానం సేవ్ చేయలేకపోయింది: { $error }

journal.cli.importer.body.apple.whole = Apple Health దిగుమతి ఎప్పుడూ ఎగుమతి మొత్తాన్ని చదువుతుంది, అందుకే అది --date-from, --date-to లేదా --force తీసుకోదు. ఏమీ సేవ్ కాలేదు; అవి లేకుండా మళ్ళీ రన్ చేయండి.

journal.cli.importer.body.apple.already.ran = ఈ దిగుమతి ఇప్పటికే జరిగింది. ఏమీ దిగుమతి కాలేదు. Apple Health కార్డు నుంచి కొత్తది ప్రారంభించండి.

journal.cli.importer.body.apple.card.only = --import-id Apple Health ఎగుమతిని దాని కార్డు నుండి సేవ్ చేయడానికి మాత్రమే, అందుకే ఏమీ తీసుకురాలేదు.

journal.cli.importer.body.apple.unknown.import = --import-id ఏ దిగుమతిని సూచించదు, అందుకే ఏమీ తీసుకురాలేదు.

journal.cli.importer.body.apple.wrong.export = ఆ దిగుమతిలో ఈ ఎగుమతి లేదు, అందుకే ఏమీ తీసుకురాలేదు.

journal.cli.importer.body.apple.reads.workouts = వ్యాయామాలు

journal.cli.importer.body.apple.reads.sleep = నిద్ర

journal.cli.importer.body.apple.reads.mindful = మైండ్‌ఫుల్ సమయం

journal.cli.importer.body.apple.reads.readings = గుండె రేటు, ఇతర కొలతలు

journal.cli.importer.body.apple.reads.daily = అడుగులు, దూరం లాంటి రోజు మొత్తాలు

journal.cli.importer.body.apple.reads.logged = ఆహారం, లక్షణాలు లాంటి నమోదు చేసిన ఎంట్రీలు

journal.cli.importer.body.apple.preview.intro = ఇది Apple Health ఎగుమతిలా ఉంది. సేవ్ చేస్తే ఈ డేటా చదవబడుతుంది: { $head }, { $tail }.

journal.cli.importer.body.apple.preview.span = ఈ ఎగుమతి { $first } నుంచి { $last } వరకు ఉంది: { $workouts }, నిద్ర దశలను కలిపి లెక్కించిన { $nights }, { $mindful }, { $readings }, { $daily }, { $logged }.

journal.cli.importer.body.apple.preview.moves = { $quantity ->
    [one] అవును అంటే మరో ఫాసెట్ కింద ఇప్పటికే జాబితాలో ఉన్న 1 నమోదు వరకు తరలించవచ్చు.
   *[other] అవును అంటే మరో ఫాసెట్ కింద ఇప్పటికే జాబితాలో ఉన్న { $count } నమోదుల వరకు తరలించవచ్చు.
}

journal.cli.importer.body.oura.bad.date = { $flag } 2026-01-31 లాంటి తేదీ తీసుకుంటుంది, { $text } అది కాదు. ఏమీ చదవలేదు.

journal.cli.importer.body.oura.window.zero = --window-days కు కనీసం ఒక రోజు అవసరం. ఏమీ చదవలేదు.

journal.cli.importer.body.oura.window.conflict = --window-days లేదా తేదీలు వాడండి, రెండూ కాదు. ఏమీ చదవలేదు.

journal.cli.importer.body.oura.date.to.needs.from = --date-to తో పాటు --date-from అవసరం. ఏమీ చదవలేదు.

journal.cli.importer.body.oura.range.future = ఆ పరిధి ఈ రోజును దాటుతుంది, Oura వద్ద అక్కడ ఇంకా ఏమీ లేదు. ఏమీ చదవలేదు.

journal.cli.importer.error.preview.failed = దిగుమతి ప్రివ్యూ చూడలేకపోయింది: { $error }

journal.cli.importer.error.stopped = దిగుమతి ఆగింది

journal.cli.importer.connect.unknown.backend = తెలియని కనెక్ట్ backend: { $backend }

journal.cli.importer.connect.available = కనెక్ట్ చేయగల backend‌లు: oura, plaud

journal.cli.importer.connect.oura.both.required = Oura కు క్లయింట్ ఐడి, క్లయింట్ సీక్రెట్ రెండూ అవసరం, అందుకే ఏమీ సేవ్ కాలేదు.

journal.cli.importer.connect.oura.done = Oura కనెక్ట్ అయి ఉంది, కనెక్షన్ ఈ జర్నల్ సెట్టింగ్‌లలో సేవ్ అయి ఉంది.

journal.cli.importer.connect.oura.scopes = అడిగిన అనుమతులు: { $scopes }

journal.cli.importer.sync.unknown.backend = తెలియని సింక్ backend: { $backend }

journal.cli.importer.sync.available = అందుబాటులో ఉన్న backend‌లు: { $backends }

journal.cli.importer.error.zone.changed.preview = ప్రివ్యూ తర్వాత టైమ్‌జోన్ మారింది; దిగుమతి చేయడానికి ముందు మళ్ళీ ప్రివ్యూ చూడండి

journal.cli.importer.error.no.facet.conflict = ఆర్గ్యుమెంట్ --no-facet: ఆర్గ్యుమెంట్ --facet తో అనుమతి లేదు

journal.cli.importer.error.facets.unreadable = మీ ఫాసెట్‌లను చదవలేకపోయింది, అందుకే ఏమీ దిగుమతి కాలేదు: { $error }

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" మీ మ్యూట్ కాని ఫాసెట్‌లలో లేదు. ఏమీ దిగుమతి కాలేదు. మీ మ్యూట్ కాని ఫాసెట్‌లు: { $enabled }

journal.cli.importer.error.facet.scope = --facet ఆడియో ఫైల్‌కు, సాదా వచన ఫైల్‌కు లేదా శరీరం దిగుమతికి మాత్రమే వర్తిస్తుంది, అందుకే ఏమీ దిగుమతి కాలేదు; దీన్ని లేకుండా దిగుమతి చేయండి

journal.cli.importer.error.no.facet.scope = --no-facet శరీరం దిగుమతికి మాత్రమే వర్తిస్తుంది, అందుకే ఏమీ దిగుమతి కాలేదు; దీన్ని లేకుండా దిగుమతి చేయండి

journal.cli.importer.error.timestamp.format.offset = టైమ్‌స్టాంప్ YYYYMMDD_HHMMSS అయి ఉండాలి, లేదా ఆఫ్‌సెట్‌తో తేదీ, సమయం, ఉదాహరణకు 2025-11-02T01:30:00-07:00

journal.cli.importer.error.timestamp.format = టైమ్‌స్టాంప్ YYYYMMDD_HHMMSS ఫార్మాట్‌లో ఉండాలి

journal.cli.importer.audio.failed = ఆడియో దిగుమతి విఫలమైంది: { $error }

journal.cli.importer.audio.runtime.failed = ఆడియో దిగుమతి రన్‌టైమ్ విఫలమైంది: { $error }

journal.cli.importer.audio.manifest.failed = ఆడియో దిగుమతి మీ జర్నల్‌లో సేవ్ అయింది, కానీ ఈ ఫైల్ దిగుమతి అయిందని గుర్తు పెట్టలేకపోయింది, అందుకే మళ్ళీ దిగుమతి చేస్తే అది రెండోసారి చేరుతుంది: { $error }

journal.cli.importer.audio.processing.failed = ఆడియో దిగుమతి ప్రాసెసింగ్ విఫలమైంది: { $segments }

journal.cli.importer.audio.processing.stalled = దిగుమతి సాధనం వేచి ఉండటం ఆపినప్పుడు ఆడియో దిగుమతి ఇంకా ప్రాసెస్ అవుతోంది: { $segments }

journal.cli.importer.audio.complete = జెనరిక్ ఆడియో దిగుమతి పూర్తయింది: { $outcome }

journal.cli.importer.audio.dropped.range = { $start } నుండి { $end } వరకు

journal.cli.importer.audio.dropped.notice = ఈ రికార్డింగ్‌లో కొంత భాగాన్ని దిగుమతి చేయడం సాధ్యం కాలేదు: ప్రారంభం నుంచి { $ranges } వద్ద. మిగతా భాగాలు మీ జర్నల్‌లో ఉన్నాయి. ఫైల్‌ను మళ్ళీ దిగుమతి చేస్తే అవి రెండోసారి చేరతాయి.

journal.cli.importer.text.failed = వచనం దిగుమతి విఫలమైంది: { $error }

journal.cli.importer.text.unconfirmed = వచన దిగుమతి మీ జర్నల్‌లో సేవ్ అయింది. ఎంట్రీలు సెర్చ్‌లో కనిపిస్తాయో నిర్ధారించలేకపోయింది; కమాండ్‌ను మళ్ళీ రన్ చేయండి

journal.cli.importer.error.unknown.source = తెలియని దిగుమతి సాధనం మూలం: { $source }

journal.cli.importer.error.apple.inspect = Apple Health ఎగుమతిని పరిశీలించలేకపోయింది; చెల్లే ఎగుమతితో మళ్ళీ ప్రయత్నించండి

journal.cli.importer.arg.usage = usage: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.arg.error = solstone journal importer: లోపం: { $detail }

journal.cli.importer.arg.media.required = ఈ కింది ఆర్గ్యుమెంట్‌లు అవసరం: media

journal.cli.importer.arg.expected.one = ఆర్గ్యుమెంట్ { $argument }: ఒక విలువ అవసరం

journal.cli.importer.arg.unrecognized = గుర్తించని ఆర్గ్యుమెంట్‌లు: { $arguments }

journal.cli.importer.arg.archive.identity.scope = --archive-identity --audio-archive తో మాత్రమే చెల్లుతుంది

journal.cli.importer.arg.facet.scope = --facet ఒక ఆడియో లేదా వచన ఫైల్‌ను లేదా శరీర డేటాను దిగుమతి చేసేటప్పుడు మాత్రమే చెల్లుతుంది

journal.cli.importer.arg.offset.limit.scope = గుర్తించని ఆర్గ్యుమెంట్‌లు: --offset/--limit --audio-archive-members తో మాత్రమే చెల్లుతాయి

journal.cli.importer.arg.archive.conflict.commands = గుర్తించని ఆర్గ్యుమెంట్‌లు: విరుద్ధమైన ఆడియో ఆర్కైవ్ కమాండ్‌లు

journal.cli.importer.arg.archive.conflict.flags = గుర్తించని ఆర్గ్యుమెంట్‌లు: విరుద్ధమైన ఆడియో ఆర్కైవ్ ఫ్లాగ్‌లు

journal.cli.importer.arg.resume.scope = గుర్తించని ఆర్గ్యుమెంట్‌లు: --resume --audio-archive తో మాత్రమే చెల్లుతుంది

journal.cli.importer.arg.source.zone.scope = గుర్తించని ఆర్గ్యుమెంట్‌లు: --source-zone --audio-archive తో మాత్రమే చెల్లుతుంది

journal.cli.importer.arg.invalid.int = ఆర్గ్యుమెంట్ { $flag }: చెల్లని int విలువ: '{ $value }'

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity SHA-256 గుర్తింపు అయి ఉండాలి

journal.cli.importer.audio.archive.failed = ఆడియో ఆర్కైవ్ విఫలమైంది: { $error }

journal.cli.importer.audio.archive.zone.changed = ప్రివ్యూ తర్వాత టైమ్‌జోన్ మారింది. మళ్ళీ ప్రివ్యూ చూడండి

journal.cli.importer.audio.archive.folder.needs.zone = ఫోల్డర్‌కు --source-zone అవసరం

journal.cli.importer.audio.archive.changed = ప్రివ్యూ తర్వాత ఆర్కైవ్ మారింది. మళ్ళీ ప్రివ్యూ చూడండి

journal.cli.importer.audio.archive.dry.run.resume = అంగీకరించబడిన రన్‌ను పరిశీలించడానికి --audio-archive-status వాడండి

journal.cli.importer.audio.archive.preview.line1 = ఆడియో ఆర్కైవ్ ప్రివ్యూ: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.admitted.line1 = ఆడియో ఆర్కైవ్ { $run_id }: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.span.line = వ్యవధి: { $span }

journal.cli.importer.audio.archive.span.none = ఏదీ లేదు

journal.cli.importer.audio.archive.span.range = { $first } నుండి { $last } వరకు

journal.cli.importer.audio.archive.left.out.inline = మినహాయించినవి: { $counts }

journal.cli.importer.audio.archive.progress.saved = సేవ్ అయినవి: { $saved } (మొత్తం: { $total }, { $tiles })

journal.cli.importer.audio.archive.complete.line2 = సేవ్ అయినవి: { $parts } ({ $tiles }); ప్రాసెసింగ్ కోసం వేచి ఉన్నవి: { $pending }, ప్రాసెస్ అయినవి: { $processed }, అందుబాటులో లేనివి: { $unavailable }, తిరస్కరించినవి: { $rejected }

journal.cli.importer.audio.archive.status.failed = ఆడియో ఆర్కైవ్ స్థితిని చదవడం సాధ్యం కాలేదు: { $error }

journal.cli.importer.audio.archive.status.summary = ఆడియో ఆర్కైవ్ స్థితి: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.left.out.header = మినహాయించినవి:

journal.cli.importer.audio.archive.members.failed = ఆడియో ఆర్కైవ్ అంశాలను జాబితా చేయడం సాధ్యం కాలేదు: { $error }

journal.cli.importer.audio.archive.members.summary = ఆడియో ఆర్కైవ్ అంశాలు: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.registry.preview.failed = దిగుమతి ప్రివ్యూ విఫలమైంది: { $error }

journal.cli.importer.registry.originals.choice.unreadable = అసలు ప్రతులను ఉంచే ఎంపికను చదవలేకపోయింది. దిగుమతిని తిరిగి తెరిచి మళ్ళీ ప్రయత్నించండి.

journal.cli.importer.registry.gemini.folder.unreadable = Gemini దిగుమతి విఫలమైంది. సేవ్ అయిన ఎగుమతి ఫోల్డర్‌ను చదవలేకపోయింది.

journal.cli.importer.registry.found.nothing = { $source } దిగుమతి విఫలమైంది: దిగుమతి చేయడానికి ఏమీ దొరకలేదు

journal.cli.importer.registry.originals.keep.failed = అసలు ఫైల్ కాపీని ఉంచలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.cli.importer.registry.attempt.superseded = { $source } దిగుమతి విఫలమైంది: ప్రయత్నం { $import_id }:{ $generation } స్థానంలో మరో ప్రయత్నం వచ్చింది

journal.cli.importer.registry.unconfirmed = { $source } దిగుమతి మీ జర్నల్‌లో సేవ్ అయింది. ఎంట్రీలు సెర్చ్‌లో కనిపిస్తాయో నిర్ధారించలేకపోయింది; కమాండ్‌ను మళ్ళీ రన్ చేయండి

journal.cli.importer.registry.originals.cleanup.failed = మీ జర్నల్‌లో సేవ్ అయింది. అదనపు కాపీని తీసివేయలేకపోయింది.

journal.cli.importer.registry.evernote.attachments.failed = Evernote దిగుమతి విఫలమైంది. { $error }

journal.cli.importer.registry.summary.pdf = { $documents } దిగుమతి అయ్యాయి

journal.cli.importer.registry.summary.image = 1 చిత్రం దిగుమతి అయింది

journal.cli.importer.registry.archive.missing.provenance = { $source } దిగుమతి విఫలమైంది: ప్రయత్నం { $attempt } కోసం ప్రావెనెన్స్ లేదు

journal.cli.importer.registry.archive.missing.facts = { $source } దిగుమతి విఫలమైంది: { $attempt } ప్రయత్నం వివరాలు లేవు

journal.cli.importer.registry.archive.record.merge.failed = { $source } దిగుమతి విఫలమైంది: జత ఫలితాలు నమోదు చేయలేకపోయింది: { $error }

journal.cli.importer.registry.archive.record.completed.failed = { $source } దిగుమతి విఫలమైంది: పూర్తయిన ప్రయత్నం నమోదు చేయలేకపోయింది: { $error }

journal.cli.importer.registry.archive.record.attempt.failed = { $source } దిగుమతి విఫలమైంది: ప్రయత్నం నమోదు చేయలేకపోయింది: { $error }

journal.cli.importer.registry.archive.error.and.record.failed = { $source } దిగుమతి విఫలమైంది: { $error }; ప్రయత్నం నమోదు చేయలేకపోయింది: { $record_error }

journal.cli.importer.registry.strava.release.failed = తప్పు సమయంలో పెట్టిన వ్యాయామాలను విడుదల చేయలేకపోయింది

journal.cli.importer.registry.strava.discard.failed = స్టేజ్ చేయబడిన Strava డౌన్‌లోడ్‌ను తీసివేయలేకపోయింది: { $error }

journal.cli.importer.registry.strava.filing.failed = { $source } దిగుమతి విఫలమైంది: వ్యాయామాలను ఫాసెట్‌కు కేటాయించలేకపోయింది: { $error }

journal.cli.importer.summary.conversations = దిగుమతి పూర్తయింది: { $messages } ({ $conversations }, { $days })

journal.cli.importer.preview.chatgpt = { $messages } ChatGPT ఎగుమతి నుండి

journal.cli.importer.preview.claude = { $messages } Claude చాట్ ఎగుమతి నుండి

journal.cli.importer.preview.gemini = { $messages } Gemini ఎగుమతి నుండి

journal.cli.importer.preview.ics.none = ICS డేటా దొరకలేదు

journal.cli.importer.preview.ics.no.events = ICS డేటాలో ఈవెంట్‌లు ఏవీ దొరకలేదు

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.summary.ics.base = దిగుమతి పూర్తయింది: { $events } ({ $days })

journal.cli.importer.summary.ics.reason.no.change = { $count } మార్పు టైమ్‌స్టాంప్ లేకుండా

journal.cli.importer.summary.ics.reason.unknown.zone = { $count } తెలియని టైమ్‌జోన్‌లో

journal.cli.importer.summary.ics.reason.invalid = { $count } చదవలేనవి

journal.cli.importer.summary.ics.skipped = ; { $skipped } జరిగే రోజు ప్రకారం జాబితాలో లేవు ({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
    [one] ; 1 పునరావృత శ్రేణి దాని తాజా { $limit } తేదీలకు మాత్రమే జాబితాలో ఉంది
   *[other] ; { $count } పునరావృత శ్రేణులు వాటి తాజా { $limit } తేదీలకు మాత్రమే జాబితాలో ఉన్నాయి
}

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
    [one] ; 1 పునరావృత శ్రేణి దాని మొదటి తేదీకి మాత్రమే జాబితాలో ఉంది
   *[other] ; { $count } పునరావృత శ్రేణులు వాటి మొదటి తేదీకి మాత్రమే జాబితాలో ఉన్నాయి
}

journal.cli.importer.summary.ics.over.limit = ; ఒక్కో దిగుమతికి { $limit } తేదీల పరిమితి దాటడంతో { $count } వాటి తేదీల్లో కనిపించవు

journal.cli.importer.preview.document.none = డాక్యుమెంట్‌లు ఏవీ దొరకలేదు

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages }; { $unreadable } చదవలేనవి ({ $failures })

journal.cli.importer.summary.document = దిగుమతి పూర్తయింది: { $documents } ({ $segments }, { $days })

journal.cli.importer.preview.image.one = 1 చిత్రం ({ $format }, { $width }×{ $height })

journal.cli.importer.summary.image.none = చదవగలిగే చిత్రం దొరకలేదు

journal.cli.importer.summary.archive = జర్నల్ ఎగుమతి: { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.force.pdf.day.notice = గమనిక: ఈ ఫైల్ పేరు { $fresh } తేదీని సూచిస్తుంది. మునుపటి దిగుమతి { $stored } తేదీని వాడింది. PDFలోని తేదీల వల్ల వేరే రోజును ఎంచుకోవచ్చు. తేదీ పెట్టడానికి --timestamp వాడండి. ఇప్పటికే ఉన్న సెగ్మెంట్‌లు తరలించబడవు.

journal.cli.importer.list.desc.apple.journal = Apple Journal ఎగుమతి నుండి ఎంట్రీలు

journal.cli.importer.list.desc.day.one = { $slot1 } { $slot2 } ఎగుమతి నుండి ఎంట్రీలు, జోడింపులు

journal.cli.importer.keep.description = Google Takeout ZIP నుండి Google Keep నోట్‌లను తీసుకురండి

journal.cli.importer.keep.product = Google Keep ను చేర్చండి

journal.cli.importer.keep.archived = ఆర్కైవ్ చేసిన నోట్‌లను చేర్చండి

journal.cli.importer.keep.trash = ట్రాష్‌లోని నోట్‌లను చేర్చండి

journal.cli.importer.keep.keep.attachments = జోడింపుల కాపీని ఉంచండి

journal.cli.importer.keep.retention = ఈ ఎంపిక ఈ దిగుమతిలో చేర్చిన నోట్‌లలోని జోడింపులకు వర్తిస్తుంది. ZIP లోని ఇతర ఫైల్‌లను జర్నల్ ఈ దిగుమతిలో చేర్చదు.

journal.cli.importer.keep.yes = అవును

journal.cli.importer.keep.no = కాదు

journal.cli.importer.keep.separate = వేరే నోట్‌గా చేర్చండి

journal.cli.importer.keep.untitled = శీర్షిక లేని నోట్

journal.cli.importer.keep.revision.of = { $value } నోట్‌కు సవరణగా చేర్చండి

journal.cli.importer.keep.match = జర్నల్ { $value } నోట్‌ను ఎలా చేర్చాలి?

journal.cli.importer.keep.missing = ఈ ఫైల్‌లను తీసుకురాలేకపోయాం: { $value }

journal.cli.importer.keep.partial = అందుబాటులో ఉన్న నోట్‌లు, జోడింపులతో కొనసాగించండి

journal.cli.importer.keep.already = మీ జర్నల్‌లో ఇప్పటికే ఉన్న నోట్‌లు: { $value }

journal.cli.importer.keep.labels = ఈ ఎగుమతిలోని లేబుల్‌లు: { $value }

journal.cli.importer.keep.other = ఈ దిగుమతిలో చేర్చని ఇతర ఫోల్డర్‌లు: { $value }

journal.cli.importer.keep.calendar = క్యాలెండర్‌లను తీసుకురావడానికి, క్యాలెండర్ దిగుమతి ఎంచుకోండి.

journal.cli.importer.keep.stale = మీ దిగుమతి మారింది. ప్రారంభించే ముందు దాన్ని మళ్ళీ సమీక్షించండి.

journal.cli.importer.keep.pending = ముందటి దిగుమతి ఇంకా పూర్తవుతోంది. అది ముగిశాక మళ్ళీ ప్రయత్నించండి.

journal.cli.importer.keep.added = చేర్చిన నోట్‌లు, ఎంట్రీలు: { $value }

journal.cli.importer.keep.retained = ఉంచిన అసలు జోడింపులు: { $value }

journal.cli.importer.keep.media.failed = { $value } ఫైల్‌ను చదవలేకపోయాం. మీ అప్‌లోడ్ ఇంకా అందుబాటులో ఉంది.

journal.cli.importer.keep.additional = ఈ నోట్‌లలో కనిపించిన ఇతర వివరాలు: { $value }

journal.cli.importer.blog.kept = మీ జర్నల్ మీ బ్లాగ్ ఎగుమతి కాపీని ఉంచింది

journal.cli.importer.blog.platform = ఈ బ్లాగ్ ఎక్కడి నుండి వచ్చింది?

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.other = మరో బ్లాగ్ సైట్

journal.cli.importer.blog.description = పాత బ్లాగ్ నుండి పోస్ట్‌లు, వ్యాఖ్యలను మీ జర్నల్‌లోకి తీసుకురండి

journal.cli.importer.blog.yes = అవును

journal.cli.importer.blog.no = కాదు

journal.cli.importer.blog.name = ఈ బ్లాగ్ పేరు (దాని ఇతర ఎగుమతులకు కూడా ఇదే పేరు వాడండి)

journal.cli.importer.blog.zone = బ్లాగ్ వాడిన టైమ్‌జోన్

journal.cli.importer.blog.comments = వ్యాఖ్యలను వాటి రచయితలతో సహా చేర్చండి

journal.cli.importer.blog.originals = జోడించిన మీడియా కాపీలను ఉంచండి

journal.cli.importer.blog.clock = గడియారాలు వెనక్కి తిరిగినప్పుడు, ఈ ఎంట్రీలు ఏ సారిని వాడాలి?

journal.cli.importer.blog.choose = ఎంచుకోండి…

journal.cli.importer.blog.earlier = మొదటిసారి వచ్చిన సమయం

journal.cli.importer.blog.later = రెండోసారి వచ్చిన సమయం

journal.cli.importer.blog.skip = ఈ వెర్షన్‌ను దాటవేయండి

journal.cli.importer.blog.revision = ఈ వెర్షన్‌ను చేర్చండి

journal.cli.importer.blog.conflict = మీ జర్నల్‌లో { $value } ఎంట్రీ ఈ వెర్షన్‌ను కూడా చేర్చాలా?

journal.cli.importer.blog.missingid = ID లేని ఎంట్రీలు

journal.cli.importer.blog.missingdate = వాడగల తేదీ లేని ఎంట్రీలు

journal.cli.importer.blog.future = భవిష్యత్ తేదీతో ఉన్న ఎంట్రీలు

journal.cli.importer.blog.unplacedmedia = సరిపోయే పోస్ట్ లేని మీడియా

journal.cli.importer.blog.links = లింక్‌లుగా ఉంచిన మీడియా సూచనలు: { $value }

journal.cli.importer.blog.orphans = ఈ ఎగుమతిలో సరిపోయే పోస్ట్ లేని రిప్లైలు: { $value }

journal.cli.importer.blog.reply = రిప్లై

journal.cli.importer.blog.untitled = శీర్షిక లేని పోస్ట్

journal.cli.importer.blog.by = { $value } రాసినది

journal.cli.importer.blog.on = { $value } పోస్ట్‌కు రిప్లై

journal.cli.importer.blog.undated = రిప్లై తేదీ తెలియదు, పోస్ట్ తేదీన కనిపిస్తుంది

journal.cli.importer.blog.revised = ఈ ఎంట్రీ మరో వెర్షన్

journal.cli.importer.blog.current.music = సంగీతం: { $value }

journal.cli.importer.blog.current.mood = నమోదైన మూడ్: { $value }

journal.cli.importer.blog.partial = పైన జాబితా చేసిన అంశాలు లేకుండా కొనసాగించాలా?

journal.cli.importer.blog.skipped = దాటవేసిన ఎంట్రీలు: { $value }

journal.cli.importer.linkedin.added = చేర్చిన అంశాలు: { $value }

journal.cli.importer.linkedin.already = ఇంతకు ముందే తీసుకువచ్చినవి: { $value }

journal.cli.importer.linkedin.article = LinkedIn వ్యాసం

journal.cli.importer.linkedin.articleundated = ఇది ఎప్పుడు ప్రచురించబడిందో ఎగుమతిలో లేదు

journal.cli.importer.linkedin.badrows = చదవలేకపోయినందున చేర్చని అంశాలు: { $value }

journal.cli.importer.linkedin.basic = ఈ ఎగుమతిలో పోస్ట్‌లు, వ్యాఖ్యలు లేదా ప్రతిస్పందనలు లేవు. మీరు పెద్ద డేటా ఆర్కైవ్‌ను అభ్యర్థించి ఉంటే, LinkedIn వాటిని రెండో ఈమెయిల్‌లో పంపుతుంది, అది రెండు రోజుల తర్వాత వరకు రావచ్చు. ఆ ZIP ను కూడా దిగుమతి చేయండి, కొత్తవి మాత్రమే చేరతాయి.

journal.cli.importer.linkedin.career = మీ LinkedIn ప్రొఫైల్

journal.cli.importer.linkedin.careernote = { $value } తేదీన మీ ప్రొఫైల్‌లో ఉన్నది, ఆ రోజు జరిగిన విషయం కాదు

journal.cli.importer.linkedin.chats = తీసుకురాని LinkedIn చాట్‌లు: { $value }

journal.cli.importer.linkedin.comment = LinkedIn వ్యాఖ్య

journal.cli.importer.linkedin.companyfollow = LinkedIn లో సంస్థ ఫాలో

journal.cli.importer.linkedin.connectedwith = LinkedIn లో కనెక్ట్ అయిన వ్యక్తి: { $value }

journal.cli.importer.linkedin.connections = కొత్త LinkedIn కనెక్షన్‌లు: { $value }

journal.cli.importer.linkedin.course = పూర్తి చేసిన LinkedIn Learning కోర్సు

journal.cli.importer.linkedin.description = LinkedIn ఎగుమతి నుండి మీ పోస్ట్‌లు, వ్యాఖ్యలు, కనెక్షన్‌లు, ఈవెంట్‌లు, సందేశాలను తీసుకురండి

journal.cli.importer.linkedin.drafts = చేర్చని వ్యాసాల డ్రాఫ్ట్‌లు: { $value }

journal.cli.importer.linkedin.edited = మొదటిసారి తీసుకువచ్చిన తర్వాత సవరించినవి, ఉన్నవి ఉన్నట్లే ఉంచాం: { $value }

journal.cli.importer.linkedin.endorsementgiven = మీరు ఇచ్చిన LinkedIn నైపుణ్య ఎండార్స్‌మెంట్

journal.cli.importer.linkedin.endorsementreceived = మీకు వచ్చిన LinkedIn నైపుణ్య ఎండార్స్‌మెంట్

journal.cli.importer.linkedin.event = LinkedIn ఈవెంట్

journal.cli.importer.linkedin.eventnote = మీ LinkedIn ఈవెంట్‌ల జాబితాలో ఉంది. మీరు వెళ్లారో లేదో ఎగుమతిలో లేదు.

journal.cli.importer.linkedin.facts = వ్యక్తుల పేజీల్లో, మీరు ఎప్పుడు కనెక్ట్ అయ్యారో, ఎగుమతిలో ఉంటే LinkedIn లో ఉన్న ఉద్యోగాన్ని చూపండి

journal.cli.importer.linkedin.jobapplication = LinkedIn ఉద్యోగ దరఖాస్తు

journal.cli.importer.linkedin.jobs = మీరు దరఖాస్తు చేసిన లేదా సేవ్ చేసిన ఉద్యోగాలను చేర్చండి

journal.cli.importer.linkedin.jobsfound = మీరు దరఖాస్తు చేసిన లేదా సేవ్ చేసిన, చేర్చని ఉద్యోగాలు: { $value }

journal.cli.importer.linkedin.left = ఈ ఎగుమతిలో తెరవని ఇతర ఫైల్‌లు: { $value }

journal.cli.importer.linkedin.listedthen = { $day } నాటికి LinkedIn లో ఉన్నది: { $value }

journal.cli.importer.linkedin.matched = మీ జర్నల్‌లో ఒక కనెక్షన్‌తో ఒకే పూర్తి పేరు ఉన్న వ్యక్తులు: { $value }. మీ జర్నల్‌లోని వ్యక్తులు మారే కొద్దీ ఇది మారుతుంది.

journal.cli.importer.linkedin.media = దీనితో ఉన్న చిత్రం లేదా వీడియోను తీసుకురాలేదు

journal.cli.importer.linkedin.memberfollow = LinkedIn ఫాలో

journal.cli.importer.linkedin.messagedrafts = మినహాయించిన సందేశాల డ్రాఫ్ట్‌లు: { $value }

journal.cli.importer.linkedin.messagesadded = చేర్చిన సందేశాలు: { $value }

journal.cli.importer.linkedin.namelessnotes = ఏ చాట్‌కు చెందినవో ఎగుమతిలో లేనందున మినహాయించిన ఆహ్వాన నోట్‌లు: { $value }

journal.cli.importer.linkedin.newchats = చేర్చాల్సిన సందేశాలు ఉన్న LinkedIn చాట్‌లు: { $value }

journal.cli.importer.linkedin.nothing = ఇది LinkedIn పెద్ద డేటా ఆర్కైవ్‌లా కనిపించడం లేదు. దాన్ని అభ్యర్థించి, దాని ZIP ను దిగుమతి చేయండి.

journal.cli.importer.linkedin.partial = చదవలేకపోయిన ఫైల్‌లు లేకుండా కొనసాగించండి

journal.cli.importer.linkedin.post = LinkedIn పోస్ట్

journal.cli.importer.linkedin.reach = ఎంత పాత LinkedIn సందేశాల వరకు తీసుకురావాలి

journal.cli.importer.linkedin.reaction = LinkedIn ప్రతిస్పందన

journal.cli.importer.linkedin.reactioncelebrate = ప్రతిస్పందన: వేడుక

journal.cli.importer.linkedin.reactioncurious = ప్రతిస్పందన: కుతూహలం

journal.cli.importer.linkedin.reactionfunny = ప్రతిస్పందన: తమాషా

journal.cli.importer.linkedin.reactioninsightful = ప్రతిస్పందన: ఆలోచనాత్మకం

journal.cli.importer.linkedin.reactionlike = ప్రతిస్పందన: లైక్

journal.cli.importer.linkedin.reactionlove = ప్రతిస్పందన: ప్రేమ

journal.cli.importer.linkedin.reactionsupport = ప్రతిస్పందన: మద్దతు

journal.cli.importer.linkedin.receivedfrom = మీ గురించి { $value } రాసినది:

journal.cli.importer.linkedin.recommendationgiven = మీరు రాసిన LinkedIn సిఫార్సు

journal.cli.importer.linkedin.recommendationreceived = మీ గురించి LinkedIn సిఫార్సు

journal.cli.importer.linkedin.repost = LinkedIn రీపోస్ట్

journal.cli.importer.linkedin.savedjob = LinkedIn లో సేవ్ చేసిన ఉద్యోగం

journal.cli.importer.linkedin.sectioncertification = సర్టిఫికేషన్‌లు

journal.cli.importer.linkedin.sectioneducation = విద్య

journal.cli.importer.linkedin.sectionheadline = హెడ్‌లైన్

journal.cli.importer.linkedin.sectionposition = ఉద్యోగ హోదాలు

journal.cli.importer.linkedin.sectionproject = ప్రాజెక్ట్‌లు

journal.cli.importer.linkedin.sectionpublication = ప్రచురణలు

journal.cli.importer.linkedin.sectionskill = నైపుణ్యాలు

journal.cli.importer.linkedin.sectionsummary = సారాంశం

journal.cli.importer.linkedin.several = ఈ ZIP లో ఒకటి కంటే ఎక్కువ LinkedIn ఎగుమతులు ఉన్నాయి. ప్రతి ఎగుమతిని విడి ZIP గా దిగుమతి చేయండి.

journal.cli.importer.linkedin.small = ప్రతిస్పందనలు, పోల్ ఓట్లు, ఫాలోలు, ఎండార్స్‌మెంట్‌లు, పూర్తి చేసిన కోర్సులను చేర్చండి

journal.cli.importer.linkedin.smallfound = చేర్చని ప్రతిస్పందనలు, పోల్ ఓట్లు, ఫాలోలు, ఎండార్స్‌మెంట్‌లు, పూర్తి చేసిన కోర్సులు: { $value }

journal.cli.importer.linkedin.span = ఈ ఎగుమతిలోని తేదీలు: { $value }

journal.cli.importer.linkedin.twoyou = రెండు ప్రొఫైల్‌లు మీవి కావచ్చు కాబట్టి మినహాయించిన చాట్: { $value }

journal.cli.importer.linkedin.undated = వాడగల తేదీ లేనందున చేర్చని అంశాలు: { $value }

journal.cli.importer.linkedin.unfollowed = తర్వాత అన్‌ఫాలో చేశారు

journal.cli.importer.linkedin.unnamed = ఎగుమతిలో పేర్లు లేనందున చేర్చని కనెక్షన్‌లు: { $value }

journal.cli.importer.linkedin.unplaced = సమయాలను నమ్మలేనందున చేర్చని పోస్ట్‌లు, వ్యాఖ్యలు, ప్రతిస్పందనలు, ఓట్లు, రీపోస్ట్‌లు: { $value }

journal.cli.importer.linkedin.unplacedmessages = ఏ చాట్‌కు చెందినవో ఎగుమతిలో లేనందున మినహాయించిన సందేశాలు: { $value }

journal.cli.importer.linkedin.unreadable = ఈ ఫైల్‌లను చదవలేకపోయాం: { $value }

journal.cli.importer.linkedin.upcoming = ఇంకా జరగనందున చేర్చని ఈవెంట్‌లు: { $value }. వాటిని చేర్చడానికి తర్వాతి ఎగుమతిని దిగుమతి చేయండి.

journal.cli.importer.linkedin.vote = LinkedIn పోల్ ఓటు

journal.cli.importer.mem.description = Mem ఎగుమతి నుండి మీ నోట్‌లు, చిత్రాలను తీసుకురండి

journal.cli.importer.mem.nothing = ఇది మీ కంప్యూటర్‌కు ఎగుమతి చేసినప్పుడు Mem తయారుచేసే ZIP లా కనిపించడం లేదు. Mem లో కొత్త ఎగుమతిని ప్రారంభించి, "My Computer" ఎంచుకుని, ఆ ZIP ను ఉన్నది ఉన్నట్లుగా తీసుకురండి.

journal.cli.importer.mem.added = చేర్చిన నోట్‌లు: { $value }

journal.cli.importer.mem.span = ఈ నోట్‌ల తేదీలు: { $value }

journal.cli.importer.mem.incomplete = Mem ఈ ఎగుమతిలో అన్నింటినీ చేర్చలేకపోయింది. ZIP లో export-report.md ఉంటే, ఏమి లేదో అందులో ఉంటుంది.

journal.cli.importer.mem.already = మీ జర్నల్‌లో ఇప్పటికే ఉన్న నోట్‌లు: { $value }

journal.cli.importer.mem.undated = వాడగల తేదీ లేనందున చేర్చని నోట్‌లు: { $value }

journal.cli.importer.mem.unread = చదవలేకపోయినందున చేర్చని నోట్‌లు: { $value }

journal.cli.importer.mem.recordings = చేర్చని ఆడియో, వీడియో రికార్డింగ్‌లు: { $value }

journal.cli.importer.mem.files = చేర్చని ఇతర ఫైల్‌లు: { $value }

journal.cli.importer.mem.absent = మీ నోట్‌లలో లింక్ ఉన్నా ZIP లో లేని ఫైల్‌లు: { $value }

journal.cli.importer.mem.untitled = శీర్షిక లేని నోట్

journal.cli.importer.mem.linked = లింక్ చేసిన ఫైల్ { $value } నుండి:

journal.cli.importer.mem.collections = సేకరణలు: { $value }

journal.cli.importer.mem.texts = ఏ నోట్‌లోనూ లింక్ లేనందున చేర్చని టెక్స్ట్ ఫైల్‌లు: { $value }

journal.cli.importer.list.desc.daylio = { $slot1 } { $slot2 } ఎగుమతి నుండి మూడ్‌లు, కార్యకలాపాలు, నోట్‌లు

journal.cli.client.network.pair.mark = మార్క్: { $mark }

journal.cli.client.qr.too.large = టెర్మినల్ { $qr } కోడ్‌గా చూపించడానికి లింక్ చాలా పొడవుగా ఉంది; పైన ఉన్న లింక్ కాపీ చేయండి.

journal.cli.backup.restore.hosted.help = usage: { $cmd }{ $line_break }{ $line_break }సెటప్ సమయంలో లేదా ఆ బ్యాకప్ రికవరీ ఆగినప్పుడు, నడుస్తున్న జర్నల్ స్థానిక కనెక్షన్ ద్వారా { $company } నడిపే ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను రీస్టోర్ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }  { $flag_file }  ఫైల్ నుండి రికవరీ కీ చదవండి{ $line_break }  { $flag_stdin }        స్టాండర్డ్ ఇన్‌పుట్ నుండి రికవరీ కీ చదవండి{ $line_break }  { $flag_snap }           రీస్టోర్ చేయాల్సిన (లేదా రికవరీలో ధృవీకరించాల్సిన) స్నాప్‌షాట్ ID{ $line_break }  { $flag_sub }       ఆశించిన సబ్‌ట్రీ ధృవీకరించండి{ $line_break }  { $flag_wait }       సేవల పోర్టల్ ఆమోదం కోసం వేచి చూడాల్సిన సెకన్లు (డిఫాల్ట్ 900){ $line_break }  { $flag_poll }      స్థితి తనిఖీల మధ్య సెకన్లు (డిఫాల్ట్ 2){ $line_break }  { $flag_no_qr }                     టెర్మినల్ QR కోడ్ ప్రింట్ చేయవద్దు{ $line_break }  { $flag_ascii }                  టెర్మినల్ QR కోడ్‌ను సాదా ASCII తో గీయండి{ $line_break }  { $flag_json }                      ఒక JSON ఫలితం ప్రింట్ చేయండి (ఆమోద లింక్ stderr కు వెళ్తుంది)

journal.cli.backup.restore.hosted.prompt.key = రికవరీ కీ:

journal.cli.backup.restore.hosted.portal = సేవల పోర్టల్‌లో రీస్టోర్‌ను ఆమోదించండి (ఏ బ్రౌజర్‌లోనైనా): { $url }

journal.cli.backup.restore.hosted.waiting = సేవల పోర్టల్‌లో ఆమోదం కోసం వేచి చూస్తోంది…

journal.cli.backup.restore.hosted.done = రీస్టోర్ పూర్తయింది.

journal.cli.backup.restore.hosted.done.snapshot = { $snapshot } బ్యాకప్ రీస్టోర్ అయింది.

journal.cli.backup.restore.hosted.choose.heading = అందుబాటులో ఉన్న బ్యాకప్‌లు:

journal.cli.backup.restore.hosted.choose.prompt = బ్యాకప్ సంఖ్య లేదా స్నాప్‌షాట్ ID ఎంటర్ చేయండి (లేదా రద్దు చేయడానికి { $quit }):

journal.cli.backup.restore.hosted.choose.invalid = జాబితాలోని సంఖ్యను, స్నాప్‌షాట్ ID ని, లేదా రద్దు చేయడానికి { $quit } ని ఎంటర్ చేయండి.

journal.cli.backup.restore.hosted.choose.noninteractive = ఒకటి కంటే ఎక్కువ బ్యాకప్‌లు అందుబాటులో ఉన్నాయి. ఒకదాన్ని ఎంచుకోవడానికి { $flag } తో మళ్ళీ నడపండి.

journal.cli.backup.restore.hosted.choose.empty = ఈ రీస్టోర్ కోసం బ్యాకప్‌లేవీ కనిపించలేదు.

journal.cli.backup.restore.hosted.choose.missing = '{ $snapshot }' స్నాప్‌షాట్ కోసం సరిపోయే బ్యాకప్ ఏదీ కనిపించలేదు.

journal.cli.backup.restore.hosted.choose.ambiguous = '{ $snapshot }' స్నాప్‌షాట్ ఒకటి కంటే ఎక్కువ బ్యాకప్‌లకు సరిపోయింది, రీస్టోర్ కోసం ఎంచుకోలేరు.

journal.cli.backup.restore.hosted.choose.cancelled = బ్యాకప్ ఎంచుకోకముందే రీస్టోర్ రద్దయింది.

journal.cli.backup.restore.hosted.error.recovery.state = మీ జర్నల్ రికవరీలో ఆగింది ({ $state }), ప్రస్తుతం { $company } నడిపే ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ రీస్టోర్ ప్రారంభించడం సాధ్యం కాలేదు. తనిఖీ చేయడానికి { $cmd } నడపండి.

journal.cli.backup.restore.hosted.error.recovery.not.hosted = మీ జర్నల్ మీ సొంత నిల్వ నుండి రికవరీలో ఆగింది, { $company } నడిపే ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ నుండి కాదు. బదులుగా { $cmd } నడపండి.

journal.cli.backup.restore.hosted.error.recovery.mismatch = అడిగిన స్నాప్‌షాట్ లేదా సబ్‌ట్రీ వేచి ఉన్న రికవరీతో సరిపోలడం లేదు ({ $snapshot }, { $subtree }).

journal.cli.backup.restore.hosted.error.portal.url = మీ జర్నల్ అసురక్షితమైన లేదా లేని ఆమోద URL ను ఇచ్చింది.

journal.cli.backup.restore.hosted.error.capability = మీ జర్నల్ రీస్టోర్ సెషన్‌ను ప్రారంభించలేకపోయింది.

journal.cli.backup.restore.hosted.error.operation.missing = రీస్టోర్ పూర్తి కాకముందే స్థితిని నివేదించడం ఆగింది.

journal.cli.backup.restore.hosted.error.degraded = రీస్టోర్ సమస్యతో ముగిసింది, దీనిపై శ్రద్ధ అవసరం.

journal.cli.backup.restore.hosted.error.subscription = ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఇంకా ఆన్‌లో లేదు. సేవల పోర్టల్‌లో దాన్ని ఆన్ చేయడం పూర్తి చేసి, తర్వాత మళ్ళీ రీస్టోర్ ప్రయత్నించండి.

journal.cli.backup.restore.hosted.error.refused = రీస్టోర్ తిరస్కరణకు గురైంది.

journal.cli.backup.restore.hosted.error.failed = రీస్టోర్ విఫలమైంది.

journal.cli.backup.restore.hosted.error.timeout = రీస్టోర్ ఆమోదం కోసం వేచి చూస్తూ సమయం ముగిసింది.

journal.cli.backup.restore.hosted.usage.unknown = { $cmd } కమాండ్‌కు తెలియని ఆప్షన్ లేదా ఆర్గ్యుమెంట్: { $arg }

journal.cli.backup.restore.hosted.usage.missing.value = { $flag } ఫ్లాగ్‌కు విలువ లేదు.

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } విలువ ధనాత్మక పూర్ణాంక సెకన్లలో ఉండాలి.

journal.cli.setup.retarget.config.unreadable = సేవ్ అయిన జర్నల్ సెట్టింగ్‌లను చదవలేకపోయాం: { $error }
journal.cli.setup.retarget.rollback.failed = సెటప్ విఫలమైంది, మునుపటి సేవ్ అయిన జర్నల్ బైండింగ్‌ను రీస్టోర్ చేయలేకపోయాం: { $error }

journal.cli.client.error.port.closed = ఈ పోర్ట్ ద్వారా స్థానిక యాక్సెస్ మూసివేశారు. మీ జర్నల్ నడుస్తున్న ఖాతాను ఉపయోగించండి. సరైన జర్నల్ ఎంచుకున్నారో చూసుకుని, { $variable } లేకుండా మళ్లీ ప్రయత్నించండి.

journal.cli.backup.restore.begun.backup.not.found = రీస్టోర్ విఫలమైంది: మునుపటి రీస్టోర్ మధ్యలోనే ఆగిపోయింది, అది కాపీ చేస్తున్న బ్యాకప్ మీరు నమోదు చేసిన నిల్వలో లేదు. మొదటిసారి మీరు నిల్వ వివరాలు నమోదు చేసి ఉంటే, అవే మళ్ళీ నమోదు చేయండి. చేయకపోతే `solstone journal recovery retry` నడపండి. లేదా కొత్త జర్నల్ స్టార్ట్ చేసి సెటప్ సమయంలో రీస్టోర్ ఎంచుకోండి.

journal.cli.backup.skipped.turning.off = మీ బ్యాకప్ ఆఫ్ అయి తొలగించబడుతోంది, కాబట్టి ఇది నడవలేదు.

journal.cli.backup.destination.refused.setup.cut.short = అక్కడ మునుపటి సెటప్ మధ్యలోనే ఆగిపోయింది, పూర్తి చేయడం సాధ్యం కాదు. మీ bucket‌లో ఖాళీ ఫోల్డర్‌ను వాడండి. ఏదీ సేవ్ కాలేదు.

journal.cli.backup.enable.refused.auth.failed = గమ్యం క్రెడెన్షియల్స్‌ను తిరస్కరించింది. ఏదీ ఆన్ కాలేదు.

journal.cli.backup.enable.refused.bucket.not.found = ఈ క్రెడెన్షియల్స్ ఆ పేరుతో ఉన్న bucket‌ను తెరవలేవు. రిపోజిటరీలో bucket పేరు సరిచూడండి. ఏదీ ఆన్ కాలేదు.

journal.cli.backup.enable.refused.locked = అక్కడి బ్యాకప్ బిజీగా ఉంది. కొద్ది సేపట్లో మళ్ళీ ప్రయత్నించండి. ఏదీ ఆన్ కాలేదు.

journal.cli.backup.enable.refused.other = గమ్యం తెరవలేకపోయింది. రిపోజిటరీ, క్రెడెన్షియల్స్ సరిచూసి మళ్ళీ ప్రయత్నించండి. ఏదీ ఆన్ కాలేదు.

journal.cli.backup.enable.refused.repository.key.refused = అక్కడ ఇప్పటికే మీ రికవరీ కీతో తెరవలేని బ్యాకప్ ఉంది. వేరే గమ్యం ఎంచుకోండి. ఏదీ ఆన్ కాలేదు.

journal.cli.backup.enable.refused.setup.cut.short = అక్కడ మునుపటి సెటప్ మధ్యలోనే ఆగిపోయింది, పూర్తి చేయడం సాధ్యం కాదు. మీ bucket‌లో ఖాళీ ఫోల్డర్‌ను వాడండి. ఏదీ ఆన్ కాలేదు.

journal.cli.backup.enable.refused.timeout = గమ్యం సమయానికి స్పందించలేదు. రిపోజిటరీ, క్రెడెన్షియల్స్ సరిచూసి మళ్ళీ ప్రయత్నించండి. ఏదీ ఆన్ కాలేదు.

journal.cli.backup.existing.enable = బ్యాకప్ ఇంకా ఆఫ్‌లోనే ఉంది. ఆ బ్యాకప్ వాడటానికి { $command_enable } { $use_existing_backup_flag } రన్ చేయండి.

journal.cli.backup.existing.lead = మీ జర్నల్‌కు అక్కడ ఇప్పటికే బ్యాకప్ ఉంది. దాన్ని వాడితే, కొత్త కాపీలు అందులోని వాటికి చేరతాయి. మరో కంప్యూటర్‌లోని మీ జర్నల్ కాపీ కూడా అక్కడే బ్యాకప్ చేస్తే, రెండు కంప్యూటర్‌లూ ఒకే బ్యాకప్‌ను పంచుకుంటాయి: రెండింటిలో దేనిపైనైనా బ్యాకప్ ఆఫ్ చేసి తొలగిస్తే రెండింటికీ తొలగిపోతుంది.

journal.cli.backup.existing.switch = ఏదీ సేవ్ కాలేదు. ఆ బ్యాకప్ వాడటానికి { $confirm_new_repository_flag } { $use_existing_backup_flag } తో మళ్ళీ రన్ చేయండి.

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
    [one] మీ బ్యాకప్ నుండి { $count } ఫైల్‌ను చదవలేకపోయింది
   *[other] మీ బ్యాకప్ నుండి { $count } ఫైళ్లను చదవలేకపోయింది
}

journal.cli.backup.offload.restore.step.unreadable = అదే రీస్టోర్‌ను మళ్ళీ రన్ చేయండి. దానితో అన్నీ తిరిగి రాకపోతే సహాయం పొందండి. అన్నీ తిరిగి వచ్చే వరకు మీ బ్యాకప్‌ను అలాగే ఉంచండి: దాన్ని ఆఫ్ చేయవద్దు, గమ్యం మార్చవద్దు. తిరిగి రాని వాటి ఏకైక కాపీ అందులో ఉండవచ్చు.

journal.cli.backup.paused = బ్యాకప్ పాజ్ అయి ఉంది, కాబట్టి ఏమీ నడవలేదు. మళ్ళీ స్టార్ట్ చేయడానికి `{ $resume }` రన్ చేయండి.

journal.cli.backup.prune.busy = బ్యాకప్ తనిఖీ లేదా మరో క్లీనప్ నడుస్తోంది, కాబట్టి ఇది నడవలేదు. తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.cli.backup.prune.damaged = తనిఖీలో మీ బ్యాకప్‌లో పాడైనది తేలింది, కాబట్టి క్లీనప్ ఆగింది. దీని కోసం సహాయం పొందండి, అప్పటి వరకు బ్యాకప్‌ను అలాగే ఉంచండి: దాన్ని ఆఫ్ చేయవద్దు, గమ్యం మార్చవద్దు.

journal.cli.backup.run.failure.not.turned.on.in.portal = బ్యాకప్ విఫలమైంది: సేవల పోర్టల్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆన్ కాలేదు.

journal.cli.backup.run.taken.over = బ్యాకప్ విఫలమైంది: మీ జర్నల్ మరో కాపీ ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్‌ను చేపట్టింది, కాబట్టి ఇక్కడ ఆఫ్‌లో ఉంది.

journal.cli.backup.step.check.storage = మీ నిల్వ లేదా దాని క్రెడెన్షియల్స్ మారి ఉంటే, మీ జర్నల్‌లో "గమ్యం మార్చండి" ఎంచుకోండి. మిగతా దేనికైనా సహాయం పొందండి.

journal.cli.backup.step.find.storage = మీ bucket, ఫోల్డర్ ఇంకా అక్కడే ఉన్నాయో సరిచూడండి. అవి తరలి ఉంటే, మీ జర్నల్‌లో "గమ్యం మార్చండి" ఎంచుకోండి. అవి పోయుంటే, కొత్తది సెటప్ చేసే ముందు సహాయం పొందండి.

journal.cli.backup.step.if.this.stays = ఇదే కొనసాగితే సహాయం పొందండి.

journal.cli.backup.step.link.again = ఇది మీ జర్నల్ పాత కాపీ అయితే దాన్ని ఆపి, లింక్ చేయకండి. లేకపోతే మీ జర్నల్‌లో బ్యాకప్ తెరిచి, "బ్యాకప్ సెటప్ చేయండి" ఎంచుకుని మళ్ళీ లింక్ చేయండి. sol pbc వద్ద మీ పాత బ్యాకప్ ఇక లేకపోతే ఇది కొత్తది స్టార్ట్ చేస్తుంది. లింక్ మళ్ళీ తిరస్కరణకు గురైతే సహాయం పొందండి.

journal.cli.backup.step.support = సహాయం పొందండి: { $support_link }

journal.cli.backup.step.try.by.hand = మళ్ళీ ప్రయత్నించడానికి `{ $command_run }` రన్ చేయండి. ఇదే మళ్ళీ జరిగితే సహాయం పొందండి.

journal.cli.backup.step.turn.on.in.portal.then.try = అక్కడ ఆన్ చేసి, మీ జర్నల్‌లో "ఇప్పుడే బ్యాకప్ చేయండి" ఎంచుకోండి. ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆగిపోయిన 30 రోజులకు sol pbc తన వద్ద ఉన్న బ్యాకప్‌ను తొలగిస్తుంది.

journal.cli.backup.teardown.question.command = మీ బ్యాకప్ ఆఫ్ చేసి ఇదంతా కూడా తొలగించడానికి రన్ చేయండి: { $command }

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] కొత్త ఆడియో ఆర్కైవ్ రన్: { $run_id }
    [resume] ఆడియో ఆర్కైవ్ రన్ మళ్ళీ కొనసాగింది: { $run_id }
   *[unchanged] ఆడియో ఆర్కైవ్ రన్, సేవ్ చేయడానికి ఏమీ మిగలలేదు: { $run_id }
}

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] ఫైల్ వాడటం సాధ్యం కాలేదు
    [unreadable] ఫైల్ చదవడం సాధ్యం కాలేదు
    [unsupported] పాడైంది, లేదా ఈ దిగుమతి వాడలేని ఫైల్ రకం
    [changed] ముందు చదివిన తర్వాత ఫైల్ మారింది
    [bad_duration] రికార్డింగ్ ఖాళీగా ఉంది
    [unsettled_time] ప్రారంభ సమయం తెలియదు
    [nonexistent_local_time] గడియారం మార్పు ప్రారంభ సమయాన్ని దాటవేసింది
    [conflicting_evidence] ప్రారంభ సమయాలు సరిపోలడం లేదు
    [interval_conflict] మరో రికార్డింగ్‌తో ఓవర్‌ల్యాప్ అవుతోంది
    [held_by_existing_run] ఇప్పటికే మరో రన్‌లో ఉంది
    [duplicate_member] ఇదే రికార్డింగ్ ఇప్పటికే ఈ రన్‌లో ఉంది
    [published_tile] ఆ సమయానికి ఇప్పటికే ఏదో సేవ్ అయింది
   *[other] మరో కారణం
}

journal.cli.importer.audio.archive.members.included = చేరింది

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes } బైట్‌లు, { $duration } ms): { $state }

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] శాశ్వత లాక్ ఎంట్రీ సాధారణ ఫైల్ అయి ఉండాలి, కానీ ఇది డైరెక్టరీ: { $path }
    [symlink] శాశ్వత లాక్ ఎంట్రీ సాధారణ ఫైల్ అయి ఉండాలి, కానీ ఇది సింలింక్: { $path }
    [fifo] శాశ్వత లాక్ ఎంట్రీ సాధారణ ఫైల్ అయి ఉండాలి, కానీ ఇది నేమ్డ్ పైప్: { $path }
    [socket] శాశ్వత లాక్ ఎంట్రీ సాధారణ ఫైల్ అయి ఉండాలి, కానీ ఇది సాకెట్: { $path }
    [reparse_point] శాశ్వత లాక్ ఎంట్రీ సాధారణ ఫైల్ అయి ఉండాలి, కానీ ఇది రీపార్స్ పాయింట్: { $path }
   *[other] శాశ్వత లాక్ ఎంట్రీ సాధారణ ఫైల్ కాదు: { $path }
}

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] శాశ్వత లాక్ పేరెంట్ తప్పనిసరిగా డైరెక్టరీ అయి ఉండాలి, కానీ ఇది సాధారణ ఫైల్: { $path }
    [symlink] శాశ్వత లాక్ పేరెంట్ తప్పనిసరిగా డైరెక్టరీ అయి ఉండాలి, కానీ ఇది సింలింక్: { $path }
    [fifo] శాశ్వత లాక్ పేరెంట్ తప్పనిసరిగా డైరెక్టరీ అయి ఉండాలి, కానీ ఇది నేమ్డ్ పైప్: { $path }
    [socket] శాశ్వత లాక్ పేరెంట్ తప్పనిసరిగా డైరెక్టరీ అయి ఉండాలి, కానీ ఇది సాకెట్: { $path }
    [reparse_point] శాశ్వత లాక్ పేరెంట్ తప్పనిసరిగా డైరెక్టరీ అయి ఉండాలి, కానీ ఇది రీపార్స్ పాయింట్: { $path }
   *[other] శాశ్వత లాక్ పేరెంట్ ఒక డైరెక్టరీ కాదు: { $path }
}

journal.cli.transcribe.sound.helper.exit.code = ced సహాయకం { $code } కోడ్‌తో ముగిసింది: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = ced సహాయకం పూర్తి కాకముందే ఆగింది: { $stderr }

journal.cli.transcribe.sound.helper.timeout.seconds = ced సహాయకం { $seconds } సెకన్లలో ముగియలేదు

journal.cli.transcribe.sound.probe.helper.exit.code = ced ప్రోబ్ సహాయకం { $code } కోడ్‌తో ముగిసింది: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = ced ప్రోబ్ సహాయకం పూర్తి కాకముందే ఆగింది: { $stderr }

journal.cli.backup.destination.refused.access = మీ నిల్వ యాక్సెస్‌ను నిరాకరించింది. బకెట్ పేరును, ఈ క్రెడెన్షియల్స్‌తో అక్కడ చదవడానికి, రాయడానికి, తొలగించడానికి వీలుందో లేదో సరిచూడండి. ఏదీ సేవ్ కాలేదు.

journal.cli.backup.destination.refused.backup.key.refused = మీ నిల్వ ఈ క్రెడెన్షియల్స్‌ను అంగీకరించింది, కానీ అక్కడి బ్యాకప్‌ను మీ జర్నల్ సొంత కీ తెరవలేకపోయింది, కాబట్టి ఏదీ సేవ్ కాలేదు. దీని కోసం సహాయం పొందండి.

journal.cli.backup.enable.refused.access = మీ నిల్వ యాక్సెస్‌ను నిరాకరించింది. బకెట్ పేరును, ఈ క్రెడెన్షియల్స్‌తో అక్కడ చదవడానికి, రాయడానికి, తొలగించడానికి వీలుందో లేదో సరిచూడండి. ఏదీ ఆన్ కాలేదు.

journal.cli.backup.offload.restore.reason.auth.failed = మీ జర్నల్ వాడే కీ మీ బ్యాకప్‌ను తెరవలేకపోయింది

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = సేవల పోర్టల్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆన్ కాలేదు, అందుకే రీస్టోర్ ఆగిపోయింది

journal.cli.backup.prune.failure.not.turned.on.in.portal = ప్రూన్ విఫలమైంది: సేవల పోర్టల్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆన్ కాలేదు.

journal.cli.backup.restore.failure.access = రీస్టోర్ విఫలమైంది: ఈ క్రెడెన్షియల్స్‌తో గమ్యం యాక్సెస్‌ను నిరాకరించింది; { $counters }.

journal.cli.backup.restore.failure.auth.failed = రీస్టోర్ విఫలమైంది: ఎంటర్ చేసిన రికవరీ కీ ఈ బ్యాకప్‌ను తెరవడం లేదు; { $counters }.

journal.cli.backup.restore.failure.bucket.not.found = రీస్టోర్ విఫలమైంది: రిపోజిటరీ చెప్పే బకెట్‌ను ఈ క్రెడెన్షియల్స్ తెరవలేవు; { $counters }.

journal.cli.backup.restore.failure.credentials.refused = రీస్టోర్ విఫలమైంది: గమ్యం క్రెడెన్షియల్స్‌ను తిరస్కరించింది; { $counters }.

journal.cli.backup.restore.failure.locked = రీస్టోర్ విఫలమైంది: గమ్యంలోని బ్యాకప్ బిజీగా ఉంది; { $counters }.

journal.cli.backup.restore.failure.repo.missing = రీస్టోర్ విఫలమైంది: గమ్యంలో బ్యాకప్ ఏదీ లేదు; { $counters }.

journal.cli.backup.restore.failure.timeout = రీస్టోర్ విఫలమైంది: అది ఎక్కువ సేపు నడిచి ఆగిపోయింది; { $counters }.

journal.cli.backup.rotation.failure.backup.setup.changed = కొత్త రికవరీ కీకి మారడం పూర్తి కాకముందే మీ బ్యాకప్ సెటప్ మారిపోయింది, కాబట్టి కీని మళ్ళీ భర్తీ చేసినా ఇది పూర్తి కాదు. `{ $command_show }` రన్ చేసి కొత్త కీని సేవ్ చేయండి, పాత కీని కూడా అలాగే ఉంచుకోండి. తర్వాత సహాయం పొందండి.

journal.cli.backup.rotation.failure.credentials.refused = రొటేషన్ విఫలమైంది: గమ్యం క్రెడెన్షియల్స్‌ను తిరస్కరించింది.

journal.cli.backup.rotation.failure.journal.busy = మీ జర్నల్‌లో మరో మార్పు ఇంకా నడుస్తోంది. కొద్దిసేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.cli.backup.rotation.failure.not.turned.on.in.portal = రొటేషన్ విఫలమైంది: సేవల పోర్టల్‌లో ఎన్‌క్రిప్ట్ చేసిన బ్యాకప్ ఆన్ కాలేదు.

journal.cli.backup.rotation.failure.pds.recovery.bound = మీ జర్నల్ పర్సనల్ డేటా సర్వర్ దీనిపై ఆధారపడి ఉంది కాబట్టి, మీ రికవరీ కీని భర్తీ చేయలేరు.

journal.cli.backup.rotation.failure.recovery.key.refused = మీ జర్నల్ వద్ద ఉన్న రికవరీ కీ ఈ బ్యాకప్‌ను తెరవడం లేదు, కాబట్టి ఇక్కడ కీని భర్తీ చేయలేం. దీని కోసం సహాయం పొందండి.

journal.cli.backup.rotation.keys.changing = కొత్త రికవరీ కీకి మారడం పూర్తి కాలేదు. `{ $command_show }` రన్ చేసి కొత్త కీని సేవ్ చేయండి, పాత కీని కూడా అలాగే ఉంచుకోండి. అదే కొత్త కీతో పూర్తి చేయడానికి మళ్ళీ కీని భర్తీ చేయండి. అది పని చేయకపోతే సహాయం పొందండి.

journal.cli.backup.rotation.keys.replaced = `{ $command_show }` రన్ చేసి అది చూపే కీని సేవ్ చేయండి. ఇప్పుడు మీ బ్యాకప్‌ను తెరిచేది ఆ కీనే.

journal.cli.backup.rotation.keys.unchanged = మీ రికవరీ కీ భర్తీ కాలేదు. మీరు సేవ్ చేసిన కీనే ఉంచుకోండి.

journal.cli.backup.teardown.already.off = బ్యాకప్ ఇప్పటికే ఆఫ్‌లో ఉంది, కాబట్టి ఆఫ్ చేయడానికి ఏమీ లేదు.

journal.cli.client.erase.backups.unavailable.here = లోపం: మీ బ్యాకప్‌ల నుండి అంశాలను మీ జర్నల్ తీసివేయలేకపోతోంది. మీ జర్నల్ నుండి మాత్రమే తుడిచివేయడానికి { $skip_backups } ఫ్లాగ్ ఇవ్వండి.

journal.cli.importer.instagram.archived = ఆర్కైవ్ చేసిన Instagram పోస్ట్
journal.cli.importer.instagram.chats = మినహాయించిన Instagram చాట్‌లు: { $value }
journal.cli.importer.instagram.comment = Instagram వ్యాఖ్య
journal.cli.importer.instagram.left = ఈ ఎగుమతిలో తెరవకుండా వదిలిన ఇతర ఫైల్‌లు: { $value }
journal.cli.importer.instagram.mediaonly = మీ Instagram కార్యకలాపాలు JSON ఆకృతిలో ఉన్న ZIP ఫైల్‌ను ఎంచుకోండి.
journal.cli.importer.instagram.newchats = చేర్చాల్సిన సందేశాలు ఉన్న Instagram చాట్‌లు: { $value }
journal.cli.importer.instagram.nothing = Instagram పోస్ట్‌లు, స్టోరీలు, రీల్‌లు, వ్యాఖ్యలు, చాట్‌లు కనబడలేదు. JSON ఆకృతిలో Instagram కార్యకలాపాలున్న ZIP ఎంచుకోండి.
journal.cli.importer.instagram.omitted = సందేశాలలో మినహాయించిన భాగాలు (ప్రతిస్పందనలు లేదా స్టిక్కర్‌లు వంటివి): { $value }
journal.cli.importer.instagram.picturechoice = మీ పోస్ట్‌లు, స్టోరీలలోని చిత్రాలు
journal.cli.importer.instagram.picturesinchats = పోస్ట్‌లు, స్టోరీలు, మీరు తీసుకువచ్చే చాట్‌లలోని చిత్రాల చిన్న కాపీలను తీసుకురండి
journal.cli.importer.instagram.picturesonposts = పోస్ట్‌లు, స్టోరీలలోని చిత్రాల చిన్న కాపీలను తీసుకురండి
journal.cli.importer.instagram.post = Instagram పోస్ట్
journal.cli.importer.instagram.reach = Instagram చాట్‌లను ఎంత వెనుకటి నుండి తీసుకురావాలి
journal.cli.importer.instagram.reaction = Instagram లైక్
journal.cli.importer.instagram.reel = Instagram రీల్
journal.cli.importer.instagram.several = ఈ ZIP ఫైల్‌లో ఒకటి కంటే ఎక్కువ Instagram ఎగుమతులు ఉన్నాయి. ఒకేసారి ఒక ఎగుమతిని ఎంచుకోండి.
journal.cli.importer.instagram.small = లైక్‌లను చేర్చండి
journal.cli.importer.instagram.smallfound = మినహాయించిన లైక్‌లు: { $value }
journal.cli.importer.instagram.story = Instagram స్టోరీ
journal.cli.importer.instagram.videos = పోస్ట్‌లు, స్టోరీలు, రీల్‌ల నుండి మినహాయించిన వీడియోలు, ఆడియో: { $value }
journal.cli.importer.telegram.actions = మినహాయించిన Telegram నోటీసులు (గ్రూప్‌లో ఎవరైనా చేరడం వంటివి): { $value }
journal.cli.importer.telegram.edits = ఒకే సందేశంలో వేరే పదాలు ఉన్నప్పుడు, మీ జర్నల్ రెండు వెర్షన్‌లను ఉంచుకుంటుంది.
journal.cli.importer.telegram.extra = మీ జర్నల్ గుర్తించలేని ఇతర వివరాలు: { $value }
journal.cli.importer.telegram.format = Telegram Desktopలో మీ చాట్‌లను JSON ఆకృతిలో ఎగుమతి చేయండి. result.json ఎంచుకోండి, లేదా చిత్రాలను చేర్చాలంటే ఎగుమతి ఫోల్డర్‌ను ZIP చేసి ఆ ZIP ఫైల్‌ను ఎంచుకోండి.
journal.cli.importer.telegram.limits = Telegram రహస్య చాట్‌లను మినహాయిస్తుంది. కొన్ని గ్రూప్‌లు, ఛానెల్‌లలో మీ సందేశాలు మాత్రమే కనిపించవచ్చు.
journal.cli.importer.telegram.local = టైమ్‌జోన్ లేని సందేశాలు (మీ జర్నల్ టైమ్‌జోన్‌తో తేదీ వేసినవి): { $value }
journal.cli.importer.telegram.loose = చిత్రాలను చేర్చడానికి, result.json ఉన్న ఫోల్డర్‌ను ZIP చేసి ఆ ZIP ఫైల్‌ను ఎంచుకోండి.
journal.cli.importer.telegram.media = మినహాయించిన వీడియోలు, వాయిస్ సందేశాలు, స్టిక్కర్‌లు, ఇతర ఫైల్‌లు: { $value }
journal.cli.importer.telegram.missingowner = మీరే అని ఎంచుకోగలిగే పంపిన వారు ఈ ఫైల్‌లో లేరు. మీ ఖాతా సమాచారంతో మీ చాట్‌లను ఎగుమతి చేసి ప్రయత్నించండి.
journal.cli.importer.telegram.omitted = ఎంపిక మేరకు మినహాయించిన చిత్రాలు: { $value }
journal.cli.importer.telegram.oneside = ఫైల్‌లో మీ సందేశాలు మాత్రమే కనిపించే గ్రూప్‌లు, ఛానెల్‌లు: { $value }
journal.cli.importer.telegram.other = మినహాయించిన ఇతర విభాగాలు, ఫైల్‌లు: { $value }
journal.cli.importer.telegram.outside = మీరు తీసుకువస్తున్న తేదీల పరిధికి బయట ఉన్న సందేశాలు: { $value }
journal.cli.importer.telegram.pictures = ఈ చాట్‌లలోని చిత్రాల చిన్న కాపీలను తీసుకురండి
journal.cli.importer.telegram.reach = Telegram చాట్‌లను ఎంత వెనుకటి నుండి తీసుకురావాలి
journal.cli.importer.telegram.reactions = వచనంలో ప్రతిస్పందనలు కనిపించని సందేశాలు: { $value }
journal.cli.importer.telegram.unread = మీ జర్నల్ చదవలేకపోయిన చాట్‌లు లేదా సందేశాలు: { $value }
journal.cli.importer.telegram.unwritten = ఈ ఫైల్‌లో లేదా మునుపటి దిగుమతిలో మీ సందేశం లేనందున మినహాయించిన చాట్‌లు: { $value }
journal.cli.importer.tiktok.activity = చేర్చాల్సిన వ్యాఖ్యలు, లింక్‌లు: { $value }
journal.cli.importer.tiktok.chats = మినహాయించిన TikTok చాట్‌లు: { $value }
journal.cli.importer.tiktok.comment = మీ వ్యాఖ్య
journal.cli.importer.tiktok.favorites = మీ ఇష్టమైన వాటి లింక్‌లను తీసుకురండి: { $value }
journal.cli.importer.tiktok.fields = మీ జర్నల్ మినహాయించిన ఫీల్డ్‌లు: { $value }
journal.cli.importer.tiktok.files = ఏవైనా చిత్రాలు, వీడియోలతో సహా మినహాయించిన ఇతర ఫైల్‌లు: { $value }
journal.cli.importer.tiktok.json = TikTok JSON ఫైల్‌ను లేదా అది ఉన్న ZIP ఫైల్‌ను ఎంచుకోండి. టెక్స్ట్ ఫైల్‌లు ఉంటే, TikTokను మీ డేటా మళ్ళీ అడిగి JSON ఎంచుకోండి.
journal.cli.importer.tiktok.liked = మీరు లైక్ చేసిన వీడియో
journal.cli.importer.tiktok.likes = మీరు లైక్ చేసిన వీడియోల లింక్‌లను తీసుకురండి: { $value }
journal.cli.importer.tiktok.newchats = చేర్చాల్సిన సందేశాలు ఉన్న TikTok చాట్‌లు: { $value }
journal.cli.importer.tiktok.outside = ఈ రోజు తర్వాత ఉన్నందున మినహాయించిన ఎంట్రీలు: { $value }
journal.cli.importer.tiktok.post = మీరు పోస్ట్ చేసిన వీడియో
journal.cli.importer.tiktok.reach = TikTok చాట్‌లను ఎంత వెనుకటి నుండి తీసుకురావాలి
journal.cli.importer.tiktok.saved = ఇష్టమైనది
journal.cli.importer.tiktok.sections = మీ జర్నల్ మినహాయించిన విభాగాలు: { $value }
journal.cli.importer.tiktok.several = ఈ ZIP ఫైల్‌లో ఒకటి కంటే ఎక్కువ TikTok ఎగుమతులు ఉన్నాయి. ఒకేసారి ఒక JSON ఫైల్‌ను ఎంచుకోండి.
journal.cli.importer.tiktok.unreadable = మీ జర్నల్ చదవలేకపోయిన ఎంట్రీలు: { $value }
journal.cli.importer.tiktok.watch = మీ వీక్షణ చరిత్రను తీసుకురండి: { $value }
journal.cli.importer.tiktok.watched = మీరు చూసిన వీడియో
journal.cli.importer.tiktok.zone = కొన్ని సమయాలకు టైమ్‌జోన్ లేదు. మీ జర్నల్ వాటిని UTCగా పరిగణిస్తుంది, కాబట్టి కొన్ని ఎంట్రీలు వేరే రోజున పడవచ్చు.
journal.cli.importer.whatsapp.dates = ఈ చాట్‌లో తేదీలు ఎలా రాసి ఉన్నాయి?
journal.cli.importer.whatsapp.held = ఈ చాట్‌ను మీరు ఇంతకుముందు మీ జర్నల్‌లోకి తీసుకువచ్చారా? { $value }
journal.cli.importer.whatsapp.invalid = WhatsApp నుండి టెక్స్ట్ ఫైల్‌గా ఎగుమతి చేసిన ఒక చాట్‌ను లేదా ఒకే చాట్ ఉన్న ZIP ఫైల్‌ను ఎంచుకోండి.
journal.cli.importer.whatsapp.legacy = మీరు టెక్స్ట్‌గా తీసుకువచ్చిన చాటే ఇదా? అవునైతే, సరిపోలే సందేశాలు ఇప్పుడున్న చోటే ఉంటాయి. వాటిని ఎప్పుడు పంపారనే సమాచారం ఉండదు.
journal.cli.importer.whatsapp.mixed = కొన్ని తేదీల్లో రోజును ముందుగా, మరికొన్నింటిలో నెలను ముందుగా రాశారు. అన్ని తేదీలకు ఒకే క్రమాన్ని ఎంచుకోండి. ఆ క్రమానికి సరిపోని తేదీలున్న సందేశాలు మినహాయించబడతాయి.
journal.cli.importer.whatsapp.notices = మినహాయించిన చాట్ నోటీసులు: { $value }
journal.cli.importer.whatsapp.omitted = ఎగుమతిలో మీడియా ఫైల్ చేరని సందేశాలు: { $value }
journal.cli.importer.whatsapp.partial = ఈ ఫైల్‌లో ఉన్న సందేశాలు మాత్రమే రాగలవు. అంతకుముందు సందేశాలు లేకపోవచ్చు.
journal.cli.importer.whatsapp.photos = ఈ చాట్‌తో చేర్చిన చిత్రాలు: { $value }
journal.cli.importer.whatsapp.skipped = మీరు ఎంచుకున్న తేదీల బయట లేదా ఈ రోజు తర్వాత ఉన్న సందేశాలు: { $value }
journal.cli.importer.whatsapp.untimed = అసలు పంపిన సమయాలు లేకుండా మీ జర్నల్‌లో ఇప్పటికే ఉన్న సందేశాలు: { $value }
journal.cli.importer.whatsapp.who = ఈ చాట్‌లో మీ పేరు ఏది?
journal.cli.importer.whatsapp.zone = ఈ ఫైల్‌లో టైమ్‌జోన్ లేదు. మీ జర్నల్ { $value } టైమ్‌జోన్‌ను వాడుతుంది.

journal.cli.setup.after.logout.keeps.running = మీరు లాగ్ అవుట్ చేసిన తర్వాత కూడా మీ జర్నల్ నడుస్తూనే ఉంటుంది, ఈ కంప్యూటర్ స్టార్ట్ అయినప్పుడు అది కూడా స్టార్ట్ అవుతుంది. దాని కోసం, సెటప్ మీ ఖాతాకు lingering సెట్టింగ్‌ను ఆన్ చేసింది, కాబట్టి solstone యాప్‌తో సహా మీ ఇతర బ్యాక్‌గ్రౌండ్ సర్వీస్‌లు కూడా నడుస్తూనే ఉంటాయి. lingering సెట్టింగ్‌ను ఆఫ్ చేయడానికి: { $command }

journal.cli.setup.after.logout.stops = మీరు ఈ కంప్యూటర్ నుండి లాగ్ అవుట్ చేసినప్పుడు మీ జర్నల్ ఆగిపోతుంది, రీస్టార్ట్ తర్వాత మీరు లాగిన్ చేసే వరకు ఆఫ్‌లోనే ఉంటుంది. దాన్ని నడిపిస్తూ ఉంచడానికి: { $command }

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
        [one] ఈ రన్ మళ్ళీ రూపొందించని { $count } అవుట్‌పుట్ ఫైల్ ఉంచబడింది
        *[other] ఈ రన్ మళ్ళీ రూపొందించని { $count } అవుట్‌పుట్ ఫైల్‌లు ఉంచబడ్డాయి
    }

journal.cli.backup.step.guide = బ్యాకప్ పని చేయనప్పుడు: { $guide_link }

journal.cli.setup.clean.confirm.detail.clear.if.present = ఉంటే క్లియర్ చేస్తుంది

journal.cli.setup.clean.confirm.detail.service.check = నడుస్తున్న సర్వీస్ ఉందో తనిఖీ చేసి ఆపుతుంది

journal.cli.setup.clean.confirm.detail.service.linux = సర్వీస్‌ను ఆపి డిసేబుల్ చేస్తుంది

journal.cli.setup.clean.confirm.detail.service.macos = సర్వీస్ లోడ్ అయి ఉంటే దాన్ని అన్‌లోడ్ చేస్తుంది; దాని plist ఫైల్‌ను తీసివేస్తుంది

journal.cli.setup.clean.confirm.detail.updates.off = ఆటోమేటిక్ అప్‌డేట్‌లను ఆఫ్ చేస్తుంది

journal.cli.setup.clean.confirm.detail.windows.task = టాస్క్‌ను ఆపి తొలగిస్తుంది

journal.cli.setup.clean.confirm.header.none = { $command } ఈ ఇన్‌స్టాలేషన్ కోసం తీసివేయాల్సిన అంశాలు ఏవీ కనుగొనలేదు; కిందివన్నీ ఇప్పటికే లేవు లేదా [{ $keep_marker }] గుర్తుతో ఉన్నాయి.

journal.cli.setup.clean.confirm.header.remove = { $command } కింద [{ $remove_marker }] గుర్తు ఉన్న అంశాలను తీసివేసి, [{ $keep_marker }] గుర్తు ఉన్న వాటిని ఉంచాలని భావిస్తోంది.

journal.cli.setup.clean.confirm.label.agent.skill = ఏజెంట్ skill

journal.cli.setup.clean.confirm.label.config = కాన్ఫిగ్

journal.cli.setup.clean.confirm.label.launcher = కమాండ్ లాంచర్

journal.cli.setup.clean.confirm.label.launcher.older = పాత కమాండ్ లాంచర్

journal.cli.setup.clean.confirm.label.package.receipt = ప్యాకేజీ ఇన్‌స్టాల్ రసీదు

journal.cli.setup.clean.confirm.label.rclone.cache = { $tool } కాష్

journal.cli.setup.clean.confirm.label.service = బ్యాక్‌గ్రౌండ్ సర్వీస్

journal.cli.setup.clean.confirm.label.setup.backups = సెటప్ లాంచర్ బ్యాకప్‌లు

journal.cli.setup.clean.confirm.label.setup.state = జర్నల్ సెటప్ స్థితి

journal.cli.setup.clean.confirm.label.skills.lock = skills లాక్

journal.cli.setup.clean.confirm.label.skills.state = skills స్థితి

journal.cli.setup.clean.confirm.label.update.service = ఆటోమేటిక్ అప్‌డేట్‌ల సర్వీస్

journal.cli.setup.clean.confirm.label.update.timer = ఆటోమేటిక్ అప్‌డేట్‌ల టైమర్

journal.cli.setup.clean.confirm.label.windows.app.icon = జర్నల్ యాప్ ఐకాన్

journal.cli.setup.clean.confirm.label.windows.app.settings = జర్నల్ యాప్ సెట్టింగ్‌లు

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = జర్నల్ యాప్ తాత్కాలిక సెట్టింగ్‌లు

journal.cli.setup.clean.confirm.label.windows.app.window = జర్నల్ యాప్ విండో డేటా

journal.cli.setup.clean.confirm.label.windows.resume.entry = సైన్ ఇన్ చేసినప్పుడు కొనసాగించే ఎంట్రీ

journal.cli.setup.clean.confirm.label.windows.resume.script = సైన్ ఇన్ చేసినప్పుడు కొనసాగించే స్క్రిప్ట్

journal.cli.setup.clean.confirm.label.windows.task = షెడ్యూల్ చేసిన టాస్క్

journal.cli.setup.clean.confirm.label.windows.task.xml = బ్యాక్‌గ్రౌండ్ టాస్క్ వివరణ

journal.cli.setup.clean.confirm.label.windows.update.receipt = అప్‌డేట్ రసీదు

journal.cli.setup.clean.confirm.marker.keep = ఉంచడం

journal.cli.setup.clean.confirm.marker.remove = తీసివేయడం

journal.cli.setup.clean.confirm.note.none = మీ జర్నల్ మాత్రం అలాగే ఉంటుంది. ఏ దశ విఫలమైనా క్లీనప్ ఆగిపోయి, తర్వాతి దశలను దాటవేస్తుంది; ప్రతి దశ విజయవంతమైతే ఈ ఇన్‌స్టాలేషన్ అన్‌ఇన్‌స్టాల్ అయినట్లు గుర్తించబడుతుంది.

journal.cli.setup.clean.confirm.note.remove = మీ జర్నల్ మాత్రం అలాగే ఉంటుంది. ఏ దశ విఫలమైనా క్లీనప్ ఆగిపోయి, తర్వాతి దశలను దాటవేస్తుంది.

journal.cli.setup.clean.confirm.reason.journal = మీ జర్నల్‌లో భాగం

journal.cli.setup.clean.confirm.reason.launcher.other = ఈ ఇన్‌స్టాలేషన్ లాంచర్ కాదు

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = కమాండ్ లాంచర్‌తో పాటు దాటవేశారు

journal.cli.setup.clean.confirm.reason.mismatch = ఇన్‌స్టాలేషన్ తనిఖీ సరిపోలలేదు

journal.cli.setup.clean.confirm.reason.not.file = ఇక్కడ ఫైల్ ఉండాలి

journal.cli.setup.clean.confirm.reason.not.folder = సాధారణ ఫోల్డర్ కాదు

journal.cli.setup.clean.confirm.reason.other.install = మరో ఇన్‌స్టాలేషన్ దీన్ని ఇంకా వాడుతోంది

journal.cli.setup.clean.confirm.reason.other.install.unknown = ఇతర ఇన్‌స్టాలేషన్‌లను తనిఖీ చేయడం సాధ్యం కాలేదు

journal.cli.setup.clean.confirm.reason.service.step.skipped = బ్యాక్‌గ్రౌండ్ సర్వీస్‌తో పాటు దాటవేశారు

journal.cli.setup.clean.confirm.reason.skill.modified = ఈ ఇన్‌స్టాలేషన్ skill కంటే భిన్నంగా ఉంది

journal.cli.setup.clean.confirm.reason.skill.other = ఈ ఇన్‌స్టాలేషన్ skill కాదు

journal.cli.setup.clean.confirm.reason.unverified = ఈ అంశాన్ని ధృవీకరించడం సాధ్యం కాలేదు; దశ విఫలం కావచ్చు

journal.cli.setup.clean.confirm.reason.worktree = git worktree లో దాటవేశారు

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.target.windows.task = windows బ్యాక్‌గ్రౌండ్ టాస్క్

journal.cli.backup.offload.restore.storage.elsewhere = మీ జర్నల్ కొన్ని రికార్డింగ్‌లను ({ $dates }) పాత నిల్వలో బ్యాకప్ చేసింది. ఆ నిల్వను అలాగే ఉంచుకోండి. మీరు దానికి తిరిగి మారగలిగితే, ఆ రికార్డింగ్‌లను అక్కడ రీస్టోర్ చేయడానికి ప్రయత్నించవచ్చు.

journal.cli.backup.offload.restore.storage.skipped = మీ జర్నల్ పాత నిల్వలో బ్యాకప్ చేసిన కొన్ని రికార్డింగ్‌లు తిరిగి రాలేదు.

journal.cli.backup.offload.restore.storage.unknown = కొన్ని రికార్డింగ్‌లు ({ $dates }) ఏ బ్యాకప్‌లో ఉన్నాయో మీ జర్నల్ చెప్పలేకపోతోంది. మీకు తెలిసే వరకు పాత బ్యాకప్ నిల్వ దేన్నైనా అలాగే ఉంచుకోండి.

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
    [one] మీ జర్నల్ { $days } రోజుకు చెందిన కొన్ని రికార్డింగ్‌లను పాత నిల్వలో బ్యాకప్ చేసింది. ఆ నిల్వను అలాగే ఉంచుకోండి. మీరు దానికి తిరిగి మారగలిగితే, ఆ రికార్డింగ్‌లను అక్కడ రీస్టోర్ చేయడానికి ప్రయత్నించవచ్చు.
   *[other] మీ జర్నల్ { $days } వేర్వేరు రోజులకు చెందిన కొన్ని రికార్డింగ్‌లను పాత నిల్వలో బ్యాకప్ చేసింది. ఆ నిల్వను అలాగే ఉంచుకోండి. మీరు దానికి తిరిగి మారగలిగితే, ఆ రికార్డింగ్‌లను అక్కడ రీస్టోర్ చేయడానికి ప్రయత్నించవచ్చు.
}

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
    [one] { $days } రోజుకు చెందిన కొన్ని రికార్డింగ్‌లు ఏ బ్యాకప్‌లో ఉన్నాయో మీ జర్నల్ చెప్పలేకపోతోంది. మీకు తెలిసే వరకు పాత బ్యాకప్ నిల్వ దేన్నైనా అలాగే ఉంచుకోండి.
   *[other] { $days } వేర్వేరు రోజులకు చెందిన కొన్ని రికార్డింగ్‌లు ఏ బ్యాకప్‌లో ఉన్నాయో మీ జర్నల్ చెప్పలేకపోతోంది. మీకు తెలిసే వరకు పాత బ్యాకప్ నిల్వ దేన్నైనా అలాగే ఉంచుకోండి.
}

journal.cli.setup.narrate.step.warning = solstone journal setup: { $name } హెచ్చరిక: { $message }

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
    [one] ఇంకా మళ్ళీ ట్రాన్స్క్రిప్ట్ చేయలేని { $count } ట్రాన్స్క్రిప్ట్‌ను అలాగే ఉంచారు. అది దేని కోసం వేచి ఉందో ట్రాన్స్‌క్రిప్షన్ సెట్టింగ్‌లు చూపుతాయి. సిద్ధమయ్యాక దీన్ని మళ్ళీ రన్ చేయండి
   *[other] ఇంకా మళ్ళీ ట్రాన్స్క్రిప్ట్ చేయలేని { $count } ట్రాన్స్క్రిప్ట్‌లను అలాగే ఉంచారు. అవి దేని కోసం వేచి ఉన్నాయో ట్రాన్స్‌క్రిప్షన్ సెట్టింగ్‌లు చూపుతాయి. సిద్ధమయ్యాక దీన్ని మళ్ళీ రన్ చేయండి
}

journal.cli.backup.destination.concurrent = తనిఖీ సమయంలో బ్యాకప్ ఆన్ అయింది, కాబట్టి ఈ గమ్యం సేవ్ కాలేదు. { $error }

journal.cli.backup.destination.saved.unchecked = మీ బ్యాకప్ గమ్యం సేవ్ అయింది, కానీ మీ జర్నల్ దాన్ని తనిఖీ చేయలేకపోయింది. { $error }

journal.cli.importer.body.apple.space.estimate = ఈ దిగుమతికి సుమారు { $need } ఖాళీ చోటు అవసరం కావచ్చు. డిస్క్‌లో { $free } ఖాళీ చోటు ఉంది. అయినప్పటికీ దిగుమతి రన్ అవుతుంది.

journal.cli.signin.store.locked = మీ జర్నల్ నడుస్తున్న కంప్యూటర్‌లోని కీరింగ్ లాక్ అయి ఉంది. దాన్ని అన్‌లాక్ చేసి మళ్ళీ ప్రయత్నించండి.

journal.cli.signin.store.unavailable = మీ జర్నల్ నడుస్తున్న కంప్యూటర్‌లోని కీ స్టోర్‌ను ఇప్పుడు మీ జర్నల్ తెరవలేకపోతోంది. కాసేపట్లో మళ్ళీ ప్రయత్నించండి.

journal.cli.think.plan.muted = మ్యూట్ అయిన ఫాసెట్‌ల కోసం { $name } టాలెంట్‌ను దాటవేస్తోంది: { $facets }

journal.cli.think.plan.no.active = ఏ ఫాసెట్ యాక్టివ్‌గా లేనందున { $name } టాలెంట్‌ను దాటవేస్తోంది

journal.cli.transcribe.parakeet.not.installed = Parakeet మాటల ఫైళ్లు ఈ కంప్యూటర్‌లో లేవు. { $command } తో వాటిని డౌన్‌లోడ్ చేసి, తర్వాత దీన్ని మళ్ళీ రన్ చేయండి.

journal.cli.setup.clean.confirm.label.recognition.files = మాట, వచన గుర్తింపు ఫైల్‌లు

journal.cli.setup.clean.reason.journal.running = మీ జర్నల్ ఇంకా నడుస్తోంది. జర్నల్ యాప్‌ను పూర్తిగా మూసివేయండి, లేదా టర్మినల్‌లో స్టార్ట్ చేసి ఉంటే మీ జర్నల్‌ను ఆపండి, ఆపై ఈ కమాండ్‌ను మళ్ళీ రన్ చేయండి
