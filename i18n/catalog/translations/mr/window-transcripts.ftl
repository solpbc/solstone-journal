journal.setup.folder.change = फोल्डर बदला

journal.setup.folder.continue = पुढे सुरू ठेवा

journal.setup.folder.help = तुमच्या जर्नलच्या कॉम्प्युटरवर तुमचे जर्नल जिथे ठेवलेले आहे ते ठिकाण.

journal.setup.folder.title = जर्नल फोल्डर

journal.setup.help.text = अडचण आली का, किंवा काही प्रश्न आहे का?

journal.setup.identity.ca.invalid = अवैध लोकल CA: { $detail }

journal.setup.identity.ca.randomness.unavailable = सिस्टम CSPRNG उपलब्ध नाही

journal.setup.identity.foreign = या इंस्टॉलेशनची पडताळणी करता आली नाही.{ $paragraph }तपशील: { $error }{ $paragraph }या कॉम्प्युटरवरील कमांड लाइन टूल्स किंवा बॅकग्राउंड सपोर्ट दुसऱ्या { $platform } इंस्टॉलेशनने सेट अप केले होते, त्यामुळे काहीही बदलले नाही.

journal.setup.identity.invalid = अवैध लोकल लिंक स्थिती: { $detail }

journal.setup.identity.io.error = { $path }: { $error }

journal.setup.identity.locations = या इंस्टॉलेशनची पडताळणी करता आली नाही.{ $paragraph }तपशील: { $error }{ $paragraph }सेटअप रिकव्हरीची ठिकाणे उपलब्ध नाहीत: { $location_error }

journal.setup.identity.lock.timeout = { $seconds } सेकंदात { $path } साठी लॉक मिळवता आले नाही

journal.setup.identity.mark.asset.invalid = अवैध खूण फाइल: { $detail }

journal.setup.identity.mark.jid.invalid = अवैध जर्नल ID: { $detail }

journal.setup.identity.no.candidate = तयार ठेवलेली कोणतीही प्रस्तावित लिंक ओळख नाही

journal.setup.identity.program.folder = पुन्हा इंस्टॉल किंवा अनइंस्टॉल केल्यावर हे प्रोग्राम फोल्डर काढून टाकले जाते. याच्या बाहेरचे जर्नल ठिकाण निवडा. तुमचे जर्नल आधीच तिथे असेल तर journal ॲप बंद करा. सेटअप पूर्ण झाला असेल तर `solstone journal service stop` चालवा, मग `solstone journal service uninstall` चालवून ते यशस्वी होईपर्यंत थांबा. पुन्हा इंस्टॉल किंवा अनइंस्टॉल करण्यापूर्वी संपूर्ण जर्नल फोल्डर प्रोग्राम फोल्डरबाहेर हलवा, आणि नंतर `solstone journal setup --accept-existing-journal --journal "D:\journal"` चालवून (D:\journal च्या जागी नवीन ठिकाण वापरून) त्याचे नवीन ठिकाण निवडा.

journal.setup.identity.recover = या इंस्टॉलेशनची पडताळणी करता आली नाही.{ $paragraph }तपशील: { $error }{ $paragraph }रिकव्हर करण्यासाठी सर्व्हिस थांबवा, या इंस्टॉलेशनच्या सेटअप फाइल काढून टाका आणि `{ $setup }` पुन्हा चालवा:{ $stop_service }{ $steps }{ $paragraph }तुमच्या जर्नलला काहीही झालेले नाही. यापैकी कोणत्याही फाइलमध्ये तुमच्या आठवणी नाहीत.

journal.setup.identity.spki.invalid = अवैध जर्नल SPKI: { $detail }

journal.setup.identity.state.ca.bundle.is.not.a.directory = अवैध लोकल लिंक स्थिती: CA बंडल डिरेक्टरी नाही

journal.setup.identity.state.candidate.ca.is.not.a.directory = अवैध लोकल लिंक स्थिती: प्रस्तावित CA डिरेक्टरी नाही

journal.setup.identity.state.candidate.cert.pem = अवैध लोकल लिंक स्थिती: { $candidate_cert }: { $error }

journal.setup.identity.state.candidate.directory = अवैध लोकल लिंक स्थिती: प्रस्तावित डिरेक्टरी: { $error }

journal.setup.identity.state.candidate.private.pem = अवैध लोकल लिंक स्थिती: { $candidate_key }: { $error }

journal.setup.identity.state.cert.pem = अवैध लोकल लिंक स्थिती: { $cert_file }: { $error }

journal.setup.identity.state.identity.directory = अवैध लोकल लिंक स्थिती: ओळख डिरेक्टरी: { $error }

journal.setup.identity.state.private.pem = अवैध लोकल लिंक स्थिती: { $key_file }: { $error }

journal.setup.identity.state.state.instance.id.does.not.match.the.ca.public.key = अवैध लोकल लिंक स्थिती: स्थितीतील { $identity_key } CA पब्लिक कीशी जुळत नाही

journal.setup.identity.state.state.json = अवैध लोकल लिंक स्थिती: { $state_file }: { $error }

journal.setup.identity.state.state.json.instance.id.is.missing = अवैध लोकल लिंक स्थिती: { $state_file } मध्ये { $identity_key } नाही

journal.setup.identity.state.state.json.locked.at.is.missing = अवैध लोकल लिंक स्थिती: { $state_file } मध्ये { $locked_key } नाही

journal.setup.identity.state.state.json.must.be.an.object = अवैध लोकल लिंक स्थिती: { $state_file } ऑब्जेक्ट असले पाहिजे

journal.setup.identity.uncertain = या इंस्टॉलेशनची पडताळणी करता आली नाही.{ $paragraph }तपशील: { $error }{ $paragraph }कमांड लाइन टूल्स किंवा बॅकग्राउंड सपोर्ट कोणत्या इंस्टॉलेशनचे आहेत हे सेटअप ठरवू शकला नाही. ते आहे तिथेच राहू द्या आणि सपोर्ट विनंतीमध्ये हे तपशील जोडा.

journal.setup.identity.windows = या इंस्टॉलेशनची पडताळणी करता आली नाही.{ $paragraph }तपशील: { $error }{ $paragraph }रिकव्हर करण्यासाठी आधी `{ $uninstall }` चालवा. ते अयशस्वी झाले तर इथेच थांबा आणि सपोर्ट विनंतीमध्ये हे तपशील जोडा. ते यशस्वी झाले तर { $shell } मध्ये या कमांड चालवा, आणि मग `{ $setup }` पुन्हा चालवा:{ $commands }{ $paragraph }तुमच्या जर्नलला काहीही झालेले नाही. यापैकी कोणत्याही फाइलमध्ये तुमच्या आठवणी नाहीत.

journal.setup.thinking.change = बदला

journal.setup.thinking.check.unknown = लोकल सेटअप तपासता आला नाही.

journal.setup.thinking.choose.later = तुम्ही तयार असाल तेव्हा विचारप्रक्रिया निवडा. तोपर्यंत तुमचे जर्नल सर्व काही ठेवते.

journal.setup.thinking.default.line = तुमच्या जर्नलच्या कॉम्प्युटरवर · { $size }

journal.setup.thinking.later = नंतर ठरवा

journal.setup.thinking.requirements = आवश्यकता

journal.setup.thinking.size.unknown = डाउनलोडचा आकार उपलब्ध नाही

journal.window.dashboard.lock.delete = काढा

journal.window.dashboard.lock.demo = हा डॅशबोर्ड सार्वजनिक करण्यासाठी, PIN नसलेली वेगळी जर्नल कॉपी तयार करा.

journal.window.dashboard.lock.enter = उघडा

journal.window.dashboard.lock.forgot = PIN विसरलात का?

journal.window.dashboard.lock.heading = तुमच्या जर्नलचा डॅशबोर्ड लॉक केलेला आहे

journal.window.dashboard.lock.import.hint = अनलॉक केल्यानंतर तुमचा इंपोर्ट व्ह्यू उघडेल.

journal.window.dashboard.lock.memories = तुमच्या आठवणी तुमच्या जर्नलमध्येच राहतात.

journal.window.dashboard.lock.now = लॉक करा

journal.window.dashboard.lock.now.hint = डॅशबोर्ड आता लॉक करा

journal.window.dashboard.lock.other = ज्या जर्नलकडून प्रतिसाद मिळाला ते कदाचित तुमचे नसेल. तुम्ही उघडलेले सर्व काही लपवलेले आहे, हरवलेले नाही. पुन्हा प्रयत्न करा. तरीही हेच दिसत असेल तर ज्या जर्नलकडून प्रतिसाद मिळाला त्यात नव्याने सुरू करण्यासाठी आजच्या पेजवर जा.

journal.window.dashboard.lock.prompt = तुमच्या जर्नलचा PIN टाका

journal.window.dashboard.lock.prompt.switched = या जर्नलचा PIN टाका

journal.window.dashboard.lock.recover = तुमचे जर्नल ज्या डिव्हाइसवर आहे त्यावर journal ॲपमध्ये "डॅशबोर्ड PIN काढून टाका" (mac वर "clear dashboard PIN") निवडा. तुमचे जर्नल कॉम्प्युटरवर असेल तर तुम्ही तिथे ही कमांड चालवू शकता.

journal.window.dashboard.lock.retry = पुन्हा प्रयत्न करा

journal.window.dashboard.lock.retry.detail = तुमच्या जर्नलशी कनेक्शन तपासा आणि पुन्हा प्रयत्न करा.

journal.window.dashboard.lock.switched = हे आधी इथे असलेले जर्नल नाही. तुम्हाला हेच उघडायचे असेल तरच PIN टाका.

journal.window.dashboard.lock.switched.check = PIN टाकण्यापूर्वी हे कोणते जर्नल आहे ते तपासा.

journal.window.dashboard.lock.unavailable = तुमच्या जर्नलशी संपर्क होत नाही

journal.window.dashboard.lock.unsure = हे तुमचे जर्नल आहे का हे कळत नाही

journal.window.dashboard.lock.wait = खूप वेळा चुकीचे प्रयत्न झाले. पुन्हा प्रयत्न करण्यापूर्वी थांबा.

journal.window.dashboard.lock.wrong = चुकीचा PIN. पुन्हा प्रयत्न करा.

journal.window.devices.inspect.aria = { $device } तपासून पहा

journal.window.devices.security.update.needed = सुरक्षा अपडेट आवश्यक

journal.window.devices.security.version.running = { $installed } सुरू आहे · { $fixed_in } किंवा त्यानंतरच्या आवृत्तीवर अपडेट करा

journal.window.devices.security.version.target = { $fixed_in } किंवा त्यानंतरच्या आवृत्तीवर अपडेट करा

journal.window.map.accessible.name.edit.this.place = हे ठिकाण संपादित करा

journal.window.map.accessible.name.location.accuracy = स्थानाची अचूकता

journal.window.map.accessible.name.map = नकाशा

journal.window.map.accessible.name.map.of.the.records.listed.here = येथे सूचीत असलेल्या नोंदींचा, शहरे आणि सीमांसह नकाशा

journal.window.map.accessible.name.more.of.your.location = तुमच्या स्थानाची अधिक माहिती

journal.window.map.accessible.name.other.weeks.and.this.month = इतर आठवडे आणि हा महिना

journal.window.map.accessible.name.the.day.in.order = दिवस, क्रमाने

journal.window.map.accessible.name.the.stops.across.the.day.shown = दिवसभरातील थांबे, खालील सूचीमध्ये दाखवलेले

journal.window.map.accessible.name.visits.and.stays.across.the.day = दिवसभरातील भेटी आणि मुक्काम

journal.window.map.accessible.name.zoom = झूम

journal.window.map.accessible.name.zoom.in = झूम इन करा

journal.window.map.accessible.name.zoom.out = झूम आउट करा

journal.window.map.accuracy.download.button = { $size } डाउनलोड करा

journal.window.map.accuracy.download.explanation = हे{ $slot1 }{ $size }{ $slot2 }आकाराचे डाउनलोड { $slot3 } वरून येते. हे सर्वांसाठी एकसारखे आहे, त्यामुळे ते डाउनलोड केल्याने तुम्ही कुठे होतात याबद्दल काहीही कळत नाही. नावे तुमच्या कॉम्प्युटरवरच शोधली जातात.

journal.window.map.accuracy.download.progress = स्थानाची अचूकता डाउनलोड होत आहे:{ $slot1 }{ $total } पैकी{ $slot2 }{ $received }.{ $slot3 }डाउनलोड सुरू असतानाही तुम्ही तुमचे जर्नल वापरत राहू शकता.

journal.window.map.accuracy.explanation.names = तुमच्या फोनने कळवलेली भेट, फोनच्या संभाव्य त्रुटीच्या मर्यादेत असलेल्या ठिकाणांवरून ओळखली जाते: "{ $slot1 } जवळ".

journal.window.map.accuracy.explanation.outlines = तुमच्या फोनने कळवलेली भेट ज्या इमारतीत, उद्यानात किंवा परिसरात होती त्यावरून आणि फोनच्या संभाव्य त्रुटीच्या मर्यादेत असलेल्या ठिकाणांवरून ओळखली जाते: "{ $slot1 } येथे", "{ $slot2 } जवळ".

journal.window.map.accuracy.offered.names = स्थानाच्या अचूकतेमुळे, तुमच्या फोनने कळवलेली भेट फोनच्या संभाव्य त्रुटीच्या मर्यादेत असलेल्या ठिकाणांवरून ओळखली जाते: "{ $slot1 } जवळ".

journal.window.map.accuracy.offered.outlines = स्थानाच्या अचूकतेमुळे, तुमच्या फोनने कळवलेली भेट ज्या इमारतीत, उद्यानात किंवा परिसरात होती त्यावरून आणि फोनच्या संभाव्य त्रुटीच्या मर्यादेत असलेल्या ठिकाणांवरून ओळखली जाते: "{ $slot1 } येथे", "{ $slot2 } जवळ".

journal.window.map.accuracy.remove.effect = { $storage } जागा मोकळी होते; नावे पुन्हा जवळच्या शहरावरून ठरतात.

journal.window.map.accuracy.status.verification.unavailable = इंस्टॉल केलेल्या अचूकता पॅकची पडताळणी करता आली नाही

journal.window.map.accuracy.storage.insufficient = पुरेशी मोकळी जागा नाही: स्थानाच्या अचूकतेसाठी { $required_storage } मोकळी जागा आणि त्याहून थोडी जास्त जागा आवश्यक आहे.

journal.window.map.accuracy.update.available = स्थानाची अचूकता चालू आहे. updates.solstone.app वरून नवीन डाउनलोड तयार आहे: { $size }.

journal.window.map.area.label.at.place = { $name }{ $slot1 }येथे

journal.window.map.area.label.inside = { $place }{ $slot1 }मध्ये

journal.window.map.area.label.inside.qualified = { $place }{ $slot2 }{ $qualifier }{ $slot1 }मध्ये

journal.window.map.area.label.near = { $place }{ $slot2 }{ $qualifier }{ $slot1 }जवळ

journal.window.map.area.label.near.place = { $name }{ $slot1 }जवळ

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = जवळ कोणतेही नाव असलेले शहर नसलेले ठिकाण

journal.window.map.attribution.base = towns from { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · borders from Natural Earth

journal.window.map.attribution.outlines = towns from { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · borders from Natural Earth · places and outlines from { $overture_start }Overture Maps{ $overture_end }

journal.window.map.attribution.places = towns from { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · borders from Natural Earth · places from { $overture_start }Overture Maps{ $overture_end }

journal.window.map.button.label.clear = साफ करा

journal.window.map.button.label.download.again = पुन्हा डाउनलोड करा

journal.window.map.button.label.fit = फिट करा

journal.window.map.button.label.remove.location.accuracy = स्थानाची अचूकता काढून टाका

journal.window.map.button.label.save = सेव्ह करा

journal.window.map.button.label.show.on.the.map = नकाशावर दाखवा

journal.window.map.button.label.update = अपडेट करा

journal.window.map.calendar.day.name = { $state ->
    [stops] { $date }, थांबे
    [elsewhere] { $date }, इतरत्र थांबे: { $places }
    [no-stops] { $date }, थांबे नाहीत
    [no-location] { $date }, कोणतेही स्थान ठेवलेले नाही
    [unreadable] { $date }, स्थान वाचता आले नाही
    [kept] { $date }, स्थान ठेवलेले
   *[unknown] { $date }, { $state_label }
}

journal.window.map.calendar.day.name.selected = { $state ->
    [stops] { $date }, थांबे, निवडलेल्या परिसरात थांबा आहे
    [elsewhere] { $date }, इतरत्र थांबे: { $places }, निवडलेल्या परिसरात थांबा आहे
    [no-stops] { $date }, थांबे नाहीत, निवडलेल्या परिसरात थांबा आहे
    [no-location] { $date }, कोणतेही स्थान ठेवलेले नाही, निवडलेल्या परिसरात थांबा आहे
    [unreadable] { $date }, स्थान वाचता आले नाही, निवडलेल्या परिसरात थांबा आहे
    [kept] { $date }, स्थान ठेवलेले, निवडलेल्या परिसरात थांबा आहे
   *[unknown] { $date }, { $state_label }, निवडलेल्या परिसरात थांबा आहे
}

journal.window.map.calendar.group.accessible.name = { $month }चे{ $slot1 }दिवस. दिवसांमधून फिरण्यासाठी ॲरो की वापरा.

journal.window.map.calendar.location.kept = स्थान ठेवलेले

journal.window.map.calendar.location.none = कोणतेही स्थान ठेवलेले नाही

journal.window.map.calendar.stops.elsewhere = इतरत्र थांबे

journal.window.map.calendar.stops.here = येथे थांबे

journal.window.map.calendar.stops.none = थांबे नाहीत

journal.window.map.count.area = { $quantity ->
    [one] { $count } परिसर
   *[other] { $count } परिसर
}

journal.window.map.count.day = { $quantity ->
    [one] { $count } दिवस
   *[other] { $count } दिवस
}

journal.window.map.count.night = { $quantity ->
    [one] { $count } रात्र
   *[other] { $count } रात्री
}

journal.window.map.count.photo = { $quantity ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}

journal.window.map.count.photo.over = { $quantity ->
    [one] { $duration } कालावधीतील { $count } फोटो
   *[other] { $duration } कालावधीतील { $count } फोटो
}

journal.window.map.count.reading = { $quantity ->
    [one] { $count } मोजमाप
   *[other] { $count } मोजमापे
}

journal.window.map.count.spot = { $quantity ->
    [one] { $count } जागा
   *[other] { $count } जागा
}

journal.window.map.count.visit = { $quantity ->
    [one] { $count } भेट
   *[other] { $count } भेटी
}

journal.window.map.date.long = { $weekday },{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.map.date.short = { $day }{ $slot1 }{ $month }

journal.window.map.date.short.weekday = { $weekday }{ $slot1 }{ $date }

journal.window.map.date.short.weekday.comma = { $weekday },{ $slot1 }{ $date }

journal.window.map.date.short.year = { $day }{ $slot1 }{ $month },{ $slot2 }{ $year }

journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $first }{ $slot1 }ते{ $slot2 }{ $last }

journal.window.map.day.location.none = तुमच्या जर्नलमध्ये { $date } या दिवसाचे कोणतेही स्थान नाही. स्थान पॉज केलेले किंवा बंद असू शकते, किंवा फोन तुमच्या जर्नलपर्यंत पोहोचला नसेल. यापैकी नेमके काय झाले हे तुमच्या जर्नलला सांगता येत नाही.

journal.window.map.device.android.phone = { $slot1 } फोन

journal.window.map.device.android.tablet = { $slot1 } टॅबलेट

journal.window.map.device.detail.tier.balanced = solstone ॲपमधील तपशिलाची पातळी: { $level_start }ठिकाणे + ये-जा{ $level_end }.

journal.window.map.device.detail.tier.full = solstone ॲपमधील तपशिलाची पातळी: { $level_start }संपूर्ण चित्र{ $level_end }.

journal.window.map.device.detail.tier.light = solstone ॲपमधील तपशिलाची पातळी: { $level_start }फक्त ठिकाणे{ $level_end }.

journal.window.map.device.from = { $device }{ $slot1 }कडून

journal.window.map.device.from.android.phone = तुमच्या android फोनवरून

journal.window.map.device.from.android.phone.named = तुमच्या android फोनवरून ({ $device_name })

journal.window.map.device.from.android.tablet = तुमच्या android टॅबलेटवरून

journal.window.map.device.from.android.tablet.named = तुमच्या android टॅबलेटवरून ({ $device_name })

journal.window.map.device.from.checkin = { $quantity ->
    [one] तुमच्या चेक-इनमधून
   *[other] तुमच्या चेक-इनमधून
}

journal.window.map.device.from.ipad = तुमच्या ipad वरून

journal.window.map.device.from.ipad.named = तुमच्या ipad वरून ({ $device_name })

journal.window.map.device.from.iphone = तुमच्या iphone वरून

journal.window.map.device.from.iphone.named = तुमच्या iphone वरून ({ $device_name })

journal.window.map.device.from.phone = तुमच्या फोनवरून

journal.window.map.device.from.phone.named = तुमच्या फोनवरून ({ $device_name })

journal.window.map.device.from.photo = { $quantity ->
    [one] तुमच्या फोटोमधून
   *[other] तुमच्या फोटोंमधून
}

journal.window.map.device.from.tablet = तुमच्या टॅबलेटवरून

journal.window.map.device.from.tablet.named = तुमच्या टॅबलेटवरून ({ $device_name })

journal.window.map.device.from.watch = तुमच्या वॉचवरून

journal.window.map.device.from.watch.named = तुमच्या वॉचवरून ({ $device_name })

journal.window.map.device.interrupted.android.phone = { $quantity ->
    [one] तुमच्या android फोनने कळवले की या दिवशी स्थान 1 वेळा मध्येच थांबले.
   *[other] तुमच्या android फोनने कळवले की या दिवशी स्थान { $count } वेळा मध्येच थांबले.
}

journal.window.map.device.interrupted.android.phone.twice = तुमच्या android फोनने कळवले की या दिवशी स्थान 2 वेळा मध्येच थांबले.

journal.window.map.device.interrupted.android.tablet = { $quantity ->
    [one] तुमच्या android टॅबलेटने कळवले की या दिवशी स्थान 1 वेळा मध्येच थांबले.
   *[other] तुमच्या android टॅबलेटने कळवले की या दिवशी स्थान { $count } वेळा मध्येच थांबले.
}

journal.window.map.device.interrupted.android.tablet.twice = तुमच्या android टॅबलेटने कळवले की या दिवशी स्थान 2 वेळा मध्येच थांबले.

journal.window.map.device.interrupted.ipad = { $quantity ->
    [one] तुमच्या ipad ने कळवले की या दिवशी स्थान 1 वेळा मध्येच थांबले.
   *[other] तुमच्या ipad ने कळवले की या दिवशी स्थान { $count } वेळा मध्येच थांबले.
}

journal.window.map.device.interrupted.ipad.twice = तुमच्या ipad ने कळवले की या दिवशी स्थान 2 वेळा मध्येच थांबले.

journal.window.map.device.interrupted.iphone = { $quantity ->
    [one] तुमच्या iphone ने कळवले की या दिवशी स्थान 1 वेळा मध्येच थांबले.
   *[other] तुमच्या iphone ने कळवले की या दिवशी स्थान { $count } वेळा मध्येच थांबले.
}

journal.window.map.device.interrupted.iphone.twice = तुमच्या iphone ने कळवले की या दिवशी स्थान 2 वेळा मध्येच थांबले.

journal.window.map.device.interrupted.phone = { $quantity ->
    [one] तुमच्या फोनने कळवले की या दिवशी स्थान 1 वेळा मध्येच थांबले.
   *[other] तुमच्या फोनने कळवले की या दिवशी स्थान { $count } वेळा मध्येच थांबले.
}

journal.window.map.device.interrupted.phone.twice = तुमच्या फोनने कळवले की या दिवशी स्थान 2 वेळा मध्येच थांबले.

journal.window.map.device.interrupted.tablet = { $quantity ->
    [one] तुमच्या टॅबलेटने कळवले की या दिवशी स्थान 1 वेळा मध्येच थांबले.
   *[other] तुमच्या टॅबलेटने कळवले की या दिवशी स्थान { $count } वेळा मध्येच थांबले.
}

journal.window.map.device.interrupted.tablet.twice = तुमच्या टॅबलेटने कळवले की या दिवशी स्थान 2 वेळा मध्येच थांबले.

journal.window.map.device.interrupted.unknown = { $quantity ->
    [one] तुमच्या { $device } ने कळवले की या दिवशी स्थान 1 वेळा मध्येच थांबले.
   *[other] तुमच्या { $device } ने कळवले की या दिवशी स्थान { $count } वेळा मध्येच थांबले.
}

journal.window.map.device.interrupted.unknown.twice = तुमच्या { $device } ने कळवले की या दिवशी स्थान 2 वेळा मध्येच थांबले.

journal.window.map.device.interrupted.watch = { $quantity ->
    [one] तुमच्या वॉचने कळवले की या दिवशी स्थान 1 वेळा मध्येच थांबले.
   *[other] तुमच्या वॉचने कळवले की या दिवशी स्थान { $count } वेळा मध्येच थांबले.
}

journal.window.map.device.interrupted.watch.twice = तुमच्या वॉचने कळवले की या दिवशी स्थान 2 वेळा मध्येच थांबले.

journal.window.map.device.phone = फोन

journal.window.map.device.possessive = तुमचे{ $slot1 }{ $device }

journal.window.map.device.possessive.named = तुमचे{ $slot1 }{ $device }{ $slot2 }({ $name })

journal.window.map.device.precision.off = तुमच्या { $device } वर solstone साठी अचूक स्थान बंद आहे, त्यामुळे त्यातील वाचने इमारतीचे नाही तर शहराचे नाव देतात.

journal.window.map.device.precision.off.android.phone = तुमच्या android फोनवर solstone साठी अचूक स्थान बंद आहे, त्यामुळे त्यातील वाचने इमारतीचे नाही तर शहराचे नाव देतात.

journal.window.map.device.precision.off.android.tablet = तुमच्या android टॅबलेटवर solstone साठी अचूक स्थान बंद आहे, त्यामुळे त्यातील वाचने इमारतीचे नाही तर शहराचे नाव देतात.

journal.window.map.device.precision.off.ipad = तुमच्या ipad वर solstone साठी अचूक स्थान बंद आहे, त्यामुळे त्यातील वाचने इमारतीचे नाही तर शहराचे नाव देतात.

journal.window.map.device.precision.off.iphone = तुमच्या iphone वर solstone साठी अचूक स्थान बंद आहे, त्यामुळे त्यातील वाचने इमारतीचे नाही तर शहराचे नाव देतात.

journal.window.map.device.precision.off.phone = तुमच्या फोनवर solstone साठी अचूक स्थान बंद आहे, त्यामुळे त्यातील वाचने इमारतीचे नाही तर शहराचे नाव देतात.

journal.window.map.device.precision.off.tablet = तुमच्या टॅबलेटवर solstone साठी अचूक स्थान बंद आहे, त्यामुळे त्यातील वाचने इमारतीचे नाही तर शहराचे नाव देतात.

journal.window.map.device.precision.off.watch = तुमच्या वॉचवर solstone साठी अचूक स्थान बंद आहे, त्यामुळे त्यातील वाचने इमारतीचे नाही तर शहराचे नाव देतात.

journal.window.map.device.stay.android.phone = तुमच्या android फोनवरील वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.android.phone.named = तुमच्या android फोनवरील ({ $device_name }) वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.android.tablet = तुमच्या android टॅबलेटवरील वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.android.tablet.named = तुमच्या android टॅबलेटवरील ({ $device_name }) वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.ipad = तुमच्या ipad वरील वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.ipad.named = तुमच्या ipad वरील ({ $device_name }) वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.iphone = तुमच्या iphone वरील वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.iphone.named = तुमच्या iphone वरील ({ $device_name }) वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.phone = तुमच्या फोनवरील वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.phone.named = तुमच्या फोनवरील ({ $device_name }) वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.tablet = तुमच्या टॅबलेटवरील वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.tablet.named = तुमच्या टॅबलेटवरील ({ $device_name }) वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.watch = तुमच्या वॉचवरील वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.stay.watch.named = तुमच्या वॉचवरील ({ $device_name }) वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.device.tablet = टॅबलेट

journal.window.map.device.visit.android.phone = तुमच्या android फोनने कळवलेली भेट

journal.window.map.device.visit.android.phone.named = तुमच्या android फोनने ({ $device_name }) कळवलेली भेट

journal.window.map.device.visit.android.tablet = तुमच्या android टॅबलेटने कळवलेली भेट

journal.window.map.device.visit.android.tablet.named = तुमच्या android टॅबलेटने ({ $device_name }) कळवलेली भेट

journal.window.map.device.visit.ipad = तुमच्या ipad ने कळवलेली भेट

journal.window.map.device.visit.ipad.named = तुमच्या ipad ने ({ $device_name }) कळवलेली भेट

journal.window.map.device.visit.iphone = तुमच्या iphone ने कळवलेली भेट

journal.window.map.device.visit.iphone.named = तुमच्या iphone ने ({ $device_name }) कळवलेली भेट

journal.window.map.device.visit.phone = तुमच्या फोनने कळवलेली भेट

journal.window.map.device.visit.phone.named = तुमच्या फोनने ({ $device_name }) कळवलेली भेट

journal.window.map.device.visit.tablet = तुमच्या टॅबलेटने कळवलेली भेट

journal.window.map.device.visit.tablet.named = तुमच्या टॅबलेटने ({ $device_name }) कळवलेली भेट

journal.window.map.device.visit.watch = तुमच्या वॉचने कळवलेली भेट

journal.window.map.device.visit.watch.named = तुमच्या वॉचने ({ $device_name }) कळवलेली भेट

journal.window.map.disclosure.label.how.nights.are.counted = रात्री कशा मोजल्या जातात

journal.window.map.disclosure.label.how.places.are.worked.out = ठिकाणे कशी ठरवली जातात

journal.window.map.disclosure.label.how.the.month.is.drawn = महिना कसा रेखाटला जातो

journal.window.map.disclosure.label.how.this.is.drawn = हे कसे काढले जाते

journal.window.map.disclosure.label.licences = लायसन्स

journal.window.map.disclosure.label.why.these.words = हे शब्द का

journal.window.map.entry.area.town.away.reason = { $town } हे या परिसराचे सर्वोत्तम प्रतिनिधित्व करणारे शहर आहे, { $distance } दूर.

journal.window.map.entry.checkin.margin.too.wide = या चेक-इनचे ठिकाण संपूर्ण शहर किंवा परिसर असू शकते; इमारत किंवा जवळची ठिकाणे सांगण्यासाठी हे क्षेत्र खूप मोठे आहे.

journal.window.map.entry.checkin.within = या चेक-इनचे स्थान, त्याच्या संभाव्य त्रुटीच्या मर्यादेसह, { $area } मध्ये आहे.

journal.window.map.entry.checkin.within.inside.place = या चेक-इनचे स्थान { $margin } इतक्या अंतरात आहे, आणि ते संपूर्ण क्षेत्र { $place } मध्ये आहे.

journal.window.map.entry.checkin.within.near.place = { $place } येथून { $distance } दूर आहे; चेक-इनचे स्थान { $margin } इतक्या अंतरात आहे.

journal.window.map.entry.checkin.within.near.place.category = { $place } ({ $category }) येथून { $distance } दूर आहे; चेक-इनचे स्थान { $margin } इतक्या अंतरात आहे.

journal.window.map.entry.lines.unreadable = { $quantity ->
    [one] तुमच्या जर्नलला वाचता न आलेली { $count } ओळ
   *[other] तुमच्या जर्नलला वाचता न आलेल्या { $count } ओळी
}

journal.window.map.entry.margin.within = ते संपूर्ण क्षेत्र { $area } मध्ये आहे.

journal.window.map.entry.open.arrival = { $departure } पर्यंत, येण्याची वेळ माहीत नाही

journal.window.map.entry.open.departure = { $arrival } पासून, निघण्याची वेळ कळवलेली नाही

journal.window.map.entry.photo.within = या फोटोचे स्थान, त्याच्या संभाव्य त्रुटीच्या मर्यादेसह, { $area } मध्ये आहे.

journal.window.map.entry.photo.within.inside.place = या फोटोचे स्थान { $margin } इतक्या अंतरात आहे, आणि ते संपूर्ण क्षेत्र { $place } मध्ये आहे.

journal.window.map.entry.photo.within.near.place = { $place } येथून { $distance } दूर आहे; फोटोचे स्थान { $margin } इतक्या अंतरात आहे.

journal.window.map.entry.photo.within.near.place.category = { $place } ({ $category }) येथून { $distance } दूर आहे; फोटोचे स्थान { $margin } इतक्या अंतरात आहे.

journal.window.map.entry.photo.within.too.wide = या फोटोचे स्थान { $margin } इतक्या अंतरात आहे; इमारत किंवा जवळची ठिकाणे सांगण्यासाठी हे क्षेत्र खूप मोठे आहे.

journal.window.map.entry.precision.approximate = अंदाजे

journal.window.map.entry.readings.rough = { $quantity ->
    [one] { $count } वाचन ढोबळ आहे, संभाव्य त्रुटीची मर्यादा { $distance } किंवा अधिक
   *[other] { $count } वाचने ढोबळ आहेत, प्रत्येकी संभाव्य त्रुटीची मर्यादा { $distance } किंवा अधिक
}

journal.window.map.entry.readings.within = येथील प्रत्येक वाचन, त्याच्या संभाव्य त्रुटीच्या मर्यादेसह, { $area } मध्ये आहे.

journal.window.map.entry.reported.visit = { $device }{ $slot1 }ने{ $slot2 }कळवलेली भेट

journal.window.map.entry.stay.precise.within.reason = { $quantity ->
    [one] या मुक्कामासाठी { $count } अचूक वाचन सूचीत आहे.
   *[other] पहिल्या वाचनापासून किमान 5 मिनिटे { $distance } इतक्या अंतरात राहिलेल्या { $count } अचूक वाचनांवरून तुमच्या जर्नलने हा मुक्काम काढला. त्याच्या वेळा पहिल्या आणि शेवटच्या वाचनाच्या आहेत.
}

journal.window.map.entry.stay.recorded.device = { $device } कडील वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.entry.stay.within = ही वाचने, त्यांच्या संभाव्य त्रुटीच्या मर्यादांसह, सर्व { $area } मध्ये आहेत.

journal.window.map.entry.stay.within.inside.place = ही वाचने, त्यांच्या संभाव्य त्रुटीच्या मर्यादांसह, त्यांच्या केंद्रापासून { $margin } इतक्या अंतरात आहेत, आणि ते संपूर्ण क्षेत्र { $place } मध्ये आहे.

journal.window.map.entry.stay.within.near.place = { $place } येथून { $distance } दूर आहे; ही वाचने, त्यांच्या संभाव्य त्रुटीच्या मर्यादांसह, त्यांच्या केंद्रापासून { $margin } इतक्या अंतरात आहेत.

journal.window.map.entry.stay.within.near.place.category = { $place } ({ $category }) येथून { $distance } दूर आहे; ही वाचने, त्यांच्या संभाव्य त्रुटीच्या मर्यादांसह, त्यांच्या केंद्रापासून { $margin } इतक्या अंतरात आहेत.

journal.window.map.entry.time.arrival = { $time }{ $slot1 }वाजता पोहोचले

journal.window.map.entry.time.departure = { $time }{ $slot1 }वाजता निघाले

journal.window.map.entry.time.missing.arrival = येण्याची वेळ माहीत नाही

journal.window.map.entry.time.missing.departure = निघण्याची वेळ कळवलेली नाही

journal.window.map.entry.transcripts.segments = { $quantity ->
    [one] आठवणींमध्ये उघडा: { $count } भाग
   *[other] आठवणींमध्ये उघडा: { $count } भाग
}

journal.window.map.entry.visit.within = तुमच्या डिव्हाइसचे स्थान, त्याच्या संभाव्य त्रुटीच्या मर्यादेसह, { $area } मध्ये आहे.

journal.window.map.entry.visit.within.inside.place = तुमच्या डिव्हाइसने तुम्हाला { $margin } इतक्या अंतरात दाखवले आहे, आणि ते संपूर्ण क्षेत्र { $place } मध्ये आहे.

journal.window.map.entry.visit.within.near.place = { $place } येथून { $distance } दूर आहे; तुमच्या डिव्हाइसने तुम्हाला { $margin } इतक्या अंतरात दाखवले आहे.

journal.window.map.entry.visit.within.near.place.category = { $place } ({ $category }) येथून { $distance } दूर आहे; तुमच्या डिव्हाइसने तुम्हाला { $margin } इतक्या अंतरात दाखवले आहे.

journal.window.map.entry.visit.within.too.wide = तुमच्या डिव्हाइसने तुम्हाला { $margin } इतक्या अंतरात दाखवले आहे; इमारत किंवा जवळची ठिकाणे सांगण्यासाठी हे क्षेत्र खूप मोठे आहे.

journal.window.map.field.label.call.it = याला म्हणा

journal.window.map.field.label.hide.this.place = हे ठिकाण लपवा

journal.window.map.field.label.name = नाव

journal.window.map.heading.couldn.t.open.this.day.s = या दिवसाचे स्थान उघडता आले नाही.

journal.window.map.heading.no.location.in.your.journal.yet = तुमच्या जर्नलमध्ये अजून कोणतेही स्थान नाही

journal.window.map.heading.no.location.kept.for.this.day = या दिवसासाठी कोणतेही स्थान ठेवलेले नाही

journal.window.map.label.about.distance = सुमारे { $distance }

journal.window.map.leaflet.zoom.in = झूम इन करा

journal.window.map.leaflet.zoom.out = झूम आउट करा

journal.window.map.link.label.next.month = पुढचा महिना

journal.window.map.link.label.open.in.transcripts = आठवणींमध्ये उघडा

journal.window.map.link.label.open.the.day = दिवस उघडा

journal.window.map.link.label.place = ठिकाण

journal.window.map.link.label.places = ठिकाणे

journal.window.map.link.label.previous.month = मागील महिना

journal.window.map.link.label.the.day = तो दिवस

journal.window.map.link.label.the.week.after = त्यानंतरचा आठवडा

journal.window.map.link.label.the.week.before = आधीचा आठवडा

journal.window.map.link.label.this.month = हा महिना

journal.window.map.link.label.this.week = हा आठवडा

journal.window.map.month.area.around = { $name }{ $slot1 }च्या आसपास

journal.window.map.month.area.clipped = फक्त { $month }मधील भाग मोजला जातो.

journal.window.map.month.area.days.in.month = { $quantity ->
    [one] या महिन्यात { $count } दिवस
   *[other] या महिन्यात { $count } दिवस
}

journal.window.map.month.area.days.ratio = { $days_in_month } पैकी { $days_with_stops }

journal.window.map.month.area.days.show.all = { $quantity ->
    [one] { $count } दिवस दाखवा
   *[other] सर्व { $count } दिवस दाखवा
}

journal.window.map.month.area.distance.first = { $direction ->
   *[east] सूचीतील पहिल्या परिसराच्या पूर्वेस { $distance }
    [north-east] सूचीतील पहिल्या परिसराच्या ईशान्येस { $distance }
    [north] सूचीतील पहिल्या परिसराच्या उत्तरेस { $distance }
    [north-west] सूचीतील पहिल्या परिसराच्या वायव्येस { $distance }
    [west] सूचीतील पहिल्या परिसराच्या पश्चिमेस { $distance }
    [south-west] सूचीतील पहिल्या परिसराच्या नैऋत्येस { $distance }
    [south] सूचीतील पहिल्या परिसराच्या दक्षिणेस { $distance }
    [south-east] सूचीतील पहिल्या परिसराच्या आग्नेयेस { $distance }
}

journal.window.map.month.area.distance.month = { $direction ->
   *[east] सर्वाधिक दिवस असलेल्या परिसराच्या पूर्वेस { $distance }
    [north-east] सर्वाधिक दिवस असलेल्या परिसराच्या ईशान्येस { $distance }
    [north] सर्वाधिक दिवस असलेल्या परिसराच्या उत्तरेस { $distance }
    [north-west] सर्वाधिक दिवस असलेल्या परिसराच्या वायव्येस { $distance }
    [west] सर्वाधिक दिवस असलेल्या परिसराच्या पश्चिमेस { $distance }
    [south-west] सर्वाधिक दिवस असलेल्या परिसराच्या नैऋत्येस { $distance }
    [south] सर्वाधिक दिवस असलेल्या परिसराच्या दक्षिणेस { $distance }
    [south-east] सर्वाधिक दिवस असलेल्या परिसराच्या आग्नेयेस { $distance }
}

journal.window.map.month.area.distance.trip = { $direction ->
   *[east] या सहलीतील सर्वाधिक दिवस असलेल्या परिसराच्या पूर्वेस { $distance }
    [north-east] या सहलीतील सर्वाधिक दिवस असलेल्या परिसराच्या ईशान्येस { $distance }
    [north] या सहलीतील सर्वाधिक दिवस असलेल्या परिसराच्या उत्तरेस { $distance }
    [north-west] या सहलीतील सर्वाधिक दिवस असलेल्या परिसराच्या वायव्येस { $distance }
    [west] या सहलीतील सर्वाधिक दिवस असलेल्या परिसराच्या पश्चिमेस { $distance }
    [south-west] या सहलीतील सर्वाधिक दिवस असलेल्या परिसराच्या नैऋत्येस { $distance }
    [south] या सहलीतील सर्वाधिक दिवस असलेल्या परिसराच्या दक्षिणेस { $distance }
    [south-east] या सहलीतील सर्वाधिक दिवस असलेल्या परिसराच्या आग्नेयेस { $distance }
}

journal.window.map.month.area.live.days = { $quantity ->
    [one] { $name }, या महिन्यात { $count } दिवस
   *[other] { $name }, या महिन्यात { $count } दिवस
}

journal.window.map.month.area.open.stops = { $quantity ->
    [one] 1 भेटीमध्ये येण्याची किंवा निघण्याची वेळ नाही, त्यामुळे तिचा वेळ तासांच्या किंवा रात्रींच्या मोजणीत धरलेला नाही. तिचा दिवस तरीही मोजला जातो.
   *[other] { $count } भेटींमध्ये येण्याची किंवा निघण्याची वेळ नाही, त्यामुळे त्यांचा वेळ तासांच्या किंवा रात्रींच्या मोजणीत धरलेला नाही. त्यांचे दिवस तरीही मोजले जातात.
}

journal.window.map.month.area.size = { $size } रुंदीचा परिसर

journal.window.map.month.areas.list.region = { $quantity ->
    [one] { $area } येथील { $count } परिसर, सर्वाधिक दिवस असलेले आधी.
   *[other] { $area } येथील { $count } परिसर, सर्वाधिक दिवस असलेले आधी.
}

journal.window.map.month.areas.list.region.home = { $quantity ->
    [one] { $area } च्या आसपास { $count } परिसर, सर्वाधिक दिवस असलेले आधी.
   *[other] { $area } च्या आसपास { $count } परिसर, सर्वाधिक दिवस असलेले आधी.
}

journal.window.map.month.areas.list.region.shared = { $quantity ->
    [one] { $area } येथील { $count } परिसर, सर्व { $region } मध्ये, सर्वाधिक दिवस असलेले आधी.
   *[other] { $area } येथील { $count } परिसर, सर्व { $region } मध्ये, सर्वाधिक दिवस असलेले आधी.
}

journal.window.map.month.areas.list.region.shared.home = { $quantity ->
    [one] { $area } च्या आसपास { $count } परिसर, सर्व { $region } मध्ये, सर्वाधिक दिवस असलेले आधी.
   *[other] { $area } च्या आसपास { $count } परिसर, सर्व { $region } मध्ये, सर्वाधिक दिवस असलेले आधी.
}

journal.window.map.month.areas.list.trip = { $quantity ->
    [one] सहल ({ $date }): { $count } परिसर, सर्वाधिक दिवस असलेले आधी.
   *[other] सहल ({ $date }): { $count } परिसर, सर्वाधिक दिवस असलेले आधी.
}

journal.window.map.month.areas.list.trip.shared = { $quantity ->
    [one] सहल ({ $date }): { $count } परिसर, सर्व { $region } मध्ये, सर्वाधिक दिवस असलेले आधी.
   *[other] सहल ({ $date }): { $count } परिसर, सर्व { $region } मध्ये, सर्वाधिक दिवस असलेले आधी.
}

journal.window.map.month.areas.live.zoom = { $quantity ->
    [one] { $count } परिसरावर झूम इन केले
   *[other] { $count } परिसरांवर झूम इन केले
}

journal.window.map.month.areas.outlined = { $quantity ->
    [one] { $count } परिसराची बाह्यरेषा काढली
   *[other] { $count } परिसरांच्या बाह्यरेषा काढल्या
}

journal.window.map.month.areas.outside.show.all = { $quantity ->
    [one] नकाशाबाहेर { $count } परिसर · सर्व दाखवा
   *[other] नकाशाबाहेर { $count } परिसर · सर्व दाखवा
}

journal.window.map.month.areas.show.all = { $quantity ->
    [one] { $count } परिसर दाखवा
   *[other] सर्व { $count } परिसर दाखवा
}

journal.window.map.month.choice.trip.dates = सहलीत ({ $date })

journal.window.map.month.day.location.none = तुमच्या जर्नलमध्ये{ $slot1 }{ $date } या दिवसाचे कोणतेही स्थान नाही. स्थान पॉज केलेले किंवा बंद असू शकते, किंवा फोन तुमच्या जर्नलपर्यंत पोहोचला नसेल. यापैकी नेमके काय झाले हे तुमच्या जर्नलला सांगता येत नाही.

journal.window.map.month.day.stay.readings = { $quantity ->
    [one] या मुक्कामासाठी तुमच्या फोनवरील { $count } वाचन सूचीत आहे
   *[other] तुमच्या फोनवरील { $count } वाचनांवरून तुमच्या जर्नलने काढलेला मुक्काम
}

journal.window.map.month.days.show.fewer = कमी दिवस दाखवा

journal.window.map.month.explanation.midnight = फक्त{ $slot1 }{ $month }मधील{ $slot2 }वेळ मोजली जाते.{ $slot3 }{ $day }{ $slot4 }{ $previous }{ $slot5 }रोजी सुरू झालेली भेट मध्यरात्रीपासून मोजली जाते.

journal.window.map.month.heading = { $month }{ $slot1 }{ $year }

journal.window.map.month.live.areas.all = सर्व परिसर दाखवत आहे

journal.window.map.month.live.choice.none = काहीही निवडलेले नाही

journal.window.map.month.live.fit = नकाशा फिट केला

journal.window.map.month.live.showing.choice = { $name }{ $slot1 }दाखवत आहे

journal.window.map.month.live.showing.home = { $area } च्या आसपासचे दाखवत आहे

journal.window.map.month.live.zoomed.in = झूम इन केले

journal.window.map.month.live.zoomed.out = झूम आउट केले

journal.window.map.month.location.gaps = { $quantity ->
    [one] { $count } दिवशी कोणतेही स्थान ठेवलेले नाही.
   *[other] { $count } दिवसांत कोणतेही स्थान ठेवलेले नाही.
}

journal.window.map.month.map.area.summary = { $shaded_quantity ->
    [one] { $area } चा नकाशा: { $shaded_areas } गडद केलेला परिसर, रुंदी { $size }. हाच परिसर "या महिन्यातील परिसर" खाली सूचीत आहे.
   *[other] { $area } चा नकाशा: { $shaded_areas } गडद केलेले परिसर, प्रत्येक { $size } रुंदीचा. हेच परिसर "या महिन्यातील परिसर" खाली सूचीत आहेत.
}

journal.window.map.month.map.area.summary.home = { $shaded_quantity ->
    [one] { $area } च्या आसपासच्या परिसराचा नकाशा: { $shaded_areas } गडद केलेला परिसर, रुंदी { $size }. हाच परिसर "या महिन्यातील परिसर" खाली सूचीत आहे.
   *[other] { $area } च्या आसपासच्या परिसराचा नकाशा: { $shaded_areas } गडद केलेले परिसर, प्रत्येक { $size } रुंदीचा. हेच परिसर "या महिन्यातील परिसर" खाली सूचीत आहेत.
}

journal.window.map.month.map.group.summary = { $shaded_quantity ->
    [one] { $area_quantity ->
        [one] { $area } चा नकाशा: { $shaded_areas } गडद केलेला परिसर, रुंदी { $size }, यात "या महिन्यातील परिसर" खाली सूचीत असलेला { $areas } परिसर समाविष्ट आहे.
       *[other] { $area } चा नकाशा: { $shaded_areas } गडद केलेला परिसर, रुंदी { $size }, यात "या महिन्यातील परिसर" खाली सूचीत असलेले { $areas } परिसर समाविष्ट आहेत.
    }
   *[other] { $area_quantity ->
        [one] { $area } चा नकाशा: { $shaded_areas } गडद केलेले परिसर, प्रत्येक { $size } रुंदीचा, यात "या महिन्यातील परिसर" खाली सूचीत असलेला { $areas } परिसर समाविष्ट आहे.
       *[other] { $area } चा नकाशा: { $shaded_areas } गडद केलेले परिसर, प्रत्येक { $size } रुंदीचा, यात "या महिन्यातील परिसर" खाली सूचीत असलेले { $areas } परिसर समाविष्ट आहेत.
    }
}

journal.window.map.month.map.group.summary.home = { $shaded_quantity ->
    [one] { $area_quantity ->
        [one] { $area } च्या आसपासच्या परिसराचा नकाशा: { $shaded_areas } गडद केलेला परिसर, रुंदी { $size }, यात "या महिन्यातील परिसर" खाली सूचीत असलेला { $areas } परिसर समाविष्ट आहे.
       *[other] { $area } च्या आसपासच्या परिसराचा नकाशा: { $shaded_areas } गडद केलेला परिसर, रुंदी { $size }, यात "या महिन्यातील परिसर" खाली सूचीत असलेले { $areas } परिसर समाविष्ट आहेत.
    }
   *[other] { $area_quantity ->
        [one] { $area } च्या आसपासच्या परिसराचा नकाशा: { $shaded_areas } गडद केलेले परिसर, प्रत्येक { $size } रुंदीचा, यात "या महिन्यातील परिसर" खाली सूचीत असलेला { $areas } परिसर समाविष्ट आहे.
       *[other] { $area } च्या आसपासच्या परिसराचा नकाशा: { $shaded_areas } गडद केलेले परिसर, प्रत्येक { $size } रुंदीचा, यात "या महिन्यातील परिसर" खाली सूचीत असलेले { $areas } परिसर समाविष्ट आहेत.
    }
}

journal.window.map.month.map.nothing.drawn = येथे काहीही काढलेले नाही

journal.window.map.month.readings.undrawn = { $quantity ->
    [one] काढलेले नाही: { $count } वाचन.
   *[other] काढलेली नाहीत: { $count } वाचने.
}

journal.window.map.month.stops.calendar = { $stops_quantity ->
    [one] { $days_in_month } पैकी { $days_with_stops } दिवसात थांबे आहेत
   *[other] { $days_in_month } पैकी { $days_with_stops } दिवसांत थांबे आहेत
}

journal.window.map.month.stops.glance = { $stops_quantity ->
    [one] { $days_in_month } पैकी { $days_with_stops } दिवसात थांबे आहेत.
   *[other] { $days_in_month } पैकी { $days_with_stops } दिवसांत थांबे आहेत.
}

journal.window.map.month.stops.glance.home.days = { $stops_quantity ->
    [one] { $days_in_month } पैकी { $days_with_stops } दिवसात थांबे आहेत: { $home_area } च्या आसपास { $home_days }.
   *[other] { $days_in_month } पैकी { $days_with_stops } दिवसांत थांबे आहेत: { $home_area } च्या आसपास { $home_days }.
}

journal.window.map.month.stops.glance.trips.far.days = { $trip_quantity ->
    [one] { $days_in_month } पैकी { $days_with_stops } { $stops_quantity ->
        [one] दिवसात
       *[other] दिवसांत
    } थांबे आहेत: { $home_area } च्या आसपास { $home_days }, आणि { $distance } इतक्या अंतरापेक्षा जास्त दूर { $trips } सहल.
   *[other] { $days_in_month } पैकी { $days_with_stops } { $stops_quantity ->
        [one] दिवसात
       *[other] दिवसांत
    } थांबे आहेत: { $home_area } च्या आसपास { $home_days }, आणि { $distance } इतक्या अंतरापेक्षा जास्त दूर { $trips } सहली.
}

journal.window.map.month.stops.undrawn.hidden = { $quantity ->
    [one] तुम्ही लपवलेले एक ठिकाण
   *[other] तुम्ही लपवलेली { $count } ठिकाणे
}

journal.window.map.month.stops.undrawn.over.margin = { $quantity ->
    [one] { $count } थांबा, ज्याची संभाव्य त्रुटीची मर्यादा { $margin } इतक्या अंतरापेक्षा जास्त आहे किंवा कळवलेलीच नाही
   *[other] { $count } थांबे, ज्यांची संभाव्य त्रुटीची मर्यादा { $margin } इतक्या अंतरापेक्षा जास्त आहे किंवा कळवलेलीच नाही
}

journal.window.map.month.strip.faded.bar = फिकट होत जाणाऱ्या पट्टीमध्ये येण्याची किंवा निघण्याची वेळ नाही.

journal.window.map.month.strip.visits.and.stays = भरलेल्या पट्ट्या कळवलेले थांबे दाखवतात. बाह्यरेषा असलेल्या पट्ट्या तुमच्या जर्नलने काढलेले मुक्काम दाखवतात.

journal.window.map.month.time.all.day = दिवसभर

journal.window.map.month.time.from = { $time }{ $slot1 }पासून

journal.window.map.month.time.until = { $time }{ $slot1 }पर्यंत

journal.window.map.month.zoom.notice = झूम इन केले आहे.

journal.window.map.months.label.april = एप्रिल

journal.window.map.months.label.august = ऑगस्ट

journal.window.map.months.label.december = डिसेंबर

journal.window.map.months.label.february = फेब्रुवारी

journal.window.map.months.label.january = जानेवारी

journal.window.map.months.label.july = जुलै

journal.window.map.months.label.june = जून

journal.window.map.months.label.march = मार्च

journal.window.map.months.label.may = मे

journal.window.map.months.label.november = नोव्हेंबर

journal.window.map.months.label.october = ऑक्टोबर

journal.window.map.months.label.september = सप्टेंबर

journal.window.map.navigation.go.day = { $date } या दिवसावर जा

journal.window.map.navigation.go.month = { $month } { $year } वर जा

journal.window.map.option.label.home = घर

journal.window.map.option.label.nothing = काही नाही

journal.window.map.option.label.work = काम

journal.window.map.place.named.link = तुम्ही "{ $name }" नाव दिलेले ठिकाण

journal.window.map.place.named.reason = तुम्ही या ठिकाणाला "{ $name }" असे नाव दिले.

journal.window.map.place.recorded.range = { $first } ते { $last }

journal.window.map.place.recorded.range.today = { $first } ते आज

journal.window.map.place.reload = हे ठिकाण पुन्हा लोड करा

journal.window.map.place.saved.unavailable = सेव्ह केले. तुमच्या जर्नलला हे ठिकाण पुन्हा उघडता आले नाही.

journal.window.map.place.stays.show.more = आणखी दाखवा ({ $remaining } बाकी)

journal.window.map.place.visibility.hidden = · लपवलेले

journal.window.map.response.accuracy.busy = स्थानाची अचूकता आधीच डाउनलोड होत आहे.

journal.window.map.response.accuracy.busy.detail = डाउनलोड सुरू आहे

journal.window.map.response.accuracy.download.failed = स्थानाची अचूकता डाउनलोड करता आली नाही.

journal.window.map.response.accuracy.not.offered = तुमच्या जर्नलच्या या आवृत्तीत स्थानाच्या अचूकतेचे डाउनलोड उपलब्ध नाही.

journal.window.map.response.accuracy.not.offered.detail = काहीही उपलब्ध नाही

journal.window.map.response.accuracy.remove.failed = स्थानाची अचूकता काढून टाकता आली नाही.

journal.window.map.response.area.unavailable = तुमच्या जर्नलसोबत आलेली ठिकाणांची नावे वाचता आली नाहीत.

journal.window.map.response.day.invalid = तो दिवस वापरता आला नाही.

journal.window.map.response.day.invalid.detail = दिवस सापडला नाही

journal.window.map.response.edit.alias = { $slot1 } चे मूल्य { $slot2 }, { $slot3 } किंवा { $slot4 } असले पाहिजे

journal.window.map.response.edit.body = विनंतीचा मजकूर { $slot1 } ऑब्जेक्ट असला पाहिजे

journal.window.map.response.edit.failed = तो बदल सेव्ह करता आला नाही.

journal.window.map.response.edit.hidden = { $slot1 } चे मूल्य { $slot2 } किंवा { $slot3 } असले पाहिजे

journal.window.map.response.edit.invalid = तो बदल वापरता आला नाही.

journal.window.map.response.edit.name = { $slot1 } स्ट्रिंग किंवा { $slot2 } असले पाहिजे

journal.window.map.response.month.invalid = तो महिना वापरता आला नाही.

journal.window.map.response.month.invalid.detail = महिना { $slot1 } स्वरूपात असला पाहिजे

journal.window.map.response.place.unknown = ते ठिकाण तुमच्या जर्नलमध्ये नाही.

journal.window.map.response.place.unknown.detail = ठिकाण सापडले नाही

journal.window.map.response.places.unavailable = तुमच्या जर्नलला ठिकाणांची सूची वाचता आली नाही, त्यामुळे तुम्ही कोणती ठिकाणे लपवली आहेत हे नकाशा सांगू शकत नाही.

journal.window.map.section.heading.areas.this.month = या महिन्यातील परिसर

journal.window.map.section.heading.day.by.day = दिवसानुसार

journal.window.map.section.heading.deleting.any.of.this = यापैकी काहीही हटवणे

journal.window.map.section.heading.edit.this.place = हे ठिकाण संपादित करा

journal.window.map.section.heading.location.accuracy = स्थानाची अचूकता

journal.window.map.section.heading.the.day.in.order = दिवस, क्रमाने

journal.window.map.section.heading.the.map = नकाशा

journal.window.map.section.heading.the.month.at.a.glance = महिना एका दृष्टिक्षेपात

journal.window.map.section.heading.visits.and.stays.here = येथील भेटी आणि मुक्काम

journal.window.map.status.text.couldn.t.open.this.month.s = या महिन्याचे स्थान उघडता आले नाही.

journal.window.map.text.loading = लोड होत आहे…

journal.window.map.text.loading.this.day.s.location = या दिवसाचे स्थान लोड होत आहे…

journal.window.map.text.loading.your.journal.s.location = तुमच्या जर्नलचे स्थान लोड होत आहे…

journal.window.map.time.since = { $start } पासून

journal.window.map.time.since.day = { $start } पासून

journal.window.map.time.until = { $end } पर्यंत

journal.window.map.time.until.day = { $end } पर्यंत

journal.window.map.visible.text.a.hidden.place.is.off.the = लपवलेले ठिकाण नकाशावरून काढले जाते, आणि तुम्ही दररोज कुठे होता याबद्दल तुमचे जर्नल जे लिहिते त्यातून ते वगळले जाते: शोधामध्ये, कनेक्ट केलेल्या एजंटांसाठी आणि ॲक्टिव्हिटींमध्ये. नवीन दिवसाच्या गोषवाऱ्यांमधूनही ते वगळले जाते.

journal.window.map.visible.text.a.night.counts = एखाद्या ठिकाणची भेट किंवा मुक्काम { $from } आणि { $to } दरम्यान किमान दोन तास असेल तेव्हा एक रात्र मोजली जाते.

journal.window.map.visible.text.a.place.is.a.spot.your = ठिकाण म्हणजे अशी जागा जिथे दोन वेगवेगळ्या तारखांना तुमच्या फोनने भेट कळवली किंवा मुक्काम होता, आणि त्या एकाच जागेत मोजण्याइतक्या जवळ होत्या. अंदाजे स्थानावरून कधीही ठिकाण तयार होत नाही.

journal.window.map.visible.text.a.place.lasts.as.long.as = ज्या भागावरून ठिकाण तयार झाले तो भाग असेपर्यंतच ते राहते. आठवणी व्ह्यूमध्ये ते भाग हटवले की ठिकाण आणि त्याचे नावही निघून जाते.

journal.window.map.visible.text.a.place.starts.from.visits.within = दोन किंवा अधिक तारखांवरील भेटी किंवा मुक्काम एकमेकांपासून { $near } इतक्या अंतरात आणि इतर कोणत्याही ठिकाणापासून { $apart } इतक्या अंतरापेक्षा जास्त दूर असतील तर ठिकाण तयार होते. नंतरच्या { $near } इतक्या अंतरातल्या भेटी किंवा मुक्काम त्यात जोडले जातात. { $near } इतक्या अंतरापेक्षा जास्त संभाव्य त्रुटीची मर्यादा असलेल्या भेटी किंवा मुक्कामामुळे कधीही ठिकाण तयार होत नाही किंवा जोडले जात नाही.

journal.window.map.visible.text.a.place.you.hid.isn.t = तुम्ही लपवलेले ठिकाण नकाशावर काढले जात नाही. त्याच्या भेटी अजूनही प्रत्येक दिवसाच्या सूचीमध्ये दिसतात.

journal.window.map.visible.text.a.stay.is.worked.out.within = ज्या अचूक वाचनांमध्ये 5 मिनिटांपेक्षा जास्त अंतर नाही आणि जी पहिल्या वाचनापासून किमान 5 मिनिटे { $distance } इतक्या अंतरात राहिली, त्यांवरून मुक्काम काढला जातो. अंदाजे वाचनांवरून कधीही मुक्काम तयार होत नाही. त्याच्या वेळा पहिल्या आणि शेवटच्या वाचनाच्या आहेत.

journal.window.map.visible.text.a.stop.at.one.of.your.places = तुमच्या एका ठिकाणचा थांबा ते ठिकाण जिथे आहे तिथेच काढला जातो, त्यामुळे कोणतेही ठिकाण दोन परिसरांत विभागले जात नाही. ज्या थांब्याच्या संभाव्य त्रुटीची मर्यादा कळवलेली नाही किंवा { $margin } इतक्या अंतरापेक्षा जास्त आहे, तो काढला जात नाही, आणि थांब्यांमधील वेळही काढला जात नाही.

journal.window.map.visible.text.also.in.this.area = या परिसरात हेही आहे

journal.window.map.visible.text.checking.location.accuracy.before.using.it = वापरण्यापूर्वी स्थानाची अचूकता तपासत आहे. तुम्ही तुमचे जर्नल वापरत राहू शकता.

journal.window.map.visible.text.days.here = येथील दिवस

journal.window.map.visible.text.days.with.a.stop = थांबा असलेले दिवस

journal.window.map.visible.text.each.area.is.about.across = प्रत्येक परिसर सुमारे { $distance } रुंदीचा आहे. त्यात कळवलेले थांबे आणि तुमच्या जर्नलने काढलेले कोणतेही मुक्काम असतात.

journal.window.map.visible.text.every.record.above.opens.in.transcripts = वरील प्रत्येक नोंद आठवणी व्ह्यूमध्ये उघडते, जिथे तुम्ही इतर कोणत्याही नोंदीप्रमाणे तिचे भाग हटवू शकता. हटवलेला भाग नकाशा व्ह्यू आणि शोधामधून निघून जातो.

journal.window.map.visible.text.filled.bars.are.visits.your.phone = भरलेल्या पट्ट्या कळवलेले थांबे दाखवतात. बाह्यरेषा असलेल्या पट्ट्या तुमच्या जर्नलने काढलेले मुक्काम दाखवतात. त्या दिवसाची वाचने पाहण्यासाठी दिवस निवडा.

journal.window.map.visible.text.for.readings.the.times.are.the = वाचनांसाठी, वेळा या त्या ओळीतील पहिल्या आणि शेवटच्या वाचनाच्या आहेत. तुम्ही कुठेही किती वेळ होता हे त्यावरून कळत नाही.

journal.window.map.visible.text.hidden = लपवलेले

journal.window.map.visible.text.hours.are.shown.for.one.area = तास एका वेळी एका परिसरासाठीच दाखवले जातात, आणि फक्त दोन्ही वेळा माहीत असलेल्या वेळेसाठी. ते परिसरांमध्ये एकत्र मोजले जात नाहीत, कारण दोन अहवाल एकाच तासाला दोन परिसरांत दाखवू शकतात.

journal.window.map.visible.text.hours.with.both.ends.known = दोन्ही वेळा माहीत असलेले तास

journal.window.map.visible.text.location.accuracy.is.on = स्थानाची अचूकता चालू आहे.

journal.window.map.visible.text.location.accuracy.is.unavailable = स्थानाची अचूकता उपलब्ध नाही.

journal.window.map.visible.text.location.may.have.been.paused.or = स्थान पॉज केलेले किंवा बंद असू शकते, किंवा फोन तुमच्या जर्नलपर्यंत पोहोचला नसेल. यापैकी नेमके काय झाले हे तुमच्या जर्नलला सांगता येत नाही.

journal.window.map.visible.text.location.was.kept.this.day.but = या दिवशी स्थान ठेवले गेले होते, पण थांबे नाहीत.

journal.window.map.visible.text.named.features.only.streets.not.shown = फक्त नाव दिलेली ठिकाणे; रस्ते दाखवलेले नाहीत.

journal.window.map.visible.text.nights = रात्री

journal.window.map.visible.text.no.location.kept.for.this.day = या दिवसासाठी कोणतेही स्थान ठेवलेले नाही.

journal.window.map.visible.text.no.location.kept.for.this.month = या महिन्यासाठी कोणतेही स्थान ठेवलेले नाही.

journal.window.map.visible.text.no.places.yet = अजून कोणतीही ठिकाणे नाहीत.

journal.window.map.visible.text.no.stops.to.draw.this.month = या महिन्यात काढण्यासाठी कोणतेही थांबे नाहीत.

journal.window.map.visible.text.not.drawn.here = येथे काढलेले नाही:

journal.window.map.visible.text.nothing.drawn.here = · येथे काहीही काढलेले नाही

journal.window.map.visible.text.on.the.map.a.run.of = नकाशावर, अचूक वाचनांची मालिका त्याच्या मधल्या वाचनावर एका ठिपक्यासारखी दिसते, त्यामुळे दिवस एखाद्या मार्गासारखा दिसत नाही. सूचीमध्ये प्रत्येक वाचन मोजले जाते.

journal.window.map.visible.text.one.stop.one.row = एका थांब्यावर तुमची एकाहून अधिक डिव्हाइस होती तेव्हा त्याची एकच ओळ असते. त्या वेळी तिथे घेतलेली वाचने त्यातच मोजली जातात.

journal.window.map.visible.text.saved = सेव्ह केले.

journal.window.map.visible.text.shades.run.from.day.lightest.through = या पाच छटा तुम्ही येथे किती दिवस थांबलात हे दाखवतात. या श्रेणी अशा आहेत: 1 दिवस, 2 ते 3 दिवस, 4 ते 7 दिवस, 8 ते 14 दिवस आणि 15 किंवा अधिक दिवस.

journal.window.map.visible.text.show.fewer = कमी दाखवा

journal.window.map.visible.text.stops = थांबे

journal.window.map.visible.text.stops.in.order = थांबे, क्रमाने

journal.window.map.visible.text.that.change.couldn.t.be.saved = तो बदल सेव्ह करता आला नाही.

journal.window.map.visible.text.the.shade.counts.days.not.hours = रंगाची छटा दिवस मोजते, तास नाही. एका दिवसात कितीही अहवाल आले तरी तो एका परिसरात एकदाच मोजला जातो, आणि येण्याची किंवा निघण्याची वेळ माहीत नसली तरीही भेट तिच्या दिवसासाठी मोजली जाते.

journal.window.map.visible.text.the.stops.your.journal.holds.for = या महिन्यासाठी तुमच्या जर्नलमध्ये असलेले थांबे. प्रत्येक परिसर त्यात किती दिवस थांबा आहे त्यानुसार गडद केला जातो.

journal.window.map.visible.text.there.s.no.street.map.a = येथे रस्त्यांचा नकाशा नाही. रस्त्यांचा नकाशा मॅप सेवेकडून तुकड्यातुकड्याने लोड केला जातो, आणि योग्य तुकडा मागितल्याने त्या सेवेला तुम्ही कुठे होता ते कळते.

journal.window.map.visible.text.there.s.no.street.map.the = येथे रस्त्यांचा नकाशा नाही. ही नावे तुमच्या जर्नलसोबत आलेली किंवा तुम्ही डाउनलोड केलेली आहेत, आणि कोणत्याही मॅप सेवेकडे काहीही मागितले जात नाही.

journal.window.map.visible.text.to.remove.a.visit.or.stay = भेट किंवा मुक्काम काढून टाकण्यासाठी त्याचा दिवस उघडा आणि आठवणी व्ह्यूमध्ये त्याच्या नोंदी हटवा. ठिकाण तिथली भेट किंवा मुक्काम असेपर्यंतच राहते.

journal.window.map.visible.text.what.you.call.a.place.a = तुम्ही ठिकाणाला जे म्हणता, जसे की नाव, घर किंवा काम, ते शोधामध्ये आणि तुमच्या जर्नलच्या स्वतःच्या विचारप्रक्रियेत वापरले जाते, आणि ज्या एजंटला तुमच्या संपूर्ण जर्नलमधील ट्रान्सक्रिप्ट पाहता येतात तो ते वाचू शकतो.

journal.window.map.visible.text.where = कुठे

journal.window.map.visible.text.where.starts.around.the.area.within = "कुठे" ची सुरुवात सर्वाधिक दिवस असलेल्या परिसराच्या आसपासच्या थांब्यांपासून होते: त्याच्यापासून { $distance } इतक्या अंतरातला प्रत्येक थांबा. त्यापेक्षा दूर थांबा असलेल्या सलग दिवसांचा गट म्हणजे सहल, जी तिच्या तारखांनी ओळखली जाते.

journal.window.map.visible.text.with.location.accuracy.a.visit.can = स्थानाच्या अचूकतेमुळे, भेट फोनच्या संभाव्य त्रुटीच्या मर्यादेत असलेल्या ठिकाणांच्या "जवळ" आहे असे दाखवू शकते. प्रत्येक नोंद ती तशी का लिहिलेली आहे हे सांगते.

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = स्थानाच्या अचूकतेमुळे, तुमच्या फोनची संपूर्ण संभाव्य त्रुटीची मर्यादा एखाद्या ठिकाणाच्या बाह्यरेषेच्या आत असल्यास भेट त्या ठिकाणाच्या "येथे" दाखवू शकते, आणि त्या मर्यादेतील ठिकाणांच्या "जवळ" दाखवू शकते. "मध्ये" म्हणजे संपूर्ण मर्यादा एका मोठ्या बाह्यरेषेच्या, म्हणजे वस्तीच्या किंवा शहराच्या आत आहे. प्रत्येक नोंद ती तशी का लिहिलेली आहे हे सांगते.

journal.window.map.visible.text.without.it.a.visit.is.named = त्याशिवाय, भेट जवळच्या शहराच्या नावाने ओळखली जाते.

journal.window.map.visible.text.without.location.accuracy.each.reading.is = स्थानाच्या अचूकतेशिवाय, प्रत्येक वाचन त्याच्या परिसराचे सर्वोत्तम प्रतिनिधित्व करणाऱ्या शहराच्या नावाने ओळखले जाते, जे नेहमी तुम्ही होता तेच शहर नसते. म्हणून तिथे "जवळ" लिहिलेले असते.

journal.window.map.visible.text.you.can.name.a.place.hiding.within = तुम्ही ठिकाणाला नाव देऊ शकता, त्याला घर किंवा काम म्हणू शकता, किंवा ते लपवू शकता. लपवल्यावर त्याच्यापासून { $distance } इतक्या अंतरातले सर्व काही नकाशावरून काढले जाते, आणि तुम्ही दररोज कुठे होता याबद्दल तुमचे जर्नल जे लिहिते त्यातून ते वगळले जाते. येथील दिवसाच्या सूचीमध्ये ते अजूनही दिसते.

journal.window.map.visible.text.your.journal.couldn.t.read.the = या दिवसासाठी ठेवलेले स्थान तुमच्या जर्नलला वाचता आले नाही.

journal.window.map.visible.text.your.journal.draws.this.from.the = तुमच्या फोनने पाठवलेल्या वाचनांवरून आणि तुमच्या जर्नलसोबत आलेल्या किंवा तुम्ही डाउनलोड केलेल्या नावांवरून तुमचे जर्नल हे काढते. कोणत्याही मॅप सेवेकडे काहीही मागितले जात नाही.

journal.window.map.visible.text.your.phone.often.reports.an.arrival = तुमचा फोन अनेकदा आधी येण्याची वेळ आणि नंतर संपूर्ण भेट कळवतो. ते दोन्ही अहवाल एकच भेट आहेत.

journal.window.map.week.heading = { $date }चा{ $slot1 }आठवडा

journal.window.map.week.readings.without.stops = { $quantity ->
    [one] { $count } वाचन, भेटी किंवा मुक्काम नाहीत
   *[other] { $count } वाचने, भेटी किंवा मुक्काम नाहीत
}

journal.window.map.window.explanation.a.place.in.your.journal = तुमच्या जर्नलमधील एक ठिकाण

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = तुमच्या जर्नलला वाचता न आलेला भाग

journal.window.map.window.explanation.a.stay.your.journal.worked.out = तुमच्या जर्नलने काढलेला मुक्काम

journal.window.map.window.explanation.a.visit.your.device.reported = तुमच्या डिव्हाइसने कळवलेली भेट

journal.window.map.window.explanation.a.visit.your.phone.reported = तुमच्या फोनने कळवलेली भेट

journal.window.map.window.explanation.approximate.location.each.reading.is.only = अंदाजे स्थान: प्रत्येक वाचन फक्त काही किलोमीटरच्या आत अचूक असते, त्यावरून शहर सांगता येते, पण इमारत नाही.

journal.window.map.window.explanation.approximate.location.miles = अंदाजे स्थान: प्रत्येक वाचन फक्त काही मैलांच्या आत अचूक असते, त्यावरून शहर सांगता येते, पण इमारत नाही.

journal.window.map.window.explanation.choose.a.day.in.the.calendar = कॅलेंडरमधील एखादा दिवस निवडा.

journal.window.map.window.explanation.choose.an.area.on.the.map = नकाशावर किंवा सूचीमधील परिसर निवडा, किंवा कॅलेंडरमधील दिवस निवडा.

journal.window.map.window.explanation.each.bar.is.a.visit.your = प्रत्येक पट्टी कळवलेला थांबा दाखवते.

journal.window.map.window.explanation.from.a.checkin = एका चेक-इनमधून

journal.window.map.window.explanation.from.a.photo = एका फोटोमधून

journal.window.map.window.explanation.hidden.from.the.map = नकाशावरून लपवलेले

journal.window.map.window.explanation.in.the.chosen.area = निवडलेल्या परिसरात

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = स्थानाची अचूकता डाउनलोड करता आली नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = स्थानाची अचूकता तुमच्या जर्नलच्या फोल्डरमध्ये सेव्ह करता आली नाही.

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = स्थानाची अचूकता फाइल तपासणीत अयशस्वी झाली. वापरण्यापूर्वी ती पुन्हा डाउनलोड करा.

journal.window.map.window.explanation.location.comes.from.the.solstone.app = तुम्ही तिथे चालू केल्यावर तुमच्या फोनवरील solstone ॲपमधून स्थान येते. ते जे काही घेते ते तुमच्या जर्नलमध्ये जाते आणि इथे दिवसानुसार दिसते.

journal.window.map.window.explanation.location.couldn.t.be.read = स्थान वाचता आले नाही

journal.window.map.window.explanation.map.fitted.to.these.areas = या परिसरांनुसार नकाशा फिट केला

journal.window.map.window.explanation.margin.of.error.over.or = संभाव्य त्रुटीची मर्यादा { $margin } इतक्या अंतरापेक्षा जास्त किंवा कळवलेली नाही

journal.window.map.window.explanation.no.named.town.nearby = जवळ कोणतेही नाव असलेले शहर नाही

journal.window.map.window.explanation.open.it.in.transcripts.to.see = हे पाहण्यासाठी किंवा हटवण्यासाठी आठवणी व्ह्यूमध्ये उघडा

journal.window.map.window.explanation.the.area.with.the.most.days = सर्वाधिक दिवस असलेला परिसर

journal.window.map.window.explanation.this.trip.s.busiest.area = या सहलीतील सर्वाधिक दिवस असलेला परिसर

journal.window.map.window.explanation.this.version.of.your.journal.has = तुमच्या जर्नलच्या या आवृत्तीत स्थानाच्या अचूकतेचे डाउनलोड उपलब्ध नाही.

journal.window.map.window.explanation.tied.for.the.most.days = सर्वाधिक दिवसांसाठी बरोबरीत

journal.window.map.window.explanation.where.two.reports.cover.the.same = जिथे दोन अहवाल एकाच वेळेसाठी असतात, तिथे तासांमध्ये ती वेळ एकदाच मोजली जाते.

journal.window.map.window.explanation.your.journal.couldn.t.read.part = या दिवसाच्या स्थानाचा काही भाग तुमच्या जर्नलला वाचता आला नाही.

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = तुमचे वॉच फक्त अंदाजे स्थान देते, त्यामुळे त्यातील वाचने इमारतीचे नाही तर शहराचे नाव देतात.

journal.window.oauth.callback.failure = साइन इन पूर्ण झाले नाही. तुमच्या जर्नलवर परत जा आणि पुन्हा प्रयत्न करा

journal.window.oauth.callback.success = साइन इन झाले. तुम्ही हा टॅब बंद करून तुमच्या जर्नलवर परत जाऊ शकता

journal.window.oauth.cancel.after.code = मत बदलले का? हा टॅब बंद करा. काहीही कनेक्ट केलेले नाही, आणि हा कोड पुन्हा चालणार नाही.

journal.window.oauth.cancel.before.code = हे तुम्ही नाही, किंवा याची अपेक्षा नव्हती का? हा टॅब बंद करा. काहीही कनेक्ट केलेले नाही, आणि हा कोड न वापरलेला राहतो.

journal.window.oauth.cancel.reconnect = मत बदलले का? हा टॅब बंद करा. काहीही बदलत नाही, आणि हा कोड पुन्हा चालणार नाही.

journal.window.oauth.closed.continue = माझ्या कोडसह पुढे सुरू ठेवा

journal.window.oauth.closed.heading = आधी पेअरिंग कोड तयार करा.

journal.window.oauth.closed.instructions = एकदाच वापरता येणारा पेअरिंग कोड चालू असतानाच तुमचे जर्नल एजंटला कनेक्ट होऊ देते.

journal.window.oauth.closed.open.app = solstone ॲप उघडा

journal.window.oauth.closed.step.one = तुमचे जर्नल उघडा आणि एजंट › एजंट कनेक्ट करा वर जा.

journal.window.oauth.closed.step.three = या टॅबवर परत या आणि "माझ्या कोडसह पुढे सुरू ठेवा" निवडा.

journal.window.oauth.closed.step.two = पेअरिंग कोड मिळवण्यासाठी तुमचा एजंट निवडा.

journal.window.oauth.code.explanation = कोड वाचण्यासाठी तुमच्या जर्नलजवळ असणे हेच तुम्ही असल्याचा पुरावा आहे. पासवर्ड नाही, साइन-इन नाही.

journal.window.oauth.code.heading = पेअरिंग कोड

journal.window.oauth.code.label = तुमच्या जर्नलमध्ये, एजंट › एजंट कनेक्ट करा खाली दिसणारा कोड टाका

journal.window.oauth.code.matched = कोड जुळला

journal.window.oauth.code.placeholder = XXXX XXXX

journal.window.oauth.connect.button = { $client_name } कनेक्ट करा

journal.window.oauth.connect.heading = { $client_name } ला तुमच्या जर्नलशी कनेक्ट व्हायचे आहे.

journal.window.oauth.connect.return = पूर्ण झाल्यावर ते { $return_host } वर परत येते.

journal.window.oauth.connect.return.and.scope = पूर्ण झाल्यावर ते { $return_host } वर परत येते. ते स्वतःच्या नोट्स सेव्ह करू शकते आणि पुन्हा शोधू शकते. इतर जर्नल वाचन तुम्ही जे निवडता त्यापुरतेच राहते.

journal.window.oauth.connect.with.everyday = { $client_name } रोजच्या ॲक्सेससह कनेक्ट करा

journal.window.oauth.connect.with.everything = { $client_name } सर्व ॲक्सेससह कनेक्ट करा

journal.window.oauth.error.agent.code = ज्या एजंटसाठी हा कोड तयार केला होता त्यासाठी हा आता चालत नाही. एजंट व्ह्यूमध्ये नवीन कोड तयार करा, आणि मग तुमच्या एजंटमधून पुन्हा कनेक्ट करा.

journal.window.oauth.error.attempts = या विनंतीसाठी खूप वेळा चुकीचे कोड टाकले. तुमच्या एजंटमधून पुन्हा कनेक्ट करा.

journal.window.oauth.error.code = हा पेअरिंग कोड आता चालत नाही. एजंट व्ह्यूमध्ये नवीन कोड तयार करा, आणि मग तुमच्या एजंटमधून पुन्हा कनेक्ट करा.

journal.window.oauth.error.expired = या विनंतीची मुदत संपली आहे किंवा ती वैध नाही. तुमचा कोड चालू नसेल तर एजंट व्ह्यूमधून नवीन कोड घेऊन तुमच्या एजंटमधून पुन्हा कनेक्ट करा.

journal.window.oauth.error.facets = निवडलेल्या पैलूंची पडताळणी करता आली नाही; तुमच्या जर्नलवर परत जा आणि पुन्हा प्रयत्न करा

journal.window.oauth.error.form.size = अधिकृततेची विनंती तिच्या आकाराच्या मर्यादेपेक्षा मोठी आहे

journal.window.oauth.error.locked = खूप वेळा चुकीचे कोड टाकले गेले. एजंट व्ह्यूमध्ये नवीन कोड तयार करा, आणि मग तुमच्या एजंटमधून पुन्हा कनेक्ट करा.

journal.window.oauth.error.locked.heading = हा पेअरिंग कोड लॉक केला आहे.

journal.window.oauth.error.no.code = कोणताही चालू पेअरिंग कोड नाही. एजंट व्ह्यूमध्ये एक तयार करा, आणि मग तुमच्या एजंटमधून पुन्हा कनेक्ट करा.

journal.window.oauth.error.start = अधिकृततेची विनंती सुरू करता आली नाही

journal.window.oauth.error.unavailable = अधिकृतता तात्पुरती उपलब्ध नाही

journal.window.oauth.facets.all.detail = वर्गीकरण न केलेल्या नोंदी आणि तुम्ही नंतर जोडलेले कोणतेही पैलू धरून तुमचे संपूर्ण जर्नल यात येते. हा एजंट फक्त ठराविक पैलूंपुरता मर्यादित ठेवण्यासाठी टिक काढा.

journal.window.oauth.facets.choose.for = { $client_name } कोणते पैलू पाहू शकते ते निवडा

journal.window.oauth.facets.empty = तुमच्या जर्नलमध्ये अजून कोणतेही पैलू नाहीत.

journal.window.oauth.facets.empty.hint = तुमच्या जर्नलमध्ये अजून कोणतेही पैलू नाहीत. काही तयार करेपर्यंत तुमच्या जर्नलचे सर्व पैलू निवडलेले ठेवा.

journal.window.oauth.preset.custom = सानुकूल

journal.window.oauth.preset.everyday = रोजचे

journal.window.oauth.preset.everything = सर्व काही

journal.window.oauth.preset.label = ॲक्सेसची पातळी

journal.window.oauth.receipt.band.everyday = रोजचा संदर्भ

journal.window.oauth.receipt.band.extras = अतिरिक्त पर्याय

journal.window.oauth.receipt.band.sensitive = वैयक्तिक आणि संवेदनशील

journal.window.oauth.receipt.can.save = सेव्ह करू शकतो

journal.window.oauth.receipt.extra.audio = ऑडिओ क्लिप

journal.window.oauth.receipt.extra.cycle = मासिक पाळी आणि गर्भधारणा

journal.window.oauth.receipt.extra.screenshots = स्क्रीनशॉट

journal.window.oauth.receipt.facets.all = तुमच्या जर्नलचे सर्व पैलू

journal.window.oauth.receipt.facets.note = वर्गीकरण न केलेल्या नोंदी आणि तुम्ही नंतर जोडलेले कोणतेही पैलू धरून तुमचे संपूर्ण जर्नल यात येते

journal.window.oauth.receipt.kinds = प्रकार

journal.window.oauth.receipt.kinds.count.all = सर्व { $total } समाविष्ट

journal.window.oauth.receipt.kinds.count.partial = { $total } पैकी { $included } समाविष्ट · वगळलेले: { $excluded }

journal.window.oauth.receipt.own.notes = स्वतःच्या नोट्स

journal.window.oauth.receipt.sr.included = समाविष्ट:

journal.window.oauth.receipt.sr.not.included = समाविष्ट नाही:

journal.window.oauth.receipt.status.included = समाविष्ट

journal.window.oauth.receipt.status.left.out = वगळले

journal.window.oauth.receipt.status.partial = { $total } पैकी { $included } समाविष्ट

journal.window.oauth.receipt.tiles.note = सुचवलेले बदल टाइल व्ह्यूमध्ये तुमच्या तपासणीची वाट पाहतात

journal.window.oauth.reconnect.body = तुमचा कोड जुळला. तुम्ही तो तुमच्या जर्नलमध्ये या एजंटसाठी तयार केला होता, त्यामुळे तो पुन्हा { $agent_name } म्हणून कनेक्ट होतो.

journal.window.oauth.reconnect.body.live = तुमचा कोड जुळला. तुम्ही तो तुमच्या जर्नलमध्ये या एजंटसाठी तयार केला होता, त्यामुळे तो पुन्हा { $agent_name } म्हणून कनेक्ट होतो. आत्ता कनेक्ट असलेला एजंट काम करणे थांबवतो.

journal.window.oauth.reconnect.body.live.memories = { $quantity ->
    [one] तुमचा कोड जुळला. तुम्ही तो तुमच्या जर्नलमध्ये या एजंटसाठी तयार केला होता, त्यामुळे तो पुन्हा { $agent_name } म्हणून कनेक्ट होतो आणि त्याची { $memory_count } आठवण पुन्हा शोधू शकतो. आत्ता कनेक्ट असलेला एजंट काम करणे थांबवतो.
   *[other] तुमचा कोड जुळला. तुम्ही तो तुमच्या जर्नलमध्ये या एजंटसाठी तयार केला होता, त्यामुळे तो पुन्हा { $agent_name } म्हणून कनेक्ट होतो आणि त्याच्या { $memory_count } आठवणी पुन्हा शोधू शकतो. आत्ता कनेक्ट असलेला एजंट काम करणे थांबवतो.
}

journal.window.oauth.reconnect.body.memories = { $quantity ->
    [one] तुमचा कोड जुळला. तुम्ही तो तुमच्या जर्नलमध्ये या एजंटसाठी तयार केला होता, त्यामुळे तो पुन्हा { $agent_name } म्हणून कनेक्ट होतो आणि त्याची { $memory_count } आठवण पुन्हा शोधू शकतो.
   *[other] तुमचा कोड जुळला. तुम्ही तो तुमच्या जर्नलमध्ये या एजंटसाठी तयार केला होता, त्यामुळे तो पुन्हा { $agent_name } म्हणून कनेक्ट होतो आणि त्याच्या { $memory_count } आठवणी पुन्हा शोधू शकतो.
}

journal.window.oauth.reconnect.button = { $agent_name } पुन्हा कनेक्ट करा

journal.window.oauth.reconnect.current.access = सध्याचा ॲक्सेस

journal.window.oauth.reconnect.edit.action = परवानग्या बदला

journal.window.oauth.reconnect.edit.heading = { $agent_name } काय पाहू शकतो ते बदला

journal.window.oauth.reconnect.edit.heading.all = { $agent_name } साठी परवानग्या बदला

journal.window.oauth.reconnect.heading = { $agent_name } पुन्हा कनेक्ट करायचा का?

journal.window.oauth.reconnect.scope = { $agent_name } काय पाहू शकतो ते निवडा.

journal.window.oauth.reconnect.scope.live = { $agent_name } आता काय पाहू शकतो ते इथे आहे. तो काय पाहू शकतो ते इथे किंवा नंतर एजंट व्ह्यूमध्ये बदला.

journal.window.oauth.scope.choose.detail = { $client_name } स्वतःच्या नोट्स सेव्ह करू शकते. इतर सर्व काही तुम्ही निवडलेल्या मर्यादेत राहते.

journal.window.oauth.scope.choose.heading = { $client_name } कनेक्ट करायचे का?

journal.window.oauth.scope.facets = फक्त तुम्ही निवडलेले पैलू

journal.window.oauth.scope.heading = { $client_name } काय पाहू शकते

journal.window.oauth.scope.kinds = कोणत्या प्रकारची माहिती

journal.window.oauth.scope.required.after.code = तुमच्या जर्नलचे सर्व पैलू निवडलेले ठेवा किंवा किमान एक पैलू निवडा, आणि किमान एक प्रकारची माहिती निवडा.

journal.window.oauth.scope.required.after.code.tiles = किमान एक प्रकारची माहिती निवडा, किंवा "टाइल वाचा आणि सुचवा" निवडा. तुम्ही माहितीचे प्रकार निवडल्यास, तुमच्या जर्नलचे सर्व पैलू निवडलेले ठेवा किंवा किमान एक पैलू निवडा.

journal.window.oauth.scope.required.before.code = तुमचे संपूर्ण जर्नल किंवा फक्त तुम्ही निवडलेले पैलू निवडा, आणि किमान एक प्रकारची माहिती निवडा. तुमचा कोड वापरला गेलेला नाही, त्यामुळे तो खाली पुन्हा टाका.

journal.window.oauth.scope.whole = तुमचे संपूर्ण जर्नल

journal.window.oauth.scope.whole.detail = तुमच्या जर्नलमध्ये आत्ता असलेले सर्व काही, आणि नंतर जोडलेले काहीही, तुम्ही नंतर तयार केलेले पैलू धरून.

journal.window.oauth.step.one = पायरी 1 / 2

journal.window.oauth.step.two = पायरी 2 / 2

journal.window.oauth.step.two.reconnect = पायरी 2 / 2 · पुन्हा कनेक्ट

journal.window.oauth.wrong.code = तो कोड जुळला नाही. तो पुन्हा टाका, किंवा एजंट व्ह्यूमध्ये नवीन तयार करा, आणि मग तुमच्या एजंटमधून पुन्हा कनेक्ट करा.

journal.window.search.agent.action = क्रिया

journal.window.search.agent.activity = ॲक्टिव्हिटी

journal.window.search.agent.audio = ऑडिओ

journal.window.search.agent.audio.transcript = ऑडिओ ट्रान्सक्रिप्ट

journal.window.search.agent.body = शरीर

journal.window.search.agent.brief = गोषवारा

journal.window.search.agent.browser = ब्राउझर

journal.window.search.agent.calendar = कॅलेंडर

journal.window.search.agent.conversation.transcript = संभाषणाचा ट्रान्सक्रिप्ट

journal.window.search.agent.describe = वर्णन

journal.window.search.agent.desktop.activity = डेस्कटॉपवरील ॲक्टिव्हिटी

journal.window.search.agent.document.transcript = दस्तऐवजाचा ट्रान्सक्रिप्ट

journal.window.search.agent.documents = दस्तऐवज

journal.window.search.agent.entity.attached = नोट

journal.window.search.agent.entity.detected = नोट

journal.window.search.agent.event = इव्हेंट

journal.window.search.agent.event.transcript = इव्हेंटचा ट्रान्सक्रिप्ट

journal.window.search.agent.flow = ओघ

journal.window.search.agent.granola = Granola

journal.window.search.agent.image.transcript = इमेजचा ट्रान्सक्रिप्ट

journal.window.search.agent.import = इंपोर्ट

journal.window.search.agent.imported = इंपोर्ट केलेले

journal.window.search.agent.location = स्थान

journal.window.search.agent.memory = स्मृती

journal.window.search.agent.morning.briefing = दिवसाचा गोषवारा

journal.window.search.agent.note.transcript = नोटचा ट्रान्सक्रिप्ट

journal.window.search.agent.objects = वस्तू

journal.window.search.agent.observation = नोट

journal.window.search.agent.possible.names = संभाव्य नावे

journal.window.search.agent.protected.video = संरक्षित व्हिडिओ

journal.window.search.agent.pulse = सारांश

journal.window.search.agent.reflection = सिंहावलोकन

journal.window.search.agent.screen = स्क्रीन

journal.window.search.agent.screen.text = स्क्रीनवरील मजकूर

journal.window.search.agent.screenshot.transcript = स्क्रीनशॉटचा ट्रान्सक्रिप्ट

journal.window.search.agent.sense = भाग विश्लेषण

journal.window.search.agent.session.review = सेशनचा आढावा

journal.window.search.agent.story = कथा

journal.window.search.agent.topics = विषय

journal.window.search.banner.absent = तुमच्या जर्नलने अजून शोध निर्देशिका तयार केलेली नाही.

journal.window.search.banner.absent.waiting = { $waiting_quantity ->
        [one] तुमच्या जर्नलने अजून शोध निर्देशिका तयार केलेली नाही (1 नोंद प्रतीक्षेत).
       *[other] तुमच्या जर्नलने अजून शोध निर्देशिका तयार केलेली नाही ({ $waiting } नोंदी प्रतीक्षेत).
    }

journal.window.search.banner.behind = शोध अजून तुमच्या जर्नलनुसार अद्ययावत नाही, त्यामुळे काही निकाल जुने असू शकतात.

journal.window.search.banner.behind.changes = { $changes_quantity ->
        [one] शोध 1 बदलाशी जुळवून घेत आहे, त्यामुळे काही निकाल अजून अद्ययावत नसतील.
       *[other] शोध { $changes } बदलांशी जुळवून घेत आहे, त्यामुळे काही निकाल अजून अद्ययावत नसतील.
    }

journal.window.search.banner.build.action = शोध निर्देशिका तयार करा

journal.window.search.banner.failing = शोध निर्देशिकेत समस्या आहे, त्यामुळे निकाल अपूर्ण किंवा उपलब्ध नसतील.

journal.window.search.banner.open.status = स्थिती उघडा

journal.window.search.banner.rebuilding = शोध निर्देशिका तयार होत आहे…

journal.window.search.banner.rebuilding.progress = शोध निर्देशिका तयार होत आहे… ({ $discovered } पैकी { $indexed } नोंदी निर्देशिकेत जोडल्या)

journal.window.search.banner.rebuilding.waiting = { $waiting_quantity ->
        [one] शोध निर्देशिका तयार होत आहे… (1 नोंद प्रतीक्षेत)
       *[other] शोध निर्देशिका तयार होत आहे… ({ $waiting } नोंदी प्रतीक्षेत)
    }

journal.window.search.banner.unreadable = शोध निर्देशिका वाचता आली नाही, त्यामुळे शोध आत्ता उपलब्ध नाही.

journal.window.search.banner.update.action = आता अपडेट करा

journal.window.search.banner.update.busy = अपडेट होत आहे…

journal.window.search.banner.update.failed = शोध निर्देशिकेचे अपडेट सुरू करता आले नाही. पुन्हा प्रयत्न करा.

journal.window.search.count.results.across.days = { $match_quantity ->
    [one] { $day_quantity ->
        [one] { $day_count } दिवसात { $match_count } जुळणी.
       *[other] { $day_count } दिवसांत { $match_count } जुळणी.
    }
   *[other] { $day_quantity ->
        [one] { $day_count } दिवसात { $match_count } जुळण्या.
       *[other] { $day_count } दिवसांत { $match_count } जुळण्या.
    }
}

journal.window.search.count.results.shown.for.day = { $match_quantity ->
    [one] { $shown_quantity ->
        [one] या दिवसाच्या { $match_count } जुळणीपैकी पहिली { $shown_count } दाखवत आहे.
       *[other] या दिवसाच्या { $match_count } जुळणीपैकी पहिल्या { $shown_count } दाखवत आहे.
    }
   *[other] { $shown_quantity ->
        [one] या दिवसाच्या { $match_count } जुळण्यांपैकी पहिली { $shown_count } दाखवत आहे.
       *[other] या दिवसाच्या { $match_count } जुळण्यांपैकी पहिल्या { $shown_count } दाखवत आहे.
    }
}

journal.window.search.date.from = पासून

journal.window.search.date.invalid = सुरुवातीच्या तारखेइतकी किंवा त्यानंतरची अंतिम तारीख निवडा.

journal.window.search.date.range = तारखांची श्रेणी

journal.window.search.date.through = पर्यंत

journal.window.search.entry.close = नोंद बंद करा

journal.window.search.entry.loading = नोंद लोड होत आहे…

journal.window.search.entry.open = अधिक वाचा

journal.window.search.entry.reindexed = तुमच्या शोधानंतर ही फाइल पुन्हा निर्देशिकेत जोडली गेली, त्यामुळे हे निकालाशी जुळणार नाही असे होऊ शकते

journal.window.search.entry.stored.record = साठवलेली नोंद

journal.window.search.glow.label = ग्लो

journal.window.search.glow.modality.front = पुढचा कॅमेरा

journal.window.search.glow.modality.rear = मागचा कॅमेरा

journal.window.search.glow.modality.tapped = टॅप केलेले

journal.window.search.glow.modality.typed = टाइप केलेले

journal.window.search.glow.open = ग्लो उघडा

journal.window.search.heading = तुमच्या जर्नलमध्ये शोधा

journal.window.search.hit.also = तसेच { $times }

journal.window.search.hit.also.more = { $quantity ->
    [one] आणखी { $count }
   *[other] आणखी { $count }
}

journal.window.search.hit.names = नावे

journal.window.search.link.agents = एजंटमध्ये उघडा

journal.window.search.link.day = तो दिवस उघडा →

journal.window.search.link.entity = घटक उघडा

journal.window.search.link.map = नकाशावर उघडा

journal.window.search.link.transcript = आठवणींमध्ये उघडा

journal.window.search.link.week = तो आठवडा उघडा →

journal.window.search.message.assistant = सहाय्यक

journal.window.search.message.everyone = सर्वजण

journal.window.search.message.meta = प्रेषक: { $sender } · प्राप्तकर्ते: { $recipients }

journal.window.search.message.meta.subject = { $base } · { $subject }

journal.window.search.message.sender.subject = { $sender } · { $subject }

journal.window.search.message.unknown = अज्ञात

journal.window.search.message.you = तुम्ही

journal.window.search.paging.accessible.name = शोध निकालाची पाने

journal.window.search.paging.day = या दिवसाचे आणखी

journal.window.search.paging.first = पहिल्या निकालांवर परत जा

journal.window.search.paging.newer = अलीकडचे जुळणारे दिवस

journal.window.search.paging.older = जुने जुळणारे दिवस

journal.window.search.query.label = शब्द किंवा शब्दसमूह

journal.window.search.query.placeholder = तुम्हाला काय शोधायचे आहे?

journal.window.search.query.submit = शोधा

journal.window.search.response.agent.name = एजंटचे नाव रिकामे किंवा पाथ असलेले असू शकत नाही

journal.window.search.response.date.format = { $field }{ $slot1 }चे स्वरूप { $slot2 } असले पाहिजे

journal.window.search.response.date.real = { $field }{ $slot1 }ही खरी तारीख असली पाहिजे

journal.window.search.response.date.reverse = { $slot1 } <= { $slot2 } असले पाहिजे

journal.window.search.response.day.format = { $slot1 } चे स्वरूप { $slot2 } असले पाहिजे

journal.window.search.response.entry.absent = ही नोंद आता निर्देशिकेत नाही. निकाल रिफ्रेश करण्यासाठी पुन्हा शोधा.

journal.window.search.response.entry.invalid = अवैध नोंद संदर्भ

journal.window.search.response.entry.large = ही नोंद इथे दाखवण्यासाठी खूप मोठी आहे.

journal.window.search.response.file.not.found = ती फाइल उपलब्ध नाही.

journal.window.search.response.file.read.failed = ती फाइल वाचता आली नाही.

journal.window.search.response.filter.agent = { $name }{ $slot1 }नावाचा कोणताही एजंट नाही. एजंट:{ $slot2 }{ $available }

journal.window.search.response.filter.facet = { $name }{ $slot1 }नावाचा कोणताही पैलू नाही. पैलू:{ $slot2 }{ $available }

journal.window.search.response.index.read.detail = शोध निर्देशिका वाचता आली नाही. पुन्हा प्रयत्न करा.

journal.window.search.response.invalid.day = तो दिवस वापरता आला नाही.

journal.window.search.response.invalid.path = तो पाथ वापरता आला नाही.

journal.window.search.response.invalid.value = त्यांपैकी एक मूल्य वापरता आले नाही.

journal.window.search.response.read.agent.absent = त्या दिवसासाठी त्या प्रकारचे कोणतेही आउटपुट आढळले नाही

journal.window.search.response.read.bound = { $slot3 } वाचनासाठी { $slot1 } चे मूल्य { $slot2 } असले पाहिजे

journal.window.search.response.read.entity = घटक निकालांना वाचण्यासाठी फाइल नसते

journal.window.search.response.read.entry.fields = निर्देशिकेत जोडलेल्या नोंदीसाठी एकाच शोध निकालातील { $slot1 }, { $slot2 } आणि { $slot3 } आवश्यक आहेत

journal.window.search.response.read.failed = जर्नल फाइल वाचता आली नाही

journal.window.search.response.read.file.absent = जर्नल फाइल सापडली नाही

journal.window.search.response.read.mixed.entry = निर्देशिकेत जोडलेली नोंद { $slot1 }, { $slot2 } किंवा { $slot3 } सोबत एकत्र वापरता येत नाही

journal.window.search.response.read.mixed.file = { $slot1 } हे { $slot2 }, { $slot3 } किंवा { $slot4 } सोबत एकत्र वापरता येत नाही

journal.window.search.response.read.required = { $slot1 } किंवा { $slot2 } आवश्यक आहे

journal.window.search.response.read.suffix = पाथ वाचण्यापूर्वी शोध निकालाचा { $slot1 } प्रत्यय काढा

journal.window.search.response.search.failed = आत्ता तुमच्या जर्नलमध्ये शोधता आले नाही.

journal.window.search.response.segment.invalid = अवैध भाग की

journal.window.search.response.segment.several.folders = { $segment } शी एकाहून अधिक भाग जुळतात: { $folders }. त्यापैकी एकातील फाइल तिच्या { $slot1 } ने वाचा.

journal.window.search.response.segment.several.streams = { $segment } शी एकाहून अधिक भाग जुळतात: { $folders }. { $slot1 } ({ $streams }) वापरून एक निवडा, किंवा त्यापैकी एकातील फाइल तिच्या { $slot2 } ने वाचा.

journal.window.search.response.stream.misplaced = { $slot1 } साठी { $slot2 } आवश्यक आहे आणि ते { $slot3 } सोबत एकत्र वापरता येत नाही

journal.window.search.status.changed = हा शोध "{ $query }" साठी होता. तेव्हापासून तुम्ही त्यात बदल केले आहेत, त्यामुळे पुन्हा शोधा.

journal.window.search.status.changed.no.words = हा शोध चालल्यानंतर तुम्ही त्यात बदल केले आहेत, त्यामुळे पुन्हा शोधा.

journal.window.search.status.details = तपशील

journal.window.search.status.empty.query = तुमच्या जर्नलमध्ये शोधण्यासाठी शब्द किंवा शब्दसमूह टाइप करा.

journal.window.search.status.entry.failed = ही नोंद उघडता आली नाही.{ $slot1 }{ $detail }

journal.window.search.status.entry.failure.details = ही नोंद उघडता आली नाही. { $detail } { $diagnostic }

journal.window.search.status.entry.failure.retry = ही नोंद उघडता आली नाही. पुन्हा प्रयत्न करा.

journal.window.search.status.entry.failure.retry.diagnostic = ही नोंद उघडता आली नाही. पुन्हा प्रयत्न करा. { $diagnostic }

journal.window.search.status.failure.index.absent = तुमच्या जर्नलमध्ये शोधता आले नाही: तुमच्या जर्नलमध्ये अजून शोध निर्देशिका नाही.

journal.window.search.status.failure.index.empty = तुमच्या जर्नलमध्ये शोधता आले नाही: अजून काहीही निर्देशिकेत जोडलेले नाही.

journal.window.search.status.failure.index.locked = तुमच्या जर्नलमध्ये शोधता आले नाही: शोध निर्देशिका आत्ता व्यस्त आहे.

journal.window.search.status.failure.index.unreadable = तुमच्या जर्नलमध्ये शोधता आले नाही: शोध निर्देशिका वाचता आली नाही.

journal.window.search.status.failure.retry = तुमच्या जर्नलमध्ये शोधता आले नाही. पुन्हा प्रयत्न करा.

journal.window.search.status.index.rebuilding = शोध पुन्हा तयार होत आहे, त्यामुळे जुने दिवस सध्या कदाचित दिसणार नाहीत.

journal.window.search.status.initial = तुमच्या संपूर्ण जर्नलमध्ये शोधा. "अचूक शब्दसमूह" अवतरणचिन्हांत टाका, किंवा जलद निकालांसाठी वर तारखांची श्रेणी निवडा.

journal.window.search.status.loading = तुमच्या जर्नलमध्ये शोधत आहे…

journal.window.search.status.narrow = या जुळण्या कमी करण्यासाठी आणखी शब्द जोडा.

journal.window.search.status.none = जुळण्या नाहीत. कमी शब्द किंवा तारखांची मोठी श्रेणी वापरून पहा.

journal.window.search.status.none.transactions = कोणतेही व्यवहार जुळले नाहीत.

journal.window.search.status.progress = अजून शोधत आहे…{ $slot1 }{ $seconds }{ $slot2 }सेकंद.

journal.window.search.status.progress.all.days = अजून शोधत आहे…{ $slot1 }{ $seconds }{ $slot2 }सेकंद. फक्त एका दिवसातील शोध सहसा खूप जलद होतो.

journal.window.search.status.relaxed = तुमच्या अचूक शोधाशी काहीही जुळले नाही, त्यामुळे या अधिक व्यापक जुळण्या आहेत.

journal.window.search.status.retry = पुन्हा प्रयत्न करा

journal.window.search.status.search.failed.other = तुमच्या जर्नलमध्ये शोधता आले नाही.{ $slot1 }{ $detail }

journal.window.search.transactions.everything = सर्व काही शोधा

journal.window.search.transactions.only = फक्त व्यवहार

journal.window.transcripts.accessible.label.current.time = सध्याची वेळ

journal.window.transcripts.accessible.label.screenshot.viewer = स्क्रीनशॉट व्ह्यूअर

journal.window.transcripts.accessible.name.body.context.events = शरीराविषयीच्या संदर्भातील इव्हेंट

journal.window.transcripts.accessible.name.close = बंद करा

journal.window.transcripts.accessible.name.copy.stream.id = स्ट्रीम ID कॉपी करा

journal.window.transcripts.accessible.name.day.timeline = दिवसाची टाइमलाइन

journal.window.transcripts.accessible.name.items = आयटम

journal.window.transcripts.also.at.this.time = याच वेळी आणखी:

journal.window.transcripts.also.item = { $label }, { $span }

journal.window.transcripts.analysis.analyzing.audio = ऑडिओ · विश्लेषण सुरू आहे…

journal.window.transcripts.analysis.analyzing.image = फोटो · विश्लेषण सुरू आहे…

journal.window.transcripts.analysis.analyzing.other = { $modality } · विश्लेषण सुरू आहे…

journal.window.transcripts.analysis.analyzing.screen = स्क्रीन · विश्लेषण सुरू आहे…

journal.window.transcripts.analysis.failed.audio = ऑडिओ · विश्लेषण अयशस्वी

journal.window.transcripts.analysis.failed.image = फोटो · विश्लेषण अयशस्वी

journal.window.transcripts.analysis.failed.other = { $modality } · विश्लेषण अयशस्वी

journal.window.transcripts.analysis.failed.screen = स्क्रीन · विश्लेषण अयशस्वी

journal.window.transcripts.analysis.pending.audio = ऑडिओ · विश्लेषण बाकी

journal.window.transcripts.analysis.pending.image = फोटो · विश्लेषण बाकी

journal.window.transcripts.analysis.pending.other = { $modality } · विश्लेषण बाकी

journal.window.transcripts.analysis.pending.screen = स्क्रीन · विश्लेषण बाकी

journal.window.transcripts.analysis.request.failed = विश्लेषणाची विनंती अयशस्वी

journal.window.transcripts.analysis.state.analyzing = विश्लेषण सुरू आहे

journal.window.transcripts.analysis.state.empty.image = फोटोचे तपशील आढळले नाहीत

journal.window.transcripts.analysis.state.empty.no.audio = रिकामे रेकॉर्डिंग · ऑडिओ आढळला नाही

journal.window.transcripts.analysis.state.empty.no.frames = रिकामा स्क्रीन मीडिया · फ्रेम आढळल्या नाहीत

journal.window.transcripts.analysis.state.empty.no.speech = बोलणे आढळले नाही

journal.window.transcripts.analysis.state.empty.other = काहीही आढळले नाही

journal.window.transcripts.analysis.state.empty.screen = वर्णन करण्यासारखे काही नाही

journal.window.transcripts.analysis.state.failed.audio = हे रेकॉर्डिंग ट्रान्सक्राइब करता आले नाही

journal.window.transcripts.analysis.state.failed.final = ही फाइल वाचता आली नाही

journal.window.transcripts.analysis.state.failed.other = या भागावर प्रोसेस करता आले नाही

journal.window.transcripts.analysis.state.failed.screen = या स्क्रीन मीडियाचे वर्णन करता आले नाही

journal.window.transcripts.analysis.state.pending = बाकी

journal.window.transcripts.analysis.state.purged = मूळ फाइल उपलब्ध नाही

journal.window.transcripts.analysis.state.waiting.language = ट्रान्सक्रिप्शनच्या प्रतीक्षेत

journal.window.transcripts.analyzing.label.label.analyzing = विश्लेषण सुरू आहे…

journal.window.transcripts.attachment.sender = प्रेषक: { $sender }

journal.window.transcripts.audio.warning.capture = या भागाचा ऑडिओ अपूर्ण असू शकतो.{ $slot1 }{ $stage }:{ $slot2 }{ $domain }{ $slot3 }({ $code })

journal.window.transcripts.audio.warning.history = आधीच्या ऑडिओ कॉपीच्या प्रयत्नात समस्या आली होती. नवीनतम कॉपी पूर्ण झाली.

journal.window.transcripts.audio.warning.incomplete = या भागाचा ऑडिओ अपूर्ण असू शकतो.

journal.window.transcripts.audio.warning.remix = या भागाचा ऑडिओ अपूर्ण असू शकतो.{ $slot1 }{ $stage }:{ $slot2 }{ $state }

journal.window.transcripts.awaiting.thinking.label.label.awaiting.thinking = विचारप्रक्रियेच्या प्रतीक्षेत

journal.window.transcripts.body.context = शरीराविषयीचा संदर्भ

journal.window.transcripts.body.entries.held = { $entries_quantity ->
        [one] { $entries } नोंद आहे
       *[other] { $entries } नोंदी आहेत
    }

journal.window.transcripts.body.entry.count = { $entries_quantity ->
        [one] { $entries } नोंद
       *[other] { $entries } नोंदी
    }

journal.window.transcripts.body.full.day = संपूर्ण दिवस

journal.window.transcripts.body.hidden.copy.hidden.you.hid.this.day.s.body = तुम्ही या दिवसाचा शरीराचा डेटा लपवला.

journal.window.transcripts.body.hour = तास

journal.window.transcripts.body.hour.with.data = { $hour } · { $summary }

journal.window.transcripts.body.hour.without.data = { $hour } · शरीराचा डेटा नाही

journal.window.transcripts.body.hours.remaining = { $hours_quantity ->
        [one] आणि आणखी { $hours } तास
       *[other] आणि आणखी { $hours } तास
    }

journal.window.transcripts.body.panel.more.count = { $quantity ->
    [one] शरीर विभागात आणखी +{ $count }
   *[other] शरीर विभागात आणखी +{ $count }
}

journal.window.transcripts.body.section.brief = गोषवारा

journal.window.transcripts.body.section.events = इव्हेंट

journal.window.transcripts.body.section.sources = स्रोत

journal.window.transcripts.body.sleep.count = { $sessions_quantity ->
        [one] 1 झोपेचे सेशन
       *[other] { $sessions } झोपेची सेशन
    }

journal.window.transcripts.body.workout.count = { $workouts_quantity ->
        [one] 1 वर्कआउट
       *[other] { $workouts } वर्कआउट
    }

journal.window.transcripts.browse.absent = या दिवसासाठी या स्रोताकडून काही नाही

journal.window.transcripts.browse.after = पुढील ओळ

journal.window.transcripts.browse.all = सर्व स्रोत

journal.window.transcripts.browse.at = { $time } वाजता

journal.window.transcripts.browse.back = दिवसावर परत जा

journal.window.transcripts.browse.before = मागील ओळ

journal.window.transcripts.browse.body = शरीर

journal.window.transcripts.browse.choose = वेळ निवडा

journal.window.transcripts.browse.close = बंद करा

journal.window.transcripts.browse.compareerror = या दिवसांची तुलना करता आली नाही

journal.window.transcripts.browse.day = संपूर्ण दिवस

journal.window.transcripts.browse.dayerror = हा दिवस लोड करता आला नाही.

journal.window.transcripts.browse.dayerror.remedy = पुन्हा प्रयत्न करा. ही समस्या राहिली तर मदत घ्या.

journal.window.transcripts.browse.earlier = आधीचा काळ

journal.window.transcripts.browse.entries = नोंदी

journal.window.transcripts.browse.entries.count = { $quantity ->
        [one] { $count } नोंद
       *[other] { $count } नोंदी
    }

journal.window.transcripts.browse.entry.absent = ही लिंक ज्या नोंदीकडे जाते ती तुमच्या जर्नलमध्ये नाही.

journal.window.transcripts.browse.entry.ambiguous = ही लिंक वाचता न येणाऱ्या नोंदीकडे जात असू शकते, त्यामुळे ती उघडली नाही.

journal.window.transcripts.browse.entry.error = ही नोंद लोड करता आली नाही.

journal.window.transcripts.browse.entry.loading = नोंद लोड होत आहे…

journal.window.transcripts.browse.entry.unreadable = ही लिंक ज्या नोंदीकडे जाते ती वाचता आली नाही.

journal.window.transcripts.browse.filtered = इथे या स्रोताकडून काही नाही

journal.window.transcripts.browse.four = 4 तास

journal.window.transcripts.browse.future = पुढे { $time } वाजता

journal.window.transcripts.browse.gap = या वेळेत नोंदी नाहीत

journal.window.transcripts.browse.generated = तयार केलेले वर्णन

journal.window.transcripts.browse.go = जा

journal.window.transcripts.browse.half = 30 मिनिटे

journal.window.transcripts.browse.hour = 1 तास

journal.window.transcripts.browse.hours = तास

journal.window.transcripts.browse.later = नंतरचा काळ

journal.window.transcripts.browse.line = प्रीव्ह्यू ओळ { $total } पैकी { $line }

journal.window.transcripts.browse.list = सूची

journal.window.transcripts.browse.loading = प्रीव्ह्यू लोड होत आहेत

journal.window.transcripts.browse.locationerror = स्थान लोड झाले नाही

journal.window.transcripts.browse.minute = मिनिटावर जा

journal.window.transcripts.browse.missing = प्रीव्ह्यू नाही

journal.window.transcripts.browse.more = आणखी दाखवा

journal.window.transcripts.browse.nearby = या वेळेतील इतर नोंदी

journal.window.transcripts.browse.next = पुढील नोंद

journal.window.transcripts.browse.none = नोंदी नाहीत

journal.window.transcripts.browse.overview = दिवसाचा आढावा

journal.window.transcripts.browse.partial = { $quantity ->
        [one] या दिवसातील { $count } नोंद वाचता आली नाही, त्यामुळे हा दिवस पूर्ण नाही. तुमच्या जर्नलच्या कॉम्प्युटरवरील फोल्डरच्या परवानग्या किंवा डिस्क ॲक्सेस तपासा, आणि मग पुन्हा प्रयत्न करा. ही समस्या राहिली तर मदत घ्या.
       *[other] या दिवसातील { $count } नोंदी वाचता आल्या नाहीत, त्यामुळे हा दिवस पूर्ण नाही. तुमच्या जर्नलच्या कॉम्प्युटरवरील फोल्डरच्या परवानग्या किंवा डिस्क ॲक्सेस तपासा, आणि मग पुन्हा प्रयत्न करा. ही समस्या राहिली तर मदत घ्या.
    }

journal.window.transcripts.browse.partial.heading = या दिवसाचा काही भाग वाचता आला नाही.

journal.window.transcripts.browse.partial.region = अपूर्ण दिवसाची चेतावणी

journal.window.transcripts.browse.partial.resolved = या दिवसाच्या सर्व नोंदी लोड झाल्या.

journal.window.transcripts.browse.past = आधी { $time } वाजता

journal.window.transcripts.browse.photos = फोटो

journal.window.transcripts.browse.position = नोंद { $total } पैकी { $current }

journal.window.transcripts.browse.prev = मागील नोंद

journal.window.transcripts.browse.previews = प्रीव्ह्यू

journal.window.transcripts.browse.previewserror = प्रीव्ह्यू लोड झाले नाहीत

journal.window.transcripts.browse.prompt = इथे वाचण्यासाठी एखादी नोंद निवडा.

journal.window.transcripts.browse.quarter = 15 मिनिटे

journal.window.transcripts.browse.retry = पुन्हा प्रयत्न करा

journal.window.transcripts.browse.screen = स्क्रीनवरील मजकूर

journal.window.transcripts.browse.sources = स्रोत

journal.window.transcripts.browse.start.heading = येथे अजून काही नाही.

journal.window.transcripts.browse.start.invite = एखाद्या डिव्हाइसवर solstone ॲप सेट अप करा आणि तुम्ही ॲपसोबत जे शेअर करता ते ते घेते. ते सर्व तुमच्या जर्नलमध्ये जाते.

journal.window.transcripts.browse.start.waiting = solstone ॲप पेअर केले आहे. ते जे घेते ते तुमच्या जर्नलमध्ये जाते, आणि तुम्हाला ते इथे दिसेल.

journal.window.transcripts.browse.time = वेळेकडे जा

journal.window.transcripts.browse.unknown = स्रोत अज्ञात

journal.window.transcripts.browse.untimed = वेळेची नोंद नाही

journal.window.transcripts.browse.week = आठवडाभर हीच वेळ

journal.window.transcripts.browse.window = वेळेचा टप्पा

journal.window.transcripts.btn.label.failed.label.try.again = पुन्हा प्रयत्न करा

journal.window.transcripts.btn.label.pending.label.analyze.now = आता विश्लेषण करा

journal.window.transcripts.btn.title.audio.transcribe.this.segment.s.audio.and = या भागाचा ऑडिओ ट्रान्सक्राइब करा आणि शब्द तुमच्या जर्नलमध्ये जोडा.

journal.window.transcripts.btn.title.image.describe.this.segment.s.photos.and = या भागातील फोटोंचे वर्णन करा आणि वर्णने तुमच्या जर्नलमध्ये जोडा.

journal.window.transcripts.btn.title.label.process.this.segment.and.add.the = हा भाग प्रोसेस करा आणि निकाल तुमच्या जर्नलमध्ये जोडा.

journal.window.transcripts.btn.title.screen.describe.this.segment.s.screen.and = या भागाच्या स्क्रीनचे वर्णन करा आणि वर्णने तुमच्या जर्नलमध्ये जोडा.

journal.window.transcripts.button.label.close = बंद करा

journal.window.transcripts.button.label.open.details = तपशील उघडा

journal.window.transcripts.consent.stretch.content.kinds = म्हणजे { $content_kinds }.

journal.window.transcripts.consent.stretch.copy.arriving.anything.still.arriving.from.a.device = डिव्हाइसवरून अजून येणारे काहीही

journal.window.transcripts.consent.stretch.copy.audio.audio = ऑडिओ

journal.window.transcripts.consent.stretch.copy.body.body.data = शरीराविषयीचा डेटा

journal.window.transcripts.consent.stretch.copy.import.running.anything.from.an.import.that.s = अजून सुरू असलेल्या इंपोर्टमधील काहीही

journal.window.transcripts.consent.stretch.copy.imported.things.you.imported = तुम्ही इंपोर्ट केलेल्या गोष्टी

journal.window.transcripts.consent.stretch.copy.in.trash.any.other.segments.from.then.that = तेव्हाचे इतर कोणतेही भाग, जे मिटवण्याच्या तारखेपर्यंत ट्रॅशमध्ये राहतात

journal.window.transcripts.consent.stretch.copy.inflight.to.move.those.delete.this.stretch = ते हलवण्यासाठी, ते पूर्ण झाल्यावर हा काळ पुन्हा हटवा.

journal.window.transcripts.consent.stretch.copy.location.location = स्थान

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and = तुम्ही सांभाळत असलेले घटक, आणि तुमच्या जर्नलने त्यांच्याबद्दल लिहिलेले, ज्यात कदाचित अजूनही याचा उल्लेख असेल

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and.variant2 = तुम्ही सांभाळत असलेले घटक, आणि तुमच्या जर्नलने त्यांच्याबद्दल लिहिलेले, जे मिटवले जात नाहीत आणि त्यात कदाचित अजूनही याचा उल्लेख असेल

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from = त्यापासून तयार झालेल्या ॲक्टिव्हिटी, सारांश आणि घटक, ज्यात कदाचित अजूनही याचा उल्लेख असेल

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from.variant2 = त्यापासून तयार झालेल्या ॲक्टिव्हिटी, सारांश आणि घटक, जे मिटवले जात नाहीत आणि त्यात कदाचित अजूनही याचा उल्लेख असेल

journal.window.transcripts.consent.stretch.copy.madechanges.activities.made.from.it.drop.it = त्यापासून तयार झालेल्या ॲक्टिव्हिटींमधून आता त्याचा संदर्भ काढून टाकला जातो, आणि त्याच्या दिवसांचे आणि आठवड्यांचे वर्णन शोधामधून निघून जाते. मग तुमचे जर्नल तुम्ही निवडलेल्या विचारप्रक्रियेसह उरलेल्या गोष्टींमधून ते पुन्हा लिहिते. आढळलेल्या घटकांमधूनही त्याचा संदर्भ काढून टाकला जातो, आणि त्यातील कोणतेही आवाजाचे नमुने तुमच्या ओळखीच्या आवाजांमधून निघून जातात.

journal.window.transcripts.consent.stretch.copy.memories.memories.your.agents.saved.about.that = तुमच्या एजंटांनी त्या वेळेबद्दल सेव्ह केलेल्या आठवणी

journal.window.transcripts.consent.stretch.copy.other.other.things.in.your.journal = तुमच्या जर्नलमधील इतर गोष्टी

journal.window.transcripts.consent.stretch.copy.processing.anything.your.journal.is.still.working = ज्यावर तुमचे जर्नल अजून काम करत आहे असे काहीही

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now = ते सर्व आता तुमच्या जर्नलमधून काढून टाकले जाते आणि परत मिळवता येत नाही.

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now.variant2 = ते सर्व आता तुमच्या जर्नलमधून काढून टाकले जाते आणि एकच गोष्ट म्हणून ट्रॅशमध्ये प्रतीक्षा करते, मग ते मिटवले जाते. तोपर्यंत तुम्ही ते रिकव्हर करू शकता.

journal.window.transcripts.consent.stretch.copy.screen.screen = स्क्रीन

journal.window.transcripts.consent.stretch.copy.stayslead.these.stay.in.your.journal = या गोष्टी तुमच्या जर्नलमध्ये राहतात:

journal.window.transcripts.consent.stretch.copy.title.delete.a.stretch.of.time = एखादा काळ हटवायचा का?

journal.window.transcripts.consent.stretch.copy.title.erase.this.stretch.of.time.now = हा काळ आता मिटवायचा का?

journal.window.transcripts.consent.stretch.copy.whole.day.whole.day.body.data.like.a = यामध्ये पूर्णपणे न येणाऱ्या दिवसासाठी संपूर्ण दिवसाचा शरीराचा डेटा, जसे की दिवसाचा झोपेचा किंवा तयारीचा स्कोअर

journal.window.transcripts.consent.stretch.erase.range = हे तुमच्या जर्नलमधील { $start_time } पासून { $end_time } पर्यंतचे सर्व काही मिटवते.

journal.window.transcripts.consent.stretch.journal.zone = वेळा तुमच्या जर्नलच्या टाइम झोनमध्ये ({ $journal_zone }) आहेत.

journal.window.transcripts.consent.stretch.move.range = हे तुमच्या जर्नलमधील { $start_time } पासून { $end_time } पर्यंतचे सर्व काही हलवते.

journal.window.transcripts.consent.trash.copy.analysis.analysis.stored.with.it = त्यासोबत साठवलेले विश्लेषण

journal.window.transcripts.consent.trash.copy.audio.audio = ऑडिओ

journal.window.transcripts.consent.trash.copy.conversation.conversation = संभाषण

journal.window.transcripts.consent.trash.copy.erase.if.it.s.the.last.segment = हा त्याच्या इंपोर्टमधील शेवटचा भाग असेल, तर तो इंपोर्ट, त्याने ठेवलेली कोणतीही फाइल आणि ट्रॅशमधील त्याचे कोणतेही भाग यासोबत मिटवले जातात.

journal.window.transcripts.consent.trash.copy.erase.if.these.include.the.last.segments = यामध्ये एखाद्या इंपोर्टमधील शेवटचे भाग समाविष्ट असतील, तर तो इंपोर्ट, त्याने ठेवलेली कोणतीही फाइल आणि ट्रॅशमधील त्याचे कोणतेही भाग यांच्यासोबत मिटवले जातात.

journal.window.transcripts.consent.trash.copy.erasefound.detected.entities.drop.them.too.and = आढळलेल्या घटकांमधूनही त्यांचा संदर्भ काढून टाकला जातो आणि त्यांतील आवाजाचे कोणतेही नमुने तुमच्या ओळखीच्या आवाजांमधून निघून जातात. तुम्ही सांभाळत असलेले घटक मिटवले जात नाहीत आणि तुमच्या जर्नलने त्यांच्याबद्दल लिहिलेल्यात कदाचित अजूनही त्यांचा उल्लेख असेल.

journal.window.transcripts.consent.trash.copy.eraselead.this.erases.each.segment.s.own = हे प्रत्येक भागाचे स्वतःचे पुढील सर्व मिटवते:

journal.window.transcripts.consent.trash.copy.erasenow.erase.now = आता मिटवा

journal.window.transcripts.consent.trash.copy.erasereach.they.leave.your.journal.now.and = ते आता तुमच्या जर्नलमधून काढून टाकले जातात आणि परत मिळवता येत नाहीत.

journal.window.transcripts.consent.trash.copy.erasestays.activities.made.from.them.drop.them = त्यांपासून तयार झालेल्या ॲक्टिव्हिटींमधून आता त्यांचा संदर्भ काढून टाकला जातो, आणि त्यांच्या दिवसांचे आणि आठवड्यांचे वर्णन शोधामधून निघून जाते. मग तुमचे जर्नल तुम्ही निवडलेल्या विचारप्रक्रियेसह उरलेल्या गोष्टींमधून ते पुन्हा लिहिते.

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and = आढळलेल्या घटकांमधूनही त्याचा संदर्भ काढून टाकला जातो आणि त्यातील आवाजाचे कोणतेही नमुने तुमच्या ओळखीच्या आवाजांमधून निघून जातात. तुम्ही सांभाळत असलेले घटक तसेच राहतात आणि तुमच्या जर्नलने त्यांच्याबद्दल लिहिलेल्यात कदाचित अजूनही त्याचा उल्लेख असेल.

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and.variant2 = आढळलेल्या घटकांमधूनही त्याचा संदर्भ काढून टाकला जातो आणि त्यातील आवाजाचे कोणतेही नमुने तुमच्या ओळखीच्या आवाजांमधून निघून जातात. तुम्ही सांभाळत असलेले घटक मिटवले जात नाहीत आणि तुमच्या जर्नलने त्यांच्याबद्दल लिहिलेल्यात कदाचित अजूनही त्याचा उल्लेख असेल.

journal.window.transcripts.consent.trash.copy.imported.content = इंपोर्ट केलेला मजकूर

journal.window.transcripts.consent.trash.copy.lead.this.erases.the.segment.s.own = हे या भागाचे स्वतःचे पुढील सर्व मिटवते:

journal.window.transcripts.consent.trash.copy.lead.this.moves.the.segment.s.own = हे या भागाचे स्वतःचे पुढील सर्व हलवते:

journal.window.transcripts.consent.trash.copy.location.location = स्थान

journal.window.transcripts.consent.trash.copy.many.the.files.its.import.kept.stay = त्याच्या इंपोर्टने ठेवलेल्या फाइल तुमच्या जर्नलमध्येच राहतात, कारण इतर भाग अजूनही त्यांतून येतात. त्यांना काढून टाकण्यासाठी, इंपोर्ट हटवा.

journal.window.transcripts.consent.trash.copy.manyone.other.segment.from.those.imports.in = ट्रॅशमधील त्या इंपोर्टमधील इतर 1 भागही मिटवला जातो.

journal.window.transcripts.consent.trash.copy.messages.message = मेसेज

journal.window.transcripts.consent.trash.copy.messages.messages = मेसेज

journal.window.transcripts.consent.trash.copy.move.if.it.s.the.last.segment = हा त्याच्या इंपोर्टमधील शेवटचा भाग असेल, तर तो इंपोर्ट आणि त्याने ठेवलेली कोणतीही फाइल यासोबत ट्रॅशमध्ये जातात.

journal.window.transcripts.consent.trash.copy.move.if.these.include.the.last.segments = यामध्ये एखाद्या इंपोर्टमधील शेवटचे भाग समाविष्ट असतील, तर तो इंपोर्ट आणि त्याने ठेवलेली कोणतीही फाइल यांच्यासोबत ट्रॅशमध्ये जातात.

journal.window.transcripts.consent.trash.copy.movefound.detected.entities.drop.them.too.and = आढळलेल्या घटकांमधूनही त्यांचा संदर्भ काढून टाकला जातो आणि त्यांतील आवाजाचे कोणतेही नमुने तुमच्या ओळखीच्या आवाजांमधून निघून जातात. तुम्ही सांभाळत असलेले घटक तसेच राहतात आणि तुमच्या जर्नलने त्यांच्याबद्दल लिहिलेल्यात कदाचित अजूनही त्यांचा उल्लेख असेल.

journal.window.transcripts.consent.trash.copy.movelead.this.moves.each.segment.s.own = हे प्रत्येक भागाचे स्वतःचे पुढील सर्व हलवते:

journal.window.transcripts.consent.trash.copy.movereach.they.leave.your.journal.now.and = ते आता तुमच्या जर्नलमधून काढून टाकले जातात आणि ट्रॅशमध्ये राहतात, मग ते मिटवले जातात. तोपर्यंत तुम्ही प्रत्येक भाग रिकव्हर करू शकता.

journal.window.transcripts.consent.trash.copy.movestays.activities.made.from.them.drop.them = त्यांपासून तयार झालेल्या ॲक्टिव्हिटींमधून आता त्यांचा संदर्भ काढून टाकला जातो, आणि त्यांच्या दिवसांचे आणि आठवड्यांचे वर्णन शोधामधून निघून जाते. मग तुमचे जर्नल तुम्ही निवडलेल्या विचारप्रक्रियेसह उरलेल्या गोष्टींमधून ते पुन्हा लिहिते.

journal.window.transcripts.consent.trash.copy.movetotrash.move.to.trash = ट्रॅशमध्ये हलवा

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from = हा त्याच्या इंपोर्टमधील शेवटचा भाग आहे, त्यामुळे तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत मिटवली जाते.

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from.variant2 = हा त्याच्या इंपोर्टमधील शेवटचा भाग आहे, त्यामुळे तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत ट्रॅशमध्ये जाते.

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from = हा त्याच्या इंपोर्टमधील शेवटचा भाग आहे, त्यामुळे त्याने ठेवलेली फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत मिटवल्या जातात.

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from.variant2 = हा त्याच्या इंपोर्टमधील शेवटचा भाग आहे, त्यामुळे त्याने ठेवलेली फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत ट्रॅशमध्ये जातात.

journal.window.transcripts.consent.trash.copy.one.the.file.import.kept.stays.in = 1 इंपोर्टने ठेवलेली फाइल तुमच्या जर्नलमध्येच राहते, कारण इतर भाग अजूनही त्यातून येतात. ती काढून टाकण्यासाठी, इंपोर्ट व्ह्यूवर इंपोर्ट हटवा.

journal.window.transcripts.consent.trash.copy.one.the.file.it.came.from.stays = हे ज्या फाइलमधून आले ती तुमच्या जर्नलमध्येच राहते, कारण इतर भाग अजूनही त्यातून येतात. ती काढून टाकण्यासाठी, इंपोर्ट हटवा.

journal.window.transcripts.consent.trash.copy.one.the.import.s.other.segment.in = ट्रॅशमधील त्या इंपोर्टचा इतर भागही यासोबत मिटवला जातो.

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the = यामध्ये 1 इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे त्याने ठेवलेली फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळही मिटवल्या जातात.

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the.variant2 = यामध्ये 1 इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे त्याने ठेवलेली फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळही ट्रॅशमध्ये जातात.

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the = यामध्ये 1 इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे तुमच्या इंपोर्ट इतिहासातील त्याची ओळही मिटवली जाते.

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the.variant2 = यामध्ये 1 इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे तुमच्या इंपोर्ट इतिहासातील त्याची ओळही ट्रॅशमध्ये जाते.

journal.window.transcripts.consent.trash.copy.oneone.other.segment.from.that.import.in = ट्रॅशमधील त्या इंपोर्टचा इतर 1 भागही मिटवला जातो.

journal.window.transcripts.consent.trash.copy.openimport.open.the.import = इंपोर्ट उघडा

journal.window.transcripts.consent.trash.copy.photo.photo = फोटो

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and = तो आता तुमच्या जर्नलमधून काढून टाकला जातो आणि परत मिळवता येत नाही.

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and.variant2 = तो आता तुमच्या जर्नलमधून काढून टाकला जातो आणि ट्रॅशमध्ये राहतो, मग तो मिटवला जातो. तोपर्यंत तुम्ही तो रिकव्हर करू शकता.

journal.window.transcripts.consent.trash.copy.screen.screen.frames = स्क्रीनची चित्रे

journal.window.transcripts.consent.trash.copy.screenshot.screenshot = स्क्रीनशॉट

journal.window.transcripts.consent.trash.copy.stays.activities.made.from.it.drop.it = त्यापासून तयार झालेल्या ॲक्टिव्हिटींमधून आता त्याचा संदर्भ काढून टाकला जातो, आणि त्याच्या दिवसाचे आणि आठवड्याचे वर्णन शोधामधून निघून जाते. मग तुमचे जर्नल तुम्ही निवडलेल्या विचारप्रक्रियेसह उरलेल्या गोष्टींमधून ते पुन्हा लिहिते.

journal.window.transcripts.consent.trash.copy.title.delete.segment = भाग हटवायचा का?

journal.window.transcripts.consent.trash.copy.title.erase.this.segment.now = हा भाग आता मिटवायचा का?

journal.window.transcripts.consent.trash.copy.transcript.transcript = ट्रान्सक्रिप्ट

journal.window.transcripts.consent.trash.copy.unknown.any.file.its.import.kept.stays = त्याच्या इंपोर्टने ठेवलेल्या कोणत्याही फाइल तुमच्या जर्नलमध्येच राहतात, कारण इतर भाग अजूनही त्यांतून येतात. त्या काढून टाकण्यासाठी, इंपोर्ट हटवा.

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from = हा त्याच्या इंपोर्टमधील शेवटचा भाग आहे, त्यामुळे त्याने ठेवलेली कोणतीही फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत मिटवल्या जातात.

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from.variant2 = हा त्याच्या इंपोर्टमधील शेवटचा भाग आहे, त्यामुळे त्याने ठेवलेली कोणतीही फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत ट्रॅशमध्ये जातात.

journal.window.transcripts.consent.trash.import.erase.files.count = { $retained_files_quantity ->
        [one] हा त्याच्या इंपोर्टमधील शेवटचा भाग आहे, त्यामुळे त्याने ठेवलेली { $retained_files } फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत मिटवल्या जातात.
       *[other] हा त्याच्या इंपोर्टमधील शेवटचा भाग आहे, त्यामुळे त्याने ठेवलेल्या { $retained_files } फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत मिटवल्या जातात.
    }

journal.window.transcripts.consent.trash.import.erase.named = हा { $import_name } मधील शेवटचा भाग आहे, त्यामुळे ती फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत मिटवल्या जातात.

journal.window.transcripts.consent.trash.import.move.files.count = { $retained_files_quantity ->
        [one] हा त्याच्या इंपोर्टमधील शेवटचा भाग आहे, त्यामुळे त्याने ठेवलेली { $retained_files } फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत ट्रॅशमध्ये जातात.
       *[other] हा त्याच्या इंपोर्टमधील शेवटचा भाग आहे, त्यामुळे त्याने ठेवलेल्या { $retained_files } फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत ट्रॅशमध्ये जातात.
    }

journal.window.transcripts.consent.trash.import.move.named = हा { $import_name } मधील शेवटचा भाग आहे, त्यामुळे ती फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळ यासोबत ट्रॅशमध्ये जातात.

journal.window.transcripts.consent.trash.import.pending.count = { $waiting_segments_quantity ->
        [one] ट्रॅशमधील त्या इंपोर्टचा इतर { $waiting_segments } भागही यासोबत मिटवला जातो.
       *[other] ट्रॅशमधील त्या इंपोर्टचे इतर { $waiting_segments } भागही यासोबत मिटवले जातात.
    }

journal.window.transcripts.consent.trash.import.set.erase.named = यामध्ये { $import_name } मधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे ती फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळही मिटवल्या जातात.

journal.window.transcripts.consent.trash.import.set.move.named = यामध्ये { $import_name } मधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे ती फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळही ट्रॅशमध्ये जातात.

journal.window.transcripts.consent.trash.import.set.pending.count = { $waiting_segments_quantity ->
        [one] ट्रॅशमधील त्या इंपोर्टचा इतर { $waiting_segments } भागही मिटवला जातो.
       *[other] ट्रॅशमधील त्या इंपोर्टचे इतर { $waiting_segments } भागही मिटवले जातात.
    }

journal.window.transcripts.consent.trash.import.stay.named = { $import_name }, ज्या फाइलमधून हे आले, ती तुमच्या जर्नलमध्येच राहते, कारण इतर भाग अजूनही त्यातून येतात. ती काढून टाकण्यासाठी, इंपोर्ट हटवा.

journal.window.transcripts.consent.trash.imports.set.erase.count = { $imports_quantity ->
        [one] यामध्ये { $imports } इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे त्याने ठेवलेल्या फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळही मिटवल्या जातात.
       *[other] यामध्ये { $imports } इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे त्यांनी ठेवलेल्या फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्यांच्या ओळीही मिटवल्या जातात.
    }

journal.window.transcripts.consent.trash.imports.set.erase.without.files.count = { $imports_quantity ->
        [one] यामध्ये { $imports } इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे तुमच्या इंपोर्ट इतिहासातील त्याची ओळही मिटवली जाते.
       *[other] यामध्ये { $imports } इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे तुमच्या इंपोर्ट इतिहासातील त्यांच्या ओळीही मिटवल्या जातात.
    }

journal.window.transcripts.consent.trash.imports.set.move.count = { $imports_quantity ->
        [one] यामध्ये { $imports } इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे त्याने ठेवलेल्या फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्याची ओळही ट्रॅशमध्ये जातात.
       *[other] यामध्ये { $imports } इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे त्यांनी ठेवलेल्या फाइल आणि तुमच्या इंपोर्ट इतिहासातील त्यांच्या ओळीही ट्रॅशमध्ये जातात.
    }

journal.window.transcripts.consent.trash.imports.set.move.without.files.count = { $imports_quantity ->
        [one] यामध्ये { $imports } इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे तुमच्या इंपोर्ट इतिहासातील त्याची ओळही ट्रॅशमध्ये जाते.
       *[other] यामध्ये { $imports } इंपोर्टमधील शेवटचे भाग समाविष्ट आहेत, त्यामुळे तुमच्या इंपोर्ट इतिहासातील त्यांच्या ओळीही ट्रॅशमध्ये जातात.
    }

journal.window.transcripts.consent.trash.imports.set.pending.count = { $waiting_segments_quantity ->
        [one] ट्रॅशमधील त्या इंपोर्टमधील इतर { $waiting_segments } भागही मिटवला जातो.
       *[other] ट्रॅशमधील त्या इंपोर्टमधील इतर { $waiting_segments } भागही मिटवले जातात.
    }

journal.window.transcripts.consent.trash.imports.stay.count = { $imports_quantity ->
        [one] { $imports } इंपोर्टने ठेवलेल्या फाइल तुमच्या जर्नलमध्येच राहतात, कारण इतर भाग अजूनही त्यातून येतात. त्या काढून टाकण्यासाठी, इंपोर्ट व्ह्यूवर इंपोर्ट हटवा.
       *[other] { $imports } इंपोर्टनी ठेवलेल्या फाइल तुमच्या जर्नलमध्येच राहतात, कारण इतर भाग अजूनही त्यांतून येतात. एखादी काढून टाकण्यासाठी, इंपोर्ट व्ह्यूवर तिचा इंपोर्ट हटवा.
    }

journal.window.transcripts.consent.trash.imports.stay.named = { $import_name } तुमच्या जर्नलमध्येच राहते, कारण इतर भाग अजूनही त्यातून येतात. ते काढून टाकण्यासाठी, इंपोर्ट व्ह्यूवर त्याचा इंपोर्ट हटवा.

journal.window.transcripts.consent.trash.media.size = सध्याच्या मूळ मीडियाचा आकार: { $media_size }

journal.window.transcripts.consent.trash.photo.library.stays = तुमच्या फोटो लायब्ररीमध्ये काहीही बदलत नाही. हटवलेले फोटो नंतरच्या सिंकमध्ये परत येत नाहीत.

journal.window.transcripts.consent.trash.selection.erase.title = { $segments_quantity ->
        [one] { $segments } भाग आता मिटवायचा का?
       *[other] { $segments } भाग आता मिटवायचे का?
    }

journal.window.transcripts.consent.trash.selection.more = { $segments_quantity ->
        [one] आणि आणखी { $segments }
       *[other] आणि आणखी { $segments }
    }

journal.window.transcripts.consent.trash.selection.move.title = { $segments_quantity ->
        [one] { $segments } भाग हटवायचा का?
       *[other] { $segments } भाग हटवायचे का?
    }

journal.window.transcripts.conversation.reason.insufficient.evidence = ते ज्या फाइलमधून आले त्यात ते बोललेले होते की लिहिलेले हे दिसत नाही.

journal.window.transcripts.conversation.reason.origin.unknown = ते कोणत्या फाइलमधून आले हे तुमच्या जर्नलला सांगता येत नाही.

journal.window.transcripts.conversation.reason.original.missing = ते ज्या फाइलमधून आले ती तुमच्या जर्नलमध्ये नाही.

journal.window.transcripts.conversation.unresolved = हे संभाषण बोललेले होते की लिहिलेले हे तुमच्या जर्नलला सांगता येत नाही.

journal.window.transcripts.conversation.why = का

journal.window.transcripts.damaged.body.kept = { $valid_quantity ->
        [one] तुमच्या जर्नलने 1 वैध ओळ ठेवली. { $damaged_quantity ->
        [one] खराब झालेली ओळ लोड केली नाही.
       *[other] खराब झालेल्या ओळी लोड केल्या नाहीत.
    }
       *[other] तुमच्या जर्नलने { $valid } वैध ओळी ठेवल्या. { $damaged_quantity ->
        [one] खराब झालेली ओळ लोड केली नाही.
       *[other] खराब झालेल्या ओळी लोड केल्या नाहीत.
    }
    }

journal.window.transcripts.damaged.body.kept.tail = { $valid_quantity ->
        [one] तुमच्या जर्नलने 1 वैध ओळ ठेवली. { $damaged_quantity ->
        [one] शेवटची खराब झालेली ओळ लोड केली नाही.
       *[other] शेवटच्या खराब झालेल्या ओळी लोड केल्या नाहीत.
    }
       *[other] तुमच्या जर्नलने { $valid } वैध ओळी ठेवल्या. { $damaged_quantity ->
        [one] शेवटची खराब झालेली ओळ लोड केली नाही.
       *[other] शेवटच्या खराब झालेल्या ओळी लोड केल्या नाहीत.
    }
    }

journal.window.transcripts.damaged.body.none = { $damaged_quantity ->
        [one] खराब झालेली ओळ लोड केली नाही.
       *[other] खराब झालेल्या ओळी लोड केल्या नाहीत.
    }

journal.window.transcripts.damaged.body.none.tail = { $damaged_quantity ->
        [one] शेवटची खराब झालेली ओळ लोड केली नाही.
       *[other] शेवटच्या खराब झालेल्या ओळी लोड केल्या नाहीत.
    }

journal.window.transcripts.damaged.details.row = { $damaged_quantity ->
        [one] { $file } · 1 खराब · { $valid_quantity ->
        [one] 1 वैध ठेवली
       *[other] { $valid } वैध ठेवल्या
    }
       *[other] { $file } · { $damaged } खराब · { $valid_quantity ->
        [one] 1 वैध ठेवली
       *[other] { $valid } वैध ठेवल्या
    }
    }

journal.window.transcripts.damaged.details.row.tail = { $damaged_quantity ->
        [one] { $file } · शेवटी 1 खराब · { $valid_quantity ->
        [one] 1 वैध ठेवली
       *[other] { $valid } वैध ठेवल्या
    }
       *[other] { $file } · शेवटी { $damaged } खराब · { $valid_quantity ->
        [one] 1 वैध ठेवली
       *[other] { $valid } वैध ठेवल्या
    }
    }

journal.window.transcripts.damaged.details.trigger = तांत्रिक तपशील

journal.window.transcripts.damaged.headline = { $damaged_quantity ->
        [one] 1 खराब झालेली ओळ वाचता आली नाही
       *[other] { $damaged } खराब झालेल्या ओळी वाचता आल्या नाहीत
    }

journal.window.transcripts.damaged.set.aside.action = { $damaged_quantity ->
        [one] खराब झालेली ओळ बाजूला ठेवा
       *[other] खराब झालेल्या ओळी बाजूला ठेवा
    }

journal.window.transcripts.damaged.set.aside.busy = बाजूला ठेवत आहे…

journal.window.transcripts.damaged.set.aside.confirm.action = बाजूला ठेवा

journal.window.transcripts.damaged.set.aside.confirm.body = { $damaged_quantity ->
        [one] तुमचे जर्नल खराब झालेली ओळ त्याच फोल्डरमधील सोबतच्या फाइलमध्ये हलवेल आणि प्रत्येक वैध ओळ ठेवेल. काहीही हटवले जात नाही.
       *[other] तुमचे जर्नल खराब झालेल्या ओळी त्याच फोल्डरमधील सोबतच्या फाइलमध्ये हलवेल आणि प्रत्येक वैध ओळ ठेवेल. काहीही हटवले जात नाही.
    }

journal.window.transcripts.damaged.set.aside.confirm.title = { $damaged_quantity ->
        [one] 1 खराब झालेली ओळ बाजूला ठेवायची का?
       *[other] { $damaged } खराब झालेल्या ओळी बाजूला ठेवायच्या का?
    }

journal.window.transcripts.damaged.set.aside.failed = ते बाजूला ठेवता आले नाही. पुन्हा प्रयत्न करा.

journal.window.transcripts.date.last.weekday = मागील{ $slot1 }{ $weekday }

journal.window.transcripts.date.narrow.friday = शु

journal.window.transcripts.date.narrow.monday = सो

journal.window.transcripts.date.narrow.saturday = श

journal.window.transcripts.date.narrow.sunday = र

journal.window.transcripts.date.narrow.thursday = गु

journal.window.transcripts.date.narrow.tuesday = मं

journal.window.transcripts.date.narrow.wednesday = बु

journal.window.transcripts.date.next.week = पुढचा आठवडा

journal.window.transcripts.date.previous.week = मागील आठवडा

journal.window.transcripts.date.today = आज

journal.window.transcripts.date.today.narrow = आ

journal.window.transcripts.date.years = वर्षे

journal.window.transcripts.date.yesterday = काल

journal.window.transcripts.day.latest = शेवटची नोंद { $time } वाजता · { $device }

journal.window.transcripts.day.load.error.status = दिवसाचा डेटा लोड करता आला नाही:{ $slot1 }{ $status }

journal.window.transcripts.day.load.retry = पुन्हा प्रयत्न करा

journal.window.transcripts.desktop.active = कॉम्प्युटर वापरात

journal.window.transcripts.desktop.idle = कॉम्प्युटर वापरात नाही

journal.window.transcripts.desktop.locked = कॉम्प्युटर लॉक केलेला

journal.window.transcripts.desktop.terminal = टर्मिनल

journal.window.transcripts.desktop.unavailable = डेस्कटॉपवरील काही ॲक्टिव्हिटी वाचता आली नाही

journal.window.transcripts.disclosure.label.recent.raw.signal.rows = अलीकडच्या मूळ सिग्नलच्या ओळी

journal.window.transcripts.entries.quantity = { $items_quantity ->
        [one] ट्रान्सक्रिप्ट नोंदी, { $items } आयटम
       *[other] ट्रान्सक्रिप्ट नोंदी, { $items } आयटम
    }

journal.window.transcripts.entries.show.remaining = { $remaining_quantity ->
        [one] या गटाचा उर्वरित भाग दाखवा (आणखी { $remaining }) →
       *[other] या गटाचा उर्वरित भाग दाखवा (आणखी { $remaining }) →
    }

journal.window.transcripts.entries.shown = { $shown_quantity ->
        [one] दाखवलेल्या ट्रान्सक्रिप्ट नोंदी: { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } पैकी { $shown }
       *[other] दाखवलेल्या ट्रान्सक्रिप्ट नोंदी: { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } पैकी { $shown }
    }

journal.window.transcripts.entry.play.from.time = { $time } पासून वाजवा

journal.window.transcripts.entry.possible.name = (संभाव्य नाव: { $entity_name })

journal.window.transcripts.field.label.segments.in.this.range = या श्रेणीतील भाग

journal.window.transcripts.folder.activity.heading = फोल्डरमधील ॲक्टिव्हिटी

journal.window.transcripts.folder.delete.part = फोल्डरमधील ॲक्टिव्हिटी

journal.window.transcripts.folder.delete.reassurance = तुमच्या फोल्डरमध्ये काहीही बदलत नाही.

journal.window.transcripts.folder.details.only = फक्त तपशील

journal.window.transcripts.folder.group.all = सर्व { $extensions }

journal.window.transcripts.folder.group.files = { $files_quantity ->
        [one] { $files } फाइल
       *[other] { $files } फाइल
    }

journal.window.transcripts.folder.group.mostly = बहुतांश { $extensions }

journal.window.transcripts.folder.group.moved = { $files_quantity ->
        [one] { $from } मधून { $folder } मध्ये { $files } फाइल
       *[other] { $from } मधून { $folder } मध्ये { $files } फाइल
    }

journal.window.transcripts.folder.group.place = { $files_quantity ->
        [one] { $folder } मध्ये { $files } फाइल
       *[other] { $folder } मध्ये { $files } फाइल
    }

journal.window.transcripts.folder.group.show = फाइल दाखवा

journal.window.transcripts.folder.group.subfolders = { $more_quantity ->
        [one] { $folders } आणि आणखी { $more } फोल्डर
       *[other] { $folders } आणि आणखी { $more } फोल्डर
    }

journal.window.transcripts.folder.origin = { $domain } वरून

journal.window.transcripts.folder.rail.label = फोल्डर

journal.window.transcripts.folder.revision = सुधारणा

journal.window.transcripts.folder.summary.all.content = { $count } फाइल · सर्वांमध्ये मजकूर आहे

journal.window.transcripts.folder.summary.all.details = { $count } फाइल · फक्त तपशील

journal.window.transcripts.folder.summary.mixed = { $count } फाइल · { $content } मजकुरासह · { $details } फक्त तपशील

journal.window.transcripts.folder.summary.one.content = 1 फाइल · मजकुरासह

journal.window.transcripts.folder.summary.one.details = 1 फाइल · फक्त तपशील

journal.window.transcripts.folder.verb.added = जोडले

journal.window.transcripts.folder.verb.edited = संपादित

journal.window.transcripts.folder.verb.lastchanged = शेवटचा बदल

journal.window.transcripts.folder.verb.moved = हलवले

journal.window.transcripts.folder.verb.removed = काढून टाकले

journal.window.transcripts.folder.verb.renamed = नाव बदलले

journal.window.transcripts.folder.verb.revised = सुधारित

journal.window.transcripts.glow.audio.clip.at = व्हॉइस क्लिप · { $time }

journal.window.transcripts.glow.audio.expired = मूळ ऑडिओ उपलब्ध नाही

journal.window.transcripts.glow.delete.erase.learning.note.both = हा ग्लो मिटवल्यावर त्याने तुमच्या जर्नलला तुमच्या आवाजाबद्दल आणि चेहऱ्याबद्दल जे शिकवले तेही काढून टाकले जाते.

journal.window.transcripts.glow.delete.erase.learning.note.face = हा ग्लो मिटवल्यावर त्याने तुमच्या जर्नलला तुमच्या चेहऱ्याबद्दल जे शिकवले तेही काढून टाकले जाते.

journal.window.transcripts.glow.delete.erase.learning.note.voice = हा ग्लो मिटवल्यावर त्याने तुमच्या जर्नलला तुमच्या आवाजाबद्दल जे शिकवले तेही काढून टाकले जाते.

journal.window.transcripts.glow.delete.erase.title = हा ग्लो आता मिटवा

journal.window.transcripts.glow.delete.learning.note.both = हा ग्लो ट्रॅशमध्ये हलवल्यावर त्याने तुमच्या जर्नलला तुमच्या आवाजाबद्दल आणि चेहऱ्याबद्दल जे शिकवले तेही काढून टाकले जाते. रिस्टोअर केल्यावर सर्व काही परत येते.

journal.window.transcripts.glow.delete.learning.note.face = हा ग्लो ट्रॅशमध्ये हलवल्यावर त्याने तुमच्या जर्नलला तुमच्या चेहऱ्याबद्दल जे शिकवले तेही काढून टाकले जाते. रिस्टोअर केल्यावर सर्व काही परत येते.

journal.window.transcripts.glow.delete.learning.note.voice = हा ग्लो ट्रॅशमध्ये हलवल्यावर त्याने तुमच्या जर्नलला तुमच्या आवाजाबद्दल जे शिकवले तेही काढून टाकले जाते. रिस्टोअर केल्यावर सर्व काही परत येते.

journal.window.transcripts.glow.delete.part.frames = कॅमेरा फ्रेम

journal.window.transcripts.glow.delete.part.tapped = टॅप केलेल्या नोट्स

journal.window.transcripts.glow.delete.part.typed = टाइप केलेले शब्द

journal.window.transcripts.glow.delete.title = ग्लो हटवा

journal.window.transcripts.glow.frame.empty = या फ्रेमसाठी कोणतेही तपशील वर्णन केलेले नाहीत

journal.window.transcripts.glow.frame.failed = या कॅमेरा फ्रेमचे वर्णन करता आले नाही

journal.window.transcripts.glow.frame.front = पुढचा कॅमेरा

journal.window.transcripts.glow.frame.group = { $frames_quantity ->
        [one] { $lens } · 1 फ्रेम
       *[other] { $lens } · { $frames } फ्रेम
}

journal.window.transcripts.glow.frame.group.both = { $frames_quantity ->
        [one] पुढचा आणि मागचा कॅमेरा · 1 फ्रेम
       *[other] पुढचा आणि मागचा कॅमेरा · { $frames } फ्रेम
}

journal.window.transcripts.glow.frame.pending = कॅमेरा फ्रेमचे वर्णन अजून केलेले नाही

journal.window.transcripts.glow.frame.rear = मागचा कॅमेरा

journal.window.transcripts.glow.frame.viewer.label = कॅमेरा फ्रेम व्ह्यूअर

journal.window.transcripts.glow.frames.expired = { $frames_quantity ->
        [one] मूळ कॅमेरा फ्रेम उपलब्ध नाही
       *[other] मूळ कॅमेरा फ्रेम उपलब्ध नाहीत
}

journal.window.transcripts.glow.heading = ग्लो · { $device }

journal.window.transcripts.glow.label = ग्लो

journal.window.transcripts.glow.speaker.you = तुम्ही

journal.window.transcripts.glow.tab.frames = कॅमेरा फ्रेम

journal.window.transcripts.glow.tapped.label = टॅप केलेले

journal.window.transcripts.glow.typed.label = टाइप केलेले

journal.window.transcripts.glow.voice.empty = या क्लिपमध्ये बोलणे आढळले नाही

journal.window.transcripts.glow.voice.failed = ही क्लिप ट्रान्सक्राइब करता आली नाही

journal.window.transcripts.glow.voice.pending = व्हॉइस क्लिप अजून ट्रान्सक्राइब केलेली नाही

journal.window.transcripts.granola.copy.attendees.attendees = सहभागी

journal.window.transcripts.granola.copy.calendar.calendar.event = कॅलेंडरमधील इव्हेंट

journal.window.transcripts.granola.copy.heading.granola.s.notes.on.this.meeting = या मीटिंगवरील { $slot1 } च्या नोट्स

journal.window.transcripts.granola.copy.notranscript.granola.has.no.transcript.for.this = { $slot1 } कडे या मीटिंगचा ट्रान्सक्रिप्ट नाही.

journal.window.transcripts.granola.copy.open.open.in.granola = { $slot1 } मध्ये उघडा

journal.window.transcripts.granola.copy.privatenotes.your.notes = तुमच्या नोट्स

journal.window.transcripts.granola.copy.speakerassistive.as.granola.labelled.the.speaker = { $slot1 } ने वक्त्याला दिलेले लेबल

journal.window.transcripts.granola.copy.summary.summary = सारांश

journal.window.transcripts.kind.audio.and.screen = ऑडिओ आणि स्क्रीन

journal.window.transcripts.kind.audio.plus.screen = ऑडिओ + स्क्रीन

journal.window.transcripts.kind.desktop.activity = डेस्कटॉपवरील ॲक्टिव्हिटी

journal.window.transcripts.kind.location = स्थान

journal.window.transcripts.kind.pages = पाने

journal.window.transcripts.kind.photos = फोटो

journal.window.transcripts.legend.failed = प्रोसेस करता आले नाही

journal.window.transcripts.link.label.open.full.body.day = शरीराचा संपूर्ण दिवस उघडा

journal.window.transcripts.link.label.open.in.map = नकाशावर उघडा

journal.window.transcripts.location.only.readings = { $readings_quantity ->
        [one] या भागात फक्त स्थान आहे: 1 वाचन.
       *[other] या भागात फक्त स्थान आहे: { $readings } वाचने.
    }

journal.window.transcripts.location.show.count = { $segments_quantity ->
        [one] 1 स्थानाचा भाग दाखवा
       *[other] { $segments } स्थानाचे भाग दाखवा
    }

journal.window.transcripts.media.audio.duration = भागाचा ऑडिओ ·{ $slot1 }{ $duration }

journal.window.transcripts.media.audio.format.unsupported = स्वरूपास सपोर्ट नाही

journal.window.transcripts.media.audio.label = भागाचा ऑडिओ

journal.window.transcripts.media.frame.count = { $frames_quantity ->
        [one] 1 फ्रेम
       *[other] { $frames } फ्रेम
    }

journal.window.transcripts.media.frames.decoding = { $decoded_quantity ->
        [one] मुख्य फ्रेम डीकोड होत आहेत { $decoded }/{ $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } ({ $percent }%)…
       *[other] मुख्य फ्रेम डीकोड होत आहेत { $decoded }/{ $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } ({ $percent }%)…
    }

journal.window.transcripts.media.original.audio = या भागाचा मूळ ऑडिओ

journal.window.transcripts.media.original.audio.waiting = या भागाचा मूळ ऑडिओ ट्रॅशमध्ये आहे

journal.window.transcripts.media.original.screen = या भागाचा मूळ स्क्रीन मीडिया

journal.window.transcripts.media.original.screen.waiting = या भागाचा मूळ स्क्रीन मीडिया ट्रॅशमध्ये आहे

journal.window.transcripts.media.pending.duration = कालावधी{ $slot1 }{ $value }

journal.window.transcripts.media.pending.raw.media = मूळ मीडिया{ $slot1 }{ $value }

journal.window.transcripts.media.removal.import = तुम्ही इंपोर्ट केले तेव्हा रेकॉर्डिंग ठेवले गेले नव्हते

journal.window.transcripts.media.removal.missing.unrecorded.audio = या भागाचा मूळ ऑडिओ गायब आहे आणि हटवल्याची कोणतीही नोंद नाही.

journal.window.transcripts.media.removal.missing.unrecorded.screen = या भागाचा मूळ स्क्रीन मीडिया गायब आहे आणि हटवल्याची कोणतीही नोंद नाही.

journal.window.transcripts.media.removal.offload = तुमच्या बॅकअपमध्ये कॉपी झाल्यानंतर तुम्ही{ $slot1 }{ $what }{ $slot2 }हटवला

journal.window.transcripts.media.removal.owner = तुम्ही{ $slot1 }{ $what } हटवला

journal.window.transcripts.media.removal.owner.voice = तुमचे शब्द सेव्ह केल्यानंतर तुमच्या जर्नलने{ $slot1 }{ $what }{ $slot2 }हटवला

journal.window.transcripts.media.removal.policy = तुमच्या ठेवण्याच्या कालावधीच्या सेटिंग्जनुसार चिन्हांकित झाल्यानंतर तुम्ही{ $slot1 }{ $what }{ $slot2 }हटवला

journal.window.transcripts.media.removal.unavailable = { $what }{ $slot1 }आता तुमच्या जर्नलमध्ये नाही

journal.window.transcripts.media.screen.activity = स्क्रीनवरील ॲक्टिव्हिटी

journal.window.transcripts.media.screen.image = स्क्रीन इमेज

journal.window.transcripts.media.size.audio = ऑडिओ{ $slot1 }{ $size }

journal.window.transcripts.media.size.photo = फोटो{ $slot1 }{ $size }

journal.window.transcripts.media.size.screen = स्क्रीन{ $slot1 }{ $size }

journal.window.transcripts.media.trash.copy.desc.you.can.recover.it.there.until = ते मिटवले जाईपर्यंत तुम्ही ते तिथून रिकव्हर करू शकता.

journal.window.transcripts.media.trash.copy.link.open.trash = ट्रॅश उघडा

journal.window.transcripts.media.video.error.code = कोड{ $slot1 }{ $code }

journal.window.transcripts.message.assistant = सहाय्यक

journal.window.transcripts.message.attached = जोडलेली फाइल: { $name }

journal.window.transcripts.message.cc.only = cc { $cc }

journal.window.transcripts.message.forwarded.from = फॉरवर्ड केलेले, प्रेषक: { $author }

journal.window.transcripts.message.forwarded.heading = फॉरवर्ड केलेला मेसेज

journal.window.transcripts.message.open.document = दस्तऐवज उघडा

journal.window.transcripts.message.possible.quote = कदाचित उद्धरण

journal.window.transcripts.message.reply.to = { $author } यांना उत्तर · { $date }

journal.window.transcripts.message.reply.to.undated = { $author } यांना उत्तर

journal.window.transcripts.message.show.from.start = सुरुवातीपासून दाखवा

journal.window.transcripts.message.to = प्राप्तकर्ते: { $recipients }

journal.window.transcripts.message.to.cc = प्राप्तकर्ते: { $recipients } · cc { $cc }

journal.window.transcripts.message.to.everyone = सर्वांना

journal.window.transcripts.message.to.only = प्राप्तकर्ते: फक्त { $recipient }

journal.window.transcripts.message.truncated = या मेसेजचा पुढील भाग ठेवलेला नाही.

journal.window.transcripts.message.truncated.chars = { $chars_quantity ->
        [one] या मेसेजचा पुढील भाग ठेवलेला नाही ({ $chars } अक्षर कापले).
       *[other] या मेसेजचा पुढील भाग ठेवलेला नाही ({ $chars } अक्षरे कापली).
    }

journal.window.transcripts.message.unknown = अज्ञात

journal.window.transcripts.message.words.before = { $words_quantity ->
        [one] या उताऱ्यापूर्वी { $words } शब्द
       *[other] या उताऱ्यापूर्वी { $words } शब्द
    }

journal.window.transcripts.message.you = तुम्ही

journal.window.transcripts.moment.nav.label = या वेळेतील आयटम

journal.window.transcripts.moment.nav.position = { $total } पैकी { $current }

journal.window.transcripts.moment.stack.accessible = { $summary }, { $details }

journal.window.transcripts.moment.stack.items = { $count_quantity ->
        [one] { $count } आयटम
       *[other] { $count } आयटम
    }

journal.window.transcripts.moment.stack.photos = { $count_quantity ->
        [one] { $count } फोटो
       *[other] { $count } फोटो
    }

journal.window.transcripts.moment.stack.screenshots = { $count_quantity ->
        [one] { $count } स्क्रीनशॉट
       *[other] { $count } स्क्रीनशॉट
    }

journal.window.transcripts.notice.age.days = { $count } दि

journal.window.transcripts.notice.age.hours = { $count } ता

journal.window.transcripts.notice.age.minutes = { $count } मि

journal.window.transcripts.option.label.choose.a.segment = भाग निवडा

journal.window.transcripts.owner.desc.no.observations.were.found.for.this = या दिवसासाठी कोणत्याही नोंदी आढळल्या नाहीत

journal.window.transcripts.owner.desc.now.pick.a.block.in.the = आता वाचण्यासाठी तपशील स्तंभातील एक गट निवडा

journal.window.transcripts.owner.desc.pick.part.of.the.day.on = डावीकडे दिवसाचा एक भाग निवडा, नंतर वाचण्यासाठी तपशिलातील गट निवडा

journal.window.transcripts.owner.desc.reload.to.try.again = पुन्हा प्रयत्न करण्यासाठी पुन्हा लोड करा.

journal.window.transcripts.owner.desc.something.went.wrong.decoding.the.screen = स्क्रीन डेटा डीकोड करताना काहीतरी चुकले. भाग पुन्हा निवडून पहा.

journal.window.transcripts.owner.desc.something.went.wrong.loading.the.transcript = ट्रान्सक्रिप्ट लोड करताना काहीतरी चुकले. भाग पुन्हा निवडून पहा, किंवा पेज रिफ्रेश करा.

journal.window.transcripts.owner.desc.this.segment.has.no.audio.content = या भागात ऑडिओ नाही

journal.window.transcripts.owner.desc.this.segment.has.no.imported.mentra = या भागात कोणतीही इंपोर्ट केलेली { $slot1 } टेलिमेट्री नाही

journal.window.transcripts.owner.desc.this.segment.has.no.page.content = या भागात पेज मजकूर नाही

journal.window.transcripts.owner.desc.this.segment.has.no.photos = या भागात फोटो नाहीत

journal.window.transcripts.owner.desc.this.segment.has.no.screen.observations = या भागात स्क्रीनवरील नोंदी नाहीत

journal.window.transcripts.owner.desc.this.segment.has.no.transcript.content = या भागात ट्रान्सक्रिप्ट मजकूर नाही

journal.window.transcripts.owner.desc.try.again.in.a.moment = थोड्या वेळाने पुन्हा प्रयत्न करा

journal.window.transcripts.owner.heading.couldn.t.load.body.context = शरीराविषयीचा संदर्भ लोड करता आला नाही

journal.window.transcripts.owner.heading.couldn.t.load.screen.entries = स्क्रीनच्या नोंदी लोड करता आल्या नाहीत

journal.window.transcripts.owner.heading.couldn.t.load.this.segment = हा भाग लोड करता आला नाही

journal.window.transcripts.owner.heading.no.audio.entries = ऑडिओ नोंदी नाहीत

journal.window.transcripts.owner.heading.no.page.entries = पेज नोंदी नाहीत

journal.window.transcripts.owner.heading.no.photos = फोटो नाहीत

journal.window.transcripts.owner.heading.no.screen.entries = स्क्रीन नोंदी नाहीत

journal.window.transcripts.owner.heading.no.signal.context = सिग्नल संदर्भ नाही

journal.window.transcripts.owner.heading.no.transcript.entries = ट्रान्सक्रिप्ट नोंदी नाहीत

journal.window.transcripts.owner.heading.nothing.here = येथे काही नाही

journal.window.transcripts.owner.heading.transcripts.couldn.t.be.loaded = ट्रान्सक्रिप्ट लोड करता आले नाहीत.

journal.window.transcripts.owner.heading.your.day.at.a.glance = तुमचा दिवस एका दृष्टिक्षेपात

journal.window.transcripts.owner.status.or.action.couldn.t.copy.stream.id = स्ट्रीम ID कॉपी करता आला नाही

journal.window.transcripts.owner.status.or.action.stream.id.copied = स्ट्रीम ID कॉपी केला

journal.window.transcripts.photo.copy.captionlabel.your.note = तुमची नोट

journal.window.transcripts.photo.copy.descriptionlabel.generated.description = तयार केलेले वर्णन

journal.window.transcripts.photo.copy.label.photo = फोटो

journal.window.transcripts.photo.copy.noprocessing.thinking.isn.t.set.up.yet = विचारप्रक्रिया अजून सेट अप केलेली नाही, त्यामुळे या फोटोचे वर्णन झालेले नाही.

journal.window.transcripts.photo.copy.noprocessingaction.set.up.thinking = विचारप्रक्रिया सेट अप करा

journal.window.transcripts.photo.copy.pending = या फोटोचे अजून वर्णन झालेले नाही. आजचे फोटो प्रथम येतात, नंतर त्याआधीचे.

journal.window.transcripts.photo.copy.unavailable.this.photo.couldn.t.be.described = या फोटोचे वर्णन करता आले नाही. फोटो तुमच्या जर्नलमध्येच राहतो.

journal.window.transcripts.photo.copy.uploadfallback.no.date.in.photo.placed.at = फोटोमध्ये तारीख नाही · इंपोर्टच्या वेळेनुसार ठेवला

journal.window.transcripts.photo.copy.viewerlabel.photo.viewer = फोटो व्ह्यूअर

journal.window.transcripts.preview.unavailable = ही आठवण उघडता आली नाही. तिथे काय आहे ते पाहण्यासाठी तो दिवस तपासा.

journal.window.transcripts.raw.json.summary = मूळ { $json_label }, { $summary }

journal.window.transcripts.response.detail.day.not.found = दिवस सापडला नाही

journal.window.transcripts.response.detail.day.stream.and.segment.name.one = दिवस, स्ट्रीम आणि भाग एका भागाचे नाव देतात

journal.window.transcripts.response.detail.failed.to.create.analysis.marker.detail = विश्लेषण मार्कर तयार करता आला नाही:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.failed.to.start.analysis.detail = विश्लेषण सुरू करता आले नाही:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.file.not.found = फाइल सापडली नाही

journal.window.transcripts.response.detail.invalid.day.format = अवैध तारखेचे स्वरूप

journal.window.transcripts.response.detail.invalid.delete.body = हटवण्याच्या विनंतीचा मजकूर अवैध आहे

journal.window.transcripts.response.detail.invalid.month.format = अवैध महिन्याचे स्वरूप

journal.window.transcripts.response.detail.invalid.segment.in.the.set = या गटातील भाग अवैध आहे

journal.window.transcripts.response.detail.invalid.segment.key.format = अवैध भाग की स्वरूप

journal.window.transcripts.response.detail.invalid.segment.path = अवैध भाग पाथ

journal.window.transcripts.response.detail.invalid.stream.format = अवैध स्ट्रीम स्वरूप

journal.window.transcripts.response.detail.invalid.stretch.body = कालावधीच्या विनंतीचा मजकूर अवैध आहे

journal.window.transcripts.response.detail.modality.must.be.audio.screen.or = प्रकार { $slot1 } असला पाहिजे

journal.window.transcripts.response.detail.raw.media.is.no.longer.available = मूळ मीडिया आता उपलब्ध नाही

journal.window.transcripts.response.detail.saying.who.said.a.line.needs = ओळ कोणी बोलली ते सांगण्यासाठी मालकाची गरज असते

journal.window.transcripts.response.detail.segment.directory.not.found = भागाची डिरेक्टरी सापडली नाही

journal.window.transcripts.response.detail.segment.modality.is.already.analyzed = भागाच्या या प्रकाराचे विश्लेषण आधीच केले आहे

journal.window.transcripts.response.detail.segment.not.found = भाग सापडला नाही

journal.window.transcripts.response.detail.source.and.sentence.id.name.the = स्रोत आणि { $slot1 } ओळीचे नाव देतात

journal.window.transcripts.response.detail.speaker.is.kind.owner.kind.person = speaker हा { $slot1 }, { $slot2 } किंवा { $slot3 } असतो

journal.window.transcripts.response.detail.the.delete.task.stopped = हटवण्याचे काम थांबले

journal.window.transcripts.response.detail.the.preview.task.stopped = प्रीव्ह्यूचे काम थांबले

journal.window.transcripts.response.detail.the.stretch.holds.no.segment = या काळात कोणताही भाग नाही

journal.window.transcripts.response.detail.the.stretch.task.stopped = कालावधीचे काम थांबले

journal.window.transcripts.response.detail.unregistered.media.extension = नोंदणी नसलेले मीडिया एक्सटेंशन

journal.window.transcripts.response.detail.workout.not.found = वर्कआउट सापडले नाही

journal.window.transcripts.response.error.analysis.couldn.t.run.because.the = मूळ मीडिया आता उपलब्ध नसल्याने विश्लेषण चालवता आले नाही.

journal.window.transcripts.response.error.choose.days.or.less = 31 दिवस किंवा त्यापेक्षा कमी निवडा.

journal.window.transcripts.response.error.nothing.from.that.time.could.go = त्या वेळेतील काहीही ट्रॅशमध्ये जाऊ शकले नाही.

journal.window.transcripts.response.error.one.of.those.values.couldn.t = त्यांपैकी एक मूल्य वापरता आले नाही.

journal.window.transcripts.response.error.only.you.can.say.who.said = एखादी ओळ कोणी म्हटली हे फक्त तुम्हीच सांगू शकता.

journal.window.transcripts.response.error.reason.nothing.was.deleted = { $reason }. काहीही हटवले गेले नाही.

journal.window.transcripts.response.error.that.action.isn.t.available.in = सध्याच्या स्थितीत ती क्रिया उपलब्ध नाही.

journal.window.transcripts.response.error.that.day.couldn.t.be.used = तो दिवस वापरता आला नाही.

journal.window.transcripts.response.error.that.delete.couldn.t.be.read = हटवण्याची ती विनंती वाचता आली नाही, त्यामुळे काहीही हटवले गेले नाही.

journal.window.transcripts.response.error.that.file.couldn.t.be.read = ती फाइल वाचता आली नाही.

journal.window.transcripts.response.error.that.file.isn.t.available = ती फाइल उपलब्ध नाही.

journal.window.transcripts.response.error.that.month.couldn.t.be.used = तो महिना वापरता आला नाही.

journal.window.transcripts.response.error.that.path.couldn.t.be.used = तो पाथ वापरता आला नाही.

journal.window.transcripts.response.error.that.request.didn.t.finish = ती विनंती पूर्ण झाली नाही.

journal.window.transcripts.response.error.that.segment.or.stream.couldn.t = तो भाग किंवा स्ट्रीम वापरता आला नाही.

journal.window.transcripts.response.error.that.stretch.couldn.t.be.read = तो काळ वाचता आला नाही, त्यामुळे काहीही हटवले गेले नाही.

journal.window.transcripts.response.error.that.workout.isn.t.in.your = ते वर्कआउट तुमच्या जर्नलमध्ये नाही.

journal.window.transcripts.response.error.the.end.has.to.be.after = शेवट सुरुवातीनंतरच असला पाहिजे.

journal.window.transcripts.response.error.who.said.that.line.couldn.t = ती ओळ कोणी म्हटली ते सेव्ह करता आले नाही.

journal.window.transcripts.response.error.your.journal.couldn.t.finish.that = तुमच्या जर्नलला ते हटवणे पूर्ण करता आले नाही. तपासण्यासाठी पुन्हा लोड करा.

journal.window.transcripts.response.error.your.journal.couldn.t.move.that = तुमच्या जर्नलला ते ट्रॅशमध्ये हलवता आले नाही, त्यामुळे काहीही हटवले गेले नाही.

journal.window.transcripts.response.error.your.journal.couldn.t.move.that.variant2 = तुमच्या जर्नलला ते ट्रॅशमध्ये हलवता आले नाही.

journal.window.transcripts.response.error.your.journal.couldn.t.read.what = त्या हटवण्याने काय काढून टाकले जाईल हे तुमच्या जर्नलला वाचता आले नाही.

journal.window.transcripts.response.set.member.failed = तुमच्या जर्नलला ते ट्रॅशमध्ये हलवता आले नाही.

journal.window.transcripts.response.set.member.held = { $reason }.

journal.window.transcripts.response.set.member.missing = तो भाग तुमच्या जर्नलमध्ये नाही.

journal.window.transcripts.screenshot.copy.j1.screenshot = स्क्रीनशॉट

journal.window.transcripts.screenshot.copy.j3.the.text.in.this.screenshot.isn = या स्क्रीनशॉटमधील मजकूर अजून शोधण्याजोगा नाही. आजचे स्क्रीनशॉट प्रथम येतात, नंतर त्याआधीचे.

journal.window.transcripts.screenshot.copy.j4.screenshots = स्क्रीनशॉट

journal.window.transcripts.screenshot.copy.j5.screenshot = स्क्रीनशॉट

journal.window.transcripts.screenshot.copy.j6.action.set.up.thinking = विचारप्रक्रिया सेट अप करा

journal.window.transcripts.screenshot.copy.j6.thinking.isn.t.set.up.yet = विचारप्रक्रिया अजून सेट अप केलेली नाही, त्यामुळे या स्क्रीनशॉटमधील मजकूर शोधण्याजोगा करता येत नाही.

journal.window.transcripts.screenshot.copy.j7.the.text.in.this.screenshot.couldn = या स्क्रीनशॉटमधील मजकूर शोधण्याजोगा करता आला नाही. स्क्रीनशॉट तुमच्या जर्नलमध्येच राहतो.

journal.window.transcripts.section.heading.body.context = शरीराविषयीचा संदर्भ

journal.window.transcripts.section.heading.location = स्थान

journal.window.transcripts.section.heading.transcripts = ट्रान्सक्रिप्ट

journal.window.transcripts.segment.range.entries = { $entries_quantity ->
        [one] { $range } · { $entries } आयटम
       *[other] { $range } · { $entries } आयटम
    }

journal.window.transcripts.show.everything = सर्व काही

journal.window.transcripts.show.label = दाखवा

journal.window.transcripts.show.left.out = { $conversations_quantity ->
        [one] { $conversations } संभाषण फक्त { $everything_start }सर्व काही{ $everything_end } मध्ये दिसते: ते बोललेले होते की लिहिलेले हे तुमच्या जर्नलला सांगता येत नाही.
       *[other] { $conversations } संभाषणे फक्त { $everything_start }सर्व काही{ $everything_end } मध्ये दिसतात: ती बोललेली होती की लिहिलेली हे तुमच्या जर्नलला सांगता येत नाही.
    }

journal.window.transcripts.show.messages = मेसेज

journal.window.transcripts.show.transcripts = ट्रान्सक्रिप्ट

journal.window.transcripts.signals.calendar.hidden.count = { $quantity ->
    [one] या संक्षिप्त व्ह्यूमध्ये आणखी { $count } डुप्लिकेट काढलेला कॅलेंडर इव्हेंट लपवला आहे
   *[other] या संक्षिप्त व्ह्यूमध्ये आणखी { $count } डुप्लिकेट काढलेले कॅलेंडर इव्हेंट लपवले आहेत
}

journal.window.transcripts.signals.calendar.repeated = { $visits_quantity ->
        [one] { $range } · { $visits } वेळा आढळले
       *[other] { $range } · { $visits } वेळा आढळले
    }

journal.window.transcripts.signals.no = नाही

journal.window.transcripts.signals.row.accuracy = अचूकता

journal.window.transcripts.signals.row.button = बटण

journal.window.transcripts.signals.row.camera = कॅमेरा

journal.window.transcripts.signals.row.camera.resolution = कॅमेरा रिझोल्यूशन

journal.window.transcripts.signals.row.charging = चार्जिंग

journal.window.transcripts.signals.row.latest = नवीनतम

journal.window.transcripts.signals.row.latitude = अक्षांश

journal.window.transcripts.signals.row.level = पातळी

journal.window.transcripts.signals.row.longitude = रेखांश

journal.window.transcripts.signals.row.microphone = मायक्रोफोन

journal.window.transcripts.signals.row.raw.rows = मूळ ओळी

journal.window.transcripts.signals.row.speaker = स्पीकर

journal.window.transcripts.signals.row.unique.events = स्वतंत्र इव्हेंट

journal.window.transcripts.signals.row.updates = अपडेट

journal.window.transcripts.signals.row.video.recording = व्हिडिओ रेकॉर्डिंग

journal.window.transcripts.signals.row.wifi = Wi-Fi

journal.window.transcripts.signals.section.calendar.snapshot = कॅलेंडर स्नॅपशॉट

journal.window.transcripts.signals.section.device.capabilities = डिव्हाइसच्या क्षमता

journal.window.transcripts.signals.section.glasses.battery = चष्म्याची बॅटरी

journal.window.transcripts.signals.section.location = स्थान

journal.window.transcripts.signals.yes = होय

journal.window.transcripts.social.alt.none = पर्यायी मजकूर दिलेला नाही

journal.window.transcripts.social.alt.prefix = पर्यायी मजकूर: { $alt }

journal.window.transcripts.social.article.meta.only = सार्वजनिक नोंदीत लेखाचे फक्त शीर्षक आणि तपशील होते. पूर्ण मजकूर दिलेला नव्हता.

journal.window.transcripts.social.article.rich.unsupported = या लेखाचा मजकूर अशा स्वरूपात आहे जो तुमचे जर्नल अजून वाचू शकत नाही; फक्त त्याचे शीर्षक आणि तपशील जर्नलमध्ये आणले गेले.

journal.window.transcripts.social.att.missing = खात्याच्या होस्टवरून संलग्नक उपलब्ध नाही

journal.window.transcripts.social.att.pending = संलग्नक अजून येत आहे

journal.window.transcripts.social.att.unsupported = संलग्नकाच्या या प्रकाराला सपोर्ट नाही

journal.window.transcripts.social.cw.hide = लपवा

journal.window.transcripts.social.cw.note = मजकुराची सूचना: { $labels }

journal.window.transcripts.social.cw.show = दाखवा

journal.window.transcripts.social.edited = अपडेट केले { $when }

journal.window.transcripts.social.filter.all = सर्व

journal.window.transcripts.social.filter.label = Bluesky आणि Atmosphere

journal.window.transcripts.social.filter.reactions = प्रतिक्रिया

journal.window.transcripts.social.filter.writing = फक्त लेखन

journal.window.transcripts.social.kind.article = Standard.site लेख

journal.window.transcripts.social.kind.like = लाइक केले

journal.window.transcripts.social.kind.post = Bluesky पोस्ट

journal.window.transcripts.social.kind.quote = Bluesky कोट

journal.window.transcripts.social.kind.reply = Bluesky उत्तर

journal.window.transcripts.social.kind.repost = रीपोस्ट केले

journal.window.transcripts.social.kind.whitewind.article = WhiteWind लेख

journal.window.transcripts.social.liked.by = { $account } यांनी लाइक केले

journal.window.transcripts.social.no.text = पोस्टचा मजकूर नाही

journal.window.transcripts.social.open.article = मूळ लेख उघडा

journal.window.transcripts.social.open.bluesky = Bluesky वर उघडा

journal.window.transcripts.social.open.current = सध्याची पोस्ट उघडा

journal.window.transcripts.social.open.local = तुमच्या जर्नलमध्ये पहा

journal.window.transcripts.social.open.original = मूळ पोस्ट उघडा

journal.window.transcripts.social.open.parent = मूळ पोस्ट Bluesky वर उघडा

journal.window.transcripts.social.originally.by = मूळ लेखक: { $author }

journal.window.transcripts.social.parent.missing = तुमच्या जर्नलमध्ये नसलेल्या पोस्टला उत्तर देत आहे

journal.window.transcripts.social.published.by = प्रकाशक: { $account }

journal.window.transcripts.social.removed.upstream = मूळ पोस्ट नंतर तुमच्या खात्यातून काढून टाकली गेली; तुमच्या जर्नलने ही कॉपी ठेवली आहे.

journal.window.transcripts.social.reposted.by = { $account } यांनी रीपोस्ट केले

journal.window.transcripts.social.row.like = तुम्ही एक पोस्ट लाइक केली

journal.window.transcripts.social.row.like.author = तुम्ही { $author } यांची पोस्ट लाइक केली

journal.window.transcripts.social.row.repost = तुम्ही एक पोस्ट रीपोस्ट केली

journal.window.transcripts.social.row.repost.author = तुम्ही { $author } यांची पोस्ट रीपोस्ट केली

journal.window.transcripts.social.target.newer = या पोस्टची नवीन आवृत्ती तुमच्या जर्नलमध्ये आहे; इथे उल्लेख असलेली मूळ आवृत्ती उपलब्ध नाही.

journal.window.transcripts.social.target.redacted = उल्लेख केलेली पोस्ट या व्ह्यूमध्ये समाविष्ट नाही.

journal.window.transcripts.social.target.unavailable = उल्लेख केलेली पोस्ट तुमच्या जर्नलमध्ये नाही.

journal.window.transcripts.social.thread.heading = थ्रेड (तुमच्या जर्नलमधील { $count } पोस्ट)

journal.window.transcripts.social.trash.note = Bluesky वर किंवा तुमच्या खात्यात काहीही बदलत नाही. काढून टाकलेले आयटम नंतरच्या सिंकमध्ये परत येत नाहीत, मिटवल्यानंतरही नाहीत.

journal.window.transcripts.social.unliked.upstream = नंतर Bluesky वरून लाइक काढले गेले; तुमच्या जर्नलने ही नोंद ठेवली आहे.

journal.window.transcripts.social.unreposted.upstream = नंतर Bluesky वरून रीपोस्ट काढून टाकली गेली; तुमच्या जर्नलने ही नोंद ठेवली आहे.

journal.window.transcripts.social.written.by = लेखक: { $byline }

journal.window.transcripts.speaker.chip.maybe.name = कदाचित { $speaker_name }?

journal.window.transcripts.speaker.chip.maybe.owner = कदाचित तुम्ही?

journal.window.transcripts.speaker.chip.probable.name = बहुधा { $speaker_name }

journal.window.transcripts.speaker.chip.probable.owner = बहुधा तुम्ही

journal.window.transcripts.speaker.chip.voice.number = आवाज { $voice_number }

journal.window.transcripts.speaker.copy.action.unavailable = वक्ता बदलणे उपलब्ध नाही

journal.window.transcripts.speaker.copy.already.correct = आधीच सेट आहे

journal.window.transcripts.speaker.copy.assign.label = वक्ता जोडा

journal.window.transcripts.speaker.copy.change.label = वक्ता बदला

journal.window.transcripts.speaker.copy.confidence.high = जास्त खात्री

journal.window.transcripts.speaker.copy.confidence.unknown = खात्रीची पातळी उपलब्ध नाही

journal.window.transcripts.speaker.copy.correct.busy = वक्त्यांच्या फाइल व्यस्त आहेत

journal.window.transcripts.speaker.copy.correct.retry = वक्ता बदलण्याचा पुन्हा प्रयत्न करा

journal.window.transcripts.speaker.copy.hedge.maybe = कदाचित { $slot1 }?

journal.window.transcripts.speaker.copy.hedge.probable = बहुधा { $slot1 }

journal.window.transcripts.speaker.copy.line.changed = ही ओळ दाखवल्यानंतर बदलली आहे. ती आता जशी आहे तशी पाहण्यासाठी पुन्हा लोड करा.

journal.window.transcripts.speaker.copy.line.only = फक्त ही ओळ

journal.window.transcripts.speaker.copy.line.only.body = तुमचे उत्तर या ओळीसाठी आहे, तिच्या आवाजासाठी नाही. तुमच्या जर्नलला आवाज शिकवण्यासाठी किंवा ओळखीचे आवाज व्यवस्थित करण्यासाठी { $slot1 } या पेजवर जा.

journal.window.transcripts.speaker.copy.line.only.link = वक्ते

journal.window.transcripts.speaker.copy.line.owner = तुम्ही कोणती व्यक्ती आहात हे तुमच्या जर्नलला अजून माहीत नाही, त्यामुळे ओळी तुमच्या असल्याची खूण करता येत नाही.

journal.window.transcripts.speaker.copy.line.person = ती व्यक्ती निवडता येत नाही. दुसरी कोणतीतरी व्यक्ती किंवा तुमच्या ओळखीची नसलेली व्यक्ती निवडा.

journal.window.transcripts.speaker.copy.line.refused = ते उत्तर सेव्ह करता आले नाही

journal.window.transcripts.speaker.copy.line.source = या ओळीसाठी ती कोणी म्हटली याचे उत्तर घेता येत नाही

journal.window.transcripts.speaker.copy.line.unreadable = इथे कोण बोलले याबद्दलची तुमची आधीची उत्तरे वाचता येत नाहीत, त्यामुळे हे सेव्ह केले गेले नाही

journal.window.transcripts.speaker.copy.margin.acoustic = आवाजाशी जवळची जुळणी

journal.window.transcripts.speaker.copy.margin.owner = तुमच्या आवाजाशी जवळची जुळणी

journal.window.transcripts.speaker.copy.no.embedding = आवाजाचा नमुना उपलब्ध नाही

journal.window.transcripts.speaker.copy.owner.identity.required = स्वतःला टॅग करण्यापूर्वी तुमची ओळख सेट करा

journal.window.transcripts.speaker.copy.owner.name = तुम्ही

journal.window.transcripts.speaker.copy.owner.set = तुमचे उत्तर

journal.window.transcripts.speaker.copy.owner.too.close = तो आवाज तुमच्या आवाजाच्या खूप जवळचा आहे, त्यामुळे तिथे सेव्ह करता येत नाही

journal.window.transcripts.speaker.copy.owner.unknown.chip = तुमच्या ओळखीचे नसलेले कोणीतरी

journal.window.transcripts.speaker.copy.picker.empty = तुमच्या जर्नलमध्ये अजून कोणतीही व्यक्ती नाही

journal.window.transcripts.speaker.copy.picker.guess = तुमच्या जर्नलच्या अंदाजावर परत जा

journal.window.transcripts.speaker.copy.picker.no.results = जुळणारी व्यक्ती नाही

journal.window.transcripts.speaker.copy.picker.owner = मी

journal.window.transcripts.speaker.copy.picker.search.placeholder = व्यक्ती शोधा

journal.window.transcripts.speaker.copy.picker.title = वक्ता निवडा

journal.window.transcripts.speaker.copy.picker.unknown = माझ्या ओळखीची नसलेली व्यक्ती

journal.window.transcripts.speaker.copy.propagation.dismiss = डिसमिस करा

journal.window.transcripts.speaker.copy.someone.else = हा आवाज शिकवा…

journal.window.transcripts.speaker.copy.unknown.chip = अज्ञात आवाज

journal.window.transcripts.speaker.copy.voice.assistive = हा नंबर जिथे दिसेल तिथे एकच नाव न दिलेला आवाज

journal.window.transcripts.speaker.copy.voice.chip = आवाज { $slot1 }

journal.window.transcripts.speaker.copy.voice.named.assistive = तुम्ही नाव दिलेल्या आवाजाशी जुळतो

journal.window.transcripts.speaker.copy.voice.named.count = { $slot1 } वाक्यांमध्ये आता हे नाव दिसते

journal.window.transcripts.speaker.copy.voice.named.one = 1 वाक्यात आता हे नाव दिसते

journal.window.transcripts.speaker.copy.voice.scope = हा आवाज जिथे दिसेल तिथे सर्वत्र

journal.window.transcripts.speaker.copy.voice.scope.note = पूर्ववत करता येत नाही

journal.window.transcripts.speaker.line.only.help = तुमचे उत्तर या ओळीसाठी आहे, तिच्या आवाजासाठी नाही. तुमच्या जर्नलला आवाज शिकवण्यासाठी किंवा ओळखीचे आवाज व्यवस्थित करण्यासाठी { $link_start }वक्ते{ $link_end } या पेजवर जा.

journal.window.transcripts.speaker.named.sentences = { $sentences_quantity ->
        [one] 1 वाक्यात आता हे नाव दिसते
       *[other] { $sentences } वाक्यांमध्ये आता हे नाव दिसते
    }

journal.window.transcripts.speaker.offer.action.counted = सर्व { $count } ओळींना "{ $person_name }" नाव द्या

journal.window.transcripts.speaker.offer.action.one = याला "{ $person_name }" नाव द्या

journal.window.transcripts.speaker.offer.action.uncounted = जुळणाऱ्या ओळींना "{ $person_name }" नाव द्या

journal.window.transcripts.speaker.offer.body.many.lines = { $recordings_quantity ->
        [one] या रेकॉर्डिंगमधील आणखी { $lines_count } नाव न दिलेल्या ओळी या आवाजासारख्या वाटतात. सर्वांना नाव दिल्यानंतर ते पूर्ववत करता येत नाही आणि पुढील रेकॉर्डिंगसाठी हा आवाज सेव्ह केला जातो.
       *[other] { $recordings_count } रेकॉर्डिंगमधील आणखी { $lines_count } नाव न दिलेल्या ओळी या आवाजासारख्या वाटतात. सर्वांना नाव दिल्यानंतर ते पूर्ववत करता येत नाही आणि पुढील रेकॉर्डिंगसाठी हा आवाज सेव्ह केला जातो.
    }

journal.window.transcripts.speaker.offer.body.one.line = आणखी 1 नाव न दिलेली ओळ या आवाजासारखी वाटते. तिला नाव दिल्यानंतर ते पूर्ववत करता येत नाही आणि पुढील रेकॉर्डिंगसाठी हा आवाज सेव्ह केला जातो.

journal.window.transcripts.speaker.offer.body.uncounted = तुमच्या जर्नलमधील इतर नाव न दिलेल्या ओळी या आवाजासारख्या वाटतात. सर्वांना नाव दिल्यानंतर ते पूर्ववत करता येत नाही आणि पुढील रेकॉर्डिंगसाठी हा आवाज सेव्ह केला जातो.

journal.window.transcripts.speaker.offer.dismiss = फक्त ही ओळ

journal.window.transcripts.speaker.offer.fold.body = आजच्या आणि मागील 7 दिवसांच्या ॲक्टिव्हिटींचे वर्णन यानुसार अपडेट होते; जुने वर्णन जसेच्या तसे राहते.

journal.window.transcripts.speaker.offer.fold.summary = ॲक्टिव्हिटीच्या वर्णनाचे काय होते

journal.window.transcripts.speaker.offer.title = या ओळीला "{ $person_name }" लेबल दिले

journal.window.transcripts.speaker.voice.named.receipt = { $quantity ->
        [one] 1 ओळीला "{ $person_name }" नाव दिले आणि हा आवाज सेव्ह केला. मागील 7 दिवसांतील कोणत्याही ॲक्टिव्हिटी अपडेट होत आहेत.
       *[other] { $count } ओळींना "{ $person_name }" नाव दिले आणि हा आवाज सेव्ह केला. मागील 7 दिवसांतील कोणत्याही ॲक्टिव्हिटी अपडेट होत आहेत.
    }

journal.window.transcripts.speaker.voice.only.action.counted = { $quantity ->
        [one] 1 ओळीला नाव द्या
       *[other] { $count } ओळींना नाव द्या
    }

journal.window.transcripts.speaker.voice.only.action.uncounted = जुळणाऱ्या ओळींना नाव द्या

journal.window.transcripts.speaker.voice.only.body.counted = { $recordings_quantity ->
        [one] हे पूर्ववत करता येत नाही. यामुळे { $lines_count } नाव न दिलेल्या ओळींना "{ $person_name }" लेबल दिले जाते आणि पुढील रेकॉर्डिंगसाठी हा आवाज सेव्ह केला जातो.
       *[other] हे पूर्ववत करता येत नाही. यामुळे { $recordings_count } रेकॉर्डिंगमधील { $lines_count } नाव न दिलेल्या ओळींना "{ $person_name }" लेबल दिले जाते आणि पुढील रेकॉर्डिंगसाठी हा आवाज सेव्ह केला जातो.
    }

journal.window.transcripts.speaker.voice.only.body.one.line = हे पूर्ववत करता येत नाही. यामुळे 1 नाव न दिलेल्या ओळीला "{ $person_name }" लेबल दिले जाते आणि पुढील रेकॉर्डिंगसाठी हा आवाज सेव्ह केला जातो.

journal.window.transcripts.speaker.voice.only.body.uncounted = हे पूर्ववत करता येत नाही. यामुळे या आवाजाशी जुळणाऱ्या नाव न दिलेल्या ओळींना "{ $person_name }" लेबल दिले जाते आणि पुढील रेकॉर्डिंगसाठी हा आवाज सेव्ह केला जातो.

journal.window.transcripts.speaker.voice.only.cancel = रद्द करा

journal.window.transcripts.speaker.voice.only.title.counted = { $quantity ->
        [one] 1 जुळणाऱ्या ओळीला "{ $person_name }" नाव द्यायचे का?
       *[other] सर्व { $count } जुळणाऱ्या ओळींना "{ $person_name }" नाव द्यायचे का?
    }

journal.window.transcripts.speaker.voice.only.title.uncounted = जुळणाऱ्या ओळींना "{ $person_name }" नाव द्यायचे का?

journal.window.transcripts.speaker.warning.ambiguous = या भागासाठी वक्त्याच्या लेबलचा स्रोत संदिग्ध आहे

journal.window.transcripts.speaker.warning.unavailable = या भागासाठी वक्त्यांची लेबले उपलब्ध नाहीत

journal.window.transcripts.speaker.warning.unreadable = कोण बोलले याबद्दलची तुमची उत्तरे वाचता येत नाहीत, त्यामुळे या भागात कोणालाही नाव दिलेले नाही

journal.window.transcripts.speech.bound.language = बोललेली भाषा: { $language }

journal.window.transcripts.speech.origin.override = या रेकॉर्डिंगसाठी बदलली

journal.window.transcripts.speech.provenance.hindi.script.note = { $language } बोलण्यातील इंग्रजी शब्द उच्चारानुसार देवनागरी लिपीत दिसतात.

journal.window.transcripts.speech.provenance.language = बोललेली भाषा: { $language }

journal.window.transcripts.speech.provenance.summary = ट्रान्सक्रिप्शन तपशील

journal.window.transcripts.speech.provenance.timing.segment = प्लेबॅक या रेकॉर्डिंगच्या सुरुवातीला जातो.

journal.window.transcripts.speech.provenance.timing.token.starts = प्लेबॅक प्रत्येक बोललेल्या विधानाच्या सुरुवातीला जातो.

journal.window.transcripts.speech.provenance.timing.word.bounds = प्लेबॅक प्रत्येक बोललेल्या विधानावर जातो, आणि प्रत्येक शब्दाची वेळ सेव्ह केलेली असते.

journal.window.transcripts.speech.retarget.cancel = { $current_language } ठेवा

journal.window.transcripts.speech.retarget.error.already.analyzed = तुमचा बदल येण्यापूर्वीच या रेकॉर्डिंगचे ट्रान्सक्रिप्शन पूर्ण झाले, त्यामुळे त्याचा ट्रान्सक्रिप्ट जसा होता तसाच राहिला.

journal.window.transcripts.speech.retarget.error.changed = तुम्ही संपादित करत असताना हे रेकॉर्डिंग बदलले. ताज्या स्थितीसह रिफ्रेश केले.

journal.window.transcripts.speech.retarget.error.missing.original = मूळ ऑडिओ आता उपलब्ध नाही, त्यामुळे हे रेकॉर्डिंग अपडेट करता येत नाही.

journal.window.transcripts.speech.retarget.error.refresh.failed = या रेकॉर्डिंगची ताजी स्थिती रिफ्रेश करता आली नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.transcripts.speech.retarget.lane.confidential = ऑडिओ ट्रान्सक्रिप्शन गोपनीय प्रोसेसिंगवर सेट आहे. मूळ ऑडिओ उपलब्ध आहे.

journal.window.transcripts.speech.retarget.lane.disabled = मूळ ऑडिओ उपलब्ध आहे. स्पीच ट्रान्सक्रिप्शन आत्ता चालू नाही, त्यामुळे ते सुरू होईपर्यंत हे रेकॉर्डिंग प्रतीक्षेत राहील.

journal.window.transcripts.speech.retarget.lane.local = ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर सेट आहे. मूळ ऑडिओ उपलब्ध आहे.

journal.window.transcripts.speech.retarget.language.label = या रेकॉर्डिंगसाठी भाषा

journal.window.transcripts.speech.retarget.saved = हे रेकॉर्डिंग { $language } भाषेवर अपडेट केले. तुमच्या जर्नलचा डीफॉल्ट बदललेला नाही.

journal.window.transcripts.speech.retarget.scope = फक्त हे रेकॉर्डिंग बदलते. तुमच्या जर्नलचा डीफॉल्ट { $default_language } राहतो.

journal.window.transcripts.speech.retarget.scope.generic = फक्त हे रेकॉर्डिंग बदलते. तुमच्या जर्नलचा डीफॉल्ट बदललेला नाही.

journal.window.transcripts.speech.retarget.size.note.model.only = { $language } भाषा अजून इंस्टॉल नसेल आणि { $language } भाषेसाठी आपोआप डाउनलोडला परवानगी असेल, तर तुमच्या जर्नलचा कॉम्प्युटर सुमारे { $model_size } आकाराच्या मॉडेल फाइल आणि लोकल स्पीच हेल्पर डाउनलोड करतो.

journal.window.transcripts.speech.retarget.size.note.total = { $language } भाषा अजून इंस्टॉल नसेल आणि { $language } भाषेसाठी आपोआप डाउनलोडला परवानगी असेल, तर तुमच्या जर्नलचा कॉम्प्युटर सुमारे { $total_size } आकाराच्या स्पीच फाइल डाउनलोड करतो.

journal.window.transcripts.speech.retarget.size.note.zero.extra = { $language } तुमच्या जर्नलच्या कॉम्प्युटरवर आधीच असलेल्या स्पीच फाइल वापरते; कोणतेही अतिरिक्त डाउनलोड नाही.

journal.window.transcripts.speech.retarget.source.label = ऑडिओ स्रोत

journal.window.transcripts.speech.retarget.submit = या रेकॉर्डिंगसाठी { $language } वापरा

journal.window.transcripts.speech.retarget.trigger = या रेकॉर्डिंगची भाषा बदला

journal.window.transcripts.speech.wait.downloading.body = तुमच्या जर्नलचा कॉम्प्युटर { $language } स्पीच फाइल डाउनलोड करत आहे ({ $total } पैकी { $received }). तुमचे रेकॉर्डिंग वर ऐकता येते आणि तयार झाल्यावर आपोआप ट्रान्सक्राइब होईल.

journal.window.transcripts.speech.wait.downloading.heading = { $language } स्पीच फाइलची प्रतीक्षा

journal.window.transcripts.speech.wait.downloading.preparing = तुमच्या जर्नलचा कॉम्प्युटर { $language } स्पीच फाइल तयार करत आहे. तुमचे रेकॉर्डिंग वर ऐकता येते आणि तयार झाल्यावर आपोआप ट्रान्सक्राइब होईल.

journal.window.transcripts.speech.wait.downloading.received.only = तुमच्या जर्नलचा कॉम्प्युटर { $language } स्पीच फाइल डाउनलोड करत आहे ({ $received } डाउनलोड झाले). तुमचे रेकॉर्डिंग वर ऐकता येते आणि तयार झाल्यावर आपोआप ट्रान्सक्राइब होईल.

journal.window.transcripts.speech.wait.failed.body = तुमच्या जर्नलच्या कॉम्प्युटरवर कशामुळे तरी { $language } सेटअप थांबला. पुन्हा प्रयत्न करण्यासाठी ट्रान्सक्रिप्शन सेटिंग्ज उघडा.

journal.window.transcripts.speech.wait.failed.heading = { $language } स्पीच फाइल तयार करता आल्या नाहीत

journal.window.transcripts.speech.wait.hosted.unavailable.body.can.local = हे रेकॉर्डिंग तुमच्या जर्नलमध्येच राहते आणि बाहेर पाठवले जात नाही. तुमच्या जर्नलच्या कॉम्प्युटरवर { $language } ट्रान्सक्राइब करण्यासाठी विचारप्रक्रिया व्ह्यूमधील "सेवेवर ऑडिओ ट्रान्सक्राइब करा" बंद करा.

journal.window.transcripts.speech.wait.hosted.unavailable.body.no.local = गोपनीय प्रोसेसिंग { $language } ट्रान्सक्राइब करू शकत नाही, त्यामुळे हे रेकॉर्डिंग तुमच्या जर्नलमध्येच राहते आणि बाहेर पाठवले जात नाही.

journal.window.transcripts.speech.wait.hosted.unavailable.heading = गोपनीय प्रोसेसिंग { $language } ट्रान्सक्राइब करत नाही

journal.window.transcripts.speech.wait.lane.disabled.body = हे रेकॉर्डिंग तुमच्या जर्नलमध्येच राहते. ऑडिओ कसा ट्रान्सक्राइब केला जातो हे निवडण्यासाठी ट्रान्सक्रिप्शन सेटिंग्ज किंवा विचारप्रक्रिया तपासा.

journal.window.transcripts.speech.wait.lane.disabled.heading = स्पीच ट्रान्सक्रिप्शन चालू नाही

journal.window.transcripts.speech.wait.low.disk.body = { $language } स्पीच फाइल इंस्टॉल करण्यासाठी सुमारे { $required } मोकळी जागा हवी (आत्ता { $free } मोकळी आहे). त्या कॉम्प्युटरवर जागा मोकळी करा, मग ट्रान्सक्रिप्शन सेटिंग्जमध्ये पुन्हा प्रयत्न करा.

journal.window.transcripts.speech.wait.low.disk.heading = तुमच्या जर्नलच्या कॉम्प्युटरवर पुरेशी जागा नाही

journal.window.transcripts.speech.wait.manual.body = या जर्नलसाठी आपोआप स्पीच पॅक डाउनलोड बंद आहेत. हे रेकॉर्डिंग ट्रान्सक्राइब करण्यासाठी ट्रान्सक्रिप्शन सेटिंग्जमध्ये { $language } इंस्टॉल करा.

journal.window.transcripts.speech.wait.manual.heading = { $language } स्पीच फाइलची प्रतीक्षा

journal.window.transcripts.speech.wait.metered.body = तुमच्या जर्नलचा कॉम्प्युटर मीटर केलेल्या कनेक्शनवर आहे, त्यामुळे { $language } डाउनलोड पॉज केले आहे. ते मीटर न केलेल्या नेटवर्कवर सुरू होईल, किंवा तुम्ही ते ट्रान्सक्रिप्शन सेटिंग्जमध्ये सुरू करू शकता.

journal.window.transcripts.speech.wait.metered.heading = मीटर न केलेल्या कनेक्शनची प्रतीक्षा

journal.window.transcripts.speech.wait.missing.original.purged = तुमच्या जर्नलमध्ये मूळ ऑडिओ उपलब्ध नाही, त्यामुळे हे रेकॉर्डिंग ट्रान्सक्राइब करता येत नाही.

journal.window.transcripts.speech.wait.missing.original.purged.heading = मूळ ऑडिओ उपलब्ध नाही

journal.window.transcripts.speech.wait.missing.original.trash = या रेकॉर्डिंगचा मूळ ऑडिओ ट्रॅशमध्ये आहे. ट्रान्सक्राइब करण्यापूर्वी तो ट्रॅशमधून रिकव्हर करा.

journal.window.transcripts.speech.wait.missing.original.trash.heading = मूळ ऑडिओ ट्रॅशमध्ये आहे

journal.window.transcripts.speech.wait.not.offered.yet.body = हे ऑडिओ रेकॉर्डिंग तुमच्या जर्नलमध्येच राहते. प्रतीक्षेत असताना, ते ट्रान्सक्राइब होण्यासाठी बाहेर पाठवले जात नाही. { $language } ट्रान्सक्रिप्शन तुमच्या जर्नलसाठी तयार झाल्यावर, ते आपोआप ट्रान्सक्राइब होईल. यात दुसरी भाषा बोलली गेली असेल, तर ती खाली निवडा.

journal.window.transcripts.speech.wait.not.offered.yet.heading = { $language } ट्रान्सक्रिप्शनची प्रतीक्षा

journal.window.transcripts.speech.wait.offline.body = तुमच्या जर्नलच्या कॉम्प्युटरचा updates.solstone.app शी संपर्क होऊ शकला नाही, त्यामुळे { $language } डाउनलोड पॉज केले आहे (सेव्ह केलेले: { $saved }). ते आपोआप पुन्हा प्रयत्न करेल.

journal.window.transcripts.speech.wait.offline.body.zero.saved = तुमच्या जर्नलच्या कॉम्प्युटरचा updates.solstone.app शी संपर्क होऊ शकला नाही, त्यामुळे { $language } डाउनलोड पॉज केले आहे. ते आपोआप पुन्हा प्रयत्न करेल.

journal.window.transcripts.speech.wait.offline.heading = { $language } डाउनलोड पुन्हा प्रयत्न करण्याच्या प्रतीक्षेत

journal.window.transcripts.speech.wait.suppressed.body = या जर्नलसाठी { $language } भाषा काढून टाकली किंवा रद्द केली होती. हे रेकॉर्डिंग ट्रान्सक्राइब करण्यासाठी ट्रान्सक्रिप्शन सेटिंग्जमध्ये ती इंस्टॉल करा, किंवा या रेकॉर्डिंगसाठी खाली दुसरी भाषा निवडा.

journal.window.transcripts.speech.wait.suppressed.heading = या जर्नलसाठी { $language } स्पीच फाइल बंद आहेत

journal.window.transcripts.speech.wait.target.unsupported.body = हे रेकॉर्डिंग तुमच्या जर्नलमध्येच राहते. तुम्ही या रेकॉर्डिंगसाठी खाली दुसरी भाषा निवडू शकता किंवा तुमचे जर्नल सपोर्ट असलेल्या कॉम्प्युटरवर हलवू शकता.

journal.window.transcripts.speech.wait.target.unsupported.heading = तुमच्या जर्नलचा कॉम्प्युटर { $language } लोकल पद्धतीने ट्रान्सक्राइब करू शकत नाही

journal.window.transcripts.speech.wait.unknown.body = { $language } भाषेची लोकल स्थिती आत्ता तुमच्या जर्नलच्या कॉम्प्युटरवर वाचता आली नाही. स्थिती तपासता येईपर्यंत हे रेकॉर्डिंग तुमच्या जर्नलमध्येच राहते.

journal.window.transcripts.speech.wait.unknown.heading = { $language } स्पीच फाइल तपासता आल्या नाहीत

journal.window.transcripts.speech.wait.unsupported.language.body = हे रेकॉर्डिंग तुमच्या जर्नलमध्येच राहते आणि बाहेर पाठवले जात नाही. तुम्ही या रेकॉर्डिंगसाठी खाली दुसरी भाषा निवडू शकता.

journal.window.transcripts.speech.wait.unsupported.language.heading = { $language } ट्रान्सक्रिप्शन उपलब्ध नाही

journal.window.transcripts.speech.wait.verifying.body = हे रेकॉर्डिंग ट्रान्सक्राइब करण्यापूर्वी तुमच्या जर्नलचा कॉम्प्युटर डाउनलोडची पडताळणी करत आहे.

journal.window.transcripts.speech.wait.verifying.heading = { $language } स्पीच फाइल तपासत आहे

journal.window.transcripts.state.action.move.to.trash = भाग ट्रॅशमध्ये हलवा

journal.window.transcripts.state.action.open.backup = बॅकअपची स्थिती उघडा

journal.window.transcripts.state.empty.image.desc = तुमच्या जर्नलने हा फोटो तपासला आणि जोडण्यासाठी कोणतेही तपशील आढळले नाहीत.

journal.window.transcripts.state.empty.no.audio.desc = या ऑडिओ फाइलमध्ये वाजवण्याजोगा आवाज नाही, त्यामुळे पुन्हा प्रयत्न करून काही होणार नाही.

journal.window.transcripts.state.empty.no.frames.desc = या स्क्रीन मीडियामध्ये वाचता येणाऱ्या फ्रेम नाहीत, त्यामुळे पुन्हा प्रयत्न करून काही होणार नाही.

journal.window.transcripts.state.empty.no.speech.desc = तुमच्या जर्नलने हे रेकॉर्डिंग तपासले आणि बोललेले शब्द आढळले नाहीत.

journal.window.transcripts.state.empty.other.desc = तुमच्या जर्नलने हा भाग तपासला आणि जोडण्यासारखे काही आढळले नाही.

journal.window.transcripts.state.empty.screen.desc = तुमच्या जर्नलने हा स्क्रीन मीडिया तपासला आणि वर्णन करण्यासारखे काही आढळले नाही.

journal.window.transcripts.state.failed.final.audio.desc = ऑडिओ फाइल खराब झाली आहे, त्यामुळे पुन्हा प्रयत्न करून काही होणार नाही.

journal.window.transcripts.state.failed.final.audio.part = या रेकॉर्डिंगमधील ऑडिओचा काही भाग शब्दांत बदलता आला नाही. तुमचे जर्नल पुन्हा प्रयत्न करणार नाही.

journal.window.transcripts.state.failed.final.exhausted.desc = वारंवार प्रयत्न करूनही हा भाग प्रोसेस करता आला नाही.

journal.window.transcripts.state.failed.final.no.audio.stream.desc = या फाइलमध्ये ऑडिओ ट्रॅक नाही, त्यामुळे पुन्हा प्रयत्न करून काही होणार नाही.

journal.window.transcripts.state.failed.final.other.desc = ही फाइल खराब झाली आहे, त्यामुळे पुन्हा प्रयत्न करून काही होणार नाही.

journal.window.transcripts.state.failed.final.screen.desc = स्क्रीन मीडिया फाइल खराब झाली आहे, त्यामुळे पुन्हा प्रयत्न करून काही होणार नाही.

journal.window.transcripts.state.failed.final.screen.part = या रेकॉर्डिंगमध्ये स्क्रीनवर जे होते त्यातील काही भागाचे वर्णन करता आले नाही. तुमचे जर्नल पुन्हा प्रयत्न करणार नाही.

journal.window.transcripts.status.text.hide.location.segments = स्थानाचे भाग लपवा

journal.window.transcripts.status.text.raw.json = मूळ { $slot1 }

journal.window.transcripts.status.text.screen.image = स्क्रीन इमेज

journal.window.transcripts.status.text.untitled.event = नाव नसलेला इव्हेंट

journal.window.transcripts.stretch.copy.backwards.the.end.has.to.be.after = शेवट सुरुवातीनंतरच असला पाहिजे.

journal.window.transcripts.stretch.copy.button.delete.a.stretch.of.time = एखादा काळ हटवा

journal.window.transcripts.stretch.copy.checking.checking.what.s.in.your.journal = त्या वेळेचे तुमच्या जर्नलमध्ये काय आहे ते तपासत आहे…

journal.window.transcripts.stretch.copy.emptyleft.nothing.from.that.time.can.go = त्या वेळेतील काहीही ट्रॅशमध्ये जाऊ शकत नाही.

journal.window.transcripts.stretch.copy.emptynone.your.journal.has.nothing.from.that = त्या वेळेतील काहीही तुमच्या जर्नलमध्ये नाही.

journal.window.transcripts.stretch.copy.failed.couldn.t.check.what.s.in = त्या वेळेचे तुमच्या जर्नलमध्ये काय आहे ते तपासता आले नाही.

journal.window.transcripts.stretch.copy.from.from = पासून

journal.window.transcripts.stretch.copy.heading.this.segment.is.in.the.trash = हा भाग ट्रॅशमध्ये आहे

journal.window.transcripts.stretch.copy.message.it.s.back.in.your.journal = ते तुमच्या जर्नलमध्ये परत आले आहे.

journal.window.transcripts.stretch.copy.message.it.s.still.moving.into.the = ते अजूनही ट्रॅशमध्ये हलवले जात आहे. पूर्ण झाल्यावर तिथून पुन्हा प्रयत्न करा.

journal.window.transcripts.stretch.copy.message.nothing.from.that.time.could.go = त्या वेळेतील काहीही ट्रॅशमध्ये जाऊ शकले नाही.

journal.window.transcripts.stretch.copy.message.part.of.it.comes.from.an = यातील काही भाग ट्रॅशमध्ये असलेल्या इंपोर्टमधून आला आहे. आधी तो रिकव्हर करा.

journal.window.transcripts.stretch.copy.message.some.of.it.couldn.t.be = त्यातील काही भाग हलवता आला नाही आणि तो अजूनही तुमच्या जर्नलमध्ये आहे. उर्वरित भाग हलवण्यासाठी हा काळ पुन्हा हटवा.

journal.window.transcripts.stretch.copy.retry.try.again = पुन्हा प्रयत्न करा

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that = ते रिकव्हर करता आले नाही

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that.yet = ते अजून रिकव्हर करता आले नाही

journal.window.transcripts.stretch.copy.title.nothing.was.moved = काहीही हलवले गेले नाही

journal.window.transcripts.stretch.copy.to.to = पर्यंत

journal.window.transcripts.stretch.copy.toolong.choose.days.or.less = 31 दिवस किंवा त्यापेक्षा कमी निवडा.

journal.window.transcripts.stretch.copy.waits.rest = एखादा इंपोर्ट किंवा दुसरे हटवण्याचे काम सुरू असल्याने त्यातील काही भाग अजूनही तुमच्या जर्नलमध्ये आहे. ते पूर्ण झाल्यावर हा काळ पुन्हा हटवा.

journal.window.transcripts.stretch.delete.start.label = एखादा काळ हटवा, सुरुवात: { $day }

journal.window.transcripts.stretch.receipt.erase.range = { $date_range } तुमच्या जर्नलमधून मिटवले

journal.window.transcripts.stretch.receipt.erase.when = { $when ->
        [today] तुम्ही रिकव्हर न केल्यास आज मिटवले जाईल.
        [tomorrow] तुम्ही रिकव्हर न केल्यास उद्या मिटवले जाईल.
       *[date] तुम्ही रिकव्हर न केल्यास { $erase_day } रोजी मिटवले जाईल.
    }

journal.window.transcripts.stretch.receipt.move.range = { $date_range } ट्रॅशमध्ये हलवले

journal.window.transcripts.stretch.receipt.recover.range = { $date_range } रिकव्हर केले

journal.window.transcripts.stretch.removed.erase.when = { $when ->
        [today] तुम्ही रिकव्हर न केल्यास आज मिटवले जाईल.
        [tomorrow] तुम्ही रिकव्हर न केल्यास उद्या मिटवले जाईल.
       *[date] तुम्ही रिकव्हर न केल्यास { $erase_day } रोजी मिटवले जाईल.
    }

journal.window.transcripts.stretch.removed.range.and.when = { $when ->
        [today] ते { $date_range } मधील सर्व गोष्टींसोबत गेले, आणि ते त्या सर्वांसोबतच परत येते. तुम्ही रिकव्हर न केल्यास आज मिटवले जाईल.
        [tomorrow] ते { $date_range } मधील सर्व गोष्टींसोबत गेले, आणि ते त्या सर्वांसोबतच परत येते. तुम्ही रिकव्हर न केल्यास उद्या मिटवले जाईल.
       *[date] ते { $date_range } मधील सर्व गोष्टींसोबत गेले, आणि ते त्या सर्वांसोबतच परत येते. तुम्ही रिकव्हर न केल्यास { $erase_day } रोजी मिटवले जाईल.
    }

journal.window.transcripts.tab.names = नावे

journal.window.transcripts.tab.screen.text = स्क्रीनवरील मजकूर

journal.window.transcripts.tab.signals = सिग्नल

journal.window.transcripts.tab.transcript = ट्रान्सक्रिप्ट

journal.window.transcripts.terminal.empty = या टर्मिनल नोंदीमध्ये मजकूर नाही.

journal.window.transcripts.text.loading.body.context = शरीराविषयीचा संदर्भ लोड होत आहे…

journal.window.transcripts.text.loading.screen.entries = स्क्रीन नोंदी लोड होत आहेत…

journal.window.transcripts.text.loading.segment = भाग लोड होत आहे…

journal.window.transcripts.text.loading.this.day = हा दिवस लोड होत आहे…

journal.window.transcripts.timeline.day.range = दिवसाची टाइमलाइन ({ $start_time } ते { $end_time })

journal.window.transcripts.timeline.detail.range = तपशील टाइमलाइन ({ $start_time } ते { $end_time })

journal.window.transcripts.timeline.duration.minute = { $quantity ->
        [one] { $minutes } मि
       *[other] { $minutes } मि
    }

journal.window.transcripts.timeline.midnight = मध्यरात्र

journal.window.transcripts.timeline.segment.accessible = भाग { $details }

journal.window.transcripts.timeline.segment.start = भाग{ $slot1 }{ $time }

journal.window.transcripts.tooltip.close.esc = बंद करा (Esc)

journal.window.transcripts.tooltip.delete.segment = भाग हटवा

journal.window.transcripts.tooltip.drag.to.adjust.end = शेवट बदलण्यासाठी ड्रॅग करा

journal.window.transcripts.tooltip.drag.to.adjust.start = सुरुवात बदलण्यासाठी ड्रॅग करा

journal.window.transcripts.tooltip.next.frame.right.arrow = पुढील फ्रेम (उजवा बाण)

journal.window.transcripts.tooltip.previous.frame.left.arrow = मागील फ्रेम (डावा बाण)

journal.window.transcripts.transaction.failed = तुमच्या जर्नलला या व्यवहारांचा सारांश देता आला नाही.

journal.window.transcripts.transaction.mixed = काही व्यवहारांची वेळ अज्ञात

journal.window.transcripts.transaction.retry = हे व्यवहार लोड करता आले नाहीत. पुन्हा प्रयत्न करण्यासाठी तपशील बंद करून पुन्हा उघडा.

journal.window.transcripts.transaction.rows = व्यवहाराचे तपशील

journal.window.transcripts.transaction.source = Lunch Money

journal.window.transcripts.transaction.summary = तयार केलेला सारांश

journal.window.transcripts.transaction.waiting = तुमच्या जर्नलने अजून या व्यवहारांचा सारांश दिलेला नाही.

journal.window.transcripts.trash.copy.back.back = मागे

journal.window.transcripts.trash.copy.busy.this.is.already.being.moved.or = हे आधीच हलवले किंवा मिटवले जात आहे. तपासण्यासाठी एका मिनिटाने पुन्हा लोड करा.

journal.window.transcripts.trash.copy.cancel.cancel = रद्द करा

journal.window.transcripts.trash.copy.delete.delete = हटवा

journal.window.transcripts.trash.copy.done.done = पूर्ण झाले

journal.window.transcripts.trash.copy.eraseimporting.this.wasn.t.erased.because.it = हे अजून इंपोर्ट होत असल्याने मिटवले गेले नाही. पूर्ण झाल्यावर पुन्हा प्रयत्न करा.

journal.window.transcripts.trash.copy.eraseother.this.wasn.t.erased.try.again = हे मिटवले गेले नाही. पुन्हा प्रयत्न करा.

journal.window.transcripts.trash.copy.importing.this.wasn.t.moved.because.it = हे अजून इंपोर्ट होत असल्याने हलवले गेले नाही. पूर्ण झाल्यावर पुन्हा प्रयत्न करा.

journal.window.transcripts.trash.copy.message.it.may.already.be.back.in = ते कदाचित आधीच तुमच्या जर्नलमध्ये परत आले असेल. तपासण्यासाठी पुन्हा लोड करा.

journal.window.transcripts.trash.copy.message.it.may.already.be.erased.reload = ते कदाचित आधीच मिटवले गेले असेल. तपासण्यासाठी पुन्हा लोड करा.

journal.window.transcripts.trash.copy.message.it.may.already.be.in.the = ते कदाचित आधीच ट्रॅशमध्ये असेल. तपासण्यासाठी पुन्हा लोड करा.

journal.window.transcripts.trash.copy.message.it.s.back.in.your.journal = ते तुमच्या जर्नलमध्ये परत आले आहे.

journal.window.transcripts.trash.copy.message.it.s.in.the.trash.you = ते ट्रॅशमध्ये आहे. तुम्ही तेथून पुन्हा प्रयत्न करू शकता.

journal.window.transcripts.trash.copy.message.it.s.still.in.the.trash = ते अजूनही ट्रॅशमध्ये आहे. तुम्ही तेथून पुन्हा प्रयत्न करू शकता.

journal.window.transcripts.trash.copy.message.it.s.still.in.your.journal = ते अजूनही तुमच्या जर्नलमध्ये आहे.

journal.window.transcripts.trash.copy.message.they.may.already.be.back.in = ते कदाचित आधीच तुमच्या जर्नलमध्ये परत आले असतील. तपासण्यासाठी पुन्हा लोड करा.

journal.window.transcripts.trash.copy.message.they.may.already.be.erased.reload = ते कदाचित आधीच मिटवले गेले असतील. तपासण्यासाठी पुन्हा लोड करा.

journal.window.transcripts.trash.copy.message.they.may.already.be.in.the = ते कदाचित आधीच ट्रॅशमध्ये असतील. तपासण्यासाठी पुन्हा लोड करा.

journal.window.transcripts.trash.copy.message.they.re.back.in.your.journal = ते तुमच्या जर्नलमध्ये परत आले आहेत.

journal.window.transcripts.trash.copy.message.they.re.still.in.the.trash = ते अजूनही ट्रॅशमध्ये आहेत. तुम्ही तेथून पुन्हा प्रयत्न करू शकता.

journal.window.transcripts.trash.copy.opentrash.open.trash = ट्रॅश उघडा

journal.window.transcripts.trash.copy.other.this.wasn.t.moved.try.again = हे हलवले गेले नाही. पुन्हा प्रयत्न करा.

journal.window.transcripts.trash.copy.recover.recover = रिकव्हर करा

journal.window.transcripts.trash.copy.select.select = निवडा

journal.window.transcripts.trash.copy.selectall.select.all = सर्व निवडा

journal.window.transcripts.trash.copy.title.couldn.t.erase.those = ते मिटवता आले नाहीत

journal.window.transcripts.trash.copy.title.couldn.t.move.that.to.the = ते ट्रॅशमध्ये हलवता आले नाही

journal.window.transcripts.trash.copy.title.couldn.t.move.those.to.the = ते ट्रॅशमध्ये हलवता आले नाहीत

journal.window.transcripts.trash.copy.title.couldn.t.recover.those = ते रिकव्हर करता आले नाहीत

journal.window.transcripts.trash.copy.title.moved.to.the.trash = ट्रॅशमध्ये हलवले

journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer = तुमच्या जर्नलकडून प्रतिसाद मिळाला नाही

journal.window.transcripts.trash.copy.waits.erase = एखादा इंपोर्ट किंवा दुसरे हटवण्याचे काम अजून सुरू असल्याने हे मिटवले गेले नाही. ते पूर्ण झाल्यावर पुन्हा प्रयत्न करा.

journal.window.transcripts.trash.copy.waits.move = एखादा इंपोर्ट किंवा दुसरे हटवण्याचे काम अजून सुरू असल्याने हे हलवले गेले नाही. ते पूर्ण झाल्यावर पुन्हा प्रयत्न करा.

journal.window.transcripts.trash.receipt.erase.none.help = { $remaining_quantity ->
        [one] खाली किंवा ट्रॅशमध्ये ते शोधा.
       *[other] खाली किंवा ट्रॅशमध्ये ते शोधा.
    }

journal.window.transcripts.trash.receipt.erase.partial.help = { $remaining_quantity ->
        [one] दुसरे मिटवले गेले नाही. खाली किंवा ट्रॅशमध्ये ते शोधा.
       *[other] इतर मिटवले गेले नाहीत. खाली किंवा ट्रॅशमध्ये ते शोधा.
    }

journal.window.transcripts.trash.receipt.keep.remaining = { $remaining_quantity ->
        [one] { $remaining } अजूनही तुमच्या जर्नलमध्ये आहे, खाली खूण केली आहे.
       *[other] { $remaining } अजूनही तुमच्या जर्नलमध्ये आहेत, खाली खूण केली आहे.
    }

journal.window.transcripts.trash.receipt.marked.remaining = { $remaining_quantity ->
        [one] { $remaining } हलवता आले नाही आणि अजूनही तुमच्या जर्नलमध्ये आहे, खाली खूण केली आहे.
       *[other] { $remaining } हलवता आले नाहीत आणि अजूनही तुमच्या जर्नलमध्ये आहेत, खाली खूण केली आहे.
    }

journal.window.transcripts.trash.receipt.partial.erase = { $processed_quantity ->
        [one] मिटवलेले: { $segments_quantity ->
        [one] { $segments }
       *[other] { $segments }
    } पैकी { $processed }
       *[other] मिटवलेले: { $segments_quantity ->
        [one] { $segments }
       *[other] { $segments }
    } पैकी { $processed }
    }

journal.window.transcripts.trash.receipt.partial.move = { $processed_quantity ->
        [one] { $segments_quantity ->
        [one] { $segments }
       *[other] { $segments }
    } पैकी { $processed } ट्रॅशमध्ये हलवले
       *[other] { $segments_quantity ->
        [one] { $segments }
       *[other] { $segments }
    } पैकी { $processed } ट्रॅशमध्ये हलवले
    }

journal.window.transcripts.trash.receipt.partial.recovery = { $processed_quantity ->
        [one] रिकव्हर केलेले: { $segments_quantity ->
        [one] { $segments }
       *[other] { $segments }
    } पैकी { $processed }
       *[other] रिकव्हर केलेले: { $segments_quantity ->
        [one] { $segments }
       *[other] { $segments }
    } पैकी { $processed }
    }

journal.window.transcripts.trash.receipt.recovery.partial.help = { $remaining_quantity ->
        [one] दुसरे अजूनही ट्रॅशमध्ये आहे. तुम्ही तिथून पुन्हा प्रयत्न करू शकता.
       *[other] इतर अजूनही ट्रॅशमध्ये आहेत. तुम्ही तिथून पुन्हा प्रयत्न करू शकता.
    }

journal.window.transcripts.trash.receipt.segment.erase.failed = भाग मिटवता आला नाही

journal.window.transcripts.trash.receipt.segment.erase.when = { $when ->
        [today] तुम्ही रिकव्हर न केल्यास आज मिटवले जाईल.
        [tomorrow] तुम्ही रिकव्हर न केल्यास उद्या मिटवले जाईल.
       *[date] तुम्ही रिकव्हर न केल्यास { $erase_day } रोजी मिटवले जाईल.
    }

journal.window.transcripts.trash.receipt.segment.erased = भाग तुमच्या जर्नलमधून मिटवला

journal.window.transcripts.trash.receipt.segment.recovered = भाग रिकव्हर केला

journal.window.transcripts.trash.receipt.segment.recovery.failed = भाग रिकव्हर करता आला नाही

journal.window.transcripts.trash.receipt.segments.erase.when = { $when ->
        [today] तुम्ही रिकव्हर न केल्यास आज मिटवले जातील.
        [tomorrow] तुम्ही रिकव्हर न केल्यास उद्या मिटवले जातील.
       *[date] तुम्ही रिकव्हर न केल्यास { $erase_day } रोजी मिटवले जातील.
    }

journal.window.transcripts.trash.receipt.segments.erased = { $segments_quantity ->
        [one] { $segments } भाग तुमच्या जर्नलमधून मिटवला
       *[other] { $segments } भाग तुमच्या जर्नलमधून मिटवले
    }

journal.window.transcripts.trash.receipt.segments.moved = { $segments_quantity ->
        [one] { $segments } भाग ट्रॅशमध्ये हलवला
       *[other] { $segments } भाग ट्रॅशमध्ये हलवले
    }

journal.window.transcripts.trash.receipt.segments.recovered = { $segments_quantity ->
        [one] { $segments } भाग रिकव्हर केला
       *[other] { $segments } भाग रिकव्हर केले
    }

journal.window.transcripts.trash.selection.count = { $segments_quantity ->
        [one] निवडलेले: { $segments }
       *[other] निवडलेले: { $segments }
    }

journal.window.transcripts.trash.selection.range = { $start_time } ते { $end_time }

journal.window.transcripts.visible.text.an.earlier.audio.copy.attempt.had = आधीच्या ऑडिओ कॉपीच्या प्रयत्नात समस्या आली होती.

journal.window.transcripts.visible.text.analysis.errored.for.this.segment = या भागाच्या विश्लेषणात त्रुटी आली

journal.window.transcripts.visible.text.analysis.request.failed = विश्लेषणाची विनंती अयशस्वी

journal.window.transcripts.visible.text.audio = ऑडिओ

journal.window.transcripts.visible.text.audio.may.be.incomplete.for.this = या भागाचा ऑडिओ अपूर्ण असू शकतो.

journal.window.transcripts.visible.text.audio.variant2 = ऑडिओ:

journal.window.transcripts.visible.text.body.context = शरीराविषयीचा संदर्भ

journal.window.transcripts.visible.text.body.data.present = शरीराचा डेटा आहे.

journal.window.transcripts.visible.text.day = दिवस

journal.window.transcripts.visible.text.day.rhythm = दिवसाची लय

journal.window.transcripts.visible.text.detail = तपशील

journal.window.transcripts.visible.text.import = इंपोर्ट

journal.window.transcripts.visible.text.loading.screen.entries = स्क्रीन नोंदी लोड होत आहेत…

journal.window.transcripts.visible.text.loading.this.day = हा दिवस लोड होत आहे…

journal.window.transcripts.visible.text.location.for.this.day.couldn.t = या दिवसाचे स्थान लोड करता आले नाही.

journal.window.transcripts.visible.text.no.body.context.in.this.window = या वेळेच्या टप्प्यात शरीराविषयीचा संदर्भ नाही.

journal.window.transcripts.visible.text.nothing.in.this.range = या श्रेणीत काही नाही

journal.window.transcripts.visible.text.now = आत्ता

journal.window.transcripts.visible.text.pages = पाने:

journal.window.transcripts.visible.text.rendering.screen.entries = स्क्रीन नोंदी दाखवत आहे…

journal.window.transcripts.visible.text.screen = स्क्रीन

journal.window.transcripts.visible.text.screen.variant2 = स्क्रीन:

journal.window.transcripts.visible.text.show.fewer.entries = कमी नोंदी दाखवा

journal.window.transcripts.visible.text.show.full.output = संपूर्ण आउटपुट दाखवा

journal.window.transcripts.visible.text.show.less.output = कमी आउटपुट दाखवा

journal.window.transcripts.visible.text.sleep = झोप

journal.window.transcripts.visible.text.still.working = काम अजून सुरू आहे…

journal.window.transcripts.visible.text.transcripts = ट्रान्सक्रिप्ट

journal.window.transcripts.visible.text.warning.details.unavailable = चेतावणीचे तपशील उपलब्ध नाहीत

journal.window.transcripts.visible.text.workout = वर्कआउट

journal.window.transcripts.visible.text.your.browser.does.not.support.audio = तुमचा ब्राउझर ऑडिओला सपोर्ट करत नाही.

journal.window.transcripts.warning.audio.source = { $detail } स्रोत: { $source_file }

journal.window.transcripts.warning.detail.label = चेतावणी

journal.window.transcripts.warning.file.unknown = अज्ञात फाइल

journal.window.transcripts.warning.processing.count = { $warnings_quantity ->
        [one] प्रोसेसिंगदरम्यान 1 चेतावणी
       *[other] प्रोसेसिंगदरम्यान { $warnings } चेतावण्या
    }

journal.window.transcripts.warning.time.unknown = वेळ अज्ञात

journal.window.transcripts.window.explanation.audio.may.be.incomplete.for.this = या भागाचा ऑडिओ अपूर्ण असू शकतो.

journal.window.transcripts.window.explanation.body.context.unavailable.for.this.day = या दिवसाच्या टप्प्यासाठी शरीराविषयीचा संदर्भ उपलब्ध नाही.

journal.window.transcripts.window.explanation.body.data.present.for.this.day = या दिवसासाठी शरीराचा डेटा आहे.

journal.window.transcripts.window.explanation.body.during.this.hour = या तासादरम्यान शरीर

journal.window.transcripts.window.explanation.body.during.this.segment = या भागादरम्यान शरीर

journal.window.transcripts.window.explanation.failed.to.fetch.ranges = श्रेणी आणता आल्या नाहीत

journal.window.transcripts.window.explanation.no.compact.body.context.in.this = या दिवसाच्या टप्प्यात संक्षिप्त शरीराविषयीचा संदर्भ नाही.

journal.window.transcripts.window.explanation.photos.and.button.presses = फोटो आणि बटण दाबल्याच्या नोंदी

journal.window.transcripts.window.explanation.this.segment.holds.location.only = या भागात फक्त स्थान आहे.

journal.window.search.hit.also.matched = येथेही जुळले: { $kinds }

journal.window.transcripts.browse.gap.source = या स्रोतातून काहीही नाही ({ $span })

journal.window.transcripts.browse.gap.span = काहीही नाही ({ $span })

journal.window.map.search.unmatched = तुमच्या जर्नलला तो शोध परिणाम नकाशावरील एका ठिकाणाशी जुळवता आला नाही. येथे संपूर्ण दिवस दाखवला आहे.
