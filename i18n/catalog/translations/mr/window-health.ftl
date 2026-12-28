journal.setup.doctor.blocked = doctor ब्लॉकर अयशस्वी झाला

journal.setup.doctor.failed.status = doctor { $status } स्थितीसह पूर्ण झाले

journal.setup.doctor.incomplete = doctor JSONL स्ट्रीम { $event } शिवाय संपली

journal.setup.doctor.silent = doctor ने { $seconds } सेकंद कोणतीही प्रगती कळवली नाही

journal.setup.doctor.timeout = { $seconds } सेकंदांनंतर doctor चा टाइमआउट झाला

journal.setup.doctor.unreadable = doctor JSON पार्स करता आले नाही

journal.setup.mark.error = तुमच्या जर्नलची खूण लोड करता आली नाही. पुन्हा प्रयत्न करा.

journal.setup.mark.help = तुमच्या जर्नलसाठी एक वेगळी खूण. तुम्ही पेअर केलेला फोन किंवा दुसरा कॉम्प्युटरही ती दाखवतो, ज्यामुळे तुम्ही ती तपासू शकता.

journal.setup.mark.permanence = पुढे सुरू ठेवल्यास ही कायमची तुमच्या जर्नलची खूण होईल.

journal.setup.mark.title = तुमच्या जर्नलची खूण

journal.setup.mark.try.another = दुसरी पहा

journal.window.activity.type.ai.conversation = AI संभाषण

journal.window.activity.type.browsing = ब्राउझिंग

journal.window.activity.type.coding = कोडिंग

journal.window.activity.type.design = डिझाइन

journal.window.activity.type.email = ईमेल

journal.window.activity.type.gaming = गेमिंग

journal.window.activity.type.idle = वापरात नाही

journal.window.activity.type.media = मीडिया

journal.window.activity.type.meeting = मीटिंग

journal.window.activity.type.messaging = मेसेजिंग

journal.window.activity.type.mindfulness = माइंडफुलनेस

journal.window.activity.type.music = संगीत

journal.window.activity.type.nap = डुलकी

journal.window.activity.type.planning = नियोजन

journal.window.activity.type.productivity = उत्पादकता

journal.window.activity.type.reading = वाचन

journal.window.activity.type.sleep = झोप

journal.window.activity.type.social = सोशल मीडिया

journal.window.activity.type.terminal = टर्मिनल

journal.window.activity.type.video = व्हिडिओ

journal.window.activity.type.workout = वर्कआउट

journal.window.activity.type.writing = लेखन

journal.window.calendar.note.added = कॅलेंडरमधील इव्हेंट जोडला

journal.window.calendar.note.added.titled = कॅलेंडरमधील इव्हेंट जोडला: { $title }

journal.window.calendar.note.attendee.owner = { $name }, तुम्ही

journal.window.calendar.note.attendee.pair = { $attendees }; { $attendee }

journal.window.calendar.note.attendee.status = { $name } ({ $status })

journal.window.calendar.note.calendar = कॅलेंडर: { $calendar }

journal.window.calendar.note.calendar.account = कॅलेंडर: { $calendar } ({ $account })

journal.window.calendar.note.changed = कॅलेंडरमधील इव्हेंट बदलला

journal.window.calendar.note.changed.titled = कॅलेंडरमधील इव्हेंट बदलला: { $title }

journal.window.calendar.note.date = { $weekday }, { $day } { $month }, { $year }

journal.window.calendar.note.invited = आमंत्रित: { $attendees }

journal.window.calendar.note.invited.more = { $remaining ->
    [one] आमंत्रित: { $attendees }; आणि आणखी { $remaining }
   *[other] आमंत्रित: { $attendees }; आणि आणखी { $remaining }
}

journal.window.calendar.note.notes = नोट्स: { $notes }

journal.window.calendar.note.recorded = नोंद: { $date }, { $time } ({ $offset })

journal.window.calendar.note.removed = कॅलेंडरमधील इव्हेंट काढून टाकला

journal.window.calendar.note.removed.titled = कॅलेंडरमधील इव्हेंट काढून टाकला: { $title }

journal.window.calendar.note.repeats = पुनरावृत्ती: { $repeats }

journal.window.calendar.note.when.across.days = कधी: { $start_date }, { $start_time } ते { $end_date }, { $end_time }

journal.window.calendar.note.when.across.days.zoned = कधी: { $start_date }, { $start_time } ते { $end_date }, { $end_time } ({ $zone })

journal.window.calendar.note.when.all.day = कधी: { $date }, दिवसभर

journal.window.calendar.note.when.all.days = कधी: { $start_date } ते { $end_date }, दिवसभर

journal.window.calendar.note.when.same.day = कधी: { $date }, { $start_time } ते { $end_time }

journal.window.calendar.note.when.same.day.zoned = कधी: { $date }, { $start_time } ते { $end_time } ({ $zone })

journal.window.calendar.note.when.time = कधी: { $date }, { $time }

journal.window.calendar.note.when.time.zoned = कधी: { $date }, { $time } ({ $zone })

journal.window.calendar.note.where = कुठे: { $location }

journal.window.day.speech.waits = { $count ->
    [one] 1 नोंदीमध्ये { $language } ट्रान्सक्रिप्शनच्या प्रतीक्षेत असलेले ऑडिओ रेकॉर्डिंग आहे. ते ट्रान्सक्राइब झाल्यावर त्यातील बोलणे या दिवसात जोडले जाईल.
   *[other] { $count } नोंदींमध्ये { $language } ट्रान्सक्रिप्शनच्या प्रतीक्षेत असलेली ऑडिओ रेकॉर्डिंग आहेत. ती ट्रान्सक्राइब झाल्यावर त्यातील बोलणे या दिवसात जोडले जाईल.
}

journal.window.export.action.prepare.full = पूर्ण कॉपी तयार करा

journal.window.export.action.prepare.light = प्रोसेस केलेल्या मीडियाशिवाय कॉपी तयार करा

journal.window.export.breakdown.always.excluded = प्रोसेसिंग लॉग, पुन्हा तयार करता येणाऱ्या शोध निर्देशिका, कॅशे, लॉक फाइल आणि तात्पुरत्या फाइल वगळल्या जातात.

journal.window.export.breakdown.col.category = प्रकार

journal.window.export.breakdown.col.size = आकार

journal.window.export.breakdown.col.status = या कॉपीमध्ये

journal.window.export.breakdown.counting = मोजत आहे…

journal.window.export.breakdown.external.note = ज्या स्रोतांसाठी तुम्ही मूळ फाइल न ठेवण्याचा पर्याय निवडला, त्यांत जर्नलने काढलेली माहिती आणि संदर्भ असतात.

journal.window.export.breakdown.intro = एखाद्या रेकॉर्डिंगचे ट्रान्सक्रिप्ट किंवा वर्णन जर्नलकडे असेल किंवा ते रिकामे असल्याची खात्री झाली असेल, तरच ते वगळता येते.

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = या जर्नलमध्ये साठवलेले नाही; बॅकअपमध्ये हलवण्याची नोंद आणि बॅकअप सेटिंग्ज ZIP मध्ये राहतात

journal.window.export.breakdown.offloaded.title = आधीच फक्त बॅकअपमध्ये

journal.window.export.breakdown.processed.note = { $files }, इंपोर्ट केलेल्या ऑडिओसह · ट्रान्सक्रिप्ट आणि वर्णन राहतात

journal.window.export.breakdown.processed.title = प्रोसेस केलेला ऑडिओ आणि व्हिडिओ

journal.window.export.breakdown.rest.note = { $files } · ट्रान्सक्रिप्ट, सारांश, फोटो, तुम्ही ठेवलेल्या इंपोर्टच्या मूळ फाइल, सेटिंग्ज आणि क्रेडेंशियल

journal.window.export.breakdown.rest.title = इतर सर्वकाही

journal.window.export.breakdown.status.backup = फक्त बॅकअपमध्ये

journal.window.export.breakdown.status.included = समाविष्ट

journal.window.export.breakdown.status.none = काहीही नाही

journal.window.export.breakdown.status.omitted = वगळले

journal.window.export.breakdown.status.unreadable = नोंद वाचता आली नाही

journal.window.export.breakdown.summary = काय समाविष्ट आहे आणि काय वगळले आहे

journal.window.export.breakdown.unknown = अज्ञात

journal.window.export.breakdown.unprocessed.note = { $files } · अजून प्रोसेस झालेले नाही, अयशस्वी झाले, किंवा जर्नलच्या तपासण्यांमुळे ठेवले आहे

journal.window.export.breakdown.unprocessed.title = इतर ऑडिओ आणि व्हिडिओ

journal.window.export.browser.hint = तुम्ही ही कॉपी जिथे सेव्ह कराल, तिथे सुमारे { $size } मोकळी जागा लागेल.

journal.window.export.browser.started.body = फाइल कुठे सेव्ह होते आणि केव्हा पूर्ण होते ते तुमचा ब्राउझर किंवा ॲप सांभाळते. ते थांबले, तर तिथेच पुन्हा सुरू करा किंवा ही कॉपी तयार असेपर्यंत "कॉपी डाउनलोड करा" पुन्हा निवडा.

journal.window.export.browser.started.title = डाउनलोड सुरू झाले

journal.window.export.busy.other = दुसरे डिव्हाइस सध्या तुमच्या जर्नलची कॉपी तयार किंवा डाउनलोड करत आहे. ते पूर्ण झाल्यावर पुन्हा प्रयत्न करा.

journal.window.export.cancelled.body = अर्धवट तयार झालेली कॉपी काढून टाकली आणि { $drive } वर जागा मोकळी केली.

journal.window.export.cancelled.title = तयार करणे रद्द केले

journal.window.export.check.again = पुन्हा तपासा

journal.window.export.days.count = { $count ->
    [one] { $count } दिवस
   *[other] { $count } दिवस
}

journal.window.export.days.formatted = { $quantity ->
    [one] { $count } दिवस
   *[other] { $count } दिवस
}

journal.window.export.disambig.backup = बॅकअप: वेळापत्रकानुसार सतत घेतलेल्या एन्क्रिप्टेड कॉपी. बॅकअप पेजवर सेट अप करा किंवा रिस्टोअर करा.

journal.window.export.disambig.export = एक्सपोर्ट: तुमच्या सेटिंग्ज आणि क्रेडेंशियलसह या जर्नलची एकदाच घेतलेली, कुठेही नेता येणारी ZIP.

journal.window.export.disambig.merge = एकत्र करा: या जर्नलच्या सेटिंग्ज आणि कनेक्शनमध्ये बदल न करता दुसऱ्या जर्नलमधील दिवस, घटक, पैलू आणि इंपोर्ट या जर्नलमध्ये एकत्र करा. इंपोर्ट व्ह्यूवरून सुरू करा.

journal.window.export.disambig.summary = एक्सपोर्ट, बॅकअप की एकत्र करणे?

journal.window.export.drive.journal = तुमच्या जर्नलचा ड्राइव्ह

journal.window.export.drive.label.journal = जर्नलचा ड्राइव्ह

journal.window.export.drive.label.temp = जर्नलचा तात्पुरता ड्राइव्ह

journal.window.export.drive.temp = तुमच्या जर्नलचा तात्पुरता ड्राइव्ह

journal.window.export.err.busy.body = आधीच दुसरी कॉपी तयार होत आहे किंवा डाउनलोड होत आहे. ती पूर्ण झाल्यावर पुन्हा प्रयत्न करा.

journal.window.export.err.busy.title = दुसरी कॉपी तयार होत आहे

journal.window.export.err.checksum.action = पुन्हा सेव्ह करून पहा

journal.window.export.err.checksum.body = डाउनलोड केलेल्या फाइलची पडताळणी झाली नाही, त्यामुळे त्या ठिकाणी आधी असलेली फाइल जशीच्या तशी ठेवली आहे. पुन्हा सेव्ह करून पहा.

journal.window.export.err.checksum.title = सेव्ह केलेली फाइल तुमच्या जर्नलशी जुळली नाही

journal.window.export.err.copy.unconfirmed.action = सध्याची कॉपी तपासा

journal.window.export.err.copy.unconfirmed.body = ही तीच तयार केलेली कॉपी आहे का याची खात्री करता आली नाही, त्यामुळे अपूर्ण सेव्ह काढून टाकले आणि त्या ठिकाणी आधी असलेली फाइल जशीच्या तशी ठेवली आहे. पुन्हा सेव्ह करण्यापूर्वी सध्याची कॉपी तपासा.

journal.window.export.err.copy.unconfirmed.title = या तयार केलेल्या कॉपीची खात्री करता आली नाही

journal.window.export.err.dest.write.body = ड्राइव्ह डिस्कनेक्ट झाला किंवा लेखन स्वीकारले नाही. तुमची प्रगती तिथे सेव्ह करता आली नाही. ड्राइव्ह पुन्हा कनेक्ट करा किंवा दुसरे स्थान निवडा.

journal.window.export.err.dest.write.title = निवडलेल्या ड्राइव्हवर लिहिण्याचे काम पूर्ण करता आले नाही

journal.window.export.err.download.body = तयार केलेली ZIP नाही किंवा वाचता येत नाही. नवीन कॉपी तयार करा, आणि हे पुन्हा घडल्यास मदत घ्या.

journal.window.export.err.download.title = ही कॉपी डाउनलोड करता आली नाही

journal.window.export.err.erased.body = ट्रॅशमधून आयटम कायमचे मिटवले गेले, त्यामुळे आधी तयार केलेली कॉपी काढून टाकली. तयार असाल तेव्हा नवीन कॉपी तयार करा.

journal.window.export.err.erased.title = ट्रॅश मिटवल्यानंतर तयार केलेली कॉपी काढून टाकली

journal.window.export.err.expired.action = नवीन कॉपी तयार करा

journal.window.export.err.expired.body = ही कॉपी 24 तास न वापरता पडून राहिली, त्यामुळे जागा मोकळी करण्यासाठी ती काढून टाकली. तयार असाल तेव्हा नवीन कॉपी तयार करा.

journal.window.export.err.expired.title = तयार केलेल्या कॉपीची मुदत संपली

journal.window.export.err.generic.body = तयार करण्याचे काम मध्येच थांबले, त्यामुळे अर्धवट ZIP ठेवली नाही. पुन्हा प्रयत्न करा, आणि ते पुन्हा थांबल्यास मदत घ्या.

journal.window.export.err.generic.title = ही कॉपी तयार करता आली नाही

journal.window.export.err.no.space.action = प्रोसेस केलेल्या मीडियाशिवाय निवडा

journal.window.export.err.no.space.macos = अपूर्ण कॉपी काढून टाकली आणि जागा मोकळी केली. प्रोसेस केलेल्या मीडियाशिवाय कॉपी करून पहा, किंवा तुमच्या mac वरील journal ॲपच्या ॲडमिन टर्मिनलमधून थेट एक्स्टर्नल ड्राइव्हवर एक्सपोर्ट करा.

journal.window.export.err.no.space.macos.light = अपूर्ण कॉपी काढून टाकली आणि जागा मोकळी केली. { $drive } वर जागा मोकळी करा, किंवा तुमच्या mac वरील journal ॲपच्या ॲडमिन टर्मिनलमधून थेट एक्स्टर्नल ड्राइव्हवर एक्सपोर्ट करा.

journal.window.export.err.no.space.other = अपूर्ण कॉपी काढून टाकली आणि जागा मोकळी केली. प्रोसेस केलेल्या मीडियाशिवाय कॉपी करून पहा, किंवा तुमच्या जर्नलच्या कॉम्प्युटरवरील टर्मिनलमधून थेट एक्स्टर्नल ड्राइव्हवर एक्सपोर्ट करा.

journal.window.export.err.no.space.other.light = अपूर्ण कॉपी काढून टाकली आणि जागा मोकळी केली. { $drive } वर जागा मोकळी करा, किंवा तुमच्या जर्नलच्या कॉम्प्युटरवरील टर्मिनलमधून थेट एक्स्टर्नल ड्राइव्हवर एक्सपोर्ट करा.

journal.window.export.err.no.space.title = { $drive } वरील जागा संपली

journal.window.export.err.revoked.body = तुमच्या जर्नलने हे डिव्हाइस स्वीकारणे थांबवले, त्यामुळे ट्रान्सफर थांबला आणि तयार केलेली कॉपी काढून टाकली. हे डिव्हाइस पुन्हा पेअर करा, मग नवीन कॉपी तयार करा.

journal.window.export.err.revoked.title = हे डिव्हाइस तुमच्या जर्नलपर्यंत पोहोचू शकत नाही

journal.window.export.err.source.changed.action = पुन्हा तयार करा

journal.window.export.err.source.changed.body = पॅक करणे पूर्ण होण्यापूर्वी तुमच्या जर्नलमध्ये काहीतरी बदलले, त्यामुळे अर्धवट ZIP ठेवली नाही. पुन्हा तयार करून पहा.

journal.window.export.err.source.changed.title = पॅक करताना तुमच्या जर्नलमध्ये बदल झाला

journal.window.export.files.count = { $count ->
    [one] { $count } फाइल
   *[other] { $count } फाइल
}

journal.window.export.files.formatted = { $quantity ->
    [one] { $count } फाइल
   *[other] { $count } फाइल
}

journal.window.export.measuring.initial = तुमचे जर्नल मोजत आहे. मोठे जर्नल असेल तर थोडा वेळ लागू शकतो.

journal.window.export.mode.full.label = पूर्ण कॉपी

journal.window.export.mode.full.restore = ही कॉपी रिस्टोअर केल्याने तुमचे जर्नल आत्ता आहे तसे परत येते, त्यातील रेकॉर्डिंग पुन्हा वाजवणे आणि पुन्हा प्रोसेस करणे यासह.

journal.window.export.mode.full.summary = या जर्नलमध्ये सध्या असलेले सर्वकाही: तुमचे दिवस, सारांश, घटक, पैलू, ट्रान्सक्रिप्ट, मूळ ऑडिओ आणि व्हिडिओ, फोटो, इंपोर्ट, सेटिंग्ज आणि क्रेडेंशियल.

journal.window.export.mode.group.label = कॉपीचा प्रकार

journal.window.export.mode.light.label = प्रोसेस केलेल्या मीडियाशिवाय

journal.window.export.mode.light.restore = वगळलेला भाग तुमच्या बॅकअपमध्येही नसेल, तर तो तुम्ही पुन्हा वाजवू किंवा प्रोसेस करू शकत नाही.

journal.window.export.mode.light.summary = तुमच्या जर्नलने आधीच प्रोसेस केलेला ऑडिओ आणि व्हिडिओ वगळला जातो. तुमच्या सेटिंग्ज आणि क्रेडेंशियलसह इतर सर्वकाही तसेच राहते.

journal.window.export.mode.needs.space = जास्त जागा लागेल

journal.window.export.mode.savings = प्रोसेस केलेला { $size } ऑडिओ आणि व्हिडिओ वगळला जातो

journal.window.export.move.step1 = ही कॉपी सेव्ह किंवा डाउनलोड करा आणि ती पूर्ण झाल्याची खात्री करा (अपडेट केलेली solstone ॲप्स तुम्ही "कॉपी सेव्ह करा" वापरल्यावर तिची पडताळणी करतात; नाहीतर SHA-256 चेकसम तपासा).

journal.window.export.move.step2 = नवीन जर्नल सुरू करण्यापूर्वी तुमचे जुने जर्नल थांबवा. दोन्ही एकाच वेळी चालवू नका.

journal.window.export.move.step3 = तुमच्या नवीन कॉम्प्युटरवर ZIP उघडून फाइल काढा, तुमचे जर्नल सेट अप करताना ते फोल्डर निवडा आणि नेटवर्क आणि बॅकअप स्थितीसह अलीकडचे काही दिवस तपासा.

journal.window.export.move.step4 = नवीन जर्नल व्यवस्थित सुरू झाल्यावर, तात्पुरती ZIP हटवा आणि जुनी कॉपी वापरणे बंद करा.

journal.window.export.move.summary = तुमचे जर्नल नवीन कॉम्प्युटरवर हलवायचे आहे का?

journal.window.export.offload.degraded.body = काही जुनी रेकॉर्डिंग कदाचित फक्त तुमच्या बॅकअपमध्ये असतील आणि या ZIP मध्ये नसतील. तुमचा बॅकअप जपून ठेवा आणि हे जर्नल बंद करण्यापूर्वी मदत घ्या.

journal.window.export.offload.degraded.title = बॅकअपमध्ये हलवलेल्या मीडियाची पूर्ण नोंद वाचता आली नाही

journal.window.export.offload.healthy.body = बॅकअपमध्ये हलवलेली { $size } रेकॉर्डिंग या जर्नलमध्ये नाहीत आणि या ZIP मध्ये नसतील. तुमच्या बॅकअप सेटिंग्ज आणि हलवल्याची नोंद यात समाविष्ट आहे, त्यामुळे तुमच्याकडे बॅकअप आणि रिकव्हरी की असल्यास रिस्टोअर केलेले जर्नल ते दिवस पुन्हा आणू शकते.

journal.window.export.offload.healthy.link = आधी बॅकअपमधून दिवस रिस्टोअर करा

journal.window.export.offload.healthy.title = { $days } ची जुनी रेकॉर्डिंग फक्त तुमच्या बॅकअपमध्ये आहेत

journal.window.export.offload.paused.body = बॅकअपमध्ये हलवलेली { $size } रेकॉर्डिंग या जर्नलमध्ये नाहीत आणि या ZIP मध्ये नसतील. तुमचा बॅकअप सध्या पॉज केला आहे, त्यामुळे हे जर्नल बंद करण्यापूर्वी बॅकअप पुन्हा सुरू करा किंवा तपासा.

journal.window.export.offload.paused.title = { $days } ची जुनी रेकॉर्डिंग फक्त तुमच्या पॉज केलेल्या बॅकअपमध्ये आहेत

journal.window.export.offload.unconfirmed.body = बॅकअपमध्ये हलवलेली { $size } रेकॉर्डिंग या जर्नलमध्ये नाहीत आणि या ZIP मध्ये नसतील. तुमचा बॅकअप ती रिस्टोअर करू शकतो का याची खात्री तुमच्या जर्नलला करता आली नाही. हे जर्नल बंद करण्यापूर्वी बॅकअप उघडा आणि ती रिस्टोअर करून पहा.

journal.window.export.offload.unconfirmed.title = { $days } ची जुनी रेकॉर्डिंग रिस्टोअर करता येतात का याची खात्री करता आली नाही

journal.window.export.offload.unreachable.body = बॅकअपमध्ये हलवलेली { $size } रेकॉर्डिंग या जर्नलमध्ये नाहीत आणि या ZIP मध्ये नसतील. सध्या तुमच्या बॅकअपशी संपर्क होत नसल्यामुळे, हे जर्नल बंद करण्यापूर्वी बॅकअप तपासा.

journal.window.export.offload.unreachable.title = { $days } ची जुनी रेकॉर्डिंग फक्त तुमच्या संपर्क न होणाऱ्या बॅकअपमध्ये आहेत

journal.window.export.open.backup = बॅकअप उघडा

journal.window.export.preparing.background = तुमचे जर्नल हे पार्श्वभूमीत तयार करते. तुम्ही ही विंडो बंद करू शकता किंवा हे पेज सोडू शकता आणि तयार झाल्यावर परत येऊ शकता.

journal.window.export.preparing.cancel = तयार करणे रद्द करा

journal.window.export.preparing.cancelling = रद्द करत आहे आणि जागा मोकळी करत आहे…

journal.window.export.preparing.full = तुमची पूर्ण कॉपी तयार करत आहे

journal.window.export.preparing.light = प्रोसेस केलेल्या मीडियाशिवाय तुमची कॉपी तयार करत आहे

journal.window.export.preparing.progress = { $total } पैकी { $done } पॅक झाले · { $files_total } पैकी { $files_done }

journal.window.export.preparing.scanning = पॅक करण्यापूर्वी तुमचे जर्नल तपासत आहे…

journal.window.export.preparing.verifying = तयार केलेली कॉपी तपासत आहे…

journal.window.export.ready.changed.body = तुम्ही तरीही ही कॉपी डाउनलोड करू शकता, किंवा नवीन कॉपी तयार करण्यासाठी ती टाकून देऊ शकता.

journal.window.export.ready.changed.title = ही कॉपी तयार केल्यापासून तुमच्या जर्नलमध्ये बदल झाले आहेत

journal.window.export.ready.checksum.copied = कॉपी केले

journal.window.export.ready.checksum.copy = चेकसम कॉपी करा

journal.window.export.ready.contents.full = समाविष्ट: { $days }, { $files }, या जर्नलमधील मूळ ऑडिओ आणि व्हिडिओ, फोटो, तुम्ही ठेवलेल्या इंपोर्टच्या फाइल, सेटिंग्ज आणि क्रेडेंशियल.

journal.window.export.ready.contents.light = समाविष्ट: { $days }, { $files }, ट्रान्सक्रिप्ट, सारांश, फोटो, तुम्ही ठेवलेल्या इंपोर्टच्या फाइल, प्रोसेस न केलेला मीडिया, सेटिंग्ज आणि क्रेडेंशियल. वगळले: प्रोसेस केलेला { $omitted_size } ऑडिओ आणि व्हिडिओ ({ $omitted_files }).

journal.window.export.ready.contents.summary = या कॉपीमध्ये काय आहे ते तपासा

journal.window.export.ready.credentials = या कॉपीमध्ये तुमच्या सेटिंग्ज आणि क्रेडेंशियल समाविष्ट आहेत. सेव्ह केलेली फाइल एखाद्या खाजगी कीप्रमाणे सांभाळा आणि सेव्ह केल्यानंतर तयार केलेली कॉपी टाकून द्या. न वापरलेली कॉपी 24 तासांनंतर आपोआप काढून टाकली जाते.

journal.window.export.ready.discard = कॉपी टाकून द्या

journal.window.export.ready.discard.active = सध्या डाउनलोड सुरू आहे. टाकून देण्यापूर्वी ट्रान्सफर थांबवा किंवा तो पूर्ण होण्याची वाट पहा.

journal.window.export.ready.discard.keep = ठेवा

journal.window.export.ready.discard.prompt = ही तयार केलेली कॉपी टाकून देऊन { $drive } वर { $size } जागा मोकळी करायची का?

journal.window.export.ready.discarded.body = { $drive } वर { $size } जागा मोकळी केली.

journal.window.export.ready.discarded.title = तयार केलेली कॉपी टाकून दिली

journal.window.export.ready.download = कॉपी डाउनलोड करा

journal.window.export.ready.meta = { $mode } · { $size } · तयार केले: { $when }

journal.window.export.ready.meta.dated = { $mode } · { $size } · तयार केले: { $day }, { $time }

journal.window.export.ready.save = कॉपी सेव्ह करा…

journal.window.export.ready.title = कॉपी तयार आहे

journal.window.export.sized.counting.again = मोजणीची वेळ: { $measured_at } · { $days } · { $files }. आता पुन्हा मोजत आहे.

journal.window.export.sized.on.date = मोजणीची वेळ: { $measured_at } · { $days } · { $files }

journal.window.export.space.both.macos = { $drive } वर { $free } मोकळी जागा आहे. लहान कॉपी तयार करण्यासाठीही सुमारे { $light } जागा लागते. { $drive } वर जागा मोकळी करा, किंवा तुमच्या mac वरील journal ॲपच्या ॲडमिन टर्मिनलमधून थेट एक्स्टर्नल ड्राइव्हवर एक्सपोर्ट करा.

journal.window.export.space.both.other = { $drive } वर { $free } मोकळी जागा आहे. लहान कॉपी तयार करण्यासाठीही सुमारे { $light } जागा लागते. { $drive } वर जागा मोकळी करा, किंवा तुमच्या जर्नलच्या कॉम्प्युटरवरील टर्मिनलमधून थेट एक्स्टर्नल ड्राइव्हवर एक्सपोर्ट करा.

journal.window.export.space.both.title = { $drive } वर पुरेशी मोकळी जागा नाही

journal.window.export.space.choose.another = दुसरे स्थान निवडा

journal.window.export.space.cli.macos = तुमचे जर्नल चालणाऱ्या mac वरील journal ॲपच्या journal मेनूमधून ॲडमिन टर्मिनल उघडा निवडा आणि पुढील कमांड चालवा (यामुळे तुमच्या जर्नलच्या कॉम्प्युटरवर दुसरी कॉपी न ठेवता थेट एक्स्टर्नल ड्राइव्हवर लिहिले जाते):

journal.window.export.space.cli.other = तुमचे जर्नल चालणाऱ्या कॉम्प्युटरवरील टर्मिनलमधून पुढील कमांड चालवा (यामुळे तुमच्या जर्नलच्या कॉम्प्युटरवर दुसरी कॉपी न ठेवता थेट एक्स्टर्नल ड्राइव्हवर लिहिले जाते):

journal.window.export.space.cli.summary = थेट एक्स्टर्नल ड्राइव्हवर एक्सपोर्ट करा

journal.window.export.space.device.desktop.body = ही कॉपी { $needed } आकाराची आहे आणि त्या ड्राइव्हवर { $free } मोकळी जागा आहे. दुसरा ड्राइव्ह निवडा, किंवा प्रोसेस केलेल्या मीडियाशिवाय कॉपी ({ $light }) तयार करा.

journal.window.export.space.device.desktop.body.light = ही कॉपी { $needed } आकाराची आहे आणि त्या ड्राइव्हवर { $free } मोकळी जागा आहे. जास्त मोकळी जागा असलेला दुसरा ड्राइव्ह निवडा.

journal.window.export.space.device.desktop.title = निवडलेल्या ड्राइव्हवर पुरेशी मोकळी जागा नाही

journal.window.export.space.device.mobile.body = ही कॉपी { $needed } आकाराची आहे आणि या डिव्हाइसवर { $free } मोकळी जागा आहे. प्रोसेस केलेल्या मीडियाशिवाय कॉपी ({ $light }) निवडा, एक्स्टर्नल ड्राइव्हवर सेव्ह करा, किंवा कॉम्प्युटरवरून डाउनलोड करा.

journal.window.export.space.device.mobile.body.light = ही कॉपी { $needed } आकाराची आहे आणि या डिव्हाइसवर { $free } मोकळी जागा आहे. जागा मोकळी करा, एक्स्टर्नल ड्राइव्हवर सेव्ह करा, किंवा कॉम्प्युटरवरून डाउनलोड करा.

journal.window.export.space.device.mobile.title = या डिव्हाइसवर पुरेशी मोकळी जागा नाही

journal.window.export.space.ok = { $drive }: { $free } मोकळी जागा · ही कॉपी तयार करण्यासाठी सुमारे { $needed } जागा लागेल

journal.window.export.space.switch.light = प्रोसेस केलेल्या मीडियाशिवाय पर्यायावर जा

journal.window.export.space.tight.macos = पूर्ण कॉपी तयार करण्यासाठी { $drive } वर सुमारे { $needed } जागा लागते आणि { $free } मोकळी आहे. तुम्ही येथे प्रोसेस केलेल्या मीडियाशिवाय कॉपी ({ $light }) तयार करू शकता, किंवा तुमच्या mac वरील journal ॲपच्या ॲडमिन टर्मिनलमधून पूर्ण कॉपी थेट एक्स्टर्नल ड्राइव्हवर लिहू शकता.

journal.window.export.space.tight.other = पूर्ण कॉपी तयार करण्यासाठी { $drive } वर सुमारे { $needed } जागा लागते आणि { $free } मोकळी आहे. तुम्ही येथे प्रोसेस केलेल्या मीडियाशिवाय कॉपी ({ $light }) तयार करू शकता, किंवा तुमच्या जर्नलच्या कॉम्प्युटरवरील टर्मिनलमधून पूर्ण कॉपी थेट एक्स्टर्नल ड्राइव्हवर लिहू शकता.

journal.window.export.space.tight.title = पूर्ण कॉपीसाठी { $drive } वर पुरेशी मोकळी जागा नाही

journal.window.export.subtitle = दुसऱ्या कॉम्प्युटरवर नेण्यासाठी किंवा ठेवण्यासाठी तुमच्या जर्नलची कुठेही नेता येणारी ZIP तयार करा.

journal.window.export.title = एक्सपोर्ट

journal.window.export.transfer.awake = सेव्ह करताना हा कॉम्प्युटर जागा ठेवत आहे.

journal.window.export.transfer.cancel = सेव्ह रद्द करा

journal.window.export.transfer.cleanup.body = तुमची सेव्ह केलेली कॉपी पडताळली आहे. तयार केलेली कॉपी काढून टाकल्यास डिस्कवरील जागा मोकळी होते आणि तुमच्या क्रेडेंशियलची अतिरिक्त कॉपीही निघून जाते.

journal.window.export.transfer.cleanup.discard = तयार केलेली कॉपी टाकून द्या

journal.window.export.transfer.cleanup.keep = 24 तास ठेवा

journal.window.export.transfer.cleanup.title = आत्ता { $drive } वर { $size } जागा मोकळी करायची का?

journal.window.export.transfer.destination = स्थान: { $dest }

journal.window.export.transfer.handed.body = सेव्ह करणे पूर्ण झाले याची खात्री करण्यासाठी "फाइल" ॲप तपासा, मग जागा मोकळी करण्यासाठी येथे तयार केलेली कॉपी टाकून द्या.

journal.window.export.transfer.handed.provider.body = सेव्ह करणे पूर्ण झाले याची खात्री करण्यासाठी ते स्थान तपासा, मग जागा मोकळी करण्यासाठी येथे तयार केलेली कॉपी टाकून द्या.

journal.window.export.transfer.handed.provider.title = तुम्ही निवडलेल्या स्थानाकडे कॉपी दिली

journal.window.export.transfer.handed.title = "फाइल" ॲपकडे कॉपी दिली

journal.window.export.transfer.mobile.keep.open = मोठे ट्रान्सफर सुरू असताना solstone ॲप उघडे ठेवा, किंवा पॉज करून नंतर पुन्हा सुरू करा.

journal.window.export.transfer.pause = पॉज करा

journal.window.export.transfer.paused.body = आत्तापर्यंत { $total } पैकी { $done } सेव्ह झाले आहे. तुमची प्रगती या डिव्हाइसवर ठेवली आहे आणि थांबलेल्या ठिकाणापासूनच पुढे सुरू होईल.

journal.window.export.transfer.paused.disconnected = तुमच्या जर्नलशी असलेले कनेक्शन तुटले. ते परत आल्यावर "ट्रान्सफर पुन्हा सुरू करा" निवडा.

journal.window.export.transfer.paused.relay = रिलेवर हलवले. तुमच्या लोकल नेटवर्कबाहेर मोठ्या ट्रान्सफरला जास्त वेळ लागतो.

journal.window.export.transfer.paused.title = ट्रान्सफर पॉज केले

journal.window.export.transfer.progress.lan = { $total } पैकी { $done } · { $rate } · लोकल नेटवर्कवरून

journal.window.export.transfer.progress.plain = { $total } पैकी { $done }

journal.window.export.transfer.progress.relay = { $total } पैकी { $done } · { $rate } · रिलेवरून

journal.window.export.transfer.resume = ट्रान्सफर पुन्हा सुरू करा

journal.window.export.transfer.reveal.explorer = File Explorer मध्ये दाखवा

journal.window.export.transfer.reveal.files = Files मध्ये दाखवा

journal.window.export.transfer.reveal.finder = Finder मध्ये दाखवा

journal.window.export.transfer.rolling = तुमचा ट्रान्सफर सुरू असताना ही कॉपी तयार राहते.

journal.window.export.transfer.saved.body = { $size } सेव्ह केले आणि तुमच्या जर्नलच्या चेकसमशी पडताळले.

journal.window.export.transfer.saved.title = कॉपी सेव्ह करून पडताळली

journal.window.export.transfer.saving.computer = या कॉम्प्युटरवर सेव्ह करत आहे

journal.window.export.transfer.saving.device = या डिव्हाइसवर सेव्ह करत आहे

journal.window.export.transfer.saving.mac = या mac वर सेव्ह करत आहे

journal.window.export.transfer.verifying = सेव्ह केलेली फाइल तपासत आहे…

journal.window.health.accessible.label.active = सक्रिय

journal.window.health.accessible.label.none = काहीही नाही

journal.window.health.accessible.label.services.all.running = सेवा: सर्व सुरू आहेत

journal.window.health.accessible.label.services.need.attention = सेवा: लक्ष देण्याची गरज आहे

journal.window.health.accessible.label.services.status.unavailable = सेवा: स्थिती उपलब्ध नाही

journal.window.health.accessible.label.services.warning = सेवा: चेतावणी

journal.window.health.accessible.label.stale = जुने झाले

journal.window.health.accessible.label.stale.not.responding = जुने झाले, प्रतिसाद देत नाही

journal.window.health.accessible.name.health.loading = सिस्टमची स्थिती: लोड होत आहे

journal.window.health.accessible.name.health.summary.metrics = सिस्टमच्या स्थितीचा सारांश मोजमाप

journal.window.health.accessible.name.queues.loading = रांगा: लोड होत आहे

journal.window.health.accessible.name.schedules.loading = वेळापत्रके: लोड होत आहे

journal.window.health.accessible.name.services.loading = सेवा: लोड होत आहे

journal.window.health.accessible.name.set.aside.work.pages = बाजूला ठेवलेल्या कामाची पाने

journal.window.health.accessible.name.status.loading = स्थिती: लोड होत आहे

journal.window.health.accessible.name.status.summary.metrics = स्थितीचा सारांश मोजमाप

journal.window.health.accessible.name.tasks.loading = टास्क: लोड होत आहे

journal.window.health.accessible.name.thinking.loading = विचारप्रक्रिया: लोड होत आहे

journal.window.health.action.a.required.field.is.missing = आवश्यक फील्ड रिकामी आहे.

journal.window.health.action.import.retry.from.stage.stage.will.be.available.in = { $slot1 }{ $stage }{ $slot2 }टप्प्यावरून इंपोर्टचा पुन्हा प्रयत्न पुढील अपडेटमध्ये उपलब्ध होईल

journal.window.health.action.import.retry.will.be.available.in.a.future.update = इंपोर्टचा पुन्हा प्रयत्न पुढील अपडेटमध्ये उपलब्ध होईल

journal.window.health.action.missing.day = { $slot1 } दिलेले नाही

journal.window.health.action.missing.import.id = { $slot1 } दिलेले नाही

journal.window.health.action.missing.unit = { $slot1 } दिलेले नाही

journal.window.health.action.no.model.is.chosen.yet.choose.one.in.thinking = अजून कोणतेही मॉडेल निवडलेले नाही. विचारप्रक्रियेमध्ये एक निवडा आणि पुन्हा प्रयत्न करा.

journal.window.health.action.one.of.those.values.couldn.t.be.used = त्यांपैकी एक मूल्य वापरता आले नाही.

journal.window.health.action.pause.backfill.save.failed = ते सेटिंग सध्या सेव्ह करता आले नाही.

journal.window.health.action.reprocess.failed.cause = पुन्हा प्रोसेस करता आले नाही:{ $slot1 }{ $cause }

journal.window.health.action.retry.identity.invalid = पुन्हा प्रयत्न करण्याची ओळख अवैध आहे

journal.window.health.action.retry.record.unrecognized = पुन्हा प्रयत्न करण्याची नोंद ओळखता आली नाही

journal.window.health.action.saved.request.could.not.be.read = सेव्ह केलेली विनंती वाचता आली नाही

journal.window.health.action.that.day.couldn.t.be.used = तो दिवस वापरता आला नाही.

journal.window.health.action.that.work.has.changed.since.this.list.was.checked = ही सूची तपासल्यापासून त्या कामात बदल झाला आहे. त्याची स्थिती रिफ्रेश होत आहे.

journal.window.health.action.that.work.is.no.longer.set.aside = ते काम आता बाजूला ठेवलेले नाही

journal.window.health.action.the.background.service.could.not.be.reached.the.safety = बॅकग्राउंड सर्व्हिसशी संपर्क होऊ शकला नाही. सुरक्षा थांबा अजूनही लागू आहे.

journal.window.health.action.the.retry.could.not.be.checked = पुन्हा प्रयत्न तपासता आला नाही.

journal.window.health.action.the.safety.hold.is.still.in.place.checking.the = सुरक्षा थांबा अजूनही लागू आहे. जर्नलची स्थिती पुन्हा तपासत आहे.

journal.window.health.action.the.source.still.cannot.be.read.as.usable.media = स्रोत अजूनही वापरण्याजोगा मीडिया म्हणून वाचता येत नाही. पुन्हा प्रयत्न करण्यापूर्वी तो बदला

journal.window.health.action.this.work.is.still.held.after.checking.its.source = स्रोत तपासल्यानंतरही हे काम अजून रोखून ठेवले आहे

journal.window.health.action.unknown.reprocess.flavor = पुन्हा प्रोसेस करण्याचा प्रकार अज्ञात आहे

journal.window.health.action.you.can.only.reprocess.past.days.today.and.future = फक्त मागील दिवसच पुन्हा प्रोसेस करता येतात. आजचे आणि पुढील दिवस अजून तयार नाहीत.

journal.window.health.action.your.request.is.saved.it.will.run.when.your = तुमची विनंती सेव्ह केली आहे. तुमच्या जर्नलची बॅकग्राउंड सर्व्हिस सुरू झाल्यावर ती चालेल.

journal.window.health.action.your.retry.request.is.saved.the.journal.will.check = पुन्हा प्रयत्न करण्याची तुमची विनंती सेव्ह केली आहे. पुन्हा प्रयत्न करण्यापूर्वी जर्नल हे काम तपासेल.

journal.window.health.agent.errors.many = आजच्या त्रुटी

journal.window.health.agent.errors.one = आजची त्रुटी

journal.window.health.backlog.action.process.now = दिवसाला प्राधान्य द्या

journal.window.health.backlog.action.redo.scratch = वर्णन पुन्हा तयार करा

journal.window.health.backlog.bucket.description = काही दिवस आपोआप पुन्हा प्रयत्न करतात; इतरांना तुमच्या मदतीची गरज असते. प्रत्येक दिवस त्याची सध्याची स्थिती दाखवतो.

journal.window.health.backlog.bucket.heading = मदतीची गरज असलेले दिवस

journal.window.health.backlog.catching.up.day = { $day }: राहिलेले काम अजून सुरू आहे →

journal.window.health.backlog.confirm.redo.scratch = हा संपूर्ण दिवस सुरुवातीपासून पुन्हा तयार करायचा का? यामुळे आधी पूर्ण झालेले भागही पुन्हा तयार होतात, त्यामुळे जास्त वेळ लागेल.

journal.window.health.backlog.day.badge = अडकले आहे

journal.window.health.backlog.media.error = प्रतीक्षेत असलेला मीडिया आत्ता तपासता आला नाही.

journal.window.health.backlog.media.segments = { $quantity ->
    [one] मीडिया प्रोसेसिंगच्या प्रतीक्षेत असलेला { $count } भाग
   *[other] मीडिया प्रोसेसिंगच्या प्रतीक्षेत असलेले { $count } भाग
}

journal.window.health.backlog.queued.feedback = विनंती सेव्ह केली; आजच्या कामाला प्राधान्य

journal.window.health.backlog.scope = अलीकडचे दिवस

journal.window.health.backlog.search.edges.failed = अनेक प्रयत्न करूनही शोधासाठी संबंध अपडेट करता आले नाहीत.

journal.window.health.backlog.search.prune.guarded = { $quantity ->
    [one] निर्देशिकेत असलेला { $indexed } पैकी { $gone } दिवस सध्या तुमच्या जर्नलमध्ये नाही, आणि शोध अजूनही त्याच्या नोंदी ठेवून आहे.
   *[other] निर्देशिकेत असलेल्या { $indexed } पैकी { $gone } दिवस सध्या तुमच्या जर्नलमध्ये नाहीत, आणि शोध अजूनही त्यांच्या नोंदी ठेवून आहे.
}

journal.window.health.backlog.search.prune.guarded.generic = सध्या तुमच्या जर्नलमध्ये नसलेल्या दिवसांच्या नोंदी शोध अजूनही ठेवून आहे.

journal.window.health.backlog.search.review.integrity = जर्नलच्या अखंडता तपासणीत पहा

journal.window.health.backlog.verdict.scoped = { $scope }: { $verdict }

journal.window.health.backlog.verdict.with.waiting.link = { $verdict } { $waiting_link_start }काय प्रतीक्षेत आहे ते पहा →{ $waiting_link_end }

journal.window.health.brain.brain.record.unavailable = मेंदूची नोंद उपलब्ध नाही

journal.window.health.brain.check.again = पुन्हा तपासा

journal.window.health.brain.thinking.status.unavailable = विचारप्रक्रियेची स्थिती उपलब्ध नाही

journal.window.health.brain.unknown = अज्ञात

journal.window.health.button.label.allow.older.work = जुन्या कामाला अनुमती द्या

journal.window.health.button.label.back.to.dashboard = ← डॅशबोर्डवर परत जा

journal.window.health.button.label.check.again = पुन्हा तपासा

journal.window.health.button.label.clear = साफ करा

journal.window.health.button.label.export = एक्सपोर्ट

journal.window.health.button.label.follow = नवीन ओळींसोबत रहा

journal.window.health.button.label.next = पुढे

journal.window.health.button.label.previous = मागे

journal.window.health.button.label.try.again = पुन्हा प्रयत्न करा

journal.window.health.capture.audio.quiet = शांत

journal.window.health.capture.audio.sounds = { $quantity ->
    [one] 1 आवाज आढळला
   *[other] { $count } आवाज आढळले
}

journal.window.health.capture.audio.sounds.saving = { $quantity ->
    [one] 1 आवाज आढळला · सेव्ह करत आहे
   *[other] { $count } आवाज आढळले · सेव्ह करत आहे
}

journal.window.health.capture.screen.displays = { $quantity ->
    [one] { $count } डिस्प्ले घेत आहे, ~{ $minute_quantity ->
        [one] { $minutes } मि
       *[other] { $minutes } मि
    }
   *[other] { $count } डिस्प्ले घेत आहे, ~{ $minute_quantity ->
        [one] { $minutes } मि
       *[other] { $minutes } मि
    }
}

journal.window.health.capture.terminal.snapshots = { $quantity ->
    [one] { $count } स्नॅपशॉट जोडत आहे, ~{ $minute_quantity ->
        [one] { $minutes } मि
       *[other] { $minutes } मि
    }
   *[other] { $count } स्नॅपशॉट जोडत आहे, ~{ $minute_quantity ->
        [one] { $minutes } मि
       *[other] { $minutes } मि
    }
}

journal.window.health.device.activity.last.added = शेवटचे जोडले: { $age }

journal.window.health.device.activity.last.reported = शेवटचा संपर्क: { $age }

journal.window.health.device.activity.paired = पेअर केले: { $age }

journal.window.health.device.capture.idle = { $seconds_quantity ->
    [one] वापरात नाही: { $seconds } सेकंद
   *[other] वापरात नाही: { $seconds } सेकंद
}

journal.window.health.device.capture.offline.adding = { $device } तुमच्या जर्नलमध्ये जोडत आहे.

journal.window.health.device.capture.offline.last.added = { $device } ने शेवटचे { $age } तुमच्या जर्नलमध्ये जोडले.

journal.window.health.device.delivery.last.known = शेवटची ज्ञात स्थिती: { $status }

journal.window.health.device.delivery.unavailable = पोहोचण्याची स्थिती तपासता आली नाही.

journal.window.health.device.delivery.unavailable.checked = पोहोचण्याची स्थिती तपासता आली नाही. शेवटची यशस्वी तपासणी: { $checked_at }.

journal.window.health.device.delivery.unavailable.checked.rows = पोहोचण्याची स्थिती तपासता आली नाही. शेवटची यशस्वी तपासणी: { $checked_at }. खालील ओळी ती शेवटची तपासणी दाखवतात.

journal.window.health.device.delivery.unavailable.rows = पोहोचण्याची स्थिती तपासता आली नाही. खालील ओळी ती शेवटची तपासणी दाखवतात.

journal.window.health.device.processing.queued = { $queue_quantity ->
    [one] रांगेत: { $queued }
   *[other] रांगेत: { $queued }
}

journal.window.health.device.processing.running.and.queued = { $running_quantity ->
    [one] सुरू आहे ({ $running }, +{ $queue_quantity ->
        [one] { $queued } रांगेत
       *[other] { $queued } रांगेत
    })
   *[other] सुरू आहे ({ $running }, +{ $queue_quantity ->
        [one] { $queued } रांगेत
       *[other] { $queued } रांगेत
    })
}

journal.window.health.device.processing.running.count = { $running_quantity ->
    [one] सुरू आहे ({ $running })
   *[other] सुरू आहे ({ $running })
}

journal.window.health.device.processing.running.with.queue = { $queue_quantity ->
    [one] सुरू आहे (+{ $queued } रांगेत)
   *[other] सुरू आहे (+{ $queued } रांगेत)
}

journal.window.health.device.source.technical.details = तांत्रिक तपशील: { $source }

journal.window.health.device.upload.count = { $quantity ->
    [one] 1 अपलोड नाकारला
   *[other] { $count } अपलोड नाकारले
}

journal.window.health.device.upload.count.since = { $quantity ->
    [one] { $day } पासून 1 अपलोड नाकारला
   *[other] { $day } पासून { $count } अपलोड नाकारले
}

journal.window.health.device.upload.count.source = { $quantity ->
    [one] { $source }: 1 अपलोड नाकारला
   *[other] { $source }: { $count } अपलोड नाकारले
}

journal.window.health.device.upload.count.source.since = { $quantity ->
    [one] { $source }: { $day } पासून 1 अपलोड नाकारला
   *[other] { $source }: { $day } पासून { $count } अपलोड नाकारले
}

journal.window.health.device.upload.reason.code = कारणाचा कोड: { $code }

journal.window.health.device.upload.unknown = एक अपलोड नाकारला गेला

journal.window.health.device.upload.unknown.since = { $day } पासून एक अपलोड नाकारला गेला

journal.window.health.device.upload.unknown.source = { $source }: एक अपलोड नाकारला गेला

journal.window.health.device.upload.unknown.source.since = { $source }: { $day } पासून एक अपलोड नाकारला गेला

journal.window.health.devices.recently.quiet = अलीकडे शांत

journal.window.health.disclosure.label.inspection.details = तपासणीचा तपशील

journal.window.health.disclosure.label.review.items.on.hold = बाजूला ठेवलेल्या गोष्टी तपासा

journal.window.health.errors.advice.import = इंपोर्ट अयशस्वी झाला. सोर्स फाइल तपासून पुन्हा प्रयत्न करा, किंवा { $log_link_start }फाइल इंपोर्टर लॉग पहा{ $log_link_end }.

journal.window.health.errors.advice.import.stage = { $stage } टप्प्यावर इंपोर्ट अयशस्वी झाला. सोर्स फाइल तपासून पुन्हा प्रयत्न करा, किंवा { $log_link_start }फाइल इंपोर्टर लॉग पहा{ $log_link_end }.

journal.window.health.errors.advice.service = सेवेमध्ये त्रुटी आढळली. तपशिलासाठी { $log_link_start }सिस्टम मॅनेजर लॉग पहा{ $log_link_end }.

journal.window.health.errors.advice.thinking = विचारप्रक्रियेच्या त्रुटी साधारणपणे पुढील फेरीत सुटतात. तपशिलासाठी { $log_link_start }मॉडेल रनटाइम लॉग पहा{ $log_link_end }.

journal.window.health.errors.filter.day = { $day }: त्रुटी दाखवत आहे

journal.window.health.errors.filter.day.talent = { $talent } साठी { $day }: त्रुटी दाखवत आहे

journal.window.health.errors.filter.today = आजच्या त्रुटी दाखवत आहे

journal.window.health.errors.filter.today.talent = { $talent } साठी आजच्या त्रुटी दाखवत आहे

journal.window.health.glance.catching.up = { $quantity ->
    [one] पार्श्वभूमीत { $count } टास्कचे राहिलेले काम पूर्ण होत आहे. शेवटचे अपडेट: { $age }.
   *[other] पार्श्वभूमीत { $count } टास्कचे राहिलेले काम पूर्ण होत आहे. शेवटचे अपडेट: { $age }.
}

journal.window.health.glance.checkin.stale = { $run } वरील जर्नलच्या फेरीचा तुमच्या जर्नलशी संपर्क थांबला.

journal.window.health.glance.checkins.stale = { $quantity ->
    [one] { $runs } वरील जर्नलच्या एका फेरीचा तुमच्या जर्नलशी संपर्क थांबला.
   *[other] जर्नलच्या { $count } फेऱ्यांचा तुमच्या जर्नलशी संपर्क थांबला: { $runs }.
}

journal.window.health.glance.device.failing = तुमचे जर्नल { $device } कडून आलेले अपलोड स्वीकारू शकले नाही.

journal.window.health.glance.device.security = { $device } वरील solstone ॲपला सुरक्षा अपडेटची गरज आहे.

journal.window.health.glance.device.silent = { $device } ने { $age } पासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.

journal.window.health.glance.device.silent.no.age = { $device } ने अलीकडे तुमच्या जर्नलमध्ये काही जोडलेले नाही.

journal.window.health.glance.devices.count.many = { $quantity ->
    [one] 1 डिव्हाइस तुमच्या जर्नलमध्ये जोडत आहे.
   *[other] { $count } डिव्हाइस तुमच्या जर्नलमध्ये जोडत आहेत.
}

journal.window.health.glance.devices.empty.no.devices.are.paired.yet = अजून कोणतेही डिव्हाइस पेअर केलेले नाही.

journal.window.health.glance.devices.failing = { $quantity ->
    [one] तुमचे जर्नल { $count } डिव्हाइसकडून आलेले अपलोड स्वीकारू शकले नाही: { $devices }.
   *[other] तुमचे जर्नल { $count } डिव्हाइसकडून आलेले अपलोड स्वीकारू शकले नाही: { $devices }.
}

journal.window.health.glance.devices.inspect = डिव्हाइस तपासा

journal.window.health.glance.devices.manage.manage.in.network = नेटवर्कमध्ये व्यवस्थापित करा →

journal.window.health.glance.devices.not.adding.recently = लक्ष देण्याची गरज आहे

journal.window.health.glance.devices.pair.pair.a.device = डिव्हाइस पेअर करा →

journal.window.health.glance.devices.security = { $quantity ->
    [one] 1 डिव्हाइसवरील solstone ॲपला सुरक्षा अपडेटची गरज आहे: { $devices }.
   *[other] { $count } डिव्हाइसवरील solstone ॲपला सुरक्षा अपडेटची गरज आहे: { $devices }.
}

journal.window.health.glance.devices.see.see.your.devices.in.network = नेटवर्कमध्ये तुमची डिव्हाइस पहा →

journal.window.health.glance.devices.silent = { $quantity ->
    [one] { $count } डिव्हाइसने अलीकडे तुमच्या जर्नलमध्ये काही जोडलेले नाही: { $devices }.
   *[other] { $count } डिव्हाइसनी अलीकडे तुमच्या जर्नलमध्ये काही जोडलेले नाही: { $devices }.
}

journal.window.health.glance.glance.checking.checking.where.your.journal.stands = तुमच्या जर्नलची स्थिती तपासत आहे…

journal.window.health.glance.glance.client.one.of.your.devices.hasn.t = तुमच्यापैकी एका डिव्हाइसचा अलीकडे तुमच्या जर्नलशी संपर्क झालेला नाही.

journal.window.health.glance.glance.devices.delivery.from.some.of.your.devices = तुमच्या काही डिव्हाइसवरून माहिती पोहोचल्याची स्थिती सध्या अज्ञात आहे.

journal.window.health.glance.glance.devices.your.devices.delivery.status.is.unavailable = तुमच्या डिव्हाइसवरून माहिती पोहोचण्याची स्थिती सध्या उपलब्ध नाही.

journal.window.health.glance.glance.services.the.journal.s.services.couldn.t = जर्नलच्या सेवांशी संपर्क होऊ शकला नाही. तुमचे जर्नल सुरू असल्याची खात्री करा.

journal.window.health.glance.glance.work.queued.work.status.is.unavailable.right = रांगेतील कामाची स्थिती सध्या उपलब्ध नाही.

journal.window.health.glance.glance.work.some.queued.work.is.on.hold = रांगेतील काही काम सुरक्षा तपासणीसाठी रोखून ठेवले आहे.

journal.window.health.glance.integrity.action = अखंडता तपासणी पहा

journal.window.health.glance.integrity.attention = { $quantity ->
    [one] जर्नलच्या अखंडता तपासणीतील 1 समस्येकडे लक्ष देण्याची गरज आहे.
   *[other] जर्नलच्या अखंडता तपासणीतील { $count } समस्यांकडे लक्ष देण्याची गरज आहे.
}

journal.window.health.glance.integrity.incomplete = जर्नलची शेवटची अखंडता तपासणी पूर्ण झाली नाही.

journal.window.health.glance.integrity.unavailable = जर्नलची शेवटची अखंडता तपासणी वाचता आली नाही.

journal.window.health.glance.observe.local.your.journal.s.computer.isn.t = तुमच्या जर्नलचा कॉम्प्युटर अजून माहिती पाठवत नाही आहे.

journal.window.health.glance.observe.unknown.can.t.identify.your.journal.s = तुमच्या जर्नलचा कॉम्प्युटर अजून ओळखता येत नाही.

journal.window.health.glance.service.attention = 1 सेवेकडे लक्ष देण्याची गरज आहे: { $services }.

journal.window.health.glance.services.attention = { $quantity ->
    [one] { $count } सेवेकडे लक्ष देण्याची गरज आहे: { $services }.
   *[other] { $count } सेवांकडे लक्ष देण्याची गरज आहे: { $services }.
}

journal.window.health.glance.work.retry = { $quantity ->
    [one] बाजूला ठेवलेली { $count } गोष्ट पुन्हा करून पाहता येईल.
   *[other] बाजूला ठेवलेल्या { $count } गोष्टी पुन्हा करून पाहता येतील.
}

journal.window.health.heading.checking.device.activity = डिव्हाइसची ॲक्टिव्हिटी तपासत आहे…

journal.window.health.heading.device.activity.is.unavailable.right.now = डिव्हाइसची ॲक्टिव्हिटी सध्या उपलब्ध नाही.

journal.window.health.heading.health.state.couldn.t.be.loaded = सिस्टमची स्थिती लोड करता आली नाही

journal.window.health.heading.no.device.is.reporting.live.activity = कोणतेही डिव्हाइस सध्या लाइव्ह ॲक्टिव्हिटी पाठवत नाही आहे.

journal.window.health.heading.no.devices.are.linked.to.your = तुमच्या जर्नलशी अजून कोणतेही डिव्हाइस लिंक केलेले नाही.

journal.window.health.heading.status.state.couldn.t.be.loaded = स्थिती लोड करता आली नाही

journal.window.health.history.caught.up.since = { $day } पर्यंतचा इतिहास अद्ययावत झाला

journal.window.health.history.cost.consent = मागील { $recordings } भाग, { $day_outputs } दिवसांचे सारांश आणि { $activities } ॲक्टिव्हिटी पूर्ण करण्यासाठी तुमचे निवडलेले मॉडेल वापरले जाते आणि त्यामुळे तुमच्या प्रदात्याकडून शुल्क लागू शकते. आजच्या कामाला प्राधान्य दिले जाते.

journal.window.health.history.left.excluded = या संख्येत इंपोर्ट, बाजूला ठेवलेल्या गोष्टी आणि मागील आठवडा वगळला आहे.

journal.window.health.history.left.outputs = { $quantity ->
    [one] दिवसाचा { $count } सारांश बाकी
   *[other] दिवसांचे { $count } सारांश बाकी
}

journal.window.health.history.left.segments = { $quantity ->
    [one] { $count } भाग बाकी
   *[other] { $count } भाग बाकी
}

journal.window.health.history.rate.hourly = तासाला सुमारे { $rate }

journal.window.health.history.summary.current = { $through_day } पर्यंतचे दिवस: { $metrics }.

journal.window.health.history.summary.stale = शेवटच्या तपासणीनुसार, { $through_day } पर्यंतचे दिवस: { $metrics }.

journal.window.health.importer.open.import = इंपोर्ट उघडा

journal.window.health.integrity.action.check.from.start = सुरुवातीपासून तपासा

journal.window.health.integrity.action.check.now = आता तपासा

journal.window.health.integrity.action.checking = तपासत आहे…

journal.window.health.integrity.action.failed = ती क्रिया आत्ता पूर्ण करता आली नाही. पुन्हा प्रयत्न करा.

journal.window.health.integrity.action.finish.check = तपासणी पूर्ण करा

journal.window.health.integrity.action.run.check.now = आता तपासणी चालवा

journal.window.health.integrity.action.verify.originals = मूळ फाइल पडताळा

journal.window.health.integrity.action.verifying.originals = मूळ फाइल पडताळत आहे…

journal.window.health.integrity.action.working = काम सुरू आहे…

journal.window.health.integrity.badge.incomplete = अपूर्ण

journal.window.health.integrity.badge.maintenance = देखभाल

journal.window.health.integrity.badge.needs.attention = लक्ष देण्याची गरज आहे

journal.window.health.integrity.badge.not.checked = अजून तपासलेले नाही

journal.window.health.integrity.badge.ok = ठीक आहे

journal.window.health.integrity.badge.unavailable = उपलब्ध नाही

journal.window.health.integrity.check.failed = अखंडता तपासणी आत्ता चालवता आली नाही. पुन्हा प्रयत्न करा.

journal.window.health.integrity.coverage.body = सेटिंग्ज, बंद केलेले घटक आणि पैलू नोंदी, पैलूंच्या व्याख्या, सेव्ह केलेल्या ट्रान्सक्रिप्ट आणि लॉग फाइल ओळीने, शोध निर्देशिकेची स्थिती, बाजूला ठेवलेल्या आलेल्या फाइल, डिस्कवरील जागा आणि अपेक्षित मूळ फाइल उपलब्ध आणि भरलेल्या आहेत का ते तपासते. डिस्कवरील सेव्ह केलेले चेकसम तपासण्यासाठी "मूळ फाइल पडताळा" चालवा.

journal.window.health.integrity.coverage.trigger = या तपासणीत काय समाविष्ट आहे

journal.window.health.integrity.details.trigger = तपशील

journal.window.health.integrity.facets.activities = { $quantity ->
    [one] { $count } ॲक्टिव्हिटी
   *[other] { $count } ॲक्टिव्हिटी
}

journal.window.health.integrity.facets.body = पैलू जोडल्याने तो तुमच्या व्ह्यूमध्ये परत येतो. तो ट्रॅशमध्ये हलवल्याने त्यात सेव्ह केलेले सर्वकाहीही जाते आणि मिटवण्याच्या तारखेपर्यंत तुम्ही तो तिथून परत मिळवू शकता.

journal.window.health.integrity.facets.files = { $quantity ->
    [one] { $count } फाइल
   *[other] { $count } फाइल
}

journal.window.health.integrity.facets.fold = { $quantity ->
    [one] शिल्लक राहिलेले { $count } पैलू फोल्डर
   *[other] शिल्लक राहिलेली { $count } पैलू फोल्डर
}

journal.window.health.integrity.facets.leftover.body = { $quantity ->
    [one] एखादी ॲक्टिव्हिटी तुमच्या एका पैलूमध्ये ठेवता आली नाही तेव्हा तुमच्या जर्नलने हे तयार केले. तुम्ही ते तसेच राहू देऊ शकता. ते ट्रॅशमध्ये हलवल्याने त्यातील सर्वकाहीही जाते आणि मिटवण्याच्या तारखेपर्यंत तुम्ही ते तिथून परत मिळवू शकता.
   *[other] काही ॲक्टिव्हिटी तुमच्या पैलूंमध्ये ठेवता आल्या नाहीत तेव्हा तुमच्या जर्नलने ही तयार केली. तुम्ही ती तशीच राहू देऊ शकता. एखादे ट्रॅशमध्ये हलवल्याने त्यातील सर्वकाहीही जाते आणि मिटवण्याच्या तारखेपर्यंत तुम्ही ते तिथून परत मिळवू शकता.
}

journal.window.health.integrity.facets.leftover.confirm.body = यामुळे "{ $facet }" फोल्डर आणि त्यातील सर्वकाही ट्रॅशमध्ये जाईल. तुमची रोजची ट्रान्सक्रिप्ट आणि मूळ फाइल सुरक्षित राहतील आणि मिटवण्याच्या तारखेपर्यंत तुम्ही ते फोल्डर परत मिळवू शकता.

journal.window.health.integrity.facets.leftover.move.all = { $quantity ->
    [one] सर्व { $count } ॲक्टिव्हिटी
   *[other] सर्व { $count } ॲक्टिव्हिटी
}

journal.window.health.integrity.facets.leftover.move.changed = "{ $facet }" बदलले किंवा म्यूट केले आहे, त्यामुळे काहीही हलवले गेले नाही. पैलू पुन्हा निवडा.

journal.window.health.integrity.facets.leftover.move.confirm.action = "{ $facet }" मध्ये हलवा

journal.window.health.integrity.facets.leftover.move.confirm.body = हे फोल्डर आणि त्याच्या इतर फाइल आहे तिथेच राहतात. "{ $facet }" वाचण्याची परवानगी असलेल्या कोणत्याही एजंटला तुम्ही तिथे हलवलेले वाचता येईल. एजंटांना तुमच्या ट्रान्सक्रिप्टचा कोणताही नवीन ॲक्सेस मिळत नाही. या ॲक्टिव्हिटी तुम्ही नंतर दुसऱ्या पैलूमध्ये हलवू शकत नाही.

journal.window.health.integrity.facets.leftover.move.confirm.cancel = तसेच राहू द्या

journal.window.health.integrity.facets.leftover.move.confirm.title = { $quantity ->
    [one] { $count } ॲक्टिव्हिटी "{ $facet }" मध्ये हलवायची का?
   *[other] { $count } ॲक्टिव्हिटी "{ $facet }" मध्ये हलवायच्या का?
}

journal.window.health.integrity.facets.leftover.move.conflicts = { $quantity ->
    [one] { $count } ॲक्टिव्हिटी फोल्डरमध्येच राहिली, साधारणपणे कारण "{ $facet }" मध्ये त्याच वेळेची त्याच प्रकारची ॲक्टिव्हिटी आधीच आहे. तुम्ही ती तिथेच राहू देऊ शकता.
   *[other] { $count } ॲक्टिव्हिटी फोल्डरमध्येच राहिल्या, साधारणपणे कारण "{ $facet }" मध्ये त्याच वेळच्या त्याच प्रकारच्या ॲक्टिव्हिटी आधीच आहेत. तुम्ही त्या तिथेच राहू देऊ शकता.
}

journal.window.health.integrity.facets.leftover.move.done = { $quantity ->
    [one] { $count } ॲक्टिव्हिटी "{ $facet }" मध्ये हलवली. हे फोल्डर आणि त्याच्या इतर फाइल अजून इथेच आहेत.
   *[other] { $count } ॲक्टिव्हिटी "{ $facet }" मध्ये हलवल्या. हे फोल्डर आणि त्याच्या इतर फाइल अजून इथेच आहेत.
}

journal.window.health.integrity.facets.leftover.move.facet.choose = पैलू निवडा

journal.window.health.integrity.facets.leftover.move.facet.label = येथे हलवा

journal.window.health.integrity.facets.leftover.move.facet.missing = आधी पैलू निवडा.

journal.window.health.integrity.facets.leftover.move.facet.none = तुमचा कोणताही पैलू ॲक्टिव्हिटी स्वीकारू शकत नाही. सेटिंग्जमध्ये एखादा पैलू जोडा किंवा अनम्यूट करा.

journal.window.health.integrity.facets.leftover.move.gone = शेवटच्या तपासणीनंतर हे फोल्डर बदलले आहे. त्यात आत्ता काय आहे ते पाहण्यासाठी पुन्हा तपासा.

journal.window.health.integrity.facets.leftover.move.hidden = { $day } · लपवलेले

journal.window.health.integrity.facets.leftover.move.like = ॲक्टिव्हिटी "{ $facet }" मध्ये हलवा

journal.window.health.integrity.facets.leftover.move.load.failed = या फोल्डरमधील ॲक्टिव्हिटींची सूची दाखवता आली नाही. पुन्हा प्रयत्न करा, आणि असेच होत राहिल्यास मदत घ्या.

journal.window.health.integrity.facets.leftover.move.none.chosen = आधी किमान एक ॲक्टिव्हिटी निवडा.

journal.window.health.integrity.facets.leftover.move.none.left = या फोल्डरमध्ये कोणतीही ॲक्टिव्हिटी शिल्लक नाही.

journal.window.health.integrity.facets.leftover.move.open = ॲक्टिव्हिटी पैलूमध्ये हलवा

journal.window.health.integrity.facets.leftover.move.submit = ॲक्टिव्हिटी हलवा

journal.window.health.integrity.facets.leftover.move.unfinished = हलवण्याचे काम पूर्ण करता आले नाही, आणि काही ॲक्टिव्हिटी कदाचित दोन्ही ठिकाणी असतील. उरलेल्या ॲक्टिव्हिटी पुन्हा "{ $facet }" मध्ये हलवा. असेच होत राहिल्यास मदत घ्या.

journal.window.health.integrity.facets.leftover.move.unread = { $quantity ->
    [one] या फोल्डरमधील { $count } दिवसाची नोंद खराब आहे, त्यामुळे त्यातील ॲक्टिव्हिटी हलवता येत नाहीत.
   *[other] या फोल्डरमधील { $count } दिवसांच्या नोंदी खराब आहेत, त्यामुळे त्यातील ॲक्टिव्हिटी हलवता येत नाहीत.
}

journal.window.health.integrity.facets.leftover.name = फोल्डर "{ $folder }"

journal.window.health.integrity.facets.leftover.title = { $quantity ->
    [one] तुमच्या जर्नलने तयार केलेले { $count } फोल्डर
   *[other] तुमच्या जर्नलने तयार केलेली { $count } फोल्डर
}

journal.window.health.integrity.facets.like = तुमच्या "{ $facet }" पैलूसारखे नाव

journal.window.health.integrity.facets.like.muted = तुमच्या म्यूट केलेल्या "{ $facet }" पैलूसारखे नाव

journal.window.health.integrity.facets.newest = सर्वात अलीकडचे: { $day }

journal.window.health.integrity.facets.title = { $quantity ->
    [one] तुमच्या जर्नलमधील { $count } पैलू तुमच्या सेटिंग्जमध्ये नाही
   *[other] तुमच्या जर्नलमधील { $count } पैलू तुमच्या सेटिंग्जमध्ये नाहीत
}

journal.window.health.integrity.finding.checksum.mismatch.body.import = ही जतन केलेली इंपोर्ट फाइल ती आली तेव्हा सेव्ह केलेल्या चेकसमशी आता जुळत नाही. बॅकअपमधून कॉपी रिस्टोअर करा किंवा सोर्स फाइल पुन्हा इंपोर्ट करा.

journal.window.health.integrity.finding.checksum.mismatch.body.segment = ही मूळ फाइल ती आली तेव्हा सेव्ह केलेल्या चेकसमशी आता जुळत नाही. तुमच्याकडे असल्यास बॅकअपमधून कॉपी रिस्टोअर करा, किंवा सेव्ह केलेले ट्रान्सक्रिप्ट आणि मजकूर सुरक्षित ठेवून बदललेली फाइल ट्रॅशमध्ये हलवा.

journal.window.health.integrity.finding.checksum.mismatch.title = डिस्कवरील मूळ फाइल बदलली आहे

journal.window.health.integrity.finding.damaged.core.body.config = तुमच्या जर्नलची मुख्य सेटिंग्ज फाइल नीट वाचता आली नाही. तुमच्याकडे बॅकअप असल्यास त्यातून रिस्टोअर करा.

journal.window.health.integrity.finding.damaged.core.body.entities.retired = एकत्र केलेल्या आणि हटवलेल्या घटकांची नोंद नीट वाचता आली नाही. तुमच्याकडे बॅकअप असल्यास त्यातून रिस्टोअर करा.

journal.window.health.integrity.finding.damaged.core.body.facet = एका पैलूची व्याख्या असलेली फाइल नीट वाचता आली नाही. ती बॅकअपमधून रिस्टोअर करा किंवा सेटिंग्जमध्ये पैलू तपासा.

journal.window.health.integrity.finding.damaged.core.body.facets.retired = एकत्र केलेल्या आणि नाव बदललेल्या पैलूंची नोंद नीट वाचता आली नाही. तुमच्याकडे बॅकअप असल्यास त्यातून रिस्टोअर करा.

journal.window.health.integrity.finding.damaged.core.body.other = जर्नलची एक नोंद नीट वाचता आली नाही. तुमच्याकडे बॅकअप असल्यास त्यातून रिस्टोअर करा.

journal.window.health.integrity.finding.damaged.core.title = जर्नलची नोंद फाइल वाचता आली नाही

journal.window.health.integrity.finding.damaged.transcript.action = { $quantity ->
    [one] खराब झालेली ओळ बाजूला ठेवा
   *[other] खराब झालेल्या ओळी बाजूला ठेवा
}

journal.window.health.integrity.finding.damaged.transcript.body.kept = { $valid_quantity ->
    [one] वाचता येणारी 1 ओळ अजून सुरक्षित आहे.
   *[other] वाचता येणाऱ्या { $valid } ओळी अजून सुरक्षित आहेत.
}

journal.window.health.integrity.finding.damaged.transcript.body.kept.tail = { $valid_quantity ->
    [one] फाइलच्या शेवटी खराब झाली आहे. वाचता येणारी 1 ओळ अजून सुरक्षित आहे.
   *[other] फाइलच्या शेवटी खराब झाली आहे. वाचता येणाऱ्या { $valid } ओळी अजून सुरक्षित आहेत.
}

journal.window.health.integrity.finding.damaged.transcript.body.none = या फाइलमध्ये वाचता येणाऱ्या कोणत्याही ओळी आढळल्या नाहीत.

journal.window.health.integrity.finding.damaged.transcript.confirm.action = बाजूला ठेवा

journal.window.health.integrity.finding.damaged.transcript.confirm.body = { $quantity ->
    [one] तुमचे जर्नल खराब झालेली ओळ त्याच फोल्डरमधील सोबतच्या फाइलमध्ये हलवेल आणि प्रत्येक वैध ओळ ठेवेल. काहीही हटवले जात नाही.
   *[other] तुमचे जर्नल खराब झालेल्या ओळी त्याच फोल्डरमधील सोबतच्या फाइलमध्ये हलवेल आणि प्रत्येक वैध ओळ ठेवेल. काहीही हटवले जात नाही.
}

journal.window.health.integrity.finding.damaged.transcript.confirm.title = { $quantity ->
    [one] खराब झालेली 1 ओळ बाजूला ठेवायची का?
   *[other] खराब झालेल्या { $count } ओळी बाजूला ठेवायच्या का?
}

journal.window.health.integrity.finding.damaged.transcript.detail = { $path } · { $damaged } खराब · { $valid } वैध

journal.window.health.integrity.finding.damaged.transcript.done = { $quantity ->
    [one] खराब झालेली ओळ सोबतच्या फाइलमध्ये हलवली.
   *[other] खराब झालेल्या ओळी सोबतच्या फाइलमध्ये हलवल्या.
}

journal.window.health.integrity.finding.damaged.transcript.title = { $quantity ->
    [one] सेव्ह केलेल्या ट्रान्सक्रिप्ट किंवा लॉग फाइलमध्ये 1 खराब ओळ
   *[other] सेव्ह केलेल्या ट्रान्सक्रिप्ट किंवा लॉग फाइलमध्ये { $count } खराब ओळी
}

journal.window.health.integrity.finding.heal.recurrence.body = वारंवार दुरुस्ती करावी लागत असल्यास तुमचे जर्नल असलेला ड्राइव्ह खराब होत आहे किंवा दुसरा प्रोग्राम त्याच फोल्डरला सिंक करत आहे असे होऊ शकते. ड्राइव्हमध्ये त्रुटी आहेत का ते तपासा आणि तुमचे जर्नल फोल्डर क्लाउड-सिंक फोल्डरमध्ये नाही याची खात्री करा.

journal.window.health.integrity.finding.heal.recurrence.title = या आठवड्यात तुमच्या जर्नलला एकापेक्षा जास्त वेळा स्वतःची दुरुस्ती करावी लागली आहे

journal.window.health.integrity.finding.low.disk.body = { $free } मोकळी जागा ({ $used }% भरलेले). ड्राइव्ह भरल्यास नवीन रेकॉर्डिंग आणि शोध अपडेट अडकू शकतात.

journal.window.health.integrity.finding.low.disk.body.short = ड्राइव्ह भरल्यास नवीन रेकॉर्डिंग आणि शोध अपडेट अडकू शकतात.

journal.window.health.integrity.finding.low.disk.title = तुमचे जर्नल असलेल्या ठिकाणी जागा कमी होत आहे

journal.window.health.integrity.finding.missing.original.action = गहाळ असल्याची नोंद करा

journal.window.health.integrity.finding.missing.original.body = ही मूळ फाइल डिस्कवर नाही आणि ती काढून टाकल्याची कोणतीही नोंद नाही. कोणतेही सेव्ह केलेले ट्रान्सक्रिप्ट किंवा मजकूर सुरक्षित राहील.

journal.window.health.integrity.finding.missing.original.confirm.action = गहाळ असल्याची नोंद करा

journal.window.health.integrity.finding.missing.original.confirm.body = यामुळे या नोंदीचा अलर्ट निघून जाईल आणि मूळ फाइल डिस्कवर गहाळ असल्याची नोंद होईल. कोणतेही सेव्ह केलेले ट्रान्सक्रिप्ट किंवा मजकूर सुरक्षित राहील आणि स्टोरेज अजूनही तिला हटवण्याची नोंद नसलेली गहाळ फाइल म्हणून मोजेल.

journal.window.health.integrity.finding.missing.original.confirm.title = ही मूळ फाइल गहाळ असल्याची नोंद करायची का?

journal.window.health.integrity.finding.missing.original.done = मूळ फाइल गहाळ असल्याची नोंद केली.

journal.window.health.integrity.finding.missing.original.title = हटवण्याची नोंद नसलेली गहाळ मूळ फाइल

journal.window.health.integrity.finding.quarantined.ingest.body = ही आलेली फाइल आपोआप ठेवता आली नाही, म्हणून तुमच्या जर्नलने ती बाजूला ठेवली आहे. तिला तपासण्यासाठी कॉपी डाउनलोड करा किंवा ट्रॅशमध्ये हलवा.

journal.window.health.integrity.finding.quarantined.ingest.confirm.body = यामुळे { $file } ट्रॅशमध्ये जाईल, जिथून तुम्ही ती मिटवण्याच्या तारखेपर्यंत परत मिळवू शकता.

journal.window.health.integrity.finding.quarantined.ingest.confirm.title = बाजूला ठेवलेली फाइल ट्रॅशमध्ये हलवायची का?

journal.window.health.integrity.finding.quarantined.ingest.done = बाजूला ठेवलेली फाइल ट्रॅशमध्ये हलवली.

journal.window.health.integrity.finding.quarantined.ingest.download = कॉपी डाउनलोड करा

journal.window.health.integrity.finding.quarantined.ingest.title = आलेली फाइल बाजूला ठेवली

journal.window.health.integrity.finding.quarantined.ingest.trash = ट्रॅशमध्ये हलवा

journal.window.health.integrity.finding.search.action.clear.removed = काढून टाकलेल्या शोधातील नोंदी साफ करा

journal.window.health.integrity.finding.search.action.rebuild = शोध पुन्हा तयार करा

journal.window.health.integrity.finding.search.action.update = शोध आता अपडेट करा

journal.window.health.integrity.finding.search.body.check.overdue = अलीकडचे बदल आणि काढून टाकलेल्या नोंदी अद्ययावत ठेवण्यासाठी शोध अपडेट चालवा.

journal.window.health.integrity.finding.search.body.edges.failed = पूर्ण मजकुराचा शोध अजूनही चालतो, पण संबंध अपडेट करण्याचे काम वारंवार अयशस्वी झाले.

journal.window.health.integrity.finding.search.body.newer.generation = शोध ही निर्देशिका अपडेट करत राहावा यासाठी तुमचे जर्नल अपडेट करा.

journal.window.health.integrity.finding.search.body.prune.guarded = अनेक दिवस एकदम नाहीसे झाले, त्यामुळे एखादा ड्राइव्ह कनेक्ट नसेल या विचाराने शोधाने त्यांच्या नोंदी ठेवल्या आहेत. ते दिवस तुम्ही मुद्दाम काढून टाकल्याची खात्री झाल्यावर त्या नोंदी साफ करा.

journal.window.health.integrity.finding.search.body.rebuild = पार्श्वभूमीत तुमच्या जर्नलवरून शोध पुन्हा तयार करतो. तो पूर्ण होईपर्यंत शोध अपूर्ण राहील आणि तुमच्या जर्नलमधील काहीही बदलत नाही.

journal.window.health.integrity.finding.search.body.repeated.rebuild = वारंवार पुन्हा तयार करावे लागत असल्यास तुमचे जर्नल असलेला ड्राइव्ह खराब होत आहे किंवा दुसरा प्रोग्राम त्याच फोल्डरला सिंक करत आहे असे होऊ शकते. ड्राइव्हमध्ये त्रुटी आहेत का ते तपासा आणि तुमचे जर्नल फोल्डर क्लाउड-सिंक फोल्डरमध्ये नाही याची खात्री करा.

journal.window.health.integrity.finding.search.queued = पार्श्वभूमीत शोधाचे अपडेट रांगेत ठेवले आहे. तुम्ही हा व्ह्यू बंद करू शकता.

journal.window.health.integrity.finding.search.running = शोधाचे एक अपडेट आधीच सुरू आहे.

journal.window.health.integrity.finding.search.title.check.overdue = दैनिक शोध तपासणी अलीकडे पूर्ण झालेली नाही

journal.window.health.integrity.finding.search.title.edges.failed = शोधासाठी संबंध अपडेट करता आले नाहीत

journal.window.health.integrity.finding.search.title.newer.generation = शोध निर्देशिका जर्नलच्या नवीन आवृत्तीने लिहिलेली आहे

journal.window.health.integrity.finding.search.title.prune.guarded = काढून टाकलेल्या दिवसांच्या नोंदी अजूनही शोधात आहेत

journal.window.health.integrity.finding.search.title.rebuild = शोध अपडेट पूर्ण करता आले नाही

journal.window.health.integrity.finding.search.title.repeated.rebuild = या आठवड्यात शोधाला एकापेक्षा जास्त वेळा पुन्हा तयार व्हावे लागले आहे

journal.window.health.integrity.finding.trash.original.action = मूळ फाइल ट्रॅशमध्ये हलवा

journal.window.health.integrity.finding.trash.original.confirm.action = ट्रॅशमध्ये हलवा

journal.window.health.integrity.finding.trash.original.confirm.body = यामुळे { $file } ट्रॅशमध्ये जाईल, जिथून तुम्ही ती मिटवण्याच्या तारखेपर्यंत परत मिळवू शकता. कोणतेही सेव्ह केलेले ट्रान्सक्रिप्ट किंवा मजकूर सुरक्षित राहील.

journal.window.health.integrity.finding.trash.original.confirm.title = मूळ फाइल ट्रॅशमध्ये हलवायची का?

journal.window.health.integrity.finding.trash.original.done = मूळ फाइल ट्रॅशमध्ये हलवली.

journal.window.health.integrity.finding.trash.original.not.damaged = काहीही हलवले नाही. तुमच्या जर्नलने { $file } पुन्हा तपासली आणि ती खराब असल्याची खात्री करता आली नाही.

journal.window.health.integrity.finding.trash.original.not.damaged.unlisted = काहीही हलवले नाही. तुमच्या जर्नलने { $file } पुन्हा तपासली आणि ती खराब असल्याची खात्री करता आली नाही, म्हणून ती या सूचीतून काढली आहे.

journal.window.health.integrity.finding.undeclared.facet.action.add = सेटिंग्जमध्ये जोडा

journal.window.health.integrity.finding.undeclared.facet.action.trash = ट्रॅशमध्ये हलवा

journal.window.health.integrity.finding.undeclared.facet.added = "{ $facet }" सेटिंग्जमध्ये जोडला.

journal.window.health.integrity.finding.undeclared.facet.confirm.body = यामुळे "{ $facet }" पैलू आणि त्यात सेव्ह केलेले सर्वकाही ट्रॅशमध्ये जाईल. तुमची रोजची ट्रान्सक्रिप्ट आणि मूळ फाइल सुरक्षित राहतील आणि मिटवण्याच्या तारखेपर्यंत तुम्ही तो ट्रॅशमधून परत मिळवू शकता.

journal.window.health.integrity.finding.undeclared.facet.confirm.title = "{ $facet }" ट्रॅशमध्ये हलवायचा का?

journal.window.health.integrity.finding.undeclared.facet.trashed = "{ $facet }" ट्रॅशमध्ये हलवला.

journal.window.health.integrity.finding.zero.byte.body = ही मूळ फाइल डिस्कवर 0 बाइटची आहे, त्यामुळे तिच्यात उघडण्यासारखे काहीही नाही. तुमच्याकडे असल्यास बॅकअपमधून कॉपी रिस्टोअर करा किंवा ती ट्रॅशमध्ये हलवा. कोणतेही सेव्ह केलेले ट्रान्सक्रिप्ट किंवा मजकूर सुरक्षित राहील.

journal.window.health.integrity.finding.zero.byte.body.stays = ही फाइल डिस्कवर 0 बाइटची आहे, त्यामुळे तिच्यात उघडण्यासारखे काहीही नाही. ही या भागासाठी तुमच्या जर्नलने ठेवलेल्या मूळ फाइलपैकी नाही, त्यामुळे ती इथून ट्रॅशमध्ये हलवता येत नाही. तुमच्याकडे असल्यास बॅकअपमधून कॉपी रिस्टोअर करा.

journal.window.health.integrity.finding.zero.byte.title = रिकामी फाइल

journal.window.health.integrity.heading = जर्नलची अखंडता

journal.window.health.integrity.headline.incomplete = अखंडता तपासणी पूर्ण झाली नाही.

journal.window.health.integrity.headline.maintenance = { $quantity ->
    [one] तपासण्यासाठी 1 देखभालीचा आयटम आहे.
   *[other] तपासण्यासाठी { $count } देखभालीचे आयटम आहेत.
}

journal.window.health.integrity.headline.needs.attention = { $quantity ->
    [one] 1 अखंडता समस्येकडे लक्ष देण्याची गरज आहे.
   *[other] { $count } अखंडता समस्यांकडे लक्ष देण्याची गरज आहे.
}

journal.window.health.integrity.headline.needs.attention.incomplete = { $quantity ->
    [one] आत्तापर्यंत 1 अखंडता समस्या आढळली. { $total_quantity ->
        [one] { $total } दिवसापैकी { $checked } तपासल्यावर तपासणी थांबली.
       *[other] { $total } दिवसांपैकी { $checked } तपासल्यावर तपासणी थांबली.
    }
   *[other] आत्तापर्यंत { $count } अखंडता समस्या आढळल्या. { $total_quantity ->
        [one] { $total } दिवसापैकी { $checked } तपासल्यावर तपासणी थांबली.
       *[other] { $total } दिवसांपैकी { $checked } तपासल्यावर तपासणी थांबली.
    }
}

journal.window.health.integrity.headline.needs.attention.unreadable = { $quantity ->
    [one] 1 अखंडता समस्या आढळली आणि { $unreadable_quantity ->
        [one] 1 दिवस वाचता आला नाही.
       *[other] { $unreadable } दिवस वाचता आले नाहीत.
    }
   *[other] { $count } अखंडता समस्या आढळल्या आणि { $unreadable_quantity ->
        [one] 1 दिवस वाचता आला नाही.
       *[other] { $unreadable } दिवस वाचता आले नाहीत.
    }
}

journal.window.health.integrity.headline.not.checked = अजून कोणतीही अखंडता तपासणी झालेली नाही.

journal.window.health.integrity.headline.ok.checksums.full = तुमच्या जर्नलच्या नोंदी सुरक्षित दिसत आहेत आणि पडताळलेल्या मूळ फाइल जुळल्या.

journal.window.health.integrity.headline.ok.checksums.partial = तुमच्या जर्नलच्या नोंदी सुरक्षित दिसत आहेत आणि पडताळलेल्या मूळ फाइल जुळल्या.

journal.window.health.integrity.headline.ok.routine = तुमच्या जर्नलच्या नोंदी सुरक्षित दिसत आहेत.

journal.window.health.integrity.headline.unavailable = शेवटची अखंडता तपासणी वाचता आली नाही.

journal.window.health.integrity.link.open.backup = बॅकअपची स्थिती उघडा

journal.window.health.integrity.link.open.day = { $day } उघडा

journal.window.health.integrity.link.open.facets = पैलू सेटिंग्ज उघडा

journal.window.health.integrity.link.open.import = इंपोर्ट उघडा

journal.window.health.integrity.link.open.storage = स्टोरेज सेटिंग्ज उघडा

journal.window.health.integrity.loading = जर्नलची अखंडता तपासत आहे…

journal.window.health.integrity.maintenance.heading = देखभाल

journal.window.health.integrity.maintenance.show.more = { $quantity ->
    [one] आणखी 1 देखभालीचा आयटम दाखवा
   *[other] आणखी { $count } देखभालीचे आयटम दाखवा
}

journal.window.health.integrity.meta.checked.days = { $quantity ->
    [one] { $total } दिवसापैकी { $checked } तपासला · { $when }.
   *[other] { $total } दिवसांपैकी { $checked } तपासले · { $when }.
}

journal.window.health.integrity.meta.checked.none = अजून तपासण्यासारखे दिवस नाहीत · { $when }.

journal.window.health.integrity.meta.disk.live = लाइव्ह डिस्क तपासणीत कमी जागा आढळली; अजून अखंडता तपासणीचा निकाल उपलब्ध नाही.

journal.window.health.integrity.meta.incomplete.both = { $total_quantity ->
    [one] थांबण्यापूर्वी { $total } दिवसापैकी { $checked } तपासला आणि { $quantity ->
        [one] डिस्क किंवा परवानगीच्या त्रुटीमुळे { $unreadable } दिवस वाचता आला नाही.
       *[other] डिस्क किंवा परवानगीच्या त्रुटीमुळे { $unreadable } दिवस वाचता आले नाहीत.
    }
   *[other] थांबण्यापूर्वी { $total } दिवसांपैकी { $checked } तपासले आणि { $quantity ->
        [one] डिस्क किंवा परवानगीच्या त्रुटीमुळे { $unreadable } दिवस वाचता आला नाही.
       *[other] डिस्क किंवा परवानगीच्या त्रुटीमुळे { $unreadable } दिवस वाचता आले नाहीत.
    }
}

journal.window.health.integrity.meta.incomplete.budget = { $total_quantity ->
    [one] वेळेच्या मर्यादेपूर्वी { $total } दिवसापैकी { $checked } तपासला. { $quantity ->
        [one] { $remaining } दिवस अजून तपासलेला नाही.
       *[other] { $remaining } दिवस अजून तपासलेले नाहीत.
    }
   *[other] वेळेच्या मर्यादेपूर्वी { $total } दिवसांपैकी { $checked } तपासले. { $quantity ->
        [one] { $remaining } दिवस अजून तपासलेला नाही.
       *[other] { $remaining } दिवस अजून तपासलेले नाहीत.
    }
}

journal.window.health.integrity.meta.incomplete.unreadable = { $total_quantity ->
    [one] { $total } दिवसापैकी { $checked } तपासला. { $quantity ->
        [one] डिस्क किंवा परवानगीच्या त्रुटीमुळे { $unreadable } दिवस वाचता आला नाही.
       *[other] डिस्क किंवा परवानगीच्या त्रुटीमुळे { $unreadable } दिवस वाचता आले नाहीत.
    }
   *[other] { $total } दिवसांपैकी { $checked } तपासले. { $quantity ->
        [one] डिस्क किंवा परवानगीच्या त्रुटीमुळे { $unreadable } दिवस वाचता आला नाही.
       *[other] डिस्क किंवा परवानगीच्या त्रुटीमुळे { $unreadable } दिवस वाचता आले नाहीत.
    }
}

journal.window.health.integrity.older.missing.bulk.action = सर्वांची गहाळ म्हणून नोंद करा

journal.window.health.integrity.older.missing.bulk.confirm.body = यामुळे या जुन्या गहाळ मूळ फाइलची नोंद होते आणि त्या या सूचीत पुन्हा दिसत नाहीत. कोणतेही सेव्ह केलेले ट्रान्सक्रिप्ट किंवा मजकूर सुरक्षित राहील आणि स्टोरेज अजूनही त्यांना हटवण्याची नोंद नसलेल्या गहाळ फाइल म्हणून मोजेल.

journal.window.health.integrity.older.missing.bulk.confirm.title = { $quantity ->
    [one] 1 जुन्या मूळ फाइलची गहाळ म्हणून नोंद करायची का?
   *[other] सर्व { $count } जुन्या मूळ फाइलची गहाळ म्हणून नोंद करायची का?
}

journal.window.health.integrity.older.missing.bulk.done = जुन्या गहाळ मूळ फाइलची नोंद केली.

journal.window.health.integrity.older.missing.one.confirm.body = यामुळे या जुन्या गहाळ मूळ फाइलची नोंद होते आणि ती या सूचीत पुन्हा दिसत नाही. कोणतेही सेव्ह केलेले ट्रान्सक्रिप्ट किंवा मजकूर सुरक्षित राहील आणि स्टोरेज अजूनही तिला हटवण्याची नोंद नसलेली गहाळ फाइल म्हणून मोजेल.

journal.window.health.integrity.older.missing.summary = { $quantity ->
    [one] हटवण्याच्या नोंदी ठेवण्यापूर्वीची 1 जुनी नोंद तिची मूळ फाइल गहाळ असल्याचे दाखवते.
   *[other] हटवण्याच्या नोंदी ठेवण्यापूर्वीच्या { $count } जुन्या नोंदी त्यांच्या मूळ फाइल गहाळ असल्याचे दाखवतात.
}

journal.window.health.integrity.older.missing.trigger = जुनी सूची तपासा

journal.window.health.integrity.scope.checksums.full = { $quantity ->
    [one] ठेवलेल्या 1 मूळ फाइलचा सेव्ह केलेला चेकसम पडताळला · { $when }.
   *[other] ठेवलेल्या { $verified } मूळ फाइलचे सेव्ह केलेले चेकसम पडताळले · { $when }.
}

journal.window.health.integrity.scope.checksums.incomplete = { $total_quantity ->
    [one] थांबण्यापूर्वी ठेवलेल्या { $total } मूळ फाइलपैकी { $verified } पडताळली · { $when }. एका फेरीत ठेवलेल्या प्रत्येक मूळ फाइलची तपासणी पूर्ण करता आली नाही.
   *[other] थांबण्यापूर्वी ठेवलेल्या { $total } मूळ फाइलपैकी { $verified } पडताळल्या · { $when }. एका फेरीत ठेवलेल्या प्रत्येक मूळ फाइलची तपासणी पूर्ण करता आली नाही.
}

journal.window.health.integrity.scope.checksums.mismatches = { $total_quantity ->
    [one] ठेवलेल्या { $total } मूळ फाइलपैकी { $verified } तिच्या सेव्ह केलेल्या चेकसमशी जुळली · { $when }.
   *[other] ठेवलेल्या { $total } मूळ फाइलपैकी { $verified } त्यांच्या सेव्ह केलेल्या चेकसमशी जुळल्या · { $when }.
}

journal.window.health.integrity.scope.checksums.none = पडताळण्यासाठी ठेवलेल्या मूळ फाइल नाहीत · { $when }.

journal.window.health.integrity.scope.checksums.partial = { $total_quantity ->
    [one] ठेवलेल्या { $total } मूळ फाइलपैकी { $verified } पडताळली · { $when }. { $quantity ->
        [one] { $older } जुन्या फाइलचा सेव्ह केलेला चेकसम नाही आणि तिची पडताळणी झाली नाही.
       *[other] { $older } जुन्या फाइलचे सेव्ह केलेले चेकसम नाहीत आणि त्यांची पडताळणी झाली नाही.
    }
   *[other] ठेवलेल्या { $total } मूळ फाइलपैकी { $verified } पडताळल्या · { $when }. { $quantity ->
        [one] { $older } जुन्या फाइलचा सेव्ह केलेला चेकसम नाही आणि तिची पडताळणी झाली नाही.
       *[other] { $older } जुन्या फाइलचे सेव्ह केलेले चेकसम नाहीत आणि त्यांची पडताळणी झाली नाही.
    }
}

journal.window.health.integrity.scope.not.checked = तुमचे जर्नल दिवसातून एकदा स्वतःहून त्याच्या नोंदी तपासते, किंवा तुम्ही आत्ता एक तपासणी चालवू शकता.

journal.window.health.integrity.scope.routine = ही तपासणी नोंदींची रचना, संदर्भ आणि अपेक्षित मूळ फाइल उपलब्ध आणि भरलेल्या आहेत का ते वाचते. ती मूळ फाइलमधील मजकूर पुन्हा तपासत नाही.

journal.window.health.integrity.scope.unavailable = सेव्ह केलेली तपासणीची नोंद उघडता आली नाही, त्यामुळे तुमच्या जर्नलच्या नोंदी सुरक्षित आहेत का याची खात्री आत्ता करता येत नाही.

journal.window.health.integrity.scope.unreadable.guidance = तुमचे जर्नल जिथे आहे तिथल्या फोल्डरच्या परवानग्या तपासा, मग तपासणी पुन्हा चालवा.

journal.window.health.integrity.verify.failed = मूळ फाइलची आत्ता पडताळणी करता आली नाही. पुन्हा प्रयत्न करा.

journal.window.health.label.review.folder.privacy = फोल्डरची गोपनीयता तपासा

journal.window.health.label.view.backup.details = बॅकअपचा तपशील पहा

journal.window.health.label.view.devices = डिव्हाइस पहा

journal.window.health.label.view.queued.work = रांगेतील काम पहा

journal.window.health.label.view.set.aside = बाजूला ठेवलेल्या गोष्टी पहा

journal.window.health.link.label.get.help = मदत घ्या →

journal.window.health.link.label.manage.backup = बॅकअप व्यवस्थापित करा →

journal.window.health.link.label.view.devices = डिव्हाइस पहा →

journal.window.health.local.program.requests = { $quantity ->
    [one] { $program } · { $count } विनंती · { $last_seen }
   *[other] { $program } · { $count } विनंत्या · { $last_seen }
}

journal.window.health.logs.a.required.field.is.missing = आवश्यक फील्ड रिकामी आहे.

journal.window.health.logs.errors.count = { $quantity ->
    [one] { $count } त्रुटी
   *[other] { $count } त्रुटी
}

journal.window.health.logs.failed.to.read.log.file = लॉग फाइल वाचता आली नाही

journal.window.health.logs.invalid.path = अवैध पाथ

journal.window.health.logs.labels.logs.level.filter.level = पातळी

journal.window.health.logs.labels.logs.level.option.all.levels = सर्व पातळ्या

journal.window.health.logs.labels.logs.level.option.errors.only = फक्त त्रुटी

journal.window.health.logs.labels.logs.level.option.info.above = info आणि त्यावरील

journal.window.health.logs.labels.logs.level.option.warnings.errors = चेतावण्या आणि त्रुटी

journal.window.health.logs.labels.logs.service.filter.service = सेवा

journal.window.health.logs.labels.logs.stream.filter.stream = स्ट्रीम

journal.window.health.logs.lines.count = { $quantity ->
    [one] 1 ओळ
   *[other] { $count } ओळी
}

journal.window.health.logs.log.file.not.found = लॉग फाइल सापडली नाही

journal.window.health.logs.missing.path.parameter = { $slot1 } पॅरामीटर दिलेले नाही

journal.window.health.logs.service.collapsed = { $line_quantity ->
    [one] ── { $service } ── ({ $lines } ओळ, ★ { $error_quantity ->
        [one] { $errors } त्रुटी
       *[other] { $errors } त्रुटी
    })
   *[other] ── { $service } ── ({ $lines } ओळी, ★ { $error_quantity ->
        [one] { $errors } त्रुटी
       *[other] { $errors } त्रुटी
    })
}

journal.window.health.logs.that.file.couldn.t.be.read = ती फाइल वाचता आली नाही.

journal.window.health.logs.that.file.isn.t.available = ती फाइल उपलब्ध नाही.

journal.window.health.logs.that.path.couldn.t.be.used = तो पाथ वापरता आला नाही.

journal.window.health.observe.local.reporting = तुमच्या जर्नलचा कॉम्प्युटर अजून माहिती पाठवत नाही आहे. { $stream } दाखवत आहे.

journal.window.health.observe.unknown.reporting = तुमच्या जर्नलचा कॉम्प्युटर अजून ओळखता येत नाही. { $stream } दाखवत आहे.

journal.window.health.ocr.packs.explanation.failed = पुन्हा प्रयत्न करण्यासाठी प्रोफाइल सेटिंग्ज उघडा.

journal.window.health.ocr.packs.explanation.low.disk = तुमच्या जर्नलच्या कॉम्प्युटरवर सुमारे { $required } मोकळी जागा लागते (आत्ता { $free } मोकळी आहे). तिथे जागा मोकळी करा, मग प्रोफाइल सेटिंग्जमध्ये पुन्हा प्रयत्न करा.

journal.window.health.ocr.packs.explanation.low.disk.unknown.free = तुमच्या जर्नलच्या कॉम्प्युटरवरील मोकळी जागा तपासता आली नाही; सुमारे { $required } मोकळी जागा लागते. तिथे मोकळी जागा तपासा, मग प्रोफाइल सेटिंग्जमध्ये पुन्हा प्रयत्न करा.

journal.window.health.ocr.packs.explanation.offline = तुमच्या जर्नलचा कॉम्प्युटर updates.solstone.app पर्यंत पोहोचू शकला नाही. आत्तापर्यंत { $saved } सेव्ह केले आहे; तो आपोआप पुन्हा प्रयत्न करेल.

journal.window.health.ocr.packs.explanation.offline.manual = आत्तापर्यंत { $saved } सेव्ह केले आहे. तुमच्या जर्नलचा कॉम्प्युटर पुन्हा ऑनलाइन झाल्यावर पुन्हा प्रयत्न करण्यासाठी प्रोफाइल सेटिंग्ज उघडा.

journal.window.health.ocr.packs.explanation.offline.manual.zero.saved = तुमच्या जर्नलचा कॉम्प्युटर पुन्हा ऑनलाइन झाल्यावर पुन्हा प्रयत्न करण्यासाठी प्रोफाइल सेटिंग्ज उघडा.

journal.window.health.ocr.packs.explanation.offline.zero.saved = तुमच्या जर्नलचा कॉम्प्युटर updates.solstone.app पर्यंत पोहोचू शकला नाही. तो आपोआप पुन्हा प्रयत्न करेल.

journal.window.health.ocr.packs.explanation.unknown = { $language } ची लोकल स्थिती आत्ता वाचता आली नाही.

journal.window.health.ocr.packs.explanation.waiting.metered = तुमच्या जर्नलचा कॉम्प्युटर मीटर केलेल्या कनेक्शनवर असताना आपोआप होणारे डाउनलोड पॉज होतात. तो मीटर न केलेल्या नेटवर्कशी जोडा आणि प्रोफाइल सेटिंग्जमध्ये डाउनलोड सुरू करा, किंवा तिथेच तरीही डाउनलोड करा निवडा.

journal.window.health.ocr.packs.open.settings = प्रोफाइल सेटिंग्ज उघडा

journal.window.health.ocr.packs.row.title = { $language } स्क्रीन आणि PDF मजकूर फाइल

journal.window.health.ocr.packs.state.downloading = { $language } स्क्रीन आणि PDF मजकूर फाइल डाउनलोड होत आहेत

journal.window.health.ocr.packs.state.downloading.received.only = { $language } स्क्रीन आणि PDF मजकूर फाइल डाउनलोड होत आहेत ({ $received } डाउनलोड झाले)

journal.window.health.ocr.packs.state.failed = { $language } स्क्रीन आणि PDF मजकूर डाउनलोड पूर्ण करता आले नाही

journal.window.health.ocr.packs.state.low.disk = { $language } स्क्रीन आणि PDF मजकूर फाइलसाठी पुरेशी मोकळी जागा नाही

journal.window.health.ocr.packs.state.offline = { $language } मजकूर डाउनलोड पुन्हा प्रयत्न करण्याच्या प्रतीक्षेत

journal.window.health.ocr.packs.state.offline.manual = { $language } मजकूर फाइलसाठी updates.solstone.app पर्यंत पोहोचता आले नाही

journal.window.health.ocr.packs.state.unknown = { $language } स्क्रीन आणि PDF मजकूर फाइल तपासता आल्या नाहीत

journal.window.health.ocr.packs.state.verifying = { $language } स्क्रीन आणि PDF मजकूर फाइल तपासत आहे

journal.window.health.ocr.packs.state.waiting.metered = मीटर केलेल्या नेटवर्कवर { $language } मजकूर डाउनलोड पॉज केले आहे

journal.window.health.option.label.all.services = सर्व सेवा

journal.window.health.option.label.all.streams = सर्व स्ट्रीम

journal.window.health.option.label.log = लॉग

journal.window.health.option.label.stderr = stderr

journal.window.health.option.label.stdout = stdout

journal.window.health.report.failed = सिस्टमच्या स्थितीचा अहवाल अयशस्वी

journal.window.health.report.invalid = विनंतीचे मूल्य अवैध आहे

journal.window.health.report.missing = आवश्यक फील्ड रिकामी आहे

journal.window.health.report.unavailable = सिस्टमच्या स्थितीचा अहवाल उपलब्ध नाही

journal.window.health.schedule.names.brain.processing.check = प्रोसेसिंग तपासणी

journal.window.health.schedule.names.cadence.processing.schedule = प्रोसेसिंग वेळापत्रक

journal.window.health.schedule.names.facet.candidates.facet.suggestions = पैलू सूचना

journal.window.health.schedule.names.heartbeat.journal.review = जर्नलचा आढावा

journal.window.health.schedule.names.maintenance.backup.offload.original.media.cleanup = मूळ मीडियाची साफसफाई

journal.window.health.schedule.names.maintenance.backup.prune.backup.cleanup = बॅकअप साफसफाई

journal.window.health.schedule.names.maintenance.backup.run.backup = बॅकअप

journal.window.health.schedule.names.maintenance.backup.verify.backup.check = बॅकअपची अधूनमधून तपासणी

journal.window.health.schedule.names.maintenance.health.mark.raw.original.media.review = मूळ मीडियाचा आढावा

journal.window.health.schedule.names.maintenance.health.prune.logs.log.cleanup = लॉग साफसफाई

journal.window.health.schedule.names.maintenance.retention.owner.voice.audio.deletion.catch.up = ऑडिओ हटवण्याचे राहिलेले काम

journal.window.health.schedule.names.maintenance.speakers.backfill.labels.speaker.naming.catch.up = वक्त्यांना नावे देण्याचे राहिलेले काम

journal.window.health.schedule.names.maintenance.speakers.backfill.pool.voice.list.catch.up = आवाजांच्या सूचीचे राहिलेले काम

journal.window.health.schedule.names.maintenance.speakers.candidate.pair.speaker.suggestions = वक्त्यांच्या सूचना

journal.window.health.schedule.names.maintenance.speakers.consolidate.pool.speaker.cleanup = वक्ता साफसफाई

journal.window.health.schedule.names.maintenance.speakers.discover.voices.voice.discovery = आवाजांचा शोध

journal.window.health.schedule.names.maintenance.speakers.name.variants.speaker.name.suggestions = वक्त्यांच्या नावांच्या सूचना

journal.window.health.schedule.names.maintenance.trash.erase.trash.erase = मुदत संपलेल्या ट्रॅशमधील गोष्टी मिटवणे

journal.window.health.schedule.next.duration = { $duration } नंतर

journal.window.health.schedule.next.named = पुढील: { $name } ({ $when })

journal.window.health.schedule.next.unnamed = पुढील वेळापत्रकातील फेरी: { $when }

journal.window.health.schedule.summary.due = { $due_quantity ->
    [one] { $scheduled_quantity ->
        [one] { $count } नियोजित
       *[other] { $count } नियोजित
    } · 1 आत्ता बाकी आहे
   *[other] { $scheduled_quantity ->
        [one] { $count } नियोजित
       *[other] { $count } नियोजित
    } · { $due } आत्ता बाकी आहेत
}

journal.window.health.schedule.summary.idle = { $quantity ->
    [one] { $count } नियोजित
   *[other] { $count } नियोजित
}

journal.window.health.schedule.summary.next = { $quantity ->
    [one] { $count } नियोजित · पुढील { $when }
   *[other] { $count } नियोजित · पुढील { $when }
}

journal.window.health.search.checked.elapsed = { $quantity ->
    [one] शेवटचे तपासले: { $count } तासापूर्वी
   *[other] शेवटचे तपासले: { $count } तासांपूर्वी
}

journal.window.health.search.checked.recent = शेवटचे तपासले: तासाभरापेक्षा कमी वेळापूर्वी

journal.window.health.search.checked.removed = { $quantity ->
    [one] शोधातून { $count } काढून टाकले
   *[other] शोधातून { $count } काढून टाकले
}

journal.window.health.search.checked.updated = { $quantity ->
    [one] शोधात { $count } अपडेट केले
   *[other] शोधात { $count } अपडेट केले
}

journal.window.health.search.queued = { $quantity ->
    [one] { $count } अपडेट रांगेत
   *[other] { $count } अपडेट रांगेत
}

journal.window.health.search.removals = { $quantity ->
    [one] { $count } काढून टाकणे अजून प्रतीक्षेत
   *[other] { $count } काढून टाकणे अजून प्रतीक्षेत
}

journal.window.health.search.summary.details = { $status } { $details }.

journal.window.health.section.heading.backup = बॅकअप

journal.window.health.section.heading.checking.device.activity = डिव्हाइसची ॲक्टिव्हिटी तपासत आहे…

journal.window.health.section.heading.journal.status.details = जर्नलच्या स्थितीचा तपशील

journal.window.health.section.heading.processing = प्रोसेसिंग

journal.window.health.section.heading.programs.using.the.older.local.connection = जुन्या लोकल कनेक्शनचा वापर करणारे प्रोग्राम

journal.window.health.section.heading.right.now = आत्ताच

journal.window.health.section.heading.set.aside.work = बाजूला ठेवलेले काम

journal.window.health.section.heading.work.in.your.journal = तुमच्या जर्नलमधील काम

journal.window.health.service.names.convey.web.interface = वेब इंटरफेस

journal.window.health.service.names.cortex.model.runtime = मॉडेल रनटाइम

journal.window.health.service.names.importer.file.importer = फाइल इंपोर्टर

journal.window.health.service.names.mcp = solstone.me रिले

journal.window.health.service.names.mcp.local.door = एजंटची थेट कनेक्शन

journal.window.health.service.names.observe.screen.audio = स्क्रीन आणि ऑडिओ

journal.window.health.service.names.parakeet.transcription = ट्रान्सक्रिप्शन

journal.window.health.service.names.schedule.task.scheduler = टास्क शेड्यूलर

journal.window.health.service.names.sense.media.processor = मीडिया प्रोसेसर

journal.window.health.service.names.spl.private.network = खाजगी नेटवर्क

journal.window.health.service.names.supervisor.system.manager = सिस्टम मॅनेजर

journal.window.health.service.names.think.background.analysis = पार्श्वभूमी आढावा

journal.window.health.speech.packs.explanation.failed = पुन्हा प्रयत्न करण्यासाठी ट्रान्सक्रिप्शन सेटिंग्ज उघडा.

journal.window.health.speech.packs.explanation.hosted.unavailable.can.local = प्रतीक्षेत असलेला ऑडिओ तुमच्या जर्नलमध्येच राहतो आणि बाहेर पाठवला जात नाही. { $language } ची लोकल प्रायोगिक आवृत्ती वापरून पाहण्यासाठी विचारप्रक्रियेमध्ये ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर बदला.

journal.window.health.speech.packs.explanation.hosted.unavailable.no.local = प्रतीक्षेत असलेला ऑडिओ तुमच्या जर्नलमध्येच राहतो आणि बाहेर पाठवला जात नाही.

journal.window.health.speech.packs.explanation.low.disk = तुमच्या जर्नलच्या कॉम्प्युटरवर सुमारे { $required } मोकळी जागा लागते (आत्ता { $free } मोकळी आहे). तिथे जागा मोकळी करा, मग ट्रान्सक्रिप्शन सेटिंग्जमध्ये पुन्हा प्रयत्न करा.

journal.window.health.speech.packs.explanation.manual = या जर्नलसाठी स्पीच पॅक आपोआप डाउनलोड होणे बंद आहे. ट्रान्सक्रिप्शन सेटिंग्जमध्ये { $language } इंस्टॉल करा.

journal.window.health.speech.packs.explanation.metered = मीटर केलेल्या कनेक्शनवर आपोआप होणारे डाउनलोड पॉज होतात. { $language } साठी सेट केलेल्या प्रतीक्षेतील किंवा नवीन रेकॉर्डिंगसाठी मीटर न केलेल्या नेटवर्कवर तुमचा कॉम्प्युटर { $language } स्पीच फाइल डाउनलोड करेल, किंवा तुम्ही ट्रान्सक्रिप्शन सेटिंग्जमध्ये डाउनलोड सुरू करू शकता.

journal.window.health.speech.packs.explanation.not.offered.yet = { $language } ट्रान्सक्रिप्शन तुमच्या जर्नलसाठी तयार झाल्यावर तुमचे जर्नल ऑडिओ रेकॉर्डिंग ठेवते आणि ती आपोआप ट्रान्सक्राइब करते.

journal.window.health.speech.packs.explanation.offline = तुमच्या जर्नलचा कॉम्प्युटर updates.solstone.app पर्यंत पोहोचू शकला नाही. आत्तापर्यंत { $saved } सेव्ह केले आहे; तो आपोआप पुन्हा प्रयत्न करेल.

journal.window.health.speech.packs.explanation.offline.zero.saved = तुमच्या जर्नलचा कॉम्प्युटर updates.solstone.app पर्यंत पोहोचू शकला नाही. तो आपोआप पुन्हा प्रयत्न करेल.

journal.window.health.speech.packs.explanation.suppressed = या जर्नलसाठी { $language } काढून टाकले आहे किंवा रद्द केले आहे. ते ट्रान्सक्रिप्शन सेटिंग्जमध्ये इंस्टॉल करा, किंवा आठवणी व्ह्यूमध्ये प्रतीक्षेत असलेल्या रेकॉर्डिंगची भाषा बदला.

journal.window.health.speech.packs.explanation.unknown = { $language } ची लोकल स्थिती आत्ता वाचता आली नाही.

journal.window.health.speech.packs.explanation.unknown.generic = लोकल स्पीच फाइलची स्थिती आत्ता वाचता आली नाही.

journal.window.health.speech.packs.explanation.unsupported.language = { $language } ट्रान्सक्रिप्शन या आवृत्तीत उपलब्ध नाही. प्रतीक्षेत असलेली रेकॉर्डिंग तुमच्या जर्नलमध्येच राहतात.

journal.window.health.speech.packs.explanation.update.failed = इंस्टॉल केलेल्या { $language } स्पीच फाइल नेहमीप्रमाणे ट्रान्सक्राइब करत राहतात. अपडेटसाठी पुन्हा प्रयत्न करण्यासाठी ट्रान्सक्रिप्शन सेटिंग्ज उघडा.

journal.window.health.speech.packs.explanation.update.metered = इंस्टॉल केलेल्या { $language } स्पीच फाइल नेहमीप्रमाणे ट्रान्सक्राइब करत राहतात. मीटर केलेल्या कनेक्शनवर अपडेट डाउनलोड करण्यासाठी ट्रान्सक्रिप्शन सेटिंग्ज उघडा, किंवा मीटर न केलेल्या नेटवर्कची वाट पहा.

journal.window.health.speech.packs.open.settings = ट्रान्सक्रिप्शन सेटिंग्ज उघडा

journal.window.health.speech.packs.open.thinking = विचारप्रक्रिया उघडा

journal.window.health.speech.packs.open.transcripts = आठवणींमध्ये पहा

journal.window.health.speech.packs.row.title = { $language } स्पीच फाइल

journal.window.health.speech.packs.state.downloading = { $language } स्पीच फाइल डाउनलोड होत आहेत

journal.window.health.speech.packs.state.downloading.received.only = { $language } स्पीच फाइल डाउनलोड होत आहेत ({ $received } डाउनलोड झाले)

journal.window.health.speech.packs.state.failed = { $language } स्पीच सेटअप पूर्ण करता आला नाही

journal.window.health.speech.packs.state.hosted.unavailable = गोपनीय प्रोसेसिंग { $language } ट्रान्सक्राइब करत नाही

journal.window.health.speech.packs.state.low.disk = { $language } स्पीच फाइलसाठी पुरेशी डिस्क जागा नाही

journal.window.health.speech.packs.state.manual = { $language } स्पीच फाइल इंस्टॉल केलेल्या नाहीत

journal.window.health.speech.packs.state.metered = मीटर केलेल्या नेटवर्कवर { $language } डाउनलोड पॉज केले आहे

journal.window.health.speech.packs.state.offline = { $language } डाउनलोड पुन्हा प्रयत्न करण्याच्या प्रतीक्षेत

journal.window.health.speech.packs.state.suppressed = { $language } स्पीच फाइल या जर्नलसाठी बंद केल्या आहेत

journal.window.health.speech.packs.state.target.unsupported = तुमच्या जर्नलचा कॉम्प्युटर लोकल { $language } ट्रान्सक्रिप्शन चालवू शकत नाही

journal.window.health.speech.packs.state.unknown = { $language } स्पीच फाइल तपासता आल्या नाहीत

journal.window.health.speech.packs.state.unknown.generic = स्पीच फाइल तपासता आल्या नाहीत

journal.window.health.speech.packs.state.unsupported.language = { $language } ट्रान्सक्रिप्शन उपलब्ध नाही

journal.window.health.speech.packs.state.update.failed = { $language } स्पीच फाइल सुरू आहेत (अपडेट पूर्ण करता आले नाही)

journal.window.health.speech.packs.state.update.metered = { $language } स्पीच फाइल सुरू आहेत (मीटर केलेल्या नेटवर्कवर अपडेट पॉज केले आहे)

journal.window.health.speech.packs.state.verifying = { $language } स्पीच फाइल तपासत आहे

journal.window.health.speech.packs.waiting = { $count ->
    [one] 1 रेकॉर्डिंग प्रतीक्षेत
   *[other] { $count } रेकॉर्डिंग प्रतीक्षेत
}

journal.window.health.speech.setup.copy.explanation.automatic.setup.is.waiting.to.try = आपोआप होणारा सेटअप पुन्हा प्रयत्न करण्याच्या प्रतीक्षेत आहे.

journal.window.health.speech.setup.copy.explanation.local.speech.recognition.isn.t.ready = लोकल स्पीच रेकग्निशन तयार नाही.

journal.window.health.speech.setup.copy.explanation.setup.hasn.t.started.yet = सेटअप अजून सुरू झालेला नाही.

journal.window.health.speech.setup.copy.explanation.setup.was.cancelled = सेटअप रद्द केला.

journal.window.health.speech.setup.copy.explanation.speech.recognition.setup.couldn.t.be = स्पीच रेकग्निशन सेटअप तपासता आला नाही.

journal.window.health.speech.setup.copy.state.checking.the.download = डाउनलोड तपासत आहे

journal.window.health.speech.setup.copy.state.downloading = डाउनलोड होत आहे

journal.window.health.speech.setup.copy.state.installing = इंस्टॉल होत आहे

journal.window.health.speech.setup.copy.state.setup.couldn.t.finish = सेटअप पूर्ण करता आला नाही

journal.window.health.speech.setup.copy.state.setup.needs.attention = सेटअपकडे लक्ष देण्याची गरज आहे

journal.window.health.speech.setup.copy.state.setup.paused = सेटअप पॉज केला आहे

journal.window.health.speech.setup.copy.state.status.unavailable = स्थिती उपलब्ध नाही

journal.window.health.speech.setup.copy.state.waiting.for.setup = सेटअपच्या प्रतीक्षेत

journal.window.health.speech.setup.copy.summary.setup.details = सेटअपचा तपशील

journal.window.health.speech.setup.copy.summary.show.recovery.steps = दुरुस्तीच्या पायऱ्या दाखवा

journal.window.health.speech.setup.download.bytes = { $received } पैकी { $total }

journal.window.health.status.active = सक्रिय

journal.window.health.status.activity.processing = ॲक्टिव्हिटी प्रोसेसिंग

journal.window.health.status.adding = जोडत आहे

journal.window.health.status.all.queued.work = रांगेतील सर्व काम

journal.window.health.status.an.unnamed.device = नाव नसलेले डिव्हाइस

journal.window.health.status.audio.muted = ऑडिओ म्यूट केलेला आहे

journal.window.health.status.checking = तपासत आहे

journal.window.health.status.crashed = क्रॅश झाले

journal.window.health.status.daily.processing = दैनंदिन प्रोसेसिंग

journal.window.health.status.day = दिवस

journal.window.health.status.default = डीफॉल्ट

journal.window.health.status.delivery.unknown = पोहोच अज्ञात

journal.window.health.status.didn.t.finish = पूर्ण झाले नाही

journal.window.health.status.didn.t.finish.importing = इंपोर्ट पूर्ण झाले नाही

journal.window.health.status.due.now = आत्ता बाकी

journal.window.health.status.facet = पैलू

journal.window.health.status.finishing.activities = ॲक्टिव्हिटी पूर्ण करत आहे

journal.window.health.status.finishing.older.days = जुने दिवस पूर्ण करत आहे

journal.window.health.status.idle = वापरात नाही

journal.window.health.status.import = इंपोर्ट

journal.window.health.status.imports = इंपोर्ट

journal.window.health.status.just.now = आत्ताच

journal.window.health.status.loading = लोड होत आहे

journal.window.health.status.loading.variant2 = लोड होत आहे…

journal.window.health.status.mode = मोड

journal.window.health.status.never.reported = अजून संपर्क झाला नाही

journal.window.health.status.no.devices = कोणतेही डिव्हाइस नाही

journal.window.health.status.no.recorded.days = अजून एकही दिवस नाही

journal.window.health.status.not.adding = जोडत नाही आहे

journal.window.health.status.ok = ठीक आहे

journal.window.health.status.organizing.segments = भाग लावत आहे…

journal.window.health.status.power.saving = पॉवर सेव्हिंग

journal.window.health.status.processing = प्रोसेस करत आहे…

journal.window.health.status.queued.processing = रांगेतील प्रोसेसिंग

journal.window.health.status.quiet = शांत

journal.window.health.status.recent.days = अलीकडचे दिवस

journal.window.health.status.retrying = पुन्हा प्रयत्न करत आहे

journal.window.health.status.running.variant2 = सुरू आहे…

journal.window.health.status.screen.locked = स्क्रीन लॉक केलेली आहे

journal.window.health.status.search.updates = शोध अपडेट

journal.window.health.status.segment = भाग

journal.window.health.status.segment.processing = भाग प्रोसेसिंग

journal.window.health.status.setup.details = सेटअपचा तपशील

journal.window.health.status.starting = सुरू होत आहे…

journal.window.health.status.today = आज

journal.window.health.status.transcribing.audio = ऑडिओ ट्रान्सक्राइब करत आहे…

journal.window.health.status.unavailable = उपलब्ध नाही

journal.window.health.status.under.a.minute = एका मिनिटापेक्षा कमी

journal.window.health.status.unknown = अज्ञात

journal.window.health.status.unnamed = नाव नसलेले

journal.window.health.status.updating.older.days = जुने दिवस अपडेट करत आहे

journal.window.health.status.uploads.rejected = अपलोड नाकारले

journal.window.health.status.warning.services.retrying = चेतावणी, सेवा पुन्हा प्रयत्न करत आहेत

journal.window.health.status.weekly.reflection = आठवड्याचे सिंहावलोकन

journal.window.health.status.working = काम सुरू आहे…

journal.window.health.storage.privacy.accept = या ड्राइव्हवरच ठेवा

journal.window.health.storage.privacy.accepted = तुम्ही तुमचे जर्नल या ड्राइव्हवर ठेवण्याची निवड केली आहे, जिथे तुमच्या जर्नलच्या कॉम्प्युटरवरील इतर खात्यांना ते वाचता येऊ शकते.

journal.window.health.storage.privacy.changed = तुमच्या जर्नलचे स्टोरेज बदलले आहे. निवडण्यापूर्वी हे पेज पुन्हा लोड करा.

journal.window.health.storage.privacy.heading = जर्नल फोल्डरची गोपनीयता

journal.window.health.storage.privacy.private = तुमच्या जर्नलचे फोल्डर कॉम्प्युटरवरील फक्त तुमच्या खात्यासाठी खाजगी आहे.

journal.window.health.storage.privacy.save.failed = तुमची निवड सेव्ह करता आली नाही. पुन्हा प्रयत्न करा.

journal.window.health.storage.privacy.unavailable = तुमच्या जर्नलच्या फोल्डरची गोपनीयता तपासता आली नाही.

journal.window.health.storage.privacy.warning = तुमच्या जर्नलच्या कॉम्प्युटरवरील इतर खात्यांना कदाचित तुमचे जर्नल वाचता येईल. या ड्राइव्हवर त्याचे फोल्डर खाजगी करता आले नाही. तुम्ही ते या ड्राइव्हवर ठेवू शकता किंवा फोल्डर खाजगी ठेवणाऱ्या दुसऱ्या ड्राइव्हवर हलवू शकता.

journal.window.health.talent.names.entities.detection.entity.detection = घटक शोधणे

journal.window.health.talent.names.entities.entity.observer.entity.facts = घटकांची तथ्ये

journal.window.health.talent.names.entities.possible.names.possible.names = संभाव्य नावे

journal.window.health.talent.names.screen.screen.descriptions = स्क्रीनची वर्णने

journal.window.health.text.checking.backup.status = बॅकअपची स्थिती तपासत आहे…

journal.window.health.thinking.brain.checked = { $lane }, तपासले: { $age }

journal.window.health.thinking.brain.reason = { $lane }: { $reason }

journal.window.health.thinking.check.progress.runs = फेऱ्या: { $completed } / { $total }

journal.window.health.thinking.check.progress.segments = भाग: { $completed } / { $total }

journal.window.health.thinking.check.running = सुरू आहे: { $agents }

journal.window.health.thinking.last.run.finished = शेवटची फेरी पूर्ण झाली: { $age }

journal.window.health.thinking.recent.errors = { $quantity ->
    [one] अलीकडची { $count } त्रुटी
   *[other] अलीकडच्या { $count } त्रुटी
}

journal.window.health.thinking.tokens.today = { $quantity ->
    [one] आज { $count } टोकन वापरले
   *[other] आज { $count } टोकन वापरली
}

journal.window.health.visible.text.active.imports = सक्रिय इंपोर्ट

journal.window.health.visible.text.active.runs = सक्रिय फेऱ्या

journal.window.health.visible.text.all.services.running = सर्व सेवा सुरू आहेत

journal.window.health.visible.text.audio = ऑडिओ

journal.window.health.visible.text.audio.transcription = ऑडिओ ट्रान्सक्रिप्शन

journal.window.health.visible.text.background.analysis = पार्श्वभूमी आढावा

journal.window.health.visible.text.check.again = पुन्हा तपासा

journal.window.health.visible.text.checking.backup.status = बॅकअपची स्थिती तपासत आहे…

journal.window.health.visible.text.checking.journal.backlog = जर्नलचे राहिलेले काम तपासत आहे…

journal.window.health.visible.text.checking.processing = प्रोसेसिंग तपासत आहे…

journal.window.health.visible.text.checking.this.work = हे काम तपासत आहे…

journal.window.health.visible.text.checking.what.is.left = काय बाकी आहे ते तपासत आहे…

journal.window.health.visible.text.clear = साफ करा

journal.window.health.visible.text.clock.skew = घड्याळांतील फरक

journal.window.health.visible.text.couldn.t.check.thinking.errors.today = आजच्या विचारप्रक्रियेच्या त्रुटी तपासता आल्या नाहीत.

journal.window.health.visible.text.default = डीफॉल्ट

journal.window.health.visible.text.dismiss = डिसमिस करा

journal.window.health.visible.text.error = त्रुटी

journal.window.health.visible.text.error.today = आजची त्रुटी

journal.window.health.visible.text.errors.today = आजच्या त्रुटी

journal.window.health.visible.text.everything.is.idle = सर्वकाही वापरात नाही

journal.window.health.visible.text.finishing.older.recordings.and.day.updates = मागील भाग आणि दिवसांचे अपडेट पूर्ण करण्यासाठी तुमचे निवडलेले मॉडेल वापरले जाते आणि त्यामुळे तुमच्या प्रदात्याकडून शुल्क लागू शकते. आजच्या कामाला प्राधान्य दिले जाते.

journal.window.health.visible.text.health = सिस्टमची स्थिती

journal.window.health.visible.text.hide = ▼ लपवा

journal.window.health.visible.text.idle = वापरात नाही

journal.window.health.visible.text.journal.source = जर्नल स्रोत

journal.window.health.visible.text.local.speech.recognition = लोकल स्पीच रेकग्निशन

journal.window.health.visible.text.log.file = लॉग फाइल

journal.window.health.visible.text.log.updates.may.be.delayed = लॉग अपडेटला उशीर होऊ शकतो

journal.window.health.visible.text.no.matching.recent.errors.yet = अलीकडच्या जुळणाऱ्या त्रुटी अजून नाहीत.

journal.window.health.visible.text.no.recent.errors = अलीकडच्या त्रुटी नाहीत

journal.window.health.visible.text.no.recent.errors.variant2 = अलीकडच्या त्रुटी नाहीत.

journal.window.health.visible.text.none.since.this.journal.started = हे जर्नल सुरू झाल्यापासून एकही नाही.

journal.window.health.visible.text.ok = ठीक आहे

journal.window.health.visible.text.older.work.is.allowed.to.use = मागील कामासाठी तुमचे निवडलेले मॉडेल वापरण्यास अनुमती आहे, ज्यामुळे तुमच्या प्रदात्याकडून शुल्क लागू शकते. आजच्या कामाला प्राधान्य दिले जाते.

journal.window.health.visible.text.on.the.computer.running.your.journal = तुमचे जर्नल चालणाऱ्या कॉम्प्युटरवर:

journal.window.health.visible.text.processing.details = प्रोसेसिंगचा तपशील

journal.window.health.visible.text.processing.status.unavailable = प्रोसेसिंगची स्थिती उपलब्ध नाही.

journal.window.health.visible.text.programs.that.reach.your.journal.without = तुमचे जर्नल सुरू झाल्यापासून ब्राउझरशिवाय तुमच्या जर्नलपर्यंत पोहोचणारे प्रोग्राम. ही सूची तुमच्या जर्नलच्या कॉम्प्युटरवरच राहते.

journal.window.health.visible.text.queued.work.status.is.unavailable = रांगेतील कामाची स्थिती उपलब्ध नाही.

journal.window.health.visible.text.queues = रांगा

journal.window.health.visible.text.recent.errors = अलीकडच्या त्रुटी

journal.window.health.visible.text.retry = पुन्हा प्रयत्न करा

journal.window.health.visible.text.retry.failed = पुन्हा प्रयत्न अयशस्वी

journal.window.health.visible.text.retry.sent = पुन्हा प्रयत्न पाठवला

journal.window.health.visible.text.retrying = पुन्हा प्रयत्न करत आहे…

journal.window.health.visible.text.run.id = फेरी ID

journal.window.health.visible.text.running = सुरू आहे

journal.window.health.visible.text.saving.your.choice = तुमची निवड सेव्ह करत आहे…

journal.window.health.visible.text.scene.analysis = दृश्य आढावा

journal.window.health.visible.text.schedules = वेळापत्रके

journal.window.health.visible.text.screen = स्क्रीन

journal.window.health.visible.text.service.logs = सेवांचे लॉग

journal.window.health.visible.text.service.status.unavailable = सेवेची स्थिती उपलब्ध नाही

journal.window.health.visible.text.services = सेवा

journal.window.health.visible.text.services.need.attention = सेवांकडे लक्ष देण्याची गरज आहे

journal.window.health.visible.text.services.retrying = सेवा पुन्हा प्रयत्न करत आहेत

journal.window.health.visible.text.show = ▶ दाखवा

journal.window.health.visible.text.some.services.slow.to.respond = काही सेवा प्रतिसाद द्यायला उशीर करत आहेत

journal.window.health.visible.text.sources.adding.to.your.journal = तुमच्या जर्नलमध्ये जोडणारे स्रोत

journal.window.health.visible.text.stale = जुने झाले

journal.window.health.visible.text.status = स्थिती

journal.window.health.visible.text.system.activity = सिस्टमची ॲक्टिव्हिटी

journal.window.health.visible.text.system.vitals = सिस्टमची मुख्य स्थिती

journal.window.health.visible.text.taking.in.your.screen = तुमची स्क्रीन घेत आहे

journal.window.health.visible.text.tasks.variant2 = टास्क

journal.window.health.visible.text.technical.details = तांत्रिक तपशील

journal.window.health.visible.text.terminal.sessions = टर्मिनल सेशन

journal.window.health.visible.text.the.journal.has.not.finished.checking = जर्नलने स्वतःचे काम तपासणे पूर्ण केलेले नाही. येथे प्रगती पाहण्यासाठी ते सुरू ठेवा.

journal.window.health.visible.text.the.retry.could.not.be.saved = पुन्हा प्रयत्न सेव्ह करता आला नाही. पुन्हा प्रयत्न करा.

journal.window.health.visible.text.thinking = विचारप्रक्रिया

journal.window.health.visible.text.this.list.could.not.be.read = ही सूची वाचता आली नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.health.visible.text.this.work.could.not.be.retried = हे काम पुन्हा करून पाहता आले नाही.

journal.window.health.visible.text.try.again = पुन्हा प्रयत्न करा

journal.window.health.visible.text.unavailable = उपलब्ध नाही

journal.window.health.visible.text.unknown = अज्ञात

journal.window.health.visible.text.unnamed.device = नाव नसलेले डिव्हाइस

journal.window.health.visible.text.updates.are.slow = अपडेटला उशीर होत आहे

journal.window.health.visible.text.view.logs = लॉग पहा

journal.window.health.visible.text.waiting = प्रतीक्षेत…

journal.window.health.visible.text.waiting.for.live.updates = लाइव्ह अपडेटच्या प्रतीक्षेत

journal.window.health.visible.text.warning = चेतावणी

journal.window.health.visible.text.what.s.going.into.your.journal = तुमच्या जर्नलमध्ये काय जात आहे

journal.window.health.visible.text.your.choice.could.not.be.saved = तुमची निवड सेव्ह करता आली नाही. पुन्हा प्रयत्न करा.

journal.window.health.visible.text.your.choice.could.not.be.saved.variant2 = तुमची निवड सेव्ह करता आली नाही. पुन्हा प्रयत्न करा.

journal.window.health.visible.text.your.devices = तुमची डिव्हाइस

journal.window.health.visible.text.your.request.is.saved = तुमची विनंती सेव्ह केली आहे.

journal.window.health.vitals.connection.quiet.since = { $duration } पासून कोणतेही अपडेट नाहीत

journal.window.health.vitals.connection.updated = अपडेट केले: { $age }

journal.window.health.vitals.health.accessible = सिस्टमची स्थिती: { $status }

journal.window.health.vitals.heartbeat.stopped = { $quantity ->
    [one] { $warning_start }जर्नलच्या { $count } फेरीचा संपर्क थांबला:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
   *[other] { $warning_start }जर्नलच्या { $count } फेऱ्यांचा संपर्क थांबला:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
}

journal.window.health.vitals.heartbeat.warning = { $quantity ->
    [one] चेतावणी, जर्नलच्या 1 फेरीचा संपर्क थांबला
   *[other] चेतावणी, जर्नलच्या { $count } फेऱ्यांचा संपर्क थांबला
}

journal.window.health.vitals.queues.accessible = रांगा: { $status }

journal.window.health.vitals.schedules.accessible = वेळापत्रके: { $status }

journal.window.health.vitals.schedules.count = { $quantity ->
    [one] { $count } नियोजित
   *[other] { $count } नियोजित
}

journal.window.health.vitals.service.active = { $service }: सक्रिय

journal.window.health.vitals.service.crashed = { $service }: क्रॅश झाले

journal.window.health.vitals.service.retrying = { $service }: पुन्हा प्रयत्न करत आहे (पुन्हा प्रयत्न करत आहे)

journal.window.health.vitals.service.retrying.label = { $service } (पुन्हा प्रयत्न करत आहे)

journal.window.health.vitals.services.accessible = सेवा: { $status }

journal.window.health.vitals.services.active = { $quantity ->
    [one] { $count } सक्रिय
   *[other] { $count } सक्रिय
}

journal.window.health.vitals.services.attention = { $quantity ->
    [one] { $count } सेवेकडे लक्ष देण्याची गरज आहे
   *[other] { $count } सेवांकडे लक्ष देण्याची गरज आहे
}

journal.window.health.vitals.services.retrying = { $quantity ->
    [one] { $count } पुन्हा प्रयत्न करत आहे
   *[other] { $count } पुन्हा प्रयत्न करत आहेत
}

journal.window.health.vitals.status.accessible = स्थिती: { $status }

journal.window.health.vitals.tasks.accessible = टास्क: { $status }

journal.window.health.vitals.tasks.active = { $quantity ->
    [one] { $count } सक्रिय
   *[other] { $count } सक्रिय
}

journal.window.health.vitals.thinking.accessible = विचारप्रक्रिया: { $status }

journal.window.health.vitals.thinking.running = { $quantity ->
    [one] { $count } सुरू आहे
   *[other] { $count } सुरू आहेत
}

journal.window.health.window.explanation.analysis.has.failed.repeatedly = आढावा वारंवार अयशस्वी झाला आहे.

journal.window.health.window.explanation.choose.a.model.in.thinking.before = हे काम सुरू होण्यापूर्वी विचारप्रक्रियेमध्ये मॉडेल निवडा.

journal.window.health.window.explanation.error.services.need.attention = त्रुटी, सेवांकडे लक्ष देण्याची गरज आहे

journal.window.health.window.explanation.in.under.a.minute = एका मिनिटापेक्षा कमी वेळात

journal.window.health.window.explanation.last.added.from.future = भविष्यातील वेळ: शेवटचे जोडले

journal.window.health.window.explanation.last.seen.from.future = भविष्यातील वेळ: शेवटचे दिसले

journal.window.health.window.explanation.network.error.loading.log.file = लॉग फाइल लोड करताना नेटवर्क त्रुटी आली

journal.window.health.window.explanation.no.older.history.to.check = तपासण्यासाठी जुना इतिहास नाही

journal.window.health.window.explanation.older.history.is.still.catching.up = जुन्या इतिहासाचे राहिलेले काम अजून सुरू आहे

journal.window.health.window.explanation.ran.into.a.problem = समस्या आली

journal.window.health.window.explanation.reload.to.try.again = पुन्हा प्रयत्न करण्यासाठी पुन्हा लोड करा.

journal.window.health.window.explanation.the.model.repeatedly.returned.an.unusable = मॉडेलने वारंवार वापरता न येणारा निकाल दिला.

journal.window.health.window.explanation.the.recording.could.not.be.read = रेकॉर्डिंग वाचता आले नाही. पुन्हा प्रयत्न करण्यापूर्वी त्याचा स्रोत बदला.

journal.window.health.window.explanation.the.recording.has.no.audio.stream = रेकॉर्डिंगमध्ये ऑडिओ स्ट्रीम नाही.

journal.window.health.window.explanation.this.processing.step.has.been.set = हा प्रोसेसिंग टप्पा बाजूला ठेवला आहे.

journal.window.health.window.explanation.this.recording.exceeds.the.audio.processing = हे रेकॉर्डिंग या डिव्हाइसवरील ऑडिओ प्रोसेसिंग मर्यादेपेक्षा मोठे आहे. मूळ फाइल ठेवली आहे. लहान रेकॉर्डिंग वापरा, त्याचे ऑडिओ ट्रॅक कमी करा, किंवा ते कॉम्प्युटरवर प्रोसेस करा.

journal.window.health.window.explanation.this.recording.is.larger.than.the = हे रेकॉर्डिंग या डिव्हाइसवरील 16 MiB मर्यादेपेक्षा मोठे आहे. मूळ फाइल ठेवली आहे. लहान रेकॉर्डिंग वापरा किंवा ते कॉम्प्युटरवर प्रोसेस करा.

journal.window.health.window.explanation.waiting.before.another.attempt = पुढील प्रयत्नापूर्वी प्रतीक्षेत.

journal.window.health.window.explanation.waiting.for.permission.to.process.older = मागील काम प्रोसेस करण्याच्या परवानगीच्या प्रतीक्षेत.

journal.window.health.window.explanation.waiting.for.the.recordings.on.this = या दिवसाच्या भागांच्या प्रतीक्षेत.

journal.window.health.window.explanation.your.requests.and.yesterday = तुमच्या विनंत्या आणि काल

journal.window.health.work.allow.confirm.body.counted = { $recording_quantity ->
    [one] तुमचे निवडलेले मॉडेल वापरून मागील { $recordings } भाग आणि { $output_quantity ->
        [one] दिवसाचा { $day_outputs } सारांश प्रोसेस करते, ज्यामुळे तुमच्या प्रदात्याकडून शुल्क लागू शकते. आजच्या कामाला प्राधान्य दिले जाते. तुम्हाला पुन्हा विचारले जाणार नाही.
       *[other] दिवसांचे { $day_outputs } सारांश प्रोसेस करते, ज्यामुळे तुमच्या प्रदात्याकडून शुल्क लागू शकते. आजच्या कामाला प्राधान्य दिले जाते. तुम्हाला पुन्हा विचारले जाणार नाही.
    }
   *[other] तुमचे निवडलेले मॉडेल वापरून मागील { $recordings } भाग आणि { $output_quantity ->
        [one] दिवसाचा { $day_outputs } सारांश प्रोसेस करते, ज्यामुळे तुमच्या प्रदात्याकडून शुल्क लागू शकते. आजच्या कामाला प्राधान्य दिले जाते. तुम्हाला पुन्हा विचारले जाणार नाही.
       *[other] दिवसांचे { $day_outputs } सारांश प्रोसेस करते, ज्यामुळे तुमच्या प्रदात्याकडून शुल्क लागू शकते. आजच्या कामाला प्राधान्य दिले जाते. तुम्हाला पुन्हा विचारले जाणार नाही.
    }
}

journal.window.health.work.allow.confirm.body.generic = तुमचे निवडलेले मॉडेल वापरून मागील भाग आणि दिवसांचे सारांश प्रोसेस करते, ज्यामुळे तुमच्या प्रदात्याकडून शुल्क लागू शकते. आजच्या कामाला प्राधान्य दिले जाते. तुम्हाला पुन्हा विचारले जाणार नाही.

journal.window.health.work.allow.confirm.cancel = वाट पहात रहा

journal.window.health.work.allow.confirm.title = मागील काम प्रोसेस करण्यासाठी तुमच्या निवडलेल्या मॉडेलला अनुमती द्यायची का?

journal.window.health.work.backfill.heading = इंपोर्ट आणि जुना इतिहास

journal.window.health.work.backfill.pause = पॉज करा

journal.window.health.work.backfill.paused = { $quantity ->
    [one] { $total } पैकी { $done } आयटमवर पॉज केले आहे. अलीकडचे दिवस सुरू राहतात.
   *[other] { $total } पैकी { $done } आयटमवर पॉज केले आहे. अलीकडचे दिवस सुरू राहतात.
}

journal.window.health.work.backfill.paused.empty = पॉज केले आहे. अलीकडचे दिवस सुरू राहतात.

journal.window.health.work.backfill.progress = { $quantity ->
    [one] { $total } पैकी { $done } आयटम पूर्ण. अलीकडच्या दिवसांना प्राधान्य.
   *[other] { $total } पैकी { $done } आयटम पूर्ण. अलीकडच्या दिवसांना प्राधान्य.
}

journal.window.health.work.backfill.resume = पुन्हा सुरू करा

journal.window.health.work.backfill.wait.battery = तुमचे जर्नल चालवणारा कॉम्प्युटर बॅटरीवर आहे, त्यामुळे प्रोसेसिंग पॉज केले आहे.

journal.window.health.work.backfill.wait.daily = काही आयटम त्यांच्या दिवसाच्या वर्णनाच्या प्रतीक्षेत आहेत.

journal.window.health.work.backfill.wait.email = ईमेल सिंक झाल्यावर तुमचे जर्नल जुन्या ईमेल संभाषणांमधील फाइल तपासते.

journal.window.health.work.backfill.wait.emailaction = कशाकडे लक्ष देण्याची गरज आहे ते पाहण्यासाठी ईमेल स्रोत उघडा.

journal.window.health.work.backfill.wait.model = प्रोसेसिंग सुरू ठेवण्यासाठी विचारप्रक्रियेमध्ये मॉडेल निवडा.

journal.window.health.work.backfill.wait.offhours = जुने आयटम वापर नसलेल्या वेळी होणाऱ्या प्रोसेसिंगच्या प्रतीक्षेत आहेत.

journal.window.health.work.backfill.wait.restore = तुमचे जर्नल रिस्टोअर होऊन पूर्ण होण्याच्या प्रतीक्षेत प्रोसेसिंग थांबले आहे.

journal.window.health.work.backfill.wait.retry = थोड्या वेळाने तुमचे जर्नल काही आयटम पुन्हा करून पाहील.

journal.window.health.work.backfill.wait.schedule = तुमचे जर्नल जुने आयटम कधी प्रोसेस करू शकते ते निवडा.

journal.window.health.work.backfill.wait.sleep = तुमचे जर्नल चालवणारा कॉम्प्युटर जागा होण्याच्या प्रतीक्षेत प्रोसेसिंग थांबले आहे.

journal.window.health.work.backfill.wait.unreadable = तुमच्या जर्नलला त्याची प्रोसेसिंग सेटिंग्ज वाचता आली नाहीत.

journal.window.health.work.band.activities = { $quantity ->
    [one] { $count } ॲक्टिव्हिटी बाकी
   *[other] { $count } ॲक्टिव्हिटी बाकी
}

journal.window.health.work.band.owner.requests = { $quantity ->
    [one] दिवस पुन्हा तयार करण्याची { $count } विनंती
   *[other] दिवस पुन्हा तयार करण्याच्या { $count } विनंत्या
}

journal.window.health.work.band.paused = पॉज केले

journal.window.health.work.band.permission = { $quantity ->
    [one] परवानगीच्या प्रतीक्षेत: { $count }
   *[other] परवानगीच्या प्रतीक्षेत: { $count }
}

journal.window.health.work.band.progress = { $recordings_ready_quantity ->
    [one] { $band }: { $recordings_ready } भाग तयार, { $recordings_left_quantity ->
        [one] { $recordings_left } बाकी
       *[other] { $recordings_left } बाकी
    }; { $outputs_ready_quantity ->
        [one] दिवसाचा { $outputs_ready } सारांश तयार
       *[other] दिवसांचे { $outputs_ready } सारांश तयार
    }, { $outputs_left_quantity ->
        [one] { $outputs_left } बाकी
       *[other] { $outputs_left } बाकी
    }.
   *[other] { $band }: { $recordings_ready } भाग तयार, { $recordings_left_quantity ->
        [one] { $recordings_left } बाकी
       *[other] { $recordings_left } बाकी
    }; { $outputs_ready_quantity ->
        [one] दिवसाचा { $outputs_ready } सारांश तयार
       *[other] दिवसांचे { $outputs_ready } सारांश तयार
    }, { $outputs_left_quantity ->
        [one] { $outputs_left } बाकी
       *[other] { $outputs_left } बाकी
    }.
}

journal.window.health.work.band.progress.details = { $recordings_ready_quantity ->
    [one] { $band }: { $recordings_ready } भाग तयार, { $recordings_left_quantity ->
        [one] { $recordings_left } बाकी
       *[other] { $recordings_left } बाकी
    }; { $outputs_ready_quantity ->
        [one] दिवसाचा { $outputs_ready } सारांश तयार
       *[other] दिवसांचे { $outputs_ready } सारांश तयार
    }, { $outputs_left_quantity ->
        [one] { $outputs_left } बाकी
       *[other] { $outputs_left } बाकी
    }; { $details }.
   *[other] { $band }: { $recordings_ready } भाग तयार, { $recordings_left_quantity ->
        [one] { $recordings_left } बाकी
       *[other] { $recordings_left } बाकी
    }; { $outputs_ready_quantity ->
        [one] दिवसाचा { $outputs_ready } सारांश तयार
       *[other] दिवसांचे { $outputs_ready } सारांश तयार
    }, { $outputs_left_quantity ->
        [one] { $outputs_left } बाकी
       *[other] { $outputs_left } बाकी
    }; { $details }.
}

journal.window.health.work.band.recordings = { $quantity ->
    [one] भागांच्या प्रतीक्षेत: { $count }
   *[other] भागांच्या प्रतीक्षेत: { $count }
}

journal.window.health.work.done = तुमचे जर्नल अद्ययावत आहे, { $day } पर्यंतचे सर्व पूर्ण झाले.

journal.window.health.work.done.aside = खालील बाजूला ठेवलेल्या गोष्टी वगळता, तुमचे जर्नल अद्ययावत आहे, { $day } पर्यंतचे सर्व पूर्ण झाले.

journal.window.health.work.hold.allow.older.work = जुन्या कामाला अनुमती द्या →

journal.window.health.work.hold.backfill.consolidation.failed = काही अपडेट पूर्ण होऊ शकले नाहीत.

journal.window.health.work.hold.backfill.consolidation.label = जुन्या इतिहासातील घटक

journal.window.health.work.hold.backfill.consolidation.unreadable = अपडेटची स्थिती वाचता आली नाही.

journal.window.health.work.hold.day.count = { $quantity ->
    [one] { $day }: { $count } टप्पा पूर्ण झाला नाही.
   *[other] { $day }: { $count } टप्पे पूर्ण झाले नाहीत.
}

journal.window.health.work.hold.day.steps = { $quantity ->
    [one] { $day }: { $count } टप्पा पूर्ण झाला नाही ({ $steps }).
   *[other] { $day }: { $count } टप्पे पूर्ण झाले नाहीत ({ $steps }).
}

journal.window.health.work.hold.files.aside = { $quantity ->
    [one] { $count } फाइल प्रोसेस करता येत नाही आणि पुन्हा प्रयत्न करूनही उपयोग नाही.
   *[other] { $days_quantity ->
        [one] { $days } दिवसातील { $count } फाइल प्रोसेस करता येत नाहीत आणि पुन्हा प्रयत्न करूनही उपयोग नाही.
       *[other] { $days } दिवसांतील { $count } फाइल प्रोसेस करता येत नाहीत आणि पुन्हा प्रयत्न करूनही उपयोग नाही.
    }
}

journal.window.health.work.hold.open.transcripts = आठवणींमध्ये उघडा

journal.window.health.work.hold.page = { $pages } पैकी पान { $page }

journal.window.health.work.hold.reason = { $item }: { $reason }

journal.window.health.work.hold.reason.count = { $quantity ->
    [one] { $item } · { $count } आयटम: { $reason }
   *[other] { $item } · { $count } आयटम: { $reason }
}

journal.window.health.work.hold.retry.all.body = { $quantity ->
    [one] बाजूला ठेवलेली { $count } गोष्ट पुन्हा करून पाहिली जाईल. ती अजूनही चालत नसल्यास, बाजूलाच राहील.
   *[other] बाजूला ठेवलेल्या { $count } गोष्टी पुन्हा करून पाहिल्या जातील. यातील ज्या अजूनही चालत नसतील त्या बाजूलाच राहतील.
}

journal.window.health.work.hold.retry.all.cancel = त्या बाजूलाच राहू द्या

journal.window.health.work.hold.retry.all.charge = चालणाऱ्या प्रत्येक गोष्टीसाठी तुमचा प्रदाता शुल्क आकारू शकतो.

journal.window.health.work.hold.retry.all.confirm = { $quantity ->
    [one] { $count } पुन्हा करून पहा
   *[other] { $count } पुन्हा करून पहा
}

journal.window.health.work.hold.retry.all.open = { $quantity ->
    [one] { $count } पुन्हा करून पहा
   *[other] सर्व { $count } पुन्हा करून पहा
}

journal.window.health.work.hold.retry.all.progress = { $quantity ->
    [one] { $total } पैकी { $done } तपासत आहे…
   *[other] { $total } पैकी { $done } तपासत आहे…
}

journal.window.health.work.hold.retry.all.result = { $total_quantity ->
    [one] { $total } पैकी { $saved_quantity ->
        [one] { $saved } पुन्हा करून पाहण्यासाठी सेव्ह केले.
       *[other] { $saved } पुन्हा करून पाहण्यासाठी सेव्ह केले.
    }
   *[other] { $total } पैकी { $saved_quantity ->
        [one] { $saved } पुन्हा करून पाहण्यासाठी सेव्ह केले.
       *[other] { $saved } पुन्हा करून पाहण्यासाठी सेव्ह केले.
    }
}

journal.window.health.work.hold.see.what.went.wrong = काय चुकले ते पहा →

journal.window.health.work.hold.silent.files = { $quantity ->
    [one] { $day }: { $count } फाइलमध्ये ऑडिओ ट्रॅक नाही, त्यामुळे पुन्हा प्रयत्न करूनही उपयोग नाही.
   *[other] { $day }: { $count } फाइलमध्ये ऑडिओ ट्रॅक नाही, त्यामुळे पुन्हा प्रयत्न करूनही उपयोग नाही.
}

journal.window.health.work.hold.stale = बाजूला ठेवलेल्या कामाची शेवटची तपासणी: { $checked_at }. स्थिती पुन्हा तपासत आहे.

journal.window.health.work.hold.summary.all = { $quantity ->
    [one] संपूर्ण जर्नलमध्ये { $total } गोष्ट रोखून ठेवली आहे.
   *[other] संपूर्ण जर्नलमध्ये { $total } गोष्टी रोखून ठेवल्या आहेत.
}

journal.window.health.work.hold.summary.aside = { $quantity ->
    [one] संपूर्ण जर्नलमध्ये { $total } गोष्ट बाजूला ठेवली आहे.
   *[other] संपूर्ण जर्नलमध्ये { $total } गोष्टी बाजूला ठेवल्या आहेत.
}

journal.window.health.work.hold.summary.retryable = { $total_quantity ->
    [one] संपूर्ण जर्नलमध्ये { $total } गोष्ट बाजूला ठेवली आहे · पुन्हा प्रयत्न करण्याजोग्या: { $retryable }.
   *[other] संपूर्ण जर्नलमध्ये { $total } गोष्टी बाजूला ठेवल्या आहेत · पुन्हा प्रयत्न करण्याजोग्या: { $retryable }.
}

journal.window.health.work.hold.tasks.current = { $quantity ->
    [one] { $scope }: सुरक्षा तपासणीसाठी { $count } टास्क रोखून ठेवली आहे.
   *[other] { $scope }: सुरक्षा तपासणीसाठी { $count } टास्क रोखून ठेवल्या आहेत.
}

journal.window.health.work.hold.tasks.last.check = { $quantity ->
    [one] { $scope }: शेवटच्या तपासणीत { $count } टास्क रोखून ठेवली होती.
   *[other] { $scope }: शेवटच्या तपासणीत { $count } टास्क रोखून ठेवल्या होत्या.
}

journal.window.health.work.hold.unavailable = रांगेतील कामाची स्थिती उपलब्ध नाही. शेवटची ज्ञात स्थिती, तपासणी: { $checked_at }.

journal.window.health.work.hold.unreadable.files = { $quantity ->
    [one] { $day }: { $count } फाइल वाचता आली नाही आणि पुन्हा प्रयत्न करूनही उपयोग नाही.
   *[other] { $day }: { $count } फाइल वाचता आल्या नाहीत आणि पुन्हा प्रयत्न करूनही उपयोग नाही.
}

journal.window.health.work.inspection.complete = { $quantity ->
    [one] { $total } दिवसापैकी { $checked_quantity ->
        [one] { $checked }
       *[other] { $checked }
    } तपासला ({ $range }). तपासणी संपूर्ण जर्नलसाठी आहे.
   *[other] { $total } दिवसांपैकी { $checked_quantity ->
        [one] { $checked }
       *[other] { $checked }
    } तपासले ({ $range }). तपासणी संपूर्ण जर्नलसाठी आहे.
}

journal.window.health.work.inspection.incomplete = { $quantity ->
    [one] { $total } दिवसापैकी { $checked_quantity ->
        [one] { $checked }
       *[other] { $checked }
    } तपासला ({ $range }). तपासणी अपूर्ण आहे.
   *[other] { $total } दिवसांपैकी { $checked_quantity ->
        [one] { $checked }
       *[other] { $checked }
    } तपासले ({ $range }). तपासणी अपूर्ण आहे.
}

journal.window.health.work.inspection.incomplete.days = { $quantity ->
    [one] { $total } दिवसापैकी { $checked } तपासला ({ $range }).
   *[other] { $total } दिवसांपैकी { $checked } तपासले ({ $range }).
}

journal.window.health.work.inspection.stale = { $quantity ->
    [one] { $total } दिवसापैकी { $checked_quantity ->
        [one] { $checked }
       *[other] { $checked }
    } तपासला ({ $range }). शेवटची ज्ञात प्रगती, तपासणी: { $checked_at }.
   *[other] { $total } दिवसांपैकी { $checked_quantity ->
        [one] { $checked }
       *[other] { $checked }
    } तपासले ({ $range }). शेवटची ज्ञात प्रगती, तपासणी: { $checked_at }.
}

journal.window.health.work.inspection.unreadable = { $quantity ->
    [one] { $total } दिवसापैकी { $checked } तपासला ({ $range }). { $unreadable_quantity ->
        [one] { $unreadable } गोष्ट वाचता आली नाही.
       *[other] { $unreadable } गोष्टी वाचता आल्या नाहीत.
    }
   *[other] { $total } दिवसांपैकी { $checked } तपासले ({ $range }). { $unreadable_quantity ->
        [one] { $unreadable } गोष्ट वाचता आली नाही.
       *[other] { $unreadable } गोष्टी वाचता आल्या नाहीत.
    }
}

journal.window.health.work.retry.wait = विचारप्रक्रिया अनेक वेळा अयशस्वी झाली. पुन्हा प्रयत्न करण्यापूर्वी तुमचे जर्नल काही मिनिटे थांबत आहे.

journal.window.health.work.unchecked.days = { $days } तपासता आले नाहीत.

journal.window.health.work.unchecked.more = { $quantity ->
    [one] { $days } आणि आणखी { $count } दिवस तपासता आला नाही.
   *[other] { $days } आणि आणखी { $count } दिवस तपासता आले नाहीत.
}

journal.window.home.accessible.name.days.of.the.week = आठवड्याचे दिवस

journal.window.home.accessible.name.originals.pages = मूळ फाइलची पाने

journal.window.home.accessible.name.which.day = कोणता दिवस

journal.window.home.account.tab.today = आज

journal.window.home.account.tab.yesterday = काल

journal.window.home.action.all.of.todays.activities = आजच्या सर्व ॲक्टिव्हिटी →

journal.window.home.action.all.of.yesterdays.activities = कालच्या सर्व ॲक्टिव्हिटी

journal.window.home.action.check.status = स्थिती तपासा

journal.window.home.action.copy = कॉपी करा

journal.window.home.action.how.this.was.written = हे कसे लिहिले गेले →

journal.window.home.action.open.experiences = अनुभव उघडा

journal.window.home.action.open.it = ते उघडा →

journal.window.home.action.open.your.week = तुमचा आठवडा उघडा →

journal.window.home.action.see.health = सिस्टमची स्थिती पहा →

journal.window.home.action.see.status = स्थिती पहा →

journal.window.home.action.see.the.run = फेरी पहा →

journal.window.home.action.undo = पूर्ववत करा

journal.window.home.action.what.it.fixes = याने काय सुधारते ↗

journal.window.home.activity.source.browser = तुमच्या ब्राउझरवरून

journal.window.home.activity.source.browser.named = तुमच्या ब्राउझरवरून ({ $device })

journal.window.home.activity.source.computer = तुमच्या कॉम्प्युटरवरून

journal.window.home.activity.source.computer.named = तुमच्या कॉम्प्युटरवरून ({ $device })

journal.window.home.activity.source.ipad = तुमच्या ipad वरून

journal.window.home.activity.source.ipad.named = तुमच्या ipad वरून ({ $device })

journal.window.home.activity.source.iphone = तुमच्या iphone वरून

journal.window.home.activity.source.iphone.named = तुमच्या iphone वरून ({ $device })

journal.window.home.activity.source.mac = तुमच्या mac वरून

journal.window.home.activity.source.mac.named = तुमच्या mac वरून ({ $device })

journal.window.home.activity.source.phone = तुमच्या फोनवरून

journal.window.home.activity.source.phone.named = तुमच्या फोनवरून ({ $device })

journal.window.home.activity.source.phrase = तुमच्या{ $slot1 }{ $kind } वरून

journal.window.home.activity.source.phrase.named = तुमच्या{ $slot1 }{ $kind }{ $slot2 }({ $device }) वरून

journal.window.home.activity.source.tablet = तुमच्या टॅबलेटवरून

journal.window.home.activity.source.tablet.named = तुमच्या टॅबलेटवरून ({ $device })

journal.window.home.activity.source.terminal = तुमच्या टर्मिनलवरून

journal.window.home.activity.source.terminal.named = तुमच्या टर्मिनलवरून ({ $device })

journal.window.home.activity.source.watch = तुमच्या वॉचवरून

journal.window.home.activity.source.watch.named = तुमच्या वॉचवरून ({ $device })

journal.window.home.activity.title.fallback = शीर्षक नसलेली ॲक्टिव्हिटी

journal.window.home.attention.agent.errors.count = { $quantity ->
    [one] आज एजंटची { $count } त्रुटी आली. काय झाले ते विचारा
   *[other] आज एजंटच्या { $count } त्रुटी आल्या. काय झाले ते विचारा
}

journal.window.home.attention.heading = तुमच्या प्रतीक्षेत

journal.window.home.attention.import.complete = इंपोर्ट पूर्ण झाले.

journal.window.home.body.account.mindfulness = माइंडफुलनेस

journal.window.home.body.account.sleep = झोप

journal.window.home.body.activity.line = { $arrangement ->
   *[untimed-no-distance-no-source-intact] { $activity }.
    [untimed-no-distance-no-source-part-removed] { $activity }, काही भाग काढून टाकला.
    [untimed-no-distance-logged-intact] { $activity }, तुम्ही स्वतः जोडले.
    [untimed-no-distance-logged-part-removed] { $activity }, तुम्ही स्वतः जोडले, काही भाग काढून टाकला.
    [untimed-no-distance-recorded-intact] { $activity }, { $source_names } कडून.
    [untimed-no-distance-recorded-part-removed] { $activity }, { $source_names } कडून, काही भाग काढून टाकला.
    [untimed-distance-no-source-intact] { $activity }, { $distance }.
    [untimed-distance-no-source-part-removed] { $activity }, { $distance }, काही भाग काढून टाकला.
    [untimed-distance-logged-intact] { $activity }, { $distance }, तुम्ही स्वतः जोडले.
    [untimed-distance-logged-part-removed] { $activity }, { $distance }, तुम्ही स्वतः जोडले, काही भाग काढून टाकला.
    [untimed-distance-recorded-intact] { $activity }, { $distance }, { $source_names } कडून.
    [untimed-distance-recorded-part-removed] { $activity }, { $distance }, { $source_names } कडून, काही भाग काढून टाकला.
    [start-no-distance-no-source-intact] { $activity }, { $started_at } पासून.
    [start-no-distance-no-source-part-removed] { $activity }, { $started_at } पासून, काही भाग काढून टाकला.
    [start-no-distance-logged-intact] { $activity }, { $started_at } पासून, तुम्ही स्वतः जोडले.
    [start-no-distance-logged-part-removed] { $activity }, { $started_at } पासून, तुम्ही स्वतः जोडले, काही भाग काढून टाकला.
    [start-no-distance-recorded-intact] { $activity }, { $started_at } पासून, { $source_names } कडून.
    [start-no-distance-recorded-part-removed] { $activity }, { $started_at } पासून, { $source_names } कडून, काही भाग काढून टाकला.
    [start-distance-no-source-intact] { $activity }, { $started_at } पासून, { $distance }.
    [start-distance-no-source-part-removed] { $activity }, { $started_at } पासून, { $distance }, काही भाग काढून टाकला.
    [start-distance-logged-intact] { $activity }, { $started_at } पासून, { $distance }, तुम्ही स्वतः जोडले.
    [start-distance-logged-part-removed] { $activity }, { $started_at } पासून, { $distance }, तुम्ही स्वतः जोडले, काही भाग काढून टाकला.
    [start-distance-recorded-intact] { $activity }, { $started_at } पासून, { $distance }, { $source_names } कडून.
    [start-distance-recorded-part-removed] { $activity }, { $started_at } पासून, { $distance }, { $source_names } कडून, काही भाग काढून टाकला.
    [range-no-distance-no-source-intact] { $activity }, { $started_at } ते { $ended_at }.
    [range-no-distance-no-source-part-removed] { $activity }, { $started_at } ते { $ended_at }, काही भाग काढून टाकला.
    [range-no-distance-logged-intact] { $activity }, { $started_at } ते { $ended_at }, तुम्ही स्वतः जोडले.
    [range-no-distance-logged-part-removed] { $activity }, { $started_at } ते { $ended_at }, तुम्ही स्वतः जोडले, काही भाग काढून टाकला.
    [range-no-distance-recorded-intact] { $activity }, { $started_at } ते { $ended_at }, { $source_names } कडून.
    [range-no-distance-recorded-part-removed] { $activity }, { $started_at } ते { $ended_at }, { $source_names } कडून, काही भाग काढून टाकला.
    [range-distance-no-source-intact] { $activity }, { $started_at } ते { $ended_at }, { $distance }.
    [range-distance-no-source-part-removed] { $activity }, { $started_at } ते { $ended_at }, { $distance }, काही भाग काढून टाकला.
    [range-distance-logged-intact] { $activity }, { $started_at } ते { $ended_at }, { $distance }, तुम्ही स्वतः जोडले.
    [range-distance-logged-part-removed] { $activity }, { $started_at } ते { $ended_at }, { $distance }, तुम्ही स्वतः जोडले, काही भाग काढून टाकला.
    [range-distance-recorded-intact] { $activity }, { $started_at } ते { $ended_at }, { $distance }, { $source_names } कडून.
    [range-distance-recorded-part-removed] { $activity }, { $started_at } ते { $ended_at }, { $distance }, { $source_names } कडून, काही भाग काढून टाकला.
}

journal.window.home.body.time.with.day = { $day }{ $slot1 }रोजी{ $slot2 }{ $time }

journal.window.home.briefing.expected.time = कालच्या दिवसाचे वर्णन साधारणपणे सकाळी 10 वाजेपर्यंत लिहिले जाते.

journal.window.home.briefing.late.hour.count = { $quantity ->
    [one] याला { $hours } ता उशीर झाला आहे.
   *[other] याला { $hours } ता उशीर झाला आहे.
}

journal.window.home.briefing.written.timestamp = लिहिल्याची वेळ: { $written_at }

journal.window.home.button.label.show.all = सर्व दाखवा →

journal.window.home.button.label.try.again = पुन्हा प्रयत्न करा

journal.window.home.connections.events.count = { $quantity ->
    [one] 1 इव्हेंट
   *[other] { $count } इव्हेंट
}

journal.window.home.connections.evidence.transcription = "{ $label }" असे ट्रान्सक्राइब केले

journal.window.home.connections.horizon.day = एकाच ठिकाणच्या वेळेवरून जोडलेले संबंध फक्त { $day } पर्यंतचे आहेत.

journal.window.home.connections.horizon.earlier.days = { $quantity ->
    [one] त्याआधीचा 1 दिवस अजून तुमच्या जर्नलमध्ये आहे; त्याचे संबंध अजून तयार झालेले नाहीत.
   *[other] त्याआधीचे { $earlier_days } दिवस अजून तुमच्या जर्नलमध्ये आहेत; त्यांचे संबंध अजून तयार झालेले नाहीत.
}

journal.window.home.connections.mentions.count = { $quantity ->
    [one] तुमच्या जर्नलमध्ये 1 नावाचा उल्लेख आहे
   *[other] तुमच्या जर्नलमध्ये { $count } नावांचा उल्लेख आहे
}

journal.window.home.connections.moments.count = { $quantity ->
    [one] 1 क्षण
   *[other] { $count } क्षण
}

journal.window.home.connections.moments.recent.count = { $quantity ->
    [one] 1 क्षण · सर्वात अलीकडचा: { $day }
   *[other] { $count } क्षण · सर्वात अलीकडचा: { $day }
}

journal.window.home.device.last.added.day = { $quantity ->
    [one] { $name } वरील solstone ॲपने शेवटचे { $count } दिवसापूर्वी तुमच्या जर्नलमध्ये जोडले.
   *[other] { $name } वरील solstone ॲपने शेवटचे { $count } दिवसांपूर्वी तुमच्या जर्नलमध्ये जोडले.
}

journal.window.home.device.last.added.hour = { $quantity ->
    [one] { $name } वरील solstone ॲपने शेवटचे { $count } तासापूर्वी तुमच्या जर्नलमध्ये जोडले.
   *[other] { $name } वरील solstone ॲपने शेवटचे { $count } तासांपूर्वी तुमच्या जर्नलमध्ये जोडले.
}

journal.window.home.device.last.added.minute = { $quantity ->
    [one] { $name } वरील solstone ॲपने शेवटचे { $count } मिनिटापूर्वी तुमच्या जर्नलमध्ये जोडले.
   *[other] { $name } वरील solstone ॲपने शेवटचे { $count } मिनिटांपूर्वी तुमच्या जर्नलमध्ये जोडले.
}

journal.window.home.device.last.added.month = { $quantity ->
    [one] { $name } वरील solstone ॲपने शेवटचे { $count } महिन्यापूर्वी तुमच्या जर्नलमध्ये जोडले.
   *[other] { $name } वरील solstone ॲपने शेवटचे { $count } महिन्यांपूर्वी तुमच्या जर्नलमध्ये जोडले.
}

journal.window.home.device.last.added.second = { $quantity ->
    [one] { $name } वरील solstone ॲपने शेवटचे { $count } सेकंदापूर्वी तुमच्या जर्नलमध्ये जोडले.
   *[other] { $name } वरील solstone ॲपने शेवटचे { $count } सेकंदांपूर्वी तुमच्या जर्नलमध्ये जोडले.
}

journal.window.home.device.last.added.week = { $quantity ->
    [one] { $name } वरील solstone ॲपने शेवटचे { $count } आठवड्यापूर्वी तुमच्या जर्नलमध्ये जोडले.
   *[other] { $name } वरील solstone ॲपने शेवटचे { $count } आठवड्यांपूर्वी तुमच्या जर्नलमध्ये जोडले.
}

journal.window.home.device.paired = { $slot1 }{ $name }{ $slot2 }वरील solstone ॲप पेअर केले आहे.

journal.window.home.device.paired.awaiting = { $slot1 }{ $name }{ $slot2 }वरील solstone ॲप पेअर केले आहे. तुम्ही ॲपसोबत जे शेअर करता ते सुमारे दर 5 मिनिटांनी तुमच्या जर्नलमध्ये येते.

journal.window.home.disclosure.label.what.this.summary.covers = या सारांशात काय समाविष्ट आहे

journal.window.home.download.speech.progress = स्पीच मॉडेल डाउनलोड होत आहे · { $total_gb } GB पैकी { $downloaded_gb } GB

journal.window.home.download.thinking.progress = लोकल मॉडेल डाउनलोड होत आहे · { $total_gb } GB पैकी { $downloaded_gb } GB

journal.window.home.first.segment.arrived = { $slot1 }{ $time } पासूनचा तुमचा पहिला भाग पोहोचला आहे.

journal.window.home.first.segment.pending = { $slot1 }{ $time } पासूनचा तुमचा पहिला भाग पोहोचला आहे. विचारप्रक्रियेचे राहिलेले काम अजून पूर्ण झालेले नाही.

journal.window.home.first.segment.read = { $slot1 }{ $time } पासूनचा तुमचा पहिला भाग पोहोचला आहे आणि विचारप्रक्रियेने तो वाचला आहे.

journal.window.home.health.age.just.now = आत्ताच

journal.window.home.health.attention.count = { $quantity ->
    [one] 1 गोष्टीकडे लक्ष देण्याची गरज आहे
   *[other] { $count } गोष्टींकडे लक्ष देण्याची गरज आहे
}

journal.window.home.health.awaiting.first.headline = तुमच्या एका डिव्हाइसवरील solstone ॲपने अजून तुमच्या जर्नलमध्ये काहीही जोडलेले नाही.

journal.window.home.health.backlog.day.needs.help = जर्नलमधील एका दिवसाला मदतीची गरज आहे.

journal.window.home.health.device.age = { $device } ({ $age })

journal.window.home.health.device.setup = एक सेट अप करा →

journal.window.home.health.device.sources = { $device } ({ $sources })

journal.window.home.health.devices.view = डिव्हाइस पहा →

journal.window.home.health.empty.registry.headline = कोणत्याही डिव्हाइसवर अजून solstone ॲप सुरू नाही. तुमचे जर्नल सुरू करण्यासाठी एक सेट अप करा.

journal.window.home.health.no.eligible.headline = तुमच्या कोणत्याही डिव्हाइसवर सध्या जर्नलमध्ये जोडण्यासाठी solstone ॲप सेट अप केलेले नाही.

journal.window.home.health.not.yet.active.headline = solstone ॲप तुमच्या जर्नलमध्ये जोडत आहे.

journal.window.home.health.quiet.devices = { $quantity ->
    [one] { $count } डिव्हाइसने अलीकडे तुमच्या जर्नलमध्ये काही जोडलेले नाही: { $devices }.
   *[other] { $count } डिव्हाइसनी अलीकडे तुमच्या जर्नलमध्ये काही जोडलेले नाही: { $devices }.
}

journal.window.home.health.quiet.elapsed.day = { $quantity ->
    [one] { $device } ने { $count } दिवसापासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
   *[other] { $device } ने { $count } दिवसांपासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
}

journal.window.home.health.quiet.elapsed.hour = { $quantity ->
    [one] { $device } ने { $count } तासापासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
   *[other] { $device } ने { $count } तासांपासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
}

journal.window.home.health.quiet.elapsed.just.now = { $device } ने आत्ताच तुमच्या जर्नलमध्ये शेवटचे जोडले.

journal.window.home.health.quiet.elapsed.minute = { $quantity ->
    [one] { $device } ने { $count } मिनिटापासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
   *[other] { $device } ने { $count } मिनिटांपासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
}

journal.window.home.health.quiet.elapsed.month = { $quantity ->
    [one] { $device } ने { $count } महिन्यापासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
   *[other] { $device } ने { $count } महिन्यांपासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
}

journal.window.home.health.quiet.elapsed.second = { $quantity ->
    [one] { $device } ने { $count } सेकंदापासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
   *[other] { $device } ने { $count } सेकंदांपासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
}

journal.window.home.health.quiet.elapsed.week = { $quantity ->
    [one] { $device } ने { $count } आठवड्यापासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
   *[other] { $device } ने { $count } आठवड्यांपासून तुमच्या जर्नलमध्ये काही जोडलेले नाही.
}

journal.window.home.health.quiet.one.unknown = { $device }{ $slot1 }ने अलीकडे तुमच्या जर्नलमध्ये काही जोडलेले नाही.

journal.window.home.health.ready = सर्वकाही व्यवस्थित सुरू आहे

journal.window.home.health.residue.headline = सध्या कशाकडेही लक्ष देण्याची गरज नाही.

journal.window.home.health.unavailable.headline = तुमच्या डिव्हाइसची स्थिती सध्या स्पष्ट नाही.

journal.window.home.health.unnamed.idle.issue = तुमच्या एका डिव्हाइसवरील solstone ॲपने अलीकडे तुमच्या जर्नलमध्ये काही जोडलेले नाही.

journal.window.home.health.upload.devices = { $quantity ->
    [one] तुमचे जर्नल { $devices } कडून आलेले अपलोड स्वीकारू शकले नाही.
   *[other] तुमचे जर्नल { $count } डिव्हाइसकडून आलेले अपलोड स्वीकारू शकले नाही: { $devices }.
}

journal.window.home.held.activity.safety.check = सुरक्षा तपासणीसाठी ॲक्टिव्हिटी प्रोसेसिंग रोखून ठेवले आहे.

journal.window.home.held.all.safety.check = सुरक्षा तपासणीसाठी रांगेतील सर्व काम रोखून ठेवले आहे.

journal.window.home.held.daily.safety.check = सुरक्षा तपासणीसाठी दैनंदिन प्रोसेसिंग रोखून ठेवले आहे.

journal.window.home.held.flush.safety.check = सुरक्षा तपासणीसाठी ॲक्टिव्हिटी पूर्ण करणे रोखून ठेवले आहे.

journal.window.home.held.queued.safety.check = सुरक्षा तपासणीसाठी रांगेतील प्रोसेसिंग रोखून ठेवले आहे.

journal.window.home.held.search.safety.check = सुरक्षा तपासणीसाठी शोध अपडेट रोखून ठेवले आहेत.

journal.window.home.held.segment.safety.check = सुरक्षा तपासणीसाठी भाग प्रोसेसिंग रोखून ठेवले आहे.

journal.window.home.held.weekly.safety.check = सुरक्षा तपासणीसाठी आठवड्याचे सिंहावलोकन रोखून ठेवले आहे.

journal.window.home.integrity.incomplete.days = { $quantity ->
    [one] { $total } दिवसापैकी { $checked } तपासल्यावर अखंडता तपासणी थांबली.
   *[other] { $total } दिवसांपैकी { $checked } तपासल्यावर अखंडता तपासणी थांबली.
}

journal.window.home.integrity.incomplete.unreadable = { $quantity ->
    [one] अखंडता तपासणीदरम्यान 1 दिवस वाचता आला नाही.
   *[other] अखंडता तपासणीदरम्यान { $count } दिवस वाचता आले नाहीत.
}

journal.window.home.integrity.issue.checksum.mismatch = { $quantity ->
    [one] डिस्कवरील 1 मूळ फाइल बदलली आहे.
   *[other] डिस्कवरील { $count } मूळ फाइल बदलल्या आहेत.
}

journal.window.home.integrity.issue.damaged.core = { $quantity ->
    [one] जर्नलची 1 नोंद फाइल वाचता आली नाही.
   *[other] जर्नलच्या { $count } नोंद फाइल वाचता आल्या नाहीत.
}

journal.window.home.integrity.issue.damaged.transcript = { $quantity ->
    [one] सेव्ह केलेल्या 1 ट्रान्सक्रिप्ट किंवा लॉग फाइलमध्ये खराब ओळी आहेत.
   *[other] सेव्ह केलेल्या { $count } ट्रान्सक्रिप्ट किंवा लॉग फाइलमध्ये खराब ओळी आहेत.
}

journal.window.home.integrity.issue.heal.recurrence = या आठवड्यात तुमच्या जर्नलला एकापेक्षा जास्त वेळा स्वतःची दुरुस्ती करावी लागली आहे.

journal.window.home.integrity.issue.low.disk = तुमचे जर्नल असलेल्या ठिकाणी जागा कमी होत आहे.

journal.window.home.integrity.issue.missing.original = { $quantity ->
    [one] हटवण्याची नोंद नसलेली 1 मूळ फाइल या भागातून गहाळ आहे.
   *[other] हटवण्याची नोंद नसलेल्या मूळ फाइल { $count } भागांमधून गहाळ आहेत.
}

journal.window.home.integrity.issue.quarantined.ingest = { $quantity ->
    [one] आलेली 1 फाइल बाजूला ठेवली आहे.
   *[other] आलेल्या { $count } फाइल बाजूला ठेवल्या आहेत.
}

journal.window.home.integrity.issue.search = शोध अपडेट पूर्ण करता आले नाही.

journal.window.home.integrity.issue.search.check.overdue = दैनिक शोध तपासणी अलीकडे पूर्ण झालेली नाही.

journal.window.home.integrity.issue.search.edges.failed = शोधासाठी संबंध अपडेट करता आले नाहीत.

journal.window.home.integrity.issue.search.newer.generation = अपडेट होण्यासाठी शोधाला जर्नलच्या नवीन आवृत्तीची गरज आहे.

journal.window.home.integrity.issue.search.prune.guarded = काढून टाकलेल्या दिवसांच्या नोंदी अजूनही शोधात आहेत.

journal.window.home.integrity.issue.search.repeated.rebuild = या आठवड्यात शोधाला एकापेक्षा जास्त वेळा पुन्हा तयार व्हावे लागले आहे.

journal.window.home.integrity.issue.zero.byte = { $quantity ->
    [one] डिस्कवरील 1 मूळ फाइल रिकामी आहे.
   *[other] डिस्कवरील { $count } मूळ फाइल रिकाम्या आहेत.
}

journal.window.home.integrity.not.checked.yet = अजून कोणतीही अखंडता तपासणी झालेली नाही.

journal.window.home.integrity.unavailable = शेवटची अखंडता तपासणी वाचता आली नाही.

journal.window.home.languages.pilot.hosted.unavailable.action = विचारप्रक्रिया उघडा

journal.window.home.languages.pilot.hosted.unavailable.body = तुमच्या जर्नलच्या कॉम्प्युटरवर { $language } ची लोकल प्रायोगिक आवृत्ती उपलब्ध आहे. { $language } वर सेट केलेला ऑडिओ तुमच्या जर्नलमध्येच प्रतीक्षेत राहतो आणि बाहेर पाठवला जात नाही. ही लोकल प्रायोगिक आवृत्ती वापरून पाहण्यासाठी विचारप्रक्रियेमध्ये ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर बदला.

journal.window.home.languages.pilot.hosted.unavailable.heading = { $language } स्पीच गोपनीय प्रोसेसिंगवर उपलब्ध नाही

journal.window.home.languages.pilot.hosted.unavailable.tell = तुमच्यासाठी काय काम करते आणि काय नाही हे आम्हाला जाणून घ्यायला आवडेल. सपोर्टमधील "अहवाल तयार करा" वापरून कधीही कळवा.

journal.window.home.languages.pilot.local.action = ट्रान्सक्रिप्शन सेटिंग्ज उघडा

journal.window.home.languages.pilot.local.body.model.only = तुमच्या जर्नलच्या कॉम्प्युटरवर { $language } स्पीच ट्रान्सक्रिप्शन लोकल प्रायोगिक आवृत्ती म्हणून आता वापरून पाहता येईल. ते अजून इंस्टॉल केलेले नसेल आणि आपोआप डाउनलोडला अनुमती असेल, तर { $language } वर सेट केलेल्या प्रतीक्षेतील किंवा नवीन रेकॉर्डिंगसाठी तुमचा कॉम्प्युटर सुमारे { $model_size } स्पीच मॉडेल फाइल आणि लोकल स्पीच हेल्पर डाउनलोड करतो. गोपनीय प्रोसेसिंग { $language } ट्रान्सक्राइब करत नाही.

journal.window.home.languages.pilot.local.body.no.estimate = तुमच्या जर्नलच्या कॉम्प्युटरवर { $language } स्पीच ट्रान्सक्रिप्शन लोकल प्रायोगिक आवृत्ती म्हणून आता वापरून पाहता येईल. तुमच्या जर्नलच्या कॉम्प्युटरला स्पीच फाइल डाउनलोड करण्याची गरज आहे का ते ट्रान्सक्रिप्शन सेटिंग्जमध्ये पहा. गोपनीय प्रोसेसिंग { $language } ट्रान्सक्राइब करत नाही.

journal.window.home.languages.pilot.local.body.total = तुमच्या जर्नलच्या कॉम्प्युटरवर { $language } स्पीच ट्रान्सक्रिप्शन लोकल प्रायोगिक आवृत्ती म्हणून आता वापरून पाहता येईल. ते अजून इंस्टॉल केलेले नसेल आणि आपोआप डाउनलोडला अनुमती असेल, तर { $language } वर सेट केलेल्या प्रतीक्षेतील किंवा नवीन रेकॉर्डिंगसाठी तुमचा कॉम्प्युटर सुमारे { $total_size } स्पीच फाइल डाउनलोड करतो. गोपनीय प्रोसेसिंग { $language } ट्रान्सक्राइब करत नाही.

journal.window.home.languages.pilot.local.body.zero.extra = तुमच्या जर्नलच्या कॉम्प्युटरवर { $language } स्पीच ट्रान्सक्रिप्शन लोकल प्रायोगिक आवृत्ती म्हणून आता वापरून पाहता येईल. कोणताही अतिरिक्त डाउनलोड न करता { $language } आधीच तिथे असलेल्या स्पीच फाइल वापरते. गोपनीय प्रोसेसिंग { $language } ट्रान्सक्राइब करत नाही.

journal.window.home.languages.pilot.local.heading = { $language } स्पीच तुमच्या जर्नलच्या कॉम्प्युटरवर वापरून पाहण्यासाठी तयार आहे

journal.window.home.languages.pilot.local.tell = तुमच्यासाठी काय काम करते आणि काय नाही हे आम्हाला जाणून घ्यायला आवडेल. सपोर्टमधील "अहवाल तयार करा" वापरून कधीही कळवा.

journal.window.home.languages.unsupported.body = आम्हाला { $language } ची काळजी आहे आणि त्याला पूर्ण सपोर्ट देण्यासाठी आम्ही काम करत आहोत. येथील बटणे आणि मेनू तुमच्या जर्नलच्या भाषा सेटिंगनुसार बदलत नाहीत; तुम्ही journal ॲपमधून किंवा linux वर "solstone journal open" चालवून हा व्ह्यू उघडता तेव्हा ते तुमच्या कॉम्प्युटरच्या भाषेनुसार असतात. { $language } बोलणे मजकुरात बदलणे अजून तयार नाही, त्यामुळे त्याची ट्रान्सक्रिप्ट वाचता येणार नाहीत.

journal.window.home.languages.unsupported.heading = solstone आता { $language } भाषेतही उपलब्ध आहे

journal.window.home.languages.unsupported.tell = तुमच्यासाठी काय काम करते आणि काय नाही हे आम्हाला जाणून घ्यायला आवडेल. सपोर्टमधील "अहवाल तयार करा" वापरून कधीही कळवा.

journal.window.home.languages.waits.body = आम्हाला { $language } ची काळजी आहे आणि त्याला पूर्ण सपोर्ट देण्यासाठी आम्ही काम करत आहोत. येथील बटणे आणि मेनू तुमच्या जर्नलच्या भाषा सेटिंगनुसार बदलत नाहीत; तुम्ही journal ॲपमधून किंवा linux वर "solstone journal open" चालवून हा व्ह्यू उघडता तेव्हा ते तुमच्या कॉम्प्युटरच्या भाषेनुसार असतात. { $language } बोलणे मजकुरात बदलणे अजून तयार नाही, त्यामुळे नवीन ऑडिओ रेकॉर्डिंग तुमच्या जर्नलमध्ये प्रतीक्षेत राहतात. ते तुमच्या जर्नलसाठी तयार झाल्यावर ती आपोआप ट्रान्सक्राइब होतात.

journal.window.home.link.label.all.connections = सर्व संबंध →

journal.window.home.link.label.cancel.on.the.thinking.page = विचारप्रक्रिया पेजवर रद्द करा →

journal.window.home.link.label.check.journal.status = जर्नलची स्थिती तपासा →

journal.window.home.link.label.check.system.health = सिस्टमची स्थिती तपासा →

journal.window.home.link.label.health = सिस्टमची स्थिती →

journal.window.home.link.label.name.voices.in.speakers = वक्ते पेजवर आवाजांना नावे द्या →

journal.window.home.link.label.other.agents.and.pairing.codes = इतर एजंट आणि पेअरिंग कोड →

journal.window.home.link.label.pair.a.device = डिव्हाइस पेअर करा →

journal.window.home.link.label.try.again.on.the.thinking.page = विचारप्रक्रिया पेजवर पुन्हा प्रयत्न करा →

journal.window.home.narrative.coverage.batch.counts = { $segment_quantity ->
    [one] या अपडेटमधील { $batch_segments } पैकी { $processed_segments } नोंद आणि { $batch_activities } पैकी { $processed_activities } { $activity_quantity ->
        [one] ॲक्टिव्हिटी
       *[other] ॲक्टिव्हिटी
    } यात समाविष्ट आहे.
   *[other] या अपडेटमधील { $batch_segments } पैकी { $processed_segments } नोंदी आणि { $batch_activities } पैकी { $processed_activities } { $activity_quantity ->
        [one] ॲक्टिव्हिटी
       *[other] ॲक्टिव्हिटी
    } यात समाविष्ट आहेत.
}

journal.window.home.narrative.coverage.clock = त्या कधी घडल्या याची नव्हे, तर तुमच्या जर्नलने त्या कधी प्रोसेस केल्या याची ही वेळ आहे.

journal.window.home.narrative.coverage.day = { $activity_quantity ->
    [one] आजच्या { $count } ॲक्टिव्हिटीवरून लिहिले आहे.
   *[other] आजच्या { $count } ॲक्टिव्हिटीवरून लिहिले आहे.
}

journal.window.home.narrative.coverage.day.since = { $activity_quantity ->
    [one] आजच्या { $count } ॲक्टिव्हिटीवरून आणि { $start_time } पासून तुमच्या जर्नलने जे प्रोसेस केले त्यावरून लिहिले आहे.
   *[other] आजच्या { $count } ॲक्टिव्हिटीवरून आणि { $start_time } पासून तुमच्या जर्नलने जे प्रोसेस केले त्यावरून लिहिले आहे.
}

journal.window.home.narrative.coverage.overlap = नोंदी एकमेकींशी ओव्हरलॅप होऊ शकतात; हा संपूर्ण दिवसाचा सारांश नाही.

journal.window.home.narrative.coverage.started = { $start_time } पासून प्रोसेस केलेल्या नोंदी यात समाविष्ट आहेत.

journal.window.home.narrative.updated.timestamp = अपडेट केले: { $updated_at }

journal.window.home.needs.device.one = { $name }{ $slot1 }तुमच्या जर्नलपर्यंत पोहोचत नाही आहे.

journal.window.home.needs.devices.named = { $quantity ->
    [one] { $count } डिव्हाइस तुमच्या जर्नलपर्यंत पोहोचत नाही आहे: { $names }.
   *[other] { $count } डिव्हाइस तुमच्या जर्नलपर्यंत पोहोचत नाहीत: { $names }.
}

journal.window.home.needs.devices.unnamed = { $quantity ->
    [one] { $count } डिव्हाइस तुमच्या जर्नलपर्यंत पोहोचत नाही आहे.
   *[other] { $count } डिव्हाइस तुमच्या जर्नलपर्यंत पोहोचत नाहीत.
}

journal.window.home.needs.devices.unnamed.count = { $quantity ->
    [one] नाव नसलेले { $count } डिव्हाइस
   *[other] नाव नसलेली { $count } डिव्हाइस
}

journal.window.home.needs.sources.failing = तुमच्या एका डिव्हाइसवरील solstone ॲपला{ $slot1 }{ $sources }{ $slot2 }तुमच्या जर्नलमध्ये जोडताना अडचण येत आहे.

journal.window.home.needs.voice.candidate.ready = तुमच्या जर्नलला कदाचित तुमचा आवाज सापडला आहे. काही नमुने ऐकून तो तुमचा आहे का ते सांगा.

journal.window.home.needs.voice.damaged = तुमचा सेव्ह केलेला आवाज वाचता येत नाही. वक्ते पेजवरून तो काढून टाका, मग पुन्हा शिकवा.

journal.window.home.needs.voice.declined.template = तुमचा आवाज अजून सेट अप केलेला नाही. तुमचे जर्नल{ $slot1 }{ $date } नंतर पुन्हा पाहते, किंवा तुम्ही तो आत्ता शिकवू शकता.

journal.window.home.needs.voice.needs.more.audio = तुमचा आवाज अजून सेट अप केलेला नाही. तुमचे जर्नल दररोज तो शोधते, किंवा तुम्ही तो आत्ता शिकवू शकता.

journal.window.home.needs.voice.next.look.date = { $weekday },{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.home.needs.voice.too.short.or.mixed = तुमचा आवाज अजून सेट अप केलेला नाही. आत्तापर्यंत तुमची विधाने बहुतेक छोटी किंवा इतर आवाजांशी मिसळलेली आहेत, त्यामुळे आवाज शिकवल्यास सर्वात जास्त मदत होते.

journal.window.home.needs.voice.unusable = उपलब्ध असलेल्या माहितीवरून तुमचा आवाज सेट अप करता येत नाही. तो वक्ते पेजवर शिकवा.

journal.window.home.night.briefing.not.written = कालच्या दिवसाचे वर्णन लिहिले गेले नाही.

journal.window.home.night.gap.additional = { $quantity ->
    [one] …आणि आणखी { $count } पूर्ण झाले नाही.
   *[other] …आणि आणखी { $count } पूर्ण झाली नाहीत.
}

journal.window.home.night.gap.runs.failed = { $quantity ->
    [one] { $label } ची फेरी पूर्ण झाली नाही.
   *[other] { $label } च्या { $count } फेऱ्या पूर्ण झाल्या नाहीत.
}

journal.window.home.night.gap.runs.failed.briefing = { $quantity ->
    [one] दिवसाच्या गोषवाऱ्याची फेरी पूर्ण झाली नाही.
   *[other] दिवसाच्या गोषवाऱ्याच्या { $count } फेऱ्या पूर्ण झाल्या नाहीत.
}

journal.window.home.night.gap.runs.failed.documents = { $quantity ->
    [one] दस्तऐवजांची फेरी पूर्ण झाली नाही.
   *[other] दस्तऐवजांच्या { $count } फेऱ्या पूर्ण झाल्या नाहीत.
}

journal.window.home.night.gap.runs.lost = { $quantity ->
    [one] { $label } ची फेरी सुरू करता आली नाही.
   *[other] { $label } च्या { $count } फेऱ्या सुरू करता आल्या नाहीत.
}

journal.window.home.night.gap.runs.lost.briefing = { $quantity ->
    [one] दिवसाच्या गोषवाऱ्याची फेरी सुरू करता आली नाही.
   *[other] दिवसाच्या गोषवाऱ्याच्या { $count } फेऱ्या सुरू करता आल्या नाहीत.
}

journal.window.home.night.gap.runs.lost.documents = { $quantity ->
    [one] दस्तऐवजांची फेरी सुरू करता आली नाही.
   *[other] दस्तऐवजांच्या { $count } फेऱ्या सुरू करता आल्या नाहीत.
}

journal.window.home.night.notes.not.written = कालच्या सर्व नोट्स लिहिल्या गेल्या नाहीत.

journal.window.home.night.processing.did.not.finish = रात्रीचे काही प्रोसेसिंग पूर्ण झाले नाही.

journal.window.home.night.review.did.not.finish = रात्रीचा आढावा पूर्ण झाला नाही.

journal.window.home.night.status.unavailable = कालची प्रोसेसिंग स्थिती उपलब्ध नाही.

journal.window.home.night.work.did.not.finish = रात्रीचे काही काम पूर्ण झाले नाही.

journal.window.home.originals.back.today = आजकडे परत जा

journal.window.home.originals.bulk.limit = एका वेळी जास्तीत जास्त { $selection_limit } आयटम निवडा. काहीही हटवले गेले नाही.

journal.window.home.originals.bulk.selection.count = { $quantity ->
    [one] 1 निवडला
   *[other] { $selected_count } निवडले
}

journal.window.home.originals.bulk.selection.over.cap = { $selected_count } निवडले. एका कृतीत जास्तीत जास्त { $selection_limit } येतात.

journal.window.home.originals.card.items.total = { $quantity ->
    [one] { $total_count } आयटम प्रतीक्षेत
   *[other] { $total_count } आयटम प्रतीक्षेत
}

journal.window.home.originals.card.page.total = { $quantity ->
    [one] या पानावर: 1 मूळ फाइल · { $size }
   *[other] या पानावर: { $original_count } मूळ फाइल · { $size }
}

journal.window.home.originals.confirm.bulk.delete.first = यामुळे { $original_count } मूळ फाइल हटवल्या जातात.

journal.window.home.originals.confirm.bulk.delete.third = त्यांच्यासोबत इतर काहीही जात नाही.

journal.window.home.originals.confirm.bulk.trash.third = त्या ट्रॅशमध्ये राहतात, मग ट्रॅश त्या मिटवतो आणि त्यांची जागा परत मिळते.

journal.window.home.originals.confirm.bulk.trash.until.erase.first = यामुळे { $original_count } मूळ फाइल ट्रॅशमध्ये जातात.

journal.window.home.originals.confirm.bulk.trash.until.erase.fourth = तोपर्यंत तुम्ही त्या परत मिळवू शकता.

journal.window.home.originals.confirm.bulk.trash.until.erase.third = { $days_quantity ->
    [one] ट्रॅश त्यांना 1 दिवसानंतर मिटवतो आणि तेव्हा त्यांची जागा परत मिळते.
   *[other] ट्रॅश त्यांना { $retention_days } दिवसांनंतर मिटवतो आणि तेव्हा त्यांची जागा परत मिळते.
}

journal.window.home.originals.confirm.delete.action = { $quantity ->
    [one] ती हटवा
   *[other] त्या हटवा
}

journal.window.home.originals.confirm.delete.default.stream.first = { $quantity ->
    [one] यामुळे { $date_and_time } ची 1 मूळ फाइल हटवली जाते.
   *[other] यामुळे { $date_and_time } च्या { $original_count } मूळ फाइल हटवल्या जातात.
}

journal.window.home.originals.confirm.delete.heading = { $quantity ->
    [one] ही मूळ फाइल हटवायची का?
   *[other] या मूळ फाइल हटवायच्या का?
}

journal.window.home.originals.confirm.delete.named.stream.first = { $quantity ->
    [one] यामुळे { $date_and_time } · { $stream_name } ची 1 मूळ फाइल हटवली जाते.
   *[other] यामुळे { $date_and_time } · { $stream_name } च्या { $original_count } मूळ फाइल हटवल्या जातात.
}

journal.window.home.originals.confirm.delete.named.stream.fourth = हे पूर्ववत करता येत नाही.

journal.window.home.originals.confirm.delete.named.stream.second = तुमच्या बॅकअपमध्ये एक कॉपी आहे, जी इथून तपासता येत नाही.

journal.window.home.originals.confirm.delete.named.stream.third = { $quantity ->
    [one] तिच्यासोबत इतर काहीही जात नाही.
   *[other] त्यांच्यासोबत इतर काहीही जात नाही.
}

journal.window.home.originals.confirm.mixed.delete.first = { $quantity ->
    [one] जी हटवली जाते तिची कॉपी तुमच्या बॅकअपने तुमच्या डिव्हाइसबाहेर केली होती.
   *[other] ज्या हटवल्या जातात त्यांच्या कॉपी तुमच्या बॅकअपने तुमच्या डिव्हाइसबाहेर केल्या होत्या.
}

journal.window.home.originals.confirm.mixed.delete.third = { $quantity ->
    [one] ती हटवल्यावर पूर्ववत करता येत नाही.
   *[other] त्या हटवल्यावर पूर्ववत करता येत नाहीत.
}

journal.window.home.originals.confirm.mixed.summary = यामुळे यातील { $deleted_count } मूळ फाइल हटवल्या जातात आणि { $trashed_count } ट्रॅशमध्ये जातात. त्यांच्यासोबत इतर काहीही जात नाही.

journal.window.home.originals.confirm.mixed.trash.first = { $quantity ->
    [one] जी ट्रॅशमध्ये जाते ती तिथे राहते, मग ट्रॅश तिला मिटवतो आणि तिची जागा परत मिळते.
   *[other] ज्या ट्रॅशमध्ये जातात त्या तिथे राहतात, मग ट्रॅश त्यांना मिटवतो आणि त्यांची जागा परत मिळते.
}

journal.window.home.originals.confirm.mixed.trash.until.erase.first = { $quantity ->
    [one] जी ट्रॅशमध्ये जाते ती { $days_quantity ->
        [one] 1 दिवसानंतर
       *[other] { $retention_days } दिवसांनंतर
    } मिटवली जाते आणि तेव्हा तिची जागा परत मिळते.
   *[other] ज्या ट्रॅशमध्ये जातात त्या { $days_quantity ->
        [one] 1 दिवसानंतर
       *[other] { $retention_days } दिवसांनंतर
    } मिटवल्या जातात आणि तेव्हा त्यांची जागा परत मिळते.
}

journal.window.home.originals.confirm.trash.named.stream.third = { $quantity ->
    [one] ती ट्रॅशमध्ये राहते, मग ट्रॅश तिला मिटवतो आणि तिची जागा परत मिळते.
   *[other] त्या ट्रॅशमध्ये राहतात, मग ट्रॅश त्यांना मिटवतो आणि त्यांची जागा परत मिळते.
}

journal.window.home.originals.confirm.trash.until.erase.default.stream.first = { $quantity ->
    [one] यामुळे { $date_and_time } ची 1 मूळ फाइल ट्रॅशमध्ये जाते.
   *[other] यामुळे { $date_and_time } च्या { $original_count } मूळ फाइल ट्रॅशमध्ये जातात.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.first = { $quantity ->
    [one] यामुळे { $date_and_time } · { $stream_name } ची 1 मूळ फाइल ट्रॅशमध्ये जाते.
   *[other] यामुळे { $date_and_time } · { $stream_name } च्या { $original_count } मूळ फाइल ट्रॅशमध्ये जातात.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth = { $quantity ->
    [one] तोपर्यंत तुम्ही ती परत मिळवू शकता.
   *[other] तोपर्यंत तुम्ही त्या परत मिळवू शकता.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.third = { $quantity ->
    [one] ट्रॅश तिला { $days_quantity ->
        [one] 1 दिवसानंतर
       *[other] { $retention_days } दिवसांनंतर
    } मिटवतो आणि तेव्हा तिची जागा परत मिळते.
   *[other] ट्रॅश त्यांना { $days_quantity ->
        [one] 1 दिवसानंतर
       *[other] { $retention_days } दिवसांनंतर
    } मिटवतो आणि तेव्हा त्यांची जागा परत मिळते.
}

journal.window.home.originals.copy.bulk.clear = निवड साफ करा

journal.window.home.originals.copy.bulk.delete = निवडलेल्या हटवा

journal.window.home.originals.copy.bulk.keep = निवडलेल्या ठेवा

journal.window.home.originals.copy.bulk.select.all = हे पान निवडा

journal.window.home.originals.copy.card.empty = तुमच्यासाठी काहीही बाकी नाही.

journal.window.home.originals.copy.card.loading = मूळ फाइल लोड होत आहेत…

journal.window.home.originals.copy.card.subhead = हटवण्यासाठी चिन्हांकित केलेला मूळ ऑडिओ आणि व्हिडिओ आणि अर्धवट राहिलेले हटवण्याचे काम. तुम्ही सांगेपर्यंत येथे चिन्हांकित केलेले काहीही हटवले जात नाही.

journal.window.home.originals.copy.card.support = मदतीसाठी सपोर्टशी संपर्क साधा

journal.window.home.originals.copy.card.too.large = या आयटमचा हटवण्याचा तपशील येथे दाखवण्यासाठी खूप मोठा आहे.

journal.window.home.originals.copy.card.unavailable = सूची लोड करता आली नाही.

journal.window.home.originals.copy.confirm.cancel = रद्द करा

journal.window.home.originals.copy.confirm.go.trash = ट्रॅशमध्ये हलवा

journal.window.home.originals.copy.confirm.recover.body = यामुळे मध्येच थांबलेले प्रत्येक हटवण्याचे काम पूर्ण होते. अजून न हटवलेली कोणतीही मूळ फाइल तिच्या भागात परत जाते. बाकीच्या हटवलेल्याच राहतात आणि तुमच्या ठेवण्याच्या कालावधीच्या सेटिंग्जनी चिन्हांकित केलेल्या ट्रॅशमध्ये असतात.

journal.window.home.originals.copy.confirm.recover.go = ती पूर्ण करा

journal.window.home.originals.copy.confirm.recover.heading = थांबलेली हटवण्याची कामे पूर्ण करायची का?

journal.window.home.originals.copy.done.clause.halted = ते तिथेच थांबले.

journal.window.home.originals.copy.done.clause.nothing.deleted = काहीही हटवले गेले नाही.

journal.window.home.originals.copy.done.declined.failed = ते सूचीतून काढता आले नाही, त्यामुळे तसेच राहिले. काहीही हटवले गेले नाही.

journal.window.home.originals.copy.done.declined.gone = तुम्ही निवडलेली फाइल आता सूचीमध्ये नाही. ती कदाचित आधीच हटवली किंवा ठेवली गेली असेल.

journal.window.home.originals.copy.done.declined.gone.some = तुम्ही निवडलेल्या काही फाइल आता सूचीमध्ये नाहीत, त्यामुळे काहीही बदलले नाही. उरलेल्यांमधून पुन्हा निवडा.

journal.window.home.originals.copy.done.declined.unknown = काहीही हटवले गेले नाही. ती अजून सूचीमध्ये आहे का हे स्पष्ट नाही.

journal.window.home.originals.copy.done.kept.offload = सध्या ठेवली आहे. तुमच्या पुढील बॅकअपनंतर ती पुन्हा दिसेल.

journal.window.home.originals.copy.done.kept.policy = सध्या ठेवली आहे. सूचीचा हा भाग पुढच्या वेळी पुन्हा तयार होईल तेव्हा ती परत दिसेल.

journal.window.home.originals.copy.done.open.trash = ट्रॅश उघडा

journal.window.home.originals.copy.done.recover.failed = ती पूर्ण करता आली नाहीत. जे उरले आहे ते अजून तिथेच आहे.

journal.window.home.originals.copy.done.recover.unknown = काय झाले याची खात्री होण्यापूर्वीच पूर्ण करण्याचे काम थांबले. काय पूर्ण झाले हे स्पष्ट नाही.

journal.window.home.originals.copy.done.recovered = थांबलेली हटवण्याची कामे आता पूर्ण झाली आहेत.

journal.window.home.originals.copy.done.recovered.leftover = काही पूर्ण झाली. थांबलेले किमान एक हटवण्याचे काम अजून बाकी आहे.

journal.window.home.originals.copy.done.recovered.none = पूर्ण करण्यासाठी काहीही शिल्लक नव्हते.

journal.window.home.originals.copy.done.unknown = काय झाले याची खात्री होण्यापूर्वीच हटवण्याचे काम थांबले. काय हटवले गेले आणि काय नाही हे स्पष्ट नाही.

journal.window.home.originals.copy.failed.badge = पूर्ण झाले नाही

journal.window.home.originals.copy.failed.body = तुम्ही सुरू केलेले हटवण्याचे काम मध्येच थांबले. ते पूर्ण केल्याने अजून न हटवलेली मूळ फाइल परत येते आणि बाकीच्या हटवलेल्याच राहतात.

journal.window.home.originals.copy.failed.finish = हटवण्याचे काम पूर्ण करा

journal.window.home.originals.copy.operation.completed = हटवणे पूर्ण झाले.

journal.window.home.originals.copy.operation.held = हटवण्याचे काम पूर्णपणे संपलेले नाही.

journal.window.home.originals.copy.operation.record.unavailable = हटवण्याची नोंद उपलब्ध नाही.

journal.window.home.originals.copy.operation.refused = हटवणे सुरू झाले नाही.

journal.window.home.originals.copy.operation.running = हटवण्याचे काम सुरू आहे.

journal.window.home.originals.copy.operation.stop = हटवणे थांबवा

journal.window.home.originals.copy.operation.stop.pending = थांबवण्याची विनंती करत आहे.

journal.window.home.originals.copy.operation.stopping = थांबवण्याची विनंती केली आहे. काम पूर्ण होण्याची वाट पाहत आहे.

journal.window.home.originals.copy.operation.submitting = हटवण्याची विनंती पाठवत आहे.

journal.window.home.originals.copy.operation.unavailable = सध्याचा निकाल तपासता आला नाही.

journal.window.home.originals.copy.operation.unknown = काय हटवले गेले आणि काय नाही हे स्पष्ट नाही.

journal.window.home.originals.copy.page.selection = निवड फक्त या पानापुरती लागू आहे आणि पान बदलल्यावर साफ होते.

journal.window.home.originals.copy.row.delete = मूळ फाइल हटवा

journal.window.home.originals.copy.row.keep = सध्या ठेवा

journal.window.home.originals.group.delete.heading = { $group_name } मधील मूळ फाइल हटवायच्या का?

journal.window.home.originals.group.delete.permanent = { $quantity ->
    [one] 1 मूळ फाइल ({ $size }) ट्रॅशमध्ये न जाता आत्ता हटवली जाते.
   *[other] { $original_count } मूळ फाइल ({ $size }) ट्रॅशमध्ये न जाता आत्ता हटवल्या जातात.
}

journal.window.home.originals.group.delete.rest = मजकूर, नोट्स आणि इतर सर्वकाही तसेच राहते.

journal.window.home.originals.group.delete.trash = { $quantity ->
    [one] 1 मूळ फाइल ({ $size }) ट्रॅशमध्ये जाते.
   *[other] { $original_count } मूळ फाइल ({ $size }) ट्रॅशमध्ये जातात.
}

journal.window.home.originals.group.heading = महिना आणि डिव्हाइसनुसार

journal.window.home.originals.group.keep.backup = ज्यांची कॉपी तुमच्या बॅकअपने केली होती, त्या पुढच्या बॅकअपनंतर या सूचीत परत दिसतील.

journal.window.home.originals.group.keep.count = { $quantity ->
    [one] 1 मूळ फाइल ({ $size }) आहे तिथेच राहते.
   *[other] { $original_count } मूळ फाइल ({ $size }) आहेत तिथेच राहतात.
}

journal.window.home.originals.group.keep.heading = { $group_name } मधील मूळ फाइल सध्या ठेवायच्या का?

journal.window.home.originals.group.keep.retention = तुमच्या ठेवण्याच्या कालावधीच्या सेटिंग्जनी चिन्हांकित केलेल्या फाइल सूची पुन्हा तयार झाल्यावर परत दिसतील, जी दररोज तयार होते.

journal.window.home.originals.group.left.count = { $quantity ->
    [one] 1 मूळ फाइल बाकी आहे.
   *[other] { $original_count } मूळ फाइल बाकी आहेत.
}

journal.window.home.originals.group.left.none = येथे ठरवण्यासारखे काहीही बाकी नाही.

journal.window.home.originals.group.left.out = { $quantity ->
    [one] 1 रेकॉर्डिंग याचा भाग नाही. ते स्वतंत्रपणे तपासा.
   *[other] { $recording_count } रेकॉर्डिंग याचा भाग नाहीत. ती एक-एक करून तपासा.
}

journal.window.home.originals.group.nothing.done = काहीही हटवले किंवा सूचीतून काढले गेले नाही.

journal.window.home.originals.group.one.by.one = एक-एक करून

journal.window.home.originals.group.open = फक्त या दाखवा

journal.window.home.originals.group.progress.delete = { $quantity ->
    [one] हटवत आहे: आत्तापर्यंत 1 मूळ फाइलपैकी { $done_count }.
   *[other] हटवत आहे: आत्तापर्यंत { $original_count } मूळ फाइलपैकी { $done_count }.
}

journal.window.home.originals.group.progress.keep = { $quantity ->
    [one] ठेवत आहे: आत्तापर्यंत 1 मूळ फाइलपैकी { $done_count }.
   *[other] ठेवत आहे: आत्तापर्यंत { $original_count } मूळ फाइलपैकी { $done_count }.
}

journal.window.home.originals.group.show.all = सर्व मूळ फाइल दाखवा

journal.window.home.originals.group.show.more = आणखी { $group_count } दाखवा

journal.window.home.originals.group.stay.open = पूर्ण होईपर्यंत हे पान समोर ठेवा. तुम्ही ते सोडल्यास किंवा दुसरीकडे गेल्यास काम थांबते.

journal.window.home.originals.group.stop = थांबवा

journal.window.home.originals.group.stopped.changed = तुम्ही उत्तर दिल्यापासून यातील एका फाइलमध्ये बदल झाल्यामुळे काम थांबले.

journal.window.home.originals.group.stopped.days = तुम्ही उत्तर दिल्यापासून मूळ फाइल ट्रॅशमध्ये राहण्याचे दिवस बदलल्यामुळे काम थांबले.

journal.window.home.originals.group.stopped.hidden = हे पान समोर नसल्यामुळे काम थांबले.

journal.window.home.originals.group.stopped.left = { $group_name }: तुम्ही हे पान सोडल्यामुळे काम थांबले. ज्या मूळ फाइलवर काम सुरू होते त्या कदाचित पूर्ण झाल्या असतील. येथे सूचीमध्ये उरलेल्या फाइल आहेत.

journal.window.home.originals.group.stopped.look = हे एक स्वतंत्रपणे तपासा:

journal.window.home.originals.group.stopped.notkept = यातील काही सूचीतून काढता आल्या नाहीत, त्यामुळे काम थांबले.

journal.window.home.originals.group.stopped.owner = तुम्ही ते थांबवले.

journal.window.home.originals.group.stopped.partial = यातील एक नियोजनानुसार पूर्ण झाले नाही, त्यामुळे काम थांबले.

journal.window.home.originals.group.stopped.refused = पुढील मूळ फाइलवर काम सुरू करता आले नाही. बॅकअप किंवा दुसऱ्या विंडोत उघडलेले जर्नल यांसारखे दुसरे काहीतरी या फाइल वापरत असू शकते.

journal.window.home.originals.group.stopped.unknown = शेवटच्या फाइलचे काय झाले हे स्पष्ट नसल्याने काम थांबले.

journal.window.home.originals.group.stopped.unread = पुढील फाइल वाचता आल्या नाहीत, त्यामुळे काम थांबले.

journal.window.home.originals.group.stopping = थांबत आहे. सध्या सुरू असलेल्या फाइल पूर्ण होण्याची वाट पाहत आहे.

journal.window.home.originals.group.unfinished = { $quantity ->
    [one] 1 रेकॉर्डिंग हटवण्याचे काम पूर्ण झाले नाही. खालील सूचीतून तुम्ही ते पूर्ण करू शकता.
   *[other] { $recording_count } रेकॉर्डिंग हटवण्याचे काम पूर्ण झाले नाही. खालील सूचीतून तुम्ही ती पूर्ण करू शकता.
}

journal.window.home.originals.group.unread = या मूळ फाइल वाचता आल्या नाहीत. काहीही हटवले गेले नाही.

journal.window.home.originals.group.wait = हटवण्याचे काम सुरू आहे. ते पूर्ण झाल्यावर तुम्ही आणखी हटवू किंवा ठेवू शकता.

journal.window.home.originals.heading.count = { $quantity ->
    [one] मूळ फाइल · 1 आयटम
   *[other] मूळ फाइल · { $count } आयटम
}

journal.window.home.originals.page.item.range = { $total_items } पैकी आयटम { $first_item } ते { $last_item }

journal.window.home.originals.page.title = तपासण्यासाठी मूळ फाइल

journal.window.home.originals.receipt.deleted = { $quantity ->
    [one] 1 मूळ फाइल हटवली.
   *[other] { $original_count } मूळ फाइल हटवल्या.
}

journal.window.home.originals.receipt.kept = { $quantity ->
    [one] 1 फाइल सध्या ठेवली.
   *[other] { $original_count } फाइल सध्या ठेवल्या.
}

journal.window.home.originals.receipt.moved.to.trash = { $quantity ->
    [one] 1 मूळ फाइल ट्रॅशमध्ये हलवली.
   *[other] { $original_count } मूळ फाइल ट्रॅशमध्ये हलवल्या.
}

journal.window.home.originals.receipt.none.deleted = { $quantity ->
    [one] ती हटवता आली नाही. काहीही हटवले गेले नाही.
   *[other] त्या हटवता आल्या नाहीत. काहीही हटवले गेले नाही.
}

journal.window.home.originals.receipt.not.kept = { $quantity ->
    [one] आणखी 1 फाइल सूचीतून काढता आली नाही, त्यामुळे ती तिथेच राहते.
   *[other] आणखी { $remaining_count } फाइल सूचीतून काढता आल्या नाहीत, त्यामुळे त्या तिथेच राहतात.
}

journal.window.home.originals.receipt.not.removed = { $quantity ->
    [one] आणखी 1 फाइल हटवता आली नाही.
   *[other] आणखी { $remaining_count } फाइल हटवता आल्या नाहीत.
}

journal.window.home.originals.receipt.placed.unknown = { $quantity ->
    [one] 1 मूळ फाइल हटवली गेली किंवा ट्रॅशमध्ये हलवली गेली. ट्रॅश वाचता आला नाही, त्यामुळे नेमके काय झाले हे स्पष्ट नाही.
   *[other] { $original_count } मूळ फाइल हटवल्या गेल्या किंवा ट्रॅशमध्ये हलवल्या गेल्या. ट्रॅश वाचता आला नाही, त्यामुळे नेमके काय झाले हे स्पष्ट नाही.
}

journal.window.home.originals.receipt.refused.named = { $original_name }: { $reason }

journal.window.home.originals.receipt.refused.reason = { $reason }

journal.window.home.originals.receipt.space.after.erase = { $quantity ->
    [one] ती { $erase_day } रोजी मिटवली जाते आणि तेव्हा तिची जागा परत मिळते. ट्रॅशमधून तुम्ही ती आधीही मिटवू शकता.
   *[other] त्या { $erase_day } रोजी मिटवल्या जातात आणि तेव्हा त्यांची जागा परत मिळते. ट्रॅशमधून तुम्ही त्या आधीही मिटवू शकता.
}

journal.window.home.originals.receipt.space.without.erase.day = { $quantity ->
    [one] ती ट्रॅशमधून मिटवल्यावर तिची जागा परत मिळते.
   *[other] त्या ट्रॅशमधून मिटवल्यावर त्यांची जागा परत मिळते.
}

journal.window.home.originals.row.contents.count = { $quantity ->
    [one] 1 मूळ फाइल · { $size }
   *[other] { $original_count } मूळ फाइल · { $size }
}

journal.window.home.originals.row.copied.by.backup = { $quantity ->
    [one] तुमच्या बॅकअपने तुमच्या डिव्हाइसबाहेर कॉपी केलेली 1 मूळ फाइल.
   *[other] तुमच्या बॅकअपने तुमच्या डिव्हाइसबाहेर कॉपी केलेल्या { $original_count } मूळ फाइल.
}

journal.window.home.originals.row.copied.by.backup.detail = { $quantity ->
    [one] ती अजून तिथे आहे का हे तपासण्याचा मार्ग नाही.
   *[other] त्या अजून तिथे आहेत का हे तपासण्याचा मार्ग नाही.
}

journal.window.home.originals.row.identity.stream = { $date_and_time } · { $stream_name }

journal.window.home.originals.row.marked.by.retention = { $quantity ->
    [one] तुमच्या ठेवण्याच्या कालावधीच्या सेटिंग्जनी चिन्हांकित केलेली 1 मूळ फाइल.
   *[other] तुमच्या ठेवण्याच्या कालावधीच्या सेटिंग्जनी चिन्हांकित केलेल्या { $original_count } मूळ फाइल.
}

journal.window.home.originals.row.marked.by.retention.detail = सूचीचा हा भाग दररोज पुन्हा तयार होतो.

journal.window.home.originals.row.nothing.else.goes = { $quantity ->
    [one] तिच्यासोबत इतर काहीही जात नाही.
   *[other] त्यांच्यासोबत इतर काहीही जात नाही.
}

journal.window.home.originals.row.preview = हा क्षण पहा

journal.window.home.originals.row.says.described = वर्णन: { $words }

journal.window.home.originals.row.says.heard = बोललेले शब्द: "{ $words }"

journal.window.home.originals.row.says.not.read = अजून वाचलेले नाही, त्यामुळे दाखवण्यासारखे शब्द नाहीत.

journal.window.home.originals.row.says.nothing.heard = बोलणे आढळले नाही.

journal.window.home.originals.row.says.nothing.shown = स्क्रीनवर कोणतेही शब्द आढळले नाहीत.

journal.window.home.originals.row.says.private = तुम्ही हे वगळण्याचे निवडले आहे, त्यामुळे दाखवण्यासारखे शब्द नाहीत.

journal.window.home.originals.row.says.shown = स्क्रीनवर: "{ $words }"

journal.window.home.originals.row.says.unreadable = शब्द वाचता आले नाहीत.

journal.window.home.originals.selection.label = { $checkbox } हा आयटम निवडा

journal.window.home.response.briefing.invalid = गोषवाऱ्याचा प्रतिसाद चुकीच्या स्वरूपात आहे

journal.window.home.response.pulse.failed = pulse लोड करता आला नाही

journal.window.home.response.pulse.invalid = pulse चा प्रतिसाद चुकीच्या स्वरूपात आहे

journal.window.home.response.yesterday.failed = कालचा दिवस लोड करता आला नाही.

journal.window.home.section.heading.connections = संबंध

journal.window.home.section.heading.getting.started = सुरुवात

journal.window.home.section.heading.next = पुढे

journal.window.home.section.heading.your.week = तुमचा आठवडा

journal.window.home.security.device = { $slot1 }{ $device }{ $slot2 }वरील solstone ॲपमध्ये एक सुरक्षा सुधारणा नाही. ते{ $slot3 }{ $version }{ $slot4 }किंवा त्यापुढील आवृत्तीवर अपडेट करा.

journal.window.home.security.journal = तुमच्या जर्नलमध्ये एक सुरक्षा सुधारणा नाही. ते{ $slot1 }{ $version }{ $slot2 }किंवा त्यापुढील आवृत्तीवर अपडेट करा.

journal.window.home.security.unnamed.device = तुमच्या एका डिव्हाइसवरील solstone ॲपमध्ये एक सुरक्षा सुधारणा नाही. ते { $version } किंवा त्यापुढील आवृत्तीवर अपडेट करा.

journal.window.home.setup.action.choose = निवडा →

journal.window.home.setup.action.finish = पूर्ण करा →

journal.window.home.setup.agent.choose.connector = { $slot1 }{ $agent } मध्ये निवडा

journal.window.home.setup.agent.description = { $slot1 }{ $agent }{ $slot2 }किंवा दुसऱ्या एजंटला तुमचे जर्नल वाचू द्या.

journal.window.home.setup.phone.download = { $slot1 }{ $site } वर तुमच्या फोनसाठी solstone घ्या, मग ते तुमच्या जर्नलशी पेअर करा.

journal.window.home.setup.speech.package.repair = journal ॲप दुरुस्त करा किंवा पुन्हा इंस्टॉल करा, मग तुमचे जर्नल रीस्टार्ट करा.

journal.window.home.shape.duplicates.count = { $quantity ->
    [one] 1 संभाव्य डुप्लिकेट
   *[other] { $count } संभाव्य डुप्लिकेट
}

journal.window.home.shape.heading = घडवण्यासाठी तयार

journal.window.home.shape.originals.count = { $quantity ->
    [one] तपासण्यासाठी 1 मूळ फाइल
   *[other] तपासण्यासाठी { $count } मूळ फाइल
}

journal.window.home.shape.suggestions.count = { $quantity ->
    [one] तपासण्यासाठी 1 सूचना
   *[other] तपासण्यासाठी { $count } सूचना
}

journal.window.home.shape.voice.candidate = हा आवाज तुमचा आहे का ते तपासा

journal.window.home.shape.voice.teach = तुमचा आवाज शिकवा

journal.window.home.status.backup.attention = एन्क्रिप्टेड बॅकअपकडे लक्ष देण्याची गरज आहे.

journal.window.home.status.backup.auth.failed = बॅकअप कीने तुमचे बॅकअप स्थान उघडता आले नाही. स्थितीमध्ये बॅकअप तपासा.

journal.window.home.status.device.active = { $device } · { $relative }

journal.window.home.status.device.awaiting = { $device } · अजून काही जोडलेले नाही

journal.window.home.status.device.quiet = { $device } · { $age } पासून शांत

journal.window.home.status.device.turned.away = { $device } · अपलोड नाकारले

journal.window.home.status.devices.awaiting.count = { $quantity ->
    [one] अजून काही न जोडलेले 1 डिव्हाइस
   *[other] अजून काही न जोडलेली { $count } डिव्हाइस
}

journal.window.home.status.devices.none = अजून कोणतेही डिव्हाइस पेअर केलेले नाही.

journal.window.home.status.devices.pair = डिव्हाइस पेअर करा

journal.window.home.status.headline.quiet = सध्या सर्व शांत आहे

journal.window.home.status.headline.ready.empty = तुमचे जर्नल तयार आहे

journal.window.home.status.headline.uncertain = आत्ता सर्वकाही खात्रीने सांगता येत नाही

journal.window.home.status.import.action = तपासा आणि पुष्टी करा

journal.window.home.status.import.more.count = { $quantity ->
    [one] आणखी 1
   *[other] आणखी { $count }
}

journal.window.home.status.import.ready = { $source } · तपासण्यासाठी तयार

journal.window.home.status.import.swept.note = प्रतीक्षेत असलेली कॉपी आल्यापासून एका तासाने तुमचे जर्नल ती काढून टाकते.

journal.window.home.status.import.waiting.note = सुरू करण्यापूर्वी तपासण्यासाठी तयार.

journal.window.home.status.search.attention = शोधाकडे लक्ष देण्याची गरज आहे.

journal.window.home.status.service.restarting = { $service } वारंवार थांबत आणि पुन्हा सुरू होत आहे.

journal.window.home.status.service.stopped = { $service } थांबले आणि स्वतःहून पुन्हा सुरू झाले नाही.

journal.window.home.status.transcripts.today = आजचे आठवणींमध्ये पहा

journal.window.home.text.backup.status.is.unavailable = बॅकअपची स्थिती उपलब्ध नाही.

journal.window.home.text.no.time.measured = कोणतीही वेळ मोजलेली नाही

journal.window.home.text.originals.the.list.couldn.t.be = मूळ फाइल · सूची लोड करता आली नाही.

journal.window.home.text.queued.work.status.is.unavailable = रांगेतील कामाची स्थिती उपलब्ध नाही.

journal.window.home.text.service.status.is.unavailable = सेवेची स्थिती उपलब्ध नाही.

journal.window.home.text.the.backup.key.couldn.t.open = बॅकअप कीने तुमचे बॅकअप स्थान उघडता आले नाही. सिस्टमच्या स्थितीमध्ये बॅकअप तपासा.

journal.window.home.time.ago.day = { $quantity ->
    [one] { $count } दिवसापूर्वी
   *[other] { $count } दिवसांपूर्वी
}

journal.window.home.time.ago.hour = { $quantity ->
    [one] { $count } तासापूर्वी
   *[other] { $count } तासांपूर्वी
}

journal.window.home.time.ago.minute = { $quantity ->
    [one] { $count } मिनिटापूर्वी
   *[other] { $count } मिनिटांपूर्वी
}

journal.window.home.time.ago.month = { $quantity ->
    [one] { $count } महिन्यापूर्वी
   *[other] { $count } महिन्यांपूर्वी
}

journal.window.home.time.ago.second = { $quantity ->
    [one] { $count } सेकंदापूर्वी
   *[other] { $count } सेकंदांपूर्वी
}

journal.window.home.time.ago.week = { $quantity ->
    [one] { $count } आठवड्यापूर्वी
   *[other] { $count } आठवड्यांपूर्वी
}

journal.window.home.today.activity.count = { $quantity ->
    [one] 1 ॲक्टिव्हिटी
   *[other] { $activity_count } ॲक्टिव्हिटी
}

journal.window.home.today.activity.preview.count = { $quantity ->
    [one] { $activity_count } पैकी { $preview_count } ॲक्टिव्हिटी
   *[other] { $activity_count } पैकी { $preview_count } ॲक्टिव्हिटी
}

journal.window.home.today.duration.hour.and.minute.count = { $quantity ->
    [one] { $hours } ता { $minute_quantity ->
        [one] { $minutes } मि
       *[other] { $minutes } मि
    }
   *[other] { $hours } ता { $minute_quantity ->
        [one] { $minutes } मि
       *[other] { $minutes } मि
    }
}

journal.window.home.today.duration.hour.count = { $quantity ->
    [one] { $hours } ता
   *[other] { $hours } ता
}

journal.window.home.today.duration.minute.count = { $quantity ->
    [one] { $minutes } मि
   *[other] { $minutes } मि
}

journal.window.home.today.experiences.note = आजचे अनुभव दिवस संपल्यावर एकत्र केले जातात.

journal.window.home.today.facets.measured.count = { $quantity ->
    [one] प्रत्येक पैलूमधील वेळ · 1 ॲक्टिव्हिटीपैकी { $measured_count } साठी मोजली
   *[other] प्रत्येक पैलूमधील वेळ · { $activity_count } ॲक्टिव्हिटीपैकी { $measured_count } साठी मोजली
}

journal.window.home.today.nothing.written.yet = आजचे अजून काहीही लिहिलेले नाही. दिवस पुढे जाईल तसे तुमचे जर्नल यात जोडत राहील.

journal.window.home.today.summary.not.written.yet = आजचा सारांश अजून लिहिलेला नाही.

journal.window.home.visible.text.add.your.phone = तुमचा फोन जोडा

journal.window.home.visible.text.and.authenticate = आणि ओळख पडताळा.

journal.window.home.visible.text.choose.another.way.when.you.re = तुम्ही तयार असाल तेव्हा दुसरा मार्ग निवडा. तोपर्यंत तुमचे जर्नल सर्वकाही ठेवते.

journal.window.home.visible.text.connect.an.agent = एजंट कनेक्ट करा

journal.window.home.visible.text.connections.are.unavailable.right.now = सध्या संबंध उपलब्ध नाहीत.

journal.window.home.visible.text.connections.found.in.your.journal = तुमच्या जर्नलमध्ये सापडलेले संबंध

journal.window.home.visible.text.couldn.t.be.written.out = लिहून काढता आले नाही.

journal.window.home.visible.text.downloading.the.local.model = लोकल मॉडेल डाउनलोड होत आहे

journal.window.home.visible.text.downloading.the.speech.model = स्पीच मॉडेल डाउनलोड होत आहे

journal.window.home.visible.text.from = यापासून

journal.window.home.visible.text.from.your.devices.and.apps = तुमच्या डिव्हाइस आणि ॲप्समधून

journal.window.home.visible.text.hasn.t.been.written.out.yet = अजून लिहून काढलेले नाही.

journal.window.home.visible.text.it.appears.here.as.text = ते येथे मजकूर म्हणून दिसते.

journal.window.home.visible.text.leave.out.of.this.week = या आठवड्यातून वगळा

journal.window.home.visible.text.left.out.of.this.week = या आठवड्यातून वगळले ·

journal.window.home.visible.text.loading.your.week = तुमचा आठवडा लोड होत आहे…

journal.window.home.visible.text.next = पुढे

journal.window.home.visible.text.no.direct.connections.yet = अजून थेट संबंध नाहीत.

journal.window.home.visible.text.no.named.connections.yet = अजून नाव दिलेले संबंध नाहीत.

journal.window.home.visible.text.no.speech.was.found.in.the = या भागात बोलणे आढळले नाही:

journal.window.home.visible.text.nothing.from.yesterday.to.write.up = कालच्या दिवसातील लिहिण्यासारखे काहीही नाही.

journal.window.home.visible.text.nothing.from.yesterday.was.written.up = कालच्या दिवसातील काहीही लिहिले गेले नाही.

journal.window.home.visible.text.nothing.with.sound.has.reached.your = आवाज असलेले काहीही अजून तुमच्या जर्नलपर्यंत पोहोचलेले नाही. हे करून पाहण्यासाठी solstone ॲपमध्ये मायक्रोफोन चालू करा.

journal.window.home.visible.text.often.around.events.only = नेहमी जवळपास, फक्त इव्हेंट

journal.window.home.visible.text.on.your.calendar.only = फक्त तुमच्या कॅलेंडरवर

journal.window.home.visible.text.on.your.journal.s.computer.run = तुमच्या जर्नलच्या कॉम्प्युटरवर चालवा:

journal.window.home.visible.text.only.this.week.changes.the.memory = फक्त हा आठवडा बदलतो. आठवण तुमच्या जर्नलमध्येच राहते.

journal.window.home.visible.text.opens.where.it.came.from.so = ते जिथून आले तिथे उघडते, ज्यामुळे तुम्ही ते तपासू शकता.

journal.window.home.visible.text.previous = मागे

journal.window.home.visible.text.say.a.sentence.out.loud = एक वाक्य मोठ्याने बोला

journal.window.home.visible.text.say.something.next = . काहीतरी बोला, म्हणजे ते पुढच्या भागात दिसेल.

journal.window.home.visible.text.some.source.material.was.unavailable = काही मूळ साहित्य उपलब्ध नव्हते:

journal.window.home.visible.text.speech.from = यातील बोलणे:

journal.window.home.visible.text.the.local.model.didn.t.finish = लोकल मॉडेल डाउनलोड होऊन पूर्ण झाले नाही.

journal.window.home.visible.text.the.segment.from = या वेळचा भाग:

journal.window.home.visible.text.the.speech.model.didn.t.finish = स्पीच मॉडेल डाउनलोड होऊन पूर्ण झाले नाही.

journal.window.home.visible.text.then.type = मग टाइप करा

journal.window.home.visible.text.this.isn.t.right = हे बरोबर नाही

journal.window.home.visible.text.try.again = पुन्हा प्रयत्न करा

journal.window.home.visible.text.waiting.for.the.next.segment.this = पुढील भागाची वाट पाहत आहे. याला काही मिनिटे लागू शकतात.

journal.window.home.visible.text.was.written.out = लिहून काढले.

journal.window.home.visible.text.what.this.summary.covers.wasn.t = या सारांशात काय समाविष्ट आहे ते यासोबत सेव्ह केलेले नव्हते.

journal.window.home.visible.text.yesterday.is.being.written.up = कालच्या दिवसाचे वर्णन लिहिले जात आहे…

journal.window.home.visible.text.your.journal.keeps.everything.until.you = तुम्ही करेपर्यंत तुमचे जर्नल सर्वकाही ठेवते.

journal.window.home.vitals.last.check.timestamp = शेवटची तपासणी: { $checked_at }.

journal.window.home.vitals.last.known = शेवटची ज्ञात स्थिती:{ $slot1 }{ $issue }

journal.window.home.vitals.last.reached.timestamp = तुमच्या जर्नलपर्यंत शेवटचे पोहोचले: { $last_reached_at }

journal.window.home.week.card.empty = या आठवड्यातील काहीही दिसत नाही आहे.

journal.window.home.week.card.first.choose = विचारप्रक्रिया कुठे होईल हे तुम्ही निवडल्यावर तुमचा पहिला आठवडा येईल.

journal.window.home.week.card.first.due.friday = तुमचा पहिला आठवडा शुक्रवारी येईल.

journal.window.home.week.card.first.due.monday = तुमचा पहिला आठवडा सोमवारी येईल.

journal.window.home.week.card.first.due.saturday = तुमचा पहिला आठवडा शनिवारी येईल.

journal.window.home.week.card.first.due.sunday = तुमचा पहिला आठवडा रविवारी येईल.

journal.window.home.week.card.first.due.thursday = तुमचा पहिला आठवडा गुरुवारी येईल.

journal.window.home.week.card.first.due.tuesday = तुमचा पहिला आठवडा मंगळवारी येईल.

journal.window.home.week.card.first.due.wednesday = तुमचा पहिला आठवडा बुधवारी येईल.

journal.window.home.week.card.next.choose = विचारप्रक्रिया कुठे होईल हे तुम्ही निवडल्यावर तुमचा पुढील आठवडा येईल.

journal.window.home.week.card.next.due.friday = तुमचा पुढील आठवडा शुक्रवारी येईल.

journal.window.home.week.card.next.due.monday = तुमचा पुढील आठवडा सोमवारी येईल.

journal.window.home.week.card.next.due.saturday = तुमचा पुढील आठवडा शनिवारी येईल.

journal.window.home.week.card.next.due.sunday = तुमचा पुढील आठवडा रविवारी येईल.

journal.window.home.week.card.next.due.thursday = तुमचा पुढील आठवडा गुरुवारी येईल.

journal.window.home.week.card.next.due.tuesday = तुमचा पुढील आठवडा मंगळवारी येईल.

journal.window.home.week.card.next.due.wednesday = तुमचा पुढील आठवडा बुधवारी येईल.

journal.window.home.week.card.unchecked = तुमचा आठवडा तपासता आला नाही.

journal.window.home.week.cell.accessible.left.out = { $weekday } { $day }, तुमच्या जर्नलमध्ये, या पानावर कोणतीही आठवण नाही

journal.window.home.week.cell.accessible.memory = { $weekday } { $day }, या दिवसाची एक आठवण

journal.window.home.week.cell.accessible.not.ready = { $weekday } { $day }, वेळेवर तयार नव्हते

journal.window.home.week.cell.accessible.nothing.shared = { $weekday } { $day }, तुमच्या जर्नलमध्ये काहीही नाही

journal.window.home.week.cell.accessible.unknown = { $weekday } { $day },{ $legacy_space }

journal.window.home.week.cell.accessible.unreadable = { $weekday } { $day }, वाचता आले नाही

journal.window.home.week.day.activities.summary = { $quantity ->
    [one] या दिवसातील ॲक्टिव्हिटी (1)
   *[other] या दिवसातील ॲक्टिव्हिटी ({ $count })
}

journal.window.home.week.day.long.friday = शुक्रवार

journal.window.home.week.day.long.monday = सोमवार

journal.window.home.week.day.long.saturday = शनिवार

journal.window.home.week.day.long.sunday = रविवार

journal.window.home.week.day.long.thursday = गुरुवार

journal.window.home.week.day.long.tuesday = मंगळवार

journal.window.home.week.day.long.wednesday = बुधवार

journal.window.home.week.day.open.activities = ॲक्टिव्हिटीमध्ये उघडा

journal.window.home.week.day.short.fri = शुक्र

journal.window.home.week.day.short.mon = सोम

journal.window.home.week.day.short.sat = शनि

journal.window.home.week.day.short.sun = रवि

journal.window.home.week.day.short.thu = गुरु

journal.window.home.week.day.short.tue = मंगळ

journal.window.home.week.day.short.wed = बुध

journal.window.home.week.day.short.with.number = { $weekday }{ $slot1 }{ $day }

journal.window.home.week.days.heading = दिवसेंदिवस

journal.window.home.week.days.no.memory = { $days }: येथे कोणतीही आठवण नाही.

journal.window.home.week.days.nothing.shared = { $days }: तुमच्या जर्नलमध्ये काहीही नाही.

journal.window.home.week.days.unreadable = { $slot1 }{ $days }{ $slot2 }मधील काहीतरी वाचता आले नाही.

journal.window.home.week.days.unready = { $quantity ->
    [one] { $days } वेळेवर तयार नव्हता.
   *[other] { $days } वेळेवर तयार नव्हते.
}

journal.window.home.week.end = हा आठवडा इथे पूर्ण झाला.

journal.window.home.week.intro.empty = या आठवड्यातील काहीही या पानावर नाही.

journal.window.home.week.intro.memories = { $quantity ->
    [one] तुमचा आठवडा, एका दिवसाची आठवण.
   *[other] तुमचा आठवडा, { $count } दिवसांपैकी प्रत्येक दिवसाची आठवण.
}

journal.window.home.week.leave.out.apply.failed = हे वगळता आले नाही. काहीही बदलले नाही.

journal.window.home.week.leave.out.undo.failed = हे परत आणता आले नाही. काहीही बदलले नाही.

journal.window.home.week.left.out.unreadable = तुमच्या वगळलेल्या आठवणी तपासता आल्या नाहीत, त्यामुळे सर्वकाही दिसत आहे.

journal.window.home.week.load.failed = हा आठवडा लोड करता आला नाही. पुन्हा प्रयत्न करण्यासाठी पुन्हा लोड करा.

journal.window.home.week.menu.accessible.name = { $slot1 }{ $day } साठी अधिक

journal.window.home.week.month.april = एप्रिल

journal.window.home.week.month.august = ऑगस्ट

journal.window.home.week.month.december = डिसेंबर

journal.window.home.week.month.february = फेब्रुवारी

journal.window.home.week.month.january = जानेवारी

journal.window.home.week.month.july = जुलै

journal.window.home.week.month.june = जून

journal.window.home.week.month.march = मार्च

journal.window.home.week.month.may = मे

journal.window.home.week.month.november = नोव्हेंबर

journal.window.home.week.month.october = ऑक्टोबर

journal.window.home.week.month.september = सप्टेंबर

journal.window.home.week.navigation.next = { $week } →

journal.window.home.week.navigation.previous = ← { $week }

journal.window.home.week.navigation.today = आज

journal.window.home.week.peek.briefing = { $slot1 }{ $day } च्या दिवसाच्या गोषवाऱ्यातून

journal.window.home.week.peek.moment = तो क्षण उघडा →

journal.window.home.week.peek.thinking = विचारप्रक्रियेमध्ये उघडा →

journal.window.home.week.said.heading = तुम्ही म्हटलेले

journal.window.home.week.said.leave.out.scope = फक्त हा आठवडा बदलतो. तुम्ही जे म्हटले ते तुमच्या जर्नलमध्येच राहते.

journal.window.home.week.said.open = तुम्ही जिथे म्हटले तिथे उघडा →

journal.window.home.week.said.unreadable = "तुम्ही म्हटलेले" सूची वाचता आली नाही.

journal.window.home.week.source.link = स्रोत

journal.window.home.week.title.current = { $slot1 }{ $day }{ $slot2 }{ $month } पासूनचा आठवडा

journal.window.home.week.title.with.year = { $slot1 }{ $day }{ $slot2 }{ $month },{ $slot3 }{ $year } पासूनचा आठवडा

journal.window.home.week.unreadable.current = { $slot1 }{ $day }{ $slot2 }{ $month }{ $slot3 }पासूनचा आठवडा वाचता आला नाही.

journal.window.home.week.unreadable.with.year = { $slot1 }{ $day }{ $slot2 }{ $month },{ $slot3 }{ $year } पासूनचा आठवडा वाचता आला नाही.

journal.window.home.welcome.first.week.framing = तुमचे जर्नल जे ठेवते त्यातील बरेचसे सुमारे एका आठवड्यानंतर उपयोगी पडते, जेव्हा पॅटर्न दाखवण्यासाठी पुरेसे दिवस त्यात जमतात. सध्या काय सुरू आहे ते येथे पहा:

journal.window.home.window.explanation.backup.status.is.unavailable.right.now = बॅकअपची स्थिती सध्या उपलब्ध नाही.

journal.window.home.window.explanation.choose.where.the.thinking.happens = विचारप्रक्रिया कुठे होईल ते निवडा

journal.window.home.window.explanation.couldn.t.bring.this.back.nothing = हे परत आणता आले नाही. काहीही बदलले नाही.

journal.window.home.window.explanation.couldn.t.leave.this.out.nothing = हे वगळता आले नाही. काहीही बदलले नाही.

journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last = दिवसाचे वर्णन रिफ्रेश करता आले नाही. शेवटची ज्ञात स्थिती दाखवत आहे.

journal.window.home.window.explanation.couldn.t.refresh.service.status.showing = सेवेची स्थिती रिफ्रेश करता आली नाही. शेवटची ज्ञात स्थिती दाखवत आहे.

journal.window.home.window.explanation.finish.setting.up.confidential.processing = गोपनीय प्रोसेसिंग सेट अप करणे पूर्ण करा

journal.window.home.window.explanation.finish.setting.up.local.thinking = लोकल विचारप्रक्रिया सेट अप करणे पूर्ण करा

journal.window.home.window.explanation.finish.setting.up.your.own.model = तुमचे स्वतःचे मॉडेल सेट अप करणे पूर्ण करा

journal.window.home.window.explanation.queued.work.status.is.unavailable.right = रांगेतील कामाची स्थिती सध्या उपलब्ध नाही.

journal.window.home.window.explanation.reload.to.try.again = पुन्हा प्रयत्न करण्यासाठी पुन्हा लोड करा.

journal.window.home.window.explanation.service.status.is.unavailable.right.now = सेवेची स्थिती सध्या उपलब्ध नाही.

journal.window.home.window.explanation.this.is.where.your.day.comes = इथे तुमचा दिवस एकत्र दिसतो: काय घडले, त्याचे वर्णन आणि त्यात सहभागी असलेले लोक आणि गोष्टी. तुम्ही solstone ॲपसोबत जे शेअर करता ते तुमच्या जर्नलमध्ये जात असताना येथे विभाग दिसू लागतात.

journal.window.home.window.explanation.time.in.each.facet = प्रत्येक पैलूमधील वेळ

journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing = गोपनीय प्रोसेसिंग सेट अप झाल्यावर कालचा दिवस येथे दिसेल.

journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking = लोकल विचारप्रक्रिया सेट अप झाल्यावर कालचा दिवस येथे दिसेल.

journal.window.home.window.explanation.yesterday.shows.here.once.you.choose = विचारप्रक्रिया कुठे होईल हे तुम्ही निवडल्यावर कालचा दिवस येथे दिसेल.

journal.window.home.window.explanation.yesterday.shows.here.once.your.own = तुमचे स्वतःचे मॉडेल सेट अप झाल्यावर कालचा दिवस येथे दिसेल.

journal.window.home.window.explanation.yesterday.shows.here.the.morning.after = तुमच्या जर्नलमध्ये काहीतरी गेल्यानंतरच्या सकाळी कालचा दिवस येथे दिसेल.

journal.window.home.window.explanation.your.first.day.shows.here.by = तुमच्या जर्नलच्या पहिल्या रात्रीनंतर, सकाळी 10 वाजेपर्यंत तुमचा पहिला दिवस येथे दिसेल.

journal.window.home.window.explanation.your.journal.s.computer.can.t = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल विचारप्रक्रिया चालू शकत नाही

journal.window.home.yesterday.activities.heading = ॲक्टिव्हिटी

journal.window.home.yesterday.experiences.heading = अनुभव

journal.window.sol.link.capability.runtime.unavailable = journal ॲप हा लोकल रनटाइम देत नाही

journal.window.sol.link.fit.blocked.gpu.absent = या कॉम्प्युटरवर लोकल विचारप्रक्रियेसाठी सपोर्ट असलेले GPU नाही, त्यामुळे येथे तुमचे स्वतःचे मॉडेल आधीच निवडले आहे.

journal.window.sol.link.fit.blocked.gpu.memory = या कॉम्प्युटरमध्ये { $gb } GB GPU मेमरी आहे. लोकल विचारप्रक्रियेसाठी किमान 6 GB GPU लागतो, त्यामुळे येथे तुमचे स्वतःचे मॉडेल आधीच निवडले आहे.

journal.window.sol.link.fit.blocked.mac.memory = या mac मध्ये { $gb } GB मेमरी आहे. लोकल विचारप्रक्रियेसाठी किमान 16 GB लागते, त्यामुळे येथे तुमचे स्वतःचे मॉडेल आधीच निवडले आहे.

journal.window.sol.link.fit.blocked.platform = या कॉम्प्युटरवर लोकल विचारप्रक्रिया उपलब्ध नाही, त्यामुळे येथे तुमचे स्वतःचे मॉडेल आधीच निवडले आहे.

journal.window.sol.link.fit.tight.cpu.transcription = येथे लोकल विचारप्रक्रिया चालते, पण स्पीच ट्रान्सक्रिप्शन तिच्यासोबत तुमच्या CPU वर चालेल. हा कॉम्प्युटर हलका राहण्यासाठी तुमचे स्वतःचे मॉडेल आधीच निवडले आहे, किंवा तुम्ही लोकल विचारप्रक्रिया निवडून विचारप्रक्रियेमध्ये वापर नसलेल्या वेळेचे वेळापत्रक लावू शकता.

journal.window.sol.link.fit.tight.gpu.vram = या कॉम्प्युटरमध्ये { $gb } GB GPU मेमरी आहे. येथे लोकल विचारप्रक्रिया चालते, पण ती सुरू असताना काही GB मेमरी वापरते. हा कॉम्प्युटर हलका राहण्यासाठी तुमचे स्वतःचे मॉडेल आधीच निवडले आहे, किंवा तुम्ही लोकल विचारप्रक्रिया निवडून विचारप्रक्रियेमध्ये वापर नसलेल्या वेळेचे वेळापत्रक लावू शकता.

journal.window.sol.link.fit.tight.low.ram = या कॉम्प्युटरमध्ये { $gb } GB मेमरी आहे. लोकल विचारप्रक्रिया सुरू असताना काही GB मेमरी वापरते. हा कॉम्प्युटर हलका राहण्यासाठी तुमचे स्वतःचे मॉडेल आधीच निवडले आहे, किंवा तुम्ही लोकल विचारप्रक्रिया निवडून विचारप्रक्रियेमध्ये वापर नसलेल्या वेळेचे वेळापत्रक लावू शकता.

journal.window.sol.link.fit.tight.mac.available = या mac मध्ये आत्ता { $gb } GB मेमरी मोकळी आहे. लोकल विचारप्रक्रिया सुरू असताना काही GB मेमरी वापरते. हा कॉम्प्युटर हलका राहण्यासाठी तुमचे स्वतःचे मॉडेल आधीच निवडले आहे, किंवा तुम्ही लोकल विचारप्रक्रिया निवडून विचारप्रक्रियेमध्ये वापर नसलेल्या वेळेचे वेळापत्रक लावू शकता.

journal.window.sol.link.fit.tight.mac.gb = या mac मध्ये { $gb } GB मेमरी आहे. येथे लोकल विचारप्रक्रिया चालते, पण ती सुरू असताना काही GB मेमरी वापरते. हा कॉम्प्युटर हलका राहण्यासाठी तुमचे स्वतःचे मॉडेल आधीच निवडले आहे, किंवा तुम्ही लोकल विचारप्रक्रिया निवडून विचारप्रक्रियेमध्ये वापर नसलेल्या वेळेचे वेळापत्रक लावू शकता.

journal.window.support.report.automatic.disclosure = जर्नल स्वतःहून अहवाल पाठवत नाही किंवा सपोर्टकडे तुमची नोंदणी करत नाही.

journal.window.support.report.open = अहवाल तयार करा

journal.window.support.report.open.failed = अहवाल उघडता आला नाही. पुन्हा प्रयत्न करा.

journal.window.support.report.review.disclosure = येथे अहवाल तयार करा. जर्नल सपोर्ट वेबसाइट उघडण्यापूर्वी तुम्ही सर्वकाही तपासाल.

journal.window.support.requests.link = विनंत्यांची स्थिती पहा

journal.window.view.activities.date.count = { $quantity ->
    [one] 1 ॲक्टिव्हिटी
   *[other] { $count } ॲक्टिव्हिटी
}

journal.window.view.activities.date.none = ॲक्टिव्हिटी नाहीत

journal.window.view.activities.date.one = ॲक्टिव्हिटी

journal.window.view.activities.date.other = ॲक्टिव्हिटी

journal.window.view.activities.description = तुम्ही दररोज काय केले, क्रमाने

journal.window.view.activities.keywords = दिवस, कॅलेंडर, पैलू, केलेले काम, मीटिंग

journal.window.view.activities.label = ॲक्टिव्हिटी

journal.window.view.activities.source = तुम्ही शेअर केलेल्या माहितीवरून तुमच्या जर्नलने लिहिलेले

journal.window.view.agents.description = तुम्ही निवडलेल्या मर्यादेत तुमचे जर्नल वाचण्यासाठी आणि शोधण्यासाठी एजंट कनेक्ट करा

journal.window.view.agents.keywords = claude, chatgpt, mcp, कनेक्ट, solstone.me, ai, सहाय्यक, ॲक्सेस, गोपनीयता

journal.window.view.agents.label = एजंट

journal.window.view.agents.source = तुम्ही कनेक्ट केलेले एजंट

journal.window.view.atmosphere.description = तुमचे जर्नल तुमचा Atmosphere वैयक्तिक डेटा सर्व्हर बनवा किंवा आधीचे खाते कनेक्ट करा.

journal.window.view.atmosphere.keywords = Bluesky, PDS, AT Protocol, हँडल, solstone.me, Spaces

journal.window.view.atmosphere.label = Atmosphere

journal.window.view.atmosphere.source = तुमचे जर्नल आणि सार्वजनिक Atmosphere डिरेक्टरी

journal.window.view.backup.description = फक्त तुम्हीच वाचू शकता अशी तुमच्या जर्नलची एन्क्रिप्टेड कॉपी

journal.window.view.backup.keywords = रिस्टोअर, की, एन्क्रिप्टेड, कॉपी, रिकव्हरी, क्लाउड

journal.window.view.backup.label = बॅकअप

journal.window.view.backup.source = तुमचे स्वतःचे स्टोरेज, किंवा { $slot1 } चालवत असलेले स्टोरेज

journal.window.view.body.date.count = { $quantity ->
    [one] 1 मोजमाप
   *[other] { $count } मोजमापे
}

journal.window.view.body.date.none = मोजमापे नाहीत

journal.window.view.body.date.one = मोजमाप

journal.window.view.body.date.other = मोजमापे

journal.window.view.body.description = झोप, वर्कआउट आणि हृदयाच्या ठोक्यांची मोजमापे

journal.window.view.body.keywords = शरीर, झोप, वर्कआउट, strava, oura, apple, हृदय, पावले, वजन, फिटनेस

journal.window.view.body.label = शरीर

journal.window.view.body.source = तुमच्या कनेक्ट केलेल्या स्रोतांमधून आणि इंपोर्टमधून

journal.window.view.curation.description = तुम्ही स्वीकारण्यासाठी किंवा वगळण्यासाठी तुमच्या जर्नलने सुचवलेले बदल

journal.window.view.curation.keywords = निवड, तपासणी, सुचवलेले, डुप्लिकेट, एकत्र करणे

journal.window.view.curation.label = सुचवलेले

journal.window.view.curation.source = काम करताना तुमच्या जर्नलने सुचवलेले

journal.window.view.entities.description = तुमचे जर्नल ठेवत असलेले लोक, संस्था, प्रकल्प, टूल्स आणि ठिकाणे, संपादित करण्यासाठी, एकत्र करण्यासाठी किंवा लपवण्यासाठी

journal.window.view.entities.keywords = लोक, नावे, संस्था, कंपन्या, प्रकल्प, टूल्स, संपर्क, ठिकाणे

journal.window.view.entities.label = घटक

journal.window.view.entities.source = जे ठेवते त्यात जर्नलला सापडलेली नावे

journal.window.view.experiences.date.count = { $quantity ->
    [one] 1 अनुभव
   *[other] { $count } अनुभव
}

journal.window.view.experiences.description = तुमच्या ॲक्टिव्हिटींमधून एकत्र केलेले उल्लेखनीय प्रसंग आणि क्षण

journal.window.view.experiences.keywords = प्रसंग, गोष्टी, ठळक क्षण, क्षण, दिवस, ॲक्टिव्हिटी

journal.window.view.experiences.label = अनुभव

journal.window.view.experiences.source = तुमच्या ॲक्टिव्हिटींमधून जर्नलने एकत्र केलेले, किंवा तुम्ही सुरू केलेले

journal.window.view.export.description = दुसऱ्या कॉम्प्युटरवर नेण्यासाठी किंवा ठेवण्यासाठी तुमच्या जर्नलची कुठेही नेता येणारी ZIP तयार करा

journal.window.view.export.keywords = एक्सपोर्ट, zip, डाउनलोड, हलवणे, कॉपी

journal.window.view.export.label = एक्सपोर्ट

journal.window.view.export.source = या जर्नलमध्ये सध्या असलेले सर्वकाही

journal.window.view.health.description = तुमचे जर्नल अद्ययावत आहे का: प्रोसेसिंग, डिव्हाइस, त्रुटी

journal.window.view.health.keywords = स्थिती, सिस्टमची स्थिती, त्रुटी, प्रोसेसिंग, सुरू, समस्या, बंद, धीमे, अपडेट, आवृत्ती

journal.window.view.health.label = सिस्टमची स्थिती

journal.window.view.health.source = तुमच्या जर्नलच्या स्वतःच्या तपासण्या

journal.window.view.home.description = आज आणि कालचा दिवस, त्याचे वर्णन आणि तुमच्या जर्नलला तुमच्याकडून हवे असलेले काहीही

journal.window.view.home.keywords = आज, होम, काल, गोषवारा, आठवडा

journal.window.view.home.label = आज

journal.window.view.home.source = त्यातील सर्व माहितीवरून तुमच्या जर्नलने लिहिलेले

journal.window.view.import.description = चॅट, कॅलेंडर, नोट्स, ऑडिओ आणि वर्कआउट इंपोर्ट करा

journal.window.view.import.keywords = अपलोड, chatgpt, claude, gemini, कॅलेंडर, नोट्स, strava, फाइल, जोडा

journal.window.view.import.label = इंपोर्ट

journal.window.view.import.source = तुम्ही इंपोर्ट केलेल्या फाइल

journal.window.view.items.description = तुमच्या संपूर्ण जर्नलमधील दस्तऐवज, नोट्स, ट्रान्सक्रिप्ट, फोटो आणि स्क्रीनशॉट

journal.window.view.items.keywords = दस्तऐवज, नोट्स, pdf, फोटो, स्क्रीनशॉट, ट्रान्सक्रिप्ट, फोल्डर, इंपोर्ट, फाइल, इमेज

journal.window.view.items.label = आयटम

journal.window.view.items.source = तुमच्या फोल्डर, इंपोर्ट आणि डिव्हाइसमधून

journal.window.view.map.date.count = { $quantity ->
    [one] 1 नोंद
   *[other] { $count } नोंदी
}

journal.window.view.map.date.none = स्थान नाही

journal.window.view.map.date.one = नोंद

journal.window.view.map.date.other = नोंदी

journal.window.view.map.description = तुम्ही दररोज कुठे होतात आणि तुम्ही नाव दिलेली ठिकाणे

journal.window.view.map.keywords = स्थान, ठिकाणे, कुठे, gps, प्रवास, सहली

journal.window.view.map.label = नकाशा

journal.window.view.map.source = स्थान चालू केल्यावर तुमच्या फोनवरील solstone ॲपवरून

journal.window.view.memories.date.holds = नोंदी आहेत

journal.window.view.memories.description = तुमच्या जर्नलमधील एका दिवसाचे फोटो, संभाषणे आणि ठिकाणे

journal.window.view.memories.keywords = ट्रान्सक्रिप्ट, दिवस, टाइमलाइन, फोटो, संभाषणे, ठिकाणे, ऑडिओ, स्क्रीन, रेकॉर्डिंग, बोलणे, आवाज

journal.window.view.memories.label = आठवणी

journal.window.view.memories.source = तुमच्या डिव्हाइस आणि इंपोर्टमधून

journal.window.view.more.label = अधिक

journal.window.view.network.description = फोन किंवा कॉम्प्युटर पेअर करा, आणि तुमची डिव्हाइस तुमच्या जर्नलपर्यंत कशी पोहोचतात ते पहा

journal.window.view.network.keywords = डिव्हाइस, पेअर, फोन, कॉम्प्युटर, खाजगी, लिंक, qr, wifi, wi-fi, इंटरनेट, कनेक्शन, टॅबलेट

journal.window.view.network.label = नेटवर्क

journal.window.view.network.source = तुमची डिव्हाइस

journal.window.view.notifications.description = तुमच्या जर्नलमध्ये सेव्ह केलेली आठवड्याची सिंहावलोकने, ॲक्सेस सूचना आणि चेतावण्या वाचा.

journal.window.view.notifications.keywords = सूचना, अलर्ट, इतिहास, नोटिफिकेशन

journal.window.view.notifications.label = नोटिफिकेशन

journal.window.view.notifications.source = तुमच्या जर्नलमधून, अलर्ट बंद असतानाही

journal.window.view.search.description = तुमच्या संपूर्ण जर्नलमध्ये शब्द आणि वाक्ये शोधा

journal.window.view.search.keywords = शोध, शोधा, पहा

journal.window.view.search.label = शोधा

journal.window.view.search.source = तुमचे जर्नल ठेवत असलेले सर्वकाही

journal.window.view.settings.description = तुमचे प्रोफाइल, की, ट्रान्सक्रिप्शन, स्टोरेज आणि पैलू

journal.window.view.settings.keywords = प्रोफाइल, पैलू, की, स्टोरेज, कालावधी, ट्रान्सक्रिप्शन, पासवर्ड, साइन इन, भाषा, टाइम झोन, गोपनीयता, हटवा, ट्रॅश, लॉग

journal.window.view.settings.label = सेटिंग्ज

journal.window.view.sources.description = तुमच्या डिव्हाइसनी शेवटचे काही तुमच्या जर्नलमध्ये कधी जोडले.

journal.window.view.sources.keywords = स्रोत, डिव्हाइस, ऑडिओ, स्क्रीन, जोडले, मायक्रोफोन, कॅमेरा, ईमेल, ब्राउझर, फोन, गोपनीयता

journal.window.view.sources.label = स्रोत

journal.window.view.sources.source = तुमची पेअर केलेली डिव्हाइस

journal.window.view.speakers.date.count = { $quantity ->
    [one] 1 भाग
   *[other] { $count } भाग
}

journal.window.view.speakers.date.none = भाग नाहीत

journal.window.view.speakers.date.one = भाग

journal.window.view.speakers.date.other = भाग

journal.window.view.speakers.description = तुमच्या ऑडिओमधील आवाज: तुमचा शिकवा, इतरांना नावे द्या, कोणी काय म्हटले ते दुरुस्त करा

journal.window.view.speakers.keywords = आवाज, कोणी, म्हटले, वक्ता, वक्ते

journal.window.view.speakers.label = वक्ते

journal.window.view.speakers.source = तुम्ही शेअर केलेल्या ऑडिओमधील आवाज

journal.window.view.stats.description = तुमचे जर्नल किती माहिती ठेवते आणि किती प्रोसेसिंग झाले आहे

journal.window.view.stats.keywords = वापर, टोकन, डिस्क, तास, संख्या, स्टोरेज

journal.window.view.stats.label = आकडेवारी

journal.window.view.stats.source = तुमच्या जर्नलची स्वतःची मोजणी

journal.window.view.status.label = स्थिती

journal.window.view.support.description = अहवाल तयार करा किंवा तुम्ही तयार केलेल्याची स्थिती पहा

journal.window.view.support.keywords = मदत, अहवाल, समस्या, बग, संपर्क, प्रश्न

journal.window.view.support.label = सपोर्ट

journal.window.view.thinking.description = विचारप्रक्रिया कुठे होते आणि प्रत्येक फेरी

journal.window.view.thinking.keywords = मॉडेल, ai, प्रोसेसिंग, लोकल, claude, gemini, gpt, फेऱ्या, chatgpt, api की, गोपनीयता

journal.window.view.thinking.label = विचारप्रक्रिया

journal.window.view.thinking.source = तुमच्या जर्नलच्या कॉम्प्युटरवर, { $slot1 } चालवत असलेल्या गोपनीय प्रोसेसिंगवर, किंवा तुमच्या स्वतःच्या मॉडेलसोबत

journal.window.view.tiles.description = तुमच्या जर्नलमधील टाइल पहा, जोडा आणि व्यवस्थापित करा

journal.window.view.tiles.keywords = टाइल, वेब टाइल, व्ह्यू, ॲप्स, dasl

journal.window.view.tiles.label = टाइल

journal.window.view.tiles.source = Web Tiles या ओपन मानकावर आधारित

journal.window.view.transcripts.date.count = { $quantity ->
    [one] 1 भाग
   *[other] { $count } भाग
}

journal.window.view.transcripts.date.none = भाग नाहीत

journal.window.view.transcripts.date.one = भाग

journal.window.view.transcripts.date.other = भाग

journal.window.view.transcripts.description = काय म्हटले गेले आणि स्क्रीनवर काय होते, क्षणोक्षणी, ऑडिओसह

journal.window.view.transcripts.label = ट्रान्सक्रिप्ट

journal.window.view.transcripts.source = solstone ॲपमधून तुमच्या माइक आणि स्क्रीनवरून आणि इंपोर्टमधून

journal.window.view.year.description = संपूर्ण वर्ष एकत्र: प्रत्येक दिवस आणि आठवड्यानुसार प्रत्येक ठिकाण आणि नाव

journal.window.view.year.keywords = वर्षे, कॅलेंडर, ठिकाणे, लोक, नावे, आठवडे

journal.window.view.year.label = वर्ष

journal.window.view.year.source = तुमचे जर्नल जे ठेवते त्यावरून मोजलेले
