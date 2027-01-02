journal.cli.backup.config.canonical.recovery.characters = अधिकृत रिकव्हरी कीमध्ये अवैध { $Crockford } अक्षरे आहेत

journal.cli.backup.config.canonical.recovery.length = अधिकृत रिकव्हरी की नेमकी 64 अक्षरांची असली पाहिजे

journal.cli.backup.config.entropy = बॅकअप की तयार करता आली नाही.

journal.cli.backup.config.hosted.delete = तुमच्या एन्क्रिप्टेड बॅकअपचे सेव्ह केलेले तपशील हटवता आले नाहीत.

journal.cli.backup.config.hosted.read = तुमच्या एन्क्रिप्टेड बॅकअपचे सेव्ह केलेले तपशील वाचता आले नाहीत.

journal.cli.backup.config.hosted.write = तुमच्या एन्क्रिप्टेड बॅकअपचे तपशील सेव्ह करता आले नाहीत.

journal.cli.backup.config.invalid.destination.shape = बॅकअपचे ठिकाण एक { $JSON } ऑब्जेक्ट असले पाहिजे

journal.cli.backup.config.invalid.mode = बॅकअप मोड { $byo } किंवा { $operated } असला पाहिजे

journal.cli.backup.config.invalid.offload.bytes = बॅकअपमध्ये हलवण्याची बाइट मूल्ये धन पूर्णांक किंवा null असली पाहिजेत

journal.cli.backup.config.invalid.offload.enabled = बॅकअपमध्ये हलवणे चालू आहे की नाही हे बूलियन असले पाहिजे

journal.cli.backup.config.invalid.offload.shape = बॅकअपमध्ये हलवण्याच्या कॉन्फिगरेशनमध्ये { $enabled }, { $budget_bytes }, { $floor_bytes } असले पाहिजेत

journal.cli.backup.config.invalid.offload.status = बॅकअपमध्ये हलवण्याची स्थिती { $ok_value }, { $skipped_value }, { $stalled_value } किंवा { $error_value } असली पाहिजे

journal.cli.backup.config.invalid.restore.counters = बॅकअप रिस्टोअर मोजणीचे आकडे 0 किंवा त्याहून मोठे पूर्णांक असले पाहिजेत

journal.cli.backup.config.invalid.restore.scope = बॅकअप रिस्टोअरची व्याप्ती { $day_value }, { $all_value } किंवा { $journal_value } असली पाहिजे

journal.cli.backup.config.invalid.restore.status = बॅकअप रिस्टोअरची स्थिती { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value } किंवा { $error_value } असली पाहिजे

journal.cli.backup.config.invalid.retention.shape = बॅकअप ठेवण्याच्या कालावधीमध्ये { $hourly }, { $daily }, { $weekly }, { $monthly } असले पाहिजेत

journal.cli.backup.config.invalid.retention.value = बॅकअप ठेवण्याच्या कालावधीची मूल्ये 0 किंवा त्याहून मोठे पूर्णांक असली पाहिजेत

journal.cli.backup.config.invalid.verification.status = बॅकअप पडताळणीची स्थिती { $ok_value }, { $skipped_value } किंवा { $error_value } असली पाहिजे

journal.cli.backup.config.lock.timeout = { $seconds } सेकंदात { $path } साठी लॉक मिळवता आले नाही

journal.cli.backup.config.missing.credential = बॅकअप क्रेडेंशियल गहाळ आहे: { $key }

journal.cli.backup.config.recovery.parse = साफसफाईनंतर रिकव्हरी कीमध्ये नेमकी 64 { $Crockford } अक्षरे असली पाहिजेत

journal.cli.backup.config.stored.keys = बॅकअप की असल्यास त्या स्ट्रिंग असल्या पाहिजेत

journal.cli.backup.config.teardown.recovery.corrupt = तुमचा बॅकअप बंद करून हटवण्याची नोंद खराब झालेली किंवा अवैध आहे.

journal.cli.backup.config.teardown.recovery.delete = तुमचा बॅकअप बंद करून हटवण्याची नोंद हटवता आली नाही.

journal.cli.backup.config.teardown.recovery.read = तुमचा बॅकअप बंद करून हटवण्याची नोंद वाचता आली नाही.

journal.cli.backup.config.teardown.recovery.write = तुमचा बॅकअप बंद करून हटवण्याची नोंद सेव्ह करता आली नाही.

journal.cli.backup.config.unsupported.backend = या बॅकअप स्टोरेज प्रकाराला सपोर्ट नाही

journal.cli.backup.destination.backend.prefix = रिपॉझिटरीची सुरुवात { $backend }: ने झाली पाहिजे (उदाहरणार्थ { $example }).

journal.cli.backup.destination.hosted = तुमचे बॅकअप स्टोरेज { $company } चालवते, त्यामुळे येथे बदलण्यासारखे ठिकाण नाही. ते सेवा पोर्टलमध्ये व्यवस्थापित करा.

journal.cli.backup.destination.refused.access = तुमच्या स्टोरेजने ॲक्सेस नाकारला. बकेटचे नाव तपासा आणि ही क्रेडेंशियल तेथे वाचू, लिहू आणि हटवू शकतात याची खात्री करा. काहीही सेव्ह केले नाही.

journal.cli.backup.destination.refused.auth.failed = त्या ठिकाणाने क्रेडेंशियल नाकारली. काहीही सेव्ह केले नाही.

journal.cli.backup.destination.refused.backup.key.refused = तुमच्या स्टोरेजने ही क्रेडेंशियल स्वीकारली, पण तुमच्या जर्नलची स्वतःची की तेथील बॅकअप उघडू शकली नाही, त्यामुळे काहीही सेव्ह केले नाही. यासाठी मदत घ्या.

journal.cli.backup.destination.refused.bucket.not.found = ही क्रेडेंशियल त्या नावाचे बकेट उघडू शकत नाहीत. रिपॉझिटरीमधील बकेटचे नाव तपासा. काहीही सेव्ह केले नाही.

journal.cli.backup.destination.refused.locked = तेथील बॅकअप व्यस्त आहे. थोड्या वेळाने पुन्हा प्रयत्न करा. काहीही सेव्ह केले नाही.

journal.cli.backup.destination.refused.other = ते ठिकाण उघडता आले नाही. रिपॉझिटरी आणि क्रेडेंशियल तपासा, मग पुन्हा प्रयत्न करा. काहीही सेव्ह केले नाही.

journal.cli.backup.destination.refused.repo.missing = या क्रेडेंशियलने तेथे कोणताही बॅकअप सापडला नाही. काहीही सेव्ह केले नाही.

journal.cli.backup.destination.refused.repository.key.refused = तेथे आधीच एक बॅकअप आहे जो तुमची रिकव्हरी की उघडू शकत नाही. दुसरे ठिकाण निवडा. काहीही सेव्ह केले नाही.

journal.cli.backup.destination.refused.setup.cut.short = तेथे आधीचा सेटअप अर्धवट थांबला होता आणि तो पूर्ण करता येत नाही. तुमच्या बकेटमध्ये रिकामे फोल्डर वापरा. काहीही सेव्ह केले नाही.

journal.cli.backup.destination.refused.timeout = त्या ठिकाणाने वेळेत उत्तर दिले नाही. रिपॉझिटरी आणि क्रेडेंशियल तपासा, मग पुन्हा प्रयत्न करा. काहीही सेव्ह केले नाही.

journal.cli.backup.destination.setup.failed = तेथे बॅकअप सेट अप करता आला नाही ({ $reason }). काहीही सेव्ह केले नाही.

journal.cli.backup.destination.switch.confirm = बदलण्यासाठी { $confirm_new_repository_flag } सह पुन्हा चालवा.

journal.cli.backup.destination.switch.lead = ती वेगळी रिपॉझिटरी आहे. तुमचा आधीचा बॅकअप आहे तिथेच राहतो, त्याला हात लावला जाणार नाही, आणि तुमचे जर्नल त्यात बॅकअप घेणार नाही किंवा त्यातून रिस्टोअर करणार नाही.

journal.cli.backup.enable.complete = बॅकअप चालू केला.

journal.cli.backup.enable.complete.key = बॅकअप चालू केला. तुमची रिकव्हरी की:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = तुमची रिकव्हरी की (लिहून ठेवा, रिस्टोअर करण्याचा हा एकमेव मार्ग आहे):{ $line_break }{ $key_grid }{ $line_break }की पुन्हा पाइप करून पुष्टी करा: { $command_enable }

journal.cli.backup.enable.destination.required = आधी ठिकाण सेट करा: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = रिकव्हरी की जुळली नाही.

journal.cli.backup.enable.refused.access = तुमच्या स्टोरेजने ॲक्सेस नाकारला. बकेटचे नाव तपासा आणि ही क्रेडेंशियल तेथे वाचू, लिहू आणि हटवू शकतात याची खात्री करा. काहीही चालू केले नाही.

journal.cli.backup.enable.refused.auth.failed = त्या ठिकाणाने क्रेडेंशियल नाकारली. काहीही चालू केले नाही.

journal.cli.backup.enable.refused.bucket.not.found = ही क्रेडेंशियल त्या नावाचे बकेट उघडू शकत नाहीत. रिपॉझिटरीमधील बकेटचे नाव तपासा. काहीही चालू केले नाही.

journal.cli.backup.enable.refused.locked = तेथील बॅकअप व्यस्त आहे. थोड्या वेळाने पुन्हा प्रयत्न करा. काहीही चालू केले नाही.

journal.cli.backup.enable.refused.other = ते ठिकाण उघडता आले नाही. रिपॉझिटरी आणि क्रेडेंशियल तपासा, मग पुन्हा प्रयत्न करा. काहीही चालू केले नाही.

journal.cli.backup.enable.refused.repository.key.refused = तेथे आधीच एक बॅकअप आहे जो तुमची रिकव्हरी की उघडू शकत नाही. दुसरे ठिकाण निवडा. काहीही चालू केले नाही.

journal.cli.backup.enable.refused.setup.cut.short = तेथे आधीचा सेटअप अर्धवट थांबला होता आणि तो पूर्ण करता येत नाही. तुमच्या बकेटमध्ये रिकामे फोल्डर वापरा. काहीही चालू केले नाही.

journal.cli.backup.enable.refused.timeout = त्या ठिकाणाने वेळेत उत्तर दिले नाही. रिपॉझिटरी आणि क्रेडेंशियल तपासा, मग पुन्हा प्रयत्न करा. काहीही चालू केले नाही.

journal.cli.backup.enable.repository.missing = रिपॉझिटरी सापडली नाही; ती आधी तयार करा किंवा कॉन्फिगरेशनमध्ये { $recovery_setting } सेट करा.

journal.cli.backup.error = त्रुटी: { $message }

journal.cli.backup.existing.enable = बॅकअप अजूनही बंद आहे. तो बॅकअप वापरण्यासाठी { $command_enable } { $use_existing_backup_flag } चालवा.

journal.cli.backup.existing.lead = तेथे तुमच्या जर्नलचा बॅकअप आधीच आहे. तुम्ही तो वापरल्यास नवीन कॉपी त्यातल्या कॉपीमध्ये जोडल्या जातील. दुसऱ्या कॉम्प्युटरवरील तुमच्या जर्नलची कॉपीही तेथे बॅकअप घेत असल्यास दोन्ही कॉम्प्युटर एकच बॅकअप शेअर करतात: कोणत्याही एकावर बॅकअप बंद करून हटवल्यास तो दोन्हीसाठी हटवला जाईल.

journal.cli.backup.existing.switch = काहीही सेव्ह केले नाही. तो बॅकअप वापरण्यासाठी { $confirm_new_repository_flag } { $use_existing_backup_flag } सह पुन्हा चालवा.

journal.cli.backup.help.destination = वापर: { $syntax }

journal.cli.backup.help.offload = वापर: { $syntax }

journal.cli.backup.help.recovery.key = वापर: { $syntax }

journal.cli.backup.help.root = वापर: { $syntax }

journal.cli.backup.hosted.field = { $name } गहाळ आहे.

journal.cli.backup.init.code = रिपॉझिटरी तयार करता आली नाही ({ $code_field }{ $returncode }).

journal.cli.backup.init.failed = रिपॉझिटरी तयार करता आली नाही.

journal.cli.backup.init.retained = रिपॉझिटरी तयार करता आली नाही; शिल्लक राहिलेल्या क्रियेच्या स्थितीची तपासणी आवश्यक आहे.

journal.cli.backup.input.io = { $stdin_stream } I/O त्रुटी.

journal.cli.backup.input.json = { $stdin_stream } वर अवैध { $json_format }: { $error }

journal.cli.backup.input.limit = { $stdin_stream } विनंती { $json_format } इनपुट मर्यादेपेक्षा मोठी आहे.

journal.cli.backup.input.object = { $stdin_stream } वर { $json_format } ऑब्जेक्ट अपेक्षित आहे.

journal.cli.backup.offload.media.byte.overflow = मीडिया बाइट्सची एकूण संख्या मर्यादेबाहेर गेली

journal.cli.backup.offload.media.file.overflow = मीडिया फाइलची एकूण संख्या मर्यादेबाहेर गेली

journal.cli.backup.offload.preview.held = बॅकअपमध्ये हलवण्याचा फक्त वाचण्यासाठीचा प्रीव्ह्यू उपलब्ध नाही. कोणतेही हलवण्याचे काम सुरू झाले नाही.

journal.cli.backup.offload.restore.day.invalid = अवैध दिवस.

journal.cli.backup.offload.restore.day.or.all = दिवस किंवा { $all_flag } यापैकी एकच वापरा, दोन्ही नाही.

journal.cli.backup.offload.restore.day.required = दिवस किंवा { $all_flag } द्या.

journal.cli.backup.offload.restore.heading = बॅकअपमध्ये हलवलेल्या फाइलचे रिस्टोअर:

journal.cli.backup.offload.restore.reason.archive.unbound = काही फाइल कोणत्या बॅकअपमध्ये आहेत हे तुमचे जर्नल सांगू शकत नाही, त्यामुळे त्या रिस्टोअर केल्या नाहीत

journal.cli.backup.offload.restore.reason.auth.failed = तुमचे जर्नल वापरत असलेली की तुमचा बॅकअप उघडू शकली नाही

journal.cli.backup.offload.restore.reason.backup.not.ready = तुमचा बॅकअप सेट अप केलेला नाही, त्यामुळे बॅकअपमध्ये हलवलेल्या फाइल परत आणता येत नाहीत

journal.cli.backup.offload.restore.reason.destination.admission.failed = तुमच्या जर्नलला तुमचा बॅकअप उघडता आला नाही

journal.cli.backup.offload.restore.reason.failed = रिस्टोअर पूर्ण होण्याआधीच थांबले

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
    [one] तुमच्या बॅकअपमधून { $count } फाइल वाचता आली नाही
   *[other] तुमच्या बॅकअपमधून { $count } फाइल वाचता आल्या नाहीत
}

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = सेवा पोर्टलमध्ये एन्क्रिप्टेड बॅकअप चालू केलेला नाही, त्यामुळे रिस्टोअर थांबले

journal.cli.backup.offload.restore.reason.insufficient.free.space = फाइल परत आणण्यासाठी या कॉम्प्युटरवर पुरेशी मोकळी जागा नाही

journal.cli.backup.offload.restore.reason.ledger.degraded = तुमच्या बॅकअपमध्ये काय आहे याची काही नोंद वाचता आली नाही, त्यामुळे काय रिस्टोअर करायचे हे तुमचे जर्नल सांगू शकत नाही

journal.cli.backup.offload.restore.reason.legacy.read.failed = तुमच्या जर्नलच्या आधीच्या आवृत्तीने बॅकअपमध्ये हलवलेल्या मीडियाची बॅकअप कॉपी वाचता आली नाही, त्यामुळे ती रिस्टोअर केली नाही

journal.cli.backup.offload.restore.reason.legacy.review.held = तुमच्या जर्नलच्या आधीच्या आवृत्तीने बॅकअपमध्ये हलवलेला मीडिया तुमच्या बॅकअपशी ताडून पाहता आला नाही, त्यामुळे तो रिस्टोअर केला नाही

journal.cli.backup.offload.restore.reason.legacy.verification.failed = तुमच्या जर्नलच्या आधीच्या आवृत्तीने बॅकअपमध्ये हलवलेल्या मीडियाची बॅकअप कॉपी तिच्या नोंदीशी जुळली नाही, त्यामुळे ती रिस्टोअर केली नाही

journal.cli.backup.offload.restore.reason.locked = तुमचे जर्नल किंवा बॅकअप व्यस्त होता, त्यामुळे रिस्टोअर थांबले. काही मिनिटांनी पुन्हा प्रयत्न करा, आणि हे पुन्हा घडल्यास मदत घ्या

journal.cli.backup.offload.restore.reason.missing.file.after.restore = रिस्टोअरसोबत परत यायला हवी असलेली एक फाइल गहाळ आहे

journal.cli.backup.offload.restore.reason.nothing.to.restore = रिस्टोअर करण्यासाठी बॅकअपमध्ये हलवलेले काहीही नव्हते

journal.cli.backup.offload.restore.reason.rclone.unavailable = { $rclone_program } प्रोग्राम उपलब्ध नाही

journal.cli.backup.offload.restore.reason.repo.missing = तुमच्या जर्नलला त्याच्या ठिकाणी तुमचा बॅकअप सापडला नाही

journal.cli.backup.offload.restore.reason.restic.unavailable = { $restic_program } बॅकअप प्रोग्राम उपलब्ध नाही

journal.cli.backup.offload.restore.reason.restore.conflict = यापैकी किमान एका फाइलच्या जागी आधीच दुसरी फाइल आहे, त्यामुळे आधीची फाइल तशीच ठेवली आणि बॅकअप कॉपी रिस्टोअर केली नाही

journal.cli.backup.offload.restore.reason.restore.held = तुमचे जर्नल रिस्टोअर पुढे नेऊ शकले नाही

journal.cli.backup.offload.restore.reason.restore.not.published = या वेळी किमान एक फाइल तुमच्या जर्नलमध्ये परत ठेवता आली नाही आणि तिच्या जागी काहीही ठेवले नाही, त्यामुळे नंतर पुन्हा प्रयत्न करा

journal.cli.backup.offload.restore.reason.segment.identity = तुमचे जर्नल काही फाइल त्यांच्या एकाही रेकॉर्डिंगशी जुळवू शकले नाही, त्यामुळे त्या रिस्टोअर केल्या नाहीत

journal.cli.backup.offload.restore.reason.segment.missing = काही फाइल ज्या रेकॉर्डिंगच्या आहेत ते आता तुमच्या जर्नलमध्ये नाही, त्यामुळे त्या रिस्टोअर केल्या नाहीत

journal.cli.backup.offload.restore.reason.stream.marker.failed = फाइल रिस्टोअर झाल्या, पण त्यानंतर जर्नलच्या नोंदी अपडेट करता आल्या नाहीत

journal.cli.backup.offload.restore.reason.timeout = तुमच्या बॅकअपने उत्तर द्यायला खूप वेळ घेतला, त्यामुळे रिस्टोअर थांबले

journal.cli.backup.offload.restore.reason.unknown.code = कारणाशिवाय थांबले ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = रिस्टोअर केलेली एक फाइल तिच्या मूळ स्वरूपाशी जुळली नाही, त्यामुळे ती खराब झालेली असू शकते

journal.cli.backup.offload.restore.step.unreadable = तेच रिस्टोअर पुन्हा चालवा. त्यामुळेही सर्व परत न आल्यास मदत घ्या. सर्व परत येईपर्यंत तुमचा बॅकअप जसा आहे तसाच राहू द्या: तो बंद करू नका किंवा त्याचे ठिकाण बदलू नका. परत न आलेल्या गोष्टींची एकमेव कॉपी त्यात असू शकते.

journal.cli.backup.offload.restore.storage.elsewhere = तुमच्या जर्नलने { $dates } मधील काही रेकॉर्डिंग आधीच्या स्टोरेजवर बॅकअप केली आहेत. ते स्टोरेज ठेवा. तुम्ही त्यावर परत जाऊ शकत असल्यास, तिथे ती रेकॉर्डिंग रिस्टोअर करून पाहू शकता.

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
    [one] तुमच्या जर्नलने { $days } दिवसातील काही रेकॉर्डिंग आधीच्या स्टोरेजवर बॅकअप केली आहेत. ते स्टोरेज ठेवा. तुम्ही त्यावर परत जाऊ शकत असल्यास, तिथे ती रेकॉर्डिंग रिस्टोअर करून पाहू शकता.
   *[other] तुमच्या जर्नलने { $days } वेगवेगळ्या दिवसांतील काही रेकॉर्डिंग आधीच्या स्टोरेजवर बॅकअप केली आहेत. ते स्टोरेज ठेवा. तुम्ही त्यावर परत जाऊ शकत असल्यास, तिथे ती रेकॉर्डिंग रिस्टोअर करून पाहू शकता.
}

journal.cli.backup.offload.restore.storage.skipped = तुमच्या जर्नलने आधीच्या स्टोरेजवर बॅकअप केलेली काही रेकॉर्डिंग परत आली नाहीत.

journal.cli.backup.offload.restore.storage.unknown = तुमचे जर्नल { $dates } मधील काही रेकॉर्डिंग कोणत्या बॅकअपमध्ये आहेत हे सांगू शकत नाही. कळेपर्यंत कोणतेही आधीचे बॅकअप स्टोरेज ठेवा.

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
    [one] तुमचे जर्नल { $days } दिवसातील काही रेकॉर्डिंग कोणत्या बॅकअपमध्ये आहेत हे सांगू शकत नाही. कळेपर्यंत कोणतेही आधीचे बॅकअप स्टोरेज ठेवा.
   *[other] तुमचे जर्नल { $days } वेगवेगळ्या दिवसांतील काही रेकॉर्डिंग कोणत्या बॅकअपमध्ये आहेत हे सांगू शकत नाही. कळेपर्यंत कोणतेही आधीचे बॅकअप स्टोरेज ठेवा.
}

journal.cli.backup.offload.restore.unfinished = रिस्टोअर नीट पूर्ण झाले नाही, त्यामुळे नंतर पुन्हा प्रयत्न करा.

journal.cli.backup.offload.status.heading = बॅकअपमध्ये हलवणे:

journal.cli.backup.offload.status.invalid = बॅकअपमध्ये हलवण्याची अवैध स्थिती.

journal.cli.backup.offload.status.overflow = मीडिया स्थितीची एकूण संख्या मर्यादेबाहेर गेली

journal.cli.backup.offload.use.installed = इंस्टॉल केलेल्या { $program } कमांडसह `{ $command_offload_run }` चालवा.

journal.cli.backup.output.json = { $json_format } आउटपुट तयार करता आले नाही.

journal.cli.backup.pause.already = बॅकअप आधीच पॉज केला आहे.

journal.cli.backup.pause.complete = बॅकअप पॉज केला. तो पुन्हा सुरू करण्यासाठी `{ $command_resume }` चालवा.

journal.cli.backup.pause.off = बॅकअप बंद आहे, त्यामुळे पॉज करण्यासाठी काहीही नाही.

journal.cli.backup.paused = बॅकअप पॉज केला आहे, त्यामुळे काहीही चालले नाही. तो पुन्हा सुरू करण्यासाठी `{ $resume }` चालवा.

journal.cli.backup.payload.backend = स्टोरेजचा प्रकार गहाळ आहे.

journal.cli.backup.payload.credential = क्रेडेंशियल गहाळ आहे: { $key }.

journal.cli.backup.payload.credentials = क्रेडेंशियल गहाळ आहेत.

journal.cli.backup.payload.recovery.key = { $key_field } गहाळ आहे.

journal.cli.backup.payload.repository = रिपॉझिटरी गहाळ आहे.

journal.cli.backup.payload.unsupported = या स्टोरेज प्रकाराला सपोर्ट नाही.

journal.cli.backup.prune.busy = बॅकअपची तपासणी किंवा दुसरी साफसफाई सुरू आहे, त्यामुळे हे चालले नाही. नंतर पुन्हा प्रयत्न करा.

journal.cli.backup.prune.complete = जुने बॅकअप काढून टाकण्याचे काम पूर्ण झाले.

journal.cli.backup.prune.damaged = तपासणीत तुमच्या बॅकअपमध्ये नुकसान आढळले आहे, त्यामुळे साफसफाई थांबवली आहे. यासाठी मदत घ्या आणि तोपर्यंत बॅकअप जसा आहे तसाच राहू द्या: तो बंद करू नका किंवा त्याचे ठिकाण बदलू नका.

journal.cli.backup.prune.detail.failure.rclone.unavailable = जुने बॅकअप काढून टाकता आले नाहीत: { $rclone_program } प्रोग्राम उपलब्ध नाही. { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = जुने बॅकअप काढून टाकता आले नाहीत: { $restic_program } बॅकअप प्रोग्राम उपलब्ध नाही. { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = जुने बॅकअप काढून टाकता आले नाहीत: त्या ठिकाणाने या लेखनासाठी परवानगी नाकारली.

journal.cli.backup.prune.failure.auth.failed = जुने बॅकअप काढून टाकता आले नाहीत: बॅकअप कीने ते ठिकाण उघडता आले नाही.

journal.cli.backup.prune.failure.binding.invalid = जुने बॅकअप काढून टाकता आले नाहीत: तुमच्या जर्नलची एन्क्रिप्टेड बॅकअपशी जोडणी नाकारली गेली.

journal.cli.backup.prune.failure.binding.superseded = जुने बॅकअप काढून टाकता आले नाहीत: तुमच्या जर्नलच्या दुसऱ्या कॉपीने एन्क्रिप्टेड बॅकअपची जबाबदारी घेतली.

journal.cli.backup.prune.failure.broker.error = जुने बॅकअप काढून टाकता आले नाहीत: { $company } चालवत असलेली बॅकअप सेवा ही विनंती पूर्ण करू शकली नाही.

journal.cli.backup.prune.failure.broker.unreachable = जुने बॅकअप काढून टाकता आले नाहीत: { $company } चालवत असलेल्या बॅकअप सेवेशी संपर्क झाला नाही.

journal.cli.backup.prune.failure.bucket.not.found = जुने बॅकअप काढून टाकता आले नाहीत: तुमची क्रेडेंशियल रिपॉझिटरीमध्ये दिलेले बकेट उघडू शकत नाहीत.

journal.cli.backup.prune.failure.failed = जुने बॅकअप काढून टाकता आले नाहीत: त्रुटीमुळे ते थांबले.

journal.cli.backup.prune.failure.journal.path.unresolved = जुने बॅकअप काढून टाकता आले नाहीत: तुमचे जर्नल सापडले नाही.

journal.cli.backup.prune.failure.locked = जुने बॅकअप काढून टाकता आले नाहीत: त्या ठिकाणचा बॅकअप लॉक आहे, सहसा अजून सुरू असलेल्या किंवा मध्येच थांबलेल्या फेरीमुळे.

journal.cli.backup.prune.failure.not.turned.on.in.portal = जुने बॅकअप काढून टाकता आले नाहीत: सेवा पोर्टलमध्ये एन्क्रिप्टेड बॅकअप चालू केलेला नाही.

journal.cli.backup.prune.failure.rclone.unavailable = जुने बॅकअप काढून टाकता आले नाहीत: { $rclone_program } प्रोग्राम उपलब्ध नाही.

journal.cli.backup.prune.failure.repo.exists = जुने बॅकअप काढून टाकता आले नाहीत: तेथे आधीच बॅकअप आहे.

journal.cli.backup.prune.failure.repo.missing = जुने बॅकअप काढून टाकता आले नाहीत: तुमच्या बॅकअपचे ठिकाण सापडले नाही.

journal.cli.backup.prune.failure.repository.unsupported = जुने बॅकअप काढून टाकता आले नाहीत: तुमच्या बॅकअप सेटिंग्जमधील रिपॉझिटरी तिच्या स्टोरेजच्या प्रकारानुसार { $s3_backend } किंवा { $b2_backend } ने सुरू होत नाही.

journal.cli.backup.prune.failure.restic.unavailable = जुने बॅकअप काढून टाकता आले नाहीत: { $restic_program } बॅकअप प्रोग्राम उपलब्ध नाही.

journal.cli.backup.prune.failure.timeout = जुने बॅकअप काढून टाकता आले नाहीत: याला खूप वेळ लागला आणि ते थांबले.

journal.cli.backup.prune.failure.unknown.code = जुने बॅकअप काढून टाकता आले नाहीत: कारणाशिवाय थांबले ({ $code }).

journal.cli.backup.prune.failure.unreachable = जुने बॅकअप काढून टाकता आले नाहीत: त्या ठिकाणाशी संपर्क झाला नाही.

journal.cli.backup.prune.skipped = जुने बॅकअप काढून टाकणे वगळले (चालू नाही किंवा कॉन्फिगर केलेले नाही).

journal.cli.backup.recovery.key.missing = कोणतीही रिकव्हरी की सेट केलेली नाही.

journal.cli.backup.restore.already.set.up = रिस्टोअर सुरू करता आले नाही: तुमचे जर्नल आधीच सेट अप केलेले आहे, त्यामुळे त्यावर रिस्टोअर करता येत नाही. बॅकअप वापरण्यासाठी नवीन जर्नल सुरू करा आणि सेटअपदरम्यान रिस्टोअर निवडा.

journal.cli.backup.restore.begun.backup.not.found = रिस्टोअर अयशस्वी झाले: आधीचे रिस्टोअर अर्धवट थांबले होते आणि ते ज्या बॅकअपची कॉपी करत होते तो तुम्ही दिलेल्या स्टोरेजवर नाही. तुम्ही पहिल्यांदा स्टोरेजचे तपशील दिले असल्यास तेच तपशील द्या. दिले नसल्यास `solstone journal recovery retry` चालवा. किंवा नवीन जर्नल सुरू करा आणि सेटअपदरम्यान रिस्टोअर निवडा.

journal.cli.backup.restore.complete = रिस्टोअर पूर्ण झाले: { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }.

journal.cli.backup.restore.degraded.integrity.failed = रिस्टोअर समस्येसह पूर्ण झाले: { $counters }; बॅकअप अखंडता तपासणीत अयशस्वी झाला आणि तो खराब झालेला असू शकतो, त्यामुळे तुमचे जर्नल या बॅकअपवर सेट केलेले नाही ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.integrity.unverified = रिस्टोअर समस्येसह पूर्ण झाले: { $counters }; नंतरच्या तपासणीत बॅकअप शाबूत असल्याची खात्री करता आली नाही, त्यामुळे तुमचे जर्नल या बॅकअपवर सेट केलेले नाही ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.other = रिस्टोअर समस्येसह पूर्ण झाले: { $counters }; अपुऱ्या पुराव्यासह रिस्टोअर पूर्ण झाले ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.restore.summary.missing = रिस्टोअर समस्येसह पूर्ण झाले: { $counters }; रिस्टोअरचा सारांश गहाळ होता किंवा चुकीच्या स्वरूपात होता ({ $reason_field }{ $code }).

journal.cli.backup.restore.failed.counters = रिस्टोअर अयशस्वी झाले: { $counters }.

journal.cli.backup.restore.failure.access = रिस्टोअर अयशस्वी झाले: या क्रेडेंशियलसह त्या ठिकाणाने ॲक्सेस नाकारला; { $counters }.

journal.cli.backup.restore.failure.auth.failed = रिस्टोअर अयशस्वी झाले: दिलेली रिकव्हरी की हा बॅकअप उघडत नाही; { $counters }.

journal.cli.backup.restore.failure.body.rebuild.failed = रिस्टोअर अयशस्वी झाले: रिस्टोअर केलेल्या फाइलवरून तुमचे जर्नल पुन्हा तयार करता आले नाही; { $counters }.

journal.cli.backup.restore.failure.bucket.not.found = रिस्टोअर अयशस्वी झाले: ही क्रेडेंशियल रिपॉझिटरीमध्ये दिलेले बकेट उघडू शकत नाहीत; { $counters }.

journal.cli.backup.restore.failure.credentials.refused = रिस्टोअर अयशस्वी झाले: त्या ठिकाणाने क्रेडेंशियल नाकारली; { $counters }.

journal.cli.backup.restore.failure.destination.admission.failed = रिस्टोअर अयशस्वी झाले: बॅकअपच्या ठिकाणाशी संपर्क झाला नाही; { $counters }.

journal.cli.backup.restore.failure.destination.invalid = रिस्टोअर अयशस्वी झाले: बॅकअपचे ठिकाण वैध नाही; { $counters }.

journal.cli.backup.restore.failure.destination.publish.failed = रिस्टोअर अयशस्वी झाले: रिस्टोअर केलेले जर्नल त्याच्या ठिकाणी सेव्ह करता आले नाही; { $counters }.

journal.cli.backup.restore.failure.full.scan.failed = रिस्टोअर अयशस्वी झाले: रिस्टोअर केलेल्या जर्नलचे पूर्ण स्कॅन अयशस्वी झाले; { $counters }.

journal.cli.backup.restore.failure.insufficient.free.space = रिस्टोअर अयशस्वी झाले: या रिस्टोअरसाठी पुरेशी मोकळी जागा नाही, त्यामुळे काहीही बदलले नाही; { $counters }.

journal.cli.backup.restore.failure.integrity.check.io.failed = रिस्टोअर अयशस्वी झाले: रिस्टोअर केलेल्या फाइल तपासता आल्या नाहीत; { $counters }.

journal.cli.backup.restore.failure.integrity.failed = रिस्टोअर अयशस्वी झाले: बॅकअप अखंडता तपासणीत अयशस्वी झाला आणि तो खराब झालेला असू शकतो, त्यामुळे तुमचे जर्नल या बॅकअपवर सेट केलेले नाही; { $counters }.

journal.cli.backup.restore.failure.integrity.unverified = रिस्टोअर अयशस्वी झाले: नंतरच्या तपासणीत बॅकअप शाबूत असल्याची खात्री करता आली नाही, त्यामुळे तुमचे जर्नल अजून वापरण्यासाठी तयार नाही; { $counters }. तेच रिस्टोअर पुन्हा चालवा, किंवा त्याऐवजी नवीन जर्नल सुरू करा.

journal.cli.backup.restore.failure.invalid.key = रिस्टोअर अयशस्वी झाले: दिलेली रिकव्हरी की या बॅकअपशी जुळत नाही; { $counters }.

journal.cli.backup.restore.failure.journal.already.set.up = रिस्टोअर अयशस्वी झाले: तुमचे जर्नल आधीच सेट अप केलेले आहे, त्यामुळे त्यावर रिस्टोअर करता येत नाही. बॅकअप वापरण्यासाठी नवीन जर्नल सुरू करा आणि सेटअपदरम्यान रिस्टोअर निवडा; { $counters }.

journal.cli.backup.restore.failure.journal.snapshot.not.found = रिस्टोअर अयशस्वी झाले: तुमच्या जर्नलचा कोणताही बॅकअप सापडला नाही; { $counters }.

journal.cli.backup.restore.failure.locked = रिस्टोअर अयशस्वी झाले: त्या ठिकाणचा बॅकअप व्यस्त आहे; { $counters }.

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = रिस्टोअर अयशस्वी झाले: रिकव्हरीची पुष्टी सेव्ह करता आली नाही; { $counters }.

journal.cli.backup.restore.failure.recovery.key.publish.failed = रिस्टोअर अयशस्वी झाले: रिकव्हरी की सेव्ह करता आली नाही; { $counters }.

journal.cli.backup.restore.failure.repo.missing = रिस्टोअर अयशस्वी झाले: त्या ठिकाणी बॅकअप नाही; { $counters }.

journal.cli.backup.restore.failure.restic.unavailable = रिस्टोअर अयशस्वी झाले: { $restic_program } बॅकअप प्रोग्राम उपलब्ध नाही; { $counters }.

journal.cli.backup.restore.failure.restore.failed = रिस्टोअर अयशस्वी झाले: रिस्टोअर पूर्ण झाले नाही; { $counters }.

journal.cli.backup.restore.failure.restore.io.failed = रिस्टोअर अयशस्वी झाले: रिस्टोअरदरम्यान फाइल लिहिता आल्या नाहीत; { $counters }.

journal.cli.backup.restore.failure.restore.record.failed = रिस्टोअर अयशस्वी झाले: रिस्टोअरच्या निकालाची नोंद ठेवता आली नाही; { $counters }.

journal.cli.backup.restore.failure.restore.summary.missing = रिस्टोअर अयशस्वी झाले: रिस्टोअर पूर्ण झाले पण त्याचा सारांश गहाळ आहे; { $counters }.

journal.cli.backup.restore.failure.snapshot.catalog.invalid = रिस्टोअर अयशस्वी झाले: बॅकअपची सूची अवैध आहे; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.failed = रिस्टोअर अयशस्वी झाले: बॅकअपची सूची मिळवता आली नाही; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.io.failed = रिस्टोअर अयशस्वी झाले: बॅकअपची सूची वाचता आली नाही; { $counters }.

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = रिस्टोअर अयशस्वी झाले: एकापेक्षा जास्त बॅकअप जुळले आणि कोणताही आपोआप निवडता आला नाही; { $counters }.

journal.cli.backup.restore.failure.timeout = रिस्टोअर अयशस्वी झाले: याला खूप वेळ लागला आणि ते थांबले; { $counters }.

journal.cli.backup.restore.failure.unknown.code = रिस्टोअर अयशस्वी झाले: कारणाशिवाय थांबले ({ $code }); { $counters }.

journal.cli.backup.restore.hosted.choose.ambiguous = '{ $snapshot }' स्नॅपशॉट एकापेक्षा जास्त बॅकअपशी जुळला आणि रिस्टोअरसाठी निवडता येत नाही.

journal.cli.backup.restore.hosted.choose.cancelled = बॅकअप निवडण्याआधीच रिस्टोअर रद्द केले.

journal.cli.backup.restore.hosted.choose.empty = या रिस्टोअरसाठी कोणतेही बॅकअप सापडले नाहीत.

journal.cli.backup.restore.hosted.choose.heading = उपलब्ध बॅकअप:

journal.cli.backup.restore.hosted.choose.invalid = सूचीतील क्रमांक, स्नॅपशॉट ID किंवा रद्द करण्यासाठी { $quit } टाका.

journal.cli.backup.restore.hosted.choose.missing = '{ $snapshot }' स्नॅपशॉटसाठी कोणताही जुळणारा बॅकअप सापडला नाही.

journal.cli.backup.restore.hosted.choose.noninteractive = अनेक बॅकअप उपलब्ध आहेत. एक निवडण्यासाठी { $flag } सह पुन्हा चालवा.

journal.cli.backup.restore.hosted.choose.prompt = बॅकअप क्रमांक किंवा स्नॅपशॉट ID टाका (किंवा रद्द करण्यासाठी { $quit }):

journal.cli.backup.restore.hosted.done = रिस्टोअर पूर्ण झाले.

journal.cli.backup.restore.hosted.done.snapshot = { $snapshot } हा बॅकअप रिस्टोअर केला.

journal.cli.backup.restore.hosted.error.capability = तुमचे जर्नल रिस्टोअर सेशन सुरू करू शकले नाही.

journal.cli.backup.restore.hosted.error.degraded = रिस्टोअर समस्येसह पूर्ण झाले आणि लक्ष देण्याची गरज आहे.

journal.cli.backup.restore.hosted.error.failed = रिस्टोअर अयशस्वी झाले.

journal.cli.backup.restore.hosted.error.operation.missing = पूर्ण होण्याआधीच रिस्टोअरने स्थिती कळवणे थांबवले.

journal.cli.backup.restore.hosted.error.portal.url = तुमच्या जर्नलने असुरक्षित किंवा गहाळ मंजुरी URL दिली.

journal.cli.backup.restore.hosted.error.recovery.mismatch = मागितलेला स्नॅपशॉट किंवा subtree बाकी रिकव्हरीशी जुळत नाही ({ $snapshot }, { $subtree }).

journal.cli.backup.restore.hosted.error.recovery.not.hosted = तुमचे जर्नल तुमच्या स्वतःच्या स्टोरेजमधून रिकव्हर करताना पॉज केले आहे, { $company } चालवत असलेल्या एन्क्रिप्टेड बॅकअपमधून नाही. त्याऐवजी { $cmd } चालवा.

journal.cli.backup.restore.hosted.error.recovery.state = तुमचे जर्नल रिकव्हरीमध्ये पॉज केले आहे ({ $state }) आणि सध्या { $company } चालवत असलेला एन्क्रिप्टेड बॅकअप रिस्टोअर करणे सुरू करू शकत नाही. ते तपासण्यासाठी { $cmd } चालवा.

journal.cli.backup.restore.hosted.error.refused = रिस्टोअर नाकारले गेले.

journal.cli.backup.restore.hosted.error.subscription = एन्क्रिप्टेड बॅकअप अजून चालू नाही. सेवा पोर्टलमध्ये तो चालू करणे पूर्ण करा, मग पुन्हा रिस्टोअर करून पहा.

journal.cli.backup.restore.hosted.error.timeout = रिस्टोअर मंजुरीची वाट पाहण्याची वेळ संपली.

journal.cli.backup.restore.hosted.help = वापर: { $cmd }{ $line_break }{ $line_break }सुरू असलेल्या जर्नलच्या लोकल कनेक्शनवरून सेटअप किंवा पॉज केलेल्या रिकव्हरीदरम्यान { $company } चालवत असलेला एन्क्रिप्टेड बॅकअप रिस्टोअर करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }  { $flag_file }  रिकव्हरी की फाइलमधून वाचा{ $line_break }  { $flag_stdin }        स्टँडर्ड इनपुटमधून रिकव्हरी की वाचा{ $line_break }  { $flag_snap }           रिस्टोअर करायचा स्नॅपशॉट ID (किंवा रिकव्हरीत पडताळण्यासाठी){ $line_break }  { $flag_sub }       अपेक्षित subtree पडताळा{ $line_break }  { $flag_wait }       सेवा पोर्टल मंजुरीसाठी थांबायचे सेकंद (डीफॉल्ट 900){ $line_break }  { $flag_poll }      स्थिती तपासण्यांमधील सेकंद (डीफॉल्ट 2){ $line_break }  { $flag_no_qr }                     टर्मिनल QR कोड प्रिंट करणे वगळा{ $line_break }  { $flag_ascii }                  साध्या ASCII ने टर्मिनल QR कोड काढा{ $line_break }  { $flag_json }                      एक JSON निकाल प्रिंट करा (मंजुरी लिंक stderr वर जाते)

journal.cli.backup.restore.hosted.portal = सेवा पोर्टलमध्ये रिस्टोअरला मंजुरी द्या (कोणताही ब्राउझर): { $url }

journal.cli.backup.restore.hosted.prompt.key = रिकव्हरी की:

journal.cli.backup.restore.hosted.usage.missing.value = { $flag } साठी मूल्य दिलेले नाही.

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } हा धन पूर्णांक सेकंदांमध्ये असला पाहिजे.

journal.cli.backup.restore.hosted.usage.unknown = { $cmd } साठी अज्ञात पर्याय किंवा आर्ग्युमेंट: { $arg }

journal.cli.backup.restore.hosted.waiting = सेवा पोर्टलमधील मंजुरीची प्रतीक्षा करत आहे…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: रिस्टोअर केलेल्या फाइलवरून तुमचे जर्नल पुन्हा तयार करता आले नाही.

journal.cli.backup.restore.recording.failure.destination.admission.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: बॅकअपच्या ठिकाणाशी संपर्क झाला नाही.

journal.cli.backup.restore.recording.failure.destination.invalid = निकालाची नोंद ठेवणेही अयशस्वी झाले: बॅकअपचे ठिकाण वैध नाही.

journal.cli.backup.restore.recording.failure.destination.publish.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: रिस्टोअर केलेले जर्नल त्याच्या ठिकाणी सेव्ह करता आले नाही.

journal.cli.backup.restore.recording.failure.full.scan.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: रिस्टोअर केलेल्या जर्नलचे पूर्ण स्कॅन अयशस्वी झाले.

journal.cli.backup.restore.recording.failure.insufficient.free.space = निकालाची नोंद ठेवणेही अयशस्वी झाले: या रिस्टोअरसाठी पुरेशी मोकळी जागा नाही, त्यामुळे काहीही बदलले नाही.

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: रिस्टोअर केलेल्या फाइल तपासता आल्या नाहीत.

journal.cli.backup.restore.recording.failure.integrity.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: बॅकअप अखंडता तपासणीत अयशस्वी झाला आणि तो खराब झालेला असू शकतो, त्यामुळे तुमचे जर्नल या बॅकअपवर सेट केलेले नाही.

journal.cli.backup.restore.recording.failure.integrity.unverified = निकालाची नोंद ठेवणेही अयशस्वी झाले: नंतरच्या तपासणीत बॅकअप शाबूत असल्याची खात्री करता आली नाही, त्यामुळे तुमचे जर्नल अजून वापरण्यासाठी तयार नाही.

journal.cli.backup.restore.recording.failure.invalid.key = निकालाची नोंद ठेवणेही अयशस्वी झाले: दिलेली रिकव्हरी की या बॅकअपशी जुळत नाही.

journal.cli.backup.restore.recording.failure.journal.already.set.up = निकालाची नोंद ठेवणेही अयशस्वी झाले: तुमचे जर्नल आधीच सेट अप केलेले आहे, त्यामुळे त्यावर रिस्टोअर करता येत नाही. बॅकअप वापरण्यासाठी नवीन जर्नल सुरू करा आणि सेटअपदरम्यान रिस्टोअर निवडा.

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = निकालाची नोंद ठेवणेही अयशस्वी झाले: तुमच्या जर्नलचा कोणताही बॅकअप सापडला नाही.

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: रिकव्हरीची पुष्टी सेव्ह करता आली नाही.

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: रिकव्हरी की सेव्ह करता आली नाही.

journal.cli.backup.restore.recording.failure.restic.unavailable = निकालाची नोंद ठेवणेही अयशस्वी झाले: { $restic_program } बॅकअप प्रोग्राम उपलब्ध नाही.

journal.cli.backup.restore.recording.failure.restore.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: रिस्टोअर पूर्ण झाले नाही.

journal.cli.backup.restore.recording.failure.restore.io.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: रिस्टोअरदरम्यान फाइल लिहिता आल्या नाहीत.

journal.cli.backup.restore.recording.failure.restore.record.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: रिस्टोअरच्या निकालाची नोंद ठेवता आली नाही.

journal.cli.backup.restore.recording.failure.restore.summary.missing = निकालाची नोंद ठेवणेही अयशस्वी झाले: रिस्टोअर पूर्ण झाले पण त्याचा सारांश गहाळ आहे.

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = निकालाची नोंद ठेवणेही अयशस्वी झाले: बॅकअपची सूची अवैध आहे.

journal.cli.backup.restore.recording.failure.snapshot.list.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: बॅकअपची सूची मिळवता आली नाही.

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = निकालाची नोंद ठेवणेही अयशस्वी झाले: बॅकअपची सूची वाचता आली नाही.

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = निकालाची नोंद ठेवणेही अयशस्वी झाले: एकापेक्षा जास्त बॅकअप जुळले आणि कोणताही आपोआप निवडता आला नाही.

journal.cli.backup.restore.recording.failure.unknown.code = निकालाची नोंद ठेवणेही अयशस्वी झाले: कारणाशिवाय थांबले ({ $code }).

journal.cli.backup.restore.unrecorded = रिस्टोअर पूर्ण झाले, पण निकालाची नोंद ठेवता आली नाही: { $counters } ({ $reason_field }{ $restore_record }).

journal.cli.backup.resume.complete = बॅकअप पुन्हा सुरू झाला. पुढचा बॅकअप त्याच्या नेहमीच्या वेळापत्रकानुसार होईल.

journal.cli.backup.resume.not.paused = बॅकअप पॉज केलेला नाही.

journal.cli.backup.rotation.failed = की बदलता आली नाही: अयशस्वी.

journal.cli.backup.rotation.failure.access = की बदलता आली नाही: त्या ठिकाणाने या लेखनासाठी परवानगी नाकारली.

journal.cli.backup.rotation.failure.auth.failed = की बदलता आली नाही: बॅकअप कीने ते ठिकाण उघडता आले नाही.

journal.cli.backup.rotation.failure.backup.setup.changed = नवीन रिकव्हरी कीवर बदलण्याचे काम पूर्ण होण्याआधी तुमच्या बॅकअपचा सेटअप बदलला, त्यामुळे की पुन्हा बदलून ते पूर्ण करता येत नाही. `{ $command_show }` चालवा आणि नवीन की सेव्ह करा, आणि जुनी कीही ठेवा. मग मदत घ्या.

journal.cli.backup.rotation.failure.binding.invalid = की बदलता आली नाही: तुमच्या जर्नलची एन्क्रिप्टेड बॅकअपशी जोडणी नाकारली गेली.

journal.cli.backup.rotation.failure.binding.superseded = की बदलता आली नाही: तुमच्या जर्नलच्या दुसऱ्या कॉपीने एन्क्रिप्टेड बॅकअपची जबाबदारी घेतली.

journal.cli.backup.rotation.failure.broker.error = की बदलता आली नाही: { $company } चालवत असलेली बॅकअप सेवा ही विनंती पूर्ण करू शकली नाही.

journal.cli.backup.rotation.failure.broker.unreachable = की बदलता आली नाही: { $company } चालवत असलेल्या बॅकअप सेवेशी संपर्क झाला नाही.

journal.cli.backup.rotation.failure.bucket.not.found = की बदलता आली नाही: तुमची क्रेडेंशियल रिपॉझिटरीमध्ये दिलेले बकेट उघडू शकत नाहीत.

journal.cli.backup.rotation.failure.credentials.refused = की बदलता आली नाही: त्या ठिकाणाने क्रेडेंशियल नाकारली.

journal.cli.backup.rotation.failure.failed = की बदलता आली नाही: त्रुटीमुळे ते थांबले.

journal.cli.backup.rotation.failure.journal.busy = तुमच्या जर्नलमधील दुसरा बदल अजून सुरू आहे. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.cli.backup.rotation.failure.journal.path.unresolved = की बदलता आली नाही: तुमचे जर्नल सापडले नाही.

journal.cli.backup.rotation.failure.locked = की बदलता आली नाही: त्या ठिकाणचा बॅकअप लॉक आहे, सहसा अजून सुरू असलेल्या किंवा मध्येच थांबलेल्या फेरीमुळे.

journal.cli.backup.rotation.failure.not.turned.on.in.portal = की बदलता आली नाही: सेवा पोर्टलमध्ये एन्क्रिप्टेड बॅकअप चालू केलेला नाही.

journal.cli.backup.rotation.failure.pds.recovery.bound = तुमची रिकव्हरी की बदलता येत नाही, कारण तुमच्या जर्नलचा वैयक्तिक डेटा सर्व्हर त्यावर अवलंबून आहे.

journal.cli.backup.rotation.failure.rclone.unavailable = की बदलता आली नाही: { $rclone_program } प्रोग्राम उपलब्ध नाही.

journal.cli.backup.rotation.failure.recovery.key.refused = तुमच्या जर्नलकडे असलेली रिकव्हरी की हा बॅकअप उघडत नाही, त्यामुळे येथे की बदलता येत नाही. यासाठी मदत घ्या.

journal.cli.backup.rotation.failure.repo.exists = की बदलता आली नाही: तेथे आधीच बॅकअप आहे.

journal.cli.backup.rotation.failure.repo.missing = की बदलता आली नाही: तुमच्या बॅकअपचे ठिकाण सापडले नाही.

journal.cli.backup.rotation.failure.repository.unsupported = की बदलता आली नाही: तुमच्या बॅकअप सेटिंग्जमधील रिपॉझिटरी तिच्या स्टोरेजच्या प्रकारानुसार { $s3_backend } किंवा { $b2_backend } ने सुरू होत नाही.

journal.cli.backup.rotation.failure.restic.unavailable = की बदलता आली नाही: { $restic_program } बॅकअप प्रोग्राम उपलब्ध नाही.

journal.cli.backup.rotation.failure.timeout = की बदलता आली नाही: याला खूप वेळ लागला आणि ते थांबले.

journal.cli.backup.rotation.failure.unknown.code = की बदलता आली नाही: कारणाशिवाय थांबले ({ $code }).

journal.cli.backup.rotation.failure.unreachable = की बदलता आली नाही: त्या ठिकाणाशी संपर्क झाला नाही.

journal.cli.backup.rotation.key = नवीन रिकव्हरी की (लिहून ठेवा):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.keys.changing = नवीन रिकव्हरी कीवर बदलण्याचे काम पूर्ण झाले नाही. `{ $command_show }` चालवा आणि नवीन की सेव्ह करा, आणि जुनी कीही ठेवा. त्याच नवीन कीसह पूर्ण करण्यासाठी की पुन्हा बदला. त्यामुळेही काम झाले नाही तर मदत घ्या.

journal.cli.backup.rotation.keys.replaced = `{ $command_show }` चालवा आणि ती दाखवत असलेली की सेव्ह करा. आता तीच की तुमचा बॅकअप उघडते.

journal.cli.backup.rotation.keys.unchanged = तुमची रिकव्हरी की बदललेली नाही. तुम्ही सेव्ह केलेली की ठेवा.

journal.cli.backup.rotation.skipped = रिकव्हरी की बदलणे वगळले (बॅकअप कॉन्फिगर केलेला नाही).

journal.cli.backup.run.complete = बॅकअप पूर्ण झाला (स्नॅपशॉट { $snapshot }).

journal.cli.backup.run.failure.access = बॅकअप अयशस्वी झाला: त्या ठिकाणाने या लेखनासाठी परवानगी नाकारली.

journal.cli.backup.run.failure.auth.failed = बॅकअप अयशस्वी झाला: बॅकअप कीने ते ठिकाण उघडता आले नाही.

journal.cli.backup.run.failure.binding.invalid = बॅकअप अयशस्वी झाला: तुमच्या जर्नलची एन्क्रिप्टेड बॅकअपशी जोडणी नाकारली गेली.

journal.cli.backup.run.failure.binding.superseded = बॅकअप अयशस्वी झाला: तुमच्या जर्नलच्या दुसऱ्या कॉपीने एन्क्रिप्टेड बॅकअपची जबाबदारी घेतली.

journal.cli.backup.run.failure.broker.error = बॅकअप अयशस्वी झाला: { $company } चालवत असलेली बॅकअप सेवा ही विनंती पूर्ण करू शकली नाही.

journal.cli.backup.run.failure.broker.unreachable = बॅकअप अयशस्वी झाला: { $company } चालवत असलेल्या बॅकअप सेवेशी संपर्क झाला नाही.

journal.cli.backup.run.failure.bucket.not.found = बॅकअप अयशस्वी झाला: तुमची क्रेडेंशियल रिपॉझिटरीमध्ये दिलेले बकेट उघडू शकत नाहीत.

journal.cli.backup.run.failure.failed = बॅकअप अयशस्वी झाला: त्रुटीमुळे तो थांबला.

journal.cli.backup.run.failure.journal.path.unresolved = बॅकअप अयशस्वी झाला: तुमचे जर्नल सापडले नाही.

journal.cli.backup.run.failure.locked = बॅकअप अयशस्वी झाला: त्या ठिकाणचा बॅकअप लॉक आहे, सहसा अजून सुरू असलेल्या किंवा मध्येच थांबलेल्या फेरीमुळे.

journal.cli.backup.run.failure.not.turned.on.in.portal = बॅकअप अयशस्वी झाला: सेवा पोर्टलमध्ये एन्क्रिप्टेड बॅकअप चालू केलेला नाही.

journal.cli.backup.run.failure.rclone.unavailable = बॅकअप अयशस्वी झाला: { $rclone_program } प्रोग्राम उपलब्ध नाही.

journal.cli.backup.run.failure.repo.exists = बॅकअप अयशस्वी झाला: तेथे आधीच बॅकअप आहे.

journal.cli.backup.run.failure.repo.missing = बॅकअप अयशस्वी झाला: तुमच्या बॅकअपचे ठिकाण सापडले नाही.

journal.cli.backup.run.failure.repository.unsupported = बॅकअप अयशस्वी झाला: तुमच्या बॅकअप सेटिंग्जमधील रिपॉझिटरी तिच्या स्टोरेजच्या प्रकारानुसार { $s3_backend } किंवा { $b2_backend } ने सुरू होत नाही.

journal.cli.backup.run.failure.restic.unavailable = बॅकअप अयशस्वी झाला: { $restic_program } बॅकअप प्रोग्राम उपलब्ध नाही.

journal.cli.backup.run.failure.timeout = बॅकअप अयशस्वी झाला: याला खूप वेळ लागला आणि तो थांबला.

journal.cli.backup.run.failure.unknown.code = बॅकअप अयशस्वी झाला: कारणाशिवाय थांबला ({ $code }).

journal.cli.backup.run.failure.unreachable = बॅकअप अयशस्वी झाला: त्या ठिकाणाशी संपर्क झाला नाही.

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
    [one] बॅकअप अर्धवट झाला (स्नॅपशॉट { $snapshot }). 1 फाइल वाचता आली नाही, त्यामुळे ती यात नाही. ते दुरुस्त झाल्यावर `{ $command }` पुन्हा चालवा.
   *[other] बॅकअप अर्धवट झाला (स्नॅपशॉट { $snapshot }). { $count } फाइल वाचता आल्या नाहीत, त्यामुळे त्या यात नाहीत. ते दुरुस्त झाल्यावर `{ $command }` पुन्हा चालवा.
}

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
    [one] बॅकअप अर्धवट झाला (स्नॅपशॉट { $snapshot }). 1 फाइल वाचता आली नाही, त्यामुळे ती यात नाही. पहिले कारण: { $reason }. ते दुरुस्त झाल्यावर `{ $command }` पुन्हा चालवा.
   *[other] बॅकअप अर्धवट झाला (स्नॅपशॉट { $snapshot }). { $count } फाइल वाचता आल्या नाहीत, त्यामुळे त्या यात नाहीत. पहिले कारण: { $reason }. ते दुरुस्त झाल्यावर `{ $command }` पुन्हा चालवा.
}

journal.cli.backup.run.partial.snapshot.unmeasured = बॅकअप अर्धवट झाला (स्नॅपशॉट { $snapshot }). काही फाइल वाचता आल्या नाहीत, त्यामुळे त्या यात नाहीत. ते दुरुस्त झाल्यावर `{ $command_run }` पुन्हा चालवा.

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
    [one] बॅकअप अर्धवट झाला. 1 फाइल वाचता आली नाही, त्यामुळे ती यात नाही, आणि स्नॅपशॉटची पुष्टी करता आली नाही. ते दुरुस्त झाल्यावर `{ $command }` पुन्हा चालवा.
   *[other] बॅकअप अर्धवट झाला. { $count } फाइल वाचता आल्या नाहीत, त्यामुळे त्या यात नाहीत, आणि स्नॅपशॉटची पुष्टी करता आली नाही. ते दुरुस्त झाल्यावर `{ $command }` पुन्हा चालवा.
}

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
    [one] बॅकअप अर्धवट झाला. 1 फाइल वाचता आली नाही, त्यामुळे ती यात नाही, आणि स्नॅपशॉटची पुष्टी करता आली नाही. पहिले कारण: { $reason }. ते दुरुस्त झाल्यावर `{ $command }` पुन्हा चालवा.
   *[other] बॅकअप अर्धवट झाला. { $count } फाइल वाचता आल्या नाहीत, त्यामुळे त्या यात नाहीत, आणि स्नॅपशॉटची पुष्टी करता आली नाही. पहिले कारण: { $reason }. ते दुरुस्त झाल्यावर `{ $command }` पुन्हा चालवा.
}

journal.cli.backup.run.partial.unconfirmed.unmeasured = बॅकअप अर्धवट झाला. काही फाइल वाचता आल्या नाहीत, त्यामुळे त्या यात नाहीत, आणि स्नॅपशॉटची पुष्टी करता आली नाही. ते दुरुस्त झाल्यावर `{ $command_run }` पुन्हा चालवा.

journal.cli.backup.run.skipped = बॅकअप वगळला (चालू नाही किंवा कॉन्फिगर केलेला नाही).

journal.cli.backup.run.taken.over = बॅकअप अयशस्वी झाला: तुमच्या जर्नलच्या दुसऱ्या कॉपीने एन्क्रिप्टेड बॅकअपची जबाबदारी घेतली, त्यामुळे तो येथे बंद आहे.

journal.cli.backup.skipped.turning.off = तुमचा बॅकअप बंद करून हटवला जात आहे, त्यामुळे हे चालले नाही.

journal.cli.backup.step.check.storage = तुमचे स्टोरेज किंवा त्याची क्रेडेंशियल बदलली असल्यास तुमच्या जर्नलमध्ये "बॅकअपचे ठिकाण बदला" निवडा. इतर कशासाठीही मदत घ्या.

journal.cli.backup.step.find.storage = तुमचे बकेट आणि फोल्डर अजून तेथे आहेत का ते तपासा. ते हलवले असल्यास तुमच्या जर्नलमध्ये "बॅकअपचे ठिकाण बदला" निवडा. ते नसल्यास नवीन सेट अप करण्याआधी मदत घ्या.

journal.cli.backup.step.guide = बॅकअप काम करत नसल्यास: { $guide_link }

journal.cli.backup.step.if.this.stays = हे तसेच राहिल्यास मदत घ्या.

journal.cli.backup.step.link.again = ही तुमच्या जर्नलची जुनी कॉपी असल्यास, ती थांबवा आणि जोडू नका. नाहीतर, तुमच्या जर्नलमध्ये बॅकअप उघडा आणि पुन्हा जोडण्यासाठी "बॅकअप सेट अप करा" निवडा. sol pbc कडे तुमचा जुना बॅकअप आता नसल्यास, याने नवीन बॅकअप सुरू होतो. जोडणी पुन्हा नाकारली गेल्यास, मदत घ्या.

journal.cli.backup.step.support = मदत घ्या: { $support_link }

journal.cli.backup.step.try.by.hand = पुन्हा प्रयत्न करण्यासाठी `{ $command_run }` चालवा. हे पुन्हा घडल्यास मदत घ्या.

journal.cli.backup.step.turn.on.in.portal.then.try = तो तेथे चालू करा, मग तुमच्या जर्नलमध्ये "आता बॅकअप घ्या" निवडा. एन्क्रिप्टेड बॅकअप थांबल्यानंतर 30 दिवसांनी sol pbc त्याच्याकडील बॅकअप हटवते.

journal.cli.backup.teardown.already.off = बॅकअप आधीच बंद आहे, त्यामुळे बंद करण्यासाठी काहीही नाही.

journal.cli.backup.teardown.backup.only.held = तुमच्या काही मीडियाची एकमेव कॉपी तुमच्या बॅकअपमध्ये आहे, त्यामुळे बॅकअपमध्ये कोणतेही बदल केले नाहीत. आधी बॅकअप पेजवरून सर्व रिस्टोअर करा, मग पुन्हा प्रयत्न करा.

journal.cli.backup.teardown.confirm = { $yes_flag } शिवाय बॅकअप बंद करून मिटवण्यास नकार दिला आहे. यामुळे सर्व स्नॅपशॉट विसरले जातील.

journal.cli.backup.teardown.prelaunch.held = तुमचा बॅकअप बंद करून हटवण्याची सुविधा येथे उपलब्ध नाही. बॅकअपमध्ये कोणतेही बदल केले नाहीत.

journal.cli.backup.teardown.question.command = तुमचा बॅकअप बंद करण्यासाठी आणि हे सर्वही हटवण्यासाठी हे चालवा: { $command }

journal.cli.backup.usage.destination = { $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $required }

journal.cli.backup.usage.missing.offload = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $required }

journal.cli.backup.usage.missing.root = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $required }

journal.cli.backup.usage.offload = { $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.backup.usage.root = { $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.brain.arguments.invalid = { $command }: त्रुटी: अवैध आर्ग्युमेंट

journal.cli.brain.busy = विचारप्रक्रिया व्यस्त आहे: एक तपासणी आधीच सुरू आहे

journal.cli.brain.check.config = विचारप्रक्रियेची तपासणी अयशस्वी झाली: जर्नलचे कॉन्फिगरेशन वाचता आले नाही: { $detail }

journal.cli.brain.check.failure = विचारप्रक्रियेची तपासणी अयशस्वी झाली: { $detail }

journal.cli.brain.check.fingerprint.options = अपेक्षित सक्रिय फिंगरप्रिंट आणि अपेक्षित अनुपस्थिती हे दोन्ही एकत्र वापरता येत नाहीत

journal.cli.brain.check.key.missing = प्रदात्याला की आवश्यक आहे, आणि निकाल सेव्ह झाल्याची खात्री तुमचे जर्नल करू शकले नाही.

journal.cli.brain.check.key.rejected = प्रदात्याने ही की नाकारली, आणि निकाल सेव्ह झाल्याची खात्री तुमचे जर्नल करू शकले नाही.

journal.cli.brain.check.open.directory = { $path } साठी फ्लॅट-डिरेक्टरीमधील आयटम उघडता आला नाही: { $reason }

journal.cli.brain.check.random = सुरक्षित रँडम बाइट्स तयार करता आले नाहीत

journal.cli.brain.heading.blocked = विचारप्रक्रिया अडलेली: { $reason }

journal.cli.brain.heading.blocked.component = विचारप्रक्रिया अडलेली: { $reason } ({ $component })

journal.cli.brain.heading.checking = विचारप्रक्रिया तपासत आहे: { $reason }

journal.cli.brain.heading.checking.component = विचारप्रक्रिया तपासत आहे: { $reason } ({ $component })

journal.cli.brain.heading.other = विचारप्रक्रिया { $state }: { $reason }

journal.cli.brain.heading.other.component = विचारप्रक्रिया { $state }: { $reason } ({ $component })

journal.cli.brain.heading.unhealthy = विचारप्रक्रिया काम करत नाही: { $reason }

journal.cli.brain.heading.unhealthy.component = विचारप्रक्रिया काम करत नाही: { $reason } ({ $component })

journal.cli.brain.heading.unknown = विचारप्रक्रिया अज्ञात: { $reason }

journal.cli.brain.heading.unknown.component = विचारप्रक्रिया अज्ञात: { $reason } ({ $component })

journal.cli.brain.help.refresh = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }साध्या आउटपुटऐवजी { $json_format } द्या{ $line_break }{ $syntax_continuation_7 }{ $line_break }{ $syntax_continuation_8 }{ $line_break }{ $syntax_continuation_9 }

journal.cli.brain.help.renew = वापर: { $syntax }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }हा मदत संदेश दाखवा आणि बाहेर पडा

journal.cli.brain.help.root = वापर: { $syntax }{ $line_break }{ $line_break }सक्रिय मेंदूची स्थिती आणि मर्यादित रिफ्रेश CLI.{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $status }सक्रिय मेंदूची स्थिती दाखवा{ $line_break }    { $refresh }एक मर्यादित सक्रिय मेंदू तपासणी चालवा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_10 }हा मदत संदेश दाखवा आणि बाहेर पडा

journal.cli.brain.help.status = वापर: { $syntax }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }साध्या आउटपुटऐवजी { $json_format } द्या

journal.cli.brain.hold.capacity = क्रेडेंशियल रोखून ठेवण्याची क्षमता उपलब्ध नाही

journal.cli.brain.hold.invalid.provider = क्रेडेंशियल रोखून ठेवण्याच्या या प्रदात्याला सपोर्ट नाही

journal.cli.brain.hold.root.changed = स्वीकारलेले जर्नलचे रूट बदलले

journal.cli.brain.hold.superseded = क्रेडेंशियल प्रमाणीकरण जुने झाले आणि त्याची जागा नवीनने घेतली

journal.cli.brain.hold.unavailable = क्रेडेंशियल रोखून ठेवण्याची स्थिती उपलब्ध नाही

journal.cli.brain.ready.byo = विचारप्रक्रिया तयार: तुमचे स्वतःचे मॉडेल

journal.cli.brain.ready.byo.checked = विचारप्रक्रिया तयार: तुमचे स्वतःचे मॉडेल, { $age } पूर्वी तपासले

journal.cli.brain.ready.byo.model = विचारप्रक्रिया तयार: तुमचे स्वतःचे मॉडेल { $model }

journal.cli.brain.ready.byo.model.checked = विचारप्रक्रिया तयार: तुमचे स्वतःचे मॉडेल { $model }, { $age } पूर्वी तपासले

journal.cli.brain.ready.local = विचारप्रक्रिया तयार: लोकल विचारप्रक्रिया

journal.cli.brain.ready.local.checked = विचारप्रक्रिया तयार: लोकल विचारप्रक्रिया, { $age } पूर्वी तपासले

journal.cli.brain.ready.local.model = विचारप्रक्रिया तयार: लोकल विचारप्रक्रिया { $model }

journal.cli.brain.ready.local.model.checked = विचारप्रक्रिया तयार: लोकल विचारप्रक्रिया { $model }, { $age } पूर्वी तपासले

journal.cli.brain.ready.other = विचारप्रक्रिया तयार: { $lane }

journal.cli.brain.ready.other.checked = विचारप्रक्रिया तयार: { $lane }, { $age } पूर्वी तपासले

journal.cli.brain.ready.other.model = विचारप्रक्रिया तयार: { $lane } { $model }

journal.cli.brain.ready.other.model.checked = विचारप्रक्रिया तयार: { $lane } { $model }, { $age } पूर्वी तपासले

journal.cli.brain.ready.spp = विचारप्रक्रिया तयार: गोपनीय प्रोसेसिंग

journal.cli.brain.ready.spp.checked = विचारप्रक्रिया तयार: गोपनीय प्रोसेसिंग, तयारी { $age } पूर्वी तपासली

journal.cli.brain.ready.spp.model = विचारप्रक्रिया तयार: गोपनीय प्रोसेसिंग { $model }

journal.cli.brain.ready.spp.model.checked = विचारप्रक्रिया तयार: गोपनीय प्रोसेसिंग { $model }, तयारी { $age } पूर्वी तपासली

journal.cli.brain.ready.unknown = विचारप्रक्रिया तयार: अज्ञात

journal.cli.brain.ready.unknown.checked = विचारप्रक्रिया तयार: अज्ञात, { $age } पूर्वी तपासले

journal.cli.brain.ready.unknown.model = विचारप्रक्रिया तयार: अज्ञात { $model }

journal.cli.brain.ready.unknown.model.checked = विचारप्रक्रिया तयार: अज्ञात { $model }, { $age } पूर्वी तपासले

journal.cli.brain.settlement.fingerprint.changed = प्रमाणीकरणानंतर संरक्षित फिंगरप्रिंट की बदलली

journal.cli.brain.settlement.publication.changed = जागी ठेवल्यानंतर क्रेडेंशियल प्रमाणीकरण बदलले

journal.cli.brain.settlement.root.changed = स्वीकारलेला जर्नलचा पाथ बदलला

journal.cli.brain.settlement.selection.changed = रिफ्रेशदरम्यान क्रेडेंशियलची निवड बदलली

journal.cli.brain.settlement.unconfirmed = क्रेडेंशियल प्रमाणीकरण जागी ठेवल्याची खात्री झाली नाही

journal.cli.brain.settlement.validation.changed = रिफ्रेशनंतर क्रेडेंशियल प्रमाणीकरण बदलले

journal.cli.brain.usage = वापर: { $syntax }

journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker = तपासणीच्या एकूण स्थितीसाठी जुळणारा तपासणी मार्कर आवश्यक आहे

journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence = तपासणीचे कारण हा कॉम्पोनंटचा वैध पुरावा नाही

journal.cli.brain.validation.component.status.does.not.match.reason.aggregate = कॉम्पोनंटची स्थिती कारणाच्या एकूण स्थितीशी जुळत नाही

journal.cli.brain.validation.detail = { $field }: { $reason }

journal.cli.brain.validation.diagnostic.enum.value.not.allowed = निदानातील enum मूल्य स्वीकार्य नाही

journal.cli.brain.validation.diagnostic.key.not.allowed = निदानातील की स्वीकार्य नाही

journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string = निदानाचे मूल्य enum स्ट्रिंग असले पाहिजे

journal.cli.brain.validation.does.not.match.aggregate.state = { $token_aggregate_state } शी जुळत नाही

journal.cli.brain.validation.expected.sha256.hex.string = { $token_sha_256 } हेक्स स्ट्रिंग अपेक्षित आहे

journal.cli.brain.validation.is.required.when.status.is.ok = स्थिती ok असताना हे आवश्यक आहे

journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause = अधिक महत्त्वाच्या कारणाशिवाय या पर्यायाला लागू होणारा पुरावा गहाळ आहे

journal.cli.brain.validation.must.be.a.non.negative.integer = 0 किंवा त्याहून मोठा पूर्णांक असला पाहिजे

journal.cli.brain.validation.must.be.a.sha256.hex.digest = { $token_sha_256 } हेक्स हॅश असला पाहिजे

journal.cli.brain.validation.must.be.a.string = स्ट्रिंग असली पाहिजे

journal.cli.brain.validation.must.be.a.string.or.null = स्ट्रिंग किंवा null असले पाहिजे

journal.cli.brain.validation.must.be.an.integer = पूर्णांक असला पाहिजे

journal.cli.brain.validation.must.be.an.iso8601.timestamp = { $token_iso_8601 } टाइमस्टँप असला पाहिजे

journal.cli.brain.validation.must.be.an.object = ऑब्जेक्ट असले पाहिजे

journal.cli.brain.validation.must.be.evidence.recordable = पुरावा म्हणून नोंदता येण्यासारखे असले पाहिजे

journal.cli.brain.validation.must.be.non.empty = रिकामे नसावे

journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready = { $token_aggregate_state } तयार असताना हे null असले पाहिजे

journal.cli.brain.validation.must.be.provider.key.invalid = { $token_provider_key_invalid } असले पाहिजे

journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready = { $token_aggregate_state } तयार नसताना हे सेट केलेले असले पाहिजे

journal.cli.brain.validation.non.ok.evidence.requires.reason = ok नसलेल्या पुराव्यासाठी कारण आवश्यक आहे

journal.cli.brain.validation.not.attempted.is.only.valid.for.generate = { $token_not_attempted } फक्त generate साठी वैध आहे

journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason = { $token_not_attempted } चे कारण मूळ पूर्वअटीच्या कारणासारखेच असले पाहिजे

journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite = { $token_not_attempted } साठी ok नसलेली पूर्वअट आवश्यक आहे

journal.cli.brain.validation.ok.evidence.requires.null.reason = ok पुराव्यासाठी कारण null असले पाहिजे

journal.cli.brain.validation.prerequisite.renewal.requires.ok.or.declared.failure = पूर्वअट नूतनीकरणासाठी ok किंवा घोषित अयशस्वी स्थिती आवश्यक आहे

journal.cli.brain.validation.reason.not.allowed.for.evidence.component = पुराव्याच्या कॉम्पोनंटसाठी हे कारण स्वीकार्य नाही

journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence = नोंदीची एकूण स्थिती किंवा कारण पुराव्याशी जुळत नाही

journal.cli.brain.validation.unknown.field = अज्ञात फील्ड

journal.cli.brain.validation.unknown.top.level.field = वरच्या स्तरावरील अज्ञात फील्ड

journal.cli.brain.validation.unknown.value = अज्ञात मूल्य

journal.cli.brain.validation.unsupported.binding.version = या जोडणीच्या आवृत्तीला सपोर्ट नाही

journal.cli.brain.validation.unsupported.schema.version = या स्कीमाच्या आवृत्तीला सपोर्ट नाही

journal.cli.brain.writer.active.brain.fingerprint.is.unavailable = सक्रिय मेंदूचे फिंगरप्रिंट उपलब्ध नाही

journal.cli.brain.writer.brain.abandon.reason.is.not.recordable.evidence = मेंदू सोडून देण्याचे कारण पुरावा म्हणून नोंदण्यासारखे नाही

journal.cli.brain.writer.brain.fingerprint.changed = मेंदूचे फिंगरप्रिंट बदलले

journal.cli.brain.writer.brain.fingerprint.key.is.unavailable = मेंदूची फिंगरप्रिंट की उपलब्ध नाही

journal.cli.brain.writer.brain.lane.changed = मेंदूचा पर्याय बदलला

journal.cli.brain.writer.brain.prerequisite.evidence.is.unsafe = मेंदूच्या पूर्वअटीचा पुरावा असुरक्षित आहे

journal.cli.brain.writer.brain.record.changed.during.inspection = तपासणीदरम्यान मेंदूची नोंद बदलली

journal.cli.brain.writer.brain.refresh.checking.marker.is.absent = मेंदू रिफ्रेश तपासणीचा मार्कर नाही

journal.cli.brain.writer.brain.refresh.permit.expired = मेंदू रिफ्रेश परवानगीची मुदत संपली

journal.cli.brain.writer.brain.refresh.record.revision.changed = मेंदू रिफ्रेश नोंदीची आवृत्ती बदलली

journal.cli.brain.writer.brain.refresh.revision.changed = मेंदू रिफ्रेशची आवृत्ती बदलली

journal.cli.brain.writer.brain.refresh.run.id.changed = मेंदू रिफ्रेश फेरीचा ID बदलला

journal.cli.brain.writer.brain.runtime.failure.marker.changed = मेंदूच्या रनटाइम अयशस्वी स्थितीचा मार्कर बदलला

journal.cli.brain.writer.configuration.rejection.changed.after.publication = जागी ठेवल्यानंतर कॉन्फिगरेशन नाकारण्याची स्थिती बदलली

journal.cli.brain.writer.credential.authority.changed.during.inspection = तपासणीदरम्यान क्रेडेंशियलचा अधिकार असलेला स्रोत बदलला

journal.cli.brain.writer.credential.authority.changed.during.observation = मोजमापादरम्यान क्रेडेंशियलचा अधिकार असलेला स्रोत बदलला

journal.cli.brain.writer.credential.authority.is.not.an.object = क्रेडेंशियलचा अधिकार असलेला स्रोत ऑब्जेक्ट नाही

journal.cli.brain.writer.credential.authority.is.unreadable = क्रेडेंशियलचा अधिकार असलेला स्रोत वाचता येत नाही

journal.cli.brain.writer.credential.binding.authority.could.not.be.read.error = क्रेडेंशियल जोडणीचा अधिकार असलेला स्रोत वाचता आला नाही: { $error }

journal.cli.brain.writer.credential.hold.authority.changed = क्रेडेंशियल रोखून ठेवण्याचा अधिकार असलेला स्रोत बदलला

journal.cli.brain.writer.credential.hold.authority.is.not.an.object = क्रेडेंशियल रोखून ठेवण्याचा अधिकार असलेला स्रोत ऑब्जेक्ट नाही

journal.cli.brain.writer.credential.hold.authority.is.unreadable.error = क्रेडेंशियल रोखून ठेवण्याचा अधिकार असलेला स्रोत वाचता येत नाही: { $error }

journal.cli.brain.writer.credential.observation.authority.is.not.an.object = क्रेडेंशियलविषयीच्या नोंदीचा अधिकार असलेला स्रोत ऑब्जेक्ट नाही

journal.cli.brain.writer.credential.observation.authority.is.unreadable = क्रेडेंशियलविषयीच्या नोंदीचा अधिकार असलेला स्रोत वाचता येत नाही

journal.cli.brain.writer.credential.observation.changed.during.refresh = रिफ्रेशदरम्यान क्रेडेंशियलविषयीची नोंद बदलली

journal.cli.brain.writer.credential.observation.changed.during.work = कामादरम्यान क्रेडेंशियलविषयीची नोंद बदलली

journal.cli.brain.writer.credential.observation.identity.is.invalid = क्रेडेंशियलविषयीच्या नोंदीची ओळख अवैध आहे

journal.cli.brain.writer.credential.observation.lacks.original.binding = क्रेडेंशियलविषयीच्या नोंदीला मूळ जोडणी नाही

journal.cli.brain.writer.credential.observations.are.not.an.object = क्रेडेंशियलविषयीच्या नोंदी ऑब्जेक्ट नाहीत

journal.cli.brain.writer.credential.process.state.changed.during.inspection = तपासणीदरम्यान क्रेडेंशियल प्रोसेसची स्थिती बदलली

journal.cli.brain.writer.credential.publication.reservation.is.absent = क्रेडेंशियल जागी ठेवण्याचे आरक्षण नाही

journal.cli.brain.writer.credential.rejection.changed.after.publication = जागी ठेवल्यानंतर क्रेडेंशियल नाकारण्याची स्थिती बदलली

journal.cli.brain.writer.credential.rejection.changed.during.refresh = रिफ्रेशदरम्यान क्रेडेंशियल नाकारण्याची स्थिती बदलली

journal.cli.brain.writer.credential.rejection.changed.during.validation = प्रमाणीकरणादरम्यान क्रेडेंशियल नाकारण्याची स्थिती बदलली

journal.cli.brain.writer.field.must.be.an.object = { $field } ऑब्जेक्ट असले पाहिजे

journal.cli.brain.writer.protected.fingerprint.key.changed.after.rejection = नाकारल्यानंतर संरक्षित फिंगरप्रिंट की बदलली

journal.cli.brain.writer.protected.fingerprint.key.changed.during.admission = स्वीकारण्याच्या तपासणीदरम्यान संरक्षित फिंगरप्रिंट की बदलली

journal.cli.brain.writer.protected.fingerprint.key.changed.during.inspection = तपासणीदरम्यान संरक्षित फिंगरप्रिंट की बदलली

journal.cli.brain.writer.protected.fingerprint.key.changed.during.validation = प्रमाणीकरणादरम्यान संरक्षित फिंगरप्रिंट की बदलली

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.a.credential.binding.exists = क्रेडेंशियल जोडणी असताना संरक्षित फिंगरप्रिंट की नाही

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.credential.authority.exists = क्रेडेंशियलचा अधिकार असलेला स्रोत असताना संरक्षित फिंगरप्रिंट की नाही

journal.cli.brain.writer.protected.fingerprint.key.is.unavailable = संरक्षित फिंगरप्रिंट की उपलब्ध नाही

journal.cli.brain.writer.reason.is.not.recordable.evidence = कारण पुरावा म्हणून नोंदण्यासारखे नाही

journal.cli.brain.writer.rejected.refresh.receipt.does.not.match.its.probe = नाकारलेल्या रिफ्रेशची पोचपावती तिच्या चाचणीशी जुळत नाही

journal.cli.brain.writer.rejection.receipt.root.provider.changed = नाकारल्याच्या पोचपावतीतील रूट किंवा प्रदाता बदलला

journal.cli.brain.writer.settled.credential.observation.changed.during.work = कामादरम्यान निश्चित केलेली क्रेडेंशियलविषयीची नोंद बदलली

journal.cli.brain.writer.validation.result.does.not.match.its.credential = प्रमाणीकरणाचा निकाल त्याच्या क्रेडेंशियलशी जुळत नाही

journal.cli.brain.writer.validation.result.is.not.an.object = प्रमाणीकरणाचा निकाल ऑब्जेक्ट नाही

journal.cli.offload.guidance.changed.retry = बॅकअपमध्ये हलवण्याचे काम सुरू असताना तुमचे जर्नल बदलले, त्यामुळे ते थांबले. या कॉम्प्युटरवरून काहीही काढून टाकलेले नाही. ते पुन्हा चालवा.

journal.cli.offload.guidance.changed.review = बॅकअपमध्ये हलवण्याचे काम सुरू असताना तुमचे जर्नल बदलले, त्यामुळे ते थांबले. या कॉम्प्युटरवरून काहीही काढून टाकलेले नाही. यासाठी मदत घ्या.

journal.cli.offload.guidance.clock = क्रियेचे घड्याळ निश्चित करता आले नाही.

journal.cli.offload.guidance.journal = तुमच्या जर्नलच्या फोल्डरची खात्री करता आली नाही, त्यामुळे बॅकअपमध्ये हलवणे थांबले. ते पुन्हा चालवा आणि पुन्हा थांबल्यास मदत घ्या.

journal.cli.offload.guidance.platform = या प्लॅटफॉर्मवर बॅकअपमध्ये हलवण्याची सुविधा उपलब्ध नाही.

journal.cli.offload.guidance.start = बॅकअपमध्ये हलवणे सुरू झाले नाही.

journal.cli.offload.guidance.tool = पॅकेज केलेल्या बॅकअप टूलसह इंस्टॉल केलेली { $solstone } कमांड वापरा.

journal.cli.offload.guidance.unfinished = बॅकअपमध्ये हलवणे पूर्ण होण्याआधीच थांबले. बॅकअपमधील कॉपी तपासल्याशिवाय ते कोणतीही मूळ फाइल काढून टाकणार नाही. ते पुन्हा चालवा आणि पुन्हा थांबल्यास मदत घ्या.

journal.cli.offload.stopped.archive.activity.busy = बॅकअपमध्ये हलवणे थांबले: बॅकअप किंवा रिस्टोअरचे दुसरे काम आधीच सुरू आहे.

journal.cli.offload.stopped.archive.activity.unavailable = बॅकअपमध्ये हलवणे थांबले: बॅकअप किंवा रिस्टोअरचे काम तयार करता आले नाही.

journal.cli.offload.stopped.archive.cancelled = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह क्रिया रद्द केली.

journal.cli.offload.stopped.archive.clock.changed = बॅकअपमध्ये हलवणे थांबले: आर्काइव्हचे घड्याळ मागे गेले.

journal.cli.offload.stopped.archive.configuration.changed = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह कॉन्फिगरेशन बदलले.

journal.cli.offload.stopped.archive.configuration.unavailable = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह कॉन्फिगरेशन वाचता आले नाही.

journal.cli.offload.stopped.archive.credentials.expired = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह क्रेडेंशियलची मुदत संपली.

journal.cli.offload.stopped.archive.deadline.exceeded = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह क्रियेची मुदत संपली.

journal.cli.offload.stopped.archive.invalid.credential.expiry = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह क्रेडेंशियलची मुदत तारीख अवैध आहे.

journal.cli.offload.stopped.archive.invalid.selection = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह स्रोत हे पूर्ण पाथची रिकामी नसलेली निवड असली पाहिजे.

journal.cli.offload.stopped.archive.journal.identity.changed = बॅकअपमध्ये हलवणे थांबले: तुमच्या जर्नलची खात्री करता आली नाही.

journal.cli.offload.stopped.archive.not.configured = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह बॅकअप कॉन्फिगर केलेला नाही.

journal.cli.offload.stopped.archive.repository.identity.changed = बॅकअपमध्ये हलवणे थांबले: बॅकअप आता जुळत नाही.

journal.cli.offload.stopped.archive.repository.identity.invalid = बॅकअपमध्ये हलवणे थांबले: बॅकअप ओळखता आला नाही.

journal.cli.offload.stopped.archive.snapshot.identity.invalid = बॅकअपमध्ये हलवणे थांबले: आर्काइव्हने पूर्ण स्नॅपशॉट ओळख दिली नाही.

journal.cli.offload.stopped.archive.source.unavailable = बॅकअपमध्ये हलवणे थांबले: तयार केलेल्या आर्काइव्ह फाइलची खात्री करता आली नाही.

journal.cli.offload.stopped.archive.tool.unavailable = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह टूल उपलब्ध नाही.

journal.cli.offload.stopped.archive.unresolved.activity = बॅकअपमध्ये हलवणे थांबले: तुमच्या जर्नलमध्ये बॅकअप किंवा रिस्टोअरचे काम अजून बाकी आहे.

journal.cli.offload.stopped.binding.invalid = बॅकअपमध्ये हलवणे थांबले: तुमच्या जर्नलची एन्क्रिप्टेड बॅकअपशी जोडणी नाकारली गेली.

journal.cli.offload.stopped.binding.superseded = बॅकअपमध्ये हलवणे थांबले: तुमच्या जर्नलच्या दुसऱ्या कॉपीने एन्क्रिप्टेड बॅकअपची जबाबदारी घेतली.

journal.cli.offload.stopped.broker.error = बॅकअपमध्ये हलवणे थांबले: { $company } चालवत असलेली बॅकअप सेवा ही विनंती पूर्ण करू शकली नाही.

journal.cli.offload.stopped.broker.unreachable = बॅकअपमध्ये हलवणे थांबले: { $company } चालवत असलेल्या बॅकअप सेवेशी संपर्क झाला नाही.

journal.cli.offload.stopped.creation = बॅकअपमध्ये हलवणे थांबले: प्रस्ताव तयार करणे पूर्ण झाले नाही.

journal.cli.offload.stopped.hosted.entitlement.inactive.v2 = बॅकअपमध्ये हलवणे थांबले: सेवा पोर्टलमध्ये एन्क्रिप्टेड बॅकअप चालू केलेला नाही.

journal.cli.offload.stopped.inputs.io = बॅकअपमध्ये हलवणे थांबले: तुमच्या जर्नलमधील एक फाइल उघडता किंवा वाचता आली नाही.

journal.cli.offload.stopped.inputs.space = बॅकअपमध्ये हलवणे थांबले: या कॉम्प्युटरवर पुरेशी मोकळी जागा नाही ({ $available } मोकळी, { $required } आवश्यक).

journal.cli.offload.stopped.native.start = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह सुरू करण्यास नकार दिला (स्थिती { $status }).

journal.cli.offload.stopped.plan.incomplete = बॅकअपमध्ये हलवणे थांबले: प्रस्ताव तयार करणे पूर्ण झाले नाही.

journal.cli.offload.stopped.planning = बॅकअपमध्ये हलवणे थांबले: बॅकअपमध्ये हलवण्याचे प्रस्ताव तयार करता आले नाहीत.

journal.cli.offload.stopped.readback = बॅकअपमध्ये हलवणे थांबले: तुमच्या बॅकअपमधून कॉपी परत वाचणे अयशस्वी झाले.

journal.cli.offload.stopped.readback.credentials.unavailable = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह वाचण्याची क्रेडेंशियल उपलब्ध नाहीत.

journal.cli.offload.stopped.readback.incomplete.discovery = बॅकअपमध्ये हलवणे थांबले: आर्काइव्हची पाहणी करताना सर्व नोड मोजले गेले नाहीत.

journal.cli.offload.stopped.readback.invalid.selection = बॅकअपमध्ये हलवणे थांबले: निवडलेली आर्काइव्ह फाइल अवैध आहे.

journal.cli.offload.stopped.readback.native.failure = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह केलेली फाइल तयार करता आली नाही.

journal.cli.offload.stopped.readback.not.configured = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह केलेल्या फाइल वाचणे कॉन्फिगर केलेले नाही.

journal.cli.offload.stopped.readback.snapshot.node.unavailable = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह केलेल्या फाइलची खात्री करता आली नाही.

journal.cli.offload.stopped.readback.target.root.changed = बॅकअपमध्ये हलवणे थांबले: तुमच्या जर्नलमध्ये फाइल तयार करता आली नाही.

journal.cli.offload.stopped.readback.tool.changed = बॅकअपमध्ये हलवणे थांबले: इंस्टॉल केलेले आर्काइव्ह टूल बदलले; पुन्हा प्रयत्न करा.

journal.cli.offload.stopped.readback.tool.failed = बॅकअपमध्ये हलवणे थांबले: आर्काइव्ह वाचण्याची कमांड अयशस्वी झाली.

journal.cli.offload.stopped.readback.tool.unavailable = बॅकअपमध्ये हलवणे थांबले: इंस्टॉल केलेले आर्काइव्ह टूल उपलब्ध नाही.

journal.cli.offload.stopped.readback.unsupported = बॅकअपमध्ये हलवणे थांबले: या प्लॅटफॉर्मवर आर्काइव्ह केलेल्या फाइल वाचता येत नाहीत.

journal.cli.offload.stopped.readback.unsupported.backend = बॅकअपमध्ये हलवणे थांबले: या बॅकअपच्या ठिकाणी आर्काइव्ह केलेल्या फाइल वाचण्याला सपोर्ट नाही.

journal.cli.offload.stopped.readback.unsupported.tool.version = बॅकअपमध्ये हलवणे थांबले: इंस्टॉल केलेल्या आर्काइव्ह टूलच्या आवृत्तीला सपोर्ट नाही.

journal.cli.offload.stopped.record = बॅकअपमध्ये हलवणे थांबले: याची नोंद सेव्ह करता आली नाही.

journal.cli.offload.stopped.selection = बॅकअपमध्ये हलवणे थांबले: निवडलेल्या रेकॉर्डिंगची खात्री करता आली नाही.

journal.cli.offload.stopped.temporary.copy = बॅकअपमध्ये हलवणे थांबले: तात्पुरती कॉपी तयार करता आली नाही.

journal.cli.offload.stopped.unfinished.work = बॅकअपमध्ये हलवणे थांबले: तुमच्या जर्नलचे काही काम अजून बाकी आहे.

journal.cli.retention.proposal.eligible = धोरणाची पात्रता: Eligible { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.proposal.forever = धोरणाची पात्रता: KeptForever

journal.cli.retention.proposal.no.anchor = धोरणाची पात्रता: AnchorMissing { $open_brace } anchor: { $anchor } { $close_brace }

journal.cli.retention.proposal.unrecorded = प्रस्ताव नोंदला जाण्याआधीच काढून टाकणे अयशस्वी झाले

journal.cli.retention.proposal.young = धोरणाची पात्रता: TooYoung { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.recovery.activity.binding = तुमचे जर्नल तपासता आले नाही, त्यामुळे हे हटवणे थांबले

journal.cli.retention.recovery.activity.busy = तुमचे जर्नल दुसऱ्या कामात व्यस्त आहे

journal.cli.retention.recovery.activity.hold = हे काढून टाकणे पुढे जाण्याआधी जर्नलच्या दुसऱ्या क्रियेकडे लक्ष देण्याची गरज आहे

journal.cli.retention.recovery.activity.reserved = हे स्थान जर्नलच्या एका क्रियेसाठी राखून ठेवलेले आहे आणि ते काढून टाकता येत नाही

journal.cli.retention.recovery.path.directory = जेथे रेकॉर्डिंग अपेक्षित होते तेथे फोल्डर आहे

journal.cli.retention.recovery.path.invalid = हे स्थान तुमच्या जर्नलमधील कोणतीही फाइल दर्शवत नाही

journal.cli.retention.recovery.path.outside = हे तुमच्या जर्नलमध्ये नाही, त्यामुळे ते तसेच ठेवले

journal.cli.retention.recovery.path.permission = फाइल वाचता किंवा काढून टाकता आली नाही; सहसा ही परवानगीची समस्या असते

journal.cli.retention.recovery.path.unavailable = फाइल काढून टाकता आली नाही; जर्नल जसे होते तसेच ठेवले

journal.cli.retention.recovery.record.prepare = या काढून टाकण्याची नोंद तयार करता आली नाही

journal.cli.retention.recovery.record.write = या काढून टाकण्याची नोंद लिहिता आली नाही

journal.cli.retention.recovery.segment.busy = दुसरी प्रोसेस या भागावर काम करत आहे

journal.cli.retention.recovery.segment.gone = हा भाग आधीच काढून टाकला आहे

journal.cli.retention.recovery.segment.live.occupied = हा भाग जेथे होता तेथे काहीतरी नवीन लिहिले गेले आहे, त्यामुळे त्यावर लिहिण्याऐवजी हा भाग बाजूलाच ठेवला आहे

journal.cli.retention.recovery.segment.missing = तुमच्या जर्नलमध्ये असा कोणताही भाग नाही

journal.cli.retention.recovery.segment.staged = हा भाग काढून टाकण्याच्या मध्यावर आहे आणि बाजूला ठेवला आहे; काढून टाकणे पूर्ण होईपर्यंत तो तुमच्या इतर भागांसोबत सूचीत दिसत नाही

journal.cli.retention.recovery.segment.unconfirmed = हे नाहीसे झाल्याची खात्री करता आली नाही, त्यामुळे ते काढून टाकले म्हणून कळवले जात नाही

journal.cli.retention.recovery.segment.unfinished = हा भाग काढून टाकण्याचे आधीचे काम पूर्ण झाले नव्हते; पुन्हा प्रयत्न करण्याआधी त्याकडे लक्ष देण्याची गरज आहे

journal.cli.retention.removal.uncertain = हटवणे पूर्ण करता आले नाही किंवा त्याची पुष्टी करता आली नाही. रिकव्हरीची गरज आहे.

journal.cli.segment.argument.missing = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $input }

journal.cli.segment.argument.unknown = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.segment.check.backward = मागील साखळी

journal.cli.segment.check.chain.no.day = { $prev_day_key } शिवाय { $prev_segment_key } सेट केले आहे

journal.cli.segment.check.chain.no.successor = पुढचा भाग सापडला नाही, हा स्ट्रीमचा शेवट नाही

journal.cli.segment.check.chain.previous = मागील भाग सापडला

journal.cli.segment.check.chain.start = मागील भाग नाही

journal.cli.segment.check.chain.tail = स्ट्रीमचा शेवट

journal.cli.segment.check.content.empty = { $audio_file }, { $screen_file } किंवा { $browser_files } नाही

journal.cli.segment.check.content.present = कंटेंट फाइल आहेत

journal.cli.segment.check.directory.absent = भागाची डिरेक्टरी नाही

journal.cli.segment.check.directory.exists = डिरेक्टरी आहे

journal.cli.segment.check.directory.missing = डिरेक्टरी नाही

journal.cli.segment.check.forward = पुढील साखळी

journal.cli.segment.check.index = निर्देशिकेची स्थिती

journal.cli.segment.check.index.absent = जर्नलची निर्देशिका उपलब्ध नाही

journal.cli.segment.check.index.error = जर्नल निर्देशिका त्रुटी: { $error } (चालवा: { $index_command })

journal.cli.segment.check.index.missing = भाग निर्देशिकेत नाही

journal.cli.segment.check.index.present = भाग निर्देशिकेत आहे

journal.cli.segment.check.marker.exists = { $stream_file } आहे

journal.cli.segment.check.marker.invalid = { $stream_file } अवैध { $json_format }

journal.cli.segment.check.marker.missing = { $stream_file } नाही

journal.cli.segment.check.marker.no.stream = { $stream_file } मध्ये stream फील्ड नाही

journal.cli.segment.check.marker.valid = { $stream_file } वैध आहे

journal.cli.segment.check.next = पुढचा भाग { $path }

journal.cli.segment.check.previous.missing = मागील भाग { $path } नाही

journal.cli.segment.day.empty = { $day } साठी कोणतेही भाग आढळले नाहीत

journal.cli.segment.guard.activity = हा बदल पुढे जाण्याआधी जर्नलच्या दुसऱ्या क्रियेकडे लक्ष देण्याची गरज आहे

journal.cli.segment.guard.binding = जर्नल तपासता आले नाही, त्यामुळे हा बदल थांबवला आहे

journal.cli.segment.guard.reserved = हे स्थान जर्नलच्या एका क्रियेसाठी राखून ठेवलेले आहे आणि ते बदलता येत नाही

journal.cli.segment.help.inspect = वापर: { $syntax }{ $break }{ $break }पोझिशनल आर्ग्युमेंट:{ $break }{ $option_3 }भागाचा पाथ: { $example_path } (उदा.{ $break }{ $syntax_line_4 }{ $break }{ $break }पर्याय:{ $break }{ $option_7 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $break }{ $option_8 }{ $json_format } म्हणून आउटपुट द्या

journal.cli.segment.help.list = वापर: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $break }पोझिशनल आर्ग्युमेंट:{ $break }{ $option_5 }{ $day_format } स्वरूपातील दिवस{ $break }{ $break }पर्याय:{ $break }{ $option_8 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $break }{ $option_9 }ठरावीक स्ट्रीमपुरते फिल्टर करा{ $break }{ $option_10 }{ $json_format } म्हणून आउटपुट द्या

journal.cli.segment.help.move = वापर: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $syntax_line_3 }{ $break }{ $break }पोझिशनल आर्ग्युमेंट:{ $break }{ $option_6 }भागाचा पाथ: { $example_path } (उदा.{ $break }{ $syntax_line_7 }{ $break }{ $break }पर्याय:{ $break }{ $option_10 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $break }{ $option_11 }नवीन दिवस ({ $day_format }){ $break }{ $option_12 }नवीन वेळ ({ $time_format }), मूळ कालावधी तसाच ठेवून{ $break }{ $option_13 }कोणताही बदल न करता आराखडा दाखवा{ $break }{ $option_14 }सविस्तर प्रगती दाखवा

journal.cli.segment.help.move.limits = ज्या रेकॉर्डिंगच्या मूळ फाइल तुमच्या बॅकअपमध्ये हलवल्या आहेत, त्या परत येईपर्यंत ते रेकॉर्डिंग हलवता येत नाही: आधी त्या तारखेसह `{ $command }` चालवा. ग्लो नवीन ठिकाणी हलवता येत नाही, फक्त तो पहिल्यांदा जेथे होता तेथे परत नेता येतो.

journal.cli.segment.help.top = वापर: { $syntax }{ $break }{ $break }जर्नलमधील भाग तपासून पहा आणि व्यवस्थापित करा{ $break }{ $break }पोझिशनल आर्ग्युमेंट:{ $break }{ $syntax_line_5 }{ $break }{ $option_6 }दिवसाचे भाग सूचीत दाखवा{ $break }{ $option_7 }भागाचा मेटाडेटा दाखवा{ $break }{ $option_8 }भागाची अखंडता पडताळा{ $break }{ $option_9 }भाग दुसऱ्या दिवशी किंवा वेळी हलवा{ $break }{ $break }पर्याय:{ $break }{ $option_12 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $break }{ $option_13 }सविस्तर आउटपुट चालू करा{ $break }{ $option_14 }डीबग लॉगिंग चालू करा

journal.cli.segment.help.verify = वापर: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $break }पोझिशनल आर्ग्युमेंट:{ $break }{ $option_4 }भागाचा पाथ: { $example_path }{ $break }{ $break }पर्याय:{ $break }{ $option_7 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $break }{ $option_8 }दिवसाचे सर्व भाग पडताळा{ $break }{ $option_9 }{ $json_format } म्हणून आउटपुट द्या

journal.cli.segment.identity.default = भागांची सूची नाकारली: "{ $default_stream }" हे नाव असलेली स्ट्रीम डिरेक्टरी नोंदीची ओळख म्हणून लिहिता येत नाही: { $path }

journal.cli.segment.identity.duplicate = भागांची सूची नाकारली: अनेक भाग { $stream } स्ट्रीमची { $key } की शेअर करतात

journal.cli.segment.identity.encoding = भागांची सूची नाकारली: भागाचा पाथ { $encoding } मध्ये दाखवता येत नाही: { $path }

journal.cli.segment.identity.refused = भागांची सूची नाकारली: { $detail }

journal.cli.segment.inspect.chain = साखळी:

journal.cli.segment.inspect.events = { $quantity ->
    [one] इव्हेंट: { $entries } नोंद
   *[other] इव्हेंट: { $entries } नोंदी
}

journal.cli.segment.inspect.events.tracts = { $quantity ->
    [one] इव्हेंट: { $entries } नोंद ({ $tracts })
   *[other] इव्हेंट: { $entries } नोंदी ({ $tracts })
}

journal.cli.segment.inspect.files = फाइल ({ $count }):

journal.cli.segment.inspect.index.error = निर्देशिका: त्रुटी ({ $error }) - चालवा: { $index_command }

journal.cli.segment.inspect.index.missing = निर्देशिका: नोंद नाही

journal.cli.segment.inspect.index.unavailable = निर्देशिका: उपलब्ध नाही

journal.cli.segment.inspect.indexed = { $quantity ->
    [one] निर्देशिका: नोंद आहे ({ $chunks } तुकडा)
   *[other] निर्देशिका: नोंद आहे ({ $chunks } तुकडे)
}

journal.cli.segment.inspect.next = पुढील: { $next }

journal.cli.segment.inspect.next.none = पुढील: (नाही)

journal.cli.segment.inspect.next.tail = पुढील: (शेवट)

journal.cli.segment.inspect.path = भाग: { $path }

journal.cli.segment.inspect.prev = मागील: { $previous }

journal.cli.segment.inspect.prev.missing = मागील: { $path } [नाही]

journal.cli.segment.inspect.prev.none = मागील: (नाही)

journal.cli.segment.inspect.size = आकार: { $size }

journal.cli.segment.inspect.stream = स्ट्रीम:  { $stream }

journal.cli.segment.inspect.stream.seq = स्ट्रीम:  { $stream } (seq { $sequence })

journal.cli.segment.inspect.talents = प्रोसेसिंग मॉड्यूल ({ $count }):

journal.cli.segment.inspect.time = वेळ:    { $range } ({ $seconds } से)

journal.cli.segment.list.heading.dur = अवधी

journal.cli.segment.list.heading.files = फाइल

journal.cli.segment.list.heading.segment = भाग

journal.cli.segment.list.heading.size = आकार

journal.cli.segment.list.heading.stream = स्ट्रीम

journal.cli.segment.list.heading.talents = मॉड्यूल

journal.cli.segment.list.heading.time = वेळ

journal.cli.segment.missing = भाग सापडला नाही: { $path }

journal.cli.segment.move.day.format = { $to_day_flag } चे स्वरूप अवैध आहे: { $to_day } ({ $date_format } अपेक्षित)

journal.cli.segment.move.directory.created = डिरेक्टरी तयार केली: { $path }

journal.cli.segment.move.directory.exists = { $destination } हे ठिकाण आधीच आहे; कोणतेही बदल केले नाहीत

journal.cli.segment.move.directory.failed = पायरी 1 डिरेक्टरी हलवणे अयशस्वी झाले: { $error }; मूळ आणि निर्देशिका अजूनही अधिकृत आहेत

journal.cli.segment.move.directory.moved = डिरेक्टरी हलवली: { $source } -> { $destination }

journal.cli.segment.move.dry = [सराव चाचणी] कोणतेही बदल केले नाहीत

journal.cli.segment.move.events.none = पुन्हा लिहिण्यासाठी { $event_file } नाही

journal.cli.segment.move.events.rewritten = { $quantity ->
    [one] { $event_file } ची { $count } ओळ पुन्हा लिहिली (दिवस: { $source_day }->{ $destination_day }, भाग: { $source }->{ $destination })
   *[other] { $event_file } च्या { $count } ओळी पुन्हा लिहिल्या (दिवस: { $source_day }->{ $destination_day }, भाग: { $source }->{ $destination })
}

journal.cli.segment.move.exists = { $day }/{ $stream } वर { $segment } भाग आधीच आहे. दुसरी वेळ देण्यासाठी { $to_time_flag } वापरा.

journal.cli.segment.move.fail.ambiguous = { $quantity ->
    [one] हलवल्यानंतर पायरी 3 मधील पुढचा भाग दुरुस्त करण्यात विसंगती: संदिग्ध साखळी: { $count } पुढचा भाग दुरुस्त न करता राहिला
   *[other] हलवल्यानंतर पायरी 3 मधील पुढचा भाग दुरुस्त करण्यात विसंगती: संदिग्ध साखळी: { $count } पुढचे भाग दुरुस्त न करता राहिले
}

journal.cli.segment.move.fail.events = हलवल्यानंतर पायरी 2 मधील इव्हेंट पुन्हा लिहिण्यात विसंगती: { $detail }

journal.cli.segment.move.fail.health.marker = हलवल्यानंतर पायरी 6 मधील स्थिती मार्कर अपडेट करण्यात विसंगती: { $detail }

journal.cli.segment.move.fail.search = हलवल्यानंतर पायरी 5 मधील शोध अपडेट करण्यात विसंगती: शोध अपडेट रांगेत ठेवता आले नाही: { $error }

journal.cli.segment.move.fail.successor = हलवल्यानंतर पायरी 3 मधील पुढचा भाग दुरुस्त करण्यात विसंगती: { $detail }

journal.cli.segment.move.fail.tail.locked = हलवल्यानंतर पायरी 4 मधील स्ट्रीमचा शेवट दुरुस्त करण्यात विसंगती: स्ट्रीमची नोंद लॉक करता आली नाही

journal.cli.segment.move.fail.tail.malformed = हलवल्यानंतर पायरी 4 मधील स्ट्रीमचा शेवट दुरुस्त करण्यात विसंगती: स्ट्रीमची नोंद चुकीच्या स्वरूपात आहे

journal.cli.segment.move.fail.tail.no.record = हलवल्यानंतर पायरी 4 मधील स्ट्रीमचा शेवट दुरुस्त करण्यात विसंगती: स्ट्रीमची नोंद नाही; ओळख पुन्हा तयार केली नाही

journal.cli.segment.move.fail.tail.write = हलवल्यानंतर पायरी 4 मधील स्ट्रीमचा शेवट दुरुस्त करण्यात विसंगती: एकाच वेळी पूर्ण बदल करता आला नाही

journal.cli.segment.move.held.changed = हलवण्याची प्रक्रिया सुरू असताना यानंतर दुसरे रेकॉर्डिंग आले किंवा पुढचे रेकॉर्डिंग हलवले गेले. काहीही बदलले नाही. तीच कमांड पुन्हा चालवा.

journal.cli.segment.move.held.destination = { $path } येथील एका रेकॉर्डिंगमधून बॅकअपमध्ये हलवलेल्या मूळ फाइल तुमच्या बॅकअपमध्ये अजून आहेत, त्यामुळे तेथे काहीही हलवता येत नाही. काहीही बदलले नाही. दुसरा दिवस किंवा वेळ निवडा. तुम्ही एखादे रेकॉर्डिंग येथे परत हलवत असल्यास आधी मदत घ्या आणि तोपर्यंत तुमचा बॅकअप जसा आहे तसाच राहू द्या: तो बंद करू नका किंवा त्याचे ठिकाण बदलू नका.

journal.cli.segment.move.held.source = { $path } च्या काही मूळ फाइल तुमच्या बॅकअपमध्ये हलवल्या आहेत, आणि हे रेकॉर्डिंग हलवल्यास त्याचा त्यांच्याशी संबंध तुटेल. काहीही बदलले नाही. त्या दिवसाच्या मूळ फाइल परत आणण्यासाठी `{ $command } { $day }` चालवा, मग रेकॉर्डिंग हलवा.

journal.cli.segment.move.held.unknown = { $day } साठी तुमच्या बॅकअपमध्ये काय आहे याची काही नोंद गहाळ आहे किंवा वाचता येत नाही, त्यामुळे हे रेकॉर्डिंग हलवणे सुरक्षित आहे का हे तुमचे जर्नल सांगू शकत नाही. काहीही बदलले नाही. यासाठी मदत घ्या आणि तोपर्यंत तुमचा बॅकअप जसा आहे तसाच राहू द्या: तो बंद करू नका किंवा त्याचे ठिकाण बदलू नका.

journal.cli.segment.move.markers.touched = अपडेट केलेले स्थिती मार्कर: { $days }

journal.cli.segment.move.no.duration = मूळ भागाच्या कीमध्ये कालावधी नाही

journal.cli.segment.move.no.marker = मूळ भागामध्ये { $stream_file } नाही

journal.cli.segment.move.no.slot = { $to_day } रोजी { $destination_segment } जवळ भागासाठी जागा उपलब्ध नाही

journal.cli.segment.move.plan = हलवणे: { $source } -> { $destination }

journal.cli.segment.move.plan.ambiguous = { $quantity ->
    [one] दुरुस्त करायचा पुढचा भाग: (संदिग्ध: { $count } पुढचा भाग)
   *[other] दुरुस्त करायचा पुढचा भाग: (संदिग्ध: { $count } पुढचे भाग)
}

journal.cli.segment.move.plan.events = { $event_file } मधील ओळी: { $count }

journal.cli.segment.move.plan.index = निर्देशिकेतील तुकडे: { $chunks }

journal.cli.segment.move.plan.index.error = निर्देशिका वाचताना त्रुटी: { $error } (हटवून पुन्हा निर्देशिका तयार करण्याचा प्रयत्न केला जाईल; चालवा: { $index_command })

journal.cli.segment.move.plan.markers = स्थिती मार्कर: { $source_day }, { $destination_day }

journal.cli.segment.move.plan.successor = दुरुस्त करायचा पुढचा भाग: { $path }

journal.cli.segment.move.plan.tail = दुरुस्त करायचा पुढचा भाग: (नाही - स्ट्रीमचा शेवट)

journal.cli.segment.move.running = हलवणे सुरू आहे...

journal.cli.segment.move.same = मूळ आणि नवीन ठिकाण एकच आहे

journal.cli.segment.move.search.queued = शोध अपडेट रांगेत ठेवले

journal.cli.segment.move.stream.mismatch = स्ट्रीम जुळत नाही: पाथमध्ये '{ $path_stream }' आहे पण { $stream_file } मध्ये '{ $marker_stream }' आहे

journal.cli.segment.move.stream.rebuilt = स्ट्रीमची स्थिती पुन्हा तयार केली: { $stream }

journal.cli.segment.move.successor.none = दुरुस्त करण्यासाठी पुढचा भाग नाही (स्ट्रीमचा शेवट)

journal.cli.segment.move.successor.patched = पुढचा भाग दुरुस्त केला: { $path }

journal.cli.segment.move.talents = { $command } प्रभावित दिवसांवर रोजचे प्रोसेसिंग मॉड्यूल पुन्हा चालवेल

journal.cli.segment.move.time.format = { $to_time_flag } चे स्वरूप अवैध आहे: { $time } ({ $time_format } अपेक्षित)

journal.cli.segment.path.syntax = भागाचा पाथ { $path_form } असा असावा (उदा. { $example })

journal.cli.segment.relocation.deleted = हा भाग त्याच्या मालकांनी हटवला होता

journal.cli.segment.relocation.glow = हा ग्लो आहे, आणि ग्लो नवीन ठिकाणी हलवता येत नाही, फक्त तो पहिल्यांदा जेथे होता तेथे परत नेता येतो. काहीही बदलले नाही.

journal.cli.segment.relocation.location = भागाचे स्थान ठरवलेल्या बदलाशी जुळत नाही

journal.cli.segment.relocation.marker = मार्कर वाचता आला नाही

journal.cli.segment.relocation.successor = पुढील रेकॉर्डिंग आता याच्यानंतर येत नाही, त्यामुळे पुढचे रेकॉर्डिंग जसे होते तसेच ठेवले

journal.cli.segment.status.pass = यशस्वी

journal.cli.segment.verify.day.result = { $quantity ->
    [one] सारांश: { $total } पैकी { $passed } तपासणी यशस्वी झाली
   *[other] सारांश: { $total } पैकी { $passed } तपासण्या यशस्वी झाल्या
}

journal.cli.segment.verify.input = { $verb } साठी भागाचा पाथ किंवा { $day_flag } आवश्यक आहे

journal.cli.segment.verify.result = { $quantity ->
    [one] { $total } पैकी { $passed } तपासणी यशस्वी झाली
   *[other] { $total } पैकी { $passed } तपासण्या यशस्वी झाल्या
}

journal.cli.sol.call.activities.day.invalid = त्रुटी: अवैध दिवस '{ $value }'

journal.cli.sol.call.activities.day.missing = त्रुटी: दिवस आवश्यक आहे (आर्ग्युमेंट म्हणून द्या किंवा { $literal_1 } सेट करा).

journal.cli.sol.call.activities.empty = कोणतीही ॲक्टिव्हिटी आढळली नाही.

journal.cli.sol.call.activities.exists = त्रुटी: ॲक्टिव्हिटी आधीच आहे: { $detail }

journal.cli.sol.call.activities.facet.missing = त्रुटी: पैलू आवश्यक आहे (आर्ग्युमेंट म्हणून द्या किंवा { $literal_1 } सेट करा).

journal.cli.sol.call.activities.facet.unknown = त्रुटी: '{ $facet }' पैलूसाठी अज्ञात ॲक्टिव्हिटी: { $activity_type }

journal.cli.sol.call.activities.kind.option = त्रुटी: { $literal_1 } आवश्यक आहे.

journal.cli.sol.call.activities.kind.required = त्रुटी: ॲक्टिव्हिटी आवश्यक आहे.

journal.cli.sol.call.activities.participation.array = त्रुटी: { $literal_1 } ॲरे असले पाहिजे

journal.cli.sol.call.activities.participation.confidence = त्रुटी: { $literal_1 }[{ $index }] '{ $literal_2 }' संख्या असली पाहिजे

journal.cli.sol.call.activities.participation.context = त्रुटी: { $literal_1 }[{ $index }] '{ $literal_2 }' स्ट्रिंग असली पाहिजे

journal.cli.sol.call.activities.participation.name = त्रुटी: { $literal_1 }[{ $index }] साठी रिकामी नसलेली '{ $literal_2 }' स्ट्रिंग आवश्यक आहे

journal.cli.sol.call.activities.participation.object = त्रुटी: { $literal_1 }[{ $index }] ऑब्जेक्ट असले पाहिजे

journal.cli.sol.call.activities.participation.role = त्रुटी: { $literal_1 }[{ $index }] मध्ये अवैध भूमिका '{ $role }' आहे (यापैकी एक असली पाहिजे: ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }'])

journal.cli.sol.call.activities.participation.source = त्रुटी: { $literal_1 }[{ $index }] मध्ये अवैध स्रोत '{ $source }' आहे (यापैकी एक असला पाहिजे: ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }', '{ $literal_6 }'])

journal.cli.sol.call.activities.patch.disallowed = त्रुटी: बदलण्यास परवानगी नसलेली फील्ड: { $fields }

journal.cli.sol.call.activities.patch.empty = त्रुटी: अपडेट पेलोडमध्ये किमान एक बदलता येणारे फील्ड असले पाहिजे.

journal.cli.sol.call.activities.range.options = त्रुटी: { $literal_1 } हे { $literal_2 }/{ $literal_3 } सोबत वापरता येत नाही.

journal.cli.sol.call.activities.range.reversed = त्रुटी: { $literal_1 } ({ $end_day }) हे { $literal_2 } ({ $start_day }) च्या आधी असू शकत नाही

journal.cli.sol.call.activities.segment.invalid = त्रुटी: अवैध { $literal_1 } '{ $segment }' ({ $literal_2 } अपेक्षित)

journal.cli.sol.call.activities.source.create = त्रुटी: { $literal_1 } हे '{ $literal_2 }' असले पाहिजे.

journal.cli.sol.call.activities.source.list = त्रुटी: { $literal_1 } हे '{ $literal_2 }' किंवा '{ $literal_3 }' असले पाहिजे.

journal.cli.sol.call.activities.span.absent = ॲक्टिव्हिटी सापडली नाही: { $span_id }

journal.cli.sol.call.activities.span.missing = त्रुटी: '{ $literal_1 }' हे आर्ग्युमेंट गहाळ आहे.

journal.cli.sol.call.activities.stdin.json = त्रुटी: stdin वर अवैध { $literal_1 }: { $error }

journal.cli.sol.call.activities.stdin.object = त्रुटी: stdin वर { $literal_1 } ऑब्जेक्ट अपेक्षित आहे.

journal.cli.sol.call.activities.title.option = त्रुटी: { $literal_1 } आवश्यक आहे.

journal.cli.sol.call.activities.title.required = त्रुटी: शीर्षक आवश्यक आहे.

journal.cli.sol.call.body.coverage = कालावधी: { $start } ते { $end }

journal.cli.sol.call.body.day = दिवस: { $day }

journal.cli.sol.call.body.days = दिवस: { $days }

journal.cli.sol.call.body.entries = नोंदी: { $count }

journal.cli.sol.call.body.imports = इंपोर्ट: { $imported }

journal.cli.sol.call.body.range = कालावधी: { $start } ते { $end }

journal.cli.sol.call.body.sources = स्रोत: { $sources }

journal.cli.sol.call.body.unreadable = शरीर ॲपचा प्रतिसाद वाचता आला नाही.

journal.cli.sol.call.facets.accepted = '{ $name_key }' हे सुचवलेले पैलू नाव '{ $facet }' म्हणून स्वीकारले.

journal.cli.sol.call.facets.action = '{ $name_key }' साठी { $action } चा निकाल: { $result }

journal.cli.sol.call.facets.already.accepted = '{ $name_key }' हे सुचवलेले पैलू नाव आधीच स्वीकारले आहे.

journal.cli.sol.call.facets.already.dismissed = '{ $name_key }' हे सुचवलेले पैलू नाव आधीच डिसमिस केले आहे.

journal.cli.sol.call.facets.candidate = { $name }  [{ $status }]  संख्या={ $count }  शेवटचे={ $day }

journal.cli.sol.call.facets.dismissed = '{ $name_key }' हे सुचवलेले पैलू नाव डिसमिस केले.

journal.cli.sol.call.facets.empty = कोणतीही सुचवलेली पैलू नावे आढळली नाहीत.

journal.cli.sol.call.thinking.attestation.expires = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.observed = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.reason = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.state = { $field_key }: { $value }

journal.cli.sol.call.thinking.continuing = क्रिया सर्व्हरवर सुरू राहते; { $literal_1 } तिची प्रगती दाखवते.

journal.cli.sol.call.thinking.enabled = { $field_key }: { $value }

journal.cli.sol.call.thinking.ended = गोपनीय प्रोसेसिंग चालू न करता क्रिया संपली; { $literal_1 } तपासा.

journal.cli.sol.call.thinking.key.set = की सेट आहे

journal.cli.sol.call.thinking.lane = सक्रिय पर्याय: { $lane }

journal.cli.sol.call.thinking.next = पुढील: { $literal_1 }

journal.cli.sol.call.thinking.not.ready = तयार नाही

journal.cli.sol.call.thinking.operation = क्रिया: { $operation_phase }

journal.cli.sol.call.thinking.portal = ब्राउझरमध्ये पुढे सुरू ठेवा { $arrow } { $url }

journal.cli.sol.call.thinking.provenance = { $field_key }: { $value }

journal.cli.sol.call.thinking.ready = तयार

journal.cli.sol.call.thinking.subscribe = { $field_key }: { $url }

journal.cli.sol.call.transcripts.actionable = { $marker } कृतीयोग्य: { $literal_1 }

journal.cli.sol.call.transcripts.day.totals = { $day }  ट्रान्सक्रिप्ट:{ $n_transcripts } स्क्रीनवरून वाचलेले:{ $n_percepts }

journal.cli.sol.call.transcripts.full.raw = त्रुटी: { $literal_1 } आणि { $literal_2 } एकत्र वापरता येत नाहीत.

journal.cli.sol.call.transcripts.heading.percepts = स्क्रीनवरून वाचलेले:

journal.cli.sol.call.transcripts.heading.transcripts = ट्रान्सक्रिप्ट:

journal.cli.sol.call.transcripts.length.integer = त्रुटी: { $literal_1 } पर्यायासाठी पूर्णांक आवश्यक आहे.

journal.cli.sol.call.transcripts.max.integer = त्रुटी: { $literal_1 } पर्यायासाठी पूर्णांक आवश्यक आहे.

journal.cli.sol.call.transcripts.month.empty = { $month } साठी डेटा नाही.

journal.cli.sol.call.transcripts.none = (काही नाही)

journal.cli.sol.call.transcripts.pending = { $count ->
    [one] { $indent }{ $start } - { $end } ({ $display_count } भाग बाकी, सुरुवात: { $starts })
   *[other] { $indent }{ $start } - { $end } ({ $display_count } भाग बाकी, सुरुवात: { $starts })
}

journal.cli.sol.call.transcripts.range.flags = त्रुटी: { $literal_1 }, { $literal_2 } आणि { $literal_3 }/{ $literal_4 } एकत्र वापरता येत नाहीत.

journal.cli.sol.call.transcripts.segments.empty = कोणतेही भाग नाहीत.

journal.cli.sol.call.transcripts.source.flags = त्रुटी: { $literal_1 }/{ $literal_2 } हे स्वतंत्र स्रोत फ्लॅगसोबत एकत्र वापरता येत नाहीत.

journal.cli.sol.call.transcripts.speakers.heading = { $day }/{ $stream }/{ $segment } साठी वक्ते:

journal.cli.sol.call.transcripts.start.invalid = त्रुटी: सुरू होण्याची वेळ { $literal_1 } स्वरूपात असली पाहिजे.

journal.cli.sol.call.transcripts.tag.owner = { $marker } कृतीयोग्य नाही: { $literal_1 }

journal.cli.sol.call.transcripts.total.days = { $count ->
    [one] एकूण: डेटा असलेला { $display_count } दिवस
   *[other] एकूण: डेटा असलेले { $display_count } दिवस
}

journal.cli.sol.call.transcripts.truncated = [कापलेले: एकूण { $total } बाइट्स, { $literal_1 } { $maximum }]

journal.cli.sol.call.transcripts.unknown.voice = अज्ञात आवाज

journal.cli.sol.call.typer.error = त्रुटी

journal.cli.sol.call.typer.missing.argument = '{ $name }' हे आर्ग्युमेंट गहाळ आहे.

journal.cli.sol.call.typer.missing.option = '{ $option }' हा पर्याय गहाळ आहे.

journal.cli.sol.call.typer.try = मदतीसाठी '{ $command } { $literal_1 }' वापरून पहा.

journal.cli.sol.dispatch.unsupported.command = सपोर्ट नसलेली कमांड.

journal.cli.sol.entities.accept.merge.candidate.accept.result.for = { $source_slug } -> { $target_slug } साठी स्वीकारण्याचा निकाल: { $status }

journal.cli.sol.entities.accept.merge.candidate.accepted.merge.candidate = सुचवलेले एकत्रीकरण स्वीकारले: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.candidate.already.accepted = सुचवलेले एकत्रीकरण आधीच स्वीकारले आहे: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.is.permanent = { $merge_id } हे एकत्र करणे कायमचे आहे.

journal.cli.sol.entities.aka.added.alias.to = '{ $resolved_name }' ला '{ $aka_value }' हे उपनाम जोडले.

journal.cli.sol.entities.aka.alias.already.exists.for = '{ $resolved_name }' साठी '{ $aka_value }' हे उपनाम आधीच आहे.

journal.cli.sol.entities.aka.alias.is.the.first.word = '{ $aka_value }' हे '{ $resolved_name }' चा पहिला शब्द आहे (वगळले).

journal.cli.sol.entities.ambiguities.error.status.must.be.open = त्रुटी: { $option_status } हे open किंवा resolved असले पाहिजे.

journal.cli.sol.entities.ambiguities.from = { $spacing_2 }स्रोत: { $sources }

journal.cli.sol.entities.ambiguities.no.entity.ambiguities.found = घटकांमधील कोणतीही संदिग्धता आढळली नाही.

journal.cli.sol.entities.ambiguities.scope.tier = { $ambiguity_id }{ $spacing_2 }{ $name }{ $spacing_2 }[{ $status }]{ $spacing_2 }scope={ $scope }{ $spacing_2 }tier={ $tier }

journal.cli.sol.entities.ambiguities.score = { $spacing_2 }- { $candidate } score={ $score }

journal.cli.sol.entities.attach.entity.already.attached = '{ $entity }' हा घटक आधीच जोडलेला आहे.

journal.cli.sol.entities.attach.entity.attached = '{ $entity }' हा घटक जोडला.

journal.cli.sol.entities.busy = हा घटक सध्या व्यस्त असल्यामुळे अपडेट करता आला नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.cli.sol.entities.delete.approval = हटवल्याने घटक आणि त्याच्या पैलूंच्या जोडण्या ट्रॅशमध्ये जातात; { $option_erase } ने तो कायमचा मिटतो. मालकांनी मंजुरी दिल्यावर ते { $option_yes } सह पुन्हा चालवा.

journal.cli.sol.entities.delete.entity.erased = '{ $entity_id }' मिटवले.

journal.cli.sol.entities.delete.entity.error.wasn.t.deleted = त्रुटी: '{ $entity_id }' हटवले नाही: { $reason }.

journal.cli.sol.entities.delete.failed.without.reason.error.wasn.t.deleted.it = त्रुटी: '{ $entity_id }' हटवले नाही.

journal.cli.sol.entities.detect.entity.detected.for = { $day } साठी '{ $entity_name }' हा घटक आढळला.

journal.cli.sol.entities.dismiss.merge.candidate.dismiss.result.for = { $source_slug } -> { $target_slug } साठी डिसमिस करण्याचा निकाल: { $status }

journal.cli.sol.entities.dismiss.merge.candidate.dismissed.merge.candidate = सुचवलेले एकत्रीकरण डिसमिस केले: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.dismiss.merge.candidate.merge.candidate.already.dismissed = सुचवलेले एकत्रीकरण आधीच डिसमिस केले आहे: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found = त्रुटी: '{ $query }' हा घटक सापडला नाही.

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found.did = त्रुटी: '{ $query }' हा घटक सापडला नाही. तुम्हाला हे म्हणायचे होते का: { $labels }

journal.cli.sol.entities.edge.resolution.without.query.empty.error.entity.entity.not.found = त्रुटी: 'घटक' सापडला नाही.

journal.cli.sol.entities.edge.resolution.without.query.suggestions.error.entity.entity.not.found = त्रुटी: 'घटक' सापडला नाही. तुम्हाला हे म्हणायचे होते का: { $labels }

journal.cli.sol.entities.edges.unavailable = संबंध सध्या उपलब्ध नाहीत.

journal.cli.sol.entities.entity.error.error.entity.is.hidden = त्रुटी: '{ $name }' हा घटक लपवलेला आहे.

journal.cli.sol.entities.entity.error.error.entity.not.found = त्रुटी: '{ $name }' हा घटक सापडला नाही.

journal.cli.sol.entities.entity.error.error.invalid.entity.type = त्रुटी: अवैध घटक प्रकार '{ $entity_type }'.

journal.cli.sol.entities.entity.versions.merge = { $spacing_2 }merge={ $merge_id } ({ $description })

journal.cli.sol.entities.entity.versions.no.identity.history.for = { $entity } साठी कोणताही ओळख इतिहास नाही.

journal.cli.sol.entities.entity.versions.unknown.no.identity.history.for.entity = घटकासाठी कोणताही ओळख इतिहास नाही.

journal.cli.sol.entities.error.without.name.hidden.error.entity.entity.is.hidden = त्रुटी: 'घटक' लपवलेला आहे.

journal.cli.sol.entities.evidence.default.day.unknown.day = अज्ञात-दिवस

journal.cli.sol.entities.evidence.kind.missing.unknown = अज्ञात

journal.cli.sol.entities.history.all.evidence.rows.for = { $quantity ->
    [one] { $entity_id } <-> { $peer } साठी { $total } पुराव्याची ओळ:
   *[other] { $entity_id } <-> { $peer } साठी { $total } पुराव्याच्या ओळी:
}

journal.cli.sol.entities.history.no.recorded.connection.history.between = { $entity_id } आणि { $peer } यांच्यात नोंदलेला कोणताही संबंध इतिहास नाही.

journal.cli.sol.entities.history.no.visible.rows = { $quantity ->
    [one] { $entity_id } <-> { $peer } साठी { $total } पुराव्याची ओळ (0 दाखवत आहे):
   *[other] { $entity_id } <-> { $peer } साठी { $total } पुराव्याच्या ओळी (0 दाखवत आहे):
}

journal.cli.sol.entities.history.range.evidence.rows.for.showing = { $quantity ->
    [one] { $entity_id } <-> { $peer } साठी { $total } पुराव्याची ओळ ({ $first }-{ $last } दाखवत आहे):
   *[other] { $entity_id } <-> { $peer } साठी { $total } पुराव्याच्या ओळी ({ $first }-{ $last } दाखवत आहे):
}

journal.cli.sol.entities.list.attached.attached.entities = { $quantity ->
    [one] { $count } जोडलेला घटक:
   *[other] { $count } जोडलेले घटक:
}

journal.cli.sol.entities.list.detected.detected.for.entities = { $quantity ->
    [one] { $day } साठी { $count } घटक आढळला:
   *[other] { $day } साठी { $count } घटक आढळले:
}

journal.cli.sol.entities.list.hidden.hidden = { $spacing_2 }- { $name } लपवलेला ({ $entity_type }): { $description }

journal.cli.sol.entities.list.no.entities.found = कोणतेही घटक आढळले नाहीत.

journal.cli.sol.entities.list.visible.row = { $spacing_2 }- { $name } ({ $entity_type }): { $description }

journal.cli.sol.entities.merge.approval = एकत्र करणे पूर्ववत करता येत नाही. { $option_commit } शिवाय त्याचा प्रीव्ह्यू पहा, मग मालकांनी मंजुरी दिल्यावर ते { $option_commit } { $option_yes } सह पुन्हा चालवा.

journal.cli.sol.entities.merge.candidates.facet.detections.needs.last = { $source } -> { $target }{ $spacing_2 }[{ $status }]{ $spacing_2 }facet={ $facet }{ $spacing_2 }detections={ $detections }{ $spacing_2 }needs={ $needs }{ $spacing_2 }last={ $last }

journal.cli.sol.entities.merge.candidates.no.merge.candidates.found = कोणतीही सुचवलेली एकत्रीकरणे आढळली नाहीत.

journal.cli.sol.entities.merge.failure.default.error.operation.failed = त्रुटी: क्रिया अयशस्वी झाली

journal.cli.sol.entities.merge.preview.aliases.added = { $spacing_2 }जोडलेली उपनामे: { $aliases }

journal.cli.sol.entities.merge.preview.emails.added = { $spacing_2 }जोडलेले ईमेल: { $emails }

journal.cli.sol.entities.merge.preview.facet.links.moved.merged = { $spacing_2 }पैलूच्या जोडण्या: { $moved } हलवल्या, { $merged } एकत्र केल्या

journal.cli.sol.entities.merge.preview.merge.preview = एकत्र करण्याचा प्रीव्ह्यू:

journal.cli.sol.entities.merge.preview.observations.moved = { $spacing_2 }हलवलेल्या नोंदी: { $observations }

journal.cli.sol.entities.merge.preview.segment.update.errors = { $spacing_2 }भाग अपडेट त्रुटी: { $errors }

journal.cli.sol.entities.merge.preview.speaker.labels.updated.labels.corrections = { $quantity ->
    [one] { $corrections_quantity ->
        [one] { $spacing_2 }अपडेट केलेली वक्त्यांची लेबले: { $labels } लेबल, { $corrections } दुरुस्ती
       *[other] { $spacing_2 }अपडेट केलेली वक्त्यांची लेबले: { $labels } लेबल, { $corrections } दुरुस्त्या
    }
   *[other] { $corrections_quantity ->
        [one] { $spacing_2 }अपडेट केलेली वक्त्यांची लेबले: { $labels } लेबले, { $corrections } दुरुस्ती
       *[other] { $spacing_2 }अपडेट केलेली वक्त्यांची लेबले: { $labels } लेबले, { $corrections } दुरुस्त्या
    }
}

journal.cli.sol.entities.merge.preview.this.preview.covers.alias.and = { $spacing_2 }या प्रीव्ह्यूमध्ये उपनाम आणि ईमेल जोडणी येते; एकत्र करण्याने पैलूच्या जोडण्या, नोट्स, वक्त्यांची लेबले आणि आवाजाचे नमुनेही बदलू शकतात.

journal.cli.sol.entities.merge.preview.voice.samples.moved.added.total = { $spacing_2 }आवाजाचे नमुने हलवले: { $added } जोडले, एकूण { $total }

journal.cli.sol.entities.move.entity.error.facet.from.does.not = त्रुटी: '{ $from_facet }' ({ $option_from }) हा पैलू अस्तित्वात नाही.

journal.cli.sol.entities.move.entity.error.facet.to.does.not = त्रुटी: '{ $to_facet }' ({ $option_to }) हा पैलू अस्तित्वात नाही.

journal.cli.sol.entities.move.entity.moved.entity.from.to = '{ $entity_name }' हा घटक '{ $from_facet }' मधून '{ $to_facet }' मध्ये हलवला.

journal.cli.sol.entities.neighbor.count = count={ $count }

journal.cli.sol.entities.neighbor.kinds = kinds={ $kinds }

journal.cli.sol.entities.neighbor.score = score={ $score }

journal.cli.sol.entities.network.all.recorded.connections.for = { $quantity ->
    [one] { $entity_id } साठी { $total } नोंदलेला संबंध:
   *[other] { $entity_id } साठी { $total } नोंदलेले संबंध:
}

journal.cli.sol.entities.network.directed.both.directed.out.in = directed=out:{ $out_count }, in:{ $in_count }

journal.cli.sol.entities.network.directed.in.directed.in = directed=in:{ $in_count }

journal.cli.sol.entities.network.directed.out.directed.out = directed=out:{ $out_count }

journal.cli.sol.entities.network.limited.recorded.connections.for.showing = { $quantity ->
    [one] { $entity_id } साठी { $total } नोंदलेला संबंध ({ $shown } दाखवत आहे):
   *[other] { $entity_id } साठी { $total } नोंदलेले संबंध ({ $shown } दाखवत आहे):
}

journal.cli.sol.entities.network.no.recorded.connections.for = { $entity_id } साठी कोणतेही नोंदलेले संबंध नाहीत.

journal.cli.sol.entities.network.seen.range.seen = seen={ $first }..{ $last }

journal.cli.sol.entities.network.seen.seen = seen={ $day }

journal.cli.sol.entities.observation.error.couldn.t.read.the.moments = '{ $name }' साठी सेव्ह केलेले क्षण वाचता आले नाहीत: फाइलमधील ओळ { $line_str } वैध नाही. काहीही बदलले नाही.

journal.cli.sol.entities.observations.newest.moments.for.in.newest.first = { $quantity ->
    [one] '{ $facet }' मधील '{ $name }' साठी { $total } क्षण, नवीनतम आधी:
   *[other] '{ $facet }' मधील '{ $name }' साठी { $total } क्षण, नवीनतम आधी:
}

journal.cli.sol.entities.observations.nothing.with.yet = { $resolved_name } सोबत अजून काही नाही.

journal.cli.sol.entities.observations.oldest.moments.for.in.oldest.first = { $quantity ->
    [one] '{ $facet }' मधील '{ $name }' साठी { $total } क्षण, सर्वात जुने आधी:
   *[other] '{ $facet }' मधील '{ $name }' साठी { $total } क्षण, सर्वात जुने आधी:
}

journal.cli.sol.entities.observations.partial.most.recent.showing.the.most.recent.of = '{ $name }' साठी { $total } पैकी सर्वात अलीकडचे { $shown } क्षण दाखवत आहे. सर्व पाहण्यासाठी { $option_all } जोडा.

journal.cli.sol.entities.observations.partial.oldest.showing.the.oldest.of.moments = '{ $name }' साठी { $total } पैकी सर्वात जुने { $shown } क्षण दाखवत आहे. सर्व पाहण्यासाठी { $option_all } जोडा.

journal.cli.sol.entities.observe.added.added.moments.for.in = { $quantity ->
    [one] जोडले. '{ $facet }' मधील '{ $name }' साठी { $count } क्षण.
   *[other] जोडले. '{ $facet }' मधील '{ $name }' साठी { $count } क्षण.
}

journal.cli.sol.entities.observe.your.journal.already.holds.that = तुमच्या जर्नलकडे '{ $resolved_name }' साठी तो क्षण आधीच आहे. काहीही जोडले नाही.

journal.cli.sol.entities.overview.all.network.overview.edges.across.entities = { $quantity ->
    [one] { $entities_quantity ->
        [one] नेटवर्क आढावा: { $entities } घटकामधील { $edges } जोडणारी रेषा:
       *[other] नेटवर्क आढावा: { $entities } घटकांमधील { $edges } जोडणारी रेषा:
    }
   *[other] { $entities_quantity ->
        [one] नेटवर्क आढावा: { $entities } घटकामधील { $edges } जोडणाऱ्या रेषा:
       *[other] नेटवर्क आढावा: { $entities } घटकांमधील { $edges } जोडणाऱ्या रेषा:
    }
}

journal.cli.sol.entities.overview.kinds = प्रकार: { $kinds }

journal.cli.sol.entities.overview.limited.network.overview.edges.across.entities = { $quantity ->
    [one] { $entities_quantity ->
        [one] नेटवर्क आढावा: { $entities } घटकामधील { $edges } जोडणारी रेषा ({ $shown } दाखवत आहे):
       *[other] नेटवर्क आढावा: { $entities } घटकांमधील { $edges } जोडणारी रेषा ({ $shown } दाखवत आहे):
    }
   *[other] { $entities_quantity ->
        [one] नेटवर्क आढावा: { $entities } घटकामधील { $edges } जोडणाऱ्या रेषा ({ $shown } दाखवत आहे):
       *[other] नेटवर्क आढावा: { $entities } घटकांमधील { $edges } जोडणाऱ्या रेषा ({ $shown } दाखवत आहे):
    }
}

journal.cli.sol.entities.overview.no.recorded.connections.in.the = जोडणाऱ्या रेषांच्या निर्देशिकेत कोणतेही नोंदलेले संबंध नाहीत.

journal.cli.sol.entities.overview.type = type={ $entity_type }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.recorded = सुचवलेले एकत्रीकरण नोंदवले: { $source } -> { $target }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.updated.status = सुचवलेले एकत्रीकरण अपडेट केले: { $source } -> { $target } (स्थिती: { $status })

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.member = त्रुटी: आवश्यक पर्याय { $option_member_id } गहाळ आहे

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.revision = त्रुटी: आवश्यक पर्याय { $option_revision } गहाळ आहे

journal.cli.sol.entities.resolve.ambiguity.group.refusing.to.resolve.this.ambiguity = { $option_yes } शिवाय हा संदिग्धता गट सोडवण्यास नकार दिला आहे.

journal.cli.sol.entities.resolve.ambiguity.group.resolved.ambiguities.to = { $quantity ->
    [one] { $count } संदिग्धता { $entity_id } म्हणून सोडवली.
   *[other] { $count } संदिग्धता { $entity_id } म्हणून सोडवल्या.
}

journal.cli.sol.entities.resolve.ambiguity.refusing.to.resolve.this.ambiguity = { $option_yes } शिवाय ही संदिग्धता सोडवण्यास नकार दिला आहे.

journal.cli.sol.entities.resolve.ambiguity.resolved.to.at = { $ambiguity_id } हे { $resolved_at } रोजी { $entity_id } म्हणून सोडवले.

journal.cli.sol.entities.resolve.day.error.day.is.required.pass = त्रुटी: दिवस आवश्यक आहे (आर्ग्युमेंट म्हणून द्या किंवा { $literal_sol_day } सेट करा).

journal.cli.sol.entities.resolve.error.error.entity.is.hidden = त्रुटी: '{ $blocked_name }' हा घटक लपवलेला आहे.

journal.cli.sol.entities.resolve.error.error.entity.not.found.did = त्रुटी: '{ $entity }' हा घटक सापडला नाही. तुम्हाला हे म्हणायचे होते का: { $names }

journal.cli.sol.entities.resolve.error.error.entity.not.found.in = त्रुटी: '{ $facet }' पैलूमध्ये '{ $entity }' हा घटक सापडला नाही.

journal.cli.sol.entities.resolve.facet.error.facet.is.required.pass = त्रुटी: पैलू आवश्यक आहे (आर्ग्युमेंट म्हणून द्या किंवा { $literal_sol_facet } सेट करा).

journal.cli.sol.entities.restore.review.error.missing.required.option.ambiguity = त्रुटी: आवश्यक पर्याय { $option_ambiguity_id } गहाळ आहे

journal.cli.sol.entities.restore.review.error.missing.required.option.facet = त्रुटी: आवश्यक पर्याय { $option_facet } गहाळ आहे

journal.cli.sol.entities.restore.review.error.missing.required.option.source = त्रुटी: आवश्यक पर्याय { $option_source_slug } गहाळ आहे

journal.cli.sol.entities.restore.review.error.missing.required.option.target = त्रुटी: आवश्यक पर्याय { $option_target_slug } गहाळ आहे

journal.cli.sol.entities.restore.review.error.target.must.be.ambiguity = त्रुटी: { $literal_target } हे ambiguity किंवा merge_candidate असले पाहिजे

journal.cli.sol.entities.restore.review.refusing.to.restore.review.item = { $option_yes } शिवाय तपासणीचा आयटम रिस्टोअर करण्यास नकार दिला आहे.

journal.cli.sol.entities.restore.review.restored.review.item = { $target } हा तपासणीचा आयटम रिस्टोअर केला.

journal.cli.sol.entities.restore.version.refusing.to.restore.this.identity = { $option_yes } शिवाय ही ओळख आवृत्ती रिस्टोअर करण्यास नकार दिला आहे.

journal.cli.sol.entities.restore.version.restored.from.new.history.version = { $version_id } मधून { $entity_id } रिस्टोअर केले; नवीन इतिहास आवृत्ती { $version }.

journal.cli.sol.entities.review.review.items.ambiguity.card.s = { $quantity ->
    [one] { $ambiguities_quantity ->
        [one] { $candidates_quantity ->
            [one] तपासणीसाठी आयटम: { $cards } संदिग्धता कार्ड, { $ambiguities } बाजूला ठेवलेली संदिग्धता, { $candidates } बाजूला ठेवलेले सुचवलेले एकत्रीकरण.
           *[other] तपासणीसाठी आयटम: { $cards } संदिग्धता कार्ड, { $ambiguities } बाजूला ठेवलेली संदिग्धता, { $candidates } बाजूला ठेवलेली सुचवलेली एकत्रीकरणे.
        }
       *[other] { $candidates_quantity ->
            [one] तपासणीसाठी आयटम: { $cards } संदिग्धता कार्ड, { $ambiguities } बाजूला ठेवलेल्या संदिग्धता, { $candidates } बाजूला ठेवलेले सुचवलेले एकत्रीकरण.
           *[other] तपासणीसाठी आयटम: { $cards } संदिग्धता कार्ड, { $ambiguities } बाजूला ठेवलेल्या संदिग्धता, { $candidates } बाजूला ठेवलेली सुचवलेली एकत्रीकरणे.
        }
    }
   *[other] { $ambiguities_quantity ->
        [one] { $candidates_quantity ->
            [one] तपासणीसाठी आयटम: { $cards } संदिग्धता कार्डे, { $ambiguities } बाजूला ठेवलेली संदिग्धता, { $candidates } बाजूला ठेवलेले सुचवलेले एकत्रीकरण.
           *[other] तपासणीसाठी आयटम: { $cards } संदिग्धता कार्डे, { $ambiguities } बाजूला ठेवलेली संदिग्धता, { $candidates } बाजूला ठेवलेली सुचवलेली एकत्रीकरणे.
        }
       *[other] { $candidates_quantity ->
            [one] तपासणीसाठी आयटम: { $cards } संदिग्धता कार्डे, { $ambiguities } बाजूला ठेवलेल्या संदिग्धता, { $candidates } बाजूला ठेवलेले सुचवलेले एकत्रीकरण.
           *[other] तपासणीसाठी आयटम: { $cards } संदिग्धता कार्डे, { $ambiguities } बाजूला ठेवलेल्या संदिग्धता, { $candidates } बाजूला ठेवलेली सुचवलेली एकत्रीकरणे.
        }
    }
}

journal.cli.sol.entities.search.activity.unreadable = आढळलेल्या घटकाची ॲक्टिव्हिटी वाचता येत नाही. `{ $command }` चालवा, सांगितलेली नोंद दुरुस्त करा आणि पुन्हा प्रयत्न करा.

journal.cli.sol.entities.search.entities = { $quantity ->
    [one] { $count } घटक:
   *[other] { $count } घटक:
}

journal.cli.sol.entities.search.facets = { $spacing_4 }पैलू: { $facets }

journal.cli.sol.entities.search.index.busy = निर्देशिका तयार करणे सुरू असताना घटक शोध उपलब्ध नाही. ते पूर्ण झाल्यावर पुन्हा प्रयत्न करा.

journal.cli.sol.entities.search.index.stale = घटक शोध निर्देशिका जुनी झाली आहे. `{ $command }` चालवा आणि पुन्हा प्रयत्न करा.

journal.cli.sol.entities.search.index.unavailable = घटक शोध निर्देशिका उपलब्ध नाही. `{ $command }` चालवा आणि पुन्हा प्रयत्न करा.

journal.cli.sol.entities.sweep.review.completed.entity.review.sweep = सर्व घटकांचा फेरआढावा पूर्ण झाला.

journal.cli.sol.entities.sweep.review.refusing.to.run.review.sweep = { $option_yes } शिवाय सर्वांचा फेरआढावा चालवण्यास नकार दिला आहे.

journal.cli.sol.entities.update.entity.updated = '{ $resolved_name }' हा घटक अपडेट केला.

journal.cli.sol.entities.update.entity.updated.for = { $day } साठी '{ $entity }' हा घटक अपडेट केला.

journal.cli.sol.health.activities.count = { $space_2 }{ $activities_count }: { $value }

journal.cli.sol.health.activities.user.edited = { $space_2 }{ $activities_user_edited }: { $value }

journal.cli.sol.health.activities.with.participation = { $space_2 }{ $activities_with_participation }: { $value }

journal.cli.sol.health.activities.with.story = { $space_2 }{ $activities_with_story }: { $value }

journal.cli.sol.health.argument.unexpected = त्रुटी: अनपेक्षित आर्ग्युमेंट { $token }.

journal.cli.sol.health.backlog.days = { $days_quantity ->
    [one] { $space_3 }{ $days } दिवसात
   *[other] { $space_3 }{ $days } दिवसांत
}

journal.cli.sol.health.backlog.days.incomplete = { $days_quantity ->
    [one] { $space_3 }{ $days } दिवसात (स्थिती अपूर्ण)
   *[other] { $space_3 }{ $days } दिवसांत (स्थिती अपूर्ण)
}

journal.cli.sol.health.backlog.media.days = { $media_quantity ->
    [one] { $days_quantity ->
        [one] { $space_2 }{ $days } दिवसातील मीडिया प्रोसेसिंगची वाट पाहणारा { $media } भाग
       *[other] { $space_2 }{ $days } दिवसांतील मीडिया प्रोसेसिंगची वाट पाहणारा { $media } भाग
    }
   *[other] { $days_quantity ->
        [one] { $space_2 }{ $days } दिवसातील मीडिया प्रोसेसिंगची वाट पाहणारे { $media } भाग
       *[other] { $space_2 }{ $days } दिवसांतील मीडिया प्रोसेसिंगची वाट पाहणारे { $media } भाग
    }
}

journal.cli.sol.health.backlog.media.days.incomplete = { $media_quantity ->
    [one] { $days_quantity ->
        [one] { $space_2 }{ $days } दिवसातील मीडिया प्रोसेसिंगची वाट पाहणारा किमान { $media } भाग (स्थिती अपूर्ण)
       *[other] { $space_2 }{ $days } दिवसांतील मीडिया प्रोसेसिंगची वाट पाहणारा किमान { $media } भाग (स्थिती अपूर्ण)
    }
   *[other] { $days_quantity ->
        [one] { $space_2 }{ $days } दिवसातील मीडिया प्रोसेसिंगची वाट पाहणारे किमान { $media } भाग (स्थिती अपूर्ण)
       *[other] { $space_2 }{ $days } दिवसांतील मीडिया प्रोसेसिंगची वाट पाहणारे किमान { $media } भाग (स्थिती अपूर्ण)
    }
}

journal.cli.sol.health.backlog.thinking.days = { $thinking_quantity ->
    [one] { $days_quantity ->
        [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारा { $thinking } भाग
       *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारा { $thinking } भाग
    }
   *[other] { $days_quantity ->
        [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारे { $thinking } भाग
       *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारे { $thinking } भाग
    }
}

journal.cli.sol.health.backlog.thinking.days.incomplete = { $thinking_quantity ->
    [one] { $days_quantity ->
        [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारा किमान { $thinking } भाग (स्थिती अपूर्ण)
       *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारा किमान { $thinking } भाग (स्थिती अपूर्ण)
    }
   *[other] { $days_quantity ->
        [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारे किमान { $thinking } भाग (स्थिती अपूर्ण)
       *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारे किमान { $thinking } भाग (स्थिती अपूर्ण)
    }
}

journal.cli.sol.health.backlog.thinking.media.days = { $thinking_quantity ->
    [one] { $media_quantity ->
        [one] { $days_quantity ->
            [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारा { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारा { $media } भाग
           *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारा { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारा { $media } भाग
        }
       *[other] { $days_quantity ->
            [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारा { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारे { $media } भाग
           *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारा { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारे { $media } भाग
        }
    }
   *[other] { $media_quantity ->
        [one] { $days_quantity ->
            [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारे { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारा { $media } भाग
           *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारे { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारा { $media } भाग
        }
       *[other] { $days_quantity ->
            [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारे { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारे { $media } भाग
           *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारे { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारे { $media } भाग
        }
    }
}

journal.cli.sol.health.backlog.thinking.media.days.incomplete = { $thinking_quantity ->
    [one] { $media_quantity ->
        [one] { $days_quantity ->
            [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारा किमान { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारा किमान { $media } भाग (स्थिती अपूर्ण)
           *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारा किमान { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारा किमान { $media } भाग (स्थिती अपूर्ण)
        }
       *[other] { $days_quantity ->
            [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारा किमान { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारे किमान { $media } भाग (स्थिती अपूर्ण)
           *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारा किमान { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारे किमान { $media } भाग (स्थिती अपूर्ण)
        }
    }
   *[other] { $media_quantity ->
        [one] { $days_quantity ->
            [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारे किमान { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारा किमान { $media } भाग (स्थिती अपूर्ण)
           *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारे किमान { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारा किमान { $media } भाग (स्थिती अपूर्ण)
        }
       *[other] { $days_quantity ->
            [one] { $space_2 }{ $days } दिवसातील विचारप्रक्रियेची वाट पाहणारे किमान { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारे किमान { $media } भाग (स्थिती अपूर्ण)
           *[other] { $space_2 }{ $days } दिवसांतील विचारप्रक्रियेची वाट पाहणारे किमान { $thinking } भाग, मीडिया प्रोसेसिंगची वाट पाहणारे किमान { $media } भाग (स्थिती अपूर्ण)
        }
    }
}

journal.cli.sol.health.backlog.unavailable = { $space_2 }भाग विश्लेषणाची स्थिती उपलब्ध नाही

journal.cli.sol.health.consumer = डेटा वापरणाऱ्या कॉम्पोनंटचे संकेत

journal.cli.sol.health.coverage.ratio = { $space_2 }{ $coverage_ratio }: { $value }

journal.cli.sol.health.facets.silent.past.day = { $space_2 }{ $facets_silent_24h }: { $value }

journal.cli.sol.health.facets.with.recent.capture = { $space_2 }{ $facets_with_recent_capture }: { $value }

journal.cli.sol.health.hours.total = { $space_2 }{ $hours_total }: { $value }

journal.cli.sol.health.hours.with.capture = { $space_2 }{ $hours_with_capture }: { $value }

journal.cli.sol.health.index = { $space_2 }search_index: { $state } (जुने { $stale }, गहाळ { $missing }, नोंद नसलेले { $orphaned }, अयशस्वी { $failed })

journal.cli.sol.health.index.activity.at = { $space_2 }{ $index_activity_at }: { $value }

journal.cli.sol.health.intake = डेटा घेणे

journal.cli.sol.health.last.segment.at = { $space_2 }{ $last_segment_at }: { $value }

journal.cli.sol.health.none = { $space_2 }काही नाही

journal.cli.sol.health.notes = नोट्स

journal.cli.sol.health.profile.entities.total = { $space_2 }{ $profile_entities_total }: { $value }

journal.cli.sol.health.range = कालावधी: { $start } -> { $end }

journal.cli.sol.health.silent = शांत पैलूंचा तपशील

journal.cli.sol.health.synthesis = एकत्रित सारांश

journal.cli.sol.health.talent.degraded.outputs.past.day = { $space_2 }{ $talent_degraded_outputs_24h }: { $value }

journal.cli.sol.health.talent.run.failures.past.day = { $space_2 }{ $talent_run_failures_24h }: { $value }

journal.cli.sol.help.apps = ॲप्स ({ $invocation }):

journal.cli.sol.help.authority = अधिकार असलेला स्रोत: { $path }

journal.cli.sol.help.command.activities.create = { $argv } फ्लॅगवरून किंवा { $stdin } वरील { $json } मधून नवीन सिंथेटिक ॲक्टिव्हिटी नोंद तयार करा.

journal.cli.sol.help.command.activities.get = ID नुसार एक ॲक्टिव्हिटी नोंद आणा.

journal.cli.sol.help.command.activities.list = एका दिवसाच्या किंवा दिलेल्या कालावधीतील सर्व दिवसांच्या ॲक्टिव्हिटीच्या नोंदी सूचीत दाखवा.

journal.cli.sol.help.command.activities.mute = ॲक्टिव्हिटीची नोंद न हटवता लपवा.

journal.cli.sol.help.command.activities.unmute = आधी लपवलेली ॲक्टिव्हिटीची नोंद पुन्हा दाखवा.

journal.cli.sol.help.command.activities.update = एका ॲक्टिव्हिटी नोंदीला { $argv } फ्लॅग किंवा { $stdin } { $json } पॅच लागू करा.

journal.cli.sol.help.command.awareness.imports = इंपोर्ट स्थिती वाचा किंवा अपडेट करा.

journal.cli.sol.help.command.awareness.log = दैनिक सद्यस्थिती लॉगमध्ये नोंद जोडा.

journal.cli.sol.help.command.awareness.log.read = दैनिक सद्यस्थिती लॉगमधील नोंदी वाचा.

journal.cli.sol.help.command.awareness.status = सद्यस्थितीची सध्याची अवस्था दाखवा.

journal.cli.sol.help.command.body.day = एका दिवसाचा इंपोर्ट केलेला शरीराचा डेटा दाखवा.

journal.cli.sol.help.command.body.status = इंपोर्ट केलेल्या शरीराच्या डेटाची स्थिती दाखवा.

journal.cli.sol.help.command.body.window = ठरावीक कालावधीसाठी इंपोर्ट केलेला शरीराविषयीचा संदर्भ दाखवा.

journal.cli.sol.help.command.entities.accept.merge.candidate = घटकांच्या एका नोंदलेल्या सुचवलेल्या एकत्रीकरणाचा प्रीव्ह्यू पहा किंवा ते स्वीकारा.

journal.cli.sol.help.command.entities.aka = जोडलेल्या घटकाला उपनाम जोडा.

journal.cli.sol.help.command.entities.ambiguities = तपासण्यायोग्य घटक ओळखण्याच्या संदिग्धता सूचीत दाखवा.

journal.cli.sol.help.command.entities.attach = घटक कायमचा पैलूला जोडा.

journal.cli.sol.help.command.entities.delete = घटक आणि त्याच्या पैलूंच्या जोडण्या ट्रॅशमध्ये हलवा; { $erase_flag } तो ताबडतोब मिटवते. { $erase_flag } सह { $from_backups_flag } तो तुमच्या बॅकअपमधूनही काढून टाकते आणि { $not_from_backups_flag } तो तेथेच ठेवते. दोन्हींपैकी काहीही नसल्यास ट्रॅश सेटिंग ठरवते.

journal.cli.sol.help.command.entities.detect = एखाद्या पैलूमधील एका दिवसासाठी आढळलेल्या घटकाची नोंद करा.

journal.cli.sol.help.command.entities.dismiss.merge.candidate = घटकांचे एक नोंदलेले सुचवलेले एकत्रीकरण डिसमिस करा.

journal.cli.sol.help.command.entities.entity.history = कायमस्वरूपी ओळखीच्या आवृत्त्या दाखवा (संबंधांचा इतिहास नाही).

journal.cli.sol.help.command.entities.history = दोन घटकांमधील नोंदलेल्या संबंधांचा पुरावा दाखवा.

journal.cli.sol.help.command.entities.list = पैलूतील घटक सूचीत दाखवा.

journal.cli.sol.help.command.entities.merge = जर्नलमधील घटक एकत्र करण्याची योजना तयार करा किंवा कमिट करा.

journal.cli.sol.help.command.entities.merge.candidates = घटकांची नोंदलेली सुचवलेली एकत्रीकरणे सूचीत दाखवा.

journal.cli.sol.help.command.entities.move = घटक एका पैलूमधून दुसऱ्या पैलूत हलवा.

journal.cli.sol.help.command.entities.network = एका घटकाचे थेट नोंदलेले संबंध दाखवा.

journal.cli.sol.help.command.entities.observations = जोडलेल्या घटकासाठी नोंदी सूचीत दाखवा.

journal.cli.sol.help.command.entities.observe = जोडलेल्या घटकाला नोंद जोडा.

journal.cli.sol.help.command.entities.overview = सर्व नोंदलेल्या संबंधांचा आढावा दाखवा.

journal.cli.sol.help.command.entities.record.merge.candidate = घटक एकत्र करण्याचा प्रस्ताव नोंदवा (मूळ रूप -> अधिकृत लक्ष्य).

journal.cli.sol.help.command.entities.resolve.ambiguity = सेव्ह केलेली एक संदिग्धता निवड सोडवा किंवा बदला.

journal.cli.sol.help.command.entities.resolve.ambiguity.group = सुचवलेल्या घटकासाठी संदिग्धता कार्ड गट सोडवा.

journal.cli.sol.help.command.entities.restore.review = बाजूला ठेवलेला तपासणीचा आयटम रिस्टोअर करा किंवा आपोआप केलेली निवड पूर्ववत करा.

journal.cli.sol.help.command.entities.restore.version = एक साधी ओळख आवृत्ती रिस्टोअर करा.

journal.cli.sol.help.command.entities.review = गट केलेली घटक तपासणी कार्डे आणि बाजूला ठेवलेले आयटम सूचीत दाखवा.

journal.cli.sol.help.command.entities.search = मजकूर, प्रकार, पैलू किंवा ॲक्टिव्हिटीनुसार घटक शोधा.

journal.cli.sol.help.command.entities.sweep.review = घटक तपासणी धोरणानुसार सर्वांचा फेरआढावा चालवा.

journal.cli.sol.help.command.entities.update = घटकाचे वर्णन अपडेट करा.

journal.cli.sol.help.command.facets.accept = तपासणीसाठी सुचवलेले एक पैलू नाव स्वीकारा.

journal.cli.sol.help.command.facets.dismiss = तपासणीसाठी सुचवलेले एक पैलू नाव डिसमिस करा.

journal.cli.sol.help.command.facets.list.candidates = तपासणीसाठी नोंदलेली सुचवलेली पैलू नावे सूचीत दाखवा.

journal.cli.sol.help.command.health.for.range = दिलेल्या दिवसांच्या कालावधीसाठी जर्नल डेटाचा विश्वासार्हता अहवाल दाखवा.

journal.cli.sol.help.command.health.full = एका दिवसासाठी जर्नल डेटाचा पूर्ण विश्वासार्हता अहवाल दाखवा.

journal.cli.sol.help.command.health.pipeline = { $pipeline_module } वरील हलके रॅपर. जर्नल डेटाच्या विश्वासार्हता तपासणीसाठी `{ $summary_verb }` / `{ $full_verb }` / `{ $for_range_verb }` वापरा.

journal.cli.sol.help.command.health.summary = एका दिवसासाठी जर्नल डेटाच्या विश्वासार्हतेचे संकेत थोडक्यात दाखवा.

journal.cli.sol.help.command.import.top.level = जर्नलमधून मीडिया इंपोर्ट करा

journal.cli.sol.help.command.journal.agents = एका दिवसासाठी उपलब्ध एजंट आउटपुट सूचीत दाखवा.

journal.cli.sol.help.command.journal.facet.create = नवीन पैलू तयार करा.{ $line_break }{ $line_break }{ $consent_flag } पैलूच्या ऑडिट लॉगमध्ये नोंद ठेवते की मालकांनी याला मंजुरी दिली आहे. एजंटने{ $line_break }सुचवलेल्या बदलाला मालकांनी मंजुरी दिल्यानंतर एजंट हा फ्लॅग वापरतो, मालकांनी स्वतः{ $line_break }मागितलेल्या बदलासाठी नाही. यामुळे काय तयार होते हे बदलत नाही.

journal.cli.sol.help.command.journal.facet.delete = पैलू आणि त्यातील सर्व काही ट्रॅशमध्ये हलवा, जेथून ते मिटवेपर्यंत रिकव्हर करता येते.{ $line_break }{ $line_break }{ $yes_flag } आवश्यक आहे; त्याशिवाय कमांड नकार देते. प्रत्येक हटवण्याची नोंद जर्नलच्या{ $line_break }क्रियांच्या लॉगमध्ये मालकांनी मंजूर केलेले म्हणून ठेवली जाते आणि { $consent_flag } स्वीकारले जाते पण{ $line_break }त्यातून काहीही बदलत नाही.

journal.cli.sol.help.command.journal.facet.mute = पैलू म्यूट करा (डीफॉल्ट सूचीतून लपवा).

journal.cli.sol.help.command.journal.facet.rename = पैलूचे नाव बदला.{ $line_break }{ $line_break }{ $consent_flag } पैलूच्या ऑडिट लॉगमध्ये नोंद ठेवते की मालकांनी याला मंजुरी दिली आहे. एजंटने{ $line_break }सुचवलेल्या बदलाला मालकांनी मंजुरी दिल्यानंतर एजंट हा फ्लॅग वापरतो, मालकांनी स्वतः{ $line_break }मागितलेल्या बदलासाठी नाही. यामुळे नाव बदलण्यात काहीही बदलत नाही.

journal.cli.sol.help.command.journal.facet.show = पैलूचा सारांश दाखवा.

journal.cli.sol.help.command.journal.facet.unmute = पैलू अनम्यूट करा (डीफॉल्ट सूचीत दाखवा).

journal.cli.sol.help.command.journal.facet.update = पैलूचे कॉन्फिगरेशन अपडेट करा.

journal.cli.sol.help.command.journal.facets = पैलू सूचीत दाखवा.

journal.cli.sol.help.command.journal.import = एकाच इंपोर्टचा पूर्ण मेटाडेटा दाखवा.

journal.cli.sol.help.command.journal.imports = अलीकडचे इंपोर्ट मेटाडेटासह सूचीत दाखवा.

journal.cli.sol.help.command.journal.read = एजंट आउटपुटचा पूर्ण मजकूर वाचा.

journal.cli.sol.help.command.journal.retention.config = किती काळ ठेवायचे याचे कॉन्फिगरेशन दाखवा किंवा अपडेट करा.

journal.cli.sol.help.command.journal.retention.list = काढून टाकण्यासाठी तयार मूळ मीडिया सूचीत दाखवा.

journal.cli.sol.help.command.journal.search = जर्नलच्या शोध निर्देशिकेत शोधा.{ $line_break }{ $line_break }साध्या भाषेतील प्रश्नांऐवजी 2 ते 4 मुख्य शब्द वापरा; या कीवर्ड/{ $bm25 } निर्देशिकेत{ $line_break }{ $example_terms } सारखे प्रश्नशब्द गोंधळ वाढवतात. वाक्यरचना: कोणत्याही एका शब्दासाठी { $or_operator },{ $line_break }नेमक्या मजकुरासाठी अवतरणचिन्हातील शब्दसमूह, आणि उपसर्ग जुळण्यासाठी { $wildcard } वापरा.{ $line_break }{ $n_flag }/{ $limit_flag } ही प्रत्येक दिवसाच्या जास्तीत जास्त परिणामांची संख्या आहे. परिणाम दिवसानुसार एकत्र दाखवले जातात,{ $line_break }नवीनतम आधी, एका पेजवर जास्तीत जास्त 20 दिवस. { $offset_flag } दिवस वगळते. { $d_flag }/{ $day_flag } हा एकच{ $line_break }नेमका दिवस असतो आणि तो { $day_from_flag } किंवा { $day_to_flag } सोबत एकत्र वापरता येत नाही. जेव्हा इतर फिल्टरमध्ये{ $line_break }(पैलू, एजंट, स्ट्रीम, वेळेचा गट) संपूर्ण जर्नलमध्ये सर्व शब्दांशी एकत्र जुळणारे काहीही सापडत नाही,{ $line_break }तेव्हा प्रतिसाद { $relaxed } म्हणून चिन्हांकित केला जातो आणि ते परिणाम कमजोर जुळण्या असतात; तो निर्णय{ $line_break }तारीख फिल्टरच्या आधी होतो, त्यामुळे रिकामा दिवस किंवा कालावधी म्हणजे त्या काळात हे शब्द नाहीतच{ $line_break }असे होत नाही. शब्द कमी करून, मग { $or_operator }, मग { $wildcard } वापरून शोध विस्तृत करा.{ $line_break }{ $json_flag } ने आउटपुट बदलत नाही कारण ते कोणत्याही परिस्थितीत { $json } च असते.{ $line_break }{ $line_break }एक परिणाम, तो निर्देशिकेत शेवटचा जसा नोंदला होता तसा, `{ $command }` ने वाचा. तिन्ही फील्ड त्याच परिणामातून कॉपी करा; त्याचा दिसणारा ID फाइल पाथ म्हणून वापरू नका.

journal.cli.sol.help.command.journal.storage.summary = जर्नल स्टोरेजचा सारांश दाखवा.

journal.cli.sol.help.command.link.authorized.clients = प्रत्येक अधिकृत क्लायंट प्रमाणपत्र सूचीत दाखवा: फिंगरप्रिंट, लेबल, शेवटचे दिसले (साधे रूप).

journal.cli.sol.help.command.link.confirm = प्रतीक्षेत असलेल्या लिंकसाठी जर्नलच्या खुणेची पुष्टी करा

journal.cli.sol.help.command.link.join = छोट्या कोडने किंवा पेअर लिंकने { $solstone } मध्ये सामील व्हा

journal.cli.sol.help.command.link.list = प्रत्येक पेअर केलेले डिव्हाइस त्याच्या शेवटचे दिसल्याच्या वेळेसह दाखवा.

journal.cli.sol.help.command.link.local.network.close = तुमच्या नेटवर्कवरील डिव्हाइससाठी तुमचे जर्नल बंद करा.

journal.cli.sol.help.command.link.local.network.open = तुमच्या नेटवर्कवरील डिव्हाइससाठी तुमचे जर्नल उघडा.

journal.cli.sol.help.command.link.local.network.status = तुमचे जर्नल तुमच्या नेटवर्कवरील डिव्हाइससाठी उघडे आहे का ते दाखवा.

journal.cli.sol.help.command.link.observer.pause = लिंक केलेली डिव्हाइस पॉज करा (अजून उपलब्ध नाही).

journal.cli.sol.help.command.link.open = सुरू असलेले जर्नल तुमच्या ब्राउझरमध्ये उघडा

journal.cli.sol.help.command.link.pair = पेअरिंग लिंक सुरू करा, सामील होण्यासाठी तयार क्रेडेंशियल प्रिंट करा, हवे असल्यास थांबा.

journal.cli.sol.help.command.link.private.link.disable = खाजगी नेटवर्क बंद करा.

journal.cli.sol.help.command.link.private.link.setup = खाजगी नेटवर्क सेट अप करा.

journal.cli.sol.help.command.link.private.link.status = खाजगी नेटवर्कची स्थिती दाखवा.

journal.cli.sol.help.command.link.serve = लोकल लिंक ब्रिजवरून पेअर केलेल्या जर्नलसाठी सेवा द्या

journal.cli.sol.help.command.link.set.label = पेअर केलेल्या डिव्हाइसचे मालकांनी दिलेले लेबल सेट करा किंवा काढा.

journal.cli.sol.help.command.link.status = नावनोंदणी, { $listen_ws } स्थिती, सक्रिय टनेल संख्या आणि रिले एंडपॉइंट कळवा.

journal.cli.sol.help.command.link.top.level.status = लिंकची स्थिती आणि आढळलेली दूरच्या जर्नलची आवृत्ती दाखवा

journal.cli.sol.help.command.link.unpair = पेअर केलेल्या डिव्हाइसचा ॲक्सेस काढून घ्या. त्या डिव्हाइसचे पुढचे पुन्हा कनेक्ट करणे { $tls } हँडशेकवर अयशस्वी होईल.

journal.cli.sol.help.command.moved.navigate = `{ $command }` येथे हलवले.

journal.cli.sol.help.command.settings.convey.status = { $convey } नेटवर्क आणि डॅशबोर्ड URL स्थिती दाखवा.

journal.cli.sol.help.command.settings.identity.set = जर्नलच्या मालकांची ओळख अपडेट करा.

journal.cli.sol.help.command.settings.identity.show = जर्नलचे ओळख कॉन्फिगरेशन दाखवा.

journal.cli.sol.help.command.settings.keys.clear = जर्नल कॉन्फिगरेशनमधून API की काढून टाका.

journal.cli.sol.help.command.settings.keys.set = जर्नल कॉन्फिगरेशनमध्ये API की सेट करा.

journal.cli.sol.help.command.settings.keys.show = कॉन्फिगर केलेल्या API कीची स्थिती दाखवा.

journal.cli.sol.help.command.settings.keys.validate = डीफॉल्टनुसार निकाल सेव्ह न करता सर्व कॉन्फिगर केलेल्या API की पडताळा.

journal.cli.sol.help.command.settings.processing.set = पुढे ढकललेला प्रोसेसिंग मोड आणि रांग रिकामी करण्याची वेळ सेट करा.

journal.cli.sol.help.command.settings.processing.show = पुढे ढकललेल्या प्रोसेसिंगच्या सध्या लागू असलेल्या सेटिंग्ज दाखवा.

journal.cli.sol.help.command.settings.show = जर्नल सेटिंग्जचा सारांश दाखवा.

journal.cli.sol.help.command.settings.transcribe.set.backend = ट्रान्सक्रिप्शन बॅकएंड सेट करा.

journal.cli.sol.help.command.settings.transcribe.show = ट्रान्सक्रिप्शन बॅकएंड कॉन्फिगरेशन दाखवा.

journal.cli.sol.help.command.speakers.attribute.segment = एका भागावर वक्ता ओळखणे (स्तर 1 ते 3) चालवा.{ $line_break }{ $line_break }मालक शोधणे, रचनात्मक नियम आणि ध्वनी व्हॉइसप्रिंट जुळणी वापरून प्रत्येक वाक्याचे{ $line_break }वर्गीकरण करते. हवे असल्यास { $labels_file } लिहिते आणि अधिक खात्रीशीर{ $line_break }व्हॉइसप्रिंट जमा करते.

journal.cli.sol.help.command.speakers.backfill = एम्बेडिंग असलेल्या सर्व भागांवर वक्ता ओळखणे चालवा.{ $line_break }{ $line_break }टप्प्याटप्प्याने व्हॉइसप्रिंट तयार करण्यासाठी सर्वात जुने भाग आधी प्रोसेस करते.{ $line_break }ज्या भागांकडे आधीच { $labels_file } आहे ते वगळते (पुन्हा चालवणे सुरक्षित).

journal.cli.sol.help.command.speakers.backfill.last.seen = आधीच्या व्हॉइसप्रिंट मेटाडेटा ओळींवर राहिलेले { $last_seen_field } भरा.

journal.cli.sol.help.command.speakers.backfill.resume = मध्येच थांबलेले किंवा अयशस्वी झालेले वक्ता ओळखण्याचे राहिलेले काम पुन्हा सुरू करा.

journal.cli.sol.help.command.speakers.backfill.status = वक्ता ओळखण्याच्या राहिलेल्या कामाची स्थिती दाखवा.

journal.cli.sol.help.command.speakers.bootstrap = एकाच वक्त्याच्या भागांमधून व्हॉइसप्रिंट तयार करा.{ $line_break }{ $line_break }संपूर्ण जर्नलमध्ये असे भाग स्कॅन करते जेथे { $speakers_file } मध्ये नेमका{ $line_break }एकच वक्ता आहे. त्या भागांमधील मालकांशिवायची सर्व एम्बेडिंग त्या वक्त्याची{ $line_break }असतात. मालकांचा आवाज वजा करण्यासाठी मालकांच्या सेंट्रॉइडचा वापर करून ती{ $line_break }व्हॉइसप्रिंट म्हणून सेव्ह करते.

journal.cli.sol.help.command.speakers.build.from.tags = तपासलेल्या मॅन्युअल मालक टॅगवरून मालकांच्या आवाजाचे सेंट्रॉइड तयार करा.

journal.cli.sol.help.command.speakers.confirm.owner = ब्राउझरमध्ये मालकांच्या आवाजाची पुष्टी करा.{ $line_break }{ $line_break }नेटिव्ह { $confirm_verb } सेंट्रॉइड सेव्ह करत नाही. ब्राउझरमध्ये { $speakers_page } येथे सुचवलेले आवाज तपासा आणि पुष्टी करा.

journal.cli.sol.help.command.speakers.correct = एक वक्ता ओळख ताबडतोब दुरुस्त करा.

journal.cli.sol.help.command.speakers.day.segments = एका दिवसासाठी वक्ता तपासणीचे भाग सूचीत दाखवा.

journal.cli.sol.help.command.speakers.detect = मालकांच्या आवाजाचे संभाव्य नमुने शोधणे चालवा.

journal.cli.sol.help.command.speakers.discover = भागांमध्ये पुन्हा पुन्हा येणारे अज्ञात वक्ते शोधा.

journal.cli.sol.help.command.speakers.dismiss.cluster = सूचीत दिसणाऱ्या सध्याच्या शोधातील गटाला डिसमिस करा.

journal.cli.sol.help.command.speakers.dismissals = वक्त्यांच्या एकत्रित गट डिसमिस नोंदी सूचीत दाखवा.

journal.cli.sol.help.command.speakers.identify = आढळलेल्या अज्ञात वक्त्याच्या गटाची ओळख पटवा.

journal.cli.sol.help.command.speakers.identify.operation = वक्ता ओळखण्याची एक क्रिया दाखवा (तपशील लपवलेले).

journal.cli.sol.help.command.speakers.identify.operations = वक्ता ओळखण्याच्या क्रिया सूचीत दाखवा (तपशील लपवलेले).

journal.cli.sol.help.command.speakers.identify.undo = कमिट केलेली वक्ता ओळखण्याची क्रिया पूर्ववत करा.

journal.cli.sol.help.command.speakers.keep.separate.list = वक्त्यांना वेगवेगळे ठेवण्याच्या एकत्रित नोंदी सूचीत दाखवा.

journal.cli.sol.help.command.speakers.link.import = इंपोर्टमधील सहभागी व्यक्तीचे नाव आधीच्या घटकावर उपनाम म्हणून जोडा.

journal.cli.sol.help.command.speakers.merge.names = वक्त्याच्या नावाचे दुसरे रूप अधिकृत घटकामध्ये एकत्र करा.

journal.cli.sol.help.command.speakers.owner.ready = मालकांचा आवाज शोधणे दाखवण्यासाठी तयार आहे का ते तपासा.

journal.cli.sol.help.command.speakers.presence = आढळलेल्या अज्ञात आवाजाच्या गटाभोवती कोण होते ते दाखवा.

journal.cli.sol.help.command.speakers.propagate.correction = मर्यादित व्याप्तीत दुरुस्ती पुढे पसरवण्याचा प्रीव्ह्यू पहा किंवा ती लागू करा.{ $line_break }{ $line_break }उलट करण्यासाठी दोन वक्त्यांचे ID अदलाबदल करून तीच कमांड वापरा.

journal.cli.sol.help.command.speakers.rebuild.owner = सध्याच्या मॅन्युअल मालक टॅगवरून मालकांच्या आवाजाचे सेंट्रॉइड पुन्हा तयार करा.

journal.cli.sol.help.command.speakers.reject.owner = दाखवलेली मालकांच्या आवाजाची सुचवलेली आवृत्ती नाकारा.

journal.cli.sol.help.command.speakers.repair = { $person_type } नसलेल्या वक्त्यांची भेसळ त्यापासून पुन्हा न शिकता दुरुस्त करा.{ $line_break }{ $line_break }ओळख आणि व्हॉइसप्रिंटची पाहणी करते, { $person_type } नसलेली व्हॉइसप्रिंट भेसळ काढून टाकते,{ $line_break }आणि सध्याच्या स्थितीत नव्याने ओळख पटवून भागांची लेबले अपडेट करते.

journal.cli.sol.help.command.speakers.repair.resume = मध्येच थांबलेली किंवा अयशस्वी झालेली वक्ता दुरुस्तीची क्रिया पुन्हा सुरू करा.

journal.cli.sol.help.command.speakers.repair.status = वक्ता दुरुस्ती क्रियेची स्थिती दाखवा.

journal.cli.sol.help.command.speakers.resolve.names = व्हॉइसप्रिंट साम्यावरून वक्त्याच्या नावांची वेगवेगळी रूपे सोडवा.{ $line_break }{ $line_break }सर्व घटकांमधील व्हॉइसप्रिंट सेंट्रॉइडची तुलना करते. कोसाइन साम्य > 0.90 असलेल्या{ $line_break }जोड्या एकच व्यक्ती म्हणून चिन्हांकित केल्या जातात. स्पष्ट रूपे (लहान नाव हे पूर्ण{ $line_break }नावाचा पहिला शब्द असलेले) अधिकृत घटकावर उपनाम म्हणून जोडून आपोआप{ $line_break }एकत्र केले जातात.

journal.cli.sol.help.command.speakers.seed.from.imports = वक्त्यांची ओळख असलेल्या ट्रान्सक्रिप्टसह इंपोर्ट भागांमधून व्हॉइसप्रिंट तयार करा.{ $line_break }{ $line_break }{ $transcript_file } (वक्त्याच्या लेबलसह) आणि ऑडिओ एम्बेडिंग दोन्ही असलेल्या इंपोर्ट{ $line_break }स्ट्रीममधील भाग स्कॅन करते. वेळेनुसार जुळवून प्रत्येक एम्बेडिंग एका वक्त्याशी जोडते,{ $line_break }वक्त्यांना आधीच्या घटकांशी जुळवते आणि मालकांच्या आवाजाच्या भेसळीविरुद्ध{ $line_break }संरक्षणासह एम्बेडिंग व्हॉइसप्रिंट म्हणून सेव्ह करते.

journal.cli.sol.help.command.speakers.sentences = एका वक्ता तपासणी स्रोतासाठी वाक्यांचे ID सूचीत दाखवा.

journal.cli.sol.help.command.speakers.status = वक्ता सिस्टमची स्थिती { $json } म्हणून दाखवा.

journal.cli.sol.help.command.speakers.suggest = वक्ता निवड आणि मांडणीच्या संधी सुचवा.

journal.cli.sol.help.command.speakers.tag.owner = एका वाक्याला मालकांचा आवाज म्हणून टॅग करा.

journal.cli.sol.help.command.speakers.wipe = जर्नलमधील प्रत्येक वक्त्याच्या आवाजाची फाइल ट्रॅशमध्ये हलवा.{ $line_break }{ $line_break }{ $commit_flag } शिवाय, काय हलवले जाईल याचा अहवाल दाखवते. { $commit_flag } सह,{ $line_break }भागांचे एम्बेडिंग NPZ, वक्त्यांची लेबले/दुरुस्त्या, प्रत्येक घटकाचे व्हॉइसप्रिंट,{ $line_break }मालकांचे सेंट्रॉइड, संभाव्य मालक आवाजाचा स्नॅपशॉट आणि संभाव्य वक्त्यांची सूची{ $line_break }ट्रॅशमध्ये हलवते, जेथून त्या मिटवेपर्यंत रिकव्हर करता येतात.{ $line_break }त्याऐवजी { $erase_flag } त्या लगेच मिटवते.{ $line_break }{ $line_break }{ $erase_flag } सह { $from_backups_flag } त्या तुमच्या बॅकअपमधूनही काढून टाकते आणि{ $line_break }{ $not_from_backups_flag } त्या तेथेच ठेवते. दोन्हींपैकी काहीही नसल्यास{ $line_break }ट्रॅश सेटिंग ठरवते.

journal.cli.sol.help.command.status.top.level = जर्नल नेटवर्कची स्थिती दाखवा.

journal.cli.sol.help.command.thinking.clear.local.endpoint = तुमच्या स्वतःच्या लोकल प्रदात्याचा एंडपॉइंट काढा.

journal.cli.sol.help.command.thinking.confidential.disable = गोपनीय प्रोसेसिंग बंद करा.

journal.cli.sol.help.command.thinking.confidential.enable = गोपनीय प्रोसेसिंग चालू करा.

journal.cli.sol.help.command.thinking.confidential.recheck = गोपनीय प्रोसेसिंग पुन्हा तपासा.

journal.cli.sol.help.command.thinking.confidential.status = गोपनीय प्रोसेसिंगची स्थिती दाखवा.

journal.cli.sol.help.command.thinking.keys.clear = जर्नल कॉन्फिगरेशनमधून AI की काढून टाका.

journal.cli.sol.help.command.thinking.keys.set = जर्नल कॉन्फिगरेशनमध्ये AI की सेट करा.

journal.cli.sol.help.command.thinking.keys.show = कॉन्फिगर केलेल्या AI कीची स्थिती दाखवा.

journal.cli.sol.help.command.thinking.keys.validate = कॉन्फिगर केलेल्या AI की पडताळा.

journal.cli.sol.help.command.thinking.local.availability = लोकल मॉडेलची उपलब्धता दाखवा.

journal.cli.sol.help.command.thinking.local.bootstrap = लोकल मॉडेल सेटअप सुरू करा.

journal.cli.sol.help.command.thinking.local.bootstrap.cancel = लोकल मॉडेल सेटअप रद्द करा.

journal.cli.sol.help.command.thinking.local.bootstrap.status = लोकल सेटअपची स्थिती दाखवा.

journal.cli.sol.help.command.thinking.local.models = लोकल मॉडेल सूचीत दाखवा.

journal.cli.sol.help.command.thinking.local.readiness = लोकल प्रदात्याची तयारी दाखवा.

journal.cli.sol.help.command.thinking.local.status = लोकल प्रदात्याची स्थिती दाखवा.

journal.cli.sol.help.command.thinking.providers.set.active = सर्व विचारप्रक्रियेसाठी वापरला जाणारा प्रदाता आणि मॉडेल सेट करा.

journal.cli.sol.help.command.thinking.providers.show = प्रदाता कॉन्फिगरेशन दाखवा.

journal.cli.sol.help.command.thinking.set.local.endpoint = तुमच्या स्वतःच्या लोकल प्रदात्याचा एंडपॉइंट सेट करा.

journal.cli.sol.help.command.transcripts.read = दिवस, भाग किंवा कालावधीसाठी ट्रान्सक्रिप्टमधील मजकूर वाचा.

journal.cli.sol.help.command.transcripts.scan = एका दिवसासाठी कोणत्या वेळेत ट्रान्सक्रिप्ट आहे त्याची सूची दाखवा.

journal.cli.sol.help.command.transcripts.segments = एका दिवसाचे भाग सूचीत दाखवा.

journal.cli.sol.help.command.transcripts.speakers = एका ट्रान्सक्रिप्ट भागासाठी वक्त्यांच्या दुरुस्तीच्या ओळी सूचीत दाखवा.

journal.cli.sol.help.command.transcripts.stats = एका महिन्यासाठी ट्रान्सक्रिप्टची दैनंदिन मोजणी दाखवा.

journal.cli.sol.help.command.usage = वापर: { $syntax }

journal.cli.sol.help.computer = हा कॉम्प्युटर

journal.cli.sol.help.desc.about = आवृत्ती आणि जर्नल बिल्ड माहिती दाखवा

journal.cli.sol.help.desc.call = जर्नल ॲप { $api_term } ला कॉल करा (स्क्रिप्ट आणि ॲडमिन वापरासाठी)

journal.cli.sol.help.desc.import = तुमच्या जर्नलमध्ये फाइल किंवा आर्काइव्ह इंपोर्ट करा

journal.cli.sol.help.desc.journal = या कॉम्प्युटरवरील जर्नल सुरू करा, थांबवा, उघडा किंवा तपासून पहा

journal.cli.sol.help.desc.link = हा कॉम्प्युटर दुसऱ्या कॉम्प्युटरवरील जर्नलशी डिव्हाइस म्हणून पेअर करा

journal.cli.sol.help.desc.mcp = कोडिंग एजंट ({ $claude_code }, { $codex }, { $gemini_cli }) तुमच्या जर्नलशी कनेक्ट करा

journal.cli.sol.help.desc.skills = लोकल कोडिंग-एजंट skill फाइल व्यवस्थापित करा

journal.cli.sol.help.desc.status = जर्नल नेटवर्क आणि पेअरिंग स्थिती दाखवा

journal.cli.sol.help.desc.update = { $solstone_name } अपडेट तपासा आणि इंस्टॉल करा

journal.cli.sol.help.journal = तुमचे जर्नल

journal.cli.sol.help.operation = क्रिया: { $operation }

journal.cli.sol.help.parameter = { $shape ->
   *[count] { $syntax } [मोजणी]
    [multiple] { $syntax } [अनेक]
    [multiple_count] { $syntax } [अनेक, मोजणी]
    [required] { $syntax } [आवश्यक]
    [required_count] { $syntax } [आवश्यक, मोजणी]
    [required_multiple] { $syntax } [आवश्यक, अनेक]
    [required_multiple_count] { $syntax } [आवश्यक, अनेक, मोजणी]
}

journal.cli.sol.help.parameter.default = { $shape ->
   *[plain] { $syntax } [डीफॉल्ट: { $default_value }]
    [count] { $syntax } [डीफॉल्ट: { $default_value }, मोजणी]
    [multiple] { $syntax } [डीफॉल्ट: { $default_value }, अनेक]
    [multiple_count] { $syntax } [डीफॉल्ट: { $default_value }, अनेक, मोजणी]
    [required] { $syntax } [आवश्यक, डीफॉल्ट: { $default_value }]
    [required_count] { $syntax } [आवश्यक, डीफॉल्ट: { $default_value }, मोजणी]
    [required_multiple] { $syntax } [आवश्यक, डीफॉल्ट: { $default_value }, अनेक]
    [required_multiple_count] { $syntax } [आवश्यक, डीफॉल्ट: { $default_value }, अनेक, मोजणी]
}

journal.cli.sol.help.parameter.default.flag = { $shape ->
   *[plain] { $syntax } [डीफॉल्ट: { $default_value }, फ्लॅग मूल्य: { $flag_value }]
    [count] { $syntax } [डीफॉल्ट: { $default_value }, फ्लॅग मूल्य: { $flag_value }, मोजणी]
    [multiple] { $syntax } [डीफॉल्ट: { $default_value }, फ्लॅग मूल्य: { $flag_value }, अनेक]
    [multiple_count] { $syntax } [डीफॉल्ट: { $default_value }, फ्लॅग मूल्य: { $flag_value }, अनेक, मोजणी]
    [required] { $syntax } [आवश्यक, डीफॉल्ट: { $default_value }, फ्लॅग मूल्य: { $flag_value }]
    [required_count] { $syntax } [आवश्यक, डीफॉल्ट: { $default_value }, फ्लॅग मूल्य: { $flag_value }, मोजणी]
    [required_multiple] { $syntax } [आवश्यक, डीफॉल्ट: { $default_value }, फ्लॅग मूल्य: { $flag_value }, अनेक]
    [required_multiple_count] { $syntax } [आवश्यक, डीफॉल्ट: { $default_value }, फ्लॅग मूल्य: { $flag_value }, अनेक, मोजणी]
}

journal.cli.sol.help.parameter.flag = { $shape ->
   *[plain] { $syntax } [फ्लॅग मूल्य: { $flag_value }]
    [count] { $syntax } [फ्लॅग मूल्य: { $flag_value }, मोजणी]
    [multiple] { $syntax } [फ्लॅग मूल्य: { $flag_value }, अनेक]
    [multiple_count] { $syntax } [फ्लॅग मूल्य: { $flag_value }, अनेक, मोजणी]
    [required] { $syntax } [आवश्यक, फ्लॅग मूल्य: { $flag_value }]
    [required_count] { $syntax } [आवश्यक, फ्लॅग मूल्य: { $flag_value }, मोजणी]
    [required_multiple] { $syntax } [आवश्यक, फ्लॅग मूल्य: { $flag_value }, अनेक]
    [required_multiple_count] { $syntax } [आवश्यक, फ्लॅग मूल्य: { $flag_value }, अनेक, मोजणी]
}

journal.cli.sol.help.section.arguments = आर्ग्युमेंट:

journal.cli.sol.help.section.commands = कमांड:

journal.cli.sol.help.section.options = पर्याय:

journal.cli.sol.help.title = { $solstone_name } - कमांड लाइनवरून तुमचे जर्नल

journal.cli.sol.help.tools = टूल्स

journal.cli.sol.import.already.started = आधीच सुरू झाले आहे{ $line_break }

journal.cli.sol.import.argument.media = पुढील आर्ग्युमेंट आवश्यक आहेत: media

journal.cli.sol.import.argument.unexpected = अनपेक्षित आर्ग्युमेंट: { $arguments }

journal.cli.sol.import.argument.unknown = ओळखता न आलेले आर्ग्युमेंट: { $token }

journal.cli.sol.import.duplicate.entries = { $entries_quantity ->
    [one] { $solstone_import }: { $date } रोजी आधीच इंपोर्ट केले ({ $entries } नोंद); वगळत आहे
   *[other] { $solstone_import }: { $date } रोजी आधीच इंपोर्ट केले ({ $entries } नोंदी); वगळत आहे
}

journal.cli.sol.import.duplicate.entries.literal = { $solstone_import }: { $date } रोजी आधीच इंपोर्ट केले ({ $entries } नोंदी); वगळत आहे{ $line_break }

journal.cli.sol.import.duplicate.entries.literal.unknown = { $solstone_import }: अज्ञात तारखेला आधीच इंपोर्ट केले ({ $entries } नोंदी); वगळत आहे{ $line_break }

journal.cli.sol.import.duplicate.entries.unknown = { $entries_quantity ->
    [one] { $solstone_import }: अज्ञात तारखेला आधीच इंपोर्ट केले ({ $entries } नोंद); वगळत आहे
   *[other] { $solstone_import }: अज्ञात तारखेला आधीच इंपोर्ट केले ({ $entries } नोंदी); वगळत आहे
}

journal.cli.sol.import.duplicate.imported = { $solstone_import }: { $date } रोजी आधीच इंपोर्ट केले; वगळत आहे{ $line_break }

journal.cli.sol.import.duplicate.imported.unknown = { $solstone_import }: अज्ञात तारखेला आधीच इंपोर्ट केले; वगळत आहे{ $line_break }

journal.cli.sol.import.duplicate.skipping = { $solstone_import }: डुप्लिकेट इंपोर्ट; वगळत आहे{ $line_break }

journal.cli.sol.import.duplicate.staged = { $solstone_import }: { $import_id } म्हणून आधीच प्रक्रियेच्या प्रतीक्षेत; वगळत आहे{ $line_break }

journal.cli.sol.import.duplicate.staged.unknown = { $solstone_import }: अज्ञात म्हणून आधीच प्रक्रियेच्या प्रतीक्षेत; वगळत आहे{ $line_break }

journal.cli.sol.import.help = वापर: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }जर्नलमधून मीडिया इंपोर्ट करा{ $line_break }

journal.cli.sol.import.host.guidance.v2 = `{ $auto } { $guidance }` ला सपोर्ट नाही. त्याऐवजी `{ $timestamp }` वापरा.

journal.cli.sol.import.host.option = `{ $option }` फक्त तुमचे जर्नल जिथे आहे तिथल्या `{ $solstone_journal_importer }` सोबत काम करते.

journal.cli.sol.import.journal.unreachable = { $solstone_import }: जर्नलशी संपर्क झाला नाही. ते '{ $solstone_journal_up }' ने सुरू करा आणि पुन्हा प्रयत्न करा.{ $line_break }

journal.cli.sol.import.notice.failed = इंपोर्ट दिवसाची सूचना दाखवता आली नाही: { $error }

journal.cli.sol.import.queued = प्रोसेसिंग रांगेत ठेवले{ $line_break }

journal.cli.sol.import.response.malformed = { $solstone_import }: जर्नलचा प्रतिसाद वाचता आला नाही{ $line_break }

journal.cli.sol.import.size.failed = इंपोर्टचा आकार दाखवता आला नाही: { $error }

journal.cli.sol.import.size.skipped = { $skipped } वगळले{ $line_break }

journal.cli.sol.import.size.total = { $recordings_quantity ->
    [one] { $days_quantity ->
        [one] { $days } दिवसात { $recordings } रेकॉर्डिंग
       *[other] { $days } दिवसांत { $recordings } रेकॉर्डिंग
    }
   *[other] { $days_quantity ->
        [one] { $days } दिवसात { $recordings } रेकॉर्डिंग
       *[other] { $days } दिवसांत { $recordings } रेकॉर्डिंग
    }
}

journal.cli.sol.import.stage.failed = { $solstone_import }: इंपोर्ट तयार ठेवता आला नाही: { $error }{ $line_break }

journal.cli.sol.import.staged.failed = { $solstone_import }: { $staged_path } तयार ठेवले पण प्रोसेसिंग रांगेत ठेवले नाही: { $error }{ $line_break }

journal.cli.sol.import.staged.malformed = { $solstone_import }: { $staged_path } तयार ठेवले पण प्रोसेसिंग रांगेत ठेवले नाही: जर्नलचा प्रतिसाद वाचता आला नाही{ $line_break }

journal.cli.sol.import.staged.path = { $path } तयार ठेवले{ $line_break }

journal.cli.sol.import.staged.timestamp = टाइमस्टँप { $timestamp }{ $line_break }

journal.cli.sol.import.staged.unreachable = { $solstone_import }: { $staged_path } तयार ठेवले पण प्रोसेसिंग रांगेत ठेवले नाही: जर्नलशी संपर्क झाला नाही{ $line_break }

journal.cli.sol.import.task.queued = { $task_id } प्रोसेसिंग टास्क रांगेत ठेवली{ $line_break }

journal.cli.sol.import.task.started = { $task_id } टास्क म्हणून आधीच सुरू झाली आहे{ $line_break }

journal.cli.sol.import.usage.error = वापर: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }जर्नलमधून मीडिया इंपोर्ट करा{ $line_break }{ $solstone_import }: त्रुटी: { $error }{ $line_break }

journal.cli.sol.journal.facet.delete.yes = त्रुटी: पैलू हटवण्यासाठी { $yes } आवश्यक आहे.

journal.cli.sol.journal.retention.older = तुमचे सुरू असलेले जर्नल या कमांडपेक्षा जुने आहे, त्यामुळे काहीही बदलले नाही. तुमचे जर्नल ज्या कॉम्प्युटरवर चालते तिथे ते रीस्टार्ट करा, मग पुन्हा प्रयत्न करा. हे पुन्हा दिसल्यास, त्या कॉम्प्युटरवरील आवृत्तीही जुनी आहे, त्यामुळे तिथे { $brand } अपडेट करा आणि तुमचे जर्नल पुन्हा एकदा रीस्टार्ट करा.

journal.cli.sol.launcher.cycle.mac = { $solstone_name }: नेटिव्ह लाँचर सिम्बॉलिक लिंकमध्ये चक्र आढळले. journal ॲप पुन्हा इंस्टॉल करा.

journal.cli.sol.launcher.cycle.unix = { $solstone_name }: नेटिव्ह लाँचर सिम्बॉलिक लिंकमध्ये चक्र आढळले. { $solstone_name } आणि { $sibling } पुन्हा इंस्टॉल करा.

journal.cli.sol.launcher.dangling.mac = { $solstone_name }: नेटिव्ह लाँचर सिम्बॉलिक लिंकचे लक्ष्य नाही: { $path }. journal ॲप पुन्हा इंस्टॉल करा.

journal.cli.sol.launcher.dangling.unix = { $solstone_name }: नेटिव्ह लाँचर सिम्बॉलिक लिंकचे लक्ष्य नाही: { $path }. { $solstone_name } आणि { $sibling } पुन्हा इंस्टॉल करा.

journal.cli.sol.launcher.executable.mac = { $solstone_name }: सोबतची नेटिव्ह { $sibling } फाइल एक्झिक्युटेबल नाही: { $path }. journal ॲप पुन्हा इंस्टॉल करा.

journal.cli.sol.launcher.executable.unix = { $solstone_name }: सोबतची नेटिव्ह { $sibling } फाइल एक्झिक्युटेबल नाही: { $path }. { $solstone_name } आणि { $sibling } पुन्हा इंस्टॉल करा.

journal.cli.sol.launcher.missing.mac = { $solstone_name }: सोबतची नेटिव्ह { $sibling } फाइल गहाळ आहे: { $path }. journal ॲप पुन्हा इंस्टॉल करा.

journal.cli.sol.launcher.missing.unix = { $solstone_name }: सोबतची नेटिव्ह { $sibling } फाइल गहाळ आहे: { $path }. { $solstone_name } आणि { $sibling } पुन्हा इंस्टॉल करा.

journal.cli.sol.link.argument.expected = आर्ग्युमेंट { $option }: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.sol.link.argument.unrecognized = ओळखता न आलेले आर्ग्युमेंट: { $unknown }

journal.cli.sol.link.bundle.chain.empty = { $chain_pem } मध्ये कोणतेही सर्टिफिकेट नाही

journal.cli.sol.link.bundle.chain.incomplete = { $chain_pem } मध्ये अपूर्ण सर्टिफिकेट आहे

journal.cli.sol.link.bundle.endpoint.ip = { $lan } एंडपॉइंटमध्ये ip नाही

journal.cli.sol.link.bundle.endpoint.port = { $lan } एंडपॉइंटचा पोर्ट अवैध आहे

journal.cli.sol.link.bundle.endpoints.list = { $peer_json } { $local_endpoints } ही सूची असली पाहिजे

journal.cli.sol.link.bundle.endpoints.objects = { $peer_json } { $local_endpoints } नोंदी ऑब्जेक्ट असल्या पाहिजेत

journal.cli.sol.link.bundle.exists = क्रेडेंशियल पाथ आधीच आहे: { $path }. पुन्हा पेअर करत असल्यास तो काढून पुन्हा चालवा.

journal.cli.sol.link.bundle.exists.spent = क्रेडेंशियल पाथ आधीच आहे: { $path }. पेअरिंग कोड आता वापरला गेला आहे; नवीन कोड तयार करा आणि हा पाथ काढून टाकल्यानंतर पुन्हा चालवा.

journal.cli.sol.link.bundle.files.incomplete = क्रेडेंशियल बंडलच्या फाइलचा संच अपूर्ण आहे

journal.cli.sol.link.bundle.files.missing = { $pl } बंडल फाइल गहाळ आहे: { $paths }

journal.cli.sol.link.bundle.home.missing = या डिव्हाइसच्या पेअरिंग क्रेडेंशियलसाठी होम डिरेक्टरी शोधता आली नाही.

journal.cli.sol.link.bundle.invalid = { $path } येथील '{ $label }' लेबलसाठी लिंक बंडल अवैध आहे: { $error }. हे डिव्हाइस पेअर करण्यासाठी `{ $solstone_link_join }` चालवा.

journal.cli.sol.link.bundle.multiple = अनेक लिंक बंडल आढळले: { $labels }. एक निवडण्यासाठी { $label } द्या.

journal.cli.sol.link.bundle.none = { $path } अंतर्गत कोणतेही लिंक बंडल आढळले नाही. हे डिव्हाइस पेअर करण्यासाठी `{ $solstone_link_join }` चालवा.

journal.cli.sol.link.bundle.path.missing = { $pl } बंडल सापडले नाही: { $path }

journal.cli.sol.link.bundle.peer.invalid = { $path } मध्ये अवैध { $peer_json }: { $error }

journal.cli.sol.link.confirm.done = तुमच्या जर्नलच्या खुणेची पुष्टी आधीच झाली आहे. काही करण्याची गरज नाही.{ $line_break }

journal.cli.sol.link.confirm.error = { $solstone_link_confirm }: त्रुटी: { $error }{ $line_break }

journal.cli.sol.link.confirm.help = वापर: { $solstone_link_confirm_h_label_ }{ $line_break }{ $line_break }वाट पाहत असलेल्या लिंकसाठी जर्नलच्या खुणेची पुष्टी करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $h_help }{ $space_5 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $line_break }{ $label_label }{ $space_2 }लिंक बंडल लेबल (एकमेव पेअर केलेली लिंक डीफॉल्ट असते){ $line_break }{ $mark_mark }{ $space_4 }तुमच्या जर्नलच्या नेटवर्क व्ह्यूमध्ये दिसणारे खुणेचे दोन शब्द.{ $line_break }{ $space_17 }तुम्हाला विचारण्यासाठी टर्मिनल नसल्यास आवश्यक.{ $line_break }

journal.cli.sol.link.confirm.success = पेअर केले.{ $line_break }

journal.cli.sol.link.confirm.usage.error = वापर: { $solstone_link_confirm_h_label_ }{ $line_break }{ $solstone_link_confirm }: त्रुटी: { $error }{ $line_break }

journal.cli.sol.link.held = तुमच्या जर्नलच्या खुणेची तुम्ही पुष्टी करणे बाकी आहे. तुम्ही पुष्टी करेपर्यंत प्रतीक्षेत असलेले काहीही तुमच्या जर्नलमध्ये जात नाही.{ $line_break }तुम्ही तयार झाल्यावर हे चालवा: { $solstone_link_confirm } { $label_1 } { $label }{ $line_break }

journal.cli.sol.link.join.code.insecure = ही लिंक HTTPS शिवाय रिले पत्ता वापरते. तुमच्या जर्नलमधून नवीन पेअरिंग लिंक घ्या.

journal.cli.sol.link.join.code.invalid = पेअर कोड स्वीकारल्या जाणाऱ्या स्वरूपाशी जुळला नाही. '{ $solstone_call_link_pair }' मधून मिळणारी { $https_go_solstone_app_p }... सारखी पेअरिंग लिंक वापरा.

journal.cli.sol.link.join.code.malformed = चुकीच्या स्वरूपातील पेअरिंग लिंक. पेअरिंग आउटपुटमधील पूर्ण { $https_go_solstone_app_p }... मूल्य वापरा.

journal.cli.sol.link.join.code.nonlocal = पेअरिंग लिंक या डिव्हाइसच्या लोकल नेटवर्कबाहेरील पत्त्याकडे निर्देश करते.

journal.cli.sol.link.join.help = वापर: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $h_help }{ $space_5 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $line_break }{ $home_home }{ $space_4 }प्राप्त करणाऱ्याचे मूळ { $url }{ $line_break }{ $code_code }{ $space_4 }पेअरिंग लिंक { $url }{ $line_break }{ $as_as_role }{ $space_3 }सामील होण्यासाठी ऐच्छिक टॅग{ $line_break }{ $label_label }{ $space_2 }लोकल क्रेडेंशियल लेबल (डीफॉल्ट या कॉम्प्युटरचे होस्टनाव){ $line_break }{ $mark_mark }{ $space_4 }तुमच्या जर्नलच्या नेटवर्क व्ह्यूमध्ये दिसणारे खुणेचे दोन शब्द.{ $line_break }{ $space_17 }तुम्हाला विचारण्यासाठी टर्मिनल नसल्यास आवश्यक.{ $line_break }

journal.cli.sol.link.join.invalid.role = अवैध भूमिका; यापैकी एक अपेक्षित आहे: { $phone }, { $observer }{ $line_break }

journal.cli.sol.link.join.lock.error = { $solstone_link_join }: त्रुटी: { $err }{ $line_break }

journal.cli.sol.link.join.paired = पेअर केले.{ $line_break }क्रेडेंशियल: { $path }{ $line_break }

journal.cli.sol.link.join.pairing.unavailable = लिंक पेअरिंग सांधा उपलब्ध नाही.{ $line_break }

journal.cli.sol.link.join.required.code = खालील आर्ग्युमेंट आवश्यक आहेत: { $code }

journal.cli.sol.link.join.response.large = पेअर प्रतिसादातील { $local_endpoints } खूप मोठा आहे.{ $line_break }

journal.cli.sol.link.join.scope = { $join } आणि { $confirm } फक्त जुने कनेक्शन वापरतात. तुमच्या जर्नलमधून जुन्या ॲपसाठीची पेअरिंग लिंक वापरा.

journal.cli.sol.link.join.target.host = पेअरिंग लिंकच्या लक्ष्यात होस्ट नाही.

journal.cli.sol.link.join.target.port = पेअरिंग लिंकच्या लक्ष्यात स्पष्ट पोर्ट नाही.

journal.cli.sol.link.join.usage.error = वापर: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $solstone_link_join }: त्रुटी: { $error }{ $line_break }

journal.cli.sol.link.label.character = { $label } मध्ये फक्त अक्षरे, अंक, '-', '_' आणि '.' असू शकतात

journal.cli.sol.link.label.empty = { $label } रिकामे नसावे

journal.cli.sol.link.label.length = { $label } जास्तीत जास्त 80 अक्षरांचे असावे

journal.cli.sol.link.label.separator = { $label } मध्ये पाथ सेपरेटर नसावेत

journal.cli.sol.link.label.start = { $label } ची सुरुवात '.' ने होऊ नये

journal.cli.sol.link.label.traversal = { $label } मध्ये '..' नसावे

journal.cli.sol.link.mark.ask.identified = हे तुमच्या जर्नलशी जुळते का? { $yes } किंवा { $no } टाइप करा:

journal.cli.sol.link.mark.ask.unavailable = तरीही पेअर करण्यासाठी { $continue } टाइप करा, किंवा थांबण्यासाठी { $cancel }:

journal.cli.sol.link.mark.confirm.cancel = पेअरिंग रद्द केले. तुमच्या जर्नलमधून नवीन पेअरिंग लिंक घ्या आणि तयार झाल्यावर { $solstone_link_join } पुन्हा चालवा.{ $line_break }

journal.cli.sol.link.mark.confirm.mismatch = पेअर केले नाही.{ $line_break }तुमच्या जर्नलवर दिसणाऱ्या खुणेशी ही खूण जुळत नाही असे तुम्ही सांगितले, त्यामुळे हा कॉम्प्युटर पेअर केलेला नाही. कदाचित तुम्ही चुकीची लिंक पेस्ट केली असेल किंवा काहीतरी बरोबर नसेल. तुमच्या जर्नलमधून नवीन पेअरिंग लिंक घ्या आणि { $solstone_link_join } पुन्हा चालवा, किंवा { $support_solstone_app } वर ईमेल करा आणि आम्ही मदत करू.{ $line_break }

journal.cli.sol.link.mark.confirm.terminal = { $solstone_link_confirm } येथे तुम्हाला तुमच्या जर्नलच्या खुणेबद्दल विचारू शकत नाही. ते टर्मिनलमध्ये चालवा, किंवा { $mark_word_word } सह खुणेचे दोन शब्द द्या.{ $line_break }

journal.cli.sol.link.mark.confirm.unavailable = हा कॉम्प्युटर जर्नलची खूण काढू शकला नाही, त्यामुळे तुम्ही दिलेले शब्द जुळवता येत नाहीत. तुमच्या जर्नलच्या खुणेची तुम्ही पुष्टी करणे बाकी आहे. तुम्ही पुष्टी करेपर्यंत प्रतीक्षेत असलेले काहीही तुमच्या जर्नलमध्ये जात नाही. स्वतः ठरवण्यासाठी टर्मिनलमध्ये { $solstone_link_confirm } चालवा.{ $line_break }

journal.cli.sol.link.mark.confirm.wrong = पेअर केले नाही.{ $line_break }तुम्ही दिलेले खुणेचे शब्द जर्नलच्या खुणेशी जुळत नाहीत, त्यामुळे हा कॉम्प्युटर पेअर केलेला नाही. शब्द तपासा, तुमच्या जर्नलमधून नवीन पेअरिंग लिंक घ्या आणि { $solstone_link_join } पुन्हा चालवा.{ $line_break }

journal.cli.sol.link.mark.join.cancel = पेअरिंग रद्द केले. या कॉम्प्युटरने ठेवलेले काहीही या लिंकवरून त्या जर्नलकडे गेले नाही. तुमच्या जर्नलमधून नवीन पेअरिंग लिंक घ्या आणि तयार झाल्यावर { $solstone_link_join } पुन्हा चालवा.{ $line_break }

journal.cli.sol.link.mark.join.mismatch = पेअर केले नाही.{ $line_break }तुमच्या जर्नलवर दिसणाऱ्या खुणेशी ही खूण जुळत नाही असे तुम्ही सांगितले, त्यामुळे हा कॉम्प्युटर पेअर केलेला नाही आणि याने ठेवलेले काहीही या लिंकवरून त्या जर्नलकडे गेले नाही. कदाचित तुम्ही चुकीची लिंक पेस्ट केली असेल किंवा काहीतरी बरोबर नसेल. तुमच्या जर्नलमधून नवीन पेअरिंग लिंक घ्या आणि { $solstone_link_join } पुन्हा चालवा, किंवा { $support_solstone_app } वर ईमेल करा आणि आम्ही मदत करू.{ $line_break }

journal.cli.sol.link.mark.join.unverifiable = पडताळणी करता आली नाही.{ $line_break }हा कॉम्प्युटर जर्नलची खूण काढू शकला नाही, त्यामुळे तुम्ही दिलेले शब्द जुळवता येत नाहीत. हा कॉम्प्युटर पेअर केलेला नाही आणि याने ठेवलेले काहीही या लिंकवरून त्या जर्नलकडे गेले नाही. तुमच्या जर्नलमधून नवीन पेअरिंग लिंक घ्या आणि स्वतः ठरवण्यासाठी टर्मिनलमध्ये { $solstone_link_join } चालवा.{ $line_break }

journal.cli.sol.link.mark.join.wrong = पेअर केले नाही.{ $line_break }तुम्ही दिलेले खुणेचे शब्द जर्नलच्या खुणेशी जुळत नाहीत, त्यामुळे हा कॉम्प्युटर पेअर केलेला नाही आणि याने ठेवलेले काहीही या लिंकवरून त्या जर्नलकडे गेले नाही. शब्द तपासा, तुमच्या जर्नलमधून नवीन पेअरिंग लिंक घ्या आणि { $solstone_link_join } पुन्हा चालवा.{ $line_break }

journal.cli.sol.link.mark.prompt.identified = आणखी एक पायरी: तुमच्या जर्नलची खूण तपासा.{ $line_break }{ $line_break }{ $space_2 }तुमच्या जर्नलची खूण: { $spoken }{ $line_break }{ $line_break }तुमचे जर्नल त्याच्या नेटवर्क व्ह्यूमध्ये हीच खूण दाखवते. ती नेमकी जुळली पाहिजे.{ $line_break }हे तुमच्या जर्नलशी जुळते का? { $yes } किंवा { $no } टाइप करा:{ $line_break }

journal.cli.sol.link.mark.prompt.unavailable = आणखी एक पायरी: तुमच्या जर्नलची खूण तपासा.{ $line_break }{ $line_break }{ $space_2 }तुमच्या जर्नलची खूण: सध्या उपलब्ध नाही{ $line_break }{ $line_break }पडताळणी करता आली नाही.{ $line_break }हा कॉम्प्युटर तुमच्या जर्नलची खूण काढू शकला नाही, त्यामुळे तुलना करण्यासाठी काहीही नाही. लिंक तुमच्याच जर्नलमधून आल्याची खात्री असेल तरच { $continue } टाइप करा.{ $line_break }तरीही पेअर करण्यासाठी { $continue } टाइप करा, किंवा थांबण्यासाठी { $cancel }:{ $line_break }

journal.cli.sol.link.mark.terminal.required = { $solstone_link_join } येथे तुम्हाला तुमच्या जर्नलच्या खुणेबद्दल विचारू शकत नाही. ते टर्मिनलमध्ये चालवा, किंवा { $mark_word_word } सह खुणेचे दोन शब्द द्या.{ $line_break }

journal.cli.sol.link.mark.usage = तुमच्या जर्नलच्या खुणेचे दोन शब्द द्या, जसे { $mark_bramble_quokka }.{ $line_break }

journal.cli.sol.link.open.error = { $solstone_link_open }: त्रुटी: { $error }{ $line_break }

journal.cli.sol.link.open.failed = { $solstone_link_serve } कडून ब्राउझर लिंक मिळवता आली नाही. पुन्हा प्रयत्न करा.{ $line_break }

journal.cli.sol.link.open.help = वापर: { $solstone_link_open_usage }{ $line_break }{ $line_break }तुमच्या ब्राउझरमध्ये तुमचे सुरू असलेले जर्नल उघडा.{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $path_arg }{ $space_13 }उघडायचे पेज (डीफॉल्ट: { $slash }){ $line_break }{ $line_break }पर्याय:{ $line_break }{ $h_help }{ $space_5 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $line_break }{ $label_label }{ $space_2 }लिंक बंडल लेबल (एकमेव पेअर केलेली लिंक डीफॉल्ट असते){ $line_break }

journal.cli.sol.link.open.manual = ही लिंक 30 सेकंदांत तुमच्या ब्राउझरमध्ये उघडा. ती एकदाच काम करते:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.manual.open = ही लिंक तुमच्या ब्राउझरमध्ये उघडा:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.old.serve = ही लिंक जुन्या आवृत्तीवरून दिली जात आहे. { $solstone_link_serve } रीस्टार्ट करा, मग पुन्हा प्रयत्न करा.{ $line_break }

journal.cli.sol.link.open.opened = तुमच्या ब्राउझरमध्ये तुमचे जर्नल उघडले.{ $line_break }

journal.cli.sol.link.open.path.invalid = { $path } ची सुरुवात { $slash } ने झाली पाहिजे

journal.cli.sol.link.open.stopped = ही लिंक दिली जात नाही. ती { $solstone_link_serve } ने सुरू करा, मग पुन्हा प्रयत्न करा.{ $line_break }

journal.cli.sol.link.open.unverified = तुमचे खाते ही लिंक चालवत असल्याची खात्री करता आली नाही, त्यामुळे कोणतीही ब्राउझर लिंक मागवली नाही.{ $line_break }

journal.cli.sol.link.open.usage.error = वापर: { $solstone_link_open_usage }{ $line_break }{ $solstone_link_open }: त्रुटी: { $error }{ $line_break }

journal.cli.sol.link.pair.closed = पेअरिंग अयशस्वी झाले: पेअरिंगची वेळ संपली आहे किंवा बंद झाली आहे. नवीन पेअरिंग कोड तयार करा आणि पुन्हा प्रयत्न करा.

journal.cli.sol.link.pair.enrollment = रिलेने डिव्हाइस नावनोंदणी नाकारली ({ $endpoint } { $http } { $status }).

journal.cli.sol.link.pair.failed = पेअरिंग अयशस्वी झाले ({ $code }). नवीन पेअरिंग कोड तयार करा आणि पुन्हा प्रयत्न करा.

journal.cli.sol.link.pair.listener = पेअरिंग लिसनरशी कनेक्ट करता आले नाही.

journal.cli.sol.link.pair.rejected = पेअरिंग अयशस्वी झाले ({ $http } { $status }): पेअरिंगची वेळ संपली आहे किंवा कोड आधीच वापरला गेला आहे.

journal.cli.sol.link.relay.abnormal = रिले कनेक्शन अचानक बंद झाले. पुन्हा प्रयत्न करा किंवा { $lan_vpn } वर { $direct } वापरा.

journal.cli.sol.link.relay.closed = रिले पेअरिंगची वेळ संपली आहे. नवीन कोडसह { $solstone_link_join } पुन्हा चालवा.

journal.cli.sol.link.relay.offline = रिले सांगतो की तुमचे जर्नल ऑफलाइन आहे. जर्नल सुरू करा किंवा LAN/VPN वर { $direct } वापरा.

journal.cli.sol.link.relay.overflow = रिलेवर तात्पुरता जास्त ताण आला आहे. पुन्हा प्रयत्न करा किंवा { $lan_vpn } वर { $direct } वापरा.

journal.cli.sol.link.relay.stalled = रिले कनेक्शन अडकले आहे. पुन्हा प्रयत्न करा किंवा { $lan_vpn } वर { $direct } वापरा.

journal.cli.sol.link.relay.unauthorized = रिलेने हे डिव्हाइस टोकन नाकारले. या डिव्हाइससाठी { $solstone_link_join } पुन्हा चालवा.

journal.cli.sol.link.relay.unknown = रिलेला हे जर्नल माहीत नाही. { $solstone_link_join } पुन्हा चालवा.

journal.cli.sol.link.relay.unpaid = रिलेने कनेक्शन नाकारले. तुम्ही तुमच्या जर्नलपर्यंत थेट पोहोचू शकत असल्यास, { $direct } वर स्विच करा.

journal.cli.sol.link.relay.upgrade = रिलेने WebSocket अपग्रेड नाकारले. { $relay_url } तपासा आणि पुन्हा प्रयत्न करा.

journal.cli.sol.link.response.attestation = पेअर प्रतिसादात { $home_attestation } नाही

journal.cli.sol.link.response.cert = पेअर प्रतिसादात { $client_cert } नाही

journal.cli.sol.link.response.chain = पेअर प्रतिसादात { $ca_chain } नाही

journal.cli.sol.link.response.endpoints = पेअर प्रतिसादातील { $local_endpoints } ॲरे असले पाहिजे.

journal.cli.sol.link.response.instance = पेअर प्रतिसादात { $instance_id } नाही

journal.cli.sol.link.response.key = पेअर प्रतिसादात तयार केलेली क्लायंट की नाही

journal.cli.sol.link.serve.bind.failed = { $value_127_0_0_1 }{ $port } बाइंड करता आले नाही: बाइंड अयशस्वी झाले

journal.cli.sol.link.serve.bind.in.use = { $value_127_0_0_1 }{ $port } बाइंड करता आले नाही: पत्ता आधीच वापरात आहे. दुसरे `{ $solstone_link_serve }` किंवा Convey तो पोर्ट वापरत असावे.

journal.cli.sol.link.serve.bridge.failed = सेवा सुरू करण्याआधी नेटिव्ह लिंक ब्रिज सेटअप अयशस्वी झाला. { $solstone_core } पुन्हा इंस्टॉल करून पुन्हा प्रयत्न करा.

journal.cli.sol.link.serve.credentials.invalid = लिंक क्रेडेंशियल अवैध आहेत. { $solstone_link_serve } च्या आधी { $solstone_link_join } चालवा.

journal.cli.sol.link.serve.endpoint.failed = या लिंकसाठी खाजगी एंडपॉइंट तयार करता आला नाही, त्यामुळे { $solstone_link_serve } सुरू झाले नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.cli.sol.link.serve.endpoint.in.use = या लिंकसाठी दुसरे { $solstone_link_serve } आधीच सुरू आहे. ते थांबवा, मग पुन्हा प्रयत्न करा.

journal.cli.sol.link.serve.forward.direct = थेट कनेक्शनने पुढे पाठवत आहे: { $value_127_0_0_1 }{ $port } -> { $mark }{ $line_break }

journal.cli.sol.link.serve.forward.direct.unnamed = थेट कनेक्शनने पुढे पाठवत आहे: { $value_127_0_0_1 }{ $port } -> तुमचे जर्नल{ $line_break }

journal.cli.sol.link.serve.forward.either = थेट किंवा रिलेने पुढे पाठवत आहे: { $value_127_0_0_1 }{ $port } -> { $mark }{ $line_break }

journal.cli.sol.link.serve.forward.either.unnamed = थेट किंवा रिलेने पुढे पाठवत आहे: { $value_127_0_0_1 }{ $port } -> तुमचे जर्नल{ $line_break }

journal.cli.sol.link.serve.forward.relay = फक्त रिलेने पुढे पाठवत आहे: { $value_127_0_0_1 }{ $port } -> { $mark }{ $line_break }

journal.cli.sol.link.serve.forward.relay.unnamed = फक्त रिलेने पुढे पाठवत आहे: { $value_127_0_0_1 }{ $port } -> तुमचे जर्नल{ $line_break }

journal.cli.sol.link.serve.help.access = वापर: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $open_usage }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $h_help }{ $space_12 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $line_break }{ $label_label }{ $space_9 }लिंक बंडल लेबल{ $line_break }{ $port_port }{ $space_11 }सेवा देण्याचा लूपबॅक पोर्ट (डीफॉल्ट: 5015){ $line_break }{ $relay_url_relay_url }{ $line_break }{ $space_24 }रिले { $url } ओव्हरराइड करा{ $line_break }{ $direct }{ $space_14 }फक्त थेट: रिलेशिवाय थेट कनेक्शनने{ $line_break }{ $space_24 }जर्नलपर्यंत पोहोचा. रिलेवर अवलंबून राहू नये म्हणून{ $line_break }{ $space_24 }जेव्हा तुमचे जर्नल थेट उपलब्ध असेल (तेच नेटवर्क/VPN){ $line_break }{ $space_24 }तेव्हा वापरा.{ $line_break }{ $relay_only }{ $space_10 }फक्त रिले: थेट कनेक्शन कधीही न वापरता{ $line_break }{ $space_24 }रिलेमधून जर्नलपर्यंत पोहोचा. तुमचे जर्नल लोकल नेटवर्कवर{ $line_break }{ $space_24 }उपलब्ध असले तरीही थेट कनेक्शनचा प्रयत्न करायचा नसेल{ $line_break }{ $space_24 }तेव्हा वापरा.{ $line_break }{ $open }{ $space_16 }खुला ॲक्सेस: या कॉम्प्युटरवरील कोणतेही खाते हा पोर्ट{ $line_break }{ $space_24 }वापरू शकते. त्याशिवाय { $solstone_link_serve } फक्त{ $line_break }{ $space_24 }तुमच्या खात्यालाच उत्तर देते: खाजगी एंडपॉइंटमधून{ $line_break }{ $space_24 }{ $solstone } कमांड आणि { $solstone_link_open } मधून{ $line_break }{ $space_24 }तुमचा ब्राउझर.{ $line_break }

journal.cli.sol.link.serve.mark.unnamed = या लिंक बंडलकडे जर्नल ID नाही, त्यामुळे त्याला नाव देता येत नाही. { $solstone_link_join } पुन्हा चालवा.{ $line_break }

journal.cli.sol.link.serve.policy.conflict = आर्ग्युमेंट { $direct }: { $relay_only } आर्ग्युमेंटसोबत वापरता येत नाही

journal.cli.sol.link.serve.port.invalid = आर्ग्युमेंट { $port }: अवैध पूर्णांक मूल्य: '{ $value }'

journal.cli.sol.link.serve.port.range = { $port } हे 1 ते 65535 च्या दरम्यान असले पाहिजे

journal.cli.sol.link.serve.private = हा पोर्ट फक्त तुमच्या खात्यालाच उत्तर देतो. ब्राउझरमध्ये तुमचे जर्नल उघडण्यासाठी { $solstone_link_open } चालवा.

journal.cli.sol.link.serve.runtime.unavailable = नेटिव्ह लिंक रनटाइम उपलब्ध नाही. { $solstone_core } पुन्हा इंस्टॉल करा आणि पुन्हा प्रयत्न करा.

journal.cli.sol.link.serve.unavailable = लिंक सर्व्ह सांधा उपलब्ध नाही.{ $line_break }

journal.cli.sol.link.serve.usage.error = वापर: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $line_break }{ $solstone_link_serve }: त्रुटी: { $error }{ $line_break }

journal.cli.sol.link.serve.warning = चेतावणी: फक्त विश्वासार्ह सिस्टमवर डेव्हलपमेंट वापरासाठी.{ $line_break }हा ब्रिज लोकल कॉलरला पेअर केलेल्या मालकांचा संपूर्ण जर्नल { $api } अधिकार देतो.{ $line_break }ज्या सिस्टमवर चालणारे सर्व सॉफ्टवेअर विश्वासार्ह आहे तेथेच हा चालवा.

journal.cli.sol.link.sighting.certainty = { $line_break }{ $line_break }हे थेट कनेक्शनपेक्षा कमी खात्रीशीर आहे.

journal.cli.sol.link.sighting.claim.unshown = उत्तर देणारे:{ $space_2 }स्वतः सांगितलेली ओळख दाखवता आली नाही (सांगितलेली, पडताळलेली नाही)

journal.cli.sol.link.sighting.claimed = उत्तर देणारे:{ $space_2 }{ $spoken } (सांगितलेली, पडताळलेली नाही)

journal.cli.sol.link.sighting.direct = { $addr } येथे अज्ञात जर्नल आढळले:

journal.cli.sol.link.sighting.journal = तुमचे जर्नल:{ $space_3 }{ $spoken }

journal.cli.sol.link.sighting.no.identity = उत्तर देणारे:{ $space_2 }कोणतीही ओळख दाखवली नाही

journal.cli.sol.link.sighting.relay = रिलेमधून अज्ञात जर्नल आढळले:

journal.cli.sol.link.sighting.reset = { $line_break }{ $line_break }तुम्ही अलीकडे तुमचे जर्नल रीसेट केले असल्यास हे डिव्हाइस पुन्हा पेअर करा.

journal.cli.sol.link.status.access.open = ॲक्सेस: या कॉम्प्युटरवरील कोणतेही खाते; { $endpoint } येथे खाजगी एंडपॉइंट{ $line_break }

journal.cli.sol.link.status.access.private = ॲक्सेस: फक्त तुमचे खाते, { $endpoint } येथे{ $line_break }

journal.cli.sol.link.status.error = { $solstone_link_status }: त्रुटी: { $error }{ $line_break }

journal.cli.sol.link.status.help = वापर: { $solstone_link_status_h_label_l }{ $line_break }{ $line_break }लिंकची स्थिती आणि आढळलेली दूरच्या जर्नलची आवृत्ती दाखवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $h_help }{ $space_5 }हा मदत संदेश दाखवा आणि बाहेर पडा{ $line_break }{ $label_label }{ $space_2 }लिंक बंडल लेबल (एकमेव पेअर केलेली लिंक डीफॉल्ट असते){ $line_break }

journal.cli.sol.link.status.label = लेबल: { $label }{ $line_break }

journal.cli.sol.link.status.live = स्थिती: { $state }{ $line_break }

journal.cli.sol.link.status.persist.warning = चेतावणी: कनेक्शनमधील बदल सेव्ह झाले नसतील. तुमची क्रेडेंशियल जपून ठेवा; आधीची स्थिती अजून डिस्कवर असू शकते.{ $line_break }

journal.cli.sol.link.status.stopped = स्थिती: थांबले{ $line_break }

journal.cli.sol.link.status.unverified = स्थिती: पडताळणी झाली नाही: त्याच्या खाजगी एंडपॉइंटवर काहीतरी आहे, पण ते तुमचे असल्याची खात्री करता आली नाही{ $line_break }

journal.cli.sol.link.status.usage.error = वापर: { $solstone_link_status_h_label_l }{ $line_break }{ $solstone_link_status }: त्रुटी: { $error }{ $line_break }

journal.cli.sol.link.status.version.fresh = जर्नलची आवृत्ती: { $version }{ $line_break }

journal.cli.sol.link.status.version.last = जर्नलची आवृत्ती: { $version } (शेवटची माहीत असलेली){ $line_break }

journal.cli.sol.link.status.version.unknown = जर्नलची आवृत्ती: अज्ञात{ $line_break }

journal.cli.sol.link.transport.credential = लिंक क्रेडेंशियल अवैध आहेत. या डिव्हाइससाठी { $solstone_link_join } पुन्हा चालवा.

journal.cli.sol.link.transport.enroll.rejected = रिले नावनोंदणी { $http } { $status } ने नाकारली गेली. बंडल ॲटेस्टेशन जुने असल्यास { $solstone_link_join } पुन्हा चालवा.

journal.cli.sol.link.transport.enrollment = लिंक क्रेडेंशियल किंवा रिले नावनोंदणी अयशस्वी झाली. पुन्हा प्रयत्न करूनही ठीक न झाल्यास { $solstone_link_join } पुन्हा चालवा.

journal.cli.sol.link.transport.framing = सेवा देताना { $spl } स्ट्रीम फ्रेमिंग अयशस्वी झाले. पुन्हा प्रयत्न करा; असेच सुरू राहिल्यास पुन्हा पेअर करा.

journal.cli.sol.link.transport.http = लिंकवरून आलेला जर्नलचा प्रतिसाद वाचता आला नाही. दोन्ही बाजू अपडेट करा किंवा पुन्हा प्रयत्न करा.

journal.cli.sol.link.transport.io = सेवा देताना लिंक ट्रान्सपोर्ट I/O अयशस्वी झाले. { $lan_vpn } किंवा रिलेवर जर्नलशी संपर्क होतो का ते तपासा, मग पुन्हा प्रयत्न करा.

journal.cli.sol.link.transport.json = रिले किंवा ब्रिज { $json } वाचता आले नाही. रिले { $url } तपासा आणि पुन्हा प्रयत्न करा.

journal.cli.sol.link.transport.no.endpoint = कोणताही जर्नल एंडपॉइंट उपलब्ध नाही. तुम्ही मुद्दाम { $direct } वापरत नसल्यास { $solstone_link_join } पुन्हा चालवा किंवा { $relay_url } द्या.

journal.cli.sol.link.transport.not.paired = लिंक क्रेडेंशियल गहाळ आहेत. { $solstone_link_serve } च्या आधी { $solstone_link_join } चालवा.

journal.cli.sol.link.transport.offset = लोकल ऑफसेट शोधता आला नाही. सिस्टमचे घड्याळ तपासा आणि पुन्हा प्रयत्न करा.

journal.cli.sol.link.transport.pair.data = साठवलेला पेअरिंग डेटा अवैध आहे. या डिव्हाइससाठी { $solstone_link_join } पुन्हा चालवा.

journal.cli.sol.link.transport.refresh.rejected = रिले टोकन रिफ्रेश { $http } { $status } ने नाकारला गेला. या डिव्हाइससाठी { $solstone_link_join } पुन्हा चालवा.

journal.cli.sol.link.transport.rejected = पेअर केलेल्या जर्नलने लिंक विनंती { $http } { $status } ने नाकारली.

journal.cli.sol.link.transport.tls = सुरक्षित लिंक हँडशेक अयशस्वी झाला. जर्नलचे सर्टिफिकेट किंवा पेअरिंग बदलले असल्यास { $solstone_link_join } पुन्हा चालवा.

journal.cli.sol.link.unpaired.instructions = या डिव्हाइसला सेव्ह केलेल्या पेअरिंगने तुमच्या जर्नलशी कनेक्ट होता येत नाही. पुन्हा पेअर करण्यासाठी '{ $solstone_link_serve }' थांबवा, { $path } फोल्डर काढून टाका, '{ $solstone_link_join_code_new_pa }' चालवा, मग '{ $solstone_link_serve }' पुन्हा सुरू करा.{ $line_break }

journal.cli.sol.moved = '{ $command }' आता '{ $journal_command } { $command }' येथे हलवले आहे; त्याऐवजी ते चालवा.{ $line_break }(या कॉम्प्युटरवर जर्नल चालवणाऱ्या कमांड '{ $journal_command }' अंतर्गत आहेत; '{ $journal_help }' पहा.)

journal.cli.sol.moved.navigate = `{ $solstone_journal_navigate }` येथे हलवले: त्याऐवजी ते चालवा.{ $line_break }

journal.cli.sol.profile.cadence = वारंवारता:

journal.cli.sol.profile.description = description: { $value }

journal.cli.sol.profile.detached = वेगळे केलेले पैलू: { $detached_label }

journal.cli.sol.profile.entity.id = entity_id: { $value }

journal.cli.sol.profile.full.interactions = { $space_2 }recent_interactions_count_30d: { $value }

journal.cli.sol.profile.full.interval = { $space_2 }avg_interval_days: { $value }

journal.cli.sol.profile.full.last.seen = { $space_2 }last_seen: { $value }

journal.cli.sol.profile.full.quiet = { $space_2 }gone_quiet_days: { $value }

journal.cli.sol.profile.identity = { $name } · { $kind } · facets={ $facets } · self={ $self_value } · hidden={ $hidden }

journal.cli.sol.profile.interactions = recent_interactions_count_30d: { $value }

journal.cli.sol.profile.interval = avg_interval_days: { $value }

journal.cli.sol.profile.last.seen = last_seen: { $value }

journal.cli.sol.profile.name = name: { $value }

journal.cli.sol.profile.not.found = प्रोफाइल सापडले नाही: { $name }

journal.cli.sol.profile.quiet = gone_quiet_days: { $value }

journal.cli.sol.profile.type = type: { $value }

journal.cli.sol.resident.platform = या प्लॅटफॉर्मवर बंद करण्याचे सिग्नल उपलब्ध नाहीत

journal.cli.sol.resident.signal = नेटिव्ह { $solstone_name } रेसिडेंट सिग्नल सेटअप अयशस्वी झाला: { $error }

journal.cli.sol.resident.startup = नेटिव्ह { $solstone_name } रेसिडेंट स्टार्टअप फ्लश अयशस्वी झाला: { $error }

journal.cli.sol.root.inspect = नेटिव्ह { $solstone_name } प्रोजेक्ट रूट शोधता आले नाही: सध्याची एक्झिक्युटेबल फाइल तपासता आली नाही: { $error }

journal.cli.sol.root.package = नेटिव्ह { $solstone_name } प्रोजेक्ट रूट शोधता आले नाही: { $path } वरून सोर्स चेकआउट किंवा इंस्टॉल केलेले { $solstone_name } पॅकेज सापडले नाही

journal.cli.sol.skills.agent.invalid = { $skill_command }: त्रुटी: { $agent_flag } { $agent } ला सपोर्ट नाही

journal.cli.sol.skills.agent.required = { $skill_command }: त्रुटी: { $agent_flag } साठी मूल्य आवश्यक आहे

journal.cli.sol.skills.argument.invalid = { $skill_command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट { $argument }

journal.cli.sol.skills.bundle.linked = बंडल केलेल्या skill मध्ये लिंक केलेल्या किंवा विशेष नोंदी आहेत

journal.cli.sol.skills.cleanup.failed = युजर skill रिफ्रेश करणे: { $path } इंस्टॉल केले; { $backup } येथील जुन्या skill ची साफसफाई अयशस्वी झाली: { $error }

journal.cli.sol.skills.config.decode = कॉन्फिगरेशन जर्नल डीकोड त्रुटी: { $kind }

journal.cli.sol.skills.config.not.directory = { $path } ही डिरेक्टरी नाही

journal.cli.sol.skills.copy.special = युजर skill डिरेक्टरी ट्रीमध्ये विशेष फाइल वापरण्यास परवानगी नाही

journal.cli.sol.skills.copy.symlink = युजर skill डिरेक्टरी ट्रीमध्ये सिम्बॉलिक लिंक वापरण्यास परवानगी नाही

journal.cli.sol.skills.cwd.failed = { $solstone }: नेटिव्ह skill साठी सध्याची डिरेक्टरी उपलब्ध नाही: { $error }. ही कमांड ॲक्सेस असलेल्या डिरेक्टरीमधून चालवा.

journal.cli.sol.skills.exe.current = सध्याची एक्झिक्युटेबल फाइल शोधता आली नाही: { $error }

journal.cli.sol.skills.exe.parent = सध्याच्या एक्झिक्युटेबल फाइलला वरची डिरेक्टरी नाही

journal.cli.sol.skills.file.utf = { $skill_file } हे वैध { $encoding } नाही: { $error }

journal.cli.sol.skills.home.absolute = होम पूर्ण पाथ असला पाहिजे

journal.cli.sol.skills.home.missing = { $solstone }: नेटिव्ह skill साठी होम उपलब्ध नाही. तुमच्या होम डिरेक्टरीसाठी { $home } सेट करा.

journal.cli.sol.skills.identity.census = मोजणी वाचता आली नाही: { $detail }

journal.cli.sol.skills.identity.home.must.be.absolute = होम पूर्ण पाथ असला पाहिजे

journal.cli.sol.skills.identity.installation.identity.is.unsupported.for.android = Android साठी इंस्टॉलेशन ओळखीला सपोर्ट नाही

journal.cli.sol.skills.identity.io.clone.namespace.directory = नेमस्पेस डिरेक्टरीची कॉपी तयार करणे: { $error }

journal.cli.sol.skills.identity.io.clone.namespace.registry = नेमस्पेस रजिस्टरची कॉपी तयार करणे: { $error }

journal.cli.sol.skills.identity.io.open.home.directory = होम डिरेक्टरी उघडणे: { $error }

journal.cli.sol.skills.identity.io.open.namespace.directory = नेमस्पेस डिरेक्टरी उघडणे: { $error }

journal.cli.sol.skills.identity.io.open.namespace.registry = नेमस्पेस रजिस्टर उघडणे: { $error }

journal.cli.sol.skills.identity.io.read.namespace.registry = नेमस्पेस रजिस्टर वाचणे: { $error }

journal.cli.sol.skills.identity.io.stat.storage.directory = स्टोरेज डिरेक्टरीची माहिती घेणे: { $error }

journal.cli.sol.skills.identity.io.stat.storage.file = स्टोरेज फाइलची माहिती घेणे: { $error }

journal.cli.sol.skills.identity.namespace.entry.is.not.lowercase.hex = नेमस्पेस नोंद लहान अक्षरांतील हेक्समध्ये नाही

journal.cli.sol.skills.identity.namespace.registry.entries.limit = नेमस्पेस रजिस्टरमध्ये 1024 पेक्षा जास्त नोंदी आहेत

journal.cli.sol.skills.identity.namespace.registry.size.limit = नेमस्पेस रजिस्टर 16 MiB पेक्षा मोठे आहे

journal.cli.sol.skills.identity.path.escapes.its.absolute.root = पाथ त्याच्या पूर्ण रूटच्या बाहेर जातो

journal.cli.sol.skills.identity.path.must.be.absolute.and.nul.free = पाथ पूर्ण आणि NUL-मुक्त असला पाहिजे

journal.cli.sol.skills.identity.root = { $path } मधून रूट टोकन काढता आले नाही: { $detail }

journal.cli.sol.skills.identity.storage.directory.does.not.have.private.mode = स्टोरेज डिरेक्टरीचा मोड { $mode } नाही

journal.cli.sol.skills.identity.storage.directory.is.not.owned.by.the.current.user = हे इंस्टॉलेशन या कॉम्प्युटरच्या प्रोफाइलवरून वापरता येत नाही.

journal.cli.sol.skills.identity.storage.file.does.not.have.private.mode = स्टोरेज फाइलचा मोड { $mode } नाही

journal.cli.sol.skills.identity.storage.file.is.not.owned.by.the.current.user = हे इंस्टॉलेशन या कॉम्प्युटरच्या प्रोफाइलवरून वापरता येत नाही.

journal.cli.sol.skills.install.done = { $agent } { $skill } इंस्टॉल केले -> { $path }

journal.cli.sol.skills.journal.absolute = निवडलेले जर्नल पूर्ण पाथ असले पाहिजे

journal.cli.sol.skills.journal.resolved = शोधलेला जर्नलचा पाथ पूर्ण नाही

journal.cli.sol.skills.operation.error = त्रुटी: { $operation } { $path }: { $detail }

journal.cli.sol.skills.owner.base = { $path } ही तुमची होम डिरेक्टरी म्हणून वापरता आली नाही: { $detail }

journal.cli.sol.skills.path.absolute = पाथ पूर्ण असला पाहिजे

journal.cli.sol.skills.path.ancestor.absent = अस्तित्वात असलेली वरची डिरेक्टरी { $path } साठी सापडली नाही

journal.cli.sol.skills.path.canonical = { $path } च्या वरच्या डिरेक्टरीला अधिकृत रूप देता आले नाही: { $error }

journal.cli.sol.skills.path.inspect = { $path } ची वरची डिरेक्टरी तपासता आली नाही: { $error }

journal.cli.sol.skills.path.overlap = पाथ { $path } संरक्षित जर्नलशी ओव्हरलॅप होतो

journal.cli.sol.skills.path.resolved.overlap = शोधलेला वरच्या डिरेक्टरीचा पाथ { $path } संरक्षित जर्नलशी ओव्हरलॅप होतो

journal.cli.sol.skills.payload.failed = { $solstone }: नेटिव्ह skill चे पेलोड रूट उपलब्ध नाही: { $detail }. { $solstone } आणि { $core } पुन्हा इंस्टॉल करा.

journal.cli.sol.skills.payload.project = त्रुटी: { $path } येथे प्रोजेक्ट skill अपेक्षित आहे

journal.cli.sol.skills.payload.umbrella = त्रुटी: { $skill_file } ({ $path }) येथे बंडल केलेली मुख्य skill अपेक्षित आहे

journal.cli.sol.skills.project.agent = त्रुटी: { $project_flag } सोबत { $agent_flag } { $agent } ला सपोर्ट नाही; { $all_option } किंवा { $claude_option } वापरा

journal.cli.sol.skills.project.agent.v2 = त्रुटी: { $project_flag } सोबत { $agent_flag } { $agent } ला सपोर्ट नाही; { $all_option }, { $claude_option } किंवा { $agents_option } वापरा

journal.cli.sol.skills.project.missing = प्रोजेक्ट skill { $path } येथे अपेक्षित आहे

journal.cli.sol.skills.publish.rollback = skill जागी ठेवणे अयशस्वी झाले: { $error }; रिस्टोअर करणे अयशस्वी झाले: { $restore }; बॅकअप पाथ: { $path }

journal.cli.sol.skills.registry.unknown = इंस्टॉलेशन रजिस्टर अज्ञात आहे

journal.cli.sol.skills.remove.directory = डिरेक्टरी नसलेली गोष्ट काढून टाकण्यास नकार दिला आहे

journal.cli.sol.skills.remove.done = { $agent } { $skill } काढून टाकले -> { $path }

journal.cli.sol.skills.remove.retired = { $agent } { $skill } काढून टाकले (बंद केलेली प्रोडक्ट skill) -> { $path }

journal.cli.sol.skills.remove.stale = { $agent } { $skill } काढून टाकले (जुने झालेले) -> { $path }

journal.cli.sol.skills.remove.symlink = सिम्बॉलिक लिंक नसलेली गोष्ट काढून टाकण्यास नकार दिला आहे

journal.cli.sol.skills.replace.done = { $agent } { $skill } बदलले -> { $path }

journal.cli.sol.skills.skip.absent = { $agent } { $skill } वगळले (काढून टाकण्यासाठी काहीही नाही)

journal.cli.sol.skills.skip.all = कोणतीही AI कोडिंग एजंटची कॉन्फिगरेशन डिरेक्टरी सापडली नाही, skill नावनोंदणी वगळत आहे

journal.cli.sol.skills.skip.config = { $agent } वगळले ({ $path } येथे कॉन्फिगरेशन डिरेक्टरी नाही)

journal.cli.sol.skills.status.absent = { $agent } { $skill } इंस्टॉल केलेले नाही

journal.cli.sol.skills.setup.warning.fix = तुम्हाला तिथे { $brand } ची skill लिंक हवी असल्यास { $paths } बाजूला ठेवा, मग { $command } चालवा

journal.cli.sol.skills.setup.warning.message = { $paths } येथे आधीपासून जे होते ते ठेवले आहे

journal.cli.sol.skills.status.conflict = { $agent } { $skill } टक्कर

journal.cli.sol.skills.status.header = एजंट        skill                स्थिती

journal.cli.sol.skills.status.installed = { $agent } { $skill } इंस्टॉल केलेले आहे

journal.cli.sol.skills.status.outdated = { $agent } { $skill } जुने झालेले आहे

journal.cli.sol.skills.subcommand.invalid = { $skill_command }: त्रुटी: अज्ञात सबकमांड { $command_name }

journal.cli.sol.skills.subcommand.missing = { $skill_command }: त्रुटी: सबकमांड गहाळ आहे

journal.cli.sol.skills.symlink.unsupported = सिम्बॉलिक लिंक तयार करण्याला सपोर्ट नाही

journal.cli.sol.skills.target.ineligible = हे लक्ष्य इंस्टॉल करण्यासाठी पात्र नाही

journal.cli.sol.skills.target.parent = लक्ष्याला वरची डिरेक्टरी नाही

journal.cli.sol.skills.target.preserved = लक्ष्याचा पाथ संरक्षित जर्नलशी ओव्हरलॅप होतो किंवा जतन केलेला आहे

journal.cli.sol.skills.tree.directory = skill डिरेक्टरी ट्रीसाठी साधी डिरेक्टरी आवश्यक आहे

journal.cli.sol.skills.tree.linked = युजर skill डिरेक्टरी ट्रीमध्ये लिंक केलेल्या नोंदी वापरण्यास परवानगी नाही

journal.cli.sol.skills.tree.reference = बंडल केलेल्या skill संदर्भासाठी साधी { $skill_file } असलेली डिरेक्टरी आवश्यक आहे

journal.cli.sol.skills.tree.special = युजर skill डिरेक्टरी ट्रीमध्ये विशेष नोंदी वापरण्यास परवानगी नाही

journal.cli.sol.skills.usage = वापर: { $syntax }

journal.cli.sol.skills.warning.existing = चेतावणी { $agent } { $skill } -> { $path } (लक्ष्यावरील आधीचा मजकूर जतन केला आहे)

journal.cli.sol.skills.warning.retired = चेतावणी { $agent } { $skill } -> { $path } (बंद केलेल्या { $retired_skill } skill शी जुळत नाही; { $path } वरील आधीचा मजकूर जतन केला आहे)

journal.cli.sol.skills.warning.stale = चेतावणी { $agent } { $skill } -> { $path } (जुन्या लक्ष्यावरील आधीचा मजकूर जतन केला आहे)

journal.cli.sol.skills.warning.conflict = चेतावणी { $agent } { $skill } -> { $path } (आधीची लिंक जतन केली आहे; त्याऐवजी तुम्हाला { $brand } ची लिंक हवी असल्यास { $path } बाजूला ठेवा, मग { $command } चालवा)

journal.cli.sol.skills.warning.uninstall.conflict = चेतावणी { $agent } { $skill } -> { $path } (दुसरीकडे निर्देश करते; ठेवले आहे)

journal.cli.sol.skills.warnings = चेतावणी:

journal.cli.sol.speakers.attribute.segment.accumulated.voiceprints = { $line_break }जमा झालेले व्हॉइसप्रिंट:

journal.cli.sol.speakers.attribute.segment.by.method = { $line_break }पद्धतीनुसार:

journal.cli.sol.speakers.attribute.segment.embeddings = { $quantity ->
    [one] { $spacing_2 }{ $entity_id }: { $embeddings } एम्बेडिंग
   *[other] { $spacing_2 }{ $entity_id }: { $embeddings } एम्बेडिंग
}

journal.cli.sol.speakers.attribute.segment.resolved = सोडवलेले:{ $spacing_2 }{ $resolved }

journal.cli.sol.speakers.attribute.segment.sentences = वाक्ये:    { $count }

journal.cli.sol.speakers.attribute.segment.unmatched = न जुळलेले:  { $count }

journal.cli.sol.speakers.attribute.segment.wrote = { $line_break }लिहिले: { $path }

journal.cli.sol.speakers.backfill.completed.count = पूर्ण संख्या:         { $spacing_11 }{ $count }

journal.cli.sol.speakers.backfill.elapsed.s = झालेला वेळ: { $spacing_19 }{ $elapsed } से

journal.cli.sol.speakers.backfill.error.count = त्रुटी संख्या:    { $spacing_15 }{ $count }

journal.cli.sol.speakers.backfill.errors.and.more = { $spacing_2 }... आणि आणखी { $count }

journal.cli.sol.speakers.backfill.failure.detail = अपयशाचा तपशील:   { $spacing_12 }{ $detail }

journal.cli.sol.speakers.backfill.failure.stage = अपयशाचा टप्पा:   { $spacing_13 }{ $stage }

journal.cli.sol.speakers.backfill.last.seen.entities.seen = दिसलेले घटक:    { $spacing_12 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.pending.by.entity = { $line_break }घटकानुसार बाकी:

journal.cli.sol.speakers.backfill.last.seen.rows.pending = बाकी ओळी:    { $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.rows.written = लिहिलेल्या ओळी:{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.speaker.label.files.read = वाचलेल्या वक्ता लेबल फाइल:    { $count }

journal.cli.sol.speakers.backfill.last.seen.voiceprint.rows.scanned = स्कॅन केलेल्या व्हॉइसप्रिंट ओळी:{ $spacing_2 }{ $count }

journal.cli.sol.speakers.backfill.note.backfill.operation.has.immutable = सूचना: राहिलेले काम पूर्ण करण्याच्या { $id } क्रियेचे फ्लॅग बदलता येत नाहीत.{ $line_break }सुसंगत सेटिंग्जसह पुन्हा सुरू करण्यासाठी हे वापरून पहा:{ $line_break }{ $spacing_2 }{ $command } { $option_operation_id } { $id } { $option_commit }{ $line_break }

journal.cli.sol.speakers.backfill.operation.id = क्रिया ID:      { $spacing_14 }{ $op_id }

journal.cli.sol.speakers.backfill.pending.count = बाकी संख्या:      { $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.protected.skipped = संरक्षित (वगळले):        { $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.selected.for.backfill = राहिलेल्या कामासाठी निवडले:{ $spacing_5 }{ $count }

journal.cli.sol.speakers.backfill.starting.speaker.attribution.backfill = वक्ता ओळखण्याचे राहिलेले काम सुरू करत आहे...

journal.cli.sol.speakers.backfill.status = स्थिती:   { $spacing_20 }{ $status }

journal.cli.sol.speakers.backfill.total.planned.count = एकूण नियोजित संख्या:     { $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.total.segments.scanned = एकूण स्कॅन केलेले भाग:         { $spacing_4 }{ $count }

journal.cli.sol.speakers.bootstrap.bootstrapping.voiceprints.from.single.speaker = एकाच वक्त्याच्या भागांमधून व्हॉइसप्रिंट तयार करत आहे...

journal.cli.sol.speakers.bootstrap.stats.embeddings.saved = सेव्ह केलेली एम्बेडिंग: { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.duplicate = वगळलेली एम्बेडिंग (डुप्लिकेट): { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.owner = वगळलेली एम्बेडिंग (मालक): { $count }

journal.cli.sol.speakers.bootstrap.stats.entities.created = तयार केलेले घटक: { $count }

journal.cli.sol.speakers.bootstrap.stats.segments.scanned = स्कॅन केलेले भाग: { $count }

journal.cli.sol.speakers.bootstrap.stats.single.speaker.segments = एकाच वक्त्याचे भाग: { $count }

journal.cli.sol.speakers.bootstrap.stats.top.speakers.by.embedding.count = एम्बेडिंग संख्येनुसार प्रमुख वक्ते:

journal.cli.sol.speakers.bootstrap.stats.unique.speakers = वेगवेगळे वक्ते: { $count }

journal.cli.sol.speakers.build.from.tags.guidance = मार्गदर्शन: { $guidance }

journal.cli.sol.speakers.build.from.tags.manual.tags = मॅन्युअल टॅग: { $tags }

journal.cli.sol.speakers.build.from.tags.next.step = पुढची पायरी: { $step }

journal.cli.sol.speakers.build.from.tags.observed = आढळलेले: { $observed }

journal.cli.sol.speakers.build.from.tags.owner.centroid.already.confirmed = मालकांच्या सेंट्रॉइडची पुष्टी आधीच झाली आहे.

journal.cli.sol.speakers.build.from.tags.owner.centroid.confirmed.from.manual = मॅन्युअल टॅगवरून मालकांच्या सेंट्रॉइडची पुष्टी झाली (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.build.from.tags.owner.manual.tags.are.not = मालकांचे मॅन्युअल टॅग तयार नाहीत.

journal.cli.sol.speakers.build.from.tags.reason = कारण: { $reason }

journal.cli.sol.speakers.build.from.tags.threshold = मर्यादा: { $threshold }

journal.cli.sol.speakers.confirm.owner.review.error.owner.voice.candidates.must = त्रुटी: मालकांच्या आवाजाच्या संभाव्य नमुन्यांची पुष्टी ब्राउझरमध्ये केली पाहिजे.{ $line_break }{ $review_entry } येथे तपासा आणि पुष्टी करा

journal.cli.sol.speakers.correct.line.corrected = { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id } दुरुस्त केले: { $new_speaker }

journal.cli.sol.speakers.day.segments.showing.of.segments.limit = { $quantity ->
    [one] { $total } भागापैकी { $shown } दाखवत आहे (मर्यादा { $limit })
   *[other] { $total } भागांपैकी { $shown } दाखवत आहे (मर्यादा { $limit })
}

journal.cli.sol.speakers.discover.cluster.samples.across.segments = { $quantity ->
    [one] { $segments_quantity ->
        [one] { $spacing_2 }गट { $cluster }: { $segments } भागात { $samples } नमुना
       *[other] { $spacing_2 }गट { $cluster }: { $segments } भागांमध्ये { $samples } नमुना
    }
   *[other] { $segments_quantity ->
        [one] { $spacing_2 }गट { $cluster }: { $segments } भागात { $samples } नमुने
       *[other] { $spacing_2 }गट { $cluster }: { $segments } भागांमध्ये { $samples } नमुने
    }
}

journal.cli.sol.speakers.discover.found.unknown.speaker.cluster.s = { $quantity ->
    [one] { $clusters } अज्ञात वक्त्याचा गट आढळला:{ $line_break }
   *[other] { $clusters } अज्ञात वक्त्यांचे गट आढळले:{ $line_break }
}

journal.cli.sol.speakers.discover.no.recurring.unknown.speakers.found = पुन्हा पुन्हा येणारे कोणतेही अज्ञात वक्ते आढळले नाहीत.

journal.cli.sol.speakers.discover.sid = { $spacing_4 }- { $day }/{ $stream }/{ $segment } sid={ $sentence_id }: { $text }

journal.cli.sol.speakers.discovery.error.try.again = पुन्हा प्रयत्न करा

journal.cli.sol.speakers.discovery.warnings.warning = चेतावणी: { $reason_code }: { $message }

journal.cli.sol.speakers.discovery.warnings.warning.count = चेतावणी: { $reason_code }: { $message } count={ $count }

journal.cli.sol.speakers.errors.errors = { $line_break }त्रुटी ({ $count }):

journal.cli.sol.speakers.follow.backfill.backfill.in.progress.status.completed = राहिलेले काम पूर्ण करणे सुरू आहे: status={ $status_kind }, completed={ $completed }/{ $total }, pending={ $pending }

journal.cli.sol.speakers.follow.backfill.backfill.not.completed.status.to = { $line_break }राहिलेले काम पूर्ण झाले नाही (स्थिती: { $status_kind }).{ $line_break }स्थिती तपासण्यासाठी:{ $line_break }{ $spacing_2 }{ $command_1 } { $operation_id }{ $line_break }पुन्हा सुरू करण्यासाठी:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.follow.repair.start.repair.in.progress.segments.repaired = दुरुस्ती सुरू आहे, आत्तापर्यंत दुरुस्त केलेले भाग: { $count }

journal.cli.sol.speakers.follow.repair.start.repair.running = दुरुस्ती सुरू आहे: { $operation_id }

journal.cli.sol.speakers.identify.error.inspect.operations.with.solstone.call = या कमांडने क्रिया तपासून पहा: { $command }

journal.cli.sol.speakers.identify.error.inspect.this.operation.with.solstone = या कमांडने ही क्रिया तपासून पहा: { $command } { $operation_id }

journal.cli.sol.speakers.identify.error.retry.with.the.same.request = त्याच { $option_request_id } { $request_id } सह पुन्हा प्रयत्न करा.

journal.cli.sol.speakers.identify.name.required.usage = वापर: { $command } { $syntax }{ $line_break }मदतीसाठी '{ $help_command }' वापरून पहा.{ $line_break }{ $box_left } त्रुटी  { $box_top }{ $line_break }{ $box_edge } अवैध मूल्य: नाव किंवा { $entity_option } आवश्यक आहे        { $box_padding }{ $box_edge }{ $line_break }{ $box_bottom }{ $line_break }

journal.cli.sol.speakers.parse.stream.layout.option.error.invalid.value.for.stream = त्रुटी: { $option_stream_layout } साठी अवैध मूल्य

journal.cli.sol.speakers.presence.candidate.meeting.unvoiced.screen.meeting.days.voice.no = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.meeting.voiced.screen.meeting.days.voice.yes = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.candidate.mention.unvoiced.setting.speakers.voice.no = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.mention.voiced.setting.speakers.voice.yes = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.cluster.statements.segments.conversations = { $quantity ->
    [one] { $segments_quantity ->
        [one] { $conversations_quantity ->
            [one] गट { $cluster }: { $statements } विधान, { $segments } भाग, { $conversations } संभाषण
           *[other] गट { $cluster }: { $statements } विधान, { $segments } भाग, { $conversations } संभाषणे
        }
       *[other] { $conversations_quantity ->
            [one] गट { $cluster }: { $statements } विधान, { $segments } भाग, { $conversations } संभाषण
           *[other] गट { $cluster }: { $statements } विधान, { $segments } भाग, { $conversations } संभाषणे
        }
    }
   *[other] { $segments_quantity ->
        [one] { $conversations_quantity ->
            [one] गट { $cluster }: { $statements } विधाने, { $segments } भाग, { $conversations } संभाषण
           *[other] गट { $cluster }: { $statements } विधाने, { $segments } भाग, { $conversations } संभाषणे
        }
       *[other] { $conversations_quantity ->
            [one] गट { $cluster }: { $statements } विधाने, { $segments } भाग, { $conversations } संभाषण
           *[other] गट { $cluster }: { $statements } विधाने, { $segments } भाग, { $conversations } संभाषणे
        }
    }
}

journal.cli.sol.speakers.presence.cluster.was.not.found.run = { $cluster_id } हा गट सापडला नाही.{ $line_break }वैध गट ID मिळवण्यासाठी '{ $command }' चालवा.{ $line_break }

journal.cli.sol.speakers.presence.co.presence = { $line_break }एकत्र असणे:

journal.cli.sol.speakers.presence.evidence.complete = पुरावा: पूर्ण

journal.cli.sol.speakers.presence.evidence.gap.s = { $quantity ->
    [one] पुरावा: { $gaps } खंड
   *[other] पुरावा: { $gaps } खंड
}

journal.cli.sol.speakers.presence.mentions = { $line_break }उल्लेख:

journal.cli.sol.speakers.presence.no.candidate.entities.found = कोणतेही संभाव्य घटक आढळले नाहीत.

journal.cli.sol.speakers.propagate.applied.applied.statements.in.segments = { $quantity ->
    [one] { $segment_count_quantity ->
        [one] लागू केले: { $segment_count } भागात { $statement_count } विधान
       *[other] लागू केले: { $segment_count } भागांमध्ये { $statement_count } विधान
    }
   *[other] { $segment_count_quantity ->
        [one] लागू केली: { $segment_count } भागात { $statement_count } विधाने
       *[other] लागू केली: { $segment_count } भागांमध्ये { $statement_count } विधाने
    }
}

journal.cli.sol.speakers.propagate.errors = { $line_break }त्रुटी:

journal.cli.sol.speakers.propagate.nothing.else.would.change = इतर काहीही बदलणार नाही.

journal.cli.sol.speakers.propagate.reverse.with.solstone.call.commit = याने उलट करा: { $command } { $operation } { $old_speaker } { $new_speaker } { $option_commit }

journal.cli.sol.speakers.propagate.would.change.would.change.statements.in.segments = { $quantity ->
    [one] { $segment_count_quantity ->
        [one] बदलले जाईल: { $segment_count } भागात { $statement_count } विधान
       *[other] बदलले जाईल: { $segment_count } भागांमध्ये { $statement_count } विधान
    }
   *[other] { $segment_count_quantity ->
        [one] बदलली जातील: { $segment_count } भागात { $statement_count } विधाने
       *[other] बदलली जातील: { $segment_count } भागांमध्ये { $statement_count } विधाने
    }
}

journal.cli.sol.speakers.rebuild.owner.guidance = मार्गदर्शन: { $step }

journal.cli.sol.speakers.rebuild.owner.next.step = पुढची पायरी: { $next_step }

journal.cli.sol.speakers.rebuild.owner.override.applied.true = ओव्हरराइड लागू केले: true

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuild.did.not = मालकांचे सेंट्रॉइड पुन्हा तयार करताना सेव्ह झाले नाही.

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuilt.principal.cluster = मालकांचे सेंट्रॉइड पुन्हा तयार केले (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.rebuild.owner.owner.centroid.unchanged.evidence.already = मालकांचे सेंट्रॉइड बदललेले नाही; पुरावा आधीच जुळतो.

journal.cli.sol.speakers.reject.owner.error.version.is.required = त्रुटी: { $option_version } आवश्यक आहे.

journal.cli.sol.speakers.repair.check.status.advice.to.check.status.solstone.call = { $line_break }स्थिती तपासण्यासाठी:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.dry.run.complete = पूर्ण:    { $spacing_2 }{ $complete }

journal.cli.sol.speakers.repair.dry.run.entities.with.voiceprints.to.remove = { $line_break }व्हॉइसप्रिंट काढून टाकायचे घटक: { $entities }

journal.cli.sol.speakers.repair.dry.run.gaps.detected = { $line_break }आढळलेले खंड ({ $gaps }):

journal.cli.sol.speakers.repair.dry.run.mode.dry.run = मोड:{ $spacing_6 }सराव चाचणी

journal.cli.sol.speakers.repair.dry.run.rows = { $quantity ->
    [one] { $spacing_2 }- { $id } ({ $rows } ओळ)
   *[other] { $spacing_2 }- { $id } ({ $rows } ओळी)
}

journal.cli.sol.speakers.repair.dry.run.segments.to.repair = { $line_break }दुरुस्त करायचे भाग: { $segments }

journal.cli.sol.speakers.repair.in.progress.status.advice = { $line_break }दुरुस्ती अजून जर्नलमध्ये सुरू असू शकते. दुसरी सुरू करू नका.{ $line_break }स्थिती तपासण्यासाठी:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.refused.run.again = ते दुरुस्त झाल्यावर दुरुस्ती पुन्हा चालवा.

journal.cli.sol.speakers.repair.starting.speaker.contamination.repair = वक्त्यांच्या भेसळीची दुरुस्ती सुरू करत आहे...

journal.cli.sol.speakers.repair.status.clean = स्वच्छ:{ $spacing_5 }{ $clean }

journal.cli.sol.speakers.repair.status.last.failure = शेवटचे अपयश: { $stage } ({ $code })

journal.cli.sol.speakers.repair.status.left.older.transcript = { $quantity ->
    [one] जसा होता तसा ठेवला: { $count } भाग ज्यातील कोण बोलले याबद्दलची तुमची उत्तरे आधीच्या ट्रान्सक्रिप्टशी संबंधित आहेत
   *[other] जसे होते तसे ठेवले: { $count } भाग ज्यांतील कोण बोलले याबद्दलची तुमची उत्तरे आधीच्या ट्रान्सक्रिप्टशी संबंधित आहेत
}

journal.cli.sol.speakers.repair.status.left.recording.unusable = { $quantity ->
    [one] जसा होता तसा ठेवला: { $count } भाग ज्यातील एक फाइल किंवा एखादे नाव कोणाचे आहे याबद्दलची आधीची निवड वापरता येत नाही
   *[other] जसे होते तसे ठेवले: { $count } भाग ज्यांतील एक फाइल किंवा एखादे नाव कोणाचे आहे याबद्दलची आधीची निवड वापरता येत नाही
}

journal.cli.sol.speakers.repair.status.left.rerun = दुरुस्ती पुन्हा चालवल्याने हे बदलणार नाहीत. तुमच्या जर्नलचे लॉग प्रत्येक गोष्टीचे नाव आणि कारण सांगतात.

journal.cli.sol.speakers.repair.status.left.samples.unusable = { $quantity ->
    [one] जशी होती तशी ठेवली: { $count } व्हॉइसप्रिंट फाइल जी दुरुस्ती बदलू शकत नाही
   *[other] जशा होत्या तशा ठेवल्या: { $count } व्हॉइसप्रिंट फाइल ज्या दुरुस्ती बदलू शकत नाही
}

journal.cli.sol.speakers.repair.status.segments.repaired = दुरुस्त केलेले भाग: { $count }

journal.cli.sol.speakers.repair.status.status = स्थिती:{ $spacing_4 }{ $status }

journal.cli.sol.speakers.repair.stopped.advice.to.resume.solstone.call.speakers = { $line_break }पुन्हा सुरू करण्यासाठी:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.report.only = फक्त अहवाल: सेव्ह करण्यासाठी { $option_commit } द्या.{ $line_break }

journal.cli.sol.speakers.resolve.names.ambiguous = { $line_break }संदिग्ध ({ $count }):

journal.cli.sol.speakers.resolve.names.auto.merged = { $line_break }आपोआप एकत्र केलेले ({ $count }):

journal.cli.sol.speakers.resolve.names.entities.with.voiceprints = व्हॉइसप्रिंट असलेले घटक: { $count }

journal.cli.sol.speakers.resolve.names.high.similarity.pairs = अधिक साम्य असलेल्या जोड्या: { $count }

journal.cli.sol.speakers.resolve.names.kept.separate = { $line_break }तुम्ही वेगवेगळे ठेवायचे ठरवल्यामुळे वगळलेले ({ $count }):

journal.cli.sol.speakers.resolve.names.merging.name.variants.can.t = नावांची वेगवेगळी रूपे एकत्र करणे पूर्ववत करता येत नाही. { $option_commit } शिवाय अहवाल तपासा, मग मालकांनी मंजुरी दिल्यावर ते { $option_commit } { $option_yes } सह पुन्हा चालवा.

journal.cli.sol.speakers.resolve.names.pairs.compared = तुलना केलेल्या जोड्या: { $count }

journal.cli.sol.speakers.resolve.names.resolving.speaker.name.variants = वक्त्याच्या नावांची वेगवेगळी रूपे सोडवत आहे...

journal.cli.sol.speakers.seed.from.imports.seeding.voiceprints.from.import.segments = इंपोर्ट भागांमधून व्हॉइसप्रिंट तयार करत आहे...

journal.cli.sol.speakers.seed.from.imports.segments.with.speakers = वक्ते असलेले भाग: { $count }

journal.cli.sol.speakers.seed.from.imports.speakers.by.embedding.count = एम्बेडिंग संख्येनुसार वक्ते:

journal.cli.sol.speakers.seed.from.imports.unmatched.speakers = { $line_break }न जुळलेले वक्ते ({ $count }):

journal.cli.sol.speakers.sentences.sentences.for = { $day }/{ $stream }/{ $segment }/{ $source } साठी वाक्ये:

journal.cli.sol.speakers.tag.owner.owner.sentence.already.tagged = मालकांचे वाक्य आधीच टॅग केले आहे: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.tagged.owner.sentence = मालकांचे वाक्य टॅग केले: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.voice.saved.updating = तुमचा आवाज सेव्ह झाला आहे. तुमचे जर्नल आता सर्व महिन्यांमधील जुन्या संभाषणांना पुन्हा लेबल देत आहे.

journal.cli.sol.speakers.tag.owner.voice.saved.waiting = तुमचा आवाज सेव्ह झाला आहे. जुनी संभाषणे एका दिवसात अपडेट होतील.

journal.cli.sol.speakers.tag.owner.voice.unsaved = तुमचा आवाज अजून सेव्ह झालेला नाही. का ते पाहण्यासाठी { $command } चालवा.

journal.cli.sol.speakers.wipe.couldn.t.erase.now.it = आता मिटवता आले नाही; ते ट्रॅशमध्ये प्रतीक्षेत आहे

journal.cli.sol.speakers.wipe.erase.needs.commit = { $option_erase } साठी { $option_commit } आवश्यक आहे

journal.cli.sol.speakers.wipe.erased.erased = मिटवले

journal.cli.sol.speakers.wipe.files.b = { $quantity ->
    [one] { $label }: { $files } फाइल ({ $bytes } B)
   *[other] { $label }: { $files } फाइल ({ $bytes } B)
}

journal.cli.sol.speakers.wipe.in.the.trash = ट्रॅशमध्ये

journal.cli.sol.speakers.wipe.in.the.trash.erases = ट्रॅशमध्ये; { $day } रोजी मिटवले जाईल

journal.cli.sol.speakers.wipe.total.files.b = { $quantity ->
    [one] एकूण{ $spacing_14 }: { $files } फाइल ({ $bytes } B)
   *[other] एकूण{ $spacing_14 }: { $files } फाइल ({ $bytes } B)
}

journal.cli.sol.unsupported = या नेटिव्ह { $solstone_name } कमांडला सपोर्ट नाही.

journal.cli.sol.update.argument.automatic.conflict = { $automatic_flag } आणि { $unattended_flag } फक्त { $json_flag } सोबत एकत्र वापरता येतात

journal.cli.sol.update.argument.automatic.missing = { $automatic_flag } साठी { $automatic_values } आवश्यक आहे

journal.cli.sol.update.argument.automatic.value = { $automatic_flag } हे { $automatic_values } घेते, '{ $value }' नाही

journal.cli.sol.update.argument.lane.missing = { $lane_flag } साठी मूल्य आवश्यक आहे

journal.cli.sol.update.argument.lane.utf8 = { $lane_flag } हे वैध { $encoding } असले पाहिजे

journal.cli.sol.update.argument.lane.value = अवैध रिलीज पर्याय '{ $lane }'; { $lane_values } निवडा

journal.cli.sol.update.argument.mode.conflict.v2 = { $check_flag }, { $hold_flag } किंवा { $unhold_flag } यापैकी फक्त एक निवडा

journal.cli.sol.update.argument.unknown = ओळखता न आलेला फ्लॅग: { $flag }

journal.cli.sol.update.argument.utf8 = आर्ग्युमेंट वैध { $encoding } असले पाहिजेत

journal.cli.sol.update.argument.version.conflict = { $version_flag } हे { $check_flag }, { $hold_flag } किंवा { $unhold_flag } सोबत एकत्र वापरता येत नाही

journal.cli.sol.update.argument.version.format = अवैध आवृत्ती स्वरूप '{ $version }'; { $version_format } किंवा { $revision_format } असले पाहिजे

journal.cli.sol.update.argument.version.missing = { $version_flag } साठी मूल्य आवश्यक आहे

journal.cli.sol.update.argument.version.numeric = अवैध आवृत्ती स्वरूप '{ $version }'; भाग अंकात्मक असले पाहिजेत

journal.cli.sol.update.argument.version.revision = '{ $version }' मधील प्लॅटफॉर्म रिव्हिजन अवैध आहे; ते अंकांमध्ये असले पाहिजे

journal.cli.sol.update.argument.version.utf8 = { $version_flag } हे वैध { $encoding } असले पाहिजे

journal.cli.sol.update.argument.yes.conflict = { $yes_flag } हे { $check_flag }, { $hold_flag } किंवा { $unhold_flag } सोबत एकत्र वापरता येत नाही

journal.cli.sol.update.automatic.choice = तुमची निवड सेव्ह करता आली नाही.

journal.cli.sol.update.automatic.home = तुमची डेटा डिरेक्टरी सापडली नाही.

journal.cli.sol.update.automatic.ineligible = हे इंस्टॉलेशन स्वतःला अपडेट करू शकत नाही. आपोआप अपडेट फक्त { $install_url } वरून केलेल्या इंस्टॉलेशनवर काम करतात.

journal.cli.sol.update.automatic.ineligible.generic = हे इंस्टॉलेशन स्वतःला अपडेट करू शकत नाही.

journal.cli.sol.update.automatic.linux = { $automatic_command } फक्त Linux वर काम करते.

journal.cli.sol.update.automatic.mixed = { $brand } चा फक्त काही भाग सिस्टम पॅकेज म्हणून इंस्टॉल केलेला असताना आपोआप अपडेट उपलब्ध नाहीत. अपडेट करण्यासाठी { $update_command } चालवा.

journal.cli.sol.update.automatic.off = आपोआप अपडेट बंद आहेत. अपडेट करण्यासाठी { $update_command } चालवा.

journal.cli.sol.update.automatic.on = आपोआप अपडेट चालू आहेत. तुमचे जर्नल स्वतःहून कधीही रीस्टार्ट होत नाही; पुढच्या वेळी ते रीस्टार्ट होईल तेव्हा नवीन आवृत्ती सुरू होईल.

journal.cli.sol.update.automatic.package.add = पॅकेजमधून इंस्टॉल केले आहे. तुमच्या सिस्टमच्या अपडेटरमधून अपडेट मिळवण्यासाठी { $brand } रिपॉझिटरी जोडा: { $package_url }

journal.cli.sol.update.automatic.prefix = इंस्टॉल डिरेक्टरीचे नाव सर्व्हिस फाइलमध्ये ठेवता येत नाही.

journal.cli.sol.update.automatic.run = { $result ->
    [up-to-date] आपोआप अपडेट: अद्ययावत आहे
    [installed] आपोआप अपडेट: नवीन आवृत्ती इंस्टॉल केली
    [off] आपोआप अपडेट: आपोआप अपडेट बंद आहेत
    [paused] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले
    [held] आपोआप अपडेट: अपडेट रोखून ठेवले आहेत
    [hold-unknown] आपोआप अपडेट: अपडेट रोखून ठेवल्याची स्थिती वाचता येत नाही
    [offline] आपोआप अपडेट: अपडेट सेवेशी संपर्क झाला नाही
    [metered] आपोआप अपडेट: मीटर न केलेल्या कनेक्शनच्या प्रतीक्षेत
    [waiting-for-signed-installer] आपोआप अपडेट: पुढच्या रिलीजच्या प्रतीक्षेत
    [busy] आपोआप अपडेट: दुसरे अपडेट सुरू होते
    [not-eligible] आपोआप अपडेट: हे इंस्टॉलेशन स्वतःला अपडेट करू शकत नाही
   *[failed] आपोआप अपडेट: अपडेट झाले नाही ({ $code })
}

journal.cli.sol.update.automatic.session = रोजची अपडेट तपासणी सेट अप करता आली नाही. कदाचित तुमच्या खात्याचे systemd सेशन सुरू नाही.

journal.cli.sol.update.automatic.status = { $choice ->
    [on] आपोआप अपडेट: चालू
    [off] आपोआप अपडेट: बंद
    [unasked] आपोआप अपडेट: चालू केलेले नाही
   *[paused] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले
}

journal.cli.sol.update.automatic.status.checked = { $choice ->
    [on] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date }
    [off] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date }
    [unasked] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date }
   *[paused] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date }
}

journal.cli.sol.update.automatic.status.off.result = { $result ->
    [up-to-date] आपोआप अपडेट: बंद · अद्ययावत आहे
    [installed] आपोआप अपडेट: बंद · नवीन आवृत्ती इंस्टॉल केली
    [off] आपोआप अपडेट: बंद · आपोआप अपडेट बंद आहेत
    [paused] आपोआप अपडेट: बंद · दोन अयशस्वी प्रयत्नांनंतर थांबले
    [held] आपोआप अपडेट: बंद · अपडेट रोखून ठेवले आहेत
    [hold-unknown] आपोआप अपडेट: बंद · अपडेट रोखून ठेवल्याची स्थिती वाचता येत नाही
    [offline] आपोआप अपडेट: बंद · अपडेट सेवेशी संपर्क झाला नाही
    [metered] आपोआप अपडेट: बंद · मीटर न केलेल्या कनेक्शनच्या प्रतीक्षेत
    [waiting-for-signed-installer] आपोआप अपडेट: बंद · पुढच्या रिलीजच्या प्रतीक्षेत
    [busy] आपोआप अपडेट: बंद · दुसरे अपडेट सुरू होते
    [not-eligible] आपोआप अपडेट: बंद · हे इंस्टॉलेशन स्वतःला अपडेट करू शकत नाही
   *[failed] आपोआप अपडेट: बंद · अपडेट झाले नाही ({ $code })
}

journal.cli.sol.update.automatic.status.off.result.checked = { $result ->
    [up-to-date] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · अद्ययावत आहे
    [installed] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · नवीन आवृत्ती इंस्टॉल केली
    [off] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · आपोआप अपडेट बंद आहेत
    [paused] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · दोन अयशस्वी प्रयत्नांनंतर थांबले
    [held] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · अपडेट रोखून ठेवले आहेत
    [hold-unknown] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · अपडेट रोखून ठेवल्याची स्थिती वाचता येत नाही
    [offline] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · अपडेट सेवेशी संपर्क झाला नाही
    [metered] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · मीटर न केलेल्या कनेक्शनच्या प्रतीक्षेत
    [waiting-for-signed-installer] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · पुढच्या रिलीजच्या प्रतीक्षेत
    [busy] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · दुसरे अपडेट सुरू होते
    [not-eligible] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · हे इंस्टॉलेशन स्वतःला अपडेट करू शकत नाही
   *[failed] आपोआप अपडेट: बंद · शेवटचे तपासले: { $date } · अपडेट झाले नाही ({ $code })
}

journal.cli.sol.update.automatic.status.on.result = { $result ->
    [up-to-date] आपोआप अपडेट: चालू · अद्ययावत आहे
    [installed] आपोआप अपडेट: चालू · नवीन आवृत्ती इंस्टॉल केली
    [off] आपोआप अपडेट: चालू · आपोआप अपडेट बंद आहेत
    [paused] आपोआप अपडेट: चालू · दोन अयशस्वी प्रयत्नांनंतर थांबले
    [held] आपोआप अपडेट: चालू · अपडेट रोखून ठेवले आहेत
    [hold-unknown] आपोआप अपडेट: चालू · अपडेट रोखून ठेवल्याची स्थिती वाचता येत नाही
    [offline] आपोआप अपडेट: चालू · अपडेट सेवेशी संपर्क झाला नाही
    [metered] आपोआप अपडेट: चालू · मीटर न केलेल्या कनेक्शनच्या प्रतीक्षेत
    [waiting-for-signed-installer] आपोआप अपडेट: चालू · पुढच्या रिलीजच्या प्रतीक्षेत
    [busy] आपोआप अपडेट: चालू · दुसरे अपडेट सुरू होते
    [not-eligible] आपोआप अपडेट: चालू · हे इंस्टॉलेशन स्वतःला अपडेट करू शकत नाही
   *[failed] आपोआप अपडेट: चालू · अपडेट झाले नाही ({ $code })
}

journal.cli.sol.update.automatic.status.on.result.checked = { $result ->
    [up-to-date] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · अद्ययावत आहे
    [installed] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · नवीन आवृत्ती इंस्टॉल केली
    [off] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · आपोआप अपडेट बंद आहेत
    [paused] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · दोन अयशस्वी प्रयत्नांनंतर थांबले
    [held] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · अपडेट रोखून ठेवले आहेत
    [hold-unknown] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · अपडेट रोखून ठेवल्याची स्थिती वाचता येत नाही
    [offline] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · अपडेट सेवेशी संपर्क झाला नाही
    [metered] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · मीटर न केलेल्या कनेक्शनच्या प्रतीक्षेत
    [waiting-for-signed-installer] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · पुढच्या रिलीजच्या प्रतीक्षेत
    [busy] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · दुसरे अपडेट सुरू होते
    [not-eligible] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · हे इंस्टॉलेशन स्वतःला अपडेट करू शकत नाही
   *[failed] आपोआप अपडेट: चालू · शेवटचे तपासले: { $date } · अपडेट झाले नाही ({ $code })
}

journal.cli.sol.update.automatic.status.paused.result = { $result ->
    [up-to-date] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · अद्ययावत आहे
    [installed] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · नवीन आवृत्ती इंस्टॉल केली
    [off] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · आपोआप अपडेट बंद आहेत
    [paused] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · दोन अयशस्वी प्रयत्नांनंतर थांबले
    [held] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · अपडेट रोखून ठेवले आहेत
    [hold-unknown] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · अपडेट रोखून ठेवल्याची स्थिती वाचता येत नाही
    [offline] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · अपडेट सेवेशी संपर्क झाला नाही
    [metered] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · मीटर न केलेल्या कनेक्शनच्या प्रतीक्षेत
    [waiting-for-signed-installer] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · पुढच्या रिलीजच्या प्रतीक्षेत
    [busy] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · दुसरे अपडेट सुरू होते
    [not-eligible] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · हे इंस्टॉलेशन स्वतःला अपडेट करू शकत नाही
   *[failed] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · अपडेट झाले नाही ({ $code })
}

journal.cli.sol.update.automatic.status.paused.result.checked = { $result ->
    [up-to-date] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · अद्ययावत आहे
    [installed] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · नवीन आवृत्ती इंस्टॉल केली
    [off] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · आपोआप अपडेट बंद आहेत
    [paused] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · दोन अयशस्वी प्रयत्नांनंतर थांबले
    [held] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · अपडेट रोखून ठेवले आहेत
    [hold-unknown] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · अपडेट रोखून ठेवल्याची स्थिती वाचता येत नाही
    [offline] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · अपडेट सेवेशी संपर्क झाला नाही
    [metered] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · मीटर न केलेल्या कनेक्शनच्या प्रतीक्षेत
    [waiting-for-signed-installer] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · पुढच्या रिलीजच्या प्रतीक्षेत
    [busy] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · दुसरे अपडेट सुरू होते
    [not-eligible] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · हे इंस्टॉलेशन स्वतःला अपडेट करू शकत नाही
   *[failed] आपोआप अपडेट: दोन अयशस्वी प्रयत्नांनंतर थांबले · शेवटचे तपासले: { $date } · अपडेट झाले नाही ({ $code })
}

journal.cli.sol.update.automatic.status.unasked.result = { $result ->
    [up-to-date] आपोआप अपडेट: चालू केलेले नाही · अद्ययावत आहे
    [installed] आपोआप अपडेट: चालू केलेले नाही · नवीन आवृत्ती इंस्टॉल केली
    [off] आपोआप अपडेट: चालू केलेले नाही · आपोआप अपडेट बंद आहेत
    [paused] आपोआप अपडेट: चालू केलेले नाही · दोन अयशस्वी प्रयत्नांनंतर थांबले
    [held] आपोआप अपडेट: चालू केलेले नाही · अपडेट रोखून ठेवले आहेत
    [hold-unknown] आपोआप अपडेट: चालू केलेले नाही · अपडेट रोखून ठेवल्याची स्थिती वाचता येत नाही
    [offline] आपोआप अपडेट: चालू केलेले नाही · अपडेट सेवेशी संपर्क झाला नाही
    [metered] आपोआप अपडेट: चालू केलेले नाही · मीटर न केलेल्या कनेक्शनच्या प्रतीक्षेत
    [waiting-for-signed-installer] आपोआप अपडेट: चालू केलेले नाही · पुढच्या रिलीजच्या प्रतीक्षेत
    [busy] आपोआप अपडेट: चालू केलेले नाही · दुसरे अपडेट सुरू होते
    [not-eligible] आपोआप अपडेट: चालू केलेले नाही · हे इंस्टॉलेशन स्वतःला अपडेट करू शकत नाही
   *[failed] आपोआप अपडेट: चालू केलेले नाही · अपडेट झाले नाही ({ $code })
}

journal.cli.sol.update.automatic.status.unasked.result.checked = { $result ->
    [up-to-date] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · अद्ययावत आहे
    [installed] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · नवीन आवृत्ती इंस्टॉल केली
    [off] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · आपोआप अपडेट बंद आहेत
    [paused] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · दोन अयशस्वी प्रयत्नांनंतर थांबले
    [held] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · अपडेट रोखून ठेवले आहेत
    [hold-unknown] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · अपडेट रोखून ठेवल्याची स्थिती वाचता येत नाही
    [offline] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · अपडेट सेवेशी संपर्क झाला नाही
    [metered] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · मीटर न केलेल्या कनेक्शनच्या प्रतीक्षेत
    [waiting-for-signed-installer] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · पुढच्या रिलीजच्या प्रतीक्षेत
    [busy] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · दुसरे अपडेट सुरू होते
    [not-eligible] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · हे इंस्टॉलेशन स्वतःला अपडेट करू शकत नाही
   *[failed] आपोआप अपडेट: चालू केलेले नाही · शेवटचे तपासले: { $date } · अपडेट झाले नाही ({ $code })
}

journal.cli.sol.update.catalogue.download = रिलीज कॅटलॉग आणता आला नाही.

journal.cli.sol.update.catalogue.key = या बिल्डमधील रिलीज की वाचता येत नाही.

journal.cli.sol.update.catalogue.lane = अज्ञात रिलीज पर्याय: { $lane }

journal.cli.sol.update.catalogue.latest = नवीनतम रिलीज मार्कर चुकीच्या स्वरूपात आहे.

journal.cli.sol.update.catalogue.pin = रिलीज कॅटलॉगमध्ये वेगळी रिलीज की दिली आहे.

journal.cli.sol.update.catalogue.release = रिलीज कॅटलॉग मागितलेल्या रिलीजशी जुळत नाही.

journal.cli.sol.update.catalogue.schema.bad.catalogue.revision = रिलीज कॅटलॉग अवैध आहे: चुकीचे कॅटलॉग रिव्हिजन.

journal.cli.sol.update.catalogue.schema.bad.desktop.version = रिलीज कॅटलॉग अवैध आहे: चुकीची डेस्कटॉप आवृत्ती.

journal.cli.sol.update.catalogue.schema.bad.installer = रिलीज कॅटलॉग अवैध आहे: चुकीचा इंस्टॉलर.

journal.cli.sol.update.catalogue.schema.bad.version = रिलीज कॅटलॉग अवैध आहे: चुकीची आवृत्ती.

journal.cli.sol.update.catalogue.schema.installer.in.an.unsupported.schema = रिलीज कॅटलॉग अवैध आहे: सपोर्ट नसलेल्या स्कीमामध्ये इंस्टॉलर.

journal.cli.sol.update.catalogue.schema.key.id = रिलीज कॅटलॉग अवैध आहे: चुकीचा की ID.

journal.cli.sol.update.catalogue.schema.no.journal.version = रिलीज कॅटलॉग अवैध आहे: जर्नलची आवृत्ती नाही.

journal.cli.sol.update.catalogue.schema.no.version = रिलीज कॅटलॉग अवैध आहे: आवृत्ती नाही.

journal.cli.sol.update.catalogue.schema.not.json = रिलीज कॅटलॉग अवैध आहे: JSON नाही.

journal.cli.sol.update.catalogue.schema.unsupported.protocol = रिलीज कॅटलॉग अवैध आहे: या प्रोटोकॉलला सपोर्ट नाही.

journal.cli.sol.update.catalogue.schema.unsupported.schema = रिलीज कॅटलॉग अवैध आहे: या स्कीमाला सपोर्ट नाही.

journal.cli.sol.update.catalogue.signature = रिलीज कॅटलॉग स्वाक्षरी तपासणीत अयशस्वी झाला.

journal.cli.sol.update.catalogue.version = मागितलेली प्लॅटफॉर्म आवृत्ती अवैध आहे.

journal.cli.sol.update.help.v2 = वापर: { $syntax }{ $line_break }{ $line_break }तुमचे इंस्टॉल केलेले { $brand } जर्नल आणि ॲप्स अपडेट करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $check_option }{ $gap_6 }कोणताही बदल न करता अपडेट उपलब्ध आहे का ते तपासा{ $line_break }{ $indent_2 }{ $json_option }{ $gap_7 }JSON मध्ये आउटपुट द्या{ $line_break }{ $indent_2 }{ $lane_option }{ $gap_7 }वापरायचा रिलीज पर्याय ({ $lane_values }){ $line_break }{ $indent_2 }{ $version_option }{ $gap_4 }इंस्टॉल करायची ठरावीक आवृत्ती{ $line_break }{ $indent_2 }{ $hold_option }{ $gap_7 }नंतरचे अपडेट इंस्टॉल होऊ नये म्हणून अपडेट रोखून ठेवा{ $line_break }{ $indent_2 }{ $unhold_option }{ $gap_5 }अपडेट रोखणे काढून टाका{ $line_break }{ $indent_2 }{ $yes_option }{ $gap_8 }अपडेटच्या प्रश्नांना आपोआप होकार द्या{ $line_break }{ $indent_2 }{ $automatic_option }{ $gap_2 }{ $automatic_values }: तुमचे जर्नल दिवसातून एकदा स्वतःहून अपडेट करायचे का{ $line_break }{ $indent_2 }{ $help_option }{ $gap_7 }हा मदत संदेश दाखवा

journal.cli.sol.update.receipt.claimed.twice = { $component } कॉम्पोनंट डिरेक्टरी ट्री आणि पॅकेज दोन्ही पोचपावत्यांमध्ये दाखवला आहे

journal.cli.sol.update.receipt.duplicate.roles = journal आणि CLI दोन्ही कॉम्पोनंटची नोंद आहे

journal.cli.sol.update.receipt.incomplete = इंस्टॉलेशनची पोचपावती अपूर्ण आहे किंवा तिला सपोर्ट नाही. ती रिकव्हर करण्यासाठी मूळ इंस्टॉलर वापरा.

journal.cli.sol.update.receipt.key.duplicate = डुप्लिकेट की { $key }

journal.cli.sol.update.receipt.key.outside = की विभागाच्या बाहेर आहे

journal.cli.sol.update.receipt.line.invalid = चुकीच्या स्वरूपातील ओळ: { $line }

journal.cli.sol.update.receipt.line.pair = key=value स्वरूपात नाही

journal.cli.sol.update.receipt.native.file = नेटिव्ह { $receipt_file } ही साधी फाइल नाही

journal.cli.sol.update.receipt.native.malformed = चुकीच्या स्वरूपातील नेटिव्ह { $receipt_file }: { $detail }

journal.cli.sol.update.receipt.native.route = नेटिव्ह पोचपावतीचा मार्ग tree असला पाहिजे

journal.cli.sol.update.receipt.native.schema = नेटिव्ह पोचपावतीचे { $schema_field } 1 असले पाहिजे

journal.cli.sol.update.receipt.native.version = इंस्टॉल केलेली आवृत्ती पोचपावतीतील { $journal_field } शी जुळत नाही

journal.cli.sol.update.receipt.package.file = पॅकेज { $config_file } ही साधी फाइल नाही

journal.cli.sol.update.receipt.package.malformed = चुकीच्या स्वरूपातील पॅकेज { $config_file }: { $detail }

journal.cli.sol.update.receipt.section.duplicate = डुप्लिकेट विभाग [{ $section }]

journal.cli.sol.update.receipt.section.key.duplicate = [{ $section }] विभागातील डुप्लिकेट की { $key }

journal.cli.sol.update.receipt.section.unclosed = बंद न केलेले विभागाचे हेडर

journal.cli.sol.update.receipt.section.unknown = { $config_file } मध्ये ओळखता न आलेला विभाग: { $section }

journal.cli.sol.update.receipt.unrecorded = हे जर्नल { $brand } इंस्टॉलरशिवाय पॅकेजमधून इंस्टॉल केले होते, त्यामुळे { $update_command } ते अजून अपडेट करू शकत नाही. { $install_command } एकदा चालवा. ते इंस्टॉल केलेल्या फाइल स्वाक्षरी केलेल्या रिलीजशी ताडून पाहते, आणि त्यानंतर { $update_command } ते अपडेट करते.

journal.cli.sol.update.receipt.user.file = युजर { $config_file } ही साधी फाइल नाही

journal.cli.sol.update.receipt.user.malformed = चुकीच्या स्वरूपातील युजर { $config_file }: { $detail }

journal.cli.sol.update.report.available = अपडेट उपलब्ध आहे.

journal.cli.sol.update.report.available.package.add = अपडेट उपलब्ध आहे. पॅकेजमधून इंस्टॉल केले आहे. तुमच्या सिस्टमच्या अपडेटरमधून अपडेट मिळवण्यासाठी { $brand } रिपॉझिटरी जोडा: { $package_url }

journal.cli.sol.update.report.available.package.configured = अपडेट उपलब्ध आहे. पॅकेजमधून इंस्टॉल केले आहे. तुमच्या सिस्टमच्या अपडेटरमधून अपडेट येतात.

journal.cli.sol.update.report.catalogue.invalid = निवडलेला रिलीज मेटाडेटा अवैध आहे.

journal.cli.sol.update.report.checkout = ही कॉपी सोर्स चेकआउट आहे. ती अपडेट करण्यासाठी रिलीज केलेले जर्नल इंस्टॉल करा.

journal.cli.sol.update.report.current = तुमचे जर्नल अद्ययावत आहे.

journal.cli.sol.update.report.current.package.add = तुमचे जर्नल अद्ययावत आहे. पॅकेजमधून इंस्टॉल केले आहे. तुमच्या सिस्टमच्या अपडेटरमधून अपडेट मिळवण्यासाठी { $brand } रिपॉझिटरी जोडा: { $package_url }

journal.cli.sol.update.report.current.package.configured = तुमचे जर्नल अद्ययावत आहे. पॅकेजमधून इंस्टॉल केले आहे. तुमच्या सिस्टमच्या अपडेटरमधून अपडेट येतात.

journal.cli.sol.update.report.held = अपडेट रोखून ठेवले आहेत. ते मोकळे करण्यासाठी { $unhold_command } चालवा.

journal.cli.sol.update.report.hold.changed = अपडेट रोखून ठेवल्याची स्थिती वाचता येत नाही. काहीही बदलले नाही.

journal.cli.sol.update.report.hold.off = अपडेट आता रोखून ठेवलेले नाहीत.

journal.cli.sol.update.report.hold.on = अपडेट रोखून ठेवले आहेत.

journal.cli.sol.update.report.hold.save = अपडेट रोखून ठेवण्याची स्थिती सेव्ह करता आली नाही. तुमच्या डेटा डिरेक्टरीच्या परवानग्या तपासा.

journal.cli.sol.update.report.hold.unreadable = अपडेट रोखून ठेवल्याची स्थिती वाचता येत नाही.

journal.cli.sol.update.report.install.directory = इंस्टॉलेशन डिरेक्टरी ओळखता आली नाही.

journal.cli.sol.update.report.installer.arguments = अवैध इंस्टॉलर आर्ग्युमेंट.

journal.cli.sol.update.report.installer.failed = इंस्टॉलेशन झाले नाही. रिकव्हर करण्यासाठी मूळ इंस्टॉलर वापरा.

journal.cli.sol.update.report.installer.fetch = इंस्टॉलर आणता आला नाही.

journal.cli.sol.update.report.installer.run = इंस्टॉलर चालवता आला नाही.

journal.cli.sol.update.report.installer.tookover = तुमचे जर्नल अपडेट केले. ते आता आहे तिथूनच { $brand } इंस्टॉलरने अपडेट होईल.

journal.cli.sol.update.report.installer.updated = तुमचे जर्नल अपडेट केले.

journal.cli.sol.update.report.linux = { $update_command } फक्त Linux वर उपलब्ध आहे.

journal.cli.sol.update.report.mode = हा मोड अपडेट नाही.

journal.cli.sol.update.report.owner.unknown = { $brand } ची ही कॉपी कशी इंस्टॉल केली हे ओळखता आले नाही. ती अपडेट करण्यासाठी तिचा मूळ इंस्टॉलर वापरा.

journal.cli.sol.update.report.unknown = अपडेटची स्थिती अज्ञात आहे.

journal.cli.sol.update.summary.failure = { $code }: { $message }

journal.cli.sol.update.summary.hold.held = रोखलेले: होय

journal.cli.sol.update.summary.hold.unheld = रोखलेले: नाही

journal.cli.sol.update.summary.hold.unknown = रोखलेले: अज्ञात

journal.cli.sol.update.summary.journal = जर्नल: { $value }

journal.cli.sol.update.summary.lane = पर्याय: { $value }

journal.cli.sol.update.summary.platform = प्लॅटफॉर्म: { $value }

journal.cli.sol.update.summary.route = मार्ग: { $value }

journal.cli.sol.update.summary.target = उपलब्ध: { $available } (जर्नल { $journal })

journal.cli.sol.usage = वापर: { $syntax }

journal.cli.top.crashed.attempts = { $name } (प्रयत्न: { $attempts })

journal.cli.top.crashed.crashed = { $name } (क्रॅश झाली; प्रयत्न: { $attempts })

journal.cli.top.crashed.heading.attention = लक्ष देण्याची गरज असलेल्या सेवा:

journal.cli.top.crashed.heading.crashed = क्रॅश झालेल्या:

journal.cli.top.crashed.retrying = { $name } (पुन्हा प्रयत्न करत आहे; प्रयत्न: { $attempts })

journal.cli.top.error.apply = टर्मिनल सेटिंग लागू करणे अयशस्वी झाले: { $detail }

journal.cli.top.error.journal.config = जर्नल कॉन्फिगरेशन: { $detail }

journal.cli.top.error.screen = टर्मिनल स्क्रीन उघडणे अयशस्वी झाले: { $detail }

journal.cli.top.error.stdin.not.tty = stdin हे टर्मिनल नाही

journal.cli.top.error.stdout.not.tty = stdout हे टर्मिनल नाही

journal.cli.top.error.terminal = टर्मिनल अयशस्वी झाले: { $detail }

journal.cli.top.error.transport = ट्रान्सपोर्ट अयशस्वी झाले: { $detail }

journal.cli.top.error.width = टर्मिनल रुंदी मिळवणे अयशस्वी झाले: { $detail }

journal.cli.top.error.width.unavailable = टर्मिनल रुंदी उपलब्ध नाही

journal.cli.top.footer.empty = q: बंद करा

journal.cli.top.footer.multi = ↑/↓: वर-खाली जा  q: बंद करा

journal.cli.top.header.last.log = शेवटचा लॉग

journal.cli.top.header.mb = MB

journal.cli.top.header.percent = %

journal.cli.top.header.pid = PID

journal.cli.top.header.runtime = रनटाइम

journal.cli.top.header.service = सेवा

journal.cli.top.header.task = टास्क

journal.cli.top.header.uptime = सुरू काळ

journal.cli.top.malformed.events = चुकीच्या स्वरूपातील इव्हेंट: { $count } ({ $reason })

journal.cli.top.observe.describe = वर्णन

journal.cli.top.observe.idle = [वापरात नाही]

journal.cli.top.observe.idle.locked = [वापरात नाही] लॉक केलेले

journal.cli.top.observe.live.badge = [लाइव्ह]

journal.cli.top.observe.recent = अलीकडचे: { $segments }

journal.cli.top.observe.screencast = स्क्रीनकास्ट { $elapsed }

journal.cli.top.observe.tmux.badge = [TMUX]

journal.cli.top.observe.tmux.captures = { $quantity ->
    [one] { $count } फ्रेम
   *[other] { $count } फ्रेम
}

journal.cli.top.observe.transcribe = ट्रान्सक्राइब

journal.cli.top.observe.voice = आवाज { $hits }

journal.cli.top.queued = रांगेत: { $commands }

journal.cli.top.reconnecting = (पुन्हा कनेक्ट होत आहे)

journal.cli.top.section.observe = माहिती घेणे

journal.cli.top.section.think = विचारप्रक्रिया

journal.cli.top.section.thinking.health = विचारप्रक्रियेची स्थिती

journal.cli.top.task.status.failed = अयशस्वी

journal.cli.top.task.status.gone = संपली

journal.cli.top.task.status.ok = ठीक आहे

journal.cli.top.think.agents = { $total_quantity ->
    [one] { $completed }/{ $total } फेरी
   *[other] { $completed }/{ $total } फेऱ्या
}

journal.cli.top.think.last.failed = { $failed } अयशस्वी

journal.cli.top.think.last.prefix = शेवटचे: { $success } ठीक

journal.cli.top.think.segments = भाग { $completed }/{ $total }

journal.cli.top.thinking.checking = (तपासत आहे)

journal.cli.top.thinking.unavailable = (स्थिती उपलब्ध नाही)

journal.cli.top.title = solstone ॲक्टिव्हिटी व्यवस्थापक

journal.cli.top.unknown = अज्ञात

journal.cli.top.waiting.services = (सेवांच्या प्रतीक्षेत)

journal.cli.top.waiting.status = (स्थितीच्या प्रतीक्षेत)

journal.cli.top.waiting.think = (विचारप्रक्रियेच्या प्रतीक्षेत)

journal.cli.backup.destination.concurrent = तपासणीदरम्यान बॅकअप चालू झाला, त्यामुळे हे बॅकअप ठिकाण सेव्ह केले नाही. { $error }

journal.cli.backup.destination.saved.unchecked = तुमचे बॅकअप ठिकाण सेव्ह झाले, पण तुमचे जर्नल ते तपासू शकले नाही. { $error }

journal.cli.signin.store.locked = तुमचे जर्नल चालवणाऱ्या कॉम्प्युटरवरील कीरिंग लॉक आहे. ते अनलॉक करा आणि पुन्हा प्रयत्न करा.

journal.cli.signin.store.unavailable = तुमचे जर्नल आत्ता ते ज्या कॉम्प्युटरवर चालत आहे त्यावरील की स्टोअर उघडू शकत नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.cli.sol.health.backlog.checking = कोणत्या भागांवर अजून काम बाकी आहे ते तपासत आहे…

journal.cli.sol.health.backlog.refresh = भागांची शेवटची तपासणी { $age } सुरू झाली. पुन्हा तपासत आहे…

journal.cli.sol.health.index.checking = शोध तपासत आहे…

journal.cli.sol.health.index.refresh = शोधाची शेवटची तपासणी { $age } सुरू झाली. पुन्हा तपासत आहे…

journal.cli.sol.speakers.voice.changed = हा आवाज बदलला आहे. `solstone call speakers presence { $cluster_id }` पुन्हा चालवा.

journal.cli.sol.speakers.voice.code = आवाज कोड

journal.cli.sol.speakers.voice.empty = या आवाजासाठी कोणतेही नमुने उपलब्ध नाहीत.

journal.cli.sol.speakers.voice.required = `solstone call speakers presence { $cluster_id }` चालवा. त्यानंतर `--lines-digest CODE` देऊन आवाजाला नाव देण्याचा किंवा डिसमिस करण्याचा पुन्हा प्रयत्न करा.

journal.cli.sol.settings.region.help = { $example } किंवा { $kosovo } सारख्या दोन अक्षरी ISO देश कोडसह { $flag } वापरा. जर्नलच्या कॉम्प्युटरची सेटिंग पुन्हा वापरण्यासाठी { $reset } वापरा.

journal.cli.sol.settings.region.unconfirmed = देशाची पुष्टी करता आली नाही. { $command } वापरून तपासा. देश बदलला नसल्यास, तुमचे जर्नल अपडेट करा आणि फक्त देश बदलण्याचा पुन्हा प्रयत्न करा.
