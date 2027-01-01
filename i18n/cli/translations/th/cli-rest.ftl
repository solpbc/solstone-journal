journal.cli.backfill.committed = บันทึกแล้ว

journal.cli.backfill.day.missing = ไม่พบวันที่ { $day } ใน journal

journal.cli.backfill.days = แสดงรายการวันใน chronicle ไม่ได้: { $error }

journal.cli.backfill.flags.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: ข้อผิดพลาด: ใช้อาร์กิวเมนต์ { $flag } ร่วมกับ { $previous } ไม่ได้

journal.cli.backfill.flags.missing = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $day_flag } ต้องมีค่า 1 ค่า

journal.cli.backfill.flags.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $argument }

journal.cli.backfill.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }เติมรายการการประมวลผลว่างย้อนหลังให้ผลลัพธ์ที่ค้างและมีเพียงส่วนหัวจาก{ $line_break }{ $handlers } แบบเนทีฟ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $indent_2 }{ $day_option }{ $gap_6 }วันที่ในรูปแบบ { $date_format } ค่าเริ่มต้นคือทุกวัน{ $line_break }{ $indent_2 }{ $commit_option }{ $gap_7 }เขียนส่วนหัว { $jsonl_format } ที่เข้าเกณฑ์ใหม่ด้วยรายการการประมวลผลว่าง{ $line_break }{ $indent_2 }{ $dry_run_option }{ $gap_6 }ดูตัวอย่างผลลัพธ์ที่เข้าเกณฑ์โดยไม่เขียนการเปลี่ยนแปลง{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }แสดงผลแบบละเอียด{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }เปิดบันทึกดีบัก

journal.cli.backfill.identity.ambiguous = ใช้ชื่อไดเรกทอรีสตรีม "{ $default_stream }" เป็นตัวระบุรายการข้อมูลไม่ได้: { $path }

journal.cli.backfill.identity.duplicate = หลายช่วงใช้คีย์ { $key } ร่วมกันในสตรีมข้อมูล { $stream }

journal.cli.backfill.identity.encoding = พาธของช่วงอยู่ในรูปแบบ { $encoding } ไม่ได้: { $path }

journal.cli.backfill.invalid.day = ต้องระบุวันที่ในรูปแบบ { $date_format }

journal.cli.backfill.marker = ประทับข้อมูลใน { $path } แล้ว แต่ทำเครื่องหมายว่าวันที่ { $day } มีข้อมูลใหม่ไม่ได้: { $error }

journal.cli.backfill.preview = จำลองการทำงาน (ไม่ได้เขียนการเปลี่ยนแปลง)

journal.cli.backfill.segment.directory = แสดงรายการในไดเรกทอรีของช่วง { $path } ไม่ได้: { $error }

journal.cli.backfill.segments = แสดงรายการช่วงของวันที่ { $day } ไม่ได้: { $error }

journal.cli.backfill.stamp.changed = ประทับข้อมูลใน { $path } ไม่ได้: ไฟล์เปลี่ยนหลังจากจัดประเภท

journal.cli.backfill.stamp.read = ประทับข้อมูลใน { $path } ไม่ได้: อ่านไฟล์อีกครั้งไม่ได้: { $error }

journal.cli.backfill.stamp.write = ประทับข้อมูลใน { $path } ไม่ได้: เขียนไม่สำเร็จ: { $error }

journal.cli.backfill.stream.directory = แสดงรายการในไดเรกทอรีสตรีมข้อมูล { $path } ไม่ได้: พาธนี้ไม่ใช่ไดเรกทอรี

journal.cli.backfill.stream.encoding = สตรีมข้อมูลของช่วงอยู่ในรูปแบบ { $encoding } ไม่ได้: { $path }

journal.cli.brain.arguments.invalid = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ไม่ถูกต้อง

journal.cli.brain.busy = การคิดไม่ว่าง: กำลังตรวจสอบอยู่

journal.cli.brain.check.config = ตรวจสอบการคิดไม่สำเร็จ: อ่านการกำหนดค่า journal ไม่ได้: { $detail }

journal.cli.brain.check.failure = ตรวจสอบการคิดไม่สำเร็จ: { $detail }

journal.cli.brain.check.fingerprint.options = ระบุทั้งลายนิ้วมือที่คาดว่าจะใช้อยู่และเงื่อนไขที่คาดว่าไม่มีลายนิ้วมือพร้อมกันไม่ได้

journal.cli.brain.check.key.missing = ผู้ให้บริการต้องใช้คีย์ และ journal ของคุณยืนยันไม่ได้ว่าบันทึกผลแล้ว

journal.cli.brain.check.key.rejected = ผู้ให้บริการปฏิเสธคีย์นี้ และ journal ของคุณยืนยันไม่ได้ว่าบันทึกผลแล้ว

journal.cli.brain.check.open.directory = เปิดรายการในไดเรกทอรีแบบชั้นเดียวที่ { $path } ไม่สำเร็จ: { $reason }

journal.cli.brain.check.random = สร้างไบต์สุ่มที่ปลอดภัยไม่ได้

journal.cli.brain.heading.blocked = การคิดถูกระงับ: { $reason }

journal.cli.brain.heading.blocked.component = การคิดถูกระงับ: { $reason } ({ $component })

journal.cli.brain.heading.checking = กำลังตรวจสอบการคิด: { $reason }

journal.cli.brain.heading.checking.component = กำลังตรวจสอบการคิด: { $reason } ({ $component })

journal.cli.brain.heading.other = การคิด { $state }: { $reason }

journal.cli.brain.heading.other.component = การคิด { $state }: { $reason } ({ $component })

journal.cli.brain.heading.unhealthy = การคิดไม่ทำงาน: { $reason }

journal.cli.brain.heading.unhealthy.component = การคิดไม่ทำงาน: { $reason } ({ $component })

journal.cli.brain.heading.unknown = ไม่ทราบสถานะการคิด: { $reason }

journal.cli.brain.heading.unknown.component = ไม่ทราบสถานะการคิด: { $reason } ({ $component })

journal.cli.brain.help.refresh = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }ส่งผลเป็น { $json_format } แทนข้อความธรรมดา{ $line_break }{ $syntax_continuation_7 }{ $line_break }{ $syntax_continuation_8 }{ $line_break }{ $syntax_continuation_9 }

journal.cli.brain.help.renew = usage: { $syntax }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }แสดงวิธีใช้นี้แล้วออก

journal.cli.brain.help.root = usage: { $syntax }{ $line_break }{ $line_break }CLI สำหรับดูสถานะและรีเฟรชระบบการคิดที่ใช้อยู่ภายในขีดจำกัด{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $status }แสดงสถานะระบบการคิดที่ใช้อยู่{ $line_break }    { $refresh }ตรวจสอบระบบการคิดที่ใช้อยู่หนึ่งครั้งภายในขีดจำกัด{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_10 }แสดงวิธีใช้นี้แล้วออก

journal.cli.brain.help.status = usage: { $syntax }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }ส่งผลเป็น { $json_format } แทนข้อความธรรมดา

journal.cli.brain.hold.capacity = ไม่มีความจุสำหรับการระงับการใช้ข้อมูลยืนยันตัวตน

journal.cli.brain.hold.invalid.provider = ไม่รองรับผู้ให้บริการรายนี้สำหรับการระงับการใช้ข้อมูลยืนยันตัวตน

journal.cli.brain.hold.root.changed = รากของ journal ที่ระบบยอมรับเปลี่ยนไป

journal.cli.brain.hold.superseded = มีผลตรวจสอบความถูกต้องของข้อมูลยืนยันตัวตนใหม่มาแทน

journal.cli.brain.hold.unavailable = สถานะการระงับข้อมูลยืนยันตัวตนไม่พร้อมใช้งาน

journal.cli.brain.ready.byo = การคิดพร้อมใช้: โมเดลของคุณเอง

journal.cli.brain.ready.byo.checked = การคิดพร้อมใช้: โมเดลของคุณเอง ตรวจสอบเมื่อ { $age } ที่แล้ว

journal.cli.brain.ready.byo.model = การคิดพร้อมใช้: โมเดลของคุณเอง { $model }

journal.cli.brain.ready.byo.model.checked = การคิดพร้อมใช้: โมเดลของคุณเอง { $model } ตรวจสอบเมื่อ { $age } ที่แล้ว

journal.cli.brain.ready.local = การคิดพร้อมใช้: การคิดบนเครื่อง

journal.cli.brain.ready.local.checked = การคิดพร้อมใช้: การคิดบนเครื่อง ตรวจสอบเมื่อ { $age } ที่แล้ว

journal.cli.brain.ready.local.model = การคิดพร้อมใช้: การคิดบนเครื่อง { $model }

journal.cli.brain.ready.local.model.checked = การคิดพร้อมใช้: การคิดบนเครื่อง { $model } ตรวจสอบเมื่อ { $age } ที่แล้ว

journal.cli.brain.ready.other = การคิดพร้อมใช้: { $lane }

journal.cli.brain.ready.other.checked = การคิดพร้อมใช้: { $lane } ตรวจสอบเมื่อ { $age } ที่แล้ว

journal.cli.brain.ready.other.model = การคิดพร้อมใช้: { $lane } { $model }

journal.cli.brain.ready.other.model.checked = การคิดพร้อมใช้: { $lane } { $model } ตรวจสอบเมื่อ { $age } ที่แล้ว

journal.cli.brain.ready.spp = การคิดพร้อมใช้: confidential processing

journal.cli.brain.ready.spp.checked = การคิดพร้อมใช้: confidential processing ตรวจสอบความพร้อมเมื่อ { $age } ที่แล้ว

journal.cli.brain.ready.spp.model = การคิดพร้อมใช้: confidential processing { $model }

journal.cli.brain.ready.spp.model.checked = การคิดพร้อมใช้: confidential processing { $model } ตรวจสอบความพร้อมเมื่อ { $age } ที่แล้ว

journal.cli.brain.ready.unknown = การคิดพร้อมใช้: ไม่ทราบ

journal.cli.brain.ready.unknown.checked = การคิดพร้อมใช้: ไม่ทราบ ตรวจสอบเมื่อ { $age } ที่แล้ว

journal.cli.brain.ready.unknown.model = การคิดพร้อมใช้: ไม่ทราบ { $model }

journal.cli.brain.ready.unknown.model.checked = การคิดพร้อมใช้: ไม่ทราบ { $model } ตรวจสอบเมื่อ { $age } ที่แล้ว

journal.cli.brain.settlement.fingerprint.changed = คีย์ลายนิ้วมือที่ได้รับการป้องกันเปลี่ยนหลังการตรวจสอบ

journal.cli.brain.settlement.publication.changed = ผลการตรวจสอบข้อมูลยืนยันตัวตนเปลี่ยนหลังการเผยแพร่

journal.cli.brain.settlement.root.changed = พาธของ journal ที่ระบบยอมรับเปลี่ยนไป

journal.cli.brain.settlement.selection.changed = ข้อมูลยืนยันตัวตนที่เลือกเปลี่ยนระหว่างรีเฟรช

journal.cli.brain.settlement.unconfirmed = ยังไม่ได้ยืนยันการเผยแพร่ผลการตรวจสอบข้อมูลยืนยันตัวตน

journal.cli.brain.settlement.validation.changed = ผลการตรวจสอบข้อมูลยืนยันตัวตนเปลี่ยนหลังรีเฟรช

journal.cli.brain.usage = usage: { $syntax }

journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker = สถานะรวม checking ต้องมีเครื่องหมาย checking ที่ตรงกัน

journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence = สาเหตุของสถานะ checking ใช้เป็นหลักฐานขององค์ประกอบไม่ได้

journal.cli.brain.validation.component.status.does.not.match.reason.aggregate = สถานะขององค์ประกอบไม่ตรงกับสาเหตุจากผลรวม

journal.cli.brain.validation.detail = { $field }: { $reason }

journal.cli.brain.validation.diagnostic.enum.value.not.allowed = ใช้ค่าวินิจฉัยที่อยู่นอกชุดค่าที่กำหนดไม่ได้

journal.cli.brain.validation.diagnostic.key.not.allowed = ใช้คีย์วินิจฉัยนี้ไม่ได้

journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string = ค่าวินิจฉัยต้องเป็นสตริงจากชุดค่าที่กำหนด

journal.cli.brain.validation.does.not.match.aggregate.state = ไม่ตรงกับ { $token_aggregate_state }

journal.cli.brain.validation.expected.sha256.hex.string = ต้องเป็นสตริงเลขฐานสิบหก { $token_sha_256 }

journal.cli.brain.validation.is.required.when.status.is.ok = ต้องระบุเมื่อสถานะเป็น ok

journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause = ไม่มีหลักฐานสำหรับทางเลือกนี้ ทั้งที่ไม่มีสาเหตุที่สำคัญกว่า

journal.cli.brain.validation.must.be.a.non.negative.integer = ต้องเป็นจำนวนเต็มที่ไม่ติดลบ

journal.cli.brain.validation.must.be.a.sha256.hex.digest = ต้องเป็นค่าแฮชเลขฐานสิบหก { $token_sha_256 }

journal.cli.brain.validation.must.be.a.string = ต้องเป็นสตริง

journal.cli.brain.validation.must.be.a.string.or.null = ต้องเป็นสตริงหรือ null

journal.cli.brain.validation.must.be.an.integer = ต้องเป็นจำนวนเต็ม

journal.cli.brain.validation.must.be.an.iso8601.timestamp = ต้องเป็นตราประทับเวลารูปแบบ { $token_iso_8601 }

journal.cli.brain.validation.must.be.an.object = ต้องเป็นออบเจ็กต์

journal.cli.brain.validation.must.be.evidence.recordable = ต้องบันทึกเป็นหลักฐานได้

journal.cli.brain.validation.must.be.non.empty = ต้องมีค่า

journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready = ต้องเป็น null เมื่อ { $token_aggregate_state } เป็น ready

journal.cli.brain.validation.must.be.provider.key.invalid = ต้องเป็น { $token_provider_key_invalid }

journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready = ต้องกำหนดค่าเมื่อ { $token_aggregate_state } ไม่ใช่ ready

journal.cli.brain.validation.non.ok.evidence.requires.reason = หลักฐานที่ไม่ใช่ ok ต้องระบุ reason

journal.cli.brain.validation.not.attempted.is.only.valid.for.generate = ใช้ { $token_not_attempted } ได้กับ generate เท่านั้น

journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason = สาเหตุของ { $token_not_attempted } ต้องตรงกับสาเหตุของเงื่อนไขที่ทำให้ไม่ได้ทำงาน

journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite = { $token_not_attempted } ต้องมีเงื่อนไขเบื้องต้นที่ไม่ใช่ ok

journal.cli.brain.validation.ok.evidence.requires.null.reason = หลักฐานที่เป็น ok ต้องกำหนด reason เป็น null

journal.cli.brain.validation.prerequisite.renewal.requires.ok.or.declared.failure = การต่ออายุเงื่อนไขเบื้องต้นต้องได้ผล ok หรือระบุความล้มเหลว

journal.cli.brain.validation.reason.not.allowed.for.evidence.component = ใช้สาเหตุนี้กับองค์ประกอบหลักฐานไม่ได้

journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence = สถานะรวมหรือสาเหตุในรายการข้อมูลไม่ตรงกับหลักฐาน

journal.cli.brain.validation.unknown.field = ไม่รู้จักฟิลด์

journal.cli.brain.validation.unknown.top.level.field = ไม่รู้จักฟิลด์ระดับบนสุด

journal.cli.brain.validation.unknown.value = ไม่รู้จักค่านี้

journal.cli.brain.validation.unsupported.binding.version = ไม่รองรับรุ่นการผูกนี้

journal.cli.brain.validation.unsupported.schema.version = ไม่รองรับรุ่นสคีมานี้

journal.cli.brain.writer.active.brain.fingerprint.is.unavailable = ไม่มีลายนิ้วมือของระบบการคิดที่ใช้อยู่

journal.cli.brain.writer.brain.abandon.reason.is.not.recordable.evidence = บันทึกสาเหตุที่ละทิ้งการทำงานของระบบการคิดเป็นหลักฐานไม่ได้

journal.cli.brain.writer.brain.fingerprint.changed = ลายนิ้วมือของระบบการคิดเปลี่ยนไป

journal.cli.brain.writer.brain.fingerprint.key.is.unavailable = ไม่มีคีย์ลายนิ้วมือของระบบการคิด

journal.cli.brain.writer.brain.lane.changed = ทางเลือกของระบบการคิดเปลี่ยนไป

journal.cli.brain.writer.brain.prerequisite.evidence.is.unsafe = หลักฐานเงื่อนไขเบื้องต้นของระบบการคิดไม่ปลอดภัย

journal.cli.brain.writer.brain.record.changed.during.inspection = รายการข้อมูลของระบบการคิดเปลี่ยนระหว่างตรวจสอบ

journal.cli.brain.writer.brain.refresh.checking.marker.is.absent = ไม่มีเครื่องหมาย checking สำหรับการรีเฟรชระบบการคิด

journal.cli.brain.writer.brain.refresh.permit.expired = สิทธิ์รีเฟรชระบบการคิดหมดอายุ

journal.cli.brain.writer.brain.refresh.record.revision.changed = ฉบับของรายการข้อมูลการรีเฟรชระบบการคิดเปลี่ยนไป

journal.cli.brain.writer.brain.refresh.revision.changed = ฉบับการรีเฟรชระบบการคิดเปลี่ยนไป

journal.cli.brain.writer.brain.refresh.run.id.changed = ตัวระบุรอบการรีเฟรชระบบการคิดเปลี่ยนไป

journal.cli.brain.writer.brain.runtime.failure.marker.changed = เครื่องหมายความล้มเหลวขณะระบบการคิดทำงานเปลี่ยนไป

journal.cli.brain.writer.configuration.rejection.changed.after.publication = ผลการปฏิเสธการกำหนดค่าเปลี่ยนหลังการเผยแพร่

journal.cli.brain.writer.credential.authority.changed.during.inspection = ข้อมูลอ้างอิงของข้อมูลยืนยันตัวตนเปลี่ยนระหว่างตรวจสอบ

journal.cli.brain.writer.credential.authority.changed.during.observation = ข้อมูลอ้างอิงของข้อมูลยืนยันตัวตนเปลี่ยนระหว่างสังเกตผล

journal.cli.brain.writer.credential.authority.is.not.an.object = ข้อมูลอ้างอิงของข้อมูลยืนยันตัวตนไม่ใช่ออบเจ็กต์

journal.cli.brain.writer.credential.authority.is.unreadable = อ่านข้อมูลอ้างอิงของข้อมูลยืนยันตัวตนไม่ได้

journal.cli.brain.writer.credential.binding.authority.could.not.be.read.error = อ่านข้อมูลอ้างอิงของการผูกข้อมูลยืนยันตัวตนไม่ได้: { $error }

journal.cli.brain.writer.credential.hold.authority.changed = ข้อมูลอ้างอิงของการระงับการใช้ข้อมูลยืนยันตัวตนเปลี่ยนไป

journal.cli.brain.writer.credential.hold.authority.is.not.an.object = ข้อมูลอ้างอิงของการระงับการใช้ข้อมูลยืนยันตัวตนไม่ใช่ออบเจ็กต์

journal.cli.brain.writer.credential.hold.authority.is.unreadable.error = อ่านข้อมูลอ้างอิงของการระงับการใช้ข้อมูลยืนยันตัวตนไม่ได้: { $error }

journal.cli.brain.writer.credential.observation.authority.is.not.an.object = ข้อมูลอ้างอิงของการสังเกตข้อมูลยืนยันตัวตนไม่ใช่ออบเจ็กต์

journal.cli.brain.writer.credential.observation.authority.is.unreadable = อ่านข้อมูลอ้างอิงของการสังเกตข้อมูลยืนยันตัวตนไม่ได้

journal.cli.brain.writer.credential.observation.changed.during.refresh = ผลการสังเกตข้อมูลยืนยันตัวตนเปลี่ยนระหว่างรีเฟรช

journal.cli.brain.writer.credential.observation.changed.during.work = ผลการสังเกตข้อมูลยืนยันตัวตนเปลี่ยนระหว่างทำงาน

journal.cli.brain.writer.credential.observation.identity.is.invalid = ตัวระบุของผลการสังเกตข้อมูลยืนยันตัวตนไม่ถูกต้อง

journal.cli.brain.writer.credential.observation.lacks.original.binding = ผลการสังเกตข้อมูลยืนยันตัวตนไม่มีข้อมูลการผูกเดิม

journal.cli.brain.writer.credential.observations.are.not.an.object = ผลการสังเกตข้อมูลยืนยันตัวตนไม่ใช่ออบเจ็กต์

journal.cli.brain.writer.credential.process.state.changed.during.inspection = สถานะกระบวนการของข้อมูลยืนยันตัวตนเปลี่ยนระหว่างตรวจสอบ

journal.cli.brain.writer.credential.publication.reservation.is.absent = ไม่พบการสำรองสิทธิ์เผยแพร่ข้อมูลยืนยันตัวตน

journal.cli.brain.writer.credential.rejection.changed.after.publication = ผลการปฏิเสธข้อมูลยืนยันตัวตนเปลี่ยนหลังการเผยแพร่

journal.cli.brain.writer.credential.rejection.changed.during.refresh = ผลการปฏิเสธข้อมูลยืนยันตัวตนเปลี่ยนระหว่างรีเฟรช

journal.cli.brain.writer.credential.rejection.changed.during.validation = ผลการปฏิเสธข้อมูลยืนยันตัวตนเปลี่ยนระหว่างตรวจสอบความถูกต้อง

journal.cli.brain.writer.field.must.be.an.object = { $field } ต้องเป็นออบเจ็กต์

journal.cli.brain.writer.protected.fingerprint.key.changed.after.rejection = คีย์ลายนิ้วมือที่ได้รับการป้องกันเปลี่ยนหลังถูกปฏิเสธ

journal.cli.brain.writer.protected.fingerprint.key.changed.during.admission = คีย์ลายนิ้วมือที่ได้รับการป้องกันเปลี่ยนระหว่างพิจารณารับเข้า

journal.cli.brain.writer.protected.fingerprint.key.changed.during.inspection = คีย์ลายนิ้วมือที่ได้รับการป้องกันเปลี่ยนระหว่างตรวจสอบ

journal.cli.brain.writer.protected.fingerprint.key.changed.during.validation = คีย์ลายนิ้วมือที่ได้รับการป้องกันเปลี่ยนระหว่างตรวจสอบความถูกต้อง

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.a.credential.binding.exists = ไม่พบคีย์ลายนิ้วมือที่ได้รับการป้องกัน ทั้งที่มีการผูกข้อมูลยืนยันตัวตน

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.credential.authority.exists = ไม่พบคีย์ลายนิ้วมือที่ได้รับการป้องกัน ทั้งที่มีข้อมูลอ้างอิงของข้อมูลยืนยันตัวตน

journal.cli.brain.writer.protected.fingerprint.key.is.unavailable = คีย์ลายนิ้วมือที่ได้รับการป้องกันไม่พร้อมใช้งาน

journal.cli.brain.writer.reason.is.not.recordable.evidence = บันทึกสาเหตุเป็นหลักฐานไม่ได้

journal.cli.brain.writer.rejected.refresh.receipt.does.not.match.its.probe = หลักฐานยืนยันการรีเฟรชที่ถูกปฏิเสธไม่ตรงกับผลการตรวจสอบ

journal.cli.brain.writer.rejection.receipt.root.provider.changed = รากหรือผู้ให้บริการในหลักฐานยืนยันการปฏิเสธเปลี่ยนไป

journal.cli.brain.writer.settled.credential.observation.changed.during.work = ผลการสังเกตข้อมูลยืนยันตัวตนที่ยืนยันแล้วเปลี่ยนระหว่างทำงาน

journal.cli.brain.writer.validation.result.does.not.match.its.credential = ผลตรวจสอบความถูกต้องไม่ตรงกับข้อมูลยืนยันตัวตน

journal.cli.brain.writer.validation.result.is.not.an.object = ผลตรวจสอบความถูกต้องไม่ใช่ออบเจ็กต์

journal.cli.depict.admission = อนุญาตให้กระบวนการ journal ทำงานไม่สำเร็จ: { $detail }

journal.cli.depict.admission.binding.mismatch = การผูกกับการติดตั้งขณะเริ่มทำงานไม่ตรงกัน

journal.cli.depict.admission.birth.invalid = ข้อมูลการเกิดกระบวนการ { $linux } มี { $boot } ผิดรูปแบบ

journal.cli.depict.admission.birth.position = ข้อมูลการเกิดกระบวนการ { $linux } มี { $boot } ผิดรูปแบบที่บรรทัด { $line } คอลัมน์ { $column }

journal.cli.depict.admission.byte.count = ไปป์สำหรับเริ่มทำงานส่งจำนวนไบต์ที่ไม่ถูกต้องกลับมา

journal.cli.depict.admission.cleanup.pending = การเก็บกวาด { $io } จากการเริ่มทำงานครั้งก่อนยังไม่เสร็จ

journal.cli.depict.admission.commit.mismatch = ข้อมูลยืนยันการอนุญาตให้เริ่มทำงานไม่ตรงกัน

journal.cli.depict.admission.deadline.elapsed = เลยกำหนดเวลาเริ่มทำงานแล้ว

journal.cli.depict.admission.deadline.invalid = กำหนดเวลาเริ่มทำงานบน { $windows } หมดอายุหรือไม่ถูกต้อง

journal.cli.depict.admission.descriptor.encoding = ข้อมูลกำกับการเริ่มทำงานบน { $windows } ไม่อยู่ในรูปแบบ { $unicode }

journal.cli.depict.admission.descriptor.size = ข้อมูลกำกับการเริ่มทำงานบน { $windows } ใหญ่เกินไป

journal.cli.depict.admission.endpoint = จุดเชื่อมต่อสำหรับเริ่มทำงานไม่ถูกต้อง

journal.cli.depict.admission.entry.hosted = พบงานที่ติดตั้งไว้ที่จุดเริ่มต้นแบบโฮสต์

journal.cli.depict.admission.entry.mismatch = รูปแบบการเริ่มทำงานหรือการดำเนินการที่ติดตั้งไว้ไม่ตรงกัน

journal.cli.depict.admission.frame.size = ขนาดเฟรมเริ่มทำงานไม่ถูกต้อง

journal.cli.depict.admission.grant.access = สิทธิ์เข้าถึงหรือประเภทแฮนเดิลสำหรับเริ่มทำงานไม่ตรงกับสิทธิ์ที่ให้

journal.cli.depict.admission.grant.disk = สิ่งที่ได้รับสิทธิ์สำหรับเริ่มทำงานไม่ใช่ไฟล์บนดิสก์

journal.cli.depict.admission.grant.duplicate = แฮนเดิลสำหรับเริ่มทำงานหรือประเภทสิทธิ์ซ้ำกัน

journal.cli.depict.admission.grant.ordinary = สิ่งที่ได้รับสิทธิ์สำหรับเริ่มทำงานไม่ใช่ไฟล์ปกติบนดิสก์

journal.cli.depict.admission.guard.duplicate = ตัวคุ้มกันการติดตั้ง: ตัวคุ้มกันข้อมูลระบุตัวตน { $field } ซ้ำกัน

journal.cli.depict.admission.guard.encoding = ตัวคุ้มกันการติดตั้งไม่อยู่ในรูปแบบ { $unicode }

journal.cli.depict.admission.guard.invalid = ตัวคุ้มกันการติดตั้ง: ตัวคุ้มกันข้อมูลระบุตัวตน { $field } ไม่ถูกต้อง

journal.cli.depict.admission.guard.mismatch = ชุดค่าตัวคุ้มกันการเริ่มทำงานต่างจากตัวคุ้มกันที่รับทอดมา

journal.cli.depict.admission.guard.missing = ตัวคุ้มกันการติดตั้ง: ฟิลด์ตัวคุ้มกันข้อมูลระบุตัวตนไม่ครบ

journal.cli.depict.admission.handle.invalid = แฮนเดิลที่ส่งต่อมาไม่ถูกต้อง

journal.cli.depict.admission.identity.io.local.folder = หาตำแหน่งโฟลเดอร์มาตรฐาน { $local_data }: { $error }

journal.cli.depict.admission.identity.io.marker.clone = คัดลอกเครื่องหมายการรับช่วง: { $error }

journal.cli.depict.admission.identity.io.marker.read = อ่านเครื่องหมายการรับช่วง: { $error }

journal.cli.depict.admission.identity.io.marker.stat = อ่านข้อมูลสถานะของเครื่องหมายการรับช่วง: { $error }

journal.cli.depict.admission.identity.io.namespace.read = อ่านไดเรกทอรีเนมสเปซ: { $error }

journal.cli.depict.admission.identity.io.owner.open = เปิดไดเรกทอรีของเจ้าของ: { $error }

journal.cli.depict.admission.identity.io.record.read = อ่านรายการข้อมูลระบุตัวตน: { $error }

journal.cli.depict.admission.identity.io.record.stat = อ่านข้อมูลสถานะของรายการข้อมูลระบุตัวตน: { $error }

journal.cli.depict.admission.identity.io.root = แปลงพาธรากเป็นรูปแบบมาตรฐาน: { $error }

journal.cli.depict.admission.identity.io.storage.attrs = สอบถามแอตทริบิวต์ของที่เก็บข้อมูล: { $error }

journal.cli.depict.admission.identity.io.storage.file = เปิดไฟล์ที่เก็บข้อมูล: { $error }

journal.cli.depict.admission.identity.io.storage.identity = สอบถามข้อมูลระบุตัวตนของที่เก็บข้อมูล: { $error }

journal.cli.depict.admission.identity.io.storage.lock = ล็อกที่เก็บข้อมูลระบุตัวตน: { $error }

journal.cli.depict.admission.identity.io.storage.open = เปิดไดเรกทอรีที่เก็บข้อมูล: { $error }

journal.cli.depict.admission.identity.local.encoding = โฟลเดอร์มาตรฐาน { $local_data } ไม่อยู่ในรูปแบบ { $utf } ที่ถูกต้อง

journal.cli.depict.admission.identity.marker.content = เนื้อหาของเครื่องหมายการรับช่วงไม่ถูกต้อง

journal.cli.depict.admission.identity.marker.missing = รายการข้อมูลที่บันทึกแล้วไม่มีเครื่องหมายการรับช่วง

journal.cli.depict.admission.identity.marker.orphan = เครื่องหมายการรับช่วงไม่มีรายการข้อมูลที่สอดคล้องกัน

journal.cli.depict.admission.identity.marker.size = เครื่องหมายการรับช่วงมีขนาดไม่ถูกต้อง

journal.cli.depict.admission.identity.namespace.child = ไม่รู้จักรายการย่อยในเนมสเปซ

journal.cli.depict.admission.identity.owner.poisoned = ตัวประสานงานของเจ้าของอยู่ในสถานะเสียหาย

journal.cli.depict.admission.identity.path.device = ไม่รับพาธแบบ verbatim และพาธอุปกรณ์ของ { $windows }

journal.cli.depict.admission.identity.path.encoding = พาธของ { $windows } ไม่อยู่ในรูปแบบ { $utf } ที่ถูกต้อง

journal.cli.depict.admission.identity.path.escape = พาธของ { $windows } ออกนอกไดเรกทอรีรากสัมบูรณ์

journal.cli.depict.admission.identity.path.nul = พาธของ { $windows } มี { $nul } อยู่ภายใน

journal.cli.depict.admission.identity.path.relative = พาธของ { $windows } ต้องระบุครบถ้วน

journal.cli.depict.admission.identity.path.server = พาธ { $unc } ของ { $windows } ไม่ระบุเซิร์ฟเวอร์

journal.cli.depict.admission.identity.path.share = พาธ { $unc } ของ { $windows } ไม่ระบุชื่อที่แชร์

journal.cli.depict.admission.identity.path.size = พาธยาวเกิน { $limit } ไบต์

journal.cli.depict.admission.identity.prepared = เตรียมรายการข้อมูลระบุตัวตนของการติดตั้งแล้ว

journal.cli.depict.admission.identity.record.missing = ไม่พบรายการข้อมูลของเนมสเปซ

journal.cli.depict.admission.identity.record.size = รายการข้อมูลระบุตัวตนเกินขีดจำกัด

journal.cli.depict.admission.identity.root.mismatch = รายการข้อมูลไม่ได้ผูกกับไดเรกทอรีรากที่ขอ

journal.cli.depict.admission.identity.storage.directory = พาธที่เก็บข้อมูลไม่ใช่ไดเรกทอรี

journal.cli.depict.admission.identity.storage.file = พาธที่เก็บข้อมูลไม่ใช่ไฟล์ปกติ

journal.cli.depict.admission.identity.storage.reparse = พาธที่เก็บข้อมูลเป็น reparse point

journal.cli.depict.admission.identity.tombstoned = ทำเครื่องหมายว่าลบรายการข้อมูลระบุตัวตนของการติดตั้งแล้ว

journal.cli.depict.admission.nonce = ค่า nonce ของจุดเชื่อมต่อเริ่มทำงานไม่ถูกต้อง

journal.cli.depict.admission.obsolete = เลิกใช้เครื่องหมายเริ่มทำงานของ { $windows } นี้แล้ว

journal.cli.depict.admission.offer.mismatch = ที่มาของข้อเสนอเริ่มทำงานไม่ตรงกัน

journal.cli.depict.admission.parent.mismatch = เซิร์ฟเวอร์เริ่มทำงานไม่ใช่กระบวนการแม่โดยตรงที่กำหนด

journal.cli.depict.admission.parent.provenance = ที่มาของการเริ่มทำงานจากกระบวนการแม่ไม่ถูกต้อง

journal.cli.depict.admission.peer.unverified = ยืนยันไม่ได้ว่าปลายอีกด้านของไปป์เริ่มทำงานยังทำงานอยู่

journal.cli.depict.admission.process.creation = ไม่มี { $filetime } สำหรับเวลาสร้างกระบวนการ { $windows } ปัจจุบัน

journal.cli.depict.admission.process.signaled = กระบวนการ { $windows } ปัจจุบันอยู่ในสถานะ signaled

journal.cli.depict.admission.provenance = ที่มาของการเริ่มทำงานไม่ถูกต้อง

journal.cli.depict.admission.record.ascii = รายการข้อมูลระบุตัวตนไม่ใช่ { $ascii }

journal.cli.depict.admission.record.checksum = ค่าเช็กซัมของรายการข้อมูลระบุตัวตนไม่ตรงกัน

journal.cli.depict.admission.record.field = { $field } ของรายการข้อมูลระบุตัวตนไม่ถูกต้อง

journal.cli.depict.admission.record.lines = รายการข้อมูลระบุตัวตนต้องมี 8 บรรทัดพอดีโดยใช้ { $linefeed }

journal.cli.depict.admission.record.size = รายการข้อมูลระบุตัวตนมีขนาดเกิน { $size }

journal.cli.depict.admission.root.missing = ไฟล์โปรแกรมสำหรับเริ่มทำงานไม่มีไดเรกทอรีรากของการติดตั้ง

journal.cli.depict.admission.server.mismatch = ข้อมูลระบุตัวตนของเซิร์ฟเวอร์ไปป์เริ่มทำงานไม่ตรงกัน

journal.cli.depict.admission.snapshot.absent = ไม่พบกระบวนการปัจจุบันในสแนปช็อตของกระบวนการแม่

journal.cli.depict.admission.task.provenance = ที่มาของงานที่ติดตั้งไว้ไม่ถูกต้อง

journal.cli.depict.admission.wait.complete = รอ { $io } สำหรับเริ่มทำงานไม่สำเร็จ: { $error } ยกเลิก { $io } เสร็จแล้ว

journal.cli.depict.admission.wait.deadline.complete = เลยกำหนดเวลาเริ่มทำงานแล้ว ยกเลิก { $io } เสร็จแล้ว

journal.cli.depict.admission.wait.deadline.incomplete = เลยกำหนดเวลาเริ่มทำงานแล้ว เก็บงานเก็บกวาด { $io } ที่ยังไม่เสร็จไว้

journal.cli.depict.admission.wait.incomplete = รอ { $io } สำหรับเริ่มทำงานไม่สำเร็จ: { $error } เก็บงานเก็บกวาด { $io } ที่ยังไม่เสร็จไว้

journal.cli.depict.detection.unavailable = การตรวจจับวัตถุไม่พร้อมใช้งาน เรียกใช้ `{ $command }` เพื่อตรวจสอบหรือซ่อมไฟล์ของ { $engine }

journal.cli.depict.detection.unavailable.windows = การตรวจจับวัตถุใช้งานไม่ได้ ซ่อมแซมหรือติดตั้ง journal ของคุณใหม่

journal.cli.depict.help = usage: { $syntax }

journal.cli.depict.metadata.invalid = depict แบบเนทีฟ: { $variable } ไม่ใช่ { $format } ที่ถูกต้อง

journal.cli.describe.cancelled = ยกเลิก describe แล้ว

journal.cli.describe.decode.failed = ถอดรหัสวิดีโอไม่สำเร็จ: { $path }

journal.cli.describe.deferred = เลื่อนการทำงานของ describe ออกไป

journal.cli.describe.deferred.reason = เลื่อนการทำงานของ describe ออกไป: { $reason }

journal.cli.describe.faces.skipped = ข้ามการเพิ่มข้อมูลใบหน้า: { $kind }

journal.cli.describe.file.encoding = พาธวิดีโอต้องมีชื่อไฟล์แบบ { $encoding }

journal.cli.describe.output.encode = เข้ารหัสผลลัพธ์ไม่สำเร็จ: { $error }

journal.cli.describe.output.write = เขียนผลลัพธ์ไม่สำเร็จ: { $error }

journal.cli.describe.path.config = อ่านพาธของ journal ไม่ได้: { $reason }

journal.cli.describe.path.home = หาพาธของไดเรกทอรีบ้านไม่ได้: { $reason }

journal.cli.describe.pipeline.flat.bound = ชื่อตำแหน่งที่ผูกไว้มีอยู่แล้วและไม่ใช่ไดเรกทอรี

journal.cli.describe.pipeline.flat.create.flat.directory.child = สร้างรายการในไดเรกทอรีแบบชั้นเดียวที่ { $path } ไม่สำเร็จ: { $detail }

journal.cli.describe.pipeline.flat.normal = ชื่อต้องเป็นส่วนประกอบปกติเพียงส่วนเดียว

journal.cli.describe.pipeline.flat.read.flat.directory.identity = อ่านข้อมูลระบุตัวตนของไดเรกทอรีแบบชั้นเดียว { $path } ไม่สำเร็จ: { $detail }

journal.cli.describe.pipeline.flat.relative = พาธต้องมีส่วนประกอบปกติที่ใช้ได้ข้ามแพลตฟอร์มอย่างน้อยหนึ่งส่วน

journal.cli.describe.pipeline.flat.revalidate.flat.directory = ตรวจสอบไดเรกทอรีแบบชั้นเดียว { $path } อีกครั้งไม่สำเร็จ: { $detail }

journal.cli.describe.pipeline.flat.stat.flat.directory.descendant = อ่านข้อมูลสถานะของรายการในไดเรกทอรีแบบชั้นเดียว { $path } ไม่สำเร็จ: { $detail }

journal.cli.describe.pipeline.flat.stat.opened.flat.directory.descendant = อ่านข้อมูลสถานะของรายการที่เปิดแล้วในไดเรกทอรีแบบชั้นเดียว { $path } ไม่สำเร็จ: { $detail }

journal.cli.describe.pipeline.flat.utf8 = ชื่อไม่ใช่ข้อความ { $encoding } ที่ถูกต้อง

journal.cli.describe.pipeline.frames.failed = คำขอเฟรมของ describe ล้มเหลวทั้งหมด

journal.cli.describe.pipeline.install.observe.installed.destination.after.move = { $path }: ตรวจดูปลายทางที่ติดตั้งแล้วหลังย้าย: { $detail }

journal.cli.describe.pipeline.install.reconcile.install.after.failed.move = { $path }: ตรวจและปรับสถานะการติดตั้งหลังย้ายไม่สำเร็จ: { $detail }

journal.cli.describe.pipeline.install.revalidate.install.paths.after.move = { $path }: ตรวจสอบพาธการติดตั้งอีกครั้งหลังย้าย: { $detail }

journal.cli.describe.pipeline.jobs = { $flag } ต้องเป็นค่าบวก

journal.cli.describe.pipeline.merge.frame = ไม่พบเฟรมที่จะรวม

journal.cli.describe.pipeline.metadata.object = { $segment_meta } ต้องเป็นออบเจ็กต์

journal.cli.describe.pipeline.ocr.coverage = การอ่านหน้าจอด้วย { $ocr } ไม่ครอบคลุมทั้งหมด ข้อมูลวินิจฉัยเฟรมแบบส่วนตัวบันทึกส่วนที่ขาดไว้

journal.cli.describe.pipeline.ocr.publication = เผยแพร่ผล { $ocr } บนหน้าจอไม่สำเร็จ: { $kind }

journal.cli.describe.pipeline.ocr.retire = เลิกใช้ผลรวม { $ocr } บนหน้าจอที่ล้าสมัยไม่ได้: { $kind }

journal.cli.describe.pipeline.parent = วิดีโอไม่มีไดเรกทอรีระดับบน

journal.cli.describe.pipeline.progress = การประมวลผลชุดเฟรมของ describe ไม่มีความคืบหน้า

journal.cli.describe.pipeline.publish.anchor.is.not.a.mount.manager.volume.guid.path = ตำแหน่งอ้างอิงไม่ใช่พาธ { $guid } ของโวลุ่ม { $manager }

journal.cli.describe.pipeline.publish.changed = ข้อมูลที่เตรียมไว้สำหรับเผยแพร่เปลี่ยนไป

journal.cli.describe.pipeline.publish.component = ชื่อส่วนท้ายของพาธเผยแพร่ไม่ใช่ส่วนประกอบปกติ

journal.cli.describe.pipeline.publish.current.directory.is.not.valid.utf = ไดเรกทอรีปัจจุบันไม่อยู่ในรูปแบบ { $encoding } ที่ถูกต้อง

journal.cli.describe.pipeline.publish.destination = ปลายทางเผยแพร่ไม่ใช่ไฟล์ธรรมดา

journal.cli.describe.pipeline.publish.destination.already.identifies.the.source.file = ปลายทางระบุไฟล์ต้นทางอยู่แล้ว

journal.cli.describe.pipeline.publish.destination.changed.during.publication = ปลายทางเปลี่ยนระหว่างเผยแพร่

journal.cli.describe.pipeline.publish.destination.has.no.normal.name = ปลายทางไม่มีชื่อปกติ

journal.cli.describe.pipeline.publish.destination.is.a.reparse.point = ปลายทางเป็น reparse point

journal.cli.describe.pipeline.publish.destination.is.not.a.regular.file = ปลายทางไม่ใช่ไฟล์ปกติ

journal.cli.describe.pipeline.publish.identity = ข้อมูลระบุตัวตนที่เตรียมไว้สำหรับเผยแพร่เปลี่ยนไป

journal.cli.describe.pipeline.publish.identity.value.out.of.range = ค่าระบุตัวตนอยู่นอกช่วง

journal.cli.describe.pipeline.publish.install.publication.exhausted = ลองเผยแพร่การติดตั้งจนครบจำนวนครั้งแล้ว

journal.cli.describe.pipeline.publish.leaf = ไม่พบชื่อส่วนท้ายของพาธเผยแพร่

journal.cli.describe.pipeline.publish.mode.exceeds.o = โหมดมีค่าเกิน { $octal }

journal.cli.describe.pipeline.publish.move.spelling.contains.an.interior.nul = ชื่อพาธที่ใช้ย้ายมี { $nul } อยู่ภายใน

journal.cli.describe.pipeline.publish.parent = ไม่พบไดเรกทอรีระดับบนของพาธเผยแพร่

journal.cli.describe.pipeline.publish.path = { $path }: { $detail }

journal.cli.describe.pipeline.publish.publication.path.is.not.valid.utf = พาธเผยแพร่ไม่อยู่ในรูปแบบ { $encoding } ที่ถูกต้อง

journal.cli.describe.pipeline.publish.published.destination.identity.does.not.match.the.live.source = ข้อมูลระบุตัวตนของปลายทางที่เผยแพร่แล้วไม่ตรงกับต้นทางปัจจุบัน

journal.cli.describe.pipeline.publish.published.destination.is.not.a.regular.file = ปลายทางที่เผยแพร่แล้วไม่ใช่ไฟล์ปกติ

journal.cli.describe.pipeline.publish.published.destination.name.is.absent = ไม่พบชื่อปลายทางที่เผยแพร่แล้ว

journal.cli.describe.pipeline.publish.source.and.destination.are.on.different.volumes = ต้นทางและปลายทางอยู่คนละโวลุ่ม

journal.cli.describe.pipeline.publish.source.and.destination.name.the.same.file = ต้นทางและปลายทางระบุไฟล์เดียวกัน

journal.cli.describe.pipeline.publish.source.has.no.normal.name = ต้นทางไม่มีชื่อปกติ

journal.cli.describe.pipeline.publish.source.identity.changed.before.publication = ข้อมูลระบุตัวตนของต้นทางเปลี่ยนก่อนเผยแพร่

journal.cli.describe.pipeline.publish.source.identity.is.negative = รหัสระบุต้นทางมีค่าติดลบ

journal.cli.describe.pipeline.publish.source.name.changed.before.publication = ชื่อต้นทางเปลี่ยนก่อนเผยแพร่

journal.cli.describe.pipeline.publish.source.name.is.absent.before.publication = ไม่พบชื่อต้นทางก่อนเผยแพร่

journal.cli.describe.pipeline.publish.sync = ซิงก์ไดเรกทอรีระดับบนของพาธเผยแพร่ใน describe ไม่สำเร็จ: { $error }

journal.cli.describe.pipeline.publish.uncertain = { $path }: { $operation }: { $detail }

journal.cli.describe.pipeline.reappear = ไม่พบเฟรม { $frame } ของ describe อีกครั้งด้วยตราประทับเวลาเดิม

journal.cli.describe.pipeline.record.parent.changed = ไดเรกทอรีระดับบนของข้อความบนหน้าจอเปลี่ยนไป

journal.cli.describe.pipeline.record.parent.plain = ไดเรกทอรีระดับบนของข้อความบนหน้าจอไม่ใช่ไดเรกทอรีธรรมดา

journal.cli.describe.pipeline.reopen = describe เปิดวิดีโออีกครั้งเพื่อสร้างข้อมูลเฟรมไม่ได้

journal.cli.describe.pipeline.resize = ปรับขนาดเฟรมสำหรับจัดหมวดหมู่ไม่สำเร็จ

journal.cli.describe.pipeline.response.id = คำตอบของเซสชันไม่มี id

journal.cli.describe.pipeline.response.unmatched = ไม่พบคำขอที่ตรงกับคำตอบ

journal.cli.describe.pipeline.retry.binding = การผูกเฟรมสำหรับลอง { $ocr } อีกครั้งเปลี่ยนไป

journal.cli.describe.pipeline.retry.evidence.missing = ไม่พบหลักฐานสำหรับลองอีกครั้ง

journal.cli.describe.pipeline.retry.handler = ตัวจัดการความล้มเหลวแบบเนทีฟเปลี่ยนไป

journal.cli.describe.pipeline.retry.id = ข้อมูลระบุตัวตนของการลองอีกครั้งแบบเนทีฟไม่อยู่ในรูปแบบ { $encoding }

journal.cli.describe.pipeline.retry.incomplete = ลอง { $ocr } อีกครั้งแล้วแต่ไปไม่ถึงเฟรมสุดท้ายที่เข้าเกณฑ์

journal.cli.describe.pipeline.retry.input.changed = ข้อมูลเข้าของการลองอีกครั้งเปลี่ยนระหว่างอ่าน

journal.cli.describe.pipeline.retry.input.regular = ข้อมูลเข้าของการลองอีกครั้งไม่ใช่ไฟล์ปกติ

journal.cli.describe.pipeline.retry.io.allocate = จัดสรรพื้นที่พักข้อมูลไม่ได้

journal.cli.describe.pipeline.retry.io.dest.namespace = เนมสเปซของปลายทางเปลี่ยนก่อนเผยแพร่

journal.cli.describe.pipeline.retry.io.file.kind = รายการนี้ไม่ใช่ไฟล์ปกติ

journal.cli.describe.pipeline.retry.io.file.reparse = รายการนี้เป็น reparse point

journal.cli.describe.pipeline.retry.io.fsync = fsync ไดเรกทอรีระดับบนของ { $path } ทำงานได้ไม่สมบูรณ์: { $error }

journal.cli.describe.pipeline.retry.io.parent.identity = ข้อมูลระบุตัวตนของไดเรกทอรีระดับบนที่ผูกไว้เปลี่ยนก่อนเผยแพร่

journal.cli.describe.pipeline.retry.io.parent.kind = ตำแหน่งระดับบนไม่ใช่ไดเรกทอรีจริง

journal.cli.describe.pipeline.retry.io.parent.rename = พาธไดเรกทอรีระดับบนเปลี่ยนก่อนเผยแพร่

journal.cli.describe.pipeline.retry.io.parent.reparse = ตำแหน่งระดับบนเป็น reparse point

journal.cli.describe.pipeline.retry.io.prepare = ข้อมูลระบุตัวตนของพื้นที่พักข้อมูลเปลี่ยนระหว่างเตรียม

journal.cli.describe.pipeline.retry.io.stage.identity = ข้อมูลระบุตัวตนของพื้นที่พักข้อมูลเปลี่ยนก่อนเผยแพร่

journal.cli.describe.pipeline.retry.io.stage.namespace = เนมสเปซของพื้นที่พักข้อมูลเปลี่ยนก่อนเผยแพร่

journal.cli.describe.pipeline.retry.io.tmp = จัดสรรไฟล์ชั่วคราวชื่อไม่ซ้ำไม่ได้

journal.cli.describe.pipeline.retry.journal = journal สำหรับลองอีกครั้งแบบเนทีฟไม่ตรงกัน

journal.cli.describe.pipeline.retry.open = เปิดวิดีโออีกครั้งเพื่อลอง { $ocr } ไม่ได้

journal.cli.describe.pipeline.retry.permission.changed = สิทธิ์ลองอีกครั้งแบบเนทีฟเปลี่ยนไป

journal.cli.describe.pipeline.retry.permission.missing = ไม่พบสิทธิ์ลองอีกครั้งแบบเนทีฟ

journal.cli.describe.pipeline.root.canonicalize.journal.root = แปลงพาธรากของ journal เป็นรูปแบบมาตรฐาน: { $detail }

journal.cli.describe.pipeline.root.cloud.files.sync.root.status.could.not.be.verified = ยืนยันสถานะรากการซิงก์ของ { $cloud_files } ไม่ได้

journal.cli.describe.pipeline.root.filesystem.is.not.ntfs.or.refs = ระบบไฟล์ไม่ใช่ { $ntfs } หรือ { $refs }

journal.cli.describe.pipeline.root.filesystem.type.could.not.be.verified = ยืนยันประเภทระบบไฟล์ไม่ได้

journal.cli.describe.pipeline.root.journal.root.contains.a.reparse.point = พาธรากของ journal มี reparse point

journal.cli.describe.pipeline.root.journal.root.contains.an.interior.nul = พาธรากของ journal มี { $nul } อยู่ภายใน

journal.cli.describe.pipeline.root.journal.root.has.an.invalid.portable.name = ชื่อรากของ journal ไม่ถูกต้องสำหรับการใช้ข้ามแพลตฟอร์ม

journal.cli.describe.pipeline.root.journal.root.is.a.cloud.files.sync.root = รากของ journal เป็นรากการซิงก์ของ { $cloud_files }

journal.cli.describe.pipeline.root.journal.root.is.a.reparse.point = รากของ journal เป็น reparse point

journal.cli.describe.pipeline.root.journal.root.is.on.a.non.local.volume = รากของ journal อยู่บนโวลุ่มนอกเครื่อง

journal.cli.describe.pipeline.root.journal.root.is.on.a.ram.disk = รากของ journal อยู่บนดิสก์ { $ram }

journal.cli.describe.pipeline.root.journal.root.is.on.removable.or.optical.media = รากของ journal อยู่บนสื่อแบบถอดได้หรือสื่อออปติคัล

journal.cli.describe.pipeline.root.journal.root.must.be.lexically.canonical = พาธรากของ journal ต้องอยู่ในรูปแบบมาตรฐานตามตัวอักษร

journal.cli.describe.pipeline.root.journal.root.must.use.a.fully.qualified.drive.path = รากของ journal ต้องใช้พาธไดรฟ์ที่ระบุครบถ้วน

journal.cli.describe.pipeline.root.journal.root.volume.type.is.unknown = ไม่ทราบประเภทโวลุ่มของราก journal

journal.cli.describe.pipeline.root.open.filesystem.root = เปิดรากของระบบไฟล์: { $detail }

journal.cli.describe.pipeline.root.open.journal.directory = เปิดไดเรกทอรีของ journal: { $detail }

journal.cli.describe.pipeline.root.open.journal.root = เปิดไดเรกทอรีรากของ journal: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.ancestor = เปิดไดเรกทอรีระดับบนของราก journal: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.namespace.watch = เปิดตัวตรวจการเปลี่ยนชื่อในเนมสเปซของราก journal: { $detail }

journal.cli.describe.pipeline.root.open.verified.drive.root = เปิดรากของไดรฟ์ที่ตรวจสอบแล้ว: { $detail }

journal.cli.describe.pipeline.root.open.verified.journal.root = เปิดรากของ journal ที่ตรวจสอบแล้ว: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.ancestor.attributes = สอบถามแอตทริบิวต์ของไดเรกทอรีระดับบนของราก journal: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.attributes = สอบถามแอตทริบิวต์ของราก journal: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.drive.type = สอบถามประเภทไดรฟ์ของราก journal: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.identity = สอบถามข้อมูลระบุตัวตนของราก journal: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.attributes = สอบถามแอตทริบิวต์ของตัวตรวจการเปลี่ยนชื่อในเนมสเปซของราก journal: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.identity = สอบถามข้อมูลระบุตัวตนของตัวตรวจการเปลี่ยนชื่อในเนมสเปซของราก journal: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.attributes = สอบถามแอตทริบิวต์ของราก journal ที่เก็บไว้: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.identity = สอบถามข้อมูลระบุตัวตนของราก journal ที่เก็บไว้: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.attributes = สอบถามแอตทริบิวต์ของรากไดรฟ์ที่ตรวจสอบแล้ว: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.identity = สอบถามข้อมูลระบุตัวตนของรากไดรฟ์ที่ตรวจสอบแล้ว: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.attributes = สอบถามแอตทริบิวต์ของราก journal ที่ตรวจสอบแล้ว: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.identity = สอบถามข้อมูลระบุตัวตนของราก journal ที่ตรวจสอบแล้ว: { $detail }

journal.cli.describe.pipeline.root.read.source.file.identity = อ่านข้อมูลระบุตัวตนของไฟล์ต้นทาง: { $detail }

journal.cli.describe.pipeline.root.restat.acquired.journal.root = อ่านข้อมูลสถานะของราก journal ที่ได้มาอีกครั้ง: { $detail }

journal.cli.describe.pipeline.root.stat.acquired.journal.root = อ่านข้อมูลสถานะของราก journal ที่ได้มา: { $detail }

journal.cli.describe.pipeline.root.stat.canonical.root.component = อ่านข้อมูลสถานะของส่วนประกอบพาธรากแบบมาตรฐาน: { $detail }

journal.cli.describe.pipeline.root.stat.opened.canonical.root.component = อ่านข้อมูลสถานะของส่วนประกอบพาธรากแบบมาตรฐานที่เปิดแล้ว: { $detail }

journal.cli.describe.pipeline.root.stat.opened.filesystem.root = อ่านข้อมูลสถานะของรากระบบไฟล์ที่เปิดแล้ว: { $detail }

journal.cli.describe.pipeline.row.frame = แถวผลลัพธ์ของ describe ไม่มี { $frame_key }

journal.cli.describe.pipeline.source.bytes = ไบต์ต้นทางของ { $ocr } เปลี่ยนไป

journal.cli.describe.pipeline.source.changed = ต้นทางของ { $ocr } เปลี่ยนก่อนเผยแพร่

journal.cli.describe.pipeline.source.identity = ข้อมูลระบุตัวตนของต้นทาง { $ocr } เปลี่ยนไป

journal.cli.describe.pipeline.source.open = ต้นทางของ { $ocr } เปลี่ยนระหว่างเปิด

journal.cli.describe.pipeline.source.plain = ต้นทางของ { $ocr } ไม่ใช่ไฟล์ธรรมดา

journal.cli.describe.pipeline.temp = จัดสรรไฟล์ชั่วคราวสำหรับ describe ไม่ได้

journal.cli.describe.pipeline.timestamp = เฟรม { $frame } ของ describe ไม่มีตราประทับเวลา

journal.cli.describe.pipeline.windows.cleanup = { $detail } ลบพื้นที่พักข้อมูล { $stage } ไม่ได้: { $error }

journal.cli.describe.pipeline.windows.name.alternate.data.stream = ชื่อมีเครื่องหมายทวิภาค

journal.cli.describe.pipeline.windows.name.control = ชื่อมีอักขระควบคุม

journal.cli.describe.pipeline.windows.name.dot.component = ใช้ "." และ ".." เป็นชื่อไม่ได้

journal.cli.describe.pipeline.windows.name.empty = ชื่อว่าง

journal.cli.describe.pipeline.windows.name.forbidden.character = ชื่อมีอักขระที่ { $windows } ไม่อนุญาต

journal.cli.describe.pipeline.windows.name.reserved.device = { $windows } สงวนชื่อนี้ไว้

journal.cli.describe.pipeline.windows.name.root.or.prefix = ชื่อต้องเป็นส่วนประกอบสัมพัทธ์เพียงส่วนเดียว

journal.cli.describe.pipeline.windows.name.separator = ชื่อมีตัวคั่นพาธ

journal.cli.describe.pipeline.windows.name.too.long = ชื่อมีความยาวเกิน { $length_limit } ไบต์ในรูปแบบ { $encoding }

journal.cli.describe.pipeline.windows.name.trailing.dot.or.space = ชื่อลงท้ายด้วยจุดหรือช่องว่าง

journal.cli.describe.pipeline.windows.path.already.exists = ไดเรกทอรีระดับบน "{ $component }" ของพาธเผยแพร่ปรากฏขึ้นระหว่างการสร้างแบบไม่เขียนทับ

journal.cli.describe.pipeline.windows.path.classify.install.source = จัดประเภทต้นทางการติดตั้ง: { $detail }

journal.cli.describe.pipeline.windows.path.component = ส่วนประกอบของพาธเผยแพร่ใช้ข้ามแพลตฟอร์มไม่ได้: { $detail }

journal.cli.describe.pipeline.windows.path.create.publication.path.ancestor = สร้างไดเรกทอรีระดับบนของพาธเผยแพร่: { $detail }

journal.cli.describe.pipeline.windows.path.dot.component = พาธเผยแพร่มี "." หรือ ".."

journal.cli.describe.pipeline.windows.path.drive.relative = พาธเผยแพร่เป็นพาธสัมพัทธ์กับไดรฟ์

journal.cli.describe.pipeline.windows.path.empty = พาธเผยแพร่ว่าง

journal.cli.describe.pipeline.windows.path.identity.changed = ข้อมูลระบุตัวตนของพาธเผยแพร่เปลี่ยนที่ระดับ { $level } ที่เก็บไว้

journal.cli.describe.pipeline.windows.path.identity.mismatch = ข้อมูลระบุตัวตนของไดเรกทอรีระดับบน "{ $component }" ในพาธเผยแพร่เปลี่ยนระหว่างสร้างกับเปิดอีกครั้ง

journal.cli.describe.pipeline.windows.path.interior.nul = พาธเผยแพร่มี { $nul } อยู่ภายใน

journal.cli.describe.pipeline.windows.path.missing = ไม่พบส่วนประกอบ "{ $component }" ของพาธเผยแพร่

journal.cli.describe.pipeline.windows.path.move.spelling.diverged = พาธที่ใช้ย้ายเพื่อเผยแพร่ไม่ได้ระบุไดเรกทอรีระดับบนสุดท้ายอีกแล้ว

journal.cli.describe.pipeline.windows.path.not.directory = ไดเรกทอรีระดับบน "{ $component }" ของพาธเผยแพร่ไม่ใช่ไดเรกทอรี

journal.cli.describe.pipeline.windows.path.not.regular.file = รายการส่วนท้าย "{ $component }" ของพาธเผยแพร่ไม่ใช่ไฟล์ปกติ

journal.cli.describe.pipeline.windows.path.open.install.source = เปิดต้นทางการติดตั้ง: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.ancestor = เปิดไดเรกทอรีระดับบนของพาธเผยแพร่: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.anchor = เปิดตำแหน่งอ้างอิงของพาธเผยแพร่: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.move.spelling = เปิดพาธที่ใช้ย้ายเพื่อเผยแพร่: { $detail }

journal.cli.describe.pipeline.windows.path.path.too.long = พาธเผยแพร่ยาวเกินขีดจำกัดสำหรับพาธแบบขยาย

journal.cli.describe.pipeline.windows.path.query.install.path.attributes = สอบถามแอตทริบิวต์ของพาธติดตั้ง: { $detail }

journal.cli.describe.pipeline.windows.path.query.install.source.identity = สอบถามข้อมูลระบุตัวตนของต้นทางการติดตั้ง: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.attributes = สอบถามแอตทริบิวต์ของพาธเผยแพร่: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.identity = สอบถามข้อมูลระบุตัวตนของพาธเผยแพร่: { $detail }

journal.cli.describe.pipeline.windows.path.reopen.publication.path.ancestor = เปิดไดเรกทอรีระดับบนของพาธเผยแพร่อีกครั้ง: { $detail }

journal.cli.describe.pipeline.windows.path.reparse.point = ไดเรกทอรีระดับบน "{ $component }" ของพาธเผยแพร่เป็น reparse point

journal.cli.describe.pipeline.windows.path.resolve.publication.path.current.directory = หาพาธไดเรกทอรีปัจจุบันที่ใช้เผยแพร่: { $detail }

journal.cli.describe.pipeline.windows.path.revalidate.install.source.after.classification = ตรวจสอบต้นทางการติดตั้งอีกครั้งหลังจัดประเภท: { $detail }

journal.cli.describe.pipeline.windows.path.root.only = พาธเผยแพร่เป็นรากไดรฟ์ที่ไม่มีปลายทาง

journal.cli.describe.pipeline.windows.path.rooted.without.drive = พาธเผยแพร่เริ่มจากรากแต่ไม่ระบุไดรฟ์

journal.cli.describe.pipeline.windows.path.unc.or.device.prefix = พาธเผยแพร่มีคำนำหน้าแบบ { $unc } หรือแบบอุปกรณ์

journal.cli.describe.pipeline.windows.path.unstable = พาธเผยแพร่ไม่มี { $guid } ของโวลุ่มจาก { $manager }: { $detail }

journal.cli.describe.pipeline.withdraw = เตรียมถอนผล { $ocr } บนหน้าจอไม่ได้: { $detail }

journal.cli.describe.settings.finite = { $setting } ต้องเป็นจำนวนจำกัด

journal.cli.describe.settings.importance = { $setting } ต้องเป็น { $ignore }, { $low }, { $normal } หรือ { $high }

journal.cli.describe.settings.object = { $setting } ต้องเป็นออบเจ็กต์

journal.cli.describe.settings.string = { $setting } ต้องเป็นสตริง

journal.cli.describe.settings.strings = { $setting } ต้องเป็นอาร์เรย์ของสตริง

journal.cli.describe.settings.uint = { $setting } ต้องเป็นจำนวนเต็ม 32 บิตแบบไม่มีเครื่องหมาย

journal.cli.describe.stored.error.empty = ผลตอบกลับ Markdown ของ { $category } ว่าง

journal.cli.describe.stored.error.incomplete = การสกัดข้อมูลยังไม่เสร็จสักครั้ง

journal.cli.describe.stored.error.invalid = ผลตอบกลับ { $format } ไม่ถูกต้อง

journal.cli.describe.stored.error.invalid.category = ผลตอบกลับ { $format } ของ { $category } ไม่ถูกต้อง: { $error }

journal.cli.describe.stored.error.resize = ปรับขนาดเฟรมสำหรับสกัดข้อมูลไม่สำเร็จ

journal.cli.describe.stored.error.schema = ตรวจสอบความถูกต้องของสคีมาสำหรับ { $category } ไม่สำเร็จ

journal.cli.describe.stored.error.schema.detail = ตรวจสอบความถูกต้องของสคีมาสำหรับ { $category } ไม่สำเร็จ: { $errors }

journal.cli.describe.stored.error.truncated = ผลตอบกลับ Markdown ของ { $category } ถูกตัดทอน

journal.cli.describe.stored.note.bounded = [{ $mark }: จำกัดผลการสกัดก่อนเก็บใน journal โดยปรับหรือตัดข้อความที่มีความยาวผิดปกติ]

journal.cli.describe.stored.note.ocr = ข้อความที่รู้จำจากหน้าจอของคุณ อาจมีข้อผิดพลาดในการรู้จำ ข้อความนี้บอกสิ่งที่ปรากฏ ไม่ได้บอกว่าคุณอ่าน พิมพ์ หรือทำอะไร การปิดบังรหัสผ่านและข้อมูลลับอื่น ๆ ทำเท่าที่ทำได้ และสิ่งที่คุณเว้นไว้จากคำอธิบายหน้าจอจะไม่ถูกลบออกจากข้อความนี้

journal.cli.describe.stored.ocr.heading = { $clock } · { $category }

journal.cli.describe.usage.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $argument }

journal.cli.describe.usage.backfill.arguments = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: การประมวลผลใบหน้าย้อนหลังต้องมี { $arguments }

journal.cli.describe.usage.backfill.budget = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ขีดจำกัดการประมวลผลใบหน้าย้อนหลังอยู่นอกช่วงที่อนุญาต

journal.cli.describe.usage.backfill.desktop = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ประมวลผลใบหน้าย้อนหลังได้เฉพาะบน journal สำหรับเดสก์ท็อป

journal.cli.describe.usage.describe.repeated = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ระบุ { $describe_flag } มากกว่าหนึ่งครั้ง

journal.cli.describe.usage.file.extra = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ระบุพาธวิดีโอได้เพียงพาธเดียว

journal.cli.describe.usage.file.required = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $file }

journal.cli.describe.usage.frames.repeated = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ระบุ { $frames_only_flag } มากกว่าหนึ่งครั้ง

journal.cli.describe.usage.help = usage: { $syntax }

journal.cli.describe.usage.help.extra = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: { $help_flag } ไม่รับอาร์กิวเมนต์อื่น

journal.cli.describe.usage.jobs.positive = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: { $jobs_flag } ต้องเป็นจำนวนเต็มบวก

journal.cli.describe.usage.jobs.repeated = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ระบุ { $jobs_flag } มากกว่าหนึ่งครั้ง

journal.cli.describe.usage.journal.path = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: { $journal_flag } ต้องระบุพาธ

journal.cli.describe.usage.journal.repeated = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ระบุ { $journal_flag } มากกว่าหนึ่งครั้ง

journal.cli.describe.usage.mode.required = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ต้องระบุ { $frames_only_flag } หรือ { $describe_flag } เพียงอย่างเดียว

journal.cli.describe.usage.redo.mode = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: { $redo_flag } ต้องใช้ร่วมกับ { $describe_flag }

journal.cli.describe.usage.redo.repeated = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ระบุ { $redo_flag } มากกว่าหนึ่งครั้ง

journal.cli.describe.usage.registry.extra = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: { $category_registry_flag } ไม่รับอาร์กิวเมนต์อื่น

journal.cli.describe.usage.version.extra = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: { $version_flag } ไม่รับอาร์กิวเมนต์อื่น

journal.cli.grab.alternatives.days = วันที่ที่มี (5 วันใกล้ที่สุด):

journal.cli.grab.alternatives.screens = หน้าจอที่มีใน { $day }/{ $stream }/{ $segment }:

journal.cli.grab.alternatives.segments = ช่วงที่มีใน { $day }/{ $stream }:

journal.cli.grab.alternatives.streams = สตรีมข้อมูลที่มีในวันที่ { $day }:

journal.cli.grab.error.captured.not.analyzed = หน้าจอ { $screen } ในช่วง { $segment } มีวิดีโอ แต่ไม่มีการวิเคราะห์

journal.cli.grab.error.day.not.found = ไม่พบวันที่ { $day }

journal.cli.grab.error.decode.failed.ids = ถอดรหัสเฟรมตาม ID ไม่สำเร็จ: { $ids }

journal.cli.grab.error.decode.invalid.rgb = ถอดรหัสวิดีโอไม่สำเร็จ: เฟรม RGB ไม่ถูกต้อง

journal.cli.grab.error.decode.no.video = ถอดรหัสวิดีโอไม่สำเร็จ: ไม่มีสตรีมวิดีโอ

journal.cli.grab.error.decode.video = ถอดรหัสวิดีโอไม่สำเร็จ: { $error }

journal.cli.grab.error.decoder.init = เริ่มตัวถอดรหัสวิดีโอไม่สำเร็จ: { $error }

journal.cli.grab.error.force.requires.out = { $force_flag } ต้องใช้ร่วมกับ { $out_flag }

journal.cli.grab.error.frame.id.positive = ID เฟรมต้องเป็นจำนวนเต็มบวก แต่ได้รับ "{ $token }"

journal.cli.grab.error.frame.id.unique = ID เฟรมต้องไม่ซ้ำกัน: { $frame_id }

journal.cli.grab.error.frame.not.found = ไม่พบ ID เฟรม { $frame_id } ในหน้าจอ { $screen } ของช่วง { $segment }

journal.cli.grab.error.invalid.frame.id = ID เฟรมไม่ถูกต้อง

journal.cli.grab.error.invalid.level4 = ข้อมูลสำหรับแสดงผลระดับ 4 ไม่ถูกต้อง

journal.cli.grab.error.invalid.level5a = ข้อมูลสำหรับแสดงผลระดับ 5a ไม่ถูกต้อง

journal.cli.grab.error.invalid.render.payload = ข้อมูลสำหรับแสดงผลไม่ถูกต้อง

journal.cli.grab.error.invalid.segment.key = ช่วง { $segment } ไม่ใช่คีย์ { $format } ที่ถูกต้อง

journal.cli.grab.error.io = เข้าถึง { $path } ไม่สำเร็จ: { $error }

journal.cli.grab.error.legacy.schema = ไฟล์หน้าจอใช้สคีมาก่อนมี frame_id จึงเลือกเฟรมไม่ได้

journal.cli.grab.error.multiple.ids.require.out = เมื่อระบุหลาย ID เฟรม ต้องใช้ { $out_flag }

journal.cli.grab.error.out.exists = พาธผลลัพธ์มีอยู่แล้ว (ใช้ { $force_flag }): { $paths }

journal.cli.grab.error.out.extension = { $out_flag } ต้องลงท้ายด้วย { $extensions }

journal.cli.grab.error.out.filename = พาธผลลัพธ์ไม่มีชื่อไฟล์ที่ถูกต้อง

journal.cli.grab.error.out.requires.five.tokens = { $out_flag } ต้องระบุ day stream segment screen และ frame-id

journal.cli.grab.error.save.image = บันทึกรูปภาพไม่สำเร็จ: { $error }

journal.cli.grab.error.screen.not.found = ไม่พบหน้าจอ { $screen } ใน { $day }/{ $stream }/{ $segment }

journal.cli.grab.error.segment.not.found = ไม่พบช่วง { $segment } ใน { $day }/{ $stream }
journal.cli.grab.error.segment.two.folders = ช่วง { $segment } มีสองโฟลเดอร์ใน { $day } และทั้งสองโฟลเดอร์มีหน้าจอ grab ไม่รู้ว่าคุณต้องการโฟลเดอร์ไหน ให้เปิดโฟลเดอร์ใดโฟลเดอร์หนึ่งโดยตรง:

journal.cli.grab.error.stream.not.found = ไม่พบสตรีมข้อมูล { $stream } ในวันที่ { $day }

journal.cli.grab.error.timestamp.finite = ตราประทับเวลาต้องมีค่าจำกัด

journal.cli.grab.error.timestamp.invalid = ตราประทับเวลาไม่ถูกต้อง

journal.cli.grab.error.timestamp.range = ตราประทับเวลาอยู่นอกช่วง

journal.cli.grab.error.too.many.tokens = grab รับค่าตามตำแหน่งได้สูงสุด 5 ค่า: day stream segment screen frame-id

journal.cli.grab.error.unsupported.level = ไม่รองรับระดับผลลัพธ์นี้

journal.cli.grab.error.unsupported.level.named = ไม่รองรับระดับผลลัพธ์นี้: { $level }

journal.cli.grab.error.video.missing = ไม่พบวิดีโอดิบของหน้าจอ { $screen } ในช่วง { $segment }

journal.cli.grab.error.video.missing.with.reason = { $reason } ยังเข้าถึงเฉพาะเมทาดาทาได้ผ่าน: { $command }

journal.cli.grab.frame.note.error = ข้อผิดพลาด: { $text }

journal.cli.grab.header.abs.time = เวลาจริง

journal.cli.grab.header.connector = ช่องเชื่อมต่อ

journal.cli.grab.header.day = วัน

journal.cli.grab.header.end = สิ้นสุด

journal.cli.grab.header.frame.id = ID เฟรม

journal.cli.grab.header.frames.analyzed = เฟรมที่วิเคราะห์แล้ว

journal.cli.grab.header.notes = หมายเหตุ

journal.cli.grab.header.position = ตำแหน่ง

journal.cli.grab.header.primary = ป้ายกำกับหลัก

journal.cli.grab.header.screen = หน้าจอ

journal.cli.grab.header.screens = หน้าจอ

journal.cli.grab.header.segment = ช่วง

journal.cli.grab.header.segments = ช่วง

journal.cli.grab.header.start = เริ่ม

journal.cli.grab.header.status = สถานะ

journal.cli.grab.header.stream = สตรีมข้อมูล

journal.cli.grab.header.streams = สตรีมข้อมูล

journal.cli.grab.header.timestamp = ตราประทับเวลา

journal.cli.grab.level4.empty = ไม่มีเฟรมที่เข้าเกณฑ์ในการวิเคราะห์หน้าจอนี้

journal.cli.grab.level4.footer = ตรวจสอบ:        { $inspect_command }{ $line_break }บันทึกหนึ่งเฟรม:    { $save_one_command }{ $line_break }บันทึกหลายเฟรม:   { $save_many_command }{ $line_break }{ $line_break }วิธีแยกเฟรม:{ $line_break }  เมื่อบันทึกเฟรม grab จะถอดรหัสวิดีโอตั้งแต่ต้นจนถึง frame_id สูงสุดที่คุณขอ{ $line_break }  การบันทึก 7,12,23 ในครั้งเดียวจะถอดรหัสจำนวนเฟรมเท่ากับบันทึก 23 เพียงเฟรมเดียว{ $line_break }  ขอเฟรมจากหน้าจอเดียวกันพร้อมกัน{ $line_break }  ใช้ชื่อไฟล์รูปภาพสำหรับ PATH แม้เมื่อบันทึกหลายเฟรม

journal.cli.grab.level4.legacy = วิเคราะห์ 0 เฟรม: ไฟล์ใช้สคีมาก่อนมี frame_id

journal.cli.grab.level4.missing.video = ใช้โหมดบันทึกไม่ได้: { $reason }{ $line_break }ยังอ่านเมทาดาทาเฟรมด้านบนได้{ $line_break }{ $line_break }ตรวจสอบ: { $command }

journal.cli.grab.level5a.footer = บันทึก: { $save_command }{ $line_break }บันทึกเป็นชุด: { $batch_command }

journal.cli.grab.level5a.frame = เฟรม: { $value }

journal.cli.grab.level5a.jsonl = JSONL: { $value }

journal.cli.grab.level5a.notes = หมายเหตุ: { $value }

journal.cli.grab.level5a.screen = หน้าจอ: { $value }

journal.cli.grab.level5a.time = เวลา: { $value }

journal.cli.grab.level5a.video = วิดีโอ: { $value }

journal.cli.grab.missing.reason.offload = คุณลบวิดีโอต้นฉบับหลังจากระบบสำรองข้อมูลคัดลอกวิดีโอไว้

journal.cli.grab.missing.reason.owner = คุณลบวิดีโอต้นฉบับ

journal.cli.grab.missing.reason.policy = คุณลบวิดีโอต้นฉบับหลังจากระบบทำเครื่องหมายตามการตั้งค่าการเก็บรักษาของคุณ

journal.cli.grab.missing.reason.trash = วิดีโอต้นฉบับอยู่ในถังขยะ คุณกู้คืนได้ในการตั้งค่า

journal.cli.grab.missing.reason.unknown = วิดีโอต้นฉบับไม่อยู่ใน journal ของคุณแล้ว

journal.cli.grab.next = ถัดไป: { $command }

journal.cli.grab.saved = บันทึก { $path } แล้ว

journal.cli.grab.status.analyzed = วิเคราะห์แล้ว

journal.cli.grab.status.captured = บันทึกวิดีโอแล้ว ไม่มีการวิเคราะห์

journal.cli.grab.status.missing.offload = วิเคราะห์แล้ว คุณลบวิดีโอต้นฉบับหลังจากระบบสำรองข้อมูลคัดลอกวิดีโอไว้

journal.cli.grab.status.missing.owner = วิเคราะห์แล้ว คุณลบวิดีโอต้นฉบับ

journal.cli.grab.status.missing.policy = วิเคราะห์แล้ว คุณลบวิดีโอต้นฉบับหลังจากระบบทำเครื่องหมายตามการตั้งค่าการเก็บรักษาของคุณ

journal.cli.grab.status.missing.trash = วิเคราะห์แล้ว วิดีโอต้นฉบับอยู่ในถังขยะ

journal.cli.grab.status.missing.unknown = วิเคราะห์แล้ว วิดีโอต้นฉบับไม่อยู่ใน journal ของคุณแล้ว

journal.cli.maintenance.backup.erase = ลบจากข้อมูลสำรอง: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending }

journal.cli.maintenance.backup.erase.error.detail = ลบจากข้อมูลสำรอง: ข้อผิดพลาด { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.erase.reason = ลบจากข้อมูลสำรอง: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending } { $reason_field }{ $reason }

journal.cli.maintenance.backup.error = สำรองข้อมูล: ข้อผิดพลาด { $reason_field }{ $reason }

journal.cli.maintenance.backup.error.detail = สำรองข้อมูล: ข้อผิดพลาด { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.ok = สำรองข้อมูล: ok { $field }{ $snapshot }

journal.cli.maintenance.backup.paused = สำรองข้อมูล: ข้ามการทำงาน เพราะพักการสำรองข้อมูลไว้ จึงไม่ได้ทำงานใด เรียกใช้ `{ $resume }` เพื่อเริ่มอีกครั้ง

journal.cli.maintenance.backup.prune.error = ตัดข้อมูลสำรองเก่า: ข้อผิดพลาด { $reason_field }{ $reason }

journal.cli.maintenance.backup.prune.error.detail = ตัดข้อมูลสำรองเก่า: ข้อผิดพลาด { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.prune.ok = ตัดข้อมูลสำรองเก่า: ok

journal.cli.maintenance.backup.prune.paused = backup prune: ข้ามการทำงาน เพราะพักการสำรองข้อมูลไว้ จึงไม่ได้ทำงานใด เรียกใช้ `{ $resume }` เพื่อเริ่มอีกครั้ง

journal.cli.maintenance.backup.prune.skipped = ตัดข้อมูลสำรองเก่า: ข้าม

journal.cli.maintenance.backup.skipped = สำรองข้อมูล: ข้าม


journal.cli.maintenance.backup.unavailable = บริการบำรุงรักษาข้อมูลสำรองไม่พร้อมใช้งาน

journal.cli.maintenance.backup.usage.offload = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $args }

journal.cli.maintenance.backup.usage.routine = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $args }

journal.cli.maintenance.backup.verify.error = ตรวจสอบข้อมูลสำรอง: ข้อผิดพลาด { $reason_field }{ $reason }

journal.cli.maintenance.backup.verify.error.detail = ตรวจสอบข้อมูลสำรอง: ข้อผิดพลาด { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.verify.ok = ตรวจสอบข้อมูลสำรอง: ok { $field }{ $subset }

journal.cli.maintenance.backup.verify.paused = backup verify: ข้ามการทำงาน เพราะพักการสำรองข้อมูลไว้ จึงไม่ได้ทำงานใด เรียกใช้ `{ $resume }` เพื่อเริ่มอีกครั้ง

journal.cli.maintenance.backup.verify.skipped = ตรวจสอบข้อมูลสำรอง: ข้าม

journal.cli.maintenance.description.backup.erase = ลบสิ่งที่คุณลบถาวรออกจากข้อมูลสำรองด้วย เมื่อคุณเลือกให้ทำเช่นนั้น

journal.cli.maintenance.description.backup.offload = ย้ายสื่อดิบที่ตรวจสอบแล้วออกจากเครื่องหลังสำรองข้อมูล

journal.cli.maintenance.description.backup.prune = ใช้นโยบายการเก็บรักษาข้อมูลสำรองที่เข้ารหัส

journal.cli.maintenance.description.backup.run = สำรองข้อมูลแบบเข้ารหัส

journal.cli.maintenance.description.backup.verify = อ่านข้อมูลสำรองที่เข้ารหัสกลับมาตรวจสอบ

journal.cli.maintenance.description.faces.backfill = รีเฟรชคำแนะนำรูปโปรไฟล์จากการประชุม รวมถึงการประชุมที่ผ่านมา

journal.cli.maintenance.description.health.mark.raw = แสดงรายการสื่อต้นฉบับที่พร้อมนำออก

journal.cli.maintenance.description.health.prune.logs = ลบบันทึกการทำงานเก่า

journal.cli.maintenance.description.retention.owner.voice.originals = ลบไฟล์เสียงต้นฉบับให้เสร็จสำหรับไฟล์ที่บันทึกไว้ล่าสุดซึ่งประมวลผลขณะเปิด "เว้นเสียงของคนอื่น"

journal.cli.maintenance.description.speakers.backfill.labels = ระบุชื่อผู้พูดในเสียงที่ยังไม่มีป้ายกำกับผู้พูดโดยไม่ใช้โมเดล

journal.cli.maintenance.description.speakers.backfill.pool = เติมข้อมูลรายการเสียงจากไฟล์เสียงที่ถอดแล้ว จากนั้นค้นหาเสียงของคุณ

journal.cli.maintenance.description.speakers.candidate.pair.suggestions = ค้นหาคู่เสียงที่อาจมาจากผู้พูดคนเดียวกัน เพื่อแสดงในหน้า "ข้อเสนอแนะ"

journal.cli.maintenance.description.speakers.consolidate.pool = รวมเสียงที่ยังไม่ได้ตั้งชื่อและฟังดูเหมือนมาจากผู้พูดคนเดียวกัน

journal.cli.maintenance.description.speakers.discover.voices = รีเฟรชแคชสำหรับค้นหาเสียงที่พบซ้ำ

journal.cli.maintenance.description.speakers.name.variants = ค้นหารูปแบบชื่ออื่นของผู้พูดสำหรับ "ข้อเสนอแนะ"

journal.cli.maintenance.description.trash.erase = ทำขั้นตอนของถังขยะที่หยุดค้างให้เสร็จ และลบถาวรรายการที่รอครบกำหนดแล้ว

journal.cli.maintenance.face.generation = ไม่ได้รับอนุญาตให้สร้างผลการเติมข้อมูลใบหน้าย้อนหลัง

journal.cli.maintenance.face.log.cache = ไม่ได้บันทึกแคชการสแกนเพื่อเติมข้อมูลใบหน้าย้อนหลัง: { $detail }

journal.cli.maintenance.face.log.deferred = เลื่อนการกู้คืนข้อมูลการมีส่วนร่วมจากใบหน้าออกไป: { $detail }

journal.cli.maintenance.face.log.failed = เติมข้อมูลใบหน้าย้อนหลังไม่สำเร็จ: { $detail }

journal.cli.maintenance.face.priority = ลำดับความสำคัญของประวัติใบหน้าไม่พร้อมใช้งาน: { $error }

journal.cli.maintenance.face.reconciliation = การปรับข้อมูลใบหน้าให้ตรงกัน: { $error }

journal.cli.maintenance.health.config.days = { $field } ต้องเป็นจำนวนเต็มบวก

journal.cli.maintenance.health.config.enabled = { $field } ต้องเป็นค่าบูลีน

journal.cli.maintenance.health.keep = { $routine }: การตั้งค่าการเก็บรักษาของคุณเก็บสื่อต้นฉบับทั้งหมด

journal.cli.maintenance.health.mark.entry = { $indent }{ $id }: { $reason }

journal.cli.maintenance.health.mark.refused = { $routine }: แสดงบางรายการไม่ได้:

journal.cli.maintenance.health.mark.summary = { $routine }: รายการใหม่: { $new }{ $line_break }  รวมทั้งหมดที่มีอยู่: { $total }

journal.cli.maintenance.health.mark.unavailable = { $routine }: สร้างรายการไม่ได้: { $error }

journal.cli.maintenance.health.prune.args.integer = usage: { $command } { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: "{ $value }" ไม่ใช่จำนวนเต็มที่ถูกต้อง

journal.cli.maintenance.health.prune.args.missing = usage: { $command } { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag } ต้องมีค่า 1 ค่า

journal.cli.maintenance.health.prune.args.positive = { $routine }: { $flag } ต้องเป็นจำนวนเต็มบวก

journal.cli.maintenance.health.prune.args.unexpected = usage: { $command } { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $value }

journal.cli.maintenance.health.prune.class = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $indent }{ $class }: ไฟล์ { $files } ไฟล์ ไดเรกทอรีแคช { $dirs } แห่ง { $bytes }
    }
}

journal.cli.maintenance.health.prune.disabled = { $routine }: ปิดใช้งาน

journal.cli.maintenance.health.prune.halted = { $routine }: { $message }

journal.cli.maintenance.health.prune.missing = ไดเรกทอรีของ journal ไม่พร้อมใช้งาน

journal.cli.maintenance.health.prune.preview = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: จะลบไฟล์บันทึกการทำงาน { $files } ไฟล์ ไดเรกทอรีแคช { $dirs } แห่ง { $bytes } { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.queue = ลบบันทึกแล้ว แต่เพิ่มการอัปเดตการค้นหาเข้าคิวไม่ได้: { $error }

journal.cli.maintenance.health.prune.refused = { $routine }: ลบบันทึกบางรายการไม่ได้: { $summary }

journal.cli.maintenance.health.prune.refused.unnamed = { $routine }: ลบบันทึกบางรายการไม่ได้ เครื่องมือเก็บรักษาปฏิเสธโดยไม่ระบุรายการ

journal.cli.maintenance.health.prune.result = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: ลบไฟล์บันทึกการทำงานแล้ว { $files } ไฟล์ ไดเรกทอรีแคช { $dirs } แห่ง { $bytes } { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.unavailable = { $routine }: ลบบันทึกไม่ได้: { $error }

journal.cli.maintenance.health.prune.undateable = { $indent }ข้อผิดพลาด: ระบุวันที่เก็บรักษาของรายการไม่ได้

journal.cli.maintenance.health.prune.unreadable = { $indent }ข้อผิดพลาด: { $detail }

journal.cli.maintenance.health.unavailable = บริการบำรุงรักษาของ journal ไม่พร้อมใช้งาน

journal.cli.maintenance.health.usage = usage: { $command } { $id } { $syntax }{ $line_break }{ $command } { $id }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $args }

journal.cli.maintenance.help.list = usage: { $syntax }

journal.cli.maintenance.help.root = usage: { $syntax }

journal.cli.maintenance.help.run = usage: { $syntax }

journal.cli.maintenance.help.sync = usage: { $syntax }

journal.cli.maintenance.list.empty = ไม่พบงานบำรุงรักษา

journal.cli.maintenance.list.heading.description = คำอธิบาย

journal.cli.maintenance.list.heading.every = ทุก

journal.cli.maintenance.list.heading.id = ID

journal.cli.maintenance.list.heading.runtime = เวลาทำงานสูงสุด

journal.cli.maintenance.list.heading.status = สถานะ

journal.cli.maintenance.list.status.divergent = ไม่ตรงกัน

journal.cli.maintenance.list.status.missing = ไม่พบ

journal.cli.maintenance.list.status.nothere = ไม่เกี่ยวข้อง

journal.cli.maintenance.list.status.synced = ซิงก์แล้ว

journal.cli.maintenance.missing.root = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $argument }

journal.cli.maintenance.missing.run = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $argument }

journal.cli.maintenance.retention.import.owed = เก็บกวาดไฟล์เสียงที่นำเข้าไม่เสร็จ: { $error }

journal.cli.maintenance.retention.owed = เก็บกวาดไฟล์เสียงต้นฉบับของโหมดกรองเฉพาะเสียงไม่เสร็จ: { $error }

journal.cli.maintenance.retention.summary = { $routine }: ลบแล้ว { $deleted } ลบโดยไม่มีรายการบันทึก { $deleted_unrecorded } ไม่มีอยู่แล้ว { $gone } ยังต้องลบ { $owed } เก็บไว้ถาวร { $refused } ยืนยันไม่ได้ { $not_provable } ไม่มีอะไรต้องลบ { $not_owed } ข้ามขณะไม่ว่าง { $skipped } อ่านเหตุการณ์ไม่ได้ { $unknown }

journal.cli.maintenance.retention.usage = usage: { $id } ไม่รับอาร์กิวเมนต์

journal.cli.maintenance.routine.unimplemented = { $count_quantity ->
   *[other] งานบำรุงรักษา { $id } ยังไม่รองรับ ({ $count } อาร์กิวเมนต์ที่ส่งต่อ)
}

journal.cli.maintenance.routine.unknown = ไม่รู้จักงานบำรุงรักษา: { $id } เรียกใช้ `{ $command }` เพื่อดูงานที่ใช้ได้

journal.cli.maintenance.schedule.error = อ่านหรืออัปเดต { $path } ไม่สำเร็จ: { $error }

journal.cli.maintenance.schedule.io = I/O ของกำหนดการล้มเหลว: { $detail }

journal.cli.maintenance.schedule.malformed = รูปแบบการกำหนดกำหนดการที่ { $path } ไม่ถูกต้อง

journal.cli.maintenance.schedule.metadata = ไม่รู้จักคีย์เมทาดาทากำหนดการ: { $keys }

journal.cli.maintenance.schedule.shape = { $path }: การกำหนดกำหนดการต้องเป็นออบเจ็กต์ JSON

journal.cli.maintenance.schedule.state.shape = สถานะกำหนดการที่ { $path } ต้องเป็นออบเจ็กต์ JSON

journal.cli.maintenance.speakers.discovery.helper = ตัวช่วยค้นหาผู้พูดทำงานไม่สำเร็จที่ขั้นตอน { $stage }: { $reason }

journal.cli.maintenance.speakers.discovery.input = ค้นหาผู้พูดไม่สำเร็จ: { $detail }

journal.cli.maintenance.speakers.error.owner.voice.look.failed = ค้นหาเสียงของเจ้าของไม่สำเร็จ: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.consolidation.failed = รวมผู้พูดที่อาจตรงกันไม่สำเร็จ: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.pair.refresh.failed = รีเฟรชคู่ผู้พูดที่อาจตรงกันไม่สำเร็จ: { $error }

journal.cli.maintenance.speakers.error.speaker.label.backfill.failed = เติมป้ายกำกับผู้พูดย้อนหลังไม่สำเร็จ: { $error }

journal.cli.maintenance.speakers.error.speaker.name.variant.refresh.failed = รีเฟรชรูปแบบชื่ออื่นของผู้พูดไม่สำเร็จ: { $error }

journal.cli.maintenance.speakers.not.admitted = การสร้างผลการค้นหาผู้พูดไม่ได้รับอนุญาตเมื่อเริ่มงานบำรุงรักษา

journal.cli.maintenance.speakers.usage.backfill.labels = usage: { $command }

journal.cli.maintenance.speakers.usage.backfill.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.candidate.pair.suggestions = usage: { $command }

journal.cli.maintenance.speakers.usage.consolidate.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.discover.voices = usage: { $command }

journal.cli.maintenance.speakers.usage.name.variants = usage: { $command }

journal.cli.maintenance.sync.added = เพิ่มแล้ว: { $count }: { $ids }

journal.cli.maintenance.sync.added.empty = เพิ่มแล้ว: 0

journal.cli.maintenance.sync.disabled = ปิดใช้งาน: { $count }: { $ids }

journal.cli.maintenance.sync.disabled.empty = ปิดใช้งาน: 0

journal.cli.maintenance.sync.divergent = ไม่ตรงกัน: { $count }: { $ids }

journal.cli.maintenance.sync.divergent.empty = ไม่ตรงกัน: 0

journal.cli.maintenance.sync.removed = นำออกแล้ว: { $count }: { $ids }

journal.cli.maintenance.sync.removed.empty = นำออกแล้ว: 0

journal.cli.maintenance.sync.synced = ซิงก์แล้ว: { $count }: { $ids }

journal.cli.maintenance.sync.synced.empty = ซิงก์แล้ว: 0

journal.cli.maintenance.sync.warning.disabled = คำเตือน: กำหนดการ { $id } ปิดใช้งานอยู่ คงสถานะปิดไว้

journal.cli.maintenance.sync.warning.divergent = คำเตือน: กำหนดการ { $id } ไม่ตรงกัน คงไว้ตามเดิม

journal.cli.maintenance.trash.erased = ถังขยะ: ลบถาวร { $erased } ทำเสร็จ { $finished } รอ { $waiting } ไม่สำเร็จ { $failed }

journal.cli.maintenance.trash.error = ถังขยะ: { $failure }

journal.cli.maintenance.trash.usage = usage: { $id } ไม่รับอาร์กิวเมนต์

journal.cli.maintenance.usage.face = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: อาร์กิวเมนต์สำหรับปรับข้อมูลใบหน้าให้ตรงกันไม่ตรงกับที่รองรับ

journal.cli.maintenance.usage.unknown = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $arguments }

journal.cli.offload.guidance.changed.retry = หยุดการย้ายออกจากเครื่องเพราะ journal ของคุณเปลี่ยนระหว่างทำงาน ยังไม่มีการลบอะไรออกจากเครื่องนี้ เรียกใช้อีกครั้ง

journal.cli.offload.guidance.changed.review = การย้ายออกจากเครื่องหยุดลงเพราะ journal ของคุณเปลี่ยนไประหว่างทำงาน ไม่มีการนำสิ่งใดออกจากคอมพิวเตอร์เครื่องนี้ ให้ขอความช่วยเหลือสำหรับปัญหานี้

journal.cli.offload.guidance.clock = ยืนยันเวลาของการดำเนินการไม่ได้

journal.cli.offload.guidance.journal = ยืนยันโฟลเดอร์ journal ของคุณไม่ได้ การย้ายออกจากเครื่องจึงหยุดลง รันอีกครั้ง หากหยุดอีกครั้ง ให้ขอความช่วยเหลือ

journal.cli.offload.guidance.platform = ย้ายออกจากเครื่องบนแพลตฟอร์มนี้ไม่ได้

journal.cli.offload.guidance.start = การย้ายออกจากเครื่องยังไม่เริ่ม

journal.cli.offload.guidance.tool = ใช้คำสั่ง { $solstone } ที่ติดตั้งไว้พร้อมเครื่องมือสำรองข้อมูลที่มาด้วย

journal.cli.offload.guidance.unfinished = การย้ายออกจากเครื่องหยุดก่อนเสร็จ ระบบจะไม่นำไฟล์ต้นฉบับออกจนกว่าจะตรวจสอบสำเนาในข้อมูลสำรองแล้ว รันอีกครั้ง หากหยุดอีกครั้ง ให้ขอความช่วยเหลือ

journal.cli.offload.stopped.archive.activity.busy = หยุดการย้ายออกจากเครื่อง: กำลังสำรองหรือกู้คืนข้อมูลอยู่แล้ว

journal.cli.offload.stopped.archive.activity.unavailable = หยุดการย้ายออกจากเครื่อง: เตรียมงานสำรองหรือกู้คืนข้อมูลไม่ได้

journal.cli.offload.stopped.archive.cancelled = หยุดการย้ายออกจากเครื่อง: การเก็บถาวรถูกยกเลิก

journal.cli.offload.stopped.archive.clock.changed = หยุดการย้ายออกจากเครื่อง: นาฬิกาที่ใช้เก็บถาวรเดินย้อนกลับ

journal.cli.offload.stopped.archive.configuration.changed = หยุดการย้ายออกจากเครื่อง: การกำหนดค่าการเก็บถาวรเปลี่ยนไป

journal.cli.offload.stopped.archive.configuration.unavailable = หยุดการย้ายออกจากเครื่อง: อ่านการกำหนดค่าการเก็บถาวรไม่ได้

journal.cli.offload.stopped.archive.credentials.expired = หยุดการย้ายออกจากเครื่อง: ข้อมูลยืนยันตัวตนสำหรับการเก็บถาวรหมดอายุ

journal.cli.offload.stopped.archive.deadline.exceeded = หยุดการย้ายออกจากเครื่อง: ถึงกำหนดเวลาสิ้นสุดการเก็บถาวร

journal.cli.offload.stopped.archive.invalid.credential.expiry = หยุดการย้ายออกจากเครื่อง: เวลาหมดอายุของข้อมูลยืนยันตัวตนสำหรับการเก็บถาวรไม่ถูกต้อง

journal.cli.offload.stopped.archive.invalid.selection = หยุดการย้ายออกจากเครื่อง: ต้องเลือกพาธสัมบูรณ์อย่างน้อยหนึ่งพาธเป็นต้นทางสำหรับเก็บถาวร

journal.cli.offload.stopped.archive.journal.identity.changed = หยุดการย้ายออกจากเครื่อง: ยืนยัน journal ของคุณไม่ได้

journal.cli.offload.stopped.archive.not.configured = หยุดการย้ายออกจากเครื่อง: ยังไม่ได้ตั้งค่าการสำรองแบบเก็บถาวร

journal.cli.offload.stopped.archive.repository.identity.changed = หยุดการย้ายออกจากเครื่อง: ข้อมูลสำรองไม่ตรงกันแล้ว

journal.cli.offload.stopped.archive.repository.identity.invalid = หยุดการย้ายออกจากเครื่อง: ระบุข้อมูลสำรองไม่ได้

journal.cli.offload.stopped.archive.snapshot.identity.invalid = หยุดการย้ายออกจากเครื่อง: การเก็บถาวรไม่ได้ส่งคืนตัวระบุสแนปช็อตแบบเต็ม

journal.cli.offload.stopped.archive.source.unavailable = หยุดการย้ายออกจากเครื่อง: ยืนยันไฟล์ที่เตรียมไว้สำหรับเก็บถาวรไม่ได้

journal.cli.offload.stopped.archive.tool.unavailable = หยุดการย้ายออกจากเครื่อง: เครื่องมือเก็บถาวรไม่พร้อมใช้งาน

journal.cli.offload.stopped.archive.unresolved.activity = หยุดการย้ายออกจากเครื่อง: journal ของคุณยังมีงานสำรองหรือกู้คืนข้อมูลที่ค้างอยู่

journal.cli.offload.stopped.creation = หยุดการย้ายออกจากเครื่อง: สร้างข้อเสนอไม่เสร็จ

journal.cli.offload.stopped.inputs.io = หยุดการย้ายออกจากเครื่อง: เปิดหรืออ่านไฟล์ใน journal ของคุณไม่ได้

journal.cli.offload.stopped.inputs.space = หยุดการย้ายออกจากเครื่อง: พื้นที่ว่างบนเครื่องนี้ไม่พอ (ว่าง { $available } ต้องใช้ { $required })

journal.cli.offload.stopped.native.start = หยุดการย้ายออกจากเครื่อง: ระบบไม่ยอมเริ่มเก็บถาวร (สถานะ { $status })

journal.cli.offload.stopped.plan.incomplete = หยุดการย้ายออกจากเครื่อง: เตรียมข้อเสนอไม่เสร็จ

journal.cli.offload.stopped.planning = หยุดการย้ายออกจากเครื่อง: เตรียมข้อเสนอสำหรับการย้ายไม่ได้

journal.cli.offload.stopped.readback = หยุดการย้ายออกจากเครื่อง: อ่านสำเนากลับจากข้อมูลสำรองของคุณไม่สำเร็จ

journal.cli.offload.stopped.readback.credentials.unavailable = หยุดการย้ายออกจากเครื่อง: ไม่มีข้อมูลยืนยันตัวตนสำหรับอ่านไฟล์เก็บถาวร

journal.cli.offload.stopped.readback.incomplete.discovery = หยุดการย้ายออกจากเครื่อง: ไล่ตรวจไฟล์เก็บถาวรไม่ครบทุกโหนด

journal.cli.offload.stopped.readback.invalid.selection = หยุดการย้ายออกจากเครื่อง: ไฟล์เก็บถาวรที่เลือกไม่ถูกต้อง

journal.cli.offload.stopped.readback.native.failure = หยุดการย้ายออกจากเครื่อง: เตรียมไฟล์ที่เก็บถาวรไม่ได้

journal.cli.offload.stopped.readback.not.configured = หยุดการย้ายออกจากเครื่อง: ยังไม่ได้ตั้งค่าการอ่านไฟล์ที่เก็บถาวร

journal.cli.offload.stopped.readback.snapshot.node.unavailable = หยุดการย้ายออกจากเครื่อง: ยืนยันไฟล์ที่เก็บถาวรไม่ได้

journal.cli.offload.stopped.readback.target.root.changed = หยุดการย้ายออกจากเครื่อง: เตรียมไฟล์ใน journal ของคุณไม่ได้

journal.cli.offload.stopped.readback.tool.changed = หยุดการย้ายออกจากเครื่อง: เครื่องมือเก็บถาวรที่ติดตั้งไว้เปลี่ยนไป ลองอีกครั้ง

journal.cli.offload.stopped.readback.tool.failed = หยุดการย้ายออกจากเครื่อง: คำสั่งอ่านไฟล์เก็บถาวรทำงานไม่สำเร็จ

journal.cli.offload.stopped.readback.tool.unavailable = หยุดการย้ายออกจากเครื่อง: เครื่องมือเก็บถาวรที่ติดตั้งไว้ไม่พร้อมใช้งาน

journal.cli.offload.stopped.readback.unsupported = หยุดการย้ายออกจากเครื่อง: อ่านไฟล์ที่เก็บถาวรบนแพลตฟอร์มนี้ไม่ได้

journal.cli.offload.stopped.readback.unsupported.backend = หยุดการย้ายออกจากเครื่อง: ปลายทางสำรองข้อมูลนี้ไม่รองรับการอ่านไฟล์ที่เก็บถาวร

journal.cli.offload.stopped.readback.unsupported.tool.version = หยุดการย้ายออกจากเครื่อง: ไม่รองรับรุ่นของเครื่องมือเก็บถาวรที่ติดตั้งไว้

journal.cli.offload.stopped.record = หยุดการย้ายออกจากเครื่อง: บันทึกรายการข้อมูลการย้ายไม่สำเร็จ

journal.cli.offload.stopped.selection = หยุดการย้ายออกจากเครื่อง: ยืนยันไฟล์ที่บันทึกไว้ซึ่งคุณเลือกไม่ได้

journal.cli.offload.stopped.temporary.copy = หยุดการย้ายออกจากเครื่อง: สร้างสำเนาชั่วคราวไม่สำเร็จ

journal.cli.offload.stopped.unfinished.work = หยุดการย้ายออกจากเครื่อง: journal ของคุณยังมีงานค้างอยู่

journal.cli.reprocess.empty.range = ไม่มีข้อมูลตั้งแต่วันที่ { $day } ถึง { $through }

journal.cli.reprocess.facet.classification = { $path }: การจัดประเภท facet ไม่ถูกต้อง

journal.cli.reprocess.facet.utf8 = facet ไม่อยู่ในรูปแบบ { $encoding }

journal.cli.reprocess.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $line_break }ส่งวันที่ผ่านมาใน journal เพื่อประมวลผลอีกครั้ง{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $day_column }วันที่ผ่านมาในรูปแบบ { $date_format }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_9 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $indent_2 }{ $through_option }{ $gap_2 }วันสุดท้ายของช่วงในรูปแบบ { $date_format } (รวมวันนั้นด้วย){ $line_break }{ $syntax_continuation_13 }{ $line_break }{ $indent_2 }{ $unit_option }{ $gap_8 }ขอให้ลองทำขั้นตอนประมวลผลรายวันที่ล้มเหลวอีกครั้งหนึ่งขั้นตอน{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_6 }facet ของงานนั้น ต้องระบุเมื่อมี facet{ $line_break }{ $indent_2 }{ $from_scratch_option }{ $gap_5 }บังคับประมวลผลรายวันใหม่ทั้งหมด โดยเก็บเครื่องหมายไว้ (ไม่{ $line_break }                     ทำเครื่องหมายว่าวันนั้นมีข้อมูลใหม่){ $line_break }{ $indent_2 }{ $mark_updated_option }{ $gap_5 }ทำเครื่องหมายว่าวันนั้นมีข้อมูลดิบใหม่เพื่อให้ระบบนำกลับเข้าคิว{ $line_break }                     ประมวลผลรายวัน แล้วกระตุ้นให้ระบบระบายคิว{ $line_break }{ $indent_2 }{ $owed_option }{ $gap_13 }แสดงผลลัพธ์รายวันที่ยังค้างในวันหรือช่วงที่ระบุพร้อมสาเหตุ{ $line_break }                     โดยไม่ส่งงานใด ๆ{ $line_break }{ $indent_2 }{ $json_option }{ $gap_13 }เมื่อใช้กับ { $owed_flag } ให้รายงานสถานะและจำนวนของแต่ละวัน:{ $line_break }                     เครื่องหมาย ขอบเขตข้อมูล จำนวนผลลัพธ์รายวันที่มี และ{ $line_break }                     จำนวนที่ยังค้างแยกตามสาเหตุ{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_6 }แสดงผลแบบละเอียด{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_8 }เปิดบันทึกดีบัก

journal.cli.reprocess.input.day = วันที่ไม่ถูกต้อง: { $day }

journal.cli.reprocess.intent.busy = ตัวดำเนินการอื่นรับผิดชอบวันที่ขออยู่

journal.cli.reprocess.intent.invalid.day = วันที่ทำงานไม่ถูกต้อง

journal.cli.reprocess.intent.uncertain = ยืนยันการเผยแพร่คำขอทำงานไม่ได้: { $outcome }

journal.cli.reprocess.intent.unrecognized = ไม่รู้จักคำขอทำงาน

journal.cli.reprocess.native.arguments = { $binary } { $verb } แบบเนทีฟทำงานไม่สำเร็จ: อาร์กิวเมนต์ไม่ใช่ { $encoding } ที่ถูกต้อง

journal.cli.reprocess.no.data = ไม่มีข้อมูลของวันที่ { $day }

journal.cli.reprocess.no.engine = ยังไม่ได้เลือกโมเดล เลือกโมเดลในหน้าการคิดแล้วลองอีกครั้ง

journal.cli.reprocess.owed.internal = { $flag } แสดงรายงานเท่านั้น ให้ใช้ { $function }

journal.cli.reprocess.owed.only = { $owed_flag } แสดงรายงานเท่านั้น ยังไม่ได้ส่งงาน

journal.cli.reprocess.owed.summary = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] ผลลัพธ์ที่ค้าง { $owed } รายการในวันที่ผ่านมาจำนวน { $days } วัน; วันที่อ่านไม่ได้ { $unreadable } วัน
        }
    }
    }

journal.cli.reprocess.owed.summary.causes = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] ผลลัพธ์ที่ค้าง { $owed } รายการในวันที่ผ่านมาจำนวน { $days } วัน: { $summary }; วันที่อ่านไม่ได้ { $unreadable } วัน
        }
    }
    }

journal.cli.reprocess.past.only = reprocess ใช้กับวันที่ผ่านมาเท่านั้น (ประมวลผลวันนี้หรือวันในอนาคตอีกครั้งไม่ได้)

journal.cli.reprocess.path.utf8 = พาธต้นทางไม่อยู่ในรูปแบบ { $encoding }

journal.cli.reprocess.range.plan = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] แผนประมวลผลใหม่ทั้งหมด:{ $break }จะเพิ่มวันที่มีข้อมูล { $days } วัน ({ $segments } ช่วง) เข้าคิว ดูความคืบหน้าได้จาก { $top } หรือ { $health } คำขอยังคงอยู่เมื่อเริ่มตัวควบคุมบริการใหม่ วันที่ประมวลผลใหม่ทั้งหมดไม่เสร็จจะดำเนินการต่อแบบปกติ{ $break }อาจใช้เวลาหลายชั่วโมง งานของวันนี้จะได้ทำก่อนระหว่างงานแต่ละรายการ{ $break }เรียกคำสั่งอีกครั้งพร้อม { $yes } เพื่อดำเนินการ
    }
}

journal.cli.reprocess.range.saved = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] บันทึกคำขอประมวลผลใหม่ทั้งหมดสำหรับ { $days } วัน ({ $segments } ช่วง) แล้ว{ $break }ดูความคืบหน้าได้ในสถานะ งานของวันนี้จะได้ทำก่อน
    }
}

journal.cli.reprocess.record.invalid = รูปแบบรายการข้อมูลงานรายวันไม่ถูกต้อง: ตัวระบุงานรายวันไม่ถูกต้อง

journal.cli.reprocess.record.io = ข้อผิดพลาด I/O: { $cause }

journal.cli.reprocess.record.mismatch = รูปแบบรายการข้อมูลงานรายวันไม่ถูกต้อง: ตัวระบุในรายการที่ { $path } ไม่ตรงกัน ต้องเป็น { $expected } แต่พบ { $found }

journal.cli.reprocess.retry.accepted = ยอมรับผลลัพธ์รายวันนี้แล้ว

journal.cli.reprocess.retry.disabled = talent รายวันไม่เปิดใช้งานแล้ว

journal.cli.reprocess.retry.invalid.day = วันที่ที่จะลองอีกครั้งไม่ถูกต้อง

journal.cli.reprocess.retry.invalid.unit = งานที่จะลองอีกครั้งไม่ถูกต้อง

journal.cli.reprocess.retry.missing = ไม่พบงานรายวัน

journal.cli.reprocess.retry.missing.evidence = ไม่พบหลักฐานที่เก็บไว้

journal.cli.reprocess.retry.no.longer.held = งานนี้ไม่ได้พักไว้อีกต่อไป

journal.cli.reprocess.retry.not.daily = งานนี้ไม่ใช่งานรายวัน

journal.cli.reprocess.retry.state = ลองประมวลผลงานรายวันนี้อีกครั้งไม่ได้จนกว่าจะแก้ไขสถานะปัจจุบัน

journal.cli.reprocess.schedule.lookback = ช่วงย้อนหลังของกำหนดการรายวันอยู่นอกช่วง { $range }

journal.cli.reprocess.schema.missing = ไม่พบพาธของพรอมต์สคีมา

journal.cli.reprocess.schema.name = สคีมาต้องเป็นชื่อไฟล์

journal.cli.reprocess.shape.invalid = โครงสร้างของ { $path } ไม่ถูกต้อง

journal.cli.reprocess.shape.object = ไฟล์ประกอบโครงสร้างไม่ใช่ออบเจ็กต์

journal.cli.reprocess.shape.written = โครงสร้างต้นทางที่เขียนไว้ไม่ถูกต้อง: { $path }

journal.cli.reprocess.source.json.object = { $path } ไม่ใช่ออบเจ็กต์ { $encoding }

journal.cli.reprocess.source.line.error = { $path } บรรทัดที่ { $line }: { $error }

journal.cli.reprocess.source.line.object = { $path } บรรทัดที่ { $line } ไม่ใช่ออบเจ็กต์

journal.cli.reprocess.source.symlink = ต้นทางของข้อมูลรายวันเป็นลิงก์สัญลักษณ์: { $path }

journal.cli.reprocess.source.utf8 = พาธต้นทางรายวันไม่อยู่ในรูปแบบ { $encoding }

journal.cli.reprocess.submitted.from.scratch = ส่งคำขอ reprocess (from-scratch) สำหรับวันที่ { $day } แล้ว

journal.cli.reprocess.submitted.mark.updated = ส่งคำขอ reprocess (mark-updated) สำหรับวันที่ { $day } แล้ว

journal.cli.reprocess.submitted.process.now = ส่งคำขอ reprocess (process-now) สำหรับวันที่ { $day } แล้ว

journal.cli.reprocess.talent.overrides = อ่านค่าที่ใช้แทนค่าเดิมของ talent จาก { $path } ไม่สำเร็จ

journal.cli.reprocess.template.utf8 = ชื่อเทมเพลตไม่อยู่ในรูปแบบ { $encoding }

journal.cli.reprocess.through.order = { $through_flag } ต้องเป็นวันเริ่มต้นหรือหลังจากนั้น

journal.cli.reprocess.through.required = { $through_flag } ต้องใช้ร่วมกับ { $from_scratch_flag }

journal.cli.reprocess.unit.failed = ประมวลผลงานอีกครั้งไม่สำเร็จ: { $error }

journal.cli.reprocess.unit.saved = บันทึกคำขอให้ลอง { $unit } อีกครั้งสำหรับวันที่ { $day } แล้ว

journal.cli.reprocess.unreadable = { $day }  (อ่านไม่ได้: { $error })

journal.cli.reprocess.usage.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: ข้อผิดพลาด: ใช้อาร์กิวเมนต์ { $option } ร่วมกับ { $previous } ไม่ได้

journal.cli.reprocess.usage.missing.day = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $positional }

journal.cli.reprocess.usage.missing.value = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $option } ต้องมีค่า 1 ค่า

journal.cli.reprocess.usage.requires = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $option } ต้องใช้ร่วมกับ { $required }

journal.cli.reprocess.usage.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $arguments }

journal.cli.reprocess.waiting = บันทึกคำขอแล้ว เริ่มบริการเบื้องหลังด้วย { $start_command } เพื่อประมวลผล

journal.cli.retention.proposal.eligible = ผลตรวจตามนโยบาย: Eligible { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.proposal.forever = ผลตรวจตามนโยบาย: KeptForever

journal.cli.retention.proposal.no.anchor = ผลตรวจตามนโยบาย: AnchorMissing { $open_brace } anchor: { $anchor } { $close_brace }

journal.cli.retention.proposal.unrecorded = ลบไม่สำเร็จก่อนบันทึกข้อเสนอการลบ

journal.cli.retention.proposal.young = ผลตรวจตามนโยบาย: TooYoung { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.recovery.activity.binding = ตรวจสอบ journal ของคุณไม่ได้ การลบครั้งนี้จึงหยุดลง

journal.cli.retention.recovery.activity.busy = journal ของคุณกำลังทำงานอื่นอยู่

journal.cli.retention.recovery.activity.hold = ต้องตรวจสอบการทำงานอื่นของ journal ก่อนจึงจะลบต่อได้

journal.cli.retention.recovery.activity.reserved = ตำแหน่งนี้สงวนไว้สำหรับการทำงานของ journal จึงลบไม่ได้

journal.cli.retention.recovery.path.directory = พบโฟลเดอร์ในตำแหน่งที่ควรเป็นไฟล์บันทึก

journal.cli.retention.recovery.path.invalid = ตำแหน่งนี้ไม่ได้ระบุไฟล์ใน journal ของคุณ

journal.cli.retention.recovery.path.outside = รายการนี้อยู่นอก journal ของคุณ จึงไม่ได้เปลี่ยนแปลง

journal.cli.retention.recovery.path.permission = อ่านหรือลบไฟล์ไม่ได้ โดยทั่วไปเกิดจากปัญหาด้านสิทธิ์

journal.cli.retention.recovery.path.unavailable = ลบไฟล์ไม่ได้ journal คงเดิม

journal.cli.retention.recovery.record.prepare = เตรียมรายการข้อมูลสำหรับการลบครั้งนี้ไม่ได้

journal.cli.retention.recovery.record.write = เขียนรายการข้อมูลสำหรับการลบครั้งนี้ไม่ได้

journal.cli.retention.recovery.segment.busy = อีกกระบวนการกำลังทำงานกับช่วงนี้

journal.cli.retention.recovery.segment.gone = ลบช่วงนี้ไปแล้ว

journal.cli.retention.recovery.segment.live.occupied = มีการเขียนข้อมูลใหม่ในตำแหน่งเดิมของช่วงนี้ ระบบจึงแยกช่วงนี้ไว้โดยไม่เขียนทับ

journal.cli.retention.recovery.segment.missing = ไม่มีช่วงนี้ใน journal ของคุณ

journal.cli.retention.recovery.segment.staged = กำลังลบช่วงนี้และแยกไว้ชั่วคราว ช่วงนี้จะไม่แสดงรวมกับช่วงอื่นจนกว่าจะลบเสร็จ

journal.cli.retention.recovery.segment.unconfirmed = ยืนยันไม่ได้ว่ารายการนี้หายไปแล้ว จึงยังไม่รายงานว่าลบแล้ว

journal.cli.retention.recovery.segment.unfinished = การลบช่วงนี้ครั้งก่อนยังไม่เสร็จ ต้องตรวจสอบก่อนลองอีกครั้ง

journal.cli.retention.removal.uncertain = ลบไม่สำเร็จหรือยืนยันการลบไม่ได้ ต้องกู้คืน

journal.cli.schedule.cell.disabled = ปิดใช้งาน

journal.cli.schedule.cell.invalid = ไม่ถูกต้อง

journal.cli.schedule.cell.midnight = เที่ยงคืน

journal.cli.schedule.cell.never = ไม่เคยทำงาน

journal.cli.schedule.cell.now = ตอนนี้

journal.cli.schedule.config = การกำหนดค่า: { $path }

journal.cli.schedule.empty = ยังไม่ได้กำหนดกำหนดการ{ $line_break }{ $line_break }เพิ่มกำหนดการใน: { $path }

journal.cli.schedule.error.cmd.invalid = กำหนดการ "{ $name }" มี cmd ที่ไม่ถูกต้อง

journal.cli.schedule.error.config.malformed = รูปแบบการกำหนดกำหนดการที่ { $path } ไม่ถูกต้อง

journal.cli.schedule.error.config.not.object = การกำหนดกำหนดการที่ { $path } ต้องเป็นออบเจ็กต์ JSON

journal.cli.schedule.error.config.unreadable = อ่านการกำหนดกำหนดการที่ { $path } ไม่ได้

journal.cli.schedule.error.entry.invalid = กำหนดการ "{ $name }" ไม่ใช่รายการที่ถูกต้อง

journal.cli.schedule.error.state.malformed = รูปแบบสถานะตัวจัดกำหนดการที่ { $path } ไม่ถูกต้อง

journal.cli.schedule.error.state.not.object = สถานะตัวจัดกำหนดการที่ { $path } ต้องเป็นออบเจ็กต์ JSON

journal.cli.schedule.error.state.unreadable = อ่านสถานะตัวจัดกำหนดการที่ { $path } ไม่ได้

journal.cli.schedule.header.cmd = คำสั่ง

journal.cli.schedule.header.every = ทุก

journal.cli.schedule.header.last.run = รอบล่าสุด

journal.cli.schedule.header.name = ชื่อ

journal.cli.schedule.header.next.due = กำหนดครั้งถัดไป

journal.cli.schedule.tag.disabled = [ปิดใช้งาน]

journal.cli.schedule.weekly.friday = วันศุกร์ { $time }

journal.cli.schedule.weekly.monday = วันจันทร์ { $time }

journal.cli.schedule.weekly.saturday = วันเสาร์ { $time }

journal.cli.schedule.weekly.sunday = วันอาทิตย์ { $time }

journal.cli.schedule.weekly.thursday = วันพฤหัสบดี { $time }

journal.cli.schedule.weekly.tuesday = วันอังคาร { $time }

journal.cli.schedule.weekly.wednesday = วันพุธ { $time }

journal.cli.segment.argument.missing = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $input }

journal.cli.segment.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $arguments }

journal.cli.segment.check.backward = การเชื่อมโยงย้อนหลัง

journal.cli.segment.check.chain.no.day = ตั้งค่า { $prev_segment_key } โดยไม่มี { $prev_day_key }

journal.cli.segment.check.chain.no.successor = ไม่พบช่วงถัดไป และช่วงนี้ไม่ใช่ช่วงสุดท้ายของสตรีมข้อมูล

journal.cli.segment.check.chain.previous = พบช่วงก่อนหน้า

journal.cli.segment.check.chain.start = ไม่มีช่วงก่อนหน้า

journal.cli.segment.check.chain.tail = ช่วงสุดท้ายของสตรีมข้อมูล

journal.cli.segment.check.content.empty = ไม่มี { $audio_file }, { $screen_file } หรือ { $browser_files }

journal.cli.segment.check.content.present = พบไฟล์เนื้อหา

journal.cli.segment.check.directory.absent = ไม่พบไดเรกทอรีของช่วง

journal.cli.segment.check.directory.exists = พบไดเรกทอรี

journal.cli.segment.check.directory.missing = ไม่พบไดเรกทอรี

journal.cli.segment.check.forward = การเชื่อมโยงไปข้างหน้า

journal.cli.segment.check.index = การมีอยู่ของดัชนี

journal.cli.segment.check.index.absent = ดัชนีของ journal ใช้งานไม่ได้

journal.cli.segment.check.index.error = ข้อผิดพลาดในดัชนีของ journal: { $error } (เรียกใช้: { $index_command })

journal.cli.segment.check.index.missing = ยังไม่ได้จัดทำดัชนีให้ช่วงนี้

journal.cli.segment.check.index.present = จัดทำดัชนีให้ช่วงนี้แล้ว

journal.cli.segment.check.marker.exists = พบ { $stream_file }

journal.cli.segment.check.marker.invalid = { $stream_file } ไม่ใช่ { $json_format } ที่ถูกต้อง

journal.cli.segment.check.marker.missing = ไม่พบ { $stream_file }

journal.cli.segment.check.marker.no.stream = { $stream_file } ไม่มีฟิลด์ stream

journal.cli.segment.check.marker.valid = { $stream_file } ถูกต้อง

journal.cli.segment.check.next = ช่วงถัดไป { $path }

journal.cli.segment.check.previous.missing = ไม่พบช่วงก่อนหน้า { $path }

journal.cli.segment.day.empty = ไม่พบช่วงของวันที่ { $day }

journal.cli.segment.guard.activity = ต้องตรวจสอบการทำงานอื่นของ journal ก่อนจึงจะเปลี่ยนแปลงต่อได้

journal.cli.segment.guard.binding = ตรวจสอบ journal ไม่ได้ จึงพักการเปลี่ยนแปลงนี้ไว้

journal.cli.segment.guard.reserved = ตำแหน่งนี้สงวนไว้สำหรับการทำงานของ journal จึงเปลี่ยนแปลงไม่ได้

journal.cli.segment.help.inspect = usage: { $syntax }{ $break }{ $break }อาร์กิวเมนต์ตามตำแหน่ง:{ $break }{ $option_3 }พาธของช่วง: { $example_path } (เช่น{ $break }{ $syntax_line_4 }{ $break }{ $break }ตัวเลือก:{ $break }{ $option_7 }แสดงวิธีใช้นี้แล้วออก{ $break }{ $option_8 }แสดงผลเป็น { $json_format }

journal.cli.segment.help.list = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $break }อาร์กิวเมนต์ตามตำแหน่ง:{ $break }{ $option_5 }วันที่ในรูปแบบ { $day_format }{ $break }{ $break }ตัวเลือก:{ $break }{ $option_8 }แสดงวิธีใช้นี้แล้วออก{ $break }{ $option_9 }กรองให้เหลือเฉพาะสตรีมข้อมูลที่ระบุ{ $break }{ $option_10 }แสดงผลเป็น { $json_format }

journal.cli.segment.help.move = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $syntax_line_3 }{ $break }{ $break }อาร์กิวเมนต์ตามตำแหน่ง:{ $break }{ $option_6 }พาธของช่วง: { $example_path } (เช่น{ $break }{ $syntax_line_7 }{ $break }{ $break }ตัวเลือก:{ $break }{ $option_10 }แสดงวิธีใช้นี้แล้วออก{ $break }{ $option_11 }วันที่ปลายทาง ({ $day_format }){ $break }{ $option_12 }เวลาใหม่ ({ $time_format }) โดยคงระยะเวลาเดิม{ $break }{ $option_13 }แสดงแผนโดยไม่เปลี่ยนแปลงข้อมูล{ $break }{ $option_14 }แสดงความคืบหน้าโดยละเอียด

journal.cli.segment.help.top = usage: { $syntax }{ $break }{ $break }ตรวจสอบและจัดการช่วงใน journal{ $break }{ $break }อาร์กิวเมนต์ตามตำแหน่ง:{ $break }{ $syntax_line_5 }{ $break }{ $option_6 }แสดงรายการช่วงของวันที่ระบุ{ $break }{ $option_7 }แสดงเมทาดาทาช่วง{ $break }{ $option_8 }ตรวจสอบความสมบูรณ์ของช่วง{ $break }{ $option_9 }ย้ายช่วงไปยังวันหรือเวลาอื่น{ $break }{ $break }ตัวเลือก:{ $break }{ $option_12 }แสดงวิธีใช้นี้แล้วออก{ $break }{ $option_13 }แสดงผลแบบละเอียด{ $break }{ $option_14 }เปิดบันทึกดีบัก

journal.cli.segment.help.verify = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $break }อาร์กิวเมนต์ตามตำแหน่ง:{ $break }{ $option_4 }พาธของช่วง: { $example_path }{ $break }{ $break }ตัวเลือก:{ $break }{ $option_7 }แสดงวิธีใช้นี้แล้วออก{ $break }{ $option_8 }ตรวจสอบทุกช่วงของวันที่ระบุ{ $break }{ $option_9 }แสดงผลเป็น { $json_format }

journal.cli.segment.identity.default = แสดงรายการช่วงไม่ได้: ใช้ชื่อไดเรกทอรีสตรีม "{ $default_stream }" เป็นตัวระบุรายการข้อมูลไม่ได้: { $path }

journal.cli.segment.identity.duplicate = แสดงรายการช่วงไม่ได้: หลายช่วงใช้คีย์ { $key } ร่วมกันในสตรีมข้อมูล { $stream }

journal.cli.segment.identity.encoding = แสดงรายการช่วงไม่ได้: พาธของช่วงอยู่ในรูปแบบ { $encoding } ไม่ได้: { $path }

journal.cli.segment.identity.refused = แสดงรายการช่วงไม่ได้: { $detail }

journal.cli.segment.inspect.chain = การเชื่อมโยง:

journal.cli.segment.inspect.events = { $quantity ->
   *[other] เหตุการณ์: { $entries } รายการ
}

journal.cli.segment.inspect.events.tracts = { $quantity ->
   *[other] เหตุการณ์: { $entries } รายการ ({ $tracts })
}

journal.cli.segment.inspect.files = ไฟล์ ({ $count }):

journal.cli.segment.inspect.index.error = ดัชนี: ข้อผิดพลาด ({ $error }) - เรียกใช้: { $index_command }

journal.cli.segment.inspect.index.missing = ดัชนี: ยังไม่ได้จัดทำดัชนี

journal.cli.segment.inspect.index.unavailable = ดัชนี: ใช้งานไม่ได้

journal.cli.segment.inspect.indexed = { $quantity ->
   *[other] ดัชนี: จัดทำแล้ว ({ $chunks } ส่วน)
}

journal.cli.segment.inspect.next = ถัดไป: { $next }

journal.cli.segment.inspect.next.none = ถัดไป: (ไม่มี)

journal.cli.segment.inspect.next.tail = ถัดไป: (สุดท้าย)

journal.cli.segment.inspect.path = ช่วง: { $path }

journal.cli.segment.inspect.prev = ก่อนหน้า: { $previous }

journal.cli.segment.inspect.prev.missing = ก่อนหน้า: { $path } [ไม่พบ]

journal.cli.segment.inspect.prev.none = ก่อนหน้า: (ไม่มี)

journal.cli.segment.inspect.size = ขนาด: { $size }

journal.cli.segment.inspect.stream = สตรีมข้อมูล:  { $stream }

journal.cli.segment.inspect.stream.seq = สตรีมข้อมูล:  { $stream } (ลำดับ { $sequence })

journal.cli.segment.inspect.talents = talent ({ $count }):

journal.cli.segment.inspect.time = เวลา:    { $range } ({ $seconds } วินาที)

journal.cli.segment.list.heading.dur = ระยะเวลา

journal.cli.segment.list.heading.files = ไฟล์

journal.cli.segment.list.heading.segment = ช่วง

journal.cli.segment.list.heading.size = ขนาด

journal.cli.segment.list.heading.stream = สตรีมข้อมูล

journal.cli.segment.list.heading.talents = talent

journal.cli.segment.list.heading.time = เวลา

journal.cli.segment.missing = ไม่พบช่วง: { $path }

journal.cli.segment.move.day.format = รูปแบบ { $to_day_flag } ไม่ถูกต้อง: { $to_day } (ต้องเป็น { $date_format })

journal.cli.segment.move.directory.created = สร้างไดเรกทอรีแล้ว: { $path }

journal.cli.segment.move.directory.exists = มี { $destination } อยู่ที่ปลายทางแล้ว ไม่มีการเปลี่ยนแปลง

journal.cli.segment.move.directory.failed = ขั้นที่ 1 ย้ายไดเรกทอรีไม่สำเร็จ: { $error } ยังคงใช้ต้นทางและดัชนีเป็นข้อมูลอ้างอิง

journal.cli.segment.move.directory.moved = ย้ายไดเรกทอรีแล้ว: { $source } -> { $destination }

journal.cli.segment.move.dry = [จำลองการทำงาน] ไม่มีการเปลี่ยนแปลง

journal.cli.segment.move.events.none = ไม่มี { $event_file } ให้เขียนใหม่

journal.cli.segment.move.events.rewritten = { $quantity ->
   *[other] เขียน { $event_file } ใหม่ { $count } บรรทัด (day: { $source_day }->{ $destination_day }, segment: { $source }->{ $destination })
}

journal.cli.segment.move.exists = มีช่วง { $segment } อยู่ใน { $day }/{ $stream } แล้ว ใช้ { $to_time_flag } เพื่อระบุเวลาอื่น

journal.cli.segment.move.fail.ambiguous = { $quantity ->
   *[other] ขั้นที่ 3 การแก้ไขช่วงถัดไปไม่สอดคล้องกันหลังย้าย: การเชื่อมโยงไม่ชัดเจน ยังไม่ได้แก้ไข { $count } ช่วง
}

journal.cli.segment.move.fail.events = ขั้นที่ 2 การเขียนเหตุการณ์ใหม่ไม่สอดคล้องกันหลังย้าย: { $detail }

journal.cli.segment.move.fail.health.marker = ขั้นที่ 6 การอัปเดตเครื่องหมายสถานะระบบไม่สอดคล้องกันหลังย้าย: { $detail }

journal.cli.segment.move.fail.search = ขั้นที่ 5 การอัปเดตการค้นหาไม่สอดคล้องกันหลังย้าย: เพิ่มการอัปเดตการค้นหาเข้าคิวไม่ได้: { $error }

journal.cli.segment.move.fail.successor = ขั้นที่ 3 การแก้ไขช่วงถัดไปไม่สอดคล้องกันหลังย้าย: { $detail }

journal.cli.segment.move.fail.tail.locked = ขั้นที่ 4 การซ่อมส่วนท้ายของสตรีมข้อมูลไม่สอดคล้องกันหลังย้าย: ล็อกรายการข้อมูลของสตรีมไม่ได้

journal.cli.segment.move.fail.tail.malformed = ขั้นที่ 4 การซ่อมส่วนท้ายของสตรีมข้อมูลไม่สอดคล้องกันหลังย้าย: รูปแบบรายการข้อมูลของสตรีมไม่ถูกต้อง

journal.cli.segment.move.fail.tail.no.record = ขั้นที่ 4 การซ่อมส่วนท้ายของสตรีมข้อมูลไม่สอดคล้องกันหลังย้าย: ไม่มีรายการข้อมูลของสตรีม จึงไม่ได้เขียนข้อมูลระบุตัวตนใหม่

journal.cli.segment.move.fail.tail.write = ขั้นที่ 4 การซ่อมส่วนท้ายของสตรีมข้อมูลไม่สอดคล้องกันหลังย้าย: เผยแพร่แบบอะตอมมิกไม่สำเร็จ

journal.cli.segment.move.markers.touched = อัปเดตเครื่องหมายสถานะระบบแล้ว: { $days }

journal.cli.segment.move.no.duration = คีย์ช่วงต้นทางไม่มีระยะเวลา

journal.cli.segment.move.no.marker = ไม่มี { $stream_file } ในช่วงต้นทาง

journal.cli.segment.move.no.slot = ไม่มีตำแหน่งว่างสำหรับช่วงใกล้ { $destination_segment } ในวันที่ { $to_day }

journal.cli.segment.move.plan = ย้าย: { $source } -> { $destination }

journal.cli.segment.move.plan.ambiguous = { $quantity ->
   *[other] ช่วงถัดไปที่จะแก้ไข: (ไม่ชัดเจน มี { $count } ช่วง)
}

journal.cli.segment.move.plan.events = บรรทัดใน { $event_file }: { $count }

journal.cli.segment.move.plan.index = ส่วนของดัชนี: { $chunks }

journal.cli.segment.move.plan.index.error = อ่านดัชนีไม่สำเร็จ: { $error } (จะลองลบและจัดทำดัชนีใหม่ เรียกใช้: { $index_command })

journal.cli.segment.move.plan.markers = เครื่องหมายสถานะระบบ: { $source_day }, { $destination_day }

journal.cli.segment.move.plan.successor = ช่วงถัดไปที่จะแก้ไข: { $path }

journal.cli.segment.move.plan.tail = ช่วงถัดไปที่จะแก้ไข: (ไม่มี เป็นช่วงสุดท้ายของสตรีมข้อมูล)

journal.cli.segment.move.running = กำลังย้าย...

journal.cli.segment.move.same = ต้นทางและปลายทางตรงกัน

journal.cli.segment.move.search.queued = เพิ่มการอัปเดตการค้นหาเข้าคิวแล้ว

journal.cli.segment.move.stream.mismatch = สตรีมข้อมูลไม่ตรงกัน: พาธระบุ "{ $path_stream }" แต่ { $stream_file } ระบุ "{ $marker_stream }"

journal.cli.segment.move.stream.rebuilt = สร้างสถานะสตรีมข้อมูลขึ้นใหม่แล้ว: { $stream }

journal.cli.segment.move.successor.none = ไม่มีช่วงถัดไปให้แก้ไข (เป็นช่วงสุดท้ายของสตรีมข้อมูล)

journal.cli.segment.move.successor.patched = แก้ไขช่วงถัดไปแล้ว: { $path }

journal.cli.segment.move.talents = { $command } จะเรียกใช้ talent รายวันอีกครั้งสำหรับวันที่มีการอัปเดต

journal.cli.segment.move.time.format = รูปแบบ { $to_time_flag } ไม่ถูกต้อง: { $time } (ต้องเป็น { $time_format })

journal.cli.segment.path.syntax = พาธของช่วงต้องอยู่ในรูปแบบ { $path_form } (เช่น { $example })

journal.cli.segment.relocation.deleted = เจ้าของลบช่วงนี้แล้ว

journal.cli.segment.relocation.location = ตำแหน่งของช่วงไม่ตรงกับแผนการย้าย

journal.cli.segment.relocation.marker = อ่านเครื่องหมายไม่ได้

journal.cli.segment.status.pass = ผ่าน

journal.cli.segment.verify.day.result = { $quantity ->
   *[other] สรุป: ผ่านการตรวจ { $passed }/{ $total } รายการ
}

journal.cli.segment.verify.input = { $verb } ต้องระบุพาธของช่วงหรือ { $day_flag }

journal.cli.segment.verify.result = { $quantity ->
   *[other] ผ่านการตรวจ { $passed }/{ $total } รายการ
}

journal.cli.share.activities = อ่านกิจกรรมของ { $facet } สำหรับวันที่ { $day } ไม่ได้: { $detail }

journal.cli.share.activity.missing = ไม่มีกิจกรรม "{ $activity }" ใน { $facet } วันที่ { $day }

journal.cli.share.activity.unmatched = กิจกรรม "{ $activity }" ไม่ตรงกับ { $person }

journal.cli.share.facets = แสดงรายการ facet ไม่ได้: { $detail }

journal.cli.share.failure = { $command }: { $detail }

journal.cli.share.help.match = usage: { $syntax }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }ID เอนทิตี หรือชื่อหรือนามแฝงที่ระบุคนได้เพียงคนเดียว{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }วันที่จะอ่าน{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }เฉพาะ facet นี้ (ค่าเริ่มต้น: ทุก facet)

journal.cli.share.help.package = usage: { $syntax }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }ID เอนทิตี หรือชื่อหรือนามแฝงที่ระบุคนได้เพียงคนเดียว{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }วันที่ของกิจกรรม{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }facet ของกิจกรรม{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_5 }ID กิจกรรม

journal.cli.share.help.root = usage: { $syntax }{ $line_break }{ $line_break }ค้นหากิจกรรมที่ทำร่วมกับบุคคลที่เชื่อมโยงไว้ และดูตัวอย่างสิ่งที่จะแชร์{ $line_break }คำสั่งย่อยทั้งสองอ่านข้อมูลจาก journal เท่านั้น{ $line_break }{ $line_break }คำสั่ง:{ $line_break }{ $match_command }แสดงกิจกรรมของวันที่ตรงกับบุคคลนั้น เป็น { $json } กิจกรรมละหนึ่งบรรทัด{ $line_break }{ $package_command }แสดงชุดสรุปที่จำกัดขอบเขตสำหรับกิจกรรมที่ตรงกันหนึ่งรายการ

journal.cli.share.parse.argument = { $command }: ข้อผิดพลาด: { $argument } เป็นอาร์กิวเมนต์ที่ไม่รู้จัก

journal.cli.share.parse.duplicate = { $command }: ข้อผิดพลาด: ระบุ { $flag } มากกว่าหนึ่งครั้ง

journal.cli.share.parse.encoding = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ต้องเป็น { $encoding } ที่ถูกต้อง

journal.cli.share.parse.missing = { $command }: ข้อผิดพลาด: ต้องระบุคำสั่งย่อย

journal.cli.share.parse.required = { $command }: ข้อผิดพลาด: ต้องระบุ { $option }

journal.cli.share.parse.unknown = { $command }: ข้อผิดพลาด: ไม่รู้จักคำสั่งย่อย "{ $argument }"

journal.cli.share.parse.value = { $command }: ข้อผิดพลาด: { $flag } ต้องมีค่า

journal.cli.share.provider.activity.unavailable = สรุปกิจกรรมไม่พร้อมใช้งาน: { $detail }

journal.cli.share.provider.child.cleanup = { $primary } (การเก็บกวาด: { $cleanup })

journal.cli.share.provider.child.exit = จบด้วยรหัส { $code }

journal.cli.share.provider.child.exit.signal = จบด้วยรหัส { $code } สัญญาณ { $signal }

journal.cli.share.provider.child.invalid = คำตอบจากกระบวนการลูกไม่ถูกต้อง ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process = I/O ของกระบวนการล้มเหลว: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process.cleanup = I/O ของกระบวนการล้มเหลว: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }; { $cleanup_field }{ $cleanup }

journal.cli.share.provider.child.protocol = โพรโทคอล { $reason } ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.signal = สัญญาณ { $signal }

journal.cli.share.provider.child.status.unknown = ไม่ทราบสถานะ

journal.cli.share.provider.child.truncated = { $bytes } [ตัดทอน]

journal.cli.share.provider.child.unavailable = ใช้งานไม่ได้

journal.cli.share.provider.child.unexpected = พบกระบวนการลูกที่ไม่คาดคิด ({ $status }); { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.entities.read = อ่านเอนทิตีไม่ได้: { $detail }

journal.cli.share.provider.entity.invalid = โหลดเอนทิตี { $entity } จาก journal ไม่สำเร็จ: { $detail }

journal.cli.share.provider.matching = กำลังจับคู่ { $facet }/{ $day }/{ $activity } สำหรับ { $entity }

journal.cli.share.provider.model.unconfigured = ยังไม่ได้เลือกโมเดล เลือกโมเดลในหน้าการคิด

journal.cli.share.provider.person.absent = ไม่มีบุคคลชื่อ "{ $query }" ใน journal นี้

journal.cli.share.provider.person.ambiguous = "{ $query }" ตรงกับหลายคน ({ $people }) ให้ใช้ ID เอนทิตี

journal.cli.share.provider.presence.unavailable = ตรวจสอบว่าบุคคลอยู่ในกิจกรรมไม่ได้: { $detail }

journal.cli.share.provider.segment.unavailable = สรุปช่วงไม่พร้อมใช้งาน: { $detail }

journal.cli.share.provider.talent.invalid = talent "{ $talent }" ส่งคืน { $json } ที่ไม่ถูกต้อง: { $error }

journal.cli.share.provider.talent.prepare = talent "{ $talent }": { $detail }

journal.cli.share.provider.talent.timeout.numeric = การกำหนดค่า "{ $talent }" ระบุ { $timeout_s_field } ที่ไม่ใช่ตัวเลข

journal.cli.share.provider.talent.timeout.range = การกำหนดค่า "{ $talent }" ระบุ { $timeout_s_field } นอกช่วงที่รองรับ

journal.cli.share.provider.talent.tokens = talent "{ $talent }" ไม่ระบุ { $max_output_tokens_field }

journal.cli.share.provider.talent.type = ไม่รองรับ talent ประเภทนี้: { $kind }

journal.cli.share.provider.talent.unfinished = talent "{ $talent }" ทำงานไม่เสร็จ: { $outcome }

journal.cli.share.startup.failed = { $command } ทำงานไม่สำเร็จ: { $detail }

journal.cli.share.startup.runtime.current = หาพาธของไฟล์โปรแกรมตัวทำงานไม่ได้: { $error }

journal.cli.share.startup.runtime.parent = ไฟล์โปรแกรมตัวทำงานไม่มีไดเรกทอรีระดับบน: { $path }

journal.cli.share.startup.runtime.root = หารากของการติดตั้งจากไดเรกทอรีของไฟล์โปรแกรมไม่ได้: { $path }

journal.cli.share.startup.sibling.missing = { $command } ทำงานไม่สำเร็จ: ไม่พบไฟล์โปรแกรมคู่กัน { $path }

journal.cli.share.startup.sibling.parent = { $command } ทำงานไม่สำเร็จ: ไฟล์โปรแกรมปัจจุบันไม่มีไดเรกทอรีระดับบน

journal.cli.share.transport.child.inspect = ตรวจสอบกระบวนการลูกก่อนยุติ: { $detail }

journal.cli.share.transport.child.reap = เก็บสถานะของกระบวนการลูกที่จบแล้ว: { $detail }

journal.cli.share.transport.child.retry = ลองเก็บสถานะของกระบวนการลูกที่จบแล้วอีกครั้ง: { $detail }

journal.cli.share.transport.child.terminate = ยุติกระบวนการลูก: { $detail }

journal.cli.share.transport.collector = ตัวรวบรวม { $pipe }: { $detail }

journal.cli.share.transport.collector.panic = ตัวรวบรวม { $pipe }: เธรดหยุดเพราะข้อผิดพลาดร้ายแรง

journal.cli.share.transport.field.array = { $field } ต้องเป็นอาร์เรย์หรือ null

journal.cli.share.transport.field.boolean = { $field } ต้องเป็นค่าบูลีน

journal.cli.share.transport.field.optional = { $field } ต้องเป็นสตริงหรือ null

journal.cli.share.transport.field.string = { $field } ต้องเป็นสตริง

journal.cli.share.transport.field.strings = { $field } ต้องมีเฉพาะสตริง

journal.cli.share.transport.object = รายการข้อมูลต้องเป็นออบเจ็กต์ { $json }

journal.cli.share.transport.outcome = ไม่รองรับผลที่ระบุในคำตอบ

journal.cli.share.transport.pipe.missing = ช่องสื่อสาร { $pipe } ไม่พร้อมใช้งาน

journal.cli.share.transport.request.empty = { $contents } ต้องมีค่า

journal.cli.share.transport.request.overflow = { $overflow } ต้องให้ส่วนแรกของเนื้อหาเป็นข้อความ

journal.cli.share.transport.schema = ไม่รองรับสคีมาของรายการข้อมูล

journal.cli.share.transport.stdout.limit = ตัดทอน { $stdout } ที่ { $limit } ไบต์

journal.cli.share.transport.usage = ต้องระบุ { $usage }

journal.cli.share.transport.worker.channel = ช่องแจ้งการทำงานเสร็จของตัวทำงานไปป์: { $detail }

journal.cli.share.transport.worker.join = รอตัวทำงาน { $pipe }: เธรดหยุดเพราะข้อผิดพลาดร้ายแรง

journal.cli.share.transport.worker.start = เริ่มตัวทำงาน { $pipe }: { $detail }

journal.cli.share.transport.writer = ตัวเขียน { $stdin }: { $detail }

journal.cli.share.transport.writer.panic = ตัวเขียน { $stdin }: เธรดหยุดเพราะข้อผิดพลาดร้ายแรง

journal.cli.share.usage.match = usage: { $syntax }

journal.cli.share.usage.package = usage: { $syntax }

journal.cli.share.usage.root = usage: { $syntax }

journal.cli.social.failed = ทำงานไม่เสร็จ: { $detail }

journal.cli.social.follow.done = กำลังติดตาม space ที่ { $sharer } แชร์ให้คุณ

journal.cli.social.receive.added = { $activity_quantity ->
   *[other] { $sharer } แชร์กิจกรรมใหม่ให้คุณ { $activities } รายการ
}

journal.cli.social.receive.failed = อ่าน space ที่ { $sharer } แชร์ให้คุณไม่ได้: { $detail }

journal.cli.social.receive.none = ไม่มีรายการใหม่จาก { $sharer }

journal.cli.social.receive.nothing = คุณยังไม่ได้ติดตาม space ใด

journal.cli.social.receive.removed = { $activity_quantity ->
   *[other] { $sharer } หยุดแชร์กิจกรรม { $activities } รายการ จึงนำรายการเหล่านั้นออกจาก journal ของคุณแล้ว
}

journal.cli.social.receive.updated = { $activity_quantity ->
   *[other] { $sharer } อัปเดตกิจกรรมที่แชร์ให้คุณ { $activities } รายการ
}

journal.cli.social.resolve.done = { $account } คือ { $did } โฮสต์อยู่ที่ { $host }

journal.cli.social.share.done = แชร์ "{ $title }" แล้ว ส่งที่อยู่ space นี้ให้คนที่คุณแชร์ด้วย เพื่อให้ journal ของเขาติดตามได้:{ $line_break }{ $space }

journal.cli.social.signed.out = คุณยังไม่ได้ลงชื่อเข้าใช้ เริ่มด้วย { $sign_in }

journal.cli.social.signin.declined = การลงชื่อเข้าใช้ถูกปฏิเสธ จึงไม่มีการเปลี่ยนแปลง

journal.cli.social.signin.done = ลงชื่อเข้าใช้เป็น { $account } แล้ว

journal.cli.social.signin.expired = ลงชื่อเข้าใช้ไม่เสร็จภายในเวลาที่กำหนด เรียกคำสั่งอีกครั้งเพื่อเริ่มใหม่

journal.cli.social.signin.open = เปิดที่อยู่นี้ในเบราว์เซอร์เพื่อลงชื่อเข้าใช้:{ $line_break }{ $address }

journal.cli.social.status.account = ลงชื่อเข้าใช้เป็น { $account } ที่ { $host } แล้ว

journal.cli.social.status.memories = { $memory_quantity ->
   *[other] เก็บกิจกรรม { $memories } รายการที่มีคนแชร์ให้คุณ
}

journal.cli.social.status.shares = { $share_quantity ->
   *[other] กำลังแชร์กิจกรรม { $shares } รายการ
}

journal.cli.social.status.spaces = { $space_quantity ->
   *[other] กำลังติดตาม space { $spaces } แห่ง
}

journal.cli.social.sync.current = กิจกรรมที่แชร์ทั้งหมดเป็นข้อมูลล่าสุด

journal.cli.social.sync.removed = { $activity_quantity ->
   *[other] นำกิจกรรมที่แชร์และไม่มีใน journal ของคุณแล้วออก { $activities } รายการ
}

journal.cli.social.sync.updated = { $activity_quantity ->
   *[other] อัปเดตกิจกรรมที่แชร์แล้ว { $activities } รายการ
}

journal.cli.social.unshare.done = หยุดแชร์กิจกรรมนั้นแล้ว และไม่มีอยู่ในทุก space ที่คุณแชร์ไว้แล้ว

journal.cli.social.unshare.unknown = กิจกรรมนั้นไม่ได้แชร์อยู่

journal.cli.social.usage = usage: { $syntax }{ $line_break }{ $line_break }แชร์กิจกรรมจาก journal กับคนที่คุณเลือกผ่าน space ในบัญชี Atmosphere ของคุณ และติดตาม space ที่คนอื่นแชร์ให้คุณ journal จะแยกสิ่งที่คนอื่นแชร์ออกจากความทรงจำของคุณ

journal.cli.speakers.backfill.error.flags.mismatch = แฟล็กที่เปลี่ยนไม่ได้สำหรับเติมข้อมูลย้อนหลังในงาน { $operation_id } ไม่ตรงกัน: ต้องเป็น commit={ $expected_commit } reattribute={ $expected_reattribute } accumulation={ $expected_accumulation } แต่ได้ commit={ $got_commit } reattribute={ $got_reattribute } accumulation={ $got_accumulation }

journal.cli.speakers.backfill.error.invalid.flags = แฟล็กสำหรับเติมข้อมูลย้อนหลังไม่ถูกต้อง: { $detail }

journal.cli.speakers.backfill.error.journal.root = อนุญาตให้ใช้ไดเรกทอรีรากของ journal ไม่สำเร็จ: { $error }

journal.cli.speakers.backfill.error.ledger = ดำเนินการกับบันทึกรายการไม่สำเร็จ: { $error }

journal.cli.speakers.backfill.error.lock = ล็อกงานเติมข้อมูลย้อนหลังไม่สำเร็จ: { $error }

journal.cli.speakers.backfill.error.not.found = ไม่พบงานเติมข้อมูลย้อนหลัง: { $id }

journal.cli.speakers.backfill.error.scan = สแกนเพื่อเติมข้อมูลย้อนหลังไม่สำเร็จ: { $error }

journal.cli.speakers.owner.voice.error.identity.invalid = ข้อมูลระบุเจ้าของที่ตั้งไว้ไม่ผ่านเกณฑ์

journal.cli.speakers.owner.voice.error.no.candidate = ไม่มีตัวเลือก

journal.cli.speakers.owner.voice.error.no.saved.voice = ยังไม่มีเสียงของเจ้าของที่บันทึกไว้

journal.cli.speakers.owner.voice.error.stale.candidate = เวอร์ชันของตัวเลือกไม่ตรงกันหรือรุ่นข้อมูลเก่า

journal.cli.speakers.pool.error.centroid.width = จำนวนมิติของจุดศูนย์กลางในกลุ่มผู้พูดที่อาจตรงกันไม่ตรงกัน

journal.cli.speakers.pool.error.lock = ล็อกกลุ่มผู้พูดที่อาจตรงกันไม่สำเร็จ: { $error }

journal.cli.speakers.pool.error.read = อ่านกลุ่มผู้พูดที่อาจตรงกันไม่สำเร็จ: { $error }

journal.cli.speakers.pool.error.write = เขียนกลุ่มผู้พูดที่อาจตรงกันไม่สำเร็จ: { $error }

journal.cli.speakers.pool.refusal.days.unreadable = เติมข้อมูลรายการเสียงย้อนหลังไม่ได้: แสดงรายการวันของ journal ไม่ได้

journal.cli.speakers.pool.refusal.format.unsupported = เติมข้อมูลรายการเสียงย้อนหลังไม่ได้: รุ่นนี้เพิ่มข้อมูลให้รายการเสียงรูปแบบนี้ไม่ได้

journal.cli.speakers.pool.refusal.lock.timeout = เติมข้อมูลรายการเสียงย้อนหลังไม่ได้: หมดเวลารอล็อกรายการเสียง

journal.cli.speakers.pool.refusal.lock.timeout.kept = เติมข้อมูลรายการเสียงย้อนหลังไม่ได้: หมดเวลารอล็อกรายการเสียง ข้อมูลที่เพิ่มแล้วจะยังคงอยู่

journal.cli.speakers.pool.refusal.pool.unreadable = เติมข้อมูลรายการเสียงย้อนหลังไม่ได้: อ่านรายการเสียงไม่ได้

journal.cli.speakers.pool.refusal.pool.write.failed = เติมข้อมูลรายการเสียงย้อนหลังไม่ได้: เขียนรายการเสียงไม่ได้

journal.cli.speakers.pool.refusal.pool.write.failed.kept = เติมข้อมูลรายการเสียงย้อนหลังไม่ได้: เขียนรายการเสียงไม่ได้ ข้อมูลที่เพิ่มแล้วจะยังคงอยู่

journal.cli.speakers.pool.refusal.progress.invalid = เติมข้อมูลรายการเสียงย้อนหลังไม่ได้: ไฟล์ความคืบหน้าไม่ถูกต้อง ลบ awareness/speaker_candidates_backfill.json ออกจาก journal ของคุณเพื่อเริ่มเติมข้อมูลย้อนหลังใหม่อย่างปลอดภัย

journal.cli.speakers.pool.refusal.progress.unreadable = เติมข้อมูลรายการเสียงย้อนหลังไม่ได้: อ่านไฟล์ความคืบหน้าไม่ได้ ตรวจสอบว่าอ่านโฟลเดอร์ awareness ของ journal ได้

journal.cli.speakers.pool.refusal.progress.write.failed = เติมข้อมูลรายการเสียงย้อนหลังไม่ได้: เขียนไฟล์ความคืบหน้าไม่ได้

journal.cli.speakers.pool.refusal.progress.write.failed.kept = เติมข้อมูลรายการเสียงย้อนหลังไม่ได้: เขียนไฟล์ความคืบหน้าไม่ได้ ข้อมูลที่เพิ่มแล้วจะยังคงอยู่

journal.cli.stats.arguments = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $argument }

journal.cli.stats.cause.facet = ข้อผิดพลาดในที่เก็บ facet: { $detail }

journal.cli.stats.cause.invalid.day = วัน { $day } ไม่ถูกต้อง ต้องเป็นวันที่ในรูปแบบ { $date_format }

journal.cli.stats.cause.io = เข้าถึง { $path } ไม่ได้: { $detail }

journal.cli.stats.cause.path = ข้อผิดพลาดเกี่ยวกับพาธของ journal: { $detail }

journal.cli.stats.cause.read = ข้อผิดพลาดขณะอ่าน journal: { $detail }

journal.cli.stats.cause.schema = ตรวจสอบความถูกต้องของสถิติไม่สำเร็จ: { $schema } เป็น { $actual } แต่ต้องเป็น { $expected }

journal.cli.stats.cause.timestamp = ตรวจสอบความถูกต้องของสถิติไม่สำเร็จ: { $timestamp } ต้องมีค่า

journal.cli.stats.cause.validation = ตรวจสอบความถูกต้องของสถิติไม่สำเร็จ: { $detail }

journal.cli.stats.cause.write = ข้อผิดพลาดในการเขียน journal แบบอะตอมมิก: { $detail }

journal.cli.stats.configuration = โหลดการกำหนดค่ารายวันของ journal ไม่สำเร็จ: { $error }

journal.cli.stats.day.cache = บันทึกแคชของวันที่ { $day } ไม่สำเร็จ: { $error }

journal.cli.stats.enumerate = ไล่รายการวันใน journal ไม่สำเร็จ: { $error }

journal.cli.stats.help = usage: { $syntax }{ $line_break }{ $line_break }สแกน journal ของ { $brand } และสร้างสถิติ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $indent_2 }{ $no_cache_option }{ $gap_5 }ปิดแคชรายวัน (บังคับสแกนใหม่ทุกวัน){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }แสดงผลแบบละเอียด{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }เปิดบันทึกดีบัก

journal.cli.stats.overrides = ตรวจสอบความถูกต้องของสถิติไม่สำเร็จ: อ่านค่าที่ใช้แทนค่าเดิมของ talent จาก { $path } ไม่สำเร็จ

journal.cli.stats.publication.durable = เผยแพร่แล้ว ยังยืนยันไม่ได้ว่าข้อมูลถูกบันทึกอย่างถาวร: { $source }

journal.cli.stats.publication.observed = เผยแพร่แล้ว ยังยืนยันไม่ได้ว่าปรากฏให้เห็น: { $source }

journal.cli.stats.roots = journal-stats ทำงานไม่สำเร็จ: { $error }

journal.cli.stats.saved = บันทึกสถิติไว้ที่ { $path }

journal.cli.stats.tokens.directory = อ่านไดเรกทอรีโทเค็นไม่สำเร็จ: { $path }

journal.cli.stats.tokens.json = โทเค็น { $json_format } ใน { $path } ไม่ถูกต้อง: { $error }

journal.cli.stats.tokens.load = โหลดแคชโทเค็นสำหรับ { $path } ไม่สำเร็จ: { $error }

journal.cli.stats.tokens.read = อ่านโทเค็นสำหรับ { $path } ไม่สำเร็จ: { $error }

journal.cli.stats.tokens.save = บันทึกแคชโทเค็นสำหรับ { $path } ไม่สำเร็จ: { $error }

journal.cli.stats.validate = ตรวจสอบความถูกต้องของ { $filename } ไม่สำเร็จ: { $error }

journal.cli.stats.write = เขียน { $filename } ไม่สำเร็จ: { $error }

journal.cli.stats.written = { $days ->
   *[other] เขียนสถิติของ { $days } วันลงใน { $path }
}

journal.cli.streams.arguments = usage: { $syntax }{ $break }{ $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $arguments }

journal.cli.streams.empty = ไม่พบสตรีมข้อมูล

journal.cli.streams.header.day = วันล่าสุด

journal.cli.streams.header.name = ชื่อ

journal.cli.streams.header.segment = ช่วงล่าสุด

journal.cli.streams.header.sequence = ลำดับ

journal.cli.streams.header.type = ประเภท

journal.cli.streams.help = usage: { $syntax }{ $paragraph }ตรวจสอบและจัดการข้อมูลระบุตัวตนของสตรีมข้อมูล{ $paragraph }อาร์กิวเมนต์ตามตำแหน่ง:{ $break }{ $indent }{ $name_input }{ $name_space }ชื่อสตรีมข้อมูลที่จะตรวจสอบ (ละไว้เพื่อแสดงทั้งหมด){ $paragraph }ตัวเลือก:{ $break }{ $indent }{ $help_input }{ $help_space }แสดงวิธีใช้นี้แล้วออก{ $break }{ $indent }{ $rebuild_input }{ $rebuild_space }สร้างสถานะสตรีมข้อมูลขึ้นใหม่จากเครื่องหมายของแต่ละช่วง{ $break }{ $indent }{ $verbose_input }{ $verbose_space }แสดงผลแบบละเอียด{ $break }{ $indent }{ $debug_input }{ $debug_space }เปิดบันทึกดีบัก

journal.cli.streams.inspect.malformed = อ่านสตรีมข้อมูล { $path } ไม่ได้: รูปแบบรายการข้อมูลไม่ถูกต้อง

journal.cli.streams.inspect.not.found = ไม่พบสตรีมข้อมูล: { $name }

journal.cli.streams.list.error = แสดงรายการสตรีมข้อมูลไม่ได้: { $error }

journal.cli.streams.marker.sequence = อ่านเครื่องหมาย { $path } ไม่ได้: ลำดับไม่ถูกต้อง

journal.cli.streams.marker.unreadable = อ่านเครื่องหมาย { $path } ไม่ได้: อ่านเครื่องหมายไม่สำเร็จ

journal.cli.streams.rebuild.empty = { $segment_quantity ->
   *[other] ไม่พบสตรีมข้อมูล (ตรวจแล้ว { $segments } ช่วง)
}

journal.cli.streams.rebuild.result = { $stream_quantity ->
   *[other] สร้างสตรีมข้อมูลขึ้นใหม่ { $streams } สตรีม จาก { $segment_quantity ->
       *[other] { $segments } ช่วง:
    }
}

journal.cli.streams.record.malformed = อ่านรายการข้อมูลของสตรีม { $path } ไม่ได้: รูปแบบรายการข้อมูลไม่ถูกต้อง

journal.cli.streams.repair.ahead = { $stream }: ลำดับในสถานะสตรีมข้อมูลใหม่กว่าลำดับในเครื่องหมาย คงเดิม

journal.cli.streams.repair.locked = { $stream }: ล็อก { $path } ไม่ได้ คงเดิม

journal.cli.streams.repair.malformed = { $stream }: รูปแบบรายการข้อมูลของสตรีมที่ { $path } ไม่ถูกต้อง คงเดิม

journal.cli.streams.repair.missing = { $stream }: ไม่มีรายการข้อมูลของสตรีมที่ { $path } คงเดิม

journal.cli.streams.repair.write.failed = { $stream }: เขียน { $path } ไม่สำเร็จ: เผยแพร่แบบอะตอมมิกไม่สำเร็จ

journal.cli.streams.segments.error = แสดงรายการช่วงไม่ได้: { $error }

journal.cli.streams.supervisor = journal ไม่ทำงาน เปิดด้วย "{ $command }" แล้วลองอีกครั้ง

journal.cli.talent.compose.facet.missing = ไม่พบ facet "{ $facet }"

journal.cli.talent.compose.prompt.path.has.no.parent = talent { $talent }: พาธพรอมต์ไม่มีไดเรกทอรีระดับบน

journal.cli.talent.compose.prompt.path.is.missing = talent { $talent }: ไม่พบพาธพรอมต์

journal.cli.talent.compose.schema.directory.is.unavailable = talent { $talent }: ไดเรกทอรีสคีมาไม่พร้อมใช้งาน: { $error }

journal.cli.talent.compose.schema.file.could.not.be.read = talent { $talent }: อ่านไฟล์สคีมาไม่ได้: { $error }

journal.cli.talent.compose.schema.file.is.not.a.valid.json.schema = talent { $talent }: ไฟล์สคีมาไม่ใช่ { $schema_format } ที่ถูกต้อง: { $path }

journal.cli.talent.compose.schema.file.is.not.valid.json = talent { $talent }: ไฟล์สคีมาไม่ใช่ { $json } ที่ถูกต้อง: { $path }

journal.cli.talent.compose.schema.file.not.found.cause = talent { $talent }: ไม่พบไฟล์สคีมา: { $error }

journal.cli.talent.compose.schema.file.not.found.path = talent { $talent }: ไม่พบไฟล์สคีมา: { $path }

journal.cli.talent.compose.schema.must.be.a.string.got = talent { $talent }: สคีมาต้องเป็นสตริง แต่พบ { $type_name }: { $value }

journal.cli.talent.compose.schema.path.escapes.talent.directory = talent { $talent }: พาธสคีมาออกนอกไดเรกทอรีของ talent: { $path }

journal.cli.talent.compose.schema.path.must.be.relative = talent { $talent }: พาธสคีมาต้องเป็นพาธสัมพัทธ์: { $path }

journal.cli.talent.compose.schema.path.must.not.contain = talent { $talent }: พาธสคีมาต้องไม่มี "..": { $path }

journal.cli.talent.compose.settings = อ่านการกำหนดค่า journal ไม่สำเร็จ: { $detail }

journal.cli.talent.config.access.retired = พรอมต์ "{ $talent }" ตั้งค่า { $access_tier } ที่เลิกใช้แล้ว

journal.cli.talent.config.activities = พรอมต์ "{ $talent }" ที่ทำงานตามกิจกรรมต้องมีรายการ { $activities } อย่างน้อยหนึ่งรายการ (ประเภทกิจกรรมที่จะจับคู่ หรือ { $all_types } สำหรับทุกประเภท)

journal.cli.talent.config.budget.invalid = พรอมต์ "{ $talent }" มี { $max_output_tokens } เป็น { $value } ซึ่งไม่ถูกต้อง ต้องเป็นจำนวนเต็มบวกที่วัดจากโมเดลที่มาพร้อมระบบ

journal.cli.talent.config.budget.required = พรอมต์ "{ $talent }" ขาด { $max_output_tokens } ที่ต้องระบุ วัดผลลัพธ์ที่ยาวที่สุดจากโมเดลที่มาพร้อมระบบ แล้วระบุ 1.5 เท่าของค่านั้นโดยปัดขึ้นเป็นจำนวนที่หารด้วย 256 ลงตัว

journal.cli.talent.config.budget.retired = พรอมต์ "{ $talent }" ระบุ { $thinking_budget } ที่เลิกใช้แล้ว ตั้งค่าการคิดได้ในหน้าการคิดเท่านั้น สำหรับโมเดลของเจ้าของเอง

journal.cli.talent.config.cwd.retired = พรอมต์ "{ $talent }" ตั้งค่า { $cwd } ที่เลิกใช้แล้ว

journal.cli.talent.config.frontmatter = แปลโครงสร้างข้อมูลส่วนหัวจาก { $path } ไม่สำเร็จ

journal.cli.talent.config.output.required = พรอมต์ "{ $talent }" มี type={ $generate } แต่ขาดฟิลด์ { $output } ที่ต้องระบุ

journal.cli.talent.config.priority = พรอมต์ "{ $talent }" ที่มีกำหนดการขาดฟิลด์ { $priority } ที่ต้องระบุ พรอมต์ที่มี { $schedule } ต้องระบุลำดับความสำคัญทุกพรอมต์

journal.cli.talent.config.read = อ่าน { $path } ไม่สำเร็จ: { $error }

journal.cli.talent.config.stat = อ่านข้อมูลสถานะของ { $path } ไม่สำเร็จ: { $error }

journal.cli.talent.config.stem = ชื่อไฟล์ talent ไม่มีส่วนชื่อหลักในรูปแบบ { $encoding }: { $path }

journal.cli.talent.config.type.invalid = พรอมต์ "{ $talent }" ระบุประเภท { $value } ไม่ถูกต้อง ต้องเป็น { $generate }

journal.cli.talent.config.type.required = พรอมต์ "{ $talent }" มีผลลัพธ์แต่ขาดฟิลด์ { $type } ที่ต้องระบุ

journal.cli.talent.daily.accepted.response = ไม่พบคำตอบที่ยอมรับแล้ว

journal.cli.talent.daily.accepted.result = ไม่พบผลลัพธ์รายวันที่ยอมรับแล้ว

journal.cli.talent.daily.artifact.before = ข้อมูลขัดกัน: ชิ้นงานที่จำเป็นเปลี่ยนหลังเตรียมพรอมต์

journal.cli.talent.daily.artifact.changed = ข้อมูลขัดกัน: ผลลัพธ์ที่จำเป็นเปลี่ยนหลังเตรียม

journal.cli.talent.daily.artifact.snapshot = ไม่พบสแนปช็อตของชิ้นงานที่จำเป็นซึ่งตรึงไว้

journal.cli.talent.daily.artifact.snapshot.invalid = สแนปช็อตของชิ้นงานที่ตรึงไว้ไม่ถูกต้อง: { $error }

journal.cli.talent.daily.attempt.day = ไม่ได้ระบุวันที่ของการทำงานรายวันครั้งนี้

journal.cli.talent.daily.attempt.day.invalid = วันที่ของการทำงานรายวันครั้งนี้ไม่ถูกต้อง

journal.cli.talent.daily.attempt.mismatch = { $key } ของงานรายวันไม่ตรงกัน

journal.cli.talent.daily.attempt.token = ไม่พบโทเค็นของการทำงานรายวันครั้งนี้

journal.cli.talent.daily.commit.observer = ต้องเป็นสถานะข้อเท็จจริงของเอนทิตี

journal.cli.talent.daily.commit.suggest = ต้องเป็นสถานะคำแนะนำของเอนทิตี

journal.cli.talent.daily.commit.text = ต้องได้ผลลัพธ์เป็นข้อความ

journal.cli.talent.daily.facet.changed = ข้อมูลขัดกัน: facet เจ้าของงานเปลี่ยนหลังเตรียมพรอมต์

journal.cli.talent.daily.facet.identity = ไม่พบข้อมูลระบุตัวตนของ facet ที่ตรึงไว้

journal.cli.talent.daily.facet.path = พาธผลลัพธ์ของ facet ไม่ถูกต้อง

journal.cli.talent.daily.maintenance.changed = ข้อมูลขัดกัน: เวลาของงานรายวันเปลี่ยนหลังเตรียมพรอมต์

journal.cli.talent.daily.maintenance.output = ผลลัพธ์การบำรุงรักษาไม่ถูกต้อง: { $error }

journal.cli.talent.daily.maintenance.primary = ผลลัพธ์การบำรุงรักษาไม่มี primary

journal.cli.talent.daily.maintenance.snapshot = ไม่พบสแนปช็อตเวลางานรายวันที่ตรึงไว้

journal.cli.talent.daily.observer.changed = ข้อมูลขัดกัน: ข้อมูลที่พบเปลี่ยนหลังเตรียมพรอมต์

journal.cli.talent.daily.observer.conflict = ข้อมูลขัดกัน: { $error }

journal.cli.talent.daily.observer.entity.gone = ข้อมูลขัดกัน: ไม่พบเอนทิตีของข้อมูลที่พบอีกแล้ว

journal.cli.talent.daily.observer.validation = การตรวจสอบความถูกต้อง: { $error }

journal.cli.talent.daily.output.outside = ผลลัพธ์รายวันอยู่นอก journal

journal.cli.talent.daily.output.path = พาธผลลัพธ์รายวันไม่ถูกต้อง

journal.cli.talent.daily.owner.alias.claimed = ข้อมูลขัดกัน: มีการอ้างสิทธิ์ในนามแฝงที่จะเลื่อนหลังจากเตรียมแล้ว

journal.cli.talent.daily.owner.alias.target.detached = ข้อมูลขัดกัน: ยกเลิกการเชื่อมโยงเป้าหมายของนามแฝงแล้ว

journal.cli.talent.daily.owner.identity.blocked.facet = ข้อมูลขัดกัน: ชื่อที่จะเลื่อนซ่อนอยู่ใน facet นี้

journal.cli.talent.daily.owner.identity.blocked.hidden = ข้อมูลขัดกัน: เอนทิตีซ่อนอยู่ จึงไม่ได้เปลี่ยนชื่อของเอนทิตี

journal.cli.talent.daily.owner.identity.blocked.identity = ข้อมูลขัดกัน: ข้อมูลระบุตัวตนที่จะเลื่อนซ่อนอยู่

journal.cli.talent.daily.owner.identity.changed = ข้อมูลขัดกัน: ข้อมูลระบุตัวตนที่เลื่อนแล้วเปลี่ยนหลังจากเตรียม

journal.cli.talent.daily.owner.identity.deleted = ข้อมูลขัดกัน: ข้อมูลระบุตัวตนที่เลื่อนแล้วถูกลบหลังจากเตรียม

journal.cli.talent.daily.owner.identity.disappeared = ข้อมูลขัดกัน: ไม่พบข้อมูลระบุตัวตนที่จะเลื่อนอีกแล้ว

journal.cli.talent.daily.owner.identity.map.group.lost = ข้อมูลขัดกัน: รายการที่จะเลื่อน { $name } ตรงกับ { $directory } ซึ่งไม่มีกลุ่มในแผนผังข้อมูลระบุตัวตนแล้ว

journal.cli.talent.daily.owner.identity.merged = ข้อมูลขัดกัน: ข้อมูลระบุตัวตนที่เลื่อนแล้วถูกรวมเข้ากับรายการอื่นหลังจากเตรียม

journal.cli.talent.daily.owner.identity.moved = ข้อมูลขัดกัน: ข้อมูลระบุตัวตนที่เลื่อนแล้วถูกย้ายหลังจากเตรียม

journal.cli.talent.daily.owner.identity.unreadable = ข้อมูลขัดกัน: รายการที่จะเลื่อน { $name } ให้ ID เอนทิตี { $slug } แต่อ่านข้อมูลระบุตัวตน { $directory } ไม่ได้

journal.cli.talent.daily.owner.merge.proposals.changed = ข้อมูลขัดกัน: ข้อเสนอให้รวมเปลี่ยนหลังจากเตรียม

journal.cli.talent.daily.owner.name.matches.multiple = ข้อมูลขัดกัน: ชื่อของรายการที่จะเลื่อน { $name } ตรงกับข้อมูลระบุตัวตน { $count } รายการ

journal.cli.talent.daily.owner.no.usable.entity.id = ข้อมูลขัดกัน: รายการที่จะเลื่อน { $name } ไม่มี ID เอนทิตีที่ใช้ได้

journal.cli.talent.daily.owner.owning.facet.changed.absent = ข้อมูลขัดกัน: ไม่พบ facet เจ้าของงานแล้ว

journal.cli.talent.daily.owner.owning.facet.changed.invalid = ข้อมูลขัดกัน: facet เจ้าของงานไม่มีข้อมูลระบุตัวตนที่ถูกต้องและคงที่

journal.cli.talent.daily.owner.owning.facet.changed.replaced = ข้อมูลขัดกัน: facet เจ้าของงานถูกแทนที่หลังจากเตรียม

journal.cli.talent.daily.owner.principal.grant.refused.exists = ข้อมูลขัดกัน: มีเจ้าของ journal อยู่แล้ว จึงไม่ได้ระบุบุคคลนี้เป็นเจ้าของ

journal.cli.talent.daily.owner.principal.grant.refused.name = ข้อมูลขัดกัน: ชื่อเจ้าของที่ตั้งไว้ไม่ตรงกับบุคคลนี้แล้ว

journal.cli.talent.daily.owner.principal.settings = อ่านการตั้งค่า journal ไม่ได้ จึงไม่ได้ระบุบุคคลนี้เป็นเจ้าของ

journal.cli.talent.daily.owner.promoted.entity.blocked.hidden = ข้อมูลขัดกัน: เอนทิตีที่เลื่อนแล้วซ่อนอยู่

journal.cli.talent.daily.owner.promoted.entity.blocked.name = ข้อมูลขัดกัน: เอนทิตีที่เลื่อนแล้ว { $name } ซ่อนอยู่

journal.cli.talent.daily.owner.relationship.changed = ข้อมูลขัดกัน: ความสัมพันธ์ของรายการที่จะเลื่อนเปลี่ยนหลังจากเตรียม

journal.cli.talent.daily.owner.relationship.occupied = ข้อมูลขัดกัน: การเลื่อน { $name } ต้องใช้ไดเรกทอรีความสัมพันธ์ { $relationship_dir } ซึ่งมีรายการอื่นใช้อยู่

journal.cli.talent.daily.packet.absent = การทำงานรายวันครั้งนี้ไม่มีชุดข้อมูลที่ตรึงไว้

journal.cli.talent.daily.packet.digest = ค่าแฮชของชุดข้อมูลรายวันไม่ตรงกัน

journal.cli.talent.daily.packet.scope = ขอบเขตชุดข้อมูลรายวันไม่ตรงกัน

journal.cli.talent.daily.packet.talent = talent ในชุดข้อมูลรายวันไม่ตรงกัน

journal.cli.talent.daily.parse.entities = entities ต้องเป็นอาร์เรย์

journal.cli.talent.daily.parse.output = อ่านผลลัพธ์ในรูปแบบ JSON ไม่ได้: { $error }

journal.cli.talent.daily.publication.plan = การเผยแพร่ต้องใช้ผลที่สร้างและเก็บไว้ รวมทั้งแผนที่เตรียมไว้ตรงตามเดิม

journal.cli.talent.daily.publication.record = ไม่พบรายการข้อมูลการเผยแพร่

journal.cli.talent.daily.response.malformed = รูปแบบคำตอบรายวันที่เก็บไว้ไม่ถูกต้อง

journal.cli.talent.daily.retry.scope = ขอบเขตของการลองทำงานรายวันอีกครั้งเปลี่ยนไป

journal.cli.talent.daily.review.aliases = การเลื่อนรายการจากการตรวจทานไม่มี aliases

journal.cli.talent.daily.review.eligibility = ไม่พบเกณฑ์อนุญาตให้ตรวจทานที่ตรึงไว้

journal.cli.talent.daily.review.hints = ไม่พบคำใบ้สำหรับตรวจทานที่ตรึงไว้

journal.cli.talent.daily.review.inputs = ไม่พบข้อมูลเข้าที่ตรึงไว้สำหรับอนุญาตให้ตรวจทาน

journal.cli.talent.daily.review.merges = ผลลัพธ์การตรวจทานไม่มี merges

journal.cli.talent.daily.review.name = รายการที่อาจตรงกันซึ่งตรึงไว้ไม่มี name

journal.cli.talent.daily.review.owner = ไม่พบสถานะเจ้าของสำหรับการตรวจทานที่ตรึงไว้

journal.cli.talent.daily.review.promotion = ไม่พบสถานะเจ้าของสำหรับการเลื่อนรายการที่ตรึงไว้

journal.cli.talent.daily.review.promotion.changed = ข้อมูลขัดกัน: สถานะเจ้าของสำหรับการเลื่อนรายการเปลี่ยนหลังเตรียมพรอมต์

journal.cli.talent.daily.review.promotions = ผลลัพธ์การตรวจทานไม่มี promotions

journal.cli.talent.daily.review.proposals = ไม่พบสถานะข้อเสนอที่ตรึงไว้

journal.cli.talent.daily.review.proposals.changed = ข้อมูลขัดกัน: ข้อเสนอให้รวมเปลี่ยนหลังเตรียมพรอมต์

journal.cli.talent.daily.review.type = รายการที่อาจตรงกันซึ่งตรึงไว้ไม่มี type

journal.cli.talent.daily.type = ไม่รองรับ talent ประเภทนี้: { $kind }

journal.cli.talent.daily.validation.aliases = การตรวจสอบความถูกต้อง: รายการที่เลื่อนจากการตรวจทานต้องมีอาร์เรย์ aliases

journal.cli.talent.daily.validation.json = การตรวจสอบความถูกต้อง: JSON ของ { $shape } ไม่ถูกต้อง: { $error }

journal.cli.talent.daily.validation.maintenance.missing = การตรวจสอบความถูกต้อง: ไม่พบ primary ของงานบำรุงรักษา

journal.cli.talent.daily.validation.maintenance.time = การตรวจสอบความถูกต้อง: primary ของงานบำรุงรักษาต้องเป็น HH:MM

journal.cli.talent.daily.validation.merges = การตรวจสอบความถูกต้อง: merges ของการตรวจทานต้องเป็นอาร์เรย์

journal.cli.talent.daily.validation.observer = การตรวจสอบความถูกต้อง: entities:entity_observer ต้องมีอาร์เรย์ entities

journal.cli.talent.daily.validation.promotions = การตรวจสอบความถูกต้อง: promotions ของการตรวจทานต้องเป็นอาร์เรย์

journal.cli.talent.daily.validation.suggest = การตรวจสอบความถูกต้อง: entities ของคำแนะนำต้องเป็นอาร์เรย์

journal.cli.talent.daily.write.contract = ไม่รองรับข้อตกลงการเขียนข้อมูลรายวันสำหรับ { $talent }

journal.cli.talent.error.list.choice = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ตัวเลือก "{ $value }" ไม่ถูกต้อง (เลือกจาก { $choices })

journal.cli.talent.error.list.unknown = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $arguments }

journal.cli.talent.error.list.value = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag } ต้องมีค่า 1 ค่า

journal.cli.talent.error.log.required = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $arguments }

journal.cli.talent.error.logs.count = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: อาร์กิวเมนต์ { $count_options }: "{ $value }" ไม่ใช่จำนวนเต็มที่ถูกต้อง

journal.cli.talent.error.logs.value = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag } ต้องมีค่า 1 ค่า

journal.cli.talent.error.passages.required = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $arguments }

journal.cli.talent.error.passages.unknown = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $arguments }

journal.cli.talent.error.passages.value = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag } ต้องมีค่า 1 ค่า

journal.cli.talent.error.root.choice = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: อาร์กิวเมนต์ { $subcommand }: ตัวเลือก "{ $value }" ไม่ถูกต้อง (เลือกจาก { $choices })

journal.cli.talent.error.root.encoding = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: อาร์กิวเมนต์ไม่ใช่ { $encoding } ที่ถูกต้อง

journal.cli.talent.error.root.unknown = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $arguments }

journal.cli.talent.error.show.required = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $arguments }

journal.cli.talent.error.show.unknown = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $arguments }

journal.cli.talent.error.show.value = usage: { $syntax }{ $line_break }{ $program }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag } ต้องมีค่า 1 ค่า

journal.cli.talent.facet.malformed = รูปแบบข้อมูลใน { $path } ไม่ถูกต้อง

journal.cli.talent.facet.malformed.line = รูปแบบข้อมูลใน { $path } บรรทัดที่ { $line } ไม่ถูกต้อง

journal.cli.talent.facet.object = การประกาศ facet ไม่ใช่ออบเจ็กต์: { $path }

journal.cli.talent.floor.invalid.budget = ไม่มี { $budget } หรือมีค่าไม่ถูกต้อง

journal.cli.talent.floor.mismatch = { $entries ->
   *[other] จำนวนรายการไม่ตรงกัน: อ่านได้ { $entries } รายการ แต่มี { $sources ->
       *[other] แหล่งข้อมูล { $sources } แหล่ง
    }
}

journal.cli.talent.help.list = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $syntax_continuation_5 }{ $line_break }                        กรองตามประเภทกำหนดการ{ $line_break }{ $syntax_continuation_7 }{ $line_break }                        กรองตามที่มา{ $line_break }{ $indent_2 }{ $disabled_option }{ $gap_12 }รวมพรอมต์ที่ปิดใช้งาน{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }แสดงผลเป็น { $jsonl }

journal.cli.talent.help.log = usage: { $syntax }{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }  { $id }ID เอเจนต์{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }แสดง { $jsonl } ดิบ{ $line_break }{ $indent_2 }{ $full_option }{ $gap_6 }ขยายรายละเอียดเหตุการณ์

journal.cli.talent.help.logs = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }  { $agent }กรองให้เหลือเฉพาะเอเจนต์ที่ระบุ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $syntax_continuation_9 }{ $line_break }                        จำนวนรอบที่จะแสดง (ค่าเริ่มต้น: 20){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }แสดงเฉพาะรอบของวันนี้ที่ระบุ{ $line_break }{ $indent_2 }{ $daily_option }{ $gap_15 }แสดงเฉพาะรอบที่กำหนดให้ทำรายวัน{ $line_break }{ $indent_2 }{ $errors_option }{ $gap_14 }แสดงเฉพาะรอบที่มีข้อผิดพลาด{ $line_break }{ $indent_2 }{ $summary_option }{ $gap_13 }แสดงสรุปแยกตามกลุ่ม

journal.cli.talent.help.passages = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }                           name{ $line_break }{ $line_break }คัดข้อความตามต้นฉบับจากแหล่งข้อมูลที่ talent ของกิจกรรมอ่าน{ $line_break }หากข้อมูลต้นฉบับสั้น จะเก็บทั้งรายการโดยไม่เรียกโมเดล หากยาวกว่า{ $line_break }จะเรียกโมเดลหนึ่งครั้งเพื่อเลือกข้อความที่จะคัด จะไม่เขียนข้อความที่คัดลง{ $line_break }ใน journal และจะบันทึกการใช้โมเดลเหมือนการเรียกครั้งอื่น{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }  { $name }ชื่อ talent ของกิจกรรม เช่น work หรือ conversation{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }แสดงเอกสารข้อความที่คัดเป็น { $json }{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }วันที่ของกิจกรรม{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }facet ของกิจกรรม{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }ID กิจกรรม

journal.cli.talent.help.root = usage: { $syntax }{ $line_break }{ $line_break }ตรวจสอบการกำหนดค่าพรอมต์ของ talent{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $list }แสดงรายการพรอมต์แยกตามกำหนดการ{ $line_break }    { $show }แสดงรายละเอียดของพรอมต์ที่ระบุ{ $line_break }    { $passages }คัดข้อความจากแหล่งข้อมูลของกิจกรรม{ $line_break }    { $logs }แสดงบันทึกการทำงานล่าสุดของ talent{ $line_break }    { $log }แสดงเหตุการณ์ในการทำงานของเอเจนต์หนึ่งรอบ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }แสดงผลแบบละเอียด{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }เปิดบันทึกดีบัก

journal.cli.talent.help.show = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                           name{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }  { $name }ชื่อพรอมต์{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }แสดงผลเป็น { $jsonl }{ $line_break }{ $indent_2 }{ $prompt_option }{ $gap_14 }แสดงบริบทพรอมต์ทั้งหมด (โหมดจำลองการทำงาน){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }วันที่สำหรับบริบทพรอมต์{ $line_break }{ $indent_2 }{ $segment_option }{ $gap_2 }ช่วงสำหรับพรอมต์ที่ทำงานตามช่วง{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }facet สำหรับพรอมต์ที่ใช้หลาย facet{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }ID กิจกรรมสำหรับพรอมต์ที่ทำงานตามกิจกรรม{ $line_break }{ $indent_2 }{ $query_option }{ $gap_10 }ข้อความค้นหาตัวอย่างสำหรับเอเจนต์เครื่องมือ{ $line_break }{ $indent_2 }{ $full_option }{ $gap_16 }แสดงเนื้อหาทั้งหมดโดยไม่ตัดทอน

journal.cli.talent.hook.briefing.date.overflow = วันที่ของสรุปเกินค่าที่รองรับ

journal.cli.talent.hook.briefing.failed = ฮุกเตรียมสรุปตอนเช้าทำงานไม่สำเร็จ: { $error }

journal.cli.talent.hook.budget = คำขอที่เตรียมไว้เกินขีดจำกัดข้อมูลเข้าขั้นต่ำ

journal.cli.talent.hook.daily.lookback = ช่วงย้อนหลังของกำหนดการรายวันอยู่นอกช่วง { $range }

journal.cli.talent.hook.day.invalid = วันที่ไม่ถูกต้องหรืออ่านรูปแบบไม่ได้: "{ $day }"

journal.cli.talent.hook.day.missing = ไม่ได้ระบุวันที่

journal.cli.talent.hook.document.stream = ช่วงนี้ไม่ใช่ช่วงการนำเข้าเอกสาร

journal.cli.talent.hook.entity.minimum = ชุดข้อมูลเอนทิตีของ { $entity } มีอย่างน้อย { $count } อักขระ รองรับได้สูงสุด { $maximum } อักขระ

journal.cli.talent.hook.entity.name = ไม่ได้ระบุชื่อเอนทิตี

journal.cli.talent.hook.entity.size = ชุดข้อมูลเอนทิตีของ { $entity } มี { $count } อักขระ รองรับได้สูงสุด { $maximum } อักขระ

journal.cli.talent.hook.facet.missing = ไม่ได้ระบุ facet

journal.cli.talent.hook.facet.read = อ่าน facet { $facet } ไม่ได้: { $error }

journal.cli.talent.hook.facets.list = แสดงรายการ facet ไม่ได้: { $error }

journal.cli.talent.hook.facts.size = บริบทข้อเท็จจริงของเอนทิตีมี { $count } อักขระ รองรับได้สูงสุด { $maximum } อักขระ

journal.cli.talent.hook.failure = ฮุก { $phase } "{ $stage }" สำหรับ talent "{ $talent }": { $detail }

journal.cli.talent.hook.identities.read = อ่านข้อมูลระบุตัวตนของเอนทิตีไม่ได้: { $error }

journal.cli.talent.hook.identity.object = ข้อมูลระบุตัวตนของเอนทิตีไม่ใช่ออบเจ็กต์: { $path }

journal.cli.talent.hook.lookup.control = ส่วนประกอบของพาธ "{ $candidate }" ไม่ถูกต้อง: ชื่อมีอักขระควบคุม

journal.cli.talent.hook.lookup.dotcomponent = ส่วนประกอบของพาธ "{ $candidate }" ไม่ถูกต้อง: ใช้ { $dot } และ { $parent } เป็นชื่อไม่ได้

journal.cli.talent.hook.lookup.empty = ส่วนประกอบของพาธ "{ $candidate }" ไม่ถูกต้อง: ชื่อว่าง

journal.cli.talent.hook.lookup.kind = { $path } ไม่ใช่ไดเรกทอรี ({ $kind })

journal.cli.talent.hook.lookup.layout = โครงสร้างแบบตรงต้องใช้สตรีมข้อมูล "{ $default_stream }" แต่พบ { $stream }

journal.cli.talent.hook.lookup.rootorprefix = ส่วนประกอบของพาธ "{ $candidate }" ไม่ถูกต้อง: ชื่อต้องเป็นส่วนประกอบสัมพัทธ์เพียงส่วนเดียว

journal.cli.talent.hook.lookup.separator = ส่วนประกอบของพาธ "{ $candidate }" ไม่ถูกต้อง: ชื่อมีตัวคั่นพาธ

journal.cli.talent.hook.possible.no.prompt = talent นี้ไม่มีพรอมต์

journal.cli.talent.hook.resolution.absent = การจับคู่ { $ambiguity } ที่แก้แล้วระบุเอนทิตี { $entity } ซึ่งไม่อยู่ในการเรียกแก้ไขครั้งนี้

journal.cli.talent.hook.resolution.hidden = การจับคู่ { $ambiguity } ที่แก้แล้วระบุเอนทิตี { $entity } ที่ซ่อนอยู่

journal.cli.talent.hook.review.changed = ข้อมูลสำหรับตรวจทานเปลี่ยนระหว่างเตรียม

journal.cli.talent.hook.stream.layout = โครงสร้างแบบตรงต้องใช้สตรีมข้อมูล "{ $default_stream }" แต่พบ "{ $stream }"

journal.cli.talent.hook.suggest.size = บริบทคำแนะนำของเอนทิตีมี { $count } อักขระ รองรับได้สูงสุด { $maximum } อักขระ

journal.cli.talent.hook.suggestions.array = JSON ของคำแนะนำไม่มีอาร์เรย์ { $entities }

journal.cli.talent.hook.suggestions.json = JSON ของคำแนะนำใน { $path } ไม่ถูกต้อง: { $error }

journal.cli.talent.hook.suggestions.missing = ไม่พบไฟล์ผลลัพธ์คำแนะนำ: { $path }

journal.cli.talent.hook.sunday = วันที่ { $day } ที่ขอไม่ใช่วันอาทิตย์

journal.cli.talent.hook.transcript.bytes = ไบต์ของข้อความถอดเสียงไม่ใช่ UTF-8 ที่ถูกต้อง

journal.cli.talent.hook.transcript.read = อ่านข้อความถอดเสียง { $file } ไม่ได้: { $error }

journal.cli.talent.hook.transcript.utf8 = ข้อความถอดเสียง { $file } ไม่อยู่ในรูปแบบ UTF-8: { $error }

journal.cli.talent.hook.week.incomplete = สัปดาห์ที่สิ้นสุดวันที่ { $end } ยังไม่จบก่อนวันนี้ { $today }

journal.cli.talent.last.age = { $age } ที่แล้ว

journal.cli.talent.last.age.duration = { $age } ที่แล้ว ({ $duration })

journal.cli.talent.list.empty = ไม่พบพรอมต์ที่ตรงกับตัวกรอง

journal.cli.talent.list.group.activity = ตามกิจกรรม:

journal.cli.talent.list.group.cadence = ตามรอบ:

journal.cli.talent.list.group.daily = รายวัน:

journal.cli.talent.list.group.segment = ตามช่วง:

journal.cli.talent.list.group.unscheduled = ไม่มีกำหนดการ:

journal.cli.talent.list.group.weekly = รายสัปดาห์:

journal.cli.talent.list.header.last = รอบล่าสุด

journal.cli.talent.list.header.name = ชื่อ

journal.cli.talent.list.header.tags = แท็ก

journal.cli.talent.list.header.title = ชื่อเรื่อง

journal.cli.talent.list.tag.disabled = ปิดใช้งาน

journal.cli.talent.list.tag.fail = ไม่ผ่าน

journal.cli.talent.list.visible = { $count ->
   *[other] พรอมต์ { $count } รายการ (ซ่อนรายการที่ปิดใช้งาน { $hidden } รายการ ใช้ { $disabled_flag })
}

journal.cli.talent.log.event.thinking = คิด

journal.cli.talent.log.event.tool = เครื่องมือ

journal.cli.talent.log.event.updated = อัปเดตแล้ว

journal.cli.talent.log.missing = ไม่พบรอบการทำงานของ talent: { $run }

journal.cli.talent.log.tokens = { $result } [เข้า { $input }/ออก { $output }]

journal.cli.talent.logs.day.invalid = รูปแบบ { $day_flag } ไม่ถูกต้อง: { $day } ต้องเป็น { $day_format }

journal.cli.talent.logs.total = รวม

journal.cli.talent.outcome.facet.write = FacetEntityWriteError: { $error }

journal.cli.talent.outcome.object = ผลลัพธ์ไม่ใช่ออบเจ็กต์ JSON

journal.cli.talent.outcome.observation.write = ObservationWriteError: { $error }

journal.cli.talent.outcome.observer.entities = entities ไม่ใช่รายการ

journal.cli.talent.outcome.observer.parse = อ่านผลลัพธ์ในรูปแบบ JSON ไม่ได้

journal.cli.talent.outcome.review.arrays = ผลลัพธ์ขาดอาร์เรย์ที่ต้องมี

journal.cli.talent.outcome.review.candidate = EntityReviewCandidateError: { $error }

journal.cli.talent.outcome.review.parse = JSON ไม่ถูกต้อง

journal.cli.talent.passages.generate = ส่งข้อความที่คัดจากแหล่งข้อมูลไปถึง generate ไม่ได้: { $error }

journal.cli.talent.passages.generate.missing = ส่งข้อความที่คัดจากแหล่งข้อมูลไปถึง generate ไม่ได้: ไม่พบไฟล์โปรแกรมคู่กัน { $path }

journal.cli.talent.passages.generate.parent = ส่งข้อความที่คัดจากแหล่งข้อมูลไปถึง generate ไม่ได้: ไฟล์โปรแกรมปัจจุบันไม่มีไดเรกทอรีระดับบน

journal.cli.talent.passages.incomplete = ข้อมูลต้นฉบับบางหน่วยไม่มีข้อความที่คัด ดูผลของแต่ละหน่วย

journal.cli.talent.passages.unavailable = ไม่มีข้อความที่คัดจากแหล่งข้อมูล: { $detail }

journal.cli.talent.passages.unit.failed = # หน่วยที่ { $index } · { $kind } · ไม่มีข้อความที่คัด: { $reason }

journal.cli.talent.passages.unit.failed.time = # หน่วยที่ { $index } · { $kind } · { $time } · ไม่มีข้อความที่คัด: { $reason }

journal.cli.talent.passages.unit.not.attempted = # หน่วยที่ { $index } · { $kind } · ยังไม่ได้ลอง

journal.cli.talent.passages.unit.not.attempted.time = # หน่วยที่ { $index } · { $kind } · { $time } · ยังไม่ได้ลอง

journal.cli.talent.passages.unit.passages = { $count ->
   *[other] # หน่วยที่ { $index } · { $kind } · ข้อความที่คัด { $count } ตอน
}

journal.cli.talent.passages.unit.passages.time = { $count ->
   *[other] # หน่วยที่ { $index } · { $kind } · { $time } · ข้อความที่คัด { $count } ตอน
}

journal.cli.talent.passages.verbatim = ข้อความตามต้นฉบับ:

journal.cli.talent.path.absolute = พาธของ journal ต้องเป็นพาธสัมพัทธ์

journal.cli.talent.path.backslash = พาธของ journal ต้องใช้เครื่องหมายทับ /

journal.cli.talent.path.component = พาธของ journal มีส่วนประกอบที่ไม่ถูกต้อง

journal.cli.talent.path.day = วันที่ต้องอยู่ในรูปแบบ { $day_format }

journal.cli.talent.path.empty = พาธของ journal ต้องมีค่า

journal.cli.talent.path.escape = { $relative } อยู่นอกไดเรกทอรีรากของ journal (พาธจริงคือ { $path })

journal.cli.talent.path.unreadable = อ่านพาธของ journal ไม่ได้

journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout = การกำหนดค่า "{ $name }" ระบุ { $timeout } ไม่ถูกต้อง

journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt = การกำหนดค่าไม่ถูกต้อง: ต้องมี { $type }, { $day } หรือ { $prompt }

journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day = การกำหนดค่าไม่ถูกต้อง: { $segment } หรือ { $span } ต้องใช้ { $day }

journal.cli.talent.prepare.invalid.talent.type.kind = talent ประเภท "{ $kind }" ไม่ถูกต้อง

journal.cli.talent.prepare.memory.incomplete = บริบทความทรงจำส่วนตัวไม่ครบ

journal.cli.talent.prepare.request.field.field.is.retired = เลิกใช้ฟิลด์ "{ $field }" ในคำขอแล้ว

journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed = คำขอตั้งค่า "{ $field }" ของ talent "{ $name }" แทนค่าเดิมไม่ได้ ({ $declared } != { $requested })

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed = คำขอตั้งค่า "{ $field }" แทนค่าเดิมไม่ได้ ตั้งค่าผู้ให้บริการและโมเดลสำหรับการคิดได้ในหน้าการคิดเท่านั้น

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget = คำขอตั้งค่า "{ $field }" แทนค่าเดิมไม่ได้ ขีดจำกัดกำหนดไว้เฉพาะแต่ละ talent

journal.cli.talent.prepare.segment.missing = { $count ->
   *[other] ไม่พบไดเรกทอรีของช่วง: { $segments }
}

journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter = talent "{ $name }" ระบุ "{ $field }" ในข้อมูลส่วนหัว ตั้งค่าผู้ให้บริการและโมเดลสำหรับการคิดได้ในหน้าการคิดเท่านั้น

journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter = talent "{ $name }" ระบุ { $outbound_approval } ในข้อมูลส่วนหัว ฟิลด์นี้ใช้ได้เฉพาะในการกำหนดค่าเริ่มทำงานและต้องไม่มาจากนิยาม talent

journal.cli.talent.prepare.talent.name.not.found = ไม่พบ talent "{ $name }"

journal.cli.talent.prepare.talent.request.missing.name = คำขอของ talent ไม่ระบุชื่อ

journal.cli.talent.preview.all.lines = (ใช้ { $full_flag } เพื่อดูทั้งหมด { $count } บรรทัด)

journal.cli.talent.preview.banner = ตัวอย่างสิ่งที่ talent นี้จะส่ง ประกอบพรอมต์แบบเดียวกับการทำงานจริงโดยไม่เรียกโมเดล

journal.cli.talent.preview.effective = พรอมต์ที่จะใช้สำหรับ: { $talent }

journal.cli.talent.preview.empty = (ว่าง)

journal.cli.talent.preview.instruction = คำสั่ง

journal.cli.talent.preview.no.day = ไม่ได้ระบุวันที่ ตัวอย่างนี้จึงไม่มีช่วงของวันใด ใช้ { $day_flag } { $day_format } เพื่อรวมช่วงของวันนั้น

journal.cli.talent.preview.omitted = { $count ->
   *[other] ... (ละไว้ { $count } บรรทัด)
}

journal.cli.talent.preview.omitted.legacy = ... (ละไว้ { $count } บรรทัด)

journal.cli.talent.preview.prestep = ประกอบพรอมต์ตัวอย่างสำหรับ talent นี้ไม่ได้: ขั้นตอนเตรียมที่จำเป็นไม่พร้อมใช้งาน

journal.cli.talent.preview.recovery.choose.a.completed.owner.activity.not.an.anticipated.or.cogi = เลือกกิจกรรมของเจ้าของที่เสร็จแล้ว ห้ามเลือกข้อมูลประเภท anticipated หรือ cogitate

journal.cli.talent.preview.recovery.choose.a.talent.configured.for.this.activity.kind = เลือก talent ที่กำหนดค่าสำหรับกิจกรรมประเภทนี้

journal.cli.talent.preview.recovery.choose.a.talent.that.loads.its.activity.s.sources = เลือก talent ที่โหลดแหล่งข้อมูลของกิจกรรม

journal.cli.talent.preview.recovery.choose.a.talent.that.reads.its.activity.source.without.a.pre = เลือก talent ที่อ่านแหล่งข้อมูลของกิจกรรมโดยไม่มีขั้นตอนเตรียม

journal.cli.talent.preview.recovery.choose.a.talent.whose.required.pre.step.is.available.in.the = เลือก talent ที่มีขั้นตอนเตรียมที่จำเป็นในรันไทม์เนทีฟ

journal.cli.talent.preview.recovery.choose.a.talent.whose.schedule.is.activity = เลือก talent ที่มีกำหนดการเป็น { $schedule }

journal.cli.talent.preview.recovery.choose.an.activity.id.stored.in.the.requested.day.and.facet = เลือก ID กิจกรรมที่เก็บไว้ในวันที่และ facet ที่ขอ

journal.cli.talent.preview.recovery.choose.an.activity.with.at.least.one.recorded.segment = เลือกกิจกรรมที่มีช่วงอย่างน้อยหนึ่งช่วง

journal.cli.talent.preview.recovery.choose.either.activity.or.segment.not.both = เลือกใช้ { $activity_flag } หรือ { $segment_flag } อย่างใดอย่างหนึ่ง ห้ามใช้ทั้งคู่

journal.cli.talent.preview.recovery.correct.the.activity.preview.input.then.retry.detail = แก้ไขข้อมูลที่ใช้ดูตัวอย่างกิจกรรม แล้วลองอีกครั้ง: { $detail }

journal.cli.talent.preview.recovery.correct.the.talent.configuration.detail = แก้ไขการกำหนดค่าของ talent: { $detail }

journal.cli.talent.preview.recovery.make.the.selected.activity.and.talent.eligible.then.retry = ทำให้กิจกรรมและ talent ที่เลือกเข้าเกณฑ์ แล้วลองอีกครั้ง

journal.cli.talent.preview.recovery.make.the.selected.talent.eligible.then.retry = ทำให้ talent ที่เลือกเข้าเกณฑ์ แล้วลองอีกครั้ง

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.facet.name.and.activity.id = ระบุ { $day_flag } { $yyyymmdd }, { $facet_flag } { $name } และ { $activity_flag } ID

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.with.activity = ระบุ { $day_flag } { $yyyymmdd } ร่วมกับ { $activity_flag }

journal.cli.talent.preview.recovery.pass.facet.name.with.activity = ระบุ { $facet_flag } { $name } ร่วมกับ { $activity_flag }

journal.cli.talent.preview.recovery.remove.duplicate.records.with.this.id.in.the.requested.day.a = ลบรายการข้อมูลที่มี ID นี้ซ้ำกันในวันที่และ facet ที่ขอ

journal.cli.talent.preview.recovery.repair.the.activity.span.so.every.segment.is.a.non.empty.str = แก้ไขช่วงเวลาของกิจกรรมให้แต่ละช่วงเป็นสตริงที่มีค่า

journal.cli.talent.preview.recovery.restore.a.readable.activity.record.file.then.retry.detail = กู้คืนไฟล์รายการข้อมูลกิจกรรมที่อ่านได้ แล้วลองอีกครั้ง: { $detail }

journal.cli.talent.preview.recovery.restore.a.readable.segment.directory.then.retry.detail = กู้คืนไดเรกทอรีของช่วงที่อ่านได้ แล้วลองอีกครั้ง: { $detail }

journal.cli.talent.preview.recovery.restore.readable.segment.directories.then.retry.detail = กู้คืนไดเรกทอรีของช่วงที่อ่านได้ แล้วลองอีกครั้ง: { $detail }

journal.cli.talent.preview.recovery.restore.the.selected.activity.segment.then.retry = กู้คืนช่วงกิจกรรมที่เลือก แล้วลองอีกครั้ง

journal.cli.talent.preview.skipped = talent นี้จะไม่ทำงาน: { $reason }

journal.cli.talent.show.body = เนื้อหา:

journal.cli.talent.show.body.lines = { $count ->
   *[other] { $count } บรรทัด
}

journal.cli.talent.show.hook = พรอมต์ "{ $talent }" เป็นพรอมต์ของฮุกและเรียกใช้โดยตรงไม่ได้

journal.cli.talent.show.missing = ไม่พบพรอมต์: { $talent }

journal.cli.talent.show.missing.path = ไม่พบพรอมต์: { $talent }{ $line_break }  ค้นหาที่: { $path }

journal.cli.talent.show.variables = ตัวแปร:

journal.cli.talent.startup.executable = talent ทำงานไม่สำเร็จ: ตรวจสอบไฟล์โปรแกรมปัจจุบันไม่ได้: { $error }

journal.cli.talent.startup.package = talent ทำงานไม่สำเร็จ: ไม่พบแพ็กเกจ { $package } ที่ติดตั้ง

journal.cli.talent.work.duration = ระยะเวลาของแหล่งข้อมูล Work ไม่ถูกต้อง: { $error }

journal.cli.talent.work.duration.range = ระยะเวลาของแหล่งข้อมูล Work อยู่นอกช่วง

journal.cli.talent.work.interval = ช่วงเวลาของแหล่งข้อมูล Work ไม่ถูกต้อง: { $error }

journal.cli.talent.work.interval.range = ช่วงเวลาของแหล่งข้อมูล Work อยู่นอกช่วง

journal.cli.talent.work.key = ช่วงจากแหล่งข้อมูล Work ไม่ถูกต้อง: { $segment }

journal.cli.talent.work.read = อ่านผลลัพธ์ของช่วง Work ไม่ได้: { $error }

journal.cli.talent.work.unavailable = ช่วงจากแหล่งข้อมูล Work ไม่พร้อมใช้งาน: { $day }/{ $segment }

journal.cli.top.crashed.attempts = { $name } (ลองไปแล้ว { $attempts } ครั้ง)

journal.cli.top.crashed.crashed = { $name } (หยุดทำงาน ลองไปแล้ว { $attempts } ครั้ง)

journal.cli.top.crashed.heading.attention = บริการที่ต้องตรวจสอบ:

journal.cli.top.crashed.heading.crashed = หยุดทำงาน:

journal.cli.top.crashed.retrying = { $name } (กำลังลองอีกครั้ง ลองไปแล้ว { $attempts } ครั้ง)

journal.cli.top.error.apply = ใช้การตั้งค่าเทอร์มินัลไม่สำเร็จ: { $detail }

journal.cli.top.error.journal.config = การกำหนดค่า journal: { $detail }

journal.cli.top.error.screen = เข้าสู่หน้าจอสำรองของเทอร์มินัลไม่สำเร็จ: { $detail }

journal.cli.top.error.stdin.not.tty = stdin ไม่ใช่เทอร์มินัล

journal.cli.top.error.stdout.not.tty = stdout ไม่ใช่เทอร์มินัล

journal.cli.top.error.terminal = เทอร์มินัลทำงานไม่สำเร็จ: { $detail }

journal.cli.top.error.transport = การรับส่งข้อมูลล้มเหลว: { $detail }

journal.cli.top.error.width = อ่านความกว้างเทอร์มินัลไม่สำเร็จ: { $detail }

journal.cli.top.error.width.unavailable = อ่านความกว้างของเทอร์มินัลไม่ได้

journal.cli.top.footer.empty = q: ออก

journal.cli.top.footer.multi = ↑/↓: เลื่อน  q: ออก


journal.cli.top.header.last.log = บันทึกล่าสุด

journal.cli.top.header.mb = MB

journal.cli.top.header.percent = %

journal.cli.top.header.pid = PID

journal.cli.top.header.runtime = เวลาทำงาน

journal.cli.top.header.service = บริการ

journal.cli.top.header.task = งาน

journal.cli.top.header.uptime = เวลาที่เปิดทำงาน

journal.cli.top.malformed.events = เหตุการณ์ผิดรูปแบบ: { $count } ({ $reason })

journal.cli.top.observe.describe = describe

journal.cli.top.observe.idle = [ไม่ได้ใช้งาน]

journal.cli.top.observe.idle.locked = [ไม่ได้ใช้งาน] ล็อกอยู่

journal.cli.top.observe.live.badge = [กำลังบันทึก]

journal.cli.top.observe.recent = ล่าสุด: { $segments }

journal.cli.top.observe.screencast = การบันทึกหน้าจอ { $elapsed }

journal.cli.top.observe.tmux.badge = [TMUX]

journal.cli.top.observe.tmux.captures = { $quantity ->
   *[other] { $count } เฟรม
}

journal.cli.top.observe.transcribe = transcribe

journal.cli.top.observe.voice = เสียงพูด { $hits }

journal.cli.top.queued = ในคิว: { $commands }

journal.cli.top.reconnecting = (กำลังเชื่อมต่ออีกครั้ง)

journal.cli.top.section.observe = การรับข้อมูล

journal.cli.top.section.think = การคิด

journal.cli.top.section.thinking.health = สถานะการคิด

journal.cli.top.task.status.failed = ล้มเหลว

journal.cli.top.task.status.gone = หายไป

journal.cli.top.task.status.ok = ผ่าน

journal.cli.top.think.agents = { $total_quantity ->
   *[other] { $completed }/{ $total } รอบ
}

journal.cli.top.think.last.failed = ล้มเหลว { $failed }

journal.cli.top.think.last.prefix = ล่าสุด: สำเร็จ { $success }

journal.cli.top.think.segments = ช่วง { $completed }/{ $total }

journal.cli.top.thinking.checking = (กำลังตรวจสอบ)

journal.cli.top.thinking.unavailable = (ไม่มีข้อมูลสถานะ)

journal.cli.top.title = ตัวจัดการกิจกรรม solstone

journal.cli.top.unknown = ไม่ทราบ

journal.cli.top.waiting.services = (กำลังรอบริการ)

journal.cli.top.waiting.status = (กำลังรอสถานะ)

journal.cli.top.waiting.think = (กำลังรอการคิด)

journal.cli.maintenance.backup.prune.skipped.reason = ล้างข้อมูลสำรอง: ข้าม { $reason_field }{ $reason }

journal.cli.maintenance.backup.taken.over = สำรองข้อมูล: journal ของคุณอีกชุดรับหน้าที่ดูแลข้อมูลสำรองที่เข้ารหัสแล้ว ที่นี่จึงปิดอยู่ ขอความช่วยเหลือก่อนตั้งค่าข้อมูลสำรองอีกครั้ง: { $support_link }

journal.cli.offload.stopped.binding.invalid = หยุดการย้ายออกจากเครื่อง: การเชื่อมโยง journal กับข้อมูลสำรองที่เข้ารหัสถูกปฏิเสธ

journal.cli.offload.stopped.binding.superseded = หยุดการย้ายออกจากเครื่อง: journal อีกสำเนาหนึ่งรับช่วงข้อมูลสำรองที่เข้ารหัสไปแล้ว

journal.cli.offload.stopped.broker.error = หยุดการย้ายออกจากเครื่อง: บริการสำรองข้อมูลที่ดำเนินการโดย { $company } ทำตามคำขอไม่สำเร็จ

journal.cli.offload.stopped.broker.unreachable = หยุดการย้ายออกจากเครื่อง: เชื่อมต่อกับบริการสำรองข้อมูลที่ดำเนินการโดย { $company } ไม่ได้


journal.cli.depict.input.kind = ไม่ใช่รูปภาพ: { $path } ไม่มีการเปลี่ยนแปลง เลือกไฟล์รูปภาพแทน

journal.cli.describe.input.kind = ไม่ใช่การบันทึกหน้าจอหรือรูปภาพ: { $path } ไม่มีการเปลี่ยนแปลง เลือกไฟล์วิดีโอหรือรูปภาพแทน

journal.cli.segment.help.move.limits = ไฟล์ที่บันทึกไว้ซึ่งต้นฉบับย้ายไปเก็บในข้อมูลสำรองแล้ว จะย้ายไม่ได้จนกว่าจะนำต้นฉบับกลับมา ให้รัน `{ $command }` พร้อมวันที่ของไฟล์ก่อน ส่วน glow ย้ายไปตำแหน่งใหม่ไม่ได้ ย้ายกลับได้เฉพาะตำแหน่งเดิม

journal.cli.segment.move.held.changed = มีไฟล์ที่บันทึกไว้อีกไฟล์เข้ามาต่อจากไฟล์นี้ขณะเริ่มย้าย หรือไฟล์ถัดไปย้ายไปแล้ว ไม่มีการเปลี่ยนแปลง รันคำสั่งเดิมอีกครั้ง

journal.cli.segment.move.held.destination = ข้อมูลสำรองของคุณยังเก็บต้นฉบับที่ย้ายออกจากไฟล์ที่บันทึกไว้ที่ { $path } จึงย้ายอะไรไปที่นั่นไม่ได้ ไม่มีการเปลี่ยนแปลง เลือกวันหรือเวลาอื่น หากกำลังย้ายไฟล์ที่บันทึกไว้กลับมาที่นี่ ให้ขอความช่วยเหลือก่อน และคงข้อมูลสำรองไว้ตามเดิมจนกว่าจะถึงตอนนั้น อย่าปิดหรือเปลี่ยนปลายทาง

journal.cli.segment.move.held.source = ต้นฉบับบางส่วนของ { $path } ย้ายออกจากเครื่องไปเก็บในข้อมูลสำรองแล้ว การย้ายไฟล์นี้จะทำให้ขาดการเชื่อมโยงกับต้นฉบับเหล่านั้น ไม่มีการเปลี่ยนแปลง หากต้องการนำต้นฉบับของวันนั้นกลับมา ให้รัน `{ $command } { $day }` แล้วจึงย้ายไฟล์

journal.cli.segment.move.held.unknown = รายการข้อมูลที่ระบุว่ามีอะไรอยู่ในข้อมูลสำรองของวันที่ { $day } หายไปบางส่วนหรืออ่านไม่ได้ journal ของคุณจึงตรวจสอบไม่ได้ว่าย้ายไฟล์นี้ได้อย่างปลอดภัยหรือไม่ ไม่มีการเปลี่ยนแปลง ขอความช่วยเหลือสำหรับรายการนี้ และคงข้อมูลสำรองไว้ตามเดิมจนกว่าจะถึงตอนนั้น อย่าปิดหรือเปลี่ยนปลายทาง

journal.cli.segment.relocation.glow = รายการนี้คือ glow และ glow ย้ายไปตำแหน่งใหม่ไม่ได้ ย้ายกลับได้เฉพาะตำแหน่งเดิมเท่านั้น ไม่มีการเปลี่ยนแปลง

journal.cli.segment.relocation.successor = ไฟล์ที่บันทึกไว้ถัดไปไม่ได้ต่อจากไฟล์นี้แล้ว จึงคงไฟล์ถัดไปไว้ตามเดิม

journal.cli.offload.stopped.hosted.entitlement.inactive.v2 = หยุดการย้ายออกจากเครื่อง: ยังไม่ได้เปิดใช้งานข้อมูลสำรองที่เข้ารหัสในหน้าบริการ

journal.cli.talent.hook.week.arguments = ใช้ think --weekly พร้อมวันที่ --day เพียงวันเดียว

journal.cli.talent.hook.week.changed = วันแรกของสัปดาห์เปลี่ยนไป ตรวจสอบประเทศในการตั้งค่าก่อนรันงานรายสัปดาห์อีกครั้ง

journal.cli.talent.hook.week.repair = การแก้ไขรายสัปดาห์นี้ไม่ได้รอดำเนินการแล้ว ตรวจสอบหน้าที่บันทึกไว้ ก่อนขอแก้ไขอีกครั้ง

journal.cli.talent.hook.week.start = { $day } ไม่ใช่วันแรกของสัปดาห์ ใช้ { $start } เป็นวันแรก หรือตรวจสอบประเทศในการตั้งค่า

journal.cli.talent.hook.week.unreadable = journal ตรวจสอบสัปดาห์ที่บันทึกไว้สำหรับ { $day } ไม่ได้ ตรวจสอบไฟล์ใน reflections/weekly ก่อนลองอีกครั้ง

journal.cli.talent.hook.week.wait = journal อัปเดตสัปดาห์ที่เริ่มวันที่ { $day } ไม่ได้ ตรวจสอบหน้าที่บันทึกไว้และการแก้ไขที่รอดำเนินการอยู่ ก่อนลองอีกครั้ง
