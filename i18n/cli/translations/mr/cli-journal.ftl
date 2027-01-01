journal.cli.about.os.release.unavailable = about: { $release_file } उपलब्ध नाही: { $error }

journal.cli.about.resource.unavailable = जर्नलविषयीची माहिती वाचता आली नाही. तुमचे जर्नल सुरू आहे याची खात्री करा आणि पुन्हा प्रयत्न करा.

journal.cli.about.usage.journal = वापर: { $syntax }

journal.cli.about.usage.remote = वापर: { $syntax }

journal.cli.client.date.short = { $weekday } { $day } { $month }

journal.cli.client.date.short.year = { $weekday } { $day } { $month } '{ $year }

journal.cli.client.erase.backups.conflict = त्रुटी: { $from_backups } किंवा { $skip_backups } पैकी एक निवडा, दोन्ही नाही.

journal.cli.client.erase.backups.missing = त्रुटी: बॅकअप सेट अप केलेला नाही, त्यामुळे ज्यातून हे काढून टाकता येईल असा कोणताही बॅकअप नाही.

journal.cli.client.erase.backups.next = पुढे हे तुमच्या बॅकअपमधून काढून टाकले जाईल.

journal.cli.client.erase.backups.resume = बॅकअप पुन्हा सुरू केल्यावर हे तुमच्या बॅकअपमधून काढून टाकले जाईल.

journal.cli.client.erase.backups.unavailable.here = त्रुटी: तुमचे जर्नल बॅकअपमधून गोष्टी काढून टाकू शकत नाही. फक्त जर्नलमधून मिटवण्यासाठी { $skip_backups } वापरा.

journal.cli.client.erase.backups.unchecked = त्रुटी: तुमचे जर्नल आत्ता बॅकअप तपासू शकले नाही. पुन्हा प्रयत्न करा, किंवा बॅकअपमधून न काढता मिटवण्यासाठी { $skip_backups } वापरा.

journal.cli.client.error.detail = त्रुटी: { $detail }

journal.cli.client.error.malformed = जर्नलचा प्रतिसाद वाचता आला नाही.

journal.cli.client.error.not.set.up = तुमचे जर्नल अजून सेट अप झालेले नाही. सेटअप पूर्ण करा आणि पुन्हा प्रयत्न करा.

journal.cli.client.error.port.closed = या पोर्टवरून लोकल ॲक्सेस बंद आहे. तुमचे जर्नल ज्या खात्यात चालते ते खाते वापरा, योग्य जर्नल निवडलेले आहे याची खात्री करा आणि { $variable } शिवाय पुन्हा प्रयत्न करा.

journal.cli.client.error.target.unavailable = निवडलेल्या जर्नलशी संपर्क होत नाही. ते सुरू आहे आणि सॉकेट किंवा पोर्ट त्याचेच आहे याची खात्री करा. TCP पोर्ट निवडण्यासाठी { $variable } सेट करा.

journal.cli.client.error.target.unavailable.v2 = निवडलेल्या जर्नलशी संपर्क होत नाही. तुमचे जर्नल सुरू आहे याची खात्री करा ({ $up_cmd } चालवा, journal ॲप उघडा किंवा { $doctor_cmd } तपासा), किंवा TCP पोर्ट निवडण्यासाठी { $variable } सेट करा. कोडिंग एजंट कनेक्ट करण्यासाठी { $mcp_cmd } चालवा.

journal.cli.client.error.timeout = जर्नलने वेळेत प्रतिसाद दिला नाही.

journal.cli.client.error.unreachable = { $http } वरून तुमच्या जर्नलशी संपर्क होत नाही.

journal.cli.client.error.unreachable.v2 = { $http } वरून तुमच्या जर्नलशी संपर्क होत नाही. तुमचे जर्नल सुरू आहे याची खात्री करा ({ $up_cmd } चालवा, journal ॲप उघडा किंवा { $doctor_cmd } तपासा). कोडिंग एजंट कनेक्ट करण्यासाठी { $mcp_cmd } चालवा.

journal.cli.client.error.unreadable = जर्नलकडून न वाचता येणारी त्रुटी आली.

journal.cli.client.lock.acquire = सोबतच्या फाइलचे लॉक मिळवता आले नाही: { $error }

journal.cli.client.lock.open = लॉक फाइल उघडता आली नाही: { $error }

journal.cli.client.missing.argument = त्रुटी: { $argument } आर्ग्युमेंट दिलेले नाही

journal.cli.client.network.cli.pair.join.hint = हे डिव्हाइस लिंक करण्यासाठी वापरा:

journal.cli.client.network.cli.pair.local.network.closed = पेअरिंग सुरू करता येत नाही. तुमचे जर्नल तुमच्या नेटवर्कवरील डिव्हाइससाठी बंद आहे. तुमच्या नेटवर्कवरून दुसरे डिव्हाइस पेअर करण्यासाठी `{ $call_open }` चालवा, किंवा रिलेवरून पेअर करण्यासाठी तुमचे खाजगी नेटवर्क चालू करा.

journal.cli.client.network.cli.pair.no.lan.address = पेअरिंग सुरू करता येत नाही. तुमचे जर्नल अजून कोणत्याही नेटवर्क पत्त्यावर उपलब्ध नाही. कुठूनही पेअर करण्यासाठी तुमचे खाजगी नेटवर्क चालू करा, किंवा हे डिव्हाइस तुमच्या घराच्या नेटवर्कशी जोडा.

journal.cli.client.network.clients.empty = कोणतेही अधिकृत क्लायंट नाहीत.

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  शेवटचे दिसले { $when }

journal.cli.client.network.device.fingerprint.absent = { $fingerprint } फिंगरप्रिंट असलेले कोणतेही पेअर केलेले डिव्हाइस नाही

journal.cli.client.network.device.label.absent = { $label } लेबल असलेले कोणतेही पेअर केलेले डिव्हाइस नाही

journal.cli.client.network.device.label.cleared = डिव्हाइसचे लेबल: (काढून टाकले)

journal.cli.client.network.device.label.set = डिव्हाइसचे लेबल सेट केले: { $label }

journal.cli.client.network.devices.empty = अजून कोणतेही डिव्हाइस लिंक केलेले नाही.

journal.cli.client.network.devices.seen = - { $label } · जोडले { $added } · शेवटचे दिसले { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = पेअर केलेली डिव्हाइस: { $total }

journal.cli.client.network.journal.id = जर्नल ID:       { $id }

journal.cli.client.network.label.options = त्रुटी: { $label } किंवा { $clear } पैकी एक सांगा

journal.cli.client.network.linked.systems.heading = लिंक केलेल्या सिस्टम:

journal.cli.client.network.listen.state = { $protocol } स्थिती: (लाइव्ह स्थितीसाठी { $convey } { $path } तपासा)

journal.cli.client.network.local.network.open = तुमचे जर्नल तुमच्या नेटवर्कवरील डिव्हाइससाठी खुले आहे. त्याच नेटवर्कवरील डिव्हाइस त्यासोबत थेट पेअर होऊ शकतात.

journal.cli.client.network.local.network.this.pc = तुमचे जर्नल तुमच्या नेटवर्कवरील डिव्हाइससाठी बंद आहे. या कॉम्प्युटरवरील { $brand } ॲप अजूनही पेअर होते, आणि तुमचे खाजगी नेटवर्क चालू झाल्यावर इतर डिव्हाइस रिलेवरून पेअर होतात.

journal.cli.client.network.local.network.windows.asks = journal ला तुमचे नेटवर्क वापरता येईल का असे Windows विचारू शकते. साध्या खात्यावर ॲडमिनिस्ट्रेटरने अनुमती देणे आवश्यक असते. Windows ने विचारले नाही आणि डिव्हाइसचा तुमच्या जर्नलशी संपर्क होत नसेल, तर Windows मधील पूर्वीच्या निवडीमुळे journal अडवले गेले असू शकते. ॲडमिनिस्ट्रेटर { $security } मध्ये { $firewall } अंतर्गत त्याला अनुमती देऊ शकतात.

journal.cli.client.network.mark.none = सेटअपदरम्यान जर्नलची खूण निश्चित केली जाते तेव्हा तुमच्या जर्नलची ओळख तयार होते.

journal.cli.client.network.mark.unavailable = तुमच्या जर्नलची खूण: आत्ता उपलब्ध नाही

journal.cli.client.network.observer.pause = { $verb } अजून उपलब्ध नाही.

journal.cli.client.network.operation = क्रिया: { $phase }

journal.cli.client.network.option.float = त्रुटी: या पर्यायासाठी दशांश संख्या आवश्यक आहे.

journal.cli.client.network.pair.complete = पेअरिंग विनंती पूर्ण झाली; डिव्हाइस `{ $command }` मध्ये दिसायला हवे.

journal.cli.client.network.pair.device = डिव्हाइस: { $device }

journal.cli.client.network.pair.expired = वेळ संपली. पेअरिंग कोडची मुदत संपली.

journal.cli.client.network.pair.fingerprint = { $ca } फिंगरप्रिंट: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = खूण: { $mark }

journal.cli.client.network.pair.paired = पेअर केले: { $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent } { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }फिंगरप्रिंट: { $fingerprint }

journal.cli.client.network.pair.wait = लिंक केलेल्या सिस्टमची वाट पाहत आहे…

journal.cli.client.network.portal.approve = मंजुरीसाठी पुढे सुरू ठेवा → { $url }

journal.cli.client.network.posture.direct = पोहोचण्याची पद्धत: थेट

journal.cli.client.network.posture.private = पोहोचण्याची पद्धत: खाजगी नेटवर्क

journal.cli.client.network.private.enrolled = नावनोंदणी: होय

journal.cli.client.network.private.link.needs.subscription = तुमचे खाजगी नेटवर्क अजून चालू नाही. तुमची संमती सेव्ह केली आहे. सेवा पोर्टलमध्ये ते चालू करणे पूर्ण करा, नंतर येथे पुन्हा चालू करा:

journal.cli.client.network.private.link.setting.up = तुमचे खाजगी नेटवर्क सेट अप होत आहे...

journal.cli.client.network.private.link.subscribing = तुमचे खाजगी नेटवर्क अजून चालू नाही. तुमची संमती सेव्ह केली आहे. एका तासाच्या आत सेवा पोर्टलमध्ये ते चालू करणे पूर्ण करा, आणि तुमचे जर्नल ते आपोआप लागू करेल:

journal.cli.client.network.private.state.enabled = स्थिती: चालू

journal.cli.client.network.private.state.inconsistent = स्थिती: दुरुस्तीची गरज

journal.cli.client.network.private.state.not.enabled = स्थिती: चालू नाही

journal.cli.client.network.private.state.other = स्थिती: { $state }

journal.cli.client.network.private.state.unknown = स्थिती: अज्ञात

journal.cli.client.network.private.unenrolled = नावनोंदणी: नाही

journal.cli.client.network.reach.direct = पोहोचण्याची पद्धत: थेट

journal.cli.client.network.reach.private = पोहोचण्याची पद्धत: खाजगी नेटवर्क

journal.cli.client.network.relay.url = रिले URL: { $url }

journal.cli.client.network.role.invalid = अवैध भूमिका; अपेक्षित पर्यायांपैकी एक: { $phone }, { $observer }

journal.cli.client.network.status.enrolled = नावनोंदणी:      होय

journal.cli.client.network.status.network.enabled = खाजगी नेटवर्क: चालू

journal.cli.client.network.status.network.inconsistent = खाजगी नेटवर्क: दुरुस्तीची गरज

journal.cli.client.network.status.network.not.enabled = खाजगी नेटवर्क: चालू नाही

journal.cli.client.network.status.network.other = खाजगी नेटवर्क: { $state }

journal.cli.client.network.status.network.unknown = खाजगी नेटवर्क: अज्ञात

journal.cli.client.network.status.relay = रिले URL:       { $url }

journal.cli.client.network.status.relay.absent = रिले URL:       नाही

journal.cli.client.network.status.unenrolled = नावनोंदणी:      नाही

journal.cli.client.network.time.day = { $quantity ->
    [one] { $quantity } दिवसापूर्वी
   *[other] { $quantity } दिवसांपूर्वी
    }

journal.cli.client.network.time.hour = { $quantity ->
    [one] { $quantity } तासापूर्वी
   *[other] { $quantity } तासांपूर्वी
    }

journal.cli.client.network.time.minute = { $quantity ->
    [one] { $quantity } मिनिटापूर्वी
   *[other] { $quantity } मिनिटांपूर्वी
    }

journal.cli.client.network.time.month = { $quantity ->
    [one] { $quantity } महिन्यापूर्वी
   *[other] { $quantity } महिन्यांपूर्वी
    }

journal.cli.client.network.time.second = { $quantity ->
    [one] { $quantity } सेकंदापूर्वी
   *[other] { $quantity } सेकंदांपूर्वी
    }

journal.cli.client.network.time.week = { $quantity ->
    [one] { $quantity } आठवड्यापूर्वी
   *[other] { $quantity } आठवड्यांपूर्वी
    }

journal.cli.client.network.timeout.integer = त्रुटी: { $flag } पर्यायासाठी पूर्णांक आवश्यक आहे.

journal.cli.client.network.unpaired = अनपेअर केले.

journal.cli.client.option.required = त्रुटी: { $option } पर्याय आवश्यक आहे.

journal.cli.client.option.unknown = त्रुटी: अज्ञात पर्याय { $option }.

journal.cli.client.option.value = त्रुटी: { $option } पर्यायासाठी आर्ग्युमेंट आवश्यक आहे.

journal.cli.client.port.invalid = { $variable } हा 1 ते 65535 मधील पूर्णांक असायला हवा.

journal.cli.client.qr.too.large = लिंक टर्मिनल { $qr } कोड म्हणून दाखवण्यासाठी खूप मोठी आहे; वरची लिंक कॉपी करा.

journal.cli.client.stdin.read = नेटिव्ह { $brand } { $input } वाचता आले नाही: { $error }

journal.cli.client.transport.timeout = { $method } { $path } ने लोकल { $service } टाइमआउट ओलांडला (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } ने लोकल { $service } टाइमआउट ओलांडला (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = '{ $name }' ट्रॅशमध्ये हलवले.

journal.cli.client.trash.moved.day = '{ $name }' ट्रॅशमध्ये हलवले. ते परत न मिळवल्यास { $day } मिटवले जाईल.

journal.cli.client.trash.moved.failed = '{ $name }' ट्रॅशमध्ये हलवले. ते आत्ता मिटवता आले नाही.

journal.cli.client.trash.moved.failed.day = '{ $name }' ट्रॅशमध्ये हलवले. ते आत्ता मिटवता आले नाही. ते परत न मिळवल्यास { $day } मिटवले जाईल.

journal.cli.grab.alternatives.days = उपलब्ध दिवस (सर्वात जवळचे 5):

journal.cli.grab.alternatives.screens = { $day }/{ $stream }/{ $segment } मधील उपलब्ध स्क्रीन:

journal.cli.grab.alternatives.segments = { $day }/{ $stream } मधील उपलब्ध भाग:

journal.cli.grab.alternatives.streams = { $day } मधील उपलब्ध स्ट्रीम:

journal.cli.grab.error.captured.not.analyzed = { $segment } मधील स्क्रीन { $screen } मध्ये व्हिडिओ आहे, पण विश्लेषण नाही

journal.cli.grab.error.day.not.found = दिवस { $day } सापडला नाही

journal.cli.grab.error.decode.failed.ids = फ्रेम ID डीकोड करता आले नाहीत: { $ids }

journal.cli.grab.error.decode.invalid.rgb = व्हिडिओ डीकोड करता आला नाही: अवैध RGB फ्रेम

journal.cli.grab.error.decode.no.video = व्हिडिओ डीकोड करता आला नाही: व्हिडिओ स्ट्रीम नाही

journal.cli.grab.error.decode.video = व्हिडिओ डीकोड करता आला नाही: { $error }

journal.cli.grab.error.decoder.init = व्हिडिओ डीकोडर सुरू करता आला नाही: { $error }

journal.cli.grab.error.force.requires.out = { $force_flag } साठी { $out_flag } आवश्यक आहे

journal.cli.grab.error.frame.id.positive = फ्रेम ID धन पूर्णांक असायला हवेत: '{ $token }' मिळाले

journal.cli.grab.error.frame.id.unique = फ्रेम ID वेगळे असायला हवेत: { $frame_id }

journal.cli.grab.error.frame.not.found = { $segment } साठी { $screen } मध्ये फ्रेम ID { $frame_id } सापडला नाही

journal.cli.grab.error.invalid.frame.id = अवैध फ्रेम ID

journal.cli.grab.error.invalid.level4 = अवैध स्तर 4 पेलोड

journal.cli.grab.error.invalid.level5a = अवैध स्तर 5a पेलोड

journal.cli.grab.error.invalid.render.payload = अवैध रेंडर पेलोड

journal.cli.grab.error.invalid.segment.key = भागाची की { $segment } वैध { $format } स्वरूपात नाही

journal.cli.grab.error.io = { $path } वापरता आला नाही: { $error }

journal.cli.grab.error.legacy.schema = स्क्रीन फाइल frame_id आधीची स्कीमा वापरते; फ्रेम निवड उपलब्ध नाही

journal.cli.grab.error.multiple.ids.require.out = एकापेक्षा जास्त फ्रेम ID साठी { $out_flag } आवश्यक आहे

journal.cli.grab.error.out.exists = आउटपुट पाथ आधीच अस्तित्वात आहे ({ $force_flag } वापरा): { $paths }

journal.cli.grab.error.out.extension = { $out_flag } चा शेवट { $extensions } ने व्हायला हवा

journal.cli.grab.error.out.filename = आउटपुट पाथला वैध फाइलचे नाव नाही

journal.cli.grab.error.out.requires.five.tokens = { $out_flag } साठी day, stream, segment, screen आणि frame-id आवश्यक आहेत

journal.cli.grab.error.save.image = इमेज सेव्ह करता आली नाही: { $error }

journal.cli.grab.error.screen.not.found = { $day }/{ $stream }/{ $segment } मध्ये स्क्रीन { $screen } सापडली नाही

journal.cli.grab.error.segment.not.found = { $day }/{ $stream } मध्ये भाग { $segment } सापडला नाही

journal.cli.grab.error.segment.two.folders = { $day } मध्ये { $segment } भागाची दोन फोल्डर आहेत आणि दोन्हीमध्ये स्क्रीन आहेत. तुम्हाला कोणते हवे आहे ते grab ला समजत नाही, त्यामुळे एक थेट उघडा:

journal.cli.grab.error.stream.not.found = { $day } मध्ये स्ट्रीम { $stream } सापडली नाही

journal.cli.grab.error.timestamp.finite = टाइमस्टँप मर्यादित संख्या असायला हवा

journal.cli.grab.error.timestamp.invalid = अवैध टाइमस्टँप

journal.cli.grab.error.timestamp.range = टाइमस्टँप अनुमत मर्यादेबाहेर आहे

journal.cli.grab.error.too.many.tokens = grab जास्तीत जास्त 5 टोकन स्वीकारते: day stream segment screen frame-id

journal.cli.grab.error.unsupported.level = या आउटपुट स्तराला सपोर्ट नाही

journal.cli.grab.error.unsupported.level.named = या आउटपुट स्तराला सपोर्ट नाही: { $level }

journal.cli.grab.error.video.missing = { $segment } मधील स्क्रीन { $screen } साठी मूळ व्हिडिओ सापडला नाही

journal.cli.grab.error.video.missing.with.reason = { $reason }; फक्त मेटाडेटा ॲक्सेस अजूनही यामार्फत उपलब्ध आहे: { $command }

journal.cli.grab.frame.note.error = त्रुटी: { $text }

journal.cli.grab.header.abs.time = abs_time

journal.cli.grab.header.connector = कनेक्टर

journal.cli.grab.header.day = दिवस

journal.cli.grab.header.end = शेवट

journal.cli.grab.header.frame.id = frame_id

journal.cli.grab.header.frames.analyzed = frames_analyzed

journal.cli.grab.header.notes = नोट्स

journal.cli.grab.header.position = स्थान

journal.cli.grab.header.primary = मुख्य

journal.cli.grab.header.screen = स्क्रीन

journal.cli.grab.header.screens = स्क्रीन

journal.cli.grab.header.segment = भाग

journal.cli.grab.header.segments = भाग

journal.cli.grab.header.start = सुरुवात

journal.cli.grab.header.status = स्थिती

journal.cli.grab.header.stream = स्ट्रीम

journal.cli.grab.header.streams = स्ट्रीम

journal.cli.grab.header.timestamp = टाइमस्टँप

journal.cli.grab.level4.empty = या स्क्रीनच्या तपासणीत कोणत्याही योग्य फ्रेम नाहीत.

journal.cli.grab.level4.footer = तपासा:       { $inspect_command }{ $line_break }एक सेव्ह करा:  { $save_one_command }{ $line_break }अनेक सेव्ह करा: { $save_many_command }{ $line_break }{ $line_break }फ्रेम काढणे कसे चालते:{ $line_break }  फ्रेम सेव्ह करण्यासाठी grab सुरुवातीपासून तुम्ही मागितलेल्या सर्वात मोठ्या{ $line_break }  frame_id पर्यंत व्हिडिओ डीकोड करतो. एकाच वेळी 7,12,23 सेव्ह केल्यास फक्त 23{ $line_break }  सेव्ह करण्याइतक्याच फ्रेम डीकोड होतात. एकाच स्क्रीनच्या फ्रेम एकत्र मागा.{ $line_break }  अनेक फ्रेम सेव्ह करतानाही PATH साठी इमेज फाइलचे नाव वापरा.

journal.cli.grab.level4.legacy = 0 फ्रेम तपासल्या: फाइल frame_id आधीची स्कीमा वापरते

journal.cli.grab.level4.missing.video = सेव्ह मोड उपलब्ध नाही: { $reason }.{ $line_break }वरचा फ्रेम मेटाडेटा अजूनही वाचता येतो.{ $line_break }{ $line_break }तपासा: { $command }

journal.cli.grab.level5a.footer = सेव्ह करा: { $save_command }{ $line_break }बॅच: { $batch_command }

journal.cli.grab.level5a.frame = फ्रेम: { $value }

journal.cli.grab.level5a.jsonl = JSONL: { $value }

journal.cli.grab.level5a.notes = नोट्स: { $value }

journal.cli.grab.level5a.screen = स्क्रीन: { $value }

journal.cli.grab.level5a.time = वेळ: { $value }

journal.cli.grab.level5a.video = व्हिडिओ: { $value }

journal.cli.grab.missing.reason.offload = तुमच्या बॅकअपमध्ये कॉपी झाल्यानंतर तुम्ही मूळ व्हिडिओ हटवला

journal.cli.grab.missing.reason.owner = तुम्ही मूळ व्हिडिओ हटवला

journal.cli.grab.missing.reason.policy = तुमच्या ठेवण्याच्या कालावधीच्या सेटिंग्जनी त्यावर खूण केल्यानंतर तुम्ही मूळ व्हिडिओ हटवला

journal.cli.grab.missing.reason.trash = मूळ व्हिडिओ ट्रॅशमध्ये आहे; तुम्ही तो सेटिंग्जमधून परत मिळवू शकता

journal.cli.grab.missing.reason.unknown = मूळ व्हिडिओ आता तुमच्या जर्नलमध्ये नाही

journal.cli.grab.next = पुढे: { $command }

journal.cli.grab.saved = { $path } सेव्ह केले

journal.cli.grab.status.analyzed = तपासलेले

journal.cli.grab.status.captured = व्हिडिओ सेव्ह झाला, विश्लेषण उपलब्ध नाही

journal.cli.grab.status.missing.offload = तपासलेले; तुमच्या बॅकअपमध्ये कॉपी झाल्यानंतर तुम्ही मूळ व्हिडिओ हटवला

journal.cli.grab.status.missing.owner = तपासलेले; तुम्ही मूळ व्हिडिओ हटवला

journal.cli.grab.status.missing.policy = तपासलेले; तुमच्या ठेवण्याच्या कालावधीच्या सेटिंग्जनी त्यावर खूण केल्यानंतर तुम्ही मूळ व्हिडिओ हटवला

journal.cli.grab.status.missing.trash = तपासलेले; मूळ व्हिडिओ ट्रॅशमध्ये आहे

journal.cli.grab.status.missing.unknown = तपासलेले; मूळ व्हिडिओ आता तुमच्या जर्नलमध्ये नाही

journal.cli.install.archive.binary = आर्काइव्हमध्ये { $binary_name } नाही

journal.cli.install.archive.digest = { $algorithm } जुळला नाही: अपेक्षित { $expected }, मिळाले { $actual }

journal.cli.install.archive.download = डाउनलोड अयशस्वी: { $message }

journal.cli.install.archive.host = डाउनलोड होस्ट नाकारला: { $host }

journal.cli.install.archive.origin = { $host } येथील डाउनलोड मूळ स्रोत उपलब्ध नाही: { $message }

journal.cli.install.archive.path = आर्काइव्हमधील फाइल लक्ष्याच्या बाहेर जात आहे: { $path }

journal.cli.install.archive.redirect = डाउनलोड रीडिरेक्ट टप्प्यांची मर्यादा ओलांडली: { $limit }

journal.cli.install.archive.scheme = { $host } साठी डाउनलोड स्कीम नाकारली: { $scheme }

journal.cli.install.archive.size = { $quantity ->
    [one] डाउनलोड आकार जुळला नाही: { $expected } बाइट अपेक्षित होता, { $actual } मिळाले
   *[other] डाउनलोड आकार जुळला नाही: { $expected } बाइट अपेक्षित होते, { $actual } मिळाले
    }

journal.cli.install.archive.userinfo = डाउनलोड URL मधील पत्त्यात userinfo नसावे: { $authority }

journal.cli.install.backend.metal = बॅकएंड दिल्यास तो "metal" असायला हवा

journal.cli.install.backend.unavailable = मागितलेले लोकल बॅकएंड या प्लॅटफॉर्मवर उपलब्ध नाही

journal.cli.install.component.packaged = बिल्डमधील दोष: हा कॉम्पोनंट पॅकेजमध्येच येतो, पुन्हा प्रयत्न करून काही उपयोग होणार नाही

journal.cli.install.component.unfetched = बिल्डमधील दोष: हे बिल्ड हा कॉम्पोनंट डाउनलोड करत नाही, पुन्हा प्रयत्न करून काही उपयोग होणार नाही

journal.cli.install.coreml.asset.digest = parakeet { $coreml } फाइलचा हॅश { $file } साठी जुळला नाही: अपेक्षित { $expected }, आढळले { $found }

journal.cli.install.coreml.asset.incomplete = स्पीच मॉडेल फाइल अपूर्ण आहे

journal.cli.install.coreml.asset.missing = parakeet { $coreml } फाइल नाही: { $file }; ती इंस्टॉल करण्यासाठी वापरा: { $install_command }

journal.cli.install.coreml.asset.read = { $file } वाचता आली नाही: { $error }

journal.cli.install.coreml.asset.size = parakeet { $coreml } फाइलचा आकार { $file } साठी जुळला नाही: अपेक्षित { $expected }, आढळले { $found }

journal.cli.install.coreml.attempt.changed = स्पीच इंस्टॉलेशनचा प्रयत्न बदलला.

journal.cli.install.coreml.cache.directory = parakeet { $coreml } सेंटिनल कॅशे डिरेक्टरी ({ $installed }) कॉन्फिगर केलेल्या ({ $configured }) डिरेक्टरीशी जुळत नाही

journal.cli.install.coreml.catalog.conflict = { $artifact } कॅटलॉगच्या ओळींमध्ये आवृत्त्यांची विसंगती आहे

journal.cli.install.coreml.catalog.empty = { $artifact } कॅटलॉगच्या कोणत्याही ओळी सापडल्या नाहीत

journal.cli.install.coreml.catalog.mismatch = parakeet { $coreml } कॅटलॉग आवृत्ती जुळली नाही: आढळले { $found }, अपेक्षित { $expected }

journal.cli.install.coreml.platform = parakeet { $coreml } ला फक्त { $host } वर सपोर्ट आहे, { $os_name }/{ $arch } वर नाही

journal.cli.install.coreml.publication.lock = जागी ठेवण्याचे लॉक मिळवता आले नाही: { $error }

journal.cli.install.coreml.publish.restore = { $error }; रिस्टोअर करता आले नाही: { $restore }

journal.cli.install.coreml.sentinel.not.ready = parakeet { $coreml } सेंटिनल तयार नाही: { $path }; ते इंस्टॉल करण्यासाठी वापरा: { $install_command }

journal.cli.install.coreml.sentinel.removed = जागी ठेवण्यापूर्वी आधीचे सेंटिनल काढून टाकले गेले

journal.cli.install.cuda.integrity = cuda रनटाइम अखंडता तपासणी अयशस्वी

journal.cli.install.disk.insufficient = मॉडेल डाउनलोड पूर्ण करण्यासाठी पुरेशी जागा नाही

journal.cli.install.fingerprint.artifact = { $field } नाही

journal.cli.install.fingerprint.backend = बॅकएंड नाही

journal.cli.install.fingerprint.missing = प्रयत्नाचे फिंगरप्रिंट नाही

journal.cli.install.fingerprint.runtime = रनटाइम आर्टिफॅक्ट की नाही

journal.cli.install.fit.artifact.local = लोकल प्रदात्याच्या फाइल

journal.cli.install.fit.artifact.parakeet = parakeet.cpp स्पीच मॉडेल

journal.cli.install.fit.artifact.rfdetr = rf-detr.cpp फाइल

journal.cli.install.fit.check.disk = डिस्क

journal.cli.install.fit.check.gpu = gpu

journal.cli.install.fit.check.platform = प्लॅटफॉर्म

journal.cli.install.fit.check.ram = ram

journal.cli.install.fit.disk.insufficient = { $requirement } साठी डिस्कवर पुरेशी जागा नाही (आवश्यक { $required } GB, उपलब्ध { $available } GB)

journal.cli.install.fit.disk.insufficient.named = { $requirement } साठी डिस्कवर पुरेशी जागा नाही (आवश्यक { $required } GB, उपलब्ध { $available } GB): { $known }

journal.cli.install.fit.disk.insufficient.named.unknown = { $requirement } साठी डिस्कवर पुरेशी जागा नाही (आवश्यक { $required } GB, उपलब्ध { $available } GB): { $known }; { $unknown } साठी डाउनलोड आकार अज्ञात

journal.cli.install.fit.disk.insufficient.unknown = { $requirement } साठी डिस्कवर पुरेशी जागा नाही (आवश्यक { $required } GB, उपलब्ध { $available } GB); { $unknown } साठी डाउनलोड आकार अज्ञात

journal.cli.install.fit.disk.item.cuda.tarball = CUDA llama-server tarball

journal.cli.install.fit.disk.item.gguf.model = GGUF मॉडेल

journal.cli.install.fit.disk.item.llama.tarball = llama-server tarball

journal.cli.install.fit.disk.item.mlx.model = MLX मॉडेल

journal.cli.install.fit.disk.item.mmproj = mmproj

journal.cli.install.fit.disk.item.parakeet.model = parakeet GGUF मॉडेल

journal.cli.install.fit.disk.item.rfdetr.cli = rf-detr CLI बायनरी

journal.cli.install.fit.disk.item.rfdetr.model = rf-detr GGUF मॉडेल

journal.cli.install.fit.disk.ok = { $required } GB { $requirement } साठी { $available } GB मोकळी जागा आहे

journal.cli.install.fit.disk.ok.unknown = { $available } GB मोकळी जागा आहे; { $requirement } साठी { $required } GB आवश्यक; { $unknown } साठी डाउनलोड आकार अज्ञात

journal.cli.install.fit.disk.overflow = उपलब्ध डिस्क जागेचा ओव्हरफ्लो

journal.cli.install.fit.disk.requirement.bundled = बंडल केलेल्या फाइलचे इंस्टॉलेशन

journal.cli.install.fit.disk.requirement.downloads = ज्ञात डाउनलोड

journal.cli.install.fit.disk.unavailable = { $path } येथील उपलब्ध डिस्क जागा पडताळता आली नाही: { $error }

journal.cli.install.fit.disk.unavailable.unknown = { $path } येथील उपलब्ध डिस्क जागा पडताळता आली नाही: { $error }; { $unknown } साठी डाउनलोड आकार अज्ञात

journal.cli.install.fit.disk.unsupported = या प्लॅटफॉर्मवर डिस्कवरील जागेच्या तपासणीला सपोर्ट नाही

journal.cli.install.fit.gpu.cuda.memory.unknown = निवडलेले बॅकएंड { $backend } आहे: { $reason }; GPU मेमरी अज्ञात आहे

journal.cli.install.fit.gpu.cuda.ok = CUDA बॅकएंड निवडले: { $reason }

journal.cli.install.fit.gpu.cuda.ok.cpu = CUDA बॅकएंड निवडले: { $reason }; एक मॉडेल तुमच्या GPU वर चालते; या कॉम्प्युटरवर ट्रान्सक्रिप्शन तुमच्या CPU वर चालते

journal.cli.install.fit.gpu.cuda.ok.unified = CUDA बॅकएंड निवडले: { $reason }; GPU टियरिंग मेमरी सिस्टमची MemAvailable वापरते

journal.cli.install.fit.gpu.cuda.ok.unified.cpu = CUDA बॅकएंड निवडले: { $reason }; GPU टियरिंग मेमरी सिस्टमची MemAvailable वापरते; एक मॉडेल तुमच्या GPU वर चालते; या कॉम्प्युटरवर ट्रान्सक्रिप्शन तुमच्या CPU वर चालते

journal.cli.install.fit.gpu.cuda.probe.unavailable = NVIDIA GPU चाचणी उपलब्ध नाही; निवडलेले बॅकएंड { $backend } आहे: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar = GPU { $name } मध्ये { $available } GB आहे; बंडल केलेल्या लोकल मॉडेलना किमान 6 GB लागते; निवडलेले बॅकएंड { $backend } आहे: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar.cpu = GPU { $name } मध्ये { $available } GB आहे; बंडल केलेल्या लोकल मॉडेलना किमान 6 GB लागते; निवडलेले बॅकएंड { $backend } आहे: { $reason }; एक मॉडेल तुमच्या GPU वर चालते; या कॉम्प्युटरवर ट्रान्सक्रिप्शन तुमच्या CPU वर चालते

journal.cli.install.fit.gpu.vulkan.eligible = Vulkan GPU निवडला: { $name }; निवडलेले बॅकएंड { $backend } आहे: { $reason }

journal.cli.install.fit.gpu.vulkan.eligible.cpu = Vulkan GPU निवडला: { $name }; निवडलेले बॅकएंड { $backend } आहे: { $reason }; एक मॉडेल तुमच्या GPU वर चालते; या कॉम्प्युटरवर ट्रान्सक्रिप्शन तुमच्या CPU वर चालते

journal.cli.install.fit.gpu.vulkan.memory.unknown = GPU मेमरी वाचता आली नाही; निवडलेले बॅकएंड { $backend } आहे: { $reason }

journal.cli.install.fit.gpu.vulkan.no.hardware = कोणताही हार्डवेअर Vulkan GPU निवडलेला नाही; निवडलेले बॅकएंड { $backend } आहे: { $reason }

journal.cli.install.fit.gpu.vulkan.probe.incomplete = Vulkan GPU चाचणी पूर्ण झाली नाही; निवडलेले बॅकएंड { $backend } आहे: { $reason }

journal.cli.install.fit.header = { $artifact } योग्यता तपासणी: { $overall }

journal.cli.install.fit.platform.embedded.blocked = journal ॲप हा लोकल रनटाइम देत नाही

journal.cli.install.fit.platform.embedded.ok = लोकल रनटाइम journal ॲपमध्ये समाविष्ट आहे

journal.cli.install.fit.platform.llama.blocked = { $key } प्लॅटफॉर्मसाठी कोणतीही पिन केलेली llama-server फाइल नाही

journal.cli.install.fit.platform.llama.ok = { $key } साठी पिन केलेली llama-server फाइल उपलब्ध आहे

journal.cli.install.fit.platform.mlx.blocked = MLX साठी Apple silicon वर macos आवश्यक आहे; आढळले { $os }/{ $arch }

journal.cli.install.fit.platform.mlx.ok = MLX रनटाइम जर्नलसोबत समाविष्ट आहे

journal.cli.install.fit.platform.parakeet.ok = { $key } साठी पिन केलेले parakeet.cpp स्पीच मॉडेल उपलब्ध आहे

journal.cli.install.fit.platform.rfdetr.blocked = rf-detr.cpp साठी darwin/arm64, linux/x86_64 किंवा linux/arm64 आवश्यक आहे; आढळले { $os }/{ $arch }

journal.cli.install.fit.platform.rfdetr.ok = { $key } साठी पिन केलेल्या rf-detr.cpp फाइल उपलब्ध आहेत

journal.cli.install.fit.platform.rfdetr.windows.ok = { $os }/{ $arch } साठी स्वाक्षरी केलेल्या rf-detr.cpp पॅकेज पेलोडला सपोर्ट आहे

journal.cli.install.fit.platform.windows.llama.blocked = llama-server साठी सपोर्ट असलेले windows आर्किटेक्चर आवश्यक आहे; आढळले { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.ok = windows/{ $arch } साठी स्वाक्षरी केलेल्या llama-server पॅकेज पेलोडला सपोर्ट आहे

journal.cli.install.fit.ram.insufficient = { $model } साठी पुरेशी RAM नाही ({ $required } GB उपलब्ध असणे आवश्यक, { $available } GB उपलब्ध आहे)

journal.cli.install.fit.ram.ok = { $available } GB उपलब्ध मेमरी ही { $model } च्या { $required } GB ची गरज पूर्ण करते

journal.cli.install.fit.ram.unknown = { $model } साठी उपलब्ध मेमरी पडताळता आली नाही

journal.cli.install.fit.row = [{ $severity }] { $name }: { $detail }

journal.cli.install.fit.severity.blocked = अडवलेले

journal.cli.install.fit.severity.ok = ठीक आहे

journal.cli.install.fit.severity.unknown = अज्ञात

journal.cli.install.fit.severity.warning = चेतावणी

journal.cli.install.hardware.apple.memory = लोकल विचारप्रक्रियेसाठी किमान { $minimum } मेमरी आवश्यक आहे

journal.cli.install.hardware.memory.minimum = { $available_bytes ->
    [one] डिव्हाइसवरील { $vram } किमान { $minimum } पेक्षा कमी आहे: { $available_bytes } बाइट
   *[other] डिव्हाइसवरील { $vram } किमान { $minimum } पेक्षा कमी आहे: { $available_bytes } बाइट
    }

journal.cli.install.hardware.memory.unknown = { $vulkan } चाचणीत मेमरीची माहिती मिळाली नाही

journal.cli.install.hardware.no.hardware = कोणताही हार्डवेअर { $vulkan } GPU आढळला नाही

journal.cli.install.hardware.probe.required = Windows वर { $vulkan } GPU तपासणी आवश्यक आहे

journal.cli.install.lease.held = { $provider } इंस्टॉलेशन लीज वापरात आहे

journal.cli.install.lease.regular = इंस्टॉलेशन लीज ही साधी फाइल नाही

journal.cli.install.member.cuda.arch = सपोर्ट नसलेले cuda आर्किटेक्चर { $arch }

journal.cli.install.member.cuda.arch.key = सपोर्ट नसलेली cuda आर्किटेक्चर की { $artifact_key }

journal.cli.install.member.cuda.missing = आवश्यक cuda फाइल नाही: { $name }

journal.cli.install.member.cuda.regular = आवश्यक cuda फाइल ही साधी फाइल नाही: { $name }

journal.cli.install.member.link.broken = { $name } च्या साखळीतील लिंक तुटलेली आहे

journal.cli.install.member.link.cycle = { $name } साठी लिंकचे चक्र आढळले

journal.cli.install.member.link.missing = आवश्यक लिंक फाइल नाही: { $name }

journal.cli.install.member.link.read = { $name } लिंक वाचता आली नाही: { $error }

journal.cli.install.member.link.regular = { $name } लिंक साध्या फाइलकडे जात नाही

journal.cli.install.member.link.target = { $name } लिंकचे लक्ष्य जुळले नाही: अपेक्षित { $target }, मिळाले { $found }

journal.cli.install.member.link.type = आवश्यक लिंक फाइल सिम्बॉलिक लिंक नाही: { $name }

journal.cli.install.member.link.unreadable = { $name } च्या साखळीतील लिंक वाचता आली नाही

journal.cli.install.member.regular.missing = आवश्यक साधी फाइल नाही: { $name }

journal.cli.install.member.regular.type = आवश्यक साधी फाइल प्रत्यक्षात साधी फाइल नाही: { $name }

journal.cli.install.metal.platform = { $key } वर { $metal } लोकल प्रोसेसिंगला सपोर्ट नाही

journal.cli.install.mlx.digest.read = { $file } साठी { $function } अयशस्वी: { $error }

journal.cli.install.mlx.directory.explicit = दिलेली { $mlx } मॉडेल डिरेक्टरी अस्तित्वात नाही: { $path }

journal.cli.install.mlx.directory.invalid = मॉडेल डिरेक्टरी ही डिरेक्टरी नाही: { $path }

journal.cli.install.mlx.directory.override = { $env } अस्तित्वात नाही: { $path }

journal.cli.install.mlx.directory.read = मॉडेल डिरेक्टरी वाचता आली नाही: { $error }

journal.cli.install.mlx.directory.unset = { $env } सेट केलेले नाही किंवा डिरेक्टरी नाही

journal.cli.install.mlx.entry.read = नोंद वाचता आली नाही: { $error }

journal.cli.install.mlx.file.digest = { $file } साठी sha256 जुळला नाही: अपेक्षित { $expected }, मिळाले { $actual }

journal.cli.install.mlx.file.missing = आवश्यक फाइल नाही: { $file }

journal.cli.install.mlx.file.regular = साधी फाइल नाही: { $file }

journal.cli.install.mlx.file.size = { $file } साठी आकार जुळला नाही: अपेक्षित { $expected }, मिळाले { $actual }

journal.cli.install.mlx.helper.explicit = दिलेला { $mlx } हेल्पर वैध नाही किंवा त्यात { $library } नाही: { $path }

journal.cli.install.mlx.helper.invalid = हेल्पर बायनरी अवैध आहे: { $path }

journal.cli.install.mlx.helper.missing = { $library } रिसोर्स बंडल असलेली { $helper } एक्झिक्युटेबल फाइल सापडली नाही

journal.cli.install.mlx.helper.override = { $env } वैध नाही किंवा त्यात { $library } नाही: { $path }

journal.cli.install.mlx.input.extra = अतिरिक्त न पडताळलेले मॉडेल इनपुट: { $file }

journal.cli.install.mlx.metadata.read = { $file } साठी मेटाडेटा वाचता आला नाही: { $error }

journal.cli.install.mlx.override.failed = { $mlx } ओव्हरराइड पडताळणी अयशस्वी

journal.cli.install.mlx.pins.empty = पिन सूची रिकामी आहे

journal.cli.install.mlx.pins.missing = कोणतेही पिन दिलेले नाहीत

journal.cli.install.mlx.platform = { $mlx } साठी { $os } आवश्यक आहे

journal.cli.install.mlx.type.read = फाइलचा प्रकार वाचता आला नाही: { $error }

journal.cli.install.pdfium.windows.executable.location = सुरू असलेली जर्नलची एक्झिक्युटेबल फाइल पॅकेजच्या bin डिरेक्टरीमध्ये नाही: { $path }

journal.cli.install.pdfium.windows.executable.parent = सुरू असलेल्या जर्नलच्या एक्झिक्युटेबल फाइलची वरची डिरेक्टरी नाही: { $path }

journal.cli.install.pdfium.windows.executable.read = सुरू असलेली जर्नलची एक्झिक्युटेबल फाइल शोधता आली नाही: { $error }

journal.cli.install.pdfium.windows.package.root = पॅकेजच्या bin डिरेक्टरीला पॅकेज रूट नाही: { $path }

journal.cli.install.pdfium.windows.payload.refuses = स्वाक्षरी केलेला PDF ॲप पेलोड { $member } ला नकार देतो: { $error }

journal.cli.install.pdfium.windows.payload.verify = स्वाक्षरी केलेला PDF ॲप पेलोड पडताळता आला नाही: { $error }

journal.cli.install.pdfium.windows.runtime = Windows PDF पॅकेज पडताळणीसाठी Windows रनटाइम आवश्यक आहे

journal.cli.install.pin.missing = { $key } साठी पिन नाही

journal.cli.install.registry.artifact.ambiguous = कॅटलॉगमध्ये { $unit } शी जुळणाऱ्या एकापेक्षा जास्त फाइल आहेत

journal.cli.install.registry.artifact.missing = कॅटलॉगमध्ये { $unit } शी जुळणारी फाइल नाही

journal.cli.install.registry.platform = { $key } साठी कॅटलॉग प्लॅटफॉर्म मॅपिंग नाही

journal.cli.install.rfdetr.asset.missing = rf-detr फाइल नाही: { $label }

journal.cli.install.rfdetr.binary.missing = काढून घेतलेल्या आर्काइव्हमध्ये { $binary } नव्हते

journal.cli.install.rfdetr.bundled.missing = बंडल केलेली rf-detr फाइल नाही: { $filename }; जर्नल पॅकेज पुन्हा इंस्टॉल करा

journal.cli.install.rfdetr.contract.missing = कंपाइल केलेला rf-detr वितरण करार नाही

journal.cli.install.rfdetr.contract.slot = कंपाइल केलेल्या rf-detr वितरण कराराचा स्लॉट { $actual } हा { $expected } शी जुळत नाही

journal.cli.install.rfdetr.member.mismatch = rf-detr बायनरी फाइल { $actual } ही { $expected } शी जुळत नाही

journal.cli.install.rfdetr.member.outside = rf-detr बायनरी काढून घेण्याच्या रूटच्या बाहेर होती: { $error }

journal.cli.install.rfdetr.probe.failed = rf-detr इंजिन चाचणी अयशस्वी: { $result }

journal.cli.install.rfdetr.sha256.mismatch = { $label } साठी sha256 जुळला नाही

journal.cli.install.rfdetr.sidecar.invalid = rf-detr सोबतची फाइल अवैध आहे: { $path }: { $error }

journal.cli.install.rfdetr.sidecar.mismatch = rf-detr सोबतची फाइल पिन केलेल्या फाइलशी जुळत नाही

journal.cli.install.rfdetr.sidecar.missing = rf-detr सोबतची फाइल नाही: { $path }

journal.cli.install.rfdetr.size.mismatch = { $label } साठी आकार जुळला नाही: अपेक्षित { $expected }, मिळाले { $actual }

journal.cli.install.rfdetr.windows.detect.failed = rfdetr-cli detect अयशस्वी झाले

journal.cli.install.rfdetr.windows.executable.location = सुरू असलेली जर्नलची एक्झिक्युटेबल फाइल पॅकेजच्या bin डिरेक्टरीमध्ये नाही: { $path }

journal.cli.install.rfdetr.windows.executable.parent = सुरू असलेल्या जर्नलच्या एक्झिक्युटेबल फाइलची वरची डिरेक्टरी नाही

journal.cli.install.rfdetr.windows.executable.read = सुरू असलेली जर्नलची एक्झिक्युटेबल फाइल शोधता आली नाही: { $error }

journal.cli.install.rfdetr.windows.package.root = पॅकेजच्या bin डिरेक्टरीला पॅकेज रूट नाही

journal.cli.install.rfdetr.windows.result.limit = RF-DETR निकालाने बाइट मर्यादा ओलांडली

journal.cli.install.rfdetr.windows.runtime = Windows RF-DETR पॅकेज पडताळणीसाठी Windows रनटाइम आवश्यक आहे

journal.cli.install.rfdetr.windows.verify.failed = Windows RF-DETR पॅकेज पडताळणी अयशस्वी: { $error }

journal.cli.install.runtime.unavailable = journal ॲप हा लोकल रनटाइम देत नाही

journal.cli.install.speech.platform = { $os_name }/{ $arch } वर { $program } ला सपोर्ट नाही

journal.cli.install.staging.binary.parent = बायनरीला वरची डिरेक्टरी नाही

journal.cli.install.staging.bundle.occupied = बंडलचे लक्ष्य आधीच अस्तित्वात आहे: { $path }

journal.cli.install.staging.target.name = लक्ष्याला फाइलचे नाव नाही

journal.cli.install.staging.target.parent = लक्ष्याला वरची डिरेक्टरी नाही

journal.cli.install.status.conflict.different.attempt.while.install.in.flight = इंस्टॉलेशन स्थिती विसंगती: इंस्टॉलेशन सुरू असताना वेगळा प्रयत्न

journal.cli.install.status.conflict.illegal.install.status.transition = इंस्टॉलेशन स्थिती विसंगती: अवैध स्थिती बदल

journal.cli.install.status.conflict.install.attempt.id.changed = इंस्टॉलेशन स्थिती विसंगती: इंस्टॉलेशन प्रयत्न ID बदलला

journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight = इंस्टॉलेशन स्थिती विसंगती: इंस्टॉलेशन प्रयत्न आता सुरू नाही

journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for = इंस्टॉलेशन स्थिती विसंगती: इंस्टॉलेशन प्रगती फक्त सुरू असलेल्या स्थितीसाठी वाढवता येते

journal.cli.install.status.conflict.install.target.fingerprint.changed = इंस्टॉलेशन स्थिती विसंगती: इंस्टॉलेशन लक्ष्याचे फिंगरप्रिंट बदलले

journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match = इंस्टॉलेशन स्थिती विसंगती: मध्येच थांबलेल्या प्रयत्नाचा ID जुळत नाही

journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match = इंस्टॉलेशन स्थिती विसंगती: मध्येच थांबलेल्या लक्ष्याचे फिंगरप्रिंट जुळत नाही

journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id = इंस्टॉलेशन स्थिती विसंगती: नवीन सुरू असलेल्या प्रयत्नाने आधीचा प्रयत्न ID पुन्हा वापरला

journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id = इंस्टॉलेशन स्थिती विसंगती: प्रतीक्षेत नसलेल्या इंस्टॉलेशन स्थितीसाठी प्रयत्न ID आवश्यक आहे

journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted = इंस्टॉलेशन स्थिती विसंगती: फक्त सुरू असलेले इंस्टॉलेशन मध्येच थांबवता येते

journal.cli.install.status.conflict.stale.install.status.revision = इंस्टॉलेशन स्थिती विसंगती: इंस्टॉलेशन स्थितीची आवृत्ती जुनी झाली आहे

journal.cli.install.status.interrupted = डाउनलोड मध्येच थांबले

journal.cli.install.status.lock = स्थिती लॉक त्रुटी: { $error }

journal.cli.install.status.malformed.file = चुकीच्या स्वरूपातील इंस्टॉलेशन स्थिती: { $path }

journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in = चुकीच्या स्वरूपातील इंस्टॉलेशन स्थिती: सुरुवातीचा इंस्टॉलेशन प्रयत्न सुरू स्थितीत असायला हवा

journal.cli.install.status.malformed.invalid.provider = चुकीच्या स्वरूपातील इंस्टॉलेशन स्थिती: { $provider } साठी अवैध स्थिती

journal.cli.install.status.malformed.owner.must.be.an.object.or.null = चुकीच्या स्वरूपातील इंस्टॉलेशन स्थिती: owner हे ऑब्जेक्ट किंवा null असायला हवे

journal.cli.install.status.malformed.providers = चुकीच्या स्वरूपातील इंस्टॉलेशन स्थिती: प्रदात्याची इंस्टॉलेशन स्थिती यापैकी एक असायला हवी: [{ $listed }]

journal.cli.install.status.malformed.state = चुकीच्या स्वरूपातील इंस्टॉलेशन स्थिती: अज्ञात इंस्टॉलेशन स्थिती: { $state }

journal.cli.install.terminal.write = नेटिव्ह इंस्टॉलेशन अयशस्वी झाले आणि स्थिती लिहिता आली नाही

journal.cli.install.windows.digest.absent = स्वाक्षरी केलेल्या पेलोड मॅनिफेस्टमध्ये { $path } साठी हॅश दिलेला नाही

journal.cli.install.windows.executable.location = सुरू असलेली जर्नलची एक्झिक्युटेबल फाइल पॅकेजच्या bin डिरेक्टरीमध्ये नाही: { $path }

journal.cli.install.windows.executable.parent = सुरू असलेल्या जर्नलच्या एक्झिक्युटेबल फाइलची वरची डिरेक्टरी नाही

journal.cli.install.windows.executable.read = सुरू असलेली जर्नलची एक्झिक्युटेबल फाइल शोधता आली नाही: { $error }

journal.cli.install.windows.package.root = पॅकेजच्या bin डिरेक्टरीला पॅकेज रूट नाही

journal.cli.install.windows.package.runtime = Windows लोकल विचारप्रक्रिया पॅकेज पडताळणीसाठी Windows रनटाइम आवश्यक आहे

journal.cli.install.windows.payload.bytes = bytes{ $line_break }  { $detail }

journal.cli.install.windows.payload.case.collision = case-collision{ $line_break }  { $detail }

journal.cli.install.windows.payload.digest = digest{ $line_break }  { $detail }

journal.cli.install.windows.payload.empty = empty{ $line_break }  { $detail }

journal.cli.install.windows.payload.lock.digest = cargo-lock-sha256{ $line_break }  { $detail }

journal.cli.install.windows.payload.manifest = manifest{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing = missing{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing.member = missing-member{ $line_break }  { $detail }

journal.cli.install.windows.payload.not.regular = not-regular{ $line_break }  { $detail }

journal.cli.install.windows.payload.reparse.or.symlink = reparse-or-symlink{ $line_break }  { $detail }

journal.cli.install.windows.payload.schema = schema{ $line_break }  { $detail }

journal.cli.install.windows.payload.signature = signature{ $line_break }  { $detail }

journal.cli.install.windows.payload.source.commit = source-commit{ $line_break }  { $detail }

journal.cli.install.windows.payload.target = target{ $line_break }  { $detail }

journal.cli.install.windows.payload.unexpected.member = unexpected-member{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsafe.path = unsafe-path{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsorted.or.duplicate = unsorted-or-duplicate{ $line_break }  { $detail }

journal.cli.install.windows.platform = सपोर्ट नसलेले Windows प्लॅटफॉर्म: { $key }

journal.cli.install.windows.target.different = स्वाक्षरी केलेल्या पेलोडचे लक्ष्य { $key } पेक्षा वेगळे आहे

journal.cli.install.windows.target.unsupported = स्वाक्षरी केलेल्या पेलोडच्या लक्ष्याला सपोर्ट नाही

journal.cli.journal.archive.argument = अनपेक्षित आर्ग्युमेंट

journal.cli.journal.archive.day.exclusive = { $day_flag } हे { $from_flag } किंवा { $to_flag } सोबत वापरता येत नाही

journal.cli.journal.archive.day.invalid = { $token_day } ही खरी { $token_yyyymmdd } तारीख असायला हवी

journal.cli.journal.archive.day.required = { $day_flag } साठी { $token_yyyymmdd } आवश्यक आहे

journal.cli.journal.archive.encode.finish.body = आर्काइव्हमधील डेटा पूर्ण करणे: { $detail }

journal.cli.journal.archive.encode.finish.finalize = आर्काइव्ह अंतिम टप्पा पूर्ण करणे: { $detail }

journal.cli.journal.archive.encode.member = आर्काइव्हमध्ये { $member } लिहिणे: { $detail }

journal.cli.journal.archive.encode.metadata = अवैध आर्काइव्ह मेटाडेटा { $field } { $value }: { $reason }

journal.cli.journal.archive.encode.source = आर्काइव्ह स्रोत: { $detail }

journal.cli.journal.archive.encode.write = आर्काइव्ह लेखन: { $detail }

journal.cli.journal.archive.encode.writer = अवैध आर्काइव्ह आउटपुट फाइल: { $reason }

journal.cli.journal.archive.export.help = वापर: { $syntax }{ $line_break }{ $line_break }सेटिंग्ज आणि क्रेडेंशियलसह तुमच्या जर्नलची { $token_zip } तयार करा.{ $line_break }प्रोसेसिंग लॉग, पुन्हा तयार करता येणाऱ्या निर्देशिका, कॅशे, लॉक आणि तात्पुरत्या फाइल वगळल्या जातात.{ $line_break }तारीख फिल्टर वापरल्यास फक्त निवडलेले दिवस समाविष्ट केले जातात.

journal.cli.journal.archive.export.help.v2 = वापर: { $syntax }{ $line_break }{ $line_break }सेटिंग्ज आणि क्रेडेंशियलसह तुमच्या जर्नलची कुठेही नेता येणारी { $token_zip } तयार करा.{ $line_break }प्रोसेसिंग लॉग, पुन्हा तयार करता येणाऱ्या शोध निर्देशिका, कॅशे, लॉक फाइल आणि तात्पुरत्या फाइल वगळल्या जातात.{ $line_break }{ $flag_without_processed_media } वापरल्यास प्रोसेस केलेला ऑडिओ आणि व्हिडिओ (इंपोर्ट केलेल्या ऑडिओसह) वगळला जातो; ट्रान्सक्रिप्ट, सारांश, फोटो, मीडिया नसलेले इंपोर्ट, ठेवलेल्या मूळ इंपोर्ट फाइल आणि प्रोसेस न झालेला किंवा अयशस्वी मीडिया समाविष्ट राहतो.{ $line_break }तारीख फिल्टर वापरल्यास फक्त निवडलेले दिवस समाविष्ट केले जातात (सेटिंग्ज, क्रेडेंशियल, घटक, पैलू किंवा इंपोर्ट नाहीत).

journal.cli.journal.archive.exports.unsafe = असुरक्षित एक्सपोर्ट डिरेक्टरी: { $path }

journal.cli.journal.archive.fact.archive.output.contains.a.null.byte = आर्काइव्ह आउटपुटमध्ये null बाइट आहे

journal.cli.journal.archive.fact.archive.output.ends.with.a.separator = आर्काइव्ह आउटपुटचा शेवट विभाजकाने होतो

journal.cli.journal.archive.fact.archive.output.has.no.file.name = आर्काइव्ह आउटपुटला फाइलचे नाव नाही

journal.cli.journal.archive.fact.archive.output.has.no.parent = आर्काइव्ह आउटपुटला वरची डिरेक्टरी नाही

journal.cli.journal.archive.fact.archive.output.must.be.one.file.name = आर्काइव्ह आउटपुट हे एकाच फाइलचे नाव असायला हवे

journal.cli.journal.archive.fact.archive.output.parent.is.missing.or.unsafe = आर्काइव्ह आउटपुटची वरची डिरेक्टरी नाही किंवा असुरक्षित आहे

journal.cli.journal.archive.fact.archive.output.path.is.not.valid.utf8 = आर्काइव्ह आउटपुट पाथ वैध { $token_utf_8 } नाही

journal.cli.journal.archive.fact.archive.output.uses.an.unsupported.prefix = आर्काइव्ह आउटपुट सपोर्ट नसलेला प्रीफिक्स वापरते

journal.cli.journal.archive.fact.archive.parent.component.is.invalid = आर्काइव्हमधील वरच्या डिरेक्टरीचा भाग अवैध आहे

journal.cli.journal.archive.fact.block.device = ब्लॉक डिव्हाइस

journal.cli.journal.archive.fact.character.device = कॅरेक्टर डिव्हाइस

journal.cli.journal.archive.fact.could.not.determine.writer.position = आउटपुट फाइलमधील सध्याचे स्थान ठरवता आले नाही

journal.cli.journal.archive.fact.could.not.read.writer.flags = आउटपुट फाइलचे फ्लॅग वाचता आले नाहीत

journal.cli.journal.archive.fact.could.not.stat.writer = आउटपुट फाइलची माहिती वाचता आली नाही

journal.cli.journal.archive.fact.directory = डिरेक्टरी

journal.cli.journal.archive.fact.fifo = fifo

journal.cli.journal.archive.fact.filesystem.root.is.not.a.directory = फाइलसिस्टम रूट ही डिरेक्टरी नाही

journal.cli.journal.archive.fact.has.no.parent.directory = वरची डिरेक्टरी नाही

journal.cli.journal.archive.fact.must.be.a.regular.file = साधी फाइल असायला हवी

journal.cli.journal.archive.fact.must.be.empty = रिकामी असायला हवी

journal.cli.journal.archive.fact.must.be.opened.for.writing = लिहिण्यासाठी उघडलेली असायला हवी

journal.cli.journal.archive.fact.must.be.positioned.at.the.start = सुरुवातीच्या स्थानावर असायला हवी

journal.cli.journal.archive.fact.must.be.valid.utf8 = वैध { $token_utf_8 } असायला हवे

journal.cli.journal.archive.fact.must.name.one.normal.file.leaf = एकाच साध्या फाइलचे नाव असायला हवे

journal.cli.journal.archive.fact.must.not.be.opened.in.append.mode = जोडून लिहिण्याच्या (append) मोडमध्ये उघडलेली नसावी

journal.cli.journal.archive.fact.must.resolve.to.an.absolute.path = पूर्ण पाथ मिळायला हवा

journal.cli.journal.archive.fact.other = इतर

journal.cli.journal.archive.fact.regular.file = साधी फाइल

journal.cli.journal.archive.fact.relative.archive.output.requires.an.absolute.cwd = सापेक्ष आर्काइव्ह आउटपुटसाठी पूर्ण cwd आवश्यक आहे

journal.cli.journal.archive.fact.socket = सॉकेट

journal.cli.journal.archive.fact.symlink = सिम्बॉलिक लिंक

journal.cli.journal.archive.fact.utf8.member.path.exceeds.zip.u16.byte.limit = { $token_utf_8 } फाइल पाथने { $token_zip } ची { $token_u16 } बाइट मर्यादा ओलांडली

journal.cli.journal.archive.from.invalid = { $token_from } ही खरी { $token_yyyymmdd } तारीख असायला हवी

journal.cli.journal.archive.from.required = { $from_flag } साठी { $token_yyyymmdd } आवश्यक आहे

journal.cli.journal.archive.import.ambiguities = { $token_entities_ambiguities_jsonl } येथे प्रकार जुळत नाही

journal.cli.journal.archive.import.appeared = इंपोर्ट सुरू असताना { $relative } तयार झाले

journal.cli.journal.archive.import.busy = { $path } येथे आर्काइव्ह एकत्र करण्याचे लॉक व्यस्त आहे: { $detail }

journal.cli.journal.archive.import.cleanup = { $path } येथील काढून घेतलेल्या फाइलची साफसफाई करता आली नाही: { $detail }

journal.cli.journal.archive.import.compressed = { $count ->
    [one] { $path } आर्काइव्ह { $bytes } बाइट आहे; कमाल मर्यादा { $maximum } आहे
   *[other] { $path } आर्काइव्ह { $bytes } बाइट आहे; कमाल मर्यादा { $maximum } आहे
    }

journal.cli.journal.archive.import.coordinate = अवैध नियोजित भाग निर्देशांक

journal.cli.journal.archive.import.directory.remains = डिरेक्टरी अजून शिल्लक आहे

journal.cli.journal.archive.import.encrypted.extraction = आर्काइव्हमधून काढून घेताना एन्क्रिप्ट केलेली नोंद आढळली: { $entry }

journal.cli.journal.archive.import.encrypted.validation = पडताळणीदरम्यान एन्क्रिप्ट केलेली आर्काइव्ह नोंद आढळली: { $entry }

journal.cli.journal.archive.import.entity = { $entity_id } साठी घटक एकत्र करता आले नाहीत: { $detail }

journal.cli.journal.archive.import.expanded = { $count ->
    [one] आर्काइव्ह विस्तारून { $bytes } बाइट होतो; कमाल मर्यादा { $maximum } आहे
   *[other] आर्काइव्ह विस्तारून { $bytes } बाइट होतो; कमाल मर्यादा { $maximum } आहे
    }

journal.cli.journal.archive.import.extract = { $archive } हे { $dir } मध्ये काढून घेता आले नाही: { $detail }

journal.cli.journal.archive.import.facet = { $facet } साठी पैलू एकत्र करता आले नाहीत: { $detail }

journal.cli.journal.archive.import.handling = { $path } हाताळताना: { $detail }

journal.cli.journal.archive.import.hidden.archive = या आर्काइव्हमधील लपवलेले शरीराच्या डेटाचे दिवस वाचता येत नाहीत, त्यामुळे हा आर्काइव्ह इंपोर्ट करता येत नाही

journal.cli.journal.archive.import.hidden.details = { $detail }; { $warning }

journal.cli.journal.archive.import.hidden.target = तुम्ही शरीराच्या डेटाचे कोणते दिवस लपवले आहेत ते या जर्नलला वाचता येत नाही, त्यामुळे हा आर्काइव्ह इंपोर्ट करता येत नाही

journal.cli.journal.archive.import.hidden.warning = { $days ->
    [one] आर्काइव्हमध्ये शरीराच्या डेटाचा 1 दिवस लपवला होता, त्यामुळे तो या जर्नलमध्येही लपवला आहे; तुम्ही तो शरीर पेजवरून पुन्हा दाखवू शकता.
   *[other] आर्काइव्हमध्ये शरीराच्या डेटाचे { $days } दिवस लपवले होते, त्यामुळे ते या जर्नलमध्येही लपवले आहेत; तुम्ही ते शरीर पेजवरून पुन्हा दाखवू शकता.
    }

journal.cli.journal.archive.import.invalid = अवैध आर्काइव्ह { $path }: { $detail }

journal.cli.journal.archive.import.kind = { $relative } येथे प्रकार जुळत नाही

journal.cli.journal.archive.import.legacy = { $token_tgz } किंवा { $token_tar_gz } आर्काइव्हला सपोर्ट नाही. हा जुना ट्रान्सफर आर्काइव्ह असल्यास, तो दिवस ज्या जर्नलमधून आला आहे तेथून पुन्हा { $token_zip } म्हणून एक्सपोर्ट करा आणि ते एकत्र करा, किंवा ही फाइल आधीच्या { $token_2_x } आवृत्तीवरील नवीन, रिकाम्या जर्नलमध्ये एकत्र करा, ते जर्नल { $token_zip } म्हणून एक्सपोर्ट करा आणि ती { $token_zip } तुमच्या जर्नलमध्ये एकत्र करा

journal.cli.journal.archive.import.lock = { $path } येथे आर्काइव्ह एकत्र करण्याचे लॉक अयशस्वी झाले: { $detail }

journal.cli.journal.archive.import.log = { $path } येथे निर्णय लॉग लिहिता आला नाही: { $detail }

journal.cli.journal.archive.import.magic = अनोळखी आर्काइव्ह मॅजिक नंबर

journal.cli.journal.archive.import.marker = आर्काइव्हमधील मजकूर जर्नलमध्ये आला आहे, पण त्यानंतर जर्नलच्या नोंदी अपडेट करता आल्या नाहीत: { $detail }

journal.cli.journal.archive.import.marker.day = { $day }: { $detail }

journal.cli.journal.archive.import.merge = { $path } येथे इंपोर्ट एकत्र करता आले नाही: { $detail }

journal.cli.journal.archive.import.missing = आर्काइव्ह सापडला नाही: { $path }

journal.cli.journal.archive.import.name = { $token_utf_8 } नसलेले किंवा गहाळ पाथ नाव

journal.cli.journal.archive.import.owner = लॉक धरून ठेवणाऱ्याची वाट पहा किंवा फक्त जुने असल्याची पडताळणी झालेला मालक मेटाडेटा { $path } येथे तपासा/काढा

journal.cli.journal.archive.import.path.encoding = { $path } हे { $token_utf_8 } नाही

journal.cli.journal.archive.import.path.outside = { $path } हे जर्नलच्या बाहेर आहे

journal.cli.journal.archive.import.publish = आर्काइव्ह एकत्र करणे पूर्ण झाले नाही: { $detail }

journal.cli.journal.archive.import.redirect.entity = या जर्नलने '{ $source_id }' ला '{ $survivor }' मध्ये एकत्र केले आहे आणि एकत्र केलेले पूर्ववत करता येत नाही, त्यामुळे हा आर्काइव्ह इंपोर्ट करता येत नाही

journal.cli.journal.archive.import.redirect.facet = या जर्नलमध्ये '{ $facet }' नावाचा पैलू होता जो दुसऱ्यात एकत्र केला किंवा त्याचे नाव बदलले आणि ते नाव आता तिकडे जाते, त्यामुळे हा आर्काइव्ह इंपोर्ट करता येत नाही

journal.cli.journal.archive.import.segment = { $path } येथे भाग एकत्र करता आला नाही: { $detail }

journal.cli.journal.archive.import.segment.appeared = इंपोर्ट सुरू असताना जर्नलमध्ये एक भाग तयार झाला

journal.cli.journal.archive.import.segment.changed = इंपोर्ट सुरू असताना एक भाग बदलला

journal.cli.journal.archive.import.segment.symlink = भागामध्ये सिम्बॉलिक लिंक आहे

journal.cli.journal.archive.import.space = { $path } येथे पुरेशी मोकळी जागा नाही: { $available } उपलब्ध, { $required } आवश्यक

journal.cli.journal.archive.import.stage = { $path } येथे तयारीचे लेखन अयशस्वी झाले: { $detail }

journal.cli.journal.archive.import.stage.changed = आर्काइव्ह तयारीची वरची डिरेक्टरी बदलली

journal.cli.journal.archive.import.stopped = इंपोर्ट थांबला

journal.cli.journal.archive.import.symlink = सिम्बॉलिक लिंक

journal.cli.journal.archive.import.traversal = पूर्ण किंवा ट्रॅव्हर्सल पाथ

journal.cli.journal.archive.import.unambiguous = आर्काइव्हमध्ये एकच स्पष्ट जर्नलचे रूट नाही

journal.cli.journal.archive.import.undo = { $detail }; पूर्ववत करणे अपूर्ण: { $failures }

journal.cli.journal.archive.import.undo.coordinate = निर्देशांक { $relative }: { $detail }

journal.cli.journal.archive.import.undo.restore = { $relative } रिस्टोअर करणे: { $detail }

journal.cli.journal.archive.import.undo.rewrite = ओळख नकाशा पुन्हा लिहिणे: { $detail }

journal.cli.journal.archive.import.undo.unlink = { $relative } लिंक काढणे: { $detail }

journal.cli.journal.archive.import.unimplemented = import-sources: अजून तयार नाही: { $module }

journal.cli.journal.archive.import.unsafe.extraction = काढून घेताना असुरक्षित आर्काइव्ह नोंद: { $entry }: { $detail }

journal.cli.journal.archive.import.unsafe.validation = पडताळणीदरम्यान असुरक्षित आर्काइव्ह नोंद: { $entry }: { $detail }

journal.cli.journal.archive.incomplete = { $committed } कमिट केले, { $skipped } वगळले, { $failed } अयशस्वी

journal.cli.journal.archive.ios = { $token_ios } वर उपलब्ध नाही

journal.cli.journal.archive.merge.help = वापर: { $syntax }

journal.cli.journal.archive.metadata.reason.invalid.calendar.date.or.time = अवैध कॅलेंडर तारीख किंवा वेळ

journal.cli.journal.archive.metadata.reason.invalid.day = अवैध दिवस

journal.cli.journal.archive.metadata.reason.invalid.hour = अवैध तास

journal.cli.journal.archive.metadata.reason.invalid.minute = अवैध मिनिट

journal.cli.journal.archive.metadata.reason.invalid.month = अवैध महिना

journal.cli.journal.archive.metadata.reason.invalid.second = अवैध सेकंद

journal.cli.journal.archive.metadata.reason.must.contain.digits.in.numeric.positions = संख्येच्या ठिकाणी अंक असायला हवेत

journal.cli.journal.archive.metadata.reason.must.not.be.empty = रिकामे नसावे

journal.cli.journal.archive.metadata.reason.must.not.contain.ascii.control.characters = ASCII नियंत्रण अक्षरे नसावीत

journal.cli.journal.archive.metadata.reason.must.use.yyyy.mm.ddthh.mm.ssz = YYYY-MM-DDTHH:MM:SSZ हेच स्वरूप वापरावे

journal.cli.journal.archive.metadata.reason.second.must.be.in.seconds = सेकंद 0..=59 मध्ये असावा

journal.cli.journal.archive.metadata.reason.year.must.be.in.years = वर्ष 1980..=2107 मध्ये असावे

journal.cli.journal.archive.negative.identity = स्रोताची ओळख ऋण आहे

journal.cli.journal.archive.negative.size = साध्या फाइलचा आकार ऋण आहे

journal.cli.journal.archive.offload.degraded = चेतावणी: मीडिया बॅकअपमध्ये हलवल्याची पूर्ण नोंद वाचता आली नाही. काही जुनी रेकॉर्डिंग फक्त तुमच्या बॅकअपमध्ये असू शकतात आणि या { $token_zip } मध्ये नसतील. तुमचा बॅकअप ठेवा आणि हे जर्नल बंद करण्यापूर्वी मदत घ्या.

journal.cli.journal.archive.offload.note = { $days ->
    [one] सूचना: जुन्या रेकॉर्डिंगचा { $days } दिवस ({ $size }) तुमच्या बॅकअपमध्ये हलवला आहे आणि तो या { $token_zip } मध्ये नाही. तो तपासण्यासाठी किंवा रिस्टोअर करण्यासाठी तुमच्या जर्नलमध्ये बॅकअप उघडा.
   *[other] सूचना: जुन्या रेकॉर्डिंगचे { $days } दिवस ({ $size }) तुमच्या बॅकअपमध्ये हलवले आहेत आणि ते या { $token_zip } मध्ये नाहीत. ते तपासण्यासाठी किंवा रिस्टोअर करण्यासाठी तुमच्या जर्नलमध्ये बॅकअप उघडा.
    }

journal.cli.journal.archive.omitted.media = { $files ->
    [one] प्रोसेस केलेला { $size } ऑडिओ आणि व्हिडिओ वगळला ({ $files } फाइल)
   *[other] प्रोसेस केलेला { $size } ऑडिओ आणि व्हिडिओ वगळला ({ $files } फाइल)
    }

journal.cli.journal.archive.out.required = { $out_flag } साठी { $token_path } आवश्यक आहे

journal.cli.journal.archive.output.parent = आर्काइव्ह आउटपुटला वरची डिरेक्टरी नाही

journal.cli.journal.archive.output.tree = आउटपुट एक्सपोर्ट केलेल्या { $family } डिरेक्टरी ट्रीच्या आत आहे

journal.cli.journal.archive.preview = आर्काइव्ह एकत्र करणे (दिवस: { $days }): 0 कमिट केले, { $skipped } वगळले, 0 अयशस्वी.

journal.cli.journal.archive.publish.cleanup = आर्काइव्ह तात्पुरती फाइल साफ करणे: { $detail }

journal.cli.journal.archive.publish.createtemp = आर्काइव्ह तात्पुरती फाइल तयार करणे: { $detail }

journal.cli.journal.archive.publish.publish = आर्काइव्ह त्याच्या लक्ष्यावर सेव्ह करणे: { $detail }

journal.cli.journal.archive.publish.syncdirectory = आर्काइव्ह डिरेक्टरी सिंक करणे: { $detail }

journal.cli.journal.archive.publish.synctemp = आर्काइव्ह तात्पुरती फाइल सिंक करणे: { $detail }

journal.cli.journal.archive.range = { $from_flag } हे { $to_flag } नंतरचे नसावे

journal.cli.journal.archive.root.name = जर्नलच्या रूटला फाइलचे नाव नाही

journal.cli.journal.archive.root.parent = जर्नलच्या रूटला वरची डिरेक्टरी नाही

journal.cli.journal.archive.scratch.name = स्वतंत्र आर्काइव्ह तात्पुरती फाइल तयार करता आली नाही

journal.cli.journal.archive.skipped = { $token_solstone_journal_archive_export }: सर्वात वरच्या नोंदी वगळल्या: { $skipped }

journal.cli.journal.archive.skipped.symlinks = { $count ->
    [one] सूचना: { $count } सिम्बॉलिक लिंक ({ $paths }) वगळली; एक्सपोर्ट सिम्बॉलिक लिंकचे अनुसरण करत नाहीत.
   *[other] सूचना: { $count } सिम्बॉलिक लिंक ({ $paths }) वगळल्या; एक्सपोर्ट सिम्बॉलिक लिंकचे अनुसरण करत नाहीत.
    }

journal.cli.journal.archive.skipped.symlinks.more = { $more ->
    [one] सूचना: { $count } सिम्बॉलिक लिंक ({ $paths } आणि आणखी { $more }) वगळल्या; एक्सपोर्ट सिम्बॉलिक लिंकचे अनुसरण करत नाहीत.
   *[other] सूचना: { $count } सिम्बॉलिक लिंक ({ $paths } आणि आणखी { $more }) वगळल्या; एक्सपोर्ट सिम्बॉलिक लिंकचे अनुसरण करत नाहीत.
    }

journal.cli.journal.archive.source.budget = सपोर्ट नसलेले जर्नलचे रूट { $path }: आर्काइव्ह स्रोताने सूचीची मर्यादा ओलांडली आहे

journal.cli.journal.archive.source.changed = { $member } येथे जर्नलचा स्रोत बदलला

journal.cli.journal.archive.source.io.list.journal.directory = जर्नल डिरेक्टरीची सूची घेणे: { $detail }

journal.cli.journal.archive.source.io.list.journal.directory.member = जर्नल डिरेक्टरीची सूची घेणे { $member }: { $detail }

journal.cli.journal.archive.source.io.member = { $operation } { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing = सूचीसाठी जर्नल डिरेक्टरी उघडणे: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing.member = सूचीसाठी जर्नल डिरेक्टरी उघडणे { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.member = जर्नल डिरेक्टरी उघडणे { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.file = जर्नल फाइल उघडणे: { $detail }

journal.cli.journal.archive.source.io.open.journal.file.member = जर्नल फाइल उघडणे { $member }: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root = ठेवलेले जर्नलचे रूट उघडणे: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root.member = ठेवलेले जर्नलचे रूट उघडणे { $member }: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file = सूचीत घेतलेली फाइल वाचणे: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file.member = सूचीत घेतलेली फाइल वाचणे { $member }: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size = साध्या फाइलचा आकार वाचणे: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size.member = साध्या फाइलचा आकार वाचणे { $member }: { $detail }

journal.cli.journal.archive.source.io.read.source.file.identity.member = मूळ फाइलची ओळख वाचणे { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory = सूचीत घेतलेल्या डिरेक्टरीची स्थिती तपासणे: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory.member = सूचीत घेतलेल्या डिरेक्टरीची स्थिती तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file = सूचीत घेतलेल्या फाइलची स्थिती तपासणे: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file.member = सूचीत घेतलेल्या फाइलची स्थिती तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry = जर्नल नोंदीची स्थिती तपासणे: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry.member = जर्नल नोंदीची स्थिती तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory = उघडलेल्या सूचीत घेतलेल्या डिरेक्टरीची स्थिती तपासणे: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory.member = उघडलेल्या सूचीत घेतलेल्या डिरेक्टरीची स्थिती तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file = उघडलेल्या सूचीत घेतलेल्या फाइलची स्थिती तपासणे: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file.member = उघडलेल्या सूचीत घेतलेल्या फाइलची स्थिती तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory = उघडलेल्या जर्नल डिरेक्टरीची स्थिती तपासणे: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory.member = उघडलेल्या जर्नल डिरेक्टरीची स्थिती तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file = उघडलेल्या जर्नल फाइलची स्थिती तपासणे: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file.member = उघडलेल्या जर्नल फाइलची स्थिती तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.missing = { $token_source } अस्तित्वात नाही: { $path }

journal.cli.journal.archive.source.regular = { $token_source } ही साधी फाइल असायला हवी

journal.cli.journal.archive.source.required = { $token_source } आवश्यक आहे

journal.cli.journal.archive.source.unsafe = असुरक्षित जर्नल नोंद { $member }: { $kind }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness = रिकर्सिव्ह नेमस्पेस साक्षी सुरू करणे: { $detail }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness.member = रिकर्सिव्ह नेमस्पेस साक्षी सुरू करणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root = स्वीकारलेले जर्नलचे रूट वापरणे: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.member = स्वीकारलेले जर्नलचे रूट वापरणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch = स्वीकारलेल्या जर्नलच्या रूटची नेमस्पेस तपासणी वापरणे: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch.member = स्वीकारलेल्या जर्नलच्या रूटची नेमस्पेस तपासणी वापरणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness = रिकर्सिव्ह नेमस्पेस साक्षी रद्द करणे: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness.member = रिकर्सिव्ह नेमस्पेस साक्षी रद्द करणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness = रिकर्सिव्ह नेमस्पेस साक्षी तपासणे: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness.member = रिकर्सिव्ह नेमस्पेस साक्षी तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event = रिकर्सिव्ह नेमस्पेस साक्षी इव्हेंट तयार करणे: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event.member = रिकर्सिव्ह नेमस्पेस साक्षी इव्हेंट तयार करणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness = रिकर्सिव्ह नेमस्पेस साक्षी रांग रिकामी करणे: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness.member = रिकर्सिव्ह नेमस्पेस साक्षी रांग रिकामी करणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory = ठेवलेल्या डिरेक्टरीची सूची घेणे: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory.member = ठेवलेल्या डिरेक्टरीची सूची घेणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry = ठेवलेली सापेक्ष नोंद उघडणे: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry.member = ठेवलेली सापेक्ष नोंद उघडणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing = ठेवलेल्या डिरेक्टरीची सूची पार्स करणे: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing.member = ठेवलेल्या डिरेक्टरीची सूची पार्स करणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes = ठेवलेल्या नोंदीचे गुणधर्म तपासणे: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes.member = ठेवलेल्या नोंदीचे गुणधर्म तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity = ठेवलेल्या नोंदीची ओळख तपासणे: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity.member = ठेवलेल्या नोंदीची ओळख तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata = ठेवलेल्या नोंदीचा मेटाडेटा तपासणे: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata.member = ठेवलेल्या नोंदीचा मेटाडेटा तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type = ठेवलेल्या नोंदीचा प्रकार तपासणे: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type.member = ठेवलेल्या नोंदीचा प्रकार तपासणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file = आढळलेली फाइल वाचणे: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file.member = आढळलेली फाइल वाचणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity = ठेवलेल्या सापेक्ष डिरेक्टरीची ओळख पुन्हा पडताळणे: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity.member = ठेवलेल्या सापेक्ष डिरेक्टरीची ओळख पुन्हा पडताळणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer = तपासलेल्या वाचन बफरचा आकार ठरवणे: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer.member = तपासलेल्या वाचन बफरचा आकार ठरवणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open = ठेवलेल्या सापेक्ष डिरेक्टरी सूची उघडण्याचा क्रम नोंदवणे: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open.member = ठेवलेल्या सापेक्ष डिरेक्टरी सूची उघडण्याचा क्रम नोंदवणे { $member }: { $detail }

journal.cli.journal.archive.source.windows.unsupported.arm.recursive.namespace.witness = सपोर्ट नसलेले जर्नलचे रूट { $path }: रिकर्सिव्ह नेमस्पेस साक्षी सुरू करणे

journal.cli.journal.archive.source.windows.unsupported.cancel.recursive.namespace.witness = सपोर्ट नसलेले जर्नलचे रूट { $path }: रिकर्सिव्ह नेमस्पेस साक्षी रद्द करणे

journal.cli.journal.archive.source.windows.unsupported.check.recursive.namespace.witness = सपोर्ट नसलेले जर्नलचे रूट { $path }: रिकर्सिव्ह नेमस्पेस साक्षी तपासणे

journal.cli.journal.archive.source.windows.unsupported.drain.recursive.namespace.witness = सपोर्ट नसलेले जर्नलचे रूट { $path }: रिकर्सिव्ह नेमस्पेस साक्षी रांग रिकामी करणे

journal.cli.journal.archive.source.windows.unsupported.wait.for.recursive.namespace.witness = सपोर्ट नसलेले जर्नलचे रूट { $path }: रिकर्सिव्ह नेमस्पेस साक्षीची वाट पाहणे

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness = रिकर्सिव्ह नेमस्पेस साक्षीची वाट पाहणे: { $detail }

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness.member = रिकर्सिव्ह नेमस्पेस साक्षीची वाट पाहणे { $member }: { $detail }

journal.cli.journal.archive.space.overflow = उपलब्ध डिस्क जागेचा ओव्हरफ्लो

journal.cli.journal.archive.space.platform = या प्लॅटफॉर्मवर डिस्कवरील जागेच्या तपासणीला सपोर्ट नाही

journal.cli.journal.archive.stopped.try.again = पुन्हा प्रयत्न करा, आणि पुन्हा थांबल्यास मदत घ्या.

journal.cli.journal.archive.summary = आर्काइव्ह एकत्र करणे: { $committed } कमिट केले, { $skipped } वगळले, { $failed } अयशस्वी.

journal.cli.journal.archive.target.changed = एक्सपोर्ट सुरू असताना आर्काइव्ह आउटपुट मार्ग बदलला: { $path }

journal.cli.journal.archive.target.collision = आर्काइव्ह आउटपुट आधीच अस्तित्वात आहे: { $path }

journal.cli.journal.archive.target.invalid = अवैध आर्काइव्ह आउटपुट { $path }: { $reason }

journal.cli.journal.archive.target.io = { $path } साठी { $operation } अयशस्वी झाले: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.filesystem.root = { $path } साठी आर्काइव्ह आउटपुट फाइलसिस्टम रूट उघडणे अयशस्वी झाले: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.parent = { $path } साठी आर्काइव्ह आउटपुटची वरची डिरेक्टरी उघडणे अयशस्वी झाले: { $detail }

journal.cli.journal.archive.target.io.retain.admitted.archive.output.parent = { $path } साठी स्वीकारलेली आर्काइव्ह आउटपुटची वरची डिरेक्टरी ठेवणे अयशस्वी झाले: { $detail }

journal.cli.journal.archive.target.io.revalidate.admitted.archive.output.parent = { $path } साठी स्वीकारलेली आर्काइव्ह आउटपुटची वरची डिरेक्टरी पुन्हा प्रमाणित करणे अयशस्वी झाले: { $detail }

journal.cli.journal.archive.target.io.stat.admitted.archive.output.parent = { $path } साठी स्वीकारलेल्या आर्काइव्ह आउटपुटच्या वरच्या डिरेक्टरीची स्थिती तपासणे अयशस्वी झाले: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.filesystem.root = { $path } साठी आर्काइव्ह आउटपुट फाइलसिस्टम रूटची स्थिती तपासणे अयशस्वी झाले: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.final.name = { $path } साठी आर्काइव्ह आउटपुट अंतिम नावाची स्थिती तपासणे अयशस्वी झाले: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.parent = { $path } साठी आर्काइव्ह आउटपुटच्या वरच्या डिरेक्टरीची स्थिती तपासणे अयशस्वी झाले: { $detail }

journal.cli.journal.archive.target.io.stat.opened.archive.output.parent = { $path } साठी उघडलेल्या आर्काइव्ह आउटपुटच्या वरच्या डिरेक्टरीची स्थिती तपासणे अयशस्वी झाले: { $detail }

journal.cli.journal.archive.target.io.stat.retained.archive.output.parent = { $path } साठी ठेवलेल्या आर्काइव्ह आउटपुटच्या वरच्या डिरेक्टरीची स्थिती तपासणे अयशस्वी झाले: { $detail }

journal.cli.journal.archive.target.unsafe = आर्काइव्ह आउटपुट असुरक्षित { $kind } आहे: { $path }

journal.cli.journal.archive.target.windows.changed = आर्काइव्ह आउटपुट बदलले: { $path }

journal.cli.journal.archive.target.windows.io = आर्काइव्ह आउटपुट { $path }: { $detail }

journal.cli.journal.archive.target.windows.unsafe = असुरक्षित आर्काइव्ह आउटपुट { $path }: { $reason }

journal.cli.journal.archive.temp.name = स्वतंत्र आर्काइव्ह तात्पुरते नाव तयार करता आले नाही

journal.cli.journal.archive.to.invalid = { $token_to } ही खरी { $token_yyyymmdd } तारीख असायला हवी

journal.cli.journal.archive.to.required = { $to_flag } साठी { $token_yyyymmdd } आवश्यक आहे

journal.cli.journal.archive.zero.write = रिकामे नसलेले लेखन करूनही आर्काइव्हच्या आउटपुट फाइलने शून्य बाइट दिले

journal.cli.journal.facet.argument.ios = { $platform } वर उपलब्ध नाही

journal.cli.journal.facet.argument.unexpected = अनपेक्षित आर्ग्युमेंट

journal.cli.journal.facet.content.unsafe = असुरक्षित पैलू मजकूर: { $path }

journal.cli.journal.facet.doctor.adopted.heading = हस्तांतरण केलेले नोंद नसलेले पैलू

journal.cli.journal.facet.doctor.adoption.failed = { $destination } (हस्तांतरण अयशस्वी: { $error })

journal.cli.journal.facet.doctor.adoption.unmerged = { $folders_remaining ->
    [one] { $destination } (हस्तांतरण अयशस्वी: { $error }; { $unmerged } एकत्र केले नाही)
   *[other] { $destination } (हस्तांतरण अयशस्वी: { $error }; { $unmerged } एकत्र केली नाहीत)
    }

journal.cli.journal.facet.doctor.argument.merge = { $merge_flag } साठी { $adopt_flag } आवश्यक आहे

journal.cli.journal.facet.doctor.collision.heading = साध्या फाइलच्या टक्करी

journal.cli.journal.facet.doctor.empty = कळवण्यासारखे काहीही नाही.

journal.cli.journal.facet.doctor.failed.heading = अयशस्वी ठरलेले नोंद नसलेले पैलू

journal.cli.journal.facet.doctor.fix.ios = { $fix_flag } हे { $platform } वर उपलब्ध नाही

journal.cli.journal.facet.doctor.folders.hidden = ज्या फोल्डरची नावे डॉटने सुरू होतात ती कधीही पैलू नसतात, त्यामुळे या पैलू घोषणा दुर्लक्षित केल्या आहेत: { $folders }

journal.cli.journal.facet.doctor.group.ambiguous = { $members }: { $facets } सारखी नावे आहेत; एकाशी जुळण्यासाठी फोल्डरचे नाव बदला, नंतर { $adopt_flag } { $merge_flag } सह चालवा

journal.cli.journal.facet.doctor.group.damaged = { $members }: { $facets } सारखी नावे आहेत, ज्याची { $declaration } आधी दुरुस्त करणे आवश्यक आहे

journal.cli.journal.facet.doctor.help = वापर: { $syntax }{ $line_break }{ $retire_syntax }

journal.cli.journal.facet.doctor.history.failed = क्रियांच्या लॉगचे स्कॅन अयशस्वी झाले: { $error }

journal.cli.journal.facet.doctor.history.merged = { $name } ला { $destination } मध्ये एकत्र केले

journal.cli.journal.facet.doctor.history.recorded = क्रियांच्या लॉगमधून बंद केलेल्या पैलूंची नावे नोंद केली आहेत:

journal.cli.journal.facet.doctor.history.renamed = { $name } चे नाव बदलून { $destination } केले

journal.cli.journal.facet.doctor.history.reused = हे पैलू पूर्वी नाव बदलून किंवा एकत्र करून बंद केले होते आणि त्यांची नावे नंतर नवीन पैलूला दिली गेली, त्यामुळे त्यांचा उल्लेख असलेला जुना मजकूर वेगळा ओळखता येत नाही. काहीही बदलले नाही: { $names }

journal.cli.journal.facet.doctor.history.unknown = क्रियांच्या लॉगमध्ये ही नावे आहेत, पण ती कुठे गेली याचा उल्लेख नाही: { $names }. मजकूर अजूनही एकाचा उल्लेख करत असल्यास, त्याची नोंद { $retire_arguments } किंवा { $deleted_flag } ने करा.

journal.cli.journal.facet.doctor.history.unrecorded = क्रियांच्या लॉगमध्ये बंद केलेली दिसणारी पण नोंद नसलेली पैलूंची नावे (त्यांची नोंद करण्यासाठी { $fix_flag } सह चालवा):

journal.cli.journal.facet.doctor.leftovers.failed = एकत्र केल्यानंतर उरलेल्या फाइल वाचता आल्या नाहीत: { $error }

journal.cli.journal.facet.doctor.leftovers.kept = पैलू एकत्र केल्यानंतर उरलेली फोल्डर ज्यांमध्ये काही फाइलची एकमेव कॉपी असू शकते. ती हटवू नका; त्यांना ट्रॅशमध्ये हलवण्यासाठी { $fix_flag } सह चालवा: { $folders }

journal.cli.journal.facet.doctor.leftovers.moved = पैलू एकत्र केल्यानंतर उरलेली फोल्डर जशी होती तशी ट्रॅशमध्ये हलवली: { $folders }

journal.cli.journal.facet.doctor.leftovers.safe = मध्येच थांबलेल्या पैलू एकत्रीकरणातून उरलेली फोल्डर, कोणतेही एकत्रीकरण सुरू नसल्यावर हटवणे सुरक्षित आहे: { $folders }

journal.cli.journal.facet.doctor.link.duplicate.open = { $facet }: '{ $id }' एकापेक्षा जास्त फोल्डरमधून लिंक केले आहे ({ $folders })

journal.cli.journal.facet.doctor.link.duplicate.repaired = { $facet }: '{ $id }' एकापेक्षा जास्त फोल्डरमधून लिंक केले होते ({ $folders })

journal.cli.journal.facet.doctor.link.merged.open = { $folder_count ->
    [one] { $facet }: '{ $id }' ला '{ $successor }' मध्ये एकत्र केले होते, आणि { $folders } फोल्डर अजूनही त्याला लिंक करते
   *[other] { $facet }: '{ $id }' ला '{ $successor }' मध्ये एकत्र केले होते, आणि { $folders } फोल्डर अजूनही त्याला लिंक करतात
    }

journal.cli.journal.facet.doctor.link.merged.repaired = { $folder_count ->
    [one] { $facet }: '{ $id }' ला '{ $successor }' मध्ये एकत्र केले होते, आणि { $folders } फोल्डर त्याला लिंक करत होते
   *[other] { $facet }: '{ $id }' ला '{ $successor }' मध्ये एकत्र केले होते, आणि { $folders } फोल्डर त्याला लिंक करत होती
    }

journal.cli.journal.facet.doctor.link.misnamed.open = { $facet }: '{ $id }' हे '{ $id }' नावाच्या फोल्डरऐवजी { $folders } फोल्डरमधून लिंक केले आहे

journal.cli.journal.facet.doctor.link.misnamed.repaired = { $facet }: '{ $id }' हे '{ $id }' नावाच्या फोल्डरऐवजी { $folders } फोल्डरमधून लिंक केले होते

journal.cli.journal.facet.doctor.link.unreadable = { $facet }: { $folders } फोल्डरमध्ये अशी लिंक आहे जी वाचता किंवा वापरता येत नाही

journal.cli.journal.facet.doctor.link.unreadable.check = { $facet }: { $folders } फोल्डरमध्ये अशी लिंक आहे जी वाचता किंवा वापरता येत नाही; { $fix_flag } ती तशीच ठेवते

journal.cli.journal.facet.doctor.link.unreadable.undecided = { $facet }: { $folders } फोल्डरमध्ये अशी लिंक आहे जी वाचता किंवा वापरता येत नाही ({ $fix_flag } ती कोणत्या घटकाला लिंक करते ते ओळखू शकत नाही, म्हणून ती तशीच ठेवते)

journal.cli.journal.facet.doctor.links.check = दुरुस्त करायच्या घटक लिंक (ज्या करता येतील त्या दुरुस्त करण्यासाठी { $fix_flag } सह चालवा):

journal.cli.journal.facet.doctor.links.check.failed = घटक लिंक तपासणी अयशस्वी झाली: { $error }

journal.cli.journal.facet.doctor.links.left = घटक लिंक जशा होत्या तशा ठेवल्या:

journal.cli.journal.facet.doctor.links.repair.failed = घटक लिंक दुरुस्ती अयशस्वी झाली: { $error }

journal.cli.journal.facet.doctor.links.repaired = घटक लिंक दुरुस्त केल्या:

journal.cli.journal.facet.doctor.links.rescan = निर्देशिका रिफ्रेश करण्यासाठी '{ $rescan_command }' चालवा.

journal.cli.journal.facet.doctor.lock.failed = पैलू लॉक घेतले गेले नाही: { $error }

journal.cli.journal.facet.doctor.maintenance.heading = कमिट केलेल्या एकत्रीकरणातील देखभाल त्रुटी

journal.cli.journal.facet.doctor.merge.collision = { $source } -> { $destination }: { $path } ({ $retained } ठेवले)

journal.cli.journal.facet.doctor.merge.failed = { $source } -> { $destination } (कमिट होण्यापूर्वी एकत्रीकरण अयशस्वी झाले: { $error })

journal.cli.journal.facet.doctor.merge.ios = { $platform } वर पैलू एकत्र करणे उपलब्ध नाही

journal.cli.journal.facet.doctor.merged.heading = एकत्र केलेले नोंद नसलेले पैलू

journal.cli.journal.facet.doctor.merged.none = कोणताही नोंद नसलेला पैलू नोंदणीकृत किंवा एकत्र केला नाही.

journal.cli.journal.facet.doctor.merges.incomplete = एक किंवा अधिक नोंद नसलेले पैलू एकत्रीकरण देखभाल त्रुटींसह कमिट झाले

journal.cli.journal.facet.doctor.orphans.count = { $count ->
    [one] { $count } नोंद नसलेला पैलू आढळला. त्याची नोंदणी करण्यासाठी { $adopt_flag } सह चालवा.
   *[other] { $count } नोंद नसलेले पैलू आढळले. त्यांची नोंदणी करण्यासाठी { $adopt_flag } सह चालवा.
    }

journal.cli.journal.facet.doctor.orphans.heading = नोंद नसलेले पैलू:

journal.cli.journal.facet.doctor.orphans.held = क्रियांच्या लॉगनुसार या पैलूंची नावे बंद केली आहेत, त्यामुळे त्यांची फोल्डर नोंदणीकृत नाहीत; त्यांची नोंद करण्यासाठी { $fix_flag } सह चालवा: { $folders }

journal.cli.journal.facet.doctor.orphans.none = कोणताही नोंद नसलेला पैलू आढळला नाही.

journal.cli.journal.facet.doctor.orphans.retired = या फोल्डरमध्ये एकत्र केलेल्या किंवा नाव बदलून दुसऱ्या पैलूत गेलेल्या पैलूंच्या नावाखाली मजकूर आहे, त्यामुळे ती पैलू म्हणून नोंदणीकृत नाहीत; त्यांच्या फाइल आहेत तिथेच ठेवल्या आहेत: { $folders }

journal.cli.journal.facet.doctor.queue.failed = दुरुस्ती पूर्ण झाली, पण तिचे शोध अपडेट रांगेत टाकता आले नाही: { $error }

journal.cli.journal.facet.doctor.reference = - { $name }: { $count } ({ $first } ते { $last })

journal.cli.journal.facet.doctor.references.command = पुन्हा उपलब्ध करण्यासाठी चालवा: { $retire_command }

journal.cli.journal.facet.doctor.references.failed = संदर्भ स्कॅन अयशस्वी झाले: { $error }

journal.cli.journal.facet.doctor.references.missing = भाग या पैलूंची नावे घेतात, जे अस्तित्वात नाहीत आणि बंद केल्याची नोंदही नाही. निवडलेल्या पैलूपुरते मर्यादित एजंट तो मजकूर पाहू शकत नाहीत; बाकी सर्व पाहू शकतात:

journal.cli.journal.facet.doctor.registered.none = कोणताही नोंद नसलेला पैलू नोंदणीकृत केला नाही.

journal.cli.journal.facet.doctor.registration.failed = { $slug } नोंदणीकृत केले, पण त्याची नोंद लिहिता आली नाही: { $error }

journal.cli.journal.facet.doctor.repair.failed = बंद केलेल्या पैलूंची नावे दुरुस्त करता आली नाहीत: { $error }

journal.cli.journal.facet.doctor.repaired.count = { $repaired ->
    [one] { $repaired } नोंद नसलेला पैलू दुरुस्त केला. शोध अपडेट होत आहे.
   *[other] { $repaired } नोंद नसलेले पैलू दुरुस्त केले. शोध अपडेट होत आहे.
    }

journal.cli.journal.facet.doctor.repaired.heading = दुरुस्त केलेले नोंद नसलेले पैलू:

journal.cli.journal.facet.doctor.repairs.failed = एक किंवा अधिक नोंद नसलेले पैलू दुरुस्त करणे अयशस्वी झाले

journal.cli.journal.facet.doctor.repairs.failed.count = { $repaired ->
    [one] { $failed_orphans ->
        [one] { $repaired } नोंद नसलेला पैलू दुरुस्त केला; { $failed_orphans } नोंद नसलेला पैलू अयशस्वी झाला. निर्देशिका रिफ्रेश करण्यासाठी '{ $rescan_command }' चालवा.
       *[other] { $repaired } नोंद नसलेला पैलू दुरुस्त केला; { $failed_orphans } नोंद नसलेले पैलू अयशस्वी झाले. निर्देशिका रिफ्रेश करण्यासाठी '{ $rescan_command }' चालवा.
        }
   *[other] { $failed_orphans ->
        [one] { $repaired } नोंद नसलेले पैलू दुरुस्त केले; { $failed_orphans } नोंद नसलेला पैलू अयशस्वी झाला. निर्देशिका रिफ्रेश करण्यासाठी '{ $rescan_command }' चालवा.
       *[other] { $repaired } नोंद नसलेले पैलू दुरुस्त केले; { $failed_orphans } नोंद नसलेले पैलू अयशस्वी झाले. निर्देशिका रिफ्रेश करण्यासाठी '{ $rescan_command }' चालवा.
        }
    }

journal.cli.journal.facet.doctor.repairs.maintenance.count = { $repaired ->
    [one] { $merges ->
        [one] { $repaired } नोंद नसलेला पैलू दुरुस्त केला; { $merges } एकत्रीकरण कमिट झाले पण नंतर देखभाल त्रुटी आली. वर 'कमिट केलेल्या एकत्रीकरणातील देखभाल त्रुटी' पहा. निर्देशिका रिफ्रेश करण्यासाठी '{ $rescan_command }' चालवा.
       *[other] { $repaired } नोंद नसलेला पैलू दुरुस्त केला; { $merges } एकत्रीकरणे कमिट झाली पण नंतर देखभाल त्रुटी आली. वर 'कमिट केलेल्या एकत्रीकरणातील देखभाल त्रुटी' पहा. निर्देशिका रिफ्रेश करण्यासाठी '{ $rescan_command }' चालवा.
        }
   *[other] { $merges ->
        [one] { $repaired } नोंद नसलेले पैलू दुरुस्त केले; { $merges } एकत्रीकरण कमिट झाले पण नंतर देखभाल त्रुटी आली. वर 'कमिट केलेल्या एकत्रीकरणातील देखभाल त्रुटी' पहा. निर्देशिका रिफ्रेश करण्यासाठी '{ $rescan_command }' चालवा.
       *[other] { $repaired } नोंद नसलेले पैलू दुरुस्त केले; { $merges } एकत्रीकरणे कमिट झाली पण नंतर देखभाल त्रुटी आली. वर 'कमिट केलेल्या एकत्रीकरणातील देखभाल त्रुटी' पहा. निर्देशिका रिफ्रेश करण्यासाठी '{ $rescan_command }' चालवा.
        }
    }

journal.cli.journal.facet.doctor.retired.malformed = { $retired_path } पार्स होत नाही ({ $detail }). ती पुन्हा तयार करण्यासाठी { $fix_flag } सह चालवा; तिने राखून ठेवलेले कोणतेही नाव मोकळे केले जात नाही.

journal.cli.journal.facet.doctor.retired.rebuilt = { $retired_path } पार्स झाली नाही ({ $detail }); ती { $path } येथे हलवून पुन्हा तयार केली.

journal.cli.journal.facet.doctor.retired.reserved = या नावांचा शोध लागला नाही आणि ती हटवल्याची नोंद केली आहे: { $names }.

journal.cli.journal.facet.doctor.retired.unreadable = { $retired_path } वाचता आली नाही ({ $detail }). तिच्या परवानग्या तपासा; ती तशीच ठेवली आहे.

journal.cli.journal.facet.doctor.search.failed = शोध अपडेट रांगेत टाकता आले नाही: { $error }

journal.cli.journal.facet.doctor.search.queued = पैलूतील बदलांनुसार शोध अपडेट होत आहे.

journal.cli.journal.facet.doctor.search.skipped = { $retired_path } अजून वापरता येत नसल्यामुळे शोध अपडेट केला नाही.

journal.cli.journal.facet.doctor.twins.heading = तुमच्याकडे असलेल्या पैलूसारखी नावे असलेली फोल्डर:

journal.cli.journal.facet.doctor.twins.merge = ही त्याच्यासोबत वेगळे पैलू म्हणून नोंदवली जात नाहीत. त्यात एकत्र करण्यासाठी { $adopt_flag } { $merge_flag } सह चालवा; एकत्र करणे कायमचे असते, आणि दोन्हीकडे असलेल्या फाइलसाठी पैलूची कॉपी ठेवली जाते.

journal.cli.journal.facet.doctor.twins.preview = काय येईल हे आधी पाहण्यासाठी: { $merge_command } { $source } { $into_flag } { $destination } { $dry_run_flag }

journal.cli.journal.facet.doctor.unclear.heading = जशी होती तशी ठेवलेली फोल्डर

journal.cli.journal.facet.doctor.variants.heading = समान नावांचे गट:

journal.cli.journal.facet.doctor.variants.merge = यांची नोंदणी केली नाही. ती एकात एकत्र करण्यासाठी { $adopt_flag } { $merge_flag } सह चालवा.

journal.cli.journal.facet.doctor.variants.register = नोंदणी करण्यापूर्वी समान नावे एकत्र करण्यासाठी { $adopt_flag } { $merge_flag } सह चालवा.

journal.cli.journal.facet.entry.unsafe = असुरक्षित पैलू नोंद: { $path }

journal.cli.journal.facet.hidden.damaged = { $path } येथील लपवलेली नावे वाचता येत नाहीत, त्यामुळे काहीही बदलले नाही: { $detail }

journal.cli.journal.facet.hidden.empty = कोणतेही नाव दिलेले नाही

journal.cli.journal.facet.hidden.field.text = { $key } हा मजकूर नाही

journal.cli.journal.facet.hidden.field.unknown = अज्ञात फील्ड { $key }

journal.cli.journal.facet.hidden.names.list = { $names_field } ही सूची नाही

journal.cli.journal.facet.hidden.row.empty = नाव रिकामे आहे

journal.cli.journal.facet.hidden.row.error = नाव { $index }: { $detail }

journal.cli.journal.facet.hidden.row.object = ऑब्जेक्ट नाही

journal.cli.journal.facet.json.object = { $path } हे { $json_format } ऑब्जेक्ट नाही

journal.cli.journal.facet.link.conflict = एकत्र केल्या जाणाऱ्या फोल्डरमध्ये { $path } चा मजकूर वेगळा आहे, त्यामुळे काहीही एकत्र केले नाही

journal.cli.journal.facet.link.file.encoding = { $path } हा { $encoding } मजकूर नाही

journal.cli.journal.facet.link.ids.exhausted = नोट्ससाठी ID क्रमांक संपले आहेत

journal.cli.journal.facet.link.invalid.name = '{ $name }' हे घटक ID म्हणून वापरता येत नाही

journal.cli.journal.facet.link.not.file = { $path } ही फाइल नसून फोल्डर किंवा लिंक आहे, त्यामुळे काहीही एकत्र केले नाही

journal.cli.journal.facet.link.observation.corrupt = { $source } मध्ये खराब झालेले ऑब्झर्व्हेशन: { $detail }

journal.cli.journal.facet.link.observation.malformed = { $source } मधील ओळ { $line } येथे चुकीच्या स्वरूपातील ऑब्झर्व्हेशन: { $reason }

journal.cli.journal.facet.link.occupied = '{ $id }' फोल्डरमध्ये दुसरा घटक आहे किंवा ते वाचता येत नाही

journal.cli.journal.facet.link.repair.destination = ज्या पैलूमध्ये एकत्र केले जात आहे त्यातील '{ $id }' च्या फोल्डरमध्ये दुसरा घटक आहे किंवा ते वाचता येत नाही, त्यामुळे काहीही बदलले नाही; काय दुरुस्त करायचे हे पाहण्यासाठी '{ $doctor_command }' चालवा

journal.cli.journal.facet.link.repair.named = '{ $facet }' पैलूमधील '{ $id }' च्या फोल्डरमध्ये दुसरा घटक आहे किंवा ते वाचता येत नाही, त्यामुळे काहीही बदलले नाही; काय दुरुस्त करायचे हे पाहण्यासाठी '{ $doctor_command }' चालवा

journal.cli.journal.facet.link.successor.missing = ते ज्या घटकात एकत्र झाले तो घटक सापडत नाही

journal.cli.journal.facet.log.action.queue = क्रियांच्या लॉगचे शोध अपडेट रांगेत टाकता आले नाही: { $error }

journal.cli.journal.facet.log.detections.queue = शोध निर्देशिकेसाठी पैलू शोध रांगेत टाकले नाहीत facet={ $facet } cause={ $error }

journal.cli.journal.facet.log.trash.unfinished = ट्रॅश आयटम { $id }: हलवला, नंतर पूर्ण होईल: { $error }

journal.cli.journal.facet.merge.argument.confirm = एकत्र करणे कायमचे असते आणि ते पूर्ववत करता येत नाही; { $dry_run_flag } ने ते आधी तपासा, नंतर { $yes_flag } सह पुन्हा चालवा

journal.cli.journal.facet.merge.argument.dest = { $into_flag } साठी { $destination_argument } आवश्यक आहे

journal.cli.journal.facet.merge.argument.into = { $into_dest } आवश्यक आहे

journal.cli.journal.facet.merge.argument.invalid = अवैध { $source_argument } किंवा { $destination_argument }

journal.cli.journal.facet.merge.argument.source = { $source_argument } आवश्यक आहे

journal.cli.journal.facet.merge.cleanup.failed = एकत्रीकरण पूर्ण झाले, पण त्यातून उरलेली फोल्डर काढता आली नाहीत: { $error }; ती साफ करण्यासाठी '{ $repair_command }' चालवा

journal.cli.journal.facet.merge.collisions.kept = या फाइल दोन्ही पैलूंमध्ये होत्या. '{ $destination }' ने स्वतःची कॉपी ठेवली; '{ $source }' मधील कॉपी ठेवली आहे आणि '{ $repair_command }' ती ट्रॅशमध्ये हलवते:

journal.cli.journal.facet.merge.collisions.trashed = या फाइल दोन्ही पैलूंमध्ये होत्या. '{ $destination }' ने स्वतःची कॉपी ठेवली; '{ $source }' मधील कॉपी ट्रॅशमध्ये आहे:

journal.cli.journal.facet.merge.complete = '{ $source }' ला '{ $destination }' मध्ये एकत्र केले. निर्देशिका पुन्हा तयार करणे पूर्ण झाले.

journal.cli.journal.facet.merge.destination.absent = '{ $destination }' हा पैलू नाही

journal.cli.journal.facet.merge.destination.id = '{ $destination }' ला अजून स्थिर ID नाही; आधी '{ $backfill_command }' चालवा

journal.cli.journal.facet.merge.destination.retired = '{ $destination }' हे बंद केलेले पैलू नाव म्हणून नोंद आहे; तपशिलासाठी '{ $doctor_command }' चालवा

journal.cli.journal.facet.merge.detections.failed = त्याचे शोध रांगेत टाकले नाहीत

journal.cli.journal.facet.merge.failed = पैलू एकत्र करणे अयशस्वी झाले

journal.cli.journal.facet.merge.help = वापर: { $syntax }

journal.cli.journal.facet.merge.preview.empty = काहीही नाही.

journal.cli.journal.facet.merge.preview.entities = { $count ->
    [one] { $count } घटक दोन्ही पैलूंमध्ये लिंक केला आहे; सर्व नोट्स ठेवून त्याची एकच लिंक राहील.
   *[other] { $count } घटक दोन्ही पैलूंमध्ये लिंक केले आहेत; सर्व नोट्स ठेवून प्रत्येकाची एकच लिंक राहील.
    }

journal.cli.journal.facet.merge.preview.fields = ज्या घटक फील्डसाठी '{ $destination }' स्वतःचे वेगळे मूल्य ठेवेल:

journal.cli.journal.facet.merge.preview.files = दोन्ही पैलूंमधील एकत्र न करता येणाऱ्या फाइल. '{ $destination }' स्वतःची कॉपी ठेवेल आणि '{ $source }' मधील कॉपी ट्रॅशमध्ये जाईल:

journal.cli.journal.facet.merge.preview.heading = सराव चाचणी, काहीही बदलले नाही. '{ $source }' ला '{ $destination }' मध्ये एकत्र केल्यास हे गमवावे लागेल:

journal.cli.journal.facet.merge.preview.notes = { $count ->
    [one] आधीपासून असलेल्या नोट्सनंतर { $count } नोटला नवीन क्रमांक मिळेल.
   *[other] आधीपासून असलेल्या नोट्सनंतर { $count } नोट्सना नवीन क्रमांक मिळेल.
    }

journal.cli.journal.facet.merge.preview.records = त्याच ID ची वेगळी नोंद ठेवल्यामुळे वगळल्या जाणाऱ्या नोंदी (आधी '{ $destination }' वाचून प्रत्येक ID ची पहिली नोंद ठेवली जाते):

journal.cli.journal.facet.merge.preview.settings = '{ $source }' च्या { $declaration } मधील सेटिंग्ज, जी पुढे नेली जाणार नाहीत.

journal.cli.journal.facet.merge.queue.failed = दुरुस्ती पूर्ण झाली, पण तिचे शोध अपडेट रांगेत टाकता आले नाही: { $error }

journal.cli.journal.facet.merge.scratch.failed = सराव चाचणीची तात्पुरती कॉपी { $path } काढता आली नाही: { $error }; इतर काहीही बदलले नाही आणि ते फोल्डर हटवता येते

journal.cli.journal.facet.merge.source.absent = '{ $source }' हा पैलू नाही

journal.cli.journal.facet.merge.source.declared = '{ $source }' हा नोंदणीकृत पैलू आहे, नोंद नसलेले फोल्डर नाही

journal.cli.journal.facet.merge.source.only = '{ $source }' हा म्यूट नसलेला एकमेव पैलू आहे आणि जर्नलमध्ये किमान एक राहतो; आधी '{ $destination }' अनम्यूट करा

journal.cli.journal.facet.merge.source.retired = '{ $source }' हे बंद केलेल्या पैलूचे नाव आहे

journal.cli.journal.facet.merge.trash.failed = एकत्रीकरण पूर्ण झाले, पण त्याने बदललेल्या फाइल ट्रॅशमध्ये हलवता आल्या नाहीत: { $error }; त्या ठेवल्या आहेत आणि '{ $repair_command }' त्यांना तेथे हलवते

journal.cli.journal.facet.name.encoding = पैलूचे नाव { $encoding } नाही

journal.cli.journal.facet.name.unsafe = { $slug } साठी असुरक्षित पैलू घोषणा

journal.cli.journal.facet.notify.queue = शोध अपडेट रांगेत टाकता आले नाही: { $error }

journal.cli.journal.facet.notify.search = शोध अपडेट झाला नाही: { $reason }

journal.cli.journal.facet.path.encoding = { $path } हे { $encoding } नाही

journal.cli.journal.facet.path.plain = { $path } हा साधा पाथ नाही

journal.cli.journal.facet.record.declaration.damaged = पैलू घोषणा खराब झाली आहे: { $detail }

journal.cli.journal.facet.record.declaration.exists = पैलू घोषणा आधीच अस्तित्वात आहे: { $path }

journal.cli.journal.facet.record.declaration.invalid = पैलूची घोषणा ऑब्जेक्ट नाही: { $path }

journal.cli.journal.facet.record.declaration.missing = पैलू घोषणा नाही: { $path }

journal.cli.journal.facet.record.declaration.unreadable = पैलू घोषणा वाचता आली नाही: { $detail }

journal.cli.journal.facet.record.id.duplicate = योग्य स्वरूपातील डुप्लिकेट पैलू आयडेंटिफायर डिस्कवर आधीच आहे: { $id }

journal.cli.journal.facet.record.id.entropy = आयडेंटिफायरसाठी यादृच्छिक बाइट मिळवता आले नाहीत: { $error }

journal.cli.journal.facet.record.id.exhausted = वेगळा पैलू आयडेंटिफायर तयार करण्याचे प्रयत्न संपले

journal.cli.journal.facet.record.link.invalid = पैलू घटक लिंक ऑब्जेक्ट नाही: { $path }

journal.cli.journal.facet.record.malformed.activity = { $path } ओळ { $line } येथील ॲक्टिव्हिटी व्याख्या वाचता येत नाहीत: { $reason }

journal.cli.journal.facet.record.malformed.observation = चुकीच्या स्वरूपातील ऑब्झर्व्हेशन { $source } ओळ { $line }: { $reason }

journal.cli.journal.facet.record.marker.invalid = पैलू घटक-लिंक दुरुस्ती समाप्ती मार्कर रिकामा किंवा चुकीच्या स्वरूपात आहे: { $path }

journal.cli.journal.facet.record.minimum = '{ $facet }' हा एकमेव चालू पैलू आहे; जर्नलमध्ये किमान एक राहतो

journal.cli.journal.facet.record.missing.names = { $names_field } ऑब्जेक्ट नाही

journal.cli.journal.facet.record.name.retired = '{ $name }' हे पैलूचे नाव एकत्र केलेल्या किंवा नाव बदललेल्या पैलूचे होते आणि आता ते त्याच्याकडे नेते

journal.cli.journal.facet.record.not.object = { $json_format } ऑब्जेक्ट नाही

journal.cli.journal.facet.record.reason.content = रिकामी नसलेली content स्ट्रिंग असलेले ऑब्जेक्ट अपेक्षित होते

journal.cli.journal.facet.record.reason.history = अवैध { $history_field } फील्ड

journal.cli.journal.facet.record.reason.id = { $id_field } हा चिन्हरहित पूर्णांक असायला हवा

journal.cli.journal.facet.record.reason.json = अवैध { $json_format }

journal.cli.journal.facet.record.reason.object = ऑब्जेक्ट अपेक्षित होते

journal.cli.journal.facet.record.reason.relation = रिकामी नसलेली content स्ट्रिंग किंवा relation असलेले ऑब्जेक्ट अपेक्षित होते

journal.cli.journal.facet.record.reason.retired = अवैध { $retired_field } फील्ड

journal.cli.journal.facet.record.retired.conflict = '{ $name }' हे पैलूचे नाव वेगळ्या निकालासह आधीच बंद केल्याची नोंद आहे

journal.cli.journal.facet.record.retired.damaged = { $retired_path } वाचता आली नाही ({ $detail }); '{ $repair_command }' चालवा

journal.cli.journal.facet.record.source.snapshot = स्नॅपशॉट

journal.cli.journal.facet.retire.argument = { $retire_flag } साठी { $name_argument } आणि नंतर { $into_facet } किंवा { $deleted_flag } आवश्यक आहे

journal.cli.journal.facet.retire.deleted = '{ $name }' हटवल्याची नोंद केली आहे. शोध अपडेट होत आहे.

journal.cli.journal.facet.retire.encoding = नावे { $encoding } असायला हवीत

journal.cli.journal.facet.retire.folder = '{ $name }' हे या जर्नलमधील फोल्डर आहे; फक्त आता अस्तित्वात नसलेले नावच बंद करता येते

journal.cli.journal.facet.retire.merged = '{ $name }' हे '{ $target }' मध्ये एकत्र केल्याची नोंद केली आहे. शोध अपडेट होत आहे.

journal.cli.journal.facet.retire.name = '{ $name }' हे पैलूचे नाव नाही

journal.cli.journal.facet.retire.target = '{ $target }' हा स्थिर ID असलेला पैलू नाही; आधी '{ $backfill_command }' चालवा

journal.cli.journal.facet.retire.trashed = '{ $name }' ट्रॅशमध्ये आहे; ते परत मिळवण्यासाठी सेटिंग्जमध्ये जा, किंवा त्याचे नाव बंद करण्यासाठी ते आधी मिटवा

journal.cli.journal.facet.transaction.exists = ट्रान्झॅक्शन पाथ आधीच अस्तित्वात आहे: { $path }

journal.cli.journal.facet.transaction.rollback = ट्रान्झॅक्शन अयशस्वी झाले आणि पूर्ववत (rollback) केले: { $primary }

journal.cli.journal.facet.transaction.rollback.failed = ट्रान्झॅक्शन अयशस्वी झाले ({ $primary }); पूर्ववत (rollback) करणेही अयशस्वी झाले ({ $rollback_error })

journal.cli.journal.facet.trash.absent = ते आता ट्रॅशमध्ये नाही

journal.cli.journal.facet.trash.busy = ते आधीच रिकव्हर केले किंवा मिटवले जात आहे

journal.cli.journal.facet.trash.io = तुमचा ट्रॅश बदलता आला नाही: { $error }

journal.cli.journal.facet.trash.missing = तुमच्या जर्नलमध्ये असा कोणताही { $item } नाही

journal.cli.journal.facet.trash.unfinished = ते ट्रॅशमध्ये आहे आणि ते हलवण्याचे काम ट्रॅश पूर्ण करेल

journal.cli.journal.facet.trash.unknown = हे बिल्ड ते परत मिळवू शकत नाही

journal.cli.journal.help.desc.doctor = जर्नलची स्थिती आणि लोकल आवश्यकता तपासा

journal.cli.journal.help.desc.down = तुमचे जर्नल थांबवा

journal.cli.journal.help.desc.mcp = कोडिंग एजंट कनेक्ट करा आणि लोकल किंवा रिमोट { $term } मार्ग तपासा

journal.cli.journal.help.desc.open = तुमच्या ब्राउझरमध्ये तुमचे जर्नल उघडा (उदाहरणार्थ: { $example_cmd })

journal.cli.journal.help.desc.setup = या कॉम्प्युटरवर तुमचे जर्नल सेट अप करा

journal.cli.journal.help.desc.status = तुमचे जर्नल अस्तित्वात आहे का आणि त्यात किती दिवस आहेत ते दाखवा

journal.cli.journal.help.desc.up = तुमचे जर्नल सुरू करा आणि ते तयार होईपर्यंत थांबा

journal.cli.journal.help.overview = { $invocation } - या कॉम्प्युटरवरील जर्नल{ $line_break }{ $line_break }वापर: { $syntax }{ $line_break }{ $line_break }{ $old_command } हे '{ $invocation }' येथे हलवले आहे; लोकल जर्नल क्रियांसाठी ती कमांड वापरा.{ $line_break }{ $line_break }लोकल कमांड:{ $line_break }{ $commands }{ $line_break }{ $line_break }प्रोसेस कमांड:{ $line_break }{ $processes }{ $line_break }{ $line_break }जर्नल-लोकल कमांड:{ $line_break }{ $local }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }ही मदत दाखवा{ $line_break }{ $syntax_continuation_17 }{ $line_break }{ $syntax_continuation_18 }

journal.cli.journal.help.overview.v3 = { $invocation } - या कॉम्प्युटरवरील जर्नल{ $line_break }{ $line_break }वापर: { $syntax }{ $line_break }{ $line_break }सामान्य कमांड:{ $line_break }{ $common }{ $line_break }{ $line_break }लोकल आणि देखभाल कमांड:{ $line_break }{ $local }{ $line_break }{ $line_break }सेवा आणि पाइपलाइन कमांड:{ $line_break }{ $processes }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }ही मदत दाखवा{ $line_break }{ $indent_2 }{ $version_option }{ $gap_1 }आवृत्ती दाखवा{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_1 }सविस्तर मोड चालू करा

journal.cli.journal.help.path = वापर: { $syntax }{ $line_break }{ $line_break }निवडलेला जर्नल पाथ दाखवा.

journal.cli.journal.help.root = वापर: { $syntax }{ $line_break }{ $line_break }प्रकल्प रूट दाखवा.

journal.cli.journal.help.setup.copy = वापर: { $syntax }

journal.cli.journal.help.status = वापर: { $syntax }{ $line_break }{ $line_break }जर्नल अस्तित्वात आहे का आणि त्यात किती दिवस आहेत ते दाखवा.

journal.cli.journal.help.usage = वापर: { $syntax }

journal.cli.journal.helper.inspect = { $code }: नेटिव्ह जर्नल एक्झिक्युटेबल फाइल तपासता आली नाही: { $error }

journal.cli.journal.helper.missing.mac = { $code }: { $path }. journal ॲप पुन्हा इंस्टॉल करा.

journal.cli.journal.helper.missing.other = { $code }: { $path }. { $package } पुन्हा इंस्टॉल करा.

journal.cli.journal.helper.mode.mac = { $code }: { $path }. journal ॲप पुन्हा इंस्टॉल करा.

journal.cli.journal.helper.mode.other = { $code }: { $path }. { $package } पुन्हा इंस्टॉल करा.

journal.cli.journal.host.path.utf8 = नेटिव्ह जर्नल पाथ शोधणे अयशस्वी: शोधलेला जर्नल पाथ वैध UTF-8 नाही

journal.cli.journal.host.status.absent = जर्नल: { $path }{ $line_break }स्रोत: { $source }{ $line_break }अस्तित्वात आहे: नाही{ $line_break }दिवस: { $days }

journal.cli.journal.host.status.directory = नेटिव्ह जर्नल स्थिती अयशस्वी: जर्नलचे रूट ही डिरेक्टरी नाही: { $path }

journal.cli.journal.host.status.exists = जर्नल: { $path }{ $line_break }स्रोत: { $source }{ $line_break }अस्तित्वात आहे: होय{ $line_break }दिवस: { $days }

journal.cli.journal.host.status.inspect = नेटिव्ह जर्नल स्थिती अयशस्वी: { $path } तपासता आले नाही: { $error }

journal.cli.journal.host.status.mark = खूण: { $mark }

journal.cli.journal.host.status.mark.unavailable = आत्ता उपलब्ध नाही

journal.cli.journal.host.status.utf8 = नेटिव्ह जर्नल स्थिती अयशस्वी: शोधलेला जर्नल पाथ वैध UTF-8 नाही

journal.cli.journal.indexer.argument.argument = अनपेक्षित आर्ग्युमेंट

journal.cli.journal.indexer.argument.budget = { $budget_seconds_flag } साठी धन संख्या आवश्यक आहे

journal.cli.journal.indexer.argument.drain = { $drain_flag } साठी { $apply_flag } आवश्यक आहे

journal.cli.journal.indexer.argument.duplicate = अनपेक्षित किंवा डुप्लिकेट आर्ग्युमेंट

journal.cli.journal.indexer.argument.file = { $rescan_file_flag } साठी { $path } आवश्यक आहे

journal.cli.journal.indexer.argument.ios = { $ios } वर उपलब्ध नाही

journal.cli.journal.indexer.argument.missing.agent = { $agent_flag } साठी { $agent } आवश्यक आहे

journal.cli.journal.indexer.argument.missing.day = { $day_flag } साठी { $day } आवश्यक आहे

journal.cli.journal.indexer.argument.missing.day.from = { $day_from_flag } साठी { $day } आवश्यक आहे

journal.cli.journal.indexer.argument.missing.day.to = { $day_to_flag } साठी { $day } आवश्यक आहे

journal.cli.journal.indexer.argument.missing.facet = { $facet_flag } साठी { $facet } आवश्यक आहे

journal.cli.journal.indexer.argument.missing.limit = { $limit_flag } साठी ऋण नसलेला पूर्णांक आवश्यक आहे

journal.cli.journal.indexer.argument.missing.offset = { $offset_flag } साठी ऋण नसलेला पूर्णांक आवश्यक आहे

journal.cli.journal.indexer.argument.missing.stream = { $stream_flag } साठी { $stream } आवश्यक आहे

journal.cli.journal.indexer.argument.missing.top = { $top_flag } साठी ऋण नसलेला पूर्णांक आवश्यक आहे

journal.cli.journal.indexer.argument.rescan.conflict = { $rescan_file_flag } हे { $rescan_flag } किंवा { $rescan_full_flag } सोबत वापरता येत नाही

journal.cli.journal.indexer.argument.unsupported = सपोर्ट नसलेली फाइल

journal.cli.journal.indexer.build.building = बिल्ड: तयार होत आहे

journal.cli.journal.indexer.build.complete = बिल्ड: पूर्ण झाले

journal.cli.journal.indexer.build.unknown = बिल्ड: अज्ञात

journal.cli.journal.indexer.calendar.at = ओळ { $line }: { $reason }

journal.cli.journal.indexer.calendar.import = { $rel } मधील कॅलेंडर नोट्स वगळल्या: { $error }

journal.cli.journal.indexer.calendar.line.repeat = कॅलेंडर नोट ओळ { $line } एकाच इव्हेंटची पुनरावृत्ती करते

journal.cli.journal.indexer.calendar.line.skip = कॅलेंडर नोट ओळ { $line } वगळली: { $reason }

journal.cli.journal.indexer.calendar.segment = कॅलेंडर नोट्स वगळल्या: { $rel } कोणत्याही भागामध्ये नाही

journal.cli.journal.indexer.calendar.settings = सेटिंग्ज फाइल वाचता आल्यावर { $path } मधील कॅलेंडर इव्हेंट सूचीमध्ये दिसेल: { $error }

journal.cli.journal.indexer.calendar.source = कॅलेंडर नोट्स फक्त कॅलेंडर स्ट्रीम आणि कॅलेंडर इंपोर्टमधून वाचल्या जातात: { $rel }

journal.cli.journal.indexer.calendar.unlisted = { $path } मधील कॅलेंडर नोट सूचीमध्ये नाही: { $reason }

journal.cli.journal.indexer.calendar.validation.account.must.be.a.string.or.null = { $account_field } ही स्ट्रिंग किंवा { $null_key } असायला हवी

journal.cli.journal.indexer.calendar.validation.all.day.must.be.true.or.false = { $all_day_field } हे { $true_key } किंवा { $false_key } असायला हवे

journal.cli.journal.indexer.calendar.validation.attendee.status.must.be.a.string.or.null = सहभागी { $status_field } ही स्ट्रिंग किंवा { $null_key } असायला हवी

journal.cli.journal.indexer.calendar.validation.attendee.you.must.be.true.or.false = सहभागी { $you_field } हे { $true_key } किंवा { $false_key } असायला हवे

journal.cli.journal.indexer.calendar.validation.attendees.must.be.an.array = { $attendees_field } हा ॲरे असायला हवा

journal.cli.journal.indexer.calendar.validation.change.must.be.added.changed.or.removed = { $change_field } हे { $added_changed_or_removed_key } असायला हवे

journal.cli.journal.indexer.calendar.validation.changed.at.falls.outside.the.segment.window = { $changed_at_field } भागाच्या कालावधीबाहेर आहे

journal.cli.journal.indexer.calendar.validation.changed.at.must.be.a.time.with.an.offset = { $changed_at_field } ही ऑफसेटसह वेळ असायला हवी

journal.cli.journal.indexer.calendar.validation.each.attendee.must.be.an.object = प्रत्येक सहभागी ऑब्जेक्ट असायला हवा

journal.cli.journal.indexer.calendar.validation.end.cannot.be.read.as.a.date.or.time = { $end_field } तारीख किंवा वेळ म्हणून वाचता येत नाही

journal.cli.journal.indexer.calendar.validation.end.is.before.start = { $end_field } सुरुवातीच्या आधी आहे

journal.cli.journal.indexer.calendar.validation.end.must.be.a.string.or.null = { $end_field } ही स्ट्रिंग किंवा { $null_key } असायला हवी

journal.cli.journal.indexer.calendar.validation.event.and.occurrence.repeat.an.earlier.line = { $event_field } आणि occurrence आधीच्या ओळीची पुनरावृत्ती करतात

journal.cli.journal.indexer.calendar.validation.event.must.be.a.non.empty.string = { $event_field } ही रिकामी नसलेली स्ट्रिंग असायला हवी

journal.cli.journal.indexer.calendar.validation.expanded.must.be.true.when.present = { $expanded_field } असल्यास ते { $true_key } असायला हवे

journal.cli.journal.indexer.calendar.validation.field.missing = { $key } नाही

journal.cli.journal.indexer.calendar.validation.field.type = { $key } ही स्ट्रिंग किंवा { $null_input } असायला हवी

journal.cli.journal.indexer.calendar.validation.file.encoding = फाइल { $encoding } नाही

journal.cli.journal.indexer.calendar.validation.file.holds.no.notes = फाइलमध्ये कोणत्याही नोट्स नाहीत

journal.cli.journal.indexer.calendar.validation.file.lines = फाइलमध्ये 5,000 पेक्षा जास्त नोट्स आहेत

journal.cli.journal.indexer.calendar.validation.file.size = फाइलचा आकार 8 { $unit } पेक्षा जास्त आहे

journal.cli.journal.indexer.calendar.validation.filename = फाइलचे नाव { $prefix }, त्यानंतर लहान अक्षरांतील 64 हेक्स अंक आणि { $suffix } असे असायला हवे

journal.cli.journal.indexer.calendar.validation.import.must.be.a.non.empty.string = { $import_field } ही रिकामी नसलेली स्ट्रिंग असायला हवी

journal.cli.journal.indexer.calendar.validation.imported.at.must.be.a.time.with.an.offset = { $imported_at_key } ही ऑफसेटसह वेळ असायला हवी

journal.cli.journal.indexer.calendar.validation.line.is.empty = ओळ रिकामी आहे

journal.cli.journal.indexer.calendar.validation.line.is.not.a.json.object = ओळ { $json_key } ऑब्जेक्ट नाही

journal.cli.journal.indexer.calendar.validation.occurrence.cannot.be.read.as.a.date.or.time = { $occurrence_field } तारीख किंवा वेळ म्हणून वाचता येत नाही

journal.cli.journal.indexer.calendar.validation.occurrence.must.be.a.string.or.null = { $occurrence_field } ही स्ट्रिंग किंवा { $null_key } असायला हवी

journal.cli.journal.indexer.calendar.validation.organizer.must.be.an.object.or.null = { $organizer_field } हे ऑब्जेक्ट किंवा { $null_key } असायला हवे

journal.cli.journal.indexer.calendar.validation.person.field = { $what } { $key } ही स्ट्रिंग किंवा { $null_input } असायला हवी

journal.cli.journal.indexer.calendar.validation.segment.grid = भागाने जर्नलच्या ग्रिडवरील एक 300-सेकंदाचा कालावधी दर्शवावा

journal.cli.journal.indexer.calendar.validation.segment.must.name.a.span.on.its.day = भागाने त्याच्या दिवसातील कालावधी दर्शवावा

journal.cli.journal.indexer.calendar.validation.start.and.end.must.be.dates.exactly.when.all.day.is.true = { $all_day_field } हे { $true_key } असतानाच { $start_field } आणि { $end_field } या तारखा असायला हव्यात

journal.cli.journal.indexer.calendar.validation.start.and.end.must.both.carry.an.offset.or.both.have.none = { $start_field } आणि { $end_field } या दोन्हींना ऑफसेट असावा किंवा दोन्हींनाही नसावा

journal.cli.journal.indexer.calendar.validation.start.cannot.be.read.as.a.date.or.time = { $start_field } तारीख किंवा वेळ म्हणून वाचता येत नाही

journal.cli.journal.indexer.calendar.validation.start.is.missing = { $start_field } नाही

journal.cli.journal.indexer.calendar.validation.version = { $v_field } हे 1 असायला हवे

journal.cli.journal.indexer.chunker.activity = सपोर्ट नसलेली डेस्कटॉप ॲक्टिव्हिटी आवृत्ती

journal.cli.journal.indexer.chunker.calendar = कॅलेंडर नोट वगळली: { $reason }

journal.cli.journal.indexer.chunker.lines = { $collapsed ->
    [one] निर्देशिका तयार करताना { $collapsed } खूप मोठ्या Markdown ओळीवरील अतिरिक्त मोकळ्या जागा एकत्र केल्या
   *[other] निर्देशिका तयार करताना { $collapsed } खूप मोठ्या Markdown ओळींवरील अतिरिक्त मोकळ्या जागा एकत्र केल्या
    }

journal.cli.journal.indexer.classification.absent = वर्गीकरण: डेटाबेस नाही

journal.cli.journal.indexer.classification.complete = वर्गीकरण: पूर्ण झाले (प्रोसेस केले { $processed }, अवर्गीकृत { $unclassified })

journal.cli.journal.indexer.classification.incomplete = वर्गीकरण: कर्सर '{ $cursor }' येथे अपूर्ण सोबतची फाइल ('{ $repair }' चालवा)

journal.cli.journal.indexer.classification.mismatch = वर्गीकरण: कर्सर '{ $cursor }' येथे कव्हरेज जुळले नाही (प्रोसेस केले { $processed }, बाकी { $remaining }, गहाळ { $missing }, अवर्गीकृत { $unclassified })

journal.cli.journal.indexer.classification.missing = { $missing ->
    [one] तुकडा वर्गीकरण कव्हरेज जुळले नाही: { $missing } ओळ गहाळ आहे
   *[other] तुकडा वर्गीकरण कव्हरेज जुळले नाही: { $missing } ओळी गहाळ आहेत
    }

journal.cli.journal.indexer.classification.progress = वर्गीकरण: कर्सर '{ $cursor }' येथे सुरू आहे (प्रोसेस केले { $processed }, बाकी { $remaining }, गहाळ { $missing }, अवर्गीकृत { $unclassified })

journal.cli.journal.indexer.classification.stall = तुकडा वर्गीकरणाचे राहिलेले काम अडकले आहे: { $err }

journal.cli.journal.indexer.classification.stalled = वर्गीकरण: '{ $path }' येथे अडकले आहे (प्रोसेस केले { $processed }, बाकी { $remaining }, गहाळ { $missing }, अवर्गीकृत { $unclassified })

journal.cli.journal.indexer.classification.unready = वर्गीकरण: कर्सर '{ $cursor }' येथे तयार नाही ('{ $repair_command }' चालवा)

journal.cli.journal.indexer.database.absent = निर्देशिका: नाही

journal.cli.journal.indexer.database.files = फाइल: डिस्कवर { $discovered }, निर्देशिकेत { $indexed }, अद्ययावत { $current }, जुन्या झालेल्या { $stale }, गहाळ { $missing }, अयशस्वी { $failed }, नोंद नसलेल्या { $orphaned }, पूर्ण पुन्हा स्कॅन होईपर्यंत ठेवलेल्या { $retained }, आता अपात्र पण अजून शोधात असलेल्या { $ineligible_rows }, वाचता न येणाऱ्या { $unreadable }, निर्देशिकेसाठी अपात्र { $ineligible }

journal.cli.journal.indexer.database.present = निर्देशिका: आहे

journal.cli.journal.indexer.database.sqlite = { $sqlite } डेटाबेस नाही

journal.cli.journal.indexer.database.unreadable = निर्देशिका: वाचता येत नाही ({ $reason })

journal.cli.journal.indexer.discovery.listing = glob ट्रॅव्हर्सल अयशस्वी: `{ $path }` वाचताना त्रुटी आली: { $error }

journal.cli.journal.indexer.discovery.pattern = अवैध glob नमुना: { $error }

journal.cli.journal.indexer.discovery.prefix = आढळलेला पाथ { $path } हा { $root } रूटखाली नाही

journal.cli.journal.indexer.discovery.relative = आढळलेला पाथ वैध { $encoding } नाही: { $path }

journal.cli.journal.indexer.discovery.root = glob रूट वैध { $encoding } नाही: { $path }

journal.cli.journal.indexer.drain.result = { $processed ->
    [one] { $processed } शोध अपडेट लागू केले; { $failed } अयशस्वी; { $remaining } रांगेत { $remaining ->
        [one] बाकी आहे.
       *[other] बाकी आहेत.
        }
   *[other] { $processed } शोध अपडेट लागू केली; { $failed } अयशस्वी; { $remaining } रांगेत { $remaining ->
        [one] बाकी आहे.
       *[other] बाकी आहेत.
        }
    }

journal.cli.journal.indexer.edge.blob = जोडणाऱ्या रेषेच्या ओळीत सपोर्ट नसलेले blob मूल्य आहे

journal.cli.journal.indexer.edge.day = अवैध जोडणाऱ्या रेषेचा दिवस: { $day }

journal.cli.journal.indexer.edge.dst = जोडणाऱ्या रेषेच्या ओळीसाठी रिकामी नसलेली स्ट्रिंग { $dst_field } आवश्यक आहे

journal.cli.journal.indexer.edge.event = इव्हेंट टाइमस्टँप { $integer } मर्यादेबाहेर आहे

journal.cli.journal.indexer.edge.integer = जोडणाऱ्या रेषेचे पूर्णांक फील्ड { $field } हे { $integer } मर्यादेबाहेर आहे

journal.cli.journal.indexer.edge.json = { $path } साठी जोडणाऱ्या रेषेचा स्रोत { $json } पार्स करणे अयशस्वी: { $error }

journal.cli.journal.indexer.edge.kind = अज्ञात जोडणाऱ्या रेषेचा प्रकार: { $kind }

journal.cli.journal.indexer.edge.path = अवैध ऑब्झर्व्हेशन पाथ: { $path }

journal.cli.journal.indexer.edge.payload = { $source } पेलोड { $json } ऑब्जेक्ट असायला हवा, { $value_type } मिळाले

journal.cli.journal.indexer.edge.refresh = { $rel } साठी जोडणाऱ्या रेषेचे रिफ्रेश वगळत आहे: { $error }

journal.cli.journal.indexer.edge.relation = ऑब्झर्व्हेशन संबंधात { $kind_field } नाही

journal.cli.journal.indexer.edge.segment.day = अवैध भाग दिवस: { $day }

journal.cli.journal.indexer.edge.segment.key = अवैध भाग की: { $segment }

journal.cli.journal.indexer.edge.segment.time = भागाचा टाइमस्टँप { $integer } मर्यादेबाहेर आहे

journal.cli.journal.indexer.edge.src = जोडणाऱ्या रेषेच्या ओळीसाठी रिकामी नसलेली स्ट्रिंग { $src_field } आवश्यक आहे

journal.cli.journal.indexer.edge.string = { $value_type } प्रकाराच्या { $field } मूल्यासाठी { $python } पुन्हा तयार करता येत नाही

journal.cli.journal.indexer.edge.target = ऑब्झर्व्हेशन संबंधातील { $target_field } ही रिकामी नसलेली स्ट्रिंग असायला हवी

journal.cli.journal.indexer.edge.type = { $source } साठी जोडणाऱ्या रेषेचा प्रकार स्ट्रिंग असायला हवा, { $value_type } मिळाले

journal.cli.journal.indexer.edge.unsupported = जोडणाऱ्या रेषेचे फील्ड { $field } हे { $value_type } ला सपोर्ट करत नाही

journal.cli.journal.indexer.error.file = rescan-file अयशस्वी: { $detail }

journal.cli.journal.indexer.error.rebuild = जोडणारी रेषा पुन्हा तयार करणे अयशस्वी: { $detail }

journal.cli.journal.indexer.error.reset = रीसेट अयशस्वी: { $detail }

journal.cli.journal.indexer.error.scan = स्कॅन अयशस्वी: { $detail }

journal.cli.journal.indexer.files.activity.membership.insert = { $rel } साठी ॲक्टिव्हिटी सदस्यत्व जोडणे अयशस्वी: { $error }

journal.cli.journal.indexer.files.activity.provenance.insert = { $rel } साठी ॲक्टिव्हिटी मूळ स्रोत जोडणे अयशस्वी: { $error }

journal.cli.journal.indexer.files.calendar.listing = { $rel } साठी कॅलेंडर सूची तयार करणे अयशस्वी: { $error }

journal.cli.journal.indexer.files.calendar.note.insert = { $rel } साठी कॅलेंडर नोट जोडणे अयशस्वी: { $error }

journal.cli.journal.indexer.files.chunk.group.offset.insert = { $rel } साठी तुकडा गट ऑफसेट जोडणे अयशस्वी: { $error }

journal.cli.journal.indexer.files.chunk.insert = { $rel } साठी तुकडा जोडणे अयशस्वी: { $error }

journal.cli.journal.indexer.files.chunk.source.mapping = { $rel } साठी तुकडा स्रोत मॅपिंग अयशस्वी: { $error }

journal.cli.journal.indexer.files.classification.insert = { $rel } साठी वर्गीकरण जोडणे अयशस्वी: { $error }

journal.cli.journal.indexer.files.content.read = { $rel } साठी मजकूर वाचणे अयशस्वी: { $error }

journal.cli.journal.indexer.files.facet = { $rel } साठी पैलू घोषणा स्कॅन अयशस्वी: { $error }

journal.cli.journal.indexer.files.hidden = { $rel } आत्ता शोधातून वगळले आहे: { $cause }

journal.cli.journal.indexer.files.memory.chain.serialization = { $rel } साठी आठवण साखळीचे सीरियलायझेशन अयशस्वी: { $error }

journal.cli.journal.indexer.files.memory.missing = { $rel } साठी प्रमाणित केलेली आठवणीची मूळ फाइल नाही

journal.cli.journal.indexer.files.memory.origin.serialization = { $rel } साठी आठवणीच्या मूळ स्रोताचे सीरियलायझेशन अयशस्वी: { $error }

journal.cli.journal.indexer.files.memory.original.insert = { $rel } साठी आठवणीची मूळ फाइल जोडणे अयशस्वी: { $error }

journal.cli.journal.indexer.files.memory.utf = { $rel } साठी आठवणीची मूळ फाइल { $utf } नाही: { $error }

journal.cli.journal.indexer.files.partial = { $rel } अंशतः आत्ता शोधातून वगळले आहे: { $cause }

journal.cli.journal.indexer.files.screen.text.source.insert = { $rel } साठी स्क्रीनवरील मजकूर स्रोत जोडणे अयशस्वी: { $error }

journal.cli.journal.indexer.generation.locked = आवृत्ती क्रमांक: { $generation } (ही आवृत्ती { $known } पर्यंत वाचते; लिहिता येते: नाही)

journal.cli.journal.indexer.generation.writable = आवृत्ती क्रमांक: { $generation } (ही आवृत्ती { $known } पर्यंत वाचते; लिहिता येते: होय)

journal.cli.journal.indexer.help.drain = वापर: { $syntax }{ $line_break }रांगेत असलेली शोध अपडेट लागू करा. { $force_flag } मध्ये उशिरा होणारे पुन्हा प्रयत्नही समाविष्ट असतात.{ $line_break }{ $budget_seconds_flag } मुळे N सेकंदांनंतर रांग रिकामी करणे थांबते. 300 सेकंदांपेक्षा कमी वेळ शिल्लक असल्यास संपूर्ण जर्नलचे अपडेट सुरू होत नाही आणि ते रांगेतच राहते.

journal.cli.journal.indexer.help.main = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $syntax_continuation_4 }

journal.cli.journal.indexer.help.path = वापर: { $syntax }

journal.cli.journal.indexer.help.status = वापर: { $syntax }

journal.cli.journal.indexer.hidden.activity = ही ॲक्टिव्हिटी लपवलेली आहे का ते सांगता येत नाही: { $rel } वाचता येत नाही: { $error }

journal.cli.journal.indexer.hidden.damaged = ही ॲक्टिव्हिटी लपवलेली आहे का ते सांगता येत नाही: { $path } मधील एक ओळ नोंद नाही

journal.cli.journal.indexer.hidden.days = शरीराच्या डेटाचे कोणते दिवस लपवले आहेत ते सांगता येत नाही: { $path } वाचता येत नाही

journal.cli.journal.indexer.hidden.trash = जर्नल पुन्हा काय तयार करत आहे ते सांगता येत नाही: { $error }

journal.cli.journal.indexer.hidden.week = या आठवडा पेजमधून काय वगळले आहे ते सांगता येत नाही: { $path } वाचता येत नाही

journal.cli.journal.indexer.hidden.weeks = आठवडा पेजमधून काय वगळले आहे ते सांगता येत नाही: { $path } वाचता येत नाही

journal.cli.journal.indexer.merge.commit = निर्देशिका बरोबर आहे आणि फक्त न एकत्रित केलेली आहे: { $fts } एकत्रीकरण कमिट करता आले नाही: { $error }

journal.cli.journal.indexer.merge.failed = निर्देशिका बरोबर आहे आणि फक्त न एकत्रित केलेली आहे: { $fts } एकत्रीकरण अयशस्वी: { $error }

journal.cli.journal.indexer.merge.start = निर्देशिका बरोबर आहे आणि फक्त न एकत्रित केलेली आहे: { $fts } एकत्रीकरण ट्रान्झॅक्शन सुरू करता आले नाही: { $error }

journal.cli.journal.indexer.migration.child = भाग एकत्रित स्थलांतराने { $rel_segment } ठेवले: चाइल्ड फाइल अद्ययावत नाही: { $rel }

journal.cli.journal.indexer.migration.discovery = भाग एकत्रित स्थलांतराने { $rel_segment } ठेवले: प्रोसेसिंग मॉड्यूल शोध अयशस्वी: { $error }

journal.cli.journal.indexer.migration.files = स्थलांतरानंतर निर्देशिका फाइल शिल्लक राहिल्या: { $paths }

journal.cli.journal.indexer.migration.mtime = भाग एकत्रित स्थलांतराने { $rel_segment } ठेवले: { $rel } साठी mtime वाचता आले नाही: { $error }

journal.cli.journal.indexer.migration.retained = भाग एकत्रित स्थलांतराने { $rel } ठेवले: { $error }

journal.cli.journal.indexer.migration.unclassified = भाग एकत्रित स्थलांतराने { $rel_segment } ठेवले: अवर्गीकृत प्रोसेसिंग मॉड्यूल Markdown { $rel }

journal.cli.journal.indexer.original.incomplete = { $rel } साठी आठवणीची मूळ फाइल अपूर्ण आहे: { $state }

journal.cli.journal.indexer.original.retained = { $rel } साठी आठवणीची मूळ फाइल तपासता आली नाही; कॅशे निर्देशिका ठेवली आहे: { $state }

journal.cli.journal.indexer.original.state.absent = नाही

journal.cli.journal.indexer.original.state.corrupt = खराब झालेली

journal.cli.journal.indexer.original.state.deleted = हटवलेली

journal.cli.journal.indexer.original.state.ready = तयार

journal.cli.journal.indexer.original.state.staged = तयार ठेवलेली

journal.cli.journal.indexer.original.state.unavailable = उपलब्ध नाही ({ $detail })

journal.cli.journal.indexer.original.state.unready = तयार नाही

journal.cli.journal.indexer.path.ready = पाथ शोध: तयार

journal.cli.journal.indexer.path.unready = पाथ शोध: तयार नाही

journal.cli.journal.indexer.progress.absent = वर्गीकरण: नाही

journal.cli.journal.indexer.progress.complete = वर्गीकरण: पूर्ण झाले

journal.cli.journal.indexer.progress.incomplete = वर्गीकरण: अपूर्ण

journal.cli.journal.indexer.progress.stalled = वर्गीकरण: { $path } येथे अडकले आहे

journal.cli.journal.indexer.progress.unknown = वर्गीकरण: अज्ञात पाथवर अडकले आहे

journal.cli.journal.indexer.query.absent = जर्नल निर्देशिका नाही: { $path }

journal.cli.journal.indexer.query.column.agent = एजंट

journal.cli.journal.indexer.query.column.day = दिवस

journal.cli.journal.indexer.query.column.facet = पैलू

journal.cli.journal.indexer.query.empty = जर्नल निर्देशिका रिकामी आहे: { $path }

journal.cli.journal.indexer.query.error = { $command }: { $detail }

journal.cli.journal.indexer.query.input = stdin वाचता आले नाही: { $error }

journal.cli.journal.indexer.query.locked = जर्नल निर्देशिका लॉक आहे ({ $path }): { $detail }

journal.cli.journal.indexer.query.more = ... +{ $remaining } अधिक

journal.cli.journal.indexer.query.none = कोणतेही निकाल सापडले नाहीत

journal.cli.journal.indexer.query.output = stdout लिहिता आले नाही: { $error }

journal.cli.journal.indexer.query.owner = संबंध शोधासाठी जर्नलचे मालक असणे आवश्यक आहे

journal.cli.journal.indexer.query.prompt = शोध>

journal.cli.journal.indexer.query.showing = { $total ->
    [one] { $total } निकालापैकी { $first }-{ $last } दाखवत आहे
   *[other] { $total } निकालांपैकी { $first }-{ $last } दाखवत आहे
    }

journal.cli.journal.indexer.query.total = { $total ->
    [one] एकूण: { $total } तुकडा
   *[other] एकूण: { $total } तुकडे
    }

journal.cli.journal.indexer.query.unreadable = जर्नल निर्देशिका वाचता येत नाही ({ $path }): { $detail }

journal.cli.journal.indexer.receipt.absent = शेवटचे स्कॅन: नोंद नाही

journal.cli.journal.indexer.receipt.full.finished = शेवटचे स्कॅन: { $time } रोजी पूर्ण स्कॅन, निर्देशिकेत { $indexed }, काढले { $removed }, अयशस्वी { $failed }

journal.cli.journal.indexer.receipt.full.stopped = शेवटचे स्कॅन: { $time } रोजीचे पूर्ण स्कॅन थांबले: { $error }

journal.cli.journal.indexer.receipt.light.finished = शेवटचे स्कॅन: { $time } रोजी झटपट स्कॅन, निर्देशिकेत { $indexed }, काढले { $removed }, अयशस्वी { $failed }

journal.cli.journal.indexer.receipt.light.stopped = शेवटचे स्कॅन: { $time } रोजीचे झटपट स्कॅन थांबले: { $error }

journal.cli.journal.indexer.rel.absolute = { $rel } हे जर्नल-सापेक्ष ({ $rel }ative) असायला हवे

journal.cli.journal.indexer.rel.backslash = { $rel } मध्ये { $posix } विभाजक असायला हवेत

journal.cli.journal.indexer.rel.empty = { $rel } रिकामे नसावे

journal.cli.journal.indexer.rel.invalidcomponent = { $rel } मध्ये रिकामे, { $current_component } किंवा { $parent_component } भाग नसावेत

journal.cli.journal.indexer.rel.trash = { $rel } मध्ये ट्रॅशचे नाव नसावे

journal.cli.journal.indexer.scan.calendar.invites = कॅलेंडर आमंत्रणे अजून लिंक केलेली नाहीत: { $error }

journal.cli.journal.indexer.scan.connections = या पुन्हा स्कॅनमध्ये कोणतेही नवीन संबंध जोडले गेले नाहीत. प्रतीक्षेत असलेले संबंध आत्ताच अद्ययावत करण्यासाठी { $rebuild_command } चालवा.

journal.cli.journal.indexer.scan.connections.failed = घटकांतील बदलांशी संबंध ताडून पाहिले नाहीत: { $error }

journal.cli.journal.indexer.scan.deferred = संपूर्ण शोध फेरी आधीच या बदलांवर काम करत आहे, त्यामुळे या तपासणीने ते तिच्यावर सोपवले. तपशिलासाठी { $status_command } चालवा.

journal.cli.journal.indexer.scan.edge.skip = { $rel } साठी जोडणाऱ्या रेषेचे काढून घेणे वगळत आहे: { $error }

journal.cli.journal.indexer.scan.failed = { $indexed ->
    [one] { $indexed } फाइल निर्देशिकेत जोडली, { $removed } काढले, { $skipped } वगळले, { $failed } अयशस्वी
   *[other] { $indexed } फाइल निर्देशिकेत जोडल्या, { $removed } काढले, { $skipped } वगळले, { $failed } अयशस्वी
    }

journal.cli.journal.indexer.scan.failure = { $failed ->
    [one] { $command }: { $failed } अपडेट निर्देशिकेत जोडता आले नाही; वरच्या चेतावण्या पहा
   *[other] { $command }: { $failed } अपडेट निर्देशिकेत जोडता आली नाहीत; वरच्या चेतावण्या पहा
    }

journal.cli.journal.indexer.scan.invalid.segment = { $rel } साठी जोडणाऱ्या रेषेचे काढून घेणे वगळत आहे: अवैध भाग की { $segment }

journal.cli.journal.indexer.scan.mtime = { $rel } साठी mtime वाचता आले नाही: { $error }

journal.cli.journal.indexer.scan.retained = { $count ->
    [one] झटपट स्कॅनने { $day } दिवसासाठी { $count } जुनी ओळ ठेवली: त्या दिवसासाठी शोधात कोणतीही फाइल आढळली नाही; ती काढून टाकण्यासाठी { $full_flag } सह पुन्हा चालवा
   *[other] झटपट स्कॅनने { $day } दिवसासाठी { $count } जुन्या ओळी ठेवल्या: त्या दिवसासाठी शोधात कोणतीही फाइल आढळली नाही; त्या काढून टाकण्यासाठी { $full_flag } सह पुन्हा चालवा
    }

journal.cli.journal.indexer.scan.summary = { $indexed ->
    [one] { $indexed } फाइल निर्देशिकेत जोडली, { $removed } काढले, { $skipped } वगळले
   *[other] { $indexed } फाइल निर्देशिकेत जोडल्या, { $removed } काढले, { $skipped } वगळले
    }

journal.cli.journal.indexer.speaker.duplicate = { $composite_id } साठी वक्ता जोडणारी रेषा ट्रान्सक्रिप्ट डुप्लिकेट { $field } { $sentence }

journal.cli.journal.indexer.speaker.missing = { $composite_id } साठी वक्ता जोडणारी रेषा ट्रान्सक्रिप्ट नाही

journal.cli.journal.indexer.speaker.unresolved = { $composite_id } साठी वक्ता जोडणारी रेषा ट्रान्सक्रिप्ट न सुटलेले आहे

journal.cli.journal.indexer.status.check = शेवटची शोध तपासणी: { $time } रोजी, निर्देशिकेत { $indexed }, काढले { $removed }

journal.cli.journal.indexer.status.check.absent = शेवटची शोध तपासणी: नोंद नाही

journal.cli.journal.indexer.status.check.overdue = शेवटची शोध तपासणी: वेळ उलटली आहे, तेव्हापासून सुरू असून पूर्ण झालेली नाही

journal.cli.journal.indexer.status.failure = अपयशाचे कारण: { $reason }

journal.cli.journal.indexer.status.health = स्थिती: { $state } ({ $description })

journal.cli.journal.indexer.status.queued = रांगेत: { $queued }

journal.cli.journal.indexer.status.removals = अजून काढून टाकायच्या नोंदी: { $removals }

journal.cli.journal.indexer.status.wait.days = सर्वात जुने रांगेतले: { $days } दि { $hours } ता प्रतीक्षेत

journal.cli.journal.indexer.status.wait.hours = सर्वात जुने रांगेतले: { $hours } ता { $minutes } मि प्रतीक्षेत

journal.cli.journal.indexer.status.wait.minutes = सर्वात जुने रांगेतले: { $minutes } मि प्रतीक्षेत

journal.cli.journal.indexer.status.wait.seconds = सर्वात जुने रांगेतले: { $seconds } से प्रतीक्षेत

journal.cli.journal.indexer.store.admission = { $operation } साठी निर्देशिका लिहिणारी प्रोसेस स्वीकारण्याची तपासणी अयशस्वी: { $cause }

journal.cli.journal.indexer.store.busy = { $operation } साठी निर्देशिका लिहिणारी प्रोसेस व्यस्त आहे: { $cause }

journal.cli.journal.indexer.store.encoding = पाथ वैध { $encoding } नाही: { $path }

journal.cli.journal.indexer.store.generation = शोध निर्देशिका { $brand } च्या नवीन आवृत्तीने लिहिली आहे (निर्देशिकेचा आवृत्ती क्रमांक { $found }; ही आवृत्ती { $known } पर्यंत वाचते), त्यामुळे ही आवृत्ती ती तशीच ठेवते

journal.cli.journal.indexer.store.lookup.cause = { $lookup_command }: { $cause }

journal.cli.journal.indexer.store.missing = फाइल सापडली नाही: { $path }

journal.cli.journal.indexer.store.original = { $path } येथे आठवणीची मूळ फाइल तपासता आली नाही; कॅशे निर्देशिका ठेवली आहे; स्रोत वाचता आल्यावर पुन्हा प्रयत्न करा: { $detail }

journal.cli.journal.indexer.store.outside = फाइल जर्नल डिरेक्टरीच्या बाहेर आहे: { $path }

journal.cli.journal.indexer.stream.json = { $path } साठी स्ट्रीम मार्कर { $syntax } अयशस्वी: { $error }

journal.cli.journal.indexer.stream.path = { $rel_segment } साठी स्ट्रीम मार्कर पाथ अयशस्वी: { $error }

journal.cli.journal.indexer.stream.read = { $path } साठी स्ट्रीम मार्कर वाचता आला नाही: { $error }

journal.cli.journal.indexer.warning = चेतावणी: { $warning }

journal.cli.journal.init.already.done = तुमचे जर्नल आधीच सेट अप केलेले आहे. ते तपासण्यासाठी { $cmd } चालवा.

journal.cli.journal.init.cancelled = सेटअप रद्द केला.

journal.cli.journal.init.error.request = सेटअप विनंती अयशस्वी: { $message }

journal.cli.journal.init.error.utf8 = { $cmd } साठी आर्ग्युमेंट वैध UTF-8 असायला हवीत.

journal.cli.journal.init.finalized = सेटअप पूर्ण झाला.

journal.cli.journal.init.help = वापर: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }ब्राउझर न उघडता टर्मिनलवरून नवीन जर्नल सेट अप करा.{ $line_break }{ $line_break }सबकमांड:{ $line_break }  { $sub_status }    सध्याची सेटअप प्रगती आणि खूण दाखवा{ $line_break }  { $sub_mark }      खुणेचा प्रस्ताव दाखवा किंवा पुन्हा तयार करा{ $line_break }  { $sub_lock }      सुचवलेली खूण कायमची लॉक करा{ $line_break }  { $sub_thinking }  विचारप्रक्रियेची निवड सेव्ह करा ({ $choices }){ $line_break }  { $sub_finalize }  सेटअप पूर्ण करा (ऐच्छिक { $flag_tz }){ $line_break }{ $line_break }विचारप्रक्रियेचे पर्याय:{ $line_break }  { $tok_local }         या कॉम्प्युटरवर मॉडेल चालवा{ $line_break }  { $tok_byo }           तुमचे स्वतःचे मॉडेल वापरा{ $line_break }  { $tok_conf }  गोपनीय प्रोसेसिंग वापरा{ $line_break }  { $tok_later }         नंतर निवडा{ $line_break }{ $line_break }पर्याय:{ $line_break }  { $flag_accept }      सध्याचा किंवा नवीन तयार केलेला खुणेचा प्रस्ताव लॉक करा{ $line_break }  { $flag_prop }  विशिष्ट प्रस्ताव ID लॉक करा{ $line_break }  { $flag_think }     विचारप्रक्रिया निवडा ({ $choices }){ $line_break }  { $flag_tz }     IANA टाइम झोन नाव सेट करा{ $line_break }  { $flag_json }             मशीनला वाचता येणारे आउटपुट दाखवा

journal.cli.journal.init.help.v2 = वापर: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }ब्राउझर न उघडता टर्मिनलवरून नवीन जर्नल सेट अप करा.{ $line_break }{ $line_break }सबकमांड:{ $line_break }  { $sub_status }    सध्याची सेटअप प्रगती, नाव आणि खूण दाखवा{ $line_break }  { $sub_name }      तुमचे जर्नल तुमच्यासाठी जे नाव वापरते ते सेव्ह करा{ $line_break }  { $sub_mark }      खुणेचा प्रस्ताव दाखवा किंवा पुन्हा तयार करा{ $line_break }  { $sub_lock }      सुचवलेली खूण कायमची लॉक करा{ $line_break }  { $sub_thinking }  विचारप्रक्रियेची निवड सेव्ह करा ({ $choices }){ $line_break }  { $sub_finalize }  सेटअप पूर्ण करा (ऐच्छिक { $flag_name }, { $flag_tz }){ $line_break }{ $line_break }विचारप्रक्रियेचे पर्याय:{ $line_break }  { $tok_local }         या कॉम्प्युटरवर मॉडेल चालवा{ $line_break }  { $tok_byo }           तुमचे स्वतःचे मॉडेल वापरा{ $line_break }  { $tok_conf }  गोपनीय प्रोसेसिंग वापरा{ $line_break }  { $tok_later }         नंतर निवडा{ $line_break }{ $line_break }पर्याय:{ $line_break }  { $flag_name }          तुमचे जर्नल तुमच्यासाठी जे नाव वापरते ते सेट करा{ $line_break }  { $flag_accept }      सध्याचा किंवा नवीन तयार केलेला खुणेचा प्रस्ताव लॉक करा{ $line_break }  { $flag_prop }  विशिष्ट प्रस्ताव ID लॉक करा{ $line_break }  { $flag_think }     विचारप्रक्रिया निवडा ({ $choices }){ $line_break }  { $flag_tz }     IANA टाइम झोन नाव सेट करा{ $line_break }  { $flag_json }             मशीनला वाचता येणारे आउटपुट दाखवा

journal.cli.journal.init.mark.already.locked = तुमच्या जर्नलची खूण आधीच लॉक केलेली आहे आणि ती पुन्हा तयार करता येत नाही.

journal.cli.journal.init.mark.conflict = तो खुणेचा प्रस्ताव आता अद्ययावत नाही. सध्याचा प्रस्ताव ID पाहण्यासाठी { $cmd } चालवा.

journal.cli.journal.init.mark.locked = लॉक केलेली खूण: { $mark }

journal.cli.journal.init.mark.locked.mismatch = तुमच्या जर्नलची खूण आधीच दुसऱ्या ID ({ $current }) साठी लॉक केलेली आहे.

journal.cli.journal.init.name.error.invalid = तुमचे नाव साध्या मजकुरात लिहा.

journal.cli.journal.init.name.error.path = फाइलचा पाथ नाही, तर नाव लिहा.

journal.cli.journal.init.name.error.placeholder = सामान्य लेबल नाही, तर तुम्हाला ज्या नावाने ओळखतात ते नाव लिहा. तुमचे जर्नल तुम्हाला इतरांपासून वेगळे ओळखण्यासाठी ते वापरते.

journal.cli.journal.init.name.error.required = तुमच्या जर्नलने कोणते नाव वापरावे ते लिहा.

journal.cli.journal.init.name.saved = नाव सेव्ह केले: { $name }

journal.cli.journal.init.noninteractive.mark = तुमच्या जर्नलची खूण अजून लॉक केलेली नाही. { $flag_a } किंवा { $flag_b } द्या, किंवा आधी { $cmd } चालवा.

journal.cli.journal.init.noninteractive.name = अजून कोणत्याही नावाची पुष्टी केलेली नाही. { $flag } द्या किंवा आधी { $cmd } चालवा.

journal.cli.journal.init.noninteractive.thinking = अजून विचारप्रक्रियेचा पर्याय सेव्ह केलेला नाही. { $flag } द्या.

journal.cli.journal.init.partial.mark.locked = सूचना: तुमच्या जर्नलची खूण आधीच कायमची लॉक केली आहे ({ $mark }).

journal.cli.journal.init.prompt.mark = ही खूण लॉक करायची, नवीन तयार करायची की बाहेर पडायचे? { $keys }:

journal.cli.journal.init.prompt.mark.invalid = लॉक करण्यासाठी { $lock }, पुन्हा तयार करण्यासाठी { $regen } किंवा बाहेर पडण्यासाठी { $quit } लिहा.

journal.cli.journal.init.prompt.name.default = तुमचे नाव [{ $default }] (ठेवण्यासाठी Enter दाबा):

journal.cli.journal.init.prompt.name.required = तुमचे नाव (पहिले नाव किंवा तुम्ही वापरता ते नाव):

journal.cli.journal.init.prompt.thinking = विचारप्रक्रिया निवडा ({ $tok_local }, { $tok_byo }, { $tok_conf }, { $tok_later }):

journal.cli.journal.init.prompt.timezone = टाइम झोन (IANA नाव, सध्याचे ठेवण्यासाठी Enter दाबा):

journal.cli.journal.init.recovery.paused = तुमचे जर्नल रिकव्हरीमध्ये पॉज केले आहे. ते तपासण्यासाठी { $cmd } चालवा.

journal.cli.journal.init.status.done = सेटअप: पूर्ण झाला

journal.cli.journal.init.status.mark.locked = खूण (लॉक केलेली): { $mark }

journal.cli.journal.init.status.mark.proposed = खूण (सुचवलेली): { $mark }

journal.cli.journal.init.status.mark.unavailable = खूण: आत्ता उपलब्ध नाही

journal.cli.journal.init.status.mark.uncommitted = खूण: अजून सेट अप केलेली नाही

journal.cli.journal.init.status.name.confirmed = नाव: { $name }

journal.cli.journal.init.status.name.suggested = नाव: अजून पुष्टी केलेली नाही (सुचवलेले: { $name })

journal.cli.journal.init.status.name.unset = नाव: अजून सेट केलेले नाही

journal.cli.journal.init.status.pending = सेटअप: अपूर्ण

journal.cli.journal.init.status.proposal = प्रस्ताव ID: { $id }

journal.cli.journal.init.status.recovery = सेटअप: रिकव्हरीमध्ये पॉज केला ({ $state })

journal.cli.journal.init.status.thinking.saved = विचारप्रक्रिया: { $choice }

journal.cli.journal.init.status.thinking.unset = विचारप्रक्रिया: अजून निवडलेली नाही

journal.cli.journal.init.thinking.download.failed = विचारप्रक्रियेची निवड { $local } सेव्ह केली, पण मॉडेल डाउनलोड सुरू झाले नाही: { $detail }

journal.cli.journal.init.thinking.label.byo = तुमचे स्वतःचे मॉडेल

journal.cli.journal.init.thinking.label.confidential = गोपनीय प्रोसेसिंग

journal.cli.journal.init.thinking.local.unavailable = या कॉम्प्युटरवर लोकल विचारप्रक्रिया उपलब्ध नाही. यापैकी एक निवडा: { $tok_byo } (तुमचे स्वतःचे मॉडेल), { $tok_conf } (गोपनीय प्रोसेसिंग) किंवा { $tok_later }.

journal.cli.journal.init.thinking.saved = विचारप्रक्रियेची निवड सेव्ह केली: { $choice }

journal.cli.journal.init.usage.flags.conflict = { $flag_a } किंवा { $flag_b } पैकी एक निवडा, दोन्ही नाही.

journal.cli.journal.init.usage.invalid.thinking = अज्ञात विचारप्रक्रिया पर्याय '{ $choice }'. वैध पर्याय: { $tok_local }, { $tok_byo } (तुमचे स्वतःचे मॉडेल), { $tok_conf } (गोपनीय प्रोसेसिंग) किंवा { $tok_later }.

journal.cli.journal.init.usage.missing.name = { $cmd } नंतर नाव द्या (उदाहरणार्थ: { $example }).

journal.cli.journal.init.usage.missing.proposal = { $cmd } मधील प्रस्ताव ID द्या.

journal.cli.journal.init.usage.missing.thinking = विचारप्रक्रियेचा पर्याय निवडा: { $tok_local }, { $tok_byo } (तुमचे स्वतःचे मॉडेल), { $tok_conf } (गोपनीय प्रोसेसिंग) किंवा { $tok_later }.

journal.cli.journal.init.usage.missing.value = { $flag } साठी मूल्य दिलेले नाही.

journal.cli.journal.init.usage.unknown = { $cmd } साठी अज्ञात पर्याय किंवा आर्ग्युमेंट: { $arg }

journal.cli.journal.local.directory = खरी डिरेक्टरी नाही: { $path }

journal.cli.journal.local.failure = { $invocation } { $token }: { $message }

journal.cli.journal.local.resolution.config = जर्नल शोधणे अयशस्वी: कॉन्फिगरेशन डीकोड अयशस्वी

journal.cli.journal.local.resolution.home = जर्नल शोधणे अयशस्वी: होम उपलब्ध नाही

journal.cli.journal.local.unknown = अज्ञात लोकल क्रिया

journal.cli.journal.lock.argument = अनपेक्षित आर्ग्युमेंट

journal.cli.journal.lock.failed = डॅशबोर्ड PIN काढून टाकता आला नाही. पुन्हा प्रयत्न करा.

journal.cli.journal.lock.help = वापर: { $syntax }{ $line_break }{ $line_break }या जर्नलसाठी डॅशबोर्ड PIN काढून टाका.

journal.cli.journal.lock.off = डॅशबोर्ड PIN बंद आहे.

journal.cli.journal.notify.error.facet = { $invocation }: त्रुटी: { $option } ला आता सपोर्ट नाही. { $action_flag } मध्ये पैलू निवड द्या; उदाहरणार्थ, { $action_flag } { $example }.

journal.cli.journal.notify.error.integer = { $invocation }: त्रुटी: { $auto_dismiss_flag } आर्ग्युमेंट: अवैध पूर्णांक मूल्य: '{ $value }'

journal.cli.journal.notify.error.message = { $invocation }: त्रुटी: ही आर्ग्युमेंट आवश्यक आहेत: { $positional }

journal.cli.journal.notify.error.unknown = { $invocation }: त्रुटी: अज्ञात आर्ग्युमेंट: { $token }

journal.cli.journal.notify.error.value = { $invocation }: त्रुटी: { $option } आर्ग्युमेंट: एक आर्ग्युमेंट अपेक्षित होते

journal.cli.journal.notify.failed = नोटिफिकेशन पाठवता आले नाही ({ $channel } सुरू आहे का?)

journal.cli.journal.notify.help = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                  { $message_options }{ $line_break }{ $line_break }{ $channel } मार्फत नोटिफिकेशन पाठवा{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $positional }नोटिफिकेशन मेसेजचा मजकूर{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $indent_2 }{ $title_option }{ $gap_9 }नोटिफिकेशनचे शीर्षक{ $line_break }{ $indent_2 }{ $icon_option }{ $gap_11 }{ $icon_set } आयकनचे नाव (डीफॉल्ट: { $mailbox }){ $line_break }{ $indent_2 }{ $event_option }{ $gap_9 }इव्हेंटचे नाव (डीफॉल्ट: { $default_show }{ $line_break }{ $indent_2 }{ $action_option }{ $gap_7 }क्लिक केल्यावर उघडायचा URL पाथ{ $line_break }{ $indent_2 }{ $app_option }{ $gap_13 }मूळ ॲपचे नाव{ $line_break }{ $indent_2 }{ $badge_option }{ $gap_9 }बॅज मजकूर किंवा संख्या{ $line_break }{ $syntax_continuation_18 }{ $line_break }                        N मिलिसेकंदांनंतर आपोआप डिसमिस करा{ $line_break }{ $indent_2 }{ $no_dismiss_option }{ $gap_10 }नोटिफिकेशन डिसमिस करता न येणारे ठेवा{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }सविस्तर आउटपुट चालू करा{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }डीबग लॉगिंग चालू करा

journal.cli.journal.notify.sent = नोटिफिकेशन पाठवले

journal.cli.journal.notify.utf8 = नेटिव्ह जर्नल नोटिफिकेशन अयशस्वी: मालकाची आर्ग्युमेंट वैध UTF-8 नाहीत

journal.cli.journal.process.admission = जर्नल प्रोसेस स्वीकारण्याची तपासणी अयशस्वी: { $detail }

journal.cli.journal.process.body = नेटिव्ह जर्नल प्रोसेस सुरू करणे अयशस्वी: { $token } साठी नेटिव्ह भाग नाही

journal.cli.journal.process.launch = नेटिव्ह जर्नल प्रोसेस सुरू करणे अयशस्वी: { $error }

journal.cli.journal.recovery.error.creds.field = स्टोरेज क्रेडेंशियल फाइलमधील '{ $field }' फील्ड नाही किंवा अवैध आहे.

journal.cli.journal.recovery.error.creds.json = स्टोरेज क्रेडेंशियल फाइल { $json } ऑब्जेक्ट म्हणून वाचता आली नाही.

journal.cli.journal.recovery.error.creds.read = स्टोरेज क्रेडेंशियल फाइल वाचता आली नाही ({ $reason }).

journal.cli.journal.recovery.error.key.cancelled = रिकव्हरी की प्रविष्ट करणे रद्द केले.

journal.cli.journal.recovery.error.key.empty = रिकव्हरी की रिकामी असू शकत नाही.

journal.cli.journal.recovery.error.key.large = रिकव्हरी की इनपुट खूप मोठे आहे.

journal.cli.journal.recovery.error.key.read = रिकव्हरी की वाचता आली नाही ({ $reason }).

journal.cli.journal.recovery.error.key.tty = लपवलेल्या रिकव्हरी की प्रॉम्प्टसाठी कोणतेही इंटरॅक्टिव्ह टर्मिनल उपलब्ध नाही. { $flag_a } किंवा { $flag_b } द्या.

journal.cli.journal.recovery.error.request = रिकव्हरी विनंती अयशस्वी: { $message }

journal.cli.journal.recovery.error.utf8 = { $cmd } साठी आर्ग्युमेंट वैध UTF-8 असायला हवीत.

journal.cli.journal.recovery.help = वापर: { $cmd }{ $line_break }{ $line_break }पेअर केलेल्या डिव्हाइसशिवाय या कॉम्प्युटरवरील पॉज केलेली जर्नल रिकव्हरी तपासा, पुन्हा प्रयत्न करा किंवा थांबवा.{ $line_break }{ $line_break }सबकमांड:{ $line_break }  { $sub_status }  तुमचे जर्नल रिकव्हरीमध्ये पॉज केले आहे का ते दाखवा{ $line_break }  { $sub_retry }   बाकी असलेल्या रिकव्हरी रिस्टोअरचा पुन्हा प्रयत्न करा{ $line_break }  { $sub_stop }    सुरू असलेले रिकव्हरी रिस्टोअर थांबवा{ $line_break }{ $line_break }पुन्हा प्रयत्न करण्याचे पर्याय:{ $line_break }  { $flag_file }     फाइलमधून रिकव्हरी की वाचा{ $line_break }  { $flag_stdin }           स्टँडर्ड इनपुटमधून रिकव्हरी की वाचा{ $line_break }  { $flag_snap }              अपेक्षित स्नॅपशॉट ID पडताळा{ $line_break }  { $flag_sub }          अपेक्षित सबट्री पडताळा{ $line_break }  { $flag_byo }  स्वतःच्या स्टोरेजचे क्रेडेंशियल फाइलमधून वाचा{ $line_break }  { $flag_broker }       सेव्ह केलेले बॅकअप क्रेडेंशियल रिफ्रेश करण्यासाठी सेवा पोर्टल URL ची पुष्टी करा{ $line_break }  { $flag_json }                         मशीनला वाचता येणारे आउटपुट दाखवा

journal.cli.journal.recovery.not.paused = तुमचे जर्नल रिकव्हरीमध्ये पॉज केलेले नाही.

journal.cli.journal.recovery.retry.accepted = रिकव्हरी रिस्टोअर पूर्ण झाले.

journal.cli.journal.recovery.retry.prompt = रिकव्हरी की:

journal.cli.journal.recovery.retry.storage.needed = हे रिस्टोअर तुमच्या स्वतःच्या स्टोरेजमधून कॉपी करते आणि तुमच्या जर्नलकडे स्टोरेज क्रेडेंशियल नाहीत. ब्राउझरमध्ये तुमचे जर्नल उघडून ती तेथे टाका. किंवा तुम्ही ज्या स्टोरेज तपशिलांसह सुरुवात केली ते `repository`, `backend` आणि `credentials` सह JSON फाइलमध्ये ठेवा, आणि `--byo-credentials-file` व त्या फाइलच्या पाथसह हे पुन्हा चालवा.

journal.cli.journal.recovery.status.active.no = सुरू आहे: नाही

journal.cli.journal.recovery.status.active.unknown = सुरू आहे: अज्ञात

journal.cli.journal.recovery.status.active.yes = सुरू आहे: होय

journal.cli.journal.recovery.status.snapshot = स्नॅपशॉट: { $snapshot }

journal.cli.journal.recovery.status.source.byo = स्रोत: तुमचे स्वतःचे स्टोरेज ({ $backend }, { $repository })

journal.cli.journal.recovery.status.source.hosted = स्रोत: एन्क्रिप्टेड बॅकअप ({ $company } चालवते)

journal.cli.journal.recovery.status.state = रिकव्हरी: { $state }

journal.cli.journal.recovery.status.subtree = सबट्री: { $subtree }

journal.cli.journal.recovery.stop.done = रिकव्हरी थांबवली.

journal.cli.journal.recovery.usage.key.argv = रिकव्हरी की कमांड लाइनवर देण्याऐवजी { $flag_a }, { $flag_b } किंवा लपवलेल्या प्रॉम्प्टने द्या.

journal.cli.journal.recovery.usage.key.conflict = { $flag_a } किंवा { $flag_b } पैकी एक निवडा, दोन्ही नाही.

journal.cli.journal.recovery.usage.missing.value = { $flag } साठी मूल्य दिलेले नाही.

journal.cli.journal.recovery.usage.unknown = { $cmd } साठी अज्ञात पर्याय किंवा आर्ग्युमेंट: { $arg }

journal.cli.journal.resolution.config = नेटिव्ह जर्नल शोधणे अयशस्वी: कॉन्फिगरेशन डीकोड अयशस्वी

journal.cli.journal.resolution.home = नेटिव्ह जर्नल शोधणे अयशस्वी: होम उपलब्ध नाही

journal.cli.journal.root.inspect = नेटिव्ह जर्नल प्रकल्प रूट शोधणे अयशस्वी: सध्याची एक्झिक्युटेबल फाइल तपासता आली नाही: { $error }

journal.cli.journal.root.package = नेटिव्ह जर्नल प्रकल्प रूट शोधणे अयशस्वी: { $path } वरून सोर्स चेकआउट किंवा इंस्टॉल केलेले { $product } पॅकेज सापडले नाही

journal.cli.oauth.callback.failure = साइन इन पूर्ण झाले नाही. तुमच्या जर्नलवर परत जा आणि पुन्हा प्रयत्न करा

journal.cli.oauth.callback.success = साइन इन झाले. तुम्ही हा टॅब बंद करून तुमच्या जर्नलवर परत जाऊ शकता

journal.cli.oauth.oura.callback.allowed = तुम्ही Oura येथे अनुमती दिली. तुम्ही हा टॅब बंद करू शकता; कनेक्ट झाल्यावर टर्मिनल सांगेल.

journal.cli.oauth.oura.callback.declined = Oura कनेक्ट झाले नाही. तुम्ही हा टॅब बंद करू शकता.

journal.cli.oauth.oura.callback.rejected = Oura ची अनुमती नाकारली.

journal.cli.path.create = जर्नल डिरेक्टरी तयार करता आली नाही ({ $source }): { $path }: { $error }

journal.cli.path.home = journal-path अयशस्वी: होम डिरेक्टरी शोधता आली नाही

journal.cli.path.utf8 = journal-path अयशस्वी: कॉन्फिगरेशन वैध { $encoding } नाही

journal.cli.social.failed = पूर्ण करता आले नाही: { $detail }

journal.cli.social.follow.done = { $sharer } ने तुमच्यासोबत शेअर केलेली स्पेस फॉलो करत आहे.

journal.cli.social.receive.added = { $activity_quantity ->
    [one] { $sharer } ने तुमच्यासोबत { $activities } नवीन ॲक्टिव्हिटी शेअर केली.
   *[other] { $sharer } ने तुमच्यासोबत { $activities } नवीन ॲक्टिव्हिटी शेअर केल्या.
    }

journal.cli.social.receive.failed = { $sharer } ने तुमच्यासोबत शेअर केलेली स्पेस वाचता आली नाही: { $detail }

journal.cli.social.receive.none = { $sharer } कडून नवीन काहीही नाही.

journal.cli.social.receive.nothing = तुम्ही अजून कोणत्याही स्पेस फॉलो करत नाही आहात.

journal.cli.social.receive.removed = { $activity_quantity ->
    [one] { $sharer } ने { $activities } ॲक्टिव्हिटी शेअर करणे थांबवले, त्यामुळे ती तुमच्या जर्नलमधून काढून टाकली आहे.
   *[other] { $sharer } ने { $activities } ॲक्टिव्हिटी शेअर करणे थांबवले, त्यामुळे त्या तुमच्या जर्नलमधून काढून टाकल्या आहेत.
    }

journal.cli.social.receive.updated = { $activity_quantity ->
    [one] { $sharer } ने तुमच्यासोबत शेअर केलेली { $activities } ॲक्टिव्हिटी अपडेट केली.
   *[other] { $sharer } ने तुमच्यासोबत शेअर केलेल्या { $activities } ॲक्टिव्हिटी अपडेट केल्या.
    }

journal.cli.social.resolve.done = { $account } म्हणजे { $did }, होस्ट केलेले स्थान: { $host }.

journal.cli.social.share.done = "{ $title }" शेअर केले. हा स्पेसचा पत्ता तुम्ही ज्यांच्यासोबत शेअर केले त्यांना पाठवा, जेणेकरून त्यांची जर्नल ती फॉलो करू शकतील:{ $line_break }{ $space }

journal.cli.social.signed.out = तुम्ही साइन इन केलेले नाही. { $sign_in } ने सुरुवात करा

journal.cli.social.signin.declined = साइन इन नाकारले, त्यामुळे काहीही बदलले नाही.

journal.cli.social.signin.done = { $account } म्हणून साइन इन झाले.

journal.cli.social.signin.expired = साइन इन वेळेत पूर्ण झाले नाही. सुरुवातीपासून सुरू करण्यासाठी कमांड पुन्हा चालवा.

journal.cli.social.signin.open = साइन इन करण्यासाठी तुमच्या ब्राउझरमध्ये हा पत्ता उघडा:{ $line_break }{ $address }

journal.cli.social.status.account = { $host } वर { $account } म्हणून साइन इन झाले आहे.

journal.cli.social.status.memories = { $memory_quantity ->
    [one] तुमच्यासोबत शेअर केलेली { $memories } ॲक्टिव्हिटी ठेवली आहे.
   *[other] तुमच्यासोबत शेअर केलेल्या { $memories } ॲक्टिव्हिटी ठेवल्या आहेत.
    }

journal.cli.social.status.shares = { $share_quantity ->
    [one] { $shares } ॲक्टिव्हिटी शेअर केली आहे.
   *[other] { $shares } ॲक्टिव्हिटी शेअर केल्या आहेत.
    }

journal.cli.social.status.spaces = { $space_quantity ->
    [one] { $spaces } स्पेस फॉलो करत आहे.
   *[other] { $spaces } स्पेस फॉलो करत आहे.
    }

journal.cli.social.sync.current = प्रत्येक शेअर केलेली ॲक्टिव्हिटी अद्ययावत आहे.

journal.cli.social.sync.removed = { $activity_quantity ->
    [one] तुमच्या जर्नलमध्ये आता नसलेली { $activities } शेअर केलेली ॲक्टिव्हिटी काढून टाकली.
   *[other] तुमच्या जर्नलमध्ये आता नसलेल्या { $activities } शेअर केलेल्या ॲक्टिव्हिटी काढून टाकल्या.
    }

journal.cli.social.sync.updated = { $activity_quantity ->
    [one] { $activities } शेअर केलेली ॲक्टिव्हिटी अपडेट केली.
   *[other] { $activities } शेअर केलेल्या ॲक्टिव्हिटी अपडेट केल्या.
    }

journal.cli.social.unshare.done = ती ॲक्टिव्हिटी शेअर करणे थांबवले, आणि ती ज्या प्रत्येक स्पेसमध्ये तुम्ही शेअर केली होती तेथून काढून टाकली आहे.

journal.cli.social.unshare.unknown = ती ॲक्टिव्हिटी शेअर केलेली नाही.

journal.cli.social.usage = वापर: { $syntax }{ $line_break }{ $line_break }तुमच्या स्वतःच्या Atmosphere खात्यावरील स्पेसवरून तुमच्या जर्नलमधील ॲक्टिव्हिटी तुम्ही निवडलेल्या लोकांसोबत शेअर करा, आणि इतर लोक तुमच्यासोबत शेअर करतात त्या स्पेस फॉलो करा. तुमचे जर्नल त्यांनी शेअर केलेल्या गोष्टी तुमच्या स्वतःच्या आठवणींपासून वेगळ्या ठेवते.

journal.cli.stats.arguments = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: अज्ञात आर्ग्युमेंट: { $argument }

journal.cli.stats.cause.facet = पैलू स्टोअर त्रुटी: { $detail }

journal.cli.stats.cause.invalid.day = अवैध दिवस { $day }; अपेक्षित { $date_format } कॅलेंडर तारीख

journal.cli.stats.cause.io = { $path } वापरता आले नाही: { $detail }

journal.cli.stats.cause.path = जर्नल पाथ त्रुटी: { $detail }

journal.cli.stats.cause.read = जर्नल वाचण्याची त्रुटी: { $detail }

journal.cli.stats.cause.schema = आकडेवारी प्रमाणीकरण अयशस्वी: { $schema } हे { $actual } आहे, अपेक्षित { $expected }

journal.cli.stats.cause.timestamp = आकडेवारी प्रमाणीकरण अयशस्वी: { $timestamp } रिकामे नसावे

journal.cli.stats.cause.validation = आकडेवारी प्रमाणीकरण अयशस्वी: { $detail }

journal.cli.stats.cause.write = जर्नलच्या अर्धवट न राहणाऱ्या लेखनाची त्रुटी: { $detail }

journal.cli.stats.configuration = जर्नलचे दैनंदिन कॉन्फिगरेशन लोड करताना त्रुटी: { $error }

journal.cli.stats.day.cache = { $day } साठी दिवस कॅशे सेव्ह करणे अयशस्वी: { $error }

journal.cli.stats.enumerate = जर्नलचे दिवस मोजताना त्रुटी: { $error }

journal.cli.stats.help = वापर: { $syntax }{ $line_break }{ $line_break }{ $brand } जर्नल स्कॅन करा आणि आकडेवारी तयार करा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $indent_2 }{ $no_cache_option }{ $gap_5 }दिवसनिहाय कॅशे बंद करा (सर्व दिवस पुन्हा स्कॅन करा){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }सविस्तर आउटपुट चालू करा{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }डीबग लॉगिंग चालू करा

journal.cli.stats.overrides = आकडेवारी प्रमाणीकरण अयशस्वी: { $path } मधून प्रोसेसिंग मॉड्यूल ओव्हरराइड वाचता आले नाहीत

journal.cli.stats.publication.durable = जागी ठेवले; टिकून राहण्याबाबत खात्री नाही: { $source }

journal.cli.stats.publication.observed = जागी ठेवले; पडताळणीबाबत खात्री नाही: { $source }

journal.cli.stats.roots = journal-stats अयशस्वी: { $error }

journal.cli.stats.saved = आकडेवारी { $path } येथे सेव्ह केली

journal.cli.stats.tokens.directory = टोकन डिरेक्टरी वाचता आली नाही: { $path }

journal.cli.stats.tokens.json = { $path } मध्ये अवैध टोकन { $json_format }: { $error }

journal.cli.stats.tokens.load = { $path } साठी टोकन कॅशे लोड करणे अयशस्वी: { $error }

journal.cli.stats.tokens.read = { $path } साठी टोकन वाचता आले नाही: { $error }

journal.cli.stats.tokens.save = { $path } साठी टोकन कॅशे सेव्ह करणे अयशस्वी: { $error }

journal.cli.stats.validate = { $filename } प्रमाणित करताना त्रुटी: { $error }

journal.cli.stats.write = { $filename } लिहिताना त्रुटी: { $error }

journal.cli.stats.written = { $days ->
    [one] { $days } दिवसाची आकडेवारी { $path } येथे लिहिली
   *[other] { $days } दिवसांची आकडेवारी { $path } येथे लिहिली
    }

journal.cli.transcribe.audio.directory = ऑडिओ फाइल एका भाग डिरेक्टरीमध्ये ({ $pattern }) असायला हवी, पण वरची डिरेक्टरी आहे: { $parent }

journal.cli.transcribe.audio.format = सपोर्ट नसलेले ऑडिओ स्वरूप: { $extension }. सपोर्ट असलेली स्वरूपे: { $formats }

journal.cli.transcribe.audio.missing = ऑडिओ फाइल सापडली नाही.{ $line_break }  पूर्ण पाथ प्रयत्न:    { $absolute }{ $line_break }  जर्नल-सापेक्ष प्रयत्न: { $relative }

journal.cli.transcribe.backend.choice = आर्ग्युमेंट { $backend_flag }: अवैध निवड: '{ $backend }' ({ $choices } मधून निवडा)

journal.cli.transcribe.backend.duplicate = आर्ग्युमेंट { $backend_flag }: फक्त एकदाच देता येते

journal.cli.transcribe.batch.day = { $count ->
    [one] { $verb }: { $count } दिवस वाचता आला नाही
   *[other] { $verb }: { $count } दिवस वाचता आले नाहीत
    }

journal.cli.transcribe.batch.day.record = { $verb }: { $count } दिवस वाचता आले नाहीत

journal.cli.transcribe.batch.failed = ट्रान्सक्रिप्शन: { $failed } अयशस्वी

journal.cli.transcribe.claim.input.cancelled = प्रोसेसिंग इनपुट पडताळणी रद्द केली

journal.cli.transcribe.claim.input.changed.commit = जागी ठेवण्यापूर्वी प्रोसेसिंग इनपुट बदलले

journal.cli.transcribe.claim.input.changed.open = उघडताना प्रोसेसिंग इनपुट बदलले

journal.cli.transcribe.claim.input.changed.read = वाचताना प्रोसेसिंग इनपुट बदलले

journal.cli.transcribe.claim.input.no.attempt = इनपुटला कोणताही आउटपुट प्रयत्न नाही

journal.cli.transcribe.claim.input.not.file = प्रोसेसिंग इनपुट ही साधी फाइल नाही

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] स्थिर लॉक ही साधी फाइल असायला हवी, पण ती एक डिरेक्टरी आहे: { $path }
    [symlink] स्थिर लॉक ही साधी फाइल असायला हवी, पण ती एक सिम्बॉलिक लिंक आहे: { $path }
    [fifo] स्थिर लॉक ही साधी फाइल असायला हवी, पण ती एक नेम्ड पाइप आहे: { $path }
    [socket] स्थिर लॉक ही साधी फाइल असायला हवी, पण ते एक सॉकेट आहे: { $path }
    [reparse_point] स्थिर लॉक ही साधी फाइल असायला हवी, पण तो एक रीपार्स पॉइंट आहे: { $path }
   *[other] स्थिर लॉक ही साधी फाइल नाही: { $path }
    }

journal.cli.transcribe.claim.lock.invalid = अवैध स्थिर लॉक नोंद { $name }

journal.cli.transcribe.claim.lock.missing = स्थिर लॉकची वरची डिरेक्टरी नाही: { $path }

journal.cli.transcribe.claim.lock.mode = स्थिर लॉकचा मोड { $mode } आहे, अपेक्षित 600: { $path }

journal.cli.transcribe.claim.lock.namespace = मिळवताना स्थिर लॉकची नोंद बदलली: { $path }

journal.cli.transcribe.claim.lock.parent.changed = मिळवताना स्थिर लॉकची वरची डिरेक्टरी बदलली: { $path }

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] स्थिर लॉकची वरची डिरेक्टरी ही डिरेक्टरी असायला हवी, पण ती एक साधी फाइल आहे: { $path }
    [symlink] स्थिर लॉकची वरची डिरेक्टरी ही डिरेक्टरी असायला हवी, पण ती एक सिम्बॉलिक लिंक आहे: { $path }
    [fifo] स्थिर लॉकची वरची डिरेक्टरी ही डिरेक्टरी असायला हवी, पण ती एक नेम्ड पाइप आहे: { $path }
    [socket] स्थिर लॉकची वरची डिरेक्टरी ही डिरेक्टरी असायला हवी, पण ते एक सॉकेट आहे: { $path }
    [reparse_point] स्थिर लॉकची वरची डिरेक्टरी ही डिरेक्टरी असायला हवी, पण तो एक रीपार्स पॉइंट आहे: { $path }
   *[other] स्थिर लॉकची वरची डिरेक्टरी ही डिरेक्टरी नाही: { $path }
    }

journal.cli.transcribe.claim.parent.missing = वरची डिरेक्टरी नाही

journal.cli.transcribe.claim.root.absent = जर्नलचे रूट अस्तित्वात नाही

journal.cli.transcribe.claim.root.absolute = जर्नलचे रूट पूर्ण पाथ असायला हवे

journal.cli.transcribe.claim.root.ancestor = अधिकृत जर्नलच्या रूटची एक वरची डिरेक्टरी UTF-8 नाही

journal.cli.transcribe.claim.root.canonical.absolute = अधिकृत जर्नलचे रूट पूर्ण पाथ नाही

journal.cli.transcribe.claim.root.changed = मिळवताना जर्नल स्रोत बदलला

journal.cli.transcribe.claim.root.component = अधिकृत जर्नलच्या रूटला अंतिम भाग नाही

journal.cli.transcribe.claim.root.directory = जर्नलचे रूट ही डिरेक्टरी नाही

journal.cli.transcribe.claim.root.invalid = अवैध जर्नलचे रूट { $path }: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = सपोर्ट नसलेले जर्नलचे रूट { $path }: { $detail }

journal.cli.transcribe.claim.segment.not.covered = या आउटपुट प्रयत्नांमध्ये हा भाग समाविष्ट नाही

journal.cli.transcribe.claim.target.name = लॉकच्या लक्ष्याचे नाव नाही

journal.cli.transcribe.config.backend = जर्नल कॉन्फिगरेशनमध्ये अवैध { $key }; यापैकी एक निवडा: { $backends }

journal.cli.transcribe.error.asset.absent = रिकामी नसलेली मॉडेल फाइल { $asset } सापडली नाही; येथे शोधले: { $paths }

journal.cli.transcribe.error.asset.digest = { $path } येथील मॉडेल फाइल { $asset } चा { $code_sha256 } { $actual } आहे, अपेक्षित { $expected }

journal.cli.transcribe.error.asset.executable = सध्याची एक्झिक्युटेबल फाइल शोधता आली नाही: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } ही रिकामी नसलेली मॉडेल फाइल { $asset } देत नाही

journal.cli.transcribe.error.audio.budget = { $path } साठी डीकोड केलेल्या नमुन्यांची मर्यादा { $limit } ओलांडली

journal.cli.transcribe.error.audio.corrupt = खराब झालेले ऑडिओ इनपुट { $path }: { $detail }

journal.cli.transcribe.error.audio.empty = ऑडिओ इनपुट रिकामे आहे: { $path }

journal.cli.transcribe.error.audio.ffmpeg = { $path } साठी { $code_ffmpeg } त्रुटी: { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
    [one] { $flushed ->
        [one] { $path } साठी { $iterations } फेरीनंतर रीसँपलर फ्लश स्थिर झाले नाही ({ $flushed } नमुना फ्लश झाला; { $remaining } अजून उशिरा आहेत)
       *[other] { $path } साठी { $iterations } फेरीनंतर रीसँपलर फ्लश स्थिर झाले नाही ({ $flushed } नमुने फ्लश झाले; { $remaining } अजून उशिरा आहेत)
        }
   *[other] { $flushed ->
        [one] { $path } साठी { $iterations } फेऱ्यांनंतर रीसँपलर फ्लश स्थिर झाले नाही ({ $flushed } नमुना फ्लश झाला; { $remaining } अजून उशिरा आहेत)
       *[other] { $path } साठी { $iterations } फेऱ्यांनंतर रीसँपलर फ्लश स्थिर झाले नाही ({ $flushed } नमुने फ्लश झाले; { $remaining } अजून उशिरा आहेत)
        }
    }

journal.cli.transcribe.error.audio.io = { $path } साठी { $code_i_o } त्रुटी: { $error }

journal.cli.transcribe.error.audio.sample.rate = अवैध { $code_wav } सँपल दर: { $rate }

journal.cli.transcribe.error.audio.samples = { $path } मधून कोणतेही ऑडिओ नमुने डीकोड झाले नाहीत

journal.cli.transcribe.error.audio.sidecar.create = { $code_f32le } सोबतची फाइल { $path } तयार करता येत नाही: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = { $code_f32le } सोबतची फाइल { $path } सिंक करता येत नाही: { $error }

journal.cli.transcribe.error.audio.sidecar.write = { $code_f32le } सोबतची फाइल { $path } लिहिता येत नाही: { $error }

journal.cli.transcribe.error.audio.stream = { $path } मध्ये ऑडिओ स्ट्रीम नाही

journal.cli.transcribe.error.audio.wav.size = { $samples ->
    [one] WAV डेटा { $riff_u32 } फील्डसाठी खूप मोठा आहे: { $samples } नमुना
   *[other] WAV डेटा { $riff_u32 } फील्डसाठी खूप मोठा आहे: { $samples } नमुने
    }

journal.cli.transcribe.error.backend.memory = कोणतेही योग्य { $code_stt } बॅकएंड नाही (उपलब्ध मेमरी: { $available }, लोकल किमान मर्यादा: { $floor })

journal.cli.transcribe.error.backend.platform = या होस्ट प्लॅटफॉर्मवर { $code_stt } बॅकएंड उपलब्ध नाही: { $backend }

journal.cli.transcribe.error.cancelled = जागी ठेवण्यापूर्वी अंतर्भूत ट्रान्सक्रिप्शन रद्द केले

journal.cli.transcribe.error.claim = { $path } साठी ट्रान्सक्रिप्शनची मालकी मिळवता आली नाही: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = गोपनीय ऑडिओ हाताळणी बंद आहे

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = गोपनीय प्रोसेसिंगचा पर्याय { $code_stt } बॅकएंड { $backend } अडवतो; मूळ ऑडिओ लोकलच राहिला पाहिजे

journal.cli.transcribe.error.confidential.failure = गोपनीय ट्रान्सक्रिप्शन { $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = होस्ट केलेल्या { $code_stt } ने { $code_http } { $status } दिले

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = होस्ट केलेल्या { $code_stt } ने { $code_http } 401 दिले

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = गोपनीय स्वीकारण्याच्या तपासणीची चाचणी अयशस्वी झाली

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = गोपनीय ॲटेस्टेशन चॅनल तयार नाही

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = गोपनीय एंडपॉइंटकडे क्रेडेंशियल नाही

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = गोपनीय प्रोसेसिंगच्या पर्यायाला गोपनीय { $code_byo } एंडपॉइंट नाही

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = गोपनीय प्रोसेसिंगचा पर्याय आता सुरू नाही

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = शब्दाची नोंद रिकामी होती

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = शब्दाच्या नोंदीत एक आवश्यक की गहाळ होती

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = शब्दाच्या नोंदीत `end` नव्हते

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = शब्दाच्या नोंदीत `start` नव्हते

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = शब्दाच्या नोंदीत `word` नव्हते

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = शब्दाची नोंद ऑब्जेक्ट नव्हती

journal.cli.transcribe.error.confidential.word.contract = होस्ट केलेल्या { $code_stt } प्रतिसादाने सविस्तर { $code_json } करार मोडला: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = प्रतिसादात words ॲरे नव्हता

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = प्रतिसादात मजकूर होता, पण शब्दांच्या वेळा नव्हत्या

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = प्रतिसाद ऑब्जेक्ट नव्हता

journal.cli.transcribe.error.confidential.word.response.was.not.json = प्रतिसाद { $code_json } नव्हता

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = शब्द `{ $key }` ही मर्यादित संख्या नव्हती (आढळले { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = हेल्पर { $code_json } ऑब्जेक्ट नव्हते

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = हेल्पर प्रतिसादात अवैध { $key } आहे

journal.cli.transcribe.error.coreml.helper.response.missing.key = हेल्पर प्रतिसादात { $key } नाही

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = हेल्पर प्रतिसादात { $code_token_timings } नाही

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = हेल्परने टोकन वेळांशिवाय ट्रान्सक्रिप्ट मजकूर दिला

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = हेल्परच्या टोकन वेळांमधून कोणतेही शब्द तयार झाले नाहीत

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = हेल्पर आवृत्ती { $code_json } ऑब्जेक्ट नव्हते

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = हेल्पर आवृत्ती प्रतिसादात { $field } नाही

journal.cli.transcribe.error.coreml.missing.stderr.pipe = { $code_stderr } पाइप नाही

journal.cli.transcribe.error.coreml.missing.stdout.pipe = { $code_stdout } पाइप नाही

journal.cli.transcribe.error.coreml.name.reader.panicked = { $name } वाचक panic झाला

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = { $code_parakeet } { $code_coreml } मॉडेल अजून इंस्टॉल झालेले नाही: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = { $code_parakeet } हेल्पर { $status } स्थितीसह बंद झाला

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = { $code_parakeet } हेल्पर नाही: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = { $code_parakeet } हेल्पर ही फाइल नाही: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = { $code_parakeet } हेल्पर एक्झिक्युटेबल नाही: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = { $code_parakeet } हेल्परचा टाइमआउट झाला

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = { $code_parakeet } हेल्परचा { $seconds } सेकंदांनंतर टाइमआउट झाला

journal.cli.transcribe.error.coreml.publication.busy = { $code_parakeet } { $code_coreml } जागी ठेवण्याचे लॉक व्यस्त आहे

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = टोकन वेळ ऑब्जेक्ट असायला हवी

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = डिव्हाइस यापैकी एक असायला हवे: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } ला फक्त linux आणि windows वर सपोर्ट आहे

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = { $code_parakeet } हेल्पर अजून तयार नाही.

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = प्रतिसादात मजकूर आहे, पण शब्दांच्या वेळा नाहीत

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = शब्दाच्या वेळेत अवैध संख्यात्मक मूल्य आहे

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = शब्दाच्या वेळेचा मजकूर रिकामा होता

journal.cli.transcribe.error.input.inspect = इनपुट { $path } तपासता आले नाही: { $detail }

journal.cli.transcribe.error.orphan = नोंद नसलेली { $code_npz } फाइल { $path } काढता आली नाही: { $detail }

journal.cli.transcribe.error.payload.parent = ट्रान्सक्रिप्ट लक्ष्याला वरची डिरेक्टरी नाही

journal.cli.transcribe.error.process.admission = होस्ट केलेले लाँच स्वीकारण्याची तपासणी अयशस्वी: { $reason }

journal.cli.transcribe.error.process.capability = होस्ट क्षमता उपलब्ध नाही: { $needed }

journal.cli.transcribe.error.process.command = रिकामी कमांड सुरू करता येत नाही

journal.cli.transcribe.error.process.confirm = pid { $pid } सुरू केल्यानंतरची पुष्टी अयशस्वी: { $error }

journal.cli.transcribe.error.process.explicit = हा अधिकार स्पष्टपणे मालकीरहित नाही

journal.cli.transcribe.error.process.identity = सुरू केलेल्या pid { $pid } साठी तयार झाल्याच्या वेळची ओळख घेता आली नाही

journal.cli.transcribe.error.process.log = कामकाजाचा लॉग तयार करता आला नाही: { $error }

journal.cli.transcribe.error.process.output = चाइल्ड आउटपुट उपलब्ध नाही

journal.cli.transcribe.error.process.spawn = चाइल्ड सुरू करता आले नाही: { $error }

journal.cli.transcribe.error.process.terminate = चाइल्ड थांबवता आले नाही: { $error }

journal.cli.transcribe.error.process.unowned.reason = { $code_explicitlyunowned } कारण रिकामे नसावे

journal.cli.transcribe.error.speaker.analysis = वक्ता तपासणी अयशस्वी: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = पूर्ण ट्रान्सक्रिप्ट विधानात वैध { $field } नाही

journal.cli.transcribe.error.terminal.payload = टर्मिनल पेलोड तयार करता आला नाही: { $detail }

journal.cli.transcribe.error.terminal.payload.path = टर्मिनल पेलोड { $path } तयार करता किंवा काढता आला नाही: { $detail }

journal.cli.transcribe.error.terminal.request = अंतिम ट्रान्सक्रिप्टच्या लेखनाची विनंती सीरियलाइज करता आली नाही: { $detail }

journal.cli.transcribe.error.transcript.payload = ट्रान्सक्रिप्ट पेलोड तयार करता आला नाही: { $detail }

journal.cli.transcribe.error.transcript.payload.path = ट्रान्सक्रिप्ट पेलोड { $path } तयार करता किंवा काढता आला नाही: { $detail }

journal.cli.transcribe.error.transcript.request = ट्रान्सक्रिप्ट लिहिणाऱ्या प्रोसेसची विनंती सीरियलाइज करता आली नाही: { $detail }

journal.cli.transcribe.error.vad.contract.exit = { $code_vad } हेल्पर इंटरफेस करार त्रुटी (एक्झिट { $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = { $code_vad } हेल्पर इंटरफेस करार त्रुटी (एक्झिट { $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = { $code_vad } हेल्पर इंटरफेस करार त्रुटी (एक्झिट कोड नाही): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = { $code_vad } हेल्पर इंटरफेस करार त्रुटी (एक्झिट कोड नाही): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = { $code_vad } इनपुट डिरेक्टरी तयार करता आली नाही: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = { $code_vad } इनपुट डिरेक्टरी काढता आली नाही: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = { $code_vad } इनपुट डिरेक्टरी काढता आली नाही: इनपुट अजून वापरात आहे

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = { $code_vad } विनंती पाठवता आली नाही: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = { $code_vad } विनंती सीरियलाइज करता आली नाही: { $error }

journal.cli.transcribe.error.vad.error.empty = { $code_vad } त्रुटी प्रतिसाद रिकामा होता

journal.cli.transcribe.error.vad.error.many = { $code_vad } त्रुटी प्रतिसादात एकापेक्षा जास्त ओळी होत्या

journal.cli.transcribe.error.vad.error.utf8 = { $code_vad } त्रुटी प्रतिसाद { $code_utf_8 } नव्हता: { $error }

journal.cli.transcribe.error.vad.helper = { $code_vad } हेल्पर { $reason } (एक्झिट { $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = { $code_vad } हेल्पर { $path } सुरू करता आला नाही: { $detail }

journal.cli.transcribe.error.vad.response.empty = { $code_vad } प्रतिसाद रिकामा होता

journal.cli.transcribe.error.vad.response.many = { $code_vad } प्रतिसादात एकापेक्षा जास्त ओळी होत्या

journal.cli.transcribe.error.vad.response.utf8 = { $code_vad } प्रतिसाद { $code_utf_8 } नव्हता: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = { $code_vad } त्रुटी प्रतिसादात स्कीमा, कारण किंवा तपशील नाही

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = { $code_vad } त्रुटी प्रतिसाद ऑब्जेक्ट असायला हवा

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = { $code_vad } त्रुटी प्रतिसादाने त्याची स्कीमा मोडली

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = { $code_vad } त्रुटी प्रतिसाद { $code_json } नव्हता: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = { $code_vad } हेल्पर { $code_stdin } उपलब्ध नव्हते

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = { $code_vad } हेल्पर एक्झिट कोडशिवाय बंद झाला

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = { $code_vad } प्रतिसादाची स्कीमा अज्ञात आहे

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = { $code_vad } प्रतिसादात बूलियन { $code_has_speech } नाही

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = { $code_vad } प्रतिसादात रिकामे नसलेले { $field } नाही

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = { $code_vad } प्रतिसादात ऋण नसलेले मर्यादित { $field } नाही

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = { $code_vad } प्रतिसादात speech ॲरे नाही

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = { $code_vad } प्रतिसाद ऑब्जेक्ट असायला हवा

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = { $code_vad } प्रतिसाद { $code_json } नव्हता: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = { $code_vad } बोलण्याची नोंद सुरू होण्यापूर्वी संपते

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = { $code_vad } बोलण्याच्या नोंदीत वैध { $field } नमुना निर्देशांक नाही

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = { $code_vad } बोलण्याची नोंद ऑब्जेक्ट असायला हवी

journal.cli.transcribe.error.vad.wait.failed = { $code_vad } हेल्परची वाट पाहता आली नाही: { $detail }

journal.cli.transcribe.error.vad.write = { $code_vad } इनपुट लिहिता आले नाही: { $detail }

journal.cli.transcribe.error.voice.wait = फक्त आवाजाचे ट्रान्सक्रिप्शन प्रतीक्षेत आहे: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = मर्यादित हेल्परची स्वीकारण्याची तपासणी अंतिम मुदतीपूर्वी पूर्ण झाली नाही

journal.cli.transcribe.error.windows.blocked = { $detail }; आधीच्या हेल्परची साफसफाई स्वीकारण्याची तपासणी अडवते: { $blockers }

journal.cli.transcribe.error.windows.cancelled = मर्यादित हेल्पर रद्द केला

journal.cli.transcribe.error.windows.cleanup = { $detail }; परत येताना साफसफाई अपूर्ण होती: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }; परत येताना साफसफाई अपूर्ण होती: { $cleanup }; आधीच्या हेल्परची साफसफाई स्वीकारण्याची तपासणी अडवते: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = मर्यादित हेल्परच्या साफसफाईच्या स्वीकारण्याच्या तपासणीसाठी स्पर्धा सुरू आहे

journal.cli.transcribe.error.windows.cleanup.pending = आधीच्या मर्यादित हेल्परची साफसफाई स्वीकारण्याची तपासणी अडवते

journal.cli.transcribe.error.windows.current.directory.not.directory = मर्यादित हेल्परची सध्याची डिरेक्टरी डिरेक्टरी नाही

journal.cli.transcribe.error.windows.current.directory.outside.package = मर्यादित हेल्परची सध्याची डिरेक्टरी पॅकेज रूटच्या बाहेर आहे

journal.cli.transcribe.error.windows.current.directory.unavailable = मर्यादित हेल्परची सध्याची डिरेक्टरी अधिकृत स्वरूपात आणता आली नाही

journal.cli.transcribe.error.windows.deadline.exceeded = मर्यादित हेल्पर अंतिम मुदतीपूर्वी पूर्ण झाला नाही

journal.cli.transcribe.error.windows.executable.not.file = मर्यादित हेल्पर एक्झिक्युटेबल फाइल साधी फाइल नाही

journal.cli.transcribe.error.windows.executable.outside.package = मर्यादित हेल्पर एक्झिक्युटेबल फाइल पॅकेज रूटच्या बाहेर आहे

journal.cli.transcribe.error.windows.executable.unavailable = मर्यादित हेल्पर एक्झिक्युटेबल फाइल अधिकृत स्वरूपात आणता आली नाही

journal.cli.transcribe.error.windows.input.limit.exceeded = मर्यादित हेल्पर इनपुटने घोषित बाइट मर्यादा ओलांडली

journal.cli.transcribe.error.windows.input.write.failed = मर्यादित हेल्पर इनपुट लिहिणारी प्रोसेस अयशस्वी झाली

journal.cli.transcribe.error.windows.io.worker.start.failed = मर्यादित हेल्पर { $stream } { $code_i_o } वर्कर सुरू होऊ शकला नाही

journal.cli.transcribe.error.windows.job.not.quiescent = मर्यादित हेल्पर पूर्ण झाल्याने Job शांत झाल्याची खात्री झाली नाही

journal.cli.transcribe.error.windows.launch.failed = मालकी असलेली चाइल्ड ओळख मिळण्यापूर्वीच मर्यादित हेल्पर अयशस्वी झाला

journal.cli.transcribe.error.windows.launch.finalization.failed = नेटिव्ह सुरू होण्याचा अंतिम टप्पा अयशस्वी: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = मर्यादित हेल्पर वातावरणात रिकामे नसलेले { $code_systemroot } असायला हवे

journal.cli.transcribe.error.windows.output.limit.exceeded = मर्यादित हेल्पर { $stream } आउटपुटने घोषित बाइट मर्यादा ओलांडली

journal.cli.transcribe.error.windows.output.read.failed = मर्यादित हेल्पर { $stream } आउटपुट वाचक अयशस्वी झाला

journal.cli.transcribe.error.windows.package.root.unavailable = मर्यादित हेल्पर पॅकेज रूट अधिकृत स्वरूपात आणता आले नाही

journal.cli.transcribe.error.windows.path.environment.refused = मर्यादित हेल्पर वातावरणात { $code_path } नसावे

journal.cli.transcribe.error.windows.path.not.representable = मर्यादित हेल्पर पाथ व्यवस्थापित Windows कमांड सीमेत दर्शवता येत नाही

journal.cli.transcribe.error.windows.process.observation.failed = मर्यादित हेल्पर प्रोसेस स्थिती पाहता आली नाही

journal.cli.transcribe.error.windows.zero.limit = मर्यादित हेल्पर { $stream } बाइट मर्यादा शून्यापेक्षा वेगळी असायला हवी

journal.cli.transcribe.error.windows.zero.timeout = मर्यादित हेल्पर टाइमआउट शून्यापेक्षा वेगळा असायला हवा

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } एका दिवसाच्या बाहेर आहे

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } आकाराशी जुळत नाही

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } खूप मोठे आहे

journal.cli.transcribe.error.writer.cancelled = स्वीकारण्याच्या तपासणीपूर्वी ट्रान्सक्रिप्ट जागी ठेवणे रद्द केले

journal.cli.transcribe.error.writer.destination = लक्ष्य आधीच अस्तित्वात आहे: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } हे { $code_float32_le } असायला हवे

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = duration आणि noisy एकत्रच द्यायला हवेत

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = { $code_durations_s } संख्या आकाराशी जुळत नाही

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } ही मर्यादित { $code_f32 } मूल्ये असायला हवीत

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = एन्कोडर रिकामा नसावा

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } हे बूलियन असणे आवश्यक आहे

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } मर्यादित संख्या असायला हवी

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } ही स्ट्रिंग असणे आवश्यक आहे

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } ॲरे असायला हवा

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } पूर्णांक असायला हवा

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } चिन्हरहित पूर्णांक असायला हवा

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = हेडर संख्या मर्यादित असायला हव्यात

journal.cli.transcribe.error.writer.id.range = ID हा { $code_1_i32_max } मध्ये असायला हवा

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = अवैध { $code_f32 } पेलोड तुकडा

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } आणि { $code_npz_path } ही एकच मूळ नाव असणाऱ्या शेजारच्या फाइल असायला हव्यात

journal.cli.transcribe.error.writer.missing.required.field.key = आवश्यक फील्ड { $key } नाही

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_rms } असल्यावर { $code_noisy_s } आवश्यक आहे

journal.cli.transcribe.error.writer.npz.cancelled = रद्द केले

journal.cli.transcribe.error.writer.npz.count = { $code_npz } मध्ये अनपेक्षित फाइल संख्या आहे

journal.cli.transcribe.error.writer.npz.members = { $code_npz } मधील फाइल ट्रान्सक्रिप्ट सोबतच्या फाइलच्या कराराशी जुळत नाहीत

journal.cli.transcribe.error.writer.npz.missing = { $code_npz } मधील { $name } फाइल नाही

journal.cli.transcribe.error.writer.npz.parent = npz लक्ष्याला वरची डिरेक्टरी नाही

journal.cli.transcribe.error.writer.npz.readback = { $code_npz } मधील { $name } फाइल परत वाचताना जुळली नाही

journal.cli.transcribe.error.writer.output.path.has.no.parent = आउटपुट पाथला वरची डिरेक्टरी नाही

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = आउटपुट पाथ रिकामे नसावेत

journal.cli.transcribe.error.writer.payload.finite = एम्बेडिंग पेलोड ओळ { $row }, स्तंभ { $column } येथे मर्यादित नाही

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } हे { $code_raw_f32le_row_major_v1 } असायला हवे

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = पेलोड आकार { $code_byte_count } शी जुळत नाही

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = आधीचा jsonl स्नॅपशॉट नाही

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = आधीचा npz स्नॅपशॉट नाही

journal.cli.transcribe.error.writer.prior.restore.refused = आधीचे रिस्टोअर नाकारले

journal.cli.transcribe.error.writer.private.stage.is.missing = अंतर्गत तयारीची जागा नाही

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = अंतर्गत ट्रान्सक्रिप्ट कॉपी तयार ठेवलेल्या फाइलशी जुळली नाही

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = अंतर्गत ट्रान्सक्रिप्ट jsonl नाही

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = गोलाकार केलेली हेडर संख्या { $code_json } मध्ये दर्शवता येत नाही

journal.cli.transcribe.error.writer.schema = अज्ञात स्कीमा: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } ऑब्जेक्ट असायला हवे

journal.cli.transcribe.error.writer.shape.byte.count.overflows = आकाराची बाइट संख्या ओव्हरफ्लो झाली

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = आकार { $code_row_count_256 } असायला हवा

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = आकाराची ओळ संख्या खूप मोठी आहे

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence } सोबत { $code_speaker_evidence_multi_fraction } आवश्यक आहे

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence } सोबत { $code_speaker_evidence_version } आवश्यक आहे

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker हे स्ट्रिंग, पूर्णांक, null किंवा नसलेले असायला हवे

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_loud_windows } धन असताना { $code_speech_loud_windows } आवश्यक आहे

journal.cli.transcribe.error.writer.stage.path.already.exists = तयारीचा पाथ आधीच अस्तित्वात आहे

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = तयारीचा पाथ ही सिम्बॉलिक लिंक आहे

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = तयारीचा पाथ ही अंतर्गत डिरेक्टरी नाही

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = जुनी झालेली npz फाइल काढण्यास नकार दिला

journal.cli.transcribe.error.writer.statement = विधान { $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = विधान { $index } हे { $id } ID ची पुनरावृत्ती करते

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = विधान ID हा ट्रान्सक्रिप्ट विधान ID नाही

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = विधान ID हा { $code_i32 } बाहेर आहे

journal.cli.transcribe.error.writer.statement.id.missing = विधान { $index } मध्ये ID नाही

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = { $code_statement_ids } संख्या आकाराशी जुळत नाही

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = विधान ID वेगळे असायला हवेत

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = विधानाचा मजकूर त्याच्या छाटलेल्या लांबीपूर्वीच संपला

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = विधानाचा मजकूर वैध { $code_utf_8 } नाही

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = मजकूर रिकामी नसलेली स्ट्रिंग असायला हवा

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } ऋण नसलेले असायला हवे

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } असल्यास ते true असायला हवे

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = अपेक्षित आवृत्ती { $expected }, मिळाली { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = { $field } नाही

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } मर्यादित असायला हवे

journal.cli.transcribe.error.writer.turn.invalid = अवैध { $code_speaker_turn_evidence }: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = श्रेणी { $index } { $code_end_s } { $end_s } ही { $code_audio_duration_s } { $audio_duration_s } पेक्षा जास्त आहे

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = श्रेणी { $index } मध्ये अनपेक्षित की आहेत

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = श्रेणी { $index } तंतोतंत डुप्लिकेट आहे

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = श्रेणी { $index } उलटी आहे: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = श्रेणी { $index } ऑब्जेक्ट असायला हवी

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = श्रेणी { $index } { $code_start_s } ऋण नसलेले असायला हवे

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = श्रेणी ॲरे असायला हवा

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = श्रेणी क्रमाने असायला हव्यात: श्रेणी { $index } चुकीच्या क्रमावर आहे

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = वक्त्यांच्या बोलण्याच्या वेळांच्या पुराव्यात अनपेक्षित की आहेत

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = वक्त्यांच्या बोलण्याच्या वेळांचा पुरावा ऑब्जेक्ट असायला हवा

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = आवृत्ती स्ट्रिंग असायला हवी

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = { $extra_at } येथील केंद्रीय अतिरिक्त फील्ड: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = { $central_header_start } येथील केंद्रीय हेडर: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = { $name_at } येथील केंद्रीय नाव: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = केंद्रीय नोंद आर्काइव्हच्या बाहेर जाते

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = { $central_header_start } येथे केंद्रीय स्वाक्षरी

journal.cli.transcribe.error.writer.zip.cp437.scalar = { $code_cp437 } स्केलर

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = फ्लॅग केलेले नाव { $code_utf_8 } नाही

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = { $header_start } येथील लोकल हेडर: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = { $header_start } येथे लोकल स्वाक्षरी

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = मूळ आणि उघड केंद्रीय संख्या जुळत नाहीत

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = मूळ केंद्रीय फाइल ZIP निर्देशिकेतून गहाळ झाली

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = पुन्हा आलेला उघड केंद्रीय निर्देशांक

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = युनिकोड पाथ अतिरिक्त फील्ड crc जुळला नाही

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = युनिकोड पाथ अतिरिक्त फील्ड { $code_utf_8 } नाही

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = युनिकोड पाथ अतिरिक्त फील्ड खूप लहान आहे

journal.cli.transcribe.error.writer.zip.unproved = zip फाइल { $index } चे नाव सिद्ध झाले नाही: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = zip आर्काइव्ह वाचता येत नाही: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = zip फाइलच्या नावाची टक्कर: { $name }

journal.cli.transcribe.feed.failure = { $path } साठी संभाव्य वक्त्यांची सूची भरता आली नाही: { $detail }

journal.cli.transcribe.feed.parse = ट्रान्सक्रिप्ट पार्स करता आले नाही: { $detail }

journal.cli.transcribe.feed.pool.lock = संभाव्य वक्त्यांची सूची लॉक करता आली नाही: { $detail }

journal.cli.transcribe.feed.pool.read = संभाव्य वक्त्यांची सूची वाचता आली नाही: { $detail }

journal.cli.transcribe.feed.pool.width = संभाव्य वक्त्यांच्या सूचीतील सेंट्रॉइडची रुंदी जुळत नाही

journal.cli.transcribe.feed.pool.write = संभाव्य वक्त्यांची सूची लिहिता आली नाही: { $detail }

journal.cli.transcribe.feed.read = ट्रान्सक्रिप्ट वाचता आले नाही: { $detail }

journal.cli.transcribe.feed.unreadable = पूर्ण झालेले ट्रान्सक्रिप्ट किंवा एम्बेडिंग वाचता आली नाहीत

journal.cli.transcribe.file.failed = { $file }: ट्रान्सक्रिप्शन अयशस्वी ({ $reason }); तपशील: { $output }

journal.cli.transcribe.help = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }बदलता येणारे { $stt } आणि नेटिव्ह वक्ता तपासणी वापरून ऑडिओ फाइल ट्रान्सक्राइब करा{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }  { $input }            जर्नल भाग डिरेक्टरीमधील ऑडिओ फाइलचा पाथ, उदा.{ $line_break }                        { $sample }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }जर्नलमधील सर्व प्रोसेस न झालेले ऑडिओ भाग{ $line_break }                        बॅच-ट्रान्सक्राइब करा{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }आधीच्या आउटपुटवर लिहून फाइल पुन्हा प्रोसेस करा{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        वापरायचे { $stt } बॅकएंड (कॉन्फिगरेशन आणि संसाधनांनुसार ठरणारे{ $line_break }                        आपोआप डीफॉल्ट, दोन्हींना ओव्हरराइड करते){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }सविस्तर आउटपुट चालू करा{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }डीबग लॉगिंग चालू करा

journal.cli.transcribe.installation.capability.mismatch = दिलेली इंस्टॉलेशन क्षमता सध्याच्या इंस्टॉलेशनशी जुळत नाही

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: सपोर्ट नसलेला प्लॅटफॉर्म

journal.cli.transcribe.installation.grant.kind = इंस्टॉलेशन ॲक्सेसचा अनपेक्षित प्रकार

journal.cli.transcribe.installation.grant.required = इंस्टॉलेशनचा प्रमाणित ॲक्सेस नाही किंवा डुप्लिकेट आहे

journal.cli.transcribe.installation.helper.parent = { $helper }: सध्याच्या एक्झिक्युटेबल फाइलची वरची डिरेक्टरी नाही

journal.cli.transcribe.installation.id.encoding = { $unicode } नसलेला इंस्टॉलेशन ID

journal.cli.transcribe.installation.lock.kind = इंस्टॉलेशन लॉक ही साधी फाइल नाही

journal.cli.transcribe.installation.metadata.malformed = इंस्टॉलेशनचा चुकीच्या स्वरूपातील मेटाडेटा

journal.cli.transcribe.installation.metadata.partial = इंस्टॉलेशनचा अपूर्ण मेटाडेटा

journal.cli.transcribe.installation.metadata.required = इंस्टॉलेशनचा मेटाडेटा नाही

journal.cli.transcribe.installation.metadata.unverified = इंस्टॉलेशनच्या मेटाडेटामध्ये सुरू करण्याची प्रमाणित क्षमता नाही

journal.cli.transcribe.installation.obsolete = इंस्टॉलेशन डिस्क्रिप्टरचा जुना { $windows } मार्कर

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = इंस्टॉलेशन लाँचचा मूळ स्रोत या रूटशी जुळत नाही

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = { $unicode } नसलेले इंस्टॉलेशन टोकन

journal.cli.transcribe.owner.running = तुमचे जर्नल सुरू आहे आणि ते स्वतःच रेकॉर्डिंग ट्रान्सक्राइब करते. त्याऐवजी '{ $import }' ने रेकॉर्डिंग आणा.

journal.cli.transcribe.owner.stopped = तुमचे जर्नल सुरू नाही. ते '{ $up }' ने सुरू करा, नंतर '{ $import }' ने रेकॉर्डिंग आणा; तुमचे जर्नल ते ट्रान्सक्राइब करेल.

journal.cli.transcribe.selection.conflict = { $all_flag } आणि { $input } एकत्र वापरता येत नाहीत

journal.cli.transcribe.selection.missing = { $input } किंवा { $all_flag } द्या

journal.cli.transcribe.sound.all.windows.failed = सर्व कालावधींसाठी ध्वनी टॅगिंग अयशस्वी: { $detail }

journal.cli.transcribe.sound.engine.absent = ced इंजिन इंस्टॉल केलेले नाही

journal.cli.transcribe.sound.failed = ध्वनी टॅगिंग अयशस्वी: { $error }

journal.cli.transcribe.sound.helper.executable = ced हेल्पर बायनरी एक्झिक्युटेबल नाही: { $path }

journal.cli.transcribe.sound.helper.exit.code = ced हेल्पर { $code } कोडसह बंद झाला: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = ced हेल्पर पूर्ण होण्यापूर्वी थांबवला गेला: { $stderr }

journal.cli.transcribe.sound.helper.io = ced हेल्पर I/O अयशस्वी: { $detail }

journal.cli.transcribe.sound.helper.large = ced प्रतिसादाने 64 MiB ओलांडले

journal.cli.transcribe.sound.helper.missing = ced हेल्पर बायनरी नाही: { $path }

journal.cli.transcribe.sound.helper.parent = सध्याच्या एक्झिक्युटेबल फाइलला वरची डिरेक्टरी नाही

journal.cli.transcribe.sound.helper.response = ced हेल्पर प्रतिसाद वैध JSON नव्हता: { $detail }

journal.cli.transcribe.sound.helper.spawn = ced हेल्पर सुरू करता आला नाही: { $detail }

journal.cli.transcribe.sound.helper.timeout.seconds = ced हेल्पर { $seconds } सेकंदांत बंद झाला नाही

journal.cli.transcribe.sound.helper.unresolved = ced हेल्पर सापडला नाही: { $detail }

journal.cli.transcribe.sound.helper.windows = CED साठी Windows होस्ट कॉलर आवश्यक आहे

journal.cli.transcribe.sound.package.platform = सपोर्ट नसलेले CED प्लॅटफॉर्म { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = Windows CED पॅकेज पडताळणीसाठी Windows रनटाइम आवश्यक आहे

journal.cli.transcribe.sound.prepare = ध्वनी टॅगिंग ऑडिओ तयार करू शकले नाही: { $error }

journal.cli.transcribe.sound.probe.helper.exit.code = ced चाचणी हेल्पर { $code } कोडसह बंद झाला: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = ced चाचणी हेल्पर पूर्ण होण्यापूर्वी थांबवला गेला: { $stderr }

journal.cli.transcribe.sound.probe.helper.unexpected = ced चाचणी हेल्परने अनपेक्षित प्रतिसाद दिला: { $response }

journal.cli.transcribe.sound.probe.unexpected = ced चाचणीने अनपेक्षित प्रतिसाद दिला: { $response }

journal.cli.transcribe.sound.schema = ध्वनी टॅगिंगने अनपेक्षित प्रतिसाद स्कीमा दिली

journal.cli.transcribe.sound.unsupported = ध्वनी टॅगर बंद आहे: { $os }/{ $arch } वर ced फाइलना सपोर्ट नाही

journal.cli.transcribe.sound.window.count = ध्वनी टॅगिंगने अनपेक्षित कालावधी संख्या दिली

journal.cli.transcribe.sound.window.ok = ध्वनी टॅगिंगने दिलेल्या कालावधीत { $field } फील्ड नाही

journal.cli.transcribe.sound.windows.launch = CED हेल्पर सुरू करणे अयशस्वी: { $error }

journal.cli.transcribe.sound.windows.library = CED विनंती लायब्ररी स्वाक्षरी केलेल्या पॅकेजशी जुळत नाही

journal.cli.transcribe.sound.windows.package.bin = सुरू असलेली एक्झिक्युटेबल फाइल पॅकेजच्या bin डिरेक्टरीमध्ये नाही

journal.cli.transcribe.sound.windows.package.member = स्वाक्षरी केलेला CED ॲप पेलोड { $member } ला नकार देतो: { $error }

journal.cli.transcribe.sound.windows.package.parent = सुरू असलेल्या एक्झिक्युटेबल फाइलची वरची डिरेक्टरी नाही

journal.cli.transcribe.sound.windows.package.root = पॅकेजच्या bin डिरेक्टरीला पॅकेज रूट नाही

journal.cli.transcribe.sound.windows.probe = CED हेल्परने अवैध चाचणी प्रतिसाद दिला

journal.cli.transcribe.sound.windows.root = { $variable } सेट केलेले नाही

journal.cli.transcribe.sound.windows.signed = Windows CED साठी स्वाक्षरी केलेला पॅकेज हेल्पर आणि त्याची घोषित कमांड आवश्यक आहे

journal.cli.transcribe.stage.confidential.cap = ऑडिओ { $seconds } सेकंदांचा आहे आणि त्यामुळे { $bytes } बाइट पाठवले जातील; गोपनीय STT जास्तीत जास्त { $limit } बाइट स्वीकारते

journal.cli.transcribe.stage.confidential.verification.clear = { $path } साठी गोपनीय ट्रान्सक्रिप्शन पडताळणी काढून टाकली नाही: { $error }

journal.cli.transcribe.stage.confidential.verification.record = { $path } साठी गोपनीय ट्रान्सक्रिप्शन पडताळणीची नोंद झाली नाही: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = ओळखण्याच्या फेरीत मसुदा स्पूल नाही

journal.cli.transcribe.stage.embedded.range.missing = एकत्र केलेली बोलण्याची श्रेणी नाही

journal.cli.transcribe.stage.embedded.scratch = अंतर्भूत तात्पुरती जागा तयार करता आली नाही: { $error }

journal.cli.transcribe.stage.output.parent = ट्रान्सक्रिप्ट पाथला वरची डिरेक्टरी नाही

journal.cli.transcribe.stage.owner.deleted.unrecorded = फक्त आवाजाची मूळ फाइल हटवली, पण हटवल्याच्या घटनेची नोंद झाली नाही

journal.cli.transcribe.stage.owner.helper.outdated = वक्ता तपासणी हेल्पर ओव्हरलॅप श्रेणी किंवा वक्त्यांच्या बोलण्याच्या वेळांपेक्षा जुना आहे

journal.cli.transcribe.stage.owner.not.deleted = फक्त आवाजाची मूळ फाइल आत्ता हटवली नाही: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = "वक्ते" मध्ये आवाज सेव्ह करा, किंवा { $setting } बंद करा

journal.cli.transcribe.stage.owner.save.to.finish = हे फिल्टर केलेले रेकॉर्डिंग पूर्ण करण्यासाठी "वक्ते" मध्ये आवाज सेव्ह करा

journal.cli.transcribe.summary = { $processed } प्रोसेस केले, { $skipped } वगळले (आधीच ट्रान्सक्राइब केले)

journal.cli.transcribe.summary.deferred = { $processed } प्रोसेस केले, { $skipped } वगळले (आधीच ट्रान्सक्राइब केले), { $deferred } पुढे ढकलले (प्रदाता तयार नाही, पुन्हा प्रयत्न केला जाईल)

journal.cli.transcribe.summary.deferred.failed = { $processed } प्रोसेस केले, { $skipped } वगळले (आधीच ट्रान्सक्राइब केले), { $deferred } पुढे ढकलले (प्रदाता तयार नाही, पुन्हा प्रयत्न केला जाईल), { $failed } अयशस्वी

journal.cli.transcribe.summary.failed = { $processed } प्रोसेस केले, { $skipped } वगळले (आधीच ट्रान्सक्राइब केले), { $failed } अयशस्वी

journal.cli.transcribe.usage.error = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: त्रुटी: { $message }

journal.cli.journal.archive.import.hidden.choices = तुम्ही आर्काइव्हमध्ये लपवलेली ठिकाणे किंवा नावे येथेही लपवलेली आहेत.

journal.cli.journal.archive.import.hidden.partial = आर्काइव्हमधील काही ठिकाणे किंवा नावे आता येथे लपवलेली आहेत.

journal.cli.journal.archive.space.floor = या कॉपीमुळे तुमच्या जर्नलसाठी खूप कमी जागा उरू शकते. एक्सपोर्ट तरीही सुरू राहील.

journal.cli.journal.archive.space.short = ही कॉपी कदाचित तुम्ही निवडलेल्या डिस्कवर बसणार नाही. एक्सपोर्ट तरीही सुरू राहील.

journal.cli.transcribe.parakeet.not.installed = Parakeet च्या स्पीच फाइल या कॉम्प्युटरवर नाहीत. त्या { $command } वापरून डाउनलोड करा, नंतर हे पुन्हा चालवा.
