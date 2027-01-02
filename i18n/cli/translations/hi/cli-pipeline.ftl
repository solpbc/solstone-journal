journal.cli.backup.config.canonical.recovery.characters = मानक रिकवरी कुंजी में अमान्य { $Crockford } वर्ण हैं।

journal.cli.backup.config.canonical.recovery.length = मानक रिकवरी कुंजी ठीक 64 वर्णों की होनी चाहिए।

journal.cli.backup.config.entropy = बैकअप कुंजी नहीं बन सकी।

journal.cli.backup.config.hosted.delete = आपके एन्क्रिप्टेड बैकअप के सहेजे गए विवरण मिटाए नहीं जा सके।

journal.cli.backup.config.hosted.read = आपके एन्क्रिप्टेड बैकअप के सहेजे गए विवरण पढ़े नहीं जा सके।

journal.cli.backup.config.hosted.write = आपके एन्क्रिप्टेड बैकअप के विवरण सहेजे नहीं जा सके।

journal.cli.backup.config.invalid.destination.shape = बैकअप का गंतव्य { $JSON } ऑब्जेक्ट होना चाहिए।

journal.cli.backup.config.invalid.mode = बैकअप का मोड { $byo } या { $operated } होना चाहिए।

journal.cli.backup.config.invalid.offload.bytes = बैकअप में डेटा भेजने के लिए बाइट मान धनात्मक पूर्णांक या null होने चाहिए।

journal.cli.backup.config.invalid.offload.enabled = बैकअप में डेटा भेजने की enabled सेटिंग बूलियन होनी चाहिए।

journal.cli.backup.config.invalid.offload.shape = बैकअप में डेटा भेजने की सेटिंग में { $enabled }, { $budget_bytes }, { $floor_bytes } होने चाहिए।

journal.cli.backup.config.invalid.offload.status = बैकअप में डेटा भेजने की स्थिति { $ok_value }, { $skipped_value }, { $stalled_value } या { $error_value } होनी चाहिए।

journal.cli.backup.config.invalid.restore.counters = बैकअप रीस्टोर की गिनतियाँ शून्य या उससे बड़ी पूर्ण संख्याएँ होनी चाहिए।

journal.cli.backup.config.invalid.restore.scope = बैकअप रीस्टोर करने का दायरा { $day_value }, { $all_value } या { $journal_value } होना चाहिए।

journal.cli.backup.config.invalid.restore.status = बैकअप रीस्टोर की स्थिति { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value } या { $error_value } होनी चाहिए।

journal.cli.backup.config.invalid.retention.shape = बैकअप रखने की सेटिंग में { $hourly }, { $daily }, { $weekly }, { $monthly } होने चाहिए।

journal.cli.backup.config.invalid.retention.value = बैकअप रखने की सेटिंग के मान शून्य या उससे बड़ी पूर्ण संख्याएँ होनी चाहिए।

journal.cli.backup.config.invalid.verification.status = बैकअप सत्यापन की स्थिति { $ok_value }, { $skipped_value } या { $error_value } होनी चाहिए।

journal.cli.backup.config.lock.timeout = { $path } का लॉक { $seconds }s में नहीं मिल सका।

journal.cli.backup.config.missing.credential = बैकअप क्रेडेंशियल मौजूद नहीं है: { $key }

journal.cli.backup.config.recovery.parse = सफ़ाई के बाद रिकवरी कुंजी में ठीक 64 { $Crockford } वर्ण होने चाहिए।

journal.cli.backup.config.stored.keys = बैकअप कुंजियाँ मौजूद हों तो वे स्ट्रिंग होनी चाहिए।

journal.cli.backup.config.teardown.recovery.corrupt = आपका बैकअप बंद करके हटाने का रिकॉर्ड क्षतिग्रस्त या अमान्य है।

journal.cli.backup.config.teardown.recovery.delete = आपका बैकअप बंद करके हटाने का रिकॉर्ड मिटाया नहीं जा सका।

journal.cli.backup.config.teardown.recovery.read = आपका बैकअप बंद करके हटाने का रिकॉर्ड पढ़ा नहीं जा सका।

journal.cli.backup.config.teardown.recovery.write = आपका बैकअप बंद करके हटाने का रिकॉर्ड सहेजा नहीं जा सका।

journal.cli.backup.config.unsupported.backend = बैकअप का यह स्टोरेज प्रकार समर्थित नहीं है।

journal.cli.backup.destination.backend.prefix = रिपॉज़िटरी { $backend }: से शुरू होनी चाहिए (जैसे { $example })।

journal.cli.backup.destination.hosted = आपका बैकअप स्टोरेज { $company } के संचालन में है। आप यहाँ गंतव्य नहीं बदल सकते। उसे सेवा पोर्टल में प्रबंधित करें।

journal.cli.backup.destination.refused.auth.failed = गंतव्य ने क्रेडेंशियल स्वीकार नहीं किए। कुछ भी सहेजा नहीं गया।

journal.cli.backup.destination.refused.bucket.not.found = इन क्रेडेंशियल से उस नाम का बकेट नहीं खुल सका। रिपॉज़िटरी में बकेट का नाम जाँचें। कुछ भी सहेजा नहीं गया।

journal.cli.backup.destination.refused.locked = वहाँ का बैकअप अभी इस्तेमाल में है। थोड़ी देर बाद फिर कोशिश करें। कुछ भी सहेजा नहीं गया।

journal.cli.backup.destination.refused.other = गंतव्य नहीं खुल सका। रिपॉज़िटरी और क्रेडेंशियल जाँचकर फिर कोशिश करें। कुछ भी सहेजा नहीं गया।

journal.cli.backup.destination.refused.repo.missing = इन क्रेडेंशियल से वहाँ कोई बैकअप नहीं मिला। कुछ भी सहेजा नहीं गया।

journal.cli.backup.destination.refused.repository.key.refused = वहाँ पहले से ऐसा बैकअप है जिसे आपकी रिकवरी कुंजी नहीं खोल सकती। दूसरा गंतव्य चुनें। कुछ भी सहेजा नहीं गया।

journal.cli.backup.destination.refused.timeout = गंतव्य ने समय पर जवाब नहीं दिया। रिपॉज़िटरी और क्रेडेंशियल जाँचकर फिर कोशिश करें। कुछ भी सहेजा नहीं गया।

journal.cli.backup.destination.setup.failed = वहाँ बैकअप सेट अप नहीं हो सका ({ $reason })। कुछ भी सहेजा नहीं गया।

journal.cli.backup.destination.switch.confirm = बदलने के लिए { $confirm_new_repository_flag } के साथ फिर चलाएँ।

journal.cli.backup.destination.switch.lead = यह दूसरी रिपॉज़िटरी है। आपका मौजूदा बैकअप जहाँ है, वहीं बिना बदलाव के रहेगा। आपका जर्नल उसमें बैकअप नहीं लेगा और उससे कुछ रीस्टोर नहीं करेगा।

journal.cli.backup.enable.complete = बैकअप चालू है।

journal.cli.backup.enable.complete.key = बैकअप चालू है। आपकी रिकवरी कुंजी:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = अपनी रिकवरी कुंजी लिख लें। रीस्टोर करने का यही एक तरीका है:{ $line_break }{ $key_grid }{ $line_break }पुष्टि के लिए कुंजी पाइप से वापस भेजें: { $command_enable }

journal.cli.backup.enable.destination.required = पहले गंतव्य सेट करें: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = रिकवरी कुंजी मेल नहीं खाती।

journal.cli.backup.enable.repository.missing = रिपॉज़िटरी नहीं मिली। पहले उसे इनिशियलाइज़ करें या कॉन्फ़िगरेशन में { $recovery_setting } सेट करें।

journal.cli.backup.error = त्रुटि: { $message }

journal.cli.backup.help.destination = इस्तेमाल: { $syntax }

journal.cli.backup.help.offload = इस्तेमाल: { $syntax }

journal.cli.backup.help.recovery.key = इस्तेमाल: { $syntax }

journal.cli.backup.help.root = इस्तेमाल: { $syntax }

journal.cli.backup.hosted.field = { $name } मौजूद नहीं है।

journal.cli.backup.init.code = रिपॉज़िटरी इनिशियलाइज़ नहीं हो सकी ({ $code_field }{ $returncode })।

journal.cli.backup.init.failed = रिपॉज़िटरी इनिशियलाइज़ नहीं हो सकी।

journal.cli.backup.init.retained = रिपॉज़िटरी इनिशियलाइज़ नहीं हो सकी। सहेजी गई ऑपरेशन की स्थिति की समीक्षा करें।

journal.cli.backup.input.io = { $stdin_stream } I/O में त्रुटि।

journal.cli.backup.input.json = { $stdin_stream } पर अमान्य { $json_format }: { $error }

journal.cli.backup.input.limit = { $stdin_stream } का अनुरोध { $json_format } इनपुट की सीमा से बड़ा है।

journal.cli.backup.input.object = { $stdin_stream } पर { $json_format } ऑब्जेक्ट होना चाहिए।

journal.cli.backup.offload.media.byte.overflow = मीडिया की कुल बाइट गिनती सीमा से बाहर है।

journal.cli.backup.offload.media.file.overflow = मीडिया की कुल फ़ाइल गिनती सीमा से बाहर है।

journal.cli.backup.offload.preview.held = फ़ाइलें दूसरी जगह भेजने का सिर्फ़ पढ़ने वाला प्रीव्यू उपलब्ध नहीं है। कोई काम शुरू नहीं हुआ।

journal.cli.backup.offload.restore.day.invalid = अमान्य दिन।

journal.cli.backup.offload.restore.day.or.all = कोई एक दिन या { $all_flag } दें, दोनों नहीं।

journal.cli.backup.offload.restore.day.required = कोई दिन या { $all_flag } दें।

journal.cli.backup.offload.restore.heading = दूसरी जगह भेजी गई फ़ाइलें बैकअप से रीस्टोर करना:

journal.cli.backup.offload.restore.reason.archive.unbound = आपका जर्नल नहीं बता सकता कि कुछ फ़ाइलें किस बैकअप में हैं, इसलिए वे रीस्टोर नहीं हुईं

journal.cli.backup.offload.restore.reason.backup.not.ready = आपका बैकअप सेट अप नहीं है, इसलिए दूसरी जगह भेजी गई फ़ाइलें वापस नहीं लाई जा सकतीं

journal.cli.backup.offload.restore.reason.destination.admission.failed = आपका जर्नल आपका बैकअप नहीं खोल सका

journal.cli.backup.offload.restore.reason.failed = रीस्टोर पूरा होने से पहले रुक गया

journal.cli.backup.offload.restore.reason.insufficient.free.space = फ़ाइलें वापस लाने के लिए इस कंप्यूटर पर पर्याप्त खाली जगह नहीं है

journal.cli.backup.offload.restore.reason.ledger.degraded = आपके बैकअप में क्या है, इसका कुछ रिकॉर्ड पढ़ा नहीं जा सका, इसलिए आपका जर्नल नहीं बता सकता कि क्या रीस्टोर करना है

journal.cli.backup.offload.restore.reason.legacy.read.failed = आपके जर्नल के पुराने वर्शन में दूसरी जगह भेजे गए मीडिया की बैकअप कॉपी पढ़ी नहीं जा सकी, इसलिए वह रीस्टोर नहीं हुई

journal.cli.backup.offload.restore.reason.legacy.review.held = आपके जर्नल के पुराने वर्शन में दूसरी जगह भेजे गए मीडिया का आपके बैकअप से मिलान नहीं हो सका, इसलिए वह रीस्टोर नहीं हुआ

journal.cli.backup.offload.restore.reason.legacy.verification.failed = आपके जर्नल के पुराने वर्शन में दूसरी जगह भेजे गए मीडिया की बैकअप कॉपी उसके रिकॉर्ड से मेल नहीं खाई, इसलिए वह रीस्टोर नहीं हुई

journal.cli.backup.offload.restore.reason.locked = आपका जर्नल या आपका बैकअप व्यस्त था, इसलिए रीस्टोर रुक गया। कुछ मिनट बाद फिर कोशिश करें, और अगर यह फिर हो, तो मदद लें

journal.cli.backup.offload.restore.reason.missing.file.after.restore = रीस्टोर से जो फ़ाइल वापस आनी चाहिए थी, वह मौजूद नहीं है

journal.cli.backup.offload.restore.reason.nothing.to.restore = रीस्टोर करने के लिए दूसरी जगह भेजा गया कोई डेटा नहीं था

journal.cli.backup.offload.restore.reason.rclone.unavailable = { $rclone_program } प्रोग्राम उपलब्ध नहीं है

journal.cli.backup.offload.restore.reason.repo.missing = आपके जर्नल को गंतव्य पर आपका बैकअप नहीं मिला

journal.cli.backup.offload.restore.reason.restic.unavailable = { $restic_program } बैकअप प्रोग्राम उपलब्ध नहीं है

journal.cli.backup.offload.restore.reason.restore.conflict = कम से कम एक फ़ाइल की जगह पर पहले से दूसरी फ़ाइल है। मौजूदा फ़ाइल रखी गई और बैकअप कॉपी रीस्टोर नहीं हुई

journal.cli.backup.offload.restore.reason.restore.held = आपका जर्नल रीस्टोर आगे नहीं बढ़ा सका

journal.cli.backup.offload.restore.reason.restore.not.published = इस बार कम से कम एक फ़ाइल आपके जर्नल में वापस नहीं रखी जा सकी। उसकी जगह कुछ नहीं रखा गया। बाद में फिर कोशिश करें

journal.cli.backup.offload.restore.reason.segment.identity = आपका जर्नल कुछ फ़ाइलों का मिलान अपनी किसी रिकॉर्डिंग से नहीं कर सका, इसलिए वे रीस्टोर नहीं हुईं

journal.cli.backup.offload.restore.reason.segment.missing = कुछ फ़ाइलें जिस रिकॉर्डिंग से जुड़ी हैं, वह अब आपके जर्नल में नहीं है, इसलिए वे रीस्टोर नहीं हुईं

journal.cli.backup.offload.restore.reason.stream.marker.failed = फ़ाइलें रीस्टोर हो गईं, लेकिन उसके बाद जर्नल के रिकॉर्ड अपडेट नहीं हो सके

journal.cli.backup.offload.restore.reason.timeout = आपके बैकअप ने जवाब देने में बहुत देर लगाई, इसलिए रीस्टोर रुक गया

journal.cli.backup.offload.restore.reason.unknown.code = काम रुक गया। कारण नहीं बताया गया ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = रीस्टोर हुई एक फ़ाइल अपने रिकॉर्ड से मेल नहीं खाई। वह क्षतिग्रस्त हो सकती है

journal.cli.backup.offload.restore.unfinished = रीस्टोर ठीक से पूरा नहीं हुआ। बाद में फिर कोशिश करें।

journal.cli.backup.offload.status.heading = बैकअप में फ़ाइलें भेजना:

journal.cli.backup.offload.status.invalid = फ़ाइलें दूसरी जगह भेजने की स्थिति अमान्य है।

journal.cli.backup.offload.status.overflow = मीडिया की स्थिति की कुल गिनती सीमा से बाहर है

journal.cli.backup.offload.use.installed = इंस्टॉल किए गए { $program } कमांड से `{ $command_offload_run }` चलाएँ।

journal.cli.backup.output.json = { $json_format } आउटपुट तैयार नहीं हो सका।

journal.cli.backup.pause.already = बैकअप पहले से रुका है।

journal.cli.backup.pause.complete = बैकअप रोक दिया गया है। इसे फिर शुरू करने के लिए `{ $command_resume }` चलाएँ।

journal.cli.backup.pause.off = बैकअप बंद है, इसलिए रोकने के लिए कुछ नहीं है।

journal.cli.backup.payload.backend = स्टोरेज का प्रकार मौजूद नहीं है।

journal.cli.backup.payload.credential = क्रेडेंशियल मौजूद नहीं है: { $key }।

journal.cli.backup.payload.credentials = क्रेडेंशियल मौजूद नहीं हैं।

journal.cli.backup.payload.recovery.key = { $key_field } मौजूद नहीं है।

journal.cli.backup.payload.repository = रिपॉज़िटरी मौजूद नहीं है।

journal.cli.backup.payload.unsupported = यह स्टोरेज प्रकार समर्थित नहीं है।

journal.cli.backup.prune.complete = रखने की नीति के अनुसार पुराने बैकअप हटाने का काम पूरा हुआ।

journal.cli.backup.prune.detail.failure.rclone.unavailable = पुराने बैकअप नहीं हट सके। { $rclone_program } प्रोग्राम उपलब्ध नहीं है। { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = पुराने बैकअप नहीं हट सके। { $restic_program } बैकअप प्रोग्राम उपलब्ध नहीं है। { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = पुराने बैकअप नहीं हट सके। गंतव्य ने इस बदलाव को लिखने की अनुमति नहीं दी।

journal.cli.backup.prune.failure.auth.failed = पुराने बैकअप की सफ़ाई विफल रही: बैकअप कुंजी गंतव्य नहीं खोल सकी।

journal.cli.backup.prune.failure.binding.invalid = पुराने बैकअप नहीं हट सके: आपके जर्नल का एन्क्रिप्टेड बैकअप से लिंक अस्वीकार हो गया।

journal.cli.backup.prune.failure.binding.superseded = पुराने बैकअप नहीं हट सके: आपके जर्नल की दूसरी कॉपी अब एन्क्रिप्टेड बैकअप संभाल रही है।

journal.cli.backup.prune.failure.broker.error = पुराने बैकअप नहीं हट सके। { $company } के संचालन वाली बैकअप सेवा अनुरोध पूरा नहीं कर सकी।

journal.cli.backup.prune.failure.broker.unreachable = पुराने बैकअप नहीं हट सके। { $company } के संचालन वाली बैकअप सेवा तक नहीं पहुँचा जा सका।

journal.cli.backup.prune.failure.bucket.not.found = पुराने बैकअप नहीं हट सके। आपके क्रेडेंशियल से रिपॉज़िटरी में दिए नाम वाला बकेट नहीं खुल सका।

journal.cli.backup.prune.failure.failed = पुराने बैकअप नहीं हट सके: यह किसी त्रुटि के कारण रुक गया।

journal.cli.backup.prune.failure.journal.path.unresolved = पुराने बैकअप नहीं हट सके। आपका जर्नल नहीं मिला।

journal.cli.backup.prune.failure.locked = पुराने बैकअप नहीं हट सके। गंतव्य पर बैकअप लॉक है। आम तौर पर ऐसा तब होता है जब कोई काम अभी चल रहा हो या बीच में रुक गया हो।

journal.cli.backup.prune.failure.rclone.unavailable = पुराने बैकअप नहीं हट सके। { $rclone_program } प्रोग्राम उपलब्ध नहीं है।

journal.cli.backup.prune.failure.repo.exists = पुराने बैकअप नहीं हट सके। वहाँ पहले से बैकअप है।

journal.cli.backup.prune.failure.repo.missing = पुराने बैकअप नहीं हट सके: आपके बैकअप का गंतव्य नहीं मिला।

journal.cli.backup.prune.failure.repository.unsupported = पुराने बैकअप नहीं हट सके। आपकी बैकअप सेटिंग की रिपॉज़िटरी अपने स्टोरेज प्रकार के अनुसार { $s3_backend } या { $b2_backend } से शुरू नहीं होती।

journal.cli.backup.prune.failure.restic.unavailable = पुराने बैकअप नहीं हट सके। { $restic_program } बैकअप प्रोग्राम उपलब्ध नहीं है।

journal.cli.backup.prune.failure.timeout = पुराने बैकअप नहीं हट सके। काम में बहुत समय लगा और वह रुक गया।

journal.cli.backup.prune.failure.unknown.code = पुराने बैकअप नहीं हट सके। काम रुक गया। कारण नहीं बताया गया ({ $code })।

journal.cli.backup.prune.failure.unreachable = पुराने बैकअप नहीं हट सके। गंतव्य तक नहीं पहुँचा जा सका।

journal.cli.backup.prune.skipped = पुराने बैकअप हटाने का काम नहीं चला (बंद है या सेट अप नहीं है)।

journal.cli.backup.recovery.key.missing = कोई रिकवरी कुंजी सेट नहीं है।

journal.cli.backup.restore.already.set.up = रीस्टोर शुरू नहीं हो सका। आपका जर्नल पहले से सेट अप है, इसलिए इस पर बैकअप रीस्टोर नहीं हो सकता। बैकअप के लिए नया जर्नल शुरू कर शुरुआती सेटअप में रीस्टोर चुनें।

journal.cli.backup.restore.complete = रीस्टोर पूरा हुआ: { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }।

journal.cli.backup.restore.degraded.integrity.failed = रीस्टोर एक समस्या के साथ पूरा हुआ: { $counters }। बैकअप अखंडता की जाँच में विफल रहा और क्षतिग्रस्त हो सकता है, इसलिए आपका जर्नल बैकअप पर सेट नहीं है ({ $reason_field }{ $code })।

journal.cli.backup.restore.degraded.integrity.unverified = रीस्टोर एक समस्या के साथ पूरा हुआ: { $counters }; बाद की जाँच से यह पुष्टि नहीं हो सकी कि बैकअप सही-सलामत है, इसलिए आपका जर्नल बैकअप पर सेट नहीं है ({ $reason_field }{ $code })।

journal.cli.backup.restore.degraded.other = रीस्टोर एक समस्या के साथ पूरा हुआ: { $counters }। रीस्टोर के साक्ष्य की गुणवत्ता घटी हुई है ({ $reason_field }{ $code })।

journal.cli.backup.restore.degraded.restore.summary.missing = रीस्टोर एक समस्या के साथ पूरा हुआ: { $counters }। रीस्टोर का सार मौजूद नहीं था या उसका फ़ॉर्मैट अमान्य था ({ $reason_field }{ $code })।

journal.cli.backup.restore.failed.counters = रीस्टोर विफल रहा: { $counters }।

journal.cli.backup.restore.failure.body.rebuild.failed = रीस्टोर विफल रहा। रीस्टोर हुई फ़ाइलों से आपका जर्नल फिर नहीं बन सका। { $counters }।

journal.cli.backup.restore.failure.destination.admission.failed = रीस्टोर विफल रहा। बैकअप के गंतव्य तक नहीं पहुँचा जा सका। { $counters }।

journal.cli.backup.restore.failure.destination.invalid = रीस्टोर विफल रहा। बैकअप का गंतव्य अमान्य है। { $counters }।

journal.cli.backup.restore.failure.destination.publish.failed = रीस्टोर विफल रहा। रीस्टोर हुआ जर्नल अपने गंतव्य पर सहेजा नहीं जा सका। { $counters }।

journal.cli.backup.restore.failure.full.scan.failed = रीस्टोर विफल रहा। रीस्टोर हुए जर्नल की पूरी स्कैन जाँच विफल रही। { $counters }।

journal.cli.backup.restore.failure.insufficient.free.space = रीस्टोर विफल रहा। रीस्टोर के लिए पर्याप्त खाली जगह नहीं है, इसलिए कुछ नहीं बदला। { $counters }।

journal.cli.backup.restore.failure.integrity.check.io.failed = रीस्टोर विफल रहा। रीस्टोर हुई फ़ाइलों की जाँच नहीं हो सकी। { $counters }।

journal.cli.backup.restore.failure.integrity.failed = रीस्टोर विफल रहा। बैकअप अखंडता की जाँच में विफल रहा और क्षतिग्रस्त हो सकता है, इसलिए आपका जर्नल बैकअप पर सेट नहीं है। { $counters }।

journal.cli.backup.restore.failure.integrity.unverified = रीस्टोर विफल रहा: बाद की जाँच से यह पुष्टि नहीं हो सकी कि बैकअप सही-सलामत है, इसलिए आपका जर्नल अभी इस्तेमाल के लिए तैयार नहीं है; { $counters }। वही रीस्टोर फिर चलाएँ, या इसके बजाय नया जर्नल शुरू करें।

journal.cli.backup.restore.failure.invalid.key = रीस्टोर विफल रहा। दर्ज की गई रिकवरी कुंजी इस बैकअप से मेल नहीं खाती। { $counters }।

journal.cli.backup.restore.failure.journal.already.set.up = रीस्टोर विफल रहा। आपका जर्नल पहले से सेट अप है, इसलिए इस पर बैकअप रीस्टोर नहीं हो सकता। बैकअप के लिए नया जर्नल शुरू कर शुरुआती सेटअप में रीस्टोर चुनें। { $counters }।

journal.cli.backup.restore.failure.journal.snapshot.not.found = रीस्टोर विफल रहा। आपके जर्नल का कोई बैकअप नहीं मिला। { $counters }।

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = रीस्टोर विफल रहा। रिकवरी की पुष्टि सहेजी नहीं जा सकी। { $counters }।

journal.cli.backup.restore.failure.recovery.key.publish.failed = रीस्टोर विफल रहा। रिकवरी कुंजी सहेजी नहीं जा सकी। { $counters }।

journal.cli.backup.restore.failure.restic.unavailable = रीस्टोर विफल रहा। { $restic_program } बैकअप प्रोग्राम उपलब्ध नहीं है। { $counters }।

journal.cli.backup.restore.failure.restore.failed = रीस्टोर विफल रहा। रीस्टोर पूरा नहीं हुआ। { $counters }।

journal.cli.backup.restore.failure.restore.io.failed = रीस्टोर विफल रहा। रीस्टोर के दौरान फ़ाइलें लिखी नहीं जा सकीं। { $counters }।

journal.cli.backup.restore.failure.restore.record.failed = रीस्टोर विफल रहा। रीस्टोर का नतीजा दर्ज नहीं हो सका। { $counters }।

journal.cli.backup.restore.failure.restore.summary.missing = रीस्टोर विफल रहा। रीस्टोर पूरा हुआ लेकिन उसका सार मौजूद नहीं है। { $counters }।

journal.cli.backup.restore.failure.snapshot.catalog.invalid = रीस्टोर विफल रहा। बैकअप की सूची अमान्य है। { $counters }।

journal.cli.backup.restore.failure.snapshot.list.failed = रीस्टोर विफल रहा। बैकअप की सूची नहीं मिल सकी। { $counters }।

journal.cli.backup.restore.failure.snapshot.list.io.failed = रीस्टोर विफल रहा। बैकअप की सूची पढ़ी नहीं जा सकी। { $counters }।

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = रीस्टोर विफल रहा। एक से ज़्यादा बैकअप मेल खाते हैं और अपने आप किसी एक को नहीं चुना जा सका। { $counters }।

journal.cli.backup.restore.failure.unknown.code = रीस्टोर विफल रहा। काम रुक गया। कारण नहीं बताया गया ({ $code })। { $counters }।

journal.cli.backup.restore.hosted.choose.ambiguous = स्नैपशॉट '{ $snapshot }' एक से ज़्यादा बैकअप से मेल खाता है, इसलिए रीस्टोर के लिए इसे चुना नहीं जा सकता।

journal.cli.backup.restore.hosted.choose.cancelled = बैकअप चुनने से पहले रीस्टोर रद्द कर दिया गया।

journal.cli.backup.restore.hosted.choose.empty = इस रीस्टोर के लिए कोई बैकअप नहीं मिला।

journal.cli.backup.restore.hosted.choose.heading = उपलब्ध बैकअप:

journal.cli.backup.restore.hosted.choose.invalid = सूची में से कोई संख्या, स्नैपशॉट ID, या रद्द करने के लिए { $quit } दर्ज करें।

journal.cli.backup.restore.hosted.choose.missing = स्नैपशॉट '{ $snapshot }' से मेल खाने वाला कोई बैकअप नहीं मिला।

journal.cli.backup.restore.hosted.choose.noninteractive = कई बैकअप उपलब्ध हैं। किसी एक को चुनने के लिए { $flag } के साथ फिर चलाएँ।

journal.cli.backup.restore.hosted.choose.prompt = बैकअप संख्या या स्नैपशॉट ID (या रद्द करने के लिए { $quit }) दर्ज करें:

journal.cli.backup.restore.hosted.done = रीस्टोर पूरा हुआ।

journal.cli.backup.restore.hosted.done.snapshot = बैकअप { $snapshot } रीस्टोर हो गया।

journal.cli.backup.restore.hosted.error.capability = आपका जर्नल रीस्टोर सत्र शुरू नहीं कर सका।

journal.cli.backup.restore.hosted.error.degraded = रीस्टोर एक समस्या के साथ पूरा हुआ और ध्यान देने की ज़रूरत है।

journal.cli.backup.restore.hosted.error.failed = रीस्टोर विफल रहा।

journal.cli.backup.restore.hosted.error.operation.missing = रीस्टोर ने पूरा होने से पहले स्थिति बताना बंद कर दिया।

journal.cli.backup.restore.hosted.error.portal.url = आपके जर्नल ने एक असुरक्षित या गायब मंज़ूरी URL लौटाया।

journal.cli.backup.restore.hosted.error.recovery.mismatch = माँगा गया स्नैपशॉट या सबट्री लंबित रिकवरी ({ $snapshot }, { $subtree }) से मेल नहीं खाता।

journal.cli.backup.restore.hosted.error.recovery.not.hosted = आपका जर्नल आपके अपने स्टोरेज से रिकवरी में रुका है, { $company } के संचालन में एन्क्रिप्टेड बैकअप से नहीं। इसके बजाय { $cmd } चलाएँ।

journal.cli.backup.restore.hosted.error.recovery.state = आपका जर्नल रिकवरी ({ $state }) में रुका है और अभी { $company } के संचालन में एन्क्रिप्टेड बैकअप रीस्टोर करना शुरू नहीं कर सकता। जाँचने के लिए { $cmd } चलाएँ।

journal.cli.backup.restore.hosted.error.refused = रीस्टोर अस्वीकार कर दिया गया।

journal.cli.backup.restore.hosted.error.subscription = एन्क्रिप्टेड बैकअप अभी चालू नहीं है। सेवा पोर्टल में इसे चालू करना पूरा करें, फिर रीस्टोर करने की फिर कोशिश करें।

journal.cli.backup.restore.hosted.error.timeout = रीस्टोर मंज़ूरी की प्रतीक्षा में समय समाप्त हो गया।

journal.cli.backup.restore.hosted.help = इस्तेमाल: { $cmd }{ $line_break }{ $line_break }सेटअप के दौरान या बैकअप की रुकी हुई रिकवरी के समय, चल रहे जर्नल के स्थानीय कनेक्शन से { $company } के संचालन में एन्क्रिप्टेड बैकअप रीस्टोर करें।{ $line_break }{ $line_break }विकल्प:{ $line_break }  { $flag_file }  फ़ाइल से रिकवरी कुंजी पढ़ें{ $line_break }  { $flag_stdin }        मानक इनपुट से रिकवरी कुंजी पढ़ें{ $line_break }  { $flag_snap }           रीस्टोर के लिए स्नैपशॉट ID (या रिकवरी में सत्यापित करें){ $line_break }  { $flag_sub }       अपेक्षित सबट्री की पुष्टि करें{ $line_break }  { $flag_wait }       सेवा पोर्टल की मंज़ूरी के लिए प्रतीक्षा सेकंड (डिफ़ॉल्ट 900){ $line_break }  { $flag_poll }      स्थिति जाँच के बीच के सेकंड (डिफ़ॉल्ट 2){ $line_break }  { $flag_no_qr }                     टर्मिनल QR कोड दिखाना छोड़ें{ $line_break }  { $flag_ascii }                  सादे ASCII से टर्मिनल QR कोड बनाएँ{ $line_break }  { $flag_json }                      एक JSON परिणाम दें (मंज़ूरी लिंक stderr पर जाएगा)

journal.cli.backup.restore.hosted.portal = किसी भी ब्राउज़र से सेवा पोर्टल में रीस्टोर को मंज़ूरी दें: { $url }

journal.cli.backup.restore.hosted.prompt.key = रिकवरी कुंजी:

journal.cli.backup.restore.hosted.usage.missing.value = { $flag } के लिए मान गायब है।

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } सेकंड की एक धनात्मक पूर्ण संख्या होनी चाहिए।

journal.cli.backup.restore.hosted.usage.unknown = { $cmd } के लिए अज्ञात विकल्प या आर्ग्युमेंट: { $arg }

journal.cli.backup.restore.hosted.waiting = सेवा पोर्टल में मंज़ूरी की प्रतीक्षा है…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = नतीजा दर्ज करना भी विफल रहा। रीस्टोर हुई फ़ाइलों से आपका जर्नल फिर नहीं बन सका।

journal.cli.backup.restore.recording.failure.destination.admission.failed = नतीजा दर्ज करना भी विफल रहा। बैकअप के गंतव्य तक नहीं पहुँचा जा सका।

journal.cli.backup.restore.recording.failure.destination.invalid = नतीजा दर्ज करना भी विफल रहा। बैकअप का गंतव्य अमान्य है।

journal.cli.backup.restore.recording.failure.destination.publish.failed = नतीजा दर्ज करना भी विफल रहा। रीस्टोर हुआ जर्नल अपने गंतव्य पर सहेजा नहीं जा सका।

journal.cli.backup.restore.recording.failure.full.scan.failed = नतीजा दर्ज करना भी विफल रहा। रीस्टोर हुए जर्नल की पूरी स्कैन जाँच विफल रही।

journal.cli.backup.restore.recording.failure.insufficient.free.space = नतीजा दर्ज करना भी विफल रहा। रीस्टोर के लिए पर्याप्त खाली जगह नहीं है, इसलिए कुछ नहीं बदला।

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = नतीजा दर्ज करना भी विफल रहा। रीस्टोर हुई फ़ाइलों की जाँच नहीं हो सकी।

journal.cli.backup.restore.recording.failure.integrity.failed = नतीजा दर्ज करना भी विफल रहा। बैकअप अखंडता की जाँच में विफल रहा और क्षतिग्रस्त हो सकता है, इसलिए आपका जर्नल बैकअप पर सेट नहीं है।

journal.cli.backup.restore.recording.failure.integrity.unverified = नतीजा दर्ज करना भी विफल रहा: बाद की जाँच से यह पुष्टि नहीं हो सकी कि बैकअप सही-सलामत है, इसलिए आपका जर्नल अभी इस्तेमाल के लिए तैयार नहीं है।

journal.cli.backup.restore.recording.failure.invalid.key = नतीजा दर्ज करना भी विफल रहा। दर्ज की गई रिकवरी कुंजी इस बैकअप से मेल नहीं खाती।

journal.cli.backup.restore.recording.failure.journal.already.set.up = नतीजा दर्ज करना भी विफल रहा। आपका जर्नल पहले से सेट अप है, इसलिए इस पर बैकअप रीस्टोर नहीं हो सकता। बैकअप के लिए नया जर्नल शुरू कर शुरुआती सेटअप में रीस्टोर चुनें।

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = नतीजा दर्ज करना भी विफल रहा। आपके जर्नल का कोई बैकअप नहीं मिला।

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = नतीजा दर्ज करना भी विफल रहा। रिकवरी की पुष्टि सहेजी नहीं जा सकी।

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = नतीजा दर्ज करना भी विफल रहा। रिकवरी कुंजी सहेजी नहीं जा सकी।

journal.cli.backup.restore.recording.failure.restic.unavailable = नतीजा दर्ज करना भी विफल रहा। { $restic_program } बैकअप प्रोग्राम उपलब्ध नहीं है।

journal.cli.backup.restore.recording.failure.restore.failed = नतीजा दर्ज करना भी विफल रहा। रीस्टोर पूरा नहीं हुआ।

journal.cli.backup.restore.recording.failure.restore.io.failed = नतीजा दर्ज करना भी विफल रहा। रीस्टोर के दौरान फ़ाइलें लिखी नहीं जा सकीं।

journal.cli.backup.restore.recording.failure.restore.record.failed = नतीजा दर्ज करना भी विफल रहा। रीस्टोर का नतीजा दर्ज नहीं हो सका।

journal.cli.backup.restore.recording.failure.restore.summary.missing = नतीजा दर्ज करना भी विफल रहा। रीस्टोर पूरा हुआ लेकिन उसका सार मौजूद नहीं है।

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = नतीजा दर्ज करना भी विफल रहा। बैकअप की सूची अमान्य है।

journal.cli.backup.restore.recording.failure.snapshot.list.failed = नतीजा दर्ज करना भी विफल रहा। बैकअप की सूची नहीं मिल सकी।

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = नतीजा दर्ज करना भी विफल रहा। बैकअप की सूची पढ़ी नहीं जा सकी।

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = नतीजा दर्ज करना भी विफल रहा। एक से ज़्यादा बैकअप मेल खाते हैं और अपने आप किसी एक को नहीं चुना जा सका।

journal.cli.backup.restore.recording.failure.unknown.code = नतीजा दर्ज करना भी विफल रहा। काम रुक गया। कारण नहीं बताया गया ({ $code })।

journal.cli.backup.restore.unrecorded = रीस्टोर पूरा हुआ, लेकिन नतीजा दर्ज नहीं हो सका: { $counters } ({ $reason_field }{ $restore_record })।

journal.cli.backup.resume.complete = बैकअप फिर चालू है। अगला बैकअप अपने तय समय पर चलेगा।

journal.cli.backup.resume.not.paused = बैकअप रुका हुआ नहीं है।

journal.cli.backup.rotation.failed = रिकवरी कुंजी बदली नहीं जा सकी। काम विफल रहा।

journal.cli.backup.rotation.failure.access = कुंजी बदली नहीं जा सकी। गंतव्य ने इस बदलाव को लिखने की अनुमति नहीं दी।

journal.cli.backup.rotation.failure.auth.failed = कुंजी बदली नहीं जा सकी: बैकअप कुंजी गंतव्य नहीं खोल सकी।

journal.cli.backup.rotation.failure.binding.invalid = कुंजी बदली नहीं जा सकी: आपके जर्नल का एन्क्रिप्टेड बैकअप से लिंक अस्वीकार हो गया।

journal.cli.backup.rotation.failure.binding.superseded = कुंजी बदली नहीं जा सकी: आपके जर्नल की दूसरी कॉपी अब एन्क्रिप्टेड बैकअप संभाल रही है।

journal.cli.backup.rotation.failure.broker.error = कुंजी बदली नहीं जा सकी। { $company } के संचालन वाली बैकअप सेवा अनुरोध पूरा नहीं कर सकी।

journal.cli.backup.rotation.failure.broker.unreachable = कुंजी बदली नहीं जा सकी। { $company } के संचालन वाली बैकअप सेवा तक नहीं पहुँचा जा सका।

journal.cli.backup.rotation.failure.bucket.not.found = कुंजी बदली नहीं जा सकी। आपके क्रेडेंशियल से रिपॉज़िटरी में दिए नाम वाला बकेट नहीं खुल सका।

journal.cli.backup.rotation.failure.failed = कुंजी बदली नहीं जा सकी: यह किसी त्रुटि के कारण रुक गया।

journal.cli.backup.rotation.failure.journal.path.unresolved = कुंजी बदली नहीं जा सकी। आपका जर्नल नहीं मिला।

journal.cli.backup.rotation.failure.locked = कुंजी बदली नहीं जा सकी। गंतव्य पर बैकअप लॉक है। आम तौर पर ऐसा तब होता है जब कोई काम अभी चल रहा हो या बीच में रुक गया हो।

journal.cli.backup.rotation.failure.rclone.unavailable = कुंजी बदली नहीं जा सकी। { $rclone_program } प्रोग्राम उपलब्ध नहीं है।

journal.cli.backup.rotation.failure.repo.exists = कुंजी बदली नहीं जा सकी। वहाँ पहले से बैकअप है।

journal.cli.backup.rotation.failure.repo.missing = कुंजी बदली नहीं जा सकी: आपके बैकअप का गंतव्य नहीं मिला।

journal.cli.backup.rotation.failure.repository.unsupported = कुंजी बदली नहीं जा सकी। आपकी बैकअप सेटिंग की रिपॉज़िटरी अपने स्टोरेज प्रकार के अनुसार { $s3_backend } या { $b2_backend } से शुरू नहीं होती।

journal.cli.backup.rotation.failure.restic.unavailable = कुंजी बदली नहीं जा सकी। { $restic_program } बैकअप प्रोग्राम उपलब्ध नहीं है।

journal.cli.backup.rotation.failure.timeout = कुंजी बदली नहीं जा सकी। काम में बहुत समय लगा और वह रुक गया।

journal.cli.backup.rotation.failure.unknown.code = कुंजी बदली नहीं जा सकी। काम रुक गया। कारण नहीं बताया गया ({ $code })।

journal.cli.backup.rotation.failure.unreachable = कुंजी बदली नहीं जा सकी। गंतव्य तक नहीं पहुँचा जा सका।

journal.cli.backup.rotation.key = नई रिकवरी कुंजी (इसे लिख लें):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.skipped = रिकवरी कुंजी नहीं बदली गई (बैकअप सेट अप नहीं है)।

journal.cli.backup.run.complete = बैकअप पूरा हुआ (स्नैपशॉट { $snapshot })।

journal.cli.backup.run.failure.access = बैकअप विफल रहा। गंतव्य ने इस बदलाव को लिखने की अनुमति नहीं दी।

journal.cli.backup.run.failure.auth.failed = बैकअप विफल रहा: बैकअप कुंजी गंतव्य नहीं खोल सकी।

journal.cli.backup.run.failure.binding.invalid = बैकअप विफल रहा: आपके जर्नल का एन्क्रिप्टेड बैकअप से लिंक अस्वीकार हो गया।

journal.cli.backup.run.failure.binding.superseded = बैकअप विफल रहा: आपके जर्नल की दूसरी कॉपी अब एन्क्रिप्टेड बैकअप संभाल रही है।

journal.cli.backup.run.failure.broker.error = बैकअप विफल रहा। { $company } के संचालन वाली बैकअप सेवा अनुरोध पूरा नहीं कर सकी।

journal.cli.backup.run.failure.broker.unreachable = बैकअप विफल रहा। { $company } के संचालन वाली बैकअप सेवा तक नहीं पहुँचा जा सका।

journal.cli.backup.run.failure.bucket.not.found = बैकअप विफल रहा। आपके क्रेडेंशियल से रिपॉज़िटरी में दिए नाम वाला बकेट नहीं खुल सका।

journal.cli.backup.run.failure.failed = बैकअप विफल रहा: यह किसी त्रुटि के कारण रुक गया।


journal.cli.backup.run.failure.journal.path.unresolved = बैकअप विफल रहा। आपका जर्नल नहीं मिला।

journal.cli.backup.run.failure.locked = बैकअप विफल रहा। गंतव्य पर बैकअप लॉक है। आम तौर पर ऐसा तब होता है जब कोई काम अभी चल रहा हो या बीच में रुक गया हो।

journal.cli.backup.run.failure.rclone.unavailable = बैकअप विफल रहा। { $rclone_program } प्रोग्राम उपलब्ध नहीं है।

journal.cli.backup.run.failure.repo.exists = बैकअप विफल रहा। वहाँ पहले से बैकअप है।

journal.cli.backup.run.failure.repo.missing = बैकअप विफल रहा: आपके बैकअप का गंतव्य नहीं मिला।

journal.cli.backup.run.failure.repository.unsupported = बैकअप विफल रहा। आपकी बैकअप सेटिंग की रिपॉज़िटरी अपने स्टोरेज प्रकार के अनुसार { $s3_backend } या { $b2_backend } से शुरू नहीं होती।

journal.cli.backup.run.failure.restic.unavailable = बैकअप विफल रहा। { $restic_program } बैकअप प्रोग्राम उपलब्ध नहीं है।

journal.cli.backup.run.failure.timeout = बैकअप विफल रहा। काम में बहुत समय लगा और वह रुक गया।

journal.cli.backup.run.failure.unknown.code = बैकअप विफल रहा। काम रुक गया। कारण नहीं बताया गया ({ $code })।

journal.cli.backup.run.failure.unreachable = बैकअप विफल रहा। गंतव्य तक नहीं पहुँचा जा सका।

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
    [one] आंशिक बैकअप (स्नैपशॉट { $snapshot })। { $count } फ़ाइल नहीं पढ़ी जा सकी, इसलिए वह बैकअप में नहीं है। समस्या ठीक होने पर `{ $command }` फिर चलाएँ।
    *[other] आंशिक बैकअप (स्नैपशॉट { $snapshot })। { $count } फ़ाइलें नहीं पढ़ी जा सकीं, इसलिए वे बैकअप में नहीं हैं। समस्या ठीक होने पर `{ $command }` फिर चलाएँ।
    }

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
    [one] आंशिक बैकअप (स्नैपशॉट { $snapshot })। { $count } फ़ाइल नहीं पढ़ी जा सकी, इसलिए वह बैकअप में नहीं है। पहला कारण: { $reason }। समस्या ठीक होने पर `{ $command }` फिर चलाएँ।
    *[other] आंशिक बैकअप (स्नैपशॉट { $snapshot })। { $count } फ़ाइलें नहीं पढ़ी जा सकीं, इसलिए वे बैकअप में नहीं हैं। पहला कारण: { $reason }। समस्या ठीक होने पर `{ $command }` फिर चलाएँ।
    }

journal.cli.backup.run.partial.snapshot.unmeasured = आंशिक बैकअप (स्नैपशॉट { $snapshot })। कुछ फ़ाइलें नहीं पढ़ी जा सकीं, इसलिए वे बैकअप में नहीं हैं। समस्या ठीक होने पर `{ $command_run }` फिर चलाएँ।

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
    [one] आंशिक बैकअप। { $count } फ़ाइल नहीं पढ़ी जा सकी, इसलिए वह बैकअप में नहीं है। स्नैपशॉट की पुष्टि नहीं हो सकी। समस्या ठीक होने पर `{ $command }` फिर चलाएँ।
    *[other] आंशिक बैकअप। { $count } फ़ाइलें नहीं पढ़ी जा सकीं, इसलिए वे बैकअप में नहीं हैं। स्नैपशॉट की पुष्टि नहीं हो सकी। समस्या ठीक होने पर `{ $command }` फिर चलाएँ।
    }

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
    [one] आंशिक बैकअप। { $count } फ़ाइल नहीं पढ़ी जा सकी, इसलिए वह बैकअप में नहीं है। स्नैपशॉट की पुष्टि नहीं हो सकी। पहला कारण: { $reason }। समस्या ठीक होने पर `{ $command }` फिर चलाएँ।
    *[other] आंशिक बैकअप। { $count } फ़ाइलें नहीं पढ़ी जा सकीं, इसलिए वे बैकअप में नहीं हैं। स्नैपशॉट की पुष्टि नहीं हो सकी। पहला कारण: { $reason }। समस्या ठीक होने पर `{ $command }` फिर चलाएँ।
    }

journal.cli.backup.run.partial.unconfirmed.unmeasured = आंशिक बैकअप। कुछ फ़ाइलें नहीं पढ़ी जा सकीं, इसलिए वे बैकअप में नहीं हैं। स्नैपशॉट की पुष्टि नहीं हो सकी। समस्या ठीक होने पर `{ $command_run }` फिर चलाएँ।

journal.cli.backup.run.skipped = बैकअप नहीं चला (बंद है या सेट अप नहीं है)।

journal.cli.backup.teardown.backup.only.held = आपके कुछ मीडिया की एकमात्र कॉपी आपके बैकअप में है, इसलिए बैकअप में कोई बदलाव नहीं हुआ। पहले बैकअप पेज से सब कुछ रीस्टोर करें, फिर कोशिश करें।

journal.cli.backup.teardown.confirm = { $yes_flag } के बिना बैकअप हटाया नहीं जाएगा। इससे सभी स्नैपशॉट हट जाते हैं।

journal.cli.backup.teardown.prelaunch.held = यहाँ आपका बैकअप बंद करके हटाने की सुविधा उपलब्ध नहीं है। बैकअप में कोई बदलाव नहीं हुआ।

journal.cli.backup.usage.destination = { $command }: त्रुटि: ये आर्ग्युमेंट पहचाने नहीं गए: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $required }

journal.cli.backup.usage.missing.offload = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $required }

journal.cli.backup.usage.missing.root = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $required }

journal.cli.backup.usage.offload = { $command }: त्रुटि: ये आर्ग्युमेंट पहचाने नहीं गए: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: त्रुटि: ये आर्ग्युमेंट पहचाने नहीं गए: { $arguments }

journal.cli.backup.usage.root = { $command }: त्रुटि: ये आर्ग्युमेंट पहचाने नहीं गए: { $arguments }

journal.cli.client.date.short = { $weekday } { $day } { $month }

journal.cli.client.date.short.year = { $weekday } { $day } { $month } '{ $year }

journal.cli.client.erase.backups.conflict = त्रुटि: { $from_backups } या { $skip_backups } में से कोई एक चुनें, दोनों नहीं।

journal.cli.client.erase.backups.missing = त्रुटि: बैकअप सेट अप नहीं है, इसलिए इसे किसी बैकअप से हटाया नहीं जा सकता।

journal.cli.client.erase.backups.next = अब इसे आपके बैकअप से हटाया जा रहा है।

journal.cli.client.erase.backups.resume = आपके बैकअप फिर चालू करने पर इसे उनसे हटाया जाएगा।

journal.cli.client.erase.backups.unchecked = त्रुटि: आपका जर्नल अभी आपके बैकअप की जाँच नहीं कर सका। फिर कोशिश करें या अपने बैकअप से हटाए बिना पूरी तरह मिटाने के लिए { $skip_backups } दें।

journal.cli.client.error.detail = त्रुटि: { $detail }

journal.cli.client.error.malformed = जर्नल का जवाब पढ़ा नहीं जा सका।

journal.cli.client.error.not.set.up = आपका जर्नल अभी सेट अप नहीं है। शुरुआती सेटअप पूरा करें, फिर कोशिश करें।

journal.cli.client.error.target.unavailable = चुने हुए जर्नल से संपर्क नहीं हो सका। जाँचें कि वह चल रहा है और सॉकेट या पोर्ट उसी का है। TCP पोर्ट चुनने के लिए { $variable } सेट करें।

journal.cli.client.error.target.unavailable.v2 = चुने हुए जर्नल से कनेक्शन नहीं बन सका। पक्का करें कि आपका जर्नल चल रहा है ({ $up_cmd } चलाएँ, जर्नल ऐप खोलें या { $doctor_cmd } से जाँचें), या TCP पोर्ट चुनने के लिए { $variable } सेट करें। कोडिंग एजेंट कनेक्ट करने के लिए { $mcp_cmd } चलाएँ।

journal.cli.client.error.timeout = जर्नल ने समय पर जवाब नहीं दिया।

journal.cli.client.error.unreachable = { $http } से आपके जर्नल तक नहीं पहुँचा जा सका।

journal.cli.client.error.unreachable.v2 = { $http } के ज़रिए आपके जर्नल से कनेक्शन नहीं बन सका। पक्का करें कि आपका जर्नल चल रहा है ({ $up_cmd } चलाएँ, जर्नल ऐप खोलें या { $doctor_cmd } से जाँचें)। कोडिंग एजेंट कनेक्ट करने के लिए { $mcp_cmd } चलाएँ।

journal.cli.client.error.unreadable = जर्नल ने ऐसी त्रुटि लौटाई जिसे पढ़ा नहीं जा सका।

journal.cli.client.lock.acquire = साथ वाली फ़ाइल का लॉक नहीं मिला: { $error }

journal.cli.client.lock.open = लॉक फ़ाइल नहीं खुल सकी: { $error }

journal.cli.client.missing.argument = त्रुटि: आर्ग्युमेंट { $argument } मौजूद नहीं है।

journal.cli.client.network.cli.pair.join.hint = इस डिवाइस की जोड़ी इससे बनाएँ:

journal.cli.client.network.cli.pair.local.network.closed = जोड़ी बनाना शुरू नहीं हो सका। आपका जर्नल आपके नेटवर्क के डिवाइस के लिए बंद है। अपने नेटवर्क पर दूसरे डिवाइस की जोड़ी बनाने के लिए `{ $call_open }` चलाएँ या रिले से जोड़ी बनाने के लिए अपना निजी नेटवर्क चालू करें।

journal.cli.client.network.cli.pair.no.lan.address = जोड़ी बनाना शुरू नहीं हो सका। आपका जर्नल अभी किसी नेटवर्क पते पर उपलब्ध नहीं है। कहीं से भी जोड़ी बनाने के लिए अपना निजी नेटवर्क चालू करें या इस डिवाइस को अपने घर के नेटवर्क से जोड़ें।

journal.cli.client.network.clients.empty = किसी क्लाइंट को अनुमति नहीं है।

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  पिछली बार देखा गया: { $when }

journal.cli.client.network.device.fingerprint.absent = फ़िंगरप्रिंट { $fingerprint } वाला कोई डिवाइस जोड़ी में नहीं है

journal.cli.client.network.device.label.absent = लेबल { $label } वाला कोई डिवाइस जोड़ी में नहीं है

journal.cli.client.network.device.label.cleared = डिवाइस का लेबल सेट हुआ: (हटा दिया गया)

journal.cli.client.network.device.label.set = डिवाइस का लेबल सेट हुआ: { $label }

journal.cli.client.network.devices.empty = अभी किसी डिवाइस की जोड़ी नहीं बनी है।

journal.cli.client.network.devices.seen = - { $label } · जोड़ने का समय { $added } · पिछली बार देखा गया { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = जोड़ी में शामिल डिवाइस: { $total }

journal.cli.client.network.journal.id = जर्नल ID:     { $id }

journal.cli.client.network.label.options = त्रुटि: { $label } या { $clear } में से कोई एक दें।

journal.cli.client.network.linked.systems.heading = जुड़े सिस्टम:

journal.cli.client.network.listen.state = { $protocol } की स्थिति: (मौजूदा स्थिति के लिए { $convey } पर { $path } क्वेरी करें)

journal.cli.client.network.local.network.open = आपका जर्नल आपके नेटवर्क के डिवाइस के लिए खुला है। उसी नेटवर्क के डिवाइस इससे सीधे जोड़ी बना सकते हैं।

journal.cli.client.network.local.network.this.pc = आपका जर्नल आपके नेटवर्क के डिवाइस के लिए बंद है। इस कंप्यूटर पर { $brand } ऐप अब भी जोड़ी बना सकता है। आपका निजी नेटवर्क चालू होने पर रिले से भी डिवाइस जोड़ी बना सकते हैं।

journal.cli.client.network.local.network.windows.asks = Windows पूछ सकता है कि क्या Journal आपका नेटवर्क इस्तेमाल कर सकता है। मानक खाते में व्यवस्थापक को अनुमति देनी होगी। अगर Windows ने नहीं पूछा और किसी डिवाइस की आपके जर्नल तक पहुँच अब भी नहीं है, तो हो सकता है Windows में पहले चुना गया कोई विकल्प Journal को रोक रहा हो। व्यवस्थापक { $security } में { $firewall } के तहत उसे अनुमति दे सकता है।

journal.cli.client.network.mark.none = शुरुआती सेटअप में आपके जर्नल का निशान तय होने पर उसकी पहचान बनती है।

journal.cli.client.network.mark.unavailable = आपके जर्नल का निशान: अभी उपलब्ध नहीं है

journal.cli.client.network.observer.pause = { $verb } अभी उपलब्ध नहीं है।

journal.cli.client.network.operation = ऑपरेशन: { $phase }

journal.cli.client.network.option.float = त्रुटि: विकल्प के लिए फ़्लोटिंग-पॉइंट मान चाहिए।

journal.cli.client.network.pair.complete = जोड़ी बनाने का अनुरोध पूरा हुआ। डिवाइस `{ $command }` में दिखना चाहिए।

journal.cli.client.network.pair.device = डिवाइस: { $device }

journal.cli.client.network.pair.expired = समय सीमा पार हो गई। जोड़ी बनाने के कोड की मियाद खत्म हुई।

journal.cli.client.network.pair.fingerprint = { $ca } फ़िंगरप्रिंट: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = निशान: { $mark }

journal.cli.client.network.pair.paired = जोड़ी बनी: { $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent } { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }fingerprint: { $fingerprint }

journal.cli.client.network.pair.wait = जुड़े सिस्टम की प्रतीक्षा है…

journal.cli.client.network.portal.approve = मंज़ूरी देने के लिए आगे बढ़ें → { $url }

journal.cli.client.network.posture.direct = कनेक्शन का तरीका: सीधा

journal.cli.client.network.posture.private = कनेक्शन का तरीका: निजी नेटवर्क

journal.cli.client.network.private.enrolled = पंजीकृत: हाँ

journal.cli.client.network.private.link.needs.subscription = आपका निजी नेटवर्क अभी चालू नहीं है। आपकी सहमति सहेजी गई है। सेवा पोर्टल में उसे चालू करने का काम पूरा करें, फिर यहाँ से दोबारा चालू करें:

journal.cli.client.network.private.link.setting.up = आपका निजी नेटवर्क सेट अप हो रहा है…

journal.cli.client.network.private.link.subscribing = आपका निजी नेटवर्क अभी चालू नहीं है। आपकी सहमति सहेजी गई है। एक घंटे के भीतर सेवा पोर्टल में उसे चालू करने का काम पूरा करें। आपका जर्नल अपने आप बदलाव पहचान लेगा:

journal.cli.client.network.private.state.enabled = स्थिति: चालू

journal.cli.client.network.private.state.inconsistent = स्थिति: सुधार की ज़रूरत है

journal.cli.client.network.private.state.not.enabled = स्थिति: चालू नहीं है

journal.cli.client.network.private.state.other = स्थिति: { $state }

journal.cli.client.network.private.state.unknown = स्थिति: मालूम नहीं

journal.cli.client.network.private.unenrolled = पंजीकृत: नहीं

journal.cli.client.network.reach.direct = पहुँच का तरीका: सीधा

journal.cli.client.network.reach.private = पहुँच का तरीका: निजी नेटवर्क

journal.cli.client.network.relay.url = रिले URL: { $url }

journal.cli.client.network.role.invalid = भूमिका अमान्य है। इनमें से एक चाहिए: { $phone }, { $observer }

journal.cli.client.network.status.enrolled = पंजीकृत:      हाँ

journal.cli.client.network.status.network.enabled = निजी नेटवर्क: चालू

journal.cli.client.network.status.network.inconsistent = निजी नेटवर्क: सुधार की ज़रूरत है

journal.cli.client.network.status.network.not.enabled = निजी नेटवर्क: चालू नहीं है

journal.cli.client.network.status.network.other = निजी नेटवर्क: { $state }

journal.cli.client.network.status.network.unknown = निजी नेटवर्क: मालूम नहीं

journal.cli.client.network.status.relay = रिले URL:     { $url }

journal.cli.client.network.status.relay.absent = रिले URL:     कोई नहीं

journal.cli.client.network.status.unenrolled = पंजीकृत:      नहीं

journal.cli.client.network.time.day = { $quantity ->
    [one] { $quantity } दिन पहले
    *[other] { $quantity } दिन पहले
    }

journal.cli.client.network.time.hour = { $quantity ->
    [one] { $quantity } घंटे पहले
    *[other] { $quantity } घंटे पहले
    }

journal.cli.client.network.time.minute = { $quantity ->
    [one] { $quantity } मिनट पहले
    *[other] { $quantity } मिनट पहले
    }

journal.cli.client.network.time.month = { $quantity ->
    [one] { $quantity } महीने पहले
    *[other] { $quantity } महीने पहले
    }

journal.cli.client.network.time.second = { $quantity ->
    [one] { $quantity } सेकंड पहले
    *[other] { $quantity } सेकंड पहले
    }

journal.cli.client.network.time.week = { $quantity ->
    [one] { $quantity } हफ़्ते पहले
    *[other] { $quantity } हफ़्ते पहले
    }

journal.cli.client.network.timeout.integer = त्रुटि: { $flag } के लिए पूर्णांक चाहिए।

journal.cli.client.network.unpaired = जोड़ी हटाई गई।

journal.cli.client.option.required = त्रुटि: विकल्प { $option } ज़रूरी है।

journal.cli.client.option.unknown = त्रुटि: अज्ञात विकल्प { $option }।

journal.cli.client.option.value = त्रुटि: विकल्प { $option } के लिए एक आर्ग्युमेंट चाहिए।

journal.cli.client.port.invalid = { $variable } 1 से 65535 तक का पूर्णांक होना चाहिए।

journal.cli.client.qr.too.large = लिंक टर्मिनल { $qr } कोड के रूप में दिखाने के लिए बहुत लंबा है; ऊपर दिया लिंक कॉपी करें।

journal.cli.client.stdin.read = नेटिव { $brand } का { $input } पढ़ा नहीं जा सका: { $error }

journal.cli.client.transport.timeout = { $method } { $path } ने स्थानीय { $service } की समय सीमा पार की (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } ने स्थानीय { $service } की समय सीमा पार की (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = '{ $name }' ट्रैश में भेजा गया।

journal.cli.client.trash.moved.day = '{ $name }' ट्रैश में भेजा गया। वापस न लाने पर यह { $day } पूरी तरह मिटा दिया जाएगा।

journal.cli.client.trash.moved.failed = '{ $name }' ट्रैश में भेजा गया। इसे अभी पूरी तरह मिटाया नहीं जा सका।

journal.cli.client.trash.moved.failed.day = '{ $name }' ट्रैश में भेजा गया। इसे अभी पूरी तरह मिटाया नहीं जा सका। वापस न लाने पर यह { $day } पूरी तरह मिटा दिया जाएगा।

journal.cli.importer.arg.archive.conflict.commands = अपरिचित आर्ग्युमेंट: ऑडियो आर्काइव के कमांड आपस में टकराते हैं

journal.cli.importer.arg.archive.conflict.flags = अपरिचित आर्ग्युमेंट: ऑडियो आर्काइव के फ़्लैग आपस में टकराते हैं

journal.cli.importer.arg.archive.identity.scope = --archive-identity सिर्फ़ --audio-archive के साथ मान्य है

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity में SHA-256 पहचान होनी चाहिए

journal.cli.importer.arg.error = solstone journal importer: त्रुटि: { $detail }

journal.cli.importer.arg.expected.one = आर्ग्युमेंट { $argument }: एक मान चाहिए

journal.cli.importer.arg.facet.scope = --facet सिर्फ़ एक ऑडियो या टेक्स्ट फ़ाइल या शरीर के डेटा के इंपोर्ट के लिए मान्य है

journal.cli.importer.arg.invalid.int = आर्ग्युमेंट { $flag }: अमान्य पूर्णांक मान: '{ $value }'

journal.cli.importer.arg.media.required = ये आर्ग्युमेंट ज़रूरी हैं: media

journal.cli.importer.arg.offset.limit.scope = अपरिचित आर्ग्युमेंट: --offset/--limit सिर्फ़ --audio-archive-members के साथ मान्य हैं

journal.cli.importer.arg.resume.scope = अपरिचित आर्ग्युमेंट: --resume सिर्फ़ --audio-archive के साथ मान्य है

journal.cli.importer.arg.source.zone.scope = अपरिचित आर्ग्युमेंट: --source-zone सिर्फ़ --audio-archive के साथ मान्य है

journal.cli.importer.arg.unrecognized = अपरिचित आर्ग्युमेंट: { $arguments }

journal.cli.importer.arg.usage = इस्तेमाल: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = आर्काइव { $run_id }: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.changed = प्रीव्यू के बाद आर्काइव बदल गया है। फिर से प्रीव्यू देखें।

journal.cli.importer.audio.archive.complete.line2 = { $tiles } में { $parts } सहेजे गए। प्रोसेसिंग बाकी: { $pending }, प्रोसेस हो चुके: { $processed }, अनुपलब्ध: { $unavailable }, अस्वीकृत: { $rejected }

journal.cli.importer.audio.archive.dry.run.resume = स्वीकार किया गया काम देखने के लिए --audio-archive-status चलाएँ

journal.cli.importer.audio.archive.failed = ऑडियो आर्काइव का काम विफल रहा: { $error }

journal.cli.importer.audio.archive.folder.needs.zone = फ़ोल्डर के लिए --source-zone ज़रूरी है

journal.cli.importer.audio.archive.left.out.header = शामिल नहीं हैं:

journal.cli.importer.audio.archive.left.out.inline = शामिल नहीं हैं: { $counts }

journal.cli.importer.audio.archive.members.failed = ऑडियो आर्काइव में शामिल फ़ाइलें नहीं मिल सकीं: { $error }

journal.cli.importer.audio.archive.members.summary = ऑडियो आर्काइव में शामिल फ़ाइलें: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = ऑडियो आर्काइव का प्रीव्यू: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.progress.saved = { $total } में से { $saved } सहेजे गए ({ $tiles })

journal.cli.importer.audio.archive.span.line = समयावधि: { $span }

journal.cli.importer.audio.archive.span.none = कोई नहीं

journal.cli.importer.audio.archive.span.range = { $first } से { $last } तक

journal.cli.importer.audio.archive.status.failed = ऑडियो आर्काइव की स्थिति नहीं मिल सकी: { $error }

journal.cli.importer.audio.archive.status.summary = ऑडियो आर्काइव की स्थिति: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = प्रीव्यू के बाद समय क्षेत्र बदल गया है। फिर से प्रीव्यू देखें।

journal.cli.importer.audio.complete = सामान्य ऑडियो इंपोर्ट पूरा हुआ: { $outcome }

journal.cli.importer.audio.dropped.notice = इस रिकॉर्डिंग का कुछ हिस्सा इंपोर्ट नहीं हो सका: रिकॉर्डिंग में { $ranges } पर। बाकी हिस्से आपके जर्नल में हैं। फ़ाइल दोबारा इंपोर्ट करने पर वे फिर जुड़ जाएँगे।

journal.cli.importer.audio.dropped.range = { $start } से { $end } तक

journal.cli.importer.audio.failed = ऑडियो इंपोर्ट विफल रहा: { $error }

journal.cli.importer.audio.manifest.failed = ऑडियो इंपोर्ट आपके जर्नल में सहेजा गया, लेकिन फ़ाइल पर इंपोर्ट होने का निशान नहीं लग सका। इसे दोबारा इंपोर्ट करने पर यह फिर जुड़ जाएगी: { $error }

journal.cli.importer.audio.processing.failed = इंपोर्ट किए गए ऑडियो की प्रोसेसिंग विफल रही: { $segments }

journal.cli.importer.audio.processing.stalled = इंपोर्टर ने प्रतीक्षा बंद कर दी, लेकिन इंपोर्ट किए गए ऑडियो की प्रोसेसिंग अब भी जारी है: { $segments }

journal.cli.importer.audio.runtime.failed = ऑडियो इंपोर्ट के रनटाइम में त्रुटि: { $error }

journal.cli.importer.backends.header = सिंक के लिए समर्थित बैकएंड:

journal.cli.importer.blog.by = लेखक: { $value }

journal.cli.importer.blog.choose = चुनें…

journal.cli.importer.blog.clock = घड़ियाँ पीछे हो जाने पर, इन प्रविष्टियों के लिए उस समय की कौन-सी बार इस्तेमाल करें?

journal.cli.importer.blog.comments = लेखकों के साथ टिप्पणियाँ शामिल करें

journal.cli.importer.blog.conflict = क्या { $value } का यह रूप भी अपने जर्नल में जोड़ना है?

journal.cli.importer.blog.current.mood = दर्ज मूड: { $value }

journal.cli.importer.blog.current.music = संगीत: { $value }

journal.cli.importer.blog.description = किसी पुराने ब्लॉग की पोस्ट और टिप्पणियाँ अपने जर्नल में लाएँ

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = पहली बार

journal.cli.importer.blog.future = भविष्य की तारीख वाली प्रविष्टियाँ

journal.cli.importer.blog.kept = आपके जर्नल ने आपके ब्लॉग एक्सपोर्ट की एक प्रति रख ली

journal.cli.importer.blog.later = दूसरी बार

journal.cli.importer.blog.links = लिंक के रूप में रखे गए मीडिया संदर्भ: { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = बिना उपयोगी तारीख वाली प्रविष्टियाँ

journal.cli.importer.blog.missingid = बिना ID वाली प्रविष्टियाँ

journal.cli.importer.blog.name = इस ब्लॉग का नाम (इसके अन्य एक्सपोर्ट के लिए यही नाम इस्तेमाल करें)

journal.cli.importer.blog.no = नहीं

journal.cli.importer.blog.on = पोस्ट { $value } पर जवाब

journal.cli.importer.blog.originals = जुड़े मीडिया की प्रतियाँ रखें

journal.cli.importer.blog.orphans = इस एक्सपोर्ट में बिना मेल खाने वाली पोस्ट के जवाब: { $value }

journal.cli.importer.blog.other = कोई दूसरी ब्लॉग साइट

journal.cli.importer.blog.partial = ऊपर सूचीबद्ध आइटमों के बिना आगे बढ़ें?

journal.cli.importer.blog.platform = यह ब्लॉग कहाँ से आया?

journal.cli.importer.blog.reply = जवाब

journal.cli.importer.blog.revised = इस प्रविष्टि का एक और रूप

journal.cli.importer.blog.revision = यह रूप जोड़ें

journal.cli.importer.blog.skip = यह रूप छोड़ें

journal.cli.importer.blog.skipped = छोड़ी गई प्रविष्टियाँ: { $value }

journal.cli.importer.blog.undated = जवाब की तारीख मालूम नहीं, जवाब पोस्ट की तारीख पर दिख रहा है

journal.cli.importer.blog.unplacedmedia = बिना मेल खाने वाली पोस्ट का मीडिया

journal.cli.importer.blog.untitled = बिना शीर्षक वाली पोस्ट

journal.cli.importer.blog.yes = हाँ

journal.cli.importer.blog.zone = ब्लॉग ने जो समय क्षेत्र इस्तेमाल किया

journal.cli.importer.body.apple.already.ran = यह इंपोर्ट पहले ही चल चुका है, इसलिए कोई डेटा नहीं लिया गया। Apple Health कार्ड से नया इंपोर्ट शुरू करें।

journal.cli.importer.body.apple.card.only = --import-id सिर्फ़ Apple Health एक्सपोर्ट को उसके कार्ड से सहेजने के लिए है, इसलिए कोई डेटा नहीं लिया गया।

journal.cli.importer.body.apple.preview.intro = यह Apple Health का एक्सपोर्ट लगता है। इसे सहेजने पर { $head } और { $tail } पढ़े जाते हैं।

journal.cli.importer.body.apple.preview.moves = { $quantity ->
    [one] हाँ चुनने पर किसी दूसरे पहलू में पहले से शामिल ज़्यादा से ज़्यादा { $count } आइटम वहाँ से हटकर यहाँ आ सकता है।
    *[other] हाँ चुनने पर किसी दूसरे पहलू में पहले से शामिल ज़्यादा से ज़्यादा { $count } आइटम वहाँ से हटकर यहाँ आ सकते हैं।
    }

journal.cli.importer.body.apple.preview.span = इसमें { $first } से { $last } तक का डेटा है: { $workouts }, नींद के चरणों से तैयार { $nights }, { $mindful }, { $readings }, { $daily } और { $logged }।

journal.cli.importer.body.apple.reads.daily = कदम और दूरी जैसे रोज़ के कुल आँकड़े

journal.cli.importer.body.apple.reads.logged = खानपान और लक्षण जैसी दर्ज प्रविष्टियाँ

journal.cli.importer.body.apple.reads.mindful = ध्यान में बिताया समय

journal.cli.importer.body.apple.reads.readings = हृदय गति और दूसरी रीडिंग

journal.cli.importer.body.apple.reads.sleep = नींद

journal.cli.importer.body.apple.reads.workouts = कसरतें

journal.cli.importer.body.apple.unknown.import = --import-id किसी इंपोर्ट की पहचान नहीं देता, इसलिए कोई डेटा नहीं लिया गया।

journal.cli.importer.body.apple.whole = Apple Health इंपोर्ट हमेशा पूरा एक्सपोर्ट पढ़ता है, इसलिए इसमें --date-from, --date-to या --force नहीं दे सकते। कुछ भी सहेजा नहीं गया। इनके बिना फिर चलाएँ।

journal.cli.importer.body.apple.wrong.export = उस इंपोर्ट में यह एक्सपोर्ट नहीं है, इसलिए कोई डेटा नहीं लिया गया।

journal.cli.importer.body.days.hidden = { $quantity ->
    [one] आर्काइव में { $count } दिन का शरीर का डेटा छिपा था, इसलिए वह इस जर्नल में भी छिपा है।
    *[other] आर्काइव में { $count } दिनों का शरीर का डेटा छिपा था, इसलिए वह इस जर्नल में भी छिपा है।
    }

journal.cli.importer.body.facet.ask.existing = आपकी कसरतें, नींद और शरीर का दूसरा डेटा आपके बताए पहलू { $facet } में रखें?

journal.cli.importer.body.facet.ask.make.body = आपकी कसरतों, नींद और शरीर के दूसरे डेटा के लिए शरीर का पहलू बनाएँ?

journal.cli.importer.body.facet.ask.unmute = शरीर का आपका पहलू म्यूट है। उसे अपनी कसरतों, नींद और शरीर के दूसरे डेटा के लिए फिर चालू करें?

journal.cli.importer.body.facet.moves.body = { $quantity ->
    [one] हाँ चुनने पर गतिविधियाँ व्यू पर पहले से शामिल ज़्यादा से ज़्यादा { $count } रिकॉर्ड { $from } से हटकर यहाँ आ सकता है।
   *[other] हाँ चुनने पर गतिविधियाँ व्यू पर पहले से शामिल ज़्यादा से ज़्यादा { $count } रिकॉर्ड { $from } से हटकर यहाँ आ सकते हैं।
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
    [one] हाँ चुनने पर पहले से दर्ज { $count } कसरत { $from } से हटकर यहाँ आ जाएगी।
    *[other] हाँ चुनने पर पहले से दर्ज { $count } कसरतें { $from } से हटकर यहाँ आ जाएँगी।
    }

journal.cli.importer.body.facet.no.means.body = नहीं चुनने पर नई कसरतें और नींद गतिविधियाँ व्यू पर नहीं दिखेंगी, और सिर्फ़ कुछ पहलुओं तक सीमित एजेंट उन्हें नहीं देख पाएँगे। खोज और शरीर व्यू में वे फिर भी दिखती हैं।

journal.cli.importer.body.facet.no.means.strava = नहीं चुनने पर नई कसरतें गतिविधियाँ व्यू पर नहीं दिखेंगी, उनसे किसी व्यक्ति या चीज़ की पहचान नहीं होगी, और सिर्फ़ कुछ पहलुओं तक सीमित एजेंट उन्हें नहीं देख पाएँगे। खोज और शरीर व्यू में वे फिर भी दिखती हैं।

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = आपका जवाब सहेजा नहीं जा सका: { $error }

journal.cli.importer.body.oura.bad.date = { $flag } को 2026-01-31 जैसी तारीख चाहिए। { $text } ऐसी तारीख नहीं है। कुछ भी नहीं पढ़ा गया।

journal.cli.importer.body.oura.date.to.needs.from = --date-to के साथ --date-from भी चाहिए। कुछ भी नहीं पढ़ा गया।

journal.cli.importer.body.oura.range.future = यह अवधि आज के बाद तक जाती है। वहाँ Oura में अभी कुछ नहीं है। कुछ भी नहीं पढ़ा गया।

journal.cli.importer.body.oura.window.conflict = --window-days या तारीखें इस्तेमाल करें, दोनों नहीं। कुछ भी नहीं पढ़ा गया।

journal.cli.importer.body.oura.window.zero = --window-days के लिए कम से कम एक दिन चाहिए। कुछ भी नहीं पढ़ा गया।

journal.cli.importer.body.zones.hours = { $quantity ->
    [one] { $source } का { $count } घंटे का डेटा गलत समय पर दिख सकता है। यह उस समय क्षेत्र से अलग समय क्षेत्र में सहेजा गया था जो इस जर्नल में { $source } के लिए दर्ज है।
    *[other] { $source } का { $count } घंटे का डेटा गलत समय पर दिख सकता है। यह उस समय क्षेत्र से अलग समय क्षेत्र में सहेजा गया था जो इस जर्नल में { $source } के लिए दर्ज है।
    }

journal.cli.importer.body.zones.under.hour = { $source } का एक घंटे से कम का डेटा गलत समय पर दिख सकता है। यह उस समय क्षेत्र से अलग समय क्षेत्र में सहेजा गया था जो इस जर्नल में { $source } के लिए दर्ज है।

journal.cli.importer.connect.available = कनेक्ट किए जा सकने वाले बैकएंड: oura, plaud

journal.cli.importer.connect.oura.both.required = Oura के लिए क्लाइंट ID और क्लाइंट सीक्रेट दोनों चाहिए, इसलिए कुछ भी सहेजा नहीं गया।

journal.cli.importer.connect.oura.done = Oura कनेक्ट है। कनेक्शन इस जर्नल की सेटिंग में सहेजा गया है।

journal.cli.importer.connect.oura.scopes = माँगी गई अनुमतियाँ: { $scopes }

journal.cli.importer.connect.unknown.backend = कनेक्ट करने के लिए अज्ञात बैकएंड: { $backend }

journal.cli.importer.count.attendee = { $quantity ->
    [one] { $count } अलग उपस्थित व्यक्ति
    *[other] { $count } अलग उपस्थित व्यक्ति
    }

journal.cli.importer.count.calendar.event = { $quantity ->
    [one] { $count } कैलेंडर इवेंट
    *[other] { $count } कैलेंडर इवेंट
    }

journal.cli.importer.count.conversation = { $quantity ->
    [one] { $count } बातचीत
    *[other] { $count } बातचीत
    }

journal.cli.importer.count.daily.total = { $quantity ->
    [one] { $count } दिन का कुल आँकड़ा
    *[other] { $count } दिनों के कुल आँकड़े
    }

journal.cli.importer.count.day = { $quantity ->
    [one] { $count } दिन
    *[other] { $count } दिन
    }

journal.cli.importer.count.entity = { $quantity ->
    [one] { $count } पहचानी गई इकाई
    *[other] { $count } पहचानी गई इकाइयाँ
    }

journal.cli.importer.count.event = { $quantity ->
    [one] { $count } इवेंट
    *[other] { $count } इवेंट
    }

journal.cli.importer.count.facet = { $quantity ->
    [one] { $count } पहलू
    *[other] { $count } पहलू
    }

journal.cli.importer.count.logged.entry = { $quantity ->
    [one] { $count } दर्ज प्रविष्टि
    *[other] { $count } दर्ज प्रविष्टियाँ
    }

journal.cli.importer.count.member = { $quantity ->
    [one] { $count } शामिल फ़ाइल
    *[other] { $count } शामिल फ़ाइलें
    }

journal.cli.importer.count.message = { $quantity ->
    [one] { $count } संदेश
    *[other] { $count } संदेश
    }

journal.cli.importer.count.mindful.session = { $quantity ->
    [one] { $count } ध्यान का सत्र
    *[other] { $count } ध्यान के सत्र
    }

journal.cli.importer.count.night = { $quantity ->
    [one] { $count } रात
    *[other] { $count } रातें
    }

journal.cli.importer.count.part = { $quantity ->
    [one] { $count } हिस्सा
    *[other] { $count } हिस्से
    }

journal.cli.importer.count.pdf.document = { $quantity ->
    [one] { $count } दस्तावेज़
    *[other] { $count } दस्तावेज़
    }

journal.cli.importer.count.reading = { $quantity ->
    [one] { $count } रीडिंग
    *[other] { $count } रीडिंग
    }

journal.cli.importer.count.recording = { $quantity ->
    [one] { $count } रिकॉर्डिंग
    *[other] { $count } रिकॉर्डिंग
    }

journal.cli.importer.count.segment = { $quantity ->
    [one] { $count } खंड
    *[other] { $count } खंड
    }

journal.cli.importer.count.source.byte = { $quantity ->
    [one] { $count } मूल बाइट
    *[other] { $count } मूल बाइट
    }

journal.cli.importer.count.tile = { $quantity ->
    [one] { $count } टाइल
    *[other] { $count } टाइलें
    }

journal.cli.importer.count.total.page = { $quantity ->
    [one] { $count } कुल पेज
    *[other] { $count } कुल पेज
    }

journal.cli.importer.count.warning = { $quantity ->
    [one] { $count } चेतावनी
    *[other] { $count } चेतावनियाँ
    }

journal.cli.importer.count.workout = { $quantity ->
    [one] { $count } कसरत
    *[other] { $count } कसरतें
    }

journal.cli.importer.desktop.exe.no.parent = मौजूदा एग्ज़ीक्यूटेबल की कोई मूल डायरेक्टरी नहीं है

journal.cli.importer.desktop.missing.sibling = उसी फ़ोल्डर में एग्ज़ीक्यूटेबल { $path } नहीं मिला

journal.cli.importer.embedded.body.refusal = कंप्यूटर पर चल रहा जर्नल Apple Health एक्सपोर्ट और Oura का डेटा लेता है। इसलिए यहाँ कुछ नहीं लिया गया।

journal.cli.importer.error.apple.inspect = Apple Health एक्सपोर्ट की जाँच नहीं हो सकी। मान्य एक्सपोर्ट के साथ फिर कोशिश करें।

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" आपके म्यूट न किए गए पहलुओं में नहीं है, इसलिए कुछ इंपोर्ट नहीं हुआ। आपके म्यूट न किए गए पहलू: { $enabled }

journal.cli.importer.error.facet.scope = --facet सिर्फ़ ऑडियो फ़ाइल, सादे टेक्स्ट की फ़ाइल या शरीर के डेटा के इंपोर्ट पर लागू होता है। कुछ भी इंपोर्ट नहीं हुआ। इसके बिना फिर इंपोर्ट करें।

journal.cli.importer.error.facets.unreadable = आपके पहलू नहीं पढ़े जा सके, इसलिए कुछ भी इंपोर्ट नहीं हुआ: { $error }

journal.cli.importer.error.no.facet.conflict = आर्ग्युमेंट --no-facet: आर्ग्युमेंट --facet के साथ इस्तेमाल नहीं कर सकते

journal.cli.importer.error.no.facet.scope = --no-facet सिर्फ़ शरीर के डेटा के इंपोर्ट पर लागू होता है। कुछ भी इंपोर्ट नहीं हुआ। इसके बिना फिर इंपोर्ट करें।

journal.cli.importer.error.preview.failed = इंपोर्ट का प्रीव्यू नहीं दिखाया जा सका: { $error }

journal.cli.importer.error.stopped = इंपोर्ट रुक गया

journal.cli.importer.error.timestamp.format = टाइमस्टैम्प YYYYMMDD_HHMMSS फ़ॉर्मैट में होना चाहिए

journal.cli.importer.error.timestamp.format.offset = टाइमस्टैम्प YYYYMMDD_HHMMSS होना चाहिए या ऑफ़सेट वाली तारीख और समय, जैसे 2025-11-02T01:30:00-07:00

journal.cli.importer.error.unknown.source = इंपोर्टर का अज्ञात डेटा स्रोत: { $source }

journal.cli.importer.error.zone.changed.preview = प्रीव्यू के बाद समय क्षेत्र बदल गया है। इंपोर्ट से पहले दोबारा प्रीव्यू देखें।

journal.cli.importer.facebook.added = जोड़े गए आइटम: { $value }

journal.cli.importer.facebook.album = Facebook पर जोड़ी गई तस्वीरें

journal.cli.importer.facebook.albumpicturesadded = शामिल की गई तस्वीरें, जो सिर्फ़ आपके एल्बम में हैं (हर तस्वीर उसी तारीख़ के साथ दर्ज की गई जिस दिन उसे Facebook पर जोड़ा गया था): { $value }

journal.cli.importer.facebook.albumpicturesleft = आपके एल्बम की वे तस्वीरें जो छोड़ दी गईं क्योंकि आपका जर्नल पता नहीं लगा सका कि उनमें से कौन-सी आपकी पोस्ट में भी हैं: { $value }

journal.cli.importer.facebook.already = पहले ही लाए जा चुके आइटम: { $value }

journal.cli.importer.facebook.archived = आर्काइव की गई Facebook पोस्ट

journal.cli.importer.facebook.chatpicturesadded = आपकी चैट के साथ शामिल तस्वीरें: { $value }

journal.cli.importer.facebook.chatpicturesheld = चैट की तस्वीरें जो नहीं जोड़ी गईं, क्योंकि वे या उनके संदेश पहले ही लाए जा चुके हैं: { $value }

journal.cli.importer.facebook.chatpicturesleft = चैट की तस्वीरें जो छोड़ दी गईं, क्योंकि आपका जर्नल पक्का नहीं बता सकता कि वे किस चैट या संदेश की हैं: { $value }

journal.cli.importer.facebook.chatpicturesover = छोड़ी गई तस्वीरें, क्योंकि किसी चैट के पाँच मिनट से केवल 20 ही लाई जा सकती हैं: { $value }

journal.cli.importer.facebook.chats = Messenger चैट, जो नहीं लाई गईं: { $value }

journal.cli.importer.facebook.comment = Facebook टिप्पणी

journal.cli.importer.facebook.dated = आपकी दी हुई तारीख: { $value }

journal.cli.importer.facebook.description = Facebook एक्सपोर्ट से अपनी पोस्ट, टिप्पणियाँ, इवेंट और Messenger चैट लाएँ

journal.cli.importer.facebook.edited = पहली बार लाने के बाद संपादित किए गए, जैसे थे वैसे ही रखे गए: { $value }

journal.cli.importer.facebook.event = Facebook इवेंट

journal.cli.importer.facebook.friend = नए Facebook दोस्त

journal.cli.importer.facebook.going = आपने बताया था कि आप जाएँगे

journal.cli.importer.facebook.group = ग्रुप: { $value }

journal.cli.importer.facebook.groupcomment = Facebook ग्रुप टिप्पणी

journal.cli.importer.facebook.groupjoin = Facebook ग्रुप से जुड़े

journal.cli.importer.facebook.grouppost = Facebook ग्रुप पोस्ट

journal.cli.importer.facebook.held = क्या यह चैट आप पहले ही ला चुके हैं, या यह इस एक्सपोर्ट की कोई दूसरी चैट है? { $value }

journal.cli.importer.facebook.heldchoose = जवाब नहीं दिया, इसे बाहर रखें

journal.cli.importer.facebook.heldlater = और चैट जिनके बारे में पूछना है, अभी बाहर रखी गईं: { $value }. जवाब देने के लिए इस एक्सपोर्ट को फिर से इंपोर्ट करें।

journal.cli.importer.facebook.heldseparate = नहीं, अलग चैट

journal.cli.importer.facebook.heldthat = हाँ, वही चैट: { $value }

journal.cli.importer.facebook.heldwaiting = आपके जवाब देने तक बाहर रखी गई चैट: { $value }

journal.cli.importer.facebook.hosted = आपने यह इवेंट होस्ट किया

journal.cli.importer.facebook.html = यह एक्सपोर्ट HTML फ़ॉर्मैट में है। अपनी जानकारी फिर से एक्सपोर्ट करें और फ़ॉर्मैट में JSON चुनें।

journal.cli.importer.facebook.inalbum = एल्बम: { $value }

journal.cli.importer.facebook.media = तस्वीरें, वीडियो और ऑडियो फ़ाइलें, जो नहीं लाई गईं: { $value }

journal.cli.importer.facebook.mediaonly = इस ZIP में सिर्फ़ तस्वीरें और वीडियो हैं। इंपोर्ट व्यू पर पहले वह ZIP चुनें जिसमें आपकी पोस्ट या चैट हैं। फिर इंपोर्ट शुरू करने से पहले उसमें तस्वीरों और वीडियो वाला यह ZIP जोड़ें।

journal.cli.importer.facebook.messages = जोड़े जाने वाले संदेश: { $value }

journal.cli.importer.facebook.messagesadded = जोड़े गए संदेश: { $value }

journal.cli.importer.facebook.messagesalready = पहले ही लाए जा चुके संदेश: { $value }

journal.cli.importer.facebook.messagesedited = पहली बार लाने के बाद संपादित किए गए संदेश, जैसे थे वैसे ही रखे गए: { $value }

journal.cli.importer.facebook.messagesundated = उपयोगी तारीख न होने से बाहर रखे गए संदेश: { $value }

journal.cli.importer.facebook.newchats = जोड़ने लायक संदेशों वाली Messenger चैट: { $value }

journal.cli.importer.facebook.nothing = इस एक्सपोर्ट में लाने के लिए कोई पोस्ट, टिप्पणी, इवेंट या चैट नहीं है।

journal.cli.importer.facebook.notyours = जिन चैट में आपने कभी नहीं लिखा, बाहर रखी गईं: { $value }

journal.cli.importer.facebook.otherpage = किसी दूसरे पेज या प्रोफ़ाइल पर Facebook पोस्ट

journal.cli.importer.facebook.otherpeople = आपकी टाइमलाइन पर दूसरे लोगों की लिखी पोस्ट, बाहर रखी गईं: { $value }

journal.cli.importer.facebook.partial = जो फ़ाइलें पढ़ी नहीं जा सकीं, उनके बिना आगे बढ़ें

journal.cli.importer.facebook.picturechoice = आपकी पोस्ट और एल्बम की तस्वीरें

journal.cli.importer.facebook.picturechoicechats = इस एक्सपोर्ट की तस्वीरें

journal.cli.importer.facebook.pictures = तस्वीरें और वीडियो, जो नहीं लाए गए: { $value }

journal.cli.importer.facebook.picturesadded = आपकी पोस्ट के साथ शामिल तस्वीरें: { $value }

journal.cli.importer.facebook.pictureselsewhere = ऐसी तस्वीरें जो नहीं मिलीं, लेकिन इस एक्सपोर्ट की किसी दूसरी ZIP में हो सकती हैं: { $value }

journal.cli.importer.facebook.picturesheld = तस्वीरें, जो नहीं जोड़ी गईं क्योंकि उनकी पोस्ट पहले लाई जा चुकी थीं: { $value }

journal.cli.importer.facebook.picturesinchats = अपनी पोस्ट और एल्बम के साथ-साथ उन चैट से भी तस्वीरों की छोटी कॉपी लाएँ जिन्हें आप इंपोर्ट कर रहे हैं

journal.cli.importer.facebook.picturesmissing = न मिलने की वजह से छोड़ी गई तस्वीरें: { $value }

journal.cli.importer.facebook.picturesnone = इन्हें छोड़ दें

journal.cli.importer.facebook.picturesnoroom = आपका जर्नल जिस कंप्यूटर पर चलता है, उसमें इन तस्वीरों के लिए जगह कम है। जगह खाली करें या तस्वीरें छोड़ दें।

journal.cli.importer.facebook.picturesonposts = अपनी पोस्ट और एल्बम की तस्वीरों की छोटी कॉपी लाएँ

journal.cli.importer.facebook.picturesover = छोड़ी गई तस्वीरें, क्योंकि पाँच मिनट की पोस्ट से सिर्फ़ 20 लाई जा सकती हैं: { $value }

journal.cli.importer.facebook.picturesposts = छोटी कॉपी लाएँ

journal.cli.importer.facebook.picturesunusable = छोड़ी गई तस्वीरें, क्योंकि वे बहुत बड़ी, ऐनिमेटेड या पढ़ी न जा सकने वाली हैं: { $value }

journal.cli.importer.facebook.place = जगह: { $value }

journal.cli.importer.facebook.post = Facebook पोस्ट

journal.cli.importer.facebook.reach = Messenger चैट कितने पीछे तक लानी हैं

journal.cli.importer.facebook.reachall = सब कुछ

journal.cli.importer.facebook.reachchoose = चुनें कि कितने पीछे तक

journal.cli.importer.facebook.reachfive = पिछले 5 साल

journal.cli.importer.facebook.reachnone = चैट न लाएँ

journal.cli.importer.facebook.reachone = पिछला एक साल

journal.cli.importer.facebook.reachthree = पिछले 3 साल

journal.cli.importer.facebook.reaction = Facebook रिएक्शन

journal.cli.importer.facebook.reel = Facebook रील

journal.cli.importer.facebook.several = इस ZIP में एक से ज़्यादा Facebook एक्सपोर्ट हैं। हर एक्सपोर्ट को उसकी अलग ZIP के रूप में इंपोर्ट करें।

journal.cli.importer.facebook.small = रिएक्शन, नए दोस्त और वे ग्रुप शामिल करें जिनसे आप जुड़े

journal.cli.importer.facebook.smallfound = रिएक्शन, नए दोस्त और जिन ग्रुप से जुड़े, बाहर रखे गए: { $value }

journal.cli.importer.facebook.span = इस एक्सपोर्ट की तारीखें: { $value }

journal.cli.importer.facebook.story = Facebook स्टोरी

journal.cli.importer.facebook.trash = आपके Facebook ट्रैश की पोस्ट, बाहर रखी गईं: { $value }

journal.cli.importer.facebook.twoyou = बाहर रखी गई चैट, क्योंकि इसमें दो लोगों का नाम आपके नाम जैसा है: { $value }

journal.cli.importer.facebook.undated = उपयोगी तारीख न होने से बाहर रखे गए आइटम: { $value }

journal.cli.importer.facebook.unnamed = बिना नाम की चैट

journal.cli.importer.facebook.unreadable = ये फ़ाइलें पढ़ी नहीं जा सकीं: { $value }

journal.cli.importer.facebook.unrecognized = बाहर रखे गए आइटम, क्योंकि जर्नल इन्हें अभी पढ़ नहीं सकता: { $value }

journal.cli.importer.facebook.unsent = वापस लिए गए संदेश, बाहर रखे गए: { $value }

journal.cli.importer.facebook.upcoming = बाहर रखे गए इवेंट जो अभी हुए नहीं हैं: { $value }। इन्हें जोड़ने के लिए बाद का एक्सपोर्ट इंपोर्ट करें।

journal.cli.importer.facebook.who = इन चैट में आपका नाम कौन सा है?

journal.cli.importer.facebook.whochoose = अपना नाम चुनें

journal.cli.importer.facebook.whosure = { $value } (हर चैट में)

journal.cli.importer.facebook.with = टैग किए गए: { $value }

journal.cli.importer.facebook.wordless = बिना शब्दों वाले संदेश, जैसे तस्वीरें और स्टिकर, बाहर रखे गए: { $value }

journal.cli.importer.facebook.yourname = इन चैट में आपका नाम: { $value }

journal.cli.importer.force.day.notice = सूचना: इस फ़ाइल की तारीख { $fresh } है। पहले के इंपोर्ट ने { $stored } इस्तेमाल किया था। यह --force इंपोर्ट { $planned } इस्तेमाल करेगा। मौजूदा खंड अपनी जगह रहेंगे।

journal.cli.importer.force.pdf.day.notice = सूचना: इस फ़ाइल के नाम में तारीख { $fresh } है। पहले के इंपोर्ट ने { $stored } इस्तेमाल किया था। PDF की अपनी तारीखों से दूसरा दिन चुना जा सकता है। तारीख सेट करने के लिए --timestamp चुनें। मौजूदा खंड अपनी जगह रहेंगे।

journal.cli.importer.generic.text.complete = सामान्य टेक्स्ट इंपोर्ट पूरा हुआ: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = इस फ़ाइल में बोलने की बारियों के समय नहीं मिले। यह इंपोर्ट के शुरुआती समय पर एक खंड के रूप में सहेजी गई, हर पंक्ति जैसी लिखी थी वैसी ही।

journal.cli.importer.generic.text.untimed.line2 = अगर आपकी बातचीत के टेक्स्ट में समय ऐसे तरीके से दर्ज है जिसे जर्नल अभी नहीं पढ़ता, तो उसे जोड़ने का अनुरोध करें: { $url }

journal.cli.importer.help.opt.archive.members = { $indent }ऑडियो आर्काइव की प्रोसेसिंग में शामिल फ़ाइलें दिखाएँ (--offset और --limit के साथ इस्तेमाल करें)

journal.cli.importer.help.opt.archive.status = { $indent }ऑडियो आर्काइव की प्रोसेसिंग की संक्षिप्त स्थिति दिखाएँ

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  Ogg Opus रिकॉर्डिंग का फ़ोल्डर या JSON मैनिफ़ेस्ट इंपोर्ट करें

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }फ़ोल्डर के लिए Limitless के फ़ाइल नाम और --source-zone ज़रूरी हैं।

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }मैनिफ़ेस्ट: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }या शामिल फ़ाइल का समय बताने के लिए local_civil और source_zone इस्तेमाल करें।

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }पाथ निरपेक्ष हैं या मैनिफ़ेस्ट के सापेक्ष हैं।

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }मैनिफ़ेस्ट में दिए समय को फ़ाइल नामों से प्राथमिकता मिलती है।

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }एक स्ट्रीम वाला मोनो या स्टीरियो Ogg Opus समर्थित है। दूसरे कंटेनर शामिल नहीं होते।

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }सहेजने से पहले आकार दिखाता है। --dry-run कुछ नहीं सहेजता।

journal.cli.importer.help.opt.auto = { $indent }--auto                पहचाने गए टाइमस्टैम्प का इस्तेमाल करें

journal.cli.importer.help.opt.backends = { $indent }--backends            सिंक वाले इंपोर्टर बैकएंड की सूची दिखाएँ

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   संवेदनशील शरीर का डेटा सहेजने की अनुमति इस इंपोर्ट को दें

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            डीबग लॉग चालू करें

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  फ़ाइल से तारीख न पढ़ पाने पर उसे छोड़ दें (एग्ज़िट कोड 0),

journal.cli.importer.help.opt.deterministic.line2 = { $indent }ताकि काम विफल न हो

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             जर्नल में लिखे बिना देखें कि क्या इंपोर्ट होगा

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         इस ऑडियो या टेक्स्ट फ़ाइल या शरीर के डेटा के इंपोर्ट को FACET में रखें।

journal.cli.importer.help.opt.facet.line2 = { $indent }जर्नल को पहलू चुनने देने की जगह अपना कोई म्यूट न किया गया पहलू चुनें

journal.cli.importer.help.opt.facet.line3 = { $indent }(शरीर के डेटा के इंपोर्ट के लिए: पिछली बार चुना गया पहलू, या कोई नहीं)

journal.cli.importer.help.opt.force = { $indent }--force               फिर इंपोर्ट करें। रिकॉर्डिंग के पुराने खंड बने रहते हैं, इसलिए वह दो बार रखी जाती है। शरीर के डेटा स्रोतों का अलग इंपोर्ट बनता है।

journal.cli.importer.help.opt.help = { $indent }-h, --help            यह सहायता दिखाकर बंद करें

journal.cli.importer.help.opt.json.line1 = { $indent }--json                नतीजे JSON के रूप में दिखाएँ। आर्काइव सहेजते समय प्रगति के ऑब्जेक्ट

journal.cli.importer.help.opt.json.line2 = { $indent }और एक अंतिम नतीजा निकलता है, हर पंक्ति पर एक JSON ऑब्जेक्ट।

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         सूची में शामिल फ़ाइलों की अधिकतम संख्या (डिफ़ॉल्ट 100, अधिकतम 1000)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      उपलब्ध फ़ाइल इंपोर्टर की सूची दिखाएँ

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            शरीर के डेटा के इस इंपोर्ट को किसी पहलू में न रखें,

journal.cli.importer.help.opt.no.facet.line2 = { $indent }भले ही कोई डिफ़ॉल्ट पहले से सहेजा गया हो

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       सूची में शामिल फ़ाइलों का शुरुआती ऑफ़सेट

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    ऑडियो आर्काइव की तय योजना के बाकी हिस्से सहेजें

journal.cli.importer.help.opt.save = { $indent }--save                --sync के साथ नई फ़ाइलें डाउनलोड और इंपोर्ट करें (डिफ़ॉल्ट में बिना बदलाव के चलता है)

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       वर्गीकृत फ़ॉर्मैट (ics, चैट एक्सपोर्ट, इमेज, PDF) के लिए ज़रूरी है

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    ऑडियो आर्काइव के फ़ोल्डर या स्थानीय समय का समय क्षेत्र (जैसे America/New_York)

journal.cli.importer.help.opt.timestamp = { $indent }सामान्य .txt/.md फ़ाइलों के लिए इसे इस्तेमाल करें या पहचाने गए टाइमस्टैम्प को अपनाने के लिए --auto दें (--timestamp YYYYMMDD_HHMMSS या ऑफ़सेट वाली तारीख और समय, जैसे 2025-11-02T01:30:00-07:00)

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         पूरा विवरण दिखाएँ

journal.cli.importer.help.options.header = विकल्प:

journal.cli.importer.help.positional.header = क्रम के अनुसार दिए जाने वाले आर्ग्युमेंट:

journal.cli.importer.help.positional.media = { $indent }media                 ऑडियो या टेक्स्ट फ़ाइल का पाथ

journal.cli.importer.help.summary = जर्नल में मीडिया फ़ाइल इंपोर्ट करें

journal.cli.importer.help.usage = इस्तेमाल: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.keep.added = जोड़े गए नोट और प्रविष्टियाँ: { $value }

journal.cli.importer.keep.additional = इन नोटों में मिले अन्य विवरण: { $value }

journal.cli.importer.keep.already = आपके जर्नल में पहले से मौजूद नोट: { $value }

journal.cli.importer.keep.archived = आर्काइव किए गए नोट शामिल करें

journal.cli.importer.keep.calendar = कैलेंडर लाने के लिए, कैलेंडर इंपोर्ट चुनें।

journal.cli.importer.keep.description = Google Takeout ZIP से Google Keep के नोट लाएँ

journal.cli.importer.keep.keep.attachments = अटैचमेंट की एक प्रति रखें

journal.cli.importer.keep.labels = इस एक्सपोर्ट में लेबल: { $value }

journal.cli.importer.keep.match = जर्नल को { $value } कैसे जोड़ना चाहिए?

journal.cli.importer.keep.media.failed = { $value } पढ़ा नहीं जा सका। आपका अपलोड अब भी उपलब्ध है।

journal.cli.importer.keep.missing = ये फ़ाइलें नहीं लाई जा सकीं: { $value }

journal.cli.importer.keep.no = नहीं

journal.cli.importer.keep.other = इस इंपोर्ट से बाहर रखे गए अन्य फ़ोल्डर: { $value }

journal.cli.importer.keep.partial = उपलब्ध नोटों और अटैचमेंट के साथ आगे बढ़ें

journal.cli.importer.keep.pending = पिछला इंपोर्ट अभी पूरा हो रहा है। पूरा होने पर फिर कोशिश करें।

journal.cli.importer.keep.product = Google Keep शामिल करें

journal.cli.importer.keep.retained = रखी गई अटैचमेंट की मूल प्रतियाँ: { $value }

journal.cli.importer.keep.retention = यह विकल्प इस इंपोर्ट में शामिल नोटों के अटैचमेंट पर लागू होता है। जर्नल ZIP की बाकी फ़ाइलों को बाहर रखता है।

journal.cli.importer.keep.revision.of = { $value } के संपादन के रूप में जोड़ें

journal.cli.importer.keep.separate = अलग नोट के रूप में जोड़ें

journal.cli.importer.keep.stale = आपका इंपोर्ट बदल गया है। शुरू करने से पहले इसकी फिर समीक्षा करें।

journal.cli.importer.keep.trash = ट्रैश से नोट शामिल करें

journal.cli.importer.keep.untitled = बिना शीर्षक वाला नोट

journal.cli.importer.keep.yes = हाँ

journal.cli.importer.linkedin.added = जोड़े गए आइटम: { $value }

journal.cli.importer.linkedin.already = पहले ही लाए जा चुके आइटम: { $value }

journal.cli.importer.linkedin.article = LinkedIn लेख

journal.cli.importer.linkedin.articleundated = एक्सपोर्ट में यह नहीं बताया गया कि इसे कब प्रकाशित किया गया

journal.cli.importer.linkedin.badrows = बाहर रखे गए आइटम, क्योंकि उन्हें पढ़ा नहीं जा सका: { $value }

journal.cli.importer.linkedin.basic = इस एक्सपोर्ट में कोई पोस्ट, टिप्पणी या रिएक्शन नहीं है। अगर आपने बड़े डेटा आर्काइव का अनुरोध किया था, तो LinkedIn इन्हें दूसरे ईमेल में भेजता है, जो दो दिन बाद तक आ सकता है। वह ZIP भी इंपोर्ट करें। सिर्फ़ नए आइटम जोड़े जाते हैं।

journal.cli.importer.linkedin.career = आपकी LinkedIn प्रोफ़ाइल

journal.cli.importer.linkedin.careernote = { $value } को आपकी प्रोफ़ाइल में जो दर्ज था, न कि उस दिन हुई कोई बात

journal.cli.importer.linkedin.chats = LinkedIn चैट, जो नहीं लाई गईं: { $value }

journal.cli.importer.linkedin.comment = LinkedIn टिप्पणी

journal.cli.importer.linkedin.companyfollow = LinkedIn पर कंपनी को फ़ॉलो

journal.cli.importer.linkedin.connectedwith = LinkedIn पर { $value } से कनेक्शन बना

journal.cli.importer.linkedin.connections = नए LinkedIn कनेक्शन: { $value }

journal.cli.importer.linkedin.course = पूरा किया गया LinkedIn Learning कोर्स

journal.cli.importer.linkedin.description = LinkedIn एक्सपोर्ट से अपनी पोस्ट, टिप्पणियाँ, कनेक्शन, इवेंट और संदेश लाएँ

journal.cli.importer.linkedin.drafts = लेखों के ड्राफ़्ट, बाहर रखे गए: { $value }

journal.cli.importer.linkedin.edited = पहली बार लाने के बाद संपादित किए गए, जैसे थे वैसे ही रखे गए: { $value }

journal.cli.importer.linkedin.endorsementgiven = आपका दिया LinkedIn कौशल एंडोर्समेंट

journal.cli.importer.linkedin.endorsementreceived = आपको मिला LinkedIn कौशल एंडोर्समेंट

journal.cli.importer.linkedin.event = LinkedIn इवेंट

journal.cli.importer.linkedin.eventnote = आपके LinkedIn इवेंट की सूची में है। एक्सपोर्ट में यह नहीं बताया गया कि आपने इसमें हिस्सा लिया था या नहीं।

journal.cli.importer.linkedin.facts = लोगों के पेज पर दिखाएँ कि कनेक्शन कब बना, और अगर एक्सपोर्ट में हो, तो LinkedIn पर दर्ज नौकरी भी

journal.cli.importer.linkedin.jobapplication = LinkedIn पर नौकरी के लिए आवेदन

journal.cli.importer.linkedin.jobs = वे नौकरियाँ शामिल करें जिनके लिए आपने आवेदन किया या जिन्हें सहेजा

journal.cli.importer.linkedin.jobsfound = नौकरियाँ जिनके लिए आपने आवेदन किया या जिन्हें सहेजा, बाहर रखी गईं: { $value }

journal.cli.importer.linkedin.left = इस एक्सपोर्ट की दूसरी फ़ाइलें, जो नहीं खोली गईं: { $value }

journal.cli.importer.linkedin.listedthen = { $day } की स्थिति के अनुसार LinkedIn पर दर्ज: { $value }

journal.cli.importer.linkedin.matched = आपके जर्नल के वे लोग जिनका पूरा नाम किसी कनेक्शन के पूरे नाम जैसा ही है: { $value }। आपके जर्नल के लोग बदलने पर यह भी बदलता है।

journal.cli.importer.linkedin.media = इसके साथ की तस्वीर या वीडियो नहीं लाया गया

journal.cli.importer.linkedin.memberfollow = LinkedIn पर फ़ॉलो

journal.cli.importer.linkedin.messagedrafts = संदेशों के ड्राफ़्ट, बाहर रखे गए: { $value }

journal.cli.importer.linkedin.messagesadded = जोड़े गए संदेश: { $value }

journal.cli.importer.linkedin.namelessnotes = आमंत्रण के साथ लिखे नोट, जो बाहर रखे गए क्योंकि एक्सपोर्ट में नहीं बताया गया कि वे किस चैट के हैं: { $value }

journal.cli.importer.linkedin.newchats = वे LinkedIn चैट जिनमें जोड़ने के लिए संदेश हैं: { $value }

journal.cli.importer.linkedin.nothing = यह LinkedIn का बड़ा डेटा आर्काइव नहीं लगता। उसका अनुरोध करें और उसकी ZIP इंपोर्ट करें।

journal.cli.importer.linkedin.partial = जो फ़ाइलें पढ़ी नहीं जा सकीं, उनके बिना आगे बढ़ें

journal.cli.importer.linkedin.post = LinkedIn पोस्ट

journal.cli.importer.linkedin.reach = LinkedIn संदेश कितने पीछे तक लाने हैं

journal.cli.importer.linkedin.reaction = LinkedIn रिएक्शन

journal.cli.importer.linkedin.reactioncelebrate = रिएक्शन: जश्न

journal.cli.importer.linkedin.reactioncurious = रिएक्शन: जिज्ञासा

journal.cli.importer.linkedin.reactionfunny = रिएक्शन: मज़ेदार

journal.cli.importer.linkedin.reactioninsightful = रिएक्शन: ज्ञानवर्धक

journal.cli.importer.linkedin.reactionlike = रिएक्शन: लाइक

journal.cli.importer.linkedin.reactionlove = रिएक्शन: बेहद पसंद

journal.cli.importer.linkedin.reactionsupport = रिएक्शन: सपोर्ट

journal.cli.importer.linkedin.receivedfrom = आपके बारे में { $value } ने लिखा:

journal.cli.importer.linkedin.recommendationgiven = आपकी लिखी LinkedIn सिफ़ारिश

journal.cli.importer.linkedin.recommendationreceived = आपके बारे में LinkedIn सिफ़ारिश

journal.cli.importer.linkedin.repost = LinkedIn रीपोस्ट

journal.cli.importer.linkedin.savedjob = LinkedIn पर सहेजी गई नौकरी

journal.cli.importer.linkedin.sectioncertification = प्रमाणपत्र

journal.cli.importer.linkedin.sectioneducation = शिक्षा

journal.cli.importer.linkedin.sectionheadline = हेडलाइन

journal.cli.importer.linkedin.sectionposition = पद

journal.cli.importer.linkedin.sectionproject = प्रोजेक्ट

journal.cli.importer.linkedin.sectionpublication = प्रकाशन

journal.cli.importer.linkedin.sectionskill = कौशल

journal.cli.importer.linkedin.sectionsummary = सार

journal.cli.importer.linkedin.several = इस ZIP में एक से ज़्यादा LinkedIn एक्सपोर्ट हैं। हर एक्सपोर्ट को उसकी अलग ZIP के रूप में इंपोर्ट करें।

journal.cli.importer.linkedin.small = रिएक्शन, पोल के वोट, फ़ॉलो, एंडोर्समेंट और पूरे किए गए कोर्स शामिल करें

journal.cli.importer.linkedin.smallfound = रिएक्शन, पोल के वोट, फ़ॉलो, एंडोर्समेंट और पूरे किए गए कोर्स, बाहर रखे गए: { $value }

journal.cli.importer.linkedin.span = इस एक्सपोर्ट की तारीखें: { $value }

journal.cli.importer.linkedin.twoyou = बाहर रखी गई चैट, क्योंकि इसमें दो प्रोफ़ाइल आपकी हो सकती हैं: { $value }

journal.cli.importer.linkedin.undated = उपयोगी तारीख न होने से बाहर रखे गए आइटम: { $value }

journal.cli.importer.linkedin.unfollowed = बाद में अनफ़ॉलो किया गया

journal.cli.importer.linkedin.unnamed = बाहर रखे गए कनेक्शन, क्योंकि एक्सपोर्ट में उनके नाम नहीं हैं: { $value }

journal.cli.importer.linkedin.unplaced = बाहर रखी गई पोस्ट, टिप्पणियाँ, रिएक्शन, वोट और रीपोस्ट, क्योंकि उनके समय पर भरोसा नहीं किया जा सकता: { $value }

journal.cli.importer.linkedin.unplacedmessages = बाहर रखे गए संदेश, क्योंकि एक्सपोर्ट में नहीं बताया गया कि वे किस चैट के हैं: { $value }

journal.cli.importer.linkedin.unreadable = ये फ़ाइलें पढ़ी नहीं जा सकीं: { $value }

journal.cli.importer.linkedin.upcoming = बाहर रखे गए इवेंट जो अभी हुए नहीं हैं: { $value }। इन्हें जोड़ने के लिए बाद का एक्सपोर्ट इंपोर्ट करें।

journal.cli.importer.linkedin.vote = LinkedIn पोल में वोट

journal.cli.importer.mem.description = Mem एक्सपोर्ट से अपने नोट और तस्वीरें लाएँ

journal.cli.importer.mem.nothing = यह वह ZIP नहीं लगती जो Mem आपके कंप्यूटर पर एक्सपोर्ट करते समय बनाता है। Mem में नया एक्सपोर्ट शुरू करें, "My Computer" चुनें और उस ZIP को जैसी है वैसी ही लाएँ।

journal.cli.importer.mem.added = जोड़े गए नोट: { $value }

journal.cli.importer.mem.span = इन नोट की तारीखें: { $value }

journal.cli.importer.mem.incomplete = Mem इस एक्सपोर्ट में सब कुछ नहीं डाल सका। अगर ZIP में export-report.md है, तो उसमें लिखा है कि क्या छूटा है।

journal.cli.importer.mem.already = आपके जर्नल में पहले से मौजूद नोट: { $value }

journal.cli.importer.mem.undated = उपयोगी तारीख न होने से बाहर रखे गए नोट: { $value }

journal.cli.importer.mem.unread = पढ़े न जा सकने से बाहर रखे गए नोट: { $value }

journal.cli.importer.mem.recordings = बाहर रखी गई ऑडियो और वीडियो रिकॉर्डिंग: { $value }

journal.cli.importer.mem.files = बाहर रखी गई दूसरी फ़ाइलें: { $value }

journal.cli.importer.mem.absent = आपके नोट में लिंक की गई फ़ाइलें, जो ZIP में नहीं हैं: { $value }

journal.cli.importer.mem.untitled = बिना शीर्षक वाला नोट

journal.cli.importer.mem.linked = लिंक की गई फ़ाइल { $value } से:

journal.cli.importer.mem.collections = कलेक्शन: { $value }

journal.cli.importer.mem.texts = बाहर रखी गई टेक्स्ट फ़ाइलें, जिनका लिंक किसी नोट में नहीं है: { $value }

journal.cli.importer.list.desc.apple.health = जर्नल में लिखे बिना Apple Health की export.xml का प्रीव्यू देखें

journal.cli.importer.list.desc.apple.journal = Apple Journal एक्सपोर्ट से प्रविष्टियाँ

journal.cli.importer.list.desc.chatgpt = ChatGPT एक्सपोर्ट से बातचीत इंपोर्ट करें

journal.cli.importer.list.desc.claude = Claude चैट एक्सपोर्ट से बातचीत इंपोर्ट करें

journal.cli.importer.list.desc.day.one = { $slot1 } { $slot2 } एक्सपोर्ट से प्रविष्टियाँ और अटैचमेंट

journal.cli.importer.list.desc.daylio = { $slot1 } { $slot2 } एक्सपोर्ट से मूड, गतिविधियाँ और नोट

journal.cli.importer.list.desc.document = अलग वर्कर से टेक्स्ट और रास्टर इमेज निकालकर दस्तावेज़ इंपोर्ट करें

journal.cli.importer.list.desc.evernote = Evernote एक्सपोर्ट से नोट

journal.cli.importer.list.desc.gemini = Google Takeout के Gemini या Bard एक्सपोर्ट से बातचीत इंपोर्ट करें

journal.cli.importer.list.desc.ics = ICS कैलेंडर फ़ाइल या Google Calendar एक्सपोर्ट ZIP से इवेंट इंपोर्ट करें

journal.cli.importer.list.desc.image = एक इमेज इंपोर्ट करें और विज़न से उसकी सामग्री का वर्णन करें

journal.cli.importer.list.desc.journal.archive = एक्सपोर्ट किया गया जर्नल आर्काइव मौजूदा जर्नल में मिलाएँ

journal.cli.importer.list.desc.oura = Oura API v2 के JSON दस्तावेज़ों का प्रीव्यू देखें (कृत्रिम परीक्षण फ़ाइलें; सहेजने का रास्ता अगले चरण में मंज़ूरी के बाद आएगा)

journal.cli.importer.list.desc.strava = Strava डाउनलोड से कसरतें (सिर्फ़ उसकी activities.csv पढ़ी जाती है)

journal.cli.importer.list.header = फ़ाइल इंपोर्टर:

journal.cli.importer.notes.folder.retired = नोटों का फ़ोल्डर इंपोर्ट करने की सुविधा हटा दी गई है। Obsidian वॉल्ट को उस कंप्यूटर के solstone ऐप में चालू करें जहाँ वह मौजूद है। तब वह आपके जर्नल में आएगा।

journal.cli.importer.oura.app.needed = यह जर्नल अभी Oura पर आपके रजिस्टर किए किसी ऐप से कनेक्ट नहीं है। एक ऐप रजिस्टर करें, फिर टर्मिनल में `solstone journal importer --connect oura` चलाकर उसका क्लाइंट ID और क्लाइंट सीक्रेट पेस्ट करें। तरीका: { $how }

journal.cli.importer.oura.app.prompt.client.id = क्लाइंट ID:

journal.cli.importer.oura.app.prompt.client.secret = क्लाइंट सीक्रेट:

journal.cli.importer.oura.app.prompt.intro = यह जर्नल अभी Oura पर आपके रजिस्टर किए किसी ऐप से कनेक्ट नहीं है। कनेक्ट करने के लिए:

journal.cli.importer.oura.app.prompt.note = ये इस जर्नल की सेटिंग में रखे जाते हैं और सिर्फ़ Oura से कनेक्ट करने के लिए इस्तेमाल होते हैं। Oura की मंज़ूरी मिलने तक कुछ भी सहेजा नहीं जाता। तरीका: { $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. https://developer.ouraring.com पर साइन इन करके ऐप बनाएँ

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. रीडायरेक्ट URI http://localhost:8765/callback जोड़ें

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. ऐप का क्लाइंट ID और क्लाइंट सीक्रेट नीचे पेस्ट करें

journal.cli.importer.oura.connect.failed.browser = यहाँ ब्राउज़र नहीं खुल सका। इसे जर्नल वाले कंप्यूटर पर चलाएँ, रिमोट सत्र से नहीं।

journal.cli.importer.oura.connect.failed.callback = Oura का साइन-इन इस कंप्यूटर के पोर्ट 8765 पर लौटता है। उस पोर्ट का इस्तेमाल कोई और प्रोग्राम कर रहा है। उसे बंद करके फिर चलाएँ।

journal.cli.importer.oura.connect.failed.declined = Oura कनेक्ट नहीं हुआ, इसलिए कुछ भी सहेजा नहीं गया।

journal.cli.importer.oura.connect.failed.exchange = Oura ने कनेक्शन स्वीकार नहीं किया, इसलिए कुछ भी सहेजा नहीं गया। Oura पर अपने ऐप के पेज में क्लाइंट सीक्रेट जाँचें और फिर चलाएँ।

journal.cli.importer.oura.connect.failed.timeout = Oura का साइन-इन पाँच मिनट में पूरा नहीं हुआ, इसलिए कुछ भी सहेजा नहीं गया। फिर कोशिश करने के लिए इसे दोबारा चलाएँ।

journal.cli.importer.plaud.begin.invalid.redirect = Plaud का कॉलबैक रीडायरेक्ट URI अमान्य है

journal.cli.importer.plaud.begin.loopback.bind = स्थानीय कॉलबैक लिसनर पते से नहीं बँध सका

journal.cli.importer.plaud.begin.random.failed = साइन इन करने के लिए पहचानकर्ता नहीं बन सका

journal.cli.importer.plaud.connect.detail.busy = कोई दूसरा साइन-इन या सिंक पहले से चल रहा है

journal.cli.importer.plaud.connect.detail.callback.invalid = साइन-इन का पता अमान्य था

journal.cli.importer.plaud.connect.detail.cancelled = साइन-इन रद्द हुआ

journal.cli.importer.plaud.connect.detail.denied = साइन-इन की मंज़ूरी नहीं मिली

journal.cli.importer.plaud.connect.detail.exchange.failed = साइन इन पूरा नहीं हो सका

journal.cli.importer.plaud.connect.detail.expired = साइन-इन की कोशिश की समय सीमा पार हो गई

journal.cli.importer.plaud.connect.detail.storage = साइन-इन रिकॉर्ड इस जर्नल में सहेजा नहीं जा सका

journal.cli.importer.plaud.connect.done = { $provider } कनेक्ट है। आपका साइन-इन रिकॉर्ड इस जर्नल में सहेजा गया है।

journal.cli.importer.plaud.connect.done.account = { $provider } में { $account } का खाता कनेक्ट है। आपका साइन-इन रिकॉर्ड इस जर्नल में सहेजा गया है।

journal.cli.importer.plaud.connect.failed = { $provider } कनेक्ट नहीं हुआ: { $detail }

journal.cli.importer.plaud.connect.next = रिकॉर्डिंग अभी लेने के लिए { $command } चलाएँ या सेटिंग में हर घंटे का सिंक चालू करें।

journal.cli.importer.plaud.connect.open = { $provider } से साइन इन करने के लिए यह लिंक खोलें:

journal.cli.importer.plaud.connect.retry.url = वह { $provider } से मिला साइन-इन पता नहीं था। ब्राउज़र के पता बार से पूरा पता पेस्ट करें या ब्राउज़र में ही काम पूरा करें।

journal.cli.importer.plaud.connect.waiting = { $provider } में साइन-इन पूरा होने की प्रतीक्षा है। अगर आपका ब्राउज़र दूसरे डिवाइस पर है, तो उसके पता बार से अंतिम पता पेस्ट करें और enter दबाएँ:

journal.cli.importer.plaud.failure.audio.not.ready = ऑडियो डाउनलोड का लिंक अभी तैयार नहीं है। अगले सिंक पर फिर कोशिश होगी।

journal.cli.importer.plaud.failure.catalogue = कैटलॉग नहीं मिल सका

journal.cli.importer.plaud.failure.download = डाउनलोड विफल रहा

journal.cli.importer.plaud.failure.manifest = इंपोर्ट का मिलान विफल रहा

journal.cli.importer.plaud.failure.pipeline = इंपोर्ट विफल

journal.cli.importer.plaud.failure.temporary.url = डाउनलोड URL नहीं मिल सका

journal.cli.importer.plaud.failure.token.refused = साइन-इन की मियाद पूरी हो गई या उसे रद्द किया गया। सेटिंग में फिर साइन इन करें।

journal.cli.importer.plaud.preview.complete = Plaud सिंक का प्रीव्यू पूरा हुआ: files={ $files }

journal.cli.importer.plaud.sync.busy = आपका जर्नल पहले से { $provider } की जाँच कर रहा है। जाँच पूरी होने पर फिर कोशिश करें।

journal.cli.importer.plaud.sync.missing.credential = Plaud का क्रेडेंशियल सेट नहीं है

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = Plaud सिंक की स्थिति सहेजी नहीं जा सकी: { $message }

journal.cli.importer.preview.chatgpt = ChatGPT एक्सपोर्ट से { $messages }

journal.cli.importer.preview.claude = Claude चैट एक्सपोर्ट से { $messages }

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.none = कोई दस्तावेज़ नहीं मिला

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages }; { $unreadable } पढ़े नहीं जा सके ({ $failures })

journal.cli.importer.preview.gemini = Gemini एक्सपोर्ट से { $messages }

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.preview.ics.no.events = ICS डेटा में कोई इवेंट नहीं मिला

journal.cli.importer.preview.ics.none = कोई ICS डेटा नहीं मिला

journal.cli.importer.preview.image.one = 1 इमेज ({ $format }, { $width }×{ $height })

journal.cli.importer.registry.archive.error.and.record.failed = { $source } इंपोर्ट विफल रहा: { $error }। कोशिश दर्ज नहीं हो सकी: { $record_error }

journal.cli.importer.registry.archive.missing.facts = { $source } इंपोर्ट विफल रहा: { $attempt } की कोशिश का विवरण मौजूद नहीं है

journal.cli.importer.registry.archive.missing.provenance = { $source } इंपोर्ट विफल रहा: कोशिश { $attempt } की मूल स्रोत जानकारी मौजूद नहीं है

journal.cli.importer.registry.archive.record.attempt.failed = { $source } इंपोर्ट विफल रहा: कोशिश दर्ज नहीं हो सकी: { $error }

journal.cli.importer.registry.archive.record.completed.failed = { $source } इंपोर्ट विफल रहा: पूरी हो चुकी कोशिश दर्ज नहीं हो सकी: { $error }

journal.cli.importer.registry.archive.record.merge.failed = { $source } इंपोर्ट विफल रहा: मिलाने के नतीजे दर्ज नहीं हो सके: { $error }

journal.cli.importer.registry.attempt.superseded = { $source } इंपोर्ट विफल रहा: कोशिश { $import_id }:{ $generation } की जगह नई कोशिश आ गई

journal.cli.importer.registry.evernote.attachments.failed = Evernote इंपोर्ट विफल रहा। { $error }

journal.cli.importer.registry.found.nothing = { $source } इंपोर्ट विफल रहा: इंपोर्ट करने लायक कुछ नहीं मिला

journal.cli.importer.registry.gemini.folder.unreadable = Gemini इंपोर्ट विफल रहा। सहेजा गया एक्सपोर्ट फ़ोल्डर पढ़ा नहीं जा सका।

journal.cli.importer.registry.originals.choice.unreadable = मूल प्रतियाँ रखने का विकल्प पढ़ा नहीं जा सका। फिर कोशिश के लिए इंपोर्ट दोबारा खोलें।

journal.cli.importer.registry.originals.cleanup.failed = आपके जर्नल में सहेजा गया। अतिरिक्त कॉपी हटाई नहीं जा सकी।

journal.cli.importer.registry.originals.keep.failed = मूल की कॉपी नहीं रखी जा सकी। फिर कोशिश करें।

journal.cli.importer.registry.preview.failed = इंपोर्ट का प्रीव्यू नहीं दिखाया जा सका: { $error }

journal.cli.importer.registry.strava.discard.failed = अस्थायी तौर पर रखा Strava डाउनलोड हटाया नहीं जा सका: { $error }

journal.cli.importer.registry.strava.filing.failed = { $source } इंपोर्ट विफल रहा: कसरतें दर्ज नहीं हो सकीं: { $error }

journal.cli.importer.registry.strava.release.failed = गलत समय पर रखी गई कसरतें वापस नहीं ली जा सकीं

journal.cli.importer.registry.summary.image = 1 इमेज इंपोर्ट हुई

journal.cli.importer.registry.summary.pdf = इंपोर्ट हुआ: { $documents }

journal.cli.importer.registry.unconfirmed = { $source } इंपोर्ट आपके जर्नल में सहेजा गया, लेकिन पुष्टि नहीं हो सकी कि प्रविष्टियों को खोज सकते हैं। इसे फिर चलाएँ।

journal.cli.importer.size.listed.moves = { $quantity ->
    [one] गतिविधियाँ व्यू पर पहले से शामिल { $count } कसरत { $from } से इस इंपोर्ट के पहलू में आ जाएगी
   *[other] गतिविधियाँ व्यू पर पहले से शामिल { $count } कसरतें { $from } से इस इंपोर्ट के पहलू में आ जाएँगी
}

journal.cli.importer.size.recordings.across = { $days } में फैली { $recordings }

journal.cli.importer.size.skipped = { $count } छोड़ दिए गए

journal.cli.importer.skipped.already = इंपोर्ट नहीं हुआ: यह फ़ाइल पहले ही इंपोर्ट हो चुकी है। इसे फिर इंपोर्ट करने के लिए --force दें

journal.cli.importer.skipped.confirm.date = इंपोर्ट नहीं हुआ: फ़ाइल की तारीख की पुष्टि चाहिए। --timestamp या --auto के साथ फिर चलाएँ

journal.cli.importer.skipped.no.date = इंपोर्ट नहीं हुआ: फ़ाइल से कोई तारीख नहीं पढ़ी जा सकी। --timestamp YYYYMMDD_HHMMSS से कोई तारीख दें

journal.cli.importer.source.archive.already.present = { $source } इंपोर्ट में कोई बदलाव नहीं मिलाया गया: आर्काइव की सामग्री पहले से मौजूद है

journal.cli.importer.source.archive.complete = { $source } इंपोर्ट पूरा हुआ: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = { $source } इंपोर्ट अधूरा है: { $detail }

journal.cli.importer.source.complete = { $source } इंपोर्ट पूरा हुआ: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = { $source } इंपोर्ट विफल रहा: { $detail }

journal.cli.importer.source.preview = { $source } का प्रीव्यू: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = जर्नल एक्सपोर्ट: { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.summary.conversations = { $days } में फैली { $conversations } से { $messages } इंपोर्ट हुए

journal.cli.importer.summary.document = { $days } के दौरान फैले { $documents } को { $segments } में इंपोर्ट किया गया

journal.cli.importer.summary.ics.base = { $days } में फैले { $events } इंपोर्ट हुए

journal.cli.importer.summary.ics.over.limit = ; { $limit } तारीखें एक इंपोर्ट की सीमा है। उससे आगे के { $count } उनके होने के दिन सूची में नहीं दिखते

journal.cli.importer.summary.ics.reason.invalid = { $count } पढ़े नहीं जा सके

journal.cli.importer.summary.ics.reason.no.change = { $count } में बदलाव का समय नहीं है

journal.cli.importer.summary.ics.reason.unknown.zone = { $count } ऐसे समय क्षेत्र में हैं जिसकी पहचान नहीं हो सकी

journal.cli.importer.summary.ics.skipped = ; { $skipped } उनके होने के दिन सूची में नहीं दिखते ({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
    [one] ; { $count } दोहराई जाने वाली शृंखला सिर्फ़ अपनी सबसे हाल की { $limit } तारीखों के लिए सूची में है
    *[other] ; { $count } दोहराई जाने वाली शृंखलाएँ सिर्फ़ अपनी सबसे हाल की { $limit } तारीखों के लिए सूची में हैं
    }

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
    [one] ; { $count } दोहराई जाने वाली शृंखला सिर्फ़ अपनी पहली तारीख के लिए सूची में है
    *[other] ; { $count } दोहराई जाने वाली शृंखलाएँ सिर्फ़ अपनी पहली तारीख के लिए सूची में हैं
    }

journal.cli.importer.summary.image.none = पढ़ी जा सकने वाली कोई इमेज नहीं मिली

journal.cli.importer.sync.available = उपलब्ध बैकएंड: { $backends }

journal.cli.importer.sync.complete = { $backend } सिंक पूरा हुआ: saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = सिंक के लिए अज्ञात बैकएंड: { $backend }

journal.cli.importer.text.failed = टेक्स्ट इंपोर्ट विफल रहा: { $error }

journal.cli.importer.text.unconfirmed = टेक्स्ट इंपोर्ट आपके जर्नल में सहेजा गया, लेकिन पुष्टि नहीं हो सकी कि प्रविष्टियों को खोज सकते हैं। इसे फिर चलाएँ।

journal.cli.importer.timestamp.confirm = पहचाना गया टाइमस्टैम्प { $timestamp }। --timestamp { $timestamp } या --auto के साथ फिर चलाएँ।

journal.cli.oauth.callback.failure = साइन-इन पूरा नहीं हुआ। अपने जर्नल पर लौटें और फिर कोशिश करें

journal.cli.oauth.callback.success = साइन इन पूरा हुआ। आप यह टैब बंद करके अपने जर्नल पर लौट सकते हैं।

journal.cli.oauth.oura.callback.allowed = आपने Oura पर अनुमति दी। आप यह टैब बंद कर सकते हैं। कनेक्शन बनने पर टर्मिनल में सूचना दिखेगी।

journal.cli.oauth.oura.callback.declined = Oura कनेक्ट नहीं हुआ। आप यह टैब बंद कर सकते हैं।

journal.cli.oauth.oura.callback.rejected = Oura की अनुमति स्वीकार नहीं हुई।

journal.cli.setup.clean.changed.during.service = सेवा हटाते समय इंस्टॉलेशन बदल गया

journal.cli.setup.clean.child.exited = सेवा अनइंस्टॉल का एग्ज़िट कोड { $code }

journal.cli.setup.clean.child.exited.detail = सेवा अनइंस्टॉल का एग्ज़िट कोड { $code }: { $detail }

journal.cli.setup.clean.child.timed.out = सेवा अनइंस्टॉल का एग्ज़िट कोड { $code } (समय सीमा पार)

journal.cli.setup.clean.child.timed.out.detail = सेवा अनइंस्टॉल का एग्ज़िट कोड { $code } (समय सीमा पार): { $detail }

journal.cli.setup.clean.config.invalid.toml = कॉन्फ़िगरेशन मान्य TOML नहीं है

journal.cli.setup.clean.config.io = कॉन्फ़िगरेशन नहीं पढ़ा जा सका: { $error }

journal.cli.setup.clean.config.missing.journal = कॉन्फ़िगरेशन में journal कुंजी नहीं है

journal.cli.setup.clean.config.not.absolute = कॉन्फ़िगरेशन में जर्नल का पाथ निरपेक्ष नहीं है

journal.cli.setup.clean.config.not.string = कॉन्फ़िगरेशन में journal का मान स्ट्रिंग नहीं है

journal.cli.setup.clean.confirm.keep.header = ये चीज़ें बनी रहेंगी:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- आपका जर्नल: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- macOS में माइक्रोफ़ोन या स्क्रीन रिकॉर्डिंग की अनुमतियाँ

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/, ऊपर हटाने के लिए चिह्नित चीज़ों को छोड़कर

journal.cli.setup.clean.confirm.keep.python = { $indent }- pip, uv या pipx से किया गया बचा हुआ जर्नल इंस्टॉलेशन

journal.cli.setup.clean.confirm.marker.absent = मौजूद नहीं

journal.cli.setup.clean.confirm.service.unavailable = { $indent }सेवा की जगह उपलब्ध नहीं है: { $error }

journal.cli.setup.clean.journal.line = जर्नल: { $path }

journal.cli.setup.clean.no.binding = पूरी तरह अनइंस्टॉल करने से इनकार: अपनाई गई इंस्टॉलेशन पहचान मौजूद नहीं है

journal.cli.setup.clean.no.owned.path = इंस्टॉलेशन के स्वामित्व वाला कोई पाथ नहीं

journal.cli.setup.clean.outcome.already.complete = पूरी तरह अनइंस्टॉल करने का काम पहले ही पूरा हो चुका है

journal.cli.setup.clean.outcome.cancelled = रद्द हुआ

journal.cli.setup.clean.outcome.complete = पूरी तरह अनइंस्टॉल करने का काम पूरा हुआ: { $removed } हटाए गए, { $already_absent } पहले से मौजूद नहीं थे, { $preserved } रखे गए, { $skipped } छोड़ दिए गए, { $failed } विफल रहे

journal.cli.setup.clean.outcome.no.eligible = हटाने के लिए कोई योग्य सेटअप फ़ाइल नहीं है

journal.cli.setup.clean.outcome.not.tty = tty नहीं है। बिना प्रॉम्प्ट आगे बढ़ने के लिए --yes के साथ फिर चलाएँ (रद्द किया गया)

journal.cli.setup.clean.outcome.service.unavailable = सेवा की जगह उपलब्ध नहीं है: { $error }

journal.cli.setup.clean.outcome.stopped.failed = एक चरण विफल होने के बाद पूरी तरह अनइंस्टॉल रुक गया

journal.cli.setup.clean.preflight.census.error = इंस्टॉलेशन पहचान की सूची पढ़ी नहीं जा सकी: { $error }

journal.cli.setup.clean.preflight.census.unreadable = इंस्टॉलेशन पहचान की सूची पढ़ी नहीं जा सकी।

journal.cli.setup.clean.preflight.config.mismatch = कॉन्फ़िगरेशन का जर्नल इंस्टॉलेशन पहचान से मेल नहीं खाता

journal.cli.setup.clean.preflight.failed = पूरी तरह अनइंस्टॉल करने से पहले की जाँच विफल रही: { $error }

journal.cli.setup.clean.preflight.overlap = पहचान का स्टोरेज संरक्षित जर्नल की जगह से टकराता है

journal.cli.setup.clean.preflight.prepared = इंस्टॉलेशन की पहचान तैयार है

journal.cli.setup.clean.readmit.failed = सेवा हटाने के बाद इंस्टॉलेशन को फिर स्वीकार नहीं किया जा सका: { $error }

journal.cli.setup.clean.reason.manifest.preserved = जर्नल का मैनिफ़ेस्ट बना रहता है

journal.cli.setup.clean.reason.no.owned.path.known = इंस्टॉलेशन के स्वामित्व वाला कोई ज्ञात पाथ नहीं है

journal.cli.setup.clean.reason.no.owned.path.platform = इस प्लेटफ़ॉर्म पर इंस्टॉलेशन के स्वामित्व वाला कोई पाथ नहीं है

journal.cli.setup.clean.reason.preserved.mark = बनाए रखा गया: { $mark }

journal.cli.setup.clean.reason.preserved.non.dir = लक्ष्य डायरेक्टरी नहीं है, उसे बनाए रखा गया

journal.cli.setup.clean.reason.preserved.symlink = सिमलिंक ज्यों का त्यों रखा गया

journal.cli.setup.clean.reason.service.guard.mismatch = सेवा या रैपर की सुरक्षा जाँच इस इंस्टॉलेशन से मेल नहीं खाती, इसलिए उसे हटाया नहीं जा रहा

journal.cli.setup.clean.reason.skill.foreign = सिमलिंक का लक्ष्य किसी और का है

journal.cli.setup.clean.reason.skill.preserved = आपकी अपनी स्किल की सामग्री बनी रहती है

journal.cli.setup.clean.reason.skipped.after.failure = पहले की विफलता के बाद यह चरण नहीं चला

journal.cli.setup.clean.reason.wrapper.cross.repo = एलियस { $target } की ओर इशारा करता है, इसलिए उसे हटाया नहीं जा रहा

journal.cli.setup.clean.reason.wrapper.dangling = एलियस का लक्ष्य { $target } मौजूद नहीं है, इसलिए उसे हटाया नहीं जा रहा

journal.cli.setup.clean.reason.wrapper.foreign = एलियस प्रबंधित सिमलिंक नहीं है, इसलिए उसे हटाया नहीं जा रहा

journal.cli.setup.clean.reason.wrapper.guard.mismatch = रैपर की सुरक्षा जाँच इस इंस्टॉलेशन से मेल नहीं खाती, इसलिए उसे हटाया नहीं जा रहा

journal.cli.setup.clean.reason.wrapper.unexpected = एलियस की अनपेक्षित स्थिति: { $state }

journal.cli.setup.clean.reason.wrapper.unknown = मालूम नहीं

journal.cli.setup.clean.reason.wrapper.worktree = git वर्कट्री से यह काम नहीं किया जाएगा

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall को { $flags } के साथ नहीं चला सकते

journal.cli.setup.clean.refusal.jsonl = इस वर्शन में --clean-uninstall के लिए JSONL आउटपुट समर्थित नहीं है।

journal.cli.setup.clean.refused = पूरी तरह अनइंस्टॉल करने से इनकार: { $reason }

journal.cli.setup.clean.step.running = [चरण { $step }/{ $total }] { $name } को अनइंस्टॉल किया जा रहा है…

journal.cli.setup.error.home.dir = शुरुआती सेटअप आपकी होम डायरेक्टरी तय नहीं कर सका

journal.cli.setup.error.refused.before.mutation = solstone journal setup: बदलाव से पहले रोका गया: { $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-in सिर्फ़ Windows पर उपलब्ध है

journal.cli.setup.host.journal.binding.changed = जर्नल की बाइंडिंग बदल गई

journal.cli.setup.host.packaged.speech.unavailable = साथ दी गई बोली की प्रोसेसिंग का प्रमाण उपलब्ध नहीं है

journal.cli.setup.identity.adopted.no.marker = अपनाए गए रिकॉर्ड में उसे अपनाने का संकेतक नहीं है

journal.cli.setup.identity.changed.retry = जर्नल का फ़ोल्डर बदलते समय इंस्टॉलेशन बदल गया। फिर कोशिश करें।

journal.cli.setup.identity.executable.unavailable = मौजूदा एग्ज़ीक्यूटेबल उपलब्ध नहीं है

journal.cli.setup.identity.finish.recovery.first = जर्नल का फ़ोल्डर बदलने से पहले शुरुआती सेटअप या रिकवरी पूरी करें

journal.cli.setup.identity.finish.setup.first = जर्नल का फ़ोल्डर बदलने से पहले उसका शुरुआती सेटअप पूरा करें

journal.cli.setup.identity.foreign.artifacts = मौजूदा रैपर या सेवा की फ़ाइलें किसी और इंस्टॉलेशन से बँधी हैं

journal.cli.setup.identity.generation.decimal = इंस्टॉलेशन पीढ़ी का मान मानक दशमलव रूप में नहीं है

journal.cli.setup.identity.generation.nonzero = इंस्टॉलेशन पीढ़ी का मान शून्य नहीं होना चाहिए

journal.cli.setup.identity.generation.overflow = इंस्टॉलेशन पीढ़ी का मान सीमा पार कर गया

journal.cli.setup.identity.generation.range = इंस्टॉलेशन पीढ़ी का मान मान्य सीमा से बाहर है

journal.cli.setup.identity.guard.duplicate = पहचान सुरक्षा फ़ील्ड { $field } दो बार है

journal.cli.setup.identity.guard.incomplete = फ़ाइल की सुरक्षा जानकारी पूरी तरह पहचान से मेल नहीं खाती

journal.cli.setup.identity.guard.invalid = अमान्य पहचान सुरक्षा फ़ील्ड { $field }

journal.cli.setup.identity.guard.mismatch = फ़ाइल की सुरक्षा जानकारी पहचान से मेल नहीं खाती

journal.cli.setup.identity.guard.missing = पहचान सुरक्षा के फ़ील्ड अधूरे हैं

journal.cli.setup.identity.guard.root.mismatch = फ़ाइल की सुरक्षा जानकारी स्वीकार की गई मूल डायरेक्टरी से मेल नहीं खाती

journal.cli.setup.identity.guarded.no.record = मौजूदा रैपर या सेवा की फ़ाइलें सुरक्षित हैं, लेकिन पहचान के स्टोरेज में मेल खाता इंस्टॉलेशन रिकॉर्ड नहीं है

journal.cli.setup.identity.home.unset = HOME सेट नहीं है

journal.cli.setup.identity.io.create.home = शुरुआती सेटअप की होम डायरेक्टरी बनाने में त्रुटि: { $error }

journal.cli.setup.identity.legacy.manifest.invalid = पुराने मैनिफ़ेस्ट का साक्ष्य अमान्य है या पढ़ा नहीं जा सका

journal.cli.setup.identity.legacy.needs.manifest = पुरानी फ़ाइलों के लिए प्रदाता रहित मान्य schema-v1 मैनिफ़ेस्ट चाहिए

journal.cli.setup.identity.namespace.mismatch = नेमस्पेस रिकॉर्ड अपने मूल नेमस्पेस से मेल नहीं खाता

journal.cli.setup.identity.no.bootstrap.evidence = मौजूदा फ़ाइलों के शुरुआती सेटअप का मान्य साक्ष्य नहीं है

journal.cli.setup.identity.not.found = इंस्टॉलेशन की पहचान मौजूद नहीं है

journal.cli.setup.identity.owner.root.changed = लॉक के दौरान स्वामी की स्वीकार की गई मूल डायरेक्टरी बदल गई

journal.cli.setup.identity.path.outside = PATH से मिला पाथ V2 इंस्टॉलेशन से बाहर है

journal.cli.setup.identity.prepared.uninstall = तैयार की गई पहचान को अनइंस्टॉल नहीं किया जा सकता

journal.cli.setup.identity.provider.app.dir = इंस्टॉलेशन प्रदाता की मूल जगह में ऐप की डायरेक्टरी नहीं है

journal.cli.setup.identity.provider.parent = इंस्टॉलेशन प्रदाता की मूल जगह की कोई ठीक ऊपर की डायरेक्टरी नहीं है

journal.cli.setup.identity.record.stage.malformed = रिकॉर्ड सहेजने से पहले का चरण अमान्य है

journal.cli.setup.identity.record.stage.stale = रिकॉर्ड सहेजने का पुराना चरण अपने नाम से मेल नहीं खाता

journal.cli.setup.identity.root.unavailable = इंस्टॉलेशन की मूल डायरेक्टरी उपलब्ध नहीं है

journal.cli.setup.identity.tombstoned.no.marker = हटाया हुआ चिह्नित रिकॉर्ड अपनाए जाने के निशान के बिना है

journal.cli.setup.identity.uncertain.artifacts = फ़ाइल की बाइंडिंग अमान्य या अस्पष्ट है

journal.cli.setup.identity.windows.path.odd = Windows पाथ में बाइट की संख्या विषम है

journal.cli.setup.identity.windows.platform.mismatch = स्वामी का प्लेटफ़ॉर्म इस Windows बिल्ड से मेल नहीं खाता

journal.cli.setup.identity.wrapper.journal.unsafe = लागू जर्नल पाथ को प्रबंधित रैपर में सुरक्षित ढंग से दर्ज नहीं किया जा सकता

journal.cli.setup.narrate.artifacts.header = सेटअप की फ़ाइलें:

journal.cli.setup.narrate.artifacts.none = { $indent }कोई नहीं

journal.cli.setup.narrate.close.finish.unix = शुरुआती सेटअप पूरा करें: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = शुरुआती सेटअप पूरा करें: { $url }/init

journal.cli.setup.narrate.close.open.unix = अपना जर्नल खोलें: solstone journal open

journal.cli.setup.narrate.close.open.url = अपना जर्नल खोलें: { $url }

journal.cli.setup.narrate.close.skip.service.unix = आपका जर्नल चलने लगे तो इसे खोलें: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = आपका जर्नल चलने लगे तो इसे { $url } पर खोलें

journal.cli.setup.narrate.complete.counts = { $total } में से { $skipped } चरण पहले ही पूरे थे। { $ran } चलाए गए।

journal.cli.setup.narrate.complete.installed = solstone इंस्टॉल है।

journal.cli.setup.narrate.complete.set.up = solstone सेट अप है।

journal.cli.setup.narrate.model.recovery.direct = मॉडल इंस्टॉल करना पूरा नहीं हुआ। पहले { $journal } install-models --variant { $variant } चलाएँ, फिर { $journal } setup चलाएँ।

journal.cli.setup.narrate.model.recovery.installer = मॉडल इंस्टॉल करना पूरा नहीं हुआ। { $journal } install-models --variant { $variant } चलाएँ।

journal.cli.setup.narrate.prior.clean.force = solstone journal setup पिछली बार { $completed_at } को ठीक से चला था। सभी चरण दोबारा चल रहे हैं (--force)।

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup पिछली बार { $completed_at } को ठीक से चला था। मौजूदा स्थिति की जाँच हो रही है।

journal.cli.setup.narrate.prior.force.hint = सभी चरण बिना शर्त फिर चलाने के लिए --force दें।

journal.cli.setup.narrate.prior.incomplete.header = solstone journal setup पिछली बार { $started_at } को चला था और ये चरण अधूरे रहे:

journal.cli.setup.narrate.prior.incomplete.hint = फिर चलाने पर स्थिति की जाँच होगी और अधूरे चरण दोबारा चलेंगे।

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (विफल)

journal.cli.setup.narrate.sol.keeps.journal = इस Mac पर solstone पहले से इस जर्नल को संभालता है, इसलिए शुरुआती सेटअप ने बैकग्राउंड लॉन्चर इंस्टॉल नहीं किया।{ $line_break }कुछ गलत लगे तो solstone journal doctor चलाएँ।

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name } विफल रहा: { $message }

journal.cli.setup.narrate.step.running = [चरण { $index }/{ $total }] { $name } चल रहा है…

journal.cli.setup.narrate.step.running.command = [चरण { $index }/{ $total }] { $name } चल रहा है: { $command }

journal.cli.setup.narrate.step.skipped = [चरण { $index }/{ $total }] { $name } नहीं चला: { $reason }

journal.cli.setup.parser.cwd = मौजूदा डायरेक्टरी तय नहीं हो सकी: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } खाली नहीं होना चाहिए

journal.cli.setup.parser.path.encoding = { $journal_flag } का पाथ नहीं मिल सका: पाथ { $encoding } में नहीं है

journal.cli.setup.parser.path.resolve = { $journal_flag } का पाथ नहीं मिल सका: { $error }

journal.cli.setup.parser.port = { $port_flag } की सीमा { $range } है (मिला: { $value })

journal.cli.setup.parser.sign.in.encoding = आर्ग्युमेंट { $sign_in_flag }: { $on_value } या { $off_value } चाहिए

journal.cli.setup.parser.sign.in.invalid = आर्ग्युमेंट { $sign_in_flag }: अमान्य विकल्प: { $value } ({ $choices } में से चुनें)

journal.cli.setup.parser.sign.in.repeated = आर्ग्युमेंट { $sign_in_flag }: दोबारा नहीं दिया जा सकता

journal.cli.setup.parser.timeout = आर्ग्युमेंट { $timeout_flag }: अमान्य पूर्णांक मान

journal.cli.setup.parser.unknown = अपरिचित आर्ग्युमेंट

journal.cli.setup.parser.variant = आर्ग्युमेंट { $variant_flag }: अमान्य विकल्प: { $value } ({ $choices } में से चुनें)

journal.cli.setup.path.added = पाथ: शेल के PATH में ~/.local/bin जोड़ा गया

journal.cli.setup.path.added.restart = पाथ: शेल के PATH में ~/.local/bin जोड़ा गया। इसे लागू करने के लिए शेल फिर शुरू करें या 'exec $SHELL -l' चलाएँ

journal.cli.setup.path.already = पाथ: ~/.local/bin पहले से PATH में है

journal.cli.setup.path.manual = पाथ: ~/.local/bin को PATH में अपने आप नहीं जोड़ा जा सका। शेल की rc फ़ाइल में यह पंक्ति खुद जोड़ें: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = Windows पैकेज solstone सीधे उपलब्ध कराते हैं। कोई POSIX PATH रैपर इंस्टॉल नहीं किया गया।

journal.cli.setup.plan.brain = अगर यह कंप्यूटर स्थानीय मॉडल चला सके, तो स्थानीय प्रदाता चुना जाएगा और रुकावट न होने पर उसे सेट अप किया जाएगा

journal.cli.setup.plan.doctor = यह चलेगा: { $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = बिना बदलाव के शुरुआती सेटअप:

journal.cli.setup.plan.heading.explain = शुरुआती सेटअप की योजना:

journal.cli.setup.plan.identity.admission = पहचान की स्वीकृति: शुरुआती सेटअप में बदलाव करने वाले चरणों से पहले इसकी जाँच होगी

journal.cli.setup.plan.install.models = यह चलेगा: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }जर्नल: { $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }मोड: { $mode }

journal.cli.setup.plan.model.download.default = { $indent }मॉडल डाउनलोड: शुरुआती सेटअप की कोई समय सीमा नहीं (डिफ़ॉल्ट)

journal.cli.setup.plan.port = { $indent }पोर्ट: { $value } ({ $source })

journal.cli.setup.plan.service = जर्नल सेवा इंस्टॉल करके शुरू की जाएगी

journal.cli.setup.plan.skills.journal = यह चलेगा: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = यह चलेगा: { $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }सोर्स चेकआउट: False

journal.cli.setup.plan.source.checkout.true = { $indent }सोर्स चेकआउट: True

journal.cli.setup.plan.step.header = [चरण { $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }वेरिएंट: { $value } ({ $source })

journal.cli.setup.plan.wrapper.unix = इसी प्रोसेस में प्रबंधित solstone और journal रैपर बनाए जाएँगे

journal.cli.setup.plan.wrapper.windows = POSIX रैपर नहीं बनाया जाएगा। Windows पैकेज कमांड सीधे उपलब्ध कराता है।

journal.cli.setup.plan.write.config = यहाँ लिखा जाएगा: { $path }

journal.cli.setup.prompt.existing.journal = { $path } में पहले से जर्नल का डेटा है। आगे बढ़ें? [y/N]:

journal.cli.setup.prompt.proceed = आगे बढ़ें? [y/N]:

journal.cli.setup.service.restart.exited = सेवा फिर शुरू करने का एग्ज़िट कोड { $code }

journal.cli.setup.warning.launcher.ownership = चेतावनी: solstone लॉन्चर का स्वामित्व जाँचा नहीं जा सका: { $error }

journal.cli.setup.warning.manifest = चेतावनी: शुरुआती सेटअप का मैनिफ़ेस्ट नहीं लिखा जा सका: { $error }

journal.cli.setup.warning.package.receipt = solstone journal setup: चेतावनी: पैकेज इंस्टॉलेशन की पुष्टि नहीं लिखी गई: { $error }

journal.cli.setup.wrapper.retired.note = पुराने वर्शन के कमांड-लाइन टूल हटाए गए। उनके बैकअप ~/.local/share/solstone/setup-backups में हैं।

journal.cli.setup.wrapper.skip.path = --skip-path चुना गया था, इसलिए शेल की लॉगिन फ़ाइलें ज्यों की त्यों रहीं।

journal.cli.think.activity.blocked = गतिविधि रुकी है

journal.cli.think.activity.body.data = यह गतिविधि { $provider } की एक कसरत से आई है। यह शरीर का डेटा है और इस पर आगे कोई प्रोसेसिंग नहीं होती।

journal.cli.think.activity.day.missing = गतिविधि के दिन की फ़ाइल मौजूद नहीं है: { $path }

journal.cli.think.activity.fingerprint.failed = गतिविधि के इनपुट का फ़िंगरप्रिंट नहीं बन सका

journal.cli.think.activity.malformed = पहलू की घोषणा अमान्य है। उसे ठीक करें, फिर { $reactivate_flag } के साथ कोशिश करें।

journal.cli.think.activity.missing = गंतव्य पहलू मौजूद नहीं है। उसकी घोषणा वापस लाने के बाद { $reactivate_flag } के साथ फिर कोशिश करें। अगर ऐसा न करें, तो मूल खंड का वर्गीकरण फिर करें।

journal.cli.think.activity.muted.blocked = गंतव्य पहलू म्यूट है। उसका म्यूट हटाएँ, फिर रुकी गतिविधि के लिए { $reactivate_flag } के साथ कोशिश करें।

journal.cli.think.activity.muted.retry = गंतव्य पहलू म्यूट है। अधूरी गतिविधि की प्रोसेसिंग फिर शुरू करने के लिए उसका म्यूट हटाएँ।

journal.cli.think.activity.owner.field.held = जर्नल के मालिक ने गतिविधि के आउटपुट पर रोक लगाई है

journal.cli.think.activity.pending = गतिविधि की दोबारा कोशिश बाकी है

journal.cli.think.activity.read.blocked = पहलू की घोषणा पढ़ी नहीं जा सकी। पहुँच वापस मिलने पर रुकी गतिविधि के लिए { $reactivate_flag } के साथ फिर कोशिश करें।

journal.cli.think.activity.read.retry = पहलू की घोषणा पढ़ी नहीं जा सकी। अधूरी गतिविधि के लिए अपने आप फिर कोशिश होगी।

journal.cli.think.activity.record.missing = इस वर्गीकरण के लिए गतिविधि का कोई रिकॉर्ड नहीं है। घोषणा ठीक करें और मूल खंड को फिर प्रोसेस करें।

journal.cli.think.activity.repair.required = सुधार की ज़रूरत है

journal.cli.think.activity.replaced = गंतव्य पहलू की जगह दूसरा पहलू है। मूल खंड का वर्गीकरण फिर करें। पुराने नतीजे को नए पहलू पर लागू नहीं किया जा सकता।

journal.cli.think.activity.retry.identity = गतिविधि के काम की पहचान मेल नहीं खाती

journal.cli.think.activity.retry.kind = यह गतिविधि का काम नहीं है

journal.cli.think.activity.retry.muted = गतिविधि का पहलू म्यूट है

journal.cli.think.activity.routing = घोषणा ठीक करें और इस मूल खंड को फिर प्रोसेस करें।

journal.cli.think.activity.row.missing = गतिविधि की पंक्ति मौजूद नहीं है: { $path }

journal.cli.think.activity.settled = { $facet }/{ $activity } का काम पूरा है। यह गतिविधि { $provider } की एक कसरत से आई है। यह शरीर का डेटा है और इस पर आगे कोई प्रोसेसिंग नहीं होती।

journal.cli.think.activity.state = गतिविधि की स्थिति नहीं सहेजी गई: { $error }

journal.cli.think.activity.state.segment = { $segment }: गतिविधि की स्थिति नहीं सहेजी गई: { $error }

journal.cli.think.activity.work.malformed = गतिविधि के काम का रिकॉर्ड अमान्य है: { $path }

journal.cli.think.activity.work.pending = गतिविधि का काम बाकी है: { $failures }

journal.cli.think.activity.work.running = गतिविधि के पिछले इनपुट पर अभी काम चल रहा है

journal.cli.think.activity.work.unreadable = गतिविधि का काम { $path } पढ़ा नहीं जा सका: { $error }

journal.cli.think.activity.work.version = गतिविधि के काम का यह वर्शन समर्थित नहीं है

journal.cli.think.argument.integer = आर्ग्युमेंट { $option }: अमान्य पूर्णांक मान

journal.cli.think.argument.unknown = अपरिचित आर्ग्युमेंट: { $argument }

journal.cli.think.argument.value = आर्ग्युमेंट { $option }: एक मान चाहिए

journal.cli.think.cancelled = विश्लेषण रद्द हुआ

journal.cli.think.daily.blockers.more = { $names }, और +{ $count }

journal.cli.think.daily.incomplete = { $units ->
    [one] { $blockers ->
    [one] { $phase } (अधूरे दैनिक काम: { $units }; खंडों की बची रुकावटें: { $blockers }{ $details })
    *[other] { $phase } (अधूरे दैनिक काम: { $units }; खंडों की बची रुकावटें: { $blockers }{ $details })
    }
    *[other] { $blockers ->
    [one] { $phase } (अधूरे दैनिक काम: { $units }; खंडों की बची रुकावटें: { $blockers }{ $details })
    *[other] { $phase } (अधूरे दैनिक काम: { $units }; खंडों की बची रुकावटें: { $blockers }{ $details })
    }
    }

journal.cli.think.daily.incomplete.record = { $phase } (अधूरे दैनिक काम: { $units }; खंडों की बची रुकावटें: { $blockers }{ $details })

journal.cli.think.daily.inputs.changed = पूरे दिन की प्रोसेसिंग के दौरान मूल इनपुट बदल गया

journal.cli.think.daily.location.packet = दिन की स्थान जानकारी फिर इस्तेमाल करने के लिए कोई पैकेट सहेजा नहीं गया है

journal.cli.think.daily.location.read = दिन की स्थान जानकारी पढ़ी नहीं जा सकी

journal.cli.think.daily.snapshot.changed = तैयारी से पहले दिन का साक्ष्य बदल गया

journal.cli.think.daily.snapshot.changed.after = तैयारी के दौरान दिन का साक्ष्य या अनुबंध बदल गया

journal.cli.think.daily.snapshot.freeze = दिन के इनपुट की तैयारी: { $error }

journal.cli.think.daily.snapshot.parent = प्रोसेसिंग काम के रूट की तुरंत ऊपर की डायरेक्टरी नहीं है

journal.cli.think.daily.snapshot.removed = तैयारी के दौरान दिन का प्रोसेसिंग काम हटा दिया गया

journal.cli.think.error = { $command }: { $message }

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.health.day.invalid = दिन { $day } अमान्य है। { $date_format } चाहिए।

journal.cli.think.health.directory = डायरेक्टरी { $path } पढ़ी नहीं जा सकी: { $detail }

journal.cli.think.health.marker = सिस्टम की स्थिति के संकेतक में त्रुटि: { $detail }

journal.cli.think.health.marker.atomic = सिस्टम की स्थिति का संकेतक प्रकाशित नहीं हो सका: { $error }

journal.cli.think.health.marker.fingerprint = सिस्टम की स्थिति के संकेतक का फ़िंगरप्रिंट नहीं पढ़ा जा सका: { $detail }

journal.cli.think.health.marker.io = { $path } पर सिस्टम की स्थिति के संकेतक में I/O त्रुटि: { $error }

journal.cli.think.health.marker.lock = सिस्टम की स्थिति के संकेतक का लॉक नहीं मिला: { $error }

journal.cli.think.health.marker.malformed = सिस्टम की स्थिति का संकेतक अमान्य है: { $path }

journal.cli.think.health.marker.stream = डेटा स्ट्रीम में सिस्टम की स्थिति का संकेतक अमान्य है

journal.cli.think.health.metadata = फ़ाइल { $path } का मेटाडेटा नहीं पढ़ा जा सका: { $detail }

journal.cli.think.health.progress.unreadable = खंड की प्रगति में ऐसे रिकॉर्ड हैं जिन्हें पढ़ा नहीं जा सका

journal.cli.think.health.read = जर्नल में I/O त्रुटि: { $detail }

journal.cli.think.health.source = सिस्टम की स्थिति के लॉग के डेटा स्रोत में त्रुटि: { $detail }

journal.cli.think.help = इस्तेमाल: { $syntax }

journal.cli.think.host.sense.missing = होस्ट किया गया Sense चलाने वाला घटक उपलब्ध नहीं है

journal.cli.think.intent.gone = हटाने का अनुरोध अब प्रतीक्षा में नहीं है

journal.cli.think.log.activity.join = { $command }: देर से आए { $day }/{ $segment } को उसकी खुली गतिविधि में जोड़ा गया

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } से लाइव गतिविधि की स्थिति आगे नहीं बढ़ती

journal.cli.think.log.activity.replay = { $command }: देर से आए { $day }/{ $segment } को उसकी स्ट्रीम के दिन के साथ फिर चलाया जाता है

journal.cli.think.log.activity.turn = { $stream } की गतिविधि की स्थिति अपनी बारी (लॉक) के बिना आगे बढ़ रही है: { $error }

journal.cli.think.log.budget = विश्लेषण का नतीजा ऑपरेशनल लॉग रिकॉर्ड की सीमा से बड़ा है

journal.cli.think.log.cadence.read = दोहराव के शेड्यूल की स्थिति लोड नहीं हो सकी: { $error }

journal.cli.think.log.cadence.set.aside = दोहराव के शेड्यूल की स्थिति लोड नहीं हो सकी। क्षतिग्रस्त फ़ाइल अलग रखी गई।

journal.cli.think.log.daily.search = दैनिक विश्लेषण से पहले खोज का काम जाँचा नहीं जा सका: { $error }

journal.cli.think.log.day.format = दिन { $date_format } फ़ॉर्मैट में होना चाहिए

journal.cli.think.log.day.local = अमान्य स्थानीय दिन

journal.cli.think.log.display.metadata = { $path } का डिस्प्ले मेटाडेटा सहेजा नहीं जा सका: { $error }

journal.cli.think.log.failed = विश्लेषण का लॉग { $path } विफल रहा: { $detail }

journal.cli.think.log.failure.lock = विश्लेषण लॉग की विफलता का लॉक पैनिक के बाद इस्तेमाल नहीं हो सकता

journal.cli.think.log.held.release = { $segment } के लिए रोके गए { $name } पर से रोक नहीं हट सकी: { $error }

journal.cli.think.log.lock = विश्लेषण लॉग का लॉक पैनिक के बाद इस्तेमाल नहीं किया जा सकता

journal.cli.think.log.name.answers = नामों के जवाब: { $answers } बदले, { $judged } गतिविधियाँ फिर परखी गईं, { $changed } बदलीं, { $waiting } प्रतीक्षा में

journal.cli.think.log.provider = { $left ->
    [one] विश्लेषण प्रदाता उपलब्ध नहीं है। अगले रन तक { $left } खंड की प्रतीक्षा रहेगी।
    *[other] विश्लेषण प्रदाता उपलब्ध नहीं है। अगले रन तक { $left } खंडों की प्रतीक्षा रहेगी।
    }

journal.cli.think.log.provider.record = विश्लेषण प्रदाता उपलब्ध नहीं है। अगले रन के लिए प्रतीक्षा में खंड: { $left }

journal.cli.think.log.reconciliation = दोबारा कोशिशों का मिलान विफल रहा: { $error }

journal.cli.think.log.segment.turn = { $day }/{ $segment } का विश्लेषण अपनी बारी (लॉक) के बिना चल रहा है: { $error }

journal.cli.think.log.work.discovery = work discovery: pass took { $elapsed } ms over { $inspected } of { $days } days; ranked { $handed } tasks for the queue

journal.cli.think.markdown.entities = Sense की पहचानी गई इकाइयाँ

journal.cli.think.markdown.entity = { $kind } — { $name } (role={ $role }, source={ $source }) — { $context }

journal.cli.think.markdown.object.both = { $frames ->
    [one] { $photos ->
    [one] { $class }: { $frames } फ़्रेम और { $photos } फ़ोटो में
    *[other] { $class }: { $frames } फ़्रेम और { $photos } फ़ोटो में
    }
    *[other] { $photos ->
    [one] { $class }: { $frames } फ़्रेम और { $photos } फ़ोटो में
    *[other] { $class }: { $frames } फ़्रेम और { $photos } फ़ोटो में
    }
    }

journal.cli.think.markdown.object.both.maximum = { $frames ->
    [one] { $photos ->
    [one] { $class }: { $frames } फ़्रेम और { $photos } फ़ोटो में, एक बार में ज़्यादा से ज़्यादा { $most }
    *[other] { $class }: { $frames } फ़्रेम और { $photos } फ़ोटो में, एक बार में ज़्यादा से ज़्यादा { $most }
    }
    *[other] { $photos ->
    [one] { $class }: { $frames } फ़्रेम और { $photos } फ़ोटो में, एक बार में ज़्यादा से ज़्यादा { $most }
    *[other] { $class }: { $frames } फ़्रेम और { $photos } फ़ोटो में, एक बार में ज़्यादा से ज़्यादा { $most }
    }
    }

journal.cli.think.markdown.object.frames = { $frames ->
    [one] { $class }: { $frames } फ़्रेम में
    *[other] { $class }: { $frames } फ़्रेम में
    }

journal.cli.think.markdown.object.frames.maximum = { $frames ->
    [one] { $class }: { $frames } फ़्रेम में, एक बार में ज़्यादा से ज़्यादा { $most }
    *[other] { $class }: { $frames } फ़्रेम में, एक बार में ज़्यादा से ज़्यादा { $most }
    }

journal.cli.think.markdown.object.photos = { $photos ->
    [one] { $class }: { $photos } फ़ोटो में
    *[other] { $class }: { $photos } फ़ोटो में
    }

journal.cli.think.markdown.object.photos.maximum = { $photos ->
    [one] { $class }: { $photos } फ़ोटो में, एक बार में ज़्यादा से ज़्यादा { $most }
    *[other] { $class }: { $photos } फ़ोटो में, एक बार में ज़्यादा से ज़्यादा { $most }
    }

journal.cli.think.markdown.objects = वस्तुएँ

journal.cli.think.markdown.partial.counts = शामिल नहीं हैं: { $details }

journal.cli.think.markdown.partial.input = शामिल नहीं हुआ: कुछ इनपुट के लिए जगह नहीं थी। यह नतीजा इनपुट के एक हिस्से से लिखा गया।

journal.cli.think.markdown.partial.story = यह कहानी और इसके साथ सहेजी गई सामग्री पूरी गतिविधि के बजाय उसके एक हिस्से से लिखी गई है।

journal.cli.think.markdown.quotes = उद्धरण

journal.cli.think.markdown.sense.entities = ### पहचानी गई इकाइयाँ

journal.cli.think.markdown.sense.facets = ### पहलू

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **वक्ता:** { $names }

journal.cli.think.markdown.speaker = वक्ता { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · टर्मिनल

journal.cli.think.markdown.terminal.notice = आपके टर्मिनल में दिखा टेक्स्ट। यह बताता है कि क्या दिखा, यह नहीं कि आपने क्या किया, पढ़ा या टाइप किया। पासवर्ड और अन्य गोपनीय जानकारी छिपाना पूरी कोशिश भर होता है; स्क्रीन विवरण में आप जो शामिल न करने को चुनते हैं, वह इस टेक्स्ट से नहीं हटता।

journal.cli.think.markdown.topics = विषय

journal.cli.think.outcome.completed = { $command }: { $count } पूरे हुए

journal.cli.think.outcome.failed = { $command }: { $count } विफल रहे

journal.cli.think.phase.daily.prerequisites = दैनिक काम उन खंडों की प्रतीक्षा में है जिन पर वह निर्भर है

journal.cli.think.phase.exit = एग्ज़िट कोड { $code }

journal.cli.think.phase.segment.prerequisites = खंड की ज़रूरी पूर्वशर्तें बदल गईं

journal.cli.think.plan.activity.count = खंड: { $segments }

journal.cli.think.plan.activity.empty = गतिविधि के प्रकार '{ $kind }' से कोई एजेंट मेल नहीं खाता

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] दिन { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (रीफ़्रेश)
    *[ordinary] दिन { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
    }

journal.cli.think.plan.activity.missing = दिन { $day } को पहलू '{ $facet }' में गतिविधि { $activity } नहीं मिली

journal.cli.think.plan.activity.type = प्रकार:     { $kind }

journal.cli.think.plan.cadence = दिन { $day } — तय अंतराल पर चलने वाले एजेंट

journal.cli.think.plan.cadence.fire = { $segments ->
    [one] { $activities ->
    [one] चलाएँ  { $name } — समयावधि: { $segments } खंड, गतिविधियाँ: { $activities }
    *[other] चलाएँ  { $name } — समयावधि: { $segments } खंड, गतिविधियाँ: { $activities }
    }
    *[other] { $activities ->
    [one] चलाएँ  { $name } — समयावधि: { $segments } खंड, गतिविधियाँ: { $activities }
    *[other] चलाएँ  { $name } — समयावधि: { $segments } खंड, गतिविधियाँ: { $activities }
    }
    }

journal.cli.think.plan.cadence.fire.record = चलाएँ  { $name } — समयावधि: { $segments } खंड, गतिविधियाँ: { $activities }

journal.cli.think.plan.cadence.idle = { $name } नहीं चलेगा — पिछली बार के बाद कोई नया काम नहीं है

journal.cli.think.plan.cadence.skip = छोड़ें  { $name } — अंतराल पूरा नहीं हुआ ({ $seconds }s < { $minutes }m)

journal.cli.think.plan.day = दिन { $day }

journal.cli.think.plan.day.refresh = दिन { $day } (रीफ़्रेश)

journal.cli.think.plan.day.segment = दिन { $day } खंड { $segment }

journal.cli.think.plan.day.segment.refresh = दिन { $day } खंड { $segment } (रीफ़्रेश)

journal.cli.think.plan.empty.cadence = शेड्यूल के लिए कोई प्रॉम्प्ट नहीं: { $cadence }

journal.cli.think.plan.empty.weekly = शेड्यूल के लिए कोई प्रॉम्प्ट नहीं: { $weekly }

journal.cli.think.plan.flush = दिन { $day } { $flush_flag } खंड { $segment }

journal.cli.think.plan.flush.empty = कोई एजेंट फ़्लश के लिए योग्य नहीं है

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] जनरेटर  { $name }
    *[agent] एजेंट  { $name }
    }

journal.cli.think.plan.idle = निष्क्रिय खंड: सिर्फ़ खाली रिकॉर्ड लिखें (जब तक { $refresh_flag } न दिया जाए)

journal.cli.think.plan.orchestrator = Sense संयोजक (क्रमवार):

journal.cli.think.plan.post.indexer = बाद का चरण: { $command }

journal.cli.think.plan.post.stats = बाद का चरण: { $command }

journal.cli.think.plan.pre = पहले का चरण:  { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = प्राथमिकता { $priority }:

journal.cli.think.plan.reprocess = { $count ->
    [one] दिन { $day } — { $count } खंड फिर प्रोसेस करें
    *[other] दिन { $day } — { $count } खंड फिर प्रोसेस करें
    }

journal.cli.think.plan.reprocess.record = दिन { $day } — { $count } खंड फिर प्रोसेस करें

journal.cli.think.plan.schedule.empty = शेड्यूल के लिए कोई प्रॉम्प्ट नहीं: { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = { $name } छोड़ें — कोई गतिविधि नहीं: { $facets }

journal.cli.think.plan.state = गतिविधि की स्टेट मशीन: हर खंड पर अपडेट होती है

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (मौजूद) — सक्रिय खंडों के लिए हमेशा
    [new] { $step }. { $name } ({ $kind }/{ $format }) (नया) — सक्रिय खंडों के लिए हमेशा
    *[plain] { $step }. { $name } ({ $kind }/{ $format }) — सक्रिय खंडों के लिए हमेशा
    }

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (मौजूद) — अगर बातचीत का टेक्स्ट है (इस पर खंड की प्रोसेसिंग कभी नहीं रुकती)
    [new] { $step }. { $name } ({ $kind }/{ $format }) (नया) — अगर बातचीत का टेक्स्ट है (इस पर खंड की प्रोसेसिंग कभी नहीं रुकती)
    *[plain] { $step }. { $name } ({ $kind }/{ $format }) — अगर बातचीत का टेक्स्ट है (इस पर खंड की प्रोसेसिंग कभी नहीं रुकती)
    }

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (मौजूद) — अगर { $recommend_screen_record } है
    [new] { $step }. { $name } ({ $kind }/{ $format }) (नया) — अगर { $recommend_screen_record } है
    *[plain] { $step }. { $name } ({ $kind }/{ $format }) — अगर { $recommend_screen_record } है
    }

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (मौजूद) — ज़रूरी
    [new] { $step }. { $name } ({ $kind }/{ $format }) (नया) — ज़रूरी
    *[plain] { $step }. { $name } ({ $kind }/{ $format }) — ज़रूरी
    }

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (मौजूद), अगर ऑडियो एम्बेडिंग हैं
    [new] { $step }. { $name } ({ $kind }/{ $format }) (नया), अगर ऑडियो एम्बेडिंग हैं
   *[plain] { $step }. { $name } ({ $kind }/{ $format }), अगर ऑडियो एम्बेडिंग हैं
}

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] जनरेटर  { $name }/{ $facet } (मौजूद)
    [generator_new] जनरेटर  { $name }/{ $facet } (नया)
    [generator_plain] जनरेटर  { $name }/{ $facet }
    [agent_existing] एजेंट  { $name }/{ $facet } (मौजूद)
    [agent_new] एजेंट  { $name }/{ $facet } (नया)
    *[agent_plain] एजेंट  { $name }/{ $facet }
    }

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] जनरेटर  { $name } (मौजूद)
    [generator_new] जनरेटर  { $name } (नया)
    [generator_plain] जनरेटर  { $name }
    [agent_existing] एजेंट  { $name } (मौजूद)
    [agent_new] एजेंट  { $name } (नया)
    *[agent_plain] एजेंट  { $name }
    }

journal.cli.think.plan.total = { $total ->
    [one] कुल एजेंट: { $total }
    *[other] कुल एजेंट: { $total }
    }

journal.cli.think.plan.total.record = कुल एजेंट: { $total }

journal.cli.think.plan.weekly = दिन { $day } — साप्ताहिक एजेंट

journal.cli.think.preflight.disk = आपके जर्नल की डिस्क में जगह नहीं बची ({ $detail })। ठीक करने के लिए उस डिस्क में जगह खाली करें और जर्नल फिर शुरू करें।

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }। सुपरवाइज़र के ज़रिए चलाएँ या उस प्रोसेस को ठीक से बंद करें।

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }। सुपरवाइज़र के ज़रिए चलाएँ या मौजूदा प्रोसेस को ठीक से बंद करें।

journal.cli.think.priority.environment = काम की प्राथमिकता अमान्य है: { $error }

journal.cli.think.priority.syntax = काम की प्राथमिकता अमान्य है। 1–6 की श्रेणी और डेटा स्रोत का समय चाहिए।

journal.cli.think.repair.segment.missing = सुधार के लिए खंड मौजूद नहीं है

journal.cli.think.reprocess.record = दोबारा प्रोसेसिंग का नतीजा दर्ज नहीं हो सका: { $error }

journal.cli.think.retry.activity.changed = गतिविधि की दोबारा कोशिश की अनुमति बदल गई

journal.cli.think.retry.activity.released = गतिविधि अब अलग नहीं रखी गई है

journal.cli.think.retry.daily.changed = दैनिक दोबारा कोशिश की अनुमति बदल गई

journal.cli.think.retry.daily.missing = दैनिक अनुमति मौजूद नहीं है

journal.cli.think.retry.daily.released = दैनिक काम पर अब रोक नहीं है

journal.cli.think.retry.daily.terminal.missing = दैनिक अंतिम स्थिति का रिकॉर्ड मौजूद नहीं है

journal.cli.think.retry.daily.unresolved = दैनिक दोबारा कोशिश का नतीजा अभी तय नहीं हुआ है

journal.cli.think.retry.daily.unused = दैनिक रिकॉर्ड लिखने वाले घटक ने दोबारा कोशिश की अनुमति का इस्तेमाल नहीं किया

journal.cli.think.retry.day.mismatch = दोबारा कोशिश का दिन मेल नहीं खाता

journal.cli.think.retry.evidence.missing = दोबारा कोशिश का साक्ष्य मौजूद नहीं है

journal.cli.think.retry.permission.changed = दोबारा कोशिश की अनुमति बदल गई

journal.cli.think.retry.raw.coordinate.invalid = नेटिव दोबारा कोशिश का कोऑर्डिनेट अमान्य है

journal.cli.think.retry.raw.coordinate.utf8 = दोबारा कोशिश का कोऑर्डिनेट UTF8 में नहीं है

journal.cli.think.retry.raw.fingerprint.invalid = नेटिव विफलता के इनपुट का फ़िंगरप्रिंट अमान्य है

journal.cli.think.retry.raw.handler.missing = नेटिव विफलता का कोई हैंडलर नहीं है

journal.cli.think.retry.raw.header.incomplete = नेटिव प्रोसेसिंग का हेडर अधूरा है

journal.cli.think.retry.raw.header.kind = नेटिव प्रोसेसिंग का हेडर ऑब्जेक्ट नहीं है

journal.cli.think.retry.raw.kind = यह नेटिव विश्लेषण नहीं है

journal.cli.think.retry.raw.parent.missing = नेटिव आउटपुट की कोई ठीक ऊपर की डायरेक्टरी नहीं है

journal.cli.think.retry.raw.permission.unused = नेटिव रिकॉर्ड लिखने वाले घटक ने दोबारा कोशिश की अनुमति का इस्तेमाल नहीं किया

journal.cli.think.retry.raw.receipt.changed = नेटिव अंतिम स्थिति की पुष्टि बदल गई

journal.cli.think.retry.raw.receipt.missing = नेटिव अंतिम स्थिति की पुष्टि मौजूद नहीं है

journal.cli.think.retry.raw.receipt.unpublished = नेटिव रिकॉर्ड लिखने वाले घटक ने इस दोबारा कोशिश की अंतिम स्थिति की पुष्टि प्रकाशित नहीं की है

journal.cli.think.retry.raw.receipt.unreadable = नेटिव अंतिम स्थिति की पुष्टि पढ़ी नहीं जा सकी

journal.cli.think.retry.raw.record.malformed = नेटिव प्रोसेसिंग रिकॉर्ड अमान्य है

journal.cli.think.retry.raw.released = नेटिव आउटपुट पर अब रोक नहीं है

journal.cli.think.retry.raw.schema.unknown = नेटिव प्रोसेसिंग स्कीमा पहचाना नहीं गया

journal.cli.think.retry.raw.source.invalid = नेटिव विफलता में कोई सुरक्षित मूल फ़ाइल का नाम नहीं है

journal.cli.think.retry.raw.source.mismatch = नेटिव विफलता का मूल डेटा उसके आउटपुट से मेल नहीं खाता

journal.cli.think.retry.segment.changed = खंड की दोबारा कोशिश की अनुमति बदल गई

journal.cli.think.retry.talent.disabled = रोका गया प्रोसेसिंग का काम अब चालू नहीं है

journal.cli.think.retry.talent.dispatch = रोका गया प्रोसेसिंग का काम नहीं भेजा जा सका

journal.cli.think.retry.talent.segment.missing = खंड अब मौजूद नहीं है

journal.cli.think.retry.talent.skipped = रोके गए प्रोसेसिंग के काम की दोबारा कोशिश नहीं हो सकी

journal.cli.think.routing.log.malformed = सिस्टम की स्थिति के अमान्य लॉग से रूटिंग की रिकवरी नहीं पढ़ी जा सकी

journal.cli.think.routing.source.invalid = रखा गया रूटिंग डेटा स्रोत अमान्य है

journal.cli.think.segment.ambiguous = { $count ->
    [one] खंड { $day }/{ $segment } अस्पष्ट है। इस नाम की स्ट्रीम: { $count }
    *[other] खंड { $day }/{ $segment } अस्पष्ट है। इस नाम की स्ट्रीम: { $count }
    }

journal.cli.think.sense.complete = बैच प्रोसेसिंग पूरी हुई

journal.cli.think.sense.config.concurrency = sense: { $handler }.{ $setting } अमान्य है। डिफ़ॉल्ट 1 इस्तेमाल होगा।

journal.cli.think.sense.config.read = sense: जर्नल का कॉन्फ़िगरेशन उपलब्ध नहीं है: { $error }

journal.cli.think.sense.config.runtime = sense: { $handler }.{ $setting } अमान्य है। डिफ़ॉल्ट { $seconds }s इस्तेमाल होगा।

journal.cli.think.sense.conflict = { $sense_batch_flag } को { $options } के साथ नहीं चला सकते

journal.cli.think.sense.day = { $sense_batch_flag } के लिए { $day_flag } ज़रूरी है

journal.cli.think.sense.day.missing = दिन की डायरेक्टरी नहीं मिली: { $path }

journal.cli.think.sense.deferred = { $quantity ->
    [one] बैच की प्रोसेसिंग टली। { $ran } में से प्रतीक्षा में हैंडलर: { $deferred }। अधूरी फ़ाइलों के लिए फिर कोशिश होगी।
    *[other] बैच की प्रोसेसिंग टली। { $ran } में से प्रतीक्षा में हैंडलर: { $deferred }। अधूरी फ़ाइलों के लिए फिर कोशिश होगी।
    }

journal.cli.think.sense.dry.empty = प्रोसेसिंग के लिए कोई बाकी फ़ाइल नहीं मिली

journal.cli.think.sense.dry.would.process = { $quantity ->
    [one] प्रोसेस होने वाली फ़ाइलों की गिनती: { $count } ({ $breakdown }):
    *[other] प्रोसेस होने वाली फ़ाइलों की गिनती: { $count } ({ $breakdown }):
    }

journal.cli.think.sense.error.delete = { $path } मिटाया नहीं जा सका: { $error }

journal.cli.think.sense.error.deleted.dirty = दोबारा प्रोसेसिंग ने { $path } हटाया, पर दिन { $day } को बदला हुआ स्थायी रूप से चिह्नित नहीं कर सकी: { $detail }

journal.cli.think.sense.error.failed = { $ran } चले, उनमें से { $failed } विफल रहे

journal.cli.think.sense.error.held = दिन { $day } का Sense बैच चलाने का लॉक दूसरे प्रोसेस के पास है

journal.cli.think.sense.error.join = Sense वर्कर ठीक से बंद नहीं हुआ

journal.cli.think.sense.error.lease = Sense बैच के लॉक में त्रुटि: { $error }

journal.cli.think.sense.error.runtime = बैच का callosum रनटाइम उपलब्ध नहीं है

journal.cli.think.sense.error.scan = { $path } स्कैन नहीं हो सका: { $error }

journal.cli.think.sense.error.timeout = Sense बैच { $duration } के बाद समय सीमा पर रुक गया

journal.cli.think.sense.files = { $quantity ->
    [one] प्रोसेसिंग के लिए मिली बाकी फ़ाइलों की गिनती: { $count } ({ $extensions })
    *[other] प्रोसेसिंग के लिए मिली बाकी फ़ाइलों की गिनती: { $count } ({ $extensions })
    }

journal.cli.think.sense.interrupted.write = { $path } में { $event } इवेंट दर्ज नहीं हो सका: { $error }

journal.cli.think.sense.lease.skip = दिन { $day } का Sense बैच लॉक है, इसलिए बैच की फ़ाइलों पर काम नहीं होगा

journal.cli.think.sense.nothing = { $path } में प्रोसेसिंग के लिए कोई बाकी फ़ाइल नहीं मिली

journal.cli.think.sense.priority.encoding = { $variable } में अमान्य UTF-8 है

journal.cli.think.sense.processing.day = { $quantity ->
    [one] दिन { $day } की फ़ाइलों की प्रोसेसिंग जारी है। एक साथ चलने वाले काम: { $jobs }
    *[other] दिन { $day } की फ़ाइलों की प्रोसेसिंग जारी है। एक साथ चलने वाले काम: { $jobs }
    }

journal.cli.think.sense.processing.segment = { $quantity ->
    [one] दिन { $day } की फ़ाइलों की प्रोसेसिंग जारी है (खंड: { $segment })। एक साथ चलने वाले काम: { $jobs }
    *[other] दिन { $day } की फ़ाइलों की प्रोसेसिंग जारी है (खंड: { $segment })। एक साथ चलने वाले काम: { $jobs }
    }

journal.cli.think.sense.refused = Sense बैच चलाने से इनकार: { $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
    [one] मिटाई गई आउटपुट फ़ाइलों की गिनती: { $count }
    *[other] मिटाई गई आउटपुट फ़ाइलों की गिनती: { $count }
    }

journal.cli.think.sense.reprocess.deleted.file = मिटाया गया: { $path }

journal.cli.think.sense.reprocess.dry.empty = मिटाने के लिए कोई फ़ाइल नहीं है

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
    [one] मिटाई जाने वाली आउटपुट फ़ाइलों की गिनती: { $count }:
    *[other] मिटाई जाने वाली आउटपुट फ़ाइलों की गिनती: { $count }:
    }

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
    [one] "दूसरी आवाज़ें शामिल न करें" चालू करने से पहले बनी बातचीत का टेक्स्ट रखा गया (गिनती: { $count })। फिर प्रोसेस करने के लिए वह सेटिंग बंद करें।
    *[other] "दूसरी आवाज़ें शामिल न करें" चालू करने से पहले बने बातचीत के टेक्स्ट रखे गए (गिनती: { $count })। फिर प्रोसेस करने के लिए वह सेटिंग बंद करें।
    }

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
    [one] "दूसरी आवाज़ें शामिल न करें" चालू रहते बनी आउटपुट फ़ाइल रखी गई (गिनती: { $count })। इसे फिर प्रोसेस नहीं किया जाता।
    *[other] "दूसरी आवाज़ें शामिल न करें" चालू रहते बनी आउटपुट फ़ाइलें रखी गईं (गिनती: { $count })। इन्हें फिर प्रोसेस नहीं किया जाता।
    }

journal.cli.think.sense.retry.changed = नेटिव दोबारा कोशिश के इनपुट बदल गए

journal.cli.think.sense.retry.handler = नेटिव दोबारा कोशिश का अज्ञात हैंडलर

journal.cli.think.sense.retry.kind = दोबारा कोशिश नेटिव विश्लेषण की नहीं है

journal.cli.think.sense.retry.mismatch = नेटिव विफलता का हैंडलर अपने डेटा स्रोत से मेल नहीं खाता

journal.cli.think.sense.worker.authority = { $handler } को लॉन्च करने का अधिकार प्रबंधित नहीं था

journal.cli.think.sense.worker.deferred = टाला गया (एग्ज़िट { $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } का एग्ज़िट { $code }

journal.cli.think.sense.worker.failed = विफल (एग्ज़िट { $code })

journal.cli.think.sense.worker.launch = { $handler } का प्रोसेस शुरू नहीं हुआ

journal.cli.think.sense.worker.launch.failed = sense: { $handler } शुरू नहीं हुआ: { $error }

journal.cli.think.sense.worker.log.tail = sense: हैंडलर का डायग्नोस्टिक log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: हैंडलर का डायग्नोस्टिक log={ $log } पढ़ा नहीं जा सका: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } अधूरे आउटपुट के साथ 0 पर बंद हुआ (विश्लेषण का आउटपुट अधूरा है): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } सामान्य आउटपुट फ़ाइल दिए बिना 0 पर बंद हुआ: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } अधूरे आउटपुट के साथ 0 पर बंद हुआ ({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } पढ़ने लायक आउटपुट दिए बिना 0 पर बंद हुआ। { $path }: { $error }

journal.cli.think.sense.worker.pool = { $handler } का पूल उपलब्ध नहीं है

journal.cli.think.sense.worker.program.executable = { $handler } डिस्पैचर का current_exe विफल रहा: { $error }

journal.cli.think.sense.worker.program.missing = { $handler } डिस्पैचर मौजूद नहीं है: { $path }

journal.cli.think.sense.worker.program.nonexecutable = { $handler } डिस्पैचर चलाने योग्य नहीं है: { $path }

journal.cli.think.sense.worker.program.nonregular = { $handler } डिस्पैचर फ़ाइल नहीं है: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: process-tree-not-reaped handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: प्रबंधित तरीके से बंद करना विफल रहा handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler } watchdog_timeout { $seconds }s के बाद

journal.cli.think.sense.worker.watchdog = वॉचडॉग या प्रोसेस की प्रतीक्षा विफल रही

journal.cli.think.settle.save = गतिविधि की अंतिम स्थिति सहेजी नहीं गई: { $error }

journal.cli.think.updated.capability = बाकी काम निपटाने की सुविधा इस प्लेटफ़ॉर्म पर उपलब्ध नहीं है

journal.cli.think.updated.conflict = { $updated_flag } को { $options } के साथ नहीं चला सकते

journal.cli.think.updated.io = { $path } पर बाकी काम निपटाने की I/O प्रक्रिया विफल रही: { $error }

journal.cli.think.updated.marker = बाकी काम निपटाने के संकेतक में त्रुटि: { $error }

journal.cli.think.updated.path = बाकी काम निपटाने के लिए जर्नल के पाथ में त्रुटि: { $error }

journal.cli.think.updated.state = बाकी काम निपटाने की स्थिति अमान्य है: { $detail }

journal.cli.think.usage.error = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } को { $segment_flag }, { $segments_flag } या { $flush_flag } के साथ नहीं चला सकते

journal.cli.think.validation.activity.requires.day = { $activity_flag } के लिए { $day_flag } ज़रूरी है

journal.cli.think.validation.activity.requires.facet = { $activity_flag } के लिए { $facet_flag } ज़रूरी है

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } को { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag } या { $weekly_flag } के साथ नहीं चला सकते

journal.cli.think.validation.daily.only = { $daily_only_flag } के लिए { $day_flag } ज़रूरी है। इसे विश्लेषण के किसी दूसरे मोड के साथ नहीं चला सकते।

journal.cli.think.validation.facet.requires.activity = { $facet_flag } के लिए { $activity_flag } ज़रूरी है

journal.cli.think.validation.flush.incompatible = { $flush_flag } को { $segments_flag } या { $refresh_flag } के साथ नहीं चला सकते

journal.cli.think.validation.flush.requires.segment = { $flush_flag } के लिए { $segment_flag } ज़रूरी है

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0 को कई वर्कर वाले { $segments_flag } के साथ नहीं चला सकते। { $jobs_flag } में धनात्मक सीमा या { $segment_workers_flag } 1 दें।

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } को { $activity_flag } के साथ नहीं चला सकते

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } को { $refresh_flag } के साथ नहीं चला सकते

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } के लिए { $activity_flag } ज़रूरी है

journal.cli.think.validation.repair.segment = { $repair_segment_flag } के लिए { $day_flag } और { $segment_flag } ज़रूरी हैं। इसे विश्लेषण के किसी दूसरे मोड के साथ नहीं चला सकते।

journal.cli.think.validation.retry.unit = { $retry_unit_flag } के लिए { $day_flag } और { $retry_cause_flag } ज़रूरी हैं। विश्लेषण का कोई दूसरा मोड न दें।

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } 1 और 32 के बीच होना चाहिए

journal.cli.think.validation.segments.incompatible = { $segments_flag } को { $segment_flag } या { $facet_flag } के साथ नहीं चला सकते

journal.cli.think.validation.settle.incompatible = { $settle_flag } को { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag } या { $cadence_flag } के साथ नहीं चला सकते

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } को { $segment_flag }, { $segments_flag }, { $activity_flag } या { $flush_flag } के साथ नहीं चला सकते

journal.cli.think.validation.work.intent = { $work_intent_flag } के लिए दैनिक काम शुरू से चलाने का अनुरोध ज़रूरी है

journal.cli.think.wait.cortex = cortex की प्रतीक्षा विफल रही: { $error }

journal.cli.think.wait.failed = प्रतीक्षा विफल रही: { $error }

journal.cli.transcribe.audio.directory = ऑडियो फ़ाइल खंड की डायरेक्टरी ({ $pattern }) में होनी चाहिए, लेकिन उसकी ठीक ऊपर की डायरेक्टरी है: { $parent }

journal.cli.transcribe.audio.format = ऑडियो फ़ॉर्मैट { $extension } समर्थित नहीं है। समर्थित फ़ॉर्मैट: { $formats }

journal.cli.transcribe.audio.missing = ऑडियो फ़ाइल नहीं मिली।{ $line_break }  निरपेक्ष पाथ जाँचा:      { $absolute }{ $line_break }  जर्नल से सापेक्ष पाथ जाँचा: { $relative }

journal.cli.transcribe.backend.choice = आर्ग्युमेंट { $backend_flag }: अमान्य विकल्प: '{ $backend }' ({ $choices } में से चुनें)

journal.cli.transcribe.backend.duplicate = आर्ग्युमेंट { $backend_flag }: सिर्फ़ एक बार दे सकते हैं

journal.cli.transcribe.batch.day = { $count ->
    [one] { $verb }: पढ़े नहीं जा सके दिनों की गिनती: { $count }
    *[other] { $verb }: पढ़े नहीं जा सके दिनों की गिनती: { $count }
    }

journal.cli.transcribe.batch.day.record = { $verb }: पढ़े नहीं जा सके दिनों की गिनती: { $count }

journal.cli.transcribe.batch.failed = बोली को टेक्स्ट में बदलना: { $failed } विफल रहे

journal.cli.transcribe.claim.input.cancelled = प्रोसेसिंग के इनपुट का सत्यापन रद्द हुआ

journal.cli.transcribe.claim.input.changed.commit = आउटपुट प्रकाशित करने से पहले प्रोसेसिंग का इनपुट बदल गया

journal.cli.transcribe.claim.input.changed.open = खोलते समय प्रोसेसिंग का इनपुट बदल गया

journal.cli.transcribe.claim.input.changed.read = पढ़ते समय प्रोसेसिंग का इनपुट बदल गया

journal.cli.transcribe.claim.input.no.attempt = इनपुट से आउटपुट बनाने की कोई कोशिश नहीं है

journal.cli.transcribe.claim.input.not.file = प्रोसेसिंग का इनपुट सामान्य फ़ाइल नहीं है

journal.cli.transcribe.claim.lock.invalid = स्थायी लॉक की अमान्य प्रविष्टि { $name }

journal.cli.transcribe.claim.lock.missing = स्थायी लॉक की ठीक ऊपर की डायरेक्टरी नहीं है: { $path }

journal.cli.transcribe.claim.lock.mode = स्थायी लॉक की प्रविष्टि का मोड { $mode } है, 600 चाहिए: { $path }

journal.cli.transcribe.claim.lock.namespace = लॉक लेते समय स्थायी लॉक की प्रविष्टि बदल गई: { $path }

journal.cli.transcribe.claim.lock.parent.changed = लॉक लेते समय स्थायी लॉक की ठीक ऊपर की डायरेक्टरी बदल गई: { $path }

journal.cli.transcribe.claim.parent.missing = ठीक ऊपर की डायरेक्टरी मौजूद नहीं है

journal.cli.transcribe.claim.root.absent = जर्नल की मूल डायरेक्टरी मौजूद नहीं है

journal.cli.transcribe.claim.root.absolute = जर्नल की मूल डायरेक्टरी का पाथ निरपेक्ष होना चाहिए

journal.cli.transcribe.claim.root.ancestor = जर्नल की मानक मूल डायरेक्टरी के ऊपर एक डायरेक्टरी UTF-8 में नहीं है

journal.cli.transcribe.claim.root.canonical.absolute = जर्नल की मानक मूल डायरेक्टरी का पाथ निरपेक्ष नहीं है

journal.cli.transcribe.claim.root.changed = लॉक लेते समय जर्नल का डेटा स्रोत बदल गया

journal.cli.transcribe.claim.root.component = जर्नल की मानक मूल डायरेक्टरी के पाथ का अंतिम हिस्सा नहीं है

journal.cli.transcribe.claim.root.directory = जर्नल का मूल पाथ किसी डायरेक्टरी का नहीं है

journal.cli.transcribe.claim.root.invalid = जर्नल की अमान्य मूल डायरेक्टरी { $path }: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = जर्नल की मूल डायरेक्टरी { $path } समर्थित नहीं है: { $detail }

journal.cli.transcribe.claim.segment.not.covered = आउटपुट बनाने की इन कोशिशों में खंड शामिल नहीं है

journal.cli.transcribe.claim.target.name = लॉक के लक्ष्य का नाम मौजूद नहीं है

journal.cli.transcribe.config.backend = जर्नल के कॉन्फ़िगरेशन में { $key } अमान्य है। इनमें से एक चुनें: { $backends }

journal.cli.transcribe.error.asset.absent = मॉडल की गैर-खाली संसाधन फ़ाइल { $asset } नहीं मिली। यहाँ खोजा: { $paths }

journal.cli.transcribe.error.asset.digest = { $path } पर मॉडल संसाधन { $asset } का { $code_sha256 } { $actual } है, { $expected } चाहिए था

journal.cli.transcribe.error.asset.executable = मौजूदा एग्ज़ीक्यूटेबल तय नहीं हो सका: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } में मॉडल की गैर-खाली संसाधन फ़ाइल { $asset } उपलब्ध नहीं है

journal.cli.transcribe.error.audio.budget = { $path } ने डिकोड किए गए सैंपल की सीमा { $limit } पार की

journal.cli.transcribe.error.audio.corrupt = ऑडियो इनपुट { $path } क्षतिग्रस्त है: { $detail }

journal.cli.transcribe.error.audio.empty = ऑडियो इनपुट खाली है: { $path }

journal.cli.transcribe.error.audio.ffmpeg = { $path } के लिए { $code_ffmpeg } में त्रुटि: { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
    [one] { $flushed ->
    [one] { $path } के लिए सैंपल दर बदलने वाले घटक का फ़्लश { $iterations } चक्र के बाद भी पूरा नहीं हुआ (निकले सैंपल: { $flushed }; अब भी बचे: { $remaining })
    *[other] { $path } के लिए सैंपल दर बदलने वाले घटक का फ़्लश { $iterations } चक्र के बाद भी पूरा नहीं हुआ (निकले सैंपल: { $flushed }; अब भी बचे: { $remaining })
    }
    *[other] { $flushed ->
    [one] { $path } के लिए सैंपल दर बदलने वाले घटक का फ़्लश { $iterations } चक्रों के बाद भी पूरा नहीं हुआ (निकले सैंपल: { $flushed }; अब भी बचे: { $remaining })
    *[other] { $path } के लिए सैंपल दर बदलने वाले घटक का फ़्लश { $iterations } चक्रों के बाद भी पूरा नहीं हुआ (निकले सैंपल: { $flushed }; अब भी बचे: { $remaining })
    }
    }

journal.cli.transcribe.error.audio.io = { $path } के लिए { $code_i_o } में त्रुटि: { $error }

journal.cli.transcribe.error.audio.sample.rate = अमान्य { $code_wav } सैंपल दर: { $rate }

journal.cli.transcribe.error.audio.samples = { $path } से कोई ऑडियो सैंपल डिकोड नहीं हुआ

journal.cli.transcribe.error.audio.sidecar.create = साथ वाली { $code_f32le } फ़ाइल { $path } नहीं बन सकी: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = साथ वाली { $code_f32le } फ़ाइल { $path } सिंक नहीं हो सकी: { $error }

journal.cli.transcribe.error.audio.sidecar.write = साथ वाली { $code_f32le } फ़ाइल { $path } लिखी नहीं जा सकी: { $error }

journal.cli.transcribe.error.audio.stream = { $path } में कोई ऑडियो स्ट्रीम नहीं है

journal.cli.transcribe.error.audio.wav.size = { $samples ->
    [one] WAV डेटा { $riff_u32 } फ़ील्ड के लिए बहुत बड़ा है। सैंपल: { $samples }
    *[other] WAV डेटा { $riff_u32 } फ़ील्ड के लिए बहुत बड़ा है। सैंपल: { $samples }
    }

journal.cli.transcribe.error.backend.memory = कोई उपयोग योग्य { $code_stt } बैकएंड नहीं है (उपलब्ध मेमोरी: { $available }, स्थानीय न्यूनतम: { $floor })

journal.cli.transcribe.error.backend.platform = इस होस्ट प्लेटफ़ॉर्म पर { $code_stt } बैकएंड उपलब्ध नहीं है: { $backend }

journal.cli.transcribe.error.cancelled = प्रकाशित करने से पहले एम्बेडेड रनटाइम में बोली को टेक्स्ट में बदलने का काम रद्द हुआ

journal.cli.transcribe.error.claim = { $path } को टेक्स्ट में बदलने का लॉक नहीं मिला: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = गोपनीय ऑडियो प्रोसेसिंग बंद है

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = गोपनीय प्रोसेसिंग का रास्ता { $code_stt } बैकएंड { $backend } को रोकता है। मूल ऑडियो डिवाइस पर ही रहना चाहिए।

journal.cli.transcribe.error.confidential.failure = गोपनीय तरीके से बोली को टेक्स्ट में बदलना { $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = होस्ट किए गए { $code_stt } ने { $code_http } { $status } लौटाया

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = होस्ट किए गए { $code_stt } ने { $code_http } 401 लौटाया

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = गोपनीय प्रोसेसिंग में प्रवेश की जाँच विफल रही

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = सत्यापन प्रमाण का गोपनीय चैनल तैयार नहीं है

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = गोपनीय एंडपॉइंट का क्रेडेंशियल मौजूद नहीं है

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = गोपनीय प्रोसेसिंग के रास्ते पर कोई गोपनीय { $code_byo } एंडपॉइंट नहीं है

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = गोपनीय प्रोसेसिंग का रास्ता अब सक्रिय नहीं है

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = शब्द की एक प्रविष्टि खाली थी

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = शब्द की एक प्रविष्टि में ज़रूरी कुंजी मौजूद नहीं थी

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = शब्द की एक प्रविष्टि में `end` मौजूद नहीं था

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = शब्द की एक प्रविष्टि में `start` मौजूद नहीं था

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = शब्द की एक प्रविष्टि में `word` मौजूद नहीं था

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = शब्द की एक प्रविष्टि ऑब्जेक्ट नहीं थी

journal.cli.transcribe.error.confidential.word.contract = होस्ट किए गए { $code_stt } का जवाब विस्तृत { $code_json } अनुबंध का पालन नहीं करता: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = जवाब में words ऐरे मौजूद नहीं था

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = जवाब में टेक्स्ट था, लेकिन शब्दों के समय नहीं थे

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = जवाब ऑब्जेक्ट नहीं था

journal.cli.transcribe.error.confidential.word.response.was.not.json = जवाब { $code_json } नहीं था

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = शब्द की कुंजी `{ $key }` सीमित संख्या नहीं थी (मिला: { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = सहायक प्रोग्राम का { $code_json } ऑब्जेक्ट नहीं था

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = सहायक प्रोग्राम के जवाब में अमान्य { $key } है

journal.cli.transcribe.error.coreml.helper.response.missing.key = सहायक प्रोग्राम के जवाब में { $key } मौजूद नहीं है

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = सहायक प्रोग्राम के जवाब में { $code_token_timings } मौजूद नहीं है

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = सहायक प्रोग्राम ने बातचीत का टेक्स्ट लौटाया, लेकिन टोकन के समय नहीं लौटाए

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = सहायक प्रोग्राम के टोकन समय से कोई शब्द नहीं बना

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = सहायक प्रोग्राम के वर्शन का { $code_json } ऑब्जेक्ट नहीं था

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = सहायक प्रोग्राम के वर्शन के जवाब में { $field } मौजूद नहीं है

journal.cli.transcribe.error.coreml.missing.stderr.pipe = { $code_stderr } पाइप मौजूद नहीं है

journal.cli.transcribe.error.coreml.missing.stdout.pipe = { $code_stdout } पाइप मौजूद नहीं है

journal.cli.transcribe.error.coreml.name.reader.panicked = { $name } पढ़ने वाला घटक पैनिक के साथ रुक गया

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = { $code_parakeet } { $code_coreml } मॉडल अभी इंस्टॉल नहीं है: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = { $code_parakeet } का सहायक प्रोग्राम { $status } के साथ बंद हुआ

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = { $code_parakeet } का सहायक प्रोग्राम मौजूद नहीं है: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = { $code_parakeet } का सहायक प्रोग्राम फ़ाइल नहीं है: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = { $code_parakeet } का सहायक प्रोग्राम चलाने योग्य नहीं है: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = { $code_parakeet } के सहायक प्रोग्राम की समय सीमा पार हुई

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = { $code_parakeet } के सहायक प्रोग्राम की समय सीमा { $seconds }s के बाद पार हुई

journal.cli.transcribe.error.coreml.publication.busy = { $code_parakeet } { $code_coreml } का प्रकाशन लॉक इस्तेमाल में है

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = टोकन के समय की जानकारी ऑब्जेक्ट होनी चाहिए

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = डिवाइस इनमें से एक होना चाहिए: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } सिर्फ़ Linux और Windows पर समर्थित है

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = { $code_parakeet } सहायक प्रोग्राम अभी तैयार नहीं है।

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = जवाब में टेक्स्ट है, लेकिन शब्दों के समय नहीं हैं

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = शब्द के समय में अमान्य संख्या है

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = शब्द के समय का टेक्स्ट खाली था

journal.cli.transcribe.error.input.inspect = इनपुट { $path } की जाँच नहीं हो सकी: { $detail }

journal.cli.transcribe.error.orphan = बिना संबंधित रिकॉर्ड वाली { $code_npz } फ़ाइल { $path } हटाई नहीं जा सकी: { $detail }

journal.cli.transcribe.error.payload.parent = बातचीत का टेक्स्ट रखने की जगह की कोई ठीक ऊपर की डायरेक्टरी नहीं है

journal.cli.transcribe.error.process.admission = होस्ट किया गया प्रोसेस शुरू करने की स्वीकृति नहीं मिली: { $reason }

journal.cli.transcribe.error.process.capability = होस्ट की सुविधा उपलब्ध नहीं है: { $needed }

journal.cli.transcribe.error.process.command = खाली कमांड से प्रोसेस शुरू नहीं हो सकता

journal.cli.transcribe.error.process.confirm = प्रोसेस शुरू होने के बाद pid { $pid } की पुष्टि विफल रही: { $error }

journal.cli.transcribe.error.process.explicit = इस अधिकार को स्पष्ट रूप से स्वामी रहित घोषित नहीं किया गया है

journal.cli.transcribe.error.process.identity = शुरू हुए pid { $pid } की उसके शुरू होने के समय से जुड़ी पहचान दर्ज नहीं हो सकी

journal.cli.transcribe.error.process.log = ऑपरेशनल लॉग तैयार नहीं हो सका: { $error }

journal.cli.transcribe.error.process.output = चाइल्ड प्रोसेस का आउटपुट उपलब्ध नहीं है

journal.cli.transcribe.error.process.spawn = चाइल्ड प्रोसेस शुरू नहीं हो सका: { $error }

journal.cli.transcribe.error.process.terminate = चाइल्ड प्रोसेस बंद नहीं हो सका: { $error }

journal.cli.transcribe.error.process.unowned.reason = { $code_explicitlyunowned } का कारण खाली नहीं होना चाहिए

journal.cli.transcribe.error.speaker.analysis = वक्ता का विश्लेषण विफल रहा: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = बातचीत के पूरे टेक्स्ट के कथन में मान्य { $field } नहीं है

journal.cli.transcribe.error.terminal.payload = अंतिम स्थिति का पेलोड तैयार नहीं हो सका: { $detail }

journal.cli.transcribe.error.terminal.payload.path = अंतिम स्थिति का पेलोड { $path } तैयार या हटाया नहीं जा सका: { $detail }

journal.cli.transcribe.error.terminal.request = अंतिम स्थिति लिखने के अनुरोध को सीरियलाइज़ नहीं किया जा सका: { $detail }

journal.cli.transcribe.error.transcript.payload = बातचीत के टेक्स्ट का पेलोड तैयार नहीं हो सका: { $detail }

journal.cli.transcribe.error.transcript.payload.path = बातचीत के टेक्स्ट का पेलोड { $path } तैयार या हटाया नहीं जा सका: { $detail }

journal.cli.transcribe.error.transcript.request = बातचीत का टेक्स्ट लिखने के अनुरोध को सीरियलाइज़ नहीं किया जा सका: { $detail }

journal.cli.transcribe.error.vad.contract.exit = { $code_vad } सहायक प्रोग्राम के अनुबंध में त्रुटि (एग्ज़िट { $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = { $code_vad } सहायक प्रोग्राम के अनुबंध में त्रुटि (एग्ज़िट { $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = { $code_vad } सहायक प्रोग्राम के अनुबंध में त्रुटि (कोई एग्ज़िट कोड नहीं): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = { $code_vad } सहायक प्रोग्राम के अनुबंध में त्रुटि (कोई एग्ज़िट कोड नहीं): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = { $code_vad } की इनपुट डायरेक्टरी नहीं बन सकी: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = { $code_vad } की इनपुट डायरेक्टरी हटाई नहीं जा सकी: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = { $code_vad } की इनपुट डायरेक्टरी हटाई नहीं जा सकी। इनपुट अभी इस्तेमाल में है।

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = { $code_vad } का अनुरोध भेजा नहीं जा सका: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = { $code_vad } का अनुरोध सीरियलाइज़ नहीं हो सका: { $error }

journal.cli.transcribe.error.vad.error.empty = { $code_vad } की त्रुटि का जवाब खाली था

journal.cli.transcribe.error.vad.error.many = { $code_vad } की त्रुटि के जवाब में एक से ज़्यादा पंक्तियाँ थीं

journal.cli.transcribe.error.vad.error.utf8 = { $code_vad } की त्रुटि का जवाब { $code_utf_8 } में नहीं था: { $error }

journal.cli.transcribe.error.vad.helper = { $code_vad } का सहायक प्रोग्राम { $reason } (एग्ज़िट { $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = { $code_vad } का सहायक प्रोग्राम { $path } शुरू नहीं हो सका: { $detail }

journal.cli.transcribe.error.vad.response.empty = { $code_vad } का जवाब खाली था

journal.cli.transcribe.error.vad.response.many = { $code_vad } के जवाब में एक से ज़्यादा पंक्तियाँ थीं

journal.cli.transcribe.error.vad.response.utf8 = { $code_vad } का जवाब { $code_utf_8 } में नहीं था: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = { $code_vad } की त्रुटि के जवाब में schema, reason या detail मौजूद नहीं है

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = { $code_vad } की त्रुटि का जवाब ऑब्जेक्ट होना चाहिए

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = { $code_vad } की त्रुटि का जवाब अपने स्कीमा का पालन नहीं करता

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = { $code_vad } की त्रुटि का जवाब { $code_json } नहीं था: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = { $code_vad } के सहायक प्रोग्राम का { $code_stdin } उपलब्ध नहीं था

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = { $code_vad } का सहायक प्रोग्राम बिना एग्ज़िट कोड के बंद हुआ

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = { $code_vad } के जवाब का स्कीमा अज्ञात है

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = { $code_vad } के जवाब में बूलियन { $code_has_speech } नहीं है

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = { $code_vad } के जवाब में गैर-खाली { $field } नहीं है

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = { $code_vad } के जवाब में शून्य या उससे बड़ा सीमित { $field } नहीं है

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = { $code_vad } के जवाब में speech ऐरे नहीं है

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = { $code_vad } का जवाब ऑब्जेक्ट होना चाहिए

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = { $code_vad } का जवाब { $code_json } नहीं था: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = { $code_vad } की बोली की प्रविष्टि अपने शुरुआती समय से पहले खत्म होती है

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = { $code_vad } की बोली की प्रविष्टि में मान्य { $field } सैंपल इंडेक्स नहीं है

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = { $code_vad } की बोली की प्रविष्टि ऑब्जेक्ट होनी चाहिए

journal.cli.transcribe.error.vad.wait.failed = { $code_vad } के सहायक प्रोग्राम की प्रतीक्षा नहीं हो सकी: { $detail }

journal.cli.transcribe.error.vad.write = { $code_vad } का इनपुट नहीं लिखा जा सका: { $detail }

journal.cli.transcribe.error.voice.wait = सिर्फ़ आपकी आवाज़ को टेक्स्ट में बदलने का काम प्रतीक्षा में है: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = तय सीमाओं वाले सहायक प्रोग्राम को समय पर स्वीकृति नहीं मिली

journal.cli.transcribe.error.windows.blocked = { $detail }। पुराने सहायक प्रोग्राम की सफ़ाई के कारण नया स्वीकार नहीं हो सका: { $blockers }

journal.cli.transcribe.error.windows.cancelled = तय सीमाओं वाला सहायक प्रोग्राम रद्द हुआ

journal.cli.transcribe.error.windows.cleanup = { $detail }। लौटते समय सफ़ाई अधूरी थी: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }। लौटते समय सफ़ाई अधूरी थी: { $cleanup }। पुराने सहायक प्रोग्राम की सफ़ाई के कारण नया प्रोग्राम स्वीकार नहीं हो सका: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = तय सीमाओं वाले सहायक प्रोग्राम की सफ़ाई का अधिकार किसी और के पास है

journal.cli.transcribe.error.windows.cleanup.pending = तय सीमाओं वाले पुराने सहायक की सफ़ाई के कारण नया प्रोग्राम स्वीकार नहीं हो सका

journal.cli.transcribe.error.windows.current.directory.not.directory = तय सीमाओं वाले सहायक प्रोग्राम का मौजूदा पाथ डायरेक्टरी का नहीं है

journal.cli.transcribe.error.windows.current.directory.outside.package = तय सीमाओं वाले सहायक प्रोग्राम की मौजूदा डायरेक्टरी उसके पैकेज से बाहर है

journal.cli.transcribe.error.windows.current.directory.unavailable = तय सीमाओं वाले सहायक प्रोग्राम की मौजूदा डायरेक्टरी का मानक पाथ नहीं मिला

journal.cli.transcribe.error.windows.deadline.exceeded = तय सीमाओं वाला सहायक प्रोग्राम समय पर पूरा नहीं हुआ

journal.cli.transcribe.error.windows.executable.not.file = तय सीमाओं वाले सहायक प्रोग्राम का एग्ज़ीक्यूटेबल सामान्य फ़ाइल नहीं है

journal.cli.transcribe.error.windows.executable.outside.package = तय सीमाओं वाले सहायक प्रोग्राम का एग्ज़ीक्यूटेबल उसके पैकेज से बाहर है

journal.cli.transcribe.error.windows.executable.unavailable = तय सीमाओं वाले सहायक प्रोग्राम के एग्ज़ीक्यूटेबल का मानक पाथ नहीं मिला

journal.cli.transcribe.error.windows.input.limit.exceeded = तय सीमाओं वाले सहायक प्रोग्राम के इनपुट ने घोषित बाइट सीमा पार की

journal.cli.transcribe.error.windows.input.write.failed = तय सीमाओं वाले सहायक प्रोग्राम का इनपुट लिखना विफल रहा

journal.cli.transcribe.error.windows.io.worker.start.failed = तय सीमाओं वाले सहायक प्रोग्राम का { $stream } { $code_i_o } वर्कर शुरू नहीं हो सका

journal.cli.transcribe.error.windows.job.not.quiescent = तय सीमाओं वाला सहायक प्रोग्राम पूरा हुआ, पर पुष्टि नहीं हुई कि Job में सभी प्रोसेस रुक गए

journal.cli.transcribe.error.windows.launch.failed = तय सीमाओं वाला सहायक प्रोग्राम विफल रहा। स्वामित्व वाले चाइल्ड प्रोसेस की पहचान अभी नहीं मिली।

journal.cli.transcribe.error.windows.launch.finalization.failed = नेटिव लॉन्च पूरा करने में त्रुटि: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = तय सीमाओं वाले सहायक प्रोग्राम के एनवायरनमेंट में गैर-खाली { $code_systemroot } होना चाहिए

journal.cli.transcribe.error.windows.output.limit.exceeded = तय सीमाओं वाले सहायक प्रोग्राम के { $stream } आउटपुट ने घोषित बाइट सीमा पार की

journal.cli.transcribe.error.windows.output.read.failed = तय सीमाओं वाले सहायक प्रोग्राम का { $stream } आउटपुट पढ़ना विफल रहा

journal.cli.transcribe.error.windows.package.root.unavailable = तय सीमाओं वाले सहायक प्रोग्राम की मूल पैकेज डायरेक्टरी का मानक पाथ नहीं मिला

journal.cli.transcribe.error.windows.path.environment.refused = तय सीमाओं वाले सहायक प्रोग्राम के एनवायरनमेंट में { $code_path } नहीं हो सकता

journal.cli.transcribe.error.windows.path.not.representable = तय सीमाओं वाले सहायक प्रोग्राम का पाथ प्रबंधित Windows कमांड की सीमा के अंदर दर्ज नहीं हो सकता

journal.cli.transcribe.error.windows.process.observation.failed = तय सीमाओं वाले सहायक प्रोग्राम के प्रोसेस की स्थिति नहीं देखी जा सकी

journal.cli.transcribe.error.windows.zero.limit = तय सीमाओं वाले सहायक प्रोग्राम की { $stream } बाइट सीमा शून्य नहीं होनी चाहिए

journal.cli.transcribe.error.windows.zero.timeout = तय सीमाओं वाले सहायक प्रोग्राम की समय सीमा शून्य नहीं होनी चाहिए

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } एक दिन की सीमा से बाहर है

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } आकार से मेल नहीं खाता

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } बहुत बड़ा है

journal.cli.transcribe.error.writer.cancelled = स्वीकृति से पहले बातचीत का टेक्स्ट प्रकाशित करने का काम रद्द हुआ

journal.cli.transcribe.error.writer.destination = गंतव्य पहले से मौजूद है: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } का मान { $code_float32_le } होना चाहिए

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = duration और noisy साथ देने होंगे

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = { $code_durations_s } की गिनती आकार से मेल नहीं खाती

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } में सीमित { $code_f32 } मान होने चाहिए

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = encoder खाली नहीं होना चाहिए

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } का मान बूलियन होना चाहिए।

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } सीमित संख्या होनी चाहिए

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } का मान स्ट्रिंग होना चाहिए।

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } ऐरे होना चाहिए

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } पूर्णांक होना चाहिए

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } बिना चिह्न वाला पूर्णांक होना चाहिए

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = हेडर की संख्याएँ सीमित होनी चाहिए

journal.cli.transcribe.error.writer.id.range = id की सीमा { $code_1_i32_max } है

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = पेलोड का अमान्य { $code_f32 } हिस्सा

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } और { $code_npz_path } एक ही डायरेक्टरी में और एक ही आधार नाम वाली फ़ाइलें होनी चाहिए

journal.cli.transcribe.error.writer.missing.required.field.key = ज़रूरी फ़ील्ड { $key } मौजूद नहीं है

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_rms } मौजूद हो तो { $code_noisy_s } ज़रूरी है

journal.cli.transcribe.error.writer.npz.cancelled = रद्द हुआ

journal.cli.transcribe.error.writer.npz.count = { $code_npz } में प्रविष्टियों की संख्या अपेक्षा से अलग है

journal.cli.transcribe.error.writer.npz.members = { $code_npz } की प्रविष्टियाँ बातचीत के टेक्स्ट की साथ वाली फ़ाइल के अनुबंध से मेल नहीं खातीं

journal.cli.transcribe.error.writer.npz.missing = { $code_npz } की प्रविष्टि { $name } मौजूद नहीं है

journal.cli.transcribe.error.writer.npz.parent = npz के गंतव्य की कोई ठीक ऊपर की डायरेक्टरी नहीं है

journal.cli.transcribe.error.writer.npz.readback = { $code_npz } की प्रविष्टि { $name } लिखकर पढ़ने पर पहले जैसी नहीं मिली

journal.cli.transcribe.error.writer.output.path.has.no.parent = आउटपुट पाथ की कोई ठीक ऊपर की डायरेक्टरी नहीं है

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = आउटपुट पाथ खाली नहीं होने चाहिए

journal.cli.transcribe.error.writer.payload.finite = एम्बेडिंग पेलोड का मान पंक्ति { $row }, कॉलम { $column } पर सीमित नहीं है

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } का मान { $code_raw_f32le_row_major_v1 } होना चाहिए

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = पेलोड का आकार { $code_byte_count } से मेल नहीं खाता

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = पिछला jsonl स्नैपशॉट मौजूद नहीं है

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = पिछला npz स्नैपशॉट मौजूद नहीं है

journal.cli.transcribe.error.writer.prior.restore.refused = पिछली स्थिति रीस्टोर करने से इनकार

journal.cli.transcribe.error.writer.private.stage.is.missing = निजी स्टेज मौजूद नहीं है

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = बातचीत के टेक्स्ट की निजी कॉपी अस्थायी फ़ाइल से मेल नहीं खाती

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = बातचीत के टेक्स्ट की निजी jsonl फ़ाइल मौजूद नहीं है

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = राउंड की गई हेडर संख्या { $code_json } में दर्ज नहीं की जा सकती

journal.cli.transcribe.error.writer.schema = अज्ञात स्कीमा: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } ऑब्जेक्ट होना चाहिए

journal.cli.transcribe.error.writer.shape.byte.count.overflows = आकार की बाइट गिनती सीमा से बाहर है

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = आकार { $code_row_count_256 } होना चाहिए

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = आकार में पंक्तियों की गिनती बहुत बड़ी है

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence } के साथ { $code_speaker_evidence_multi_fraction } ज़रूरी है

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence } के साथ { $code_speaker_evidence_version } ज़रूरी है

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker का मान स्ट्रिंग, पूर्णांक या null होना चाहिए, या फ़ील्ड मौजूद ही न हो

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_loud_windows } धनात्मक हो तो { $code_speech_loud_windows } ज़रूरी है

journal.cli.transcribe.error.writer.stage.path.already.exists = स्टेज पाथ पहले से मौजूद है

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = स्टेज पाथ सिमलिंक है

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = स्टेज पाथ निजी डायरेक्टरी का नहीं है

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = पुराने npz का लिंक हटाने से इनकार

journal.cli.transcribe.error.writer.statement = कथन { $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = कथन { $index } का id { $id } पहले से मौजूद है

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = कथन का ID बातचीत के टेक्स्ट के किसी कथन का ID नहीं है

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = कथन का ID { $code_i32 } की सीमा से बाहर है

journal.cli.transcribe.error.writer.statement.id.missing = कथन { $index } में id मौजूद नहीं है

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = { $code_statement_ids } की गिनती आकार से मेल नहीं खाती

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = कथनों के ID अलग-अलग होने चाहिए

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = कथन का टेक्स्ट छँटाई के बाद अपेक्षित लंबाई से छोटा था

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = कथन का टेक्स्ट मान्य { $code_utf_8 } नहीं है

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = text एक गैर-खाली स्ट्रिंग होना चाहिए

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } शून्य या उससे बड़ा होना चाहिए

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } मौजूद हो तो उसका मान true होना चाहिए

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = वर्शन { $expected } चाहिए था, मिला { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = { $field } मौजूद नहीं है

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } सीमित होना चाहिए

journal.cli.transcribe.error.writer.turn.invalid = अमान्य { $code_speaker_turn_evidence }: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = रेंज { $index } का { $code_end_s } { $end_s }, { $code_audio_duration_s } { $audio_duration_s } से बड़ा है

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = रेंज { $index } में अनपेक्षित कुंजियाँ हैं

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = रेंज { $index } हूबहू दोहराई गई है

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = रेंज { $index } उलटी है: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = रेंज { $index } ऑब्जेक्ट होनी चाहिए

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = रेंज { $index } का { $code_start_s } शून्य या उससे बड़ा होना चाहिए

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = ranges एक ऐरे होना चाहिए

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = ranges का क्रम सही होना चाहिए। रेंज { $index } सही क्रम में नहीं है।

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = वक्ताओं की बोलने की बारियों के साक्ष्य में अनपेक्षित कुंजियाँ हैं

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = वक्ताओं की बोलने की बारियों का साक्ष्य ऑब्जेक्ट होना चाहिए

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = version एक स्ट्रिंग होना चाहिए

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = केंद्रीय डायरेक्टरी का अतिरिक्त फ़ील्ड, ऑफ़सेट { $extra_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = केंद्रीय डायरेक्टरी का हेडर, ऑफ़सेट { $central_header_start }: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = केंद्रीय डायरेक्टरी का नाम, ऑफ़सेट { $name_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = केंद्रीय डायरेक्टरी का रिकॉर्ड आर्काइव की सीमा से आगे जाता है

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = केंद्रीय डायरेक्टरी का सिग्नेचर, ऑफ़सेट { $central_header_start }

journal.cli.transcribe.error.writer.zip.cp437.scalar = { $code_cp437 } स्केलर मान

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = फ़्लैग किया गया नाम { $code_utf_8 } में नहीं है

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = स्थानीय हेडर, ऑफ़सेट { $header_start }: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = स्थानीय सिग्नेचर, ऑफ़सेट { $header_start }

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = केंद्रीय डायरेक्टरी के मूल और दिखाई देने वाले रिकॉर्ड मेल नहीं खाते

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = केंद्रीय डायरेक्टरी की मूल प्रविष्टि ZIP इंडेक्स में नहीं मिली

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = केंद्रीय डायरेक्टरी में दिखाई देने वाला कोऑर्डिनेट दोहराया गया है

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = Unicode पाथ के अतिरिक्त फ़ील्ड का crc मेल नहीं खाता

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = Unicode पाथ का अतिरिक्त फ़ील्ड { $code_utf_8 } में नहीं है

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = Unicode पाथ का अतिरिक्त फ़ील्ड बहुत छोटा है

journal.cli.transcribe.error.writer.zip.unproved = ZIP में प्रविष्टि { $index } का नाम सत्यापित नहीं हुआ: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = ZIP आर्काइव पढ़ा नहीं जा सका: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = ZIP आर्काइव की प्रविष्टियों के नाम टकराते हैं: { $name }

journal.cli.transcribe.feed.failure = { $path } से संभावित वक्ताओं का संग्रह अपडेट नहीं हो सका: { $detail }

journal.cli.transcribe.feed.parse = बातचीत का टेक्स्ट पार्स नहीं हो सका: { $detail }

journal.cli.transcribe.feed.pool.lock = संभावित वक्ताओं के संग्रह का लॉक नहीं मिला: { $detail }

journal.cli.transcribe.feed.pool.read = संभावित वक्ताओं का संग्रह पढ़ा नहीं जा सका: { $detail }

journal.cli.transcribe.feed.pool.width = संभावित वक्ताओं के संग्रह के सेंट्रॉइड की चौड़ाई मेल नहीं खाती।

journal.cli.transcribe.feed.pool.write = संभावित वक्ताओं का संग्रह लिखा नहीं जा सका: { $detail }

journal.cli.transcribe.feed.read = बातचीत का टेक्स्ट पढ़ा नहीं जा सका: { $detail }

journal.cli.transcribe.feed.unreadable = बातचीत का तैयार टेक्स्ट या उसकी एम्बेडिंग पढ़ी नहीं जा सकीं

journal.cli.transcribe.file.failed = { $file }: बोली को टेक्स्ट में बदलना विफल रहा ({ $reason })। विवरण: { $output }

journal.cli.transcribe.help = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }बदले जा सकने वाले { $stt } और नेटिव वक्ता विश्लेषण से ऑडियो को टेक्स्ट में बदलें{ $line_break }{ $line_break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $line_break }  { $input }            जर्नल के खंड की डायरेक्टरी में ऑडियो फ़ाइल का पाथ, जैसे{ $line_break }                        { $sample }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }यह सहायता दिखाकर बंद करें{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }जर्नल के सभी बाकी ऑडियो खंड बैच में{ $line_break }                        टेक्स्ट में बदलें{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }फ़ाइल फिर प्रोसेस कर मौजूदा आउटपुट पर लिखें{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        इस्तेमाल होने वाला { $stt } बैकएंड (कॉन्फ़िगरेशन व संसाधनों के{ $line_break }                        आधार पर चुने गए डिफ़ॉल्ट की जगह लेता है){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }पूरा विवरण दिखाएँ{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }डीबग लॉग चालू करें

journal.cli.transcribe.installation.capability.mismatch = इंस्टॉलेशन पीढ़ी की अनुमति मौजूदा इंस्टॉलेशन से मेल नहीं खाती

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: यह प्लेटफ़ॉर्म समर्थित नहीं है

journal.cli.transcribe.installation.grant.kind = इंस्टॉलेशन पीढ़ी की अनुमति का अनपेक्षित प्रकार

journal.cli.transcribe.installation.grant.required = इंस्टॉलेशन पीढ़ी की प्रमाणित अनुमति मौजूद नहीं है या दो बार है

journal.cli.transcribe.installation.helper.parent = { $helper }: मौजूदा एग्ज़ीक्यूटेबल की कोई ठीक ऊपर की डायरेक्टरी नहीं है

journal.cli.transcribe.installation.id.encoding = इंस्टॉलेशन पीढ़ी का ID { $unicode } में नहीं है

journal.cli.transcribe.installation.lock.kind = इंस्टॉलेशन पीढ़ी का लॉक सामान्य फ़ाइल नहीं है

journal.cli.transcribe.installation.metadata.malformed = इंस्टॉलेशन पीढ़ी का मेटाडेटा अमान्य है

journal.cli.transcribe.installation.metadata.partial = इंस्टॉलेशन पीढ़ी का मेटाडेटा आंशिक है

journal.cli.transcribe.installation.metadata.required = इंस्टॉलेशन पीढ़ी का मेटाडेटा मौजूद नहीं है

journal.cli.transcribe.installation.metadata.unverified = इंस्टॉलेशन पीढ़ी के मेटाडेटा में लॉन्च की प्रमाणित अनुमति नहीं है

journal.cli.transcribe.installation.obsolete = { $windows } इंस्टॉलेशन पीढ़ी का डिस्क्रिप्टर संकेतक पुराना है

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = इंस्टॉलेशन पीढ़ी के लॉन्च का स्रोत इस मूल डायरेक्टरी से मेल नहीं खाता

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = इंस्टॉलेशन पीढ़ी का टोकन { $unicode } में नहीं है

journal.cli.transcribe.owner.running = आपका जर्नल चल रहा है और रिकॉर्डिंग की बोली खुद टेक्स्ट में बदलता है। इसके लिए '{ $import }' से रिकॉर्डिंग लाएँ।

journal.cli.transcribe.owner.stopped = आपका जर्नल नहीं चल रहा है। '{ $up }' से शुरू करें, फिर '{ $import }' से रिकॉर्डिंग लाएँ। उसकी बोली आपका जर्नल टेक्स्ट में बदलेगा।

journal.cli.transcribe.selection.conflict = { $all_flag } और { $input } साथ नहीं दे सकते

journal.cli.transcribe.selection.missing = { $input } या { $all_flag } दें

journal.cli.transcribe.sound.all.windows.failed = सभी समयावधियों के लिए ध्वनि टैग लगाना विफल रहा: { $detail }

journal.cli.transcribe.sound.engine.absent = ced इंजन इंस्टॉल नहीं है

journal.cli.transcribe.sound.failed = ध्वनि टैग लगाना विफल रहा: { $error }

journal.cli.transcribe.sound.helper.executable = ced की सहायक बाइनरी चलाने योग्य नहीं है: { $path }

journal.cli.transcribe.sound.helper.io = ced के सहायक प्रोग्राम की I/O प्रक्रिया विफल रही: { $detail }

journal.cli.transcribe.sound.helper.large = ced का जवाब 64 MiB से बड़ा था

journal.cli.transcribe.sound.helper.missing = ced की सहायक बाइनरी मौजूद नहीं है: { $path }

journal.cli.transcribe.sound.helper.parent = मौजूदा चलाने योग्य फ़ाइल की कोई मूल डायरेक्टरी नहीं है

journal.cli.transcribe.sound.helper.response = ced के सहायक प्रोग्राम का जवाब मान्य JSON नहीं था: { $detail }

journal.cli.transcribe.sound.helper.spawn = ced का सहायक प्रोग्राम शुरू नहीं हो सका: { $detail }

journal.cli.transcribe.sound.helper.unresolved = ced का सहायक प्रोग्राम नहीं मिला: { $detail }

journal.cli.transcribe.sound.helper.windows = CED को Windows होस्ट से कॉल करना होगा

journal.cli.transcribe.sound.package.platform = CED प्लेटफ़ॉर्म { $os }/{ $arch } समर्थित नहीं है

journal.cli.transcribe.sound.package.windows.runtime = Windows के CED पैकेज के सत्यापन के लिए Windows रनटाइम चाहिए

journal.cli.transcribe.sound.prepare = ध्वनि टैग लगाने के लिए ऑडियो तैयार नहीं हो सका: { $error }

journal.cli.transcribe.sound.probe.helper.unexpected = ced की जाँच के सहायक प्रोग्राम ने अनपेक्षित जवाब दिया: { $response }

journal.cli.transcribe.sound.probe.unexpected = ced की जाँच का जवाब अनपेक्षित था: { $response }

journal.cli.transcribe.sound.schema = ध्वनि टैग लगाने के जवाब में अनपेक्षित स्कीमा मिला

journal.cli.transcribe.sound.unsupported = ध्वनि टैग लगाने वाला घटक बंद है। { $os }/{ $arch } पर ced की फ़ाइलें समर्थित नहीं हैं।

journal.cli.transcribe.sound.window.count = ध्वनि टैग लगाने से अनपेक्षित संख्या में समयावधियाँ मिलीं

journal.cli.transcribe.sound.window.ok = ध्वनि टैग लगाने से मिली एक समयावधि में { $field } फ़ील्ड नहीं था

journal.cli.transcribe.sound.windows.launch = CED का सहायक प्रोग्राम शुरू नहीं हो सका: { $error }

journal.cli.transcribe.sound.windows.library = CED अनुरोध की लाइब्रेरी हस्ताक्षरित पैकेज से मेल नहीं खाती

journal.cli.transcribe.sound.windows.package.bin = चल रहा एग्ज़ीक्यूटेबल पैकेज की bin डायरेक्टरी में नहीं है

journal.cli.transcribe.sound.windows.package.member = हस्ताक्षरित CED ऐप पेलोड ने { $member } स्वीकार नहीं किया: { $error }

journal.cli.transcribe.sound.windows.package.parent = चल रहे एग्ज़ीक्यूटेबल की कोई ठीक ऊपर की डायरेक्टरी नहीं है

journal.cli.transcribe.sound.windows.package.root = पैकेज की bin डायरेक्टरी का पैकेज रूट नहीं है।

journal.cli.transcribe.sound.windows.probe = CED के सहायक प्रोग्राम ने जाँच का अमान्य जवाब दिया

journal.cli.transcribe.sound.windows.root = { $variable } सेट नहीं है

journal.cli.transcribe.sound.windows.signed = Windows पर CED के लिए हस्ताक्षरित पैकेज का सहायक प्रोग्राम और उसका घोषित कमांड चाहिए

journal.cli.transcribe.stage.confidential.cap = ऑडियो { $seconds }s का है और इससे { $bytes } बाइट भेजे जाएँगे। गोपनीय STT ज़्यादा से ज़्यादा { $limit } बाइट स्वीकार करता है।

journal.cli.transcribe.stage.confidential.verification.clear = { $path } के लिए गोपनीय तरीके से बोली को टेक्स्ट में बदलने का सत्यापन हटाया नहीं गया: { $error }

journal.cli.transcribe.stage.confidential.verification.record = { $path } के लिए गोपनीय तरीके से बोली को टेक्स्ट में बदलने का सत्यापन दर्ज नहीं हुआ: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = बोली पहचानने के चरण में ड्राफ़्ट का अस्थायी स्टोरेज मौजूद नहीं है

journal.cli.transcribe.stage.embedded.range.missing = बोलने की बारियों को मिलाने से बनी रेंज मौजूद नहीं है

journal.cli.transcribe.stage.embedded.scratch = एम्बेडेड काम की अस्थायी जगह नहीं बन सकी: { $error }

journal.cli.transcribe.stage.output.parent = बातचीत के टेक्स्ट के पाथ की कोई ठीक ऊपर की डायरेक्टरी नहीं है

journal.cli.transcribe.stage.owner.deleted.unrecorded = सिर्फ़ आपकी आवाज़ रखने की प्रक्रिया ने मूल फ़ाइल मिटा दी, लेकिन मिटाने का इवेंट दर्ज नहीं हुआ

journal.cli.transcribe.stage.owner.helper.outdated = वक्ता विश्लेषण सहायक इतना पुराना है कि उसमें ओवरलैप रेंज या बोलने की बारियों की सुविधा नहीं है

journal.cli.transcribe.stage.owner.not.deleted = सिर्फ़ आपकी आवाज़ रखने की प्रक्रिया में मूल फ़ाइल अभी नहीं मिटाई गई: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = "वक्ता" में कोई आवाज़ सहेजें या { $setting } बंद करें

journal.cli.transcribe.stage.owner.save.to.finish = फ़िल्टर की गई यह रिकॉर्डिंग पूरी करने के लिए "वक्ता" में कोई आवाज़ सहेजें

journal.cli.transcribe.summary = प्रोसेस हुए: { $processed }, छोड़े गए: { $skipped } (बोली पहले ही टेक्स्ट में बदली जा चुकी है)

journal.cli.transcribe.summary.deferred = प्रोसेस हुए: { $processed }, छोड़े गए: { $skipped } (बोली पहले ही टेक्स्ट में बदल चुकी है), टाले गए: { $deferred } (प्रदाता तैयार नहीं है, फिर कोशिश होगी)

journal.cli.transcribe.summary.deferred.failed = प्रोसेस हुए: { $processed }, छोड़े गए: { $skipped } (बोली पहले ही टेक्स्ट में बदल चुकी है), टाले गए: { $deferred } (प्रदाता तैयार नहीं है, फिर कोशिश होगी), विफल रहे: { $failed }

journal.cli.transcribe.summary.failed = प्रोसेस हुए: { $processed }, छोड़े गए: { $skipped } (बोली पहले ही टेक्स्ट में बदली जा चुकी है), विफल रहे: { $failed }

journal.cli.transcribe.usage.error = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: त्रुटि: { $message }

journal.cli.setup.retarget.config.unreadable = सहेजी गई जर्नल सेटिंग्स पढ़ी नहीं जा सकीं: { $error }

journal.cli.setup.retarget.rollback.failed = सेटअप विफल रहा और पहले सहेजी गई जर्नल बाइंडिंग वापस नहीं लाई जा सकी: { $error }

journal.cli.client.error.port.closed = इस पोर्ट से स्थानीय ऐक्सेस बंद है। जिस खाते में आपका जर्नल चल रहा है, उसी का इस्तेमाल करें। जाँच लें कि सही जर्नल चुना है और { $variable } के बिना फिर कोशिश करें।

journal.cli.backup.restore.begun.backup.not.found = रीस्टोर विफल रहा: पहले शुरू हुआ रीस्टोर बीच में रुक गया था, और वह जिस बैकअप की कॉपी कर रहा था, वह आपके दिए स्टोरेज पर नहीं है। अगर आपने पहली बार स्टोरेज का विवरण दिया था, तो वही विवरण दें। अगर नहीं दिया था, तो `solstone journal recovery retry` चलाएँ। या नया जर्नल शुरू करें और सेटअप के दौरान रीस्टोर चुनें।

journal.cli.backup.skipped.turning.off = आपका बैकअप बंद किया और मिटाया जा रहा है, इसलिए यह नहीं चला।

journal.cli.backup.destination.refused.setup.cut.short = वहाँ पहले का सेटअप अधूरा रह गया था और उसे पूरा नहीं किया जा सकता। अपने बकेट में कोई खाली फ़ोल्डर इस्तेमाल करें। कुछ नहीं सहेजा गया।

journal.cli.backup.enable.refused.auth.failed = गंतव्य ने क्रेडेंशियल अस्वीकार किए। कुछ चालू नहीं हुआ।

journal.cli.backup.enable.refused.bucket.not.found = इन क्रेडेंशियल से इस नाम का बकेट नहीं खुल सकता। रिपॉज़िटरी में बकेट का नाम जाँचें। कुछ चालू नहीं हुआ।

journal.cli.backup.enable.refused.locked = वहाँ बैकअप व्यस्त है। थोड़ी देर में फिर कोशिश करें। कुछ चालू नहीं हुआ।

journal.cli.backup.enable.refused.other = गंतव्य नहीं खुल सका। रिपॉज़िटरी और क्रेडेंशियल जाँचकर फिर कोशिश करें। कुछ चालू नहीं हुआ।

journal.cli.backup.enable.refused.repository.key.refused = वहाँ पहले से एक बैकअप है जिसे आपकी रिकवरी कुंजी नहीं खोल सकती। कोई दूसरा गंतव्य चुनें। कुछ चालू नहीं हुआ।

journal.cli.backup.enable.refused.setup.cut.short = वहाँ पहले का सेटअप अधूरा रह गया था और उसे पूरा नहीं किया जा सकता। अपने बकेट में कोई खाली फ़ोल्डर इस्तेमाल करें। कुछ चालू नहीं हुआ।

journal.cli.backup.enable.refused.timeout = गंतव्य से समय पर जवाब नहीं मिला। रिपॉज़िटरी और क्रेडेंशियल जाँचकर फिर कोशिश करें। कुछ चालू नहीं हुआ।

journal.cli.backup.existing.enable = बैकअप अब भी बंद है। उस बैकअप को इस्तेमाल करने के लिए { $command_enable } { $use_existing_backup_flag } चलाएँ।

journal.cli.backup.existing.lead = आपके जर्नल का बैकअप वहाँ पहले से है। इसे इस्तेमाल करने पर नई कॉपियाँ उसी में जुड़ जाएँगी। अगर किसी दूसरे कंप्यूटर पर मौजूद आपके जर्नल की कॉपी भी वहीं बैकअप लेती है, तो दोनों कंप्यूटर एक ही बैकअप साझा करते हैं: किसी एक पर बैकअप बंद करके मिटाने से वह दोनों के लिए मिट जाएगा।

journal.cli.backup.existing.switch = कुछ नहीं सहेजा गया। उस बैकअप को इस्तेमाल करने के लिए { $confirm_new_repository_flag } { $use_existing_backup_flag } के साथ फिर चलाएँ।

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
    [one] आपके बैकअप से { $count } फ़ाइल पढ़ी नहीं जा सकी
   *[other] आपके बैकअप से { $count } फ़ाइलें पढ़ी नहीं जा सकीं
}

journal.cli.backup.offload.restore.step.unreadable = वही रीस्टोर फिर चलाएँ। अगर उससे सब वापस न आए, तो मदद लें। जब तक सब वापस न आ जाए, अपना बैकअप जैसा है वैसा रहने दें: इसे बंद न करें और इसकी जगह न बदलें। जो वापस नहीं आया, उसकी इकलौती कॉपी उसमें हो सकती है।

journal.cli.backup.paused = बैकअप रुका है, इसलिए कुछ नहीं चला। इसे फिर शुरू करने के लिए `{ $resume }` चलाएँ।

journal.cli.backup.prune.busy = बैकअप की जाँच या कोई दूसरी सफ़ाई चल रही है, इसलिए यह नहीं चला। बाद में फिर कोशिश करें।

journal.cli.backup.prune.damaged = जाँच में आपके बैकअप में खराबी मिली, इसलिए सफ़ाई रुकी है। इसके लिए मदद लें और तब तक बैकअप जैसा है वैसा रहने दें: इसे बंद न करें और इसकी जगह न बदलें।

journal.cli.backup.run.failure.not.turned.on.in.portal = बैकअप विफल रहा: सेवा पोर्टल में एन्क्रिप्टेड बैकअप चालू नहीं है।

journal.cli.backup.run.taken.over = बैकअप विफल रहा: आपके जर्नल की दूसरी कॉपी ने एन्क्रिप्टेड बैकअप संभाल लिया, इसलिए यह यहाँ बंद है।

journal.cli.backup.step.check.storage = अगर आपका स्टोरेज या उसके क्रेडेंशियल बदल गए हैं, तो अपने जर्नल में "बैकअप की जगह बदलें" चुनें। बाकी किसी भी कारण के लिए मदद लें।

journal.cli.backup.step.find.storage = जाँचें कि आपका बकेट और फ़ोल्डर अभी वहाँ हैं या नहीं। अगर वे दूसरी जगह चले गए हैं, तो अपने जर्नल में "बैकअप की जगह बदलें" चुनें। अगर वे गायब हैं, तो नया सेट अप करने से पहले मदद लें।

journal.cli.backup.step.if.this.stays = यह समस्या बनी रहे तो मदद लें।

journal.cli.backup.step.link.again = अगर यह आपके जर्नल की पुरानी कॉपी है, तो इसे रोकें और लिंक न करें। वरना अपने जर्नल में बैकअप खोलकर फिर लिंक करने के लिए "बैकअप सेट अप करें" चुनें। अगर sol pbc के पास आपका पुराना बैकअप अब नहीं है, तो नया बैकअप शुरू होगा। अगर लिंक फिर अस्वीकार हो, तो मदद लें।

journal.cli.backup.step.support = मदद लें: { $support_link }

journal.cli.backup.step.try.by.hand = फिर कोशिश करने के लिए `{ $command_run }` चलाएँ। अगर यह फिर हो, तो मदद लें।

journal.cli.backup.step.turn.on.in.portal.then.try = वहाँ इसे चालू करें, फिर अपने जर्नल में "अभी बैकअप लें" चुनें। एन्क्रिप्टेड बैकअप बंद होने के 30 दिन बाद sol pbc अपने पास मौजूद बैकअप मिटा देता है।

journal.cli.backup.teardown.question.command = अपना बैकअप बंद करने और यह सब भी मिटाने के लिए चलाएँ: { $command }

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] नया ऑडियो आर्काइव रन: { $run_id }
    [resume] ऑडियो आर्काइव रन फिर शुरू किया गया: { $run_id }
   *[unchanged] ऑडियो आर्काइव रन, सहेजने को कुछ बाकी नहीं: { $run_id }
}

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] फ़ाइल इस्तेमाल नहीं हो सकी
    [unreadable] फ़ाइल पढ़ी नहीं जा सकी
    [unsupported] खराब है, या इस इंपोर्ट में नहीं चल सकती
    [changed] पहली बार पढ़ने के बाद फ़ाइल बदल गई
    [bad_duration] रिकॉर्डिंग खाली है
    [unsettled_time] शुरू होने का समय मालूम नहीं
    [nonexistent_local_time] घड़ी बदलने से शुरू होने का समय छूट गया
    [conflicting_evidence] शुरू होने के समय मेल नहीं खाते
    [interval_conflict] दूसरी रिकॉर्डिंग के समय से टकराती है
    [held_by_existing_run] पहले से दूसरे रन में है
    [duplicate_member] यही रिकॉर्डिंग पहले से इस रन में है
    [published_tile] उस समय के लिए कुछ पहले से सहेजा गया है
   *[other] कोई दूसरा कारण
}

journal.cli.importer.audio.archive.members.included = शामिल

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes } बाइट, { $duration } ms): { $state }

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] स्थायी लॉक प्रविष्टि सामान्य फ़ाइल होनी चाहिए, पर यह डायरेक्टरी है: { $path }
    [symlink] स्थायी लॉक प्रविष्टि सामान्य फ़ाइल होनी चाहिए, पर यह सिमलिंक है: { $path }
    [fifo] स्थायी लॉक प्रविष्टि सामान्य फ़ाइल होनी चाहिए, पर यह नेम्ड पाइप है: { $path }
    [socket] स्थायी लॉक प्रविष्टि सामान्य फ़ाइल होनी चाहिए, पर यह सॉकेट है: { $path }
    [reparse_point] स्थायी लॉक प्रविष्टि सामान्य फ़ाइल होनी चाहिए, पर यह reparse point है: { $path }
   *[other] स्थायी लॉक प्रविष्टि सामान्य फ़ाइल नहीं है: { $path }
}

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] स्थायी लॉक का पैरेंट पाथ एक डायरेक्टरी होना चाहिए, पर यह सामान्य फ़ाइल है: { $path }
    [symlink] स्थायी लॉक का पैरेंट पाथ एक डायरेक्टरी होना चाहिए, पर यह सिमलिंक है: { $path }
    [fifo] स्थायी लॉक का पैरेंट पाथ एक डायरेक्टरी होना चाहिए, पर यह नेम्ड पाइप है: { $path }
    [socket] स्थायी लॉक का पैरेंट पाथ एक डायरेक्टरी होना चाहिए, पर यह सॉकेट है: { $path }
    [reparse_point] स्थायी लॉक का पैरेंट पाथ एक डायरेक्टरी होना चाहिए, पर यह reparse point है: { $path }
   *[other] स्थायी लॉक का पैरेंट पाथ डायरेक्टरी नहीं है: { $path }
}

journal.cli.transcribe.sound.helper.exit.code = ced सहायक प्रोग्राम कोड { $code } के साथ बंद हुआ: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = ced सहायक प्रोग्राम को पूरा होने से पहले रोक दिया गया: { $stderr }

journal.cli.transcribe.sound.helper.timeout.seconds = ced सहायक प्रोग्राम { $seconds } सेकंड के अंदर बंद नहीं हुआ

journal.cli.transcribe.sound.probe.helper.exit.code = ced जाँच सहायक प्रोग्राम कोड { $code } के साथ बंद हुआ: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = ced जाँच सहायक प्रोग्राम को पूरा होने से पहले रोक दिया गया: { $stderr }

journal.cli.backup.destination.refused.access = आपके स्टोरेज ने पहुँच अस्वीकार कर दी। बकेट का नाम जाँचें और देखें कि इन क्रेडेंशियल से वहाँ पढ़ने, लिखने और मिटाने की अनुमति है या नहीं। कुछ सहेजा नहीं गया।

journal.cli.backup.destination.refused.backup.key.refused = आपके स्टोरेज ने ये क्रेडेंशियल स्वीकार कर लिए, लेकिन आपके जर्नल की अपनी कुंजी वहाँ बैकअप नहीं खोल सकी, इसलिए कुछ सहेजा नहीं गया। इसके लिए मदद लें।

journal.cli.backup.enable.refused.access = आपके स्टोरेज ने पहुँच अस्वीकार कर दी। बकेट का नाम जाँचें और देखें कि इन क्रेडेंशियल से वहाँ पढ़ने, लिखने और मिटाने की अनुमति है या नहीं। कुछ चालू नहीं किया गया।

journal.cli.backup.offload.restore.reason.auth.failed = आपका जर्नल जिस कुंजी का इस्तेमाल करता है, उससे आपका बैकअप नहीं खुल सका

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = सेवा पोर्टल में एन्क्रिप्टेड बैकअप चालू नहीं है, इसलिए रीस्टोर रुक गया

journal.cli.backup.prune.failure.not.turned.on.in.portal = पुराने बैकअप नहीं हट सके: सेवा पोर्टल में एन्क्रिप्टेड बैकअप चालू नहीं है।

journal.cli.backup.restore.failure.access = रीस्टोर विफल रहा: गंतव्य ने इन क्रेडेंशियल से पहुँच अस्वीकार कर दी; { $counters }।

journal.cli.backup.restore.failure.auth.failed = रीस्टोर विफल रहा: दर्ज की गई रिकवरी कुंजी इस बैकअप को नहीं खोलती; { $counters }।

journal.cli.backup.restore.failure.bucket.not.found = रीस्टोर विफल रहा: इन क्रेडेंशियल से रिपॉज़िटरी में दिए गए नाम वाला बकेट नहीं खुल सकता; { $counters }।

journal.cli.backup.restore.failure.credentials.refused = रीस्टोर विफल रहा: गंतव्य ने क्रेडेंशियल स्वीकार नहीं किए; { $counters }।

journal.cli.backup.restore.failure.locked = रीस्टोर विफल रहा: गंतव्य पर बैकअप व्यस्त है; { $counters }।

journal.cli.backup.restore.failure.repo.missing = रीस्टोर विफल रहा: गंतव्य पर कोई बैकअप नहीं है; { $counters }।

journal.cli.backup.restore.failure.timeout = रीस्टोर विफल रहा: यह बहुत देर तक चला और रुक गया; { $counters }।

journal.cli.backup.rotation.failure.backup.setup.changed = रिकवरी कुंजी को नई कुंजी से बदलने का काम पूरा होने से पहले आपके बैकअप का सेटअप बदल गया, इसलिए कुंजी फिर बदलने से यह पूरा नहीं हो सकता। `{ $command_show }` चलाकर नई कुंजी सहेजें, और पुरानी कुंजी भी रखें। फिर मदद लें।

journal.cli.backup.rotation.failure.credentials.refused = कुंजी बदली नहीं जा सकी: गंतव्य ने क्रेडेंशियल स्वीकार नहीं किए।

journal.cli.backup.rotation.failure.journal.busy = आपके जर्नल में एक और बदलाव अब भी चल रहा है। थोड़ी देर में फिर कोशिश करें।

journal.cli.backup.rotation.failure.not.turned.on.in.portal = कुंजी बदली नहीं जा सकी: सेवा पोर्टल में एन्क्रिप्टेड बैकअप चालू नहीं है।

journal.cli.backup.rotation.failure.pds.recovery.bound = आपकी रिकवरी कुंजी बदली नहीं जा सकती, क्योंकि आपके जर्नल का व्यक्तिगत डेटा सर्वर इस पर निर्भर है।

journal.cli.backup.rotation.failure.recovery.key.refused = आपके जर्नल के पास मौजूद रिकवरी कुंजी इस बैकअप को नहीं खोलती, इसलिए यहाँ कुंजी नहीं बदली जा सकती। इसके लिए मदद लें।

journal.cli.backup.rotation.keys.changing = रिकवरी कुंजी को नई कुंजी से बदलने का काम पूरा नहीं हुआ। `{ $command_show }` चलाकर नई कुंजी सहेजें, और पुरानी कुंजी भी रखें। उसी नई कुंजी के साथ पूरा करने के लिए कुंजी फिर बदलें। अगर उससे काम न बने, तो मदद लें।

journal.cli.backup.rotation.keys.replaced = `{ $command_show }` चलाएँ और दिखने वाली कुंजी सहेजें। अब यही कुंजी आपका बैकअप खोलती है।

journal.cli.backup.rotation.keys.unchanged = आपकी रिकवरी कुंजी नहीं बदली गई। आपने जो सहेजी है, उसे रखें।

journal.cli.backup.teardown.already.off = बैकअप पहले से बंद है, इसलिए बंद करने के लिए कुछ नहीं है।

journal.cli.client.erase.backups.unavailable.here = त्रुटि: आपका जर्नल आपके बैकअप से चीज़ें नहीं हटा सकता। सिर्फ़ अपने जर्नल से पूरी तरह मिटाने के लिए { $skip_backups } दें।

journal.cli.importer.instagram.archived = आर्काइव की गई Instagram पोस्ट
journal.cli.importer.instagram.chats = बाहर रखी गई Instagram चैट: { $value }
journal.cli.importer.instagram.comment = Instagram टिप्पणी
journal.cli.importer.instagram.left = इस एक्सपोर्ट की बिना खोली गई बाकी फ़ाइलें: { $value }
journal.cli.importer.instagram.mediaonly = JSON फ़ॉर्मैट में अपनी Instagram गतिविधि वाली ZIP चुनें।
journal.cli.importer.instagram.newchats = जोड़ने लायक संदेशों वाली Instagram चैट: { $value }
journal.cli.importer.instagram.nothing = कोई Instagram पोस्ट, स्टोरी, रील, टिप्पणी या चैट नहीं मिली। JSON फ़ॉर्मैट में अपनी Instagram गतिविधि वाली ZIP चुनें।
journal.cli.importer.instagram.omitted = संदेशों के बाहर रखे गए हिस्से, जैसे रिएक्शन या स्टिकर: { $value }
journal.cli.importer.instagram.picturechoice = आपकी पोस्ट और स्टोरी की तस्वीरें
journal.cli.importer.instagram.picturesinchats = पोस्ट, स्टोरी और जो चैट आप ला रहे हैं, उनसे तस्वीरों की छोटी कॉपी लाएँ
journal.cli.importer.instagram.picturesonposts = पोस्ट और स्टोरी से तस्वीरों की छोटी कॉपी लाएँ
journal.cli.importer.instagram.post = Instagram पोस्ट
journal.cli.importer.instagram.reach = Instagram चैट कितने पीछे तक लानी हैं
journal.cli.importer.instagram.reaction = Instagram लाइक
journal.cli.importer.instagram.reel = Instagram रील
journal.cli.importer.instagram.several = इस ZIP में एक से ज़्यादा Instagram एक्सपोर्ट हैं। एक बार में एक एक्सपोर्ट चुनें।
journal.cli.importer.instagram.small = लाइक शामिल करें
journal.cli.importer.instagram.smallfound = बाहर रखे गए लाइक: { $value }
journal.cli.importer.instagram.story = Instagram स्टोरी
journal.cli.importer.instagram.videos = पोस्ट, स्टोरी और रील से बाहर रखे गए वीडियो और ऑडियो: { $value }
journal.cli.importer.telegram.actions = Telegram की बाहर रखी गई सूचनाएँ, जैसे किसी का ग्रुप में जुड़ना: { $value }
journal.cli.importer.telegram.edits = जब एक ही संदेश के अलग-अलग शब्द हों, तो आपका जर्नल दोनों वर्शन सहेजकर रखता है।
journal.cli.importer.telegram.extra = अन्य विवरण जिन्हें आपका जर्नल पहचान नहीं सका: { $value }
journal.cli.importer.telegram.format = Telegram Desktop में अपनी चैट JSON के रूप में एक्सपोर्ट करें। result.json चुनें, या तस्वीरें शामिल करने के लिए एक्सपोर्ट फ़ोल्डर को ZIP करके वह ZIP चुनें।
journal.cli.importer.telegram.limits = Telegram सीक्रेट चैट शामिल नहीं करता। कुछ ग्रुपों और चैनलों में सिर्फ़ आपके संदेश दिख सकते हैं।
journal.cli.importer.telegram.local = बिना समय क्षेत्र वाले संदेश, जिन पर आपके जर्नल के समय क्षेत्र की तारीख लगी है: { $value }
journal.cli.importer.telegram.loose = तस्वीरें शामिल करने के लिए, जिस फ़ोल्डर में result.json है उसे ZIP करें और वह ZIP चुनें।
journal.cli.importer.telegram.media = बाहर रखे गए वीडियो, वॉइस संदेश, स्टिकर और अन्य फ़ाइलें: { $value }
journal.cli.importer.telegram.missingowner = इस फ़ाइल में कोई ऐसा भेजने वाला नहीं है जिसे आप खुद के रूप में चुन सकें। अपनी खाता जानकारी के साथ चैट फिर एक्सपोर्ट करके देखें।
journal.cli.importer.telegram.omitted = आपके चुनाव के अनुसार बाहर रखी गई तस्वीरें: { $value }
journal.cli.importer.telegram.oneside = वे ग्रुप और चैनल जहाँ फ़ाइल में सिर्फ़ आपके संदेश दिखते हैं: { $value }
journal.cli.importer.telegram.other = बाहर रखे गए अन्य सेक्शन और फ़ाइलें: { $value }
journal.cli.importer.telegram.outside = इंपोर्ट की जा रही तारीखों से बाहर के संदेश: { $value }
journal.cli.importer.telegram.pictures = इन चैट की तस्वीरों की छोटी कॉपी लाएँ
journal.cli.importer.telegram.reach = Telegram चैट कितने पीछे तक लानी हैं
journal.cli.importer.telegram.reactions = वे संदेश जिनके रिएक्शन टेक्स्ट में नहीं दिखेंगे: { $value }
journal.cli.importer.telegram.unread = वे चैट या संदेश जिन्हें आपका जर्नल पढ़ नहीं सका: { $value }
journal.cli.importer.telegram.unwritten = वे चैट जो इस फ़ाइल या किसी पिछले इंपोर्ट में आपका संदेश न होने से बाहर रखी गईं: { $value }
journal.cli.importer.tiktok.activity = जोड़ने के लिए टिप्पणियाँ और लिंक: { $value }
journal.cli.importer.tiktok.chats = बाहर रखी गई TikTok चैट: { $value }
journal.cli.importer.tiktok.comment = आपकी टिप्पणी
journal.cli.importer.tiktok.favorites = अपने पसंदीदा आइटम के लिंक लाएँ: { $value }
journal.cli.importer.tiktok.fields = वे फ़ील्ड जिन्हें आपके जर्नल ने बाहर रखा: { $value }
journal.cli.importer.tiktok.files = बाहर रखी गई अन्य फ़ाइलें, जिनमें कोई तस्वीर या वीडियो हो तो वह भी शामिल है: { $value }
journal.cli.importer.tiktok.json = TikTok की JSON फ़ाइल या वह ZIP चुनें जिसमें यह फ़ाइल है। अगर आपके पास टेक्स्ट फ़ाइलें हैं, तो TikTok से अपना डेटा फिर माँगें और JSON चुनें।
journal.cli.importer.tiktok.liked = आपका लाइक किया हुआ वीडियो
journal.cli.importer.tiktok.likes = अपने लाइक किए वीडियो के लिंक लाएँ: { $value }
journal.cli.importer.tiktok.newchats = जोड़ने लायक संदेशों वाली TikTok चैट: { $value }
journal.cli.importer.tiktok.outside = आज के बाद की प्रविष्टियाँ, बाहर रखी गईं: { $value }
journal.cli.importer.tiktok.post = आपका पोस्ट किया हुआ वीडियो
journal.cli.importer.tiktok.reach = TikTok चैट कितने पीछे तक लानी हैं
journal.cli.importer.tiktok.saved = पसंदीदा
journal.cli.importer.tiktok.sections = वे सेक्शन जिन्हें आपके जर्नल ने बाहर रखा: { $value }
journal.cli.importer.tiktok.several = इस ZIP में एक से ज़्यादा TikTok एक्सपोर्ट हैं। एक बार में एक JSON फ़ाइल चुनें।
journal.cli.importer.tiktok.unreadable = वे प्रविष्टियाँ जिन्हें आपका जर्नल पढ़ नहीं सका: { $value }
journal.cli.importer.tiktok.watch = अपना देखने का इतिहास लाएँ: { $value }
journal.cli.importer.tiktok.watched = आपका देखा हुआ वीडियो
journal.cli.importer.tiktok.zone = कुछ समय मानों में समय क्षेत्र नहीं है। आपका जर्नल उन्हें UTC मानता है, इसलिए कुछ प्रविष्टियाँ अलग दिन पर पड़ सकती हैं।
journal.cli.importer.whatsapp.dates = इस चैट में तारीखें कैसे लिखी गई हैं?
journal.cli.importer.whatsapp.held = क्या आपने यह चैट पहले अपने जर्नल में इंपोर्ट की थी? { $value }
journal.cli.importer.whatsapp.invalid = WhatsApp से टेक्स्ट फ़ाइल के रूप में एक्सपोर्ट की गई एक चैट या एक चैट वाली ZIP चुनें।
journal.cli.importer.whatsapp.legacy = क्या यह वही चैट है जिसे आपने टेक्स्ट के रूप में इंपोर्ट किया था? अगर हाँ, तो मेल खाने वाले संदेश जहाँ हैं, वहीं रहेंगे। उनके भेजे जाने का मूल समय नहीं जोड़ा जाएगा।
journal.cli.importer.whatsapp.mixed = कुछ तारीखों में दिन पहले लिखा है और कुछ में महीना। सभी तारीखों के लिए एक क्रम चुनें। जिन संदेशों की तारीखें उस क्रम में नहीं बैठेंगी, वे बाहर रखे जाएँगे।
journal.cli.importer.whatsapp.notices = बाहर रखी गई चैट सूचनाएँ: { $value }
journal.cli.importer.whatsapp.omitted = वे संदेश जिनका मीडिया एक्सपोर्ट में नहीं है: { $value }
journal.cli.importer.whatsapp.partial = सिर्फ़ इस फ़ाइल के संदेश ही आ सकते हैं। पुराने संदेश छूटे हो सकते हैं।
journal.cli.importer.whatsapp.photos = इस चैट के साथ शामिल तस्वीरें: { $value }
journal.cli.importer.whatsapp.skipped = चुनी हुई तारीखों से बाहर के या आज के बाद के संदेश: { $value }
journal.cli.importer.whatsapp.untimed = आपके जर्नल में पहले से मौजूद वे संदेश जिनका मूल भेजने का समय नहीं है: { $value }
journal.cli.importer.whatsapp.who = इस चैट में आपका नाम कौन-सा है?
journal.cli.importer.whatsapp.zone = इस फ़ाइल में समय क्षेत्र नहीं है। आपका जर्नल { $value } का इस्तेमाल करेगा।

journal.cli.setup.after.logout.keeps.running = लॉग आउट करने के बाद भी आपका जर्नल चलता रहता है और इस कंप्यूटर के चालू होने पर शुरू हो जाता है। इसके लिए सेटअप ने आपके खाते पर lingering चालू किया है, ताकि solstone ऐप समेत आपकी बाकी बैकग्राउंड सेवाएँ भी चलती रहें। lingering बंद करने के लिए: { $command }

journal.cli.setup.after.logout.stops = इस कंप्यूटर से लॉग आउट करने पर आपका जर्नल रुक जाता है, और रीस्टार्ट के बाद लॉग इन करने तक बंद रहता है। इसे चालू रखने के लिए: { $command }

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
        [one] { $count } आउटपुट फ़ाइल रखी गई जिसे यह रन फिर नहीं बनाता
        *[other] { $count } आउटपुट फ़ाइलें रखी गईं जिन्हें यह रन फिर नहीं बनाता
    }

journal.cli.backup.step.guide = जब बैकअप काम न कर रहा हो: { $guide_link }

journal.cli.setup.clean.confirm.detail.clear.if.present = मौजूद होने पर साफ़ करता है

journal.cli.setup.clean.confirm.detail.service.check = चलती सेवा जाँचता है और रोकता है

journal.cli.setup.clean.confirm.detail.service.linux = सेवा रोकता और बंद करता है

journal.cli.setup.clean.confirm.detail.service.macos = अगर सेवा लोड है, तो उसे अनलोड किया जाता है; उसकी plist फ़ाइल हटाई जाती है

journal.cli.setup.clean.confirm.detail.updates.off = अपने आप अपडेट बंद करता है

journal.cli.setup.clean.confirm.detail.windows.task = काम रोकता और मिटाता है

journal.cli.setup.clean.confirm.header.none = { $command } को इस इंस्टॉलेशन से हटाने के लिए कोई आइटम नहीं मिला; नीचे सब कुछ पहले से अनुपस्थित है या [{ $keep_marker }] चिह्नित है।

journal.cli.setup.clean.confirm.header.remove = { $command } नीचे [{ $remove_marker }] चिह्नित आइटम हटाएगा और [{ $keep_marker }] चिह्नित आइटम रखेगा।

journal.cli.setup.clean.confirm.label.agent.skill = एजेंट skill

journal.cli.setup.clean.confirm.label.config = कॉन्फ़िगरेशन

journal.cli.setup.clean.confirm.label.launcher = कमांड लॉन्चर

journal.cli.setup.clean.confirm.label.launcher.older = पुराना कमांड लॉन्चर

journal.cli.setup.clean.confirm.label.package.receipt = पैकेज इंस्टॉल रसीद

journal.cli.setup.clean.confirm.label.rclone.cache = { $tool } कैश

journal.cli.setup.clean.confirm.label.service = बैकग्राउंड सेवा

journal.cli.setup.clean.confirm.label.setup.backups = सेटअप लॉन्चर बैकअप

journal.cli.setup.clean.confirm.label.setup.state = जर्नल सेटअप स्थिति

journal.cli.setup.clean.confirm.label.skills.lock = skills लॉक

journal.cli.setup.clean.confirm.label.skills.state = skills स्थिति

journal.cli.setup.clean.confirm.label.update.service = अपने आप अपडेट सेवा

journal.cli.setup.clean.confirm.label.update.timer = अपने आप अपडेट टाइमर

journal.cli.setup.clean.confirm.label.windows.app.icon = जर्नल ऐप आइकन

journal.cli.setup.clean.confirm.label.windows.app.settings = जर्नल ऐप सेटिंग्स

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = जर्नल ऐप अस्थायी सेटिंग्स

journal.cli.setup.clean.confirm.label.windows.app.window = जर्नल ऐप विंडो डेटा

journal.cli.setup.clean.confirm.label.windows.resume.entry = साइन-इन के बाद फिर शुरू करने की प्रविष्टि

journal.cli.setup.clean.confirm.label.windows.resume.script = साइन-इन के बाद फिर शुरू करने की स्क्रिप्ट

journal.cli.setup.clean.confirm.label.windows.task = शेड्यूल किया गया काम

journal.cli.setup.clean.confirm.label.windows.task.xml = बैकग्राउंड काम की परिभाषा

journal.cli.setup.clean.confirm.label.windows.update.receipt = अपडेट रसीद

journal.cli.setup.clean.confirm.marker.keep = रखें

journal.cli.setup.clean.confirm.marker.remove = हटाएँ

journal.cli.setup.clean.confirm.note.none = आपका जर्नल पूरी तरह अनछुआ रहता है। अगर कोई चरण विफल हो, तो सफ़ाई रुक जाती है और बाद के चरण छोड़ दिए जाते हैं; अगर सभी चरण सफल हों, तो इस इंस्टॉलेशन को अनइंस्टॉल किया हुआ चिह्नित कर दिया जाता है।

journal.cli.setup.clean.confirm.note.remove = आपका जर्नल पूरी तरह अनछुआ रहता है। अगर कोई चरण विफल हो, तो सफ़ाई रुक जाती है और बाद के चरण छोड़ दिए जाते हैं।

journal.cli.setup.clean.confirm.reason.journal = आपके जर्नल का हिस्सा

journal.cli.setup.clean.confirm.reason.launcher.other = इस इंस्टॉलेशन का लॉन्चर नहीं है

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = कमांड लॉन्चर के साथ छोड़ा गया

journal.cli.setup.clean.confirm.reason.mismatch = इंस्टॉलेशन की जाँच मेल नहीं खाई

journal.cli.setup.clean.confirm.reason.not.file = यहाँ फ़ाइल अपेक्षित थी

journal.cli.setup.clean.confirm.reason.not.folder = सामान्य फ़ोल्डर नहीं है

journal.cli.setup.clean.confirm.reason.other.install = कोई दूसरा इंस्टॉलेशन इसे अब भी इस्तेमाल करता है

journal.cli.setup.clean.confirm.reason.other.install.unknown = दूसरे इंस्टॉलेशन जाँचे नहीं जा सके

journal.cli.setup.clean.confirm.reason.service.step.skipped = बैकग्राउंड सेवा के साथ छोड़ा गया

journal.cli.setup.clean.confirm.reason.skill.modified = इस इंस्टॉलेशन के skill से अलग है

journal.cli.setup.clean.confirm.reason.skill.other = इस इंस्टॉलेशन का skill नहीं है

journal.cli.setup.clean.confirm.reason.unverified = इस आइटम की पुष्टि नहीं हो सकी; चरण विफल हो सकता है

journal.cli.setup.clean.confirm.reason.worktree = git worktree में छोड़ा गया

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.target.windows.task = Windows बैकग्राउंड काम

journal.cli.backup.offload.restore.storage.elsewhere = आपके जर्नल ने { $dates } की कुछ रिकॉर्डिंग पहले वाले स्टोरेज में बैकअप की थीं। वह स्टोरेज सँभालकर रखें। अगर आप वापस उस पर स्विच कर सकें, तो वहाँ से उन रिकॉर्डिंग को रीस्टोर करने की कोशिश की जा सकती है।

journal.cli.backup.offload.restore.storage.skipped = आपके जर्नल ने पहले वाले स्टोरेज में जो रिकॉर्डिंग बैकअप की थीं, उनमें से कुछ वापस नहीं आईं।

journal.cli.backup.offload.restore.storage.unknown = आपका जर्नल यह नहीं बता सकता कि { $dates } की कुछ रिकॉर्डिंग किस बैकअप में हैं। जब तक पक्का न हो जाए, पहले वाला कोई भी बैकअप स्टोरेज सँभालकर रखें।

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
    [one] आपके जर्नल ने { $days } दिन की कुछ रिकॉर्डिंग पहले वाले स्टोरेज में बैकअप की थीं। वह स्टोरेज सँभालकर रखें। अगर आप वापस उस पर स्विच कर सकें, तो वहाँ से उन रिकॉर्डिंग को रीस्टोर करने की कोशिश की जा सकती है।
   *[other] आपके जर्नल ने { $days } अलग-अलग दिनों की कुछ रिकॉर्डिंग पहले वाले स्टोरेज में बैकअप की थीं। वह स्टोरेज सँभालकर रखें। अगर आप वापस उस पर स्विच कर सकें, तो वहाँ से उन रिकॉर्डिंग को रीस्टोर करने की कोशिश की जा सकती है।
}

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
    [one] आपका जर्नल यह नहीं बता सकता कि { $days } दिन की कुछ रिकॉर्डिंग किस बैकअप में हैं। जब तक पक्का न हो जाए, पहले वाला कोई भी बैकअप स्टोरेज सँभालकर रखें।
   *[other] आपका जर्नल यह नहीं बता सकता कि { $days } अलग-अलग दिनों की कुछ रिकॉर्डिंग किस बैकअप में हैं। जब तक पक्का न हो जाए, पहले वाला कोई भी बैकअप स्टोरेज सँभालकर रखें।
}

journal.cli.setup.narrate.step.warning = solstone journal setup: { $name } चेतावनी: { $message }

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
    [one] { $count } बातचीत का टेक्स्ट रखा गया जिसे अभी फिर टेक्स्ट में बदला नहीं जा सकता। बोली को टेक्स्ट में बदलने की सेटिंग्स बताती हैं कि यह किसका इंतज़ार कर रहा है। तैयार होने पर इसे फिर चलाएँ
   *[other] बातचीत के { $count } टेक्स्ट रखे गए जिन्हें अभी फिर टेक्स्ट में बदला नहीं जा सकता। बोली को टेक्स्ट में बदलने की सेटिंग्स बताती हैं कि ये किसका इंतज़ार कर रहे हैं। तैयार होने पर इसे फिर चलाएँ
}

journal.cli.backup.destination.concurrent = जाँच के दौरान बैकअप चालू हो गया, इसलिए यह गंतव्य सहेजा नहीं गया। { $error }

journal.cli.backup.destination.saved.unchecked = आपका बैकअप गंतव्य सहेज लिया गया, पर आपका जर्नल इसकी जाँच नहीं कर सका। { $error }

journal.cli.importer.body.apple.space.estimate = इस इंपोर्ट के लिए लगभग { $need } खाली जगह चाहिए हो सकती है। डिस्क पर { $free } खाली जगह है। इंपोर्ट फिर भी चलेगा।

journal.cli.signin.store.locked = आपका जर्नल चलाने वाले कंप्यूटर पर कीरिंग लॉक है। उसे अनलॉक करें और फिर कोशिश करें।

journal.cli.signin.store.unavailable = आपका जर्नल अभी उस कंप्यूटर का कुंजी स्टोर नहीं खोल सका जिस पर आपका जर्नल चल रहा है। थोड़ी देर में फिर कोशिश करें।

journal.cli.think.plan.muted = म्यूट किए गए पहलुओं के कारण { $name } छोड़ें: { $facets }

journal.cli.think.plan.no.active = { $name } छोड़ें क्योंकि कोई भी पहलू सक्रिय नहीं है

journal.cli.transcribe.parakeet.not.installed = इस कंप्यूटर पर Parakeet की बोली फ़ाइलें मौजूद नहीं हैं। उन्हें { $command } से डाउनलोड करें, फिर इसे दोबारा चलाएँ।

journal.cli.setup.clean.confirm.label.recognition.files = बोली और टेक्स्ट की पहचान वाली फ़ाइलें

journal.cli.setup.clean.reason.journal.running = आपका जर्नल अभी भी चल रहा है। जर्नल ऐप बंद करें, या अगर आपने इसे टर्मिनल में शुरू किया है तो अपना जर्नल रोकें, और उसके बाद यह कमांड फिर चलाएँ
