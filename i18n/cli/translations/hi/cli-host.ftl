journal.cli.about.os.release.unavailable = about: { $release_file } उपलब्ध नहीं है: { $error }

journal.cli.about.resource.unavailable = जर्नल के बारे में जानकारी नहीं पढ़ी जा सकी। जाँचें कि आपका जर्नल चल रहा है, फिर कोशिश करें।

journal.cli.about.usage.journal = इस्तेमाल: { $syntax }

journal.cli.about.usage.remote = इस्तेमाल: { $syntax }

journal.cli.check.disk.error = { $path } पर खाली जगह की पुष्टि नहीं हो सकी: { $message }

journal.cli.check.disk.free = { $path } पर { $gb } GB खाली हैं (20 GB चाहिए)

journal.cli.check.disk.low = जर्नल और स्थानीय मॉडलों के लिए कम से कम 20 GB खाली चाहिए। { $path } पर { $gb } GB खाली हैं।

journal.cli.check.disk.overflow = खाली जगह का माप तय सीमा से बाहर है

journal.cli.check.feedback = क्या आपके कंप्यूटर के लिए यह नतीजा गलत है? सुधार का पैच भेजें: { $url }

journal.cli.check.gpu.absent = इस्तेमाल करने लायक GPU नहीं मिला। साथ दिए गए स्थानीय मॉडलों के लिए हार्डवेयर GPU चाहिए।

journal.cli.check.gpu.absent.linux = इस्तेमाल करने लायक GPU नहीं मिला। साथ दिए गए स्थानीय मॉडलों के लिए कम से कम 6 GB वाला हार्डवेयर GPU चाहिए।

journal.cli.check.gpu.cuda.integrity = CUDA रनटाइम की अखंडता की जाँच विफल रही

journal.cli.check.gpu.low.linux = GPU { $gpu } में { $gb } GB हैं। साथ दिए गए स्थानीय मॉडलों के लिए कम से कम 6 GB चाहिए।

journal.cli.check.gpu.low.windows = GPU { $gpu } में { $gb } GB हैं। साथ दिए गए स्थानीय मॉडलों के लिए कम से कम 6 GB चाहिए।

journal.cli.check.gpu.nvidia = { $gb } GB वाला NVIDIA GPU

journal.cli.check.gpu.nvidia.cpu = { $gb } GB वाला NVIDIA GPU। इस कंप्यूटर पर मॉडल आपके GPU पर चलता है और बोली को टेक्स्ट में बदलने का काम CPU पर होता है।

journal.cli.check.gpu.nvidia.low = NVIDIA GPU में { $gb } GB हैं। साथ दिए गए स्थानीय मॉडलों के लिए कम से कम 6 GB चाहिए।

journal.cli.check.gpu.nvidia.unknown = NVIDIA GPU मिला, पर उसकी मेमोरी की जानकारी नहीं पढ़ी जा सकी। GPU की तैयारी का पता नहीं है।

journal.cli.check.gpu.readiness.unknown = GPU तैयार है या नहीं, पता नहीं चल सका: { $error }

journal.cli.check.gpu.render.permission = { $path } के तहत GPU रेंडर नोड मौजूद है, पर मौजूदा खाते से उसे खोलने की अनुमति नहीं है। `{ $repair }` से अपना खाता रेंडर ग्रुप में जोड़ें। फिर लॉग आउट करके वापस लॉग इन करें और `{ $command }` फिर चलाएँ।

journal.cli.check.gpu.unified = { $gb } GB वाला NVIDIA GPU (यूनिफ़ाइड मेमोरी)

journal.cli.check.gpu.unified.cpu = { $gb } GB वाला NVIDIA GPU (यूनिफ़ाइड मेमोरी)। इस कंप्यूटर पर मॉडल आपके GPU पर चलता है और बोली को टेक्स्ट में बदलने का काम CPU पर होता है।

journal.cli.check.gpu.unknown = GPU की मेमोरी नहीं पढ़ी जा सकी। स्थानीय विश्लेषण के लिए कम से कम 6 GB चाहिए।

journal.cli.check.gpu.vulkan = { $gb } GB वाला Vulkan GPU { $gpu }

journal.cli.check.gpu.vulkan.cpu = { $gb } GB वाला Vulkan GPU { $gpu }। इस कंप्यूटर पर मॉडल आपके GPU पर चलता है और बोली को टेक्स्ट में बदलने का काम CPU पर होता है।

journal.cli.check.gpu.vulkan.incomplete = NVIDIA GPU नहीं मिला और Vulkan की जाँच पूरी नहीं हुई। GPU की तैयारी का पता नहीं है।

journal.cli.check.label.ced = ced

journal.cli.check.label.disk = डिस्क

journal.cli.check.label.gpu = gpu

journal.cli.check.label.memory = मेमोरी

journal.cli.check.label.platform = प्लेटफ़ॉर्म

journal.cli.check.label.ram = ram

journal.cli.check.label.rfdetr = rfdetr

journal.cli.check.marker.blocked = [रुका है]

journal.cli.check.marker.ok = [ok]

journal.cli.check.marker.unknown = [मालूम नहीं]

journal.cli.check.marker.warn = [चेतावनी]

journal.cli.check.memory.available = कुल मेमोरी पर्याप्त है, पर अभी सिर्फ़ { $gb } GB खाली हैं। स्थानीय मॉडल लोड होने से पहले कुछ ऐप बंद करें।

journal.cli.check.memory.eligible = { $gb } GB मेमोरी, 16 GB की न्यूनतम ज़रूरत के लिए काफ़ी है।

journal.cli.check.memory.minimum = साथ दिए गए स्थानीय मॉडलों के लिए Apple Silicon पर कम से कम 16 GB मेमोरी चाहिए (इस Mac में { $gb } GB हैं)।

journal.cli.check.memory.unknown = उपलब्ध मेमोरी की पुष्टि नहीं हो सकी।

journal.cli.check.overall.blocked = अभी तैयार नहीं है। यह कंप्यूटर अभी साथ दिए गए स्थानीय मॉडल नहीं चला सकता।

journal.cli.check.overall.ready = तैयार है। अब जर्नल इंस्टॉल करें। { $file } देखें।

journal.cli.check.overall.warning = लगभग तैयार है (ऊपर की चेतावनियाँ देखें)। आप जर्नल इंस्टॉल कर सकते हैं। { $file } देखें।

journal.cli.check.platform.apple = Apple Silicon macOS (arm64)

journal.cli.check.platform.intel = Intel Mac समर्थित नहीं हैं। Apple Silicon Mac इस्तेमाल करें या किसी समर्थित Linux सिस्टम पर जर्नल चलाएँ।

journal.cli.check.platform.linux = Linux ({ $arch })

journal.cli.check.platform.unsupported = { $os }/{ $arch } अभी साथ दिए गए स्थानीय मॉडल नहीं चला सकता। समर्थित प्लेटफ़ॉर्म हैं Apple Silicon macOS, x86_64/aarch64 Linux और x86_64/aarch64 Windows।

journal.cli.check.platform.windows = Windows ({ $arch })

journal.cli.check.ram.low = { $gb } GB सिस्टम मेमोरी थोड़ी कम है। 8 GB या उससे ज़्यादा रखने की सलाह है।

journal.cli.check.ram.total = { $gb } GB सिस्टम मेमोरी

journal.cli.check.ram.unknown = सिस्टम मेमोरी की पुष्टि नहीं हो सकी।

journal.cli.check.title = { $command } — क्या यह कंप्यूटर साथ दिए गए स्थानीय मॉडलों के साथ जर्नल चला सकता है?

journal.cli.doctor.backlog.backfill.consolidation.failed = पुराने इतिहास की पहचानी गई इकाइयों का अपडेट विफल रहा: { $error }

journal.cli.doctor.backlog.backfill.consolidation.fix = ऊपर दी गई त्रुटि का कारण ठीक करें, { $path } मौजूद हो तो हटाएँ और फिर कोशिश करने के लिए अपना जर्नल दोबारा शुरू करें।

journal.cli.doctor.backlog.backfill.consolidation.unreadable = पुराने इतिहास की पहचानी गई इकाइयों के अपडेट की स्थिति नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.backlog.band = { $recording_count ->
        [one] बैंड { $band }: { $recordings } खंड तैयार / { $recordings_left } बाकी, { $outputs } दैनिक { $output_count ->
        [one] नतीजे
       *[other] नतीजे
    } तैयार / { $outputs_left } बाकी, { $activities } { $activity_count ->
        [one] गतिविधि का काम बाकी
       *[other] गतिविधियों का काम बाकी
    }, जर्नल के मालिक के { $requests } { $request_count ->
        [one] अनुरोध
       *[other] अनुरोध
    }, { $permission } को अनुमति का इंतज़ार, { $prerequisites } को ज़रूरी चीज़ें पूरी होने का इंतज़ार
       *[other] बैंड { $band }: { $recordings } खंड तैयार / { $recordings_left } बाकी, { $outputs } दैनिक { $output_count ->
        [one] नतीजे
       *[other] नतीजे
    } तैयार / { $outputs_left } बाकी, { $activities } { $activity_count ->
        [one] गतिविधि का काम बाकी
       *[other] गतिविधियों का काम बाकी
    }, जर्नल के मालिक के { $requests } { $request_count ->
        [one] अनुरोध
       *[other] अनुरोध
    }, { $permission } को अनुमति का इंतज़ार, { $prerequisites } को ज़रूरी चीज़ें पूरी होने का इंतज़ार
    }

journal.cli.doctor.backlog.caught = सब पूरा है

journal.cli.doctor.backlog.caught.capped = { $day_count ->
        [one] सब पूरा है। { $days } दिन का काम पूरा हुआ, { $unit_count ->
        [one] सीमा पर रुके एक दैनिक काम के साथ
       *[other] सीमा पर रुके दैनिक कामों के साथ
    }।
       *[other] सब पूरा है। { $days } दिन का काम पूरा हुआ, { $unit_count ->
        [one] सीमा पर रुके एक दैनिक काम के साथ
       *[other] सीमा पर रुके दैनिक कामों के साथ
    }।
    }

journal.cli.doctor.backlog.change.recorded = { $name } ने { $location } पर एक बदलाव दर्ज किया। उस दिन का काम दोबारा होने से पहले दर्ज बदलाव सुलझाएँ।

journal.cli.doctor.backlog.change.started = हो सकता है कि { $name } ने बदलाव शुरू किया हो। { $location } पर उसके पूरा होने की पुष्टि नहीं मिली। दोबारा प्रोसेसिंग करने से पहले अधूरा बदलाव सुलझाएँ।

journal.cli.doctor.backlog.checked = हाल के काम की जाँच पूरी

journal.cli.doctor.backlog.checked.capped = { $day_count ->
        [one] हाल के काम की जाँच पूरी। { $days } दिन का काम पूरा हुआ, { $unit_count ->
        [one] सीमा पर रुके एक दैनिक काम के साथ
       *[other] सीमा पर रुके दैनिक कामों के साथ
    }।
       *[other] हाल के काम की जाँच पूरी। { $days } दिन का काम पूरा हुआ, { $unit_count ->
        [one] सीमा पर रुके एक दैनिक काम के साथ
       *[other] सीमा पर रुके दैनिक कामों के साथ
    }।
    }

journal.cli.doctor.backlog.deferred = { $name } का काम { $location } पर रुक गया। स्थानीय तारीख बदलने के बाद किसी अगले रन में फिर कोशिश हो सकती है।

journal.cli.doctor.backlog.deferred.reason = { $name } का काम { $location } पर { $reason } के कारण रुका। स्थानीय तारीख बदलने के बाद किसी अगले रन में फिर कोशिश हो सकती है।

journal.cli.doctor.backlog.eligible = { $name } का काम { $location } पर रुक गया। अगली बार शर्तें पूरी होने पर फिर कोशिश हो सकती है।

journal.cli.doctor.backlog.eligible.reason = { $name } का काम { $location } पर { $reason } के कारण रुका। अगली बार शर्तें पूरी होने पर फिर कोशिश हो सकती है।

journal.cli.doctor.backlog.empty.date = कोई नहीं

journal.cli.doctor.backlog.exhausted = { $name } का काम अपने आप हुई दोबारा कोशिश के बाद { $location } पर रुक गया। { $command } चलाएँ।

journal.cli.doctor.backlog.exhausted.reason = { $name } का काम अपने आप हुई दोबारा कोशिश के बाद { $location } पर { $reason } के कारण रुका। { $command } चलाएँ।

journal.cli.doctor.backlog.hold.retry = { $day }: { $reason } ({ $unit } के लिए फिर कोशिश करें)

journal.cli.doctor.backlog.inventory.partial.current = { $quantity ->
        [one] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। जाँच अधूरी है। अलग रखे गए: { $holds }
       *[other] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। जाँच अधूरी है। अलग रखे गए: { $holds }
    }

journal.cli.doctor.backlog.inventory.partial.current.clear = { $quantity ->
        [one] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। जाँच अधूरी है।
       *[other] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। जाँच अधूरी है।
    }

journal.cli.doctor.backlog.inventory.partial.last = { $quantity ->
        [one] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। जाँच अधूरी है। यह आखिरी ज्ञात प्रगति है। अलग रखे गए: { $holds }
       *[other] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। जाँच अधूरी है। यह आखिरी ज्ञात प्रगति है। अलग रखे गए: { $holds }
    }

journal.cli.doctor.backlog.inventory.partial.last.clear = { $quantity ->
        [one] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। जाँच अधूरी है। यह आखिरी ज्ञात प्रगति है।
       *[other] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। जाँच अधूरी है। यह आखिरी ज्ञात प्रगति है।
    }

journal.cli.doctor.backlog.inventory.whole.current = { $quantity ->
        [one] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। यह पूरे जर्नल की जाँच है। अलग रखे गए: { $holds }
       *[other] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। यह पूरे जर्नल की जाँच है। अलग रखे गए: { $holds }
    }

journal.cli.doctor.backlog.inventory.whole.current.clear = { $quantity ->
        [one] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। यह पूरे जर्नल की जाँच है।
       *[other] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। यह पूरे जर्नल की जाँच है।
    }

journal.cli.doctor.backlog.inventory.whole.last = { $quantity ->
        [one] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। यह पूरे जर्नल की जाँच की आखिरी ज्ञात प्रगति है। अलग रखे गए: { $holds }
       *[other] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। यह पूरे जर्नल की जाँच की आखिरी ज्ञात प्रगति है। अलग रखे गए: { $holds }
    }

journal.cli.doctor.backlog.inventory.whole.last.clear = { $quantity ->
        [one] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। यह पूरे जर्नल की जाँच की आखिरी ज्ञात प्रगति है।
       *[other] { $as_of } तक { $oldest } से { $newest } की अवधि के { $total } दिन में से { $inspected } की जाँच हुई। { $bands }। यह पूरे जर्नल की जाँच की आखिरी ज्ञात प्रगति है।
    }

journal.cli.doctor.backlog.pending = बाकी: { $days }

journal.cli.doctor.backlog.pending.counts = { $pending_count ->
        [one] { $pending } दिन का काम बाकी, { $stuck } { $stuck_count ->
        [one] दिन का काम अटका
       *[other] दिन का काम अटका
    }
       *[other] { $pending } दिन का काम बाकी, { $stuck } { $stuck_count ->
        [one] दिन का काम अटका
       *[other] दिन का काम अटका
    }
    }

journal.cli.doctor.backlog.pending.oldest = { $pending_count ->
        [one] { $pending } दिन का काम बाकी, { $stuck } { $stuck_count ->
        [one] दिन का काम अटका
       *[other] दिन का काम अटका
    }। बाकी काम में सबसे पुराना दिन: { $day }
       *[other] { $pending } दिन का काम बाकी, { $stuck } { $stuck_count ->
        [one] दिन का काम अटका
       *[other] दिन का काम अटका
    }। बाकी काम में सबसे पुराना दिन: { $day }
    }

journal.cli.doctor.backlog.resolve = { $name } का काम { $location } पर रुक गया। किसी पुराने दिन की दोबारा प्रोसेसिंग से पहले टकराव सुलझाएँ।

journal.cli.doctor.backlog.resolve.reason = { $name } का काम { $location } पर { $reason } के कारण रुका। किसी पुराने दिन की दोबारा प्रोसेसिंग से पहले टकराव सुलझाएँ।

journal.cli.doctor.backlog.retry = { $name } का काम { $location } पर रुक गया। { $command } चलाएँ।

journal.cli.doctor.backlog.retry.reason = { $name } का काम { $location } पर { $reason } के कारण रुका। { $command } चलाएँ।

journal.cli.doctor.backlog.review.started = हो सकता है कि { $name } ने पहचानी गई इकाई की समीक्षा में बदलाव शुरू किया हो। { $location } पर उसके पूरा होने की पुष्टि नहीं मिली। दोबारा प्रोसेसिंग करने से पहले अधूरा बदलाव सुलझाएँ।

journal.cli.doctor.backlog.stuck = अटका: { $days }

journal.cli.doctor.backlog.unfinished = { $activity_count ->
        [one] { $days } { $day_count ->
        [one] पूरे हुए दिन में
       *[other] पूरे हुए दिनों में
    } { $activities } गतिविधि की प्रोसेसिंग पूरी नहीं हो सकी।
       *[other] { $days } { $day_count ->
        [one] पूरे हुए दिन में
       *[other] पूरे हुए दिनों में
    } { $activities } गतिविधियों की प्रोसेसिंग पूरी नहीं हो सकी।
    }

journal.cli.doctor.backlog.unknown = मालूम नहीं: { $days }

journal.cli.doctor.backlog.unknown.count = { $quantity ->
        [one] पूरी जानकारी नहीं मिल सकी। { $days } दिन की स्थिति का पता नहीं है।
       *[other] पूरी जानकारी नहीं मिल सकी। { $days } दिन की स्थिति का पता नहीं है।
    }

journal.cli.doctor.backup.association = { $association ->
    [unbound] सेटअप से संबंध का पता नहीं है। सिर्फ़ इतिहास के लिए।
    [unknown] मौजूदा सेटअप से संबंध की जानकारी उपलब्ध नहीं है।
    [superseded] इस सेटअप की जगह नया सेटअप है। सिर्फ़ इतिहास के लिए।
    [current] चुने गए सेटअप से मेल खाता है
   *[invalid] सेटअप से दर्ज संबंध की जानकारी उपलब्ध नहीं है।
}

journal.cli.doctor.backup.attempt.incomplete = { $outcome ->
    [success] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी सफल रही। कुछ फ़ाइलों की कॉपी नहीं बनी। { $history }। { $association }
    [incomplete] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी अधूरी रही। कुछ फ़ाइलों की कॉपी नहीं बनी। { $history }। { $association }
   *[failed] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर विफल रही। कुछ फ़ाइलों की कॉपी नहीं बनी। { $history }। { $association }
}

journal.cli.doctor.backup.attempt.locked = { $outcome ->
    [success] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी सफल रही। रिपॉज़िटरी लॉक थी। { $history }। { $association }
    [incomplete] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी अधूरी रही। रिपॉज़िटरी लॉक थी। { $history }। { $association }
   *[failed] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर विफल रही। रिपॉज़िटरी लॉक थी। { $history }। { $association }
}

journal.cli.doctor.backup.attempt.ordinary = { $outcome ->
    [success] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी सफल रही। { $history }। { $association }
    [incomplete] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी अधूरी रही। { $history }। { $association }
   *[failed] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर विफल रही। { $history }। { $association }
}

journal.cli.doctor.backup.attempt.refused = { $outcome ->
    [success] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी सफल रही। बैकअप कुंजी स्वीकार नहीं हुई। { $history }। { $association }
    [incomplete] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी अधूरी रही। बैकअप कुंजी स्वीकार नहीं हुई। { $history }। { $association }
   *[failed] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर विफल रही। बैकअप कुंजी स्वीकार नहीं हुई। { $history }। { $association }
}

journal.cli.doctor.backup.attempt.timeout = { $outcome ->
    [success] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी सफल रही। समय सीमा पूरी हो गई। { $history }। { $association }
    [incomplete] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी अधूरी रही। समय सीमा पूरी हो गई। { $history }। { $association }
   *[failed] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर विफल रही। समय सीमा पूरी हो गई। { $history }। { $association }
}

journal.cli.doctor.backup.attempt.unknown = { $outcome ->
    [success] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी सफल रही। कारण का पता नहीं है। { $history }। { $association }
    [incomplete] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर कॉपी अधूरी रही। कारण का पता नहीं है। { $history }। { $association }
   *[failed] बैकअप चालू है। आखिरी दर्ज कोशिश: { $date } पर विफल रही। कारण का पता नहीं है। { $history }। { $association }
}

journal.cli.doctor.backup.date.unknown = तारीख मालूम नहीं

journal.cli.doctor.backup.details = विवरण के लिए अपने जर्नल में बैकअप या स्थिति खोलें।

journal.cli.doctor.backup.history.incomplete.dated = { $quantity ->
        [one] पिछली सफल कॉपी (पुराना रिकॉर्ड): { $date } का स्नैपशॉट { $snapshot }, { $seconds } सेकंड पहले। कॉपी अधूरी थी, कुछ फ़ाइलें कॉपी नहीं हुईं। अभी क्या शामिल है और उसकी पुष्टि हुई या नहीं, पता नहीं है।
       *[other] पिछली सफल कॉपी (पुराना रिकॉर्ड): { $date } का स्नैपशॉट { $snapshot }, { $seconds } सेकंड पहले। कॉपी अधूरी थी, कुछ फ़ाइलें कॉपी नहीं हुईं। अभी क्या शामिल है और उसकी पुष्टि हुई या नहीं, पता नहीं है।
    }

journal.cli.doctor.backup.history.incomplete.undated = पिछली सफल कॉपी (पुराना रिकॉर्ड): { $date } का स्नैपशॉट { $snapshot }, कितना पुराना है इसका पता नहीं। कॉपी अधूरी थी, कुछ फ़ाइलें कॉपी नहीं हुईं। अभी क्या शामिल है और उसकी पुष्टि हुई या नहीं, पता नहीं है।

journal.cli.doctor.backup.history.success.dated = { $quantity ->
        [one] पिछली सफल कॉपी (पुराना रिकॉर्ड): { $date } का स्नैपशॉट { $snapshot }, { $seconds } सेकंड पहले। अभी क्या शामिल है और उसकी पुष्टि हुई या नहीं, पता नहीं है।
       *[other] पिछली सफल कॉपी (पुराना रिकॉर्ड): { $date } का स्नैपशॉट { $snapshot }, { $seconds } सेकंड पहले। अभी क्या शामिल है और उसकी पुष्टि हुई या नहीं, पता नहीं है।
    }

journal.cli.doctor.backup.history.success.undated = पिछली सफल कॉपी (पुराना रिकॉर्ड): { $date } का स्नैपशॉट { $snapshot }, कितना पुराना है मालूम नहीं। अभी क्या शामिल है और इसकी पुष्टि हुई या नहीं, मालूम नहीं।

journal.cli.doctor.backup.history.unknown = पिछली सफल कॉपी मालूम नहीं

journal.cli.doctor.backup.invalid.history = बैकअप चालू है। दर्ज स्थिति उपलब्ध नहीं है। { $history }

journal.cli.doctor.backup.paused.history = आपने { $date } से बैकअप रोक रखा है। { $history }

journal.cli.doctor.backup.snapshot.unknown = मालूम नहीं

journal.cli.doctor.backup.status.invalid.pause = बैकअप की स्थिति उपलब्ध नहीं: रोकने की सेटिंग अमान्य है

journal.cli.doctor.backup.status.invalid.settings = बैकअप की स्थिति उपलब्ध नहीं: बैकअप की सेटिंग्स अमान्य हैं

journal.cli.doctor.backup.status.invalid.switch = बैकअप की स्थिति उपलब्ध नहीं: चालू/बंद की सेटिंग अमान्य है

journal.cli.doctor.backup.status.no.attempt = बैकअप चालू है। कोई कोशिश दर्ज नहीं है।

journal.cli.doctor.backup.status.off = बैकअप बंद है

journal.cli.doctor.backup.status.unavailable.journal = बैकअप की स्थिति उपलब्ध नहीं: जर्नल नहीं पढ़ा जा सका

journal.cli.doctor.backup.status.unavailable.settings = बैकअप की स्थिति उपलब्ध नहीं: सेटिंग्स नहीं पढ़ी जा सकीं

journal.cli.doctor.backup.status.unconfigured = बैकअप सेट अप नहीं है

journal.cli.doctor.brain.age.unknown = मालूम नहीं

journal.cli.doctor.brain.no.component = कोई नहीं

journal.cli.doctor.brain.report = { $headline }; { $state_key }={ $state }; { $reason_key }={ $reason }; { $component_key }={ $component }; { $age_key }={ $age }

journal.cli.doctor.brain.unknown = मालूम नहीं: विश्लेषण इंजन की स्थिति उपलब्ध नहीं है

journal.cli.doctor.brain.unknown.reason = मालूम नहीं: { $reason }

journal.cli.doctor.capture.health.active = { $rollup }; आपके जर्नल में कुछ जोड़ चुके हर डिवाइस पर { $brand } ऐप अपडेट है।

journal.cli.doctor.capture.health.data.unavailable = { $rollup }; डिवाइस की गतिविधि उपलब्ध नहीं है

journal.cli.doctor.capture.health.inspect = हर डिवाइस की जाँच के लिए { $health_path } खोलें।

journal.cli.doctor.capture.health.no.senders = { $rollup }; { $brand } ऐप ने आपके जर्नल में अभी कुछ नहीं जोड़ा है।

journal.cli.doctor.capture.health.quiet = { $rollup }; कोई नामंज़ूर अपलोड दर्ज नहीं है। आखिरी बार कब भेजा गया, इसके लिए डिवाइस देखें।

journal.cli.doctor.capture.health.registry.unavailable = { $rollup }; डिवाइस की सूची उपलब्ध नहीं है

journal.cli.doctor.capture.recent = { $client } पर { $brand } ऐप ने आखिरी बार { $hours } घंटे पहले डेटा जोड़ा।

journal.cli.doctor.capture.recent.sources = { $quantity ->
        [one] { $client } पर { $brand } ऐप ने आखिरी बार { $hours } घंटे पहले डेटा जोड़ा ({ $sources } पर ध्यान देने की ज़रूरत है)।
       *[other] { $client } पर { $brand } ऐप ने आखिरी बार { $hours } घंटे पहले डेटा जोड़ा ({ $sources } पर ध्यान देने की ज़रूरत है)।
    }

journal.cli.doctor.capture.rollup = { $rollup }; { $devices }

journal.cli.doctor.capture.sources = { $client } पर { $brand } ऐप को { $sources } जोड़ने में समस्या आ रही है।

journal.cli.doctor.capture.trouble = { $client } पर { $brand } ऐप को डेटा जोड़ने में समस्या आ रही है।

journal.cli.doctor.capture.trouble.sources = { $quantity ->
        [one] { $client } पर { $brand } ऐप को डेटा जोड़ने में समस्या आ रही है ({ $sources } पर ध्यान देने की ज़रूरत है)।
       *[other] { $client } पर { $brand } ऐप को डेटा जोड़ने में समस्या आ रही है ({ $sources } पर ध्यान देने की ज़रूरत है)।
    }

journal.cli.doctor.check.deferred = बाद के लिए रखी गई जाँचों का समूह: { $set }

journal.cli.doctor.client.binding.active = active client records={ $records }; unbound=0; { $certificate_term } की बाइंडिंग निर्णायक है

journal.cli.doctor.client.delivery.stall.activity.unavailable = डिवाइस की गतिविधि उपलब्ध नहीं है

journal.cli.doctor.client.delivery.stall.inspect = नामंज़ूर अपलोड की जाँच के लिए { $health_path } खोलें।

journal.cli.doctor.client.delivery.stall.list.unavailable = डिवाइस की सूची उपलब्ध नहीं है

journal.cli.doctor.client.delivery.stall.no.senders = { $brand } ऐप ने आपके जर्नल में अभी कुछ नहीं जोड़ा है।

journal.cli.doctor.client.delivery.stall.quiet = कोई नामंज़ूर अपलोड दर्ज नहीं है। आखिरी बार कब भेजा गया, इसके लिए डिवाइस देखें।

journal.cli.doctor.client.ingest.health.healthy = किसी डिवाइस से डेटा लेने में समस्या नहीं है

journal.cli.doctor.client.ingest.health.rejection = डिवाइस { $device } से डेटा नहीं लिया जा रहा: { $reason }, { $since } से { $attempts } बार

journal.cli.doctor.client.ingest.health.repair = डिवाइस अपडेट करें या दोबारा शुरू करें। फिर देखें कि मान्य अपलोड होने पर नामंज़ूरी हटती है या नहीं।

journal.cli.doctor.client.transport.refusal.healthy = पिछले 7 दिनों में किसी डिवाइस का अनुरोध वापस नहीं किया गया।

journal.cli.doctor.client.transport.refusal.repair = कनेक्शन व्यस्त है और अब भी बना हुआ है। ऐसा बार-बार हो तो समस्या बताएँ।

journal.cli.doctor.clients.ledger.unavailable = अनुमति पाए क्लाइंट का रिकॉर्ड उपलब्ध नहीं है: { $reason }

journal.cli.doctor.config.dir.readable.config.unwritable = सेवा की कॉन्फ़िगरेशन डायरेक्टरी में लिखा नहीं जा सकता: { $path }

journal.cli.doctor.config.dir.readable.config.will.create = होम डायरेक्टरी में लिखा जा सकता है। इंस्टॉलेशन { $path } बनाएगा।

journal.cli.doctor.config.dir.readable.config.writable = होम और सेवा की कॉन्फ़िगरेशन डायरेक्टरी में लिखा जा सकता है ({ $path })।

journal.cli.doctor.config.dir.readable.home.missing = होम डायरेक्टरी मौजूद नहीं है: { $path }

journal.cli.doctor.config.dir.readable.home.unusable = होम डायरेक्टरी पढ़ने और लिखने के लिए उपलब्ध नहीं है: { $path }

journal.cli.doctor.config.dir.readable.owner.unavailable = जर्नल के मालिक की आधार डायरेक्टरी नहीं मिली: { $error }

journal.cli.doctor.config.dir.readable.owner.windows = Windows में मालिक की आधार डायरेक्टरी सिर्फ़ Windows पर पढ़ी जा सकती है।

journal.cli.doctor.config.restore = { $config_file } ठीक करें या किसी बैकअप से रीस्टोर करें।

journal.cli.doctor.context.failed = doctor को ज़रूरी संदर्भ नहीं मिला: { $error }

journal.cli.doctor.default.stt.ready.backend = सेट किया गया बैकएंड { $backend } है। parakeet की तैयारी की जाँच इस पर लागू नहीं होती।

journal.cli.doctor.default.stt.ready.download = { $coreml } parakeet मॉडल डाउनलोड नहीं है। इससे डाउनलोड करें: { $models_command }

journal.cli.doctor.default.stt.ready.other.model.ready = parakeet मॉडल { $path } पर तैयार है

journal.cli.doctor.default.stt.ready.unsupported = इस प्लेटफ़ॉर्म पर parakeet समर्थित नहीं है

journal.cli.doctor.delivery.rejected = जर्नल ने { $client } से आया अपलोड स्वीकार नहीं किया।

journal.cli.doctor.delivery.rejected.sources = { $quantity ->
        [one] जर्नल ने { $client } से आया अपलोड स्वीकार नहीं किया ({ $sources } पर ध्यान देने की ज़रूरत है)।
       *[other] जर्नल ने { $client } से आया अपलोड स्वीकार नहीं किया ({ $sources } पर ध्यान देने की ज़रूरत है)।
    }

journal.cli.doctor.device.day.listing.chronicle.error = डिवाइस की डेटा स्ट्रीम उपलब्ध नहीं हैं। chronicle नहीं पढ़ा जा सका: { $error }

journal.cli.doctor.device.day.listing.continuity.error = डिवाइस की डेटा स्ट्रीम उपलब्ध नहीं हैं। स्ट्रीम की निरंतरता नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.device.day.listing.continuity.malformed = डिवाइस की डेटा स्ट्रीम उपलब्ध नहीं हैं। स्ट्रीम निरंतरता नहीं पढ़ी जा सकी: निरंतरता रिकॉर्ड गलत फ़ॉर्मैट में या असमर्थित है।

journal.cli.doctor.device.day.listing.fault = दिन { $day }, स्ट्रीम { $stream }, डिवाइस { $device }: { $reason }

journal.cli.doctor.device.day.listing.readable = जर्नल हर बंधे डिवाइस के पिछले { $days } दिन पढ़ सकता है।

journal.cli.doctor.device.day.listing.record.line = डिवाइस की डेटा स्ट्रीम उपलब्ध नहीं हैं: स्ट्रीम रजिस्ट्री नहीं पढ़ी जा सकी: गलत स्ट्रीम रिकॉर्ड { $record }: { $path } की लाइन { $line } में डेटा गलत फ़ॉर्मैट में है।

journal.cli.doctor.device.day.listing.record.malformed = डिवाइस की डेटा स्ट्रीम उपलब्ध नहीं हैं: स्ट्रीम रजिस्ट्री नहीं पढ़ी जा सकी: गलत स्ट्रीम रिकॉर्ड { $record }: { $path } में डेटा गलत फ़ॉर्मैट में है।

journal.cli.doctor.device.day.listing.registry.error = डिवाइस की डेटा स्ट्रीम उपलब्ध नहीं हैं। स्ट्रीम रजिस्ट्री नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.device.day.listing.repair = उस दिन सिंक करने वाले डिवाइस को बताया जाता है कि जर्नल उस दिन का डेटा नहीं पढ़ सकता। 2026-09 के सुधार से पुराना { $brand } ऐप इसे ऑफ़लाइन दिखाता है। बताई गई स्ट्रीम डायरेक्टरी के खंड और उनकी { $events_file } जाँचें।

journal.cli.doctor.device.day.listing.streams.unbound = किसी डिवाइस की डेटा स्ट्रीम नहीं बँधी है

journal.cli.doctor.device.refusal.count = { $quantity ->
        [one] डिवाइस { $device } के अनुरोध नामंज़ूर होने की गिनती: { $last_seen } तक { $attempts } बार, कारण { $reason }
       *[other] डिवाइस { $device } के अनुरोध नामंज़ूर होने की गिनती: { $last_seen } तक { $attempts } बार, कारण { $reason }
    }

journal.cli.doctor.devices.absent = कोई डिवाइस रजिस्टर नहीं है

journal.cli.doctor.devices.more = { $devices }{ $separator }+{ $extra } और

journal.cli.doctor.devices.unavailable = डिवाइस के रिकॉर्ड उपलब्ध नहीं हैं: { $error }

journal.cli.doctor.disk.space.layout.unsupported = जिस इंस्टॉलेशन रूट का पता चला, वह अपेक्षित डायरेक्टरी संरचना वाला इंस्टॉलेशन नहीं है।

journal.cli.doctor.disk.space.package.install = पैकेज इंस्टॉलेशन अपडेट होने पर उसी जगह बदला जाता है। दूसरी कॉपी की ज़रूरत नहीं है।

journal.cli.doctor.disk.space.root.unresolved = इंस्टॉलेशन की bin डायरेक्टरी से इंस्टॉलेशन रूट का पता नहीं चला: { $path }

journal.cli.doctor.disk.space.size.overflow = { $path } पर इंस्टॉलेशन ट्री का आकार माप की सीमा से बाहर है।

journal.cli.doctor.disk.space.size.unreadable = { $path } पर इंस्टॉलेशन ट्री का आकार नहीं मापा जा सका: { $error }

journal.cli.doctor.disk.space.space.available = { $path } वाले फ़ाइल सिस्टम पर { $free_gib } { $gib } खाली हैं ({ $required_gib } { $gib } में इस इंस्टॉलेशन की दूसरी कॉपी और कुछ अतिरिक्त जगह शामिल है)।

journal.cli.doctor.disk.space.space.inspect = { $path } पर खाली जगह की जाँच नहीं हो सकी: { $error }

journal.cli.doctor.disk.space.space.low = { $path } वाले फ़ाइल सिस्टम पर सिर्फ़ { $free_gib } { $gib } खाली हैं। इस इंस्टॉलेशन की दूसरी कॉपी और कुछ अतिरिक्त जगह के लिए { $required_gib } { $gib } चाहिए।

journal.cli.doctor.disk.space.space.unreadable = { $path } पर खाली जगह की जानकारी नहीं पढ़ी जा सकती।

journal.cli.doctor.durability.action.recovered = कुछ करने की ज़रूरत नहीं है। वापस मिले रिकॉर्ड मूल रिकॉर्ड के पास रहते हैं और यहाँ सूची में हैं।

journal.cli.doctor.durability.action.refused = समस्या दूर होने तक जर्नल शुरू नहीं होगा। ऊपर हर लाइन बताती है कि कंप्यूटर दोबारा शुरू करने से समस्या दूर होगी या मदद चाहिए।

journal.cli.doctor.durability.action.unreadable = 'जाँच नहीं हो सकी' के नीचे दिए पाथ देखें। वापस मिले रिकॉर्ड मूल रिकॉर्ड के पास रहते हैं और यहाँ सूची में हैं।

journal.cli.doctor.durability.admission.helper = { $finding ->
    [exited] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सहायक { $identity }, बंद हो गया
    [escalated] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सहायक { $identity }, बंद किया गया (escalated: true)
    [retired] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सहायक { $identity }, बंद किया गया
    [unacknowledged] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सहायक { $identity }, कभी पुष्टि नहीं हुई
    [spawn] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सहायक { $identity }, शुरू नहीं हो सका
    [unidentified] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सहायक { $identity }, पहचान नहीं हुई
    [rejected] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सहायक { $identity }, अस्वीकार करके हटाया गया
   *[reused] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सहायक { $identity }, PID किसी दूसरे खाते के काम में आया
}

journal.cli.doctor.durability.admission.service = { $finding ->
    [exited] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सेवा { $identity }, बंद हो गई
    [escalated] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सेवा { $identity }, बंद की गई (escalated: true)
    [retired] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सेवा { $identity }, बंद की गई
    [unacknowledged] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सेवा { $identity }, कभी पुष्टि नहीं हुई
    [spawn] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सेवा { $identity }, शुरू नहीं हो सकी
    [unidentified] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सेवा { $identity }, पहचान नहीं हुई
    [rejected] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सेवा { $identity }, अस्वीकार करके हटाई गई
   *[reused] पीढ़ी { $generation }, चलाने की अनुमति { $admission }: सेवा { $identity }, PID किसी दूसरे खाते के काम में आया
}

journal.cli.doctor.durability.clean = दिखाने के लिए कोई दर्ज रिकवरी नहीं है।

journal.cli.doctor.durability.clean.outstanding = { $quantity ->
        [one] दिखाने के लिए कोई दर्ज रिकवरी नहीं है। सबसे नए रन (पीढ़ी { $generation }) में { $launches } बार शुरू करना अभी बाकी है।
       *[other] दिखाने के लिए कोई दर्ज रिकवरी नहीं है। सबसे नए रन (पीढ़ी { $generation }) में { $launches } बार शुरू करना अभी बाकी है।
    }

journal.cli.doctor.durability.closed = { $quantity ->
        [one] पीढ़ी { $generation } को उस शुरुआत ने बंद किया जिससे पीढ़ी { $successor } बनी (unix { $time }): चलाने की अनुमति: { $total }, { $exited } पहले ही बंद, { $retired } जर्नल ने बंद किए, { $never } को कभी अनुमति नहीं मिली।
       *[other] पीढ़ी { $generation } को उस शुरुआत ने बंद किया जिससे पीढ़ी { $successor } बनी (unix { $time }): { $total } चलाने की अनुमतियाँ, { $exited } पहले ही बंद, { $retired } जर्नल ने बंद किए, { $never } को कभी अनुमति नहीं मिली।
    }

journal.cli.doctor.durability.closed.restarted = { $quantity ->
        [one] पीढ़ी { $generation } को उस शुरुआत ने बंद किया जिससे पीढ़ी { $successor } बनी (unix { $time }): चलाने की अनुमति: { $total }, { $exited } पहले ही बंद, { $retired } जर्नल ने बंद किए, { $never } को कभी अनुमति नहीं मिली। उसके बाद कंप्यूटर दोबारा शुरू हो चुका था।
       *[other] पीढ़ी { $generation } को उस शुरुआत ने बंद किया जिससे पीढ़ी { $successor } बनी (unix { $time }): { $total } चलाने की अनुमतियाँ, { $exited } पहले ही बंद, { $retired } जर्नल ने बंद किए, { $never } को कभी अनुमति नहीं मिली। उसके बाद कंप्यूटर दोबारा शुरू हो चुका था।
    }

journal.cli.doctor.durability.heading.aside = अलग रखे गए हिसाब के रिकॉर्ड ({ $count }):

journal.cli.doctor.durability.heading.closed = बाद की शुरुआत से बंद हुए रन ({ $count }):

journal.cli.doctor.durability.heading.refused = अस्वीकार की गई शुरुआतें ({ $count }):

journal.cli.doctor.durability.heading.unreadable = जाँच नहीं हो सकी ({ $count }):

journal.cli.doctor.durability.heading.unresolved = ठीक से बंद न हुए रन ({ $count }):

journal.cli.doctor.durability.more = … और { $count }

journal.cli.doctor.durability.outstanding = { $quantity ->
        [one] सबसे नए रन (पीढ़ी { $generation }) में { $launches } बार शुरू करना अभी बाकी है।
       *[other] सबसे नए रन (पीढ़ी { $generation }) में { $launches } बार शुरू करना अभी बाकी है।
    }

journal.cli.doctor.durability.refusal.restart = पीढ़ी { $generation }: बंद करने की शुरू हुई प्रक्रिया में शामिल प्रोसेस का रिकॉर्ड खो गया है। इसलिए जर्नल शुरू नहीं होगा। कंप्यूटर दोबारा शुरू करने से समस्या दूर होगी।

journal.cli.doctor.durability.refusal.support = पीढ़ी { $generation }: बंद करने की शुरू हुई प्रक्रिया में शामिल प्रोसेस का रिकॉर्ड खो गया है। इसलिए जर्नल शुरू नहीं होगा। समस्या अपने आप दूर नहीं होगी। सहायता टीम से मदद लें।

journal.cli.doctor.durability.unresolved = पीढ़ी { $generation }: { $reason }

journal.cli.doctor.executable.directory = चलने वाली फ़ाइल की डायरेक्टरी का पता नहीं चला: { $path }

journal.cli.doctor.execution.error = जाँच नहीं चल सकी: { $kind }

journal.cli.doctor.execution.error.detail = जाँच नहीं चल सकी: { $kind }: { $error }

journal.cli.doctor.facet.fix = { $unrouted_quantity ->
        [one] गतिविधि की सूचियों में वह खंड नहीं है। `{ $doctor_command }` से पहलू की घोषणाएँ और `{ $logs_command }` से हाल के sense रन जाँचें।
       *[other] गतिविधि की सूचियों में वे खंड नहीं हैं। `{ $doctor_command }` से पहलू की घोषणाएँ और `{ $logs_command }` से हाल के sense रन जाँचें।
    }

journal.cli.doctor.facet.no.active = हाल के दिनों में कोई सक्रिय खंड नहीं है।

journal.cli.doctor.facet.routed = { $active_quantity ->
        [one] { $since } से { $active } सक्रिय खंड में से { $routed } को किसी पहलू में रखा गया।
       *[other] { $since } से { $active } सक्रिय खंड में से { $routed } को किसी पहलू में रखा गया।
    }

journal.cli.doctor.facet.unrouted = { $active_quantity ->
        [one] { $since } से { $active } सक्रिय खंड में से { $unrouted } { $unrouted_quantity ->
        [one] को किसी पहलू में नहीं रखा गया
       *[other] को किसी पहलू में नहीं रखा गया
    }।
       *[other] { $since } से { $active } सक्रिय खंड में से { $unrouted } { $unrouted_quantity ->
        [one] को किसी पहलू में नहीं रखा गया
       *[other] को किसी पहलू में नहीं रखा गया
    }।
    }

journal.cli.doctor.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }{ $brand } की जाँच चलाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent }{ $help_option }{ $help_gap }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $indent }{ $verbose_option }{ $verbose_gap }हर जाँच का नतीजा दिखाएँ{ $line_break }{ $indent }{ $json_option }{ $json_gap }टेक्स्ट की जगह JSON दें{ $line_break }{ $indent }{ $jsonl_option }{ $jsonl_gap }टेक्स्ट की जगह हर लाइन पर एक JSON इवेंट दें{ $line_break }{ $indent }{ $port_option }{ $port_gap }जाँचने के लिए पोर्ट (डिफ़ॉल्ट: { $port }){ $line_break }{ $indent }{ $readiness_option }{ $readiness_gap }सेटअप की तैयारी की सभी जाँचें चलाएँ{ $line_break }{ $line_break }अगर '{ $command }' उपलब्ध नहीं है, तो इस सोर्स चेकआउट से नेटिव doctor बनाएँ:{ $line_break }{ $build_command }

journal.cli.doctor.holds.partition = रोक पर रखा गया पार्टिशन { $partition }

journal.cli.doctor.holds.partition.stopped = जर्नल बंद होने के वक्त पार्टिशन { $partition } चल रहा था। अगली शुरुआत पर जर्नल इसे तब तक रोककर रखता है जब तक इसके प्रोसेस खत्म नहीं हो जाते।

journal.cli.doctor.holds.record.empty = रिकॉर्ड की फ़ाइल खाली है।

journal.cli.doctor.holds.record.filename = स्कोप डायरेक्टरी में पार्टिशन की फ़ाइल का नाम अमान्य है। जर्नल फिर भी इसे काम के रिकॉर्ड के रूप में पढ़ता है।

journal.cli.doctor.holds.record.invalid = रिकॉर्ड का फ़ॉर्मैट नहीं पढ़ा जा सका: { $error }

journal.cli.doctor.holds.record.stray = स्कोप डायरेक्टरी में एक प्रविष्टि है जो रिकॉर्ड नहीं है।

journal.cli.doctor.holds.record.unreadable = रिकॉर्ड नहीं पढ़ा जा सका: { $error }

journal.cli.doctor.holds.remove = { $path } हटाएँ: इसमें कुछ भी रुका नहीं है।

journal.cli.doctor.holds.scope.unknown = स्कोप डायरेक्टरी का फ़ॉर्मैट पहचाना नहीं गया। जर्नल फिर भी इसमें दर्ज किसी भी काम को रोककर रखता है।

journal.cli.doctor.holds.scope.unreadable = स्कोप डायरेक्टरी की सूची नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.holds.stray = कार्य कतार के in-flight पाथ में एक ऐसी प्रविष्टि है जो डायरेक्टरी नहीं है।

journal.cli.doctor.holds.unreadable = चल रहे कामों की रोक वाली डायरेक्टरी की सूची नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.index.fix.checking = खोज इसकी जाँच खुद कर रही है। नुकसान की पुष्टि होने पर इंडेक्स फिर बनाएगी। विवरण के लिए { $command } चलाएँ।

journal.cli.doctor.index.fix.deletions = खोज इन्हें हटाने की कोशिश जारी रखती है। विवरण के लिए { $command } चलाएँ।

journal.cli.doctor.index.fix.errors = { $command } चलाएँ और उसमें आई त्रुटियाँ जाँचें।

journal.cli.doctor.index.fix.failed.files = खोज अपनी रोज़ की जाँच के दौरान इन अपडेट की फिर कोशिश करती है। विवरण के लिए { $command } चलाएँ।

journal.cli.doctor.index.fix.failed.work = खोज हर घंटे इस काम की फिर कोशिश करती है। विवरण के लिए { $command } चलाएँ।

journal.cli.doctor.index.fix.full = { $command } चलाएँ।

journal.cli.doctor.index.fix.rebuild = नुकसान की पुष्टि होने पर खोज आपके जर्नल से अपना इंडेक्स फिर बनाती है। समस्या बनी रहे तो { $command } चलाएँ।

journal.cli.doctor.index.fix.reset = { $command } चलाएँ।

journal.cli.doctor.index.fix.upgrade = { $brand } को नए वर्शन में अपडेट करें।

journal.cli.doctor.index.fix.warnings = { $command } चलाएँ और उसमें आई चेतावनियाँ जाँचें।

journal.cli.doctor.journal.absent = कोई स्थानीय जर्नल नहीं है

journal.cli.doctor.journal.caught.up.backlog.unavailable = पूरी जानकारी नहीं मिल सकी। बाकी काम की जानकारी नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.journal.caught.up.chronicle.entry.unavailable = पूरी जानकारी नहीं मिल सकी। chronicle की प्रविष्टि नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.journal.caught.up.chronicle.unavailable = पूरी जानकारी नहीं मिल सकी। chronicle नहीं पढ़ा जा सका: { $error }

journal.cli.doctor.journal.caught.up.configs.unavailable = पूरी जानकारी नहीं मिल सकी। रोज़ की कॉन्फ़िगरेशन नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.journal.caught.up.coverage.unavailable = { $day } को कौन से दैनिक काम शामिल थे, पता नहीं चला: { $error }

journal.cli.doctor.journal.caught.up.definitions.unavailable = पूरी जानकारी नहीं मिल सकी। दैनिक प्रोसेसिंग की परिभाषाएँ नहीं मिलीं: { $error }

journal.cli.doctor.journal.caught.up.facets.day.unavailable = पूरी जानकारी नहीं मिल सकी। { $day } के लिए सक्रिय पहलुओं की जाँच नहीं हो सकी: { $error }

journal.cli.doctor.journal.caught.up.facets.unavailable = पूरी जानकारी नहीं मिल सकी। पहलू नहीं पढ़े जा सके: { $error }

journal.cli.doctor.journal.caught.up.inspect = रुके हुए काम और खर्च की कोई पुष्टि देखने के लिए स्थिति खोलें। किसी पुराने दिन की प्रोसेसिंग फिर करें ताकि उसे आज के बाद प्राथमिकता मिले।

journal.cli.doctor.journal.caught.up.inventory.fix = रुका हुआ काम और उसका अगला कदम देखने के लिए स्थिति खोलें।

journal.cli.doctor.journal.caught.up.inventory.unavailable = पूरे जर्नल की जाँच उपलब्ध नहीं है: { $error }

journal.cli.doctor.journal.caught.up.inventory.waiting = पूरे जर्नल की जाँच का नतीजा अभी तक नहीं आया।

journal.cli.doctor.journal.caught.up.outside.backlog = { $day } का दैनिक काम हाल के बाकी काम में शामिल नहीं है।

journal.cli.doctor.journal.caught.up.repair = { $doctor_command } फिर चलाएँ। समस्या बनी रहे तो अपने जर्नल के लॉग देखें।

journal.cli.doctor.journal.caught.up.unit.identity = { $day } के लिए दैनिक काम की फ़ाइल { $file_name } नहीं पढ़ी जा सकी। रिकॉर्ड की पहचान उसके पाथ से मेल नहीं खाती।

journal.cli.doctor.journal.caught.up.unit.invalid = पूरी जानकारी नहीं मिल सकी। { $day } के लिए दैनिक काम की फ़ाइल { $file_name } का फ़ॉर्मैट गलत है: { $source }

journal.cli.doctor.journal.caught.up.unit.unreadable = पूरी जानकारी नहीं मिल सकी। { $day } के लिए दैनिक काम की फ़ाइल { $file_name } नहीं पढ़ी जा सकी: { $source }

journal.cli.doctor.journal.caught.up.unit.version = { $day } के लिए दैनिक काम की फ़ाइल { $file_name } नहीं पढ़ी जा सकी। रिकॉर्ड का वर्शन { $version } समर्थित नहीं है।

journal.cli.doctor.journal.caught.up.units.entry.unavailable = पूरी जानकारी नहीं मिल सकी। { $day } के लिए दैनिक काम की प्रविष्टि नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.journal.caught.up.units.unavailable = पूरी जानकारी नहीं मिल सकी। { $day } के लिए दैनिक कामों की डायरेक्टरी नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.journal.dir.writable.move = { $path } की जगह बदलें या उसे हटाएँ, फिर दोबारा चलाएँ।

journal.cli.doctor.journal.dir.writable.not.directory = जर्नल का पाथ मौजूद है, पर वह डायरेक्टरी नहीं है: { $path }

journal.cli.doctor.journal.dir.writable.parent.unwritable = जर्नल की डायरेक्टरी नहीं है। ऊपर की सबसे नज़दीकी मौजूदा डायरेक्टरी में लिखा नहीं जा सकता: { $path }

journal.cli.doctor.journal.dir.writable.parent.writable = जर्नल की डायरेक्टरी नहीं है। मूल डायरेक्टरी { $path } में लिखा जा सकता है।

journal.cli.doctor.journal.dir.writable.unwritable = जर्नल की डायरेक्टरी में लिखा नहीं जा सकता: { $path }

journal.cli.doctor.journal.dir.writable.writable = जर्नल की डायरेक्टरी में लिखा जा सकता है: { $path }

journal.cli.doctor.journal.sources.readable.healthy = पिछली जाँच में कोई ऐसा दिन नहीं मिला जिसका डेटा पढ़ा न जा सके।

journal.cli.doctor.journal.sources.readable.inspect.folders = ऊपर बताए गए दिनों के फ़ोल्डर जाँचें। जर्नल उसी दिन की प्रोसेसिंग कर सकता है जिसके फ़ोल्डर का नाम कैलेंडर की तारीख है।

journal.cli.doctor.journal.sources.readable.repair.files = ऊपर बताई गई फ़ाइल ठीक करें, फिर सूची में दिए हर बीत चुके दिन के लिए { $reprocess_command } चलाएँ।

journal.cli.doctor.journal.sources.readable.reprocess = सूची में दिए हर बीत चुके दिन के लिए { $reprocess_command } चलाएँ।

journal.cli.doctor.journal.sources.readable.stats.invalid = जाँच नहीं हो सकी। आँकड़े पढ़े नहीं जा सकते।

journal.cli.doctor.journal.sources.readable.stats.missing = जाँच नहीं हो सकी। पढ़ने के लिए आँकड़े नहीं हैं।

journal.cli.doctor.journal.sources.readable.stats.predates = जाँच नहीं हो सकी। आँकड़े इस वर्शन से पुराने हैं।

journal.cli.doctor.launchd.stale.plist.absent = launchd plist मौजूद नहीं

journal.cli.doctor.launchd.stale.plist.arguments.missing = plist में { $plist_argument } नहीं है।

journal.cli.doctor.launchd.stale.plist.invalid = plist का फ़ॉर्मैट नहीं पढ़ा जा सका: { $plist_error }: { $error }

journal.cli.doctor.launchd.stale.plist.repair.managed = यह पुरानी plist हटाने के लिए { $uninstall_command } चलाएँ, फिर जर्नल ऐप खोलें

journal.cli.doctor.launchd.stale.plist.repair.manual = { $path } की जाँच करें और अगर पक्का न हो कि इसे किसने बनाया, तो वहीं रहने दें; { $uninstall_command } सिर्फ़ अपेक्षित फ़ॉर्मैट वाली सामान्य XML plist हटाता है

journal.cli.doctor.launchd.stale.plist.target.exists = launchd plist का लक्ष्य मौजूद है ({ $path })।

journal.cli.doctor.launchd.stale.plist.target.missing = plist जिस प्रोग्राम की ओर इशारा करती है, वह मौजूद नहीं है: { $path }

journal.cli.doctor.local.bin.solstone.reachable.file.invalid = { $path } कोई फ़ाइल नहीं है।

journal.cli.doctor.local.bin.solstone.reachable.file.missing = { $path } मौजूद नहीं है।

journal.cli.doctor.local.bin.solstone.reachable.path.absent = { $brand }, { $path_variable } में नहीं है।

journal.cli.doctor.local.bin.solstone.reachable.path.mismatch = { $path_variable } में { $brand } का पाथ { $resolved } है। अपेक्षित पाथ { $expected } था।

journal.cli.doctor.local.bin.solstone.reachable.path.ready = { $wrapper_path }, { $path_variable } में { $path } पर है।

journal.cli.doctor.local.bin.solstone.reachable.path.repair = { $path_variable } में { $bin_dir } को पहले रखें या मैनेज किए गए रैपर का लक्ष्य बदलने के लिए { $setup_command } चलाएँ।

journal.cli.doctor.local.bin.solstone.reachable.symlink.ready = { $wrapper_path } एक सिमलिंक है, जो { $path } पर { $path_variable } वाले { $brand } तक जाता है।

journal.cli.doctor.local.bin.solstone.reachable.windows.path.priority = अपने { $path_variable } में { $install_dir } को { $other_dir } से पहले रखें।

journal.cli.doctor.local.bin.solstone.reachable.windows.ready = { $brand }, { $path_variable } में { $path } पर है।

journal.cli.doctor.local.bin.solstone.reachable.windows.repair = { $executable } वापस पाने के लिए जर्नल फिर से इंस्टॉल करें।

journal.cli.doctor.local.bin.solstone.reachable.windows.terminal = नई टर्मिनल विंडो खोलें और फिर कोशिश करें। { $brand } तब भी न मिले तो जर्नल फिर से इंस्टॉल करें।

journal.cli.doctor.local.bin.solstone.reachable.wrapper.install = मैनेज किया गया { $brand } रैपर इंस्टॉल करने के लिए { $setup_command } चलाएँ।

journal.cli.doctor.orphan.pdf.found = { $quantity ->
        [one] { $count } मूल PDF प्रति के दस्तावेज़ का टेक्स्ट पढ़ने योग्य नहीं है: { $paths }
       *[other] { $count } मूल PDF प्रतियों के दस्तावेज़ का टेक्स्ट पढ़ने योग्य नहीं है: { $paths }
    }

journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable = chronicle डायरेक्टरी उपलब्ध नहीं है

journal.cli.doctor.orphan.segment.pdf.clear = सभी मूल PDF प्रतियों के दस्तावेज़ का टेक्स्ट पढ़ा जा सकता है।

journal.cli.doctor.orphan.segment.pdf.repair = मूल PDF के पास पढ़ने योग्य { $transcript_file } जोड़ें, फिर { $doctor_command } दोबारा चलाएँ।

journal.cli.doctor.package.executable.parent = चलने वाली फ़ाइल की मूल डायरेक्टरी नहीं है।

journal.cli.doctor.package.layout = प्रोग्राम फ़ाइल की डायरेक्टरी { $directory } से पैकेज किए प्रोसेसिंग कामों के रूट नहीं मिले।{ $newline }ऊपर की जाँची गई डायरेक्टरी { $ancestor }{ $newline }संभावित site-packages: { $site }{ $newline }संभावित सोर्स चेकआउट ({ $pyproject } + { $git_dir }): { $checkout }{ $newline }इंस्टॉलेशन संरचना की share पहचान { $bundle }, { $layout }, { $template }: { $install }{ $newline }संभावित Apple बंडल { $journal_payload }: { $embedded }

journal.cli.doctor.package.missing = इंस्टॉलेशन रूट { $root } में { $path } डायरेक्टरी नहीं है।

journal.cli.doctor.package.none = कोई नहीं

journal.cli.doctor.package.target = { $newline }Cargo की लक्ष्य डायरेक्टरी { $target } किसी सोर्स चेकआउट के अंदर नहीं है। वहाँ बना बाइनरी पेलोड नहीं ढूँढ सकता। { $target_env } को सोर्स चेकआउट के अंदर रखें।

journal.cli.doctor.package.unavailable = चलने वाली फ़ाइल की डायरेक्टरी { $directory } से साथ दिए प्रोसेसिंग के कामों की रूट डायरेक्टरी नहीं मिलीं।

journal.cli.doctor.parakeet.coreml.configured = parakeet की जाँच विफल: इंस्टॉल किया गया कैश { $installed }, सेट किए गए { $configured } से मेल नहीं खाता।

journal.cli.doctor.parakeet.coreml.digest = parakeet की जाँच विफल: { $file } का डाइजेस्ट मेल नहीं खाता। अपेक्षित { $expected }, मिला { $found }।

journal.cli.doctor.parakeet.coreml.failed = parakeet की जाँच विफल: { $error }

journal.cli.doctor.parakeet.coreml.missing = parakeet की जाँच विफल: ज़रूरी फ़ाइल नहीं मिली: { $file }

journal.cli.doctor.parakeet.coreml.missing.error = parakeet की जाँच विफल: ज़रूरी फ़ाइल नहीं मिली: { $file }: { $error }

journal.cli.doctor.parakeet.coreml.sentinel = parakeet की जाँच विफल: { $path } पर तैयारी दर्शाने वाली फ़ाइल तैयार नहीं है।

journal.cli.doctor.parakeet.coreml.size = parakeet की जाँच विफल: { $file } का आकार मेल नहीं खाता। अपेक्षित { $expected }, मिला { $found }।

journal.cli.doctor.parakeet.coreml.unreadable = parakeet की जाँच विफल: { $file } नहीं पढ़ा जा सका: { $error }

journal.cli.doctor.parakeet.cpp.executable = { $parakeet_cpp } की जाँच विफल: { $name } को { $path } पर चलाया नहीं जा सकता।

journal.cli.doctor.parakeet.cpp.missing = { $parakeet_cpp } की जाँच विफल: { $path } पर { $name } नहीं मिला।

journal.cli.doctor.parakeet.cpp.model = { $parakeet_cpp } की जाँच विफल: { $path } पर मॉडल नहीं मिला।

journal.cli.doctor.parakeet.cpp.pin = { $parakeet_cpp } के पिन में { $key } नहीं है।

journal.cli.doctor.parakeet.cpp.platform = { $parakeet_cpp }, { $os }/{ $arch } पर समर्थित नहीं है।

journal.cli.doctor.parakeet.cpp.stt.ready.backend.not.selected = सेट किया गया बैकएंड { $backend_name } से अलग है। यह जाँच लागू नहीं होती।

journal.cli.doctor.parakeet.cpp.stt.ready.binary.unavailable = { $backend_name } बाइनरी शुरू नहीं हो सकता।

journal.cli.doctor.parakeet.cpp.stt.ready.install = { $backend_name } तैयार नहीं है: { $provider_command } से वाक् मॉडल डाउनलोड करें, या साथ आने वाला सहायक प्रोग्राम न होने पर जर्नल फिर से इंस्टॉल करें

journal.cli.doctor.parakeet.cpp.stt.ready.online = { $backend_name } तैयार है (सहायक प्रोग्राम और मॉडल हस्ताक्षर वाले पैकेज से मेल खाते हैं, सहायक प्रोग्राम पहुँच में है)।

journal.cli.doctor.parakeet.cpp.stt.ready.ready = { $backend_name } तैयार है (साथ आने वाला सहायक प्रोग्राम मौजूद है, मॉडल इंस्टॉल है, सहायक प्रोग्राम पहुँच में है)।

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.install = { $runtime_file } देने वाला सिस्टम { $openmp } रनटाइम इंस्टॉल करें, फिर { $doctor_command } दोबारा चलाएँ।

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.unavailable = { $backend_name } शुरू नहीं हो सकता: { $openmp } रनटाइम उपलब्ध नहीं है ({ $runtime_file })।

journal.cli.doctor.parakeet.cpp.stt.ready.unsupported = { $backend_name } सिर्फ़ Linux और Windows पर समर्थित है।

journal.cli.doctor.parakeet.helper.missing = { $parakeet } सहायक प्रोग्राम से संपर्क नहीं: आपका जर्नल चल रहा है, पर सहायक प्रोग्राम नहीं

journal.cli.doctor.parakeet.helper.offline = { $parakeet } सहायक प्रोग्राम से संपर्क नहीं हो सका: आपका जर्नल नहीं चल रहा है

journal.cli.doctor.parakeet.helper.phase = { $parakeet } सहायक प्रोग्राम से संपर्क नहीं हो सका: जर्नल अपनी स्थिति { $phase } बता रहा है

journal.cli.doctor.parakeet.helper.phase.checking = { $parakeet } सहायक प्रोग्राम से संपर्क नहीं: जर्नल अपनी स्थिति checking बता रहा है

journal.cli.doctor.parakeet.helper.start = { $parakeet } सहायक प्रोग्राम से संपर्क नहीं हो सका; अपना जर्नल शुरू करें: { $start_command }

journal.cli.doctor.parakeet.helper.status.unreachable = { $cause ->
    [absent] { $parakeet } सहायक प्रोग्राम तक पहुँच नहीं: कोई कनेक्शन स्वीकार नहीं कर रहा
    [unknown] { $parakeet } सहायक प्रोग्राम तक पहुँच नहीं: पता नहीं कोई कनेक्शन स्वीकार कर रहा है या नहीं
    [runtime] { $parakeet } सहायक प्रोग्राम तक पहुँच नहीं: कोई जवाब नहीं मिला
    [timeout] { $parakeet } सहायक प्रोग्राम तक पहुँच नहीं: जवाब में देर लगी
   *[transport] { $parakeet } सहायक प्रोग्राम तक पहुँच नहीं: कनेक्शन टूट गया
}

journal.cli.doctor.parakeet.helper.unreachable = { $parakeet } सहायक प्रोग्राम से संपर्क नहीं हो सका: { $error }

journal.cli.doctor.parakeet.reinstall = जर्नल फिर से इंस्टॉल करें।

journal.cli.doctor.path.repair = { $path } का स्वामित्व या अनुमतियाँ ठीक करें।

journal.cli.doctor.platform.unsupported = { $platform } पर समर्थित नहीं है

journal.cli.doctor.progress.check = { $seconds } सेकंड: { $name } की जाँच जारी है

journal.cli.doctor.progress.hash = { $seconds } सेकंड: { $member } का सत्यापन जारी है, { $total } { $megabytes } में से { $hashed }

journal.cli.doctor.search.log.finished = खोज की आखिरी पूरी हुई जाँच नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.search.log.unavailable = खोज इंडेक्स की स्थिति उपलब्ध नहीं है: { $error }

journal.cli.doctor.search.log.work = खोज के कामों की सूची नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.sense.dispatch.capped.reason = पिछले सफल हैंडलर सिंक के बाद से Sense से काम भेजने में कम से कम 99 त्रुटियाँ। सबसे हाल की वजह: { $reason }

journal.cli.doctor.sense.dispatch.capped.unknown = पिछले सफल हैंडलर सिंक के बाद से Sense से काम भेजने में कम से कम 99 त्रुटियाँ। सबसे हाल की वजह उपलब्ध नहीं है।

journal.cli.doctor.sense.dispatch.clear = पिछले सफल हैंडलर सिंक के बाद से Sense से काम भेजने में कोई त्रुटि नहीं हुई।

journal.cli.doctor.sense.dispatch.count.invalid = Sense की स्थिति अधूरी है। काम भेजने की त्रुटियों की मान्य गैर-ऋणात्मक गिनती नहीं है।

journal.cli.doctor.sense.dispatch.count.out.of.range = Sense की स्थिति अधूरी है। काम भेजने की त्रुटियों की गिनती समर्थित सीमा से बाहर है।

journal.cli.doctor.sense.dispatch.errors.reason = { $quantity ->
        [one] पिछले सफल हैंडलर सिंक के बाद से Sense से काम भेजने में { $count } त्रुटि। सबसे हाल की वजह: { $reason }
       *[other] पिछले सफल हैंडलर सिंक के बाद से Sense से काम भेजने में { $count } त्रुटियाँ। सबसे हाल की वजह: { $reason }
    }

journal.cli.doctor.sense.dispatch.errors.unknown = { $quantity ->
        [one] पिछले सफल हैंडलर सिंक के बाद से Sense से काम भेजने में { $count } त्रुटि। सबसे हाल की वजह उपलब्ध नहीं है।
       *[other] पिछले सफल हैंडलर सिंक के बाद से Sense से काम भेजने में { $count } त्रुटियाँ। सबसे हाल की वजह उपलब्ध नहीं है।
    }

journal.cli.doctor.sense.dispatch.unreachable = { $cause ->
    [absent] Sense से काम भेजने की स्थिति की पुष्टि नहीं हुई: कोई प्रोसेस कनेक्शन स्वीकार नहीं कर रहा।
    [unknown] Sense से काम भेजने की स्थिति की पुष्टि नहीं हुई: पता नहीं कि कोई प्रोसेस कनेक्शन स्वीकार कर रहा है या नहीं।
    [runtime] Sense से काम भेजने की स्थिति की पुष्टि नहीं हुई: कोई जवाब नहीं मिला।
    [timeout] Sense से काम भेजने की स्थिति की पुष्टि नहीं हुई: जवाब के लिए तय समय पूरा हो गया।
   *[transport] Sense से काम भेजने की स्थिति की पुष्टि नहीं हुई: कनेक्शन टूट गया।
}

journal.cli.doctor.service.absent = कोई स्थानीय जर्नल सेवा नहीं है

journal.cli.doctor.service.conflict.warning = अपने जर्नल में बदलाव करने से पहले macOS सुपरवाइज़र के टकराव की चेतावनी हल करें

journal.cli.doctor.service.crash.list = बार-बार क्रैश: { $services }

journal.cli.doctor.service.identity.repair = सेवा फिर से इंस्टॉल करने के लिए { $setup_command } चलाएँ।

journal.cli.doctor.service.identity.repair.force = सेवा अपडेट करने के लिए इसी इंस्टॉलेशन से { $setup_command } चलाएँ।

journal.cli.doctor.service.identity.target.absent = सेवा यूनिट का फ़ॉर्मैट गलत है। { $path } में चलाने के लिए कोई प्रोग्राम नहीं है।

journal.cli.doctor.service.identity.target.current = सेवा का लक्ष्य मौजूदा इंस्टॉलेशन से मेल खाता है: { $raw } -> { $path }

journal.cli.doctor.service.identity.target.mismatch = सेवा का लक्ष्य मेल नहीं खाता: { $raw } का पाथ { $resolved } है। अपेक्षित पाथ { $expected } था।

journal.cli.doctor.service.identity.windows.current = सेवा का लक्ष्य मौजूदा इंस्टॉलेशन से मेल खाता है: { $command }

journal.cli.doctor.service.identity.windows.mismatch = सेवा का लक्ष्य मेल नहीं खाता: { $mismatch }

journal.cli.doctor.service.registration.unreadable = जर्नल सेवा का रजिस्ट्रेशन नहीं पढ़ा जा सका: { $reason }

journal.cli.doctor.service.restart.attempts = { $quantity ->
        [one] { $name } (दोबारा शुरू करने की { $attempts } कोशिश)
       *[other] { $name } (दोबारा शुरू करने की { $attempts } कोशिशें)
    }

journal.cli.doctor.service.running.logs = { $logs_command } चलाएँ।

journal.cli.doctor.service.running.pid.invalid = जाँच के चाइल्ड प्रोसेस का PID, प्रोसेस ग्रुप ID की सीमा में नहीं आता।

journal.cli.doctor.service.running.registration.no.reader = सेवा का रजिस्ट्रेशन पढ़ने वाला कोई घटक नहीं है।

journal.cli.doctor.service.running.restart = { $restart_command } चलाएँ। समस्या बनी रहे तो { $logs_command } चलाएँ।

journal.cli.doctor.service.running.running = जर्नल सेवा चल रही है।

journal.cli.doctor.service.running.start = { $start_command } चलाएँ।

journal.cli.doctor.service.running.stopped = सेवा इंस्टॉल है, पर चल नहीं रही।

journal.cli.doctor.service.running.unit.failed = जर्नल की सेवा यूनिट विफल है।

journal.cli.doctor.service.running.unreachable = { $cause ->
    [absent] स्थिति नहीं मिली: कोई प्रोसेस कनेक्शन स्वीकार नहीं कर रहा।
    [unknown] स्थिति नहीं मिली: पता नहीं कि कोई प्रोसेस कनेक्शन स्वीकार कर रहा है या नहीं।
    [runtime] स्थिति नहीं मिली: कोई जवाब नहीं मिला।
    [timeout] स्थिति नहीं मिली: जवाब के लिए तय समय पूरा हो गया।
   *[transport] स्थिति नहीं मिली: कनेक्शन टूट गया।
}

journal.cli.doctor.skill.state.checkout.required = कमांड के रास्ते बताने वाली स्किल की स्थिति सिर्फ़ सोर्स चेकआउट से उपलब्ध है।

journal.cli.doctor.skill.state.directories.missing = कमांड के रास्ते बताने वाली स्किल की डायरेक्टरियाँ उपलब्ध नहीं हैं।

journal.cli.doctor.skill.state.install = { $skills_command } चलाएँ।

journal.cli.doctor.skill.state.link.foreign = { $skill } किसी और जगह { $path } की ओर इशारा करता है।

journal.cli.doctor.skill.state.link.missing = { $path } पर { $skill } नहीं मिला।

journal.cli.doctor.skill.state.link.stale = { $path } पर कमांड के रास्ते बताने वाली स्किल का लिंक पुराना है।

journal.cli.doctor.skill.state.links.ready = कमांड के रास्ते बताने वाली स्किल { $brand } और journal इंस्टॉल और अपडेट हैं।

journal.cli.doctor.source.default = डिफ़ॉल्ट

journal.cli.doctor.sources.days.more = { $days }, और { $more }

journal.cli.doctor.sources.fold.failed = { $quantity ->
        [one] { $count } दिन की प्रोसेसिंग पूरी नहीं हुई ({ $days })।
       *[other] { $count } दिन की प्रोसेसिंग पूरी नहीं हुई ({ $days })।
    }

journal.cli.doctor.sources.statistics.refresh = { $command } चलाएँ। समस्या बनी रहे तो अपने जर्नल के लॉग देखें।

journal.cli.doctor.sources.statistics.stale = जाँच नहीं हो सकी। आँकड़े { $hours } घंटे पुराने हैं।

journal.cli.doctor.sources.unreadable = { $quantity ->
        [one] { $count } दिन की जाँच नहीं हो सकी ({ $days })।
       *[other] { $count } दिन की जाँच नहीं हो सकी ({ $days })।
    }

journal.cli.doctor.sources.unreadable.cause = { $quantity ->
        [one] { $count } दिन की जाँच नहीं हो सकी ({ $days }): { $day }: { $cause }
       *[other] { $count } दिन की जाँच नहीं हो सकी ({ $days }): { $day }: { $cause }
    }

journal.cli.doctor.sources.unreadable.undated = { $quantity ->
        [one] { $count } दिन की जाँच नहीं हो सकी ({ $days }): उस दिन: { $cause }
       *[other] { $count } दिन की जाँच नहीं हो सकी ({ $days }): उस दिन: { $cause }
    }

journal.cli.doctor.speakers.installation.app = { $speakers_name } का इंस्टॉलेशन अधूरा है ({ $detail })। इसे ठीक करने के लिए जर्नल ऐप फिर से इंस्टॉल करें।

journal.cli.doctor.speakers.installation.journal = { $speakers_name } का इंस्टॉलेशन अधूरा है ({ $detail })। इसे ठीक करने के लिए जर्नल फिर से इंस्टॉल करें।

journal.cli.doctor.speakers.ready = { $command } का इंस्टॉलेशन तैयार है

journal.cli.doctor.speakers.reinstall.app = जर्नल ऐप फिर से इंस्टॉल करें।

journal.cli.doctor.speakers.unavailable = { $command } का इंस्टॉलेशन उपलब्ध नहीं है

journal.cli.doctor.status.error = ERROR

journal.cli.doctor.status.fail = FAIL

journal.cli.doctor.status.ok = OK

journal.cli.doctor.status.skip = SKIP

journal.cli.doctor.status.warn = WARN

journal.cli.doctor.storage.inspection.log = स्टोरेज की निजता: { $error }

journal.cli.doctor.storage.privacy.choice = मुमकिन है कि इस कंप्यूटर के दूसरे खातों से आपका जर्नल पढ़ा जा सके। इस ड्राइव पर उसका फ़ोल्डर निजी नहीं किया जा सका। आप जर्नल इसी ड्राइव पर रख सकते हैं या किसी ऐसी ड्राइव पर ले जा सकते हैं जो फ़ोल्डर निजी रखती है। इसी ड्राइव पर रखने का विकल्प अपने जर्नल के स्थिति पेज पर चुनें।

journal.cli.doctor.summary = { $total_quantity ->
        [one] doctor: { $total } जाँच, { $failed } विफल, { $warnings } { $warning_quantity ->
        [one] चेतावनी
       *[other] चेतावनियाँ
    }, { $skipped } छोड़ी गईं, { $errors } { $error_quantity ->
        [one] त्रुटि
       *[other] त्रुटियाँ
    }
       *[other] doctor: { $total } जाँच, { $failed } विफल, { $warnings } { $warning_quantity ->
        [one] चेतावनी
       *[other] चेतावनियाँ
    }, { $skipped } छोड़ी गईं, { $errors } { $error_quantity ->
        [one] त्रुटि
       *[other] त्रुटियाँ
    }
    }

journal.cli.doctor.supervisor.conflict.clear = macOS सुपरवाइज़र में कोई टकराव नहीं (नेटिव जाँच में सिर्फ़ बाहरी लॉन्चर देखे गए। कोई दूसरा KeepAlive लॉन्चर नहीं मिला)।

journal.cli.doctor.supervisor.conflict.repair = { $quantity ->
        [one] { $app_path } को चलाने वाला बाहरी लॉन्चर हटाएँ: { $commands }। फिर { $doctor_command } दोबारा चलाएँ।
       *[other] { $app_path } को चलाने वाले बाहरी लॉन्चर हटाएँ: { $commands }। फिर { $doctor_command } दोबारा चलाएँ।
    }

journal.cli.doctor.supervisor.conflict.report = { $quantity ->
        [one] macOS सुपरवाइज़र में टकराव: { $count } बाहरी { $keep_alive } लॉन्चर का लक्ष्य { $app_path } है।
       *[other] macOS सुपरवाइज़र में टकराव: { $count } बाहरी { $keep_alive } लॉन्चरों का लक्ष्य { $app_path } है।
    }

journal.cli.doctor.supervisor.conflict.resolve = { $quantity ->
        [one] पहले macOS सुपरवाइज़र का टकराव सुलझाएँ। { $app_path } को चलाने वाला बाहरी लॉन्चर हटाएँ: { $commands }। फिर { $doctor_command } दोबारा चलाएँ।
       *[other] पहले macOS सुपरवाइज़र का टकराव सुलझाएँ। { $app_path } को चलाने वाले बाहरी लॉन्चर हटाएँ: { $commands }। फिर { $doctor_command } दोबारा चलाएँ।
    }

journal.cli.doctor.supervisor.conflict.unsupported = Windows पर समर्थित नहीं है

journal.cli.doctor.sync.directory.required = फ़्लैट डायरेक्टरी के नीचे की यह प्रविष्टि डायरेक्टरी नहीं है: { $path }

journal.cli.doctor.sync.entry.changed = जाँच के दौरान प्रविष्टि बदल गई: { $reason }

journal.cli.doctor.sync.entry.invalid = फ़्लैट डायरेक्टरी में अमान्य प्रविष्टि { $entry }: { $reason }

journal.cli.doctor.sync.entry.replaced = जाँच के दौरान बदल गई या गायब हो गई

journal.cli.doctor.sync.entry.unsafe = इंस्टॉलेशन: ध्यान देने की ज़रूरत{ $newline }आपके जर्नल में एक आइटम है जिसकी सुरक्षित जाँच नहीं हो सकती।{ $newline }विवरण में बताया गया आइटम अपने जर्नल के `{ $sync_folder }` फ़ोल्डर से बाहर ले जाएँ, फिर कोशिश करें।{ $newline }{ $newline }विवरण:{ $newline }path: { $path }{ $newline }type: { $entry_type }{ $newline }reason: { $reason }

journal.cli.doctor.sync.entry.unsafe.bytes = इंस्टॉलेशन: ध्यान देने की ज़रूरत{ $newline }आपके जर्नल में एक आइटम है जिसकी सुरक्षित जाँच नहीं हो सकती।{ $newline }विवरण में बताया गया आइटम अपने जर्नल के `{ $sync_folder }` फ़ोल्डर से बाहर ले जाएँ, फिर कोशिश करें।{ $newline }{ $newline }विवरण:{ $newline }path: { $path }{ $newline }type: { $entry_type }{ $newline }reason: { $reason }{ $newline }name bytes: { $bytes }

journal.cli.doctor.sync.entry.vanished = सूची पढ़ते हुए फ़्लैट डायरेक्टरी की एक प्रविष्टि गायब हो गई: { $path }

journal.cli.doctor.sync.file.required = फ़्लैट डायरेक्टरी की प्रविष्टि सामान्य फ़ाइल नहीं है: { $path }

journal.cli.doctor.sync.folder.full = इंस्टॉलेशन: ध्यान देने की ज़रूरत{ $newline }जर्नल में सुरक्षित जाँच के लिए बहुत ज़्यादा आइटम हैं।{ $newline }अपने जर्नल के `{ $sync_folder }` फ़ोल्डर के आइटम देखें। सिर्फ़ वे आइटम बाहर ले जाएँ जिनके बारे में आपको पता है कि वे वहाँ के नहीं हैं। 256 या कम बचने पर फिर कोशिश करें।{ $newline }{ $newline }विवरण:{ $newline }folder: { $folder }{ $newline }items found: 256 से ज़्यादा{ $newline }maximum checked: 256

journal.cli.doctor.sync.folder.unsafe = इंस्टॉलेशन: ध्यान देने की ज़रूरत{ $newline }आपके जर्नल के एक हिस्से की जाँच सुरक्षित ढंग से नहीं हो सकती।{ $newline }विवरण में दिया पाथ जाँचें। फिर कोशिश करने से पहले वह आपके जर्नल के अंदर का सामान्य फ़ोल्डर होना चाहिए जिसे आप खोल सकें।{ $newline }{ $newline }विवरण:{ $newline }path: { $path }{ $newline }reason: { $reason }

journal.cli.doctor.sync.heartbeat = इंस्टॉलेशन: ध्यान देने की ज़रूरत{ $newline }दूसरे रन के हाल में सक्रिय होने का संकेत मिला है।{ $newline }थोड़ी देर रुकें, फिर कोशिश करें।

journal.cli.doctor.sync.identity.changed = फ़्लैट डायरेक्टरी की पहचान बदल गई: { $path }

journal.cli.doctor.sync.io = { $path } के लिए { $operation } विफल रहा: { $reason }

journal.cli.doctor.sync.kind.blockdevice = ब्लॉक डिवाइस

journal.cli.doctor.sync.kind.characterdevice = कैरेक्टर डिवाइस

journal.cli.doctor.sync.kind.directory = डायरेक्टरी

journal.cli.doctor.sync.kind.fifo = नाम वाली पाइप

journal.cli.doctor.sync.kind.other = फ़ाइल सिस्टम का दूसरा ऑब्जेक्ट

journal.cli.doctor.sync.kind.regularfile = सामान्य फ़ाइल

journal.cli.doctor.sync.kind.socket = Unix सॉकेट

journal.cli.doctor.sync.kind.symlink = सिम्बॉलिक लिंक

journal.cli.doctor.sync.local = सिर्फ़ यह कंप्यूटर ({ $host })

journal.cli.doctor.sync.path.invalid = अमान्य फ़्लैट डायरेक्टरी पाथ { $path }: { $reason }

journal.cli.doctor.sync.peer.legacy = सिर्फ़ यह कंप्यूटर ({ $host }){ $newline }  आखिरी बार लिखने वाला दूसरा रन: { $writer } (पुराना कंप्यूटर { $prefix }...)

journal.cli.doctor.sync.peer.unknown = सिर्फ़ यह कंप्यूटर ({ $host }){ $newline }  आखिरी बार लिखने वाला दूसरा रन: { $writer } (सक्रिय होने के संकेत की पहचान नहीं हुई)

journal.cli.doctor.sync.peer.writer = सिर्फ़ यह कंप्यूटर ({ $host }){ $newline }  आखिरी बार लिखने वाला दूसरा रन: { $writer } (लिखने वाला { $prefix }..., रन { $run })

journal.cli.doctor.sync.reason.disappeared = जाँच के दौरान प्रविष्टि गायब हो गई

journal.cli.doctor.sync.reason.nonregular = सामान्य फ़ाइल नहीं है ({ $kind })

journal.cli.doctor.sync.reason.oversized = सामान्य फ़ाइल { $size } बाइट की है, सीमा { $limit } है

journal.cli.doctor.sync.reason.read = जाँच में मिली फ़ाइल नहीं पढ़ी जा सकी

journal.cli.doctor.sync.size = फ़्लैट डायरेक्टरी की प्रविष्टि पठन सीमा से बड़ी है: { $path } ({ $kind }) के { $size } बाइट, { $limit } की सीमा से ज़्यादा हैं।

journal.cli.doctor.sync.symlink = फ़्लैट डायरेक्टरी के नीचे की प्रविष्टि सिमलिंक है: { $path }

journal.cli.doctor.sync.unsupported = इंस्टॉलेशन: ध्यान देने की ज़रूरत{ $newline }इस प्लेटफ़ॉर्म पर सिंक की दोबारा जाँच उपलब्ध नहीं है।

journal.cli.doctor.sync.unverifiable = इंस्टॉलेशन: ध्यान देने की ज़रूरत{ $newline }शुरू होने की स्थिति की पुष्टि नहीं हो सकी।{ $newline }थोड़ी देर रुकें, फिर कोशिश करें।

journal.cli.doctor.sync.waiting = इंस्टॉलेशन: प्रतीक्षा जारी है{ $newline }दूसरे रन के हाल में सक्रिय होने का संकेत मिला है।{ $newline }{ $brand } ऐप यह जाँचने के लिए रुका है कि वह गतिविधि जारी है या नहीं। ऐप जल्द फिर जाँच करेगा।

journal.cli.doctor.task.pace.about.cap = एक काम देर से चल रहा है। तय समय की सीमा पार होने पर वह अपने आप रुक जाएगा। समस्या बनी रहे तभी कुछ करने की ज़रूरत है।

journal.cli.doctor.task.pace.healthy = काम तय रफ़्तार से चल रहे हैं

journal.cli.doctor.task.pace.status.unavailable = सुपरवाइज़र की स्थिति उपलब्ध नहीं है

journal.cli.doctor.task.queue.holds.absent = चलते या रोक पर रखे कामों के पार्टिशन का कोई रिकॉर्ड नहीं है।

journal.cli.doctor.task.queue.holds.clear = काम के सभी पार्टिशन रिकॉर्ड ठीक हैं।

journal.cli.doctor.tasks.duration = { $task } (तय { $limit } सेकंड में से { $seconds } सेकंड)

journal.cli.doctor.tasks.long = देर से चल रहा काम: { $tasks }

journal.cli.doctor.transcription.unretryable = { $quantity ->
        [one] { $count } रिकॉर्डिंग के लिए जर्नल अपने आप फिर कोशिश नहीं करेगा ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
       *[other] { $count } रिकॉर्डिंग के लिए जर्नल अपने आप फिर कोशिश नहीं करेगा ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
    }

journal.cli.doctor.unretryable.transcribe.input.clear = 0 रिकॉर्डिंग के लिए जर्नल अपने आप फिर कोशिश नहीं करेगा (handler: { $handler }, { $reason_key }: { $reason_code })

journal.cli.doctor.unretryable.transcribe.input.days.unreadable = chronicle के दिन नहीं पढ़े जा सके: { $error }

journal.cli.doctor.unretryable.transcribe.input.directory.unreadable = खंड की डायरेक्टरी { $path } नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.unretryable.transcribe.input.entry.unreadable = { $path } में खंड की प्रविष्टि नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.unretryable.transcribe.input.handler.missing = { $path } में प्रोसेसिंग रिकॉर्ड का handler फ़ील्ड नहीं है।

journal.cli.doctor.unretryable.transcribe.input.identity.invalid = { $path } में खंड की पहचान अमान्य है: { $error }

journal.cli.doctor.unretryable.transcribe.input.open = { $path } नहीं खोला जा सका: { $error }

journal.cli.doctor.unretryable.transcribe.input.read = { $path } नहीं पढ़ा जा सका: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.encoding = { $path } की पहली पंक्ति मान्य utf-8 नहीं है: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.json = { $path } की पहली पंक्ति मान्य json नहीं है: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.large = { $path } की पहली पंक्ति बाइट की सीमा से बड़ी है।

journal.cli.doctor.unretryable.transcribe.input.row.unavailable = { $path } की पहली पंक्ति पढ़ी नहीं जा सकी या वह बाइट की सीमा से बड़ी है।

journal.cli.doctor.unretryable.transcribe.input.scan.failed = पता नहीं चल सका कि जर्नल कितनी रिकॉर्डिंग के लिए अपने आप फिर कोशिश नहीं करेगा ({ $reason })।

journal.cli.doctor.unretryable.transcribe.input.segments.unreadable = { $day } के खंडों की सूची नहीं पढ़ी जा सकी: { $error }

journal.cli.doctor.usage.argument = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: अनपेक्षित आर्ग्युमेंट

journal.cli.doctor.usage.formats = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $json_flag } और { $jsonl_flag } साथ में इस्तेमाल नहीं हो सकते

journal.cli.doctor.usage.port = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $port_flag } के लिए पूर्णांक चाहिए

journal.cli.doctor.vad.contract = { $vad } सहायक चला, पर बंद stdin की अपेक्षित इस्तेमाल-सूचना नहीं दी (निकास कोड { $exit_code }): { $stderr }

journal.cli.doctor.vad.executable = { $vad } सहायक के लिए मौजूदा चलने वाली फ़ाइल नहीं मिली: { $error }

journal.cli.doctor.vad.layout = { $vad } सहायक की तलाश, चल रहे हस्ताक्षर वाले ऐप के पेलोड के बाहर है।

journal.cli.doctor.vad.loader = { $vad } सहायक { $library } लोड नहीं कर सका।

journal.cli.doctor.vad.missing = { $vad } सहायक की बाइनरी नहीं मिली: { $path }

journal.cli.doctor.vad.parent = { $vad } सहायक को ढूँढने के लिए मौजूदा चलने वाली फ़ाइल की मूल डायरेक्टरी नहीं है।

journal.cli.doctor.vad.probe.log = { $vad } सहायक की जाँच विफल रही: { $error }

journal.cli.doctor.vad.ready = { $vad } सहायक शुरू किया जा सकता है (बंद stdin की अपेक्षित इस्तेमाल-सूचना)।

journal.cli.doctor.vad.repair.install = जर्नल फिर से इंस्टॉल करें, फिर { $doctor_command } दोबारा चलाएँ।

journal.cli.doctor.vad.repair.install.app = जर्नल ऐप फिर से इंस्टॉल करें, फिर { $doctor_command } दोबारा चलाएँ।

journal.cli.doctor.vad.repair.restart = जर्नल दोबारा शुरू करें, फिर { $doctor_command } दोबारा चलाएँ। फिर समय सीमा पूरी हो जाए तो जर्नल फिर से इंस्टॉल करें।

journal.cli.doctor.vad.repair.restart.app = जर्नल ऐप दोबारा शुरू करें, फिर { $doctor_command } दोबारा चलाएँ। फिर समय सीमा पूरी हो जाए तो जर्नल ऐप फिर से इंस्टॉल करें।

journal.cli.doctor.vad.spawn = { $vad } सहायक चलाया नहीं जा सका: { $cause }

journal.cli.doctor.vad.timeout = { $vad } सहायक { $timeout } के भीतर बंद नहीं हुआ।

journal.cli.doctor.vad.unresolved = { $vad } सहायक का पाथ नहीं मिला: { $cause }

journal.cli.doctor.windows.onnx.helper = { $onnx } सहायक हस्ताक्षर वाले ऐप के पेलोड की घोषित फ़ाइल नहीं है।

journal.cli.doctor.windows.onnx.member = हस्ताक्षर वाला { $onnx } ऐप पेलोड { $member } स्वीकार नहीं करता: { $error }

journal.cli.doctor.windows.onnx.platform = { $windows } { $onnx } पैकेज की पुष्टि के लिए { $windows } रनटाइम चाहिए।

journal.cli.doctor.windows.onnx.verification = हस्ताक्षर वाले { $onnx } ऐप पेलोड की पुष्टि नहीं हो सकी: { $error }

journal.cli.doctor.windows.parakeet.executable = चल रहे जर्नल की प्रोग्राम फ़ाइल का पता नहीं चला: { $error }

journal.cli.doctor.windows.parakeet.layout = जर्नल की चल रही प्रोग्राम फ़ाइल पैकेज की bin डायरेक्टरी में नहीं है: { $path }

journal.cli.doctor.windows.parakeet.member = हस्ताक्षर वाला { $parakeet_name } ऐप पेलोड { $member } स्वीकार नहीं करता: { $error }

journal.cli.doctor.windows.parakeet.parent = चल रहे जर्नल की प्रोग्राम फ़ाइल की डायरेक्टरी नहीं है: { $path }

journal.cli.doctor.windows.parakeet.platform = Windows { $parakeet_name } पैकेज की पुष्टि के लिए Windows रनटाइम चाहिए।

journal.cli.doctor.windows.parakeet.root = पैकेज की bin डायरेक्टरी का पैकेज रूट नहीं है: { $path }

journal.cli.doctor.windows.parakeet.verification = हस्ताक्षर वाले { $parakeet_name } ऐप पेलोड की पुष्टि नहीं हो सकी: { $error }

journal.cli.host.arguments.invalid = { $command }: त्रुटि: अमान्य आर्ग्युमेंट

journal.cli.host.backfill.facet.ids.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }पहलुओं की सभी घोषणाओं में छूटे { $term } पहचानकर्ता भरें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_4 }भरे गए पहलू ID डिस्क पर लिखें (डिफ़ॉल्ट रूप से बिना बदलाव के चलाकर देखना){ $line_break }

journal.cli.host.backfill.facet.ids.solstone.journal.backfill.facet.ids.error = { $command_solstone_journal_backfill_facet_ids }: त्रुटि: { $error }

journal.cli.host.backfill.facet.ids.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.backfill.facets.applied = { $scanned_quantity ->
        [one] { $backfilled_quantity ->
        [one] { $scanned } पहलू की जाँच हुई। { $backfilled } पहलू के लिए छूटा ID भरा गया।
       *[other] { $scanned } पहलू की जाँच हुई। { $backfilled } पहलुओं के लिए छूटे ID भरे गए।
    }
       *[other] { $backfilled_quantity ->
        [one] { $scanned } पहलुओं की जाँच हुई। { $backfilled } पहलू के लिए छूटा ID भरा गया।
       *[other] { $scanned } पहलुओं की जाँच हुई। { $backfilled } पहलुओं के लिए छूटे ID भरे गए।
    }
    }

journal.cli.host.backfill.facets.dry = { $scanned_quantity ->
        [one] { $backfilled_quantity ->
        [one] बिना बदलाव के जाँच: { $scanned } पहलू देखा। { $backfilled } पहलू को ID चाहिए (लागू करने के लिए { $literal_commit } दें)।
       *[other] बिना बदलाव के जाँच: { $scanned } पहलू देखा। { $backfilled } पहलुओं को ID चाहिए (लागू करने के लिए { $literal_commit } दें)।
    }
       *[other] { $backfilled_quantity ->
        [one] बिना बदलाव के जाँच: { $scanned } पहलू देखे। { $backfilled } पहलू को ID चाहिए (लागू करने के लिए { $literal_commit } दें)।
       *[other] बिना बदलाव के जाँच: { $scanned } पहलू देखे। { $backfilled } पहलुओं को ID चाहिए (लागू करने के लिए { $literal_commit } दें)।
    }
    }

journal.cli.host.check.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }जर्नल के साथ दिए स्थानीय मॉडल चलाने की तैयारी का नतीजा।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }एजेंटों के लिए तैयारी का नतीजा { $term } में दें{ $line_break }

journal.cli.host.check.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.config.admit.rewrite.identity.admission = solstone journal config: पहचान स्वीकार नहीं हुई: { $error }

journal.cli.host.config.admit.rewrite.identity.owner = solstone journal config: पहचान का मालिक स्वीकार नहीं हुआ: { $error }

journal.cli.host.config.admit.rewrite.identity.root = solstone journal config: पहचान का रूट स्वीकार नहीं हुआ: { $error }

journal.cli.host.config.admit.rewrite.path = solstone journal config: जर्नल का पाथ स्वीकार नहीं हुआ: { $error }

journal.cli.host.config.corrupt.settings.file.at.path.couldn = { $path } पर आपकी सेटिंग्स फ़ाइल नहीं पढ़ी जा सकी। आपकी सेटिंग्स में कोई बदलाव नहीं हुआ। फ़ाइल ठीक करें या बैकअप से { $literal_1 } रीस्टोर करें, फिर कोशिश करें।

journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem = solstone journal config: फ़ाइल सिस्टम बदलकर ले जाने की अनुमति नहीं (फ़ाइल सिस्टम ID { $source_device } और { $target_device })। '{ $literal_1 }' से अपना जर्नल रोकें, जर्नल फ़ोल्डर की कॉपी नए पाथ पर रखें, { $literal_3 } इस्तेमाल करें और फिर '{ $literal_2 }' से जर्नल शुरू करें।

journal.cli.host.config.decide.move.requires.not.active.target = solstone journal config: { $literal_3 } के लिए लक्ष्य सक्रिय नहीं होना चाहिए। मौजूदा स्थिति { $current_state } है और लक्ष्य की स्थिति { $target_state } है। मान्य फ़्लैग: { $literal_1 }, { $literal_2 }

journal.cli.host.config.execute.already.set.path = solstone journal config: जर्नल पहले से { $path } पर सेट है

journal.cli.host.config.execute.before.mutation = solstone journal config: बदलाव से पहले रोका गया: { $error }

journal.cli.host.config.execute.warning.force.bypasses.confirmation.and = solstone journal config: चेतावनी: { $literal_1 } पुष्टि और लक्ष्य के सक्रिय होने की जाँच को छोड़ देता है

journal.cli.host.config.existing.target.move.target.already.exists.path = solstone journal config: जर्नल की नई जगह पहले से मौजूद है: { $path }

journal.cli.host.config.help = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_10 }सेट किया गया जर्नल पाथ और उसका स्रोत दिखाएँ{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_2 }इस इंस्टॉलेशन का जर्नल पाथ बदलें{ $line_break }

journal.cli.host.config.identity.root.from.current.executable = solstone journal config: { $error }

journal.cli.host.config.journal.path.contains.shell.active.character = solstone journal config: जर्नल के पाथ में ऐसा कैरेक्टर है जिसे शेल कमांड की तरह समझ सकता है: { $path }

journal.cli.host.config.journal.path.source.tree.fallback.path = solstone journal config: { $path } सोर्स ट्री के लिए रखा वैकल्पिक पाथ है, पर यह सोर्स चेकआउट नहीं है।

journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at = मूल जर्नल फ़ोल्डर पर सेवा दोबारा शुरू नहीं हो सकी।

journal.cli.host.config.missing.current.move.source.does.not.exist = solstone journal config: जहाँ से ले जाना था, वह पाथ नहीं है: { $path }

journal.cli.host.config.missing.parent.move.target.parent.does.not = solstone journal config: नई जगह की मूल डायरेक्टरी नहीं है: { $directory }

journal.cli.host.config.plan.action.action = कार्रवाई:  { $action }

journal.cli.host.config.plan.current.left.intact.re.adopt = मौजूदा जर्नल जस का तस रहेगा। बाद में उसे फिर इस्तेमाल करने के लिए: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.plan.current.path.state = मौजूदा: { $path } ({ $state })

journal.cli.host.config.plan.dry.run.yes.nothing.will = dry-run: yes; कोई बदलाव नहीं होगा।

journal.cli.host.config.plan.filesystem.different.devices = filesystem: अलग डिवाइस

journal.cli.host.config.plan.filesystem.same.device = filesystem: एक ही डिवाइस

journal.cli.host.config.plan.move = जगह बदलें

journal.cli.host.config.plan.plan.summary = { $literal_1 } - योजना का सार

journal.cli.host.config.plan.proceed = आगे बढ़ें

journal.cli.host.config.plan.re.run.with.yes.proceed = आगे बढ़ने के लिए { $literal_1 } के साथ फिर चलाएँ।

journal.cli.host.config.plan.switch = दूसरे पाथ पर जाएँ

journal.cli.host.config.plan.target.path.state = लक्ष्य:  { $path } ({ $state })

journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or = जर्नल की सहेजी गई जगह पहचानी या पढ़ी नहीं जा सकी। सेटिंग्स में बदलाव नहीं हुआ।

journal.cli.host.config.preflight.coordinates.settings.could.not.be.read = आपकी सेटिंग्स नहीं पढ़ी जा सकीं। सेटिंग्स में बदलाव नहीं हुआ: { $error }

journal.cli.host.config.prepare.folder.relocation.requires.managed.posix = जर्नल फ़ोल्डर की जगह बदलने के लिए मैनेज किया गया { $literal_1 } इंस्टॉलेशन चाहिए।

journal.cli.host.config.read.wrapper.targets.cannot.read.path.e = solstone journal config: { $path } नहीं पढ़ा जा सका: { $e }

journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command = इस कमांड के इंतज़ार में जर्नल की जगह बदल गई। फ़ोल्डर बदलने की फिर कोशिश करें।

journal.cli.host.config.refusal.current.current.state.and.target = solstone journal config: मौजूदा स्थिति { $current_state } है और लक्ष्य की स्थिति { $target_state } है। मान्य फ़्लैग: { $flags }

journal.cli.host.config.rewrite.preflighted.with.path.not.utf8 = जर्नल का पाथ { $literal_1 } में नहीं है।

journal.cli.host.config.run.move.could.not.stop.service.before = solstone journal config: जगह बदलने से पहले सेवा नहीं रोकी जा सकी ({ $error })।

journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move = solstone journal config: जगह बदलने से पहले सेवा नहीं रोकी जा सकी।

journal.cli.host.config.run.move.move.failed.e = solstone journal config: जगह नहीं बदली जा सकी: { $e }

journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted = जर्नल की जगह बदल गई। रैपर अपडेट हुआ और सेवा दोबारा शुरू हुई।

journal.cli.host.config.run.move.remains.at.target.could.not = जर्नल { $target } पर है। नई जगह सहेजने का काम पूरा नहीं हुआ: { $e }। फिर कोशिश करें: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.remains.at.target.retry.path = जर्नल { $target } पर है। फिर कोशिश करें: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.service.installed.but.not.running = सेवा इंस्टॉल है, पर चल नहीं रही। जर्नल की जगह बदल गई और रैपर अपडेट हुआ।

journal.cli.host.config.run.move.service.not.installed.moved.wrapper = सेवा इंस्टॉल नहीं है। जर्नल की जगह बदल गई और रैपर अपडेट हुआ।

journal.cli.host.config.run.move.wrapper.updated.target.but.service = रैपर अब { $target } इस्तेमाल करता है, पर सेवा शुरू नहीं हुई। उसे खुद दोबारा शुरू करें।

journal.cli.host.config.run.switch.cannot.create.path.e = solstone journal config: { $path } नहीं बनाया जा सका: { $e }

journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers = solstone journal config: मैनेज किए गए रैपर की जाँच नहीं हो सकी: { $error }

journal.cli.host.config.run.switch.cannot.lock.managed.wrappers = solstone journal config: मैनेज किए गए रैपर लॉक नहीं हो सके: { $error }

journal.cli.host.config.run.switch.could.not.finish.saving.new = जर्नल की नई जगह सहेजने का काम पूरा नहीं हुआ: { $message }। फिर कोशिश करें: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes = जर्नल की नई जगह सहेजने का काम पूरा नहीं हुआ: { $e }। फिर कोशिश करें: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.stop.service.before = जर्नल फ़ोल्डर बदलने से पहले सेवा नहीं रोकी जा सकी।

journal.cli.host.config.run.switch.now.at.target.could.not = अब आपका जर्नल { $target } पर है। उसकी सेवा अपडेट नहीं हो सकी: { $error }। फिर कोशिश करें: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.service.installed.but.not.running = सेवा इंस्टॉल है, पर चल नहीं रही। रैपर अपडेट हुआ।

journal.cli.host.config.run.switch.service.not.installed.wrapper.updated = सेवा इंस्टॉल नहीं है। रैपर अपडेट हुआ।

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service = solstone journal config: रैपर अब { $target } इस्तेमाल करता है, पर जर्नल सेवा को दोबारा शुरू करने का काम नहीं चला ({ $error })। उसे खुद दोबारा शुरू करें।

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually = solstone journal config: रैपर अब { $target } इस्तेमाल करता है, पर '{ $literal_1 }' निकास कोड { $code } के साथ बंद हुआ। कारण की जाँच करें और सेवा खुद दोबारा शुरू करें।

journal.cli.host.config.run.switch.wrapper.updated.service.restarted = रैपर अपडेट हुआ। सेवा दोबारा शुरू हुई।

journal.cli.host.config.run.unsupported.folder.service.action = जर्नल फ़ोल्डर की सेवा के लिए यह कार्रवाई समर्थित नहीं है।

journal.cli.host.config.service.summary.service.installed.and.running.will = service: इंस्टॉल है और चल रही है। सेवा रुकेगी, जर्नल की जगह बदलेगी, रैपर बदलेगा और सेवा दोबारा शुरू होगी।

journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart = service: इंस्टॉल है और चल रही है। रैपर बदलेगा और सेवा दोबारा शुरू होगी।

journal.cli.host.config.service.summary.service.installed.but.not.running = service: इंस्टॉल है, पर चल नहीं रही। जर्नल की जगह बदलेगी और रैपर बदलेगा।

journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper = service: इंस्टॉल है, पर चल नहीं रही। रैपर बदलेगा।

journal.cli.host.config.service.summary.service.not.installed.will.move = service: इंस्टॉल नहीं है। जर्नल की जगह बदलेगी और रैपर बदलेगा।

journal.cli.host.config.service.summary.service.not.installed.will.rewrite = service: इंस्टॉल नहीं है। रैपर बदलेगा।

journal.cli.host.config.show.next.next = अगला कदम: { $next }

journal.cli.host.config.show.source.built.in.default = साथ दिया डिफ़ॉल्ट ({ $literal_1 })

journal.cli.host.config.show.source.source.tree.fallback = सोर्स ट्री का वैकल्पिक पाथ

journal.cli.host.config.show.source.user.toml = खाते की कॉन्फ़िगरेशन ({ $literal_1 })

journal.cli.host.config.state.active = सक्रिय

journal.cli.host.config.state.not.active = सक्रिय नहीं

journal.cli.host.config.usage = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }

journal.cli.host.config.wrapper.next.move.path.aside.then.run = { $path } को एक तरफ़ ले जाएँ, फिर '{ $literal_1 }' चलाएँ

journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run = solstone journal config: अस्वीकृत: { $wrapper } मैनेज किया गया रैपर नहीं है (पहले रैपर इंस्टॉल करने के लिए '{ $literal_1 }' चलाएँ)

journal.cli.host.contract.build.bundle.browser.schema.bytes.diverged.from = contract: ब्राउज़र स्कीमा के बाइट { $literal_1 } से अलग हैं।

journal.cli.host.contract.build.bundle.cannot.read.browser.schema.path = contract: ब्राउज़र स्कीमा { $path } नहीं पढ़ा जा सका: { $error }

journal.cli.host.contract.build.bundle.invalid.json.schema.path = contract: अमान्य { $literal_1 } Schema { $path }: { $error }

journal.cli.host.contract.build.bundle.missing.required.schema.sources.sources = contract: ज़रूरी स्कीमा स्रोत मौजूद नहीं हैं: { $sources }

journal.cli.host.contract.build.bundle.path.duplicate.format.id.format = contract: { $path }: जर्नल कॉन्ट्रैक्ट का फ़ॉर्मैट ID '{ $format_id }' दो बार है।

journal.cli.host.contract.build.bundle.path.format.id.must.be = contract: { $path }: { $literal_1 } एक स्ट्रिंग होनी चाहिए।

journal.cli.host.contract.build.bundle.schema.must.be.json.object = contract: स्कीमा { $literal_1 } ऑब्जेक्ट होना चाहिए: { $path }

journal.cli.host.contract.build.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }जर्नल का कॉन्ट्रैक्ट बंडल बनाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_15 }बिना लिखे जाँचें कि बंडल अपडेट है या नहीं।{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }कॉन्ट्रैक्ट का सोर्स चेकआउट या इंस्टॉल किए पैकेज का रूट।{ $line_break }

journal.cli.host.contract.build.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.contract.check.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }बंडल और जर्नल फ़ाइलों को उनके स्कीमा के हिसाब से जाँचें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }जाँच के लिए अतिरिक्त जर्नल रूट (एक से ज़्यादा बार दे सकते हैं)।{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }कॉन्ट्रैक्ट का सोर्स चेकआउट या इंस्टॉल किए पैकेज का रूट।{ $line_break }

journal.cli.host.contract.check.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.contract.classify.breaking.changes.bundle.malformed = solstone journal contract का बंडल गलत फ़ॉर्मैट में है।

journal.cli.host.contract.classify.breaking.changes.format.removed.format = { $format }: फ़ॉर्मैट हटाया गया

journal.cli.host.contract.classify.breaking.changes.format.removed.key.field.field = { $format }: ज़रूरी फ़ील्ड '{ $field }' हटाया गया

journal.cli.host.contract.classify.breaking.changes.format.removed.producer.path.path = { $format }: लिखने वाले घटक का पाथ '{ $path }' हटाया गया

journal.cli.host.contract.discover.schema.sources.path.missing.meta = contract: { $path } में { $contract_meta } नहीं है।

journal.cli.host.contract.fixture.journal.fixture.missing.path = contract: जाँच का फ़िक्स्चर जर्नल नहीं मिला: { $path }

journal.cli.host.contract.format.errors.invalid.json.schema = अमान्य { $literal_1 } Schema: { $error }

journal.cli.host.contract.from.root.package.tree.not.found.path = contract: solstone पैकेज ट्री नहीं मिला: { $path }

journal.cli.host.contract.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }जर्नल का कॉन्ट्रैक्ट बंडल बनाएँ और जाँचें।{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_15 }कॉन्ट्रैक्ट बंडल बनाएँ।{ $line_break }{ $spaces_4 }{ $subcommand_8 }{ $spaces_15 }बंडल और जर्नल फ़ाइलें जाँचें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.contract.load.json.invalid.json.in.path = contract: { $path } में अमान्य { $literal_1 }: { $error }

journal.cli.host.contract.metadata.path.allowed.producers.must.be = contract: { $path }: { $literal_1 } एक सूची होनी चाहिए।

journal.cli.host.contract.metadata.path.key.fields.must.be = contract: { $path }: { $literal_1 } एक सूची होनी चाहिए।

journal.cli.host.contract.metadata.path.missing.metadata.key = contract: { $path }: कॉन्ट्रैक्ट मेटाडेटा नहीं है: { $key }

journal.cli.host.contract.resolve.could.not.inspect.current.executable = contract: मौजूदा प्रोग्राम फ़ाइल की जाँच नहीं हो सकी: { $error }

journal.cli.host.contract.resolve.from.executable.could.not.locate.installed.package = contract: { $path } से इंस्टॉल किया solstone पैकेज या सोर्स चेकआउट नहीं मिला।

journal.cli.host.contract.run.build.cannot.create.bundle.directory = contract: बंडल डायरेक्टरी नहीं बनाई जा सकी: { $error }

journal.cli.host.contract.run.build.cannot.write.path = contract: { $path } में लिखा नहीं जा सका: { $error }

journal.cli.host.contract.run.build.path.stale.run.build = { $path } पुराना है। `{ $literal_1 }` चलाएँ।

journal.cli.host.contract.run.build.wrote.path = { $path } लिखी गई।

journal.cli.host.contract.run.check.bundle.artifact.missing.path = contract: बंडल की फ़ाइल नहीं मिली: { $path }

journal.cli.host.contract.run.check.no.covered.files.found.under = contract: { $path } के अंदर ऐसी कोई फ़ाइल नहीं मिली जिस पर कॉन्ट्रैक्ट लागू होता है।

journal.cli.host.contract.run.check.tree.not.found.path.expected = contract: जर्नल ट्री नहीं मिला: { $path } (अपेक्षित { $expected })

journal.cli.host.contract.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.contract.validate.contract.file.unsupported.file.kind.kind = कॉन्ट्रैक्ट फ़ाइल का प्रकार समर्थित नहीं है: { $kind }

journal.cli.host.contract.validate.headered.jsonl.headered.jsonl.requires.header.line = { $literal_1 } के लिए हेडर लाइन चाहिए।

journal.cli.host.contract.validate.headered.jsonl.invalid.utf8 = अमान्य { $literal_1 }: { $error }

journal.cli.host.contract.validate.headered.jsonl.line.must.be.json.object = लाइन { $literal_1 } ऑब्जेक्ट होनी चाहिए।

journal.cli.host.contract.validate.headered.jsonl.missing.schema.definition = स्कीमा की परिभाषा नहीं है।

journal.cli.host.contract.validate.json.invalid.json = अमान्य { $literal_1 }: { $error }

journal.cli.host.contract.validated = { $quantity ->
        [one] { $root } के अंदर कॉन्ट्रैक्ट के दायरे की { $display_count } फ़ाइल की जाँच हुई।
       *[other] { $root } के अंदर कॉन्ट्रैक्ट के दायरे की { $display_count } फ़ाइलों की जाँच हुई।
    }

journal.cli.host.contract.walk.four.levels.cannot.read.entry = contract: जर्नल की प्रविष्टि नहीं पढ़ी जा सकी: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.path = contract: { $path } नहीं पढ़ा जा सका: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.schema.entry = contract: स्कीमा की प्रविष्टि नहीं पढ़ी जा सकी: { $error }

journal.cli.host.convey.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }{ $term } का वेब इंटरफ़ेस{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }सेवा चलाने का पोर्ट{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_2 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_4 }डीबग लॉग चालू करें{ $line_break }

journal.cli.host.convey.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.cortex.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }{ $term } { $term_4 } में प्रोसेसिंग के काम सँभालें{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_2 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_4 }डीबग लॉग चालू करें{ $line_break }

journal.cli.host.cortex.service.cortex.service.failed = cortex सेवा विफल रही: { $error }

journal.cli.host.cortex.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.down.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }जर्नल सेवा रोकें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.facet.candidates.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }बार-बार सामने आने वाले पहलू समीक्षा के सुझाव दर्ज करें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }डीबग लॉग चालू करें{ $line_break }

journal.cli.host.facet.candidates.recorded = { $quantity ->
        [one] पहलू का { $display_count } सुझाव दर्ज या अपडेट हुआ।
       *[other] पहलू के { $display_count } सुझाव दर्ज या अपडेट हुए।
    }

journal.cli.host.facet.candidates.run.facet.candidates = solstone journal facet-candidates: त्रुटि: { $error }

journal.cli.host.facet.candidates.run.facet.candidates.root.path.not = solstone journal facet-candidates: त्रुटि: जर्नल रूट { $path } डायरेक्टरी नहीं है।

journal.cli.host.facet.candidates.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.grab.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }उपलब्ध स्क्रीन फ़्रेम देखें और चाहें तो फ़्रेम की तस्वीरें लिखें।{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_11 }पाथ टोकन: { $path_tokens }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_6 }चुने फ़्रेम की तस्वीर यहाँ लिखें ({ $extension }, { $extension_12 }, { $extension_13 } या{ $line_break }{ $spaces_17 }{ $extension_15 })।{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_8 }मौजूदा आउटपुट पाथ पर फ़ाइल बदलें।{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_9 }टेबल या साधारण टेक्स्ट के बजाय { $term } दें।{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_2 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_4 }डीबग लॉग चालू करें{ $line_break }

journal.cli.host.grab.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.health.callosum.clients = { $quantity ->
        [one] Callosum: { $clients } क्लाइंट
       *[other] Callosum: { $clients } क्लाइंट
    }

journal.cli.host.health.ced.ready = ced.cpp का साउंड टैग इंजन और मॉडल तैयार हैं।

journal.cli.host.health.ced.unsupported = ced install: { $os }/{ $arch } प्लेटफ़ॉर्म समर्थित नहीं है। ced की साउंड टैग फ़ाइलें छोड़ी जा रही हैं।

journal.cli.host.health.crash.attempts = { $quantity ->
        [one] { $space_2 }{ $name } दोबारा शुरू करने की { $attempts } कोशिश
       *[other] { $space_2 }{ $name } दोबारा शुरू करने की { $attempts } कोशिशें
    }

journal.cli.host.health.crash.reason = { $quantity ->
        [one] { $space_2 }{ $name } दोबारा शुरू करने की { $attempts } कोशिश{ $space_2 }{ $reason }
       *[other] { $space_2 }{ $name } दोबारा शुरू करने की { $attempts } कोशिशें{ $space_2 }{ $reason }
    }

journal.cli.host.health.crashed = { $line_break }क्रैश हुए:{ $line_break }

journal.cli.host.health.heartbeat.ok = सक्रिय होने का संकेत: ok{ $line_break }

journal.cli.host.health.heartbeat.stale = { $line_break }सक्रिय होने का संकेत: STALE ({ $stale })

journal.cli.host.health.held = { $space_2 }रोक पर { $partition } { $reason }

journal.cli.host.health.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }सुपरवाइज़र में दर्ज सेवा की स्थिति दिखाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }डीबग आउटपुट चालू करें{ $line_break }

journal.cli.host.health.logs.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }सेवा के संचालन के लॉग देखें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_18 }दिखाई जाने वाली पंक्तियों की गिनती (डिफ़ॉल्ट: 5){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_20 }नए लॉग आते ही दिखाएँ{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }{ $argument } से शुरू होने वाली या बाद की पंक्तियाँ दिखाएँ{ $line_break }{ $spaces_2 }{ $option_13 }{ $spaces_8 }एक सेवा की पंक्तियाँ दिखाएँ{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $argument_16 } से मेल खाने वाली पंक्तियाँ दिखाएँ{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }डीबग आउटपुट चालू करें{ $line_break }

journal.cli.host.health.logs.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.health.media.absent = मीडिया प्रोसेसर: स्थिति नहीं भेज रहा

journal.cli.host.health.media.depth.stale = मीडिया प्रोसेसर: { $depth } बाकी (पुरानी स्थिति, संकेत के बाद { $seconds } सेकंड)

journal.cli.host.health.media.idle = मीडिया प्रोसेसर: खाली

journal.cli.host.health.media.pending = मीडिया प्रोसेसर: { $depth } बाकी

journal.cli.host.health.media.stale = मीडिया प्रोसेसर: पुरानी स्थिति (संकेत के बाद { $seconds } सेकंड)

journal.cli.host.health.not.running = कनेक्शन नहीं बन सका: आपका जर्नल नहीं चल रहा है{ $line_break }

journal.cli.host.health.queue = { $space_2 }कतार में { $name } { $count }

journal.cli.host.health.queue.hold = { $space_2 }कतार में रोक { $reason } { $details }

journal.cli.host.health.rfdetr.assets = RF-DETR की फ़ाइलें उपलब्ध नहीं हैं, इसलिए वस्तुओं की पहचान कमज़ोर है। स्क्रीन का विवरण बनता रहेगा। RF-DETR की फ़ाइलों को जाँचने या ठीक करने के लिए `{ $command }` चलाएँ।

journal.cli.host.health.rfdetr.package = वस्तुओं की पहचान उपलब्ध नहीं है। अपना जर्नल ठीक करें या फिर से इंस्टॉल करें।

journal.cli.host.health.rfdetr.ready = rf-detr.cpp का वस्तु पहचान इंजन और मॉडल तैयार हैं।

journal.cli.host.health.rfdetr.unsupported = rf-detr install: { $os }/{ $arch } प्लेटफ़ॉर्म समर्थित नहीं है। rf-detr की वस्तु पहचान वाली फ़ाइलें छोड़ी जा रही हैं।

journal.cli.host.health.runtime = कनेक्शन नहीं बन सका: सिस्टम की स्थिति का रनटाइम उपलब्ध नहीं है: { $message }{ $line_break }

journal.cli.host.health.service.days = { $space_2 }{ $name } pid { $pid }{ $space_2 }चलने का समय { $days } दिन

journal.cli.host.health.service.days.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }चलने का समय { $days } दिन { $hours } घंटे

journal.cli.host.health.service.days.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }चलने का समय { $days } दिन { $hours } घंटे { $minutes } मिनट

journal.cli.host.health.service.days.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }चलने का समय { $days } दिन { $minutes } मिनट

journal.cli.host.health.service.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }चलने का समय { $hours } घंटे

journal.cli.host.health.service.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }चलने का समय { $hours } घंटे { $minutes } मिनट

journal.cli.host.health.service.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }चलने का समय { $minutes } मिनट

journal.cli.host.health.service.seconds = { $space_2 }{ $name } pid { $pid }{ $space_2 }चलने का समय { $seconds } सेकंड

journal.cli.host.health.services = सेवाएँ:{ $line_break }

journal.cli.host.health.socket.encoding = कनेक्शन नहीं बन सका: callosum सॉकेट का पाथ मान्य UTF-8 नहीं है{ $line_break }

journal.cli.host.health.socket.inspect = कनेक्शन नहीं बन सका: callosum सॉकेट की जाँच नहीं हो सकती: { $reason }{ $line_break }

journal.cli.host.health.socket.missing = कनेक्शन नहीं बन सका: { $path } पर callosum सॉकेट नहीं मिला{ $line_break }

journal.cli.host.health.socket.type = पाथ Unix सॉकेट का नहीं है

journal.cli.host.health.status.error = कनेक्शन नहीं बन सका: सुपरवाइज़र की स्थिति में त्रुटि: { $service }: { $reason }{ $line_break }

journal.cli.host.health.status.invalid = कनेक्शन नहीं बन सका: सुपरवाइज़र ने { $path } पर अमान्य स्थिति डेटा भेजा

journal.cli.host.health.task.running = { $space_2 }{ $name } { $duration } सेकंड

journal.cli.host.health.task.slow = { $space_2 }{ $name } { $duration } सेकंड{ $space_2 }धीमा (सीमा { $limit } सेकंड)

journal.cli.host.health.task.stuck = { $space_2 }{ $name } { $duration } सेकंड{ $space_2 }अटका (सीमा { $limit } सेकंड)

journal.cli.host.health.tasks = काम:{ $line_break }

journal.cli.host.health.tasks.empty = काम: कोई नहीं{ $line_break }

journal.cli.host.health.timeout = सुपरवाइज़र की स्थिति के इंतज़ार की समय सीमा पूरी हुई (10 सेकंड){ $line_break }

journal.cli.host.health.timeout.malformed.frames = { $quantity ->
        [one] सुपरवाइज़र की स्थिति के इंतज़ार की समय सीमा पूरी हुई (10 सेकंड, गलत फ़ॉर्मैट के कारण छोड़े गए फ़्रेम: { $count }){ $line_break }
       *[other] सुपरवाइज़र की स्थिति के इंतज़ार की समय सीमा पूरी हुई (10 सेकंड, गलत फ़ॉर्मैट के कारण छोड़े गए फ़्रेम: { $count }){ $line_break }
    }

journal.cli.host.health.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.heartbeat.error = { $command }: { $detail }

journal.cli.host.heartbeat.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }सिस्टम की स्थिति सुधारने का तय क्रम चलाएँ{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_5 }पिछली जाँच चाहे जितनी हाल में हुई हो, पूरी जाँच चलाएँ{ $line_break }

journal.cli.host.heartbeat.oplog = सक्रिय होने के संकेत का ऑपरेशन लॉग नहीं बन सका: { $detail }

journal.cli.host.heartbeat.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.hosted.service.hosted.service.admission.refused = होस्ट की गई { $service } सेवा ने अनुरोध स्वीकार नहीं किया: { $error }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.day = इंपोर्ट के दिन की सूचना नहीं दिखाई जा सकी: { $error }{ $line_break }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.size = इंपोर्ट का आकार नहीं दिखाया जा सका: { $error }{ $line_break }

journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt = parakeet की फ़ाइलें: { $literal_2 } से { $model } { $literal_4 } मॉडल ({ $literal_3 }) का डाउनलोड जारी है। { $literal_1 } देखें।

journal.cli.host.install.models.help.v2 = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }{ $line_break }{ $term } के साथ दिए { $argument } मॉडल इंस्टॉल और सत्यापित करें (स्थानीय { $argument_8 } और साथ दी गई{ $line_break }{ $term_9 }{ $path } फ़ाइलें)। डिफ़ॉल्ट कार्रवाई स्थानीय { $argument_8 } फ़ाइलें जाँचती है, और न मिलने पर{ $line_break }डाउनलोड करती है। { $flag } फिर डाउनलोड करता है। { $flag_12 } सिर्फ़ सत्यापित करता है{ $line_break }और कोई समस्या होने पर गैर-शून्य निकास कोड देता है।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_15 }साथ दी गई फ़ाइलें और स्थानीय { $argument_8 } फ़ाइलें बिना डाउनलोड किए{ $line_break }{ $spaces_24 }सत्यापित करें।{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_15 }तैयारी की स्थिति को अनदेखा करें और स्थानीय { $argument_8 } फ़ाइलें फिर डाउनलोड{ $line_break }{ $spaces_24 }करके सत्यापित करें।{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_7 }सिर्फ़ जर्नल की तैयारी के लिए ज़रूरी साथ दिए मॉडल इंस्टॉल या सत्यापित करें।{ $line_break }{ $spaces_24 }वैकल्पिक प्रदाता डाउनलोड न करें।{ $line_break }{ $spaces_2 }{ $flag_23 } { $choices }{ $line_break }{ $spaces_24 }इंस्टॉल या सत्यापित करने के लिए जर्नल का वेरिएंट। { $literal } पहले{ $line_break }{ $spaces_24 }{ $literal_27 }{ $path_28 } पर { $argument_26 } का मान इस्तेमाल करता है, फिर { $literal } खुद पता करता है।{ $line_break }

journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform = { $literal_1 } install: { $os }/{ $arch } प्लेटफ़ॉर्म समर्थित नहीं है। { $literal_1 } की वस्तु पहचान वाली फ़ाइलें छोड़ी जा रही हैं।

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent = parakeet मॉडल { $model_name }: { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying = parakeet मॉडल { $model_name }: डाउनलोड की पुष्टि जारी है

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting = parakeet सेटअप: डाउनलोड शुरू हो रहा है

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files = parakeet सेटअप: ज़रूरी फ़ाइलों का डाउनलोड जारी है { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model = parakeet वाक् मॉडल तैयार हो रहा है: { $model_name }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model = { $literal_1 } की जाँच विफल: { $path } पर मॉडल नहीं मिला।

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name = { $literal_1 } की जाँच विफल: { $path } पर { $name } नहीं मिला।

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name.not.executable.at.path = { $literal_1 } की जाँच विफल: { $name } को { $path } पर चलाया नहीं जा सकता।

journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing = parakeet मॉडल का पाथ नहीं है

journal.cli.host.install.models.parakeet.ready.parakeet.path.missing = parakeet का पाथ नहीं है

journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os = parakeet install: { $os }/{ $arch } प्लेटफ़ॉर्म समर्थित नहीं है। समर्थित प्लेटफ़ॉर्म: { $literal_1 }, { $literal_2 }

journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside = parakeet: Windows पर बोली पहचानने की सुविधा जर्नल ऐप में साथ आती है। कुछ डाउनलोड करने की ज़रूरत नहीं है।

journal.cli.host.install.models.ready.line.model.ready.path = मॉडल तैयार है: { $path }

journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu = अमान्य { $literal_1 }={ $literal_2 }। { $os }/{ $arch } पर { $literal_3 } इस्तेमाल करें।

journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu = अमान्य { $literal_1 }='{ $value }'। { $literal_3 } या { $literal_2 } इस्तेमाल करें।

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on = { $literal_1 } वेरिएंट { $os } पर समर्थित नहीं है

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch = { $literal_1 } वेरिएंट { $os }/{ $arch } पर समर्थित नहीं है

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on = { $literal_1 } वेरिएंट { $os } पर समर्थित नहीं है

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch = { $literal_1 } वेरिएंट { $os }/{ $arch } पर समर्थित नहीं है

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on = { $literal_1 } वेरिएंट { $os } पर समर्थित नहीं है

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch = { $literal_1 } वेरिएंट { $os }/{ $arch } पर समर्थित नहीं है

journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled = rf-detr की फ़ाइलें: साथ दिए { $literal_2 } { $version } इंजन ({ $literal_3 }) और { $literal_4 } nano { $literal_5 } वेट्स ({ $literal_3 }) का सत्यापन जारी है। { $literal_1 } देखें।

journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or = वस्तुओं की पहचान उपलब्ध नहीं है। अपना जर्नल ठीक करें या फिर से इंस्टॉल करें। { $error }

journal.cli.host.install.models.run.inner.speech.install.already.running.wait = बोली के लिए इंस्टॉलेशन पहले से जारी है। इसे पूरा होने दें।

journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed = साथ दी गई फ़ाइलों की पुष्टि विफल रही: { $error }

journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix = parakeet इंस्टॉलेशन पर नज़र है: { $state }{ $suffix }

journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for = किसी दूसरे लक्ष्य के लिए parakeet इंस्टॉलेशन पहले से जारी है।

journal.cli.host.install.models.run.inner.with.parakeet.install.failed = parakeet का इंस्टॉलेशन विफल रहा।

journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install = parakeet इंस्टॉलेशन पूरा होने के इंतज़ार की समय सीमा पूरी हुई।

journal.cli.host.install.models.usage = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }

journal.cli.host.install.provider.dispatch.message.provider.install.failed = { $provider } का इंस्टॉलेशन विफल रहा।

journal.cli.host.install.provider.global.local.model.assets.downloading.llama = स्थानीय मॉडल की फ़ाइलें: { $literal_2 } से { $literal_4 } रनटाइम ({ $literal_7 }, और { $literal_6 } बिल्ड में { $literal_5 } के लाइसेंस वाले रनटाइम घटक भी हैं) और मॉडल ({ $literal_3 }) का डाउनलोड जारी है। { $literal_1 } देखें।

journal.cli.host.install.provider.global.local.thinking.downloads.model.and = स्थानीय विश्लेषण ज़रूरत पड़ने पर { $literal_2 } से मॉडल और विज़न प्रोजेक्टर ({ $literal_3 }) डाउनलोड करता है। रनटाइम जर्नल के साथ आता है। { $literal_1 } देखें।

journal.cli.host.install.provider.global.local.thinking.downloads.model.apache = स्थानीय विश्लेषण { $literal_2 } से मॉडल ({ $literal_3 }) डाउनलोड करता है। { $literal_4 } रनटाइम जर्नल के साथ आता है। { $literal_1 } देखें।

journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech = Windows पर { $literal_2 } और उसका वाक् मॉडल जर्नल के साथ आते हैं। कुछ इंस्टॉल करने की ज़रूरत नहीं है। { $literal_1 } देखें।

journal.cli.host.install.provider.global.parakeet.cpp.can.t.run = { $literal_1 } Mac पर नहीं चल सकता। Mac अपने { $literal_2 } मॉडल से बोली को टेक्स्ट में बदलता है।

journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model = { $literal_3 } जर्नल के साथ आता है। चलने से पहले, आपका जर्नल { $literal_2 } से वाक् मॉडल ({ $literal_4 }) इस जर्नल के प्रदाता कैश में लाता है। { $literal_1 } देखें।

journal.cli.host.install.provider.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }प्रदाता का रनटाइम इंस्टॉल करें या फिर कोशिश करें।{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }इंस्टॉल करने का प्रदाता: '{ $literal }' या '{ $literal_7 }'।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target = local फ़िंगरप्रिंट अनुरोध में target_fingerprint_sha256 नहीं भेजा गया।

journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for = किसी दूसरे लक्ष्य के लिए { $provider } इंस्टॉलेशन पहले से जारी है।

journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install = { $provider } इंस्टॉलेशन पूरा होने के इंतज़ार की समय सीमा पूरी हुई।

journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix = { $provider } इंस्टॉलेशन पर नज़र है: { $state }{ $suffix }

journal.cli.host.install.provider.run.inner.with.parakeet.already.installed = parakeet पहले से इंस्टॉल है

journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local = प्रदाता { $provider } समर्थित नहीं है। समर्थित प्रदाता: { $literal_1 }

journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed = local पहले से इंस्टॉल है

journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider = { $provider } के इंस्टॉलेशन की सहेजी गई स्थिति नहीं पढ़ी जा सकी: { $error }

journal.cli.host.install.provider.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.installation.executable = मौजूदा प्रोग्राम फ़ाइल का पता नहीं चला: { $error }

journal.cli.host.installation.executable.parent = मौजूदा प्रोग्राम फ़ाइल की डायरेक्टरी नहीं है।

journal.cli.host.installation.recovery = इस इंस्टॉलेशन की पुष्टि नहीं हो सकी।{ $line_break }जाँच के लिए `{ $setup }` चलाएँ। सेटअप सफल हो जाए तो फिर कोशिश करें।{ $line_break }विवरण: { $detail }

journal.cli.host.installation.root = { $directory } से इंस्टॉलेशन की पहचान का रूट नहीं मिला।

journal.cli.host.logs.count = अमान्य गिनती: { $detail }

journal.cli.host.logs.follow.descriptor = { $path } की सूची नहीं बन सकी: नए लॉग पढ़ते समय ऑपरेशन लॉग का डिस्क्रिप्टर बदल गया।

journal.cli.host.logs.follow.empty = कोई लॉग फ़ाइल नहीं मिली।

journal.cli.host.logs.follow.failed = { $path } के लिए { $operation } विफल रहा

journal.cli.host.logs.follow.root = { $path } की सूची नहीं बन सकी: जर्नल रूट उपलब्ध नहीं है

journal.cli.host.logs.follow.source = { $path } के लिए { $operation } विफल रहा: { $source }

journal.cli.host.logs.grep.compile = regex पैटर्न कंपाइल नहीं हो सका

journal.cli.host.logs.grep.invalid = बाइट ऑफ़सेट { $offset } पर अमान्य regex पैटर्न

journal.cli.host.logs.grep.unsupported = बाइट ऑफ़सेट { $offset } पर regex सुविधा '{ $family }' समर्थित नहीं है

journal.cli.host.logs.health.error = health logs: { $detail }

journal.cli.host.logs.health.usage = { $command }: त्रुटि: { $detail }

journal.cli.host.logs.service.empty = === सेवा के लॉग === (ऑपरेशन लॉग की कोई फ़ाइल नहीं)

journal.cli.host.logs.service.error = service logs: { $detail }

journal.cli.host.logs.service.heading = === सेवा के लॉग ===

journal.cli.host.logs.service.operation = { $operation } विफल रहा: { $source }

journal.cli.host.logs.service.unsupported = त्रुटि: प्लेटफ़ॉर्म '{ $platform }' समर्थित नहीं है

journal.cli.host.logs.since.invalid = अमान्य समय: '{ $input }'। उदाहरण के लिए, { $examples } इस्तेमाल करें।

journal.cli.host.logs.since.overflow = Python int, C int में बदलने की सीमा से बड़ा है

journal.cli.host.main.windows.service.admission.failed = Windows सेवा को चलाने की अनुमति नहीं मिली: { $error }

journal.cli.host.malformed.jsonl.warning.solstone.observe.utils.invalid.json.at.line.in = { $literal_warning_solstone_observe_utils }:अमान्य { $literal_json }, { $path } की लाइन { $line } पर: { $error }

journal.cli.host.mcp.activity.activity = { $command_solstone_journal_mcp_activity }: { $error }

journal.cli.host.mcp.activity.activity.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_activity } इस बिल्ड में कंपाइल नहीं है

journal.cli.host.mcp.activity.activity.unknown.outcome = { $command_solstone_journal_mcp_activity }: नतीजा { $value } पहचाना नहीं गया

journal.cli.host.mcp.activity.activity.unknown.tool = { $command_solstone_journal_mcp_activity }: टूल { $value } पहचाना नहीं गया

journal.cli.host.mcp.activity.bytes = { $space_4 }बाइट:{ $space_3 }{ $byte_count }

journal.cli.host.mcp.activity.created = { $space_4 }बनाया गया: { $created }

journal.cli.host.mcp.activity.help = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_37 }{ $syntax_4 }{ $line_break }{ $spaces_37 }{ $syntax_5 }{ $line_break }{ $line_break }दिखाएँ कि कनेक्शन ने क्या माँगा और हर अनुरोध का क्या नतीजा रहा।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }लेबल के आधार पर सिर्फ़ एक बेयरर टोकन वाला कनेक्शन{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }क्लाइंट ID के आधार पर सिर्फ़ एक { $term } कनेक्शन{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }{ $flag } के साथ, एक क्लाइंट ID की कई अनुमतियों में से कौन-सी{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_10 }सिर्फ़ इस टूल के अनुरोध{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_4 }सिर्फ़ इस नतीजे वाले अनुरोध{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_2 }इस दिन से{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_4 }इस दिन तक, यह दिन शामिल है{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_12 }ज़्यादा से ज़्यादा N अनुरोध, 1 से 1000 (डिफ़ॉल्ट: 20){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_15 }{ $term_25 } दिखाएँ{ $line_break }

journal.cli.host.mcp.activity.no.match = { $examined_quantity ->
        [one] जाँचे गए { $examined } रिकॉर्ड में कोई मेल नहीं मिला। पुराने रिकॉर्ड में और हो सकते हैं।
       *[other] जाँचे गए { $examined } रिकॉर्ड में कोई मेल नहीं मिला। पुराने रिकॉर्ड में और हो सकते हैं।
    }

journal.cli.host.mcp.activity.no.recorded.mcp.activity.matches = दर्ज { $literal_mcp } गतिविधि में कोई मेल नहीं मिला।

journal.cli.host.mcp.activity.origin = { $space_4 }स्रोत:{ $space_2 }{ $origin }

journal.cli.host.mcp.activity.raise.limit.or.narrow.day.from.day.to.to.see = और देखने के लिए { $literal_limit } बढ़ाएँ या { $literal_day_from }/{ $literal_day_to } की तारीखों का दायरा छोटा करें।

journal.cli.host.mcp.activity.reason = { $space_4 }कारण:{ $space_2 }{ $reason }

journal.cli.host.mcp.activity.record = { $space_4 }रिकॉर्ड:{ $space_2 }{ $day }/{ $segment }

journal.cli.host.mcp.activity.request = { $space_4 }अनुरोध: { $rendered }

journal.cli.host.mcp.activity.request.arguments.exceeded.the.record.bound.and.were.not.stored = { $space_4 }अनुरोध: (आर्ग्युमेंट रिकॉर्ड की सीमा से बड़े थे, इसलिए सहेजे नहीं गए)

journal.cli.host.mcp.activity.request.legacy = { $space_4 }अनुरोध: (स्कीमा 1: दर्ज नहीं)

journal.cli.host.mcp.activity.result = { $count_quantity ->
        [one] { $space_4 }नतीजा:{ $space_2 }{ $count } नतीजा, डाइजेस्ट { $digest }
       *[other] { $space_4 }नतीजा:{ $space_2 }{ $count } नतीजे, डाइजेस्ट { $digest }
    }

journal.cli.host.mcp.activity.result.targets = { $count_quantity ->
        [one] { $space_4 }नतीजा:{ $space_2 }{ $count } नतीजा, डाइजेस्ट { $digest }, लक्ष्य { $targets }
       *[other] { $space_4 }नतीजा:{ $space_2 }{ $count } नतीजे, डाइजेस्ट { $digest }, लक्ष्य { $targets }
    }

journal.cli.host.mcp.activity.result.truncated = { $count_quantity ->
        [one] { $space_4 }नतीजा:{ $space_2 }{ $count } नतीजा, डाइजेस्ट { $digest }, लक्ष्य { $targets }, ...
       *[other] { $space_4 }नतीजा:{ $space_2 }{ $count } नतीजे, डाइजेस्ट { $digest }, लक्ष्य { $targets }, ...
    }

journal.cli.host.mcp.activity.schema.connection = (स्कीमा 1: कोई कनेक्शन दर्ज नहीं)

journal.cli.host.mcp.activity.shown.complete = { $shown_quantity ->
        [one] जाँचे गए { $examined } रिकॉर्ड में से { $shown } दिखाए गए। { $counts }
       *[other] जाँचे गए { $examined } रिकॉर्ड में से { $shown } दिखाए गए। { $counts }
    }

journal.cli.host.mcp.activity.shown.partial = { $shown_quantity ->
        [one] जाँचे गए { $examined } रिकॉर्ड में से { $shown } दिखाए गए (कुछ और पुराने रिकॉर्ड हो सकते हैं)। { $counts }
       *[other] जाँचे गए { $examined } रिकॉर्ड में से { $shown } दिखाए गए (कुछ और पुराने रिकॉर्ड हो सकते हैं)। { $counts }
    }

journal.cli.host.mcp.activity.unreadable = { $count_quantity ->
        [one] दायरे का { $count } रिकॉर्ड पढ़ा नहीं जा सका। उसे ऊपर की गिनती में शामिल नहीं किया गया।
       *[other] दायरे के { $count } रिकॉर्ड पढ़े नहीं जा सके। उन्हें ऊपर की गिनती में शामिल नहीं किया गया।
    }

journal.cli.host.mcp.connect.clients.footer = पूछे जाने पर अपने ब्राउज़र में जोड़ी बनाने का कोड डालें और अनुमतियाँ चुनें।

journal.cli.host.mcp.connect.clients.heading = इस कंप्यूटर पर कोडिंग एजेंट कनेक्ट करें:

journal.cli.host.mcp.connect.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }स्थानीय कोडिंग एजेंट कनेक्ट करने का तरीका दिखाएँ और स्थानीय { $term } की तैयारी की स्थिति जाँचें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $json_option }{ $spaces_8 }मशीन से पढ़ने योग्य { $json_term } आउटपुट दें{ $line_break }

journal.cli.host.mcp.connect.local.config.error = स्थानीय { $term }: { $url } (जर्नल की कॉन्फ़िगरेशन नहीं पढ़ी जा सकी)

journal.cli.host.mcp.connect.local.disabled = स्थानीय { $term }: { $url } ("एजेंट" व्यू में बंद है)

journal.cli.host.mcp.connect.local.listening = स्थानीय { $term }: { $url } (कनेक्शन स्वीकार कर रहा है)

journal.cli.host.mcp.connect.local.not.running = स्थानीय { $term }: { $url } (चल नहीं रहा है। { $up_cmd } से अपना जर्नल शुरू करें या जर्नल ऐप खोलें।)

journal.cli.host.mcp.connect.local.port.in.use = स्थानीय { $term }: { $url } (पोर्ट { $port } किसी दूसरे प्रोग्राम के इस्तेमाल में है)

journal.cli.host.mcp.connect.local.unreachable = स्थानीय { $term }: { $url } (रिपोर्ट के मुताबिक यह चल रहा है, पर जवाब नहीं मिला)

journal.cli.host.mcp.connect.not.compiled = { $cmd } इस बिल्ड में कंपाइल नहीं है

journal.cli.host.mcp.connect.pairing.closed = जोड़ी बनाने की समय सीमा: बंद है। जोड़ी बनाने का कोड पाने के लिए अपने जर्नल का "एजेंट" व्यू खोलें:

journal.cli.host.mcp.connect.pairing.locked = जोड़ी बनाने की समय सीमा: बहुत ज़्यादा कोशिशों के बाद लॉक है। जोड़ी बनाने के नए कोड के लिए अपने जर्नल का "एजेंट" व्यू खोलें:

journal.cli.host.mcp.connect.pairing.open = जोड़ी बनाने की समय सीमा: खुली है ({ $expires_at } पर खत्म होगी)

journal.cli.host.mcp.connect.pairing.other.door = जोड़ी बनाने की समय सीमा: जोड़ी बनाने का मौजूदा कोड कनेक्शन के किसी दूसरे रास्ते के लिए है। जोड़ी बनाने के स्थानीय कोड के लिए अपने जर्नल का "एजेंट" व्यू खोलें:

journal.cli.host.mcp.connect.pairing.unavailable = जोड़ी बनाने की समय सीमा: उपलब्ध नहीं ({ $oauth_term } स्टोर नहीं पढ़ा जा सका)

journal.cli.host.mcp.connect.remote.heading = { $term } कनेक्शन के अन्य सक्रिय रास्ते:

journal.cli.host.mcp.connect.uninitialized = इस कंप्यूटर पर आपका जर्नल अभी तक सेट अप नहीं है। पहले { $setup_cmd } चलाएँ।

journal.cli.host.mcp.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $line_break }सबकमांड:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } एंडपॉइंट चलाएँ{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }इस कंप्यूटर पर एजेंटों के लिए कनेक्शन चलाएँ{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }{ $term } एंडपॉइंट की स्थिति दिखाएँ{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }{ $term } बेयरर टोकन सँभालें{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }एजेंट से जोड़ी बनाने का कोड सँभालें{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }रजिस्टर किए गए { $term_16 } क्लाइंट सँभालें{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }कनेक्शन की अनुमतियाँ सँभालें{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }दिखाएँ कि कनेक्शन ने क्या माँगा और हर अनुरोध का क्या नतीजा रहा{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }पोर्ट खोले बिना { $term } से एक बार पढ़ें{ $line_break }

journal.cli.host.mcp.help.v2 = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $line_break }सबकमांड:{ $line_break }{ $spaces_2 }{ $subcommand_0 }{ $spaces_15 }स्थानीय कोडिंग एजेंट कनेक्ट करने का तरीका दिखाएँ और स्थानीय { $term } की तैयारी की स्थिति जाँचें{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } एंडपॉइंट चलाएँ{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }इस कंप्यूटर पर एजेंटों के लिए कनेक्शन चलाएँ{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }{ $term } एंडपॉइंट की स्थिति दिखाएँ{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }{ $term } Bearer टोकन प्रबंधित करें{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }एजेंट से जोड़ी बनाने का कोड प्रबंधित करें{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }रजिस्टर किए गए { $term_16 } क्लाइंट प्रबंधित करें{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }कनेक्शन की अनुमतियाँ प्रबंधित करें{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }दिखाएँ कि कनेक्शन ने क्या माँगा और हर अनुरोध का क्या नतीजा रहा{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }पोर्ट खोले बिना { $term } से एक बार पढ़ें{ $line_break }

journal.cli.host.mcp.local.door.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }इस कंप्यूटर पर एजेंटों के लिए कनेक्शन चलाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.mcp.local.door.local.door.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_local_door } इस बिल्ड में कंपाइल नहीं है

journal.cli.host.mcp.local.door.mcp.local.door.failed = mcp local-door विफल रहा: { $class }

journal.cli.host.mcp.oauth.error.detail = { $command_solstone_journal_mcp } { $command } { $operation }: { $error }

journal.cli.host.mcp.oauth.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }रजिस्टर किए गए { $term } क्लाइंट सँभालें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $line_break }सबकमांड:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }रजिस्टर किए गए { $term } क्लाइंट की सूची दिखाएँ{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_6 }रजिस्टर किए गए { $term } क्लाइंट की पहुँच वापस लें{ $line_break }

journal.cli.host.mcp.oauth.list.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }रजिस्टर किए गए { $term } क्लाइंट की सूची दिखाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.mcp.oauth.oauth.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_oauth } इस बिल्ड में कंपाइल नहीं है

journal.cli.host.mcp.oauth.oauth.revoke.no.such.oauth.client = { $command_solstone_journal_mcp_oauth_revoke }: ऐसा कोई { $literal_oauth } क्लाइंट नहीं है

journal.cli.host.mcp.oauth.revoke.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }रजिस्टर किए गए { $term } क्लाइंट की पहुँच वापस लें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_13 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_2 }वह क्लाइंट जिसकी पहुँच वापस लेनी है{ $line_break }

journal.cli.host.mcp.oauth.revoked.oauth.client = { $literal_oauth } क्लाइंट { $client_id } की पहुँच वापस ली गई।

journal.cli.host.mcp.pairing.at.expires.at = { $expires_at } पर समय सीमा पूरी होगी।

journal.cli.host.mcp.pairing.at.it.works.only.at.your.own.domain = यह सिर्फ़ आपके अपने डोमेन पर काम करता है।

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer = यह सिर्फ़ इस कंप्यूटर पर किसी एजेंट के लिए काम करता है।

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer.to = यह सिर्फ़ इस कंप्यूटर पर किसी एजेंट के लिए काम करता है। किसी दूसरे तरीके से एजेंट जोड़ने के लिए { $literal_door } lan, { $literal_solstone_me } या hostname इस्तेमाल करें।

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.your.network = यह सिर्फ़ आपके नेटवर्क पर किसी एजेंट के लिए काम करता है।

journal.cli.host.mcp.pairing.at.it.works.only.through.solstone.me = यह सिर्फ़ { $literal_solstone_me } के ज़रिए काम करता है।

journal.cli.host.mcp.pairing.at.pairing.generate.no.hostname.is.set.up.for.this.journal = { $command_solstone_journal_mcp_pairing_generate }: इस जर्नल के लिए कोई hostname सेट नहीं है। पहले एजेंट व्यू में एक सेट करें।

journal.cli.host.mcp.pairing.at.pairing.generate.this.journal.s.config.could.not.be.read = { $command_solstone_journal_mcp_pairing_generate }: इस जर्नल की कॉन्फ़िगरेशन नहीं पढ़ी जा सकी।

journal.cli.host.mcp.pairing.at.pairing.revoke.no.active.pairing.code.to.revoke = { $command_solstone_journal_mcp_pairing_revoke }: रद्द करने के लिए कोई सक्रिय जोड़ी कोड नहीं है

journal.cli.host.mcp.pairing.at.revoked.the.active.pairing.code = सक्रिय जोड़ी कोड रद्द कर दिया गया।

journal.cli.host.mcp.pairing.at.save.this.now.it.will.not.be.shown.again.and = इसे अभी सहेजें। इसे दोबारा नहीं दिखाया जाएगा और वापस नहीं पाया जा सकता:

journal.cli.host.mcp.pairing.generate.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }किसी एजेंट से जोड़ी बनाने का कोड बनाएँ। यह 10 मिनट और एक बार इस्तेमाल के लिए मान्य है। इसे एक बार दिखाया जाता है।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $flag } { $choices }{ $line_break }{ $spaces_24 }कोड कहाँ काम करता है (डिफ़ॉल्ट: { $literal }, इस कंप्यूटर पर एजेंट){ $line_break }

journal.cli.host.mcp.pairing.generated = जोड़ी बनाने का कोड बना। यह 10 मिनट और एक बार इस्तेमाल के लिए मान्य है।

journal.cli.host.mcp.pairing.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }एजेंट से जोड़ी बनाने का कोड सँभालें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $line_break }सबकमांड:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_4 }जोड़ी बनाने का कोड बनाएँ{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_6 }मौजूदा जोड़ी कोड रद्द करें{ $line_break }

journal.cli.host.mcp.pairing.pairing.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_pairing } इस बिल्ड में कंपाइल नहीं है

journal.cli.host.mcp.pairing.revoke.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }मौजूदा जोड़ी कोड रद्द करें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.mcp.permission.categories = श्रेणियाँ: { $categories }

journal.cli.host.mcp.permission.clear.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }एक कनेक्शन की अनुमतियाँ हटाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }लेबल के आधार पर बेयरर टोकन वाला कनेक्शन{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }क्लाइंट ID के आधार पर { $term } कनेक्शन{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }{ $flag } के साथ, एक क्लाइंट ID की कई अनुमतियों में से कौन-सी{ $line_break }

journal.cli.host.mcp.permission.cleared.permission.for.connection = कनेक्शन { $connection } की अनुमति हटा दी गई।

journal.cli.host.mcp.permission.connection = कनेक्शन: { $connection }

journal.cli.host.mcp.permission.evaluation = मूल्यांकन: { $evaluation }

journal.cli.host.mcp.permission.generation = पीढ़ी: { $generation }

journal.cli.host.mcp.permission.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }कनेक्शन की अनुमतियाँ सँभालें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $line_break }सबकमांड:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }सभी या एक कनेक्शन की अनुमतियाँ दिखाएँ{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_9 }एक कनेक्शन की अनुमतियाँ सेट करें{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_7 }एक कनेक्शन की अनुमतियाँ हटाएँ{ $line_break }

journal.cli.host.mcp.permission.list.facets = { $connection }{ $tab }जनरेशन: { $generation }{ $tab }मूल्यांकन: { $evaluation }{ $tab }पढ़ना: पहलू ({ $facets })

journal.cli.host.mcp.permission.list.none = { $connection }{ $tab }जनरेशन: { $generation }{ $tab }मूल्यांकन: { $evaluation }{ $tab }पढ़ने की अनुमति नहीं

journal.cli.host.mcp.permission.list.whole = { $connection }{ $tab }जनरेशन: { $generation }{ $tab }मूल्यांकन: { $evaluation }{ $tab }पढ़ना: { $literal_whole_journal }

journal.cli.host.mcp.permission.no.mcp.connection.permissions.configured = { $literal_mcp } कनेक्शन की कोई अनुमति सेट नहीं है।

journal.cli.host.mcp.permission.no.permission.was.configured.for.connection = कनेक्शन { $connection } के लिए कोई अनुमति सेट नहीं थी।

journal.cli.host.mcp.permission.permission.clear = { $command_solstone_journal_mcp_permission_clear }: { $error }

journal.cli.host.mcp.permission.permission.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_permission } सँभालने की सुविधा इस बिल्ड में कंपाइल नहीं है

journal.cli.host.mcp.permission.permission.no.permission.configured = अनुमति: कोई अनुमति सेट नहीं है

journal.cli.host.mcp.permission.permission.set = { $command_solstone_journal_mcp_permission_set }: { $error }

journal.cli.host.mcp.permission.permission.set.choose.a.category.from = { $command_solstone_journal_mcp_permission_set }: { $categories } में से एक श्रेणी चुनें

journal.cli.host.mcp.permission.permission.set.choose.places.precision = { $command_solstone_journal_mcp_permission_set }: जगहों के विवरण का स्तर { $levels } में से चुनें

journal.cli.host.mcp.permission.permission.set.places.precision.requires.places = { $command_solstone_journal_mcp_permission_set }: { $flag } के लिए { $category_flag } चाहिए

journal.cli.host.mcp.permission.permission.show = { $command_solstone_journal_mcp_permission_show }: { $error }

journal.cli.host.mcp.permission.places.precision = जगहों का विवरण: { $precision }

journal.cli.host.mcp.permission.read.no.read.permission.configured = पढ़ना:{ $space_7 }पढ़ने की कोई अनुमति सेट नहीं है

journal.cli.host.mcp.permission.scope.facets = पढ़ने का दायरा: पहलू ({ $facets })

journal.cli.host.mcp.permission.scope.whole = पढ़ने का दायरा: { $literal_whole_journal }

journal.cli.host.mcp.permission.set.help.places.precision = { $spaces_2 }{ $option }{ $spaces_2 }{ $flag } सेट होने पर जगह की जानकारी का स्तर: { $values } (डिफ़ॉल्ट: { $default }){ $line_break }

journal.cli.host.mcp.permission.set.help.v3 = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_43 }{ $syntax_4 }{ $line_break }{ $spaces_43 }{ $syntax_5 }{ $line_break }{ $line_break }एक कनेक्शन की अनुमतियाँ सेट करें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }लेबल के आधार पर बेयरर टोकन वाला कनेक्शन{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }क्लाइंट ID के आधार पर { $term } कनेक्शन{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }{ $flag } के साथ, एक क्लाइंट ID की कई अनुमतियों में से कौन-सी{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_2 }ऐसा डेटा प्रकार जिसे यह कनेक्शन पढ़ सकता है (हर प्रकार के लिए दोहराएँ){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_8 }जर्नल पढ़ने के लिए, सिर्फ़ इस नाम वाला पहलू। और पहलुओं के लिए दोहराएँ (डिफ़ॉल्ट: पूरा जर्नल){ $line_break }

journal.cli.host.mcp.permission.set.mcp.read.permission.for.connection.generation = कनेक्शन { $connection } के लिए { $literal_mcp } से पढ़ने की अनुमति सेट हुई (पीढ़ी { $generation })।

journal.cli.host.mcp.permission.show.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }सभी या एक कनेक्शन की अनुमतियाँ दिखाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }लेबल के आधार पर बेयरर टोकन वाला कनेक्शन{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }क्लाइंट ID के आधार पर { $term } कनेक्शन{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }{ $flag } के साथ, एक क्लाइंट ID की कई अनुमतियों में से कौन-सी{ $line_break }

journal.cli.host.mcp.probe.help = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_34 }{ $flag } { $argument } { $flag_6 } { $term }{ $line_break }{ $line_break }पोर्ट खोले बिना दिए गए कनेक्शन के रूप में { $term_8 } से एक बार पढ़ें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_8 }लेबल के आधार पर बेयरर टोकन वाला कनेक्शन{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_4 }क्लाइंट ID के आधार पर { $term_16 } कनेक्शन{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_2 }{ $flag_18 } के साथ, एक क्लाइंट ID की कई अनुमतियों में से कौन-सी{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_10 }चलाने का टूल{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_5 }टूल के आर्ग्युमेंट, { $term } ऑब्जेक्ट के रूप में{ $line_break }

journal.cli.host.mcp.service.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }{ $term } एंडपॉइंट चलाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.mcp.service.mcp.service.failed = mcp service विफल रही: { $class }

journal.cli.host.mcp.service.service.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_service } इस बिल्ड में कंपाइल नहीं है

journal.cli.host.mcp.status.capability.compiled.in.true = क्षमता बिल्ड में शामिल है: true

journal.cli.host.mcp.status.capability.disabled = क्षमता: बंद

journal.cli.host.mcp.status.capability.enabled = क्षमता: चालू

journal.cli.host.mcp.status.capability.error = क्षमता: त्रुटि

journal.cli.host.mcp.status.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }{ $term } एंडपॉइंट की स्थिति दिखाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.mcp.status.lan.disabled = LAN कनेक्शन: पोर्ट { $port } पर बंद

journal.cli.host.mcp.status.lan.enabled = LAN कनेक्शन: पोर्ट { $port } पर चालू

journal.cli.host.mcp.status.local.disabled = लोकल कनेक्शन: { $resource } पर चालू नहीं है

journal.cli.host.mcp.status.local.enabled = लोकल कनेक्शन: { $resource } पर चालू है

journal.cli.host.mcp.status.mcp.capability.config.status.only.this.does.not.report.service = सिर्फ़ { $literal_mcp } की क्षमता और कॉन्फ़िगरेशन की स्थिति। इससे पता नहीं चलता कि सेवा चल रही है या नहीं।

journal.cli.host.mcp.status.status.could.not.read.bearer.token.ledger = { $command_solstone_journal_mcp_status }: बेयरर टोकन का रिकॉर्ड नहीं पढ़ा जा सका: { $error }

journal.cli.host.mcp.status.status.could.not.read.mcp.capability.configuration = { $command_solstone_journal_mcp_status }: { $literal_mcp } क्षमता की कॉन्फ़िगरेशन नहीं पढ़ी जा सकी: { $error }

journal.cli.host.mcp.status.status.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_status } इस बिल्ड में कंपाइल नहीं है

journal.cli.host.mcp.status.status.mcp.capability.configuration.is.invalid = { $command_solstone_journal_mcp_status }: { $literal_mcp } क्षमता की कॉन्फ़िगरेशन अमान्य है: { $error }

journal.cli.host.mcp.status.token.count = टोकन की गिनती: { $count }

journal.cli.host.mcp.status.token.unavailable = टोकन की गिनती: उपलब्ध नहीं

journal.cli.host.mcp.token.create.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }किसी कनेक्शन के लिए बेयरर टोकन बनाएँ। टोकन एक बार दिखाया जाता है।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }उस कनेक्शन का नाम जिसके लिए टोकन है{ $line_break }

journal.cli.host.mcp.token.created.bearer.token.for.label = लेबल { $label } के लिए बेयरर टोकन बना।

journal.cli.host.mcp.token.grant.before.the.agent.connects.an.agent.that.connected.first = एजेंट के जुड़ने से पहले अनुमति दें। पहले से जुड़ा एजेंट अगली बार जुड़ने तक टूल की पुरानी सूची रखता है।

journal.cli.host.mcp.token.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }{ $term } बेयरर टोकन सँभालें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $line_break }सबकमांड:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_6 }किसी कनेक्शन के लिए बेयरर टोकन बनाएँ{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_8 }टोकन की सूची दिखाएँ{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_6 }टोकन रद्द करें{ $line_break }

journal.cli.host.mcp.token.list.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }हर टोकन का लेबल और उसे कब बनाया गया, दिखाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.mcp.token.revoke.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }किसी लेबल का बेयरर टोकन रद्द करें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }रद्द करने वाले टोकन का लेबल{ $line_break }

journal.cli.host.mcp.token.revoked.bearer.token.for.label = लेबल { $label } का बेयरर टोकन रद्द कर दिया गया।

journal.cli.host.mcp.token.save.this.token.now.it.will.not.be.shown.again = इस टोकन को अभी सहेजें। इसे दोबारा नहीं दिखाया जाएगा और वापस नहीं पाया जा सकता:

journal.cli.host.mcp.token.token.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_token } सँभालने की सुविधा इस बिल्ड में कंपाइल नहीं है

journal.cli.host.mcp.token.until.you.grant.it.read.access.an.agent.using.this = जब तक आप इसके लिए अनुमतियाँ सेट नहीं करते, इस टोकन का इस्तेमाल करने वाले एजेंट को सिर्फ़ { $literal_save_memory } और { $literal_recall_memory } दिखते हैं। जर्नल पढ़ने और उपलब्ध होने पर टाइलें पढ़ने व सुझाने के लिए everyday प्रीसेट लागू करने के लिए (जर्नल पढ़ने को सिर्फ़ एक पहलू तक सीमित करने के लिए { $literal_facet } NAME जोड़ें; टाइलें फिर भी पूरे जर्नल पर लागू रहती हैं):

journal.cli.host.mcp.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.mcp.usage.v2 = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.navigate.error.is.no.longer.supported.put.facet.selection.in.the.destination.url.for = { $command }: त्रुटि: { $option } अब समर्थित नहीं है। पहलू का चुनाव गंतव्य के { $term } में दें। उदाहरण: { $path }

journal.cli.host.navigate.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }ब्राउज़र में कोई पाथ खोलें।{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_18 }खोलने के लिए { $term } पाथ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.navigate.print.navigation.navigate.path = यहाँ जाएँ: { $path }

journal.cli.host.navigate.run.navigate.callosum.socket.unavailable.path = solstone journal navigate: त्रुटि: { $literal_1 } सॉकेट उपलब्ध नहीं है: { $path }

journal.cli.host.navigate.run.navigate.failed.encode.callosum.request = solstone journal navigate: त्रुटि: { $literal_1 } अनुरोध एनकोड नहीं हो सका: { $error }

journal.cli.host.navigate.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.open.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }एक बार इस्तेमाल होने वाले लिंक से अपना जर्नल अपने ब्राउज़र में खोलें।{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_10 }खोलने का पेज (डिफ़ॉल्ट: /){ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_3 }ब्राउज़र खोलने की जगह एक बार इस्तेमाल होने वाला लिंक दिखाएँ{ $line_break }

journal.cli.host.open.mint.could.not.make.link = आपका जर्नल लिंक नहीं बना सका: { $error }

journal.cli.host.open.mint.could.not.make.link.try = आपका जर्नल लिंक नहीं बना सका। फिर कोशिश करें।

journal.cli.host.open.mint.response.from.could.not.be = आपके जर्नल का जवाब नहीं पढ़ा जा सका। फिर कोशिश करें।

journal.cli.host.open.run.browser.could.not.be.opened = यहाँ ब्राउज़र नहीं खुल सका। यह कमांड { $literal_1 } के साथ फिर चलाएँ और दिखाया गया लिंक एक मिनट के अंदर खोलें।

journal.cli.host.open.run.open.it.from.another.computer = दूसरे कंप्यूटर से खोलने के लिए पहले { $literal_1 } के ज़रिए जर्नल के पोर्ट फ़ॉरवर्ड करें और उस टर्मिनल को खुला रखें:

journal.cli.host.open.run.open.url.path = अपना जर्नल खोलें: { $url }{ $path }

journal.cli.host.open.socket.linux.down.isn.t.running.for.this = इस कंप्यूटर पर इस खाते के लिए आपका जर्नल नहीं चल रहा है, इसलिए खोलने के लिए कुछ नहीं है। उसे { $literal_1 } से शुरू करें।

journal.cli.host.open.socket.linux.old.running.older.than.this.command = आपका चल रहा जर्नल इस कमांड से पुराना है। उसे { $literal_1 } और फिर { $literal_2 } से दोबारा शुरू करें, फिर कोशिश करें।

journal.cli.host.open.socket.mac.down.isn.t.running.for.this = इस कंप्यूटर पर इस खाते के लिए आपका जर्नल नहीं चल रहा है, इसलिए खोलने के लिए कुछ नहीं है। उसे शुरू करने के लिए जर्नल ऐप खोलें।

journal.cli.host.open.socket.mac.old.running.older.than.this.command = आपका चल रहा जर्नल इस कमांड से पुराना है। जर्नल ऐप बंद करके फिर खोलें, फिर कोशिश करें।

journal.cli.host.open.socket.windows.down.isn.t.running.for.this = इस कंप्यूटर पर इस खाते के लिए आपका जर्नल नहीं चल रहा है, इसलिए खोलने के लिए कुछ नहीं है। उसे जर्नल ऐप से शुरू करें, फिर कोशिश करें।

journal.cli.host.open.socket.windows.old.running.older.than.this.command = आपका चल रहा जर्नल इस कमांड से पुराना है। उसे जर्नल ऐप से दोबारा शुरू करें, फिर कोशिश करें।

journal.cli.host.open.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.parser.convey.argument.journal.expected.one.argument = { $command }: त्रुटि: आर्ग्युमेंट { $flag } के लिए एक मान चाहिए

journal.cli.host.parser.convey.argument.port.expected.one.argument = { $command }: त्रुटि: आर्ग्युमेंट { $flag } के लिए एक मान चाहिए

journal.cli.host.parser.convey.argument.port.invalid.int.value = { $command }: त्रुटि: आर्ग्युमेंट { $flag } के लिए अमान्य पूर्णांक

journal.cli.host.parser.convey.argument.port.invalid.int.value.value = { $command }: त्रुटि: आर्ग्युमेंट { $flag } के लिए अमान्य पूर्णांक: '{ $value }'

journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535 = { $command }: त्रुटि: आर्ग्युमेंट { $flag } का मान 1 और 65535 के बीच होना चाहिए

journal.cli.host.parser.convey.the.following.arguments.are.required.port = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $flag }

journal.cli.host.parser.convey.unrecognized.arguments.arguments = { $command }: त्रुटि: ये आर्ग्युमेंट पहचाने नहीं गए: { $arguments }

journal.cli.host.parser.cortex.unrecognized.arguments.arguments = { $command }: त्रुटि: ये आर्ग्युमेंट पहचाने नहीं गए: { $arguments }

journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value = { $command }: त्रुटि: आर्ग्युमेंट { $flag } के लिए अमान्य पूर्णांक: '{ $value }'

journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535 = { $command }: त्रुटि: आर्ग्युमेंट { $flag } का मान 1 और 65535 के बीच होना चाहिए

journal.cli.host.parser.grab.argument.out.expected.one.argument = { $command }: त्रुटि: आर्ग्युमेंट { $flag } के लिए एक मान चाहिए

journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode = { $command }: त्रुटि: पाथ टोकन मान्य Unicode में होने चाहिए

journal.cli.host.parser.grab.unrecognized.arguments.arguments = { $command }: त्रुटि: ये आर्ग्युमेंट पहचाने नहीं गए: { $arguments }

journal.cli.host.parser.mcp.activity.expected.argument.after.name = { $command }: त्रुटि: { $name } के बाद एक आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000 = { $command }: त्रुटि: { $flag } का मान 1 और 1000 के बीच होना चाहिए

journal.cli.host.parser.mcp.activity.must.be.nonempty.name = { $command }: त्रुटि: { $name } खाली नहीं होना चाहिए

journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other = { $command }: त्रुटि: विकल्प { $other } पहचाना नहीं गया। मान्य विकल्प: { $flag }, { $flag_2 }, { $flag_3 }, { $flag_4 }, { $flag_5 }, { $flag_6 }, { $flag_7 }, { $flag_8 }, { $flag_9 }

journal.cli.host.parser.mcp.connect.unexpected.arg = { $command }: त्रुटि: { $subcommand } के लिए आर्ग्युमेंट पहचाना नहीं गया: { $value }

journal.cli.host.parser.mcp.invalid.mcp.command.value = { $command }: त्रुटि: अमान्य { $term } कमांड: { $value }

journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटि: client-id खाली नहीं होना चाहिए और मान्य { $term } होना चाहिए

journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument = { $command }: त्रुटि: ठीक एक { $flag } { $argument } आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value = { $command }: त्रुटि: अमान्य { $term } oauth कमांड: { $value }

journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument = { $command }: त्रुटि: वैकल्पिक आर्ग्युमेंट { $syntax } अपेक्षित था

journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value = { $command }: त्रुटि: अमान्य { $term } pairing कमांड: { $value }

journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname = { $command }: त्रुटि: कनेक्शन का रास्ता पहचाना नहीं गया। इनमें से एक चुनें: { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }

journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value = { $command }: त्रुटि: अमान्य { $term } permission कमांड: { $value }

journal.cli.host.parser.mcp.permission.set.at.least.one.category.is.required = { $command }: त्रुटि: कम से कम एक { $flag } ज़रूरी है

journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty = { $command }: त्रुटि: श्रेणी खाली नहीं होनी चाहिए

journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटि: श्रेणी खाली नहीं होनी चाहिए और मान्य { $term } होनी चाहिए

journal.cli.host.parser.mcp.permission.set.expected.argument.after.category = { $command }: त्रुटि: { $flag } के बाद एक आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet = { $command }: त्रुटि: { $flag } के बाद एक आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision = { $command }: त्रुटि: { $flag } के बाद एक आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty = { $command }: त्रुटि: पहलू का नाम खाली नहीं होना चाहिए

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटि: पहलू का नाम खाली नहीं होना चाहिए और मान्य { $term } होना चाहिए

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty = { $command }: त्रुटि: जगहों के विवरण का स्तर खाली नहीं होना चाहिए

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटि: जगहों के विवरण का स्तर खाली नहीं होना चाहिए और मान्य { $term } होना चाहिए

journal.cli.host.parser.mcp.permission.set.places.precision.repeated = { $command }: त्रुटि: { $flag } सिर्फ़ एक बार दे सकते हैं

journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.mcp.probe.arguments.is.required = { $command }: त्रुटि: { $flag } ज़रूरी है

journal.cli.host.parser.mcp.probe.expected.argument.after.arguments = { $command }: त्रुटि: { $flag } के बाद एक आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.probe.expected.argument.after.tool = { $command }: त्रुटि: { $flag } के बाद एक आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.probe.tool.is.required = { $command }: त्रुटि: { $flag } ज़रूरी है

journal.cli.host.parser.mcp.required.v2 = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $literal_0 }, { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token = { $command }: त्रुटि: { $flag } को { $flag_2 } के साथ इस्तेमाल नहीं कर सकते

journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty = { $command }: त्रुटि: बनाए जाने का टाइमस्टैम्प खाली नहीं होना चाहिए

journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटि: बनाए जाने का टाइमस्टैम्प खाली नहीं होना चाहिए और मान्य { $term } होना चाहिए

journal.cli.host.parser.mcp.target.expected.argument.after.created = { $command }: त्रुटि: { $flag } के बाद एक आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.target.expected.argument.after.oauth = { $command }: त्रुटि: { $flag } के बाद एक आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.target.expected.argument.after.token = { $command }: त्रुटि: { $flag } के बाद एक आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty = { $command }: त्रुटि: oauth client-id खाली नहीं होना चाहिए

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटि: oauth client-id खाली नहीं होना चाहिए और मान्य { $term } होना चाहिए

journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required = { $command }: त्रुटि: { $flag } और { $flag_2 } में से एक ज़रूरी है

journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both = { $command }: त्रुटि: { $flag } या { $flag_2 } में से कोई एक दें, दोनों नहीं

journal.cli.host.parser.mcp.target.token.label.must.be.nonempty = { $command }: त्रुटि: टोकन का लेबल खाली नहीं होना चाहिए

journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटि: टोकन का लेबल खाली नहीं होना चाहिए और मान्य { $term } होना चाहिए

journal.cli.host.parser.mcp.target.unexpected.argument.option = { $command }: त्रुटि: अनपेक्षित आर्ग्युमेंट: { $option }

journal.cli.host.parser.mcp.the.following.arguments.are.required.service.local.door.status.token.pairing.oauth.permission.activity.probe = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value = { $command }: त्रुटि: अमान्य { $term } token कमांड: { $value }

journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument = { $command }: त्रुटि: ठीक एक { $flag } { $argument } आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटि: लेबल खाली नहीं होना चाहिए और मान्य { $term } होना चाहिए

journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $flag } { $argument }

journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.schedule.unrecognized.arguments.arguments = { $command }: त्रुटि: ये आर्ग्युमेंट पहचाने नहीं गए: { $arguments }

journal.cli.host.parser.spl.invalid.choice.choose.from.service.value = { $command }: त्रुटि: अमान्य चुनाव: { $value } ({ $literal } में से चुनें)

journal.cli.host.parser.spl.the.following.arguments.are.required.service = { $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $literal }

journal.cli.host.parser.spl.unrecognized.arguments.arguments = { $command }: त्रुटि: ये आर्ग्युमेंट पहचाने नहीं गए: { $arguments }

journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated = { $command }: त्रुटि: आर्ग्युमेंट { $flag } एक से ज़्यादा बार नहीं दे सकते

journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument = { $command }: त्रुटि: आर्ग्युमेंट { $flag } के लिए एक मान चाहिए

journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value = { $command }: त्रुटि: आर्ग्युमेंट { $flag } के लिए अमान्य पूर्णांक

journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value = { $command }: त्रुटि: दिन 8 अंकों का होना चाहिए ({ $argument }), मिला { $value }

journal.cli.host.process.admission = जर्नल के प्रोसेस को चलाने की अनुमति नहीं मिली: { $error }

journal.cli.host.read.error.error.solstone.observe.utils.error.reading = { $literal_error_solstone_observe_utils }:{ $path } पढ़ने में त्रुटि: { $error }

journal.cli.host.render.oauth.store.error.no.active.pairing.code = { $command_solstone_journal_mcp } { $command } { $operation }: कोई सक्रिय जोड़ी कोड नहीं है

journal.cli.host.render.oauth.store.error.no.such.oauth.client = { $command_solstone_journal_mcp } { $command } { $operation }: ऐसा कोई { $literal_oauth } क्लाइंट नहीं है

journal.cli.host.render.supervisor.host.outcome.supervisor.failed.to.boot = सुपरवाइज़र शुरू नहीं हो सका: { $reason }

journal.cli.host.render.supervisor.host.outcome.supervisor.lifecycle.shutdown.failed.cause.readiness.self.heartbeat.identity = सुपरवाइज़र का जीवनचक्र बंद नहीं हो सका: cause={ $cause }, readiness={ $readiness }, self_heartbeat={ $self_heartbeat }, identity={ $identity }

journal.cli.host.render.token.store.error.token = { $command_solstone_journal_mcp_token } { $operation }: { $error }

journal.cli.host.render.token.store.error.token.a.bearer.token.already.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: लेबल { $label } के लिए बेयरर टोकन पहले से है

journal.cli.host.render.token.store.error.token.invalid.label = { $command_solstone_journal_mcp_token } { $operation }: अमान्य लेबल: { $error }

journal.cli.host.render.token.store.error.token.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: लेबल { $label } के लिए कोई बेयरर टोकन नहीं है

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.oauth.store = { $command_solstone_journal_mcp }: oauth स्टोर में क्वेरी विफल रही: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.token.store = { $command_solstone_journal_mcp }: टोकन स्टोर में क्वेरी विफल रही: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.multiple.oauth.grants.matched.client.id.specify = { $command_solstone_journal_mcp }: { $literal_client_id } { $client_id } से कई { $literal_oauth } अनुमतियाँ मेल खाती हैं। { $literal_created } { $timestamp_arg } दें।

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp }: लेबल { $label } के लिए कोई बेयरर टोकन नहीं है

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.oauth.grant.found.matching.client.id = { $command_solstone_journal_mcp }: { $literal_client_id } { $client_id } से मेल खाती कोई { $literal_oauth } अनुमति नहीं मिली।

journal.cli.host.schedule.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }शेड्यूल पर रखे गए काम दिखाएँ{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }डीबग लॉग चालू करें{ $line_break }

journal.cli.host.schedule.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.sense.help = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }{ $line_break }डेटा लेने वाले observe घटक की फ़ाइलों की प्रोसेसिंग एक जगह करें{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_13 }नई फ़ाइलों की प्रतीक्षा की जगह दिए गए दिन ({ $argument } फ़ॉर्मैट) की फ़ाइलें प्रोसेस करें{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_2 }{ $flag } इस्तेमाल करते समय एक साथ स्क्रीन विवरण बनाने वाले कामों की सीमा (डिफ़ॉल्ट: 1)।{ $line_break }{ $spaces_2 }{ $flag_14 } { $choices }{ $line_break }{ $spaces_24 }मौजूदा स्क्रीन या ऑडियो नतीजे मिटाएँ और दोबारा प्रोसेस करें (इसके लिए { $flag } चाहिए){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_5 }सिर्फ़ एक खंड तक सीमित करें ({ $argument_19 } फ़ॉर्मैट, इसके लिए { $flag } चाहिए){ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_7 }सिर्फ़ एक डेटा स्ट्रीम तक सीमित करें (इसके लिए { $flag } चाहिए){ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_13 }बिना बदलाव किए दिखाएँ कि क्या प्रोसेस होगा (या { $flag_14 } के साथ क्या मिटेगा){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_9 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_11 }डीबग लॉग चालू करें{ $line_break }

journal.cli.host.sense.sense.batch.failed = sense की बैच प्रोसेसिंग विफल रही: { $error }

journal.cli.host.sense.sense.parent.loss.admission.failed = पैरेंट प्रोसेस खोने की स्थिति में sense को चलाने की अनुमति नहीं मिली: { $error }

journal.cli.host.sense.service.sense.service.failed = sense सेवा विफल रही: { $class }

journal.cli.host.sense.usage = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }

journal.cli.host.service.argument.port = त्रुटि: अनपेक्षित आर्ग्युमेंट '{ $text }'। पोर्ट { $flag } { $port } के रूप में दें।

journal.cli.host.service.argument.range = त्रुटि: अनपेक्षित आर्ग्युमेंट '{ $text }'। 1 और 65535 के बीच का पोर्ट { $flag } { $argument } के रूप में दें।

journal.cli.host.service.argument.unexpected = त्रुटि: अनपेक्षित आर्ग्युमेंट '{ $text }'। पोर्ट { $flag } { $argument } के रूप में दें।

journal.cli.host.service.conflicting.absent.systemd.state = { $systemd } में सेवा मौजूद न होने की स्थिति परस्पर विरोधी है

journal.cli.host.service.could.not.clear.the.service.s.ready.state = सेवा की तैयार स्थिति हटाई नहीं जा सकी: { $error }

journal.cli.host.service.could.not.find.the.solstone.installation.from = { $path } से { $solstone } का इंस्टॉलेशन नहीं मिला।

journal.cli.host.service.could.not.resolve.journal = जर्नल का पता नहीं चला।

journal.cli.host.service.could.not.resolve.the.solstone.executable = { $solstone } चलाने की फ़ाइल का पता नहीं चला: { $error }

journal.cli.host.service.could.not.verify.the.saved.installation = सहेजे गए इंस्टॉलेशन की पुष्टि नहीं हो सकी: { $error }

journal.cli.host.service.could.not.verify.the.solstone.installation = { $solstone } के इंस्टॉलेशन की पुष्टि नहीं हो सकी: { $error }

journal.cli.host.service.could.not.verify.the.solstone.setup.storage = { $solstone } के सेटअप स्टोरेज की पुष्टि नहीं हो सकी: { $error }

journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal = पुष्टि नहीं हो सकी कि सेवा इस जर्नल का इस्तेमाल करती है। उसकी सहेजी जगह अपडेट करने के लिए '{ $setup }' चलाएँ।

journal.cli.host.service.create.service.directory = सेवा की डायरेक्टरी बनाने में त्रुटि: { $source }

journal.cli.host.service.create.service.health.directory = सेवा की स्थिति की डायरेक्टरी बनाने में त्रुटि: { $source }

journal.cli.host.service.duplicate.systemd.property = { $systemd } की प्रॉपर्टी दो बार है: { $key }

journal.cli.host.service.entry.is.not.a.regular.file = प्रविष्टि सामान्य फ़ाइल नहीं है।

journal.cli.host.service.error.details = त्रुटि: { $detail }

journal.cli.host.service.executable.parent = सेवा की प्रोग्राम फ़ाइल की मूल डायरेक्टरी नहीं है।

journal.cli.host.service.file.absent = { $operation ->
    [change-journal-folder] सेवा का जर्नल फ़ोल्डर नहीं बदला: { $path } मौजूद नहीं है।
    [install] सेवा इंस्टॉल नहीं हुई: { $path } मौजूद नहीं है।
    [operate] सेवा नहीं चलाई गई: { $path } मौजूद नहीं है।
    [restart] सेवा दोबारा शुरू नहीं हुई: { $path } मौजूद नहीं है।
    [route-repair] सेवा का रास्ता नहीं सुधारा गया: { $path } मौजूद नहीं है।
    [status] सेवा की स्थिति नहीं मिली: { $path } मौजूद नहीं है।
    [stop] सेवा नहीं रोकी गई: { $path } मौजूद नहीं है।
   *[uninstall] सेवा अनइंस्टॉल नहीं हुई: { $path } मौजूद नहीं है।
}

journal.cli.host.service.file.foreign = { $operation ->
    [change-journal-folder] सेवा का जर्नल फ़ोल्डर नहीं बदला: { $path } की पहचान जर्नल की बनाई सेवा फ़ाइल के रूप में नहीं हुई।
    [install] सेवा इंस्टॉल नहीं हुई: { $path } की पहचान जर्नल की बनाई सेवा फ़ाइल के रूप में नहीं हुई।
    [operate] सेवा नहीं चलाई गई: { $path } की पहचान जर्नल की बनाई सेवा फ़ाइल के रूप में नहीं हुई।
    [restart] सेवा दोबारा शुरू नहीं हुई: { $path } की पहचान जर्नल की बनाई सेवा फ़ाइल के रूप में नहीं हुई।
    [route-repair] सेवा का रास्ता नहीं सुधारा गया: { $path } की पहचान जर्नल की बनाई सेवा फ़ाइल के रूप में नहीं हुई।
    [status] सेवा की स्थिति नहीं मिली: { $path } की पहचान जर्नल की बनाई सेवा फ़ाइल के रूप में नहीं हुई।
    [stop] सेवा नहीं रोकी गई: { $path } की पहचान जर्नल की बनाई सेवा फ़ाइल के रूप में नहीं हुई।
   *[uninstall] सेवा अनइंस्टॉल नहीं हुई: { $path } की पहचान जर्नल की बनाई सेवा फ़ाइल के रूप में नहीं हुई।
}

journal.cli.host.service.file.managed = { $operation ->
    [change-journal-folder] सेवा का जर्नल फ़ोल्डर नहीं बदला: { $path } मैनेज की गई फ़ाइल है।
    [install] सेवा इंस्टॉल नहीं हुई: { $path } मैनेज की गई फ़ाइल है।
    [operate] सेवा नहीं चलाई गई: { $path } मैनेज की गई फ़ाइल है।
    [restart] सेवा दोबारा शुरू नहीं हुई: { $path } मैनेज की गई फ़ाइल है।
    [route-repair] सेवा का रास्ता नहीं सुधारा गया: { $path } मैनेज की गई फ़ाइल है।
    [status] सेवा की स्थिति नहीं मिली: { $path } मैनेज की गई फ़ाइल है।
    [stop] सेवा नहीं रोकी गई: { $path } मैनेज की गई फ़ाइल है।
   *[uninstall] सेवा अनइंस्टॉल नहीं हुई: { $path } मैनेज की गई फ़ाइल है।
}

journal.cli.host.service.file.unknown = { $operation ->
    [change-journal-folder] सेवा का जर्नल फ़ोल्डर नहीं बदला: सेवा फ़ाइल { $path } की पुष्टि नहीं हो सकी: { $cause }
    [install] सेवा इंस्टॉल नहीं हुई: सेवा फ़ाइल { $path } की पुष्टि नहीं हो सकी: { $cause }
    [operate] सेवा नहीं चलाई गई: सेवा फ़ाइल { $path } की पुष्टि नहीं हो सकी: { $cause }
    [restart] सेवा दोबारा शुरू नहीं हुई: सेवा फ़ाइल { $path } की पुष्टि नहीं हो सकी: { $cause }
    [route-repair] सेवा का रास्ता नहीं सुधारा गया: सेवा फ़ाइल { $path } की पुष्टि नहीं हो सकी: { $cause }
    [status] सेवा की स्थिति नहीं मिली: सेवा फ़ाइल { $path } की पुष्टि नहीं हो सकी: { $cause }
    [stop] सेवा नहीं रोकी गई: सेवा फ़ाइल { $path } की पुष्टि नहीं हो सकी: { $cause }
   *[uninstall] सेवा अनइंस्टॉल नहीं हुई: सेवा फ़ाइल { $path } की पुष्टि नहीं हो सकी: { $cause }
}

journal.cli.host.service.incomplete.systemd.property.set = { $systemd } की प्रॉपर्टी का समूह अधूरा है।

journal.cli.host.service.inspect.launchd.directory = { $launchd } डायरेक्टरी की जाँच में त्रुटि: { $error }

journal.cli.host.service.inspect.service.directory = सेवा की डायरेक्टरी की जाँच में त्रुटि: { $error }

journal.cli.host.service.inspect.service.health.directory = सेवा की स्थिति की डायरेक्टरी की जाँच में त्रुटि: { $error }

journal.cli.host.service.inspect.service.journal.root = सेवा के जर्नल रूट की जाँच में त्रुटि: { $error }

journal.cli.host.service.inspect.stale.launchd.unit = पुरानी { $launchd } यूनिट की जाँच में त्रुटि: { $error }

journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder = नए जर्नल फ़ोल्डर के इंतज़ार में इंस्टॉलेशन बदल गया।

journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is = { $launchd } ने अनलोड करने का अनुरोध स्वीकार किया, पर सेवा अब भी मौजूद है।

journal.cli.host.service.launchd.directory.is.not.a.real.directory = { $launchd } डायरेक्टरी वास्तविक डायरेक्टरी नहीं है।

journal.cli.host.service.launchd.observation.was.not.utf = { $launchd } से मिली जानकारी UTF-8 में नहीं थी।

journal.cli.host.service.launchd.omitted.or.malformed.arguments = { $launchd } से आर्ग्युमेंट नहीं मिले या उनका फ़ॉर्मैट गलत था।

journal.cli.host.service.launchd.omitted.the.runtime.state = { $launchd } ने रनटाइम की स्थिति नहीं दी।

journal.cli.host.service.malformed.systemd.property = { $systemd } प्रॉपर्टी का फ़ॉर्मैट गलत है।

journal.cli.host.service.manager.disable.service = सेवा बंद करने में विफलता: { $result }

journal.cli.host.service.manager.disable.stale.service = पुरानी सेवा बंद करने में विफलता: { $result }

journal.cli.host.service.manager.enable.service = सेवा चालू करने में विफलता: { $result }

journal.cli.host.service.manager.load.installed.service = इंस्टॉल की गई सेवा लोड करने में विफलता: { $result }

journal.cli.host.service.manager.load.service = सेवा लोड करने में विफलता: { $result }

journal.cli.host.service.manager.load.service.after.changing.journal.folder = जर्नल फ़ोल्डर बदलने के बाद सेवा लोड करने में विफलता: { $result }

journal.cli.host.service.manager.reload.service.after.changing.journal.folder = जर्नल फ़ोल्डर बदलने के बाद सेवा फिर लोड करने में विफलता: { $result }

journal.cli.host.service.manager.reload.systemd = systemd फिर लोड करने में विफलता: { $result }

journal.cli.host.service.manager.reload.systemd.for.route.repair = सेवा का रास्ता सुधारने के लिए systemd फिर लोड करने में विफलता: { $result }

journal.cli.host.service.manager.request.launchd.unload = launchd में अनलोड का अनुरोध विफल रहा: { $result }

journal.cli.host.service.manager.restart.service = सेवा दोबारा शुरू करने में विफलता: { $result }

journal.cli.host.service.manager.restart.service.for.route.repair = सेवा का रास्ता सुधारने के लिए उसे दोबारा शुरू करने में विफलता: { $result }

journal.cli.host.service.manager.start.after.changing.journal.folder = जर्नल फ़ोल्डर बदलने के बाद शुरू करने में विफलता: { $result }

journal.cli.host.service.manager.start.service = सेवा शुरू करने में विफलता: { $result }

journal.cli.host.service.manager.stop.service = सेवा रोकने में विफलता: { $result }

journal.cli.host.service.manager.stop.service.before.changing.journal.folder = जर्नल फ़ोल्डर बदलने से पहले सेवा रोकने में विफलता: { $result }

journal.cli.host.service.manager.stop.service.before.restart = दोबारा शुरू करने से पहले सेवा रोकने में विफलता: { $result }

journal.cli.host.service.manager.stop.stale.service = पुरानी सेवा रोकने में विफलता: { $result }

journal.cli.host.service.manager.unload.stale.launchd.service = पुरानी launchd सेवा अनलोड करने में विफलता: { $result }

journal.cli.host.service.manager.unload.stale.service = पुरानी सेवा अनलोड करने में विफलता: { $result }

journal.cli.host.service.metadata = मेटाडेटा: { $error }

journal.cli.host.service.open.your.journal = अपना जर्नल खोलें: { $url }

journal.cli.host.service.open.your.journal.solstone.journal.open = अपना जर्नल खोलें: { $open }

journal.cli.host.service.parse.stale.launchd.unit = पुरानी { $launchd } यूनिट का फ़ॉर्मैट पढ़ने में त्रुटि: { $error }

journal.cli.host.service.port.invalid = त्रुटि: अमान्य पोर्ट '{ $value }'

journal.cli.host.service.preserved.service.unit = सेवा की यूनिट { $path } रखी गई

journal.cli.host.service.read = पढ़ने में त्रुटि: { $error }

journal.cli.host.service.ready.timeout = सेवा 120 सेकंड के भीतर तैयार नहीं हुई।

journal.cli.host.service.recheck.stale.launchd.unit = पुरानी { $launchd } यूनिट की दोबारा जाँच में त्रुटि: { $error }

journal.cli.host.service.registration.a.different.unit.answers.to.this.name = { $operation ->
     [change-journal-folder] जर्नल फ़ोल्डर बदलना रोका गया। इस नाम पर दूसरी यूनिट जवाब देती है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [clean-stale-launchd-service] पुरानी launchd सेवा हटाना रोका गया। इस नाम पर दूसरी यूनिट जवाब देती है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद पुरानी launchd सेवा हटाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [install] सेवा इंस्टॉल करना रोका गया। इस नाम पर दूसरी यूनिट जवाब देती है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा इंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [operate] सेवा चलाना रोका गया। इस नाम पर दूसरी यूनिट जवाब देती है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चलाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [start-after-changing-journal-folder] जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करना रोका गया। इस नाम पर दूसरी यूनिट जवाब देती है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [status] सेवा की स्थिति देखना रोका गया। इस नाम पर दूसरी यूनिट जवाब देती है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा की स्थिति देखें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [stop] सेवा रोकना रोका गया। इस नाम पर दूसरी यूनिट जवाब देती है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रोकें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [uninstall] सेवा अनइंस्टॉल करना रोका गया। इस नाम पर दूसरी यूनिट जवाब देती है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा अनइंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [up] सेवा चालू करना रोका गया। इस नाम पर दूसरी यूनिट जवाब देती है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चालू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [verify-service-stop] सेवा रुकने की पुष्टि करना रोका गया। इस नाम पर दूसरी यूनिट जवाब देती है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रुकने की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
    *[verify-unload] अनलोड की पुष्टि करना रोका गया। इस नाम पर दूसरी यूनिट जवाब देती है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद अनलोड की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
}

journal.cli.host.service.registration.the.launch.agent.is.not.the.one.journal.manages = { $operation ->
     [change-journal-folder] जर्नल फ़ोल्डर बदलना रोका गया। यह वह launch agent नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [clean-stale-launchd-service] पुरानी launchd सेवा हटाना रोका गया। यह वह launch agent नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद पुरानी launchd सेवा हटाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [install] सेवा इंस्टॉल करना रोका गया। यह वह launch agent नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा इंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [operate] सेवा चलाना रोका गया। यह वह launch agent नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चलाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [start-after-changing-journal-folder] जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करना रोका गया। यह वह launch agent नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [status] सेवा की स्थिति देखना रोका गया। यह वह launch agent नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा की स्थिति देखें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [stop] सेवा रोकना रोका गया। यह वह launch agent नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रोकें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [uninstall] सेवा अनइंस्टॉल करना रोका गया। यह वह launch agent नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा अनइंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [up] सेवा चालू करना रोका गया। यह वह launch agent नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चालू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [verify-service-stop] सेवा रुकने की पुष्टि करना रोका गया। यह वह launch agent नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रुकने की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
    *[verify-unload] अनलोड की पुष्टि करना रोका गया। यह वह launch agent नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद अनलोड की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
}

journal.cli.host.service.registration.the.launch.agent.s.program.is.not.a.journal = { $operation ->
     [change-journal-folder] जर्नल फ़ोल्डर बदलना रोका गया। launch agent का प्रोग्राम जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [clean-stale-launchd-service] पुरानी launchd सेवा हटाना रोका गया। launch agent का प्रोग्राम जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद पुरानी launchd सेवा हटाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [install] सेवा इंस्टॉल करना रोका गया। launch agent का प्रोग्राम जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा इंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [operate] सेवा चलाना रोका गया। launch agent का प्रोग्राम जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चलाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [start-after-changing-journal-folder] जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करना रोका गया। launch agent का प्रोग्राम जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [status] सेवा की स्थिति देखना रोका गया। launch agent का प्रोग्राम जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा की स्थिति देखें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [stop] सेवा रोकना रोका गया। launch agent का प्रोग्राम जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रोकें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [uninstall] सेवा अनइंस्टॉल करना रोका गया। launch agent का प्रोग्राम जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा अनइंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [up] सेवा चालू करना रोका गया। launch agent का प्रोग्राम जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चालू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [verify-service-stop] सेवा रुकने की पुष्टि करना रोका गया। launch agent का प्रोग्राम जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रुकने की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
    *[verify-unload] अनलोड की पुष्टि करना रोका गया। launch agent का प्रोग्राम जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद अनलोड की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
}

journal.cli.host.service.registration.the.unit.carries.a.drop.in.journal.did.not = { $operation ->
     [change-journal-folder] जर्नल फ़ोल्डर बदलना रोका गया। इस यूनिट में एक drop-in कॉन्फ़िगरेशन है जिसे जर्नल ने नहीं लिखा। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [clean-stale-launchd-service] पुरानी launchd सेवा हटाना रोका गया। इस यूनिट में एक drop-in कॉन्फ़िगरेशन है जिसे जर्नल ने नहीं लिखा। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद पुरानी launchd सेवा हटाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [install] सेवा इंस्टॉल करना रोका गया। इस यूनिट में एक drop-in कॉन्फ़िगरेशन है जिसे जर्नल ने नहीं लिखा। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा इंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [operate] सेवा चलाना रोका गया। इस यूनिट में एक drop-in कॉन्फ़िगरेशन है जिसे जर्नल ने नहीं लिखा। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चलाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [start-after-changing-journal-folder] जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करना रोका गया। इस यूनिट में एक drop-in कॉन्फ़िगरेशन है जिसे जर्नल ने नहीं लिखा। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [status] सेवा की स्थिति देखना रोका गया। इस यूनिट में एक drop-in कॉन्फ़िगरेशन है जिसे जर्नल ने नहीं लिखा। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा की स्थिति देखें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [stop] सेवा रोकना रोका गया। इस यूनिट में एक drop-in कॉन्फ़िगरेशन है जिसे जर्नल ने नहीं लिखा। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रोकें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [uninstall] सेवा अनइंस्टॉल करना रोका गया। इस यूनिट में एक drop-in कॉन्फ़िगरेशन है जिसे जर्नल ने नहीं लिखा। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा अनइंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [up] सेवा चालू करना रोका गया। इस यूनिट में एक drop-in कॉन्फ़िगरेशन है जिसे जर्नल ने नहीं लिखा। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चालू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [verify-service-stop] सेवा रुकने की पुष्टि करना रोका गया। इस यूनिट में एक drop-in कॉन्फ़िगरेशन है जिसे जर्नल ने नहीं लिखा। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रुकने की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
    *[verify-unload] अनलोड की पुष्टि करना रोका गया। इस यूनिट में एक drop-in कॉन्फ़िगरेशन है जिसे जर्नल ने नहीं लिखा। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद अनलोड की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
}

journal.cli.host.service.registration.the.unit.file.is.not.the.one.journal.manages = { $operation ->
     [change-journal-folder] जर्नल फ़ोल्डर बदलना रोका गया। यह वह यूनिट फ़ाइल नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [clean-stale-launchd-service] पुरानी launchd सेवा हटाना रोका गया। यह वह यूनिट फ़ाइल नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद पुरानी launchd सेवा हटाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [install] सेवा इंस्टॉल करना रोका गया। यह वह यूनिट फ़ाइल नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा इंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [operate] सेवा चलाना रोका गया। यह वह यूनिट फ़ाइल नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चलाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [start-after-changing-journal-folder] जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करना रोका गया। यह वह यूनिट फ़ाइल नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [status] सेवा की स्थिति देखना रोका गया। यह वह यूनिट फ़ाइल नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा की स्थिति देखें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [stop] सेवा रोकना रोका गया। यह वह यूनिट फ़ाइल नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रोकें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [uninstall] सेवा अनइंस्टॉल करना रोका गया। यह वह यूनिट फ़ाइल नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा अनइंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [up] सेवा चालू करना रोका गया। यह वह यूनिट फ़ाइल नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चालू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [verify-service-stop] सेवा रुकने की पुष्टि करना रोका गया। यह वह यूनिट फ़ाइल नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रुकने की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
    *[verify-unload] अनलोड की पुष्टि करना रोका गया। यह वह यूनिट फ़ाइल नहीं है जिसे जर्नल सँभालता है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद अनलोड की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
}

journal.cli.host.service.registration.the.unit.is.in.an.unexpected.state = { $operation ->
     [change-journal-folder] जर्नल फ़ोल्डर बदलना रोका गया। यूनिट की स्थिति अपेक्षित नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [clean-stale-launchd-service] पुरानी launchd सेवा हटाना रोका गया। यूनिट की स्थिति अपेक्षित नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद पुरानी launchd सेवा हटाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [install] सेवा इंस्टॉल करना रोका गया। यूनिट की स्थिति अपेक्षित नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा इंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [operate] सेवा चलाना रोका गया। यूनिट की स्थिति अपेक्षित नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चलाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [start-after-changing-journal-folder] जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करना रोका गया। यूनिट की स्थिति अपेक्षित नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [status] सेवा की स्थिति देखना रोका गया। यूनिट की स्थिति अपेक्षित नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा की स्थिति देखें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [stop] सेवा रोकना रोका गया। यूनिट की स्थिति अपेक्षित नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रोकें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [uninstall] सेवा अनइंस्टॉल करना रोका गया। यूनिट की स्थिति अपेक्षित नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा अनइंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [up] सेवा चालू करना रोका गया। यूनिट की स्थिति अपेक्षित नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चालू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [verify-service-stop] सेवा रुकने की पुष्टि करना रोका गया। यूनिट की स्थिति अपेक्षित नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रुकने की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
    *[verify-unload] अनलोड की पुष्टि करना रोका गया। यूनिट की स्थिति अपेक्षित नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद अनलोड की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
}

journal.cli.host.service.registration.the.unit.s.execstart.is.not.a.journal.launcher = { $operation ->
     [change-journal-folder] जर्नल फ़ोल्डर बदलना रोका गया। यूनिट की ExecStart वैल्यू जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [clean-stale-launchd-service] पुरानी launchd सेवा हटाना रोका गया। यूनिट की ExecStart वैल्यू जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद पुरानी launchd सेवा हटाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [install] सेवा इंस्टॉल करना रोका गया। यूनिट की ExecStart वैल्यू जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा इंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [operate] सेवा चलाना रोका गया। यूनिट की ExecStart वैल्यू जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चलाएँ। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [start-after-changing-journal-folder] जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करना रोका गया। यूनिट की ExecStart वैल्यू जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [status] सेवा की स्थिति देखना रोका गया। यूनिट की ExecStart वैल्यू जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा की स्थिति देखें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [stop] सेवा रोकना रोका गया। यूनिट की ExecStart वैल्यू जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रोकें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [uninstall] सेवा अनइंस्टॉल करना रोका गया। यूनिट की ExecStart वैल्यू जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा अनइंस्टॉल करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [up] सेवा चालू करना रोका गया। यूनिट की ExecStart वैल्यू जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा चालू करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
     [verify-service-stop] सेवा रुकने की पुष्टि करना रोका गया। यूनिट की ExecStart वैल्यू जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद सेवा रुकने की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
    *[verify-unload] अनलोड की पुष्टि करना रोका गया। यूनिट की ExecStart वैल्यू जर्नल लॉन्चर नहीं है। जर्नल उसे बदलकर नहीं लिखेगा। अगर यह सेटअप आपने जानबूझकर रखा है, तो खुद अनलोड की पुष्टि करें। Linux पर: `{ $restart_command }`। फिर `{ $inspect_command }` से चल रहे बिल्ड की पुष्टि करें।
}

journal.cli.host.service.registration.unknown = { $operation ->
     [change-journal-folder] जर्नल फ़ोल्डर बदलना: सेवा के रजिस्ट्रेशन की जाँच नहीं हो सकी: { $cause }
     [clean-stale-launchd-service] पुरानी launchd सेवा हटाना: सेवा के रजिस्ट्रेशन की जाँच नहीं हो सकी: { $cause }
     [install] सेवा इंस्टॉल करना: सेवा के रजिस्ट्रेशन की जाँच नहीं हो सकी: { $cause }
     [operate] सेवा चलाना: सेवा के रजिस्ट्रेशन की जाँच नहीं हो सकी: { $cause }
     [start-after-changing-journal-folder] जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करना: सेवा के रजिस्ट्रेशन की जाँच नहीं हो सकी: { $cause }
     [status] सेवा की स्थिति देखना: सेवा के रजिस्ट्रेशन की जाँच नहीं हो सकी: { $cause }
     [stop] सेवा रोकना: सेवा के रजिस्ट्रेशन की जाँच नहीं हो सकी: { $cause }
     [uninstall] सेवा अनइंस्टॉल करना: सेवा के रजिस्ट्रेशन की जाँच नहीं हो सकी: { $cause }
     [up] सेवा चालू करना: सेवा के रजिस्ट्रेशन की जाँच नहीं हो सकी: { $cause }
     [verify-service-stop] सेवा रुकने की पुष्टि करना: सेवा के रजिस्ट्रेशन की जाँच नहीं हो सकी: { $cause }
    *[verify-unload] अनलोड की पुष्टि करना: सेवा के रजिस्ट्रेशन की जाँच नहीं हो सकी: { $cause }
}

journal.cli.host.service.remove.service.unit = सेवा यूनिट हटाने में त्रुटि: { $error }

journal.cli.host.service.remove.stale.launchd.unit = पुरानी { $launchd } यूनिट हटाने में त्रुटि: { $error }

journal.cli.host.service.removed = { $path } हटाया गया

journal.cli.host.service.removed.stale.launchd.plist = पुरानी { $launchd } plist { $path } हटाई गई

journal.cli.host.service.removed.stale.service.registration = सेवा का पुराना रजिस्ट्रेशन हटाया गया

journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular = सेवा का रास्ता सुधारने वाला लॉन्चर चलाने योग्य सामान्य फ़ाइल नहीं है।

journal.cli.host.service.route.repair.service.launcher.is.unavailable = सेवा का रास्ता सुधारने वाला लॉन्चर उपलब्ध नहीं है: { $error }

journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail = सेवा का रास्ता सुधारने वाली यूनिट में कमांड का आखिरी हिस्सा अमान्य है।

journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart = सेवा का रास्ता सुधारने वाली यूनिट में अमान्य { $exec_start } है।

journal.cli.host.service.route.repair.service.unit.has.no.execstart = सेवा का रास्ता सुधारने वाली यूनिट में { $exec_start } नहीं है।

journal.cli.host.service.route.repair.service.unit.is.not.utf = सेवा का रास्ता सुधारने वाली यूनिट UTF-8 में नहीं है।

journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install = इसे इंस्टॉल करने के लिए '{ $setup }' या '{ $install }' चलाएँ।

journal.cli.host.service.scan.launchd.directory = { $launchd } डायरेक्टरी स्कैन करने में त्रुटि: { $error }

journal.cli.host.service.scan.launchd.entry = { $launchd } प्रविष्टि स्कैन करने में त्रुटि: { $error }

journal.cli.host.service.service.became.active.during.the.journal.folder.change = जर्नल फ़ोल्डर बदलते समय सेवा सक्रिय हो गई।

journal.cli.host.service.service.command.output.exceeded.kib = सेवा कमांड का आउटपुट 256 KiB से बड़ा था।

journal.cli.host.service.service.command.output.failed = सेवा कमांड का आउटपुट नहीं मिला: { $error }

journal.cli.host.service.service.command.spawn.failed = सेवा कमांड का प्रोसेस शुरू नहीं हो सका: { $error }

journal.cli.host.service.service.command.timed.out = सेवा कमांड की समय सीमा पूरी हुई।

journal.cli.host.service.service.command.wait.failed = सेवा कमांड के इंतज़ार में त्रुटि: { $error }

journal.cli.host.service.service.directory.contains.unsafe.component = सेवा डायरेक्टरी में असुरक्षित घटक है

journal.cli.host.service.service.directory.escaped.home = सेवा डायरेक्टरी होम डायरेक्टरी के बाहर चली गई।

journal.cli.host.service.service.enabled = सेवा चालू है

journal.cli.host.service.service.health.path.is.not.a.real.directory = सेवा की स्थिति का पाथ वास्तविक डायरेक्टरी नहीं है।

journal.cli.host.service.service.home = सेवा की होम डायरेक्टरी: { $error }

journal.cli.host.service.service.install.could.not.resolve.journal = service install: जर्नल का पता नहीं चला।

journal.cli.host.service.service.install.current.executable.has.no.directory = service install: मौजूदा प्रोग्राम फ़ाइल की डायरेक्टरी नहीं है।

journal.cli.host.service.service.install.invalid.installation.identity.arguments = service install: इंस्टॉलेशन पहचान के आर्ग्युमेंट अमान्य हैं: { $error }

journal.cli.host.service.service.install.requires.installation.identity.arguments = service install के लिए इंस्टॉलेशन पहचान के आर्ग्युमेंट चाहिए।

journal.cli.host.service.service.installed = service: इंस्टॉल है

journal.cli.host.service.service.journal.root.is.not.a.real.directory = सेवा का जर्नल रूट वास्तविक डायरेक्टरी नहीं है।

journal.cli.host.service.service.launcher.is.not.an.executable.regular.file = सेवा लॉन्चर चलाने योग्य सामान्य फ़ाइल नहीं है।

journal.cli.host.service.service.launcher.is.unavailable = सेवा लॉन्चर उपलब्ध नहीं है: { $error }

journal.cli.host.service.service.loaded.into.launchd = सेवा { $launchd } में लोड हुई

journal.cli.host.service.service.lock = सेवा का लॉक: { $error }

journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac = सेवाएँ सँभालने की सुविधा सिर्फ़ Linux और Mac पर समर्थित है।

journal.cli.host.service.service.not.installed = service: इंस्टॉल नहीं है

journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first = सेवा इंस्टॉल नहीं है। पहले '{ $install }' चलाएँ।

journal.cli.host.service.service.path.is.not.utf = सेवा का पाथ UTF-8 में नहीं है।

journal.cli.host.service.service.registration.has.no.matching.managed.file = सेवा के रजिस्ट्रेशन से मेल खाने वाली कोई मैनेज की गई फ़ाइल नहीं है।

journal.cli.host.service.service.registration.has.no.valid.port = सेवा के रजिस्ट्रेशन में मान्य पोर्ट नहीं है।

journal.cli.host.service.service.restarted = सेवा दोबारा शुरू हुई

journal.cli.host.service.service.runtime.state.was.unexpected = { $operation ->
    [change-journal-folder] जर्नल फ़ोल्डर बदलते समय सेवा की रनटाइम स्थिति अपेक्षित नहीं थी।
    [clean-stale-launchd-service] पुरानी launchd सेवा हटाते समय रनटाइम स्थिति अपेक्षित नहीं थी।
    [install] सेवा इंस्टॉल करते समय रनटाइम स्थिति अपेक्षित नहीं थी।
    [operate] सेवा चलाते समय रनटाइम स्थिति अपेक्षित नहीं थी।
    [start-after-changing-journal-folder] जर्नल फ़ोल्डर बदलने के बाद सेवा शुरू करते समय रनटाइम स्थिति अपेक्षित नहीं थी।
    [status] सेवा की स्थिति देखते समय रनटाइम स्थिति अपेक्षित नहीं थी।
    [stop] सेवा रोकते समय रनटाइम स्थिति अपेक्षित नहीं थी।
    [uninstall] सेवा अनइंस्टॉल करते समय रनटाइम स्थिति अपेक्षित नहीं थी।
    [up] सेवा चालू करते समय रनटाइम स्थिति अपेक्षित नहीं थी।
    [verify-service-stop] सेवा रुकने की पुष्टि करते समय रनटाइम स्थिति अपेक्षित नहीं थी।
   *[verify-unload] अनलोड की पुष्टि करते समय सेवा की रनटाइम स्थिति अपेक्षित नहीं थी।
}

journal.cli.host.service.service.started = सेवा शुरू हुई

journal.cli.host.service.service.stderr.reader.panicked = सेवा का stderr पढ़ने वाला घटक पैनिक के साथ बंद हुआ।

journal.cli.host.service.service.stderr.unavailable = सेवा का stderr उपलब्ध नहीं है।

journal.cli.host.service.service.stdout.reader.panicked = सेवा का stdout पढ़ने वाला घटक पैनिक के साथ बंद हुआ।

journal.cli.host.service.service.stdout.unavailable = सेवा का stdout उपलब्ध नहीं है।

journal.cli.host.service.service.stopped = सेवा रुक गई

journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be = सेवा रुक गई, पर उसकी तैयार स्थिति हटाई नहीं जा सकी: { $error }

journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written = लिखकर लागू करने से पहले सेवा यूनिट बदल गई। कुछ नहीं लिखा गया।

journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement = कार्रवाई के दौरान सेवा यूनिट बदल गई। उसकी जगह आई यूनिट जस की तस रखी गई।

journal.cli.host.service.service.unit.has.no.parent = सेवा यूनिट की मूल डायरेक्टरी नहीं है।

journal.cli.host.service.service.unit.has.no.trusted.home.ancestor = सेवा यूनिट के ऊपर भरोसेमंद होम डायरेक्टरी नहीं है।

journal.cli.host.service.service.unit.publication.failed = सेवा यूनिट लिखकर लागू नहीं हो सकी: { $error }

journal.cli.host.service.service.unit.published.with.uncertain.durability = सेवा यूनिट लिखकर लागू हुई, पर बदलाव के टिके रहने की पुष्टि नहीं है: { $other }

journal.cli.host.service.service.was.not.installed = सेवा इंस्टॉल नहीं हुई

journal.cli.host.service.sign.in.invalid = त्रुटि: { $flag } के लिए { $literal } या { $literal_3 } चाहिए

journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved = सफ़ाई के दौरान पुरानी { $launchd } plist बदल गई। { $path } जस की तस रखी गई।

journal.cli.host.service.stale.launchd.unit.has.a.foreign.label = पुरानी { $launchd } यूनिट का लेबल किसी और की यूनिट का है।

journal.cli.host.service.stale.launchd.unit.has.conflicting.program.fields = पुरानी { $launchd } यूनिट के प्रोग्राम फ़ील्ड एक-दूसरे से टकराते हैं।

journal.cli.host.service.stale.launchd.unit.has.no.label = पुरानी { $launchd } यूनिट में लेबल नहीं है।

journal.cli.host.service.stale.launchd.unit.has.no.launcher = पुरानी { $launchd } यूनिट में लॉन्चर नहीं है।

journal.cli.host.service.stale.launchd.unit.is.foreign.or.unrecognized = पुरानी { $launchd } यूनिट किसी और की है या पहचानी नहीं गई।

journal.cli.host.service.stale.launchd.unit.is.not.a.dictionary = पुरानी { $launchd } यूनिट डिक्शनरी नहीं है।

journal.cli.host.service.state.running = state: चल रही है ({ $manager })

journal.cli.host.service.state.stopped = state: रुकी है

journal.cli.host.service.subcommand.unknown = सबकमांड पहचाना नहीं गया: { $value }। उपलब्ध हैं: { $literal }

journal.cli.host.service.systemd.observation.was.not.utf = { $systemd } से मिली जानकारी UTF-8 में नहीं थी।

journal.cli.host.service.the.previous.service.did.not.stop.before.replacement = पिछली सेवा बदले जाने से पहले रुकी नहीं।

journal.cli.host.service.the.solstone.executable.has.no.containing.directory = { $solstone } की प्रोग्राम फ़ाइल की डायरेक्टरी नहीं है।

journal.cli.host.service.unit.exceeds.mib = यूनिट 1 MiB से बड़ी है।

journal.cli.host.service.unit.path.has.no.trusted.home.ancestor = यूनिट के पाथ के ऊपर भरोसेमंद होम डायरेक्टरी नहीं है।

journal.cli.host.service.unrecognized.systemd.active.substate.pair = { $systemd } का active/substate जोड़ा पहचाना नहीं गया।

journal.cli.host.service.unsafe.service.directory = सेवा की असुरक्षित डायरेक्टरी: { $path }

journal.cli.host.service.usage = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $spaces_2 }(डिफ़ॉल्ट: 5015, सिर्फ़ { $term }){ $line_break }{ $spaces_7 }{ $syntax_7 }{ $spaces_2 }(दोबारा शुरू करें। इंस्टॉल न हो तो { $flag } कुछ नहीं करता){ $line_break }{ $spaces_7 }{ $syntax_9 }{ $spaces_29 }(शुरू करें और स्थिति दिखाएँ। सेवा इंस्टॉल होनी चाहिए){ $line_break }{ $spaces_7 }{ $syntax_11 }{ $spaces_27 }(रोकें){ $line_break }

journal.cli.host.service.windows.only = सेवा का यह कमांड सिर्फ़ Windows पर उपलब्ध है।

journal.cli.host.service.wrote = { $path } लिखी गई।

journal.cli.host.settings.bind = convey{ $line_break }{ $space_2 }bind:{ $space_14 }{ $address }

journal.cli.host.settings.convey.error.argument.convey.command.invalid.choice.choose.from.status = { $command }: त्रुटि: आर्ग्युमेंट { $literal } के लिए अमान्य चुनाव: '{ $value }' ({ $literal_3 } में से चुनें)

journal.cli.host.settings.convey.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_4 }convey का bind पता और डैशबोर्ड { $term } की स्थिति दिखाएँ{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.settings.convey.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.settings.error.argument.section.invalid.choice.choose.from.convey = { $command }: त्रुटि: आर्ग्युमेंट { $literal } के लिए अमान्य चुनाव: '{ $value }' ({ $literal_3 } में से चुनें)

journal.cli.host.settings.error.unrecognized.arguments = { $command }: त्रुटि: ये आर्ग्युमेंट पहचाने नहीं गए: { $value }

journal.cli.host.settings.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }स्थानीय जर्नल की सेटिंग्स सँभालें{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_7 }convey की सेटिंग्स सँभालें{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_2 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }डीबग लॉग चालू करें{ $line_break }

journal.cli.host.settings.open = इससे खोलें:{ $space_6 }{ $command }

journal.cli.host.settings.port.read = त्रुटि: { $path }: { $detail }

journal.cli.host.settings.status.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }मशीन से पढ़ी जा सकने वाली स्थिति दिखाएँ।{ $line_break }

journal.cli.host.settings.url = डैशबोर्ड का URL:{ $space_5 }{ $url }

journal.cli.host.settings.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.setup.error = { $literal }: त्रुटि: { $detail }

journal.cli.host.setup.usage = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $spaces_21 }{ $syntax_8 }{ $line_break }{ $spaces_21 }{ $syntax_9 } (सिर्फ़ { $term }){ $line_break }

journal.cli.host.spl.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }डीबग लॉग चालू करें{ $line_break }

journal.cli.host.spl.service.spl.service.failed = spl सेवा विफल रही: { $class }

journal.cli.host.spl.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.start.help = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $line_break }जर्नल के सिस्टम की स्थिति देखें{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } पोर्ट (0 = उपलब्ध पोर्ट अपने आप चुनें){ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }आधी रात की दैनिक प्रोसेसिंग बंद रखें{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $term_17 } सर्वर शुरू न करें (डीबग करने के लिए{ $line_break }{ $spaces_21 }उसे खुद चलाएँ){ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_11 }निजी नेटवर्क का रिले शुरू न करें{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_8 }{ $term } वेब ऐप शुरू न करें{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_6 }शेड्यूल इंजन सेट अप या चालू न करें{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_4 }ज़रूरी रखें कि सीधा पैरेंट प्रोसेस चलता रहे{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_2 }जर्नल की सामान्य खोज की जगह इस पाथ को{ $line_break }{ $spaces_21 }जर्नल रूट के रूप में इस्तेमाल करें।{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }जोड़ी बने डिवाइस के कनेक्शन का पोर्ट (डिफ़ॉल्ट: 7657){ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_6 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_29 }{ $spaces_8 }डीबग लॉग चालू करें{ $line_break }

journal.cli.host.start.usage = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.admission.wait.active = एक और { $brand } स्टार्ट को जर्नल की हाल की गतिविधि मिली और वह इंतज़ार कर रहा है।{ $break_line }उसके इंतज़ार में रहते हुए यह स्टार्ट आगे नहीं बढ़ा।{ $break_line }थोड़ी देर रुकें, फिर कोशिश करें।

journal.cli.host.supervisor.admission.wait.terminal = दूसरे रन के हाल में सक्रिय होने का संकेत मिला है।{ $break_line }वह संकेत मौजूद था, इसलिए solstone ऐप शुरू नहीं हुआ।{ $break_line }थोड़ी देर रुकें, फिर कोशिश करें।

journal.cli.host.supervisor.admission.wait.unverifiable = शुरू होने की स्थिति की पुष्टि नहीं हो सकी।{ $break_line }थोड़ी देर रुकें, फिर कोशिश करें।

journal.cli.host.supervisor.already.running = आपका जर्नल पहले से चल रहा है।{ $break_line }{ $break_line }चल रहे जर्नल में दखल से बचने के लिए यह स्टार्ट आगे नहीं बढ़ा। कुछ करने की ज़रूरत नहीं है।{ $break_line }

journal.cli.host.supervisor.binding.home = होम डायरेक्टरी: { $error }

journal.cli.host.supervisor.binding.installation.root = इंस्टॉलेशन रूट: { $error }

journal.cli.host.supervisor.binding.journal.token = जर्नल टोकन: { $error }

journal.cli.host.supervisor.binding.owner.storage = मालिक का स्टोरेज: { $error }

journal.cli.host.supervisor.binding.root.token = रूट टोकन: { $error }

journal.cli.host.supervisor.binding.saved.binding = सहेजी गई बाइंडिंग: { $error }

journal.cli.host.supervisor.binding.unreadable = इंस्टॉलेशन की सहेजी गई बाइंडिंग लोड नहीं हुई।

journal.cli.host.supervisor.help = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }{ $line_break }जर्नल के सिस्टम की स्थिति देखें{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } पोर्ट (0 = उपलब्ध पोर्ट अपने आप चुनें){ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }आधी रात की दैनिक प्रोसेसिंग बंद रखें{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $term_17 } सर्वर शुरू न करें (डीबग करने के लिए{ $line_break }{ $spaces_21 }उसे खुद चलाएँ){ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }निजी नेटवर्क का रिले शुरू न करें{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_8 }{ $term } वेब ऐप शुरू न करें{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_6 }शेड्यूल इंजन सेट अप या चालू न करें{ $line_break }{ $spaces_2 }{ $option_24 }{ $spaces_2 }जर्नल की सामान्य खोज की जगह इस पाथ को{ $line_break }{ $spaces_21 }जर्नल रूट के रूप में इस्तेमाल करें।{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }जोड़ी बने डिवाइस के कनेक्शन का पोर्ट (डिफ़ॉल्ट: 7657){ $line_break }{ $spaces_2 }{ $option_27 }{ $spaces_6 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_8 }डीबग लॉग चालू करें{ $line_break }

journal.cli.host.supervisor.journal.program.folder = फिर से इंस्टॉल या अनइंस्टॉल करने पर यह प्रोग्राम फ़ोल्डर हट जाता है। जर्नल के लिए इसके बाहर की जगह चुनें। आपका जर्नल पहले से इसमें है तो जर्नल ऐप बंद करें। सेटअप पूरा हुआ था तो पहले `{ $stop }`, फिर `{ $uninstall }` चलाएँ और उसके सफल होने तक रुकें। फिर से इंस्टॉल या अनइंस्टॉल करने से पहले पूरा जर्नल फ़ोल्डर प्रोग्राम फ़ोल्डर के बाहर ले जाएँ। फिर `{ $setup }` से नई जगह चुनें और { $path } की जगह नया पाथ दें।

journal.cli.host.supervisor.journal.token.mismatch = इस इंस्टॉलेशन की पुष्टि नहीं हो सकी।{ $line_break }जाँच के लिए `{ $setup }` चलाएँ। सेटअप सफल हो जाए तो फिर कोशिश करें।{ $line_break }विवरण: इंस्टॉलेशन की सहेजी गई बाइंडिंग किसी दूसरे जर्नल के लिए है

journal.cli.host.supervisor.lifecycle.redirect = { $supervisor } सर्वर शुरू करने का कमांड है (इसमें पोर्ट दे सकते हैं)। सेवा शुरू या बंद करने जैसी कार्रवाइयों के लिए { $service_verb } इस्तेमाल करें। क्या आपका मतलब { $requested } था?

journal.cli.host.supervisor.recovery.closing = यह शुरुआत आगे नहीं बढ़ सकी।{ $line_break }{ $line_break }पिछला रन अभी बंद हो रहा है। थोड़ी देर रुकें, फिर कोशिश करें।{ $line_break }{ $line_break }आपकी यादें जस की तस हैं।{ $line_break }

journal.cli.host.supervisor.recovery.coordinator.retirement.unverified = विवरण: एक सहायक प्रोसेस के रुकने की पुष्टि नहीं हो सकी

journal.cli.host.supervisor.recovery.coordinator.stopped.before.ready = विवरण: एक सहायक प्रोसेस तैयार होने से पहले रुक गया

journal.cli.host.supervisor.recovery.identity.establishment = विवरण: एक सहायक प्रोसेस की पहचान नहीं हो सकी

journal.cli.host.supervisor.recovery.initial.admission.handshake = विवरण: एक सहायक प्रोसेस ने समय पर जवाब नहीं दिया

journal.cli.host.supervisor.recovery.launch = विवरण: एक सहायक प्रोसेस शुरू नहीं हो सका

journal.cli.host.supervisor.recovery.retry = यह शुरुआत आगे नहीं बढ़ सकी।{ $line_break }{ $line_break }थोड़ी देर रुकें, फिर कोशिश करें।{ $line_break }{ $line_break }आपकी यादें जस की तस हैं।{ $line_break }

journal.cli.host.supervisor.supervisor.runtime.unavailable = सुपरवाइज़र रनटाइम उपलब्ध नहीं है: { $error }

journal.cli.host.supervisor.supervisor.service.capture.unavailable = सुपरवाइज़र में सेवा की स्थिति लेने की सुविधा उपलब्ध नहीं है: { $error }

journal.cli.host.supervisor.usage = इस्तेमाल: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.your.journal.can.t.start.because.another.account.on.this = आपका जर्नल शुरू नहीं हो सकता क्योंकि इस कंप्यूटर पर दूसरे खाते का जर्नल चल रहा है। कंप्यूटर पर एक बार में एक जर्नल चलता है। उस खाते से जर्नल बंद होने या साइन आउट होने पर आप अपना जर्नल शुरू कर सकते हैं।

journal.cli.host.supervisor.your.journal.can.t.start.because.port.on.this.computer = आपका जर्नल शुरू नहीं हो सकता क्योंकि इस कंप्यूटर पर पोर्ट { $port } पहले से इस्तेमाल में है। आम तौर पर ऐसा तब होता है जब दूसरे खाते पर जर्नल चल रहा हो। इस कंप्यूटर पर एक बार में एक ही जर्नल चल सकता है।

journal.cli.host.thinking.chatgpt.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }{ $term } के साइन इन, टोकन और मॉडल सूची सँभालें।{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_14 }ब्राउज़र में { $term_9 } के ज़रिए { $term } में साइन इन करें{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_13 }साइन आउट करें और सक्रिय { $term } क्रेडेंशियल रद्द करें{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_15 }{ $term } की मौजूदा साइन-इन स्थिति दिखाएँ{ $line_break }{ $spaces_4 }{ $subcommand_14 }{ $spaces_15 }उपलब्ध { $term } मॉडल दिखाएँ{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.thinking.chatgpt.models.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }उपलब्ध { $term } मॉडल दिखाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }जर्नल रूट{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }मशीन से पढ़ा जा सकने वाला { $term_11 } दें{ $line_break }

journal.cli.host.thinking.chatgpt.models.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }ब्राउज़र में { $term_4 } के ज़रिए { $term } में साइन इन करें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_8 }जर्नल रूट{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }डिफ़ॉल्ट ब्राउज़र अपने आप न खोलें{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }साइन आउट करें और सक्रिय { $term } क्रेडेंशियल रद्द करें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }जर्नल रूट{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_14 }सहेजी हुई क्रेडेंशियल फ़ाइल और रजिस्ट्रेशन हटाएँ{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.status.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }{ $term } की मौजूदा साइन-इन स्थिति दिखाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }जर्नल रूट{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }मशीन से पढ़ा जा सकने वाला { $term_11 } दें{ $line_break }

journal.cli.host.thinking.chatgpt.status.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.thinking.credential.chatgpt.auth.server.temporarily.unavailable = { $literal_1 } का प्रमाणीकरण सर्वर अभी उपलब्ध नहीं है (429 या 5xx)

journal.cli.host.thinking.credential.chatgpt.credential.store.busy = { $literal_1 } का क्रेडेंशियल स्टोर व्यस्त है

journal.cli.host.thinking.credential.chatgpt.request.was.by.auth = प्रमाणीकरण सर्वर ने { $literal_1 } का अनुरोध स्वीकार नहीं किया

journal.cli.host.thinking.credential.chatgpt.request.was.code = { $literal_1 } का अनुरोध स्वीकार नहीं हुआ: { $code }

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload = { $literal_1 } सर्वर ने गलत फ़ॉर्मैट का पेलोड भेजा ({ $field } अमान्य है या मौजूद नहीं है)

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload.server.returned.malformed.payload = { $literal_1 } सर्वर ने गलत फ़ॉर्मैट का पेलोड भेजा

journal.cli.host.thinking.credential.chatgpt.token.grant.was.received = सर्वर से { $literal_1 } टोकन की अनुमति मिली, पर उसे डिस्क पर सहेजा नहीं जा सका

journal.cli.host.thinking.credential.i.o.during.credential.operation = क्रेडेंशियल की कार्रवाई के दौरान I/O त्रुटि: { $msg }

journal.cli.host.thinking.credential.network.communicating.with.chatgpt.auth = { $literal_1 } के प्रमाणीकरण सर्वरों से संपर्क के दौरान नेटवर्क त्रुटि

journal.cli.host.thinking.credential.path.credential.storage.unreadable.or = { $path }: क्रेडेंशियल स्टोरेज पढ़ा नहीं जा सकता या खराब है। '{ $literal_1 }' चलाएँ।

journal.cli.host.thinking.credential.this.chatgpt.account.isn.t = यह { $literal_1 } खाता पात्र नहीं है

journal.cli.host.thinking.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }जर्नल के विश्लेषण का तरीका चुनें या { $term } का प्रमाणीकरण सँभालें।{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_13 }विश्लेषण का तरीका चुनें ({ $literal }, { $literal_10 } या { $literal_11 }){ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_14 }{ $term } के साइन इन और टोकन सँभालें{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.thinking.run.chatgpt.sign.in.account.mismatch.run.thinking.chatgpt = खाता मेल नहीं खाता। '{ $literal_1 }' चलाएँ।

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.failed.outcome = { $literal_1 } में साइन इन विफल रहा: { $outcome }

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.required.run = { $literal_2 } में साइन इन ज़रूरी है। '{ $literal_1 }' चलाएँ।

journal.cli.host.thinking.run.chatgpt.sign.in.signed.in.chatgpt.successfully = { $literal_1 } में साइन इन हो गया।

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt = { $literal_1 } से साइन आउट हो गया।

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt.complete.sign = { $literal_1 } से साइन आउट हो गया।{ $line_break }साइन आउट पूरा करने के लिए अपने { $literal_1 } खाते की सेटिंग्स में solstone का कनेक्शन हटाएँ।

journal.cli.host.thinking.run.chatgpt.status.plan.usage.declined = प्लान का इस्तेमाल: अस्वीकार

journal.cli.host.thinking.run.chatgpt.status.status.not.signed.in = status: साइन इन नहीं है

journal.cli.host.thinking.run.chatgpt.status.status.signed.in = status: साइन इन है

journal.cli.host.thinking.set.lane.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }{ $literal } में विश्लेषण का तरीका सेट करें।{ $line_break }{ $line_break }स्थान के हिसाब से आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_24 }चालू करने के लिए विश्लेषण का तरीका।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_3 }{ $argument } प्रदाता: { $literal_12 }, { $literal_13 }, { $literal_14 }, { $literal_15 } या { $literal_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }क्लाउड { $argument } मॉडल का नाम{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_8 }जर्नल रूट{ $line_break }

journal.cli.host.thinking.set.lane.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.thinking.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.top.failure = { $command_solstone_journal } top: { $error }

journal.cli.host.top.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }सेवा, डेटा लेने, काम और विश्लेषण इंजन की गतिविधि का इंटरैक्टिव व्यू दिखाएँ।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }ज़्यादा विवरण दिखाएँ{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }डीबग आउटपुट चालू करें{ $line_break }

journal.cli.host.top.usage = इस्तेमाल: { $syntax }{ $line_break }

journal.cli.host.up.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }इंस्टॉल की गई जर्नल सेवा नहीं चल रही हो तो शुरू करें और उसके तैयार होने तक रुकें।{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }यह मदद दिखाएँ और बाहर निकलें{ $line_break }

journal.cli.host.usage.commands = इस्तेमाल:{ $line_break }{ $commands }

journal.cli.host.warm.development = GAP का मतलब है कि डेवलपमेंट संरचना में साथ वाला प्रोग्राम बनाया नहीं गया, इसलिए उसे चलाकर नहीं देखा गया। उसका नाम दिखता है, पर इस वजह से warm विफल नहीं होता।

journal.cli.host.warm.inventory = warm उन { $count } नेटिव बाइनरी की जाँच करता है जो होस्ट की अंतिम maturin पैकेजिंग इकाइयों में { $bindings } से घोषित हैं।

journal.cli.host.warm.linux.dynamic = Linux पर { $solstone_core_speakers_analyze } और { $solstone_core_vad_analyze } साथ दिया { $onnx } डायनैमिक रूप से लोड करते हैं, और { $solstone_core_vulkan_probe } होस्ट का { $vulkan } लोडर डायनैमिक रूप से लोड करता है। warm देखता है कि उनके लोडर मिलते हैं और प्रोग्राम शुरू होते हैं। यहाँ { $solstone_core_describe } के लिए स्टैटिक या डायनैमिक लिंकिंग का दावा नहीं है। wheel की जाँच में सिर्फ़ डायनैमिक रूप से लिंक किया { $ffmpeg } मना है।

journal.cli.host.warm.linux.static = Linux पर { $solstone_core }, { $solstone_core_journal }, { $solstone_retention }, { $solstone_core_sol } और { $solstone_core_depict }, musl के साथ स्टैटिक रूप से लिंक हैं। warm पुष्टि करता है कि वे शुरू होकर अपने कोड तक पहुँचते हैं। इसके लिए कोई डायनैमिक लोडर नहीं ढूँढना है।

journal.cli.host.warm.mac = macOS पर हर Mach-O, { $library } से लिंक होता है। यह प्रॉपर्टी खाली नहीं है और Linux से अलग है। वहाँ warm हस्ताक्षर, क्वारंटीन और { $dyld } से जुड़ी विफलताएँ दिखाता है।

journal.cli.host.warm.platforms = कुछ प्लेटफ़ॉर्म के लिए सीमित warm की पंक्तियाँ: { $rows }। जब होस्ट उनके दायरे में नहीं होता, वे NOT APPLICABLE दिखाती हैं और warm विफल नहीं होता।

journal.cli.host.warm.repair.development = { $space_2 }repair: इस क्रेट को सेट किए गए डेवलपमेंट परिवेश में बिल्ड करें।

journal.cli.host.warm.repair.execution = { $space_2 }repair: होस्ट पर प्रोग्राम चलाने में बताई गई समस्या ठीक करें। ज़रूरत पड़े तो संबंधित होस्ट टूल फिर से इंस्टॉल करें।

journal.cli.host.warm.repair.missing = { $space_2 }repair: जिस तरह के इंस्टॉलर ने यह परिवेश बनाया था, उसी तरह के इंस्टॉलर से संबंधित होस्ट टूल फिर से इंस्टॉल या अपडेट करें।

journal.cli.host.warm.repair.platform = { $space_2 }repair: इस प्लेटफ़ॉर्म पर कुछ ठीक करने की ज़रूरत नहीं है।

journal.cli.host.warm.row.development = GAP { $binary }: डेवलपमेंट प्रोग्राम फ़ाइल के पास { $path } नहीं है

journal.cli.host.warm.row.executable = CANNOT LOAD { $binary }: मौजूदा प्रोग्राम फ़ाइल का पता नहीं चला: { $error }

journal.cli.host.warm.row.exit = RAN { $binary }: निकास कोड { $code } मिला

journal.cli.host.warm.row.library = CANNOT LOAD { $binary }: साझा लाइब्रेरी { $library } लोड नहीं हो सकी

journal.cli.host.warm.row.missing = MISSING { $binary }: चल रही प्रोग्राम फ़ाइल के पास { $path } नहीं है

journal.cli.host.warm.row.no.code = CANNOT LOAD { $binary }: निकास कोड दिए बिना बंद हुआ

journal.cli.host.warm.row.platform = NOT APPLICABLE { $binary }: सिर्फ़ Linux के लिए बनी बाइनरी इस प्लेटफ़ॉर्म पर लागू नहीं होती

journal.cli.host.warm.row.signal = CANNOT LOAD { $binary }: सिग्नल { $signal } से बंद हुआ

journal.cli.host.warm.row.spawn = CANNOT LOAD { $binary }: { $path } शुरू नहीं हो सका: { $error }

journal.cli.host.warm.summary = { $quantity ->
        [one] सार: { $ran } चले, { $missing } मौजूद नहीं, { $cannot_load } लोड नहीं हुए, { $gaps } में जाँच छूटी, { $not_applicable } पर जाँच लागू नहीं हुई।
       *[other] सार: { $ran } चले, { $missing } मौजूद नहीं, { $cannot_load } लोड नहीं हुए, { $gaps } में जाँच छूटी, { $not_applicable } पर जाँच लागू नहीं हुई।
    }

journal.cli.host.warm.unresolved = { $space_2 }नहीं मिली लाइब्रेरी: { $library }

journal.cli.host.windows.service.adopted.installation.has.no.journal.path = अपनाए गए इंस्टॉलेशन में जर्नल का पाथ नहीं है

journal.cli.host.windows.service.background.service.is.not.installed = बैकग्राउंड सेवा इंस्टॉल नहीं है

journal.cli.host.windows.service.background.service.stopped = बैकग्राउंड सेवा रुक गई

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.changed.run = आपके जर्नल की बैकग्राउंड सुविधा बदली नहीं जा सकी।{ $break_line }जाँच के लिए `{ $command_solstone_journal_service_status }` चलाएँ।{ $break_line }विवरण: { $reason }

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.checked.try = आपके जर्नल की बैकग्राउंड सुविधा की जाँच नहीं हो सकी।{ $break_line }थोड़ी देर में फिर कोशिश करें। समस्या बनी रहे तो सहायता के अनुरोध में नीचे का विवरण शामिल करें।{ $break_line }विवरण: { $reason }

journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range = before-uninstall की समय सीमा मान्य दायरे से बाहर है

journal.cli.host.windows.service.cannot.identify.one.running.service.task = चल रही किसी एक सेवा के शेड्यूल किए गए काम की पहचान नहीं हो सकी।

journal.cli.host.windows.service.cannot.resolve.task.artifact.directory = शेड्यूल किए गए काम की फ़ाइलों की डायरेक्टरी का पता नहीं चला।

journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity = साफ़ अनइंस्टॉल के लिए अपनाए गए इंस्टॉलेशन की पहचान चाहिए।

journal.cli.host.windows.service.could.not.clear.prior.update.intent = अपडेट का पिछला अनुरोध हटाया नहीं जा सका: { $error }

journal.cli.host.windows.service.could.not.clear.windows.sign.in.resume = { $literal_windows } में साइन इन पर फिर शुरू करने की व्यवस्था नहीं हट सकी: { $error }

journal.cli.host.windows.service.could.not.consume.update.intent = अपडेट का अनुरोध इस्तेमाल नहीं किया जा सका: { $error }

journal.cli.host.windows.service.could.not.inspect.current.executable = मौजूदा प्रोग्राम फ़ाइल की जाँच नहीं हो सकी: { $error }

journal.cli.host.windows.service.could.not.load.installation.binding = इंस्टॉलेशन की बाइंडिंग लोड नहीं हुई: { $error }

journal.cli.host.windows.service.could.not.locate.owner.base = जर्नल के मालिक की आधार डायरेक्टरी नहीं मिली: { $error }

journal.cli.host.windows.service.could.not.prepare.windows.sign.in.resume = { $literal_windows } में साइन इन पर फिर शुरू करने की व्यवस्था तैयार नहीं हुई: { $error }

journal.cli.host.windows.service.could.not.read.update.intent.record = अपडेट के अनुरोध का रिकॉर्ड नहीं पढ़ा जा सका: { $error }

journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory = प्रोग्राम फ़ाइल की डायरेक्टरी से पहचान का रूट नहीं मिला।

journal.cli.host.windows.service.could.not.resolve.root.token = रूट टोकन का पता नहीं चला: { $error }

journal.cli.host.windows.service.could.not.resolve.uninstall.root = अनइंस्टॉल का रूट नहीं मिला।

journal.cli.host.windows.service.could.not.retrieve.user.sid = खाते का { $literal_sid } नहीं मिला: { $error }

journal.cli.host.windows.service.could.not.write.update.intent.record = अपडेट के अनुरोध का रिकॉर्ड नहीं लिखा जा सका: { $error }

journal.cli.host.windows.service.direct.worker.stop.request.direct.worker.observation = direct-worker को रोकने का अनुरोध: { $termination }। direct-worker की जाँच: { $observed }

journal.cli.host.windows.service.error.invalid.port = त्रुटि: अमान्य पोर्ट '{ $port }'

journal.cli.host.windows.service.installation.identity.census.is.unreadable = इंस्टॉलेशन पहचान की सूची पढ़ी नहीं जा सकी।

journal.cli.host.windows.service.installation.provider.location.is.unavailable = इंस्टॉलेशन प्रदाता की जगह उपलब्ध नहीं है।

journal.cli.host.windows.service.installed.command.contains.invalid.text = इंस्टॉल किए गए कमांड में अमान्य टेक्स्ट है

journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback = इंस्टॉल किए गए शेड्यूल के काम की कार्रवाई उसे वापस पढ़ने पर मेल नहीं खाती।

journal.cli.host.windows.service.is.registered.expected = { $registered } रजिस्टर है। अपेक्षित { $expected } था।

journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal = यह जर्नल के किसी दूसरे इंस्टॉलेशन का है।

journal.cli.host.windows.service.it.is.registered.to.another.account = यह दूसरे खाते में रजिस्टर है।

journal.cli.host.windows.service.it.runs.the.journal.at.expected = यह { $registered } पर जर्नल चलाता है। अपेक्षित { $journal } था।

journal.cli.host.windows.service.journal = journal: { $error }

journal.cli.host.windows.service.journal.path.contains.invalid.text = जर्नल के पाथ में अमान्य टेक्स्ट है।

journal.cli.host.windows.service.native.process.birth.changed = नेटिव प्रोसेस की शुरुआत का समय बदल गया।

journal.cli.host.windows.service.native.process.birth.is.missing = नेटिव प्रोसेस की शुरुआत का समय मौजूद नहीं है।

journal.cli.host.windows.service.native.process.pid.is.invalid = नेटिव प्रोसेस का PID अमान्य है।

journal.cli.host.windows.service.native.windows.directory.is.unavailable = नेटिव { $literal_windows } डायरेक्टरी उपलब्ध नहीं है।

journal.cli.host.windows.service.no.reason = Windows ने कोई वजह नहीं बताई।

journal.cli.host.windows.service.scheduler.returned.no.task.run.instance = शेड्यूलर ने चलाए गए काम का कोई इंस्टेंस नहीं लौटाया।

journal.cli.host.windows.service.scheduler.rpc.may.have.changed.state.re.inspection.required = { $reason }; { $observation }; हो सकता है कि शेड्यूलर RPC ने स्थिति बदल दी हो। दोबारा जाँचें।

journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding = चुना गया जर्नल इंस्टॉलेशन की सहेजी गई बाइंडिंग से अलग है।

journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified = सेवा असामान्य तरीके से बंद हुई। सफ़ाई की पुष्टि अब भी नहीं हुई।

journal.cli.host.windows.service.service.forwarder.admission.is.invalid = सेवा फ़ॉरवर्डर को चलाने की अनुमति अमान्य है।

journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding = सेवा के इंस्टॉलेशन की सुरक्षा जाँच सहेजी गई बाइंडिंग से अलग है।

journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity = सेवा के तैयार होने के रिकॉर्ड में ठीक-ठीक नेटिव पहचान नहीं है।

journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission = सेवा के तैयार होने के रिकॉर्ड में इंस्टॉल किए फ़ॉरवर्डर को चलाने की अनुमति नहीं है।

journal.cli.host.windows.service.service.readiness.identity.changed = सेवा के तैयार होने की पहचान बदल गई।

journal.cli.host.windows.service.service.run.exited.during.admission = सेवा का रन चलाने की अनुमति मिलने के दौरान बंद हो गया।

journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder = सेवा का शेड्यूलर इंस्टेंस उस फ़ॉरवर्डर से मेल नहीं खाता जिसे चलने की अनुमति थी।

journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified = सेवा रोकने की समय सीमा पूरी हुई। सफ़ाई की पुष्टि अब भी नहीं हुई।

journal.cli.host.windows.service.service.task.changed.during.run.admission = रन को चलाने की अनुमति देते समय सेवा का शेड्यूल किया गया काम बदल गया।

journal.cli.host.windows.service.service.task.changed.during.start = शुरू करते समय सेवा का शेड्यूल किया गया काम बदल गया।

journal.cli.host.windows.service.service.task.changed.during.stop = रोकते समय सेवा का शेड्यूल किया गया काम बदल गया।

journal.cli.host.windows.service.service.task.changed.while.recording.its.state = उसकी स्थिति दर्ज करते समय सेवा का शेड्यूल किया गया काम बदल गया।

journal.cli.host.windows.service.service.task.deletion.was.not.observed = सेवा का शेड्यूल किया गया काम मिटाए जाने की पुष्टि नहीं हुई।

journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding = सेवा का शेड्यूल किया गया काम इंस्टॉलेशन की मौजूदा बाइंडिंग से अलग है।

journal.cli.host.windows.service.service.task.instance.changed.during.stop = रोकते समय सेवा के शेड्यूल किए गए काम का इंस्टेंस बदल गया।

journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles = नेटिव हैंडल रखते समय सेवा के शेड्यूल किए गए काम का इंस्टेंस बदल गया।

journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be = सेवा का शेड्यूल किया गया काम मौजूद नहीं है। उसके फ़ॉरवर्डर की सफ़ाई की पुष्टि नहीं हो सकती।

journal.cli.host.windows.service.service.task.is.not.installed = सेवा का शेड्यूल किया गया काम इंस्टॉल नहीं है

journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you = रुक गई: अगली बार साइन इन करने पर आपके जर्नल की बैकग्राउंड सुविधा फिर शुरू होगी।

journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you = रुक गई: आपके जर्नल की बैकग्राउंड सुविधा तब तक बंद रहेगी जब तक आप उसे शुरू नहीं करते या जर्नल ऐप नहीं खोलते।

journal.cli.host.windows.service.supervisor.readiness.not.ready = सुपरवाइज़र की तैयारी: तैयार नहीं

journal.cli.host.windows.service.supervisor.readiness.ready = सुपरवाइज़र की तैयारी: तैयार

journal.cli.host.windows.service.systemroot.is.unavailable = SystemRoot उपलब्ध नहीं है

journal.cli.host.windows.service.task = शेड्यूल किया गया काम: { $task }

journal.cli.host.windows.service.task.control.deadline.elapsed.before.spawn = शेड्यूल किए गए काम का कंट्रोल प्रोसेस शुरू होने से पहले समय सीमा पूरी हुई।

journal.cli.host.windows.service.task.control.exchange.failed = शेड्यूल किए गए काम के कंट्रोल संदेशों का आदान-प्रदान विफल रहा: { $error }

journal.cli.host.windows.service.task.control.exchange.failed.worker.channel.closed = शेड्यूल किए गए काम के कंट्रोल संदेशों का आदान-प्रदान विफल रहा: वर्कर चैनल बंद हुआ।

journal.cli.host.windows.service.task.control.exchange.timed.out = शेड्यूल किए गए काम के कंट्रोल संदेशों के आदान-प्रदान की समय सीमा पूरी हुई।

journal.cli.host.windows.service.task.control.input.exceeds.its.byte.limit = शेड्यूल किए गए काम के कंट्रोल का इनपुट बाइट की सीमा से बड़ा है।

journal.cli.host.windows.service.task.control.output.exceeds.its.byte.limit = शेड्यूल किए गए काम के कंट्रोल का आउटपुट बाइट की सीमा से बड़ा है।

journal.cli.host.windows.service.task.control.spawn.failed = शेड्यूल किए गए काम का कंट्रोल प्रोसेस शुरू नहीं हुआ: { $error }

journal.cli.host.windows.service.task.control.stdio.missing = शेड्यूल किए गए काम के कंट्रोल का stdio नहीं है।

journal.cli.host.windows.service.task.control.worker.exited = शेड्यूल किए गए काम का कंट्रोल वर्कर बंद हो गया।

journal.cli.host.windows.service.task.operation.returned.inconsistent.evidence = शेड्यूल किए गए काम की कार्रवाई से मिले प्रमाण आपस में मेल नहीं खाते।

journal.cli.host.windows.service.task.operation.returned.invalid.json = शेड्यूल किए गए काम की कार्रवाई ने अमान्य { $literal_json } लौटाया।

journal.cli.host.windows.service.task.request.is.not.a.json.object = शेड्यूल किए गए काम का अनुरोध { $literal_json } ऑब्जेक्ट नहीं है।

journal.cli.host.windows.service.task.xml.readback.missing = शेड्यूल किए गए काम का XML वापस पढ़कर जाँचने के लिए नहीं मिला।

journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable = इंस्टॉल किया गया मुख्य प्रवेश प्रोग्राम solstone.exe उपलब्ध नहीं है।

journal.cli.host.windows.service.the.registered.task.has.no.readable.definition = रजिस्टर किए गए काम की परिभाषा पढ़ी नहीं जा सकती।

journal.cli.host.windows.service.update.intent.record.is.invalid = अपडेट के अनुरोध का रिकॉर्ड अमान्य है।

journal.cli.host.windows.service.windows.run.key.was.not.opened = { $literal_windows } की Run कुंजी नहीं खोली गई।

journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text = Windows सेवा की कार्रवाई में ऐसा टेक्स्ट है जो Unicode में नहीं है।

journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding = Windows सेवा की कार्रवाई पूरी सहेजी गई बाइंडिंग से अलग है।

journal.cli.host.windows.service.windows.service.binding.unavailable = Windows सेवा की बाइंडिंग उपलब्ध नहीं है।

journal.cli.host.windows.service.windows.sign.in.resume.command.exceeds.the.run.key.limit = { $literal_windows } पर साइन इन के बाद फिर शुरू करने का कमांड Run कुंजी की सीमा से बड़ा है या उसका पाथ अमान्य है।

journal.cli.host.windows.service.windows.sign.in.resume.failed.windows.error = { $literal_windows } पर साइन इन के बाद फिर शुरू करने की कार्रवाई { $action } विफल रही ({ $literal_windows } त्रुटि { $code })।

journal.cli.host.windows.service.windows.sign.in.resume.registry.readback.differed = { $literal_windows } पर साइन इन के बाद फिर शुरू करने की रजिस्ट्री वैल्यू वापस पढ़ने पर अलग थी।

journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can = आपके जर्नल ने तैयार होने की सूचना नहीं दी, इसलिए उसके शुरू होने की पुष्टि नहीं हो सकती। कारण देखने के लिए `{ $command_solstone_journal_service } logs` चलाएँ।

journal.cli.host.windows.service.your.journal.is.ready = आपका जर्नल तैयार है

journal.cli.install.archive.binary = आर्काइव में { $binary_name } नहीं है

journal.cli.install.archive.digest = { $algorithm } मेल नहीं खाता। अपेक्षित { $expected }, मिला { $actual }।

journal.cli.install.archive.download = डाउनलोड विफल रहा: { $message }

journal.cli.install.archive.host = डाउनलोड होस्ट स्वीकार नहीं हुआ: { $host }

journal.cli.install.archive.origin = { $host } पर डाउनलोड का मूल स्रोत उपलब्ध नहीं है: { $message }

journal.cli.install.archive.path = आर्काइव की फ़ाइल गंतव्य के बाहर जाती है: { $path }

journal.cli.install.archive.redirect = डाउनलोड रीडायरेक्ट की गिनती सीमा से ज़्यादा है: { $limit }

journal.cli.install.archive.scheme = { $host } का डाउनलोड स्कीम स्वीकार नहीं हुआ: { $scheme }

journal.cli.install.archive.size = { $quantity ->
        [one] डाउनलोड का आकार मेल नहीं खाता। अपेक्षित { $expected } बाइट, मिला { $actual }।
       *[other] डाउनलोड का आकार मेल नहीं खाता। अपेक्षित { $expected } बाइट, मिला { $actual }।
    }

journal.cli.install.archive.userinfo = डाउनलोड URL के authority हिस्से में userinfo नहीं होना चाहिए: { $authority }

journal.cli.install.backend.metal = बैकएंड दें तो वह "metal" होना चाहिए।

journal.cli.install.backend.unavailable = माँगा गया स्थानीय बैकएंड इस प्लेटफ़ॉर्म पर उपलब्ध नहीं है।

journal.cli.install.component.packaged = बिल्ड में समस्या: यह घटक पैकेज में साथ आता है। फिर कोशिश करने से मदद नहीं मिलेगी।

journal.cli.install.component.unfetched = बिल्ड में समस्या: यह बिल्ड इस घटक को डाउनलोड नहीं करता। फिर कोशिश करने से मदद नहीं मिलेगी।

journal.cli.install.coreml.asset.digest = parakeet { $coreml } में { $file } फ़ाइल का डाइजेस्ट मेल नहीं खाता। अपेक्षित { $expected }, मिला { $found }।

journal.cli.install.coreml.asset.incomplete = वाक् मॉडल की फ़ाइल अधूरी है।

journal.cli.install.coreml.asset.missing = parakeet { $coreml } की फ़ाइल नहीं मिली: { $file }। इसे इंस्टॉल करने के लिए: { $install_command }

journal.cli.install.coreml.asset.read = { $file } नहीं पढ़ा जा सका: { $error }

journal.cli.install.coreml.asset.size = parakeet { $coreml } में { $file } फ़ाइल का आकार मेल नहीं खाता। अपेक्षित { $expected }, मिला { $found }।

journal.cli.install.coreml.attempt.changed = बोली के इंस्टॉलेशन की कोशिश बदल गई।

journal.cli.install.coreml.cache.directory = parakeet { $coreml } की तैयारी दर्शाने वाली फ़ाइल की कैश डायरेक्टरी ({ $installed }), कॉन्फ़िगरेशन की ({ $configured }) से मेल नहीं खाती।

journal.cli.install.coreml.catalog.conflict = { $artifact } कैटलॉग की पंक्तियों में वर्शन आपस में मेल नहीं खाते।

journal.cli.install.coreml.catalog.empty = { $artifact } कैटलॉग में कोई पंक्ति नहीं मिली।

journal.cli.install.coreml.catalog.mismatch = parakeet { $coreml } कैटलॉग का वर्शन मेल नहीं खाता। मिला { $found }, अपेक्षित { $expected }।

journal.cli.install.coreml.platform = parakeet { $coreml } सिर्फ़ { $host } पर समर्थित है। { $os_name }/{ $arch } पर समर्थित नहीं है।

journal.cli.install.coreml.publication.lock = प्रकाशित करने का लॉक नहीं मिला: { $error }

journal.cli.install.coreml.publish.restore = { $error }। रीस्टोर करना विफल रहा: { $restore }

journal.cli.install.coreml.sentinel.not.ready = parakeet { $coreml } की तैयारी दर्शाने वाली फ़ाइल तैयार नहीं है: { $path }। इसे इंस्टॉल करें: { $install_command }

journal.cli.install.coreml.sentinel.removed = लागू करने से पहले मौजूदा तैयारी दर्शाने वाली फ़ाइल हटा दी गई थी।

journal.cli.install.cuda.integrity = cuda रनटाइम की अखंडता की जाँच विफल रही

journal.cli.install.disk.insufficient = मॉडल का डाउनलोड पूरा करने के लिए पर्याप्त जगह नहीं है।

journal.cli.install.fingerprint.artifact = { $field } मौजूद नहीं है।

journal.cli.install.fingerprint.backend = बैकएंड नहीं है

journal.cli.install.fingerprint.missing = कोशिश का फ़िंगरप्रिंट नहीं है

journal.cli.install.fingerprint.runtime = रनटाइम फ़ाइल की कुंजी नहीं है

journal.cli.install.fit.artifact.local = local प्रदाता की फ़ाइलें

journal.cli.install.fit.artifact.parakeet = parakeet.cpp वाक् मॉडल

journal.cli.install.fit.artifact.rfdetr = rf-detr.cpp की फ़ाइलें

journal.cli.install.fit.check.disk = डिस्क

journal.cli.install.fit.check.gpu = gpu

journal.cli.install.fit.check.platform = प्लेटफ़ॉर्म

journal.cli.install.fit.check.ram = ram

journal.cli.install.fit.disk.insufficient = { $requirement } के लिए डिस्क पर पर्याप्त जगह नहीं है ({ $required } GB चाहिए, { $available } GB खाली हैं)।

journal.cli.install.fit.disk.insufficient.named = { $requirement } के लिए डिस्क पर पर्याप्त जगह नहीं है ({ $required } GB चाहिए, { $available } GB खाली हैं): { $known }

journal.cli.install.fit.disk.insufficient.named.unknown = { $requirement } के लिए डिस्क पर पर्याप्त जगह नहीं है ({ $required } GB चाहिए, { $available } GB खाली हैं): { $known }। { $unknown } के डाउनलोड का आकार पता नहीं है।

journal.cli.install.fit.disk.insufficient.unknown = { $requirement } के लिए डिस्क पर पर्याप्त जगह नहीं है ({ $required } GB चाहिए, { $available } GB खाली हैं)। { $unknown } के डाउनलोड का आकार पता नहीं है।

journal.cli.install.fit.disk.item.cuda.tarball = CUDA llama-server का tar आर्काइव

journal.cli.install.fit.disk.item.gguf.model = GGUF मॉडल

journal.cli.install.fit.disk.item.llama.tarball = llama-server का tar आर्काइव

journal.cli.install.fit.disk.item.mlx.model = MLX मॉडल

journal.cli.install.fit.disk.item.mmproj = mmproj

journal.cli.install.fit.disk.item.parakeet.model = parakeet GGUF मॉडल

journal.cli.install.fit.disk.item.rfdetr.cli = rf-detr CLI बाइनरी

journal.cli.install.fit.disk.item.rfdetr.model = rf-detr GGUF मॉडल

journal.cli.install.fit.disk.ok = { $required } GB के { $requirement } के लिए { $available } GB खाली हैं।

journal.cli.install.fit.disk.ok.unknown = { $available } GB खाली हैं। { $requirement } के लिए { $required } GB चाहिए। { $unknown } के डाउनलोड का आकार पता नहीं है।

journal.cli.install.fit.disk.overflow = डिस्क की खाली जगह का मान सीमा से बाहर है

journal.cli.install.fit.disk.requirement.bundled = साथ दी गई फ़ाइलों का इंस्टॉलेशन

journal.cli.install.fit.disk.requirement.downloads = ज्ञात आकार वाले डाउनलोड

journal.cli.install.fit.disk.unavailable = { $path } पर डिस्क की खाली जगह की पुष्टि नहीं हो सकी: { $error }

journal.cli.install.fit.disk.unavailable.unknown = { $path } पर डिस्क की खाली जगह की पुष्टि नहीं हो सकी: { $error }। { $unknown } के डाउनलोड का आकार पता नहीं है।

journal.cli.install.fit.disk.unsupported = इस प्लेटफ़ॉर्म पर डिस्क की खाली जगह की जाँच समर्थित नहीं है।

journal.cli.install.fit.gpu.cuda.memory.unknown = तय हुआ बैकएंड { $backend } है: { $reason }। GPU मेमोरी का पता नहीं है।

journal.cli.install.fit.gpu.cuda.ok = CUDA बैकएंड चुना गया: { $reason }

journal.cli.install.fit.gpu.cuda.ok.cpu = CUDA बैकएंड चुना गया: { $reason }। इस कंप्यूटर पर मॉडल आपके GPU पर चलता है और बोली को टेक्स्ट में बदलने का काम CPU पर होता है।

journal.cli.install.fit.gpu.cuda.ok.unified = CUDA बैकएंड चुना गया: { $reason }। GPU की मेमोरी श्रेणी तय करने के लिए सिस्टम का MemAvailable इस्तेमाल होता है।

journal.cli.install.fit.gpu.cuda.ok.unified.cpu = CUDA बैकएंड चुना गया: { $reason }। GPU की मेमोरी श्रेणी तय करने के लिए सिस्टम का MemAvailable इस्तेमाल होता है। इस कंप्यूटर पर मॉडल आपके GPU पर चलता है और बोली को टेक्स्ट में बदलने का काम CPU पर होता है।

journal.cli.install.fit.gpu.cuda.probe.unavailable = NVIDIA GPU की जाँच उपलब्ध नहीं है। तय हुआ बैकएंड { $backend } है: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar = GPU { $name } में { $available } GB हैं। साथ दिए गए स्थानीय मॉडलों के लिए कम से कम 6 GB चाहिए। तय हुआ बैकएंड { $backend } है: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar.cpu = GPU { $name } में { $available } GB हैं। साथ दिए गए स्थानीय मॉडलों के लिए कम से कम 6 GB चाहिए। तय हुआ बैकएंड { $backend } है: { $reason }। इस कंप्यूटर पर मॉडल आपके GPU पर चलता है और बोली को टेक्स्ट में बदलने का काम CPU पर होता है।

journal.cli.install.fit.gpu.vulkan.eligible = Vulkan GPU चुना गया: { $name }। तय हुआ बैकएंड { $backend } है: { $reason }

journal.cli.install.fit.gpu.vulkan.eligible.cpu = Vulkan GPU चुना गया: { $name }। तय हुआ बैकएंड { $backend } है: { $reason }। इस कंप्यूटर पर मॉडल आपके GPU पर चलता है और बोली को टेक्स्ट में बदलने का काम CPU पर होता है।

journal.cli.install.fit.gpu.vulkan.memory.unknown = GPU मेमोरी नहीं पढ़ी जा सकी। तय हुआ बैकएंड { $backend } है: { $reason }

journal.cli.install.fit.gpu.vulkan.no.hardware = कोई हार्डवेयर Vulkan GPU नहीं चुना गया। तय हुआ बैकएंड { $backend } है: { $reason }

journal.cli.install.fit.gpu.vulkan.probe.incomplete = Vulkan GPU की जाँच पूरी नहीं हुई। तय हुआ बैकएंड { $backend } है: { $reason }

journal.cli.install.fit.header = { $artifact } की संगतता की जाँच: { $overall }

journal.cli.install.fit.platform.embedded.blocked = जर्नल ऐप में यह स्थानीय रनटाइम नहीं है।

journal.cli.install.fit.platform.embedded.ok = स्थानीय रनटाइम जर्नल ऐप के साथ आता है।

journal.cli.install.fit.platform.llama.blocked = प्लेटफ़ॉर्म { $key } के लिए कोई पिन की गई llama-server फ़ाइल नहीं है।

journal.cli.install.fit.platform.llama.ok = { $key } के लिए पिन की गई llama-server फ़ाइल उपलब्ध है।

journal.cli.install.fit.platform.mlx.blocked = MLX के लिए Apple Silicon पर macOS चाहिए। मिला { $os }/{ $arch }।

journal.cli.install.fit.platform.mlx.ok = MLX रनटाइम जर्नल के साथ आता है।

journal.cli.install.fit.platform.parakeet.ok = { $key } के लिए पिन किया गया parakeet.cpp वाक् मॉडल उपलब्ध है।

journal.cli.install.fit.platform.rfdetr.blocked = rf-detr.cpp के लिए darwin/arm64, linux/x86_64 या linux/arm64 चाहिए। मिला { $os }/{ $arch }।

journal.cli.install.fit.platform.rfdetr.ok = { $key } के लिए पिन की गई rf-detr.cpp फ़ाइलें उपलब्ध हैं।

journal.cli.install.fit.platform.rfdetr.windows.ok = हस्ताक्षर वाला rf-detr.cpp पैकेज पेलोड { $os }/{ $arch } के लिए समर्थित है।

journal.cli.install.fit.platform.windows.llama.blocked = llama-server के लिए समर्थित Windows आर्किटेक्चर चाहिए। मिला { $os }/{ $arch }।

journal.cli.install.fit.platform.windows.llama.ok = हस्ताक्षर वाला llama-server पैकेज पेलोड windows/{ $arch } के लिए समर्थित है।

journal.cli.install.fit.ram.insufficient = { $model } के लिए पर्याप्त RAM नहीं है ({ $required } GB उपलब्ध चाहिए, { $available } GB उपलब्ध हैं)।

journal.cli.install.fit.ram.ok = { $available } GB उपलब्ध मेमोरी, { $model } के लिए { $required } GB की ज़रूरत पूरी करती है।

journal.cli.install.fit.ram.unknown = { $model } के लिए उपलब्ध मेमोरी की पुष्टि नहीं हो सकी।

journal.cli.install.fit.row = [{ $severity }] { $name }: { $detail }

journal.cli.install.fit.severity.blocked = रुका है

journal.cli.install.fit.severity.ok = ok

journal.cli.install.fit.severity.unknown = मालूम नहीं

journal.cli.install.fit.severity.warning = चेतावनी

journal.cli.install.hardware.apple.memory = स्थानीय विश्लेषण के लिए कम से कम { $minimum } मेमोरी चाहिए।

journal.cli.install.hardware.memory.minimum = { $available_bytes ->
        [one] डिवाइस की { $vram }, न्यूनतम { $minimum } से कम: { $available_bytes } बाइट
       *[other] डिवाइस की { $vram }, न्यूनतम { $minimum } से कम: { $available_bytes } बाइट
    }

journal.cli.install.hardware.memory.unknown = { $vulkan } की जाँच से मेमोरी की जानकारी नहीं मिली।

journal.cli.install.hardware.no.hardware = हार्डवेयर { $vulkan } GPU नहीं मिला।

journal.cli.install.hardware.probe.required = Windows पर { $vulkan } GPU की जाँच ज़रूरी है।

journal.cli.install.lease.held = { $provider } का इंस्टॉलेशन लॉक किसी के पास है।

journal.cli.install.lease.regular = इंस्टॉलेशन लॉक सामान्य फ़ाइल नहीं है।

journal.cli.install.member.cuda.arch = cuda आर्किटेक्चर { $arch } समर्थित नहीं है।

journal.cli.install.member.cuda.arch.key = cuda आर्किटेक्चर कुंजी { $artifact_key } समर्थित नहीं है।

journal.cli.install.member.cuda.missing = cuda की ज़रूरी फ़ाइल नहीं मिली: { $name }

journal.cli.install.member.cuda.regular = cuda की ज़रूरी फ़ाइल सामान्य फ़ाइल नहीं है: { $name }

journal.cli.install.member.link.broken = { $name } की लिंक शृंखला में एक लिंक टूटा हुआ है।

journal.cli.install.member.link.cycle = { $name } की लिंक शृंखला में चक्र मिला।

journal.cli.install.member.link.missing = ज़रूरी लिंक नहीं मिला: { $name }

journal.cli.install.member.link.read = लिंक { $name } नहीं पढ़ा जा सका: { $error }

journal.cli.install.member.link.regular = लिंक { $name } का लक्ष्य सामान्य फ़ाइल नहीं है।

journal.cli.install.member.link.target = लिंक { $name } का लक्ष्य मेल नहीं खाता। अपेक्षित { $target }, मिला { $found }।

journal.cli.install.member.link.type = ज़रूरी लिंक सिमलिंक नहीं है: { $name }

journal.cli.install.member.link.unreadable = { $name } की शृंखला में लिंक नहीं पढ़ा जा सका।

journal.cli.install.member.regular.missing = ज़रूरी सामान्य फ़ाइल नहीं मिली: { $name }

journal.cli.install.member.regular.type = ज़रूरी फ़ाइल सामान्य फ़ाइल नहीं है: { $name }

journal.cli.install.metal.platform = { $metal } से स्थानीय इन्फ़रेंस { $key } पर समर्थित नहीं है।

journal.cli.install.mlx.digest.read = { $file } के लिए { $function } विफल रहा: { $error }

journal.cli.install.mlx.directory.explicit = अलग से दी गई { $mlx } मॉडल डायरेक्टरी मौजूद नहीं है: { $path }

journal.cli.install.mlx.directory.invalid = मॉडल का पाथ डायरेक्टरी नहीं है: { $path }

journal.cli.install.mlx.directory.override = { $env } का पाथ मौजूद नहीं है: { $path }

journal.cli.install.mlx.directory.read = मॉडल की डायरेक्टरी नहीं पढ़ी जा सकी: { $error }

journal.cli.install.mlx.directory.unset = { $env } सेट नहीं है या वह डायरेक्टरी नहीं है।

journal.cli.install.mlx.entry.read = प्रविष्टि पढ़ने में विफलता: { $error }

journal.cli.install.mlx.file.digest = { $file } का sha256 मेल नहीं खाता। अपेक्षित { $expected }, मिला { $actual }।

journal.cli.install.mlx.file.missing = ज़रूरी फ़ाइल नहीं मिली: { $file }

journal.cli.install.mlx.file.regular = सामान्य फ़ाइल नहीं है: { $file }

journal.cli.install.mlx.file.size = { $file } का आकार मेल नहीं खाता। अपेक्षित { $expected }, मिला { $actual }।

journal.cli.install.mlx.helper.explicit = अलग से दिया { $mlx } सहायक अमान्य है या उसमें { $library } नहीं है: { $path }

journal.cli.install.mlx.helper.invalid = सहायक बाइनरी अमान्य है: { $path }

journal.cli.install.mlx.helper.missing = { $library } रिसोर्स बंडल वाला { $helper } प्रोग्राम नहीं मिला।

journal.cli.install.mlx.helper.override = { $env } अमान्य है या उसमें { $library } नहीं है: { $path }

journal.cli.install.mlx.input.extra = मॉडल का अतिरिक्त इनपुट सत्यापित नहीं है: { $file }

journal.cli.install.mlx.metadata.read = { $file } का मेटाडेटा नहीं पढ़ा जा सका: { $error }

journal.cli.install.mlx.override.failed = तय मान की जगह दिए गए { $mlx } का सत्यापन विफल रहा।

journal.cli.install.mlx.pins.empty = पिन की सूची खाली है।

journal.cli.install.mlx.pins.missing = कोई पिन नहीं दिया गया।

journal.cli.install.mlx.platform = { $mlx } के लिए { $os } चाहिए।

journal.cli.install.mlx.type.read = फ़ाइल का प्रकार पता नहीं चला: { $error }

journal.cli.install.pdfium.windows.executable.location = जर्नल की चल रही प्रोग्राम फ़ाइल पैकेज की bin डायरेक्टरी में नहीं है: { $path }

journal.cli.install.pdfium.windows.executable.parent = चल रहे जर्नल की प्रोग्राम फ़ाइल की डायरेक्टरी नहीं है: { $path }

journal.cli.install.pdfium.windows.executable.read = चल रहे जर्नल की प्रोग्राम फ़ाइल का पता नहीं चला: { $error }

journal.cli.install.pdfium.windows.package.root = पैकेज की bin डायरेक्टरी का पैकेज रूट नहीं है: { $path }

journal.cli.install.pdfium.windows.payload.refuses = हस्ताक्षर वाला PDF ऐप पेलोड { $member } स्वीकार नहीं करता: { $error }

journal.cli.install.pdfium.windows.payload.verify = हस्ताक्षर वाले PDF ऐप पेलोड की पुष्टि नहीं हो सकी: { $error }

journal.cli.install.pdfium.windows.runtime = Windows PDF पैकेज की पुष्टि के लिए Windows रनटाइम चाहिए।

journal.cli.install.pin.missing = { $key } के लिए कोई पिन नहीं है।

journal.cli.install.registry.artifact.ambiguous = कैटलॉग में { $unit } से मेल खाने वाली कई फ़ाइलें हैं।

journal.cli.install.registry.artifact.missing = कैटलॉग में { $unit } से मेल खाने वाली कोई फ़ाइल नहीं है।

journal.cli.install.registry.platform = { $key } के लिए कैटलॉग में प्लेटफ़ॉर्म का मिलान नहीं है।

journal.cli.install.rfdetr.asset.missing = rf-detr की फ़ाइल नहीं मिली: { $label }

journal.cli.install.rfdetr.binary.missing = निकाले गए आर्काइव में { $binary } नहीं था।

journal.cli.install.rfdetr.bundled.missing = साथ दी rf-detr फ़ाइल नहीं मिली: { $filename }। जर्नल पैकेज फिर से इंस्टॉल करें।

journal.cli.install.rfdetr.contract.missing = कंपाइल किया rf-detr डिलीवरी कॉन्ट्रैक्ट नहीं मिला।

journal.cli.install.rfdetr.contract.slot = कंपाइल किए rf-detr डिलीवरी कॉन्ट्रैक्ट का स्लॉट { $actual }, { $expected } से मेल नहीं खाता।

journal.cli.install.rfdetr.member.mismatch = rf-detr की बाइनरी फ़ाइल { $actual }, { $expected } से मेल नहीं खाती।

journal.cli.install.rfdetr.member.outside = rf-detr बाइनरी, फ़ाइलें निकालने की रूट डायरेक्टरी के बाहर थी: { $error }

journal.cli.install.rfdetr.probe.failed = rf-detr इंजन की जाँच विफल रही: { $result }

journal.cli.install.rfdetr.sha256.mismatch = { $label } का sha256 मेल नहीं खाता।

journal.cli.install.rfdetr.sidecar.invalid = rf-detr की साथ वाली मेटाडेटा फ़ाइल अमान्य है: { $path }: { $error }

journal.cli.install.rfdetr.sidecar.mismatch = rf-detr की साथ वाली मेटाडेटा फ़ाइल पिन की गई फ़ाइलों से मेल नहीं खाती।

journal.cli.install.rfdetr.sidecar.missing = rf-detr की साथ वाली मेटाडेटा फ़ाइल नहीं मिली: { $path }

journal.cli.install.rfdetr.size.mismatch = { $label } का आकार मेल नहीं खाता। अपेक्षित { $expected }, मिला { $actual }।

journal.cli.install.rfdetr.windows.detect.failed = rfdetr-cli detect विफल रहा।

journal.cli.install.rfdetr.windows.executable.location = जर्नल की चल रही प्रोग्राम फ़ाइल पैकेज की bin डायरेक्टरी में नहीं है: { $path }

journal.cli.install.rfdetr.windows.executable.parent = चल रहे जर्नल की प्रोग्राम फ़ाइल की डायरेक्टरी नहीं है।

journal.cli.install.rfdetr.windows.executable.read = चल रहे जर्नल की प्रोग्राम फ़ाइल का पता नहीं चला: { $error }

journal.cli.install.rfdetr.windows.package.root = पैकेज की bin डायरेक्टरी का पैकेज रूट नहीं है।

journal.cli.install.rfdetr.windows.result.limit = RF-DETR का नतीजा अपनी बाइट सीमा से बड़ा था।

journal.cli.install.rfdetr.windows.runtime = Windows RF-DETR पैकेज की पुष्टि के लिए Windows रनटाइम चाहिए।

journal.cli.install.rfdetr.windows.verify.failed = Windows RF-DETR पैकेज की पुष्टि विफल रही: { $error }

journal.cli.install.runtime.unavailable = जर्नल ऐप में यह स्थानीय रनटाइम नहीं है।

journal.cli.install.speech.platform = { $program }, { $os_name }/{ $arch } पर समर्थित नहीं है।

journal.cli.install.staging.binary.parent = बाइनरी की मूल डायरेक्टरी नहीं है।

journal.cli.install.staging.bundle.occupied = बंडल की गंतव्य जगह पहले से मौजूद है: { $path }

journal.cli.install.staging.target.name = लक्ष्य में फ़ाइल का नाम नहीं है।

journal.cli.install.staging.target.parent = लक्ष्य की मूल डायरेक्टरी नहीं है।

journal.cli.install.status.conflict.different.attempt.while.install.in.flight = इंस्टॉलेशन की स्थिति में टकराव: इंस्टॉलेशन जारी रहते हुए दूसरी कोशिश दर्ज हुई।

journal.cli.install.status.conflict.illegal.install.status.transition = इंस्टॉलेशन की स्थिति में टकराव: स्थिति में यह बदलाव मान्य नहीं है।

journal.cli.install.status.conflict.install.attempt.id.changed = इंस्टॉलेशन की स्थिति में टकराव: कोशिश की ID बदल गई।

journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight = इंस्टॉलेशन की स्थिति में टकराव: कोशिश अब जारी नहीं है।

journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for = इंस्टॉलेशन की स्थिति में टकराव: प्रगति सिर्फ़ जारी स्थितियों में बढ़ाई जा सकती है।

journal.cli.install.status.conflict.install.target.fingerprint.changed = इंस्टॉलेशन की स्थिति में टकराव: लक्ष्य का फ़िंगरप्रिंट बदल गया।

journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match = इंस्टॉलेशन की स्थिति में टकराव: बीच में रुकी कोशिश की ID मेल नहीं खाती।

journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match = इंस्टॉलेशन की स्थिति में टकराव: बीच में रुके लक्ष्य का फ़िंगरप्रिंट मेल नहीं खाता।

journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id = इंस्टॉलेशन की स्थिति में टकराव: नई जारी कोशिश ने पुरानी कोशिश की ID दोबारा इस्तेमाल की।

journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id = इंस्टॉलेशन की स्थिति में टकराव: निष्क्रिय स्थिति के अलावा बाकी स्थितियों में कोशिश की ID चाहिए।

journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted = इंस्टॉलेशन की स्थिति में टकराव: सिर्फ़ जारी इंस्टॉलेशन बीच में रोका जा सकता है।

journal.cli.install.status.conflict.stale.install.status.revision = इंस्टॉलेशन की स्थिति में टकराव: स्थिति का रिविज़न पुराना है।

journal.cli.install.status.interrupted = डाउनलोड बीच में रुक गया

journal.cli.install.status.lock = स्थिति लॉक करने में त्रुटि: { $error }

journal.cli.install.status.malformed.file = इंस्टॉलेशन की स्थिति का फ़ॉर्मैट गलत है: { $path }

journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in = इंस्टॉलेशन की स्थिति का फ़ॉर्मैट गलत है: कोशिश की शुरुआती स्थिति in-flight होनी चाहिए।

journal.cli.install.status.malformed.invalid.provider = इंस्टॉलेशन की स्थिति का फ़ॉर्मैट गलत है: { $provider } की स्थिति अमान्य है।

journal.cli.install.status.malformed.owner.must.be.an.object.or.null = इंस्टॉलेशन की स्थिति का फ़ॉर्मैट गलत है: owner, ऑब्जेक्ट या null होना चाहिए।

journal.cli.install.status.malformed.providers = इंस्टॉलेशन की स्थिति का फ़ॉर्मैट गलत है: प्रदाता के इंस्टॉलेशन की स्थिति इनमें से एक होनी चाहिए: [{ $listed }]

journal.cli.install.status.malformed.state = इंस्टॉलेशन की स्थिति का फ़ॉर्मैट गलत है: इंस्टॉलेशन की स्थिति { $state } पहचानी नहीं गई।

journal.cli.install.terminal.write = नेटिव इंस्टॉलेशन विफल रहा और उसकी स्थिति भी नहीं लिखी जा सकी।

journal.cli.install.windows.digest.absent = हस्ताक्षर वाले पेलोड के मैनिफ़ेस्ट में { $path } का डाइजेस्ट नहीं दिया गया।

journal.cli.install.windows.executable.location = जर्नल की चल रही प्रोग्राम फ़ाइल पैकेज की bin डायरेक्टरी में नहीं है: { $path }

journal.cli.install.windows.executable.parent = चल रहे जर्नल की प्रोग्राम फ़ाइल की डायरेक्टरी नहीं है।

journal.cli.install.windows.executable.read = चल रहे जर्नल की प्रोग्राम फ़ाइल का पता नहीं चला: { $error }

journal.cli.install.windows.package.root = पैकेज की bin डायरेक्टरी का पैकेज रूट नहीं है।

journal.cli.install.windows.package.runtime = Windows के स्थानीय विश्लेषण पैकेज की पुष्टि के लिए Windows रनटाइम चाहिए।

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

journal.cli.install.windows.platform = Windows प्लेटफ़ॉर्म समर्थित नहीं है: { $key }

journal.cli.install.windows.target.different = हस्ताक्षर वाले पेलोड का लक्ष्य { $key } से अलग है।

journal.cli.install.windows.target.unsupported = हस्ताक्षर वाले पेलोड का लक्ष्य समर्थित नहीं है।

journal.cli.path.create = जर्नल की डायरेक्टरी नहीं बन सकी ({ $source }): { $path }: { $error }

journal.cli.path.home = journal-path विफल: होम डायरेक्टरी का पता नहीं चल सका

journal.cli.path.utf8 = journal-path विफल: कॉन्फ़िगरेशन मान्य { $encoding } में नहीं है

journal.cli.host.config.overlap = solstone journal config: अस्वीकार: { $target } मौजूदा जर्नल फ़ोल्डर { $current } से टकराता है

journal.cli.host.windows.service.stop.before.switching = दूसरे फ़ोल्डर पर जाने से पहले अपना जर्नल रोकें

journal.cli.host.windows.service.switch.config.unreadable = सहेजी गई जर्नल सेटिंग्स पढ़ी नहीं जा सकीं: { $error }

journal.cli.host.windows.service.switch.folder.missing = वह जर्नल फ़ोल्डर वहाँ नहीं है

journal.cli.host.windows.service.switch.rollback.failed = यह पक्का नहीं हो सका कि आपका जर्नल किस फ़ोल्डर का इस्तेमाल करता है ({ $error })

journal.cli.host.windows.service.switch.folder.unwritable = Windows आपको { $path } में फ़ाइलें सहेजने नहीं दे रहा, इसलिए वहाँ जर्नल नहीं चल सकता। आप अब भी { $current } वाले अपने जर्नल पर हैं। उस फ़ोल्डर में फ़ाइलें सहेजने की अनुमति लें, फिर कोशिश करें।

journal.cli.host.windows.service.switch.returned.not.started = { $target } वाला जर्नल शुरू नहीं हुआ, इसलिए आप वापस { $previous } वाले जर्नल पर हैं, पर वह भी शुरू नहीं हुआ। एक मिनट रुकें, फिर अपना जर्नल शुरू करें।

journal.cli.host.windows.service.switch.returned.running = { $target } वाला जर्नल शुरू नहीं हुआ, इसलिए आप वापस { $previous } वाले जर्नल पर हैं, और वह चल रहा है।

journal.cli.host.windows.service.switch.returned.stopped = { $target } वाला जर्नल शुरू नहीं हुआ, इसलिए आप वापस { $previous } वाले जर्नल पर हैं। वह अब भी बंद है, जैसे बदलने से पहले था।

journal.cli.host.windows.service.switch.stayed = आपका जर्नल अब भी { $target } पर सेट है। अगर आपको { $previous } पर लौटना है, तो कुछ मिनट रुकें और फिर से लौटने की कोशिश करें।

journal.cli.host.windows.service.switch.restart = { $target } वाला जर्नल अभी तक बंद नहीं हुआ है। फ़ोल्डर बदलने से पहले अपना कंप्यूटर रीस्टार्ट करें।

journal.cli.host.windows.service.switch.check.folder = यह पक्का नहीं हो सका कि फ़ोल्डर { $previous } से बदलकर { $target } हो गया है। जाँचें कि आपको कौन-सा फ़ोल्डर इस्तेमाल करना है, फिर उसे दोबारा चुनने की कोशिश करें। अगर ऐसा न हो पाए, तो सहायता टीम से संपर्क करें।
journal.cli.host.windows.service.switch.changed = फ़ोल्डर बदलते समय आपके जर्नल के फ़ोल्डर की सेटिंग्स बदल गईं। दोबारा कोशिश करने से पहले जाँचें कि आपको कौन-सा फ़ोल्डर इस्तेमाल करना है।

journal.cli.host.windows.service.task.profile.unconfirmed = सेवा के शेड्यूल किए गए काम की सहेजी गई प्रोफ़ाइल की पुष्टि नहीं हो सकी

journal.cli.host.mcp.permission.set.help.tiles = { $spaces_2 }{ $opt_preset }{ $spaces_5 }{ $val_everyday } या { $val_everything } लागू करें (उपलब्ध होने पर टाइलें शामिल){ $line_break }{ $spaces_2 }{ $opt_tiles }{ $spaces_13 }टाइल फ़ाइलें पढ़ने और टाइलें सुझाने की अनुमति दें (जब तक आप { $flag_preset } या { $opt_tiles } न दें तब तक बंद; हर { $sub_set } मौजूदा अनुमतियों को बदल देता है){ $line_break }{ $spaces_2 }{ $opt_no_tiles }{ $spaces_10 }{ $flag_preset } या { $flag_category } के साथ टाइलें बंद रखें (सभी अनुमतियाँ हटाने के लिए { $sub_clear } का उपयोग करें){ $line_break }

journal.cli.host.mcp.permission.set.tiles.only = कनेक्शन { $connection } के लिए { $literal_mcp } टाइल अनुमति सेट हुई।

journal.cli.host.mcp.permission.tiles.on = टाइलें: चालू (पढ़ना और सुझाना)

journal.cli.host.mcp.permission.tiles.off = टाइलें: बंद

journal.cli.host.mcp.permission.tiles.unreadable = टाइलें: पढ़ी नहीं जा सकीं (बंद माना गया)

journal.cli.host.mcp.permission.list.tiles.on = टाइलें: चालू

journal.cli.host.mcp.permission.list.tiles.off = टाइलें: बंद

journal.cli.host.mcp.permission.list.tiles.unreadable = टाइलें: अपठनीय

journal.cli.host.mcp.permission.list.tiles.only = { $connection }{ $tab }टाइलें: चालू (पढ़ना और सुझाना)

journal.cli.host.mcp.permission.list.tiles.only.unreadable = { $connection }{ $tab }टाइलें: अपठनीय

journal.cli.host.mcp.permission.set.tiles.unavailable = { $command_solstone_journal_mcp_permission_set }: इस बिल्ड में टाइल अनुमतियाँ संकलित नहीं हैं

journal.cli.host.mcp.permission.set.preset.invalid = { $command_solstone_journal_mcp_permission_set }: { $values } में से एक प्रीसेट चुनें

journal.cli.host.mcp.permission.set.preset.conflict = { $command_solstone_journal_mcp_permission_set }: { $flag_preset } को { $flag_category } या { $flag_places_precision } के साथ नहीं मिलाया जा सकता

journal.cli.host.mcp.permission.set.facet.requires.category = { $command_solstone_journal_mcp_permission_set }: { $flag_facet } के लिए { $flag_preset } या कम से कम एक { $flag_category } चाहिए

journal.cli.host.parser.mcp.permission.set.tiles.conflict = { $command }: त्रुटि: { $flag_tiles } और { $flag_no_tiles } को एक साथ नहीं दिया जा सकता

journal.cli.host.parser.mcp.permission.set.notiles.alone = { $command }: त्रुटि: { $flag_no_tiles } के लिए { $flag_preset } या कम से कम एक { $flag_category } चाहिए; सभी अनुमतियाँ हटाने के लिए { $sub_clear } का उपयोग करें

journal.cli.host.parser.mcp.permission.set.choice.required = { $command }: त्रुटि: { $flag_preset }, कम से कम एक { $flag_category }, या { $flag_tiles } दें

journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset = { $command }: त्रुटि: { $flag } के बाद एक आर्ग्युमेंट चाहिए

journal.cli.host.parser.mcp.permission.set.preset.nonempty = { $command }: त्रुटि: प्रीसेट खाली नहीं होना चाहिए और मान्य { $term } होना चाहिए

journal.cli.host.parser.mcp.permission.set.preset.repeated = { $command }: त्रुटि: { $flag } सिर्फ़ एक बार दे सकते हैं
journal.cli.doctor.task.pace.retry.wait = विश्लेषण कई बार विफल रहा। आपका जर्नल फिर कोशिश करने से पहले कुछ मिनट इंतज़ार कर रहा है।
