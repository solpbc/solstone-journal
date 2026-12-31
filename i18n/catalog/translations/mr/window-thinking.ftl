journal.setup.installer.cleanup.failed = इंस्टॉलरची स्वीकारण्याची तपासणीची साफसफाई करता आली नाही: { $error }

journal.setup.installer.control.timed.out = इंस्टॉलरच्या नियंत्रणाची वेळ संपली

journal.setup.installer.control.unavailable = इंस्टॉलरचे नियंत्रण उपलब्ध नाही

journal.setup.installer.directory.unavailable = इंस्टॉलरची डिरेक्टरी उपलब्ध नाही

journal.setup.installer.exited = स्वीकारण्याच्या तपासणीआधीच इंस्टॉलर बंद झाला ({ $code })

journal.setup.installer.identity.unavailable = इंस्टॉलरची ओळख उपलब्ध नाही

journal.setup.installer.job.authority = इंस्टॉलरचा Job अधिकार उपलब्ध नाही

journal.setup.installer.job.cleanup = इंस्टॉलरची Job साफसफाई करता आली नाही: { $error }

journal.setup.installer.lease.busy = इंस्टॉलरची लीज व्यस्त आहे

journal.setup.installer.process.identity.invalid = इंस्टॉलरच्या प्रोसेसची ओळख अवैध आहे

journal.setup.installer.process.identity.unavailable = इंस्टॉलरच्या प्रोसेसची ओळख उपलब्ध नाही

journal.setup.installer.process.observation.unavailable = इंस्टॉलरच्या प्रोसेसची स्थिती उपलब्ध नाही

journal.setup.installer.registry.unavailable = इंस्टॉलरची रजिस्ट्री उपलब्ध नाही

journal.setup.installer.still.running = इंस्टॉलर अजून सुरू आहे

journal.setup.installer.stopped = इंस्टॉलर थांबवला गेला

journal.setup.installer.timed.out = इंस्टॉलरच्या स्वीकारण्याच्या तपासणीची वेळ संपली

journal.setup.installer.tree.not.reaped = प्रोसेस ट्री साफ केला गेला नाही: { $reason }; उरलेल्या प्रोसेस={ $survivors }

journal.setup.service.failed = सर्व्हिस सुरू करता आली नाही (एक्झिट कोड { $status })

journal.setup.step.exit = { $step } ही पायरी कोड { $status } ने बंद झाली

journal.setup.step.failed = पायरी अयशस्वी

journal.setup.step.timeout = { $step } या पायरीची वेळ { $seconds } सेकंदांनंतर संपली

journal.setup.step.warning = पायरीची चेतावणी

journal.setup.welcome.body = { $platform_name } ॲप तुम्ही ॲपसोबत जे शेअर करता ते घेते, आणि ते सर्व तुमच्या जर्नलमध्ये जाते.

journal.setup.welcome.speech.waits = { $language } बोलणे मजकुरात बदलणे अजून तयार नाही, त्यामुळे तुमची ऑडिओ रेकॉर्डिंग तुमच्या जर्नलमध्ये प्रतीक्षेत राहतात. हे तुमच्या जर्नलसाठी तयार झाल्यावर त्यांचे ट्रान्सक्रिप्शन आपोआप होते.

journal.setup.welcome.title = { $platform_name } मध्ये तुमचे स्वागत आहे.

journal.window.describe.notification.blocked.chatgpt.not.eligible = हे ChatGPT खाते विचारप्रक्रियेसाठी वापरता येत नाही. विचारप्रक्रिया पेजवर दुसरा प्रदाता निवडा

journal.window.describe.notification.blocked.chatgpt.sign.in.required = ChatGPT मधून साइन आउट झाले आहे. विचारप्रक्रिया पेजवर पुन्हा साइन इन करा

journal.window.describe.notification.blocked.confidential.access.ended = या जर्नलसाठी गोपनीय प्रोसेसिंग सुरू नाही. कारण पाहण्यासाठी विचारप्रक्रिया पेज उघडा

journal.window.describe.notification.blocked.provider.key.invalid = तुमच्या AI प्रदात्याने तुमची API की नाकारली. ती विचारप्रक्रिया पेजवर तपासा

journal.window.describe.notification.blocked.provider.key.missing = तुमच्या AI प्रदात्याला कीची गरज आहे. विचारप्रक्रिया पेजवर एक की जोडा

journal.window.describe.notification.blocked.title = स्क्रीनची वर्णने पॉज केली आहेत

journal.window.location.day.area.unnamed = जवळपास नाव असलेले कोणतेही शहर नसलेल्या ठिकाणी ({ $area })

journal.window.location.day.checkin = चेक-इन { $location }, पोस्ट केले: { $time }.

journal.window.location.day.empty = स्थान ठेवले होते, पण कोणत्याही वाचनाला नाव देता आले नाही.

journal.window.location.day.heading = स्थान: { $date }

journal.window.location.day.instant = { $time } वाजता

journal.window.location.day.moment = { $date }, { $clock }

journal.window.location.day.nearby.list = { $leading } आणि { $last } च्या जवळ

journal.window.location.day.place.context = { $specific }; { $broader }

journal.window.location.day.place.inside = { $inside } मधील { $place }

journal.window.location.day.place.named = { $owner_name } येथे (तुम्ही नाव दिलेले ठिकाण); { $location }

journal.window.location.day.readings.area = { $quantity ->
    [one] वाचन ({ $area }), { $when }: { $device } कडून { $count } वाचन.
   *[other] वाचने ({ $area }), { $when }: { $device } कडून { $count } वाचने.
}

journal.window.location.day.readings.area.approximate = { $quantity ->
    [one] वाचन ({ $area }), { $when }: { $device } कडून { $count } अंदाजे वाचन.
   *[other] वाचने ({ $area }), { $when }: { $device } कडून { $count } अंदाजे वाचने.
}

journal.window.location.day.readings.unlocated = { $quantity ->
    [one] वाचन, { $when }: { $device } कडून { $count } वाचन.
   *[other] वाचने, { $when }: { $device } कडून { $count } वाचने.
}

journal.window.location.day.readings.unlocated.approximate = { $quantity ->
    [one] वाचन, { $when }: { $device } कडून { $count } अंदाजे वाचन.
   *[other] वाचने, { $when }: { $device } कडून { $count } अंदाजे वाचने.
}

journal.window.location.day.stay = { $device } कडून आलेल्या { $count } वाचनांवरून तुमच्या जर्नलने शोधलेला मुक्काम { $location }: पहिले वाचन { $first }, शेवटचे { $last }.

journal.window.location.day.visit = { $device } ने कळवलेली भेट { $location }: { $arrival }, { $departure }.

journal.window.mcp.owner.diagnostic.activity.path = ॲक्टिव्हिटी लॉग वाचता आला नाही: { $error }

journal.window.mcp.owner.diagnostic.facet.id = पैलू { $name } ला स्थिर ID नाही; { $command_solstone_journal_backfill_facet_ids } चालवा

journal.window.mcp.owner.diagnostic.facet.read = पैलू { $name } वाचता आला नाही: { $error }

journal.window.mcp.owner.diagnostic.facet.unknown = अज्ञात पैलू { $name }

journal.window.mcp.owner.diagnostic.facets.list = जाहीर केलेल्या पैलूंची सूची दाखवता आली नाही: { $error }

journal.window.mcp.owner.diagnostic.label.ascii.control = { $literal_ascii } कंट्रोल बाइट्सना अनुमती नाही

journal.window.mcp.owner.diagnostic.label.boundary = लेबल अक्षर किंवा अंकानेच सुरू झाले पाहिजे आणि संपले पाहिजे

journal.window.mcp.owner.diagnostic.label.disallowed.byte = फक्त { $literal_ascii } अक्षरे, अंक, स्पेस, '.', '_' आणि '-' यांना अनुमती आहे

journal.window.mcp.owner.diagnostic.label.empty = लेबल रिकामे ठेवता येणार नाही

journal.window.mcp.owner.diagnostic.label.too.long = लेबल जास्तीत जास्त 64 बाइट्सचे असावे

journal.window.mcp.owner.diagnostic.oauth.binding.mismatch = { $literal_oauth } विनंती जोडलेल्या ट्रान्झॅक्शनशी जुळत नाही

journal.window.mcp.owner.diagnostic.oauth.client.not.found = { $literal_oauth } क्लायंट आढळला नाही

journal.window.mcp.owner.diagnostic.oauth.code.expired = { $literal_oauth } अधिकृतता कोडची मुदत संपली

journal.window.mcp.owner.diagnostic.oauth.directory = { $literal_mcp } { $literal_oauth } डिरेक्टरी तयार करता आली नाही

journal.window.mcp.owner.diagnostic.oauth.entry.too.large = { $literal_oauth } स्टोअरमधील नोंद तिच्या आकार मर्यादेपेक्षा मोठी आहे

journal.window.mcp.owner.diagnostic.oauth.invalid.grant = { $literal_oauth } परवानगी अवैध आहे

journal.window.mcp.owner.diagnostic.oauth.invalid.token = { $literal_oauth } टोकन अवैध आहे

journal.window.mcp.owner.diagnostic.oauth.lock = { $literal_mcp } { $literal_oauth } स्टोअर लॉक करता आले नाही

journal.window.mcp.owner.diagnostic.oauth.malformed = { $literal_mcp } { $literal_oauth } स्टोअर चुकीच्या स्वरूपात आहे

journal.window.mcp.owner.diagnostic.oauth.no.active.pairing = कोणताही सक्रिय पेअरिंग कोड नाही

journal.window.mcp.owner.diagnostic.oauth.pairing.locked = पेअरिंग कोड लॉक केलेला आहे

journal.window.mcp.owner.diagnostic.oauth.pairing.mismatch = पेअरिंग कोड अवैध आहे

journal.window.mcp.owner.diagnostic.oauth.permission = निवडलेली परवानगी साठवता आली नाही

journal.window.mcp.owner.diagnostic.oauth.quota = { $literal_oauth } स्टोअरची मर्यादा पूर्ण झाली

journal.window.mcp.owner.diagnostic.oauth.randomness = संपूर्ण { $literal_oauth } रँडमनेस मिळवता आला नाही

journal.window.mcp.owner.diagnostic.oauth.read = { $literal_mcp } { $literal_oauth } स्टोअर वाचता आले नाही

journal.window.mcp.owner.diagnostic.oauth.refresh.reused = { $literal_oauth } रिफ्रेश टोकन पुन्हा वापरले गेले

journal.window.mcp.owner.diagnostic.oauth.state.too.large = { $literal_oauth } स्टोअर त्याच्या आकार मर्यादेपेक्षा मोठे झाले आहे

journal.window.mcp.owner.diagnostic.oauth.transaction.exhausted = { $literal_oauth } अधिकृतता ट्रान्झॅक्शनची मर्यादा संपली आहे

journal.window.mcp.owner.diagnostic.oauth.transaction.expired = { $literal_oauth } अधिकृतता ट्रान्झॅक्शनची मुदत संपली

journal.window.mcp.owner.diagnostic.oauth.transaction.not.found = { $literal_oauth } अधिकृतता ट्रान्झॅक्शन आढळले नाही

journal.window.mcp.owner.diagnostic.oauth.unsupported.schema = { $literal_mcp } { $literal_oauth } स्टोअरच्या स्कीमाला सपोर्ट नाही

journal.window.mcp.owner.diagnostic.oauth.write = { $literal_mcp } { $literal_oauth } स्टोअर लिहिता आले नाही

journal.window.mcp.owner.diagnostic.permission.agent.state.fault = एजंटच्या पॉज स्थितीबद्दल माहिती मिळवता आली नाही

journal.window.mcp.owner.diagnostic.permission.connection.not.found = कनेक्शन आढळले नाही: { $key }

journal.window.mcp.owner.diagnostic.permission.directory = परवानग्यांची डिरेक्टरी तयार करता आली नाही: { $error }

journal.window.mcp.owner.diagnostic.permission.invalid.connection.key = कनेक्शन कीचे स्वरूप अवैध आहे: { $key }

journal.window.mcp.owner.diagnostic.permission.lock = परवानग्यांचे स्टोअर लॉक करता आले नाही: { $error }

journal.window.mcp.owner.diagnostic.permission.malformed = { $path } येथील परवानग्या चुकीच्या स्वरूपात आहेत: { $reason }

journal.window.mcp.owner.diagnostic.permission.read = { $path } येथील परवानग्या वाचता आल्या नाहीत: { $error }

journal.window.mcp.owner.diagnostic.permission.unsupported.schema = { $path } येथे सपोर्ट नसलेली स्कीमा आवृत्ती { $schema } आहे

journal.window.mcp.owner.diagnostic.permission.write = परवानग्या लिहिता आल्या नाहीत: { $error }

journal.window.mcp.owner.diagnostic.token.directory = { $literal_mcp } टोकन डिरेक्टरी तयार करता आली नाही: { $error }

journal.window.mcp.owner.diagnostic.token.duplicate.label = { $label } या लेबलसाठी Bearer टोकन आधीच आहे

journal.window.mcp.owner.diagnostic.token.invalid.label = अवैध टोकन लेबल: { $error }

journal.window.mcp.owner.diagnostic.token.invalid.token = Bearer टोकन अवैध आहे

journal.window.mcp.owner.diagnostic.token.lock = { $literal_mcp } टोकन स्टोअर लॉक करता आले नाही: { $error }

journal.window.mcp.owner.diagnostic.token.malformed = { $literal_mcp } टोकन स्टोअर चुकीच्या स्वरूपात आहे: { $path }

journal.window.mcp.owner.diagnostic.token.not.found = { $label } या लेबलसाठी कोणतेही Bearer टोकन नाही

journal.window.mcp.owner.diagnostic.token.randomness = संपूर्ण Bearer टोकन रँडमनेस मिळवता आला नाही

journal.window.mcp.owner.diagnostic.token.read = { $path } वाचता आले नाही: { $error }

journal.window.mcp.owner.diagnostic.token.unsupported.schema = { $literal_mcp } टोकन स्टोअरमध्ये सपोर्ट नसलेला स्कीमा { $schema } आहे: { $path }

journal.window.mcp.owner.diagnostic.token.write = { $literal_mcp } टोकन स्टोअर लिहिता आले नाही: { $error }

journal.window.more.agents.count = { $quantity ->
    [one] { $count } कनेक्ट झाला
   *[other] { $count } कनेक्ट झाले
}

journal.window.more.coverage.start = { $date } पासून

journal.window.more.dock.pins = तळाच्या बारमध्ये सर्वात आधी पिन केलेले दोन व्ह्यू दिसतात.

journal.window.more.entities.count = { $quantity ->
    [one] { $count } ठेवला
   *[other] { $count } ठेवले
}

journal.window.more.field.label.filter.views = व्ह्यू फिल्टर करा

journal.window.more.field.placeholder.type.to.filter.views = व्ह्यू फिल्टर करण्यासाठी टाइप करा

journal.window.more.group.runs = ते कसे चालते

journal.window.more.group.shape = तुम्ही काय घडवता

journal.window.more.imports.count = { $quantity ->
    [one] 1 इंपोर्ट
   *[other] { $count } इंपोर्ट
}

journal.window.more.items.count = { $quantity ->
    [one] 1 आयटम
   *[other] { $count } आयटम
}

journal.window.more.page.heading.more = अधिक

journal.window.more.pin.status.action.pin = { $view ->
    [agents] एजंट साइड रेलवर पिन करा
    [activities] ॲक्टिव्हिटी साइड रेलवर पिन करा
    [backup] बॅकअप साइड रेलवर पिन करा
    [body] शरीर साइड रेलवर पिन करा
    [curation] सुचवलेले साइड रेलवर पिन करा
    [entities] घटक साइड रेलवर पिन करा
    [health] स्थिती साइड रेलवर पिन करा
    [home] आज साइड रेलवर पिन करा
    [import] इंपोर्ट साइड रेलवर पिन करा
    [map] नकाशा साइड रेलवर पिन करा
    [more] अधिक साइड रेलवर पिन करा
    [network] नेटवर्क साइड रेलवर पिन करा
    [search] शोध साइड रेलवर पिन करा
    [settings] सेटिंग्ज साइड रेलवर पिन करा
    [sources] स्रोत साइड रेलवर पिन करा
    [speakers] वक्ते साइड रेलवर पिन करा
    [stats] आकडेवारी साइड रेलवर पिन करा
    [support] सपोर्ट साइड रेलवर पिन करा
    [thinking] विचारप्रक्रिया साइड रेलवर पिन करा
    [transcripts] ट्रान्सक्रिप्ट साइड रेलवर पिन करा
    [year] वर्ष साइड रेलवर पिन करा
   *[other] { $view_name } साइड रेलवर पिन करा
}

journal.window.more.pin.status.action.unpin = { $view ->
    [agents] एजंट साइड रेलवरून अनपिन करा
    [activities] ॲक्टिव्हिटी साइड रेलवरून अनपिन करा
    [backup] बॅकअप साइड रेलवरून अनपिन करा
    [body] शरीर साइड रेलवरून अनपिन करा
    [curation] सुचवलेले साइड रेलवरून अनपिन करा
    [entities] घटक साइड रेलवरून अनपिन करा
    [health] स्थिती साइड रेलवरून अनपिन करा
    [home] आज साइड रेलवरून अनपिन करा
    [import] इंपोर्ट साइड रेलवरून अनपिन करा
    [map] नकाशा साइड रेलवरून अनपिन करा
    [more] अधिक साइड रेलवरून अनपिन करा
    [network] नेटवर्क साइड रेलवरून अनपिन करा
    [search] शोध साइड रेलवरून अनपिन करा
    [settings] सेटिंग्ज साइड रेलवरून अनपिन करा
    [sources] स्रोत साइड रेलवरून अनपिन करा
    [speakers] वक्ते साइड रेलवरून अनपिन करा
    [stats] आकडेवारी साइड रेलवरून अनपिन करा
    [support] सपोर्ट साइड रेलवरून अनपिन करा
    [thinking] विचारप्रक्रिया साइड रेलवरून अनपिन करा
    [transcripts] ट्रान्सक्रिप्ट साइड रेलवरून अनपिन करा
    [year] वर्ष साइड रेलवरून अनपिन करा
   *[other] { $view_name } साइड रेलवरून अनपिन करा
}

journal.window.more.review.count = { $quantity ->
    [one] { $count } तपासण्यासाठी
   *[other] { $count } तपासण्यासाठी
}

journal.window.more.suggestions.pending = { $count }{ $slot1 }तपासण्यासाठी

journal.window.more.text.no.devices.yet = अजून कोणतेही डिव्हाइस नाही

journal.window.more.text.none.yet = अजून एकही नाही

journal.window.more.text.not.set.up.yet = अजून सेट अप केलेले नाही

journal.window.more.text.nothing.to.review = तपासण्यासाठी काही नाही

journal.window.more.text.nothing.yet = अजून काही नाही

journal.window.more.tiles.state.counts = { $quantity ->
    [one] 1 टाइल
   *[other] { $count } टाइल
}

journal.window.more.tiles.state.empty = अजून एकही नाही

journal.window.more.tiles.state.suggested = { $quantity ->
    [one] 1 प्रतीक्षेत
   *[other] { $count } प्रतीक्षेत
}

journal.window.more.tiles.state.updates = { $quantity ->
    [one] 1 अपडेट
   *[other] { $count } अपडेट
}

journal.window.more.tooltip.always.in.the.side.rail = नेहमी साइड रेलमध्ये असते

journal.window.more.unfinished.heading = जिथे थांबलात तिथून पुढे सुरू ठेवा

journal.window.more.unfinished.position = { $of } पैकी { $at }

journal.window.more.visible.text.couldn.t.save.that.try.again = ते सेव्ह करता आले नाही. पुन्हा प्रयत्न करा.

journal.window.more.visible.text.every.view.your.journal.has.what = तुमच्या जर्नलमधील प्रत्येक व्ह्यू: कोणता व्ह्यू काय दाखवतो आणि त्यातील मजकूर कुठून येतो.

journal.window.more.visible.text.no.views.match.that = त्याशी जुळणारा एकही व्ह्यू नाही.

journal.window.more.window.explanation.fix.and.tidy.what.it.keeps = जर्नल जे ठेवते ते दुरुस्त करा आणि नीट ठेवा

journal.window.more.window.explanation.set.it.up.and.keep.it = सेट अप करा आणि सुरू ठेवा

journal.window.more.window.explanation.what.your.journal.keeps = तुमचे जर्नल काय ठेवते

journal.window.more.window.explanation.your.days.as.your.journal.holds = तुमचे दिवस, जसे तुमच्या जर्नलमध्ये ठेवले आहेत

journal.window.speakers.accessible.name.apply.assignment = नेमणूक लागू करा

journal.window.speakers.accessible.name.apply.correction = दुरुस्ती लागू करा

journal.window.speakers.accessible.name.assign.speaker = वक्ता नेमा

journal.window.speakers.accessible.name.correct.attribution = श्रेय दुरुस्त करा

journal.window.speakers.accessible.name.dismiss = डिसमिस करा

journal.window.speakers.accessible.name.find.a.voice.by.name = नावाने आवाज शोधा

journal.window.speakers.accessible.name.segments = भाग

journal.window.speakers.accessible.name.sort.voices = आवाज क्रमाने लावा

journal.window.speakers.attribution.attribution.response.a.required.field.is.missing = आवश्यक फील्ड रिकामे आहे.

journal.window.speakers.attribution.attribution.response.detail.attribution.is.not.medium.confidence = हे श्रेय मध्यम खात्रीचे नाही

journal.window.speakers.attribution.attribution.response.detail.choose.two.different.speakers = दोन वेगवेगळे वक्ते निवडा.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.hidden = '{ $speaker }' हा घटक लपवलेला आहे

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.not.a.person = '{ $speaker }' हा घटक व्यक्ती नाही. आधीपासून असलेली आणि न लपवलेली व्यक्ती निवडा.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.not.found = '{ $speaker }' हा घटक आढळला नाही

journal.window.speakers.attribution.attribution.response.detail.invalid.day.format = अवैध तारखेचे स्वरूप

journal.window.speakers.attribution.attribution.response.detail.invalid.segment.key.or.stream = अवैध भाग की किंवा स्ट्रीम

journal.window.speakers.attribution.attribution.response.detail.invalid.stream = अवैध स्ट्रीम

journal.window.speakers.attribution.attribution.response.detail.invalid.stream.layout = अवैध स्ट्रीम मांडणी

journal.window.speakers.attribution.attribution.response.detail.missing.required.fields = आवश्यक फील्ड रिकामी आहेत

journal.window.speakers.attribution.attribution.response.detail.no.data.provided = कोणताही डेटा दिला नाही

journal.window.speakers.attribution.attribution.response.detail.no.speaker.labels.found = कोणतीही वक्त्यांची लेबले आढळली नाहीत

journal.window.speakers.attribution.attribution.response.detail.pick.a.different.sentence.with.an = एम्बेडिंग असलेले दुसरे वाक्य निवडा.

journal.window.speakers.attribution.attribution.response.detail.pick.a.sentence.without.a.speaker = वक्ता नसलेले वाक्य निवडा.

journal.window.speakers.attribution.attribution.response.detail.regex.input.was.not.a.string = regex इनपुट ही स्ट्रिंग नव्हती

journal.window.speakers.attribution.attribution.response.detail.request.body.must.be.a.json = विनंतीचा मजकूर JSON ऑब्जेक्ट असला पाहिजे

journal.window.speakers.attribution.attribution.response.detail.sentence.embedding.not.found = वाक्याचे एम्बेडिंग आढळले नाही

journal.window.speakers.attribution.attribution.response.detail.sentence.has.no.speaker.assignment.yet = या वाक्याला अजून वक्ता नेमलेला नाही

journal.window.speakers.attribution.attribution.response.detail.sentence.not.found.in.labels = लेबलांमध्ये वाक्य आढळले नाही

journal.window.speakers.attribution.attribution.response.detail.source.was.not.a.string = स्रोत ही स्ट्रिंग नव्हती

journal.window.speakers.attribution.attribution.response.detail.unknown.owner.contamination.reason.reason = तुमच्या आवाजाच्या भेसळीचे अज्ञात कारण:{ $slot1 }{ $reason }

journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and = वैध तारीख, स्ट्रीम आणि भाग वापरा, आणि मग वाक्य निवडा.

journal.window.speakers.attribution.attribution.response.detail.use.one.file.name.without.a = पाथशिवाय फक्त एका फाइलचे नाव वापरा

journal.window.speakers.attribution.attribution.response.one.of.those.values.couldn.t = त्यांपैकी एक मूल्य वापरता आले नाही.

journal.window.speakers.attribution.attribution.response.source.name.is.invalid = स्रोताचे नाव अवैध आहे.

journal.window.speakers.attribution.attribution.response.that.change.couldn.t.be.applied = वाक्य योग्य स्थितीत नसल्यामुळे तो बदल लागू करता आला नाही.

journal.window.speakers.attribution.attribution.response.that.day.couldn.t.be.used = तो दिवस वापरता आला नाही.

journal.window.speakers.attribution.attribution.response.that.json.request.couldn.t.be = ती JSON विनंती वाचता आली नाही.

journal.window.speakers.attribution.attribution.response.that.request.didn.t.finish = ती विनंती पूर्ण झाली नाही.

journal.window.speakers.attribution.attribution.response.that.request.had.no.data.in = त्या विनंतीत कोणताही डेटा नव्हता.

journal.window.speakers.attribution.attribution.response.that.segment.or.stream.couldn.t = तो भाग किंवा स्ट्रीम वापरता आला नाही.

journal.window.speakers.attribution.attribution.response.that.sentence.couldn.t.be.found = ते वाक्य आढळले नाही. पेज रिफ्रेश करून पहा.

journal.window.speakers.attribution.attribution.response.that.speaker.command.can.t.run = तुमचा आवाज सेट अप होईपर्यंत ती वक्ता कमांड चालवता येत नाही.

journal.window.speakers.attribution.attribution.response.that.speaker.command.couldn.t.run = तुमच्या कॉन्फिगर केलेल्या मालक ओळखीकडे लक्ष देण्याची गरज असल्यामुळे ती वक्ता कमांड चालवता आली नाही.

journal.window.speakers.attribution.attribution.response.that.speaker.command.didn.t.finish = ती वक्ता कमांड पूर्ण झाली नाही.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.found = तो वक्ता आढळला नाही.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used = तो वक्ता लपवलेला असल्यामुळे वापरता आला नाही.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used.variant2 = तो वक्ता व्यक्ती नसल्यामुळे वापरता आला नाही.

journal.window.speakers.attribution.attribution.response.that.speaker.review.couldn.t.be = ती वक्ता तपासणी लोड करता आली नाही.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved = तो आवाज तुमच्या आवाजासारखा खूपच वाटत असल्यामुळे सेव्ह करता आला नाही.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved.variant2 = तुमच्या आवाजाच्या संदर्भाकडे लक्ष देण्याची गरज असल्यामुळे तो आवाज सेव्ह करता आला नाही.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.updated = सध्या व्यस्त असल्यामुळे तो आवाज अपडेट करता आला नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.speakers.attribution.attribution.response.those.speaker.attributions.couldn.t.be = सध्या व्यस्त असल्यामुळे ती वक्त्यांची श्रेये अपडेट करता आली नाहीत. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.speakers.button.label.all = सर्व

journal.window.speakers.button.label.confirm = पुष्टी करा ✓

journal.window.speakers.button.label.corrections = दुरुस्त्या

journal.window.speakers.button.label.load.more.segments = आणखी भाग लोड करा

journal.window.speakers.button.label.look.for.new.voices = नाव न दिलेले आवाज शोधा

journal.window.speakers.button.label.needs.review = तपासणी गरजेची

journal.window.speakers.button.label.show.sentences.and.details = वाक्ये आणि तपशील दाखवा

journal.window.speakers.cli.owner.candidate.guidance = हा आवाज तुमचा असल्यास या सुचवलेल्या आवाजाची पुष्टी करा.

journal.window.speakers.cli.suggest.candidate.pair = संभाव्य वक्त्यांची जोडी: साम्य { $similarity } ({ $source_intervals } विरुद्ध { $target_intervals } अंतरे)

journal.window.speakers.cli.suggest.empty = वक्त्यांच्या निवड आणि मांडणीसाठी काहीही सुचवलेले आढळले नाही.

journal.window.speakers.cli.suggest.import.linkable = { $meetings_quantity ->
    [one] जोडण्यासाठी तयार: { $name } ({ $entity_id }), { $meetings } मीटिंगमध्ये उल्लेख, दिवस: { $days }
   *[other] जोडण्यासाठी तयार: { $name } ({ $entity_id }), { $meetings } मीटिंगमध्ये उल्लेख, दिवस: { $days }
}

journal.window.speakers.cli.suggest.low.confidence = कमी खात्रीची तपासणी: { $day }/{ $segment_key }: { $total } पैकी { $medium } लेबले मध्यम/न सुटलेली आहेत

journal.window.speakers.confidence.accessible = { $confidence ->
    [high] उच्च खात्री
   *[medium] मध्यम खात्री
}

journal.window.speakers.confidence.label = { $confidence ->
    [high] उच्च
   *[medium] मध्यम
}

journal.window.speakers.copy.action.not.now = आत्ता नको

journal.window.speakers.copy.action.retry = पुन्हा प्रयत्न करा

journal.window.speakers.copy.action.set.aside = बाजूला ठेवा

journal.window.speakers.copy.action.who.is.this = हे कोण आहेत?

journal.window.speakers.copy.anchor = तुमच्या जर्नलमध्ये

journal.window.speakers.copy.anchor.has.voice = तुमच्या जर्नलमध्ये · त्यांचा आवाज आधीच आहे

journal.window.speakers.copy.check.name.error = हे नाव तपासता आले नाही. पुन्हा प्रयत्न करा.

journal.window.speakers.copy.correct.scope = ही ओळ दुरुस्त केली आहे.

journal.window.speakers.copy.discovery.error = सध्या नाव न दिलेले आवाज शोधता आले नाहीत.

journal.window.speakers.copy.exit.not.person = व्यक्ती नाही

journal.window.speakers.copy.exit.off.list = हा आवाज सूचीतून काढून टाका

journal.window.speakers.copy.filter.by.prefix = फिल्टर:

journal.window.speakers.copy.filter.no.segments.today = या दिवशी या वक्त्याचे कोणतेही भाग नाहीत

journal.window.speakers.copy.grid.activity.one = भाग, तपासण्यासाठी काही नाही

journal.window.speakers.copy.grid.activity.other = भाग, तपासण्यासाठी काही नाही

journal.window.speakers.copy.grid.body = काही ओळींना अजून नाव किंवा तपासणीची गरज असलेले दिवस

journal.window.speakers.copy.grid.title = तपासण्यासाठी भाग

journal.window.speakers.copy.grid.unit.none = शांत दिवस

journal.window.speakers.copy.grid.unit.one = तपासण्यासाठी भाग

journal.window.speakers.copy.grid.unit.other = तपासण्यासाठी भाग

journal.window.speakers.copy.keep.separate.confirm = होय, नवीन व्यक्ती

journal.window.speakers.copy.load.error = हा आवाज लोड करता आला नाही. पुन्हा प्रयत्न करा.

journal.window.speakers.copy.near.match.band = आधीच तुमच्या जर्नलमध्ये आहेत का?

journal.window.speakers.copy.not.person.off.list.done = समजले, ही व्यक्ती नाही. हा आवाज सूचीतून काढून टाकला आहे, आणि तो खूप जास्त वेळा आढळल्यास पुन्हा सूचीत येईल.

journal.window.speakers.copy.off.list.done = हा आवाज सूचीतून काढून टाकला आहे, आणि तो खूप जास्त वेळा आढळल्यास पुन्हा सूचीत येईल.

journal.window.speakers.copy.overview.card.last.heard.prefix = तुमच्या जर्नलमध्ये शेवटचे

journal.window.speakers.copy.overview.card.samples.label = नमुने

journal.window.speakers.copy.overview.card.segments.label = भाग

journal.window.speakers.copy.overview.card.streams.prefix = स्ट्रीम

journal.window.speakers.copy.overview.cohesion.labels.item1 = शिकत आहे

journal.window.speakers.copy.overview.cohesion.labels.item2 = सुरुवातीचे

journal.window.speakers.copy.overview.cohesion.labels.item3 = सुधारत आहे

journal.window.speakers.copy.overview.cohesion.labels.item4 = चांगले

journal.window.speakers.copy.overview.cohesion.labels.item5 = पक्के

journal.window.speakers.copy.overview.cohesion.labels.item6 = स्थिर

journal.window.speakers.copy.overview.cohesion.unmeasured = अजून मोजलेले नाही

journal.window.speakers.copy.overview.known.voices.empty = इतर कोणाचाही आवाज अजून शिकलेला नाही. तोच आवाज काही भागांमध्ये आढळल्यावर, ती व्यक्ती येथे दिसेल. तुम्ही कोणत्याही भागात आवाजांना हातानेही नाव देऊ शकता.

journal.window.speakers.copy.overview.known.voices.header = माहीत असलेले आवाज

journal.window.speakers.copy.overview.known.voices.quality.hint = सेव्ह केलेले नमुने किती सारखे वाटतात ते हे ठिपके दाखवतात.

journal.window.speakers.copy.overview.known.voices.sorts.item1 = अलीकडचे

journal.window.speakers.copy.overview.known.voices.sorts.item2 = सर्वाधिक नमुने

journal.window.speakers.copy.overview.known.voices.sorts.item3 = अकारविल्हेनुसार

journal.window.speakers.copy.overview.new.voices.header = नाव न दिलेले आवाज

journal.window.speakers.copy.overview.owner.build.from.tags.label = माझा आवाज सेव्ह करा

journal.window.speakers.copy.overview.owner.built.prefix = तयार केले

journal.window.speakers.copy.overview.owner.built.unknown = अज्ञात

journal.window.speakers.copy.overview.owner.cohesion.label = सुसंगती

journal.window.speakers.copy.overview.owner.help.label = माझा आवाज शिकवा

journal.window.speakers.copy.overview.owner.progress.unknown = शिकण्याची प्रगती उपलब्ध नाही

journal.window.speakers.copy.overview.owner.refreshed.prefix = रिफ्रेश केले

journal.window.speakers.copy.overview.owner.samples.cap.suffix = (नमुन्यांची कमाल मर्यादा)

journal.window.speakers.copy.overview.owner.samples.label = आवाजाचे नमुने

journal.window.speakers.copy.overview.owner.status.error = आवाजाची स्थिती लोड करता आली नाही

journal.window.speakers.copy.overview.owner.streams.label = हा आवाज कुठे आढळतो

journal.window.speakers.copy.overview.owner.streams.unknown = अजून काढता आले नाही

journal.window.speakers.copy.overview.quality.error.heading = आवाजाची गुणवत्ता लोड करता आली नाही

journal.window.speakers.copy.overview.quality.header = आवाजाची गुणवत्ता

journal.window.speakers.copy.overview.quality.high.label = नाव दिलेले

journal.window.speakers.copy.overview.quality.medium.label = सुचवलेले नाव, तपासणी गरजेची

journal.window.speakers.copy.overview.quality.prebootstrap = तुमचा आवाज अजून शिकत आहे

journal.window.speakers.copy.overview.quality.unlabeled.label = अजून नाव नाही

journal.window.speakers.copy.overview.quality.unreadable.warning = काही लोकल वक्ता फाइल वाचता आल्या नाहीत

journal.window.speakers.copy.overview.today.link.label = आजची तपासणी →

journal.window.speakers.copy.overview.your.voice.confirmed = पुष्टी झाली

journal.window.speakers.copy.overview.your.voice.header = तुमचा आवाज

journal.window.speakers.copy.overview.your.voice.learning = अजून पुष्टी झालेली नाही

journal.window.speakers.copy.owner.build.failed = तुमचा आवाज सेव्ह करता आला नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.speakers.copy.owner.candidate.effect = हा आवाज तुमचा असल्यास, मागील संभाषणांत तुमच्या ओळी "तुम्ही" म्हणून दिसतात. आज व मागील 7 दिवसांच्या ॲक्टिव्हिटीतील लोक आणि वर्णन त्यानुसार पुन्हा लिहिले जातात, जुन्या ॲक्टिव्हिटी तशाच राहतात.

journal.window.speakers.copy.owner.candidate.title = हा तुमचा आवाज आहे का?

journal.window.speakers.copy.owner.choose.heading = सेव्ह केलेल्या आवाजात काही चुकतेय का?

journal.window.speakers.copy.owner.confirm.label = होय, हा माझा आवाज आहे

journal.window.speakers.copy.owner.confirmed.summary = मागील आणि नवीन संभाषणांमध्ये तुमच्या ओळींना लेबल लावण्यासाठी तुमचे जर्नल सेव्ह केलेला आवाज वापरते.

journal.window.speakers.copy.owner.identity.needed = कोणता आवाज तुमचा आहे हे जर्नलला कळावे यासाठी सेटिंग्जमध्ये तुमचे नाव जोडा.

journal.window.speakers.copy.owner.identity.needed.label = माझे नाव जोडा

journal.window.speakers.copy.owner.not.ready.needs.more = तुमचे जर्नल दररोज तुमचा आवाज शोधते आणि आढळल्यावर तुम्हाला विचारते. तुम्ही तो आताही शिकवू शकता.

journal.window.speakers.copy.owner.not.ready.short.or.mixed = आतापर्यंतची तुमची विधाने बहुतेक छोटी किंवा इतरांच्या आवाजात मिसळलेली आहेत, त्यामुळे आवाज शिकवल्याने सर्वाधिक मदत होते.

journal.window.speakers.copy.owner.redo.body = तुम्ही बोललेली अधिक लांब विधाने निवडा, आणि मग "माझा आवाज अपडेट करा" निवडा. नवीन ओळी आधीच्या आवाजाशी पुरेशा जुळल्या आणि गुणवत्ता तपासणीत उत्तीर्ण झाल्या तरच सेव्ह केलेला आवाज बदलतो.

journal.window.speakers.copy.owner.redo.done = तुमचा आवाज अपडेट झाला आहे

journal.window.speakers.copy.owner.redo.label = माझा आवाज पुन्हा शिकवा

journal.window.speakers.copy.owner.redo.not.enough = आणखी काही लांब विधाने शिकवा, आणि मग तुमचा आवाज अपडेट करा.

journal.window.speakers.copy.owner.redo.refused = तुम्ही शिकवलेल्या ओळी सेव्ह केलेल्या आवाजाशी पुरेशा जुळत नाहीत, त्यामुळे जर्नलने आधीचाच आवाज ठेवला आहे. दुसऱ्या कोणाचा आवाज सेव्ह झाला असल्यास किंवा तुमचा आवाज बदलला असल्यास, आधी सेव्ह केलेला आवाज काढून टाका आणि पुन्हा शिकवा.

journal.window.speakers.copy.owner.redo.refused.quality = तुम्ही शिकवलेल्या ओळी सेव्ह केलेल्या आवाजाच्या जागी ठेवण्यासाठी गुणवत्ता तपासणीत उत्तीर्ण झाल्या नाहीत, त्यामुळे जर्नलने आधीचाच आवाज ठेवला आहे. फक्त तुम्हीच बोलत असलेल्या आणखी काही लांब ओळींसह पुन्हा प्रयत्न करा.

journal.window.speakers.copy.owner.redo.refused.title = तुमचा सेव्ह केलेला आवाज बदलला नाही

journal.window.speakers.copy.owner.redo.save.label = माझा आवाज अपडेट करा

journal.window.speakers.copy.owner.redo.title = तुमचा आवाज पुन्हा शिकवा

journal.window.speakers.copy.owner.redo.unchanged = तुमचा आवाज तुम्ही शिकवलेल्या ओळींशी आधीच जुळतो, त्यामुळे काहीही बदलले नाही.

journal.window.speakers.copy.owner.refine.desc = पुन्हा शिकवल्याने तो अधिक अचूक होतो. तुम्ही शिकवलेल्या ओळी आधीच्या आवाजाशी पुरेशा जुळल्या आणि गुणवत्ता तपासणीत उत्तीर्ण झाल्या तरच तुमचा सेव्ह केलेला आवाज बदलतो.

journal.window.speakers.copy.owner.refine.title = सेव्ह केलेला आवाज तुमचाच आहे, पण बऱ्याचदा ओळखला जात नाही

journal.window.speakers.copy.owner.reject.label = नाही, हा माझा आवाज नाही

journal.window.speakers.copy.owner.relabel.done = मागील संभाषणांमध्ये आता कोणत्या ओळी तुमच्या आहेत ते दिसते.

journal.window.speakers.copy.owner.relabel.scope = आज व मागील 7 दिवसांच्या ॲक्टिव्हिटीतील लोक आणि वर्णन त्यानुसार पुन्हा लिहिले जातात, जुन्या ॲक्टिव्हिटी तशाच राहतात. यापुढील संभाषणांत तुमच्या ओळी "तुम्ही" म्हणून दिसतील.

journal.window.speakers.copy.owner.relabel.started = तुमचा आवाज सेव्ह झाला आहे. तुमचे जर्नल आता सर्व महिन्यांमधील मागील संभाषणांना पुन्हा लेबल लावत आहे, आणि तुम्ही हे पेज बंद करू शकता.

journal.window.speakers.copy.owner.relabel.waiting = मागील संभाषणे एका दिवसात अपडेट होतील.

journal.window.speakers.copy.owner.replace.desc = आधी सेव्ह केलेला आवाज काढून टाका, आणि मग तुमचा आवाज शिकवा. तुम्ही नवीन आवाज शिकवेपर्यंत आपोआप दिलेली वक्त्यांची लेबले काढलेली राहतात.

journal.window.speakers.copy.owner.replace.title = दुसऱ्या कोणाचा आवाज सेव्ह आहे किंवा तुम्हाला नव्याने सुरू करायचे आहे

journal.window.speakers.copy.owner.reveal.close.label = पुढे सुरू ठेवा

journal.window.speakers.copy.owner.reveal.title = तुमच्या आवाजाची पुष्टी झाली आहे

journal.window.speakers.copy.owner.teach.body = तुम्ही बोललेली लांब विधाने निवडा. ती गुणवत्ता तपासणीत उत्तीर्ण झाल्यावर, तुमचा आवाज आपोआप सेव्ह होतो आणि सर्व महिन्यांमधील मागील संभाषणांना पुन्हा लेबल लावण्याचे काम सुरू होते.

journal.window.speakers.copy.owner.teach.busy = आवाज अपडेट करण्याचे काम सुरू आहे; थोड्या वेळाने पुढचे विधान वापरा

journal.window.speakers.copy.owner.teach.empty = मागील दोन आठवड्यांतले अजून काहीही शिकवण्यासाठी तयार नाही

journal.window.speakers.copy.owner.teach.exhausted.title = आत्तापुरते इतकेच

journal.window.speakers.copy.owner.teach.failed = आवाज अपडेट करणे पूर्ण झाले नाही; थोड्या वेळाने दुसरे विधान वापरा

journal.window.speakers.copy.owner.teach.instead.label = त्याऐवजी माझा आवाज शिकवा

journal.window.speakers.copy.owner.teach.loading = शिकवण्याजोगी विधाने शोधत आहे…

journal.window.speakers.copy.owner.teach.mine.label = हा माझा आवाज आहे

journal.window.speakers.copy.owner.teach.not.me.label = मी नाही

journal.window.speakers.copy.owner.teach.not.me.response = ठीक आहे, पुढे जात आहे

journal.window.speakers.copy.owner.teach.partial = काही अलीकडच्या रेकॉर्डिंगचा समावेश करता आला नाही

journal.window.speakers.copy.owner.teach.pause.label = पॉज करा

journal.window.speakers.copy.owner.teach.paused = शिकवणे पॉज केले

journal.window.speakers.copy.owner.teach.refused.title = अजून तयार नाही

journal.window.speakers.copy.owner.teach.skip.label = आत्तासाठी वगळा

journal.window.speakers.copy.owner.teach.start.label = शिकवणे सुरू करा

journal.window.speakers.copy.owner.teach.title = तुमचा आवाज शिकवा

journal.window.speakers.copy.owner.undo.cancel.label = सेव्ह केलेला आवाज ठेवा

journal.window.speakers.copy.owner.undo.confirm.body = हे केल्याने सेव्ह केलेला आवाज कायमचा काढून टाकला जातो. मागील संभाषणांमधील आपोआप दिलेली वक्त्यांची सर्व लेबले, इतर लोकांच्या लेबलांसह, काढली जातात आणि नवीन आवाज शिकवेपर्यंत काढलेलीच राहतात.

journal.window.speakers.copy.owner.undo.confirm.label = सेव्ह केलेला आवाज काढून टाका

journal.window.speakers.copy.owner.undo.confirm.safe = तुमची रेकॉर्डिंग, तुम्ही स्वतः दिलेली लेबले आणि इतर लोकांचे सेव्ह केलेले आवाज तसेच राहतात. यानंतर तुमचा आवाज शिकवल्यावर सर्व महिन्यांमधील, आवाजाशी जुळणाऱ्या ओळींना आपोआप पुन्हा लेबल लागते.

journal.window.speakers.copy.owner.undo.confirm.title = सेव्ह केलेला आवाज काढून टाकायचा का?

journal.window.speakers.copy.owner.undo.done = सेव्ह केलेला आवाज काढून टाकला आहे. आता तुमचा आवाज शिकवा म्हणजे तुमचे जर्नल सर्व महिन्यांमधील, आवाजाशी जुळणाऱ्या ओळींना आपोआप पुन्हा लेबल लावेल.

journal.window.speakers.copy.owner.undo.failed = तुमचा आवाज काढून टाकता आला नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.speakers.copy.owner.undo.fold.item1 = काढून टाकलेला आवाज तुमचे जर्नल पुन्हा आपोआप सुचवणार नाही.

journal.window.speakers.copy.owner.undo.fold.item2 = सेव्ह केलेला आवाज न वापरता, बोललेल्या मजकुरावरून अंदाज लावलेली नावे, तुम्ही ते दिवस पुन्हा प्रोसेस करेपर्यंत काढलेलीच राहतात.

journal.window.speakers.copy.owner.undo.fold.item3 = आजच्या आणि मागील 7 दिवसांच्या ॲक्टिव्हिटीचे वर्णन आपोआप अपडेट होते; जुने वर्णन तुम्ही ते दिवस पुन्हा प्रोसेस करेपर्यंत जसे आहे तसेच राहते.

journal.window.speakers.copy.owner.undo.fold.item4 = आधी एक्सपोर्ट करण्याची गरज नाही: यातील काहीही रेकॉर्डिंग किंवा ट्रान्सक्रिप्ट काढून टाकत नाही, आणि एक्सपोर्ट इंपोर्ट केल्याने जर्नल आधीच्या स्थितीत परत जात नाही, तर त्यात भर पडते.

journal.window.speakers.copy.owner.undo.fold.summary = जुने वर्णन, अंदाज लावलेली नावे आणि एक्सपोर्ट

journal.window.speakers.copy.owner.undo.hold.note = हे पूर्ण झाल्यावर "माझा आवाज शिकवा" पुन्हा तयार होईल, आणि लेबले काढून टाकण्याचे काम सुरू असताना तुम्ही हे पेज बंद करू शकता.

journal.window.speakers.copy.owner.undo.label = सेव्ह केलेला आवाज काढून टाका

journal.window.speakers.copy.owner.undo.running.heading = आपोआप दिलेली वक्त्यांची लेबले काढून टाकत आहे

journal.window.speakers.copy.play.from.here.label = इथून प्ले करा

journal.window.speakers.copy.preview.back = मागे

journal.window.speakers.copy.preview.body.fresh = हा आवाज जिथे जिथे आढळला आहे, प्रत्येक संभाषणात, आत्ता आणि यापुढेही.

journal.window.speakers.copy.receipt.undo = पूर्ववत करा

journal.window.speakers.copy.sample.unavailable = हा नमुना उपलब्ध नाही

journal.window.speakers.copy.sample.unverified.evidence = पडताळणी न झालेला पुरावा

journal.window.speakers.copy.search.error = तुमच्या लोकांमध्ये शोधता आले नाही. पुन्हा प्रयत्न करा.

journal.window.speakers.copy.search.label = इतर कोणीतरी

journal.window.speakers.copy.search.placeholder = तुमच्या लोकांमध्ये शोधा

journal.window.speakers.copy.sheet.title = कोणाचातरी आवाज पुन्हा पुन्हा आढळत आहे

journal.window.speakers.copy.shelf.candidates = या आवाजाच्या आसपास हे लोक होते:

journal.window.speakers.copy.shelf.mentions = जवळपासचे आणखी लोक, या आवाजाच्या आसपास येणाऱ्या नावांवरून:

journal.window.speakers.copy.shelf.no.evidence = या आवाजाच्या आसपास इतर कोणीही नव्हते. तुमच्या लोकांमध्ये शोधा:

journal.window.speakers.copy.this.is.me = हा माझा आवाज आहे

journal.window.speakers.copy.this.is.me.guidance = तुमचा आवाज या पेजवरील "तुमचा आवाज" कार्डमध्ये, इतर लोकांच्या आवाजांपासून वेगळा शिकवला जातो.

journal.window.speakers.copy.this.is.me.jump = तुमच्या आवाजाकडे जा

journal.window.speakers.copy.tr.not.in.new.voices = हा आवाज अजून "नाव न दिलेले आवाज" मध्ये नाही. तो आणखी काही वेळा आढळणे गरजेचे आहे.

journal.window.speakers.copy.undo.done = पूर्ववत केले. हा आवाज पुन्हा "नाव न दिलेले आवाज" मध्ये आला आहे.

journal.window.speakers.copy.view.voice.samples = आवाजाचे नमुने पहा

journal.window.speakers.day.discovery.more = { $count_quantity ->
    [one] आणखी { $count } दाखवा
   *[other] आणखी { $count } दाखवा
}

journal.window.speakers.day.discovery.pattern.count = { $count_quantity ->
    [one] पुन्हा पुन्हा आढळणारा { $count } आवाजाचा पॅटर्न तुम्ही नाव दिलेल्या कोणाशीही जुळत नाही. काही नमुने ऐका आणि त्यांना नाव द्या.
   *[other] पुन्हा पुन्हा आढळणारे { $count } आवाजाचे पॅटर्न तुम्ही नाव दिलेल्या कोणाशीही जुळत नाहीत. काही नमुने ऐका आणि त्यांना नावे द्या.
}

journal.window.speakers.day.discovery.unnamed.count = { $count_quantity ->
    [one] तुमच्या जर्नलमधील नाव न दिलेले आवाज ({ $count })
   *[other] तुमच्या जर्नलमधील नाव न दिलेले आवाज ({ $count })
}

journal.window.speakers.day.up = वक्त्यांकडे परत जा

journal.window.speakers.disclosure.label.why.not.yet = अजून का नाही?

journal.window.speakers.discovery.invalid.embeddings = काही आवाजाचे नमुने वापरण्यायोग्य नसल्यामुळे वगळले गेले.

journal.window.speakers.discovery.labels.busy = दुसरे अपडेट सुरू असल्यामुळे वक्त्यांची लेबले अपडेट करता आली नाहीत.

journal.window.speakers.discovery.not.ran = नाव न दिलेले आवाज अजून शोधलेले नाहीत. सुरू करण्यासाठी वरील "नाव न दिलेले आवाज शोधा" वापरा.

journal.window.speakers.discovery.owner.identity.invalid = तुमच्या कॉन्फिगर केलेल्या मालक ओळखीकडे लक्ष देण्याची गरज असल्यामुळे नाव न दिलेले आवाज शोधणे सुरू करता आले नाही.

journal.window.speakers.discovery.owner.voice.unavailable = नाव न दिलेले आवाज शोधणे सुरू करण्यापूर्वी तुमचा आवाज सेट अप करणे गरजेचे आहे.

journal.window.speakers.discovery.sample.count = { $count_quantity ->
    [one] { $count } नमुना
   *[other] { $count } नमुने
}

journal.window.speakers.discovery.segment.count = { $count_quantity ->
    [one] { $count } भाग
   *[other] { $count } भाग
}

journal.window.speakers.discovery.unlabeled.count = { $count_quantity ->
    [one] { $count } आवाज
   *[other] { $count } आवाज
}

journal.window.speakers.discovery.unused.samples = { $samples_quantity ->
    [one] आवाजाचा एक नमुना वापरता आला नाही ({ $samples })
   *[other] आवाजाचे काही नमुने वापरता आले नाहीत ({ $samples })
}

journal.window.speakers.discovery.voice.changed = हे पेज लोड झाल्यापासून तो आवाज बदलला आहे. पेज रिफ्रेश करून पहा.

journal.window.speakers.discovery.voice.not.found = तो आवाज आढळला नाही. पेज रिफ्रेश करून पहा.

journal.window.speakers.discovery.voice.owner.unavailable = आधी तुमचा स्वतःचा आवाज सेट अप करणे गरजेचे आहे, जेणेकरून त्याला दुसऱ्या कोणाचे नाव दिले जाणार नाही.

journal.window.speakers.discovery.voice.principal = तुमचा स्वतःचा आवाज येथे नाही, तर वेगळा सेट अप केला जातो.

journal.window.speakers.discovery.voiceprint.busy = दुसरे अपडेट सुरू असल्यामुळे तो आवाज अपडेट करता आला नाही.

journal.window.speakers.error.attribution.owner.identity.invalid = तुमच्या कॉन्फिगर केलेल्या मालक ओळखीकडे लक्ष देण्याची गरज असल्यामुळे वक्त्याचे ते श्रेय बदलता आले नाही.

journal.window.speakers.error.change.conflict = वक्त्याचा तो बदल सध्या लागू करता येत नाही.

journal.window.speakers.error.change.not.found = वक्त्याचा तो बदल आढळला नाही.

journal.window.speakers.error.change.one.way = आवाजाला दिलेले नाव पूर्ववत करता येत नाही.

journal.window.speakers.error.change.recoverable = वक्त्याचा तो बदल पूर्ण झाला नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.speakers.error.change.repair.required = वक्त्याचा तो बदल मध्येच थांबला आणि अजून पूर्ण होऊ शकत नाही.

journal.window.speakers.error.configured.owner.identity.is.not.admitted = कॉन्फिगर केलेली मालक ओळख स्वीकारलेली नाही

journal.window.speakers.error.embedding.too.similar.to.owner.voice.cannot.save = एम्बेडिंग मालकाच्या आवाजाशी खूपच जुळते; सेव्ह करता येत नाही

journal.window.speakers.error.files.busy = वक्त्यांच्या फाइल व्यस्त आहेत. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.speakers.error.invalid.day.format = अवैध तारखेचे स्वरूप

journal.window.speakers.error.invalid.limit.offset.parameter = अवैध मर्यादा/ऑफसेट पॅरामीटर

journal.window.speakers.error.invalid.month.format.expected.yyyymm = अवैध महिन्याचे स्वरूप, अपेक्षित YYYYMM

journal.window.speakers.error.invalid.sort.parameter = अवैध क्रमवारी पॅरामीटर

journal.window.speakers.error.invalid.speaker.parameter = अवैध वक्ता पॅरामीटर

journal.window.speakers.error.naming.needs.request.id = यासाठी तुम्ही ही कमांड ज्या कॉम्प्युटरवरून चालवली तिथे solstone ची नवीन आवृत्ती असणे गरजेचे आहे. तिथे solstone अपडेट करा, किंवा --request-id आणि तुम्ही आधी न वापरलेले मूल्य देऊन कमांड पुन्हा चालवा.

journal.window.speakers.error.no.transcript.found = कोणतेही ट्रान्सक्रिप्ट आढळले नाही

journal.window.speakers.error.one.of.those.values.couldn.t.be.used = त्यांपैकी एक मूल्य वापरता आले नाही.

journal.window.speakers.error.owner.confirm.identity.invalid = तुमच्या कॉन्फिगर केलेल्या मालक ओळखीकडे लक्ष देण्याची गरज असल्यामुळे त्या मालकाच्या आवाजाची पुष्टी करता आली नाही.

journal.window.speakers.error.owner.confirm.review.required = या सुचवलेल्या आवाजाची पुष्टी वक्ते ब्राउझर पेजवर करा.

journal.window.speakers.error.speaker.quality.couldn.t.be.loaded.because.your.configured.owner.identity = तुमच्या कॉन्फिगर केलेल्या मालक ओळखीकडे लक्ष देण्याची गरज असल्यामुळे वक्त्यांची गुणवत्ता लोड करता आली नाही.

journal.window.speakers.error.status.owner.identity.invalid = तुमच्या कॉन्फिगर केलेल्या मालक ओळखीकडे लक्ष देण्याची गरज असल्यामुळे वक्त्याची स्थिती लोड करता आली नाही.

journal.window.speakers.error.task.conflict = ते वक्ता टास्क वेगळ्या पर्यायांसह आधीच सुरू आहे.

journal.window.speakers.error.task.not.found = ते वक्ता टास्क आढळले नाही.

journal.window.speakers.error.that.day.couldn.t.be.used = तो दिवस वापरता आला नाही.

journal.window.speakers.error.that.month.couldn.t.be.used = तो महिना वापरता आला नाही.

journal.window.speakers.error.that.request.couldn.t.be.used = ती विनंती वापरता आली नाही.

journal.window.speakers.error.that.request.didn.t.finish = ती विनंती पूर्ण झाली नाही.

journal.window.speakers.error.that.speaker.command.didn.t.finish = ती वक्ता कमांड पूर्ण झाली नाही.

journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded = ती वक्ता तपासणी लोड करता आली नाही.

journal.window.speakers.error.voice.sentence.id.must.be.an.integer = voice_sentence_id हा पूर्णांक असला पाहिजे

journal.window.speakers.error.wipe.busy = तुमचे जर्नल सध्या रेकॉर्डिंगमध्ये व्यस्त आहे; थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.speakers.error.wipe.held = तुमचे आवाज सध्या मिटवता आले नाहीत, त्यामुळे काहीही मिटवले गेले नाही.

journal.window.speakers.error.your.owner.voice.couldn.t.be.loaded.because.your.configured.owner.identity = तुमच्या कॉन्फिगर केलेल्या मालक ओळखीकडे लक्ष देण्याची गरज असल्यामुळे तुमचा आवाज लोड करता आला नाही.

journal.window.speakers.field.placeholder.find.a.voice.by.name = नावाने आवाज शोधा

journal.window.speakers.filter.clear = सर्व वक्ते दाखवा

journal.window.speakers.grid.all.named.count = { $quantity ->
    [one] 1 भाग, तपासण्यासाठी काही नाही
   *[other] { $count } भाग, तपासण्यासाठी काही नाही
}

journal.window.speakers.grid.to.name.count = { $quantity ->
    [one] तपासण्यासाठी 1 भाग
   *[other] तपासण्यासाठी { $count } भाग
}

journal.window.speakers.heading.couldn.t.load.review = तपासणी लोड करता आली नाही

journal.window.speakers.heading.couldn.t.load.segments = भाग लोड करता आले नाहीत

journal.window.speakers.heading.couldn.t.load.speakers = वक्ते लोड करता आले नाहीत

journal.window.speakers.heading.named.here = येथे नावे दिलेले

journal.window.speakers.heading.no.audio.sources = कोणतेही ऑडिओ स्रोत नाहीत

journal.window.speakers.heading.no.sentences.to.review = तपासण्यासाठी कोणतीही वाक्ये नाहीत

journal.window.speakers.known.all.samples = { $samples_quantity ->
    [one] { $samples } नमुना
   *[other] सर्व { $samples } नमुने
}

journal.window.speakers.known.close.player = प्लेअर बंद करा

journal.window.speakers.known.count.sample.one = { $count }{ $slot1 }नमुना

journal.window.speakers.known.count.sample.other = { $count }{ $slot1 }नमुने

journal.window.speakers.known.count.segment.one = { $count }{ $slot1 }भाग

journal.window.speakers.known.count.segment.other = { $count }{ $slot1 }भाग

journal.window.speakers.known.fix.lines = कोण काय बोलले ते दुरुस्त करा

journal.window.speakers.known.inactive = आवाज जुळवण्यासाठी वापरला जात नाही

journal.window.speakers.known.listen = ऐका

journal.window.speakers.known.not.them.remove = { $name } नाही, काढून टाका

journal.window.speakers.known.not.them.remove.unnamed = ही व्यक्ती नाही, काढून टाका

journal.window.speakers.known.open.recording = रेकॉर्डिंग उघडा

journal.window.speakers.known.placeholder.count = { $count_quantity ->
    [one] अजून प्लेसहोल्डर नाव वापरणारे आवाज ({ $count })
   *[other] अजून प्लेसहोल्डर नाव वापरणारे आवाज ({ $count })
}

journal.window.speakers.known.sample.counter = { $total } पैकी नमुना { $current }

journal.window.speakers.known.sample.counter.capped = { $shown } पैकी नमुना { $current } ({ $total } सेव्ह केलेले)

journal.window.speakers.known.sample.next = पुढे

journal.window.speakers.known.sample.prev = मागे

journal.window.speakers.known.samples.empty = कोणतेही सेव्ह केलेले आवाजाचे नमुने आढळले नाहीत.

journal.window.speakers.known.samples.error = आवाजाचे नमुने लोड करता आले नाहीत.

journal.window.speakers.known.samples.loading = आवाजाचे नमुने लोड होत आहेत…

journal.window.speakers.known.search.empty = "{ $query }" शी जुळणारा एकही माहीत असलेला आवाज नाही

journal.window.speakers.known.show.all.count = { $count_quantity ->
    [one] { $count } आवाज दाखवा
   *[other] सर्व { $count } आवाज दाखवा
}

journal.window.speakers.line.picked = { $name }, अजून सेव्ह केलेले नाही

journal.window.speakers.line.search.hint = इतर कोणाला तरी शोधण्यासाठी नाव टाइप करा

journal.window.speakers.line.search.more = { $count_quantity ->
    [one] आणखी 1 जुळणी. शोध मर्यादित करण्यासाठी टाइप करत राहा.
   *[other] आणखी { $count } जुळण्या. शोध मर्यादित करण्यासाठी टाइप करत राहा.
}

journal.window.speakers.media.error.file.not.found = ती फाइल उपलब्ध नाही.

journal.window.speakers.media.error.invalid.path = तो पाथ वापरता आला नाही.

journal.window.speakers.named.line.count = { $count_quantity ->
    [one] 1 ओळ
   *[other] { $count } ओळी
}

journal.window.speakers.notice.couldn.t.load.voice.samples = आवाजाचे नमुने लोड करता आले नाहीत.

journal.window.speakers.option.label.assign = नेमा…

journal.window.speakers.option.label.correct = दुरुस्त करा…

journal.window.speakers.owner.cooldown.until.day = तो आवाज पुन्हा सुचवला जाणार नाही. तुमचे जर्नल { $retry_day } नंतर तुमचा आवाज पुन्हा शोधेल, किंवा तुम्ही तो आताही शिकवू शकता.

journal.window.speakers.owner.line.labels.error.entity.store.unreadable = जर्नलमधील घटक वाचता येत नाहीत: { $detail }

journal.window.speakers.owner.line.labels.error.file.unreadable = या भागाची मालकाची ओळ लेबले वाचता येत नाहीत: { $detail }

journal.window.speakers.owner.line.labels.error.line.id.mismatch = { $audio_source } मधील ओळ { $sentence_id } तिच्या ओळ क्रमांकाऐवजी { $stored } या वाक्य ID सह साठवली आहे

journal.window.speakers.owner.line.labels.error.line.not.found = ओळ { $sentence_id } ही { $audio_source } मधील ओळ नाही

journal.window.speakers.owner.line.labels.error.lock = मालकाची ओळ लेबले व्यस्त आहेत: { $detail }

journal.window.speakers.owner.line.labels.error.merge.recovery.pending = घटक एकत्र करण्याचे मध्येच थांबलेले काम रिकव्हर होण्याच्या प्रतीक्षेत आहे

journal.window.speakers.owner.line.labels.error.no.lines = कोणत्याही ओळींना नावे दिलेली नाहीत

journal.window.speakers.owner.line.labels.error.not.a.person = { $id } ही व्यक्ती नाही

journal.window.speakers.owner.line.labels.error.owner.not.admitted = जर्नलची मालक ओळख निश्चित झालेली नाही

journal.window.speakers.owner.line.labels.error.person.hidden = { $id } ही व्यक्ती लपवलेली आहे

journal.window.speakers.owner.line.labels.error.person.merged = { $id } ला { $successor } मध्ये एकत्र केले गेले आहे

journal.window.speakers.owner.line.labels.error.person.not.found = { $id } ही व्यक्ती आढळली नाही

journal.window.speakers.owner.line.labels.error.segment.unavailable = या भागासाठी मालकाची ओळ लेबले वापरता येत नाहीत: { $detail }

journal.window.speakers.owner.line.labels.error.source.unsupported = या भागाचे ट्रान्सक्रिप्ट व्ह्यू एकाच ऑडिओ स्रोतावर सहमत नाहीत (लेबले: { $labelled }, ट्रान्सक्रिप्ट पेज: { $transcript_page })

journal.window.speakers.owner.line.labels.error.write = मालकाची ओळ लेबले लिहिता आली नाहीत: { $detail }

journal.window.speakers.owner.line.labels.error.wrong.source = { $requested } च्या ओळींना लेबल लावता येत नाही; या भागाचा लेबल केलेला स्रोत { $labelled } आहे

journal.window.speakers.owner.recordings.audio.count = { $recordings_quantity ->
    [one] आतापर्यंत ऑडिओ असलेले { $recordings } रेकॉर्डिंग
   *[other] आतापर्यंत ऑडिओ असलेली { $recordings } रेकॉर्डिंग
}

journal.window.speakers.owner.redo.progress.note = { $required_quantity ->
    [one] { $required } लांब विधानानंतर, "माझा आवाज अपडेट करा" निवडा. नवीन ओळी आधीच्या आवाजाशी पुरेशा जुळल्या आणि गुणवत्ता तपासणीत उत्तीर्ण झाल्या तरच तुमचा सेव्ह केलेला आवाज बदलतो.
   *[other] { $required } लांब विधानांनंतर, "माझा आवाज अपडेट करा" निवडा. नवीन ओळी आधीच्या आवाजाशी पुरेशा जुळल्या आणि गुणवत्ता तपासणीत उत्तीर्ण झाल्या तरच तुमचा सेव्ह केलेला आवाज बदलतो.
}

journal.window.speakers.owner.relabel.incomplete = { $count_quantity ->
    [one] मागील संभाषणे अपडेट झाली आहेत, फक्त { $count } रेकॉर्डिंग अपडेट करता आले नाही.
   *[other] मागील संभाषणे अपडेट झाली आहेत, फक्त { $count } रेकॉर्डिंग अपडेट करता आली नाहीत.
}

journal.window.speakers.owner.relabel.progress = { $completed_quantity ->
    [one] मागील संभाषणे अपडेट होत आहेत: { $total_quantity ->
        [one] { $total } रेकॉर्डिंगपैकी
       *[other] { $total } रेकॉर्डिंगपैकी
    } { $completed }
   *[other] मागील संभाषणे अपडेट होत आहेत: { $total_quantity ->
        [one] { $total } रेकॉर्डिंगपैकी
       *[other] { $total } रेकॉर्डिंगपैकी
    } { $completed }
}

journal.window.speakers.owner.relabel.undo.progress = { $completed_quantity ->
    [one] आपोआप दिलेली वक्त्यांची लेबले काढून टाकत आहे: { $total_quantity ->
        [one] { $total } रेकॉर्डिंगपैकी
       *[other] { $total } रेकॉर्डिंगपैकी
    } { $completed } अपडेट झाले
   *[other] आपोआप दिलेली वक्त्यांची लेबले काढून टाकत आहे: { $total_quantity ->
        [one] { $total } रेकॉर्डिंगपैकी
       *[other] { $total } रेकॉर्डिंगपैकी
    } { $completed } अपडेट झाली
}

journal.window.speakers.owner.reveal.evidence.standard = नेहमीचा पुरावा

journal.window.speakers.owner.reveal.evidence.strong = भक्कम पुरावा

journal.window.speakers.owner.reveal.stream.count = { $streams_quantity ->
    [one] 1 ठिकाणी आढळतो
   *[other] { $streams } ठिकाणी आढळतो
}

journal.window.speakers.owner.status.error = मालकाची स्थिती लोड करता आली नाही: { $detail }

journal.window.speakers.owner.teach.progress.note = { $required_quantity ->
    [one] तुम्ही बोललेले { $required } लांब विधान निवडा. ते गुणवत्ता तपासणीत उत्तीर्ण झाल्यावर, तुमचा आवाज आपोआप सेव्ह होतो आणि सर्व महिन्यांमधील मागील संभाषणांना पुन्हा लेबल लावण्याचे काम सुरू होते.
   *[other] तुम्ही बोललेली { $required } लांब विधाने निवडा. ती गुणवत्ता तपासणीत उत्तीर्ण झाल्यावर, तुमचा आवाज आपोआप सेव्ह होतो आणि सर्व महिन्यांमधील मागील संभाषणांना पुन्हा लेबल लावण्याचे काम सुरू होते.
}

journal.window.speakers.owner.teaching.exhausted.progress = { $statements_quantity ->
    [one] { $required_quantity ->
        [one] { $required } लांब विधानापैकी
       *[other] { $required } लांब विधानांपैकी
    } { $statements } शिकवले
   *[other] { $required_quantity ->
        [one] { $required } लांब विधानापैकी
       *[other] { $required } लांब विधानांपैकी
    } { $statements } शिकवली
}

journal.window.speakers.owner.teaching.progress = { $statements_quantity ->
    [one] { $required_quantity ->
        [one] { $required } लांब विधानापैकी
       *[other] { $required } लांब विधानांपैकी
    } { $statements }
   *[other] { $required_quantity ->
        [one] { $required } लांब विधानापैकी
       *[other] { $required } लांब विधानांपैकी
    } { $statements }
}

journal.window.speakers.owner.teaching.statements = { $statements_quantity ->
    [one] { $statements } विधान शिकवले
   *[other] { $statements } विधाने शिकवली
}

journal.window.speakers.owner.voice.sample.count = { $statements_quantity ->
    [one] हा आवाज तुमच्या जर्नलमधील { $statements } विधानात आहे. निर्णय घेण्यापूर्वी एक नमुना ऐका.
   *[other] हा आवाज तुमच्या जर्नलमधील { $statements } विधानांमध्ये आहे. निर्णय घेण्यापूर्वी काही नमुने ऐका.
}

journal.window.speakers.owner.write.owner.voice.error.detail.audio.sha256.must.be.a.non = audio_sha256 हा रिकामा नसलेला हेक्स हॅश असला पाहिजे

journal.window.speakers.owner.write.owner.voice.error.detail.awareness.state.is.not.candidate = सद्यस्थितीची अवस्था 'सुचवलेला आवाज' अशी नाही

journal.window.speakers.owner.write.owner.voice.error.detail.candidate.version.mismatch.or.stale.generation = सुचवलेल्या आवाजाची आवृत्ती जुळत नाही किंवा आवृत्ती क्रमांक जुना झाला आहे

journal.window.speakers.owner.write.owner.voice.error.detail.configured.owner.identity.is.not.admitted = कॉन्फिगर केलेली मालक ओळख स्वीकारलेली नाही

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.day.format = अवैध तारखेचे स्वरूप

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.segment.key = अवैध भाग की

journal.window.speakers.owner.write.owner.voice.error.detail.missing.required.fields = आवश्यक फील्ड रिकामी आहेत

journal.window.speakers.owner.write.owner.voice.error.detail.no.candidate.available = कोणताही सुचवलेला आवाज उपलब्ध नाही

journal.window.speakers.owner.write.owner.voice.error.detail.no.data.provided = कोणताही डेटा दिला नाही

journal.window.speakers.owner.write.owner.voice.error.detail.no.owner.voice.is.saved = मालकाचा कोणताही आवाज सेव्ह केलेला नाही

journal.window.speakers.owner.write.owner.voice.error.detail.owner.build.failed = मालकाचा आवाज तयार करता आला नाही

journal.window.speakers.owner.write.owner.voice.error.detail.request.body.must.be.a.json = विनंतीचा मजकूर JSON ऑब्जेक्ट असला पाहिजे

journal.window.speakers.owner.write.owner.voice.error.detail.sample.hash.verification.failed = नमुन्याच्या हॅशची पडताळणी झाली नाही

journal.window.speakers.owner.write.owner.voice.error.detail.sample.not.found.in.active.candidate = सक्रिय सुचवलेल्या आवाजाच्या नमुन्यांमध्ये नमुना आढळला नाही

journal.window.speakers.owner.write.owner.voice.error.detail.use.one.file.name.without.a = पाथशिवाय फक्त एका फाइलचे नाव वापरा

journal.window.speakers.owner.write.owner.voice.guidance.owner.centroid.already.exists.run.solstone = मालकाचा सेंट्रॉइड आधीच आहे. सध्याच्या मॅन्युअल टॅगमधून तो रिफ्रेश करण्यासाठी { $slot1 } चालवा.

journal.window.speakers.owner.write.owner.voice.response.a.required.field.is.missing = आवश्यक फील्ड रिकामे आहे.

journal.window.speakers.owner.write.owner.voice.response.source.name.is.invalid = स्रोताचे नाव अवैध आहे.

journal.window.speakers.owner.write.owner.voice.response.that.day.couldn.t.be.used = तो दिवस वापरता आला नाही.

journal.window.speakers.owner.write.owner.voice.response.that.json.request.couldn.t.be = ती JSON विनंती वाचता आली नाही.

journal.window.speakers.owner.write.owner.voice.response.that.person.couldn.t.be.found = ती व्यक्ती आढळली नाही.

journal.window.speakers.owner.write.owner.voice.response.that.request.had.no.data.in = त्या विनंतीत कोणताही डेटा नव्हता.

journal.window.speakers.owner.write.owner.voice.response.that.segment.or.stream.couldn.t = तो भाग किंवा स्ट्रीम वापरता आला नाही.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.candidate.is.no.longer = वक्त्याबद्दलचे ते सुचवलेले आता जुने झाले आहे.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.couldn.t.run = तुमच्या कॉन्फिगर केलेल्या मालक ओळखीकडे लक्ष देण्याची गरज असल्यामुळे ती वक्ता कमांड चालवता आली नाही.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.didn.t.finish = ती वक्ता कमांड पूर्ण झाली नाही.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.review.couldn.t.be = ती वक्ता तपासणी लोड करता आली नाही.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.could.not.be = त्या वक्त्याच्या नमुन्याची डिस्कवरील पुराव्याशी पडताळणी करता आली नाही.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.does.not.have = त्या वक्त्याच्या नमुन्यात पुराव्याचे वैध हॅश नाहीत.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.has.unverified.audio = त्या वक्त्याच्या नमुन्यात पडताळणी न झालेला ऑडिओ पुरावा आहे.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.is.not.part = तो वक्त्याचा नमुना सक्रिय सुचवलेल्या आवाजाचा भाग नाही.

journal.window.speakers.owner.write.owner.voice.response.that.voice.couldn.t.be.updated = सध्या व्यस्त असल्यामुळे तो आवाज अपडेट करता आला नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.speakers.owner.write.owner.voice.response.there.s.no.saved.voice.to = पूर्ववत करण्यासाठी कोणताही सेव्ह केलेला आवाज नाही.

journal.window.speakers.quality.details = तपशील

journal.window.speakers.quality.progress.statements = { $count_quantity ->
    [one] { $count } लांब विधान
   *[other] { $count } लांब विधाने
}

journal.window.speakers.quality.segments.aside = { $count_quantity ->
    [one] { $count } भाग आत्तासाठी बाजूला ठेवला आहे.
   *[other] { $count } भाग आत्तासाठी बाजूला ठेवले आहेत.
}

journal.window.speakers.quality.segments.unchecked = { $count_quantity ->
    [one] { $count } भागातील नावे अजून तपासलेली नाहीत.
   *[other] { $count } भागांमधील नावे अजून तपासलेली नाहीत.
}

journal.window.speakers.quality.sentence.named = { $named_quantity ->
    [one] मागील { $days_quantity ->
        [one] { $days } दिवसात
       *[other] { $days } दिवसांत
    }, { $total_quantity ->
        [one] { $total } ओळीपैकी
       *[other] { $total } ओळींपैकी
    } { $named } ओळीला नाव आहे. कोणत्याही सुचवलेल्या नावाकडे लक्ष देण्याची गरज नाही.
   *[other] मागील { $days_quantity ->
        [one] { $days } दिवसात
       *[other] { $days } दिवसांत
    }, { $total_quantity ->
        [one] { $total } ओळीपैकी
       *[other] { $total } ओळींपैकी
    } { $named } ओळींना नावे आहेत. कोणत्याही सुचवलेल्या नावाकडे लक्ष देण्याची गरज नाही.
}

journal.window.speakers.quality.sentence.none = { $days_quantity ->
    [one] मागील { $days } दिवसात नाव देण्यासारख्या कोणत्याही ओळी नाहीत.
   *[other] मागील { $days } दिवसांत नाव देण्यासारख्या कोणत्याही ओळी नाहीत.
}

journal.window.speakers.quality.sentence.review = { $named_quantity ->
    [one] मागील { $days_quantity ->
        [one] { $days } दिवसात
       *[other] { $days } दिवसांत
    }, { $total_quantity ->
        [one] { $total } ओळीपैकी
       *[other] { $total } ओळींपैकी
    } { $named } ओळीला नाव आहे आणि { $review_quantity ->
        [one] { $review } ओळ तपासण्याची गरज आहे.
       *[other] { $review } ओळी तपासण्याची गरज आहे.
    }
   *[other] मागील { $days_quantity ->
        [one] { $days } दिवसात
       *[other] { $days } दिवसांत
    }, { $total_quantity ->
        [one] { $total } ओळीपैकी
       *[other] { $total } ओळींपैकी
    } { $named } ओळींना नावे आहेत आणि { $review_quantity ->
        [one] { $review } ओळ तपासण्याची गरज आहे.
       *[other] { $review } ओळी तपासण्याची गरज आहे.
    }
}

journal.window.speakers.sample.ordinal = नमुना { $sample_number }

journal.window.speakers.section.heading.ready.to.review = तपासण्यासाठी तयार

journal.window.speakers.segment.lines.named = { $total_quantity ->
    [one] नाव दिलेली ओळ: { $total } पैकी { $named }
   *[other] नाव दिलेल्या ओळी: { $total } पैकी { $named }
}

journal.window.speakers.segment.meeting.matching.prompt = { $count_quantity ->
    [one] या मीटिंगमधील { $count } नाव दिलेल्या वक्त्याचा आवाज अजून जुळवता येत नाही. काही वाक्ये नेमून दिल्यास पुढील मीटिंगसाठी आवाज जुळवणे अधिक अचूक होईल.
   *[other] या मीटिंगमधील { $count } नाव दिलेल्या वक्त्यांचे आवाज अजून जुळवता येत नाहीत. काही वाक्ये नेमून दिल्यास पुढील मीटिंगसाठी आवाज जुळवणे अधिक अचूक होईल.
}

journal.window.speakers.segment.review.badge = { $quantity ->
    [one] { $count } तपासण्यासाठी
   *[other] { $count } तपासण्यासाठी
}

journal.window.speakers.segment.speaker.count = { $count_quantity ->
    [one] { $count } वक्ता
   *[other] { $count } वक्ते
}

journal.window.speakers.segment.speakers = { $speakers_quantity ->
    [one] { $start_time } ते { $end_time }, { $speakers } वक्ता
   *[other] { $start_time } ते { $end_time }, { $speakers } वक्ते
}

journal.window.speakers.segment.speakers.and.review = { $speakers_quantity ->
    [one] { $start_time } ते { $end_time }, { $speakers } वक्ता, { $review_quantity ->
        [one] { $needs_review } तपासण्यासाठी
       *[other] { $needs_review } तपासण्यासाठी
    }
   *[other] { $start_time } ते { $end_time }, { $speakers } वक्ते, { $review_quantity ->
        [one] { $needs_review } तपासण्यासाठी
       *[other] { $needs_review } तपासण्यासाठी
    }
}

journal.window.speakers.segment.times = { $start_time } ते { $end_time }

journal.window.speakers.segment.visible.total = { $visible_quantity ->
    [one] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } पैकी { $visible }
   *[other] { $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } पैकी { $visible }
}

journal.window.speakers.segments.show.more = { $shown_quantity ->
    [one] आणखी भाग लोड करा ({ $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } पैकी { $shown })
   *[other] आणखी भाग लोड करा ({ $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } पैकी { $shown })
}

journal.window.speakers.sentences.visible.range = { $shown_quantity ->
    [one] वाक्ये ({ $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } पैकी { $shown })
   *[other] वाक्ये ({ $total_quantity ->
        [one] { $total }
       *[other] { $total }
    } पैकी { $shown })
}

journal.window.speakers.status.text.no.name.yet = अजून नाव नाही

journal.window.speakers.status.text.no.transcript = (ट्रान्सक्रिप्ट नाही)

journal.window.speakers.status.text.not.yet.named = नाव न दिलेला आवाज

journal.window.speakers.status.text.play.from.here = इथून प्ले करा

journal.window.speakers.status.text.set.aside = बाजूला ठेवलेले

journal.window.speakers.status.text.this.sample.isn.t.available = हा नमुना उपलब्ध नाही

journal.window.speakers.status.text.try.again = पुन्हा प्रयत्न करा

journal.window.speakers.status.text.unverified.evidence = पडताळणी न झालेला पुरावा

journal.window.speakers.text.loading.known.voices = माहीत असलेले आवाज लोड होत आहेत…

journal.window.speakers.text.loading.voice.quality = आवाजाची गुणवत्ता लोड होत आहे…

journal.window.speakers.text.loading.your.voice = तुमचा आवाज लोड होत आहे…

journal.window.speakers.tooltip.back.s = 5 से मागे

journal.window.speakers.tooltip.playback.speed = प्लेबॅक वेग

journal.window.speakers.visible.text.couldn.t.load.audio.the.file = ऑडिओ लोड करता आला नाही. फाइल गहाळ असू शकते किंवा तिच्या स्वरूपाला सपोर्ट नसेल

journal.window.speakers.visible.text.couldn.t.load.this.audio = हा ऑडिओ लोड करता आला नाही

journal.window.speakers.visible.text.loading = लोड होत आहे…

journal.window.speakers.visible.text.loading.new.voices = नाव न दिलेले आवाज लोड होत आहेत…

journal.window.speakers.visible.text.needs.review = तपासणी गरजेची

journal.window.speakers.visible.text.no.audio.file.available = कोणतीही ऑडिओ फाइल उपलब्ध नाही

journal.window.speakers.visible.text.no.sentences.match.this.filter = या फिल्टरशी एकही वाक्य जुळत नाही

journal.window.speakers.visible.text.not.yet.identified = अजून ओळख पटलेली नाही

journal.window.speakers.visible.text.owner.voiceprint = मालकाचा व्हॉइसप्रिंट

journal.window.speakers.visible.text.select.a.segment.from.the.list = वक्त्यांच्या नेमणुका तपासण्यासाठी सूचीमधून एक भाग निवडा

journal.window.speakers.visible.text.speakers.haven.t.been.identified.yet = वक्त्यांची ओळख अजून पटलेली नाही. आवाज जुळवणे सुधारण्यासाठी काही वाक्ये नेमून द्या.

journal.window.speakers.visible.text.unassigned = न नेमलेले

journal.window.speakers.visible.text.unknown.speaker = नाव न दिलेला आवाज

journal.window.speakers.voice.analysis.error = आवाजाचे पॅटर्न तपासता आले नाहीत: { $detail }

journal.window.speakers.who.conversations = { $count_quantity ->
    [one] हा आवाज 1 संभाषणात आला आहे. त्याला नाव दिल्याने तुमच्या जर्नलला तो पुन्हा ओळखायला मदत होते.
   *[other] हा आवाज { $count } संभाषणांमध्ये आला आहे. त्याला नाव दिल्याने तुमच्या जर्नलला तो पुन्हा ओळखायला मदत होते.
}

journal.window.speakers.who.create.named.person = "{ $person_name }" यांना नवीन व्यक्ती म्हणून जोडा

journal.window.speakers.who.evidence.meeting.notes = { $count_quantity ->
    [one] त्या दिवशीच्या तुमच्या मीटिंगच्या नोट्समध्ये
   *[other] त्यांपैकी { $count } दिवसांच्या तुमच्या मीटिंगच्या नोट्समध्ये
}

journal.window.speakers.who.evidence.on.screen = { $count_quantity ->
    [one] यांपैकी 1 संभाषणात स्क्रीनवर
   *[other] यांपैकी { $count } संभाषणांमध्ये स्क्रीनवर
}

journal.window.speakers.who.identify.confirm.first.name = होय, हे { $first_name } आहेत

journal.window.speakers.who.identify.preview.existing.voice = { $person_name } यांचा आवाज तुमच्या जर्नलमध्ये आधीच आहे. हा आवाज त्यांचा आणखी एक नमुना म्हणून ठेवला जाईल.

journal.window.speakers.who.identify.preview.heading = हा आवाज आता { $person_name } यांचा होईल

journal.window.speakers.who.identify.receipt.conversations = हा आवाज असलेल्या प्रत्येक संभाषणात आता { $person_name } हे नाव दिसेल.

journal.window.speakers.who.identify.receipt.heading = { $person_name } यांचा आवाज आता तुमच्या जर्नलमध्ये आहे

journal.window.speakers.who.keep.separate.decline = नाही, हे { $person_name } आहेत

journal.window.speakers.who.keep.separate.heading = { $person_name } यांच्यापेक्षा वेगळी व्यक्ती आहे का?

journal.window.speakers.who.keep.separate.reason = { $person_name } आधीच तुमच्या जर्नलमध्ये आहेत. ही दुसरी व्यक्ती असल्यास, दोघांना वेगळे ठेवले जाईल आणि कधीही एकत्र केले जाणार नाही.

journal.window.speakers.who.preview.fact.count = { $statements_quantity ->
    [one] { $conversations_quantity ->
        [one] { $conversations } संभाषणातील
       *[other] { $conversations } संभाषणांमधील
    } { $statements } विधान, सर्व तुमच्या जर्नलमध्ये. तुम्ही हे पूर्ववत करू शकता.
   *[other] { $conversations_quantity ->
        [one] { $conversations } संभाषणातील
       *[other] { $conversations } संभाषणांमधील
    } { $statements } विधाने, सर्व तुमच्या जर्नलमध्ये. तुम्ही हे पूर्ववत करू शकता.
}

journal.window.speakers.who.search.no.person = तुमच्या जर्नलमध्ये "{ $query }" शी जुळणारी कोणीही व्यक्ती नाही

journal.window.speakers.who.undo.partial.count = { $restored_quantity ->
    [one] पूर्ववत केल्याने या आवाजाचा काही भाग परत आला. { $restored } पूर्वीसारखे झाले; { $skipped_quantity ->
        [one] { $skipped }
       *[other] { $skipped }
    } तसेच राहिले. पुन्हा प्रयत्न करा.
   *[other] पूर्ववत केल्याने या आवाजाचा काही भाग परत आला. { $restored } पूर्वीसारखे झाले; { $skipped_quantity ->
        [one] { $skipped }
       *[other] { $skipped }
    } तसेच राहिले. पुन्हा प्रयत्न करा.
}

journal.window.speakers.who.voice.changed = तुम्ही हा आवाज उघडल्यापासून आवाजांची सूची बदलली आहे. "नाव न दिलेले आवाज" मध्ये हा आवाज आहे का ते पहा.

journal.window.speakers.window.explanation.couldn.t.load.known.voices = माहीत असलेले आवाज लोड करता आले नाहीत

journal.window.speakers.window.explanation.couldn.t.load.more.segments = आणखी भाग लोड करता आले नाहीत

journal.window.speakers.window.explanation.couldn.t.load.new.voices.right = सध्या नाव न दिलेले आवाज लोड करता आले नाहीत.

journal.window.speakers.window.explanation.couldn.t.refresh.review.showing.last = तपासणी रिफ्रेश करता आली नाही. शेवटची माहीत असलेली स्थिती दाखवत आहे.

journal.window.speakers.window.explanation.couldn.t.reload.segments.showing.the = भाग पुन्हा लोड करता आले नाहीत. शेवटी लोड केलेले भाग दाखवत आहे.

journal.window.speakers.window.explanation.look.for.new.voices = नाव न दिलेले आवाज शोधा

journal.window.speakers.window.explanation.looking.for.new.voices.waits.until = सध्या उघडलेल्या आवाजाचे काम पूर्ण होईपर्यंत नाव न दिलेले आवाज शोधणे थांबते.

journal.window.speakers.window.explanation.no.new.voices.are.waiting = कोणतेही नाव न दिलेले आवाज प्रतीक्षेत नाहीत.

journal.window.speakers.window.explanation.no.new.voices.are.waiting.check = कोणतेही नाव न दिलेले आवाज प्रतीक्षेत नाहीत. तुम्ही कधीही पुन्हा तपासू शकता.

journal.window.speakers.window.explanation.no.speaker.segments.found.for.this = या दिवसासाठी अजून वक्त्यांचे कोणतेही भाग आढळले नाहीत

journal.window.speakers.window.explanation.no.speakers.discovered.today = या दिवशी कोणतेही वक्ते आढळले नाहीत

journal.window.speakers.window.explanation.nothing.has.looked.for.new.voices = नाव न दिलेले आवाज अजून शोधलेले नाहीत.

journal.window.speakers.window.explanation.something.went.wrong.try.again = काहीतरी चुकले. पुन्हा प्रयत्न करा

journal.window.speakers.window.explanation.that.speaker.review.couldn.t.be = ती वक्ता तपासणी लोड करता आली नाही.

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any = या भागात कोणताही ऑडिओ नाही

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any.variant2 = या भागात काम करण्यासाठी अजून कोणतीही वाक्ये नाहीत

journal.window.speakers.window.state.text.attribution.confirmed = वक्त्याची पुष्टी झाली

journal.window.speakers.window.state.text.context.match = संदर्भाची जुळणी

journal.window.speakers.window.state.text.just.now = आत्ताच

journal.window.speakers.window.state.text.looking.for.new.voices = नाव न दिलेले आवाज शोधत आहे…

journal.window.speakers.window.state.text.only.speaker = एकमेव वक्ता

journal.window.speakers.window.state.text.setting.match = पार्श्वभूमीची जुळणी

journal.window.speakers.window.state.text.voice.match = आवाजाची जुळणी

journal.window.speakers.window.state.text.voice.profile.match = आवाजाच्या प्रोफाइलशी जुळणी

journal.window.speakers.window.state.text.you.assigned = तुम्ही नेमलेले

journal.window.speakers.window.state.text.you.confirmed = तुम्ही पुष्टी केलेले

journal.window.speakers.window.state.text.you.corrected = तुम्ही दुरुस्त केलेले

journal.window.speakers.window.state.text.you.identified = तुम्ही ओळखलेले

journal.window.speakers.wipe.error.not.utf8 = तुमच्या जर्नलमधील एक नाव वाचता येत नाही: { $path }

journal.window.speakers.wipe.error.path = तयार झालेल्या फाइलचा पाथ अयशस्वी: { $error }

journal.window.speakers.wipe.error.read = { $path } येथे तयार झालेल्या फाइलची डिरेक्टरी वाचता आली नाही: { $source }

journal.window.stats.accessible.name.day.token.activity.rollup = 30 दिवसांच्या टोकन ॲक्टिव्हिटीची एकत्रित बेरीज

journal.window.stats.accessible.name.generate.and.cogitate.comparison = विचारप्रक्रियेच्या ॲक्टिव्हिटीचा तपशील

journal.window.stats.accessible.name.model.token.activity.table = मॉडेल टोकन ॲक्टिव्हिटी तक्ता

journal.window.stats.accessible.name.provider.token.activity.table = प्रदाता टोकन ॲक्टिव्हिटी तक्ता

journal.window.stats.accessible.name.selected.token.day = निवडलेला टोकन दिवस

journal.window.stats.activities.accessible = ॲक्टिव्हिटी असलेल्या मागील 30 दिवसांतील प्रकारानुसार ॲक्टिव्हिटीची संख्या

journal.window.stats.activities.empty = अजून कोणताही ॲक्टिव्हिटी डेटा नाही

journal.window.stats.backlog.action.contrast = "आता प्रोसेस करा" ने बाकी काम पूर्ण होते; "वर्णन पुन्हा तयार करा" ने त्या दिवसाचे सारांश पुन्हा लिहिले जातात.

journal.window.stats.backlog.automatic = प्रोसेसिंग आपोआप सुरू राहते, सर्वात अलीकडच्या दिवसापासून.

journal.window.stats.backlog.catching.up = राहिलेले काम पूर्ण करत आहे

journal.window.stats.backlog.caught.up = तुमचे जर्नल अद्ययावत आहे.

journal.window.stats.backlog.details = प्रोसेसिंगचा तपशील

journal.window.stats.backlog.older.audio.count = { $quantity ->
    [one] मागील 30 दिवसांपूर्वीचा { $count } जुना ऑडिओ भाग अजून ट्रान्सक्राइब होण्याच्या प्रतीक्षेत आहे.
   *[other] मागील 30 दिवसांपूर्वीचे { $count } जुने ऑडिओ भाग अजून ट्रान्सक्राइब होण्याच्या प्रतीक्षेत आहेत.
}

journal.window.stats.backlog.older.waiting.count = { $quantity ->
    [one] मागील 30 दिवसांपूर्वीचा { $count } आयटम अजून सारांश लेखनाच्या प्रतीक्षेत आहे.
   *[other] मागील 30 दिवसांपूर्वीचे { $count } आयटम अजून सारांश लेखनाच्या प्रतीक्षेत आहेत.
}

journal.window.stats.backlog.process.now = आता प्रोसेस करा

journal.window.stats.backlog.queued = रांगेत आहे, सध्या काम सुरू आहे

journal.window.stats.backlog.reason.context.window = मॉडेलला एकाच वेळी वाचता येईल त्यापेक्षा सारांश मोठा होता

journal.window.stats.backlog.reason.retry = पूर्ण करता आले नाही, पुन्हा प्रयत्न केला जाईल

journal.window.stats.backlog.reason.sensed = घेतले आहे, अजून विचारप्रक्रिया झालेली नाही

journal.window.stats.backlog.reason.unattempted = अजून पाहिलेले नाही

journal.window.stats.backlog.redo.cancel = तसेच राहू द्या

journal.window.stats.backlog.redo.confirm = या दिवसाचे वर्णन पुन्हा लिहायचे का? तुमची रेकॉर्डिंग, ट्रान्सक्रिप्ट, वक्त्यांची लेबले आणि सेव्ह केलेले बदल तसेच राहतात. यामुळे तुम्ही निवडलेल्या मॉडेलने त्या दिवसाच्या ॲक्टिव्हिटी, अनुभव, इतर सारांश आणि दिवसाचा गोषवारा पुन्हा लिहिले जातात.

journal.window.stats.backlog.redo.confirm.day = { $day } चे वर्णन पुन्हा लिहायचे का? तुमची रेकॉर्डिंग, ट्रान्सक्रिप्ट, वक्त्यांची लेबले आणि सेव्ह केलेले बदल तसेच राहतात. यामुळे तुम्ही निवडलेल्या मॉडेलने त्या दिवसाच्या ॲक्टिव्हिटी, अनुभव, इतर सारांश आणि दिवसाचा गोषवारा पुन्हा लिहिले जातात.

journal.window.stats.backlog.redo.confirm.day.own.key = { $day } चे वर्णन पुन्हा लिहायचे का? तुमची रेकॉर्डिंग, ट्रान्सक्रिप्ट, वक्त्यांची लेबले आणि सेव्ह केलेले बदल तसेच राहतात. यामुळे तुम्ही निवडलेल्या मॉडेलने त्या दिवसाच्या ॲक्टिव्हिटी, अनुभव, इतर सारांश आणि दिवसाचा गोषवारा पुन्हा लिहिले जातात, ज्यामुळे तुमच्या प्रदात्याकडून अतिरिक्त शुल्क लागू शकते.

journal.window.stats.backlog.remaining.count = { $quantity ->
    [one] { $count } पायरी बाकी
   *[other] { $count } पायऱ्या बाकी
}

journal.window.stats.backlog.repair.fallback = प्रोसेसिंगची एक पायरी पुन्हा पुन्हा अयशस्वी होत आहे. पुन्हा प्रयत्न करा

journal.window.stats.backlog.scope = मागील 30 दिवस

journal.window.stats.backlog.stuck.badge = अडकले आहे

journal.window.stats.backlog.stuck.description = हे दिवस आपोआप पूर्ण होऊ शकले नाहीत. प्रत्येक दिवस त्याची सध्याची स्थिती दाखवतो.

journal.window.stats.backlog.stuck.heading = मदतीची गरज असलेले दिवस

journal.window.stats.backlog.unfinished.multiple.days = { $quantity ->
    [one] { $count } ॲक्टिव्हिटी पूर्ण प्रोसेस करता आली नाही. सर्वात जुनी तारीख: { $oldest_day } →
   *[other] { $count } ॲक्टिव्हिटी पूर्ण प्रोसेस करता आल्या नाहीत. सर्वात जुनी तारीख: { $oldest_day } →
}

journal.window.stats.backlog.unfinished.one.day = { $quantity ->
    [one] { $oldest_day } ची एक ॲक्टिव्हिटी पूर्ण प्रोसेस करता आली नाही →
   *[other] { $oldest_day } च्या { $count } ॲक्टिव्हिटी पूर्ण प्रोसेस करता आल्या नाहीत →
}

journal.window.stats.backlog.unknown = तुमचे जर्नल सध्या अद्ययावत आहे की नाही हे स्पष्ट नाही.

journal.window.stats.backlog.waiting.count = { $quantity ->
    [one] तुमच्या जर्नलमधील { $count } आयटम अजून सारांश लेखनाच्या प्रतीक्षेत आहे.
   *[other] तुमच्या जर्नलमधील { $count } आयटम अजून सारांश लेखनाच्या प्रतीक्षेत आहेत.
}

journal.window.stats.backlog.work.remaining = बाकी काम

journal.window.stats.button.label.cached = कॅशे केलेले

journal.window.stats.button.label.model = मॉडेल

journal.window.stats.button.label.provider = प्रदाता

journal.window.stats.button.label.requests = विनंत्या

journal.window.stats.button.label.token.share = टोकन वाटा

journal.window.stats.button.label.tokens = टोकन

journal.window.stats.chart.categories.caption = { $day }: { $total } ({ $categories })

journal.window.stats.chart.category.value = { $name }: { $count }

journal.window.stats.chart.date = { $day } { $month }

journal.window.stats.chart.empty = डेटा उपलब्ध नाही

journal.window.stats.chart.hours.accessible = दररोजचा ऑडिओ आणि स्क्रीनचा वेळ दाखवणारा बार चार्ट

journal.window.stats.chart.hours.audio = ऑडिओ

journal.window.stats.chart.hours.caption = { $day }: { $total } ता (ऑडिओ: { $audio } ता, स्क्रीन: { $screen } ता)

journal.window.stats.chart.hours.caption.disk = { $day }: { $total } ता (ऑडिओ: { $audio } ता, स्क्रीन: { $screen } ता), डिस्क: { $storage }

journal.window.stats.chart.hours.empty.detail = अजून ऑडिओ किंवा स्क्रीन ॲक्टिव्हिटी नाही

journal.window.stats.chart.hours.empty.heading = अजून ॲक्टिव्हिटी नाही

journal.window.stats.chart.hours.screen = स्क्रीन

journal.window.stats.chart.hours.tip = { $day }: ऑडिओ: { $audio } ता, स्क्रीन: { $screen } ता

journal.window.stats.chart.hours.tip.disk = { $day }: ऑडिओ: { $audio } ता, स्क्रीन: { $screen } ता, डिस्क: { $storage }

journal.window.stats.chart.hours.value = { $hours } ता

journal.window.stats.chart.inspection.caption = दिवस{ $slot1 }

journal.window.stats.chart.inspection.empty = { $day }: 0

journal.window.stats.chart.inspection.label = दिवस

journal.window.stats.chart.other = इतर

journal.window.stats.day.state.unknown = स्थिती उपलब्ध नाही

journal.window.stats.empty.processing.link = { $heading_start }अजून आकडेवारी नाही. { $heading_end }प्रोसेसिंगची स्थिती तपासण्यासाठी { $health_start }सिस्टमची स्थिती{ $health_end } पहा.

journal.window.stats.empty.processing.status.link = { $heading_start }अजून आकडेवारी नाही. { $heading_end }प्रोसेसिंग तपासण्यासाठी { $health_start }स्थिती{ $health_end } पहा.

journal.window.stats.facets.accessible = ॲक्टिव्हिटी असलेल्या मागील 30 दिवसांतील पैलूनुसार ॲक्टिव्हिटीची संख्या

journal.window.stats.facets.empty = अजून पैलू डेटा नाही

journal.window.stats.facets.unassigned = न नेमलेले

journal.window.stats.heatmap.accessible = आठवड्यातील वार आणि तासानुसार ॲक्टिव्हिटी दाखवणारा ॲक्टिव्हिटी हीटमॅप

journal.window.stats.heatmap.cell = { $day }{ $slot1 }{ $hour }{ $slot2 }·{ $slot3 }{ $activity }

journal.window.stats.heatmap.cell.inactive = { $day } { $hour } · ॲक्टिव्हिटी नाही

journal.window.stats.heatmap.hour.am = { $hour }{ $slot1 }am

journal.window.stats.heatmap.hour.pm = { $hour }{ $slot1 }pm

journal.window.stats.heatmap.midnight = 12 am

journal.window.stats.heatmap.narrow.empty = चार्ट दाखवण्यासाठी अजून ॲक्टिव्हिटी नाही.

journal.window.stats.heatmap.narrow.peak.both = कामाच्या दिवसांत तुमचा सर्वाधिक व्यस्त तास सुमारे { $weekday_hour } आणि वीकेंडला सुमारे { $weekend_hour } असतो. तासानुसार ग्रिडसाठी मोठी स्क्रीन लागते.

journal.window.stats.heatmap.narrow.peak.weekday = कामाच्या दिवसांत तुमचा सर्वाधिक व्यस्त तास सुमारे { $weekday_hour } असतो. तासानुसार ग्रिडसाठी मोठी स्क्रीन लागते.

journal.window.stats.heatmap.narrow.peak.weekend = वीकेंडला तुमचा सर्वाधिक व्यस्त तास सुमारे { $weekend_hour } असतो. तासानुसार ग्रिडसाठी मोठी स्क्रीन लागते.

journal.window.stats.heatmap.noon = 12 pm

journal.window.stats.heatmap.six.am = 6 am

journal.window.stats.heatmap.six.pm = 6 pm

journal.window.stats.page.heading.stats = आकडेवारी

journal.window.stats.pending.stats = तुमची आकडेवारी अजून तयार नाही. थोड्या वेळाने पुन्हा पहा.

journal.window.stats.progress.audio = ऑडिओ प्रोसेसिंग

journal.window.stats.progress.count.pending = { $quantity ->
    [one] { $count } बाकी
   *[other] { $count } बाकी
}

journal.window.stats.progress.count.processed = { $quantity ->
    [one] { $count } प्रोसेस झाला
   *[other] { $count } प्रोसेस झाले
}

journal.window.stats.read.failure.retry = आकडेवारी लोड करता आली नाही. हा व्ह्यू रिफ्रेश करण्यासाठी पुन्हा प्रयत्न करा. { $retry_start }पुन्हा प्रयत्न करा{ $retry_end }

journal.window.stats.refresh = रिफ्रेश करा

journal.window.stats.refresh.checked = आत्ताच तपासले

journal.window.stats.reprocess.saved = विनंती सेव्ह झाली.

journal.window.stats.reprocess.unconfirmed = त्या विनंतीची पुष्टी करता आली नाही. पुन्हा प्रयत्न करा.

journal.window.stats.response.invalid.day.detail = अवैध तारखेचे स्वरूप

journal.window.stats.response.invalid.day.error = तो दिवस वापरता आला नाही.

journal.window.stats.response.invalid.month.detail = महिना फॉरमॅट अवैध आहे, अपेक्षित स्वरूप { $slot1 }

journal.window.stats.response.invalid.month.error = तो महिना वापरता आला नाही.

journal.window.stats.response.read.failed.error = ती फाइल वाचता आली नाही.

journal.window.stats.response.read.stats.detail = आकडेवारीचा डेटा वाचता आला नाही

journal.window.stats.response.read.token.detail = टोकन डेटा वाचता आला नाही

journal.window.stats.schema.regeneration.admin = ही आकडेवारी जुन्या स्वरूपात तयार केली गेली होती. तुमचे जर्नल ज्या Mac वर चालते त्यावरील journal ॲपच्या journal मेनूमधून ॲडमिन टर्मिनल उघडा आणि पुन्हा तयार करण्यासाठी { $command } चालवा.

journal.window.stats.schema.regeneration.terminal = ही आकडेवारी जुन्या स्वरूपात तयार केली गेली होती. पुन्हा तयार करण्यासाठी { $command } चालवा.

journal.window.stats.section.heading.activities = ॲक्टिव्हिटी

journal.window.stats.section.heading.activity.heatmap.since.your.journal.began = ॲक्टिव्हिटी हीटमॅप (तुमचे जर्नल सुरू झाल्यापासून)

journal.window.stats.section.heading.audio.and.screen.hours.in.your = दररोजचे ऑडिओ आणि स्क्रीन तास, दोन्ही एकत्र असल्यास दोन्ही मोजून

journal.window.stats.section.heading.facets = पैलू

journal.window.stats.section.heading.selected.day = निवडलेला दिवस

journal.window.stats.section.heading.token.activity.last.days = टोकन ॲक्टिव्हिटी (मागील 30 दिवस)

journal.window.stats.tokens.cached.count = { $quantity ->
    [one] { $count } कॅशे केलेले
   *[other] { $count } कॅशे केलेली
}

journal.window.stats.tokens.day.error = या दिवसासाठी टोकन ॲक्टिव्हिटी उपलब्ध नाही.

journal.window.stats.tokens.empty = या दिवशी टोकन ॲक्टिव्हिटी नाही.

journal.window.stats.tokens.exact.ids = अचूक मॉडेल ID

journal.window.stats.tokens.index.error = 30 दिवसांचा इतिहास उपलब्ध नाही. निवडलेला दिवस अजून उपलब्ध आहे.

journal.window.stats.tokens.kind.cogitate = विचारप्रक्रियेच्या फेऱ्या (जुन्या स्वरूपात)

journal.window.stats.tokens.kind.generate = विचारप्रक्रियेच्या फेऱ्या

journal.window.stats.tokens.model.single = या दिवशी एकच मॉडेल:{ $slot1 }{ $model }.

journal.window.stats.tokens.model.single.unnamed = या दिवशी एकच मॉडेल, नाव दिलेले नाही.

journal.window.stats.tokens.model.single.with.provider = या दिवशी एकच मॉडेल:{ $slot1 }{ $model }, प्रदाता:{ $slot2 }{ $provider }.

journal.window.stats.tokens.models.empty = या दिवशी कोणतेही मॉडेल नाही.

journal.window.stats.tokens.provider.single = या दिवशी एकच प्रदाता:{ $slot1 }{ $provider }.

journal.window.stats.tokens.provider.single.unnamed = या दिवशी एकच प्रदाता, नाव दिलेले नाही.

journal.window.stats.tokens.provider.unnamed = प्रदात्याचे नाव दिलेले नाही

journal.window.stats.tokens.providers.empty = या दिवशी कोणताही प्रदाता नाही.

journal.window.stats.tokens.request.count = { $quantity ->
    [one] { $count } विनंती
   *[other] { $count } विनंत्या
}

journal.window.stats.tokens.rollup.count = { $quantity ->
    [one] { $day }: { $count } टोकन
   *[other] { $day }: { $count } टोकन
}

journal.window.stats.tokens.rollup.peak = { $quantity ->
    [one] कमाल: { $count } टोकन
   *[other] कमाल: { $count } टोकन
}

journal.window.stats.tokens.share = दिवसाच्या टोकनपैकी { $percent }%

journal.window.stats.tokens.token.count = { $quantity ->
    [one] { $count } टोकन
   *[other] { $count } टोकन
}

journal.window.stats.totals.audio = ऑडिओ तास

journal.window.stats.totals.days = एकूण दिवस

journal.window.stats.totals.days.unit = दिवस

journal.window.stats.totals.disk = तुमच्या दिवसांचा आकार

journal.window.stats.totals.disk.unit = डिस्कवर

journal.window.stats.totals.hours.unit = तास

journal.window.stats.totals.screen = स्क्रीन तास

journal.window.stats.totals.tokens = एकूण टोकन

journal.window.stats.totals.tokens.unit = टोकन

journal.window.stats.try.again = पुन्हा प्रयत्न करा

journal.window.stats.visible.text.loading.dashboard.data = डॅशबोर्ड डेटा लोड होत आहे…

journal.window.stats.visible.text.loading.token.activity = टोकन ॲक्टिव्हिटी लोड होत आहे…

journal.window.stats.visible.text.models = मॉडेल

journal.window.stats.visible.text.providers = प्रदाते

journal.window.stats.visible.text.since.your.journal.began = तुमचे जर्नल सुरू झाल्यापासून

journal.window.stats.visible.text.the.chart.shows.the.daily.summary = चार्ट दैनंदिन सारांश दाखवतो. निवडलेल्या दिवसाच्या एकूण संख्येत सर्वात अलीकडच्या नोंदींचा समावेश असल्याने त्या चार्टपेक्षा थोड्या वेगळ्या दिसू शकतात.

journal.window.stats.visible.text.the.last.days.split.two.ways = ॲक्टिव्हिटी असलेल्या मागील 30 दिवसांतील ॲक्टिव्हिटीची संख्या, आधी पैलूनुसार आणि नंतर प्रकारानुसार

journal.window.thinking.accessible.name.provider = प्रदाता

journal.window.thinking.accessible.name.provider.choices = प्रदात्याचे पर्याय

journal.window.thinking.accessible.name.show.the.last = मागील कालावधी दाखवा

journal.window.thinking.accessible.name.thinking.options = विचारप्रक्रियेचे पर्याय

journal.window.thinking.accessible.name.thoughts.per.hour.chart.use.the = तासानुसार विचारांचा चार्ट. प्रत्येक बार वाचण्यासाठी बाण की वापरा.

journal.window.thinking.brain.action.local.setup = लोकल सेटअप उघडा

journal.window.thinking.brain.action.open.thinking = विचारप्रक्रिया उघडा

journal.window.thinking.brain.age.d = { $age } दि

journal.window.thinking.brain.age.h = { $age } ता

journal.window.thinking.brain.age.m = { $age } मि

journal.window.thinking.brain.age.s = { $age } से

journal.window.thinking.brain.cant.run.local = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल विचारप्रक्रिया चालू शकत नाही

journal.window.thinking.brain.register.mismatch = सेवेचे मोजलेले मूल्य{ $slot1 }{ $register }{ $slot2 }तिच्या जाहीर मूल्याशी जुळत नाही

journal.window.thinking.brain.unsupported = गोपनीय प्रोसेसिंग अजून Windows वर नाही

journal.window.thinking.budget.choice.tokens = { $token_budget } टोकन

journal.window.thinking.budget.endpoint.current = विचारप्रक्रियेसाठी जागा { $token_budget }

journal.window.thinking.budget.key.current = विचारप्रक्रियेची मर्यादा { $token_budget }

journal.window.thinking.button.label.cancel = रद्द करा

journal.window.thinking.button.label.check.again = पुन्हा तपासा

journal.window.thinking.button.label.check.setup = सेटअप तपासा →

journal.window.thinking.button.label.check.this.key = ही की तपासा →

journal.window.thinking.button.label.choose.claude = Claude निवडा

journal.window.thinking.button.label.choose.gemini = Gemini निवडा

journal.window.thinking.button.label.choose.gpt = GPT निवडा

journal.window.thinking.button.label.clear.endpoint = एंडपॉइंट काढून टाका

journal.window.thinking.button.label.clear.key = की काढून टाका

journal.window.thinking.button.label.close = बंद करा

journal.window.thinking.button.label.days = 7 दिवस

journal.window.thinking.button.label.days.variant2 = 30 दिवस

journal.window.thinking.button.label.hours = 24 तास

journal.window.thinking.button.label.instructions = सूचना

journal.window.thinking.button.label.output = आउटपुट

journal.window.thinking.button.label.run.log = फेऱ्यांचा लॉग

journal.window.thinking.button.label.runs = फेऱ्या

journal.window.thinking.button.label.save.endpoint = एंडपॉइंट सेव्ह करा

journal.window.thinking.button.label.setup = सेटअप

journal.window.thinking.button.label.thinking = ‹ विचारप्रक्रिया

journal.window.thinking.button.label.thoughts.per.hour = तासानुसार विचार

journal.window.thinking.button.label.try.again = पुन्हा प्रयत्न करा

journal.window.thinking.button.label.try.starting.local.again = लोकल पुन्हा सुरू करून पहा

journal.window.thinking.button.label.turn.on.local = लोकल चालू करा

journal.window.thinking.byo.clear.key.confirm.action = की काढून टाका

journal.window.thinking.byo.clear.key.confirm.body = तुमच्या जर्नलमधून सेव्ह केलेली { $provider } की मिटवते आणि तुम्ही दुसरी की जोडेपर्यंत किंवा वेगळा सेटअप निवडेपर्यंत नवीन विचारप्रक्रिया पॉज करते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व तसेच राहते, आणि यामुळे { $provider } कडील कीचा ॲक्सेस काढून घेतला जात नाही.

journal.window.thinking.byo.clear.key.confirm.cancel = की ठेवा

journal.window.thinking.byo.clear.key.confirm.title = तुमची { $provider } की काढून टाकायची का?

journal.window.thinking.chatgpt.account.signed.in = { $account_email } म्हणून ChatGPT मध्ये साइन इन केले आहे

journal.window.thinking.chatgpt.model.lightness = दररोजच्या जर्नल सारांशांसाठी छोटे आणि जलद मॉडेल चांगले काम करते आणि त्यामुळे तुमचा वापर जास्त काळ पुरतो. मॉडेलला जास्त वेळ विचार करू देण्याचा ट्यूनिंग पर्याय डीफॉल्टनुसार बंद असतो.

journal.window.thinking.chatgpt.signout.confirm.action = साइन आउट करा

journal.window.thinking.chatgpt.signout.confirm.body = यामुळे तुम्ही पुन्हा साइन इन करेपर्यंत किंवा वेगळा सेटअप निवडेपर्यंत विचारप्रक्रिया पॉज राहते. तुमची ChatGPT जोडणी पुन्हा साइन इन करण्यासाठी तयार राहते आणि तुमच्या जर्नलमध्ये आधीच असलेले सर्व तसेच राहते.

journal.window.thinking.chatgpt.signout.confirm.cancel = साइन इन केलेलेच ठेवा

journal.window.thinking.chatgpt.signout.confirm.title = ChatGPT मधून साइन आउट करायचे का?

journal.window.thinking.chatgpt.store.unavailable = तुमचे जर्नल सध्या त्याचे ChatGPT साइन-इन उघडू शकत नाही. पुन्हा प्रयत्न करण्यासाठी हे पेज पुन्हा लोड करा. ही समस्या कायम राहिल्यास, तुमच्या जर्नलच्या कॉम्प्युटरवरील की स्टोअर (जसे linux वर कीरिंग) सुरू आणि अनलॉक असल्याची खात्री करा.

journal.window.thinking.chatgpt.training = वैयक्तिक ChatGPT प्लॅनवर, तुमचे जर्नल जे पाठवते ते OpenAI स्वतःचे AI प्रशिक्षित करण्यासाठी वापरू शकते. तुम्ही { $controls_start }ChatGPT च्या डेटा नियंत्रणांमध्ये{ $controls_end } "Improve the model for everyone" बंद करू शकता, पण ते यासारख्या ॲप्सना लागू होते की नाही हे OpenAI सांगत नाही.

journal.window.thinking.chatgpt.unlink.confirm.action = खात्याची लिंक काढा

journal.window.thinking.chatgpt.unlink.confirm.body = विचारप्रक्रिया पॉज करते आणि तुम्ही पुन्हा साइन इन करण्यापूर्वी थांबलात तरीही तुमच्या ChatGPT खात्याची लिंक लगेच काढते. पुन्हा साइन इन करण्यासाठी लिंक तयार ठेवायची असल्यास त्याऐवजी "साइन आउट करा" वापरा.

journal.window.thinking.chatgpt.unlink.confirm.body.inactive = तुम्ही पुन्हा साइन इन करण्यापूर्वी थांबलात तरीही तुमच्या ChatGPT खात्याची लिंक लगेच काढते. पुन्हा साइन इन करण्यासाठी लिंक तयार ठेवायची असल्यास त्याऐवजी "साइन आउट करा" वापरा.

journal.window.thinking.chatgpt.unlink.confirm.body.signed.out = तुम्ही पुन्हा साइन इन करण्यापूर्वी थांबलात तरीही तुमच्या ChatGPT खात्याची लिंक लगेच काढते.

journal.window.thinking.chatgpt.unlink.confirm.cancel = लिंक केलेले ठेवा

journal.window.thinking.chatgpt.unlink.confirm.title = या ChatGPT खात्याची लिंक काढायची का?

journal.window.thinking.column.heading.hour = तास

journal.window.thinking.column.heading.older.days = जुने दिवस

journal.window.thinking.column.heading.recent.days = अलीकडचे दिवस

journal.window.thinking.column.heading.thoughts = विचार

journal.window.thinking.confidential.attestation.checked = गोपनीय प्रोसेसिंग तयार आहे · संपर्क: { $checked_at }

journal.window.thinking.confidential.attestation.failed.detail.legacy = { $attestation_detail }

journal.window.thinking.confidential.off.body.chatgpt.local.speech = नवीन विचारप्रक्रिया तुमच्या ChatGPT खात्यावर परत जाते, आणि लोकल स्पीच उपलब्ध असताना ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर परत येते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.chatgpt.no.speech = नवीन विचारप्रक्रिया तुमच्या ChatGPT खात्यावर परत जाते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.chatgpt.pause.speech = नवीन विचारप्रक्रिया तुमच्या ChatGPT खात्यावर परत जाते, आणि गोपनीय प्रोसेसिंग पुन्हा चालू होईपर्यंत किंवा लोकल स्पीच उपलब्ध होईपर्यंत ऑडिओ ट्रान्सक्रिप्शन पॉज होते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.dynamic.chatgpt = नवीन विचारप्रक्रिया तुमच्या ChatGPT खात्यावर परत जाते. { $speech_clause } तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.dynamic.endpoint = नवीन विचारप्रक्रिया तुमच्या कस्टम एंडपॉइंटवर परत जाते. { $speech_clause } तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.dynamic.key = नवीन विचारप्रक्रिया तुमच्या { $provider } कीवर परत जाते. { $speech_clause } तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.dynamic.local = नवीन विचारप्रक्रिया तुमच्या लोकल मॉडेलवर परत जाते. { $speech_clause } तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.dynamic.pause = तुम्ही विचार करण्याची दुसरी पद्धत निवडेपर्यंत नवीन विचारप्रक्रिया पॉज होते. { $speech_clause } तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.endpoint.local.speech = नवीन विचारप्रक्रिया तुमच्या कस्टम एंडपॉइंटवर परत जाते, आणि लोकल स्पीच उपलब्ध असताना ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर परत येते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.endpoint.no.speech = नवीन विचारप्रक्रिया तुमच्या कस्टम एंडपॉइंटवर परत जाते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.endpoint.pause.speech = नवीन विचारप्रक्रिया तुमच्या कस्टम एंडपॉइंटवर परत जाते, आणि गोपनीय प्रोसेसिंग पुन्हा चालू होईपर्यंत किंवा लोकल स्पीच उपलब्ध होईपर्यंत ऑडिओ ट्रान्सक्रिप्शन पॉज होते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.key.local.speech = नवीन विचारप्रक्रिया तुमच्या { $provider } कीवर परत जाते, आणि लोकल स्पीच उपलब्ध असताना ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर परत येते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.key.no.speech = नवीन विचारप्रक्रिया तुमच्या { $provider } कीवर परत जाते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.key.pause.speech = नवीन विचारप्रक्रिया तुमच्या { $provider } कीवर परत जाते, आणि गोपनीय प्रोसेसिंग पुन्हा चालू होईपर्यंत किंवा लोकल स्पीच उपलब्ध होईपर्यंत ऑडिओ ट्रान्सक्रिप्शन पॉज होते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.local.local.speech = नवीन विचारप्रक्रिया तुमच्या लोकल मॉडेलवर परत जाते, आणि लोकल स्पीच उपलब्ध असताना ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर परत येते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.local.no.speech = नवीन विचारप्रक्रिया तुमच्या लोकल मॉडेलवर परत जाते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.local.pause.speech = नवीन विचारप्रक्रिया तुमच्या लोकल मॉडेलवर परत जाते, आणि गोपनीय प्रोसेसिंग पुन्हा चालू होईपर्यंत किंवा लोकल स्पीच उपलब्ध होईपर्यंत ऑडिओ ट्रान्सक्रिप्शन पॉज होते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.pause.local.speech = तुम्ही विचार करण्याची दुसरी पद्धत निवडेपर्यंत नवीन विचारप्रक्रिया पॉज होते, आणि लोकल स्पीच उपलब्ध असताना ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर परत येते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.pause.no.speech = तुम्ही विचार करण्याची दुसरी पद्धत निवडेपर्यंत नवीन विचारप्रक्रिया पॉज होते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.body.pause.pause.speech = तुम्ही मॉडेल निवडेपर्यंत किंवा गोपनीय प्रोसेसिंग पुन्हा चालू करेपर्यंत नवीन विचारप्रक्रिया पॉज होते, आणि गोपनीय प्रोसेसिंग पुन्हा चालू होईपर्यंत किंवा लोकल स्पीच उपलब्ध होईपर्यंत ऑडिओ ट्रान्सक्रिप्शन पॉज होते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व जसे आहे तसेच राहते. येथे हे बंद केल्याने सेवा पोर्टलमध्ये काहीही बदलत नाही.

journal.window.thinking.confidential.off.confirm.action.endpoint = बंद करा आणि कस्टम एंडपॉइंट वापरा

journal.window.thinking.confidential.off.confirm.action.local = बंद करा आणि लोकल मॉडेल वापरा

journal.window.thinking.confidential.off.confirm.action.pause = बंद करा आणि विचारप्रक्रिया पॉज करा

journal.window.thinking.confidential.off.confirm.action.provider = बंद करा आणि { $provider } वापरा

journal.window.thinking.confidential.off.confirm.keep = चालू ठेवा

journal.window.thinking.confidential.off.confirm.title = गोपनीय प्रोसेसिंग बंद करायचे का?

journal.window.thinking.confidential.off.receipt.chatgpt = गोपनीय प्रोसेसिंग बंद आहे. नवीन विचारप्रक्रिया तुमचे ChatGPT खाते वापरते.

journal.window.thinking.confidential.off.receipt.endpoint = गोपनीय प्रोसेसिंग बंद आहे. नवीन विचारप्रक्रिया तुमचा कस्टम एंडपॉइंट वापरते.

journal.window.thinking.confidential.off.receipt.key = गोपनीय प्रोसेसिंग बंद आहे. नवीन विचारप्रक्रिया तुमची { $provider } की वापरते.

journal.window.thinking.confidential.off.receipt.local = गोपनीय प्रोसेसिंग बंद आहे. नवीन विचारप्रक्रिया तुमचे लोकल मॉडेल वापरते.

journal.window.thinking.confidential.off.receipt.pause = गोपनीय प्रोसेसिंग बंद आहे. तुम्ही मॉडेल निवडेपर्यंत विचारप्रक्रिया पॉज आहे.

journal.window.thinking.confidential.off.speech.clause.manual = तुम्ही ट्रान्सक्रिप्शन सेटिंग्जमध्ये { $language } स्पीच फाइल इंस्टॉल करेपर्यंत { $language } ट्रान्सक्रिप्शन प्रतीक्षेत राहील.

journal.window.thinking.confidential.off.speech.clause.metered = तुमच्या जर्नलचा कॉम्प्युटर मीटर केलेल्या कनेक्शनवर असताना { $language } ट्रान्सक्रिप्शन प्रतीक्षेत राहील, किंवा तुम्ही ट्रान्सक्रिप्शन सेटिंग्जमध्ये डाउनलोड सुरू करू शकता.

journal.window.thinking.confidential.off.speech.clause.needs.setup = तुम्ही ट्रान्सक्रिप्शन सेटिंग्जमध्ये { $language } स्पीच सेटअप पूर्ण करेपर्यंत { $language } भाषेवर सेट केलेली रेकॉर्डिंग प्रतीक्षेत राहतील.

journal.window.thinking.confidential.off.speech.clause.ready = ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर परत येते.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor = इंस्टॉल केलेल्या { $language } स्पीच फाइल वापरून ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर परत येते.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor.update.failed = इंस्टॉल केलेल्या { $language } स्पीच फाइल वापरून ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर परत येते. एक अपडेट पूर्ण होऊ शकले नाही; पुन्हा प्रयत्न करण्यासाठी ट्रान्सक्रिप्शन सेटिंग्ज उघडा.

journal.window.thinking.confidential.off.speech.clause.suppressed = या जर्नलसाठी त्या स्पीच फाइल बंद केलेल्या असल्यामुळे { $language } भाषेवर सेट केलेली रेकॉर्डिंग प्रतीक्षेत राहतील.

journal.window.thinking.confidential.off.speech.clause.unknown = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल { $language } स्पीच फाइल तयार आहेत की नाही याची खात्री करता आली नाही, त्यामुळे ते तपासले जाईपर्यंत { $language } भाषेवर सेट केलेली रेकॉर्डिंग प्रतीक्षेत राहू शकतात.

journal.window.thinking.confidential.off.speech.clause.unknown.generic = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल स्पीच फाइल तयार आहेत की नाही याची खात्री करता आली नाही, त्यामुळे ते तपासले जाईपर्यंत रेकॉर्डिंग प्रतीक्षेत राहू शकतात.

journal.window.thinking.confidential.off.speech.clause.unsupported.host = तुमच्या जर्नलचा कॉम्प्युटर { $language } लोकली ट्रान्सक्राइब करू शकत नसल्यामुळे { $language } भाषेवर सेट केलेली रेकॉर्डिंग प्रतीक्षेत राहतील.

journal.window.thinking.confidential.off.speech.clause.unsupported.language = { $language } ट्रान्सक्रिप्शन उपलब्ध नाही, त्यामुळे { $language } भाषेवर सेट केलेली रेकॉर्डिंग प्रतीक्षेत राहतील.

journal.window.thinking.confidential.off.speech.clause.will.download.model.only = ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर परत येते, जो { $language } भाषेवर सेट केलेल्या प्रतीक्षेत असलेल्या किंवा नवीन रेकॉर्डिंगसाठी सुमारे { $model_size } च्या { $language } मॉडेल फाइल आणि लोकल स्पीच हेल्पर डाउनलोड करेल.

journal.window.thinking.confidential.off.speech.clause.will.download.total = ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर परत येते, जो { $language } भाषेवर सेट केलेल्या प्रतीक्षेत असलेल्या किंवा नवीन रेकॉर्डिंगसाठी सुमारे { $total_size } च्या { $language } स्पीच फाइल डाउनलोड करेल.

journal.window.thinking.confidential.off.speech.clause.will.use.installed = ऑडिओ ट्रान्सक्रिप्शन तुमच्या जर्नलच्या कॉम्प्युटरवर परत येते, आणि अतिरिक्त डाउनलोडशिवाय { $language } भाषेसाठी आधीच असलेल्या स्पीच फाइल वापरल्या जातील.

journal.window.thinking.confidential.open.portal = सेवा पोर्टल उघडा

journal.window.thinking.confidential.setup.status.heading = स्थिती

journal.window.thinking.confidential.setup.trust.heading = तुमचा डेटा कसा हाताळला जातो

journal.window.thinking.confidential.status.unreachable = संपर्क होत नाही

journal.window.thinking.copy.a.chatgpt.usage.limit.was.reached = ChatGPT वापराची मर्यादा गाठली गेली आहे. ChatGPT सेटिंग्जमध्ये वापर आणि ॲप मर्यादा तपासा.

journal.window.thinking.copy.a.model.is.running.on.your = तुमच्या जर्नलच्या कॉम्प्युटरवर एक मॉडेल सुरू आहे.

journal.window.thinking.copy.a.model.on.your.device = तुमच्या डिव्हाइसवरील मॉडेल

journal.window.thinking.copy.a.provider = प्रदाता

journal.window.thinking.copy.a.saved.key = सेव्ह केलेली की

journal.window.thinking.copy.active = सक्रिय

journal.window.thinking.copy.another.sign.in.finished.first = दुसरे साइन-इन आधी पूर्ण झाले.

journal.window.thinking.copy.any.openai.compatible.url.your.server = कोणताही OpenAI-सुसंगत URL. तुमचा सर्व्हर, तुमचे नियम.

journal.window.thinking.copy.available = उपलब्ध

journal.window.thinking.copy.bring.your.own.model.sol.pbc = तुमचे स्वतःचे मॉडेल वापरा. { $slot1 } कधीही या मार्गात नसते. तुमची की किंवा साइन-इन तुमच्या जर्नलमध्येच राहते.

journal.window.thinking.copy.can.t.reach.confidential.processing.right = सध्या गोपनीय प्रोसेसिंगशी संपर्क होत नाही. काहीही पाठवले जात नाही.

journal.window.thinking.copy.can.t.verify = पडताळणी करता येत नाही

journal.window.thinking.copy.cancel = रद्द करा

journal.window.thinking.copy.changing = बदलत आहे

journal.window.thinking.copy.chatgpt.no.longer.accepts.this.journal = ChatGPT आता या जर्नलचे साइन-इन स्वीकारत नाही. ChatGPT सह नव्याने सुरू करा.

journal.window.thinking.copy.chatgpt.opened.in.a.new.tab = ChatGPT ने साइन इन करा. तुम्ही साइन इन करताच हे पेज आपोआप पुढे सुरू होईल.

journal.window.thinking.copy.check = तपासा

journal.window.thinking.copy.check.again = पुन्हा तपासा

journal.window.thinking.copy.check.again.before.changing.local.setup = लोकल सेटअप बदलण्यापूर्वी पुन्हा तपासा.

journal.window.thinking.copy.check.this.key = ही की तपासा →

journal.window.thinking.copy.checking = तपासत आहे

journal.window.thinking.copy.checking.local.setup = लोकल सेटअप तपासत आहे

journal.window.thinking.copy.checking.the.hardware = हार्डवेअर तपासत आहे…

journal.window.thinking.copy.checking.the.model.before.using.it = वापरण्यापूर्वी मॉडेल तपासत आहे.

journal.window.thinking.copy.checking.the.selected.model.and.your = निवडलेले मॉडेल आणि तुमच्या जर्नलचा कॉम्प्युटर तपासत आहे.

journal.window.thinking.copy.claude.key = Claude की

journal.window.thinking.copy.clear.key = की काढून टाका

journal.window.thinking.copy.confidential.processing = गोपनीय प्रोसेसिंग

journal.window.thinking.copy.confidential.processing.is.available = गोपनीय प्रोसेसिंग उपलब्ध आहे.

journal.window.thinking.copy.confidential.processing.isn.t.active.for = तुमच्या साइन-इन नोंदणीसाठी गोपनीय प्रोसेसिंग आता सुरू नाही, त्यामुळे तुमचे जर्नल तुमची विचारप्रक्रिया तिथे पाठवत नाही. ते पुन्हा कसे मिळवायचे ते सेवा पोर्टल दाखवते, आणि तुमचे जर्नल ते स्वतःहून पुन्हा सुरू करते.

journal.window.thinking.copy.confidential.processing.isn.t.on.yet = गोपनीय प्रोसेसिंग अजून चालू नाही. सेवा पोर्टलमध्ये ते चालू करणे पूर्ण करा, आणि तुमचे जर्नल प्रतीक्षेत असतानाच ते स्वतःहून पूर्ण करते.

journal.window.thinking.copy.continue.with.chatgpt = ChatGPT सह पुढे सुरू ठेवा

journal.window.thinking.copy.correct.the.local.file.access.problem = लोकल फाइल ॲक्सेसची समस्या दुरुस्त करा, आणि मग पुन्हा तपासा.

journal.window.thinking.copy.couldn.t.check = तपासता आले नाही

journal.window.thinking.copy.couldn.t.check.gpu.memory = GPU मेमरी तपासता आली नाही

journal.window.thinking.copy.couldn.t.check.gpu.memory.on = तुमच्या जर्नलच्या कॉम्प्युटरवरील GPU मेमरी तपासता आली नाही.

journal.window.thinking.copy.couldn.t.check.local.setup = लोकल सेटअप तपासता आला नाही

journal.window.thinking.copy.couldn.t.check.your.chatgpt.sign = तुमचे ChatGPT साइन-इन तपासता आले नाही. पुन्हा तपासण्यासाठी हे पेज पुन्हा लोड करा.

journal.window.thinking.copy.couldn.t.confirm.that.local.processing = लोकल प्रोसेसिंग थांबल्याची खात्री करता आली नाही. तपासणी सुरक्षितपणे सुरू राहील.

journal.window.thinking.copy.couldn.t.find.a.supported.gpu = लोकल विचारप्रक्रियेसाठी सपोर्ट असलेला GPU आढळला नाही.

journal.window.thinking.copy.couldn.t.finish = पूर्ण करता आले नाही

journal.window.thinking.copy.couldn.t.finish.the.download.for = लोकल विचारप्रक्रियेचे डाउनलोड पूर्ण करता आले नाही. पुन्हा प्रयत्न करा.

journal.window.thinking.copy.couldn.t.load.your.chatgpt.models = तुमची ChatGPT मॉडेल लोड करता आली नाहीत. पुन्हा प्रयत्न करण्यासाठी हे पेज पुन्हा लोड करा.

journal.window.thinking.copy.couldn.t.reach.the.endpoint = एंडपॉइंटशी संपर्क करता आला नाही

journal.window.thinking.copy.couldn.t.reach.your.journal.just = आत्ताच तुमच्या जर्नलशी संपर्क करता आला नाही. अजून तपासत आहे…

journal.window.thinking.copy.couldn.t.read.gpu.memory.on = तुमच्या जर्नलच्या कॉम्प्युटरवरील GPU मेमरी वाचता आली नाही. थोड्या वेळाने पुन्हा तपासून पहा.

journal.window.thinking.copy.couldn.t.refresh.the.local.status = लोकल स्थिती तपासणी रिफ्रेश करता आली नाही. तपासणीचा निकाल येईपर्यंत पर्यायी प्रक्रिया सुरू केली जाणार नाही.

journal.window.thinking.copy.couldn.t.save.that.choice.try = ती निवड सेव्ह करता आली नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.thinking.copy.couldn.t.sign.out.of.chatgpt = ChatGPT मधून साइन आउट करता आले नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.thinking.copy.couldn.t.start.signing.in.try = साइन इन करणे सुरू करता आले नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.thinking.copy.couldn.t.tell.why.local.setup = लोकल सेटअप का थांबला ते समजले नाही. तपशिलासाठी डायग्नॉस्टिक कन्सोल तपासा.

journal.window.thinking.copy.couldn.t.verify.the.service.nothing = सेवेची पडताळणी करता आली नाही. काहीही पाठवले जात नाही.

journal.window.thinking.copy.default = डीफॉल्ट

journal.window.thinking.copy.downloading = डाउनलोड होत आहे

journal.window.thinking.copy.finish.signing.in = साइन इन पूर्ण करा

journal.window.thinking.copy.finish.signing.in.with.chatgpt = ChatGPT सह साइन इन करणे पूर्ण करा

journal.window.thinking.copy.finish.turning.it.on.in.your = तुमच्या ब्राउझरमध्ये ते चालू करणे पूर्ण करा

journal.window.thinking.copy.finishing.the.local.change = लोकल बदल पूर्ण होत आहे

journal.window.thinking.copy.gemini.key = Gemini की

journal.window.thinking.copy.get.a.key = की मिळवा ↗

journal.window.thinking.copy.gpt.key = GPT की

journal.window.thinking.copy.holding = प्रतीक्षेत ठेवले आहे

journal.window.thinking.copy.how.it.works = ते कसे चालते

journal.window.thinking.copy.if.it.keeps.failing.start.over = ते वारंवार अयशस्वी होत राहिल्यास, ChatGPT सह नव्याने सुरू करा.

journal.window.thinking.copy.install = इंस्टॉल करा

journal.window.thinking.copy.install.local.model = लोकल मॉडेल इंस्टॉल करा

journal.window.thinking.copy.installation.cancelled = इंस्टॉलेशन रद्द झाले

journal.window.thinking.copy.installation.stopped = इंस्टॉलेशन थांबले

journal.window.thinking.copy.installing = इंस्टॉल होत आहे

journal.window.thinking.copy.it.didn.t.accept.the.key = त्याने की स्वीकारली नाही

journal.window.thinking.copy.it.didn.t.answer.in.time = त्याने वेळेत उत्तर दिले नाही

journal.window.thinking.copy.it.rejected.the.request = त्याने विनंती नाकारली

journal.window.thinking.copy.it.sent.back.nothing.usable = त्याने वापरण्याजोगे काहीही परत पाठवले नाही

journal.window.thinking.copy.it.will.start.when.your.journal = तुमच्या जर्नलचा कॉम्प्युटर तयार झाल्यावर ते सुरू होईल.

journal.window.thinking.copy.leave.room.for.the.model.to = मॉडेलला विचार करण्यासाठी जागा ठेवा

journal.window.thinking.copy.let.the.model.think.longer.before = उत्तर देण्यापूर्वी मॉडेलला जास्त वेळ विचार करू द्या

journal.window.thinking.copy.loading = लोड होत आहे…

journal.window.thinking.copy.local = लोकल

journal.window.thinking.copy.local.couldn.t.finish.changing.state = लोकलची स्थिती बदलणे पूर्ण करता आले नाही

journal.window.thinking.copy.local.setup.didn.t.finish = लोकल सेटअप पूर्ण झाला नाही

journal.window.thinking.copy.local.setup.stopped.before.it.finished = लोकल सेटअप पूर्ण होण्याआधीच थांबला.

journal.window.thinking.copy.local.status.can.t.be.confirmed = लोकल स्थितीची खात्री करता येत नाही

journal.window.thinking.copy.local.status.can.t.be.read = लोकल स्थिती वाचता येत नाही

journal.window.thinking.copy.local.status.couldn.t.be.refreshed = लोकल स्थिती रिफ्रेश करता आली नाही

journal.window.thinking.copy.local.thinking.couldn.t.start = लोकल विचारप्रक्रिया सुरू करता आली नाही

journal.window.thinking.copy.local.thinking.is.ready = लोकल विचारप्रक्रिया तयार आहे

journal.window.thinking.copy.local.thinking.is.recovering = लोकल विचारप्रक्रिया रिकव्हर होत आहे

journal.window.thinking.copy.local.thinking.is.still.running = लोकल विचारप्रक्रिया अजून सुरू आहे

journal.window.thinking.copy.local.thinking.is.waiting = लोकल विचारप्रक्रिया प्रतीक्षेत आहे

journal.window.thinking.copy.local.thinking.needs.a.compatible.gpu = लोकल विचारप्रक्रियेसाठी किमान 6 GB GPU मेमरी असलेला सुसंगत GPU लागतो.

journal.window.thinking.copy.local.thinking.needs.supported.hardware.where = जिथे तुमचे जर्नल आहे तिथे लोकल विचारप्रक्रियेसाठी सपोर्ट असलेले हार्डवेअर लागते.

journal.window.thinking.copy.local.thinking.ran.out.of.memory = लोकल विचारप्रक्रियेची मेमरी संपली

journal.window.thinking.copy.local.thinking.will.stay.in.your = सेटअप पूर्ण झाल्यावर लोकल विचारप्रक्रिया तुमच्या जर्नलमध्येच राहील.

journal.window.thinking.copy.local.variant2 = लोकल

journal.window.thinking.copy.manage.chatgpt = ChatGPT व्यवस्थापित करा

journal.window.thinking.copy.manage.usage = वापर व्यवस्थापित करा

journal.window.thinking.copy.manage.usage.variant2 = वापर व्यवस्थापित करा ↗

journal.window.thinking.copy.model.id = मॉडेल ID

journal.window.thinking.copy.needs.attention = लक्ष देण्याची गरज आहे

journal.window.thinking.copy.no.content.is.retained.no.human = कोणताही कंटेंट ठेवला जात नाही · कोणतीही व्यक्ती तो तपासत नाही · प्रशिक्षणासाठी काहीही वापरले जात नाही

journal.window.thinking.copy.not.on.your.journal.s.computer = तुमच्या जर्नलच्या कॉम्प्युटरवर नाही का?

journal.window.thinking.copy.not.ready = तयार नाही

journal.window.thinking.copy.not.thinking.yet = अजून विचार करत नाही

journal.window.thinking.copy.now = आता

journal.window.thinking.copy.on = चालू

journal.window.thinking.copy.on.needs.a.check = चालू, तपासणी गरजेची

journal.window.thinking.copy.open.the.chatgpt.tab.again = ChatGPT पुन्हा उघडा

journal.window.thinking.copy.open.the.services.portal = सेवा पोर्टल उघडा

journal.window.thinking.copy.openai.will.see.the.parts.of = प्रोसेसिंगसाठी वापरले जाणारे तुमच्या जर्नलचे भाग OpenAI ला दिसतील.

journal.window.thinking.copy.opening.your.browser.to.confirm = पुष्टी करण्यासाठी तुमचा ब्राउझर उघडत आहे…

journal.window.thinking.copy.operated.by.sol.pbc = { $slot1 } चालवते

journal.window.thinking.copy.pair.a.device = डिव्हाइस पेअर करा

journal.window.thinking.copy.pick.a.model.first = आधी मॉडेल निवडा.

journal.window.thinking.copy.pick.another.provider = दुसरा प्रदाता निवडा

journal.window.thinking.copy.pick.your.provider = तुमचा प्रदाता निवडा

journal.window.thinking.copy.point.processing.at.your.own.endpoint = तुमच्या स्वतःच्या एंडपॉइंटवर प्रोसेसिंग सेट करा

journal.window.thinking.copy.processing.checks.the.endpoint.works.before = प्रोसेसिंग त्यावर अवलंबून राहण्याआधी एंडपॉइंट काम करतो की नाही हे तपासते. संपर्क होऊ न शकल्यास ते तुम्हाला दिसेल. ते कधीही गुपचूप दुसऱ्या कोणाकडे जात नाही.

journal.window.thinking.copy.processing.runs.at.the.endpoint.you = तुम्ही सेट केलेल्या एंडपॉइंटवर प्रोसेसिंग चालते. तुमचा सर्व्हर, तुमचे नियम

journal.window.thinking.copy.processing.with = प्रोसेसिंगसाठी

journal.window.thinking.copy.recovering = रिकव्हर होत आहे

journal.window.thinking.copy.refresh = रिफ्रेश करा

journal.window.thinking.copy.remember.this.model = हे मॉडेल लक्षात ठेवा

journal.window.thinking.copy.resolving = लागणाऱ्या गोष्टी ठरवत आहे

journal.window.thinking.copy.retrying = पुन्हा प्रयत्न करत आहे

journal.window.thinking.copy.runs.right.on.your.journal.s = थेट तुमच्या जर्नलच्या कॉम्प्युटरवर चालते. प्रोसेसिंगसाठी काहीही बाहेर जात नाही

journal.window.thinking.copy.save.key = की सेव्ह करा

journal.window.thinking.copy.saved = सेव्ह केले

journal.window.thinking.copy.setting.up = सेट अप होत आहे

journal.window.thinking.copy.sign.in.didn.t.finish.continue = साइन-इन पूर्ण झाले नाही. पुन्हा प्रयत्न करण्यासाठी ChatGPT सह पुढे सुरू ठेवा.

journal.window.thinking.copy.sign.in.didn.t.finish.in = साइन-इन वेळेत पूर्ण झाले नाही. पुन्हा प्रयत्न करण्यासाठी ChatGPT सह पुढे सुरू ठेवा.

journal.window.thinking.copy.sign.in.finished.but.chatgpt.usage = साइन-इन पूर्ण झाले, पण solstone साठी ChatGPT वापराला अनुमती मिळाली नाही. पुन्हा "ChatGPT सह पुढे सुरू ठेवा" निवडा आणि ChatGPT विचारेल तेव्हा अनुमती द्या.

journal.window.thinking.copy.sign.in.was.stopped.in.chatgpt = ChatGPT मध्ये साइन-इन थांबवले गेले. पुन्हा प्रयत्न करण्यासाठी ChatGPT सह पुढे सुरू ठेवा.

journal.window.thinking.copy.sign.out = साइन आउट करा

journal.window.thinking.copy.signed.in = साइन इन केले

journal.window.thinking.copy.signed.in.to.chatgpt = ChatGPT मध्ये साइन इन केले

journal.window.thinking.copy.signed.out.of.chatgpt.continue.with = ChatGPT मधून साइन आउट झाले आहे. पुन्हा साइन इन करण्यासाठी ChatGPT सह पुढे सुरू ठेवा.

journal.window.thinking.copy.signed.out.of.chatgpt.sign.in = ChatGPT मधून साइन आउट झाले · साइन इन करा →

journal.window.thinking.copy.signed.out.on.this.journal.to = या जर्नलवरून साइन आउट झाले आहे. हे पूर्ण करण्यासाठी तुमच्या ChatGPT सेटिंग्जमध्ये solstone डिस्कनेक्ट करा.

journal.window.thinking.copy.sol.pbc.runs.the.model.itself = { $slot1 } Microsoft Azure मधील गोपनीय GPU वर हे मॉडेल स्वतः चालवते. हार्डवेअरची सीमा क्लाउड होस्टला प्रोसेस केल्या जाणाऱ्या माहितीपासून दूर ठेवते. या मार्गात कोणताही तृतीय पक्ष AI प्रदाता नाही.

journal.window.thinking.copy.some.files.needed.for.local.thinking = लोकल विचारप्रक्रियेसाठी लागणाऱ्या काही फाइल गहाळ आहेत. जर्नल अपडेट करा आणि पुन्हा सेटअप करा.

journal.window.thinking.copy.some.files.needed.for.local.thinking.variant2 = लोकल विचारप्रक्रियेसाठी लागणाऱ्या काही फाइलची पडताळणी करता आली नाही. जर्नल अपडेट करा आणि पुन्हा सेटअप करा.

journal.window.thinking.copy.something.went.wrong = काहीतरी चुकले

journal.window.thinking.copy.speech.becomes.text.on.your.device = तुमच्या डिव्हाइसवरच बोलणे मजकुरात बदलते. तुमचा ऑडिओ बाहेर जात नाही.

journal.window.thinking.copy.start.over.with.chatgpt = ChatGPT सह नव्याने सुरू करा

journal.window.thinking.copy.starting = सुरू होत आहे

journal.window.thinking.copy.starting.a.new.recovery.attempt = रिकव्हरीचा नवीन प्रयत्न सुरू होत आहे.

journal.window.thinking.copy.starting.it.again.shortly = थोड्याच वेळात ते पुन्हा सुरू होत आहे.

journal.window.thinking.copy.starting.local.thinking = लोकल विचारप्रक्रिया सुरू होत आहे

journal.window.thinking.copy.switch = बदला

journal.window.thinking.copy.switch.how.processing.runs = प्रोसेसिंगची पद्धत बदलायची का?

journal.window.thinking.copy.switch.to = यावर स्विच करा

journal.window.thinking.copy.terms = अटी ↗

journal.window.thinking.copy.that.address.isn.t.from.this = तो पत्ता या साइन-इनचा नाही किंवा तो अपूर्ण आहे. शेवटच्या पेजचा पूर्ण पत्ता पेस्ट करा.

journal.window.thinking.copy.that.page.s.address = त्या पेजचा पत्ता

journal.window.thinking.copy.that.s.a.different.chatgpt.account = हे आधी साइन इन केलेल्या ChatGPT खात्यापेक्षा वेगळे खाते आहे. खाते बदलण्यासाठी, ChatGPT सह नव्याने सुरू करा.

journal.window.thinking.copy.the.downloaded.files.couldn.t.be = डाउनलोड केलेल्या फाइलची पडताळणी करता आली नाही. पुन्हा सेटअप करा.

journal.window.thinking.copy.the.gpu.didn.t.have.enough = लोकल मॉडेल सुरू करण्यासाठी GPU मध्ये पुरेशी मोकळी मेमरी नव्हती.

journal.window.thinking.copy.the.key.stays.in.your.journal = की तुमच्या जर्नलमध्येच राहते. { $slot1 } ती कधीही सेट अप करत नाही किंवा पाहत नाही. एकदा पेस्ट करा; प्रोसेसिंग इथूनच ती वापरते.

journal.window.thinking.copy.the.local.model.stopped.before.it = लोकल मॉडेल तयार होण्याआधीच थांबले.

journal.window.thinking.copy.the.selected.gpu.has.less.than = निवडलेल्या GPU मध्ये लोकल विचारप्रक्रियेसाठी लागणाऱ्या 6 GB पेक्षा कमी GPU मेमरी आहे.

journal.window.thinking.copy.the.selected.gpu.needs.more.memory = निवडलेल्या GPU ला अधिक मेमरीची गरज आहे

journal.window.thinking.copy.the.services.portal.no.longer.recognizes = गोपनीय प्रोसेसिंगसाठी सेवा पोर्टल आता हे जर्नल ओळखत नाही. ते बंद करा आणि पुन्हा चालू करा.

journal.window.thinking.copy.there.isn.t.enough.free.disk = लोकल विचारप्रक्रियेसाठी डिस्कवर पुरेशी मोकळी जागा नाही. थोडी जागा मोकळी करा आणि पुन्हा प्रयत्न करा.

journal.window.thinking.copy.these.are.the.models.your.chatgpt = ही मॉडेल तुमचे ChatGPT खाते देते. तुम्ही तुमची निवड कधीही बदलू शकता.

journal.window.thinking.copy.they.all.work.the.same.in = ते सर्व solstone मध्ये सारखेच काम करतात. तुमच्याकडे की असलेला प्रदाता निवडा किंवा ChatGPT ने साइन इन करा.

journal.window.thinking.copy.thinking = विचारप्रक्रिया

journal.window.thinking.copy.thinking.budget = विचारप्रक्रियेची मर्यादा

journal.window.thinking.copy.thinking.may.improve.results.and.it = विचार केल्याने परिणाम सुधारू शकतात आणि तुमचा ChatGPT वापर अधिक वेगाने संपू शकतो. त्याशिवायही चांगले काम करण्यासाठी प्रोसेसिंग ट्यून केले आहे.

journal.window.thinking.copy.thinking.may.improve.results.and.it.variant2 = विचार केल्याने परिणाम सुधारू शकतात, आणि प्रदात्याकडे खर्च जास्त येतो. त्याशिवायही चांगले काम करण्यासाठी प्रोसेसिंग ट्यून केले आहे.

journal.window.thinking.copy.thinking.room = विचारप्रक्रियेसाठी जागा

journal.window.thinking.copy.thinking.works.on.what.goes.into = जर्नलमध्ये येणाऱ्या गोष्टींवर विचारप्रक्रिया होते, पण त्यात भर घालणारे डिव्हाइस अजून पेअर केलेले नाही.

journal.window.thinking.copy.this.chatgpt.account.can.t.be = हे ChatGPT खाते प्रोसेसिंगसाठी वापरता येत नाही. दुसरे खाते वापरण्यासाठी ChatGPT सह नव्याने सुरू करा किंवा दुसरा प्रदाता निवडा.

journal.window.thinking.copy.this.local.model.isn.t.supported = या लोकल मॉडेलला तुमच्या जर्नलच्या कॉम्प्युटरवर सपोर्ट नाही.

journal.window.thinking.copy.transcribe.audio.on.the.service = सेवेवर ऑडिओ ट्रान्सक्राइब करा

journal.window.thinking.copy.transcription.is.waiting.nothing.is.sent = ट्रान्सक्रिप्शन प्रतीक्षेत आहे. तुमचे जर्नल सेवेची पडताळणी करेपर्यंत काहीही पाठवले जात नाही. तुमचा ऑडिओ तुमच्या डिव्हाइसवर राहतो आणि तपासणी उत्तीर्ण झाल्यावर नंतर ट्रान्सक्राइब केला जातो.

journal.window.thinking.copy.try.checking.again.in.a.moment = थोड्या वेळाने पुन्हा तपासून पहा.

journal.window.thinking.copy.try.setup.again = पुन्हा सेटअप करा

journal.window.thinking.copy.try.starting.local.again = लोकल पुन्हा सुरू करून पहा

journal.window.thinking.copy.trying.local.thinking.again = लोकल विचारप्रक्रिया पुन्हा सुरू करत आहे

journal.window.thinking.copy.tuning = ट्यूनिंग

journal.window.thinking.copy.turn.it.off.any.time.it = कधीही बंद करा. तुम्ही पुढे जे सांगाल त्यावर ते लागू होते.

journal.window.thinking.copy.turn.off = बंद करा

journal.window.thinking.copy.turn.on.confidential.processing = गोपनीय प्रोसेसिंग चालू करा →

journal.window.thinking.copy.turning.it.on.didn.t.finish = ते चालू करणे पूर्ण झाले नाही, त्यामुळे गोपनीय प्रोसेसिंग चालू नाही. नव्याने सुरू करण्यासाठी ते पुन्हा चालू करा.

journal.window.thinking.copy.unavailable = उपलब्ध नाही

journal.window.thinking.copy.usage.limit.reached = वापराची मर्यादा गाठली

journal.window.thinking.copy.use.a.different.key = वेगळी की वापरा

journal.window.thinking.copy.use.this.lane = हा पर्याय वापरा

journal.window.thinking.copy.use.this.model = हे मॉडेल वापरा

journal.window.thinking.copy.use.your.chatgpt.plan.you.sign = तुमचा ChatGPT प्लॅन वापरा. तुम्ही ChatGPT ने साइन इन करता, त्यामुळे की पेस्ट करायची गरज नाही.

journal.window.thinking.copy.using.chatgpt.manage = ChatGPT वापरत आहे · व्यवस्थापित करा →

journal.window.thinking.copy.using.chatgpt.plan = ChatGPT प्लॅन वापरत आहे

journal.window.thinking.copy.validating = पडताळणी होत आहे…

journal.window.thinking.copy.verifying = पडताळत आहे

journal.window.thinking.copy.waiting = प्रतीक्षेत

journal.window.thinking.copy.waiting.for.chatgpt = ChatGPT ची वाट पाहत आहे…

journal.window.thinking.copy.waiting.for.current.local.work.to = सध्याचे लोकल काम पूर्ण होण्याची वाट पाहत आहे.

journal.window.thinking.copy.waiting.on = प्रतीक्षेत:

journal.window.thinking.copy.what.leaves.your.device.the.text = तुमच्या जर्नलच्या कॉम्प्युटरवरून काय बाहेर जाते: मॉडेलला काम करण्यासाठी लागणारा मजकूर आणि इमेज, तसेच ट्रान्सक्रिप्शनसाठी तुमचा ऑडिओ. तुमचे जर्नल स्वतः कधीही बाहेर जात नाही.

journal.window.thinking.copy.what.leaves.your.device.the.text.variant2 = तुमच्या जर्नलच्या कॉम्प्युटरवरून काय बाहेर जाते: मॉडेलला काम करण्यासाठी लागणारा मजकूर आणि इमेज. तुमचा ऑडिओ तुमच्या जर्नलच्या कॉम्प्युटरवरच राहतो; बोलणे तिथेच मजकुरात बदलते.

journal.window.thinking.copy.when.you.finish.there.the.last = तुम्ही तिथे पूर्ण केल्यावर, शेवटचे पेज सांगते की त्याशी संपर्क होऊ शकत नाही. हे अपेक्षित आहे. त्या पेजचा पूर्ण पत्ता कॉपी करा आणि येथे पेस्ट करा.

journal.window.thinking.copy.which.model.should.processing.use = प्रोसेसिंगने कोणते मॉडेल वापरावे?

journal.window.thinking.copy.which.model.should.your.key.use = तुमच्या कीने कोणते मॉडेल वापरावे?

journal.window.thinking.copy.while.this.is.off.processing.asks = हे बंद असताना, प्रोसेसिंग तुमच्या मॉडेलला विचार न करण्यास सांगते, तरीही काही मॉडेल विचार करतात. मॉडेलला पूर्ण करण्याइतकी जागा देऊन विचार करू देण्यासाठी ते चालू करा. विचार न करताही चांगले काम करण्यासाठी प्रोसेसिंग ट्यून केले आहे.

journal.window.thinking.copy.you.can.try.setup.again.when = तुम्ही तयार असाल तेव्हा पुन्हा सेटअप करून पाहू शकता.

journal.window.thinking.copy.your.audio.is.transcribed.on.the = तुमचा ऑडिओ सेवेवर ट्रान्सक्राइब केला जातो: पडताळलेल्या चॅनलवरून पाठवला जातो, प्रोसेस केला जातो आणि ठेवला जात नाही. गोपनीय प्रोसेसिंग सुरू असताना चालू.

journal.window.thinking.copy.your.browser.blocked.the.chatgpt.tab = तुमच्या ब्राउझरने ChatGPT साइन-इन पेज ब्लॉक केले. या पेजसाठी पॉपअपना अनुमती द्या, आणि मग पुन्हा प्रयत्न करा.

journal.window.thinking.copy.your.chatgpt.account.no.longer.offers = तुमचे ChatGPT खाते आता तुम्ही निवडलेले मॉडेल देत नाही. दुसरे निवडा.

journal.window.thinking.copy.your.endpoint = तुमचा एंडपॉइंट

journal.window.thinking.copy.your.journal.can.t.read.its = तुमचे जर्नल त्याचे ChatGPT साइन-इन वाचू शकत नाही. ChatGPT सह नव्याने सुरू करा.

journal.window.thinking.copy.your.journal.is.here.choose.how = तुमचे जर्नल येथे आहे. खाली प्रोसेसिंग कसे चालावे ते निवडा.

journal.window.thinking.copy.your.journal.must.verify.the.service = काहीही पाठवण्याआधी तुमच्या जर्नलने सेवेची पडताळणी करणे आवश्यक आहे. पडताळणी करता आली नाही, तर ते काहीही पाठवत नाही.

journal.window.thinking.copy.your.journal.needs.to.re.check = पाठवण्यापूर्वी तुमच्या जर्नलला सेवेची पुन्हा तपासणी करणे गरजेचे आहे.

journal.window.thinking.copy.your.journal.s.computer.can.t = तुमच्या जर्नलच्या कॉम्प्युटरवर हे लोकल मॉडेल चालू शकत नाही

journal.window.thinking.copy.your.journal.s.computer.doesn.t = तुमच्या जर्नलच्या कॉम्प्युटरमध्ये लोकल विचारप्रक्रियेसाठी पुरेशी मेमरी नाही.

journal.window.thinking.copy.your.journal.was.busy.try.again = तुमचे जर्नल व्यस्त होते. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.thinking.copy.your.journal.was.busy.with.other = तुमचे जर्नल इतर कामात व्यस्त होते

journal.window.thinking.copy.your.own.endpoint = तुमचा स्वतःचा एंडपॉइंट

journal.window.thinking.copy.your.own.model = तुमचे स्वतःचे मॉडेल

journal.window.thinking.copy.your.sign.in.doesn.t.have = तुमच्या साइन-इन नोंदणीमध्ये गोपनीय प्रोसेसिंग नाही. ते कसे मिळवायचे ते सेवा पोर्टल दाखवते.

journal.window.thinking.copy.your.sign.in.s.confidential.processing = तुमच्या साइन-इन नोंदणीचे गोपनीय प्रोसेसिंग आधीच दुसऱ्या जर्नलसाठी सुरू आहे आणि ते एकाच जर्नलसाठी असते. ते येथे वापरण्यासाठी, सेवा पोर्टलमध्ये दुसरे जर्नल मोकळे करा, आणि मग येथे ते पुन्हा चालू करा.

journal.window.thinking.disclosure.label.current.template = सध्याचे टेम्पलेट

journal.window.thinking.disclosure.label.exact.ids = अचूक ID

journal.window.thinking.disclosure.label.processing.details = प्रोसेसिंगचा तपशील

journal.window.thinking.disclosure.label.show.the.numbers = संख्या दाखवा

journal.window.thinking.endpoint.clear.confirm.action = एंडपॉइंट काढून टाका

journal.window.thinking.endpoint.clear.confirm.body = तुमच्या एंडपॉइंट सेटिंग्ज काढून टाकते आणि विचारप्रक्रिया पुन्हा तुमच्या लोकल मॉडेलवर आणते, किंवा लोकल सेट अप नसल्यास विचारप्रक्रिया पॉज करते. तुमच्या जर्नलमध्ये आधीच असलेले सर्व तसेच राहते.

journal.window.thinking.endpoint.clear.confirm.cancel = एंडपॉइंट ठेवा

journal.window.thinking.endpoint.clear.confirm.title = तुमचा कस्टम एंडपॉइंट काढून टाकायचा का?

journal.window.thinking.endpoint.model.image.checking = { $model_name } इमेज वाचू शकते का ते तपासत आहे…

journal.window.thinking.endpoint.model.image.not.read = एंडपॉइंट सेव्ह झाला, पण { $model_name } ने चाचणी इमेजचा रंग सांगितला नाही, त्यामुळे स्क्रीन आणि फोटोची वर्णने अयशस्वी होऊ शकतात किंवा चुकीची येऊ शकतात. ते इमेज वाचण्यासाठी असल्यास, दुसरे मॉडेल वापरून पहा आणि मग पुन्हा सेव्ह करा.

journal.window.thinking.endpoint.model.image.unchecked = { $reason ->
    [unreachable] एंडपॉइंट सेव्ह झाला. { $model_name } इमेज वाचू शकते का ते तपासता आले नाही: एंडपॉइंटशी संपर्क करता आला नाही.
    [timeout] एंडपॉइंट सेव्ह झाला. { $model_name } इमेज वाचू शकते का ते तपासता आले नाही: त्याने वेळेत उत्तर दिले नाही.
    [busy] एंडपॉइंट सेव्ह झाला. { $model_name } इमेज वाचू शकते का ते तपासता आले नाही: तुमचे जर्नल इतर कामात व्यस्त होते.
    [key] एंडपॉइंट सेव्ह झाला. { $model_name } इमेज वाचू शकते का ते तपासता आले नाही: त्याने की स्वीकारली नाही.
    [rejected] एंडपॉइंट सेव्ह झाला. { $model_name } इमेज वाचू शकते का ते तपासता आले नाही: त्याने विनंती नाकारली.
    [unusable] एंडपॉइंट सेव्ह झाला. { $model_name } इमेज वाचू शकते का ते तपासता आले नाही: त्याने वापरण्याजोगे काहीही परत पाठवले नाही.
   *[other] एंडपॉइंट सेव्ह झाला. { $model_name } इमेज वाचू शकते का ते तपासता आले नाही: काहीतरी चुकले.
}

journal.window.thinking.endpoint.model.image.unchecked.legacy = एंडपॉइंट सेव्ह झाला. { $model_name } इमेज वाचू शकते का ते तपासता आले नाही: { $failure_reason }.

journal.window.thinking.endpoint.model.schema.not.followed = एंडपॉइंट सेव्ह झाला, पण { $model_name } ने प्रोसेसिंग मागते त्या रचित स्वरूपात उत्तर दिले नाही, त्यामुळे बहुतांश प्रोसेसिंग अयशस्वी होईल. काही सर्व्हर प्रत्येक मॉडेलसह हे करू शकत नाहीत: दुसरे मॉडेल किंवा सर्व्हर वापरून पहा आणि मग पुन्हा सेव्ह करा.

journal.window.thinking.error.confidential.platform = जिथे तुमचे जर्नल आहे तिथे गोपनीय प्रोसेसिंग अजून उपलब्ध नाही.

journal.window.thinking.error.generic = काहीतरी चुकले. पुन्हा प्रयत्न करा, आणि हे होतच राहिल्यास जर्नलची स्थिती तपासा.

journal.window.thinking.error.save = त्या सेटिंग्ज सेव्ह करता आल्या नाहीत. पुन्हा प्रयत्न करा, आणि हे होतच राहिल्यास जर्नलची स्थिती तपासा.

journal.window.thinking.error.status.generic = काहीतरी चुकले. पुन्हा प्रयत्न करा, आणि हे होतच राहिल्यास जर्नलची स्थिती तपासा.

journal.window.thinking.error.status.save = त्या सेटिंग्ज सेव्ह करता आल्या नाहीत. पुन्हा प्रयत्न करा, आणि हे होतच राहिल्यास जर्नलची स्थिती तपासा.

journal.window.thinking.error.the.pace.read.stopped.before.it.finished = वेगाचे वाचन पूर्ण होण्याआधीच थांबले

journal.window.thinking.error.thoughts.per.hour.couldn.t.be.read = तासानुसार विचार वाचता आले नाहीत.

journal.window.thinking.field.label.credential = क्रेडेंशियल

journal.window.thinking.field.label.endpoint.url = एंडपॉइंट URL

journal.window.thinking.field.label.facet = पैलू

journal.window.thinking.field.label.journal.day = जर्नलचा दिवस

journal.window.thinking.field.label.key = की

journal.window.thinking.field.label.model = मॉडेल

journal.window.thinking.field.label.provider = प्रदाता

journal.window.thinking.field.label.served.model = सर्व्हर देत असलेले मॉडेल

journal.window.thinking.glance.byo.model = { $model_name } वापरत आहे. तुम्ही जोडलेली की तुमच्या जर्नलमध्येच राहते, कधीही शेअर केली जात नाही

journal.window.thinking.glance.byo.provider = तुमची स्वतःची की · { $provider_name }

journal.window.thinking.glance.lane.confirmed.elapsed = { $lane_label } · { $elapsed } पूर्वी तयारी तपासली

journal.window.thinking.glance.lane.details = { $lane_label }: { $failure_detail }

journal.window.thinking.heading.couldn.t.load.thinking.settings = विचारप्रक्रियेच्या सेटिंग्ज लोड करता आल्या नाहीत

journal.window.thinking.keys.checking.provider = { $provider_name } कडे तुमची की तपासत आहे…

journal.window.thinking.keys.failed.by.reason.v2 = { $reason ->
    [rejected] ही की चालली नाही: { $provider_name } ने ती स्वीकारली नाही. दुसरी की पेस्ट करा किंवा { $provider_name } कडे ती दुरुस्त करून पुन्हा तपासा.
    [quota] ही की चालली नाही: { $provider_name } नुसार तिची मर्यादा सध्या संपली आहे. दुसरी की पेस्ट करा किंवा { $provider_name } कडे ती दुरुस्त करून पुन्हा तपासा.
    [network] ही की चालली नाही: { $provider_name } शी संपर्क करता आला नाही. तुमचे कनेक्शन तपासा. दुसरी की पेस्ट करा किंवा { $provider_name } कडे ती दुरुस्त करून पुन्हा तपासा.
   *[other] ही की चालली नाही: { $provider_name } तपासता आले नाही. दुसरी की पेस्ट करा किंवा { $provider_name } कडे ती दुरुस्त करून पुन्हा तपासा.
}

journal.window.thinking.keys.failed.legacy = ही की चालली नाही: { $failure_reason }. दुसरी की पेस्ट करा किंवा { $provider_name } कडे ती दुरुस्त करून पुन्हा तपासा.

journal.window.thinking.keys.google.free.use = मोफत Google कीसह (API बिलिंग चालू नसलेली की), Google स्वतःची उत्पादने सुधारण्यासाठी आणि स्वतःचे AI प्रशिक्षित करण्यासाठी तुमचे जर्नल जे पाठवते ते वापरू शकते, आणि लोक ते वाचू शकतात. Google च्या अटी सांगतात की वैयक्तिक, गोपनीय किंवा संवेदनशील माहितीसाठी मोफत की वापरू नये, आणि तुमच्या जर्नलमध्ये या तिन्ही प्रकारची माहिती असू शकते. आम्ही API बिलिंग चालू करण्याचे सुचवतो: त्यानंतर तुमचे जर्नल जे पाठवते ते उत्पादने सुधारण्यासाठी वापरत नाही असे Google म्हणते. EEA, स्वित्झर्लंड आणि UK मध्ये Google हेच मोफत कीलाही लागू करते.

journal.window.thinking.keys.in.use.manage = { $provider_name } की वापरत आहे · व्यवस्थापित करा →

journal.window.thinking.keys.label.provider = तुमची { $provider_name } की

journal.window.thinking.keys.manage.provider = { $provider_name } की व्यवस्थापित करा →

journal.window.thinking.keys.model.absent = { $provider_name } या कीला "{ $model_name }" देत नाही. स्पेलिंग तपासा किंवा दुसरा मॉडेल ID वापरून पहा.

journal.window.thinking.keys.model.checking = तुमच्या कीने { $model_name } तपासत आहे…

journal.window.thinking.keys.model.failed.by.reason.v2 = { $reason ->
    [rejected] तुमची की काम करते, पण { $model_name } ने उत्तर दिले नाही: { $provider_name } ने ते स्वीकारले नाही.
    [quota] तुमची की काम करते, पण { $model_name } ने उत्तर दिले नाही: { $provider_name } नुसार त्याची मर्यादा सध्या संपली आहे.
    [network] तुमची की काम करते, पण { $model_name } ने उत्तर दिले नाही: { $provider_name } शी संपर्क करता आला नाही. तुमचे कनेक्शन तपासा.
   *[other] तुमची की काम करते, पण { $model_name } ने उत्तर दिले नाही: { $provider_name } तपासता आले नाही.
}

journal.window.thinking.keys.model.provider.instructions = { $provider_name } जसा दाखवतो तसाच अचूक मॉडेल ID टाइप करा. तुमचे जर्नल सेव्ह करण्यापूर्वी { $provider_name } कडे त्याची तपासणी करते, आणि तुम्ही तो कधीही बदलू शकता.

journal.window.thinking.keys.model.restored = { $model_name } लक्षात ठेवले. गोपनीय प्रोसेसिंग चालू राहते.

journal.window.thinking.keys.model.unresponsive.legacy = तुमची की काम करते, पण { $model_name } ने उत्तर दिले नाही: { $failure_reason }.

journal.window.thinking.keys.openai.endpoint.option = OpenAI API की वापरा. हे थेट OpenAI शी कनेक्ट होते. दुसऱ्या OpenAI-सुसंगत प्रदात्यासाठी, { $endpoint_button } वापरा.

journal.window.thinking.keys.paste.provider = तुमची { $provider_name } की पेस्ट करा

journal.window.thinking.keys.provider.processing.terms = { $provider_name } ला प्रोसेसिंगसाठी वापरले जाणारे तुमच्या जर्नलचे भाग दिसतील, त्याच्यासोबतच्या तुमच्या स्वतःच्या करारानुसार. { $terms_link }

journal.window.thinking.keys.provider.processing.terms.legacy = { $provider_name } ला प्रोसेसिंगसाठी वापरले जाणारे तुमच्या जर्नलचे भाग दिसतील, त्याच्यासोबतच्या तुमच्या स्वतःच्या करारानुसार.

journal.window.thinking.keys.reason.network = { $provider_name } शी संपर्क करता आला नाही. तुमचे कनेक्शन तपासा

journal.window.thinking.keys.reason.quota = { $provider_name } नुसार त्याची मर्यादा सध्या संपली आहे

journal.window.thinking.keys.reason.rejected = { $provider_name } ने ती स्वीकारली नाही

journal.window.thinking.keys.reason.unknown = { $provider_name } तपासता आले नाही

journal.window.thinking.keys.verified.provider = तुमची { $provider_name } की काम करते, तपासले: { $checked_at }

journal.window.thinking.keys.worked.date = तुमची { $provider_name } की { $checked_at } रोजी चालली

journal.window.thinking.keys.worked.undated = तुमची { $provider_name } की मागील तपासणीत चालली. तारीख अज्ञात आहे.

journal.window.thinking.label.thinking.events = विचारप्रक्रिया इव्हेंट

journal.window.thinking.label.tool.calls = टूल कॉल

journal.window.thinking.lane.attestation.your.journal.must.verify.the.service = काहीही पाठवण्याआधी तुमच्या जर्नलने सेवेची पडताळणी करणे आवश्यक आहे. पडताळणी करता आली नाही, तर ते काहीही पाठवत नाही.

journal.window.thinking.lane.check.failed.keep.active = लोकल सेटअप तपासता आला नाही. तुम्ही अजूनही { $active_lane } वापरू शकता.

journal.window.thinking.lane.claims.no.content.is.retained.no.human = कोणताही कंटेंट ठेवला जात नाही · कोणतीही व्यक्ती तो तपासत नाही · प्रशिक्षणासाठी काहीही वापरले जात नाही

journal.window.thinking.lane.current.can.continue = तुम्ही अजूनही { $active_lane } वापरू शकता.

journal.window.thinking.lane.description.model.requests.stay.on.your.journal = मॉडेल विनंत्या तुमच्या जर्नलच्या कॉम्प्युटरवरच राहतात.

journal.window.thinking.lane.description.sol.pbc.runs.the.model.on = { $slot1 } हे मॉडेल गोपनीय GPU वर चालवते.

journal.window.thinking.lane.description.your.journal.sends.model.requests.to = तुमचे जर्नल तुम्ही निवडलेल्या प्रदात्याकडे किंवा एंडपॉइंटकडे मॉडेल विनंत्या पाठवते. प्रदात्यांच्या की तुमच्या जर्नलमध्येच राहतात.

journal.window.thinking.lane.early.access.the.services.portal.shows.how.to = ते कसे मिळवायचे ते सेवा पोर्टल दाखवते.

journal.window.thinking.lane.egress.when.it.s.on.the.thinking = ते चालू असताना, विचारप्रक्रिया तुमच्या डिव्हाइसबाहेर जाते. तुमचे जर्नल स्वतः कधीही बाहेर जात नाही.

journal.window.thinking.lane.endpoint.check = { $active_lane } मध्ये एंडपॉइंट तपासा, आणि मग पुन्हा प्रयत्न करा.

journal.window.thinking.lane.fact.byo.computer = कोणतेही लोकल विचारप्रक्रिया मॉडेल नाही · बोलणे लोकलच राहते

journal.window.thinking.lane.fact.byo.where = तुम्ही निवडलेला प्रदाता किंवा एंडपॉइंट

journal.window.thinking.lane.fact.computer.label = तुमच्या जर्नलच्या कॉम्प्युटरवर

journal.window.thinking.lane.fact.confidential.computer = कोणतेही लोकल विचारप्रक्रिया मॉडेल नाही

journal.window.thinking.lane.fact.confidential.where = sol pbc चालवत असलेले गोपनीय GPU

journal.window.thinking.lane.fact.local.computer = सुरू असताना अनेक GB मेमरी वापरते · बोलणे लोकलच राहते

journal.window.thinking.lane.fact.local.where = तुमच्या जर्नलच्या कॉम्प्युटरवरच राहते

journal.window.thinking.lane.fact.where.label = विचारप्रक्रिया कुठे चालते

journal.window.thinking.lane.heading.confidential.processing = गोपनीय प्रोसेसिंग

journal.window.thinking.lane.label.byo.short = तुमचे स्वतःचे

journal.window.thinking.lane.label.confidential.processing = गोपनीय प्रोसेसिंग

journal.window.thinking.lane.label.local = लोकल

journal.window.thinking.lane.label.your.own.model = तुमचे स्वतःचे मॉडेल

journal.window.thinking.lane.languages.confidential = गोपनीय प्रोसेसिंग तेच मॉडेल वापरते, प्रत्येक भाषेत त्याच क्षमतेसह.

journal.window.thinking.lane.languages.local = लोकल मॉडेल इंग्रजी, स्पॅनिश, फ्रेंच, इटालियन आणि चिनीमध्ये सर्वोत्तम लिहिते. इतर भाषांमध्ये ते अधिक चुका करते, आणि थाई व बर्मीमध्ये अनेकदा चुकते. तुमच्या स्वतःच्या मॉडेलची स्वतःची बलस्थाने असतात.

journal.window.thinking.lane.mechanism.sol.pbc.runs.the.model.itself = { $slot1 } Microsoft Azure मधील गोपनीय GPU वर हे मॉडेल स्वतः चालवते. हार्डवेअरची सीमा क्लाउड होस्टला प्रोसेस केल्या जाणाऱ्या माहितीपासून दूर ठेवते. या मार्गात कोणताही तृतीय पक्ष AI प्रदाता नाही.

journal.window.thinking.lane.retry.or.use.active = पुन्हा प्रयत्न करा किंवा { $active_lane } वापरा.

journal.window.thinking.lane.schedule.display = वापर नसलेल्या वेळी · डिस्प्ले स्लीपमध्ये असताना

journal.window.thinking.lane.schedule.paused = वापर नसलेल्या वेळी · पॉज केले

journal.window.thinking.lane.schedule.realtime = लगेच चालते

journal.window.thinking.lane.schedule.window = वापर नसलेल्या वेळी · { $start } ते { $end }

journal.window.thinking.lane.sub.on.your.journal.s.computer = तुमच्या जर्नलच्या कॉम्प्युटरवर

journal.window.thinking.lane.sub.operated.by.sol.pbc = { $slot1 } चालवते

journal.window.thinking.lane.sub.your.key.or.your.own.endpoint = ChatGPT प्लॅन, प्रदाता की किंवा एंडपॉइंट

journal.window.thinking.lane.switch.byo = प्रोसेसिंग तुमचे स्वतःचे मॉडेल वापरेल. { $saved_setup } अजूनही येथे आहे.

journal.window.thinking.lane.switch.keep.current = { $current_setup } वापरणे सुरू ठेवा

journal.window.thinking.lane.switch.local = प्रोसेसिंग थेट तुमच्या जर्नलच्या कॉम्प्युटरवर चालेल. तुमचा { $current_setup } सेटअप सेव्ह केलेला राहतो. कधीही परत स्विच करा.

journal.window.thinking.lane.switch.local.from.endpoint = प्रोसेसिंग थेट तुमच्या जर्नलच्या कॉम्प्युटरवर चालेल. तुमचा एंडपॉइंट सेव्ह केलेला राहतो. कधीही परत स्विच करा.

journal.window.thinking.lane.unsupported.keep.active = तुमच्या जर्नलच्या कॉम्प्युटरमध्ये सपोर्ट असलेला GPU नाही, त्यामुळे लोकल मॉडेल वापरण्यासाठी खूप संथ असेल. तुम्ही अजूनही { $active_lane } वापरू शकता.

journal.window.thinking.link.label.minimum.requirements = किमान आवश्यकता ↗

journal.window.thinking.local.download.quantity = { $total }{ $slot4 }{ $slot5 } पैकी { $received }{ $slot1 }{ $slot2 }{ $slot3 }

journal.window.thinking.local.hardware.gpu.required = तुमच्या जर्नलच्या कॉम्प्युटरवर अजून लोकल मॉडेल चालू शकत नाही. त्याला सपोर्ट असलेला GPU लागतो.

journal.window.thinking.local.install.button.sized = लोकल मॉडेल इंस्टॉल करा ({ $size })

journal.window.thinking.local.install.note.sized = तुमच्या जर्नलच्या कॉम्प्युटरवर सुमारे { $size } डाउनलोड करते. ते स्वतःहून विचारप्रक्रिया बदलत नाही, आणि तुमच्या जर्नलमधून काढून टाकता येत नाही.

journal.window.thinking.local.install.note.unsized = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल मॉडेल डाउनलोड करते. ते स्वतःहून विचारप्रक्रिया बदलत नाही, आणि तुमच्या जर्नलमधून काढून टाकता येत नाही.

journal.window.thinking.local.requirements.or.own.model = { $requirements_link } किंवा { $own_model_button } वापरा

journal.window.thinking.local.standby.battery.pill = बॅटरीवर

journal.window.thinking.local.standby.battery.reason = तुमच्या जर्नलचा कॉम्प्युटर प्लग इन होईपर्यंत लोकल मॉडेल मेमरीतून काढले आहे.

journal.window.thinking.local.standby.battery.verdict = बॅटरीवर असताना पॉज केले

journal.window.thinking.local.standby.deferred.pill = वापर नसलेल्या वेळी

journal.window.thinking.local.standby.deferred.reason = मेमरी मोकळी ठेवण्यासाठी लोकल मॉडेल मेमरीतून काढले आहे. वापर नसलेल्या वेळी ते आपोआप लोड होते.

journal.window.thinking.local.standby.deferred.verdict = वापर नसलेल्या वेळेच्या प्रतीक्षेत

journal.window.thinking.local.standby.idle.pill = तयार

journal.window.thinking.local.standby.idle.reason = सर्व अद्ययावत असताना लोकल मॉडेलने त्याची मेमरी मोकळी केली. नवीन काम आल्यावर ते आपोआप लोड होते.

journal.window.thinking.local.standby.idle.verdict = वापरात नसताना मेमरीतून काढले

journal.window.thinking.local.standby.paused.pill = पॉज केले

journal.window.thinking.local.standby.paused.reason = खालील वापर नसलेल्या वेळेचा किमान एक नियम चालू करा, नाहीतर प्रोसेसिंग पॉजच राहील.

journal.window.thinking.local.standby.paused.verdict = वापर नसलेल्या वेळेचे प्रोसेसिंग पॉज आहे

journal.window.thinking.local.status.endpoint = एंडपॉइंट

journal.window.thinking.notice.check.again.after.the.local.service = लोकल सर्व्हिस स्थिर झाल्यावर पुन्हा तपासा.

journal.window.thinking.notice.choose.another.thinking.option = विचारप्रक्रियेचा दुसरा पर्याय निवडा.

journal.window.thinking.notice.finish.local.setup.before.turning.on = लोकल विचारप्रक्रिया चालू करण्यापूर्वी लोकल सेटअप पूर्ण करा.

journal.window.thinking.notice.local.thinking.will.stay.in.your = मॉडेल तयार झाल्यावर लोकल विचारप्रक्रिया तुमच्या जर्नलमध्येच राहील.

journal.window.thinking.notice.try.checking.again.in.a.moment = थोड्या वेळाने पुन्हा तपासून पहा.

journal.window.thinking.notice.you.re.pointed.at.your.own = तुमचा स्वतःचा एंडपॉइंट सेट केलेला आहे. बंडल केलेले मॉडेल चालवण्यासाठी तो काढून टाका

journal.window.thinking.option.label.all = सर्व

journal.window.thinking.option.label.claude = Claude

journal.window.thinking.option.label.gemini = Gemini

journal.window.thinking.option.label.gpt = GPT

journal.window.thinking.pace.counted.through = { $through_time } पर्यंत मोजले.

journal.window.thinking.pace.counted.through.with.thoughts = { $thoughts_quantity ->
    [one] { $through_time } पर्यंत मोजले. या तासात आतापर्यंत: { $thoughts_count } विचार.
   *[other] { $through_time } पर्यंत मोजले. या तासात आतापर्यंत: { $thoughts_count } विचार.
}

journal.window.thinking.pace.day.summary = { $day_quantity ->
    [one] { $period }: नेहमीच्या तासात { $day_count } विचार, { $hours_quantity ->
        [one] { $hours_count } तासाच्या
       *[other] { $hours_count } तासांच्या
    } विचारप्रक्रियेत { $thoughts_quantity ->
        [one] { $thoughts_count } विचार
       *[other] { $thoughts_count } विचार
    }, जुन्या दिवसांबद्दल { $older_share }
   *[other] { $period }: नेहमीच्या तासात { $day_count } विचार, { $hours_quantity ->
        [one] { $hours_count } तासाच्या
       *[other] { $hours_count } तासांच्या
    } विचारप्रक्रियेत { $thoughts_quantity ->
        [one] { $thoughts_count } विचार
       *[other] { $thoughts_count } विचार
    }, जुन्या दिवसांबद्दल { $older_share }
}

journal.window.thinking.pace.first.hour.thoughts = { $thoughts_quantity ->
    [one] तुमचे जर्नल विचार करत आहे: या तासात आतापर्यंत { $thoughts_count } विचार. हा तास संपल्यावर त्याचा वेग येथे दिसेल.
   *[other] तुमचे जर्नल विचार करत आहे: या तासात आतापर्यंत { $thoughts_count } विचार. हा तास संपल्यावर त्याचा वेग येथे दिसेल.
}

journal.window.thinking.pace.glance.typical.thoughts = { $thoughts_quantity ->
    [one] मागील 24 तासांतील विचारप्रक्रियेच्या नेहमीच्या तासात { $thoughts_count } विचार →
   *[other] मागील 24 तासांतील विचारप्रक्रियेच्या नेहमीच्या तासात { $thoughts_count } विचार →
}

journal.window.thinking.pace.hour.summary = { $thoughts_quantity ->
    [one] { $period }: { $thoughts_count } विचार, जुन्या दिवसांबद्दल { $older_quantity ->
        [one] { $older_count }
       *[other] { $older_count }
    }
   *[other] { $period }: { $thoughts_count } विचार, जुन्या दिवसांबद्दल { $older_quantity ->
        [one] { $older_count }
       *[other] { $older_count }
    }
}

journal.window.thinking.pace.none.finished.hours = { $hours_quantity ->
    [one] मागील { $hours_count } तासात काहीही पूर्ण झाले नाही.
   *[other] मागील { $hours_count } तासांत काहीही पूर्ण झाले नाही.
}

journal.window.thinking.pace.period.none.finished = { $period }: काहीही पूर्ण झाले नाही

journal.window.thinking.pace.thinking.hours = { $hours_quantity ->
    [one] विचारप्रक्रियेच्या नेहमीच्या तासात. मागील { $hours_count } तासापैकी { $finished_quantity ->
        [one] { $finished_count }
       *[other] { $finished_count }
    } तासात तुमच्या जर्नलने विचारप्रक्रिया पूर्ण केली.
   *[other] विचारप्रक्रियेच्या नेहमीच्या तासात. मागील { $hours_count } तासांपैकी { $finished_quantity ->
        [one] { $finished_count }
       *[other] { $finished_count }
    } तासांत तुमच्या जर्नलने विचारप्रक्रिया पूर्ण केली.
}

journal.window.thinking.pace.typical.level = नेहमीचे { $level }

journal.window.thinking.pace.unfinished.share = तुमच्या जर्नलने चालवलेल्यापैकी { $share }

journal.window.thinking.pressure.dismiss = डिसमिस करा

journal.window.thinking.pressure.local.body = अलीकडच्या लोकल विचारप्रक्रियेच्या अनेक फेऱ्या पूर्ण झाल्या नाहीत. तुम्ही प्रोसेसिंग वापर नसलेल्या वेळी हलवू शकता, कॉम्प्युटरबाहेरच्या पर्यायावर स्विच करू शकता किंवा वापरात नसलेल्या कॉम्प्युटरवर तुमचे जर्नल चालवू शकता.

journal.window.thinking.pressure.local.body.gpu = लोकल मॉडेल सुरू करण्यासाठी GPU मध्ये पुरेशी मोकळी मेमरी नव्हती. तुम्ही प्रोसेसिंग वापर नसलेल्या वेळी हलवू शकता, कॉम्प्युटरबाहेरच्या पर्यायावर स्विच करू शकता किंवा वापरात नसलेल्या कॉम्प्युटरवर तुमचे जर्नल चालवू शकता.

journal.window.thinking.pressure.local.heading = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल विचारप्रक्रियेवर खूप ताण येत आहे

journal.window.thinking.pressure.local.primary = वापर नसलेल्या वेळेचे वेळापत्रक ठरवा

journal.window.thinking.pressure.local.secondary = कॉम्प्युटरबाहेरचे पर्याय पहा

journal.window.thinking.pressure.local.tertiary = वापरात नसलेला कॉम्प्युटर वापरा

journal.window.thinking.pressure.stt.body.fallback = मोकळ्या मेमरीच्या प्रतीक्षेत लोकल स्पीच ट्रान्सक्रिप्शन पॉज झाले आहे. तुमची रेकॉर्डिंग सुरक्षित आहेत आणि मेमरी मोकळी झाल्यावर त्यांचे राहिलेले काम पूर्ण होईल, किंवा कॉम्प्युटरबाहेर ट्रान्सक्राइब करण्यासाठी तुम्ही गोपनीय प्रोसेसिंग उघडू शकता.

journal.window.thinking.pressure.stt.body.measured = मोकळी मेमरी { $floor } GB च्या खाली ({ $available } GB मोकळी) गेल्यामुळे लोकल स्पीच ट्रान्सक्रिप्शन पॉज झाले आहे. तुमची रेकॉर्डिंग सुरक्षित आहेत आणि मेमरी मोकळी झाल्यावर त्यांचे राहिलेले काम पूर्ण होईल, किंवा कॉम्प्युटरबाहेर ट्रान्सक्राइब करण्यासाठी तुम्ही गोपनीय प्रोसेसिंग उघडू शकता.

journal.window.thinking.pressure.stt.heading = स्पीच ट्रान्सक्रिप्शन मेमरीच्या प्रतीक्षेत आहे

journal.window.thinking.pressure.stt.primary = गोपनीय प्रोसेसिंग उघडा

journal.window.thinking.pressure.stt.secondary = तुमचे जर्नल वापरात नसलेल्या कॉम्प्युटरवर हलवा

journal.window.thinking.provider.local = लोकल

journal.window.thinking.response.error.confidential.off.status = गोपनीय प्रोसेसिंग बंद करता आले नाही. पुन्हा प्रयत्न करा, आणि हे होतच राहिल्यास जर्नलची स्थिती तपासा.

journal.window.thinking.response.error.confidential.on.status = गोपनीय प्रोसेसिंग चालू करता आले नाही. पुन्हा प्रयत्न करा, आणि हे होतच राहिल्यास जर्नलची स्थिती तपासा.

journal.window.thinking.response.error.key.check.status = तुमची की तपासता आली नाही. पुन्हा प्रयत्न करा, आणि हे होतच राहिल्यास जर्नलची स्थिती तपासा.

journal.window.thinking.response.error.log.unconfirmed.status = तुमचा बदल सेव्ह झाला, पण तुमच्या जर्नलला त्याच्या लॉग नोंदीची पुष्टी करता आली नाही. जर्नलची स्थिती तपासा.

journal.window.thinking.run.read.activities = { $quantity ->
    [one] या फेरीने { $day } ची { $count } ॲक्टिव्हिटी वाचली.
   *[other] या फेरीने { $day } च्या { $count } ॲक्टिव्हिटी वाचल्या.
}

journal.window.thinking.run.read.activities.since = { $quantity ->
    [one] या फेरीने { $day } ची { $count } ॲक्टिव्हिटी, आणि { $start_time } पासून तुमच्या जर्नलने प्रोसेस केलेले सर्व वाचले.
   *[other] या फेरीने { $day } च्या { $count } ॲक्टिव्हिटी, आणि { $start_time } पासून तुमच्या जर्नलने प्रोसेस केलेले सर्व वाचले.
}

journal.window.thinking.run.read.activities.stories = { $quantity ->
    [one] या फेरीने { $day } ची { $count } ॲक्टिव्हिटी आणि तिचे पूर्ण वर्णन वाचले.
   *[other] या फेरीने { $day } च्या { $count } ॲक्टिव्हिटी वाचल्या, आणि त्यांपैकी { $stories } चे पूर्ण वर्णन वाचले.
}

journal.window.thinking.run.read.entries = { $quantity ->
    [one] या फेरीने { $day } ची { $count } नोंद वाचली.
   *[other] या फेरीने { $day } च्या { $count } नोंदी वाचल्या.
}

journal.window.thinking.run.read.incomplete = या फेरीला त्या दिवसातील सर्व काही वाचता आले नाही.

journal.window.thinking.runs.all.completed = { $runs_quantity ->
    [one] या दिवशीची { $runs_count } फेरी पूर्ण झाली.
   *[other] या दिवशीच्या सर्व { $runs_count } फेऱ्या पूर्ण झाल्या.
}

journal.window.thinking.runs.all.day = फेऱ्या: { $day }

journal.window.thinking.runs.answer.truncated = उत्तर पूर्ण करण्यापूर्वीच मॉडेलची मर्यादा संपली.

journal.window.thinking.runs.column.facet = पैलू

journal.window.thinking.runs.column.model = मॉडेल

journal.window.thinking.runs.column.output = आउटपुट

journal.window.thinking.runs.column.provider = प्रदाता

journal.window.thinking.runs.column.ran = वेळ

journal.window.thinking.runs.column.runtime = रनटाइम

journal.window.thinking.runs.column.status = स्थिती

journal.window.thinking.runs.confirmation.time = शेवटची पुष्टी: { $confirmation_time }

journal.window.thinking.runs.day.none.in.facet = { $runs_quantity ->
    [one] या दिवशी { $runs_count } फेरी, { $facet_name } मध्ये एकही नाही.
   *[other] या दिवशी { $runs_count } फेऱ्या, { $facet_name } मध्ये एकही नाही.
}

journal.window.thinking.runs.facet.all.completed = { $runs_quantity ->
    [one] या दिवशी { $facet_name } मधील { $runs_count } फेरी पूर्ण झाली.
   *[other] या दिवशी { $facet_name } मधील सर्व { $runs_count } फेऱ्या पूर्ण झाल्या.
}

journal.window.thinking.runs.failed.total = { $failed_quantity ->
    [one] { $failed_count } अयशस्वी
   *[other] { $failed_count } अयशस्वी
}

journal.window.thinking.runs.filter.failed.only = फक्त अयशस्वी फेऱ्या

journal.window.thinking.runs.find.experiences = पैलूमध्ये अनुभव शोधणे

journal.window.thinking.runs.group.completed = { $runs_quantity ->
    [one] { $talent_name } ची { $runs_count } फेरी पूर्ण झाली.
   *[other] { $talent_name } च्या { $runs_count } फेऱ्या पूर्ण झाल्या.
}

journal.window.thinking.runs.group.completed.duration = { $runs_quantity ->
    [one] { $talent_name } ची { $runs_count } फेरी पूर्ण झाली, { $duration }.
   *[other] { $talent_name } च्या { $runs_count } फेऱ्या पूर्ण झाल्या, प्रत्येकी { $duration }.
}

journal.window.thinking.runs.group.completed.model = { $runs_quantity ->
    [one] { $model_name } वर { $talent_name } ची { $runs_count } फेरी पूर्ण झाली.
   *[other] { $model_name } वर { $talent_name } च्या { $runs_count } फेऱ्या पूर्ण झाल्या.
}

journal.window.thinking.runs.group.completed.model.duration = { $runs_quantity ->
    [one] { $model_name } वर { $talent_name } ची { $runs_count } फेरी पूर्ण झाली, { $duration }.
   *[other] { $model_name } वर { $talent_name } च्या { $runs_count } फेऱ्या पूर्ण झाल्या, प्रत्येकी { $duration }.
}

journal.window.thinking.runs.group.failed = { $runs_quantity ->
    [one] { $talent_name } ची { $runs_count } फेरी अयशस्वी झाली.
   *[other] { $talent_name } च्या { $runs_count } फेऱ्या अयशस्वी झाल्या.
}

journal.window.thinking.runs.group.failed.duration = { $runs_quantity ->
    [one] { $talent_name } ची { $runs_count } फेरी अयशस्वी झाली, { $duration }.
   *[other] { $talent_name } च्या { $runs_count } फेऱ्या अयशस्वी झाल्या, प्रत्येकी { $duration }.
}

journal.window.thinking.runs.group.failed.model = { $runs_quantity ->
    [one] { $model_name } वर { $talent_name } ची { $runs_count } फेरी अयशस्वी झाली.
   *[other] { $model_name } वर { $talent_name } च्या { $runs_count } फेऱ्या अयशस्वी झाल्या.
}

journal.window.thinking.runs.group.failed.model.duration = { $runs_quantity ->
    [one] { $model_name } वर { $talent_name } ची { $runs_count } फेरी अयशस्वी झाली, { $duration }.
   *[other] { $model_name } वर { $talent_name } च्या { $runs_count } फेऱ्या अयशस्वी झाल्या, प्रत्येकी { $duration }.
}

journal.window.thinking.runs.group.model.line = { $model_name } वर चालली.

journal.window.thinking.runs.group.running = { $runs_quantity ->
    [one] { $talent_name } ची { $runs_count } फेरी अजून सुरू आहे.
   *[other] { $talent_name } च्या { $runs_count } फेऱ्या अजून सुरू आहेत.
}

journal.window.thinking.runs.group.running.model = { $runs_quantity ->
    [one] { $model_name } वर { $talent_name } ची { $runs_count } फेरी अजून सुरू आहे.
   *[other] { $model_name } वर { $talent_name } च्या { $runs_count } फेऱ्या अजून सुरू आहेत.
}

journal.window.thinking.runs.group.summary.model = { $runs_quantity ->
    [one] { $model_name } वर { $talent_name } ची { $runs_count } फेरी.
   *[other] { $model_name } वर { $talent_name } च्या { $runs_count } फेऱ्या.
}

journal.window.thinking.runs.group.summary.model.duration = { $runs_quantity ->
    [one] { $model_name } वर { $talent_name } ची { $runs_count } फेरी, { $duration }.
   *[other] { $model_name } वर { $talent_name } च्या { $runs_count } फेऱ्या, प्रत्येकी { $duration }.
}

journal.window.thinking.runs.group.total.and.failed = { $runs_quantity ->
    [one] { $runs_count } फेरी · { $failed_quantity ->
        [one] { $failed_count }
       *[other] { $failed_count }
    } अयशस्वी
   *[other] { $runs_count } फेऱ्या · { $failed_quantity ->
        [one] { $failed_count }
       *[other] { $failed_count }
    } अयशस्वी
}

journal.window.thinking.runs.none.for.facet = या दिवशी कोणत्याही फेरीत { $facet_name } नाही.

journal.window.thinking.runs.quoted.task = "{ $task }"

journal.window.thinking.runs.review.experiences = ओव्हरलॅप होणारे अनुभव तपासणे

journal.window.thinking.runs.show.more = { $next_quantity ->
    [one] आणखी { $next_count } फेरी दाखवा · { $remaining_quantity ->
        [one] { $remaining_count }
       *[other] { $remaining_count }
    } बाकी
   *[other] आणखी { $next_count } फेऱ्या दाखवा · { $remaining_quantity ->
        [one] { $remaining_count }
       *[other] { $remaining_count }
    } बाकी
}

journal.window.thinking.runs.status.completed = पूर्ण झाली

journal.window.thinking.runs.status.failed = अयशस्वी

journal.window.thinking.runs.status.running = सुरू आहे

journal.window.thinking.runs.status.unknown = अज्ञात

journal.window.thinking.runs.suggest.facts = घटकांबद्दल तथ्ये सुचवणे

journal.window.thinking.runs.talent.exact.id = अचूक ID: { $talent_id }

journal.window.thinking.runs.total = { $runs_quantity ->
    [one] { $runs_count } फेरी
   *[other] { $runs_count } फेऱ्या
}

journal.window.thinking.runs.updated.days.reason = शेवटच्या दैनंदिन विचारप्रक्रियेनंतर या दिवसांमध्ये काहीतरी जोडले किंवा बदलले गेले आहे, किंवा ते अजून पूर्ण झालेले नाही.

journal.window.thinking.runs.updated.days.summary = { $quantity ->
    [one] 1 दिवसाची विचारप्रक्रिया अजून बाकी आहे
   *[other] { $count } दिवसांची विचारप्रक्रिया अजून बाकी आहे
}

journal.window.thinking.runs.updated.days.year = { $quantity ->
    [one] { $year } · { $count } दिवस
   *[other] { $year } · { $count } दिवस
}

journal.window.thinking.schedule.awake.mac.desktop = तुमचे जर्नल या वेळेत फक्त तुमचा mac जागा असतानाच प्रोसेस करते. System Settings उघडा, Energy निवडा आणि "Prevent automatic sleeping when the display is off" चालू करा. mac थोड्या वेळासाठी बॅकग्राउंडमध्ये जागा होतो तेव्हा तुमचे जर्नल मॉडेलचे काम थांबवून ठेवते.

journal.window.thinking.schedule.awake.mac.laptop = तुमचे जर्नल या वेळेत फक्त तुमचा mac जागा असतानाच प्रोसेस करते. System Settings उघडा, Battery निवडा, मग Options, आणि "Prevent automatic sleeping on power adapter when the display is off" चालू करा (हे कॉम्प्युटर प्लग इन असून झाकण उघडे असताना लागू होते). mac थोड्या वेळासाठी बॅकग्राउंडमध्ये जागा होतो तेव्हा तुमचे जर्नल मॉडेलचे काम थांबवून ठेवते.

journal.window.thinking.schedule.awake.other = तुमचे जर्नल या वेळेत फक्त तुमच्या जर्नलचा कॉम्प्युटर जागा असतानाच प्रोसेस करते.

journal.window.thinking.schedule.battery.label = बॅटरीवर असताना प्रोसेसिंग पॉज करा

journal.window.thinking.schedule.battery.note = तुमच्या जर्नलचा कॉम्प्युटर प्लग इन होईपर्यंत विचारप्रक्रिया थांबवून ठेवते आणि लोकल मॉडेल मेमरीतून काढते.

journal.window.thinking.schedule.display.label = डिस्प्ले स्लीपमध्ये असताना

journal.window.thinking.schedule.display.sub = सुरू करण्यापूर्वी डिस्प्ले बंद झाल्यावर दोन मिनिटे वाट पाहते.

journal.window.thinking.schedule.display.windows = windows वर डिस्प्ले स्लीप ओळखणे अजून उपलब्ध नाही.

journal.window.thinking.schedule.heading = तुमचे जर्नल केव्हा प्रोसेस करते

journal.window.thinking.schedule.intro = प्रोसेसिंग वापर नसलेल्या वेळी हलवून किंवा सर्व अद्ययावत असताना लोकल मॉडेल मेमरीतून काढून दिवसा तुमच्या जर्नलचा कॉम्प्युटर शांत ठेवा.

journal.window.thinking.schedule.mode.deferred.label = फक्त वापर नसलेल्या वेळी

journal.window.thinking.schedule.mode.deferred.sub = खालीलपैकी एक नियम लागू होईपर्यंत प्रोसेसिंग थांबवून ठेवा.

journal.window.thinking.schedule.mode.realtime.label = लगेच

journal.window.thinking.schedule.mode.realtime.sub = नवीन रेकॉर्डिंग आणि स्क्रीन जशा येतील तशा प्रोसेस करा.

journal.window.thinking.schedule.no.active.rule = वापर नसलेल्या वेळेचा किमान एक नियम चालू करा, नाहीतर प्रोसेसिंग पॉजच राहील.

journal.window.thinking.schedule.save = वेळापत्रक सेव्ह करा

journal.window.thinking.schedule.save.error = वेळापत्रक सेव्ह करता आले नाही. पुन्हा प्रयत्न करा.

journal.window.thinking.schedule.saved = वेळापत्रक सेव्ह झाले.

journal.window.thinking.schedule.unload.label = विचारप्रक्रिया करत नसताना लोकल मॉडेल मेमरीतून काढा

journal.window.thinking.schedule.unload.note = 10 मिनिटे वापरात नसताना किंवा वापर नसलेल्या वेळेबाहेर लोकल मॉडेलची मेमरी मोकळी करते आणि गरज पडल्यावर आपोआप पुन्हा लोड करते.

journal.window.thinking.schedule.window.from = पासून

journal.window.thinking.schedule.window.label = दररोजच्या एका ठराविक वेळेत

journal.window.thinking.schedule.window.same.time = सुरू होण्याची आणि संपण्याची वेळ वेगळी असली पाहिजे, नाहीतर ही वेळ बंदच राहते.

journal.window.thinking.schedule.window.to = पर्यंत

journal.window.thinking.section.heading.claude = Claude

journal.window.thinking.section.heading.gemini = Gemini

journal.window.thinking.section.heading.gpt = GPT

journal.window.thinking.section.heading.local = लोकल

journal.window.thinking.section.heading.run.instructions = फेरीच्या सूचना

journal.window.thinking.section.heading.runs = फेऱ्या

journal.window.thinking.section.heading.saved.request = सेव्ह केलेली विनंती

journal.window.thinking.section.heading.thoughts.per.hour = तासानुसार विचार

journal.window.thinking.section.heading.where.the.thinking.happens = विचारप्रक्रिया कुठे चालते

journal.window.thinking.section.heading.your.journal.s.computer.can.t = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल विचारप्रक्रिया चालू शकत नाही

journal.window.thinking.setup.spare.body = तुम्ही वापरात नसलेल्या डेस्कटॉप किंवा नेहमी सुरू राहणाऱ्या कॉम्प्युटरवरही तुमचे जर्नल चालवू शकता आणि या कॉम्प्युटरवरून तुमच्या नेटवर्कमार्गे त्याला कनेक्ट करू शकता. आधी येथे सेटअप पूर्ण करा, किंवा त्या कॉम्प्युटरवर थेट solstone इंस्टॉल करा.

journal.window.thinking.setup.spare.summary = त्याऐवजी तुमच्या जर्नलसाठी वापरात नसलेला कॉम्प्युटर वापरायचा का?

journal.window.thinking.spare.footer.link = वापरात नसलेल्या कॉम्प्युटरवर तुमचे जर्नल चालवा →

journal.window.thinking.spare.footer.prompt = तुमचा नेहमीचा कॉम्प्युटर पूर्णपणे हलका ठेवायचा का?

journal.window.thinking.spare.heading = वापरात नसलेल्या कॉम्प्युटरवर तुमचे जर्नल चालवा

journal.window.thinking.spare.intro = तुमचे जर्नल घरातील जुन्या डेस्कटॉप किंवा नेहमी सुरू राहणाऱ्या कॉम्प्युटरवर राहू शकते, तर तुमचा नेहमीचा कॉम्प्युटर हलका राहतो आणि तुमच्या नेटवर्कवरून कनेक्ट होतो. तुमचे जर्नल खाजगी आणि फक्त तुमचेच राहते.

journal.window.thinking.spare.step1.action = बॅकअप उघडा

journal.window.thinking.spare.step1.body = एन्क्रिप्टेड बॅकअप चालू करा आणि तुमचा इतिहास नीट हलवण्यासाठी तुमची रिकव्हरी की सेव्ह करा.

journal.window.thinking.spare.step1.heading = 1. या जर्नलचा बॅकअप घ्या

journal.window.thinking.spare.step2.action = इंस्टॉल मार्गदर्शक उघडा

journal.window.thinking.spare.step2.body = वापरात नसलेल्या कॉम्प्युटरवर solstone इंस्टॉल करा आणि सेटअपदरम्यान "बॅकअपमधून रिस्टोअर करा" निवडा.

journal.window.thinking.spare.step2.heading = 2. वापरात नसलेल्या कॉम्प्युटरवर solstone इंस्टॉल करा

journal.window.thinking.spare.step3.body = वापरात नसलेला कॉम्प्युटर सुरू झाल्यावर, तुमचा नेहमीचा कॉम्प्युटर पेअर करण्यासाठी त्यावर नेटवर्क उघडा जेणेकरून तुम्ही तुमच्या नेटवर्कवरून जर्नल वाचू, त्यात शोधू आणि त्याच्यासोबत शेअर करू शकाल.

journal.window.thinking.spare.step3.heading = 3. तुमचा नेहमीचा कॉम्प्युटर पेअर करा

journal.window.thinking.status.active = सक्रिय

journal.window.thinking.status.off = बंद

journal.window.thinking.status.text.about.older.days = जुन्या दिवसांबद्दल

journal.window.thinking.status.text.add.a.key.or.endpoint = किंवा की / एंडपॉइंट वापरा →

journal.window.thinking.status.text.continue.in.browser = ब्राउझरमध्ये पुढे सुरू ठेवा →

journal.window.thinking.status.text.details = तपशील →

journal.window.thinking.status.text.downloading.the.local.model = लोकल मॉडेल डाउनलोड होत आहे.

journal.window.thinking.status.text.manage = व्यवस्थापित करा →

journal.window.thinking.status.text.manage.endpoint = एंडपॉइंट व्यवस्थापित करा →

journal.window.thinking.status.text.no.busy.hour.yet = अजून एकही व्यस्त तास नाही

journal.window.thinking.status.text.not.available = उपलब्ध नाही

journal.window.thinking.status.text.not.in.use.while.confidential.processing = गोपनीय प्रोसेसिंग चालू असताना वापरात नाही.

journal.window.thinking.status.text.not.in.use.while.your.own = तुमचा स्वतःचा एंडपॉइंट सेट केलेला असताना वापरात नाही.

journal.window.thinking.status.text.of.the.thinking.was.about.older = विचारप्रक्रिया जुन्या दिवसांबद्दल होती

journal.window.thinking.status.text.older.days = जुने दिवस

journal.window.thinking.status.text.one.at.a.time.the.one = एका वेळी एकच. ठिपका असलेला पर्याय सध्या सक्रिय आहे.

journal.window.thinking.status.text.pick.a.different.provider = ‹ दुसरा प्रदाता निवडा

journal.window.thinking.status.text.pick.one.of.these.or.choose = यांपैकी एक निवडा किंवा नंतर निवडा.

journal.window.thinking.status.text.pick.one.use.local.when.it = एक निवडा: तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल चालवा, गोपनीय प्रोसेसिंग वापरा किंवा तुमचे स्वतःचे मॉडेल कनेक्ट करा.

journal.window.thinking.status.text.recent.days = अलीकडचे दिवस

journal.window.thinking.status.text.right.now = आत्ताच

journal.window.thinking.status.text.run.a.thinking.model.right.in = थेट तुमच्या जर्नलमध्येच विचारप्रक्रिया मॉडेल चालवा.

journal.window.thinking.status.text.set.up = सेट अप करा →

journal.window.thinking.status.text.set.up.the.bundled.model = बंडल केलेले मॉडेल सेट अप करा →

journal.window.thinking.status.text.thinking = ‹ विचारप्रक्रिया

journal.window.thinking.status.text.thoughts.that.day = त्या दिवशीचे विचार

journal.window.thinking.status.text.turn.off.confidential.processing.first.then = आधी गोपनीय प्रोसेसिंग बंद करा, आणि मग बंडल केलेल्या लोकल मॉडेलवर स्विच करा.

journal.window.thinking.status.text.turn.on.local = लोकल चालू करा →

journal.window.thinking.status.text.typical.hour = नेहमीचा तास

journal.window.thinking.status.text.use.a.google.ai.studio.key = Google AI Studio की वापरा.

journal.window.thinking.status.text.using.endpoint.manage = एंडपॉइंट वापरत आहे · व्यवस्थापित करा →

journal.window.thinking.status.text.you.can.switch.back.anytime = तुम्ही कधीही परत स्विच करू शकता.

journal.window.thinking.status.text.you.re.pointed.at.your.own = तुमचा स्वतःचा एंडपॉइंट सेट केलेला आहे. बंडल केलेले मॉडेल चालवण्यासाठी तो काढून टाका

journal.window.thinking.status.text.your.journal.hasn.t.finished.any = मागील 30 दिवसांत तुमच्या जर्नलने कोणतीही विचारप्रक्रिया पूर्ण केलेली नाही. ते झाल्यावर, तिचा वेग येथे दिसेल.

journal.window.thinking.sub.bundled.local.thinking.isn.t.available = जिथे तुमचे जर्नल आहे तिथे बंडल केलेली लोकल विचारप्रक्रिया उपलब्ध नाही.

journal.window.thinking.sub.checking.local.readiness = लोकल तयारी तपासत आहे.

journal.window.thinking.sub.couldn.t.check.local.setup = लोकल सेटअप तपासता आला नाही

journal.window.thinking.sub.couldn.t.get.local.thinking.ready = लोकल विचारप्रक्रिया तयार करता आली नाही

journal.window.thinking.sub.local.setup.is.not.finished.yet = लोकल सेटअप पूर्ण झालेला नाही

journal.window.thinking.sub.local.thinking.isn.t.ready.yet = लोकल विचारप्रक्रिया अजून तयार नाही

journal.window.thinking.sub.setting.up.a.local.model = लोकल मॉडेल सेट अप होत आहे…

journal.window.thinking.sub.starting.the.local.model = लोकल मॉडेल सुरू होत आहे…

journal.window.thinking.sub.you.re.pointed.at.your.own = तुमचा स्वतःचा एंडपॉइंट सेट केलेला आहे

journal.window.thinking.sub.your.journal.s.computer.can.run = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल मॉडेल चालू शकते

journal.window.thinking.sub.your.journal.s.computer.can.t = तुमच्या जर्नलच्या कॉम्प्युटरवर ते अजून चालू शकत नाही

journal.window.thinking.sub.your.journal.s.computer.can.t.variant2 = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल विचारप्रक्रिया चालू शकत नाही

journal.window.thinking.sub.your.journal.s.computer.needs.more = तुमच्या जर्नलच्या कॉम्प्युटरला लोकल विचारप्रक्रियेसाठी अधिक मेमरीची गरज आहे

journal.window.thinking.sub.your.own.endpoint.didn.t.answer = तुमच्या स्वतःच्या एंडपॉइंटने उत्तर दिले नाही

journal.window.thinking.text.loading.thinking.settings = विचारप्रक्रियेच्या सेटिंग्ज लोड होत आहेत…

journal.window.thinking.thinking.brain.headline.can.t.reach.confidential.processing.right = सध्या गोपनीय प्रोसेसिंगशी संपर्क होत नाही

journal.window.thinking.thinking.brain.headline.checking.on.thinking = विचारप्रक्रिया तपासत आहे

journal.window.thinking.thinking.brain.headline.confidential.processing.isn.t.active.for = या साइन-इन नोंदणीसाठी गोपनीय प्रोसेसिंग सुरू नाही

journal.window.thinking.thinking.brain.headline.local.thinking.isn.t.running = लोकल विचारप्रक्रिया सुरू नाही

journal.window.thinking.thinking.brain.headline.setting.up.local.thinking = लोकल विचारप्रक्रिया सेट अप होत आहे

journal.window.thinking.thinking.brain.headline.thinking.is.ready = विचारप्रक्रिया तयार आहे

journal.window.thinking.thinking.brain.headline.thinking.isn.t.set.up.yet = विचारप्रक्रिया अजून सेट अप केलेली नाही

journal.window.thinking.thinking.brain.headline.thinking.needs.attention = विचारप्रक्रियेकडे लक्ष देण्याची गरज आहे

journal.window.thinking.thinking.brain.headline.thinking.status.unavailable = विचारप्रक्रियेची स्थिती उपलब्ध नाही

journal.window.thinking.thinking.brain.reason.a.check.is.already.running = तपासणी आधीच सुरू आहे

journal.window.thinking.thinking.brain.reason.chatgpt.usage.limit.reached = ChatGPT वापराची मर्यादा गाठली

journal.window.thinking.thinking.brain.reason.checking.now = आत्ता तपासत आहे

journal.window.thinking.thinking.brain.reason.confidential.processing.isn.t.active.for = या साइन-इन नोंदणीसाठी गोपनीय प्रोसेसिंग सुरू नाही

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.model = मॉडेलशी कनेक्ट करता आले नाही

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.provider = प्रदात्याशी कनेक्ट करता आले नाही

journal.window.thinking.thinking.brain.reason.couldn.t.reach.the.service.to = पडताळणी करण्यासाठी सेवेशी संपर्क करता आला नाही

journal.window.thinking.thinking.brain.reason.hardware.verification.is.unavailable = हार्डवेअर पडताळणी उपलब्ध नाही

journal.window.thinking.thinking.brain.reason.it.needs.supported.hardware = त्यासाठी सपोर्ट असलेले हार्डवेअर लागते

journal.window.thinking.thinking.brain.reason.no.key.added.yet = अजून एकही की जोडलेली नाही

journal.window.thinking.thinking.brain.reason.not.checked.yet = अजून तपासले नाही

journal.window.thinking.thinking.brain.reason.nothing.chosen.yet = अजून काहीही निवडलेले नाही

journal.window.thinking.thinking.brain.reason.ok = ठीक आहे

journal.window.thinking.thinking.brain.reason.signed.out.of.chatgpt = ChatGPT मधून साइन आउट झाले

journal.window.thinking.thinking.brain.reason.the.answer.couldn.t.be.read = उत्तर वाचता आले नाही

journal.window.thinking.thinking.brain.reason.the.check.couldn.t.finish = तपासणी पूर्ण करता आली नाही

journal.window.thinking.thinking.brain.reason.the.check.was.cut.short = तपासणी अर्धवट थांबली

journal.window.thinking.thinking.brain.reason.the.key.was.refused = की नाकारली गेली

journal.window.thinking.thinking.brain.reason.the.last.check.can.t.be = शेवटची तपासणी वाचता येत नाही

journal.window.thinking.thinking.brain.reason.the.last.check.didn.t.finish = शेवटची तपासणी पूर्ण झाली नाही

journal.window.thinking.thinking.brain.reason.the.last.check.is.out.of = शेवटची तपासणी जुनी झाली आहे

journal.window.thinking.thinking.brain.reason.the.last.check.was.interrupted = शेवटची तपासणी मध्येच थांबली

journal.window.thinking.thinking.brain.reason.the.local.model.changed.since.it = तपासल्यापासून लोकल मॉडेल बदलले आहे

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.installed = लोकल मॉडेल अजून इंस्टॉल केलेले नाही

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.running = लोकल मॉडेल सुरू नाही

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.can = लोकल मॉडेलची स्थिती वाचता येत नाही

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.is = लोकल मॉडेलची स्थिती जुनी झाली आहे

journal.window.thinking.thinking.brain.reason.the.local.model.stopped.responding = लोकल मॉडेलने प्रतिसाद देणे थांबवले

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the = मॉडेलने तपासणीला उत्तर दिले नाही

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the.variant2 = मॉडेलने अपेक्षित उत्तर दिले नाही

journal.window.thinking.thinking.brain.reason.the.model.isn.t.available.right = मॉडेल सध्या उपलब्ध नाही

journal.window.thinking.thinking.brain.reason.the.model.wasn.t.found = मॉडेल आढळले नाही

journal.window.thinking.thinking.brain.reason.the.provider.s.usage.limit.was = प्रदात्याच्या वापराची मर्यादा गाठली

journal.window.thinking.thinking.brain.reason.the.request.was.turned.down = विनंती नाकारली गेली

journal.window.thinking.thinking.brain.reason.the.service.didn.t.pass.verification = सेवा पडताळणीत उत्तीर्ण झाली नाही

journal.window.thinking.thinking.brain.reason.the.thinking.settings.need.fixing = विचारप्रक्रियेच्या सेटिंग्ज दुरुस्त करणे गरजेचे आहे

journal.window.thinking.thinking.brain.reason.this.chatgpt.account.isn.t.eligible = हे ChatGPT खाते पात्र नाही

journal.window.thinking.thinking.brain.reason.your.endpoint.isn.t.fully.set = तुमचा एंडपॉइंट अजून पूर्णपणे सेट अप झालेला नाही

journal.window.thinking.thinking.brain.reason.your.journal.needs.to.verify.the = तुमच्या जर्नलने सेवेची पुन्हा पडताळणी करणे गरजेचे आहे

journal.window.thinking.thinking.component.status.unknown.unknown = अज्ञात

journal.window.thinking.thinking.response.error.or.detail.a.required.field.is.missing = आवश्यक फील्ड रिकामे आहे.

journal.window.thinking.thinking.response.error.or.detail.attempt.id.is.required = attempt_id आवश्यक आहे

journal.window.thinking.thinking.response.error.or.detail.byo.local.endpoint.is.active = BYO लोकल एंडपॉइंट सक्रिय आहे

journal.window.thinking.thinking.response.error.or.detail.choose.which.model.to.use.with = आधी तुमच्या कीसोबत कोणते मॉडेल वापरायचे ते निवडा.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned = गोपनीय प्रोसेसिंग बंद करता आले नाही. पुन्हा प्रयत्न करा, आणि हे होतच राहिल्यास जर्नलची स्थिती तपासा.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned.variant2 = गोपनीय प्रोसेसिंग चालू करता आले नाही. पुन्हा प्रयत्न करा, आणि हे होतच राहिल्यास जर्नलची स्थिती तपासा.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.being.turned = गोपनीय प्रोसेसिंग आधीच चालू केले जात आहे. सेवा पोर्टलमध्ये ते चालू करणे पूर्ण करा.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.set.up = गोपनीय प्रोसेसिंग आधीच सेट अप आहे.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.not.active = गोपनीय प्रोसेसिंग सुरू नाही.

journal.window.thinking.thinking.response.error.or.detail.endpoint.url.must.be.an.http = endpoint_url हा होस्ट असलेला http किंवा https URL असला पाहिजे

journal.window.thinking.thinking.response.error.or.detail.local.status.can.t.be.changed = लोकल स्थिती सध्या बदलता येत नाही; पुन्हा तपासा

journal.window.thinking.thinking.response.error.or.detail.local.status.changed.check.again = लोकल स्थिती बदलली; पुन्हा तपासा

journal.window.thinking.thinking.response.error.or.detail.local.thinking.can.t.start.on = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल विचारप्रक्रिया सुरू होऊ शकत नाही.

journal.window.thinking.thinking.response.error.or.detail.model.must.be.a.non.empty = model ही रिकामी नसलेली स्ट्रिंग असली पाहिजे.

journal.window.thinking.thinking.response.error.or.detail.no.data.provided = कोणताही डेटा दिला नाही

journal.window.thinking.thinking.response.error.or.detail.one.of.those.values.couldn.t = त्यांपैकी एक मूल्य वापरता आले नाही.

journal.window.thinking.thinking.response.error.or.detail.operation.already.running = क्रिया आधीच सुरू आहे

journal.window.thinking.thinking.response.error.or.detail.runtime.retry.requires.the.current.recovery = रनटाइम पुन्हा प्रयत्नासाठी सध्याची रिकव्हरी स्थिती आवश्यक आहे

journal.window.thinking.thinking.response.error.or.detail.that.request.had.no.data.in = त्या विनंतीत कोणताही डेटा नव्हता.

journal.window.thinking.thinking.response.error.or.detail.that.setting.couldn.t.be.saved = एक मूल्य अवैध असल्यामुळे ती सेटिंग सेव्ह करता आली नाही.

journal.window.thinking.thinking.response.error.or.detail.that.url.needs.to.start.with = तो URL http:// किंवा https:// ने सुरू होणे आणि त्यात होस्टचे नाव असणे गरजेचे आहे.

journal.window.thinking.thinking.response.error.or.detail.those.settings.couldn.t.be.saved = त्या सेटिंग्ज सध्या व्यस्त असल्यामुळे सेव्ह करता आल्या नाहीत. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.thinking.thinking.response.error.or.detail.value.must.be.a.string = value ही स्ट्रिंग असली पाहिजे

journal.window.thinking.thinking.response.error.or.detail.value.must.not.be.empty = value रिकामे असू नये

journal.window.thinking.thinking.response.error.or.detail.your.change.was.saved.but.your = तुमचा बदल सेव्ह झाला, पण तुमच्या जर्नलला त्याच्या लॉग नोंदीची पुष्टी करता आली नाही. जर्नलची स्थिती तपासा.

journal.window.thinking.thinking.response.error.or.detail.your.key.couldn.t.be.checked = तुमची की तपासता आली नाही. पुन्हा प्रयत्न करा, आणि हे होतच राहिल्यास जर्नलची स्थिती तपासा.

journal.window.thinking.thinking.response.error.or.detail.your.settings.are.busy.try.again = तुमच्या सेटिंग्ज व्यस्त आहेत. पुन्हा प्रयत्न करा.

journal.window.thinking.tooltip.this.run.left.no.log = या फेरीने कोणताही लॉग ठेवला नाही

journal.window.thinking.visible.text.active = सक्रिय

journal.window.thinking.visible.text.all = सर्व

journal.window.thinking.visible.text.all.runs.for.this.day = या दिवशीच्या सर्व फेऱ्या

journal.window.thinking.visible.text.busiest.hour = सर्वाधिक व्यस्त तास

journal.window.thinking.visible.text.catching.up = राहिलेले काम पूर्ण करत आहे

journal.window.thinking.visible.text.check.back.soon = लवकरच पुन्हा तपासा.

journal.window.thinking.visible.text.checking = तपासत आहे

journal.window.thinking.visible.text.checking.local.readiness = लोकल तयारी तपासत आहे

journal.window.thinking.visible.text.couldn.t.load.runs = फेऱ्या लोड करता आल्या नाहीत

journal.window.thinking.visible.text.couldn.t.load.that.output = ते आउटपुट लोड करता आले नाही

journal.window.thinking.visible.text.couldn.t.load.that.run = ती फेरी लोड करता आली नाही

journal.window.thinking.visible.text.couldn.t.load.the.current.template = सध्याचे टेम्पलेट लोड करता आले नाही

journal.window.thinking.visible.text.didn.t.finish = पूर्ण झाले नाही

journal.window.thinking.visible.text.each.thought.is.one.run.your = प्रत्येक विचार ही तुमच्या जर्नलने पूर्ण केलेली एक फेरी असते, ती पूर्ण झालेल्या तासात मोजली जाते.

journal.window.thinking.visible.text.it.needs.supported.hardware = त्यासाठी सपोर्ट असलेले हार्डवेअर लागते.

journal.window.thinking.visible.text.loading.current.template = सध्याचे टेम्पलेट लोड होत आहे…

journal.window.thinking.visible.text.loading.output = आउटपुट लोड होत आहे…

journal.window.thinking.visible.text.loading.run.details = फेरीचा तपशील लोड होत आहे…

journal.window.thinking.visible.text.loading.runs = फेऱ्या लोड होत आहेत…

journal.window.thinking.visible.text.loading.thinking.settings = विचारप्रक्रियेच्या सेटिंग्ज लोड होत आहेत…

journal.window.thinking.visible.text.loading.your.processing.setup = तुमचा प्रोसेसिंग सेटअप लोड होत आहे…

journal.window.thinking.visible.text.minimum.requirements = किमान आवश्यकता ↗

journal.window.thinking.visible.text.no.failed.runs.match.this.view = या व्ह्यूशी जुळणाऱ्या कोणत्याही अयशस्वी फेऱ्या नाहीत

journal.window.thinking.visible.text.no.request.text.was.saved.for = या फेरीसाठी कोणताही विनंती मजकूर सेव्ह केला गेला नाही.

journal.window.thinking.visible.text.no.runs.in.this.facet.on = या दिवशी या पैलूमध्ये कोणत्याही फेऱ्या नाहीत

journal.window.thinking.visible.text.no.runs.of.this.kind.on = या दिवशी या प्रकारच्या कोणत्याही फेऱ्या नाहीत

journal.window.thinking.visible.text.no.runs.on.this.day = या दिवशी कोणत्याही फेऱ्या नाहीत

journal.window.thinking.visible.text.no.runs.on.this.day.match = या दिवशीच्या कोणत्याही फेऱ्या सध्याच्या व्ह्यूशी जुळत नाहीत. सर्व फेऱ्या किंवा दुसरा दिवस वापरून पहा.

journal.window.thinking.visible.text.off = बंद

journal.window.thinking.visible.text.older.days = जुने दिवस

journal.window.thinking.visible.text.one.at.a.time.the.one = एका वेळी एकच. ठिपका असलेला पर्याय सध्या सक्रिय आहे.

journal.window.thinking.visible.text.pick = निवडा

journal.window.thinking.visible.text.reading.your.journal.s.thinking = तुमच्या जर्नलची विचारप्रक्रिया वाचत आहे…

journal.window.thinking.visible.text.recent.days = अलीकडचे दिवस

journal.window.thinking.visible.text.run.a.thinking.model.right.in = थेट तुमच्या जर्नलमध्येच विचारप्रक्रिया मॉडेल चालवा.

journal.window.thinking.visible.text.run.log = फेऱ्यांचा लॉग

journal.window.thinking.visible.text.runs.appear.here.when.processing.takes = प्रोसेसिंग सुरू झाल्यावर फेऱ्या येथे दिसतात.

journal.window.thinking.visible.text.show.all.facets = सर्व पैलू दाखवा

journal.window.thinking.visible.text.show.all.runs = सर्व फेऱ्या दाखवा

journal.window.thinking.visible.text.still.working = काम अजून सुरू आहे…

journal.window.thinking.visible.text.stored.text = साठवलेला मजकूर

journal.window.thinking.visible.text.thinking.hasn.t.caught.up.with = या दिवसांची विचारप्रक्रिया अजून बाकी आहे:

journal.window.thinking.visible.text.this.run.doesn.t.have.a = या फेरीचे सेव्ह केलेले आउटपुट नाही.

journal.window.thinking.visible.text.this.run.is.still.in.progress = ही फेरी अजून सुरू आहे.

journal.window.thinking.visible.text.this.uses.the.current.template.and = हे सध्याचे टेम्पलेट आणि सेटिंग्ज वापरते, या फेरीने वापरलेल्या पूर्ण सूचना नव्हे. प्लेसहोल्डर रिकामे असू शकतात.

journal.window.thinking.visible.text.thoughts.per.hour = तासानुसार विचार

journal.window.thinking.visible.text.thoughts.per.hour.couldn.t.be = तासानुसार विचार वाचता आले नाहीत.

journal.window.thinking.visible.text.try.again = पुन्हा प्रयत्न करा

journal.window.thinking.visible.text.typical.hour = नेहमीचा तास

journal.window.thinking.visible.text.use.a.google.ai.studio.key = Google AI Studio की वापरा.

journal.window.thinking.visible.text.use.an.anthropic.api.key = Anthropic API की वापरा.

journal.window.thinking.visible.text.use.an.openai.api.key = OpenAI API की वापरा.

journal.window.thinking.visible.text.you.re.pointed.at.your.own = तुमचा स्वतःचा एंडपॉइंट सेट केलेला आहे. बंडल केलेले मॉडेल चालवण्यासाठी तो काढून टाका

journal.window.thinking.window.explanation.checking.whether.your.journal.s.computer = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल मॉडेल चालू शकते का ते तपासत आहे.

journal.window.thinking.window.explanation.choose.another.thinking.option.your.journal = विचारप्रक्रियेचा दुसरा पर्याय निवडा. तुम्ही ते करेपर्यंत तुमचे जर्नल सर्व काही ठेवते.

journal.window.thinking.window.explanation.choose.or.check.your.model.in = सेटअपमध्ये तुमचे मॉडेल निवडा किंवा तपासा.

journal.window.thinking.window.explanation.choose.where.the.thinking.happens.your = विचारप्रक्रिया कुठे चालते ते निवडा. तुम्ही ते करेपर्यंत तुमचे जर्नल सर्व काही ठेवते.

journal.window.thinking.window.explanation.couldn.t.check.local.setup = लोकल सेटअप तपासता आला नाही.

journal.window.thinking.window.explanation.couldn.t.check.local.setup.check = लोकल सेटअप तपासता आला नाही. थोड्या वेळाने पुन्हा तपासा.

journal.window.thinking.window.explanation.couldn.t.finish.that.request = ती विनंती पूर्ण करता आली नाही.

journal.window.thinking.window.explanation.couldn.t.get.local.thinking.ready = लोकल विचारप्रक्रिया तयार करता आली नाही.

journal.window.thinking.window.explanation.couldn.t.tell.whether.your.journal = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल मॉडेल चालू शकते का हे समजले नाही.

journal.window.thinking.window.explanation.each.day.of.the.last.by = मागील 30 दिवसांपैकी प्रत्येक दिवस, त्या दिवसाच्या नेहमीच्या तासानुसार

journal.window.thinking.window.explanation.each.hour.of.the.last = मागील 24 पैकी प्रत्येक तास

journal.window.thinking.window.explanation.each.hour.of.the.last.days = मागील 7 दिवसांपैकी प्रत्येक तास

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing = गोपनीय प्रोसेसिंग सेट अप करणे पूर्ण करा

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing.your = गोपनीय प्रोसेसिंग सेट अप करणे पूर्ण करा. तुम्ही ते करेपर्यंत तुमचे जर्नल सर्व काही ठेवते.

journal.window.thinking.window.explanation.finish.setting.up.local.thinking = लोकल विचारप्रक्रिया सेट अप करणे पूर्ण करा

journal.window.thinking.window.explanation.finish.setting.up.local.thinking.your = लोकल विचारप्रक्रिया सेट अप करणे पूर्ण करा. तुम्ही ते करेपर्यंत तुमचे जर्नल सर्व काही ठेवते.

journal.window.thinking.window.explanation.finish.setting.up.your.own.model = तुमचे स्वतःचे मॉडेल सेट अप करणे पूर्ण करा

journal.window.thinking.window.explanation.finish.setting.up.your.own.model.variant2 = तुमचे स्वतःचे मॉडेल सेट अप करणे पूर्ण करा. तुम्ही ते करेपर्यंत तुमचे जर्नल सर्व काही ठेवते.

journal.window.thinking.window.explanation.installed.but.it.won.t.start = इंस्टॉल झाले आहे, पण तुमच्या जर्नलच्या कॉम्प्युटरवर सुरू होत नाही.

journal.window.thinking.window.explanation.installed.waiting.for.processing.to.confirm = इंस्टॉल झाले आहे. प्रोसेसिंगकडून ते तयार असल्याची पुष्टी होण्याची वाट पाहत आहे.

journal.window.thinking.window.explanation.local.setup.couldn.t.be.cancelled = लोकल सेटअप रद्द करता आला नाही. थोड्या वेळाने पुन्हा तपासा.

journal.window.thinking.window.explanation.local.setup.didn.t.start.check = लोकल सेटअप सुरू झाला नाही. थोड्या वेळाने पुन्हा तपासा.

journal.window.thinking.window.explanation.local.setup.is.already.running.check = लोकल सेटअप आधीच सुरू आहे. थोड्या वेळाने पुन्हा तपासा.

journal.window.thinking.window.explanation.local.thinking.couldn.t.be.turned = लोकल विचारप्रक्रिया चालू करता आली नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.thinking.window.explanation.local.thinking.is.getting.ready.your = लोकल विचारप्रक्रिया तयार होत आहे. ती तयार होईपर्यंत तुमचे जर्नल सर्व काही ठेवते.

journal.window.thinking.window.explanation.local.thinking.isn.t.available.where = जिथे तुमचे जर्नल आहे तिथे लोकल विचारप्रक्रिया उपलब्ध नाही

journal.window.thinking.window.explanation.local.thinking.isn.t.ready.yet = लोकल विचारप्रक्रिया अजून तयार नाही.

journal.window.thinking.window.explanation.no.detail.was.recorded.for.this = या पायरीसाठी कोणत्याही तपशिलाची नोंद नाही

journal.window.thinking.window.explanation.not.set.up.on.your.journal = तुमच्या जर्नलच्या कॉम्प्युटरवर अजून सेट अप केलेले नाही.

journal.window.thinking.window.explanation.point.at.a.bar.or.select = बारवर टॅप करा किंवा पॉइंट करा, किंवा चार्ट निवडा आणि बाण की वापरा.

journal.window.thinking.window.explanation.qwen.b.local = Qwen 3.5 4B (लोकल)

journal.window.thinking.window.explanation.some.run.details.aren.t.available = काही फेऱ्यांचा तपशील सध्या उपलब्ध नाही.

journal.window.thinking.window.explanation.that.run.isn.t.available = ती फेरी उपलब्ध नाही.

journal.window.thinking.window.explanation.tool.call.did.not.complete = टूल कॉल पूर्ण झाला नाही

journal.window.thinking.window.explanation.your.journal.s.computer.can.t = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल विचारप्रक्रिया चालू शकत नाही

journal.window.thinking.window.explanation.your.journal.s.computer.can.t.variant2 = तुमच्या जर्नलच्या कॉम्प्युटरवर लोकल विचारप्रक्रिया चालू शकत नाही. तुम्ही तयार असाल तेव्हा दुसरी पद्धत निवडा. तोपर्यंत तुमचे जर्नल सर्व काही ठेवते.

journal.window.thinking.window.explanation.your.model.is.ready.you.can = तुमचे मॉडेल तयार आहे. तुम्ही ते सेटअपमध्ये बदलू शकता.

journal.window.thinking.window.explanation.your.own.endpoint.couldn.t.be = तुमचा स्वतःचा एंडपॉइंट काढून टाकता आला नाही. थोड्या वेळाने पुन्हा प्रयत्न करा.

journal.window.thinking.window.state.text.a.saved.key = सेव्ह केलेली की

journal.window.thinking.window.state.text.confidential.processing = गोपनीय प्रोसेसिंग

journal.window.thinking.window.state.text.continue.in.browser = ब्राउझरमध्ये पुढे सुरू ठेवा →

journal.window.thinking.window.state.text.couldn.t.check = तपासता आले नाही

journal.window.thinking.window.state.text.did.not.complete = पूर्ण झाले नाही

journal.window.thinking.window.state.text.endpoint.cleared = एंडपॉइंट काढून टाकला

journal.window.thinking.window.state.text.endpoint.saved = एंडपॉइंट सेव्ह झाला

journal.window.thinking.window.state.text.entity.detection = घटक शोधणे

journal.window.thinking.window.state.text.entity.facts = घटकांची तथ्ये

journal.window.thinking.window.state.text.just.now = आत्ताच

journal.window.thinking.window.state.text.not.active = सक्रिय नाही

journal.window.thinking.window.state.text.not.ready = तयार नाही

journal.window.thinking.window.state.text.not.yet = अजून नाही

journal.window.thinking.window.state.text.possible.names = संभाव्य नावे

journal.window.thinking.window.state.text.run.log = फेऱ्यांचा लॉग

journal.window.thinking.window.state.text.screen.descriptions = स्क्रीनची वर्णने

journal.window.thinking.window.state.text.setup.needed = सेटअप गरजेचा

journal.window.thinking.window.state.text.still.running = अजून सुरू आहे

journal.window.thinking.window.state.text.thinking.events = विचारप्रक्रिया इव्हेंट

journal.window.thinking.window.state.text.tool.calls = टूल कॉल

journal.window.thinking.window.state.text.under = 1% पेक्षा कमी

journal.window.thinking.window.state.text.your.endpoint = तुमचा एंडपॉइंट

journal.window.speakers.source.system = सिस्टम ऑडिओ

journal.window.speakers.source.imported = इंपोर्ट केलेले

journal.window.speakers.error.voice.required = हा आवाज पुन्हा उघडा. टर्मिनलमध्ये `solstone call speakers presence CLUSTER_ID` चालवा. त्यानंतर `--lines-digest CODE` देऊन आवाजाला नाव देण्याचा किंवा डिसमिस करण्याचा पुन्हा प्रयत्न करा.

journal.window.speakers.error.voice.update = या आवाजाला नाव देण्यासाठी solstone अपडेट करा.

journal.window.speakers.line.confirm.refresh = वक्त्याची पुष्टी झाली. तुमचे जर्नल सारांश अपडेट करेल.

journal.window.speakers.line.correct.refresh = ओळ दुरुस्त केली. तुमचे जर्नल सारांश अपडेट करेल.
