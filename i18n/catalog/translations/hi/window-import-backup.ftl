journal.window.backup.age.backup.failed.clock = बैकअप लेने की कोशिश विफल रही · { $recorded_at }

journal.window.backup.age.backup.failed.day = { $quantity ->
    [one] { $count } दिन पहले बैकअप लेने की कोशिश विफल रही
   *[other] { $count } दिन पहले बैकअप लेने की कोशिश विफल रही
    }

journal.window.backup.age.backup.failed.hour = { $quantity ->
    [one] { $count } घंटे पहले बैकअप लेने की कोशिश विफल रही
   *[other] { $count } घंटे पहले बैकअप लेने की कोशिश विफल रही
    }

journal.window.backup.age.backup.failed.minute = { $quantity ->
    [one] { $count } मिनट पहले बैकअप लेने की कोशिश विफल रही
   *[other] { $count } मिनट पहले बैकअप लेने की कोशिश विफल रही
    }

journal.window.backup.age.backup.failed.month = { $quantity ->
    [one] { $count } महीने पहले बैकअप लेने की कोशिश विफल रही
   *[other] { $count } महीने पहले बैकअप लेने की कोशिश विफल रही
    }

journal.window.backup.age.backup.failed.second = { $quantity ->
    [one] { $count } सेकंड पहले बैकअप लेने की कोशिश विफल रही
   *[other] { $count } सेकंड पहले बैकअप लेने की कोशिश विफल रही
    }

journal.window.backup.age.backup.failed.week = { $quantity ->
    [one] { $count } हफ़्ते पहले बैकअप लेने की कोशिश विफल रही
   *[other] { $count } हफ़्ते पहले बैकअप लेने की कोशिश विफल रही
    }

journal.window.backup.age.elapsed.clock = { $recorded_at }

journal.window.backup.age.elapsed.day = { $quantity ->
    [one] { $count } दिन पहले
   *[other] { $count } दिन पहले
    }

journal.window.backup.age.elapsed.hour = { $quantity ->
    [one] { $count } घंटे पहले
   *[other] { $count } घंटे पहले
    }

journal.window.backup.age.elapsed.minute = { $quantity ->
    [one] { $count } मिनट पहले
   *[other] { $count } मिनट पहले
    }

journal.window.backup.age.elapsed.month = { $quantity ->
    [one] { $count } महीने पहले
   *[other] { $count } महीने पहले
    }

journal.window.backup.age.elapsed.second = { $quantity ->
    [one] { $count } सेकंड पहले
   *[other] { $count } सेकंड पहले
    }

journal.window.backup.age.elapsed.week = { $quantity ->
    [one] { $count } हफ़्ते पहले
   *[other] { $count } हफ़्ते पहले
    }

journal.window.backup.capacity.gb = { $amount } { $unit }

journal.window.backup.capacity.gib = { $amount } { $unit }

journal.window.backup.capacity.mb = { $amount } { $unit }

journal.window.backup.capacity.mib = { $amount } { $unit }

journal.window.backup.consent.destination.backup.only.days =
    { $days_quantity ->
        [one] आपके जर्नल में { $days } दिन ({ $backup_size }) का डेटा सिर्फ़ उसी बैकअप में है।
       *[other] आपके जर्नल के { $days } दिन ({ $backup_size }) सिर्फ़ उसी बैकअप में हैं।
    }

journal.window.backup.consent.teardown.backup.only.days = { $days_quantity ->
        [one] { $days } दिन ({ $backup_size }) की पुरानी मूल प्रतियाँ सिर्फ़ आपके बैकअप में हैं, इसलिए आपका जर्नल अभी बैकअप नहीं मिटाएगा। पहले उन्हें रीस्टोर करें, फिर लौटकर अपना बैकअप बंद करें और मिटाएँ।
       *[other] { $days } दिनों ({ $backup_size }) की पुरानी मूल प्रतियाँ सिर्फ़ आपके बैकअप में हैं, इसलिए आपका जर्नल अभी बैकअप नहीं मिटाएगा। पहले उन्हें रीस्टोर करें, फिर लौटकर अपना बैकअप बंद करें और मिटाएँ।
    }

journal.window.backup.consent.teardown.hosted.backup.only.days = { $days_quantity ->
        [one] { $days } दिन ({ $backup_size }) की पुरानी मूल प्रतियाँ सिर्फ़ आपके बैकअप में हैं, इसलिए आपका जर्नल अभी बैकअप नहीं मिटाएगा। पहले उन्हें रीस्टोर करें, फिर लौटकर अपना बैकअप बंद करें और मिटाएँ। यहाँ बैकअप मिटाने से सेवा पोर्टल में कोई बदलाव नहीं होगा।
       *[other] { $days } दिनों ({ $backup_size }) की पुरानी मूल प्रतियाँ सिर्फ़ आपके बैकअप में हैं, इसलिए आपका जर्नल अभी बैकअप नहीं मिटाएगा। पहले उन्हें रीस्टोर करें, फिर लौटकर अपना बैकअप बंद करें और मिटाएँ। यहाँ बैकअप मिटाने से सेवा पोर्टल में कोई बदलाव नहीं होगा।
    }

journal.window.backup.copy.action.labels.backup.now = अभी बैकअप लें

journal.window.backup.copy.action.labels.cancel = रद्द करें

journal.window.backup.copy.action.labels.change.destination = बैकअप की जगह बदलें

journal.window.backup.copy.action.labels.check.cleanup = फिर जाँचें

journal.window.backup.copy.action.labels.cleanup.blocked = पुष्टि नहीं हो सकी कि जर्नल का एक काम रुका है। बैकअप की कार्रवाइयाँ जारी रखने से पहले यह काम रुकना ज़रूरी है।

journal.window.backup.copy.action.labels.cleanup.checking = बैकअप की उपलब्धता की जाँच जारी है

journal.window.backup.copy.action.labels.cleanup.contended = थोड़ी देर में फिर जाँचें।

journal.window.backup.copy.action.labels.cleanup.waiting = बैकअप की कार्रवाइयाँ प्रतीक्षा में हैं

journal.window.backup.copy.action.labels.confirm.rotated.key = नई कुंजी की पुष्टि करें

journal.window.backup.copy.action.labels.enable = बैकअप चालू करें

journal.window.backup.copy.action.labels.finish.cleanup = बैकअप रोकना पूरा करें

journal.window.backup.copy.action.labels.finish.task = काम रोकना पूरा करें

journal.window.backup.copy.action.labels.finishing.cleanup = बैकअप रुक रहा है…

journal.window.backup.copy.action.labels.finishing.task = काम रुक रहा है…

journal.window.backup.copy.action.labels.pause = बैकअप रोकें

journal.window.backup.copy.action.labels.resume = बैकअप फिर शुरू करें

journal.window.backup.copy.action.labels.rotate.key = रिकवरी कुंजी बदलें

journal.window.backup.copy.action.labels.save.destination = बैकअप की जगह सहेजें

journal.window.backup.copy.action.labels.save.retention = ये संख्याएँ सहेजें

journal.window.backup.copy.action.labels.start = शुरू करें

journal.window.backup.copy.action.labels.teardown = बैकअप बंद करें और मिटाएँ

journal.window.backup.copy.action.labels.try.again = फिर कोशिश करें

journal.window.backup.copy.action.labels.understand = मुझे समझ आ गया है

journal.window.backup.copy.action.labels.view.key = रिकवरी कुंजी देखें

journal.window.backup.copy.brand.lock = आपका जर्नल हमेशा निजी है, सिर्फ़ आपका।

journal.window.backup.copy.confirm.escape = कुंजी फिर देखें

journal.window.backup.copy.confirm.prompt = अभी लिखकर रखी गई रिकवरी कुंजी दर्ज करें।

journal.window.backup.copy.destination.edit.checking = बैकअप की जगह की जाँच जारी है…

journal.window.backup.copy.destination.edit.confirm.action = बैकअप की नई जगह इस्तेमाल करें

journal.window.backup.copy.destination.edit.confirm.days.unavailable = अभी यह जाँच नहीं हो पा रही कि आपके जर्नल के कितने दिन सिर्फ़ उस बैकअप में हैं।

journal.window.backup.copy.destination.edit.confirm.lead = आपका मौजूदा बैकअप बिना किसी बदलाव के वहीं रहेगा। जगह बदलने के बाद आपका जर्नल वहाँ न बैकअप लेगा, न उससे डेटा रीस्टोर करेगा।

journal.window.backup.copy.destination.edit.confirm.title = बैकअप के लिए नई जगह इस्तेमाल करें?

journal.window.backup.copy.destination.edit.keep.hint = मौजूदा क्रेडेंशियल रखने के लिए दोनों खाने खाली छोड़ें।

journal.window.backup.copy.destination.edit.lead = रिपॉज़िटरी, क्रेडेंशियल या दोनों बदलें। आपकी रिकवरी कुंजी वही रहेगी।

journal.window.backup.copy.destination.edit.no.change = बैकअप की जगह पहले से यही है।

journal.window.backup.copy.destination.edit.partial.credentials = मौजूदा क्रेडेंशियल रखने के लिए दोनों खाने खाली छोड़ें। वरना दोनों भरें।

journal.window.backup.copy.destination.edit.refusals.auth.failed = बैकअप की जगह पर क्रेडेंशियल स्वीकार नहीं हुए, इसलिए कुछ भी सहेजा नहीं गया। उन्हें जाँचें और फिर कोशिश करें।

journal.window.backup.copy.destination.edit.refusals.bucket.not.found = इन क्रेडेंशियल से उस नाम का बकेट नहीं खुलता, इसलिए कुछ भी सहेजा नहीं गया। रिपॉज़िटरी में बकेट का नाम जाँचें।

journal.window.backup.copy.destination.edit.refusals.destination.unchanged = बैकअप की जगह पहले से यही है।

journal.window.backup.copy.destination.edit.refusals.locked = वहाँ बैकअप व्यस्त है, इसलिए कुछ भी सहेजा नहीं गया। थोड़ी देर में फिर कोशिश करें।

journal.window.backup.copy.destination.edit.refusals.repository.key.refused = वहाँ पहले से ऐसा बैकअप है जिसे आपकी रिकवरी कुंजी नहीं खोल सकती, इसलिए कुछ भी सहेजा नहीं गया। कोई और जगह चुनें।

journal.window.backup.copy.destination.edit.refusals.timeout = बैकअप की जगह से समय पर जवाब नहीं मिला, इसलिए कुछ भी सहेजा नहीं गया। रिपॉज़िटरी और क्रेडेंशियल जाँचें, फिर कोशिश करें।

journal.window.backup.copy.destination.edit.refusals.unreachable = बैकअप की जगह नहीं खोली जा सकी, इसलिए कुछ भी सहेजा नहीं गया। रिपॉज़िटरी और क्रेडेंशियल जाँचें, फिर कोशिश करें।

journal.window.backup.copy.destination.edit.saved.credentials = सहेज लिया गया। नए क्रेडेंशियल से आपका बैकअप खुलता है।

journal.window.backup.copy.destination.edit.saved.existing = सहेज लिया गया। वहाँ पहले से मौजूद बैकअप स्टोरेज को आपका जर्नल खोल सकता है, इसलिए वही इस्तेमाल होगा। सहेजते समय यह जाँच नहीं होती कि उसमें पूरी कॉपी है या नहीं, इसलिए आपके पास जो भी दूसरी कॉपी है, उसे सँभालकर रखें।

journal.window.backup.copy.destination.edit.saved.new = सहेज लिया गया। वहाँ अभी तक कोई बैकअप नहीं था, इसलिए आपके जर्नल ने नया बैकअप सेट अप किया।

journal.window.backup.copy.destination.field.labels.access.key.id = एक्सेस कुंजी की ID

journal.window.backup.copy.destination.field.labels.b2.application.key = ऐप्लिकेशन कुंजी

journal.window.backup.copy.destination.field.labels.b2.key.id = कुंजी की ID

journal.window.backup.copy.destination.field.labels.backend = स्टोरेज का प्रकार

journal.window.backup.copy.destination.field.labels.repository = रिपॉज़िटरी

journal.window.backup.copy.destination.field.labels.secret.access.key = गुप्त एक्सेस कुंजी

journal.window.backup.copy.destination.modes.byo.desc = आपका बकेट, आपके क्रेडेंशियल। यही डिफ़ॉल्ट विकल्प है।

journal.window.backup.copy.destination.modes.byo.note = इस रास्ते में { $slot1 } कभी शामिल नहीं होता।

journal.window.backup.copy.destination.modes.byo.title = आपका अपना

journal.window.backup.copy.destination.modes.hosted.cta = बैकअप सेट अप करें →

journal.window.backup.copy.destination.modes.hosted.desc = डिवाइस से बाहर का हिस्सा { $slot1 } आपके लिए चलाता है।

journal.window.backup.copy.destination.modes.hosted.note = { $slot1 } के पास हमेशा सिर्फ़ ऐसी एन्क्रिप्टेड कॉपी रहती है जिसे डिवाइस से बाहर भेजने से पहले वहीं एन्क्रिप्ट किया गया हो।

journal.window.backup.copy.destination.modes.hosted.title = { $slot1 } के संचालन में

journal.window.backup.copy.destination.object.lock.summary = बकेट सेटअप के बारे में

journal.window.backup.copy.destination.object.lock.warning = बकेट पर Compliance मोड का Object Lock चालू न करें। इससे पुराने बैकअप और लॉक हटाने में रुकावट आती है। बदलाव रोकने हों, तो Governance मोड इस्तेमाल करें।

journal.window.backup.copy.destination.reason.labels.auth.failed = गंतव्य ने कुंजी या क्रेडेंशियल अस्वीकार कर दिए। गंतव्य का विवरण जाँचें और फिर कोशिश करें।

journal.window.backup.copy.destination.reason.labels.bucket.not.found = इन क्रेडेंशियल से उस नाम का बकेट नहीं खुलता। देखें कि रिपॉज़िटरी में बकेट का नाम है, स्टोरेज कुंजी का नाम नहीं। बकेट अभी नहीं है, तो पहले अपने स्टोरेज प्रदाता के पास बनाएँ।

journal.window.backup.copy.destination.reason.labels.locked = बैकअप की जगह अभी व्यस्त है। थोड़ी देर में फिर कोशिश करें।

journal.window.backup.copy.destination.reason.labels.repo.exists = बैकअप की जगह तक पहुँच है और सेटअप पहले से पूरा है।

journal.window.backup.copy.destination.reason.labels.repo.missing = बैकअप की जगह तक पहुँच है और सेटअप करना बाकी है।

journal.window.backup.copy.destination.reason.labels.timeout = बैकअप की जगह से समय पर जवाब नहीं मिला। थोड़ी देर में फिर कोशिश करें।

journal.window.backup.copy.destination.reason.labels.unreachable = बैकअप की जगह तक पहुँचा नहीं जा सका। उसकी जगह जाँचें और फिर कोशिश करें।

journal.window.backup.copy.destination.repository.hint = आपके बकेट की restic रिपॉज़िटरी, जैसे { $slot1 }

journal.window.backup.copy.educate.stakes = बैकअप रीस्टोर करने के लिए रिकवरी कुंजी चाहिए। साथ में या तो स्टोरेज का विवरण चाहिए या सेवा पोर्टल में साइन इन करना होगा। रिकवरी कुंजी खो गई तो कोई आपका बैकअप रीस्टोर नहीं कर पाएगा, { $slot1 } भी नहीं।

journal.window.backup.copy.error.intro = यह पूरा नहीं हो सका। फिर कोशिश करें, और अगर यह फिर हो, तो मदद लें।

journal.window.backup.copy.hosted.location.detail.summary = स्टोरेज की सटीक जगह

journal.window.backup.copy.hosted.location.label = { $slot1 } के संचालन में स्टोरेज

journal.window.backup.copy.hosted.manage.label = सेवा पोर्टल में अपना बैकअप संभालें →

journal.window.backup.copy.hosted.open.portal = सेवा पोर्टल खोलें

journal.window.backup.copy.hosted.setup.hint = इससे { $slot1 } के संचालन वाला एन्क्रिप्टेड बैकअप सेट अप होता है। सेवा पोर्टल में इसे चालू करना पूरा करें, फिर यहाँ लौटें। आपका जर्नल डिवाइस पर रहता है। { $slot2 } के संचालन वाले स्टोरेज में सिर्फ़ एन्क्रिप्टेड कॉपी जाती है, और { $slot3 } उसे कभी पढ़ नहीं सकता।

journal.window.backup.copy.intro.bullets.item1 = डिवाइस से बाहर भेजने से पहले वहीं एन्क्रिप्ट किया गया

journal.window.backup.copy.intro.bullets.item2 = हमेशा वैकल्पिक

journal.window.backup.copy.intro.bullets.item3 = कभी भी मिटाएँ

journal.window.backup.copy.intro.optional = आपका जर्नल आपके डिवाइस पर रहता है। बैकअप वैकल्पिक है।

journal.window.backup.copy.intro.steps = रिकवरी कुंजी सहेजें, फिर एन्क्रिप्टेड बैकअप की जगह चुनें। रीस्टोर करने के लिए कुंजी के साथ स्टोरेज का विवरण चाहिए। अगर स्टोरेज { $slot1 } चलाता है, तो उसकी जगह सेवा पोर्टल में साइन इन चाहिए।

journal.window.backup.copy.intro.subtitle = अपने जर्नल की एन्क्रिप्टेड कॉपी किसी सुरक्षित जगह बनाएँ। इसे सिर्फ़ आप पढ़ सकते हैं।

journal.window.backup.copy.intro.title = एन्क्रिप्टेड बैकअप

journal.window.backup.copy.key.clipboard.caveat = कॉपी करने पर रिकवरी कुंजी क्लिपबोर्ड में जाती है। कुंजी सहेजने के बाद क्लिपबोर्ड खाली करें।

journal.window.backup.copy.key.continue = जारी रखें

journal.window.backup.copy.key.copy.failed = रिकवरी कुंजी कॉपी नहीं हो सकी। जारी रखने से पहले उसे फ़ाइल में सहेजें या लिखकर रखें।

journal.window.backup.copy.key.copy.label = कॉपी करें

journal.window.backup.copy.key.pm.caution = रिकवरी कुंजी सिर्फ़ ऐसे पासवर्ड मैनेजर में रखें जिस पर आपको भरोसा हो। { $slot1 } किसी खास मैनेजर की सिफ़ारिश नहीं करता।

journal.window.backup.copy.key.save.failed = रिकवरी कुंजी सहेजी नहीं जा सकी। जारी रखने से पहले उसे कॉपी करें या लिखकर रखें।

journal.window.backup.copy.key.save.key = रिकवरी कुंजी सहेजें

journal.window.backup.copy.key.theft.honesty = जिसके पास आपकी रिकवरी कुंजी है, वह बैकअप में सब कुछ पढ़ सकता है। इसे मास्टर पासवर्ड की तरह रखें।

journal.window.backup.copy.management.destructive.action = बैकअप बंद करें और मिटाएँ

journal.window.backup.copy.management.destructive.caption = इससे आपका एन्क्रिप्टेड बैकअप मिट जाएगा और नए बैकअप लेना बंद होगा। आपका जर्नल जैसा है वैसा रहेगा।

journal.window.backup.copy.management.pause.caption = फिर शुरू करने तक बैकअप, नमूना जाँच, सफ़ाई और मीडिया दूसरी जगह ले जाने का काम रुक जाता है। बैकअप, कुंजियाँ और इतिहास वैसे ही रहते हैं।

journal.window.backup.copy.management.pause.title = बैकअप रोकें

journal.window.backup.copy.management.paused.body = फिर शुरू करने तक कोई बैकअप नहीं लिया जाएगा। आपका बैकअप जैसा है वैसा रहेगा।

journal.window.backup.copy.management.paused.hosted.note = रोकने से सेवा पोर्टल में एन्क्रिप्टेड बैकअप बंद नहीं होता।

journal.window.backup.copy.management.paused.title = बैकअप रुका है

journal.window.backup.copy.management.retention.hint = आपका जर्नल हर घंटे, दिन, हफ़्ते और महीने की सबसे नई कॉपी इन संख्याओं तक रखता है। सफ़ाई से बाकी कॉपियाँ हट सकती हैं।

journal.window.backup.copy.management.retention.labels.daily = हर दिन

journal.window.backup.copy.management.retention.labels.hourly = हर घंटे

journal.window.backup.copy.management.retention.labels.monthly = हर महीने

journal.window.backup.copy.management.retention.labels.weekly = हर हफ़्ते

journal.window.backup.copy.management.rotate.confirm.action = कुंजी बदलें

journal.window.backup.copy.management.rotate.confirm.body = जाने से पहले अगली स्क्रीन पर नई कुंजी सहेजें और उसकी पुष्टि करें। पुरानी कुंजी बदल जाने के बाद, अगला बैकअप पूरा होने तक दोनों में से कोई भी कुंजी नए कंप्यूटर पर आपका जर्नल रीस्टोर नहीं कर सकती। अगर बैकअप रुका है, तो नया बैकअप लेने के लिए उसे फिर शुरू करें।

journal.window.backup.copy.management.rotate.confirm.cancel = मौजूदा कुंजी रखें

journal.window.backup.copy.management.rotate.confirm.title = अपनी रिकवरी कुंजी बदलें?

journal.window.backup.copy.management.rotate.key.caption = कुंजी बदलने के बाद, पुरानी कुंजी से आपका बैकअप रीस्टोर नहीं होगा। यहाँ नई कुंजी बनाने के लिए पुरानी कुंजी की ज़रूरत नहीं है। आपका बैकअप जैसा है वैसा रहेगा, और अगला बैकअप सिर्फ़ नई चीज़ें जोड़ेगा। अगर आपने किसी पहले के स्टोरेज पर कोई बैकअप छोड़ा है, तो उस समय की कुंजी सहेजकर रखें।

journal.window.backup.copy.management.rotate.key.summary = अपनी रिकवरी कुंजी बदलें

journal.window.backup.copy.management.status.labels.backup.attempt.unknown = बैकअप की सबसे हाल की कोशिश की जानकारी नहीं है।

journal.window.backup.copy.management.status.labels.backup.history.note = यह पुराना नतीजा है। इससे यह पुष्टि नहीं होती कि बैकअप की मौजूदा जगह पर क्या रखा है या उसकी पुष्टि हो चुकी है।

journal.window.backup.copy.management.status.labels.backup.history.unknown = आखिरी सफल बैकअप की जानकारी नहीं है।

journal.window.backup.copy.management.status.labels.destination = आपके बैकअप की जगह

journal.window.backup.copy.management.status.labels.disabled = बंद

journal.window.backup.copy.management.status.labels.enabled = चालू

journal.window.backup.copy.management.status.labels.last.backup = बैकअप की सबसे हाल की कोशिश

journal.window.backup.copy.management.status.labels.last.prune = आखिरी सफ़ाई

journal.window.backup.copy.management.status.labels.last.successful.backup = आखिरी सफल बैकअप

journal.window.backup.copy.management.status.labels.last.verification = आखिरी नमूना जाँच

journal.window.backup.copy.management.status.labels.not.available = अभी उपलब्ध नहीं

journal.window.backup.copy.management.status.labels.not.yet = अभी तक नहीं

journal.window.backup.copy.management.status.labels.retention = कितनी कॉपियाँ रखनी हैं

journal.window.backup.copy.management.status.labels.setup = अपनी रिकवरी कुंजी सेट अप करें

journal.window.backup.copy.management.teardown.cancel.action = बैकअप रखें

journal.window.backup.copy.management.teardown.confirm.action = बैकअप मिटाएँ

journal.window.backup.copy.management.teardown.confirm.prompt = पुष्टि करने के लिए delete टाइप करें

journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead = आपका जर्नल यह नहीं जाँच सका कि कोई पुरानी मूल प्रति सिर्फ़ इसी बैकअप में है या नहीं। कुछ भी मिटाने से पहले वह फिर जाँचता है, और अगर उसे ऐसी कोई प्रति दिखे जो शायद सिर्फ़ वहीं हो, या वह तब भी जाँच न सके, तो रुक जाता है। नहीं तो, इससे आपका एन्क्रिप्टेड बैकअप हमेशा के लिए मिट जाएगा और नए बैकअप बंद हो जाएँगे। आपका जर्नल जैसा है वैसा रहेगा। यहाँ बैकअप मिटाने से सेवा पोर्टल में कोई बदलाव नहीं होगा।

journal.window.backup.copy.management.teardown.gate.hosted.zero.lead = इससे आपका एन्क्रिप्टेड बैकअप हमेशा के लिए मिट जाएगा और नए बैकअप लेना बंद होगा। आपका जर्नल जैसा है वैसा रहेगा। यहाँ बैकअप मिटाने से सेवा पोर्टल में कोई बदलाव नहीं होगा।

journal.window.backup.copy.management.teardown.gate.unavailable.lead = आपका जर्नल यह नहीं जाँच सका कि कोई पुरानी मूल प्रति सिर्फ़ इसी बैकअप में है या नहीं। कुछ भी मिटाने से पहले वह फिर जाँचता है, और अगर उसे ऐसी कोई प्रति दिखे जो शायद सिर्फ़ वहीं हो, या वह तब भी जाँच न सके, तो रुक जाता है। नहीं तो, इससे आपका एन्क्रिप्टेड बैकअप मिट जाएगा और नए बैकअप बंद हो जाएँगे, हालाँकि पुराने वर्शन या लॉक की गई कॉपियाँ आपके स्टोरेज प्रदाता के पास तब तक रह सकती हैं जब तक उन्हें वहाँ से हटाया न जाए। आपका जर्नल जैसा है वैसा रहेगा।

journal.window.backup.copy.management.teardown.gate.zero.lead = इससे आपका एन्क्रिप्टेड बैकअप मिट जाएगा और नए बैकअप लेना बंद होगा। पुराने वर्शन या लॉक की गई कॉपियाँ आपके स्टोरेज प्रदाता के पास तब तक रह सकती हैं जब तक आप उन्हें वहाँ से नहीं हटाते। आपका जर्नल जैसा है वैसा रहेगा।

journal.window.backup.copy.management.teardown.hosted.done = बैकअप बंद है और मिट गया है। एन्क्रिप्टेड बैकअप को सेवा पोर्टल में संभालें।

journal.window.backup.copy.management.teardown.restore.first.action = पहले पुरानी मूल प्रतियाँ रीस्टोर करें

journal.window.backup.copy.offload.action.error = मीडिया दूसरी जगह ले जाने का काम इसे पूरा नहीं कर सका। फिर कोशिश करें, और अगर यह फिर हो, तो मदद लें।

journal.window.backup.copy.offload.actions.check.preparation = तैयारी जाँचें

journal.window.backup.copy.offload.actions.disable = मीडिया दूसरी जगह ले जाना बंद करें

journal.window.backup.copy.offload.actions.enable = मीडिया दूसरी जगह ले जाना चालू करें

journal.window.backup.copy.offload.actions.prepare = कॉपियाँ तैयार करें

journal.window.backup.copy.offload.actions.restore.day = इस दिन का डेटा रीस्टोर करें

journal.window.backup.copy.offload.actions.review.originals = मूल प्रतियों की समीक्षा करें

journal.window.backup.copy.offload.actions.save = सीमाएँ सहेजें

journal.window.backup.copy.offload.backup.only.label = सिर्फ़ बैकअप में रखा गया

journal.window.backup.copy.offload.disable.note = पुरानी मूल प्रतियों को हटाने के लिए सूचीबद्ध करना बंद हो जाता है। जो पुरानी मूल प्रतियाँ पहले से बैकअप में हैं, वे जहाँ हैं वहीं रहती हैं।

journal.window.backup.copy.offload.enable.hint = चुनें कि बैकअप की नमूना जाँच सफल होने के बाद पुराने मीडिया में से कितना आपके जर्नल के कंप्यूटर से दूसरी जगह जा सकता है।

journal.window.backup.copy.offload.help.budget.gb = बैकअप हो चुकी पुरानी मूल प्रतियों को हटाने की सूची में रखने से पहले, आपके जर्नल के कंप्यूटर पर मूल मीडिया (ऑडियो, वीडियो और स्क्रीन फ़्रेम) के लिए अधिकतम जगह।

journal.window.backup.copy.offload.help.floor.gb = आपके जर्नल की ड्राइव पर रखी जाने वाली न्यूनतम खाली जगह।

journal.window.backup.copy.offload.invalid.limits = हर सीमा के लिए शून्य से बड़ी संख्या दर्ज करें, फिर सहेजें।

journal.window.backup.copy.offload.labels.budget.gb = मूल मीडिया की स्टोरेज सीमा

journal.window.backup.copy.offload.labels.budget.short = स्टोरेज सीमा

journal.window.backup.copy.offload.labels.days = दूसरी जगह भेजे गए दिन

journal.window.backup.copy.offload.labels.device.free = खाली जगह

journal.window.backup.copy.offload.labels.device.total = कुल जगह

journal.window.backup.copy.offload.labels.floor.gb = कम से कम इतनी जगह खाली रखें

journal.window.backup.copy.offload.labels.floor.short = न्यूनतम

journal.window.backup.copy.offload.labels.known = अब तक की गिनती

journal.window.backup.copy.offload.labels.last.completed = आखिरी बार पूरा हुआ

journal.window.backup.copy.offload.labels.last.offload = आखिरी बार दूसरी जगह भेजा गया

journal.window.backup.copy.offload.labels.last.restore = आखिरी रीस्टोर

journal.window.backup.copy.offload.labels.last.verify = आखिरी नमूना जाँच

journal.window.backup.copy.offload.labels.raw.media = आपके जर्नल के कंप्यूटर पर मूल मीडिया

journal.window.backup.copy.offload.labels.under.one.mb = 1 { $slot1 } से कम

journal.window.backup.copy.offload.labels.under.one.mib = 1 { $slot1 } से कम

journal.window.backup.copy.offload.messages.degraded = बैकअप में क्या है, इसका कुछ रिकॉर्ड पढ़ा नहीं जा सका। इन दिनों में दिखाई गई मात्रा से ज़्यादा डेटा हो सकता है।

journal.window.backup.copy.offload.messages.empty.days = अभी कोई मीडिया दूसरी जगह नहीं भेजा गया।

journal.window.backup.copy.offload.messages.incomplete = मीडिया के कुछ कुल उपलब्ध नहीं हैं।

journal.window.backup.copy.offload.messages.saved = सहेज लिया गया

journal.window.backup.copy.offload.not.ready = मीडिया दूसरी जगह ले जाने से पहले एन्क्रिप्टेड बैकअप चालू करें और रिकवरी कुंजी की पुष्टि करें।

journal.window.backup.copy.offload.paused.enable.note = मीडिया दूसरी जगह ले जाना चालू करने के लिए बैकअप फिर शुरू करें।

journal.window.backup.copy.offload.paused.note = बैकअप के साथ मीडिया दूसरी जगह ले जाना भी रुका है। फिर शुरू करने तक कोई मीडिया आपके जर्नल के कंप्यूटर से नहीं जाएगा।

journal.window.backup.copy.offload.preparation.checking = तैयारी की जाँच जारी है…

journal.window.backup.copy.offload.preparation.failed = तैयारी पर ध्यान देने की ज़रूरत है। मीडिया दूसरी जगह ले जाने का सबसे हाल का नतीजा देखें।

journal.window.backup.copy.offload.preparation.finished = मीडिया दूसरी जगह ले जाने का सबसे हाल का नतीजा और प्रस्तावित मूल प्रतियाँ देखें।

journal.window.backup.copy.offload.preparation.pending = आखिरी नतीजा उपलब्ध नहीं है। फिर जाँचें।

journal.window.backup.copy.offload.preparation.unavailable = अभी तैयारी की पुष्टि नहीं हो पा रही है। दोबारा शुरू करने से पहले फिर जाँचें।

journal.window.backup.copy.offload.prepare.hint = समीक्षा के लिए एन्क्रिप्टेड कॉपियाँ तैयार करें। मूल प्रतियों वाले व्यू में चुनें कि किन मूल प्रतियों को हटाना है।

journal.window.backup.copy.offload.reason.unavailable = यहाँ वजह उपलब्ध नहीं है।

journal.window.backup.copy.offload.restore.reason.labels.archive.unbound = आपका जर्नल नहीं बता सकता कि कुछ फ़ाइलें किस बैकअप में हैं, इसलिए वे रीस्टोर नहीं हुईं।

journal.window.backup.copy.offload.restore.reason.labels.auth.failed = आपका जर्नल जिस कुंजी का इस्तेमाल करता है, उससे आपका बैकअप नहीं खुल सका।

journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready = आपका बैकअप सेट अप नहीं है, इसलिए उससे कुछ भी रीस्टोर नहीं किया जा सकता।

journal.window.backup.copy.offload.restore.reason.labels.failed = मीडिया रीस्टोर पूरा होने से पहले रुक गया।

journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space = मीडिया रीस्टोर करने से पहले आपके जर्नल के कंप्यूटर पर और खाली जगह चाहिए।

journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded = आपके बैकअप में क्या है, इसका कुछ रिकॉर्ड पढ़ा नहीं जा सका, इसलिए आपका जर्नल नहीं बता सकता कि क्या रीस्टोर करना है।

journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed = आपके जर्नल के पुराने वर्शन ने जो मीडिया दूसरी जगह भेजा था, उसकी बैकअप कॉपी पढ़ी नहीं जा सकी, इसलिए उसे रीस्टोर नहीं किया गया।

journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held = आपके जर्नल के पुराने वर्शन ने जो मीडिया दूसरी जगह भेजा था, उसका बैकअप से मिलान नहीं हो सका, इसलिए उसे रीस्टोर नहीं किया गया।

journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed = आपके जर्नल के पुराने वर्शन ने जो मीडिया दूसरी जगह भेजा था, उसकी बैकअप कॉपी रिकॉर्ड से मेल नहीं खाती थी, इसलिए उसे रीस्टोर नहीं किया गया।

journal.window.backup.copy.offload.restore.reason.labels.locked = आपका जर्नल या आपका बैकअप व्यस्त था, इसलिए मीडिया रीस्टोर रुक गया। कुछ मिनट बाद फिर कोशिश करें, और अगर यह फिर हो, तो मदद लें।

journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore = मीडिया रीस्टोर पूरा हुआ, लेकिन एक फ़ाइल अब भी नहीं मिली।

journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore = उस दिन का कोई डेटा रीस्टोर करने के लिए नहीं है।

journal.window.backup.copy.offload.restore.reason.labels.repo.missing = आपके जर्नल को गंतव्य पर आपका बैकअप नहीं मिला।

journal.window.backup.copy.offload.restore.reason.labels.restore.conflict = इस मीडिया के कुछ हिस्से की जगह पहले से एक अलग फ़ाइल है। वहाँ की फ़ाइल रखी गई और बैकअप की कॉपी रीस्टोर नहीं की गई।

journal.window.backup.copy.offload.restore.reason.labels.restore.held = आपका जर्नल मीडिया रीस्टोर आगे नहीं बढ़ा सका।

journal.window.backup.copy.offload.restore.reason.labels.restore.not.published = इस बार कुछ मीडिया जर्नल में वापस नहीं रखा जा सका और उसकी जगह कुछ नहीं रखा गया। बाद में फिर कोशिश करें।

journal.window.backup.copy.offload.restore.reason.labels.segment.missing = कुछ फ़ाइलें जिस रिकॉर्डिंग से जुड़ी हैं, वह अब आपके जर्नल में नहीं है, इसलिए वे रीस्टोर नहीं हुईं।

journal.window.backup.copy.offload.restore.reason.labels.timeout = आपके बैकअप ने जवाब देने में बहुत देर लगाई, इसलिए मीडिया रीस्टोर रुक गया।

journal.window.backup.copy.offload.restore.reason.labels.verification.failed = रीस्टोर किया गया मीडिया बैकअप के चेकसम से मेल नहीं खाता।

journal.window.backup.copy.offload.restore.report.dispositions.already.present = पहले से आपके जर्नल में है

journal.window.backup.copy.offload.restore.report.dispositions.conflict = मौजूदा फ़ाइल रखी गई

journal.window.backup.copy.offload.restore.report.dispositions.published = रीस्टोर हो गया

journal.window.backup.copy.offload.restore.report.dispositions.unattempted = कोशिश नहीं हुई

journal.window.backup.copy.offload.restore.report.dispositions.unverified = नतीजे की पुष्टि नहीं हुई

journal.window.backup.copy.offload.restore.report.files = फ़ाइलों के नतीजे

journal.window.backup.copy.offload.restore.report.held = अब भी ध्यान देने की ज़रूरत है

journal.window.backup.copy.offload.result.labels.error = विफल

journal.window.backup.copy.offload.result.labels.ok = पूरा हुआ

journal.window.backup.copy.offload.result.labels.partial = कुछ हिस्सा पूरा हुआ

journal.window.backup.copy.offload.result.labels.skipped = नहीं चला

journal.window.backup.copy.offload.result.labels.stalled = पूरा नहीं हो सका

journal.window.backup.copy.offload.result.labels.unknown = नतीजा उपलब्ध नहीं

journal.window.backup.copy.offload.stakes = इसके बाद पुराने दिनों का डेटा सिर्फ़ बैकअप में रहेगा। रिकवरी कुंजी खो गई तो कोई उसे वापस नहीं ला पाएगा, { $slot1 } भी नहीं।

journal.window.backup.copy.offload.stakes.v2 = इसके बाद मीडिया दूसरी जगह ले जाने की सुविधा पुरानी मूल प्रतियों को मूल प्रतियों वाले पेज पर दिखाती है। वहाँ आपकी मंज़ूरी मिलने तक आपके जर्नल के कंप्यूटर से कुछ नहीं हटता। उसके बाद इकलौती कॉपी आपके एन्क्रिप्टेड बैकअप में रहती है, और उसे सिर्फ़ आपकी रिकवरी कुंजी खोल सकती है।

journal.window.backup.copy.offload.stall.reason.labels.archive.failed = मीडिया दूसरी जगह ले जाने का काम आपके बैकअप में पुरानी मूल प्रतियाँ नहीं जोड़ सका।

journal.window.backup.copy.offload.stall.reason.labels.backup.failing = मीडिया दूसरी जगह ले जाने से पहले एन्क्रिप्टेड बैकअप की हाल की एक सफल कॉपी चाहिए।

journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready = मीडिया दूसरी जगह ले जाने से पहले एन्क्रिप्टेड बैकअप का सेटअप पूरा होना चाहिए।

journal.window.backup.copy.offload.stall.reason.labels.confirm.failed = मीडिया दूसरी जगह ले जाने का काम यह पुष्टि नहीं कर सका कि आपके बैकअप में क्या है।

journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed = मीडिया दूसरी जगह ले जाने का काम आपका बैकअप नहीं पढ़ सका।

journal.window.backup.copy.offload.stall.reason.labels.locked = मीडिया दूसरी जगह ले जाने के लिए बैकअप का रखरखाव पूरा होने की प्रतीक्षा है।

journal.window.backup.copy.offload.stall.reason.labels.unexpected.error = किसी अनपेक्षित वजह से मीडिया दूसरी जगह ले जाने का काम रुक गया।

journal.window.backup.copy.offload.stall.reason.labels.verification.failed = बैकअप की पिछली नमूना जाँच विफल रही। मीडिया दूसरी जगह ले जाने का काम सफल जाँच की प्रतीक्षा करेगा।

journal.window.backup.copy.offload.stall.reason.labels.verification.missing = मीडिया दूसरी जगह ले जाने से पहले बैकअप की नमूना जाँच सफल होना ज़रूरी है।

journal.window.backup.copy.offload.stall.reason.labels.verification.overdue = बैकअप की नमूना जाँच समय पर नहीं हुई। मीडिया दूसरी जगह ले जाने का काम नई जाँच की प्रतीक्षा करेगा।

journal.window.backup.copy.offload.stalled.lead = दूसरी जगह ले जाने का काम पूरा नहीं हो सका।

journal.window.backup.copy.offload.title = मीडिया दूसरी जगह ले जाना

journal.window.backup.copy.offload.unavailable.lead = अभी दूसरी जगह ले जाने की स्थिति नहीं पढ़ी जा सकती।

journal.window.backup.copy.offload.unsupported = इस जर्नल के लिए मीडिया दूसरी जगह ले जाने की सुविधा उपलब्ध नहीं है।

journal.window.backup.copy.offload.verification.integrity.failed = बैकअप की कॉपी अखंडता जाँच में विफल रही और खराब हो सकती है।

journal.window.backup.copy.operation.reason.labels.auth.failed = उस रिकवरी कुंजी से बैकअप नहीं खुला। पहले कुंजी जाँचें, फिर बैकअप की जगह का विवरण।

journal.window.backup.copy.operation.reason.labels.backup.busy = बैकअप का एक और काम पहले से चल रहा है। थोड़ी देर में फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.backup.not.confirmed = बैकअप चालू करने से पहले अपनी रिकवरी कुंजी की पुष्टि करें।

journal.window.backup.copy.operation.reason.labels.backup.only.held = कुछ मीडिया की इकलौती कॉपी बैकअप में है, इसलिए बैकअप में कोई बदलाव नहीं हुआ। पहले सब कुछ रीस्टोर करें, फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.backup.only.unplaced = आपके बैकअप में कुछ पुराने मीडिया की इकलौती कॉपी है जो जर्नल की किसी रिकॉर्डिंग से मेल नहीं खाती, इसलिए उसे रीस्टोर नहीं किया जा सकता और बैकअप में कोई बदलाव नहीं हुआ। अगर जर्नल दूसरी जगह ले जाया गया या उसकी कॉपी बनी थी, तो छूटे दिन वापस लाएँ, फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.backup.operation.failed = यह पूरा नहीं हो सका। फिर कोशिश करें, और अगर यह फिर हो, तो मदद लें।

journal.window.backup.copy.operation.reason.labels.backup.paused = बैकअप रुका है। उसे फिर शुरू करें, फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.backup.unavailable = बैकअप सेवा तक पहुँचा नहीं जा सका। उसे शुरू करें, फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.body.rebuild.failed = आपका जर्नल रीस्टोर हो गया, लेकिन उससे शरीर के डेटा का इतिहास फिर से नहीं बन सका। रीस्टोर की प्रक्रिया पूरी नहीं हुई।

journal.window.backup.copy.operation.reason.labels.broker.error = एन्क्रिप्टेड बैकअप से इस्तेमाल करने लायक सेटिंग्स नहीं मिलीं। थोड़ी देर में फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.broker.unreachable = एन्क्रिप्टेड बैकअप तक पहुँचा नहीं जा सका। कनेक्शन जाँचें, फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.cleanup.pending = पुष्टि नहीं हो सकी कि बैकअप का काम रुका है। बैकअप की दूसरी कार्रवाइयाँ प्रतीक्षा में हैं।

journal.window.backup.copy.operation.reason.labels.destination.unsupported = आपके बैकअप की सेटिंग्स अधूरी हैं, इसलिए आपका जर्नल उस तक नहीं पहुँच सकता, और बैकअप में कोई बदलाव नहीं किया गया। इसके लिए मदद लें।

journal.window.backup.copy.operation.reason.labels.expired = अनुमति मिलने में बहुत देर लगी। फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.failed = यह पूरा नहीं हो सका। फिर कोशिश करें, और अगर यह फिर हो, तो मदद लें।

journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive = सेवा पोर्टल में एन्क्रिप्टेड बैकअप चालू करें, फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.incomplete = बैकअप की कार्रवाई पूरी नहीं हुई। फिर कोशिश कर सकते हैं।

journal.window.backup.copy.operation.reason.labels.integrity.failed = आपका जर्नल रीस्टोर हो गया, लेकिन बैकअप कॉपी अखंडता जाँच में विफल रही और खराब हो सकती है।

journal.window.backup.copy.operation.reason.labels.integrity.unverified = आपका जर्नल रीस्टोर हो गया, लेकिन बाद की जाँच से यह पुष्टि नहीं हो सकी कि बैकअप सही-सलामत है।

journal.window.backup.copy.operation.reason.labels.invalid.config.value = 0 या उससे बड़ी पूर्ण संख्याएँ डालें, फिर सहेजें।

journal.window.backup.copy.operation.reason.labels.invalid.key = उस रिकवरी कुंजी से बैकअप नहीं खुला। सहेजी गई कॉपी से कुंजी दोबारा दर्ज करें।

journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state = बैकअप सेटअप का मौजूदा चरण पूरा करें, फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.invalid.request.value = बैकअप की जगह का विवरण जाँचें और फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.locked = बैकअप की जगह अभी व्यस्त है। थोड़ी देर में फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.malformed = जवाब पढ़ा नहीं जा सका। अपना जर्नल अपडेट करें, फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.missing.required.field = ज़रूरी खाने भरें, फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.network.error = सेवा पोर्टल तक पहुँचा नहीं जा सका। अपना कनेक्शन जाँचें, फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.offload.record.unavailable = कौन-सा मीडिया बैकअप में भेजा गया था, उसका रिकॉर्ड नहीं मिला या पढ़ा नहीं जा सका। इसलिए बैकअप में कोई बदलाव नहीं हुआ। अगर जर्नल दूसरी जगह ले गए या उसकी कॉपी बनाई थी, तो उसका health फ़ोल्डर वापस लाएँ और फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch = यह आपकी रिकवरी कुंजी से मेल नहीं खाता। सहेजी गई कॉपी से कुंजी दोबारा दर्ज करें।

journal.window.backup.copy.operation.reason.labels.repo.missing = उस जगह पर बैकअप की कोई रिपॉज़िटरी नहीं मिली।

journal.window.backup.copy.operation.reason.labels.repository.unsupported = रिपॉज़िटरी चुने गए स्टोरेज के प्रकार के मुताबिक { $slot1 } या { $slot2 } से शुरू होनी चाहिए, जैसे { $slot3 } या { $slot4 }।

journal.window.backup.copy.operation.reason.labels.restore.prepare.expired = अनुमति मिलने में बहुत देर लगी। फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid = बैकअप सूची पढ़ी नहीं जा सकी, या वह बैकअप अब इसमें नहीं है। फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous = एक से ज़्यादा बैकअप मेल खाए, इसलिए कोई भी रीस्टोर नहीं हुआ। फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.storage.unreached = आपका बैकअप बंद करने और मिटाने का काम रुक गया, और इस कोशिश में कुछ नहीं मिटा। फिर कोशिश करें, और अगर यह बार-बार रुके तो अपना कनेक्शन और बैकअप का स्टोरेज जाँचें।

journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable = आपके जर्नल के साथ आने वाला बैकअप प्रोग्राम इस्तेमाल नहीं किया जा सकता, इसलिए बैकअप में कोई बदलाव नहीं किया गया। अपने जर्नल का कंप्यूटर रीस्टार्ट करें, फिर कोशिश करें। अगर उससे मदद न मिले, तो अपना जर्नल फिर इंस्टॉल करें।

journal.window.backup.copy.operation.reason.labels.timeout = बैकअप की जगह से समय पर जवाब नहीं मिला। थोड़ी देर में फिर कोशिश करें।

journal.window.backup.copy.phase.labels.cleanup.pending = बैकअप पर ध्यान देने की ज़रूरत है

journal.window.backup.copy.phase.labels.degraded = रीस्टोर हुआ, सत्यापन नहीं हुआ

journal.window.backup.copy.phase.labels.done = हो गया

journal.window.backup.copy.phase.labels.empty = अभी सेटअप नहीं हुआ

journal.window.backup.copy.phase.labels.error = पूरा नहीं हो सका

journal.window.backup.copy.phase.labels.loading = लोड हो रहा है…

journal.window.backup.copy.phase.labels.refused = रीस्टोर उपलब्ध नहीं था

journal.window.backup.copy.phase.labels.restoring = आपके जर्नल का रीस्टोर जारी है…

journal.window.backup.copy.phase.labels.rotating = नई रिकवरी कुंजी बन रही है…

journal.window.backup.copy.phase.labels.setting.up = आपके बैकअप का सेटअप जारी है…

journal.window.backup.copy.phase.labels.tearing.down = पहले जाँच जारी है, फिर बंद किया जाएगा…

journal.window.backup.copy.restore.expectation = ज़्यादा डेटा रीस्टोर करने में समय लग सकता है। इस दौरान यह पेज खुला छोड़ सकते हैं।

journal.window.backup.copy.restore.hosted.byo.desc = स्टोरेज आपका है और उस तक आपके दिए क्रेडेंशियल से पहुँचा जाता है।

journal.window.backup.copy.restore.hosted.choose.lane = जिस एन्क्रिप्टेड कॉपी से रीस्टोर करना है, वह कहाँ है?

journal.window.backup.copy.restore.hosted.errors.auth.failed = उस रिकवरी कुंजी से बैकअप नहीं खुला। कुंजी जाँचें, फिर से साइन इन करने की कोशिश करें।

journal.window.backup.copy.restore.hosted.errors.cancelled = रीस्टोर रद्द हुआ। फिर कोशिश कर सकते हैं।

journal.window.backup.copy.restore.hosted.key.label = आपकी रिकवरी कुंजी

journal.window.backup.copy.restore.hosted.key.reassurance = यह जर्नल आपकी कुंजी इस्तेमाल करता है और उसे { $slot1 } को कभी नहीं भेजता।

journal.window.backup.copy.restore.hosted.operated.desc = { $slot1 } के संचालन वाला स्टोरेज, जिस तक सेवा पोर्टल से पहुँचते हैं।

journal.window.backup.copy.restore.hosted.popup.preflight.failed = साइन इन की विंडो नहीं खुली। फिर कोशिश करें और देखें कि ब्राउज़र ने उसे रोका तो नहीं।

journal.window.backup.copy.restore.hosted.primary = रीस्टोर करने के लिए साइन इन करें →

journal.window.backup.copy.restore.hosted.state.b = सेवा पोर्टल में रीस्टोर के लिए आपकी अनुमति की प्रतीक्षा है…

journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired = एन्क्रिप्टेड बैकअप बंद होने के 30 दिन बाद { $slot1 } ने वह कॉपी मिटा दी।

journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup = जिस साइन-इन रिकॉर्ड का इस्तेमाल हुआ, उसके लिए { $slot1 } के पास कोई एन्क्रिप्टेड कॉपी नहीं है।

journal.window.backup.copy.restore.hosted.status.retryable = कुछ गड़बड़ी हुई। फिर कोशिश कर सकते हैं।

journal.window.backup.copy.service.name = एन्क्रिप्टेड बैकअप

journal.window.backup.copy.status.last.backup.never.run = आपके जर्नल के कंप्यूटर पर कोई पूरा बैकअप दर्ज नहीं है

journal.window.backup.detail.bin.directory = मौजूदा चलाने योग्य फ़ाइल किसी { $bin_directory } डायरेक्टरी में नहीं है

journal.window.backup.detail.bin.parent = मौजूदा चलाने योग्य फ़ाइल की कोई मूल डायरेक्टरी नहीं है

journal.window.backup.detail.package.root = पैकेज की मूल डायरेक्टरी नहीं मिली

journal.window.backup.detail.path.line.break = जर्नल के पाथ में लाइन ब्रेक है

journal.window.backup.erasure.paused.count =
    { $things_quantity ->
        [one] पूरी तरह मिटाए गए 1 आइटम को आपके बैकअप से हटाना बाकी है। यह बैकअप फिर शुरू होने पर हटेगा।
       *[other] पूरी तरह मिटाए गए { $things } आइटम को आपके बैकअप से हटाना बाकी है। ये बैकअप फिर शुरू होने पर हटेंगे।
    }

journal.window.backup.erasure.running.count =
    { $things_quantity ->
        [one] पूरी तरह मिटाया गया 1 आइटम आपके बैकअप से हटाया जा रहा है…
       *[other] पूरी तरह मिटाए गए { $things } आइटम आपके बैकअप से हटाए जा रहे हैं…
    }

journal.window.backup.link.label.backup.details.in.health = सिस्टम की स्थिति में बैकअप का विवरण →

journal.window.backup.link.label.backup.details.in.status = स्थिति में बैकअप का विवरण →

journal.window.backup.link.label.open.export = एक्सपोर्ट खोलें

journal.window.backup.notice.failure.auth.failed = आपके जर्नल की कुंजी से उस जगह पर बैकअप नहीं खुला। जाँचने के लिए बैकअप खोलें।

journal.window.backup.notice.failure.binding.invalid = आपके जर्नल का एन्क्रिप्टेड बैकअप से कनेक्शन स्वीकार नहीं हुआ। विवरण के लिए बैकअप खोलें।

journal.window.backup.notice.failure.broker.unreachable = एन्क्रिप्टेड बैकअप तक पहुँचा नहीं जा सका। विवरण के लिए बैकअप खोलें।

journal.window.backup.notice.failure.hosted.entitlement.inactive = सेवा पोर्टल में एन्क्रिप्टेड बैकअप चालू नहीं है। विवरण के लिए बैकअप खोलें।

journal.window.backup.notice.failure.locked = बैकअप की जगह पर रखरखाव चल रहा था। विवरण के लिए बैकअप खोलें।

journal.window.backup.notice.failure.rclone.unavailable = जहाँ आपका जर्नल चलता है, वहाँ एन्क्रिप्टेड बैकअप का एक ज़रूरी हिस्सा मौजूद नहीं है। विवरण के लिए बैकअप खोलें।

journal.window.backup.notice.failure.repo.missing = बैकअप की जगह पर कोई बैकअप नहीं मिला। जाँचने के लिए बैकअप खोलें।

journal.window.backup.notice.failure.repository.unsupported = बैकअप सेटिंग्स की रिपॉज़िटरी स्टोरेज से मेल नहीं खाती। उसे बदलने के लिए बैकअप खोलें।

journal.window.backup.notice.failure.restic.unavailable = जहाँ जर्नल चलता है, वहाँ एन्क्रिप्टेड बैकअप नहीं चल सकता। विवरण के लिए बैकअप खोलें।

journal.window.backup.notice.failure.timeout = सबसे हाल की कोशिश की समय सीमा पूरी हो गई। विवरण के लिए बैकअप खोलें।

journal.window.backup.notice.failure.unknown = सबसे हाल की कोशिश किसी त्रुटि के कारण रुक गई। विवरण के लिए बैकअप खोलें।

journal.window.backup.notice.recovery.complete = बैकअप की सबसे हाल की कोशिश पूरी हुई। विवरण के लिए बैकअप खोलें।

journal.window.backup.notice.recovery.incomplete = बैकअप की सबसे हाल की कोशिश पूरी हुई, लेकिन जर्नल का कुछ हिस्सा पढ़ा नहीं जा सका। विवरण के लिए बैकअप खोलें।

journal.window.backup.notice.title.cleared = बैकअप फिर काम कर रहा है

journal.window.backup.notice.title.raised = बैकअप की कोशिशें विफल हो रही हैं

journal.window.backup.offload.capacity.suggested = सुझाया गया आकार: { $suggested_size }

journal.window.backup.offload.days.show.all = { $days_quantity ->
    [one] { $days } दिन दिखाएँ
   *[other] सभी { $days } दिन दिखाएँ
    }

journal.window.backup.offload.restore.capacity.expectation = बैकअप से { $restore_size } रीस्टोर हो रहा है। ज़्यादा डेटा रीस्टोर करने में समय लग सकता है।

journal.window.backup.offload.restore.day.accessible.name = इस दिन का डेटा रीस्टोर करें: { $day }

journal.window.backup.offload.restore.effects = { $files_quantity ->
    [one] रीस्टोर हुई फ़ाइलें: { $files } · आपके जर्नल के कंप्यूटर पर जोड़ा गया: { $size }
   *[other] रीस्टोर हुई फ़ाइलें: { $files } · आपके जर्नल के कंप्यूटर पर जोड़ा गया: { $size }
}

journal.window.backup.response.backup.refusal.a.backup.can.t.start.because = बैकअप शुरू नहीं हो सकता क्योंकि आपके जर्नल की बैकग्राउंड सेवा नहीं चल रही है। अपने जर्नल का कंप्यूटर रीस्टार्ट करें, फिर कोशिश करें। अगर यह समस्या बनी रहे, तो मदद लें।

journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set = वहाँ बैकअप सेट अप नहीं हो सका। कुछ भी सहेजा नहीं गया।

journal.window.backup.response.backup.refusal.a.required.field.is.missing = एक ज़रूरी फ़ील्ड मौजूद नहीं है।

journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on = रिकवरी कुंजी की पुष्टि से पहले बैकअप चालू नहीं हो सकता।

journal.window.backup.response.backup.refusal.detail.backup.is.disabled = बैकअप बंद है

journal.window.backup.response.backup.refusal.detail.backup.is.off = बैकअप बंद है

journal.window.backup.response.backup.refusal.detail.backup.is.paused = बैकअप रुका है

journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing = बैकअप की कुंजियाँ नहीं मिलीं

journal.window.backup.response.backup.refusal.detail.configure.a.destination.first = पहले बैकअप की जगह तय करें

journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to = होस्ट किए गए बैकअप की जगह बदली नहीं जा सकती

journal.window.backup.response.backup.refusal.detail.invalid.region = अमान्य क्षेत्र

journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on = इस जर्नल के लिए मीडिया दूसरी जगह ले जाने की सुविधा उपलब्ध नहीं है

journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet = अभी रिकवरी कुंजी नहीं है

journal.window.backup.response.backup.refusal.detail.nothing.was.saved = कुछ भी सहेजा नहीं गया

journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on = अपने स्टोरेज पर बैकअप चालू नहीं है

journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend = रिपॉज़िटरी स्टोरेज के प्रकार के नाम से शुरू होनी चाहिए

journal.window.backup.response.backup.refusal.detail.unsupported.backend = इस तरह का स्टोरेज समर्थित नहीं है

journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t = उन मानों में से एक का इस्तेमाल नहीं हो सका।

journal.window.backup.response.backup.refusal.restore.couldn.t.start = रीस्टोर शुरू नहीं हो सका।

journal.window.backup.response.backup.refusal.that.action.isn.t.available.in = वह कार्रवाई मौजूदा स्थिति में उपलब्ध नहीं है।

journal.window.backup.response.backup.refusal.that.day.couldn.t.be.used = उस दिन का इस्तेमाल नहीं हो सका।

journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery = यह आपकी रिकवरी कुंजी से मेल नहीं खाता।

journal.window.backup.response.backup.refusal.that.request.didn.t.finish = वह अनुरोध पूरा नहीं हुआ।

journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm = यह दूसरी रिपॉज़िटरी है। उसे इस्तेमाल करने के लिए बदलाव की पुष्टि करें।

journal.window.backup.response.backup.refusal.that.s.already.your.destination = बैकअप की जगह पहले से यही है।

journal.window.backup.response.backup.refusal.that.setting.couldn.t.be.saved = एक मान अमान्य था, इसलिए वह सेटिंग सहेजी नहीं जा सकी।

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.couldn = एन्क्रिप्टेड बैकअप से रीस्टोर करने की तैयारी नहीं हो सकी।

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.didn = एन्क्रिप्टेड बैकअप से रीस्टोर पूरा नहीं हुआ।

journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted = यह जर्नल पहले से ही sol pbc के संचालन वाले एन्क्रिप्टेड बैकअप से जुड़ा है।

journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open = वहाँ का एक बैकअप इस जर्नल की कुंजी से नहीं खुलता

journal.window.backup.response.destination.result.message.backup.destination.is.reachable.and.needs = बैकअप की जगह तक पहुँच है और सेटअप करना बाकी है

journal.window.backup.response.destination.result.message.backup.repository.is.reachable = बैकअप की रिपॉज़िटरी तक पहुँच है

journal.window.backup.response.destination.result.message.could.not.reach.the.backup.destination = बैकअप की जगह तक पहुँचा नहीं जा सका

journal.window.backup.response.destination.result.message.repository.is.locked.try.again.shortly = रिपॉज़िटरी लॉक है। थोड़ी देर में फिर कोशिश करें।

journal.window.backup.response.destination.result.message.repository.password.was.rejected = रिपॉज़िटरी का पासवर्ड स्वीकार नहीं हुआ

journal.window.backup.response.destination.result.message.the.destination.rejected.the.credentials = बैकअप की जगह पर क्रेडेंशियल स्वीकार नहीं हुए

journal.window.backup.response.destination.result.message.these.credentials.can.t.open.a = इन क्रेडेंशियल से उस नाम का बकेट नहीं खुलता

journal.window.backup.response.detail.missing.field = { $name }{ $slot1 }मौजूद नहीं है

journal.window.backup.response.detail.missing.request.body = अनुरोध का मुख्य भाग मौजूद नहीं है

journal.window.backup.response.hosted.restore.handoff.refusal.detail.a.hosted.restore.handoff.is.already = होस्ट किए गए बैकअप से रीस्टोर का काम आगे सौंपने की तैयारी पहले से चल रही है।

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.has = होस्ट किए गए बैकअप से रीस्टोर का काम आगे सौंपने की अनुमति की समय सीमा पूरी हो गई।

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.is = होस्ट किए गए बैकअप से रीस्टोर का काम आगे सौंपने की अनुमति मान्य नहीं है।

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.is.not = होस्ट किए गए बैकअप से रीस्टोर का काम आगे सौंपने की प्रक्रिया इस चरण के लिए तैयार नहीं है।

journal.window.backup.response.hosted.restore.handoff.refusal.detail.the.hosted.restore.handoff.is.no = होस्ट किए गए बैकअप से रीस्टोर का काम आगे सौंपने की यह प्रक्रिया अब मौजूदा नहीं है।

journal.window.backup.response.offload.change.partial = मीडिया दूसरी जगह ले जाने का बदलाव पूरा नहीं हो सका। फिर कोशिश करने से पहले दोबारा लोड करें।

journal.window.backup.response.pause.message = बैकअप रुका है। पहले उसे फिर शुरू करें।

journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted = आपका B2 बकेट मिटाई गई फ़ाइलों को सिर्फ़ छिपाता है। पूरे बकेट का लाइफ़साइकल नियम उन्हें हटा सकता है। ऐसा नियम जोड़ने या खुद कॉपियाँ मिटाने तक बैकअप की कॉपियाँ वहीं रहेंगी।

journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against = आपका बकेट फ़ाइलें लॉक कर सकता है ताकि वे मिटाई न जा सकें। बैकअप की कॉपियाँ तब तक रहेंगी जब तक लॉक खत्म होने पर आप वर्शन न मिटाएँ या प्रदाता के नियम उन्हें न हटा दें।

journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether = जर्नल यह नहीं जाँच सका कि स्टोरेज मिटाई गई फ़ाइलें रखता है या नहीं। बैकअप मिटने की पुष्टि के लिए बकेट की वर्शन, लाइफ़साइकल और लॉक सेटिंग्स जाँचें।

journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of = स्टोरेज मिटाई गई फ़ाइलों के पुराने वर्शन रखता है। बैकअप की कॉपियाँ बकेट में तब तक रहेंगी जब तक आप वे वर्शन न मिटाएँ या प्रदाता के नियम उन्हें न हटा दें।

journal.window.backup.response.tool.manifest.invalid = जर्नल के इंस्टॉलेशन का एक हिस्सा खराब है। जर्नल फिर इंस्टॉल करें।

journal.window.backup.response.tool.manifest.missing = जर्नल के इंस्टॉलेशन का एक हिस्सा मौजूद नहीं है। जर्नल फिर इंस्टॉल करें।

journal.window.backup.response.tool.member.unreadable = जर्नल के इंस्टॉलेशन का एक हिस्सा पढ़ा नहीं जा सका। ऐसा बार-बार हो, तो जर्नल फिर इंस्टॉल करें।

journal.window.backup.response.tool.package.mismatch = जर्नल का इंस्टॉलेशन मेल नहीं खाता। अगर अभी अपडेट किया है, तो जर्नल फिर शुरू करें। वरना फिर इंस्टॉल करें।

journal.window.backup.response.tool.restart.update = अपडेट पूरा करने के लिए जर्नल फिर शुरू करें।

journal.window.backup.response.tool.screen.ocr.unavailable = इस कंप्यूटर पर स्क्रीन का टेक्स्ट पढ़ने की सुविधा उपलब्ध नहीं है।

journal.window.backup.response.tool.unsafe.path = जर्नल के इंस्टॉलेशन का एक हिस्सा अपेक्षा के मुताबिक नहीं है। जर्नल फिर इंस्टॉल करें।

journal.window.backup.response.tool.unsupported.location = जर्नल की यह कॉपी किसी इंस्टॉल किए गए पैकेज से नहीं चल रही, इसलिए इसकी फ़ाइलें जाँची नहीं जा सकतीं।

journal.window.backup.response.tool.wrong.product = यहाँ इंस्टॉल किया गया प्रोग्राम जर्नल नहीं है। जर्नल फिर इंस्टॉल करें।

journal.window.backup.response.tool.wrong.target = आपका जर्नल किसी दूसरे तरह के कंप्यूटर के लिए बनाया गया था। इस कंप्यूटर के लिए बना वर्शन फिर इंस्टॉल करें।

journal.window.backup.status.activity.active.label = { $operation_kind ->
    [setup] बैकअप का सेटअप जारी है
    [rotate] रिकवरी कुंजी बदल रही है
    [stop] बैकअप बंद हो रहा है
    [restore] रीस्टोर जारी है
    [prepare] कॉपी तैयार हो रही है
   *[approve] आर्काइव को अनुमति देने का काम जारी है
    }

journal.window.backup.status.activity.active.sentence = { $operation_kind ->
    [setup] बैकअप का सेटअप जारी है।
    [rotate] रिकवरी कुंजी बदल रही है।
    [stop] बैकअप बंद हो रहा है।
    [restore] रीस्टोर जारी है।
    [prepare] कॉपी तैयार हो रही है।
   *[approve] आर्काइव को अनुमति देने का काम जारी है।
    }

journal.window.backup.status.activity.cancelled.label = { $operation_kind ->
    [setup] बैकअप का सेटअप रद्द हुआ
    [rotate] रिकवरी कुंजी बदलना रद्द हुआ
    [stop] बैकअप बंद करना रद्द हुआ
    [restore] रीस्टोर रद्द हुआ
    [prepare] कॉपी तैयार करना रद्द हुआ
   *[approve] आर्काइव को अनुमति देना रद्द हुआ
    }

journal.window.backup.status.activity.cancelled.sentence = { $operation_kind ->
    [setup] बैकअप का सेटअप रद्द हुआ।
    [rotate] रिकवरी कुंजी बदलना रद्द हुआ।
    [stop] बैकअप बंद करना रद्द हुआ।
    [restore] रीस्टोर रद्द हुआ।
    [prepare] कॉपी तैयार करना रद्द हुआ।
   *[approve] आर्काइव को अनुमति देना रद्द हुआ।
    }

journal.window.backup.status.activity.cancelling.label = { $operation_kind ->
    [setup] बैकअप का सेटअप रद्द हो रहा है
    [rotate] रिकवरी कुंजी बदलना रद्द हो रहा है
    [stop] बैकअप बंद करना रद्द हो रहा है
    [restore] रीस्टोर रद्द हो रहा है
    [prepare] कॉपी तैयार करना रद्द हो रहा है
   *[approve] आर्काइव को अनुमति देना रद्द हो रहा है
    }

journal.window.backup.status.activity.cancelling.sentence = { $operation_kind ->
    [setup] बैकअप का सेटअप रद्द हो रहा है।
    [rotate] रिकवरी कुंजी बदलना रद्द हो रहा है।
    [stop] बैकअप बंद करना रद्द हो रहा है।
    [restore] रीस्टोर रद्द हो रहा है।
    [prepare] कॉपी तैयार करना रद्द हो रहा है।
   *[approve] आर्काइव को अनुमति देना रद्द हो रहा है।
    }

journal.window.backup.status.activity.cleanup.label = { $operation_kind ->
    [setup] बैकअप का सेटअप: सफ़ाई की प्रतीक्षा
    [rotate] रिकवरी कुंजी बदलना: सफ़ाई की प्रतीक्षा
    [stop] बैकअप बंद करना: सफ़ाई की प्रतीक्षा
    [restore] रीस्टोर: सफ़ाई की प्रतीक्षा
    [prepare] कॉपी तैयार करना: सफ़ाई की प्रतीक्षा
   *[approve] आर्काइव की अनुमति: सफ़ाई की प्रतीक्षा
    }

journal.window.backup.status.activity.cleanup.sentence = { $operation_kind ->
    [setup] बैकअप का सेटअप: सफ़ाई की प्रतीक्षा है।
    [rotate] रिकवरी कुंजी बदलना: सफ़ाई की प्रतीक्षा है।
    [stop] बैकअप बंद करना: सफ़ाई की प्रतीक्षा है।
    [restore] रीस्टोर: सफ़ाई की प्रतीक्षा है।
    [prepare] कॉपी तैयार करना: सफ़ाई की प्रतीक्षा है।
   *[approve] आर्काइव की अनुमति: सफ़ाई की प्रतीक्षा है।
    }

journal.window.backup.status.activity.completed.label = { $operation_kind ->
    [setup] बैकअप का सेटअप पूरा हुआ
    [rotate] रिकवरी कुंजी बदल दी गई
    [stop] बैकअप बंद हो गया
    [restore] रीस्टोर पूरा हुआ
    [prepare] कॉपी तैयार हो गई
   *[approve] आर्काइव को अनुमति दी गई
    }

journal.window.backup.status.activity.degraded.label = { $operation_kind ->
    [setup] बैकअप का सेटअप पूरा हुआ, कुछ समस्याएँ आईं
    [rotate] रिकवरी कुंजी बदल दी गई, कुछ समस्याएँ आईं
    [stop] बैकअप बंद हो गया, कुछ समस्याएँ आईं
    [restore] रीस्टोर पूरा हुआ, कुछ समस्याएँ आईं
    [prepare] कॉपी तैयार हो गई, कुछ समस्याएँ आईं
   *[approve] आर्काइव को अनुमति दी गई, कुछ समस्याएँ आईं
    }

journal.window.backup.status.activity.degraded.sentence = { $operation_kind ->
    [setup] बैकअप का सेटअप पूरा हुआ, कुछ समस्याएँ आईं।
    [rotate] रिकवरी कुंजी बदल दी गई, कुछ समस्याएँ आईं।
    [stop] बैकअप बंद हो गया, कुछ समस्याएँ आईं।
    [restore] रीस्टोर पूरा हुआ, कुछ समस्याएँ आईं।
    [prepare] कॉपी तैयार हो गई, कुछ समस्याएँ आईं।
   *[approve] आर्काइव को अनुमति दी गई, कुछ समस्याएँ आईं।
    }

journal.window.backup.status.activity.failed.label = { $operation_kind ->
    [setup] बैकअप का सेटअप पूरा नहीं हो सका
    [rotate] रिकवरी कुंजी बदलने का काम पूरा नहीं हो सका
    [stop] बैकअप बंद करने का काम पूरा नहीं हो सका
    [restore] रीस्टोर पूरा नहीं हो सका
    [prepare] कॉपी तैयार करने का काम पूरा नहीं हो सका
   *[approve] आर्काइव को अनुमति देने का काम पूरा नहीं हो सका
    }

journal.window.backup.status.activity.failed.sentence = { $operation_kind ->
    [setup] बैकअप का सेटअप पूरा नहीं हो सका।
    [rotate] रिकवरी कुंजी बदलने का काम पूरा नहीं हो सका।
    [stop] बैकअप बंद करने का काम पूरा नहीं हो सका।
    [restore] रीस्टोर पूरा नहीं हो सका।
    [prepare] कॉपी तैयार करने का काम पूरा नहीं हो सका।
   *[approve] आर्काइव को अनुमति देने का काम पूरा नहीं हो सका।
    }

journal.window.backup.status.activity.refused.label = { $operation_kind ->
    [setup] बैकअप का सेटअप शुरू नहीं हो सका
    [rotate] रिकवरी कुंजी बदलने का काम शुरू नहीं हो सका
    [stop] बैकअप बंद करने का काम शुरू नहीं हो सका
    [restore] रीस्टोर शुरू नहीं हो सका
    [prepare] कॉपी तैयार करने का काम शुरू नहीं हो सका
   *[approve] आर्काइव को अनुमति देने का काम शुरू नहीं हो सका
    }

journal.window.backup.status.activity.refused.sentence = { $operation_kind ->
    [setup] बैकअप का सेटअप शुरू नहीं हो सका।
    [rotate] रिकवरी कुंजी बदलने का काम शुरू नहीं हो सका।
    [stop] बैकअप बंद करने का काम शुरू नहीं हो सका।
    [restore] रीस्टोर शुरू नहीं हो सका।
    [prepare] कॉपी तैयार करने का काम शुरू नहीं हो सका।
   *[approve] आर्काइव को अनुमति देने का काम शुरू नहीं हो सका।
    }

journal.window.backup.status.activity.subscription.label = { $operation_kind ->
    [setup] बैकअप का सेटअप: सेवा पोर्टल में पूरा होने की प्रतीक्षा
    [rotate] रिकवरी कुंजी बदलना: सेवा पोर्टल में पूरा होने की प्रतीक्षा
    [stop] बैकअप बंद करना: सेवा पोर्टल में पूरा होने की प्रतीक्षा
    [restore] रीस्टोर: सेवा पोर्टल में पूरा होने की प्रतीक्षा
    [prepare] कॉपी तैयार करना: सेवा पोर्टल में पूरा होने की प्रतीक्षा
   *[approve] आर्काइव की अनुमति: सेवा पोर्टल में पूरा होने की प्रतीक्षा
    }

journal.window.backup.status.activity.subscription.sentence = { $operation_kind ->
    [setup] बैकअप का सेटअप: सेवा पोर्टल में पूरा होने की प्रतीक्षा है।
    [rotate] रिकवरी कुंजी बदलना: सेवा पोर्टल में पूरा होने की प्रतीक्षा है।
    [stop] बैकअप बंद करना: सेवा पोर्टल में पूरा होने की प्रतीक्षा है।
    [restore] रीस्टोर: सेवा पोर्टल में पूरा होने की प्रतीक्षा है।
    [prepare] कॉपी तैयार करना: सेवा पोर्टल में पूरा होने की प्रतीक्षा है।
   *[approve] आर्काइव की अनुमति: सेवा पोर्टल में पूरा होने की प्रतीक्षा है।
    }

journal.window.backup.status.attempt.earlier.setup = रिकॉर्ड की गई आखिरी कोशिश में बैकअप की जगह या क्रेडेंशियल अलग थे।

journal.window.backup.status.backup.off = बैकअप बंद है।

journal.window.backup.status.backup.off.superseded = बैकअप बंद है। आपके जर्नल की दूसरी कॉपी अब एन्क्रिप्टेड बैकअप संभाल रही है।

journal.window.backup.status.check.result.date.known.label = { $outcome ->
    [completed] पूरा हुआ, { $recorded_at }
    [failed] विफल रहा, { $recorded_at }
    [never-recorded] पूरी कोशिश का रिकॉर्ड नहीं, { $recorded_at }
   *[could-not-run] नहीं चल सका, { $recorded_at }
    }

journal.window.backup.status.check.result.date.known.sentence = { $outcome ->
    [completed] पूरा हुआ, { $recorded_at }।
    [failed] विफल रहा, { $recorded_at }।
    [never-recorded] पूरी कोशिश का रिकॉर्ड नहीं, { $recorded_at }।
   *[could-not-run] नहीं चल सका, { $recorded_at }।
    }

journal.window.backup.status.check.result.date.unknown.label = { $outcome ->
    [completed] पूरा हुआ, तारीख पता नहीं
    [failed] विफल रहा, तारीख पता नहीं
    [never-recorded] पूरी कोशिश का रिकॉर्ड नहीं, तारीख पता नहीं
   *[could-not-run] नहीं चल सका, तारीख पता नहीं
    }

journal.window.backup.status.check.result.date.unknown.sentence = { $outcome ->
    [completed] पूरा हुआ, तारीख पता नहीं।
    [failed] विफल रहा, तारीख पता नहीं।
    [never-recorded] पूरी कोशिश का रिकॉर्ड नहीं, तारीख पता नहीं।
   *[could-not-run] नहीं चल सका, तारीख पता नहीं।
    }

journal.window.backup.status.copy.setup = { $state ->
    [current] इस कॉपी में बैकअप की मौजूदा जगह और क्रेडेंशियल इस्तेमाल हुए।
    [earlier] इस कॉपी में बैकअप की जगह या क्रेडेंशियल अलग थे।
   *[unknown] जर्नल पता नहीं लगा सकता कि इस कॉपी में बैकअप की मौजूदा जगह और क्रेडेंशियल इस्तेमाल हुए या नहीं।
    }

journal.window.backup.status.fact.last.check = आखिरी नमूना जाँच

journal.window.backup.status.fact.last.success = आखिरी सफल कॉपी

journal.window.backup.status.fact.latest.attempt = सबसे हाल की कोशिश

journal.window.backup.status.fact.name = बैकअप

journal.window.backup.status.fact.off = बंद

journal.window.backup.status.fact.on = चालू

journal.window.backup.status.fact.operation = कार्रवाई

journal.window.backup.status.last.attempt.completed.date = आपका पिछला बैकअप पूरा हुआ: { $completed_at }।

journal.window.backup.status.outcome.unknown = पता नहीं है

journal.window.backup.status.paused.label.date = आपने रोका, { $paused_at }

journal.window.backup.status.paused.on.date = आपने { $paused_at } को बैकअप रोका।

journal.window.backup.status.schedule.configuration = { $state ->
    [scheduled] अपने आप बैकअप लेने का समय तय है।
    [off] अपने आप बैकअप लेने का कोई समय तय नहीं है।
   *[unknown] अपने आप बैकअप लेने का शेड्यूल पता नहीं है।
    }

journal.window.backup.status.visible.text.technical.details = तकनीकी विवरण

journal.window.backup.status.window.explanation.another.copy.of.your.journal.took = आपके जर्नल की दूसरी कॉपी अब एन्क्रिप्टेड बैकअप संभाल रही है।

journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt = बैकअप चालू है। सबसे हाल की कोशिश की जानकारी नहीं है।

journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now = बैकअप की स्थिति अभी उपलब्ध नहीं है।

journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage = एन्क्रिप्टेड बैकअप आपके जर्नल के कंप्यूटर से स्टोरेज तक नहीं पहुँच सकता।

journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on = एन्क्रिप्टेड बैकअप आपके जर्नल के कंप्यूटर पर नहीं चल सकता।

journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached = एन्क्रिप्टेड बैकअप तक पहुँचा नहीं जा सका।

journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable = आपके जर्नल को बैकअप के लिए ज़रूरी सेटिंग्स नहीं मिल सकीं।

journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on = सेवा पोर्टल में एन्क्रिप्टेड बैकअप चालू नहीं है।

journal.window.backup.status.window.explanation.it.ran.out.of.time = समय सीमा पूरी हो गई।

journal.window.backup.status.window.explanation.paused.by.you.date.isn.t = आपने रोका, तारीख पता नहीं

journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t = आपके जर्नल का कुछ हिस्सा पढ़ा नहीं जा सका, इसलिए सहेजी गई कॉपी अधूरी है।

journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open = बैकअप की कुंजी से बैकअप की जगह नहीं खुली।

journal.window.backup.status.window.explanation.the.backup.lock.was.already.held = आपका बैकअप किसी दूसरे बैकअप के काम की वजह से, या बीच में रुके किसी काम की वजह से, लॉक था।

journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a = बैकअप टूल रुक गया और उसने वजह नहीं बताई।

journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an = बैकअप टूल किसी त्रुटि के कारण रुक गया।

journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check = बैकअप की आखिरी दर्ज नमूना जाँच विफल रही।

journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed = बैकअप की सबसे हाल की दर्ज कोशिश विफल रही।

journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is = बैकअप की सबसे हाल की दर्ज कॉपी अधूरी है।

journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded = कारण दर्ज नहीं हुआ।

journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings = बैकअप सेटिंग्स की रिपॉज़िटरी { $slot1 } या { $slot2 } से शुरू नहीं होती, इसलिए वह स्टोरेज के प्रकार से मेल नहीं खाती और बैकअप रुक गया। जगह बदलकर { $slot3 } या { $slot4 } से शुरू होने वाली रिपॉज़िटरी चुनें

journal.window.backup.status.window.explanation.these.are.recorded.results.they.don = यह आपके जर्नल में दर्ज जानकारी है, बैकअप की नई जाँच नहीं।

journal.window.backup.status.window.explanation.this.computer.can.t.set.up = आपके जर्नल का कंप्यूटर एन्क्रिप्टेड बैकअप सेट अप या रीस्टोर नहीं कर सकता।

journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted = आपके जर्नल का एन्क्रिप्टेड बैकअप से लिंक अस्वीकार हो गया।

journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn = आपने बैकअप रोका। तारीख पता नहीं है।

journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be = आपके बैकअप की जगह नहीं मिली।

journal.window.backup.storage.user.backend = आपका अपना स्टोरेज · { $storage_backend }

journal.window.backup.verification.parts.checked = { $parts_quantity ->
    [one] आपके बैकअप के { $parts } हिस्से में से 1 की जाँच हुई।
   *[other] आपके बैकअप के { $parts } हिस्सों में से 1 की जाँच हुई।
    }

journal.window.backup.verification.parts.checked.all = इस हफ़्ते आपके पूरे बैकअप की जाँच हुई।

journal.window.backup.visible.text.checking.backup.status = बैकअप की स्थिति की जाँच जारी है…

journal.window.backup.visible.text.loading.backup.settings = बैकअप की सेटिंग्स लोड हो रही हैं…

journal.window.backup.visible.text.need.a.one.time.portable.zip = लगातार बैकअप की जगह एक बार इस्तेमाल करने के लिए पोर्टेबल ZIP चाहिए?

journal.window.backup.visible.text.older.files.moved.off.this.computer = पुरानी फ़ाइलें आपके जर्नल के कंप्यूटर से दूसरी जगह चली गई हैं। पूरे बैकअप में वे फ़ाइलें भी हैं जो अभी वहाँ हैं।

journal.window.backup.window.explanation.a.backup.waits.until.this.finishes = यह पूरा होने तक बैकअप प्रतीक्षा में है। आप यह पेज छोड़ सकते हैं।

journal.window.export.action.prepare.full = पूरी कॉपी तैयार करें

journal.window.export.action.prepare.light = प्रोसेस किए गए मीडिया के बिना कॉपी तैयार करें

journal.window.export.breakdown.always.excluded = प्रोसेसिंग के लॉग, दोबारा बनाए जा सकने वाले खोज इंडेक्स, कैश, लॉक फ़ाइलें और अस्थायी फ़ाइलें शामिल नहीं हैं।

journal.window.export.breakdown.col.category = श्रेणी

journal.window.export.breakdown.col.size = आकार

journal.window.export.breakdown.col.status = इस कॉपी में

journal.window.export.breakdown.counting = गिनती जारी है…

journal.window.export.breakdown.external.note = जिन डेटा स्रोतों की मूल प्रतियाँ आपने नहीं रखीं, उनमें जर्नल से निकली जानकारी और संदर्भ हैं।

journal.window.export.breakdown.intro = किसी रिकॉर्डिंग को तभी छोड़ा जा सकता है जब आपके जर्नल के पास उसकी बातचीत का टेक्स्ट या उसका विवरण हो, या वह पुष्टि कर चुका हो कि यह खाली है।

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = इस जर्नल में नहीं रखा गया है। दूसरी जगह ले जाने का रिकॉर्ड और बैकअप की सेटिंग्स ZIP में रहती हैं।

journal.window.export.breakdown.offloaded.title = पहले से सिर्फ़ बैकअप में

journal.window.export.breakdown.processed.note = { $files }, इंपोर्ट किया गया ऑडियो भी शामिल · बातचीत का टेक्स्ट और विवरण रहते हैं

journal.window.export.breakdown.processed.title = प्रोसेस किए गए ऑडियो और वीडियो

journal.window.export.breakdown.rest.note = { $files } · बातचीत के टेक्स्ट, सार, फ़ोटो, इंपोर्ट की रखी गई मूल प्रतियाँ, सेटिंग्स और क्रेडेंशियल

journal.window.export.breakdown.rest.title = बाकी सब कुछ

journal.window.export.breakdown.status.backup = सिर्फ़ बैकअप में

journal.window.export.breakdown.status.included = शामिल

journal.window.export.breakdown.status.none = कोई नहीं

journal.window.export.breakdown.status.omitted = शामिल नहीं है

journal.window.export.breakdown.status.unreadable = रिकॉर्ड पढ़ा नहीं जा सका

journal.window.export.breakdown.summary = क्या शामिल है और क्या छूटा है

journal.window.export.breakdown.unknown = मालूम नहीं

journal.window.export.breakdown.unprocessed.note = { $files } · अभी प्रोसेस नहीं हुए, विफल रहे, या आपके जर्नल की जाँचों के कारण रखे गए

journal.window.export.breakdown.unprocessed.title = अन्य ऑडियो और वीडियो

journal.window.export.browser.hint = जहाँ यह कॉपी सहेजेंगे, वहाँ लगभग { $size } जगह खाली चाहिए।

journal.window.export.browser.started.body = फ़ाइल कहाँ सहेजी जाती है और डाउनलोड कब पूरा होता है, यह आपका ब्राउज़र या ऐप संभालता है। डाउनलोड रुके तो वहीं से फिर शुरू करें, या कॉपी तैयार रहने तक "कॉपी डाउनलोड करें" फिर चुनें।

journal.window.export.browser.started.title = डाउनलोड शुरू हुआ

journal.window.export.busy.other = कोई दूसरा डिवाइस अभी आपके जर्नल की कॉपी तैयार या डाउनलोड कर रहा है। वह काम पूरा होने पर फिर कोशिश करें।

journal.window.export.cancelled.body = अधूरी कॉपी हटा दी गई और { $drive } पर जगह खाली हो गई।

journal.window.export.cancelled.title = तैयारी रद्द हुई

journal.window.export.check.again = फिर जाँचें

journal.window.export.days.count = { $count ->
    [one] { $count } दिन
   *[other] { $count } दिन
    }

journal.window.export.days.formatted = { $quantity ->
        [one] { $count } दिन
       *[other] { $count } दिन
    }

journal.window.export.disambig.backup = बैकअप: तय समय पर बनती रहने वाली एन्क्रिप्टेड कॉपियाँ। बैकअप पेज पर सेट अप या रीस्टोर करें।

journal.window.export.disambig.export = एक्सपोर्ट: इस जर्नल की एक बार बनाई जाने वाली पोर्टेबल ZIP, जिसमें सेटिंग्स और क्रेडेंशियल भी हैं।

journal.window.export.disambig.merge = मिलाएँ: इस जर्नल की सेटिंग्स और कनेक्शन बदले बिना दूसरे जर्नल के दिन, पहचानी गई इकाइयाँ, पहलू और इंपोर्ट इस जर्नल में मिलाएँ। इंपोर्ट व्यू से शुरू करें।

journal.window.export.disambig.summary = एक्सपोर्ट, बैकअप या मिलाना?

journal.window.export.drive.journal = आपके जर्नल की ड्राइव

journal.window.export.drive.label.journal = जर्नल की ड्राइव

journal.window.export.drive.label.temp = जर्नल की अस्थायी ड्राइव

journal.window.export.drive.temp = आपके जर्नल की अस्थायी ड्राइव

journal.window.export.err.checksum.action = फिर सहेजने की कोशिश करें

journal.window.export.err.checksum.body = डाउनलोड हुई फ़ाइल का सत्यापन विफल रहा। उस जगह पहले से मौजूद कोई फ़ाइल बदली नहीं गई। फिर सहेजने की कोशिश करें।

journal.window.export.err.checksum.title = सहेजी गई फ़ाइल आपके जर्नल से मेल नहीं खाती

journal.window.export.err.copy.unconfirmed.action = मौजूदा कॉपी जाँचें

journal.window.export.err.copy.unconfirmed.body = पुष्टि नहीं हो सकी कि यह वही तैयार कॉपी है। इसलिए अधूरी सहेजी गई कॉपी हटा दी गई और वहाँ पहले से मौजूद कोई फ़ाइल बदली नहीं गई। फिर सहेजने से पहले मौजूदा कॉपी जाँचें।

journal.window.export.err.copy.unconfirmed.title = इस तैयार कॉपी की पुष्टि नहीं हो सकी

journal.window.export.err.dest.write.body = ड्राइव का कनेक्शन टूट गया या उसने लिखना स्वीकार नहीं किया। उसे फिर जोड़कर वहीं दोबारा सहेजें, या दूसरी जगह चुनें।

journal.window.export.err.dest.write.title = चुनी गई ड्राइव पर लिखने का काम पूरा नहीं हो सका

journal.window.export.err.erased.body = ट्रैश से आइटम पूरी तरह मिटाए गए, इसलिए पहले तैयार की गई कॉपी हटा दी गई। जब तैयार हों, नई कॉपी बनाएँ।

journal.window.export.err.erased.title = ट्रैश से पूरी तरह मिटाने के बाद तैयार कॉपी हटाई गई

journal.window.export.err.expired.action = नई कॉपी तैयार करें

journal.window.export.err.expired.body = यह कॉपी 24 घंटे इस्तेमाल नहीं हुई, इसलिए जगह खाली करने के लिए हटा दी गई। जब तैयार हों, नई कॉपी बनाएँ।

journal.window.export.err.expired.title = तैयार कॉपी की समय सीमा पूरी हो गई

journal.window.export.err.generic.body = तैयारी बीच में रुक गई, इसलिए अधूरी ZIP नहीं रखी गई। फिर कोशिश करें, और अगर यह फिर रुक जाए, तो मदद लें।

journal.window.export.err.generic.title = यह कॉपी तैयार नहीं हो सकी

journal.window.export.err.no.space.action = प्रोसेस किए गए मीडिया के बिना विकल्प चुनें

journal.window.export.err.no.space.macos = अधूरी कॉपी हटा दी गई और जगह खाली हो गई। प्रोसेस किए गए मीडिया के बिना कॉपी आज़माएँ, या Mac पर जर्नल ऐप के एडमिन टर्मिनल से सीधे बाहरी ड्राइव पर एक्सपोर्ट करें।

journal.window.export.err.no.space.macos.light = अधूरी कॉपी हटा दी गई और जगह खाली हो गई। { $drive } पर जगह खाली करें, या Mac पर जर्नल ऐप के एडमिन टर्मिनल से सीधे बाहरी ड्राइव पर एक्सपोर्ट करें।

journal.window.export.err.no.space.other = अधूरी कॉपी हटा दी गई और जगह खाली हो गई। प्रोसेस किए गए मीडिया के बिना कॉपी आज़माएँ, या जर्नल वाले कंप्यूटर के टर्मिनल से सीधे बाहरी ड्राइव पर एक्सपोर्ट करें।

journal.window.export.err.no.space.other.light = अधूरी कॉपी हटा दी गई और जगह खाली हो गई। { $drive } पर जगह खाली करें, या जर्नल वाले कंप्यूटर के टर्मिनल से सीधे बाहरी ड्राइव पर एक्सपोर्ट करें।

journal.window.export.err.no.space.title = { $drive } पर जगह खत्म हो गई

journal.window.export.err.revoked.body = जर्नल ने इस डिवाइस को स्वीकार करना बंद कर दिया। इसलिए ट्रांसफ़र रुक गया और तैयार कॉपी हटा दी गई। इस डिवाइस की फिर जोड़ी बनाएँ और नई कॉपी तैयार करें।

journal.window.export.err.revoked.title = यह डिवाइस आपके जर्नल तक नहीं पहुँच सकता

journal.window.export.err.source.changed.action = फिर तैयार करें

journal.window.export.err.source.changed.body = ZIP तैयार होने से पहले जर्नल में कुछ बदल गया, इसलिए अधूरी ZIP नहीं रखी गई। फिर तैयार करने की कोशिश करें।

journal.window.export.err.source.changed.title = ZIP बनते समय आपका जर्नल बदल गया

journal.window.export.files.count = { $count ->
    [one] { $count } फ़ाइल
   *[other] { $count } फ़ाइलें
    }

journal.window.export.files.formatted = { $quantity ->
        [one] { $count } फ़ाइल
       *[other] { $count } फ़ाइलें
    }

journal.window.export.measuring.initial = आपके जर्नल की गिनती हो रही है। बड़ा जर्नल होने पर समय लग सकता है।

journal.window.export.mode.full.label = पूरी कॉपी

journal.window.export.mode.full.restore = इस कॉपी को रीस्टोर करने पर आपका जर्नल अपनी मौजूदा स्थिति में वापस आता है। इस जर्नल की रिकॉर्डिंग फिर चला सकते हैं और उनकी दोबारा प्रोसेसिंग कर सकते हैं।

journal.window.export.mode.full.summary = इस जर्नल में अभी मौजूद सब कुछ: आपके दिन, सार, पहचानी गई इकाइयाँ, पहलू, बातचीत के टेक्स्ट, मूल ऑडियो और वीडियो, फ़ोटो, इंपोर्ट, सेटिंग्स और क्रेडेंशियल।

journal.window.export.mode.group.label = कॉपी का प्रकार

journal.window.export.mode.light.label = प्रोसेस किए गए मीडिया के बिना

journal.window.export.mode.light.restore = जो कुछ छोड़ा गया है, उसे तब तक चलाया या दोबारा प्रोसेस नहीं किया जा सकता जब तक वह आपके बैकअप में भी न हो।

journal.window.export.mode.light.summary = जिस ऑडियो और वीडियो को आपका जर्नल पहले ही प्रोसेस कर चुका है, उसे छोड़ देता है। आपकी सेटिंग्स और क्रेडेंशियल समेत बाकी सब कुछ शामिल रहता है।

journal.window.export.mode.needs.space = और जगह चाहिए

journal.window.export.mode.savings = प्रोसेस किए गए ऑडियो और वीडियो में से { $size } शामिल नहीं है

journal.window.export.move.step1 = यह कॉपी सहेजें या डाउनलोड करें और पुष्टि करें कि काम पूरा हुआ। "कॉपी सहेजें" चुनने पर अपडेट किए गए solstone ऐप उसका सत्यापन करते हैं। वरना SHA-256 चेकसम जाँचें।

journal.window.export.move.step2 = नया जर्नल शुरू करने से पहले पुराना जर्नल रोकें। दोनों को एक ही समय पर न चलाएँ।

journal.window.export.move.step3 = नए कंप्यूटर पर ZIP खोलकर उसकी फ़ाइलें निकालें। जर्नल सेट अप करते समय वह फ़ोल्डर चुनें। हाल के कुछ दिन, नेटवर्क की स्थिति और बैकअप की स्थिति जाँचें।

journal.window.export.move.step4 = नया जर्नल ठीक से चलने लगे, तो अस्थायी ZIP मिटाएँ और पुरानी कॉपी का इस्तेमाल बंद करें।

journal.window.export.move.summary = अपना जर्नल नए कंप्यूटर पर ले जाना है?

journal.window.export.offload.degraded.body = हो सकता है कि कुछ पुरानी रिकॉर्डिंग सिर्फ़ आपके बैकअप में हों और इस ZIP में न हों। अपना बैकअप सुरक्षित रखें, और इस जर्नल का इस्तेमाल बंद करने से पहले मदद लें।

journal.window.export.offload.degraded.title = मीडिया दूसरी जगह ले जाने का पूरा रिकॉर्ड पढ़ा नहीं जा सका

journal.window.export.offload.healthy.body = दूसरी जगह भेजी गई { $size } की रिकॉर्डिंग इस जर्नल में नहीं हैं और इस ZIP में नहीं होंगी। बैकअप सेटिंग्स और दूसरी जगह ले जाने का रिकॉर्ड शामिल हैं। बैकअप और रिकवरी कुंजी होने पर रीस्टोर किया गया जर्नल उन दिनों का डेटा वापस ला सकता है।

journal.window.export.offload.healthy.link = पहले बैकअप से दिनों का डेटा रीस्टोर करें

journal.window.export.offload.healthy.title = { $days } की पुरानी रिकॉर्डिंग सिर्फ़ आपके बैकअप में हैं

journal.window.export.offload.paused.body = दूसरी जगह भेजी गई { $size } की रिकॉर्डिंग इस जर्नल में नहीं हैं और इस ZIP में नहीं होंगी। बैकअप अभी रुका है। इस जर्नल का इस्तेमाल बंद करने से पहले बैकअप फिर शुरू करें या जाँचें।

journal.window.export.offload.paused.title = { $days } की पुरानी रिकॉर्डिंग सिर्फ़ आपके रुके हुए बैकअप में हैं

journal.window.export.offload.unreachable.body = दूसरी जगह भेजी गई { $size } की रिकॉर्डिंग इस जर्नल में नहीं हैं और इस ZIP में नहीं होंगी। अभी बैकअप तक पहुँच नहीं है। इस जर्नल का इस्तेमाल बंद करने से पहले बैकअप जाँचें।

journal.window.export.offload.unreachable.title = { $days } की पुरानी रिकॉर्डिंग सिर्फ़ आपके बैकअप में हैं, जिस तक अभी पहुँच नहीं है

journal.window.export.open.backup = बैकअप खोलें

journal.window.export.preparing.background = आपका जर्नल कॉपी बैकग्राउंड में तैयार करता है। यह विंडो बंद कर सकते हैं या पेज छोड़कर कॉपी तैयार होने पर लौट सकते हैं।

journal.window.export.preparing.cancel = तैयारी रद्द करें

journal.window.export.preparing.cancelling = रद्द हो रहा है और जगह खाली हो रही है…

journal.window.export.preparing.full = आपकी पूरी कॉपी तैयार हो रही है

journal.window.export.preparing.light = प्रोसेस किए गए मीडिया के बिना आपकी कॉपी तैयार हो रही है

journal.window.export.preparing.progress = { $total } में से { $done } पैक हुआ · { $files_total } में से { $files_done }

journal.window.export.preparing.scanning = पैक करने से पहले जर्नल की जाँच जारी है…

journal.window.export.preparing.verifying = तैयार कॉपी की जाँच जारी है…

journal.window.export.ready.changed.body = यह कॉपी अब भी डाउनलोड कर सकते हैं, या इसे हटाकर नई कॉपी तैयार कर सकते हैं।

journal.window.export.ready.changed.title = यह कॉपी तैयार होने के बाद आपका जर्नल बदल गया है

journal.window.export.ready.checksum.copied = कॉपी हो गया

journal.window.export.ready.checksum.copy = चेकसम कॉपी करें

journal.window.export.ready.contents.full = शामिल हैं: { $days }, { $files }, इस जर्नल के मूल ऑडियो और वीडियो, फ़ोटो, रखे गए इंपोर्ट, सेटिंग्स और क्रेडेंशियल।

journal.window.export.ready.contents.light = शामिल हैं: { $days }, { $files }, बातचीत के टेक्स्ट, सार, फ़ोटो, रखे गए इंपोर्ट, बिना प्रोसेस किया हुआ मीडिया, सेटिंग्स और क्रेडेंशियल। शामिल नहीं है: प्रोसेस किए गए ऑडियो और वीडियो में से { $omitted_size } ({ $omitted_files })।

journal.window.export.ready.contents.summary = देखें कि इस कॉपी में क्या है

journal.window.export.ready.credentials = इस कॉपी में आपकी सेटिंग्स और क्रेडेंशियल हैं। सहेजी गई फ़ाइल को निजी कुंजी की तरह सँभालें। उसे सहेजने के बाद तैयार कॉपी हटा दें। 24 घंटे तक इस्तेमाल न होने पर तैयार कॉपी अपने आप हट जाती है।

journal.window.export.ready.discard = कॉपी हटाएँ

journal.window.export.ready.discard.active = अभी एक डाउनलोड जारी है। कॉपी हटाने से पहले ट्रांसफ़र रोकें या उसके पूरा होने की प्रतीक्षा करें।

journal.window.export.ready.discard.keep = रखें

journal.window.export.ready.discard.prompt = तैयार कॉपी हटाकर { $drive } पर { $size } जगह खाली करें?

journal.window.export.ready.discarded.body = { $drive } पर { $size } जगह खाली हो गई।

journal.window.export.ready.discarded.title = तैयार कॉपी हटा दी गई

journal.window.export.ready.download = कॉपी डाउनलोड करें

journal.window.export.ready.meta = { $mode } · { $size } · तैयार हुई { $when }

journal.window.export.ready.save = कॉपी सहेजें…

journal.window.export.ready.title = कॉपी तैयार है

journal.window.export.space.both.macos = { $drive } पर { $free } खाली है। छोटी कॉपी तैयार करने के लिए भी लगभग { $light } चाहिए। { $drive } पर जगह खाली करें, या Mac पर जर्नल ऐप के एडमिन टर्मिनल से सीधे बाहरी ड्राइव पर एक्सपोर्ट करें।

journal.window.export.space.both.other = { $drive } पर { $free } खाली है। छोटी कॉपी तैयार करने के लिए भी लगभग { $light } चाहिए। { $drive } पर जगह खाली करें, या जर्नल वाले कंप्यूटर के टर्मिनल से सीधे बाहरी ड्राइव पर एक्सपोर्ट करें।

journal.window.export.space.both.title = { $drive } पर पर्याप्त जगह खाली नहीं है

journal.window.export.space.choose.another = दूसरी जगह चुनें

journal.window.export.space.cli.macos = जिस Mac पर जर्नल चलता है, वहाँ जर्नल ऐप के Journal मेनू में "एडमिन टर्मिनल खोलें" चुनें और यह कमांड चलाएँ। इससे डेटा सीधे बाहरी ड्राइव पर लिखा जाता है। जर्नल वाले कंप्यूटर पर दूसरी कॉपी तैयार नहीं होती:

journal.window.export.space.cli.other = जिस कंप्यूटर पर जर्नल चलता है, उसके टर्मिनल में यह कमांड चलाएँ। इससे डेटा सीधे बाहरी ड्राइव पर लिखा जाता है। जर्नल वाले कंप्यूटर पर दूसरी कॉपी तैयार नहीं होती:

journal.window.export.space.cli.summary = सीधे बाहरी ड्राइव पर एक्सपोर्ट करें

journal.window.export.space.device.desktop.body = यह कॉपी { $needed } की है और उस ड्राइव पर { $free } खाली है। दूसरी ड्राइव चुनें या प्रोसेस किए गए मीडिया के बिना कॉपी तैयार करें ({ $light })।

journal.window.export.space.device.desktop.body.light = यह कॉपी { $needed } की है और उस ड्राइव पर { $free } खाली है। ज़्यादा खाली जगह वाली दूसरी ड्राइव चुनें।

journal.window.export.space.device.desktop.title = चुनी गई ड्राइव पर पर्याप्त जगह खाली नहीं है

journal.window.export.space.device.mobile.body = यह कॉपी { $needed } की है और इस डिवाइस पर { $free } खाली है। प्रोसेस किए गए मीडिया के बिना कॉपी चुनें ({ $light }), बाहरी ड्राइव पर सहेजें या कंप्यूटर से डाउनलोड करें।

journal.window.export.space.device.mobile.body.light = यह कॉपी { $needed } की है और इस डिवाइस पर { $free } खाली है। जगह खाली करें, बाहरी ड्राइव पर सहेजें या कंप्यूटर से डाउनलोड करें।

journal.window.export.space.device.mobile.title = इस डिवाइस पर पर्याप्त जगह खाली नहीं है

journal.window.export.space.ok = { $drive }: { $free } खाली · यह कॉपी तैयार करने के लिए लगभग { $needed } चाहिए

journal.window.export.space.switch.light = प्रोसेस किए गए मीडिया के बिना विकल्प चुनें

journal.window.export.space.tight.macos = पूरी कॉपी तैयार करने के लिए { $drive } पर लगभग { $needed } चाहिए और { $free } खाली है। यहाँ प्रोसेस किए गए मीडिया के बिना कॉपी तैयार करें ({ $light }), या Mac पर जर्नल ऐप के एडमिन टर्मिनल से पूरी कॉपी सीधे बाहरी ड्राइव पर लिखें।

journal.window.export.space.tight.other = पूरी कॉपी तैयार करने के लिए { $drive } पर लगभग { $needed } चाहिए और { $free } खाली है। यहाँ प्रोसेस किए गए मीडिया के बिना कॉपी तैयार करें ({ $light }), या जर्नल वाले कंप्यूटर के टर्मिनल से पूरी कॉपी सीधे बाहरी ड्राइव पर लिखें।

journal.window.export.space.tight.title = पूरी कॉपी के लिए { $drive } पर पर्याप्त जगह खाली नहीं है

journal.window.export.subtitle = अपने पास रखने या दूसरे कंप्यूटर पर ले जाने के लिए जर्नल की पोर्टेबल ZIP तैयार करें।

journal.window.export.title = एक्सपोर्ट

journal.window.export.transfer.awake = सहेजते समय इस कंप्यूटर को स्लीप में जाने से रोक रहे हैं।

journal.window.export.transfer.cancel = सहेजना रद्द करें

journal.window.export.transfer.cleanup.body = सहेजी गई कॉपी का सत्यापन हो गया है। तैयार कॉपी हटाने से डिस्क पर जगह खाली होगी और क्रेडेंशियल की अतिरिक्त कॉपी हट जाएगी।

journal.window.export.transfer.cleanup.discard = तैयार कॉपी हटाएँ

journal.window.export.transfer.cleanup.keep = 24 घंटे रखें

journal.window.export.transfer.cleanup.title = अभी { $drive } पर { $size } जगह खाली करें?

journal.window.export.transfer.destination = सहेजने की जगह: { $dest }

journal.window.export.transfer.handed.body = फ़ाइल पूरी तरह सहेजी गई है या नहीं, यह Files ऐप में जाँचें। फिर जगह खाली करने के लिए यहाँ की तैयार कॉपी हटाएँ।

journal.window.export.transfer.handed.provider.body = फ़ाइल पूरी तरह सहेजी गई है या नहीं, यह चुनी गई जगह पर जाँचें। फिर जगह खाली करने के लिए यहाँ की तैयार कॉपी हटाएँ।

journal.window.export.transfer.handed.provider.title = कॉपी आपकी चुनी हुई जगह को सौंप दी गई

journal.window.export.transfer.handed.title = कॉपी Files को सौंप दी गई

journal.window.export.transfer.mobile.keep.open = बड़ा ट्रांसफ़र चलने तक solstone ऐप खुला रखें, या रोककर बाद में फिर शुरू करें।

journal.window.export.transfer.pause = रोकें

journal.window.export.transfer.paused.body = अब तक { $total } में से { $done } सहेजा गया। अब तक का काम इस डिवाइस पर रखा है और सहेजना वहीं से फिर शुरू होगा।

journal.window.export.transfer.paused.disconnected = आपके जर्नल से कनेक्शन टूट गया। कनेक्शन फिर बन जाने पर "ट्रांसफ़र फिर शुरू करें" चुनें।

journal.window.export.transfer.paused.relay = अब रिले के ज़रिए कनेक्शन है। स्थानीय नेटवर्क से बाहर बड़े ट्रांसफ़र में ज़्यादा समय लगता है।

journal.window.export.transfer.paused.title = ट्रांसफ़र रुका है

journal.window.export.transfer.progress.lan = { $total } में से { $done } · { $rate } · स्थानीय नेटवर्क के ज़रिए

journal.window.export.transfer.progress.plain = { $total } में से { $done }

journal.window.export.transfer.progress.relay = { $total } में से { $done } · { $rate } · रिले के ज़रिए

journal.window.export.transfer.resume = ट्रांसफ़र फिर शुरू करें

journal.window.export.transfer.reveal.explorer = File Explorer में दिखाएँ

journal.window.export.transfer.reveal.files = Files में दिखाएँ

journal.window.export.transfer.reveal.finder = Finder में दिखाएँ

journal.window.export.transfer.rolling = ट्रांसफ़र जारी रहने तक यह कॉपी तैयार रहती है।

journal.window.export.transfer.saved.body = { $size } सहेजा गया और आपके जर्नल के चेकसम से सत्यापित हुआ।

journal.window.export.transfer.saved.title = कॉपी सहेजी गई और उसका सत्यापन हुआ

journal.window.export.transfer.saving.computer = इस कंप्यूटर पर सहेजा जा रहा है

journal.window.export.transfer.saving.device = इस डिवाइस पर सहेजा जा रहा है

journal.window.export.transfer.saving.mac = इस Mac पर सहेजा जा रहा है

journal.window.export.transfer.verifying = सहेजी गई फ़ाइल की जाँच जारी है…

journal.window.handoff.sme.already.enabled.detail = solstone.me पहले से चालू है

journal.window.handoff.sme.consent.link.prepare.failed.detail = solstone.me चालू करने की प्रक्रिया शुरू नहीं हो सकी। फिर कोशिश करें।

journal.window.handoff.sme.outcome.guidance.expired = लगभग 15 मिनट में अनुरोध को अनुमति नहीं मिली। जब तैयार हों, solstone.me फिर चालू करें।

journal.window.handoff.sme.outcome.guidance.local.error = यह कंप्यूटर solstone.me चालू करने की प्रक्रिया पूरी नहीं कर सका। फिर कोशिश करें।

journal.window.handoff.sme.outcome.guidance.malformed = services.solstone.app से ऐसा जवाब मिला जिसकी इस कंप्यूटर को उम्मीद नहीं थी। थोड़ी देर में फिर कोशिश करें।

journal.window.handoff.sme.outcome.guidance.needs.subscription = सेवा पोर्टल में इसे चालू करना पूरा करें, फिर यहाँ लौटकर solstone.me फिर चालू करें।

journal.window.handoff.sme.outcome.guidance.network.error = services.solstone.app तक पहुँचा नहीं जा सका। इस कंप्यूटर का कनेक्शन जाँचें और फिर कोशिश करें।

journal.window.handoff.sme.outcome.guidance.revoked = जब तैयार हों, फिर कोशिश करें।

journal.window.handoff.spl.outcome.guidance.expired = चालू करने का यह लिंक अब सक्रिय नहीं है। नई प्रक्रिया शुरू करें।

journal.window.handoff.spl.outcome.guidance.local.error = सेवा की स्थानीय स्थिति लिखी नहीं जा सकी। जर्नल की अनुमतियाँ जाँचें और फिर कोशिश करें।

journal.window.handoff.spl.outcome.guidance.malformed = सेवा का जवाब समझ नहीं आया। solstone अपडेट करें और फिर कोशिश करें।

journal.window.handoff.spl.outcome.guidance.network.error = सेवा तक पहुँचा नहीं जा सका। नेटवर्क की पहुँच जाँचें और फिर कोशिश करें।

journal.window.handoff.spl.outcome.guidance.pending = अनुरोध पूरा होने तक मंज़ूरी वाला पेज खुला रखें।

journal.window.handoff.spl.outcome.guidance.relay.identity.conflict = यह जर्नल पहले से दूसरी पहचान से सेट अप है। इसे रीसेट करने के लिए सहायता टीम से संपर्क करें, फिर कोशिश करें।

journal.window.handoff.spl.outcome.guidance.relay.rotation.unsupported = इस जर्नल की सुरक्षा कुंजी बदल गई है और अभी उसे अपने आप दोबारा रजिस्टर नहीं किया जा सकता। सहायता टीम से संपर्क करें।

journal.window.handoff.spl.outcome.guidance.relay.unavailable = निजी नेटवर्क सेवा अभी उपलब्ध नहीं है। थोड़ी देर में फिर कोशिश करें।

journal.window.handoff.spl.outcome.guidance.revoked = सहमति नहीं दी गई। तैयार होने पर नया सेटअप शुरू करें।

journal.window.handoff.spl.private.link.already.enabled.detail = आपका निजी नेटवर्क पहले से चालू है

journal.window.handoff.spl.private.link.consent.link.prepare.failed.detail = सहमति का लिंक तैयार नहीं हो सका

journal.window.handoff.spl.relay.rejected.with.status = रिले आपके निजी नेटवर्क का सेटअप पूरा नहीं कर सका (त्रुटि { $http_status })।

journal.window.handoff.spp.expired = गोपनीय प्रोसेसिंग चालू नहीं है। ब्राउज़र में प्रक्रिया पूरी होने से पहले लिंक की समय सीमा खत्म हो गई। दोबारा शुरू करने के लिए इसे फिर चालू करें।

journal.window.handoff.spp.local.error = गोपनीय प्रोसेसिंग चालू नहीं है। आपका जर्नल सेटिंग सहेज नहीं सका। इसे फिर चालू करें।

journal.window.handoff.spp.malformed = गोपनीय प्रोसेसिंग चालू नहीं है। सेवा पोर्टल का जवाब जर्नल पढ़ नहीं सका। इसे फिर चालू करें। ऐसा बार-बार हो, तो जर्नल अपडेट करें।

journal.window.handoff.spp.network.error = गोपनीय प्रोसेसिंग चालू नहीं है। जर्नल सेवा पोर्टल तक नहीं पहुँच सका। जिस कंप्यूटर पर जर्नल है, उसका कनेक्शन जाँचें। फिर इसे चालू करें।

journal.window.handoff.spp.not.verified = हार्डवेयर के सत्यापन प्रमाण की जाँच अभी पूरी नहीं हुई है। सत्यापन पूरा होने तक विश्लेषण रुका रहेगा।

journal.window.handoff.spp.pending = अपने ब्राउज़र में इसे चालू करना पूरा करें।

journal.window.handoff.spp.revoked = गोपनीय प्रोसेसिंग चालू नहीं है। जब तैयार हों, इसे फिर चालू करें।

journal.window.import.accessible.label.notebook = नोटबुक

journal.window.import.accessible.name.choose.file.to.upload = अपलोड करने के लिए फ़ाइल चुनें

journal.window.import.accessible.name.close = बंद करें

journal.window.import.accessible.name.filter.by.month = महीने के अनुसार फ़िल्टर करें

journal.window.import.answer.yes = हाँ

journal.window.import.apple.export.too.large = यह एक्सपोर्ट 4.3 { $slot1 } से बड़ा है। इस पेज से इससे ज़्यादा अपलोड नहीं हो सकता। इसके बजाय चलाएँ: { $slot2 }

journal.window.import.apple.words.cancel.cancel = रद्द करें

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = पेज बंद करने पर भी यह काम जारी रहता है। लंबा इतिहास पढ़ने में एक घंटा या उससे ज़्यादा लग सकता है।

journal.window.import.apple.words.reading.reading.your.export = आपका एक्सपोर्ट पढ़ा जा रहा है…

journal.window.import.body.facet.apple.ask.make.body = आपकी कसरतों, नींद और शरीर के दूसरे डेटा के लिए शरीर का पहलू बनाएँ?

journal.window.import.body.facet.apple.ask.named = कसरत, नींद और शरीर का दूसरा डेटा आपके चुने नाम वाले पहलू { $facet_name } में रखें?

journal.window.import.body.facet.apple.ask.unmute = शरीर का आपका पहलू म्यूट है। उसे अपनी कसरतों, नींद और शरीर के दूसरे डेटा के लिए फिर चालू करें?

journal.window.import.body.facet.apple.files.named = इससे इस एक्सपोर्ट का सारा डेटा { $facet_name } में रखा जाएगा, जिसमें गतिविधियाँ व्यू पर पहले से दिख रहा डेटा भी शामिल है। प्रीव्यू बताता है कि उसमें से ज़्यादा से ज़्यादा कितने इस पहलू में आ सकते हैं।

journal.window.import.body.facet.apple.no.means = नहीं चुनने पर नई कसरतें और नींद गतिविधियाँ व्यू पर नहीं दिखेंगी, और सिर्फ़ कुछ पहलुओं तक सीमित एजेंट उन्हें नहीं देख पाएँगे। खोज और शरीर व्यू में वे फिर भी दिखती हैं।

journal.window.import.body.facet.apple.none.hint = इस इंपोर्ट की नई कसरतें और नींद गतिविधियाँ व्यू पर नहीं दिखेंगी, और सिर्फ़ कुछ पहलुओं तक सीमित एजेंट उन्हें नहीं देख पाएँगे। खोज और शरीर व्यू में वे फिर भी दिखती हैं।

journal.window.import.body.facet.shared.answer.failed = आपका जवाब सहेजा नहीं जा सका। फिर कोशिश करें।

journal.window.import.body.facet.shared.ask.make.body = कसरत के लिए शरीर का पहलू बनाएँ?

journal.window.import.body.facet.shared.ask.named = कसरत आपके चुने नाम वाले पहलू { $facet_name } में रखें?

journal.window.import.body.facet.shared.ask.unmute = शरीर का पहलू म्यूट है। कसरत के लिए म्यूट हटाएँ?

journal.window.import.body.facet.shared.files.named = इससे इस डाउनलोड की हर कसरत { $facet_name } में रखी जाएगी, जिसमें गतिविधियाँ व्यू पर पहले से दिख रही कसरत भी शामिल है। प्रीव्यू बताता है कि उनमें से कितनी इस पहलू में जाएँगी।

journal.window.import.body.facet.shared.heading = पहलू

journal.window.import.body.facet.shared.no = नहीं

journal.window.import.body.facet.shared.no.means = नहीं चुनने पर नई कसरतें गतिविधियाँ व्यू पर नहीं दिखेंगी, उनसे किसी व्यक्ति या चीज़ की पहचान नहीं होगी, और सिर्फ़ कुछ पहलुओं तक सीमित एजेंट उन्हें नहीं देख पाएँगे। खोज और शरीर व्यू में वे फिर भी दिखती हैं।

journal.window.import.body.facet.shared.none.hint = इस इंपोर्ट की नई कसरतें गतिविधियाँ व्यू पर नहीं दिखेंगी, उनसे किसी व्यक्ति या चीज़ की पहचान नहीं होगी, और सिर्फ़ कुछ पहलुओं तक सीमित एजेंट उन्हें नहीं देख पाएँगे। खोज और शरीर व्यू में वे फिर भी दिखती हैं।

journal.window.import.body.facet.shared.none.option = कोई पहलू नहीं

journal.window.import.body.facet.shared.offer.changed = दिखाए जाने के बाद पहलू वाला सवाल बदल गया, इसलिए जवाब सहेजा नहीं गया। कार्ड पर अब मौजूदा स्थिति दिख रही है।

journal.window.import.body.facet.shared.this.import = इस इंपोर्ट के लिए पहलू

journal.window.import.body.facet.shared.unanswered = पहले पहलू वाले सवाल का जवाब दें, फिर प्रीव्यू दोबारा देखें।

journal.window.import.body.facet.shared.yes = हाँ

journal.window.import.body.history.busy = { $reason }{ $slot1 }वह काम पूरा होने पर एक्सपोर्ट फिर इंपोर्ट करें।

journal.window.import.body.history.carried = पूरा होने से पहले रुक गया।{ $slot1 }{ $time } के इंपोर्ट ने काम आगे बढ़ाया।

journal.window.import.body.history.carried.running = पूरा होने से पहले रुक गया।{ $slot1 }{ $time } का इंपोर्ट अब चल रहा है और काम आगे बढ़ा रहा है।

journal.window.import.body.history.followed.done = पूरा होने से पहले रुक गया।{ $slot1 }{ $time } का इंपोर्ट{ $slot2 }उसके बाद चला।

journal.window.import.body.history.followed.running = पूरा होने से पहले रुक गया।{ $slot1 }{ $time } का इंपोर्ट{ $slot2 }अब चल रहा है।

journal.window.import.body.history.partly.saved.many = जर्नल के { $count }{ $slot1 }हिस्से पूरी तरह सहेजे नहीं गए। किसी भी { $slot2 } एक्सपोर्ट को फिर इंपोर्ट करने पर उन्हें सहेजने की फिर कोशिश होगी।

journal.window.import.body.history.partly.saved.one = जर्नल का 1 हिस्सा पूरी तरह सहेजा नहीं गया। किसी भी { $slot1 } एक्सपोर्ट को फिर इंपोर्ट करने पर उसे सहेजने की फिर कोशिश होगी।

journal.window.import.body.history.partly.saved.unknown = जर्नल के कुछ हिस्से पूरी तरह सहेजे नहीं गए। किसी भी { $slot1 } एक्सपोर्ट को फिर इंपोर्ट करने पर उन्हें सहेजने की फिर कोशिश होगी।

journal.window.import.body.history.stopped.default = पूरा होने से पहले रुक गया। काम पूरा करने के लिए एक्सपोर्ट फिर इंपोर्ट करें।

journal.window.import.body.history.time.label = { $day }{ $slot1 }{ $month },{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = शुरू नहीं हुआ

journal.window.import.body.label.failed = यहाँ नहीं लाया गया

journal.window.import.body.label.partly.saved = कुछ हिस्सा सहेजा गया

journal.window.import.body.label.saved = सहेज लिया गया

journal.window.import.body.label.stopped = रुक गया

journal.window.import.body.phase.words.place.sorting.what.it.read = पढ़ा गया डेटा छाँटा जा रहा है

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = पिछले इंपोर्ट से बचा डेटा जाँचा जा रहा है

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = जो सहेजा नहीं गया, उसकी फिर कोशिश जारी है

journal.window.import.body.phase.words.scan.reading.your.export = आपका एक्सपोर्ट पढ़ा जा रहा है

journal.window.import.body.phase.words.write.saving = सहेजा जा रहा है

journal.window.import.body.status.reason.busy = एक और { $slot1 } इंपोर्ट चल रहा था, इसलिए यह शुरू नहीं हुआ।

journal.window.import.body.status.reason.disk.full = काम पूरा होने से पहले जर्नल वाले कंप्यूटर की डिस्क भर गई।

journal.window.import.body.status.reason.export.incomplete = यह एक्सपोर्ट अधूरा लगता है, इसलिए इसका कोई हिस्सा सहेजा नहीं गया। { $slot1 } से फिर एक्सपोर्ट करें और नई कॉपी इंपोर्ट करें।

journal.window.import.body.status.reason.export.too.large = खोलने पर यह एक्सपोर्ट 68.7 { $slot1 } से बड़ा है। एक इंपोर्ट में इससे ज़्यादा नहीं पढ़ा जाता।

journal.window.import.body.status.reason.export.unreadable = यह एक्सपोर्ट पढ़ा नहीं जा सका। { $slot1 } से फिर एक्सपोर्ट करें और नई कॉपी इंपोर्ट करें।

journal.window.import.body.status.reason.facet = इसके लिए चुना गया पहलू म्यूट है या मौजूद नहीं है, इसलिए कुछ भी यहाँ नहीं लाया गया।

journal.window.import.body.status.reason.go.ahead = आपकी अनुमति नहीं मिली, इसलिए कुछ भी यहाँ नहीं लाया गया।

journal.window.import.body.status.reason.no.room = जिस कंप्यूटर पर जर्नल चलता है, वहाँ काम शुरू करने की जगह नहीं थी। इसलिए कुछ भी यहाँ नहीं लाया गया। जगह खाली करें, फिर एक्सपोर्ट दोबारा इंपोर्ट करें।

journal.window.import.body.status.reason.not.started = यह शुरू नहीं हुआ, इसलिए कुछ भी यहाँ नहीं लाया गया।

journal.window.import.body.status.reason.not.this.import = इस इंपोर्ट में वह एक्सपोर्ट नहीं है, इसलिए कुछ भी यहाँ नहीं लाया गया।

journal.window.import.body.status.reason.other = पूरा होने से पहले रुक गया।

journal.window.import.body.status.reason.permission = जर्नल को एक्सपोर्ट खोलने की अनुमति नहीं मिली।

journal.window.import.body.status.reason.preview.again = प्रीव्यू के बाद पहलू, समय क्षेत्र या एक्सपोर्ट बदल गया, इसलिए कुछ भी यहाँ नहीं लाया गया। { $slot1 } कार्ड से एक्सपोर्ट फिर इंपोर्ट करें।

journal.window.import.body.status.reason.whole.export = { $slot1 } इंपोर्ट हमेशा पूरा एक्सपोर्ट पढ़ता है, इसलिए कुछ भी यहाँ नहीं लाया गया।

journal.window.import.body.status.reason.windows.not.saving = जर्नल के लगातार बहुत से हिस्से सहेजे नहीं जा सके, इसलिए काम रुक गया।

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }जगह खाली करें, फिर एक्सपोर्ट दोबारा इंपोर्ट करें।

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }काम पूरा करने के लिए एक्सपोर्ट फिर इंपोर्ट करें।

journal.window.import.body.status.upload.limit.mac = यह एक्सपोर्ट 4.3 { $slot1 } से बड़ा है। इस पेज से इससे ज़्यादा अपलोड नहीं हो सकता। जर्नल ऐप के Journal मेनू में "एडमिन टर्मिनल खोलें" चुनें और चलाएँ: { $slot2 }

journal.window.import.body.status.upload.limit.other = यह एक्सपोर्ट 4.3 { $slot1 } से बड़ा है। इस पेज से इससे ज़्यादा अपलोड नहीं हो सकता। इसके बजाय जर्नल वाले कंप्यूटर के टर्मिनल में चलाएँ: { $slot2 }

journal.window.import.bulk.keep.file = इस फ़ाइल की एक कॉपी रखें

journal.window.import.bulk.keep.zip = पूरे { $slot1 } की एक कॉपी रखें

journal.window.import.bulk.paused = पुराने दिनों की प्रोसेसिंग रुकी हुई है। जब तक आप इसे फिर शुरू न करें, वे दिन प्रतीक्षा में रहेंगे।

journal.window.import.bulk.thoughts.zero = 0 विचार

journal.window.import.button.label.check.status = स्थिति जाँचें

journal.window.import.button.label.choose.folder = फ़ोल्डर चुनें

journal.window.import.button.label.next = आगे

journal.window.import.button.label.prev = वापस

journal.window.import.button.label.preview.import = इंपोर्ट का प्रीव्यू देखें

journal.window.import.button.label.validate = मान्य होने की जाँच करें

journal.window.import.catalog.empty = "{ $query }" से कोई इंपोर्टर मेल नहीं खाता।

journal.window.import.catalog.facets.aria = श्रेणी के अनुसार इंपोर्टर फ़िल्टर करें

journal.window.import.catalog.heading = किसी ऐप या एक्सपोर्ट से इंपोर्ट करें

journal.window.import.catalog.reset = सभी इंपोर्टर दिखाएँ

journal.window.import.catalog.search.aria = इंपोर्टर खोजें

journal.window.import.catalog.search.clear = खोज साफ़ करें

journal.window.import.catalog.search.placeholder = ऐप या फ़ॉर्मैट खोजें…

journal.window.import.column.heading.entries = प्रविष्टियाँ

journal.window.import.column.heading.file = फ़ाइल

journal.window.import.column.heading.imported.at = इंपोर्ट का समय

journal.window.import.column.heading.imported.to = इंपोर्ट की जगह

journal.window.import.column.heading.source = डेटा स्रोत

journal.window.import.column.heading.status = स्थिति

journal.window.import.consent.import.removal.erasenow.erase.now = अभी पूरी तरह मिटाएँ

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = पहचानी गई इकाइयों से भी इसका संदर्भ हटता है। इसकी आवाज़ के नमूने पहचानी हुई आवाज़ों से हटते हैं। आप जिन इकाइयों को सँभाल रहे हैं वे रहती हैं, और जर्नल ने उनके बारे में जो लिखा है उसमें इसका ज़िक्र अब भी हो सकता है।

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = पहचानी गई इकाइयों से भी इसका संदर्भ हटता है। इसकी आवाज़ के नमूने पहचानी हुई आवाज़ों से हटते हैं। आप जिन इकाइयों को सँभाल रहे हैं वे मिटाई नहीं जातीं, और जर्नल ने उनके बारे में जो लिखा है उसमें इसका ज़िक्र अब भी हो सकता है।

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = पहचानी गई इकाइयों से इनके संदर्भ भी हटते हैं। इनकी आवाज़ के नमूने पहचानी हुई आवाज़ों से हटते हैं। आप जिन इकाइयों को सँभाल रहे हैं वे रहती हैं, और जर्नल ने उनके बारे में जो लिखा है उसमें इनका ज़िक्र अब भी हो सकता है।

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = पहचानी गई इकाइयों से इनके संदर्भ भी हटते हैं। इनकी आवाज़ के नमूने पहचानी हुई आवाज़ों से हटते हैं। आप जिन इकाइयों को सँभाल रहे हैं वे मिटाई नहीं जातीं, और जर्नल ने उनके बारे में जो लिखा है उसमें इनका ज़िक्र अब भी हो सकता है।

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = इससे इस इंपोर्ट के अपने ये हिस्से पूरी तरह मिट जाएँगे:

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = इससे इस इंपोर्ट के अपने ये हिस्से ट्रैश में जाएँगे:

journal.window.import.consent.import.removal.movetotrash.move.to.trash = ट्रैश में भेजें

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = इससे हर इंपोर्ट के अपने खंड, उसकी रखी गई कोई भी मूल फ़ाइल और इंपोर्ट इतिहास में उसकी पंक्ति पूरी तरह मिट जाएगी।

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = इससे हर इंपोर्ट के अपने खंड, उसकी रखी गई कोई भी मूल फ़ाइल और इंपोर्ट इतिहास में उसकी पंक्ति ट्रैश में जाएगी।

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = यह अभी आपके जर्नल से हट जाएगा और इसे वापस नहीं ला सकेंगे।

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = यह अभी आपके जर्नल से हटकर ट्रैश में रहेगा, फिर पूरी तरह मिट जाएगा। तब तक इसे वापस ला सकते हैं।

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = ये अभी आपके जर्नल से हट जाएँगे और वापस नहीं लाए जा सकेंगे।

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = ये अभी आपके जर्नल से हटकर ट्रैश में रहेंगे, फिर पूरी तरह मिट जाएँगे। तब तक हर एक को वापस ला सकते हैं।

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = इनसे आया कुछ डेटा रह सकता है, क्योंकि उसे जर्नल में पहले किसी पुराने इंपोर्ट ने लाया था। वह डेटा उसी पुराने इंपोर्ट के साथ रहता है।

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = इनसे आया कुछ डेटा रह सकता है और मिटाया नहीं जाएगा, क्योंकि उसे जर्नल में पहले किसी पुराने इंपोर्ट ने लाया था। वह डेटा उसी पुराने इंपोर्ट के साथ रहता है।

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = इससे आया कुछ डेटा रह सकता है, क्योंकि उसे जर्नल में पहले किसी पुराने इंपोर्ट ने लाया था। वह डेटा उसी पुराने इंपोर्ट के साथ रहता है।

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = इससे आया कुछ डेटा रह सकता है और मिटाया नहीं जाएगा, क्योंकि उसे जर्नल में पहले किसी पुराने इंपोर्ट ने लाया था। वह डेटा उसी पुराने इंपोर्ट के साथ रहता है।

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = इससे बनी गतिविधियों से इसका संदर्भ अभी हटता है। इससे जुड़े दिनों और हफ़्तों के लिखे हुए विवरण खोज से हटते हैं। फिर जर्नल बचे डेटा और आपके चुने विश्लेषण से उन्हें दोबारा लिखता है।

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = आपके जर्नल में दूसरी जगह इससे बनी गतिविधियाँ, सार और पहचानी गई इकाइयाँ मिटती नहीं हैं और उनमें इसका ज़िक्र अब भी हो सकता है।

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = आपके जर्नल में दूसरी जगह इससे बनी गतिविधियाँ, सार और पहचानी गई इकाइयाँ वहीं रहती हैं और उनमें इसका ज़िक्र अब भी हो सकता है।

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = जर्नल में दूसरी जगह इनसे बनी गतिविधियाँ, सार और पहचानी गई इकाइयाँ मिटाई नहीं जातीं। उनमें इनका ज़िक्र अब भी हो सकता है।

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = जर्नल में दूसरी जगह इनसे बनी गतिविधियाँ, सार और पहचानी गई इकाइयाँ वहीं रहती हैं। उनमें इनका ज़िक्र अब भी हो सकता है।

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = इनसे बनी गतिविधियों से इनके संदर्भ अभी हट जाएँगे और इनके दिनों व हफ़्तों के लिखे हुए विवरण खोज से हट जाएँगे। फिर आपका जर्नल आपके चुने हुए विश्लेषण की मदद से बची हुई सामग्री से उन्हें फिर लिखेगा।

journal.window.import.consent.import.removal.title.delete.this.import = यह इंपोर्ट ट्रैश में भेजें?

journal.window.import.consent.import.removal.title.erase.this.import.now = यह इंपोर्ट अभी पूरी तरह मिटाएँ?

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = इससे आया सारा डेटा रहता है और मिटाया नहीं जाता, क्योंकि उसे जर्नल में पहले किसी पुराने इंपोर्ट ने लाया था। वह डेटा उसी पुराने इंपोर्ट के साथ रहता है।

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = इससे आया सारा डेटा रहता है, क्योंकि उसे जर्नल में पहले किसी पुराने इंपोर्ट ने लाया था। वह डेटा उसी पुराने इंपोर्ट के साथ रहता है।

journal.window.import.consent.removal.again.apple.health.erase = हर Apple Health एक्सपोर्ट में आपका पूरा इतिहास है। उसे फिर इंपोर्ट करने से यहाँ पूरी तरह मिटाया गया डेटा वापस आता है।

journal.window.import.consent.removal.again.apple.health.move = हर Apple Health एक्सपोर्ट में आपका पूरा इतिहास है। उसे फिर इंपोर्ट करने से यहाँ हटाया गया डेटा वापस आता है।

journal.window.import.consent.removal.again.oura.erase = Oura सिंक यहाँ पूरी तरह मिटाए गए डेटा को छोड़ देता है। उस इंपोर्ट के दिनों के लिए सिंक का अनुरोध करने पर डेटा वापस आता है।

journal.window.import.consent.removal.again.oura.move = Oura सिंक यहाँ हटाए गए डेटा को छोड़ देता है। उस इंपोर्ट के दिनों के लिए सिंक का अनुरोध करने पर डेटा वापस आता है।

journal.window.import.consent.removal.again.strava.erase = Strava का डाउनलोड फिर इंपोर्ट करने से यहाँ पूरी तरह मिटाई गई कसरतें वापस आती हैं।

journal.window.import.consent.removal.again.strava.move = Strava का डाउनलोड फिर इंपोर्ट करने से यहाँ हटाई गई कसरतें वापस आती हैं।

journal.window.import.consent.removal.multiple.erase = { $quantity ->
    [one] { $import_count } इंपोर्ट अभी पूरी तरह मिटाएँ?
   *[other] { $import_count } इंपोर्ट अभी पूरी तरह मिटाएँ?
    }

journal.window.import.consent.removal.multiple.move = { $quantity ->
    [one] { $import_count } इंपोर्ट ट्रैश में भेजें?
   *[other] { $import_count } इंपोर्ट ट्रैश में भेजें?
    }

journal.window.import.consent.removal.storage.total = कुल आकार: { $storage }

journal.window.import.content.fallback.activity.numbered = गतिविधि { $number }

journal.window.import.content.fallback.audio = ऑडियो इंपोर्ट

journal.window.import.content.fallback.conversation.numbered = बातचीत { $number }

journal.window.import.content.fallback.conversation.segment = बातचीत का खंड

journal.window.import.content.fallback.event.untitled = बिना शीर्षक का इवेंट

journal.window.import.content.fallback.image = इमेज इंपोर्ट

journal.window.import.content.fallback.note = नोट

journal.window.import.content.month.heading.count = { $quantity ->
    [one] { $month } { $year }, { $count } आइटम
   *[other] { $month } { $year }, { $count } आइटम
    }

journal.window.import.content.speaker.assistant = सहायक

journal.window.import.content.speaker.human = इंसान

journal.window.import.content.speaker.unknown = मालूम नहीं

journal.window.import.content.speaker.you = आप

journal.window.import.content.type.audio = ऑडियो

journal.window.import.content.type.conversation = चैट

journal.window.import.content.type.document = दस्तावेज़

journal.window.import.content.type.event = इवेंट

journal.window.import.content.type.highlight.group = हाइलाइट

journal.window.import.content.type.image = इमेज

journal.window.import.content.type.note = नोट

journal.window.import.content.type.pdf = PDF

journal.window.import.day.one.conflicts = परस्पर विरोधी वर्शन वाली प्रविष्टियाँ

journal.window.import.day.one.damaged = वे अटैचमेंट जिन्हें पढ़ा नहीं जा सका

journal.window.import.day.one.files = आपका जर्नल इस { $slot2 } की फ़ाइलें नहीं पढ़ सका। { $slot1 } का नया एक्सपोर्ट आज़माएँ।

journal.window.import.day.one.future = आज के बाद की तारीख वाली प्रविष्टियाँ

journal.window.import.day.one.identity = बिना { $slot1 } ID वाली प्रविष्टियाँ

journal.window.import.day.one.invalid = आपका जर्नल इस एक्सपोर्ट की प्रविष्टियाँ नहीं पढ़ सका। { $slot1 } का नया एक्सपोर्ट आज़माएँ।

journal.window.import.day.one.matched = आपके जर्नल में पहले से मौजूद प्रविष्टियाँ

journal.window.import.day.one.missing = एक्सपोर्ट में गायब अटैचमेंट

journal.window.import.day.one.removed = वे प्रविष्टियाँ जिन्हें आपने पहले हटाया था

journal.window.import.day.one.saved = आपका जर्नल यह पता नहीं लगा सका कि उसने { $slot1 } प्रविष्टि कहाँ सहेजी थी।

journal.window.import.day.one.size = यह एक्सपोर्ट पढ़ने के लिए बहुत बड़ा है। { $slot1 } का छोटा एक्सपोर्ट आज़माएँ।

journal.window.import.day.one.unlinked = बिना किसी मेल खाने वाली प्रविष्टि की फ़ाइलें

journal.window.import.day.one.unplaced = बिना इस्तेमाल करने लायक तारीख वाली प्रविष्टियाँ

journal.window.import.day.one.unsupported = ऐसे फ़ॉर्मैट के अटैचमेंट जिन्हें आपका जर्नल नहीं पढ़ सकता

journal.window.import.day.one.verify = आपका जर्नल इस एक्सपोर्ट में मौजूद एक अटैचमेंट की पुष्टि नहीं कर सका।

journal.window.import.day.one.version = आपका जर्नल { $slot1 } { $slot2 } एक्सपोर्ट का फ़ॉर्मैट वर्शन 1.0 पढ़ सकता है।

journal.window.import.daylio.added =
    { $count ->
        [one] { $count } प्रविष्टि जोड़ी गई।
       *[other] { $count } प्रविष्टियाँ जोड़ी गईं।
    }

journal.window.import.daylio.choice.add = { $sample } को अलग प्रविष्टि के रूप में जोड़ें

journal.window.import.daylio.choice.edit = { $sample } को इस Daylio प्रविष्टि से अपडेट करें

journal.window.import.daylio.choice.include = { $sample } शामिल करें

journal.window.import.daylio.choice.keep = { $sample } के लिए जर्नल में पहले से मौजूद प्रविष्टि रखें

journal.window.import.daylio.choice.keep.on = यह प्रविष्टि { $when } पर ही रखें

journal.window.import.daylio.choice.move.to = यह प्रविष्टि { $when } पर ले जाएँ

journal.window.import.daylio.choice.omit = { $sample } छोड़ दें

journal.window.import.daylio.choice.replace = { $sample } को इस प्रीव्यू में दिखाए गए समय पर ले जाएँ।

journal.window.import.daylio.conflict = वे दिन बदल गए। कुछ भी लिखा नहीं गया।

journal.window.import.daylio.days =
    { $count ->
        [one] { $count } दिन।
       *[other] { $count } दिन।
    }

journal.window.import.daylio.edited =
    { $count ->
        [one] { $count } प्रविष्टि अपडेट की गई।
       *[other] { $count } प्रविष्टियाँ अपडेट की गईं।
    }

journal.window.import.daylio.fold.ask = { $when } समय दो बार आया था। आपका मतलब कौन-से वाले से है?

journal.window.import.daylio.fold.earlier = पहले वाला

journal.window.import.daylio.fold.later = बाद वाला

journal.window.import.daylio.interrupted = इंपोर्ट पूरा होने से पहले रुक गया। फिर कोशिश करने के लिए फ़ाइल अब भी यहाँ है।

journal.window.import.daylio.kept = मूल फ़ाइल आपके जर्नल में बनी रहती है।

journal.window.import.daylio.moved =
    { $count ->
        [one] { $count } प्रविष्टि दूसरी जगह ले जाई गई।
       *[other] { $count } प्रविष्टियाँ दूसरी जगह ले जाई गईं।
    }

journal.window.import.daylio.page = पेज

journal.window.import.daylio.review.add =
    { $count ->
        [one] { $count } प्रविष्टि जोड़ी जाएगी।
       *[other] { $count } प्रविष्टियाँ जोड़ी जाएँगी।
    }

journal.window.import.daylio.review.move =
    { $count ->
        [one] { $count } प्रविष्टि दूसरी जगह जाएगी।
       *[other] { $count } प्रविष्टियाँ दूसरी जगह जाएँगी।
    }

journal.window.import.daylio.review.omit =
    { $count ->
        [one] { $count } प्रविष्टि छोड़ी जाएगी।
       *[other] { $count } प्रविष्टियाँ छोड़ी जाएँगी।
    }

journal.window.import.daylio.review.update =
    { $count ->
        [one] { $count } प्रविष्टि अपडेट की जाएगी।
       *[other] { $count } प्रविष्टियाँ अपडेट की जाएँगी।
    }

journal.window.import.daylio.row.date = प्रविष्टि { $record } की तारीख पढ़ी नहीं जा सकी।

journal.window.import.daylio.row.fields = प्रविष्टि { $record } में कॉलम की संख्या CSV हेडर से अलग है।

journal.window.import.daylio.row.gap = चुने गए टाइम ज़ोन में घड़ियाँ प्रविष्टि { $record } का समय छोड़कर आगे बढ़ गई थीं।

journal.window.import.daylio.row.time = प्रविष्टि { $record } का समय पढ़ा नहीं जा सका।

journal.window.import.daylio.selection = आपके इंपोर्ट विकल्पों में से एक अब उपलब्ध नहीं है। अपने विकल्प जाँचें और फिर कोशिश करें।

journal.window.import.daylio.skipped =
    { $count ->
        [one] { $count } प्रविष्टि छोड़ी गई।
       *[other] { $count } प्रविष्टियाँ छोड़ी गईं।
    }

journal.window.import.daylio.stale = यह प्रीव्यू अब आपके जर्नल से मेल नहीं खाता। इंपोर्ट की समीक्षा फिर करें।

journal.window.import.daylio.unchanged = कोई नई प्रविष्टि नहीं जोड़ी गई।

journal.window.import.daylio.zone = टाइम ज़ोन

journal.window.import.daylio.zone.unknown = { $zone } टाइम ज़ोन पहचाना नहीं गया।

journal.window.import.detail.content.attendees = { $quantity ->
    [one] { $count } उपस्थित व्यक्ति
   *[other] { $count } उपस्थित व्यक्ति
    }

journal.window.import.detail.content.duration.minutes = { $minutes } मिनट

journal.window.import.detail.content.highlights = { $quantity ->
    [one] { $count } हाइलाइट
   *[other] { $count } हाइलाइट
    }

journal.window.import.detail.content.messages = { $quantity ->
    [one] { $count } संदेश
   *[other] { $count } संदेश
    }

journal.window.import.detail.content.summary.count = { $quantity ->
    [one] { $source_name }, { $count } आइटम
   *[other] { $source_name }, { $count } आइटम
    }

journal.window.import.detail.count.entities = { $quantity ->
    [one] { $count } पहचानी गई इकाई
   *[other] { $count } पहचानी गई इकाइयाँ
    }

journal.window.import.detail.count.entries = { $quantity ->
    [one] { $count } प्रविष्टि
   *[other] { $count } प्रविष्टियाँ
    }

journal.window.import.detail.count.files = { $quantity ->
    [one] { $count } फ़ाइल
   *[other] { $count } फ़ाइलें
    }

journal.window.import.detail.duration.completed.day = { $quantity ->
    [one] { $count } दिन में पूरा हुआ
   *[other] { $count } दिन में पूरा हुआ
    }

journal.window.import.detail.duration.completed.hour = { $quantity ->
    [one] { $count } घंटे में पूरा हुआ
   *[other] { $count } घंटे में पूरा हुआ
    }

journal.window.import.detail.duration.completed.minute = { $quantity ->
    [one] { $count } मिनट में पूरा हुआ
   *[other] { $count } मिनट में पूरा हुआ
    }

journal.window.import.detail.duration.completed.short = एक मिनट से कम में पूरा हुआ

journal.window.import.detail.duration.elapsed.day = { $quantity ->
    [one] { $count } दिन
   *[other] { $count } दिन
    }

journal.window.import.detail.duration.elapsed.hour = { $quantity ->
    [one] { $count } घंटा
   *[other] { $count } घंटे
    }

journal.window.import.detail.duration.elapsed.minute = { $quantity ->
    [one] { $count } मिनट
   *[other] { $count } मिनट
    }

journal.window.import.detail.duration.elapsed.short = एक मिनट से कम

journal.window.import.detail.heading.timestamp = इंपोर्ट: { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
    [one] शरीर के 1 दिन का डेटा आर्काइव में छिपा था, इसलिए इस जर्नल में भी छिपा है।
   *[other] शरीर के { $count } दिनों का डेटा आर्काइव में छिपा था, इसलिए इस जर्नल में भी छिपा है।
    }

journal.window.import.detail.merge.clock.hours = { $quantity ->
    [one] { $source } का 1 घंटे का डेटा गलत समय पर दिख सकता है। वह { $source } के लिए इस जर्नल में रखे गए समय क्षेत्र से अलग समय क्षेत्र में सहेजा गया था।
   *[other] { $source } का { $count } घंटे का डेटा गलत समय पर दिख सकता है। वह { $source } के लिए इस जर्नल में रखे गए समय क्षेत्र से अलग समय क्षेत्र में सहेजा गया था।
    }

journal.window.import.detail.merge.clock.under.hour = { $source } का एक घंटे से कम का डेटा गलत समय पर दिख सकता है। यह उस समय क्षेत्र से अलग समय क्षेत्र में सहेजा गया था जो इस जर्नल में { $source } के लिए दर्ज है।

journal.window.import.detail.merge.copied = { $quantity ->
    [one] { $count } कॉपी हुए
   *[other] { $count } कॉपी हुए
    }

journal.window.import.detail.merge.errored =
    { $quantity ->
    [one] { $count } में त्रुटि
   *[other] { $count } में त्रुटि
    }

journal.window.import.detail.merge.links.left.out = { $quantity ->
    [one] पहचानी गई इकाइयों से जुड़े { $count } लिंक शामिल नहीं
   *[other] पहचानी गई इकाइयों से जुड़े { $count } लिंक शामिल नहीं
    }

journal.window.import.detail.merge.owner.collision = यह जर्नल { $journal_owner } का है। इंपोर्ट किए गए जर्नल में { $archive_owner } को उसके मालिक के रूप में दर्ज किया गया है। इस जर्नल का मालिक वही है। दूसरे व्यक्ति को एक सामान्य पहचानी गई इकाई के रूप में शामिल किया गया।

journal.window.import.detail.merge.owner.collision.staged = यह जर्नल अब भी { $journal_owner } का है। इंपोर्ट किए गए जर्नल में { $archive_owner } को मालिक के रूप में दर्ज किया गया है। दूसरे व्यक्ति के विवरण रोककर रखे गए और इस जर्नल में नहीं जोड़े गए।

journal.window.import.detail.merge.skipped = { $quantity ->
    [one] { $count } छोड़े गए
   *[other] { $count } छोड़े गए
    }

journal.window.import.detail.merge.staged = { $quantity ->
        [one] { $count } रोककर रखी गई, जोड़ी नहीं गई
       *[other] { $count } रोककर रखी गईं, जोड़ी नहीं गईं
    }

journal.window.import.detail.merge.staged.omitted = { $quantity ->
        [one] { $count } और रोककर रखी गई
       *[other] { $count } और रोककर रखी गईं
    }

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable = { $quantity ->
    [one] 1 पेज निकाला नहीं जा सका
   *[other] { $count } पेज निकाले नहीं जा सके
    }

journal.window.import.detail.preview.recordings = { $recording_quantity ->
    [one] { $day_quantity ->
        [one] { $days } दिन में { $recordings } खंड
       *[other] { $days } दिनों में { $recordings } खंड
    }
   *[other] { $day_quantity ->
        [one] { $days } दिन में { $recordings } खंड
       *[other] { $days } दिनों में { $recordings } खंड
    }
    }

journal.window.import.detail.provenance.importer = { $source_type } इंपोर्टर

journal.window.import.detail.provenance.processed = प्रोसेसिंग पूरी हुई { $finished_at }

journal.window.import.drop.already.imported = पहले से आपके जर्नल में है।

journal.window.import.drop.analyzing = { $filename } की जाँच हो रही है…

journal.window.import.drop.aria = इंपोर्ट करने के लिए फ़ाइलें छोड़ें

journal.window.import.drop.choose = फ़ाइलें चुनें…

journal.window.import.drop.clear = बंद करें

journal.window.import.drop.confirm.cta = विवरण की पुष्टि करें

journal.window.import.drop.continue.cta = { $source } के साथ आगे बढ़ें

journal.window.import.drop.error.generic = यह फ़ाइल पढ़ी नहीं जा सकी। फिर कोशिश करें।

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = फ़ाइलें यहाँ छोड़ें

journal.window.import.drop.open.existing = मौजूदा इंपोर्ट खोलें

journal.window.import.drop.override.error = इंपोर्टर बदला नहीं जा सका। फिर कोशिश करें।

journal.window.import.drop.override.label = गलत इंपोर्टर?

journal.window.import.drop.override.saving = इंपोर्टर बदला जा रहा है…

journal.window.import.drop.paste = टेक्स्ट पेस्ट करें

journal.window.import.drop.recognized = { $source } पहचाना गया · { $filename }

journal.window.import.drop.review.cta = इंपोर्ट से पहले समीक्षा करें

journal.window.import.drop.subtitle = Day One, Google Takeout, ChatGPT, PDF, ऑडियो या इमेज। आपका जर्नल खुद समझ लेता है कि वह क्या है।

journal.window.import.drop.sync.prompt.ics.body = आप iPhone, iPad या Android के solstone ऐप से कैलेंडर इवेंट लगातार ला सकते हैं, या यह फ़ाइल एक बार इंपोर्ट कर सकते हैं।

journal.window.import.drop.sync.prompt.ics.heading = कैलेंडर इवेंट लगातार लाएँ, या यह फ़ाइल एक बार इंपोर्ट करें?

journal.window.import.drop.sync.prompt.ics.once = यह फ़ाइल एक बार इंपोर्ट करें

journal.window.import.drop.sync.prompt.ics.sync = डेटा स्रोत में कैलेंडर देखें

journal.window.import.field.label.context = संदर्भ

journal.window.import.field.label.date = तारीख

journal.window.import.field.label.keep.originals = मूल प्रतियाँ रखें

journal.window.import.field.label.manifest.filename = मैनिफ़ेस्ट फ़ाइल का नाम

journal.window.import.field.label.source = डेटा स्रोत

journal.window.import.field.label.time.zone.in.recording.filenames = रिकॉर्डिंग फ़ाइलों के नाम में समय क्षेत्र

journal.window.import.field.placeholder.e.g.paste.from.notes.app = जैसे नोट्स ऐप से पेस्ट करें

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = जैसे rae का joe के साथ दोपहर का खाना

journal.window.import.field.placeholder.e.g.weekly.planning = जैसे हफ़्ते की योजना

journal.window.import.field.placeholder.paste.text.here = यहाँ टेक्स्ट पेस्ट करें…

journal.window.import.field.placeholder.search.items = आइटम खोजें…

journal.window.import.guide.apple.health.line1 = अपना { $slot1 } एक्सपोर्ट लें

journal.window.import.guide.apple.health.line11 = इंपोर्ट करने से पहले

journal.window.import.guide.apple.health.line13 = यह इंपोर्ट कसरत, नींद, ध्यान का समय, हृदय गति और दूसरी रीडिंग, कदम या दूरी जैसे दिन के कुल और खाने या लक्षणों जैसी दर्ज प्रविष्टियाँ पढ़ता है। बाकी डेटा छोड़ दिया जाता है। सार में छूटे रिकॉर्ड के प्रकार दिखते हैं। पढ़ा गया डेटा जर्नल फ़ोल्डर में रहता है, इसलिए फ़ोल्डर की कॉपी के साथ जाता है। एन्क्रिप्टेड बैकअप इस्तेमाल करते हैं, तो उसमें भी यह डेटा शामिल है। इंपोर्ट के बाद एक्सपोर्ट फ़ाइल खुद नहीं रखी जाती।

journal.window.import.guide.apple.health.line15 = वही एक्सपोर्ट फिर इंपोर्ट करने से सिर्फ़ वही वापस आता है जिसे आपने मिटाया था, और नए एक्सपोर्ट से नया डेटा भी जुड़ता है। शरीर व्यू पर छिपाया गया दिन छिपा रहता है।

journal.window.import.guide.apple.health.line3.v2 = अपने iPhone पर **सेहत** ऐप खोलें

journal.window.import.guide.apple.health.line4.v2 = **सारांश** पर टैप करें, फिर ऊपर दाईं ओर अपनी तस्वीर या नाम के शुरुआती अक्षरों पर टैप करें

journal.window.import.guide.apple.health.line5.v2 = **सभी सेहत डेटा एक्सपोर्ट करें** पर टैप करें, फिर **एक्सपोर्ट करें** पर। लंबे इतिहास में समय लग सकता है। पूरा होने तक ऐप खुला रखें

journal.window.import.guide.apple.health.line6 = { $slot1 } उस डिवाइस पर भेजें जिससे आप अपलोड कर रहे हैं। Mac पर { $slot2 } से भेज सकते हैं या फ़ाइल ऐप में सहेजकर कॉपी कर सकते हैं

journal.window.import.guide.apple.health.line7 = इसे यहाँ अपलोड करें

journal.window.import.guide.apple.health.line9 = अगर एक्सपोर्ट लगभग तुरंत पूरा हो और फ़ाइल बहुत छोटी हो, तो एक्सपोर्ट नहीं हुआ। फिर एक्सपोर्ट करें।

journal.window.import.guide.apple.journal.line1 = अपना { $slot1 } एक्सपोर्ट लें

journal.window.import.guide.apple.journal.line11 = वही एक्सपोर्ट फिर इंपोर्ट करने पर यहाँ पहले से मौजूद प्रविष्टियाँ, फ़ोटो और रिकॉर्डिंग छूट जाती हैं, और नए एक्सपोर्ट से बदला हुआ या नया डेटा जुड़ता है। इंपोर्ट के बाद यह एक्सपोर्ट खुद नहीं रखा जाता।

journal.window.import.guide.apple.journal.line3.v2 = अपने iPhone या iPad पर **सेटिंग** खोलें, **ऐप्स** पर टैप करें, **जर्नल** पर टैप करें, फिर **सभी जर्नल एंट्री एक्सपोर्ट करें** पर टैप करें और { $slot1 } फ़ोल्डर को **फ़ाइल** ऐप में सहेजें।

journal.window.import.guide.apple.journal.line4.v2 = अपने Mac पर **जर्नल** खोलें, **फ़ाइल > एक्सपोर्ट करें** चुनें और { $slot1 } फ़ोल्डर सहेजें।

journal.window.import.guide.apple.journal.line5 = यहाँ अपलोड करने के लिए { $slot1 } फ़ोल्डर को .zip में कंप्रेस करें, या अपने iPhone, iPad या Mac पर solstone ऐप से फ़ोल्डर इंपोर्ट करें।

journal.window.import.guide.apple.journal.line7 = इंपोर्ट करने से पहले

journal.window.import.guide.apple.journal.line9 = यह इंपोर्ट आपकी प्रविष्टियाँ, प्रॉम्प्ट, मूड, जगहें, कसरत कार्ड, फ़ोटो और आवाज़ की रिकॉर्डिंग पढ़ता है। आवाज़ की रिकॉर्डिंग बैकग्राउंड में टेक्स्ट में बदली जाती हैं। HEIC फ़ोटो शामिल करने के लिए अपने iPhone, iPad या Mac पर solstone ऐप से फ़ोल्डर इंपोर्ट करें, जो उन्हें आपके जर्नल में जाने से पहले JPEG में बदलता है। सीधे .zip अपलोड करने पर HEIC फ़ोटो छूट जाती हैं और यह बताया जाता है कि कितनी फ़ोटो शामिल नहीं की गईं।

journal.window.import.guide.chatgpt.line1 = अपना { $slot1 } इतिहास एक्सपोर्ट करें

journal.window.import.guide.chatgpt.line3 = [{ $slot1 }]({ $slot2 }) खोलें

journal.window.import.guide.chatgpt.line4 = नीचे बाईं ओर अपने प्रोफ़ाइल आइकन पर क्लिक करें

journal.window.import.guide.chatgpt.line5 = { $slot1 } चुनें

journal.window.import.guide.chatgpt.line6 = { $slot1 } पर जाएँ

journal.window.import.guide.chatgpt.line7 = { $slot1 } पर क्लिक करें

journal.window.import.guide.chatgpt.line8 = डाउनलोड लिंक वाला ईमेल मिलेगा। इसमें कुछ मिनट लग सकते हैं

journal.window.import.guide.chatgpt.line9 = ईमेल से { $slot1 } फ़ाइल डाउनलोड करें

journal.window.import.guide.claude.line1 = अपना { $slot1 } इतिहास एक्सपोर्ट करें

journal.window.import.guide.claude.line3 = [{ $slot1 }]({ $slot2 }) खोलें

journal.window.import.guide.claude.line4 = नीचे बाईं ओर अपने प्रोफ़ाइल आइकन पर क्लिक करें

journal.window.import.guide.claude.line5 = { $slot1 } चुनें

journal.window.import.guide.claude.line6 = साइडबार में { $slot1 } चुनें, फिर स्क्रोल करके { $slot2 } सेक्शन पर जाएँ

journal.window.import.guide.claude.line7 = { $slot1 } पर क्लिक करें

journal.window.import.guide.claude.line8 = डाउनलोड लिंक वाला ईमेल मिलेगा

journal.window.import.guide.claude.line9 = ईमेल से { $slot1 } फ़ाइल डाउनलोड करें

journal.window.import.guide.day.one.copy = मूल प्रति रखने से पूरा { $slot1 } सहेजा जाता है, जिसमें चुनी हुई तारीखों के बाहर की प्रविष्टियाँ भी शामिल हैं।

journal.window.import.guide.day.one.export = { $slot1 } में अपना जर्नल { $slot2 } के रूप में एक्सपोर्ट करें और जो मीडिया लाना चाहते हैं, उसे शामिल करें। एक्सपोर्ट को ZIP ही रखें।

journal.window.import.guide.day.one.review = जब आपका जर्नल { $slot1 } जाँच ले, तो तारीख की सीमा चुनें ताकि दिखे कि इंपोर्ट से कितने दिन बदलेंगे।

journal.window.import.guide.daylio.export = { $slot1 } में { $slot2 }, फिर { $slot3 } खोलें और { $slot4 } चुनें।

journal.window.import.guide.daylio.media = फ़ोटो और वॉइस मेमो { $slot1 } में ही रहते हैं। { $slot2 } में आपकी प्रविष्टियाँ टेक्स्ट के रूप में आती हैं।

journal.window.import.guide.daylio.share = फ़ाइल को solstone ऐप के साथ साझा करें या यहाँ चुनें।

journal.window.import.guide.daylio.title = अपना { $slot1 } एक्सपोर्ट लें

journal.window.import.guide.facebook.download = फ़ाइलें तैयार होने पर { $slot1 } आपको बताता है। उन्हें जल्दी डाउनलोड करें, क्योंकि लिंक की समय-सीमा खत्म हो जाती है।

journal.window.import.guide.facebook.encrypted = एंड-टू-एंड एन्क्रिप्टेड { $slot1 } चैट अलग डाउनलोड में आती हैं। इस इंपोर्ट में वह { $slot2 } नहीं लाया जा सकता।

journal.window.import.guide.facebook.format = फ़ॉर्मैट में { $slot1 } और तारीख की सीमा में पूरा समय चुनें। हो सकता है कि वहाँ पहले से कुछ और चुना हो।

journal.window.import.guide.facebook.left = आपका जर्नल आपकी पोस्ट और एल्बम की तस्वीरों की छोटी कॉपी रखता है, और आप चुनें तो चैट की तस्वीरों की भी। इस इंपोर्ट में वीडियो, { $slot1 } वॉइस संदेश या पूरे आकार की तस्वीरें नहीं लाई जातीं।

journal.window.import.guide.facebook.open = { $slot1 } पर सेटिंग्स खोलें और अपनी जानकारी एक्सपोर्ट करने का विकल्प ढूँढें। इसे अपने डिवाइस पर एक्सपोर्ट करना चुनें।

journal.window.import.guide.facebook.several = अगर आपको एक से ज़्यादा { $slot1 } मिलें, तो उससे शुरू करें जिसमें आपकी पोस्ट या चैट हैं। जिनमें सिर्फ़ तस्वीरें और वीडियो हैं, उन्हें आप इंपोर्ट शुरू करने से पहले उसमें जोड़ सकते हैं।

journal.window.import.guide.facebook.sign.in = इंपोर्ट के बाद आपका जर्नल { $slot1 } नहीं रखता। आपकी डाउनलोड की हुई फ़ाइल में सहेजा गया { $slot2 } साइन-इन हो सकता है, इसलिए काम पूरा होने पर उसे मिटा दें।

journal.window.import.guide.gemini.line1 = अपना { $slot1 } इतिहास एक्सपोर्ट करें

journal.window.import.guide.gemini.line10 = तैयार होने पर { $slot1 } फ़ाइल डाउनलोड करें

journal.window.import.guide.gemini.line3 = [{ $slot1 }]({ $slot2 }) पर जाएँ

journal.window.import.guide.gemini.line4 = { $slot1 } पर क्लिक करें

journal.window.import.guide.gemini.line5 = नीचे स्क्रोल करें और सिर्फ़ { $slot1 } चुनें

journal.window.import.guide.gemini.line6 = { $slot1 } पर क्लिक करें, फिर { $slot2 } के अलावा बाकी सभी विकल्पों से चयन हटाएँ

journal.window.import.guide.gemini.line7 = { $slot1 } पर क्लिक करें, फिर नीचे स्क्रोल करके { $slot2 } पर क्लिक करें

journal.window.import.guide.gemini.line8 = { $slot1 }, फ़ाइल का प्रकार { $slot2 } और अपनी पसंद का आकार चुनें

journal.window.import.guide.gemini.line9 = { $slot1 } पर क्लिक करें। आपके इतिहास के आधार पर कुछ मिनट से कुछ घंटे तक लग सकते हैं

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = साइडबार में वह कैलेंडर चुनें जिसे एक्सपोर्ट करना है

journal.window.import.guide.ics.line11 = { $slot1 } पर जाएँ

journal.window.import.guide.ics.line12 = { $slot1 } फ़ाइल सहेजें

journal.window.import.guide.ics.line13 = इसे यहाँ अपलोड करें

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = [{ $slot1 } कैलेंडर]({ $slot2 }) खोलें

journal.window.import.guide.ics.line18 = { $slot1 } पर जाएँ

journal.window.import.guide.ics.line19 = { $slot1 } चुनें

journal.window.import.guide.ics.line20 = { $slot1 } में कैलेंडर चुनें, फिर { $slot2 } चुनें

journal.window.import.guide.ics.line21 = डाउनलोड करने के लिए { $slot1 } लिंक पर क्लिक करें

journal.window.import.guide.ics.line22 = { $slot1 } फ़ाइल यहाँ अपलोड करें

journal.window.import.guide.ics.line3 = [{ $slot1 } की सेटिंग्स]({ $slot2 }) खोलें

journal.window.import.guide.ics.line4 = { $slot1 } पर क्लिक करें। एक { $slot2 } फ़ाइल डाउनलोड होगी जिसमें हर कैलेंडर की { $slot3 } फ़ाइलें हैं

journal.window.import.guide.ics.line5 = { $slot1 } फ़ाइल यहाँ अपलोड करें

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = अपने Mac पर { $slot1 } ऐप खोलें

journal.window.import.guide.journal.archive.line1 = जर्नल दूसरी जगह ले जाना

journal.window.import.guide.journal.archive.line3 = जिस जर्नल को दूसरी जगह ले जाना है, उसकी इंपोर्ट स्क्रीन खोलें।

journal.window.import.guide.journal.archive.line4 = { $slot1 } चुनें और फिर { $slot2 } चुनें।

journal.window.import.guide.journal.archive.line5 = डाउनलोड की गई { $slot1 } इस जर्नल में लाएँ।

journal.window.import.guide.journal.archive.line6 = यहाँ { $slot1 } अपलोड करें। उसमें शामिल दिन जाँचने के लिए { $slot2 } चुनें, फिर मिलाने के लिए { $slot3 } चुनें।

journal.window.import.guide.journal.archive.line8 = अगर दूसरा जर्नल किसी और कंप्यूटर पर है, तो पहले उसकी इंपोर्ट स्क्रीन से { $slot1 } डाउनलोड करें, फिर यहाँ अपलोड करें।

journal.window.import.guide.journal.archive.v2.heading = दूसरे जर्नल का एक्सपोर्ट मिलाएँ

journal.window.import.guide.journal.archive.v2.intro = मिलाने से इस जर्नल में डेटा जुड़ता है। इससे कुछ पहले की स्थिति में वापस नहीं जाता।

journal.window.import.guide.journal.archive.v2.note = .zip आपके जर्नल की पढ़ी जा सकने वाली कॉपी है। मिलाने का काम पूरा होने पर इसे डाउनलोड से हटा दें।

journal.window.import.guide.journal.archive.v2.step1 = दूसरे जर्नल में पूरी .zip कॉपी बनाने के लिए एक्सपोर्ट खोलें।

journal.window.import.guide.journal.archive.v2.step2 = वह .zip फ़ाइल इस कंप्यूटर पर लाकर नीचे अपलोड करें।

journal.window.import.guide.journal.archive.v2.step3 = फ़ाइल में क्या है यह जाँचने के लिए "प्रीव्यू" चुनें, फिर इस जर्नल में मिलाने की पुष्टि करें।

journal.window.import.guide.linkedin.also = इस इंपोर्ट से आपके लेख, सिफ़ारिशें और प्रोफ़ाइल भी आते हैं, और वे चैट भी जिनमें आपने लिखा था।

journal.window.import.guide.linkedin.choose = बड़ा डेटा आर्काइव चुनें, फिर उसका अनुरोध करें। छोटे विकल्पों में आपकी पोस्ट, टिप्पणियाँ और रिएक्शन शामिल नहीं होते।

journal.window.import.guide.linkedin.discard = इंपोर्ट के बाद आपका जर्नल { $slot1 } नहीं रखता। आपकी डाउनलोड की हुई फ़ाइल में अब भी आपके संदेश और खाते का विवरण हो सकता है, इसलिए काम पूरा होने पर उसे मिटा दें।

journal.window.import.guide.linkedin.download = वह ईमेल आने के बाद { $slot1 } जल्दी डाउनलोड करें। लिंक 72 घंटे बाद काम करना बंद कर देता है।

journal.window.import.guide.linkedin.left = इसमें तस्वीरें, वीडियो या संदेशों में भेजी गई फ़ाइलें नहीं लाई जातीं।

journal.window.import.guide.linkedin.open = कंप्यूटर पर { $slot1 } की "डेटा प्राइवेसी" सेटिंग्स खोलें और अपने डेटा की कॉपी पाने का विकल्प ढूँढें।

journal.window.import.guide.linkedin.wait = { $slot1 } एक ईमेल कुछ ही मिनटों में और दूसरा दो दिन बाद तक भेज सकता है। दूसरे ईमेल की प्रतीक्षा करें, उसमें सब कुछ होता है।

journal.window.import.guide.mem.open = कंप्यूटर पर { $slot1 } की सेटिंग्स खोलें, "{ $slot2 }" चुनें, फिर "{ $slot3 }" चुनें।

journal.window.import.guide.mem.choose = "{ $slot1 }" चुनें और एक्सपोर्ट शुरू करें।

journal.window.import.guide.mem.download = तैयार होने पर { $slot1 } डाउनलोड करें और उसे जैसी है वैसी ही लाएँ। उसे अनज़िप न करें।

journal.window.import.guide.mem.also = हर नोट उस दिन पर जाता है जब आपने उसे { $slot1 } में बनाया था, अपने कलेक्शन के नामों के साथ। उसकी तस्वीरें भी उसी दिन पर जाती हैं। मीटिंग ट्रांसक्रिप्ट तब लाई जाती है जब वह नोट में हो या उस टेक्स्ट फ़ाइल में हो जिसका लिंक नोट में है।

journal.window.import.guide.mem.left = रिकॉर्डिंग, PDF और दूसरी फ़ाइलें अभी नहीं लाई जातीं। अपनी रिकॉर्डिंग रखने के लिए, ऑडियो रिकॉर्डिंग चुनकर दूसरा एक्सपोर्ट करें और वह { $slot1 } संभालकर रखें।

journal.window.import.guide.mem.discard = इंपोर्ट के बाद आपका जर्नल { $slot1 } की अपनी कॉपी मिटा देता है। अपनी डाउनलोड की हुई फ़ाइल रखें। { $slot2 } 15 जनवरी 2027 को बंद हो रहा है, और उसके बाद आप फिर से एक्सपोर्ट नहीं कर सकेंगे।

journal.window.import.guide.step.number = चरण { $step_number }

journal.window.import.guide.strava.line1 = अपना { $slot1 } डाउनलोड लें

journal.window.import.guide.strava.line10 = डाउनलोड बड़ा हो सकता है क्योंकि उसमें आपकी फ़ोटो और दूसरा डेटा है। इंपोर्ट उसके अंदर की सिर्फ़ कसरतों की सूची { $slot1 } खोलता है। बाकी डेटा अपलोड न करना हो, तो ZIP खोलें और सिर्फ़ वह फ़ाइल अपलोड करें।

journal.window.import.guide.strava.line12 = इंपोर्ट करने से पहले

journal.window.import.guide.strava.line14 = ये कसरतें जर्नल के फ़ोल्डर में रखी जाती हैं, इसलिए फ़ोल्डर की कॉपी के साथ जाती हैं। एन्क्रिप्टेड बैकअप इस्तेमाल करते हैं, तो कसरतें उसमें भी शामिल हैं। इंपोर्ट के बाद { $slot1 } डाउनलोड खुद नहीं रखा जाता।

journal.window.import.guide.strava.line3 = कंप्यूटर पर strava.com में साइन इन करें। डाउनलोड सिर्फ़ { $slot1 } की वेबसाइट पर मिलता है, उसके ऐप में नहीं

journal.window.import.guide.strava.line4 = ऊपर दाईं ओर अपने नाम पर पॉइंटर ले जाएँ और { $slot1 } चुनें

journal.window.import.guide.strava.line5 = { $slot1 } चुनें, फिर { $slot3 } के नीचे { $slot2 } चुनें

journal.window.import.guide.strava.line6 = { $slot1 } चुनें

journal.window.import.guide.strava.line7 = { $slot1 } लिंक वाला ईमेल भेजता है। इसमें कुछ घंटे लग सकते हैं। { $slot2 } फ़ाइल डाउनलोड करें

journal.window.import.guide.strava.line8 = इसे यहाँ अपलोड करें

journal.window.import.handoff.busy = ऐप अभी फ़ाइलें जोड़ रहा है। थोड़ी देर में फिर कोशिश करें।

journal.window.import.handoff.cancelled = कोई फ़ाइल नहीं चुनी गई

journal.window.import.handoff.date = तारीख चुनें, या जर्नल को चुनने देने के लिए इसे खाली छोड़ें।

journal.window.import.handoff.delivered = जर्नल तक पहुँचा: { $name }

journal.window.import.handoff.device = { $device } से

journal.window.import.handoff.health.expiry = एक घंटे के अंदर इस एक्सपोर्ट की समीक्षा करें। उसके बाद जर्नल प्रतीक्षा में रखी कॉपी हटा देगा।

journal.window.import.handoff.health.review = Apple Health इंपोर्ट की समीक्षा करें

journal.window.import.handoff.health.unavailable = यह एक्सपोर्ट नहीं खुल सका। समीक्षा करने के लिए इसे फिर चुनें।

journal.window.import.handoff.notebook = नोटबुक का नाम (वैकल्पिक)

journal.window.import.handoff.origin.android = Android के लिए solstone ऐप से

journal.window.import.handoff.origin.browser = आपके ब्राउज़र से

journal.window.import.handoff.origin.cli = कमांड लाइन से

journal.window.import.handoff.origin.desktop = कंप्यूटर से

journal.window.import.handoff.origin.ios = iPhone और iPad के लिए solstone ऐप से

journal.window.import.handoff.origin.linux = Linux के लिए solstone ऐप से

journal.window.import.handoff.origin.macos = Mac के लिए solstone ऐप से

journal.window.import.handoff.origin.mobile = मोबाइल डिवाइस से

journal.window.import.handoff.origin.windows = Windows के लिए solstone ऐप से

journal.window.import.handoff.refused = ऐप यह फ़ाइल नहीं जोड़ सका। फिर कोशिश करें।

journal.window.import.handoff.sending = भेजा जा रहा है: { $name }

journal.window.import.handoff.waiting = भेजने की प्रतीक्षा: { $name }

journal.window.import.history.archive.left.out = { $quantity ->
    [one] आर्काइव से बाहर: { $count } फ़ाइल
   *[other] आर्काइव से बाहर: { $count } फ़ाइलें
    }

journal.window.import.history.archive.processing = { $quantity ->
    [one] प्रोसेसिंग की प्रतीक्षा: { $count }
   *[other] प्रोसेसिंग की प्रतीक्षा: { $count }
    }

journal.window.import.history.archive.rejected = { $quantity ->
    [one] अस्वीकृत: { $count } हिस्सा
   *[other] अस्वीकृत: { $count } हिस्से
    }

journal.window.import.history.archive.remaining = { $quantity ->
    [one] सहेजना बाकी: { $count }
   *[other] सहेजना बाकी: { $count }
    }

journal.window.import.history.archive.saved = { $quantity ->
    [one] सहेजा गया: { $count } हिस्सा
   *[other] सहेजे गए: { $count } हिस्से
    }

journal.window.import.history.archive.unavailable = { $quantity ->
    [one] उपलब्ध नहीं: { $count }
   *[other] उपलब्ध नहीं: { $count }
    }

journal.window.import.history.count.entries.unknown = { $import_quantity ->
    [one] { $imports } इंपोर्ट, संख्या उपलब्ध नहीं।
   *[other] { $imports } इंपोर्ट, संख्या उपलब्ध नहीं।
}

journal.window.import.history.count.summary = { $import_quantity ->
    [one] { $entry_quantity ->
        [one] { $imports } इंपोर्ट, { $entries } प्रविष्टि।
       *[other] { $imports } इंपोर्ट, { $entries } प्रविष्टियाँ।
    }
   *[other] { $entry_quantity ->
        [one] { $imports } इंपोर्ट, { $entries } प्रविष्टि।
       *[other] { $imports } इंपोर्ट, { $entries } प्रविष्टियाँ।
    }
    }

journal.window.import.history.load.more.count = { $total_quantity ->
    [one] { $shown_quantity ->
        [one] और लोड करें ({ $total_count } में से { $shown_count } दिख रहे हैं)
       *[other] और लोड करें ({ $total_count } में से { $shown_count } दिख रहे हैं)
    }
   *[other] { $shown_quantity ->
        [one] और लोड करें ({ $total_count } में से { $shown_count } दिख रहे हैं)
       *[other] और लोड करें ({ $total_count } में से { $shown_count } दिख रहे हैं)
    }
    }

journal.window.import.history.stalled.import = रुका है: 10 मिनट से कोई अपडेट नहीं। इंपोर्ट ID: { $import_id }।

journal.window.import.import.delete.copy.back.back = वापस

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = इससे लाया गया शरीर का डेटा

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = इसे ट्रैश में भेजने या पूरी तरह मिटाने का काम पहले से जारी है। एक मिनट बाद फिर लोड करके जाँचें।

journal.window.import.import.delete.copy.cancel.cancel = रद्द करें

journal.window.import.import.delete.copy.delete.delete = मिटाएँ

journal.window.import.import.delete.copy.done.done = हो गया

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = इसे नहीं मिटाया गया क्योंकि इसका इंपोर्ट जारी है। इंपोर्ट पूरा होने पर फिर कोशिश करें।

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = इसे नहीं मिटाया गया। फिर कोशिश करें।

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = शरीर व्यू पर छिपाया गया दिन उसे फिर इंपोर्ट या सिंक करने पर छिपा रहता है।

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = इसे ट्रैश में नहीं भेजा गया क्योंकि इसका इंपोर्ट जारी है। इंपोर्ट पूरा होने पर फिर कोशिश करें।

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = हो सकता है यह पहले ही आपके जर्नल में वापस आ गया हो। जाँचने के लिए फिर से लोड करें।

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = हो सकता है यह पहले ही पूरी तरह मिट गया हो। जाँचने के लिए फिर लोड करें।

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = हो सकता है यह पहले ही ट्रैश में हो। जाँचने के लिए फिर लोड करें।

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = यह आपके जर्नल में वापस आ गया है।

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = यह ट्रैश में है। वहाँ से फिर कोशिश कर सकते हैं।

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = यह अब भी ट्रैश में है। वहाँ से फिर कोशिश कर सकते हैं।

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = यह अब भी आपके जर्नल में है।

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = हो सकता है ये पहले ही आपके जर्नल में वापस आ गए हों। जाँचने के लिए फिर से लोड करें।

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = हो सकता है ये पहले ही पूरी तरह मिट गए हों। जाँचने के लिए फिर लोड करें।

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = हो सकता है ये पहले ही ट्रैश में हों। जाँचने के लिए फिर लोड करें।

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = ये आपके जर्नल में वापस आ गए हैं।

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = ये अब भी ट्रैश में हैं। वहाँ से फिर कोशिश कर सकते हैं।

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = इसके जो खंड अलग से ट्रैश में हैं, वे भी इसके साथ पूरी तरह मिट जाते हैं।

journal.window.import.import.delete.copy.opentrash.open.trash = ट्रैश खोलें

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = इसकी रखी गई कोई भी मूल फ़ाइल

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = इसे ट्रैश में नहीं भेजा गया। फिर कोशिश करें।

journal.window.import.import.delete.copy.recover.recover = वापस लाएँ

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = आपके इंपोर्ट इतिहास में इसकी पंक्ति

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = इससे लाए गए खंड

journal.window.import.import.delete.copy.select.select = चुनें

journal.window.import.import.delete.copy.selectall.select.all = सभी चुनें

journal.window.import.import.delete.copy.title.couldn.t.erase.those = इन्हें पूरी तरह मिटाया नहीं जा सका

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = इसे ट्रैश में नहीं भेजा जा सका

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = इन्हें ट्रैश में नहीं भेजा जा सका

journal.window.import.import.delete.copy.title.couldn.t.recover.those = इन्हें वापस नहीं लाया जा सका

journal.window.import.import.delete.copy.title.moved.to.the.trash = ट्रैश में भेजा गया

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = आपके जर्नल ने जवाब नहीं दिया

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = इससे लाई गई कसरतें

journal.window.import.import.source.names.audio.archive.audio.archive = ऑडियो आर्काइव

journal.window.import.import.source.names.audio.audio.folder = ऑडियो फ़ोल्डर

journal.window.import.import.source.names.document.document = दस्तावेज़

journal.window.import.import.source.names.ics.calendar = कैलेंडर

journal.window.import.import.source.names.image.image = इमेज

journal.window.import.import.source.names.journal.archive.journal = जर्नल

journal.window.import.import.source.names.quick.quick.import = त्वरित इंपोर्ट

journal.window.import.import.source.names.recording.meeting.audio = मीटिंग का ऑडियो

journal.window.import.import.source.names.text.text = टेक्स्ट

journal.window.import.import.view.choose.the.time.zone.in.the = रिकॉर्डिंग की फ़ाइलों के नाम में इस्तेमाल हुआ समय क्षेत्र चुनें, या मैनिफ़ेस्ट फ़ाइल का नाम दर्ज करें।

journal.window.import.import.view.could.not.read.the.archive.size = आर्काइव का आकार पढ़ा नहीं जा सका

journal.window.import.import.view.could.not.read.the.import.size = इंपोर्ट का आकार पढ़ा नहीं जा सका

journal.window.import.import.view.import.failed = इंपोर्ट विफल

journal.window.import.import.view.import.status.unavailable = इंपोर्ट की स्थिति उपलब्ध नहीं

journal.window.import.import.view.import.unconfirmed = इंपोर्ट की पुष्टि नहीं हुई

journal.window.import.import.view.nothing.new = कुछ नया नहीं है

journal.window.import.import.view.path.not.found = पाथ नहीं मिला

journal.window.import.import.view.please.enter.the.path.to.your = अपने फ़ोल्डर का पाथ दर्ज करें।

journal.window.import.import.view.please.select.a.file.to.import = इंपोर्ट करने के लिए फ़ाइल चुनें।

journal.window.import.import.view.recordings.saved = इंपोर्ट सहेजा गया

journal.window.import.import.view.recordings.saved.processing.continues = रिकॉर्डिंग सहेजी गईं। प्रोसेसिंग जारी है।

journal.window.import.import.view.validation.failed = मान्य होने की जाँच विफल

journal.window.import.journal.archive.confirm.action = जर्नल में मिलाएँ

journal.window.import.journal.archive.confirm.body.days = { $days_quantity ->
    [one] इस जर्नल में { $days } दिन, लोग, पहलू और इंपोर्ट जुड़ेंगे। मिलाने के बाद इसे वापस नहीं किया जा सकता और एक इंपोर्ट की तरह हटाया भी नहीं जा सकता। इस जर्नल की सेटिंग्स, कनेक्शन और बैकअप वैसे ही रहेंगे।
   *[other] इस जर्नल में { $days } दिन, लोग, पहलू और इंपोर्ट जुड़ेंगे। मिलाने के बाद इसे वापस नहीं किया जा सकता और एक इंपोर्ट की तरह हटाया भी नहीं जा सकता। इस जर्नल की सेटिंग्स, कनेक्शन और बैकअप वैसे ही रहेंगे।
    }

journal.window.import.journal.archive.confirm.body.generic = इस जर्नल में दिन, लोग, पहलू और इंपोर्ट जुड़ेंगे। मिलाने के बाद इसे वापस नहीं किया जा सकता और एक इंपोर्ट की तरह हटाया भी नहीं जा सकता। इस जर्नल की सेटिंग्स, कनेक्शन और बैकअप वैसे ही रहेंगे।

journal.window.import.journal.archive.confirm.cancel = अलग रखें

journal.window.import.journal.archive.confirm.title = यह एक्सपोर्ट आपके जर्नल में मिलाएँ?

journal.window.import.journal.archive.start.merge = मिलाना शुरू करें

journal.window.import.keep.description = Google Takeout एक्सपोर्ट से अपने Google Keep के नोट, चेकलिस्ट, अटैचमेंट और Blogger के ब्लॉग यहाँ लाएँ

journal.window.import.keep.guide = Google Takeout में Keep, Blogger, या दोनों चुनें और ZIP के रूप में एक्सपोर्ट करें। क्या आएगा इसकी समीक्षा के लिए यहाँ वह ZIP चुनें। Keep नोट के लिए आप यह भी चुन सकते हैं कि अटैचमेंट की प्रतियाँ रखनी हैं या नहीं।

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = अपना Google Takeout ZIP चुनें

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.link.label.back.to.imports = ← इंपोर्ट पर वापस

journal.window.import.link.label.back.to.sources = ← डेटा स्रोतों पर वापस

journal.window.import.link.label.browse.by.kind = प्रकार के हिसाब से देखें

journal.window.import.link.label.browse.what.was.imported = इंपोर्ट किया गया डेटा देखें →

journal.window.import.link.label.choose.a.source = डेटा स्रोत चुनें →

journal.window.import.link.label.download.this.journal = यह जर्नल डाउनलोड करें

journal.window.import.link.label.import.another.source = दूसरा डेटा स्रोत इंपोर्ट करें

journal.window.import.link.label.open.export = एक्सपोर्ट खोलें

journal.window.import.link.label.see.it.in.the.body.app = शरीर व्यू में देखें →

journal.window.import.link.label.see.when.your.devices.last.added.something = देखें कि डिवाइसों ने आखिरी बार कब कुछ जोड़ा →

journal.window.import.link.label.view.imported.content = इंपोर्ट की गई सामग्री देखें

journal.window.import.option.label.all.months = सभी महीने

journal.window.import.option.label.all.sources = सभी डेटा स्रोत

journal.window.import.option.label.choose.a.time.zone = समय क्षेत्र चुनें

journal.window.import.owner.desc.import.from.any.source.above = ऊपर दिए किसी भी डेटा स्रोत से इंपोर्ट करें।

journal.window.import.owner.heading.couldn.t.load.your.import.history = आपका इंपोर्ट इतिहास लोड नहीं हो सका

journal.window.import.owner.heading.no.imports.match.this.filter = इस फ़िल्टर से कोई इंपोर्ट मेल नहीं खाता

journal.window.import.owner.heading.no.imports.yet = अभी कोई इंपोर्ट नहीं

journal.window.import.owner.message.check.your.import.history.before.trying = फिर कोशिश करने से पहले इंपोर्ट इतिहास जाँचें।

journal.window.import.owner.title.upload.interrupted = अपलोड बीच में रुका

journal.window.import.ox.detail.add.zip.adding = उस { $slot1 } की तस्वीरें जोड़ी जा रही हैं…

journal.window.import.ox.detail.add.zip.button = एक और { $slot1 } जोड़ें

journal.window.import.ox.detail.add.zip.done = आपने इस इंपोर्ट में तस्वीरों की एक { $slot1 } जोड़ी है।

journal.window.import.ox.detail.add.zip.hint = { $slot2 } एक एक्सपोर्ट को कई { $slot1 } में बाँट सकता है। जिनमें सिर्फ़ तस्वीरें और वीडियो हैं, उन्हें इंपोर्ट शुरू करने से पहले यहाँ जोड़ें।

journal.window.import.ox.detail.back.to.imports = इंपोर्ट पर वापस

journal.window.import.ox.detail.checking = { $name } में क्या है, इसकी जाँच जारी है…

journal.window.import.ox.detail.context.hint = इसके बारे में छोटा नोट, ताकि बाद में इसे ढूँढना आसान हो

journal.window.import.ox.detail.context.label = संदर्भ (वैकल्पिक)

journal.window.import.ox.detail.discard.body = इससे वह फ़ाइल आपके जर्नल से हटती है जिसका इंपोर्ट शुरू नहीं हुआ। अभी कुछ भी इंपोर्ट नहीं किया गया है।

journal.window.import.ox.detail.discard.button = प्रतीक्षा में रखी कॉपी हटाएँ

journal.window.import.ox.detail.discard.cancel = रद्द करें

journal.window.import.ox.detail.discard.confirm = हटाएँ

journal.window.import.ox.detail.discard.title = प्रतीक्षा में रखी यह कॉपी हटाएँ?

journal.window.import.ox.detail.expired.badge = समय सीमा पूरी

journal.window.import.ox.detail.expired.body = एक घंटे तक इंपोर्ट शुरू न होने पर प्रतीक्षा में रखी कॉपी हटा दी गई।

journal.window.import.ox.detail.expired.recovery = अगर इसे solstone ऐप से जोड़ा था, तो वहीं इंपोर्ट खोलकर दोबारा भेजें। या इंपोर्ट पर लौटकर फ़ाइल फिर चुनें।

journal.window.import.ox.detail.expiry.note = शुरू किए बिना पेज छोड़ने पर जर्नल एक घंटे बाद प्रतीक्षा में रखी कॉपी हटा देता है।

journal.window.import.ox.detail.facet.label = इन्हें किस पहलू में रखें?

journal.window.import.ox.detail.found.heading = आपके जर्नल में क्या मिला

journal.window.import.ox.detail.keep.originals.hint = यह सेटिंग इस इंपोर्ट और इसी तरह के अगले इंपोर्ट पर लागू होती है। इसे बंद रखने पर अपलोड की गई कॉपियाँ पढ़ने के बाद जर्नल से हट जाती हैं। पुराने इंपोर्ट वैसे ही रहते हैं।

journal.window.import.ox.detail.no.facet = कोई पहलू नहीं

journal.window.import.ox.detail.nothing.new = इस फ़ाइल से लाने के लिए कोई नया डेटा नहीं है।

journal.window.import.ox.detail.space.available = लगभग { $need } चाहिए · जर्नल की जगह पर { $free } खाली है

journal.window.import.ox.detail.space.insufficient = जहाँ जर्नल है, वहाँ यह डेटा लाने के लिए पर्याप्त जगह नहीं है। वहाँ जगह खाली करें और फिर कोशिश करें।

journal.window.import.ox.detail.try.preview.again = फिर प्रीव्यू देखने की कोशिश करें

journal.window.import.ox.discard.already.started = इंपोर्ट पहले से शुरू हो चुका है या उसकी प्रोसेसिंग हो चुकी है

journal.window.import.ox.discard.import.active = इंपोर्ट अभी चल रहा है

journal.window.import.ox.discard.import.locked = इंपोर्ट लॉक है

journal.window.import.ox.discard.journal.busy = जर्नल व्यस्त है

journal.window.import.ox.discard.metadata.unverified = इंपोर्ट के मेटाडेटा का सत्यापन नहीं हो सकता

journal.window.import.ox.discard.not.waiting = इंपोर्ट अब शुरू होने की प्रतीक्षा में नहीं है

journal.window.import.ox.history.review.link = समीक्षा करें और पुष्टि करें

journal.window.import.ox.status.ready.to.review = समीक्षा के लिए तैयार

journal.window.import.ox.tray.attention.badge = ध्यान देने की ज़रूरत

journal.window.import.ox.tray.attention.remove = इसे हटाने के लिए solstone ऐप में इंपोर्ट खोलें।

journal.window.import.ox.tray.attention.retryable = फिर कोशिश करने या इसे हटाने के लिए solstone ऐप में इंपोर्ट खोलें।

journal.window.import.ox.tray.completed.summary = पूरा हुआ · { $summary }

journal.window.import.ox.tray.heading = इस डिवाइस से

journal.window.import.ox.tray.in.journal = आपके जर्नल में

journal.window.import.ox.tray.in.journal.stage = आपके जर्नल में · { $stage }

journal.window.import.ox.tray.review.action = समीक्षा करें और पुष्टि करें

journal.window.import.ox.tray.review.detail = आपके जर्नल में सहेजा गया है। शुरू करने के लिए प्रीव्यू देखें और पुष्टि करें।

journal.window.import.ox.tray.review.heading = आपकी समीक्षा की प्रतीक्षा

journal.window.import.ox.tray.sending.device = आपके { $device } से भेजा जा रहा है…

journal.window.import.ox.tray.sending.generic = आपके जर्नल में भेजा जा रहा है…

journal.window.import.ox.tray.view.import = इंपोर्ट देखें

journal.window.import.ox.tray.waiting = solstone ऐप में प्रतीक्षा

journal.window.import.preview.apple.daily.totals = { $quantity ->
    [one] दिन का { $count } कुल
   *[other] दिन के { $count } कुल
    }

journal.window.import.preview.apple.daily.totals.label = { $quantity ->
    [one] दिन का कुल
   *[other] दिन के कुल
    }

journal.window.import.preview.apple.left.out = { $quantity ->
    [one] { $count } और प्रकार शामिल नहीं है, उसका नाम सार में है
   *[other] { $count } और प्रकार शामिल नहीं हैं, उनके नाम सार में हैं
    }

journal.window.import.preview.apple.logged = { $quantity ->
    [one] { $count } दर्ज प्रविष्टि
   *[other] { $count } दर्ज प्रविष्टियाँ
    }

journal.window.import.preview.apple.logged.label = { $quantity ->
    [one] दर्ज प्रविष्टि
   *[other] दर्ज प्रविष्टियाँ
    }

journal.window.import.preview.apple.mindful = { $quantity ->
    [one] ध्यान का { $count } सत्र
   *[other] ध्यान के { $count } सत्र
    }

journal.window.import.preview.apple.mindful.label = { $quantity ->
    [one] ध्यान का सत्र
   *[other] ध्यान के सत्र
    }

journal.window.import.preview.apple.move.listed = { $quantity ->
    [one] हाँ चुनने पर गतिविधियाँ व्यू पर पहले से मौजूद ज़्यादा से ज़्यादा { $count } रिकॉर्ड इस इंपोर्ट के पहलू में जा सकता है
   *[other] हाँ चुनने पर गतिविधियाँ व्यू पर पहले से मौजूद ज़्यादा से ज़्यादा { $count } रिकॉर्ड इस इंपोर्ट के पहलू में जा सकते हैं
}

journal.window.import.preview.apple.nights = { $quantity ->
    [one] नींद के चरणों को जोड़कर बनी { $count } रात
   *[other] नींद के चरणों को जोड़कर बनी { $count } रातें
    }

journal.window.import.preview.apple.nights.label = { $quantity ->
    [one] नींद के चरणों को जोड़कर बनी रात
   *[other] नींद के चरणों को जोड़कर बनी रातें
    }

journal.window.import.preview.apple.readings = { $quantity ->
    [one] { $count } रीडिंग
   *[other] { $count } रीडिंग
    }

journal.window.import.preview.apple.readings.label = { $quantity ->
    [one] रीडिंग
   *[other] रीडिंग
    }

journal.window.import.preview.apple.workouts = { $quantity ->
    [one] { $count } कसरत
   *[other] { $count } कसरतें
    }

journal.window.import.preview.apple.workouts.label = { $quantity ->
    [one] कसरत
   *[other] कसरतें
    }

journal.window.import.preview.archive.days = { $quantity ->
    [one] { $count } दिन
   *[other] { $count } दिन
    }

journal.window.import.preview.archive.left.out = { $quantity ->
    [one] शामिल नहीं: { $count }
   *[other] शामिल नहीं: { $count }
    }

journal.window.import.preview.archive.recording.bytes = { $quantity ->
    [one] रिकॉर्डिंग के { $count } बाइट
   *[other] रिकॉर्डिंग के { $count } बाइट
    }

journal.window.import.preview.archive.saved = { $quantity ->
    [one] ऑडियो का { $count } हिस्सा पहले से सहेजा गया
   *[other] ऑडियो के { $count } हिस्से पहले से सहेजे गए
    }

journal.window.import.preview.archive.source.files = { $quantity ->
    [one] { $count } मूल फ़ाइल
   *[other] { $count } मूल फ़ाइलें
    }

journal.window.import.preview.date.range = { $first_date } से { $last_date } तक

journal.window.import.preview.skipped = { $quantity ->
    [one] { $count } छोड़े गए
   *[other] { $count } छोड़े गए
    }

journal.window.import.preview.storage.available = लगभग { $needed } जगह खाली चाहिए और { $free } खाली है

journal.window.import.preview.workouts.move.listed = { $quantity ->
    [one] गतिविधियाँ व्यू पर पहले से मौजूद { $count } कसरत { $sources } से इस इंपोर्ट के पहलू में जाएगी
   *[other] गतिविधियाँ व्यू पर पहले से मौजूद { $count } कसरतें { $sources } से इस इंपोर्ट के पहलू में जाएँगी
}

journal.window.import.progress.archive.left.out = { $quantity ->
    [one] शामिल नहीं: { $count }
   *[other] शामिल नहीं: { $count }
    }

journal.window.import.progress.archive.processed = { $quantity ->
    [one] प्रोसेस हुए: { $count }
   *[other] प्रोसेस हुए: { $count }
    }

journal.window.import.progress.archive.processing = { $quantity ->
    [one] प्रोसेसिंग की प्रतीक्षा: { $count }
   *[other] प्रोसेसिंग की प्रतीक्षा: { $count }
    }

journal.window.import.progress.archive.remaining = { $quantity ->
    [one] सहेजना बाकी: { $count }
   *[other] सहेजना बाकी: { $count }
    }

journal.window.import.progress.archive.saved = { $quantity ->
    [one] ऑडियो का { $count } हिस्सा सहेजा गया
   *[other] ऑडियो के { $count } हिस्से सहेजे गए
    }

journal.window.import.progress.body.days = { $days_total } में से दिन { $days_done }

journal.window.import.progress.completed.pages = { $quantity ->
    [one] कुछ हिस्सा निकाला गया (1 पेज उपलब्ध नहीं)
   *[other] कुछ हिस्सा निकाला गया ({ $count } पेज उपलब्ध नहीं)
    }

journal.window.import.progress.completed.time = { $elapsed_time } लगा

journal.window.import.progress.count.entities = { $quantity ->
    [one] { $count } पहचानी गई इकाई
   *[other] { $count } पहचानी गई इकाइयाँ
    }

journal.window.import.progress.count.entities.found = { $quantity ->
    [one] { $count } पहचानी गई इकाई मिली
   *[other] { $count } पहचानी गई इकाइयाँ मिलीं
    }

journal.window.import.progress.count.entries = { $quantity ->
    [one] { $count } प्रविष्टि
   *[other] { $count } प्रविष्टियाँ
    }

journal.window.import.progress.date.end = { $last_date } तक

journal.window.import.progress.date.start = { $first_date } से

journal.window.import.progress.items.ratio = { $total_quantity ->
    [one] { $processed }/{ $total } आइटम
   *[other] { $processed }/{ $total } आइटम
    }

journal.window.import.progress.reading.source = { $source } पढ़ा जा रहा है…

journal.window.import.progress.repeat.document = दूसरा दस्तावेज़ इंपोर्ट करें

journal.window.import.progress.repeat.image = दूसरी इमेज इंपोर्ट करें

journal.window.import.progress.stage.saving = सहेजा जा रहा है…

journal.window.import.progress.thinking.held = { $quantity ->
    [one] रोके गए: { $count } · { $health_link_start }स्थिति में समीक्षा करें{ $health_link_end }
   *[other] रोके गए: { $count } · { $health_link_start }स्थिति में समीक्षा करें{ $health_link_end }
}

journal.window.import.progress.thinking.held.status = { $quantity ->
    [one] रुके हैं: { $count } · { $health_link_start }स्थिति में समीक्षा करें{ $health_link_end }
   *[other] रुके हैं: { $count } · { $health_link_start }स्थिति में समीक्षा करें{ $health_link_end }
    }

journal.window.import.progress.thinking.ready = { $total_quantity ->
    [one] { $total } में से { $ready } खंड खोजने के लिए तैयार हैं
   *[other] { $total } में से { $ready } खंड खोजने के लिए तैयार हैं
    }

journal.window.import.progress.thinking.unreadable = { $quantity ->
    [one] जाँच नहीं हो सकी: { $count }
   *[other] जाँच नहीं हो सकी: { $count }
    }

journal.window.import.progress.thinking.waiting = { $quantity ->
    [one] प्रतीक्षा में: { $count }
   *[other] प्रतीक्षा में: { $count }
    }

journal.window.import.progress.time.elapsed = { $elapsed_time } बीत चुका है

journal.window.import.progress.time.hours.minutes = { $hours } घंटे { $minutes } मिनट

journal.window.import.progress.time.minutes.seconds = { $minutes } मिनट { $seconds } सेकंड

journal.window.import.progress.time.seconds = { $seconds } सेकंड

journal.window.import.progress.time.stage.total = { $stage_time } (कुल { $total_time })

journal.window.import.removal.date.imported = इंपोर्ट: { $day }

journal.window.import.removal.items.body.day = { $day } का शरीर का डेटा

journal.window.import.removal.items.body.span = { $first_day } से { $last_day } तक शरीर का डेटा

journal.window.import.removal.items.originals = { $quantity ->
    [one] इसकी रखी गई मूल फ़ाइल
   *[other] इसकी रखी गई { $original_count } मूल फ़ाइलें
    }

journal.window.import.removal.items.segment.day = { $quantity ->
    [one] { $day } के { $segment_count } खंड
   *[other] { $day } के { $segment_count } खंड
    }

journal.window.import.removal.items.segment.span = { $quantity ->
    [one] { $first_day } से { $last_day } तक के { $segment_count } खंड
   *[other] { $first_day } से { $last_day } तक के { $segment_count } खंड
    }

journal.window.import.removal.items.workout.day = { $quantity ->
    [one] { $day } की { $workout_count } कसरत
   *[other] { $day } की { $workout_count } कसरतें
    }

journal.window.import.removal.items.workout.span = { $quantity ->
    [one] { $first_day } से { $last_day } तक की { $workout_count } कसरत
   *[other] { $first_day } से { $last_day } तक की { $workout_count } कसरतें
    }

journal.window.import.removal.receipt.erased.import = आपके जर्नल से इंपोर्ट पूरी तरह मिट गया

journal.window.import.removal.receipt.erased.imports = { $quantity ->
    [one] आपके जर्नल से { $import_count } इंपोर्ट पूरी तरह मिटाया गया
   *[other] आपके जर्नल से { $import_count } इंपोर्ट पूरी तरह मिटाए गए
    }

journal.window.import.removal.receipt.gone.more = { $quantity ->
    [one] { $no_longer_listed } और अब सूची में नहीं है।
   *[other] { $no_longer_listed } और अब सूची में नहीं हैं।
    }

journal.window.import.removal.receipt.import.erase.failed = उस इंपोर्ट को पूरी तरह मिटाया नहीं जा सका

journal.window.import.removal.receipt.import.recover.failed = उस इंपोर्ट को वापस नहीं लाया जा सका

journal.window.import.removal.receipt.marked = { $quantity ->
    [one] { $marked_count } को ट्रैश में नहीं भेज सके। नीचे निशान लगा है।
   *[other] { $marked_count } को ट्रैश में नहीं भेज सके। नीचे निशान लगे हैं।
    }

journal.window.import.removal.receipt.moved.imports = { $quantity ->
    [one] { $import_count } इंपोर्ट ट्रैश में भेजा गया
   *[other] { $import_count } इंपोर्ट ट्रैश में भेजे गए
    }

journal.window.import.removal.receipt.none.erased.note = { $quantity ->
    [one] उसे नीचे या ट्रैश में ढूँढें।
   *[other] उन्हें नीचे या ट्रैश में ढूँढें।
    }

journal.window.import.removal.receipt.none.gone = { $quantity ->
    [one] वह अब यहाँ सूची में नहीं है।
   *[other] वे अब यहाँ सूची में नहीं हैं।
    }

journal.window.import.removal.receipt.none.still = { $quantity ->
    [one] { $still_listed } अब भी आपके जर्नल में है। नीचे निशान लगा है।
   *[other] { $still_listed } अब भी आपके जर्नल में हैं। नीचे निशान लगे हैं।
    }

journal.window.import.removal.receipt.others.gone = { $quantity ->
    [one] दूसरा अब यहाँ सूची में नहीं है।
   *[other] बाकी अब यहाँ सूची में नहीं हैं।
    }

journal.window.import.removal.receipt.part.erased.note =
    { $quantity ->
    [one] दूसरा नहीं मिटा। उसे नीचे या ट्रैश में ढूँढें।
   *[other] बाकी नहीं मिटे। उन्हें नीचे या ट्रैश में ढूँढें।
    }

journal.window.import.removal.receipt.part.recovered.note = { $quantity ->
    [one] दूसरा अब भी ट्रैश में है। वहीं से फिर कोशिश कर सकते हैं।
   *[other] बाकी अब भी ट्रैश में हैं। वहीं से फिर कोशिश कर सकते हैं।
    }

journal.window.import.removal.receipt.partial.erase = { $quantity ->
    [one] { $completed_quantity ->
        [one] { $import_count } में से { $completed_count } पूरी तरह मिटाया गया
       *[other] { $import_count } में से { $completed_count } पूरी तरह मिटाए गए
    }
   *[other] { $completed_quantity ->
        [one] { $import_count } में से { $completed_count } पूरी तरह मिटाया गया
       *[other] { $import_count } में से { $completed_count } पूरी तरह मिटाए गए
    }
    }

journal.window.import.removal.receipt.partial.move = { $quantity ->
    [one] { $completed_quantity ->
        [one] { $import_count } में से { $completed_count } ट्रैश में भेजा गया
       *[other] { $import_count } में से { $completed_count } ट्रैश में भेजे गए
    }
   *[other] { $completed_quantity ->
        [one] { $import_count } में से { $completed_count } ट्रैश में भेजा गया
       *[other] { $import_count } में से { $completed_count } ट्रैश में भेजे गए
    }
    }

journal.window.import.removal.receipt.partial.recover = { $quantity ->
    [one] { $completed_quantity ->
        [one] { $import_count } में से { $completed_count } वापस लाया गया
       *[other] { $import_count } में से { $completed_count } वापस लाए गए
    }
   *[other] { $completed_quantity ->
        [one] { $import_count } में से { $completed_count } वापस लाया गया
       *[other] { $import_count } में से { $completed_count } वापस लाए गए
    }
    }

journal.window.import.removal.receipt.recovered.import = इंपोर्ट वापस लाया गया

journal.window.import.removal.receipt.recovered.imports = { $quantity ->
    [one] { $import_count } इंपोर्ट वापस लाया गया
   *[other] { $import_count } इंपोर्ट वापस लाए गए
    }

journal.window.import.removal.receipt.still = { $quantity ->
    [one] { $still_listed } को ट्रैश में नहीं भेज सके। यह अब भी आपके जर्नल में है और नीचे निशान लगा है।
   *[other] { $still_listed } को ट्रैश में नहीं भेज सके। ये अब भी आपके जर्नल में हैं और नीचे निशान लगे हैं।
    }

journal.window.import.removal.shared.erase =
    { $quantity ->
    [one] 1 दिन का कुछ डेटा रहता है और नहीं मिटता, क्योंकि उसे जर्नल में पहले किसी पुराने इंपोर्ट ने लाया था। वह उसी पुराने इंपोर्ट के साथ रहता है।
   *[other] { $shared_days } दिनों का कुछ डेटा रहता है और नहीं मिटता, क्योंकि उसे जर्नल में पहले किसी पुराने इंपोर्ट ने लाया था। वह उसी पुराने इंपोर्ट के साथ रहता है।
    }

journal.window.import.removal.shared.move = { $quantity ->
    [one] 1 दिन का कुछ डेटा रहता है, क्योंकि उसे जर्नल में पहले किसी पुराने इंपोर्ट ने लाया था। वह उसी पुराने इंपोर्ट के साथ रहता है।
   *[other] { $shared_days } दिनों का कुछ डेटा रहता है, क्योंकि उसे जर्नल में पहले किसी पुराने इंपोर्ट ने लाया था। वह उसी पुराने इंपोर्ट के साथ रहता है।
    }

journal.window.import.removal.waiting.many.imports = { $quantity ->
    [one] इनसे आया जो खंड अलग से ट्रैश में है, वह भी इनके साथ पूरी तरह मिट जाता है।
   *[other] इनसे आए { $waiting_segments } खंड जो अलग से ट्रैश में हैं, वे भी इनके साथ पूरी तरह मिट जाते हैं।
    }

journal.window.import.removal.waiting.one.import = { $quantity ->
    [one] इससे आया जो खंड अलग से ट्रैश में है, वह भी इसके साथ पूरी तरह मिट जाता है।
   *[other] इससे आए { $waiting_segments } खंड जो अलग से ट्रैश में हैं, वे भी इसके साथ पूरी तरह मिट जाते हैं।
    }

journal.window.import.response.apple.insufficient.space = इस इंपोर्ट के लिए लगभग{ $slot1 }{ $need }{ $slot2 }जगह खाली चाहिए। सिस्टम के मुताबिक डिस्क पर{ $slot3 }{ $free }{ $slot4 }खाली है। लगभग{ $slot5 }{ $difference } जगह खाली करें, फिर इंपोर्ट शुरू करें।

journal.window.import.response.apple.journal.heic.skipped = { $quantity ->
    [one] { $count } HEIC फ़ोटो शामिल नहीं हुई। HEIC फ़ोटो शामिल करने के लिए अपने iPhone, iPad या Mac पर solstone ऐप से फ़ोल्डर इंपोर्ट करें।
   *[other] { $count } HEIC फ़ोटो शामिल नहीं हुईं। HEIC फ़ोटो शामिल करने के लिए अपने iPhone, iPad या Mac पर solstone ऐप से फ़ोल्डर इंपोर्ट करें।
}

journal.window.import.response.error.a.required.field.is.missing = एक ज़रूरी फ़ील्ड मौजूद नहीं है।

journal.window.import.response.error.add.already.there = उस { $slot1 } की तस्वीरें पहले से जुड़ी हुई हैं।

journal.window.import.response.error.add.encrypted.chats = उस { $slot1 } में आपकी एन्क्रिप्टेड चैट हैं, जो अलग से डाउनलोड होती हैं। इन चैट को अभी इंपोर्ट नहीं किया जा सकता।

journal.window.import.response.error.add.holds.records = उस { $slot1 } में पोस्ट, चैट या दूसरी गतिविधि है, इसलिए उसे अलग से इंपोर्ट करना होगा। उसमें इस इंपोर्ट से जुड़ी तस्वीरें हों, तो वे नहीं जोड़ी जा सकतीं।

journal.window.import.response.error.add.no.space = जिस कंप्यूटर पर आपका जर्नल चलता है, उसमें वह { $slot1 } जोड़ने के लिए जगह कम है। कुछ जगह खाली करें, फिर उसे दोबारा जोड़ें।

journal.window.import.response.error.add.none.wanted = उस { $slot1 } में ऐसी कोई तस्वीर नहीं है जो उन पोस्ट और चैट से जुड़ी हो जिन्हें आपने इंपोर्ट करने के लिए चुना है।

journal.window.import.response.error.add.not.waiting = वह { $slot1 } नहीं जोड़ी गई, क्योंकि यह इंपोर्ट कहीं और से शुरू किया, हटाया या बदला गया है। अभी की स्थिति देखने के लिए अपने इंपोर्ट की सूची पर वापस जाएँ।

journal.window.import.response.error.add.several.folders = उस { $slot1 } में एक से ज़्यादा डाउनलोड हैं, इसलिए कुछ नहीं जोड़ा गया। हर { $slot1 } को वैसे ही जोड़ें जैसे { $slot2 } ने आपको दी थी।

journal.window.import.response.error.add.too.large = उस { $slot1 } को जोड़ने से यह इंपोर्ट बहुत बड़ा हो जाएगा। यहाँ तारीखों का दायरा छोटा करके उस { $slot1 } को फिर से जोड़ें, या यहाँ जो है उसी से इंपोर्ट शुरू करें।

journal.window.import.response.error.add.unreadable = वह { $slot1 } या उसकी ज़रूरी तस्वीरें पढ़ी नहीं जा सकीं। उसे फिर से डाउनलोड करें, फिर यहाँ जोड़ें।

journal.window.import.response.error.could.not.read.progress = इंपोर्ट की प्रगति पढ़ी नहीं जा सकी

journal.window.import.response.error.one.of.those.values.couldn.t = उन मानों में से एक का इस्तेमाल नहीं हो सका।

journal.window.import.response.error.something.changed.so.choose.the.source = कुछ बदल गया। डेटा स्रोत फिर चुनें।

journal.window.import.response.error.that.action.isn.t.available.in = वह कार्रवाई मौजूदा स्थिति में उपलब्ध नहीं है।

journal.window.import.response.error.that.archive.couldn.t.be.previewed = उस आर्काइव का प्रीव्यू नहीं दिखाया जा सका।

journal.window.import.response.error.that.delete.couldn.t.be.read = मिटाने का अनुरोध पढ़ा नहीं जा सका, इसलिए कुछ भी नहीं मिटाया गया।

journal.window.import.response.error.that.file.is.too.large.to = वह फ़ाइल यहाँ लाने के लिए बहुत बड़ी है।

journal.window.import.response.error.that.file.isn.t.available = वह फ़ाइल उपलब्ध नहीं है।

journal.window.import.response.error.that.import.couldn.t.be.moved = उस इंपोर्ट को ट्रैश में नहीं भेजा जा सका, इसलिए कुछ भी नहीं मिटाया गया।

journal.window.import.response.error.that.import.couldn.t.be.started = वह इंपोर्ट शुरू नहीं हो सका क्योंकि वह पहले से मौजूद है।

journal.window.import.response.error.that.import.isn.t.in.your = वह इंपोर्ट आपके जर्नल में नहीं है।

journal.window.import.response.error.that.import.metadata.couldn.t.be = उस इंपोर्ट का मेटाडेटा अपडेट नहीं हो सका।

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = उस इंपोर्ट का मेटाडेटा पढ़ा नहीं जा सका।

journal.window.import.response.error.that.imported.content.couldn.t.be = इंपोर्ट की गई वह सामग्री पढ़ी नहीं जा सकी।

journal.window.import.response.error.the.import.could.not.be.prepared = इंपोर्ट तैयार नहीं हो सका।

journal.window.import.response.error.there.are.no.files.to.bring = यहाँ लाने के लिए कोई फ़ाइल नहीं है।

journal.window.import.response.error.there.is.nothing.new.in.this = इस डेटा स्रोत में इंपोर्ट करने के लिए कुछ नया नहीं है।

journal.window.import.response.error.there.s.nothing.to.browse.for = इस इंपोर्ट में देखने के लिए कुछ नहीं है।

journal.window.import.response.error.this.export.is.over.gb.in = यह एक्सपोर्ट 2 { $slot1 } से बड़ा है। { $slot2 } में इसे छोटे हिस्सों में फिर एक्सपोर्ट करें।

journal.window.import.response.error.this.import.can.t.be.deleted = यह इंपोर्ट यहाँ से मिटाया नहीं जा सकता।

journal.window.import.response.error.this.import.has.already.started = यह इंपोर्ट पहले से शुरू हो चुका है।

journal.window.import.response.error.this.import.or.its.source.wasn = यह इंपोर्ट या इसका डेटा स्रोत नहीं मिला। डेटा स्रोत फिर चुनें।

journal.window.import.response.error.this.import.s.source.or.date = इस इंपोर्ट का डेटा स्रोत या तारीख मान्य नहीं है।

journal.window.import.response.error.this.journal.couldn.t.be.exported = यह जर्नल एक्सपोर्ट नहीं हो सका।

journal.window.import.response.error.this.looks.like.a.strava.download = यह { $slot1 } डाउनलोड लगता है, इसलिए जर्नल ने इसे रखा नहीं। { $slot2 } कार्ड इस्तेमाल करें ताकि सिर्फ़ कसरतें पढ़ी जाएँ।

journal.window.import.response.error.your.journal.can.t.open.heic = जर्नल { $slot1 } या { $slot2 } फ़ोटो सीधे नहीं खोल सकता। उसे फ़ोन या कंप्यूटर के solstone ऐप से जोड़ें, या पहले { $slot3 } में बदलें।

journal.window.import.response.error.your.journal.couldn.t.finish.that = आपका जर्नल मिटाने का वह काम पूरा नहीं कर सका। जाँचने के लिए पेज फिर लोड करें।

journal.window.import.response.error.your.journal.couldn.t.move.that = आपका जर्नल उसे ट्रैश में नहीं भेज सका, इसलिए कुछ भी नहीं मिटाया गया।

journal.window.import.response.error.your.journal.s.background.service.isn = जर्नल की सेवा बैकग्राउंड में नहीं चल रही है। उसे शुरू करें और फिर कोशिश करें।

journal.window.import.response.evernote.count.attachment =
    { $quantity ->
        [one] { $count } अटैचमेंट
       *[other] { $count } अटैचमेंट
    }

journal.window.import.response.evernote.count.note =
    { $quantity ->
        [one] { $count } नोट
       *[other] { $count } नोट
    }

journal.window.import.response.evernote.empty = इस एक्सपोर्ट में कोई नोट नहीं है।

journal.window.import.response.evernote.ended.empty = यह एक्सपोर्ट बीच में खत्म हो गया। 0 नोट आए।

journal.window.import.response.evernote.finish.already.in.journal = ये नोट आपके जर्नल में पहले से हैं।

journal.window.import.response.evernote.finish.attachments = { $quantity ->
    [one] उनके साथ { $count } अटैचमेंट आया।
   *[other] उनके साथ { $count } अटैचमेंट आए।
    }

journal.window.import.response.evernote.finish.attachments.single.note = { $quantity ->
    [one] उसके साथ { $count } अटैचमेंट आया।
   *[other] उसके साथ { $count } अटैचमेंट आए।
    }

journal.window.import.response.evernote.finish.brought.in = { $quantity ->
    [one] { $count } नोट यहाँ लाया गया।
   *[other] { $count } नोट यहाँ लाए गए।
    }

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed = { $quantity ->
    [one] यहाँ पहले से मौजूद { $count } नोट के बदलाव आए।
   *[other] यहाँ पहले से मौजूद { $count } नोट के बदलाव आए।
    }

journal.window.import.response.evernote.finish.dated.after.today = { $quantity ->
    [one] { $count } नोट की तारीख आज के बाद की है। उसे शामिल नहीं किया गया।
   *[other] { $count } नोट की तारीख आज के बाद की है। उन्हें शामिल नहीं किया गया।
    }

journal.window.import.response.evernote.finish.ended.early =
    { $quantity ->
        [one] यह एक्सपोर्ट बीच में खत्म हो गया। आए नोट: { $count }।
       *[other] यह एक्सपोर्ट बीच में खत्म हो गया। { $count } नोट आए।
    }

journal.window.import.response.evernote.finish.no.date = { $quantity ->
    [one] { $count } नोट की तारीख नहीं है। उसे शामिल नहीं किया गया।
   *[other] { $count } नोट की तारीख नहीं है। उन्हें शामिल नहीं किया गया।
    }

journal.window.import.response.evernote.notebook = एक ही नाम वाले नोट साथ रहते हैं।

journal.window.import.response.evernote.preview.dated = { $notes }, { $first } से { $last } तक। { $attachments }।

journal.window.import.response.evernote.preview.encrypted = { $quantity ->
    [one] { $count } नोट में एक एन्क्रिप्टेड हिस्सा है जिसे शामिल नहीं किया जाएगा।
   *[other] { $count } नोट में एन्क्रिप्टेड हिस्से हैं जिन्हें शामिल नहीं किया जाएगा।
    }

journal.window.import.response.evernote.preview.undated = { $notes }। { $attachments }।

journal.window.import.response.evernote.type = यह फ़ाइल { $slot1 } एक्सपोर्ट नहीं है।

journal.window.import.response.originals.read = यह विकल्प लोड नहीं हो सका।

journal.window.import.response.originals.unknown.source = इंपोर्ट का डेटा स्रोत पता नहीं

journal.window.import.response.originals.write = यह विकल्प सहेजा नहीं जा सका। फिर कोशिश करें।

journal.window.import.response.preview.apple.go.ahead = { $slot1 } एक्सपोर्ट सहेजने के लिए आपकी अनुमति चाहिए। इसलिए इससे कुछ भी यहाँ नहीं लाया गया।{ $slot2 }{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = { $slot1 } के रिकॉर्ड

journal.window.import.response.preview.archive.other.files = आर्काइव की दूसरी फ़ाइलें

journal.window.import.response.preview.embedded.body = { $slot1 } एक्सपोर्ट और { $slot2 } डेटा कंप्यूटर पर चल रहा जर्नल लाता है, इसलिए यहाँ कुछ भी नहीं आया।

journal.window.import.response.preview.force.day = सूचना: इस फ़ाइल की तारीख है{ $slot1 }{ $fileday } और पिछले इंपोर्ट की तारीख थी{ $slot2 }{ $previous }। इस { $slot3 } इंपोर्ट में यह तारीख इस्तेमाल होगी:{ $slot4 }{ $planned }। मौजूदा खंड अपनी जगह से नहीं हटेंगे।{ $slot5 }

journal.window.import.response.removal.set.failed = आपका जर्नल उसे ट्रैश में नहीं भेज सका।

journal.window.import.response.removal.set.held = { $reason }।

journal.window.import.response.removal.set.not.allowed = यह इंपोर्ट यहाँ से मिटाया नहीं जा सकता।

journal.window.import.response.removal.set.unreadable = इस इंपोर्ट का कुछ हिस्सा पढ़ा नहीं जा सका, इसलिए इसमें से कुछ भी नहीं मिटाया गया

journal.window.import.scope.audio.video = ऑडियो या वीडियो

journal.window.import.scope.blog.export = ब्लॉग एक्सपोर्ट

journal.window.import.scope.calendar.file = कैलेंडर फ़ाइल

journal.window.import.scope.desktop.export.zip = एक्सपोर्ट ZIP · कंप्यूटर पर सबसे अच्छा

journal.window.import.scope.document.file = दस्तावेज़

journal.window.import.scope.export.csv = एक्सपोर्ट CSV

journal.window.import.scope.export.zip = एक्सपोर्ट ZIP

journal.window.import.scope.export.zip.csv = एक्सपोर्ट ZIP या CSV

journal.window.import.scope.export.zip.json = एक्सपोर्ट ZIP या JSON

journal.window.import.scope.image.file = इमेज

journal.window.import.scope.local.folder = स्थानीय फ़ोल्डर

journal.window.import.scope.notebook.file = नोटबुक फ़ाइल

journal.window.import.scope.paste.text = पेस्ट किया गया टेक्स्ट

journal.window.import.section.heading.confirm.import.details = इंपोर्ट के विवरण की पुष्टि करें

journal.window.import.section.heading.import.history = इंपोर्ट इतिहास

journal.window.import.section.heading.quick.import = त्वरित इंपोर्ट

journal.window.import.section.heading.sync.sources = डेटा स्रोत सिंक करें

journal.window.import.selection.additional = { $quantity ->
    [one] और { $additional_count }
   *[other] और { $additional_count }
    }

journal.window.import.selection.count = { $quantity ->
    [one] चुने गए: { $selected_count }
   *[other] चुने गए: { $selected_count }
    }

journal.window.import.selection.file.name = { $file_name } चुनें

journal.window.import.source.apple.health.description = { $slot1 } एक्सपोर्ट से अपनी कसरत, नींद और रीडिंग इंपोर्ट करें

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = अपने iPhone के Health ऐप से export.zip अपलोड करें

journal.window.import.source.apple.journal.description = { $slot1 } एक्सपोर्ट से प्रविष्टियाँ, फ़ोटो और वॉइस रिकॉर्डिंग लाएँ

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = अपने iPhone, iPad या Mac से { $slot1 } अपलोड करें

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = { $slot1 } रिकॉर्डिंग उनके मूल रिकॉर्डिंग समय के साथ लाएँ

journal.window.import.source.audio.archive.name = ऑडियो आर्काइव

journal.window.import.source.audio.archive.upload.prompt = रिकॉर्डिंग फ़ोल्डर का पूरा पाथ पेस्ट करें

journal.window.import.source.blog.description = किसी पुराने ब्लॉग की पोस्ट और टिप्पणियाँ अपने जर्नल में लाएँ

journal.window.import.source.blog.name = पुराने ब्लॉग

journal.window.import.source.blog.upload.prompt = अपना ब्लॉग एक्सपोर्ट चुनें

journal.window.import.source.chatgpt.description = { $slot1 } से अपनी बातचीत का इतिहास इंपोर्ट करें

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = अपनी { $slot1 } एक्सपोर्ट { $slot2 } फ़ाइल अपलोड करें

journal.window.import.source.claude.description = { $slot1 } से अपनी बातचीत का इतिहास इंपोर्ट करें

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = अपनी { $slot1 } एक्सपोर्ट { $slot2 } फ़ाइल अपलोड करें

journal.window.import.source.day.one.description = { $slot1 } जर्नल की प्रविष्टियाँ और अटैचमेंट

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = { $slot1 } { $slot2 } एक्सपोर्ट से { $slot3 } चुनें

journal.window.import.source.daylio.choose = अपनी { $slot1 } { $slot2 } फ़ाइल चुनें

journal.window.import.source.daylio.description = { $slot1 } में सहेजे गए अपने मूड, गतिविधियाँ और नोट यहाँ लाएँ

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = { $slot1 } दस्तावेज़ इंपोर्ट करें

journal.window.import.source.document.name = दस्तावेज़

journal.window.import.source.document.upload.prompt = { $slot1 } फ़ाइल अपलोड करें

journal.window.import.source.evernote.description = { $slot1 } एक्सपोर्ट से नोट लाएँ

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = { $slot1 } एक्सपोर्ट अपलोड करें

journal.window.import.source.facebook.description = { $slot1 } एक्सपोर्ट से पोस्ट, टिप्पणियाँ, इवेंट और चैट

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = अपने { $slot1 } एक्सपोर्ट की { $slot2 } फ़ाइल चुनें

journal.window.import.source.gemini.description = Google { $slot1 } से अपनी गतिविधियों का इतिहास इंपोर्ट करें

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = अपनी { $slot1 } { $slot2 } फ़ाइल अपलोड करें

journal.window.import.source.ics.description = { $slot1 }, { $slot2 } या { $slot3 } से इवेंट इंपोर्ट करें

journal.window.import.source.ics.name = कैलेंडर

journal.window.import.source.ics.upload.prompt = अपनी { $slot1 } फ़ाइल या { $slot2 } एक्सपोर्ट अपलोड करें

journal.window.import.source.image.description = फ़ोटो या स्क्रीनशॉट जोड़ें और मॉडल को उसका वर्णन करने दें

journal.window.import.source.image.name = इमेज

journal.window.import.source.image.upload.prompt = इमेज अपलोड करें ({ $slot1 }, { $slot2 }, { $slot3 }, { $slot4 })

journal.window.import.source.journal.archive.description = दूसरे जर्नल का पूरा एक्सपोर्ट इंपोर्ट करें

journal.window.import.source.journal.archive.name = जर्नल

journal.window.import.source.journal.archive.upload.prompt = अपनी जर्नल एक्सपोर्ट { $slot1 } फ़ाइल अपलोड करें

journal.window.import.source.linkedin.description = { $slot1 } एक्सपोर्ट से पोस्ट, टिप्पणियाँ, कनेक्शन, इवेंट और संदेश

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = अपने { $slot2 } एक्सपोर्ट की { $slot1 } फ़ाइल चुनें

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.description = { $slot1 } एक्सपोर्ट से नोट और तस्वीरें

journal.window.import.source.mem.upload.prompt = अपने { $slot2 } एक्सपोर्ट की { $slot1 } फ़ाइल चुनें

journal.window.import.source.quick.description = त्वरित इंपोर्ट के लिए टेक्स्ट पेस्ट करें या कोई फ़ाइल छोड़ें

journal.window.import.source.quick.name = त्वरित इंपोर्ट

journal.window.import.source.quick.upload.prompt = टेक्स्ट पेस्ट करें या फ़ाइल खींचकर यहाँ छोड़ें

journal.window.import.source.recording.description = मीटिंग या बातचीत का ऑडियो इंपोर्ट करें

journal.window.import.source.recording.name = मीटिंग का ऑडियो

journal.window.import.source.recording.upload.prompt = ऑडियो, वीडियो या इमेज फ़ाइल अपलोड करें

journal.window.import.source.strava.description = { $slot1 } डाउनलोड से अपनी कसरतें इंपोर्ट करें

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = अपना { $slot1 } डाउनलोड { $slot2 } अपलोड करें, या उसके अंदर से सिर्फ़ { $slot3 } अपलोड करें

journal.window.import.stage.names.audio.segmenting.splitting.audio = ऑडियो बाँटा जा रहा है…

journal.window.import.stage.names.cleanup.finishing.up = काम पूरा हो रहा है…

journal.window.import.stage.names.detection.detecting.content.type = सामग्री का प्रकार पहचाना जा रहा है…

journal.window.import.stage.names.entities.merging.entities = पहचानी गई इकाइयाँ मिलाई जा रही हैं…

journal.window.import.stage.names.execution.reading.the.import = इंपोर्ट पढ़ा जा रहा है…

journal.window.import.stage.names.facets.merging.facets = पहलू मिलाए जा रहे हैं…

journal.window.import.stage.names.importing.reading.the.import = इंपोर्ट पढ़ा जा रहा है…

journal.window.import.stage.names.imports.copying.prior.imports = पुराने इंपोर्ट कॉपी हो रहे हैं…

journal.window.import.stage.names.indexing.building.search.index = खोज इंडेक्स बन रहा है…

journal.window.import.stage.names.initialization.preparing = तैयारी जारी है…

journal.window.import.stage.names.processing.processing.entries = प्रविष्टियों की प्रोसेसिंग जारी है…

journal.window.import.stage.names.segmenting.preparing.segments = खंड तैयार हो रहे हैं…

journal.window.import.stage.names.segments.merging.segments = खंड मिलाए जा रहे हैं…

journal.window.import.stage.names.transcribing.transcribing.audio = ऑडियो की बोली टेक्स्ट में बदली जा रही है…

journal.window.import.stage.names.transcription.transcribing.audio = ऑडियो की बोली टेक्स्ट में बदली जा रही है…

journal.window.import.stage.names.writing.writing.to.journal = जर्नल में लिखा जा रहा है…

journal.window.import.status.completed = पूरा हुआ

journal.window.import.status.conflict.already.imported = यह फ़ाइल पहले ही इंपोर्ट की जा चुकी है। कोई हिस्सा मिटाया था, तो उसे ट्रैश से वापस लाएँ या पूरा इंपोर्ट मिटाकर फ़ाइल फिर इंपोर्ट करें।

journal.window.import.status.conflict.already.started = यह इंपोर्ट पहले से शुरू हो चुका है। इंपोर्ट सूची में इसकी प्रगति जाँचें।

journal.window.import.status.conflict.changed = यह इंपोर्ट बदल गया है। पेज फिर लोड करें और कोशिश करें।

journal.window.import.status.error.failed = इंपोर्ट विफल

journal.window.import.status.error.never.completed = इंपोर्ट कभी पूरा नहीं हुआ

journal.window.import.status.error.unavailable = इंपोर्ट की स्थिति उपलब्ध नहीं

journal.window.import.status.error.unconfirmed = पुष्टि नहीं हो सकी कि यह इंपोर्ट पूरा हुआ।

journal.window.import.status.error.with.stage = { $error } ({ $stage })

journal.window.import.status.failed = विफल

journal.window.import.status.pending = प्रतीक्षा में

journal.window.import.status.running = चल रहा है

journal.window.import.status.stage.execution = फ़ाइल की प्रोसेसिंग

journal.window.import.status.stage.finalization = अंतिम चरण

journal.window.import.status.stage.interrupted = बीच में रुका

journal.window.import.status.stage.publication = आपके जर्नल में सहेजना

journal.window.import.status.stage.storage = सहेजी गई स्थिति की जाँच

journal.window.import.status.stage.timeout = समय सीमा पूरी हुई

journal.window.import.status.status.unavailable = स्थिति उपलब्ध नहीं

journal.window.import.status.stopped = रुक गया

journal.window.import.status.text.any.supported.file = कोई भी समर्थित फ़ाइल

journal.window.import.status.text.failed = विफल

journal.window.import.status.text.paste.the.full.path.to.your = अपने फ़ोल्डर का पूरा पाथ पेस्ट करें

journal.window.import.status.text.please.provide.a.file.or.paste = फ़ाइल दें या टेक्स्ट पेस्ट करें

journal.window.import.status.text.select.a.file.to.import = इंपोर्ट करने के लिए फ़ाइल चुनें।

journal.window.import.status.text.the.date.is.required.before.starting = इंपोर्ट शुरू करने से पहले तारीख देना ज़रूरी है।

journal.window.import.status.text.unknown.error = अज्ञात त्रुटि

journal.window.import.status.text.validation.failed = मान्य होने की जाँच विफल

journal.window.import.status.unconfirmed = पुष्टि नहीं हुई

journal.window.import.strings.activities.activities = गतिविधियाँ

journal.window.import.strings.artifact.paths.artifact.paths = बनी हुई फ़ाइलों के पाथ

journal.window.import.strings.body.didnt.start.didn.t.start = शुरू नहीं हुआ

journal.window.import.strings.body.failed.not.brought.in = यहाँ नहीं लाया गया

journal.window.import.strings.body.partly.saved.partly.saved = कुछ हिस्सा सहेजा गया

journal.window.import.strings.body.stopped.stopped = रुक गया

journal.window.import.strings.check.status.check.status = स्थिति जाँचें

journal.window.import.strings.checking.status.checking.status = स्थिति की जाँच जारी है…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = दोनों जर्नल के मालिक की पहचान अलग है

journal.window.import.strings.completed.at.completed.at = पूरा होने का समय

journal.window.import.strings.completed.completed = पूरा हुआ

journal.window.import.strings.created.files.created.files = बनाई गई फ़ाइलें

journal.window.import.strings.date.range.date.range = तारीखों की सीमा

journal.window.import.strings.date.source.date.source = तारीख का स्रोत

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = इंपोर्ट का समय (फ़ोटो में तारीख नहीं है)

journal.window.import.strings.date.source.owner.chosen.by.you = आपने चुना

journal.window.import.strings.date.source.photo.from.photo = फ़ोटो से

journal.window.import.strings.decisions.decisions = फ़ैसले

journal.window.import.strings.delete.import.delete.this.import = यह इंपोर्ट मिटाएँ

journal.window.import.strings.detected.time.detected.time = पहचाना गया समय

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = पैनल दिखाने की सुविधा उपलब्ध नहीं

journal.window.import.strings.entities.entities = पहचानी गई इकाइयाँ

journal.window.import.strings.entries.entries = प्रविष्टियाँ

journal.window.import.strings.error.error = त्रुटि

journal.window.import.strings.facets.facets = पहलू

journal.window.import.strings.failed.at.failed.at = विफल होने का समय

journal.window.import.strings.failed.failed = विफल

journal.window.import.strings.failed.line.failed.while.processing = प्रोसेसिंग के दौरान विफल रहा

journal.window.import.strings.failed.stage.failed.stage = विफल चरण

journal.window.import.strings.file.file = फ़ाइल

journal.window.import.strings.file.size.file.size = फ़ाइल का आकार

journal.window.import.strings.files.created.files.created = बनाई गई फ़ाइलें

journal.window.import.strings.files.files = फ़ाइलें

journal.window.import.strings.has.gaps.contains.gaps = कुछ हिस्से छूटे हैं

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = इमेज उसके दृश्य वर्णन के बिना सहेजी गई

journal.window.import.strings.import.time.import.time = इंपोर्ट का समय

journal.window.import.strings.imports.imports = इंपोर्ट

journal.window.import.strings.merge.highlights.merge.highlights = मिलाने की मुख्य बातें

journal.window.import.strings.merge.summary.merge.summary = मिलाने का सार

journal.window.import.strings.mime.type.mime.type = MIME प्रकार

journal.window.import.strings.not.started.not.started = शुरू नहीं हुआ

journal.window.import.strings.nothing.to.import.nothing.to.import = इंपोर्ट करने के लिए कुछ नहीं है

journal.window.import.strings.original.file.original.file = मूल फ़ाइल

journal.window.import.strings.pending.pending = प्रतीक्षा में

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = फ़ोटो में तारीख नहीं है · इंपोर्ट के समय पर रखी गई

journal.window.import.strings.preparing.preview.preparing.preview = प्रीव्यू तैयार हो रहा है…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = प्रीव्यू तैयार नहीं हो सका। फिर कोशिश करें।

journal.window.import.strings.preview.import.preview.import = इंपोर्ट का प्रीव्यू देखें

journal.window.import.strings.processing.facts.processing.facts = प्रोसेसिंग का विवरण

journal.window.import.strings.processing.processing = प्रोसेसिंग जारी है…

journal.window.import.strings.profile.link.review.profile.settings = प्रोफ़ाइल सेटिंग्स देखें

journal.window.import.strings.raw.payload.raw.payload = मूल पेलोड

journal.window.import.strings.running.running = चल रहा है

journal.window.import.strings.saved.saved = सहेज लिया गया

journal.window.import.strings.segments.segments = खंड

journal.window.import.strings.setting.setting = बातचीत का संदर्भ

journal.window.import.strings.source.source = डेटा स्रोत

journal.window.import.strings.staged.entities.staged.entities = पहचानी गई इकाइयाँ जो रोककर रखी गईं और जोड़ी नहीं गईं

journal.window.import.strings.staging.staging = अलग से तैयारी

journal.window.import.strings.start.import.start.import = इंपोर्ट शुरू करें

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = इंपोर्ट शुरू हुआ या नहीं, इसकी पुष्टि नहीं हो सकी। कुछ और करने से पहले स्थिति जाँचें।

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = फ़ाइल सहेजी गई है। उसके इतिहास से यह पुष्टि नहीं होती कि इंपोर्ट शुरू हुआ था या नहीं।

journal.window.import.strings.start.unknown.start.status.unknown = शुरुआत की स्थिति पता नहीं

journal.window.import.strings.starting.starting = शुरू हो रहा है…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = इंपोर्ट की स्थिति लोड नहीं हो सकी। फिर जाँचें।

journal.window.import.strings.status.unavailable.import.status.unavailable = इंपोर्ट की स्थिति उपलब्ध नहीं

journal.window.import.strings.summary.errors.summary.errors = सार की त्रुटियाँ

journal.window.import.strings.target.day.target.day = चुना गया दिन

journal.window.import.strings.unavailable.pages.unavailable.pages = पेज उपलब्ध नहीं

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = पुष्टि नहीं हो सकी कि यह इंपोर्ट पूरा हुआ।

journal.window.import.strings.unconfirmed.import.unconfirmed = इंपोर्ट की पुष्टि नहीं हुई

journal.window.import.strings.untimed.transcript = इस फ़ाइल में बोलने की बारी के समय नहीं मिले। इसलिए इसे इंपोर्ट शुरू होने के समय एक खंड में रखा गया, हर पंक्ति जैसी लिखी थी वैसी ही। अगर बातचीत के टेक्स्ट में समय ऐसे लिखे हों जिन्हें जर्नल अभी नहीं पढ़ता, तो { $ask_start }इसे जोड़ने के लिए हमसे कहें{ $ask_end }।

journal.window.import.strings.upload.facts.upload.facts = अपलोड का विवरण

journal.window.import.strings.uploaded.at.uploaded.at = अपलोड का समय

journal.window.import.strings.view.day.view.that.day = वह दिन देखें

journal.window.import.switcher.lede = वे फ़ाइलें और एक्सपोर्ट जिन्हें आपने लाने के लिए चुना।

journal.window.import.switcher.review.sr = ({ $count } समीक्षा के लिए तैयार)

journal.window.import.transfer.action.cancel = रद्द करें

journal.window.import.transfer.browser.note = काम पूरा होने तक यह पेज खुला रखें। अगर रुक जाए, तो इसी ब्राउज़र में वही फ़ाइल फिर चुनने पर काम वहीं से शुरू होगा जहाँ रुका था।

journal.window.import.transfer.checking = { $filename } · पूरी फ़ाइल की जाँच जारी है

journal.window.import.transfer.detail.progress = { $filename } · { $total } में से { $sent } ({ $percent }%)

journal.window.import.transfer.discard.action = अपलोड हटाएँ

journal.window.import.transfer.discard.body.device = अब तक जर्नल में अपलोड किया गया { $sent } डेटा हट जाएगा। अपलोड फिर शुरू से करना होगा। आपके { $device } पर कुछ नहीं बदलेगा।

journal.window.import.transfer.discard.body.empty = इससे अपलोड रुक जाएगा। अपलोड फिर शुरू से करना होगा। आपके डिवाइस पर कुछ नहीं बदलेगा।

journal.window.import.transfer.discard.body.generic = अब तक जर्नल में अपलोड किया गया { $sent } डेटा हट जाएगा। अपलोड फिर शुरू से करना होगा। आपके डिवाइस पर कुछ नहीं बदलेगा।

journal.window.import.transfer.discard.keep.paused = रुका हुआ अपलोड रखें

journal.window.import.transfer.discard.keep.uploading = अपलोड जारी रखें

journal.window.import.transfer.discard.title = यह अपलोड हटाएँ?

journal.window.import.transfer.error.expired = यह अधूरा इंपोर्ट अब खुला नहीं है। शुरू से करने के लिए फिर कोशिश करें।

journal.window.import.transfer.error.integrity = फ़ाइल सही-सलामत नहीं पहुँची। उसे फिर भेजने की कोशिश करें।

journal.window.import.transfer.error.no.space = अभी { $total } की इस फ़ाइल के लिए जगह कम है। जहाँ आपका जर्नल है वहाँ जगह खाली करें या अधूरे इंपोर्ट रद्द करें, फिर कोशिश करें।

journal.window.import.transfer.paused.device.detail = { $filename } · { $total } में से { $sent } · आपके { $device } से दोबारा भेजने पर यहीं से जारी होगा

journal.window.import.transfer.paused.device.heading = रुका है · आपके { $device } से

journal.window.import.transfer.paused.generic.detail = { $filename } · { $total } में से { $sent } · दोबारा भेजने पर यहीं से जारी होगा

journal.window.import.transfer.paused.generic.heading = रुका है · जोड़ी बने डिवाइस से

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $total } में से { $sent } · यहीं से जारी रखने के लिए उसी ब्राउज़र में वही फ़ाइल फिर चुनें

journal.window.import.transfer.paused.other.browser.heading = रुका है · किसी ब्राउज़र से

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $total } में से { $sent } · यह पेज खुला रहने तक कोशिश जारी रहेगी

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $total } में से { $sent } · यहीं से जारी रखने के लिए इस ब्राउज़र में वही फ़ाइल फिर चुनें

journal.window.import.transfer.paused.this.browser.heading = रुका है · इस ब्राउज़र से

journal.window.import.transfer.receiving.browser = ब्राउज़र से आ रहा है

journal.window.import.transfer.receiving.device = आपके { $device } से आ रहा है

journal.window.import.transfer.receiving.generic = जोड़ी बने डिवाइस से आ रहा है

journal.window.import.transfer.sending.this.browser = इस ब्राउज़र से भेजा जा रहा है

journal.window.import.unit.record = आइटम

journal.window.import.unit.records = आइटम

journal.window.import.upload.accepted.formats = { $formats } फ़ॉर्मैट स्वीकार हैं

journal.window.import.upload.duplicate.running = यह इंपोर्ट पहले से चल रहा है।

journal.window.import.upload.duplicate.running.named = यह इंपोर्ट { $import_id } के नाम से पहले से चल रहा है।

journal.window.import.upload.duplicate.saved = यह फ़ाइल पहले से तैयार रखी गई थी।

journal.window.import.upload.duplicate.saved.named = यह फ़ाइल { $import_id } के नाम से पहले से तैयार रखी गई थी।

journal.window.import.upload.saved.named = { $name }: सहेज लिया गया

journal.window.import.upload.saved.setup.unconfirmed = { $name }: सहेज लिया गया, लेकिन इंपोर्ट के सेटअप की पुष्टि नहीं हो सकी। फिर चुनने से पहले अपने इंपोर्ट जाँचें।

journal.window.import.visible.text.a.short.note.about.what.this = इसके बारे में छोटा नोट, ताकि बाद में इसे ढूँढना आसान हो

journal.window.import.visible.text.checking.import = इंपोर्ट की जाँच जारी है…

journal.window.import.visible.text.completed = पूरा हुआ

journal.window.import.visible.text.configure.and.start = विकल्प

journal.window.import.visible.text.contains.gaps = कुछ हिस्से छूटे हैं

journal.window.import.visible.text.content = सामग्री

journal.window.import.visible.text.couldn.t.check.status.reload.to = स्थिति जाँची नहीं जा सकी। फिर कोशिश करने के लिए दोबारा लोड करें।

journal.window.import.visible.text.couldn.t.load.import.details = इंपोर्ट का विवरण लोड नहीं हो सका।

journal.window.import.visible.text.couldn.t.load.more.imports = और इंपोर्ट लोड नहीं हो सके।

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = यह विकल्प लोड नहीं हो सका। फिर कोशिश करने के लिए इंपोर्ट दोबारा खोलें।

journal.window.import.visible.text.couldn.t.save.this.choice.try = यह विकल्प सहेजा नहीं जा सका। फिर कोशिश करें।

journal.window.import.visible.text.date.range = तारीखों की सीमा:

journal.window.import.visible.text.drop.a.file.here.or.choose = फ़ाइल यहाँ छोड़ें या कोई फ़ाइल चुनें

journal.window.import.visible.text.duration = समयावधि:

journal.window.import.visible.text.entities.seeded = शुरुआत में जोड़ी गई पहचानी गई इकाइयाँ:

journal.window.import.visible.text.entries.written = लिखी गई प्रविष्टियाँ:

journal.window.import.visible.text.error = त्रुटि:

journal.window.import.visible.text.error.loading.content = सामग्री लोड करने में त्रुटि

journal.window.import.visible.text.error.loading.content.variant2 = सामग्री लोड करने में त्रुटि

journal.window.import.visible.text.folder.saved.but.import.setup.could = फ़ोल्डर सहेजा गया, लेकिन इंपोर्ट के सेटअप की पुष्टि नहीं हो सकी। फिर चुनने से पहले अपने इंपोर्ट जाँचें।

journal.window.import.visible.text.import.id = इंपोर्ट ID:

journal.window.import.visible.text.leave.this.empty.to.use.recording = रिकॉर्डिंग फ़ाइलों के नाम इस्तेमाल करने के लिए इसे खाली छोड़ें। मैनिफ़ेस्ट और उसकी रिकॉर्डिंग चुने हुए फ़ोल्डर में साथ होनी चाहिए। मैनिफ़ेस्ट में अलग समय दिए जा सकते हैं।

journal.window.import.visible.text.loading = लोड हो रहा है…

journal.window.import.visible.text.loading.content = सामग्री लोड हो रही है…

journal.window.import.visible.text.loading.imports = इंपोर्ट लोड हो रहे हैं…

journal.window.import.visible.text.no.content.available = कोई सामग्री उपलब्ध नहीं

journal.window.import.visible.text.no.creation.date.was.found.in = इस फ़ाइल के बनने की तारीख नहीं मिली। इसकी तारीख चुनें या अपलोड की तारीख रखें।

journal.window.import.visible.text.no.items.found = कोई आइटम नहीं मिला

journal.window.import.visible.text.optional = (वैकल्पिक)

journal.window.import.visible.text.original.saved.description.unavailable = मूल प्रति सहेजी गई (वर्णन उपलब्ध नहीं)

journal.window.import.visible.text.overview = एक नज़र में

journal.window.import.visible.text.overview.unavailable = एक नज़र में विवरण उपलब्ध नहीं

journal.window.import.visible.text.paste.text.or.drop.a.file = टेक्स्ट पेस्ट करें या फ़ाइल छोड़ें। जर्नल में जोड़ने से पहले तारीख की पुष्टि करें।

journal.window.import.visible.text.preparing.preview = प्रीव्यू तैयार हो रहा है…

journal.window.import.visible.text.preview.import = इंपोर्ट का प्रीव्यू देखें

journal.window.import.visible.text.preview.then.merge.your.archive = पहले प्रीव्यू देखें, फिर आर्काइव मिलाएँ

journal.window.import.visible.text.preview.your.recordings = अपनी रिकॉर्डिंग का प्रीव्यू देखें

journal.window.import.visible.text.progress = प्रगति

journal.window.import.visible.text.ready.to.sync.recordings.into.your = रिकॉर्डिंग आपके जर्नल में सिंक करने के लिए तैयार हैं।

journal.window.import.visible.text.saving.folder.this.can.take.a = फ़ोल्डर सहेजा जा रहा है… बड़े फ़ोल्डर में समय लग सकता है।

journal.window.import.visible.text.select.this.tab.to.browse.imported = इंपोर्ट की गई सामग्री देखने के लिए यह टैब चुनें

journal.window.import.visible.text.stalled = अटक गया

journal.window.import.visible.text.stalled.no.updates.in.minutes = अटक गया: 10 मिनट से कोई अपडेट नहीं।

journal.window.import.visible.text.start.import = इंपोर्ट शुरू करें

journal.window.import.visible.text.starting = शुरू हो रहा है

journal.window.import.visible.text.status.unavailable = स्थिति उपलब्ध नहीं

journal.window.import.visible.text.still.working = काम अब भी जारी है…

journal.window.import.visible.text.the.zip.includes.your.settings.and = ZIP में आपकी सेटिंग्स और क्रेडेंशियल हैं। प्रोसेसिंग लॉग, दोबारा बनाए जा सकने वाले इंडेक्स और कैश, लॉक और अस्थायी फ़ाइलें शामिल नहीं हैं। मिलाने पर जिस जर्नल में डेटा जाता है उसकी सेटिंग्स और कनेक्शन बने रहते हैं।

journal.window.import.visible.text.this.import.could.not.be.confirmed = इस इंपोर्ट की पुष्टि नहीं हो सकी। फिर चुनने से पहले अपने इंपोर्ट जाँचें।

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = पुष्टि नहीं हो सकी कि यह इंपोर्ट पूरा हुआ।

journal.window.import.visible.text.this.pdf.uses.its.own.dates = यह { $slot1 } अपनी तारीखें इस्तेमाल करता है। इस फ़ाइल के लिए तारीख चुन सकते हैं।

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = इस जर्नल की कॉपी निकालने के लिए उसे एक्सपोर्ट पेज पर तैयार करें।

journal.window.import.visible.text.turn.this.on.if.you.want = यह सेटिंग इस इंपोर्ट और इसी तरह के अगले इंपोर्ट पर लागू होती है। इसे बंद रखने पर अपलोड की गई कॉपियाँ पढ़ने के बाद जर्नल से हट जाती हैं। पुराने इंपोर्ट वैसे ही रहते हैं।

journal.window.import.visible.text.unconfirmed = पुष्टि नहीं हुई

journal.window.import.visible.text.unknown.import.source = इंपोर्ट का डेटा स्रोत पता नहीं

journal.window.import.visible.text.upload.your.file = अपनी फ़ाइल अपलोड करें

journal.window.import.visible.text.uploading.your.file.keep.this.page = आपकी फ़ाइल अपलोड हो रही है… पूरा होने तक यह पेज खुला रखें।

journal.window.import.visible.text.validate = मान्य होने की जाँच करें

journal.window.import.visible.text.validating = मान्य होने की जाँच जारी है

journal.window.import.waiting.heading = आपकी समीक्षा की प्रतीक्षा में

journal.window.import.waiting.review = समीक्षा करें

journal.window.import.window.explanation.could.not.preview.this.import = इस इंपोर्ट का प्रीव्यू नहीं दिखाया जा सका

journal.window.import.window.explanation.failed.to.save.import = इंपोर्ट सहेजा नहीं जा सका

journal.window.import.window.explanation.failed.to.save.import.settings = इंपोर्ट की सेटिंग्स सहेजी नहीं जा सकीं

journal.window.import.window.explanation.failed.to.start.import = इंपोर्ट शुरू नहीं हो सका

journal.window.import.window.explanation.malformed.import.history.response = इंपोर्ट इतिहास का जवाब सही फ़ॉर्मैट में नहीं है

journal.window.import.window.explanation.stalled.no.updates.in.minutes = अटक गया: 10 मिनट से कोई अपडेट नहीं

journal.window.import.window.explanation.thinking.progress.is.unavailable = विश्लेषण की प्रगति उपलब्ध नहीं

journal.window.ingest.notice.app.newer = उसका solstone ऐप आपके जर्नल से नया है। अपना जर्नल अपडेट करें।

journal.window.ingest.notice.app.older = उसका solstone ऐप आपके जर्नल के लिए बहुत पुराना है। उस डिवाइस पर solstone ऐप अपडेट करें।

journal.window.ingest.notice.cleared.named = आपका जर्नल { $device_name } से फिर अपलोड स्वीकार कर रहा है

journal.window.ingest.notice.cleared.unnamed = आपका जर्नल आपके एक डिवाइस से फिर अपलोड स्वीकार कर रहा है

journal.window.ingest.notice.raised.named = आपका जर्नल { $device_name } से अपलोड स्वीकार नहीं कर रहा

journal.window.ingest.notice.raised.unnamed = आपका जर्नल आपके एक डिवाइस से अपलोड स्वीकार नहीं कर रहा

journal.window.ingest.notice.tmux.newer = उस पर tmux के लिए solstone आपके जर्नल से नया है। अपना जर्नल अपडेट करें।

journal.window.ingest.notice.tmux.older = उस पर tmux के लिए solstone आपके जर्नल के लिए बहुत पुराना है। tmux के लिए solstone अपडेट करें।

journal.window.link.absent = यह आपके जर्नल में नहीं है।

journal.window.link.back = ← वापस

journal.window.link.heading = यह डेटा स्रोत नहीं खोला जा सकता

journal.window.link.invalid = आपका जर्नल यह लिंक नहीं खोलेगा।

journal.window.link.open.journal = अपना जर्नल खोलें

journal.window.link.read.error = आपका जर्नल यह डेटा स्रोत जाँच नहीं सका।

journal.window.link.try.again = फिर कोशिश करें

journal.window.link.unsupported = आपका जर्नल इस तरह का डेटा स्रोत नहीं दिखा सकता।

journal.window.link.wrong.journal.detail = यह किसी दूसरे जर्नल के लिए हो सकता है, या लिंक बदल गया होगा।

journal.window.link.wrong.journal.heading = यह लिंक यहाँ नहीं खोला जा सकता।

journal.window.stored.attachment.entry.numbered.audio = { $title } (रिकॉर्डिंग { $index })

journal.window.stored.attachment.entry.numbered.pdf = { $title } (PDF { $index })

journal.window.stored.attachment.entry.numbered.video = { $title } (वीडियो { $index })

journal.window.stored.body.summary.activities.no.facet = { $quantity ->
    [one] { $count } कसरत, नींद वाली रात या ध्यान का अभ्यास गतिविधियाँ व्यू पर नहीं दिखता, क्योंकि आपके जर्नल के उस हिस्से का कोई पहलू नहीं है।
   *[other] कसरतों, नींद वाली रातों और ध्यान के अभ्यासों में से { $count } गतिविधियाँ व्यू पर नहीं दिखते, क्योंकि आपके जर्नल के उन हिस्सों का कोई पहलू नहीं है।
}

journal.window.stored.body.summary.activities.refreshed =
    { $quantity ->
        [one] इस इंपोर्ट में 1 कसरत, नींद वाली रात या ध्यान के सत्र का समय या प्रकार बदला। अब नई जानकारी दिख रही है।
       *[other] इस इंपोर्ट में कसरतों, नींद वाली रातों और ध्यान के सत्रों में से { $count } का समय या प्रकार बदला। अब नई जानकारी दिख रही है।
    }

journal.window.stored.body.summary.activities.refused = कुछ कसरतें, नींद वाली रातें या ध्यान के सत्र { $facets } में नहीं दिखाए जा सके। अगले इंपोर्ट में फिर कोशिश होगी।

journal.window.stored.body.summary.activities.shown =
    { $quantity ->
        [one] 1 कसरत, नींद वाली रात या ध्यान का सत्र अब अपने दिन पर दिखता है।
       *[other] कसरतों, नींद वाली रातों और ध्यान के सत्रों में से { $count } अब अपने दिनों पर दिखते हैं।
    }

journal.window.stored.body.summary.counts.base = लिखे गए: { $written }, बिना बदलाव: { $unchanged }, पढ़े नहीं जा सके और जैसे थे वैसे रहे: { $unreadable }।

journal.window.stored.body.summary.counts.stayed = लिखे गए: { $written }, बिना बदलाव: { $unchanged }, मिटे ही रहे: { $stayed_deleted }, पढ़े नहीं जा सके और जैसे थे वैसे रहे: { $unreadable }।

journal.window.stored.body.summary.deferred = { $quantity ->
    [one] { $source } ने 1 प्रविष्टि का समय बदलकर आधी रात के दूसरी तरफ़ कर दिया। जर्नल पहली बार सहेजा गया समय रखता है।
   *[other] { $source } ने { $count } प्रविष्टियों का समय बदलकर आधी रात के दूसरी तरफ़ कर दिया। जर्नल पहली बार सहेजे गए समय रखता है।
    }

journal.window.stored.body.summary.earlier.waiting = { $quantity ->
    [one] पुरानी 1 Strava कसरत अभी अपडेट नहीं हो सकी। अपडेट होने तक वह इस इंपोर्ट से जुड़ी कसरतों के साथ दो बार दिख सकती है।
   *[other] पुरानी { $count } Strava कसरतें अभी अपडेट नहीं हो सकीं। अपडेट होने तक वे इस इंपोर्ट से जुड़ी कसरतों के साथ दो बार दिख सकती हैं।
    }

journal.window.stored.body.summary.entries.stayed.deleted = { $quantity ->
    [one] { $count } प्रविष्टि नहीं जोड़ी गई, क्योंकि आपने जर्नल का वह हिस्सा मिटा दिया है जिसमें वह आती है।
   *[other] { $count } प्रविष्टियाँ नहीं जोड़ी गईं, क्योंकि आपने जर्नल का वह हिस्सा मिटा दिया है जिसमें वे आती हैं।
    }

journal.window.stored.body.summary.facet.chosen = नई प्रविष्टियाँ { $facet } पहलू में रखी गई हैं।

journal.window.stored.body.summary.facet.none = इस इंपोर्ट के लिए कोई पहलू नहीं चुना गया। बिना पहलू की प्रविष्टियाँ सिर्फ़ वही एजेंट पढ़ सकता है जिसे पूरे जर्नल की पहुँच है। चुने हुए पहलुओं तक सीमित एजेंट उन्हें नहीं पढ़ सकता।

journal.window.stored.body.summary.facets.another = दूसरा पहलू

journal.window.stored.body.summary.facets.earlier.only = पहले का एक वर्गीकरण

journal.window.stored.body.summary.facets.many = आपके { $rest } और { $last } पहलू

journal.window.stored.body.summary.facets.one = आपका { $facet } पहलू

journal.window.stored.body.summary.facets.with.earlier = { $named } और पहले का एक वर्गीकरण

journal.window.stored.body.summary.heading = # { $source } इंपोर्ट

journal.window.stored.body.summary.held.back.reading = { $quantity ->
    [one] { $count } रीडिंग नहीं जोड़ी गई, क्योंकि जर्नल का उसका हिस्सा पढ़ा नहीं जा सका।
   *[other] { $count } रीडिंग नहीं जोड़ी गईं, क्योंकि जर्नल का उनका हिस्सा पढ़ा नहीं जा सका।
    }

journal.window.stored.body.summary.hole.converging = - { $endpoint }, { $place }: Oura में बाद में बदलाव हुआ और जर्नल ने अभी इसे नए समय पर रखना पूरा नहीं किया है। इस दिन का फिर अनुरोध करने वाला इंपोर्ट काम पूरा कर देगा

journal.window.stored.body.summary.hole.deferred = - { $endpoint }, { $place }: Oura ने इसका समय बदलकर आधी रात के दूसरी तरफ़ कर दिया। जर्नल पहली बार सहेजा गया समय रखता है

journal.window.stored.body.summary.hole.held.back = - { $endpoint }, { $place }: अभी जोड़ा नहीं गया। यह जर्नल के उस हिस्से में पहले से हो सकता है जिसे पढ़ा नहीं जा सका। इस दिन का फिर अनुरोध करने पर इंपोर्ट दोबारा कोशिश करेगा

journal.window.stored.body.summary.hole.moved.far = - { $endpoint }, { $place }: Oura ने इसका समय एक दिन से ज़्यादा बदला। जर्नल इसे वहीं रखता है जहाँ पहली बार सहेजा गया था

journal.window.stored.body.summary.hole.record.refused = - { $endpoint }, { $place }: इसे इसके दिन पर दिखाया नहीं जा सका। इस दिन का फिर अनुरोध करने पर इंपोर्ट दोबारा कोशिश करेगा

journal.window.stored.body.summary.hole.unreadable = - { $endpoint }, { $place }: जर्नल का वह हिस्सा पढ़ा नहीं जा सका जिसमें यह आता है। इस दिन का फिर अनुरोध करने पर इंपोर्ट दोबारा कोशिश करेगा

journal.window.stored.body.summary.joined.hidden = { $quantity ->
    [one] { $count } रिकॉर्ड आपकी छिपाई हुई कसरत से जुड़ा, इसलिए वह भी छिपा है।
   *[other] { $count } रिकॉर्ड आपकी छिपाई हुई कसरत से जुड़े, इसलिए वे भी छिपे हैं।
    }

journal.window.stored.body.summary.kept.facet = { $quantity ->
    [one] जर्नल के { $count } हिस्से में पहले के इंपोर्ट का पहलू है, इसलिए इस इंपोर्ट से जुड़ा डेटा उस पहलू में भी पढ़ा जा सकता है।
   *[other] जर्नल के { $count } हिस्सों में पहले के इंपोर्ट का पहलू है, इसलिए इस इंपोर्ट से जुड़ा डेटा उस पहलू में भी पढ़ा जा सकता है।
    }

journal.window.stored.body.summary.kept.unfiled = कुछ पुरानी प्रविष्टियाँ बिना पहलू के रहीं। सिर्फ़ वही एजेंट उन्हें पढ़ सकता है जिसे पूरे जर्नल की पहुँच है।

journal.window.stored.body.summary.listed.moved = { $quantity ->
    [one] गतिविधियाँ व्यू पर पहले से मौजूद { $count } रिकॉर्ड { $facets } से इस इंपोर्ट के पहलू में चला गया।
   *[other] गतिविधियाँ व्यू पर पहले से मौजूद { $count } रिकॉर्ड { $facets } से इस इंपोर्ट के पहलू में चले गए।
}

journal.window.stored.body.summary.listed.over.none.none.shown = { $quantity ->
    [one] पहले से सूची में मौजूद कुछ भी नहीं बदला। { $count } आइटम दूसरी जगह जाता, लेकिन आपको कोई आइटम दिखाया नहीं गया था।
   *[other] पहले से सूची में मौजूद कुछ भी नहीं बदला। { $count } आइटम दूसरी जगह जाते, लेकिन आपको कोई आइटम दिखाया नहीं गया था।
    }

journal.window.stored.body.summary.listed.over.none.shown = { $quantity ->
    [one] पहले से सूची में मौजूद कुछ भी नहीं बदला। { $count } आइटम दूसरी जगह जाता, और आपको { $shown } बताया गया था।
   *[other] पहले से सूची में मौजूद कुछ भी नहीं बदला। { $count } आइटम दूसरी जगह जाते, और आपको { $shown } बताया गया था।
    }

journal.window.stored.body.summary.listed.over.some.none.shown = { $quantity ->
    [one] सूची के बाकी आइटम वहीं रहे। कुल { $count } आइटम दूसरी जगह जाता, लेकिन आपको कोई आइटम दिखाया नहीं गया था।
   *[other] सूची के बाकी आइटम वहीं रहे। कुल { $count } आइटम दूसरी जगह जाते, लेकिन आपको कोई आइटम दिखाया नहीं गया था।
    }

journal.window.stored.body.summary.listed.over.some.shown = { $quantity ->
    [one] सूची के बाकी आइटम वहीं रहे। कुल { $count } आइटम दूसरी जगह जाता, और आपको { $shown } बताया गया था।
   *[other] सूची के बाकी आइटम वहीं रहे। कुल { $count } आइटम दूसरी जगह जाते, और आपको { $shown } बताया गया था।
    }

journal.window.stored.body.summary.metric.daily.activity = रोज़ की गतिविधि

journal.window.stored.body.summary.metric.daily.cardiovascular.age = हृदय और रक्तवाहिकाओं की उम्र

journal.window.stored.body.summary.metric.daily.readiness = तैयारी

journal.window.stored.body.summary.metric.daily.resilience = तनाव से उबरने की क्षमता

journal.window.stored.body.summary.metric.daily.sleep = नींद के स्कोर

journal.window.stored.body.summary.metric.daily.spo2 = खून में ऑक्सीजन

journal.window.stored.body.summary.metric.daily.stress = तनाव

journal.window.stored.body.summary.metric.heartrate = हृदय गति

journal.window.stored.body.summary.metric.rest.mode.period = आराम की अवधियाँ

journal.window.stored.body.summary.metric.ring.configuration = रिंग का विवरण

journal.window.stored.body.summary.metric.session = सत्र

journal.window.stored.body.summary.metric.sleep.time = सोने के सुझाए गए समय

journal.window.stored.body.summary.metric.tags = टैग

journal.window.stored.body.summary.metric.vo2.max = VO2 मैक्स

journal.window.stored.body.summary.metric.workout = कसरतें

journal.window.stored.body.summary.moved = { $quantity ->
    [one] { $source } ने बाद में { $count } प्रविष्टि का समय बदला। जर्नल अब उसे नए समय पर दिखाता है।
   *[other] { $source } ने बाद में { $count } प्रविष्टियों का समय बदला। जर्नल अब उन्हें नए समय पर दिखाता है।
    }

journal.window.stored.body.summary.moved.far = { $quantity ->
    [one] { $source } ने { $count } प्रविष्टि का समय एक दिन से ज़्यादा बदला। जर्नल उसे वहीं रखता है जहाँ पहली बार सहेजा गया था।
   *[other] { $source } ने { $count } प्रविष्टियों का समय एक दिन से ज़्यादा बदला। जर्नल उन्हें वहीं रखता है जहाँ पहली बार सहेजा गया था।
    }

journal.window.stored.body.summary.oura.days.heartrate = { $from } से { $to } तक

journal.window.stored.body.summary.oura.days.other = Oura के दिन { $from } से { $to } तक

journal.window.stored.body.summary.oura.empty = - { $endpoint }: खाली, { $days } के लिए कुछ नहीं

journal.window.stored.body.summary.oura.failed = - { $endpoint }: विफल, { $error }

journal.window.stored.body.summary.oura.failed.part.way = - { $endpoint }: बीच में विफल रहा। { $through } तक पूरा पढ़ा, फिर { $error }

journal.window.stored.body.summary.oura.read.entries = { $quantity ->
    [one] - { $endpoint }: { $days } के लिए { $count } प्रविष्टि पढ़ी
   *[other] - { $endpoint }: { $days } के लिए { $count } प्रविष्टियाँ पढ़ीं
    }

journal.window.stored.body.summary.oura.read.heartrate = { $quantity ->
    [one] - { $endpoint }: { $days } के लिए { $count } रीडिंग पढ़ी
   *[other] - { $endpoint }: { $days } के लिए { $count } रीडिंग पढ़ीं
    }

journal.window.stored.body.summary.oura.refusal.documented = इसके लिए "{ $scope }" की अनुमति चाहिए। डेटा लाने के लिए Oura दोबारा कनेक्ट करें और अनुमति दें

journal.window.stored.body.summary.oura.refusal.named = Oura के मुताबिक इसके लिए { $scopes } की अनुमति चाहिए। डेटा लाने के लिए Oura दोबारा कनेक्ट करें और अनुमति दें

journal.window.stored.body.summary.oura.refusal.not.named = Oura ने यह नहीं बताया कि इसके लिए कौन-सी अनुमति चाहिए

journal.window.stored.body.summary.oura.refusal.said = Oura का जवाब: { $detail }

journal.window.stored.body.summary.oura.refused = - { $endpoint }: अनुमति नहीं मिली, { $why }

journal.window.stored.body.summary.oura.refused.part.way = - { $endpoint }: बीच में अनुमति नहीं मिली। { $through } तक पूरा पढ़ा, फिर { $why }

journal.window.stored.body.summary.oura.through.day = Oura का दिन { $day }

journal.window.stored.body.summary.overlapping.nights = इस इंपोर्ट में Oura की { $count } रातों का समय किसी दूसरी रात से मिलता है। हर रात Oura से मिली जानकारी के मुताबिक रखी जाती है। अगर Oura ने बदली हुई रात को नई रात के रूप में दर्ज किया है, तो दोनों दिखेंगी।

journal.window.stored.body.summary.placed.zone = दिन और समय { $zone } के हिसाब से रखे गए।

journal.window.stored.body.summary.refiled = { $quantity ->
    [one] आपके जर्नल के { $count } हिस्से में पहले से रिकॉर्ड थे। अब वे पुराने पहलू की जगह इस पहलू में रखे गए हैं।
   *[other] आपके जर्नल के { $count } हिस्सों में पहले से रिकॉर्ड थे। अब वे पुराने पहलू की जगह इस पहलू में रखे गए हैं।
    }

journal.window.stored.body.summary.replaced = यह इंपोर्ट पूरा होने से पहले बाद के एक इंपोर्ट ने इसकी जगह ले ली।

journal.window.stored.body.summary.retained.revisions = { $quantity ->
    [one] { $count } अपडेट की गई प्रविष्टि { $facets } में ही रही, जहाँ वह पहले से रखी थी।
   *[other] { $count } अपडेट की गई प्रविष्टियाँ { $facets } में ही रहीं, जहाँ वे पहले से रखी थीं।
    }

journal.window.stored.body.summary.section.couldnt.be.read = ## पढ़ा नहीं जा सका

journal.window.stored.body.summary.section.from.oura = ## Oura से

journal.window.stored.body.summary.section.held.back = ## अभी नहीं जोड़ा गया

journal.window.stored.body.summary.section.held.back.intro = अभी जोड़ा नहीं गया। हर आइटम जर्नल के ऐसे हिस्से में पहले से हो सकता है जिसे पढ़ा नहीं जा सका। अगले इंपोर्ट में फिर कोशिश होगी।

journal.window.stored.body.summary.section.not.read = ## नहीं पढ़ा गया

journal.window.stored.body.summary.section.not.saved.yet = ## अभी नहीं सहेजा गया

journal.window.stored.body.summary.section.not.written.in.full = ## पूरा नहीं लिखा गया

journal.window.stored.body.summary.section.not.written.in.full.intro = Oura ने इनके लिए जवाब दिया, लेकिन जर्नल सारा डेटा लिख नहीं सका।

journal.window.stored.body.summary.section.read = ## पढ़ा गया

journal.window.stored.body.summary.split.rows = { $quantity ->
    [one] उसी समयावधि की पुरानी प्रविष्टियों से { $count } नई प्रविष्टि अलग सहेजी गई, ताकि हर प्रविष्टि का अपना पहलू बना रहे।
   *[other] उसी समयावधि की पुरानी प्रविष्टियों से { $count } नई प्रविष्टियाँ अलग सहेजी गईं, ताकि हर प्रविष्टि का अपना पहलू बना रहे।
    }

journal.window.stored.body.summary.stage.end.before.start = शुरू होने से पहले खत्म हुआ

journal.window.stored.body.summary.stage.row.too.large = रखने के लिए बहुत बड़ा

journal.window.stored.body.summary.stage.span.too.long = बहुत लंबी समयावधि में फैला है

journal.window.stored.body.summary.stage.time = ऐसा समय नहीं जिसे जर्नल पढ़ सके

journal.window.stored.body.summary.stage.type = ऐसा प्रकार नहीं जिसे जर्नल पढ़ सके

journal.window.stored.body.summary.strava.added.and.updated = { $quantity ->
    [one] { $added }, और पिछले इंपोर्ट के बाद बदली { $updated } कसरत अपडेट हुई।
   *[other] { $added }, और पिछले इंपोर्ट के बाद बदली { $updated } कसरतें अपडेट हुईं।
    }

journal.window.stored.body.summary.strava.added.count = { $quantity ->
    [one] 1 कसरत जोड़ी गई
   *[other] { $count } कसरतें जोड़ी गईं
    }

journal.window.stored.body.summary.strava.added.none = कोई नई कसरत नहीं।

journal.window.stored.body.summary.strava.added.only = { $quantity ->
    [one] { $count } कसरत जोड़ी गई।
   *[other] { $count } कसरतें जोड़ी गईं।
    }

journal.window.stored.body.summary.strava.conversion.moves.open = { $quantity ->
    [one] { $count } रिकॉर्ड को दूसरी जगह ले जाने का काम अभी पूरा नहीं हुआ। अगली बार जर्नल शुरू होने पर फिर कोशिश होगी। उसके बाद रिकॉर्ड में बदलाव कर सकते हैं।
   *[other] { $count } रिकॉर्ड को दूसरी जगह ले जाने का काम अभी पूरा नहीं हुआ। अगली बार जर्नल शुरू होने पर फिर कोशिश होगी। उसके बाद रिकॉर्ड में बदलाव कर सकते हैं।
    }

journal.window.stored.body.summary.strava.conversion.no.workout = { $quantity ->
    [one] { $count } पुराना रिकॉर्ड वैसे ही रहा, क्योंकि जर्नल पुष्टि नहीं कर सका कि वह किस कसरत से जुड़ा था।
   *[other] { $count } पुराने रिकॉर्ड वैसे ही रहे, क्योंकि जर्नल पुष्टि नहीं कर सका कि वे किन कसरतों से जुड़े थे।
    }

journal.window.stored.body.summary.strava.conversion.waiting = कुछ पुरानी कसरतें अभी अपडेट नहीं हो सकीं। अगली बार जर्नल शुरू होने पर फिर कोशिश होगी।

journal.window.stored.body.summary.strava.facet.chosen = आपने इस इंपोर्ट के लिए { $facet } पहलू चुना।

journal.window.stored.body.summary.strava.facet.chosen.none = आपने इस इंपोर्ट के लिए कोई पहलू नहीं चुना: बिना पहलू की कसरत गतिविधियाँ व्यू पर नहीं दिखती, उससे किसी व्यक्ति या चीज़ की पहचान नहीं होती, और कुछ पहलुओं तक सीमित एजेंट उसे नहीं देख पाते। खोज और शरीर व्यू में वह फिर भी दिखती है।

journal.window.stored.body.summary.strava.facet.default = नई कसरतें { $facet } पहलू में रखी गई हैं, जिसे आपने Strava इंपोर्ट के लिए चुना था।

journal.window.stored.body.summary.strava.facet.unset = नई कसरतों का कोई पहलू नहीं है, क्योंकि इस इंपोर्ट के लिए कोई पहलू नहीं चुना गया और Strava इंपोर्ट के लिए कोई पहलू तय नहीं है, या जो तय है वह म्यूट है या मौजूद नहीं है: बिना पहलू की कसरत गतिविधियाँ व्यू पर नहीं दिखती, उससे किसी व्यक्ति या चीज़ की पहचान नहीं होती, और कुछ पहलुओं तक सीमित एजेंट उसे नहीं देख पाते। खोज और शरीर व्यू में वह फिर भी दिखती है।

journal.window.stored.body.summary.strava.filed = { $quantity ->
    [one] { $count } कसरत अब { $facet } में रखी गई है।
   *[other] { $count } कसरतें अब { $facet } में रखी गई हैं।
    }

journal.window.stored.body.summary.strava.filed.one.moved = 1 कसरत अब { $facet } में रखी गई है। वह दूसरे पहलू से यहाँ आई है।

journal.window.stored.body.summary.strava.filed.some.moved =
    { $quantity ->
        [one] 1 कसरत अब { $facet } में रखी गई है। इनमें से { $moved } दूसरे पहलू से आई।
       *[other] { $count } कसरतें अब { $facet } में रखी गई हैं। इनमें से { $moved } को दूसरे पहलू से यहाँ लाया गया।
    }

journal.window.stored.body.summary.strava.kept.filed = { $quantity ->
    [one] { $count } कसरत { $facet } में ही रही, जहाँ पहले से रखी थी।
   *[other] { $count } कसरतें { $facet } में ही रहीं, जहाँ पहले से रखी थीं।
    }

journal.window.stored.body.summary.strava.kept.sensed = { $quantity ->
    [one] { $count } कसरत जहाँ थी वहीं रही, क्योंकि वह गतिविधियाँ व्यू पर पहले से दिखती है।
   *[other] { $count } कसरतें जहाँ थीं वहीं रहीं, क्योंकि वे गतिविधियाँ व्यू पर पहले से दिखती हैं।
}

journal.window.stored.body.summary.strava.kept.unreadable = { $quantity ->
    [one] { $count } कसरत जहाँ थी वहीं रही, क्योंकि आपका जर्नल उसके दिन पर गतिविधियाँ व्यू में जो दर्ज है, उसे नहीं पढ़ सका। दोबारा इंपोर्ट करने पर फिर कोशिश होगी।
   *[other] { $count } कसरतें जहाँ थीं वहीं रहीं, क्योंकि आपका जर्नल उनके दिन पर गतिविधियाँ व्यू में जो दर्ज है, उसे नहीं पढ़ सका। दोबारा इंपोर्ट करने पर फिर कोशिश होगी।
}

journal.window.stored.body.summary.strava.listed.moved = { $quantity ->
    [one] { $count } कसरत { $facets } से इस इंपोर्ट के पहलू में गई।
   *[other] { $count } कसरतें { $facets } से इस इंपोर्ट के पहलू में गईं।
    }

journal.window.stored.body.summary.strava.listed.over.none.shown = { $quantity ->
    [one] पहले से रखी कोई कसरत दूसरी जगह नहीं गई। { $count } कसरत जाती, लेकिन आपको कोई कसरत दिखाई नहीं गई थी।
   *[other] पहले से रखी कोई कसरत दूसरी जगह नहीं गई। { $count } कसरतें जातीं, लेकिन आपको कोई कसरत दिखाई नहीं गई थी।
    }

journal.window.stored.body.summary.strava.listed.over.shown = { $quantity ->
    [one] पहले से रखी कोई कसरत दूसरी जगह नहीं गई। { $count } कसरत जाती, और आपको { $shown } बताया गया था।
   *[other] पहले से रखी कोई कसरत दूसरी जगह नहीं गई। { $count } कसरतें जातीं, और आपको { $shown } बताया गया था।
    }

journal.window.stored.body.summary.strava.names.cached = { $quantity ->
    [one] { $count } कसरत के शब्द पुराने इंपोर्ट में पढ़े गए थे।
   *[other] { $count } कसरतों के शब्द पुराने इंपोर्ट में पढ़े गए थे।
    }

journal.window.stored.body.summary.strava.names.created = { $quantity ->
    [one] आपकी कसरतों से { $count } व्यक्ति या चीज़ जोड़ी गई।
   *[other] आपकी कसरतों से { $count } लोग और चीज़ें जोड़ी गईं।
    }

journal.window.stored.body.summary.strava.names.elsewhere = { $quantity ->
    [one] { $count } कसरत के शब्द नहीं पढ़े गए, क्योंकि दूसरा इंपोर्ट अभी कसरतों के शब्द पढ़ रहा है। फिर इंपोर्ट करने पर इन्हें पढ़ा जाएगा।
   *[other] { $count } कसरतों के शब्द नहीं पढ़े गए, क्योंकि दूसरा इंपोर्ट अभी कसरतों के शब्द पढ़ रहा है। फिर इंपोर्ट करने पर इन्हें पढ़ा जाएगा।
    }

journal.window.stored.body.summary.strava.names.failed = { $quantity ->
    [one] { $count } कसरत पढ़ी नहीं जा सकी। फिर इंपोर्ट करने पर दोबारा कोशिश होगी।
   *[other] { $count } कसरतें पढ़ी नहीं जा सकीं। फिर इंपोर्ट करने पर दोबारा कोशिश होगी।
    }

journal.window.stored.body.summary.strava.names.none.created = इस बार कोई व्यक्ति या चीज़ नहीं जोड़ी गई।

journal.window.stored.body.summary.strava.names.promotion.unavailable = इस बार कोई व्यक्ति या चीज़ नहीं जोड़ी जा सकी, क्योंकि जर्नल आपके पहलू नहीं पढ़ सका। फिर इंपोर्ट करने पर दोबारा कोशिश होगी।

journal.window.stored.body.summary.strava.names.read = { $quantity ->
    [one] { $count } कसरत के अपने शब्द पढ़े गए, ताकि उनमें बताए गए लोग और उपकरण पहचाने जा सकें।
   *[other] { $count } कसरतों के अपने शब्द पढ़े गए, ताकि उनमें बताए गए लोग और उपकरण पहचाने जा सकें।
    }

journal.window.stored.body.summary.strava.names.set.aside = { $quantity ->
    [one] { $count } कसरत के शब्द नहीं पढ़े गए, क्योंकि वह म्यूट या हटाए गए पहलू में है। पहलू फिर चालू हो या कोई इंपोर्ट इसे दूसरे पहलू में रखे, तब शब्द पढ़े जाएँगे।
   *[other] { $count } कसरतों के शब्द नहीं पढ़े गए, क्योंकि वे म्यूट या हटाए गए पहलू में हैं। पहलू फिर चालू हो या कोई इंपोर्ट उन्हें दूसरे पहलू में रखे, तब शब्द पढ़े जाएँगे।
    }

journal.window.stored.body.summary.strava.names.store.unavailable = जर्नल आपकी कसरतों से निकाली जानकारी खोल या सहेज नहीं सका। इसलिए इस बार उनमें बताए गए सभी लोग या उपकरण पढ़े या जोड़े नहीं गए। फिर इंपोर्ट करने पर दोबारा कोशिश होगी।

journal.window.stored.body.summary.strava.names.waiting.lane = { $quantity ->
    [one] इस बार { $count } कसरत के शब्द नहीं पढ़े गए। ऐसा कोई विश्लेषण सेट अप नहीं है जिसे उन्हें पढ़ने की अनुमति हो। वह सेट अप होने के बाद फिर इंपोर्ट करने पर शब्द पढ़े जाएँगे।
   *[other] इस बार { $count } कसरतों के शब्द नहीं पढ़े गए। ऐसा कोई विश्लेषण सेट अप नहीं है जिसे उन्हें पढ़ने की अनुमति हो। वह सेट अप होने के बाद फिर इंपोर्ट करने पर शब्द पढ़े जाएँगे।
    }

journal.window.stored.body.summary.strava.names.waiting.no.condition = { $quantity ->
    [one] इस बार { $count } कसरत के शब्द नहीं पढ़े गए। जर्नल प्रोसेसिंग के तय समय की प्रतीक्षा करता है और कोई समय तय नहीं है। समय तय करके फिर इंपोर्ट करने पर शब्द पढ़े जाएँगे।
   *[other] इस बार { $count } कसरतों के शब्द नहीं पढ़े गए। जर्नल प्रोसेसिंग के तय समय की प्रतीक्षा करता है और कोई समय तय नहीं है। समय तय करके फिर इंपोर्ट करने पर शब्द पढ़े जाएँगे।
    }

journal.window.stored.body.summary.strava.names.waiting.settings = { $quantity ->
    [one] इस बार { $count } कसरत के शब्द नहीं पढ़े गए, क्योंकि जर्नल की सेटिंग्स पढ़ी नहीं जा सकीं। फिर इंपोर्ट करने पर शब्द पढ़े जाएँगे।
   *[other] इस बार { $count } कसरतों के शब्द नहीं पढ़े गए, क्योंकि जर्नल की सेटिंग्स पढ़ी नहीं जा सकीं। फिर इंपोर्ट करने पर शब्द पढ़े जाएँगे।
    }

journal.window.stored.body.summary.strava.names.waiting.stopped = { $quantity ->
    [one] इस बार { $count } कसरत के शब्द नहीं पढ़े गए। फिर इंपोर्ट करने पर पढ़े जाएँगे।
   *[other] इस बार { $count } कसरतों के शब्द नहीं पढ़े गए। फिर इंपोर्ट करने पर पढ़े जाएँगे।
    }

journal.window.stored.body.summary.strava.names.waiting.window = { $quantity ->
    [one] इस बार { $count } कसरत के शब्द नहीं पढ़े गए। प्रोसेसिंग के तय समय में इंपोर्ट करने पर शब्द पढ़े जाएँगे।
   *[other] इस बार { $count } कसरतों के शब्द नहीं पढ़े गए। प्रोसेसिंग के तय समय में इंपोर्ट करने पर शब्द पढ़े जाएँगे।
    }

journal.window.stored.body.summary.strava.records.no.facet = { $quantity ->
    [one] { $count } कसरत का कोई पहलू नहीं है, इसलिए वह गतिविधियाँ व्यू पर नहीं दिखती।
   *[other] { $count } कसरतों का कोई पहलू नहीं है, इसलिए वे गतिविधियाँ व्यू पर नहीं दिखतीं।
}

journal.window.stored.body.summary.strava.records.refused = इस बार सभी कसरतें गतिविधियाँ व्यू पर नहीं दिखाई जा सकीं। दोबारा इंपोर्ट करने पर फिर कोशिश होगी।

journal.window.stored.body.summary.strava.records.written = { $quantity ->
    [one] { $count } कसरत अब अपने दिन के लिए गतिविधियाँ व्यू पर दिखती है।
   *[other] { $count } कसरतें अब अपने दिनों के लिए गतिविधियाँ व्यू पर दिखती हैं।
}

journal.window.stored.body.summary.strava.replaced = { $quantity ->
    [one] { $count } कसरत फिर सही समय पर रखी गई। जर्नल के पुराने वर्शन ने उसे गलत समय पर रखा था।
   *[other] { $count } कसरतें फिर सही समय पर रखी गईं। जर्नल के पुराने वर्शन ने उन्हें गलत समय पर रखा था।
    }

journal.window.stored.body.summary.strava.section.activities = ## गतिविधियाँ

journal.window.stored.body.summary.strava.section.facet = ## पहलू

journal.window.stored.body.summary.strava.section.people.and.gear = ## लोग और उपकरण

journal.window.stored.body.summary.strava.updated.only = { $quantity ->
    [one] कोई नई कसरत नहीं। पिछले इंपोर्ट के बाद बदली 1 कसरत अपडेट हुई।
   *[other] कोई नई कसरत नहीं। पिछले इंपोर्ट के बाद बदली { $updated } कसरतें अपडेट हुईं।
    }

journal.window.stored.body.summary.took.facet = { $quantity ->
    [one] जर्नल के { $count } हिस्से को उसमें आई Oura प्रविष्टि का पहलू मिला। अब उस हिस्से का डेटा उस पहलू में पढ़ा जा सकता है।
   *[other] जर्नल के { $count } हिस्सों में से हर एक को उसमें आई Oura प्रविष्टि का पहलू मिला। अब उन हिस्सों का डेटा उस पहलू में पढ़ा जा सकता है।
    }

journal.window.stored.body.summary.unsure.bullet = { $quantity ->
    [one] - { $endpoint }: { $count } नहीं जोड़ा गया। जर्नल नहीं बता सकता कि वह { $days } से मिटाए गए डेटा में था या नहीं
   *[other] - { $endpoint }: { $count } नहीं जोड़े गए। जर्नल नहीं बता सकता कि वे { $days } से मिटाए गए डेटा में थे या नहीं
    }

journal.window.stored.body.summary.windows.count =
    { $quantity ->
        [one] आपके जर्नल का { $count } हिस्सा
       *[other] आपके जर्नल के { $count } हिस्से
    }

journal.window.stored.daylio.activities.line = { $daylio } में गतिविधियाँ · { $activities }

journal.window.stored.daylio.field = { $name }: { $value }

journal.window.stored.daylio.mood.line = { $daylio } में मूड · { $mood }

journal.window.stored.document.calls.count =
    { $quantity ->
        [one] मॉडल को { $count } कॉल
       *[other] मॉडल को { $count } कॉल
    }

journal.window.stored.document.date = **तारीख:** { $date } ({ $source })

journal.window.stored.document.engine.unknown = मालूम नहीं

journal.window.stored.document.extraction = **निकाला गया डेटा:** { $engine } — टेक्स्ट लेयर: { $text_layer }, मॉडल ने निकाला: { $model_extracted }, { $pages } में से उपलब्ध नहीं: { $unavailable }, इमेज का वर्णन: { $image_described }, { $model_calls }

journal.window.stored.document.extraction.recognized = **निकाला गया डेटा:** { $engine } — टेक्स्ट लेयर: { $text_layer }, पहचाना गया टेक्स्ट: { $recognized }, मॉडल ने निकाला: { $model_extracted }, { $pages } में से उपलब्ध नहीं: { $unavailable }, इमेज का वर्णन: { $image_described }, { $model_calls }

journal.window.stored.document.marker.image.description = > [इमेज का वर्णन — मॉडल ने बनाया]

journal.window.stored.document.marker.image.description.raster = > [इमेज का वर्णन — मॉडल ने बनाया, मूल प्रति: { $path }]

journal.window.stored.document.marker.image.description.unavailable.no.raster = > [इमेज का वर्णन उपलब्ध नहीं — { $reason }, पेज की इमेज नहीं बन सकी]

journal.window.stored.document.marker.image.description.unavailable.raster = > [इमेज का वर्णन उपलब्ध नहीं — { $reason }, पेज की इमेज { $path } पर रखी है]

journal.window.stored.document.marker.image.description.unavailable.stripped = > [इमेज का वर्णन उपलब्ध नहीं — { $reason }]

journal.window.stored.document.marker.model.extracted = > [मॉडल ने पेज की इमेज से निकाला — गलतियाँ हो सकती हैं]

journal.window.stored.document.marker.model.extracted.raster = > [मॉडल ने पेज की इमेज से निकाला — गलतियाँ हो सकती हैं, मूल प्रति: { $path }]

journal.window.stored.document.marker.page.text.unavailable.no.raster = > [पेज का टेक्स्ट उपलब्ध नहीं — { $reason }, पेज की इमेज नहीं बन सकी]

journal.window.stored.document.marker.page.text.unavailable.raster = > [पेज का टेक्स्ट उपलब्ध नहीं — { $reason }, पेज की इमेज { $path } पर रखी है]

journal.window.stored.document.marker.page.text.unavailable.stripped = > [पेज का टेक्स्ट उपलब्ध नहीं — { $reason }]

journal.window.stored.document.page.heading = ## पेज { $page }

journal.window.stored.document.pages = **पेज:** { $count }

journal.window.stored.document.pages.count =
    { $quantity ->
        [one] { $count } पेज
       *[other] { $count } पेज
    }

journal.window.stored.document.type = **प्रकार:** दस्तावेज़

journal.window.stored.document.worker.warnings = **प्रोसेसिंग टूल की चेतावनियाँ:**

journal.window.stored.event.all.day.multi = { $quantity ->
    [one] **{ $date }** ({ $days } दिन)
   *[other] **{ $date }** ({ $days } दिन)
    }

journal.window.stored.event.all.day.single = **{ $date }** (पूरे दिन)

journal.window.stored.event.preview.all.day = पूरे दिन

journal.window.stored.event.preview.days = { $quantity ->
    [one] { $days } दिन
   *[other] { $days } दिन
    }

journal.window.stored.event.repeats = दोहराव: { $rule }

journal.window.stored.event.rrule.count =
    { $quantity ->
        [one] { $base }, { $count } बार
       *[other] { $base }, { $count } बार
    }

journal.window.stored.event.rrule.daily = हर दिन

journal.window.stored.event.rrule.every.days = हर { $interval } दिन

journal.window.stored.event.rrule.every.months = हर { $interval } महीने

journal.window.stored.event.rrule.every.weeks = हर { $interval } हफ़्ते

journal.window.stored.event.rrule.every.years = हर { $interval } साल

journal.window.stored.event.rrule.in.months = { $base }, { $months } में

journal.window.stored.event.rrule.month.apr = अप्रैल

journal.window.stored.event.rrule.month.aug = अगस्त

journal.window.stored.event.rrule.month.dec = दिसंबर

journal.window.stored.event.rrule.month.feb = फ़रवरी

journal.window.stored.event.rrule.month.jan = जनवरी

journal.window.stored.event.rrule.month.jul = जुलाई

journal.window.stored.event.rrule.month.jun = जून

journal.window.stored.event.rrule.month.mar = मार्च

journal.window.stored.event.rrule.month.may = मई

journal.window.stored.event.rrule.month.nov = नवंबर

journal.window.stored.event.rrule.month.oct = अक्टूबर

journal.window.stored.event.rrule.month.sep = सितंबर

journal.window.stored.event.rrule.monthly = हर महीने

journal.window.stored.event.rrule.on.days = { $base }, { $days } को

journal.window.stored.event.rrule.on.monthday = { $base }, महीने की तारीख { $days } को

journal.window.stored.event.rrule.until = { $base }, { $until } तक

journal.window.stored.event.rrule.weekday.fri = शुक्र

journal.window.stored.event.rrule.weekday.mon = सोम

journal.window.stored.event.rrule.weekday.sat = शनि

journal.window.stored.event.rrule.weekday.sun = रवि

journal.window.stored.event.rrule.weekday.thu = गुरु

journal.window.stored.event.rrule.weekday.tue = मंगल

journal.window.stored.event.rrule.weekday.wed = बुध

journal.window.stored.event.rrule.weekly = हर हफ़्ते

journal.window.stored.event.rrule.yearly = हर साल

journal.window.stored.event.timed.duration = **{ $when }** ({ $minutes } मिनट)

journal.window.stored.event.where = कहाँ: { $location }

journal.window.stored.event.with = साथ में: { $names }

journal.window.stored.evernote.attachment.missing = इस एक्सपोर्ट में एक अटैचमेंट मौजूद नहीं है।

journal.window.stored.evernote.attachment.oversized = एक अटैचमेंट 25 MB से बड़ा है, इसलिए उसे शामिल नहीं किया गया।

journal.window.stored.evernote.attachment.unmatched = एक अटैचमेंट इस नोट से मेल नहीं खाता था, इसलिए उसे शामिल नहीं किया गया।

journal.window.stored.evernote.author = लेखक: { $author }

journal.window.stored.evernote.encrypted = इस नोट का एक हिस्सा Evernote में एन्क्रिप्टेड है। वह यहाँ नहीं लाया गया।

journal.window.stored.evernote.tags = टैग: { $tags }

journal.window.stored.evernote.task.due = { $title }, नियत तारीख { $due }

journal.window.stored.evernote.url = URL: { $url }

journal.window.stored.image.caption = **कैप्शन:**

journal.window.stored.image.date = **तारीख:** { $date }

journal.window.stored.image.description.header = > [इमेज का वर्णन — मॉडल ने बनाया]

journal.window.stored.image.description.unavailable = > उपलब्ध नहीं — { $reason }

journal.window.stored.image.dimensions = **आयाम:** { $width }×{ $height }

journal.window.stored.image.entry.numbered = { $title } (फ़ोटो { $index })

journal.window.stored.image.entry.untitled = { $source } · { $date }

journal.window.stored.image.format = **फ़ॉर्मैट:** { $format }

journal.window.stored.image.type = **प्रकार:** इमेज

journal.window.import.takeoutphotos.action.cancel = इंपोर्ट रद्द करें
journal.window.import.takeoutphotos.action.confirm = { $quantity ->
    [one] { $display } फ़ोटो लाएँ
   *[other] { $display } फ़ोटो लाएँ
}
journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
    [one] बाकी { $display } फ़ोटो लाएँ
   *[other] बाकी { $display } फ़ोटो लाएँ
}
journal.window.import.takeoutphotos.action.finish = इंपोर्ट पूरा करें
journal.window.import.takeoutphotos.action.tryagain = फिर कोशिश करें
journal.window.import.takeoutphotos.action.viewimport = यह इंपोर्ट देखें
journal.window.import.takeoutphotos.back = इंपोर्ट पर वापस
journal.window.import.takeoutphotos.cancelled.heading = इंपोर्ट रद्द किया गया
journal.window.import.takeoutphotos.cancelled.nomore = अब और फ़ोटो नहीं आएँगी। आपका एक्सपोर्ट जहाँ है वहीं रहता है।
journal.window.import.takeoutphotos.cancelled.none = आपके जर्नल में कुछ नहीं जोड़ा गया। आपका एक्सपोर्ट जहाँ है वहीं रहता है।
journal.window.import.takeoutphotos.checked = { $quantity ->
    [one] { $display } फ़ोटो अपनी जगह पर ही जाँची गई।
   *[other] { $display } फ़ोटो अपनी जगह पर ही जाँची गईं।
}
journal.window.import.takeoutphotos.confirmed.body = पुष्टि हो गई। आपके कंप्यूटर पर मौजूद solstone ऐप अब आपकी चुनी गई फ़ोटो ला सकता है। प्रगति देखने के लिए solstone ऐप पर लौटें। आपका एक्सपोर्ट आपकी मुख्य कॉपी के रूप में जहाँ है वहीं रहता है।
journal.window.import.takeoutphotos.confirmed.bodydevice = पुष्टि हो गई। डिवाइस ({ $device }) पर मौजूद solstone ऐप अब आपकी चुनी गई फ़ोटो ला सकता है। प्रगति देखने के लिए solstone ऐप पर लौटें। आपका एक्सपोर्ट आपकी मुख्य कॉपी के रूप में जहाँ है वहीं रहता है।
journal.window.import.takeoutphotos.confirmed.heading = आपकी Google Takeout फ़ोटो लाई जा रही हैं
journal.window.import.takeoutphotos.confirmed.waitingclaim = solstone ऐप के उन्हें लाना शुरू करने की प्रतीक्षा है।
journal.window.import.takeoutphotos.fromdevice = डिवाइस ({ $device }) से
journal.window.import.takeoutphotos.heading = Google Takeout फ़ोटो की समीक्षा करें
journal.window.import.takeoutphotos.heading.finish = Google Takeout फ़ोटो का इंपोर्ट पूरा करें
journal.window.import.takeoutphotos.heading.resuming = बाकी Google Takeout फ़ोटो की पुष्टि करें
journal.window.import.takeoutphotos.idle.body = अपने कंप्यूटर पर solstone ऐप में इंपोर्ट से स्कैन शुरू करें, फिर वहाँ से समीक्षा का लिंक खोलें।
journal.window.import.takeoutphotos.idle.heading = समीक्षा की प्रतीक्षा में कोई Google Takeout फ़ोटो नहीं
journal.window.import.takeoutphotos.leftout.ambiguous = अस्पष्ट तारीख या मेल
journal.window.import.takeoutphotos.leftout.busymoments = व्यस्त पलों में अतिरिक्त शॉट
journal.window.import.takeoutphotos.leftout.footer = शामिल न किए गए किसी भी आइटम की फ़ोटो सामग्री नहीं रखी जाती। आपके एक्सपोर्ट में कोई बदलाव नहीं होता।
journal.window.import.takeoutphotos.leftout.localdups = इस एक्सपोर्ट में डुप्लिकेट कॉपियाँ
journal.window.import.takeoutphotos.leftout.localdupsnote = एक्सपोर्ट के अंदर की अतिरिक्त कॉपियाँ स्थानीय रूप से समेट दी गईं
journal.window.import.takeoutphotos.leftout.neardups = लगभग एक जैसी फ़ोटो
journal.window.import.takeoutphotos.leftout.noise = शामिल न की गई अन्य फ़ोटो
journal.window.import.takeoutphotos.leftout.other = शामिल न किए गए अन्य आइटम
journal.window.import.takeoutphotos.leftout.outsiderange = तारीखों की चुनी गई सीमा से बाहर
journal.window.import.takeoutphotos.leftout.rejected = ट्रैश में या बाहर रखे गए
journal.window.import.takeoutphotos.leftout.screenshots = स्क्रीनशॉट
journal.window.import.takeoutphotos.leftout.shared = साझा फ़ोटो
journal.window.import.takeoutphotos.leftout.sharednote = साझा या पार्टनर की फ़ोटो जिन्हें आपने पसंदीदा नहीं बनाया
journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
    [one] { $display } आइटम शामिल नहीं
   *[other] { $display } आइटम शामिल नहीं
}
journal.window.import.takeoutphotos.leftout.uncertain = अनिश्चित स्रोत या विवरण
journal.window.import.takeoutphotos.leftout.undated = खींचने की तारीख नहीं
journal.window.import.takeoutphotos.leftout.undatednote = जिन आइटमों के खींचे जाने की भरोसेमंद तारीख नहीं है, वे बाहर रहते हैं
journal.window.import.takeoutphotos.leftout.unreadable = न पढ़े जा सकने वाले आइटम
journal.window.import.takeoutphotos.leftout.unsupportedformat = असमर्थित फ़ॉर्मैट वाली फ़ोटो
journal.window.import.takeoutphotos.leftout.unsupportedformatnote = JPEG और PNG के अलावा अन्य फ़ॉर्मैट, जैसे HEIC
journal.window.import.takeoutphotos.leftout.videos = वीडियो
journal.window.import.takeoutphotos.localdups = { $quantity ->
    [one] इस एक्सपोर्ट के अंदर की { $display } डुप्लिकेट कॉपी स्थानीय रूप से समेट दी गई।
   *[other] इस एक्सपोर्ट के अंदर की { $display } डुप्लिकेट कॉपियाँ स्थानीय रूप से समेट दी गईं।
}
journal.window.import.takeoutphotos.pinnedrange = आपके पिछले चुनाव से तारीखों की सीमा यही रखी गई है: { $range }।
journal.window.import.takeoutphotos.range.all = सब कुछ
journal.window.import.takeoutphotos.range.allsince = सब कुछ ({ $earliest } से)
journal.window.import.takeoutphotos.range.empty = तारीखों की इस सीमा में कोई चुनी गई फ़ोटो नहीं है। फ़ोटो लाने के लिए बड़ी सीमा चुनें।
journal.window.import.takeoutphotos.range.heading = किन तारीखों की फ़ोटो लानी हैं
journal.window.import.takeoutphotos.range.oneyear = बीते 12 महीने
journal.window.import.takeoutphotos.range.sixmonths = पिछले 6 महीने
journal.window.import.takeoutphotos.range.thirtydays = पिछले 30 दिन
journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
    [one] चुनी गई { $display } फ़ोटो पहले आपके जर्नल में शामिल नहीं की गई थी और बाहर ही रही।
   *[other] चुनी गई { $display } फ़ोटो पहले आपके जर्नल में शामिल नहीं की गई थीं और बाहर ही रहीं।
}
journal.window.import.takeoutphotos.recap.matched = { $quantity ->
    [one] चुनी गई { $display } फ़ोटो आपके जर्नल में पहले से मौजूद फ़ोटो से मेल खाई और लिंक रहती है।
   *[other] चुनी गई { $display } फ़ोटो आपके जर्नल में पहले से मौजूद फ़ोटो से मेल खाईं और लिंक रहती हैं।
}
journal.window.import.takeoutphotos.recap.received = { $quantity ->
    [one] { $display } फ़ोटो आपके जर्नल में पहले ही आ गई है और वहीं रहती है।
   *[other] { $display } फ़ोटो आपके जर्नल में पहले ही आ गई हैं और वहीं रहती हैं।
}
journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
    [one] चुनी गई { $display } फ़ोटो पहले आपके जर्नल से हटाई गई थी और बाहर ही रही।
   *[other] चुनी गई { $display } फ़ोटो पहले आपके जर्नल से हटाई गई थीं और बाहर ही रहीं।
}
journal.window.import.takeoutphotos.resuming.lostack = चुनी गई सभी फ़ोटो का हिसाब आपके जर्नल में पहले ही हो चुका है। और फ़ोटो भेजे बिना यह इंपोर्ट पूरा करने के लिए पुष्टि करें।
journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
    [one] { $display } फ़ोटो लाना बाकी है।
   *[other] { $display } फ़ोटो लानी बाकी हैं।
}
journal.window.import.takeoutphotos.stale.body = हो सकता है यह समीक्षा पूरी हो गई हो, रद्द कर दी गई हो या इसकी समय सीमा पूरी हो गई हो। अपने कंप्यूटर पर solstone ऐप में इंपोर्ट से स्कैन शुरू करें या फिर से स्कैन करें।
journal.window.import.takeoutphotos.stale.heading = समीक्षा का यह लिंक अब सक्रिय नहीं है
journal.window.import.takeoutphotos.stalenotice = यह समीक्षा बदल गई है, इसलिए सबसे ताज़ा गिनती नीचे दिखाई गई है।
journal.window.import.takeoutphotos.summary.plain = { $quantity ->
    [one] आपके जर्नल ने { $display } यादगार फ़ोटो चुनी।
   *[other] आपके जर्नल ने { $display } यादगार फ़ोटो चुनीं।
}
journal.window.import.takeoutphotos.summary.single = { $quantity ->
    [one] आपके जर्नल ने { $display } यादगार फ़ोटो चुनी ({ $date })।
   *[other] आपके जर्नल ने { $display } यादगार फ़ोटो चुनीं ({ $date })।
}
journal.window.import.takeoutphotos.summary.span = आपके जर्नल ने { $display } यादगार फ़ोटो चुनीं ({ $earliest } से { $latest } तक)।
journal.window.import.takeoutphotos.tgznote = पुष्टि करने के बाद आपके कंप्यूटर पर TGZ आर्काइव को स्थानीय रूप से दूसरी बार पढ़ना पड़ता है।
journal.window.import.takeoutphotos.thinkingnotsetup = विश्लेषण अभी सेट अप नहीं है। ये फ़ोटो अभी भी आ सकती हैं और विवरण तैयार होने की प्रतीक्षा में रह सकती हैं।
journal.window.import.takeoutphotos.unavailable.body = आपके जर्नल में अभी Google Takeout फ़ोटो की समीक्षा की सुविधा उपलब्ध नहीं है। अपना जर्नल अपडेट करें, फिर अपने कंप्यूटर पर solstone ऐप में इंपोर्ट से स्कैन शुरू करें।
journal.window.import.takeoutphotos.unavailable.heading = Google Takeout फ़ोटो की समीक्षा करने के लिए अपना जर्नल अपडेट करें
journal.window.import.takeoutphotos.units.days = { $quantity ->
    [one] { $display } दिन
   *[other] { $display } दिन
}
journal.window.import.takeoutphotos.units.gloss = हर नई फ़ोटो का विवरण एक बार तैयार होता है, ताकि उसे खोज सकें। जब आपके जर्नल में पहले से मौजूद बिल्कुल एक जैसी कॉपी से मेल मिलता है, तो फ़ोटो के आने पर जर्नल उसे बिना दूसरी कॉपी जोड़े लिंक कर देता है। हाल के दिनों के बाद पुराने दिनों की प्रोसेसिंग होती है, सबसे नए से शुरू करके। आपका एक्सपोर्ट आपकी मुख्य कॉपी के रूप में जहाँ है वहीं रहता है।
journal.window.import.takeoutphotos.units.heading = इस इंपोर्ट से किसकी प्रोसेसिंग होगी
journal.window.import.takeoutphotos.units.photos = { $quantity ->
    [one] { $display } फ़ोटो
   *[other] { $display } फ़ोटो
}
journal.window.import.takeoutphotos.units.segments = { $quantity ->
    [one] ~{ $display } खंड
   *[other] ~{ $display } खंड
}
journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
    [one] ~{ $display } विश्लेषण चरण
   *[other] ~{ $display } विश्लेषण चरण
}
journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
    [one] स्कैन के दौरान { $display } आइटम पढ़ा नहीं जा सका और छोड़ दिया गया।
   *[other] स्कैन के दौरान { $display } आइटम पढ़े नहीं जा सके और छोड़ दिए गए।
}
journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
    [one] स्कैन के दौरान असमर्थित फ़ॉर्मैट वाली { $display } फ़ोटो छोड़ दी गई।
   *[other] स्कैन के दौरान असमर्थित फ़ॉर्मैट वाली { $display } फ़ोटो छोड़ दी गईं।
}
journal.window.import.takeoutphotos.updateerror = इस समीक्षा को अपडेट करने के लिए आपके जर्नल से कनेक्शन नहीं बन सका। फिर कोशिश करें।
journal.window.import.status.stage.detect = फ़ाइल की जाँच
journal.window.import.status.stage.unknown = प्रोसेसिंग
journal.window.import.strings.stage.stage = चरण
journal.window.import.status.failed.line.execution = फ़ाइल की प्रोसेसिंग के दौरान विफल रहा
journal.window.import.status.failed.line.publication = आपके जर्नल में सहेजते समय विफल रहा
journal.window.import.status.unconfirmed.line.publication = आपके जर्नल में सहेजे जाने की पुष्टि नहीं हो सकी
journal.window.import.status.unconfirmed.line.finalization = पूरा होने की पुष्टि नहीं हो सकी
journal.window.import.status.failed.line.timeout = पूरा होने से पहले समय सीमा पूरी हो गई
journal.window.import.status.unconfirmed.line.timeout = पुष्टि के बिना समय सीमा पूरी हो गई
journal.window.import.status.unconfirmed.line.interrupted = पूरा होने से पहले बीच में रुका
journal.window.import.status.unavailable.line.storage = सहेजी गई स्थिति जाँची नहीं जा सकी
journal.window.import.status.failed.line.detect = फ़ाइल की जाँच के दौरान विफल रहा
journal.window.import.detail.failed.lead.execution = फ़ाइल की प्रोसेसिंग के दौरान यह इंपोर्ट विफल रहा।
journal.window.import.detail.failed.lead.publication = आपके जर्नल में सहेजते समय यह इंपोर्ट विफल रहा।
journal.window.import.detail.unconfirmed.lead.publication = आपका जर्नल पुष्टि नहीं कर सका कि इस इंपोर्ट को सहेजने का काम पूरा हुआ।
journal.window.import.detail.unconfirmed.lead.finalization = आपका जर्नल पुष्टि नहीं कर सका कि यह इंपोर्ट पूरा हुआ।
journal.window.import.detail.failed.lead.timeout = पूरा होने से पहले इस इंपोर्ट की समय सीमा पूरी हो गई।
journal.window.import.detail.unconfirmed.lead.timeout = आपका जर्नल यह पुष्टि कर पाता कि यह इंपोर्ट पूरा हुआ, उससे पहले ही समय सीमा पूरी हो गई।
journal.window.import.detail.unconfirmed.lead.interrupted = पूरा होने से पहले यह इंपोर्ट बीच में रुक गया।
journal.window.import.detail.unavailable.lead.storage = आपका जर्नल इस इंपोर्ट की सहेजी गई स्थिति नहीं जाँच सका।
journal.window.import.detail.failed.lead.detect = फ़ाइल की जाँच के दौरान यह इंपोर्ट विफल रहा।
journal.window.import.detail.failed.lead.generic = प्रोसेसिंग के दौरान यह इंपोर्ट विफल रहा।
journal.window.import.detail.outcome.next.execution = जाँचें कि फ़ाइल सामान्य रूप से खुलती है और समर्थित फ़ॉर्मैट में है, और इसे फिर से इंपोर्ट करने से पहले अपना जर्नल जाँचें।
journal.window.import.detail.outcome.next.detect = जाँचें कि फ़ाइल सामान्य रूप से खुलती है और समर्थित फ़ॉर्मैट में है, फिर इसे फिर से इंपोर्ट करने की कोशिश करें।
journal.window.import.detail.outcome.next.publication.failed = जाँचें कि आपके जर्नल में खाली जगह है, और इसे फिर से इंपोर्ट करने से पहले जाँचें कि इस फ़ाइल से कुछ पहले से वहाँ मौजूद है या नहीं।
journal.window.import.detail.outcome.next.check.before.reimport = इसे फिर से इंपोर्ट करने से पहले अपना जर्नल जाँचें कि इस फ़ाइल से कुछ पहले से वहाँ मौजूद है या नहीं।
journal.window.import.detail.outcome.next.timeout = फिर कोशिश करने से पहले अपना जर्नल जाँचें कि इस फ़ाइल से कुछ पहले से वहाँ मौजूद है या नहीं।
journal.window.import.detail.outcome.next.interrupted = यह इंपोर्ट चलते समय आपका जर्नल शायद फिर शुरू हुआ था। इसे फिर से इंपोर्ट करने से पहले जाँचें कि इस फ़ाइल से कुछ पहले से वहाँ मौजूद है या नहीं।
journal.window.import.detail.outcome.next.reload.or.check = यह पेज फिर लोड करें, या यह देखने के लिए अपना जर्नल जाँचें कि इस फ़ाइल से कुछ पहले से वहाँ मौजूद है या नहीं।
journal.window.import.detail.outcome.next.failed.generic = फ़ाइल और अपना जर्नल जाँचें, फिर इसे फिर से इंपोर्ट करने की कोशिश करें।
journal.window.import.link.label.view.import.details = इंपोर्ट का विवरण देखें
journal.window.backup.history.details = इस बैकअप के बारे में
journal.window.backup.verification.passed = जाँचे गए डेटा में कोई समस्या नहीं मिली

journal.window.import.history.label.added = जोड़ा गया

journal.window.backup.copy.operation.reason.labels.backup.running = बैकअप का एक काम चल रहा है, इसलिए कुछ भी बंद नहीं किया गया और न ही मिटाया गया। इसके पूरा होने की प्रतीक्षा करें, फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.teardown.not.started = आपका बैकअप बंद करने और मिटाने का काम शुरू नहीं हो सका। बैकअप में कोई बदलाव नहीं किया गया। फिर कोशिश करें, और अगर यह अब भी शुरू न हो, तो मदद लें।

journal.window.backup.copy.operation.reason.labels.teardown.partial = आपका बैकअप बंद करने और मिटाने का काम बीच में रुक गया, इसलिए हो सकता है इसका कुछ हिस्सा या पूरा बैकअप मिट गया हो। अगर बैकअप अब भी चालू है, तो पूरा करने के लिए फिर कोशिश करें। अगर यह फिर रुक जाए, तो मदद लें।

journal.window.import.detail.merge.entities.created = { $quantity ->
    [one] { $count } बनाई गई
   *[other] { $count } बनाई गईं
    }

journal.window.import.detail.merge.entities.merged = { $quantity ->
    [one] { $count } मिलाई गई
   *[other] { $count } मिलाई गईं
    }

journal.window.import.detail.merge.facets.created = { $quantity ->
    [one] { $count } बनाया गया
   *[other] { $count } बनाए गए
    }

journal.window.import.detail.merge.facets.merged = { $quantity ->
    [one] { $count } मिलाया गया
   *[other] { $count } मिलाए गए
    }

journal.window.import.detail.merge.imports.copied = { $quantity ->
    [one] { $count } कॉपी किया गया
   *[other] { $count } कॉपी किए गए
    }

journal.window.import.detail.merge.imports.skipped = { $quantity ->
    [one] { $count } छोड़ा गया
   *[other] { $count } छोड़े गए
    }

journal.window.stored.body.summary.retained.unfiled = { $quantity ->
    [one] { $count } अपडेट की गई प्रविष्टि बिना किसी पहलू के रही।
   *[other] { $count } अपडेट की गई प्रविष्टियाँ बिना किसी पहलू के रहीं।
    }

journal.window.stored.body.summary.strava.kept.unfiled = { $quantity ->
    [one] { $count } कसरत बिना किसी पहलू के रही।
   *[other] { $count } कसरतें बिना किसी पहलू के रहीं।
    }

journal.window.stored.event.rrule.nth.fri = { $position ->
    [first] पहले शुक्रवार
    [second] दूसरे शुक्रवार
    [third] तीसरे शुक्रवार
    [fourth] चौथे शुक्रवार
    [fifth] पाँचवें शुक्रवार
   *[last] आखिरी शुक्रवार
    }

journal.window.stored.event.rrule.nth.mon = { $position ->
    [first] पहले सोमवार
    [second] दूसरे सोमवार
    [third] तीसरे सोमवार
    [fourth] चौथे सोमवार
    [fifth] पाँचवें सोमवार
   *[last] आखिरी सोमवार
    }

journal.window.stored.event.rrule.nth.sat = { $position ->
    [first] पहले शनिवार
    [second] दूसरे शनिवार
    [third] तीसरे शनिवार
    [fourth] चौथे शनिवार
    [fifth] पाँचवें शनिवार
   *[last] आखिरी शनिवार
    }

journal.window.stored.event.rrule.nth.sun = { $position ->
    [first] पहले रविवार
    [second] दूसरे रविवार
    [third] तीसरे रविवार
    [fourth] चौथे रविवार
    [fifth] पाँचवें रविवार
   *[last] आखिरी रविवार
    }

journal.window.stored.event.rrule.nth.thu = { $position ->
    [first] पहले गुरुवार
    [second] दूसरे गुरुवार
    [third] तीसरे गुरुवार
    [fourth] चौथे गुरुवार
    [fifth] पाँचवें गुरुवार
   *[last] आखिरी गुरुवार
    }

journal.window.stored.event.rrule.nth.tue = { $position ->
    [first] पहले मंगलवार
    [second] दूसरे मंगलवार
    [third] तीसरे मंगलवार
    [fourth] चौथे मंगलवार
    [fifth] पाँचवें मंगलवार
   *[last] आखिरी मंगलवार
    }

journal.window.stored.event.rrule.nth.wed = { $position ->
    [first] पहले बुधवार
    [second] दूसरे बुधवार
    [third] तीसरे बुधवार
    [fourth] चौथे बुधवार
    [fifth] पाँचवें बुधवार
   *[last] आखिरी बुधवार
    }

journal.window.stored.event.rrule.on.nth = { $base }, { $days } को

journal.window.backup.copy.destination.edit.refusals.setup.cut.short = वहाँ पहले का सेटअप अधूरा रह गया था और उसे पूरा नहीं किया जा सकता, इसलिए कुछ नहीं सहेजा गया। अपने बकेट में कोई खाली फ़ोल्डर इस्तेमाल करें।

journal.window.backup.copy.destination.existing.action = इस बैकअप का इस्तेमाल करें

journal.window.backup.copy.destination.existing.back = दूसरी जगह डालें

journal.window.backup.copy.destination.existing.lead = आपके जर्नल का बैकअप वहाँ पहले से है। इसे इस्तेमाल करने पर नई कॉपियाँ उसी में जुड़ जाएँगी।

journal.window.backup.copy.destination.existing.saved = सहेज लिया गया। आपके जर्नल का बैकअप वहाँ पहले से है, इसलिए बैकअप चालू करते समय आपसे इसके बारे में पूछा जाएगा।

journal.window.backup.copy.destination.existing.shared = अगर किसी दूसरे कंप्यूटर पर मौजूद आपके जर्नल की कॉपी भी वहीं बैकअप लेती है, तो दोनों कंप्यूटर एक ही बैकअप साझा करते हैं: किसी एक पर बैकअप बंद करके मिटाने से वह दोनों के लिए मिट जाएगा।

journal.window.backup.copy.destination.existing.title = वहाँ पहले से मौजूद बैकअप इस्तेमाल करें?

journal.window.backup.copy.destination.in.use.saved = बैकअप चालू करने पर सहेजी गई जगह इस्तेमाल होगी:

journal.window.backup.copy.destination.in.use.unsaved = बैकअप चालू करने से पहले यह जगह सहेजें, या पहले से सहेजी गई जगह इस्तेमाल करने के लिए इन फ़ील्ड को खाली करें:

journal.window.backup.copy.destination.in.use.unsaved.first = बैकअप चालू करने से पहले यह जगह सहेजें।

journal.window.backup.copy.destination.reason.labels.repository.key.refused = वहाँ पहले से एक बैकअप है जिसे आपकी रिकवरी कुंजी नहीं खोल सकती। कोई दूसरी जगह चुनें।

journal.window.backup.copy.destination.reason.labels.setup.cut.short = वहाँ पहले का सेटअप अधूरा रह गया था और उसे पूरा नहीं किया जा सकता। अपने बकेट में कोई खाली फ़ोल्डर इस्तेमाल करें।

journal.window.backup.copy.operation.reason.labels.backup.changed = यह काम चलते समय आपके बैकअप या जर्नल में कुछ बदल गया, इसलिए इस कोशिश में कुछ नहीं मिटा। फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.backup.unread = आपका जर्नल अपने रिकॉर्ड से नहीं बता सकता कि मीडिया दूसरी जगह ले जाने की सुविधा ने बैकअप में क्या ले जाया, और वह बैकअप देख भी नहीं सका, इसलिए इस कोशिश में कुछ नहीं मिटा। फिर कोशिश करें, और समस्या बनी रहे तो कनेक्शन और बैकअप का स्टोरेज जाँचें।

journal.window.backup.copy.operation.reason.labels.portal.error = सेवा पोर्टल से आपके जर्नल को काम का जवाब नहीं मिला। थोड़ी देर में फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.restored.unconfirmed = आपका जर्नल रीस्टोर हो गया, पर उसकी बैकअप सेटिंग्स की पुष्टि नहीं हो सकी। जाँचें कि एन्क्रिप्टेड बैकअप चालू है।

journal.window.backup.offload.restore.unreadable.file = आपके बैकअप से पढ़ी नहीं जा सकी

journal.window.backup.offload.restore.unreadable.files = { $files_quantity ->
    [one] आपके बैकअप से { $files } फ़ाइल पढ़ी नहीं जा सकी।
   *[other] आपके बैकअप से { $files } फ़ाइलें पढ़ी नहीं जा सकीं।
    }

journal.window.backup.offload.restore.unreadable.heading = सब कुछ रीस्टोर नहीं हो सका

journal.window.backup.offload.restore.unreadable.step = फिर कोशिश करने के लिए "इस दिन का डेटा रीस्टोर करें" चुनें। अगर तब भी सब वापस न आए, तो मदद लें। जब तक सब वापस न आ जाए, अपना बैकअप जैसा है वैसा रहने दें: इसे बंद न करें और इसकी जगह न बदलें। जो वापस नहीं आया, उसकी इकलौती कॉपी उसमें हो सकती है।

journal.window.backup.response.backup.refusal.your.destination.changed.since = आपसे पूछने के बाद आपके बैकअप की जगह बदल गई है, इसलिए कुछ भी चालू नहीं हुआ और कुछ सहेजा नहीं गया।

journal.window.backup.response.destination.result.message.saved.without.being.checked = सहेजा गया, पर जाँच नहीं हुई: बैकअप प्रोग्राम शुरू नहीं हुआ

journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup = आपके जर्नल का बैकअप वहाँ पहले से है

journal.window.backup.status.check.unfinished.date.known = पूरी नहीं हो सकी, { $recorded_at }

journal.window.backup.status.check.unfinished.date.unknown = पूरी नहीं हो सकी, तारीख मालूम नहीं

journal.window.backup.status.check.unfinished.weekly.date.known = पूरी नहीं हो सकी, { $recorded_at }। आपका जर्नल हर हफ़्ते फिर जाँचता है।

journal.window.backup.status.check.unfinished.weekly.date.unknown = पूरी नहीं हो सकी, तारीख मालूम नहीं। आपका जर्नल हर हफ़्ते फिर जाँचता है।

journal.window.backup.status.last.attempt.completed.next.due = { $state ->
    [passed] आपका पिछला बैकअप पूरा हुआ: { $completed_at }। अगला बैकअप तय था: { $due_at }, और अभी पूरा नहीं हुआ।
   *[ahead] आपका पिछला बैकअप पूरा हुआ: { $completed_at }। अगला बैकअप तय है: { $due_at }।
    }

journal.window.backup.status.no.message = इसके साथ कोई त्रुटि संदेश सहेजा नहीं गया था।

journal.window.backup.status.schedule.next.due = { $state ->
    [passed] अगला बैकअप तय था: { $due_at }, और अभी पूरा नहीं हुआ।
   *[ahead] अगला बैकअप तय है: { $due_at }।
    }

journal.window.backup.status.step.check.cannot.finish = जाँच पूरी नहीं हो सकी है। इसका मतलब यह नहीं कि आपका बैकअप खराब है, पर इसके लिए मदद लें।

journal.window.backup.status.step.check.computer.online = जाँचें कि आपके जर्नल का कंप्यूटर ऑनलाइन है। अगर है, तो मदद लें।

journal.window.backup.status.step.check.not.explained = आपके जर्नल के पुराने वर्शन ने यह नहीं सहेजा था कि यह जाँच क्यों विफल हुई, इसलिए इससे पता नहीं चलता कि आपका बैकअप खराब है या नहीं। अगली साप्ताहिक जाँच सफल होने पर यह चेतावनी हट जाएगी। अगर उसके बाद भी यह रहे, तो मदद लें।

journal.window.backup.status.step.check.storage = अगर आपका स्टोरेज या उसके क्रेडेंशियल बदल गए हैं, तो बैकअप में "बैकअप की जगह बदलें" चुनें। बाकी किसी भी कारण के लिए मदद लें।

journal.window.backup.status.step.find.storage = जाँचें कि आपका बकेट और फ़ोल्डर अभी वहाँ हैं या नहीं। अगर वे दूसरी जगह चले गए हैं, तो बैकअप में "बैकअप की जगह बदलें" चुनें। अगर वे गायब हैं, तो नया सेट अप करने से पहले मदद लें।

journal.window.backup.status.step.get.help = इसके लिए मदद लें।

journal.window.backup.status.step.key.is.kept = आपका जर्नल यह कुंजी खुद रखता है। यह आपकी रिकवरी कुंजी नहीं है, इसलिए आपको कुछ जाँचने या बदलने की ज़रूरत नहीं है। इसके लिए मदद लें।

journal.window.backup.status.step.leave.damaged = जाँच में बैकअप कॉपी खराब पाई गई। इसके लिए मदद लें और तब तक बैकअप जैसा है वैसा रहने दें: इसे बंद न करें और इसकी जगह न बदलें। जो कुछ अभी आपके जर्नल में है उसकी अलग कॉपी के लिए उसे एक्सपोर्ट करें।

journal.window.backup.status.step.leave.replaced.storage = यह जाँच पहले इस्तेमाल होने वाले स्टोरेज की थी। कुछ पुरानी मूल प्रतियाँ शायद सिर्फ़ वहीं हों, इसलिए उसे जैसा है वैसा रहने दें और इसके लिए मदद लें।

journal.window.backup.status.step.link.again = अगर यह आपके जर्नल की पुरानी कॉपी है, तो इसे रोकें और लिंक न करें। वरना बैकअप खोलकर फिर लिंक करने के लिए "बैकअप सेट अप करें" चुनें। अगर sol pbc के पास आपका पुराना बैकअप अब नहीं है, तो नया बैकअप शुरू होगा। अगर लिंक फिर अस्वीकार हो, तो मदद लें।

journal.window.backup.status.step.moved.computer = अगर आपने अपना जर्नल किसी दूसरे कंप्यूटर पर ले जाकर रखा है, तो यहाँ कुछ करने की ज़रूरत नहीं है। अगर इसी कंप्यूटर से बैकअप लेना हो, या आपको किसी दूसरी कॉपी की जानकारी न हो, तो फिर से बैकअप सेट अप करने से पहले मदद लें।

journal.window.backup.status.step.reload = फिर कोशिश करने के लिए यह पेज दोबारा लोड करें। समस्या बनी रहे तो मदद लें।

journal.window.backup.status.step.restart.computer = अपने जर्नल का कंप्यूटर रीस्टार्ट करें। समस्या बनी रहे तो मदद लें।

journal.window.backup.status.step.stay.online = बैकअप पूरा होने तक अपना जर्नल ऑनलाइन रखें। अगर फिर भी समय सीमा पूरी हो जाए, तो मदद लें।

journal.window.backup.status.step.try.by.hand = फिर कोशिश करने के लिए बैकअप में "अभी बैकअप लें" चुनें। अगर यह फिर हो, तो मदद लें।

journal.window.backup.status.step.turn.on.in.portal = वहाँ इसे चालू करें और बैकअप अपने आप फिर चल पड़ेगा। एन्क्रिप्टेड बैकअप बंद होने के 30 दिन बाद sol pbc अपने पास मौजूद बैकअप मिटा देता है।

journal.window.backup.status.step.turn.on.in.portal.then.try = वहाँ इसे चालू करें, फिर बैकअप में "अभी बैकअप लें" चुनें। एन्क्रिप्टेड बैकअप बंद होने के 30 दिन बाद sol pbc अपने पास मौजूद बैकअप मिटा देता है।

journal.window.backup.status.step.wait = आपका जर्नल अपने आप फिर कोशिश करेगा। समस्या बनी रहे तो मदद लें।

journal.window.backup.teardown.question.again = आपके जर्नल को जो मिला वह आपकी पुष्टि की हुई चीज़ से मेल नहीं खाता, इसलिए इसे फिर जाँचें। आपके बैकअप में मौजूद कुछ डेटा शायद कहीं और न हो। इस कोशिश में कुछ नहीं मिटा।

journal.window.backup.teardown.question.copies = { $files_quantity ->
    [one] मीडिया दूसरी जगह ले जाने की सुविधा ने { $files } पुरानी मूल प्रति ({ $details }) आपके बैकअप में कॉपी की, और आपका जर्नल उसका मिलान अपनी किसी मौजूदा रिकॉर्डिंग से नहीं कर पा रहा।
   *[other] मीडिया दूसरी जगह ले जाने की सुविधा ने { $files } पुरानी मूल प्रतियाँ ({ $details }) आपके बैकअप में कॉपी कीं, और आपका जर्नल उनका मिलान अपनी किसी मौजूदा रिकॉर्डिंग से नहीं कर पा रहा।
    }

journal.window.backup.teardown.question.details.day = { $size }, अपलोड की तारीख: { $date }

journal.window.backup.teardown.question.details.range = { $size }, अपलोड की तारीखें: { $first } से { $last } तक

journal.window.backup.teardown.question.details.undated = { $size }, अपलोड की तारीख मालूम नहीं

journal.window.backup.teardown.question.keep = अपना बैकअप मिटाने से यह सब भी मिट जाएगा। आपका जर्नल इसे बैकअप से रीस्टोर नहीं कर सकता, इसलिए पहले सब कुछ रीस्टोर करने से भी यह नहीं बचेगा। इसे रखने के लिए अपना बैकअप बनाए रखें। कुछ भी मिटाए बिना नए बैकअप रोकने के लिए बैकअप रोकें।

journal.window.backup.teardown.question.lead = आपके बैकअप में मौजूद कुछ डेटा शायद कहीं और न हो, इसलिए आपका जर्नल आपसे पूछने के लिए रुक गया। इस कोशिश में कुछ नहीं मिटा।

journal.window.backup.teardown.question.others = { $backups_quantity ->
    [one] आपके बैकअप के स्टोरेज में { $backups } बैकअप ({ $details }) और है जिसे आपका जर्नल नहीं पहचानता।
   *[other] आपके बैकअप के स्टोरेज में { $backups } बैकअप ({ $details }) और हैं जिन्हें आपका जर्नल नहीं पहचानता।
    }

journal.window.backup.teardown.question.size.unknown = आकार मालूम नहीं

journal.window.backup.teardown.question.unlooked = आपका जर्नल पूरा बैकअप नहीं देख सका, इसलिए वहाँ ऐसी चीज़ें हो सकती हैं जिनकी उसे जानकारी नहीं है।

journal.window.export.offload.unconfirmed.body = { $size } की दूसरी जगह भेजी गई रिकॉर्डिंग इस जर्नल में नहीं हैं और इस ZIP में नहीं होंगी। आपका जर्नल पुष्टि नहीं कर सकता कि आपका बैकअप उन्हें रीस्टोर कर सकता है। इस जर्नल का इस्तेमाल बंद करने से पहले बैकअप खोलकर उन्हें रीस्टोर करके देखें।

journal.window.export.offload.unconfirmed.title = पुष्टि नहीं हो सकी कि { $days } की पुरानी रिकॉर्डिंग रीस्टोर हो सकती हैं

journal.window.export.ready.meta.dated = { $mode } · { $size } · तैयार हुई { $day }, { $time } पर

journal.window.export.sized.counting.again = गिनती: { $measured_at } · { $days } · { $files }। अभी फिर गिनती हो रही है।

journal.window.export.sized.on.date = गिनती: { $measured_at } · { $days } · { $files }

journal.window.import.removal.receipt.erase.when.many = { $when ->
    [today] वापस न लाने पर ये आज पूरी तरह मिट जाएँगे।
    [tomorrow] वापस न लाने पर ये आने वाले कल पूरी तरह मिट जाएँगे।
   *[date] वापस न लाने पर ये { $erase_day } को पूरी तरह मिट जाएँगे।
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
    [today] वापस न लाने पर यह आज पूरी तरह मिट जाएगा।
    [tomorrow] वापस न लाने पर यह आने वाले कल पूरी तरह मिट जाएगा।
   *[date] वापस न लाने पर यह { $erase_day } को पूरी तरह मिट जाएगा।
    }

journal.window.backup.copy.destination.edit.refusals.access = आपके स्टोरेज ने पहुँच अस्वीकार कर दी, इसलिए कुछ सहेजा नहीं गया। बकेट का नाम जाँचें और देखें कि इन क्रेडेंशियल से वहाँ पढ़ने, लिखने और मिटाने की अनुमति है या नहीं।

journal.window.backup.copy.destination.edit.refusals.backup.key.refused = आपके स्टोरेज ने ये क्रेडेंशियल स्वीकार कर लिए, लेकिन आपके जर्नल की अपनी कुंजी वहाँ बैकअप नहीं खोल सकी, इसलिए कुछ सहेजा नहीं गया। इसके लिए मदद लें।

journal.window.backup.copy.destination.reason.labels.access = आपके स्टोरेज ने पहुँच अस्वीकार कर दी। बकेट का नाम जाँचें और देखें कि इन क्रेडेंशियल से वहाँ पढ़ने, लिखने और मिटाने की अनुमति है या नहीं।

journal.window.backup.copy.destination.reason.labels.credentials.refused = गंतव्य ने क्रेडेंशियल स्वीकार नहीं किए। उन्हें जाँचें और फिर कोशिश करें।

journal.window.backup.copy.management.rotate.failed.changing = रिकवरी कुंजी को नई कुंजी से बदलने का काम पूरा नहीं हुआ। "रिकवरी कुंजी देखें" चुनकर नई कुंजी सहेजें, और पुरानी कुंजी भी रखें। उसी नई कुंजी के साथ पूरा करने के लिए कुंजी फिर बदलें। अगर उससे काम न बने, तो मदद लें।

journal.window.backup.copy.management.rotate.failed.replaced = "रिकवरी कुंजी देखें" चुनें और दिखने वाली कुंजी सहेजें। अब यही आपकी रिकवरी कुंजी है, और इससे बना बैकअप पूरा होने पर यह रीस्टोर कर सकती है।

journal.window.backup.copy.management.rotate.failed.unchanged = आपकी रिकवरी कुंजी नहीं बदली गई। आपने जो सहेजी है, उसे रखें।

journal.window.backup.copy.management.status.labels.last.prune.failed = पूरी नहीं हुई

journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed = आपका जर्नल आपका बैकअप नहीं खोल सका।

journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive = सेवा पोर्टल में एन्क्रिप्टेड बैकअप चालू नहीं है, इसलिए मीडिया रीस्टोर रुक गया।

journal.window.backup.copy.offload.restore.reason.labels.segment.identity = आपका जर्नल कुछ फ़ाइलों का मिलान अपनी किसी रिकॉर्डिंग से नहीं कर सका, इसलिए वे रीस्टोर नहीं हुईं।

journal.window.backup.copy.operation.reason.labels.backup.setup.changed = रिकवरी कुंजी को नई कुंजी से बदलने का काम पूरा होने से पहले आपके बैकअप का सेटअप बदल गया, इसलिए कुंजी फिर बदलने से यह पूरा नहीं हो सकता। "रिकवरी कुंजी देखें" चुनकर नई कुंजी सहेजें, और पुरानी कुंजी भी रखें। फिर मदद लें।

journal.window.backup.copy.operation.reason.labels.destination.changed = यह काम चलते समय आपके बैकअप की सेटिंग्स बदल गईं, इसलिए यह रुक गया। फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.journal.busy = आपके जर्नल में एक और बदलाव अब भी चल रहा है। थोड़ी देर में फिर कोशिश करें।

journal.window.backup.copy.operation.reason.labels.pds.recovery.bound = आपकी रिकवरी कुंजी बदली नहीं जा सकती, क्योंकि आपके जर्नल का व्यक्तिगत डेटा सर्वर इस पर निर्भर है।

journal.window.backup.copy.operation.reason.labels.recovery.key.refused = आपके जर्नल के पास मौजूद रिकवरी कुंजी इस बैकअप को नहीं खोलती, इसलिए यहाँ कुंजी नहीं बदली जा सकती। इसके लिए मदद लें।

journal.window.backup.copy.operation.reason.labels.teardown.unknown = आपका जर्नल यह नहीं बता सकता कि बंद करने का काम कहाँ तक पहुँचा, इसलिए हो सकता है आपके बैकअप का कुछ हिस्सा या पूरा बैकअप मिट गया हो। अपना जर्नल रीस्टार्ट करें, उसके बाद बैकअप दोबारा खोलें। अगर बैकअप अब भी चालू है, तो पूरा करने के लिए फिर कोशिश करें।

journal.window.backup.offload.restore.step.again = आपके बैकअप से कुछ नहीं हटाया गया। फिर कोशिश करें, और अगर यह फिर हो, तो मदद लें।

journal.window.backup.offload.restore.step.conflict = अगर आपके जर्नल की फ़ाइल वह नहीं है जो आपको चाहिए, तो मदद लें। तब तक अपना बैकअप जैसा है वैसा रहने दें।

journal.window.backup.offload.restore.step.keep = इसके लिए मदद लें। तब तक अपना बैकअप जैसा है वैसा रहने दें: इसे बंद न करें और इसकी जगह न बदलें। जो वापस नहीं आया, उसकी इकलौती कॉपी इसमें हो सकती है।

journal.window.backup.offload.restore.step.online = आपके बैकअप से कुछ नहीं हटाया गया। जाँचें कि आपके जर्नल का कंप्यूटर ऑनलाइन है, फिर कोशिश करें। अगर यह फिर हो, तो मदद लें।

journal.window.backup.offload.restore.step.portal = वहाँ इसे चालू करें, फिर कोशिश करें। एन्क्रिप्टेड बैकअप बंद होने के 30 दिन बाद, sol pbc अपने पास रखा बैकअप मिटा देता है।

journal.window.backup.offload.restore.step.restart = आपके बैकअप से कुछ नहीं हटाया गया। अपना जर्नल रीस्टार्ट करें, फिर कोशिश करें। अगर यह फिर हो, तो मदद लें।

journal.window.backup.offload.restore.step.space = आपके बैकअप से कुछ नहीं हटाया गया। अपने जर्नल के कंप्यूटर पर कुछ जगह खाली करें, फिर कोशिश करें। अगर यह फिर हो, तो मदद लें।

journal.window.backup.offload.stopped.step.daily = यह किसी मूल प्रति को तब तक नहीं हटाता जब तक आपके बैकअप में उसकी कॉपी की जाँच न हो जाए। यह हर दिन फिर कोशिश करता है। अगर यह समस्या बनी रहे, तो मदद लें।

journal.window.backup.offload.stopped.step.once = यह किसी मूल प्रति को तब तक नहीं हटाता जब तक आपके बैकअप में उसकी कॉपी की जाँच न हो जाए। अगर यह फिर हो, तो मदद लें।

journal.window.backup.response.destination.result.message.the.destination.refused.access = गंतव्य ने पहुँच अस्वीकार कर दी

journal.window.backup.restored.aside = { $files_quantity ->
    [one] आपके जर्नल को रीस्टोर करते समय { $files } फ़ाइल अलग रखी गई जिसका किसी रिकॉर्डिंग से मिलान नहीं हो सका। यह ऐसी रिकॉर्डिंग हो सकती है जो आपको वापस चाहिए, या किसी ऐसी चीज़ की कॉपी जिसे आपने उसके बाद पूरी तरह मिटाया हो।
   *[other] आपके जर्नल को रीस्टोर करते समय { $files } फ़ाइलें अलग रखी गईं जिनका किसी रिकॉर्डिंग से मिलान नहीं हो सका। ये ऐसी रिकॉर्डिंग हो सकती हैं जो आपको वापस चाहिए, या ऐसी चीज़ों की कॉपी जिन्हें आपने उसके बाद पूरी तरह मिटाया हो।
}

journal.window.backup.restored.aside.step = { $files_quantity ->
    [one] इसे वापस रखने या हटाने के लिए मदद लें।
   *[other] इन्हें वापस रखने या हटाने के लिए मदद लें।
}

journal.window.backup.restored.aside.stored = { $files_quantity ->
    [one] हो सकता है यह आपके बैकअप के स्टोरेज में भी अब भी मौजूद हो।
   *[other] हो सकता है ये आपके बैकअप के स्टोरेज में भी अब भी मौजूद हों।
}

journal.window.backup.restored.hide = इसे छिपाएँ

journal.window.backup.restored.untold = { $files_quantity ->
    [one] आपका जर्नल रीस्टोर होने पर { $files } फ़ाइल वापस नहीं आई, और आपका जर्नल यह नहीं बता सकता कि उसे जानबूझकर हटाया गया था या नहीं। इसे ढूँढने के लिए मदद लें, और खोज पूरी होने तक अपने बैकअप का स्टोरेज बनाए रखें: हो सकता है यह वहाँ अब भी मौजूद हो।
   *[other] आपका जर्नल रीस्टोर होने पर { $files } फ़ाइलें वापस नहीं आईं, और आपका जर्नल यह नहीं बता सकता कि उन्हें जानबूझकर हटाया गया था या नहीं। इन्हें ढूँढने के लिए मदद लें, और खोज पूरी होने तक अपने बैकअप का स्टोरेज बनाए रखें: हो सकता है ये वहाँ अब भी मौजूद हों।
}

journal.window.backup.restored.untold.unknown = आपका जर्नल रीस्टोर होने पर यह जाँच नहीं हो सकी कि कोई फ़ाइल छूटी है या नहीं। छूटी फ़ाइलें ढूँढने के लिए मदद लें, और खोज पूरी होने तक अपने बैकअप का स्टोरेज बनाए रखें: हो सकता है वे वहाँ अब भी मौजूद हों।

journal.window.export.err.busy.body = एक और कॉपी पहले से तैयार या डाउनलोड हो रही है। वह पूरी होने पर फिर कोशिश करें।

journal.window.export.err.busy.title = दूसरी कॉपी पर काम जारी है

journal.window.export.err.download.body = तैयार ZIP अब मौजूद नहीं है या पढ़ी नहीं जा सकती। नई कॉपी तैयार करें, और अगर यह फिर हो, तो मदद लें।

journal.window.export.err.download.title = यह कॉपी डाउनलोड नहीं हो सकी

journal.window.import.consent.removal.never.started.many = ये कभी शुरू नहीं हुए, इसलिए इनसे आपके जर्नल में कुछ नहीं आया।

journal.window.import.consent.removal.never.started.one = यह कभी शुरू नहीं हुआ, इसलिए इससे आपके जर्नल में कुछ नहीं आया।

journal.window.import.consent.removal.never.started.own.erase = इससे हर इंपोर्ट की रखी हुई कोई भी मूल फ़ाइल और आपके इंपोर्ट इतिहास में उसकी पंक्ति पूरी तरह मिट जाती है।

journal.window.import.consent.removal.never.started.own.move = इससे हर इंपोर्ट की रखी हुई कोई भी मूल फ़ाइल और आपके इंपोर्ट इतिहास में उसकी पंक्ति ट्रैश में चली जाती है।

journal.window.import.detail.audio.gap.part = रिकॉर्डिंग में { $start } से { $end } तक

journal.window.import.detail.audio.gap.recording = { $recorded } की रिकॉर्डिंग में { $start } से { $end } तक

journal.window.import.detail.audio.gap.said = { $quantity ->
    [one] { $count } रिकॉर्डिंग का कुछ हिस्सा पढ़ा नहीं जा सका, इसलिए वह आपके जर्नल में नहीं है। रिकॉर्डिंग का बाकी हिस्सा आपके जर्नल में है।
   *[other] { $count } रिकॉर्डिंग के कुछ हिस्से पढ़े नहीं जा सके, इसलिए वे आपके जर्नल में नहीं हैं। हर रिकॉर्डिंग का बाकी हिस्सा आपके जर्नल में है।
}

journal.window.import.detail.audio.gap.step.app = अगर मूल प्रति अब भी { $app } में है, तो क्या छूटा है यह जाँचने के लिए उसे वहाँ चलाकर देखें। आपका जर्नल फिर कोशिश नहीं करेगा।

journal.window.import.detail.audio.gap.step.file = अगर मूल फ़ाइल अब भी आपके पास है, तो क्या छूटा है यह जाँचने के लिए उसे चलाकर देखें। आपका जर्नल फिर कोशिश नहीं करेगा।

journal.window.import.detail.details.label = विवरण

journal.window.import.history.count.imports = { $import_quantity ->
    [one] { $imports } इंपोर्ट
   *[other] { $imports } इंपोर्ट
}

journal.window.import.import.delete.copy.waits.erase = कोई इंपोर्ट या मिटाने की दूसरी कार्रवाई अब भी चल रही है, इसलिए यह नहीं मिटा। इसके पूरा होने पर फिर कोशिश करें।

journal.window.import.import.delete.copy.waits.move = कोई इंपोर्ट या मिटाने की दूसरी कार्रवाई अब भी चल रही है, इसलिए इसे नहीं ले जाया गया। इसके पूरा होने पर फिर कोशिश करें।

journal.window.import.removal.date.added = { $day } को जोड़ा गया

journal.window.import.import.delete.copy.originals.go.many = ट्रैश में पड़ा इनके खंडों का मूल मीडिया इनके साथ पूरी तरह मिट जाएगा।

journal.window.import.import.delete.copy.originals.go.one = ट्रैश में पड़ा इसके खंडों का मूल मीडिया इसके साथ पूरी तरह मिट जाएगा।

journal.window.import.import.delete.copy.originals.stay.many = इनके खंडों की खराब मूल प्रतियाँ मिटने की तारीख तक ट्रैश में रहेंगी। ये इंपोर्ट पूरी तरह मिट जाने के बाद इन्हें वापस नहीं लाया जा सकेगा।

journal.window.import.import.delete.copy.originals.stay.one = इसके खंडों की खराब मूल प्रतियाँ मिटने की तारीख तक ट्रैश में रहेंगी। यह इंपोर्ट पूरी तरह मिट जाने के बाद इन्हें वापस नहीं लाया जा सकेगा।

journal.window.import.import.delete.copy.shared.note = यह इसलिए रह गया क्योंकि आपके जर्नल में इसकी प्रविष्टि ({ $day }, { $time }) का रिकॉर्ड खराब है। किसी दूसरे इंपोर्ट के साथ साझा की गई वह प्रविष्टि शायद अकेली बची कॉपी हो। यादें व्यू पर वह प्रविष्टि मिटाएँ, फिर कोशिश करें।

journal.window.import.leave.file.question = आपने जो फ़ाइल चुनी है वह इंपोर्ट नहीं हुई है। अभी जाने पर आपको उसे फिर से चुनना होगा। क्या फिर भी जाना है?

journal.window.backup.offload.storage.elsewhere = आपके जर्नल ने { $dates } की कुछ रिकॉर्डिंग पहले वाले स्टोरेज में बैकअप की थीं। वह स्टोरेज सँभालकर रखें। अगर आप वापस उस पर स्विच कर सकें, तो वहाँ से उन रिकॉर्डिंग को रीस्टोर करने की कोशिश की जा सकती है।

journal.window.backup.offload.storage.restore = आपका जर्नल अभी इस्तेमाल हो रहे बैकअप में मौजूद रिकॉर्डिंग को रीस्टोर करने की कोशिश करेगा।

journal.window.backup.offload.storage.skipped = आपके जर्नल ने पहले वाले स्टोरेज में जो रिकॉर्डिंग बैकअप की थीं, उनमें से कुछ वापस नहीं आईं।

journal.window.backup.offload.storage.unknown = आपका जर्नल यह नहीं बता सकता कि { $dates } की कुछ रिकॉर्डिंग किस बैकअप में हैं। जब तक पक्का न हो जाए, पहले वाला कोई भी बैकअप स्टोरेज सँभालकर रखें।

journal.window.backup.offload.storage.elsewhere.days = { $days_quantity ->
    [one] आपके जर्नल ने { $days } दिन की कुछ रिकॉर्डिंग पहले वाले स्टोरेज में बैकअप की थीं। वह स्टोरेज सँभालकर रखें। अगर आप वापस उस पर स्विच कर सकें, तो वहाँ से उन रिकॉर्डिंग को रीस्टोर करने की कोशिश की जा सकती है।
   *[other] आपके जर्नल ने { $days } अलग-अलग दिनों की कुछ रिकॉर्डिंग पहले वाले स्टोरेज में बैकअप की थीं। वह स्टोरेज सँभालकर रखें। अगर आप वापस उस पर स्विच कर सकें, तो वहाँ से उन रिकॉर्डिंग को रीस्टोर करने की कोशिश की जा सकती है।
}

journal.window.backup.offload.storage.unknown.days = { $days_quantity ->
    [one] आपका जर्नल यह नहीं बता सकता कि { $days } दिन की कुछ रिकॉर्डिंग किस बैकअप में हैं। जब तक पक्का न हो जाए, पहले वाला कोई भी बैकअप स्टोरेज सँभालकर रखें।
   *[other] आपका जर्नल यह नहीं बता सकता कि { $days } अलग-अलग दिनों की कुछ रिकॉर्डिंग किस बैकअप में हैं। जब तक पक्का न हो जाए, पहले वाला कोई भी बैकअप स्टोरेज सँभालकर रखें।
}

journal.window.import.ox.detail.document.choice = यह फ़ाइल ऐसा एक्सपोर्ट नहीं है जिसे आपका जर्नल पहचानता हो। आप इसे पढ़ने और खोजने के लिए दस्तावेज़ के रूप में फिर भी ला सकते हैं।

journal.window.backup.linked.chronicle = बैकअप रुक गया क्योंकि chronicle एक लिंक किया गया फ़ोल्डर है। बैकअप इसकी सामग्री शामिल नहीं कर सकता।

journal.window.backup.linked.folders = पिछले बैकअप ने इन फ़ोल्डरों के लिंक सहेजे, पर उनकी सामग्री शामिल नहीं की: { $folders }

journal.window.import.detail.merge.choices.hidden = आर्काइव में आपने जो जगहें या नाम छिपाए थे, वे यहाँ भी छिपे हैं।

journal.window.backup.copy.action.labels.confirm.key = कुंजी की पुष्टि करें

journal.window.backup.copy.management.rotate.confirm.leak = अगर किसी ने आपका बैकअप पहले ही खोल लिया है या उसकी कॉपी बना ली है, तो वह कॉपी की गई सामग्री अब भी पढ़ सकता है। अगर वह उस जगह तक भी पहुँच सकता है जहाँ बैकअप रखा है, तो वह बाकी हिस्सा और हर नया बैकअप भी पढ़ सकता है, और संभव है कि यह सब मिटा भी दे।

journal.window.backup.copy.management.rotate.confirm.leak.hosted = जो भी व्यक्ति आपके रूप में सेवा पोर्टल में साइन इन कर सकता है, वह उस जगह तक पहुँच सकता है जहाँ आपका बैकअप रखा है। अगर कोई और ऐसा कर सकता है, तो अपनी कुंजी बदलने से पहले वहाँ से उसकी पहुँच बंद करें। पक्का करें कि आपका ईमेल सिर्फ़ आप खोल सकें, क्योंकि साइन-इन कोड वहीं आते हैं। फिर पोर्टल से ऐसे सभी ईमेल पते और पासकी हटाएँ जो आपके न हों, और बाकी सभी डिवाइसों से साइन आउट करें। अगर आप कोई ईमेल पता या पासकी हटा न पाएँ, तो भी अपनी कुंजी बदलें और मदद लें। अब अपनी कुंजी बदलें, भले ही आपने इन चरणों से पहले ऐसा कर लिया हो। जिस किसी ने आपका बैकअप पहले ही खोल लिया है, वह अगले 3 दिन तक वहाँ पहुँच सकता है जहाँ यह रखा है, और आपके अगले बैकअप में आपकी नई कुंजी पा सकता है। अगर आशंका है कि किसी ने इसे खोला हो, तो 3 दिन बाद अपनी कुंजी एक बार फिर बदलें।

journal.window.backup.copy.management.rotate.confirm.leak.own = उस व्यक्ति को अपने स्टोरेज से बाहर रखने के लिए, पहले कुंजी बदलना पूरा करें और नई कुंजी सहेजें। फिर अपने स्टोरेज प्रदाता के पास नए क्रेडेंशियल बनाएँ, "बैकअप की जगह बदलें" के ज़रिए उन्हें यहाँ दर्ज करें, और वहाँ पुराने क्रेडेंशियल तुरंत मिटा दें।

journal.window.backup.copy.management.rotate.confirm.leak.title = अगर आपकी पुरानी कुंजी किसी और के पास हो सकती है, तो उसे बदलना शायद काफ़ी न हो

journal.window.backup.copy.management.rotate.confirm.leak.wait = पहले इसे पूरा करें। पूरा हो जाने पर, किसी व्यक्ति को अपने स्टोरेज से बाहर रखने का तरीका यहाँ पढ़ा जा सकता है।

journal.window.backup.copy.management.rotate.failed.left = आपकी रिकवरी कुंजी बदली नहीं गई, क्योंकि आपके बैकअप का सेटअप बदल गया है या उसकी जाँच नहीं हो सकी। फिर से "रिकवरी कुंजी बदलें" चुनें और पहले वहाँ लिखी जानकारी पढ़ें। अगर ऐसा फिर हो, तो मदद लें।

journal.window.backup.copy.management.rotate.left.at = आपके पहले के स्टोरेज "{ $where }" पर कुंजी बदलने की प्रक्रिया कभी पूरी नहीं हुई।

journal.window.backup.copy.management.rotate.left.body = यहाँ अपनी कुंजी बदली जा सकती है। अगर आपका पहले का बैकअप अब भी मौजूद है, तो इसके बाद आपका जर्नल उसे छोड़ देगा: वह उस बैकअप का फिर से इस्तेमाल नहीं कर पाएगा, आपकी नई कुंजी उसे नहीं खोलेगी, और पुरानी कुंजी वाला कोई व्यक्ति अब भी उसे खोल सकता है। अगर आपको उसकी ज़रूरत पड़ सकती है, तो पहले मदद लें।

journal.window.backup.copy.management.rotate.left.earlier = आपके पहले के स्टोरेज पर कुंजी बदलने की प्रक्रिया कभी पूरी नहीं हुई।

journal.window.backup.copy.management.rotate.left.hosted = sol pbc के संचालन वाले आपके पहले के एन्क्रिप्टेड बैकअप में कुंजी बदलने की प्रक्रिया कभी पूरी नहीं हुई।

journal.window.backup.copy.management.rotate.left.refused = आपका जर्नल इस स्टोरेज में बैकअप नहीं ले सकता, इसलिए कुछ भी सहेजा नहीं गया। हो सकता है यहाँ ऐसा बैकअप हो जिसे पहले की रिकवरी कुंजी चाहिए, या इसकी जाँच नहीं हो सकी। फिर कोशिश करें, या कोई दूसरा बकेट या फ़ोल्डर चुनें। इससे भी काम न बने, तो मदद लें।

journal.window.backup.copy.management.rotate.left.refused.enable = आपका जर्नल इस स्टोरेज में बैकअप नहीं ले सकता। इसमें ऐसा बैकअप है जिसे रिकवरी कुंजी बदलते समय आपके जर्नल ने छोड़ दिया था। कोई दूसरा बकेट या फ़ोल्डर चुनें।

journal.window.backup.copy.management.rotate.left.refused.hosted = आपका जर्नल sol pbc के संचालन वाले आपके पहले के एन्क्रिप्टेड बैकअप पर वापस नहीं जा सकता, या उसकी जाँच नहीं हो सकी। फिर कोशिश करें, और इससे भी काम न बने, तो मदद लें।
