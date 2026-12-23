journal.cli.doctor.context.failed = doctor సందర్భాన్ని రిజల్వ్ చేయలేకపోయింది: { $error }

journal.cli.doctor.help = usage: { $syntax }{ $line_break }{ $line_break }{ $brand } డయాగ్నస్టిక్స్ నడపండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $indent }{ $help_option }{ $help_gap }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $indent }{ $verbose_option }{ $verbose_gap }ప్రతి తనిఖీ ఫలితాన్ని చూపించండి{ $line_break }{ $indent }{ $json_option }{ $json_gap }వచనానికి బదులు JSON చూపించండి{ $line_break }{ $indent }{ $jsonl_option }{ $jsonl_gap }వచనానికి బదులు ప్రతి పంక్తిలో ఒక JSON ఈవెంట్ చూపించండి{ $line_break }{ $indent }{ $port_option }{ $port_gap }తనిఖీ చేయాల్సిన పోర్ట్ (డిఫాల్ట్: { $port }){ $line_break }{ $indent }{ $readiness_option }{ $readiness_gap }సెటప్‌కు సిద్ధంగా ఉందో తెలుసుకోవడానికి తనిఖీలు నడపండి{ $line_break }{ $line_break }'{ $command }' అందుబాటులో లేకపోతే, ఈ సోర్స్ చెక్‌అవుట్ నుండి నేటివ్ doctor బిల్డ్ చేయండి:{ $line_break }{ $build_command }

journal.cli.doctor.usage.argument = usage: { $syntax }{ $line_break }{ $command }: లోపం: ఊహించని ఆర్గ్యుమెంట్

journal.cli.doctor.usage.formats = usage: { $syntax }{ $line_break }{ $command }: లోపం: { $json_flag } మరియు { $jsonl_flag } రెండూ కలిసి వాడలేరు

journal.cli.doctor.usage.port = usage: { $syntax }{ $line_break }{ $command }: లోపం: { $port_flag } కు పూర్ణాంకం కావాలి

journal.cli.doctor.backup.status.unconfigured = బ్యాకప్ కాన్ఫిగర్ కాలేదు

journal.cli.doctor.backup.status.off = బ్యాకప్ ఆఫ్

journal.cli.doctor.backup.status.no.attempt = బ్యాకప్ ఆన్; నమోదు అయిన ప్రయత్నం లేదు

journal.cli.doctor.backup.status.invalid.settings = బ్యాకప్ స్థితి అందుబాటులో లేదు: బ్యాకప్ సెట్టింగ్‌లు తప్పు

journal.cli.doctor.backup.status.invalid.switch = బ్యాకప్ స్థితి అందుబాటులో లేదు: ఆన్/ఆఫ్ సెట్టింగ్ తప్పు

journal.cli.doctor.backup.status.invalid.pause = బ్యాకప్ స్థితి అందుబాటులో లేదు: పాజ్ సెట్టింగ్ తప్పు

journal.cli.doctor.backup.status.unavailable.journal = బ్యాకప్ స్థితి అందుబాటులో లేదు: జర్నల్ చదవలేకపోయింది

journal.cli.doctor.backup.status.unavailable.settings = బ్యాకప్ స్థితి అందుబాటులో లేదు: సెట్టింగ్‌లను చదవడం సాధ్యం కాలేదు

journal.cli.doctor.capture.health.inspect = ప్రతి పరికరాన్ని పరిశీలించడానికి { $health_path } తెరవండి

journal.cli.doctor.capture.health.active = { $rollup }; మీ జర్నల్‌కు ఏదైనా జోడించిన ప్రతి పరికరంలో { $brand } యాప్ తాజాగా ఉంది

journal.cli.doctor.capture.health.no.senders = { $rollup }; { $brand } యాప్ మీ జర్నల్‌కు ఇంకా ఏదీ జోడించలేదు

journal.cli.doctor.capture.health.quiet = { $rollup }; నిరాకరించబడిన అప్‌లోడ్‌లు నమోదు కాలేదు; చివరి చేరవేత సమయాలకు పరికరాలు చూడండి

journal.cli.doctor.capture.health.data.unavailable = { $rollup }; పరికర కార్యకలాపం అందుబాటులో లేదు

journal.cli.doctor.capture.health.registry.unavailable = { $rollup }; పరికర జాబితా అందుబాటులో లేదు

journal.cli.doctor.client.binding.active = యాక్టివ్ క్లయింట్ records={ $records }; unbound=0; { $certificate_term } బైండింగ్‌నే పరిగణనలోకి తీసుకుంటుంది

journal.cli.doctor.client.delivery.stall.activity.unavailable = పరికర కార్యకలాపం అందుబాటులో లేదు

journal.cli.doctor.client.delivery.stall.list.unavailable = పరికర జాబితా అందుబాటులో లేదు

journal.cli.doctor.client.delivery.stall.quiet = నిరాకరించబడిన అప్‌లోడ్‌లు నమోదు కాలేదు; చివరి చేరవేత సమయాలకు పరికరాలు చూడండి

journal.cli.doctor.client.delivery.stall.inspect = నిరాకరించబడిన అప్‌లోడ్‌ను పరిశీలించడానికి { $health_path } తెరవండి

journal.cli.doctor.client.delivery.stall.no.senders = { $brand } యాప్ మీ జర్నల్‌కు ఇంకా ఏదీ జోడించలేదు

journal.cli.doctor.client.ingest.health.rejection = పరికరం { $device } స్వీకరణ విఫలమవుతోంది: { $reason }, { $since } నుండి { $attempts }x

journal.cli.doctor.client.ingest.health.healthy = స్వీకరణ విఫలమవుతున్న పరికరాలు లేవు

journal.cli.doctor.client.ingest.health.repair = పరికరాన్ని అప్‌డేట్ చేయండి లేదా రీస్టార్ట్ చేయండి, తర్వాత సరైన అప్‌లోడ్ నిరాకరణను క్లియర్ చేస్తుందో నిర్ధారించండి

journal.cli.doctor.client.transport.refusal.healthy = గత 7 రోజుల్లో ఏ పరికర అభ్యర్థనా నిరాకరించబడలేదు

journal.cli.doctor.client.transport.refusal.repair = ఇది పోయిన కనెక్షన్ కాదు, బిజీగా ఉన్న కనెక్షన్; ఇలాగే ఉంటే నివేదించండి

journal.cli.doctor.config.dir.readable.owner.unavailable = యూజర్ ఖాతా ప్రధాన డైరెక్టరీ దొరకలేదు: { $error }

journal.cli.doctor.config.dir.readable.config.writable = హోమ్ డైరెక్టరీలో, సర్వీస్ కాన్ఫిగరేషన్ డైరెక్టరీలో రాయవచ్చు ({ $path })

journal.cli.doctor.config.dir.readable.home.missing = హోమ్ డైరెక్టరీ లేదు: { $path }

journal.cli.doctor.config.dir.readable.home.unusable = హోమ్ డైరెక్టరీ చదవడానికి మరియు రాయడానికి వీలు లేదు: { $path }

journal.cli.doctor.config.dir.readable.config.will.create = హోమ్ డైరెక్టరీలో రాయవచ్చు. ఇన్‌స్టాలేషన్ { $path } సృష్టిస్తుంది

journal.cli.doctor.config.dir.readable.config.unwritable = సర్వీస్ కాన్ఫిగ్ డైరెక్టరీలో రాయలేం: { $path }

journal.cli.doctor.config.dir.readable.owner.windows = Windows యూజర్ ఖాతా ప్రధాన డైరెక్టరీని Windowsలో మాత్రమే చదవగలరు

journal.cli.doctor.config.restore = { $config_file } బాగుచేయండి లేదా బ్యాకప్ నుండి రీస్టోర్ చేయండి

journal.cli.doctor.default.stt.ready.backend = కాన్ఫిగర్ చేసిన backend { $backend }; parakeet సిద్ధత వర్తించదు

journal.cli.doctor.default.stt.ready.download = { $coreml } parakeet మోడల్ డౌన్‌లోడ్ కాలేదు — దీనితో తీసుకురండి: { $models_command }

journal.cli.doctor.default.stt.ready.other.model.ready = parakeet మోడల్ { $path } వద్ద సిద్ధంగా ఉంది

journal.cli.doctor.default.stt.ready.unsupported = ఈ ప్లాట్‌ఫామ్‌లో parakeet కు మద్దతు లేదు

journal.cli.doctor.device.day.listing.repair = ఆ రోజు డేటాను సింక్ చేసే పరికరానికి జర్నల్ దాన్ని చదవలేనని సమాచారం అందుతుంది. 2026-09 పరిష్కారానికి ముందు ఉన్న { $brand } యాప్ దాన్ని ఆఫ్‌లైన్‌గా చూపిస్తుంది. పేర్కొన్న ప్రవాహ డైరెక్టరీలో సెగ్మెంట్‌లను, వాటి { $events_file } ఫైల్‌లను పరిశీలించండి

journal.cli.doctor.device.day.listing.fault = రోజు { $day } ప్రవాహం { $stream } పరికరం { $device }: { $reason }

journal.cli.doctor.device.day.listing.streams.unbound = బైండ్ అయిన పరికర ప్రవాహాలు లేవు

journal.cli.doctor.device.day.listing.readable = బైండ్ అయిన ప్రతి పరికరానికీ జర్నల్ గత { $days } రోజులు చదవగలదు

journal.cli.doctor.devices.absent = రిజిస్టర్ అయిన పరికరాలు లేవు

journal.cli.doctor.devices.unavailable = పరికర నమోదులు అందుబాటులో లేవు: { $error }

journal.cli.doctor.disk.space.package.install = ప్యాకేజీ ఇన్‌స్టాల్ అప్‌డేట్ అయినప్పుడు అదే చోట భర్తీ అవుతుంది, కాబట్టి రెండో కాపీ అవసరం లేదు

journal.cli.doctor.disk.space.space.inspect = { $path } వద్ద ఖాళీ చోటు పరిశీలించలేకపోయింది: { $error }

journal.cli.doctor.disk.space.size.unreadable = { $path } వద్ద ఇన్‌స్టాల్ ట్రీ కొలవలేకపోయింది: { $error }

journal.cli.doctor.disk.space.root.unresolved = ఇన్‌స్టాల్ bin డైరెక్టరీ నుండి ఇన్‌స్టాల్ రూట్ రిజల్వ్ చేయలేకపోయింది: { $path }

journal.cli.doctor.disk.space.space.unreadable = { $path } వద్ద ఖాళీ చోటు చదవలేకపోయింది

journal.cli.doctor.disk.space.space.available = { $path } ఉన్న ఫైల్‌సిస్టమ్‌లో { $free_gib } { $gib } ఖాళీ ఉంది (ఈ ఇన్‌స్టాలేషన్ రెండో కాపీకి, అదనపు ఖాళీకి కలిపి { $required_gib } { $gib })

journal.cli.doctor.disk.space.size.overflow = { $path } వద్ద ఇన్‌స్టాల్ ట్రీ పరిమాణం ఓవర్‌ఫ్లో

journal.cli.doctor.disk.space.space.low = { $path } ఉన్న ఫైల్‌సిస్టమ్‌లో { $free_gib } { $gib } మాత్రమే ఖాళీగా ఉంది. ఈ ఇన్‌స్టాలేషన్ రెండో కాపీకి, అదనపు ఖాళీకి కలిపి { $required_gib } { $gib } కావాలి

journal.cli.doctor.disk.space.layout.unsupported = రిజల్వ్ అయిన ఇన్‌స్టాల్ రూట్ లేఅవుట్ ఇన్‌స్టాల్ ట్రీ కాదు

journal.cli.doctor.journal.absent = లోకల్ జర్నల్ లేదు

journal.cli.doctor.journal.caught.up.coverage.unavailable = { $day } న రోజువారీ యూనిట్ కవరేజ్ తేల్చలేకపోయింది: { $error }

journal.cli.doctor.journal.caught.up.backlog.unavailable = పూర్తిగా తేల్చలేకపోయింది; బ్యాక్‌లాగ్ చదవడం విఫలమైంది: { $error }

journal.cli.doctor.journal.caught.up.definitions.unavailable = పూర్తిగా తేల్చలేకపోయింది; రోజువారీ ప్రాసెస్ నిర్వచనాలను కనుగొనడం సాధ్యం కాలేదు: { $error }

journal.cli.doctor.journal.caught.up.facets.day.unavailable = పూర్తిగా తేల్చలేకపోయింది; { $day } కు యాక్టివ్ ఫాసెట్‌లను తనిఖీ చేయలేకపోయింది: { $error }

journal.cli.doctor.journal.caught.up.chronicle.unavailable = పూర్తిగా తేల్చలేకపోయింది; chronicle చదవలేకపోయింది: { $error }

journal.cli.doctor.journal.caught.up.chronicle.entry.unavailable = పూర్తిగా తేల్చలేకపోయింది; chronicle ఎంట్రీ చదవలేకపోయింది: { $error }

journal.cli.doctor.journal.caught.up.configs.unavailable = పూర్తిగా తేల్చలేకపోయింది; రోజువారీ కాన్ఫిగ్‌లను చదవడం సాధ్యం కాలేదు: { $error }

journal.cli.doctor.journal.caught.up.units.entry.unavailable = పూర్తిగా తేల్చలేకపోయింది; { $day } కు రోజువారీ యూనిట్ ఎంట్రీ చదవలేకపోయింది: { $error }

journal.cli.doctor.journal.caught.up.units.unavailable = పూర్తిగా తేల్చలేకపోయింది; { $day } కు రోజువారీ యూనిట్‌ల డైరెక్టరీ చదవలేకపోయింది: { $error }

journal.cli.doctor.journal.caught.up.facets.unavailable = పూర్తిగా తేల్చలేకపోయింది; ఫాసెట్‌లను చదవడం సాధ్యం కాలేదు: { $error }

journal.cli.doctor.journal.caught.up.unit.invalid = పూర్తిగా తేల్చలేకపోయింది; రోజు { $day } న ఆకృతి తప్పు రోజువారీ యూనిట్ ఫైల్ { $file_name }: { $source }

journal.cli.doctor.journal.caught.up.unit.unreadable = పూర్తిగా తేల్చలేకపోయింది; రోజు { $day } న చదవలేని రోజువారీ యూనిట్ ఫైల్ { $file_name }: { $source }

journal.cli.doctor.journal.caught.up.unit.identity = రోజు { $day } న రోజువారీ యూనిట్ ఫైల్ { $file_name } చదవలేకపోయింది: నమోదు గుర్తింపు దాని పాత్‌తో సరిపోలడం లేదు

journal.cli.doctor.journal.caught.up.unit.version = రోజు { $day } న రోజువారీ యూనిట్ ఫైల్ { $file_name } చదవలేకపోయింది: మద్దతు లేని నమోదు వెర్షన్ { $version }

journal.cli.doctor.journal.caught.up.outside.backlog = { $day } న ఇటీవలి బ్యాక్‌లాగ్ బయట రోజువారీ యూనిట్

journal.cli.doctor.journal.caught.up.inspect = వేచి ఉన్న పనులు, నిర్ధారించాల్సిన ఖర్చులు ఏమైనా ఉన్నాయో చూడటానికి స్థితి పేజీని తెరవండి. పాత రోజుకు ఈరోజు తర్వాత ప్రాధాన్యం ఇవ్వాలంటే దాన్ని మళ్ళీ ప్రాసెస్ చేయండి

journal.cli.doctor.journal.caught.up.inventory.fix = వేచి ఉన్న పనులు, తర్వాత ఏం చేయాలో చూడటానికి స్థితి పేజీని తెరవండి

journal.cli.doctor.journal.caught.up.repair = { $doctor_command } మళ్ళీ నడపండి. సమస్య అలాగే ఉంటే మీ జర్నల్ లాగ్‌లను సరిచూడండి

journal.cli.doctor.journal.caught.up.inventory.waiting = మొత్తం జర్నల్ పరిశీలన ఇంకా నివేదించలేదు

journal.cli.doctor.journal.caught.up.inventory.unavailable = మొత్తం జర్నల్ పరిశీలన అందుబాటులో లేదు: { $error }

journal.cli.doctor.journal.dir.writable.parent.unwritable = జర్నల్ డైరెక్టరీ లేదు. దానికి పైన ఉన్న అత్యంత దగ్గరి డైరెక్టరీలో రాయలేరు: { $path }

journal.cli.doctor.journal.dir.writable.parent.writable = జర్నల్ డైరెక్టరీ లేదు; పేరెంట్ { $path } రాయగలది

journal.cli.doctor.journal.dir.writable.unwritable = జర్నల్ డైరెక్టరీలో రాయలేం: { $path }

journal.cli.doctor.journal.dir.writable.writable = జర్నల్ డైరెక్టరీ రాయగలది: { $path }

journal.cli.doctor.journal.dir.writable.not.directory = జర్నల్ పాత్ ఉంది కానీ అది డైరెక్టరీ కాదు: { $path }

journal.cli.doctor.journal.dir.writable.move = { $path } తరలించండి లేదా తీసివేయండి, తర్వాత మళ్ళీ నడపండి

journal.cli.doctor.journal.sources.readable.inspect.folders = పైన పేరు ఉన్న రోజు ఫోల్డర్‌లు సరిచూడండి — క్యాలెండర్ తేదీ కాని పేరు జర్నల్ ప్రాసెస్ చేయగల రోజు కాదు

journal.cli.doctor.journal.sources.readable.stats.missing = తనిఖీ చేయలేకపోయింది — చదవాల్సిన గణాంకాలు లేవు

journal.cli.doctor.journal.sources.readable.stats.invalid = తనిఖీ చేయలేకపోయింది — గణాంకాలు చదవలేం

journal.cli.doctor.journal.sources.readable.stats.predates = తనిఖీ చేయలేకపోయింది — గణాంకాలు ఈ వెర్షన్ కంటే ముందు నాటివి

journal.cli.doctor.journal.sources.readable.repair.files = పైన పేరు ఉన్న ఫైల్‌ను బాగుచేయండి, తర్వాత ఇప్పటికే అయిపోయిన జాబితా రోజు ఒక్కోదానికి { $reprocess_command } నడపండి

journal.cli.doctor.journal.sources.readable.reprocess = ఇప్పటికే అయిపోయిన జాబితా రోజు ఒక్కోదానికి { $reprocess_command } నడపండి

journal.cli.doctor.journal.sources.readable.healthy = చివరి స్కాన్‌లో చదవలేని రోజులు కనబడలేదు

journal.cli.doctor.launchd.stale.plist.invalid = plist పార్స్ చేయలేకపోయింది: { $plist_error }: { $error }

journal.cli.doctor.launchd.stale.plist.absent = launchd plist లేదు

journal.cli.doctor.launchd.stale.plist.target.exists = launchd plist టార్గెట్ ఉంది ({ $path })

journal.cli.doctor.launchd.stale.plist.arguments.missing = plist లో { $plist_argument } లేదు

journal.cli.doctor.launchd.stale.plist.target.missing = plist లేని ఎగ్జిక్యూటబుల్‌ను చూపుతోంది: { $path }

journal.cli.doctor.launchd.stale.plist.repair.managed = పాతబడిన ఈ plist తీసివేయడానికి { $uninstall_command } నడపండి, తర్వాత జర్నల్ యాప్ తెరవండి

journal.cli.doctor.launchd.stale.plist.repair.manual = { $path } పాత్‌ను పరిశీలించి, దాన్ని ఏది సృష్టించిందో స్పష్టంగా తెలియకపోతే అక్కడే ఉంచండి; ఆశించిన ఫార్మాట్‌కు సరిపోయే సాధారణ XML plist లను మాత్రమే { $uninstall_command } తొలగిస్తుంది

journal.cli.doctor.local.bin.solstone.reachable.file.missing = { $path } లేదు

journal.cli.doctor.local.bin.solstone.reachable.file.invalid = { $path } ఫైల్ కాదు

journal.cli.doctor.local.bin.solstone.reachable.path.ready = { $wrapper_path } { $path_variable } మీద { $path } వద్ద ఉంది

journal.cli.doctor.local.bin.solstone.reachable.symlink.ready = { $wrapper_path } { $path_variable } { $brand } ను { $path } వద్ద సింలింక్ చేస్తుంది

journal.cli.doctor.local.bin.solstone.reachable.windows.terminal = కొత్త టర్మినల్ విండో తెరిచి మళ్ళీ ప్రయత్నించండి; { $brand } ఇంకా కనబడకపోతే జర్నల్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి

journal.cli.doctor.local.bin.solstone.reachable.path.mismatch = { $path_variable } { $brand } { $resolved } కు రిజల్వ్ అవుతుంది, ఊహించినది { $expected }

journal.cli.doctor.local.bin.solstone.reachable.windows.path.priority = మీ { $path_variable } మీద { $other_dir } కంటే ముందు { $install_dir } ను పెట్టండి

journal.cli.doctor.local.bin.solstone.reachable.path.repair = { $path_variable } మీద { $bin_dir } ను ముందు పెట్టండి, లేదా నిర్వహించే ర్యాపర్‌ను మళ్ళీ సూచించడానికి { $setup_command } నడపండి

journal.cli.doctor.local.bin.solstone.reachable.windows.repair = { $executable } రీస్టోర్ చేయడానికి జర్నల్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి

journal.cli.doctor.local.bin.solstone.reachable.wrapper.install = నిర్వహించే { $brand } ర్యాపర్ ఇన్‌స్టాల్ చేయడానికి { $setup_command } నడపండి

journal.cli.doctor.local.bin.solstone.reachable.path.absent = { $brand } { $path_variable } మీద లేదు

journal.cli.doctor.local.bin.solstone.reachable.windows.ready = { $brand } { $path_variable } మీద { $path } వద్ద ఉంది

journal.cli.doctor.orphan.segment.pdf.repair = PDF అసలు ప్రతి పక్కన చదవగల { $transcript_file } చేర్చండి, తర్వాత { $doctor_command } మళ్ళీ నడపండి

journal.cli.doctor.orphan.segment.pdf.clear = ముడి PDF అసలు ప్రతులన్నిటికీ చదవగల డాక్యుమెంట్ ట్రాన్స్‌క్రిప్ట్‌లు ఉన్నాయి

journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable = chronicle డైరెక్టరీ అందుబాటులో లేదు

journal.cli.doctor.parakeet.cpp.stt.ready.backend.not.selected = కాన్ఫిగర్ చేసిన backend { $backend_name } కాదు; తనిఖీ వర్తించదు

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.install = { $runtime_file } ఇచ్చే సిస్టమ్ { $openmp } రన్‌టైమ్ ఇన్‌స్టాల్ చేయండి, తర్వాత { $doctor_command } మళ్ళీ నడపండి

journal.cli.doctor.parakeet.cpp.stt.ready.install = { $backend_name } సిద్ధంగా లేదు: { $provider_command } తో మాట మోడల్ డౌన్‌లోడ్ చేయండి, లేదా బండిల్ చేసిన సహాయకం లేకపోతే జర్నల్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి

journal.cli.doctor.parakeet.cpp.stt.ready.binary.unavailable = { $backend_name } బైనరీ స్టార్ట్ కాలేదు

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.unavailable = { $backend_name } స్టార్ట్ కాలేదు: { $openmp } రన్‌టైమ్ అందుబాటులో లేదు ({ $runtime_file })

journal.cli.doctor.parakeet.cpp.stt.ready.unsupported = { $backend_name } కు linux మరియు windows మీద మాత్రమే మద్దతు ఉంది

journal.cli.doctor.parakeet.cpp.stt.ready.ready = { $backend_name } సిద్ధంగా ఉంది (బండిల్ చేసిన సహాయకం ఉంది, మోడల్ ఇన్‌స్టాల్ అయింది, సహాయకం అందుబాటులో ఉంది)

journal.cli.doctor.parakeet.cpp.stt.ready.online = { $backend_name } సిద్ధంగా ఉంది (సహాయకం, మోడల్ సంతకం చేసిన ప్యాకేజీతో సరిపోతున్నాయి; సహాయకం అందుబాటులో ఉంది)

journal.cli.doctor.parakeet.helper.start = { $parakeet } సహాయకం అందుబాటులో లేదు; మీ జర్నల్ స్టార్ట్ చేయండి: { $start_command }

journal.cli.doctor.parakeet.helper.unreachable = { $parakeet } సహాయకం అందుబాటులో లేదు: { $error }

journal.cli.doctor.parakeet.helper.missing = { $parakeet } సహాయకం అందుబాటులో లేదు: మీ జర్నల్ నడుస్తోంది, కానీ సహాయకం నడవడం లేదు

journal.cli.doctor.parakeet.helper.offline = { $parakeet } సహాయకం అందుబాటులో లేదు: మీ జర్నల్ నడవడం లేదు

journal.cli.doctor.path.repair = { $path } యొక్క ఓనర్‌షిప్/అనుమతులు సరిచేయండి

journal.cli.doctor.sense.dispatch.clear = చివరి విజయవంతమైన హ్యాండ్లర్ సింక్ నుండి Sense డిస్పాచ్ లోపాలు లేవు

journal.cli.doctor.sense.dispatch.count.out.of.range = Sense స్థితి అసంపూర్ణం: డిస్పాచ్ లోపం లెక్క మద్దతు ఉన్న పరిధి బయట ఉంది

journal.cli.doctor.sense.dispatch.count.invalid = Sense స్థితి అసంపూర్ణం: సరైన ఋణాత్మకం కాని డిస్పాచ్ లోపాల సంఖ్య లేదు

journal.cli.doctor.service.absent = లోకల్ జర్నల్ సర్వీస్ లేదు

journal.cli.doctor.service.identity.repair.force = ఈ ఇన్‌స్టాల్ నుండి సర్వీస్‌ను రిఫ్రెష్ చేయడానికి { $setup_command } నడపండి

journal.cli.doctor.service.identity.repair = సర్వీస్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయడానికి { $setup_command } నడపండి

journal.cli.doctor.service.identity.target.current = సర్వీస్ టార్గెట్ ప్రస్తుత ఇన్‌స్టాల్‌తో సరిపోతుంది: { $raw } -> { $path }

journal.cli.doctor.service.identity.windows.current = సర్వీస్ టార్గెట్ ప్రస్తుత ఇన్‌స్టాల్‌తో సరిపోతుంది: { $command }

journal.cli.doctor.service.identity.windows.mismatch = సర్వీస్ టార్గెట్ సరిపోలడం లేదు: { $mismatch }

journal.cli.doctor.service.identity.target.mismatch = సర్వీస్ టార్గెట్ సరిపోలడం లేదు: { $raw } { $resolved } కు రిజల్వ్ అవుతుంది, ఊహించినది { $expected }

journal.cli.doctor.service.identity.target.absent = సర్వీస్ యూనిట్ ఆకృతి తప్పు: { $path } లో ఎగ్జిక్యూటబుల్ టార్గెట్ లేదు

journal.cli.doctor.service.registration.unreadable = జర్నల్ సర్వీస్ రిజిస్ట్రేషన్ చదవలేకపోయింది — { $reason }

journal.cli.doctor.service.running.running = జర్నల్ సర్వీస్ నడుస్తోంది

journal.cli.doctor.service.running.unit.failed = జర్నల్ సర్వీస్ యూనిట్ విఫలమైంది

journal.cli.doctor.service.running.registration.no.reader = సర్వీస్ రిజిస్ట్రేషన్‌కు రీడర్ లేదు

journal.cli.doctor.service.running.pid.invalid = ప్రోబ్ చైల్డ్ PID ప్రాసెస్-గ్రూప్ ఐడి లో ఇమడదు

journal.cli.doctor.service.running.logs = { $logs_command } నడపండి

journal.cli.doctor.service.running.restart = { $restart_command } నడపండి; అలాగే ఉంటే { $logs_command } నడపండి

journal.cli.doctor.service.running.start = { $start_command } నడపండి

journal.cli.doctor.service.running.stopped = సర్వీస్ ఇన్‌స్టాల్ అయి ఉంది కానీ నడవడం లేదు

journal.cli.doctor.skill.state.link.missing = { $skill } { $path } వద్ద లేదు

journal.cli.doctor.skill.state.link.foreign = { $skill } { $path } వద్ద వేరే చోటుకు చూపుతోంది

journal.cli.doctor.skill.state.directories.missing = రూటర్ skill డైరెక్టరీలు అందుబాటులో లేవు

journal.cli.doctor.skill.state.checkout.required = రూటర్ skill స్థితి సోర్స్ చెక్‌అవుట్‌లో మాత్రమే అందుబాటులో ఉంటుంది

journal.cli.doctor.skill.state.links.ready = రూటర్ skill‌లు { $brand }, journal ఇన్‌స్టాల్ అయి తాజాగా ఉన్నాయి

journal.cli.doctor.skill.state.install = { $skills_command } నడపండి

journal.cli.doctor.skill.state.link.stale = { $path } వద్ద పాతబడిన రూటర్ skill లింక్

journal.cli.doctor.supervisor.conflict.clear = macOS సూపర్‌వైజర్ సంఘర్షణ లేదు (స్థానిక తనిఖీ: బయటి లాంచర్ స్కాన్ మాత్రమే; పోటీ KeepAlive లాంచర్ కనబడలేదు)

journal.cli.doctor.supervisor.conflict.unsupported = windows మీద మద్దతు లేదు

journal.cli.doctor.task.pace.about.cap = ఒక పని ఎక్కువ సేపు నడుస్తోంది; అది తన cap దాటితే స్వయంచాలకంగా ఆగుతుంది — అలాగే ఉంటే తప్ప చర్య అవసరం లేదు

journal.cli.doctor.task.pace.status.unavailable = సూపర్‌వైజర్ స్థితి అందుబాటులో లేదు

journal.cli.doctor.task.pace.healthy = పనులు అనుకున్న సమయానికి సాగుతున్నాయి

journal.cli.doctor.task.queue.holds.clear = పని పార్టిషన్ నమోదులన్నీ శుభ్రంగా ఉన్నాయి

journal.cli.doctor.task.queue.holds.absent = ఇన్-ఫ్లైట్ లేదా నిలిచి ఉన్న పని పార్టిషన్ నమోదులు లేవు

journal.cli.doctor.unretryable.transcribe.input.clear = జర్నల్ దానంతట అది మళ్ళీ ప్రయత్నించని 0 రికార్డింగ్‌లు (హ్యాండ్లర్: { $handler }, { $reason_key }: { $reason_code })

journal.cli.doctor.unretryable.transcribe.input.open = { $path } తెరవలేకపోయింది: { $error }

journal.cli.doctor.unretryable.transcribe.input.read = { $path } చదవలేకపోయింది: { $error }

journal.cli.doctor.unretryable.transcribe.input.directory.unreadable = సెగ్మెంట్ డైరెక్టరీ { $path } చదవలేకపోయింది: { $error }

journal.cli.doctor.unretryable.transcribe.input.entry.unreadable = { $path } లో సెగ్మెంట్ ఎంట్రీ చదవలేకపోయింది: { $error }

journal.cli.doctor.unretryable.transcribe.input.scan.failed = జర్నల్ దానంతట అది మళ్ళీ ప్రయత్నించని రికార్డింగ్‌లు ఎన్నో తేల్చలేకపోయింది ({ $reason })

journal.cli.doctor.unretryable.transcribe.input.segments.unreadable = { $day } రోజు సెగ్మెంట్‌లను జాబితా చేయడం సాధ్యం కాలేదు: { $error }

journal.cli.doctor.unretryable.transcribe.input.days.unreadable = chronicle రోజులను చదవడం సాధ్యం కాలేదు: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.unavailable = { $path } లో మొదటి వరుస నిర్ధారించలేం లేదా బైట్ పరిమితి దాటింది

journal.cli.doctor.unretryable.transcribe.input.row.large = { $path } లో మొదటి వరుస బైట్ పరిమితి దాటింది

journal.cli.doctor.unretryable.transcribe.input.row.json = { $path } లో మొదటి వరుస సరైన json కాదు: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.encoding = { $path } లో మొదటి వరుస సరైన utf-8 కాదు: { $error }

journal.cli.doctor.unretryable.transcribe.input.identity.invalid = { $path } లో సెగ్మెంట్ గుర్తింపు తప్పు: { $error }

journal.cli.doctor.unretryable.transcribe.input.handler.missing = { $path }లోని ప్రాసెసింగ్ నమోదులో handler ఫీల్డ్ లేదు

journal.cli.doctor.brain.age.unknown = తెలియదు

journal.cli.doctor.brain.no.component = ఏదీ లేదు

journal.cli.doctor.brain.report = { $headline }; { $state_key }={ $state }; { $reason_key }={ $reason }; { $component_key }={ $component }; { $age_key }={ $age }

journal.cli.doctor.brain.unknown = తెలియదు: ఆలోచన స్థితి అందుబాటులో లేదు

journal.cli.doctor.brain.unknown.reason = తెలియదు: { $reason }

journal.cli.doctor.index.fix.checking = సెర్చ్ దీన్ని తానే తనిఖీ చేస్తోంది; నష్టం నిర్ధారిస్తే మళ్ళీ బిల్డ్ చేస్తుంది; వివరాల కోసం { $command } నడపండి

journal.cli.doctor.index.fix.deletions = సెర్చ్ ఈ తీసివేతలను మళ్ళీ ప్రయత్నిస్తూనే ఉంది; వివరాల కోసం { $command } నడపండి

journal.cli.doctor.index.fix.errors = { $command } నడపండి మరియు దాని లోపాలు సరిచూడండి

journal.cli.doctor.index.fix.failed.files = సెర్చ్ ఈ అప్‌డేట్‌లను రోజువారీ తనిఖీలో మళ్ళీ ప్రయత్నిస్తుంది; వివరాల కోసం { $command } నడపండి

journal.cli.doctor.index.fix.failed.work = సెర్చ్ ఈ పనిని ప్రతి గంటా మళ్ళీ ప్రయత్నిస్తుంది; వివరాల కోసం { $command } నడపండి

journal.cli.doctor.index.fix.full = { $command } నడపండి

journal.cli.doctor.index.fix.rebuild = నష్టం నిర్ధారిస్తే సెర్చ్ తన ఇండెక్స్‌ను మీ జర్నల్ నుండి మళ్ళీ బిల్డ్ చేస్తుంది; అలాగే ఉంటే { $command } నడపండి

journal.cli.doctor.index.fix.reset = { $command } నడపండి

journal.cli.doctor.index.fix.upgrade = { $brand } ను కొత్త వెర్షన్‌కు అప్‌డేట్ చేయండి

journal.cli.doctor.index.fix.warnings = { $command } నడపండి మరియు దాని హెచ్చరికలు సరిచూడండి

journal.cli.doctor.storage.privacy.choice = ఈ కంప్యూటర్‌లోని ఇతర ఖాతాల వారు మీ జర్నల్‌ను చదవగల అవకాశం ఉంది. ఈ డ్రైవ్‌లో దాని ఫోల్డర్‌ను ప్రైవేట్‌గా చేయడం సాధ్యం కాలేదు. ఇక్కడే ఉంచవచ్చు లేదా ఫోల్డర్‌లను ప్రైవేట్‌గా ఉంచే డ్రైవ్‌కు తరలించవచ్చు. ఇక్కడే ఉంచాలంటే మీ జర్నల్ స్థితి పేజీలో ఆ ఎంపికను ఎంచుకోండి.

journal.cli.doctor.backlog.pending = వేచి ఉంది: { $days }

journal.cli.doctor.backlog.stuck = ఇరుక్కుంది: { $days }

journal.cli.doctor.backlog.unknown = తెలియదు: { $days }

journal.cli.doctor.device.refusal.count = { $quantity ->
    [one] పరికరం { $device } ఒక అభ్యర్థన నిరాకరించబడింది: { $reason }, { $last_seen } వరకు { $attempts }x
   *[other] పరికరం { $device } అభ్యర్థనలు నిరాకరించబడ్డాయి: { $reason }, { $last_seen } వరకు { $attempts }x
}

journal.cli.doctor.facet.fix = { $unrouted_quantity ->
    [one] ఆ సెగ్మెంట్ కార్యకలాప జాబితాల్లో లేదు; ఫాసెట్ డిక్లరేషన్‌లను `{ $doctor_command }` తో సరిచూడండి మరియు ఇటీవలి sense రన్‌లను `{ $logs_command }` తో సరిచూడండి
   *[other] ఆ సెగ్మెంట్‌లు కార్యకలాప జాబితాల్లో లేవు; ఫాసెట్ డిక్లరేషన్‌లను `{ $doctor_command }` తో సరిచూడండి మరియు ఇటీవలి sense రన్‌లను `{ $logs_command }` తో సరిచూడండి
}

journal.cli.doctor.facet.no.active = ఇటీవలి రోజుల్లో యాక్టివ్ సెగ్మెంట్‌లు లేవు

journal.cli.doctor.facet.routed = { $active_quantity ->
    [one] { $since } నుండి { $active } యాక్టివ్ సెగ్మెంట్‌లో ఒక ఫాసెట్ కింద ఉంచినవి: { $routed }
   *[other] { $since } నుండి { $active } యాక్టివ్ సెగ్మెంట్‌లలో ఒక ఫాసెట్ కింద ఉంచినవి: { $routed }
}

journal.cli.doctor.facet.unrouted = { $active_quantity ->
    [one] { $since } నుండి { $active } యాక్టివ్ సెగ్మెంట్‌లో { $unrouted } { $unrouted_quantity ->
        [one] ఏ ఫాసెట్ కిందా దాఖలు కాలేదు
       *[other] ఏ ఫాసెట్ కిందా దాఖలు కాలేదు
    }
   *[other] { $since } నుండి { $active } యాక్టివ్ సెగ్మెంట్‌లలో { $unrouted } { $unrouted_quantity ->
        [one] ఏ ఫాసెట్ కిందా దాఖలు కాలేదు
       *[other] ఏ ఫాసెట్ కిందా దాఖలు కాలేదు
    }
}

journal.cli.doctor.orphan.pdf.found = { $quantity ->
    [one] చదవగల డాక్యుమెంట్ ట్రాన్స్క్రిప్ట్ లేని { $count } ముడి PDF అసలు ప్రతి: { $paths }
   *[other] చదవగల డాక్యుమెంట్ ట్రాన్స్క్రిప్ట్ లేని { $count } ముడి PDF అసలు ప్రతులు: { $paths }
}

journal.cli.doctor.service.crash.list = క్రాష్-లూప్: { $services }

journal.cli.doctor.service.restart.attempts = { $quantity ->
    [one] { $name } ({ $attempts } రీస్టార్ట్ ప్రయత్నం)
   *[other] { $name } ({ $attempts } రీస్టార్ట్ ప్రయత్నాలు)
}

journal.cli.doctor.status.error = ERROR

journal.cli.doctor.status.fail = FAIL

journal.cli.doctor.status.ok = OK

journal.cli.doctor.status.skip = SKIP

journal.cli.doctor.status.warn = WARN

journal.cli.doctor.summary = { $total_quantity ->
    [one] doctor: { $total } తనిఖీ, { $failed } విఫలమైంది, { $warnings } { $warning_quantity ->
        [one] హెచ్చరిక
       *[other] హెచ్చరికలు
    }, { $skipped } దాటవేయబడింది, { $errors } { $error_quantity ->
        [one] లోపం
       *[other] లోపాలు
    }
   *[other] doctor: { $total } తనిఖీలు, { $failed } విఫలమైంది, { $warnings } { $warning_quantity ->
        [one] హెచ్చరిక
       *[other] హెచ్చరికలు
    }, { $skipped } దాటవేయబడింది, { $errors } { $error_quantity ->
        [one] లోపం
       *[other] లోపాలు
    }
}

journal.cli.doctor.transcription.unretryable = { $quantity ->
    [one] జర్నల్ దానంతట అది మళ్ళీ ప్రయత్నించని { $count } రికార్డింగ్ ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
   *[other] జర్నల్ దానంతట అది మళ్ళీ ప్రయత్నించని { $count } రికార్డింగ్‌లు ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
}

journal.cli.doctor.check.deferred = వాయిదాలో ఉన్న తనిఖీ సెట్: { $set }

journal.cli.doctor.execution.error = తనిఖీ అమలు విఫలమైంది: { $kind }

journal.cli.doctor.execution.error.detail = తనిఖీ అమలు విఫలమైంది: { $kind }: { $error }

journal.cli.doctor.platform.unsupported = { $platform } మీద మద్దతు లేదు

journal.cli.doctor.progress.check = { $seconds } సె { $name }ను తనిఖీ చేస్తోంది

journal.cli.doctor.progress.hash = { $seconds } సె { $member } ధృవీకరిస్తోంది: { $total } { $megabytes } లో { $hashed }

journal.cli.doctor.service.conflict.warning = మీ జర్నల్ మార్చే ముందు macos సూపర్‌వైజర్ కాన్ఫ్లిక్ట్ హెచ్చరికను పరిష్కరించండి

journal.cli.doctor.supervisor.conflict.repair = { $quantity ->
    [one] బయటి లాంచర్‌ను తీసివేయండి, టార్గెట్ { $app_path }: { $commands }; తర్వాత { $doctor_command } మళ్ళీ నడపండి
   *[other] బయటి లాంచర్‌లను తీసివేయండి, టార్గెట్ { $app_path }: { $commands }; తర్వాత { $doctor_command } మళ్ళీ నడపండి
}

journal.cli.doctor.supervisor.conflict.report = { $quantity ->
    [one] macOS సూపర్‌వైజర్ సంఘర్షణ: { $count } బయటి { $keep_alive } లాంచర్ టార్గెట్ { $app_path }
   *[other] macOS సూపర్‌వైజర్ సంఘర్షణ: { $count } బయటి { $keep_alive } లాంచర్‌లు టార్గెట్ { $app_path }
}

journal.cli.doctor.supervisor.conflict.resolve = { $quantity ->
    [one] ముందు macOS సూపర్‌వైజర్ సంఘర్షణను పరిష్కరించండి: బయటి లాంచర్‌ను తీసివేయండి, టార్గెట్ { $app_path }: { $commands }; తర్వాత { $doctor_command } మళ్ళీ నడపండి
   *[other] ముందు macOS సూపర్‌వైజర్ సంఘర్షణను పరిష్కరించండి: బయటి లాంచర్‌లను తీసివేయండి, టార్గెట్ { $app_path }: { $commands }; తర్వాత { $doctor_command } మళ్ళీ నడపండి
}

journal.cli.doctor.parakeet.helper.status.unreachable = { $cause ->
    [absent] { $parakeet } సహాయకం అందుబాటులో లేదు: ఏ ప్రాసెస్ లిజన్ చేయడం లేదు
    [unknown] { $parakeet } సహాయకం అందుబాటులో లేదు: ఏదైనా లిజన్ చేస్తోందో చెప్పలేం
    [runtime] { $parakeet } సహాయకం అందుబాటులో లేదు: ఏదీ సమాధానం ఇవ్వలేదు
    [timeout] { $parakeet } సహాయకం అందుబాటులో లేదు: సమాధానం రావడానికి ఎక్కువ సేపు పట్టింది
   *[transport] { $parakeet } సహాయకం అందుబాటులో లేదు: కనెక్షన్ తెగిపోయింది
}

journal.cli.doctor.sense.dispatch.capped.reason = చివరి విజయవంతమైన హ్యాండ్లర్ సింక్ నుండి కనీసం 99 Sense డిస్పాచ్ లోపాలు; ఇటీవలి కారణం: { $reason }

journal.cli.doctor.sense.dispatch.capped.unknown = చివరి విజయవంతమైన హ్యాండ్లర్ సింక్ నుండి కనీసం 99 Sense డిస్పాచ్ లోపాలు; ఇటీవలి కారణం అందుబాటులో లేదు

journal.cli.doctor.sense.dispatch.errors.reason = { $quantity ->
    [one] చివరి విజయవంతమైన హ్యాండ్లర్ సింక్ నుండి { $count } Sense డిస్పాచ్ లోపం; ఇటీవలి కారణం: { $reason }
   *[other] చివరి విజయవంతమైన హ్యాండ్లర్ సింక్ నుండి { $count } Sense డిస్పాచ్ లోపాలు; ఇటీవలి కారణం: { $reason }
}

journal.cli.doctor.sense.dispatch.errors.unknown = { $quantity ->
    [one] చివరి విజయవంతమైన హ్యాండ్లర్ సింక్ నుండి { $count } Sense డిస్పాచ్ లోపం; ఇటీవలి కారణం అందుబాటులో లేదు
   *[other] చివరి విజయవంతమైన హ్యాండ్లర్ సింక్ నుండి { $count } Sense డిస్పాచ్ లోపాలు; ఇటీవలి కారణం అందుబాటులో లేదు
}

journal.cli.doctor.sense.dispatch.unreachable = { $cause ->
    [absent] Sense డిస్పాచ్ స్థితిని నిర్ధారించలేకపోయాం: ఏ ప్రాసెస్ లిజన్ చేయడం లేదు
    [unknown] Sense డిస్పాచ్ స్థితిని నిర్ధారించలేకపోయాం: ఏదైనా ప్రాసెస్ లిజన్ చేస్తోందో తెలియదు
    [runtime] Sense డిస్పాచ్ స్థితిని నిర్ధారించలేకపోయాం: ఏదీ సమాధానం ఇవ్వలేదు
    [timeout] Sense డిస్పాచ్ స్థితిని నిర్ధారించలేకపోయాం: సమాధానం రావడానికి ఎక్కువ సేపు పట్టింది
   *[transport] Sense డిస్పాచ్ స్థితిని నిర్ధారించలేకపోయాం: కనెక్షన్ తెగిపోయింది
}

journal.cli.doctor.service.running.unreachable = { $cause ->
    [absent] స్థితి తీసుకురాలేకపోయింది: ఏ లిజనర్ లేదు
    [unknown] స్థితి తీసుకురాలేకపోయింది: ఏ లిజనర్ ఉందో చెప్పలేం
    [runtime] స్థితి తీసుకురాలేకపోయింది: ఏదీ సమాధానం ఇవ్వలేదు
    [timeout] స్థితి తీసుకురాలేకపోయింది: సమాధానం రావడానికి ఎక్కువ సేపు పట్టింది
   *[transport] స్థితి తీసుకురాలేకపోయింది: కనెక్షన్ తెగిపోయింది
}

journal.cli.doctor.sources.days.more = { $days }, మరియు ఇంకా { $more }

journal.cli.doctor.sources.fold.failed = { $quantity ->
    [one] { $count } రోజు ప్రాసెస్ పూర్తి కాలేదు ({ $days })
   *[other] { $count } రోజులు ప్రాసెస్ పూర్తి కాలేదు ({ $days })
}

journal.cli.doctor.sources.statistics.refresh = { $command } నడపండి. సమస్య అలాగే ఉంటే మీ జర్నల్ లాగ్‌లను సరిచూడండి

journal.cli.doctor.sources.statistics.stale = తనిఖీ చేయలేకపోయింది — గణాంకాలు { $hours } గంటల నాటివి

journal.cli.doctor.sources.unreadable = { $quantity ->
    [one] { $count } రోజు స్కాన్ కాలేదు ({ $days })
   *[other] { $count } రోజులు స్కాన్ కాలేదు ({ $days })
}

journal.cli.doctor.sources.unreadable.cause = { $quantity ->
    [one] { $count } రోజు స్కాన్ కాలేదు ({ $days }): { $day }: { $cause }
   *[other] { $count } రోజులు స్కాన్ కాలేదు ({ $days }): { $day }: { $cause }
}

journal.cli.doctor.sources.unreadable.undated = { $quantity ->
    [one] { $count } రోజు స్కాన్ కాలేదు ({ $days }): ఆ రోజు: { $cause }
   *[other] { $count } రోజులు స్కాన్ కాలేదు ({ $days }): ఆ రోజు: { $cause }
}

journal.cli.doctor.backlog.band = { $recording_count ->
    [one] బ్యాండ్ { $band }: { $recordings } సెగ్మెంట్ సిద్ధంగా ఉంది / { $recordings_left } మిగిలి ఉంది, { $outputs } రోజువారీ { $output_count ->
        [one] అవుట్‌పుట్
       *[other] అవుట్‌పుట్‌లు
    } సిద్ధంగా ఉంది / { $outputs_left } మిగిలి ఉంది, { $activities } { $activity_count ->
        [one] కార్యకలాపం
       *[other] కార్యకలాపాలు
    } మిగిలి ఉంది, { $requests } జర్నల్ యజమాని { $request_count ->
        [one] అభ్యర్థన
       *[other] అభ్యర్థనలు
    }, { $permission } అనుమతి కోసం వేచి ఉంది, { $prerequisites } ముందస్తు షరతుల కోసం వేచి ఉంది
   *[other] బ్యాండ్ { $band }: { $recordings } సెగ్మెంట్‌లు సిద్ధంగా ఉన్నాయి / { $recordings_left } మిగిలి ఉన్నాయి, { $outputs } రోజువారీ { $output_count ->
        [one] అవుట్‌పుట్
       *[other] అవుట్‌పుట్‌లు
    } సిద్ధంగా ఉంది / { $outputs_left } మిగిలి ఉంది, { $activities } { $activity_count ->
        [one] కార్యకలాపం
       *[other] కార్యకలాపాలు
    } మిగిలి ఉంది, { $requests } జర్నల్ యజమాని { $request_count ->
        [one] అభ్యర్థన
       *[other] అభ్యర్థనలు
    }, { $permission } అనుమతి కోసం వేచి ఉంది, { $prerequisites } ముందస్తు షరతుల కోసం వేచి ఉంది
}

journal.cli.doctor.backlog.caught = తాజాగా ఉంది

journal.cli.doctor.backlog.caught.capped = { $day_count ->
    [one] తాజాగా ఉంది; { $days } రోజు పూర్తయింది, { $unit_count ->
        [one] పరిమితమైన రోజువారీ యూనిట్‌తో
       *[other] పరిమితమైన రోజువారీ యూనిట్‌లతో
    }
   *[other] తాజాగా ఉంది; { $days } రోజులు పూర్తయ్యాయి, { $unit_count ->
        [one] పరిమితమైన రోజువారీ యూనిట్‌తో
       *[other] పరిమితమైన రోజువారీ యూనిట్‌లతో
    }
}

journal.cli.doctor.backlog.change.recorded = { $name } { $location } మీద మార్పు నమోదు చేసింది; ఆ రోజు మళ్ళీ చేసే ముందు నమోదు అయిన మార్పును పరిష్కరించండి

journal.cli.doctor.backlog.change.started = { $name } { $location } మీద మార్పు స్టార్ట్ చేసి ఉండవచ్చు కానీ పూర్తి అయిందని నిర్ధారించలేదు; మళ్ళీ ప్రాసెస్ చేసే ముందు జరుగుతున్న మార్పును పరిష్కరించండి

journal.cli.doctor.backlog.checked = ఇటీవలి పని తనిఖీ చేయబడింది

journal.cli.doctor.backlog.checked.capped = { $day_count ->
    [one] ఇటీవలి పని తనిఖీ చేయబడింది; { $days } రోజు పూర్తయింది, { $unit_count ->
        [one] పరిమితమైన రోజువారీ యూనిట్‌తో
       *[other] పరిమితమైన రోజువారీ యూనిట్‌లతో
    }
   *[other] ఇటీవలి పని తనిఖీ చేయబడింది; { $days } రోజులు పూర్తయ్యాయి, { $unit_count ->
        [one] పరిమితమైన రోజువారీ యూనిట్‌తో
       *[other] పరిమితమైన రోజువారీ యూనిట్‌లతో
    }
}

journal.cli.doctor.backlog.deferred = { $name } { $location } మీద ఆగింది; లోకల్ రోజు మారిన తర్వాతి రన్‌లో మళ్ళీ ప్రయత్నించవచ్చు

journal.cli.doctor.backlog.deferred.reason = { $name } { $location } మీద { $reason } కారణంతో ఆగింది; లోకల్ రోజు మారిన తర్వాతి రన్‌లో మళ్ళీ ప్రయత్నించవచ్చు

journal.cli.doctor.backlog.eligible = { $name } { $location } మీద ఆగింది; తర్వాతి అర్హమైన రన్‌లో మళ్ళీ ప్రయత్నించవచ్చు

journal.cli.doctor.backlog.eligible.reason = { $name } { $location } మీద { $reason } కారణంతో ఆగింది; తర్వాతి అర్హమైన రన్‌లో మళ్ళీ ప్రయత్నించవచ్చు

journal.cli.doctor.backlog.empty.date = ఏదీ లేదు

journal.cli.doctor.backlog.exhausted = { $name } { $location } మీద స్వయంచాలక మళ్ళీ ప్రయత్నం తర్వాత ఆగింది; { $command } నడపండి

journal.cli.doctor.backlog.exhausted.reason = { $name } { $location } మీద { $reason } కారణంతో స్వయంచాలక మళ్ళీ ప్రయత్నం తర్వాత ఆగింది; { $command } నడపండి

journal.cli.doctor.backlog.hold.retry = { $day }: { $reason } (మళ్ళీ ప్రయత్నం { $unit })

journal.cli.doctor.backlog.inventory.partial.current = { $quantity ->
    [one] { $total } లో { $inspected } రోజు పరిశీలించబడింది, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; పరిశీలన అసంపూర్ణం; పక్కన పెట్టినవి: { $holds }
   *[other] { $total } లో { $inspected } రోజులు పరిశీలించబడ్డాయి, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; పరిశీలన అసంపూర్ణం; పక్కన పెట్టినవి: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.current.clear = { $quantity ->
    [one] { $total } లో { $inspected } రోజు పరిశీలించబడింది, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; పరిశీలన అసంపూర్ణం
   *[other] { $total } లో { $inspected } రోజులు పరిశీలించబడ్డాయి, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; పరిశీలన అసంపూర్ణం
}

journal.cli.doctor.backlog.inventory.partial.last = { $quantity ->
    [one] { $total } లో { $inspected } రోజు పరిశీలించబడింది, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; పరిశీలన అసంపూర్ణం; చివరి తెలిసిన ప్రోగ్రెస్; పక్కన పెట్టినవి: { $holds }
   *[other] { $total } లో { $inspected } రోజులు పరిశీలించబడ్డాయి, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; పరిశీలన అసంపూర్ణం; చివరి తెలిసిన ప్రోగ్రెస్; పక్కన పెట్టినవి: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.last.clear = { $quantity ->
    [one] { $total } లో { $inspected } రోజు పరిశీలించబడింది, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; పరిశీలన అసంపూర్ణం; చివరి తెలిసిన ప్రోగ్రెస్
   *[other] { $total } లో { $inspected } రోజులు పరిశీలించబడ్డాయి, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; పరిశీలన అసంపూర్ణం; చివరి తెలిసిన ప్రోగ్రెస్
}

journal.cli.doctor.backlog.inventory.whole.current = { $quantity ->
    [one] { $total } లో { $inspected } రోజు పరిశీలించబడింది, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; జర్నల్ మొత్తం పరిశీలన; పక్కన పెట్టినవి: { $holds }
   *[other] { $total } లో { $inspected } రోజులు పరిశీలించబడ్డాయి, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; జర్నల్ మొత్తం పరిశీలన; పక్కన పెట్టినవి: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.current.clear = { $quantity ->
    [one] { $total } లో { $inspected } రోజు పరిశీలించబడింది, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; జర్నల్ మొత్తం పరిశీలన
   *[other] { $total } లో { $inspected } రోజులు పరిశీలించబడ్డాయి, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; జర్నల్ మొత్తం పరిశీలన
}

journal.cli.doctor.backlog.inventory.whole.last = { $quantity ->
    [one] { $total } లో { $inspected } రోజు పరిశీలించబడింది, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; జర్నల్ మొత్తం పరిశీలన; చివరి తెలిసిన ప్రోగ్రెస్; పక్కన పెట్టినవి: { $holds }
   *[other] { $total } లో { $inspected } రోజులు పరిశీలించబడ్డాయి, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; జర్నల్ మొత్తం పరిశీలన; చివరి తెలిసిన ప్రోగ్రెస్; పక్కన పెట్టినవి: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.last.clear = { $quantity ->
    [one] { $total } లో { $inspected } రోజు పరిశీలించబడింది, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; జర్నల్ మొత్తం పరిశీలన; చివరి తెలిసిన ప్రోగ్రెస్
   *[other] { $total } లో { $inspected } రోజులు పరిశీలించబడ్డాయి, { $oldest } నుండి { $newest } వరకు, { $as_of } నాటికి; { $bands }; జర్నల్ మొత్తం పరిశీలన; చివరి తెలిసిన ప్రోగ్రెస్
}

journal.cli.doctor.backlog.pending.counts = { $pending_count ->
    [one] { $pending } రోజు వేచి ఉంది, { $stuck } { $stuck_count ->
        [one] రోజు ఇరుక్కుంది
       *[other] రోజులు ఇరుక్కున్నాయి
    }
   *[other] { $pending } రోజులు వేచి ఉన్నాయి, { $stuck } { $stuck_count ->
        [one] రోజు ఇరుక్కుంది
       *[other] రోజులు ఇరుక్కున్నాయి
    }
}

journal.cli.doctor.backlog.pending.oldest = { $pending_count ->
    [one] { $pending } రోజు వేచి ఉంది, { $stuck } { $stuck_count ->
        [one] రోజు ఇరుక్కుంది
       *[other] రోజులు ఇరుక్కున్నాయి
    }; మిగిలి ఉన్నవాటిలో పాతది { $day }
   *[other] { $pending } రోజులు వేచి ఉన్నాయి, { $stuck } { $stuck_count ->
        [one] రోజు ఇరుక్కుంది
       *[other] రోజులు ఇరుక్కున్నాయి
    }; మిగిలి ఉన్నవాటిలో పాతది { $day }
}

journal.cli.doctor.backlog.resolve = { $name } { $location } మీద ఆగింది; గత రోజును మళ్ళీ ప్రాసెస్ చేసే ముందు సంఘర్షణను పరిష్కరించండి

journal.cli.doctor.backlog.resolve.reason = { $name } { $location } మీద { $reason } కారణంతో ఆగింది; గత రోజును మళ్ళీ ప్రాసెస్ చేసే ముందు సంఘర్షణను పరిష్కరించండి

journal.cli.doctor.backlog.retry = { $name } { $location } మీద ఆగింది; { $command } నడపండి

journal.cli.doctor.backlog.retry.reason = { $name } { $location } మీద { $reason } కారణంతో ఆగింది; { $command } నడపండి

journal.cli.doctor.backlog.review.started = { $name } ఎంటిటీ సమీక్ష మార్పు { $location } మీద స్టార్ట్ చేసి ఉండవచ్చు కానీ పూర్తి అయిందని నిర్ధారించలేదు; మళ్ళీ ప్రాసెస్ చేసే ముందు జరుగుతున్న మార్పును పరిష్కరించండి

journal.cli.doctor.backlog.unfinished = { $activity_count ->
    [one] పూర్తయిన { $days } { $day_count ->
        [one] రోజులో
       *[other] రోజుల్లో
    } { $activities } కార్యకలాపం ప్రాసెస్ పూర్తి చేయలేకపోయింది
   *[other] పూర్తయిన { $days } { $day_count ->
        [one] రోజులో
       *[other] రోజుల్లో
    } { $activities } కార్యకలాపాలు ప్రాసెస్ పూర్తి చేయలేకపోయాయి
}

journal.cli.doctor.backlog.unknown.count = { $quantity ->
    [one] పూర్తిగా తేల్చలేకపోయింది; { $days } రోజు తెలియదు
   *[other] పూర్తిగా తేల్చలేకపోయింది; { $days } రోజులు తెలియవు
}

journal.cli.doctor.backup.association = { $association ->
    [unbound] సెటప్ అసోసియేషన్ తెలియదు; చరిత్ర మాత్రమే
    [unknown] ప్రస్తుత సెటప్ అసోసియేషన్ అందుబాటులో లేదు
    [superseded] భర్తీ అయిన సెటప్; చరిత్ర మాత్రమే
    [current] ఎంచుకున్న సెటప్‌తో సరిపోతుంది
   *[invalid] నమోదు అయిన సెటప్ అసోసియేషన్ అందుబాటులో లేదు
}

journal.cli.doctor.backup.attempt.incomplete = { $outcome ->
    [success] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విజయవంతమైన కాపీ; కొన్ని ఫైల్‌లు కాపీ కాలేదు; { $history }; { $association }
    [incomplete] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద అసంపూర్ణ కాపీ; కొన్ని ఫైల్‌లు కాపీ కాలేదు; { $history }; { $association }
   *[failed] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విఫలమైంది; కొన్ని ఫైల్‌లు కాపీ కాలేదు; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.locked = { $outcome ->
    [success] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విజయవంతమైన కాపీ; రిపోజిటరీ లాక్ అయి ఉంది; { $history }; { $association }
    [incomplete] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద అసంపూర్ణ కాపీ; రిపోజిటరీ లాక్ అయి ఉంది; { $history }; { $association }
   *[failed] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విఫలమైంది; రిపోజిటరీ లాక్ అయి ఉంది; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.ordinary = { $outcome ->
    [success] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విజయవంతమైన కాపీ; { $history }; { $association }
    [incomplete] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద అసంపూర్ణ కాపీ; { $history }; { $association }
   *[failed] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విఫలమైంది; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.refused = { $outcome ->
    [success] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విజయవంతమైన కాపీ; బ్యాకప్ కీ నిరాకరించబడింది; { $history }; { $association }
    [incomplete] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద అసంపూర్ణ కాపీ; బ్యాకప్ కీ నిరాకరించబడింది; { $history }; { $association }
   *[failed] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విఫలమైంది; బ్యాకప్ కీ నిరాకరించబడింది; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.timeout = { $outcome ->
    [success] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విజయవంతమైన కాపీ; టైమ్‌అవుట్ అయింది; { $history }; { $association }
    [incomplete] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద అసంపూర్ణ కాపీ; టైమ్‌అవుట్ అయింది; { $history }; { $association }
   *[failed] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విఫలమైంది; టైమ్‌అవుట్ అయింది; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.unknown = { $outcome ->
    [success] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విజయవంతమైన కాపీ; కారణం తెలియదు; { $history }; { $association }
    [incomplete] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద అసంపూర్ణ కాపీ; కారణం తెలియదు; { $history }; { $association }
   *[failed] బ్యాకప్ ఆన్; ఇటీవలి నమోదు అయిన ప్రయత్నం: { $date } వద్ద విఫలమైంది; కారణం తెలియదు; { $history }; { $association }
}

journal.cli.doctor.backup.date.unknown = తేదీ తెలియదు

journal.cli.doctor.backup.details = వివరాల కోసం మీ జర్నల్‌లో బ్యాకప్ లేదా స్థితి పేజీని తెరవండి

journal.cli.doctor.backup.history.incomplete.dated = { $quantity ->
    [one] చివరి విజయవంతమైన కాపీ (చారిత్రక): స్నాప్‌షాట్ { $snapshot } { $date } వద్ద, వయసు { $seconds } సెకను; అసంపూర్ణ కాపీ, కొన్ని ఫైల్‌లు కాపీ కాలేదు; ప్రస్తుత కవరేజ్ మరియు ధృవీకరణ తెలియదు
   *[other] చివరి విజయవంతమైన కాపీ (చారిత్రక): స్నాప్‌షాట్ { $snapshot } { $date } వద్ద, వయసు { $seconds } సెకన్లు; అసంపూర్ణ కాపీ, కొన్ని ఫైల్‌లు కాపీ కాలేదు; ప్రస్తుత కవరేజ్ మరియు ధృవీకరణ తెలియదు
}

journal.cli.doctor.backup.history.incomplete.undated = చివరి విజయవంతమైన కాపీ (చారిత్రక): స్నాప్‌షాట్ { $snapshot } { $date } వద్ద, వయసు తెలియదు; అసంపూర్ణ కాపీ, కొన్ని ఫైల్‌లు కాపీ కాలేదు; ప్రస్తుత కవరేజ్ మరియు ధృవీకరణ తెలియదు

journal.cli.doctor.backup.history.success.dated = { $quantity ->
    [one] చివరి విజయవంతమైన కాపీ (చారిత్రక): స్నాప్‌షాట్ { $snapshot } { $date } వద్ద, వయసు { $seconds } సెకను; ప్రస్తుత కవరేజ్ మరియు ధృవీకరణ తెలియదు
   *[other] చివరి విజయవంతమైన కాపీ (చారిత్రక): స్నాప్‌షాట్ { $snapshot } { $date } వద్ద, వయసు { $seconds } సెకన్లు; ప్రస్తుత కవరేజ్ మరియు ధృవీకరణ తెలియదు
}

journal.cli.doctor.backup.history.success.undated = చివరి విజయవంతమైన కాపీ (చారిత్రక): స్నాప్‌షాట్ { $snapshot } { $date } వద్ద, వయసు తెలియదు; ప్రస్తుత కవరేజ్ మరియు ధృవీకరణ తెలియదు

journal.cli.doctor.backup.history.unknown = చివరి విజయవంతమైన కాపీ తెలియదు

journal.cli.doctor.backup.invalid.history = బ్యాకప్ ఆన్; నమోదు అయిన స్థితి అందుబాటులో లేదు; { $history }

journal.cli.doctor.backup.paused.history = { $date } నుండి మీరు బ్యాకప్‌ను పాజ్ చేశారు; { $history }

journal.cli.doctor.backup.snapshot.unknown = తెలియదు

journal.cli.doctor.durability.action.recovered = చర్య అవసరం లేదు: రీస్టోర్ అయిన నమోదులు అసలు ప్రతుల పక్కనే ఉంటాయి మరియు ఇక్కడ జాబితా అవుతాయి

journal.cli.doctor.durability.action.refused = ఇది క్లియర్ అయ్యే వరకు జర్నల్ స్టార్ట్ కాదు; పైనున్న ప్రతి పంక్తి కంప్యూటర్ రీస్టార్ట్ తర్వాత క్లియర్ అవుతుందా లేదా సహాయం కావాలా అని చెబుతుంది

journal.cli.doctor.durability.action.unreadable = 'పరిశీలించలేకపోయింది' కింద పాత్‌లు సరిచూడండి; రీస్టోర్ అయిన ఏ నమోదైనా అసలు ప్రతుల పక్కనే ఉంటుంది మరియు ఇక్కడ జాబితా అవుతుంది

journal.cli.doctor.durability.admission.helper = { $finding ->
    [exited] జనరేషన్ { $generation } అంగీకారం { $admission }: సహాయకం { $identity }, ఎగ్జిట్ అయింది
    [escalated] జనరేషన్ { $generation } అంగీకారం { $admission }: సహాయకం { $identity }, రిటైర్ అయింది (escalated: true)
    [retired] జనరేషన్ { $generation } అంగీకారం { $admission }: సహాయకం { $identity }, రిటైర్ అయింది
    [unacknowledged] జనరేషన్ { $generation } అంగీకారం { $admission }: సహాయకం { $identity }, ఎప్పుడూ అంగీకరించలేదు
    [spawn] జనరేషన్ { $generation } అంగీకారం { $admission }: సహాయకం { $identity }, స్పాన్ విఫలమైంది
    [unidentified] జనరేషన్ { $generation } అంగీకారం { $admission }: సహాయకం { $identity }, గుర్తు తెలియదు
    [rejected] జనరేషన్ { $generation } అంగీకారం { $admission }: సహాయకం { $identity }, నిరాకరించి తీసివేయబడింది
   *[reused] జనరేషన్ { $generation } అంగీకారం { $admission }: సహాయకం { $identity }, దాని pid ను మరో యూజర్ ఖాతా మళ్ళీ వాడింది
}

journal.cli.doctor.durability.admission.service = { $finding ->
    [exited] జనరేషన్ { $generation } అంగీకారం { $admission }: సర్వీస్ { $identity }, ఎగ్జిట్ అయింది
    [escalated] జనరేషన్ { $generation } అంగీకారం { $admission }: సర్వీస్ { $identity }, రిటైర్ అయింది (escalated: true)
    [retired] జనరేషన్ { $generation } అంగీకారం { $admission }: సర్వీస్ { $identity }, రిటైర్ అయింది
    [unacknowledged] జనరేషన్ { $generation } అంగీకారం { $admission }: సర్వీస్ { $identity }, ఎప్పుడూ అంగీకరించలేదు
    [spawn] జనరేషన్ { $generation } అంగీకారం { $admission }: సర్వీస్ { $identity }, స్పాన్ విఫలమైంది
    [unidentified] జనరేషన్ { $generation } అంగీకారం { $admission }: సర్వీస్ { $identity }, గుర్తు తెలియదు
    [rejected] జనరేషన్ { $generation } అంగీకారం { $admission }: సర్వీస్ { $identity }, నిరాకరించి తీసివేయబడింది
   *[reused] జనరేషన్ { $generation } అంగీకారం { $admission }: సర్వీస్ { $identity }, దాని pid ను మరో యూజర్ ఖాతా మళ్ళీ వాడింది
}

journal.cli.doctor.durability.clean = నివేదించాల్సిన రీస్టోర్ నమోదు లేదు

journal.cli.doctor.durability.clean.outstanding = { $quantity ->
    [one] నివేదించాల్సిన రీస్టోర్ నమోదు లేదు; కొత్త రన్ (జనరేషన్ { $generation }) ఇంకా { $launches } లాంచ్ చేయాల్సి ఉంది
   *[other] నివేదించాల్సిన రీస్టోర్ నమోదు లేదు; కొత్త రన్ (జనరేషన్ { $generation }) ఇంకా { $launches } లాంచ్‌లు చేయాల్సి ఉంది
}

journal.cli.doctor.durability.closed = { $quantity ->
    [one] జనరేషన్ { $generation } ను, జనరేషన్ { $successor } అయిన స్టార్ట్ మూసివేసింది (unix { $time }): { $total } అంగీకారం, { $exited } ఇప్పటికే ఎగ్జిట్ అయింది, { $retired } జర్నల్ ఆపింది, { $never } ఎప్పుడూ అంగీకరించబడలేదు
   *[other] జనరేషన్ { $generation } ను, జనరేషన్ { $successor } అయిన స్టార్ట్ మూసివేసింది (unix { $time }): { $total } అంగీకారాలు, { $exited } ఇప్పటికే ఎగ్జిట్ అయింది, { $retired } జర్నల్ ఆపింది, { $never } ఎప్పుడూ అంగీకరించబడలేదు
}

journal.cli.doctor.durability.closed.restarted = { $quantity ->
    [one] జనరేషన్ { $generation } ను, జనరేషన్ { $successor } అయిన స్టార్ట్ మూసివేసింది (unix { $time }): { $total } అంగీకారం, { $exited } ఇప్పటికే ఎగ్జిట్ అయింది, { $retired } జర్నల్ ఆపింది, { $never } ఎప్పుడూ అంగీకరించబడలేదు; అప్పటి నుండి కంప్యూటర్ రీస్టార్ట్ అయింది
   *[other] జనరేషన్ { $generation } ను, జనరేషన్ { $successor } అయిన స్టార్ట్ మూసివేసింది (unix { $time }): { $total } అంగీకారాలు, { $exited } ఇప్పటికే ఎగ్జిట్ అయింది, { $retired } జర్నల్ ఆపింది, { $never } ఎప్పుడూ అంగీకరించబడలేదు; అప్పటి నుండి కంప్యూటర్ రీస్టార్ట్ అయింది
}

journal.cli.doctor.durability.heading.aside = బుక్‌కీపింగ్ పక్కన పెట్టబడింది ({ $count }):

journal.cli.doctor.durability.heading.closed = తర్వాతి స్టార్ట్ మూసివేసిన రన్‌లు ({ $count }):

journal.cli.doctor.durability.heading.refused = నిరాకరించబడిన స్టార్ట్‌లు ({ $count }):

journal.cli.doctor.durability.heading.unreadable = పరిశీలించలేకపోయింది ({ $count }):

journal.cli.doctor.durability.heading.unresolved = సరిగా ఆగని రన్‌లు ({ $count }):

journal.cli.doctor.durability.more = ... మరియు ఇంకా { $count }

journal.cli.doctor.durability.outstanding = { $quantity ->
    [one] కొత్త రన్ (జనరేషన్ { $generation }) ఇంకా { $launches } లాంచ్ చేయాల్సి ఉంది
   *[other] కొత్త రన్ (జనరేషన్ { $generation }) ఇంకా { $launches } లాంచ్‌లు చేయాల్సి ఉంది
}

journal.cli.doctor.durability.refusal.restart = జనరేషన్ { $generation }: రిటైర్‌మెంట్ స్టార్ట్ చేసిన ప్రాసెస్‌ల నమోదు పోయింది, కాబట్టి జర్నల్ స్టార్ట్ కాదు; కంప్యూటర్ రీస్టార్ట్ తర్వాత క్లియర్ అవుతుంది

journal.cli.doctor.durability.refusal.support = జనరేషన్ { $generation }: రిటైర్‌మెంట్ స్టార్ట్ చేసిన ప్రాసెస్‌ల నమోదు పోయింది, కాబట్టి జర్నల్ స్టార్ట్ కాదు; అది దానంతట అది క్లియర్ కాదు; సపోర్ట్ సహాయం కావాలి

journal.cli.doctor.durability.unresolved = జనరేషన్ { $generation }: { $reason }

journal.cli.doctor.capture.recent = { $client }లోని { $brand } యాప్ చివరిసారి { $hours } గం క్రితం జోడించింది

journal.cli.doctor.capture.recent.sources = { $quantity ->
    [one] { $client }లోని { $brand } యాప్ చివరిసారి { $hours } గం క్రితం జోడించింది ({ $sources }: సరిచూడండి)
   *[other] { $client }లోని { $brand } యాప్ చివరిసారి { $hours } గం క్రితం జోడించింది ({ $sources }: సరిచూడండి)
}

journal.cli.doctor.capture.rollup = { $rollup }; { $devices }

journal.cli.doctor.capture.sources = { $client }లోని { $brand } యాప్‌కు { $sources } జోడించడంలో ఇబ్బంది ఉంది

journal.cli.doctor.capture.trouble = { $client }లోని { $brand } యాప్‌కు జోడించడంలో ఇబ్బంది ఉంది

journal.cli.doctor.capture.trouble.sources = { $quantity ->
    [one] { $client }లోని { $brand } యాప్‌కు జోడించడంలో ఇబ్బంది ఉంది ({ $sources }: సరిచూడండి)
   *[other] { $client }లోని { $brand } యాప్‌కు జోడించడంలో ఇబ్బంది ఉంది ({ $sources }: సరిచూడండి)
}

journal.cli.doctor.clients.ledger.unavailable = అనుమతి ఉన్న క్లయింట్ లెడ్జర్ అందుబాటులో లేదు: { $reason }

journal.cli.doctor.delivery.rejected = జర్నల్ { $client } నుండి అప్‌లోడ్‌ను నిరాకరించింది

journal.cli.doctor.delivery.rejected.sources = { $quantity ->
    [one] జర్నల్ { $client } నుండి అప్‌లోడ్‌ను నిరాకరించింది ({ $sources } కు శ్రద్ధ కావాలి)
   *[other] జర్నల్ { $client } నుండి అప్‌లోడ్‌ను నిరాకరించింది ({ $sources } కు శ్రద్ధ కావాలి)
}

journal.cli.doctor.devices.more = { $devices }{ $separator }+{ $extra } ఇంకా

journal.cli.doctor.executable.directory = ఎగ్జిక్యూటబుల్ డైరెక్టరీ తేల్చలేకపోయింది: { $path }

journal.cli.doctor.parakeet.helper.phase = { $parakeet } సహాయకం అందుబాటులో లేదు: మీ జర్నల్ దాని స్థితిని { $phase } గా చూపుతోంది

journal.cli.doctor.parakeet.helper.phase.checking = { $parakeet } సహాయకం అందుబాటులో లేదు: మీ జర్నల్ దాని స్థితిని “తనిఖీ చేస్తోంది” అని చూపుతోంది

journal.cli.doctor.parakeet.reinstall = జర్నల్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి

journal.cli.doctor.source.default = డిఫాల్ట్

journal.cli.doctor.speakers.ready = { $command } ఇన్‌స్టాల్ సిద్ధంగా ఉంది

journal.cli.doctor.speakers.unavailable = { $command } ఇన్‌స్టాల్ అందుబాటులో లేదు

journal.cli.doctor.sync.local = ఈ కంప్యూటర్ మాత్రమే ({ $host })

journal.cli.doctor.sync.peer.legacy = ఈ కంప్యూటర్ మాత్రమే ({ $host }){ $newline }  చివరి ఇతర రైటర్: { $writer } (పాత మెషిన్ { $prefix }...)

journal.cli.doctor.sync.peer.unknown = ఈ కంప్యూటర్ మాత్రమే ({ $host }){ $newline }  చివరి ఇతర రైటర్: { $writer } (గుర్తు తెలియని heartbeat)

journal.cli.doctor.sync.peer.writer = ఈ కంప్యూటర్ మాత్రమే ({ $host }){ $newline }  చివరి ఇతర రైటర్: { $writer } (రైటర్ { $prefix }... రన్ { $run })

journal.cli.doctor.tasks.duration = { $task } ({ $limit } సె cap లో { $seconds } సె)

journal.cli.doctor.tasks.long = ఎక్కువ సేపు నడుస్తోంది: { $tasks }

journal.cli.doctor.holds.partition = నిలిచి ఉన్న పార్టిషన్ { $partition }

journal.cli.doctor.holds.partition.stopped = జర్నల్ ఆగినప్పుడు పార్టిషన్ { $partition } నడుస్తోంది; దాని ప్రాసెస్‌లు పోయే వరకు తర్వాతి స్టార్ట్‌లో జర్నల్ దాన్ని నిలుపుతుంది

journal.cli.doctor.holds.record.empty = నమోదు ఫైల్ ఖాళీగా ఉంది

journal.cli.doctor.holds.record.filename = స్కోప్ డైరెక్టరీలో పార్టిషన్ ఫైల్ పేరు తప్పు; జర్నల్ దాన్ని పని నమోదుగా ఇంకా చదువుతుంది

journal.cli.doctor.holds.record.invalid = నమోదు పార్స్ చేయలేకపోయింది: { $error }

journal.cli.doctor.holds.record.stray = స్కోప్ డైరెక్టరీలో నమోదు కాని ఎంట్రీ

journal.cli.doctor.holds.record.unreadable = నమోదు చదవలేకపోయింది: { $error }

journal.cli.doctor.holds.remove = { $path } తీసివేయండి: అది ఏమీ నిలుపుకోవడం లేదు

journal.cli.doctor.holds.scope.unknown = స్కోప్ డైరెక్టరీ ఆకృతి గుర్తు తెలియదు; దానిలో నమోదు అయిన ఏ పనినైనా జర్నల్ ఇంకా నిలుపుతుంది

journal.cli.doctor.holds.scope.unreadable = స్కోప్ డైరెక్టరీ జాబితా చేయలేకపోయింది: { $error }

journal.cli.doctor.holds.stray = పని వరుస ఇన్-ఫ్లైట్ పాత్‌లో అనవసరమైన, డైరెక్టరీ కానిది

journal.cli.doctor.holds.unreadable = ఇన్-ఫ్లైట్ నిలిచి ఉన్నవాటి డైరెక్టరీ జాబితా చేయలేకపోయింది: { $error }

journal.cli.doctor.parakeet.coreml.configured = parakeet తనిఖీ విఫలమైంది: ఇన్‌స్టాల్ అయిన కాష్ { $installed } కాన్ఫిగర్ చేసిన { $configured } తో సరిపోలడం లేదు

journal.cli.doctor.parakeet.coreml.digest = parakeet తనిఖీ విఫలమైంది: { $file } కు అసెట్ డైజెస్ట్ సరిపోలడం లేదు: ఊహించినది { $expected }, కనబడింది { $found }

journal.cli.doctor.parakeet.coreml.failed = parakeet తనిఖీ విఫలమైంది: { $error }

journal.cli.doctor.parakeet.coreml.missing = parakeet తనిఖీ విఫలమైంది: అసెట్ లేదు: { $file }

journal.cli.doctor.parakeet.coreml.missing.error = parakeet తనిఖీ విఫలమైంది: అసెట్ లేదు: { $file }: { $error }

journal.cli.doctor.parakeet.coreml.sentinel = parakeet తనిఖీ విఫలమైంది: { $path } వద్ద సెంటినెల్ సిద్ధంగా లేదు

journal.cli.doctor.parakeet.coreml.size = parakeet తనిఖీ విఫలమైంది: { $file } కు అసెట్ పరిమాణం సరిపోలడం లేదు: ఊహించినది { $expected }, కనబడింది { $found }

journal.cli.doctor.parakeet.coreml.unreadable = parakeet తనిఖీ విఫలమైంది: { $file } చదవలేకపోయింది: { $error }

journal.cli.doctor.parakeet.cpp.executable = { $parakeet_cpp } తనిఖీ విఫలమైంది: { $name } { $path } వద్ద ఎగ్జిక్యూటబుల్ కాదు

journal.cli.doctor.parakeet.cpp.missing = { $parakeet_cpp } తనిఖీ విఫలమైంది: { $name } { $path } వద్ద లేదు

journal.cli.doctor.parakeet.cpp.model = { $parakeet_cpp } తనిఖీ విఫలమైంది: { $path } వద్ద మోడల్ లేదు

journal.cli.doctor.parakeet.cpp.pin = { $parakeet_cpp } pin లో { $key } లేదు

journal.cli.doctor.parakeet.cpp.platform = { $parakeet_cpp } కు { $os }/{ $arch } మీద మద్దతు లేదు

journal.cli.doctor.vad.contract = stdin మూసి ఉండగా { $vad } సహాయక ప్రోగ్రామ్ నడిచింది. ఆశించిన వాడుక లోపాన్ని చూపలేదు (ఎగ్జిట్ కోడ్ { $exit_code }): { $stderr }

journal.cli.doctor.vad.loader = { $vad } సహాయకం { $library } లోడ్ చేయలేకపోయింది

journal.cli.doctor.vad.missing = { $vad } సహాయకం బైనరీ లేదు: { $path }

journal.cli.doctor.vad.ready = { $vad } సహాయక ప్రోగ్రామ్ స్టార్ట్ అవుతుంది (stdin మూసి ఉన్నప్పుడు ఆశించిన వాడుక లోపం వస్తుంది)

journal.cli.doctor.vad.repair.install = జర్నల్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి, తర్వాత { $doctor_command } మళ్ళీ నడపండి

journal.cli.doctor.vad.repair.install.app = జర్నల్ యాప్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి, తర్వాత { $doctor_command } మళ్ళీ నడపండి

journal.cli.doctor.vad.repair.restart = జర్నల్ రీస్టార్ట్ చేయండి, తర్వాత { $doctor_command } మళ్ళీ నడపండి; ఇంకా టైమ్‌అవుట్ అయితే జర్నల్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి

journal.cli.doctor.vad.repair.restart.app = జర్నల్ యాప్ రీస్టార్ట్ చేయండి, తర్వాత { $doctor_command } మళ్ళీ నడపండి; ఇంకా టైమ్‌అవుట్ అయితే జర్నల్ యాప్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి

journal.cli.doctor.vad.spawn = { $vad } సహాయకం అమలు చేయలేకపోయింది: { $cause }

journal.cli.doctor.vad.timeout = { $vad } సహాయకం { $timeout } లోపు ఎగ్జిట్ కాలేదు

journal.cli.doctor.vad.unresolved = { $vad } సహాయకం పాత్ రిజల్వ్ చేయలేకపోయింది: { $cause }

journal.cli.doctor.sync.directory.required = ఫ్లాట్-డైరెక్టరీలోని ఎంట్రీ డైరెక్టరీ కాదు: { $path }

journal.cli.doctor.sync.entry.changed = పరిశీలనలో ఎంట్రీ మారింది: { $reason }

journal.cli.doctor.sync.entry.invalid = ఫ్లాట్-డైరెక్టరీ ఎంట్రీ { $entry } తప్పు: { $reason }

journal.cli.doctor.sync.entry.replaced = పరిశీలనలో మారింది లేదా మాయమైంది

journal.cli.doctor.sync.entry.unsafe = ఇన్‌స్టాలేషన్: సరిచూడండి{ $newline }మీ జర్నల్‌లో సురక్షితంగా తనిఖీ చేయలేని అంశం ఉంది.{ $newline }వివరాల్లో పేర్కొన్న అంశాన్ని మీ జర్నల్ `{ $sync_folder }` ఫోల్డర్ నుండి బయటికి తరలించండి, తర్వాత మళ్ళీ ప్రయత్నించండి.{ $newline }{ $newline }వివరాలు:{ $newline }path: { $path }{ $newline }type: { $entry_type }{ $newline }reason: { $reason }

journal.cli.doctor.sync.entry.unsafe.bytes = ఇన్‌స్టాలేషన్: సరిచూడండి{ $newline }మీ జర్నల్‌లో సురక్షితంగా తనిఖీ చేయలేని అంశం ఉంది.{ $newline }వివరాల్లో పేర్కొన్న అంశాన్ని మీ జర్నల్ `{ $sync_folder }` ఫోల్డర్ నుండి బయటికి తరలించండి, తర్వాత మళ్ళీ ప్రయత్నించండి.{ $newline }{ $newline }వివరాలు:{ $newline }path: { $path }{ $newline }type: { $entry_type }{ $newline }reason: { $reason }{ $newline }name bytes: { $bytes }

journal.cli.doctor.sync.entry.vanished = జాబితా చేస్తుండగా ఫ్లాట్-డైరెక్టరీ ఎంట్రీ మాయమైంది: { $path }

journal.cli.doctor.sync.file.required = ఫ్లాట్-డైరెక్టరీ ఎంట్రీ సాధారణ ఫైల్ కాదు: { $path }

journal.cli.doctor.sync.folder.full = ఇన్‌స్టాలేషన్: సరిచూడండి{ $newline }మీ జర్నల్‌లో సురక్షితంగా తనిఖీ చేయగల పరిమితి కంటే ఎక్కువ అంశాలు ఉన్నాయి.{ $newline }మీ జర్నల్ `{ $sync_folder }` ఫోల్డర్‌లోని అంశాలు సమీక్షించండి. అక్కడ ఉండకూడదని మీకు తెలిసిన అంశాలనే తరలించండి. 256 లేదా అంతకంటే తక్కువ మిగిలాక మళ్ళీ ప్రయత్నించండి.{ $newline }{ $newline }వివరాలు:{ $newline }folder: { $folder }{ $newline }items found: 256 కంటే ఎక్కువ{ $newline }maximum checked: 256

journal.cli.doctor.sync.folder.unsafe = ఇన్‌స్టాలేషన్: సరిచూడండి{ $newline }మీ జర్నల్‌లోని ఒక భాగాన్ని సురక్షితంగా తనిఖీ చేయలేం.{ $newline }వివరాల్లో పేర్కొన్న పాత్ సరిచూడండి. మళ్ళీ ప్రయత్నించే ముందు అది మీ జర్నల్ లోపల మీరు తెరవగల సాధారణ ఫోల్డర్ అయి ఉండాలి.{ $newline }{ $newline }వివరాలు:{ $newline }path: { $path }{ $newline }reason: { $reason }

journal.cli.doctor.sync.heartbeat = ఇన్‌స్టాల్: శ్రద్ధ కావాలి{ $newline }మరో రన్ నుండి ఇటీవలి heartbeat ఉంది.{ $newline }కాసేపు వేచి, తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.cli.doctor.sync.identity.changed = ఫ్లాట్-డైరెక్టరీ గుర్తింపు మారింది: { $path }

journal.cli.doctor.sync.io = { $path } కు { $operation } విఫలమైంది: { $reason }

journal.cli.doctor.sync.kind.blockdevice = బ్లాక్ పరికరం

journal.cli.doctor.sync.kind.characterdevice = క్యారెక్టర్ పరికరం

journal.cli.doctor.sync.kind.directory = డైరెక్టరీ

journal.cli.doctor.sync.kind.fifo = పేరు ఉన్న పైప్

journal.cli.doctor.sync.kind.other = ఇతర ఫైల్‌సిస్టమ్ ఆబ్జెక్ట్

journal.cli.doctor.sync.kind.regularfile = సాధారణ ఫైల్

journal.cli.doctor.sync.kind.socket = Unix సాకెట్

journal.cli.doctor.sync.kind.symlink = సింలింక్

journal.cli.doctor.sync.path.invalid = ఫ్లాట్-డైరెక్టరీ పాత్ { $path } తప్పు: { $reason }

journal.cli.doctor.sync.reason.disappeared = పరిశీలనలో ఎంట్రీ మాయమైంది

journal.cli.doctor.sync.reason.nonregular = సాధారణ ఫైల్ కాదు ({ $kind })

journal.cli.doctor.sync.reason.oversized = సాధారణ ఫైల్ { $size } బైట్‌లు, పరిమితి { $limit }

journal.cli.doctor.sync.reason.read = పరిశీలించిన ఫైల్ చదవలేకపోయింది

journal.cli.doctor.sync.size = ఫ్లాట్-డైరెక్టరీ ఎంట్రీ పరిశీలించి చదివే పరిమితిని దాటింది: { $path } { $kind }, { $size } బైట్‌లు { $limit } దాటాయి

journal.cli.doctor.sync.symlink = ఫ్లాట్-డైరెక్టరీలోని ఎంట్రీ సింలింక్: { $path }

journal.cli.doctor.sync.unsupported = ఇన్‌స్టాల్: శ్రద్ధ కావాలి{ $newline }ఈ ప్లాట్‌ఫామ్‌లో సింక్ మళ్ళీ స్కాన్ సామర్థ్యం అందుబాటులో లేదు.

journal.cli.doctor.sync.unverifiable = ఇన్‌స్టాల్: శ్రద్ధ కావాలి{ $newline }స్టార్టప్ స్థితి ధృవీకరించలేకపోయింది.{ $newline }కాసేపు వేచి, తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.cli.doctor.sync.waiting = ఇన్‌స్టాల్: వేచి ఉంది{ $newline }మరో రన్ నుండి ఇటీవలి heartbeat కనబడింది.{ $newline }ఆ కార్యకలాపం కొనసాగుతుందో తనిఖీ చేస్తూ { $brand } యాప్ వేచి ఉంది. కొద్ది సేపట్లో మళ్ళీ తనిఖీ చేస్తుంది.

journal.cli.doctor.package.executable.parent = ఎగ్జిక్యూటబుల్‌కు పేరెంట్ లేదు

journal.cli.doctor.package.layout = ఎగ్జిక్యూటబుల్ డైరెక్టరీ { $directory } నుండి ప్యాకేజీలోని టాలెంట్ రూట్‌లు దొరకలేదు{ $newline }పరిశీలించిన పై డైరెక్టరీ: { $ancestor }{ $newline }సాధ్యమైన site-packages పాత్: { $site }{ $newline }సాధ్యమైన సోర్స్ చెక్‌అవుట్ ({ $pyproject } + { $git_dir }): { $checkout }{ $newline }share నిర్మాణాన్ని గుర్తించే ఫైల్‌లు ({ $bundle }, { $layout }, { $template }): { $install }{ $newline }Apple బండిల్ { $journal_payload }లో సాధ్యమైన పాత్: { $embedded }

journal.cli.doctor.package.missing = ఇన్‌స్టాల్ రూట్ { $root } లో డైరెక్టరీ { $path } లేదు

journal.cli.doctor.package.none = ఏదీ లేదు

journal.cli.doctor.package.target = { $newline }Cargo టార్గెట్ డైరెక్టరీ { $target } ఏ సోర్స్ చెక్‌అవుట్‌లోనూ లేదు. అక్కడ బిల్డ్ చేసిన బైనరీకి పేలోడ్ దొరకదు. { $target_env } సోర్స్ చెక్‌అవుట్ లోపల ఉండేలా సెట్ చేయండి

journal.cli.doctor.package.unavailable = ఎగ్జిక్యూటబుల్ డైరెక్టరీ { $directory } నుండి ప్యాకేజీ చేసిన టాలెంట్ రూట్‌లు కనుగొనలేకపోయింది

journal.cli.doctor.speakers.installation.app = { $speakers_name } ఇన్‌స్టాల్ అసంపూర్ణం ({ $detail }). బాగుచేయడం: జర్నల్ యాప్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.cli.doctor.speakers.installation.journal = { $speakers_name } ఇన్‌స్టాల్ అసంపూర్ణం ({ $detail }). బాగుచేయడం: జర్నల్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.cli.doctor.speakers.reinstall.app = జర్నల్ యాప్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి

journal.cli.doctor.windows.parakeet.executable = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్ తేల్చలేకపోయింది: { $error }

journal.cli.doctor.windows.parakeet.layout = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్ ప్యాకేజీ bin డైరెక్టరీలో లేదు: { $path }

journal.cli.doctor.windows.parakeet.member = సంతకం చేసిన { $parakeet_name } యాప్ పేలోడ్ { $member } ను నిరాకరిస్తోంది: { $error }

journal.cli.doctor.windows.parakeet.parent = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్‌కు దాన్ని కలిగి ఉన్న డైరెక్టరీ లేదు: { $path }

journal.cli.doctor.windows.parakeet.platform = Windows { $parakeet_name } ప్యాకేజీ ధృవీకరణకు Windows రన్‌టైమ్ కావాలి

journal.cli.doctor.windows.parakeet.root = ప్యాకేజీ bin డైరెక్టరీకి ప్యాకేజీ రూట్ లేదు: { $path }

journal.cli.doctor.windows.parakeet.verification = సంతకం చేసిన { $parakeet_name } యాప్ పేలోడ్ ధృవీకరించలేకపోయింది: { $error }

journal.cli.doctor.storage.inspection.log = నిల్వ గోప్యత: { $error }

journal.cli.doctor.windows.onnx.member = సంతకం చేసిన { $onnx } యాప్ పేలోడ్ { $member } ను నిరాకరిస్తోంది: { $error }

journal.cli.doctor.windows.onnx.platform = { $windows } { $onnx } ప్యాకేజీ ధృవీకరణకు { $windows } రన్‌టైమ్ కావాలి

journal.cli.doctor.windows.onnx.verification = సంతకం చేసిన { $onnx } యాప్ పేలోడ్ ధృవీకరించలేకపోయింది: { $error }

journal.cli.doctor.vad.executable = { $vad } సహాయకానికి ప్రస్తుత ఎగ్జిక్యూటబుల్ తేల్చలేకపోయింది: { $error }

journal.cli.doctor.vad.layout = { $vad } సహాయకం లుకప్ నడుస్తున్న సంతకం చేసిన యాప్ పేలోడ్ బయట ఉంది

journal.cli.doctor.vad.parent = { $vad } సహాయకం లుకప్‌కు ప్రస్తుత ఎగ్జిక్యూటబుల్‌కు పేరెంట్ డైరెక్టరీ లేదు

journal.cli.doctor.vad.probe.log = { $vad } సహాయకం ప్రోబ్ విఫలమైంది: { $error }

journal.cli.doctor.windows.onnx.helper = { $onnx } సహాయకం సంతకం చేసిన యాప్ పేలోడ్ యొక్క ప్రకటించిన అంశం కాదు

journal.cli.doctor.search.log.finished = చివరి పూర్తయిన సెర్చ్ తనిఖీని చదవలేకపోయింది: { $error }

journal.cli.doctor.search.log.unavailable = సెర్చ్ ఇండెక్స్ స్థితి అందుబాటులో లేదు: { $error }

journal.cli.doctor.search.log.work = సెర్చ్ పని జాబితా చదవలేకపోయింది: { $error }

journal.cli.about.os.release.unavailable = about: { $release_file } అందుబాటులో లేదు: { $error }

journal.cli.about.resource.unavailable = జర్నల్ about సమాచారం చదవలేకపోయింది. మీ జర్నల్ నడుస్తోందో సరిచూడండి, తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.cli.about.usage.journal = usage: { $syntax }

journal.cli.about.usage.remote = usage: { $syntax }

journal.cli.host.mcp.connect.clients.footer = ప్రాంప్ట్ వచ్చినప్పుడు, మీ బ్రౌజర్‌లో పెయిరింగ్ కోడ్‌ను నమోదు చేసి అనుమతులను ఎంచుకోండి.

journal.cli.host.mcp.connect.clients.heading = ఈ కంప్యూటర్‌లోని కోడింగ్ ఏజెంట్‌ను కనెక్ట్ చేయండి:

journal.cli.host.mcp.connect.help = usage: { $syntax }{ $line_break }{ $line_break }లోకల్ కోడింగ్ ఏజెంట్‌ను ఎలా కనెక్ట్ చేయాలో చూపి, లోకల్ { $term } సిద్ధతను తనిఖీ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $json_option }{ $spaces_8 }కంప్యూటర్ చదవగల { $json_term } అవుట్‌పుట్ ఇవ్వండి{ $line_break }

journal.cli.host.mcp.connect.local.config.error = లోకల్ { $term }: { $url } (జర్నల్ కాన్ఫిగ్‌ను చదవలేకపోయింది)

journal.cli.host.mcp.connect.local.disabled = లోకల్ { $term }: { $url } (ఏజెంట్‌ల వ్యూలో ఆఫ్ అయి ఉంది)

journal.cli.host.mcp.connect.local.listening = లోకల్ { $term }: { $url } (కనెక్షన్‌ల కోసం వేచి ఉంది)

journal.cli.host.mcp.connect.local.not.running = లోకల్ { $term }: { $url } (నడవడం లేదు. { $up_cmd } వాడి మీ జర్నల్‌ను స్టార్ట్ చేయండి లేదా జర్నల్ యాప్‌ను తెరవండి.)

journal.cli.host.mcp.connect.local.port.in.use = లోకల్ { $term }: { $url } (మరో ప్రోగ్రామ్ { $port } పోర్ట్‌ను వాడుతోంది)

journal.cli.host.mcp.connect.local.unreachable = లోకల్ { $term }: { $url } (నడుస్తోందని నివేదించింది, కానీ స్పందించలేదు)

journal.cli.host.mcp.connect.not.compiled = { $cmd } ఈ బిల్డ్‌లో కంపైల్ కాలేదు

journal.cli.host.mcp.connect.pairing.closed = పెయిరింగ్ విండో: మూసి ఉంది. పెయిరింగ్ కోడ్ పొందడానికి మీ జర్నల్‌లోని ఏజెంట్‌ల వ్యూను తెరవండి:

journal.cli.host.mcp.connect.pairing.locked = పెయిరింగ్ విండో: ప్రయత్నాలు ఎక్కువ కావడంతో లాక్ అయి ఉంది. కొత్త పెయిరింగ్ కోడ్ కోసం మీ జర్నల్‌లోని ఏజెంట్‌ల వ్యూను తెరవండి:

journal.cli.host.mcp.connect.pairing.open = పెయిరింగ్ విండో: తెరిచి ఉంది (గడువు: { $expires_at })

journal.cli.host.mcp.connect.pairing.other.door = పెయిరింగ్ విండో: ప్రస్తుత పెయిరింగ్ కోడ్ వేరే మార్గానికి చెందింది. లోకల్ పెయిరింగ్ కోడ్ కోసం మీ జర్నల్‌లోని ఏజెంట్‌ల వ్యూను తెరవండి:

journal.cli.host.mcp.connect.pairing.unavailable = పెయిరింగ్ విండో: అందుబాటులో లేదు ({ $oauth_term } డేటా నిల్వను చదవలేకపోయింది)

journal.cli.host.mcp.connect.remote.heading = యాక్టివ్‌గా ఉన్న ఇతర { $term } మార్గాలు:

journal.cli.host.mcp.connect.uninitialized = ఈ కంప్యూటర్‌లో మీ జర్నల్ సెటప్ ఇంకా కాలేదు. ముందు { $setup_cmd } రన్ చేయండి.

journal.cli.host.mcp.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $line_break }సబ్‌కమాండ్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand_0 }{ $spaces_15 }లోకల్ కోడింగ్ ఏజెంట్‌ను ఎలా కనెక్ట్ చేయాలో చూపి, లోకల్ { $term } సిద్ధతను తనిఖీ చేయండి{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } endpoint నడపండి{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }ఈ కంప్యూటర్‌లోని ఏజెంట్‌ల కోసం కనెక్షన్ నడపండి{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }{ $term } endpoint స్థితి చూపండి{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }{ $term } bearer టోకెన్‌లను నిర్వహించండి{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }ఏజెంట్ పెయిరింగ్ కోడ్‌ను నిర్వహించండి{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }రిజిస్టర్ అయిన { $term_16 } క్లయింట్‌లను నిర్వహించండి{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }కనెక్షన్ అనుమతులను నిర్వహించండి{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }కనెక్షన్‌లు ఏమి అడిగాయి, ప్రతి అభ్యర్థన ఎలా ముగిసింది చూపండి{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }పోర్ట్ తెరవకుండా { $term } ద్వారా ఒకసారి చదవండి{ $line_break }

journal.cli.host.mcp.usage.v2 = usage: { $syntax }{ $line_break }

journal.cli.host.parser.mcp.connect.unexpected.arg = { $command }: లోపం: { $subcommand } గుర్తించని ఆర్గ్యుమెంట్: { $value }

journal.cli.host.parser.mcp.required.v2 = { $command }: లోపం: ఈ ఆర్గ్యుమెంట్‌లు తప్పనిసరి: { $literal_0 }, { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.path.home = journal-path విఫలమైంది: హోమ్ డైరెక్టరీని గుర్తించలేకపోయాం

journal.cli.path.utf8 = journal-path విఫలమైంది: కాన్ఫిగరేషన్ చెల్లుబాటు అయ్యే { $encoding }లో లేదు

journal.cli.path.create = జర్నల్ డైరెక్టరీ సృష్టించలేకపోయింది ({ $source }): { $path }: { $error }

journal.cli.doctor.device.day.listing.chronicle.error = పరికర ప్రవాహాలు అందుబాటులో లేవు: chronicle చదవలేకపోయింది: { $error }

journal.cli.doctor.device.day.listing.continuity.error = పరికర ప్రవాహాలు అందుబాటులో లేవు: ప్రవాహ కంటిన్యూటీ చదవలేకపోయింది: { $error }

journal.cli.doctor.device.day.listing.continuity.malformed = పరికర ప్రవాహాలు అందుబాటులో లేవు: ప్రవాహ కంటిన్యూటీ చదవలేకపోయింది: కంటిన్యూటీ నమోదు ఆకృతి తప్పు లేదా మద్దతు లేదు

journal.cli.doctor.device.day.listing.record.line = పరికర ప్రవాహాలు అందుబాటులో లేవు: ప్రవాహ రిజిస్ట్రీ చదవలేకపోయింది: ఆకృతి తప్పు ప్రవాహ నమోదు { $record }: { $path } లో పంక్తి { $line } వద్ద ఆకృతి తప్పు డేటా

journal.cli.doctor.device.day.listing.record.malformed = పరికర ప్రవాహాలు అందుబాటులో లేవు: ప్రవాహ రిజిస్ట్రీ చదవలేకపోయింది: ఆకృతి తప్పు ప్రవాహ నమోదు { $record }: { $path } లో ఆకృతి తప్పు డేటా

journal.cli.doctor.device.day.listing.registry.error = పరికర ప్రవాహాలు అందుబాటులో లేవు: ప్రవాహ రిజిస్ట్రీ చదవలేకపోయింది: { $error }

journal.cli.install.archive.binary = { $binary_name } ఆర్కైవ్‌లో లేదు

journal.cli.install.archive.digest = { $algorithm } సరిపోలడం లేదు: ఉండాల్సింది { $expected }, వచ్చింది { $actual }

journal.cli.install.archive.download = డౌన్‌లోడ్ విఫలమైంది: { $message }

journal.cli.install.archive.host = డౌన్‌లోడ్ హోస్ట్ నిరాకరించబడింది: { $host }

journal.cli.install.archive.origin = డౌన్‌లోడ్ మూలం { $host } వద్ద అందుబాటులో లేదు: { $message }

journal.cli.install.archive.path = ఆర్కైవ్ ఎంట్రీ పాత్, వెలికితీత డైరెక్టరీకి బయట ఉంది: { $path }

journal.cli.install.archive.redirect = డౌన్‌లోడ్ రీడైరెక్ట్ హాప్ పరిమితి దాటింది: { $limit }

journal.cli.install.archive.scheme = { $host } కు డౌన్‌లోడ్ స్కీమ్ నిరాకరించబడింది: { $scheme }

journal.cli.install.archive.size = { $quantity ->
    [one] డౌన్‌లోడ్ పరిమాణం సరిపోలడం లేదు: ఉండాల్సింది { $expected } బైట్, వచ్చింది { $actual }
   *[other] డౌన్‌లోడ్ పరిమాణం సరిపోలడం లేదు: ఉండాల్సింది { $expected } బైట్‌లు, వచ్చింది { $actual }
}

journal.cli.install.archive.userinfo = డౌన్‌లోడ్ URLలోని అథారిటీ భాగంలో వినియోగదారు సమాచారం (userinfo) ఉండకూడదు: { $authority }

journal.cli.install.backend.metal = ఇస్తే backend "metal" అయి ఉండాలి

journal.cli.install.backend.unavailable = అడిగిన లోకల్ backend ఈ ప్లాట్‌ఫామ్‌లో అందుబాటులో లేదు

journal.cli.install.component.packaged = బిల్డ్ లోపం: ఈ కాంపోనెంట్ ప్యాకేజీలోనే వస్తుంది. మళ్లీ ప్రయత్నించినా ప్రయోజనం లేదు

journal.cli.install.component.unfetched = బిల్డ్ లోపం: ఈ బిల్డ్ ఆ కాంపోనెంట్‌ను డౌన్‌లోడ్ చేయదు. మళ్లీ ప్రయత్నించినా ప్రయోజనం లేదు

journal.cli.install.coreml.asset.digest = డైజెస్ట్ సరిపోలలేదు. ఫైల్: { $file }, parakeet { $coreml } అసెట్. ఉండాల్సిన విలువ: { $expected }; దొరికిన విలువ: { $found }

journal.cli.install.coreml.asset.incomplete = మాటల మోడల్ అసెట్ అసంపూర్ణంగా ఉంది

journal.cli.install.coreml.asset.missing = parakeet { $coreml } అసెట్ లేదు: { $file }. ఇన్‌స్టాల్ చేయడానికి ఈ కమాండ్‌ను వాడండి: { $install_command }

journal.cli.install.coreml.asset.read = { $file } చదవలేకపోయింది: { $error }

journal.cli.install.coreml.asset.size = పరిమాణం సరిపోలలేదు. ఫైల్: { $file }, parakeet { $coreml } అసెట్. ఉండాల్సినది: { $expected }; ఉన్నది: { $found }

journal.cli.install.coreml.attempt.changed = మాట ఇన్‌స్టాల్ ప్రయత్నం మారింది.

journal.cli.install.coreml.cache.directory = parakeet { $coreml } సెంటినెల్ కాష్ డైరెక్టరీ ({ $installed }) కాన్ఫిగర్ చేసిన ({ $configured }) తో సరిపోలడం లేదు

journal.cli.install.coreml.catalog.conflict = { $artifact } కేటలాగ్ వరుసల్లో వెర్షన్‌లు సంఘర్షణలో ఉన్నాయి

journal.cli.install.coreml.catalog.empty = { $artifact } కేటలాగ్ వరుసలు కనబడలేదు

journal.cli.install.coreml.catalog.mismatch = parakeet { $coreml } కేటలాగ్ వెర్షన్ సరిపోలడం లేదు: కనబడింది { $found }, ఉండాల్సింది { $expected }

journal.cli.install.coreml.platform = parakeet { $coreml } కు మద్దతు { $host } మీద మాత్రమే, { $os_name }/{ $arch } మీద కాదు

journal.cli.install.coreml.publication.lock = ప్రచురణ లాక్ తీసుకోలేకపోయింది: { $error }

journal.cli.install.coreml.publish.restore = { $error }; రీస్టోర్ చేయలేకపోయింది: { $restore }

journal.cli.install.coreml.sentinel.not.ready = parakeet { $coreml } సెంటినెల్ సిద్ధంగా లేదు: { $path }; దీనితో ఇన్‌స్టాల్ చేయండి: { $install_command }

journal.cli.install.coreml.sentinel.removed = ఇప్పటికే ఉన్న సెంటినెల్ ప్రచురణకు ముందు తీసివేయబడింది

journal.cli.install.cuda.integrity = cuda రన్‌టైమ్ సమగ్రత విఫలమైంది

journal.cli.install.disk.insufficient = మోడల్ డౌన్‌లోడ్ పూర్తి చేయడానికి చోటు సరిపోదు

journal.cli.install.fingerprint.artifact = { $field } లేదు

journal.cli.install.fingerprint.backend = backend లేదు

journal.cli.install.fingerprint.missing = ఈ ప్రయత్నానికి ఫింగర్‌ప్రింట్ లేదు

journal.cli.install.fingerprint.runtime = రన్‌టైమ్ ఆర్టిఫ్యాక్ట్ కీ లేదు

journal.cli.install.hardware.apple.memory = లోకల్ ఆలోచనకు కనీసం { $minimum } మెమరీ కావాలి

journal.cli.install.hardware.memory.minimum = { $available_bytes ->
    [one] పరికరంలోని { $vram } { $minimum } కనిష్ఠం కంటే తక్కువ: { $available_bytes } బైట్
   *[other] పరికరంలోని { $vram } { $minimum } కనిష్ఠం కంటే తక్కువ: { $available_bytes } బైట్‌లు
}

journal.cli.install.hardware.memory.unknown = { $vulkan } ప్రోబ్ మెమరీని నివేదించలేకపోయింది

journal.cli.install.hardware.no.hardware = హార్డ్‌వేర్ { $vulkan } GPU కనబడలేదు

journal.cli.install.hardware.probe.required = Windowsలో { $vulkan } GPU తనిఖీ అవసరం

journal.cli.install.lease.held = { $provider } ఇన్‌స్టాలేషన్ లాక్ ప్రస్తుతం వాడుకలో ఉంది

journal.cli.install.lease.regular = ఇన్‌స్టాలేషన్ లాక్ సాధారణ ఫైల్ కాదు

journal.cli.install.member.cuda.arch = మద్దతు లేని cuda ఆర్క్ { $arch }

journal.cli.install.member.cuda.arch.key = మద్దతు లేని cuda ఆర్క్ కీ { $artifact_key }

journal.cli.install.member.cuda.missing = కావలసిన cuda మెంబర్ లేదు: { $name }

journal.cli.install.member.cuda.regular = కావలసిన cuda మెంబర్ సాధారణ ఫైల్ కాదు: { $name }

journal.cli.install.member.link.broken = { $name } గొలుసులో లింక్ విరిగింది

journal.cli.install.member.link.cycle = { $name } కు లింక్ చక్రం కనబడింది

journal.cli.install.member.link.missing = కావలసిన లింక్ మెంబర్ లేదు: { $name }

journal.cli.install.member.link.read = లింక్ { $name } చదవలేకపోయింది: { $error }

journal.cli.install.member.link.regular = సాధారణ ఫైల్‌ను సూచించని లింక్: { $name }

journal.cli.install.member.link.target = లింక్ గమ్యం సరిపోలలేదు: { $name }. ఉండాల్సినది { $target }; ఉన్నది { $found }

journal.cli.install.member.link.type = కావలసిన లింక్ మెంబర్ సింలింక్ కాదు: { $name }

journal.cli.install.member.link.unreadable = { $name } గొలుసులోని లింక్ చదవలేకపోయింది

journal.cli.install.member.regular.missing = కావలసిన సాధారణ మెంబర్ లేదు: { $name }

journal.cli.install.member.regular.type = కావలసిన సాధారణ మెంబర్ సాధారణ ఫైల్ కాదు: { $name }

journal.cli.install.metal.platform = { $metal } లోకల్ ఇన్ఫరెన్స్‌కు { $key } మీద మద్దతు లేదు

journal.cli.install.mlx.digest.read = { $function } { $file } కోసం విఫలమైంది: { $error }

journal.cli.install.mlx.directory.explicit = ప్రత్యేకంగా పెట్టిన { $mlx } మోడల్ డైరెక్టరీ లేదు: { $path }

journal.cli.install.mlx.directory.invalid = మోడల్ డైరెక్టరీ ఒక డైరెక్టరీ కాదు: { $path }

journal.cli.install.mlx.directory.override = { $env } లేదు: { $path }

journal.cli.install.mlx.directory.read = మోడల్ డైరెక్టరీ చదవలేకపోయింది: { $error }

journal.cli.install.mlx.directory.unset = { $env } పెట్టలేదు, లేదా డైరెక్టరీ కాదు

journal.cli.install.mlx.entry.read = డైరెక్టరీ ఎంట్రీని చదవలేకపోయాం: { $error }

journal.cli.install.mlx.file.digest = { $file } కు sha256 సరిపోలడం లేదు: ఉండాల్సింది { $expected }, వచ్చింది { $actual }

journal.cli.install.mlx.file.missing = కావలసిన ఫైల్ లేదు: { $file }

journal.cli.install.mlx.file.regular = సాధారణ ఫైల్ కాదు: { $file }

journal.cli.install.mlx.file.size = { $file } కు పరిమాణం సరిపోలడం లేదు: ఉండాల్సింది { $expected }, వచ్చింది { $actual }

journal.cli.install.mlx.helper.explicit = ప్రత్యేకంగా పెట్టిన { $mlx } సహాయకం చెల్లదు, లేదా { $library } లేదు: { $path }

journal.cli.install.mlx.helper.invalid = సహాయక బైనరీ తప్పు: { $path }

journal.cli.install.mlx.helper.missing = రిసోర్స్ బండిల్ { $library } ఉన్న { $helper } ఎగ్జిక్యూటబుల్ దొరకలేదు

journal.cli.install.mlx.helper.override = { $env } చెల్లదు, లేదా { $library } లేదు: { $path }

journal.cli.install.mlx.input.extra = ధృవీకరించని అదనపు మోడల్ ఇన్‌పుట్: { $file }

journal.cli.install.mlx.metadata.read = { $file } కు మెటాడేటా చదవలేకపోయింది: { $error }

journal.cli.install.mlx.override.failed = { $mlx } ఓవర్‌రైడ్ సెట్టింగ్‌ను ధృవీకరించలేకపోయాం

journal.cli.install.mlx.pins.empty = ఖాళీ పిన్‌ల జాబితా

journal.cli.install.mlx.pins.missing = పిన్‌లు ఇవ్వలేదు

journal.cli.install.mlx.platform = { $mlx } కు { $os } కావాలి

journal.cli.install.mlx.type.read = ఫైల్ రకం తేల్చలేకపోయింది: { $error }

journal.cli.install.pin.missing = { $key } కు పిన్ లేదు

journal.cli.install.registry.artifact.ambiguous = కేటలాగ్‌లో సరిపోయే { $unit } ఆర్టిఫ్యాక్ట్‌లు ఒకటి కంటే ఎక్కువ ఉన్నాయి

journal.cli.install.registry.artifact.missing = కేటలాగ్‌లో సరిపోయే { $unit } ఆర్టిఫ్యాక్ట్ లేదు

journal.cli.install.registry.platform = { $key } కు కేటలాగ్ ప్లాట్‌ఫామ్ మ్యాపింగ్ లేదు

journal.cli.install.runtime.unavailable = జర్నల్ యాప్ ఈ లోకల్ రన్‌టైమ్ ఇవ్వదు

journal.cli.install.speech.platform = { $program } కు { $os_name }/{ $arch } మీద మద్దతు లేదు

journal.cli.install.staging.binary.parent = బైనరీకి పై డైరెక్టరీ లేదు

journal.cli.install.staging.bundle.occupied = బండిల్ ఉంచాల్సిన గమ్యం ఇప్పటికే ఉంది: { $path }

journal.cli.install.staging.target.name = టార్గెట్‌కు ఫైల్ పేరు లేదు

journal.cli.install.staging.target.parent = టార్గెట్‌కు పై డైరెక్టరీ లేదు

journal.cli.install.status.conflict.different.attempt.while.install.in.flight = ఇన్‌స్టాల్ స్థితి సంఘర్షణ: ఇన్‌స్టాల్ జరుగుతుండగా వేరే ప్రయత్నం

journal.cli.install.status.conflict.illegal.install.status.transition = ఇన్‌స్టాల్ స్థితి సంఘర్షణ: అనుమతి లేని ఇన్‌స్టాల్ స్థితి మార్పు

journal.cli.install.status.conflict.install.attempt.id.changed = ఇన్‌స్టాల్ స్థితి సంఘర్షణ: ఇన్‌స్టాల్ ప్రయత్నం ఐడి మారింది

journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight = ఇన్‌స్టాలేషన్ స్థితి సంఘర్షణ: ఇన్‌స్టాలేషన్ ప్రయత్నం ఇక కొనసాగడం లేదు

journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for = ఇన్‌స్టాలేషన్ స్థితి సంఘర్షణ: ఇన్‌స్టాలేషన్ జరుగుతున్నప్పుడే ప్రోగ్రెస్‌ను అప్‌డేట్ చేయగలం

journal.cli.install.status.conflict.install.target.fingerprint.changed = ఇన్‌స్టాలేషన్ స్థితి సంఘర్షణ: ఇన్‌స్టాలేషన్ టార్గెట్ ఫింగర్‌ప్రింట్ మారింది

journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match = ఇన్‌స్టాల్ స్థితి సంఘర్షణ: అంతరాయం కలిగిన ప్రయత్నం ఐడి సరిపోలడం లేదు

journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match = ఇన్‌స్టాలేషన్ స్థితి సంఘర్షణ: ఆగిపోయిన ప్రయత్నం టార్గెట్ ఫింగర్‌ప్రింట్ సరిపోలడం లేదు

journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id = ఇన్‌స్టాల్ స్థితి సంఘర్షణ: కొత్తగా జరుగుతున్న ప్రయత్నం, ప్రయత్నం ఐడిని మళ్ళీ వాడింది

journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id = ఇన్‌స్టాల్ స్థితి సంఘర్షణ: ఇన్‌స్టాల్ స్థితి idle కాకపోతే ప్రయత్నం ఐడి కావాలి

journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted = ఇన్‌స్టాల్ స్థితి సంఘర్షణ: జరుగుతున్న ఇన్‌స్టాల్‌లకు మాత్రమే అంతరాయం కలగవచ్చు

journal.cli.install.status.conflict.stale.install.status.revision = ఇన్‌స్టాల్ స్థితి సంఘర్షణ: పాతబడిన ఇన్‌స్టాల్ స్థితి రివిజన్

journal.cli.install.status.lock = స్థితి లాక్ లోపం: { $error }

journal.cli.install.status.malformed.file = ఇన్‌స్టాలేషన్ స్థితి తప్పు ఫార్మాట్‌లో ఉంది: { $path }

journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in = ఇన్‌స్టాలేషన్ స్థితి తప్పు ఫార్మాట్‌లో ఉంది: ప్రయత్నం మొదట కొనసాగుతున్న స్థితిలో ఉండాలి

journal.cli.install.status.malformed.invalid.provider = ఇన్‌స్టాలేషన్ స్థితి తప్పు ఫార్మాట్‌లో ఉంది: ప్రొవైడర్ స్థితి చెల్లదు ({ $provider })

journal.cli.install.status.malformed.owner.must.be.an.object.or.null = ఇన్‌స్టాలేషన్ స్థితి తప్పు ఫార్మాట్‌లో ఉంది: owner ఫీల్డ్ ఆబ్జెక్ట్ లేదా null అయి ఉండాలి

journal.cli.install.status.malformed.providers = ఇన్‌స్టాలేషన్ స్థితి తప్పు ఫార్మాట్‌లో ఉంది: ప్రొవైడర్ ఇన్‌స్టాలేషన్ స్థితి వీటిలో ఒకటై ఉండాలి: [{ $listed }]

journal.cli.install.status.malformed.state = ఇన్‌స్టాలేషన్ స్థితి తప్పు ఫార్మాట్‌లో ఉంది: తెలియని ఇన్‌స్టాలేషన్ స్థితి { $state }

journal.cli.install.terminal.write = స్థానిక ఇన్‌స్టాలేషన్ విఫలమైంది. స్థితిని కూడా రాయలేకపోయాం

journal.cli.install.windows.digest.absent = సంతకం చేసిన పేలోడ్ మానిఫెస్ట్ { $path } కు డైజెస్ట్ చెప్పలేదు

journal.cli.install.windows.executable.location = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్ ప్యాకేజీ bin డైరెక్టరీలో లేదు: { $path }

journal.cli.install.windows.executable.parent = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్ ఉన్న డైరెక్టరీ లేదు

journal.cli.install.windows.executable.read = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్‌ను గుర్తించలేకపోయాం: { $error }

journal.cli.install.windows.package.root = ప్యాకేజీ bin డైరెక్టరీకి ప్యాకేజీ రూట్ లేదు

journal.cli.install.windows.package.runtime = Windows లోకల్ ఆలోచన ప్యాకేజీని ధృవీకరించడానికి Windows రన్‌టైమ్ కావాలి

journal.cli.install.windows.platform = మద్దతు లేని Windows ప్లాట్‌ఫామ్: { $key }

journal.cli.install.windows.target.different = సంతకం చేసిన పేలోడ్ టార్గెట్ సరిపోలడం లేదు: { $key }

journal.cli.install.windows.target.unsupported = సంతకం చేసిన పేలోడ్ టార్గెట్‌కు మద్దతు లేదు

journal.cli.host.arguments.invalid = { $command }: లోపం: చెల్లని ఆర్గ్యుమెంట్‌లు

journal.cli.host.backfill.facet.ids.help = usage: { $syntax }{ $line_break }{ $line_break }అన్ని ఫాసెట్ డిక్లరేషన్‌ల్లో లేని { $term } ఐడెంటిఫయర్‌లను బ్యాక్‌ఫిల్ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_4 }బ్యాక్‌ఫిల్ అయిన ఫాసెట్ ఐడిలను డిస్క్‌కు రాయండి (డిఫాల్ట్ డ్రై-రన్){ $line_break }

journal.cli.host.backfill.facet.ids.solstone.journal.backfill.facet.ids.error = { $command_solstone_journal_backfill_facet_ids }: లోపం: { $error }

journal.cli.host.backfill.facet.ids.usage = usage: { $syntax }{ $line_break }

journal.cli.host.backfill.facets.applied = { $scanned_quantity ->
    [one] { $backfilled_quantity ->
        [one] { $scanned } ఫాసెట్ పరిశీలించబడింది; { $backfilled } ఫాసెట్‌కు ఐడి బ్యాక్‌ఫిల్ అయింది.
       *[other] { $scanned } ఫాసెట్ పరిశీలించబడింది; { $backfilled } ఫాసెట్‌లకు ఐడిలు బ్యాక్‌ఫిల్ అయ్యాయి.
    }
   *[other] { $backfilled_quantity ->
        [one] { $scanned } ఫాసెట్‌లు పరిశీలించబడ్డాయి; { $backfilled } ఫాసెట్‌కు ఐడి బ్యాక్‌ఫిల్ అయింది.
       *[other] { $scanned } ఫాసెట్‌లు పరిశీలించబడ్డాయి; { $backfilled } ఫాసెట్‌లకు ఐడిలు బ్యాక్‌ఫిల్ అయ్యాయి.
    }
}

journal.cli.host.backfill.facets.dry = { $scanned_quantity ->
    [one] { $backfilled_quantity ->
        [one] డ్రై-రన్: { $scanned } ఫాసెట్ పరిశీలించబడింది; { $backfilled } ఫాసెట్‌కు ఐడి కావాలి (అమలు చేయడానికి { $literal_commit } ఇవ్వండి).
       *[other] డ్రై-రన్: { $scanned } ఫాసెట్ పరిశీలించబడింది; { $backfilled } ఫాసెట్‌లకు ఐడిలు కావాలి (అమలు చేయడానికి { $literal_commit } ఇవ్వండి).
    }
   *[other] { $backfilled_quantity ->
        [one] డ్రై-రన్: { $scanned } ఫాసెట్‌లు పరిశీలించబడ్డాయి; { $backfilled } ఫాసెట్‌కు ఐడి కావాలి (అమలు చేయడానికి { $literal_commit } ఇవ్వండి).
       *[other] డ్రై-రన్: { $scanned } ఫాసెట్‌లు పరిశీలించబడ్డాయి; { $backfilled } ఫాసెట్‌లకు ఐడిలు కావాలి (అమలు చేయడానికి { $literal_commit } ఇవ్వండి).
    }
}

journal.cli.host.check.help = usage: { $syntax }{ $line_break }{ $line_break }జర్నల్‌తో వచ్చే లోకల్ మోడల్‌లను ఈ కంప్యూటర్‌లో నడపవచ్చో తనిఖీ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }ఏజెంట్‌ల కోసం ఫలితాన్ని { $term } రూపంలో చూపించండి{ $line_break }

journal.cli.host.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.config.admit.rewrite.identity.admission = solstone journal config: గుర్తింపు అంగీకారం నిరాకరించబడింది: { $error }

journal.cli.host.config.admit.rewrite.identity.owner = solstone journal config: ఇన్‌స్టాలేషన్ గుర్తింపు కోసం ఇచ్చిన యూజర్ ఖాతా ప్రధాన డైరెక్టరీ తిరస్కరించబడింది: { $error }

journal.cli.host.config.admit.rewrite.identity.root = solstone journal config: గుర్తింపు రూట్ నిరాకరించబడింది: { $error }

journal.cli.host.config.admit.rewrite.path = solstone journal config: జర్నల్ పాత్ నిరాకరించబడింది: { $error }

journal.cli.host.config.corrupt.settings.file.at.path.couldn = { $path } వద్ద మీ సెట్టింగ్‌ల ఫైల్ చదవలేకపోయింది. మీ సెట్టింగ్‌లు మారలేదు. ఫైల్‌ను బాగుచేయండి లేదా { $literal_1 } ను బ్యాకప్ నుండి రీస్టోర్ చేయండి, తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem = solstone journal config: నిరాకరించబడింది: ఫైల్‌సిస్టమ్‌ల మధ్య తరలించలేం (ఫైల్‌సిస్టమ్ ఐడిలు { $source_device } మరియు { $target_device }); '{ $literal_1 }' తో మీ జర్నల్ ఆపండి, జర్నల్ ఫోల్డర్‌ను కొత్త పాత్‌కు కాపీ చేయండి, { $literal_3 } వాడండి, తర్వాత '{ $literal_2 }' తో మళ్ళీ స్టార్ట్ చేయండి

journal.cli.host.config.decide.move.requires.not.active.target = solstone journal config: నిరాకరించబడింది: { $literal_3 } కు యాక్టివ్ కాని టార్గెట్ కావాలి; ప్రస్తుతది { $current_state } మరియు టార్గెట్ { $target_state }; సరైన ఫ్లాగ్‌లు: { $literal_1 }, { $literal_2 }

journal.cli.host.config.execute.already.set.path = solstone journal config: జర్నల్ ఇప్పటికే { $path } కు సెట్ అయి ఉంది

journal.cli.host.config.execute.before.mutation = solstone journal config: మార్పు ముందు నిరాకరించబడింది: { $error }

journal.cli.host.config.execute.warning.force.bypasses.confirmation.and = solstone journal config: హెచ్చరిక: { $literal_1 } నిర్ధారణను మరియు టార్గెట్ కార్యకలాప తనిఖీలను దాటవేస్తుంది

journal.cli.host.config.existing.target.move.target.already.exists.path = solstone journal config: నిరాకరించబడింది: తరలించే టార్గెట్ ఇప్పటికే ఉంది: { $path }

journal.cli.host.config.help = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_10 }కాన్ఫిగర్ చేసిన జర్నల్ పాత్ మరియు మూలం చూపండి{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_2 }ఈ ఇన్‌స్టాల్ వాడే జర్నల్ పాత్ మార్చండి{ $line_break }

journal.cli.host.config.identity.root.from.current.executable = solstone journal config: { $error }

journal.cli.host.config.journal.path.contains.shell.active.character = solstone journal config: నిరాకరించబడింది: జర్నల్ పాత్‌లో shell-యాక్టివ్ అక్షరం ఉంది: { $path }

journal.cli.host.config.journal.path.source.tree.fallback.path = solstone journal config: నిరాకరించబడింది: { $path } సోర్స్ ట్రీ ఫాల్‌బ్యాక్ పాత్, కానీ ఇది సోర్స్ చెక్‌అవుట్ కాదు

journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at = అసలు జర్నల్ ఫోల్డర్ వద్ద సర్వీస్‌ను రీస్టార్ట్ చేయలేకపోయింది

journal.cli.host.config.missing.current.move.source.does.not.exist = solstone journal config: నిరాకరించబడింది: తరలించే మూలం లేదు: { $path }

journal.cli.host.config.missing.parent.move.target.parent.does.not = solstone journal config: నిరాకరించబడింది: తరలించే టార్గెట్ పేరెంట్ లేదు: { $directory }

journal.cli.host.config.plan.action.action = చర్య:  { $action }

journal.cli.host.config.plan.current.left.intact.re.adopt = ప్రస్తుత జర్నల్ అలాగే ఉంచబడుతుంది. తర్వాత మళ్ళీ అడాప్షన్ చేయడానికి: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.plan.current.path.state = ప్రస్తుతం: { $path } ({ $state })

journal.cli.host.config.plan.dry.run.yes.nothing.will = డ్రై-రన్: అవును; ఏమీ మారదు

journal.cli.host.config.plan.filesystem.different.devices = ఫైల్‌సిస్టమ్: వేరు డివైస్‌లు

journal.cli.host.config.plan.filesystem.same.device = ఫైల్‌సిస్టమ్: అదే డివైస్

journal.cli.host.config.plan.move = తరలించడం

journal.cli.host.config.plan.plan.summary = { $literal_1 } - ప్లాన్ సారాంశం

journal.cli.host.config.plan.proceed = కొనసాగించండి

journal.cli.host.config.plan.re.run.with.yes.proceed = కొనసాగించడానికి { $literal_1 } తో మళ్ళీ నడపండి

journal.cli.host.config.plan.switch = స్విచ్

journal.cli.host.config.plan.target.path.state = టార్గెట్:  { $path } ({ $state })

journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or = సేవ్ అయిన జర్నల్ స్థానం గుర్తించబడలేదు లేదా దాన్ని చదవడం సాధ్యం కాలేదు; సెట్టింగ్‌లు మారలేదు

journal.cli.host.config.preflight.coordinates.settings.could.not.be.read = మీ సెట్టింగ్‌లను చదవలేకపోయాం. వాటిలో ఏ మార్పూ చేయలేదు: { $error }

journal.cli.host.config.prepare.folder.relocation.requires.managed.posix = జర్నల్-ఫోల్డర్ తరలింపుకు నిర్వహించే { $literal_1 } ఇన్‌స్టాల్ కావాలి

journal.cli.host.config.read.wrapper.targets.cannot.read.path.e = solstone journal config: నిరాకరించబడింది: { $path } చదవలేకపోయింది: { $e }

journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command = ఈ కమాండ్ వేచి ఉండగా జర్నల్ లొకేషన్ మారింది; ఫోల్డర్ మార్పు మళ్ళీ ప్రయత్నించండి

journal.cli.host.config.refusal.current.current.state.and.target = solstone journal config: నిరాకరించబడింది: ప్రస్తుతది { $current_state } మరియు టార్గెట్ { $target_state }; సరైన ఫ్లాగ్‌లు: { $flags }

journal.cli.host.config.rewrite.preflighted.with.path.not.utf8 = జర్నల్ పాత్ { $literal_1 } కాదు

journal.cli.host.config.run.move.could.not.stop.service.before = solstone journal config: తరలింపు ముందు సర్వీస్ ఆపలేకపోయింది ({ $error })

journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move = solstone journal config: తరలింపు ముందు సర్వీస్ ఆపలేకపోయింది

journal.cli.host.config.run.move.move.failed.e = solstone journal config: తరలింపు విఫలమైంది: { $e }

journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted = జర్నల్ తరలింది; ర్యాపర్ అప్‌డేట్ అయింది; సర్వీస్ రీస్టార్ట్ అయింది.

journal.cli.host.config.run.move.remains.at.target.could.not = జర్నల్ { $target } వద్దనే ఉంది; కొత్త లొకేషన్ సేవ్ పూర్తి కాలేదు: { $e }; మళ్ళీ ప్రయత్నం: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.remains.at.target.retry.path = జర్నల్ { $target } వద్దనే ఉంది; మళ్ళీ ప్రయత్నం: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.service.installed.but.not.running = సర్వీస్ ఇన్‌స్టాల్ అయి ఉంది కానీ నడవడం లేదు; జర్నల్ తరలింది; ర్యాపర్ అప్‌డేట్ అయింది.

journal.cli.host.config.run.move.service.not.installed.moved.wrapper = సర్వీస్ ఇన్‌స్టాల్ కాలేదు; జర్నల్ తరలింది; ర్యాపర్ అప్‌డేట్ అయింది.

journal.cli.host.config.run.move.wrapper.updated.target.but.service = ర్యాపర్ { $target } కు అప్‌డేట్ అయింది కానీ సర్వీస్ స్టార్ట్ విఫలమైంది; మానవీయంగా రీస్టార్ట్ చేయండి

journal.cli.host.config.run.switch.cannot.create.path.e = solstone journal config: నిరాకరించబడింది: { $path } సృష్టించలేకపోయింది: { $e }

journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers = solstone journal config: నిరాకరించబడింది: నిర్వహించే ర్యాపర్‌లు పరిశీలించలేకపోయింది: { $error }

journal.cli.host.config.run.switch.cannot.lock.managed.wrappers = solstone journal config: నిరాకరించబడింది: నిర్వహించే ర్యాపర్‌లు లాక్ చేయలేకపోయింది: { $error }

journal.cli.host.config.run.switch.could.not.finish.saving.new = కొత్త జర్నల్ లొకేషన్ సేవ్ పూర్తి కాలేదు: { $message }; మళ్ళీ ప్రయత్నం: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes = కొత్త జర్నల్ లొకేషన్ సేవ్ పూర్తి కాలేదు: { $e }; మళ్ళీ ప్రయత్నం: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.stop.service.before = జర్నల్ ఫోల్డర్ మార్చే ముందు సర్వీస్ ఆపలేకపోయింది

journal.cli.host.config.run.switch.now.at.target.could.not = మీ జర్నల్ ఇప్పుడు { $target } వద్ద ఉంది; దాని సర్వీస్ అప్‌డేట్ చేయలేకపోయింది: { $error }; మళ్ళీ ప్రయత్నం: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.service.installed.but.not.running = సర్వీస్ ఇన్‌స్టాల్ అయి ఉంది కానీ నడవడం లేదు; ర్యాపర్ అప్‌డేట్ అయింది.

journal.cli.host.config.run.switch.service.not.installed.wrapper.updated = సర్వీస్ ఇన్‌స్టాల్ కాలేదు; ర్యాపర్ అప్‌డేట్ అయింది.

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service = solstone journal config: ర్యాపర్ { $target } కు మళ్ళీ రాయబడింది కానీ జర్నల్ సర్వీస్ రీస్టార్ట్ నడవలేదు ({ $error }); మానవీయంగా రీస్టార్ట్ చేయండి

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually = solstone journal config: ర్యాపర్ { $target } కు మళ్ళీ రాయబడింది కానీ '{ $literal_1 }' ఎగ్జిట్ { $code }; పరిశీలించి మానవీయంగా రీస్టార్ట్ చేయండి

journal.cli.host.config.run.switch.wrapper.updated.service.restarted = ర్యాపర్ అప్‌డేట్ అయింది; సర్వీస్ రీస్టార్ట్ అయింది.

journal.cli.host.config.run.unsupported.folder.service.action = మద్దతు లేని జర్నల్-ఫోల్డర్ సర్వీస్ చర్య

journal.cli.host.config.service.summary.service.installed.and.running.will = సర్వీస్: ఇన్‌స్టాల్ అయి నడుస్తోంది. సర్వీస్‌ను ఆపి, జర్నల్‌ను తరలించి, ర్యాపర్‌ను మళ్లీ రాసి, సర్వీస్‌ను రీస్టార్ట్ చేస్తారు

journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart = సర్వీస్: ఇన్‌స్టాల్ అయి నడుస్తోంది. ర్యాపర్‌ను మళ్లీ రాసి, సర్వీస్‌ను రీస్టార్ట్ చేస్తారు

journal.cli.host.config.service.summary.service.installed.but.not.running = సర్వీస్: ఇన్‌స్టాల్ అయి ఉంది కానీ నడవడం లేదు; జర్నల్‌ను తరలించి, ర్యాపర్‌ను మళ్లీ రాస్తారు

journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper = సర్వీస్: ఇన్‌స్టాల్ అయి ఉంది కానీ నడవడం లేదు; ర్యాపర్‌ను మళ్లీ రాస్తారు

journal.cli.host.config.service.summary.service.not.installed.will.move = సర్వీస్: ఇన్‌స్టాల్ కాలేదు; జర్నల్‌ను తరలించి, ర్యాపర్‌ను మళ్లీ రాస్తారు

journal.cli.host.config.service.summary.service.not.installed.will.rewrite = సర్వీస్: ఇన్‌స్టాల్ కాలేదు; ర్యాపర్‌ను మళ్లీ రాస్తారు

journal.cli.host.config.show.next.next = తర్వాత: { $next }

journal.cli.host.config.show.source.built.in.default = బిల్ట్-ఇన్ డిఫాల్ట్ ({ $literal_1 })

journal.cli.host.config.show.source.source.tree.fallback = సోర్స్ ట్రీ నుంచి తీసుకున్న ప్రత్యామ్నాయ పాత్

journal.cli.host.config.show.source.user.toml = యూజర్ కాన్ఫిగ్ ({ $literal_1 })

journal.cli.host.config.state.active = యాక్టివ్

journal.cli.host.config.state.not.active = యాక్టివ్ కాదు

journal.cli.host.config.usage = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }

journal.cli.host.config.wrapper.next.move.path.aside.then.run = { $path } పాత్‌ను పక్కకు తరలించండి, ఆపై '{ $literal_1 }' నడపండి

journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run = solstone journal config: నిరాకరించబడింది: { $wrapper } నిర్వహిత ర్యాపర్ కాదు (ముందుగా ర్యాపర్‌ను ఇన్‌స్టాల్ చేయడానికి '{ $literal_1 }' నడపండి)

journal.cli.host.contract.build.bundle.browser.schema.bytes.diverged.from = ఒప్పందం: బ్రౌజర్ స్కీమా బైట్‌లు { $literal_1 } నుండి వేరయ్యాయి

journal.cli.host.contract.build.bundle.cannot.read.browser.schema.path = ఒప్పందం: బ్రౌజర్ స్కీమా { $path } చదవలేకపోయింది: { $error }

journal.cli.host.contract.build.bundle.invalid.json.schema.path = ఒప్పందం: చెల్లని { $literal_1 } స్కీమా { $path }: { $error }

journal.cli.host.contract.build.bundle.missing.required.schema.sources.sources = ఒప్పందం: కావాల్సిన స్కీమా మూలాలు లేవు: { $sources }

journal.cli.host.contract.build.bundle.path.duplicate.format.id.format = ఒప్పందం: { $path }: నకలు జర్నల్ ఒప్పందం ఫార్మాట్ ఐడి '{ $format_id }'

journal.cli.host.contract.build.bundle.path.format.id.must.be = ఒప్పందం: { $path }: { $literal_1 } స్ట్రింగ్ అయి ఉండాలి

journal.cli.host.contract.build.bundle.schema.must.be.json.object = ఒప్పందం: స్కీమా { $literal_1 } ఆబ్జెక్ట్ అయి ఉండాలి: { $path }

journal.cli.host.contract.build.help = usage: { $syntax }{ $line_break }{ $line_break }జర్నల్ ఒప్పందం బండిల్ బిల్డ్ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_15 }రాయకుండా బండిల్ తాజాగా ఉందో తనిఖీ చేయండి.{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }ఒప్పందం సోర్స్ చెక్‌అవుట్ లేదా ఇన్‌స్టాల్ చేసిన ప్యాకేజీ రూట్.{ $line_break }

journal.cli.host.contract.build.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.check.help = usage: { $syntax }{ $line_break }{ $line_break }బండిల్‌ను మరియు జర్నల్ ఫైల్‌లను వాటి స్కీమాలతో పోల్చి తనిఖీ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }తనిఖీ చేయాల్సిన అదనపు జర్నల్ రూట్ (మళ్ళీ ఇవ్వవచ్చు).{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }ఒప్పందం సోర్స్ చెక్‌అవుట్ లేదా ఇన్‌స్టాల్ చేసిన ప్యాకేజీ రూట్.{ $line_break }

journal.cli.host.contract.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.classify.breaking.changes.bundle.malformed = solstone journal contract బండిల్ ఆకృతి తప్పుగా ఉంది

journal.cli.host.contract.classify.breaking.changes.format.removed.format = { $format }: తీసివేసిన ఫార్మాట్

journal.cli.host.contract.classify.breaking.changes.format.removed.key.field.field = { $format }: తీసివేసిన కీ ఫీల్డ్ '{ $field }'

journal.cli.host.contract.classify.breaking.changes.format.removed.producer.path.path = { $format }: తీసివేసిన ప్రొడ్యూసర్ పాత్ '{ $path }'

journal.cli.host.contract.discover.schema.sources.path.missing.meta = ఒప్పందం: { $path }: { $contract_meta } లేదు

journal.cli.host.contract.fixture.journal.fixture.missing.path = ఒప్పందం: ఫిక్స్చర్ జర్నల్ లేదు: { $path }

journal.cli.host.contract.format.errors.invalid.json.schema = చెల్లని { $literal_1 } స్కీమా: { $error }

journal.cli.host.contract.from.root.package.tree.not.found.path = ఒప్పందం: solstone ప్యాకేజీ ట్రీ కనబడలేదు: { $path }

journal.cli.host.contract.help = usage: { $syntax }{ $line_break }{ $line_break }జర్నల్ ఒప్పందం బండిల్‌ను బిల్డ్ చేసి తనిఖీ చేయండి.{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_15 }ఒప్పందం బండిల్‌ను బిల్డ్ చేయండి.{ $line_break }{ $spaces_4 }{ $subcommand_8 }{ $spaces_15 }బండిల్‌ను మరియు జర్నల్ ఫైల్‌లను తనిఖీ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.contract.load.json.invalid.json.in.path = ఒప్పందం: { $path } లో చెల్లని { $literal_1 }: { $error }

journal.cli.host.contract.metadata.path.allowed.producers.must.be = ఒప్పందం: { $path }: { $literal_1 } జాబితా అయి ఉండాలి

journal.cli.host.contract.metadata.path.key.fields.must.be = ఒప్పందం: { $path }: { $literal_1 } జాబితా అయి ఉండాలి

journal.cli.host.contract.metadata.path.missing.metadata.key = ఒప్పందం: { $path }: ఒప్పందం మెటాడేటా లేదు: { $key }

journal.cli.host.contract.resolve.could.not.inspect.current.executable = ఒప్పందం: ప్రస్తుత ఎగ్జిక్యూటబుల్‌ను పరిశీలించలేకపోయింది: { $error }

journal.cli.host.contract.resolve.from.executable.could.not.locate.installed.package = ఒప్పందం: { $path } ఆధారంగా ఇన్‌స్టాల్ చేసిన solstone ప్యాకేజీ గానీ సోర్స్ చెక్‌అవుట్ గానీ కనిపించలేదు

journal.cli.host.contract.run.build.cannot.create.bundle.directory = ఒప్పందం: బండిల్ డైరెక్టరీని సృష్టించలేకపోయింది: { $error }

journal.cli.host.contract.run.build.cannot.write.path = ఒప్పందం: { $path } ను రాయలేకపోయింది: { $error }

journal.cli.host.contract.run.build.path.stale.run.build = { $path } పాతబడింది; `{ $literal_1 }` నడపండి

journal.cli.host.contract.run.build.wrote.path = { $path }కు రాసింది

journal.cli.host.contract.run.check.bundle.artifact.missing.path = ఒప్పందం: బండిల్ ఆర్టిఫ్యాక్ట్ లేదు: { $path }

journal.cli.host.contract.run.check.no.covered.files.found.under = ఒప్పందం: { $path } కింద ఒప్పందం వర్తించే ఫైల్‌లు ఏవీ కనిపించలేదు

journal.cli.host.contract.run.check.tree.not.found.path.expected = ఒప్పందం: జర్నల్ ట్రీ కనిపించలేదు: { $path } (ఉండాల్సిన చోటు: { $expected })

journal.cli.host.contract.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.validate.contract.file.unsupported.file.kind.kind = మద్దతు లేని ఒప్పందం ఫైల్ రకం: { $kind }

journal.cli.host.contract.validate.headered.jsonl.headered.jsonl.requires.header.line = { $literal_1 } కు హెడర్ పంక్తి కావాలి

journal.cli.host.contract.validate.headered.jsonl.invalid.utf8 = చెల్లని { $literal_1 }: { $error }

journal.cli.host.contract.validate.headered.jsonl.line.must.be.json.object = పంక్తి { $literal_1 } ఆబ్జెక్ట్ అయి ఉండాలి

journal.cli.host.contract.validate.headered.jsonl.missing.schema.definition = స్కీమా నిర్వచనం లేదు

journal.cli.host.contract.validate.json.invalid.json = చెల్లని { $literal_1 }: { $error }

journal.cli.host.contract.validated = { $quantity ->
    [one] { $display_count } ఒప్పందం వర్తించే ఫైల్ { $root } కింద తనిఖీ చేయబడింది
   *[other] { $display_count } ఒప్పందం వర్తించే ఫైల్‌లు { $root } కింద తనిఖీ చేయబడ్డాయి
}

journal.cli.host.contract.walk.four.levels.cannot.read.entry = ఒప్పందం: జర్నల్ ఎంట్రీని చదవలేకపోయింది: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.path = ఒప్పందం: { $path } ను చదవలేకపోయింది: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.schema.entry = ఒప్పందం: స్కీమా ఎంట్రీని చదవలేకపోయింది: { $error }

journal.cli.host.convey.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } వెబ్ ఇంటర్‌ఫేస్{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }వెబ్ ఇంటర్‌ఫేస్ కనెక్షన్‌లను స్వీకరించే పోర్ట్{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_2 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_4 }డీబగ్ లాగ్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.cortex.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } { $term_4 } టాలెంట్ మేనేజర్{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_2 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_4 }డీబగ్ లాగ్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.cortex.service.cortex.service.failed = cortex సర్వీస్ విఫలమైంది: { $error }

journal.cli.host.cortex.usage = usage: { $syntax }{ $line_break }

journal.cli.host.down.help = usage: { $syntax }{ $line_break }{ $line_break }జర్నల్ సర్వీస్‌ను ఆపండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.facet.candidates.help = usage: { $syntax }{ $line_break }{ $line_break }పునరావృత ఫాసెట్ సమీక్ష అభ్యర్థులను నమోదు చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }డీబగ్ లాగ్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.facet.candidates.recorded = { $quantity ->
    [one] { $display_count } ఫాసెట్ అభ్యర్థి నమోదు/అప్‌డేట్ అయింది.
   *[other] { $display_count } ఫాసెట్ అభ్యర్థులు నమోదు/అప్‌డేట్ అయ్యాయి.
}

journal.cli.host.facet.candidates.run.facet.candidates = solstone journal facet-candidates: లోపం: { $error }

journal.cli.host.facet.candidates.run.facet.candidates.root.path.not = solstone journal facet-candidates: లోపం: జర్నల్ రూట్ { $path } డైరెక్టరీ కాదు

journal.cli.host.facet.candidates.usage = usage: { $syntax }{ $line_break }

journal.cli.host.grab.help = usage: { $syntax }{ $line_break }{ $line_break }నమోదైన స్క్రీన్ ఫ్రేమ్‌లను చూడండి. కావాలంటే వాటి చిత్రాలను ఫైల్‌లుగా రాయండి.{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_11 }పాత్ టోకెన్‌లు: { $path_tokens }{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_6 }ఎంచుకున్న ఫ్రేమ్ చిత్రాన్ని ఇక్కడ రాయండి ({ $extension }, { $extension_12 }, { $extension_13 }, లేదా{ $line_break }{ $spaces_17 }{ $extension_15 }).{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_8 }అవుట్‌పుట్ పాత్‌లో ఇప్పటికే ఉన్న ఫైల్‌ను భర్తీ చేయండి.{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_9 }పట్టిక లేదా సాదా అవుట్‌పుట్ బదులు { $term } ఎమిట్ చేయండి.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_2 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_4 }డీబగ్ లాగ్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.grab.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.callosum.clients = { $quantity ->
    [one] Callosum: { $clients } క్లయింట్
   *[other] Callosum: { $clients } క్లయింట్‌లు
}

journal.cli.host.health.ced.ready = ced.cpp ధ్వని-ట్యాగ్ ఇంజిన్ మరియు మోడల్ సిద్ధంగా ఉన్నాయి

journal.cli.host.health.ced.unsupported = ced ఇన్‌స్టాల్: మద్దతు లేని ప్లాట్‌ఫామ్ { $os }/{ $arch }; ced ధ్వని-ట్యాగ్ Asset ఫైల్‌లను ఇన్‌స్టాల్ చేయడం లేదు

journal.cli.host.health.crash.attempts = { $quantity ->
    [one] { $space_2 }{ $name } { $attempts } రీస్టార్ట్ ప్రయత్నం
   *[other] { $space_2 }{ $name } { $attempts } రీస్టార్ట్ ప్రయత్నాలు
}

journal.cli.host.health.crash.reason = { $quantity ->
    [one] { $space_2 }{ $name } { $attempts } రీస్టార్ట్ ప్రయత్నం{ $space_2 }{ $reason }
   *[other] { $space_2 }{ $name } { $attempts } రీస్టార్ట్ ప్రయత్నాలు{ $space_2 }{ $reason }
}

journal.cli.host.health.crashed = { $line_break }క్రాష్ అయింది:{ $line_break }

journal.cli.host.health.heartbeat.ok = హృదయ స్పందన: ok{ $line_break }

journal.cli.host.health.heartbeat.stale = { $line_break }హృదయ స్పందన: పాతబడింది ({ $stale })

journal.cli.host.health.held = { $space_2 }నిలిచి ఉంది { $partition } { $reason }

journal.cli.host.health.help = usage: { $syntax }{ $line_break }{ $line_break }సూపర్‌వైజర్ ఉంచిన సర్వీస్ స్థితిని చూపండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }డీబగ్ అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.health.logs.help = usage: { $syntax }{ $line_break }{ $line_break }ఆపరేషన్ సర్వీస్ లాగ్‌లు చూడండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_18 }చూపాల్సిన పంక్తుల సంఖ్య (డిఫాల్ట్: 5){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_20 }లాగ్ అవుట్‌పుట్‌ను అనుసరించండి{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }{ $argument } నుండి వరుసలు చూపండి{ $line_break }{ $spaces_2 }{ $option_13 }{ $spaces_8 }ఒక సర్వీస్ వరుసలు చూపండి{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $argument_16 } కు సరిపోయే వరుసలు చూపండి{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }డీబగ్ అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.health.logs.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.media.absent = మీడియా ప్రాసెసర్: నివేదించడం లేదు

journal.cli.host.health.media.depth.stale = మీడియా ప్రాసెసర్: { $depth } వేచి ఉంది (పాతబడింది, బీకన్ నుండి { $seconds } సె)

journal.cli.host.health.media.idle = మీడియా ప్రాసెసర్: పని లేకుండా

journal.cli.host.health.media.pending = మీడియా ప్రాసెసర్: { $depth } వేచి ఉంది

journal.cli.host.health.media.stale = మీడియా ప్రాసెసర్: పాతబడింది (బీకన్ నుండి { $seconds } సె)

journal.cli.host.health.not.running = కనెక్ట్ కాలేదు: మీ జర్నల్ నడవడం లేదు{ $line_break }

journal.cli.host.health.queue = { $space_2 }వరుసలో { $name } { $count }

journal.cli.host.health.queue.hold = { $space_2 }వరుస-నిలుపు { $reason } { $details }

journal.cli.host.health.rfdetr.assets = ఆబ్జెక్ట్‌లను గుర్తించే సామర్థ్యం తగ్గింది, ఎందుకంటే దాని RF-DETR Asset ఫైల్‌లు అందుబాటులో లేవు. స్క్రీన్ వివరణలు కొనసాగుతాయి. RF-DETR Asset ఫైల్‌లను తనిఖీ చేయడానికి లేదా బాగుచేయడానికి `{ $command }` వాడండి.

journal.cli.host.health.rfdetr.package = వస్తువు గుర్తించడం అందుబాటులో లేదు. మీ జర్నల్‌ను బాగుచేయండి లేదా మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.cli.host.health.rfdetr.ready = rf-detr.cpp ఆబ్జెక్ట్-గుర్తించే ఇంజిన్ మరియు మోడల్ సిద్ధంగా ఉన్నాయి

journal.cli.host.health.rfdetr.unsupported = rf-detr ఇన్‌స్టాల్: మద్దతు లేని ప్లాట్‌ఫామ్ { $os }/{ $arch }; rf-detr ఆబ్జెక్ట్-గుర్తించే Asset ఫైల్‌లను ఇన్‌స్టాల్ చేయడం లేదు

journal.cli.host.health.runtime = కనెక్ట్ కాలేదు: స్థితి రన్‌టైమ్ అందుబాటులో లేదు: { $message }{ $line_break }

journal.cli.host.health.service.days = { $space_2 }{ $name } pid { $pid }{ $space_2 }అప్‌టైమ్ { $days } రోజులు

journal.cli.host.health.service.days.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }అప్‌టైమ్ { $days } రోజులు { $hours } గం

journal.cli.host.health.service.days.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }అప్‌టైమ్ { $days } రోజులు { $hours } గం { $minutes } ని

journal.cli.host.health.service.days.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }అప్‌టైమ్ { $days } రోజులు { $minutes } ని

journal.cli.host.health.service.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }అప్‌టైమ్ { $hours } గం

journal.cli.host.health.service.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }అప్‌టైమ్ { $hours } గం { $minutes } ని

journal.cli.host.health.service.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }అప్‌టైమ్ { $minutes } ని

journal.cli.host.health.service.seconds = { $space_2 }{ $name } pid { $pid }{ $space_2 }అప్‌టైమ్ { $seconds } సె

journal.cli.host.health.services = సర్వీస్‌లు:{ $line_break }

journal.cli.host.health.socket.encoding = కనెక్ట్ కాలేదు: callosum సాకెట్ పాత్ సరైన UTF-8లో లేదు{ $line_break }

journal.cli.host.health.socket.inspect = కనెక్ట్ కాలేదు: callosum సాకెట్‌ను పరిశీలించలేకపోయాం: { $reason }{ $line_break }

journal.cli.host.health.socket.missing = కనెక్ట్ కాలేదు: { $path } వద్ద callosum సాకెట్ కనబడలేదు{ $line_break }

journal.cli.host.health.socket.type = పాత్ Unix సాకెట్ కాదు

journal.cli.host.health.status.error = కనెక్ట్ కాలేదు: సూపర్‌వైజర్ స్థితి లోపం: { $service }: { $reason }{ $line_break }

journal.cli.host.health.status.invalid = కనెక్ట్ కాలేదు: సూపర్‌వైజర్ { $path } వద్ద చెల్లని స్థితి పేలోడ్ పంపింది

journal.cli.host.health.task.running = { $space_2 }{ $name } { $duration } సె

journal.cli.host.health.task.slow = { $space_2 }{ $name } { $duration } సె{ $space_2 }నెమ్మది (పరిమితి { $limit } సె)

journal.cli.host.health.task.stuck = { $space_2 }{ $name } { $duration } సె{ $space_2 }ఇరుక్కుంది (పరిమితి { $limit } సె)

journal.cli.host.health.tasks = పనులు:{ $line_break }

journal.cli.host.health.tasks.empty = పనులు: ఏమీ లేవు{ $line_break }

journal.cli.host.health.timeout = సూపర్‌వైజర్ స్థితి కోసం వేచి ఉండగా టైమ్‌అవుట్ అయింది (10 సె){ $line_break }

journal.cli.host.health.usage = usage: { $syntax }{ $line_break }

journal.cli.host.heartbeat.error = { $command }: { $detail }

journal.cli.host.heartbeat.help = usage: { $syntax }{ $line_break }{ $line_break }నిర్దిష్ట నియమాలతో స్థితిని తనిఖీ చేసి సమస్యలను బాగుచేయండి{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_5 }చివరిసారి ఎప్పుడు తనిఖీ చేసినా పూర్తి తనిఖీని నడపండి{ $line_break }

journal.cli.host.heartbeat.oplog = heartbeat oplog సృష్టించలేకపోయింది: { $detail }

journal.cli.host.heartbeat.usage = usage: { $syntax }{ $line_break }

journal.cli.host.hosted.service.hosted.service.admission.refused = హోస్ట్ చేసిన { $service } సర్వీస్ అంగీకారం నిరాకరించబడింది: { $error }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.day = దిగుమతి రోజు గమనికను చూపలేకపోయింది: { $error }{ $line_break }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.size = దిగుమతి పరిమాణాన్ని చూపలేకపోయింది: { $error }{ $line_break }

journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt = parakeet assets: { $model } { $literal_4 } మోడల్ ({ $literal_3 }) { $literal_2 } నుండి డౌన్‌లోడ్ అవుతోంది. { $literal_1 } చూడండి.

journal.cli.host.install.models.help.v2 = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }{ $line_break }{ $term } యొక్క బండిల్ { $argument } మోడల్‌లను ఇన్‌స్టాల్ చేసి ధృవీకరించండి (లోకల్ { $argument_8 } తో పాటు బండిల్{ $line_break }{ $term_9 }{ $path } assets). డిఫాల్ట్ చర్య లోకల్ { $argument_8 } ఆర్టిఫ్యాక్ట్‌లను తనిఖీ చేసి{ $line_break }లేకపోతే తెస్తుంది; { $flag } మళ్ళీ తెస్తుంది; { $flag_12 } ధృవీకరణ మాత్రమే చేసి,{ $line_break }సమస్య ఉంటే సున్నా కాని కోడ్‌తో నిష్క్రమిస్తుంది.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_15 }బండిల్ assets మరియు లోకల్ { $argument_8 } ఆర్టిఫ్యాక్ట్‌లను తెచ్చుకోకుండా{ $line_break }{ $spaces_24 }ధృవీకరించండి.{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_15 }సిద్ధతను పట్టించుకోకుండా లోకల్ { $argument_8 } ఆర్టిఫ్యాక్ట్‌లను{ $line_break }{ $spaces_24 }మళ్ళీ తెచ్చి ధృవీకరించండి.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_7 }జర్నల్ సిద్ధతకు కావాల్సిన బండిల్ మోడల్‌లను మాత్రమే ఇన్‌స్టాల్ చేయండి లేదా ధృవీకరించండి;{ $line_break }{ $spaces_24 }ఐచ్ఛిక ప్రొవైడర్‌ల ఫైల్‌లను డౌన్‌లోడ్ చేయవద్దు.{ $line_break }{ $spaces_2 }{ $flag_23 } { $choices }{ $line_break }{ $spaces_24 }ఇన్‌స్టాల్ చేయాల్సిన లేదా ధృవీకరించాల్సిన జర్నల్ వేరియంట్. { $literal } అనేది { $literal_27 }{ $path_28 } పై{ $line_break }{ $spaces_24 }{ $argument_26 } ను పాటిస్తుంది, తర్వాత { $literal } గుర్తింపు చేస్తుంది.{ $line_break }

journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform = { $literal_1 } ఇన్‌స్టాల్: మద్దతు లేని ప్లాట్‌ఫామ్ { $os }/{ $arch }; { $literal_1 } ఆబ్జెక్ట్-గుర్తించే Asset ఫైల్‌లను ఇన్‌స్టాల్ చేయడం లేదు

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent = parakeet మోడల్ { $model_name }: { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying = parakeet మోడల్ { $model_name }: డౌన్‌లోడ్‌ను ధృవీకరిస్తోంది

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting = parakeet సెటప్: డౌన్‌లోడ్ మొదలవుతోంది

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files = parakeet సెటప్: కావాల్సిన ఫైల్‌లు డౌన్‌లోడ్ అవుతున్నాయి { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model = parakeet మాట మోడల్ సిద్ధం చేస్తోంది: { $model_name }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model = { $literal_1 } తనిఖీ విఫలమైంది: { $path } వద్ద మోడల్ లేదు

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name = { $literal_1 } తనిఖీ విఫలమైంది: { $name } { $path } వద్ద లేదు

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name.not.executable.at.path = { $literal_1 } తనిఖీ విఫలమైంది: { $name } { $path } వద్ద ఎగ్జిక్యూటబుల్ కాదు

journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing = parakeet మోడల్ పాత్ లేదు

journal.cli.host.install.models.parakeet.ready.parakeet.path.missing = parakeet పాత్ లేదు

journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os = parakeet ఇన్‌స్టాల్: మద్దతు లేని ప్లాట్‌ఫామ్ { $os }/{ $arch }; మద్దతు ఉన్నవి: { $literal_1 }, { $literal_2 }

journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside = parakeet: మాట గుర్తింపు windowsలో జర్నల్ యాప్‌లోనే వస్తుంది, కాబట్టి డౌన్‌లోడ్ చేయాల్సింది ఏమీ లేదు

journal.cli.host.install.models.ready.line.model.ready.path = మోడల్ సిద్ధంగా ఉంది: { $path }

journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu = చెల్లని { $literal_1 }={ $literal_2 }; { $os }/{ $arch } పై { $literal_3 } వాడండి

journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu = చెల్లని { $literal_1 }='{ $value }'; { $literal_3 } లేదా { $literal_2 } వాడండి

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on = వేరియంట్ { $literal_1 } కు { $os } పై మద్దతు లేదు

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch = వేరియంట్ { $literal_1 } కు { $os }/{ $arch } పై మద్దతు లేదు

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on = వేరియంట్ { $literal_1 } కు { $os } పై మద్దతు లేదు

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch = వేరియంట్ { $literal_1 } కు { $os }/{ $arch } పై మద్దతు లేదు

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on = వేరియంట్ { $literal_1 } కు { $os } పై మద్దతు లేదు

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch = వేరియంట్ { $literal_1 } కు { $os }/{ $arch } పై మద్దతు లేదు

journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled = rf-detr assets: బండిల్ { $literal_2 } { $version } ఇంజిన్ ({ $literal_3 }) మరియు { $literal_4 } nano { $literal_5 } వెయిట్స్‌ను ({ $literal_3 }) ధృవీకరిస్తోంది. { $literal_1 } చూడండి.

journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or = ఆబ్జెక్ట్ గుర్తించడం అందుబాటులో లేదు. మీ జర్నల్‌ను బాగుచేయండి లేదా మళ్ళీ ఇన్‌స్టాల్ చేయండి. { $error }

journal.cli.host.install.models.run.inner.speech.install.already.running.wait = వాయిస్ గుర్తింపు కోసం ఇన్‌స్టాలేషన్ ఇప్పటికే జరుగుతోంది. అది పూర్తయ్యే వరకు వేచి ఉండండి

journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed = బండిల్ asset ధృవీకరణ విఫలమైంది: { $error }

journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix = parakeet ఇన్‌స్టాలేషన్ పురోగతిని గమనిస్తున్నాం: { $state }{ $suffix }

journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for = parakeet ఇన్‌స్టాల్ వేరే టార్గెట్ కోసం ఇప్పటికే నడుస్తోంది

journal.cli.host.install.models.run.inner.with.parakeet.install.failed = parakeet ఇన్‌స్టాల్ విఫలమైంది

journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install = parakeet ఇన్‌స్టాల్‌ను చూస్తూ టైమ్‌అవుట్ అయింది

journal.cli.host.install.models.usage = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }

journal.cli.host.install.provider.dispatch.message.provider.install.failed = { $provider } ఇన్‌స్టాల్ విఫలమైంది

journal.cli.host.install.provider.global.local.model.assets.downloading.llama = లోకల్ మోడల్ assets: { $literal_4 } రన్‌టైమ్ ({ $literal_7 }; { $literal_6 } బిల్డ్‌లో { $literal_5 }-లైసెన్స్ ఉన్న రన్‌టైమ్ కాంపోనెంట్‌లు కూడా ఉన్నాయి) మరియు మోడల్ ({ $literal_3 }) { $literal_2 } నుండి డౌన్‌లోడ్ అవుతున్నాయి. { $literal_1 } చూడండి.

journal.cli.host.install.provider.global.local.thinking.downloads.model.and = లోకల్ thinking అవసరమైనప్పుడు మోడల్ మరియు విజన్ ప్రొజెక్టర్ ({ $literal_3 }) { $literal_2 } నుండి డౌన్‌లోడ్ చేస్తుంది. రన్‌టైమ్ జర్నల్‌తో పాటు ఉంటుంది. { $literal_1 } చూడండి.

journal.cli.host.install.provider.global.local.thinking.downloads.model.apache = లోకల్ thinking మోడల్ ({ $literal_3 }) { $literal_2 } నుండి డౌన్‌లోడ్ చేస్తుంది. { $literal_4 } రన్‌టైమ్ జర్నల్‌తో పాటు ఉంటుంది. { $literal_1 } చూడండి.

journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech = { $literal_2 } మరియు దాని మాట మోడల్ windowsలో జర్నల్‌తో పాటు వస్తాయి, కాబట్టి ఇన్‌స్టాల్ చేయాల్సింది ఏమీ లేదు. { $literal_1 } చూడండి.

journal.cli.host.install.provider.global.parakeet.cpp.can.t.run = { $literal_1 } macపై నడవలేదు. దానికి బదులుగా, mac తన { $literal_2 } మోడల్‌తో ట్రాన్స్క్రిప్ట్ రూపొందిస్తుంది.

journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model = { $literal_3 } జర్నల్‌తోనే వస్తుంది. అది నడవడానికి ముందు, మీ జర్నల్ { $literal_2 } నుండి మాట మోడల్‌ను ({ $literal_4 }) ఈ జర్నల్ ప్రొవైడర్ క్యాష్‌లోకి తెస్తుంది. { $literal_1 } చూడండి.

journal.cli.host.install.provider.help = usage: { $syntax }{ $line_break }{ $line_break }ప్రొవైడర్ రన్‌టైమ్‌ను ఇన్‌స్టాల్ చేయండి లేదా మళ్ళీ ప్రయత్నించండి.{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }ఇన్‌స్టాల్ చేయాల్సిన ప్రొవైడర్: '{ $literal }' లేదా '{ $literal_7 }'.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target = లోకల్ ఫింగర్‌ప్రింట్ డిస్పాచ్ target_fingerprint_sha256 ను వదిలేసింది

journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for = { $provider } ఇన్‌స్టాల్ వేరే టార్గెట్ కోసం ఇప్పటికే నడుస్తోంది

journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install = { $provider } ఇన్‌స్టాల్‌ను చూస్తూ టైమ్‌అవుట్ అయింది

journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix = { $provider } ఇన్‌స్టాలేషన్ పురోగతిని గమనిస్తున్నాం: { $state }{ $suffix }

journal.cli.host.install.provider.run.inner.with.parakeet.already.installed = parakeet ఇప్పటికే ఇన్‌స్టాల్ అయి ఉంది

journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local = మద్దతు లేని ప్రొవైడర్ { $provider }; మద్దతు ఉన్నవి: { $literal_1 }

journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed = లోకల్ ఇప్పటికే ఇన్‌స్టాల్ అయి ఉంది

journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider = నిలిపి ఉంచిన { $provider } ఇన్‌స్టాల్ స్థితిని చదవలేకపోయింది: { $error }

journal.cli.host.install.provider.usage = usage: { $syntax }{ $line_break }

journal.cli.host.installation.executable = ప్రస్తుతం నడుస్తున్న ప్రోగ్రామ్ పాత్‌ను గుర్తించలేకపోయాం: { $error }

journal.cli.host.installation.executable.parent = ప్రస్తుత ఎగ్జిక్యూటబుల్‌కు పేరెంట్ డైరెక్టరీ లేదు

journal.cli.host.installation.recovery = ఈ ఇన్‌స్టాల్‌ను ధృవీకరించలేకపోయింది.{ $line_break }తనిఖీ చేయడానికి `{ $setup }` నడపండి. కమాండ్ విజయవంతంగా పూర్తయితే, మళ్లీ ప్రయత్నించండి.{ $line_break }వివరాలు: { $detail }

journal.cli.host.installation.root = { $directory } నుండి ఇన్‌స్టాల్ గుర్తింపు రూట్‌ను రిజల్వ్ చేయలేకపోయింది

journal.cli.host.logs.count = చెల్లని సంఖ్య: { $detail }

journal.cli.host.logs.follow.descriptor = { $path } కు కేటలాగ్ విఫలమైంది: అనుసరిస్తూ oplog డిస్క్రిప్టర్ మారింది

journal.cli.host.logs.follow.empty = లాగ్ ఫైల్‌లు కనబడలేదు.

journal.cli.host.logs.follow.failed = { $operation } { $path } కు విఫలమైంది

journal.cli.host.logs.follow.root = { $path } కు కేటలాగ్ విఫలమైంది: జర్నల్ రూట్ అందుబాటులో లేదు

journal.cli.host.logs.follow.source = { $operation } { $path } కు విఫలమైంది: { $source }

journal.cli.host.logs.grep.compile = రీజెక్స్ నమూనాను కంపైల్ చేయలేకపోయింది

journal.cli.host.logs.grep.invalid = బైట్ ఆఫ్‌సెట్ { $offset } వద్ద చెల్లని రీజెక్స్ నమూనా

journal.cli.host.logs.grep.unsupported = బైట్ ఆఫ్‌సెట్ { $offset } వద్ద మద్దతు లేని రీజెక్స్ ఫీచర్ '{ $family }'

journal.cli.host.logs.health.error = స్థితి లాగ్‌లు: { $detail }

journal.cli.host.logs.health.usage = { $command }: లోపం: { $detail }

journal.cli.host.logs.service.empty = === సర్వీస్ లాగ్‌లు === (oplog ఫైల్‌లు లేవు)

journal.cli.host.logs.service.error = సర్వీస్ లాగ్‌లు: { $detail }

journal.cli.host.logs.service.heading = === సర్వీస్ లాగ్‌లు ===

journal.cli.host.logs.service.operation = { $operation } విఫలమైంది: { $source }

journal.cli.host.logs.service.unsupported = లోపం: మద్దతు లేని ప్లాట్‌ఫామ్ '{ $platform }'

journal.cli.host.logs.since.invalid = చెల్లని సమయం: '{ $input }'. ఉదాహరణకు { $examples } వాడండి

journal.cli.host.logs.since.overflow = Python int C int కు కన్వర్ట్ చేయడానికి చాలా పెద్దది

journal.cli.host.main.windows.service.admission.failed = windows సర్వీస్ అంగీకారం విఫలమైంది: { $error }

journal.cli.host.malformed.jsonl.warning.solstone.observe.utils.invalid.json.at.line.in = { $literal_warning_solstone_observe_utils }:చెల్లని { $literal_json } పంక్తి { $line } వద్ద { $path } లో: { $error }

journal.cli.host.mcp.activity.activity = { $command_solstone_journal_mcp_activity }: { $error }

journal.cli.host.mcp.activity.activity.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_activity } ఈ బిల్డ్‌లో కంపైల్ కాలేదు

journal.cli.host.mcp.activity.activity.unknown.outcome = { $command_solstone_journal_mcp_activity }: తెలియని ఫలితం { $value }

journal.cli.host.mcp.activity.activity.unknown.tool = { $command_solstone_journal_mcp_activity }: తెలియని టూల్ { $value }

journal.cli.host.mcp.activity.bytes = { $space_4 }బైట్‌లు:{ $space_3 }{ $byte_count }

journal.cli.host.mcp.activity.created = { $space_4 }సృష్టించినది: { $created }

journal.cli.host.mcp.activity.help = usage: { $syntax }{ $line_break }{ $spaces_37 }{ $syntax_4 }{ $line_break }{ $spaces_37 }{ $syntax_5 }{ $line_break }{ $line_break }కనెక్షన్‌లు ఏమి అడిగాయి, ప్రతి అభ్యర్థన ఎలా ముగిసింది చూపండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }ఒక bearer టోకెన్ కనెక్షన్ మాత్రమే, దాని లేబుల్‌తో{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }ఒక { $term } కనెక్షన్ మాత్రమే, దాని క్లయింట్ ఐడితో{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }{ $flag } తో, ఒక క్లయింట్ ఐడికి చాలా అనుమతులు ఉన్నప్పుడు ఏది{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_10 }ఈ టూల్‌కు వచ్చిన అభ్యర్థనలు మాత్రమే{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_4 }ఇలా ముగిసిన అభ్యర్థనలు మాత్రమే{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_2 }ఇచ్చిన తేదీ నుంచి{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_4 }ఇచ్చిన తేదీ వరకు, ఆ తేదీతో సహా{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_12 }గరిష్ఠంగా N అభ్యర్థనలు, 1 నుండి 1000 (డిఫాల్ట్: 20){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_15 }{ $term_25 } ముద్రించండి{ $line_break }

journal.cli.host.mcp.activity.no.match = { $examined_quantity ->
    [one] తనిఖీ చేసిన { $examined } నమోదులో సరిపోలిక లేదు; మరిన్ని వెనుక ఉండవచ్చు.
   *[other] తనిఖీ చేసిన { $examined } నమోదుల్లో సరిపోలిక లేదు; మరిన్ని వెనుక ఉండవచ్చు.
}

journal.cli.host.mcp.activity.no.recorded.mcp.activity.matches = నమోదైన { $literal_mcp } కార్యకలాపం ఏదీ సరిపోలేదు.

journal.cli.host.mcp.activity.origin = { $space_4 }మూలం:{ $space_2 }{ $origin }

journal.cli.host.mcp.activity.raise.limit.or.narrow.day.from.day.to.to.see = మరిన్ని చూడటానికి { $literal_limit } పెంచండి లేదా { $literal_day_from }/{ $literal_day_to } తేదీల మధ్య పరిధిని తగ్గించండి.

journal.cli.host.mcp.activity.reason = { $space_4 }కారణం:{ $space_2 }{ $reason }

journal.cli.host.mcp.activity.record = { $space_4 }నమోదు:{ $space_2 }{ $day }/{ $segment }

journal.cli.host.mcp.activity.request = { $space_4 }అభ్యర్థన: { $rendered }

journal.cli.host.mcp.activity.request.arguments.exceeded.the.record.bound.and.were.not.stored = { $space_4 }అభ్యర్థన: (ఆర్గ్యుమెంట్‌లు నమోదు పరిమితి దాటాయి, భద్రం కాలేదు)

journal.cli.host.mcp.activity.request.legacy = { $space_4 }అభ్యర్థన: (స్కీమా 1: నమోదు కాలేదు)

journal.cli.host.mcp.activity.result = { $count_quantity ->
    [one] { $space_4 }ఫలితం:{ $space_2 }{ $count } ఫలితం, Digest { $digest }
   *[other] { $space_4 }ఫలితం:{ $space_2 }{ $count } ఫలితాలు, Digest { $digest }
}

journal.cli.host.mcp.activity.result.targets = { $count_quantity ->
    [one] { $space_4 }ఫలితం:{ $space_2 }{ $count } ఫలితం, Digest { $digest }, టార్గెట్‌లు { $targets }
   *[other] { $space_4 }ఫలితం:{ $space_2 }{ $count } ఫలితాలు, Digest { $digest }, టార్గెట్‌లు { $targets }
}

journal.cli.host.mcp.activity.result.truncated = { $count_quantity ->
    [one] { $space_4 }ఫలితం:{ $space_2 }{ $count } ఫలితం, Digest { $digest }, టార్గెట్‌లు { $targets }, ...
   *[other] { $space_4 }ఫలితం:{ $space_2 }{ $count } ఫలితాలు, Digest { $digest }, టార్గెట్‌లు { $targets }, ...
}

journal.cli.host.mcp.activity.schema.connection = (స్కీమా 1: కనెక్షన్ నమోదు కాలేదు)

journal.cli.host.mcp.activity.shown.complete = { $shown_quantity ->
    [one] తనిఖీ చేసిన { $examined } నమోదుల్లో { $shown } నమోదు చూపబడింది. { $counts }
   *[other] తనిఖీ చేసిన { $examined } నమోదుల్లో { $shown } నమోదులు చూపబడ్డాయి. { $counts }
}

journal.cli.host.mcp.activity.shown.partial = { $shown_quantity ->
    [one] తనిఖీ చేసిన { $examined } నమోదుల్లో { $shown } నమోదు చూపబడింది (మరిన్ని వెనుక ఉండవచ్చు). { $counts }
   *[other] తనిఖీ చేసిన { $examined } నమోదుల్లో { $shown } నమోదులు చూపబడ్డాయి (మరిన్ని వెనుక ఉండవచ్చు). { $counts }
}

journal.cli.host.mcp.activity.unreadable = { $count_quantity ->
    [one] పరిధిలోని { $count } నమోదును పార్స్ చేయడం సాధ్యం కాలేదు, అది పైన లెక్కలో లేదు.
   *[other] పరిధిలోని { $count } నమోదులను పార్స్ చేయడం సాధ్యం కాలేదు, అవి పైన లెక్కలో లేవు.
}

journal.cli.host.mcp.help = usage: { $syntax }{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $line_break }సబ్‌కమాండ్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } endpoint నడపండి{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }ఈ కంప్యూటర్‌లోని ఏజెంట్‌ల కోసం కనెక్షన్ నడపండి{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }{ $term } endpoint స్థితి చూపండి{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }{ $term } bearer టోకెన్‌లను నిర్వహించండి{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }ఏజెంట్ పెయిరింగ్ కోడ్‌ను నిర్వహించండి{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }రిజిస్టర్ అయిన { $term_16 } క్లయింట్‌లను నిర్వహించండి{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }కనెక్షన్ అనుమతులను నిర్వహించండి{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }కనెక్షన్‌లు ఏమి అడిగాయి, ప్రతి అభ్యర్థన ఎలా ముగిసింది చూపండి{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }పోర్ట్ తెరవకుండా { $term } ద్వారా ఒకసారి చదవండి{ $line_break }

journal.cli.host.mcp.local.door.help = usage: { $syntax }{ $line_break }{ $line_break }ఈ కంప్యూటర్‌లోని ఏజెంట్‌ల కోసం కనెక్షన్ నడపండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.mcp.local.door.local.door.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_local_door } ఈ బిల్డ్‌లో కంపైల్ కాలేదు

journal.cli.host.mcp.local.door.mcp.local.door.failed = mcp local-door విఫలమైంది: { $class }

journal.cli.host.mcp.oauth.error.detail = { $command_solstone_journal_mcp } { $command } { $operation }: { $error }

journal.cli.host.mcp.oauth.help = usage: { $syntax }{ $line_break }{ $line_break }రిజిస్టర్ అయిన { $term } క్లయింట్‌లను నిర్వహించండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $line_break }సబ్‌కమాండ్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }రిజిస్టర్ అయిన { $term } క్లయింట్‌లను జాబితా చేయండి{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_6 }రిజిస్టర్ అయిన { $term } క్లయింట్‌ను రివోక్ చేయండి{ $line_break }

journal.cli.host.mcp.oauth.list.help = usage: { $syntax }{ $line_break }{ $line_break }రిజిస్టర్ అయిన { $term } క్లయింట్‌లను జాబితా చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.mcp.oauth.oauth.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_oauth } ఈ బిల్డ్‌లో కంపైల్ కాలేదు

journal.cli.host.mcp.oauth.oauth.revoke.no.such.oauth.client = { $command_solstone_journal_mcp_oauth_revoke }: అలాంటి { $literal_oauth } క్లయింట్ లేదు

journal.cli.host.mcp.oauth.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }రిజిస్టర్ అయిన { $term } క్లయింట్‌ను రివోక్ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_13 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_2 }రివోక్ చేయాల్సిన క్లయింట్{ $line_break }

journal.cli.host.mcp.oauth.revoked.oauth.client = { $literal_oauth } క్లయింట్ { $client_id } రివోక్ చేయబడింది.

journal.cli.host.mcp.pairing.at.expires.at = గడువు: { $expires_at }.

journal.cli.host.mcp.pairing.at.it.works.only.at.your.own.domain = ఇది మీ సొంత డొమైన్‌లో మాత్రమే పనిచేస్తుంది.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer = ఇది ఈ కంప్యూటర్‌లోని ఏజెంట్‌కు మాత్రమే పనిచేస్తుంది.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer.to = ఇది ఈ కంప్యూటర్‌లోని ఏజెంట్‌కు మాత్రమే పనిచేస్తుంది. ఏజెంట్‌ను మరో విధంగా కనెక్ట్ చేయడానికి { $literal_door } lan, { $literal_solstone_me } లేదా hostname వాడండి.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.your.network = ఇది మీ నెట్‌వర్క్‌లోని ఏజెంట్‌కు మాత్రమే పనిచేస్తుంది.

journal.cli.host.mcp.pairing.at.it.works.only.through.solstone.me = ఇది { $literal_solstone_me } ద్వారా మాత్రమే పనిచేస్తుంది.

journal.cli.host.mcp.pairing.at.pairing.generate.no.hostname.is.set.up.for.this.journal = { $command_solstone_journal_mcp_pairing_generate }: ఈ జర్నల్‌కు hostname సెటప్ కాలేదు. ముందు ఏజెంట్‌ల వ్యూలో సెటప్ చేయండి.

journal.cli.host.mcp.pairing.at.pairing.generate.this.journal.s.config.could.not.be.read = { $command_solstone_journal_mcp_pairing_generate }: ఈ జర్నల్ కాన్ఫిగ్ చదవలేకపోయింది.

journal.cli.host.mcp.pairing.at.pairing.revoke.no.active.pairing.code.to.revoke = { $command_solstone_journal_mcp_pairing_revoke }: రివోక్ చేయడానికి యాక్టివ్ పెయిరింగ్ కోడ్ లేదు

journal.cli.host.mcp.pairing.at.revoked.the.active.pairing.code = యాక్టివ్ పెయిరింగ్ కోడ్ రివోక్ చేయబడింది.

journal.cli.host.mcp.pairing.at.save.this.now.it.will.not.be.shown.again.and = దీన్ని ఇప్పుడే సేవ్ చేయండి. ఇది మళ్లీ కనిపించదు, తిరిగి పొందలేరు:

journal.cli.host.mcp.pairing.generate.help = usage: { $syntax }{ $line_break }{ $line_break }ఏజెంట్ కోసం పెయిరింగ్ కోడ్ తయారు చేయండి. కోడ్ 10 నిమిషాల పాటు చెల్లుతుంది, ఒక్కసారే వాడవచ్చు. అది ఒక్కసారే కనిపిస్తుంది.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $flag } { $choices }{ $line_break }{ $spaces_24 }కోడ్ ఎక్కడ పనిచేస్తుంది (డిఫాల్ట్: { $literal }, ఈ కంప్యూటర్‌లోని ఏజెంట్){ $line_break }

journal.cli.host.mcp.pairing.generated = పెయిరింగ్ కోడ్ తయారైంది. ఇది 10 నిమిషాల పాటు చెల్లుతుంది, ఒక్కసారే వాడవచ్చు.

journal.cli.host.mcp.pairing.help = usage: { $syntax }{ $line_break }{ $line_break }ఏజెంట్ పెయిరింగ్ కోడ్‌ను నిర్వహించండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $line_break }సబ్‌కమాండ్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_4 }పెయిరింగ్ కోడ్ తయారు చేయండి{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_6 }ప్రస్తుత పెయిరింగ్ కోడ్‌ను రివోక్ చేయండి{ $line_break }

journal.cli.host.mcp.pairing.pairing.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_pairing } ఈ బిల్డ్‌లో కంపైల్ కాలేదు

journal.cli.host.mcp.pairing.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }ప్రస్తుత పెయిరింగ్ కోడ్‌ను రివోక్ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.mcp.permission.categories = వర్గాలు: { $categories }

journal.cli.host.mcp.permission.clear.help = usage: { $syntax }{ $line_break }{ $line_break }ఒక కనెక్షన్ అనుమతులను తీసివేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }bearer టోకెన్ కనెక్షన్, దాని లేబుల్‌తో{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }{ $term } కనెక్షన్, దాని క్లయింట్ ఐడితో{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }{ $flag } తో, ఒక క్లయింట్ ఐడికి చాలా అనుమతులు ఉన్నప్పుడు ఏది{ $line_break }

journal.cli.host.mcp.permission.cleared.permission.for.connection = { $connection } కనెక్షన్‌కు ఇచ్చిన అనుమతిని తీసివేశాం.

journal.cli.host.mcp.permission.connection = కనెక్షన్: { $connection }

journal.cli.host.mcp.permission.evaluation = మూల్యాంకనం: { $evaluation }

journal.cli.host.mcp.permission.generation = జనరేషన్: { $generation }

journal.cli.host.mcp.permission.help = usage: { $syntax }{ $line_break }{ $line_break }కనెక్షన్ అనుమతులను నిర్వహించండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $line_break }సబ్‌కమాండ్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }అనుమతులు చూపండి, ప్రతి కనెక్షన్‌కు లేదా ఒకదానికి{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_9 }ఒక కనెక్షన్ అనుమతులను సెట్ చేయండి{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_7 }ఒక కనెక్షన్ అనుమతులను తీసివేయండి{ $line_break }

journal.cli.host.mcp.permission.list.facets = { $connection }{ $tab }జనరేషన్: { $generation }{ $tab }మూల్యాంకనం: { $evaluation }{ $tab }చదవడం: ఫాసెట్‌లు ({ $facets })

journal.cli.host.mcp.permission.list.none = { $connection }{ $tab }జనరేషన్: { $generation }{ $tab }మూల్యాంకనం: { $evaluation }{ $tab }చదివే అనుమతి లేదు

journal.cli.host.mcp.permission.list.whole = { $connection }{ $tab }జనరేషన్: { $generation }{ $tab }మూల్యాంకనం: { $evaluation }{ $tab }చదవడం: { $literal_whole_journal }

journal.cli.host.mcp.permission.no.mcp.connection.permissions.configured = { $literal_mcp } కనెక్షన్ అనుమతులు కాన్ఫిగర్ కాలేదు.

journal.cli.host.mcp.permission.no.permission.was.configured.for.connection = కనెక్షన్ { $connection } కు అనుమతి కాన్ఫిగర్ కాలేదు.

journal.cli.host.mcp.permission.permission.clear = { $command_solstone_journal_mcp_permission_clear }: { $error }

journal.cli.host.mcp.permission.permission.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_permission } నిర్వహణ ఈ బిల్డ్‌లో కంపైల్ కాలేదు

journal.cli.host.mcp.permission.permission.no.permission.configured = అనుమతి: అనుమతి కాన్ఫిగర్ కాలేదు

journal.cli.host.mcp.permission.permission.set = { $command_solstone_journal_mcp_permission_set }: { $error }

journal.cli.host.mcp.permission.permission.set.choose.a.category.from = { $command_solstone_journal_mcp_permission_set }: { $categories } నుండి ఒక వర్గం ఎంచుకోండి

journal.cli.host.mcp.permission.permission.set.choose.places.precision = { $command_solstone_journal_mcp_permission_set }: { $levels } నుండి ఒక ప్రదేశ వివర స్థాయి ఎంచుకోండి

journal.cli.host.mcp.permission.permission.set.places.precision.requires.places = { $command_solstone_journal_mcp_permission_set }: { $flag } కు { $category_flag } కావాలి

journal.cli.host.mcp.permission.permission.show = { $command_solstone_journal_mcp_permission_show }: { $error }

journal.cli.host.mcp.permission.places.precision = ప్రదేశ వివరం: { $precision }

journal.cli.host.mcp.permission.read.no.read.permission.configured = చదవడం:{ $space_7 }చదివే అనుమతి కాన్ఫిగర్ కాలేదు

journal.cli.host.mcp.permission.scope.facets = చదివే స్కోప్: ఫాసెట్‌లు ({ $facets })

journal.cli.host.mcp.permission.scope.whole = చదివే స్కోప్: { $literal_whole_journal }

journal.cli.host.mcp.permission.set.help.v3 = usage: { $syntax }{ $line_break }{ $spaces_43 }{ $syntax_4 }{ $line_break }{ $spaces_43 }{ $syntax_5 }{ $line_break }{ $line_break }ఒక కనెక్షన్ అనుమతులను సెట్ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }bearer టోకెన్ కనెక్షన్, దాని లేబుల్‌తో{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }{ $term } కనెక్షన్, దాని క్లయింట్ ఐడితో{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }ఒక క్లయింట్ ఐడీకి ఒకటి కంటే ఎక్కువ అనుమతులు ఉంటే, { $flag }తో దాన్ని ఎంచుకోండి{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_2 }ఈ కనెక్షన్ చదవగల ఒక రకం (ప్రతి రకానికి ఆప్షన్‌ను మళ్లీ ఇవ్వండి){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_8 }జర్నల్ చదవడానికి, ఈ ఫాసెట్ మాత్రమే, పేరుతో; మరిన్ని ఫాసెట్‌ల కోసం ఆప్షన్‌ను మళ్లీ ఇవ్వండి (డిఫాల్ట్: జర్నల్ మొత్తం){ $line_break }

journal.cli.host.mcp.permission.set.help.places.precision = { $spaces_2 }{ $option }{ $spaces_2 }{ $flag } ఉన్నప్పుడు ప్రదేశ వివరం: { $values } (డిఫాల్ట్: { $default }){ $line_break }

journal.cli.host.mcp.permission.set.mcp.read.permission.for.connection.generation = { $connection } కనెక్షన్‌కు { $literal_mcp } చదివే అనుమతిని సెట్ చేశాం (జనరేషన్ { $generation }).

journal.cli.host.mcp.permission.show.help = usage: { $syntax }{ $line_break }{ $line_break }అనుమతులు చూపండి, ప్రతి కనెక్షన్‌కు లేదా ఒకదానికి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }bearer టోకెన్ కనెక్షన్, దాని లేబుల్‌తో{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }{ $term } కనెక్షన్, దాని క్లయింట్ ఐడితో{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }{ $flag } తో, ఒక క్లయింట్ ఐడికి చాలా అనుమతులు ఉన్నప్పుడు ఏది{ $line_break }

journal.cli.host.mcp.probe.help = usage: { $syntax }{ $line_break }{ $spaces_34 }{ $flag } { $argument } { $flag_6 } { $term }{ $line_break }{ $line_break }పోర్ట్ తెరవకుండానే, ఎంచుకున్న కనెక్షన్ తరఫున { $term_8 } ద్వారా ఒకసారి చదవండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_8 }bearer టోకెన్ కనెక్షన్, దాని లేబుల్‌తో{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_4 }{ $term_16 } కనెక్షన్, దాని క్లయింట్ ఐడితో{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_2 }{ $flag_18 } తో, ఒక క్లయింట్ ఐడికి చాలా అనుమతులు ఉన్నప్పుడు ఏది{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_10 }పిలవాల్సిన టూల్{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_5 }టూల్ ఆర్గ్యుమెంట్‌లు, { $term } ఆబ్జెక్ట్‌గా{ $line_break }

journal.cli.host.mcp.service.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } endpoint నడపండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.mcp.service.mcp.service.failed = mcp సర్వీస్ విఫలమైంది: { $class }

journal.cli.host.mcp.service.service.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_service } ఈ బిల్డ్‌లో కంపైల్ కాలేదు

journal.cli.host.mcp.status.capability.compiled.in.true = సామర్థ్యం కంపైల్ అయి ఉంది: true

journal.cli.host.mcp.status.capability.disabled = సామర్థ్యం: డిసేబుల్ అయి ఉంది

journal.cli.host.mcp.status.capability.enabled = సామర్థ్యం: ఎనేబుల్ అయి ఉంది

journal.cli.host.mcp.status.capability.error = సామర్థ్యం: లోపం

journal.cli.host.mcp.status.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } endpoint స్థితి చూపండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.mcp.status.lan.disabled = lan డోర్: ఆఫ్ (పోర్ట్ { $port })

journal.cli.host.mcp.status.lan.enabled = lan డోర్: పోర్ట్ { $port } వద్ద ఎనేబుల్ అయి ఉంది

journal.cli.host.mcp.status.local.disabled = లోకల్ డోర్: { $resource } వద్ద ఎనేబుల్ కాలేదు

journal.cli.host.mcp.status.local.enabled = లోకల్ డోర్: { $resource } వద్ద ఎనేబుల్ అయి ఉంది

journal.cli.host.mcp.status.mcp.capability.config.status.only.this.does.not.report.service = { $literal_mcp } సామర్థ్యం/కాన్ఫిగ్ స్థితి మాత్రమే; సర్వీస్ నడుస్తోందో ఇది చెప్పదు.

journal.cli.host.mcp.status.status.could.not.read.bearer.token.ledger = { $command_solstone_journal_mcp_status }: bearer టోకెన్ లెడ్జర్ చదవలేకపోయింది: { $error }

journal.cli.host.mcp.status.status.could.not.read.mcp.capability.configuration = { $command_solstone_journal_mcp_status }: { $literal_mcp } సామర్థ్యం కాన్ఫిగ్ చదవలేకపోయింది: { $error }

journal.cli.host.mcp.status.status.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_status } ఈ బిల్డ్‌లో కంపైల్ కాలేదు

journal.cli.host.mcp.status.status.mcp.capability.configuration.is.invalid = { $command_solstone_journal_mcp_status }: { $literal_mcp } సామర్థ్యం కాన్ఫిగ్ తప్పు: { $error }

journal.cli.host.mcp.status.token.count = టోకెన్ సంఖ్య: { $count }

journal.cli.host.mcp.status.token.unavailable = టోకెన్ సంఖ్య: అందుబాటులో లేదు

journal.cli.host.mcp.token.create.help = usage: { $syntax }{ $line_break }{ $line_break }కనెక్షన్ కోసం bearer టోకెన్ తయారు చేయండి. టోకెన్ ఒక్కసారి చూపబడుతుంది.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }టోకెన్ ఏ కనెక్షన్‌కో ఆ పేరు{ $line_break }

journal.cli.host.mcp.token.created.bearer.token.for.label = లేబుల్ { $label } కు bearer టోకెన్ సృష్టించబడింది.

journal.cli.host.mcp.token.grant.before.the.agent.connects.an.agent.that.connected.first = ఏజెంట్ కనెక్ట్ అవ్వకముందే అనుమతి ఇవ్వండి. ముందే కనెక్ట్ అయిన ఏజెంట్ మళ్ళీ కనెక్ట్ అయ్యే వరకు పాత టూల్ జాబితానే ఉంచుకుంటుంది.

journal.cli.host.mcp.token.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } bearer టోకెన్‌లను నిర్వహించండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $line_break }సబ్‌కమాండ్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_6 }కనెక్షన్ కోసం bearer టోకెన్ తయారు చేయండి{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_8 }టోకెన్‌లను జాబితా చేయండి{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_6 }టోకెన్‌ను రివోక్ చేయండి{ $line_break }

journal.cli.host.mcp.token.list.help = usage: { $syntax }{ $line_break }{ $line_break }ప్రతి టోకెన్ లేబుల్‌ను, అది ఎప్పుడు సృష్టించబడిందో జాబితా చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.mcp.token.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }లేబుల్‌తో గుర్తించిన bearer టోకెన్‌ను రివోక్ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }రివోక్ చేయాల్సిన టోకెన్ లేబుల్{ $line_break }

journal.cli.host.mcp.token.revoked.bearer.token.for.label = { $label } లేబుల్‌తో ఉన్న bearer టోకెన్ రివోక్ అయింది.

journal.cli.host.mcp.token.save.this.token.now.it.will.not.be.shown.again = ఈ టోకెన్‌ను ఇప్పుడే సేవ్ చేయండి. ఇది మళ్ళీ చూపబడదు, తిరిగి పొందలేరు:

journal.cli.host.mcp.token.token.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_token } నిర్వహణ ఈ బిల్డ్‌లో కంపైల్ కాలేదు

journal.cli.host.mcp.token.until.you.grant.it.read.access.an.agent.using.this = దానికి అనుమతులు సెట్ చేసే వరకు, ఈ టోకెన్ వాడే ఏజెంట్ { $literal_save_memory } మరియు { $literal_recall_memory } మాత్రమే చూడగలదు. జర్నల్ చదవడానికి, అలాగే అందుబాటులో ఉన్నప్పుడు టైల్‌లను చదవడానికి మరియు సూచించడానికి everyday ప్రీసెట్‌ను వర్తింపజేయడానికి (జర్నల్ చదవడాన్ని ఆ ఫాసెట్‌కు మాత్రమే పరిమితం చేయడానికి { $literal_facet } NAME జోడించండి; టైల్‌లు ఇప్పటికీ జర్నల్ మొత్తానికి వర్తిస్తాయి):

journal.cli.host.mcp.usage = usage: { $syntax }{ $line_break }

journal.cli.host.navigate.error.is.no.longer.supported.put.facet.selection.in.the.destination.url.for = { $command }: లోపం: { $option }కు ఇక మద్దతు లేదు. ఫాసెట్ ఎంపికను వెళ్లాల్సిన { $term }లో చేర్చండి; ఉదాహరణకు, { $path }

journal.cli.host.navigate.help = usage: { $syntax }{ $line_break }{ $line_break }బ్రౌజర్‌ను ఒక పాత్‌కు తీసుకెళ్లండి.{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_18 }వెళ్లాల్సిన { $term } పాత్.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.navigate.print.navigation.navigate.path = వెళ్లండి: { $path }

journal.cli.host.navigate.run.navigate.callosum.socket.unavailable.path = solstone journal navigate: లోపం: { $literal_1 } సాకెట్ అందుబాటులో లేదు: { $path }

journal.cli.host.navigate.run.navigate.failed.encode.callosum.request = solstone journal navigate: లోపం: { $literal_1 } అభ్యర్థనను ఎన్‌కోడ్ చేయడం సాధ్యం కాలేదు: { $error }

journal.cli.host.navigate.usage = usage: { $syntax }{ $line_break }

journal.cli.host.open.help = usage: { $syntax }{ $line_break }{ $line_break }ఒక్కసారి మాత్రమే వాడగల లింక్‌తో మీ జర్నల్‌ను బ్రౌజర్‌లో తెరవండి.{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_10 }తెరవాల్సిన పేజీ (డిఫాల్ట్: /){ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_3 }బ్రౌజర్ తెరవడానికి బదులుగా, ఒక్కసారి మాత్రమే వాడగల లింక్‌ను చూపండి{ $line_break }

journal.cli.host.open.mint.could.not.make.link = మీ జర్నల్ లింక్ తయారు చేయలేకపోయింది: { $error }

journal.cli.host.open.mint.could.not.make.link.try = మీ జర్నల్ లింక్ తయారు చేయలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.cli.host.open.mint.response.from.could.not.be = మీ జర్నల్ నుండి వచ్చిన సమాధానం చదవలేకపోయింది. మళ్ళీ ప్రయత్నించండి.

journal.cli.host.open.run.browser.could.not.be.opened = ఇక్కడ బ్రౌజర్ తెరవలేకపోయింది. { $literal_1 } తో ఈ కమాండ్ మళ్ళీ నడపండి, అది ముద్రించే లింక్‌ను ఒక నిమిషంలో తెరవండి.

journal.cli.host.open.run.open.it.from.another.computer = మరో కంప్యూటర్ నుండి తెరవాలంటే, ముందు జర్నల్ పోర్ట్‌లను { $literal_1 } మీదుగా ఫార్వర్డ్ చేయండి, ఆ టర్మినల్ తెరిచి ఉంచండి:

journal.cli.host.open.run.open.url.path = మీ జర్నల్ తెరవండి: { $url }{ $path }

journal.cli.host.open.socket.linux.down.isn.t.running.for.this = ఈ కంప్యూటర్‌లో ఈ ఖాతాకు మీ జర్నల్ నడవడం లేదు, కాబట్టి తెరవడానికి ఏమీ లేదు. { $literal_1 } తో స్టార్ట్ చేయండి.

journal.cli.host.open.socket.linux.old.running.older.than.this.command = నడుస్తున్న జర్నల్ ఈ కమాండ్ కంటే పాతది. { $literal_1 } తో రీస్టార్ట్ చేసి, తర్వాత { $literal_2 }, మళ్ళీ ప్రయత్నించండి.

journal.cli.host.open.socket.mac.down.isn.t.running.for.this = ఈ కంప్యూటర్‌లో ఈ ఖాతాకు మీ జర్నల్ నడవడం లేదు, కాబట్టి తెరవడానికి ఏమీ లేదు. స్టార్ట్ చేయడానికి జర్నల్ యాప్ తెరవండి.

journal.cli.host.open.socket.mac.old.running.older.than.this.command = నడుస్తున్న జర్నల్ ఈ కమాండ్ కంటే పాతది. జర్నల్ యాప్ మూసివేయండి, మళ్ళీ తెరిచి, ప్రయత్నించండి.

journal.cli.host.open.socket.windows.down.isn.t.running.for.this = ఈ కంప్యూటర్‌లో ఈ ఖాతాకు మీ జర్నల్ నడవడం లేదు, కాబట్టి తెరవడానికి ఏమీ లేదు. జర్నల్ యాప్ నుండి స్టార్ట్ చేసి, మళ్ళీ ప్రయత్నించండి.

journal.cli.host.open.socket.windows.old.running.older.than.this.command = నడుస్తున్న జర్నల్ ఈ కమాండ్ కంటే పాతది. జర్నల్ యాప్ నుండి రీస్టార్ట్ చేసి, మళ్ళీ ప్రయత్నించండి.

journal.cli.host.open.usage = usage: { $syntax }{ $line_break }

journal.cli.host.parser.convey.argument.journal.expected.one.argument = { $command }: లోపం: ఆర్గ్యుమెంట్ { $flag }: ఒక ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.convey.argument.port.expected.one.argument = { $command }: లోపం: ఆర్గ్యుమెంట్ { $flag }: ఒక ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.convey.argument.port.invalid.int.value = { $command }: లోపం: ఆర్గ్యుమెంట్ { $flag }: పూర్ణాంకం కాదు

journal.cli.host.parser.convey.argument.port.invalid.int.value.value = { $command }: లోపం: ఆర్గ్యుమెంట్ { $flag }: పూర్ణాంకం కాదు: '{ $value }'

journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535 = { $command }: లోపం: ఆర్గ్యుమెంట్ { $flag }: 1 నుండి 65535 మధ్య ఉండాలి

journal.cli.host.parser.convey.the.following.arguments.are.required.port = { $command }: లోపం: ఈ ఆర్గ్యుమెంట్‌లు తప్పనిసరి: { $flag }

journal.cli.host.parser.convey.unrecognized.arguments.arguments = { $command }: లోపం: గుర్తించని ఆర్గ్యుమెంట్‌లు: { $arguments }

journal.cli.host.parser.cortex.unrecognized.arguments.arguments = { $command }: లోపం: గుర్తించని ఆర్గ్యుమెంట్‌లు: { $arguments }

journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value = { $command }: లోపం: ఆర్గ్యుమెంట్ { $flag }: పూర్ణాంకం కాదు: '{ $value }'

journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535 = { $command }: లోపం: ఆర్గ్యుమెంట్ { $flag }: 1 నుండి 65535 మధ్య ఉండాలి

journal.cli.host.parser.grab.argument.out.expected.one.argument = { $command }: లోపం: ఆర్గ్యుమెంట్ { $flag }: ఒక ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode = { $command }: లోపం: పాత్ టోకెన్‌లు సరైన Unicode అయి ఉండాలి

journal.cli.host.parser.grab.unrecognized.arguments.arguments = { $command }: లోపం: గుర్తించని ఆర్గ్యుమెంట్‌లు: { $arguments }

journal.cli.host.parser.mcp.activity.expected.argument.after.name = { $command }: లోపం: { $name } తర్వాత ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000 = { $command }: లోపం: { $flag } 1 నుండి 1000 మధ్య ఉండాలి

journal.cli.host.parser.mcp.activity.must.be.nonempty.name = { $command }: లోపం: { $name } ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other = { $command }: లోపం: తెలియని ఆప్షన్ { $other }; అంగీకరించేవి: { $flag }, { $flag_2 }, { $flag_3 }, { $flag_4 }, { $flag_5 }, { $flag_6 }, { $flag_7 }, { $flag_8 }, { $flag_9 }

journal.cli.host.parser.mcp.invalid.mcp.command.value = { $command }: లోపం: { $term } కమాండ్ తప్పు: { $value }

journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: లోపం: client-id సరైన { $term } అయి ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument = { $command }: లోపం: { $flag } { $argument } ఆర్గ్యుమెంట్ ఒక్కటే కావాలి

journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id = { $command }: లోపం: ఈ ఆర్గ్యుమెంట్‌లు తప్పనిసరి: { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value = { $command }: లోపం: { $term } oauth కమాండ్ తప్పు: { $value }

journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke = { $command }: లోపం: ఈ ఆర్గ్యుమెంట్‌లు తప్పనిసరి: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument = { $command }: లోపం: ఐచ్ఛిక { $syntax } ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value = { $command }: లోపం: { $term } pairing కమాండ్ తప్పు: { $value }

journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke = { $command }: లోపం: ఈ ఆర్గ్యుమెంట్‌లు తప్పనిసరి: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname = { $command }: లోపం: తెలియని డోర్, { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 } లో ఒకటి ఎంచుకోండి

journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value = { $command }: లోపం: { $term } permission కమాండ్ తప్పు: { $value }

journal.cli.host.parser.mcp.permission.set.at.least.one.category.is.required = { $command }: లోపం: కనీసం ఒక { $flag } తప్పనిసరి

journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty = { $command }: లోపం: వర్గం ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty = { $command }: లోపం: వర్గం సరైన { $term } అయి ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.permission.set.expected.argument.after.category = { $command }: లోపం: { $flag } తర్వాత ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet = { $command }: లోపం: { $flag } తర్వాత ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision = { $command }: లోపం: { $flag } తర్వాత ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty = { $command }: లోపం: ఫాసెట్ పేరు ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty = { $command }: లోపం: ఫాసెట్ పేరును సరైన { $term }లో ఇవ్వండి. పేరు ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty = { $command }: లోపం: ప్రదేశ వివరం ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty = { $command }: లోపం: ప్రదేశ వివరం సరైన { $term } అయి ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.permission.set.places.precision.repeated = { $command }: లోపం: { $flag } ఒక్కసారి మాత్రమే ఇవ్వవచ్చు

journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear = { $command }: లోపం: ఈ ఆర్గ్యుమెంట్‌లు తప్పనిసరి: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.mcp.probe.arguments.is.required = { $command }: లోపం: { $flag } తప్పనిసరి

journal.cli.host.parser.mcp.probe.expected.argument.after.arguments = { $command }: లోపం: { $flag } తర్వాత ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.mcp.probe.expected.argument.after.tool = { $command }: లోపం: { $flag } తర్వాత ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.mcp.probe.tool.is.required = { $command }: లోపం: { $flag } తప్పనిసరి

journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token = { $command }: లోపం: { $flag } ను { $flag_2 } తో కలిపి వాడలేరు

journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty = { $command }: లోపం: సృష్టి సమయం ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty = { $command }: లోపం: సృష్టి సమయం సరైన { $term } అయి ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.target.expected.argument.after.created = { $command }: లోపం: { $flag } తర్వాత ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.mcp.target.expected.argument.after.oauth = { $command }: లోపం: { $flag } తర్వాత ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.mcp.target.expected.argument.after.token = { $command }: లోపం: { $flag } తర్వాత ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty = { $command }: లోపం: oauth client-id ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: లోపం: oauth client-id సరైన { $term } అయి ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required = { $command }: లోపం: { $flag } లేదా { $flag_2 } లో ఒకటి తప్పనిసరి

journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both = { $command }: లోపం: { $flag } లేదా { $flag_2 } లో ఒకటి ఇవ్వండి, రెండూ కాదు

journal.cli.host.parser.mcp.target.token.label.must.be.nonempty = { $command }: లోపం: టోకెన్ లేబుల్ ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty = { $command }: లోపం: టోకెన్ లేబుల్ సరైన { $term } అయి ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.target.unexpected.argument.option = { $command }: లోపం: ఊహించని ఆర్గ్యుమెంట్: { $option }

journal.cli.host.parser.mcp.the.following.arguments.are.required.service.local.door.status.token.pairing.oauth.permission.activity.probe = { $command }: లోపం: ఈ ఆర్గ్యుమెంట్‌లు తప్పనిసరి: { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value = { $command }: లోపం: { $term } token కమాండ్ తప్పు: { $value }

journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument = { $command }: లోపం: { $flag } { $argument } ఆర్గ్యుమెంట్ ఒక్కటే కావాలి

journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty = { $command }: లోపం: లేబుల్ సరైన { $term } అయి ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label = { $command }: లోపం: ఈ ఆర్గ్యుమెంట్‌లు తప్పనిసరి: { $flag } { $argument }

journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke = { $command }: లోపం: ఈ ఆర్గ్యుమెంట్‌లు తప్పనిసరి: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.schedule.unrecognized.arguments.arguments = { $command }: లోపం: గుర్తించని ఆర్గ్యుమెంట్‌లు: { $arguments }

journal.cli.host.parser.spl.invalid.choice.choose.from.service.value = { $command }: లోపం: ఎంపిక తప్పు: { $value } ({ $literal } నుండి ఎంచుకోండి)

journal.cli.host.parser.spl.the.following.arguments.are.required.service = { $command }: లోపం: ఈ ఆర్గ్యుమెంట్‌లు తప్పనిసరి: { $literal }

journal.cli.host.parser.spl.unrecognized.arguments.arguments = { $command }: లోపం: గుర్తించని ఆర్గ్యుమెంట్‌లు: { $arguments }

journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated = { $command }: లోపం: ఆర్గ్యుమెంట్ { $flag }: మళ్ళీ ఇవ్వలేరు

journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument = { $command }: లోపం: ఆర్గ్యుమెంట్ { $flag }: ఒక ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value = { $command }: లోపం: ఆర్గ్యుమెంట్ { $flag }: పూర్ణాంకం కాదు

journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value = { $command }: లోపం: రోజు ఎనిమిది అంకెలు అయి ఉండాలి ({ $argument }), వచ్చింది { $value }

journal.cli.host.process.admission = journal ప్రాసెస్ అంగీకారం విఫలమైంది: { $error }

journal.cli.host.read.error.error.solstone.observe.utils.error.reading = { $literal_error_solstone_observe_utils }: { $path } చదవలేకపోయింది: { $error }

journal.cli.host.render.oauth.store.error.no.active.pairing.code = { $command_solstone_journal_mcp } { $command } { $operation }: యాక్టివ్ పెయిరింగ్ కోడ్ లేదు

journal.cli.host.render.oauth.store.error.no.such.oauth.client = { $command_solstone_journal_mcp } { $command } { $operation }: అలాంటి { $literal_oauth } క్లయింట్ లేదు

journal.cli.host.render.supervisor.host.outcome.supervisor.failed.to.boot = సూపర్‌వైజర్ స్టార్ట్ కాలేదు: { $reason }

journal.cli.host.render.supervisor.host.outcome.supervisor.lifecycle.shutdown.failed.cause.readiness.self.heartbeat.identity = లైఫ్‌సైకిల్‌లో సూపర్‌వైజర్‌ను ఆపడం విఫలమైంది: cause={ $cause }, readiness={ $readiness }, self_heartbeat={ $self_heartbeat }, identity={ $identity }

journal.cli.host.render.token.store.error.token = { $command_solstone_journal_mcp_token } { $operation }: { $error }

journal.cli.host.render.token.store.error.token.a.bearer.token.already.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: లేబుల్ { $label } కు bearer టోకెన్ ఇప్పటికే ఉంది

journal.cli.host.render.token.store.error.token.invalid.label = { $command_solstone_journal_mcp_token } { $operation }: లేబుల్ తప్పు: { $error }

journal.cli.host.render.token.store.error.token.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: లేబుల్ { $label } కు bearer టోకెన్ లేదు

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.oauth.store = { $command_solstone_journal_mcp }: oauth డేటా నిల్వ క్వెరీ సాధ్యం కాలేదు: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.token.store = { $command_solstone_journal_mcp }: టోకెన్ డేటా నిల్వ క్వెరీ సాధ్యం కాలేదు: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.multiple.oauth.grants.matched.client.id.specify = { $literal_client_id } { $client_id }కు ఒకటి కంటే ఎక్కువ { $literal_oauth } అనుమతులు సరిపోలాయి. { $literal_created } { $timestamp_arg } ఇవ్వండి ({ $command_solstone_journal_mcp })

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp }: లేబుల్ { $label } కు bearer టోకెన్ లేదు

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.oauth.grant.found.matching.client.id = { $command_solstone_journal_mcp }: { $literal_client_id } { $client_id } కు సరిపోయే { $literal_oauth } అనుమతి లేదు

journal.cli.host.schedule.help = usage: { $syntax }{ $line_break }{ $line_break }షెడ్యూల్ అయిన పనులు చూపండి{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }డీబగ్ లాగ్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.schedule.usage = usage: { $syntax }{ $line_break }

journal.cli.host.sense.help = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }{ $line_break }ఒకే observe ఫైల్ ప్రాసెసర్{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_13 }కొత్త ఫైల్‌ల కోసం వేచి ఉండకుండా, ఇచ్చిన తేదీకి చెందిన ఫైల్‌లను ప్రాసెస్ చేయండి ({ $argument } ఆకృతి){ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_2 }{ $flag } వాడేటప్పుడు ఒకేసారి నడిచే screen-describe పనుల గరిష్టం (డిఫాల్ట్: 1).{ $line_break }{ $spaces_2 }{ $flag_14 } { $choices }{ $line_break }{ $spaces_24 }ఉన్న స్క్రీన్ లేదా ఆడియో అవుట్‌పుట్‌లను తొలగించి మళ్ళీ ప్రాసెస్ చేయండి ({ $flag } కావాలి){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_5 }ఒక సెగ్మెంట్‌కు వడపోయండి ({ $argument_19 } ఆకృతి, { $flag } కావాలి){ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_7 }ఒక ప్రవాహానికి వడపోయండి ({ $flag } కావాలి){ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_13 }మార్పులు చేయకుండా, ఏమి ప్రాసెస్ అవుతుందో చూపండి ({ $flag_14 }తో ఏమి తొలగుతుందో){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_9 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_11 }డీబగ్ లాగ్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.sense.sense.batch.failed = sense బ్యాచ్ విఫలమైంది: { $error }

journal.cli.host.sense.sense.parent.loss.admission.failed = sense పర్యవేక్షణలో ప్రారంభమయ్యేందుకు అనుమతిని నిర్ధారించలేకపోయింది: { $error }

journal.cli.host.sense.service.sense.service.failed = sense సర్వీస్ విఫలమైంది: { $class }

journal.cli.host.sense.usage = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }

journal.cli.host.service.argument.port = లోపం: ఊహించని ఆర్గ్యుమెంట్ '{ $text }'; పోర్ట్‌ను { $flag } { $port } గా ఇవ్వండి

journal.cli.host.service.argument.range = లోపం: ఊహించని ఆర్గ్యుమెంట్ '{ $text }'; 1 నుండి 65535 మధ్య పోర్ట్‌ను { $flag } { $argument } గా ఇవ్వండి

journal.cli.host.service.argument.unexpected = లోపం: ఊహించని ఆర్గ్యుమెంట్ '{ $text }'; పోర్ట్‌ను { $flag } { $argument } గా ఇవ్వండి

journal.cli.host.service.conflicting.absent.systemd.state = సర్వీస్ లేదని { $systemd } చెబుతోంది, కానీ మిగతా వివరాలు దానికి సరిపోలడం లేదు

journal.cli.host.service.could.not.clear.the.service.s.ready.state = సర్వీస్ సిద్ధ స్థితిని క్లియర్ చేయలేకపోయింది: { $error }

journal.cli.host.service.could.not.find.the.solstone.installation.from = { $path } నుండి { $solstone } ఇన్‌స్టాల్ కనుగొనలేకపోయింది

journal.cli.host.service.could.not.resolve.journal = జర్నల్ పాత్‌ను గుర్తించలేకపోయాం

journal.cli.host.service.could.not.resolve.the.solstone.executable = { $solstone } ఎగ్జిక్యూటబుల్ పాత్‌ను గుర్తించలేకపోయాం: { $error }

journal.cli.host.service.could.not.verify.the.saved.installation = సేవ్ అయిన ఇన్‌స్టాల్‌ను ధృవీకరించలేకపోయింది: { $error }

journal.cli.host.service.could.not.verify.the.solstone.installation = { $solstone } ఇన్‌స్టాల్‌ను ధృవీకరించలేకపోయింది: { $error }

journal.cli.host.service.could.not.verify.the.solstone.setup.storage = { $solstone } సెటప్ నిల్వను ధృవీకరించలేకపోయింది: { $error }

journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal = ఈ సర్వీస్ ఈ జర్నల్‌ను వాడుతోందో నిర్ధారించలేకపోయింది. సేవ్ అయిన స్థానం నవీకరించడానికి '{ $setup }' నడపండి.

journal.cli.host.service.create.service.directory = సర్వీస్ డైరెక్టరీ తయారు చేయడం: { $source }

journal.cli.host.service.create.service.health.directory = సర్వీస్ స్థితి డైరెక్టరీ తయారు చేయడం: { $source }

journal.cli.host.service.duplicate.systemd.property = { $systemd } ప్రాపర్టీ నకలు: { $key }

journal.cli.host.service.entry.is.not.a.regular.file = ఎంట్రీ సాధారణ ఫైల్ కాదు

journal.cli.host.service.error.details = లోపం: { $detail }

journal.cli.host.service.executable.parent = సర్వీస్ ఎగ్జిక్యూటబుల్‌కు పేరెంట్ డైరెక్టరీ లేదు

journal.cli.host.service.file.absent = { $operation ->
    [change-journal-folder] ఈ చర్యకు అనుమతి లేదు (జర్నల్ ఫోల్డర్ మార్చడం) ({ $path }): సర్వీస్ ఫైల్ లేదు
    [install] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను ఇన్‌స్టాల్ చేయడం) ({ $path }): సర్వీస్ ఫైల్ లేదు
    [operate] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను నడపడం) ({ $path }): సర్వీస్ ఫైల్ లేదు
    [restart] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను రీస్టార్ట్ చేయడం) ({ $path }): సర్వీస్ ఫైల్ లేదు
    [route-repair] ఈ చర్యకు అనుమతి లేదు (సర్వీస్ ప్రారంభ కాన్ఫిగరేషన్‌ను బాగుచేయడం) ({ $path }): సర్వీస్ ఫైల్ లేదు
    [status] ఈ చర్యకు అనుమతి లేదు (సర్వీస్ స్థితిని చూడడం) ({ $path }): సర్వీస్ ఫైల్ లేదు
    [stop] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను ఆపడం) ({ $path }): సర్వీస్ ఫైల్ లేదు
    *[uninstall] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం) ({ $path }): సర్వీస్ ఫైల్ లేదు
}

journal.cli.host.service.file.foreign = { $operation ->
    [change-journal-folder] ఈ చర్యకు అనుమతి లేదు (జర్నల్ ఫోల్డర్ మార్చడం) ({ $path }): ఇది జర్నల్ సృష్టించిన సర్వీస్ ఫైల్‌గా గుర్తించబడలేదు
    [install] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను ఇన్‌స్టాల్ చేయడం) ({ $path }): ఇది జర్నల్ సృష్టించిన సర్వీస్ ఫైల్‌గా గుర్తించబడలేదు
    [operate] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను నడపడం) ({ $path }): ఇది జర్నల్ సృష్టించిన సర్వీస్ ఫైల్‌గా గుర్తించబడలేదు
    [restart] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను రీస్టార్ట్ చేయడం) ({ $path }): ఇది జర్నల్ సృష్టించిన సర్వీస్ ఫైల్‌గా గుర్తించబడలేదు
    [route-repair] ఈ చర్యకు అనుమతి లేదు (సర్వీస్ ప్రారంభ కాన్ఫిగరేషన్‌ను బాగుచేయడం) ({ $path }): ఇది జర్నల్ సృష్టించిన సర్వీస్ ఫైల్‌గా గుర్తించబడలేదు
    [status] ఈ చర్యకు అనుమతి లేదు (సర్వీస్ స్థితిని చూడడం) ({ $path }): ఇది జర్నల్ సృష్టించిన సర్వీస్ ఫైల్‌గా గుర్తించబడలేదు
    [stop] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను ఆపడం) ({ $path }): ఇది జర్నల్ సృష్టించిన సర్వీస్ ఫైల్‌గా గుర్తించబడలేదు
    *[uninstall] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం) ({ $path }): ఇది జర్నల్ సృష్టించిన సర్వీస్ ఫైల్‌గా గుర్తించబడలేదు
}

journal.cli.host.service.file.managed = { $operation ->
    [change-journal-folder] ఈ చర్యకు అనుమతి లేదు (జర్నల్ ఫోల్డర్ మార్చడం) ({ $path }): ఇది నిర్వహిత సర్వీస్ ఫైల్
    [install] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను ఇన్‌స్టాల్ చేయడం) ({ $path }): ఇది నిర్వహిత సర్వీస్ ఫైల్
    [operate] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను నడపడం) ({ $path }): ఇది నిర్వహిత సర్వీస్ ఫైల్
    [restart] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను రీస్టార్ట్ చేయడం) ({ $path }): ఇది నిర్వహిత సర్వీస్ ఫైల్
    [route-repair] ఈ చర్యకు అనుమతి లేదు (సర్వీస్ ప్రారంభ కాన్ఫిగరేషన్‌ను బాగుచేయడం) ({ $path }): ఇది నిర్వహిత సర్వీస్ ఫైల్
    [status] ఈ చర్యకు అనుమతి లేదు (సర్వీస్ స్థితిని చూడడం) ({ $path }): ఇది నిర్వహిత సర్వీస్ ఫైల్
    [stop] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను ఆపడం) ({ $path }): ఇది నిర్వహిత సర్వీస్ ఫైల్
    *[uninstall] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం) ({ $path }): ఇది నిర్వహిత సర్వీస్ ఫైల్
}

journal.cli.host.service.file.unknown = { $operation ->
    [change-journal-folder] ఈ చర్యకు అనుమతి లేదు (జర్నల్ ఫోల్డర్ మార్చడం) ({ $path }): సర్వీస్ ఫైల్‌ను ధృవీకరించలేకపోయాం: { $cause }
    [install] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను ఇన్‌స్టాల్ చేయడం) ({ $path }): సర్వీస్ ఫైల్‌ను ధృవీకరించలేకపోయాం: { $cause }
    [operate] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను నడపడం) ({ $path }): సర్వీస్ ఫైల్‌ను ధృవీకరించలేకపోయాం: { $cause }
    [restart] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను రీస్టార్ట్ చేయడం) ({ $path }): సర్వీస్ ఫైల్‌ను ధృవీకరించలేకపోయాం: { $cause }
    [route-repair] ఈ చర్యకు అనుమతి లేదు (సర్వీస్ ప్రారంభ కాన్ఫిగరేషన్‌ను బాగుచేయడం) ({ $path }): సర్వీస్ ఫైల్‌ను ధృవీకరించలేకపోయాం: { $cause }
    [status] ఈ చర్యకు అనుమతి లేదు (సర్వీస్ స్థితిని చూడడం) ({ $path }): సర్వీస్ ఫైల్‌ను ధృవీకరించలేకపోయాం: { $cause }
    [stop] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను ఆపడం) ({ $path }): సర్వీస్ ఫైల్‌ను ధృవీకరించలేకపోయాం: { $cause }
    *[uninstall] ఈ చర్యకు అనుమతి లేదు (సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం) ({ $path }): సర్వీస్ ఫైల్‌ను ధృవీకరించలేకపోయాం: { $cause }
}

journal.cli.host.service.incomplete.systemd.property.set = { $systemd } ప్రాపర్టీల సమితి అసంపూర్ణం

journal.cli.host.service.inspect.launchd.directory = { $launchd } డైరెక్టరీ పరిశీలించలేకపోయాం: { $error }

journal.cli.host.service.inspect.service.directory = సర్వీస్ డైరెక్టరీ పరిశీలించలేకపోయాం: { $error }

journal.cli.host.service.inspect.service.health.directory = సర్వీస్ స్థితి డైరెక్టరీ పరిశీలించలేకపోయాం: { $error }

journal.cli.host.service.inspect.service.journal.root = సర్వీస్ జర్నల్ రూట్ పరిశీలించలేకపోయాం: { $error }

journal.cli.host.service.inspect.stale.launchd.unit = పాతబడిన { $launchd } యూనిట్ పరిశీలించలేకపోయాం: { $error }

journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder = కొత్త జర్నల్ ఫోల్డర్ కోసం వేచి ఉండగా ఇన్‌స్టాల్ మారింది

journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is = { $launchd } అన్‌లోడ్ అభ్యర్థనను అంగీకరించింది, కానీ సర్వీస్ ఇంకా ఉంది

journal.cli.host.service.launchd.directory.is.not.a.real.directory = { $launchd } డైరెక్టరీ నిజమైన డైరెక్టరీ కాదు

journal.cli.host.service.launchd.observation.was.not.utf = { $launchd } అవుట్‌పుట్ సరైన UTF-8లో లేదు

journal.cli.host.service.launchd.omitted.or.malformed.arguments = { $launchd } ఆర్గ్యుమెంట్‌లు ఇవ్వలేదు లేదా వాటి ఫార్మాట్ తప్పుగా ఉంది

journal.cli.host.service.launchd.omitted.the.runtime.state = { $launchd } రన్‌టైమ్ స్థితిని ఇవ్వలేదు

journal.cli.host.service.malformed.systemd.property = { $systemd } ప్రాపర్టీ ఫార్మాట్ తప్పుగా ఉంది

journal.cli.host.service.manager.disable.service = సర్వీస్‌ను డిసేబుల్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.disable.stale.service = పాతబడిన సర్వీస్‌ను డిసేబుల్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.enable.service = సర్వీస్‌ను ఎనేబుల్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.load.installed.service = ఇన్‌స్టాల్ అయిన సర్వీస్‌ను లోడ్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.load.service = సర్వీస్‌ను లోడ్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.load.service.after.changing.journal.folder = జర్నల్ ఫోల్డర్ మార్చిన తర్వాత సర్వీస్‌ను లోడ్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.reload.service.after.changing.journal.folder = జర్నల్ ఫోల్డర్ మార్చిన తర్వాత సర్వీస్‌ను మళ్ళీ లోడ్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.reload.systemd = systemd ను మళ్ళీ లోడ్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.reload.systemd.for.route.repair = సర్వీస్ ప్రారంభ కాన్ఫిగరేషన్‌ను బాగుచేయడానికి systemd ను మళ్ళీ లోడ్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.request.launchd.unload = launchd అన్‌లోడ్ అభ్యర్థన సాధ్యం కాలేదు: { $result }

journal.cli.host.service.manager.restart.service = సర్వీస్‌ను రీస్టార్ట్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.restart.service.for.route.repair = సర్వీస్ ప్రారంభ కాన్ఫిగరేషన్‌ను బాగుచేయడానికి సర్వీస్‌ను రీస్టార్ట్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.start.after.changing.journal.folder = జర్నల్ ఫోల్డర్ మార్చిన తర్వాత స్టార్ట్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.start.service = సర్వీస్‌ను స్టార్ట్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.stop.service = సర్వీస్‌ను ఆపలేకపోయింది: { $result }

journal.cli.host.service.manager.stop.service.before.changing.journal.folder = జర్నల్ ఫోల్డర్ మార్చే ముందు సర్వీస్‌ను ఆపలేకపోయింది: { $result }

journal.cli.host.service.manager.stop.service.before.restart = రీస్టార్ట్‌కు ముందు సర్వీస్‌ను ఆపలేకపోయింది: { $result }

journal.cli.host.service.manager.stop.stale.service = పాతబడిన సర్వీస్‌ను ఆపలేకపోయింది: { $result }

journal.cli.host.service.manager.unload.stale.launchd.service = పాతబడిన launchd సర్వీస్‌ను అన్‌లోడ్ చేయలేకపోయింది: { $result }

journal.cli.host.service.manager.unload.stale.service = పాతబడిన సర్వీస్‌ను అన్‌లోడ్ చేయలేకపోయింది: { $result }

journal.cli.host.service.metadata = మెటాడేటా: { $error }

journal.cli.host.service.open.your.journal = మీ జర్నల్ తెరవండి: { $url }

journal.cli.host.service.open.your.journal.solstone.journal.open = మీ జర్నల్ తెరవండి: { $open }

journal.cli.host.service.parse.stale.launchd.unit = పాతబడిన { $launchd } యూనిట్ పార్స్: { $error }

journal.cli.host.service.port.invalid = లోపం: పోర్ట్ తప్పు '{ $value }'

journal.cli.host.service.preserved.service.unit = కాపాడిన సర్వీస్ యూనిట్ { $path }

journal.cli.host.service.read = చదవడం: { $error }

journal.cli.host.service.ready.timeout = సర్వీస్ 120 సెకన్లలో సిద్ధంగా కాలేదు

journal.cli.host.service.recheck.stale.launchd.unit = పాతబడిన { $launchd } యూనిట్‌ను మళ్లీ తనిఖీ చేయలేకపోయాం: { $error }

journal.cli.host.service.registration.a.different.unit.answers.to.this.name = { $operation ->
    [change-journal-folder] జర్నల్ ఫోల్డర్ మార్చడం సాధ్యం కాలేదు: ఈ పేరుతో వేరే యూనిట్ నమోదై ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [clean-stale-launchd-service] launchdలో పాత సర్వీస్ నమోదును తొలగించడం సాధ్యం కాలేదు: ఈ పేరుతో వేరే యూనిట్ నమోదై ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [install] సర్వీస్ ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: ఈ పేరుతో వేరే యూనిట్ నమోదై ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [operate] సర్వీస్ నిర్వహించడం సాధ్యం కాలేదు: ఈ పేరుతో వేరే యూనిట్ నమోదై ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [start-after-changing-journal-folder] జర్నల్ ఫోల్డర్ మార్చిన తర్వాత సర్వీస్ ప్రారంభించడం సాధ్యం కాలేదు: ఈ పేరుతో వేరే యూనిట్ నమోదై ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [status] సర్వీస్ స్థితిని చూడడం సాధ్యం కాలేదు: ఈ పేరుతో వేరే యూనిట్ నమోదై ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [stop] సర్వీస్‌ను ఆపడం సాధ్యం కాలేదు: ఈ పేరుతో వేరే యూనిట్ నమోదై ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [uninstall] సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: ఈ పేరుతో వేరే యూనిట్ నమోదై ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [up] up కమాండ్‌ను అమలు చేయడం సాధ్యం కాలేదు: ఈ పేరుతో వేరే యూనిట్ నమోదై ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [verify-service-stop] సర్వీస్ ఆగిందో లేదో నిర్ధారించడం సాధ్యం కాలేదు: ఈ పేరుతో వేరే యూనిట్ నమోదై ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
   *[verify-unload] launchd నుంచి సర్వీస్ నమోదును తొలగించారో లేదో నిర్ధారించడం సాధ్యం కాలేదు: ఈ పేరుతో వేరే యూనిట్ నమోదై ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
}

journal.cli.host.service.registration.the.launch.agent.is.not.the.one.journal.manages = { $operation ->
    [change-journal-folder] జర్నల్ ఫోల్డర్ మార్చడం సాధ్యం కాలేదు: ఈ లాంచ్ ఏజెంట్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [clean-stale-launchd-service] launchdలో పాత సర్వీస్ నమోదును తొలగించడం సాధ్యం కాలేదు: ఈ లాంచ్ ఏజెంట్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [install] సర్వీస్ ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: ఈ లాంచ్ ఏజెంట్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [operate] సర్వీస్ నిర్వహించడం సాధ్యం కాలేదు: ఈ లాంచ్ ఏజెంట్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [start-after-changing-journal-folder] జర్నల్ ఫోల్డర్ మార్చిన తర్వాత సర్వీస్ ప్రారంభించడం సాధ్యం కాలేదు: ఈ లాంచ్ ఏజెంట్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [status] సర్వీస్ స్థితిని చూడడం సాధ్యం కాలేదు: ఈ లాంచ్ ఏజెంట్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [stop] సర్వీస్‌ను ఆపడం సాధ్యం కాలేదు: ఈ లాంచ్ ఏజెంట్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [uninstall] సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: ఈ లాంచ్ ఏజెంట్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [up] up కమాండ్‌ను అమలు చేయడం సాధ్యం కాలేదు: ఈ లాంచ్ ఏజెంట్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [verify-service-stop] సర్వీస్ ఆగిందో లేదో నిర్ధారించడం సాధ్యం కాలేదు: ఈ లాంచ్ ఏజెంట్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
   *[verify-unload] launchd నుంచి సర్వీస్ నమోదును తొలగించారో లేదో నిర్ధారించడం సాధ్యం కాలేదు: ఈ లాంచ్ ఏజెంట్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
}

journal.cli.host.service.registration.the.launch.agent.s.program.is.not.a.journal = { $operation ->
    [change-journal-folder] జర్నల్ ఫోల్డర్ మార్చడం సాధ్యం కాలేదు: లాంచ్ ఏజెంట్‌లోని ప్రోగ్రామ్ జర్నల్ లాంచర్ కాదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [clean-stale-launchd-service] launchdలో పాత సర్వీస్ నమోదును తొలగించడం సాధ్యం కాలేదు: లాంచ్ ఏజెంట్‌లోని ప్రోగ్రామ్ జర్నల్ లాంచర్ కాదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [install] సర్వీస్ ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: లాంచ్ ఏజెంట్‌లోని ప్రోగ్రామ్ జర్నల్ లాంచర్ కాదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [operate] సర్వీస్ నిర్వహించడం సాధ్యం కాలేదు: లాంచ్ ఏజెంట్‌లోని ప్రోగ్రామ్ జర్నల్ లాంచర్ కాదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [start-after-changing-journal-folder] జర్నల్ ఫోల్డర్ మార్చిన తర్వాత సర్వీస్ ప్రారంభించడం సాధ్యం కాలేదు: లాంచ్ ఏజెంట్‌లోని ప్రోగ్రామ్ జర్నల్ లాంచర్ కాదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [status] సర్వీస్ స్థితిని చూడడం సాధ్యం కాలేదు: లాంచ్ ఏజెంట్‌లోని ప్రోగ్రామ్ జర్నల్ లాంచర్ కాదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [stop] సర్వీస్‌ను ఆపడం సాధ్యం కాలేదు: లాంచ్ ఏజెంట్‌లోని ప్రోగ్రామ్ జర్నల్ లాంచర్ కాదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [uninstall] సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: లాంచ్ ఏజెంట్‌లోని ప్రోగ్రామ్ జర్నల్ లాంచర్ కాదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [up] up కమాండ్‌ను అమలు చేయడం సాధ్యం కాలేదు: లాంచ్ ఏజెంట్‌లోని ప్రోగ్రామ్ జర్నల్ లాంచర్ కాదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [verify-service-stop] సర్వీస్ ఆగిందో లేదో నిర్ధారించడం సాధ్యం కాలేదు: లాంచ్ ఏజెంట్‌లోని ప్రోగ్రామ్ జర్నల్ లాంచర్ కాదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
   *[verify-unload] launchd నుంచి సర్వీస్ నమోదును తొలగించారో లేదో నిర్ధారించడం సాధ్యం కాలేదు: లాంచ్ ఏజెంట్‌లోని ప్రోగ్రామ్ జర్నల్ లాంచర్ కాదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
}

journal.cli.host.service.registration.the.unit.carries.a.drop.in.journal.did.not = { $operation ->
    [change-journal-folder] జర్నల్ ఫోల్డర్ మార్చడం సాధ్యం కాలేదు: జర్నల్ రాయని డ్రాప్-ఇన్ కాన్ఫిగరేషన్ ఫైల్ యూనిట్‌లో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [clean-stale-launchd-service] launchdలో పాత సర్వీస్ నమోదును తొలగించడం సాధ్యం కాలేదు: జర్నల్ రాయని డ్రాప్-ఇన్ కాన్ఫిగరేషన్ ఫైల్ యూనిట్‌లో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [install] సర్వీస్ ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: జర్నల్ రాయని డ్రాప్-ఇన్ కాన్ఫిగరేషన్ ఫైల్ యూనిట్‌లో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [operate] సర్వీస్ నిర్వహించడం సాధ్యం కాలేదు: జర్నల్ రాయని డ్రాప్-ఇన్ కాన్ఫిగరేషన్ ఫైల్ యూనిట్‌లో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [start-after-changing-journal-folder] జర్నల్ ఫోల్డర్ మార్చిన తర్వాత సర్వీస్ ప్రారంభించడం సాధ్యం కాలేదు: జర్నల్ రాయని డ్రాప్-ఇన్ కాన్ఫిగరేషన్ ఫైల్ యూనిట్‌లో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [status] సర్వీస్ స్థితిని చూడడం సాధ్యం కాలేదు: జర్నల్ రాయని డ్రాప్-ఇన్ కాన్ఫిగరేషన్ ఫైల్ యూనిట్‌లో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [stop] సర్వీస్‌ను ఆపడం సాధ్యం కాలేదు: జర్నల్ రాయని డ్రాప్-ఇన్ కాన్ఫిగరేషన్ ఫైల్ యూనిట్‌లో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [uninstall] సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: జర్నల్ రాయని డ్రాప్-ఇన్ కాన్ఫిగరేషన్ ఫైల్ యూనిట్‌లో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [up] up కమాండ్‌ను అమలు చేయడం సాధ్యం కాలేదు: జర్నల్ రాయని డ్రాప్-ఇన్ కాన్ఫిగరేషన్ ఫైల్ యూనిట్‌లో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [verify-service-stop] సర్వీస్ ఆగిందో లేదో నిర్ధారించడం సాధ్యం కాలేదు: జర్నల్ రాయని డ్రాప్-ఇన్ కాన్ఫిగరేషన్ ఫైల్ యూనిట్‌లో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
   *[verify-unload] launchd నుంచి సర్వీస్ నమోదును తొలగించారో లేదో నిర్ధారించడం సాధ్యం కాలేదు: జర్నల్ రాయని డ్రాప్-ఇన్ కాన్ఫిగరేషన్ ఫైల్ యూనిట్‌లో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
}

journal.cli.host.service.registration.the.unit.file.is.not.the.one.journal.manages = { $operation ->
    [change-journal-folder] జర్నల్ ఫోల్డర్ మార్చడం సాధ్యం కాలేదు: ఈ యూనిట్ ఫైల్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [clean-stale-launchd-service] launchdలో పాత సర్వీస్ నమోదును తొలగించడం సాధ్యం కాలేదు: ఈ యూనిట్ ఫైల్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [install] సర్వీస్ ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: ఈ యూనిట్ ఫైల్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [operate] సర్వీస్ నిర్వహించడం సాధ్యం కాలేదు: ఈ యూనిట్ ఫైల్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [start-after-changing-journal-folder] జర్నల్ ఫోల్డర్ మార్చిన తర్వాత సర్వీస్ ప్రారంభించడం సాధ్యం కాలేదు: ఈ యూనిట్ ఫైల్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [status] సర్వీస్ స్థితిని చూడడం సాధ్యం కాలేదు: ఈ యూనిట్ ఫైల్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [stop] సర్వీస్‌ను ఆపడం సాధ్యం కాలేదు: ఈ యూనిట్ ఫైల్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [uninstall] సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: ఈ యూనిట్ ఫైల్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [up] up కమాండ్‌ను అమలు చేయడం సాధ్యం కాలేదు: ఈ యూనిట్ ఫైల్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [verify-service-stop] సర్వీస్ ఆగిందో లేదో నిర్ధారించడం సాధ్యం కాలేదు: ఈ యూనిట్ ఫైల్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
   *[verify-unload] launchd నుంచి సర్వీస్ నమోదును తొలగించారో లేదో నిర్ధారించడం సాధ్యం కాలేదు: ఈ యూనిట్ ఫైల్‌ను జర్నల్ నిర్వహించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
}

journal.cli.host.service.registration.the.unit.is.in.an.unexpected.state = { $operation ->
    [change-journal-folder] జర్నల్ ఫోల్డర్ మార్చడం సాధ్యం కాలేదు: యూనిట్ ఊహించని స్థితిలో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [clean-stale-launchd-service] launchdలో పాత సర్వీస్ నమోదును తొలగించడం సాధ్యం కాలేదు: యూనిట్ ఊహించని స్థితిలో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [install] సర్వీస్ ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: యూనిట్ ఊహించని స్థితిలో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [operate] సర్వీస్ నిర్వహించడం సాధ్యం కాలేదు: యూనిట్ ఊహించని స్థితిలో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [start-after-changing-journal-folder] జర్నల్ ఫోల్డర్ మార్చిన తర్వాత సర్వీస్ ప్రారంభించడం సాధ్యం కాలేదు: యూనిట్ ఊహించని స్థితిలో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [status] సర్వీస్ స్థితిని చూడడం సాధ్యం కాలేదు: యూనిట్ ఊహించని స్థితిలో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [stop] సర్వీస్‌ను ఆపడం సాధ్యం కాలేదు: యూనిట్ ఊహించని స్థితిలో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [uninstall] సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: యూనిట్ ఊహించని స్థితిలో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [up] up కమాండ్‌ను అమలు చేయడం సాధ్యం కాలేదు: యూనిట్ ఊహించని స్థితిలో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [verify-service-stop] సర్వీస్ ఆగిందో లేదో నిర్ధారించడం సాధ్యం కాలేదు: యూనిట్ ఊహించని స్థితిలో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
   *[verify-unload] launchd నుంచి సర్వీస్ నమోదును తొలగించారో లేదో నిర్ధారించడం సాధ్యం కాలేదు: యూనిట్ ఊహించని స్థితిలో ఉంది. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
}

journal.cli.host.service.registration.the.unit.s.execstart.is.not.a.journal.launcher = { $operation ->
    [change-journal-folder] జర్నల్ ఫోల్డర్ మార్చడం సాధ్యం కాలేదు: యూనిట్‌లోని ExecStart జర్నల్ లాంచర్‌ను సూచించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [clean-stale-launchd-service] launchdలో పాత సర్వీస్ నమోదును తొలగించడం సాధ్యం కాలేదు: యూనిట్‌లోని ExecStart జర్నల్ లాంచర్‌ను సూచించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [install] సర్వీస్ ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: యూనిట్‌లోని ExecStart జర్నల్ లాంచర్‌ను సూచించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [operate] సర్వీస్ నిర్వహించడం సాధ్యం కాలేదు: యూనిట్‌లోని ExecStart జర్నల్ లాంచర్‌ను సూచించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [start-after-changing-journal-folder] జర్నల్ ఫోల్డర్ మార్చిన తర్వాత సర్వీస్ ప్రారంభించడం సాధ్యం కాలేదు: యూనిట్‌లోని ExecStart జర్నల్ లాంచర్‌ను సూచించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [status] సర్వీస్ స్థితిని చూడడం సాధ్యం కాలేదు: యూనిట్‌లోని ExecStart జర్నల్ లాంచర్‌ను సూచించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [stop] సర్వీస్‌ను ఆపడం సాధ్యం కాలేదు: యూనిట్‌లోని ExecStart జర్నల్ లాంచర్‌ను సూచించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [uninstall] సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం సాధ్యం కాలేదు: యూనిట్‌లోని ExecStart జర్నల్ లాంచర్‌ను సూచించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [up] up కమాండ్‌ను అమలు చేయడం సాధ్యం కాలేదు: యూనిట్‌లోని ExecStart జర్నల్ లాంచర్‌ను సూచించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
    [verify-service-stop] సర్వీస్ ఆగిందో లేదో నిర్ధారించడం సాధ్యం కాలేదు: యూనిట్‌లోని ExecStart జర్నల్ లాంచర్‌ను సూచించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
   *[verify-unload] launchd నుంచి సర్వీస్ నమోదును తొలగించారో లేదో నిర్ధారించడం సాధ్యం కాలేదు: యూనిట్‌లోని ExecStart జర్నల్ లాంచర్‌ను సూచించడం లేదు. జర్నల్ దాన్ని భర్తీ చేయదు. అది ఉద్దేశపూర్వకమైతే, ఆ పనిని మీరే పూర్తి చేయండి. Linuxలో `{ $restart_command }` అమలు చేసి, ఏ బిల్డ్ నడుస్తోందో `{ $inspect_command }` ద్వారా నిర్ధారించండి
}

journal.cli.host.service.registration.unknown = { $operation ->
    [change-journal-folder] జర్నల్ ఫోల్డర్ మార్చడం: సర్వీస్ నమోదును తనిఖీ చేయలేకపోయాం: { $cause }
    [clean-stale-launchd-service] launchdలో పాత సర్వీస్ నమోదును తొలగించడం: సర్వీస్ నమోదును తనిఖీ చేయలేకపోయాం: { $cause }
    [install] సర్వీస్ ఇన్‌స్టాల్ చేయడం: సర్వీస్ నమోదును తనిఖీ చేయలేకపోయాం: { $cause }
    [operate] సర్వీస్ నిర్వహించడం: సర్వీస్ నమోదును తనిఖీ చేయలేకపోయాం: { $cause }
    [start-after-changing-journal-folder] జర్నల్ ఫోల్డర్ మార్చిన తర్వాత సర్వీస్ ప్రారంభించడం: సర్వీస్ నమోదును తనిఖీ చేయలేకపోయాం: { $cause }
    [status] సర్వీస్ స్థితిని చూడడం: సర్వీస్ నమోదును తనిఖీ చేయలేకపోయాం: { $cause }
    [stop] సర్వీస్‌ను ఆపడం: సర్వీస్ నమోదును తనిఖీ చేయలేకపోయాం: { $cause }
    [uninstall] సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం: సర్వీస్ నమోదును తనిఖీ చేయలేకపోయాం: { $cause }
    [up] up కమాండ్‌ను అమలు చేయడం: సర్వీస్ నమోదును తనిఖీ చేయలేకపోయాం: { $cause }
    [verify-service-stop] సర్వీస్ ఆగిందో లేదో నిర్ధారించడం: సర్వీస్ నమోదును తనిఖీ చేయలేకపోయాం: { $cause }
   *[verify-unload] launchd నుంచి సర్వీస్ నమోదును తొలగించారో లేదో నిర్ధారించడం: సర్వీస్ నమోదును తనిఖీ చేయలేకపోయాం: { $cause }
}

journal.cli.host.service.remove.service.unit = సర్వీస్ యూనిట్‌ను తీసివేయడం: { $error }

journal.cli.host.service.remove.stale.launchd.unit = పాతబడిన { $launchd } యూనిట్‌ను తీసివేయడం: { $error }

journal.cli.host.service.removed = { $path } తీసివేయబడింది

journal.cli.host.service.removed.stale.launchd.plist = పాతబడిన { $launchd } plist { $path } తీసివేయబడింది

journal.cli.host.service.removed.stale.service.registration = పాతబడిన సర్వీస్ రిజిస్ట్రేషన్ తీసివేయబడింది

journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular = ప్రారంభ మార్గాన్ని బాగుచేస్తున్నప్పుడు: సర్వీస్ లాంచర్ అమలు చేయగల సాధారణ ఫైల్ కాదు

journal.cli.host.service.route.repair.service.launcher.is.unavailable = ప్రారంభ మార్గాన్ని బాగుచేస్తున్నప్పుడు: సర్వీస్ లాంచర్ అందుబాటులో లేదు: { $error }

journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail = ప్రారంభ మార్గాన్ని బాగుచేస్తున్నప్పుడు: సర్వీస్ యూనిట్‌లో ఎగ్జిక్యూటబుల్ తర్వాతి ఆర్గ్యుమెంట్‌లు చెల్లవు

journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart = ప్రారంభ మార్గాన్ని బాగుచేస్తున్నప్పుడు: సర్వీస్ యూనిట్‌లో { $exec_start } చెల్లదు

journal.cli.host.service.route.repair.service.unit.has.no.execstart = ప్రారంభ మార్గాన్ని బాగుచేస్తున్నప్పుడు: సర్వీస్ యూనిట్‌లో { $exec_start } లేదు

journal.cli.host.service.route.repair.service.unit.is.not.utf = ప్రారంభ మార్గాన్ని బాగుచేస్తున్నప్పుడు: సర్వీస్ యూనిట్ UTF-8 ఎన్‌కోడింగ్‌లో లేదు

journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install = ఇన్‌స్టాల్ చేయడానికి '{ $setup }' లేదా '{ $install }' నడపండి.

journal.cli.host.service.scan.launchd.directory = { $launchd } డైరెక్టరీ స్కాన్: { $error }

journal.cli.host.service.scan.launchd.entry = { $launchd } ఎంట్రీని స్కాన్ చేయడం: { $error }

journal.cli.host.service.service.became.active.during.the.journal.folder.change = జర్నల్ ఫోల్డర్ మారుస్తుండగా సర్వీస్ సక్రియమైంది

journal.cli.host.service.service.command.output.exceeded.kib = సర్వీస్ కమాండ్ అవుట్‌పుట్ 256 KiB దాటింది

journal.cli.host.service.service.command.output.failed = సర్వీస్ కమాండ్ అవుట్‌పుట్‌ను పొందలేకపోయాం: { $error }

journal.cli.host.service.service.command.spawn.failed = సర్వీస్ కమాండ్‌ను ప్రారంభించలేకపోయాం: { $error }

journal.cli.host.service.service.command.timed.out = సర్వీస్ కమాండ్ కోసం వేచి ఉండే గడువు ముగిసింది

journal.cli.host.service.service.command.wait.failed = సర్వీస్ కమాండ్ ముగిసేవరకు వేచి ఉండలేకపోయాం: { $error }

journal.cli.host.service.service.directory.contains.unsafe.component = సర్వీస్ డైరెక్టరీ పాత్‌లో సురక్షితం కాని భాగం ఉంది

journal.cli.host.service.service.directory.escaped.home = సర్వీస్ డైరెక్టరీ హోమ్ డైరెక్టరీకి బయట ఉంది

journal.cli.host.service.service.enabled = సర్వీస్ ఎనేబుల్ అయి ఉంది

journal.cli.host.service.service.health.path.is.not.a.real.directory = సర్వీస్ స్థితి పాత్ నిజమైన డైరెక్టరీ కాదు

journal.cli.host.service.service.home = సర్వీస్ హోమ్: { $error }

journal.cli.host.service.service.install.could.not.resolve.journal = సర్వీస్ ఇన్‌స్టాలేషన్: జర్నల్ ఎక్కడుందో గుర్తించలేకపోయాం

journal.cli.host.service.service.install.current.executable.has.no.directory = సర్వీస్ ఇన్‌స్టాలేషన్: ప్రస్తుత ఎగ్జిక్యూటబుల్ ఉన్న డైరెక్టరీ లేదు

journal.cli.host.service.service.install.invalid.installation.identity.arguments = సర్వీస్ ఇన్‌స్టాలేషన్: ఇన్‌స్టాలేషన్ గుర్తింపు ఆర్గ్యుమెంట్‌లు చెల్లవు: { $error }

journal.cli.host.service.service.install.requires.installation.identity.arguments = సర్వీస్ ఇన్‌స్టాల్‌కు ఇన్‌స్టాల్ గుర్తింపు ఆర్గ్యుమెంట్‌లు కావాలి

journal.cli.host.service.service.installed = సర్వీస్: ఇన్‌స్టాల్ అయి ఉంది

journal.cli.host.service.service.journal.root.is.not.a.real.directory = సర్వీస్‌కు సంబంధించిన జర్నల్ రూట్ సాధారణ డైరెక్టరీ కాదు

journal.cli.host.service.service.launcher.is.not.an.executable.regular.file = సర్వీస్ లాంచర్ అమలు చేయగల సాధారణ ఫైల్ కాదు

journal.cli.host.service.service.launcher.is.unavailable = సర్వీస్ లాంచర్ అందుబాటులో లేదు: { $error }

journal.cli.host.service.service.loaded.into.launchd = సర్వీస్ { $launchd } లో లోడ్ అయింది

journal.cli.host.service.service.lock = సర్వీస్ లాక్: { $error }

journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac = సర్వీస్ నిర్వహణకు linux మరియు mac మీద మాత్రమే మద్దతు ఉంది

journal.cli.host.service.service.not.installed = సర్వీస్: ఇన్‌స్టాల్ కాలేదు

journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first = సర్వీస్ ఇన్‌స్టాల్ కాలేదు. ముందు '{ $install }' నడపండి.

journal.cli.host.service.service.path.is.not.utf = సర్వీస్ పాత్ UTF-8 ఎన్‌కోడింగ్‌లో లేదు

journal.cli.host.service.service.registration.has.no.matching.managed.file = సర్వీస్ రిజిస్ట్రేషన్‌కు సరిపోయే నిర్వహణ ఫైల్ లేదు

journal.cli.host.service.service.registration.has.no.valid.port = సర్వీస్ రిజిస్ట్రేషన్‌కు చెల్లే పోర్ట్ లేదు

journal.cli.host.service.service.restarted = సర్వీస్ రీస్టార్ట్ అయింది

journal.cli.host.service.service.runtime.state.was.unexpected = { $operation ->
    [change-journal-folder] జర్నల్ ఫోల్డర్ మార్చడం: సర్వీస్ నడుస్తున్నప్పుడు దాని స్థితి ఊహించినట్టు లేదు
    [clean-stale-launchd-service] launchdలో పాత సర్వీస్ నమోదును తొలగించడం: సర్వీస్ నడుస్తున్నప్పుడు దాని స్థితి ఊహించినట్టు లేదు
    [install] సర్వీస్ ఇన్‌స్టాల్ చేయడం: సర్వీస్ నడుస్తున్నప్పుడు దాని స్థితి ఊహించినట్టు లేదు
    [operate] సర్వీస్ నిర్వహించడం: సర్వీస్ నడుస్తున్నప్పుడు దాని స్థితి ఊహించినట్టు లేదు
    [start-after-changing-journal-folder] జర్నల్ ఫోల్డర్ మార్చిన తర్వాత సర్వీస్ ప్రారంభించడం: సర్వీస్ నడుస్తున్నప్పుడు దాని స్థితి ఊహించినట్టు లేదు
    [status] సర్వీస్ స్థితిని చూడడం: సర్వీస్ నడుస్తున్నప్పుడు దాని స్థితి ఊహించినట్టు లేదు
    [stop] సర్వీస్‌ను ఆపడం: సర్వీస్ నడుస్తున్నప్పుడు దాని స్థితి ఊహించినట్టు లేదు
    [uninstall] సర్వీస్‌ను అన్‌ఇన్‌స్టాల్ చేయడం: సర్వీస్ నడుస్తున్నప్పుడు దాని స్థితి ఊహించినట్టు లేదు
    [up] up కమాండ్‌ను అమలు చేయడం: సర్వీస్ నడుస్తున్నప్పుడు దాని స్థితి ఊహించినట్టు లేదు
    [verify-service-stop] సర్వీస్ ఆగిందో లేదో నిర్ధారించడం: సర్వీస్ నడుస్తున్నప్పుడు దాని స్థితి ఊహించినట్టు లేదు
   *[verify-unload] launchd నుంచి సర్వీస్ నమోదును తొలగించారో లేదో నిర్ధారించడం: సర్వీస్ నడుస్తున్నప్పుడు దాని స్థితి ఊహించినట్టు లేదు
}

journal.cli.host.service.service.started = సర్వీస్ స్టార్ట్ అయింది

journal.cli.host.service.service.stderr.reader.panicked = సర్వీస్ stderr రీడర్ పానిక్ అయింది

journal.cli.host.service.service.stderr.unavailable = సర్వీస్ stderr అందుబాటులో లేదు

journal.cli.host.service.service.stdout.reader.panicked = సర్వీస్ stdout రీడర్ పానిక్ అయింది

journal.cli.host.service.service.stdout.unavailable = సర్వీస్ stdout అందుబాటులో లేదు

journal.cli.host.service.service.stopped = సర్వీస్ ఆగింది

journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be = సర్వీస్ ఆగింది, కానీ అది సిద్ధంగా ఉందన్న సూచికను తొలగించలేకపోయాం: { $error }

journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written = ప్రచురణకు ముందు సర్వీస్ యూనిట్ మారింది; ఏమీ రాయబడలేదు

journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement = పని జరుగుతుండగా సర్వీస్ యూనిట్ మారింది. కొత్త ఫైల్ అలాగే ఉంది

journal.cli.host.service.service.unit.has.no.parent = సర్వీస్ యూనిట్‌కు పై డైరెక్టరీ లేదు

journal.cli.host.service.service.unit.has.no.trusted.home.ancestor = సర్వీస్ యూనిట్ పాత్‌లో నమ్మదగిన హోమ్ డైరెక్టరీ లేదు

journal.cli.host.service.service.unit.publication.failed = సర్వీస్ యూనిట్ ప్రచురణ విఫలమైంది: { $error }

journal.cli.host.service.service.unit.published.with.uncertain.durability = సర్వీస్ యూనిట్‌ను రాశాం. ఆ మార్పు శాశ్వతంగా నిల్వ అయిందో లేదో నిర్ధారించలేకపోయాం: { $other }

journal.cli.host.service.service.was.not.installed = సర్వీస్ ఇన్‌స్టాల్ కాలేదు

journal.cli.host.service.sign.in.invalid = లోపం: { $flag } కు { $literal } లేదా { $literal_3 } కావాలి

journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved = క్లీనప్ జరుగుతుండగా పాత { $launchd } plist మారింది. { $path } అలాగే ఉంది

journal.cli.host.service.stale.launchd.unit.has.a.foreign.label = పాత { $launchd } యూనిట్‌లో వేరే లేబుల్ ఉంది

journal.cli.host.service.stale.launchd.unit.has.conflicting.program.fields = పాత { $launchd } యూనిట్‌లోని ప్రోగ్రామ్ ఫీల్డ్‌లు ఒకదానితో ఒకటి సరిపోలడం లేదు

journal.cli.host.service.stale.launchd.unit.has.no.label = పాతబడిన { $launchd } యూనిట్‌కు లేబుల్ లేదు

journal.cli.host.service.stale.launchd.unit.has.no.launcher = పాతబడిన { $launchd } యూనిట్‌కు లాంచర్ లేదు

journal.cli.host.service.stale.launchd.unit.is.foreign.or.unrecognized = పాతబడిన { $launchd } యూనిట్ బయటిది లేదా గుర్తించనిది

journal.cli.host.service.stale.launchd.unit.is.not.a.dictionary = పాతబడిన { $launchd } యూనిట్ డిక్షనరీ కాదు

journal.cli.host.service.state.running = స్థితి: నడుస్తోంది ({ $manager })

journal.cli.host.service.state.stopped = స్థితి: ఆగింది

journal.cli.host.service.subcommand.unknown = తెలియని సబ్‌కమాండ్: { $value }; అందుబాటులో ఉన్నవి: { $literal }

journal.cli.host.service.systemd.observation.was.not.utf = { $systemd } స్థితి సమాచారం UTF-8 ఎన్‌కోడింగ్‌లో లేదు

journal.cli.host.service.the.previous.service.did.not.stop.before.replacement = మునుపటి సర్వీస్ భర్తీకి ముందు ఆగలేదు

journal.cli.host.service.the.solstone.executable.has.no.containing.directory = { $solstone } ఎగ్జిక్యూటబుల్ ఉన్న డైరెక్టరీ లేదు

journal.cli.host.service.unit.exceeds.mib = యూనిట్ 1 MiB దాటింది

journal.cli.host.service.unit.path.has.no.trusted.home.ancestor = యూనిట్ పాత్‌లో నమ్మదగిన హోమ్ డైరెక్టరీ లేదు

journal.cli.host.service.unrecognized.systemd.active.substate.pair = గుర్తించని { $systemd } యాక్టివ్/సబ్‌స్టేట్ జత

journal.cli.host.service.unsafe.service.directory = అసురక్షిత సర్వీస్ డైరెక్టరీ: { $path }

journal.cli.host.service.usage = Usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $spaces_2 }(డిఫాల్ట్: 5015; { $term } మాత్రమే){ $line_break }{ $spaces_7 }{ $syntax_7 }{ $spaces_2 }(రీస్టార్ట్; ఇన్‌స్టాల్ కాకపోతే { $flag } ఏమీ చేయదు){ $line_break }{ $spaces_7 }{ $syntax_9 }{ $spaces_29 }(స్టార్ట్ + స్థితి; సర్వీస్ ఇన్‌స్టాల్ అయి ఉండాలి){ $line_break }{ $spaces_7 }{ $syntax_11 }{ $spaces_27 }(ఆపడం){ $line_break }

journal.cli.host.service.windows.only = ఈ సర్వీస్ కమాండ్ Windows మీద మాత్రమే అందుబాటులో ఉంది

journal.cli.host.service.wrote = { $path } రాయబడింది

journal.cli.host.settings.bind = convey{ $line_break }{ $space_2 }వినే చిరునామా:{ $space_14 }{ $address }

journal.cli.host.settings.convey.error.argument.convey.command.invalid.choice.choose.from.status = { $command }: లోపం: ఆర్గ్యుమెంట్ { $literal }: ఎంపిక తప్పు: '{ $value }' ({ $literal_3 } నుండి ఎంచుకోండి)

journal.cli.host.settings.convey.help = usage: { $syntax }{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_4 }convey వినే చిరునామా, డాష్‌బోర్డ్ { $term } స్థితిని చూపండి{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.settings.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.settings.error.argument.section.invalid.choice.choose.from.convey = { $command }: లోపం: ఆర్గ్యుమెంట్ { $literal }: ఎంపిక తప్పు: '{ $value }' ({ $literal_3 } నుండి ఎంచుకోండి)

journal.cli.host.settings.error.unrecognized.arguments = { $command }: లోపం: గుర్తించని ఆర్గ్యుమెంట్‌లు: { $value }

journal.cli.host.settings.help = usage: { $syntax }{ $line_break }{ $line_break }లోకల్ జర్నల్ సెట్టింగ్‌లను నిర్వహించండి{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_7 }convey సెట్టింగ్‌లను నిర్వహించండి{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_2 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }డీబగ్ లాగ్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.settings.open = దీనితో తెరవండి:{ $space_6 }{ $command }

journal.cli.host.settings.port.read = లోపం: { $path }: { $detail }

journal.cli.host.settings.status.help = usage: { $syntax }{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }మెషిన్ చదవగల స్థితిని ముద్రించండి.{ $line_break }

journal.cli.host.settings.url = డాష్‌బోర్డ్ url:{ $space_5 }{ $url }

journal.cli.host.settings.usage = usage: { $syntax }{ $line_break }

journal.cli.host.setup.error = { $literal }: లోపం: { $detail }

journal.cli.host.setup.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $spaces_21 }{ $syntax_8 }{ $line_break }{ $spaces_21 }{ $syntax_9 } ({ $term } మాత్రమే){ $line_break }

journal.cli.host.spl.help = usage: { $syntax }{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }డీబగ్ లాగ్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.spl.service.spl.service.failed = spl సర్వీస్ విఫలమైంది: { $class }

journal.cli.host.spl.usage = usage: { $syntax }{ $line_break }

journal.cli.host.start.help = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $line_break }జర్నల్ సిస్టమ్ స్థితిని గమనించండి{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } పోర్ట్ (0 = అందుబాటులో ఉన్న పోర్ట్ ఆటో-సెలెక్ట్){ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }ప్రతిరోజూ అర్ధరాత్రి జరిగే ప్రాసెసింగ్‌ను డిసేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $term_17 } సర్వర్‌ను స్టార్ట్ చేయవద్దు (డీబగ్ కోసం{ $line_break }{ $spaces_21 }మీరే నడపండి){ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_11 }ప్రైవేట్ నెట్‌వర్క్ రిలేను స్టార్ట్ చేయవద్దు{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_8 }{ $term } వెబ్ యాప్‌ను స్టార్ట్ చేయవద్దు{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_6 }షెడ్యూల్ ఇంజిన్‌ను సిద్ధం చేయవద్దు, నడపవద్దు{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_4 }నేరుగా పేరెంట్‌గా ఉన్న ప్రాసెస్ నడుస్తూ ఉండాలి{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_2 }సాధారణ జర్నల్ రిజల్వ్ బదులు ఈ పాత్‌ను{ $line_break }{ $spaces_21 }జర్నల్ రూట్‌గా వాడండి.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }పెయిర్ అయిన పరికరాలు కనెక్ట్ అయ్యే పోర్ట్ (డిఫాల్ట్: 7657){ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_6 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_29 }{ $spaces_8 }డీబగ్ లాగ్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.start.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.admission.wait.active = ఇటీవలి జర్నల్ కార్యకలాపం కనబడిన తర్వాత మరో { $brand } స్టార్ట్ వేచి ఉంది.{ $break_line }ఆ వేచి ఉండటం యాక్టివ్‌గా ఉన్నంతసేపు ఈ స్టార్ట్ కొనసాగలేదు.{ $break_line }కాసేపు వేచి, తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.cli.host.supervisor.admission.wait.terminal = మరో రన్ ఇటీవల హృదయ స్పందన సంకేతం పంపింది.{ $break_line }ఆ సంకేతం ఇంకా ఉన్నందున solstone యాప్ స్టార్ట్ కాలేదు.{ $break_line }కాసేపు వేచి, తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.cli.host.supervisor.admission.wait.unverifiable = స్టార్టప్ స్థితి ధృవీకరించలేకపోయింది.{ $break_line }కాసేపు వేచి, తర్వాత మళ్ళీ ప్రయత్నించండి.

journal.cli.host.supervisor.already.running = మీ జర్నల్ ఇప్పటికే నడుస్తోంది.{ $break_line }{ $break_line }నడుస్తున్నది కదలకుండా ఈ స్టార్ట్ పక్కకు తప్పుకుంది. చేయాల్సింది ఏమీ లేదు.{ $break_line }

journal.cli.host.supervisor.binding.home = హోమ్ డైరెక్టరీ: { $error }

journal.cli.host.supervisor.binding.installation.root = ఇన్‌స్టాలేషన్ రూట్: { $error }

journal.cli.host.supervisor.binding.journal.token = జర్నల్ టోకెన్: { $error }

journal.cli.host.supervisor.binding.owner.storage = యూజర్ ఖాతా నిల్వ: { $error }

journal.cli.host.supervisor.binding.root.token = రూట్ డైరెక్టరీ టోకెన్: { $error }

journal.cli.host.supervisor.binding.saved.binding = సేవ్ అయిన బైండింగ్: { $error }

journal.cli.host.supervisor.binding.unreadable = సేవ్ చేసిన ఇన్‌స్టాలేషన్ బైండింగ్‌ను లోడ్ చేయలేకపోయాం

journal.cli.host.supervisor.help = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }{ $line_break }జర్నల్ సిస్టమ్ స్థితిని గమనించండి{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } పోర్ట్ (0 = అందుబాటులో ఉన్న పోర్ట్ ఆటో-సెలెక్ట్){ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }ప్రతిరోజూ అర్ధరాత్రి జరిగే ప్రాసెసింగ్‌ను డిసేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $term_17 } సర్వర్‌ను స్టార్ట్ చేయవద్దు (డీబగ్ కోసం{ $line_break }{ $spaces_21 }మీరే నడపండి){ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }ప్రైవేట్ నెట్‌వర్క్ రిలేను స్టార్ట్ చేయవద్దు{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_8 }{ $term } వెబ్ యాప్‌ను స్టార్ట్ చేయవద్దు{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_6 }షెడ్యూల్ ఇంజిన్‌ను సిద్ధం చేయవద్దు, నడపవద్దు{ $line_break }{ $spaces_2 }{ $option_24 }{ $spaces_2 }సాధారణ జర్నల్ రిజల్వ్ బదులు ఈ పాత్‌ను{ $line_break }{ $spaces_21 }జర్నల్ రూట్‌గా వాడండి.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }పెయిర్ అయిన పరికరాలు కనెక్ట్ అయ్యే పోర్ట్ (డిఫాల్ట్: 7657){ $line_break }{ $spaces_2 }{ $option_27 }{ $spaces_6 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_8 }డీబగ్ లాగ్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.supervisor.journal.program.folder = మళ్ళీ ఇన్‌స్టాల్ చేయడం లేదా అన్‌ఇన్‌స్టాల్ చేయడం ఈ ప్రోగ్రామ్ ఫోల్డర్‌ను తీసివేస్తుంది. జర్నల్ స్థానాన్ని దీని బయట ఎంచుకోండి. మీ జర్నల్ ఇప్పటికే అక్కడ ఉంటే, జర్నల్ యాప్ మూసివేయండి. సెటప్ పూర్తయి ఉంటే, `{ $stop }` నడపండి, తర్వాత `{ $uninstall }`, అది విజయవంతంగా పూర్తయ్యే వరకు వేచి ఉండండి. మళ్ళీ ఇన్‌స్టాల్ లేదా అన్‌ఇన్‌స్టాల్ చేయడానికి ముందు జర్నల్ ఫోల్డర్ మొత్తాన్ని ప్రోగ్రామ్ ఫోల్డర్ బయటకు తరలించండి. తర్వాత `{ $setup }` తో కొత్త స్థానాన్ని ఎంచుకోండి, { $path } స్థానంలో కొత్త స్థానం పెట్టండి.

journal.cli.host.supervisor.journal.token.mismatch = ఈ ఇన్‌స్టాల్‌ను ధృవీకరించలేకపోయింది.{ $line_break }`{ $setup }` నడిపి తనిఖీ చేయండి. సెటప్ విజయవంతంగా పూర్తయితే, మళ్ళీ ప్రయత్నించండి.{ $line_break }వివరాలు: సేవ్ అయిన ఇన్‌స్టాల్ బైండింగ్ వేరే జర్నల్‌కు చెందింది

journal.cli.host.supervisor.lifecycle.redirect = { $supervisor } సర్వర్‌ను స్టార్ట్ చేసే కమాండ్. ఇది పోర్ట్‌ను ఆర్గ్యుమెంట్‌గా తీసుకుంటుంది. సర్వీస్‌ను నిర్వహించడానికి { $service_verb } వాడండి. మీరు ఉద్దేశించినది { $requested } యేనా?

journal.cli.host.supervisor.recovery.closing = ఈ స్టార్ట్ కొనసాగలేకపోయింది.{ $line_break }{ $line_break }గత రన్ ఇంకా ఆగుతోంది. కాసేపు వేచి, తర్వాత మళ్ళీ ప్రయత్నించండి.{ $line_break }{ $line_break }మీ జ్ఞాపకాలు అలాగే ఉన్నాయి.{ $line_break }

journal.cli.host.supervisor.recovery.coordinator.retirement.unverified = వివరాలు: సహాయక ప్రాసెస్ ఆగిందని నిర్ధారించలేకపోయింది

journal.cli.host.supervisor.recovery.coordinator.stopped.before.ready = వివరాలు: సహాయక ప్రాసెస్ సిద్ధంగా కాకముందే ఆగింది

journal.cli.host.supervisor.recovery.identity.establishment = వివరాలు: సహాయక ప్రాసెస్‌ను గుర్తించలేకపోయింది

journal.cli.host.supervisor.recovery.initial.admission.handshake = వివరాలు: సహాయక ప్రాసెస్ సమయానికి స్పందించలేదు

journal.cli.host.supervisor.recovery.launch = వివరాలు: సహాయక ప్రాసెస్‌ను స్టార్ట్ చేయలేకపోయింది

journal.cli.host.supervisor.recovery.retry = ఈ స్టార్ట్ కొనసాగలేకపోయింది.{ $line_break }{ $line_break }కాసేపు వేచి, తర్వాత మళ్ళీ ప్రయత్నించండి.{ $line_break }{ $line_break }మీ జ్ఞాపకాలు అలాగే ఉన్నాయి.{ $line_break }

journal.cli.host.supervisor.supervisor.runtime.unavailable = సూపర్‌వైజర్ రన్‌టైమ్ అందుబాటులో లేదు: { $error }

journal.cli.host.supervisor.supervisor.service.capture.unavailable = సూపర్‌వైజర్ సర్వీస్ అవుట్‌పుట్‌ను రికార్డ్ చేయలేకపోయాం: { $error }

journal.cli.host.supervisor.usage = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.your.journal.can.t.start.because.another.account.on.this = ఈ కంప్యూటర్‌లో మరో ఖాతా తన జర్నల్ నడుపుతున్నందున మీ జర్నల్ స్టార్ట్ కాలేదు. ఒక కంప్యూటర్‌లో ఒక జర్నల్ మాత్రమే నడుస్తుంది, కాబట్టి ఆ ఖాతా తన జర్నల్ ఆపిన తర్వాత లేదా లాగ్ అవుట్ అయిన తర్వాత మీది స్టార్ట్ అవుతుంది.

journal.cli.host.supervisor.your.journal.can.t.start.because.port.on.this.computer = ఈ కంప్యూటర్‌లో పోర్ట్ { $port } ఇప్పటికే వాడుకలో ఉన్నందున మీ జర్నల్ స్టార్ట్ కాలేదు. సాధారణంగా మరో ఖాతా కింద నడుస్తున్న జర్నల్. ఈ కంప్యూటర్‌లో ఒక జర్నల్ మాత్రమే నడవగలదు.

journal.cli.host.thinking.chatgpt.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } సైన్ ఇన్, టోకెన్‌లు, మోడల్ కేటలాగ్‌ను నిర్వహించండి.{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_14 }బ్రౌజర్‌లో { $term_9 } ద్వారా { $term }కు సైన్ ఇన్ చేయండి{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_13 }సైన్ అవుట్ చేసి, యాక్టివ్ { $term } క్రెడెన్షియల్స్‌ను రివోక్ చేయండి{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_15 }ప్రస్తుత { $term } అథెంటికేషన్ స్థితి చూపండి{ $line_break }{ $spaces_4 }{ $subcommand_14 }{ $spaces_15 }అందుబాటులో ఉన్న { $term } మోడల్‌లను జాబితా చేయండి{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.thinking.chatgpt.models.help = usage: { $syntax }{ $line_break }{ $line_break }అందుబాటులో ఉన్న { $term } మోడల్‌లను జాబితా చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }జర్నల్ రూట్{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }ప్రోగ్రామ్‌లు చదవగల { $term_11 } అవుట్‌పుట్ ఇవ్వండి{ $line_break }

journal.cli.host.thinking.chatgpt.models.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.help = usage: { $syntax }{ $line_break }{ $line_break }బ్రౌజర్‌లో { $term_4 } ద్వారా { $term }కు సైన్ ఇన్ చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_8 }జర్నల్ రూట్{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }డిఫాల్ట్ బ్రౌజర్‌ను ఆటోమేటిక్‌గా తెరవవద్దు{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.help = usage: { $syntax }{ $line_break }{ $line_break }సైన్ అవుట్ చేసి, చెల్లుబాటులో ఉన్న { $term } క్రెడెన్షియల్స్‌ను రద్దు చేయండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }జర్నల్ రూట్{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_14 }నిల్వ ఉన్న క్రెడెన్షియల్ ఫైల్‌ను మరియు రిజిస్ట్రేషన్‌ను తీసివేయండి{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.status.help = usage: { $syntax }{ $line_break }{ $line_break }ప్రస్తుత { $term } అథెంటికేషన్ స్థితి చూపండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }జర్నల్ రూట్{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }ప్రోగ్రామ్‌లు చదవగల { $term_11 } అవుట్‌పుట్ ఇవ్వండి{ $line_break }

journal.cli.host.thinking.chatgpt.status.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.credential.chatgpt.auth.server.temporarily.unavailable = { $literal_1 } auth సర్వర్ తాత్కాలికంగా అందుబాటులో లేదు (429 లేదా 5xx)

journal.cli.host.thinking.credential.chatgpt.credential.store.busy = { $literal_1 } క్రెడెన్షియల్ నిల్వ ప్రస్తుతం వాడుకలో ఉంది

journal.cli.host.thinking.credential.chatgpt.request.was.by.auth = { $literal_1 } అభ్యర్థనను auth సర్వర్ నిరాకరించింది

journal.cli.host.thinking.credential.chatgpt.request.was.code = { $literal_1 } అభ్యర్థన నిరాకరించబడింది: { $code }

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload = { $literal_1 } సర్వర్ తప్పు ఫార్మాట్‌లో డేటాను పంపింది ({ $field } లేదు లేదా చెల్లదు)

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload.server.returned.malformed.payload = { $literal_1 } సర్వర్ తప్పు ఫార్మాట్‌లో డేటాను పంపింది

journal.cli.host.thinking.credential.chatgpt.token.grant.was.received = సర్వర్ నుంచి { $literal_1 } టోకెన్ మంజూరు వివరాలు వచ్చాయి, కానీ వాటిని డిస్క్‌లో సేవ్ చేయలేకపోయాం

journal.cli.host.thinking.credential.i.o.during.credential.operation = క్రెడెన్షియల్స్‌పై పని చేస్తున్నప్పుడు I/O లోపం: { $msg }

journal.cli.host.thinking.credential.network.communicating.with.chatgpt.auth = { $literal_1 } అథెంటికేషన్ సర్వర్‌లతో కమ్యూనికేట్ చేస్తున్నప్పుడు నెట్‌వర్క్ లోపం

journal.cli.host.thinking.credential.path.credential.storage.unreadable.or = { $path }: క్రెడెన్షియల్ నిల్వను చదవలేకపోయాం లేదా అది పాడైంది. '{ $literal_1 }' అమలు చేయండి

journal.cli.host.thinking.credential.this.chatgpt.account.isn.t = ఈ { $literal_1 } ఖాతాకు అర్హత లేదు

journal.cli.host.thinking.help = usage: { $syntax }{ $line_break }{ $line_break }జర్నల్ ఆలోచన లేన్‌ను ఎంచుకోండి లేదా { $term } అథెంటికేషన్‌ను నిర్వహించండి.{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_13 }ఆలోచన లేన్‌ను సెట్ చేయండి ({ $literal }, { $literal_10 }, లేదా { $literal_11 }){ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_14 }{ $term } సైన్ ఇన్ మరియు టోకెన్‌లను నిర్వహించండి{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.thinking.run.chatgpt.sign.in.account.mismatch.run.thinking.chatgpt = ఖాతా సరిపోలేదు: '{ $literal_1 }' నడపండి

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.failed.outcome = { $literal_1 } సైన్ ఇన్ విఫలమైంది: { $outcome }

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.required.run = { $literal_2 } సైన్ ఇన్ తప్పనిసరి: '{ $literal_1 }' నడపండి

journal.cli.host.thinking.run.chatgpt.sign.in.signed.in.chatgpt.successfully = { $literal_1 } లో సైన్ ఇన్ విజయవంతమైంది.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt = { $literal_1 } నుండి సైన్ అవుట్ అయింది.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt.complete.sign = { $literal_1 } నుండి సైన్ అవుట్ అయింది.{ $line_break }సైన్ అవుట్ పూర్తి చేయడానికి, మీ { $literal_1 } ఖాతా సెట్టింగ్‌లలో solstone ను డిస్‌కనెక్ట్ చేయండి.

journal.cli.host.thinking.run.chatgpt.status.plan.usage.declined = ప్లాన్ వినియోగం: నిరాకరించబడింది

journal.cli.host.thinking.run.chatgpt.status.status.not.signed.in = స్థితి: సైన్ ఇన్ కాలేదు

journal.cli.host.thinking.run.chatgpt.status.status.signed.in = స్థితి: సైన్ ఇన్ అయి ఉంది

journal.cli.host.thinking.set.lane.help = usage: { $syntax }{ $line_break }{ $line_break }{ $literal } వాడే ఆలోచన లేన్‌ను సెట్ చేయండి.{ $line_break }{ $line_break }స్థాన ఆర్గ్యుమెంట్‌లు:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_24 }ఎనేబుల్ చేయాల్సిన ఆలోచన లేన్.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_3 }{ $argument } ప్రొవైడర్: { $literal_12 }, { $literal_13 }, { $literal_14 }, { $literal_15 }, లేదా { $literal_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }క్లౌడ్ { $argument } మోడల్ పేరు{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_8 }జర్నల్ రూట్{ $line_break }

journal.cli.host.thinking.set.lane.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.usage = usage: { $syntax }{ $line_break }

journal.cli.host.top.failure = { $command_solstone_journal } top: { $error }

journal.cli.host.top.help = usage: { $syntax }{ $line_break }{ $line_break }సర్వీస్‌లు, పరిశీలన, పనులు, ఆలోచనకు సంబంధించిన కార్యకలాపాలను ఇంటరాక్టివ్‌గా చూపండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }వివరంగా అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }డీబగ్ అవుట్‌పుట్ ఎనేబుల్ చేయండి{ $line_break }

journal.cli.host.top.usage = usage: { $syntax }{ $line_break }

journal.cli.host.up.help = usage: { $syntax }{ $line_break }{ $line_break }ఇన్‌స్టాల్ అయిన జర్నల్ సర్వీస్ నడవకపోతే స్టార్ట్ చేసి, సిద్ధంగా అయ్యే వరకు వేచి ఉండండి.{ $line_break }{ $line_break }ఆప్షన్‌లు:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }ఈ సహాయ సందేశం చూపి నిష్క్రమించండి{ $line_break }

journal.cli.host.usage.commands = Usage:{ $line_break }{ $commands }

journal.cli.host.warm.development = డెవలప్‌మెంట్ ఎగ్జిక్యూటబుల్ పక్కన ఉండాల్సిన కాంపోనెంట్‌ను బిల్డ్ చేయకపోతే దాన్ని పరీక్షించలేం. warm దాని పేరును GAPగా చూపిస్తుంది. దానివల్ల warm విఫలం కాదు.

journal.cli.host.warm.inventory = హోస్ట్ టూల్‌లోని maturin { $bindings } ప్యాకేజీలు పేర్కొన్న { $count } స్థానిక బైనరీలను warm తనిఖీ చేస్తుంది.

journal.cli.host.warm.linux.dynamic = Linuxలో { $solstone_core_speakers_analyze }, { $solstone_core_vad_analyze } ప్యాకేజీలోని { $onnx }ను డైనమిక్‌గా లోడ్ చేస్తాయి. { $solstone_core_vulkan_probe } హోస్ట్‌లోని { $vulkan } లోడర్‌ను డైనమిక్‌గా లోడ్ చేస్తుంది. లోడర్‌లు దొరుకుతాయనీ, బైనరీలు స్టార్ట్ అవుతాయనీ warm నిర్ధారిస్తుంది. { $solstone_core_describe } స్టాటిక్‌గా లింక్ అయిందా, డైనమిక్‌గా లింక్ అయిందా అనేది ఈ తనిఖీ నిర్ధారించదు. వీల్ తనిఖీ డైనమిక్‌గా లింక్ చేసిన { $ffmpeg }ను మాత్రమే అనుమతించదు.

journal.cli.host.warm.linux.static = Linuxలో { $solstone_core }, { $solstone_core_journal }, { $solstone_retention }, { $solstone_core_sol }, { $solstone_core_depict } బైనరీలకు musl స్టాటిక్‌గా లింక్ అయింది. అవి స్టార్ట్ అయ్యి వాటి స్వంత కోడ్ వరకు చేరుతాయని warm నిర్ధారిస్తుంది. వాటి కోసం డైనమిక్ లోడర్‌ను తనిఖీ చేయాల్సిన అవసరం లేదు.

journal.cli.host.warm.mac = macOS మీద ప్రతి Mach-O { $library } ను లింక్ చేస్తుంది. ప్రాపర్టీ ఖాళీ కాదు, కానీ Linux కంటే వేరు: warm అక్కడ సంతకం, క్వారంటైన్, { $dyld } వైఫల్యాలను చూపిస్తుంది.

journal.cli.host.warm.platforms = ప్లాట్‌ఫామ్ పరిమితి ఉన్న warm వరుసలు: { $rows }. ఈ హోస్ట్‌కు అవి వర్తించకపోతే వర్తించదు అని నివేదిస్తాయి, అప్పుడు వాటి వల్ల warm విఫలం కాదు.

journal.cli.host.warm.repair.development = { $space_2 }బాగుచేయడం: కాన్ఫిగర్ చేసిన డెవలప్‌మెంట్ వాతావరణంలో ఈ క్రేట్‌ను బిల్డ్ చేయండి.

journal.cli.host.warm.repair.execution = { $space_2 }బాగుచేయడం: నివేదించిన హోస్ట్ అమలు వైఫల్యాన్ని బాగుచేసి, అవసరమైతే సంబంధిత హోస్ట్ టూల్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి.

journal.cli.host.warm.repair.missing = { $space_2 }బాగుచేయడం: ఈ ఎన్విరాన్‌మెంట్‌ను తయారు చేసిన ఇన్‌స్టాలర్ రకంతో సంబంధిత హోస్ట్ టూల్‌ను మళ్ళీ ఇన్‌స్టాల్ చేయండి లేదా అప్‌గ్రేడ్ చేయండి.

journal.cli.host.warm.repair.platform = { $space_2 }బాగుచేయడం: ఈ ప్లాట్‌ఫామ్‌లో బాగుచేయడం అవసరం లేదు.

journal.cli.host.warm.row.development = GAP { $binary }: డెవలప్‌మెంట్ ఎగ్జిక్యూటబుల్ పక్కన { $path } లేదు

journal.cli.host.warm.row.executable = లోడ్ చేయలేం { $binary }: ప్రస్తుత ఎగ్జిక్యూటబుల్‌ను గుర్తించలేకపోయాం: { $error }

journal.cli.host.warm.row.exit = అమలైంది { $binary }: ఎగ్జిట్ కోడ్ { $code } వచ్చింది

journal.cli.host.warm.row.library = లోడ్ కాలేదు { $binary }: షేర్డ్ లైబ్రరీ { $library } లోడ్ కాలేదు

journal.cli.host.warm.row.missing = లేదు { $binary }: నడుస్తున్న ఎగ్జిక్యూటబుల్ పక్కన { $path } లేదు

journal.cli.host.warm.row.no.code = లోడ్ కాలేదు { $binary }: ఎగ్జిట్ కోడ్ లేకుండా ఆగింది

journal.cli.host.warm.row.platform = వర్తించదు { $binary }: Linux కోసం మాత్రమే ఉన్న బైనరీ ఈ ప్లాట్‌ఫామ్‌కు వర్తించదు

journal.cli.host.warm.row.signal = లోడ్ కాలేదు { $binary }: సిగ్నల్ { $signal } తో ఆగింది

journal.cli.host.warm.row.spawn = లోడ్ చేయలేం { $binary }: { $path } ప్రారంభం కాలేదు: { $error }

journal.cli.host.warm.summary = { $quantity ->
    [one] సారాంశం: { $ran } నడిచింది, { $missing } లేదు, { $cannot_load } లోడ్ కాలేదు, { $gaps } గ్యాప్, { $not_applicable } వర్తించదు.
   *[other] సారాంశం: { $ran } నడిచింది, { $missing } లేదు, { $cannot_load } లోడ్ కాలేదు, { $gaps } గ్యాప్‌లు, { $not_applicable } వర్తించదు.
}

journal.cli.host.warm.unresolved = { $space_2 }లైబ్రరీ దొరకలేదు: { $library }

journal.cli.host.windows.service.adopted.installation.has.no.journal.path = అడాప్షన్ పూర్తయిన ఇన్‌స్టాలేషన్‌కు జర్నల్ పాత్ లేదు

journal.cli.host.windows.service.background.service.is.not.installed = బ్యాక్‌గ్రౌండ్ సర్వీస్ ఇన్‌స్టాల్ కాలేదు

journal.cli.host.windows.service.background.service.stopped = బ్యాక్‌గ్రౌండ్ సర్వీస్ ఆగింది

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.changed.run = మీ జర్నల్ బ్యాక్‌గ్రౌండ్ మద్దతును మార్చడం సాధ్యం కాలేదు.{ $break_line }`{ $command_solstone_journal_service_status }` నడిపి తనిఖీ చేయండి.{ $break_line }వివరాలు: { $reason }

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.checked.try = మీ జర్నల్ బ్యాక్‌గ్రౌండ్ మద్దతును తనిఖీ చేయడం సాధ్యం కాలేదు.{ $break_line }కాసేపటి తర్వాత మళ్ళీ ప్రయత్నించండి. ఇలాగే విఫలమవుతూ ఉంటే, కింది వివరాలను సపోర్ట్ అభ్యర్థనలో చేర్చండి.{ $break_line }వివరాలు: { $reason }

journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range = అన్‌ఇన్‌స్టాల్‌కు ముందు గడువు పరిధి దాటింది

journal.cli.host.windows.service.cannot.identify.one.running.service.task = నడుస్తున్న సర్వీస్ పని ఒక్కటే ఉందని నిర్ధారించలేకపోయాం

journal.cli.host.windows.service.cannot.resolve.task.artifact.directory = పనికి సంబంధించిన ఫైళ్ల డైరెక్టరీని గుర్తించలేకపోయాం

journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity = పూర్తిగా అన్‌ఇన్‌స్టాల్ చేయడానికి అడాప్షన్ పూర్తయిన ఇన్‌స్టాలేషన్ గుర్తింపు అవసరం

journal.cli.host.windows.service.could.not.clear.prior.update.intent = మునుపటి అప్‌డేట్ ఉద్దేశాన్ని క్లియర్ చేయలేకపోయింది: { $error }

journal.cli.host.windows.service.could.not.clear.windows.sign.in.resume = { $literal_windows }లో సైన్ ఇన్ చేసినప్పుడు సర్వీస్‌ను మళ్లీ నడిపే సెట్టింగ్‌ను తీసివేయలేకపోయాం: { $error }

journal.cli.host.windows.service.could.not.consume.update.intent = అప్‌డేట్ ఉద్దేశాన్ని వాడలేకపోయింది: { $error }

journal.cli.host.windows.service.could.not.inspect.current.executable = ప్రస్తుత ఎగ్జిక్యూటబుల్‌ను పరిశీలించలేకపోయాం: { $error }

journal.cli.host.windows.service.could.not.load.installation.binding = ఇన్‌స్టాల్ బైండింగ్‌ను లోడ్ చేయలేకపోయింది: { $error }

journal.cli.host.windows.service.could.not.locate.owner.base = యూజర్ ఖాతా బేస్ డైరెక్టరీని గుర్తించలేకపోయాం: { $error }

journal.cli.host.windows.service.could.not.prepare.windows.sign.in.resume = { $literal_windows }లో సైన్ ఇన్ చేసినప్పుడు సర్వీస్ మళ్లీ నడిచేలా సిద్ధం చేయలేకపోయాం: { $error }

journal.cli.host.windows.service.could.not.read.update.intent.record = అప్‌డేట్ ఉద్దేశ నమోదును చదవలేకపోయింది: { $error }

journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory = ఎగ్జిక్యూటబుల్ డైరెక్టరీ నుంచి గుర్తింపు రూట్‌ను నిర్ధారించలేకపోయాం

journal.cli.host.windows.service.could.not.resolve.root.token = రూట్ టోకెన్‌ను నిర్ధారించలేకపోయాం: { $error }

journal.cli.host.windows.service.could.not.resolve.uninstall.root = అన్‌ఇన్‌స్టాల్ చేయాల్సిన రూట్ డైరెక్టరీని గుర్తించలేకపోయాం

journal.cli.host.windows.service.could.not.retrieve.user.sid = యూజర్ { $literal_sid } విలువను తీసుకురాలేకపోయింది: { $error }

journal.cli.host.windows.service.could.not.write.update.intent.record = అప్‌డేట్ ఉద్దేశ నమోదును రాయలేకపోయింది: { $error }

journal.cli.host.windows.service.direct.worker.stop.request.direct.worker.observation = డైరెక్ట్ వర్కర్ ప్రాసెస్‌ను ఆపే అభ్యర్థన: { $termination }; గమనించిన స్థితి: { $observed }

journal.cli.host.windows.service.error.invalid.port = లోపం: పోర్ట్ తప్పు '{ $port }'

journal.cli.host.windows.service.installation.identity.census.is.unreadable = ఇన్‌స్టాలేషన్ గుర్తింపు జాబితాను చదవలేకపోయాం

journal.cli.host.windows.service.installation.provider.location.is.unavailable = ఇన్‌స్టాల్ ప్రొవైడర్ లొకేషన్ అందుబాటులో లేదు

journal.cli.host.windows.service.installed.command.contains.invalid.text = ఇన్‌స్టాల్ అయిన కమాండ్‌లో చెల్లని వచనం ఉంది

journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback = ఇన్‌స్టాల్ చేసిన పనిలో చదివిన చర్య, కాన్ఫిగర్ చేసిన చర్యతో సరిపోలలేదు

journal.cli.host.windows.service.is.registered.expected = { $registered } రిజిస్టర్ అయింది, ఉండాల్సింది { $expected }

journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal = ఇది జర్నల్ యొక్క వేరే ఇన్‌స్టాల్‌కు చెందుతుంది

journal.cli.host.windows.service.it.is.registered.to.another.account = ఇది మరో ఖాతాకు రిజిస్టర్ అయింది

journal.cli.host.windows.service.it.runs.the.journal.at.expected = ఇది జర్నల్‌ను { $registered } వద్ద నడుపుతుంది, ఉండాల్సింది { $journal }

journal.cli.host.windows.service.journal = జర్నల్: { $error }

journal.cli.host.windows.service.journal.path.contains.invalid.text = జర్నల్ పాత్‌లో తప్పు వచనం ఉంది

journal.cli.host.windows.service.native.process.birth.changed = స్థానిక ప్రాసెస్ సృష్టి టైమ్‌స్టాంప్ మారింది

journal.cli.host.windows.service.native.process.birth.is.missing = స్థానిక ప్రాసెస్ సృష్టి టైమ్‌స్టాంప్ లేదు

journal.cli.host.windows.service.native.process.pid.is.invalid = స్థానిక ప్రాసెస్ PID చెల్లదు

journal.cli.host.windows.service.native.windows.directory.is.unavailable = స్థానిక { $literal_windows } డైరెక్టరీ అందుబాటులో లేదు

journal.cli.host.windows.service.no.reason = windows కారణం ఇవ్వలేదు.

journal.cli.host.windows.service.scheduler.returned.no.task.run.instance = షెడ్యూలర్ పని రన్ ఇన్‌స్టాన్స్ ఇవ్వలేదు

journal.cli.host.windows.service.scheduler.rpc.may.have.changed.state.re.inspection.required = { $reason }; { $observation }; షెడ్యూలర్ RPC కాల్ స్థితిని మార్చి ఉండవచ్చు. మళ్లీ తనిఖీ చేయాలి

journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding = ఎంచుకున్న జర్నల్ సేవ్ అయిన ఇన్‌స్టాల్ బైండింగ్‌కు వేరు

journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified = సర్వీస్ అసాధారణంగా ముగిసింది. క్లీనప్ జరిగిందో లేదో ఇంకా నిర్ధారించలేదు

journal.cli.host.windows.service.service.forwarder.admission.is.invalid = సర్వీస్ ఫార్వర్డర్ అంగీకారం చెల్లదు

journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding = సర్వీస్ ఇన్‌స్టాలేషన్ గార్డ్, సేవ్ చేసిన బైండింగ్‌తో సరిపోలడం లేదు

journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity = సర్వీస్ సిద్ధంగా ఉందన్న సూచికలో స్థానిక ప్రాసెస్ ఖచ్చితమైన గుర్తింపు లేదు

journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission = సర్వీస్ సిద్ధంగా ఉందన్న సూచికలో ఇన్‌స్టాల్ చేసిన ఫార్వర్డర్‌కు అంగీకారం లేదు

journal.cli.host.windows.service.service.readiness.identity.changed = సర్వీస్ సిద్ధంగా ఉందని తెలిపిన ప్రాసెస్ గుర్తింపు మారింది

journal.cli.host.windows.service.service.run.exited.during.admission = సర్వీస్ రన్ అంగీకారం మధ్యలో నిష్క్రమించింది

journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder = సర్వీస్ షెడ్యూలర్ ఇన్‌స్టాన్స్ దాని అంగీకరించబడిన ఫార్వర్డర్‌తో సరిపోలడం లేదు

journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified = సర్వీస్‌ను ఆపే గడువు ముగిసింది. క్లీనప్ జరిగిందో లేదో ఇంకా నిర్ధారించలేదు

journal.cli.host.windows.service.service.task.changed.during.run.admission = సర్వీస్ పని రన్ అంగీకారం మధ్యలో మారింది

journal.cli.host.windows.service.service.task.changed.during.start = సర్వీస్ పని స్టార్ట్ మధ్యలో మారింది

journal.cli.host.windows.service.service.task.changed.during.stop = సర్వీస్ పని ఆపడం మధ్యలో మారింది

journal.cli.host.windows.service.service.task.changed.while.recording.its.state = స్థితిని నమోదు చేస్తుండగా సర్వీస్ పని మారింది

journal.cli.host.windows.service.service.task.deletion.was.not.observed = సర్వీస్ పని తొలగింపు కనబడలేదు

journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding = సర్వీస్ పని ప్రస్తుత ఇన్‌స్టాల్ బైండింగ్‌కు వేరు

journal.cli.host.windows.service.service.task.instance.changed.during.stop = సర్వీస్ పని ఇన్‌స్టాన్స్ ఆపడం మధ్యలో మారింది

journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles = స్థానిక హ్యాండిల్‌లను తెరిచి ఉంచినప్పుడు సర్వీస్ పని ఇన్‌స్టాన్స్ మారింది

journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be = సర్వీస్ పని లేదు. దాని ఫార్వర్డర్ క్లీనప్ జరిగిందో లేదో నిర్ధారించలేకపోయాం

journal.cli.host.windows.service.service.task.is.not.installed = సర్వీస్ పని ఇన్‌స్టాల్ కాలేదు

journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you = ఆగింది: మీరు తర్వాత సైన్ ఇన్ చేసినప్పుడు మీ జర్నల్ బ్యాక్‌గ్రౌండ్ మద్దతు మళ్ళీ స్టార్ట్ అవుతుంది.

journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you = ఆగింది: మీరు మళ్లీ స్టార్ట్ చేసే వరకు లేదా జర్నల్ యాప్ తెరిచే వరకు మీ జర్నల్ బ్యాక్‌గ్రౌండ్ మద్దతు ఆఫ్‌లో ఉంటుంది.

journal.cli.host.windows.service.supervisor.readiness.not.ready = సూపర్‌వైజర్ సిద్ధత: సిద్ధంగా లేదు

journal.cli.host.windows.service.supervisor.readiness.ready = సూపర్‌వైజర్ సిద్ధత: సిద్ధంగా ఉంది

journal.cli.host.windows.service.systemroot.is.unavailable = SystemRoot అందుబాటులో లేదు

journal.cli.host.windows.service.task = పని: { $task }

journal.cli.host.windows.service.task.control.deadline.elapsed.before.spawn = కంట్రోల్ ప్రాసెస్‌ను స్టార్ట్ చేయకముందే పనిని నియంత్రించే గడువు ముగిసింది

journal.cli.host.windows.service.task.control.exchange.failed = పని నియంత్రణ ఎక్స్ఛేంజ్ విఫలమైంది: { $error }

journal.cli.host.windows.service.task.control.exchange.failed.worker.channel.closed = పని నియంత్రణ ఎక్స్ఛేంజ్ విఫలమైంది: వర్కర్ ఛానెల్ మూసుకుంది

journal.cli.host.windows.service.task.control.exchange.timed.out = పని నియంత్రణ కోసం సమాచార మార్పిడి గడువు ముగిసింది

journal.cli.host.windows.service.task.control.input.exceeds.its.byte.limit = పని నియంత్రణ ఇన్‌పుట్ తన బైట్ పరిమితిని దాటింది

journal.cli.host.windows.service.task.control.output.exceeds.its.byte.limit = పని నియంత్రణ అవుట్‌పుట్ తన బైట్ పరిమితిని దాటింది

journal.cli.host.windows.service.task.control.spawn.failed = పనిని నియంత్రించే ప్రాసెస్‌ను స్టార్ట్ చేయలేకపోయాం: { $error }

journal.cli.host.windows.service.task.control.stdio.missing = పని నియంత్రణ stdio లేదు

journal.cli.host.windows.service.task.control.worker.exited = పనిని నియంత్రించే వర్కర్ ప్రాసెస్ ముగిసింది

journal.cli.host.windows.service.task.operation.returned.inconsistent.evidence = పని ఆపరేషన్ నుంచి వచ్చిన ఆధారాలు ఒకదానితో ఒకటి సరిపోలడం లేదు

journal.cli.host.windows.service.task.operation.returned.invalid.json = పని ఆపరేషన్ నుంచి చెల్లని { $literal_json } వచ్చింది

journal.cli.host.windows.service.task.request.is.not.a.json.object = పని అభ్యర్థన { $literal_json } ఆబ్జెక్ట్ కాదు

journal.cli.host.windows.service.task.xml.readback.missing = పని నుంచి చదివిన XML లేదు

journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable = ఇన్‌స్టాల్ అయిన solstone.exe ఫసాడ్ అందుబాటులో లేదు

journal.cli.host.windows.service.the.registered.task.has.no.readable.definition = రిజిస్టర్ అయిన పనికి చదవగల నిర్వచనం లేదు

journal.cli.host.windows.service.update.intent.record.is.invalid = అప్‌డేట్ ఉద్దేశ నమోదు తప్పు

journal.cli.host.windows.service.windows.run.key.was.not.opened = { $literal_windows } Run కీ తెరవబడలేదు

journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text = windows సర్వీస్ చర్యలో Unicode కాని వచనం ఉంది

journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding = windows సర్వీస్ చర్య పూర్తి సేవ్ అయిన బైండింగ్‌కు వేరు

journal.cli.host.windows.service.windows.service.binding.unavailable = windows సర్వీస్ బైండింగ్ అందుబాటులో లేదు

journal.cli.host.windows.service.windows.sign.in.resume.command.exceeds.the.run.key.limit = { $literal_windows }లో సైన్ ఇన్ చేసినప్పుడు సర్వీస్‌ను మళ్లీ నడిపే కమాండ్ Run కీ పరిమితిని దాటింది లేదా దాని పాత్ చెల్లదు

journal.cli.host.windows.service.windows.sign.in.resume.failed.windows.error = { $literal_windows }లో సైన్ ఇన్ చేసినప్పుడు సర్వీస్‌ను మళ్లీ నడపడానికి చేసిన { $action } విఫలమైంది ({ $literal_windows } లోపం { $code })

journal.cli.host.windows.service.windows.sign.in.resume.registry.readback.differed = { $literal_windows }లో సైన్ ఇన్ చేసినప్పుడు సర్వీస్‌ను మళ్లీ నడిపేందుకు రిజిస్ట్రీ నుంచి చదివిన విలువ సరిపోలలేదు

journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can = మీ జర్నల్ సిద్ధమని నివేదించలేదు, కాబట్టి స్టార్ట్ నిర్ధారించలేం. ఎందుకో చూడటానికి `{ $command_solstone_journal_service } logs` నడపండి

journal.cli.host.windows.service.your.journal.is.ready = మీ జర్నల్ సిద్ధంగా ఉంది

journal.cli.check.disk.error = { $path } వద్ద ఖాళీ చోటు ధృవీకరించలేకపోయింది: { $message }

journal.cli.check.disk.free = { $path } వద్ద { $gb } GB ఖాళీ (20 GB కావాలి)

journal.cli.check.disk.low = జర్నల్‌కు మరియు లోకల్ మోడల్‌లకు కనీసం 20 GB ఖాళీ కావాలి — { $path } వద్ద { $gb } GB ఉంది

journal.cli.check.disk.overflow = ఖాళీ చోటు ఓవర్‌ఫ్లో

journal.cli.check.feedback = ఈ నివేదికలో మీ కంప్యూటర్ వివరాలు తప్పుగా ఉన్నాయనుకుంటున్నారా? మీరు ప్యాచ్ పంపితే సంతోషిస్తాం: { $url }

journal.cli.check.gpu.absent = ఉపయోగించగల GPU కనబడలేదు — బండిల్ చేసిన లోకల్ మోడల్‌లకు హార్డ్‌వేర్ GPU కావాలి

journal.cli.check.gpu.absent.linux = ఉపయోగించగల GPU కనబడలేదు — బండిల్ చేసిన లోకల్ మోడల్‌లకు కనీసం 6 GB ఉన్న హార్డ్‌వేర్ GPU కావాలి

journal.cli.check.gpu.cuda.integrity = CUDA రన్‌టైమ్ సమగ్రత విఫలమైంది

journal.cli.check.gpu.low.linux = GPU { $gpu } వద్ద { $gb } GB ఉంది — బండిల్ చేసిన లోకల్ మోడల్‌లకు కనీసం 6 GB కావాలి

journal.cli.check.gpu.low.windows = GPU { $gpu } వద్ద { $gb } GB ఉంది; బండిల్ చేసిన లోకల్ మోడల్‌లకు కనీసం 6 GB కావాలి

journal.cli.check.gpu.nvidia = { $gb } GB ఉన్న NVIDIA GPU

journal.cli.check.gpu.nvidia.cpu = { $gb } GB ఉన్న NVIDIA GPU; మోడల్ మీ GPU మీద నడుస్తుంది; ట్రాన్స్క్రిప్ట్ చేయడం ఈ కంప్యూటర్‌లో మీ CPU మీద నడుస్తుంది

journal.cli.check.gpu.nvidia.low = NVIDIA GPU వద్ద { $gb } GB ఉంది — బండిల్ చేసిన లోకల్ మోడల్‌లకు కనీసం 6 GB కావాలి

journal.cli.check.gpu.nvidia.unknown = NVIDIA GPU గుర్తించబడింది కానీ దాని మెమరీ చదవలేకపోయింది — GPU సిద్ధత తెలియదు

journal.cli.check.gpu.readiness.unknown = GPU సిద్ధత తేల్చలేకపోయింది: { $error }

journal.cli.check.gpu.render.permission = { $path } కింద GPU render నోడ్ ఉంది. ఈ యూజర్ ఖాతాతో దాన్ని తెరవలేరు. `{ $repair }` నడిపి మీ ఖాతాను render గ్రూప్‌లో చేర్చండి. తర్వాత లాగ్ అవుట్ చేసి, మళ్ళీ లాగ్ ఇన్ అయ్యాక `{ $command }` నడపండి

journal.cli.check.gpu.unified = { $gb } GB ఉన్న NVIDIA GPU (యూనిఫైడ్ మెమరీ)

journal.cli.check.gpu.unified.cpu = { $gb } GB ఉన్న NVIDIA GPU (యూనిఫైడ్ మెమరీ); మోడల్ మీ GPU మీద నడుస్తుంది; ట్రాన్స్క్రిప్ట్ చేయడం ఈ కంప్యూటర్‌లో మీ CPU మీద నడుస్తుంది

journal.cli.check.gpu.unknown = GPU మెమరీ చదవలేకపోయింది. లోకల్ ఆలోచనకు కనీసం 6 GB కావాలి

journal.cli.check.gpu.vulkan = { $gb } GB ఉన్న Vulkan GPU { $gpu }

journal.cli.check.gpu.vulkan.cpu = { $gb } GB ఉన్న Vulkan GPU { $gpu }; మోడల్ మీ GPU మీద నడుస్తుంది; ట్రాన్స్క్రిప్ట్ చేయడం ఈ కంప్యూటర్‌లో మీ CPU మీద నడుస్తుంది

journal.cli.check.gpu.vulkan.incomplete = NVIDIA GPU కనబడలేదు మరియు Vulkan ప్రోబ్ పూర్తి కాలేదు — GPU సిద్ధత తెలియదు

journal.cli.check.label.ced = ced

journal.cli.check.label.disk = డిస్క్

journal.cli.check.label.gpu = gpu

journal.cli.check.label.memory = మెమరీ

journal.cli.check.label.platform = ప్లాట్‌ఫామ్

journal.cli.check.label.ram = ram

journal.cli.check.label.rfdetr = rfdetr

journal.cli.check.marker.blocked = [అడ్డుపడింది]

journal.cli.check.marker.ok = [ok]

journal.cli.check.marker.unknown = [తెలియదు]

journal.cli.check.marker.warn = [హెచ్చరిక]

journal.cli.check.memory.available = మొత్తం మెమరీ చాలు, కానీ ఇప్పుడు { $gb } GB మాత్రమే ఖాళీగా ఉంది — లోకల్ మోడల్‌లు లోడ్ అయ్యే ముందు కొన్ని యాప్‌లను మూసివేయండి

journal.cli.check.memory.eligible = { $gb } GB మెమరీ 16 GB కనిష్ఠాన్ని చేరుతుంది

journal.cli.check.memory.minimum = బండిల్ చేసిన లోకల్ మోడల్‌లకు Apple Silicon కు కనీసం 16 GB మెమరీ కావాలి (ఈ Mac వద్ద { $gb } GB ఉంది)

journal.cli.check.memory.unknown = అందుబాటులో ఉన్న మెమరీని ధృవీకరించలేకపోయింది

journal.cli.check.overall.blocked = సిద్ధంగా లేదు. ఈ కంప్యూటర్‌లో బండిల్ చేసిన లోకల్ మోడల్‌లను ఇంకా నడపలేరు.

journal.cli.check.overall.ready = సిద్ధంగా ఉంది — తర్వాత జర్నల్‌ను ఇన్‌స్టాల్ చేయండి: { $file } చూడండి

journal.cli.check.overall.warning = చాలా వరకు సిద్ధంగా ఉంది (పైనున్న హెచ్చరికలు చూడండి) — జర్నల్‌ను ఇన్‌స్టాల్ చేయవచ్చు: { $file } చూడండి

journal.cli.check.platform.apple = Apple Silicon macOS (arm64)

journal.cli.check.platform.intel = Intel Mac లకు మద్దతు లేదు — Apple Silicon Mac వాడండి, లేదా మద్దతు ఉన్న Linux మీద జర్నల్‌ను నడపండి.

journal.cli.check.platform.linux = Linux ({ $arch })

journal.cli.check.platform.unsupported = { $os }/{ $arch }లో బండిల్ చేసిన లోకల్ మోడల్‌లను ఇంకా నడపలేరు. మద్దతు ఉన్న ప్లాట్‌ఫామ్‌లు: apple silicon macos, x86_64/aarch64 linux, x86_64/aarch64 windows.

journal.cli.check.platform.windows = Windows ({ $arch })

journal.cli.check.ram.low = { $gb } GB సిస్టమ్ మెమరీ కాస్త తక్కువ. 8 GB లేదా అంతకంటే ఎక్కువ ఉండాలని సిఫార్సు చేస్తున్నాం

journal.cli.check.ram.total = { $gb } GB సిస్టమ్ మెమరీ

journal.cli.check.ram.unknown = సిస్టమ్ మెమరీని ధృవీకరించలేకపోయింది

journal.cli.check.title = { $command } — ఈ కంప్యూటర్ బండిల్ చేసిన లోకల్ మోడల్‌లతో జర్నల్‌ను నడపగలదా?

journal.cli.host.health.timeout.malformed.frames = { $quantity ->
    [one] సూపర్‌వైజర్ స్థితి కోసం వేచి ఉండగా టైమ్‌అవుట్ అయింది (10 సె; { $count } ఫార్మాట్ తప్పుగా ఉన్న ఫ్రేమ్‌ను విస్మరించింది){ $line_break }
   *[other] సూపర్‌వైజర్ స్థితి కోసం వేచి ఉండగా టైమ్‌అవుట్ అయింది (10 సె; { $count } ఫార్మాట్ తప్పుగా ఉన్న ఫ్రేమ్‌లను విస్మరించింది){ $line_break }
}

journal.cli.install.status.interrupted = డౌన్‌లోడ్‌కు అంతరాయం కలిగింది

journal.cli.install.windows.payload.missing = లేదు{ $line_break }  { $detail }

journal.cli.install.windows.payload.not.regular = సాధారణ ఫైల్ కాదు{ $line_break }  { $detail }

journal.cli.install.windows.payload.reparse.or.symlink = రీపార్స్ పాయింట్ లేదా సింలింక్{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsafe.path = సురక్షితం కాని పాత్{ $line_break }  { $detail }

journal.cli.install.windows.payload.manifest = మానిఫెస్ట్{ $line_break }  { $detail }

journal.cli.install.windows.payload.signature = సంతకం{ $line_break }  { $detail }

journal.cli.install.windows.payload.schema = స్కీమా{ $line_break }  { $detail }

journal.cli.install.windows.payload.target = టార్గెట్{ $line_break }  { $detail }

journal.cli.install.windows.payload.source.commit = సోర్స్-కమిట్{ $line_break }  { $detail }

journal.cli.install.windows.payload.lock.digest = cargo-lock-sha256{ $line_break }  { $detail }

journal.cli.install.windows.payload.empty = ఖాళీ{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsorted.or.duplicate = క్రమం సరిగా లేదు లేదా నకలు ఉంది{ $line_break }  { $detail }

journal.cli.install.windows.payload.case.collision = పెద్ద, చిన్న అక్షరాల్లో మాత్రమే తేడా ఉన్న పేర్లు{ $line_break }  { $detail }

journal.cli.install.windows.payload.digest = డైజెస్ట్{ $line_break }  { $detail }

journal.cli.install.windows.payload.bytes = బైట్‌లు{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing.member = ప్యాకేజీలో ఎంట్రీ లేదు{ $line_break }  { $detail }

journal.cli.install.windows.payload.unexpected.member = ప్యాకేజీలో ఊహించని ఎంట్రీ ఉంది{ $line_break }  { $detail }

journal.cli.install.pdfium.windows.executable.read = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్‌ను గుర్తించలేకపోయాం: { $error }

journal.cli.install.pdfium.windows.executable.parent = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్‌కు దాన్ని కలిగి ఉన్న డైరెక్టరీ లేదు: { $path }

journal.cli.install.pdfium.windows.executable.location = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్ ప్యాకేజీ bin డైరెక్టరీలో లేదు: { $path }

journal.cli.install.pdfium.windows.package.root = ప్యాకేజీ bin డైరెక్టరీకి ప్యాకేజీ రూట్ లేదు: { $path }

journal.cli.install.pdfium.windows.payload.verify = సంతకం చేసిన PDF యాప్ పేలోడ్‌ను ధృవీకరించలేకపోయింది: { $error }

journal.cli.install.pdfium.windows.payload.refuses = సంతకం చేసిన PDF యాప్ పేలోడ్ { $member } ను నిరాకరిస్తోంది: { $error }

journal.cli.install.pdfium.windows.runtime = Windows PDF ప్యాకేజీ ధృవీకరణకు Windows రన్‌టైమ్ కావాలి

journal.cli.install.rfdetr.windows.executable.read = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్‌ను గుర్తించలేకపోయాం: { $error }

journal.cli.install.rfdetr.windows.runtime = Windows RF-DETR ప్యాకేజీ ధృవీకరణకు Windows రన్‌టైమ్ కావాలి

journal.cli.install.rfdetr.windows.executable.parent = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్ ఉన్న డైరెక్టరీ లేదు

journal.cli.install.rfdetr.windows.executable.location = నడుస్తున్న జర్నల్ ఎగ్జిక్యూటబుల్ ప్యాకేజీ bin డైరెక్టరీలో లేదు: { $path }

journal.cli.install.rfdetr.windows.package.root = ప్యాకేజీ bin డైరెక్టరీకి ప్యాకేజీ రూట్ లేదు

journal.cli.install.rfdetr.windows.detect.failed = rfdetr-cli detect విఫలమైంది

journal.cli.install.rfdetr.windows.result.limit = RF-DETR ఫలితం తన బైట్ పరిమితిని దాటింది

journal.cli.install.rfdetr.windows.verify.failed = Windows RF-DETR ప్యాకేజీ ధృవీకరణ విఫలమైంది: { $error }

journal.cli.install.rfdetr.probe.failed = rf-detr ఇంజిన్ ప్రోబ్ విఫలమైంది: { $result }

journal.cli.install.rfdetr.contract.missing = rf-detr కంపైలేషన్‌లో చేర్చిన పంపిణీ స్పెసిఫికేషన్ లేదు

journal.cli.install.rfdetr.contract.slot = rf-detr కంపైలేషన్‌లో చేర్చిన పంపిణీ స్పెసిఫికేషన్‌లో స్లాట్ సరిపోలలేదు: ఉన్నది { $actual }, ఉండాల్సినది { $expected }

journal.cli.install.rfdetr.bundled.missing = ప్యాకేజీతో రావాల్సిన rf-detr అసెట్ లేదు: { $filename }. జర్నల్ ప్యాకేజీని మళ్లీ ఇన్‌స్టాల్ చేయండి

journal.cli.install.rfdetr.asset.missing = rf-detr అసెట్ లేదు: { $label }

journal.cli.install.rfdetr.size.mismatch = { $label } కు పరిమాణం సరిపోలడం లేదు: ఉండాల్సింది { $expected }, వచ్చింది { $actual }

journal.cli.install.rfdetr.sha256.mismatch = { $label } కు sha256 సరిపోలడం లేదు

journal.cli.install.rfdetr.sidecar.missing = rf-detr sidecar లేదు: { $path }

journal.cli.install.rfdetr.sidecar.invalid = rf-detr sidecar తప్పు: { $path }: { $error }

journal.cli.install.rfdetr.sidecar.mismatch = rf-detr sidecar పిన్ చేసిన ఆర్టిఫ్యాక్ట్‌లతో సరిపోలడం లేదు

journal.cli.install.rfdetr.binary.missing = ఆర్కైవ్‌ను వెలికితీసిన తర్వాత { $binary } దొరకలేదు

journal.cli.install.rfdetr.member.outside = rf-detr బైనరీ, ఆర్కైవ్‌ను వెలికితీసిన రూట్ డైరెక్టరీకి బయట ఉంది: { $error }

journal.cli.install.rfdetr.member.mismatch = rf-detr బైనరీ మెంబర్ { $actual } { $expected } తో సరిపోలడం లేదు

journal.cli.install.fit.severity.ok = ok

journal.cli.install.fit.severity.warning = హెచ్చరిక

journal.cli.install.fit.severity.blocked = అడ్డుపడింది

journal.cli.install.fit.severity.unknown = తెలియదు

journal.cli.install.fit.check.platform = ప్లాట్‌ఫామ్

journal.cli.install.fit.check.ram = మెమరీ

journal.cli.install.fit.check.disk = డిస్క్

journal.cli.install.fit.check.gpu = gpu

journal.cli.install.fit.header = { $artifact } అనుకూలత తనిఖీ: { $overall }

journal.cli.install.fit.row = [{ $severity }] { $name }: { $detail }

journal.cli.install.fit.artifact.parakeet = parakeet.cpp మాట మోడల్

journal.cli.install.fit.artifact.rfdetr = rf-detr.cpp ఆర్టిఫ్యాక్ట్‌లు

journal.cli.install.fit.artifact.local = లోకల్ ప్రొవైడర్ ఆర్టిఫ్యాక్ట్‌లు

journal.cli.install.fit.platform.parakeet.ok = { $key } కోసం పిన్ చేసిన parakeet.cpp మాట మోడల్ అందుబాటులో ఉంది

journal.cli.install.fit.platform.rfdetr.windows.ok = సంతకం చేసిన rf-detr.cpp ప్యాకేజీ పేలోడ్‌కు { $os }/{ $arch } మీద మద్దతు ఉంది

journal.cli.install.fit.platform.rfdetr.ok = { $key } కు పిన్ చేసిన rf-detr.cpp ఆర్టిఫ్యాక్ట్‌లు అందుబాటులో ఉన్నాయి

journal.cli.install.fit.platform.rfdetr.blocked = rf-detr.cpp కు darwin/arm64, linux/x86_64, లేదా linux/arm64 కావాలి; వచ్చింది { $os }/{ $arch }

journal.cli.install.fit.platform.embedded.ok = లోకల్ రన్‌టైమ్ జర్నల్ యాప్‌లో ఉంది

journal.cli.install.fit.platform.embedded.blocked = జర్నల్ యాప్ ఈ లోకల్ రన్‌టైమ్ ఇవ్వదు

journal.cli.install.fit.platform.mlx.ok = MLX రన్‌టైమ్ జర్నల్‌తో ఉంది

journal.cli.install.fit.platform.mlx.blocked = MLXకు Apple silicon ఉన్న macos కావాలి. ఉన్నది: { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.ok = సంతకం చేసిన llama-server ప్యాకేజీ పేలోడ్‌కు windows/{ $arch } మీద మద్దతు ఉంది

journal.cli.install.fit.platform.windows.llama.blocked = llama-server కు మద్దతు ఉన్న windows ఆర్కిటెక్చర్ కావాలి; వచ్చింది { $os }/{ $arch }

journal.cli.install.fit.platform.llama.ok = { $key } కు పిన్ చేసిన llama-server ఆర్టిఫ్యాక్ట్ అందుబాటులో ఉంది

journal.cli.install.fit.platform.llama.blocked = ప్లాట్‌ఫామ్ { $key } కు పిన్ చేసిన llama-server ఆర్టిఫ్యాక్ట్ లేదు

journal.cli.install.fit.ram.unknown = { $model } కు అందుబాటులో ఉన్న మెమరీని ధృవీకరించలేకపోయింది

journal.cli.install.fit.ram.ok = { $available } GB అందుబాటులో ఉన్న మెమరీ { $model } కు కావలసిన { $required } GB కి సరిపోతుంది

journal.cli.install.fit.ram.insufficient = { $model } కు మెమరీ సరిపోదు ({ $required } GB అందుబాటులో కావాలి, { $available } GB అందుబాటులో ఉంది)

journal.cli.install.fit.gpu.cuda.probe.unavailable = NVIDIA GPU తనిఖీ అందుబాటులో లేదు; నిర్ణయించిన backend: { $backend }: { $reason }

journal.cli.install.fit.gpu.cuda.memory.unknown = నిర్ణయించిన backend: { $backend }: { $reason }; GPU మెమరీ తెలియదు

journal.cli.install.fit.gpu.cuda.ok = CUDA backend ఎంచుకోబడింది: { $reason }

journal.cli.install.fit.gpu.cuda.ok.unified = CUDA backend ఎంచుకోబడింది: { $reason }; GPU మెమరీ సామర్థ్యాన్ని సిస్టమ్ MemAvailable విలువతో అంచనా వేస్తాం

journal.cli.install.fit.gpu.cuda.ok.cpu = CUDA backend ఎంచుకోబడింది: { $reason }; మోడల్ మీ GPU మీద నడుస్తుంది; ఈ కంప్యూటర్‌లో ట్రాన్స్క్రిప్ట్ తయారీ మీ CPUపై జరుగుతుంది

journal.cli.install.fit.gpu.cuda.ok.unified.cpu = CUDA backend ఎంచుకోబడింది: { $reason }; GPU మెమరీ సామర్థ్యాన్ని సిస్టమ్ MemAvailable విలువతో అంచనా వేస్తాం; మోడల్ మీ GPU మీద నడుస్తుంది; ఈ కంప్యూటర్‌లో ట్రాన్స్క్రిప్ట్ తయారీ మీ CPUపై జరుగుతుంది

journal.cli.install.fit.gpu.vulkan.eligible = ఎంచుకున్న Vulkan GPU: { $name }; నిర్ణయించిన backend: { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.eligible.cpu = ఎంచుకున్న Vulkan GPU: { $name }; నిర్ణయించిన backend: { $backend }: { $reason }; మోడల్ మీ GPU మీద నడుస్తుంది; ఈ కంప్యూటర్‌లో ట్రాన్స్క్రిప్ట్ తయారీ మీ CPUపై జరుగుతుంది

journal.cli.install.fit.gpu.vulkan.below.bar = GPU { $name } వద్ద { $available } GB ఉంది; ప్యాకేజీతో వచ్చే లోకల్ మోడల్‌లకు కనీసం 6 GB కావాలి; నిర్ణయించిన backend: { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar.cpu = GPU { $name } వద్ద { $available } GB ఉంది; ప్యాకేజీతో వచ్చే లోకల్ మోడల్‌లకు కనీసం 6 GB కావాలి; నిర్ణయించిన backend: { $backend }: { $reason }; మోడల్ మీ GPU మీద నడుస్తుంది; ఈ కంప్యూటర్‌లో ట్రాన్స్క్రిప్ట్ తయారీ మీ CPUపై జరుగుతుంది

journal.cli.install.fit.gpu.vulkan.memory.unknown = GPU మెమరీ వివరాలు చదవలేకపోయాం; నిర్ణయించిన backend: { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.no.hardware = హార్డ్‌వేర్ Vulkan GPU ఏదీ ఎంచుకోలేదు; నిర్ణయించిన backend: { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.probe.incomplete = Vulkan GPU తనిఖీ పూర్తికాలేదు; నిర్ణయించిన backend: { $backend }: { $reason }

journal.cli.install.fit.disk.requirement.downloads = తెలిసిన డౌన్‌లోడ్‌లు

journal.cli.install.fit.disk.requirement.bundled = ప్యాకేజీతో వచ్చిన అసెట్‌ల ఇన్‌స్టాలేషన్

journal.cli.install.fit.disk.item.parakeet.model = parakeet GGUF మోడల్

journal.cli.install.fit.disk.item.rfdetr.model = rf-detr GGUF మోడల్

journal.cli.install.fit.disk.item.rfdetr.cli = rf-detr CLI బైనరీ

journal.cli.install.fit.disk.item.mlx.model = MLX మోడల్

journal.cli.install.fit.disk.item.gguf.model = GGUF మోడల్

journal.cli.install.fit.disk.item.mmproj = mmproj

journal.cli.install.fit.disk.item.cuda.tarball = CUDA llama-server టార్‌బాల్

journal.cli.install.fit.disk.item.llama.tarball = llama-server టార్‌బాల్

journal.cli.install.fit.disk.unavailable = డిస్క్‌లో ఖాళీని నిర్ధారించలేకపోయాం. పాత్: { $path }. లోపం: { $error }

journal.cli.install.fit.disk.unavailable.unknown = డిస్క్‌లో ఖాళీని నిర్ధారించలేకపోయాం. పాత్: { $path }. లోపం: { $error }. డౌన్‌లోడ్ పరిమాణం తెలియనివి: { $unknown }

journal.cli.install.fit.disk.insufficient = డిస్క్‌లో తగినంత ఖాళీ లేదు: { $requirement } (కావాల్సినది { $required } GB, ఖాళీ { $available } GB)

journal.cli.install.fit.disk.insufficient.named = డిస్క్‌లో తగినంత ఖాళీ లేదు: { $requirement } (కావాల్సినది { $required } GB, ఖాళీ { $available } GB): { $known }

journal.cli.install.fit.disk.insufficient.unknown = డిస్క్‌లో తగినంత ఖాళీ లేదు: { $requirement } (కావాల్సినది { $required } GB, ఖాళీ { $available } GB). డౌన్‌లోడ్ పరిమాణం తెలియనివి: { $unknown }

journal.cli.install.fit.disk.insufficient.named.unknown = డిస్క్‌లో తగినంత ఖాళీ లేదు: { $requirement } (కావాల్సినది { $required } GB, ఖాళీ { $available } GB): { $known }. డౌన్‌లోడ్ పరిమాణం తెలియనివి: { $unknown }

journal.cli.install.fit.disk.ok = { $required } GB { $requirement } కు { $available } GB ఖాళీగా ఉంది

journal.cli.install.fit.disk.ok.unknown = { $available } GB ఖాళీ; { $requirement } కు { $required } GB కావాలి; { $unknown } డౌన్‌లోడ్ పరిమాణం తెలియదు

journal.cli.install.fit.disk.overflow = డిస్క్ ఖాళీని లెక్కించేటప్పుడు ఓవర్‌ఫ్లో వచ్చింది

journal.cli.install.fit.disk.unsupported = ఈ ప్లాట్‌ఫామ్‌లో డిస్క్‌లోని ఖాళీ స్థలాన్ని పరిశీలించలేం

journal.cli.doctor.backlog.backfill.consolidation.failed = పాత చరిత్రలోని ఎంటిటీల అప్‌డేట్ విఫలమైంది: { $error }

journal.cli.doctor.backlog.backfill.consolidation.unreadable = పాత చరిత్రలోని ఎంటిటీల అప్‌డేట్ స్థితిని చదవలేకపోయింది: { $error }

journal.cli.doctor.backlog.backfill.consolidation.fix = పైన చూపిన లోపానికి కారణాన్ని సరిచేయండి. { $path } ఉంటే తీసివేసి, మళ్ళీ ప్రయత్నించడానికి మీ జర్నల్‌ను రీస్టార్ట్ చేయండి

journal.cli.host.config.overlap = solstone journal config: నిరాకరించబడింది: { $target } ప్రస్తుత జర్నల్ ఫోల్డర్ { $current } తో అతివ్యాప్తి చెందుతోంది
journal.cli.host.windows.service.stop.before.switching = మరో ఫోల్డర్‌కు మార్చే ముందు మీ జర్నల్ ఆపండి
journal.cli.host.windows.service.switch.config.unreadable = సేవ్ అయిన జర్నల్ సెట్టింగ్‌లను చదవలేకపోయాం: { $error }
journal.cli.host.windows.service.switch.folder.missing = ఆ జర్నల్ ఫోల్డర్ అక్కడ లేదు
journal.cli.host.windows.service.switch.rollback.failed = మీ జర్నల్ ఏ ఫోల్డర్‌ను ఉపయోగిస్తుందో నిర్ధారించలేకపోయాం ({ $error })
journal.cli.host.windows.service.switch.folder.unwritable = { $path } లో ఫైల్‌లను సేవ్ చేయడానికి windows మిమ్మల్ని అనుమతించడం లేదు, కాబట్టి అక్కడ జర్నల్ నడవదు. మీరు ఇంకా { $current } లోని మీ జర్నల్‌లోనే ఉన్నారు. ఆ ఫోల్డర్‌లో ఫైల్‌లను సేవ్ చేయడానికి అనుమతి పొందండి, తర్వాత మళ్ళీ ప్రయత్నించండి.
journal.cli.host.windows.service.switch.returned.not.started = { $target } లోని జర్నల్ స్టార్ట్ కాలేదు, కాబట్టి మీరు { $previous } లోని జర్నల్‌కు తిరిగి వచ్చారు, కానీ అది కూడా స్టార్ట్ కాలేదు. ఒక నిమిషం ఆగండి, తర్వాత మీ జర్నల్‌ను స్టార్ట్ చేయండి.
journal.cli.host.windows.service.switch.returned.running = { $target } లోని జర్నల్ స్టార్ట్ కాలేదు, కాబట్టి మీరు { $previous } లోని జర్నల్‌కు తిరిగి వచ్చారు, అది నడుస్తోంది.
journal.cli.host.windows.service.switch.returned.stopped = { $target } లోని జర్నల్ స్టార్ట్ కాలేదు, కాబట్టి మీరు { $previous } లోని జర్నల్‌కు తిరిగి వచ్చారు. మీరు మార్చడానికి ముందు ఉన్నట్టే అది ఇంకా ఆగి ఉంది.
journal.cli.host.windows.service.switch.stayed = మీ జర్నల్ ఇంకా { $target } కే సెట్ అయి ఉంది. మీరు { $previous } కు తిరిగి వెళ్లాలనుకుంటే, కొన్ని నిమిషాలు ఆగి మళ్లీ ప్రయత్నించండి.
journal.cli.host.windows.service.switch.restart = { $target } లోని జర్నల్ ఇంకా ఆగలేదు. ఫోల్డర్ మార్చే ముందు మీ కంప్యూటర్‌ను రీస్టార్ట్ చేయండి.
journal.cli.host.windows.service.switch.check.folder = { $previous } నుంచి { $target } కు మారిందో లేదో నిర్ధారించలేకపోయాం. మీరు ఏ ఫోల్డర్‌ను ఉపయోగించాలనుకుంటున్నారో చూసుకుని, మళ్లీ దాన్ని ఎంచుకోవడానికి ప్రయత్నించండి. కుదరకపోతే సపోర్ట్‌ను సంప్రదించండి.
journal.cli.host.windows.service.switch.changed = ఫోల్డర్ మార్చేటప్పుడు మీ జర్నల్ ఫోల్డర్ సెట్టింగ్‌లు మారాయి. మళ్లీ ప్రయత్నించే ముందు మీరు ఏ ఫోల్డర్‌ను ఉపయోగించాలనుకుంటున్నారో చూసుకోండి.
journal.cli.host.windows.service.task.profile.unconfirmed = సేవ్ అయిన సర్వీస్ పని ప్రొఫైల్‌ను నిర్ధారించలేకపోయాం

journal.cli.host.mcp.permission.set.help.tiles = { $spaces_2 }{ $opt_preset }{ $spaces_5 }{ $val_everyday } లేదా { $val_everything } వర్తింపజేయండి (అందుబాటులో ఉన్నప్పుడు టైల్‌లు ఉంటాయి){ $line_break }{ $spaces_2 }{ $opt_tiles }{ $spaces_13 }టైల్ ఫైళ్లను చదవడానికి మరియు టైల్‌లను సూచించడానికి అనుమతించండి ({ $flag_preset } లేదా { $opt_tiles } ఇవ్వకపోతే ఆఫ్‌లో ఉంటుంది; ప్రతి { $sub_set } ఉన్న అనుమతులను భర్తీ చేస్తుంది){ $line_break }{ $spaces_2 }{ $opt_no_tiles }{ $spaces_10 }{ $flag_preset } లేదా { $flag_category } ఉపయోగిస్తున్నప్పుడు టైల్‌లను ఆఫ్ చేయండి (అన్ని అనుమతులను తొలగించడానికి { $sub_clear } ఉపయోగించండి){ $line_break }

journal.cli.host.mcp.permission.set.tiles.only = { $connection } కనెక్షన్‌కు { $literal_mcp } టైల్ అనుమతిని సెట్ చేశాం.

journal.cli.host.mcp.permission.tiles.on = టైల్‌లు: ఆన్ (చదవడం మరియు సూచించడం)

journal.cli.host.mcp.permission.tiles.off = టైల్‌లు: ఆఫ్

journal.cli.host.mcp.permission.tiles.unreadable = టైల్‌లు: చదవలేకపోయాం (ఆఫ్‌లో ఉన్నట్లుగా పరిగణించబడింది)

journal.cli.host.mcp.permission.list.tiles.on = టైల్‌లు: ఆన్

journal.cli.host.mcp.permission.list.tiles.off = టైల్‌లు: ఆఫ్

journal.cli.host.mcp.permission.list.tiles.unreadable = టైల్‌లు: చదవలేకపోయాం

journal.cli.host.mcp.permission.list.tiles.only = { $connection }{ $tab }టైల్‌లు: ఆన్ (చదవడం మరియు సూచించడం)

journal.cli.host.mcp.permission.list.tiles.only.unreadable = { $connection }{ $tab }టైల్‌లు: చదవలేకపోయాం

journal.cli.host.mcp.permission.set.tiles.unavailable = { $command_solstone_journal_mcp_permission_set }: ఈ బిల్డ్‌లో టైల్ అనుమతులు కంపైల్ చేయబడలేదు

journal.cli.host.mcp.permission.set.preset.invalid = { $command_solstone_journal_mcp_permission_set }: { $values } నుండి ఒక ప్రీసెట్ ఎంచుకోండి

journal.cli.host.mcp.permission.set.preset.conflict = { $command_solstone_journal_mcp_permission_set }: { $flag_preset } ను { $flag_category } లేదా { $flag_places_precision } తో కలిపి ఉపయోగించలేరు

journal.cli.host.mcp.permission.set.facet.requires.category = { $command_solstone_journal_mcp_permission_set }: { $flag_facet } కు { $flag_preset } లేదా కనీసం ఒక { $flag_category } కావాలి

journal.cli.host.parser.mcp.permission.set.tiles.conflict = { $command }: లోపం: { $flag_tiles } మరియు { $flag_no_tiles } ను కలిపి ఉపయోగించలేరు

journal.cli.host.parser.mcp.permission.set.notiles.alone = { $command }: లోపం: { $flag_no_tiles } కు { $flag_preset } లేదా కనీసం ఒక { $flag_category } కావాలి; అన్ని అనుమతులను తొలగించడానికి { $sub_clear } ఉపయోగించండి

journal.cli.host.parser.mcp.permission.set.choice.required = { $command }: లోపం: { $flag_preset }, కనీసం ఒక { $flag_category }, లేదా { $flag_tiles } ఇవ్వండి

journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset = { $command }: లోపం: { $flag } తర్వాత ఆర్గ్యుమెంట్ కావాలి

journal.cli.host.parser.mcp.permission.set.preset.nonempty = { $command }: లోపం: ప్రీసెట్ సరైన { $term } అయి ఖాళీగా ఉండకూడదు

journal.cli.host.parser.mcp.permission.set.preset.repeated = { $command }: లోపం: { $flag } ఒక్కసారి మాత్రమే ఇవ్వవచ్చు
journal.cli.doctor.task.pace.retry.wait = ఆలోచన పలుసార్లు విఫలమైంది. మళ్ళీ ప్రయత్నించడానికి ముందు మీ జర్నల్ కొన్ని నిమిషాలు వేచి ఉంది.
