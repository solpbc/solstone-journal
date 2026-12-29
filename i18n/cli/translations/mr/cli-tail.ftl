journal.cli.backfill.committed = कमिट केले

journal.cli.backfill.day.missing = जर्नलमध्ये दिवस { $day } सापडला नाही

journal.cli.backfill.days = chronicle दिवस सूचीबद्ध करता आले नाहीत: { $error }

journal.cli.backfill.flags.conflict = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: त्रुटी: { $flag } आर्ग्युमेंट: { $previous } आर्ग्युमेंटसोबत वापरता येत नाही

journal.cli.backfill.flags.missing = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: त्रुटी: { $day_flag } आर्ग्युमेंट: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.backfill.flags.unknown = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: त्रुटी: अज्ञात आर्ग्युमेंट: { $argument }

journal.cli.backfill.help = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }अडकलेल्या फक्त हेडर असलेल्या नेटिव्ह{ $line_break }{ $handlers } आउटपुटवर रिकाम्या प्रोसेसिंग नोंदी जोडा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $indent_2 }{ $day_option }{ $gap_6 }{ $date_format } स्वरूपातील दिवस; डीफॉल्ट सर्व दिवस{ $line_break }{ $indent_2 }{ $commit_option }{ $gap_7 }योग्य { $jsonl_format } हेडर रिकाम्या प्रोसेसिंग नोंदींसह पुन्हा लिहा{ $line_break }{ $indent_2 }{ $dry_run_option }{ $gap_6 }बदल न लिहिता योग्य आउटपुटचा प्रीव्ह्यू पहा{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }सविस्तर आउटपुट चालू करा{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }डीबग लॉगिंग चालू करा

journal.cli.backfill.identity.ambiguous = नाव दिलेली स्ट्रीम डिरेक्टरी "{ $default_stream }" ही नोंद ओळख म्हणून लिहिता येत नाही: { $path }

journal.cli.backfill.identity.duplicate = अनेक भाग स्ट्रीम { $stream } आणि की { $key } शेअर करतात

journal.cli.backfill.identity.encoding = भागाचा पाथ { $encoding } मध्ये दर्शवता येत नाही: { $path }

journal.cli.backfill.invalid.day = { $date_format } स्वरूपातील दिवस अपेक्षित आहे

journal.cli.backfill.marker = { $path } वर वेळ जोडली, पण दिवस { $day } अपडेट झाल्याची खूण करता आली नाही: { $error }

journal.cli.backfill.preview = सराव चाचणी (कोणतेही बदल लिहिले नाहीत)

journal.cli.backfill.segment.directory = भाग डिरेक्टरी { $path } सूचीबद्ध करता आली नाही: { $error }

journal.cli.backfill.segments = दिवस { $day } साठी भाग सूचीबद्ध करता आले नाहीत: { $error }

journal.cli.backfill.stamp.changed = { $path } वर वेळ जोडता आली नाही: वर्गवारीनंतर फाइल बदलली

journal.cli.backfill.stamp.read = { $path } वर वेळ जोडता आली नाही: फाइल पुन्हा वाचता आली नाही: { $error }

journal.cli.backfill.stamp.write = { $path } वर वेळ जोडता आली नाही: लिहिणे अयशस्वी: { $error }

journal.cli.backfill.stream.directory = स्ट्रीम डिरेक्टरी { $path } सूचीबद्ध करता आली नाही: डिरेक्टरी नाही

journal.cli.backfill.stream.encoding = भागाची स्ट्रीम { $encoding } मध्ये दर्शवता येत नाही: { $path }

journal.cli.maintenance.backup.erase = बॅकअप मिटवणे: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending }

journal.cli.maintenance.backup.erase.error.detail = बॅकअप मिटवणे: त्रुटी { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.erase.reason = बॅकअप मिटवणे: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending } { $reason_field }{ $reason }

journal.cli.maintenance.backup.error = बॅकअप: त्रुटी { $reason_field }{ $reason }

journal.cli.maintenance.backup.error.detail = बॅकअप: त्रुटी { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.ok = बॅकअप: ठीक { $field }{ $snapshot }

journal.cli.maintenance.backup.paused = बॅकअप: वगळले. बॅकअप पॉज केला आहे, त्यामुळे काहीही चालले नाही. तो पुन्हा सुरू करण्यासाठी `{ $resume }` चालवा.

journal.cli.maintenance.backup.prune.error = बॅकअप जुने काढून टाकणे: त्रुटी { $reason_field }{ $reason }

journal.cli.maintenance.backup.prune.error.detail = बॅकअप जुने काढून टाकणे: त्रुटी { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.prune.ok = बॅकअप जुने काढून टाकणे: ठीक

journal.cli.maintenance.backup.prune.paused = बॅकअप जुने काढून टाकणे: वगळले. बॅकअप पॉज केला आहे, त्यामुळे काहीही चालले नाही. तो पुन्हा सुरू करण्यासाठी `{ $resume }` चालवा.

journal.cli.maintenance.backup.prune.skipped = बॅकअप जुने काढून टाकणे: वगळले

journal.cli.maintenance.backup.prune.skipped.reason = बॅकअप जुने काढून टाकणे: वगळले { $reason_field }{ $reason }

journal.cli.maintenance.backup.skipped = बॅकअप: वगळले

journal.cli.maintenance.backup.taken.over = बॅकअप: तुमच्या जर्नलच्या दुसऱ्या कॉपीने एन्क्रिप्टेड बॅकअपची जबाबदारी घेतली आहे, त्यामुळे तो येथे बंद आहे. बॅकअप पुन्हा सेट अप करण्यापूर्वी मदत घ्या: { $support_link }

journal.cli.maintenance.backup.unavailable = बॅकअप देखभाल सेवा उपलब्ध नाहीत.

journal.cli.maintenance.backup.usage.offload = वापर: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: त्रुटी: अज्ञात आर्ग्युमेंट: { $args }

journal.cli.maintenance.backup.usage.routine = वापर: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: त्रुटी: अज्ञात आर्ग्युमेंट: { $args }

journal.cli.maintenance.backup.verify.error = बॅकअप पडताळणी: त्रुटी { $reason_field }{ $reason }

journal.cli.maintenance.backup.verify.error.detail = बॅकअप पडताळणी: त्रुटी { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.verify.ok = बॅकअप पडताळणी: ठीक { $field }{ $subset }

journal.cli.maintenance.backup.verify.paused = बॅकअप पडताळणी: वगळले. बॅकअप पॉज केला आहे, त्यामुळे काहीही चालले नाही. तो पुन्हा सुरू करण्यासाठी `{ $resume }` चालवा.

journal.cli.maintenance.backup.verify.skipped = बॅकअप पडताळणी: वगळले

journal.cli.maintenance.description.backup.erase = तुम्ही निवडले असल्यास तुम्ही मिटवलेल्या गोष्टी तुमच्या बॅकअपमधूनही काढून टाका.

journal.cli.maintenance.description.backup.offload = बॅकअपनंतर पडताळलेल्या मूळ मीडियामधून जागा मोकळी करा.

journal.cli.maintenance.description.backup.prune = एन्क्रिप्टेड बॅकअप किती काळ ठेवायचा याचे धोरण लागू करा.

journal.cli.maintenance.description.backup.run = एन्क्रिप्टेड बॅकअप घ्या.

journal.cli.maintenance.description.backup.verify = एन्क्रिप्टेड बॅकअप पुन्हा वाचून पडताळा.

journal.cli.maintenance.description.faces.backfill = मागील मीटिंगसह सर्व मीटिंगमधून सुचवलेले प्रोफाइल फोटो रिफ्रेश करा.

journal.cli.maintenance.description.health.mark.raw = काढून टाकण्यासाठी तयार असलेला मूळ मीडिया सूचीत दाखवा.

journal.cli.maintenance.description.health.prune.logs = जुने कामकाजाचे लॉग काढून टाका.

journal.cli.maintenance.description.retention.owner.voice.originals = "इतरांचे आवाज वगळा" चालू ठेवून प्रोसेस केलेल्या अलीकडच्या रेकॉर्डिंगचा मूळ ऑडिओ हटवण्याचे काम पूर्ण करा.

journal.cli.maintenance.description.speakers.backfill.labels = ज्या ऑडिओला अजून वक्त्यांची लेबले नाहीत त्यातील वक्त्यांना मॉडेलशिवाय नावे द्या.

journal.cli.maintenance.description.speakers.backfill.pool = आधीच ट्रान्सक्राइब केलेल्या ऑडिओमधून आवाजांची सूची अद्ययावत करा, नंतर तुमचा आवाज शोधा.

journal.cli.maintenance.description.speakers.candidate.pair.suggestions = "सुचवलेले" व्ह्यूसाठी एकाच व्यक्तीचे असू शकतील अशा आवाजांच्या जोड्या शोधा.

journal.cli.maintenance.description.speakers.consolidate.pool = एकाच व्यक्तीसारखे वाटणारे नाव न दिलेले आवाज एकत्र करा.

journal.cli.maintenance.description.speakers.discover.voices = पुन्हा पुन्हा येणारे आवाज शोधण्याचा कॅशे रिफ्रेश करा.

journal.cli.maintenance.description.speakers.name.variants = "सुचवलेले" व्ह्यूसाठी वक्त्यांच्या नावाची वेगवेगळी रूपे शोधा.

journal.cli.maintenance.description.trash.erase = थांबल्यामुळे मध्येच राहिलेल्या ट्रॅशच्या पायऱ्या पूर्ण करा आणि ज्यांचा कालावधी संपला आहे त्या गोष्टी मिटवा.

journal.cli.maintenance.face.generation = राहिलेल्या चेहऱ्यांवरील कामाचा इंस्टॉलेशन ॲक्सेस स्वीकारला गेला नाही

journal.cli.maintenance.face.log.cache = राहिलेल्या चेहऱ्यांवरील कामाचा स्कॅन कॅशे सेव्ह झाला नाही: { $detail }

journal.cli.maintenance.face.log.deferred = चेहऱ्यांच्या सहभागाची रिकव्हरी पुढे ढकलली: { $detail }

journal.cli.maintenance.face.log.failed = राहिलेल्या चेहऱ्यांवरील काम अयशस्वी: { $detail }

journal.cli.maintenance.face.priority = चेहऱ्यांच्या इतिहासाचे प्राधान्य उपलब्ध नाही: { $error }

journal.cli.maintenance.face.reconciliation = चेहऱ्यांचा ताळमेळ: { $error }

journal.cli.maintenance.health.config.days = { $field } हा धन पूर्णांक असणे आवश्यक आहे

journal.cli.maintenance.health.config.enabled = { $field } हे बूलियन असणे आवश्यक आहे

journal.cli.maintenance.health.keep = { $routine }: तुमची ठेवण्याच्या कालावधीची सेटिंग्ज सर्व मूळ मीडिया ठेवतात.

journal.cli.maintenance.health.mark.entry = { $indent }{ $id }: { $reason }

journal.cli.maintenance.health.mark.refused = { $routine }: काही आयटम सूचीत दाखवता आले नाहीत:

journal.cli.maintenance.health.mark.summary = { $routine }: नवीन आयटम: { $new }.{ $line_break }  एकूण: { $total }.

journal.cli.maintenance.health.mark.unavailable = { $routine }: सूची तयार करता आली नाही: { $error }

journal.cli.maintenance.health.prune.args.integer = वापर: { $command } { $syntax }{ $line_break }{ $command }: त्रुटी: { $flag } आर्ग्युमेंट: अवैध पूर्णांक मूल्य: '{ $value }'

journal.cli.maintenance.health.prune.args.missing = वापर: { $command } { $syntax }{ $line_break }{ $command }: त्रुटी: { $flag } आर्ग्युमेंट: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.maintenance.health.prune.args.positive = { $routine }: { $flag } हा धन पूर्णांक असणे आवश्यक आहे

journal.cli.maintenance.health.prune.args.unexpected = वापर: { $command } { $syntax }{ $line_break }{ $command }: त्रुटी: अज्ञात आर्ग्युमेंट: { $value }

journal.cli.maintenance.health.prune.class = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $indent }{ $class }: { $files } फाइल, { $dirs } कॅशे डिरेक्टरी, { $bytes }
       *[other] { $indent }{ $class }: { $files } फाइल, { $dirs } कॅशे डिरेक्टऱ्या, { $bytes }
    }
   *[other] { $dirs_quantity ->
        [one] { $indent }{ $class }: { $files } फाइल, { $dirs } कॅशे डिरेक्टरी, { $bytes }
       *[other] { $indent }{ $class }: { $files } फाइल, { $dirs } कॅशे डिरेक्टऱ्या, { $bytes }
    }
}

journal.cli.maintenance.health.prune.disabled = { $routine }: बंद

journal.cli.maintenance.health.prune.halted = { $routine }: { $message }

journal.cli.maintenance.health.prune.missing = जर्नल डिरेक्टरी उपलब्ध नाही

journal.cli.maintenance.health.prune.preview = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $routine }: { $files } कामकाजाच्या लॉगची फाइल, { $dirs } कॅशे डिरेक्टरी, { $bytes } काढून टाकेल { $cutoff_field }{ $cutoff }
       *[other] { $routine }: { $files } कामकाजाच्या लॉगची फाइल, { $dirs } कॅशे डिरेक्टऱ्या, { $bytes } काढून टाकेल { $cutoff_field }{ $cutoff }
    }
   *[other] { $dirs_quantity ->
        [one] { $routine }: { $files } कामकाजाच्या लॉगच्या फाइल, { $dirs } कॅशे डिरेक्टरी, { $bytes } काढून टाकेल { $cutoff_field }{ $cutoff }
       *[other] { $routine }: { $files } कामकाजाच्या लॉगच्या फाइल, { $dirs } कॅशे डिरेक्टऱ्या, { $bytes } काढून टाकेल { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.queue = एक लॉग काढून टाकला, पण त्याचे शोध अपडेट रांगेत ठेवता आले नाही: { $error }

journal.cli.maintenance.health.prune.refused = { $routine }: काही लॉग काढून टाकता आले नाहीत: { $summary }

journal.cli.maintenance.health.prune.refused.unnamed = { $routine }: काही लॉग काढून टाकता आले नाहीत: कोणत्याही नोंदीचे नाव न देता डेटा ठेवण्याच्या टूलने नकार दिला.

journal.cli.maintenance.health.prune.result = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $routine }: { $files } कामकाजाच्या लॉगची फाइल, { $dirs } कॅशे डिरेक्टरी, { $bytes } काढून टाकले { $cutoff_field }{ $cutoff }
       *[other] { $routine }: { $files } कामकाजाच्या लॉगची फाइल, { $dirs } कॅशे डिरेक्टऱ्या, { $bytes } काढून टाकले { $cutoff_field }{ $cutoff }
    }
   *[other] { $dirs_quantity ->
        [one] { $routine }: { $files } कामकाजाच्या लॉगच्या फाइल, { $dirs } कॅशे डिरेक्टरी, { $bytes } काढून टाकले { $cutoff_field }{ $cutoff }
       *[other] { $routine }: { $files } कामकाजाच्या लॉगच्या फाइल, { $dirs } कॅशे डिरेक्टऱ्या, { $bytes } काढून टाकले { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.unavailable = { $routine }: लॉग काढून टाकता आले नाहीत: { $error }

journal.cli.maintenance.health.prune.undateable = { $indent }त्रुटी: नोंदीची ठेवण्याची तारीख निश्चित करता आली नाही: नोंदीची ठेवण्याची तारीख निश्चित करता आली नाही

journal.cli.maintenance.health.prune.unreadable = { $indent }त्रुटी: { $detail }: { $detail }

journal.cli.maintenance.health.unavailable = जर्नलच्या देखभाल सेवा उपलब्ध नाहीत.

journal.cli.maintenance.health.usage = वापर: { $command } { $id } { $syntax }{ $line_break }{ $command } { $id }: त्रुटी: अज्ञात आर्ग्युमेंट: { $args }

journal.cli.maintenance.help.list = वापर: { $syntax }

journal.cli.maintenance.help.root = वापर: { $syntax }

journal.cli.maintenance.help.run = वापर: { $syntax }

journal.cli.maintenance.help.sync = वापर: { $syntax }

journal.cli.maintenance.list.empty = कोणतीही देखभाल कामे सापडली नाहीत.

journal.cli.maintenance.list.heading.description = वर्णन

journal.cli.maintenance.list.heading.every = कधी

journal.cli.maintenance.list.heading.id = ID

journal.cli.maintenance.list.heading.runtime = कमाल वेळ

journal.cli.maintenance.list.heading.status = स्थिती

journal.cli.maintenance.list.status.divergent = वेगळे

journal.cli.maintenance.list.status.missing = नाही

journal.cli.maintenance.list.status.nothere = लागू नाही

journal.cli.maintenance.list.status.synced = सिंक केलेले

journal.cli.maintenance.missing.root = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: पुढील आर्ग्युमेंट आवश्यक आहेत: { $argument }

journal.cli.maintenance.missing.run = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: पुढील आर्ग्युमेंट आवश्यक आहेत: { $argument }

journal.cli.maintenance.retention.import.owed = इंपोर्ट केलेल्या ऑडिओची साफसफाई अपूर्ण आहे: { $error }

journal.cli.maintenance.retention.owed = मालकाच्या मूळ आवाजाची साफसफाई अपूर्ण आहे: { $error }

journal.cli.maintenance.retention.summary = { $routine }: हटवले { $deleted }, नोंदीशिवाय हटवले { $deleted_unrecorded }, आधीच निघून गेले { $gone }, अजून बाकी { $owed }, कायमचे ठेवले { $refused }, सिद्ध करता आले नाही { $not_provable }, काहीही बाकी नाही { $not_owed }, व्यस्त असल्याने वगळले { $skipped }, इव्हेंट वाचता आले नाहीत { $unknown }

journal.cli.maintenance.retention.usage = वापर: { $id } ला कोणतेही आर्ग्युमेंट लागत नाहीत.

journal.cli.maintenance.routine.unimplemented = { $count_quantity ->
    [one] देखभाल काम { $id } अजून तयार नाही ({ $count } पुढे पाठवलेले आर्ग्युमेंट).
   *[other] देखभाल काम { $id } अजून तयार नाही ({ $count } पुढे पाठवलेली आर्ग्युमेंट).
}

journal.cli.maintenance.routine.unknown = अज्ञात देखभाल काम: { $id }. उपलब्ध कामे पाहण्यासाठी `{ $command }` चालवा.

journal.cli.maintenance.schedule.error = { $path } वाचताना/अपडेट करताना त्रुटी: { $error } (कारण: { $error })

journal.cli.maintenance.schedule.io = वेळापत्रक I/O अयशस्वी: { $detail }

journal.cli.maintenance.schedule.malformed = { $path } येथे चुकीच्या स्वरूपातील वेळापत्रक कॉन्फिगरेशन आहे

journal.cli.maintenance.schedule.metadata = वेळापत्रक मेटाडेटाच्या अज्ञात की: { $keys }

journal.cli.maintenance.schedule.shape = { $path }: वेळापत्रक कॉन्फिगरेशन JSON ऑब्जेक्ट असणे आवश्यक आहे

journal.cli.maintenance.schedule.state.shape = { $path } येथील वेळापत्रक स्थिती JSON ऑब्जेक्ट असणे आवश्यक आहे

journal.cli.maintenance.speakers.discovery.helper = वक्ता शोध हेल्पर { $stage } येथे अयशस्वी: { $reason }

journal.cli.maintenance.speakers.discovery.input = वक्ता शोध अयशस्वी: { $detail }

journal.cli.maintenance.speakers.error.owner.voice.look.failed = मालकाचा आवाज शोधणे अयशस्वी: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.consolidation.failed = संभाव्य वक्त्यांचे एकत्रीकरण अयशस्वी: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.pair.refresh.failed = संभाव्य वक्त्यांच्या जोड्या रिफ्रेश करणे अयशस्वी: { $error }

journal.cli.maintenance.speakers.error.speaker.label.backfill.failed = वक्त्यांची लेबले पूर्ण करणे अयशस्वी: { $error }

journal.cli.maintenance.speakers.error.speaker.name.variant.refresh.failed = वक्त्यांच्या नावाची रूपे रिफ्रेश करणे अयशस्वी: { $error }

journal.cli.maintenance.speakers.not.admitted = देखभाल सुरू होताना वक्ता शोधण्याचा इंस्टॉलेशन ॲक्सेस स्वीकारला गेला नाही

journal.cli.maintenance.speakers.usage.backfill.labels = वापर: { $command }

journal.cli.maintenance.speakers.usage.backfill.pool = वापर: { $command }

journal.cli.maintenance.speakers.usage.candidate.pair.suggestions = वापर: { $command }

journal.cli.maintenance.speakers.usage.consolidate.pool = वापर: { $command }

journal.cli.maintenance.speakers.usage.discover.voices = वापर: { $command }

journal.cli.maintenance.speakers.usage.name.variants = वापर: { $command }

journal.cli.maintenance.sync.added = जोडलेले: { $count }: { $ids }

journal.cli.maintenance.sync.added.empty = जोडलेले: 0

journal.cli.maintenance.sync.disabled = बंद केलेले: { $count }: { $ids }

journal.cli.maintenance.sync.disabled.empty = बंद केलेले: 0

journal.cli.maintenance.sync.divergent = वेगळे: { $count }: { $ids }

journal.cli.maintenance.sync.divergent.empty = वेगळे: 0

journal.cli.maintenance.sync.removed = काढून टाकलेले: { $count }: { $ids }

journal.cli.maintenance.sync.removed.empty = काढून टाकलेले: 0

journal.cli.maintenance.sync.synced = सिंक केलेले: { $count }: { $ids }

journal.cli.maintenance.sync.synced.empty = सिंक केलेले: 0

journal.cli.maintenance.sync.warning.disabled = चेतावणी: { $id } वेळापत्रक बंद आहे; तसेच बंद ठेवले

journal.cli.maintenance.sync.warning.divergent = चेतावणी: { $id } वेळापत्रक वेगळे आहे; न बदलता तसेच ठेवले

journal.cli.maintenance.trash.erased = ट्रॅश: मिटवले { $erased }, पूर्ण झाले { $finished }, प्रतीक्षेत { $waiting }, अयशस्वी { $failed }

journal.cli.maintenance.trash.error = ट्रॅश: { $failure }

journal.cli.maintenance.trash.usage = वापर: { $id } ला कोणतेही आर्ग्युमेंट लागत नाहीत.

journal.cli.maintenance.usage.face = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: अज्ञात आर्ग्युमेंट: चेहऱ्यांच्या ताळमेळासाठी अनपेक्षित आर्ग्युमेंट

journal.cli.maintenance.usage.unknown = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.reprocess.empty.range = { $day } ते { $through } या दिवसांसाठी डेटा नाही

journal.cli.reprocess.facet.classification = { $path }: पैलूचे अवैध वर्गीकरण

journal.cli.reprocess.facet.utf8 = { $encoding } नसलेला पैलू

journal.cli.reprocess.help = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $line_break }मागील जर्नल दिवस पुन्हा प्रोसेस करण्यासाठी पाठवा{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $day_column }{ $date_format } स्वरूपातील मागील दिवस{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_9 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $indent_2 }{ $through_option }{ $gap_2 }{ $date_format } स्वरूपातील शेवटचा दिवस (समाविष्ट){ $line_break }{ $syntax_continuation_13 }{ $line_break }{ $indent_2 }{ $unit_option }{ $gap_8 }अयशस्वी झालेल्या एका दैनंदिन प्रोसेसिंग पायरीसाठी पुन्हा प्रयत्न करण्याची विनंती करा{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_6 }त्या युनिटचा पैलू; युनिटला पैलू असल्यास आवश्यक{ $line_break }{ $indent_2 }{ $from_scratch_option }{ $gap_5 }मार्कर जतन करून संपूर्ण दिवस सुरुवातीपासून पुन्हा चालवा (दिवस{ $line_break }                     अपडेट झाल्याची खूण करत नाही){ $line_break }{ $indent_2 }{ $mark_updated_option }{ $gap_5 }नवीन मूळ डेटा असल्याची खूण करा, त्यामुळे दैनंदिन प्रोसेसिंग{ $line_break }                     तो दिवस पुन्हा रांगेत ठेवेल, नंतर रांग रिकामी करणे सुरू होईल{ $line_break }{ $indent_2 }{ $owed_option }{ $gap_13 }काहीही न पाठवता त्या दिवसासाठी किंवा कालावधीसाठी राहिलेली{ $line_break }                     दैनंदिन आउटपुट आणि कारणे सूचीत दाखवा{ $line_break }{ $indent_2 }{ $json_option }{ $gap_13 }{ $owed_flag } सह, प्रत्येक दिवस स्थिती आणि संख्येत कळवा: त्याचे{ $line_break }                     मार्कर, कोणता डेटा समाविष्ट आहे, किती दैनंदिन आउटपुट आहेत आणि{ $line_break }                     कारणानुसार किती बाकी आहेत{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_6 }सविस्तर आउटपुट चालू करा{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_8 }डीबग लॉगिंग चालू करा

journal.cli.reprocess.input.day = अवैध दिवस: { $day }

journal.cli.reprocess.intent.busy = विनंती केलेला दिवस दुसऱ्या एक्झिक्युटरकडे आहे

journal.cli.reprocess.intent.invalid.day = अवैध कामाचा दिवस

journal.cli.reprocess.intent.uncertain = कामाची विनंती जागी ठेवणे अनिश्चित आहे: { $outcome }

journal.cli.reprocess.intent.unrecognized = अपरिचित कामाची विनंती

journal.cli.reprocess.native.arguments = नेटिव्ह { $binary } { $verb } अयशस्वी: आर्ग्युमेंट वैध { $encoding } नाहीत

journal.cli.reprocess.no.data = दिवस { $day } साठी डेटा नाही

journal.cli.reprocess.no.engine = अजून कोणतेही मॉडेल निवडलेले नाही. विचारप्रक्रियेत एक निवडा, नंतर पुन्हा प्रयत्न करा

journal.cli.reprocess.owed.internal = { $flag } फक्त अहवाल देते; { $function } वापरा

journal.cli.reprocess.owed.only = { $owed_flag } फक्त अहवाल देते; काहीही पाठवले गेले नाही

journal.cli.reprocess.owed.summary = { $owed_quantity ->
    [one] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $days } मागील दिवसावर { $owed } राहिलेले आउटपुट; { $unreadable } वाचता न येणारा दिवस
           *[other] { $days } मागील दिवसावर { $owed } राहिलेले आउटपुट; { $unreadable } वाचता न येणारे दिवस
        }
       *[other] { $unreadable_quantity ->
            [one] { $days } मागील दिवसांवर { $owed } राहिलेले आउटपुट; { $unreadable } वाचता न येणारा दिवस
           *[other] { $days } मागील दिवसांवर { $owed } राहिलेले आउटपुट; { $unreadable } वाचता न येणारे दिवस
        }
    }
   *[other] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $days } मागील दिवसावर { $owed } राहिलेली आउटपुट; { $unreadable } वाचता न येणारा दिवस
           *[other] { $days } मागील दिवसावर { $owed } राहिलेली आउटपुट; { $unreadable } वाचता न येणारे दिवस
        }
       *[other] { $unreadable_quantity ->
            [one] { $days } मागील दिवसांवर { $owed } राहिलेली आउटपुट; { $unreadable } वाचता न येणारा दिवस
           *[other] { $days } मागील दिवसांवर { $owed } राहिलेली आउटपुट; { $unreadable } वाचता न येणारे दिवस
        }
    }
}

journal.cli.reprocess.owed.summary.causes = { $owed_quantity ->
    [one] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $days } मागील दिवसावर { $owed } राहिलेले आउटपुट: { $summary }; { $unreadable } वाचता न येणारा दिवस
           *[other] { $days } मागील दिवसावर { $owed } राहिलेले आउटपुट: { $summary }; { $unreadable } वाचता न येणारे दिवस
        }
       *[other] { $unreadable_quantity ->
            [one] { $days } मागील दिवसांवर { $owed } राहिलेले आउटपुट: { $summary }; { $unreadable } वाचता न येणारा दिवस
           *[other] { $days } मागील दिवसांवर { $owed } राहिलेले आउटपुट: { $summary }; { $unreadable } वाचता न येणारे दिवस
        }
    }
   *[other] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $days } मागील दिवसावर { $owed } राहिलेली आउटपुट: { $summary }; { $unreadable } वाचता न येणारा दिवस
           *[other] { $days } मागील दिवसावर { $owed } राहिलेली आउटपुट: { $summary }; { $unreadable } वाचता न येणारे दिवस
        }
       *[other] { $unreadable_quantity ->
            [one] { $days } मागील दिवसांवर { $owed } राहिलेली आउटपुट: { $summary }; { $unreadable } वाचता न येणारा दिवस
           *[other] { $days } मागील दिवसांवर { $owed } राहिलेली आउटपुट: { $summary }; { $unreadable } वाचता न येणारे दिवस
        }
    }
}

journal.cli.reprocess.past.only = पुन्हा प्रोसेस करणे फक्त मागील दिवसांसाठी आहे (आज किंवा भविष्यातील दिवस पुन्हा प्रोसेस करता येत नाही)

journal.cli.reprocess.path.utf8 = { $encoding } नसलेला सोर्स पाथ

journal.cli.reprocess.range.plan = { $days_quantity ->
    [one] { $segments_quantity ->
        [one] सुरुवातीपासून पुन्हा प्रोसेस करण्याची योजना:{ $break }डेटा असलेला { $days } दिवस ({ $segments } भाग) रांगेत ठेवला जाईल. प्रगती { $top } किंवा { $health } मध्ये दिसेल. सुपरवायझर रीस्टार्ट झाला तरी विनंत्या राहतात; सुरुवातीपासून पूर्ण होऊ न शकणारा दिवस नेहमीप्रमाणे पुन्हा प्रोसेस होतो.{ $break }या दिवसाला काही तास लागू शकतात; दोन टास्कदरम्यान आजचे काम आधी केले जाते.{ $break }पुढे जाण्यासाठी { $yes } सह पुन्हा चालवा
       *[other] सुरुवातीपासून पुन्हा प्रोसेस करण्याची योजना:{ $break }डेटा असलेला { $days } दिवस ({ $segments } भाग) रांगेत ठेवला जाईल. प्रगती { $top } किंवा { $health } मध्ये दिसेल. सुपरवायझर रीस्टार्ट झाला तरी विनंत्या राहतात; सुरुवातीपासून पूर्ण होऊ न शकणारा दिवस नेहमीप्रमाणे पुन्हा प्रोसेस होतो.{ $break }या दिवसाला काही तास लागू शकतात; दोन टास्कदरम्यान आजचे काम आधी केले जाते.{ $break }पुढे जाण्यासाठी { $yes } सह पुन्हा चालवा
    }
   *[other] { $segments_quantity ->
        [one] सुरुवातीपासून पुन्हा प्रोसेस करण्याची योजना:{ $break }डेटा असलेले { $days } दिवस ({ $segments } भाग) रांगेत ठेवले जातील. प्रगती { $top } किंवा { $health } मध्ये दिसेल. सुपरवायझर रीस्टार्ट झाला तरी विनंत्या राहतात; सुरुवातीपासून पूर्ण होऊ न शकणारा दिवस नेहमीप्रमाणे पुन्हा प्रोसेस होतो.{ $break }या दिवसांना काही तास लागू शकतात; दोन टास्कदरम्यान आजचे काम आधी केले जाते.{ $break }पुढे जाण्यासाठी { $yes } सह पुन्हा चालवा
       *[other] सुरुवातीपासून पुन्हा प्रोसेस करण्याची योजना:{ $break }डेटा असलेले { $days } दिवस ({ $segments } भाग) रांगेत ठेवले जातील. प्रगती { $top } किंवा { $health } मध्ये दिसेल. सुपरवायझर रीस्टार्ट झाला तरी विनंत्या राहतात; सुरुवातीपासून पूर्ण होऊ न शकणारा दिवस नेहमीप्रमाणे पुन्हा प्रोसेस होतो.{ $break }या दिवसांना काही तास लागू शकतात; दोन टास्कदरम्यान आजचे काम आधी केले जाते.{ $break }पुढे जाण्यासाठी { $yes } सह पुन्हा चालवा
    }
}

journal.cli.reprocess.range.saved = { $days_quantity ->
    [one] { $segments_quantity ->
        [one] { $days } दिवसासाठी ({ $segments } भाग) सुरुवातीपासूनच्या विनंत्या सेव्ह केल्या{ $break }प्रगती स्थितीमध्ये दिसते; आजचे काम आधी चालते
       *[other] { $days } दिवसासाठी ({ $segments } भाग) सुरुवातीपासूनच्या विनंत्या सेव्ह केल्या{ $break }प्रगती स्थितीमध्ये दिसते; आजचे काम आधी चालते
    }
   *[other] { $segments_quantity ->
        [one] { $days } दिवसांसाठी ({ $segments } भाग) सुरुवातीपासूनच्या विनंत्या सेव्ह केल्या{ $break }प्रगती स्थितीमध्ये दिसते; आजचे काम आधी चालते
       *[other] { $days } दिवसांसाठी ({ $segments } भाग) सुरुवातीपासूनच्या विनंत्या सेव्ह केल्या{ $break }प्रगती स्थितीमध्ये दिसते; आजचे काम आधी चालते
    }
}

journal.cli.reprocess.record.invalid = चुकीच्या स्वरूपातील दैनंदिन युनिट नोंद: अवैध दैनंदिन युनिट ओळख

journal.cli.reprocess.record.io = I/O त्रुटी: { $cause }

journal.cli.reprocess.record.mismatch = चुकीच्या स्वरूपातील दैनंदिन युनिट नोंद: { $path } येथील नोंदीत ओळख जुळत नाही: अपेक्षित { $expected }, आढळले { $found }

journal.cli.reprocess.retry.accepted = हे दैनंदिन आउटपुट आधीच स्वीकारले आहे

journal.cli.reprocess.retry.disabled = दैनंदिन प्रोसेसिंग मॉड्यूल आता चालू नाही

journal.cli.reprocess.retry.invalid.day = पुन्हा प्रयत्न करण्याचा अवैध दिवस

journal.cli.reprocess.retry.invalid.unit = पुन्हा प्रयत्न करण्याचे अवैध युनिट

journal.cli.reprocess.retry.missing = दैनंदिन युनिट नाही

journal.cli.reprocess.retry.missing.evidence = रोखून ठेवलेला पुरावा नाही

journal.cli.reprocess.retry.no.longer.held = युनिट आता रोखून ठेवलेले नाही

journal.cli.reprocess.retry.not.daily = दैनंदिन काम नाही

journal.cli.reprocess.retry.state = सद्यस्थितीचे निराकरण केल्याशिवाय हे दैनंदिन युनिट पुन्हा चालवता येत नाही

journal.cli.reprocess.schedule.lookback = दैनंदिन वेळापत्रकातील मागे पाहण्याचा कालावधी { $range } च्या बाहेर आहे

journal.cli.reprocess.schema.missing = स्कीमा प्रॉम्प्ट पाथ नाही

journal.cli.reprocess.schema.name = स्कीमा फाइलचे नाव असणे आवश्यक आहे

journal.cli.reprocess.shape.invalid = { $path } साठी अवैध रचना

journal.cli.reprocess.shape.object = रचनेची सोबतची फाइल ऑब्जेक्ट नाही

journal.cli.reprocess.shape.written = लिहिलेली अवैध सोर्स रचना: { $path }

journal.cli.reprocess.source.json.object = { $path } हे { $encoding } ऑब्जेक्ट नाही

journal.cli.reprocess.source.line.error = { $path } ओळ { $line }: { $error }

journal.cli.reprocess.source.line.object = { $path } ओळ { $line } ऑब्जेक्ट नाही

journal.cli.reprocess.source.symlink = दैनंदिन सोर्स ही सिम्बॉलिक लिंक आहे: { $path }

journal.cli.reprocess.source.utf8 = { $encoding } नसलेला दैनंदिन सोर्स पाथ

journal.cli.reprocess.submitted.from.scratch = { $day } साठी पुन्हा प्रोसेस करण्याची विनंती (सुरुवातीपासून) पाठवली

journal.cli.reprocess.submitted.mark.updated = { $day } साठी पुन्हा प्रोसेस करण्याची विनंती (अपडेट म्हणून खूण) पाठवली

journal.cli.reprocess.submitted.process.now = { $day } साठी पुन्हा प्रोसेस करण्याची विनंती (आता प्रोसेस करा) पाठवली

journal.cli.reprocess.talent.overrides = { $path } मधून प्रोसेसिंग मॉड्यूल ओव्हरराइड वाचता आले नाहीत

journal.cli.reprocess.template.utf8 = { $encoding } नसलेले टेम्पलेट नाव

journal.cli.reprocess.through.order = { $through_flag } हे सुरुवातीच्या दिवशी किंवा त्यानंतरचे असायला हवे

journal.cli.reprocess.through.required = { $through_flag } साठी { $from_scratch_flag } आवश्यक आहे

journal.cli.reprocess.unit.failed = युनिट पुन्हा प्रोसेस करणे अयशस्वी: { $error }

journal.cli.reprocess.unit.saved = { $day } रोजी { $unit } साठी पुन्हा प्रयत्न करण्याची विनंती सेव्ह केली

journal.cli.reprocess.unreadable = { $day }  (वाचता आले नाही: { $error })

journal.cli.reprocess.usage.conflict = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: त्रुटी: { $option } आर्ग्युमेंट: { $previous } आर्ग्युमेंटसोबत वापरता येत नाही

journal.cli.reprocess.usage.missing.day = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: त्रुटी: पुढील आर्ग्युमेंट आवश्यक आहेत: { $positional }

journal.cli.reprocess.usage.missing.value = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: त्रुटी: { $option } आर्ग्युमेंट: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.reprocess.usage.requires = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: त्रुटी: { $option } आर्ग्युमेंट: { $required } आवश्यक आहे

journal.cli.reprocess.usage.unknown = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: त्रुटी: अज्ञात आर्ग्युमेंट: { $arguments }

journal.cli.reprocess.waiting = विनंती सेव्ह केली; ती प्रोसेस करण्यासाठी { $start_command } सह बॅकग्राउंड सर्व्हिस सुरू करा

journal.cli.schedule.cell.disabled = बंद

journal.cli.schedule.cell.invalid = अवैध

journal.cli.schedule.cell.midnight = मध्यरात्री

journal.cli.schedule.cell.never = कधीच नाही

journal.cli.schedule.cell.now = आता

journal.cli.schedule.config = कॉन्फिगरेशन: { $path }

journal.cli.schedule.empty = कोणतीही वेळापत्रके कॉन्फिगर केलेली नाहीत.{ $line_break }{ $line_break }येथे वेळापत्रके जोडा: { $path }

journal.cli.schedule.error.cmd.invalid = वेळापत्रक '{ $name }' मध्ये अवैध cmd आहे

journal.cli.schedule.error.config.malformed = { $path } येथील वेळापत्रक कॉन्फिगरेशन चुकीच्या स्वरूपात आहे

journal.cli.schedule.error.config.not.object = { $path } येथील वेळापत्रक कॉन्फिगरेशन JSON ऑब्जेक्ट असणे आवश्यक आहे

journal.cli.schedule.error.config.unreadable = { $path } येथील वेळापत्रक कॉन्फिगरेशन वाचता येत नाही

journal.cli.schedule.error.entry.invalid = वेळापत्रक '{ $name }' ही वैध नोंद नाही

journal.cli.schedule.error.state.malformed = { $path } येथील वेळापत्रक स्थिती चुकीच्या स्वरूपात आहे

journal.cli.schedule.error.state.not.object = { $path } येथील वेळापत्रक स्थिती JSON ऑब्जेक्ट असणे आवश्यक आहे

journal.cli.schedule.error.state.unreadable = { $path } येथील वेळापत्रक स्थिती वाचता येत नाही

journal.cli.schedule.header.cmd = CMD

journal.cli.schedule.header.every = कधी

journal.cli.schedule.header.last.run = शेवटची फेरी

journal.cli.schedule.header.name = नाव

journal.cli.schedule.header.next.due = पुढची वेळ

journal.cli.schedule.tag.disabled = [बंद]

journal.cli.schedule.weekly.friday = शुक्रवारी { $time }

journal.cli.schedule.weekly.monday = सोमवारी { $time }

journal.cli.schedule.weekly.saturday = शनिवारी { $time }

journal.cli.schedule.weekly.sunday = रविवारी { $time }

journal.cli.schedule.weekly.thursday = गुरुवारी { $time }

journal.cli.schedule.weekly.tuesday = मंगळवारी { $time }

journal.cli.schedule.weekly.wednesday = बुधवारी { $time }
