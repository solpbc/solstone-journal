journal.cli.backup.config.canonical.recovery.characters = คีย์กู้คืนในรูปแบบมาตรฐานมีอักขระ { $Crockford } ที่ใช้ไม่ได้

journal.cli.backup.config.canonical.recovery.length = คีย์กู้คืนในรูปแบบมาตรฐานต้องมีอักขระ 64 ตัวพอดี

journal.cli.backup.config.entropy = สร้างคีย์สำรองข้อมูลไม่ได้

journal.cli.backup.config.hosted.delete = ลบรายละเอียดที่บันทึกไว้ของข้อมูลสำรองที่เข้ารหัสของคุณไม่ได้

journal.cli.backup.config.hosted.read = อ่านรายละเอียดที่บันทึกไว้ของข้อมูลสำรองที่เข้ารหัสของคุณไม่ได้

journal.cli.backup.config.hosted.write = บันทึกรายละเอียดของข้อมูลสำรองที่เข้ารหัสของคุณไม่ได้

journal.cli.backup.config.invalid.destination.shape = ปลายทางของข้อมูลสำรองต้องเป็นออบเจ็กต์ { $JSON }

journal.cli.backup.config.invalid.mode = โหมดสำรองข้อมูลต้องเป็น { $byo } หรือ { $operated }

journal.cli.backup.config.invalid.offload.bytes = ค่าไบต์สำหรับการย้ายข้อมูลออกจากเครื่องไปยังข้อมูลสำรองต้องเป็นจำนวนเต็มบวกหรือ null

journal.cli.backup.config.invalid.offload.enabled = ค่าเปิดใช้การย้ายข้อมูลออกจากเครื่องไปยังข้อมูลสำรองต้องเป็นบูลีน

journal.cli.backup.config.invalid.offload.shape = การย้ายข้อมูลออกจากเครื่องไปยังข้อมูลสำรองต้องมี { $enabled }, { $budget_bytes }, { $floor_bytes }

journal.cli.backup.config.invalid.offload.status = สถานะการย้ายข้อมูลออกจากเครื่องไปยังข้อมูลสำรองต้องเป็น { $ok_value }, { $skipped_value }, { $stalled_value } หรือ { $error_value }

journal.cli.backup.config.invalid.restore.counters = ค่าตัวนับการกู้คืนข้อมูลสำรองต้องเป็นจำนวนเต็มที่ไม่ติดลบ

journal.cli.backup.config.invalid.restore.scope = ขอบเขตการกู้คืนข้อมูลสำรองต้องเป็น { $day_value }, { $all_value } หรือ { $journal_value }

journal.cli.backup.config.invalid.restore.status = สถานะการกู้คืนข้อมูลสำรองต้องเป็น { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value } หรือ { $error_value }

journal.cli.backup.config.invalid.retention.shape = การเก็บรักษาข้อมูลสำรองต้องมี { $hourly }, { $daily }, { $weekly }, { $monthly }

journal.cli.backup.config.invalid.retention.value = ค่าการเก็บรักษาข้อมูลสำรองต้องเป็นจำนวนเต็มที่ไม่ติดลบ

journal.cli.backup.config.invalid.verification.status = สถานะการตรวจสอบข้อมูลสำรองต้องเป็น { $ok_value }, { $skipped_value } หรือ { $error_value }

journal.cli.backup.config.lock.timeout = ล็อก { $path } ไม่ได้ภายใน { $seconds } วินาที

journal.cli.backup.config.missing.credential = ขาดข้อมูลยืนยันตัวตนสำหรับการสำรองข้อมูล: { $key }

journal.cli.backup.config.recovery.parse = หลังตัดส่วนเกินออก คีย์กู้คืนต้องมีอักขระ { $Crockford } 64 ตัวพอดี

journal.cli.backup.config.stored.keys = หากมีคีย์สำรองข้อมูล คีย์ต้องเป็นสตริง

journal.cli.backup.config.teardown.recovery.corrupt = บันทึกการปิดและลบข้อมูลสำรองของคุณเสียหายหรือไม่ถูกต้อง

journal.cli.backup.config.teardown.recovery.delete = ลบบันทึกการปิดและลบข้อมูลสำรองของคุณไม่ได้

journal.cli.backup.config.teardown.recovery.read = อ่านบันทึกการปิดและลบข้อมูลสำรองของคุณไม่ได้

journal.cli.backup.config.teardown.recovery.write = บันทึกข้อมูลการปิดและลบข้อมูลสำรองของคุณไม่ได้

journal.cli.backup.config.unsupported.backend = ไม่รองรับแบ็กเอนด์สำรองข้อมูล

journal.cli.backup.destination.backend.prefix = คลังข้อมูลสำรองต้องขึ้นต้นด้วย { $backend }: (เช่น { $example })

journal.cli.backup.destination.hosted = { $company } ดูแลพื้นที่เก็บข้อมูลสำรองของคุณ จึงไม่มีปลายทางให้เปลี่ยนที่นี่ จัดการได้ที่หน้าบริการ

journal.cli.backup.destination.refused.auth.failed = ปลายทางไม่ยอมรับข้อมูลยืนยันตัวตน ไม่มีการบันทึกข้อมูล

journal.cli.backup.destination.refused.bucket.not.found = ข้อมูลยืนยันตัวตนนี้ใช้เปิดบักเก็ตชื่อนั้นไม่ได้ ตรวจชื่อบักเก็ตในคลังข้อมูลสำรอง ไม่มีการบันทึกข้อมูล

journal.cli.backup.destination.refused.locked = ข้อมูลสำรองที่ปลายทางกำลังใช้งานอยู่ รอสักครู่แล้วลองอีกครั้ง ไม่มีการบันทึกข้อมูล

journal.cli.backup.destination.refused.other = เปิดปลายทางไม่ได้ ตรวจสอบคลังข้อมูลสำรองและข้อมูลยืนยันตัวตน แล้วลองอีกครั้ง ไม่มีการบันทึกข้อมูล

journal.cli.backup.destination.refused.repo.missing = ไม่พบข้อมูลสำรองที่ปลายทางเมื่อใช้ข้อมูลยืนยันตัวตนนี้ ไม่มีการบันทึกข้อมูล

journal.cli.backup.destination.refused.repository.key.refused = ปลายทางมีข้อมูลสำรองที่คีย์กู้คืนของคุณเปิดไม่ได้ เลือกปลายทางอื่น ไม่มีการบันทึกข้อมูล

journal.cli.backup.destination.refused.timeout = ปลายทางตอบกลับไม่ทันเวลา ตรวจสอบคลังข้อมูลสำรองและข้อมูลยืนยันตัวตน แล้วลองอีกครั้ง ไม่มีการบันทึกข้อมูล

journal.cli.backup.destination.setup.failed = ตั้งค่าการสำรองข้อมูลที่ปลายทางไม่ได้ ({ $reason }) ไม่มีการบันทึกข้อมูล

journal.cli.backup.destination.switch.confirm = หากต้องการเปลี่ยน ให้รันอีกครั้งพร้อม { $confirm_new_repository_flag }

journal.cli.backup.destination.switch.lead = นี่เป็นคนละคลัง ข้อมูลสำรองเดิมยังอยู่ที่เดิมโดยไม่มีการเปลี่ยนแปลง journal ของคุณจะไม่สำรองไปยังคลังใหม่นั้นหรือกู้คืนจากคลังใหม่นั้น

journal.cli.backup.enable.complete = เปิดใช้การสำรองข้อมูลแล้ว

journal.cli.backup.enable.complete.key = เปิดใช้การสำรองข้อมูลแล้ว คีย์กู้คืนของคุณ:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = คีย์กู้คืนของคุณ (จดไว้ เพราะเป็นวิธีเดียวในการกู้คืน):{ $line_break }{ $key_grid }{ $line_break }ยืนยันโดยส่งคีย์กลับผ่านไปป์: { $command_enable }

journal.cli.backup.enable.destination.required = ตั้งปลายทางก่อน: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = คีย์กู้คืนไม่ตรงกัน

journal.cli.backup.enable.repository.missing = ไม่พบคลังข้อมูลสำรอง ให้ตั้งคลังไว้ก่อนหรือกำหนด { $recovery_setting } ในการตั้งค่า

journal.cli.backup.error = ข้อผิดพลาด: { $message }

journal.cli.backup.help.destination = usage: { $syntax }

journal.cli.backup.help.offload = usage: { $syntax }

journal.cli.backup.help.recovery.key = usage: { $syntax }

journal.cli.backup.help.root = usage: { $syntax }

journal.cli.backup.hosted.field = ขาด { $name }

journal.cli.backup.init.code = สร้างคลังข้อมูลสำรองไม่สำเร็จ ({ $code_field }{ $returncode })

journal.cli.backup.init.failed = สร้างคลังข้อมูลสำรองไม่สำเร็จ

journal.cli.backup.init.retained = สร้างคลังข้อมูลสำรองไม่สำเร็จ ต้องตรวจสอบสถานะการทำงานที่เก็บไว้

journal.cli.backup.input.io = เกิดข้อผิดพลาด I/O ที่ { $stdin_stream }

journal.cli.backup.input.json = { $json_format } ใน { $stdin_stream } ไม่ถูกต้อง: { $error }

journal.cli.backup.input.limit = คำขอใน { $stdin_stream } เกินขีดจำกัดอินพุต { $json_format }

journal.cli.backup.input.object = ต้องส่งออบเจ็กต์ { $json_format } ทาง { $stdin_stream }

journal.cli.backup.offload.media.byte.overflow = ยอดรวมไบต์ของสื่อเกินขีดจำกัด

journal.cli.backup.offload.media.file.overflow = จำนวนไฟล์สื่อรวมเกินขีดจำกัด

journal.cli.backup.offload.preview.held = ดูตัวอย่างการย้ายไฟล์ออกจากเครื่องแบบอ่านอย่างเดียวไม่ได้ ยังไม่ได้เริ่มย้ายไฟล์ออกจากเครื่อง

journal.cli.backup.offload.restore.day.invalid = วันไม่ถูกต้อง

journal.cli.backup.offload.restore.day.or.all = ระบุได้เฉพาะวันหรือ { $all_flag } อย่างใดอย่างหนึ่ง ห้ามใช้ทั้งคู่

journal.cli.backup.offload.restore.day.required = ระบุวันหรือ { $all_flag }

journal.cli.backup.offload.restore.heading = กู้คืนไฟล์ที่ย้ายออกไปยังข้อมูลสำรอง:

journal.cli.backup.offload.restore.reason.archive.unbound = journal ของคุณระบุไม่ได้ว่าไฟล์บางส่วนอยู่ในข้อมูลสำรองชุดใด จึงไม่ได้กู้คืนไฟล์เหล่านั้น

journal.cli.backup.offload.restore.reason.backup.not.ready = คุณยังไม่ได้ตั้งค่าการสำรองข้อมูล จึงเรียกไฟล์ที่ย้ายออกกลับมาไม่ได้

journal.cli.backup.offload.restore.reason.destination.admission.failed = journal ของคุณเปิดข้อมูลสำรองไม่ได้

journal.cli.backup.offload.restore.reason.failed = การกู้คืนหยุดก่อนเสร็จ

journal.cli.backup.offload.restore.reason.insufficient.free.space = พื้นที่ว่างบนคอมพิวเตอร์เครื่องนี้ไม่พอที่จะนำไฟล์กลับมา

journal.cli.backup.offload.restore.reason.ledger.degraded = อ่านบันทึกบางส่วนเกี่ยวกับสิ่งที่อยู่ในข้อมูลสำรองไม่ได้ journal จึงระบุไม่ได้ว่าต้องกู้คืนอะไร

journal.cli.backup.offload.restore.reason.legacy.read.failed = อ่านสำเนาสำรองของสื่อที่ journal ของคุณเวอร์ชันก่อนย้ายออกไว้ไม่ได้ จึงไม่ได้กู้คืน

journal.cli.backup.offload.restore.reason.legacy.review.held = เทียบสื่อที่ journal ของคุณเวอร์ชันก่อนย้ายออกไว้กับข้อมูลสำรองไม่ได้ จึงไม่ได้กู้คืน

journal.cli.backup.offload.restore.reason.legacy.verification.failed = สำเนาสำรองของสื่อที่ journal ของคุณเวอร์ชันก่อนย้ายออกไว้ไม่ตรงกับบันทึก จึงไม่ได้กู้คืน

journal.cli.backup.offload.restore.reason.locked = journal หรือข้อมูลสำรองของคุณกำลังทำงานอยู่ การกู้คืนจึงหยุด ลองอีกครั้งในอีกไม่กี่นาที หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.cli.backup.offload.restore.reason.missing.file.after.restore = ไฟล์ที่ควรได้คืนจากการกู้คืนหายไป

journal.cli.backup.offload.restore.reason.nothing.to.restore = ไม่มีไฟล์ที่ย้ายออกให้กู้คืน

journal.cli.backup.offload.restore.reason.rclone.unavailable = ใช้งานโปรแกรม { $rclone_program } ไม่ได้

journal.cli.backup.offload.restore.reason.repo.missing = journal ของคุณหาข้อมูลสำรองที่ปลายทางไม่พบ

journal.cli.backup.offload.restore.reason.restic.unavailable = ใช้งานโปรแกรมสำรองข้อมูล { $restic_program } ไม่ได้

journal.cli.backup.offload.restore.reason.restore.conflict = มีไฟล์อื่นอยู่ในตำแหน่งของไฟล์อย่างน้อยหนึ่งรายการ จึงเก็บไฟล์ที่มีอยู่และไม่ได้กู้คืนสำเนาสำรอง

journal.cli.backup.offload.restore.reason.restore.held = journal ของคุณดำเนินการกู้คืนต่อไม่ได้

journal.cli.backup.offload.restore.reason.restore.not.published = ครั้งนี้นำไฟล์อย่างน้อยหนึ่งไฟล์กลับเข้า journal ของคุณไม่ได้ และไม่มีการใส่ไฟล์อื่นแทน ลองอีกครั้งภายหลัง

journal.cli.backup.offload.restore.reason.segment.identity = journal ของคุณจับคู่ไฟล์บางส่วนกับไฟล์ที่บันทึกไว้รายการใดรายการหนึ่งไม่ได้ จึงไม่ได้กู้คืนไฟล์เหล่านั้น

journal.cli.backup.offload.restore.reason.segment.missing = ไฟล์ที่บันทึกไว้ซึ่งไฟล์บางส่วนสังกัดอยู่นั้นไม่อยู่ใน journal ของคุณแล้ว จึงไม่ได้กู้คืนไฟล์เหล่านั้น

journal.cli.backup.offload.restore.reason.stream.marker.failed = กู้คืนไฟล์แล้ว แต่อัปเดตบันทึกของ journal หลังจากนั้นไม่สำเร็จ

journal.cli.backup.offload.restore.reason.timeout = ข้อมูลสำรองตอบกลับช้าเกินไป การกู้คืนจึงหยุด

journal.cli.backup.offload.restore.reason.unknown.code = หยุดโดยไม่ระบุสาเหตุ ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = ไฟล์ที่กู้คืนมาไม่ตรงกับที่ควรเป็น จึงอาจเสียหาย

journal.cli.backup.offload.restore.unfinished = กู้คืนไม่เสร็จสมบูรณ์ ลองอีกครั้งภายหลัง

journal.cli.backup.offload.status.heading = การย้ายไฟล์ออกจากเครื่องไปยังข้อมูลสำรอง:

journal.cli.backup.offload.status.invalid = สถานะการย้ายไฟล์ออกจากเครื่องไม่ถูกต้อง

journal.cli.backup.offload.status.overflow = ยอดรวมสถานะสื่อเกินขีดจำกัด

journal.cli.backup.offload.use.installed = รัน `{ $command_offload_run }` โดยใช้คำสั่ง { $program } ที่ติดตั้งไว้

journal.cli.backup.output.json = แสดงผล { $json_format } ไม่ได้

journal.cli.backup.pause.already = พักการสำรองข้อมูลอยู่แล้ว

journal.cli.backup.pause.complete = พักการสำรองข้อมูลแล้ว รัน `{ $command_resume }` เพื่อเริ่มต่อ

journal.cli.backup.pause.off = ปิดการสำรองข้อมูลอยู่ จึงไม่มีงานให้พัก

journal.cli.backup.payload.backend = ไม่ระบุประเภทพื้นที่จัดเก็บ

journal.cli.backup.payload.credential = ขาดข้อมูลยืนยันตัวตน: { $key }

journal.cli.backup.payload.credentials = ขาดข้อมูลยืนยันตัวตน

journal.cli.backup.payload.recovery.key = ขาด { $key_field }

journal.cli.backup.payload.repository = ไม่ระบุคลังข้อมูลสำรอง

journal.cli.backup.payload.unsupported = ไม่รองรับประเภทพื้นที่จัดเก็บ

journal.cli.backup.prune.complete = ลบข้อมูลตามระยะเวลาเก็บรักษาเสร็จแล้ว

journal.cli.backup.prune.detail.failure.rclone.unavailable = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: ใช้งานโปรแกรม { $rclone_program } ไม่ได้ { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: ใช้งานโปรแกรมสำรองข้อมูล { $restic_program } ไม่ได้ { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: ปลายทางไม่อนุญาตให้เขียนข้อมูลครั้งนี้

journal.cli.backup.prune.failure.auth.failed = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: คีย์สำรองข้อมูลเปิดปลายทางไม่ได้

journal.cli.backup.prune.failure.binding.invalid = ตัดส่วนเกินข้อมูลสำรองไม่สำเร็จ: การเชื่อมโยง journal ของคุณกับข้อมูลสำรองที่เข้ารหัสถูกปฏิเสธ

journal.cli.backup.prune.failure.binding.superseded = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: journal ของคุณอีกชุดรับหน้าที่ดูแลข้อมูลสำรองที่เข้ารหัสแล้ว

journal.cli.backup.prune.failure.broker.error = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: บริการสำรองข้อมูลที่ { $company } ดูแลทำตามคำขอไม่สำเร็จ

journal.cli.backup.prune.failure.broker.unreachable = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: เชื่อมต่อกับบริการสำรองข้อมูลที่ { $company } ดูแลไม่ได้

journal.cli.backup.prune.failure.bucket.not.found = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: ข้อมูลยืนยันตัวตนของคุณใช้เปิดบักเก็ตที่ระบุในคลังข้อมูลสำรองไม่ได้

journal.cli.backup.prune.failure.failed = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: หยุดทำงานเพราะข้อผิดพลาด

journal.cli.backup.prune.failure.journal.path.unresolved = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: ไม่พบ journal ของคุณ

journal.cli.backup.prune.failure.locked = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: ข้อมูลสำรองที่ปลายทางถูกล็อก มักเกิดจากงานที่ยังทำอยู่หรือถูกขัดจังหวะ

journal.cli.backup.prune.failure.rclone.unavailable = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: ใช้งานโปรแกรม { $rclone_program } ไม่ได้

journal.cli.backup.prune.failure.repo.exists = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: มีข้อมูลสำรองอยู่ที่ปลายทางแล้ว

journal.cli.backup.prune.failure.repo.missing = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: ไม่พบปลายทางข้อมูลสำรองของคุณ

journal.cli.backup.prune.failure.repository.unsupported = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: คลังข้อมูลสำรองในการตั้งค่าไม่ได้ขึ้นต้นด้วย { $s3_backend } หรือ { $b2_backend } ให้ตรงกับประเภทพื้นที่จัดเก็บ

journal.cli.backup.prune.failure.restic.unavailable = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: ใช้งานโปรแกรมสำรองข้อมูล { $restic_program } ไม่ได้

journal.cli.backup.prune.failure.timeout = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: ใช้เวลานานเกินไปและหยุดทำงาน

journal.cli.backup.prune.failure.unknown.code = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: หยุดโดยไม่ระบุสาเหตุ ({ $code })

journal.cli.backup.prune.failure.unreachable = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: เชื่อมต่อกับปลายทางไม่ได้

journal.cli.backup.prune.skipped = ข้ามการตัดส่วนเกินของข้อมูลสำรองออก (ยังไม่ได้เปิดใช้หรือตั้งค่า)

journal.cli.backup.recovery.key.missing = ยังไม่ได้กำหนดคีย์กู้คืน

journal.cli.backup.restore.already.set.up = เริ่มกู้คืนไม่ได้: journal ของคุณตั้งค่าเสร็จแล้ว จึงกู้คืนทับไม่ได้ หากต้องการใช้ข้อมูลสำรอง ให้เริ่ม journal ใหม่และเลือกกู้คืนระหว่างตั้งค่า

journal.cli.backup.restore.complete = กู้คืนเสร็จแล้ว: { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }

journal.cli.backup.restore.degraded.integrity.failed = กู้คืนเสร็จแต่มีปัญหา: { $counters } ข้อมูลสำรองไม่ผ่านการตรวจความสมบูรณ์และอาจเสียหาย จึงไม่ได้ตั้งค่า journal ของคุณให้ใช้ข้อมูลสำรอง ({ $reason_field }{ $code })

journal.cli.backup.restore.degraded.integrity.unverified = กู้คืนเสร็จแต่มีปัญหา: { $counters } การตรวจสอบภายหลังยืนยันไม่ได้ว่าข้อมูลสำรองสมบูรณ์ดี จึงไม่ได้ตั้งค่า journal ของคุณให้ใช้ข้อมูลสำรอง ({ $reason_field }{ $code })

journal.cli.backup.restore.degraded.other = กู้คืนเสร็จแต่มีปัญหา: { $counters } หลักฐานยืนยันการกู้คืนไม่สมบูรณ์ ({ $reason_field }{ $code })

journal.cli.backup.restore.degraded.restore.summary.missing = กู้คืนเสร็จแต่มีปัญหา: { $counters } สรุปผลการกู้คืนหายไปหรือมีรูปแบบไม่ถูกต้อง ({ $reason_field }{ $code })

journal.cli.backup.restore.failed.counters = กู้คืนไม่สำเร็จ: { $counters }

journal.cli.backup.restore.failure.body.rebuild.failed = กู้คืนไม่สำเร็จ: สร้าง journal ของคุณใหม่จากไฟล์ที่กู้คืนไม่ได้; { $counters }

journal.cli.backup.restore.failure.destination.admission.failed = กู้คืนไม่สำเร็จ: เชื่อมต่อกับปลายทางของข้อมูลสำรองไม่ได้; { $counters }

journal.cli.backup.restore.failure.destination.invalid = กู้คืนไม่สำเร็จ: ปลายทางของข้อมูลสำรองไม่ถูกต้อง; { $counters }

journal.cli.backup.restore.failure.destination.publish.failed = กู้คืนไม่สำเร็จ: บันทึก journal ที่กู้คืนไปยังปลายทางไม่ได้; { $counters }

journal.cli.backup.restore.failure.full.scan.failed = กู้คืนไม่สำเร็จ: สแกน journal ที่กู้คืนทั้งหมดไม่สำเร็จ; { $counters }

journal.cli.backup.restore.failure.insufficient.free.space = กู้คืนไม่สำเร็จ: พื้นที่ว่างไม่พอสำหรับการกู้คืนครั้งนี้ จึงไม่มีอะไรเปลี่ยนแปลง; { $counters }

journal.cli.backup.restore.failure.integrity.check.io.failed = กู้คืนไม่สำเร็จ: ตรวจสอบไฟล์ที่กู้คืนไม่ได้; { $counters }

journal.cli.backup.restore.failure.integrity.failed = กู้คืนไม่สำเร็จ: ข้อมูลสำรองไม่ผ่านการตรวจความสมบูรณ์และอาจเสียหาย จึงไม่ได้ตั้งค่า journal ของคุณให้ใช้ข้อมูลสำรอง; { $counters }

journal.cli.backup.restore.failure.integrity.unverified = กู้คืนไม่สำเร็จ: การตรวจสอบภายหลังยืนยันไม่ได้ว่าข้อมูลสำรองสมบูรณ์ดี journal ของคุณจึงยังไม่พร้อมใช้งาน; { $counters } รันการกู้คืนเดิมอีกครั้ง หรือเริ่ม journal ใหม่แทน

journal.cli.backup.restore.failure.invalid.key = กู้คืนไม่สำเร็จ: คีย์กู้คืนที่ป้อนไม่ตรงกับข้อมูลสำรองนี้; { $counters }

journal.cli.backup.restore.failure.journal.already.set.up = กู้คืนไม่สำเร็จ: journal ของคุณตั้งค่าเสร็จแล้ว จึงกู้คืนทับไม่ได้ หากต้องการใช้ข้อมูลสำรอง ให้เริ่ม journal ใหม่และเลือกกู้คืนระหว่างตั้งค่า; { $counters }

journal.cli.backup.restore.failure.journal.snapshot.not.found = กู้คืนไม่สำเร็จ: ไม่พบข้อมูลสำรองของ journal ของคุณ; { $counters }

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = กู้คืนไม่สำเร็จ: บันทึกการยืนยันการกู้คืนไม่ได้; { $counters }

journal.cli.backup.restore.failure.recovery.key.publish.failed = กู้คืนไม่สำเร็จ: บันทึกคีย์กู้คืนไม่ได้; { $counters }

journal.cli.backup.restore.failure.restic.unavailable = กู้คืนไม่สำเร็จ: ใช้งานโปรแกรมสำรองข้อมูล { $restic_program } ไม่ได้; { $counters }

journal.cli.backup.restore.failure.restore.failed = กู้คืนไม่สำเร็จ: กู้คืนไม่เสร็จ; { $counters }

journal.cli.backup.restore.failure.restore.io.failed = กู้คืนไม่สำเร็จ: เขียนไฟล์ระหว่างกู้คืนไม่ได้; { $counters }

journal.cli.backup.restore.failure.restore.record.failed = กู้คืนไม่สำเร็จ: บันทึกผลการกู้คืนไม่ได้; { $counters }

journal.cli.backup.restore.failure.restore.summary.missing = กู้คืนไม่สำเร็จ: กู้คืนเสร็จแล้วแต่สรุปผลหายไป; { $counters }

journal.cli.backup.restore.failure.snapshot.catalog.invalid = กู้คืนไม่สำเร็จ: รายการข้อมูลสำรองไม่ถูกต้อง; { $counters }

journal.cli.backup.restore.failure.snapshot.list.failed = กู้คืนไม่สำเร็จ: เรียกรายการข้อมูลสำรองไม่ได้; { $counters }

journal.cli.backup.restore.failure.snapshot.list.io.failed = กู้คืนไม่สำเร็จ: อ่านรายการข้อมูลสำรองไม่ได้; { $counters }

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = กู้คืนไม่สำเร็จ: พบข้อมูลสำรองที่ตรงกันหลายชุดและเลือกให้อัตโนมัติไม่ได้; { $counters }

journal.cli.backup.restore.failure.unknown.code = กู้คืนไม่สำเร็จ: หยุดโดยไม่ระบุสาเหตุ ({ $code }); { $counters }

journal.cli.backup.restore.hosted.choose.ambiguous = สแนปช็อต "{ $snapshot }" ตรงกับข้อมูลสำรองมากกว่า 1 ชุด จึงเลือกเพื่อกู้คืนไม่ได้

journal.cli.backup.restore.hosted.choose.cancelled = ยกเลิกการกู้คืนก่อนเลือกชุดข้อมูลสำรอง

journal.cli.backup.restore.hosted.choose.empty = ไม่พบข้อมูลสำรองสำหรับการกู้คืนครั้งนี้

journal.cli.backup.restore.hosted.choose.heading = ข้อมูลสำรองที่มีอยู่:

journal.cli.backup.restore.hosted.choose.invalid = ป้อนหมายเลขจากรายการ รหัสสแนปช็อต หรือ { $quit } เพื่อยกเลิก

journal.cli.backup.restore.hosted.choose.missing = ไม่พบข้อมูลสำรองที่ตรงกับสแนปช็อต "{ $snapshot }"

journal.cli.backup.restore.hosted.choose.noninteractive = มีข้อมูลสำรองหลายชุด รันอีกครั้งพร้อม { $flag } เพื่อเลือกหนึ่งชุด

journal.cli.backup.restore.hosted.choose.prompt = ป้อนหมายเลขข้อมูลสำรองหรือรหัสสแนปช็อต (หรือ { $quit } เพื่อยกเลิก):

journal.cli.backup.restore.hosted.done = กู้คืนเสร็จแล้ว

journal.cli.backup.restore.hosted.done.snapshot = กู้คืนข้อมูลสำรอง { $snapshot } แล้ว

journal.cli.backup.restore.hosted.error.capability = journal ของคุณเริ่มเซสชันการกู้คืนไม่ได้

journal.cli.backup.restore.hosted.error.degraded = กู้คืนเสร็จแต่มีปัญหาและต้องตรวจสอบ

journal.cli.backup.restore.hosted.error.failed = กู้คืนไม่สำเร็จ

journal.cli.backup.restore.hosted.error.operation.missing = การกู้คืนหยุดรายงานสถานะก่อนเสร็จสิ้น

journal.cli.backup.restore.hosted.error.portal.url = journal ของคุณส่งคืน URL อนุมัติที่ไม่ปลอดภัยหรือขาดหายไป

journal.cli.backup.restore.hosted.error.recovery.mismatch = สแนปช็อตหรือพาธย่อยที่ขอไม่ตรงกับการกู้คืนที่ค้างอยู่ ({ $snapshot }, { $subtree })

journal.cli.backup.restore.hosted.error.recovery.not.hosted = journal ของคุณกำลังพักอยู่ระหว่างกู้คืนจากพื้นที่จัดเก็บของคุณเอง ไม่ใช่ข้อมูลสำรองที่เข้ารหัสซึ่งดำเนินการโดย { $company } รัน { $cmd } แทน

journal.cli.backup.restore.hosted.error.recovery.state = journal ของคุณพักอยู่ระหว่างกู้คืน ({ $state }) จึงเริ่มกู้คืนข้อมูลสำรองที่เข้ารหัสซึ่งดำเนินการโดย { $company } ตอนนี้ไม่ได้ รัน { $cmd } เพื่อตรวจสอบ

journal.cli.backup.restore.hosted.error.refused = การกู้คืนถูกปฏิเสธ

journal.cli.backup.restore.hosted.error.subscription = ข้อมูลสำรองที่เข้ารหัสยังไม่เปิดใช้ เปิดใช้งานให้เสร็จในหน้าบริการ แล้วลองกู้คืนอีกครั้ง

journal.cli.backup.restore.hosted.error.timeout = หมดเวลารอการอนุมัติการกู้คืน

journal.cli.backup.restore.hosted.help = usage: { $cmd }{ $line_break }{ $line_break }กู้คืนข้อมูลสำรองที่เข้ารหัสซึ่งดำเนินการโดย { $company } ระหว่างตั้งค่าหรือขณะพักการกู้คืนข้อมูลสำรองนั้น ผ่านการเชื่อมต่อภายในเครื่องของ journal ที่ทำงานอยู่{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }  { $flag_file }  อ่านคีย์กู้คืนจากไฟล์{ $line_break }  { $flag_stdin }        อ่านคีย์กู้คืนจากมาตรฐานอินพุต{ $line_break }  { $flag_snap }           รหัสสแนปช็อตที่จะกู้คืน (หรือใช้ยืนยันในการกู้คืน){ $line_break }  { $flag_sub }       ตรวจสอบพาธย่อยที่คาดไว้{ $line_break }  { $flag_wait }       จำนวนวินาทีที่รออนุมัติในหน้าบริการ (ค่าเริ่มต้น 900){ $line_break }  { $flag_poll }      จำนวนวินาทีระหว่างการตรวจสถานะ (ค่าเริ่มต้น 2){ $line_break }  { $flag_no_qr }                     ไม่ต้องแสดงคิวอาร์โค้ดในเทอร์มินัล{ $line_break }  { $flag_ascii }                  วาดคิวอาร์โค้ดในเทอร์มินัลด้วย ASCII ล้วน{ $line_break }  { $flag_json }                      แสดงผลเป็น JSON ก้อนเดียว (ลิงก์อนุมัติแสดงทาง stderr)

journal.cli.backup.restore.hosted.portal = อนุมัติการกู้คืนในหน้าบริการ (เปิดในเบราว์เซอร์ใดก็ได้): { $url }

journal.cli.backup.restore.hosted.prompt.key = คีย์กู้คืน:

journal.cli.backup.restore.hosted.usage.missing.value = ไม่ได้ระบุค่าสำหรับ { $flag }

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } ต้องเป็นจำนวนเต็มบวกของวินาที

journal.cli.backup.restore.hosted.usage.unknown = ไม่รู้จักตัวเลือกหรืออาร์กิวเมนต์สำหรับ { $cmd }: { $arg }

journal.cli.backup.restore.hosted.waiting = กำลังรอการอนุมัติในหน้าบริการ…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = บันทึกผลไม่สำเร็จด้วย: สร้าง journal ของคุณใหม่จากไฟล์ที่กู้คืนไม่ได้

journal.cli.backup.restore.recording.failure.destination.admission.failed = บันทึกผลไม่สำเร็จด้วย: เชื่อมต่อกับปลายทางของข้อมูลสำรองไม่ได้

journal.cli.backup.restore.recording.failure.destination.invalid = บันทึกผลไม่สำเร็จด้วย: ปลายทางของข้อมูลสำรองไม่ถูกต้อง

journal.cli.backup.restore.recording.failure.destination.publish.failed = บันทึกผลไม่สำเร็จด้วย: บันทึก journal ที่กู้คืนไปยังปลายทางไม่ได้

journal.cli.backup.restore.recording.failure.full.scan.failed = บันทึกผลไม่สำเร็จด้วย: สแกน journal ที่กู้คืนทั้งหมดไม่สำเร็จ

journal.cli.backup.restore.recording.failure.insufficient.free.space = บันทึกผลไม่สำเร็จด้วย: พื้นที่ว่างไม่พอสำหรับการกู้คืนครั้งนี้ จึงไม่มีอะไรเปลี่ยนแปลง

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = บันทึกผลไม่สำเร็จด้วย: ตรวจสอบไฟล์ที่กู้คืนไม่ได้

journal.cli.backup.restore.recording.failure.integrity.failed = บันทึกผลไม่สำเร็จด้วย: ข้อมูลสำรองไม่ผ่านการตรวจความสมบูรณ์และอาจเสียหาย จึงไม่ได้ตั้งค่า journal ของคุณให้ใช้ข้อมูลสำรอง

journal.cli.backup.restore.recording.failure.integrity.unverified = บันทึกผลไม่สำเร็จด้วย: การตรวจสอบภายหลังยืนยันไม่ได้ว่าข้อมูลสำรองสมบูรณ์ดี journal ของคุณจึงยังไม่พร้อมใช้งาน

journal.cli.backup.restore.recording.failure.invalid.key = บันทึกผลไม่สำเร็จด้วย: คีย์กู้คืนที่ป้อนไม่ตรงกับข้อมูลสำรองนี้

journal.cli.backup.restore.recording.failure.journal.already.set.up = บันทึกผลไม่สำเร็จด้วย: journal ของคุณตั้งค่าเสร็จแล้ว จึงกู้คืนทับไม่ได้ หากต้องการใช้ข้อมูลสำรอง ให้เริ่ม journal ใหม่และเลือกกู้คืนระหว่างตั้งค่า

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = บันทึกผลไม่สำเร็จด้วย: ไม่พบข้อมูลสำรองของ journal ของคุณ

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = บันทึกผลไม่สำเร็จด้วย: บันทึกการยืนยันการกู้คืนไม่ได้

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = บันทึกผลไม่สำเร็จด้วย: บันทึกคีย์กู้คืนไม่ได้

journal.cli.backup.restore.recording.failure.restic.unavailable = บันทึกผลไม่สำเร็จด้วย: ใช้งานโปรแกรมสำรองข้อมูล { $restic_program } ไม่ได้

journal.cli.backup.restore.recording.failure.restore.failed = บันทึกผลไม่สำเร็จด้วย: กู้คืนไม่เสร็จ

journal.cli.backup.restore.recording.failure.restore.io.failed = บันทึกผลไม่สำเร็จด้วย: เขียนไฟล์ระหว่างกู้คืนไม่ได้

journal.cli.backup.restore.recording.failure.restore.record.failed = บันทึกผลไม่สำเร็จด้วย: บันทึกผลการกู้คืนไม่ได้

journal.cli.backup.restore.recording.failure.restore.summary.missing = บันทึกผลไม่สำเร็จด้วย: กู้คืนเสร็จแล้วแต่สรุปผลหายไป

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = บันทึกผลไม่สำเร็จด้วย: รายการข้อมูลสำรองไม่ถูกต้อง

journal.cli.backup.restore.recording.failure.snapshot.list.failed = บันทึกผลไม่สำเร็จด้วย: เรียกรายการข้อมูลสำรองไม่ได้

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = บันทึกผลไม่สำเร็จด้วย: อ่านรายการข้อมูลสำรองไม่ได้

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = บันทึกผลไม่สำเร็จด้วย: พบข้อมูลสำรองที่ตรงกันหลายชุดและเลือกให้อัตโนมัติไม่ได้

journal.cli.backup.restore.recording.failure.unknown.code = บันทึกผลไม่สำเร็จด้วย: หยุดโดยไม่ระบุสาเหตุ ({ $code })

journal.cli.backup.restore.unrecorded = กู้คืนเสร็จแล้ว แต่บันทึกผลไม่สำเร็จ: { $counters } ({ $reason_field }{ $restore_record })

journal.cli.backup.resume.complete = กลับมาสำรองข้อมูลแล้ว การสำรองครั้งถัดไปจะทำตามกำหนดเดิม

journal.cli.backup.resume.not.paused = ไม่ได้พักการสำรองข้อมูลอยู่

journal.cli.backup.rotation.failed = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: ล้มเหลว

journal.cli.backup.rotation.failure.access = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: ปลายทางไม่อนุญาตให้เขียนข้อมูลครั้งนี้

journal.cli.backup.rotation.failure.auth.failed = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: คีย์สำรองข้อมูลเปิดปลายทางไม่ได้

journal.cli.backup.rotation.failure.binding.invalid = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: การเชื่อมโยง journal ของคุณกับข้อมูลสำรองที่เข้ารหัสถูกปฏิเสธ

journal.cli.backup.rotation.failure.binding.superseded = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: journal ของคุณอีกชุดรับหน้าที่ดูแลข้อมูลสำรองที่เข้ารหัสแล้ว

journal.cli.backup.rotation.failure.broker.error = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: บริการสำรองข้อมูลที่ { $company } ดูแลทำตามคำขอไม่สำเร็จ

journal.cli.backup.rotation.failure.broker.unreachable = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: เชื่อมต่อกับบริการสำรองข้อมูลที่ { $company } ดูแลไม่ได้

journal.cli.backup.rotation.failure.bucket.not.found = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: ข้อมูลยืนยันตัวตนของคุณใช้เปิดบักเก็ตที่ระบุในคลังข้อมูลสำรองไม่ได้

journal.cli.backup.rotation.failure.failed = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: หยุดทำงานเพราะข้อผิดพลาด

journal.cli.backup.rotation.failure.journal.path.unresolved = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: ไม่พบ journal ของคุณ

journal.cli.backup.rotation.failure.locked = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: ข้อมูลสำรองที่ปลายทางถูกล็อก มักเกิดจากงานที่ยังทำอยู่หรือถูกขัดจังหวะ

journal.cli.backup.rotation.failure.rclone.unavailable = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: ใช้งานโปรแกรม { $rclone_program } ไม่ได้

journal.cli.backup.rotation.failure.repo.exists = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: มีข้อมูลสำรองอยู่ที่ปลายทางแล้ว

journal.cli.backup.rotation.failure.repo.missing = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: ไม่พบปลายทางข้อมูลสำรองของคุณ

journal.cli.backup.rotation.failure.repository.unsupported = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: คลังข้อมูลสำรองในการตั้งค่าไม่ได้ขึ้นต้นด้วย { $s3_backend } หรือ { $b2_backend } ให้ตรงกับประเภทพื้นที่จัดเก็บ

journal.cli.backup.rotation.failure.restic.unavailable = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: ใช้งานโปรแกรมสำรองข้อมูล { $restic_program } ไม่ได้

journal.cli.backup.rotation.failure.timeout = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: ใช้เวลานานเกินไปและหยุดทำงาน

journal.cli.backup.rotation.failure.unknown.code = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: หยุดโดยไม่ระบุสาเหตุ ({ $code })

journal.cli.backup.rotation.failure.unreachable = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: เชื่อมต่อกับปลายทางไม่ได้

journal.cli.backup.rotation.key = คีย์กู้คืนใหม่ (จดไว้):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.skipped = ข้ามการเปลี่ยนคีย์กู้คืน (ยังไม่ได้ตั้งค่าการสำรองข้อมูล)

journal.cli.backup.run.complete = สำรองข้อมูลเสร็จแล้ว (สแนปช็อต { $snapshot })

journal.cli.backup.run.failure.access = สำรองข้อมูลไม่สำเร็จ: ปลายทางไม่อนุญาตให้เขียนข้อมูลครั้งนี้

journal.cli.backup.run.failure.auth.failed = สำรองข้อมูลไม่สำเร็จ: คีย์สำรองข้อมูลเปิดปลายทางไม่ได้

journal.cli.backup.run.failure.binding.invalid = สำรองข้อมูลไม่สำเร็จ: การเชื่อมโยง journal ของคุณกับข้อมูลสำรองที่เข้ารหัสถูกปฏิเสธ

journal.cli.backup.run.failure.binding.superseded = สำรองข้อมูลไม่สำเร็จ: journal ของคุณอีกชุดรับหน้าที่ดูแลข้อมูลสำรองที่เข้ารหัสแล้ว

journal.cli.backup.run.failure.broker.error = สำรองข้อมูลไม่สำเร็จ: บริการสำรองข้อมูลที่ { $company } ดูแลทำตามคำขอไม่สำเร็จ

journal.cli.backup.run.failure.broker.unreachable = สำรองข้อมูลไม่สำเร็จ: เชื่อมต่อกับบริการสำรองข้อมูลที่ { $company } ดูแลไม่ได้

journal.cli.backup.run.failure.bucket.not.found = สำรองข้อมูลไม่สำเร็จ: ข้อมูลยืนยันตัวตนของคุณใช้เปิดบักเก็ตที่ระบุในคลังข้อมูลสำรองไม่ได้

journal.cli.backup.run.failure.failed = สำรองข้อมูลไม่สำเร็จ: หยุดทำงานเพราะข้อผิดพลาด


journal.cli.backup.run.failure.journal.path.unresolved = สำรองข้อมูลไม่สำเร็จ: ไม่พบ journal ของคุณ

journal.cli.backup.run.failure.locked = สำรองข้อมูลไม่สำเร็จ: ข้อมูลสำรองที่ปลายทางถูกล็อก มักเกิดจากงานที่ยังทำอยู่หรือถูกขัดจังหวะ

journal.cli.backup.run.failure.rclone.unavailable = สำรองข้อมูลไม่สำเร็จ: ใช้งานโปรแกรม { $rclone_program } ไม่ได้

journal.cli.backup.run.failure.repo.exists = สำรองข้อมูลไม่สำเร็จ: มีข้อมูลสำรองอยู่ที่ปลายทางแล้ว

journal.cli.backup.run.failure.repo.missing = สำรองข้อมูลไม่สำเร็จ: ไม่พบปลายทางข้อมูลสำรองของคุณ

journal.cli.backup.run.failure.repository.unsupported = สำรองข้อมูลไม่สำเร็จ: คลังข้อมูลสำรองในการตั้งค่าไม่ได้ขึ้นต้นด้วย { $s3_backend } หรือ { $b2_backend } ให้ตรงกับประเภทพื้นที่จัดเก็บ

journal.cli.backup.run.failure.restic.unavailable = สำรองข้อมูลไม่สำเร็จ: ใช้งานโปรแกรมสำรองข้อมูล { $restic_program } ไม่ได้

journal.cli.backup.run.failure.timeout = สำรองข้อมูลไม่สำเร็จ: ใช้เวลานานเกินไปและหยุดทำงาน

journal.cli.backup.run.failure.unknown.code = สำรองข้อมูลไม่สำเร็จ: หยุดโดยไม่ระบุสาเหตุ ({ $code })

journal.cli.backup.run.failure.unreachable = สำรองข้อมูลไม่สำเร็จ: เชื่อมต่อกับปลายทางไม่ได้

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
   *[other] สำรองข้อมูลได้บางส่วน (สแนปช็อต { $snapshot }) อ่านไฟล์ { $count } ไฟล์ไม่ได้ จึงไม่รวมในข้อมูลสำรอง แก้ปัญหาแล้วรัน `{ $command }` อีกครั้ง
}

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
   *[other] สำรองข้อมูลได้บางส่วน (สแนปช็อต { $snapshot }) อ่านไฟล์ { $count } ไฟล์ไม่ได้ จึงไม่รวมในข้อมูลสำรอง รายการแรก: { $reason } แก้ปัญหาแล้วรัน `{ $command }` อีกครั้ง
}

journal.cli.backup.run.partial.snapshot.unmeasured = สำรองข้อมูลได้บางส่วน (สแนปช็อต { $snapshot }) อ่านไฟล์บางไฟล์ไม่ได้ จึงไม่รวมในข้อมูลสำรอง แก้ปัญหาแล้วรัน `{ $command_run }` อีกครั้ง

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
   *[other] สำรองข้อมูลได้บางส่วน อ่านไฟล์ { $count } ไฟล์ไม่ได้ จึงไม่รวมในข้อมูลสำรอง และยืนยันสแนปช็อตไม่ได้ แก้ปัญหาแล้วรัน `{ $command }` อีกครั้ง
}

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
   *[other] สำรองข้อมูลได้บางส่วน อ่านไฟล์ { $count } ไฟล์ไม่ได้ จึงไม่รวมในข้อมูลสำรอง และยืนยันสแนปช็อตไม่ได้ รายการแรก: { $reason } แก้ปัญหาแล้วรัน `{ $command }` อีกครั้ง
}

journal.cli.backup.run.partial.unconfirmed.unmeasured = สำรองข้อมูลได้บางส่วน อ่านไฟล์บางไฟล์ไม่ได้ จึงไม่รวมในข้อมูลสำรอง และยืนยันสแนปช็อตไม่ได้ แก้ปัญหาแล้วรัน `{ $command_run }` อีกครั้ง

journal.cli.backup.run.skipped = ข้ามการสำรองข้อมูล (ยังไม่ได้เปิดใช้หรือตั้งค่า)

journal.cli.backup.teardown.backup.only.held = ข้อมูลสำรองเก็บสำเนาเพียงชุดเดียวของสื่อบางส่วนของคุณ จึงไม่ได้เปลี่ยนแปลงข้อมูลสำรอง กู้คืนทุกอย่างจากหน้าข้อมูลสำรองก่อน แล้วลองอีกครั้ง

journal.cli.backup.teardown.confirm = ต้องระบุ { $yes_flag } เพื่อปิดและลบข้อมูลสำรอง การดำเนินการนี้จะนำสแนปช็อตทั้งหมดออกจากรายการ

journal.cli.backup.teardown.prelaunch.held = ปิดและลบข้อมูลสำรองของคุณจากที่นี่ไม่ได้ ไม่มีการเปลี่ยนแปลงข้อมูลสำรอง

journal.cli.backup.usage.destination = { $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $required }

journal.cli.backup.usage.missing.offload = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $required }

journal.cli.backup.usage.missing.root = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $required }

journal.cli.backup.usage.offload = { $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์: { $arguments }

journal.cli.backup.usage.root = { $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์: { $arguments }

journal.cli.client.date.short = { $weekday } { $day } { $month }

journal.cli.client.date.short.year = { $weekday } { $day } { $month } '{ $year }

journal.cli.client.erase.backups.conflict = ข้อผิดพลาด: เลือกใช้ { $from_backups } หรือ { $skip_backups } อย่างใดอย่างหนึ่ง ห้ามใช้ทั้งคู่

journal.cli.client.erase.backups.missing = ข้อผิดพลาด: ยังไม่ได้ตั้งค่าการสำรองข้อมูล จึงไม่มีข้อมูลสำรองให้ลบรายการนี้ออก

journal.cli.client.erase.backups.next = ขั้นต่อไปจะลบรายการนี้ออกจากข้อมูลสำรองของคุณ

journal.cli.client.erase.backups.resume = ระบบจะลบรายการนี้ออกจากข้อมูลสำรองเมื่อคุณกลับมาสำรองข้อมูล

journal.cli.client.erase.backups.unchecked = ข้อผิดพลาด: เมื่อครู่ journal ของคุณตรวจข้อมูลสำรองไม่ได้ ลองอีกครั้ง หรือระบุ { $skip_backups } เพื่อลบโดยไม่ลบจากข้อมูลสำรองของคุณ

journal.cli.client.error.detail = ข้อผิดพลาด: { $detail }

journal.cli.client.error.malformed = อ่านการตอบกลับจาก journal ไม่ได้

journal.cli.client.error.not.set.up = journal ของคุณยังตั้งค่าไม่เสร็จ ตั้งค่าให้เสร็จแล้วลองอีกครั้ง

journal.cli.client.error.target.unavailable = เชื่อมต่อกับ journal ที่เลือกไม่ได้ ตรวจสอบว่าทำงานอยู่และซ็อกเก็ตหรือพอร์ตเป็นของ journal นั้น หากต้องการเลือกพอร์ต TCP ให้กำหนดค่า { $variable }

journal.cli.client.error.target.unavailable.v2 = เชื่อมต่อกับ journal ที่เลือกไม่ได้ ตรวจสอบให้แน่ใจว่า journal ของคุณกำลังทำงานอยู่ (รัน { $up_cmd } เปิดแอป journal หรือตรวจสอบด้วย { $doctor_cmd }) หรือกำหนดค่า { $variable } เพื่อเลือกพอร์ต TCP หากต้องการเชื่อมต่อเอเจนต์เขียนโค้ด ให้รัน { $mcp_cmd }

journal.cli.client.error.timeout = journal ตอบกลับไม่ทันเวลา

journal.cli.client.error.unreachable = เชื่อมต่อกับ journal ของคุณผ่าน { $http } ไม่ได้

journal.cli.client.error.unreachable.v2 = เชื่อมต่อกับ journal ของคุณผ่าน { $http } ไม่ได้ ตรวจสอบให้แน่ใจว่า journal กำลังทำงานอยู่ (รัน { $up_cmd } เปิดแอป journal หรือตรวจสอบด้วย { $doctor_cmd }) หากต้องการเชื่อมต่อเอเจนต์เขียนโค้ด ให้รัน { $mcp_cmd }

journal.cli.client.error.unreadable = journal ส่งข้อผิดพลาดที่อ่านไม่ได้กลับมา

journal.cli.client.lock.acquire = ขอล็อกไฟล์ประกอบไม่สำเร็จ: { $error }

journal.cli.client.lock.open = เปิดไฟล์ล็อกไม่ได้: { $error }

journal.cli.client.missing.argument = ข้อผิดพลาด: ขาดอาร์กิวเมนต์ { $argument }

journal.cli.client.network.cli.pair.join.hint = เชื่อมโยงอุปกรณ์นี้ด้วย:

journal.cli.client.network.cli.pair.local.network.closed = เริ่มจับคู่ไม่ได้ journal ของคุณปิดการเข้าถึงจากอุปกรณ์บนเครือข่ายของคุณ รัน `{ $call_open }` เพื่อจับคู่อีกอุปกรณ์ผ่านเครือข่าย หรือเปิดเครือข่ายส่วนตัวเพื่อจับคู่ผ่านรีเลย์

journal.cli.client.network.cli.pair.no.lan.address = เริ่มจับคู่ไม่ได้ ยังเชื่อมต่อกับ journal ของคุณผ่านที่อยู่เครือข่ายไม่ได้ เปิดเครือข่ายส่วนตัวเพื่อจับคู่จากที่ใดก็ได้ หรือเชื่อมต่ออุปกรณ์นี้กับเครือข่ายที่บ้าน

journal.cli.client.network.clients.empty = ไม่มีไคลเอนต์ที่ได้รับอนุญาต

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  พบล่าสุด { $when }

journal.cli.client.network.device.fingerprint.absent = ไม่มีอุปกรณ์ที่จับคู่ซึ่งมีลายนิ้วมือ { $fingerprint }

journal.cli.client.network.device.label.absent = ไม่มีอุปกรณ์ที่จับคู่ซึ่งมีป้ายชื่อ { $label }

journal.cli.client.network.device.label.cleared = ตั้งป้ายชื่ออุปกรณ์เป็น: (ล้างแล้ว)

journal.cli.client.network.device.label.set = ตั้งป้ายชื่ออุปกรณ์เป็น: { $label }

journal.cli.client.network.devices.empty = ยังไม่มีอุปกรณ์ที่เชื่อมโยง

journal.cli.client.network.devices.seen = - { $label } · เพิ่มเมื่อ { $added } · พบล่าสุด { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = อุปกรณ์ที่จับคู่: { $total } เครื่อง

journal.cli.client.network.journal.id = ID ของ journal:     { $id }

journal.cli.client.network.label.options = ข้อผิดพลาด: ระบุอย่างใดอย่างหนึ่งระหว่าง { $label } กับ { $clear }

journal.cli.client.network.linked.systems.heading = ระบบที่เชื่อมโยง:

journal.cli.client.network.listen.state = สถานะ { $protocol }: (เรียก { $convey } { $path } เพื่อดูสถานะปัจจุบัน)

journal.cli.client.network.local.network.open = journal ของคุณเปิดให้เข้าถึงจากอุปกรณ์บนเครือข่ายของคุณ อุปกรณ์บนเครือข่ายเดียวกันจับคู่กับ journal โดยตรงได้

journal.cli.client.network.local.network.this.pc = journal ของคุณปิดการเข้าถึงจากอุปกรณ์บนเครือข่ายของคุณ แอป { $brand } บนคอมพิวเตอร์เครื่องนี้ยังจับคู่ได้ และอุปกรณ์อื่นยังจับคู่ผ่านรีเลย์ได้เมื่อเปิดเครือข่ายส่วนตัว

journal.cli.client.network.local.network.windows.asks = windows อาจถามว่าจะให้ journal ใช้เครือข่ายของคุณหรือไม่ หากใช้บัญชีมาตรฐาน ผู้ดูแลระบบต้องอนุญาต หาก windows ไม่ถามและอุปกรณ์ยังเชื่อมต่อกับ journal ของคุณไม่ได้ การตั้งค่าก่อนหน้าใน windows อาจบล็อก journal อยู่ ผู้ดูแลระบบอนุญาตได้ใน { $security } ที่ { $firewall }

journal.cli.client.network.mark.none = ระบบจะสร้างข้อมูลระบุตัว journal ของคุณเมื่อยืนยันเครื่องหมายระหว่างการตั้งค่าครั้งแรก

journal.cli.client.network.mark.unavailable = เครื่องหมายของ journal ของคุณ: ตอนนี้ยังแสดงไม่ได้

journal.cli.client.network.observer.pause = ยังใช้ { $verb } ไม่ได้

journal.cli.client.network.operation = การดำเนินการ: { $phase }

journal.cli.client.network.option.float = ข้อผิดพลาด: ตัวเลือกต้องใช้ค่าทศนิยมแบบลอยตัว

journal.cli.client.network.pair.complete = คำขอจับคู่เสร็จแล้ว อุปกรณ์ควรปรากฏใน `{ $command }`

journal.cli.client.network.pair.device = อุปกรณ์: { $device }

journal.cli.client.network.pair.expired = หมดเวลา รหัสจับคู่หมดอายุแล้ว

journal.cli.client.network.pair.fingerprint = ลายนิ้วมือ { $ca }: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = เครื่องหมาย: { $mark }

journal.cli.client.network.pair.paired = จับคู่แล้ว: { $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent } { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }fingerprint: { $fingerprint }

journal.cli.client.network.pair.wait = กำลังรอระบบที่เชื่อมโยง…

journal.cli.client.network.portal.approve = ดำเนินการต่อเพื่ออนุมัติ → { $url }

journal.cli.client.network.posture.direct = รูปแบบการเชื่อมต่อ: โดยตรง

journal.cli.client.network.posture.private = รูปแบบการเชื่อมต่อ: เครือข่ายส่วนตัว

journal.cli.client.network.private.enrolled = ลงทะเบียนแล้ว: ใช่

journal.cli.client.network.private.link.needs.subscription = เครือข่ายส่วนตัวของคุณยังไม่เปิด และระบบบันทึกความยินยอมของคุณไว้แล้ว เปิดให้เสร็จในหน้าบริการ แล้วกลับมาเปิดที่นี่อีกครั้ง:

journal.cli.client.network.private.link.setting.up = กำลังตั้งค่าเครือข่ายส่วนตัวของคุณ...

journal.cli.client.network.private.link.subscribing = เครือข่ายส่วนตัวของคุณยังไม่เปิด และระบบบันทึกความยินยอมของคุณไว้แล้ว เปิดให้เสร็จในหน้าบริการภายในหนึ่งชั่วโมง แล้ว journal ของคุณจะรับการตั้งค่าเอง:

journal.cli.client.network.private.state.enabled = สถานะ: เปิดใช้งาน

journal.cli.client.network.private.state.inconsistent = สถานะ: ต้องซ่อม

journal.cli.client.network.private.state.not.enabled = สถานะ: ยังไม่ได้เปิดใช้งาน

journal.cli.client.network.private.state.other = สถานะ: { $state }

journal.cli.client.network.private.state.unknown = สถานะ: ไม่ทราบ

journal.cli.client.network.private.unenrolled = ลงทะเบียนแล้ว: ไม่

journal.cli.client.network.reach.direct = รูปแบบการเชื่อมต่อ: โดยตรง

journal.cli.client.network.reach.private = รูปแบบการเชื่อมต่อ: เครือข่ายส่วนตัว

journal.cli.client.network.relay.url = URL ของรีเลย์: { $url }

journal.cli.client.network.role.invalid = บทบาทไม่ถูกต้อง ต้องเป็นค่าใดค่าหนึ่งต่อไปนี้: { $phone }, { $observer }

journal.cli.client.network.status.enrolled = ลงทะเบียนแล้ว:      ใช่

journal.cli.client.network.status.network.enabled = เครือข่ายส่วนตัว: เปิดใช้งาน

journal.cli.client.network.status.network.inconsistent = เครือข่ายส่วนตัว: ต้องซ่อม

journal.cli.client.network.status.network.not.enabled = เครือข่ายส่วนตัว: ยังไม่ได้เปิดใช้งาน

journal.cli.client.network.status.network.other = เครือข่ายส่วนตัว: { $state }

journal.cli.client.network.status.network.unknown = เครือข่ายส่วนตัว: ไม่ทราบ

journal.cli.client.network.status.relay = URL ของรีเลย์:     { $url }

journal.cli.client.network.status.relay.absent = URL ของรีเลย์:     ไม่มี

journal.cli.client.network.status.unenrolled = ลงทะเบียนแล้ว:      ไม่

journal.cli.client.network.time.day = { $quantity ->
   *[other] { $quantity } วันที่แล้ว
}

journal.cli.client.network.time.hour = { $quantity ->
   *[other] { $quantity } ชั่วโมงที่แล้ว
}

journal.cli.client.network.time.minute = { $quantity ->
   *[other] { $quantity } นาทีที่แล้ว
}

journal.cli.client.network.time.month = { $quantity ->
   *[other] { $quantity } เดือนที่แล้ว
}

journal.cli.client.network.time.second = { $quantity ->
   *[other] { $quantity } วินาทีที่แล้ว
}

journal.cli.client.network.time.week = { $quantity ->
   *[other] { $quantity } สัปดาห์ที่แล้ว
}

journal.cli.client.network.timeout.integer = ข้อผิดพลาด: ตัวเลือก { $flag } ต้องใช้จำนวนเต็ม

journal.cli.client.network.unpaired = เลิกจับคู่แล้ว

journal.cli.client.option.required = ข้อผิดพลาด: ต้องระบุตัวเลือก { $option }

journal.cli.client.option.unknown = ข้อผิดพลาด: ไม่รู้จักตัวเลือก { $option }

journal.cli.client.option.value = ข้อผิดพลาด: ตัวเลือก { $option } ต้องระบุอาร์กิวเมนต์

journal.cli.client.port.invalid = { $variable } ต้องเป็นจำนวนเต็มตั้งแต่ 1 ถึง 65535

journal.cli.client.qr.too.large = ลิงก์ยาวเกินกว่าจะแสดงเป็นรหัส { $qr } ในเทอร์มินัล คัดลอกลิงก์ด้านบน

journal.cli.client.stdin.read = { $brand } แบบเนทีฟอ่าน { $input } ไม่สำเร็จ: { $error }

journal.cli.client.transport.timeout = { $method } { $path } เกินเวลาที่ { $service } บนเครื่องกำหนด (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } เกินเวลาที่ { $service } บนเครื่องกำหนด (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = ย้าย "{ $name }" ไปที่ถังขยะแล้ว

journal.cli.client.trash.moved.day = ย้าย "{ $name }" ไปที่ถังขยะแล้ว ระบบจะลบถาวรเมื่อถึง { $day } หากไม่มีการกู้คืน

journal.cli.client.trash.moved.failed = ย้าย "{ $name }" ไปที่ถังขยะแล้ว แต่ลบถาวรตอนนี้ไม่ได้

journal.cli.client.trash.moved.failed.day = ย้าย "{ $name }" ไปที่ถังขยะแล้ว แต่ลบถาวรตอนนี้ไม่ได้ ระบบจะลบถาวรเมื่อถึง { $day } หากไม่มีการกู้คืน

journal.cli.importer.arg.archive.conflict.commands = ไม่รู้จักอาร์กิวเมนต์: คำสั่งสำหรับคลังไฟล์เสียงขัดกัน

journal.cli.importer.arg.archive.conflict.flags = ไม่รู้จักอาร์กิวเมนต์: แฟล็กสำหรับคลังไฟล์เสียงขัดกัน

journal.cli.importer.arg.archive.identity.scope = --archive-identity ใช้ได้เฉพาะกับ --audio-archive

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity ต้องเป็นค่า SHA-256 ที่ใช้ระบุไฟล์

journal.cli.importer.arg.error = solstone journal importer: ข้อผิดพลาด: { $detail }

journal.cli.importer.arg.expected.one = อาร์กิวเมนต์ { $argument }: ต้องระบุหนึ่งค่า

journal.cli.importer.arg.facet.scope = --facet ใช้ได้เฉพาะเมื่อนำเข้าไฟล์เสียงหรือไฟล์ข้อความหนึ่งไฟล์ หรือนำเข้าข้อมูลร่างกาย

journal.cli.importer.arg.invalid.int = อาร์กิวเมนต์ { $flag }: ค่าจำนวนเต็มไม่ถูกต้อง: "{ $value }"

journal.cli.importer.arg.media.required = ต้องระบุอาร์กิวเมนต์ต่อไปนี้: media

journal.cli.importer.arg.offset.limit.scope = ไม่รู้จักอาร์กิวเมนต์: --offset/--limit ใช้ได้เฉพาะกับ --audio-archive-members

journal.cli.importer.arg.resume.scope = ไม่รู้จักอาร์กิวเมนต์: --resume ใช้ได้เฉพาะกับ --audio-archive

journal.cli.importer.arg.source.zone.scope = ไม่รู้จักอาร์กิวเมนต์: --source-zone ใช้ได้เฉพาะกับ --audio-archive

journal.cli.importer.arg.unrecognized = ไม่รู้จักอาร์กิวเมนต์: { $arguments }

journal.cli.importer.arg.usage = usage: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = ไฟล์เก็บถาวร { $run_id }: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.changed = ไฟล์เก็บถาวรเปลี่ยนหลังดูตัวอย่าง ให้ดูตัวอย่างอีกครั้ง

journal.cli.importer.audio.archive.complete.line2 = บันทึก { $parts } ใน { $tiles }; รอประมวลผล { $pending } รายการ ประมวลผลแล้ว { $processed } รายการ ใช้ไม่ได้ { $unavailable } รายการ ถูกปฏิเสธ { $rejected } รายการ

journal.cli.importer.audio.archive.dry.run.resume = ใช้ --audio-archive-status เพื่อตรวจสอบการรันที่เริ่มได้แล้ว

journal.cli.importer.audio.archive.failed = ทำงานกับคลังไฟล์เสียงไม่สำเร็จ: { $error }

journal.cli.importer.audio.archive.folder.needs.zone = การใช้โฟลเดอร์ต้องระบุ --source-zone

journal.cli.importer.audio.archive.left.out.header = ส่วนที่เว้นไว้:

journal.cli.importer.audio.archive.left.out.inline = ส่วนที่เว้นไว้: { $counts }

journal.cli.importer.audio.archive.members.failed = แสดงสมาชิกในคลังไฟล์เสียงไม่สำเร็จ: { $error }

journal.cli.importer.audio.archive.members.summary = สมาชิกในคลังไฟล์เสียง: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = ตัวอย่างคลังไฟล์เสียง: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.progress.saved = บันทึกแล้ว { $saved } จาก { $total } ({ $tiles })

journal.cli.importer.audio.archive.span.line = ช่วงเวลา: { $span }

journal.cli.importer.audio.archive.span.none = ไม่มี

journal.cli.importer.audio.archive.span.range = { $first } ถึง { $last }

journal.cli.importer.audio.archive.status.failed = ดูสถานะคลังไฟล์เสียงไม่สำเร็จ: { $error }

journal.cli.importer.audio.archive.status.summary = สถานะคลังไฟล์เสียง: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = เขตเวลาเปลี่ยนหลังดูตัวอย่าง ให้ดูตัวอย่างอีกครั้ง

journal.cli.importer.audio.complete = นำเข้าเสียงทั่วไปเสร็จแล้ว: { $outcome }

journal.cli.importer.audio.dropped.notice = นำเข้าไฟล์ที่บันทึกไว้ได้ไม่ครบ ช่วงที่นำเข้าไม่ได้อยู่ที่ { $ranges } นับจากต้นไฟล์ ส่วนอื่นอยู่ใน journal ของคุณแล้ว หากนำเข้าไฟล์นี้อีกครั้ง ส่วนเหล่านั้นจะซ้ำ

journal.cli.importer.audio.dropped.range = { $start } ถึง { $end }

journal.cli.importer.audio.failed = นำเข้าเสียงไม่สำเร็จ: { $error }

journal.cli.importer.audio.manifest.failed = บันทึกเสียงที่นำเข้าใน journal ของคุณแล้ว แต่ทำเครื่องหมายว่าไฟล์นี้นำเข้าแล้วไม่ได้ การนำเข้าอีกครั้งจะเพิ่มไฟล์ซ้ำ: { $error }

journal.cli.importer.audio.processing.failed = ประมวลผลเสียงที่นำเข้าไม่สำเร็จ: { $segments }

journal.cli.importer.audio.processing.stalled = เสียงที่นำเข้ายังประมวลผลอยู่เมื่อตัวนำเข้าหยุดรอ: { $segments }

journal.cli.importer.audio.runtime.failed = รันไทม์นำเข้าเสียงล้มเหลว: { $error }

journal.cli.importer.backends.header = แบ็กเอนด์ที่ซิงก์ได้:

journal.cli.importer.blog.by = โดย { $value }

journal.cli.importer.blog.choose = เลือก…

journal.cli.importer.blog.clock = เมื่อตั้งนาฬิกาย้อนหลัง รายการเหล่านี้ควรใช้เวลาใดในสองครั้ง?

journal.cli.importer.blog.comments = รวมความคิดเห็นพร้อมผู้เขียน

journal.cli.importer.blog.conflict = เพิ่มฉบับนี้ของ { $value } ลงใน journal ของคุณด้วยไหม?

journal.cli.importer.blog.current.mood = อารมณ์ที่บันทึกไว้: { $value }

journal.cli.importer.blog.current.music = เพลง: { $value }

journal.cli.importer.blog.description = นำเข้าโพสต์และความคิดเห็นจากบล็อกเก่าเข้าสู่ journal ของคุณ

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = ครั้งที่หนึ่ง

journal.cli.importer.blog.future = รายการที่ลงวันที่ในอนาคต

journal.cli.importer.blog.kept = journal ของคุณเก็บสำเนาไฟล์ส่งออกจากบล็อกไว้แล้ว

journal.cli.importer.blog.later = ครั้งที่สอง

journal.cli.importer.blog.links = สื่อที่เก็บเป็นลิงก์อ้างอิง: { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = รายการที่ไม่มีวันที่ที่ใช้ได้

journal.cli.importer.blog.missingid = รายการที่ไม่มี ID

journal.cli.importer.blog.name = ชื่อของบล็อกนี้ (ใช้ชื่อเดียวกันสำหรับไฟล์ส่งออกชุดอื่นของบล็อกนี้)

journal.cli.importer.blog.no = ไม่

journal.cli.importer.blog.on = ตอบกลับโพสต์ { $value }

journal.cli.importer.blog.originals = เก็บสำเนาของสื่อที่แนบมา

journal.cli.importer.blog.orphans = การตอบกลับที่ไม่มีโพสต์ตรงกันในไฟล์ส่งออกนี้: { $value }

journal.cli.importer.blog.other = เว็บไซต์บล็อกอื่น

journal.cli.importer.blog.partial = ดำเนินการต่อโดยไม่รวมรายการด้านบนไหม?

journal.cli.importer.blog.platform = บล็อกนี้มาจากเว็บไซต์ใด?

journal.cli.importer.blog.reply = ตอบกลับ

journal.cli.importer.blog.revised = รายการนี้อีกฉบับหนึ่ง

journal.cli.importer.blog.revision = เพิ่มฉบับนี้

journal.cli.importer.blog.skip = ข้ามฉบับนี้

journal.cli.importer.blog.skipped = รายการที่ข้าม: { $value }

journal.cli.importer.blog.undated = ไม่ทราบวันที่ตอบกลับ จึงแสดงในวันที่ของโพสต์

journal.cli.importer.blog.unplacedmedia = สื่อที่ไม่มีโพสต์ตรงกัน

journal.cli.importer.blog.untitled = โพสต์ไม่มีชื่อเรื่อง

journal.cli.importer.blog.yes = ใช่

journal.cli.importer.blog.zone = เขตเวลาที่บล็อกใช้

journal.cli.importer.body.apple.already.ran = การนำเข้าครั้งนี้ทำไปแล้ว จึงไม่ได้นำข้อมูลเข้า เริ่มการนำเข้าครั้งใหม่จากการ์ด Apple Health

journal.cli.importer.body.apple.card.only = --import-id ใช้ได้เฉพาะตอนบันทึกไฟล์ส่งออกจากการ์ด Apple Health จึงไม่ได้นำข้อมูลเข้า

journal.cli.importer.body.apple.preview.intro = ไฟล์นี้ดูเหมือนเป็นไฟล์ส่งออกจาก Apple Health เมื่อบันทึก ระบบจะอ่าน { $head } และ { $tail }

journal.cli.importer.body.apple.preview.moves = { $quantity ->
   *[other] ถ้าตอบใช่ ระบบอาจย้ายข้อมูลที่แสดงอยู่ใน facet อื่นได้สูงสุด { $count } รายการ
}

journal.cli.importer.body.apple.preview.span = ข้อมูลครอบคลุมตั้งแต่ { $first } ถึง { $last }: { $workouts } การนอนหลับ { $nights } ที่รวมจากระยะการนอนหลับ { $mindful } { $readings } { $daily } และ { $logged }

journal.cli.importer.body.apple.reads.daily = ยอดรวมรายวัน เช่น จำนวนก้าวและระยะทาง

journal.cli.importer.body.apple.reads.logged = รายการที่บันทึกไว้ เช่น อาหารและอาการ

journal.cli.importer.body.apple.reads.mindful = เวลาฝึกสติ

journal.cli.importer.body.apple.reads.readings = อัตราการเต้นของหัวใจและค่าอื่น ๆ ที่วัดได้

journal.cli.importer.body.apple.reads.sleep = การนอนหลับ

journal.cli.importer.body.apple.reads.workouts = การออกกำลังกาย

journal.cli.importer.body.apple.unknown.import = ไม่พบการนำเข้าตาม --import-id จึงไม่ได้นำข้อมูลเข้า

journal.cli.importer.body.apple.whole = การนำเข้าจาก Apple Health จะอ่านไฟล์ส่งออกทั้งหมดทุกครั้ง จึงไม่รับ --date-from, --date-to หรือ --force ไม่มีการบันทึกข้อมูล ให้รันอีกครั้งโดยไม่ใช้ตัวเลือกเหล่านี้

journal.cli.importer.body.apple.wrong.export = การนำเข้าที่ระบุไม่มีไฟล์ส่งออกนี้ จึงไม่ได้นำข้อมูลเข้า

journal.cli.importer.body.days.hidden = { $quantity ->
   *[other] ข้อมูลร่างกาย { $count } วันซ่อนอยู่ในไฟล์เก็บถาวร จึงซ่อนอยู่ใน journal นี้ด้วย
}

journal.cli.importer.body.facet.ask.existing = จัดเก็บการออกกำลังกาย การนอนหลับ และข้อมูลร่างกายอื่น ๆ ของคุณไว้ใน facet ที่คุณตั้งชื่อว่า { $facet } หรือไม่?

journal.cli.importer.body.facet.ask.make.body = สร้าง facet ร่างกายสำหรับการออกกำลังกาย การนอนหลับ และข้อมูลร่างกายอื่น ๆ ไหม?

journal.cli.importer.body.facet.ask.unmute = facet ร่างกายของคุณปิดเสียงอยู่ เปิดอีกครั้งสำหรับการออกกำลังกาย การนอนหลับ และข้อมูลร่างกายอื่น ๆ ไหม?

journal.cli.importer.body.facet.moves.body = { $quantity ->
    *[other] หากตอบใช่ อาจย้ายรายการข้อมูลที่แสดงในหน้ากิจกรรมอยู่แล้วได้สูงสุด { $count } รายการ จาก { $from }
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
   *[other] ถ้าตอบใช่ ระบบจะย้ายรายการออกกำลังกายที่จัดเก็บไว้แล้ว { $count } รายการ โดยย้ายจาก { $from }
}

journal.cli.importer.body.facet.no.means.body = หากตอบไม่ การออกกำลังกายและการนอนหลับใหม่จะไม่แสดงในหน้ากิจกรรม และเอเจนต์ที่จำกัดเฉพาะบาง facet จะไม่เห็นรายการเหล่านี้ แต่ค้นหาและหน้าร่างกายยังแสดงอยู่

journal.cli.importer.body.facet.no.means.strava = หากตอบไม่ การออกกำลังกายใหม่จะไม่แสดงในหน้ากิจกรรม จะไม่มีข้อมูลผู้คนหรือสิ่งของจากรายการเหล่านี้ และเอเจนต์ที่จำกัดเฉพาะบาง facet จะไม่เห็น แต่ค้นหาและหน้าร่างกายยังแสดงอยู่

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = บันทึกคำตอบของคุณไม่ได้: { $error }

journal.cli.importer.body.oura.bad.date = { $flag } ต้องใช้วันที่รูปแบบ 2026-01-31 แต่ { $text } ไม่อยู่ในรูปแบบนี้ ไม่ได้อ่านข้อมูล

journal.cli.importer.body.oura.date.to.needs.from = --date-to ต้องใช้ร่วมกับ --date-from ไม่ได้อ่านข้อมูล

journal.cli.importer.body.oura.range.future = ช่วงนี้เลยวันนี้ และ Oura ยังไม่มีข้อมูลในช่วงนั้น ไม่ได้อ่านข้อมูล

journal.cli.importer.body.oura.window.conflict = ใช้ --window-days หรือระบุวันที่อย่างใดอย่างหนึ่ง ห้ามใช้ทั้งคู่ ไม่ได้อ่านข้อมูล

journal.cli.importer.body.oura.window.zero = --window-days ต้องระบุอย่างน้อย 1 วัน ไม่ได้อ่านข้อมูล

journal.cli.importer.body.zones.hours = { $quantity ->
    *[other] ข้อมูลจาก { $source } ช่วง { $count } ชั่วโมงอาจแสดงผิดเวลา เพราะบันทึกในเขตเวลาที่ต่างจากเขตเวลาที่ journal นี้เก็บไว้สำหรับ { $source }
    }

journal.cli.importer.body.zones.under.hour = ข้อมูลจาก { $source } ช่วงไม่ถึง 1 ชั่วโมงอาจแสดงผิดเวลา เพราะบันทึกในเขตเวลาที่ต่างจากเขตเวลาที่ journal นี้เก็บไว้สำหรับ { $source }

journal.cli.importer.connect.available = แบ็กเอนด์ที่เชื่อมต่อได้: oura, plaud

journal.cli.importer.connect.oura.both.required = Oura ต้องใช้ทั้ง client ID และ client secret จึงไม่ได้บันทึกอะไร

journal.cli.importer.connect.oura.done = เชื่อมต่อ Oura แล้ว และบันทึกการเชื่อมต่อไว้ในการตั้งค่าของ journal นี้

journal.cli.importer.connect.oura.scopes = สิทธิ์ที่ขอ: { $scopes }

journal.cli.importer.connect.unknown.backend = ไม่รู้จักแบ็กเอนด์ที่ขอเชื่อมต่อ: { $backend }

journal.cli.importer.count.attendee = { $quantity ->
   *[other] ผู้เข้าร่วม { $count } คนแบบไม่นับซ้ำ
}

journal.cli.importer.count.calendar.event = { $quantity ->
   *[other] เหตุการณ์ในปฏิทิน { $count } รายการ
}

journal.cli.importer.count.conversation = { $quantity ->
   *[other] บทสนทนา { $count } รายการ
}

journal.cli.importer.count.daily.total = { $quantity ->
   *[other] ยอดรวมรายวัน { $count } รายการ
}

journal.cli.importer.count.day = { $quantity ->
   *[other] { $count } วัน
}

journal.cli.importer.count.entity = { $quantity ->
   *[other] เอนทิตี { $count } รายการ
}

journal.cli.importer.count.event = { $quantity ->
   *[other] เหตุการณ์ { $count } รายการ
}

journal.cli.importer.count.facet = { $quantity ->
   *[other] facet { $count } รายการ
}

journal.cli.importer.count.logged.entry = { $quantity ->
   *[other] รายการที่บันทึกไว้ { $count } รายการ
}

journal.cli.importer.count.member = { $quantity ->
   *[other] สมาชิกในไฟล์เก็บถาวร { $count } รายการ
}

journal.cli.importer.count.message = { $quantity ->
   *[other] ข้อความ { $count } ข้อความ
}

journal.cli.importer.count.mindful.session = { $quantity ->
   *[other] การฝึกสติ { $count } ครั้ง
}

journal.cli.importer.count.night = { $quantity ->
   *[other] { $count } คืน
}

journal.cli.importer.count.part = { $quantity ->
   *[other] ส่วน { $count } ส่วน
}

journal.cli.importer.count.pdf.document = { $quantity ->
   *[other] เอกสาร { $count } ฉบับ
}

journal.cli.importer.count.reading = { $quantity ->
   *[other] ค่าที่วัดได้ { $count } ค่า
}

journal.cli.importer.count.recording = { $quantity ->
   *[other] ไฟล์ที่บันทึกไว้ { $count } ไฟล์
}

journal.cli.importer.count.segment = { $quantity ->
   *[other] { $count } ช่วง
}

journal.cli.importer.count.source.byte = { $quantity ->
   *[other] ข้อมูลต้นทาง { $count } ไบต์
}

journal.cli.importer.count.tile = { $quantity ->
   *[other] ไทล์ { $count } รายการ
}

journal.cli.importer.count.total.page = { $quantity ->
   *[other] รวม { $count } หน้า
}

journal.cli.importer.count.warning = { $quantity ->
   *[other] คำเตือน { $count } รายการ
}

journal.cli.importer.count.workout = { $quantity ->
   *[other] การออกกำลังกาย { $count } ครั้ง
}

journal.cli.importer.desktop.exe.no.parent = ไฟล์เรียกทำงานปัจจุบันไม่มีไดเรกทอรีระดับบน

journal.cli.importer.desktop.missing.sibling = ไม่พบไฟล์เรียกทำงานในไดเรกทอรีเดียวกัน: { $path }

journal.cli.importer.embedded.body.refusal = การนำเข้าไฟล์ส่งออกจาก Apple Health และข้อมูล Oura ทำผ่าน journal บนคอมพิวเตอร์ จึงไม่มีการนำเข้าข้อมูล

journal.cli.importer.error.apple.inspect = ตรวจสอบไฟล์ส่งออก Apple Health ไม่ได้ ลองใหม่ด้วยไฟล์ส่งออกที่ถูกต้อง

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" ไม่ใช่ facet ที่ไม่ได้ปิดเสียงของคุณ จึงไม่ได้นำเข้าข้อมูล facet ที่ไม่ได้ปิดเสียง: { $enabled }

journal.cli.importer.error.facet.scope = --facet ใช้ได้เฉพาะกับไฟล์เสียง ไฟล์ข้อความธรรมดา หรือการนำเข้าข้อมูลร่างกาย จึงไม่ได้นำเข้าข้อมูล ให้นำเข้ารายการนี้โดยไม่ใช้ตัวเลือกดังกล่าว

journal.cli.importer.error.facets.unreadable = อ่าน facet ของคุณไม่ได้ จึงไม่ได้นำเข้าข้อมูล: { $error }

journal.cli.importer.error.no.facet.conflict = อาร์กิวเมนต์ --no-facet: ใช้ร่วมกับอาร์กิวเมนต์ --facet ไม่ได้

journal.cli.importer.error.no.facet.scope = --no-facet ใช้ได้เฉพาะกับการนำเข้าข้อมูลร่างกาย จึงไม่ได้นำเข้าข้อมูล ให้นำเข้ารายการนี้โดยไม่ใช้ตัวเลือกดังกล่าว

journal.cli.importer.error.preview.failed = ดูตัวอย่างการนำเข้าไม่ได้: { $error }

journal.cli.importer.error.stopped = หยุดการนำเข้าแล้ว

journal.cli.importer.error.timestamp.format = วันเวลาต้องอยู่ในรูปแบบ YYYYMMDD_HHMMSS

journal.cli.importer.error.timestamp.format.offset = วันเวลาต้องอยู่ในรูปแบบ YYYYMMDD_HHMMSS หรือเป็นวันเวลาพร้อมค่าชดเชย เช่น 2025-11-02T01:30:00-07:00

journal.cli.importer.error.unknown.source = ไม่รู้จักแหล่งข้อมูลที่จะนำเข้า: { $source }

journal.cli.importer.error.zone.changed.preview = เขตเวลาเปลี่ยนหลังดูตัวอย่าง ให้ดูตัวอย่างอีกครั้งก่อนนำเข้า

journal.cli.importer.facebook.added = รายการที่เพิ่มแล้ว: { $value }

journal.cli.importer.facebook.album = รูปภาพที่เพิ่มลงใน Facebook

journal.cli.importer.facebook.albumpicturesadded = รูปภาพที่มีเฉพาะในอัลบั้มของคุณและรวมไว้ใน journal แล้ว โดยแต่ละรูปจะแสดงตามวันที่เพิ่มลงใน Facebook: { $value }

journal.cli.importer.facebook.albumpicturesleft = รูปภาพในอัลบั้มของคุณที่ไม่ได้นำเข้าเพราะ journal ของคุณระบุไม่ได้ว่ารูปใดอยู่ในโพสต์ของคุณด้วย: { $value }

journal.cli.importer.facebook.already = นำเข้าไว้ก่อนแล้ว: { $value }

journal.cli.importer.facebook.archived = โพสต์บน Facebook ที่เก็บถาวร

journal.cli.importer.facebook.chatpicturesadded = รูปภาพที่รวมไว้กับแชทของคุณ: { $value }

journal.cli.importer.facebook.chatpicturesheld = รูปภาพในแชทที่ไม่ได้เพิ่มเพราะเคยนำเข้ารูปหรือข้อความนั้นแล้ว: { $value }

journal.cli.importer.facebook.chatpicturesleft = รูปภาพในแชทที่ไม่ได้นำเข้าเพราะเจอร์นัลของคุณบอกไม่ได้แน่ชัดว่าเป็นของแชทหรือข้อความใด: { $value }

journal.cli.importer.facebook.chatpicturesover = รูปภาพที่ไม่ได้นำเข้าเพราะแชทในช่วงห้านาทีนำเข้าได้เพียง 20 รูป: { $value }

journal.cli.importer.facebook.chats = แชท Messenger ที่ไม่ได้นำเข้า: { $value }

journal.cli.importer.facebook.comment = ความคิดเห็นบน Facebook

journal.cli.importer.facebook.dated = วันที่ที่คุณระบุไว้: { $value }

journal.cli.importer.facebook.description = นำเข้าโพสต์ ความคิดเห็น งานกิจกรรม และแชท Messenger ของคุณจากไฟล์ส่งออกของ Facebook

journal.cli.importer.facebook.edited = มีการแก้ไขหลังจากที่คุณนำเข้าครั้งแรก เก็บไว้ตามเดิม: { $value }

journal.cli.importer.facebook.event = งานกิจกรรมบน Facebook

journal.cli.importer.facebook.friend = เพื่อนใหม่บน Facebook

journal.cli.importer.facebook.going = คุณตอบว่าจะไป

journal.cli.importer.facebook.group = กลุ่ม: { $value }

journal.cli.importer.facebook.groupcomment = ความคิดเห็นในกลุ่ม Facebook

journal.cli.importer.facebook.groupjoin = เข้าร่วมกลุ่ม Facebook

journal.cli.importer.facebook.grouppost = โพสต์ในกลุ่ม Facebook

journal.cli.importer.facebook.held = นี่คือแชทที่คุณนำเข้าไว้แล้ว หรือเป็นอีกแชทหนึ่งในไฟล์ส่งออกนี้ { $value }

journal.cli.importer.facebook.heldchoose = ยังไม่ตอบ ให้เว้นไว้

journal.cli.importer.facebook.heldlater = แชทอื่นที่ต้องถามคุณ เว้นไว้ก่อน: { $value } นำเข้าไฟล์ส่งออกนี้อีกครั้งเพื่อตอบเกี่ยวกับแชทเหล่านี้

journal.cli.importer.facebook.heldseparate = ไม่ใช่ เป็นคนละแชท

journal.cli.importer.facebook.heldthat = ใช่ แชทเดียวกับ { $value }

journal.cli.importer.facebook.heldwaiting = แชทที่เว้นไว้จนกว่าคุณจะตอบ: { $value }

journal.cli.importer.facebook.hosted = คุณเป็นผู้จัดงานกิจกรรมนี้

journal.cli.importer.facebook.html = ไฟล์ส่งออกนี้อยู่ในรูปแบบ HTML ส่งออกข้อมูลของคุณอีกครั้งแล้วเลือก JSON เป็นรูปแบบ

journal.cli.importer.facebook.inalbum = อัลบั้ม: { $value }

journal.cli.importer.facebook.media = รูปภาพ วิดีโอ และไฟล์เสียงที่ไม่ได้นำเข้า: { $value }

journal.cli.importer.facebook.mediaonly = ZIP นี้มีแค่รูปภาพและวิดีโอ ในหน้านำเข้า ให้เริ่มจาก ZIP ที่มีโพสต์หรือแชทของคุณ แล้วเพิ่มไฟล์นี้เข้าไปก่อนเริ่มการนำเข้า

journal.cli.importer.facebook.messages = ข้อความที่จะเพิ่ม: { $value }

journal.cli.importer.facebook.messagesadded = ข้อความที่เพิ่มแล้ว: { $value }

journal.cli.importer.facebook.messagesalready = ข้อความที่นำเข้าไว้ก่อนแล้ว: { $value }

journal.cli.importer.facebook.messagesedited = ข้อความที่มีการแก้ไขหลังจากที่คุณนำเข้าครั้งแรก เก็บไว้ตามเดิม: { $value }

journal.cli.importer.facebook.messagesundated = ข้อความที่เว้นไว้เพราะไม่มีวันที่ที่ใช้ได้: { $value }

journal.cli.importer.facebook.newchats = แชท Messenger ที่มีข้อความให้เพิ่ม: { $value }

journal.cli.importer.facebook.nothing = ไม่มีโพสต์ ความคิดเห็น งานกิจกรรม หรือแชทให้นำเข้าจากไฟล์ส่งออกนี้

journal.cli.importer.facebook.notyours = แชทที่คุณไม่เคยเขียน เว้นไว้: { $value }

journal.cli.importer.facebook.otherpage = โพสต์บน Facebook ในเพจหรือโปรไฟล์อื่น

journal.cli.importer.facebook.otherpeople = โพสต์ที่คนอื่นเขียนบนไทม์ไลน์ของคุณ ที่เว้นไว้: { $value }

journal.cli.importer.facebook.partial = ดำเนินการต่อโดยไม่รวมไฟล์ที่อ่านไม่ได้

journal.cli.importer.facebook.picturechoice = รูปภาพในโพสต์และอัลบั้มของคุณ

journal.cli.importer.facebook.picturechoicechats = รูปภาพในไฟล์ส่งออกนี้

journal.cli.importer.facebook.pictures = รูปภาพและวิดีโอที่ไม่ได้นำเข้า: { $value }

journal.cli.importer.facebook.picturesadded = รูปภาพที่รวมไว้กับโพสต์ของคุณ: { $value }

journal.cli.importer.facebook.pictureselsewhere = รูปภาพที่หาไม่พบ (อาจอยู่ใน ZIP อื่นของไฟล์ส่งออกชุดนี้): { $value }

journal.cli.importer.facebook.picturesheld = รูปภาพที่ไม่ได้เพิ่มเพราะเคยนำเข้าโพสต์แล้ว: { $value }

journal.cli.importer.facebook.picturesinchats = นำเข้าสำเนาขนาดเล็กของรูปภาพในโพสต์และอัลบั้มของคุณ และในแชทที่คุณนำเข้า

journal.cli.importer.facebook.picturesmissing = รูปภาพที่ไม่ได้นำเข้าเพราะหาไม่พบ: { $value }

journal.cli.importer.facebook.picturesnone = ไม่ต้องนำเข้า

journal.cli.importer.facebook.picturesnoroom = คอมพิวเตอร์ที่เก็บเจอร์นัลของคุณมีพื้นที่ว่างไม่พอสำหรับรูปภาพเหล่านี้ เพิ่มพื้นที่ว่างหรือเลือกไม่นำเข้ารูปภาพ

journal.cli.importer.facebook.picturesonposts = นำเข้าสำเนาขนาดเล็กของรูปภาพในโพสต์และอัลบั้มของคุณ

journal.cli.importer.facebook.picturesover = รูปภาพที่ไม่ได้นำเข้าเพราะโพสต์ในช่วงห้านาทีนำเข้าได้เพียง 20 รูป: { $value }

journal.cli.importer.facebook.picturesposts = นำเข้าสำเนาขนาดเล็ก

journal.cli.importer.facebook.picturesunusable = รูปภาพที่ไม่ได้นำเข้าเพราะใหญ่เกินไป เคลื่อนไหว หรืออ่านไม่ได้: { $value }

journal.cli.importer.facebook.place = สถานที่: { $value }

journal.cli.importer.facebook.post = โพสต์บน Facebook

journal.cli.importer.facebook.reach = นำเข้าแชท Messenger ย้อนหลังไปถึงเมื่อใด

journal.cli.importer.facebook.reachall = ทั้งหมด

journal.cli.importer.facebook.reachchoose = เลือกช่วงเวลาย้อนหลัง

journal.cli.importer.facebook.reachfive = 5 ปีที่ผ่านมา

journal.cli.importer.facebook.reachnone = ไม่นำเข้าแชท

journal.cli.importer.facebook.reachone = 1 ปีที่ผ่านมา

journal.cli.importer.facebook.reachthree = 3 ปีที่ผ่านมา

journal.cli.importer.facebook.reaction = การแสดงความรู้สึกบน Facebook

journal.cli.importer.facebook.reel = คลิป Reels บน Facebook

journal.cli.importer.facebook.several = ZIP นี้มีไฟล์ส่งออกของ Facebook มากกว่าหนึ่งชุด นำเข้าแต่ละชุดเป็น ZIP แยกกัน

journal.cli.importer.facebook.small = รวมการแสดงความรู้สึก เพื่อนใหม่ และกลุ่มที่คุณเข้าร่วม

journal.cli.importer.facebook.smallfound = การแสดงความรู้สึก เพื่อนใหม่ และกลุ่มที่เข้าร่วม ที่เว้นไว้: { $value }

journal.cli.importer.facebook.span = วันที่ในไฟล์ส่งออกนี้: { $value }

journal.cli.importer.facebook.story = สตอรี่บน Facebook

journal.cli.importer.facebook.trash = โพสต์ในถังขยะ Facebook ของคุณ ที่เว้นไว้: { $value }

journal.cli.importer.facebook.twoyou = แชทที่เว้นไว้เพราะมีสองคนในแชทใช้ชื่อเดียวกับคุณ: { $value }

journal.cli.importer.facebook.undated = รายการที่เว้นไว้เพราะไม่มีวันที่ที่ใช้ได้: { $value }

journal.cli.importer.facebook.unnamed = แชทที่ไม่มีชื่อ

journal.cli.importer.facebook.unreadable = อ่านไฟล์เหล่านี้ไม่ได้: { $value }

journal.cli.importer.facebook.unrecognized = รายการที่เว้นไว้เพราะ journal ยังอ่านไม่ได้: { $value }

journal.cli.importer.facebook.unsent = ข้อความที่ยกเลิกการส่ง เว้นไว้: { $value }

journal.cli.importer.facebook.upcoming = งานกิจกรรมที่ยังไม่เกิดขึ้น ที่เว้นไว้: { $value } นำเข้าไฟล์ส่งออกที่ใหม่กว่าในภายหลังเพื่อเพิ่ม

journal.cli.importer.facebook.who = ชื่อใดเป็นของคุณในแชทเหล่านี้

journal.cli.importer.facebook.whochoose = เลือกชื่อของคุณ

journal.cli.importer.facebook.whosure = { $value } (อยู่ในทุกแชท)

journal.cli.importer.facebook.with = แท็ก: { $value }

journal.cli.importer.facebook.wordless = ข้อความที่ไม่มีคำ เช่น รูปภาพและสติกเกอร์ เว้นไว้: { $value }

journal.cli.importer.facebook.yourname = ชื่อของคุณในแชทเหล่านี้: { $value }

journal.cli.importer.force.day.notice = หมายเหตุ: ไฟล์นี้ลงวันที่ { $fresh } แต่การนำเข้าก่อนหน้าใช้ { $stored } การนำเข้าด้วย --force ครั้งนี้จะใช้ { $planned } ระบบจะไม่ย้ายช่วงที่มีอยู่

journal.cli.importer.force.pdf.day.notice = หมายเหตุ: ชื่อไฟล์ระบุวันที่ { $fresh } แต่การนำเข้าก่อนหน้าใช้ { $stored } วันที่ใน PDF อาจทำให้เลือกวันอื่น ใช้ --timestamp เพื่อกำหนดวันที่ ระบบจะไม่ย้ายช่วงที่มีอยู่

journal.cli.importer.generic.text.complete = นำเข้าข้อความทั่วไปเสร็จแล้ว: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = ไม่พบเวลาของช่วงการพูดในไฟล์นี้ จึงนำเข้าเป็นช่วงเดียว ณ เวลาเริ่มนำเข้า โดยคงข้อความแต่ละบรรทัดตามต้นฉบับ

journal.cli.importer.generic.text.untimed.line2 = หากข้อความถอดเสียงระบุเวลาในรูปแบบที่ journal ยังอ่านไม่ได้ ขอให้เราเพิ่มการรองรับได้ที่: { $url }

journal.cli.importer.help.opt.archive.members = { $indent }แสดงสมาชิกของการรันนำเข้าคลังไฟล์เสียง (ใช้กับ --offset และ --limit)

journal.cli.importer.help.opt.archive.status = { $indent }แสดงสถานะแบบย่อของการรันนำเข้าคลังไฟล์เสียง

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  นำเข้าโฟลเดอร์ไฟล์เสียง Ogg Opus หรือแมนิเฟสต์ JSON

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }โฟลเดอร์: ต้องใช้ชื่อไฟล์แบบ Limitless และ --source-zone

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }แมนิเฟสต์: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }หรือใช้ local_civil และ source_zone สำหรับเวลาของรายการ

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }ใช้พาธสัมบูรณ์หรือพาธสัมพันธ์กับแมนิเฟสต์

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }เวลาที่ระบุในแมนิเฟสต์มีผลก่อนเวลาจากชื่อไฟล์

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }รองรับ Ogg Opus สตรีมเดียวแบบโมโนหรือสเตอริโอ ข้ามรูปแบบคอนเทนเนอร์อื่น

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }แสดงขนาดก่อนบันทึก โดย --dry-run จะไม่บันทึกอะไร

journal.cli.importer.help.opt.auto = { $indent }--auto                ใช้ตราประทับเวลาที่ตรวจพบ

journal.cli.importer.help.opt.backends = { $indent }--backends            แสดงแบ็กเอนด์ของตัวนำเข้าที่ซิงก์ได้

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   ยืนยันว่าการรันนี้บันทึกผลการนำเข้าข้อมูลร่างกายที่ละเอียดอ่อนได้

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            เปิดบันทึกการดีบัก

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  เมื่ออ่านวันที่จากไฟล์ไม่ได้ ให้ข้ามไฟล์ (ออกด้วยรหัส 0)

journal.cli.importer.help.opt.deterministic.line2 = { $indent }แทนการรายงานว่าล้มเหลว

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             แสดงสิ่งที่จะนำเข้าโดยไม่เขียนลง journal

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         จัดไฟล์เสียง ไฟล์ข้อความ หรือข้อมูลร่างกายที่นำเข้าไว้ใน FACET

journal.cli.importer.help.opt.facet.line2 = { $indent }ซึ่งเป็น facet ที่คุณไม่ได้ปิดเสียง แทนการให้ journal ของคุณเลือก

journal.cli.importer.help.opt.facet.line3 = { $indent }(สำหรับข้อมูลร่างกาย: ใช้ facet ที่จำไว้ หรือไม่ใช้ facet)

journal.cli.importer.help.opt.force = { $indent }--force               นำเข้าอีกครั้ง ช่วงเดิมของไฟล์ที่บันทึกไว้ยังอยู่ จึงเก็บไฟล์นั้นสองครั้ง ส่วนแหล่งข้อมูลร่างกายจะสร้างการนำเข้าแยก

journal.cli.importer.help.opt.help = { $indent }-h, --help            แสดงวิธีใช้และออก

journal.cli.importer.help.opt.json.line1 = { $indent }--json                แสดงผลเป็น JSON เมื่อบันทึกไฟล์เก็บถาวร จะแสดงออบเจ็กต์ความคืบหน้า

journal.cli.importer.help.opt.json.line2 = { $indent }และผลสุดท้าย โดยแสดงออบเจ็กต์ JSON หนึ่งรายการต่อบรรทัด

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         จำนวนสมาชิกสูงสุดที่จะแสดง (ค่าเริ่มต้น 100 สูงสุด 1000)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      แสดงตัวนำเข้าไฟล์ที่ใช้ได้

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            ไม่จัดข้อมูลร่างกายที่นำเข้าลง facet ใด

journal.cli.importer.help.opt.no.facet.line2 = { $indent }โดยไม่ใช้ค่าเริ่มต้นที่จำไว้

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       ตำแหน่งสมาชิกเริ่มต้นสำหรับแสดงรายการ

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    บันทึกส่วนที่ยังขาดตามแผนที่ตรึงไว้สำหรับคลังไฟล์เสียง

journal.cli.importer.help.opt.save = { $indent }--save                เมื่อใช้กับ --sync: ดาวน์โหลดและนำเข้าไฟล์ใหม่ (ค่าเริ่มต้นคือจำลองการทำงาน)

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       จำเป็นสำหรับรูปแบบที่ต้องระบุแหล่งที่มา (ics, ไฟล์ส่งออกแชต, รูปภาพ, PDF)

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    เขตเวลาของโฟลเดอร์ไฟล์เสียงหรือเวลาท้องถิ่น (เช่น America/New_York)

journal.cli.importer.help.opt.timestamp = { $indent }ไฟล์ .txt/.md ทั่วไปใช้ตัวเลือกนี้ หรือใช้ --auto เพื่อใช้วันเวลาที่ตรวจพบ (--timestamp YYYYMMDD_HHMMSS หรือวันเวลาพร้อมค่าชดเชย เช่น 2025-11-02T01:30:00-07:00)

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         เปิดการแสดงผลแบบละเอียด

journal.cli.importer.help.options.header = ตัวเลือก:

journal.cli.importer.help.positional.header = อาร์กิวเมนต์ตามตำแหน่ง:

journal.cli.importer.help.positional.media = { $indent }media                 พาธไฟล์เสียงหรือข้อความ

journal.cli.importer.help.summary = นำเข้าไฟล์สื่อไปยัง journal

journal.cli.importer.help.usage = usage: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.keep.added = โน้ตและรายการที่เพิ่มแล้ว: { $value }

journal.cli.importer.keep.additional = รายละเอียดอื่นที่พบในโน้ตเหล่านี้: { $value }

journal.cli.importer.keep.already = โน้ตที่มีอยู่ใน journal ของคุณแล้ว: { $value }

journal.cli.importer.keep.archived = รวมโน้ตที่เก็บถาวร

journal.cli.importer.keep.calendar = หากต้องการนำเข้าปฏิทิน ให้เลือกการนำเข้าปฏิทิน

journal.cli.importer.keep.description = นำเข้าโน้ต Google Keep จากไฟล์ ZIP ของ Google Takeout

journal.cli.importer.keep.keep.attachments = เก็บสำเนาของไฟล์แนบ

journal.cli.importer.keep.labels = ป้ายกำกับในไฟล์ส่งออกนี้: { $value }

journal.cli.importer.keep.match = ต้องการให้ journal เพิ่ม { $value } อย่างไร?

journal.cli.importer.keep.media.failed = อ่าน { $value } ไม่ได้ ไฟล์ที่คุณอัปโหลดยังอยู่

journal.cli.importer.keep.missing = นำเข้าไฟล์เหล่านี้ไม่ได้: { $value }

journal.cli.importer.keep.no = ไม่

journal.cli.importer.keep.other = โฟลเดอร์อื่นที่เว้นไว้แล้วจากการนำเข้าครั้งนี้: { $value }

journal.cli.importer.keep.partial = ดำเนินการต่อด้วยโน้ตและไฟล์แนบที่มีอยู่

journal.cli.importer.keep.pending = การนำเข้าก่อนหน้านี้กำลังทำอยู่ ลองอีกครั้งเมื่อเสร็จ

journal.cli.importer.keep.product = รวม Google Keep

journal.cli.importer.keep.retained = ไฟล์แนบต้นฉบับที่เก็บไว้: { $value }

journal.cli.importer.keep.retention = ตัวเลือกนี้ใช้กับไฟล์แนบในโน้ตที่รวมอยู่ในการนำเข้าครั้งนี้ journal จะเว้นไฟล์อื่นใน ZIP ออกไป

journal.cli.importer.keep.revision.of = เพิ่มเป็นฉบับแก้ไขของ { $value }

journal.cli.importer.keep.separate = เพิ่มเป็นโน้ตแยกต่างหาก

journal.cli.importer.keep.stale = การนำเข้าของคุณเปลี่ยนไปแล้ว ตรวจทานอีกครั้งก่อนเริ่ม

journal.cli.importer.keep.trash = รวมโน้ตจากถังขยะ

journal.cli.importer.keep.untitled = โน้ตไม่มีชื่อ

journal.cli.importer.keep.yes = ใช่

journal.cli.importer.linkedin.added = รายการที่เพิ่มแล้ว: { $value }

journal.cli.importer.linkedin.already = นำเข้าไว้ก่อนแล้ว: { $value }

journal.cli.importer.linkedin.article = บทความบน LinkedIn

journal.cli.importer.linkedin.articleundated = ไฟล์ส่งออกไม่ได้บอกว่าบทความนี้เผยแพร่เมื่อใด

journal.cli.importer.linkedin.badrows = รายการที่เว้นไว้เพราะอ่านไม่ได้: { $value }

journal.cli.importer.linkedin.basic = ไฟล์ส่งออกนี้ไม่มีโพสต์ ความคิดเห็น หรือการแสดงความรู้สึก หากคุณขอไฟล์เก็บถาวรข้อมูลชุดที่ใหญ่กว่า LinkedIn จะส่งสิ่งเหล่านั้นมาในอีเมลฉบับที่สอง ภายในไม่เกิน 2 วันหลังจากนั้น นำเข้า ZIP นั้นด้วย ระบบจะเพิ่มเฉพาะรายการใหม่

journal.cli.importer.linkedin.career = โปรไฟล์ LinkedIn ของคุณ

journal.cli.importer.linkedin.careernote = สิ่งที่โปรไฟล์ของคุณระบุไว้ในวันที่ { $value } ไม่ใช่เหตุการณ์ที่เกิดขึ้นในวันนั้น

journal.cli.importer.linkedin.chats = แชต LinkedIn ที่ไม่ได้นำเข้า: { $value }

journal.cli.importer.linkedin.comment = ความคิดเห็นบน LinkedIn

journal.cli.importer.linkedin.companyfollow = การติดตามบริษัทบน LinkedIn

journal.cli.importer.linkedin.connectedwith = เชื่อมต่อกับ { $value } บน LinkedIn

journal.cli.importer.linkedin.connections = คนรู้จักใหม่บน LinkedIn: { $value }

journal.cli.importer.linkedin.course = หลักสูตร LinkedIn Learning ที่เรียนจบแล้ว

journal.cli.importer.linkedin.description = นำเข้าโพสต์ ความคิดเห็น คนรู้จัก งานกิจกรรม และข้อความของคุณจากไฟล์ส่งออกของ LinkedIn

journal.cli.importer.linkedin.drafts = ฉบับร่างบทความ ที่เว้นไว้: { $value }

journal.cli.importer.linkedin.edited = มีการแก้ไขหลังจากที่คุณนำเข้าครั้งแรก เก็บไว้ตามเดิม: { $value }

journal.cli.importer.linkedin.endorsementgiven = คำรับรองทักษะบน LinkedIn ที่คุณให้

journal.cli.importer.linkedin.endorsementreceived = คำรับรองทักษะบน LinkedIn ที่คุณได้รับ

journal.cli.importer.linkedin.event = งานกิจกรรมบน LinkedIn

journal.cli.importer.linkedin.eventnote = อยู่ในรายการงานกิจกรรมบน LinkedIn ของคุณ ไฟล์ส่งออกไม่ได้บอกว่าคุณไปหรือไม่

journal.cli.importer.linkedin.facts = ในหน้าของแต่ละคน แสดงว่าคุณเชื่อมต่อกันเมื่อใด และตำแหน่งงานที่ LinkedIn ระบุไว้หากมีในไฟล์ส่งออก

journal.cli.importer.linkedin.jobapplication = การสมัครงานบน LinkedIn

journal.cli.importer.linkedin.jobs = รวมงานที่คุณสมัครหรือบันทึกไว้

journal.cli.importer.linkedin.jobsfound = งานที่คุณสมัครหรือบันทึกไว้ ที่เว้นไว้: { $value }

journal.cli.importer.linkedin.left = ไฟล์อื่นในไฟล์ส่งออกนี้ที่ไม่ได้เปิด: { $value }

journal.cli.importer.linkedin.listedthen = LinkedIn ระบุ { $value } ณ { $day }

journal.cli.importer.linkedin.matched = คนใน journal ของคุณที่มีชื่อเต็มตรงกับคนรู้จักบน LinkedIn: { $value } จำนวนนี้จะเปลี่ยนไปเมื่อคนใน journal ของคุณเปลี่ยน

journal.cli.importer.linkedin.media = ไม่ได้นำเข้ารูปภาพหรือวิดีโอที่มาพร้อมกับรายการนี้

journal.cli.importer.linkedin.memberfollow = การติดตามบน LinkedIn

journal.cli.importer.linkedin.messagedrafts = ฉบับร่างข้อความที่เว้นไว้: { $value }

journal.cli.importer.linkedin.messagesadded = ข้อความที่เพิ่มแล้ว: { $value }

journal.cli.importer.linkedin.namelessnotes = โน้ตในคำเชิญที่เว้นไว้เพราะไฟล์ส่งออกไม่ได้บอกว่าอยู่ในแชตใด: { $value }

journal.cli.importer.linkedin.newchats = แชต LinkedIn ที่มีข้อความให้เพิ่ม: { $value }

journal.cli.importer.linkedin.nothing = ไฟล์นี้ดูไม่ใช่ไฟล์เก็บถาวรข้อมูลชุดที่ใหญ่กว่าของ LinkedIn ขอไฟล์ชุดนั้นแล้วนำเข้า ZIP นั้น

journal.cli.importer.linkedin.partial = ดำเนินการต่อโดยไม่รวมไฟล์ที่อ่านไม่ได้

journal.cli.importer.linkedin.post = โพสต์บน LinkedIn

journal.cli.importer.linkedin.reach = นำเข้าข้อความ LinkedIn ย้อนหลังไปถึงเมื่อใด

journal.cli.importer.linkedin.reaction = การแสดงความรู้สึกบน LinkedIn

journal.cli.importer.linkedin.reactioncelebrate = การแสดงความรู้สึก: ร่วมยินดี

journal.cli.importer.linkedin.reactioncurious = การแสดงความรู้สึก: อยากรู้

journal.cli.importer.linkedin.reactionfunny = การแสดงความรู้สึก: ตลกขบขัน

journal.cli.importer.linkedin.reactioninsightful = การแสดงความรู้สึก: ให้แง่คิด

journal.cli.importer.linkedin.reactionlike = การแสดงความรู้สึก: ชอบ

journal.cli.importer.linkedin.reactionlove = การแสดงความรู้สึก: รัก

journal.cli.importer.linkedin.reactionsupport = การแสดงความรู้สึก: สนับสนุน

journal.cli.importer.linkedin.receivedfrom = { $value } เขียนเกี่ยวกับคุณ:

journal.cli.importer.linkedin.recommendationgiven = หนังสือแนะนำบน LinkedIn ที่คุณเขียน

journal.cli.importer.linkedin.recommendationreceived = หนังสือแนะนำบน LinkedIn เกี่ยวกับคุณ

journal.cli.importer.linkedin.repost = รีโพสต์บน LinkedIn

journal.cli.importer.linkedin.savedjob = งานที่บันทึกไว้บน LinkedIn

journal.cli.importer.linkedin.sectioncertification = ประกาศนียบัตร

journal.cli.importer.linkedin.sectioneducation = การศึกษา

journal.cli.importer.linkedin.sectionheadline = พาดหัวโปรไฟล์

journal.cli.importer.linkedin.sectionposition = ตำแหน่งงาน

journal.cli.importer.linkedin.sectionproject = โครงการ

journal.cli.importer.linkedin.sectionpublication = ผลงานตีพิมพ์

journal.cli.importer.linkedin.sectionskill = ทักษะ

journal.cli.importer.linkedin.sectionsummary = สรุป

journal.cli.importer.linkedin.several = ZIP นี้มีไฟล์ส่งออกของ LinkedIn มากกว่าหนึ่งชุด นำเข้าแต่ละชุดเป็น ZIP แยกกัน

journal.cli.importer.linkedin.small = รวมการแสดงความรู้สึก การโหวตในโพล การติดตาม คำรับรองทักษะ และหลักสูตรที่เรียนจบแล้ว

journal.cli.importer.linkedin.smallfound = การแสดงความรู้สึก การโหวตในโพล การติดตาม คำรับรองทักษะ และหลักสูตรที่เรียนจบแล้ว ที่เว้นไว้: { $value }

journal.cli.importer.linkedin.span = วันที่ในไฟล์ส่งออกนี้: { $value }

journal.cli.importer.linkedin.twoyou = แชตที่เว้นไว้เพราะในนั้นมีสองโปรไฟล์ที่อาจเป็นของคุณ: { $value }

journal.cli.importer.linkedin.undated = รายการที่เว้นไว้เพราะไม่มีวันที่ที่ใช้ได้: { $value }

journal.cli.importer.linkedin.unfollowed = เลิกติดตามแล้วในภายหลัง

journal.cli.importer.linkedin.unnamed = คนรู้จักบน LinkedIn ที่เว้นไว้เพราะไฟล์ส่งออกไม่ได้ระบุชื่อ: { $value }

journal.cli.importer.linkedin.unplaced = โพสต์ ความคิดเห็น การแสดงความรู้สึก การโหวต และรีโพสต์ที่เว้นไว้เพราะเวลาเชื่อถือไม่ได้: { $value }

journal.cli.importer.linkedin.unplacedmessages = ข้อความที่เว้นไว้เพราะไฟล์ส่งออกไม่ได้บอกว่าอยู่ในแชตใด: { $value }

journal.cli.importer.linkedin.unreadable = อ่านไฟล์เหล่านี้ไม่ได้: { $value }

journal.cli.importer.linkedin.upcoming = งานกิจกรรมที่ยังไม่เกิดขึ้น ที่เว้นไว้: { $value } นำเข้าไฟล์ส่งออกที่ใหม่กว่าในภายหลังเพื่อเพิ่ม

journal.cli.importer.linkedin.vote = การโหวตในโพลบน LinkedIn

journal.cli.importer.mem.description = นำเข้าโน้ตและรูปภาพของคุณจากไฟล์ส่งออกของ Mem

journal.cli.importer.mem.nothing = ไฟล์นี้ดูไม่ใช่ ZIP ที่ Mem สร้างเมื่อส่งออกไปยังคอมพิวเตอร์ของคุณ ใน Mem ให้เริ่มการส่งออกใหม่ เลือก "My Computer" แล้วนำเข้า ZIP นั้นตามเดิม

journal.cli.importer.mem.added = โน้ตที่เพิ่มแล้ว: { $value }

journal.cli.importer.mem.span = วันที่ของโน้ตเหล่านี้: { $value }

journal.cli.importer.mem.incomplete = Mem ใส่ทุกอย่างลงในไฟล์ส่งออกนี้ไม่ได้ หาก ZIP มี export-report.md ไฟล์นั้นจะบอกว่าขาดอะไรไป

journal.cli.importer.mem.already = โน้ตที่มีอยู่ใน journal ของคุณแล้ว: { $value }

journal.cli.importer.mem.undated = โน้ตที่เว้นไว้เพราะไม่มีวันที่ที่ใช้ได้: { $value }

journal.cli.importer.mem.unread = โน้ตที่เว้นไว้เพราะอ่านไม่ได้: { $value }

journal.cli.importer.mem.recordings = ไฟล์บันทึกเสียงและวิดีโอที่เว้นไว้: { $value }

journal.cli.importer.mem.files = ไฟล์อื่นที่เว้นไว้: { $value }

journal.cli.importer.mem.absent = ไฟล์ที่โน้ตของคุณลิงก์ถึงแต่ไม่มีใน ZIP: { $value }

journal.cli.importer.mem.untitled = โน้ตไม่มีชื่อ

journal.cli.importer.mem.linked = จากไฟล์ที่ลิงก์ไว้ { $value }:

journal.cli.importer.mem.collections = คอลเลกชัน: { $value }

journal.cli.importer.mem.texts = ไฟล์ข้อความที่เว้นไว้เพราะไม่มีโน้ตใดลิงก์ถึง: { $value }

journal.cli.importer.list.desc.apple.health = ดูตัวอย่างข้อมูล export.xml ของ Apple Health โดยไม่เขียนลง journal

journal.cli.importer.list.desc.apple.journal = รายการจากไฟล์ส่งออกของ Apple Journal

journal.cli.importer.list.desc.chatgpt = นำเข้าบทสนทนาจากไฟล์ส่งออกของ ChatGPT

journal.cli.importer.list.desc.claude = นำเข้าบทสนทนาจากไฟล์ส่งออกแชตของ Claude

journal.cli.importer.list.desc.day.one = รายการและไฟล์แนบจากไฟล์ส่งออก { $slot1 } { $slot2 }

journal.cli.importer.list.desc.daylio = อารมณ์ กิจกรรม และโน้ตจากไฟล์ส่งออก { $slot1 } { $slot2 }

journal.cli.importer.list.desc.document = นำเข้าเอกสารโดยใช้โปรเซสช่วยแยกข้อความและภาพแรสเตอร์

journal.cli.importer.list.desc.evernote = โน้ตจากไฟล์ส่งออกของ Evernote

journal.cli.importer.list.desc.gemini = นำเข้าบทสนทนาของ Gemini หรือ Bard จากไฟล์ส่งออกของ Google Takeout

journal.cli.importer.list.desc.ics = นำเข้าเหตุการณ์จากไฟล์ปฏิทิน ICS หรือไฟล์ ZIP ที่ส่งออกจาก Google Calendar

journal.cli.importer.list.desc.image = นำเข้ารูปภาพหนึ่งรูปและใช้โมเดลภาพอธิบายสิ่งที่ปรากฏ

journal.cli.importer.list.desc.journal.archive = รวมไฟล์เก็บถาวร journal ที่ส่งออกเข้ากับ journal ปัจจุบัน

journal.cli.importer.list.desc.oura = ดูตัวอย่างเอกสาร JSON จาก Oura API v2 (ข้อมูลจำลองสำหรับทดสอบ ส่วนการบันทึกจะเปิดในขั้นถัดไปเมื่อผ่านเงื่อนไข)

journal.cli.importer.list.desc.strava = การออกกำลังกายจากไฟล์ดาวน์โหลดของ Strava (อ่านเฉพาะ activities.csv)

journal.cli.importer.list.header = ตัวนำเข้าไฟล์:

journal.cli.importer.notes.folder.retired = เลิกใช้การนำเข้าโฟลเดอร์โน้ตแล้ว หากต้องการเพิ่ม vault ของ Obsidian ลงใน journal ให้เปิดใช้ในแอป solstone บนคอมพิวเตอร์เครื่องที่เก็บ vault

journal.cli.importer.oura.app.needed = journal นี้ยังไม่ได้เชื่อมต่อกับแอปที่คุณลงทะเบียนกับ Oura ลงทะเบียนแอปก่อน แล้วรัน `solstone journal importer --connect oura` ในเทอร์มินัลและวาง client ID กับ client secret ของแอป วิธีทำ: { $how }

journal.cli.importer.oura.app.prompt.client.id = client ID:

journal.cli.importer.oura.app.prompt.client.secret = client secret:

journal.cli.importer.oura.app.prompt.intro = journal นี้ยังไม่ได้เชื่อมต่อกับแอปที่คุณลงทะเบียนกับ Oura วิธีเชื่อมต่อ:

journal.cli.importer.oura.app.prompt.note = ระบบเก็บข้อมูลทั้งสองค่าไว้ในการตั้งค่าของ journal นี้ และใช้เฉพาะเพื่อเชื่อมต่อกับ Oura จะไม่มีการบันทึกจนกว่า Oura จะอนุญาต วิธีทำ: { $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. ลงชื่อเข้าใช้ที่ https://developer.ouraring.com และสร้างแอป

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. เพิ่ม URI เปลี่ยนเส้นทาง http://localhost:8765/callback

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. วาง client ID และ client secret ของแอปด้านล่าง

journal.cli.importer.oura.connect.failed.browser = เปิดเบราว์เซอร์จากที่นี่ไม่ได้ รันคำสั่งนี้บนคอมพิวเตอร์ที่มี journal โดยตรง และไม่ใช้เซสชันระยะไกล

journal.cli.importer.oura.connect.failed.callback = ผลการลงชื่อเข้าใช้ Oura ส่งกลับมาที่คอมพิวเตอร์นี้ทางพอร์ต 8765 แต่มีโปรแกรมอื่นใช้อยู่ ปิดโปรแกรมนั้นแล้วรันอีกครั้ง

journal.cli.importer.oura.connect.failed.declined = เชื่อมต่อ Oura ไม่สำเร็จ จึงไม่ได้บันทึกอะไร

journal.cli.importer.oura.connect.failed.exchange = Oura ไม่ยอมรับการเชื่อมต่อ จึงไม่ได้บันทึกอะไร ตรวจสอบ client secret ในหน้าของแอปที่ Oura แล้วรันอีกครั้ง

journal.cli.importer.oura.connect.failed.timeout = ลงชื่อเข้าใช้ Oura ไม่เสร็จภายใน 5 นาที จึงไม่ได้บันทึกอะไร รันอีกครั้งเพื่อลองใหม่

journal.cli.importer.plaud.begin.invalid.redirect = URI เปลี่ยนเส้นทางสำหรับการตอบกลับจาก Plaud ไม่ถูกต้อง

journal.cli.importer.plaud.begin.loopback.bind = ผูกที่อยู่ตัวรับการตอบกลับบนเครื่องไม่ได้

journal.cli.importer.plaud.begin.random.failed = สร้างตัวระบุการลงชื่อเข้าใช้ไม่สำเร็จ

journal.cli.importer.plaud.connect.detail.busy = กำลังลงชื่อเข้าใช้หรือซิงก์อีกงานหนึ่งอยู่

journal.cli.importer.plaud.connect.detail.callback.invalid = ที่อยู่สำหรับลงชื่อเข้าใช้ไม่ถูกต้อง

journal.cli.importer.plaud.connect.detail.cancelled = ยกเลิกการลงชื่อเข้าใช้แล้ว

journal.cli.importer.plaud.connect.detail.denied = ไม่ได้อนุมัติการลงชื่อเข้าใช้

journal.cli.importer.plaud.connect.detail.exchange.failed = ลงชื่อเข้าใช้ไม่เสร็จ

journal.cli.importer.plaud.connect.detail.expired = การลงชื่อเข้าใช้หมดเวลา

journal.cli.importer.plaud.connect.detail.storage = บันทึกข้อมูลการลงชื่อเข้าใช้ใน journal นี้ไม่ได้

journal.cli.importer.plaud.connect.done = เชื่อมต่อ { $provider } แล้ว และเก็บข้อมูลการลงชื่อเข้าใช้ของคุณไว้ใน journal นี้

journal.cli.importer.plaud.connect.done.account = เชื่อมต่อ { $provider } ด้วยบัญชี { $account } แล้ว และเก็บข้อมูลการลงชื่อเข้าใช้ของคุณไว้ใน journal นี้

journal.cli.importer.plaud.connect.failed = เชื่อมต่อ { $provider } ไม่ได้: { $detail }

journal.cli.importer.plaud.connect.next = รัน { $command } เพื่อนำไฟล์ที่บันทึกไว้เข้าตอนนี้ หรือเปิดการซิงก์รายชั่วโมงในการตั้งค่า

journal.cli.importer.plaud.connect.open = เปิดลิงก์นี้เพื่อลงชื่อเข้าใช้ด้วย { $provider }:

journal.cli.importer.plaud.connect.retry.url = ที่อยู่นั้นไม่ใช่ที่อยู่สำหรับลงชื่อเข้าใช้จาก { $provider } วางที่อยู่แบบเต็มจากแถบที่อยู่ หรือดำเนินการให้เสร็จในเบราว์เซอร์

journal.cli.importer.plaud.connect.waiting = กำลังรอให้ { $provider } ลงชื่อเข้าใช้ให้เสร็จ หากเปิดเบราว์เซอร์บนอุปกรณ์อื่น ให้วางที่อยู่สุดท้ายจากแถบที่อยู่แล้วกด Enter:

journal.cli.importer.plaud.failure.audio.not.ready = ลิงก์ดาวน์โหลดเสียงยังไม่พร้อม จะลองอีกครั้งเมื่อซิงก์ครั้งถัดไป

journal.cli.importer.plaud.failure.catalogue = เรียกรายการจากแค็ตตาล็อกไม่สำเร็จ

journal.cli.importer.plaud.failure.download = ดาวน์โหลดไม่สำเร็จ

journal.cli.importer.plaud.failure.manifest = จับคู่รายการที่จะนำเข้าไม่สำเร็จ

journal.cli.importer.plaud.failure.pipeline = นำเข้าไม่สำเร็จ

journal.cli.importer.plaud.failure.temporary.url = เรียก URL ดาวน์โหลดไม่สำเร็จ

journal.cli.importer.plaud.failure.token.refused = การลงชื่อเข้าใช้หมดอายุหรือถูกเพิกถอน ลงชื่อเข้าใช้อีกครั้งในการตั้งค่า

journal.cli.importer.plaud.preview.complete = ดูตัวอย่างการซิงก์ Plaud เสร็จแล้ว: files={ $files }

journal.cli.importer.plaud.sync.busy = journal ของคุณกำลังตรวจสอบ { $provider } อยู่ ลองอีกครั้งเมื่อเสร็จ

journal.cli.importer.plaud.sync.missing.credential = ยังไม่ได้ตั้งค่าข้อมูลยืนยันตัวตนของ Plaud

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = บันทึกสถานะการซิงก์ Plaud ไม่สำเร็จ: { $message }

journal.cli.importer.preview.chatgpt = { $messages } จากไฟล์ส่งออก ChatGPT

journal.cli.importer.preview.claude = { $messages } จากไฟล์ส่งออกแชต Claude

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.none = ไม่พบเอกสาร

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages }; อ่านไม่ได้ { $unreadable } รายการ ({ $failures })

journal.cli.importer.preview.gemini = { $messages } จากไฟล์ส่งออก Gemini

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.preview.ics.no.events = ไม่พบเหตุการณ์ในข้อมูล ICS

journal.cli.importer.preview.ics.none = ไม่พบข้อมูล ICS

journal.cli.importer.preview.image.one = รูปภาพ 1 รูป ({ $format }, { $width }×{ $height })

journal.cli.importer.registry.archive.error.and.record.failed = นำเข้า { $source } ไม่สำเร็จ: { $error }; บันทึกการลองไม่ได้: { $record_error }

journal.cli.importer.registry.archive.missing.facts = นำเข้า { $source } ไม่สำเร็จ: ไม่พบข้อมูลของการลอง { $attempt }

journal.cli.importer.registry.archive.missing.provenance = นำเข้า { $source } ไม่สำเร็จ: ไม่พบข้อมูลที่มาของการลอง { $attempt }

journal.cli.importer.registry.archive.record.attempt.failed = นำเข้า { $source } ไม่สำเร็จ: บันทึกการลองไม่ได้: { $error }

journal.cli.importer.registry.archive.record.completed.failed = นำเข้า { $source } ไม่สำเร็จ: บันทึกการลองที่เสร็จแล้วไม่ได้: { $error }

journal.cli.importer.registry.archive.record.merge.failed = นำเข้า { $source } ไม่สำเร็จ: บันทึกผลการรวมไม่ได้: { $error }

journal.cli.importer.registry.attempt.superseded = นำเข้า { $source } ไม่สำเร็จ: การลอง { $import_id }:{ $generation } ถูกแทนที่แล้ว

journal.cli.importer.registry.evernote.attachments.failed = นำเข้าจาก Evernote ไม่สำเร็จ { $error }

journal.cli.importer.registry.found.nothing = นำเข้า { $source } ไม่สำเร็จ: ไม่พบรายการที่จะนำเข้า

journal.cli.importer.registry.gemini.folder.unreadable = นำเข้าจาก Gemini ไม่สำเร็จ อ่านโฟลเดอร์ส่งออกที่บันทึกไว้ไม่ได้

journal.cli.importer.registry.originals.choice.unreadable = อ่านตัวเลือกเก็บไฟล์ต้นฉบับไม่ได้ เปิดการนำเข้าอีกครั้งเพื่อลองใหม่

journal.cli.importer.registry.originals.cleanup.failed = บันทึกใน journal ของคุณแล้ว แต่ลบสำเนาส่วนเกินไม่ได้

journal.cli.importer.registry.originals.keep.failed = เก็บสำเนาไฟล์ต้นฉบับไม่ได้ ลองอีกครั้ง

journal.cli.importer.registry.preview.failed = ดูตัวอย่างการนำเข้าไม่สำเร็จ: { $error }

journal.cli.importer.registry.strava.discard.failed = ลบไฟล์ดาวน์โหลด Strava ที่พักไว้ไม่ได้: { $error }

journal.cli.importer.registry.strava.filing.failed = นำเข้า { $source } ไม่สำเร็จ: จัดรายการออกกำลังกายไม่ได้: { $error }

journal.cli.importer.registry.strava.release.failed = นำรายการออกกำลังกายที่จัดไว้ผิดเวลาออกไม่ได้

journal.cli.importer.registry.summary.image = นำเข้ารูปภาพ 1 รูปแล้ว

journal.cli.importer.registry.summary.pdf = นำเข้า { $documents } แล้ว

journal.cli.importer.registry.unconfirmed = บันทึกข้อมูลที่นำเข้าจาก { $source } ใน journal ของคุณแล้ว แต่ยืนยันไม่ได้ว่าค้นหารายการเหล่านี้ได้แล้ว ให้รันอีกครั้ง

journal.cli.importer.size.listed.moves = { $quantity ->
    *[other] การออกกำลังกาย { $count } ครั้งที่แสดงในหน้ากิจกรรมอยู่แล้วจะย้ายจาก { $from } ไปยัง facet ของการนำเข้านี้
}

journal.cli.importer.size.recordings.across = { $recordings } ครอบคลุม { $days }

journal.cli.importer.size.skipped = ข้าม { $count } รายการ

journal.cli.importer.skipped.already = ข้ามการนำเข้า: นำเข้าไฟล์นี้แล้ว ใช้ --force เพื่อนำเข้าอีกครั้ง

journal.cli.importer.skipped.confirm.date = ข้ามการนำเข้า: ต้องยืนยันวันที่ของไฟล์ รันอีกครั้งพร้อม --timestamp หรือ --auto

journal.cli.importer.skipped.no.date = ข้ามการนำเข้า: อ่านวันที่จากไฟล์ไม่ได้ ระบุด้วย --timestamp YYYYMMDD_HHMMSS

journal.cli.importer.source.archive.already.present = การนำเข้า { $source } ไม่ได้รวมข้อมูลเพิ่ม เพราะมีเนื้อหาของไฟล์เก็บถาวรอยู่แล้ว

journal.cli.importer.source.archive.complete = นำเข้า { $source } เสร็จแล้ว: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = นำเข้า { $source } ไม่เสร็จ: { $detail }

journal.cli.importer.source.complete = นำเข้า { $source } เสร็จแล้ว: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = นำเข้า { $source } ไม่สำเร็จ: { $detail }

journal.cli.importer.source.preview = ตัวอย่าง { $source }: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = ไฟล์ส่งออก journal: { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.summary.conversations = นำเข้า { $messages } จาก { $conversations } ครอบคลุม { $days }

journal.cli.importer.summary.document = นำเข้า { $documents } ครอบคลุม { $days } ลงใน { $segments }

journal.cli.importer.summary.ics.base = นำเข้า { $events } ครอบคลุม { $days }

journal.cli.importer.summary.ics.over.limit = ; ไม่ได้แสดง { $count } รายการตามวันที่เกิดเหตุการณ์ เพราะเกินขีดจำกัด { $limit } วันที่แสดงต่อการนำเข้าหนึ่งครั้ง

journal.cli.importer.summary.ics.reason.invalid = { $count } รายการอ่านไม่ได้

journal.cli.importer.summary.ics.reason.no.change = { $count } รายการไม่มีเวลาที่แก้ไข

journal.cli.importer.summary.ics.reason.unknown.zone = { $count } รายการอยู่ในเขตเวลาที่ไม่รู้จัก

journal.cli.importer.summary.ics.skipped = ; ไม่ได้แสดง { $skipped } รายการตามวันที่เกิดเหตุการณ์ ({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
   *[other] ; เหตุการณ์ที่เกิดซ้ำ { $count } ชุดแสดงเฉพาะ { $limit } วันล่าสุดของแต่ละชุด
}

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
   *[other] ; เหตุการณ์ที่เกิดซ้ำ { $count } ชุดแสดงเฉพาะวันแรกของแต่ละชุด
}

journal.cli.importer.summary.image.none = ไม่พบรูปภาพที่อ่านได้

journal.cli.importer.sync.available = แบ็กเอนด์ที่ใช้ได้: { $backends }

journal.cli.importer.sync.complete = ซิงก์ { $backend } เสร็จแล้ว: saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = ไม่รู้จักแบ็กเอนด์ที่ขอซิงก์: { $backend }

journal.cli.importer.text.failed = นำเข้าข้อความไม่สำเร็จ: { $error }

journal.cli.importer.text.unconfirmed = บันทึกข้อความที่นำเข้าใน journal ของคุณแล้ว แต่ยืนยันไม่ได้ว่าค้นหารายการเหล่านี้ได้แล้ว ให้รันอีกครั้ง

journal.cli.importer.timestamp.confirm = ตรวจพบวันเวลา { $timestamp } รันอีกครั้งพร้อม --timestamp { $timestamp } หรือ --auto

journal.cli.oauth.callback.failure = ลงชื่อเข้าใช้ไม่สำเร็จ กลับไปที่ journal ของคุณแล้วลองอีกครั้ง

journal.cli.oauth.callback.success = ลงชื่อเข้าใช้แล้ว คุณปิดแท็บนี้และกลับไปที่ journal ของคุณได้

journal.cli.oauth.oura.callback.allowed = คุณอนุญาตใน Oura แล้ว ปิดแท็บนี้ได้ เทอร์มินัลจะแจ้งเมื่อเชื่อมต่อแล้ว

journal.cli.oauth.oura.callback.declined = ไม่ได้เชื่อมต่อ Oura คุณปิดแท็บนี้ได้

journal.cli.oauth.oura.callback.rejected = Oura ปฏิเสธการให้สิทธิ์

journal.cli.setup.clean.changed.during.service = การติดตั้งเปลี่ยนไประหว่างนำบริการออก

journal.cli.setup.clean.child.exited = การถอนบริการจบด้วยรหัส { $code }

journal.cli.setup.clean.child.exited.detail = การถอนบริการจบด้วยรหัส { $code }: { $detail }

journal.cli.setup.clean.child.timed.out = การถอนบริการจบด้วยรหัส { $code } (หมดเวลา)

journal.cli.setup.clean.child.timed.out.detail = การถอนบริการจบด้วยรหัส { $code } (หมดเวลา): { $detail }

journal.cli.setup.clean.config.invalid.toml = การตั้งค่าไม่ใช่ TOML ที่ถูกต้อง

journal.cli.setup.clean.config.io = อ่านการตั้งค่าไม่ได้: { $error }

journal.cli.setup.clean.config.missing.journal = การตั้งค่าไม่มีคีย์ journal

journal.cli.setup.clean.config.not.absolute = พาธ journal ในการตั้งค่าไม่ใช่พาธสัมบูรณ์

journal.cli.setup.clean.config.not.string = ค่า journal ในการตั้งค่าไม่ใช่สตริง

journal.cli.setup.clean.confirm.keep.header = รายการที่จะเก็บไว้:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- journal ของคุณ: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- สิทธิ์ใช้ไมโครโฟนหรือบันทึกหน้าจอบน macos

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/ ยกเว้นรายการที่ระบุให้นำออกด้านบน

journal.cli.setup.clean.confirm.keep.python = { $indent }- journal ที่ติดตั้งด้วย pip, uv หรือ pipx ที่ยังค้างอยู่

journal.cli.setup.clean.confirm.marker.absent = ไม่มี

journal.cli.setup.clean.confirm.service.unavailable = { $indent }ไม่พบตำแหน่งบริการ: { $error }

journal.cli.setup.clean.journal.line = journal: { $path }

journal.cli.setup.clean.no.binding = ปฏิเสธการถอนการติดตั้งแบบหมดจด: ไม่มีข้อมูลระบุตัวการติดตั้งที่รับมาใช้

journal.cli.setup.clean.no.owned.path = ไม่มีพาธที่การติดตั้งนี้เป็นเจ้าของ

journal.cli.setup.clean.outcome.already.complete = ถอนการติดตั้งแบบหมดจดเสร็จแล้ว

journal.cli.setup.clean.outcome.cancelled = ยกเลิกแล้ว

journal.cli.setup.clean.outcome.complete = ถอนการติดตั้งแบบหมดจดเสร็จแล้ว: นำออก { $removed } รายการ ไม่มีอยู่แล้ว { $already_absent } รายการ เก็บไว้ { $preserved } รายการ ข้าม { $skipped } รายการ ล้มเหลว { $failed } รายการ

journal.cli.setup.clean.outcome.no.eligible = ไม่มีไฟล์การตั้งค่าครั้งแรกที่เข้าเงื่อนไขให้นำออก

journal.cli.setup.clean.outcome.not.tty = ไม่มี tty รันใหม่พร้อม --yes เพื่อดำเนินการโดยไม่ต้องตอบคำถาม (ยกเลิกแล้ว)

journal.cli.setup.clean.outcome.service.unavailable = ไม่พบตำแหน่งบริการ: { $error }

journal.cli.setup.clean.outcome.stopped.failed = การถอนการติดตั้งแบบหมดจดหยุดหลังขั้นตอนหนึ่งล้มเหลว

journal.cli.setup.clean.preflight.census.error = อ่านรายการข้อมูลระบุตัวของการติดตั้งไม่ได้: { $error }

journal.cli.setup.clean.preflight.census.unreadable = อ่านรายการข้อมูลระบุตัวของการติดตั้งไม่ได้

journal.cli.setup.clean.preflight.config.mismatch = journal ในการตั้งค่าไม่ตรงกับข้อมูลระบุตัวการติดตั้ง

journal.cli.setup.clean.preflight.failed = ตรวจสอบก่อนถอนการติดตั้งแบบหมดจดไม่สำเร็จ: { $error }

journal.cli.setup.clean.preflight.overlap = พื้นที่เก็บข้อมูลระบุตัวทับซ้อนกับ journal ที่ได้รับการปกป้อง

journal.cli.setup.clean.preflight.prepared = ข้อมูลระบุตัวการติดตั้งอยู่ในสถานะเตรียมไว้

journal.cli.setup.clean.readmit.failed = ตรวจสอบสิทธิ์ของการติดตั้งอีกครั้งหลังนำบริการออกไม่ได้: { $error }

journal.cli.setup.clean.reason.manifest.preserved = เก็บแมนิเฟสต์ journal ไว้

journal.cli.setup.clean.reason.no.owned.path.known = ไม่ทราบว่าการติดตั้งเป็นเจ้าของพาธใด

journal.cli.setup.clean.reason.no.owned.path.platform = การติดตั้งไม่ได้เป็นเจ้าของพาธใดบนแพลตฟอร์มนี้

journal.cli.setup.clean.reason.preserved.mark = เก็บไว้: { $mark }

journal.cli.setup.clean.reason.preserved.non.dir = เก็บเป้าหมายที่ไม่ใช่ไดเรกทอรีไว้

journal.cli.setup.clean.reason.preserved.symlink = เก็บซิมลิงก์ไว้

journal.cli.setup.clean.reason.service.guard.mismatch = ข้อมูลตรวจสอบของบริการหรือตัวครอบคำสั่งไม่ตรงกับการติดตั้งนี้ จึงไม่นำออก

journal.cli.setup.clean.reason.skill.foreign = เป้าหมายของซิมลิงก์เป็นของการติดตั้งอื่น

journal.cli.setup.clean.reason.skill.preserved = เก็บเนื้อหา skill ของคุณเองไว้

journal.cli.setup.clean.reason.skipped.after.failure = ไม่ได้รันขั้นตอนนี้หลังจากขั้นตอนก่อนหน้าล้มเหลว

journal.cli.setup.clean.reason.wrapper.cross.repo = ชื่อแทนชี้ไปยัง { $target } จึงไม่นำออก

journal.cli.setup.clean.reason.wrapper.dangling = ชื่อแทนชี้ไปยังเป้าหมายที่หายไป (ไม่พบ { $target }) จึงไม่นำออก

journal.cli.setup.clean.reason.wrapper.foreign = ชื่อแทนไม่ใช่ซิมลิงก์แบบมีการจัดการ จึงไม่นำออก

journal.cli.setup.clean.reason.wrapper.guard.mismatch = ข้อมูลตรวจสอบของตัวครอบคำสั่งไม่ตรงกับการติดตั้งนี้ จึงไม่นำออก

journal.cli.setup.clean.reason.wrapper.unexpected = สถานะชื่อแทนไม่ตรงกับที่คาดไว้: { $state }

journal.cli.setup.clean.reason.wrapper.unknown = ไม่ทราบ

journal.cli.setup.clean.reason.wrapper.worktree = ปฏิเสธการดำเนินการจาก git worktree

journal.cli.setup.clean.refusal.incompatible = ใช้ --clean-uninstall ร่วมกับ { $flags } ไม่ได้

journal.cli.setup.clean.refusal.jsonl = รุ่นนี้ยังไม่รองรับผลลัพธ์ JSONL สำหรับ --clean-uninstall

journal.cli.setup.clean.refused = ปฏิเสธการถอนการติดตั้งแบบหมดจด: { $reason }

journal.cli.setup.clean.step.running = [ขั้นตอน { $step }/{ $total }] กำลังถอนการติดตั้ง { $name }...

journal.cli.setup.error.home.dir = การตั้งค่าครั้งแรกหาโฮมไดเรกทอรีของคุณไม่พบ

journal.cli.setup.error.refused.before.mutation = solstone journal setup: ปฏิเสธก่อนเปลี่ยนแปลงข้อมูล: { $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: ใช้ --initial-start-at-sign-in ได้เฉพาะบน Windows

journal.cli.setup.host.journal.binding.changed = การผูกกับ journal เปลี่ยนไป

journal.cli.setup.host.packaged.speech.unavailable = ไม่พบหลักฐานยืนยันส่วนประมวลผลเสียงพูดในแพ็กเกจ

journal.cli.setup.identity.adopted.no.marker = รายการการติดตั้งที่รับมาใช้ไม่มีตัวระบุการรับมาใช้

journal.cli.setup.identity.changed.retry = การติดตั้งเปลี่ยนไประหว่างเปลี่ยนโฟลเดอร์ journal ลองอีกครั้ง

journal.cli.setup.identity.executable.unavailable = ไม่พบไฟล์เรียกทำงานปัจจุบัน

journal.cli.setup.identity.finish.recovery.first = ตั้งค่าหรือกู้คืนให้เสร็จก่อนเปลี่ยนโฟลเดอร์ journal

journal.cli.setup.identity.finish.setup.first = ตั้งค่า journal ให้เสร็จก่อนเปลี่ยนโฟลเดอร์

journal.cli.setup.identity.foreign.artifacts = ไฟล์ตัวครอบคำสั่งหรือไฟล์บริการที่มีอยู่ผูกกับการติดตั้งอื่น

journal.cli.setup.identity.generation.decimal = รุ่นการติดตั้งไม่ได้อยู่ในรูปเลขฐานสิบมาตรฐาน

journal.cli.setup.identity.generation.nonzero = รุ่นการติดตั้งต้องไม่เป็นศูนย์

journal.cli.setup.identity.generation.overflow = ค่ารุ่นการติดตั้งเกินขีดจำกัด

journal.cli.setup.identity.generation.range = รุ่นการติดตั้งอยู่นอกช่วง

journal.cli.setup.identity.guard.duplicate = ช่องข้อมูลตรวจสอบตัวตน { $field } ซ้ำกัน

journal.cli.setup.identity.guard.incomplete = ข้อมูลตรวจสอบของไฟล์ไม่ใช่ข้อมูลระบุตัวที่ตรงกันครบถ้วน

journal.cli.setup.identity.guard.invalid = ช่องข้อมูลตรวจสอบตัวตน { $field } ไม่ถูกต้อง

journal.cli.setup.identity.guard.mismatch = ข้อมูลตรวจสอบของไฟล์ไม่ตรงกับข้อมูลระบุตัว

journal.cli.setup.identity.guard.missing = ช่องข้อมูลตรวจสอบตัวตนไม่ครบ

journal.cli.setup.identity.guard.root.mismatch = ข้อมูลตรวจสอบของไฟล์ไม่ตรงกับไดเรกทอรีรากที่อนุญาต

journal.cli.setup.identity.guarded.no.record = ไฟล์ตัวครอบคำสั่งหรือไฟล์บริการที่มีอยู่มีข้อมูลตรวจสอบ แต่ไม่พบรายการการติดตั้งที่ตรงกันในพื้นที่เก็บข้อมูลระบุตัว

journal.cli.setup.identity.home.unset = ยังไม่ได้กำหนด HOME

journal.cli.setup.identity.io.create.home = สร้างไดเรกทอรีหลักสำหรับการตั้งค่าครั้งแรก: { $error }

journal.cli.setup.identity.legacy.manifest.invalid = หลักฐานแมนิเฟสต์รุ่นก่อนมีรูปแบบไม่ถูกต้องหรืออ่านไม่ได้

journal.cli.setup.identity.legacy.needs.manifest = ไฟล์จากรุ่นก่อนต้องใช้แมนิเฟสต์ schema-v1 ที่ถูกต้องและไม่มีผู้ให้บริการ

journal.cli.setup.identity.namespace.mismatch = รายการเนมสเปซไม่ตรงกับเนมสเปซรากของรายการ

journal.cli.setup.identity.no.bootstrap.evidence = ไฟล์ที่มีอยู่ไม่มีหลักฐานการเริ่มตั้งค่าที่ใช้ได้

journal.cli.setup.identity.not.found = ไม่พบข้อมูลระบุตัวการติดตั้ง

journal.cli.setup.identity.owner.root.changed = ไดเรกทอรีรากของเจ้าของที่ใช้ตรวจสิทธิ์เปลี่ยนไประหว่างล็อก

journal.cli.setup.identity.path.outside = PATH ชี้ไปนอกการติดตั้ง V2

journal.cli.setup.identity.prepared.uninstall = ถอนการติดตั้งที่มีเพียงข้อมูลระบุตัวที่เตรียมไว้ไม่ได้

journal.cli.setup.identity.provider.app.dir = ไดเรกทอรีฐานของผู้ให้บริการการติดตั้งไม่มีไดเรกทอรีแอปพลิเคชัน

journal.cli.setup.identity.provider.parent = ไดเรกทอรีฐานของผู้ให้บริการการติดตั้งไม่มีไดเรกทอรีระดับบน

journal.cli.setup.identity.record.stage.malformed = รายการพักก่อนบันทึกมีรูปแบบไม่ถูกต้อง

journal.cli.setup.identity.record.stage.stale = รายการพักก่อนบันทึกที่ล้าสมัยไม่ตรงกับชื่อ

journal.cli.setup.identity.root.unavailable = ใช้ไดเรกทอรีรากของการติดตั้งไม่ได้

journal.cli.setup.identity.tombstoned.no.marker = รายการที่ทำเครื่องหมายว่าลบแล้วไม่มีตัวระบุการรับมาใช้

journal.cli.setup.identity.uncertain.artifacts = ข้อมูลการผูกไฟล์มีรูปแบบไม่ถูกต้องหรือระบุได้ไม่ชัดเจน

journal.cli.setup.identity.windows.path.odd = พาธ Windows มีจำนวนไบต์เป็นเลขคี่

journal.cli.setup.identity.windows.platform.mismatch = แพลตฟอร์มของเจ้าของไม่ตรงกับ Windows รุ่นที่สร้างนี้

journal.cli.setup.identity.wrapper.journal.unsafe = ใช้พาธ journal ที่มีผลอยู่ในตัวครอบคำสั่งแบบมีการจัดการอย่างปลอดภัยไม่ได้

journal.cli.setup.narrate.artifacts.header = ไฟล์ที่จัดเตรียม:

journal.cli.setup.narrate.artifacts.none = { $indent }ไม่มี

journal.cli.setup.narrate.close.finish.unix = ตั้งค่าให้เสร็จ: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = ตั้งค่าให้เสร็จ: { $url }/init

journal.cli.setup.narrate.close.open.unix = เปิด journal ของคุณ: solstone journal open

journal.cli.setup.narrate.close.open.url = เปิด journal ของคุณ: { $url }

journal.cli.setup.narrate.close.skip.service.unix = เมื่อ journal ของคุณเริ่มทำงาน ให้เปิดด้วย: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = เมื่อ journal ของคุณเริ่มทำงาน ให้เปิดที่ { $url }

journal.cli.setup.narrate.complete.counts = เสร็จอยู่แล้ว { $skipped } จาก { $total } ขั้นตอน รันแล้ว { $ran } ขั้นตอน

journal.cli.setup.narrate.complete.installed = ติดตั้ง solstone แล้ว

journal.cli.setup.narrate.complete.set.up = ตั้งค่า solstone แล้ว

journal.cli.setup.narrate.model.recovery.direct = ติดตั้งโมเดลไม่เสร็จ รัน { $journal } install-models --variant { $variant } แล้วรัน { $journal } setup

journal.cli.setup.narrate.model.recovery.installer = ติดตั้งโมเดลไม่เสร็จ รัน { $journal } install-models --variant { $variant }

journal.cli.setup.narrate.prior.clean.force = solstone journal setup รันสำเร็จครั้งล่าสุดเมื่อ { $completed_at } กำลังรันทุกขั้นตอนอีกครั้ง (--force)

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup รันสำเร็จครั้งล่าสุดเมื่อ { $completed_at } กำลังตรวจสอบสถานะปัจจุบัน

journal.cli.setup.narrate.prior.force.hint = ใช้ --force เพื่อรันทุกขั้นตอนอีกครั้งโดยไม่มีเงื่อนไข

journal.cli.setup.narrate.prior.incomplete.header = solstone journal setup ที่รันล่าสุดเมื่อ { $started_at } ทิ้งขั้นตอนเหล่านี้ไว้โดยยังไม่เสร็จ:

journal.cli.setup.narrate.prior.incomplete.hint = เมื่อรันอีกครั้ง ระบบจะตรวจสอบสถานะและรันขั้นตอนที่ยังไม่เสร็จซ้ำ

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (ไม่สำเร็จ)

journal.cli.setup.narrate.sol.keeps.journal = solstone บน Mac เครื่องนี้เก็บ journal นี้อยู่แล้ว การตั้งค่าครั้งแรกจึงไม่ได้ติดตั้งตัวเรียกเบื้องหลัง{ $line_break }รัน solstone journal doctor หากพบสิ่งผิดปกติ

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name } ไม่สำเร็จ: { $message }

journal.cli.setup.narrate.step.running = [ขั้นตอน { $index }/{ $total }] กำลังรัน { $name }...

journal.cli.setup.narrate.step.running.command = [ขั้นตอน { $index }/{ $total }] กำลังรัน { $name }: { $command }

journal.cli.setup.narrate.step.skipped = [ขั้นตอน { $index }/{ $total }] ข้าม { $name }: { $reason }

journal.cli.setup.parser.cwd = ระบุไดเรกทอรีปัจจุบันไม่ได้: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } ต้องไม่ว่าง

journal.cli.setup.parser.path.encoding = ระบุพาธจาก { $journal_flag } ไม่ได้: พาธไม่ได้เข้ารหัสเป็น { $encoding }

journal.cli.setup.parser.path.resolve = ระบุพาธจาก { $journal_flag } ไม่ได้: { $error }

journal.cli.setup.parser.port = { $port_flag } ต้องอยู่ในช่วง { $range } (ได้ { $value })

journal.cli.setup.parser.sign.in.encoding = อาร์กิวเมนต์ { $sign_in_flag }: ต้องเป็น { $on_value } หรือ { $off_value }

journal.cli.setup.parser.sign.in.invalid = อาร์กิวเมนต์ { $sign_in_flag }: ใช้ { $value } ไม่ได้ (เลือกจาก { $choices })

journal.cli.setup.parser.sign.in.repeated = อาร์กิวเมนต์ { $sign_in_flag }: ระบุได้เพียงครั้งเดียว

journal.cli.setup.parser.timeout = อาร์กิวเมนต์ { $timeout_flag }: ค่าจำนวนเต็มไม่ถูกต้อง

journal.cli.setup.parser.unknown = ไม่รู้จักอาร์กิวเมนต์

journal.cli.setup.parser.variant = อาร์กิวเมนต์ { $variant_flag }: ใช้ { $value } ไม่ได้ (เลือกจาก { $choices })

journal.cli.setup.path.added = path: เพิ่ม ~/.local/bin ใน PATH ของเชลล์แล้ว

journal.cli.setup.path.added.restart = path: เพิ่ม ~/.local/bin ใน PATH ของเชลล์แล้ว เปิดเชลล์ใหม่หรือรัน 'exec $SHELL -l' เพื่อใช้ค่าใหม่

journal.cli.setup.path.already = path: ~/.local/bin อยู่ใน PATH แล้ว

journal.cli.setup.path.manual = path: เพิ่ม ~/.local/bin ใน PATH โดยอัตโนมัติไม่ได้ ให้เพิ่มบรรทัดนี้ในไฟล์ rc ของเชลล์ด้วยตนเอง: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = แพ็กเกจ Windows ทำให้เรียก solstone ได้โดยตรง จึงไม่ได้ติดตั้งตัวครอบ PATH สำหรับ POSIX

journal.cli.setup.plan.brain = จะเลือกช่องทางผู้ให้บริการบนเครื่อง หากคอมพิวเตอร์เครื่องนี้รันโมเดลบนเครื่องได้ และจะเริ่มตั้งค่าช่องทางนั้นหากไม่มีสิ่งขัดขวาง

journal.cli.setup.plan.doctor = จะรัน: { $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = จำลองการตั้งค่าครั้งแรก:

journal.cli.setup.plan.heading.explain = แผนการตั้งค่าครั้งแรก:

journal.cli.setup.plan.identity.admission = ตรวจข้อมูลระบุตัว: จะทำก่อนขั้นตอนตั้งค่าที่เปลี่ยนแปลงข้อมูล

journal.cli.setup.plan.install.models = จะรัน: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }journal: { $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }โหมด: { $mode }

journal.cli.setup.plan.model.download.default = { $indent }ดาวน์โหลดโมเดล: ไม่จำกัดเวลาระหว่างการตั้งค่า (ค่าเริ่มต้น)

journal.cli.setup.plan.port = { $indent }พอร์ต: { $value } ({ $source })

journal.cli.setup.plan.service = จะติดตั้งและเริ่มบริการ journal

journal.cli.setup.plan.skills.journal = จะรัน: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = จะรัน: { $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }ใช้ชุดซอร์สที่เช็กเอาต์จาก Git: False

journal.cli.setup.plan.source.checkout.true = { $indent }ใช้ชุดซอร์สที่เช็กเอาต์จาก Git: True

journal.cli.setup.plan.step.header = [ขั้นตอน { $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }รุ่นย่อย: { $value } ({ $source })

journal.cli.setup.plan.wrapper.unix = จะจัดเตรียมตัวครอบคำสั่ง solstone และ journal แบบมีการจัดการในโปรเซสนี้

journal.cli.setup.plan.wrapper.windows = จะข้ามการจัดเตรียมตัวครอบคำสั่ง POSIX เพราะแพ็กเกจ Windows ทำให้เรียกใช้คำสั่งได้โดยตรง

journal.cli.setup.plan.write.config = จะเขียน: { $path }

journal.cli.setup.prompt.existing.journal = { $path } มีข้อมูล journal อยู่แล้ว ดำเนินการต่อหรือไม่? [y/N]:

journal.cli.setup.prompt.proceed = ดำเนินการต่อหรือไม่? [y/N]:

journal.cli.setup.retarget.config.unreadable = อ่านการตั้งค่า journal ที่บันทึกไว้ไม่ได้: { $error }

journal.cli.setup.retarget.rollback.failed = การตั้งค่าไม่สำเร็จ และกู้คืนการผูก journal ที่บันทึกไว้ก่อนหน้าไม่ได้: { $error }

journal.cli.setup.service.restart.exited = การเริ่มบริการใหม่จบด้วยรหัส { $code }

journal.cli.setup.warning.launcher.ownership = คำเตือน: ตรวจสอบว่าใครเป็นเจ้าของตัวเรียก solstone ไม่ได้: { $error }

journal.cli.setup.warning.manifest = คำเตือน: เขียนแมนิเฟสต์การตั้งค่าครั้งแรกไม่ได้: { $error }

journal.cli.setup.warning.package.receipt = solstone journal setup: คำเตือน: ไม่ได้เขียนหลักฐานการติดตั้งแพ็กเกจ: { $error }

journal.cli.setup.wrapper.retired.note = นำเครื่องมือบรรทัดคำสั่งของรุ่นเก่าออกแล้ว สำเนาสำรองอยู่ใน ~/.local/share/solstone/setup-backups

journal.cli.setup.wrapper.skip.path = ไฟล์เข้าสู่ระบบของเชลล์ไม่เปลี่ยนแปลง เพราะเลือก --skip-path

journal.cli.think.activity.blocked = กิจกรรมถูกระงับ

journal.cli.think.activity.body.data = กิจกรรมนี้มาจากการออกกำลังกายใน { $provider } และเป็นข้อมูลร่างกาย จึงไม่มีการประมวลผลต่อ

journal.cli.think.activity.day.missing = ไม่พบไฟล์กิจกรรมรายวัน: { $path }

journal.cli.think.activity.fingerprint.failed = สร้างลายนิ้วมือของอินพุตกิจกรรมไม่ได้

journal.cli.think.activity.malformed = ข้อกำหนด facet มีรูปแบบไม่ถูกต้อง แก้ไขแล้วลองใหม่ด้วย { $reactivate_flag }

journal.cli.think.activity.missing = ไม่มี facet ปลายทาง หลังคืนข้อกำหนดแล้วให้ลองใหม่ด้วย { $reactivate_flag } หากคืนไม่ได้ ให้จัดประเภทช่วงต้นทางใหม่

journal.cli.think.activity.muted.blocked = facet ปลายทางปิดเสียงอยู่ เปิดเสียงแล้วลองทำกิจกรรมที่ถูกระงับอีกครั้งด้วย { $reactivate_flag }

journal.cli.think.activity.muted.retry = facet ปลายทางปิดเสียงอยู่ เปิดเสียงเพื่อประมวลผลกิจกรรมที่ยังไม่เสร็จต่อ

journal.cli.think.activity.owner.field.held = เจ้าของระงับผลลัพธ์ของกิจกรรมไว้

journal.cli.think.activity.pending = กิจกรรมกำลังรอลองใหม่

journal.cli.think.activity.read.blocked = อ่านข้อกำหนด facet ไม่ได้ หลังคืนสิทธิ์เข้าถึงแล้ว ให้ลองทำกิจกรรมที่ถูกระงับอีกครั้งด้วย { $reactivate_flag }

journal.cli.think.activity.read.retry = อ่านข้อกำหนด facet ไม่ได้ ระบบจะลองทำกิจกรรมที่ยังไม่เสร็จอีกครั้งโดยอัตโนมัติ

journal.cli.think.activity.record.missing = ไม่มีบันทึกกิจกรรมสำหรับการจัดประเภทนี้ แก้ข้อกำหนดแล้วประมวลผลช่วงต้นทางซ้ำ

journal.cli.think.activity.repair.required = ต้องซ่อม

journal.cli.think.activity.replaced = facet ปลายทางถูกแทนที่แล้ว จัดประเภทช่วงต้นทางใหม่ เพราะใช้ผลเดิมกับ facet ที่มาแทนไม่ได้

journal.cli.think.activity.retry.identity = ข้อมูลระบุตัวงานกิจกรรมไม่ตรงกัน

journal.cli.think.activity.retry.kind = ไม่ใช่งานกิจกรรม

journal.cli.think.activity.retry.muted = facet ของกิจกรรมปิดเสียงอยู่

journal.cli.think.activity.routing = แก้ข้อกำหนดแล้วประมวลผลช่วงต้นทางนี้ซ้ำ

journal.cli.think.activity.row.missing = ไม่พบแถวกิจกรรม: { $path }

journal.cli.think.activity.settled = { $facet }/{ $activity } เสร็จสิ้น: กิจกรรมนี้มาจากการออกกำลังกายใน { $provider } และเป็นข้อมูลร่างกาย จึงไม่มีการประมวลผลต่อ

journal.cli.think.activity.state = ไม่ได้บันทึกสถานะกิจกรรม: { $error }

journal.cli.think.activity.state.segment = { $segment }: ไม่ได้บันทึกสถานะกิจกรรม: { $error }

journal.cli.think.activity.work.malformed = งานกิจกรรมมีรูปแบบไม่ถูกต้อง: { $path }

journal.cli.think.activity.work.pending = งานกิจกรรมยังค้างอยู่: { $failures }

journal.cli.think.activity.work.running = อินพุตกิจกรรมก่อนหน้ายังทำงานอยู่

journal.cli.think.activity.work.unreadable = อ่านงานกิจกรรม { $path } ไม่ได้: { $error }

journal.cli.think.activity.work.version = ไม่รองรับงานกิจกรรมเวอร์ชันนี้

journal.cli.think.argument.integer = อาร์กิวเมนต์ { $option }: ค่าจำนวนเต็มไม่ถูกต้อง

journal.cli.think.argument.unknown = ไม่รู้จักอาร์กิวเมนต์: { $argument }

journal.cli.think.argument.value = อาร์กิวเมนต์ { $option }: ต้องระบุหนึ่งค่า

journal.cli.think.cancelled = ยกเลิกการคิดแล้ว

journal.cli.think.daily.blockers.more = { $names } และอีก { $count } รายการ

journal.cli.think.daily.incomplete = { $units ->
   *[other] { $blockers ->
       *[other] { $phase } (งานรายวันยังไม่สิ้นสุด { $units } งาน ยังมีเหตุขัดขวางของช่วงอยู่ { $blockers } รายการ{ $details })
    }
}

journal.cli.think.daily.incomplete.record = { $phase } (งานรายวันยังไม่สิ้นสุด { $units } งาน ยังมีเหตุขัดขวางของช่วงอยู่ { $blockers } รายการ{ $details })

journal.cli.think.daily.inputs.changed = อินพุตดิบเปลี่ยนไประหว่างประมวลผลทั้งวัน

journal.cli.think.daily.location.packet = ไม่มีแพ็กเก็ตที่เก็บไว้ให้ใช้อีกครั้งสำหรับตำแหน่งรายวัน

journal.cli.think.daily.location.read = อ่านตำแหน่งรายวันไม่ได้

journal.cli.think.daily.snapshot.changed = หลักฐานรายวันเปลี่ยนไปก่อนการเตรียม

journal.cli.think.daily.snapshot.changed.after = หลักฐานหรือข้อกำหนดรายวันเปลี่ยนไประหว่างการเตรียม

journal.cli.think.daily.snapshot.freeze = การเตรียมอินพุตรายวัน: { $error }

journal.cli.think.daily.snapshot.parent = ไดเรกทอรีรากของ talent ไม่มีไดเรกทอรีระดับบน

journal.cli.think.daily.snapshot.removed = talent รายวันถูกนำออกระหว่างการเตรียม

journal.cli.think.error = { $command }: { $message }

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.health.day.invalid = วันที่ { $day } ไม่ถูกต้อง ต้องใช้รูปแบบ { $date_format }

journal.cli.think.health.directory = อ่านไดเรกทอรี { $path } ไม่ได้: { $detail }

journal.cli.think.health.marker = ตัวระบุสถานะระบบมีข้อผิดพลาด: { $detail }

journal.cli.think.health.marker.atomic = เผยแพร่ตัวระบุสถานะระบบไม่สำเร็จ: { $error }

journal.cli.think.health.marker.fingerprint = อ่านลายนิ้วมือของตัวระบุสถานะระบบไม่สำเร็จ: { $detail }

journal.cli.think.health.marker.io = I/O ของตัวระบุสถานะระบบล้มเหลวที่ { $path }: { $error }

journal.cli.think.health.marker.lock = ล็อกตัวระบุสถานะระบบไม่สำเร็จ: { $error }

journal.cli.think.health.marker.malformed = ตัวระบุสถานะระบบมีรูปแบบไม่ถูกต้อง: { $path }

journal.cli.think.health.marker.stream = ตัวระบุสถานะระบบของสตรีมข้อมูลมีรูปแบบไม่ถูกต้อง

journal.cli.think.health.metadata = อ่านเมทาดาทาของไฟล์ { $path } ไม่ได้: { $detail }

journal.cli.think.health.progress.unreadable = ความคืบหน้าของช่วงมีรายการที่อ่านไม่ได้

journal.cli.think.health.read = I/O ของ journal มีข้อผิดพลาด: { $detail }

journal.cli.think.health.source = แหล่งบันทึกสถานะระบบมีข้อผิดพลาด: { $detail }

journal.cli.think.help = usage: { $syntax }

journal.cli.think.host.sense.missing = ใช้งานตัวรัน Sense ที่โฮสต์ไว้ไม่ได้

journal.cli.think.intent.gone = คำขอที่ทำให้ข้อมูลสูญหายไม่ได้รออยู่แล้ว

journal.cli.think.log.activity.join = { $command }: เพิ่มช่วง { $day }/{ $segment } ที่มาช้าเข้ากิจกรรมที่ยังเปิดอยู่แล้ว

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } ไม่ทำให้สถานะกิจกรรมปัจจุบันเดินหน้าต่อ

journal.cli.think.log.activity.replay = { $command }: ประมวลผลช่วง { $day }/{ $segment } ที่มาช้าซ้ำพร้อมข้อมูลวันเดียวกันในสตรีมนั้น

journal.cli.think.log.activity.turn = กำลังอัปเดตสถานะกิจกรรมของ { $stream } โดยไม่ได้รับสิทธิ์ล็อก: { $error }

journal.cli.think.log.budget = ผลการคิดเกินขีดจำกัดรายการในบันทึกการทำงาน

journal.cli.think.log.cadence.read = โหลดสถานะรอบการทำงานไม่สำเร็จ: { $error }

journal.cli.think.log.cadence.set.aside = โหลดสถานะรอบการทำงานไม่สำเร็จ: แยกไฟล์ที่เสียหายไว้แล้ว

journal.cli.think.log.daily.search = ตรวจงานค้นหาก่อนเริ่มการคิดรายวันไม่ได้: { $error }

journal.cli.think.log.day.format = วันที่ต้องอยู่ในรูปแบบ { $date_format }

journal.cli.think.log.day.local = วันที่ตามเวลาท้องถิ่นไม่ถูกต้อง

journal.cli.think.log.display.metadata = บันทึกเมทาดาทาการแสดงผลสำหรับ { $path } ไม่ได้: { $error }

journal.cli.think.log.failed = บันทึกการรันการคิด { $path } ล้มเหลว: { $detail }

journal.cli.think.log.failure.lock = ล็อกสำหรับบันทึกความล้มเหลวของการคิดอยู่ในสถานะเสียหาย

journal.cli.think.log.held.release = ปล่อย { $name } ที่ระงับไว้ของช่วง { $segment } ไม่ได้: { $error }

journal.cli.think.log.lock = ล็อกบันทึกการรันการคิดอยู่ในสถานะเสียหาย

journal.cli.think.log.name.answers = คำตอบเรื่องชื่อ: คำตอบเปลี่ยน { $answers } รายการ ประเมินกิจกรรมใหม่ { $judged } รายการ ผลเปลี่ยน { $changed } รายการ รออยู่ { $waiting } รายการ

journal.cli.think.log.provider = { $left ->
   *[other] ใช้งานผู้ให้บริการการคิดไม่ได้ ช่วง { $left } ช่วงจะรอการรันครั้งถัดไป
}

journal.cli.think.log.provider.record = ใช้งานผู้ให้บริการการคิดไม่ได้ ช่วง { $left } ช่วงจะรอการรันครั้งถัดไป

journal.cli.think.log.reconciliation = ปรับสถานะการลองอีกครั้งให้ตรงกันไม่สำเร็จ: { $error }

journal.cli.think.log.segment.turn = กำลังคิดช่วง { $day }/{ $segment } โดยไม่ได้รับสิทธิ์ล็อก: { $error }

journal.cli.think.log.work.discovery = work discovery: pass took { $elapsed } ms over { $inspected } of { $days } days; ranked { $handed } tasks for the queue

journal.cli.think.markdown.entities = เอนทิตีจาก Sense

journal.cli.think.markdown.entity = { $kind } — { $name } (role={ $role }, source={ $source }) — { $context }

journal.cli.think.markdown.object.both = { $frames ->
   *[other] { $photos ->
       *[other] { $class }: ในเฟรม { $frames } เฟรม และรูปภาพ { $photos } รูป
    }
}

journal.cli.think.markdown.object.both.maximum = { $frames ->
   *[other] { $photos ->
       *[other] { $class }: ในเฟรม { $frames } เฟรม และรูปภาพ { $photos } รูป พบพร้อมกันสูงสุด { $most } ชิ้น
    }
}

journal.cli.think.markdown.object.frames = { $frames ->
   *[other] { $class }: ในเฟรม { $frames } เฟรม
}

journal.cli.think.markdown.object.frames.maximum = { $frames ->
   *[other] { $class }: ในเฟรม { $frames } เฟรม พบพร้อมกันสูงสุด { $most } ชิ้น
}

journal.cli.think.markdown.object.photos = { $photos ->
   *[other] { $class }: ในรูปภาพ { $photos } รูป
}

journal.cli.think.markdown.object.photos.maximum = { $photos ->
   *[other] { $class }: ในรูปภาพ { $photos } รูป พบพร้อมกันสูงสุด { $most } ชิ้น
}

journal.cli.think.markdown.objects = วัตถุ

journal.cli.think.markdown.partial.counts = ส่วนที่ตกหล่น: { $details }

journal.cli.think.markdown.partial.input = ส่วนที่ตกหล่น: อินพุตบางส่วนใส่ไม่พอ ผลนี้เขียนจากอินพุตเพียงบางส่วน

journal.cli.think.markdown.partial.story = เรื่องนี้และสิ่งที่บันทึกร่วมกันเขียนจากกิจกรรมเพียงบางส่วน

journal.cli.think.markdown.quotes = คำพูดที่ยกมา

journal.cli.think.markdown.sense.entities = ### เอนทิตี

journal.cli.think.markdown.sense.facets = ### facet

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **ผู้พูด:** { $names }

journal.cli.think.markdown.speaker = ผู้พูด { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · เทอร์มินัล

journal.cli.think.markdown.terminal.notice = ข้อความที่แสดงในเทอร์มินัลของคุณ ข้อความนี้บอกสิ่งที่ปรากฏ ไม่ได้บอกว่าคุณอ่าน พิมพ์ หรือทำอะไร การปิดบังรหัสผ่านและข้อมูลลับอื่น ๆ ทำเท่าที่ทำได้ และสิ่งที่คุณเว้นไว้จากคำอธิบายหน้าจอจะไม่ถูกลบออกจากข้อความนี้

journal.cli.think.markdown.topics = หัวข้อ

journal.cli.think.outcome.completed = { $command }: เสร็จแล้ว { $count } รายการ

journal.cli.think.outcome.failed = { $command }: ไม่สำเร็จ { $count } รายการ

journal.cli.think.phase.daily.prerequisites = งานรายวันกำลังรอให้ช่วงทำตามเงื่อนไขก่อนเริ่ม

journal.cli.think.phase.exit = จบด้วยรหัส { $code }

journal.cli.think.phase.segment.prerequisites = เงื่อนไขก่อนประมวลผลช่วงเปลี่ยนไป

journal.cli.think.plan.activity.count = ช่วง: { $segments }

journal.cli.think.plan.activity.empty = ไม่มีเอเจนต์ที่ตรงกับประเภทกิจกรรม "{ $kind }"

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] วันที่ { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (รีเฟรช)
   *[ordinary] วันที่ { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
}

journal.cli.think.plan.activity.missing = ไม่พบกิจกรรม { $activity } ใน facet "{ $facet }" วันที่ { $day }

journal.cli.think.plan.activity.type = ประเภท:     { $kind }

journal.cli.think.plan.cadence = วันที่ { $day } — เอเจนต์ตามรอบการทำงาน

journal.cli.think.plan.cadence.fire = { $segments ->
   *[other] { $activities ->
       *[other] เรียก  { $name } — ช่วงเวลา: { $segments } ช่วง { $activities } กิจกรรม
    }
}

journal.cli.think.plan.cadence.fire.record = เรียก  { $name } — ช่วงเวลา: { $segments } ช่วง { $activities } กิจกรรม

journal.cli.think.plan.cadence.idle = ไม่ต้องทำ  { $name } — ไม่มีงานใหม่นับจากรอบการทำงานล่าสุด

journal.cli.think.plan.cadence.skip = ข้าม  { $name } — ยังไม่ครบช่วงเวลา ({ $seconds } วินาที < { $minutes } นาที)

journal.cli.think.plan.day = วันที่ { $day }

journal.cli.think.plan.day.refresh = วันที่ { $day } (รีเฟรช)

journal.cli.think.plan.day.segment = วันที่ { $day } ช่วง { $segment }

journal.cli.think.plan.day.segment.refresh = วันที่ { $day } ช่วง { $segment } (รีเฟรช)

journal.cli.think.plan.empty.cadence = ไม่มีพรอมต์สำหรับกำหนดการ: { $cadence }

journal.cli.think.plan.empty.weekly = ไม่มีพรอมต์สำหรับกำหนดการ: { $weekly }

journal.cli.think.plan.flush = วันที่ { $day } { $flush_flag } ช่วง { $segment }

journal.cli.think.plan.flush.empty = ไม่มีเอเจนต์ที่เข้าเงื่อนไขสำหรับ --flush

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] สร้าง  { $name }
   *[agent] เอเจนต์  { $name }
}

journal.cli.think.plan.idle = ช่วงที่ไม่มีกิจกรรม: เขียนเฉพาะไฟล์โครง (ยกเว้นเมื่อใช้ { $refresh_flag })

journal.cli.think.plan.orchestrator = ตัวควบคุมงาน Sense (ตามลำดับ):

journal.cli.think.plan.post.indexer = ขั้นตอนหลังประมวลผล: { $command }

journal.cli.think.plan.post.stats = ขั้นตอนหลังประมวลผล: { $command }

journal.cli.think.plan.pre = ขั้นตอนก่อนประมวลผล:  { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = ลำดับความสำคัญ { $priority }:

journal.cli.think.plan.reprocess = { $count ->
   *[other] วันที่ { $day } — ประมวลผลซ้ำ { $count } ช่วง
}

journal.cli.think.plan.reprocess.record = วันที่ { $day } — ประมวลผลซ้ำ { $count } ช่วง

journal.cli.think.plan.schedule.empty = ไม่มีพรอมต์สำหรับกำหนดการ: { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = ข้าม { $name } — ไม่มีกิจกรรม: { $facets }

journal.cli.think.plan.state = เครื่องสถานะกิจกรรม: อัปเดตตามช่วง

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (มีอยู่แล้ว) — ทำทุกครั้งเมื่อมีกิจกรรม
    [new] { $step }. { $name } ({ $kind }/{ $format }) (ใหม่) — ทำทุกครั้งเมื่อมีกิจกรรม
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — ทำทุกครั้งเมื่อมีกิจกรรม
}

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (มีอยู่แล้ว) — เมื่อมีข้อความถอดเสียงพูด (ไม่ขวางการประมวลผลช่วง)
    [new] { $step }. { $name } ({ $kind }/{ $format }) (ใหม่) — เมื่อมีข้อความถอดเสียงพูด (ไม่ขวางการประมวลผลช่วง)
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — เมื่อมีข้อความถอดเสียงพูด (ไม่ขวางการประมวลผลช่วง)
}

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (มีอยู่แล้ว) — เมื่อ { $recommend_screen_record }
    [new] { $step }. { $name } ({ $kind }/{ $format }) (ใหม่) — เมื่อ { $recommend_screen_record }
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — เมื่อ { $recommend_screen_record }
}

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (มีอยู่แล้ว) — ต้องทำ
    [new] { $step }. { $name } ({ $kind }/{ $format }) (ใหม่) — ต้องทำ
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — ต้องทำ
}

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (มีอยู่แล้ว) เมื่อมีเวกเตอร์ฝังตัวของเสียง
    [new] { $step }. { $name } ({ $kind }/{ $format }) (ใหม่) เมื่อมีเวกเตอร์ฝังตัวของเสียง
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) เมื่อมีเวกเตอร์ฝังตัวของเสียง
}

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] สร้าง  { $name }/{ $facet } (มีอยู่แล้ว)
    [generator_new] สร้าง  { $name }/{ $facet } (ใหม่)
    [generator_plain] สร้าง  { $name }/{ $facet }
    [agent_existing] เอเจนต์  { $name }/{ $facet } (มีอยู่แล้ว)
    [agent_new] เอเจนต์  { $name }/{ $facet } (ใหม่)
   *[agent_plain] เอเจนต์  { $name }/{ $facet }
}

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] สร้าง  { $name } (มีอยู่แล้ว)
    [generator_new] สร้าง  { $name } (ใหม่)
    [generator_plain] สร้าง  { $name }
    [agent_existing] เอเจนต์  { $name } (มีอยู่แล้ว)
    [agent_new] เอเจนต์  { $name } (ใหม่)
   *[agent_plain] เอเจนต์  { $name }
}

journal.cli.think.plan.total = { $total ->
   *[other] รวม: เอเจนต์ { $total } ตัว
}

journal.cli.think.plan.total.record = รวม: เอเจนต์ { $total } ตัว

journal.cli.think.plan.weekly = วันที่ { $day } — เอเจนต์รายสัปดาห์

journal.cli.think.preflight.disk = พื้นที่ดิสก์ของ journal ของคุณเต็ม ({ $detail }) วิธีแก้: เพิ่มพื้นที่ว่างบนดิสก์นั้น แล้วเริ่ม journal ของคุณอีกครั้ง

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }; ใช้เส้นทางที่มีตัวควบคุมหรือหยุดโปรเซสนั้นตามขั้นตอน

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }; ใช้เส้นทางที่มีตัวควบคุมหรือหยุดโปรเซสปัจจุบันตามขั้นตอน

journal.cli.think.priority.environment = ลำดับความสำคัญของงานไม่ถูกต้อง: { $error }

journal.cli.think.priority.syntax = ลำดับความสำคัญของงานไม่ถูกต้อง ต้องระบุระดับ 1–6 และเวลาต้นทาง

journal.cli.think.repair.segment.missing = ไม่พบช่วงที่จะซ่อม

journal.cli.think.reprocess.record = บันทึกผลการประมวลผลซ้ำไม่ได้: { $error }

journal.cli.think.retry.activity.changed = สิทธิ์สำหรับลองทำกิจกรรมอีกครั้งเปลี่ยนไป

journal.cli.think.retry.activity.released = ไม่ได้พักกิจกรรมไว้แล้ว

journal.cli.think.retry.daily.changed = สิทธิ์สำหรับลองงานรายวันอีกครั้งเปลี่ยนไป

journal.cli.think.retry.daily.missing = ไม่พบสิทธิ์สำหรับงานรายวัน

journal.cli.think.retry.daily.released = ไม่ได้ระงับงานรายวันแล้ว

journal.cli.think.retry.daily.terminal.missing = ไม่พบบันทึกสถานะสุดท้ายของงานรายวัน

journal.cli.think.retry.daily.unresolved = การลองงานรายวันอีกครั้งยังไม่สิ้นสุด

journal.cli.think.retry.daily.unused = ตัวเขียนผลรายวันไม่ได้ใช้สิทธิ์สำหรับลองอีกครั้ง

journal.cli.think.retry.day.mismatch = วันที่ลองอีกครั้งไม่ตรงกัน

journal.cli.think.retry.evidence.missing = ไม่พบหลักฐานสำหรับการลองอีกครั้ง

journal.cli.think.retry.permission.changed = สิทธิ์สำหรับลองอีกครั้งเปลี่ยนไป

journal.cli.think.retry.raw.coordinate.invalid = พิกัดสำหรับลองงานเนทีฟอีกครั้งไม่ถูกต้อง

journal.cli.think.retry.raw.coordinate.utf8 = พิกัดสำหรับลองอีกครั้งไม่ได้เข้ารหัสแบบ UTF8

journal.cli.think.retry.raw.fingerprint.invalid = ลายนิ้วมือของอินพุตที่ทำให้งานเนทีฟล้มเหลวมีรูปแบบไม่ถูกต้อง

journal.cli.think.retry.raw.handler.missing = ไม่มีตัวจัดการสำหรับงานเนทีฟที่ล้มเหลว

journal.cli.think.retry.raw.header.incomplete = ส่วนหัวการประมวลผลเนทีฟไม่สมบูรณ์

journal.cli.think.retry.raw.header.kind = ส่วนหัวการประมวลผลเนทีฟต้องเป็นออบเจ็กต์

journal.cli.think.retry.raw.kind = ไม่ใช่การวิเคราะห์แบบเนทีฟ

journal.cli.think.retry.raw.parent.missing = ผลลัพธ์เนทีฟไม่มีไดเรกทอรีระดับบน

journal.cli.think.retry.raw.permission.unused = ตัวเขียนผลลัพธ์เนทีฟไม่ได้ใช้สิทธิ์สำหรับลองอีกครั้ง

journal.cli.think.retry.raw.receipt.changed = หลักฐานผลลัพธ์สุดท้ายของงานเนทีฟเปลี่ยนไป

journal.cli.think.retry.raw.receipt.missing = ไม่พบหลักฐานผลลัพธ์สุดท้ายของงานเนทีฟ

journal.cli.think.retry.raw.receipt.unpublished = ตัวเขียนผลลัพธ์เนทีฟยังไม่ได้เผยแพร่หลักฐานผลลัพธ์สุดท้ายของการลองครั้งนี้

journal.cli.think.retry.raw.receipt.unreadable = อ่านหลักฐานผลลัพธ์สุดท้ายของงานเนทีฟไม่ได้

journal.cli.think.retry.raw.record.malformed = รายการประมวลผลเนทีฟมีรูปแบบไม่ถูกต้อง

journal.cli.think.retry.raw.released = ไม่ได้ระงับผลลัพธ์เนทีฟแล้ว

journal.cli.think.retry.raw.schema.unknown = ไม่รู้จักสคีมาการประมวลผลเนทีฟ

journal.cli.think.retry.raw.source.invalid = งานเนทีฟที่ล้มเหลวไม่มีชื่อไฟล์ต้นทางที่ปลอดภัย

journal.cli.think.retry.raw.source.mismatch = ต้นทางของงานเนทีฟที่ล้มเหลวไม่ตรงกับผลลัพธ์

journal.cli.think.retry.segment.changed = สิทธิ์สำหรับลองประมวลผลช่วงอีกครั้งเปลี่ยนไป

journal.cli.think.retry.talent.disabled = talent ที่ระงับไว้ไม่ได้เปิดใช้งานแล้ว

journal.cli.think.retry.talent.dispatch = ส่ง talent ที่ระงับไว้ไปทำงานไม่ได้

journal.cli.think.retry.talent.segment.missing = ช่วงนี้ไม่มีแล้ว

journal.cli.think.retry.talent.skipped = ลองรัน talent ที่ระงับไว้อีกครั้งไม่ได้

journal.cli.think.routing.log.malformed = อ่านข้อมูลกู้คืนการกำหนดเส้นทางจากบันทึกสถานะระบบที่มีรูปแบบไม่ถูกต้องไม่ได้

journal.cli.think.routing.source.invalid = ต้นทางการกำหนดเส้นทางที่เก็บไว้ไม่ถูกต้อง

journal.cli.think.segment.ambiguous = { $count ->
   *[other] ระบุช่วง { $day }/{ $segment } ไม่ชัดเจน: มีสตรีมข้อมูล { $count } สตรีมที่ใช้ชื่อนี้
}

journal.cli.think.sense.complete = ประมวลผลแบบชุดเสร็จแล้ว

journal.cli.think.sense.config.concurrency = sense: { $handler }.{ $setting } ไม่ถูกต้อง ใช้ค่าเริ่มต้น 1

journal.cli.think.sense.config.read = sense: อ่านการตั้งค่าของ journal ไม่ได้: { $error }

journal.cli.think.sense.config.runtime = sense: { $handler }.{ $setting } ไม่ถูกต้อง ใช้ค่าเริ่มต้น { $seconds } วินาที

journal.cli.think.sense.conflict = ใช้ { $sense_batch_flag } ร่วมกับ { $options } ไม่ได้

journal.cli.think.sense.day = { $sense_batch_flag } ต้องใช้ร่วมกับ { $day_flag }

journal.cli.think.sense.day.missing = ไม่พบไดเรกทอรีของวัน: { $path }

journal.cli.think.sense.deferred = { $quantity ->
   *[other] เลื่อนการประมวลผลแบบชุด: ตัวจัดการ { $deferred } จาก { $ran } ตัวกำลังรอ ระบบจะลองประมวลผลไฟล์ที่ยังไม่เสร็จอีกครั้ง
}

journal.cli.think.sense.dry.empty = ไม่พบไฟล์ที่ยังไม่ได้ประมวลผล

journal.cli.think.sense.dry.would.process = { $quantity ->
   *[other] จะประมวลผลไฟล์ { $count } ไฟล์ ({ $breakdown }):
}

journal.cli.think.sense.error.delete = ลบ { $path } ไม่ได้: { $error }

journal.cli.think.sense.error.deleted.dirty = การประมวลผลซ้ำลบ { $path } แล้ว แต่บันทึกสถานะลงดิสก์ถาวรไม่ได้ว่าต้องประมวลผลวันที่ { $day } ใหม่: { $detail }

journal.cli.think.sense.error.failed = ไม่สำเร็จ { $failed } จาก { $ran } งานที่รัน

journal.cli.think.sense.error.held = โปรเซสอื่นถือล็อกการประมวลผล Sense แบบชุดสำหรับวันที่ { $day }

journal.cli.think.sense.error.join = ตัวประมวลผลงาน Sense หยุดไม่สมบูรณ์

journal.cli.think.sense.error.lease = ล็อกการประมวลผล Sense แบบชุดมีข้อผิดพลาด: { $error }

journal.cli.think.sense.error.runtime = ใช้งานรันไทม์ callosum สำหรับงานแบบชุดไม่ได้

journal.cli.think.sense.error.scan = สแกน { $path } ไม่ได้: { $error }

journal.cli.think.sense.error.timeout = การประมวลผล Sense แบบชุดหมดเวลาหลัง { $duration }

journal.cli.think.sense.files = { $quantity ->
   *[other] พบไฟล์ที่ยังไม่ได้ประมวลผล { $count } ไฟล์ ({ $extensions })
}

journal.cli.think.sense.interrupted.write = บันทึกเหตุการณ์ { $event } ไปที่ { $path } ไม่สำเร็จ: { $error }

journal.cli.think.sense.lease.skip = มีโปรเซสถือล็อกประมวลผล Sense แบบชุดสำหรับวันที่ { $day } อยู่ จึงข้ามการตรวจไฟล์ชุดนี้

journal.cli.think.sense.nothing = ไม่พบไฟล์ที่ยังไม่ได้ประมวลผลใน { $path }

journal.cli.think.sense.priority.encoding = { $variable } มีข้อมูล UTF-8 ที่ไม่ถูกต้อง

journal.cli.think.sense.processing.day = { $quantity ->
   *[other] กำลังประมวลผลไฟล์ของวันที่ { $day } พร้อมกัน { $jobs } งาน
}

journal.cli.think.sense.processing.segment = { $quantity ->
   *[other] กำลังประมวลผลไฟล์ของวันที่ { $day } (ช่วง: { $segment }) พร้อมกัน { $jobs } งาน
}

journal.cli.think.sense.refused = ปฏิเสธการประมวลผล Sense แบบชุด: { $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
   *[other] ลบไฟล์ผลลัพธ์แล้ว { $count } ไฟล์
}

journal.cli.think.sense.reprocess.deleted.file = ลบแล้ว: { $path }

journal.cli.think.sense.reprocess.dry.empty = ไม่มีไฟล์ให้ลบ

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
   *[other] จะลบไฟล์ผลลัพธ์ { $count } ไฟล์:
}

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
   *[other] เก็บข้อความถอดเสียง { $count } รายการที่สร้างก่อนเปิด "เว้นเสียงของคนอื่น" ไว้ ปิดตัวเลือกนี้เพื่อประมวลผลข้อความเหล่านั้นซ้ำ
}

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
   *[other] เก็บไฟล์ผลลัพธ์ { $count } ไฟล์ที่สร้างขณะเปิด "เว้นเสียงของคนอื่น" ไว้ โดยไม่ประมวลผลซ้ำ
}

journal.cli.think.sense.retry.changed = อินพุตสำหรับลองงานเนทีฟอีกครั้งเปลี่ยนไป

journal.cli.think.sense.retry.handler = ไม่รู้จักตัวจัดการการลองงานเนทีฟอีกครั้ง

journal.cli.think.sense.retry.kind = การลองอีกครั้งไม่ใช่การวิเคราะห์แบบเนทีฟ

journal.cli.think.sense.retry.mismatch = ตัวจัดการข้อผิดพลาดเนทีฟไม่ตรงกับต้นทาง

journal.cli.think.sense.worker.authority = สิทธิ์เริ่ม { $handler } ไม่ได้อยู่ภายใต้การจัดการ

journal.cli.think.sense.worker.deferred = เลื่อนงาน (ออกด้วยรหัส { $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } ออกด้วยรหัส { $code }

journal.cli.think.sense.worker.failed = ไม่สำเร็จ (ออกด้วยรหัส { $code })

journal.cli.think.sense.worker.launch = เริ่มโปรเซส { $handler } ไม่สำเร็จ

journal.cli.think.sense.worker.launch.failed = sense: เริ่ม { $handler } ไม่สำเร็จ: { $error }

journal.cli.think.sense.worker.log.tail = sense: บันทึกวินิจฉัยของตัวจัดการ log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: อ่านบันทึกวินิจฉัยของตัวจัดการ log={ $log } ไม่ได้: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } ออกด้วยรหัส 0 แต่ผลลัพธ์ยังไม่เสร็จ (ผลวิเคราะห์ไม่สมบูรณ์): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } ออกด้วยรหัส 0 โดยไม่มีไฟล์ผลลัพธ์ปกติ: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } ออกด้วยรหัส 0 แต่ผลลัพธ์ยังไม่เสร็จ ({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } ออกด้วยรหัส 0 แต่ไม่มีผลลัพธ์ที่อ่านได้ที่ { $path }: { $error }

journal.cli.think.sense.worker.pool = ใช้งานกลุ่มตัวประมวลผลงาน { $handler } ไม่ได้

journal.cli.think.sense.worker.program.executable = ตัวเรียก { $handler } ใช้ current_exe ไม่สำเร็จ: { $error }

journal.cli.think.sense.worker.program.missing = ไม่พบตัวเรียก { $handler }: { $path }

journal.cli.think.sense.worker.program.nonexecutable = เรียกใช้ตัวเรียก { $handler } ไม่ได้: { $path }

journal.cli.think.sense.worker.program.nonregular = ตัวเรียก { $handler } ไม่ใช่ไฟล์: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: process-tree-not-reaped handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: ระบบหยุดโปรเซสไม่สำเร็จ handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler } watchdog_timeout หลัง { $seconds } วินาที

journal.cli.think.sense.worker.watchdog = ตัวเฝ้าระวังระบบหรือการรอโปรเซสล้มเหลว

journal.cli.think.settle.save = ไม่ได้บันทึกสถานะการสรุปกิจกรรม: { $error }

journal.cli.think.updated.capability = ใช้ความสามารถประมวลผลงานตกค้างบนแพลตฟอร์มนี้ไม่ได้

journal.cli.think.updated.conflict = ใช้ { $updated_flag } ร่วมกับ { $options } ไม่ได้

journal.cli.think.updated.io = I/O สำหรับประมวลผลงานตกค้างล้มเหลวที่ { $path }: { $error }

journal.cli.think.updated.marker = ตัวระบุการประมวลผลงานตกค้างมีข้อผิดพลาด: { $error }

journal.cli.think.updated.path = พาธ journal สำหรับประมวลผลงานตกค้างมีข้อผิดพลาด: { $error }

journal.cli.think.updated.state = สถานะการประมวลผลงานตกค้างมีรูปแบบไม่ถูกต้อง: { $detail }

journal.cli.think.usage.error = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: { $message }

journal.cli.think.validation.activity.incompatible = ใช้ { $activity_flag } ร่วมกับ { $segment_flag }, { $segments_flag } หรือ { $flush_flag } ไม่ได้

journal.cli.think.validation.activity.requires.day = { $activity_flag } ต้องใช้ร่วมกับ { $day_flag }

journal.cli.think.validation.activity.requires.facet = { $activity_flag } ต้องใช้ร่วมกับ { $facet_flag }

journal.cli.think.validation.cadence.incompatible = ใช้ { $cadence_flag } ร่วมกับ { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag } หรือ { $weekly_flag } ไม่ได้

journal.cli.think.validation.daily.only = { $daily_only_flag } ต้องใช้ร่วมกับ { $day_flag } และใช้กับโหมดการคิดอื่นไม่ได้

journal.cli.think.validation.facet.requires.activity = { $facet_flag } ต้องใช้ร่วมกับ { $activity_flag }

journal.cli.think.validation.flush.incompatible = ใช้ { $flush_flag } ร่วมกับ { $segments_flag } หรือ { $refresh_flag } ไม่ได้

journal.cli.think.validation.flush.requires.segment = { $flush_flag } ต้องใช้ร่วมกับ { $segment_flag }

journal.cli.think.validation.multi.worker.unlimited.jobs = ใช้ { $jobs_flag } 0 ร่วมกับ { $segments_flag } ที่ใช้หลายตัวประมวลผลงานไม่ได้ กำหนด { $jobs_flag } ให้เป็นจำนวนบวก หรือใช้ { $segment_workers_flag } 1

journal.cli.think.validation.no.activity.prompts.with.activity = ใช้ { $no_activity_prompts_flag } ร่วมกับ { $activity_flag } ไม่ได้

journal.cli.think.validation.reactivate.incompatible.refresh = ใช้ { $reactivate_flag } ร่วมกับ { $refresh_flag } ไม่ได้

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } ต้องใช้ร่วมกับ { $activity_flag }

journal.cli.think.validation.repair.segment = { $repair_segment_flag } ต้องใช้ร่วมกับ { $day_flag } และ { $segment_flag } และใช้กับโหมดการคิดอื่นไม่ได้

journal.cli.think.validation.retry.unit = { $retry_unit_flag } ต้องใช้ร่วมกับ { $day_flag } และ { $retry_cause_flag } โดยไม่ใช้โหมดการคิดอื่น

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } ต้องอยู่ระหว่าง 1 ถึง 32

journal.cli.think.validation.segments.incompatible = ใช้ { $segments_flag } ร่วมกับ { $segment_flag } หรือ { $facet_flag } ไม่ได้

journal.cli.think.validation.settle.incompatible = ใช้ { $settle_flag } ร่วมกับ { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag } หรือ { $cadence_flag } ไม่ได้

journal.cli.think.validation.weekly.incompatible = ใช้ { $weekly_flag } ร่วมกับ { $segment_flag }, { $segments_flag }, { $activity_flag } หรือ { $flush_flag } ไม่ได้

journal.cli.think.validation.work.intent = { $work_intent_flag } ต้องใช้กับคำขอให้ประมวลผลรายวันใหม่ตั้งแต่ต้น

journal.cli.think.wait.cortex = รอ cortex ไม่สำเร็จ: { $error }

journal.cli.think.wait.failed = รอไม่สำเร็จ: { $error }

journal.cli.transcribe.audio.directory = ไฟล์เสียงต้องอยู่ในไดเรกทอรีของช่วง ({ $pattern }) แต่ไดเรกทอรีระดับบนคือ: { $parent }

journal.cli.transcribe.audio.format = ไม่รองรับรูปแบบเสียง { $extension } รูปแบบที่รองรับ: { $formats }

journal.cli.transcribe.audio.missing = ไม่พบไฟล์เสียง{ $line_break }  ลองพาธสัมบูรณ์:           { $absolute }{ $line_break }  ลองพาธสัมพันธ์กับ journal: { $relative }

journal.cli.transcribe.backend.choice = อาร์กิวเมนต์ { $backend_flag }: ใช้ "{ $backend }" ไม่ได้ (เลือกจาก { $choices })

journal.cli.transcribe.backend.duplicate = อาร์กิวเมนต์ { $backend_flag }: ระบุได้เพียงครั้งเดียว

journal.cli.transcribe.batch.day = { $count ->
   *[other] { $verb }: อ่านข้อมูล { $count } วันไม่ได้
}

journal.cli.transcribe.batch.day.record = { $verb }: อ่านข้อมูล { $count } วันไม่ได้

journal.cli.transcribe.batch.failed = การถอดเสียง: ไม่สำเร็จ { $failed } รายการ

journal.cli.transcribe.claim.input.cancelled = ยกเลิกการตรวจสอบอินพุตที่จะประมวลผลแล้ว

journal.cli.transcribe.claim.input.changed.commit = อินพุตที่จะประมวลผลเปลี่ยนไปก่อนการเผยแพร่

journal.cli.transcribe.claim.input.changed.open = อินพุตที่จะประมวลผลเปลี่ยนไประหว่างเปิด

journal.cli.transcribe.claim.input.changed.read = อินพุตที่จะประมวลผลเปลี่ยนไประหว่างอ่าน

journal.cli.transcribe.claim.input.no.attempt = อินพุตนี้ยังไม่มีการลองสร้างผลลัพธ์

journal.cli.transcribe.claim.input.not.file = อินพุตที่จะประมวลผลไม่ใช่ไฟล์ปกติ

journal.cli.transcribe.claim.lock.invalid = รายการล็อกถาวร { $name } ไม่ถูกต้อง

journal.cli.transcribe.claim.lock.missing = ไม่พบไดเรกทอรีระดับบนของล็อกถาวร: { $path }

journal.cli.transcribe.claim.lock.mode = รายการล็อกถาวรมีโหมด { $mode } ต้องเป็น 600: { $path }

journal.cli.transcribe.claim.lock.namespace = รายการล็อกถาวรเปลี่ยนไประหว่างขอล็อก: { $path }

journal.cli.transcribe.claim.lock.parent.changed = ไดเรกทอรีระดับบนของล็อกถาวรเปลี่ยนไประหว่างขอล็อก: { $path }

journal.cli.transcribe.claim.parent.missing = ไม่พบไดเรกทอรีระดับบน

journal.cli.transcribe.claim.root.absent = ไม่มีไดเรกทอรีรากของ journal

journal.cli.transcribe.claim.root.absolute = รากของ journal ต้องเป็นพาธสัมบูรณ์

journal.cli.transcribe.claim.root.ancestor = พาธมาตรฐานของราก journal มีไดเรกทอรีระดับบนที่ไม่ได้เข้ารหัส UTF-8

journal.cli.transcribe.claim.root.canonical.absolute = พาธมาตรฐานของราก journal ไม่ใช่พาธสัมบูรณ์

journal.cli.transcribe.claim.root.changed = ต้นทางของ journal เปลี่ยนไประหว่างเข้าถึง

journal.cli.transcribe.claim.root.component = พาธมาตรฐานของราก journal ไม่มีส่วนสุดท้าย

journal.cli.transcribe.claim.root.directory = รากของ journal ไม่ใช่ไดเรกทอรี

journal.cli.transcribe.claim.root.invalid = รากของ journal { $path } ไม่ถูกต้อง: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = ไม่รองรับรากของ journal { $path }: { $detail }

journal.cli.transcribe.claim.segment.not.covered = การลองสร้างผลลัพธ์เหล่านี้ไม่ครอบคลุมช่วงนี้

journal.cli.transcribe.claim.target.name = ไม่พบชื่อเป้าหมายของล็อก

journal.cli.transcribe.config.backend = { $key } ในการตั้งค่า journal ไม่ถูกต้อง เลือกจาก: { $backends }

journal.cli.transcribe.error.asset.absent = ไม่พบไฟล์โมเดล { $asset } ที่มีข้อมูล ค้นหาแล้วใน { $paths }

journal.cli.transcribe.error.asset.digest = ไฟล์โมเดล { $asset } ที่ { $path } มีค่า { $code_sha256 } { $actual } ค่าที่ต้องการคือ { $expected }

journal.cli.transcribe.error.asset.executable = ระบุไฟล์ที่กำลังรันไม่ได้: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } ไม่มีไฟล์โมเดล { $asset } ที่มีข้อมูล

journal.cli.transcribe.error.audio.budget = จำนวนตัวอย่างที่ถอดรหัสเกินขีดจำกัด { $limit } สำหรับ { $path }

journal.cli.transcribe.error.audio.corrupt = อินพุตเสียง { $path } เสียหาย: { $detail }

journal.cli.transcribe.error.audio.empty = อินพุตเสียงว่างเปล่า: { $path }

journal.cli.transcribe.error.audio.ffmpeg = { $code_ffmpeg } พบข้อผิดพลาดสำหรับ { $path }: { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
   *[other] { $flushed ->
       *[other] ตัวปรับอัตราสุ่มเสียงยังระบายข้อมูลไม่หมดสำหรับ { $path } หลังทำ { $iterations } รอบ (ระบายแล้ว { $flushed } ตัวอย่าง ยังหน่วงอยู่ { $remaining } ตัวอย่าง)
    }
}

journal.cli.transcribe.error.audio.io = { $code_i_o } พบข้อผิดพลาดสำหรับ { $path }: { $error }

journal.cli.transcribe.error.audio.sample.rate = อัตราสุ่มเสียง { $code_wav } ไม่ถูกต้อง: { $rate }

journal.cli.transcribe.error.audio.samples = ถอดรหัสตัวอย่างเสียงจาก { $path } ไม่ได้

journal.cli.transcribe.error.audio.sidecar.create = สร้างไฟล์ประกอบ { $code_f32le } ที่ { $path } ไม่ได้: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = ซิงก์ไฟล์ประกอบ { $code_f32le } ที่ { $path } ไม่ได้: { $error }

journal.cli.transcribe.error.audio.sidecar.write = เขียนไฟล์ประกอบ { $code_f32le } ที่ { $path } ไม่ได้: { $error }

journal.cli.transcribe.error.audio.stream = ไม่มีสตรีมเสียงใน { $path }

journal.cli.transcribe.error.audio.wav.size = { $samples ->
   *[other] ข้อมูล WAV ใหญ่เกินช่อง { $riff_u32 }: { $samples } ตัวอย่าง
}

journal.cli.transcribe.error.backend.memory = ไม่มีแบ็กเอนด์ { $code_stt } ที่ใช้ได้ (หน่วยความจำที่มี: { $available } ขั้นต่ำสำหรับการทำงานบนเครื่อง: { $floor })

journal.cli.transcribe.error.backend.platform = แบ็กเอนด์ { $code_stt } ใช้ไม่ได้บนแพลตฟอร์มของโฮสต์นี้: { $backend }

journal.cli.transcribe.error.cancelled = ยกเลิกการถอดเสียงแบบฝังก่อนเผยแพร่ผล

journal.cli.transcribe.error.claim = ขอสิทธิ์ประมวลผลการถอดเสียงสำหรับ { $path } ไม่ได้: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = ปิดการจัดการเสียงแบบเป็นความลับอยู่

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = ช่องทางแบบเป็นความลับไม่อนุญาตให้ใช้แบ็กเอนด์ { $code_stt } { $backend } เสียงดิบต้องอยู่บนเครื่อง

journal.cli.transcribe.error.confidential.failure = การถอดเสียงแบบเป็นความลับ { $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = { $code_stt } แบบโฮสต์ตอบกลับด้วย { $code_http } { $status }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = { $code_stt } แบบโฮสต์ตอบกลับด้วย { $code_http } 401

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = ตรวจเงื่อนไขเข้าใช้การประมวลผลแบบเป็นความลับไม่สำเร็จ

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = ช่องทางการรับรองสำหรับการประมวลผลแบบเป็นความลับยังไม่พร้อม

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = เอนด์พอยต์แบบเป็นความลับไม่มีข้อมูลยืนยันตัวตน

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = ช่องทางแบบเป็นความลับไม่มีเอนด์พอยต์ { $code_byo } แบบเป็นความลับ

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = ช่องทางแบบเป็นความลับไม่ได้ทำงานแล้ว

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = รายการคำหนึ่งรายการว่างเปล่า

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = รายการคำหนึ่งรายการขาดคีย์ที่จำเป็น

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = รายการคำหนึ่งรายการขาด `end`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = รายการคำหนึ่งรายการขาด `start`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = รายการคำหนึ่งรายการขาด `word`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = รายการคำหนึ่งรายการไม่ใช่ออบเจ็กต์

journal.cli.transcribe.error.confidential.word.contract = การตอบกลับจาก { $code_stt } แบบโฮสต์ไม่ตรงข้อกำหนด { $code_json } แบบละเอียด: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = การตอบกลับไม่มีอาร์เรย์ words

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = การตอบกลับมีข้อความแต่ไม่มีเวลาของแต่ละคำ

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = การตอบกลับไม่ใช่ออบเจ็กต์

journal.cli.transcribe.error.confidential.word.response.was.not.json = การตอบกลับไม่ใช่ { $code_json }

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = ค่า `{ $key }` ของคำไม่ใช่จำนวนจำกัด (พบ { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = { $code_json } จากโปรแกรมช่วยไม่ใช่ออบเจ็กต์

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = การตอบกลับจากโปรแกรมช่วยมี { $key } ที่ไม่ถูกต้อง

journal.cli.transcribe.error.coreml.helper.response.missing.key = การตอบกลับจากโปรแกรมช่วยขาด { $key }

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = การตอบกลับจากโปรแกรมช่วยขาด { $code_token_timings }

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = โปรแกรมช่วยส่งข้อความถอดเสียงมาโดยไม่มีเวลาของแต่ละโทเค็น

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = รวมเวลาของโทเค็นจากโปรแกรมช่วยแล้วไม่ได้คำใดเลย

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = { $code_json } ของเวอร์ชันโปรแกรมช่วยไม่ใช่ออบเจ็กต์

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = การตอบกลับเรื่องเวอร์ชันจากโปรแกรมช่วยขาด { $field }

journal.cli.transcribe.error.coreml.missing.stderr.pipe = ไม่พบไปป์ { $code_stderr }

journal.cli.transcribe.error.coreml.missing.stdout.pipe = ไม่พบไปป์ { $code_stdout }

journal.cli.transcribe.error.coreml.name.reader.panicked = ตัวอ่าน { $name } หยุดเพราะข้อผิดพลาดร้ายแรง

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = ยังไม่ได้ติดตั้งโมเดล { $code_parakeet } { $code_coreml }: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = โปรแกรมช่วย { $code_parakeet } จบด้วยสถานะ { $status }

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = ไม่พบโปรแกรมช่วย { $code_parakeet }: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = โปรแกรมช่วย { $code_parakeet } ไม่ใช่ไฟล์: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = เรียกใช้โปรแกรมช่วย { $code_parakeet } ไม่ได้: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = โปรแกรมช่วย { $code_parakeet } หมดเวลา

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = โปรแกรมช่วย { $code_parakeet } หมดเวลาหลัง { $seconds } วินาที

journal.cli.transcribe.error.coreml.publication.busy = ล็อกการเผยแพร่ของ { $code_parakeet } { $code_coreml } กำลังใช้งานอยู่

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = เวลาของโทเค็นต้องเป็นออบเจ็กต์

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = อุปกรณ์ต้องเป็นค่าใดค่าหนึ่งจาก: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = รองรับ { $code_parakeet_cpp } เฉพาะบน linux และ windows

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = โปรแกรมช่วย { $code_parakeet } ยังไม่พร้อม

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = การตอบกลับมีข้อความแต่ไม่มีเวลาของแต่ละคำ

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = เวลาของคำมีค่าตัวเลขที่ไม่ถูกต้อง

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = ข้อความของรายการเวลาคำว่างเปล่า

journal.cli.transcribe.error.input.inspect = ตรวจสอบอินพุต { $path } ไม่ได้: { $detail }

journal.cli.transcribe.error.orphan = ลบไฟล์ { $code_npz } ที่ไม่มีรายการอ้างอิงที่ { $path } ไม่ได้: { $detail }

journal.cli.transcribe.error.payload.parent = ปลายทางของข้อความถอดเสียงไม่มีไดเรกทอรีระดับบน

journal.cli.transcribe.error.process.admission = ตรวจเงื่อนไขเริ่มงานแบบโฮสต์ไม่สำเร็จ: { $reason }

journal.cli.transcribe.error.process.capability = ใช้ความสามารถของโฮสต์ไม่ได้: { $needed }

journal.cli.transcribe.error.process.command = เริ่มโปรเซสด้วยคำสั่งว่างไม่ได้

journal.cli.transcribe.error.process.confirm = ยืนยันหลังเริ่มโปรเซส pid { $pid } ไม่สำเร็จ: { $error }

journal.cli.transcribe.error.process.explicit = สิทธิ์นี้ไม่ได้ระบุชัดเจนว่าไม่มีเจ้าของ

journal.cli.transcribe.error.process.identity = เก็บข้อมูลระบุตัวที่ผูกกับเวลาเริ่มของโปรเซส pid { $pid } ไม่สำเร็จ

journal.cli.transcribe.error.process.log = เตรียมบันทึกการทำงานไม่สำเร็จ: { $error }

journal.cli.transcribe.error.process.output = อ่านผลลัพธ์ของโปรเซสลูกไม่ได้

journal.cli.transcribe.error.process.spawn = เริ่มโปรเซสลูกไม่สำเร็จ: { $error }

journal.cli.transcribe.error.process.terminate = หยุดโปรเซสลูกไม่สำเร็จ: { $error }

journal.cli.transcribe.error.process.unowned.reason = เหตุผลของ { $code_explicitlyunowned } ต้องมีข้อความ

journal.cli.transcribe.error.speaker.analysis = วิเคราะห์ผู้พูดไม่สำเร็จ: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = ข้อความย่อยในการถอดเสียงฉบับเต็มไม่มี { $field } ที่ถูกต้อง

journal.cli.transcribe.error.terminal.payload = เตรียมข้อมูลผลถอดเสียงสถานะสิ้นสุดไม่ได้: { $detail }

journal.cli.transcribe.error.terminal.payload.path = เตรียมหรือลบข้อมูลผลถอดเสียงสถานะสิ้นสุด { $path } ไม่ได้: { $detail }

journal.cli.transcribe.error.terminal.request = แปลงคำขอของตัวเขียนผลถอดเสียงสถานะสิ้นสุดไม่ได้: { $detail }

journal.cli.transcribe.error.transcript.payload = เตรียมข้อมูลข้อความถอดเสียงไม่ได้: { $detail }

journal.cli.transcribe.error.transcript.payload.path = เตรียมหรือลบข้อมูลข้อความถอดเสียง { $path } ไม่ได้: { $detail }

journal.cli.transcribe.error.transcript.request = แปลงคำขอของตัวเขียนข้อความถอดเสียงให้อยู่ในรูปแบบส่งต่อไม่ได้: { $detail }

journal.cli.transcribe.error.vad.contract.exit = โปรแกรมช่วย { $code_vad } ไม่ตรงข้อกำหนด (ออกด้วยรหัส { $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = โปรแกรมช่วย { $code_vad } ไม่ตรงข้อกำหนด (ออกด้วยรหัส { $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = โปรแกรมช่วย { $code_vad } ไม่ตรงข้อกำหนด (ไม่มีรหัสออก): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = โปรแกรมช่วย { $code_vad } ไม่ตรงข้อกำหนด (ไม่มีรหัสออก): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = สร้างไดเรกทอรีอินพุตของ { $code_vad } ไม่ได้: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = ลบไดเรกทอรีอินพุตของ { $code_vad } ไม่ได้: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = ลบไดเรกทอรีอินพุตของ { $code_vad } ไม่ได้: อินพุตยังใช้งานอยู่

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = ส่งคำขอ { $code_vad } ไม่ได้: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = แปลงคำขอ { $code_vad } ให้อยู่ในรูปแบบส่งต่อไม่ได้: { $error }

journal.cli.transcribe.error.vad.error.empty = การตอบกลับข้อผิดพลาดจาก { $code_vad } ว่างเปล่า

journal.cli.transcribe.error.vad.error.many = การตอบกลับข้อผิดพลาดจาก { $code_vad } มีมากกว่าหนึ่งบรรทัด

journal.cli.transcribe.error.vad.error.utf8 = การตอบกลับข้อผิดพลาดจาก { $code_vad } ไม่ใช่ { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.helper = โปรแกรมช่วย { $code_vad } { $reason } (ออกด้วยรหัส { $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = เริ่มโปรแกรมช่วย { $code_vad } ที่ { $path } ไม่ได้: { $detail }

journal.cli.transcribe.error.vad.response.empty = การตอบกลับจาก { $code_vad } ว่างเปล่า

journal.cli.transcribe.error.vad.response.many = การตอบกลับจาก { $code_vad } มีมากกว่าหนึ่งบรรทัด

journal.cli.transcribe.error.vad.response.utf8 = การตอบกลับจาก { $code_vad } ไม่ใช่ { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = การตอบกลับข้อผิดพลาดจาก { $code_vad } ขาด schema, reason หรือ detail

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = การตอบกลับข้อผิดพลาดจาก { $code_vad } ต้องเป็นออบเจ็กต์

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = การตอบกลับข้อผิดพลาดจาก { $code_vad } ไม่ตรงกับสคีมา

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = การตอบกลับข้อผิดพลาดจาก { $code_vad } ไม่ใช่ { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = ใช้งาน { $code_stdin } ของโปรแกรมช่วย { $code_vad } ไม่ได้

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = โปรแกรมช่วย { $code_vad } หยุดโดยไม่มีรหัสออก

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = การตอบกลับจาก { $code_vad } ใช้สคีมาที่ไม่รู้จัก

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = การตอบกลับจาก { $code_vad } ไม่มี { $code_has_speech } ที่เป็นบูลีน

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = การตอบกลับจาก { $code_vad } ไม่มี { $field } ที่มีค่า

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = การตอบกลับจาก { $code_vad } ไม่มี { $field } ที่เป็นจำนวนจำกัดและไม่ติดลบ

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = การตอบกลับจาก { $code_vad } ไม่มีอาร์เรย์ speech

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = การตอบกลับจาก { $code_vad } ต้องเป็นออบเจ็กต์

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = การตอบกลับจาก { $code_vad } ไม่ใช่ { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = รายการเสียงพูดของ { $code_vad } สิ้นสุดก่อนเริ่ม

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = รายการเสียงพูดของ { $code_vad } ไม่มีดัชนีตัวอย่าง { $field } ที่ถูกต้อง

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = รายการเสียงพูดของ { $code_vad } ต้องเป็นออบเจ็กต์

journal.cli.transcribe.error.vad.wait.failed = รอโปรแกรมช่วย { $code_vad } ไม่ได้: { $detail }

journal.cli.transcribe.error.vad.write = เขียนอินพุตของ { $code_vad } ไม่ได้: { $detail }

journal.cli.transcribe.error.voice.wait = การถอดเสียงแบบกรองเฉพาะเสียงกำลังรอ: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = ตรวจเงื่อนไขเริ่มโปรแกรมช่วยแบบมีขีดจำกัดไม่เสร็จทันกำหนด

journal.cli.transcribe.error.windows.blocked = { $detail }; การเก็บกวาดโปรแกรมช่วยก่อนหน้ายังขวางการเริ่มงาน: { $blockers }

journal.cli.transcribe.error.windows.cancelled = ยกเลิกโปรแกรมช่วยแบบมีขีดจำกัดแล้ว

journal.cli.transcribe.error.windows.cleanup = { $detail }; เมื่อคืนผล การเก็บกวาดยังไม่เสร็จ: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }; เมื่อคืนผล การเก็บกวาดยังไม่เสร็จ: { $cleanup }; การเก็บกวาดโปรแกรมช่วยก่อนหน้ายังขวางการเริ่มงาน: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = มีงานอื่นขอสิทธิ์เก็บกวาดโปรแกรมช่วยแบบมีขีดจำกัดอยู่

journal.cli.transcribe.error.windows.cleanup.pending = การเก็บกวาดโปรแกรมช่วยแบบมีขีดจำกัดก่อนหน้ายังขวางการเริ่มงาน

journal.cli.transcribe.error.windows.current.directory.not.directory = พาธทำงานปัจจุบันของโปรแกรมช่วยแบบมีขีดจำกัดไม่ใช่ไดเรกทอรี

journal.cli.transcribe.error.windows.current.directory.outside.package = ไดเรกทอรีปัจจุบันของโปรแกรมช่วยแบบมีขีดจำกัดอยู่นอกรากของแพ็กเกจ

journal.cli.transcribe.error.windows.current.directory.unavailable = หาพาธมาตรฐานของไดเรกทอรีปัจจุบันของโปรแกรมช่วยแบบมีขีดจำกัดไม่ได้

journal.cli.transcribe.error.windows.deadline.exceeded = โปรแกรมช่วยแบบมีขีดจำกัดทำงานไม่เสร็จทันกำหนด

journal.cli.transcribe.error.windows.executable.not.file = โปรแกรมช่วยแบบมีขีดจำกัดใช้ไฟล์เรียกทำงานที่ไม่ใช่ไฟล์ปกติ

journal.cli.transcribe.error.windows.executable.outside.package = ไฟล์เรียกทำงานของโปรแกรมช่วยแบบมีขีดจำกัดอยู่นอกรากของแพ็กเกจ

journal.cli.transcribe.error.windows.executable.unavailable = หาพาธมาตรฐานของไฟล์เรียกทำงานของโปรแกรมช่วยแบบมีขีดจำกัดไม่ได้

journal.cli.transcribe.error.windows.input.limit.exceeded = อินพุตของโปรแกรมช่วยแบบมีขีดจำกัดเกินจำนวนไบต์ที่กำหนด

journal.cli.transcribe.error.windows.input.write.failed = ตัวเขียนอินพุตของโปรแกรมช่วยแบบมีขีดจำกัดล้มเหลว

journal.cli.transcribe.error.windows.io.worker.start.failed = เริ่มตัวทำงาน { $code_i_o } สำหรับ { $stream } ของโปรแกรมช่วยแบบมีขีดจำกัดไม่ได้

journal.cli.transcribe.error.windows.job.not.quiescent = โปรแกรมช่วยแบบมีขีดจำกัดจบแล้ว แต่ยืนยันไม่ได้ว่า Job หยุดทำงานทั้งหมด

journal.cli.transcribe.error.windows.launch.failed = โปรแกรมช่วยแบบมีขีดจำกัดล้มเหลวก่อนจะได้ข้อมูลระบุตัวโปรเซสลูกที่ระบบควบคุม

journal.cli.transcribe.error.windows.launch.finalization.failed = ขั้นตอนสุดท้ายของการเริ่มโปรเซสเนทีฟล้มเหลว: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = สภาพแวดล้อมของโปรแกรมช่วยแบบมีขีดจำกัดต้องมี { $code_systemroot } ที่ไม่ว่าง

journal.cli.transcribe.error.windows.output.limit.exceeded = ผลลัพธ์ { $stream } ของโปรแกรมช่วยแบบมีขีดจำกัดเกินจำนวนไบต์ที่กำหนด

journal.cli.transcribe.error.windows.output.read.failed = ตัวอ่านผลลัพธ์ { $stream } ของโปรแกรมช่วยแบบมีขีดจำกัดล้มเหลว

journal.cli.transcribe.error.windows.package.root.unavailable = หาพาธมาตรฐานของรากแพ็กเกจโปรแกรมช่วยแบบมีขีดจำกัดไม่ได้

journal.cli.transcribe.error.windows.path.environment.refused = สภาพแวดล้อมของโปรแกรมช่วยแบบมีขีดจำกัดต้องไม่มี { $code_path }

journal.cli.transcribe.error.windows.path.not.representable = กลไกเรียกคำสั่งแบบมีการจัดการของ Windows แทนพาธโปรแกรมช่วยแบบมีขีดจำกัดนี้ไม่ได้

journal.cli.transcribe.error.windows.process.observation.failed = ตรวจสถานะโปรเซสของโปรแกรมช่วยแบบมีขีดจำกัดไม่สำเร็จ

journal.cli.transcribe.error.windows.zero.limit = ขีดจำกัดไบต์ของ { $stream } สำหรับโปรแกรมช่วยแบบมีขีดจำกัดต้องไม่เป็นศูนย์

journal.cli.transcribe.error.windows.zero.timeout = เวลารอของโปรแกรมช่วยแบบมีขีดจำกัดต้องไม่เป็นศูนย์

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } อยู่นอกช่วงของวัน

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } ไม่ตรงกับ shape

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } มากเกินไป

journal.cli.transcribe.error.writer.cancelled = ยกเลิกการเผยแพร่ข้อความถอดเสียงก่อนผ่านเงื่อนไขเริ่มงาน

journal.cli.transcribe.error.writer.destination = ปลายทางมีอยู่แล้ว: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } ต้องเป็น { $code_float32_le }

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = ต้องระบุ duration และ noisy พร้อมกัน

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = จำนวนค่า { $code_durations_s } ไม่ตรงกับ shape

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } ต้องเป็นค่า { $code_f32 } ที่เป็นจำนวนจำกัด

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = encoder ต้องมีค่า

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } ต้องเป็นค่าบูลีน

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } ต้องเป็นจำนวนจำกัด

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } ต้องเป็นสตริง

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } ต้องเป็นอาร์เรย์

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } ต้องเป็นจำนวนเต็ม

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } ต้องเป็นจำนวนเต็มไม่มีเครื่องหมาย

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = ตัวเลขในส่วนหัวต้องเป็นจำนวนจำกัด

journal.cli.transcribe.error.writer.id.range = id ต้องอยู่ในช่วง { $code_1_i32_max }

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = ส่วนข้อมูล { $code_f32 } ไม่ถูกต้อง

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } และ { $code_npz_path } ต้องเป็นไฟล์ในไดเรกทอรีเดียวกันและมีชื่อก่อนนามสกุลตรงกัน

journal.cli.transcribe.error.writer.missing.required.field.key = ขาดช่องข้อมูลที่จำเป็น { $key }

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = ต้องระบุ { $code_noisy_s } เมื่อมี { $code_noisy_rms }

journal.cli.transcribe.error.writer.npz.cancelled = ยกเลิกแล้ว

journal.cli.transcribe.error.writer.npz.count = { $code_npz } มีจำนวนสมาชิกไม่ตรงกับที่คาดไว้

journal.cli.transcribe.error.writer.npz.members = สมาชิกใน { $code_npz } ไม่ตรงกับข้อกำหนดของไฟล์ประกอบข้อความถอดเสียง

journal.cli.transcribe.error.writer.npz.missing = ไม่พบสมาชิก { $name } ใน { $code_npz }

journal.cli.transcribe.error.writer.npz.parent = ปลายทาง npz ไม่มีไดเรกทอรีระดับบน

journal.cli.transcribe.error.writer.npz.readback = อ่านสมาชิก { $name } ใน { $code_npz } กลับมาแล้วไม่ตรงกับที่เขียน

journal.cli.transcribe.error.writer.output.path.has.no.parent = พาธผลลัพธ์ไม่มีไดเรกทอรีระดับบน

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = พาธผลลัพธ์ต้องไม่ว่าง

journal.cli.transcribe.error.writer.payload.finite = ข้อมูลเวกเตอร์มีค่าที่ไม่ใช่จำนวนจำกัดที่แถว { $row } คอลัมน์ { $column }

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } ต้องเป็น { $code_raw_f32le_row_major_v1 }

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = ขนาดข้อมูลไม่ตรงกับ { $code_byte_count }

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = ไม่พบสแนปช็อต jsonl ก่อนหน้า

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = ไม่พบสแนปช็อต npz ก่อนหน้า

journal.cli.transcribe.error.writer.prior.restore.refused = การกู้คืนข้อมูลก่อนหน้าถูกปฏิเสธ

journal.cli.transcribe.error.writer.private.stage.is.missing = ไม่พบพื้นที่เตรียมข้อมูลส่วนตัว

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = สำเนาข้อความถอดเสียงส่วนตัวไม่ตรงกับไฟล์ที่เตรียมไว้

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = ไม่พบ jsonl ของข้อความถอดเสียงส่วนตัว

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = ตัวเลขส่วนหัวหลังปัดเศษแสดงใน { $code_json } ไม่ได้

journal.cli.transcribe.error.writer.schema = ไม่รู้จักสคีมา: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } ต้องเป็นออบเจ็กต์

journal.cli.transcribe.error.writer.shape.byte.count.overflows = จำนวนไบต์ตาม shape เกินขีดจำกัด

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = shape ต้องเป็น { $code_row_count_256 }

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = จำนวนแถวของ shape มากเกินไป

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = ต้องระบุ { $code_speaker_evidence_multi_fraction } คู่กับ { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = ต้องระบุ { $code_speaker_evidence_version } คู่กับ { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker ต้องเป็นสตริง จำนวนเต็ม หรือ null หรือเว้นไว้ได้

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = ต้องระบุ { $code_speech_loud_windows } เมื่อ { $code_loud_windows } เป็นค่าบวก

journal.cli.transcribe.error.writer.stage.path.already.exists = พาธเตรียมข้อมูลมีอยู่แล้ว

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = พาธเตรียมข้อมูลเป็นซิมลิงก์

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = พาธเตรียมข้อมูลไม่ใช่ไดเรกทอรีส่วนตัว

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = ปฏิเสธการลบลิงก์ของ npz ที่ล้าสมัย

journal.cli.transcribe.error.writer.statement = ข้อความย่อย { $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = ข้อความย่อย { $index } มี id ซ้ำกับ { $id }

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = ID ของข้อความย่อยไม่ใช่ ID ของข้อความย่อยในการถอดเสียง

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = ID ของข้อความย่อยอยู่นอกช่วง { $code_i32 }

journal.cli.transcribe.error.writer.statement.id.missing = ข้อความย่อย { $index } ไม่มี id

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = จำนวนค่า { $code_statement_ids } ไม่ตรงกับ shape

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = ID ของข้อความย่อยต้องไม่ซ้ำกัน

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = ข้อความย่อยจบก่อนถึงความยาวหลังตัดช่องว่าง

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = ข้อความย่อยไม่ใช่ { $code_utf_8 } ที่ถูกต้อง

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = text ต้องเป็นสตริงที่ไม่ว่าง

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } ต้องไม่ติดลบ

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = หากระบุ { $code_turn_boundary_suspect } ค่าต้องเป็น true

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = ต้องการเวอร์ชัน { $expected } แต่ได้ { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = ขาด { $field }

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } ต้องเป็นจำนวนจำกัด

journal.cli.transcribe.error.writer.turn.invalid = { $code_speaker_turn_evidence } ไม่ถูกต้อง: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = ช่วง { $index } มี { $code_end_s } { $end_s } เกิน { $code_audio_duration_s } { $audio_duration_s }

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = ช่วง { $index } มีคีย์ที่ไม่ควรมี

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = ช่วง { $index } ซ้ำกันทุกค่า

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = ช่วง { $index } กลับด้าน: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = ช่วง { $index } ต้องเป็นออบเจ็กต์

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = { $code_start_s } ของช่วง { $index } ต้องไม่ติดลบ

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = ranges ต้องเป็นอาร์เรย์

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = ต้องเรียงลำดับช่วง: ช่วง { $index } อยู่ผิดลำดับ

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = หลักฐานช่วงการพูดมีคีย์ที่ไม่ควรมี

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = หลักฐานช่วงการพูดต้องเป็นออบเจ็กต์

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = version ต้องเป็นสตริง

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = ข้อมูลเสริมของไดเรกทอรีกลางที่ { $extra_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = ส่วนหัวของไดเรกทอรีกลางที่ { $central_header_start }: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = ชื่อในไดเรกทอรีกลางที่ { $name_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = รายการในไดเรกทอรีกลางยื่นเกินไฟล์เก็บถาวร

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = ลายเซ็นไดเรกทอรีกลางที่ { $central_header_start }

journal.cli.transcribe.error.writer.zip.cp437.scalar = ค่าสเกลาร์ { $code_cp437 }

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = ชื่อที่มีแฟล็กกำกับไม่ได้เข้ารหัสเป็น { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = ส่วนหัวเฉพาะไฟล์ที่ { $header_start }: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = ลายเซ็นส่วนหัวเฉพาะไฟล์ที่ { $header_start }

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = ชุดรายการดิบและชุดที่แสดงจากไดเรกทอรีกลางไม่ตรงกัน

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = สมาชิกดิบในไดเรกทอรีกลางหายไปจากดัชนี ZIP

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = ตำแหน่งในไดเรกทอรีกลางที่แสดงซ้ำกัน

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = ค่า crc ของข้อมูลเสริมพาธ Unicode ไม่ตรงกัน

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = ข้อมูลเสริมพาธ Unicode ไม่ใช่ { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = ข้อมูลเสริมพาธ Unicode เล็กเกินไป

journal.cli.transcribe.error.writer.zip.unproved = ยืนยันชื่อสมาชิก zip ลำดับ { $index } ไม่ได้: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = อ่านไฟล์เก็บถาวร zip ไม่ได้: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = ชื่อสมาชิก zip ซ้ำกัน: { $name }

journal.cli.transcribe.feed.failure = เพิ่มข้อมูลจาก { $path } เข้ากลุ่มผู้พูดที่อาจตรงกันไม่สำเร็จ: { $detail }

journal.cli.transcribe.feed.parse = แยกวิเคราะห์ข้อความถอดเสียงไม่สำเร็จ: { $detail }

journal.cli.transcribe.feed.pool.lock = ล็อกกลุ่มผู้พูดที่อาจตรงกันไม่สำเร็จ: { $detail }

journal.cli.transcribe.feed.pool.read = อ่านกลุ่มผู้พูดที่อาจตรงกันไม่สำเร็จ: { $detail }

journal.cli.transcribe.feed.pool.width = จำนวนมิติของจุดศูนย์กลางในกลุ่มผู้พูดที่อาจตรงกันไม่ตรงกัน

journal.cli.transcribe.feed.pool.write = เขียนกลุ่มผู้พูดที่อาจตรงกันไม่สำเร็จ: { $detail }

journal.cli.transcribe.feed.read = อ่านข้อความถอดเสียงไม่สำเร็จ: { $detail }

journal.cli.transcribe.feed.unreadable = อ่านข้อความถอดเสียงที่เสร็จแล้วหรือเวกเตอร์ฝังตัวของเสียงไม่ได้

journal.cli.transcribe.file.failed = { $file }: ถอดเสียงไม่สำเร็จ ({ $reason }); รายละเอียด: { $output }

journal.cli.transcribe.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }ถอดเสียงจากไฟล์ด้วย { $stt } ที่สับเปลี่ยนได้และการวิเคราะห์ผู้พูดแบบเนทีฟ{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }  { $input }            พาธไฟล์เสียงในไดเรกทอรีของช่วงใน journal เช่น{ $line_break }                        { $sample }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }แสดงวิธีใช้และออก{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }ถอดเสียงแบบชุดจากทุกช่วงเสียงที่ยังไม่ได้ประมวลผล{ $line_break }                        ใน journal{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }ประมวลผลไฟล์ซ้ำและเขียนทับผลลัพธ์เดิม{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        แบ็กเอนด์ { $stt } ที่จะใช้ (แทนการตั้งค่าและ{ $line_break }                        ค่าเริ่มต้นที่เลือกตามทรัพยากรโดยอัตโนมัติ){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }เปิดบันทึกการดีบัก

journal.cli.transcribe.installation.capability.mismatch = สิทธิ์ของรุ่นการติดตั้งไม่ตรงกับการติดตั้งปัจจุบัน

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: ไม่รองรับแพลตฟอร์มนี้

journal.cli.transcribe.installation.grant.kind = ประเภทสิทธิ์ของรุ่นการติดตั้งไม่ตรงกับที่คาดไว้

journal.cli.transcribe.installation.grant.required = ไม่พบสิทธิ์ของรุ่นการติดตั้งที่ผ่านการยืนยันตัวตน หรือพบซ้ำ

journal.cli.transcribe.installation.helper.parent = { $helper }: ไฟล์เรียกทำงานปัจจุบันไม่มีไดเรกทอรีระดับบน

journal.cli.transcribe.installation.id.encoding = ID รุ่นการติดตั้งไม่ได้เข้ารหัสเป็น { $unicode }

journal.cli.transcribe.installation.lock.kind = ล็อกของรุ่นการติดตั้งไม่ใช่ไฟล์ปกติ

journal.cli.transcribe.installation.metadata.malformed = เมทาดาทาของรุ่นการติดตั้งมีรูปแบบไม่ถูกต้อง

journal.cli.transcribe.installation.metadata.partial = เมทาดาทาของรุ่นการติดตั้งไม่ครบ

journal.cli.transcribe.installation.metadata.required = ไม่พบเมทาดาทาของรุ่นการติดตั้ง

journal.cli.transcribe.installation.metadata.unverified = เมทาดาทาของรุ่นการติดตั้งไม่มีสิทธิ์เริ่มโปรเซสที่ผ่านการยืนยันตัวตน

journal.cli.transcribe.installation.obsolete = ตัวระบุข้อมูลรุ่นการติดตั้ง { $windows } เลิกใช้แล้ว

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = ที่มาของการเริ่มงานของรุ่นการติดตั้งไม่ตรงกับรากนี้

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = โทเค็นรุ่นการติดตั้งไม่ได้เข้ารหัสเป็น { $unicode }

journal.cli.transcribe.owner.running = journal ของคุณกำลังทำงานและถอดเสียงจากไฟล์ที่บันทึกไว้เอง ให้นำไฟล์เข้าด้วย "{ $import }"

journal.cli.transcribe.owner.stopped = journal ของคุณไม่ได้ทำงาน เริ่มด้วย "{ $up }" แล้วนำไฟล์ที่บันทึกไว้เข้าด้วย "{ $import }" journal ของคุณจะถอดเสียงให้

journal.cli.transcribe.selection.conflict = เลือกใช้อย่างใดอย่างหนึ่งระหว่าง { $all_flag } กับ { $input }

journal.cli.transcribe.selection.missing = ระบุ { $input } หรือ { $all_flag }

journal.cli.transcribe.sound.all.windows.failed = ติดป้ายเสียงไม่สำเร็จในทุกช่วง: { $detail }

journal.cli.transcribe.sound.engine.absent = ยังไม่ได้ติดตั้งเอนจิน ced

journal.cli.transcribe.sound.failed = ติดป้ายเสียงไม่สำเร็จ: { $error }

journal.cli.transcribe.sound.helper.executable = เรียกใช้ไบนารีของโปรแกรมช่วย ced ไม่ได้: { $path }

journal.cli.transcribe.sound.helper.io = I/O ของโปรแกรมช่วย ced ล้มเหลว: { $detail }

journal.cli.transcribe.sound.helper.large = การตอบกลับจาก ced เกิน 64 MiB

journal.cli.transcribe.sound.helper.missing = ไม่พบไบนารีของโปรแกรมช่วย ced: { $path }

journal.cli.transcribe.sound.helper.parent = ไฟล์ที่เรียกใช้อยู่ไม่มีไดเรกทอรีแม่

journal.cli.transcribe.sound.helper.response = การตอบกลับจากโปรแกรมช่วย ced ไม่ใช่ JSON ที่ถูกต้อง: { $detail }

journal.cli.transcribe.sound.helper.spawn = เริ่มโปรแกรมช่วย ced ไม่ได้: { $detail }

journal.cli.transcribe.sound.helper.unresolved = ระบุโปรแกรมช่วย ced ไม่ได้: { $detail }

journal.cli.transcribe.sound.helper.windows = CED ต้องใช้ตัวเรียกของโฮสต์ Windows

journal.cli.transcribe.sound.package.platform = CED ไม่รองรับแพลตฟอร์ม { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = การตรวจสอบแพ็กเกจ CED สำหรับ Windows ต้องใช้รันไทม์ Windows

journal.cli.transcribe.sound.prepare = ติดป้ายเสียงไม่ได้เพราะเตรียมเสียงไม่สำเร็จ: { $error }

journal.cli.transcribe.sound.probe.helper.unexpected = โปรแกรมช่วยตรวจ ced ส่งการตอบกลับที่ไม่คาดไว้: { $response }

journal.cli.transcribe.sound.probe.unexpected = การตรวจ ced ได้การตอบกลับที่ไม่คาดไว้: { $response }

journal.cli.transcribe.sound.schema = การตอบกลับจากการติดป้ายเสียงใช้สคีมาที่ไม่คาดไว้

journal.cli.transcribe.sound.unsupported = ปิดตัวติดป้ายเสียง: ไม่รองรับไฟล์ ced บน { $os }/{ $arch }

journal.cli.transcribe.sound.window.count = การติดป้ายเสียงให้จำนวนช่วงที่ไม่คาดไว้

journal.cli.transcribe.sound.window.ok = การติดป้ายเสียงให้ช่วงที่ขาดช่อง { $field }

journal.cli.transcribe.sound.windows.launch = เริ่มโปรแกรมช่วย CED ไม่สำเร็จ: { $error }

journal.cli.transcribe.sound.windows.library = ไลบรารีในคำขอ CED ไม่ตรงกับแพ็กเกจที่ลงลายเซ็นไว้

journal.cli.transcribe.sound.windows.package.bin = ไฟล์ที่กำลังรันไม่ได้อยู่ในไดเรกทอรี bin ของแพ็กเกจ

journal.cli.transcribe.sound.windows.package.member = ชุดไฟล์แอป CED ที่ลงลายเซ็นไว้ปฏิเสธ { $member }: { $error }

journal.cli.transcribe.sound.windows.package.parent = ไฟล์ที่กำลังรันไม่มีไดเรกทอรีที่เก็บไฟล์

journal.cli.transcribe.sound.windows.package.root = หาไดเรกทอรีรากของแพ็กเกจจากไดเรกทอรี bin ไม่ได้

journal.cli.transcribe.sound.windows.probe = โปรแกรมช่วย CED ตอบผลการตรวจด้วยข้อมูลที่ไม่ถูกต้อง

journal.cli.transcribe.sound.windows.root = ยังไม่ได้กำหนด { $variable }

journal.cli.transcribe.sound.windows.signed = CED บน Windows ต้องใช้โปรแกรมช่วยจากแพ็กเกจที่ลงลายเซ็นไว้และคำสั่งที่แพ็กเกจระบุ

journal.cli.transcribe.stage.confidential.cap = เสียงยาว { $seconds } วินาที และต้องส่ง { $bytes } ไบต์ แต่ STT แบบเป็นความลับรับได้สูงสุด { $limit } ไบต์

journal.cli.transcribe.stage.confidential.verification.clear = ล้างผลการตรวจยืนยันการถอดเสียงแบบเป็นความลับสำหรับ { $path } ไม่ได้: { $error }

journal.cli.transcribe.stage.confidential.verification.record = บันทึกผลการตรวจยืนยันการถอดเสียงแบบเป็นความลับสำหรับ { $path } ไม่ได้: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = การไล่ประมวลผลเพื่อรู้จำเสียงไม่มีพื้นที่พักผลร่าง

journal.cli.transcribe.stage.embedded.range.missing = ไม่พบช่วงการพูดที่รวมแล้ว

journal.cli.transcribe.stage.embedded.scratch = สร้างพื้นที่ชั่วคราวสำหรับการประมวลผลแบบฝังไม่ได้: { $error }

journal.cli.transcribe.stage.output.parent = พาธข้อความถอดเสียงไม่มีไดเรกทอรีระดับบน

journal.cli.transcribe.stage.owner.deleted.unrecorded = ลบไฟล์ต้นฉบับของโหมดกรองเฉพาะเสียงแล้ว แต่ไม่ได้บันทึกเหตุการณ์ลบ

journal.cli.transcribe.stage.owner.helper.outdated = โปรแกรมช่วยวิเคราะห์ผู้พูดเป็นรุ่นก่อนรองรับช่วงเสียงซ้อนหรือช่วงการพูด

journal.cli.transcribe.stage.owner.not.deleted = ยังไม่ได้ลบไฟล์ต้นฉบับของโหมดกรองเฉพาะเสียงครั้งนี้: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = บันทึกเสียงใน "ผู้พูด" หรือปิด { $setting }

journal.cli.transcribe.stage.owner.save.to.finish = บันทึกเสียงใน "ผู้พูด" เพื่อประมวลผลไฟล์ที่กรองเสียงนี้ให้เสร็จ

journal.cli.transcribe.summary = ประมวลผล { $processed } รายการ ข้าม { $skipped } รายการ (ถอดเสียงแล้ว)

journal.cli.transcribe.summary.deferred = ประมวลผล { $processed } รายการ ข้าม { $skipped } รายการ (ถอดเสียงแล้ว) เลื่อน { $deferred } รายการ (ผู้ให้บริการยังไม่พร้อม จะลองอีกครั้ง)

journal.cli.transcribe.summary.deferred.failed = ประมวลผล { $processed } รายการ ข้าม { $skipped } รายการ (ถอดเสียงแล้ว) เลื่อน { $deferred } รายการ (ผู้ให้บริการยังไม่พร้อม จะลองอีกครั้ง) ไม่สำเร็จ { $failed } รายการ

journal.cli.transcribe.summary.failed = ประมวลผล { $processed } รายการ ข้าม { $skipped } รายการ (ถอดเสียงแล้ว) ไม่สำเร็จ { $failed } รายการ

journal.cli.transcribe.usage.error = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: ข้อผิดพลาด: { $message }

journal.cli.client.error.port.closed = ปิดการเข้าถึงภายในเครื่องผ่านพอร์ตนี้อยู่ ใช้บัญชีที่เรียกใช้ journal ของคุณ ตรวจสอบว่าเลือก journal ถูกต้องแล้วลองอีกครั้งโดยไม่ตั้งค่า { $variable }

journal.cli.backup.restore.begun.backup.not.found = กู้คืนไม่สำเร็จ: การกู้คืนครั้งก่อนหยุดกลางคัน และไม่พบข้อมูลสำรองที่กำลังคัดลอกอยู่ที่พื้นที่จัดเก็บที่คุณป้อน หากคุณป้อนรายละเอียดพื้นที่จัดเก็บไว้ในครั้งแรก ให้ป้อนค่าเดิม หากไม่ได้ป้อน ให้รัน `solstone journal recovery retry` หรือเริ่ม journal ใหม่แล้วเลือกกู้คืนระหว่างตั้งค่า

journal.cli.backup.skipped.turning.off = กำลังปิดและลบข้อมูลสำรอง จึงไม่ได้รันรายการนี้

journal.cli.backup.destination.refused.setup.cut.short = การตั้งค่าก่อนหน้านี้ถูกขัดจังหวะและทำต่อให้เสร็จไม่ได้ ใช้โฟลเดอร์ว่างในบักเก็ตของคุณ ยังไม่ได้บันทึกสิ่งใด

journal.cli.backup.enable.refused.auth.failed = ปลายทางปฏิเสธข้อมูลยืนยันตัวตน ยังไม่ได้เปิดใช้งานสิ่งใด

journal.cli.backup.enable.refused.bucket.not.found = ข้อมูลยืนยันตัวตนนี้เปิดบักเก็ตชื่อนั้นไม่ได้ ตรวจสอบชื่อบักเก็ตในที่เก็บ ยังไม่ได้เปิดใช้งานสิ่งใด

journal.cli.backup.enable.refused.locked = ข้อมูลสำรองที่นั่นกำลังถูกใช้งานอยู่ ลองอีกครั้งในอีกสักครู่ ยังไม่ได้เปิดใช้งานสิ่งใด

journal.cli.backup.enable.refused.other = เปิดปลายทางไม่ได้ ตรวจสอบที่เก็บและข้อมูลยืนยันตัวตน แล้วลองอีกครั้ง ยังไม่ได้เปิดใช้งานสิ่งใด

journal.cli.backup.enable.refused.repository.key.refused = มีข้อมูลสำรองอยู่ที่นั่นแล้วซึ่งคีย์กู้คืนของคุณเปิดไม่ได้ เลือกปลายทางอื่น ยังไม่ได้เปิดใช้งานสิ่งใด

journal.cli.backup.enable.refused.setup.cut.short = การตั้งค่าก่อนหน้านี้ถูกขัดจังหวะและทำต่อให้เสร็จไม่ได้ ใช้โฟลเดอร์ว่างในบักเก็ตของคุณ ยังไม่ได้เปิดใช้งานสิ่งใด

journal.cli.backup.enable.refused.timeout = ปลายทางไม่ตอบกลับทันเวลา ตรวจสอบที่เก็บและข้อมูลยืนยันตัวตน แล้วลองอีกครั้ง ยังไม่ได้เปิดใช้งานสิ่งใด

journal.cli.backup.existing.enable = การสำรองข้อมูลยังปิดอยู่ หากต้องการใช้ข้อมูลสำรองนั้น ให้รัน { $command_enable } { $use_existing_backup_flag }

journal.cli.backup.existing.lead = journal ของคุณมีข้อมูลสำรองอยู่ที่นั่นแล้ว หากเลือกใช้ สำเนาใหม่จะเพิ่มรวมเข้าไปในชุดเดิม หาก journal ของคุณบนคอมพิวเตอร์อีกเครื่องสำรองข้อมูลไปที่นั่นด้วย ทั้งสองเครื่องจะใช้ข้อมูลสำรองร่วมกัน การปิดและลบข้อมูลสำรองจากเครื่องใดเครื่องหนึ่งจะลบให้ทั้งสองเครื่อง

journal.cli.backup.existing.switch = ยังไม่ได้บันทึกสิ่งใด หากต้องการใช้ข้อมูลสำรองนั้น ให้รันอีกครั้งพร้อม { $confirm_new_repository_flag } { $use_existing_backup_flag }

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
   *[other] อ่านไฟล์ { $count } ไฟล์จากข้อมูลสำรองไม่ได้
}

journal.cli.backup.offload.restore.step.unreadable = รันคำสั่งกู้คืนเดิมอีกครั้ง หากยังไม่กลับมาครบ ให้ขอความช่วยเหลือ และคงข้อมูลสำรองไว้ตามเดิมจนกว่าจะครบ อย่าปิดการสำรองข้อมูลหรือเปลี่ยนปลายทาง เพราะข้อมูลสำรองอาจเป็นสำเนาเดียวของส่วนที่ยังไม่กลับมา

journal.cli.backup.paused = พักการสำรองข้อมูลไว้ จึงไม่ได้ทำงานใด รัน `{ $resume }` เพื่อเริ่มอีกครั้ง

journal.cli.backup.prune.busy = มีงานอื่นกำลังตรวจสอบหรือล้างข้อมูลสำรองอยู่ งานนี้จึงไม่ได้ทำงาน ลองอีกครั้งภายหลัง

journal.cli.backup.prune.damaged = การสุ่มตรวจพบความเสียหายในข้อมูลสำรอง จึงพักการล้างข้อมูลสำรองไว้ ขอความช่วยเหลือสำหรับปัญหานี้ และคงข้อมูลสำรองไว้ตามเดิมจนกว่าจะได้ความช่วยเหลือ อย่าปิดการสำรองข้อมูลหรือเปลี่ยนปลายทาง

journal.cli.backup.run.failure.not.turned.on.in.portal = สำรองข้อมูลไม่สำเร็จ: ยังไม่ได้เปิดใช้ข้อมูลสำรองที่เข้ารหัสในหน้าบริการ

journal.cli.backup.run.taken.over = สำรองข้อมูลไม่สำเร็จ: journal ของคุณอีกชุดรับหน้าที่ดูแลข้อมูลสำรองที่เข้ารหัสแล้ว ที่นี่จึงปิดอยู่

journal.cli.backup.step.check.storage = หากพื้นที่จัดเก็บหรือข้อมูลยืนยันตัวตนเปลี่ยนไป ให้เลือก "เปลี่ยนปลายทาง" ใน journal หากเป็นเรื่องอื่น ให้ขอความช่วยเหลือ

journal.cli.backup.step.find.storage = ตรวจสอบว่าบักเก็ตและโฟลเดอร์ยังอยู่หรือไม่ หากย้ายไปแล้ว ให้เลือก "เปลี่ยนปลายทาง" ใน journal หากหายไปแล้ว ให้ขอความช่วยเหลือก่อนตั้งค่าใหม่

journal.cli.backup.step.if.this.stays = หากยังเป็นอยู่ ให้ขอความช่วยเหลือ

journal.cli.backup.step.link.again = หากนี่เป็นสำเนาเก่าของ journal ของคุณ ให้หยุดการทำงานของสำเนานั้นและอย่าเชื่อมโยง หากไม่ใช่ ให้เปิดหน้าสำรองข้อมูลใน journal แล้วเลือก "ตั้งค่าการสำรองข้อมูล" เพื่อเชื่อมโยงอีกครั้ง หาก sol pbc ไม่ได้เก็บข้อมูลสำรองเก่าไว้แล้ว จะเริ่มชุดใหม่ หากการเชื่อมโยงถูกปฏิเสธอีก ให้ขอความช่วยเหลือ

journal.cli.backup.step.support = ขอความช่วยเหลือ: { $support_link }

journal.cli.backup.step.try.by.hand = รัน `{ $command_run }` เพื่อลองอีกครั้ง หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.cli.backup.step.turn.on.in.portal.then.try = เปิดใช้ที่นั่น แล้วเลือก "สำรองข้อมูลตอนนี้" ใน journal หลังจากการสำรองข้อมูลที่เข้ารหัสหยุดลง 30 วัน sol pbc จะลบข้อมูลสำรองที่เก็บไว้

journal.cli.backup.teardown.question.command = หากต้องการปิดข้อมูลสำรองและลบทั้งหมดนี้ด้วย ให้รัน: { $command }

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] งานนำเข้าคลังไฟล์เสียงใหม่: { $run_id }
    [resume] งานนำเข้าคลังไฟล์เสียงที่ทำต่อจากเดิม: { $run_id }
   *[unchanged] งานนำเข้าคลังไฟล์เสียง ไม่เหลือรายการให้บันทึก: { $run_id }
}

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] ใช้ไฟล์นี้ไม่ได้
    [unreadable] อ่านไฟล์ไม่ได้
    [unsupported] เสียหายหรือไม่ใช่ชนิดไฟล์ที่การนำเข้านี้รองรับ
    [changed] ไฟล์เปลี่ยนไปหลังจากอ่านครั้งแรก
    [bad_duration] ไฟล์ที่บันทึกไว้ว่างเปล่า
    [unsettled_time] ไม่ทราบเวลาเริ่มต้น
    [nonexistent_local_time] เวลาเริ่มต้นหายไปเพราะการปรับนาฬิกา
    [conflicting_evidence] เวลาเริ่มต้นไม่ตรงกัน
    [interval_conflict] ทับซ้อนกับไฟล์ที่บันทึกไว้อื่น
    [held_by_existing_run] อยู่ในงานนำเข้าอื่นแล้ว
    [duplicate_member] มีไฟล์ที่บันทึกไว้นี้ซ้ำในงานนำเข้านี้แล้ว
    [published_tile] มีข้อมูลบันทึกไว้สำหรับเวลานั้นแล้ว
   *[other] สาเหตุอื่น
}

journal.cli.importer.audio.archive.members.included = รวมอยู่ด้วย

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes } ไบต์ { $duration } ms): { $state }

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] รายการล็อกถาวรต้องเป็นไฟล์ปกติ แต่เป็นไดเรกทอรี: { $path }
    [symlink] รายการล็อกถาวรต้องเป็นไฟล์ปกติ แต่เป็นลิงก์สัญลักษณ์: { $path }
    [fifo] รายการล็อกถาวรต้องเป็นไฟล์ปกติ แต่เป็นไปป์แบบมีชื่อ: { $path }
    [socket] รายการล็อกถาวรต้องเป็นไฟล์ปกติ แต่เป็นซ็อกเก็ต: { $path }
    [reparse_point] รายการล็อกถาวรต้องเป็นไฟล์ปกติ แต่เป็น reparse point: { $path }
   *[other] รายการล็อกถาวรไม่ใช่ไฟล์ปกติ: { $path }
}

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] รายการแม่ของล็อกถาวรต้องเป็นไดเรกทอรี แต่เป็นไฟล์ปกติ: { $path }
    [symlink] รายการแม่ของล็อกถาวรต้องเป็นไดเรกทอรี แต่เป็นลิงก์สัญลักษณ์: { $path }
    [fifo] รายการแม่ของล็อกถาวรต้องเป็นไดเรกทอรี แต่เป็นไปป์แบบมีชื่อ: { $path }
    [socket] รายการแม่ของล็อกถาวรต้องเป็นไดเรกทอรี แต่เป็นซ็อกเก็ต: { $path }
    [reparse_point] รายการแม่ของล็อกถาวรต้องเป็นไดเรกทอรี แต่เป็น reparse point: { $path }
   *[other] รายการแม่ของล็อกถาวรไม่ใช่ไดเรกทอรี: { $path }
}

journal.cli.transcribe.sound.helper.exit.code = โปรแกรมช่วยทำงาน ced ออกจากโปรแกรมด้วยรหัส { $code }: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = โปรแกรมช่วยทำงาน ced ถูกหยุดก่อนทำงานเสร็จ: { $stderr }

journal.cli.transcribe.sound.helper.timeout.seconds = โปรแกรมช่วยทำงาน ced ไม่ออกจากโปรแกรมภายใน { $seconds } วินาที

journal.cli.transcribe.sound.probe.helper.exit.code = โปรแกรมช่วยตรวจสอบ ced ออกจากโปรแกรมด้วยรหัส { $code }: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = โปรแกรมช่วยตรวจสอบ ced ถูกหยุดก่อนทำงานเสร็จ: { $stderr }

journal.cli.backup.destination.refused.access = พื้นที่จัดเก็บปฏิเสธการเข้าถึง ตรวจสอบชื่อบักเก็ต และตรวจสอบว่าข้อมูลยืนยันตัวตนนี้ใช้อ่าน เขียน และลบที่นั่นได้ ไม่มีการบันทึกข้อมูล

journal.cli.backup.destination.refused.backup.key.refused = พื้นที่จัดเก็บยอมรับข้อมูลยืนยันตัวตนนี้ แต่คีย์ของ journal เองเปิดข้อมูลสำรองที่นั่นไม่ได้ จึงไม่ได้บันทึกข้อมูล ให้ขอความช่วยเหลือสำหรับปัญหานี้

journal.cli.backup.enable.refused.access = พื้นที่จัดเก็บปฏิเสธการเข้าถึง ตรวจสอบชื่อบักเก็ต และตรวจสอบว่าข้อมูลยืนยันตัวตนนี้ใช้อ่าน เขียน และลบที่นั่นได้ ไม่มีการเปิดใช้งานใด ๆ

journal.cli.backup.offload.restore.reason.auth.failed = คีย์ที่ journal ของคุณใช้เปิดข้อมูลสำรองไม่ได้

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = ยังไม่ได้เปิดใช้ข้อมูลสำรองที่เข้ารหัสในหน้าบริการ การกู้คืนจึงหยุดลง

journal.cli.backup.prune.failure.not.turned.on.in.portal = ตัดส่วนเกินของข้อมูลสำรองออกไม่สำเร็จ: ยังไม่ได้เปิดใช้ข้อมูลสำรองที่เข้ารหัสในหน้าบริการ

journal.cli.backup.restore.failure.access = กู้คืนไม่สำเร็จ: ปลายทางปฏิเสธการเข้าถึงเมื่อใช้ข้อมูลยืนยันตัวตนนี้; { $counters }

journal.cli.backup.restore.failure.auth.failed = กู้คืนไม่สำเร็จ: คีย์กู้คืนที่ป้อนเปิดข้อมูลสำรองนี้ไม่ได้; { $counters }

journal.cli.backup.restore.failure.bucket.not.found = กู้คืนไม่สำเร็จ: ข้อมูลยืนยันตัวตนนี้เปิดบักเก็ตที่ระบุในคลังข้อมูลสำรองไม่ได้; { $counters }

journal.cli.backup.restore.failure.credentials.refused = กู้คืนไม่สำเร็จ: ปลายทางปฏิเสธข้อมูลยืนยันตัวตน; { $counters }

journal.cli.backup.restore.failure.locked = กู้คืนไม่สำเร็จ: ข้อมูลสำรองที่ปลายทางกำลังทำงานอยู่; { $counters }

journal.cli.backup.restore.failure.repo.missing = กู้คืนไม่สำเร็จ: ไม่มีข้อมูลสำรองที่ปลายทาง; { $counters }

journal.cli.backup.restore.failure.timeout = กู้คืนไม่สำเร็จ: ใช้เวลานานเกินไปจึงหยุด; { $counters }

journal.cli.backup.rotation.failure.backup.setup.changed = การตั้งค่าข้อมูลสำรองเปลี่ยนไปก่อนการเปลี่ยนเป็นคีย์กู้คืนใหม่จะเสร็จ การเปลี่ยนคีย์อีกครั้งจึงทำให้เสร็จไม่ได้ รัน `{ $command_show }` แล้วบันทึกคีย์ใหม่ โดยเก็บคีย์เก่าไว้ด้วย จากนั้นขอความช่วยเหลือ

journal.cli.backup.rotation.failure.credentials.refused = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: ปลายทางปฏิเสธข้อมูลยืนยันตัวตน

journal.cli.backup.rotation.failure.journal.busy = มีการเปลี่ยนแปลงอื่นใน journal ของคุณกำลังทำงานอยู่ ลองอีกครั้งในอีกสักครู่

journal.cli.backup.rotation.failure.not.turned.on.in.portal = เปลี่ยนคีย์กู้คืนไม่สำเร็จ: ยังไม่ได้เปิดใช้ข้อมูลสำรองที่เข้ารหัสในหน้าบริการ

journal.cli.backup.rotation.failure.pds.recovery.bound = เปลี่ยนคีย์กู้คืนไม่ได้ เพราะเซิร์ฟเวอร์ข้อมูลส่วนตัวของ journal ของคุณต้องใช้คีย์นี้

journal.cli.backup.rotation.failure.recovery.key.refused = คีย์กู้คืนที่ journal ของคุณมีอยู่เปิดข้อมูลสำรองนี้ไม่ได้ จึงเปลี่ยนคีย์ที่นี่ไม่ได้ ให้ขอความช่วยเหลือสำหรับปัญหานี้

journal.cli.backup.rotation.keys.changing = เปลี่ยนเป็นคีย์กู้คืนใหม่ไม่เสร็จ รัน `{ $command_show }` แล้วบันทึกคีย์ใหม่ โดยเก็บคีย์เก่าไว้ด้วย เปลี่ยนคีย์อีกครั้งเพื่อทำขั้นตอนให้เสร็จด้วยคีย์ใหม่เดิม หากยังไม่ได้ผล ให้ขอความช่วยเหลือ

journal.cli.backup.rotation.keys.replaced = รัน `{ $command_show }` แล้วบันทึกคีย์ที่แสดง คีย์นั้นเป็นคีย์ที่เปิดข้อมูลสำรองของคุณได้ในตอนนี้

journal.cli.backup.rotation.keys.unchanged = ยังไม่ได้เปลี่ยนคีย์กู้คืนของคุณ เก็บคีย์ที่คุณบันทึกไว้ตามเดิม

journal.cli.backup.teardown.already.off = การสำรองข้อมูลปิดอยู่แล้ว จึงไม่มีอะไรให้ปิด

journal.cli.client.erase.backups.unavailable.here = ข้อผิดพลาด: journal ของคุณนำรายการออกจากข้อมูลสำรองไม่ได้ ให้ส่ง { $skip_backups } เพื่อลบถาวรจาก journal ของคุณเท่านั้น

journal.cli.importer.instagram.archived = โพสต์บน Instagram ที่เก็บถาวร
journal.cli.importer.instagram.chats = แชต Instagram ที่เว้นไว้: { $value }
journal.cli.importer.instagram.comment = ความคิดเห็นบน Instagram
journal.cli.importer.instagram.left = ไฟล์อื่นในไฟล์ส่งออกนี้ที่ไม่ได้เปิด: { $value }
journal.cli.importer.instagram.mediaonly = เลือก ZIP ที่มีกิจกรรม Instagram ของคุณในรูปแบบ JSON
journal.cli.importer.instagram.newchats = แชต Instagram ที่มีข้อความให้เพิ่ม: { $value }
journal.cli.importer.instagram.nothing = ไม่พบโพสต์ สตอรี่ คลิป Reels ความคิดเห็น หรือแชตของ Instagram เลือก ZIP ที่มีกิจกรรม Instagram ของคุณในรูปแบบ JSON
journal.cli.importer.instagram.omitted = ส่วนของข้อความที่เว้นไว้ เช่น การแสดงความรู้สึกหรือสติกเกอร์: { $value }
journal.cli.importer.instagram.picturechoice = รูปภาพในโพสต์และสตอรี่ของคุณ
journal.cli.importer.instagram.picturesinchats = นำเข้าสำเนาขนาดเล็กจากโพสต์ สตอรี่ และแชตที่คุณนำเข้า
journal.cli.importer.instagram.picturesonposts = นำเข้าสำเนาขนาดเล็กจากโพสต์และสตอรี่
journal.cli.importer.instagram.post = โพสต์บน Instagram
journal.cli.importer.instagram.reach = นำเข้าแชต Instagram ย้อนหลังไปถึงเมื่อใด
journal.cli.importer.instagram.reaction = การกดถูกใจบน Instagram
journal.cli.importer.instagram.reel = คลิป Reels บน Instagram
journal.cli.importer.instagram.several = ZIP นี้มีไฟล์ส่งออกของ Instagram มากกว่าหนึ่งชุด เลือกทีละชุด
journal.cli.importer.instagram.small = รวมการกดถูกใจ
journal.cli.importer.instagram.smallfound = การกดถูกใจที่เว้นไว้: { $value }
journal.cli.importer.instagram.story = สตอรี่บน Instagram
journal.cli.importer.instagram.videos = วิดีโอและเสียงที่เว้นไว้จากโพสต์ สตอรี่ และคลิป Reels: { $value }
journal.cli.importer.telegram.actions = การแจ้งเตือนจาก Telegram ที่เว้นไว้ เช่น มีคนเข้าร่วมกลุ่ม: { $value }
journal.cli.importer.telegram.edits = เมื่อข้อความเดียวกันมีถ้อยคำต่างกัน journal ของคุณจะเก็บไว้ทั้งสองเวอร์ชัน
journal.cli.importer.telegram.extra = รายละเอียดอื่นที่ journal ของคุณไม่รู้จัก: { $value }
journal.cli.importer.telegram.format = ใน Telegram Desktop ให้ส่งออกแชตเป็น JSON เลือก result.json หรือบีบอัดโฟลเดอร์ไฟล์ส่งออกเป็น ZIP แล้วเลือก ZIP นั้นหากต้องการรวมรูปภาพ
journal.cli.importer.telegram.limits = Telegram จะเว้นแชตลับไว้ บางกลุ่มและแชนเนลอาจแสดงเฉพาะข้อความของคุณ
journal.cli.importer.telegram.local = ข้อความที่ไม่มีเขตเวลา ซึ่งใช้วันที่ตามเขตเวลาของ journal: { $value }
journal.cli.importer.telegram.loose = หากต้องการรวมรูปภาพ ให้บีบอัดโฟลเดอร์ที่มี result.json เป็น ZIP แล้วเลือก ZIP นั้น
journal.cli.importer.telegram.media = วิดีโอ ข้อความเสียง สติกเกอร์ และไฟล์อื่นที่เว้นไว้: { $value }
journal.cli.importer.telegram.missingowner = ไฟล์นี้ไม่มีผู้ส่งให้เลือกเป็นตัวคุณเอง ลองส่งออกแชตพร้อมข้อมูลบัญชีของคุณ
journal.cli.importer.telegram.omitted = รูปภาพที่เว้นไว้ตามที่คุณเลือก: { $value }
journal.cli.importer.telegram.oneside = กลุ่มและแชนเนลที่ไฟล์แสดงเฉพาะข้อความของคุณ: { $value }
journal.cli.importer.telegram.other = ส่วนและไฟล์อื่นที่เว้นไว้: { $value }
journal.cli.importer.telegram.outside = ข้อความที่อยู่นอกช่วงวันที่คุณนำเข้า: { $value }
journal.cli.importer.telegram.pictures = นำเข้าสำเนาขนาดเล็กของรูปภาพในแชตเหล่านี้
journal.cli.importer.telegram.reach = นำเข้าแชต Telegram ย้อนหลังไปถึงเมื่อใด
journal.cli.importer.telegram.reactions = ข้อความที่การแสดงความรู้สึกจะไม่ปรากฏในเนื้อหา: { $value }
journal.cli.importer.telegram.unread = แชตหรือข้อความที่ journal ของคุณอ่านไม่ได้: { $value }
journal.cli.importer.telegram.unwritten = แชตที่เว้นไว้เพราะไม่มีข้อความจากคุณในไฟล์นี้หรือจากการนำเข้าก่อนหน้า: { $value }
journal.cli.importer.tiktok.activity = ความคิดเห็นและลิงก์ที่จะเพิ่ม: { $value }
journal.cli.importer.tiktok.chats = แชต TikTok ที่เว้นไว้: { $value }
journal.cli.importer.tiktok.comment = ความคิดเห็นของคุณ
journal.cli.importer.tiktok.favorites = นำเข้าลิงก์จากรายการโปรดของคุณ: { $value }
journal.cli.importer.tiktok.fields = ฟิลด์ที่ journal ของคุณเว้นไว้: { $value }
journal.cli.importer.tiktok.files = ไฟล์อื่นที่เว้นไว้ รวมถึงรูปภาพและวิดีโอ: { $value }
journal.cli.importer.tiktok.json = เลือกไฟล์ JSON จาก TikTok หรือ ZIP ที่มีไฟล์นั้น หากคุณมีไฟล์ข้อความ ให้ขอข้อมูลจาก TikTok อีกครั้งแล้วเลือก JSON
journal.cli.importer.tiktok.liked = วิดีโอที่คุณถูกใจ
journal.cli.importer.tiktok.likes = นำเข้าลิงก์ไปยังวิดีโอที่คุณถูกใจ: { $value }
journal.cli.importer.tiktok.newchats = แชต TikTok ที่มีข้อความให้เพิ่ม: { $value }
journal.cli.importer.tiktok.outside = รายการหลังวันนี้ที่เว้นไว้: { $value }
journal.cli.importer.tiktok.post = วิดีโอที่คุณโพสต์
journal.cli.importer.tiktok.reach = นำเข้าแชต TikTok ย้อนหลังไปถึงเมื่อใด
journal.cli.importer.tiktok.saved = รายการโปรด
journal.cli.importer.tiktok.sections = ส่วนที่ journal ของคุณเว้นไว้: { $value }
journal.cli.importer.tiktok.several = ZIP นี้มีไฟล์ส่งออกของ TikTok มากกว่าหนึ่งชุด เลือกไฟล์ JSON ทีละไฟล์
journal.cli.importer.tiktok.unreadable = รายการที่ journal ของคุณอ่านไม่ได้: { $value }
journal.cli.importer.tiktok.watch = นำเข้าประวัติการดูของคุณ: { $value }
journal.cli.importer.tiktok.watched = วิดีโอที่คุณดู
journal.cli.importer.tiktok.zone = เวลาบางรายการไม่มีเขตเวลา journal จะถือว่าเวลาเหล่านั้นเป็น UTC จึงอาจทำให้บางรายการตกไปอยู่อีกวันหนึ่ง
journal.cli.importer.whatsapp.dates = แชตนี้เขียนวันที่แบบใด
journal.cli.importer.whatsapp.held = คุณเคยนำแชตนี้เข้า journal มาก่อนไหม? { $value }
journal.cli.importer.whatsapp.invalid = เลือกแชตที่ส่งออกจาก WhatsApp เป็นไฟล์ข้อความหนึ่งแชต หรือ ZIP ที่มีแชตเดียว
journal.cli.importer.whatsapp.legacy = นี่คือแชตเดียวกับที่คุณนำเข้าเป็นข้อความไหม? หากใช่ ข้อความที่ตรงกันจะอยู่ที่เดิม โดยไม่มีข้อมูลว่าส่งเมื่อไร
journal.cli.importer.whatsapp.mixed = วันที่บางรายการขึ้นต้นด้วยวัน บางรายการขึ้นต้นด้วยเดือน เลือกใช้ลำดับเดียวสำหรับวันที่ทั้งหมด หากอ่านวันที่ของข้อความใดตามลำดับนั้นไม่ได้ ระบบจะเว้นข้อความนั้นไว้
journal.cli.importer.whatsapp.notices = การแจ้งเตือนในแชตที่เว้นไว้: { $value }
journal.cli.importer.whatsapp.omitted = ข้อความที่สื่อหายไปจากไฟล์ส่งออก: { $value }
journal.cli.importer.whatsapp.partial = นำเข้าได้เฉพาะข้อความในไฟล์นี้เท่านั้น ข้อความก่อนหน้านี้อาจหายไป
journal.cli.importer.whatsapp.photos = รูปภาพที่รวมไว้กับแชตนี้: { $value }
journal.cli.importer.whatsapp.skipped = ข้อความที่อยู่นอกช่วงวันที่คุณเลือกหรือหลังวันนี้: { $value }
journal.cli.importer.whatsapp.untimed = ข้อความที่อยู่ใน journal ของคุณแล้วโดยไม่มีเวลาที่ส่งเดิม: { $value }
journal.cli.importer.whatsapp.who = ชื่อใดเป็นของคุณในแชตนี้
journal.cli.importer.whatsapp.zone = ไฟล์นี้ไม่มีเขตเวลา journal ของคุณจะใช้ { $value }

journal.cli.setup.after.logout.keeps.running = journal ของคุณจะยังทำงานต่อหลังคุณลงชื่อออก และจะเริ่มทำงานเมื่อเปิดคอมพิวเตอร์เครื่องนี้ เพื่อการนั้น การตั้งค่าครั้งแรกจึงเปิด lingering สำหรับบัญชีของคุณ บริการเบื้องหลังอื่น ๆ รวมทั้งแอป solstone จึงทำงานต่อด้วย หากต้องการปิด lingering ให้รัน { $command }

journal.cli.setup.after.logout.stops = journal ของคุณจะหยุดทำงานเมื่อคุณลงชื่อออกจากคอมพิวเตอร์เครื่องนี้ และหลังรีสตาร์ตจะยังไม่ทำงานจนกว่าคุณจะลงชื่อเข้าใช้ หากต้องการให้ทำงานต่อ ให้รัน { $command }

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
        *[other] เก็บไฟล์ผลลัพธ์ { $count } ไฟล์ที่การรันนี้จะไม่สร้างขึ้นใหม่ไว้
    }

journal.cli.backup.step.guide = เมื่อสำรองข้อมูลไม่ได้ผล: { $guide_link }

journal.cli.setup.clean.confirm.detail.clear.if.present = ล้างหากมีอยู่

journal.cli.setup.clean.confirm.detail.service.check = ตรวจสอบและหยุดบริการที่กำลังทำงาน

journal.cli.setup.clean.confirm.detail.service.linux = หยุดและปิดใช้งานบริการ

journal.cli.setup.clean.confirm.detail.service.macos = ยกเลิกการโหลดบริการหากโหลดอยู่ และนำไฟล์ plist ออก

journal.cli.setup.clean.confirm.detail.updates.off = ปิดการอัปเดตอัตโนมัติ

journal.cli.setup.clean.confirm.detail.windows.task = หยุดและลบงานที่กำหนดเวลา

journal.cli.setup.clean.confirm.header.none = { $command } ไม่พบรายการที่ต้องนำออกสำหรับการติดตั้งนี้ ทุกอย่างด้านล่างไม่มีอยู่แล้วหรือมีเครื่องหมาย [{ $keep_marker }]

journal.cli.setup.clean.confirm.header.remove = { $command } จะนำรายการที่มีเครื่องหมาย [{ $remove_marker }] ด้านล่างออก และเก็บรายการที่มีเครื่องหมาย [{ $keep_marker }] ไว้

journal.cli.setup.clean.confirm.label.agent.skill = skill ของเอเจนต์

journal.cli.setup.clean.confirm.label.config = ไฟล์กำหนดค่า

journal.cli.setup.clean.confirm.label.launcher = ตัวเปิดคำสั่ง

journal.cli.setup.clean.confirm.label.launcher.older = ตัวเปิดคำสั่งรุ่นเก่า

journal.cli.setup.clean.confirm.label.package.receipt = หลักฐานการติดตั้งแพ็กเกจ

journal.cli.setup.clean.confirm.label.rclone.cache = แคช { $tool }

journal.cli.setup.clean.confirm.label.service = บริการเบื้องหลัง

journal.cli.setup.clean.confirm.label.setup.backups = ไฟล์สำรองตัวเปิดคำสั่งจากการตั้งค่า

journal.cli.setup.clean.confirm.label.setup.state = สถานะการตั้งค่า journal

journal.cli.setup.clean.confirm.label.skills.lock = ไฟล์ล็อก skill

journal.cli.setup.clean.confirm.label.skills.state = ไฟล์สถานะ skill

journal.cli.setup.clean.confirm.label.update.service = บริการอัปเดตอัตโนมัติ

journal.cli.setup.clean.confirm.label.update.timer = ตัวตั้งเวลาอัปเดตอัตโนมัติ

journal.cli.setup.clean.confirm.label.windows.app.icon = ไอคอนแอป journal

journal.cli.setup.clean.confirm.label.windows.app.settings = การตั้งค่าแอป journal

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = การตั้งค่าชั่วคราวของแอป journal

journal.cli.setup.clean.confirm.label.windows.app.window = ข้อมูลหน้าต่างแอป journal

journal.cli.setup.clean.confirm.label.windows.resume.entry = รายการทำต่อเมื่อลงชื่อเข้าใช้

journal.cli.setup.clean.confirm.label.windows.resume.script = สคริปต์ทำต่อเมื่อลงชื่อเข้าใช้

journal.cli.setup.clean.confirm.label.windows.task = งานที่กำหนดเวลา

journal.cli.setup.clean.confirm.label.windows.task.xml = ไฟล์กำหนดงานเบื้องหลัง

journal.cli.setup.clean.confirm.label.windows.update.receipt = หลักฐานหลังการอัปเดต

journal.cli.setup.clean.confirm.marker.keep = เก็บไว้

journal.cli.setup.clean.confirm.marker.remove = นำออก

journal.cli.setup.clean.confirm.note.none = journal ของคุณเองไม่เปลี่ยนแปลง หากมีขั้นตอนใดไม่สำเร็จ การล้างจะหยุดและข้ามขั้นตอนที่เหลือ หากทุกขั้นตอนสำเร็จ จะทำเครื่องหมายการติดตั้งนี้ว่าถอนการติดตั้งแล้ว

journal.cli.setup.clean.confirm.note.remove = journal ของคุณเองไม่เปลี่ยนแปลง หากมีขั้นตอนใดไม่สำเร็จ การล้างจะหยุดและข้ามขั้นตอนที่เหลือ

journal.cli.setup.clean.confirm.reason.journal = เป็นส่วนหนึ่งของ journal ของคุณ

journal.cli.setup.clean.confirm.reason.launcher.other = ไม่ใช่ตัวเปิดคำสั่งของการติดตั้งนี้

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = ข้ามพร้อมกับตัวเปิดคำสั่ง

journal.cli.setup.clean.confirm.reason.mismatch = การตรวจสอบการติดตั้งไม่ตรงกัน

journal.cli.setup.clean.confirm.reason.not.file = ตรงนี้ต้องเป็นไฟล์

journal.cli.setup.clean.confirm.reason.not.folder = ไม่ใช่โฟลเดอร์ปกติ

journal.cli.setup.clean.confirm.reason.other.install = การติดตั้งอื่นยังใช้รายการนี้อยู่

journal.cli.setup.clean.confirm.reason.other.install.unknown = ตรวจสอบการติดตั้งอื่นไม่ได้

journal.cli.setup.clean.confirm.reason.service.step.skipped = ข้ามพร้อมกับบริการเบื้องหลัง

journal.cli.setup.clean.confirm.reason.skill.modified = ต่างจาก skill ของการติดตั้งนี้

journal.cli.setup.clean.confirm.reason.skill.other = ไม่ใช่ skill ของการติดตั้งนี้

journal.cli.setup.clean.confirm.reason.unverified = ตรวจสอบรายการนี้ไม่ได้ ขั้นตอนนี้อาจไม่สำเร็จ

journal.cli.setup.clean.confirm.reason.worktree = ข้ามใน git worktree

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.target.windows.task = งานเบื้องหลังของ Windows

journal.cli.backup.offload.restore.storage.elsewhere = journal ของคุณสำรองไฟล์ที่บันทึกไว้บางรายการจาก { $dates } ไว้ในพื้นที่จัดเก็บก่อนหน้านี้ เก็บพื้นที่จัดเก็บนั้นไว้ หากสลับกลับไปใช้ได้ คุณลองกู้คืนไฟล์เหล่านั้นจากที่นั่นได้

journal.cli.backup.offload.restore.storage.skipped = ไฟล์ที่บันทึกไว้บางรายการที่ journal ของคุณสำรองไว้ในพื้นที่จัดเก็บก่อนหน้านี้ไม่ได้กลับมา

journal.cli.backup.offload.restore.storage.unknown = journal ของคุณบอกไม่ได้ว่าข้อมูลสำรองใดเก็บไฟล์ที่บันทึกไว้บางรายการจาก { $dates } เก็บพื้นที่จัดเก็บข้อมูลสำรองก่อนหน้านี้ใด ๆ ไว้จนกว่าคุณจะทราบ

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
   *[other] journal ของคุณสำรองไฟล์ที่บันทึกไว้บางรายการจากวันต่าง ๆ { $days } วันไว้ในพื้นที่จัดเก็บก่อนหน้านี้ เก็บพื้นที่จัดเก็บนั้นไว้ หากสลับกลับไปใช้ได้ คุณลองกู้คืนไฟล์เหล่านั้นจากที่นั่นได้
}

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
   *[other] journal ของคุณบอกไม่ได้ว่าข้อมูลสำรองใดเก็บไฟล์ที่บันทึกไว้บางรายการจากวันต่าง ๆ { $days } วัน เก็บพื้นที่จัดเก็บข้อมูลสำรองก่อนหน้านี้ใด ๆ ไว้จนกว่าคุณจะทราบ
}

journal.cli.setup.narrate.step.warning = solstone journal setup: { $name } คำเตือน: { $message }

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
   *[other] เก็บข้อความถอดเสียง { $count } รายการที่ยังถอดเสียงใหม่ไม่ได้ไว้ การตั้งค่าการถอดเสียงจะแสดงว่ากำลังรออะไรอยู่ รันคำสั่งนี้อีกครั้งเมื่อพร้อม
}

journal.cli.backup.destination.concurrent = มีการเปิดใช้งานการสำรองข้อมูลระหว่างการตรวจสอบ จึงไม่ได้บันทึกปลายทางนี้ { $error }

journal.cli.backup.destination.saved.unchecked = บันทึกปลายทางสำรองข้อมูลของคุณแล้ว แต่ journal ตรวจสอบไม่ได้ { $error }

journal.cli.importer.body.apple.space.estimate = การนำเข้าครั้งนี้อาจต้องใช้พื้นที่ว่างประมาณ { $need } ดิสก์มีพื้นที่ว่าง { $free } แต่การนำเข้าจะยังทำงานต่อ

journal.cli.signin.store.locked = พวงกุญแจบนคอมพิวเตอร์ที่รัน journal ของคุณล็อกอยู่ ปลดล็อกแล้วลองอีกครั้ง

journal.cli.signin.store.unavailable = ตอนนี้ journal เปิดตัวเก็บคีย์บนคอมพิวเตอร์ที่รัน journal ของคุณไม่ได้ ลองอีกครั้งในอีกสักครู่

journal.cli.think.plan.muted = ข้าม { $name } สำหรับ facet ที่ปิดเสียงอยู่: { $facets }

journal.cli.think.plan.no.active = ข้าม { $name } เนื่องจากไม่มี facet ที่ใช้งานอยู่

journal.cli.transcribe.parakeet.not.installed = ไม่มีไฟล์เสียงพูดของ Parakeet บนคอมพิวเตอร์เครื่องนี้ ดาวน์โหลดด้วย { $command } แล้วรันคำสั่งนี้อีกครั้ง

journal.cli.setup.clean.confirm.label.recognition.files = ไฟล์การรู้จำเสียงพูดและการรู้จำข้อความ

journal.cli.setup.clean.reason.journal.running = journal ของคุณยังทำงานอยู่ ให้ออกจากแอป journal หรือหยุด journal หากเริ่มไว้ในเทอร์มินัล แล้วรันคำสั่งนี้อีกครั้ง
