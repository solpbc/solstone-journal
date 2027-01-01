journal.cli.backfill.committed = बदलाव लिख दिए गए

journal.cli.backfill.day.missing = जर्नल में दिन { $day } नहीं मिला।

journal.cli.backfill.days = क्रॉनिकल के दिनों की सूची नहीं बन सकी: { $error }

journal.cli.backfill.flags.conflict = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: त्रुटि: आर्ग्युमेंट { $flag } को आर्ग्युमेंट { $previous } के साथ नहीं दे सकते।

journal.cli.backfill.flags.missing = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: त्रुटि: { $day_flag } के लिए एक आर्ग्युमेंट चाहिए।

journal.cli.backfill.flags.unknown = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: त्रुटि: अपरिचित आर्ग्युमेंट: { $argument }

journal.cli.backfill.help = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }सिर्फ़ हेडर तक अटके नेटिव{ $line_break }{ $handlers } आउटपुट में खाली प्रोसेसिंग रिकॉर्ड भरें{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }यह मदद दिखाकर बाहर निकलें{ $line_break }{ $indent_2 }{ $day_option }{ $gap_6 }दिन { $date_format } फ़ॉर्मैट में दें। डिफ़ॉल्ट रूप से सभी दिन शामिल हैं।{ $line_break }{ $indent_2 }{ $commit_option }{ $gap_7 }योग्य { $jsonl_format } हेडर खाली प्रोसेसिंग रिकॉर्ड के साथ फिर लिखें{ $line_break }{ $indent_2 }{ $dry_run_option }{ $gap_6 }बदलाव लिखे बिना योग्य आउटपुट का प्रीव्यू देखें{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }विस्तृत आउटपुट चालू करें{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }डीबग लॉगिंग चालू करें

journal.cli.backfill.identity.ambiguous = "{ $default_stream }" नाम की डेटा स्ट्रीम डायरेक्टरी को रिकॉर्ड की पहचान के तौर पर लिखना संभव नहीं है: { $path }

journal.cli.backfill.identity.duplicate = कई खंडों में डेटा स्ट्रीम { $stream } की एक ही कुंजी { $key } है।

journal.cli.backfill.identity.encoding = खंड का पाथ { $encoding } में नहीं लिखा जा सकता: { $path }

journal.cli.backfill.invalid.day = दिन { $date_format } फ़ॉर्मैट में दें।

journal.cli.backfill.marker = { $path } पर निशान लगाया गया, पर दिन { $day } को अपडेट हुआ चिह्नित नहीं कर सके: { $error }

journal.cli.backfill.preview = बिना बदलाव के चलाकर देखा (कोई बदलाव नहीं लिखा गया)

journal.cli.backfill.segment.directory = खंड की डायरेक्टरी { $path } की सूची नहीं बन सकी: { $error }

journal.cli.backfill.segments = दिन { $day } के खंडों की सूची नहीं बन सकी: { $error }

journal.cli.backfill.stamp.changed = { $path } पर निशान नहीं लग सका: वर्गीकरण के बाद फ़ाइल बदल गई।

journal.cli.backfill.stamp.read = { $path } पर निशान नहीं लग सका: फ़ाइल फिर नहीं पढ़ी जा सकी: { $error }

journal.cli.backfill.stamp.write = { $path } पर निशान नहीं लग सका: लिखना विफल रहा: { $error }

journal.cli.backfill.stream.directory = डेटा स्ट्रीम डायरेक्टरी { $path } की सूची नहीं बन सकी: यह डायरेक्टरी नहीं है।

journal.cli.backfill.stream.encoding = खंड की डेटा स्ट्रीम { $encoding } में नहीं लिखी जा सकती: { $path }

journal.cli.brain.arguments.invalid = { $command }: त्रुटि: अमान्य आर्ग्युमेंट

journal.cli.brain.busy = विश्लेषण व्यस्त है: एक जाँच पहले से जारी है।

journal.cli.brain.check.config = विश्लेषण की जाँच विफल रही: जर्नल की कॉन्फ़िगरेशन नहीं पढ़ी जा सकी: { $detail }

journal.cli.brain.check.failure = विश्लेषण की जाँच विफल रही: { $detail }

journal.cli.brain.check.fingerprint.options = सक्रिय फ़िंगरप्रिंट होने और उसके न होने की अपेक्षा एक साथ नहीं रख सकते।

journal.cli.brain.check.key.missing = प्रदाता को एक कुंजी चाहिए और आपका जर्नल पुष्टि नहीं कर सका कि नतीजा सहेजा गया है।

journal.cli.brain.check.key.rejected = प्रदाता ने यह कुंजी अस्वीकार कर दी और आपका जर्नल पुष्टि नहीं कर सका कि नतीजा सहेजा गया है।

journal.cli.brain.check.open.directory = फ़्लैट डायरेक्टरी के नीचे की प्रविष्टि { $path } नहीं खोली जा सकी: { $reason }

journal.cli.brain.check.random = सुरक्षित रैंडम बाइट नहीं बनाए जा सके।

journal.cli.brain.heading.blocked = विश्लेषण रुका है: { $reason }

journal.cli.brain.heading.blocked.component = विश्लेषण रुका है: { $reason } ({ $component })

journal.cli.brain.heading.checking = विश्लेषण की जाँच जारी है: { $reason }

journal.cli.brain.heading.checking.component = विश्लेषण की जाँच जारी है: { $reason } ({ $component })

journal.cli.brain.heading.other = विश्लेषण की स्थिति { $state }: { $reason }

journal.cli.brain.heading.other.component = विश्लेषण की स्थिति { $state }: { $reason } ({ $component })

journal.cli.brain.heading.unhealthy = विश्लेषण काम नहीं कर रहा है: { $reason }

journal.cli.brain.heading.unhealthy.component = विश्लेषण काम नहीं कर रहा है: { $reason } ({ $component })

journal.cli.brain.heading.unknown = विश्लेषण की स्थिति पता नहीं है: { $reason }

journal.cli.brain.heading.unknown.component = विश्लेषण की स्थिति पता नहीं है: { $reason } ({ $component })

journal.cli.brain.help.refresh = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }यह मदद दिखाकर बाहर निकलें{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }सादे आउटपुट की जगह { $json_format } दें{ $line_break }{ $syntax_continuation_7 }{ $line_break }{ $syntax_continuation_8 }{ $line_break }{ $syntax_continuation_9 }

journal.cli.brain.help.renew = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }यह मदद दिखाकर बाहर निकलें

journal.cli.brain.help.root = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }सक्रिय विश्लेषण की स्थिति और सीमित रीफ़्रेश का CLI।{ $line_break }{ $line_break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $status }सक्रिय विश्लेषण की स्थिति दिखाएँ{ $line_break }    { $refresh }सक्रिय विश्लेषण की एक सीमित जाँच चलाएँ{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_10 }यह मदद दिखाकर बाहर निकलें

journal.cli.brain.help.status = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }यह मदद दिखाकर बाहर निकलें{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }सादे आउटपुट की जगह { $json_format } दें

journal.cli.brain.hold.capacity = क्रेडेंशियल पर अस्थायी रोक लगाने की क्षमता उपलब्ध नहीं है।

journal.cli.brain.hold.invalid.provider = इस प्रदाता के क्रेडेंशियल पर अस्थायी रोक समर्थित नहीं है।

journal.cli.brain.hold.root.changed = स्वीकृत जर्नल की रूट डायरेक्टरी बदल गई।

journal.cli.brain.hold.superseded = क्रेडेंशियल की जगह एक नया सत्यापन आ गया।

journal.cli.brain.hold.unavailable = क्रेडेंशियल पर अस्थायी रोक की स्थिति उपलब्ध नहीं है।

journal.cli.brain.ready.byo = विश्लेषण तैयार है: आपका अपना मॉडल

journal.cli.brain.ready.byo.checked = विश्लेषण तैयार है: आपका अपना मॉडल, { $age } पहले जाँच हुई

journal.cli.brain.ready.byo.model = विश्लेषण तैयार है: आपका अपना मॉडल { $model }

journal.cli.brain.ready.byo.model.checked = विश्लेषण तैयार है: आपका अपना मॉडल { $model }, { $age } पहले जाँच हुई

journal.cli.brain.ready.local = विश्लेषण तैयार है: स्थानीय विश्लेषण

journal.cli.brain.ready.local.checked = विश्लेषण तैयार है: स्थानीय विश्लेषण, { $age } पहले जाँच हुई

journal.cli.brain.ready.local.model = विश्लेषण तैयार है: स्थानीय विश्लेषण { $model }

journal.cli.brain.ready.local.model.checked = विश्लेषण तैयार है: स्थानीय विश्लेषण { $model }, { $age } पहले जाँच हुई

journal.cli.brain.ready.other = विश्लेषण तैयार है: { $lane }

journal.cli.brain.ready.other.checked = विश्लेषण तैयार है: { $lane }, { $age } पहले जाँच हुई

journal.cli.brain.ready.other.model = विश्लेषण तैयार है: { $lane } { $model }

journal.cli.brain.ready.other.model.checked = विश्लेषण तैयार है: { $lane } { $model }, { $age } पहले जाँच हुई

journal.cli.brain.ready.spp = विश्लेषण तैयार है: गोपनीय प्रोसेसिंग

journal.cli.brain.ready.spp.checked = विश्लेषण तैयार है: गोपनीय प्रोसेसिंग, तैयारी की जाँच { $age } पहले हुई

journal.cli.brain.ready.spp.model = विश्लेषण तैयार है: गोपनीय प्रोसेसिंग { $model }

journal.cli.brain.ready.spp.model.checked = विश्लेषण तैयार है: गोपनीय प्रोसेसिंग { $model }, तैयारी की जाँच { $age } पहले हुई

journal.cli.brain.ready.unknown = विश्लेषण तैयार है: तरीका पता नहीं है

journal.cli.brain.ready.unknown.checked = विश्लेषण तैयार है: तरीका पता नहीं है, { $age } पहले जाँच हुई

journal.cli.brain.ready.unknown.model = विश्लेषण तैयार है: तरीका पता नहीं है { $model }

journal.cli.brain.ready.unknown.model.checked = विश्लेषण तैयार है: तरीका पता नहीं है { $model }, { $age } पहले जाँच हुई

journal.cli.brain.settlement.fingerprint.changed = सत्यापन के बाद सुरक्षित फ़िंगरप्रिंट कुंजी बदल गई।

journal.cli.brain.settlement.publication.changed = प्रकाशन के बाद क्रेडेंशियल का सत्यापन बदल गया।

journal.cli.brain.settlement.root.changed = स्वीकृत जर्नल का पाथ बदल गया।

journal.cli.brain.settlement.selection.changed = रीफ़्रेश के दौरान चुना हुआ क्रेडेंशियल बदल गया।

journal.cli.brain.settlement.unconfirmed = क्रेडेंशियल का सत्यापन प्रकाशित होने की पुष्टि नहीं हुई।

journal.cli.brain.settlement.validation.changed = रीफ़्रेश के बाद क्रेडेंशियल का सत्यापन बदल गया।

journal.cli.brain.usage = इस्तेमाल: { $syntax }

journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker = जाँच की समेकित स्थिति के लिए उससे मेल खाता जाँच चिह्न चाहिए।

journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence = जाँच का कारण इस घटक का मान्य प्रमाण नहीं है।

journal.cli.brain.validation.component.status.does.not.match.reason.aggregate = घटक की स्थिति कारणों की समेकित स्थिति से मेल नहीं खाती।

journal.cli.brain.validation.detail = { $field }: { $reason }

journal.cli.brain.validation.diagnostic.enum.value.not.allowed = इस डायग्नोस्टिक enum मान की अनुमति नहीं है।

journal.cli.brain.validation.diagnostic.key.not.allowed = इस डायग्नोस्टिक कुंजी की अनुमति नहीं है।

journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string = डायग्नोस्टिक मान enum स्ट्रिंग होना चाहिए।

journal.cli.brain.validation.does.not.match.aggregate.state = { $token_aggregate_state } से मेल नहीं खाता।

journal.cli.brain.validation.expected.sha256.hex.string = { $token_sha_256 } हेक्स स्ट्रिंग चाहिए।

journal.cli.brain.validation.is.required.when.status.is.ok = स्थिति ok होने पर यह ज़रूरी है।

journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause = अधिक प्राथमिकता वाला कारण नहीं है और इस प्रोसेसिंग तरीके का प्रमाण भी नहीं है।

journal.cli.brain.validation.must.be.a.non.negative.integer = ऋणेतर पूर्णांक होना चाहिए।

journal.cli.brain.validation.must.be.a.sha256.hex.digest = { $token_sha_256 } हेक्स डाइजेस्ट होना चाहिए।

journal.cli.brain.validation.must.be.a.string = स्ट्रिंग होनी चाहिए।

journal.cli.brain.validation.must.be.a.string.or.null = स्ट्रिंग या null होना चाहिए।

journal.cli.brain.validation.must.be.an.integer = पूर्णांक होना चाहिए।

journal.cli.brain.validation.must.be.an.iso8601.timestamp = { $token_iso_8601 } टाइमस्टैम्प होना चाहिए।

journal.cli.brain.validation.must.be.an.object = ऑब्जेक्ट होना चाहिए।

journal.cli.brain.validation.must.be.evidence.recordable = प्रमाण के तौर पर दर्ज होने योग्य होना चाहिए।

journal.cli.brain.validation.must.be.non.empty = खाली नहीं होना चाहिए।

journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready = { $token_aggregate_state } का मान ready होने पर यह null होना चाहिए।

journal.cli.brain.validation.must.be.provider.key.invalid = मान { $token_provider_key_invalid } होना चाहिए।

journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready = { $token_aggregate_state } का मान ready न होने पर इसे सेट करना ज़रूरी है।

journal.cli.brain.validation.non.ok.evidence.requires.reason = ok के अलावा किसी स्थिति के प्रमाण में कारण देना ज़रूरी है।

journal.cli.brain.validation.not.attempted.is.only.valid.for.generate = { $token_not_attempted } सिर्फ़ generate के लिए मान्य है।

journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason = { $token_not_attempted } का कारण वही होना चाहिए जो इसे रोकने वाली पूर्वशर्त का कारण है।

journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite = { $token_not_attempted } के लिए ऐसी पूर्वशर्त चाहिए जिसकी स्थिति ok न हो।

journal.cli.brain.validation.ok.evidence.requires.null.reason = ok स्थिति के प्रमाण में कारण null होना चाहिए।

journal.cli.brain.validation.prerequisite.renewal.requires.ok.or.declared.failure = पूर्वशर्त के नवीनीकरण के लिए ok या घोषित विफलता चाहिए।

journal.cli.brain.validation.reason.not.allowed.for.evidence.component = प्रमाण के इस घटक के लिए यह कारण मान्य नहीं है।

journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence = रिकॉर्ड की समेकित स्थिति या कारण प्रमाण से मेल नहीं खाता।

journal.cli.brain.validation.unknown.field = अज्ञात फ़ील्ड

journal.cli.brain.validation.unknown.top.level.field = सबसे ऊपरी स्तर पर अज्ञात फ़ील्ड

journal.cli.brain.validation.unknown.value = अज्ञात मान

journal.cli.brain.validation.unsupported.binding.version = बाइंडिंग का यह वर्शन समर्थित नहीं है।

journal.cli.brain.validation.unsupported.schema.version = स्कीमा का यह वर्शन समर्थित नहीं है।

journal.cli.brain.writer.active.brain.fingerprint.is.unavailable = सक्रिय विश्लेषण का फ़िंगरप्रिंट उपलब्ध नहीं है।

journal.cli.brain.writer.brain.abandon.reason.is.not.recordable.evidence = विश्लेषण छोड़ने का कारण प्रमाण के तौर पर दर्ज नहीं किया जा सकता।

journal.cli.brain.writer.brain.fingerprint.changed = विश्लेषण का फ़िंगरप्रिंट बदल गया।

journal.cli.brain.writer.brain.fingerprint.key.is.unavailable = विश्लेषण की फ़िंगरप्रिंट कुंजी उपलब्ध नहीं है।

journal.cli.brain.writer.brain.lane.changed = विश्लेषण का तरीका बदल गया।

journal.cli.brain.writer.brain.prerequisite.evidence.is.unsafe = विश्लेषण की पूर्वशर्त का प्रमाण सुरक्षित नहीं है।

journal.cli.brain.writer.brain.record.changed.during.inspection = निरीक्षण के दौरान विश्लेषण का रिकॉर्ड बदल गया।

journal.cli.brain.writer.brain.refresh.checking.marker.is.absent = विश्लेषण रीफ़्रेश की जाँच का संकेतक मौजूद नहीं है।

journal.cli.brain.writer.brain.refresh.permit.expired = विश्लेषण रीफ़्रेश करने की अनुमति की अवधि खत्म हो गई।

journal.cli.brain.writer.brain.refresh.record.revision.changed = विश्लेषण रीफ़्रेश के रिकॉर्ड का रिविज़न बदल गया।

journal.cli.brain.writer.brain.refresh.revision.changed = विश्लेषण रीफ़्रेश का रिविज़न बदल गया।

journal.cli.brain.writer.brain.refresh.run.id.changed = विश्लेषण रीफ़्रेश रन की ID बदल गई।

journal.cli.brain.writer.brain.runtime.failure.marker.changed = विश्लेषण की रनटाइम विफलता का संकेतक बदल गया।

journal.cli.brain.writer.configuration.rejection.changed.after.publication = प्रकाशन के बाद कॉन्फ़िगरेशन अस्वीकृति बदल गई।

journal.cli.brain.writer.credential.authority.changed.during.inspection = निरीक्षण के दौरान क्रेडेंशियल का प्रामाणिक रिकॉर्ड बदल गया।

journal.cli.brain.writer.credential.authority.changed.during.observation = अवलोकन के दौरान क्रेडेंशियल का प्रामाणिक रिकॉर्ड बदल गया।

journal.cli.brain.writer.credential.authority.is.not.an.object = क्रेडेंशियल का प्रामाणिक रिकॉर्ड ऑब्जेक्ट नहीं है।

journal.cli.brain.writer.credential.authority.is.unreadable = क्रेडेंशियल का प्रामाणिक रिकॉर्ड पढ़ा नहीं जा सकता।

journal.cli.brain.writer.credential.binding.authority.could.not.be.read.error = क्रेडेंशियल बाइंडिंग का प्रामाणिक रिकॉर्ड नहीं पढ़ा जा सका: { $error }

journal.cli.brain.writer.credential.hold.authority.changed = क्रेडेंशियल पर अस्थायी रोक का प्रामाणिक रिकॉर्ड बदल गया।

journal.cli.brain.writer.credential.hold.authority.is.not.an.object = क्रेडेंशियल पर अस्थायी रोक का प्रामाणिक रिकॉर्ड ऑब्जेक्ट नहीं है।

journal.cli.brain.writer.credential.hold.authority.is.unreadable.error = क्रेडेंशियल पर अस्थायी रोक का प्रामाणिक रिकॉर्ड पढ़ा नहीं जा सकता: { $error }

journal.cli.brain.writer.credential.observation.authority.is.not.an.object = क्रेडेंशियल अवलोकन का प्रामाणिक रिकॉर्ड ऑब्जेक्ट नहीं है।

journal.cli.brain.writer.credential.observation.authority.is.unreadable = क्रेडेंशियल अवलोकन का प्रामाणिक रिकॉर्ड पढ़ा नहीं जा सकता।

journal.cli.brain.writer.credential.observation.changed.during.refresh = रीफ़्रेश के दौरान क्रेडेंशियल का अवलोकन बदल गया।

journal.cli.brain.writer.credential.observation.changed.during.work = काम के दौरान क्रेडेंशियल का अवलोकन बदल गया।

journal.cli.brain.writer.credential.observation.identity.is.invalid = क्रेडेंशियल अवलोकन की पहचान अमान्य है।

journal.cli.brain.writer.credential.observation.lacks.original.binding = क्रेडेंशियल अवलोकन में मूल बाइंडिंग नहीं है।

journal.cli.brain.writer.credential.observations.are.not.an.object = क्रेडेंशियल अवलोकनों का रिकॉर्ड ऑब्जेक्ट नहीं है।

journal.cli.brain.writer.credential.process.state.changed.during.inspection = निरीक्षण के दौरान क्रेडेंशियल प्रक्रिया की स्थिति बदल गई।

journal.cli.brain.writer.credential.publication.reservation.is.absent = क्रेडेंशियल प्रकाशित करने का आरक्षित स्लॉट मौजूद नहीं है।

journal.cli.brain.writer.credential.rejection.changed.after.publication = प्रकाशन के बाद क्रेडेंशियल अस्वीकृति बदल गई।

journal.cli.brain.writer.credential.rejection.changed.during.refresh = रीफ़्रेश के दौरान क्रेडेंशियल अस्वीकृति बदल गई।

journal.cli.brain.writer.credential.rejection.changed.during.validation = सत्यापन के दौरान क्रेडेंशियल अस्वीकृति बदल गई।

journal.cli.brain.writer.field.must.be.an.object = { $field } ऑब्जेक्ट होना चाहिए।

journal.cli.brain.writer.protected.fingerprint.key.changed.after.rejection = अस्वीकृति के बाद सुरक्षित फ़िंगरप्रिंट कुंजी बदल गई।

journal.cli.brain.writer.protected.fingerprint.key.changed.during.admission = प्रवेश की अनुमति देते समय सुरक्षित फ़िंगरप्रिंट कुंजी बदल गई।

journal.cli.brain.writer.protected.fingerprint.key.changed.during.inspection = निरीक्षण के दौरान सुरक्षित फ़िंगरप्रिंट कुंजी बदल गई।

journal.cli.brain.writer.protected.fingerprint.key.changed.during.validation = सत्यापन के दौरान सुरक्षित फ़िंगरप्रिंट कुंजी बदल गई।

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.a.credential.binding.exists = क्रेडेंशियल बाइंडिंग मौजूद है, लेकिन सुरक्षित फ़िंगरप्रिंट कुंजी नहीं है।

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.credential.authority.exists = क्रेडेंशियल का प्रामाणिक रिकॉर्ड मौजूद है, लेकिन सुरक्षित फ़िंगरप्रिंट कुंजी नहीं है।

journal.cli.brain.writer.protected.fingerprint.key.is.unavailable = सुरक्षित फ़िंगरप्रिंट कुंजी उपलब्ध नहीं है।

journal.cli.brain.writer.reason.is.not.recordable.evidence = कारण प्रमाण के तौर पर दर्ज नहीं किया जा सकता।

journal.cli.brain.writer.rejected.refresh.receipt.does.not.match.its.probe = अस्वीकृत रीफ़्रेश की पुष्टि उसकी जाँच से मेल नहीं खाती।

journal.cli.brain.writer.rejection.receipt.root.provider.changed = अस्वीकृति की पुष्टि की रूट डायरेक्टरी या प्रदाता बदल गया।

journal.cli.brain.writer.settled.credential.observation.changed.during.work = काम के दौरान क्रेडेंशियल का अंतिम अवलोकन बदल गया।

journal.cli.brain.writer.validation.result.does.not.match.its.credential = सत्यापन का नतीजा उसके क्रेडेंशियल से मेल नहीं खाता।

journal.cli.brain.writer.validation.result.is.not.an.object = सत्यापन का नतीजा ऑब्जेक्ट नहीं है।

journal.cli.depict.admission = जर्नल की प्रक्रिया को चलाने की अनुमति नहीं मिली: { $detail }

journal.cli.depict.admission.binding.mismatch = लॉन्च की इंस्टॉलेशन बाइंडिंग मेल नहीं खाती।

journal.cli.depict.admission.birth.invalid = { $linux } प्रोसेस के शुरू होने के रिकॉर्ड में { $boot } का फ़ॉर्मैट गलत है।

journal.cli.depict.admission.birth.position = { $linux } प्रोसेस के शुरू होने के रिकॉर्ड में पंक्ति { $line }, कॉलम { $column } पर { $boot } का फ़ॉर्मैट गलत है।

journal.cli.depict.admission.byte.count = लॉन्च पाइप ने बाइट की अमान्य संख्या लौटाई।

journal.cli.depict.admission.cleanup.pending = पिछले लॉन्च की { $io } सफ़ाई अब भी अधूरी है।

journal.cli.depict.admission.commit.mismatch = लॉन्च की अनुमति का कमिट मेल नहीं खाता।

journal.cli.depict.admission.deadline.elapsed = लॉन्च की समय सीमा बीत गई।

journal.cli.depict.admission.deadline.invalid = { $windows } लॉन्च की समय सीमा अमान्य है या बीत गई है।

journal.cli.depict.admission.descriptor.encoding = { $windows } लॉन्च डिस्क्रिप्टर { $unicode } में नहीं है।

journal.cli.depict.admission.descriptor.size = { $windows } लॉन्च डिस्क्रिप्टर तय आकार से बड़ा है।

journal.cli.depict.admission.endpoint = लॉन्च एंडपॉइंट अमान्य है।

journal.cli.depict.admission.entry.hosted = होस्ट की गई प्रविष्टि पर इंस्टॉल किया हुआ काम

journal.cli.depict.admission.entry.mismatch = लॉन्च का प्रकार या इंस्टॉल की गई कार्रवाई मेल नहीं खाती।

journal.cli.depict.admission.frame.size = लॉन्च फ़्रेम का आकार अमान्य है।

journal.cli.depict.admission.grant.access = लॉन्च हैंडल की पहुँच या उसका प्रकार दी गई अनुमति से मेल नहीं खाता।

journal.cli.depict.admission.grant.disk = लॉन्च की अनुमति किसी डिस्क फ़ाइल के लिए नहीं है।

journal.cli.depict.admission.grant.duplicate = लॉन्च हैंडल या अनुमति का प्रकार दोहराया गया है।

journal.cli.depict.admission.grant.ordinary = लॉन्च की अनुमति किसी सामान्य डिस्क फ़ाइल के लिए नहीं है।

journal.cli.depict.admission.guard.duplicate = इंस्टॉलेशन सुरक्षा जाँच: पहचान जाँच { $field } दोहराई गई है।

journal.cli.depict.admission.guard.encoding = इंस्टॉलेशन सुरक्षा जाँच { $unicode } में नहीं है।

journal.cli.depict.admission.guard.invalid = इंस्टॉलेशन सुरक्षा जाँच: पहचान जाँच { $field } अमान्य है।

journal.cli.depict.admission.guard.mismatch = लॉन्च की सुरक्षा जाँच के मान मिले हुए जाँच मानों से अलग हैं।

journal.cli.depict.admission.guard.missing = इंस्टॉलेशन सुरक्षा जाँच: पहचान जाँच के फ़ील्ड अधूरे हैं।

journal.cli.depict.admission.handle.invalid = ट्रांसफ़र किया गया हैंडल अमान्य है।

journal.cli.depict.admission.identity.io.local.folder = ज्ञात फ़ोल्डर { $local_data } का पाथ पता करना: { $error }

journal.cli.depict.admission.identity.io.marker.clone = अपनाने का संकेतक कॉपी करना: { $error }

journal.cli.depict.admission.identity.io.marker.read = अपनाने का संकेतक पढ़ना: { $error }

journal.cli.depict.admission.identity.io.marker.stat = अपनाने के संकेतक का stat: { $error }

journal.cli.depict.admission.identity.io.namespace.read = नेमस्पेस डायरेक्टरी पढ़ना: { $error }

journal.cli.depict.admission.identity.io.owner.open = मालिक की डायरेक्टरी खोलना: { $error }

journal.cli.depict.admission.identity.io.record.read = पहचान रिकॉर्ड पढ़ना: { $error }

journal.cli.depict.admission.identity.io.record.stat = पहचान रिकॉर्ड का stat: { $error }

journal.cli.depict.admission.identity.io.root = रूट का मानक पाथ निकालना: { $error }

journal.cli.depict.admission.identity.io.storage.attrs = स्टोरेज की विशेषताएँ पढ़ना: { $error }

journal.cli.depict.admission.identity.io.storage.file = स्टोरेज फ़ाइल खोलना: { $error }

journal.cli.depict.admission.identity.io.storage.identity = स्टोरेज की पहचान पढ़ना: { $error }

journal.cli.depict.admission.identity.io.storage.lock = पहचान का स्टोरेज लॉक करना: { $error }

journal.cli.depict.admission.identity.io.storage.open = स्टोरेज डायरेक्टरी खोलना: { $error }

journal.cli.depict.admission.identity.local.encoding = ज्ञात फ़ोल्डर { $local_data } का पाथ मान्य { $utf } में नहीं है।

journal.cli.depict.admission.identity.marker.content = अपनाने के संकेतक की सामग्री अमान्य है।

journal.cli.depict.admission.identity.marker.missing = कमिट किए गए रिकॉर्ड में अपनाने का संकेतक नहीं है।

journal.cli.depict.admission.identity.marker.orphan = अपनाने के संकेतक का कोई संबंधित रिकॉर्ड नहीं है।

journal.cli.depict.admission.identity.marker.size = अपनाने के संकेतक का आकार अमान्य है।

journal.cli.depict.admission.identity.namespace.child = नेमस्पेस में अज्ञात चाइल्ड प्रविष्टि

journal.cli.depict.admission.identity.owner.poisoned = मालिक का कोऑर्डिनेटर दूषित स्थिति में है।

journal.cli.depict.admission.identity.path.device = { $windows } के verbatim और डिवाइस पाथ स्वीकार नहीं किए जाते।

journal.cli.depict.admission.identity.path.encoding = { $windows } पाथ मान्य { $utf } में नहीं है।

journal.cli.depict.admission.identity.path.escape = { $windows } पाथ अपने पूर्ण रूट से बाहर जाता है।

journal.cli.depict.admission.identity.path.nul = { $windows } पाथ के बीच में { $nul } है।

journal.cli.depict.admission.identity.path.relative = { $windows } का पूरा पाथ देना ज़रूरी है।

journal.cli.depict.admission.identity.path.server = { $windows } के { $unc } पाथ में सर्वर नहीं है।

journal.cli.depict.admission.identity.path.share = { $windows } के { $unc } पाथ में शेयर नहीं है।

journal.cli.depict.admission.identity.path.size = पाथ { $limit } बाइट से बड़ा है।

journal.cli.depict.admission.identity.prepared = इंस्टॉलेशन का पहचान रिकॉर्ड तैयार किया गया है।

journal.cli.depict.admission.identity.record.missing = नेमस्पेस रिकॉर्ड मौजूद नहीं है।

journal.cli.depict.admission.identity.record.size = पहचान रिकॉर्ड तय सीमा से बाहर है।

journal.cli.depict.admission.identity.root.mismatch = रिकॉर्ड माँगी गई रूट डायरेक्टरी से बँधा नहीं है।

journal.cli.depict.admission.identity.storage.directory = स्टोरेज पाथ डायरेक्टरी नहीं है।

journal.cli.depict.admission.identity.storage.file = स्टोरेज पाथ सामान्य फ़ाइल नहीं है।

journal.cli.depict.admission.identity.storage.reparse = स्टोरेज पाथ एक reparse point है।

journal.cli.depict.admission.identity.tombstoned = इंस्टॉलेशन का पहचान रिकॉर्ड हटाया हुआ चिह्नित है।

journal.cli.depict.admission.nonce = लॉन्च एंडपॉइंट का nonce अमान्य है।

journal.cli.depict.admission.obsolete = { $windows } लॉन्च का संकेतक अप्रचलित है।

journal.cli.depict.admission.offer.mismatch = लॉन्च ऑफ़र का स्रोत रिकॉर्ड मेल नहीं खाता।

journal.cli.depict.admission.parent.mismatch = लॉन्च सर्वर ठीक वही प्रत्यक्ष पेरेंट नहीं है।

journal.cli.depict.admission.parent.provenance = पेरेंट लॉन्च का स्रोत रिकॉर्ड अमान्य है।

journal.cli.depict.admission.peer.unverified = पुष्टि नहीं हो सकी कि लॉन्च पाइप का दूसरा सिरा चालू है।

journal.cli.depict.admission.process.creation = मौजूदा { $windows } प्रोसेस के बनने का { $filetime } उपलब्ध नहीं है।

journal.cli.depict.admission.process.signaled = मौजूदा { $windows } प्रोसेस सिग्नल की स्थिति में है।

journal.cli.depict.admission.provenance = लॉन्च का स्रोत रिकॉर्ड अमान्य है।

journal.cli.depict.admission.record.ascii = पहचान रिकॉर्ड { $ascii } में नहीं है।

journal.cli.depict.admission.record.checksum = पहचान रिकॉर्ड का चेकसम मेल नहीं खाता।

journal.cli.depict.admission.record.field = पहचान रिकॉर्ड का { $field } अमान्य है।

journal.cli.depict.admission.record.lines = पहचान रिकॉर्ड में ठीक आठ { $linefeed } पंक्तियाँ नहीं हैं।

journal.cli.depict.admission.record.size = पहचान रिकॉर्ड { $size } से बड़ा है।

journal.cli.depict.admission.root.missing = लॉन्च एक्ज़ीक्यूटेबल की इंस्टॉलेशन रूट डायरेक्टरी नहीं है।

journal.cli.depict.admission.server.mismatch = लॉन्च पाइप सर्वर की पहचान मेल नहीं खाती।

journal.cli.depict.admission.snapshot.absent = मौजूदा प्रोसेस पेरेंट के स्नैपशॉट में नहीं है।

journal.cli.depict.admission.task.provenance = इंस्टॉल किए गए काम का स्रोत रिकॉर्ड अमान्य है।

journal.cli.depict.admission.wait.complete = लॉन्च के { $io } की प्रतीक्षा विफल रही: { $error }। { $io } रद्द करने का काम पूरा हुआ।

journal.cli.depict.admission.wait.deadline.complete = लॉन्च की समय सीमा बीत गई। { $io } रद्द करने का काम पूरा हुआ।

journal.cli.depict.admission.wait.deadline.incomplete = लॉन्च की समय सीमा बीत गई। { $io } की सफ़ाई अधूरी है और बाकी काम बना हुआ है।

journal.cli.depict.admission.wait.incomplete = लॉन्च के { $io } की प्रतीक्षा विफल रही: { $error }। { $io } की सफ़ाई अधूरी है और बाकी काम बना हुआ है।

journal.cli.depict.detection.unavailable = वस्तुओं की पहचान उपलब्ध नहीं है। { $engine } की संसाधन फ़ाइलों की जाँच या मरम्मत के लिए `{ $command }` चलाएँ।

journal.cli.depict.detection.unavailable.windows = वस्तुओं की पहचान उपलब्ध नहीं है। अपना जर्नल ठीक करें या फिर से इंस्टॉल करें।

journal.cli.depict.help = इस्तेमाल: { $syntax }

journal.cli.depict.metadata.invalid = नेटिव depict: अमान्य { $variable } { $format }

journal.cli.describe.cancelled = describe रद्द हुआ

journal.cli.describe.decode.failed = वीडियो डिकोड नहीं हो सका: { $path }

journal.cli.describe.deferred = describe बाद के लिए टला

journal.cli.describe.deferred.reason = describe बाद के लिए टला: { $reason }

journal.cli.describe.faces.skipped = चेहरों की अतिरिक्त जानकारी जोड़ने का चरण छोड़ दिया गया: { $kind }

journal.cli.describe.file.encoding = वीडियो पाथ में { $encoding } फ़ाइल नाम होना चाहिए।

journal.cli.describe.output.encode = आउटपुट एन्कोड नहीं हो सका: { $error }

journal.cli.describe.output.write = आउटपुट नहीं लिखा जा सका: { $error }

journal.cli.describe.path.config = जर्नल का पाथ नहीं पढ़ा जा सका: { $reason }

journal.cli.describe.path.home = होम डायरेक्टरी का पाथ पता नहीं चला: { $reason }

journal.cli.describe.pipeline.flat.bound = बँधी हुई डायरेक्टरी का नाम मौजूद है, लेकिन वह डायरेक्टरी नहीं है।

journal.cli.describe.pipeline.flat.create.flat.directory.child = फ़्लैट डायरेक्टरी में चाइल्ड प्रविष्टि { $path } नहीं बनाई जा सकी: { $detail }

journal.cli.describe.pipeline.flat.normal = नाम में एक ही सामान्य पाथ घटक होना चाहिए।

journal.cli.describe.pipeline.flat.read.flat.directory.identity = फ़्लैट डायरेक्टरी { $path } की पहचान नहीं पढ़ी जा सकी: { $detail }

journal.cli.describe.pipeline.flat.relative = पाथ में कम से कम एक सामान्य घटक होना चाहिए और हर घटक पोर्टेबल होना चाहिए।

journal.cli.describe.pipeline.flat.revalidate.flat.directory = फ़्लैट डायरेक्टरी { $path } का फिर सत्यापन नहीं हो सका: { $detail }

journal.cli.describe.pipeline.flat.stat.flat.directory.descendant = फ़्लैट डायरेक्टरी के नीचे की प्रविष्टि { $path } का stat विफल रहा: { $detail }

journal.cli.describe.pipeline.flat.stat.opened.flat.directory.descendant = फ़्लैट डायरेक्टरी के नीचे खोली गई प्रविष्टि { $path } का stat विफल रहा: { $detail }

journal.cli.describe.pipeline.flat.utf8 = नाम मान्य { $encoding } टेक्स्ट नहीं है।

journal.cli.describe.pipeline.frames.failed = describe के सभी फ़्रेम अनुरोध विफल रहे।

journal.cli.describe.pipeline.install.observe.installed.destination.after.move = { $path }: स्थानांतरण के बाद इंस्टॉल की गई मंज़िल की जाँच: { $detail }

journal.cli.describe.pipeline.install.reconcile.install.after.failed.move = { $path }: स्थानांतरण विफल होने के बाद इंस्टॉलेशन की स्थिति मिलाना: { $detail }

journal.cli.describe.pipeline.install.revalidate.install.paths.after.move = { $path }: स्थानांतरण के बाद इंस्टॉलेशन पाथ का फिर सत्यापन: { $detail }

journal.cli.describe.pipeline.jobs = { $flag } का मान धनात्मक होना चाहिए।

journal.cli.describe.pipeline.merge.frame = मिलाने के लिए फ़्रेम मौजूद नहीं है।

journal.cli.describe.pipeline.metadata.object = { $segment_meta } ऑब्जेक्ट होना चाहिए।

journal.cli.describe.pipeline.ocr.coverage = स्क्रीन का { $ocr } कवरेज अधूरा है। निजी फ़्रेम डायग्नोस्टिक्स में इसकी जानकारी दर्ज है।

journal.cli.describe.pipeline.ocr.publication = स्क्रीन के { $ocr } का प्रकाशन विफल रहा: { $kind }

journal.cli.describe.pipeline.ocr.retire = स्क्रीन के { $ocr } का पुराना समेकित डेटा हटाया नहीं जा सका: { $kind }

journal.cli.describe.pipeline.parent = वीडियो का पेरेंट पाथ नहीं है।

journal.cli.describe.pipeline.progress = describe के फ़्रेम समूह में कोई प्रगति नहीं हुई।

journal.cli.describe.pipeline.publish.anchor.is.not.a.mount.manager.volume.guid.path = एंकर { $manager } का वॉल्यूम { $guid } पाथ नहीं है।

journal.cli.describe.pipeline.publish.changed = तैयार किया गया प्रकाशन बदल गया।

journal.cli.describe.pipeline.publish.component = प्रकाशन पाथ का अंतिम हिस्सा सामान्य घटक नहीं है।

journal.cli.describe.pipeline.publish.current.directory.is.not.valid.utf = मौजूदा डायरेक्टरी का नाम मान्य { $encoding } में नहीं है।

journal.cli.describe.pipeline.publish.destination = प्रकाशन की मंज़िल सामान्य फ़ाइल नहीं है।

journal.cli.describe.pipeline.publish.destination.already.identifies.the.source.file = मंज़िल पहले से मूल फ़ाइल की पहचान बताती है।

journal.cli.describe.pipeline.publish.destination.changed.during.publication = प्रकाशन के दौरान मंज़िल बदल गई।

journal.cli.describe.pipeline.publish.destination.has.no.normal.name = मंज़िल का कोई सामान्य नाम नहीं है।

journal.cli.describe.pipeline.publish.destination.is.a.reparse.point = मंज़िल एक reparse point है।

journal.cli.describe.pipeline.publish.destination.is.not.a.regular.file = मंज़िल सामान्य फ़ाइल नहीं है।

journal.cli.describe.pipeline.publish.identity = तैयार किए गए प्रकाशन की पहचान बदल गई।

journal.cli.describe.pipeline.publish.identity.value.out.of.range = पहचान का मान तय सीमा से बाहर है।

journal.cli.describe.pipeline.publish.install.publication.exhausted = इंस्टॉलेशन के प्रकाशन के प्रयास खत्म हो गए।

journal.cli.describe.pipeline.publish.leaf = प्रकाशन पाथ का अंतिम हिस्सा मौजूद नहीं है।

journal.cli.describe.pipeline.publish.mode.exceeds.o = मोड { $octal } से बड़ा है।

journal.cli.describe.pipeline.publish.move.spelling.contains.an.interior.nul = स्थानांतरण के लिए दिए गए नाम के बीच में { $nul } है।

journal.cli.describe.pipeline.publish.parent = प्रकाशन की पेरेंट डायरेक्टरी मौजूद नहीं है।

journal.cli.describe.pipeline.publish.path = { $path }: { $detail }

journal.cli.describe.pipeline.publish.publication.path.is.not.valid.utf = प्रकाशन पाथ मान्य { $encoding } में नहीं है।

journal.cli.describe.pipeline.publish.published.destination.identity.does.not.match.the.live.source = प्रकाशित मंज़िल की पहचान मौजूदा स्रोत से मेल नहीं खाती।

journal.cli.describe.pipeline.publish.published.destination.is.not.a.regular.file = प्रकाशित मंज़िल सामान्य फ़ाइल नहीं है।

journal.cli.describe.pipeline.publish.published.destination.name.is.absent = प्रकाशित मंज़िल का नाम मौजूद नहीं है।

journal.cli.describe.pipeline.publish.source.and.destination.are.on.different.volumes = स्रोत और मंज़िल अलग-अलग वॉल्यूम पर हैं।

journal.cli.describe.pipeline.publish.source.and.destination.name.the.same.file = स्रोत और मंज़िल एक ही फ़ाइल बताते हैं।

journal.cli.describe.pipeline.publish.source.has.no.normal.name = स्रोत का कोई सामान्य नाम नहीं है।

journal.cli.describe.pipeline.publish.source.identity.changed.before.publication = प्रकाशन से पहले स्रोत की पहचान बदल गई।

journal.cli.describe.pipeline.publish.source.identity.is.negative = स्रोत की पहचान का मान ऋणात्मक है।

journal.cli.describe.pipeline.publish.source.name.changed.before.publication = प्रकाशन से पहले स्रोत का नाम बदल गया।

journal.cli.describe.pipeline.publish.source.name.is.absent.before.publication = प्रकाशन से पहले स्रोत का नाम मौजूद नहीं है।

journal.cli.describe.pipeline.publish.sync = describe प्रकाशन की पेरेंट डायरेक्टरी का सिंक विफल रहा: { $error }

journal.cli.describe.pipeline.publish.uncertain = { $path }: { $operation }: { $detail }

journal.cli.describe.pipeline.reappear = describe का फ़्रेम { $frame } उसी टाइमस्टैम्प के साथ फिर नहीं मिला।

journal.cli.describe.pipeline.record.parent.changed = स्क्रीन के टेक्स्ट की पेरेंट डायरेक्टरी बदल गई।

journal.cli.describe.pipeline.record.parent.plain = स्क्रीन के टेक्स्ट की पेरेंट डायरेक्टरी सामान्य डायरेक्टरी नहीं है।

journal.cli.describe.pipeline.reopen = फ़्रेम का डेटा निकालने के लिए describe वीडियो फिर नहीं खोल सका।

journal.cli.describe.pipeline.resize = वर्गीकरण के फ़्रेम का आकार नहीं बदला जा सका।

journal.cli.describe.pipeline.response.id = सत्र के जवाब में id नहीं थी।

journal.cli.describe.pipeline.response.unmatched = जवाब का कोई मिलता हुआ अनुरोध नहीं है।

journal.cli.describe.pipeline.retry.binding = { $ocr } के दोबारा प्रयास के फ़्रेम की बाइंडिंग बदल गई।

journal.cli.describe.pipeline.retry.evidence.missing = दोबारा प्रयास का प्रमाण मौजूद नहीं है।

journal.cli.describe.pipeline.retry.handler = नेटिव विफलता हैंडलर बदल गया।

journal.cli.describe.pipeline.retry.id = नेटिव दोबारा प्रयास की पहचान { $encoding } में नहीं है।

journal.cli.describe.pipeline.retry.incomplete = { $ocr } का दोबारा प्रयास आखिरी योग्य फ़्रेम तक नहीं पहुँचा।

journal.cli.describe.pipeline.retry.input.changed = पढ़ते समय दोबारा प्रयास का इनपुट बदल गया।

journal.cli.describe.pipeline.retry.input.regular = दोबारा प्रयास का इनपुट सामान्य फ़ाइल नहीं है।

journal.cli.describe.pipeline.retry.io.allocate = तैयारी के लिए अस्थायी जगह नहीं मिल सकी।

journal.cli.describe.pipeline.retry.io.dest.namespace = प्रकाशन से पहले मंज़िल का नेमस्पेस बदल गया।

journal.cli.describe.pipeline.retry.io.file.kind = प्रविष्टि सामान्य फ़ाइल नहीं है।

journal.cli.describe.pipeline.retry.io.file.reparse = प्रविष्टि एक reparse point है।

journal.cli.describe.pipeline.retry.io.fsync = { $path } की पेरेंट डायरेक्टरी के लिए fsync में समस्या हुई: { $error }

journal.cli.describe.pipeline.retry.io.parent.identity = प्रकाशन से पहले बँधी हुई पेरेंट डायरेक्टरी की पहचान बदल गई।

journal.cli.describe.pipeline.retry.io.parent.kind = पेरेंट वास्तविक डायरेक्टरी नहीं है।

journal.cli.describe.pipeline.retry.io.parent.rename = प्रकाशन से पहले पेरेंट का पाथ बदल गया।

journal.cli.describe.pipeline.retry.io.parent.reparse = पेरेंट एक reparse point है।

journal.cli.describe.pipeline.retry.io.prepare = तैयारी के दौरान अस्थायी जगह की पहचान बदल गई।

journal.cli.describe.pipeline.retry.io.stage.identity = प्रकाशन से पहले अस्थायी जगह की पहचान बदल गई।

journal.cli.describe.pipeline.retry.io.stage.namespace = प्रकाशन से पहले अस्थायी जगह का नेमस्पेस बदल गया।

journal.cli.describe.pipeline.retry.io.tmp = अलग नाम वाली अस्थायी फ़ाइल नहीं बनाई जा सकी।

journal.cli.describe.pipeline.retry.journal = नेटिव दोबारा प्रयास के लिए जर्नल मेल नहीं खाता।

journal.cli.describe.pipeline.retry.open = { $ocr } के दोबारा प्रयास के लिए वीडियो फिर नहीं खोला जा सका।

journal.cli.describe.pipeline.retry.permission.changed = नेटिव दोबारा प्रयास की अनुमति बदल गई।

journal.cli.describe.pipeline.retry.permission.missing = नेटिव दोबारा प्रयास की अनुमति मौजूद नहीं है।

journal.cli.describe.pipeline.root.canonicalize.journal.root = जर्नल की रूट डायरेक्टरी का मानक पाथ निकालना: { $detail }

journal.cli.describe.pipeline.root.cloud.files.sync.root.status.could.not.be.verified = { $cloud_files } सिंक रूट की स्थिति सत्यापित नहीं हो सकी।

journal.cli.describe.pipeline.root.filesystem.is.not.ntfs.or.refs = फ़ाइल सिस्टम { $ntfs } या { $refs } नहीं है।

journal.cli.describe.pipeline.root.filesystem.type.could.not.be.verified = फ़ाइल सिस्टम का प्रकार सत्यापित नहीं हो सका।

journal.cli.describe.pipeline.root.journal.root.contains.a.reparse.point = जर्नल की रूट डायरेक्टरी में एक reparse point है।

journal.cli.describe.pipeline.root.journal.root.contains.an.interior.nul = जर्नल की रूट डायरेक्टरी के बीच में { $nul } है।

journal.cli.describe.pipeline.root.journal.root.has.an.invalid.portable.name = जर्नल की रूट डायरेक्टरी का पोर्टेबल नाम अमान्य है।

journal.cli.describe.pipeline.root.journal.root.is.a.cloud.files.sync.root = जर्नल की रूट डायरेक्टरी एक { $cloud_files } सिंक रूट है।

journal.cli.describe.pipeline.root.journal.root.is.a.reparse.point = जर्नल की रूट डायरेक्टरी एक reparse point है।

journal.cli.describe.pipeline.root.journal.root.is.on.a.non.local.volume = जर्नल की रूट डायरेक्टरी गैर-स्थानीय वॉल्यूम पर है।

journal.cli.describe.pipeline.root.journal.root.is.on.a.ram.disk = जर्नल की रूट डायरेक्टरी { $ram } डिस्क पर है।

journal.cli.describe.pipeline.root.journal.root.is.on.removable.or.optical.media = जर्नल की रूट डायरेक्टरी हटाए जा सकने वाले या ऑप्टिकल मीडिया पर है।

journal.cli.describe.pipeline.root.journal.root.must.be.lexically.canonical = जर्नल की रूट डायरेक्टरी का पाथ अपने लिखित रूप में मानक होना चाहिए।

journal.cli.describe.pipeline.root.journal.root.must.use.a.fully.qualified.drive.path = जर्नल की रूट डायरेक्टरी के लिए ड्राइव सहित पूरा पाथ दें।

journal.cli.describe.pipeline.root.journal.root.volume.type.is.unknown = जर्नल की रूट डायरेक्टरी के वॉल्यूम का प्रकार अज्ञात है।

journal.cli.describe.pipeline.root.open.filesystem.root = फ़ाइल सिस्टम की रूट डायरेक्टरी खोलना: { $detail }

journal.cli.describe.pipeline.root.open.journal.directory = जर्नल डायरेक्टरी खोलना: { $detail }

journal.cli.describe.pipeline.root.open.journal.root = जर्नल की रूट डायरेक्टरी खोलना: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.ancestor = जर्नल की रूट डायरेक्टरी से ऊपर की डायरेक्टरी खोलना: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.namespace.watch = जर्नल की रूट डायरेक्टरी के नेमस्पेस का वॉच खोलना: { $detail }

journal.cli.describe.pipeline.root.open.verified.drive.root = सत्यापित ड्राइव की रूट डायरेक्टरी खोलना: { $detail }

journal.cli.describe.pipeline.root.open.verified.journal.root = जर्नल की सत्यापित रूट डायरेक्टरी खोलना: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.ancestor.attributes = जर्नल की रूट डायरेक्टरी से ऊपर की डायरेक्टरी की विशेषताएँ पढ़ना: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.attributes = जर्नल की रूट डायरेक्टरी की विशेषताएँ पढ़ना: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.drive.type = जर्नल की रूट डायरेक्टरी की ड्राइव का प्रकार पढ़ना: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.identity = जर्नल की रूट डायरेक्टरी की पहचान पढ़ना: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.attributes = जर्नल की रूट डायरेक्टरी के नेमस्पेस वॉच की विशेषताएँ पढ़ना: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.identity = जर्नल की रूट डायरेक्टरी के नेमस्पेस वॉच की पहचान पढ़ना: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.attributes = जर्नल की बरकरार रूट डायरेक्टरी की विशेषताएँ पढ़ना: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.identity = जर्नल की बरकरार रूट डायरेक्टरी की पहचान पढ़ना: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.attributes = सत्यापित ड्राइव की रूट डायरेक्टरी की विशेषताएँ पढ़ना: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.identity = सत्यापित ड्राइव की रूट डायरेक्टरी की पहचान पढ़ना: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.attributes = जर्नल की सत्यापित रूट डायरेक्टरी की विशेषताएँ पढ़ना: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.identity = जर्नल की सत्यापित रूट डायरेक्टरी की पहचान पढ़ना: { $detail }

journal.cli.describe.pipeline.root.read.source.file.identity = मूल फ़ाइल की पहचान पढ़ना: { $detail }

journal.cli.describe.pipeline.root.restat.acquired.journal.root = मिली हुई जर्नल रूट डायरेक्टरी का फिर stat: { $detail }

journal.cli.describe.pipeline.root.stat.acquired.journal.root = मिली हुई जर्नल रूट डायरेक्टरी का stat: { $detail }

journal.cli.describe.pipeline.root.stat.canonical.root.component = मानक रूट घटक का stat: { $detail }

journal.cli.describe.pipeline.root.stat.opened.canonical.root.component = खोले गए मानक रूट घटक का stat: { $detail }

journal.cli.describe.pipeline.root.stat.opened.filesystem.root = फ़ाइल सिस्टम की खोली गई रूट डायरेक्टरी का stat: { $detail }

journal.cli.describe.pipeline.row.frame = describe की पंक्ति में { $frame_key } नहीं था।

journal.cli.describe.pipeline.source.bytes = { $ocr } के स्रोत की बाइट बदल गईं।

journal.cli.describe.pipeline.source.changed = प्रकाशन से पहले { $ocr } का स्रोत बदल गया।

journal.cli.describe.pipeline.source.identity = { $ocr } के स्रोत की पहचान बदल गई।

journal.cli.describe.pipeline.source.open = खोलते समय { $ocr } का स्रोत बदल गया।

journal.cli.describe.pipeline.source.plain = { $ocr } का स्रोत सामान्य फ़ाइल नहीं है।

journal.cli.describe.pipeline.temp = describe के लिए अस्थायी फ़ाइल नहीं बनाई जा सकी।

journal.cli.describe.pipeline.timestamp = describe के फ़्रेम { $frame } में टाइमस्टैम्प नहीं था।

journal.cli.describe.pipeline.windows.cleanup = { $detail }। अस्थायी जगह { $stage } नहीं हटाई जा सकी: { $error }

journal.cli.describe.pipeline.windows.name.alternate.data.stream = नाम में कोलन है।

journal.cli.describe.pipeline.windows.name.control = नाम में एक कंट्रोल कैरेक्टर है।

journal.cli.describe.pipeline.windows.name.dot.component = '.' और '..' मान्य नाम नहीं हैं।

journal.cli.describe.pipeline.windows.name.empty = नाम खाली है।

journal.cli.describe.pipeline.windows.name.forbidden.character = नाम में ऐसा कैरेक्टर है जिसकी { $windows } अनुमति नहीं देता।

journal.cli.describe.pipeline.windows.name.reserved.device = यह नाम { $windows } के लिए आरक्षित है।

journal.cli.describe.pipeline.windows.name.root.or.prefix = नाम में एक ही सापेक्ष पाथ घटक होना चाहिए।

journal.cli.describe.pipeline.windows.name.separator = नाम में पाथ सेपरेटर है।

journal.cli.describe.pipeline.windows.name.too.long = नाम { $length_limit } { $encoding } बाइट से बड़ा है।

journal.cli.describe.pipeline.windows.name.trailing.dot.or.space = नाम के आखिर में बिंदु या स्पेस है।

journal.cli.describe.pipeline.windows.path.already.exists = सिर्फ़ नई डायरेक्टरी बनाने के दौरान प्रकाशन पाथ की ऊपरी डायरेक्टरी "{ $component }" दिखाई दी।

journal.cli.describe.pipeline.windows.path.classify.install.source = इंस्टॉलेशन स्रोत का वर्गीकरण: { $detail }

journal.cli.describe.pipeline.windows.path.component = प्रकाशन पाथ का घटक पोर्टेबल नहीं है: { $detail }

journal.cli.describe.pipeline.windows.path.create.publication.path.ancestor = प्रकाशन पाथ की ऊपरी डायरेक्टरी बनाना: { $detail }

journal.cli.describe.pipeline.windows.path.dot.component = प्रकाशन पाथ में '.' या '..' है।

journal.cli.describe.pipeline.windows.path.drive.relative = प्रकाशन पाथ ड्राइव के सापेक्ष है।

journal.cli.describe.pipeline.windows.path.empty = प्रकाशन पाथ खाली है।

journal.cli.describe.pipeline.windows.path.identity.changed = बरकरार रखे गए स्तर { $level } पर प्रकाशन पाथ की पहचान बदल गई।

journal.cli.describe.pipeline.windows.path.identity.mismatch = प्रकाशन पाथ की ऊपरी डायरेक्टरी "{ $component }" की पहचान बनाने और फिर खोलने के बीच बदल गई।

journal.cli.describe.pipeline.windows.path.interior.nul = प्रकाशन पाथ के बीच में { $nul } है।

journal.cli.describe.pipeline.windows.path.missing = प्रकाशन पाथ का घटक "{ $component }" मौजूद नहीं है।

journal.cli.describe.pipeline.windows.path.move.spelling.diverged = स्थानांतरण के लिए दिया गया प्रकाशन पाथ अब आखिरी पेरेंट डायरेक्टरी को नहीं बताता।

journal.cli.describe.pipeline.windows.path.not.directory = प्रकाशन पाथ का ऊपरी घटक "{ $component }" डायरेक्टरी नहीं है।

journal.cli.describe.pipeline.windows.path.not.regular.file = प्रकाशन पाथ का आखिरी घटक "{ $component }" सामान्य फ़ाइल नहीं है।

journal.cli.describe.pipeline.windows.path.open.install.source = इंस्टॉलेशन स्रोत खोलना: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.ancestor = प्रकाशन पाथ की ऊपरी डायरेक्टरी खोलना: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.anchor = प्रकाशन पाथ का एंकर खोलना: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.move.spelling = स्थानांतरण के लिए दिया गया प्रकाशन पाथ खोलना: { $detail }

journal.cli.describe.pipeline.windows.path.path.too.long = प्रकाशन पाथ की लंबाई विस्तारित सीमा से भी ज़्यादा है।

journal.cli.describe.pipeline.windows.path.query.install.path.attributes = इंस्टॉलेशन पाथ की विशेषताएँ पढ़ना: { $detail }

journal.cli.describe.pipeline.windows.path.query.install.source.identity = इंस्टॉलेशन स्रोत की पहचान पढ़ना: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.attributes = प्रकाशन पाथ की विशेषताएँ पढ़ना: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.identity = प्रकाशन पाथ की पहचान पढ़ना: { $detail }

journal.cli.describe.pipeline.windows.path.reopen.publication.path.ancestor = प्रकाशन पाथ की ऊपरी डायरेक्टरी फिर खोलना: { $detail }

journal.cli.describe.pipeline.windows.path.reparse.point = प्रकाशन पाथ का ऊपरी घटक "{ $component }" एक reparse point है।

journal.cli.describe.pipeline.windows.path.resolve.publication.path.current.directory = प्रकाशन पाथ की मौजूदा डायरेक्टरी पता करना: { $detail }

journal.cli.describe.pipeline.windows.path.revalidate.install.source.after.classification = वर्गीकरण के बाद इंस्टॉलेशन स्रोत का फिर सत्यापन: { $detail }

journal.cli.describe.pipeline.windows.path.root.only = प्रकाशन पाथ एक ड्राइव रूट है, उसमें मंज़िल नहीं है।

journal.cli.describe.pipeline.windows.path.rooted.without.drive = प्रकाशन पाथ रूट से शुरू होता है, लेकिन ड्राइव नहीं दी गई है।

journal.cli.describe.pipeline.windows.path.unc.or.device.prefix = प्रकाशन पाथ में { $unc } या डिवाइस प्रीफ़िक्स है।

journal.cli.describe.pipeline.windows.path.unstable = प्रकाशन पाथ के लिए { $manager } का वॉल्यूम { $guid } नहीं है: { $detail }

journal.cli.describe.pipeline.withdraw = स्क्रीन के { $ocr } को वापस लेने की तैयारी नहीं हो सकी: { $detail }

journal.cli.describe.settings.finite = { $setting } का मान परिमित संख्या होना चाहिए।

journal.cli.describe.settings.importance = { $setting } का मान { $ignore }, { $low }, { $normal } या { $high } होना चाहिए।

journal.cli.describe.settings.object = { $setting } ऑब्जेक्ट होना चाहिए।

journal.cli.describe.settings.string = { $setting } स्ट्रिंग होनी चाहिए।

journal.cli.describe.settings.strings = { $setting } स्ट्रिंग की ऐरे होनी चाहिए।

journal.cli.describe.settings.uint = { $setting } बिना चिह्न वाला 32-bit पूर्णांक होना चाहिए।

journal.cli.describe.stored.error.empty = { $category } के लिए खाली Markdown जवाब

journal.cli.describe.stored.error.incomplete = जानकारी निकालने का काम कभी पूरा नहीं हुआ।

journal.cli.describe.stored.error.invalid = अमान्य { $format } जवाब

journal.cli.describe.stored.error.invalid.category = { $category } के लिए अमान्य { $format } जवाब: { $error }

journal.cli.describe.stored.error.resize = जानकारी निकालने के फ़्रेम का आकार नहीं बदला जा सका।

journal.cli.describe.stored.error.schema = { $category } के लिए स्कीमा सत्यापन विफल रहा।

journal.cli.describe.stored.error.schema.detail = { $category } के लिए स्कीमा सत्यापन विफल रहा: { $errors }

journal.cli.describe.stored.error.truncated = { $category } के लिए अधूरा Markdown जवाब

journal.cli.describe.stored.note.bounded = [{ $mark }: जर्नल में लिखने से पहले निकाली गई जानकारी की लंबाई सीमित की गई। असामान्य लंबाई को सँभाला गया या काटा गया।]

journal.cli.describe.stored.note.ocr = आपकी स्क्रीन से पहचाना गया टेक्स्ट। इसमें पहचान की त्रुटियाँ हो सकती हैं। यह बताता है कि क्या दिखा, यह नहीं कि आपने क्या किया, पढ़ा या टाइप किया। पासवर्ड और अन्य गोपनीय जानकारी छिपाना पूरी कोशिश भर होता है; स्क्रीन विवरण में आप जो शामिल न करने को चुनते हैं, वह इस टेक्स्ट से नहीं हटता।

journal.cli.describe.stored.ocr.heading = { $clock } · { $category }

journal.cli.describe.usage.argument.unknown = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: अपरिचित आर्ग्युमेंट: { $argument }

journal.cli.describe.usage.backfill.arguments = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: चेहरों की पिछली जानकारी भरने के लिए { $arguments } चाहिए।

journal.cli.describe.usage.backfill.budget = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: चेहरों की पिछली जानकारी भरने की सीमा अनुमत दायरे से बाहर है।

journal.cli.describe.usage.backfill.desktop = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: चेहरों की पिछली जानकारी सिर्फ़ डेस्कटॉप जर्नल में भरी जा सकती है।

journal.cli.describe.usage.describe.repeated = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $describe_flag } एक से ज़्यादा बार दिया गया।

journal.cli.describe.usage.file.extra = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: वीडियो का सिर्फ़ एक पाथ दे सकते हैं।

journal.cli.describe.usage.file.required = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: ये आर्ग्युमेंट ज़रूरी हैं: { $file }

journal.cli.describe.usage.frames.repeated = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $frames_only_flag } एक से ज़्यादा बार दिया गया।

journal.cli.describe.usage.help = इस्तेमाल: { $syntax }

journal.cli.describe.usage.help.extra = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $help_flag } के साथ अन्य आर्ग्युमेंट नहीं दे सकते।

journal.cli.describe.usage.jobs.positive = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $jobs_flag } के लिए धनात्मक पूर्णांक चाहिए।

journal.cli.describe.usage.jobs.repeated = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $jobs_flag } एक से ज़्यादा बार दिया गया।

journal.cli.describe.usage.journal.path = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $journal_flag } के लिए पाथ चाहिए।

journal.cli.describe.usage.journal.repeated = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $journal_flag } एक से ज़्यादा बार दिया गया।

journal.cli.describe.usage.mode.required = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $frames_only_flag } या { $describe_flag } में से ठीक एक दें।

journal.cli.describe.usage.redo.mode = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $redo_flag } के लिए { $describe_flag } चाहिए।

journal.cli.describe.usage.redo.repeated = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $redo_flag } एक से ज़्यादा बार दिया गया।

journal.cli.describe.usage.registry.extra = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $category_registry_flag } के साथ अन्य आर्ग्युमेंट नहीं दे सकते।

journal.cli.describe.usage.version.extra = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: { $version_flag } के साथ अन्य आर्ग्युमेंट नहीं दे सकते।

journal.cli.grab.alternatives.days = उपलब्ध दिन (सबसे करीब के 5):

journal.cli.grab.alternatives.screens = { $day }/{ $stream }/{ $segment } में उपलब्ध स्क्रीन:

journal.cli.grab.alternatives.segments = { $day }/{ $stream } में उपलब्ध खंड:

journal.cli.grab.alternatives.streams = { $day } में उपलब्ध डेटा स्ट्रीम:

journal.cli.grab.error.captured.not.analyzed = खंड { $segment } की स्क्रीन { $screen } में वीडियो है, लेकिन विश्लेषण नहीं है

journal.cli.grab.error.day.not.found = दिन { $day } नहीं मिला।

journal.cli.grab.error.decode.failed.ids = इन ID के फ़्रेम डिकोड नहीं हो सके: { $ids }

journal.cli.grab.error.decode.invalid.rgb = वीडियो डिकोड नहीं हो सका: अमान्य RGB फ़्रेम

journal.cli.grab.error.decode.no.video = वीडियो डिकोड नहीं हो सका: वीडियो स्ट्रीम नहीं है।

journal.cli.grab.error.decode.video = वीडियो डिकोड नहीं हो सका: { $error }

journal.cli.grab.error.decoder.init = वीडियो डिकोडर शुरू नहीं हो सका: { $error }

journal.cli.grab.error.force.requires.out = { $force_flag } के लिए { $out_flag } चाहिए।

journal.cli.grab.error.frame.id.positive = फ़्रेम ID धनात्मक पूर्णांक होने चाहिए। मिला: "{ $token }"

journal.cli.grab.error.frame.id.unique = हर फ़्रेम ID अलग होनी चाहिए: { $frame_id }

journal.cli.grab.error.frame.not.found = खंड { $segment } की स्क्रीन { $screen } में फ़्रेम ID { $frame_id } नहीं मिली।

journal.cli.grab.error.invalid.frame.id = अमान्य फ़्रेम ID

journal.cli.grab.error.invalid.level4 = स्तर 4 का अमान्य पेलोड

journal.cli.grab.error.invalid.level5a = स्तर 5a का अमान्य पेलोड

journal.cli.grab.error.invalid.render.payload = दिखाने के लिए अमान्य पेलोड

journal.cli.grab.error.invalid.segment.key = खंड { $segment } की कुंजी मान्य { $format } में नहीं है।

journal.cli.grab.error.io = { $path } नहीं खोला जा सका: { $error }

journal.cli.grab.error.legacy.schema = स्क्रीन फ़ाइल का स्कीमा frame_id से पहले का है। फ़्रेम नहीं चुन सकते।

journal.cli.grab.error.multiple.ids.require.out = एक से ज़्यादा फ़्रेम ID के लिए { $out_flag } चाहिए।

journal.cli.grab.error.out.exists = आउटपुट पाथ मौजूद है ({ $force_flag } इस्तेमाल करें): { $paths }

journal.cli.grab.error.out.extension = { $out_flag } का पाथ { $extensions } पर खत्म होना चाहिए।

journal.cli.grab.error.out.filename = आउटपुट पाथ में मान्य फ़ाइल नाम नहीं है।

journal.cli.grab.error.out.requires.five.tokens = { $out_flag } के लिए day stream segment screen और frame-id चाहिए।

journal.cli.grab.error.save.image = इमेज नहीं सहेजी जा सकी: { $error }

journal.cli.grab.error.screen.not.found = { $day }/{ $stream }/{ $segment } में स्क्रीन { $screen } नहीं मिली।

journal.cli.grab.error.segment.not.found = { $day }/{ $stream } में खंड { $segment } नहीं मिला।
journal.cli.grab.error.segment.two.folders = खंड { $segment } के { $day } में दो फ़ोल्डर हैं और दोनों में स्क्रीन हैं। grab यह नहीं जान सकता कि आपको कौन-सा चाहिए, इसलिए किसी एक को सीधे खोलें:

journal.cli.grab.error.stream.not.found = { $day } में डेटा स्ट्रीम { $stream } नहीं मिली।

journal.cli.grab.error.timestamp.finite = टाइमस्टैम्प परिमित होना चाहिए।

journal.cli.grab.error.timestamp.invalid = अमान्य टाइमस्टैम्प

journal.cli.grab.error.timestamp.range = टाइमस्टैम्प तय सीमा से बाहर है।

journal.cli.grab.error.too.many.tokens = grab क्रम से दिए जाने वाले ज़्यादा से ज़्यादा 5 टोकन लेता है: day stream segment screen frame-id

journal.cli.grab.error.unsupported.level = आउटपुट का असमर्थित स्तर

journal.cli.grab.error.unsupported.level.named = आउटपुट का असमर्थित स्तर: { $level }

journal.cli.grab.error.video.missing = खंड { $segment } की स्क्रीन { $screen } का मूल वीडियो नहीं मिला।

journal.cli.grab.error.video.missing.with.reason = { $reason }। सिर्फ़ मेटाडेटा अब भी देखा जा सकता है: { $command }

journal.cli.grab.frame.note.error = त्रुटि: { $text }

journal.cli.grab.header.abs.time = फ़्रेम का पूरा समय

journal.cli.grab.header.connector = कनेक्टर

journal.cli.grab.header.day = दिन

journal.cli.grab.header.end = अंत

journal.cli.grab.header.frame.id = फ़्रेम ID

journal.cli.grab.header.frames.analyzed = विश्लेषित फ़्रेम

journal.cli.grab.header.notes = नोट

journal.cli.grab.header.position = स्थिति

journal.cli.grab.header.primary = मुख्य

journal.cli.grab.header.screen = स्क्रीन

journal.cli.grab.header.screens = स्क्रीन

journal.cli.grab.header.segment = खंड

journal.cli.grab.header.segments = खंड

journal.cli.grab.header.start = शुरू

journal.cli.grab.header.status = स्थिति

journal.cli.grab.header.stream = डेटा स्ट्रीम

journal.cli.grab.header.streams = डेटा स्ट्रीम

journal.cli.grab.header.timestamp = टाइमस्टैम्प

journal.cli.grab.level4.empty = इस स्क्रीन के विश्लेषण में कोई योग्य फ़्रेम नहीं है।

journal.cli.grab.level4.footer = जाँचें:    { $inspect_command }{ $line_break }एक सहेजें:   { $save_one_command }{ $line_break }कई सहेजें:  { $save_many_command }{ $line_break }{ $line_break }फ़्रेम ऐसे निकाले जाते हैं:{ $line_break }  फ़्रेम सहेजने के लिए grab वीडियो को शुरुआत से आपके माँगे हुए सबसे बड़े{ $line_break }  frame_id तक डिकोड करता है। एक बार में 7,12,23 सहेजना उतने ही फ़्रेम{ $line_break }  डिकोड करता है जितने अकेले 23 सहेजना। एक ही स्क्रीन के फ़्रेम साथ माँगें।{ $line_break }  कई फ़्रेम सहेजते समय भी PATH के लिए किसी इमेज फ़ाइल का नाम दें।

journal.cli.grab.level4.legacy = 0 फ़्रेम का विश्लेषण हुआ: फ़ाइल का स्कीमा frame_id से पहले का है।

journal.cli.grab.level4.missing.video = सहेजने का मोड उपलब्ध नहीं है: { $reason }।{ $line_break }ऊपर दिया फ़्रेम मेटाडेटा अब भी पढ़ सकते हैं।{ $line_break }{ $line_break }जाँचें: { $command }

journal.cli.grab.level5a.footer = सहेजें: { $save_command }{ $line_break }बैच: { $batch_command }

journal.cli.grab.level5a.frame = फ़्रेम: { $value }

journal.cli.grab.level5a.jsonl = JSONL: { $value }

journal.cli.grab.level5a.notes = नोट: { $value }

journal.cli.grab.level5a.screen = स्क्रीन: { $value }

journal.cli.grab.level5a.time = समय: { $value }

journal.cli.grab.level5a.video = वीडियो: { $value }

journal.cli.grab.missing.reason.offload = बैकअप में कॉपी बनने के बाद आपने मूल वीडियो हटा दिया

journal.cli.grab.missing.reason.owner = आपने मूल वीडियो हटा दिया

journal.cli.grab.missing.reason.policy = डेटा रखने की सेटिंग ने जिस मूल वीडियो पर निशान लगाया था, उसे आपने हटा दिया

journal.cli.grab.missing.reason.trash = मूल वीडियो ट्रैश में है। उसे सेटिंग से वापस ला सकते हैं

journal.cli.grab.missing.reason.unknown = मूल वीडियो अब आपके जर्नल में नहीं है

journal.cli.grab.next = अगला कदम: { $command }

journal.cli.grab.saved = { $path } सहेजा गया

journal.cli.grab.status.analyzed = विश्लेषण हुआ

journal.cli.grab.status.captured = वीडियो सहेजा गया, विश्लेषण उपलब्ध नहीं है

journal.cli.grab.status.missing.offload = विश्लेषण हुआ। बैकअप में कॉपी बनने के बाद आपने मूल वीडियो हटा दिया

journal.cli.grab.status.missing.owner = विश्लेषण हुआ। आपने मूल वीडियो हटा दिया

journal.cli.grab.status.missing.policy = विश्लेषण हुआ। डेटा रखने की सेटिंग ने जिस मूल वीडियो पर निशान लगाया था, उसे आपने हटा दिया

journal.cli.grab.status.missing.trash = विश्लेषण हुआ। मूल वीडियो ट्रैश में है

journal.cli.grab.status.missing.unknown = विश्लेषण हुआ। मूल वीडियो अब आपके जर्नल में नहीं है

journal.cli.maintenance.backup.erase = बैकअप से मिटाना: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending }

journal.cli.maintenance.backup.erase.error.detail = बैकअप से मिटाना: त्रुटि { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.erase.reason = बैकअप से मिटाना: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending } { $reason_field }{ $reason }

journal.cli.maintenance.backup.error = बैकअप: त्रुटि { $reason_field }{ $reason }

journal.cli.maintenance.backup.error.detail = बैकअप: त्रुटि { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.ok = बैकअप: ठीक है { $field }{ $snapshot }

journal.cli.maintenance.backup.paused = बैकअप: छोड़ा गया। बैकअप रुका है, इसलिए कोई काम नहीं चला। फिर शुरू करने के लिए `{ $resume }` चलाएँ।

journal.cli.maintenance.backup.prune.error = बैकअप की छँटाई: त्रुटि { $reason_field }{ $reason }

journal.cli.maintenance.backup.prune.error.detail = बैकअप की छँटाई: त्रुटि { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.prune.ok = बैकअप की छँटाई: ठीक है

journal.cli.maintenance.backup.prune.paused = बैकअप की छँटाई: छोड़ा गया। बैकअप रुका है, इसलिए कोई काम नहीं चला। फिर शुरू करने के लिए `{ $resume }` चलाएँ।

journal.cli.maintenance.backup.prune.skipped = बैकअप की छँटाई: छोड़ा गया

journal.cli.maintenance.backup.skipped = बैकअप: छोड़ा गया


journal.cli.maintenance.backup.unavailable = बैकअप रखरखाव की सेवाएँ उपलब्ध नहीं हैं।

journal.cli.maintenance.backup.usage.offload = इस्तेमाल: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: त्रुटि: अपरिचित आर्ग्युमेंट: { $args }

journal.cli.maintenance.backup.usage.routine = इस्तेमाल: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: त्रुटि: अपरिचित आर्ग्युमेंट: { $args }

journal.cli.maintenance.backup.verify.error = बैकअप का सत्यापन: त्रुटि { $reason_field }{ $reason }

journal.cli.maintenance.backup.verify.error.detail = बैकअप का सत्यापन: त्रुटि { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.verify.ok = बैकअप का सत्यापन: ठीक है { $field }{ $subset }

journal.cli.maintenance.backup.verify.paused = बैकअप का सत्यापन: छोड़ा गया। बैकअप रुका है, इसलिए कोई काम नहीं चला। फिर शुरू करने के लिए `{ $resume }` चलाएँ।

journal.cli.maintenance.backup.verify.skipped = बैकअप का सत्यापन: छोड़ा गया

journal.cli.maintenance.description.backup.erase = अगर आपने चुना था, तो जो सामग्री मिटाई थी उसे अपने बैकअप से भी हटाएँ।

journal.cli.maintenance.description.backup.offload = बैकअप के बाद सत्यापित मूल मीडिया हटाएँ।

journal.cli.maintenance.description.backup.prune = एन्क्रिप्टेड बैकअप में डेटा रखने की नीति लागू करें।

journal.cli.maintenance.description.backup.run = एन्क्रिप्टेड बैकअप चलाएँ।

journal.cli.maintenance.description.backup.verify = एन्क्रिप्टेड बैकअप को वापस पढ़कर सत्यापित करें।

journal.cli.maintenance.description.faces.backfill = बैठकों से प्रोफ़ाइल फ़ोटो के सुझाव अपडेट करें। पिछली बैठकें भी शामिल हैं।

journal.cli.maintenance.description.health.mark.raw = हटाने के लिए तैयार मूल मीडिया की सूची दिखाएँ।

journal.cli.maintenance.description.health.prune.logs = पुराने संचालन लॉग हटाएँ।

journal.cli.maintenance.description.retention.owner.voice.originals = "दूसरी आवाज़ें शामिल न करें" चालू रहते जिन हाल की रिकॉर्डिंग की प्रोसेसिंग हुई थी, उनका मूल ऑडियो हटाने का काम पूरा करें।

journal.cli.maintenance.description.speakers.backfill.labels = जिस ऑडियो में अभी वक्ता लेबल नहीं हैं, उसमें मॉडल इस्तेमाल किए बिना वक्ताओं के नाम दें।

journal.cli.maintenance.description.speakers.backfill.pool = पहले से टेक्स्ट में बदले ऑडियो से आवाज़ों की सूची पूरी करें, फिर अपनी आवाज़ ढूँढें।

journal.cli.maintenance.description.speakers.candidate.pair.suggestions = "सुझाव" व्यू के लिए ऐसी आवाज़ों के जोड़े ढूँढें जो एक ही व्यक्ति की हो सकती हैं।

journal.cli.maintenance.description.speakers.consolidate.pool = बिना नाम की ऐसी आवाज़ें मिलाएँ जो एक ही व्यक्ति की लगती हैं।

journal.cli.maintenance.description.speakers.discover.voices = बार-बार आने वाली आवाज़ों की पहचान का कैश अपडेट करें।

journal.cli.maintenance.description.speakers.name.variants = सुझावों के लिए वक्ताओं के नाम के दूसरे रूप ढूँढें।

journal.cli.maintenance.description.trash.erase = बीच में रुके ट्रैश के कदम पूरे करें। तय दिन बीत चुके हों तो सामग्री मिटाएँ।

journal.cli.maintenance.face.generation = चेहरों की पिछली जानकारी भरने के इस रन को अनुमति नहीं मिली।

journal.cli.maintenance.face.log.cache = चेहरों की पिछली जानकारी की स्कैन कैश सहेजी नहीं गई: { $detail }

journal.cli.maintenance.face.log.deferred = चेहरे की भागीदारी की रिकवरी बाद के लिए टली: { $detail }

journal.cli.maintenance.face.log.failed = चेहरों की पिछली जानकारी नहीं भरी जा सकी: { $detail }

journal.cli.maintenance.face.priority = चेहरों के इतिहास की प्राथमिकता उपलब्ध नहीं है: { $error }

journal.cli.maintenance.face.reconciliation = चेहरों के रिकॉर्ड का मिलान: { $error }

journal.cli.maintenance.health.config.days = { $field } का मान धनात्मक पूर्णांक होना चाहिए।

journal.cli.maintenance.health.config.enabled = { $field } का मान बूलियन होना चाहिए।

journal.cli.maintenance.health.keep = { $routine }: डेटा रखने की आपकी सेटिंग सारा मूल मीडिया रखती हैं।

journal.cli.maintenance.health.mark.entry = { $indent }{ $id }: { $reason }

journal.cli.maintenance.health.mark.refused = { $routine }: कुछ आइटम सूची में नहीं आ सके:

journal.cli.maintenance.health.mark.summary = { $routine }: नए आइटम: { $new }।{ $line_break }  मौजूदा कुल: { $total }।

journal.cli.maintenance.health.mark.unavailable = { $routine }: सूची नहीं बन सकी: { $error }

journal.cli.maintenance.health.prune.args.integer = इस्तेमाल: { $command } { $syntax }{ $line_break }{ $command }: त्रुटि: आर्ग्युमेंट { $flag }: अमान्य पूर्णांक मान: '{ $value }'

journal.cli.maintenance.health.prune.args.missing = इस्तेमाल: { $command } { $syntax }{ $line_break }{ $command }: त्रुटि: { $flag } के लिए एक आर्ग्युमेंट चाहिए।

journal.cli.maintenance.health.prune.args.positive = { $routine }: { $flag } का मान धनात्मक पूर्णांक होना चाहिए।

journal.cli.maintenance.health.prune.args.unexpected = इस्तेमाल: { $command } { $syntax }{ $line_break }{ $command }: त्रुटि: अपरिचित आर्ग्युमेंट: { $value }

journal.cli.maintenance.health.prune.class = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $indent }{ $class }: { $files } फ़ाइल, { $dirs } कैश डायरेक्टरी, { $bytes }
       *[other] { $indent }{ $class }: { $files } फ़ाइल, { $dirs } कैश डायरेक्टरियाँ, { $bytes }
    }
   *[other] { $dirs_quantity ->
        [one] { $indent }{ $class }: { $files } फ़ाइलें, { $dirs } कैश डायरेक्टरी, { $bytes }
       *[other] { $indent }{ $class }: { $files } फ़ाइलें, { $dirs } कैश डायरेक्टरियाँ, { $bytes }
    }
}

journal.cli.maintenance.health.prune.disabled = { $routine }: बंद है

journal.cli.maintenance.health.prune.halted = { $routine }: { $message }

journal.cli.maintenance.health.prune.missing = जर्नल डायरेक्टरी उपलब्ध नहीं है।

journal.cli.maintenance.health.prune.preview = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $routine }: { $files } संचालन लॉग फ़ाइल, { $dirs } कैश डायरेक्टरी, { $bytes } हटाई जाएँगी { $cutoff_field }{ $cutoff }
       *[other] { $routine }: { $files } संचालन लॉग फ़ाइल, { $dirs } कैश डायरेक्टरियाँ, { $bytes } हटाई जाएँगी { $cutoff_field }{ $cutoff }
    }
   *[other] { $dirs_quantity ->
        [one] { $routine }: { $files } संचालन लॉग फ़ाइलें, { $dirs } कैश डायरेक्टरी, { $bytes } हटाई जाएँगी { $cutoff_field }{ $cutoff }
       *[other] { $routine }: { $files } संचालन लॉग फ़ाइलें, { $dirs } कैश डायरेक्टरियाँ, { $bytes } हटाई जाएँगी { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.queue = एक लॉग हटा दिया गया, लेकिन उसका सर्च अपडेट कतार में नहीं जोड़ा जा सका: { $error }

journal.cli.maintenance.health.prune.refused = { $routine }: कुछ लॉग नहीं हटाए जा सके: { $summary }

journal.cli.maintenance.health.prune.refused.unnamed = { $routine }: कुछ लॉग नहीं हटाए जा सके। डेटा रखने के टूल ने किसी प्रविष्टि का नाम दिए बिना मना कर दिया।

journal.cli.maintenance.health.prune.result = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $routine }: { $files } संचालन लॉग फ़ाइल, { $dirs } कैश डायरेक्टरी, { $bytes } हटाई गईं { $cutoff_field }{ $cutoff }
       *[other] { $routine }: { $files } संचालन लॉग फ़ाइल, { $dirs } कैश डायरेक्टरियाँ, { $bytes } हटाई गईं { $cutoff_field }{ $cutoff }
    }
   *[other] { $dirs_quantity ->
        [one] { $routine }: { $files } संचालन लॉग फ़ाइलें, { $dirs } कैश डायरेक्टरी, { $bytes } हटाई गईं { $cutoff_field }{ $cutoff }
       *[other] { $routine }: { $files } संचालन लॉग फ़ाइलें, { $dirs } कैश डायरेक्टरियाँ, { $bytes } हटाई गईं { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.unavailable = { $routine }: लॉग नहीं हटाए जा सके: { $error }

journal.cli.maintenance.health.prune.undateable = { $indent }त्रुटि: प्रविष्टि को रखने की तारीख तय नहीं हो सकी

journal.cli.maintenance.health.prune.unreadable = { $indent }त्रुटि: { $detail }

journal.cli.maintenance.health.unavailable = जर्नल की रखरखाव सेवाएँ उपलब्ध नहीं हैं।

journal.cli.maintenance.health.usage = इस्तेमाल: { $command } { $id } { $syntax }{ $line_break }{ $command } { $id }: त्रुटि: अपरिचित आर्ग्युमेंट: { $args }

journal.cli.maintenance.help.list = इस्तेमाल: { $syntax }

journal.cli.maintenance.help.root = इस्तेमाल: { $syntax }

journal.cli.maintenance.help.run = इस्तेमाल: { $syntax }

journal.cli.maintenance.help.sync = इस्तेमाल: { $syntax }

journal.cli.maintenance.list.empty = रखरखाव का कोई काम नहीं मिला।

journal.cli.maintenance.list.heading.description = विवरण

journal.cli.maintenance.list.heading.every = अंतराल

journal.cli.maintenance.list.heading.id = ID

journal.cli.maintenance.list.heading.runtime = चलने में लगने वाला अधिकतम समय

journal.cli.maintenance.list.heading.status = स्थिति

journal.cli.maintenance.list.status.divergent = अलग

journal.cli.maintenance.list.status.missing = गायब

journal.cli.maintenance.list.status.nothere = लागू नहीं

journal.cli.maintenance.list.status.synced = सिंक पूरा

journal.cli.maintenance.missing.root = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: यह आर्ग्युमेंट चाहिए: { $argument }

journal.cli.maintenance.missing.run = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: यह आर्ग्युमेंट चाहिए: { $argument }

journal.cli.maintenance.retention.import.owed = इंपोर्ट किए गए ऑडियो की सफ़ाई अधूरी है: { $error }

journal.cli.maintenance.retention.owed = जर्नल के मालिक की आवाज़ वाले मूल ऑडियो की सफ़ाई अधूरी है: { $error }

journal.cli.maintenance.retention.summary = { $routine }: हटाए { $deleted }, रिकॉर्ड के बिना हटाए { $deleted_unrecorded }, पहले से गायब { $gone }, हटाना बाकी { $owed }, हमेशा के लिए रखे { $refused }, पुष्टि संभव नहीं { $not_provable }, कुछ बाकी नहीं { $not_owed }, व्यस्त होने से छोड़े { $skipped }, इवेंट पढ़े नहीं जा सके { $unknown }

journal.cli.maintenance.retention.usage = इस्तेमाल: { $id } कोई आर्ग्युमेंट नहीं लेता।

journal.cli.maintenance.routine.unimplemented =
    { $count_quantity ->
    [one] रखरखाव का काम { $id } अभी लागू नहीं है ({ $count } आर्ग्युमेंट आगे भेजा गया)।
       *[other] रखरखाव का काम { $id } अभी लागू नहीं है ({ $count } आर्ग्युमेंट आगे भेजे गए)।
    }

journal.cli.maintenance.routine.unknown = रखरखाव का अज्ञात काम: { $id }। उपलब्ध काम देखने के लिए `{ $command }` चलाएँ।

journal.cli.maintenance.schedule.error = { $path } पढ़ने या अपडेट करने में त्रुटि: { $error }

journal.cli.maintenance.schedule.io = शेड्यूल का I/O विफल रहा: { $detail }

journal.cli.maintenance.schedule.malformed = { $path } पर शेड्यूल की कॉन्फ़िगरेशन का फ़ॉर्मैट गलत है।

journal.cli.maintenance.schedule.metadata = शेड्यूल के मेटाडेटा की अज्ञात कुंजियाँ: { $keys }

journal.cli.maintenance.schedule.shape = { $path }: शेड्यूल की कॉन्फ़िगरेशन JSON ऑब्जेक्ट होनी चाहिए।

journal.cli.maintenance.schedule.state.shape = { $path } पर शेड्यूल की स्थिति JSON ऑब्जेक्ट होनी चाहिए।

journal.cli.maintenance.speakers.discovery.helper = वक्ताओं को ढूँढने वाला सहायक { $stage } पर विफल रहा: { $reason }

journal.cli.maintenance.speakers.discovery.input = वक्ता ढूँढने का काम विफल रहा: { $detail }

journal.cli.maintenance.speakers.error.owner.voice.look.failed = जर्नल के मालिक की आवाज़ ढूँढने का काम विफल रहा: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.consolidation.failed = संभावित वक्ताओं को मिलाना विफल रहा: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.pair.refresh.failed = संभावित वक्ताओं की जोड़ियाँ अपडेट नहीं हो सकीं: { $error }

journal.cli.maintenance.speakers.error.speaker.label.backfill.failed = वक्ताओं के पिछले लेबल नहीं भरे जा सके: { $error }

journal.cli.maintenance.speakers.error.speaker.name.variant.refresh.failed = वक्ताओं के नाम के दूसरे रूप अपडेट नहीं हो सके: { $error }

journal.cli.maintenance.speakers.not.admitted = रखरखाव शुरू होते समय वक्ताओं को ढूँढने के इस रन को अनुमति नहीं मिली।

journal.cli.maintenance.speakers.usage.backfill.labels = इस्तेमाल: { $command }

journal.cli.maintenance.speakers.usage.backfill.pool = इस्तेमाल: { $command }

journal.cli.maintenance.speakers.usage.candidate.pair.suggestions = इस्तेमाल: { $command }

journal.cli.maintenance.speakers.usage.consolidate.pool = इस्तेमाल: { $command }

journal.cli.maintenance.speakers.usage.discover.voices = इस्तेमाल: { $command }

journal.cli.maintenance.speakers.usage.name.variants = इस्तेमाल: { $command }

journal.cli.maintenance.sync.added = जोड़े गए: { $count }: { $ids }

journal.cli.maintenance.sync.added.empty = जोड़े गए: 0

journal.cli.maintenance.sync.disabled = बंद: { $count }: { $ids }

journal.cli.maintenance.sync.disabled.empty = बंद: 0

journal.cli.maintenance.sync.divergent = अलग: { $count }: { $ids }

journal.cli.maintenance.sync.divergent.empty = अलग: 0

journal.cli.maintenance.sync.removed = हटाए गए: { $count }: { $ids }

journal.cli.maintenance.sync.removed.empty = हटाए गए: 0

journal.cli.maintenance.sync.synced = सिंक हुए: { $count }: { $ids }

journal.cli.maintenance.sync.synced.empty = सिंक हुए: 0

journal.cli.maintenance.sync.warning.disabled = चेतावनी: { $id } का शेड्यूल बंद है। उसे बंद ही रखा गया।

journal.cli.maintenance.sync.warning.divergent = चेतावनी: { $id } का शेड्यूल अलग है। उसे जैसा था वैसा रखा गया।

journal.cli.maintenance.trash.erased = ट्रैश: मिटाए { $erased }, पूरे हुए { $finished }, प्रतीक्षा में { $waiting }, विफल { $failed }

journal.cli.maintenance.trash.error = ट्रैश: { $failure }

journal.cli.maintenance.trash.usage = इस्तेमाल: { $id } कोई आर्ग्युमेंट नहीं लेता।

journal.cli.maintenance.usage.face = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: अपरिचित आर्ग्युमेंट: चेहरों के रिकॉर्ड का मिलान करने के लिए अनपेक्षित आर्ग्युमेंट

journal.cli.maintenance.usage.unknown = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: अपरिचित आर्ग्युमेंट: { $arguments }

journal.cli.offload.guidance.changed.retry = मीडिया दूसरी जगह ले जाने का काम रुक गया क्योंकि चलते समय आपका जर्नल बदल गया। इस कंप्यूटर से कुछ नहीं हटाया गया। इसे फिर चलाएँ।

journal.cli.offload.guidance.changed.review = मीडिया दूसरी जगह ले जाने का काम रुक गया क्योंकि चलते समय आपका जर्नल बदल गया। इस कंप्यूटर से कुछ नहीं हटाया गया। इसके लिए मदद लें।

journal.cli.offload.guidance.clock = काम की घड़ी की पुष्टि नहीं हो सकी।

journal.cli.offload.guidance.journal = आपके जर्नल के फ़ोल्डर की पुष्टि नहीं हो सकी, इसलिए मीडिया दूसरी जगह ले जाने का काम रुक गया। इसे फिर चलाएँ, और अगर यह फिर रुक जाए, तो मदद लें।

journal.cli.offload.guidance.platform = इस प्लेटफ़ॉर्म पर मीडिया दूसरी जगह ले जाने का काम चलाना उपलब्ध नहीं है।

journal.cli.offload.guidance.start = मीडिया दूसरी जगह ले जाने का काम शुरू नहीं हुआ।

journal.cli.offload.guidance.tool = इंस्टॉल किया गया { $solstone } कमांड उसके साथ आए बैकअप टूल के साथ इस्तेमाल करें।

journal.cli.offload.guidance.unfinished = मीडिया दूसरी जगह ले जाने का काम पूरा होने से पहले रुक गया। यह किसी मूल प्रति को तब तक नहीं हटाता जब तक आपके बैकअप में उसकी कॉपी की जाँच न हो जाए। इसे फिर चलाएँ, और अगर यह फिर रुक जाए, तो मदद लें।

journal.cli.offload.stopped.archive.activity.busy = मीडिया दूसरी जगह ले जाना रुका: कोई और बैकअप या रिकवरी पहले से जारी है।

journal.cli.offload.stopped.archive.activity.unavailable = मीडिया दूसरी जगह ले जाना रुका: बैकअप या रिकवरी का काम तैयार नहीं किया जा सका।

journal.cli.offload.stopped.archive.cancelled = मीडिया दूसरी जगह ले जाना रुका: आर्काइव का काम रद्द हो गया।

journal.cli.offload.stopped.archive.clock.changed = मीडिया दूसरी जगह ले जाना रुका: आर्काइव की घड़ी पीछे चली गई।

journal.cli.offload.stopped.archive.configuration.changed = मीडिया दूसरी जगह ले जाना रुका: आर्काइव की कॉन्फ़िगरेशन बदल गई।

journal.cli.offload.stopped.archive.configuration.unavailable = मीडिया दूसरी जगह ले जाना रुका: आर्काइव की कॉन्फ़िगरेशन नहीं पढ़ी जा सकी।

journal.cli.offload.stopped.archive.credentials.expired = मीडिया दूसरी जगह ले जाना रुका: आर्काइव के क्रेडेंशियल की अवधि खत्म हो गई।

journal.cli.offload.stopped.archive.deadline.exceeded = मीडिया दूसरी जगह ले जाना रुका: आर्काइव के काम की समय सीमा पूरी हो गई।

journal.cli.offload.stopped.archive.invalid.credential.expiry = मीडिया दूसरी जगह ले जाना रुका: आर्काइव के क्रेडेंशियल की समाप्ति का समय अमान्य है।

journal.cli.offload.stopped.archive.invalid.selection = मीडिया दूसरी जगह ले जाना रुका: आर्काइव के स्रोतों में कम से कम एक पाथ दें। सभी पाथ पूर्ण हों।

journal.cli.offload.stopped.archive.journal.identity.changed = मीडिया दूसरी जगह ले जाना रुका: आपके जर्नल की पुष्टि नहीं हो सकी।

journal.cli.offload.stopped.archive.not.configured = मीडिया दूसरी जगह ले जाना रुका: आर्काइव का बैकअप कॉन्फ़िगर नहीं है।

journal.cli.offload.stopped.archive.repository.identity.changed = मीडिया दूसरी जगह ले जाना रुका: बैकअप अब मेल नहीं खाता।

journal.cli.offload.stopped.archive.repository.identity.invalid = मीडिया दूसरी जगह ले जाना रुका: बैकअप की पहचान नहीं हो सकी।

journal.cli.offload.stopped.archive.snapshot.identity.invalid = मीडिया दूसरी जगह ले जाना रुका: आर्काइव ने स्नैपशॉट की पूरी पहचान नहीं लौटाई।

journal.cli.offload.stopped.archive.source.unavailable = मीडिया दूसरी जगह ले जाना रुका: तैयार आर्काइव फ़ाइलों की पुष्टि नहीं हो सकी।

journal.cli.offload.stopped.archive.tool.unavailable = मीडिया दूसरी जगह ले जाना रुका: आर्काइव का एक टूल उपलब्ध नहीं है।

journal.cli.offload.stopped.archive.unresolved.activity = मीडिया दूसरी जगह ले जाना रुका: आपके जर्नल में अभी बैकअप या रिकवरी का काम अधूरा है।

journal.cli.offload.stopped.creation = मीडिया दूसरी जगह ले जाना रुका: प्रस्ताव बनाना पूरा नहीं हुआ।

journal.cli.offload.stopped.inputs.io = मीडिया दूसरी जगह ले जाना रुका: आपके जर्नल में एक फ़ाइल नहीं खोली या पढ़ी जा सकी।

journal.cli.offload.stopped.inputs.space = मीडिया दूसरी जगह ले जाना रुका: इस कंप्यूटर पर काफ़ी खाली जगह नहीं है ({ $available } खाली, { $required } चाहिए)।

journal.cli.offload.stopped.native.start = मीडिया दूसरी जगह ले जाना रुका: आर्काइव शुरू करने की अनुमति नहीं मिली (स्थिति { $status })।

journal.cli.offload.stopped.plan.incomplete = मीडिया दूसरी जगह ले जाना रुका: प्रस्ताव तैयार करना पूरा नहीं हुआ।

journal.cli.offload.stopped.planning = मीडिया दूसरी जगह ले जाना रुका: उसके प्रस्ताव तैयार नहीं हो सके।

journal.cli.offload.stopped.readback = मीडिया दूसरी जगह ले जाना रुका: आपके बैकअप से कॉपी वापस पढ़ना विफल रहा।

journal.cli.offload.stopped.readback.credentials.unavailable = मीडिया दूसरी जगह ले जाना रुका: आर्काइव पढ़ने के क्रेडेंशियल उपलब्ध नहीं हैं।

journal.cli.offload.stopped.readback.incomplete.discovery = मीडिया दूसरी जगह ले जाना रुका: आर्काइव की जाँच में हर नोड का हिसाब नहीं मिला।

journal.cli.offload.stopped.readback.invalid.selection = मीडिया दूसरी जगह ले जाना रुका: चुनी हुई आर्काइव फ़ाइल अमान्य है।

journal.cli.offload.stopped.readback.native.failure = मीडिया दूसरी जगह ले जाना रुका: आर्काइव की फ़ाइल तैयार नहीं की जा सकी।

journal.cli.offload.stopped.readback.not.configured = मीडिया दूसरी जगह ले जाना रुका: आर्काइव की फ़ाइलें पढ़ने की कॉन्फ़िगरेशन नहीं है।

journal.cli.offload.stopped.readback.snapshot.node.unavailable = मीडिया दूसरी जगह ले जाना रुका: आर्काइव की फ़ाइल की पुष्टि नहीं हो सकी।

journal.cli.offload.stopped.readback.target.root.changed = मीडिया दूसरी जगह ले जाना रुका: आपके जर्नल में फ़ाइल तैयार नहीं हो सकी।

journal.cli.offload.stopped.readback.tool.changed = मीडिया दूसरी जगह ले जाना रुका: इंस्टॉल किया हुआ आर्काइव टूल बदल गया। फिर कोशिश करें।

journal.cli.offload.stopped.readback.tool.failed = मीडिया दूसरी जगह ले जाना रुका: आर्काइव पढ़ने का कमांड विफल रहा।

journal.cli.offload.stopped.readback.tool.unavailable = मीडिया दूसरी जगह ले जाना रुका: इंस्टॉल किया हुआ आर्काइव टूल उपलब्ध नहीं है।

journal.cli.offload.stopped.readback.unsupported = मीडिया दूसरी जगह ले जाना रुका: इस प्लेटफ़ॉर्म पर आर्काइव की फ़ाइलें पढ़ना उपलब्ध नहीं है।

journal.cli.offload.stopped.readback.unsupported.backend = मीडिया दूसरी जगह ले जाना रुका: इस बैकअप की मंज़िल पर आर्काइव की फ़ाइलें पढ़ने की सुविधा नहीं है।

journal.cli.offload.stopped.readback.unsupported.tool.version = मीडिया दूसरी जगह ले जाना रुका: इंस्टॉल किए गए आर्काइव टूल का यह वर्शन समर्थित नहीं है।

journal.cli.offload.stopped.record = मीडिया दूसरी जगह ले जाना रुका: उसका रिकॉर्ड सहेजा नहीं जा सका।

journal.cli.offload.stopped.selection = मीडिया दूसरी जगह ले जाना रुका: चुनी हुई रिकॉर्डिंग की पुष्टि नहीं हो सकी।

journal.cli.offload.stopped.temporary.copy = मीडिया दूसरी जगह ले जाना रुका: अस्थायी कॉपी नहीं बन सकी।

journal.cli.offload.stopped.unfinished.work = मीडिया दूसरी जगह ले जाना रुका: आपके जर्नल में अब भी काम अधूरा है।

journal.cli.reprocess.empty.range = दिन { $day } से { $through } तक कोई डेटा नहीं है।

journal.cli.reprocess.facet.classification = { $path }: पहलू का वर्गीकरण अमान्य है।

journal.cli.reprocess.facet.utf8 = पहलू { $encoding } में नहीं है।

journal.cli.reprocess.help = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $line_break }जर्नल का बीता दिन फिर प्रोसेस करने के लिए भेजें{ $line_break }{ $line_break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $line_break }{ $day_column }बीता दिन { $date_format } फ़ॉर्मैट में{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_9 }यह मदद दिखाकर बाहर निकलें{ $line_break }{ $indent_2 }{ $through_option }{ $gap_2 }शामिल किया जाने वाला आखिरी दिन, { $date_format } फ़ॉर्मैट में{ $line_break }{ $syntax_continuation_13 }{ $line_break }{ $indent_2 }{ $unit_option }{ $gap_8 }दैनिक प्रोसेसिंग का एक विफल चरण फिर चलाने का अनुरोध करें{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_6 }उस इकाई का पहलू। इकाई का पहलू हो तो यह ज़रूरी है।{ $line_break }{ $indent_2 }{ $from_scratch_option }{ $gap_5 }संकेतक कायम रखकर पूरे दिन की प्रोसेसिंग फिर चलाएँ (दिन को{ $line_break }                     अपडेट हुआ चिह्नित नहीं करता){ $line_break }{ $indent_2 }{ $mark_updated_option }{ $gap_5 }दिन में नया मूल डेटा चिह्नित करें, ताकि दैनिक प्रोसेसिंग उसे{ $line_break }                     फिर कतार में लगाए, फिर कतार चलाने का संकेत दें{ $line_break }{ $indent_2 }{ $owed_option }{ $gap_13 }दिन या अवधि के बाकी दैनिक आउटपुट और उनके कारण दिखाएँ,{ $line_break }                     बिना कोई काम भेजे{ $line_break }{ $indent_2 }{ $json_option }{ $gap_13 }{ $owed_flag } के साथ हर दिन की स्थिति और संख्या बताएँ:{ $line_break }                     संकेतक, कवरेज, बने हुए दैनिक आउटपुट और{ $line_break }                     बाकी आउटपुट की कारणवार गिनती{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_6 }विस्तृत आउटपुट चालू करें{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_8 }डीबग लॉगिंग चालू करें

journal.cli.reprocess.input.day = अमान्य दिन: { $day }

journal.cli.reprocess.intent.busy = माँगा गया दिन किसी और एक्ज़ीक्यूटर के नियंत्रण में है।

journal.cli.reprocess.intent.invalid.day = काम का दिन अमान्य है।

journal.cli.reprocess.intent.uncertain = काम का अनुरोध प्रकाशित होने की पुष्टि नहीं है: { $outcome }

journal.cli.reprocess.intent.unrecognized = काम का अनुरोध पहचाना नहीं गया।

journal.cli.reprocess.native.arguments = नेटिव { $binary } { $verb } विफल रहा: आर्ग्युमेंट मान्य { $encoding } में नहीं हैं।

journal.cli.reprocess.no.data = दिन { $day } के लिए कोई डेटा नहीं है।

journal.cli.reprocess.no.engine = अभी कोई मॉडल नहीं चुना गया है। विश्लेषण में एक मॉडल चुनें, फिर कोशिश करें।

journal.cli.reprocess.owed.internal = { $flag } सिर्फ़ रिपोर्ट देता है। { $function } इस्तेमाल करें।

journal.cli.reprocess.owed.only = { $owed_flag } सिर्फ़ रिपोर्ट देता है। कोई काम नहीं भेजा गया।

journal.cli.reprocess.owed.summary = { $owed_quantity ->
    [one] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } बाकी आउटपुट, पिछले { $days } दिन में; { $unreadable } दिन नहीं पढ़े जा सके
           *[other] { $owed } बाकी आउटपुट, पिछले { $days } दिन में; { $unreadable } दिन नहीं पढ़े जा सके
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } बाकी आउटपुट, पिछले { $days } दिन में; { $unreadable } दिन नहीं पढ़े जा सके
           *[other] { $owed } बाकी आउटपुट, पिछले { $days } दिन में; { $unreadable } दिन नहीं पढ़े जा सके
        }
    }
   *[other] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } बाकी आउटपुट, पिछले { $days } दिन में; { $unreadable } दिन नहीं पढ़े जा सके
           *[other] { $owed } बाकी आउटपुट, पिछले { $days } दिन में; { $unreadable } दिन नहीं पढ़े जा सके
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } बाकी आउटपुट, पिछले { $days } दिन में; { $unreadable } दिन नहीं पढ़े जा सके
           *[other] { $owed } बाकी आउटपुट, पिछले { $days } दिन में; { $unreadable } दिन नहीं पढ़े जा सके
        }
    }
}

journal.cli.reprocess.owed.summary.causes = { $owed_quantity ->
    [one] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } बाकी आउटपुट, पिछले { $days } दिन में: { $summary }; { $unreadable } दिन नहीं पढ़े जा सके
           *[other] { $owed } बाकी आउटपुट, पिछले { $days } दिन में: { $summary }; { $unreadable } दिन नहीं पढ़े जा सके
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } बाकी आउटपुट, पिछले { $days } दिन में: { $summary }; { $unreadable } दिन नहीं पढ़े जा सके
           *[other] { $owed } बाकी आउटपुट, पिछले { $days } दिन में: { $summary }; { $unreadable } दिन नहीं पढ़े जा सके
        }
    }
   *[other] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } बाकी आउटपुट, पिछले { $days } दिन में: { $summary }; { $unreadable } दिन नहीं पढ़े जा सके
           *[other] { $owed } बाकी आउटपुट, पिछले { $days } दिन में: { $summary }; { $unreadable } दिन नहीं पढ़े जा सके
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } बाकी आउटपुट, पिछले { $days } दिन में: { $summary }; { $unreadable } दिन नहीं पढ़े जा सके
           *[other] { $owed } बाकी आउटपुट, पिछले { $days } दिन में: { $summary }; { $unreadable } दिन नहीं पढ़े जा सके
        }
    }
}

journal.cli.reprocess.past.only = reprocess सिर्फ़ बीते दिनों के लिए है (आज या आने वाले दिन की प्रोसेसिंग फिर नहीं कर सकते)।

journal.cli.reprocess.path.utf8 = स्रोत पाथ { $encoding } में नहीं है।

journal.cli.reprocess.range.plan =
    { $days_quantity ->
    [one] { $segments_quantity ->
        [one] शुरू से दोबारा प्रोसेस करने की योजना:{ $break }डेटा वाले { $days } दिन ({ $segments } खंड) कतार में जोड़े जाएँगे। प्रगति { $top } या { $health } में दिखेगी। सुपरवाइज़र के फिर शुरू होने पर भी अनुरोध बने रहते हैं। किसी दिन की प्रोसेसिंग शुरू से पूरी न हो सके तो वह सामान्य दोबारा प्रोसेसिंग के तौर पर पूरी होती है।{ $break }इसमें कई घंटे लग सकते हैं। कामों के बीच आज के काम को प्राथमिकता मिलेगी।{ $break }आगे बढ़ने के लिए { $yes } के साथ फिर चलाएँ
       *[other] शुरू से दोबारा प्रोसेस करने की योजना:{ $break }डेटा वाले { $days } दिन ({ $segments } खंड) कतार में जोड़े जाएँगे। प्रगति { $top } या { $health } में दिखेगी। सुपरवाइज़र के फिर शुरू होने पर भी अनुरोध बने रहते हैं। किसी दिन की प्रोसेसिंग शुरू से पूरी न हो सके तो वह सामान्य दोबारा प्रोसेसिंग के तौर पर पूरी होती है।{ $break }इसमें कई घंटे लग सकते हैं। कामों के बीच आज के काम को प्राथमिकता मिलेगी।{ $break }आगे बढ़ने के लिए { $yes } के साथ फिर चलाएँ
    }
       *[other] { $segments_quantity ->
        [one] शुरू से दोबारा प्रोसेस करने की योजना:{ $break }डेटा वाले { $days } दिन ({ $segments } खंड) कतार में जोड़े जाएँगे। प्रगति { $top } या { $health } में दिखेगी। सुपरवाइज़र के फिर शुरू होने पर भी अनुरोध बने रहते हैं। किसी दिन की प्रोसेसिंग शुरू से पूरी न हो सके तो वह सामान्य दोबारा प्रोसेसिंग के तौर पर पूरी होती है।{ $break }इसमें कई घंटे लग सकते हैं। कामों के बीच आज के काम को प्राथमिकता मिलेगी।{ $break }आगे बढ़ने के लिए { $yes } के साथ फिर चलाएँ
       *[other] शुरू से दोबारा प्रोसेस करने की योजना:{ $break }डेटा वाले { $days } दिन ({ $segments } खंड) कतार में जोड़े जाएँगे। प्रगति { $top } या { $health } में दिखेगी। सुपरवाइज़र के फिर शुरू होने पर भी अनुरोध बने रहते हैं। किसी दिन की प्रोसेसिंग शुरू से पूरी न हो सके तो वह सामान्य दोबारा प्रोसेसिंग के तौर पर पूरी होती है।{ $break }इसमें कई घंटे लग सकते हैं। कामों के बीच आज के काम को प्राथमिकता मिलेगी।{ $break }आगे बढ़ने के लिए { $yes } के साथ फिर चलाएँ
    }
    }

journal.cli.reprocess.range.saved =
    { $days_quantity ->
    [one] { $segments_quantity ->
        [one] { $days } दिन ({ $segments } खंड) शुरू से दोबारा प्रोसेस करने के अनुरोध सहेजे गए{ $break }प्रगति स्थिति में दिखेगी। आज के काम को प्राथमिकता मिलेगी।
       *[other] { $days } दिन ({ $segments } खंड) शुरू से दोबारा प्रोसेस करने के अनुरोध सहेजे गए{ $break }प्रगति स्थिति में दिखेगी। आज के काम को प्राथमिकता मिलेगी।
    }
       *[other] { $segments_quantity ->
        [one] { $days } दिन ({ $segments } खंड) शुरू से दोबारा प्रोसेस करने के अनुरोध सहेजे गए{ $break }प्रगति स्थिति में दिखेगी। आज के काम को प्राथमिकता मिलेगी।
       *[other] { $days } दिन ({ $segments } खंड) शुरू से दोबारा प्रोसेस करने के अनुरोध सहेजे गए{ $break }प्रगति स्थिति में दिखेगी। आज के काम को प्राथमिकता मिलेगी।
    }
    }

journal.cli.reprocess.record.invalid = दैनिक इकाई के रिकॉर्ड का फ़ॉर्मैट गलत है: दैनिक इकाई की पहचान अमान्य है।

journal.cli.reprocess.record.io = I/O त्रुटि: { $cause }

journal.cli.reprocess.record.mismatch = दैनिक इकाई के रिकॉर्ड का फ़ॉर्मैट गलत है: { $path } पर पहचान मेल नहीं खाती। अपेक्षित { $expected }, मिली { $found }।

journal.cli.reprocess.retry.accepted = यह दैनिक आउटपुट पहले से स्वीकार किया गया है।

journal.cli.reprocess.retry.disabled = दैनिक प्रोसेसिंग का काम अब चालू नहीं है।

journal.cli.reprocess.retry.invalid.day = दोबारा प्रयास का दिन अमान्य है।

journal.cli.reprocess.retry.invalid.unit = दोबारा प्रयास की इकाई अमान्य है।

journal.cli.reprocess.retry.missing = दैनिक इकाई मौजूद नहीं है।

journal.cli.reprocess.retry.missing.evidence = रोक पर रखे गए काम का प्रमाण मौजूद नहीं है।

journal.cli.reprocess.retry.no.longer.held = इकाई अब रोक पर नहीं है।

journal.cli.reprocess.retry.not.daily = यह दैनिक काम नहीं है।

journal.cli.reprocess.retry.state = इस दैनिक इकाई की मौजूदा स्थिति सुलझाए बिना फिर कोशिश नहीं कर सकते।

journal.cli.reprocess.schedule.lookback = दैनिक शेड्यूल की पिछली अवधि { $range } के बाहर है।

journal.cli.reprocess.schema.missing = स्कीमा प्रॉम्प्ट का पाथ मौजूद नहीं है।

journal.cli.reprocess.schema.name = स्कीमा एक फ़ाइल नाम होना चाहिए।

journal.cli.reprocess.shape.invalid = { $path } की संरचना अमान्य है।

journal.cli.reprocess.shape.object = संरचना की साइडकार फ़ाइल में ऑब्जेक्ट नहीं है।

journal.cli.reprocess.shape.written = लिखे गए स्रोत की संरचना अमान्य है: { $path }

journal.cli.reprocess.source.json.object = { $path } में { $encoding } ऑब्जेक्ट नहीं है।

journal.cli.reprocess.source.line.error = { $path } की पंक्ति { $line }: { $error }

journal.cli.reprocess.source.line.object = { $path } की पंक्ति { $line } ऑब्जेक्ट नहीं है।

journal.cli.reprocess.source.symlink = दैनिक स्रोत एक प्रतीकात्मक लिंक है: { $path }

journal.cli.reprocess.source.utf8 = दैनिक स्रोत पाथ { $encoding } में नहीं है।

journal.cli.reprocess.submitted.from.scratch = रीप्रोसेस (from-scratch) { $day } के लिए भेजा गया

journal.cli.reprocess.submitted.mark.updated = रीप्रोसेस (mark-updated) { $day } के लिए भेजा गया

journal.cli.reprocess.submitted.process.now = रीप्रोसेस (process-now) { $day } के लिए भेजा गया

journal.cli.reprocess.talent.overrides = { $path } से प्रोसेसिंग के काम की ओवरराइड सेटिंग नहीं पढ़ी जा सकीं।

journal.cli.reprocess.template.utf8 = टेम्पलेट का नाम { $encoding } में नहीं है।

journal.cli.reprocess.through.order = { $through_flag } का दिन शुरू के दिन के बराबर या बाद का होना चाहिए।

journal.cli.reprocess.through.required = { $through_flag } के लिए { $from_scratch_flag } चाहिए।

journal.cli.reprocess.unit.failed = दोबारा प्रोसेस करने की इकाई विफल रही: { $error }

journal.cli.reprocess.unit.saved = दिन { $day } पर { $unit } का दोबारा प्रयास करने का अनुरोध सहेजा गया।

journal.cli.reprocess.unreadable = { $day }  (पढ़ा नहीं जा सका: { $error })

journal.cli.reprocess.usage.conflict = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: त्रुटि: आर्ग्युमेंट { $option } को आर्ग्युमेंट { $previous } के साथ नहीं दे सकते।

journal.cli.reprocess.usage.missing.day = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: त्रुटि: यह आर्ग्युमेंट चाहिए: { $positional }

journal.cli.reprocess.usage.missing.value = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: त्रुटि: { $option } के लिए एक आर्ग्युमेंट चाहिए।

journal.cli.reprocess.usage.requires = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: त्रुटि: आर्ग्युमेंट { $option } के लिए { $required } चाहिए।

journal.cli.reprocess.usage.unknown = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: त्रुटि: अपरिचित आर्ग्युमेंट: { $arguments }

journal.cli.reprocess.waiting = अनुरोध सहेजा गया। इसे प्रोसेस करने के लिए { $start_command } से बैकग्राउंड सेवा शुरू करें।

journal.cli.retention.proposal.eligible = नीति के अनुसार पात्रता: Eligible { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.proposal.forever = नीति के अनुसार पात्रता: KeptForever

journal.cli.retention.proposal.no.anchor = नीति के अनुसार पात्रता: AnchorMissing { $open_brace } anchor: { $anchor } { $close_brace }

journal.cli.retention.proposal.unrecorded = प्रस्ताव दर्ज होने से पहले हटाना विफल रहा।

journal.cli.retention.proposal.young = नीति के अनुसार पात्रता: TooYoung { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.recovery.activity.binding = आपके जर्नल की जाँच नहीं हो सकी, इसलिए मिटाने का काम रुक गया।

journal.cli.retention.recovery.activity.busy = आपका जर्नल किसी दूसरे काम में व्यस्त है।

journal.cli.retention.recovery.activity.hold = हटाने का काम आगे बढ़ सके, इससे पहले जर्नल के एक दूसरे काम पर ध्यान देना होगा।

journal.cli.retention.recovery.activity.reserved = यह जगह जर्नल के एक काम के लिए आरक्षित है और हटाई नहीं जा सकती।

journal.cli.retention.recovery.path.directory = जहाँ रिकॉर्डिंग होनी चाहिए थी, वहाँ फ़ोल्डर है।

journal.cli.retention.recovery.path.invalid = यह जगह आपके जर्नल के अंदर किसी फ़ाइल को नहीं बताती।

journal.cli.retention.recovery.path.outside = यह आपके जर्नल के अंदर नहीं है, इसलिए इसे नहीं छुआ गया।

journal.cli.retention.recovery.path.permission = फ़ाइल पढ़ी या हटाई नहीं जा सकी। आम तौर पर इसकी वजह अनुमति की समस्या होती है।

journal.cli.retention.recovery.path.unavailable = फ़ाइल हटाई नहीं जा सकी। जर्नल में कोई बदलाव नहीं किया गया।

journal.cli.retention.recovery.record.prepare = इस हटाने का रिकॉर्ड तैयार नहीं हो सका।

journal.cli.retention.recovery.record.write = इस हटाने का रिकॉर्ड नहीं लिखा जा सका।

journal.cli.retention.recovery.segment.busy = एक और प्रोसेस इस खंड पर काम कर रहा है।

journal.cli.retention.recovery.segment.gone = यह खंड पहले ही हटाया जा चुका है।

journal.cli.retention.recovery.segment.live.occupied = जहाँ यह खंड था, वहाँ कुछ नया लिखा गया है। इसलिए इस खंड को अलग रखा गया है और नए डेटा के ऊपर नहीं लिखा गया।

journal.cli.retention.recovery.segment.missing = आपके जर्नल में ऐसा कोई खंड नहीं है।

journal.cli.retention.recovery.segment.staged = इस खंड को हटाने का काम अधूरा है और इसे अलग रखा गया है। काम पूरा होने तक यह बाकी खंडों की सूची में नहीं दिखेगा।

journal.cli.retention.recovery.segment.unconfirmed = इसके हट जाने की पुष्टि नहीं हो सकी, इसलिए इसे हटाया हुआ नहीं बताया जा रहा।

journal.cli.retention.recovery.segment.unfinished = इस खंड को हटाने का पिछला प्रयास पूरा नहीं हुआ। फिर कोशिश करने से पहले उसकी जाँच ज़रूरी है।

journal.cli.retention.removal.uncertain = मिटाने का काम पूरा नहीं हो सका या उसकी पुष्टि नहीं हुई। रिकवरी ज़रूरी है।

journal.cli.schedule.cell.disabled = बंद

journal.cli.schedule.cell.invalid = अमान्य

journal.cli.schedule.cell.midnight = आधी रात

journal.cli.schedule.cell.never = कभी नहीं

journal.cli.schedule.cell.now = अभी

journal.cli.schedule.config = कॉन्फ़िगरेशन: { $path }

journal.cli.schedule.empty = कोई शेड्यूल कॉन्फ़िगर नहीं है।{ $line_break }{ $line_break }यहाँ शेड्यूल जोड़ें: { $path }

journal.cli.schedule.error.cmd.invalid = शेड्यूल "{ $name }" का cmd अमान्य है।

journal.cli.schedule.error.config.malformed = { $path } पर शेड्यूल की कॉन्फ़िगरेशन का फ़ॉर्मैट गलत है।

journal.cli.schedule.error.config.not.object = { $path } पर शेड्यूल की कॉन्फ़िगरेशन JSON ऑब्जेक्ट होनी चाहिए।

journal.cli.schedule.error.config.unreadable = { $path } पर शेड्यूल की कॉन्फ़िगरेशन पढ़ी नहीं जा सकती।

journal.cli.schedule.error.entry.invalid = शेड्यूल "{ $name }" मान्य प्रविष्टि नहीं है।

journal.cli.schedule.error.state.malformed = { $path } पर शेड्यूलर की स्थिति का फ़ॉर्मैट गलत है।

journal.cli.schedule.error.state.not.object = { $path } पर शेड्यूलर की स्थिति JSON ऑब्जेक्ट होनी चाहिए।

journal.cli.schedule.error.state.unreadable = { $path } पर शेड्यूलर की स्थिति पढ़ी नहीं जा सकती।

journal.cli.schedule.header.cmd = कमांड

journal.cli.schedule.header.every = अंतराल

journal.cli.schedule.header.last.run = पिछला रन

journal.cli.schedule.header.name = नाम

journal.cli.schedule.header.next.due = अगला रन

journal.cli.schedule.tag.disabled = [बंद]

journal.cli.schedule.weekly.friday = शुक्रवार { $time }

journal.cli.schedule.weekly.monday = सोमवार { $time }

journal.cli.schedule.weekly.saturday = शनिवार { $time }

journal.cli.schedule.weekly.sunday = रविवार { $time }

journal.cli.schedule.weekly.thursday = गुरुवार { $time }

journal.cli.schedule.weekly.tuesday = मंगलवार { $time }

journal.cli.schedule.weekly.wednesday = बुधवार { $time }

journal.cli.segment.argument.missing = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: यह आर्ग्युमेंट चाहिए: { $input }

journal.cli.segment.argument.unknown = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: अपरिचित आर्ग्युमेंट: { $arguments }

journal.cli.segment.check.backward = पीछे की कड़ी

journal.cli.segment.check.chain.no.day = { $prev_day_key } के बिना { $prev_segment_key } सेट है।

journal.cli.segment.check.chain.no.successor = अगला खंड नहीं मिला, लेकिन यह डेटा स्ट्रीम का आखिरी खंड नहीं है।

journal.cli.segment.check.chain.previous = पिछला खंड मिला।

journal.cli.segment.check.chain.start = कोई पिछला खंड नहीं है।

journal.cli.segment.check.chain.tail = डेटा स्ट्रीम का आखिरी खंड

journal.cli.segment.check.content.empty = { $audio_file }, { $screen_file } या { $browser_files } नहीं हैं।

journal.cli.segment.check.content.present = सामग्री की फ़ाइलें मौजूद हैं।

journal.cli.segment.check.directory.absent = खंड की डायरेक्टरी मौजूद नहीं है।

journal.cli.segment.check.directory.exists = डायरेक्टरी मौजूद है।

journal.cli.segment.check.directory.missing = डायरेक्टरी मौजूद नहीं है।

journal.cli.segment.check.forward = आगे की कड़ी

journal.cli.segment.check.index = इंडेक्स में मौजूदगी

journal.cli.segment.check.index.absent = जर्नल का इंडेक्स उपलब्ध नहीं है।

journal.cli.segment.check.index.error = जर्नल इंडेक्स में त्रुटि: { $error } (चलाएँ: { $index_command })

journal.cli.segment.check.index.missing = खंड इंडेक्स में नहीं है।

journal.cli.segment.check.index.present = खंड इंडेक्स में है।

journal.cli.segment.check.marker.exists = { $stream_file } मौजूद है।

journal.cli.segment.check.marker.invalid = { $stream_file } में अमान्य { $json_format } है।

journal.cli.segment.check.marker.missing = { $stream_file } मौजूद नहीं है।

journal.cli.segment.check.marker.no.stream = { $stream_file } में stream फ़ील्ड नहीं है।

journal.cli.segment.check.marker.valid = { $stream_file } मान्य है।

journal.cli.segment.check.next = अगला खंड { $path }

journal.cli.segment.check.previous.missing = पिछला खंड मौजूद नहीं है: { $path }

journal.cli.segment.day.empty = दिन { $day } के लिए कोई खंड नहीं मिला।

journal.cli.segment.guard.activity = यह बदलाव आगे बढ़ सके, इससे पहले जर्नल के एक दूसरे काम पर ध्यान देना होगा।

journal.cli.segment.guard.binding = जर्नल की जाँच नहीं हो सकी, इसलिए यह बदलाव रोक पर है।

journal.cli.segment.guard.reserved = यह जगह जर्नल के एक काम के लिए आरक्षित है और बदली नहीं जा सकती।

journal.cli.segment.help.inspect = इस्तेमाल: { $syntax }{ $break }{ $break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $break }{ $option_3 }खंड का पाथ: { $example_path } (जैसे{ $break }{ $syntax_line_4 }{ $break }{ $break }विकल्प:{ $break }{ $option_7 }यह मदद दिखाकर बाहर निकलें{ $break }{ $option_8 }{ $json_format } में आउटपुट दें

journal.cli.segment.help.list = इस्तेमाल: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $break }{ $option_5 }दिन { $day_format } फ़ॉर्मैट में{ $break }{ $break }विकल्प:{ $break }{ $option_8 }यह मदद दिखाकर बाहर निकलें{ $break }{ $option_9 }चुनी डेटा स्ट्रीम दिखाएँ{ $break }{ $option_10 }{ $json_format } में आउटपुट दें

journal.cli.segment.help.move = इस्तेमाल: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $syntax_line_3 }{ $break }{ $break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $break }{ $option_6 }खंड का पाथ: { $example_path } (जैसे{ $break }{ $syntax_line_7 }{ $break }{ $break }विकल्प:{ $break }{ $option_10 }यह मदद दिखाकर बाहर निकलें{ $break }{ $option_11 }मंज़िल का दिन ({ $day_format }){ $break }{ $option_12 }नया समय ({ $time_format }), मूल अवधि बनी रहेगी{ $break }{ $option_13 }बदलाव किए बिना योजना दिखाएँ{ $break }{ $option_14 }विस्तृत प्रगति दिखाएँ

journal.cli.segment.help.top = इस्तेमाल: { $syntax }{ $break }{ $break }जर्नल के खंड देखें और उनका प्रबंधन करें{ $break }{ $break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $break }{ $syntax_line_5 }{ $break }{ $option_6 }किसी दिन के खंडों की सूची दिखाएँ{ $break }{ $option_7 }खंड का मेटाडेटा दिखाएँ{ $break }{ $option_8 }खंड की अखंडता जाँचें{ $break }{ $option_9 }खंड को दूसरे दिन या समय पर ले जाएँ{ $break }{ $break }विकल्प:{ $break }{ $option_12 }यह मदद दिखाकर बाहर निकलें{ $break }{ $option_13 }विस्तृत आउटपुट चालू करें{ $break }{ $option_14 }डीबग लॉगिंग चालू करें

journal.cli.segment.help.verify = इस्तेमाल: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $break }{ $option_4 }खंड का पाथ: { $example_path }{ $break }{ $break }विकल्प:{ $break }{ $option_7 }यह मदद दिखाकर बाहर निकलें{ $break }{ $option_8 }किसी दिन के सभी खंड सत्यापित करें{ $break }{ $option_9 }{ $json_format } में आउटपुट दें

journal.cli.segment.identity.default = खंडों की सूची नहीं दी गई: "{ $default_stream }" नाम की डेटा स्ट्रीम डायरेक्टरी को रिकॉर्ड की पहचान के तौर पर लिखना संभव नहीं है: { $path }

journal.cli.segment.identity.duplicate = खंडों की सूची नहीं दी गई: कई खंडों में डेटा स्ट्रीम { $stream } की एक ही कुंजी { $key } है।

journal.cli.segment.identity.encoding = खंडों की सूची नहीं दी गई: खंड का पाथ { $encoding } में नहीं लिखा जा सकता: { $path }

journal.cli.segment.identity.refused = खंडों की सूची नहीं दी गई: { $detail }

journal.cli.segment.inspect.chain = कड़ी:

journal.cli.segment.inspect.events =
    { $quantity ->
    [one] इवेंट: { $entries } प्रविष्टि
       *[other] इवेंट: { $entries } प्रविष्टियाँ
    }

journal.cli.segment.inspect.events.tracts =
    { $quantity ->
    [one] इवेंट: { $entries } प्रविष्टि ({ $tracts })
       *[other] इवेंट: { $entries } प्रविष्टियाँ ({ $tracts })
    }

journal.cli.segment.inspect.files = फ़ाइलें ({ $count }):

journal.cli.segment.inspect.index.error = इंडेक्स: त्रुटि ({ $error })। चलाएँ: { $index_command }

journal.cli.segment.inspect.index.missing = इंडेक्स: सूची में नहीं है

journal.cli.segment.inspect.index.unavailable = इंडेक्स: उपलब्ध नहीं

journal.cli.segment.inspect.indexed =
    { $quantity ->
    [one] इंडेक्स: शामिल है ({ $chunks } हिस्सा)
       *[other] इंडेक्स: शामिल है ({ $chunks } हिस्से)
    }

journal.cli.segment.inspect.next = अगला: { $next }

journal.cli.segment.inspect.next.none = अगला: (कोई नहीं)

journal.cli.segment.inspect.next.tail = अगला: (आखिरी खंड)

journal.cli.segment.inspect.path = खंड: { $path }

journal.cli.segment.inspect.prev = पिछला: { $previous }

journal.cli.segment.inspect.prev.missing = पिछला: { $path } [गायब]

journal.cli.segment.inspect.prev.none = पिछला: (कोई नहीं)

journal.cli.segment.inspect.size = आकार: { $size }

journal.cli.segment.inspect.stream = डेटा स्ट्रीम:  { $stream }

journal.cli.segment.inspect.stream.seq = डेटा स्ट्रीम:  { $stream } (क्रम { $sequence })

journal.cli.segment.inspect.talents = प्रोसेसिंग के काम ({ $count }):

journal.cli.segment.inspect.time = समय:    { $range } ({ $seconds }s)

journal.cli.segment.list.heading.dur = अवधि

journal.cli.segment.list.heading.files = फ़ाइलें

journal.cli.segment.list.heading.segment = खंड

journal.cli.segment.list.heading.size = आकार

journal.cli.segment.list.heading.stream = डेटा स्ट्रीम

journal.cli.segment.list.heading.talents = प्रोसेसिंग के काम

journal.cli.segment.list.heading.time = समय

journal.cli.segment.missing = खंड नहीं मिला: { $path }

journal.cli.segment.move.day.format = { $to_day_flag } का फ़ॉर्मैट अमान्य है: { $to_day } ({ $date_format } चाहिए)

journal.cli.segment.move.directory.created = डायरेक्टरी बनाई गई: { $path }

journal.cli.segment.move.directory.exists = मंज़िल { $destination } पहले से मौजूद है। कोई बदलाव नहीं किया गया।

journal.cli.segment.move.directory.failed = चरण 1 में डायरेक्टरी का स्थानांतरण विफल रहा: { $error }। स्रोत और इंडेक्स अब भी प्रामाणिक हैं।

journal.cli.segment.move.directory.moved = डायरेक्टरी ले जाई गई: { $source } -> { $destination }

journal.cli.segment.move.dry = [बिना बदलाव के प्रीव्यू] कोई बदलाव नहीं किया गया।

journal.cli.segment.move.events.none = फिर लिखने के लिए { $event_file } नहीं है।

journal.cli.segment.move.events.rewritten =
    { $quantity ->
    [one] { $event_file } की { $count } पंक्ति फिर लिखी गई (दिन: { $source_day }->{ $destination_day }, खंड: { $source }->{ $destination })
       *[other] { $event_file } की { $count } पंक्तियाँ फिर लिखी गईं (दिन: { $source_day }->{ $destination_day }, खंड: { $source }->{ $destination })
    }

journal.cli.segment.move.exists = खंड { $segment } पहले से { $day }/{ $stream } में है। दूसरा समय देने के लिए { $to_time_flag } इस्तेमाल करें।

journal.cli.segment.move.fail.ambiguous =
    { $quantity ->
    [one] स्थानांतरण के बाद चरण 3 में अगली कड़ी का बदलाव असंगत है: कड़ी अस्पष्ट है। { $count } अगला खंड बिना बदलाव के रहा।
       *[other] स्थानांतरण के बाद चरण 3 में अगली कड़ी का बदलाव असंगत है: कड़ी अस्पष्ट है। { $count } अगले खंड बिना बदलाव के रहे।
    }

journal.cli.segment.move.fail.events = स्थानांतरण के बाद चरण 2 में इवेंट फिर लिखने का नतीजा असंगत है: { $detail }

journal.cli.segment.move.fail.health.marker = स्थानांतरण के बाद चरण 6 में सिस्टम की स्थिति के संकेतक का अपडेट असंगत है: { $detail }

journal.cli.segment.move.fail.search = स्थानांतरण के बाद चरण 5 में सर्च अपडेट असंगत है: सर्च अपडेट कतार में नहीं जोड़ा जा सका: { $error }

journal.cli.segment.move.fail.successor = स्थानांतरण के बाद चरण 3 में अगली कड़ी का बदलाव असंगत है: { $detail }

journal.cli.segment.move.fail.tail.locked = स्थानांतरण के बाद चरण 4 में डेटा स्ट्रीम के आखिरी खंड की मरम्मत असंगत है: स्ट्रीम रिकॉर्ड लॉक नहीं हो सका।

journal.cli.segment.move.fail.tail.malformed = स्थानांतरण के बाद चरण 4 में आखिरी खंड की मरम्मत असंगत है: डेटा स्ट्रीम रिकॉर्ड का फ़ॉर्मैट गलत है।

journal.cli.segment.move.fail.tail.no.record = स्थानांतरण के बाद चरण 4 में डेटा स्ट्रीम के आखिरी खंड की मरम्मत असंगत है: स्ट्रीम रिकॉर्ड नहीं था। पहचान फिर नहीं लिखी गई।

journal.cli.segment.move.fail.tail.write = स्थानांतरण के बाद चरण 4 में डेटा स्ट्रीम के आखिरी खंड की मरम्मत असंगत है: एक साथ पूरा प्रकाशन विफल रहा।

journal.cli.segment.move.markers.touched = सिस्टम की स्थिति के संकेतक अपडेट हुए: { $days }

journal.cli.segment.move.no.duration = स्रोत खंड की कुंजी में अवधि नहीं है।

journal.cli.segment.move.no.marker = स्रोत खंड में { $stream_file } नहीं है।

journal.cli.segment.move.no.slot = दिन { $to_day } में { $destination_segment } के पास खंड के लिए कोई जगह नहीं है।

journal.cli.segment.move.plan = स्थानांतरण: { $source } -> { $destination }

journal.cli.segment.move.plan.ambiguous =
    { $quantity ->
    [one] बदलने के लिए अगला खंड: (अस्पष्ट: { $count } अगला खंड)
       *[other] बदलने के लिए अगला खंड: (अस्पष्ट: { $count } अगले खंड)
    }

journal.cli.segment.move.plan.events = { $event_file } की पंक्तियाँ: { $count }

journal.cli.segment.move.plan.index = इंडेक्स के हिस्से: { $chunks }

journal.cli.segment.move.plan.index.error = इंडेक्स पढ़ने में त्रुटि: { $error } (हटाकर फिर इंडेक्स बनाने की कोशिश होगी। चलाएँ: { $index_command })

journal.cli.segment.move.plan.markers = सिस्टम की स्थिति के संकेतक: { $source_day }, { $destination_day }

journal.cli.segment.move.plan.successor = बदलने के लिए अगला खंड: { $path }

journal.cli.segment.move.plan.tail = बदलने के लिए अगला खंड: (कोई नहीं, डेटा स्ट्रीम का आखिरी खंड)

journal.cli.segment.move.running = स्थानांतरण जारी है…

journal.cli.segment.move.same = स्रोत और मंज़िल एक ही हैं।

journal.cli.segment.move.search.queued = सर्च अपडेट कतार में जोड़े गए।

journal.cli.segment.move.stream.mismatch = डेटा स्ट्रीम मेल नहीं खाती: पाथ में "{ $path_stream }" है, लेकिन { $stream_file } में "{ $marker_stream }" है।

journal.cli.segment.move.stream.rebuilt = डेटा स्ट्रीम की स्थिति फिर बनाई गई: { $stream }

journal.cli.segment.move.successor.none = बदलने के लिए कोई अगला खंड नहीं है (डेटा स्ट्रीम का आखिरी खंड)।

journal.cli.segment.move.successor.patched = अगला खंड बदला गया: { $path }

journal.cli.segment.move.talents = { $command } प्रभावित दिनों की दैनिक प्रोसेसिंग फिर चलाएगा।

journal.cli.segment.move.time.format = { $to_time_flag } का फ़ॉर्मैट अमान्य है: { $time } ({ $time_format } चाहिए)

journal.cli.segment.path.syntax = खंड का पाथ { $path_form } होना चाहिए (जैसे { $example })।

journal.cli.segment.relocation.deleted = खंड को उसके मालिक ने मिटाया था।

journal.cli.segment.relocation.location = खंड की जगह तय स्थानांतरण से मेल नहीं खाती।

journal.cli.segment.relocation.marker = संकेतक नहीं पढ़ा जा सका।

journal.cli.segment.status.pass = पास

journal.cli.segment.verify.day.result =
    { $quantity ->
    [one] सारांश: { $passed }/{ $total } जाँच पास
       *[other] सारांश: { $passed }/{ $total } जाँचें पास
    }

journal.cli.segment.verify.input = { $verb } के लिए खंड का पाथ या { $day_flag } चाहिए।

journal.cli.segment.verify.result =
    { $quantity ->
    [one] { $passed }/{ $total } जाँच पास
       *[other] { $passed }/{ $total } जाँचें पास
    }

journal.cli.share.activities = दिन { $day } के लिए { $facet } की गतिविधियाँ नहीं पढ़ी जा सकीं: { $detail }

journal.cli.share.activity.missing = दिन { $day } में { $facet } में "{ $activity }" गतिविधि नहीं है।

journal.cli.share.activity.unmatched = "{ $activity }" गतिविधि का { $person } से मेल नहीं है।

journal.cli.share.facets = पहलुओं की सूची नहीं बन सकी: { $detail }

journal.cli.share.failure = { $command }: { $detail }

journal.cli.share.help.match = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }पहचानी गई इकाई की ID या व्यक्ति का अनूठा नाम या दूसरा नाम{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }पढ़ने का दिन{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }सिर्फ़ यह पहलू (डिफ़ॉल्ट: सभी पहलू)

journal.cli.share.help.package = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }पहचानी गई इकाई की ID या व्यक्ति का अनूठा नाम या दूसरा नाम{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }गतिविधि का दिन{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }गतिविधि का पहलू{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_5 }गतिविधि की ID

journal.cli.share.help.root = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }जुड़े हुए व्यक्ति के साथ की गतिविधियाँ ढूँढें और देखें कि क्या साझा होगा।{ $line_break }दोनों सबकमांड जर्नल को सिर्फ़ पढ़ते हैं।{ $line_break }{ $line_break }कमांड:{ $line_break }{ $match_command }किसी व्यक्ति से मेल खाने वाली उस दिन की हर गतिविधि एक { $json } पंक्ति में दिखाएँ{ $line_break }{ $package_command }मेल खाने वाली एक गतिविधि का सीमित दायरे वाला सार पैकेज दिखाएँ

journal.cli.share.parse.argument = { $command }: त्रुटि: अपरिचित आर्ग्युमेंट "{ $argument }"

journal.cli.share.parse.duplicate = { $command }: त्रुटि: { $flag } एक से ज़्यादा बार दिया गया।

journal.cli.share.parse.encoding = { $command }: त्रुटि: आर्ग्युमेंट मान्य { $encoding } में होने चाहिए।

journal.cli.share.parse.missing = { $command }: त्रुटि: एक सबकमांड चाहिए।

journal.cli.share.parse.required = { $command }: त्रुटि: { $option } देना ज़रूरी है।

journal.cli.share.parse.unknown = { $command }: त्रुटि: अज्ञात सबकमांड "{ $argument }"

journal.cli.share.parse.value = { $command }: त्रुटि: { $flag } के लिए मान चाहिए।

journal.cli.share.provider.activity.unavailable = गतिविधि का सार उपलब्ध नहीं है: { $detail }

journal.cli.share.provider.child.cleanup = { $primary } (सफ़ाई: { $cleanup })

journal.cli.share.provider.child.exit = एग्ज़िट कोड { $code }

journal.cli.share.provider.child.exit.signal = एग्ज़िट कोड { $code }, सिग्नल { $signal }

journal.cli.share.provider.child.invalid = चाइल्ड प्रोसेस का अमान्य जवाब ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process = प्रोसेस का I/O विफल रहा: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process.cleanup = प्रोसेस का I/O विफल रहा: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }; { $cleanup_field }{ $cleanup }

journal.cli.share.provider.child.protocol = प्रोटोकॉल { $reason } ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.signal = सिग्नल { $signal }

journal.cli.share.provider.child.status.unknown = स्थिति अज्ञात है।

journal.cli.share.provider.child.truncated = { $bytes } [काटा गया]

journal.cli.share.provider.child.unavailable = उपलब्ध नहीं

journal.cli.share.provider.child.unexpected = अनपेक्षित चाइल्ड प्रोसेस ({ $status }); { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.entities.read = पहचानी गई इकाइयाँ नहीं पढ़ी जा सकीं: { $detail }

journal.cli.share.provider.entity.invalid = जर्नल की पहचानी गई इकाई { $entity } लोड नहीं हो सकी: { $detail }

journal.cli.share.provider.matching = { $entity } के लिए { $facet }/{ $day }/{ $activity } का मिलान जारी है।

journal.cli.share.provider.model.unconfigured = अभी कोई मॉडल नहीं चुना गया है। विश्लेषण में एक मॉडल चुनें।

journal.cli.share.provider.person.absent = इस जर्नल में "{ $query }" नाम का कोई व्यक्ति नहीं है।

journal.cli.share.provider.person.ambiguous = "{ $query }" एक से ज़्यादा लोगों का नाम है ({ $people })। पहचानी गई इकाई की ID इस्तेमाल करें।

journal.cli.share.provider.presence.unavailable = मौजूदगी की जाँच उपलब्ध नहीं है: { $detail }

journal.cli.share.provider.segment.unavailable = खंड का सार उपलब्ध नहीं है: { $detail }

journal.cli.share.provider.talent.invalid = प्रोसेसिंग के काम "{ $talent }" ने अमान्य { $json } लौटाया: { $error }

journal.cli.share.provider.talent.prepare = प्रोसेसिंग का काम "{ $talent }": { $detail }

journal.cli.share.provider.talent.timeout.numeric = कॉन्फ़िगरेशन "{ $talent }" में { $timeout_s_field } का मान संख्या नहीं है।

journal.cli.share.provider.talent.timeout.range = कॉन्फ़िगरेशन "{ $talent }" में { $timeout_s_field } का मान समर्थित सीमा से बाहर है।

journal.cli.share.provider.talent.tokens = प्रोसेसिंग के काम "{ $talent }" में { $max_output_tokens_field } नहीं दिया गया है।

journal.cli.share.provider.talent.type = प्रोसेसिंग के काम का असमर्थित प्रकार: { $kind }

journal.cli.share.provider.talent.unfinished = प्रोसेसिंग का काम "{ $talent }" पूरा नहीं हुआ: { $outcome }

journal.cli.share.startup.failed = { $command } विफल रहा: { $detail }

journal.cli.share.startup.runtime.current = वर्कर एक्ज़ीक्यूटेबल का पाथ पता नहीं चला: { $error }

journal.cli.share.startup.runtime.parent = वर्कर एक्ज़ीक्यूटेबल की पेरेंट डायरेक्टरी नहीं है: { $path }

journal.cli.share.startup.runtime.root = एक्ज़ीक्यूटेबल की डायरेक्टरी से इंस्टॉलेशन रूट का पाथ पता नहीं चला: { $path }

journal.cli.share.startup.sibling.missing = { $command } विफल रहा: साथ का एक्ज़ीक्यूटेबल मौजूद नहीं है: { $path }

journal.cli.share.startup.sibling.parent = { $command } विफल रहा: मौजूदा एक्ज़ीक्यूटेबल की पेरेंट डायरेक्टरी नहीं है।

journal.cli.share.transport.child.inspect = बंद करने से पहले चाइल्ड प्रोसेस की जाँच: { $detail }

journal.cli.share.transport.child.reap = चाइल्ड प्रोसेस का अंतिम स्टेटस लेना: { $detail }

journal.cli.share.transport.child.retry = चाइल्ड प्रोसेस का अंतिम स्टेटस फिर लेना: { $detail }

journal.cli.share.transport.child.terminate = चाइल्ड प्रोसेस बंद करना: { $detail }

journal.cli.share.transport.collector = { $pipe } का डेटा जुटाना: { $detail }

journal.cli.share.transport.collector.panic = { $pipe } का डेटा जुटाने वाला थ्रेड पैनिक के साथ रुका।

journal.cli.share.transport.field.array = { $field } ऐरे या null होना चाहिए।

journal.cli.share.transport.field.boolean = { $field } का मान बूलियन होना चाहिए।

journal.cli.share.transport.field.optional = { $field } स्ट्रिंग या null होना चाहिए।

journal.cli.share.transport.field.string = { $field } का मान स्ट्रिंग होना चाहिए।

journal.cli.share.transport.field.strings = { $field } में सिर्फ़ स्ट्रिंग होनी चाहिए।

journal.cli.share.transport.object = रिकॉर्ड { $json } ऑब्जेक्ट होना चाहिए।

journal.cli.share.transport.outcome = जवाब का यह नतीजा समर्थित नहीं है।

journal.cli.share.transport.pipe.missing = प्रोटोकॉल का { $pipe } उपलब्ध नहीं है।

journal.cli.share.transport.request.empty = { $contents } खाली नहीं होना चाहिए।

journal.cli.share.transport.request.overflow = { $overflow } के लिए सामग्री का पहला हिस्सा टेक्स्ट होना चाहिए।

journal.cli.share.transport.schema = रिकॉर्ड का स्कीमा समर्थित नहीं है।

journal.cli.share.transport.stdout.limit = { $stdout } को { $limit } बाइट पर काटा गया।

journal.cli.share.transport.usage = { $usage } देना ज़रूरी है।

journal.cli.share.transport.worker.channel = पाइप वर्कर के पूरा होने का चैनल: { $detail }

journal.cli.share.transport.worker.join = { $pipe } वर्कर के खत्म होने की प्रतीक्षा: थ्रेड पैनिक के साथ रुका।

journal.cli.share.transport.worker.start = { $pipe } वर्कर शुरू करना: { $detail }

journal.cli.share.transport.writer = { $stdin } में लिखना: { $detail }

journal.cli.share.transport.writer.panic = { $stdin } में लिखने वाला थ्रेड पैनिक के साथ रुका।

journal.cli.share.usage.match = इस्तेमाल: { $syntax }

journal.cli.share.usage.package = इस्तेमाल: { $syntax }

journal.cli.share.usage.root = इस्तेमाल: { $syntax }

journal.cli.social.failed = पूरा नहीं हो सका: { $detail }

journal.cli.social.follow.done = { $sharer } ने आपके साथ जो स्पेस साझा किया है, उसे फ़ॉलो किया जा रहा है।

journal.cli.social.receive.added =
    { $activity_quantity ->
    [one] { $sharer } ने आपके साथ { $activities } नई गतिविधि साझा की।
       *[other] { $sharer } ने आपके साथ { $activities } नई गतिविधियाँ साझा कीं।
    }

journal.cli.social.receive.failed = { $sharer } ने आपके साथ जो स्पेस साझा किया है, उसे नहीं पढ़ सके: { $detail }

journal.cli.social.receive.none = { $sharer } की ओर से कुछ नया नहीं है।

journal.cli.social.receive.nothing = आप अभी कोई स्पेस फ़ॉलो नहीं कर रहे हैं।

journal.cli.social.receive.removed =
    { $activity_quantity ->
    [one] { $sharer } ने { $activities } गतिविधि साझा करना बंद किया, इसलिए वह आपके जर्नल से हट गई।
       *[other] { $sharer } ने { $activities } गतिविधियाँ साझा करना बंद कीं, इसलिए वे आपके जर्नल से हट गईं।
    }

journal.cli.social.receive.updated =
    { $activity_quantity ->
    [one] { $sharer } ने आपके साथ साझा की गई { $activities } गतिविधि अपडेट की।
       *[other] { $sharer } ने आपके साथ साझा की गई { $activities } गतिविधियाँ अपडेट कीं।
    }

journal.cli.social.resolve.done = { $account } की पहचान { $did } है और इसकी होस्टिंग { $host } पर है।

journal.cli.social.share.done = "{ $title }" साझा किया गया। जिन लोगों के साथ आपने इसे साझा किया है, उन्हें यह स्पेस पता भेजें ताकि उनके जर्नल इसे फ़ॉलो कर सकें:{ $line_break }{ $space }

journal.cli.social.signed.out = साइन इन नहीं हुआ है। { $sign_in } से शुरू करें।

journal.cli.social.signin.declined = साइन इन अस्वीकार हुआ, इसलिए कोई बदलाव नहीं हुआ।

journal.cli.social.signin.done = { $account } के तौर पर साइन इन हुआ।

journal.cli.social.signin.expired = समय पर साइन इन पूरा नहीं हुआ। फिर से शुरू करने के लिए इसे दोबारा चलाएँ।

journal.cli.social.signin.open = साइन इन करने के लिए अपने ब्राउज़र में यह पता खोलें:{ $line_break }{ $address }

journal.cli.social.status.account = { $host } पर { $account } के तौर पर साइन इन हुआ।

journal.cli.social.status.memories =
    { $memory_quantity ->
    [one] आपके साथ साझा की गई { $memories } गतिविधि यहाँ रखी गई है।
       *[other] आपके साथ साझा की गई { $memories } गतिविधियाँ यहाँ रखी गई हैं।
    }

journal.cli.social.status.shares =
    { $share_quantity ->
    [one] { $shares } गतिविधि साझा की जा रही है।
       *[other] { $shares } गतिविधियाँ साझा की जा रही हैं।
    }

journal.cli.social.status.spaces =
    { $space_quantity ->
    [one] { $spaces } स्पेस फ़ॉलो किया जा रहा है।
       *[other] { $spaces } स्पेस फ़ॉलो किए जा रहे हैं।
    }

journal.cli.social.sync.current = साझा की गई सभी गतिविधियाँ अपडेट हैं।

journal.cli.social.sync.removed =
    { $activity_quantity ->
    [one] { $activities } साझा गतिविधि हटा दी गई जो अब आपके जर्नल में नहीं है।
       *[other] { $activities } साझा गतिविधियाँ हटा दी गईं जो अब आपके जर्नल में नहीं हैं।
    }

journal.cli.social.sync.updated =
    { $activity_quantity ->
    [one] { $activities } साझा गतिविधि अपडेट की गई।
       *[other] { $activities } साझा गतिविधियाँ अपडेट की गईं।
    }

journal.cli.social.unshare.done = वह गतिविधि साझा करना बंद कर दिया गया और वह हर उस स्पेस से हट गई जिसमें आपने उसे साझा किया था।

journal.cli.social.unshare.unknown = वह गतिविधि साझा नहीं की गई है।

journal.cli.social.usage = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }अपने Atmosphere खाते के एक स्पेस के ज़रिए अपने जर्नल की गतिविधि चुने हुए लोगों के साथ साझा करें, और जो स्पेस दूसरे आपके साथ साझा करें उन्हें फ़ॉलो करें। वे जो साझा करते हैं, आपका जर्नल उसे आपकी अपनी यादों से अलग रखता है।

journal.cli.speakers.backfill.error.flags.mismatch = काम { $operation_id } के लिए पिछली जानकारी भरने के अपरिवर्तनीय फ़्लैग मेल नहीं खाते: अपेक्षित commit={ $expected_commit } reattribute={ $expected_reattribute } accumulation={ $expected_accumulation }, मिले commit={ $got_commit } reattribute={ $got_reattribute } accumulation={ $got_accumulation }

journal.cli.speakers.backfill.error.invalid.flags = पिछली जानकारी भरने के फ़्लैग अमान्य हैं: { $detail }

journal.cli.speakers.backfill.error.journal.root = जर्नल की रूट डायरेक्टरी को अनुमति नहीं मिली: { $error }

journal.cli.speakers.backfill.error.ledger = लेजर का काम विफल रहा: { $error }

journal.cli.speakers.backfill.error.lock = पिछली जानकारी भरने के काम का लॉक विफल रहा: { $error }

journal.cli.speakers.backfill.error.not.found = पिछली जानकारी भरने का काम नहीं मिला: { $id }

journal.cli.speakers.backfill.error.scan = पिछली जानकारी भरने का स्कैन विफल रहा: { $error }

journal.cli.speakers.owner.voice.error.identity.invalid = सेटअप में तय जर्नल के मालिक की पहचान स्वीकार नहीं हुई।

journal.cli.speakers.owner.voice.error.no.candidate = कोई संभावित मिलान उपलब्ध नहीं है।

journal.cli.speakers.owner.voice.error.no.saved.voice = जर्नल के मालिक की आवाज़ सहेजी नहीं गई है।

journal.cli.speakers.owner.voice.error.stale.candidate = संभावित मिलान का वर्शन मेल नहीं खाता या उसे बनाने वाला रन पुराना है।

journal.cli.speakers.pool.error.centroid.width = संभावित वक्ताओं के संग्रह के सेंट्रॉइड की चौड़ाई मेल नहीं खाती।

journal.cli.speakers.pool.error.lock = संभावित वक्ताओं के संग्रह का लॉक विफल रहा: { $error }

journal.cli.speakers.pool.error.read = संभावित वक्ताओं का संग्रह नहीं पढ़ा जा सका: { $error }

journal.cli.speakers.pool.error.write = संभावित वक्ताओं का संग्रह नहीं लिखा जा सका: { $error }

journal.cli.speakers.pool.refusal.days.unreadable = आवाज़ों की सूची पूरी नहीं की गई: जर्नल के दिनों की सूची नहीं बन सकी।

journal.cli.speakers.pool.refusal.format.unsupported = आवाज़ों की सूची पूरी नहीं की गई: इस वर्शन से सूची के मौजूदा फ़ॉर्मैट में कुछ नहीं जोड़ सकते।

journal.cli.speakers.pool.refusal.lock.timeout = आवाज़ों की सूची पूरी नहीं की गई: सूची के लॉक की समय सीमा बीत गई।

journal.cli.speakers.pool.refusal.lock.timeout.kept = आवाज़ों की सूची पूरी नहीं की गई: सूची के लॉक की समय सीमा बीत गई। जो जोड़ा गया था वह बना है।

journal.cli.speakers.pool.refusal.pool.unreadable = आवाज़ों की सूची पूरी नहीं की गई: सूची नहीं पढ़ी जा सकी।

journal.cli.speakers.pool.refusal.pool.write.failed = आवाज़ों की सूची पूरी नहीं की गई: सूची नहीं लिखी जा सकी।

journal.cli.speakers.pool.refusal.pool.write.failed.kept = आवाज़ों की सूची पूरी नहीं की गई: सूची नहीं लिखी जा सकी। जो जोड़ा गया था वह बना है।

journal.cli.speakers.pool.refusal.progress.invalid = आवाज़ों की सूची पूरी नहीं की गई: प्रगति की फ़ाइल अमान्य है। अपने जर्नल से awareness/speaker_candidates_backfill.json हटाने पर काम सुरक्षित रूप से फिर शुरू होता है।

journal.cli.speakers.pool.refusal.progress.unreadable = आवाज़ों की सूची पूरी नहीं की गई: प्रगति की फ़ाइल नहीं पढ़ी जा सकी। देखें कि आपके जर्नल का awareness फ़ोल्डर पढ़ा जा सकता है।

journal.cli.speakers.pool.refusal.progress.write.failed = आवाज़ों की सूची पूरी नहीं की गई: प्रगति की फ़ाइल नहीं लिखी जा सकी।

journal.cli.speakers.pool.refusal.progress.write.failed.kept = आवाज़ों की सूची पूरी नहीं की गई: प्रगति की फ़ाइल नहीं लिखी जा सकी। जो जोड़ा गया था वह बना है।

journal.cli.stats.arguments = इस्तेमाल: { $syntax }{ $line_break }{ $command }: त्रुटि: अपरिचित आर्ग्युमेंट: { $argument }

journal.cli.stats.cause.facet = पहलू के स्टोरेज में त्रुटि: { $detail }

journal.cli.stats.cause.invalid.day = अमान्य दिन { $day }। कैलेंडर की तारीख { $date_format } फ़ॉर्मैट में चाहिए।

journal.cli.stats.cause.io = { $path } तक पहुँच नहीं है: { $detail }

journal.cli.stats.cause.path = जर्नल पाथ में त्रुटि: { $detail }

journal.cli.stats.cause.read = जर्नल पढ़ने में त्रुटि: { $detail }

journal.cli.stats.cause.schema = आँकड़ों का सत्यापन विफल रहा: { $schema } का मान { $actual } है, अपेक्षित मान { $expected } है।

journal.cli.stats.cause.timestamp = आँकड़ों का सत्यापन विफल रहा: { $timestamp } खाली नहीं होना चाहिए।

journal.cli.stats.cause.validation = आँकड़ों का सत्यापन विफल रहा: { $detail }

journal.cli.stats.cause.write = जर्नल को एक साथ पूरा लिखने में त्रुटि: { $detail }

journal.cli.stats.configuration = जर्नल की दैनिक कॉन्फ़िगरेशन लोड करने में त्रुटि: { $error }

journal.cli.stats.day.cache = दिन { $day } की कैश नहीं सहेजी जा सकी: { $error }

journal.cli.stats.enumerate = जर्नल के दिनों की सूची बनाने में त्रुटि: { $error }

journal.cli.stats.help = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }{ $brand } जर्नल स्कैन करें और आँकड़े बनाएँ{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }यह मदद दिखाकर बाहर निकलें{ $line_break }{ $indent_2 }{ $no_cache_option }{ $gap_5 }हर दिन की कैश बंद करें (सभी दिन फिर स्कैन करें){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }विस्तृत आउटपुट चालू करें{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }डीबग लॉगिंग चालू करें

journal.cli.stats.overrides = आँकड़ों का सत्यापन विफल रहा: { $path } से प्रोसेसिंग के काम की ओवरराइड सेटिंग नहीं पढ़ी जा सकीं।

journal.cli.stats.publication.durable = प्रकाशित हुआ, लेकिन टिकाऊ ढंग से लिखे जाने की पुष्टि नहीं है: { $source }

journal.cli.stats.publication.observed = प्रकाशित हुआ, लेकिन देखे गए नतीजे की पुष्टि नहीं है: { $source }

journal.cli.stats.roots = journal-stats विफल रहा: { $error }

journal.cli.stats.saved = आँकड़े { $path } में सहेजे गए।

journal.cli.stats.tokens.directory = टोकन डायरेक्टरी नहीं पढ़ी जा सकी: { $path }

journal.cli.stats.tokens.json = { $path } में टोकन का { $json_format } अमान्य है: { $error }

journal.cli.stats.tokens.load = { $path } के लिए टोकन कैश लोड नहीं हुई: { $error }

journal.cli.stats.tokens.read = { $path } के लिए टोकन नहीं पढ़ा जा सका: { $error }

journal.cli.stats.tokens.save = { $path } के लिए टोकन कैश नहीं सहेजी जा सकी: { $error }

journal.cli.stats.validate = { $filename } के सत्यापन में त्रुटि: { $error }

journal.cli.stats.write = { $filename } लिखने में त्रुटि: { $error }

journal.cli.stats.written =
    { $days ->
    [one] { $days } दिन के आँकड़े { $path } में लिखे गए।
       *[other] { $days } दिनों के आँकड़े { $path } में लिखे गए।
    }

journal.cli.streams.arguments = इस्तेमाल: { $syntax }{ $break }{ $command }: त्रुटि: अपरिचित आर्ग्युमेंट: { $arguments }

journal.cli.streams.empty = कोई डेटा स्ट्रीम नहीं मिली।

journal.cli.streams.header.day = आखिरी दिन

journal.cli.streams.header.name = नाम

journal.cli.streams.header.segment = अंतिम खंड

journal.cli.streams.header.sequence = क्रम

journal.cli.streams.header.type = प्रकार

journal.cli.streams.help = इस्तेमाल: { $syntax }{ $paragraph }डेटा स्ट्रीम पहचान देखें व सँभालें{ $paragraph }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $break }{ $indent }{ $name_input }{ $name_space }जाँचने हेतु डेटा स्ट्रीम नाम (सभी की सूची के लिए खाली छोड़ें){ $paragraph }विकल्प:{ $break }{ $indent }{ $help_input }{ $help_space }यह मदद दिखाकर बाहर निकलें{ $break }{ $indent }{ $rebuild_input }{ $rebuild_space }हर खंड के संकेतक से डेटा स्ट्रीम स्थिति फिर बनाएँ{ $break }{ $indent }{ $verbose_input }{ $verbose_space }विस्तृत आउटपुट चालू करें{ $break }{ $indent }{ $debug_input }{ $debug_space }डीबग लॉगिंग चालू करें

journal.cli.streams.inspect.malformed = डेटा स्ट्रीम { $path } नहीं पढ़ी जा सकी: रिकॉर्ड का फ़ॉर्मैट गलत है।

journal.cli.streams.inspect.not.found = डेटा स्ट्रीम नहीं मिली: { $name }

journal.cli.streams.list.error = डेटा स्ट्रीम की सूची नहीं बन सकी: { $error }

journal.cli.streams.marker.sequence = संकेतक { $path } पढ़ने योग्य नहीं है: क्रम अमान्य है।

journal.cli.streams.marker.unreadable = संकेतक { $path } पढ़ने योग्य नहीं है: संकेतक पढ़ा नहीं जा सका।

journal.cli.streams.rebuild.empty =
    { $segment_quantity ->
    [one] कोई डेटा स्ट्रीम नहीं मिली ({ $segments } खंड की जाँच हुई)
       *[other] कोई डेटा स्ट्रीम नहीं मिली ({ $segments } खंडों की जाँच हुई)
    }

journal.cli.streams.rebuild.result =
    { $stream_quantity ->
    [one] { $streams } डेटा स्ट्रीम फिर बनाई गई ({ $segment_quantity ->
        [one] { $segments } खंड के आधार पर):
       *[other] { $segments } खंडों के आधार पर):
    }
       *[other] { $streams } डेटा स्ट्रीम फिर बनाई गईं ({ $segment_quantity ->
        [one] { $segments } खंड के आधार पर):
       *[other] { $segments } खंडों के आधार पर):
    }
    }

journal.cli.streams.record.malformed = डेटा स्ट्रीम का रिकॉर्ड { $path } नहीं पढ़ा जा सका: रिकॉर्ड का फ़ॉर्मैट गलत है।

journal.cli.streams.repair.ahead = { $stream }: डेटा स्ट्रीम की स्थिति का क्रम संकेतकों से आगे है। कोई बदलाव नहीं हुआ।

journal.cli.streams.repair.locked = { $stream }: { $path } लॉक नहीं हो सका। कोई बदलाव नहीं हुआ।

journal.cli.streams.repair.malformed = { $stream }: { $path } पर डेटा स्ट्रीम के रिकॉर्ड का फ़ॉर्मैट गलत है। कोई बदलाव नहीं हुआ।

journal.cli.streams.repair.missing = { $stream }: { $path } पर डेटा स्ट्रीम का रिकॉर्ड नहीं है। कोई बदलाव नहीं हुआ।

journal.cli.streams.repair.write.failed = { $stream }: { $path } पर लिखना विफल रहा: एक साथ पूरा प्रकाशन विफल रहा।

journal.cli.streams.segments.error = खंडों की सूची नहीं बन सकी: { $error }

journal.cli.streams.supervisor = जर्नल नहीं चल रहा है। "{ $command }" से शुरू करें और फिर कोशिश करें।

journal.cli.talent.compose.facet.missing = पहलू "{ $facet }" नहीं मिला।

journal.cli.talent.compose.prompt.path.has.no.parent = प्रोसेसिंग का काम { $talent }: प्रॉम्प्ट के पाथ की पेरेंट डायरेक्टरी नहीं है।

journal.cli.talent.compose.prompt.path.is.missing = प्रोसेसिंग का काम { $talent }: प्रॉम्प्ट का पाथ मौजूद नहीं है।

journal.cli.talent.compose.schema.directory.is.unavailable = प्रोसेसिंग का काम { $talent }: स्कीमा डायरेक्टरी उपलब्ध नहीं है: { $error }

journal.cli.talent.compose.schema.file.could.not.be.read = प्रोसेसिंग का काम { $talent }: स्कीमा फ़ाइल नहीं पढ़ी जा सकी: { $error }

journal.cli.talent.compose.schema.file.is.not.a.valid.json.schema = प्रोसेसिंग का काम { $talent }: स्कीमा फ़ाइल मान्य { $schema_format } नहीं है: { $path }

journal.cli.talent.compose.schema.file.is.not.valid.json = प्रोसेसिंग का काम { $talent }: स्कीमा फ़ाइल मान्य { $json } नहीं है: { $path }

journal.cli.talent.compose.schema.file.not.found.cause = प्रोसेसिंग का काम { $talent }: स्कीमा फ़ाइल नहीं मिली: { $error }

journal.cli.talent.compose.schema.file.not.found.path = प्रोसेसिंग का काम { $talent }: स्कीमा फ़ाइल नहीं मिली: { $path }

journal.cli.talent.compose.schema.must.be.a.string.got = प्रोसेसिंग का काम { $talent }: स्कीमा स्ट्रिंग होना चाहिए। मिला प्रकार { $type_name }: { $value }

journal.cli.talent.compose.schema.path.escapes.talent.directory = प्रोसेसिंग का काम { $talent }: स्कीमा का पाथ काम की डायरेक्टरी से बाहर जाता है: { $path }

journal.cli.talent.compose.schema.path.must.be.relative = प्रोसेसिंग का काम { $talent }: स्कीमा का पाथ सापेक्ष होना चाहिए: { $path }

journal.cli.talent.compose.schema.path.must.not.contain = प्रोसेसिंग का काम { $talent }: स्कीमा के पाथ में '..' नहीं होना चाहिए: { $path }

journal.cli.talent.compose.settings = जर्नल की कॉन्फ़िगरेशन नहीं पढ़ी जा सकी: { $detail }

journal.cli.talent.config.access.retired = प्रॉम्प्ट "{ $talent }" ने हटाया जा चुका { $access_tier } सेट किया है।

journal.cli.talent.config.activities = गतिविधि पर चलने वाले प्रॉम्प्ट "{ $talent }" में { $activities } की सूची खाली नहीं होनी चाहिए (मेल खाने वाले गतिविधि प्रकार, या सभी प्रकारों के लिए { $all_types })।

journal.cli.talent.config.budget.invalid = प्रॉम्प्ट "{ $talent }" में { $max_output_tokens } का मान { $value } अमान्य है। साथ दिए गए मॉडल पर मापा गया धनात्मक पूर्णांक चाहिए।

journal.cli.talent.config.budget.required = प्रॉम्प्ट "{ $talent }" में ज़रूरी { $max_output_tokens } नहीं है। साथ दिए गए मॉडल पर इसका सबसे बड़ा आउटपुट मापें। उसका 1.5 गुना लेकर 256 के अगले गुणज तक ऊपर करें और वही मान दें।

journal.cli.talent.config.budget.retired = प्रॉम्प्ट "{ $talent }" में हटाया गया { $thinking_budget } है। विश्लेषण सिर्फ़ विश्लेषण पेज में, जर्नल मालिक के अपने मॉडल के लिए सेट होता है।

journal.cli.talent.config.cwd.retired = प्रॉम्प्ट "{ $talent }" ने हटाया जा चुका { $cwd } सेट किया है।

journal.cli.talent.config.frontmatter = { $path } का फ़्रंटमैटर पार्स नहीं हो सका।

journal.cli.talent.config.output.required = प्रॉम्प्ट "{ $talent }" में type={ $generate } है, लेकिन ज़रूरी { $output } फ़ील्ड नहीं है।

journal.cli.talent.config.priority = शेड्यूल वाले प्रॉम्प्ट "{ $talent }" में ज़रूरी { $priority } फ़ील्ड नहीं है। { $schedule } वाले सभी प्रॉम्प्ट में प्राथमिकता साफ़ तौर पर देनी होगी।

journal.cli.talent.config.read = { $path } नहीं पढ़ा जा सका: { $error }

journal.cli.talent.config.stat = { $path } का stat विफल रहा: { $error }

journal.cli.talent.config.stem = प्रोसेसिंग के काम की फ़ाइल के नाम का मूल हिस्सा { $encoding } में नहीं है: { $path }

journal.cli.talent.config.type.invalid = प्रॉम्प्ट "{ $talent }" में type का मान { $value } अमान्य है। अपेक्षित मान { $generate } है।

journal.cli.talent.config.type.required = प्रॉम्प्ट "{ $talent }" में output है लेकिन ज़रूरी { $type } फ़ील्ड नहीं है।

journal.cli.talent.daily.accepted.response = स्वीकृत जवाब मौजूद नहीं है।

journal.cli.talent.daily.accepted.result = स्वीकृत दैनिक नतीजा मौजूद नहीं है।

journal.cli.talent.daily.artifact.before = टकराव: प्रॉम्प्ट तैयार होने के बाद ज़रूरी आर्टिफ़ैक्ट बदल गया।

journal.cli.talent.daily.artifact.changed = टकराव: तैयारी के बाद ज़रूरी आउटपुट बदल गया।

journal.cli.talent.daily.artifact.snapshot = ज़रूरी आर्टिफ़ैक्ट का स्थिर स्नैपशॉट मौजूद नहीं है।

journal.cli.talent.daily.artifact.snapshot.invalid = आर्टिफ़ैक्ट का स्थिर स्नैपशॉट अमान्य है: { $error }

journal.cli.talent.daily.attempt.day = दैनिक प्रयास का दिन मौजूद नहीं है।

journal.cli.talent.daily.attempt.day.invalid = दैनिक प्रयास का दिन अमान्य है।

journal.cli.talent.daily.attempt.mismatch = दैनिक { $key } मेल नहीं खाता।

journal.cli.talent.daily.attempt.token = दैनिक प्रयास का टोकन मौजूद नहीं है।

journal.cli.talent.daily.commit.observer = पहचानी गई इकाई के तथ्यों की स्थिति अपेक्षित है।

journal.cli.talent.daily.commit.suggest = पहचानी गई इकाई के सुझाव की स्थिति अपेक्षित है।

journal.cli.talent.daily.commit.text = टेक्स्ट आउटपुट चाहिए।

journal.cli.talent.daily.facet.changed = टकराव: प्रॉम्प्ट तैयार होने के बाद संबंधित पहलू बदल गया।

journal.cli.talent.daily.facet.identity = पहलू की स्थिर पहचान मौजूद नहीं है।

journal.cli.talent.daily.facet.path = पहलू का आउटपुट पाथ अमान्य है।

journal.cli.talent.daily.maintenance.changed = टकराव: प्रॉम्प्ट तैयार होने के बाद दैनिक समय बदल गया।

journal.cli.talent.daily.maintenance.output = रखरखाव का आउटपुट अमान्य है: { $error }

journal.cli.talent.daily.maintenance.primary = रखरखाव के आउटपुट में primary नहीं है।

journal.cli.talent.daily.maintenance.snapshot = दैनिक समय का स्थिर स्नैपशॉट मौजूद नहीं है।

journal.cli.talent.daily.observer.changed = टकराव: प्रॉम्प्ट तैयार होने के बाद अवलोकन बदल गया।

journal.cli.talent.daily.observer.conflict = टकराव: { $error }

journal.cli.talent.daily.observer.entity.gone = टकराव: अवलोकन की पहचानी गई इकाई गायब हो गई।

journal.cli.talent.daily.observer.validation = सत्यापन: { $error }

journal.cli.talent.daily.output.outside = दैनिक आउटपुट जर्नल के बाहर है।

journal.cli.talent.daily.output.path = दैनिक आउटपुट का पाथ अमान्य है।

journal.cli.talent.daily.owner.alias.claimed = टकराव: तैयारी के बाद पुष्टि के लिए प्रस्तावित दूसरा नाम किसी और के लिए ले लिया गया।

journal.cli.talent.daily.owner.alias.target.detached = टकराव: दूसरे नाम का लक्ष्य अब जुड़ा नहीं है।

journal.cli.talent.daily.owner.identity.blocked.facet = टकराव: पुष्टि के लिए प्रस्तावित नाम इस पहलू में छिपा है।

journal.cli.talent.daily.owner.identity.blocked.hidden = टकराव: पहचानी गई इकाई छिपी है, इसलिए उसके नाम नहीं बदले गए।

journal.cli.talent.daily.owner.identity.blocked.identity = टकराव: पुष्टि के लिए प्रस्तावित पहचान छिपी है।

journal.cli.talent.daily.owner.identity.changed = टकराव: तैयारी के बाद पुष्टि के लिए प्रस्तावित पहचान बदल गई।

journal.cli.talent.daily.owner.identity.deleted = टकराव: तैयारी के बाद पुष्टि के लिए प्रस्तावित पहचान मिटा दी गई।

journal.cli.talent.daily.owner.identity.disappeared = टकराव: पुष्टि के लिए प्रस्तावित पहचान गायब हो गई।

journal.cli.talent.daily.owner.identity.map.group.lost = टकराव: पुष्टि का प्रस्ताव { $name } का { $directory } से मेल है, जिसका पहचान मैप समूह अब नहीं है।

journal.cli.talent.daily.owner.identity.merged = टकराव: तैयारी के बाद पुष्टि के लिए प्रस्तावित पहचान किसी और में मिला दी गई।

journal.cli.talent.daily.owner.identity.moved = टकराव: तैयारी के बाद पुष्टि के लिए प्रस्तावित पहचान दूसरी जगह चली गई।

journal.cli.talent.daily.owner.identity.unreadable = टकराव: पुष्टि के प्रस्ताव { $name } से पहचानी गई इकाई की ID { $slug } मिलती है, जिसकी पहचान { $directory } नहीं पढ़ी जा सकती।

journal.cli.talent.daily.owner.merge.proposals.changed = टकराव: तैयारी के बाद मिलाने के प्रस्ताव बदल गए।

journal.cli.talent.daily.owner.name.matches.multiple = टकराव: पुष्टि के प्रस्ताव { $name } का नाम { $count } पहचानों से मेल खाता है।

journal.cli.talent.daily.owner.no.usable.entity.id = टकराव: पुष्टि के प्रस्ताव { $name } के लिए इस्तेमाल योग्य इकाई ID नहीं है।

journal.cli.talent.daily.owner.owning.facet.changed.absent = टकराव: संबंधित पहलू अब मौजूद नहीं है।

journal.cli.talent.daily.owner.owning.facet.changed.invalid = टकराव: संबंधित पहलू की मान्य स्थायी पहचान नहीं है।

journal.cli.talent.daily.owner.owning.facet.changed.replaced = टकराव: तैयारी के बाद संबंधित पहलू बदल दिया गया।

journal.cli.talent.daily.owner.principal.grant.refused.exists = टकराव: जर्नल का एक मालिक पहले से है, इसलिए इस व्यक्ति को मालिक के तौर पर चिह्नित नहीं किया गया।

journal.cli.talent.daily.owner.principal.grant.refused.name = टकराव: सेटिंग में दिया जर्नल के मालिक का नाम अब इस व्यक्ति से मेल नहीं खाता।

journal.cli.talent.daily.owner.principal.settings = जर्नल की सेटिंग पढ़ी नहीं जा सकीं, इसलिए इस व्यक्ति को मालिक के तौर पर चिह्नित नहीं किया गया।

journal.cli.talent.daily.owner.promoted.entity.blocked.hidden = टकराव: पुष्टि के लिए प्रस्तावित इकाई छिपी है।

journal.cli.talent.daily.owner.promoted.entity.blocked.name = टकराव: पुष्टि के लिए प्रस्तावित इकाई { $name } छिपी है।

journal.cli.talent.daily.owner.relationship.changed = टकराव: तैयारी के बाद पुष्टि के लिए प्रस्तावित संबंध बदल गया।

journal.cli.talent.daily.owner.relationship.occupied = टकराव: पुष्टि के प्रस्ताव { $name } के लिए संबंध की डायरेक्टरी { $relationship_dir } चाहिए, जो पहले से इस्तेमाल में है।

journal.cli.talent.daily.packet.absent = दैनिक प्रयास में स्थिर पैकेट नहीं है।

journal.cli.talent.daily.packet.digest = दैनिक पैकेट का डाइजेस्ट मेल नहीं खाता।

journal.cli.talent.daily.packet.scope = दैनिक पैकेट का दायरा मेल नहीं खाता।

journal.cli.talent.daily.packet.talent = दैनिक पैकेट का प्रोसेसिंग काम मेल नहीं खाता।

journal.cli.talent.daily.parse.entities = entities एक ऐरे होनी चाहिए।

journal.cli.talent.daily.parse.output = आउटपुट को JSON के तौर पर पार्स नहीं कर सके: { $error }

journal.cli.talent.daily.publication.plan = प्रकाशन के लिए बरकरार रखा गया नतीजा और ठीक वही तैयार की गई योजना चाहिए।

journal.cli.talent.daily.publication.record = प्रकाशन का रिकॉर्ड मौजूद नहीं है।

journal.cli.talent.daily.response.malformed = बरकरार दैनिक जवाब का फ़ॉर्मैट गलत है।

journal.cli.talent.daily.retry.scope = दैनिक दोबारा प्रयास का दायरा बदल गया।

journal.cli.talent.daily.review.aliases = समीक्षा में पुष्टि के प्रस्ताव के लिए दूसरे नाम नहीं हैं।

journal.cli.talent.daily.review.eligibility = समीक्षा के लिए स्थिर पात्रता रिकॉर्ड मौजूद नहीं है।

journal.cli.talent.daily.review.hints = समीक्षा के स्थिर संकेत मौजूद नहीं हैं।

journal.cli.talent.daily.review.inputs = समीक्षा की अनुमति के लिए स्थिर इनपुट मौजूद नहीं हैं।

journal.cli.talent.daily.review.merges = समीक्षा के आउटपुट में merges नहीं है।

journal.cli.talent.daily.review.name = स्थिर संभावित मिलान का नाम नहीं है।

journal.cli.talent.daily.review.owner = समीक्षा के लिए जर्नल मालिक की स्थिर स्थिति मौजूद नहीं है।

journal.cli.talent.daily.review.promotion = पुष्टि के प्रस्ताव के लिए जर्नल मालिक की स्थिर स्थिति मौजूद नहीं है।

journal.cli.talent.daily.review.promotion.changed = टकराव: प्रॉम्प्ट तैयार होने के बाद पुष्टि के प्रस्ताव की मालिक-संबंधी स्थिति बदल गई।

journal.cli.talent.daily.review.promotions = समीक्षा के आउटपुट में promotions नहीं है।

journal.cli.talent.daily.review.proposals = प्रस्ताव की स्थिर स्थिति मौजूद नहीं है।

journal.cli.talent.daily.review.proposals.changed = टकराव: प्रॉम्प्ट तैयार होने के बाद मिलाने का प्रस्ताव बदल गया।

journal.cli.talent.daily.review.type = स्थिर संभावित मिलान का प्रकार नहीं है।

journal.cli.talent.daily.type = प्रोसेसिंग के काम का असमर्थित प्रकार: { $kind }

journal.cli.talent.daily.validation.aliases = सत्यापन: पुष्टि के लिए प्रस्तावित संभावित मिलान में aliases ऐरे होनी चाहिए।

journal.cli.talent.daily.validation.json = सत्यापन: अमान्य { $shape } JSON: { $error }

journal.cli.talent.daily.validation.maintenance.missing = सत्यापन: रखरखाव का primary मौजूद नहीं है।

journal.cli.talent.daily.validation.maintenance.time = सत्यापन: रखरखाव का primary HH:MM फ़ॉर्मैट में होना चाहिए।

journal.cli.talent.daily.validation.merges = सत्यापन: समीक्षा का merges ऐरे होना चाहिए।

journal.cli.talent.daily.validation.observer = सत्यापन: entities:entity_observer के लिए entities ऐरे चाहिए।

journal.cli.talent.daily.validation.promotions = सत्यापन: समीक्षा की promotions ऐरे होनी चाहिए।

journal.cli.talent.daily.validation.suggest = सत्यापन: सुझाव का entities ऐरे होना चाहिए।

journal.cli.talent.daily.write.contract = { $talent } का दैनिक लेखन अनुबंध समर्थित नहीं है।

journal.cli.talent.error.list.choice = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: आर्ग्युमेंट { $flag } के लिए अमान्य विकल्प "{ $value }" ({ $choices } में से चुनें)

journal.cli.talent.error.list.unknown = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: अपरिचित आर्ग्युमेंट: { $arguments }

journal.cli.talent.error.list.value = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: { $flag } के लिए एक आर्ग्युमेंट चाहिए।

journal.cli.talent.error.log.required = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: ये आर्ग्युमेंट चाहिए: { $arguments }

journal.cli.talent.error.logs.count = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: आर्ग्युमेंट { $count_options } का पूर्णांक मान अमान्य है: "{ $value }"

journal.cli.talent.error.logs.value = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: { $flag } के लिए एक आर्ग्युमेंट चाहिए।

journal.cli.talent.error.passages.required = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: ये आर्ग्युमेंट चाहिए: { $arguments }

journal.cli.talent.error.passages.unknown = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: अपरिचित आर्ग्युमेंट: { $arguments }

journal.cli.talent.error.passages.value = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: { $flag } के लिए एक आर्ग्युमेंट चाहिए।

journal.cli.talent.error.root.choice = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: आर्ग्युमेंट { $subcommand } के लिए अमान्य विकल्प "{ $value }" ({ $choices } में से चुनें)

journal.cli.talent.error.root.encoding = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: आर्ग्युमेंट मान्य { $encoding } में नहीं हैं।

journal.cli.talent.error.root.unknown = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: अपरिचित आर्ग्युमेंट: { $arguments }

journal.cli.talent.error.show.required = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: ये आर्ग्युमेंट चाहिए: { $arguments }

journal.cli.talent.error.show.unknown = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: अपरिचित आर्ग्युमेंट: { $arguments }

journal.cli.talent.error.show.value = इस्तेमाल: { $syntax }{ $line_break }{ $program }: त्रुटि: { $flag } के लिए एक आर्ग्युमेंट चाहिए।

journal.cli.talent.facet.malformed = { $path } में डेटा का फ़ॉर्मैट गलत है।

journal.cli.talent.facet.malformed.line = { $path } की पंक्ति { $line } में डेटा का फ़ॉर्मैट गलत है।

journal.cli.talent.facet.object = पहलू की घोषणा ऑब्जेक्ट नहीं है: { $path }

journal.cli.talent.floor.invalid.budget = { $budget } मौजूद नहीं है या अमान्य है।

journal.cli.talent.floor.mismatch =
    { $entries ->
    [one] प्रविष्टियों की गिनती मेल नहीं खाती: { $entries } प्रविष्टि पार्स हुई, लेकिन { $sources ->
        [one] { $sources } प्रविष्टि स्रोत मौजूद है
       *[other] { $sources } प्रविष्टि स्रोत मौजूद हैं
    }
       *[other] प्रविष्टियों की गिनती मेल नहीं खाती: { $entries } प्रविष्टियाँ पार्स हुईं, लेकिन { $sources ->
        [one] { $sources } प्रविष्टि स्रोत मौजूद है
       *[other] { $sources } प्रविष्टि स्रोत मौजूद हैं
    }
    }

journal.cli.talent.help.list = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }यह मदद दिखाकर बाहर निकलें{ $line_break }{ $syntax_continuation_5 }{ $line_break }                        शेड्यूल के प्रकार से फ़िल्टर करें{ $line_break }{ $syntax_continuation_7 }{ $line_break }                        मूल के आधार पर फ़िल्टर करें{ $line_break }{ $indent_2 }{ $disabled_option }{ $gap_12 }बंद प्रॉम्प्ट शामिल करें{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $jsonl } में आउटपुट दें

journal.cli.talent.help.log = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $line_break }  { $id }एजेंट ID{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }यह मदद दिखाकर बाहर निकलें{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }मूल { $jsonl } आउटपुट दें{ $line_break }{ $indent_2 }{ $full_option }{ $gap_6 }इवेंट के विवरण विस्तार से दिखाएँ

journal.cli.talent.help.logs = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $line_break }  { $agent }सिर्फ़ चुना गया एजेंट दिखाएँ{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }यह मदद दिखाकर बाहर निकलें{ $line_break }{ $syntax_continuation_9 }{ $line_break }                        दिखाए जाने वाले रन की संख्या (डिफ़ॉल्ट: 20){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }सिर्फ़ इस दिन के रन दिखाएँ{ $line_break }{ $indent_2 }{ $daily_option }{ $gap_15 }सिर्फ़ दैनिक शेड्यूल के रन दिखाएँ{ $line_break }{ $indent_2 }{ $errors_option }{ $gap_14 }सिर्फ़ त्रुटि वाले रन दिखाएँ{ $line_break }{ $indent_2 }{ $summary_option }{ $gap_13 }समूहवार सार दिखाएँ

journal.cli.talent.help.passages = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }                           name{ $line_break }{ $line_break }गतिविधि की प्रोसेसिंग जिस स्रोत को पढ़ती है, उससे अंश हूबहू कॉपी करें।{ $line_break }छोटी स्रोत इकाई मॉडल को बुलाए बिना पूरी रखी जाती है। लंबी इकाई के लिए{ $line_break }क्या कॉपी करना है, यह चुनने में मॉडल का एक जवाब लगता है। जर्नल में{ $line_break }कोई अंश नहीं लिखा जाता। जवाब का इस्तेमाल बाकी जवाबों की तरह लॉग होता है।{ $line_break }{ $line_break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $line_break }  { $name }गतिविधि की प्रोसेसिंग के काम का नाम, जैसे work या conversation{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }यह मदद दिखाकर बाहर निकलें{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }अंशों का दस्तावेज़ { $json } में दें{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }गतिविधि का दिन{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }गतिविधि का पहलू{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }गतिविधि की ID

journal.cli.talent.help.root = इस्तेमाल: { $syntax }{ $line_break }{ $line_break }प्रोसेसिंग कामों की प्रॉम्प्ट कॉन्फ़िगरेशन देखें{ $line_break }{ $line_break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $list }शेड्यूल के अनुसार समूहबद्ध प्रॉम्प्ट दिखाएँ{ $line_break }    { $show }किसी प्रॉम्प्ट के विवरण दिखाएँ{ $line_break }    { $passages }किसी गतिविधि स्रोत से अंश कॉपी करें{ $line_break }    { $logs }हाल के प्रोसेसिंग रन लॉग दिखाएँ{ $line_break }    { $log }किसी एजेंट रन के इवेंट दिखाएँ{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }यह मदद दिखाकर बाहर निकलें{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }विस्तृत आउटपुट चालू करें{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }डीबग लॉगिंग चालू करें

journal.cli.talent.help.show = इस्तेमाल: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                           name{ $line_break }{ $line_break }क्रम से दिए जाने वाले आर्ग्युमेंट:{ $line_break }  { $name }प्रॉम्प्ट का नाम{ $line_break }{ $line_break }विकल्प:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }यह मदद दिखाकर बाहर निकलें{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $jsonl } में आउटपुट दें{ $line_break }{ $indent_2 }{ $prompt_option }{ $gap_14 }प्रॉम्प्ट का पूरा संदर्भ दिखाएँ (बिना बदलाव के प्रीव्यू){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }प्रॉम्प्ट संदर्भ का दिन{ $line_break }{ $indent_2 }{ $segment_option }{ $gap_2 }खंड-आधारित प्रॉम्प्ट के लिए खंड{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }बहु-पहलू प्रॉम्प्ट के लिए पहलू{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }गतिविधि-आधारित प्रॉम्प्ट के लिए गतिविधि ID{ $line_break }{ $indent_2 }{ $query_option }{ $gap_10 }टूल एजेंटों के लिए नमूना क्वेरी{ $line_break }{ $indent_2 }{ $full_option }{ $gap_16 }बिना काटे पूरी सामग्री दिखाएँ

journal.cli.talent.hook.briefing.date.overflow = सुबह के सार की तारीख सीमा से बाहर है।

journal.cli.talent.hook.briefing.failed = सुबह के सार से पहले का हुक विफल रहा: { $error }

journal.cli.talent.hook.budget = तैयार अनुरोध न्यूनतम इनपुट सीमा में नहीं आता।

journal.cli.talent.hook.daily.lookback = दैनिक शेड्यूल की पिछली अवधि { $range } के बाहर है।

journal.cli.talent.hook.day.invalid = दिन अमान्य है या पढ़ा नहीं जा सका: "{ $day }"

journal.cli.talent.hook.day.missing = दिन मौजूद नहीं है।

journal.cli.talent.hook.document.stream = यह दस्तावेज़ इंपोर्ट का खंड नहीं है।

journal.cli.talent.hook.entity.minimum = { $entity } की पहचानी गई इकाई के पैकेट में कम से कम { $count } कैरेक्टर हैं। अधिकतम { $maximum } हैं।

journal.cli.talent.hook.entity.name = पहचानी गई इकाई का नाम मौजूद नहीं है।

journal.cli.talent.hook.entity.size = { $entity } की पहचानी गई इकाई के पैकेट में { $count } कैरेक्टर हैं। अधिकतम { $maximum } हैं।

journal.cli.talent.hook.facet.missing = पहलू मौजूद नहीं है।

journal.cli.talent.hook.facet.read = पहलू { $facet } नहीं पढ़ा जा सका: { $error }

journal.cli.talent.hook.facets.list = पहलुओं की सूची नहीं बन सकी: { $error }

journal.cli.talent.hook.facts.size = पहचानी गई इकाई के तथ्यों का संदर्भ { $count } कैरेक्टर का है। अधिकतम { $maximum } हैं।

journal.cli.talent.hook.failure = प्रोसेसिंग के काम "{ $talent }" का { $phase } हुक "{ $stage }": { $detail }

journal.cli.talent.hook.identities.read = पहचानी गई इकाइयों की पहचान नहीं पढ़ी जा सकी: { $error }

journal.cli.talent.hook.identity.object = पहचानी गई इकाई की पहचान ऑब्जेक्ट नहीं है: { $path }

journal.cli.talent.hook.lookup.control = अमान्य पाथ घटक "{ $candidate }": नाम में एक कंट्रोल कैरेक्टर है।

journal.cli.talent.hook.lookup.dotcomponent = अमान्य पाथ घटक "{ $candidate }": { $dot } और { $parent } मान्य नाम नहीं हैं।

journal.cli.talent.hook.lookup.empty = अमान्य पाथ घटक "{ $candidate }": नाम खाली है।

journal.cli.talent.hook.lookup.kind = { $path } डायरेक्टरी नहीं है ({ $kind })।

journal.cli.talent.hook.lookup.layout = सीधी संरचना के लिए डेटा स्ट्रीम "{ $default_stream }" चाहिए। मिली: { $stream }

journal.cli.talent.hook.lookup.rootorprefix = अमान्य पाथ घटक "{ $candidate }": नाम में एक ही सापेक्ष पाथ घटक होना चाहिए।

journal.cli.talent.hook.lookup.separator = अमान्य पाथ घटक "{ $candidate }": नाम में पाथ सेपरेटर है।

journal.cli.talent.hook.possible.no.prompt = प्रोसेसिंग के काम का कोई प्रॉम्प्ट नहीं है।

journal.cli.talent.hook.resolution.absent = सुलझाए गए अस्पष्ट मेल { $ambiguity } में पहचानी गई इकाई { $entity } है, जो इस समाधान अनुरोध में मौजूद नहीं है।

journal.cli.talent.hook.resolution.hidden = सुलझाए गए अस्पष्ट मेल { $ambiguity } में छिपी हुई पहचानी गई इकाई { $entity } है।

journal.cli.talent.hook.review.changed = तैयारी के दौरान समीक्षा के इनपुट बदल गए।

journal.cli.talent.hook.stream.layout = सीधी संरचना के लिए डेटा स्ट्रीम "{ $default_stream }" चाहिए। मिली: "{ $stream }"

journal.cli.talent.hook.suggest.size = पहचानी गई इकाई के सुझाव का संदर्भ { $count } कैरेक्टर का है। अधिकतम { $maximum } हैं।

journal.cli.talent.hook.suggestions.array = सुझावों के JSON में { $entities } ऐरे मौजूद नहीं है।

journal.cli.talent.hook.suggestions.json = { $path } में सुझावों का JSON अमान्य है: { $error }

journal.cli.talent.hook.suggestions.missing = सुझावों का आर्टिफ़ैक्ट मौजूद नहीं है: { $path }

journal.cli.talent.hook.sunday = अनुरोध का दिन { $day } रविवार नहीं है।

journal.cli.talent.hook.transcript.bytes = बातचीत के टेक्स्ट की बाइट मान्य UTF-8 में नहीं हैं।

journal.cli.talent.hook.transcript.read = बातचीत का टेक्स्ट { $file } नहीं पढ़ा जा सका: { $error }

journal.cli.talent.hook.transcript.utf8 = बातचीत का टेक्स्ट { $file } UTF-8 में नहीं है: { $error }

journal.cli.talent.hook.week.incomplete = { $end } को खत्म होने वाला हफ़्ता आज { $today } से पहले पूरा नहीं हुआ।

journal.cli.talent.last.age = { $age } पहले

journal.cli.talent.last.age.duration = { $age } पहले ({ $duration })

journal.cli.talent.list.empty = फ़िल्टर से मेल खाता कोई प्रॉम्प्ट नहीं मिला।

journal.cli.talent.list.group.activity = गतिविधि:

journal.cli.talent.list.group.cadence = नियमित अंतराल:

journal.cli.talent.list.group.daily = दैनिक:

journal.cli.talent.list.group.segment = खंड:

journal.cli.talent.list.group.unscheduled = बिना शेड्यूल:

journal.cli.talent.list.group.weekly = साप्ताहिक:

journal.cli.talent.list.header.last = पिछला रन

journal.cli.talent.list.header.name = नाम

journal.cli.talent.list.header.tags = टैग

journal.cli.talent.list.header.title = शीर्षक

journal.cli.talent.list.tag.disabled = बंद

journal.cli.talent.list.tag.fail = विफल

journal.cli.talent.list.visible =
    { $count ->
    [one] { $count } प्रॉम्प्ट ({ $hidden } बंद प्रॉम्प्ट छिपे हैं, { $disabled_flag } इस्तेमाल करें)
       *[other] { $count } प्रॉम्प्ट ({ $hidden } बंद प्रॉम्प्ट छिपे हैं, { $disabled_flag } इस्तेमाल करें)
    }

journal.cli.talent.log.event.thinking = विश्लेषण

journal.cli.talent.log.event.tool = टूल

journal.cli.talent.log.event.updated = अपडेट हुआ

journal.cli.talent.log.missing = प्रोसेसिंग का रन नहीं मिला: { $run }

journal.cli.talent.log.tokens = { $result } [{ $input } इनपुट/{ $output } आउटपुट]

journal.cli.talent.logs.day.invalid = { $day_flag } का फ़ॉर्मैट अमान्य है: { $day }। { $day_format } चाहिए।

journal.cli.talent.logs.total = कुल

journal.cli.talent.outcome.facet.write = FacetEntityWriteError: { $error }

journal.cli.talent.outcome.object = नतीजा JSON ऑब्जेक्ट नहीं है।

journal.cli.talent.outcome.observation.write = ObservationWriteError: { $error }

journal.cli.talent.outcome.observer.entities = entities सूची नहीं है।

journal.cli.talent.outcome.observer.parse = नतीजे को JSON के तौर पर पार्स नहीं कर सके।

journal.cli.talent.outcome.review.arrays = नतीजे में अपेक्षित ऐरे नहीं हैं।

journal.cli.talent.outcome.review.candidate = EntityReviewCandidateError: { $error }

journal.cli.talent.outcome.review.parse = अमान्य JSON

journal.cli.talent.passages.generate = स्रोत के अंश generate तक नहीं पहुँच सके: { $error }

journal.cli.talent.passages.generate.missing = स्रोत के अंश generate तक नहीं पहुँच सके: साथ का एक्ज़ीक्यूटेबल मौजूद नहीं है: { $path }

journal.cli.talent.passages.generate.parent = स्रोत के अंश generate तक नहीं पहुँच सके: मौजूदा एक्ज़ीक्यूटेबल की पेरेंट डायरेक्टरी नहीं है।

journal.cli.talent.passages.incomplete = कुछ स्रोत इकाइयों में कोई अंश नहीं है। हर इकाई का नतीजा देखें।

journal.cli.talent.passages.unavailable = स्रोत के अंश उपलब्ध नहीं हैं: { $detail }

journal.cli.talent.passages.unit.failed = # इकाई { $index } · { $kind } · कोई अंश नहीं: { $reason }

journal.cli.talent.passages.unit.failed.time = # इकाई { $index } · { $kind } · { $time } · कोई अंश नहीं: { $reason }

journal.cli.talent.passages.unit.not.attempted = # इकाई { $index } · { $kind } · कोई प्रयास नहीं हुआ

journal.cli.talent.passages.unit.not.attempted.time = # इकाई { $index } · { $kind } · { $time } · कोई प्रयास नहीं हुआ

journal.cli.talent.passages.unit.passages =
    { $count ->
    [one] # इकाई { $index } · { $kind } · { $count } अंश
       *[other] # इकाई { $index } · { $kind } · { $count } अंश
    }

journal.cli.talent.passages.unit.passages.time =
    { $count ->
    [one] # इकाई { $index } · { $kind } · { $time } · { $count } अंश
       *[other] # इकाई { $index } · { $kind } · { $time } · { $count } अंश
    }

journal.cli.talent.passages.verbatim = स्रोत से हूबहू:

journal.cli.talent.path.absolute = जर्नल का पाथ सापेक्ष होना चाहिए।

journal.cli.talent.path.backslash = जर्नल के पाथ में फ़ॉरवर्ड स्लैश इस्तेमाल करें।

journal.cli.talent.path.component = जर्नल के पाथ में अमान्य घटक है।

journal.cli.talent.path.day = दिन { $day_format } फ़ॉर्मैट में होना चाहिए।

journal.cli.talent.path.empty = जर्नल का पाथ खाली नहीं होना चाहिए।

journal.cli.talent.path.escape = { $relative } जर्नल की रूट डायरेक्टरी से बाहर जाता है (पूरा पाथ { $path } है)।

journal.cli.talent.path.unreadable = जर्नल का पाथ पढ़ने योग्य नहीं है।

journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout = कॉन्फ़िगरेशन "{ $name }" में { $timeout } का मान अमान्य है।

journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt = अमान्य कॉन्फ़िगरेशन: इसमें { $type }, { $day } या { $prompt } होना चाहिए।

journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day = अमान्य कॉन्फ़िगरेशन: { $segment } या { $span } के लिए { $day } चाहिए।

journal.cli.talent.prepare.invalid.talent.type.kind = प्रोसेसिंग के काम का अमान्य प्रकार "{ $kind }"

journal.cli.talent.prepare.memory.incomplete = निजी यादों का संदर्भ अधूरा है।

journal.cli.talent.prepare.request.field.field.is.retired = अनुरोध का फ़ील्ड "{ $field }" हटा दिया गया है।

journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed = प्रोसेसिंग के काम "{ $name }" के लिए अनुरोध में "{ $field }" बदलने की अनुमति नहीं है ({ $declared } != { $requested })।

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed = अनुरोध में "{ $field }" बदलने की अनुमति नहीं है। विश्लेषण का प्रदाता और मॉडल सिर्फ़ विश्लेषण पेज में सेट होते हैं।

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget = अनुरोध में "{ $field }" बदलने की अनुमति नहीं है। हर प्रोसेसिंग काम की अपनी सीमाएँ हैं।

journal.cli.talent.prepare.segment.missing =
    { $count ->
    [one] खंड की डायरेक्टरी नहीं मिली: { $segments }
       *[other] खंडों की डायरेक्टरियाँ नहीं मिलीं: { $segments }
    }

journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter = प्रोसेसिंग के काम "{ $name }" ने फ़्रंटमैटर में "{ $field }" दिया है। विश्लेषण का प्रदाता और मॉडल सिर्फ़ विश्लेषण पेज में सेट होते हैं।

journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter = प्रोसेसिंग के काम "{ $name }" ने फ़्रंटमैटर में { $outbound_approval } दिया है। यह फ़ील्ड सिर्फ़ लॉन्च कॉन्फ़िगरेशन में दिया जा सकता है, काम की परिभाषा में नहीं।

journal.cli.talent.prepare.talent.name.not.found = प्रोसेसिंग का काम "{ $name }" नहीं मिला।

journal.cli.talent.prepare.talent.request.missing.name = प्रोसेसिंग के काम के अनुरोध में नाम नहीं है।

journal.cli.talent.preview.all.lines = (सभी { $count } पंक्तियाँ देखने के लिए { $full_flag } इस्तेमाल करें)

journal.cli.talent.preview.banner = प्रोसेसिंग में जो भेजा जाता, उसका प्रीव्यू। सामग्री असली रन की तरह तैयार होती है। मॉडल को नहीं बुलाया जाता।

journal.cli.talent.preview.effective = { $talent } के लिए इस्तेमाल होने वाला प्रॉम्प्ट:

journal.cli.talent.preview.empty = (खाली)

journal.cli.talent.preview.instruction = निर्देश

journal.cli.talent.preview.no.day = कोई दिन नहीं दिया गया, इसलिए इस प्रीव्यू में किसी दिन के खंड नहीं हैं। खंड जोड़ने के लिए { $day_flag } { $day_format } दें।

journal.cli.talent.preview.omitted =
    { $count ->
    [one] … ({ $count } पंक्ति छोड़ी गई)
       *[other] … ({ $count } पंक्तियाँ छोड़ी गईं)
    }

journal.cli.talent.preview.omitted.legacy = … (छोड़ी गई पंक्तियाँ: { $count })

journal.cli.talent.preview.prestep = प्रॉम्प्ट का प्रीव्यू इस प्रोसेसिंग काम की सामग्री तैयार नहीं कर सका। एक ज़रूरी शुरुआती चरण उपलब्ध नहीं है।

journal.cli.talent.preview.recovery.choose.a.completed.owner.activity.not.an.anticipated.or.cogi = जर्नल के मालिक की पूरी हो चुकी गतिविधि चुनें। अपेक्षित गतिविधि या cogitate रिकॉर्ड नहीं चलेगा।

journal.cli.talent.preview.recovery.choose.a.talent.configured.for.this.activity.kind = इस तरह की गतिविधि के लिए कॉन्फ़िगर किया गया प्रोसेसिंग का काम चुनें।

journal.cli.talent.preview.recovery.choose.a.talent.that.loads.its.activity.s.sources = ऐसा प्रोसेसिंग काम चुनें जो अपनी गतिविधि के स्रोत लोड करता हो।

journal.cli.talent.preview.recovery.choose.a.talent.that.reads.its.activity.source.without.a.pre = ऐसा प्रोसेसिंग काम चुनें जो शुरुआती चरण के बिना अपनी गतिविधि का स्रोत पढ़ता हो।

journal.cli.talent.preview.recovery.choose.a.talent.whose.required.pre.step.is.available.in.the = ऐसा प्रोसेसिंग काम चुनें जिसका ज़रूरी शुरुआती चरण नेटिव रनटाइम में उपलब्ध हो।

journal.cli.talent.preview.recovery.choose.a.talent.whose.schedule.is.activity = ऐसा प्रोसेसिंग काम चुनें जिसका शेड्यूल है { $schedule }

journal.cli.talent.preview.recovery.choose.an.activity.id.stored.in.the.requested.day.and.facet = माँगे गए दिन और पहलू में सहेजी गई गतिविधि की ID चुनें।

journal.cli.talent.preview.recovery.choose.an.activity.with.at.least.one.recorded.segment = ऐसी गतिविधि चुनें जिसमें कम से कम एक खंड हो।

journal.cli.talent.preview.recovery.choose.either.activity.or.segment.not.both = { $activity_flag } या { $segment_flag } में से सिर्फ़ एक चुनें।

journal.cli.talent.preview.recovery.correct.the.activity.preview.input.then.retry.detail = गतिविधि के प्रीव्यू का इनपुट ठीक करें, फिर कोशिश करें: { $detail }

journal.cli.talent.preview.recovery.correct.the.talent.configuration.detail = प्रोसेसिंग के काम की कॉन्फ़िगरेशन ठीक करें: { $detail }

journal.cli.talent.preview.recovery.make.the.selected.activity.and.talent.eligible.then.retry = चुनी गई गतिविधि और प्रोसेसिंग के काम को पात्र बनाएँ, फिर कोशिश करें।

journal.cli.talent.preview.recovery.make.the.selected.talent.eligible.then.retry = चुने गए प्रोसेसिंग के काम को पात्र बनाएँ, फिर कोशिश करें।

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.facet.name.and.activity.id = { $day_flag } { $yyyymmdd }, { $facet_flag } { $name } और { $activity_flag } ID दें।

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.with.activity = { $activity_flag } के साथ { $day_flag } { $yyyymmdd } दें।

journal.cli.talent.preview.recovery.pass.facet.name.with.activity = { $activity_flag } के साथ { $facet_flag } { $name } दें।

journal.cli.talent.preview.recovery.remove.duplicate.records.with.this.id.in.the.requested.day.a = माँगे गए दिन और पहलू में इस ID वाले दोहराए गए रिकॉर्ड हटाएँ।

journal.cli.talent.preview.recovery.repair.the.activity.span.so.every.segment.is.a.non.empty.str = गतिविधि की समयावधि ठीक करें ताकि हर खंड एक ऐसी स्ट्रिंग हो जो खाली न हो।

journal.cli.talent.preview.recovery.restore.a.readable.activity.record.file.then.retry.detail = पढ़ी जा सकने वाली गतिविधि रिकॉर्ड फ़ाइल वापस लाएँ, फिर कोशिश करें: { $detail }

journal.cli.talent.preview.recovery.restore.a.readable.segment.directory.then.retry.detail = पढ़ी जा सकने वाली खंड डायरेक्टरी वापस लाएँ, फिर कोशिश करें: { $detail }

journal.cli.talent.preview.recovery.restore.readable.segment.directories.then.retry.detail = पढ़ी जा सकने वाली खंड डायरेक्टरियाँ वापस लाएँ, फिर कोशिश करें: { $detail }

journal.cli.talent.preview.recovery.restore.the.selected.activity.segment.then.retry = चुनी गई गतिविधि का खंड वापस लाएँ, फिर कोशिश करें।

journal.cli.talent.preview.skipped = यह प्रोसेसिंग काम नहीं चलेगा: { $reason }

journal.cli.talent.show.body = मुख्य टेक्स्ट:

journal.cli.talent.show.body.lines =
    { $count ->
    [one] { $count } पंक्ति
       *[other] { $count } पंक्तियाँ
    }

journal.cli.talent.show.hook = प्रॉम्प्ट "{ $talent }" एक हुक प्रॉम्प्ट है और सीधे नहीं चल सकता।

journal.cli.talent.show.missing = प्रॉम्प्ट नहीं मिला: { $talent }

journal.cli.talent.show.missing.path = प्रॉम्प्ट नहीं मिला: { $talent }{ $line_break }  यहाँ देखा गया: { $path }

journal.cli.talent.show.variables = वेरिएबल:

journal.cli.talent.startup.executable = talent विफल रहा: मौजूदा एक्ज़ीक्यूटेबल की जाँच नहीं हो सकी: { $error }

journal.cli.talent.startup.package = talent विफल रहा: इंस्टॉल किया हुआ { $package } पैकेज नहीं मिला।

journal.cli.talent.work.duration = Work स्रोत की अवधि अमान्य है: { $error }

journal.cli.talent.work.duration.range = Work स्रोत की अवधि तय सीमा से बाहर है।

journal.cli.talent.work.interval = Work स्रोत की समयावधि अमान्य है: { $error }

journal.cli.talent.work.interval.range = Work स्रोत की समयावधि तय सीमा से बाहर है।

journal.cli.talent.work.key = Work स्रोत का खंड अमान्य है: { $segment }

journal.cli.talent.work.read = Work के खंड के नतीजे नहीं पढ़े जा सकते: { $error }

journal.cli.talent.work.unavailable = Work स्रोत का खंड उपलब्ध नहीं है: { $day }/{ $segment }

journal.cli.top.crashed.attempts = { $name } (कोशिशें: { $attempts })

journal.cli.top.crashed.crashed = { $name } (क्रैश हुआ। कोशिशें: { $attempts })

journal.cli.top.crashed.heading.attention = ध्यान देने की ज़रूरत वाली सेवाएँ:

journal.cli.top.crashed.heading.crashed = क्रैश हुई सेवाएँ:

journal.cli.top.crashed.retrying = { $name } (फिर कोशिश जारी है। कोशिशें: { $attempts })

journal.cli.top.error.apply = टर्मिनल का रॉ मोड लागू नहीं हो सका: { $detail }

journal.cli.top.error.journal.config = जर्नल की कॉन्फ़िगरेशन: { $detail }

journal.cli.top.error.screen = टर्मिनल की वैकल्पिक स्क्रीन नहीं खुल सकी: { $detail }

journal.cli.top.error.stdin.not.tty = stdin टर्मिनल नहीं है।

journal.cli.top.error.stdout.not.tty = stdout टर्मिनल नहीं है।

journal.cli.top.error.terminal = टर्मिनल विफल रहा: { $detail }

journal.cli.top.error.transport = डेटा भेजने में विफलता: { $detail }

journal.cli.top.error.width = टर्मिनल की चौड़ाई पता नहीं चली: { $detail }

journal.cli.top.error.width.unavailable = टर्मिनल की चौड़ाई उपलब्ध नहीं है।

journal.cli.top.footer.empty = q: बाहर निकलें

journal.cli.top.footer.multi = ↑/↓: ऊपर या नीचे जाएँ  q: बाहर निकलें


journal.cli.top.header.last.log = आखिरी लॉग

journal.cli.top.header.mb = MB

journal.cli.top.header.percent = %

journal.cli.top.header.pid = PID

journal.cli.top.header.runtime = चलने में लगा समय

journal.cli.top.header.service = सेवा

journal.cli.top.header.task = काम

journal.cli.top.header.uptime = चालू रहने का समय

journal.cli.top.malformed.events = गलत फ़ॉर्मैट वाले इवेंट: { $count } ({ $reason })

journal.cli.top.observe.describe = describe

journal.cli.top.observe.idle = [निष्क्रिय]

journal.cli.top.observe.idle.locked = [निष्क्रिय] लॉक है

journal.cli.top.observe.live.badge = [लाइव]

journal.cli.top.observe.recent = हाल के: { $segments }

journal.cli.top.observe.screencast = स्क्रीन रिकॉर्डिंग { $elapsed }

journal.cli.top.observe.tmux.badge = [TMUX]

journal.cli.top.observe.tmux.captures =
    { $quantity ->
    [one] { $count } फ़्रेम
       *[other] { $count } फ़्रेम
    }

journal.cli.top.observe.transcribe = transcribe

journal.cli.top.observe.voice = आवाज़ { $hits }

journal.cli.top.queued = कतार में: { $commands }

journal.cli.top.reconnecting = (कनेक्शन फिर बन रहा है)

journal.cli.top.section.observe = डेटा लेना

journal.cli.top.section.think = विश्लेषण

journal.cli.top.section.thinking.health = विश्लेषण की स्थिति

journal.cli.top.task.status.failed = विफल

journal.cli.top.task.status.gone = गायब

journal.cli.top.task.status.ok = पूरा

journal.cli.top.think.agents =
    { $total_quantity ->
    [one] { $completed }/{ $total } रन
       *[other] { $completed }/{ $total } रन
    }

journal.cli.top.think.last.failed = { $failed } विफल

journal.cli.top.think.last.prefix = पिछली बार: { $success } सफल

journal.cli.top.think.segments = खंड { $completed }/{ $total }

journal.cli.top.thinking.checking = (जाँच जारी है)

journal.cli.top.thinking.unavailable = (स्थिति उपलब्ध नहीं)

journal.cli.top.title = solstone गतिविधि प्रबंधक

journal.cli.top.unknown = मालूम नहीं

journal.cli.top.waiting.services = (सेवाओं की प्रतीक्षा)

journal.cli.top.waiting.status = (स्थिति की प्रतीक्षा)

journal.cli.top.waiting.think = (विश्लेषण की प्रतीक्षा)

journal.cli.maintenance.backup.prune.skipped.reason = बैकअप की छँटाई: छोड़ा गया { $reason_field }{ $reason }

journal.cli.maintenance.backup.taken.over = बैकअप: आपके जर्नल की दूसरी कॉपी ने एन्क्रिप्टेड बैकअप संभाल लिया, इसलिए यह यहाँ बंद है। फिर से बैकअप सेट अप करने से पहले मदद लें: { $support_link }

journal.cli.offload.stopped.binding.invalid = मीडिया दूसरी जगह ले जाना रुका: एन्क्रिप्टेड बैकअप से आपके जर्नल का लिंक अस्वीकार कर दिया गया।

journal.cli.offload.stopped.binding.superseded = मीडिया दूसरी जगह ले जाना रुका: आपके जर्नल की दूसरी कॉपी ने एन्क्रिप्टेड बैकअप संभाल लिया।

journal.cli.offload.stopped.broker.error = मीडिया दूसरी जगह ले जाना रुका: { $company } की बैकअप सेवा अनुरोध पूरा नहीं कर सकी।

journal.cli.offload.stopped.broker.unreachable = मीडिया दूसरी जगह ले जाना रुका: { $company } की बैकअप सेवा तक नहीं पहुँचा जा सका।


journal.cli.depict.input.kind = यह तस्वीर नहीं है: { $path }। कोई बदलाव नहीं हुआ। इसके बजाय कोई तस्वीर फ़ाइल चुनें।

journal.cli.describe.input.kind = यह स्क्रीन रिकॉर्डिंग या तस्वीर नहीं है: { $path }। कोई बदलाव नहीं हुआ। इसके बजाय कोई वीडियो या तस्वीर फ़ाइल चुनें।

journal.cli.segment.help.move.limits = बैकअप में भेजी गई मूल प्रतियों वाली रिकॉर्डिंग उनके वापस आने तक दूसरी जगह नहीं ले जाई जा सकती: पहले उसके दिन के साथ `{ $command }` चलाएँ। कोई ग्लो नई जगह नहीं ले जाया जा सकता, सिर्फ़ अपनी पहली जगह वापस लाया जा सकता है।

journal.cli.segment.move.held.changed = ले जाने की प्रक्रिया शुरू होते समय इसके बाद एक और रिकॉर्डिंग आ गई, या अगली रिकॉर्डिंग दूसरी जगह चली गई। कोई बदलाव नहीं हुआ। वही कमांड फिर चलाएँ।

journal.cli.segment.move.held.destination = आपके बैकअप में { $path } की रिकॉर्डिंग से दूसरी जगह भेजी गई मूल प्रतियाँ अब भी मौजूद हैं, इसलिए वहाँ कुछ नहीं ले जाया जा सकता। कोई बदलाव नहीं हुआ। कोई दूसरा दिन या समय चुनें। अगर किसी रिकॉर्डिंग को यहाँ वापस लाना है, तो पहले मदद लें और तब तक अपना बैकअप जैसा है वैसा ही रहने दें: इसे बंद न करें और न ही इसका गंतव्य बदलें।

journal.cli.segment.move.held.source = { $path } की कुछ मूल प्रतियाँ आपके बैकअप में दूसरी जगह भेजी गई थीं। इस रिकॉर्डिंग को ले जाने से उसका उनसे संबंध कट जाएगा। कोई बदलाव नहीं हुआ। उस दिन की मूल प्रतियाँ वापस लाने के लिए `{ $command } { $day }` चलाएँ, फिर रिकॉर्डिंग ले जाएँ।

journal.cli.segment.move.held.unknown = { $day } के लिए आपके बैकअप में क्या है, इसके रिकॉर्ड का कुछ हिस्सा गायब है या पढ़ा नहीं जा सकता। इसलिए आपका जर्नल यह तय नहीं कर सकता कि यह रिकॉर्डिंग ले जाना सुरक्षित है या नहीं। कोई बदलाव नहीं हुआ। इसके लिए मदद लें और तब तक अपना बैकअप जैसा है वैसा ही रहने दें: इसे बंद न करें और न ही इसका गंतव्य बदलें।

journal.cli.segment.relocation.glow = यह एक ग्लो है। ग्लो नई जगह नहीं ले जाया जा सकता, सिर्फ़ अपनी पहली जगह वापस लाया जा सकता है। कोई बदलाव नहीं हुआ।

journal.cli.segment.relocation.successor = अगली रिकॉर्डिंग अब इसके बाद नहीं आती, इसलिए अगली रिकॉर्डिंग जैसी थी वैसी ही रहने दी गई

journal.cli.offload.stopped.hosted.entitlement.inactive.v2 = मीडिया दूसरी जगह ले जाना रुका: सेवा पोर्टल में एन्क्रिप्टेड बैकअप चालू नहीं है।

journal.cli.talent.hook.week.arguments = think --weekly के साथ एक ही --day तारीख का इस्तेमाल करें।

journal.cli.talent.hook.week.changed = हफ़्ते का पहला दिन बदल गया है। साप्ताहिक काम फिर चलाने से पहले सेटिंग्स में देश की जाँच करें।

journal.cli.talent.hook.week.repair = यह साप्ताहिक सुधार अब बाकी नहीं है। दूसरा सुधार माँगने से पहले सहेजा गया पेज जाँचें।

journal.cli.talent.hook.week.start = { $day } हफ़्ते के बीच में पड़ता है। पहले दिन के तौर पर { $start } का इस्तेमाल करें या सेटिंग्स में देश जाँचें।

journal.cli.talent.hook.week.unreadable = जर्नल { $day } के सहेजे गए हफ़्ते की जाँच नहीं कर सका। फिर कोशिश करने से पहले reflections/weekly की फ़ाइलें जाँचें।

journal.cli.talent.hook.week.wait = जर्नल { $day } से शुरू होने वाले हफ़्ते को अपडेट नहीं कर सका। फिर कोशिश करने से पहले सहेजा गया पेज और कोई भी बाकी सुधार जाँचें।
