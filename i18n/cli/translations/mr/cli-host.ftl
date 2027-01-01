journal.cli.check.disk.error = { $path } येथील मोकळ्या जागेची पडताळणी करता आली नाही: { $message }

journal.cli.check.disk.free = { $path } येथे { $gb } GB मोकळे आहेत (20 GB आवश्यक)

journal.cli.check.disk.low = जर्नल आणि लोकल मॉडेलसाठी किमान 20 GB मोकळी जागा आवश्यक आहे: { $path } येथे { $gb } GB आहेत

journal.cli.check.disk.overflow = मोकळ्या जागेचा ओव्हरफ्लो

journal.cli.check.feedback = ही माहिती तुमच्या कॉम्प्युटरसाठी चुकीची वाटते का? आम्हाला पॅच मिळाल्यास आनंद होईल: { $url }

journal.cli.check.gpu.absent = वापरण्याजोगा GPU सापडला नाही: बंडल केलेल्या लोकल मॉडेलसाठी हार्डवेअर GPU आवश्यक आहे

journal.cli.check.gpu.absent.linux = वापरण्याजोगा GPU सापडला नाही: बंडल केलेल्या लोकल मॉडेलसाठी किमान 6 GB असलेला हार्डवेअर GPU आवश्यक आहे

journal.cli.check.gpu.cuda.integrity = CUDA रनटाइम अखंडता तपासणी अयशस्वी

journal.cli.check.gpu.low.linux = GPU { $gpu } कडे { $gb } GB आहेत: बंडल केलेल्या लोकल मॉडेलसाठी किमान 6 GB आवश्यक आहेत

journal.cli.check.gpu.low.windows = GPU { $gpu } कडे { $gb } GB आहेत; बंडल केलेल्या लोकल मॉडेलसाठी किमान 6 GB आवश्यक आहेत

journal.cli.check.gpu.nvidia = { $gb } GB असलेला NVIDIA GPU

journal.cli.check.gpu.nvidia.cpu = { $gb } GB असलेला NVIDIA GPU; मॉडेल तुमच्या GPU वर चालते; या कॉम्प्युटरवर ट्रान्सक्रिप्शन तुमच्या CPU वर चालते

journal.cli.check.gpu.nvidia.low = NVIDIA GPU कडे { $gb } GB आहेत: बंडल केलेल्या लोकल मॉडेलसाठी किमान 6 GB आवश्यक आहेत

journal.cli.check.gpu.nvidia.unknown = NVIDIA GPU आढळला पण त्याची मेमरी वाचता आली नाही: GPU ची तयारी अज्ञात आहे

journal.cli.check.gpu.readiness.unknown = GPU ची तयारी ठरवता आली नाही: { $error }

journal.cli.check.gpu.render.permission = { $path } अंतर्गत GPU रेंडर नोड आहे, पण तुमचे खाते तो उघडू शकत नाही. `{ $repair }` ने स्वतःला render गटात जोडा, कॉम्प्युटर रीस्टार्ट करा आणि `{ $command }` पुन्हा चालवा

journal.cli.check.gpu.unified = { $gb } GB (युनिफाइड मेमरी) असलेला NVIDIA GPU

journal.cli.check.gpu.unified.cpu = { $gb } GB (युनिफाइड मेमरी) असलेला NVIDIA GPU; मॉडेल तुमच्या GPU वर चालते; या कॉम्प्युटरवर ट्रान्सक्रिप्शन तुमच्या CPU वर चालते

journal.cli.check.gpu.unknown = GPU मेमरी वाचता आली नाही. लोकल विचारप्रक्रियेसाठी किमान 6 GB आवश्यक आहेत

journal.cli.check.gpu.vulkan = { $gb } GB असलेला Vulkan GPU { $gpu }

journal.cli.check.gpu.vulkan.cpu = { $gb } GB असलेला Vulkan GPU { $gpu }; मॉडेल तुमच्या GPU वर चालते; या कॉम्प्युटरवर ट्रान्सक्रिप्शन तुमच्या CPU वर चालते

journal.cli.check.gpu.vulkan.incomplete = NVIDIA GPU सापडला नाही आणि Vulkan चाचणी पूर्ण झाली नाही: GPU ची तयारी अज्ञात आहे

journal.cli.check.label.ced = ced

journal.cli.check.label.disk = डिस्क

journal.cli.check.label.gpu = gpu

journal.cli.check.label.memory = मेमरी

journal.cli.check.label.platform = प्लॅटफॉर्म

journal.cli.check.label.ram = ram

journal.cli.check.label.rfdetr = rfdetr

journal.cli.check.marker.blocked = [अडथळा]

journal.cli.check.marker.ok = [ठीक]

journal.cli.check.marker.unknown = [अज्ञात]

journal.cli.check.marker.warn = [चेतावणी]

journal.cli.check.memory.available = एकूण मेमरी पुरेशी आहे, पण आत्ता फक्त { $gb } GB मोकळी आहे: लोकल मॉडेल लोड होण्यापूर्वी काही ॲप्स बंद करा

journal.cli.check.memory.eligible = { $gb } GB मेमरी ही किमान 16 GB ची अट पूर्ण करते

journal.cli.check.memory.minimum = बंडल केलेल्या लोकल मॉडेलसाठी Apple Silicon ला किमान 16 GB मेमरी आवश्यक आहे (या Mac कडे { $gb } GB आहेत)

journal.cli.check.memory.unknown = उपलब्ध मेमरीची पडताळणी करता आली नाही

journal.cli.check.overall.blocked = तयार नाही: हा कॉम्प्युटर अजून बंडल केलेली लोकल मॉडेल चालवू शकत नाही.

journal.cli.check.overall.ready = तयार: पुढे जर्नल इंस्टॉल करा, { $file } पहा

journal.cli.check.overall.warning = बऱ्यापैकी तयार (वरील चेतावण्या पहा): तुम्ही जर्नल इंस्टॉल करू शकता, { $file } पहा

journal.cli.check.platform.apple = Apple Silicon macOS (arm64)

journal.cli.check.platform.intel = Intel Mac ला सपोर्ट नाही: Apple Silicon Mac वापरा, किंवा सपोर्ट असलेल्या Linux वर जर्नल चालवा.

journal.cli.check.platform.linux = Linux ({ $arch })

journal.cli.check.platform.unsupported = { $os }/{ $arch } वर अजून बंडल केलेली लोकल मॉडेल चालू शकत नाहीत. सपोर्ट असलेले प्लॅटफॉर्म: apple silicon macos, x86_64/aarch64 linux आणि x86_64/aarch64 windows.

journal.cli.check.platform.windows = Windows ({ $arch })

journal.cli.check.ram.low = { $gb } GB सिस्टम मेमरी कमी आहे: 8 GB किंवा अधिक मेमरीचा सल्ला दिला जातो

journal.cli.check.ram.total = { $gb } GB सिस्टम मेमरी

journal.cli.check.ram.unknown = सिस्टम मेमरीची पडताळणी करता आली नाही

journal.cli.check.title = { $command }: हा कॉम्प्युटर बंडल केलेल्या लोकल मॉडेलसह जर्नल चालवू शकतो का?

journal.cli.depict.admission = जर्नल प्रोसेस स्वीकारण्याची तपासणी अयशस्वी: { $detail }

journal.cli.depict.admission.binding.mismatch = लाँच इंस्टॉलेशनची जोडणी जुळत नाही

journal.cli.depict.admission.birth.invalid = { $linux } प्रोसेस सुरू झाल्याच्या ओळखीतील { $boot } चुकीच्या स्वरूपात आहे

journal.cli.depict.admission.birth.position = { $linux } प्रोसेस सुरू झाल्याच्या ओळखीतील { $boot } ओळ { $line } स्तंभ { $column } येथे चुकीच्या स्वरूपात आहे

journal.cli.depict.admission.byte.count = लाँच पाइपने अवैध बाइट संख्या दिली

journal.cli.depict.admission.cleanup.pending = आधीच्या लाँचची { $io } साफसफाई अजून अपूर्ण आहे

journal.cli.depict.admission.commit.mismatch = लाँच स्वीकारण्याचे कमिट जुळत नाही

journal.cli.depict.admission.deadline.elapsed = लाँचची वेळ मर्यादा संपली

journal.cli.depict.admission.deadline.invalid = मुदत संपलेली किंवा अवैध { $windows } लाँच वेळ मर्यादा

journal.cli.depict.admission.descriptor.encoding = { $unicode } नसलेला { $windows } लाँच डिस्क्रिप्टर

journal.cli.depict.admission.descriptor.size = खूप मोठा { $windows } लाँच डिस्क्रिप्टर

journal.cli.depict.admission.endpoint = अवैध लाँच एंडपॉइंट

journal.cli.depict.admission.entry.hosted = hosted एन्ट्रीवर इंस्टॉल केलेली टास्क आली

journal.cli.depict.admission.entry.mismatch = लाँचचा प्रकार किंवा इंस्टॉल केलेली कृती जुळत नाही

journal.cli.depict.admission.frame.size = अवैध लाँच फ्रेम आकार

journal.cli.depict.admission.grant.access = लाँच handle चा ॲक्सेस किंवा प्रकार त्याच्या परवानगीशी जुळत नाही

journal.cli.depict.admission.grant.disk = लाँच परवानगी ही डिस्क फाइल नाही

journal.cli.depict.admission.grant.duplicate = डुप्लिकेट लाँच handle किंवा परवानगीचा प्रकार

journal.cli.depict.admission.grant.ordinary = लाँच परवानगी ही साधी डिस्क फाइल नाही

journal.cli.depict.admission.guard.duplicate = इंस्टॉलेशन संरक्षक तपासणी: डुप्लिकेट ओळख संरक्षक तपासणी { $field }

journal.cli.depict.admission.guard.encoding = { $unicode } नसलेली इंस्टॉलेशन संरक्षक तपासणी

journal.cli.depict.admission.guard.invalid = इंस्टॉलेशन संरक्षक तपासणी: अवैध ओळख संरक्षक तपासणी { $field }

journal.cli.depict.admission.guard.mismatch = लाँचचे संरक्षक टपल वारशाने मिळालेल्या संरक्षक तपासणीपेक्षा वेगळे आहे

journal.cli.depict.admission.guard.missing = इंस्टॉलेशन संरक्षक तपासणी: ओळख संरक्षक तपासणीची फील्ड अपूर्ण आहेत

journal.cli.depict.admission.handle.invalid = अवैध हस्तांतरित handle

journal.cli.depict.admission.identity.io.local.folder = { $local_data } ज्ञात फोल्डर शोधून काढणे: { $error }

journal.cli.depict.admission.identity.io.marker.clone = हस्तांतरणाचा मार्कर क्लोन करणे: { $error }

journal.cli.depict.admission.identity.io.marker.read = हस्तांतरणाचा मार्कर वाचणे: { $error }

journal.cli.depict.admission.identity.io.marker.stat = हस्तांतरणाच्या मार्करची स्थिती तपासणे: { $error }

journal.cli.depict.admission.identity.io.namespace.read = नेमस्पेस डिरेक्टरी वाचणे: { $error }

journal.cli.depict.admission.identity.io.owner.open = मालक डिरेक्टरी उघडणे: { $error }

journal.cli.depict.admission.identity.io.record.read = ओळखीची नोंद वाचणे: { $error }

journal.cli.depict.admission.identity.io.record.stat = ओळखीच्या नोंदीची स्थिती तपासणे: { $error }

journal.cli.depict.admission.identity.io.root = रूट अधिकृत स्वरूपात आणणे: { $error }

journal.cli.depict.admission.identity.io.storage.attrs = स्टोरेज गुणधर्म तपासणे: { $error }

journal.cli.depict.admission.identity.io.storage.file = स्टोरेज फाइल उघडणे: { $error }

journal.cli.depict.admission.identity.io.storage.identity = स्टोरेज ओळख तपासणे: { $error }

journal.cli.depict.admission.identity.io.storage.lock = ओळख स्टोरेज लॉक करणे: { $error }

journal.cli.depict.admission.identity.io.storage.open = स्टोरेज डिरेक्टरी उघडणे: { $error }

journal.cli.depict.admission.identity.local.encoding = { $local_data } ज्ञात फोल्डर वैध { $utf } नाही

journal.cli.depict.admission.identity.marker.content = हस्तांतरणाच्या मार्करमधील मजकूर अवैध आहे

journal.cli.depict.admission.identity.marker.missing = कमिट केलेल्या नोंदीला हस्तांतरणाचा मार्कर नाही

journal.cli.depict.admission.identity.marker.orphan = नोंद नसलेला हस्तांतरणाचा मार्कर

journal.cli.depict.admission.identity.marker.size = हस्तांतरणाच्या मार्करचा आकार अवैध आहे

journal.cli.depict.admission.identity.namespace.child = अज्ञात नेमस्पेस चाइल्ड

journal.cli.depict.admission.identity.owner.poisoned = मालकी समन्वयक वापरासाठी अयोग्य ठरला आहे

journal.cli.depict.admission.identity.path.device = { $windows } मधील verbatim आणि डिव्हाइस पाथ स्वीकारले जात नाहीत

journal.cli.depict.admission.identity.path.encoding = { $windows } पाथ वैध { $utf } नाही

journal.cli.depict.admission.identity.path.escape = { $windows } पाथ त्याच्या पूर्ण रूटच्या बाहेर जातो

journal.cli.depict.admission.identity.path.nul = { $windows } पाथच्या आत { $nul } आहे

journal.cli.depict.admission.identity.path.relative = { $windows } पाथ पूर्ण असणे आवश्यक आहे

journal.cli.depict.admission.identity.path.server = { $windows } { $unc } पाथमध्ये सर्व्हर नाही

journal.cli.depict.admission.identity.path.share = { $windows } { $unc } पाथमध्ये शेअर नाही

journal.cli.depict.admission.identity.path.size = पाथ { $limit } बाइटपेक्षा मोठा आहे

journal.cli.depict.admission.identity.prepared = इंस्टॉलेशन ओळखीची नोंद तयार ठेवली आहे

journal.cli.depict.admission.identity.record.missing = नेमस्पेसची नोंद नाही

journal.cli.depict.admission.identity.record.size = ओळखीची नोंद मर्यादेबाहेर आहे

journal.cli.depict.admission.identity.root.mismatch = नोंद मागितलेल्या रूटशी जोडलेली नाही

journal.cli.depict.admission.identity.storage.directory = स्टोरेज पाथ ही डिरेक्टरी नाही

journal.cli.depict.admission.identity.storage.file = स्टोरेज पाथ ही साधी फाइल नाही

journal.cli.depict.admission.identity.storage.reparse = स्टोरेज पाथ हा रीपार्स पॉइंट आहे

journal.cli.depict.admission.identity.tombstoned = इंस्टॉलेशन ओळखीच्या नोंदीवर हटवल्याची खूण आहे

journal.cli.depict.admission.nonce = अवैध लाँच एंडपॉइंट नॉन्स

journal.cli.depict.admission.obsolete = कालबाह्य { $windows } लाँच मार्कर

journal.cli.depict.admission.offer.mismatch = लाँच ऑफरचा मूळ स्रोत जुळत नाही

journal.cli.depict.admission.parent.mismatch = लाँच सर्व्हर हा नेमका थेट पॅरेंट नाही

journal.cli.depict.admission.parent.provenance = पॅरेंट लाँचचा अवैध मूळ स्रोत

journal.cli.depict.admission.peer.unverified = लाँच पाइप पीअर सुरू असल्याची पडताळणी होऊ शकत नाही

journal.cli.depict.admission.process.creation = सध्याच्या { $windows } प्रोसेस तयार होण्याची वेळ ({ $filetime }) उपलब्ध नाही

journal.cli.depict.admission.process.signaled = सध्याच्या { $windows } प्रोसेसला सिग्नल मिळाला आहे

journal.cli.depict.admission.provenance = लाँचचा अवैध मूळ स्रोत

journal.cli.depict.admission.record.ascii = ओळखीची नोंद { $ascii } नाही

journal.cli.depict.admission.record.checksum = ओळखीच्या नोंदीचा चेकसम जुळत नाही

journal.cli.depict.admission.record.field = ओळखीच्या नोंदीतील अवैध फील्ड { $field }

journal.cli.depict.admission.record.lines = ओळखीची नोंद नेमक्या 8 { $linefeed } ओळींची नाही

journal.cli.depict.admission.record.size = ओळखीची नोंद { $size } पेक्षा मोठी आहे

journal.cli.depict.admission.root.missing = लाँच एक्झिक्युटेबल फाइलला इंस्टॉलेशन रूट नाही

journal.cli.depict.admission.server.mismatch = लाँच पाइप सर्व्हरची ओळख जुळत नाही

journal.cli.depict.admission.snapshot.absent = सध्याची प्रोसेस पॅरेंट स्नॅपशॉटमध्ये नाही

journal.cli.depict.admission.task.provenance = इंस्टॉल केलेल्या टास्कचा अवैध मूळ स्रोत

journal.cli.depict.admission.wait.complete = लाँच { $io } प्रतीक्षा अयशस्वी: { $error }; { $io } रद्दीकरण पूर्ण झाले

journal.cli.depict.admission.wait.deadline.complete = लाँचची वेळ मर्यादा संपली; { $io } रद्दीकरण पूर्ण झाले

journal.cli.depict.admission.wait.deadline.incomplete = लाँचची वेळ मर्यादा संपली; { $io } साफसफाई अपूर्ण राहिली आणि ठेवली आहे

journal.cli.depict.admission.wait.incomplete = लाँच { $io } प्रतीक्षा अयशस्वी: { $error }; { $io } साफसफाई अपूर्ण राहिली आणि ठेवली आहे

journal.cli.depict.detection.unavailable = वस्तू ओळख उपलब्ध नाही. { $engine } फाइल तपासण्यासाठी किंवा दुरुस्त करण्यासाठी `{ $command }` चालवा.

journal.cli.depict.detection.unavailable.windows = वस्तू ओळख उपलब्ध नाही. तुमचे जर्नल दुरुस्त करा किंवा पुन्हा इंस्टॉल करा.

journal.cli.depict.help = वापर: { $syntax }

journal.cli.depict.input.kind = ही इमेज नाही: { $path }. काहीही बदललेले नाही. त्याऐवजी इमेज फाइल निवडा.

journal.cli.depict.metadata.invalid = नेटिव्ह depict: अवैध { $variable } { $format }

journal.cli.describe.cancelled = describe रद्द केले

journal.cli.describe.decode.failed = व्हिडिओ डिकोड करता आला नाही: { $path }

journal.cli.describe.deferred = describe पुढे ढकलले

journal.cli.describe.deferred.reason = describe पुढे ढकलले: { $reason }

journal.cli.describe.faces.skipped = चेहऱ्यांची माहिती जोडणे वगळले: { $kind }

journal.cli.describe.file.encoding = व्हिडिओ पाथमधील फाइलचे नाव { $encoding } मध्ये असणे आवश्यक आहे

journal.cli.describe.input.kind = हे स्क्रीन रेकॉर्डिंग किंवा इमेज नाही: { $path }. काहीही बदललेले नाही. त्याऐवजी व्हिडिओ किंवा इमेज फाइल निवडा.

journal.cli.describe.output.encode = आउटपुट एन्कोड करता आले नाही: { $error }

journal.cli.describe.output.write = आउटपुट लिहिता आले नाही: { $error }

journal.cli.describe.path.config = जर्नलचा पाथ वाचता आला नाही: { $reason }

journal.cli.describe.path.home = होम डिरेक्टरी शोधून काढता आली नाही: { $reason }

journal.cli.describe.pipeline.flat.bound = जोडलेल्या डिरेक्टरीचे नाव अस्तित्वात आहे आणि ती डिरेक्टरी नाही

journal.cli.describe.pipeline.flat.create.flat.directory.child = { $path } साठी फ्लॅट डिरेक्टरीतील चाइल्ड तयार करता आले नाही: { $detail }

journal.cli.describe.pipeline.flat.normal = नाव हा एकच साधा कॉम्पोनंट असणे आवश्यक आहे

journal.cli.describe.pipeline.flat.read.flat.directory.identity = { $path } साठी फ्लॅट डिरेक्टरीची ओळख वाचता आली नाही: { $detail }

journal.cli.describe.pipeline.flat.relative = पाथ हा साध्या, पोर्टेबल कॉम्पोनंटचा रिकामा नसलेला क्रम असणे आवश्यक आहे

journal.cli.describe.pipeline.flat.revalidate.flat.directory = { $path } साठी फ्लॅट डिरेक्टरीची पुन्हा पडताळणी करता आली नाही: { $detail }

journal.cli.describe.pipeline.flat.stat.flat.directory.descendant = { $path } साठी फ्लॅट डिरेक्टरीतील खालच्या नोंदीची स्थिती तपासता आली नाही: { $detail }

journal.cli.describe.pipeline.flat.stat.opened.flat.directory.descendant = { $path } साठी उघडलेल्या फ्लॅट डिरेक्टरीतील खालच्या नोंदीची स्थिती तपासता आली नाही: { $detail }

journal.cli.describe.pipeline.flat.utf8 = हे नाव वैध { $encoding } मजकूर नाही

journal.cli.describe.pipeline.frames.failed = describe फ्रेमच्या सर्व विनंत्या अयशस्वी झाल्या

journal.cli.describe.pipeline.install.observe.installed.destination.after.move = { $path }: हलवल्यानंतर इंस्टॉल केलेले लक्ष्य तपासणे: { $detail }

journal.cli.describe.pipeline.install.reconcile.install.after.failed.move = { $path }: हलवणे अयशस्वी झाल्यानंतर इंस्टॉलचा ताळमेळ घेणे: { $detail }

journal.cli.describe.pipeline.install.revalidate.install.paths.after.move = { $path }: हलवल्यानंतर इंस्टॉल पाथची पुन्हा पडताळणी करणे: { $detail }

journal.cli.describe.pipeline.jobs = { $flag } धन असणे आवश्यक आहे

journal.cli.describe.pipeline.merge.frame = मर्ज फ्रेम नाही

journal.cli.describe.pipeline.metadata.object = { $segment_meta } ऑब्जेक्ट असणे आवश्यक आहे

journal.cli.describe.pipeline.ocr.coverage = स्क्रीन { $ocr } अपूर्ण आहे; खाजगी फ्रेम डीबग नोंदींमध्ये हा खंड दाखवला आहे

journal.cli.describe.pipeline.ocr.publication = स्क्रीन { $ocr } जागी ठेवणे अयशस्वी झाले: { $kind }

journal.cli.describe.pipeline.ocr.retire = स्क्रीन { $ocr } मधील जुना एकत्रित डेटा बंद करता आला नाही: { $kind }

journal.cli.describe.pipeline.parent = व्हिडिओला वरची डिरेक्टरी नाही

journal.cli.describe.pipeline.progress = describe फ्रेम विंडोमध्ये कोणतीही प्रगती झाली नाही

journal.cli.describe.pipeline.publish.anchor.is.not.a.mount.manager.volume.guid.path = अँकर हा { $manager } व्हॉल्यूम { $guid } पाथ नाही

journal.cli.describe.pipeline.publish.changed = तयार केलेली जागी ठेवण्याची माहिती बदलली

journal.cli.describe.pipeline.publish.component = जागी ठेवण्याचा शेवटचा कॉम्पोनंट साधा कॉम्पोनंट नाही

journal.cli.describe.pipeline.publish.current.directory.is.not.valid.utf = सध्याची डिरेक्टरी वैध { $encoding } नाही

journal.cli.describe.pipeline.publish.destination = जागी ठेवण्याचे लक्ष्य ही साधी फाइल नाही

journal.cli.describe.pipeline.publish.destination.already.identifies.the.source.file = लक्ष्य आधीच स्रोत फाइलच दाखवते

journal.cli.describe.pipeline.publish.destination.changed.during.publication = जागी ठेवताना लक्ष्य बदलले

journal.cli.describe.pipeline.publish.destination.has.no.normal.name = लक्ष्याला साधे नाव नाही

journal.cli.describe.pipeline.publish.destination.is.a.reparse.point = लक्ष्य हा रीपार्स पॉइंट आहे

journal.cli.describe.pipeline.publish.destination.is.not.a.regular.file = लक्ष्य ही साधी फाइल नाही

journal.cli.describe.pipeline.publish.identity = तयार केलेल्या जागी ठेवण्याच्या फाइलची ओळख बदलली

journal.cli.describe.pipeline.publish.identity.value.out.of.range = ओळखीचे मूल्य श्रेणीच्या बाहेर आहे

journal.cli.describe.pipeline.publish.install.publication.exhausted = इंस्टॉल जागी ठेवण्याचे प्रयत्न संपले

journal.cli.describe.pipeline.publish.leaf = जागी ठेवण्याचा शेवटचा कॉम्पोनंट नाही

journal.cli.describe.pipeline.publish.mode.exceeds.o = मोड { $octal } पेक्षा मोठा आहे

journal.cli.describe.pipeline.publish.move.spelling.contains.an.interior.nul = हलवतानाच्या नावाच्या आत { $nul } आहे

journal.cli.describe.pipeline.publish.parent = जागी ठेवण्याची वरची डिरेक्टरी नाही

journal.cli.describe.pipeline.publish.path = { $path }: { $detail }

journal.cli.describe.pipeline.publish.publication.path.is.not.valid.utf = जागी ठेवण्याचा पाथ वैध { $encoding } नाही

journal.cli.describe.pipeline.publish.published.destination.identity.does.not.match.the.live.source = जागी ठेवलेल्या लक्ष्याची ओळख सध्याच्या स्रोताशी जुळत नाही

journal.cli.describe.pipeline.publish.published.destination.is.not.a.regular.file = जागी ठेवलेले लक्ष्य ही साधी फाइल नाही

journal.cli.describe.pipeline.publish.published.destination.name.is.absent = जागी ठेवलेल्या लक्ष्याचे नाव नाही

journal.cli.describe.pipeline.publish.source.and.destination.are.on.different.volumes = स्रोत आणि लक्ष्य वेगवेगळ्या व्हॉल्यूमवर आहेत

journal.cli.describe.pipeline.publish.source.and.destination.name.the.same.file = स्रोत आणि लक्ष्य एकाच फाइलकडे निर्देश करतात

journal.cli.describe.pipeline.publish.source.has.no.normal.name = स्रोताला साधे नाव नाही

journal.cli.describe.pipeline.publish.source.identity.changed.before.publication = जागी ठेवण्याआधी स्रोताची ओळख बदलली

journal.cli.describe.pipeline.publish.source.identity.is.negative = स्रोताची ओळख ऋण आहे

journal.cli.describe.pipeline.publish.source.name.changed.before.publication = जागी ठेवण्याआधी स्रोताचे नाव बदलले

journal.cli.describe.pipeline.publish.source.name.is.absent.before.publication = जागी ठेवण्याआधी स्रोताचे नाव नाही

journal.cli.describe.pipeline.publish.sync = describe जागी ठेवण्याच्या वरच्या डिरेक्टरीचे सिंक अयशस्वी: { $error }

journal.cli.describe.pipeline.publish.uncertain = { $path }: { $operation }: { $detail }

journal.cli.describe.pipeline.reappear = describe फ्रेम { $frame } त्याच टाइमस्टँपसह पुन्हा दिसली नाही

journal.cli.describe.pipeline.record.parent.changed = स्क्रीनवरील मजकुराची वरची डिरेक्टरी बदलली

journal.cli.describe.pipeline.record.parent.plain = स्क्रीनवरील मजकुराची वरची डिरेक्टरी ही साधी डिरेक्टरी नाही

journal.cli.describe.pipeline.reopen = फ्रेम पेलोड तयार करण्यासाठी describe ला व्हिडिओ पुन्हा उघडता आला नाही

journal.cli.describe.pipeline.resize = वर्गीकरण फ्रेमचा आकार बदलता आला नाही

journal.cli.describe.pipeline.response.id = सेशन प्रतिसादात ID नाही

journal.cli.describe.pipeline.response.unmatched = जुळणी नसलेला प्रतिसाद

journal.cli.describe.pipeline.retry.binding = { $ocr } पुन्हा प्रयत्न करण्याची फ्रेम जोडणी बदलली

journal.cli.describe.pipeline.retry.evidence.missing = पुन्हा प्रयत्न करण्याचा पुरावा नाही

journal.cli.describe.pipeline.retry.handler = नेटिव्ह अपयश हँडलर बदलला

journal.cli.describe.pipeline.retry.id = नेटिव्ह पुन्हा प्रयत्नाची ओळख { $encoding } नाही

journal.cli.describe.pipeline.retry.incomplete = { $ocr } पुन्हा प्रयत्न शेवटच्या पात्र फ्रेमपर्यंत पोहोचला नाही

journal.cli.describe.pipeline.retry.input.changed = वाचताना पुन्हा प्रयत्नाचे इनपुट बदलले

journal.cli.describe.pipeline.retry.input.regular = पुन्हा प्रयत्नाचे इनपुट ही साधी फाइल नाही

journal.cli.describe.pipeline.retry.io.allocate = तयारीची जागा तयार करता आली नाही

journal.cli.describe.pipeline.retry.io.dest.namespace = जागी ठेवण्याआधी लक्ष्याचे नेमस्पेस बदलले

journal.cli.describe.pipeline.retry.io.file.kind = नोंद ही साधी फाइल नाही

journal.cli.describe.pipeline.retry.io.file.reparse = नोंद हा रीपार्स पॉइंट आहे

journal.cli.describe.pipeline.retry.io.fsync = { $path } साठी वरच्या डिरेक्टरीचा fsync नीट चालत नाही: { $error }

journal.cli.describe.pipeline.retry.io.parent.identity = जागी ठेवण्याआधी जोडलेल्या वरच्या डिरेक्टरीची ओळख बदलली

journal.cli.describe.pipeline.retry.io.parent.kind = वरची डिरेक्टरी ही खरी, लिंक नसलेली डिरेक्टरी नाही

journal.cli.describe.pipeline.retry.io.parent.rename = जागी ठेवण्याआधी वरच्या डिरेक्टरीचा पाथ बदलला

journal.cli.describe.pipeline.retry.io.parent.reparse = वरची डिरेक्टरी हा रीपार्स पॉइंट आहे

journal.cli.describe.pipeline.retry.io.prepare = तयार करताना तयारीच्या जागेची ओळख बदलली

journal.cli.describe.pipeline.retry.io.stage.identity = जागी ठेवण्याआधी तयारीच्या जागेची ओळख बदलली

journal.cli.describe.pipeline.retry.io.stage.namespace = जागी ठेवण्याआधी तयारीच्या जागेचे नेमस्पेस बदलले

journal.cli.describe.pipeline.retry.io.tmp = वेगळी तात्पुरती फाइल तयार करता आली नाही

journal.cli.describe.pipeline.retry.journal = नेटिव्ह पुन्हा प्रयत्नाचे जर्नल जुळत नाही

journal.cli.describe.pipeline.retry.open = { $ocr } पुन्हा प्रयत्नासाठी व्हिडिओ पुन्हा उघडता आला नाही

journal.cli.describe.pipeline.retry.permission.changed = नेटिव्ह पुन्हा प्रयत्नाची परवानगी बदलली

journal.cli.describe.pipeline.retry.permission.missing = नेटिव्ह पुन्हा प्रयत्नाची परवानगी नाही

journal.cli.describe.pipeline.root.canonicalize.journal.root = जर्नलचे रूट अधिकृत स्वरूपात आणणे: { $detail }

journal.cli.describe.pipeline.root.cloud.files.sync.root.status.could.not.be.verified = { $cloud_files } सिंक-रूट स्थितीची पडताळणी करता आली नाही

journal.cli.describe.pipeline.root.filesystem.is.not.ntfs.or.refs = फाइलसिस्टम { $ntfs } किंवा { $refs } नाही

journal.cli.describe.pipeline.root.filesystem.type.could.not.be.verified = फाइलसिस्टमचा प्रकार पडताळता आला नाही

journal.cli.describe.pipeline.root.journal.root.contains.a.reparse.point = जर्नलच्या रूटमध्ये रीपार्स पॉइंट आहे

journal.cli.describe.pipeline.root.journal.root.contains.an.interior.nul = जर्नलच्या रूटच्या आत { $nul } आहे

journal.cli.describe.pipeline.root.journal.root.has.an.invalid.portable.name = जर्नलच्या रूटला अवैध पोर्टेबल नाव आहे

journal.cli.describe.pipeline.root.journal.root.is.a.cloud.files.sync.root = जर्नलचे रूट हे { $cloud_files } सिंक रूट आहे

journal.cli.describe.pipeline.root.journal.root.is.a.reparse.point = जर्नलचे रूट हा रीपार्स पॉइंट आहे

journal.cli.describe.pipeline.root.journal.root.is.on.a.non.local.volume = जर्नलचे रूट लोकल नसलेल्या व्हॉल्यूमवर आहे

journal.cli.describe.pipeline.root.journal.root.is.on.a.ram.disk = जर्नलचे रूट { $ram } डिस्कवर आहे

journal.cli.describe.pipeline.root.journal.root.is.on.removable.or.optical.media = जर्नलचे रूट काढता येणाऱ्या किंवा ऑप्टिकल मीडियावर आहे

journal.cli.describe.pipeline.root.journal.root.must.be.lexically.canonical = जर्नलचे रूट शब्दरचनेनुसार अधिकृत स्वरूपात असणे आवश्यक आहे

journal.cli.describe.pipeline.root.journal.root.must.use.a.fully.qualified.drive.path = जर्नलच्या रूटसाठी पूर्ण ड्राइव्ह पाथ वापरणे आवश्यक आहे

journal.cli.describe.pipeline.root.journal.root.volume.type.is.unknown = जर्नलच्या रूटच्या व्हॉल्यूमचा प्रकार अज्ञात आहे

journal.cli.describe.pipeline.root.open.filesystem.root = फाइलसिस्टम रूट उघडणे: { $detail }

journal.cli.describe.pipeline.root.open.journal.directory = जर्नल डिरेक्टरी उघडणे: { $detail }

journal.cli.describe.pipeline.root.open.journal.root = जर्नलचे रूट उघडणे: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.ancestor = जर्नलच्या रूटची वरची डिरेक्टरी उघडणे: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.namespace.watch = जर्नलच्या रूटची नेमस्पेस वॉच उघडणे: { $detail }

journal.cli.describe.pipeline.root.open.verified.drive.root = पडताळलेले ड्राइव्ह रूट उघडणे: { $detail }

journal.cli.describe.pipeline.root.open.verified.journal.root = पडताळलेले जर्नलचे रूट उघडणे: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.ancestor.attributes = जर्नलच्या रूटच्या वरच्या डिरेक्टरीचे गुणधर्म तपासणे: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.attributes = जर्नलच्या रूटचे गुणधर्म तपासणे: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.drive.type = जर्नलच्या रूटचा ड्राइव्ह प्रकार तपासणे: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.identity = जर्नलच्या रूटची ओळख तपासणे: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.attributes = जर्नलच्या रूटच्या नेमस्पेस वॉचचे गुणधर्म तपासणे: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.identity = जर्नलच्या रूटच्या नेमस्पेस वॉचची ओळख तपासणे: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.attributes = ठेवलेल्या जर्नलच्या रूटचे गुणधर्म तपासणे: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.identity = ठेवलेल्या जर्नलच्या रूटची ओळख तपासणे: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.attributes = पडताळलेल्या ड्राइव्ह रूटचे गुणधर्म तपासणे: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.identity = पडताळलेल्या ड्राइव्ह रूटची ओळख तपासणे: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.attributes = पडताळलेल्या जर्नलच्या रूटचे गुणधर्म तपासणे: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.identity = पडताळलेल्या जर्नलच्या रूटची ओळख तपासणे: { $detail }

journal.cli.describe.pipeline.root.read.source.file.identity = स्रोत फाइलची ओळख वाचणे: { $detail }

journal.cli.describe.pipeline.root.restat.acquired.journal.root = मिळालेल्या जर्नलच्या रूटची पुन्हा स्थिती तपासणे: { $detail }

journal.cli.describe.pipeline.root.stat.acquired.journal.root = मिळालेल्या जर्नलच्या रूटची स्थिती तपासणे: { $detail }

journal.cli.describe.pipeline.root.stat.canonical.root.component = अधिकृत रूट कॉम्पोनंटची स्थिती तपासणे: { $detail }

journal.cli.describe.pipeline.root.stat.opened.canonical.root.component = उघडलेल्या अधिकृत रूट कॉम्पोनंटची स्थिती तपासणे: { $detail }

journal.cli.describe.pipeline.root.stat.opened.filesystem.root = उघडलेल्या फाइलसिस्टम रूटची स्थिती तपासणे: { $detail }

journal.cli.describe.pipeline.row.frame = describe ओळीत { $frame_key } नाही

journal.cli.describe.pipeline.source.bytes = { $ocr } स्रोताचे बाइट बदलले

journal.cli.describe.pipeline.source.changed = जागी ठेवण्याआधी { $ocr } स्रोत बदलला

journal.cli.describe.pipeline.source.identity = { $ocr } स्रोताची ओळख बदलली

journal.cli.describe.pipeline.source.open = उघडताना { $ocr } स्रोत बदलला

journal.cli.describe.pipeline.source.plain = { $ocr } स्रोत ही साधी फाइल नाही

journal.cli.describe.pipeline.temp = describe तात्पुरती फाइल तयार करता आली नाही

journal.cli.describe.pipeline.timestamp = describe फ्रेम { $frame } मध्ये टाइमस्टँप नाही

journal.cli.describe.pipeline.windows.cleanup = { $detail }; तयारीची जागा { $stage } काढून टाकता आली नाही: { $error }

journal.cli.describe.pipeline.windows.name.alternate.data.stream = नावामध्ये कोलन आहे

journal.cli.describe.pipeline.windows.name.control = नावामध्ये कंट्रोल कॅरेक्टर आहे

journal.cli.describe.pipeline.windows.name.dot.component = '.' आणि '..' ही वैध नावे नाहीत

journal.cli.describe.pipeline.windows.name.empty = नाव रिकामे आहे

journal.cli.describe.pipeline.windows.name.forbidden.character = नावामध्ये असे अक्षर किंवा चिन्ह आहे ज्याला { $windows } परवानगी देत नाही

journal.cli.describe.pipeline.windows.name.reserved.device = हे नाव { $windows } साठी राखून ठेवलेले आहे

journal.cli.describe.pipeline.windows.name.root.or.prefix = नाव हा एकच सापेक्ष कॉम्पोनंट असणे आवश्यक आहे

journal.cli.describe.pipeline.windows.name.separator = नावामध्ये पाथ सेपरेटर आहे

journal.cli.describe.pipeline.windows.name.too.long = नाव { $length_limit } { $encoding } बाइटपेक्षा मोठे आहे

journal.cli.describe.pipeline.windows.name.trailing.dot.or.space = नावाच्या शेवटी डॉट किंवा स्पेस आहे

journal.cli.describe.pipeline.windows.path.already.exists = फक्त नवीन तयार करण्याच्या क्रियेदरम्यान जागी ठेवण्याच्या पाथची वरची डिरेक्टरी '{ $component }' अस्तित्वात आली

journal.cli.describe.pipeline.windows.path.classify.install.source = इंस्टॉल स्रोताचे वर्गीकरण करणे: { $detail }

journal.cli.describe.pipeline.windows.path.component = जागी ठेवण्याचा पाथ कॉम्पोनंट पोर्टेबल नाही: { $detail }

journal.cli.describe.pipeline.windows.path.create.publication.path.ancestor = जागी ठेवण्याच्या पाथची वरची डिरेक्टरी तयार करणे: { $detail }

journal.cli.describe.pipeline.windows.path.dot.component = जागी ठेवण्याच्या पाथमध्ये '.' किंवा '..' आहे

journal.cli.describe.pipeline.windows.path.drive.relative = जागी ठेवण्याचा पाथ ड्राइव्ह-सापेक्ष आहे

journal.cli.describe.pipeline.windows.path.empty = जागी ठेवण्याचा पाथ रिकामा आहे

journal.cli.describe.pipeline.windows.path.identity.changed = ठेवलेल्या पातळी { $level } वर जागी ठेवण्याच्या पाथची ओळख बदलली

journal.cli.describe.pipeline.windows.path.identity.mismatch = तयार करणे आणि पुन्हा उघडणे यांमध्ये जागी ठेवण्याच्या पाथच्या वरच्या डिरेक्टरी '{ $component }' ची ओळख बदलली

journal.cli.describe.pipeline.windows.path.interior.nul = जागी ठेवण्याच्या पाथच्या आत { $nul } आहे

journal.cli.describe.pipeline.windows.path.missing = जागी ठेवण्याचा पाथ कॉम्पोनंट '{ $component }' अस्तित्वात नाही

journal.cli.describe.pipeline.windows.path.move.spelling.diverged = हलवतानाचे नाव आता शेवटच्या वरच्या डिरेक्टरीकडे निर्देश करत नाही

journal.cli.describe.pipeline.windows.path.not.directory = जागी ठेवण्याच्या पाथमधील वरचा कॉम्पोनंट '{ $component }' ही डिरेक्टरी नाही

journal.cli.describe.pipeline.windows.path.not.regular.file = जागी ठेवण्याच्या पाथचा शेवटचा कॉम्पोनंट '{ $component }' ही साधी फाइल नाही

journal.cli.describe.pipeline.windows.path.open.install.source = इंस्टॉल स्रोत उघडणे: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.ancestor = जागी ठेवण्याच्या पाथची वरची डिरेक्टरी उघडणे: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.anchor = जागी ठेवण्याच्या पाथचा अँकर उघडणे: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.move.spelling = जागी ठेवण्याच्या पाथचे हलवतानाचे नाव उघडणे: { $detail }

journal.cli.describe.pipeline.windows.path.path.too.long = जागी ठेवण्याचा पाथ विस्तारित-लांबी मर्यादेपेक्षा मोठा आहे

journal.cli.describe.pipeline.windows.path.query.install.path.attributes = इंस्टॉल पाथचे गुणधर्म तपासणे: { $detail }

journal.cli.describe.pipeline.windows.path.query.install.source.identity = इंस्टॉल स्रोताची ओळख तपासणे: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.attributes = जागी ठेवण्याच्या पाथचे गुणधर्म तपासणे: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.identity = जागी ठेवण्याच्या पाथची ओळख तपासणे: { $detail }

journal.cli.describe.pipeline.windows.path.reopen.publication.path.ancestor = जागी ठेवण्याच्या पाथची वरची डिरेक्टरी पुन्हा उघडणे: { $detail }

journal.cli.describe.pipeline.windows.path.reparse.point = जागी ठेवण्याच्या पाथची वरची डिरेक्टरी '{ $component }' हा रीपार्स पॉइंट आहे

journal.cli.describe.pipeline.windows.path.resolve.publication.path.current.directory = जागी ठेवण्याच्या पाथची सध्याची डिरेक्टरी शोधून काढणे: { $detail }

journal.cli.describe.pipeline.windows.path.revalidate.install.source.after.classification = वर्गीकरणानंतर इंस्टॉल स्रोताची पुन्हा पडताळणी करणे: { $detail }

journal.cli.describe.pipeline.windows.path.root.only = जागी ठेवण्याचा पाथ लक्ष्याशिवाय फक्त ड्राइव्ह रूट आहे

journal.cli.describe.pipeline.windows.path.rooted.without.drive = जागी ठेवण्याचा पाथ ड्राइव्हशिवाय रूटपासून सुरू होतो

journal.cli.describe.pipeline.windows.path.unc.or.device.prefix = जागी ठेवण्याच्या पाथमध्ये { $unc } किंवा डिव्हाइस उपसर्ग आहे

journal.cli.describe.pipeline.windows.path.unstable = जागी ठेवण्याच्या पाथला { $manager } व्हॉल्यूम { $guid } नाही: { $detail }

journal.cli.describe.pipeline.withdraw = स्क्रीन { $ocr } काढून टाकण्याची तयारी करता आली नाही: { $detail }

journal.cli.describe.settings.finite = { $setting } ही मर्यादित संख्या असणे आवश्यक आहे

journal.cli.describe.settings.importance = { $setting } हे { $ignore }, { $low }, { $normal } किंवा { $high } यांपैकी एक असणे आवश्यक आहे

journal.cli.describe.settings.object = { $setting } हा ऑब्जेक्ट असणे आवश्यक आहे

journal.cli.describe.settings.string = { $setting } ही स्ट्रिंग असणे आवश्यक आहे

journal.cli.describe.settings.strings = { $setting } हा स्ट्रिंगचा ॲरे असणे आवश्यक आहे

journal.cli.describe.settings.uint = { $setting } हा 32-बिट चिन्हरहित पूर्णांक असणे आवश्यक आहे

journal.cli.describe.stored.error.empty = { $category } साठी रिकामा Markdown प्रतिसाद

journal.cli.describe.stored.error.incomplete = काढून घेण्याचे काम पूर्ण झाले नाही

journal.cli.describe.stored.error.invalid = अवैध { $format } प्रतिसाद

journal.cli.describe.stored.error.invalid.category = { $category } साठी अवैध { $format } प्रतिसाद: { $error }

journal.cli.describe.stored.error.resize = काढून घेण्याच्या फ्रेमचा आकार बदलता आला नाही

journal.cli.describe.stored.error.schema = { $category } साठी स्कीमा प्रमाणीकरण अयशस्वी झाले

journal.cli.describe.stored.error.schema.detail = { $category } साठी स्कीमा प्रमाणीकरण अयशस्वी झाले: { $errors }

journal.cli.describe.stored.error.truncated = { $category } साठी अर्धवट कापलेला Markdown प्रतिसाद

journal.cli.describe.stored.note.bounded = [{ $mark }: काढून घेतलेले आउटपुट जर्नलमध्ये जाण्याआधी मर्यादित केले: खूप मोठी लांबी साफ करून कापली]

journal.cli.describe.stored.note.ocr = तुमच्या स्क्रीनवरून ओळखलेला मजकूर. यात ओळखण्याच्या त्रुटी असू शकतात. हे फक्त काय दिसत होते ते सांगते, तुम्ही काय वाचले, टाइप केले किंवा केले ते नाही. पासवर्ड आणि इतर गुप्त माहिती झाकण्याचा शक्य तितका प्रयत्न केला जातो; स्क्रीनच्या वर्णनातून तुम्ही जे वगळता ते या मजकुरातून काढून टाकले जात नाही.

journal.cli.describe.stored.ocr.heading = { $clock } · { $category }

journal.cli.describe.usage.argument.unknown = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: अज्ञात आर्ग्युमेंट: { $argument }

journal.cli.describe.usage.backfill.arguments = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: राहिलेल्या चेहऱ्यांवर काम करण्यासाठी { $arguments } आवश्यक आहे

journal.cli.describe.usage.backfill.budget = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: राहिलेल्या चेहऱ्यांवरील कामाची मर्यादा परवानगी असलेल्या श्रेणीच्या बाहेर आहे

journal.cli.describe.usage.backfill.desktop = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: राहिलेल्या चेहऱ्यांवर काम फक्त डेस्कटॉप जर्नलवर उपलब्ध आहे

journal.cli.describe.usage.describe.repeated = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $describe_flag } एकापेक्षा जास्त वेळा दिले आहे

journal.cli.describe.usage.file.extra = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: फक्त एकच व्हिडिओ पाथ देता येतो

journal.cli.describe.usage.file.required = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $file }

journal.cli.describe.usage.frames.repeated = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $frames_only_flag } एकापेक्षा जास्त वेळा दिले आहे

journal.cli.describe.usage.help = वापर: { $syntax }

journal.cli.describe.usage.help.extra = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $help_flag } इतर आर्ग्युमेंट स्वीकारत नाही

journal.cli.describe.usage.jobs.positive = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $jobs_flag } साठी धन पूर्णांक आवश्यक आहे

journal.cli.describe.usage.jobs.repeated = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $jobs_flag } एकापेक्षा जास्त वेळा दिले आहे

journal.cli.describe.usage.journal.path = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $journal_flag } साठी पाथ आवश्यक आहे

journal.cli.describe.usage.journal.repeated = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $journal_flag } एकापेक्षा जास्त वेळा दिले आहे

journal.cli.describe.usage.mode.required = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $frames_only_flag } किंवा { $describe_flag } यांपैकी नेमके एक आवश्यक आहे

journal.cli.describe.usage.redo.mode = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $redo_flag } साठी { $describe_flag } आवश्यक आहे

journal.cli.describe.usage.redo.repeated = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $redo_flag } एकापेक्षा जास्त वेळा दिले आहे

journal.cli.describe.usage.registry.extra = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $category_registry_flag } इतर आर्ग्युमेंट स्वीकारत नाही

journal.cli.describe.usage.version.extra = वापर: { $syntax }{ $line_break }{ $command }: त्रुटी: { $version_flag } इतर आर्ग्युमेंट स्वीकारत नाही

journal.cli.host.arguments.invalid = { $command }: त्रुटी: अवैध आर्ग्युमेंट

journal.cli.host.backfill.facet.ids.help = वापर: { $syntax }{ $line_break }{ $line_break }सर्व पैलू घोषणांमधील गहाळ { $term } आयडेंटिफायर भरून पूर्ण करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_4 }भरलेले पैलू ID डिस्कवर लिहा (डीफॉल्ट सराव चाचणी आहे){ $line_break }

journal.cli.host.backfill.facet.ids.solstone.journal.backfill.facet.ids.error = { $command_solstone_journal_backfill_facet_ids }: त्रुटी: { $error }

journal.cli.host.backfill.facet.ids.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.backfill.facets.applied = { $scanned_quantity ->
    [one] { $backfilled_quantity ->
        [one] { $scanned } पैलू तपासला; { $backfilled } पैलूसाठी ID भरला.
       *[other] { $scanned } पैलू तपासला; { $backfilled } पैलूंसाठी ID भरले.
    }
   *[other] { $backfilled_quantity ->
        [one] { $scanned } पैलू तपासले; { $backfilled } पैलूसाठी ID भरला.
       *[other] { $scanned } पैलू तपासले; { $backfilled } पैलूंसाठी ID भरले.
    }
}

journal.cli.host.backfill.facets.dry = { $scanned_quantity ->
    [one] { $backfilled_quantity ->
        [one] सराव चाचणी: { $scanned } पैलू तपासला; { $backfilled } पैलूला ID आवश्यक आहे (लागू करण्यासाठी { $literal_commit } द्या).
       *[other] सराव चाचणी: { $scanned } पैलू तपासला; { $backfilled } पैलूंना ID आवश्यक आहेत (लागू करण्यासाठी { $literal_commit } द्या).
    }
   *[other] { $backfilled_quantity ->
        [one] सराव चाचणी: { $scanned } पैलू तपासले; { $backfilled } पैलूला ID आवश्यक आहे (लागू करण्यासाठी { $literal_commit } द्या).
       *[other] सराव चाचणी: { $scanned } पैलू तपासले; { $backfilled } पैलूंना ID आवश्यक आहेत (लागू करण्यासाठी { $literal_commit } द्या).
    }
}

journal.cli.host.check.help = वापर: { $syntax }{ $line_break }{ $line_break }बंडल केलेल्या लोकल जर्नल मॉडेलसाठी तयारीचा निष्कर्ष.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }एजंटांसाठी तयारीचा निष्कर्ष { $term } स्वरूपात द्या{ $line_break }

journal.cli.host.check.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.config.admit.rewrite.identity.admission = solstone journal config: ओळख स्वीकारण्याच्या तपासणीत नकार: { $error }

journal.cli.host.config.admit.rewrite.identity.owner = solstone journal config: तुमची होम डिरेक्टरी वापरता आली नाही: { $error }

journal.cli.host.config.admit.rewrite.identity.root = solstone journal config: ओळख रूट नाकारले: { $error }

journal.cli.host.config.admit.rewrite.path = solstone journal config: जर्नल पाथ नाकारला: { $error }

journal.cli.host.config.corrupt.settings.file.at.path.couldn = { $path } येथील तुमच्या सेटिंग्जची फाइल वाचता आली नाही. तुमच्या सेटिंग्जमध्ये कोणताही बदल केलेला नाही. फाइल दुरुस्त करा किंवा बॅकअपमधून { $literal_1 } रिस्टोअर करा, मग पुन्हा प्रयत्न करा.

journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem = solstone journal config: नाकारले: दुसऱ्या फाइलसिस्टमवर हलवता येत नाही (फाइलसिस्टम ID { $source_device } आणि { $target_device }); '{ $literal_1 }' ने तुमचे जर्नल थांबवा, जर्नल फोल्डर नवीन पाथवर कॉपी करा, { $literal_3 } वापरा, आणि नंतर '{ $literal_2 }' ने ते पुन्हा सुरू करा

journal.cli.host.config.decide.move.requires.not.active.target = solstone journal config: नाकारले: { $literal_3 } साठी निष्क्रिय लक्ष्य आवश्यक आहे; सध्याची स्थिती { $current_state } आहे आणि लक्ष्य { $target_state } आहे; वैध फ्लॅग: { $literal_1 }, { $literal_2 }

journal.cli.host.config.execute.already.set.path = solstone journal config: जर्नल आधीच { $path } वर सेट आहे

journal.cli.host.config.execute.before.mutation = solstone journal config: बदलाआधीच नाकारले: { $error }

journal.cli.host.config.execute.warning.force.bypasses.confirmation.and = solstone journal config: चेतावणी: { $literal_1 } पुष्टी आणि लक्ष्य सक्रिय आहे का याची तपासणी वगळते

journal.cli.host.config.existing.target.move.target.already.exists.path = solstone journal config: नाकारले: हलवण्याचे लक्ष्य आधीच अस्तित्वात आहे: { $path }

journal.cli.host.config.help = वापर: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_10 }कॉन्फिगर केलेला जर्नल पाथ आणि स्रोत दाखवा{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_2 }या इंस्टॉलेशनने वापरलेला जर्नल पाथ बदला{ $line_break }

journal.cli.host.config.identity.root.from.current.executable = solstone journal config: { $error }

journal.cli.host.config.journal.path.contains.shell.active.character = solstone journal config: नाकारले: जर्नलच्या पाथमध्ये शेल-ॲक्टिव्ह कॅरेक्टर आहे: { $path }

journal.cli.host.config.journal.path.source.tree.fallback.path = solstone journal config: नाकारले: { $path } हा सोर्स-ट्री फॉलबॅक पाथ आहे, पण हा Git चेकआउट नाही

journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at = मूळ जर्नल फोल्डरवर सर्व्हिस पुन्हा सुरू करता आली नाही

journal.cli.host.config.missing.current.move.source.does.not.exist = solstone journal config: नाकारले: हलवण्याचा स्रोत अस्तित्वात नाही: { $path }

journal.cli.host.config.missing.parent.move.target.parent.does.not = solstone journal config: नाकारले: हलवण्याच्या लक्ष्याची वरची डिरेक्टरी अस्तित्वात नाही: { $directory }

journal.cli.host.config.overlap = solstone journal config: नाकारले: { $target } हे सध्याच्या जर्नल फोल्डर { $current } शी ओव्हरलॅप होते

journal.cli.host.config.plan.action.action = कृती:  { $action }

journal.cli.host.config.plan.current.left.intact.re.adopt = सध्याचे जर्नल जसेच्या तसे ठेवले आहे. ते नंतर पुन्हा जोडण्यासाठी: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.plan.current.path.state = सध्याचे: { $path } ({ $state })

journal.cli.host.config.plan.dry.run.yes.nothing.will = सराव चाचणी: होय; काहीही बदलले जाणार नाही

journal.cli.host.config.plan.filesystem.different.devices = फाइलसिस्टम: वेगवेगळी डिव्हाइस

journal.cli.host.config.plan.filesystem.same.device = फाइलसिस्टम: तेच डिव्हाइस

journal.cli.host.config.plan.move = हलवा

journal.cli.host.config.plan.plan.summary = { $literal_1 } - योजनेचा सारांश

journal.cli.host.config.plan.proceed = पुढे जा

journal.cli.host.config.plan.re.run.with.yes.proceed = पुढे जाण्यासाठी { $literal_1 } देऊन पुन्हा चालवा

journal.cli.host.config.plan.switch = बदला

journal.cli.host.config.plan.target.path.state = लक्ष्य:  { $path } ({ $state })

journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or = सेव्ह केलेले जर्नलचे स्थान ओळखले गेले नाही किंवा वाचता आले नाही; सेटिंग्जमध्ये कोणताही बदल केलेला नाही

journal.cli.host.config.preflight.coordinates.settings.could.not.be.read = तुमच्या सेटिंग्ज वाचता आल्या नाहीत; सेटिंग्जमध्ये कोणताही बदल केलेला नाही: { $error }

journal.cli.host.config.prepare.folder.relocation.requires.managed.posix = जर्नल फोल्डर हलवण्यासाठी व्यवस्थापित { $literal_1 } इंस्टॉलेशन आवश्यक आहे

journal.cli.host.config.read.wrapper.targets.cannot.read.path.e = solstone journal config: नाकारले: { $path } वाचता येत नाही: { $e }

journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command = ही कमांड प्रतीक्षा करत असताना जर्नलचे स्थान बदलले; फोल्डर बदलण्याचा पुन्हा प्रयत्न करा

journal.cli.host.config.refusal.current.current.state.and.target = solstone journal config: नाकारले: सध्याची स्थिती { $current_state } आहे आणि लक्ष्य { $target_state } आहे; वैध फ्लॅग: { $flags }

journal.cli.host.config.rewrite.preflighted.with.path.not.utf8 = जर्नल पाथ { $literal_1 } नाही

journal.cli.host.config.run.move.could.not.stop.service.before = solstone journal config: हलवण्याआधी सर्व्हिस थांबवता आली नाही ({ $error })

journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move = solstone journal config: हलवण्याआधी सर्व्हिस थांबवता आली नाही

journal.cli.host.config.run.move.move.failed.e = solstone journal config: हलवणे अयशस्वी: { $e }

journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted = जर्नल हलवले; रॅपर अपडेट केला; सर्व्हिस रीस्टार्ट केली.

journal.cli.host.config.run.move.remains.at.target.could.not = जर्नल अजूनही { $target } वर आहे; नवीन स्थान सेव्ह करणे पूर्ण करता आले नाही: { $e }; पुन्हा प्रयत्न करा: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.remains.at.target.retry.path = जर्नल अजूनही { $target } वर आहे; पुन्हा प्रयत्न करा: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.service.installed.but.not.running = सर्व्हिस इंस्टॉल केलेली आहे पण सुरू नाही; जर्नल हलवले; रॅपर अपडेट केला.

journal.cli.host.config.run.move.service.not.installed.moved.wrapper = सर्व्हिस इंस्टॉल केलेली नाही; जर्नल हलवले; रॅपर अपडेट केला.

journal.cli.host.config.run.move.wrapper.updated.target.but.service = रॅपर { $target } वर अपडेट केला पण सर्व्हिस सुरू करता आली नाही; स्वतः रीस्टार्ट करा

journal.cli.host.config.run.switch.cannot.create.path.e = solstone journal config: नाकारले: { $path } तयार करता येत नाही: { $e }

journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers = solstone journal config: नाकारले: व्यवस्थापित रॅपर तपासता येत नाहीत: { $error }

journal.cli.host.config.run.switch.cannot.lock.managed.wrappers = solstone journal config: नाकारले: व्यवस्थापित रॅपर लॉक करता येत नाहीत: { $error }

journal.cli.host.config.run.switch.could.not.finish.saving.new = नवीन जर्नल स्थान सेव्ह करणे पूर्ण करता आले नाही: { $message }; पुन्हा प्रयत्न करा: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes = नवीन जर्नल स्थान सेव्ह करणे पूर्ण करता आले नाही: { $e }; पुन्हा प्रयत्न करा: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.stop.service.before = जर्नल फोल्डर बदलण्याआधी सर्व्हिस थांबवता आली नाही

journal.cli.host.config.run.switch.now.at.target.could.not = तुमचे जर्नल आता { $target } वर आहे; त्याची सर्व्हिस अपडेट करता आली नाही: { $error }; पुन्हा प्रयत्न करा: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.service.installed.but.not.running = सर्व्हिस इंस्टॉल केलेली आहे पण सुरू नाही; रॅपर अपडेट केला.

journal.cli.host.config.run.switch.service.not.installed.wrapper.updated = सर्व्हिस इंस्टॉल केलेली नाही; रॅपर अपडेट केला.

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service = solstone journal config: रॅपर { $target } साठी पुन्हा लिहिला, पण जर्नल सर्व्हिस रीस्टार्ट करता आली नाही ({ $error }); स्वतः रीस्टार्ट करा

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually = solstone journal config: रॅपर { $target } साठी पुन्हा लिहिला, पण '{ $literal_1 }' { $code } कोडसह बाहेर पडले; तपासा आणि स्वतः रीस्टार्ट करा

journal.cli.host.config.run.switch.wrapper.updated.service.restarted = रॅपर अपडेट केला; सर्व्हिस रीस्टार्ट केली.

journal.cli.host.config.run.unsupported.folder.service.action = सपोर्ट नसलेली जर्नल-फोल्डर सर्व्हिस कृती

journal.cli.host.config.service.summary.service.installed.and.running.will = सर्व्हिस: इंस्टॉल केलेली आणि सुरू आहे; थांबवेल, हलवेल, रॅपर पुन्हा लिहील आणि रीस्टार्ट करेल

journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart = सर्व्हिस: इंस्टॉल केलेली आणि सुरू आहे; रॅपर पुन्हा लिहील आणि रीस्टार्ट करेल

journal.cli.host.config.service.summary.service.installed.but.not.running = सर्व्हिस: इंस्टॉल केलेली आहे पण सुरू नाही; हलवेल आणि रॅपर पुन्हा लिहील

journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper = सर्व्हिस: इंस्टॉल केलेली आहे पण सुरू नाही; रॅपर पुन्हा लिहील

journal.cli.host.config.service.summary.service.not.installed.will.move = सर्व्हिस: इंस्टॉल केलेली नाही; हलवेल आणि रॅपर पुन्हा लिहील

journal.cli.host.config.service.summary.service.not.installed.will.rewrite = सर्व्हिस: इंस्टॉल केलेली नाही; रॅपर पुन्हा लिहील

journal.cli.host.config.show.next.next = पुढील: { $next }

journal.cli.host.config.show.source.built.in.default = मूळ डीफॉल्ट ({ $literal_1 })

journal.cli.host.config.show.source.source.tree.fallback = सोर्स-ट्री फॉलबॅक

journal.cli.host.config.show.source.user.toml = युजर कॉन्फिगरेशन ({ $literal_1 })

journal.cli.host.config.state.active = सक्रिय

journal.cli.host.config.state.not.active = सक्रिय नाही

journal.cli.host.config.usage = वापर: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }

journal.cli.host.config.wrapper.next.move.path.aside.then.run = { $path } बाजूला ठेवा, मग '{ $literal_1 }' चालवा

journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run = solstone journal config: नाकारले: { $wrapper } हा व्यवस्थापित रॅपर नाही (रॅपर आधी इंस्टॉल करण्यासाठी '{ $literal_1 }' चालवा)

journal.cli.host.contract.build.bundle.browser.schema.bytes.diverged.from = इंटरफेस करार: ब्राउझर स्कीमाचे बाइट { $literal_1 } पेक्षा वेगळे आहेत

journal.cli.host.contract.build.bundle.cannot.read.browser.schema.path = इंटरफेस करार: ब्राउझर स्कीमा { $path } वाचता येत नाही: { $error }

journal.cli.host.contract.build.bundle.invalid.json.schema.path = इंटरफेस करार: अवैध { $literal_1 } स्कीमा { $path }: { $error }

journal.cli.host.contract.build.bundle.missing.required.schema.sources.sources = इंटरफेस करार: आवश्यक स्कीमा स्रोत नाहीत: { $sources }

journal.cli.host.contract.build.bundle.path.duplicate.format.id.format = इंटरफेस करार: { $path }: डुप्लिकेट जर्नल करार स्वरूप ID '{ $format_id }'

journal.cli.host.contract.build.bundle.path.format.id.must.be = इंटरफेस करार: { $path }: { $literal_1 } स्ट्रिंग असणे आवश्यक आहे

journal.cli.host.contract.build.bundle.schema.must.be.json.object = इंटरफेस करार: स्कीमा { $literal_1 } ऑब्जेक्ट असणे आवश्यक आहे: { $path }

journal.cli.host.contract.build.help = वापर: { $syntax }{ $line_break }{ $line_break }जर्नल इंटरफेस करार बंडल तयार करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_15 }काहीही न लिहिता बंडल अद्ययावत आहे का ते तपासा.{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }करार चेकआउट किंवा इंस्टॉल केलेल्या पॅकेजचे रूट.{ $line_break }

journal.cli.host.contract.build.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.contract.check.help = वापर: { $syntax }{ $line_break }{ $line_break }बंडल आणि जर्नल फाइल त्यांच्या स्कीमानुसार तपासा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }पडताळणीसाठी अतिरिक्त जर्नल रूट (पुन्हा देता येते).{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }करार चेकआउट किंवा इंस्टॉल केलेल्या पॅकेजचे रूट.{ $line_break }

journal.cli.host.contract.check.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.contract.classify.breaking.changes.bundle.malformed = solstone journal इंटरफेस करार बंडल चुकीच्या स्वरूपात आहे

journal.cli.host.contract.classify.breaking.changes.format.removed.format = { $format }: काढून टाकलेले स्वरूप

journal.cli.host.contract.classify.breaking.changes.format.removed.key.field.field = { $format }: काढून टाकलेले मुख्य फील्ड '{ $field }'

journal.cli.host.contract.classify.breaking.changes.format.removed.producer.path.path = { $format }: काढून टाकलेला निर्माता पाथ '{ $path }'

journal.cli.host.contract.discover.schema.sources.path.missing.meta = इंटरफेस करार: { $path }: { $contract_meta } नाही

journal.cli.host.contract.fixture.journal.fixture.missing.path = इंटरफेस करार: चाचणी जर्नल नाही: { $path }

journal.cli.host.contract.format.errors.invalid.json.schema = अवैध { $literal_1 } स्कीमा: { $error }

journal.cli.host.contract.from.root.package.tree.not.found.path = इंटरफेस करार: solstone पॅकेज ट्री सापडले नाही: { $path }

journal.cli.host.contract.help = वापर: { $syntax }{ $line_break }{ $line_break }जर्नल इंटरफेस करार बंडल तयार करा आणि पडताळा.{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_15 }करार बंडल तयार करा.{ $line_break }{ $spaces_4 }{ $subcommand_8 }{ $spaces_15 }बंडल आणि जर्नल फाइल तपासा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.contract.load.json.invalid.json.in.path = इंटरफेस करार: { $path } मध्ये अवैध { $literal_1 }: { $error }

journal.cli.host.contract.metadata.path.allowed.producers.must.be = इंटरफेस करार: { $path }: { $literal_1 } सूची असणे आवश्यक आहे

journal.cli.host.contract.metadata.path.key.fields.must.be = इंटरफेस करार: { $path }: { $literal_1 } सूची असणे आवश्यक आहे

journal.cli.host.contract.metadata.path.missing.metadata.key = इंटरफेस करार: { $path }: करार मेटाडेटा नाही: { $key }

journal.cli.host.contract.resolve.could.not.inspect.current.executable = इंटरफेस करार: सध्याची एक्झिक्युटेबल फाइल तपासता आली नाही: { $error }

journal.cli.host.contract.resolve.from.executable.could.not.locate.installed.package = इंटरफेस करार: { $path } वरून इंस्टॉल केलेले solstone पॅकेज किंवा Git चेकआउट सापडले नाही

journal.cli.host.contract.run.build.cannot.create.bundle.directory = इंटरफेस करार: बंडल डिरेक्टरी तयार करता येत नाही: { $error }

journal.cli.host.contract.run.build.cannot.write.path = इंटरफेस करार: { $path } लिहिता येत नाही: { $error }

journal.cli.host.contract.run.build.path.stale.run.build = { $path } जुने झाले आहे; `{ $literal_1 }` चालवा

journal.cli.host.contract.run.build.wrote.path = { $path } लिहिले

journal.cli.host.contract.run.check.bundle.artifact.missing.path = इंटरफेस करार: बंडल फाइल नाही: { $path }

journal.cli.host.contract.run.check.no.covered.files.found.under = इंटरफेस करार: { $path } अंतर्गत कराराखालील कोणत्याही फाइल सापडल्या नाहीत

journal.cli.host.contract.run.check.tree.not.found.path.expected = इंटरफेस करार: जर्नल ट्री सापडले नाही: { $path } ({ $expected } अपेक्षित होते)

journal.cli.host.contract.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.contract.validate.contract.file.unsupported.file.kind.kind = सपोर्ट नसलेला करार फाइल प्रकार: { $kind }

journal.cli.host.contract.validate.headered.jsonl.headered.jsonl.requires.header.line = { $literal_1 } साठी हेडर ओळ आवश्यक आहे

journal.cli.host.contract.validate.headered.jsonl.invalid.utf8 = अवैध { $literal_1 }: { $error }

journal.cli.host.contract.validate.headered.jsonl.line.must.be.json.object = ओळ हा { $literal_1 } ऑब्जेक्ट असणे आवश्यक आहे

journal.cli.host.contract.validate.headered.jsonl.missing.schema.definition = स्कीमा व्याख्या नाही

journal.cli.host.contract.validate.json.invalid.json = अवैध { $literal_1 }: { $error }

journal.cli.host.contract.validated = { $quantity ->
    [one] { $root } अंतर्गत कराराखालील { $display_count } फाइल पडताळली
   *[other] { $root } अंतर्गत कराराखालील { $display_count } फाइल पडताळल्या
}

journal.cli.host.contract.walk.four.levels.cannot.read.entry = इंटरफेस करार: जर्नल नोंद वाचता येत नाही: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.path = इंटरफेस करार: { $path } वाचता येत नाही: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.schema.entry = इंटरफेस करार: स्कीमा नोंद वाचता येत नाही: { $error }

journal.cli.host.convey.help = वापर: { $syntax }{ $line_break }{ $line_break }{ $term } वेब इंटरफेस{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }सेवा देण्यासाठी पोर्ट{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_2 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_4 }डीबग लॉगिंग चालू करा{ $line_break }

journal.cli.host.convey.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.cortex.help = वापर: { $syntax }{ $line_break }{ $line_break }{ $term } { $term_4 } प्रोसेसिंग मॉड्यूल मॅनेजर{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_2 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_4 }डीबग लॉगिंग चालू करा{ $line_break }

journal.cli.host.cortex.service.cortex.service.failed = cortex सर्व्हिस अयशस्वी: { $error }

journal.cli.host.cortex.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.down.help = वापर: { $syntax }{ $line_break }{ $line_break }जर्नल सर्व्हिस थांबवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.experiences.list.facet.failed = { $facet } पैलूसाठी अनुभवांची सूची मिळवता आली नाही: { $error }

journal.cli.host.experiences.list.facets.failed = पैलूंची सूची मिळवता आली नाही: { $error }

journal.cli.host.experiences.list.failed = अनुभवांची सूची मिळवता आली नाही: { $error }

journal.cli.host.facet.candidates.help = वापर: { $syntax }{ $line_break }{ $line_break }पुन्हा पुन्हा आढळणारे सुचवलेले पैलू सूचीत ठेवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }डीबग लॉगिंग चालू करा{ $line_break }

journal.cli.host.facet.candidates.recorded = { $quantity ->
    [one] { $display_count } सुचवलेला पैलू सूचीत ठेवला/अपडेट केला.
   *[other] { $display_count } सुचवलेले पैलू सूचीत ठेवले/अपडेट केले.
}

journal.cli.host.facet.candidates.run.facet.candidates = solstone journal facet-candidates: त्रुटी: { $error }

journal.cli.host.facet.candidates.run.facet.candidates.root.path.not = solstone journal facet-candidates: त्रुटी: जर्नलचे रूट { $path } ही डिरेक्टरी नाही

journal.cli.host.facet.candidates.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.grab.help = वापर: { $syntax }{ $line_break }{ $line_break }आढळलेल्या स्क्रीन फ्रेममधून जा आणि हवे असल्यास फ्रेमच्या इमेज लिहा.{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_11 }पाथ टोकन: { $path_tokens }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_6 }निवडलेली फ्रेम इमेज येथे लिहा ({ $extension }, { $extension_12 }, { $extension_13 } किंवा{ $line_break }{ $spaces_17 }{ $extension_15 }).{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_8 }आधीपासून असलेल्या आउटपुट पाथवरील फाइल बदला.{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_9 }टेबल किंवा साध्या आउटपुटऐवजी { $term } द्या.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_2 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_4 }डीबग लॉगिंग चालू करा{ $line_break }

journal.cli.host.grab.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.health.callosum.clients = { $quantity ->
    [one] Callosum: { $clients } क्लायंट
   *[other] Callosum: { $clients } क्लायंट
}

journal.cli.host.health.ced.ready = ced.cpp आवाज-टॅग इंजिन आणि मॉडेल तयार आहेत

journal.cli.host.health.ced.unsupported = ced इंस्टॉल: सपोर्ट नसलेला प्लॅटफॉर्म { $os }/{ $arch }; ced आवाज-टॅग फाइल वगळत आहे

journal.cli.host.health.crash.attempts = { $quantity ->
    [one] { $space_2 }{ $name } पुन्हा सुरू करण्याचा { $attempts } प्रयत्न
   *[other] { $space_2 }{ $name } पुन्हा सुरू करण्याचे { $attempts } प्रयत्न
}

journal.cli.host.health.crash.reason = { $quantity ->
    [one] { $space_2 }{ $name } पुन्हा सुरू करण्याचा { $attempts } प्रयत्न{ $space_2 }{ $reason }
   *[other] { $space_2 }{ $name } पुन्हा सुरू करण्याचे { $attempts } प्रयत्न{ $space_2 }{ $reason }
}

journal.cli.host.health.crashed = { $line_break }क्रॅश झालेले:{ $line_break }

journal.cli.host.health.heartbeat.ok = नियमित सिग्नल: ठीक आहे{ $line_break }

journal.cli.host.health.heartbeat.stale = { $line_break }नियमित सिग्नल: जुने झाले ({ $stale })

journal.cli.host.health.held = { $space_2 }रोखून ठेवले { $partition } { $reason }

journal.cli.host.health.help = वापर: { $syntax }{ $line_break }{ $line_break }ठेवलेली सुपरवायझर सर्व्हिसची स्थिती दाखवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }डीबग आउटपुट चालू करा{ $line_break }

journal.cli.host.health.logs.help = वापर: { $syntax }{ $line_break }{ $line_break }कामकाजाचे सर्व्हिस लॉग पहा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_18 }दाखवायच्या ओळींची संख्या (डीफॉल्ट: 5){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_20 }नवीन लॉग ओळींसोबत राहा{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }{ $argument } पासूनच्या किंवा नंतरच्या ओळी दाखवा{ $line_break }{ $spaces_2 }{ $option_13 }{ $spaces_8 }एका सर्व्हिसच्या ओळी दाखवा{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $argument_16 } शी जुळणाऱ्या ओळी दाखवा{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }डीबग आउटपुट चालू करा{ $line_break }

journal.cli.host.health.logs.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.health.media.absent = मीडिया प्रोसेसर: माहिती देत नाही

journal.cli.host.health.media.depth.stale = मीडिया प्रोसेसर: { $depth } बाकी (जुने झाले, बीकनपासून { $seconds } से)

journal.cli.host.health.media.idle = मीडिया प्रोसेसर: प्रतीक्षेत

journal.cli.host.health.media.pending = मीडिया प्रोसेसर: { $depth } बाकी

journal.cli.host.health.media.stale = मीडिया प्रोसेसर: जुने झाले (बीकनपासून { $seconds } से)

journal.cli.host.health.not.running = कनेक्ट करता आले नाही: तुमचे जर्नल सुरू नाही{ $line_break }

journal.cli.host.health.queue = { $space_2 }रांगेत { $name } { $count }

journal.cli.host.health.queue.hold = { $space_2 }रांग थांबवली { $reason } { $details }

journal.cli.host.health.rfdetr.assets = RF-DETR फाइल उपलब्ध नसल्यामुळे वस्तू ओळखीचा काही भाग नीट चालत नाही. स्क्रीनची वर्णने सुरू राहतील. RF-DETR फाइल तपासण्यासाठी किंवा दुरुस्त करण्यासाठी `{ $command }` वापरा.

journal.cli.host.health.rfdetr.package = वस्तू ओळख उपलब्ध नाही. तुमचे जर्नल दुरुस्त करा किंवा पुन्हा इंस्टॉल करा.

journal.cli.host.health.rfdetr.ready = rf-detr.cpp वस्तू-ओळख इंजिन आणि मॉडेल तयार आहेत

journal.cli.host.health.rfdetr.unsupported = rf-detr इंस्टॉल: सपोर्ट नसलेला प्लॅटफॉर्म { $os }/{ $arch }; rf-detr वस्तू-ओळख फाइल वगळत आहे

journal.cli.host.health.runtime = कनेक्ट करता आले नाही: स्थिती रनटाइम उपलब्ध नाही: { $message }{ $line_break }

journal.cli.host.health.service.days = { $space_2 }{ $name } pid { $pid }{ $space_2 }सुरू असल्याचा काळ { $days } दि

journal.cli.host.health.service.days.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }सुरू असल्याचा काळ { $days } दि { $hours } ता

journal.cli.host.health.service.days.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }सुरू असल्याचा काळ { $days } दि { $hours } ता { $minutes } मि

journal.cli.host.health.service.days.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }सुरू असल्याचा काळ { $days } दि { $minutes } मि

journal.cli.host.health.service.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }सुरू असल्याचा काळ { $hours } ता

journal.cli.host.health.service.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }सुरू असल्याचा काळ { $hours } ता { $minutes } मि

journal.cli.host.health.service.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }सुरू असल्याचा काळ { $minutes } मि

journal.cli.host.health.service.seconds = { $space_2 }{ $name } pid { $pid }{ $space_2 }सुरू असल्याचा काळ { $seconds } से

journal.cli.host.health.services = सर्व्हिस:{ $line_break }

journal.cli.host.health.socket.encoding = कनेक्ट करता आले नाही: callosum सॉकेट पाथ वैध UTF-8 नाही{ $line_break }

journal.cli.host.health.socket.inspect = कनेक्ट करता आले नाही: callosum सॉकेट तपासता येत नाही: { $reason }{ $line_break }

journal.cli.host.health.socket.missing = कनेक्ट करता आले नाही: { $path } येथे callosum सॉकेट सापडले नाही{ $line_break }

journal.cli.host.health.socket.type = पाथ हा Unix सॉकेट नाही

journal.cli.host.health.status.error = कनेक्ट करता आले नाही: सुपरवायझर स्थिती त्रुटी: { $service }: { $reason }{ $line_break }

journal.cli.host.health.status.invalid = कनेक्ट करता आले नाही: सुपरवायझरने { $path } येथे अवैध स्थिती पेलोड पाठवला

journal.cli.host.health.task.running = { $space_2 }{ $name } { $duration } से

journal.cli.host.health.task.slow = { $space_2 }{ $name } { $duration } से{ $space_2 }धीमे (मर्यादा { $limit } से)

journal.cli.host.health.task.stuck = { $space_2 }{ $name } { $duration } से{ $space_2 }अडकले (मर्यादा { $limit } से)

journal.cli.host.health.tasks = टास्क:{ $line_break }

journal.cli.host.health.tasks.empty = टास्क: एकही नाही{ $line_break }

journal.cli.host.health.timeout = सुपरवायझर स्थितीच्या प्रतीक्षेची वेळ संपली (10 से){ $line_break }

journal.cli.host.health.timeout.malformed.frames = { $quantity ->
    [one] सुपरवायझर स्थितीच्या प्रतीक्षेची वेळ संपली (10 से; चुकीच्या स्वरूपातील { $count } फ्रेम सोडून दिली){ $line_break }
   *[other] सुपरवायझर स्थितीच्या प्रतीक्षेची वेळ संपली (10 से; चुकीच्या स्वरूपातील { $count } फ्रेम सोडून दिल्या){ $line_break }
}

journal.cli.host.health.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.heartbeat.error = { $command }: { $detail }

journal.cli.host.heartbeat.help = वापर: { $syntax }{ $line_break }{ $line_break }स्थिती दुरुस्तीची निश्चित स्वरूपाची फेरी चालवा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_5 }अलीकडील वेळेचा विचार न करता पूर्ण तपासणी चालवा{ $line_break }

journal.cli.host.heartbeat.oplog = नियमित सिग्नलचा कामकाजाचा लॉग तयार करता आला नाही: { $detail }

journal.cli.host.heartbeat.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.hosted.service.hosted.service.admission.refused = hosted { $service } सर्व्हिस स्वीकारण्याच्या तपासणीत नकार: { $error }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.day = इंपोर्ट दिवसाची सूचना दाखवता आली नाही: { $error }{ $line_break }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.size = इंपोर्ट आकार दाखवता आला नाही: { $error }{ $line_break }

journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt = parakeet फाइल: { $literal_2 } वरून { $model } { $literal_4 } मॉडेल ({ $literal_3 }) डाउनलोड करत आहे. { $literal_1 } पहा.

journal.cli.host.install.models.help.v2 = वापर: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }{ $line_break }{ $term } चे बंडल केलेले { $argument } मॉडेल इंस्टॉल करा आणि पडताळा (लोकल { $argument_8 } आणि बंडल केलेल्या{ $line_break }{ $term_9 }{ $path } फाइल). डीफॉल्ट कृती लोकल { $argument_8 } फाइल तपासते आणि नसल्यास{ $line_break }डाउनलोड करते; { $flag } पुन्हा डाउनलोड करते; { $flag_12 } फक्त पडताळते आणि कोणतीही समस्या आल्यास{ $line_break }शून्य नसलेल्या कोडसह बाहेर पडते.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_15 }डाउनलोड न करता बंडल केलेल्या फाइल आणि लोकल { $argument_8 } फाइल{ $line_break }{ $spaces_24 }पडताळा.{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_15 }तयारीकडे दुर्लक्ष करा आणि लोकल { $argument_8 } फाइल पुन्हा आणा आणि{ $line_break }{ $spaces_24 }पडताळा.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_7 }फक्त जर्नल तयार होण्यासाठी आवश्यक असलेली बंडल केलेली मॉडेल इंस्टॉल करा{ $line_break }{ $spaces_24 }किंवा पडताळा; ऐच्छिक प्रदाते आणू नका.{ $line_break }{ $spaces_2 }{ $flag_23 } { $choices }{ $line_break }{ $spaces_24 }इंस्टॉल किंवा पडताळणी करण्यासाठी जर्नल प्रकार. { $literal } हे { $literal_27 }{ $path_28 } वर{ $line_break }{ $spaces_24 }{ $argument_26 } वापरते, आणि नंतर आपोआप शोधते ({ $literal }).{ $line_break }

journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform = { $literal_1 } इंस्टॉल: सपोर्ट नसलेला प्लॅटफॉर्म { $os }/{ $arch }; { $literal_1 } वस्तू-ओळख फाइल वगळत आहे

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent = parakeet मॉडेल { $model_name }: { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying = parakeet मॉडेल { $model_name }: डाउनलोड पडताळत आहे

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting = parakeet सेटअप: डाउनलोड सुरू होत आहे

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files = parakeet सेटअप: आवश्यक फाइल डाउनलोड करत आहे { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model = parakeet स्पीच मॉडेल तयार करत आहे: { $model_name }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model = { $literal_1 } तपासणी अयशस्वी: { $path } येथे मॉडेल नाही

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name = { $literal_1 } तपासणी अयशस्वी: { $path } येथे { $name } नाही

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name.not.executable.at.path = { $literal_1 } तपासणी अयशस्वी: { $path } येथे { $name } एक्झिक्युटेबल नाही

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.record = { $literal_1 } तपासणी अयशस्वी: { $path } येथील स्पीच मॉडेलची इंस्टॉलेशनची नोंद नाही, वाचता येत नाही किंवा फाइलशी जुळत नाही. ती दुरुस्त करण्यासाठी `{ $install_command }` चालवा.

journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing = parakeet मॉडेल पाथ नाही

journal.cli.host.install.models.parakeet.ready.parakeet.path.missing = parakeet पाथ नाही

journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os = parakeet इंस्टॉल: सपोर्ट नसलेला प्लॅटफॉर्म { $os }/{ $arch }; सपोर्ट असलेले: { $literal_1 }, { $literal_2 }

journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside = parakeet: windows वर स्पीच रेकग्निशन journal ॲपसोबतच येते, त्यामुळे काहीही डाउनलोड करावे लागत नाही

journal.cli.host.install.models.ready.line.model.ready.path = मॉडेल तयार: { $path }

journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu = अवैध { $literal_1 }={ $literal_2 }; { $os }/{ $arch } वर { $literal_3 } वापरा

journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu = अवैध { $literal_1 }='{ $value }'; { $literal_3 } किंवा { $literal_2 } वापरा

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on = { $os } वर { $literal_1 } प्रकाराला सपोर्ट नाही

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch = { $os }/{ $arch } वर { $literal_1 } प्रकाराला सपोर्ट नाही

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on = { $os } वर { $literal_1 } प्रकाराला सपोर्ट नाही

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch = { $os }/{ $arch } वर { $literal_1 } प्रकाराला सपोर्ट नाही

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on = { $os } वर { $literal_1 } प्रकाराला सपोर्ट नाही

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch = { $os }/{ $arch } वर { $literal_1 } प्रकाराला सपोर्ट नाही

journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled = rf-detr फाइल: बंडल केलेले { $literal_2 } { $version } इंजिन ({ $literal_3 }) आणि { $literal_4 } nano { $literal_5 } वेट्स ({ $literal_3 }) पडताळत आहे. { $literal_1 } पहा.

journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or = वस्तू ओळख उपलब्ध नाही. तुमचे जर्नल दुरुस्त करा किंवा पुन्हा इंस्टॉल करा. { $error }

journal.cli.host.install.models.run.inner.speech.install.already.running.wait = स्पीच इंस्टॉल आधीच सुरू आहे; ते पूर्ण होण्याची प्रतीक्षा करा

journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed = बंडल केलेल्या फाइलची पडताळणी अयशस्वी: { $error }

journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix = parakeet इंस्टॉल तपासत आहे: { $state }{ $suffix }

journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for = वेगळ्या लक्ष्यासाठी parakeet इंस्टॉल आधीच सुरू आहे

journal.cli.host.install.models.run.inner.with.parakeet.install.failed = parakeet इंस्टॉल अयशस्वी

journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install = parakeet इंस्टॉल तपासताना वेळ संपली

journal.cli.host.install.models.usage = वापर: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }

journal.cli.host.install.provider.dispatch.message.provider.install.failed = { $provider } इंस्टॉल अयशस्वी

journal.cli.host.install.provider.global.local.model.assets.downloading.llama = लोकल मॉडेल फाइल: { $literal_2 } वरून { $literal_4 } रनटाइम ({ $literal_7 }; { $literal_6 } बिल्डमध्ये { $literal_5 } परवान्याखालील रनटाइम कॉम्पोनंटही असतात) आणि मॉडेल ({ $literal_3 }) डाउनलोड करत आहे. { $literal_1 } पहा.

journal.cli.host.install.provider.global.local.thinking.downloads.model.and = लोकल विचारप्रक्रिया गरज असताना { $literal_2 } वरून मॉडेल आणि व्हिजन प्रोजेक्टर ({ $literal_3 }) डाउनलोड करते. रनटाइम जर्नलसोबतच दिलेले आहे. { $literal_1 } पहा.

journal.cli.host.install.provider.global.local.thinking.downloads.model.apache = लोकल विचारप्रक्रिया { $literal_2 } वरून मॉडेल ({ $literal_3 }) डाउनलोड करते. { $literal_4 } रनटाइम जर्नलसोबतच दिलेले आहे. { $literal_1 } पहा.

journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech = { $literal_2 } आणि त्याचे स्पीच मॉडेल windows वर जर्नलसोबतच येते, त्यामुळे काहीही इंस्टॉल करावे लागत नाही. { $literal_1 } पहा.

journal.cli.host.install.provider.global.parakeet.cpp.can.t.run = { $literal_1 } Mac वर चालू शकत नाही. त्याऐवजी Mac त्याच्या { $literal_2 } मॉडेलने ट्रान्सक्राइब करते.

journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model = { $literal_3 } जर्नलसोबत येते. ते चालू होण्याआधी, तुमचे जर्नल { $literal_2 } वरून या जर्नलच्या प्रदाता कॅशेमध्ये स्पीच मॉडेल ({ $literal_4 }) आणते. { $literal_1 } पहा.

journal.cli.host.install.provider.help = वापर: { $syntax }{ $line_break }{ $line_break }प्रदाता रनटाइम इंस्टॉल करा किंवा पुन्हा प्रयत्न करा.{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }इंस्टॉल करायचा प्रदाता: '{ $literal }' किंवा '{ $literal_7 }'.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target = लोकल फिंगरप्रिंट डिस्पॅचमध्ये target_fingerprint_sha256 नाही

journal.cli.host.install.provider.observe.existing.with.different.target = { $provider } इंस्टॉलच्या जागी वेगळ्या लक्ष्यासाठी दुसरे इंस्टॉल सुरू झाले. मूळ इंस्टॉलचा निकाल अज्ञात आहे, आणि स्थितीचे आउटपुट या नवीन इंस्टॉलसाठी आहे.

journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for = वेगळ्या लक्ष्यासाठी { $provider } इंस्टॉल आधीच सुरू आहे

journal.cli.host.install.provider.observe.existing.with.target.absent = सध्याच्या स्थितीमध्ये कोणतेही लक्ष्य नसल्यामुळे { $provider } इंस्टॉल पुढे तपासता येत नाही. त्या इंस्टॉलचा निकाल अज्ञात आहे.

journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install = { $provider } इंस्टॉल तपासताना वेळ संपली

journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix = { $provider } इंस्टॉल तपासत आहे: { $state }{ $suffix }

journal.cli.host.install.provider.run.inner.with.parakeet.already.installed = parakeet आधीच इंस्टॉल केले आहे

journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local = सपोर्ट नसलेला प्रदाता { $provider }; सपोर्ट असलेले: { $literal_1 }

journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed = लोकल आधीच इंस्टॉल केले आहे

journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider = सेव्ह केलेली { $provider } इंस्टॉल स्थिती वाचता आली नाही: { $error }

journal.cli.host.install.provider.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.installation.executable = सध्याची एक्झिक्युटेबल फाइल शोधून काढता आली नाही: { $error }

journal.cli.host.installation.executable.parent = सध्याच्या एक्झिक्युटेबल फाइलला वरची डिरेक्टरी नाही

journal.cli.host.installation.recovery = या इंस्टॉलेशनची पडताळणी करता आली नाही.{ $line_break }ते तपासण्यासाठी `{ $setup }` चालवा. सेटअप यशस्वी झाल्यास पुन्हा प्रयत्न करा.{ $line_break }तपशील: { $detail }

journal.cli.host.installation.root = { $directory } वरून इंस्टॉलेशन ओळखीचे रूट शोधून काढता आले नाही

journal.cli.host.logs.count = अवैध संख्या: { $detail }

journal.cli.host.logs.follow.descriptor = { $path } साठी कॅटलॉग अयशस्वी: नवीन ओळींसोबत राहताना कामकाजाच्या लॉगचा डिस्क्रिप्टर बदलला

journal.cli.host.logs.follow.empty = कोणतीही लॉग फाइल सापडली नाही.

journal.cli.host.logs.follow.failed = { $path } साठी { $operation } अयशस्वी

journal.cli.host.logs.follow.root = { $path } साठी कॅटलॉग अयशस्वी: जर्नलचे रूट उपलब्ध नाही

journal.cli.host.logs.follow.source = { $path } साठी { $operation } अयशस्वी: { $source }

journal.cli.host.logs.grep.compile = रेजेक्स पॅटर्न कंपाइल करता आले नाही

journal.cli.host.logs.grep.invalid = बाइट ऑफसेट { $offset } वर अवैध रेजेक्स पॅटर्न

journal.cli.host.logs.grep.unsupported = बाइट ऑफसेट { $offset } वर सपोर्ट नसलेले रेजेक्स फीचर '{ $family }'

journal.cli.host.logs.health.error = स्थिती लॉग: { $detail }

journal.cli.host.logs.health.usage = { $command }: त्रुटी: { $detail }

journal.cli.host.logs.service.empty = === सर्व्हिस लॉग === (कामकाजाच्या लॉगच्या फाइल नाहीत)

journal.cli.host.logs.service.error = सर्व्हिस लॉग: { $detail }

journal.cli.host.logs.service.heading = === सर्व्हिस लॉग ===

journal.cli.host.logs.service.operation = { $operation } अयशस्वी: { $source }

journal.cli.host.logs.service.unsupported = त्रुटी: सपोर्ट नसलेला प्लॅटफॉर्म '{ $platform }'

journal.cli.host.logs.since.invalid = अवैध वेळ: '{ $input }'. उदा. { $examples } वापरा

journal.cli.host.logs.since.overflow = Python int हे C int मध्ये बदलण्यासाठी खूप मोठे आहे

journal.cli.host.main.windows.service.admission.failed = windows सर्व्हिस स्वीकारण्याची तपासणी अयशस्वी: { $error }

journal.cli.host.malformed.jsonl.warning.solstone.observe.utils.invalid.json.at.line.in = { $literal_warning_solstone_observe_utils }:{ $path } मधील ओळ { $line } वर अवैध { $literal_json }: { $error }

journal.cli.host.mcp.activity.activity = { $command_solstone_journal_mcp_activity }: { $error }

journal.cli.host.mcp.activity.activity.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_activity } या बिल्डमध्ये कंपाइल केलेले नाही

journal.cli.host.mcp.activity.activity.unknown.outcome = { $command_solstone_journal_mcp_activity }: अज्ञात निकाल { $value }

journal.cli.host.mcp.activity.activity.unknown.tool = { $command_solstone_journal_mcp_activity }: अज्ञात टूल { $value }

journal.cli.host.mcp.activity.bytes = { $space_4 }बाइट: { $space_3 }{ $byte_count }

journal.cli.host.mcp.activity.created = { $space_4 }निर्मिती: { $created }

journal.cli.host.mcp.activity.help = वापर: { $syntax }{ $line_break }{ $spaces_37 }{ $syntax_4 }{ $line_break }{ $spaces_37 }{ $syntax_5 }{ $line_break }{ $line_break }कनेक्शननी काय मागितले आणि प्रत्येक विनंती कशी संपली ते दाखवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }लेबलनुसार फक्त Bearer टोकन कनेक्शन{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }क्लायंट ID नुसार फक्त { $term } कनेक्शन{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }{ $flag } सह, एका क्लायंट ID साठी अनेक परवानग्या असल्यास कोणती ते द्या{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_10 }फक्त या टूलसाठीच्या विनंत्या{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_4 }फक्त अशा प्रकारे संपलेल्या विनंत्या{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_2 }या दिवसापासून{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_4 }या दिवसापर्यंत (हा दिवस धरून){ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_12 }जास्तीत जास्त N विनंत्या, 1 ते 1000 (डीफॉल्ट: 20){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_15 }{ $term_25 } प्रिंट करा{ $line_break }

journal.cli.host.mcp.activity.no.match = { $examined_quantity ->
    [one] तपासलेल्या { $examined } नोंदीत जुळणी सापडली नाही; आणखी मागे असू शकतात.
   *[other] तपासलेल्या { $examined } नोंदींमध्ये जुळणी सापडली नाही; आणखी मागे असू शकतात.
}

journal.cli.host.mcp.activity.no.recorded.mcp.activity.matches = नोंद असलेली कोणतीही { $literal_mcp } ॲक्टिव्हिटी जुळत नाही.

journal.cli.host.mcp.activity.origin = { $space_4 }मूळ:    { $space_2 }{ $origin }

journal.cli.host.mcp.activity.raise.limit.or.narrow.day.from.day.to.to.see = अधिक पाहण्यासाठी { $literal_limit } वाढवा किंवा { $literal_day_from }/{ $literal_day_to } ची श्रेणी कमी करा.

journal.cli.host.mcp.activity.reason = { $space_4 }कारण:  { $space_2 }{ $reason }

journal.cli.host.mcp.activity.record = { $space_4 }नोंद:   { $space_2 }{ $day }/{ $segment }

journal.cli.host.mcp.activity.request = { $space_4 }विनंती:   { $rendered }

journal.cli.host.mcp.activity.request.arguments.exceeded.the.record.bound.and.were.not.stored = { $space_4 }विनंती:   (आर्ग्युमेंट नोंदीच्या मर्यादेपेक्षा मोठी होती आणि साठवली गेली नाहीत)

journal.cli.host.mcp.activity.request.legacy = { $space_4 }विनंती:   (स्कीमा 1: नोंद नाही)

journal.cli.host.mcp.activity.result = { $count_quantity ->
    [one] { $space_4 }निकाल: { $space_2 }{ $count } निकाल, हॅश { $digest }
   *[other] { $space_4 }निकाल: { $space_2 }{ $count } निकाल, हॅश { $digest }
}

journal.cli.host.mcp.activity.result.targets = { $count_quantity ->
    [one] { $space_4 }निकाल: { $space_2 }{ $count } निकाल, हॅश { $digest }, लक्ष्य { $targets }
   *[other] { $space_4 }निकाल: { $space_2 }{ $count } निकाल, हॅश { $digest }, लक्ष्य { $targets }
}

journal.cli.host.mcp.activity.result.truncated = { $count_quantity ->
    [one] { $space_4 }निकाल: { $space_2 }{ $count } निकाल, हॅश { $digest }, लक्ष्य { $targets }, ...
   *[other] { $space_4 }निकाल: { $space_2 }{ $count } निकाल, हॅश { $digest }, लक्ष्य { $targets }, ...
}

journal.cli.host.mcp.activity.schema.connection = (स्कीमा 1: कनेक्शनची नोंद नाही)

journal.cli.host.mcp.activity.shown.complete = { $shown_quantity ->
    [one] तपासलेल्या { $examined } पैकी { $shown } नोंद दाखवली. { $counts }
   *[other] तपासलेल्या { $examined } पैकी { $shown } नोंदी दाखवल्या. { $counts }
}

journal.cli.host.mcp.activity.shown.partial = { $shown_quantity ->
    [one] तपासलेल्या { $examined } पैकी { $shown } नोंद दाखवली (आणखी मागे असू शकतात). { $counts }
   *[other] तपासलेल्या { $examined } पैकी { $shown } नोंदी दाखवल्या (आणखी मागे असू शकतात). { $counts }
}

journal.cli.host.mcp.activity.unreadable = { $count_quantity ->
    [one] श्रेणीतील { $count } नोंद पार्स करता आली नाही आणि ती वर मोजलेली नाही.
   *[other] श्रेणीतील { $count } नोंदी पार्स करता आल्या नाहीत आणि त्या वर मोजलेल्या नाहीत.
}

journal.cli.host.mcp.connect.clients.footer = विचारल्यावर पेअरिंग कोड टाका आणि तुमच्या ब्राउझरमध्ये परवानग्या निवडा.

journal.cli.host.mcp.connect.clients.heading = या कॉम्प्युटरवर कोडिंग एजंट कनेक्ट करा:

journal.cli.host.mcp.connect.help = वापर: { $syntax }{ $line_break }{ $line_break }लोकल कोडिंग एजंट कसा कनेक्ट करायचा ते दाखवा आणि लोकल { $term } तयारी तपासा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $json_option }{ $spaces_8 }मशीनला वाचता येण्याजोगे { $json_term } द्या{ $line_break }

journal.cli.host.mcp.connect.local.config.error = लोकल { $term }: { $url } (जर्नल कॉन्फिगरेशन वाचता आले नाही)

journal.cli.host.mcp.connect.local.disabled = लोकल { $term }: { $url } (एजंट व्ह्यूमध्ये बंद केलेले)

journal.cli.host.mcp.connect.local.listening = लोकल { $term }: { $url } (कनेक्शनच्या प्रतीक्षेत)

journal.cli.host.mcp.connect.local.not.running = लोकल { $term }: { $url } (सुरू नाही. { $up_cmd } ने तुमचे जर्नल सुरू करा किंवा journal ॲप उघडा.)

journal.cli.host.mcp.connect.local.port.in.use = लोकल { $term }: { $url } (पोर्ट { $port } दुसरा प्रोग्राम वापरत आहे)

journal.cli.host.mcp.connect.local.unreachable = लोकल { $term }: { $url } (सुरू असल्याचे कळवले, पण प्रतिसाद आला नाही)

journal.cli.host.mcp.connect.not.compiled = { $cmd } या बिल्डमध्ये कंपाइल केलेले नाही

journal.cli.host.mcp.connect.pairing.closed = पेअरिंगची वेळ: संपली. पेअरिंग कोड मिळवण्यासाठी तुमच्या जर्नलचा एजंट व्ह्यू उघडा:

journal.cli.host.mcp.connect.pairing.locked = पेअरिंगची वेळ: खूप जास्त प्रयत्नांमुळे लॉक झाली. नवीन पेअरिंग कोडसाठी तुमच्या जर्नलचा एजंट व्ह्यू उघडा:

journal.cli.host.mcp.connect.pairing.open = पेअरिंगची वेळ: सुरू आहे (मुदत: { $expires_at })

journal.cli.host.mcp.connect.pairing.other.door = पेअरिंगची वेळ: सध्याचा पेअरिंग कोड दुसऱ्या मार्गासाठी आहे. लोकल पेअरिंग कोडसाठी तुमच्या जर्नलचा एजंट व्ह्यू उघडा:

journal.cli.host.mcp.connect.pairing.unavailable = पेअरिंगची वेळ: उपलब्ध नाही ({ $oauth_term } स्टोअर वाचता आले नाही)

journal.cli.host.mcp.connect.remote.heading = इतर सक्रिय { $term } मार्ग:

journal.cli.host.mcp.connect.uninitialized = तुमचे जर्नल अजून या कॉम्प्युटरवर सेट अप केलेले नाही. आधी { $setup_cmd } चालवा.

journal.cli.host.mcp.help = वापर: { $syntax }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $line_break }उप-कमांड:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } एंडपॉइंट चालवा{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }या कॉम्प्युटरवरील एजंटसाठी कनेक्शन चालवा{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }{ $term } एंडपॉइंटची स्थिती दाखवा{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }{ $term } Bearer टोकन व्यवस्थापित करा{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }एजंट पेअरिंग कोड व्यवस्थापित करा{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }नावनोंदणी केलेले { $term_16 } क्लायंट व्यवस्थापित करा{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }कनेक्शन परवानग्या व्यवस्थापित करा{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }कनेक्शननी काय मागितले आणि प्रत्येक विनंती कशी संपली ते दाखवा{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }पोर्ट न उघडता एक { $term } वाचन करा{ $line_break }

journal.cli.host.mcp.help.v2 = वापर: { $syntax }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $line_break }उप-कमांड:{ $line_break }{ $spaces_2 }{ $subcommand_0 }{ $spaces_15 }लोकल कोडिंग एजंट कसा कनेक्ट करायचा ते दाखवा आणि लोकल { $term } तयारी तपासा{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } एंडपॉइंट चालवा{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }या कॉम्प्युटरवरील एजंटसाठी कनेक्शन चालवा{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }{ $term } एंडपॉइंटची स्थिती दाखवा{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }{ $term } Bearer टोकन व्यवस्थापित करा{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }एजंट पेअरिंग कोड व्यवस्थापित करा{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }नावनोंदणी केलेले { $term_16 } क्लायंट व्यवस्थापित करा{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }कनेक्शन परवानग्या व्यवस्थापित करा{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }कनेक्शननी काय मागितले आणि प्रत्येक विनंती कशी संपली ते दाखवा{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }पोर्ट न उघडता एक { $term } वाचन करा{ $line_break }

journal.cli.host.mcp.local.door.help = वापर: { $syntax }{ $line_break }{ $line_break }या कॉम्प्युटरवरील एजंटसाठी कनेक्शन चालवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.mcp.local.door.local.door.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_local_door } या बिल्डमध्ये कंपाइल केलेले नाही

journal.cli.host.mcp.local.door.mcp.local.door.failed = mcp local-door अयशस्वी: { $class }

journal.cli.host.mcp.oauth.error.detail = { $command_solstone_journal_mcp } { $command } { $operation }: { $error }

journal.cli.host.mcp.oauth.help = वापर: { $syntax }{ $line_break }{ $line_break }नावनोंदणी केलेले { $term } क्लायंट व्यवस्थापित करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $line_break }उप-कमांड:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }नावनोंदणी केलेल्या { $term } क्लायंटची सूची दाखवा{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_6 }नावनोंदणी केलेल्या { $term } क्लायंटचा ॲक्सेस काढून घ्या{ $line_break }

journal.cli.host.mcp.oauth.list.help = वापर: { $syntax }{ $line_break }{ $line_break }नावनोंदणी केलेल्या { $term } क्लायंटची सूची दाखवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.mcp.oauth.oauth.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_oauth } या बिल्डमध्ये कंपाइल केलेले नाही

journal.cli.host.mcp.oauth.oauth.revoke.no.such.oauth.client = { $command_solstone_journal_mcp_oauth_revoke }: असा कोणताही { $literal_oauth } क्लायंट नाही

journal.cli.host.mcp.oauth.revoke.help = वापर: { $syntax }{ $line_break }{ $line_break }नावनोंदणी केलेल्या { $term } क्लायंटचा ॲक्सेस काढून घ्या.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_13 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_2 }ज्या क्लायंटचा ॲक्सेस काढून घ्यायचा आहे तो क्लायंट{ $line_break }

journal.cli.host.mcp.oauth.revoked.oauth.client = { $literal_oauth } क्लायंट { $client_id } चा ॲक्सेस काढून घेतला.

journal.cli.host.mcp.pairing.at.expires.at = मुदत संपण्याची वेळ: { $expires_at }.

journal.cli.host.mcp.pairing.at.it.works.only.at.your.own.domain = हे फक्त तुमच्या स्वतःच्या डोमेनवर चालते.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer = हे फक्त या कॉम्प्युटरवरील एजंटसाठी चालते.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer.to = हे फक्त या कॉम्प्युटरवरील एजंटसाठी चालते. दुसऱ्या प्रकारे एजंट कनेक्ट करण्यासाठी { $literal_door } lan, { $literal_solstone_me } किंवा hostname वापरा.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.your.network = हे फक्त तुमच्या नेटवर्कवरील एजंटसाठी चालते.

journal.cli.host.mcp.pairing.at.it.works.only.through.solstone.me = हे फक्त { $literal_solstone_me } मार्गे चालते.

journal.cli.host.mcp.pairing.at.pairing.generate.no.hostname.is.set.up.for.this.journal = { $command_solstone_journal_mcp_pairing_generate }: या जर्नलसाठी कोणतेही होस्टनेम सेट अप केलेले नाही. आधी एजंट व्ह्यूमध्ये एक सेट अप करा.

journal.cli.host.mcp.pairing.at.pairing.generate.this.journal.s.config.could.not.be.read = { $command_solstone_journal_mcp_pairing_generate }: या जर्नलचे कॉन्फिगरेशन वाचता आले नाही.

journal.cli.host.mcp.pairing.at.pairing.revoke.no.active.pairing.code.to.revoke = { $command_solstone_journal_mcp_pairing_revoke }: रद्द करण्यासाठी कोणताही सक्रिय पेअरिंग कोड नाही

journal.cli.host.mcp.pairing.at.revoked.the.active.pairing.code = सक्रिय पेअरिंग कोड रद्द केला.

journal.cli.host.mcp.pairing.at.save.this.now.it.will.not.be.shown.again.and = हे आत्ताच सेव्ह करा. हे पुन्हा दाखवले जाणार नाही आणि परत मिळवता येणार नाही:

journal.cli.host.mcp.pairing.generate.help = वापर: { $syntax }{ $line_break }{ $line_break }एजंटसाठी 10 मिनिटे आणि एका वापरासाठी वैध असलेला पेअरिंग कोड तयार करा. तो एकदाच दाखवला जातो.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $flag } { $choices }{ $line_break }{ $spaces_24 }कोड कुठे चालतो (डीफॉल्ट: { $literal }, या कॉम्प्युटरवरील एजंट){ $line_break }

journal.cli.host.mcp.pairing.generated = पेअरिंग कोड तयार केला, जो 10 मिनिटे आणि एका वापरासाठी वैध आहे.

journal.cli.host.mcp.pairing.help = वापर: { $syntax }{ $line_break }{ $line_break }एजंट पेअरिंग कोड व्यवस्थापित करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $line_break }उप-कमांड:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_4 }पेअरिंग कोड तयार करा{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_6 }सध्याचा पेअरिंग कोड रद्द करा{ $line_break }

journal.cli.host.mcp.pairing.pairing.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_pairing } या बिल्डमध्ये कंपाइल केलेले नाही

journal.cli.host.mcp.pairing.revoke.help = वापर: { $syntax }{ $line_break }{ $line_break }सध्याचा पेअरिंग कोड रद्द करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.mcp.permission.categories = प्रकार:          { $categories }

journal.cli.host.mcp.permission.clear.help = वापर: { $syntax }{ $line_break }{ $line_break }एका कनेक्शनच्या परवानग्या काढून टाका.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }लेबलनुसार Bearer टोकन कनेक्शन{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }क्लायंट ID नुसार { $term } कनेक्शन{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }{ $flag } सह, एका क्लायंट ID साठी अनेक परवानग्या असल्यास कोणती ते द्या{ $line_break }

journal.cli.host.mcp.permission.cleared.permission.for.connection = कनेक्शन { $connection } ची परवानगी काढून टाकली.

journal.cli.host.mcp.permission.connection = कनेक्शन:          { $connection }

journal.cli.host.mcp.permission.generation = आवृत्ती क्रमांक:    { $generation }

journal.cli.host.mcp.permission.help = वापर: { $syntax }{ $line_break }{ $line_break }कनेक्शन परवानग्या व्यवस्थापित करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $line_break }उप-कमांड:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }सर्व कनेक्शनसाठी किंवा एकासाठी परवानग्या दाखवा{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_9 }एका कनेक्शनच्या परवानग्या सेट करा{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_7 }एका कनेक्शनच्या परवानग्या काढून टाका{ $line_break }

journal.cli.host.mcp.permission.list.facets.v2 = { $state ->
    [paused] { $connection }{ $tab }आवृत्ती क्रमांक: { $generation }{ $tab }स्थिती: पॉज केले{ $tab }वाचन: पैलू ({ $facets })
    [active] { $connection }{ $tab }आवृत्ती क्रमांक: { $generation }{ $tab }स्थिती: सक्रिय{ $tab }वाचन: पैलू ({ $facets })
   *[unknown] { $connection }{ $tab }आवृत्ती क्रमांक: { $generation }{ $tab }स्थिती: अज्ञात{ $tab }वाचन: पैलू ({ $facets })
}

journal.cli.host.mcp.permission.list.none.v2 = { $state ->
    [paused] { $connection }{ $tab }आवृत्ती क्रमांक: { $generation }{ $tab }स्थिती: पॉज केले{ $tab }वाचण्याची परवानगी नाही
    [active] { $connection }{ $tab }आवृत्ती क्रमांक: { $generation }{ $tab }स्थिती: सक्रिय{ $tab }वाचण्याची परवानगी नाही
   *[unknown] { $connection }{ $tab }आवृत्ती क्रमांक: { $generation }{ $tab }स्थिती: अज्ञात{ $tab }वाचण्याची परवानगी नाही
}

journal.cli.host.mcp.permission.list.tiles.off = टाइल: बंद

journal.cli.host.mcp.permission.list.tiles.on = टाइल: चालू

journal.cli.host.mcp.permission.list.tiles.only = { $connection }{ $tab }टाइल: चालू (वाचणे आणि सुचवणे)

journal.cli.host.mcp.permission.list.tiles.only.unreadable = { $connection }{ $tab }टाइल: वाचता आले नाही

journal.cli.host.mcp.permission.list.tiles.unreadable = टाइल: वाचता आले नाही

journal.cli.host.mcp.permission.list.whole.v2 = { $state ->
    [paused] { $connection }{ $tab }आवृत्ती क्रमांक: { $generation }{ $tab }स्थिती: पॉज केले{ $tab }वाचन: { $literal_whole_journal }
    [active] { $connection }{ $tab }आवृत्ती क्रमांक: { $generation }{ $tab }स्थिती: सक्रिय{ $tab }वाचन: { $literal_whole_journal }
   *[unknown] { $connection }{ $tab }आवृत्ती क्रमांक: { $generation }{ $tab }स्थिती: अज्ञात{ $tab }वाचन: { $literal_whole_journal }
}

journal.cli.host.mcp.permission.no.mcp.connection.permissions.configured = कोणत्याही { $literal_mcp } कनेक्शन परवानग्या कॉन्फिगर केलेल्या नाहीत.

journal.cli.host.mcp.permission.no.permission.was.configured.for.connection = कनेक्शन { $connection } साठी कोणतीही परवानगी कॉन्फिगर केलेली नव्हती.

journal.cli.host.mcp.permission.permission.clear = { $command_solstone_journal_mcp_permission_clear }: { $error }

journal.cli.host.mcp.permission.permission.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_permission } व्यवस्थापन या बिल्डमध्ये कंपाइल केलेले नाही

journal.cli.host.mcp.permission.permission.no.permission.configured = परवानगी:        कोणतीही परवानगी कॉन्फिगर केलेली नाही

journal.cli.host.mcp.permission.permission.set = { $command_solstone_journal_mcp_permission_set }: { $error }

journal.cli.host.mcp.permission.permission.set.choose.a.category.from = { $command_solstone_journal_mcp_permission_set }: { $categories } यांपैकी एक प्रकार निवडा

journal.cli.host.mcp.permission.permission.set.choose.places.precision = { $command_solstone_journal_mcp_permission_set }: { $levels } यांपैकी ठिकाणांच्या तपशिलाची एक पातळी निवडा

journal.cli.host.mcp.permission.permission.set.places.precision.requires.places = { $command_solstone_journal_mcp_permission_set }: { $flag } साठी { $category_flag } आवश्यक आहे

journal.cli.host.mcp.permission.permission.show = { $command_solstone_journal_mcp_permission_show }: { $error }

journal.cli.host.mcp.permission.places.precision = ठिकाणांचा तपशील: { $precision }

journal.cli.host.mcp.permission.read.no.read.permission.configured = वाचन:    { $space_7 }वाचण्याची कोणतीही परवानगी कॉन्फिगर केलेली नाही

journal.cli.host.mcp.permission.scope.facets = वाचनाची व्याप्ती: पैलू ({ $facets })

journal.cli.host.mcp.permission.scope.whole = वाचनाची व्याप्ती: { $literal_whole_journal }

journal.cli.host.mcp.permission.set.facet.requires.category = { $command_solstone_journal_mcp_permission_set }: { $flag_facet } साठी { $flag_preset } किंवा किमान एक { $flag_category } आवश्यक आहे

journal.cli.host.mcp.permission.set.help.places.precision = { $spaces_2 }{ $option }{ $spaces_2 }{ $flag } सेट असताना स्थानाचा तपशील: { $values } (डीफॉल्ट: { $default }){ $line_break }

journal.cli.host.mcp.permission.set.help.tiles = { $spaces_2 }{ $opt_preset }{ $spaces_5 }{ $val_everyday } किंवा { $val_everything } लागू करा (उपलब्ध असल्यास टाइलसह){ $line_break }{ $spaces_2 }{ $opt_tiles }{ $spaces_13 }टाइल फाइल वाचण्याची आणि टाइल सुचवण्याची अनुमती द्या ({ $flag_preset } किंवा { $opt_tiles } दिल्याशिवाय बंद; प्रत्येक { $sub_set } आधीच्या परवानग्यांच्या जागी नवीन ठेवते){ $line_break }{ $spaces_2 }{ $opt_no_tiles }{ $spaces_10 }{ $flag_preset } किंवा { $flag_category } वापरताना टाइल बंद ठेवा (सर्व परवानग्या काढून टाकण्यासाठी { $sub_clear } वापरा){ $line_break }

journal.cli.host.mcp.permission.set.help.v3 = वापर: { $syntax }{ $line_break }{ $spaces_43 }{ $syntax_4 }{ $line_break }{ $spaces_43 }{ $syntax_5 }{ $line_break }{ $line_break }एका कनेक्शनच्या परवानग्या सेट करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }लेबलनुसार Bearer टोकन कनेक्शन{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }क्लायंट ID नुसार { $term } कनेक्शन{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }{ $flag } सह, एका क्लायंट ID साठी अनेक परवानग्या असल्यास कोणती ते द्या{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_2 }हे कनेक्शन वाचू शकते असा प्रकार (प्रत्येक प्रकारासाठी पुन्हा द्या){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_8 }जर्नल वाचण्यासाठी नावानुसार फक्त हा पैलू; अधिक पैलूंसाठी पुन्हा द्या (डीफॉल्ट: संपूर्ण जर्नल){ $line_break }

journal.cli.host.mcp.permission.set.mcp.read.permission.for.connection.generation = कनेक्शन { $connection } साठी { $literal_mcp } वाचन परवानगी सेट केली (आवृत्ती क्रमांक { $generation }).

journal.cli.host.mcp.permission.set.preset.conflict = { $command_solstone_journal_mcp_permission_set }: { $flag_preset } हे { $flag_category } किंवा { $flag_places_precision } सोबत एकत्र वापरता येत नाही

journal.cli.host.mcp.permission.set.preset.invalid = { $command_solstone_journal_mcp_permission_set }: { $values } यांपैकी एक प्रीसेट निवडा

journal.cli.host.mcp.permission.set.tiles.only = कनेक्शन { $connection } साठी { $literal_mcp } टाइल परवानगी सेट केली.

journal.cli.host.mcp.permission.set.tiles.unavailable = { $command_solstone_journal_mcp_permission_set }: टाइल परवानग्या या बिल्डमध्ये कंपाइल केलेल्या नाहीत

journal.cli.host.mcp.permission.show.help = वापर: { $syntax }{ $line_break }{ $line_break }सर्व कनेक्शनसाठी किंवा एकासाठी परवानग्या दाखवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }लेबलनुसार Bearer टोकन कनेक्शन{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }क्लायंट ID नुसार { $term } कनेक्शन{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }{ $flag } सह, एका क्लायंट ID साठी अनेक परवानग्या असल्यास कोणती ते द्या{ $line_break }

journal.cli.host.mcp.permission.status = { $state ->
    [paused] स्थिती: पॉज केले
    [active] स्थिती: सक्रिय
   *[unknown] स्थिती: अज्ञात
}

journal.cli.host.mcp.permission.tiles.off = टाइल: बंद

journal.cli.host.mcp.permission.tiles.on = टाइल: चालू (वाचणे आणि सुचवणे)

journal.cli.host.mcp.permission.tiles.unreadable = टाइल: वाचता आले नाही (बंद मानले जाते)

journal.cli.host.mcp.probe.help = वापर: { $syntax }{ $line_break }{ $spaces_34 }{ $flag } { $argument } { $flag_6 } { $term }{ $line_break }{ $line_break }पोर्ट न उघडता कनेक्शन म्हणून एक { $term_8 } वाचन करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_8 }लेबलनुसार Bearer टोकन कनेक्शन{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_4 }क्लायंट ID नुसार { $term_16 } कनेक्शन{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_2 }{ $flag_18 } सह, एका क्लायंट ID साठी अनेक परवानग्या असल्यास कोणती ते द्या{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_10 }कॉल करायचे टूल{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_5 }{ $term } ऑब्जेक्ट म्हणून टूलचे आर्ग्युमेंट{ $line_break }

journal.cli.host.mcp.service.help = वापर: { $syntax }{ $line_break }{ $line_break }{ $term } एंडपॉइंट चालवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.mcp.service.mcp.service.failed = mcp सर्व्हिस अयशस्वी: { $class }

journal.cli.host.mcp.service.service.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_service } या बिल्डमध्ये कंपाइल केलेले नाही

journal.cli.host.mcp.status.capability.compiled.in.true = क्षमता कंपाइल केलेली आहे: होय

journal.cli.host.mcp.status.capability.disabled = क्षमता: बंद

journal.cli.host.mcp.status.capability.enabled = क्षमता: चालू

journal.cli.host.mcp.status.capability.error = क्षमता: त्रुटी

journal.cli.host.mcp.status.help = वापर: { $syntax }{ $line_break }{ $line_break }{ $term } एंडपॉइंटची स्थिती दाखवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.mcp.status.lan.disabled = lan मार्ग: पोर्ट { $port } वर बंद

journal.cli.host.mcp.status.lan.enabled = lan मार्ग: पोर्ट { $port } वर चालू

journal.cli.host.mcp.status.local.disabled = लोकल मार्ग: { $resource } वर चालू नाही

journal.cli.host.mcp.status.local.enabled = लोकल मार्ग: { $resource } वर चालू

journal.cli.host.mcp.status.mcp.capability.config.status.only.this.does.not.report.service = फक्त { $literal_mcp } क्षमता/कॉन्फिगरेशन स्थिती; हे सर्व्हिस सुरू आहे की नाही ते सांगत नाही.

journal.cli.host.mcp.status.status.could.not.read.bearer.token.ledger = { $command_solstone_journal_mcp_status }: Bearer टोकन खातेपुस्तक वाचता आले नाही: { $error }

journal.cli.host.mcp.status.status.could.not.read.mcp.capability.configuration = { $command_solstone_journal_mcp_status }: { $literal_mcp } क्षमता कॉन्फिगरेशन वाचता आले नाही: { $error }

journal.cli.host.mcp.status.status.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_status } या बिल्डमध्ये कंपाइल केलेले नाही

journal.cli.host.mcp.status.status.mcp.capability.configuration.is.invalid = { $command_solstone_journal_mcp_status }: { $literal_mcp } क्षमता कॉन्फिगरेशन अवैध आहे: { $error }

journal.cli.host.mcp.status.token.count = टोकन संख्या: { $count }

journal.cli.host.mcp.status.token.unavailable = टोकन संख्या: उपलब्ध नाही

journal.cli.host.mcp.token.create.help = वापर: { $syntax }{ $line_break }{ $line_break }कनेक्शनसाठी Bearer टोकन तयार करा. टोकन एकदाच दाखवले जाते.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }टोकन ज्या कनेक्शनसाठी आहे त्याचे नाव{ $line_break }

journal.cli.host.mcp.token.created.bearer.token.for.label = लेबल { $label } साठी Bearer टोकन तयार केले.

journal.cli.host.mcp.token.grant.before.the.agent.connects.an.agent.that.connected.first = एजंट कनेक्ट होण्याआधीच परवानगी द्या. आधी कनेक्ट झालेल्या एजंटकडे पुन्हा कनेक्ट होईपर्यंत जुनी टूल सूचीच राहते.

journal.cli.host.mcp.token.help = वापर: { $syntax }{ $line_break }{ $line_break }{ $term } Bearer टोकन व्यवस्थापित करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $line_break }उप-कमांड:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_6 }कनेक्शनसाठी Bearer टोकन तयार करा{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_8 }टोकनची सूची दाखवा{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_6 }टोकनचा ॲक्सेस काढून घ्या{ $line_break }

journal.cli.host.mcp.token.list.help = वापर: { $syntax }{ $line_break }{ $line_break }प्रत्येक टोकनचे लेबल आणि ते कधी तयार झाले ते दाखवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.mcp.token.revoke.help = वापर: { $syntax }{ $line_break }{ $line_break }एका लेबलसाठी Bearer टोकनचा ॲक्सेस काढून घ्या.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }ज्या टोकनचा ॲक्सेस काढून घ्यायचा आहे त्याचे लेबल{ $line_break }

journal.cli.host.mcp.token.revoked.bearer.token.for.label = लेबल { $label } साठी Bearer टोकनचा ॲक्सेस काढून घेतला.

journal.cli.host.mcp.token.save.this.token.now.it.will.not.be.shown.again = हे टोकन आत्ताच सेव्ह करा. हे पुन्हा दाखवले जाणार नाही आणि परत मिळवता येणार नाही:

journal.cli.host.mcp.token.token.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_token } व्यवस्थापन या बिल्डमध्ये कंपाइल केलेले नाही

journal.cli.host.mcp.token.until.you.grant.it.read.access.an.agent.using.this = जोवर तुम्ही याच्या परवानग्या सेट करत नाही, तोवर हे टोकन वापरणाऱ्या एजंटला फक्त { $literal_save_memory } आणि { $literal_recall_memory } दिसतात. जर्नल वाचण्यासाठी रोजचे प्रीसेट लागू करण्यासाठी, आणि उपलब्ध असल्यास टाइल वाचणे आणि सुचवणे यांसाठी (जर्नल वाचणे त्या पैलूपुरते मर्यादित ठेवण्यासाठी { $literal_facet } NAME जोडा; टाइलमध्ये मात्र संपूर्ण जर्नल येते):

journal.cli.host.mcp.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.mcp.usage.v2 = वापर: { $syntax }{ $line_break }

journal.cli.host.navigate.error.is.no.longer.supported.put.facet.selection.in.the.destination.url.for = { $command }: त्रुटी: { $option } ला आता सपोर्ट नाही. पैलूची निवड लक्ष्य { $term } मध्येच द्या; उदाहरणार्थ, { $path }

journal.cli.host.navigate.help = वापर: { $syntax }{ $line_break }{ $line_break }ब्राउझरला एका पाथवर नेव्हिगेट करा.{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_18 }नेव्हिगेट करायचा { $term } पाथ.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.navigate.print.navigation.navigate.path = नेव्हिगेशन: { $path }

journal.cli.host.navigate.run.navigate.callosum.socket.unavailable.path = solstone journal navigate: त्रुटी: { $literal_1 } सॉकेट उपलब्ध नाही: { $path }

journal.cli.host.navigate.run.navigate.failed.encode.callosum.request = solstone journal navigate: त्रुटी: { $literal_1 } विनंती एन्कोड करता आली नाही: { $error }

journal.cli.host.navigate.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.open.help = वापर: { $syntax }{ $line_break }{ $line_break }एकदाच चालणाऱ्या लिंकने तुमचे जर्नल तुमच्या ब्राउझरमध्ये उघडा.{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_10 }उघडायचे पेज (डीफॉल्ट: /){ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_3 }ब्राउझर उघडण्याऐवजी एकदाच चालणारी लिंक प्रिंट करा{ $line_break }

journal.cli.host.open.mint.could.not.make.link = तुमचे जर्नल लिंक तयार करू शकले नाही: { $error }

journal.cli.host.open.mint.could.not.make.link.try = तुमचे जर्नल लिंक तयार करू शकले नाही. पुन्हा प्रयत्न करा.

journal.cli.host.open.mint.response.from.could.not.be = तुमच्या जर्नलकडून आलेला प्रतिसाद वाचता आला नाही. पुन्हा प्रयत्न करा.

journal.cli.host.open.run.browser.could.not.be.opened = येथे ब्राउझर उघडता आला नाही. { $literal_1 } देऊन ही कमांड पुन्हा चालवा आणि तिने प्रिंट केलेली लिंक एका मिनिटात उघडा.

journal.cli.host.open.run.open.it.from.another.computer = ते दुसऱ्या कॉम्प्युटरवरून उघडण्यासाठी, आधी { $literal_1 } वरून जर्नलचे पोर्ट फॉरवर्ड करा आणि ते टर्मिनल उघडे ठेवा:

journal.cli.host.open.run.open.url.path = तुमचे जर्नल उघडा: { $url }{ $path }

journal.cli.host.open.socket.linux.down.isn.t.running.for.this = या कॉम्प्युटरवरील या खात्यासाठी तुमचे जर्नल सुरू नाही, त्यामुळे उघडण्यासारखे काही नाही. ते { $literal_1 } ने सुरू करा.

journal.cli.host.open.socket.linux.old.running.older.than.this.command = तुमचे सुरू असलेले जर्नल या कमांडपेक्षा जुने आहे. ते { $literal_1 } आणि मग { $literal_2 } ने रीस्टार्ट करा, आणि पुन्हा प्रयत्न करा.

journal.cli.host.open.socket.mac.down.isn.t.running.for.this = या कॉम्प्युटरवरील या खात्यासाठी तुमचे जर्नल सुरू नाही, त्यामुळे उघडण्यासारखे काही नाही. ते सुरू करण्यासाठी journal ॲप उघडा.

journal.cli.host.open.socket.mac.old.running.older.than.this.command = तुमचे सुरू असलेले जर्नल या कमांडपेक्षा जुने आहे. journal ॲप बंद करा, ते पुन्हा उघडा आणि पुन्हा प्रयत्न करा.

journal.cli.host.open.socket.windows.down.isn.t.running.for.this = या कॉम्प्युटरवरील या खात्यासाठी तुमचे जर्नल सुरू नाही, त्यामुळे उघडण्यासारखे काही नाही. ते journal ॲपमधून सुरू करा आणि पुन्हा प्रयत्न करा.

journal.cli.host.open.socket.windows.old.running.older.than.this.command = तुमचे सुरू असलेले जर्नल या कमांडपेक्षा जुने आहे. ते journal ॲपमधून रीस्टार्ट करा आणि पुन्हा प्रयत्न करा.

journal.cli.host.open.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.parser.convey.argument.journal.expected.one.argument = { $command }: त्रुटी: आर्ग्युमेंट { $flag }: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.convey.argument.port.expected.one.argument = { $command }: त्रुटी: आर्ग्युमेंट { $flag }: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.convey.argument.port.invalid.int.value = { $command }: त्रुटी: आर्ग्युमेंट { $flag }: अवैध पूर्णांक मूल्य

journal.cli.host.parser.convey.argument.port.invalid.int.value.value = { $command }: त्रुटी: आर्ग्युमेंट { $flag }: अवैध पूर्णांक मूल्य: '{ $value }'

journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535 = { $command }: त्रुटी: आर्ग्युमेंट { $flag }: 1 ते 65535 दरम्यान असणे आवश्यक आहे

journal.cli.host.parser.convey.the.following.arguments.are.required.port = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $flag }

journal.cli.host.parser.convey.unrecognized.arguments.arguments = { $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.host.parser.cortex.unrecognized.arguments.arguments = { $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value = { $command }: त्रुटी: आर्ग्युमेंट { $flag }: अवैध पूर्णांक मूल्य: '{ $value }'

journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535 = { $command }: त्रुटी: आर्ग्युमेंट { $flag }: 1 ते 65535 दरम्यान असणे आवश्यक आहे

journal.cli.host.parser.grab.argument.out.expected.one.argument = { $command }: त्रुटी: आर्ग्युमेंट { $flag }: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode = { $command }: त्रुटी: पाथ टोकन वैध Unicode असणे आवश्यक आहे

journal.cli.host.parser.grab.unrecognized.arguments.arguments = { $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.host.parser.mcp.activity.expected.argument.after.name = { $command }: त्रुटी: { $name } नंतर आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000 = { $command }: त्रुटी: { $flag } 1 ते 1000 दरम्यान असणे आवश्यक आहे

journal.cli.host.parser.mcp.activity.must.be.nonempty.name = { $command }: त्रुटी: { $name } रिकामे असू नये

journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other = { $command }: त्रुटी: अज्ञात पर्याय { $other }; स्वीकारलेले: { $flag }, { $flag_2 }, { $flag_3 }, { $flag_4 }, { $flag_5 }, { $flag_6 }, { $flag_7 }, { $flag_8 }, { $flag_9 }

journal.cli.host.parser.mcp.connect.unexpected.arg = { $command }: त्रुटी: { $subcommand } साठी ओळखता न आलेले आर्ग्युमेंट: { $value }

journal.cli.host.parser.mcp.invalid.mcp.command.value = { $command }: त्रुटी: अवैध { $term } कमांड: { $value }

journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटी: client-id वैध { $term } आणि रिकामे नसलेले असणे आवश्यक आहे

journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument = { $command }: त्रुटी: नेमके एक { $flag } { $argument } आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value = { $command }: त्रुटी: अवैध { $term } oauth कमांड: { $value }

journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument = { $command }: त्रुटी: ऐच्छिक { $syntax } आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value = { $command }: त्रुटी: अवैध { $term } पेअरिंग कमांड: { $value }

journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname = { $command }: त्रुटी: अज्ञात मार्ग, { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 } यांपैकी एक निवडा

journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value = { $command }: त्रुटी: अवैध { $term } परवानगी कमांड: { $value }

journal.cli.host.parser.mcp.permission.set.at.least.one.category.is.required = { $command }: त्रुटी: किमान एक { $flag } आवश्यक आहे

journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty = { $command }: त्रुटी: प्रकार रिकामा असू नये

journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटी: प्रकार वैध { $term } आणि रिकामा नसलेला असणे आवश्यक आहे

journal.cli.host.parser.mcp.permission.set.choice.required = { $command }: त्रुटी: { $flag_preset }, किमान एक { $flag_category } किंवा { $flag_tiles } द्या

journal.cli.host.parser.mcp.permission.set.expected.argument.after.category = { $command }: त्रुटी: { $flag } नंतर आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet = { $command }: त्रुटी: { $flag } नंतर आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision = { $command }: त्रुटी: { $flag } नंतर आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset = { $command }: त्रुटी: { $flag } नंतर आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty = { $command }: त्रुटी: पैलूचे नाव रिकामे असू नये

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटी: पैलूचे नाव वैध { $term } आणि रिकामे नसलेले असणे आवश्यक आहे

journal.cli.host.parser.mcp.permission.set.notiles.alone = { $command }: त्रुटी: { $flag_no_tiles } साठी { $flag_preset } किंवा किमान एक { $flag_category } आवश्यक आहे; सर्व परवानग्या काढून टाकण्यासाठी { $sub_clear } वापरा

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty = { $command }: त्रुटी: ठिकाणांचा तपशील रिकामा असू नये

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटी: ठिकाणांचा तपशील वैध { $term } आणि रिकामा नसलेला असणे आवश्यक आहे

journal.cli.host.parser.mcp.permission.set.places.precision.repeated = { $command }: त्रुटी: { $flag } फक्त एकदाच देता येते

journal.cli.host.parser.mcp.permission.set.preset.nonempty = { $command }: त्रुटी: प्रीसेट वैध { $term } आणि रिकामा नसलेला असणे आवश्यक आहे

journal.cli.host.parser.mcp.permission.set.preset.repeated = { $command }: त्रुटी: { $flag } फक्त एकदाच देता येते

journal.cli.host.parser.mcp.permission.set.tiles.conflict = { $command }: त्रुटी: { $flag_tiles } आणि { $flag_no_tiles } एकत्र वापरता येत नाहीत

journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.mcp.probe.arguments.is.required = { $command }: त्रुटी: { $flag } आवश्यक आहे

journal.cli.host.parser.mcp.probe.expected.argument.after.arguments = { $command }: त्रुटी: { $flag } नंतर आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.probe.expected.argument.after.tool = { $command }: त्रुटी: { $flag } नंतर आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.probe.tool.is.required = { $command }: त्रुटी: { $flag } आवश्यक आहे

journal.cli.host.parser.mcp.required.v2 = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $literal_0 }, { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token = { $command }: त्रुटी: { $flag } हे { $flag_2 } सोबत वापरता येत नाही

journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty = { $command }: त्रुटी: तयार केल्याचा टाइमस्टँप रिकामा असू नये

journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटी: तयार केल्याचा टाइमस्टँप वैध { $term } आणि रिकामा नसलेला असणे आवश्यक आहे

journal.cli.host.parser.mcp.target.expected.argument.after.created = { $command }: त्रुटी: { $flag } नंतर आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.target.expected.argument.after.oauth = { $command }: त्रुटी: { $flag } नंतर आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.target.expected.argument.after.token = { $command }: त्रुटी: { $flag } नंतर आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty = { $command }: त्रुटी: oauth client-id रिकामे असू नये

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटी: oauth client-id वैध { $term } आणि रिकामे नसलेले असणे आवश्यक आहे

journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required = { $command }: त्रुटी: { $flag } किंवा { $flag_2 } यांपैकी एक आवश्यक आहे

journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both = { $command }: त्रुटी: { $flag } किंवा { $flag_2 } द्या, दोन्ही नको

journal.cli.host.parser.mcp.target.token.label.must.be.nonempty = { $command }: त्रुटी: टोकन लेबल रिकामे असू नये

journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटी: टोकन लेबल वैध { $term } आणि रिकामे नसलेले असणे आवश्यक आहे

journal.cli.host.parser.mcp.target.unexpected.argument.option = { $command }: त्रुटी: अनपेक्षित आर्ग्युमेंट: { $option }

journal.cli.host.parser.mcp.the.following.arguments.are.required.service.local.door.status.token.pairing.oauth.permission.activity.probe = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value = { $command }: त्रुटी: अवैध { $term } टोकन कमांड: { $value }

journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument = { $command }: त्रुटी: नेमके एक { $flag } { $argument } आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty = { $command }: त्रुटी: लेबल वैध { $term } आणि रिकामे नसलेले असणे आवश्यक आहे

journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $flag } { $argument }

journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.schedule.unrecognized.arguments.arguments = { $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.host.parser.spl.invalid.choice.choose.from.service.value = { $command }: त्रुटी: अवैध निवड: { $value } (यापैकी निवडा: { $literal })

journal.cli.host.parser.spl.the.following.arguments.are.required.service = { $command }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $literal }

journal.cli.host.parser.spl.unrecognized.arguments.arguments = { $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated = { $command }: त्रुटी: आर्ग्युमेंट { $flag }: एकापेक्षा जास्त वेळा देता येत नाही

journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument = { $command }: त्रुटी: आर्ग्युमेंट { $flag }: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value = { $command }: त्रुटी: आर्ग्युमेंट { $flag }: अवैध पूर्णांक मूल्य

journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value = { $command }: त्रुटी: तारीख 8 अंकांची ({ $argument }) असणे आवश्यक आहे, { $value } मिळाले

journal.cli.host.process.admission = जर्नल प्रोसेस स्वीकारण्याची तपासणी अयशस्वी: { $error }

journal.cli.host.read.error.error.solstone.observe.utils.error.reading = { $literal_error_solstone_observe_utils }:{ $path } वाचताना त्रुटी: { $error }

journal.cli.host.render.oauth.store.error.no.active.pairing.code = { $command_solstone_journal_mcp } { $command } { $operation }: कोणताही सक्रिय पेअरिंग कोड नाही

journal.cli.host.render.oauth.store.error.no.such.oauth.client = { $command_solstone_journal_mcp } { $command } { $operation }: असा कोणताही { $literal_oauth } क्लायंट नाही

journal.cli.host.render.supervisor.host.outcome.supervisor.failed.to.boot = सुपरवायझर सुरू होऊ शकला नाही: { $reason }

journal.cli.host.render.supervisor.host.outcome.supervisor.lifecycle.shutdown.failed.cause.readiness.self.heartbeat.identity = सुपरवायझर बंद करणे अयशस्वी: cause={ $cause }, readiness={ $readiness }, self_heartbeat={ $self_heartbeat }, identity={ $identity }

journal.cli.host.render.token.store.error.token = { $command_solstone_journal_mcp_token } { $operation }: { $error }

journal.cli.host.render.token.store.error.token.a.bearer.token.already.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: लेबल { $label } साठी Bearer टोकन आधीच अस्तित्वात आहे

journal.cli.host.render.token.store.error.token.invalid.label = { $command_solstone_journal_mcp_token } { $operation }: अवैध लेबल: { $error }

journal.cli.host.render.token.store.error.token.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: लेबल { $label } साठी कोणतेही Bearer टोकन अस्तित्वात नाही

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.oauth.store = { $command_solstone_journal_mcp }: oauth स्टोअर तपासता आले नाही: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.token.store = { $command_solstone_journal_mcp }: टोकन स्टोअर तपासता आले नाही: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.multiple.oauth.grants.matched.client.id.specify = { $command_solstone_journal_mcp }: { $literal_client_id } { $client_id } शी अनेक { $literal_oauth } परवानग्या जुळल्या; { $literal_created } { $timestamp_arg } द्या

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp }: लेबल { $label } साठी कोणतेही Bearer टोकन अस्तित्वात नाही

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.oauth.grant.found.matching.client.id = { $command_solstone_journal_mcp }: { $literal_client_id } { $client_id } शी जुळणारी कोणतीही { $literal_oauth } परवानगी सापडली नाही

journal.cli.host.schedule.help = वापर: { $syntax }{ $line_break }{ $line_break }वेळापत्रकानुसार असलेल्या टास्क दाखवा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }डीबग लॉगिंग चालू करा{ $line_break }

journal.cli.host.schedule.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.sense.help = वापर: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }{ $line_break }येणाऱ्या फाइल किंवा विशिष्ट दिवसाच्या फाइल प्रोसेस करा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_13 }सतत तपासण्याऐवजी विशिष्ट दिवसाच्या फाइल ({ $argument } स्वरूप) प्रोसेस करा{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_2 }{ $flag } वापरताना एकाच वेळी चालणाऱ्या स्क्रीन-वर्णन टास्कची कमाल संख्या (डीफॉल्ट: 1).{ $line_break }{ $spaces_2 }{ $flag_14 } { $choices }{ $line_break }{ $spaces_24 }ज्यांचे मूळ अजून आहे असे सध्याचे स्क्रीन किंवा ऑडिओ आउटपुट हटवून पुन्हा प्रोसेस करा ({ $flag } आवश्यक){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_5 }विशिष्ट भागापुरते फिल्टर करा ({ $argument_19 } स्वरूप, { $flag } आवश्यक){ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_7 }विशिष्ट स्ट्रीमपुरते फिल्टर करा ({ $flag } आवश्यक){ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_13 }कोणताही बदल न करता काय प्रोसेस होईल (किंवा { $flag_14 } सह काय हटवले जाईल) ते दाखवा{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_9 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_11 }डीबग लॉगिंग चालू करा{ $line_break }

journal.cli.host.sense.help.unfinished = { $spaces_2 }{ $option }{ $spaces_10 }{ $flag } { $kinds } सह, ज्यात अजून शब्द किंवा वर्णने नाहीत ते पूर्ण करा आणि बाकीचे तसेच ठेवा

journal.cli.host.sense.sense.batch.failed = sense बॅच अयशस्वी: { $error }

journal.cli.host.sense.sense.parent.loss.admission.failed = sense पॅरेंट बंद पडण्याशी संबंधित स्वीकारण्याची तपासणी अयशस्वी: { $error }

journal.cli.host.sense.service.sense.service.failed = sense सर्व्हिस अयशस्वी: { $class }

journal.cli.host.sense.usage = वापर: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }

journal.cli.host.service.argument.port = त्रुटी: अनपेक्षित आर्ग्युमेंट '{ $text }'; पोर्ट { $flag } { $port } म्हणून द्या

journal.cli.host.service.argument.range = त्रुटी: अनपेक्षित आर्ग्युमेंट '{ $text }'; 1 ते 65535 मधील पोर्ट { $flag } { $argument } म्हणून द्या

journal.cli.host.service.argument.unexpected = त्रुटी: अनपेक्षित आर्ग्युमेंट '{ $text }'; पोर्ट { $flag } { $argument } म्हणून द्या

journal.cli.host.service.conflicting.absent.systemd.state = सर्व्हिस नसल्याबद्दल { $systemd } कडून परस्परविरोधी माहिती

journal.cli.host.service.could.not.clear.the.service.s.ready.state = सर्व्हिसची तयार स्थिती काढून टाकता आली नाही: { $error }

journal.cli.host.service.could.not.find.the.solstone.installation.from = { $path } वरून { $solstone } इंस्टॉलेशन सापडले नाही

journal.cli.host.service.could.not.resolve.journal = जर्नल शोधून काढता आले नाही

journal.cli.host.service.could.not.resolve.the.solstone.executable = { $solstone } एक्झिक्युटेबल फाइल शोधून काढता आली नाही: { $error }

journal.cli.host.service.could.not.verify.the.saved.installation = सेव्ह केलेले इंस्टॉलेशन पडताळता आले नाही: { $error }

journal.cli.host.service.could.not.verify.the.solstone.installation = { $solstone } इंस्टॉलेशन पडताळता आले नाही: { $error }

journal.cli.host.service.could.not.verify.the.solstone.setup.storage = { $solstone } सेटअप स्टोरेज पडताळता आले नाही: { $error }

journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal = सर्व्हिस हेच जर्नल वापरते याची खात्री करता आली नाही. तिचे सेव्ह केलेले स्थान अपडेट करण्यासाठी '{ $setup }' चालवा.

journal.cli.host.service.create.service.directory = सर्व्हिस डिरेक्टरी तयार करणे: { $source }

journal.cli.host.service.create.service.health.directory = सर्व्हिस स्थिती डिरेक्टरी तयार करणे: { $source }

journal.cli.host.service.duplicate.systemd.property = डुप्लिकेट { $systemd } गुणधर्म: { $key }

journal.cli.host.service.entry.is.not.a.regular.file = नोंद ही साधी फाइल नाही

journal.cli.host.service.error.details = त्रुटी: { $detail }

journal.cli.host.service.executable.parent = सर्व्हिस एक्झिक्युटेबल फाइलला वरची डिरेक्टरी नाही

journal.cli.host.service.incomplete.systemd.property.set = अपूर्ण { $systemd } गुणधर्म संच

journal.cli.host.service.inspect.launchd.directory = { $launchd } डिरेक्टरी तपासणे: { $error }

journal.cli.host.service.inspect.service.directory = सर्व्हिस डिरेक्टरी तपासणे: { $error }

journal.cli.host.service.inspect.service.health.directory = सर्व्हिस स्थिती डिरेक्टरी तपासणे: { $error }

journal.cli.host.service.inspect.service.journal.root = सर्व्हिस जर्नल रूट तपासणे: { $error }

journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder = नवीन जर्नल फोल्डरची प्रतीक्षा करत असताना इंस्टॉलेशन बदलले

journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is = { $launchd } ने अनलोड विनंती स्वीकारली, पण सर्व्हिस अजूनही आहे

journal.cli.host.service.launchd.directory.is.not.a.real.directory = { $launchd } डिरेक्टरी ही खरी, लिंक नसलेली डिरेक्टरी नाही

journal.cli.host.service.launchd.observation.was.not.utf = { $launchd } कडून मिळालेली माहिती UTF-8 नव्हती

journal.cli.host.service.launchd.omitted.or.malformed.arguments = { $launchd } मध्ये आर्ग्युमेंट नाहीत किंवा ती चुकीच्या स्वरूपात आहेत

journal.cli.host.service.launchd.omitted.the.runtime.state = { $launchd } ने रनटाइम स्थिती दिलेली नाही

journal.cli.host.service.malformed.systemd.property = चुकीच्या स्वरूपातील { $systemd } गुणधर्म

journal.cli.host.service.manager.disable.service = सर्व्हिस बंद करता आली नाही: { $result }

journal.cli.host.service.manager.disable.stale.service = जुनी सर्व्हिस बंद करता आली नाही: { $result }

journal.cli.host.service.manager.enable.service = सर्व्हिस चालू करता आली नाही: { $result }

journal.cli.host.service.manager.load.installed.service = इंस्टॉल केलेली सर्व्हिस लोड करता आली नाही: { $result }

journal.cli.host.service.manager.load.service = सर्व्हिस लोड करता आली नाही: { $result }

journal.cli.host.service.manager.load.service.after.changing.journal.folder = जर्नल फोल्डर बदलल्यानंतर सर्व्हिस लोड करता आली नाही: { $result }

journal.cli.host.service.manager.reload.service.after.changing.journal.folder = जर्नल फोल्डर बदलल्यानंतर सर्व्हिस पुन्हा लोड करता आली नाही: { $result }

journal.cli.host.service.manager.reload.systemd = systemd पुन्हा लोड करता आले नाही: { $result }

journal.cli.host.service.manager.reload.systemd.for.route.repair = मार्ग दुरुस्तीसाठी systemd पुन्हा लोड करता आले नाही: { $result }

journal.cli.host.service.manager.request.launchd.unload = launchd अनलोडची विनंती करता आली नाही: { $result }

journal.cli.host.service.manager.restart.service = सर्व्हिस रीस्टार्ट करता आली नाही: { $result }

journal.cli.host.service.manager.restart.service.for.route.repair = मार्ग दुरुस्तीसाठी सर्व्हिस रीस्टार्ट करता आली नाही: { $result }

journal.cli.host.service.manager.start.after.changing.journal.folder = जर्नल फोल्डर बदलल्यानंतर सुरू करता आले नाही: { $result }

journal.cli.host.service.manager.start.service = सर्व्हिस सुरू करता आली नाही: { $result }

journal.cli.host.service.manager.stop.service = सर्व्हिस थांबवता आली नाही: { $result }

journal.cli.host.service.manager.stop.service.before.changing.journal.folder = जर्नल फोल्डर बदलण्याआधी सर्व्हिस थांबवता आली नाही: { $result }

journal.cli.host.service.manager.stop.service.before.restart = रीस्टार्ट करण्याआधी सर्व्हिस थांबवता आली नाही: { $result }

journal.cli.host.service.manager.stop.stale.service = जुनी सर्व्हिस थांबवता आली नाही: { $result }

journal.cli.host.service.manager.unload.stale.launchd.service = जुनी launchd सर्व्हिस अनलोड करता आली नाही: { $result }

journal.cli.host.service.manager.unload.stale.service = जुनी सर्व्हिस अनलोड करता आली नाही: { $result }

journal.cli.host.service.metadata = मेटाडेटा: { $error }

journal.cli.host.service.open.your.journal = तुमचे जर्नल उघडा: { $url }

journal.cli.host.service.open.your.journal.solstone.journal.open = तुमचे जर्नल उघडा: { $open }

journal.cli.host.service.port.invalid = त्रुटी: अवैध पोर्ट '{ $value }'

journal.cli.host.service.preserved.service.unit = सर्व्हिस युनिट जतन केले { $path }

journal.cli.host.service.read = वाचन: { $error }

journal.cli.host.service.ready.timeout = सर्व्हिस 120 सेकंदात तयार झाली नाही

journal.cli.host.service.recheck.stale.launchd.unit = जुने { $launchd } युनिट पुन्हा तपासणे: { $error }

journal.cli.host.service.refused.agent.other = `{ $command }` पूर्ण झाले नाही: हा launch agent तुमचे जर्नल व्यवस्थापित करते तो नाही. तुमच्या जर्नलने त्यात कोणताही बदल केलेला नाही.

journal.cli.host.service.refused.agent.program = `{ $command }` पूर्ण झाले नाही: launch agent मधील प्रोग्राम जर्नल लाँचर नाही. तुमच्या जर्नलने त्यात कोणताही बदल केलेला नाही.

journal.cli.host.service.refused.file = `{ $command }` पूर्ण झाले नाही: { $path } ही तुमच्या जर्नलने तयार केलेली सर्व्हिस फाइल नाही. तुमच्या जर्नलने त्यात कोणताही बदल केलेला नाही.

journal.cli.host.service.refused.restart.agent = हे मुद्दाम केले असल्यास, `{ $step }` ने सर्व्हिस स्वतः रीस्टार्ट करा.

journal.cli.host.service.refused.restart.unit = हे मुद्दाम केले असल्यास, `{ $step }` ने सर्व्हिस स्वतः रीस्टार्ट करा, आणि मग `{ $check }` ने सुरू असलेले बिल्ड तपासा.

journal.cli.host.service.refused.run = हे मुद्दाम केले असल्यास, `{ $step }` स्वतः चालवा.

journal.cli.host.service.refused.unit.dropin = `{ $command }` पूर्ण झाले नाही: या युनिटमध्ये तुमच्या जर्नलने न लिहिलेला ड्रॉप-इन आहे. तुमच्या जर्नलने त्यात कोणताही बदल केलेला नाही.

journal.cli.host.service.refused.unit.file = `{ $command }` पूर्ण झाले नाही: ही युनिट फाइल तुमचे जर्नल व्यवस्थापित करते ती नाही. तुमच्या जर्नलने त्यात कोणताही बदल केलेला नाही.

journal.cli.host.service.refused.unit.launcher = `{ $command }` पूर्ण झाले नाही: युनिटचे { $exec_start } जर्नल लाँचर नाही. तुमच्या जर्नलने त्यात कोणताही बदल केलेला नाही.

journal.cli.host.service.refused.unit.name = `{ $command }` पूर्ण झाले नाही: या नावाला दुसरे युनिट प्रतिसाद देते. तुमच्या जर्नलने त्यात कोणताही बदल केलेला नाही.

journal.cli.host.service.refused.unit.state = `{ $command }` पूर्ण झाले नाही: युनिट अनपेक्षित स्थितीत आहे. तुमच्या जर्नलने त्यात कोणताही बदल केलेला नाही.

journal.cli.host.service.remove.service.unit = सर्व्हिस युनिट काढून टाकणे: { $error }

journal.cli.host.service.remove.stale.launchd.unit = जुने { $launchd } युनिट काढून टाकणे: { $error }

journal.cli.host.service.removed = { $path } काढून टाकले

journal.cli.host.service.removed.stale.launchd.plist = जुनी { $launchd } plist { $path } काढून टाकली

journal.cli.host.service.removed.stale.service.registration = जुनी सर्व्हिस नावनोंदणी काढून टाकली

journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular = मार्ग दुरुस्ती सर्व्हिस लाँचर ही एक्झिक्युटेबल साधी फाइल नाही

journal.cli.host.service.route.repair.service.launcher.is.unavailable = मार्ग दुरुस्ती सर्व्हिस लाँचर उपलब्ध नाही: { $error }

journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail = मार्ग दुरुस्ती सर्व्हिस युनिटमध्ये कमांडचा अवैध शेवट आहे

journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart = मार्ग दुरुस्ती सर्व्हिस युनिटमध्ये अवैध { $exec_start } आहे

journal.cli.host.service.route.repair.service.unit.has.no.execstart = मार्ग दुरुस्ती सर्व्हिस युनिटमध्ये { $exec_start } नाही

journal.cli.host.service.route.repair.service.unit.is.not.utf = मार्ग दुरुस्ती सर्व्हिस युनिट UTF-8 नाही

journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install = ते इंस्टॉल करण्यासाठी '{ $setup }' किंवा '{ $install }' चालवा.

journal.cli.host.service.scan.launchd.directory = { $launchd } डिरेक्टरी स्कॅन करणे: { $error }

journal.cli.host.service.scan.launchd.entry = { $launchd } नोंद स्कॅन करणे: { $error }

journal.cli.host.service.service.became.active.during.the.journal.folder.change = जर्नल फोल्डर बदलताना सर्व्हिस सक्रिय झाली

journal.cli.host.service.service.command.output.exceeded.kib = सर्व्हिस कमांडचे आउटपुट 256 KiB पेक्षा मोठे झाले

journal.cli.host.service.service.command.output.failed = सर्व्हिस कमांडचे आउटपुट अयशस्वी: { $error }

journal.cli.host.service.service.command.spawn.failed = सर्व्हिस कमांड सुरू करता आली नाही: { $error }

journal.cli.host.service.service.command.timed.out = सर्व्हिस कमांडची वेळ संपली

journal.cli.host.service.service.command.wait.failed = सर्व्हिस कमांडची प्रतीक्षा अयशस्वी: { $error }

journal.cli.host.service.service.directory.contains.unsafe.component = सर्व्हिस डिरेक्टरीमध्ये असुरक्षित कॉम्पोनंट आहे

journal.cli.host.service.service.directory.escaped.home = सर्व्हिस डिरेक्टरी होमच्या बाहेर गेली

journal.cli.host.service.service.enabled = सर्व्हिस चालू केली

journal.cli.host.service.service.health.path.is.not.a.real.directory = सर्व्हिस स्थिती पाथ ही खरी, लिंक नसलेली डिरेक्टरी नाही

journal.cli.host.service.service.home = सर्व्हिस होम: { $error }

journal.cli.host.service.service.install.could.not.resolve.journal = सर्व्हिस इंस्टॉल: जर्नल शोधून काढता आले नाही

journal.cli.host.service.service.install.current.executable.has.no.directory = सर्व्हिस इंस्टॉल: सध्याच्या एक्झिक्युटेबल फाइलला डिरेक्टरी नाही

journal.cli.host.service.service.install.invalid.installation.identity.arguments = सर्व्हिस इंस्टॉल: अवैध इंस्टॉलेशन ओळख आर्ग्युमेंट: { $error }

journal.cli.host.service.service.install.requires.installation.identity.arguments = सर्व्हिस इंस्टॉलसाठी इंस्टॉलेशन ओळख आर्ग्युमेंट आवश्यक आहेत

journal.cli.host.service.service.installed = सर्व्हिस: इंस्टॉल केली

journal.cli.host.service.service.journal.root.is.not.a.real.directory = सर्व्हिस जर्नल रूट ही खरी, लिंक नसलेली डिरेक्टरी नाही

journal.cli.host.service.service.launcher.is.not.an.executable.regular.file = सर्व्हिस लाँचर ही एक्झिक्युटेबल साधी फाइल नाही

journal.cli.host.service.service.launcher.is.unavailable = सर्व्हिस लाँचर उपलब्ध नाही: { $error }

journal.cli.host.service.service.loaded.into.launchd = सर्व्हिस { $launchd } मध्ये लोड केली

journal.cli.host.service.service.lock = सर्व्हिस लॉक: { $error }

journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac = सर्व्हिस व्यवस्थापनाला फक्त linux आणि mac वर सपोर्ट आहे

journal.cli.host.service.service.not.installed = सर्व्हिस: इंस्टॉल केलेली नाही

journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first = सर्व्हिस इंस्टॉल केलेली नाही. आधी '{ $install }' चालवा.

journal.cli.host.service.service.path.is.not.utf = सर्व्हिस पाथ UTF-8 नाही

journal.cli.host.service.service.registration.has.no.matching.managed.file = सर्व्हिस नावनोंदणीसाठी जुळणारी व्यवस्थापित फाइल नाही

journal.cli.host.service.service.registration.has.no.valid.port = सर्व्हिस नावनोंदणीमध्ये वैध पोर्ट नाही

journal.cli.host.service.service.restarted = सर्व्हिस रीस्टार्ट केली

journal.cli.host.service.service.started = सर्व्हिस सुरू केली

journal.cli.host.service.service.stderr.reader.panicked = सर्व्हिस stderr रीडर panic झाला

journal.cli.host.service.service.stderr.unavailable = सर्व्हिस stderr उपलब्ध नाही

journal.cli.host.service.service.stdout.reader.panicked = सर्व्हिस stdout रीडर panic झाला

journal.cli.host.service.service.stdout.unavailable = सर्व्हिस stdout उपलब्ध नाही

journal.cli.host.service.service.stopped = सर्व्हिस थांबली

journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be = सर्व्हिस थांबली, पण तिची तयार स्थिती काढून टाकता आली नाही: { $error }

journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written = जागी ठेवण्याआधी सर्व्हिस युनिट बदलले; काहीही लिहिलेले नाही

journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement = क्रियेदरम्यान सर्व्हिस युनिट बदलले; बदली फाइल जतन केली

journal.cli.host.service.service.unit.has.no.parent = सर्व्हिस युनिटला वरची डिरेक्टरी नाही

journal.cli.host.service.service.unit.has.no.trusted.home.ancestor = सर्व्हिस युनिटच्या वर विश्वासार्ह होम डिरेक्टरी नाही

journal.cli.host.service.service.unit.publication.failed = सर्व्हिस युनिट जागी ठेवता आले नाही: { $error }

journal.cli.host.service.service.unit.published.with.uncertain.durability = सर्व्हिस युनिट जागी ठेवले, पण टिकाऊपणाची खात्री नाही: { $other }

journal.cli.host.service.service.was.not.installed = सर्व्हिस इंस्टॉल केलेली नव्हती

journal.cli.host.service.sign.in.invalid = त्रुटी: { $flag } साठी { $literal } किंवा { $literal_3 } अपेक्षित आहे

journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved = साफसफाईदरम्यान जुनी { $launchd } plist बदलली; { $path } जतन केले

journal.cli.host.service.state.running = स्थिती: सुरू आहे ({ $manager })

journal.cli.host.service.state.stopped = स्थिती: थांबले

journal.cli.host.service.subcommand.unknown = अज्ञात उप-कमांड: { $value }; उपलब्ध: { $literal }

journal.cli.host.service.systemd.observation.was.not.utf = { $systemd } कडून मिळालेली माहिती UTF-8 नव्हती

journal.cli.host.service.the.previous.service.did.not.stop.before.replacement = आधीची सर्व्हिस बदलण्यापूर्वी थांबली नाही

journal.cli.host.service.the.solstone.executable.has.no.containing.directory = { $solstone } एक्झिक्युटेबल फाइलला वरची डिरेक्टरी नाही

journal.cli.host.service.unchecked.file = `{ $command }` ला { $path } येथील सर्व्हिस फाइल तपासता आली नाही: { $cause }

journal.cli.host.service.unchecked.registration = `{ $command }` ला सर्व्हिसची नावनोंदणी तपासता आली नाही: { $cause }

journal.cli.host.service.unit.exceeds.mib = युनिट 1 MiB पेक्षा मोठे आहे

journal.cli.host.service.unit.path.has.no.trusted.home.ancestor = युनिट पाथच्या वर विश्वासार्ह होम डिरेक्टरी नाही

journal.cli.host.service.unrecognized.systemd.active.substate.pair = ओळखता न आलेली { $systemd } active/substate जोडी

journal.cli.host.service.unsafe.service.directory = असुरक्षित सर्व्हिस डिरेक्टरी: { $path }

journal.cli.host.service.usage = वापर: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $spaces_2 }(डीफॉल्ट: 5015; फक्त { $term }){ $line_break }{ $spaces_7 }{ $syntax_7 }{ $spaces_2 }(रीस्टार्ट; इंस्टॉल नसल्यास { $flag } काही करत नाही){ $line_break }{ $spaces_7 }{ $syntax_9 }{ $spaces_29 }(सुरू + स्थिती; सर्व्हिस इंस्टॉल असणे आवश्यक){ $line_break }{ $spaces_7 }{ $syntax_11 }{ $spaces_27 }(थांबवा){ $line_break }

journal.cli.host.service.windows.only = ही सर्व्हिस कमांड फक्त Windows वर उपलब्ध आहे

journal.cli.host.service.wrote = { $path } लिहिले

journal.cli.host.settings.bind = convey{ $line_break }{ $space_2 }बाइंड पत्ता:{ $space_14 }{ $address }

journal.cli.host.settings.convey.error.argument.convey.command.invalid.choice.choose.from.status = { $command }: त्रुटी: आर्ग्युमेंट { $literal }: अवैध निवड: '{ $value }' (यापैकी निवडा: { $literal_3 })

journal.cli.host.settings.convey.help = वापर: { $syntax }{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_4 }convey बाइंड पत्ता आणि डॅशबोर्ड { $term } स्थिती दाखवा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.settings.convey.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.settings.error.argument.section.invalid.choice.choose.from.convey = { $command }: त्रुटी: आर्ग्युमेंट { $literal }: अवैध निवड: '{ $value }' (यापैकी निवडा: { $literal_3 })

journal.cli.host.settings.error.unrecognized.arguments = { $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $value }

journal.cli.host.settings.help = वापर: { $syntax }{ $line_break }{ $line_break }लोकल जर्नल सेटिंग्ज व्यवस्थापित करा{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_7 }convey सेटिंग्ज व्यवस्थापित करा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_2 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }डीबग लॉगिंग चालू करा{ $line_break }

journal.cli.host.settings.open = याने उघडा:{ $space_6 }{ $command }

journal.cli.host.settings.port.read = त्रुटी: { $path }: { $detail }

journal.cli.host.settings.status.help = वापर: { $syntax }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }मशीनला वाचता येण्याजोगी स्थिती प्रिंट करा.{ $line_break }

journal.cli.host.settings.url = डॅशबोर्ड URL:{ $space_5 }{ $url }

journal.cli.host.settings.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.setup.error = { $literal }: त्रुटी: { $detail }

journal.cli.host.setup.usage = वापर: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $spaces_21 }{ $syntax_8 }{ $line_break }{ $spaces_21 }{ $syntax_9 } (फक्त { $term }){ $line_break }

journal.cli.host.spl.help = वापर: { $syntax }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }डीबग लॉगिंग चालू करा{ $line_break }

journal.cli.host.spl.service.spl.service.failed = spl सर्व्हिस अयशस्वी: { $class }

journal.cli.host.spl.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.start.help = वापर: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $line_break }जर्नल सिस्टमची स्थिती तपासा{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } पोर्ट (0 = उपलब्ध पोर्ट आपोआप निवडा){ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }मध्यरात्रीची दैनंदिन प्रोसेसिंग फेरी बंद करा{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $term_17 } सर्व्हर सुरू करू नका (डीबगिंगसाठी{ $line_break }{ $spaces_21 }स्वतः चालवा){ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_11 }खाजगी नेटवर्क रिले सुरू करू नका{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_8 }{ $term } वेब ॲप सुरू करू नका{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_6 }वेळापत्रक इंजिन सुरू करू नका किंवा चालवू नका{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_4 }थेट पॅरेंट प्रोसेस सुरू राहणे आवश्यक ठेवा{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_2 }नेहमीच्या जर्नल शोधाऐवजी हा पाथ जर्नलचे रूट म्हणून{ $line_break }{ $spaces_21 }वापरा.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }पेअर केलेल्या डिव्हाइसच्या मार्गाचा पोर्ट (डीफॉल्ट: 7657){ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_6 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_29 }{ $spaces_8 }डीबग लॉगिंग चालू करा{ $line_break }

journal.cli.host.start.usage = वापर: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.admission.wait.active = अलीकडील जर्नल ॲक्टिव्हिटी आढळल्याने { $brand } ची आणखी एक सुरुवात प्रतीक्षेत आहे.{ $break_line }ती प्रतीक्षा सुरू असताना ही सुरुवात पुढे गेली नाही.{ $break_line }थोडा वेळ थांबा आणि पुन्हा प्रयत्न करा.

journal.cli.host.supervisor.admission.wait.terminal = दुसऱ्या फेरीचा अलीकडील नियमित सिग्नल अजून आहे.{ $break_line }तो सिग्नल असताना solstone ॲप सुरू झाले नाही.{ $break_line }थोडा वेळ थांबा आणि पुन्हा प्रयत्न करा.

journal.cli.host.supervisor.admission.wait.unverifiable = सुरुवातीच्या स्थितीची पडताळणी होऊ शकली नाही.{ $break_line }थोडा वेळ थांबा आणि पुन्हा प्रयत्न करा.

journal.cli.host.supervisor.already.running = तुमचे जर्नल आधीच सुरू आहे.{ $break_line }{ $break_line }सुरू असलेल्या जर्नलमध्ये व्यत्यय येऊ नये म्हणून ही सुरुवात बाजूला राहिली. काहीही करण्याची गरज नाही.{ $break_line }

journal.cli.host.supervisor.binding.home = होम: { $error }

journal.cli.host.supervisor.binding.installation.root = इंस्टॉलेशन रूट: { $error }

journal.cli.host.supervisor.binding.journal.token = जर्नल टोकन: { $error }

journal.cli.host.supervisor.binding.owner.storage = मालक स्टोरेज: { $error }

journal.cli.host.supervisor.binding.root.token = रूट टोकन: { $error }

journal.cli.host.supervisor.binding.saved.binding = सेव्ह केलेली जोडणी: { $error }

journal.cli.host.supervisor.binding.unreadable = सेव्ह केलेली इंस्टॉलेशनची जोडणी लोड करता आली नाही

journal.cli.host.supervisor.help = वापर: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }{ $line_break }जर्नल सिस्टमची स्थिती तपासा{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } पोर्ट (0 = उपलब्ध पोर्ट आपोआप निवडा){ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }मध्यरात्रीची दैनंदिन प्रोसेसिंग फेरी बंद करा{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $term_17 } सर्व्हर सुरू करू नका (डीबगिंगसाठी{ $line_break }{ $spaces_21 }स्वतः चालवा){ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }खाजगी नेटवर्क रिले सुरू करू नका{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_8 }{ $term } वेब ॲप सुरू करू नका{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_6 }वेळापत्रक इंजिन सुरू करू नका किंवा चालवू नका{ $line_break }{ $spaces_2 }{ $option_24 }{ $spaces_2 }नेहमीच्या जर्नल शोधाऐवजी हा पाथ जर्नलचे रूट म्हणून{ $line_break }{ $spaces_21 }वापरा.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }पेअर केलेल्या डिव्हाइसच्या मार्गाचा पोर्ट (डीफॉल्ट: 7657){ $line_break }{ $spaces_2 }{ $option_27 }{ $spaces_6 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_8 }डीबग लॉगिंग चालू करा{ $line_break }

journal.cli.host.supervisor.journal.program.folder = पुन्हा इंस्टॉल किंवा अनइंस्टॉल केल्याने हे प्रोग्राम फोल्डर काढून टाकले जाते. याच्या बाहेर जर्नलचे स्थान निवडा. तुमचे जर्नल आधीच तिथे असल्यास, journal ॲप बंद करा. सेटअप पूर्ण झाला असल्यास, `{ $stop }` चालवा, मग `{ $uninstall }` चालवून ते यशस्वी होण्याची प्रतीक्षा करा. पुन्हा इंस्टॉल किंवा अनइंस्टॉल करण्यापूर्वी संपूर्ण जर्नल फोल्डर प्रोग्राम फोल्डरच्या बाहेर हलवा, आणि नंतर `{ $setup }` ने त्याचे नवीन स्थान निवडा ({ $path } च्या जागी नवीन स्थान द्या).

journal.cli.host.supervisor.journal.token.mismatch = या इंस्टॉलेशनची पडताळणी करता आली नाही.{ $line_break }ते तपासण्यासाठी `{ $setup }` चालवा. सेटअप यशस्वी झाल्यास पुन्हा प्रयत्न करा.{ $line_break }तपशील: सेव्ह केलेली इंस्टॉलेशनची जोडणी वेगळ्या जर्नलसाठी आहे

journal.cli.host.supervisor.lifecycle.redirect = { $supervisor } ही सर्व्हर लाँच करण्याची कमांड आहे (ती पोर्ट घेते). सुरू किंवा बंद करण्यासाठी { $service_verb } वापरा. तुम्हाला { $requested } म्हणायचे होते का?

journal.cli.host.supervisor.recovery.closing = ही सुरुवात पुढे जाऊ शकली नाही.{ $line_break }{ $line_break }मागील फेरी अजून बंद होत आहे. थोडा वेळ थांबा आणि पुन्हा प्रयत्न करा.{ $line_break }{ $line_break }तुमच्या आठवणी जशाच्या तशा आहेत.{ $line_break }

journal.cli.host.supervisor.recovery.coordinator.retirement.unverified = तपशील: हेल्पर प्रोसेस थांबली आहे याची खात्री करता आली नाही

journal.cli.host.supervisor.recovery.coordinator.stopped.before.ready = तपशील: हेल्पर प्रोसेस तयार होण्याआधीच थांबली

journal.cli.host.supervisor.recovery.identity.establishment = तपशील: हेल्पर प्रोसेस ओळखता आली नाही

journal.cli.host.supervisor.recovery.initial.admission.handshake = तपशील: हेल्पर प्रोसेसने वेळेत प्रतिसाद दिला नाही

journal.cli.host.supervisor.recovery.launch = तपशील: हेल्पर प्रोसेस सुरू करता आली नाही

journal.cli.host.supervisor.recovery.retry = ही सुरुवात पुढे जाऊ शकली नाही.{ $line_break }{ $line_break }थोडा वेळ थांबा आणि पुन्हा प्रयत्न करा.{ $line_break }{ $line_break }तुमच्या आठवणी जशाच्या तशा आहेत.{ $line_break }

journal.cli.host.supervisor.supervisor.runtime.unavailable = सुपरवायझर रनटाइम उपलब्ध नाही: { $error }

journal.cli.host.supervisor.supervisor.service.capture.unavailable = सुपरवायझर सर्व्हिसचे आउटपुट घेता येत नाही: { $error }

journal.cli.host.supervisor.usage = वापर: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.your.journal.can.t.start.because.another.account.on.this = तुमचे जर्नल सुरू होऊ शकत नाही कारण या कॉम्प्युटरवरील दुसरे खाते त्याचे जर्नल चालवत आहे. एका वेळी एका कॉम्प्युटरवर एकच जर्नल चालते, त्यामुळे त्या खात्याने स्वतःचे जर्नल थांबवल्यावर किंवा लॉग आउट केल्यावर तुमचे जर्नल सुरू होऊ शकेल.

journal.cli.host.supervisor.your.journal.can.t.start.because.port.on.this.computer = तुमचे जर्नल सुरू होऊ शकत नाही कारण या कॉम्प्युटरवरील पोर्ट { $port } आधीच वापरात आहे, बहुतेक दुसऱ्या खात्याखाली सुरू असलेल्या जर्नलमुळे. एका वेळी एका कॉम्प्युटरवर फक्त एकच जर्नल चालू शकते.

journal.cli.host.thinking.chatgpt.help = वापर: { $syntax }{ $line_break }{ $line_break }{ $term } साइन-इन, टोकन आणि मॉडेल कॅटलॉग व्यवस्थापित करा.{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_14 }ब्राउझर { $term_9 } ने { $term } मध्ये साइन इन करा{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_13 }साइन आउट करा आणि सक्रिय { $term } क्रेडेंशियलचा ॲक्सेस काढून घ्या{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_15 }सध्याची { $term } ओळख पडताळणी स्थिती दाखवा{ $line_break }{ $spaces_4 }{ $subcommand_14 }{ $spaces_15 }उपलब्ध { $term } मॉडेलची सूची दाखवा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.thinking.chatgpt.models.help = वापर: { $syntax }{ $line_break }{ $line_break }उपलब्ध { $term } मॉडेलची सूची दाखवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }जर्नलचे रूट{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }मशीनला वाचता येण्याजोगे { $term_11 } द्या{ $line_break }

journal.cli.host.thinking.chatgpt.models.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.help = वापर: { $syntax }{ $line_break }{ $line_break }ब्राउझर { $term_4 } ने { $term } मध्ये साइन इन करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_8 }जर्नलचे रूट{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }डीफॉल्ट ब्राउझर आपोआप उघडू नका{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.help = वापर: { $syntax }{ $line_break }{ $line_break }साइन आउट करा आणि सक्रिय { $term } क्रेडेंशियलचा ॲक्सेस काढून घ्या.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }जर्नलचे रूट{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_14 }साठवलेली क्रेडेंशियल फाइल आणि नावनोंदणी काढून टाका{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.status.help = वापर: { $syntax }{ $line_break }{ $line_break }सध्याची { $term } ओळख पडताळणी स्थिती दाखवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }जर्नलचे रूट{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }मशीनला वाचता येण्याजोगे { $term_11 } द्या{ $line_break }

journal.cli.host.thinking.chatgpt.status.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.thinking.credential.chatgpt.auth.server.temporarily.unavailable = { $literal_1 } ऑथ सर्व्हर तात्पुरता उपलब्ध नाही (429 किंवा 5xx)

journal.cli.host.thinking.credential.chatgpt.credential.store.busy = { $literal_1 } क्रेडेंशियल स्टोअर व्यस्त आहे

journal.cli.host.thinking.credential.chatgpt.request.was.by.auth = ऑथ सर्व्हरने { $literal_1 } विनंती नाकारली

journal.cli.host.thinking.credential.chatgpt.request.was.code = { $literal_1 } विनंती नाकारली: { $code }

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload = { $literal_1 } सर्व्हरने चुकीच्या स्वरूपातील पेलोड परत केले (गहाळ किंवा अवैध { $field })

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload.server.returned.malformed.payload = { $literal_1 } सर्व्हरने चुकीच्या स्वरूपातील पेलोड परत केले

journal.cli.host.thinking.credential.chatgpt.store.unavailable = तुमचे जर्नल आत्ता त्याचे { $literal_1 } साइन-इन उघडू शकत नाही. थोड्या वेळाने पुन्हा प्रयत्न करा. असेच होत राहिल्यास, या कॉम्प्युटरवरील की स्टोअर (जसे की linux वर कीरिंग) सुरू आणि अनलॉक आहे का ते तपासा.

journal.cli.host.thinking.credential.chatgpt.token.grant.was.received = सर्व्हरकडून { $literal_1 } टोकन परवानगी मिळाली पण ती डिस्कवर सेव्ह करता आली नाही

journal.cli.host.thinking.credential.i.o.during.credential.operation = क्रेडेंशियल क्रियेदरम्यान I/O त्रुटी: { $msg }

journal.cli.host.thinking.credential.network.communicating.with.chatgpt.auth = { $literal_1 } ऑथ सर्व्हरशी संवाद साधताना नेटवर्क त्रुटी

journal.cli.host.thinking.credential.path.credential.storage.unreadable.or = { $path }: क्रेडेंशियल स्टोरेज वाचता येत नाही किंवा खराब झाले आहे; '{ $literal_1 }' चालवा

journal.cli.host.thinking.credential.this.chatgpt.account.isn.t = हे { $literal_1 } खाते पात्र नाही

journal.cli.host.thinking.help = वापर: { $syntax }{ $line_break }{ $line_break }जर्नल विचारप्रक्रियेचा पर्याय निवडा किंवा { $term } ओळख पडताळणी व्यवस्थापित करा.{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_13 }विचारप्रक्रियेचा पर्याय सेट करा ({ $literal }, { $literal_10 } किंवा { $literal_11 }){ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_14 }{ $term } साइन-इन आणि टोकन व्यवस्थापित करा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.thinking.run.chatgpt.saved.unlogged = तुमचा बदल सेव्ह झाला, पण तुमच्या जर्नलला त्याची लॉग नोंद झाल्याची खात्री करता आली नाही.

journal.cli.host.thinking.run.chatgpt.sign.in.account.mismatch.run.thinking.chatgpt = खाते जुळत नाही: '{ $literal_1 }' चालवा

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.failed.outcome = { $literal_1 } साइन-इन अयशस्वी: { $outcome }

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.required.run = { $literal_2 } साइन-इन आवश्यक आहे: '{ $literal_1 }' चालवा

journal.cli.host.thinking.run.chatgpt.sign.in.signed.in.chatgpt.successfully = { $literal_1 } मध्ये साइन इन झाले.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt = { $literal_1 } मधून साइन आउट झाले.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt.complete.sign = { $literal_1 } मधून साइन आउट झाले.{ $line_break }साइन आउट पूर्ण करण्यासाठी, तुमच्या { $literal_1 } खाते सेटिंग्जमधून solstone डिस्कनेक्ट करा.

journal.cli.host.thinking.run.chatgpt.status.plan.usage.declined = प्लॅनचा वापर: नाकारला

journal.cli.host.thinking.run.chatgpt.status.status.not.signed.in = स्थिती: साइन इन केलेले नाही

journal.cli.host.thinking.run.chatgpt.status.status.signed.in = स्थिती: साइन इन केलेले आहे

journal.cli.host.thinking.set.lane.help = वापर: { $syntax }{ $line_break }{ $line_break }{ $literal } वापरत असलेला विचारप्रक्रियेचा पर्याय सेट करा.{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_24 }सक्रिय करायचा विचारप्रक्रियेचा पर्याय.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_3 }{ $argument } प्रदाता: { $literal_12 }, { $literal_13 }, { $literal_14 }, { $literal_15 } किंवा { $literal_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }क्लाउड { $argument } मॉडेलचे नाव{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_8 }जर्नलचे रूट{ $line_break }

journal.cli.host.thinking.set.lane.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.thinking.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.top.failure = { $command_solstone_journal } top: { $error }

journal.cli.host.top.help = वापर: { $syntax }{ $line_break }{ $line_break }सर्व्हिस, माहिती घेणे, टास्क आणि मेंदू यांची इंटरॅक्टिव्ह ॲक्टिव्हिटी दाखवा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }सविस्तर आउटपुट चालू करा{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }डीबग आउटपुट चालू करा{ $line_break }

journal.cli.host.top.usage = वापर: { $syntax }{ $line_break }

journal.cli.host.up.help = वापर: { $syntax }{ $line_break }{ $line_break }इंस्टॉल केलेली जर्नल सर्व्हिस सुरू नसल्यास ती सुरू करा, मग ती तयार होईपर्यंत प्रतीक्षा करा.{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }

journal.cli.host.usage.commands = वापर:{ $line_break }{ $commands }

journal.cli.host.warm.development = GAP म्हणजे डेव्हलपमेंट मांडणीतील शेजारची फाइल जी बिल्ड केलेली नाही आणि त्यामुळे तपासलेली नाही; ती नावाने कळवली जाते पण warm अयशस्वी करत नाही.

journal.cli.host.warm.inventory = होस्ट maturin { $bindings } पॅकेजिंगमध्ये जाहीर केलेल्या { $count } नेटिव्ह बायनरी फाइल warm तपासते.

journal.cli.host.warm.linux.dynamic = Linux वर { $solstone_core_speakers_analyze } आणि { $solstone_core_vad_analyze } बंडल केलेले { $onnx } डायनॅमिकपणे लोड करतात, आणि { $solstone_core_vulkan_probe } होस्ट { $vulkan } लोडर डायनॅमिकपणे लोड करते. warm त्यांच्या लोडरची शोधणी आणि सुरुवात दोन्ही सिद्ध करते. येथे { $solstone_core_describe } स्टॅटिक किंवा डायनॅमिक असल्याचे निश्चित केले जात नाही; wheel पडताळणी फक्त डायनॅमिकपणे लिंक केलेल्या { $ffmpeg } ला प्रतिबंध करते.

journal.cli.host.warm.linux.static = Linux वर { $solstone_core }, { $solstone_core_journal }, { $solstone_retention }, { $solstone_core_sol } आणि { $solstone_core_depict } हे स्टॅटिकपणे लिंक केलेले musl आहेत. ते सुरू होतात आणि स्वतःच्या कोडपर्यंत पोहोचतात हे warm सिद्ध करते; येथे डायनॅमिक लोडर शोधणी सिद्ध करण्याची गरज नाही.

journal.cli.host.warm.mac = macOS वर प्रत्येक Mach-O { $library } शी लिंक होते. हा गुणधर्म रिकामा नाही पण Linux पेक्षा वेगळा आहे: warm तिथे साइनिंग, क्वारंटाइन आणि { $dyld } त्रुटी समोर आणते.

journal.cli.host.warm.platforms = प्लॅटफॉर्म-मर्यादित warm ओळी: { $rows }. त्या या होस्टला लागू नसताना NOT APPLICABLE कळवतात आणि warm अयशस्वी करत नाहीत.

journal.cli.host.warm.repair.development = { $space_2 }दुरुस्ती: कॉन्फिगर केलेल्या डेव्हलपमेंट वातावरणात हे क्रेट बिल्ड करा.

journal.cli.host.warm.repair.execution = { $space_2 }दुरुस्ती: कळवलेली होस्ट अंमलबजावणीची त्रुटी दुरुस्त करा, मग गरज असल्यास संबंधित होस्ट टूल पुन्हा इंस्टॉल करा.

journal.cli.host.warm.repair.missing = { $space_2 }दुरुस्ती: हे वातावरण तयार केलेल्या इंस्टॉलर प्रकाराने संबंधित होस्ट टूल पुन्हा इंस्टॉल किंवा अपग्रेड करा.

journal.cli.host.warm.repair.platform = { $space_2 }दुरुस्ती: या प्लॅटफॉर्मवर दुरुस्तीची गरज नाही.

journal.cli.host.warm.row.development = GAP { $binary }: डेव्हलपमेंट एक्झिक्युटेबल फाइलशेजारी { $path } नाही

journal.cli.host.warm.row.executable = लोड होऊ शकले नाही { $binary }: सध्याची एक्झिक्युटेबल फाइल शोधून काढता येत नाही: { $error }

journal.cli.host.warm.row.exit = चालले { $binary }: एक्झिट { $code } परत केले

journal.cli.host.warm.row.library = लोड होऊ शकले नाही { $binary }: शेअर केलेली लायब्ररी { $library } लोड करता आली नाही

journal.cli.host.warm.row.missing = नाही { $binary }: सुरू असलेल्या एक्झिक्युटेबल फाइलशेजारी { $path } नाही

journal.cli.host.warm.row.no.code = लोड होऊ शकले नाही { $binary }: एक्झिट कोडशिवाय बंद झाले

journal.cli.host.warm.row.platform = लागू नाही { $binary }: फक्त Linux साठी असलेली बायनरी या प्लॅटफॉर्मवर लागू नाही

journal.cli.host.warm.row.signal = लोड होऊ शकले नाही { $binary }: सिग्नल { $signal } ने बंद झाले

journal.cli.host.warm.row.spawn = लोड होऊ शकले नाही { $binary }: { $path } सुरू करता आले नाही: { $error }

journal.cli.host.warm.summary = { $quantity ->
    [one] सारांश: { $ran } चालले, { $missing } नाहीत, { $cannot_load } लोड होऊ शकले नाहीत, { $gaps } खंड, { $not_applicable } लागू नाहीत.
   *[other] सारांश: { $ran } चालले, { $missing } नाहीत, { $cannot_load } लोड होऊ शकले नाहीत, { $gaps } खंड, { $not_applicable } लागू नाहीत.
}

journal.cli.host.warm.unresolved = { $space_2 }शोधून काढता न आलेली लायब्ररी: { $library }

journal.cli.host.windows.service.adopted.installation.has.no.journal.path = हस्तांतरित केलेल्या इंस्टॉलेशनला जर्नल पाथ नाही

journal.cli.host.windows.service.background.service.is.not.installed = बॅकग्राउंड सर्व्हिस इंस्टॉल केलेली नाही

journal.cli.host.windows.service.background.service.stopped = बॅकग्राउंड सर्व्हिस थांबली

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.changed.run = तुमच्या जर्नलसाठीचा बॅकग्राउंड सपोर्ट बदलता आला नाही.{ $break_line }ते तपासण्यासाठी `{ $command_solstone_journal_service_status }` चालवा.{ $break_line }तपशील: { $reason }

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.checked.try = तुमच्या जर्नलसाठीचा बॅकग्राउंड सपोर्ट तपासता आला नाही.{ $break_line }थोड्या वेळाने पुन्हा प्रयत्न करा. पुन्हा अयशस्वी झाल्यास, सपोर्ट विनंतीमध्ये खालील तपशील समाविष्ट करा.{ $break_line }तपशील: { $reason }

journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range = अनइंस्टॉलआधीची वेळ मर्यादा श्रेणीच्या बाहेर आहे

journal.cli.host.windows.service.cannot.identify.one.running.service.task = एकच सुरू असलेली सर्व्हिस टास्क ओळखता येत नाही

journal.cli.host.windows.service.cannot.resolve.task.artifact.directory = टास्कच्या तयार झालेल्या फाइलची डिरेक्टरी शोधून काढता येत नाही

journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity = पूर्णपणे अनइंस्टॉल करण्यासाठी हस्तांतरित केलेली इंस्टॉलेशन ओळख आवश्यक आहे

journal.cli.host.windows.service.could.not.clear.prior.update.intent = आधीची अपडेट विनंती काढून टाकता आली नाही: { $error }

journal.cli.host.windows.service.could.not.clear.windows.sign.in.resume = { $literal_windows } साइन-इनवर पुन्हा सुरू होण्याची व्यवस्था काढून टाकता आली नाही: { $error }

journal.cli.host.windows.service.could.not.consume.update.intent = अपडेट विनंती वापरता आली नाही: { $error }

journal.cli.host.windows.service.could.not.inspect.current.executable = सध्याची एक्झिक्युटेबल फाइल तपासता आली नाही: { $error }

journal.cli.host.windows.service.could.not.load.installation.binding = इंस्टॉलेशनची जोडणी लोड करता आली नाही: { $error }

journal.cli.host.windows.service.could.not.locate.owner.base = तुमची होम डिरेक्टरी सापडली नाही: { $error }

journal.cli.host.windows.service.could.not.prepare.windows.sign.in.resume = { $literal_windows } साइन-इनवर पुन्हा सुरू होण्याची व्यवस्था तयार करता आली नाही: { $error }

journal.cli.host.windows.service.could.not.read.update.intent.record = अपडेट विनंतीची नोंद वाचता आली नाही: { $error }

journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory = एक्झिक्युटेबल डिरेक्टरीवरून ओळख रूट शोधून काढता आले नाही

journal.cli.host.windows.service.could.not.resolve.root.token = रूट टोकन शोधून काढता आले नाही: { $error }

journal.cli.host.windows.service.could.not.resolve.uninstall.root = अनइंस्टॉल रूट शोधून काढता आले नाही

journal.cli.host.windows.service.could.not.retrieve.user.sid = युजर { $literal_sid } मिळवता आला नाही: { $error }

journal.cli.host.windows.service.could.not.write.update.intent.record = अपडेट विनंतीची नोंद लिहिता आली नाही: { $error }

journal.cli.host.windows.service.direct.worker.stop.request.direct.worker.observation = थेट-वर्कर थांबवण्याची विनंती: { $termination }; थेट-वर्करबाबत आढळलेले: { $observed }

journal.cli.host.windows.service.error.invalid.port = त्रुटी: अवैध पोर्ट '{ $port }'

journal.cli.host.windows.service.installation.identity.census.is.unreadable = इंस्टॉलेशन ओळख मोजणी वाचता येत नाही

journal.cli.host.windows.service.installation.provider.location.is.unavailable = इंस्टॉलेशन प्रदाता स्थान उपलब्ध नाही

journal.cli.host.windows.service.installed.command.contains.invalid.text = इंस्टॉल केलेल्या कमांडमध्ये अवैध मजकूर आहे

journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback = इंस्टॉल केलेल्या टास्कची कृती पुन्हा वाचलेल्या मजकुराशी जुळली नाही

journal.cli.host.windows.service.is.registered.expected = { $registered } नोंदलेले आहे, { $expected } अपेक्षित होते

journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal = हे जर्नलच्या वेगळ्या इंस्टॉलेशनशी संबंधित आहे

journal.cli.host.windows.service.it.is.registered.to.another.account = ते दुसऱ्या खात्याकडे नोंदलेले आहे

journal.cli.host.windows.service.it.runs.the.journal.at.expected = ते { $registered } येथील जर्नल चालवते, { $journal } अपेक्षित होते

journal.cli.host.windows.service.journal = जर्नल: { $error }

journal.cli.host.windows.service.journal.path.contains.invalid.text = जर्नलच्या पाथमध्ये अवैध मजकूर आहे

journal.cli.host.windows.service.native.process.birth.changed = नेटिव्ह प्रोसेस सुरू झाल्याची ओळख बदलली

journal.cli.host.windows.service.native.process.birth.is.missing = नेटिव्ह प्रोसेस सुरू झाल्याची ओळख नाही

journal.cli.host.windows.service.native.process.pid.is.invalid = नेटिव्ह प्रोसेस PID अवैध आहे

journal.cli.host.windows.service.native.windows.directory.is.unavailable = नेटिव्ह { $literal_windows } डिरेक्टरी उपलब्ध नाही

journal.cli.host.windows.service.no.reason = windows ने कोणतेही कारण दिले नाही.

journal.cli.host.windows.service.scheduler.returned.no.task.run.instance = शेड्युलरने टास्कच्या फेरीचा कोणताही इन्स्टन्स परत केला नाही

journal.cli.host.windows.service.scheduler.rpc.may.have.changed.state.re.inspection.required = { $reason }; { $observation }; शेड्युलर RPC ने स्थिती बदलली असू शकते; पुन्हा तपासणी आवश्यक

journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding = निवडलेले जर्नल सेव्ह केलेल्या इंस्टॉलेशनच्या जोडणीपेक्षा वेगळे आहे

journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified = सर्व्हिस अनपेक्षितपणे बंद पडली; साफसफाई पडताळलेली नाही

journal.cli.host.windows.service.service.forwarder.admission.is.invalid = सर्व्हिस फॉरवर्डर स्वीकारण्याची तपासणी अवैध आहे

journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding = सर्व्हिस इंस्टॉलेशन संरक्षक तपासणी सेव्ह केलेल्या जोडणीपेक्षा वेगळी आहे

journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity = सर्व्हिसच्या तयारीला नेमकी नेटिव्ह ओळख नाही

journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission = सर्व्हिसच्या तयारीकडे इंस्टॉल केलेला फॉरवर्डर स्वीकारण्याची तपासणी नाही

journal.cli.host.windows.service.service.readiness.identity.changed = सर्व्हिसच्या तयारीची ओळख बदलली

journal.cli.host.windows.service.service.run.exited.during.admission = स्वीकारण्याच्या तपासणीदरम्यान सर्व्हिसची फेरी बंद पडली

journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder = सर्व्हिस शेड्युलर इन्स्टन्स त्याच्या स्वीकारलेल्या फॉरवर्डरशी जुळत नाही

journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified = सर्व्हिस थांबवण्याची वेळ मर्यादा संपली; साफसफाई पडताळलेली नाही

journal.cli.host.windows.service.service.task.changed.during.run.admission = फेरी स्वीकारण्याच्या तपासणीदरम्यान सर्व्हिस टास्क बदलली

journal.cli.host.windows.service.service.task.changed.during.start = सुरू करताना सर्व्हिस टास्क बदलली

journal.cli.host.windows.service.service.task.changed.during.stop = थांबवताना सर्व्हिस टास्क बदलली

journal.cli.host.windows.service.service.task.changed.while.recording.its.state = स्थितीची नोंद करताना सर्व्हिस टास्क बदलली

journal.cli.host.windows.service.service.task.deletion.was.not.observed = सर्व्हिस टास्क हटवली गेल्याचे आढळले नाही

journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding = सर्व्हिस टास्क सध्याच्या इंस्टॉलेशनच्या जोडणीपेक्षा वेगळी आहे

journal.cli.host.windows.service.service.task.instance.changed.during.stop = थांबवताना सर्व्हिस टास्क इन्स्टन्स बदलला

journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles = नेटिव्ह handle ठेवताना सर्व्हिस टास्क इन्स्टन्स बदलला

journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be = सर्व्हिस टास्क नाही आणि तिच्या फॉरवर्डरच्या साफसफाईची पडताळणी करता येत नाही

journal.cli.host.windows.service.service.task.is.not.installed = सर्व्हिस टास्क इंस्टॉल केलेली नाही

journal.cli.host.windows.service.stop.before.switching = दुसऱ्या फोल्डरवर जाण्याआधी तुमचे जर्नल थांबवा

journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you = थांबले: तुम्ही पुन्हा साइन इन कराल तेव्हा तुमच्या जर्नलचा बॅकग्राउंड सपोर्ट पुन्हा सुरू होईल.

journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you = थांबले: तुम्ही तो सुरू करेपर्यंत किंवा journal ॲप उघडेपर्यंत तुमच्या जर्नलचा बॅकग्राउंड सपोर्ट बंद राहील.

journal.cli.host.windows.service.supervisor.readiness.not.ready = सुपरवायझर तयारी: तयार नाही

journal.cli.host.windows.service.supervisor.readiness.ready = सुपरवायझर तयारी: तयार

journal.cli.host.windows.service.switch.changed = बदल सुरू असताना तुमच्या जर्नलच्या फोल्डर सेटिंग्ज बदलल्या. पुन्हा प्रयत्न करण्यापूर्वी कोणते फोल्डर वापरायचे आहे ते तपासा.

journal.cli.host.windows.service.switch.check.folder = { $previous } वरून { $target } वर गेल्याची खात्री करता आली नाही. कोणते फोल्डर वापरायचे आहे ते तपासा, मग ते पुन्हा निवडा. ते शक्य नसल्यास सपोर्टशी संपर्क साधा.

journal.cli.host.windows.service.switch.config.unreadable = सेव्ह केलेल्या जर्नल सेटिंग्ज वाचता आल्या नाहीत: { $error }

journal.cli.host.windows.service.switch.folder.missing = ते जर्नल फोल्डर तिथे नाही

journal.cli.host.windows.service.switch.folder.unwritable = windows तुम्हाला { $path } मध्ये फाइल सेव्ह करू देत नाही, त्यामुळे तिथे जर्नल चालू शकत नाही. तुम्ही अजूनही { $current } मधील जर्नलवर आहात. त्या फोल्डरमध्ये फाइल सेव्ह करण्याची परवानगी घ्या आणि पुन्हा प्रयत्न करा.

journal.cli.host.windows.service.switch.restart = { $target } मधील जर्नल अजून थांबलेले नाही. फोल्डर बदलण्यापूर्वी तुमचा कॉम्प्युटर रीस्टार्ट करा.

journal.cli.host.windows.service.switch.returned.not.started = { $target } मधील जर्नल सुरू झाले नाही, त्यामुळे तुम्ही { $previous } मधील जर्नलवर परत आला आहात, पण तेही सुरू झाले नाही. एक मिनिट थांबा, मग तुमचे जर्नल सुरू करा.

journal.cli.host.windows.service.switch.returned.running = { $target } मधील जर्नल सुरू झाले नाही, त्यामुळे तुम्ही { $previous } मधील जर्नलवर परत आला आहात आणि ते सुरू आहे.

journal.cli.host.windows.service.switch.returned.stopped = { $target } मधील जर्नल सुरू झाले नाही, त्यामुळे तुम्ही { $previous } मधील जर्नलवर परत आला आहात. बदलण्यापूर्वी जसे ते थांबलेले होते, तसेच ते अजूनही थांबलेले आहे.

journal.cli.host.windows.service.switch.rollback.failed = तुमचे जर्नल कोणते फोल्डर वापरते याची खात्री करता आली नाही ({ $error })

journal.cli.host.windows.service.switch.stayed = तुमचे जर्नल अजूनही { $target } वर सेट आहे. तुम्हाला { $previous } वर परत जायचे असल्यास, काही मिनिटे थांबा आणि पुन्हा परत जाण्याचा प्रयत्न करा.

journal.cli.host.windows.service.systemroot.is.unavailable = SystemRoot उपलब्ध नाही

journal.cli.host.windows.service.task = टास्क: { $task }

journal.cli.host.windows.service.task.control.deadline.elapsed.before.spawn = सुरू करण्यापूर्वीच टास्क नियंत्रण वेळ मर्यादा संपली

journal.cli.host.windows.service.task.control.exchange.failed = टास्क नियंत्रण देवाणघेवाण अयशस्वी: { $error }

journal.cli.host.windows.service.task.control.exchange.failed.worker.channel.closed = टास्क नियंत्रण देवाणघेवाण अयशस्वी: वर्कर चॅनल बंद झाले

journal.cli.host.windows.service.task.control.exchange.timed.out = टास्क नियंत्रण देवाणघेवाणीची वेळ संपली

journal.cli.host.windows.service.task.control.input.exceeds.its.byte.limit = टास्क नियंत्रण इनपुट त्याच्या बाइट मर्यादेपेक्षा मोठे आहे

journal.cli.host.windows.service.task.control.output.exceeds.its.byte.limit = टास्क नियंत्रण आउटपुट त्याच्या बाइट मर्यादेपेक्षा मोठे आहे

journal.cli.host.windows.service.task.control.spawn.failed = टास्क नियंत्रण सुरू करता आले नाही: { $error }

journal.cli.host.windows.service.task.control.stdio.missing = टास्क नियंत्रण stdio नाही

journal.cli.host.windows.service.task.control.worker.exited = टास्क नियंत्रण वर्कर बंद पडला

journal.cli.host.windows.service.task.operation.returned.inconsistent.evidence = टास्क क्रियेने विसंगत पुरावा परत केला

journal.cli.host.windows.service.task.operation.returned.invalid.json = टास्क क्रियेने अवैध { $literal_json } परत केले

journal.cli.host.windows.service.task.profile.unconfirmed = सेव्ह केलेल्या सर्व्हिस टास्क प्रोफाइलची खात्री करता आली नाही

journal.cli.host.windows.service.task.request.is.not.a.json.object = टास्क विनंती हा { $literal_json } ऑब्जेक्ट नाही

journal.cli.host.windows.service.task.xml.readback.missing = टास्कचे पुन्हा वाचलेले XML नाही

journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable = इंस्टॉल केलेली solstone.exe फाइल नाही

journal.cli.host.windows.service.the.registered.task.has.no.readable.definition = नोंदलेल्या टास्कची वाचता येण्याजोगी व्याख्या नाही

journal.cli.host.windows.service.update.intent.record.is.invalid = अपडेट विनंतीची नोंद अवैध आहे

journal.cli.host.windows.service.windows.run.key.was.not.opened = { $literal_windows } Run की उघडली गेली नाही

journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text = windows सर्व्हिस कृतीमध्ये Unicode नसलेला मजकूर आहे

journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding = windows सर्व्हिस कृती सेव्ह केलेल्या पूर्ण जोडणीपेक्षा वेगळी आहे

journal.cli.host.windows.service.windows.service.binding.unavailable = windows सर्व्हिसची जोडणी उपलब्ध नाही

journal.cli.host.windows.service.windows.sign.in.resume.command.exceeds.the.run.key.limit = { $literal_windows } साइन-इनवर पुन्हा सुरू करण्याची कमांड Run कीच्या मर्यादेपेक्षा मोठी आहे किंवा तिचा पाथ अवैध आहे

journal.cli.host.windows.service.windows.sign.in.resume.failed.windows.error = { $literal_windows } साइन-इनवर पुन्हा सुरू होण्याची व्यवस्था: { $action } अयशस्वी ({ $literal_windows } त्रुटी { $code })

journal.cli.host.windows.service.windows.sign.in.resume.registry.readback.differed = { $literal_windows } साइन-इनवर पुन्हा सुरू करण्याची रजिस्ट्री पुन्हा वाचताना वेगळी आढळली

journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can = तुमच्या जर्नलने तयार असल्याचे कळवले नाही, त्यामुळे सुरुवात झाल्याची खात्री करता येत नाही. कारण पाहण्यासाठी `{ $command_solstone_journal_service } logs` चालवा

journal.cli.host.windows.service.your.journal.is.ready = तुमचे जर्नल तयार आहे

journal.cli.share.activities = { $day } साठी { $facet } ॲक्टिव्हिटी वाचता आल्या नाहीत: { $detail }

journal.cli.share.activity.missing = { $day } रोजी { $facet } मध्ये '{ $activity }' ॲक्टिव्हिटी नाही

journal.cli.share.activity.unmatched = '{ $activity }' ॲक्टिव्हिटी { $person } यांच्याशी जुळत नाही

journal.cli.share.facets = पैलूंची सूची मिळवता आली नाही: { $detail }

journal.cli.share.failure = { $command }: { $detail }

journal.cli.share.help.match = वापर: { $syntax }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }घटक ID, किंवा एखाद्या व्यक्तीचे एकमेव नाव किंवा उपनाम{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }वाचण्यासाठीचा दिवस{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }फक्त हा पैलू (डीफॉल्ट: सर्व पैलू)

journal.cli.share.help.package = वापर: { $syntax }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }घटक ID, किंवा एखाद्या व्यक्तीचे एकमेव नाव किंवा उपनाम{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }ॲक्टिव्हिटीचा दिवस{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }ॲक्टिव्हिटीचा पैलू{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_5 }ॲक्टिव्हिटी ID

journal.cli.share.help.root = वापर: { $syntax }{ $line_break }{ $line_break }लिंक केलेल्या व्यक्तीसोबत शेअर केलेल्या ॲक्टिव्हिटी शोधा आणि काय शेअर केले जाईल त्याचा प्रीव्ह्यू पहा.{ $line_break }दोन्ही उप-कमांड फक्त जर्नल वाचतात.{ $line_break }{ $line_break }कमांड:{ $line_break }{ $match_command }दिवसातील ज्या ॲक्टिव्हिटी व्यक्तीशी जुळतात त्यांची सूची द्या, प्रत्येक ओळीवर एक { $json }{ $line_break }{ $package_command }जुळणाऱ्या एका ॲक्टिव्हिटीसाठी मर्यादित सारांश पॅकेज प्रिंट करा

journal.cli.share.parse.argument = { $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट '{ $argument }'

journal.cli.share.parse.duplicate = { $command }: त्रुटी: { $flag } एकापेक्षा जास्त वेळा दिले आहे

journal.cli.share.parse.encoding = { $command }: त्रुटी: आर्ग्युमेंट वैध { $encoding } असणे आवश्यक आहे

journal.cli.share.parse.missing = { $command }: त्रुटी: उप-कमांड आवश्यक आहे

journal.cli.share.parse.required = { $command }: त्रुटी: { $option } आवश्यक आहे

journal.cli.share.parse.unknown = { $command }: त्रुटी: अज्ञात उप-कमांड '{ $argument }'

journal.cli.share.parse.value = { $command }: त्रुटी: { $flag } साठी मूल्य आवश्यक आहे

journal.cli.share.provider.activity.unavailable = ॲक्टिव्हिटी सारांश उपलब्ध नाही: { $detail }

journal.cli.share.provider.child.cleanup = { $primary } (साफसफाई: { $cleanup })

journal.cli.share.provider.child.exit = एक्झिट { $code }

journal.cli.share.provider.child.exit.signal = एक्झिट { $code } सिग्नल { $signal }

journal.cli.share.provider.child.invalid = अवैध चाइल्ड प्रतिसाद ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process = प्रोसेस I/O अयशस्वी: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process.cleanup = प्रोसेस I/O अयशस्वी: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }; { $cleanup_field }{ $cleanup }

journal.cli.share.provider.child.protocol = प्रोटोकॉल { $reason } ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.signal = सिग्नल { $signal }

journal.cli.share.provider.child.status.unknown = स्थिती अज्ञात

journal.cli.share.provider.child.truncated = { $bytes } [कापले]

journal.cli.share.provider.child.unavailable = उपलब्ध नाही

journal.cli.share.provider.child.unexpected = अनपेक्षित चाइल्ड ({ $status }); { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.entities.read = घटक वाचता आले नाहीत: { $detail }

journal.cli.share.provider.entity.invalid = जर्नल घटक { $entity } लोड करता आला नाही: { $detail }

journal.cli.share.provider.matching = { $entity } साठी { $facet }/{ $day }/{ $activity } जुळवत आहे

journal.cli.share.provider.model.unconfigured = अजून कोणतेही मॉडेल निवडलेले नाही. विचारप्रक्रिया पेजमध्ये निवडा.

journal.cli.share.provider.person.absent = या जर्नलमध्ये '{ $query }' नावाची कोणतीही व्यक्ती नाही

journal.cli.share.provider.person.ambiguous = '{ $query }' हे एकापेक्षा जास्त व्यक्तींचे नाव आहे ({ $people }); घटक ID वापरा

journal.cli.share.provider.presence.unavailable = उपस्थिती तपासणी उपलब्ध नाही: { $detail }

journal.cli.share.provider.segment.unavailable = भागाचा सारांश उपलब्ध नाही: { $detail }

journal.cli.share.provider.talent.invalid = '{ $talent }' प्रोसेसिंग मॉड्यूलने अवैध { $json } परत केले: { $error }

journal.cli.share.provider.talent.prepare = '{ $talent }' प्रोसेसिंग मॉड्यूल: { $detail }

journal.cli.share.provider.talent.timeout.numeric = '{ $talent }' कॉन्फिगरेशनने संख्या नसलेले { $timeout_s_field } जाहीर केले आहे

journal.cli.share.provider.talent.timeout.range = '{ $talent }' कॉन्फिगरेशनने सपोर्ट नसलेल्या श्रेणीतील { $timeout_s_field } जाहीर केले आहे

journal.cli.share.provider.talent.tokens = '{ $talent }' प्रोसेसिंग मॉड्यूलने { $max_output_tokens_field } जाहीर केलेले नाही

journal.cli.share.provider.talent.type = सपोर्ट नसलेला प्रोसेसिंग मॉड्यूल प्रकार: { $kind }

journal.cli.share.provider.talent.unfinished = '{ $talent }' प्रोसेसिंग मॉड्यूल पूर्ण झाले नाही: { $outcome }

journal.cli.share.startup.failed = { $command } अयशस्वी: { $detail }

journal.cli.share.startup.runtime.current = वर्कर एक्झिक्युटेबल फाइल शोधून काढता आली नाही: { $error }

journal.cli.share.startup.runtime.parent = वर्कर एक्झिक्युटेबल फाइलला वरची डिरेक्टरी नाही: { $path }

journal.cli.share.startup.runtime.root = एक्झिक्युटेबल डिरेक्टरीवरून इंस्टॉलेशन रूट शोधून काढता आले नाही: { $path }

journal.cli.share.startup.sibling.missing = { $command } अयशस्वी: शेजारची एक्झिक्युटेबल फाइल { $path } सापडली नाही

journal.cli.share.startup.sibling.parent = { $command } अयशस्वी: सध्याच्या एक्झिक्युटेबल फाइलला वरची डिरेक्टरी नाही

journal.cli.share.transport.child.inspect = थांबवण्याआधी चाइल्ड प्रोसेस तपासणे: { $detail }

journal.cli.share.transport.child.reap = संपलेली चाइल्ड प्रोसेस साफ करणे: { $detail }

journal.cli.share.transport.child.retry = संपलेली चाइल्ड प्रोसेस पुन्हा साफ करणे: { $detail }

journal.cli.share.transport.child.terminate = चाइल्ड प्रोसेस बंद करणे: { $detail }

journal.cli.share.transport.collector = { $pipe } कलेक्टर: { $detail }

journal.cli.share.transport.collector.panic = { $pipe } कलेक्टर: थ्रेड panic झाला

journal.cli.share.transport.field.array = { $field } हा ॲरे किंवा null असणे आवश्यक आहे

journal.cli.share.transport.field.boolean = { $field } हे बूलियन असणे आवश्यक आहे

journal.cli.share.transport.field.optional = { $field } ही स्ट्रिंग किंवा null असणे आवश्यक आहे

journal.cli.share.transport.field.string = { $field } ही स्ट्रिंग असणे आवश्यक आहे

journal.cli.share.transport.field.strings = { $field } मध्ये फक्त स्ट्रिंग असणे आवश्यक आहे

journal.cli.share.transport.object = नोंद हा { $json } ऑब्जेक्ट असणे आवश्यक आहे

journal.cli.share.transport.outcome = प्रतिसादाच्या निकालाला सपोर्ट नाही

journal.cli.share.transport.pipe.missing = वायर { $pipe } उपलब्ध नाही

journal.cli.share.transport.request.empty = { $contents } रिकामे असू नये

journal.cli.share.transport.request.overflow = { $overflow } साठी आशयाचा पहिला भाग टेक्स्ट असणे आवश्यक आहे

journal.cli.share.transport.schema = नोंदीच्या स्कीमाला सपोर्ट नाही

journal.cli.share.transport.stdout.limit = { $stdout } { $limit } बाइटवर कापले

journal.cli.share.transport.usage = { $usage } आवश्यक आहे

journal.cli.share.transport.worker.channel = पाइप वर्कर पूर्णता चॅनल: { $detail }

journal.cli.share.transport.worker.join = { $pipe } वर्कर जॉइन: थ्रेड panic झाला

journal.cli.share.transport.worker.start = { $pipe } वर्कर सुरू करणे: { $detail }

journal.cli.share.transport.writer = { $stdin } रायटर: { $detail }

journal.cli.share.transport.writer.panic = { $stdin } रायटर: थ्रेड panic झाला

journal.cli.share.usage.match = वापर: { $syntax }

journal.cli.share.usage.package = वापर: { $syntax }

journal.cli.share.usage.root = वापर: { $syntax }

journal.cli.streams.arguments = वापर: { $syntax }{ $break }{ $command }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.streams.empty = कोणतीही स्ट्रीम सापडली नाही

journal.cli.streams.header.day = शेवटचा दिवस

journal.cli.streams.header.name = नाव

journal.cli.streams.header.segment = शेवटचा भाग

journal.cli.streams.header.sequence = क्रम

journal.cli.streams.header.type = प्रकार

journal.cli.streams.help = वापर: { $syntax }{ $paragraph }स्ट्रीमची ओळख तपासा आणि व्यवस्थापित करा{ $paragraph }पोझिशनल आर्ग्युमेंट:{ $break }{ $indent }{ $name_input }{ $name_space }तपासण्यासाठी स्ट्रीमचे नाव (सर्व स्ट्रीम पाहण्यासाठी रिकामे ठेवा){ $paragraph }पर्याय:{ $break }{ $indent }{ $help_input }{ $help_space }हा मदत संदेश दाखवून बाहेर पडा{ $break }{ $indent }{ $rebuild_input }{ $rebuild_space }प्रत्येक भागाच्या मार्करवरून स्ट्रीमची स्थिती पुन्हा तयार करा{ $break }{ $indent }{ $verbose_input }{ $verbose_space }सविस्तर आउटपुट चालू करा{ $break }{ $indent }{ $debug_input }{ $debug_space }डीबग लॉगिंग चालू करा

journal.cli.streams.inspect.malformed = { $path } स्ट्रीम वाचता आली नाही: नोंद चुकीच्या स्वरूपात आहे

journal.cli.streams.inspect.not.found = स्ट्रीम सापडली नाही: { $name }

journal.cli.streams.list.error = स्ट्रीमची सूची मिळवता आली नाही: { $error }

journal.cli.streams.marker.sequence = वाचता न येणारा मार्कर { $path }: अवैध क्रम क्रमांक

journal.cli.streams.marker.unreadable = वाचता न येणारा मार्कर { $path }: मार्कर वाचता आला नाही

journal.cli.streams.rebuild.empty = { $segment_quantity ->
    [one] कोणतीही स्ट्रीम सापडली नाही ({ $segments } भाग तपासला)
   *[other] कोणतीही स्ट्रीम सापडली नाही ({ $segments } भाग तपासले)
}

journal.cli.streams.rebuild.result = { $stream_quantity ->
    [one] { $segment_quantity ->
        [one] { $segments } भागातून { $streams } स्ट्रीम पुन्हा तयार केली:
       *[other] { $segments } भागांमधून { $streams } स्ट्रीम पुन्हा तयार केली:
    }
   *[other] { $segment_quantity ->
        [one] { $segments } भागातून { $streams } स्ट्रीम पुन्हा तयार केल्या:
       *[other] { $segments } भागांमधून { $streams } स्ट्रीम पुन्हा तयार केल्या:
    }
}

journal.cli.streams.record.malformed = स्ट्रीमची नोंद { $path } वाचता आली नाही: नोंद चुकीच्या स्वरूपात आहे

journal.cli.streams.repair.ahead = { $stream }: स्ट्रीमच्या स्थितीचा क्रम मार्करपेक्षा पुढे आहे; बदल केलेला नाही

journal.cli.streams.repair.locked = { $stream }: { $path } लॉक करता आले नाही; बदल केलेला नाही

journal.cli.streams.repair.malformed = { $stream }: { $path } येथे स्ट्रीमची नोंद चुकीच्या स्वरूपात आहे; बदल केलेला नाही

journal.cli.streams.repair.missing = { $stream }: { $path } येथे स्ट्रीमची नोंद नाही; बदल केलेला नाही

journal.cli.streams.repair.write.failed = { $stream }: { $path } साठी लिहिता आले नाही: एकाच वेळी पूर्ण बदल करता आला नाही

journal.cli.streams.segments.error = भागांची सूची मिळवता आली नाही: { $error }

journal.cli.streams.supervisor = जर्नल सुरू नाही. ते '{ $command }' ने सुरू करा आणि पुन्हा प्रयत्न करा.

journal.cli.talent.compose.facet.missing = '{ $facet }' पैलू सापडला नाही

journal.cli.talent.compose.prompt.path.has.no.parent = प्रोसेसिंग मॉड्यूल { $talent }: प्रॉम्प्टच्या पाथला वरची डिरेक्टरी नाही

journal.cli.talent.compose.prompt.path.is.missing = प्रोसेसिंग मॉड्यूल { $talent }: प्रॉम्प्टचा पाथ नाही

journal.cli.talent.compose.schema.directory.is.unavailable = प्रोसेसिंग मॉड्यूल { $talent }: स्कीमा डिरेक्टरी उपलब्ध नाही: { $error }

journal.cli.talent.compose.schema.file.could.not.be.read = प्रोसेसिंग मॉड्यूल { $talent }: स्कीमा फाइल वाचता आली नाही: { $error }

journal.cli.talent.compose.schema.file.is.not.a.valid.json.schema = प्रोसेसिंग मॉड्यूल { $talent }: स्कीमा फाइल वैध { $schema_format } नाही: { $path }

journal.cli.talent.compose.schema.file.is.not.valid.json = प्रोसेसिंग मॉड्यूल { $talent }: स्कीमा फाइल वैध { $json } नाही: { $path }

journal.cli.talent.compose.schema.file.not.found.cause = प्रोसेसिंग मॉड्यूल { $talent }: स्कीमा फाइल सापडली नाही: { $error }

journal.cli.talent.compose.schema.file.not.found.path = प्रोसेसिंग मॉड्यूल { $talent }: स्कीमा फाइल सापडली नाही: { $path }

journal.cli.talent.compose.schema.must.be.a.string.got = प्रोसेसिंग मॉड्यूल { $talent }: स्कीमा स्ट्रिंग असणे आवश्यक आहे, पण { $type_name } मिळाले: { $value }

journal.cli.talent.compose.schema.path.escapes.talent.directory = प्रोसेसिंग मॉड्यूल { $talent }: स्कीमाचा पाथ मॉड्यूल डिरेक्टरीच्या बाहेर जातो: { $path }

journal.cli.talent.compose.schema.path.must.be.relative = प्रोसेसिंग मॉड्यूल { $talent }: स्कीमाचा पाथ सापेक्ष असणे आवश्यक आहे: { $path }

journal.cli.talent.compose.schema.path.must.not.contain = प्रोसेसिंग मॉड्यूल { $talent }: स्कीमाच्या पाथमध्ये '..' असू नये: { $path }

journal.cli.talent.compose.settings = जर्नलचे कॉन्फिगरेशन वाचता आले नाही: { $detail }

journal.cli.talent.config.access.retired = '{ $talent }' प्रॉम्प्टने बंद केलेले { $access_tier } सेट केले आहे

journal.cli.talent.config.activities = ॲक्टिव्हिटीनुसार चालणाऱ्या '{ $talent }' प्रॉम्प्टमध्ये रिकामी नसलेली { $activities } सूची असणे आवश्यक आहे (जुळवायचे ॲक्टिव्हिटी प्रकार, किंवा सर्व प्रकारांसाठी { $all_types }).

journal.cli.talent.config.budget.invalid = '{ $talent }' प्रॉम्प्टमध्ये अवैध { $max_output_tokens } { $value } आहे. बंडल केलेल्या मॉडेलवर मोजलेला धन पूर्णांक अपेक्षित आहे.

journal.cli.talent.config.budget.required = '{ $talent }' प्रॉम्प्टमध्ये आवश्यक { $max_output_tokens } नाही. बंडल केलेल्या मॉडेलवर त्याचे सर्वात मोठे आउटपुट मोजा आणि त्याच्या 1.5 पट मूल्य 256 च्या पटीत वर करून जाहीर करा.

journal.cli.talent.config.budget.retired = '{ $talent }' प्रॉम्प्टने बंद केलेले { $thinking_budget } जाहीर केले आहे. विचारप्रक्रिया फक्त विचारप्रक्रिया पेजमध्ये, जर्नलच्या मालकांच्या स्वतःच्या मॉडेलसाठी सेट केली जाते.

journal.cli.talent.config.cwd.retired = '{ $talent }' प्रॉम्प्टने बंद केलेले { $cwd } सेट केले आहे

journal.cli.talent.config.frontmatter = { $path } मधून फ्रंटमॅटर पार्स करता आले नाही

journal.cli.talent.config.output.required = '{ $talent }' प्रॉम्प्टचा type={ $generate } आहे पण त्यात आवश्यक { $output } फील्ड नाही.

journal.cli.talent.config.priority = वेळापत्रकानुसार चालणाऱ्या '{ $talent }' प्रॉम्प्टमध्ये आवश्यक { $priority } फील्ड नाही. { $schedule } असलेल्या सर्व प्रॉम्प्टनी स्पष्ट प्राधान्यक्रम जाहीर करणे आवश्यक आहे.

journal.cli.talent.config.read = { $path } वाचता आले नाही: { $error }

journal.cli.talent.config.stat = { $path } ची स्थिती तपासता आली नाही: { $error }

journal.cli.talent.config.stem = प्रोसेसिंग मॉड्यूलच्या फाइलच्या नावात { $encoding } मूळ नाव नाही: { $path }

journal.cli.talent.config.type.invalid = '{ $talent }' प्रॉम्प्टमध्ये अवैध प्रकार { $value } आहे. { $generate } अपेक्षित आहे.

journal.cli.talent.config.type.required = '{ $talent }' प्रॉम्प्टमध्ये आउटपुट आहे पण त्यात आवश्यक { $type } फील्ड नाही.

journal.cli.talent.daily.accepted.response = स्वीकारलेला प्रतिसाद नाही

journal.cli.talent.daily.accepted.result = स्वीकारलेला दैनंदिन निकाल नाही

journal.cli.talent.daily.artifact.before = विसंगती: प्रॉम्प्टच्या तयारीनंतर आवश्यक तयार झालेली फाइल बदलली

journal.cli.talent.daily.artifact.changed = विसंगती: तयारीनंतर आवश्यक आउटपुट बदलले

journal.cli.talent.daily.artifact.snapshot = आवश्यक तयार झालेल्या फाइलचा गोठवलेला स्नॅपशॉट नाही

journal.cli.talent.daily.artifact.snapshot.invalid = तयार झालेल्या फाइलचा अवैध गोठवलेला स्नॅपशॉट: { $error }

journal.cli.talent.daily.attempt.day = दैनंदिन प्रयत्नाचा दिवस नाही

journal.cli.talent.daily.attempt.day.invalid = दैनंदिन प्रयत्नाचा अवैध दिवस

journal.cli.talent.daily.attempt.mismatch = दैनंदिन { $key } जुळत नाही

journal.cli.talent.daily.attempt.token = दैनंदिन प्रयत्नाचे टोकन नाही

journal.cli.talent.daily.commit.observer = घटक तथ्यांची स्थिती अपेक्षित आहे

journal.cli.talent.daily.commit.suggest = घटक सुचवलेल्या नावांची स्थिती अपेक्षित आहे

journal.cli.talent.daily.commit.text = मजकूर आउटपुट अपेक्षित आहे

journal.cli.talent.daily.facet.changed = विसंगती: प्रॉम्प्टच्या तयारीनंतर हा ज्या पैलूमध्ये आहे तो बदलला

journal.cli.talent.daily.facet.identity = गोठवलेल्या पैलूची ओळख नाही

journal.cli.talent.daily.facet.path = पैलू आउटपुटचा अवैध पाथ

journal.cli.talent.daily.maintenance.changed = विसंगती: प्रॉम्प्टच्या तयारीनंतर दैनंदिन वेळ बदलली

journal.cli.talent.daily.maintenance.output = अवैध देखभाल आउटपुट: { $error }

journal.cli.talent.daily.maintenance.primary = देखभाल आउटपुटमध्ये मुख्य मूल्य नाही

journal.cli.talent.daily.maintenance.snapshot = गोठवलेला दैनंदिन-वेळ स्नॅपशॉट नाही

journal.cli.talent.daily.observer.changed = विसंगती: प्रॉम्प्टच्या तयारीनंतर नोंद बदलली

journal.cli.talent.daily.observer.conflict = विसंगती: { $error }

journal.cli.talent.daily.observer.entity.gone = विसंगती: नोंदीशी संबंधित घटक नाहीसा झाला

journal.cli.talent.daily.observer.validation = प्रमाणीकरण: { $error }

journal.cli.talent.daily.output.outside = दैनंदिन आउटपुट जर्नलच्या बाहेर आहे

journal.cli.talent.daily.output.path = अवैध दैनंदिन आउटपुट पाथ

journal.cli.talent.daily.owner.alias.claimed = विसंगती: तयारीनंतर पुढील टप्प्यावर नेण्याचे उपनाम घेतले गेले

journal.cli.talent.daily.owner.alias.target.detached = विसंगती: उपनामाचे लक्ष्य आता जोडलेले नाही

journal.cli.talent.daily.owner.identity.blocked.facet = विसंगती: पुढील टप्प्यावर नेण्याचे नाव या पैलूमध्ये लपवले आहे

journal.cli.talent.daily.owner.identity.blocked.hidden = विसंगती: घटक लपवलेला आहे, त्यामुळे त्याची नावे बदलली नाहीत

journal.cli.talent.daily.owner.identity.blocked.identity = विसंगती: पुढील टप्प्यावर नेण्याची ओळख लपवलेली आहे

journal.cli.talent.daily.owner.identity.changed = विसंगती: तयारीनंतर पुढील टप्प्यावर नेलेली ओळख बदलली

journal.cli.talent.daily.owner.identity.deleted = विसंगती: तयारीनंतर पुढील टप्प्यावर नेलेली ओळख हटवली गेली

journal.cli.talent.daily.owner.identity.disappeared = विसंगती: पुढील टप्प्यावर नेलेली ओळख नाहीशी झाली

journal.cli.talent.daily.owner.identity.map.group.lost = विसंगती: पुढील टप्प्यावर नेलेले { $name } { $directory } शी जुळते, ज्याचा ओळख-मॅप गट हरवला आहे

journal.cli.talent.daily.owner.identity.merged = विसंगती: तयारीनंतर पुढील टप्प्यावर नेलेली ओळख एकत्र करून काढून टाकली गेली

journal.cli.talent.daily.owner.identity.moved = विसंगती: तयारीनंतर पुढील टप्प्यावर नेलेली ओळख हलवली गेली

journal.cli.talent.daily.owner.identity.unreadable = विसंगती: पुढील टप्प्यावर नेलेले { $name } घटक ID { $slug } तयार करते, ज्याची ओळख { $directory } वाचता येत नाही

journal.cli.talent.daily.owner.merge.proposals.changed = विसंगती: तयारीनंतर एकत्र करण्याचे प्रस्ताव बदलले

journal.cli.talent.daily.owner.name.matches.multiple = विसंगती: पुढील टप्प्यावर नेलेले { $name } नावानुसार { $count } ओळखींशी जुळते

journal.cli.talent.daily.owner.no.usable.entity.id = विसंगती: पुढील टप्प्यावर नेलेल्या { $name } कडे वापरण्याजोगा घटक ID नाही

journal.cli.talent.daily.owner.owning.facet.changed.absent = विसंगती: हा ज्या पैलूमध्ये आहे तो आता अस्तित्वात नाही

journal.cli.talent.daily.owner.owning.facet.changed.invalid = विसंगती: हा ज्या पैलूमध्ये आहे त्याच्याकडे वैध स्थिर ओळख नाही

journal.cli.talent.daily.owner.owning.facet.changed.replaced = विसंगती: तयारीनंतर हा ज्या पैलूमध्ये आहे त्याच्या जागी दुसरा पैलू ठेवला गेला

journal.cli.talent.daily.owner.principal.grant.refused.exists = विसंगती: जर्नलचे मालक आधीच आहेत, त्यामुळे या व्यक्तीची मालक म्हणून खूण केली नाही

journal.cli.talent.daily.owner.principal.grant.refused.name = विसंगती: कॉन्फिगर केलेले मालकांचे नाव आता या व्यक्तीशी जुळत नाही

journal.cli.talent.daily.owner.principal.settings = जर्नलची सेटिंग्ज वाचता आली नाहीत, त्यामुळे या व्यक्तीची मालक म्हणून खूण केली नाही

journal.cli.talent.daily.owner.promoted.entity.blocked.hidden = विसंगती: पुढील टप्प्यावर नेलेला घटक लपवलेला आहे

journal.cli.talent.daily.owner.promoted.entity.blocked.name = विसंगती: पुढील टप्प्यावर नेलेला घटक { $name } लपवलेला आहे

journal.cli.talent.daily.owner.relationship.changed = विसंगती: तयारीनंतर पुढील टप्प्यावर नेलेले संबंध बदलले

journal.cli.talent.daily.owner.relationship.occupied = विसंगती: पुढील टप्प्यावर नेलेल्या { $name } ला { $relationship_dir } संबंध डिरेक्टरी आवश्यक आहे, जी आधीच वापरात आहे

journal.cli.talent.daily.packet.absent = दैनंदिन प्रयत्नाकडे गोठवलेले पॅकेट नाही

journal.cli.talent.daily.packet.digest = दैनंदिन पॅकेटचा हॅश जुळत नाही

journal.cli.talent.daily.packet.scope = दैनंदिन पॅकेटची व्याप्ती जुळत नाही

journal.cli.talent.daily.packet.talent = दैनंदिन पॅकेटचे प्रोसेसिंग मॉड्यूल जुळत नाही

journal.cli.talent.daily.parse.entities = घटक ॲरे असणे आवश्यक आहे

journal.cli.talent.daily.parse.output = आउटपुट JSON म्हणून पार्स करता आले नाही: { $error }

journal.cli.talent.daily.publication.plan = जागी ठेवण्यासाठी जतन केलेला तयार निकाल आणि नेमकी तयार केलेली योजना आवश्यक आहे

journal.cli.talent.daily.publication.record = जागी ठेवण्याची नोंद नाही

journal.cli.talent.daily.response.malformed = ठेवलेला दैनंदिन प्रतिसाद चुकीच्या स्वरूपात आहे

journal.cli.talent.daily.retry.scope = दैनंदिन पुन्हा प्रयत्नाची व्याप्ती बदलली

journal.cli.talent.daily.review.aliases = तपासणीतील पुढील टप्प्यावर नेलेल्या नावात उपनामे नाहीत

journal.cli.talent.daily.review.eligibility = तपासणीसाठीची गोठवलेली पात्रता नाही

journal.cli.talent.daily.review.hints = गोठवलेले तपासणी संकेत नाहीत

journal.cli.talent.daily.review.inputs = गोठवलेले तपासणी स्वीकारण्याचे इनपुट नाहीत

journal.cli.talent.daily.review.merges = तपासणी आउटपुटमध्ये एकत्र करण्याच्या नोंदी नाहीत

journal.cli.talent.daily.review.name = गोठवलेल्या सुचवलेल्या घटकात नाव नाही

journal.cli.talent.daily.review.owner = तपासणीसाठीची गोठवलेली मालक स्थिती नाही

journal.cli.talent.daily.review.promotion = पुढील टप्प्यावर नेण्यासाठीची गोठवलेली मालक स्थिती नाही

journal.cli.talent.daily.review.promotion.changed = विसंगती: प्रॉम्प्टच्या तयारीनंतर पुढील टप्प्यावर नेण्यासाठीची मालक स्थिती बदलली

journal.cli.talent.daily.review.promotions = तपासणी आउटपुटमध्ये पुढील टप्प्यावर नेण्याच्या नोंदी नाहीत

journal.cli.talent.daily.review.proposals = गोठवलेली प्रस्तावाची स्थिती नाही

journal.cli.talent.daily.review.proposals.changed = विसंगती: प्रॉम्प्टच्या तयारीनंतर एकत्र करण्याचा प्रस्ताव बदलला

journal.cli.talent.daily.review.type = गोठवलेल्या सुचवलेल्या घटकात प्रकार नाही

journal.cli.talent.daily.type = सपोर्ट नसलेला प्रोसेसिंग मॉड्यूल प्रकार: { $kind }

journal.cli.talent.daily.validation.aliases = प्रमाणीकरण: पुढील टप्प्यावर नेलेल्या सुचवलेल्या घटकात उपनामांचा ॲरे असणे आवश्यक आहे

journal.cli.talent.daily.validation.json = प्रमाणीकरण: अवैध { $shape } JSON: { $error }

journal.cli.talent.daily.validation.maintenance.missing = प्रमाणीकरण: देखभालीचे मुख्य मूल्य नाही

journal.cli.talent.daily.validation.maintenance.time = प्रमाणीकरण: देखभालीचे मुख्य मूल्य HH:MM स्वरूपात असणे आवश्यक आहे

journal.cli.talent.daily.validation.merges = प्रमाणीकरण: तपासणीतील एकत्र करण्याच्या नोंदी ॲरे असणे आवश्यक आहे

journal.cli.talent.daily.validation.observer = प्रमाणीकरण: entities:entity_observer साठी entities ॲरे आवश्यक आहे

journal.cli.talent.daily.validation.promotions = प्रमाणीकरण: तपासणीतील पुढील टप्प्यावर नेण्याच्या नोंदी ॲरे असणे आवश्यक आहे

journal.cli.talent.daily.validation.suggest = प्रमाणीकरण: सुचवलेल्या घटकांची सूची ॲरे असणे आवश्यक आहे

journal.cli.talent.daily.write.contract = { $talent } साठी सपोर्ट नसलेला दैनंदिन लेखन करार

journal.cli.talent.error.list.choice = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: आर्ग्युमेंट { $flag }: अवैध निवड: '{ $value }' (यापैकी निवडा: { $choices })

journal.cli.talent.error.list.unknown = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.talent.error.list.value = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: आर्ग्युमेंट { $flag }: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.talent.error.log.required = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $arguments }

journal.cli.talent.error.logs.count = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: आर्ग्युमेंट { $count_options }: अवैध पूर्णांक मूल्य: '{ $value }'

journal.cli.talent.error.logs.value = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: आर्ग्युमेंट { $flag }: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.talent.error.passages.required = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $arguments }

journal.cli.talent.error.passages.unknown = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.talent.error.passages.value = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: आर्ग्युमेंट { $flag }: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.talent.error.root.choice = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: आर्ग्युमेंट { $subcommand }: अवैध निवड: '{ $value }' (यापैकी निवडा: { $choices })

journal.cli.talent.error.root.encoding = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: आर्ग्युमेंट वैध { $encoding } स्वरूपात नाहीत

journal.cli.talent.error.root.unknown = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.talent.error.show.required = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: खालील आर्ग्युमेंट आवश्यक आहेत: { $arguments }

journal.cli.talent.error.show.unknown = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: ओळखता न आलेले आर्ग्युमेंट: { $arguments }

journal.cli.talent.error.show.value = वापर: { $syntax }{ $line_break }{ $program }: त्रुटी: आर्ग्युमेंट { $flag }: एक आर्ग्युमेंट अपेक्षित आहे

journal.cli.talent.facet.malformed = { $path } मध्ये चुकीच्या स्वरूपातील डेटा आहे

journal.cli.talent.facet.malformed.line = { $path } मध्ये ओळ { $line } वर चुकीच्या स्वरूपातील डेटा आहे

journal.cli.talent.facet.object = पैलूची घोषणा ऑब्जेक्ट नाही: { $path }

journal.cli.talent.floor.invalid.budget = { $budget } नाही किंवा अवैध आहे

journal.cli.talent.floor.mismatch = { $entries ->
    [one] नोंदींची संख्या जुळत नाही: { $entries } नोंद पार्स झाली, पण { $sources ->
        [one] { $sources } नोंदीचा स्रोत आहे
       *[other] { $sources } नोंदींचे स्रोत आहेत
    }
   *[other] नोंदींची संख्या जुळत नाही: { $entries } नोंदी पार्स झाल्या, पण { $sources ->
        [one] { $sources } नोंदीचा स्रोत आहे
       *[other] { $sources } नोंदींचे स्रोत आहेत
    }
}

journal.cli.talent.help.list = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $syntax_continuation_5 }{ $line_break }                        वेळापत्रकाच्या प्रकारानुसार फिल्टर करा{ $line_break }{ $syntax_continuation_7 }{ $line_break }                        मूळ स्रोतानुसार फिल्टर करा{ $line_break }{ $indent_2 }{ $disabled_option }{ $gap_12 }बंद केलेले प्रॉम्प्ट समाविष्ट करा{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $jsonl } स्वरूपात आउटपुट द्या

journal.cli.talent.help.log = वापर: { $syntax }{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }  { $id }एजंट ID{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }मूळ { $jsonl } आउटपुट द्या{ $line_break }{ $indent_2 }{ $full_option }{ $gap_6 }इव्हेंटचा सविस्तर तपशील दाखवा

journal.cli.talent.help.logs = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }  { $agent }विशिष्ट एजंटपुरते फिल्टर करा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $syntax_continuation_9 }{ $line_break }                        दाखवायच्या फेऱ्यांची संख्या (डीफॉल्ट: 20){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }फक्त या दिवसाच्या फेऱ्या दाखवा{ $line_break }{ $indent_2 }{ $daily_option }{ $gap_15 }फक्त दैनंदिन वेळापत्रकातील फेऱ्या दाखवा{ $line_break }{ $indent_2 }{ $errors_option }{ $gap_14 }फक्त त्रुटी झालेल्या फेऱ्या दाखवा{ $line_break }{ $indent_2 }{ $summary_option }{ $gap_13 }गटबद्ध सारांश दाखवा

journal.cli.talent.help.passages = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }                           name{ $line_break }{ $line_break }ॲक्टिव्हिटी प्रोसेसिंग मॉड्यूल जे स्रोत वाचते त्यातून हुबेहूब उतारे कॉपी करा.{ $line_break }लहान स्रोताचा भाग मॉडेल कॉलशिवाय संपूर्ण ठेवला जातो; मोठ्या भागातून काय कॉपी{ $line_break }करायचे ते निवडण्यासाठी मॉडेलचा एक प्रतिसाद वापरला जातो. जर्नलमध्ये कोणतेही उतारे{ $line_break }लिहिले जात नाहीत; इतर कोणत्याही प्रतिसादाप्रमाणे या वापराची नोंद लॉगमध्ये होते.{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }  { $name }ॲक्टिव्हिटी प्रोसेसिंग मॉड्यूलचे नाव, जसे की work किंवा conversation{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }उताऱ्यांचे दस्तऐवज { $json } स्वरूपात द्या{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }ॲक्टिव्हिटीचा दिवस{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }ॲक्टिव्हिटीचा पैलू{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }ॲक्टिव्हिटी ID

journal.cli.talent.help.root = वापर: { $syntax }{ $line_break }{ $line_break }प्रोसेसिंग मॉड्यूलच्या प्रॉम्प्ट कॉन्फिगरेशनची तपासणी करा{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $list }वेळापत्रकानुसार गट केलेले प्रॉम्प्ट दाखवा{ $line_break }    { $show }विशिष्ट प्रॉम्प्टचा तपशील दाखवा{ $line_break }    { $passages }ॲक्टिव्हिटीच्या स्रोतातून उतारे कॉपी करा{ $line_break }    { $logs }प्रोसेसिंग मॉड्यूलच्या अलीकडील फेऱ्यांचा लॉग दाखवा{ $line_break }    { $log }एजंटच्या फेरीतील इव्हेंट दाखवा{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }सविस्तर आउटपुट चालू करा{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }डीबग लॉगिंग चालू करा

journal.cli.talent.help.show = वापर: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                           name{ $line_break }{ $line_break }पोझिशनल आर्ग्युमेंट:{ $line_break }  { $name }प्रॉम्प्टचे नाव{ $line_break }{ $line_break }पर्याय:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }हा मदत संदेश दाखवून बाहेर पडा{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $jsonl } स्वरूपात आउटपुट द्या{ $line_break }{ $indent_2 }{ $prompt_option }{ $gap_14 }प्रॉम्प्टचा पूर्ण संदर्भ दाखवा (सराव चाचणी मोड){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }प्रॉम्प्ट संदर्भासाठी दिवस{ $line_break }{ $indent_2 }{ $segment_option }{ $gap_2 }भागानुसार चालणाऱ्या प्रॉम्प्टसाठी भाग{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }बहु-पैलू प्रॉम्प्टसाठी पैलू{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }ॲक्टिव्हिटीनुसार चालणाऱ्या प्रॉम्प्टसाठी ॲक्टिव्हिटी ID{ $line_break }{ $indent_2 }{ $query_option }{ $gap_10 }टूल एजंटसाठी नमुना शोधप्रश्न{ $line_break }{ $indent_2 }{ $full_option }{ $gap_16 }न कापता पूर्ण मजकूर दाखवा

journal.cli.talent.hook.briefing.date.overflow = गोषवाऱ्याच्या तारखेचा ओव्हरफ्लो

journal.cli.talent.hook.briefing.failed = सकाळच्या गोषवाऱ्याचा प्री-हुक अयशस्वी झाला: { $error }

journal.cli.talent.hook.budget = तयार केलेली विनंती किमान इनपुट मर्यादेत बसत नाही

journal.cli.talent.hook.daily.lookback = दैनंदिन वेळापत्रकातील मागे पाहण्याचा कालावधी { $range } च्या बाहेर आहे

journal.cli.talent.hook.day.invalid = अवैध किंवा पार्स न करता येणारी तारीख: '{ $day }'

journal.cli.talent.hook.day.missing = तारीख नाही

journal.cli.talent.hook.document.stream = हा दस्तऐवज इंपोर्टचा भाग नाही

journal.cli.talent.hook.entity.minimum = { $entity } साठीचे घटक पॅकेट किमान { $count } अक्षरांचे आहे; जास्तीत जास्त मर्यादा { $maximum } आहे

journal.cli.talent.hook.entity.name = घटकाचे नाव नाही

journal.cli.talent.hook.entity.size = { $entity } साठीचे घटक पॅकेट { $count } अक्षरांचे आहे; जास्तीत जास्त मर्यादा { $maximum } आहे

journal.cli.talent.hook.facet.missing = पैलू नाही

journal.cli.talent.hook.facet.read = पैलू { $facet } वाचता आला नाही: { $error }

journal.cli.talent.hook.facets.list = पैलूंची सूची मिळवता आली नाही: { $error }

journal.cli.talent.hook.facts.size = घटक तथ्यांचा संदर्भ { $count } अक्षरांचा आहे; जास्तीत जास्त मर्यादा { $maximum } आहे

journal.cli.talent.hook.failure = '{ $talent }' प्रोसेसिंग मॉड्यूलसाठी { $phase } हुक '{ $stage }': { $detail }

journal.cli.talent.hook.identities.read = घटकांची ओळख वाचता आली नाही: { $error }

journal.cli.talent.hook.identity.object = घटकाची ओळख ऑब्जेक्ट नाही: { $path }

journal.cli.talent.hook.lookup.control = अवैध पाथ कॉम्पोनंट '{ $candidate }': नावात कंट्रोल कॅरेक्टर आहे

journal.cli.talent.hook.lookup.dotcomponent = अवैध पाथ कॉम्पोनंट '{ $candidate }': { $dot } आणि { $parent } वैध नावे नाहीत

journal.cli.talent.hook.lookup.empty = अवैध पाथ कॉम्पोनंट '{ $candidate }': नाव रिकामे आहे

journal.cli.talent.hook.lookup.kind = { $path } ही डिरेक्टरी नाही ({ $kind })

journal.cli.talent.hook.lookup.layout = थेट मांडणीसाठी "{ $default_stream }" स्ट्रीम आवश्यक आहे, { $stream } मिळाले

journal.cli.talent.hook.lookup.rootorprefix = अवैध पाथ कॉम्पोनंट '{ $candidate }': नाव हा एकच सापेक्ष कॉम्पोनंट असणे आवश्यक आहे

journal.cli.talent.hook.lookup.separator = अवैध पाथ कॉम्पोनंट '{ $candidate }': नावात पाथ सेपरेटर आहे

journal.cli.talent.hook.possible.no.prompt = प्रोसेसिंग मॉड्यूलमध्ये प्रॉम्प्ट नाही

journal.cli.talent.hook.resolution.absent = सोडवलेली संदिग्धता { $ambiguity } ज्या { $entity } घटकाचा उल्लेख करते तो या रिझोल्यूशन कॉलमध्ये नाही

journal.cli.talent.hook.resolution.hidden = सोडवलेली संदिग्धता { $ambiguity } लपवलेल्या { $entity } घटकाचा उल्लेख करते

journal.cli.talent.hook.review.changed = तयारीदरम्यान तपासणीचे इनपुट बदलले

journal.cli.talent.hook.stream.layout = थेट मांडणीसाठी "{ $default_stream }" स्ट्रीम आवश्यक आहे, "{ $stream }" मिळाले

journal.cli.talent.hook.suggest.size = घटक सुचवण्यासाठीचा संदर्भ { $count } अक्षरांचा आहे; जास्तीत जास्त मर्यादा { $maximum } आहे

journal.cli.talent.hook.suggestions.array = सुचवलेल्या नावांच्या JSON मध्ये { $entities } ॲरे नाही

journal.cli.talent.hook.suggestions.json = { $path } मध्ये सुचवलेल्या नावांचे अवैध JSON आहे: { $error }

journal.cli.talent.hook.suggestions.missing = सुचवलेल्या नावांची तयार झालेली फाइल नाही: { $path }

journal.cli.talent.hook.sunday = विनंतीची तारीख { $day } रविवार नाही

journal.cli.talent.hook.transcript.bytes = ट्रान्सक्रिप्टचे बाइट वैध UTF-8 नाहीत

journal.cli.talent.hook.transcript.read = ट्रान्सक्रिप्ट { $file } वाचता आले नाही: { $error }

journal.cli.talent.hook.transcript.utf8 = ट्रान्सक्रिप्ट { $file } UTF-8 स्वरूपात नाही: { $error }

journal.cli.talent.hook.week.incomplete = { $end } रोजी संपणारा आठवडा आज ({ $today }) पर्यंत पूर्ण झालेला नाही

journal.cli.talent.last.age = { $age } पूर्वी

journal.cli.talent.last.age.duration = { $age } पूर्वी ({ $duration })

journal.cli.talent.list.empty = फिल्टरशी जुळणारे कोणतेही प्रॉम्प्ट सापडले नाहीत.

journal.cli.talent.list.group.activity = ॲक्टिव्हिटी:

journal.cli.talent.list.group.cadence = वारंवारता:

journal.cli.talent.list.group.daily = दैनंदिन:

journal.cli.talent.list.group.segment = भाग:

journal.cli.talent.list.group.unscheduled = वेळापत्रक नसलेले:

journal.cli.talent.list.group.weekly = साप्ताहिक:

journal.cli.talent.list.header.last = शेवटची फेरी

journal.cli.talent.list.header.name = नाव

journal.cli.talent.list.header.tags = टॅग

journal.cli.talent.list.header.title = शीर्षक

journal.cli.talent.list.tag.disabled = बंद

journal.cli.talent.list.tag.fail = अयशस्वी

journal.cli.talent.list.visible = { $count ->
    [one] { $count } प्रॉम्प्ट ({ $hidden } बंद असलेले लपवले आहेत, { $disabled_flag } वापरा)
   *[other] { $count } प्रॉम्प्ट ({ $hidden } बंद असलेले लपवले आहेत, { $disabled_flag } वापरा)
}

journal.cli.talent.log.event.thinking = विचार

journal.cli.talent.log.event.tool = टूल

journal.cli.talent.log.event.updated = अपडेट केले

journal.cli.talent.log.missing = प्रोसेसिंग मॉड्यूलची फेरी सापडली नाही: { $run }

journal.cli.talent.log.tokens = { $result } [{ $input }in/{ $output }out]

journal.cli.talent.logs.day.invalid = अवैध { $day_flag } स्वरूप: { $day }. { $day_format } अपेक्षित आहे.

journal.cli.talent.logs.total = एकूण

journal.cli.talent.outcome.facet.write = FacetEntityWriteError: { $error }

journal.cli.talent.outcome.object = निकाल हा JSON ऑब्जेक्ट नाही

journal.cli.talent.outcome.observation.write = ObservationWriteError: { $error }

journal.cli.talent.outcome.observer.entities = घटक ही सूची नाही

journal.cli.talent.outcome.observer.parse = निकाल JSON म्हणून पार्स करता आला नाही

journal.cli.talent.outcome.review.arrays = निकालामध्ये अपेक्षित ॲरे नाहीत

journal.cli.talent.outcome.review.candidate = EntityReviewCandidateError: { $error }

journal.cli.talent.outcome.review.parse = अवैध JSON

journal.cli.talent.passages.generate = स्रोतातील उतारे generate पर्यंत पोहोचू शकले नाहीत: { $error }

journal.cli.talent.passages.generate.missing = स्रोतातील उतारे generate पर्यंत पोहोचू शकले नाहीत: शेजारची एक्झिक्युटेबल फाइल { $path } सापडली नाही

journal.cli.talent.passages.generate.parent = स्रोतातील उतारे generate पर्यंत पोहोचू शकले नाहीत: सध्याच्या एक्झिक्युटेबल फाइलला वरची डिरेक्टरी नाही

journal.cli.talent.passages.incomplete = काही स्रोत भागांमध्ये उतारे नाहीत; प्रत्येक भागाचा निकाल पहा

journal.cli.talent.passages.unavailable = स्रोतातील उतारे उपलब्ध नाहीत: { $detail }

journal.cli.talent.passages.unit.failed = # युनिट { $index } · { $kind } · उतारे नाहीत: { $reason }

journal.cli.talent.passages.unit.failed.time = # युनिट { $index } · { $kind } · { $time } · उतारे नाहीत: { $reason }

journal.cli.talent.passages.unit.not.attempted = # युनिट { $index } · { $kind } · प्रयत्न केलेला नाही

journal.cli.talent.passages.unit.not.attempted.time = # युनिट { $index } · { $kind } · { $time } · प्रयत्न केलेला नाही

journal.cli.talent.passages.unit.passages = { $count ->
    [one] # युनिट { $index } · { $kind } · { $count } उतारा
   *[other] # युनिट { $index } · { $kind } · { $count } उतारे
}

journal.cli.talent.passages.unit.passages.time = { $count ->
    [one] # युनिट { $index } · { $kind } · { $time } · { $count } उतारा
   *[other] # युनिट { $index } · { $kind } · { $time } · { $count } उतारे
}

journal.cli.talent.passages.verbatim = स्रोतामधून हुबेहूब:

journal.cli.talent.path.absolute = जर्नलचा पाथ सापेक्ष असणे आवश्यक आहे

journal.cli.talent.path.backslash = जर्नलच्या पाथमध्ये फॉरवर्ड स्लॅश वापरणे आवश्यक आहे

journal.cli.talent.path.component = जर्नलच्या पाथमध्ये अवैध कॉम्पोनंट आहे

journal.cli.talent.path.day = तारीख { $day_format } स्वरूपात असावी

journal.cli.talent.path.empty = जर्नलचा पाथ रिकामा असू नये

journal.cli.talent.path.escape = { $relative } जर्नलच्या रूटच्या बाहेर जाते ({ $path } पर्यंत पोहोचते)

journal.cli.talent.path.unreadable = जर्नलचा पाथ वाचता येत नाही

journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout = '{ $name }' कॉन्फिगरेशनने अवैध { $timeout } जाहीर केले आहे

journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt = अवैध कॉन्फिगरेशन: { $type }, { $day } किंवा { $prompt } असणे आवश्यक आहे

journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day = अवैध कॉन्फिगरेशन: { $segment } किंवा { $span } साठी { $day } आवश्यक आहे

journal.cli.talent.prepare.invalid.talent.type.kind = अवैध प्रोसेसिंग मॉड्यूल प्रकार '{ $kind }'

journal.cli.talent.prepare.memory.incomplete = खाजगी स्मृतीचा संदर्भ अपूर्ण आहे

journal.cli.talent.prepare.request.field.field.is.retired = विनंतीतील '{ $field }' फील्ड बंद केलेले आहे

journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed = '{ $name }' प्रोसेसिंग मॉड्यूलसाठी विनंतीतून '{ $field }' ओव्हरराइड करण्याची परवानगी नाही ({ $declared } != { $requested })

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed = '{ $field }' साठी विनंतीतून ओव्हरराइड करण्याची परवानगी नाही; विचारप्रक्रियेचा प्रदाता आणि मॉडेल फक्त विचारप्रक्रिया पेजमध्येच कॉन्फिगर केले जातात

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget = '{ $field }' साठी विनंतीतून ओव्हरराइड करण्याची परवानगी नाही; प्रोसेसिंग मॉड्यूलच्या मर्यादा त्याच्या स्वतःच्या असतात

journal.cli.talent.prepare.segment.missing = { $count ->
    [one] भागाची डिरेक्टरी सापडली नाही: { $segments }
   *[other] भागांच्या डिरेक्टरी सापडल्या नाहीत: { $segments }
}

journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter = '{ $name }' प्रोसेसिंग मॉड्यूलने फ्रंटमॅटरमध्ये '{ $field }' जाहीर केले आहे; विचारप्रक्रियेचा प्रदाता आणि मॉडेल फक्त विचारप्रक्रिया पेजमध्येच कॉन्फिगर केले जातात

journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter = '{ $name }' प्रोसेसिंग मॉड्यूलने फ्रंटमॅटरमध्ये { $outbound_approval } जाहीर केले आहे; हे फील्ड फक्त लाँच कॉन्फिगरेशनसाठी आहे आणि ते मॉड्यूलच्या व्याख्येतून येऊ शकत नाही

journal.cli.talent.prepare.talent.name.not.found = '{ $name }' प्रोसेसिंग मॉड्यूल सापडले नाही

journal.cli.talent.prepare.talent.request.missing.name = प्रोसेसिंग मॉड्यूलच्या विनंतीमध्ये नाव नाही

journal.cli.talent.preview.all.lines = (सर्व { $count } ओळी पाहण्यासाठी { $full_flag } वापरा)

journal.cli.talent.preview.banner = हे प्रोसेसिंग मॉड्यूल काय पाठवेल त्याचा प्रीव्ह्यू. खऱ्या फेरीप्रमाणेच रचना; मॉडेल कॉल केले जात नाही.

journal.cli.talent.preview.effective = यासाठी प्रभावी प्रॉम्प्ट: { $talent }

journal.cli.talent.preview.empty = (रिकामे)

journal.cli.talent.preview.instruction = सूचना

journal.cli.talent.preview.no.day = कोणतीही तारीख दिलेली नाही, त्यामुळे या प्रीव्ह्यूमध्ये त्या दिवसाचे भाग नाहीत. ते समाविष्ट करण्यासाठी { $day_flag } { $day_format } द्या.

journal.cli.talent.preview.omitted = { $count ->
    [one] ... ({ $count } ओळ वगळली)
   *[other] ... ({ $count } ओळी वगळल्या)
}

journal.cli.talent.preview.omitted.legacy = ... ({ $count } ओळी वगळल्या)

journal.cli.talent.preview.prestep = प्रॉम्प्ट प्रीव्ह्यू हे प्रोसेसिंग मॉड्यूल तयार करू शकत नाही: आवश्यक आधीची पायरी उपलब्ध नाही.

journal.cli.talent.preview.recovery.choose.a.completed.owner.activity.not.an.anticipated.or.cogi = अपेक्षित किंवा cogitate नोंद नव्हे, तर जर्नलच्या मालकांची पूर्ण झालेली ॲक्टिव्हिटी निवडा.

journal.cli.talent.preview.recovery.choose.a.talent.configured.for.this.activity.kind = या ॲक्टिव्हिटी प्रकारासाठी कॉन्फिगर केलेले प्रोसेसिंग मॉड्यूल निवडा.

journal.cli.talent.preview.recovery.choose.a.talent.that.loads.its.activity.s.sources = जे प्रोसेसिंग मॉड्यूल त्याच्या ॲक्टिव्हिटीचे स्रोत लोड करते ते निवडा.

journal.cli.talent.preview.recovery.choose.a.talent.that.reads.its.activity.source.without.a.pre = जे प्रोसेसिंग मॉड्यूल आधीच्या पायरीशिवाय त्याच्या ॲक्टिव्हिटीचा स्रोत वाचते ते निवडा.

journal.cli.talent.preview.recovery.choose.a.talent.whose.required.pre.step.is.available.in.the = ज्या प्रोसेसिंग मॉड्यूलची आवश्यक आधीची पायरी नेटिव्ह रनटाइममध्ये उपलब्ध आहे ते निवडा.

journal.cli.talent.preview.recovery.choose.a.talent.whose.schedule.is.activity = ज्या प्रोसेसिंग मॉड्यूलचे वेळापत्रक पुढीलप्रमाणे आहे ते निवडा: { $schedule }

journal.cli.talent.preview.recovery.choose.an.activity.id.stored.in.the.requested.day.and.facet = मागितलेल्या दिवसात आणि पैलूमध्ये साठवलेला ॲक्टिव्हिटी ID निवडा.

journal.cli.talent.preview.recovery.choose.an.activity.with.at.least.one.recorded.segment = किमान एक भाग असलेली ॲक्टिव्हिटी निवडा.

journal.cli.talent.preview.recovery.choose.either.activity.or.segment.not.both = { $activity_flag } किंवा { $segment_flag } निवडा, दोन्ही नको.

journal.cli.talent.preview.recovery.correct.the.activity.preview.input.then.retry.detail = ॲक्टिव्हिटी प्रीव्ह्यूचे इनपुट दुरुस्त करा आणि पुन्हा प्रयत्न करा: { $detail }

journal.cli.talent.preview.recovery.correct.the.talent.configuration.detail = प्रोसेसिंग मॉड्यूलचे कॉन्फिगरेशन दुरुस्त करा: { $detail }

journal.cli.talent.preview.recovery.make.the.selected.activity.and.talent.eligible.then.retry = निवडलेली ॲक्टिव्हिटी आणि प्रोसेसिंग मॉड्यूल पात्र करा, मग पुन्हा प्रयत्न करा.

journal.cli.talent.preview.recovery.make.the.selected.talent.eligible.then.retry = निवडलेले प्रोसेसिंग मॉड्यूल पात्र करा, मग पुन्हा प्रयत्न करा.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.facet.name.and.activity.id = { $day_flag } { $yyyymmdd }, { $facet_flag } { $name } आणि { $activity_flag } ID द्या.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.with.activity = { $day_flag } { $yyyymmdd } सोबत { $activity_flag } द्या.

journal.cli.talent.preview.recovery.pass.facet.name.with.activity = { $facet_flag } { $name } सोबत { $activity_flag } द्या.

journal.cli.talent.preview.recovery.remove.duplicate.records.with.this.id.in.the.requested.day.a = मागितलेल्या दिवसात आणि पैलूमधील या ID च्या डुप्लिकेट नोंदी काढून टाका.

journal.cli.talent.preview.recovery.repair.the.activity.span.so.every.segment.is.a.non.empty.str = ॲक्टिव्हिटीचा कालावधी दुरुस्त करा जेणेकरून प्रत्येक भाग रिकामी नसलेली स्ट्रिंग असेल.

journal.cli.talent.preview.recovery.restore.a.readable.activity.record.file.then.retry.detail = वाचता येईल अशी ॲक्टिव्हिटी नोंदीची फाइल रिस्टोअर करा, मग पुन्हा प्रयत्न करा: { $detail }

journal.cli.talent.preview.recovery.restore.a.readable.segment.directory.then.retry.detail = वाचता येईल अशी भागाची डिरेक्टरी रिस्टोअर करा, मग पुन्हा प्रयत्न करा: { $detail }

journal.cli.talent.preview.recovery.restore.readable.segment.directories.then.retry.detail = वाचता येतील अशा भागांच्या डिरेक्टरी रिस्टोअर करा, मग पुन्हा प्रयत्न करा: { $detail }

journal.cli.talent.preview.recovery.restore.the.selected.activity.segment.then.retry = निवडलेला ॲक्टिव्हिटी भाग रिस्टोअर करा, मग पुन्हा प्रयत्न करा.

journal.cli.talent.preview.skipped = हे प्रोसेसिंग मॉड्यूल चालणार नाही: { $reason }

journal.cli.talent.show.body = मुख्य मजकूर:

journal.cli.talent.show.body.lines = { $count ->
    [one] { $count } ओळ
   *[other] { $count } ओळी
}

journal.cli.talent.show.hook = '{ $talent }' प्रॉम्प्ट हे हुक प्रॉम्प्ट आहे आणि थेट चालवता येत नाही.

journal.cli.talent.show.missing = प्रॉम्प्ट सापडला नाही: { $talent }

journal.cli.talent.show.missing.path = प्रॉम्प्ट सापडला नाही: { $talent }{ $line_break }  येथे पाहिले: { $path }

journal.cli.talent.show.variables = व्हेरिएबल्स:

journal.cli.talent.startup.executable = प्रोसेसिंग मॉड्यूल सुरू करता आले नाही: सध्याची एक्झिक्युटेबल फाइल तपासता आली नाही: { $error }

journal.cli.talent.startup.package = प्रोसेसिंग मॉड्यूल सुरू करता आले नाही: इंस्टॉल केलेले { $package } पॅकेज सापडले नाही

journal.cli.talent.work.duration = Work स्रोताचा अवैध कालावधी: { $error }

journal.cli.talent.work.duration.range = Work स्रोताचा कालावधी श्रेणीच्या बाहेर आहे

journal.cli.talent.work.interval = Work स्रोताचे अवैध अंतर: { $error }

journal.cli.talent.work.interval.range = Work स्रोताचे अंतर श्रेणीच्या बाहेर आहे

journal.cli.talent.work.key = Work स्रोताचा अवैध भाग: { $segment }

journal.cli.talent.work.read = Work भागाचे निकाल वाचता येत नाहीत: { $error }

journal.cli.talent.work.unavailable = Work स्रोताचा भाग उपलब्ध नाही: { $day }/{ $segment }

journal.cli.host.install.models.parakeet.not.used = हे जर्नल या कॉम्प्युटरवर Parakeet वापरत नाही, त्यामुळे Parakeet डाउनलोड केले नाही. तरीही डाउनलोड करण्यासाठी { $force } जोडा.

journal.cli.talent.hook.week.arguments = एकाच --day तारखेसह think --weekly वापरा.

journal.cli.talent.hook.week.changed = आठवड्याचा पहिला दिवस बदलला आहे. साप्ताहिक टास्क पुन्हा चालवण्यापूर्वी सेटिंग्जमधील देश तपासा.

journal.cli.talent.hook.week.repair = ही साप्ताहिक दुरुस्ती आता बाकी नाही. दुसऱ्या दुरुस्तीची विनंती करण्यापूर्वी सेव्ह केलेले पान तपासा.

journal.cli.talent.hook.week.start = { $day } ही तारीख आठवडा सुरू झाल्यानंतर येते. पहिला दिवस म्हणून { $start } वापरा किंवा सेटिंग्जमधील देश तपासा.

journal.cli.talent.hook.week.unreadable = { $day } साठीचा सेव्ह केलेला आठवडा तुमचे जर्नल तपासू शकले नाही. पुन्हा प्रयत्न करण्यापूर्वी reflections/weekly मधील फाइल तपासा.

journal.cli.talent.hook.week.wait = { $day } पासून सुरू होणारा आठवडा तुमचे जर्नल अपडेट करू शकले नाही. पुन्हा प्रयत्न करण्यापूर्वी सेव्ह केलेले पान आणि कोणत्याही बाकी दुरुस्त्या तपासा.
