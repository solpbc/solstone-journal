journal.window.backup.age.backup.failed.clock = พยายามสำรองข้อมูลไม่สำเร็จ · { $recorded_at }

journal.window.backup.age.backup.failed.day = { $quantity ->
       *[other] พยายามสำรองข้อมูลไม่สำเร็จเมื่อ { $count } วันที่แล้ว
    }

journal.window.backup.age.backup.failed.hour = { $quantity ->
       *[other] พยายามสำรองข้อมูลไม่สำเร็จเมื่อ { $count } ชั่วโมงที่แล้ว
    }

journal.window.backup.age.backup.failed.minute = { $quantity ->
       *[other] พยายามสำรองข้อมูลไม่สำเร็จเมื่อ { $count } นาทีที่แล้ว
    }

journal.window.backup.age.backup.failed.month = { $quantity ->
       *[other] พยายามสำรองข้อมูลไม่สำเร็จเมื่อ { $count } เดือนที่แล้ว
    }

journal.window.backup.age.backup.failed.second = { $quantity ->
       *[other] พยายามสำรองข้อมูลไม่สำเร็จเมื่อ { $count } วินาทีที่แล้ว
    }

journal.window.backup.age.backup.failed.week = { $quantity ->
       *[other] พยายามสำรองข้อมูลไม่สำเร็จเมื่อ { $count } สัปดาห์ที่แล้ว
    }

journal.window.backup.age.elapsed.clock = { $recorded_at }

journal.window.backup.age.elapsed.day = { $quantity ->
    *[other] { $count } วันก่อน
    }

journal.window.backup.age.elapsed.hour = { $quantity ->
    *[other] { $count } ชั่วโมงก่อน
    }

journal.window.backup.age.elapsed.minute = { $quantity ->
    *[other] { $count } นาทีก่อน
    }

journal.window.backup.age.elapsed.month = { $quantity ->
    *[other] { $count } เดือนก่อน
    }

journal.window.backup.age.elapsed.second = { $quantity ->
    *[other] { $count } วินาทีก่อน
    }

journal.window.backup.age.elapsed.week = { $quantity ->
    *[other] { $count } สัปดาห์ก่อน
    }

journal.window.backup.capacity.gb = { $amount } { $unit }

journal.window.backup.capacity.gib = { $amount } { $unit }

journal.window.backup.capacity.mb = { $amount } { $unit }

journal.window.backup.capacity.mib = { $amount } { $unit }

journal.window.backup.consent.destination.backup.only.days = { $days_quantity ->
       *[other] journal ของคุณ { $days } วัน ({ $backup_size }) มีอยู่ในข้อมูลสำรองชุดนั้นเท่านั้น
    }

journal.window.backup.consent.teardown.backup.only.days = { $days_quantity ->
       *[other] ข้อมูลสำรองของคุณเก็บสำเนาเดียวที่มีอยู่ของไฟล์ต้นฉบับเก่า { $days } วัน ({ $backup_size }) journal ของคุณจึงจะยังไม่ลบข้อมูลสำรองนี้ ให้กู้คืนไฟล์เหล่านั้นก่อน แล้วกลับมาปิดและลบข้อมูลสำรอง
    }

journal.window.backup.consent.teardown.hosted.backup.only.days = { $days_quantity ->
       *[other] ข้อมูลสำรองของคุณเก็บสำเนาเดียวที่มีอยู่ของไฟล์ต้นฉบับเก่า { $days } วัน ({ $backup_size }) journal ของคุณจึงจะยังไม่ลบข้อมูลสำรองนี้ ให้กู้คืนไฟล์เหล่านั้นก่อน แล้วกลับมาปิดและลบข้อมูลสำรอง การลบข้อมูลสำรองที่นี่จะไม่เปลี่ยนแปลงอะไรในหน้าบริการ
    }

journal.window.backup.copy.action.labels.backup.now = สำรองข้อมูลตอนนี้

journal.window.backup.copy.action.labels.cancel = ยกเลิก

journal.window.backup.copy.action.labels.change.destination = เปลี่ยนปลายทาง

journal.window.backup.copy.action.labels.check.cleanup = ตรวจสอบอีกครั้ง

journal.window.backup.copy.action.labels.cleanup.blocked = ยืนยันไม่ได้ว่างานใน journal หยุดแล้ว งานนี้ต้องหยุดก่อนจึงจะดำเนินการกับข้อมูลสำรองต่อได้

journal.window.backup.copy.action.labels.cleanup.checking = กำลังตรวจสอบความพร้อมของข้อมูลสำรอง

journal.window.backup.copy.action.labels.cleanup.contended = รอสักครู่แล้วลองตรวจสอบอีกครั้ง

journal.window.backup.copy.action.labels.cleanup.waiting = การดำเนินการสำรองข้อมูลกำลังรอ

journal.window.backup.copy.action.labels.confirm.rotated.key = ยืนยันคีย์ใหม่

journal.window.backup.copy.action.labels.enable = เปิดการสำรองข้อมูล

journal.window.backup.copy.action.labels.finish.cleanup = หยุดการสำรองข้อมูลให้เสร็จ

journal.window.backup.copy.action.labels.finish.task = หยุดงานให้เสร็จ

journal.window.backup.copy.action.labels.finishing.cleanup = กำลังหยุดการสำรองข้อมูล…

journal.window.backup.copy.action.labels.finishing.task = กำลังหยุดงาน…

journal.window.backup.copy.action.labels.pause = พักการสำรองข้อมูล

journal.window.backup.copy.action.labels.resume = สำรองข้อมูลต่อ

journal.window.backup.copy.action.labels.rotate.key = เปลี่ยนคีย์กู้คืน

journal.window.backup.copy.action.labels.save.destination = บันทึกปลายทาง

journal.window.backup.copy.action.labels.save.retention = บันทึกจำนวนเหล่านี้

journal.window.backup.copy.action.labels.start = เริ่มต้นใช้งาน

journal.window.backup.copy.action.labels.teardown = ปิดการสำรองข้อมูลและลบข้อมูลสำรอง

journal.window.backup.copy.action.labels.try.again = ลองอีกครั้ง

journal.window.backup.copy.action.labels.understand = เข้าใจแล้ว

journal.window.backup.copy.action.labels.view.key = ดูคีย์กู้คืน

journal.window.backup.copy.brand.lock = journal ของคุณเป็นส่วนตัวเสมอและเป็นของคุณคนเดียว

journal.window.backup.copy.confirm.escape = ดูคีย์อีกครั้ง

journal.window.backup.copy.confirm.prompt = ป้อนคีย์กู้คืนที่คุณเพิ่งจดไว้

journal.window.backup.copy.destination.edit.checking = กำลังตรวจสอบปลายทาง…

journal.window.backup.copy.destination.edit.confirm.action = ใช้ปลายทางใหม่

journal.window.backup.copy.destination.edit.confirm.days.unavailable = ตอนนี้ตรวจสอบไม่ได้ว่า journal ของคุณกี่วันมีอยู่ในข้อมูลสำรองชุดนั้นเท่านั้น

journal.window.backup.copy.destination.edit.confirm.lead = ข้อมูลสำรองเดิมจะอยู่ที่เดิมโดยไม่มีการเปลี่ยนแปลง หลังเปลี่ยนแล้ว journal ของคุณจะไม่สำรองข้อมูลไปที่นั่นหรือกู้คืนจากที่นั่น

journal.window.backup.copy.destination.edit.confirm.title = สำรองข้อมูลไปที่ใหม่ไหม?

journal.window.backup.copy.destination.edit.keep.hint = เว้นทั้งสองช่องว่างไว้เพื่อใช้ข้อมูลยืนยันตัวตนเดิม

journal.window.backup.copy.destination.edit.lead = เปลี่ยนที่เก็บ ข้อมูลยืนยันตัวตน หรือทั้งสองอย่าง คีย์กู้คืนของคุณจะยังเหมือนเดิม

journal.window.backup.copy.destination.edit.no.change = คุณใช้ปลายทางนี้อยู่แล้ว

journal.window.backup.copy.destination.edit.partial.credentials = กรอกทั้งสองช่อง หรือเว้นทั้งสองช่องว่างไว้เพื่อใช้ข้อมูลยืนยันตัวตนเดิม

journal.window.backup.copy.destination.edit.refusals.auth.failed = ปลายทางปฏิเสธข้อมูลยืนยันตัวตน จึงไม่ได้บันทึกอะไร ตรวจสอบข้อมูลแล้วลองอีกครั้ง

journal.window.backup.copy.destination.edit.refusals.bucket.not.found = ข้อมูลยืนยันตัวตนนี้เปิดบักเก็ตชื่อนั้นไม่ได้ จึงไม่ได้บันทึกอะไร ตรวจสอบชื่อบักเก็ตในที่เก็บ

journal.window.backup.copy.destination.edit.refusals.destination.unchanged = คุณใช้ปลายทางนี้อยู่แล้ว

journal.window.backup.copy.destination.edit.refusals.locked = ข้อมูลสำรองที่นั่นกำลังใช้งานอยู่ จึงไม่ได้บันทึกอะไร ลองอีกครั้งในอีกสักครู่

journal.window.backup.copy.destination.edit.refusals.repository.key.refused = มีข้อมูลสำรองอยู่ที่นั่นแล้ว แต่คีย์กู้คืนของคุณเปิดไม่ได้ จึงไม่ได้บันทึกอะไร เลือกปลายทางอื่น

journal.window.backup.copy.destination.edit.refusals.timeout = ปลายทางไม่ตอบกลับทันเวลา จึงไม่ได้บันทึกอะไร ตรวจสอบที่เก็บและข้อมูลยืนยันตัวตน แล้วลองอีกครั้ง

journal.window.backup.copy.destination.edit.refusals.unreachable = เปิดปลายทางไม่ได้ จึงไม่ได้บันทึกอะไร ตรวจสอบที่เก็บและข้อมูลยืนยันตัวตน แล้วลองอีกครั้ง

journal.window.backup.copy.destination.edit.saved.credentials = บันทึกแล้ว ข้อมูลยืนยันตัวตนใหม่เปิดข้อมูลสำรองของคุณได้

journal.window.backup.copy.destination.edit.saved.existing = บันทึกแล้ว journal เปิดพื้นที่จัดเก็บข้อมูลสำรองที่มีอยู่ตรงนั้นได้ จึงจะใช้พื้นที่นั้น การบันทึกไม่ได้ตรวจว่ามีสำเนาครบถ้วนหรือไม่ จึงควรเก็บสำเนาอื่นที่มีไว้

journal.window.backup.copy.destination.edit.saved.new = บันทึกแล้ว ที่นั่นยังไม่มีข้อมูลสำรอง journal ของคุณจึงตั้งค่าชุดใหม่

journal.window.backup.copy.destination.field.labels.access.key.id = รหัสคีย์การเข้าถึง

journal.window.backup.copy.destination.field.labels.b2.application.key = คีย์แอปพลิเคชัน

journal.window.backup.copy.destination.field.labels.b2.key.id = รหัสคีย์

journal.window.backup.copy.destination.field.labels.backend = ประเภทพื้นที่จัดเก็บ

journal.window.backup.copy.destination.field.labels.repository = ที่เก็บ

journal.window.backup.copy.destination.field.labels.secret.access.key = คีย์ลับสำหรับเข้าถึง

journal.window.backup.copy.destination.modes.byo.desc = ใช้บักเก็ตและข้อมูลยืนยันตัวตนของคุณเอง เป็นค่าเริ่มต้น

journal.window.backup.copy.destination.modes.byo.note = ข้อมูลจะไม่ผ่าน { $slot1 } ในทุกกรณี

journal.window.backup.copy.destination.modes.byo.title = ของคุณเอง

journal.window.backup.copy.destination.modes.hosted.cta = ตั้งค่าการสำรองข้อมูล →

journal.window.backup.copy.destination.modes.hosted.desc = { $slot1 } ดูแลส่วนที่อยู่นอกอุปกรณ์ให้คุณ

journal.window.backup.copy.destination.modes.hosted.note = { $slot1 } เก็บเฉพาะสำเนาที่เข้ารหัสบนอุปกรณ์ของคุณก่อนส่งออก

journal.window.backup.copy.destination.modes.hosted.title = ดำเนินการโดย { $slot1 }

journal.window.backup.copy.destination.object.lock.summary = ข้อควรทราบในการตั้งค่าบักเก็ต

journal.window.backup.copy.destination.object.lock.warning = อย่าเปิด Object Lock โหมด Compliance ในบักเก็ต เพราะจะขัดกับการตัดข้อมูลสำรองส่วนเกินและการล้างล็อก หากต้องการป้องกันการแก้ไข ให้ใช้โหมด Governance

journal.window.backup.copy.destination.reason.labels.auth.failed = ปลายทางปฏิเสธคีย์หรือข้อมูลยืนยันตัวตน ตรวจสอบรายละเอียดปลายทางแล้วลองอีกครั้ง

journal.window.backup.copy.destination.reason.labels.bucket.not.found = ข้อมูลยืนยันตัวตนนี้เปิดบักเก็ตชื่อนั้นไม่ได้ ตรวจสอบว่าที่เก็บใช้ชื่อบักเก็ต ไม่ใช่ชื่อคีย์ของพื้นที่จัดเก็บ หากยังไม่มีบักเก็ต ให้สร้างกับผู้ให้บริการพื้นที่จัดเก็บก่อน

journal.window.backup.copy.destination.reason.labels.locked = ปลายทางกำลังใช้งานอยู่ ลองอีกครั้งในอีกสักครู่

journal.window.backup.copy.destination.reason.labels.repo.exists = เชื่อมต่อกับปลายทางได้และตั้งค่าไว้แล้ว

journal.window.backup.copy.destination.reason.labels.repo.missing = เชื่อมต่อกับปลายทางได้ แต่ต้องตั้งค่า

journal.window.backup.copy.destination.reason.labels.timeout = ปลายทางตอบกลับช้าเกินไป ลองอีกครั้งในอีกสักครู่

journal.window.backup.copy.destination.reason.labels.unreachable = เชื่อมต่อกับปลายทางไม่ได้ ตรวจสอบตำแหน่งที่จัดเก็บข้อมูลสำรองแล้วลองอีกครั้ง

journal.window.backup.copy.destination.repository.hint = ที่เก็บ restic สำหรับบักเก็ตของคุณ เช่น { $slot1 }

journal.window.backup.copy.educate.stakes = การกู้คืนต้องใช้คีย์กู้คืน และรายละเอียดพื้นที่จัดเก็บหรือการลงชื่อเข้าใช้หน้าบริการ หากทำคีย์กู้คืนหาย จะไม่มีใครกู้คืนข้อมูลสำรองได้ แม้แต่ { $slot1 }

journal.window.backup.copy.error.intro = ทำรายการนี้ไม่สำเร็จ ลองอีกครั้ง หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.backup.copy.hosted.location.detail.summary = ตำแหน่งที่จัดเก็บที่แน่นอน

journal.window.backup.copy.hosted.location.label = พื้นที่จัดเก็บที่ { $slot1 } ดำเนินการ

journal.window.backup.copy.hosted.manage.label = จัดการข้อมูลสำรองของคุณในหน้าบริการ →

journal.window.backup.copy.hosted.open.portal = เปิดหน้าบริการ

journal.window.backup.copy.hosted.setup.hint = ตั้งค่าข้อมูลสำรองที่เข้ารหัสซึ่งดำเนินการโดย { $slot1 } เปิดใช้ให้เสร็จในหน้าบริการที่จะเปิดขึ้น แล้วกลับมาที่นี่ journal ของคุณอยู่บนอุปกรณ์ของคุณ เฉพาะสำเนาที่เข้ารหัสจะไปยังพื้นที่จัดเก็บที่ { $slot2 } ดำเนินการ และ { $slot3 } อ่านสำเนานั้นไม่ได้เลย

journal.window.backup.copy.intro.bullets.item1 = เข้ารหัสบนอุปกรณ์ของคุณก่อนส่งออก

journal.window.backup.copy.intro.bullets.item2 = เลือกได้เสมอ

journal.window.backup.copy.intro.bullets.item3 = ลบได้ทุกเมื่อ

journal.window.backup.copy.intro.optional = journal ของคุณอยู่บนอุปกรณ์ของคุณ คุณเลือกได้ว่าจะสำรองข้อมูลหรือไม่

journal.window.backup.copy.intro.steps = บันทึกคีย์กู้คืนแล้วเลือกที่เก็บข้อมูลสำรองที่เข้ารหัส การกู้คืนต้องใช้คีย์นั้นและอีกอย่างหนึ่ง คือรายละเอียดพื้นที่จัดเก็บ หรือการลงชื่อเข้าใช้หน้าบริการหาก { $slot1 } ดูแลพื้นที่จัดเก็บของคุณ

journal.window.backup.copy.intro.subtitle = สร้างสำเนา journal ที่เข้ารหัสไว้ในที่ปลอดภัย มีเพียงคุณที่อ่านได้

journal.window.backup.copy.intro.title = ข้อมูลสำรองที่เข้ารหัส

journal.window.backup.copy.key.clipboard.caveat = การคัดลอกจะนำคีย์กู้คืนไปไว้ในคลิปบอร์ด ล้างคลิปบอร์ดหลังบันทึกคีย์

journal.window.backup.copy.key.continue = ดำเนินการต่อ

journal.window.backup.copy.key.copy.failed = คัดลอกคีย์กู้คืนไม่ได้ บันทึกเป็นไฟล์หรือจดไว้ก่อนดำเนินการต่อ

journal.window.backup.copy.key.copy.label = คัดลอก

journal.window.backup.copy.key.pm.caution = เก็บคีย์กู้คืนในตัวจัดการรหัสผ่านที่คุณไว้ใจเท่านั้น { $slot1 } ไม่ได้แนะนำตัวใดเป็นพิเศษ

journal.window.backup.copy.key.save.failed = บันทึกคีย์กู้คืนไม่ได้ คัดลอกหรือจดไว้ก่อนดำเนินการต่อ

journal.window.backup.copy.key.save.key = บันทึกคีย์กู้คืน

journal.window.backup.copy.key.theft.honesty = ทุกคนที่มีคีย์กู้คืนของคุณอ่านข้อมูลทั้งหมดในข้อมูลสำรองได้ เก็บคีย์เหมือนรหัสผ่านหลัก

journal.window.backup.copy.management.destructive.action = ปิดการสำรองข้อมูลและลบข้อมูลสำรอง

journal.window.backup.copy.management.destructive.caption = การดำเนินการนี้จะลบข้อมูลสำรองที่เข้ารหัสและหยุดการสำรองข้อมูลใหม่ โดยไม่เปลี่ยนแปลง journal ของคุณ

journal.window.backup.copy.management.pause.caption = หยุดสำรองข้อมูล สุ่มตรวจ ล้างข้อมูล และย้ายสื่อออกชั่วคราวจนกว่าจะทำต่อ ข้อมูลสำรอง คีย์ และประวัติจะยังอยู่เหมือนเดิม

journal.window.backup.copy.management.pause.title = พักการสำรองข้อมูล

journal.window.backup.copy.management.paused.body = จะไม่มีการสำรองข้อมูลจนกว่าคุณจะทำต่อ ข้อมูลสำรองยังอยู่เหมือนเดิม

journal.window.backup.copy.management.paused.hosted.note = การพักไม่ปิดข้อมูลสำรองที่เข้ารหัสในหน้าบริการ

journal.window.backup.copy.management.paused.title = พักการสำรองข้อมูลแล้ว

journal.window.backup.copy.management.retention.hint = journal จะเก็บสำเนาล่าสุดจากแต่ละชั่วโมง แต่ละวัน แต่ละสัปดาห์ และแต่ละเดือนไว้ไม่เกินจำนวนเหล่านี้ การล้างข้อมูลสำรองนำส่วนที่เหลือออกได้

journal.window.backup.copy.management.retention.labels.daily = รายวัน

journal.window.backup.copy.management.retention.labels.hourly = รายชั่วโมง

journal.window.backup.copy.management.retention.labels.monthly = รายเดือน

journal.window.backup.copy.management.retention.labels.weekly = รายสัปดาห์

journal.window.backup.copy.management.rotate.confirm.action = เปลี่ยนคีย์

journal.window.backup.copy.management.rotate.confirm.body = บันทึกและยืนยันคีย์ใหม่ในหน้าถัดไปก่อนออก เมื่อเปลี่ยนคีย์เดิมแล้ว คีย์ทั้งสองจะใช้กู้คืน journal ของคุณบนคอมพิวเตอร์เครื่องใหม่ไม่ได้จนกว่าการสำรองข้อมูลครั้งถัดไปจะเสร็จ หากการสำรองข้อมูลพักอยู่ ให้สำรองข้อมูลต่อเพื่อสร้างข้อมูลสำรอง

journal.window.backup.copy.management.rotate.confirm.cancel = ใช้คีย์เดิม

journal.window.backup.copy.management.rotate.confirm.title = เปลี่ยนคีย์กู้คืนของคุณไหม?

journal.window.backup.copy.management.rotate.key.caption = เมื่อเปลี่ยนคีย์แล้ว คีย์เดิมจะใช้กู้คืนข้อมูลสำรองไม่ได้อีก คุณสร้างคีย์ใหม่ที่นี่ได้โดยไม่ต้องใช้คีย์เดิม ข้อมูลสำรองที่มีอยู่จะยังครบถ้วน และการสำรองข้อมูลครั้งถัดไปจะเพิ่มเฉพาะส่วนที่ใหม่ หากมีข้อมูลสำรองอยู่ที่พื้นที่จัดเก็บเดิม ให้เก็บคีย์ที่ใช้ตอนนั้นไว้

journal.window.backup.copy.management.rotate.key.summary = เปลี่ยนคีย์กู้คืนของคุณ

journal.window.backup.copy.management.status.labels.backup.attempt.unknown = ไม่ทราบผลการสำรองข้อมูลครั้งล่าสุด

journal.window.backup.copy.management.status.labels.backup.history.note = นี่เป็นผลจากครั้งก่อน จึงยืนยันไม่ได้ว่าปลายทางปัจจุบันเก็บอะไรไว้หรือตรวจสอบแล้วหรือยัง

journal.window.backup.copy.management.status.labels.backup.history.unknown = ไม่ทราบว่าสำรองข้อมูลสำเร็จครั้งล่าสุดเมื่อใด

journal.window.backup.copy.management.status.labels.destination = ที่เก็บข้อมูลสำรองของคุณ

journal.window.backup.copy.management.status.labels.disabled = ปิด

journal.window.backup.copy.management.status.labels.enabled = เปิด

journal.window.backup.copy.management.status.labels.last.backup = การสำรองข้อมูลครั้งล่าสุด

journal.window.backup.copy.management.status.labels.last.prune = การล้างข้อมูลครั้งล่าสุด

journal.window.backup.copy.management.status.labels.last.successful.backup = การสำรองข้อมูลที่สำเร็จครั้งล่าสุด

journal.window.backup.copy.management.status.labels.last.verification = สุ่มตรวจล่าสุด

journal.window.backup.copy.management.status.labels.not.available = ยังไม่มีข้อมูล

journal.window.backup.copy.management.status.labels.not.yet = ยังไม่มี

journal.window.backup.copy.management.status.labels.retention = จำนวนสำเนาที่จะเก็บ

journal.window.backup.copy.management.status.labels.setup = ตั้งค่าคีย์กู้คืนของคุณ

journal.window.backup.copy.management.teardown.cancel.action = เก็บข้อมูลสำรองไว้

journal.window.backup.copy.management.teardown.confirm.action = ลบข้อมูลสำรอง

journal.window.backup.copy.management.teardown.confirm.prompt = พิมพ์ delete เพื่อยืนยัน

journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead = journal ของคุณตรวจสอบไม่ได้ว่ามีไฟล์ต้นฉบับเก่าที่อยู่ในข้อมูลสำรองชุดนี้เท่านั้นหรือไม่ journal จะตรวจสอบอีกครั้งก่อนลบ และหยุดหากพบไฟล์ที่อาจอยู่ในข้อมูลสำรองชุดนี้เท่านั้น หรือหากยังตรวจสอบไม่ได้ มิฉะนั้นจะลบข้อมูลสำรองที่เข้ารหัสอย่างถาวรและหยุดการสำรองใหม่ โดยไม่เปลี่ยน journal ของคุณหรือหน้าบริการ

journal.window.backup.copy.management.teardown.gate.hosted.zero.lead = การดำเนินการนี้จะลบข้อมูลสำรองที่เข้ารหัสอย่างถาวรและหยุดการสำรองข้อมูลใหม่ โดยไม่เปลี่ยนแปลง journal ของคุณ การลบข้อมูลสำรองที่นี่จะไม่เปลี่ยนแปลงอะไรในหน้าบริการ

journal.window.backup.copy.management.teardown.gate.unavailable.lead = journal ของคุณตรวจสอบไม่ได้ว่ามีไฟล์ต้นฉบับเก่าที่อยู่ในข้อมูลสำรองชุดนี้เท่านั้นหรือไม่ journal จะตรวจสอบอีกครั้งก่อนลบ และหยุดหากพบไฟล์ที่อาจอยู่ในข้อมูลสำรองชุดนี้เท่านั้น หรือหากยังตรวจสอบไม่ได้ มิฉะนั้นจะลบข้อมูลสำรองที่เข้ารหัสและหยุดการสำรองใหม่ แต่รุ่นก่อนหน้าหรือสำเนาที่ล็อกไว้อาจยังอยู่กับผู้ให้บริการพื้นที่จัดเก็บจนกว่าคุณจะล้างออกที่นั่น ส่วน journal ของคุณจะไม่มีการเปลี่ยนแปลง

journal.window.backup.copy.management.teardown.gate.zero.lead = การดำเนินการนี้จะลบข้อมูลสำรองที่เข้ารหัสและหยุดการสำรองข้อมูลใหม่ โดยไม่เปลี่ยนแปลง journal ของคุณ แต่รุ่นก่อนหน้าหรือสำเนาที่ล็อกไว้อาจยังอยู่กับผู้ให้บริการพื้นที่จัดเก็บจนกว่าคุณจะลบที่นั่น

journal.window.backup.copy.management.teardown.hosted.done = ปิดการสำรองข้อมูลและลบข้อมูลสำรองแล้ว จัดการข้อมูลสำรองที่เข้ารหัสได้ในหน้าบริการ

journal.window.backup.copy.management.teardown.restore.first.action = กู้คืนไฟล์ต้นฉบับเก่าก่อน

journal.window.backup.copy.offload.action.error = การย้ายสื่อออกจากเครื่องทำรายการนี้ไม่สำเร็จ ลองอีกครั้ง หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.backup.copy.offload.actions.check.preparation = ตรวจสอบการเตรียมข้อมูล

journal.window.backup.copy.offload.actions.disable = ปิดการย้ายสื่อออกจากเครื่อง

journal.window.backup.copy.offload.actions.enable = เปิดการย้ายสื่อออกจากเครื่อง

journal.window.backup.copy.offload.actions.prepare = เตรียมสำเนา

journal.window.backup.copy.offload.actions.restore.day = กู้คืนวันนั้น

journal.window.backup.copy.offload.actions.review.originals = ตรวจทานไฟล์ต้นฉบับ

journal.window.backup.copy.offload.actions.save = บันทึกขีดจำกัด

journal.window.backup.copy.offload.backup.only.label = เก็บไว้ในข้อมูลสำรองเท่านั้น

journal.window.backup.copy.offload.disable.note = หยุดแสดงไฟล์ต้นฉบับเก่าให้เลือกนำออก ไฟล์ต้นฉบับเก่าที่อยู่ในข้อมูลสำรองแล้วจะยังอยู่ที่เดิม

journal.window.backup.copy.offload.enable.hint = เลือกปริมาณสื่อเก่าที่ย้ายออกจากคอมพิวเตอร์ของ journal ได้หลังจากสุ่มตรวจข้อมูลสำรองผ่านแล้ว

journal.window.backup.copy.offload.help.budget.gb = พื้นที่สูงสุดบนคอมพิวเตอร์ของ journal คุณสำหรับสื่อต้นฉบับ (เสียง วิดีโอ และเฟรมภาพหน้าจอ) ก่อนที่ไฟล์ต้นฉบับที่เก่ากว่าซึ่งสำรองข้อมูลไว้แล้วจะแสดงในรายการเพื่อนำออก

journal.window.backup.copy.offload.help.floor.gb = พื้นที่ว่างขั้นต่ำที่จะเหลือไว้ในไดรฟ์ของ journal คุณ

journal.window.backup.copy.offload.invalid.limits = ป้อนตัวเลขที่มากกว่า 0 ในแต่ละช่อง แล้วบันทึกอีกครั้ง

journal.window.backup.copy.offload.labels.budget.gb = ขีดจำกัดพื้นที่สำหรับสื่อต้นฉบับ

journal.window.backup.copy.offload.labels.budget.short = ขีดจำกัดพื้นที่จัดเก็บบนเครื่อง

journal.window.backup.copy.offload.labels.days = วันที่ย้ายสื่อออกแล้ว

journal.window.backup.copy.offload.labels.device.free = พื้นที่ว่าง

journal.window.backup.copy.offload.labels.device.total = พื้นที่ทั้งหมด

journal.window.backup.copy.offload.labels.floor.gb = พื้นที่ว่างขั้นต่ำ

journal.window.backup.copy.offload.labels.floor.short = ขั้นต่ำ

journal.window.backup.copy.offload.labels.known = นับแล้วถึงตอนนี้

journal.window.backup.copy.offload.labels.last.completed = เสร็จล่าสุด

journal.window.backup.copy.offload.labels.last.offload = ย้ายออกครั้งล่าสุด

journal.window.backup.copy.offload.labels.last.restore = กู้คืนครั้งล่าสุด

journal.window.backup.copy.offload.labels.last.verify = สุ่มตรวจล่าสุด

journal.window.backup.copy.offload.labels.raw.media = สื่อต้นฉบับบนคอมพิวเตอร์ของ journal คุณ

journal.window.backup.copy.offload.labels.under.one.mb = ต่ำกว่า 1 { $slot1 }

journal.window.backup.copy.offload.labels.under.one.mib = ต่ำกว่า 1 { $slot1 }

journal.window.backup.copy.offload.messages.degraded = อ่านบันทึกบางส่วนเกี่ยวกับสิ่งที่อยู่ในข้อมูลสำรองไม่ได้ วันเหล่านี้อาจมีข้อมูลมากกว่าที่แสดง

journal.window.backup.copy.offload.messages.empty.days = ยังไม่มีสื่อที่ย้ายออก

journal.window.backup.copy.offload.messages.incomplete = ไม่มีข้อมูลยอดรวมของสื่อบางส่วน

journal.window.backup.copy.offload.messages.saved = เก็บแล้ว

journal.window.backup.copy.offload.not.ready = เปิดข้อมูลสำรองที่เข้ารหัสและยืนยันคีย์กู้คืนก่อนใช้การย้ายสื่อออกจากเครื่อง

journal.window.backup.copy.offload.paused.enable.note = สำรองข้อมูลต่อเพื่อเปิดการย้ายสื่อออกจากเครื่อง

journal.window.backup.copy.offload.paused.note = พักการย้ายสื่อออกจากเครื่องพร้อมการสำรองข้อมูล สื่อจะยังอยู่บนคอมพิวเตอร์ของ journal คุณจนกว่าคุณจะทำต่อ

journal.window.backup.copy.offload.preparation.checking = กำลังตรวจสอบการเตรียมข้อมูล…

journal.window.backup.copy.offload.preparation.failed = ต้องตรวจสอบการเตรียมข้อมูล ดูผลการย้ายออกล่าสุด

journal.window.backup.copy.offload.preparation.finished = ดูผลการย้ายออกล่าสุดและไฟล์ต้นฉบับที่เสนอให้นำออก

journal.window.backup.copy.offload.preparation.pending = ยังไม่มีผลสุดท้าย ตรวจสอบอีกครั้ง

journal.window.backup.copy.offload.preparation.unavailable = ตอนนี้ยืนยันการเตรียมข้อมูลไม่ได้ ตรวจสอบอีกครั้งก่อนเริ่มงานใหม่

journal.window.backup.copy.offload.prepare.hint = เตรียมสำเนาที่เข้ารหัสเพื่อตรวจทาน เลือกไฟล์ต้นฉบับที่จะนำออกในหน้าไฟล์ต้นฉบับ

journal.window.backup.copy.offload.reason.unavailable = ไม่มีข้อมูลสาเหตุที่นี่

journal.window.backup.copy.offload.restore.reason.labels.archive.unbound = journal ของคุณระบุไม่ได้ว่าไฟล์บางส่วนอยู่ในข้อมูลสำรองชุดใด จึงไม่ได้กู้คืนไฟล์เหล่านั้น

journal.window.backup.copy.offload.restore.reason.labels.auth.failed = คีย์ที่ journal ของคุณใช้เปิดข้อมูลสำรองไม่ได้

journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready = ยังไม่ได้ตั้งค่าข้อมูลสำรอง จึงกู้คืนสิ่งใดจากข้อมูลสำรองไม่ได้

journal.window.backup.copy.offload.restore.reason.labels.failed = การกู้คืนสื่อหยุดก่อนเสร็จ

journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space = คอมพิวเตอร์ของ journal ของคุณต้องมีพื้นที่ว่างเพิ่มก่อนกู้คืนสื่อ

journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded = อ่านบันทึกบางส่วนเกี่ยวกับสิ่งที่อยู่ในข้อมูลสำรองไม่ได้ journal จึงระบุไม่ได้ว่าต้องกู้คืนอะไร

journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed = อ่านสำเนาสื่อที่ journal รุ่นก่อนย้ายออกจากเครื่องไม่ได้ จึงไม่ได้กู้คืน

journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held = ตรวจสอบสื่อที่ journal รุ่นก่อนย้ายออกกับข้อมูลสำรองไม่ได้ จึงไม่ได้กู้คืน

journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed = สำเนาสื่อที่ journal รุ่นก่อนย้ายออกไม่ตรงกับบันทึก จึงไม่ได้กู้คืน

journal.window.backup.copy.offload.restore.reason.labels.locked = journal หรือข้อมูลสำรองของคุณกำลังทำงานอยู่ การกู้คืนสื่อจึงหยุด ลองอีกครั้งในอีกไม่กี่นาที หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore = กู้คืนสื่อเสร็จแล้ว แต่ยังขาดไฟล์หนึ่ง

journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore = ไม่มีข้อมูลให้กู้คืนสำหรับวันนั้น

journal.window.backup.copy.offload.restore.reason.labels.repo.missing = journal ของคุณหาข้อมูลสำรองที่ปลายทางไม่พบ

journal.window.backup.copy.offload.restore.reason.labels.restore.conflict = มีไฟล์อื่นอยู่ในตำแหน่งของสื่อบางส่วน จึงเก็บไฟล์เดิมไว้และไม่ได้กู้คืนสำเนาจากข้อมูลสำรอง

journal.window.backup.copy.offload.restore.reason.labels.restore.held = journal ของคุณดำเนินการกู้คืนสื่อต่อไม่ได้

journal.window.backup.copy.offload.restore.reason.labels.restore.not.published = ครั้งนี้นำสื่อบางส่วนกลับเข้า journal ไม่ได้และไม่ได้ใส่อะไรแทน ลองอีกครั้งภายหลัง

journal.window.backup.copy.offload.restore.reason.labels.segment.missing = ไฟล์ที่บันทึกไว้ซึ่งไฟล์บางส่วนสังกัดอยู่นั้นไม่อยู่ใน journal ของคุณแล้ว จึงไม่ได้กู้คืนไฟล์เหล่านั้น

journal.window.backup.copy.offload.restore.reason.labels.timeout = ข้อมูลสำรองตอบกลับช้าเกินไป การกู้คืนสื่อจึงหยุด

journal.window.backup.copy.offload.restore.reason.labels.verification.failed = สื่อที่กู้คืนไม่ตรงกับเช็กซัมของข้อมูลสำรอง

journal.window.backup.copy.offload.restore.report.dispositions.already.present = อยู่ใน journal ของคุณแล้ว

journal.window.backup.copy.offload.restore.report.dispositions.conflict = เก็บไฟล์เดิมไว้

journal.window.backup.copy.offload.restore.report.dispositions.published = กู้คืนแล้ว

journal.window.backup.copy.offload.restore.report.dispositions.unattempted = ยังไม่ได้ลอง

journal.window.backup.copy.offload.restore.report.dispositions.unverified = ยังไม่ยืนยันผล

journal.window.backup.copy.offload.restore.report.files = ผลการกู้คืนไฟล์

journal.window.backup.copy.offload.restore.report.held = ยังต้องตรวจสอบ

journal.window.backup.copy.offload.result.labels.error = ไม่สำเร็จ

journal.window.backup.copy.offload.result.labels.ok = เสร็จแล้ว

journal.window.backup.copy.offload.result.labels.partial = เสร็จบางส่วน

journal.window.backup.copy.offload.result.labels.skipped = ไม่ได้ทำงาน

journal.window.backup.copy.offload.result.labels.stalled = ทำไม่เสร็จ

journal.window.backup.copy.offload.result.labels.unknown = ไม่มีข้อมูลผลลัพธ์

journal.window.backup.copy.offload.stakes = หลังจากนี้ ข้อมูลสำรองจะเก็บสำเนาของวันเก่าไว้เพียงชุดเดียว หากทำคีย์กู้คืนหาย จะไม่มีใครกู้คืนได้ แม้แต่ { $slot1 }

journal.window.backup.copy.offload.stakes.v2 = การย้ายสื่อออกจากเครื่องจะแสดงไฟล์ต้นฉบับเก่าในหน้าไฟล์ต้นฉบับ คอมพิวเตอร์ของ journal จะยังเก็บทุกอย่างไว้จนกว่าคุณจะอนุมัติที่นั่น หลังจากนั้นสำเนาเดียวจะอยู่ในข้อมูลสำรองที่เข้ารหัส และเปิดได้ด้วยคีย์กู้คืนของคุณเท่านั้น

journal.window.backup.copy.offload.stall.reason.labels.archive.failed = การย้ายสื่อออกจากเครื่องเพิ่มไฟล์ต้นฉบับเก่าไปยังข้อมูลสำรองไม่ได้

journal.window.backup.copy.offload.stall.reason.labels.backup.failing = ต้องสำรองข้อมูลแบบเข้ารหัสสำเร็จเมื่อไม่นานมานี้ก่อนจึงจะย้ายสื่อออกได้

journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready = ต้องตั้งค่าข้อมูลสำรองที่เข้ารหัสให้เสร็จก่อนย้ายสื่อออก

journal.window.backup.copy.offload.stall.reason.labels.confirm.failed = การย้ายสื่อออกจากเครื่องยืนยันสิ่งที่อยู่ในข้อมูลสำรองไม่ได้

journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed = การย้ายสื่อออกจากเครื่องอ่านข้อมูลสำรองไม่ได้

journal.window.backup.copy.offload.stall.reason.labels.locked = การย้ายสื่อออกจากเครื่องกำลังรอให้การดูแลข้อมูลสำรองเสร็จ

journal.window.backup.copy.offload.stall.reason.labels.unexpected.error = มีบางอย่างที่ไม่คาดคิดทำให้การย้ายสื่อออกจากเครื่องหยุดลง

journal.window.backup.copy.offload.stall.reason.labels.verification.failed = การสุ่มตรวจข้อมูลสำรองครั้งล่าสุดไม่สำเร็จ การย้ายสื่อออกจากเครื่องจะรอจนกว่าการสุ่มตรวจจะผ่าน

journal.window.backup.copy.offload.stall.reason.labels.verification.missing = ต้องสุ่มตรวจข้อมูลสำรองให้ผ่านก่อนเริ่มย้ายสื่อออกจากเครื่อง

journal.window.backup.copy.offload.stall.reason.labels.verification.overdue = เลยกำหนดสุ่มตรวจข้อมูลสำรองแล้ว การย้ายสื่อออกจากเครื่องจะรอผลสุ่มตรวจครั้งใหม่

journal.window.backup.copy.offload.stalled.lead = ย้ายออกไม่สำเร็จ

journal.window.backup.copy.offload.title = การย้ายสื่อออกจากเครื่อง

journal.window.backup.copy.offload.unavailable.lead = ตอนนี้อ่านสถานะการย้ายสื่อออกจากเครื่องไม่ได้

journal.window.backup.copy.offload.unsupported = journal นี้ใช้การย้ายสื่อออกจากเครื่องไม่ได้

journal.window.backup.copy.offload.verification.integrity.failed = สำเนาข้อมูลสำรองไม่ผ่านการตรวจความสมบูรณ์และอาจเสียหาย

journal.window.backup.copy.operation.reason.labels.auth.failed = คีย์กู้คืนนี้เปิดข้อมูลสำรองไม่ได้ ตรวจสอบคีย์ก่อน แล้วตรวจสอบรายละเอียดปลายทาง

journal.window.backup.copy.operation.reason.labels.backup.busy = มีงานสำรองข้อมูลอื่นกำลังทำงานอยู่ ลองอีกครั้งในอีกสักครู่

journal.window.backup.copy.operation.reason.labels.backup.not.confirmed = ยืนยันคีย์กู้คืนก่อนเปิดการสำรองข้อมูล

journal.window.backup.copy.operation.reason.labels.backup.only.held = สื่อบางส่วนมีสำเนาอยู่ในข้อมูลสำรองเท่านั้น จึงไม่ได้เปลี่ยนแปลงข้อมูลสำรอง กู้คืนทั้งหมดก่อน แล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.backup.only.unplaced = ข้อมูลสำรองเก็บสำเนาเดียวของสื่อเก่าบางส่วนที่จับคู่กับไฟล์ที่บันทึกไว้ใน journal ไม่ได้ จึงกู้คืนไม่ได้และไม่มีการเปลี่ยนแปลงข้อมูลสำรอง หากย้ายหรือคัดลอก journal ให้นำวันที่ขาดหายกลับมาแล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.backup.operation.failed = ทำรายการนี้ไม่สำเร็จ ลองอีกครั้ง หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.backup.copy.operation.reason.labels.backup.paused = พักการสำรองข้อมูลแล้ว ให้สำรองข้อมูลต่อ แล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.backup.unavailable = เชื่อมต่อกับบริการสำรองข้อมูลไม่ได้ เริ่มบริการแล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.body.rebuild.failed = กู้คืน journal ของคุณแล้ว แต่สร้างประวัติข้อมูลร่างกายจาก journal ไม่ได้ การกู้คืนจึงยังไม่เสร็จ

journal.window.backup.copy.operation.reason.labels.broker.error = ข้อมูลสำรองที่เข้ารหัสไม่ได้ส่งการตั้งค่าที่ใช้ได้กลับมา ลองอีกครั้งในอีกสักครู่

journal.window.backup.copy.operation.reason.labels.broker.unreachable = เชื่อมต่อกับข้อมูลสำรองที่เข้ารหัสไม่ได้ ตรวจสอบการเชื่อมต่อ แล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.cleanup.pending = ยืนยันไม่ได้ว่างานสำรองข้อมูลหยุดแล้ว การดำเนินการอื่นกับข้อมูลสำรองกำลังรอ

journal.window.backup.copy.operation.reason.labels.destination.unsupported = การตั้งค่าข้อมูลสำรองไม่ครบ journal จึงเชื่อมต่อไม่ได้ และไม่มีการเปลี่ยนแปลงข้อมูลสำรอง ให้ขอความช่วยเหลือสำหรับปัญหานี้

journal.window.backup.copy.operation.reason.labels.expired = การอนุมัติใช้เวลานานเกินไป ลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.failed = ทำรายการนี้ไม่สำเร็จ ลองอีกครั้ง หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive = เปิดข้อมูลสำรองที่เข้ารหัสในหน้าบริการ แล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.incomplete = ดำเนินการกับข้อมูลสำรองไม่เสร็จ คุณลองอีกครั้งได้

journal.window.backup.copy.operation.reason.labels.integrity.failed = กู้คืน journal ของคุณแล้ว แต่สำเนาข้อมูลสำรองไม่ผ่านการตรวจสอบความสมบูรณ์และอาจเสียหาย

journal.window.backup.copy.operation.reason.labels.integrity.unverified = กู้คืน journal ของคุณแล้ว แต่การตรวจสอบภายหลังยืนยันไม่ได้ว่าข้อมูลสำรองสมบูรณ์ดี

journal.window.backup.copy.operation.reason.labels.invalid.config.value = ใช้จำนวนเต็มตั้งแต่ 0 ขึ้นไป แล้วบันทึกอีกครั้ง

journal.window.backup.copy.operation.reason.labels.invalid.key = คีย์กู้คืนนี้เปิดข้อมูลสำรองไม่ได้ ป้อนคีย์จากสำเนาที่บันทึกไว้อีกครั้ง

journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state = ทำขั้นตอนการตั้งค่าข้อมูลสำรองปัจจุบันให้เสร็จ แล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.invalid.request.value = ตรวจสอบรายละเอียดปลายทางแล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.locked = ปลายทางกำลังใช้งานอยู่ ลองอีกครั้งในอีกสักครู่

journal.window.backup.copy.operation.reason.labels.malformed = อ่านการตอบกลับไม่ได้ อัปเดต journal ของคุณ แล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.missing.required.field = กรอกช่องที่ต้องกรอก แล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.network.error = เชื่อมต่อกับหน้าบริการไม่ได้ ตรวจสอบการเชื่อมต่อ แล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.offload.record.unavailable = บันทึกว่าย้ายสื่อใดไปเก็บในข้อมูลสำรองหายไปหรืออ่านไม่ได้ จึงไม่มีการเปลี่ยนแปลงข้อมูลสำรอง หากย้ายหรือคัดลอก journal ให้นำโฟลเดอร์ health กลับมาก่อน แล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch = ข้อมูลที่ป้อนไม่ตรงกับคีย์กู้คืน ป้อนคีย์จากสำเนาที่บันทึกไว้อีกครั้ง

journal.window.backup.copy.operation.reason.labels.repo.missing = ไม่พบที่เก็บข้อมูลสำรองที่ปลายทางนั้น

journal.window.backup.copy.operation.reason.labels.repository.unsupported = ที่เก็บต้องขึ้นต้นด้วย { $slot1 } หรือ { $slot2 } ให้ตรงกับประเภทพื้นที่จัดเก็บที่เลือก (เช่น { $slot3 } หรือ { $slot4 })

journal.window.backup.copy.operation.reason.labels.restore.prepare.expired = การอนุมัติใช้เวลานานเกินไป ลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid = อ่านรายการข้อมูลสำรองไม่ได้ หรือไม่มีข้อมูลสำรองนั้นอยู่ในรายการแล้ว ลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous = มีข้อมูลสำรองที่ตรงกันมากกว่า 1 รายการ จึงไม่ได้กู้คืนรายการใด ลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.storage.unreached = การปิดและลบข้อมูลสำรองหยุดลง และการลองครั้งนี้ไม่ได้ลบสิ่งใด ลองอีกครั้ง และหากยังหยุดอีก ให้ตรวจสอบการเชื่อมต่อและพื้นที่จัดเก็บของข้อมูลสำรอง

journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable = ใช้งานโปรแกรมสำรองข้อมูลที่มากับ journal ไม่ได้ จึงไม่มีการเปลี่ยนแปลงข้อมูลสำรอง ให้เริ่มคอมพิวเตอร์ของ journal ของคุณใหม่แล้วลองอีกครั้ง หากไม่ช่วย ให้ติดตั้ง journal ใหม่

journal.window.backup.copy.operation.reason.labels.timeout = ปลายทางตอบกลับช้าเกินไป ลองอีกครั้งในอีกสักครู่

journal.window.backup.copy.phase.labels.cleanup.pending = ต้องตรวจสอบข้อมูลสำรอง

journal.window.backup.copy.phase.labels.degraded = กู้คืนแล้ว แต่ยังไม่ได้ตรวจสอบ

journal.window.backup.copy.phase.labels.done = เสร็จแล้ว

journal.window.backup.copy.phase.labels.empty = ยังไม่ได้ตั้งค่า

journal.window.backup.copy.phase.labels.error = ทำไม่เสร็จ

journal.window.backup.copy.phase.labels.loading = กำลังโหลด…

journal.window.backup.copy.phase.labels.refused = ยังกู้คืนไม่ได้

journal.window.backup.copy.phase.labels.restoring = กำลังกู้คืน journal ของคุณ…

journal.window.backup.copy.phase.labels.rotating = กำลังสร้างคีย์กู้คืนใหม่…

journal.window.backup.copy.phase.labels.setting.up = กำลังตั้งค่าข้อมูลสำรองของคุณ…

journal.window.backup.copy.phase.labels.tearing.down = กำลังตรวจสอบก่อนปิด…

journal.window.backup.copy.restore.expectation = การกู้คืนข้อมูลจำนวนมากอาจใช้เวลาสักพัก คุณเปิดหน้านี้ทิ้งไว้ได้ขณะกู้คืน

journal.window.backup.copy.restore.hosted.byo.desc = พื้นที่จัดเก็บของคุณเอง ใช้ข้อมูลยืนยันตัวตนที่คุณให้เพื่อเข้าถึง

journal.window.backup.copy.restore.hosted.choose.lane = สำเนาที่เข้ารหัสที่คุณจะกู้คืนอยู่ที่ไหน?

journal.window.backup.copy.restore.hosted.errors.auth.failed = คีย์กู้คืนนี้เปิดข้อมูลสำรองไม่ได้ ตรวจสอบคีย์ แล้วลองลงชื่อเข้าใช้อีกครั้ง

journal.window.backup.copy.restore.hosted.errors.cancelled = ยกเลิกการกู้คืนแล้ว คุณลองอีกครั้งได้

journal.window.backup.copy.restore.hosted.key.label = คีย์กู้คืนของคุณ

journal.window.backup.copy.restore.hosted.key.reassurance = journal นี้ใช้คีย์ของคุณและจะไม่ส่งไปยัง { $slot1 }

journal.window.backup.copy.restore.hosted.operated.desc = พื้นที่จัดเก็บที่ { $slot1 } ดูแล เข้าถึงผ่านหน้าบริการ

journal.window.backup.copy.restore.hosted.popup.preflight.failed = หน้าต่างลงชื่อเข้าใช้ไม่เปิดขึ้น ลองอีกครั้งและตรวจสอบว่าเบราว์เซอร์บล็อกหน้าต่างหรือไม่

journal.window.backup.copy.restore.hosted.primary = ลงชื่อเข้าใช้เพื่อกู้คืน →

journal.window.backup.copy.restore.hosted.state.b = กำลังรอให้คุณอนุมัติการกู้คืนในหน้าบริการ…

journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired = { $slot1 } ลบสำเนานั้นเมื่อครบ 30 วันหลังจากการสำรองข้อมูลที่เข้ารหัสหยุดลง

journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup = { $slot1 } ไม่มีสำเนาที่เข้ารหัสสำหรับข้อมูลการลงชื่อเข้าใช้ที่คุณใช้

journal.window.backup.copy.restore.hosted.status.retryable = เกิดข้อผิดพลาด คุณลองอีกครั้งได้

journal.window.backup.copy.service.name = ข้อมูลสำรองที่เข้ารหัส

journal.window.backup.copy.status.last.backup.never.run = ยังไม่มีบันทึกการสำรองที่เสร็จแล้วบนคอมพิวเตอร์ของ journal ของคุณ

journal.window.backup.detail.bin.directory = ไฟล์ปฏิบัติการปัจจุบันไม่ได้อยู่ในไดเรกทอรี { $bin_directory }

journal.window.backup.detail.bin.parent = ไฟล์ที่เรียกใช้อยู่ไม่มีไดเรกทอรีแม่

journal.window.backup.detail.package.root = ไม่พบไดเรกทอรีรากของแพ็กเกจ

journal.window.backup.detail.path.line.break = พาธ journal มีการขึ้นบรรทัดใหม่

journal.window.backup.erasure.paused.count = { $things_quantity ->
       *[other] รายการที่ลบถาวรแล้ว { $things } รายการกำลังรอให้นำออกจากข้อมูลสำรองเมื่อคุณสำรองข้อมูลต่อ
    }

journal.window.backup.erasure.running.count = { $things_quantity ->
       *[other] กำลังนำรายการที่ลบถาวรแล้ว { $things } รายการออกจากข้อมูลสำรอง…
    }

journal.window.backup.link.label.backup.details.in.health = รายละเอียดการสำรองข้อมูลในสถานะระบบ →

journal.window.backup.link.label.backup.details.in.status = รายละเอียดการสำรองข้อมูลในสถานะ →

journal.window.backup.link.label.open.export = เปิดหน้าส่งออก

journal.window.backup.notice.failure.auth.failed = คีย์ของ journal เปิดข้อมูลสำรองที่ปลายทางไม่ได้ เปิดหน้าสำรองข้อมูลเพื่อตรวจสอบ

journal.window.backup.notice.failure.binding.invalid = การเชื่อมโยง journal กับข้อมูลสำรองที่เข้ารหัสถูกปฏิเสธ เปิดหน้าสำรองข้อมูลเพื่อดูรายละเอียด

journal.window.backup.notice.failure.broker.unreachable = เชื่อมต่อกับข้อมูลสำรองที่เข้ารหัสไม่ได้ เปิดหน้าสำรองข้อมูลเพื่อดูรายละเอียด

journal.window.backup.notice.failure.hosted.entitlement.inactive = ยังไม่ได้เปิดข้อมูลสำรองที่เข้ารหัสในหน้าบริการ เปิดหน้าสำรองข้อมูลเพื่อดูรายละเอียด

journal.window.backup.notice.failure.locked = ปลายทางกำลังดูแลข้อมูลสำรองอยู่ เปิดหน้าสำรองข้อมูลเพื่อดูรายละเอียด

journal.window.backup.notice.failure.rclone.unavailable = ส่วนที่จำเป็นต่อการสำรองข้อมูลที่เข้ารหัสหายไปจากที่ที่ journal ทำงาน เปิดหน้าสำรองข้อมูลเพื่อดูรายละเอียด

journal.window.backup.notice.failure.repo.missing = ไม่พบข้อมูลสำรองที่ปลายทาง เปิดหน้าสำรองข้อมูลเพื่อตรวจสอบ

journal.window.backup.notice.failure.repository.unsupported = ที่เก็บในการตั้งค่าข้อมูลสำรองไม่ตรงกับพื้นที่จัดเก็บ เปิดหน้าสำรองข้อมูลเพื่อเปลี่ยน

journal.window.backup.notice.failure.restic.unavailable = สำรองข้อมูลแบบเข้ารหัสในที่ที่ journal ทำงานไม่ได้ เปิดหน้าสำรองข้อมูลเพื่อดูรายละเอียด

journal.window.backup.notice.failure.timeout = หมดเวลารอการดำเนินการครั้งล่าสุด เปิดหน้าสำรองข้อมูลเพื่อดูรายละเอียด

journal.window.backup.notice.failure.unknown = การดำเนินการครั้งล่าสุดหยุดเพราะข้อผิดพลาด เปิดหน้าสำรองข้อมูลเพื่อดูรายละเอียด

journal.window.backup.notice.recovery.complete = การสำรองข้อมูลครั้งล่าสุดเสร็จแล้ว เปิดหน้าสำรองข้อมูลเพื่อดูรายละเอียด

journal.window.backup.notice.recovery.incomplete = การสำรองข้อมูลครั้งล่าสุดเสร็จแล้ว แต่อ่าน journal บางส่วนไม่ได้ เปิดหน้าสำรองข้อมูลเพื่อดูรายละเอียด

journal.window.backup.notice.title.cleared = การสำรองข้อมูลทำงานแล้ว

journal.window.backup.notice.title.raised = การสำรองข้อมูลไม่สำเร็จหลายครั้ง

journal.window.backup.offload.capacity.suggested = แนะนำ: { $suggested_size }

journal.window.backup.offload.days.show.all = { $days_quantity ->
       *[other] แสดงทั้งหมด { $days } วัน
    }

journal.window.backup.offload.restore.capacity.expectation = กำลังกู้คืน { $restore_size } จากข้อมูลสำรอง การกู้คืนข้อมูลจำนวนมากอาจใช้เวลาสักพัก

journal.window.backup.offload.restore.day.accessible.name = กู้คืนวันนั้น: { $day }

journal.window.backup.offload.restore.effects = { $files_quantity ->
   *[other] ไฟล์ที่กู้คืนแล้ว: { $files } · เพิ่มลงในคอมพิวเตอร์ของ journal ของคุณ: { $size }
    }

journal.window.backup.response.backup.refusal.a.backup.can.t.start.because = เริ่มสำรองข้อมูลไม่ได้เพราะบริการเบื้องหลังของ journal ไม่ทำงาน ให้เริ่มคอมพิวเตอร์ของ journal ของคุณใหม่แล้วลองอีกครั้ง หากยังเป็นอยู่ ให้ขอความช่วยเหลือ

journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set = ตั้งค่าข้อมูลสำรองที่นั่นไม่ได้ ไม่ได้บันทึกอะไร

journal.window.backup.response.backup.refusal.a.required.field.is.missing = ขาดช่องที่จำเป็น

journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on = ต้องยืนยันคีย์กู้คืนก่อนเปิดการสำรองข้อมูล

journal.window.backup.response.backup.refusal.detail.backup.is.disabled = ปิดใช้งานการสำรองข้อมูลแล้ว

journal.window.backup.response.backup.refusal.detail.backup.is.off = ปิดการสำรองข้อมูลอยู่

journal.window.backup.response.backup.refusal.detail.backup.is.paused = พักการสำรองข้อมูลแล้ว

journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing = ไม่พบคีย์สำรองข้อมูล

journal.window.backup.response.backup.refusal.detail.configure.a.destination.first = ตั้งค่าปลายทางก่อน

journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to = การสำรองข้อมูลบนระบบที่โฮสต์ไม่มีปลายทางให้เปลี่ยน

journal.window.backup.response.backup.refusal.detail.invalid.region = ภูมิภาคไม่ถูกต้อง

journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on = journal นี้ใช้การย้ายสื่อออกจากเครื่องไม่ได้

journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet = ยังไม่มีคีย์กู้คืน

journal.window.backup.response.backup.refusal.detail.nothing.was.saved = ไม่ได้บันทึกอะไร

journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on = ยังไม่ได้เปิดการสำรองข้อมูลไปยังพื้นที่จัดเก็บของคุณเอง

journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend = ที่เก็บต้องขึ้นต้นด้วยชื่อประเภทพื้นที่จัดเก็บ

journal.window.backup.response.backup.refusal.detail.unsupported.backend = ไม่รองรับพื้นที่จัดเก็บประเภทนี้

journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t = มีค่าหนึ่งที่ใช้ไม่ได้

journal.window.backup.response.backup.refusal.restore.couldn.t.start = เริ่มกู้คืนไม่ได้

journal.window.backup.response.backup.refusal.that.action.isn.t.available.in = ทำรายการนั้นไม่ได้ในสถานะปัจจุบัน

journal.window.backup.response.backup.refusal.that.day.couldn.t.be.used = ใช้วันนั้นไม่ได้

journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery = ข้อมูลที่ป้อนไม่ตรงกับคีย์กู้คืน

journal.window.backup.response.backup.refusal.that.request.didn.t.finish = ดำเนินการตามคำขอนั้นไม่เสร็จ

journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm = นั่นเป็นที่เก็บอื่น ยืนยันการเปลี่ยนแปลงเพื่อใช้ที่เก็บนั้น

journal.window.backup.response.backup.refusal.that.s.already.your.destination = คุณใช้ปลายทางนี้อยู่แล้ว

journal.window.backup.response.backup.refusal.that.setting.couldn.t.be.saved = บันทึกการตั้งค่านั้นไม่ได้เพราะมีค่าหนึ่งไม่ถูกต้อง

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.couldn = เตรียมกู้คืนจากข้อมูลสำรองที่เข้ารหัสไม่ได้

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.didn = กู้คืนจากข้อมูลสำรองที่เข้ารหัสไม่เสร็จ

journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted = journal นี้เชื่อมโยงกับข้อมูลสำรองที่เข้ารหัสซึ่งดำเนินการโดย sol pbc แล้ว

journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open = คีย์ของ journal นี้เปิดข้อมูลสำรองที่นั่นไม่ได้

journal.window.backup.response.destination.result.message.backup.destination.is.reachable.and.needs = เชื่อมต่อกับปลายทางข้อมูลสำรองได้ แต่ต้องตั้งค่า

journal.window.backup.response.destination.result.message.backup.repository.is.reachable = เชื่อมต่อกับที่เก็บข้อมูลสำรองได้

journal.window.backup.response.destination.result.message.could.not.reach.the.backup.destination = เชื่อมต่อกับปลายทางข้อมูลสำรองไม่ได้

journal.window.backup.response.destination.result.message.repository.is.locked.try.again.shortly = ที่เก็บถูกล็อก ลองอีกครั้งในอีกสักครู่

journal.window.backup.response.destination.result.message.repository.password.was.rejected = รหัสผ่านของที่เก็บถูกปฏิเสธ

journal.window.backup.response.destination.result.message.the.destination.rejected.the.credentials = ปลายทางปฏิเสธข้อมูลยืนยันตัวตน

journal.window.backup.response.destination.result.message.these.credentials.can.t.open.a = ข้อมูลยืนยันตัวตนนี้เปิดบักเก็ตชื่อนั้นไม่ได้

journal.window.backup.response.detail.missing.field = ขาด{ $slot1 }{ $name }

journal.window.backup.response.detail.missing.request.body = ไม่มีเนื้อหาคำขอ

journal.window.backup.response.hosted.restore.handoff.refusal.detail.a.hosted.restore.handoff.is.already = กำลังเตรียมส่งต่อการกู้คืนจากระบบที่โฮสต์อยู่แล้ว

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.has = สิทธิ์ส่งต่อการกู้คืนจากระบบที่โฮสต์หมดอายุแล้ว

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.is = สิทธิ์ส่งต่อการกู้คืนจากระบบที่โฮสต์ไม่ถูกต้อง

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.is.not = การส่งต่อการกู้คืนจากระบบที่โฮสต์ยังไม่พร้อมสำหรับขั้นตอนนี้

journal.window.backup.response.hosted.restore.handoff.refusal.detail.the.hosted.restore.handoff.is.no = การส่งต่อการกู้คืนจากระบบที่โฮสต์รายการนี้ไม่ใช่รายการปัจจุบันแล้ว

journal.window.backup.response.offload.change.partial = เปลี่ยนการตั้งค่าการย้ายสื่อออกจากเครื่องไม่เสร็จ โหลดใหม่ก่อนลองอีกครั้ง

journal.window.backup.response.pause.message = พักการสำรองข้อมูลแล้ว ให้สำรองข้อมูลต่อก่อน

journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted = บักเก็ต B2 ของคุณเพียงซ่อนไฟล์ที่ลบ เว้นแต่มีกฎวงจรชีวิตสำหรับทั้งบักเก็ตที่นำไฟล์ออก สำเนาข้อมูลสำรองจึงยังอยู่จนกว่าคุณจะเพิ่มกฎหรือลบสำเนาเอง

journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against = บักเก็ตล็อกไฟล์เพื่อป้องกันการลบได้ สำเนาข้อมูลสำรองจึงยังอยู่จนกว่าล็อกจะสิ้นสุดและคุณลบไฟล์รุ่นเหล่านั้น หรือกฎของผู้ให้บริการนำออก

journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether = journal ของคุณตรวจสอบไม่ได้ว่าพื้นที่จัดเก็บเก็บไฟล์ที่ลบไว้หรือไม่ ตรวจสอบการเก็บรุ่นไฟล์ กฎวงจรชีวิต และการล็อกของบักเก็ตเพื่อให้แน่ใจว่าข้อมูลสำรองถูกลบแล้ว

journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of = พื้นที่จัดเก็บเก็บรุ่นก่อนหน้าของไฟล์ที่ลบ สำเนาข้อมูลสำรองจึงยังอยู่ในบักเก็ตจนกว่าคุณจะลบรุ่นเหล่านั้นหรือกฎของผู้ให้บริการนำออก

journal.window.backup.response.tool.manifest.invalid = การติดตั้ง journal เสียหายบางส่วน ติดตั้ง journal ใหม่

journal.window.backup.response.tool.manifest.missing = การติดตั้ง journal ขาดหายบางส่วน ติดตั้ง journal ใหม่

journal.window.backup.response.tool.member.unreadable = อ่านบางส่วนของการติดตั้ง journal ไม่ได้ หากยังเกิดขึ้นอีก ให้ติดตั้ง journal ใหม่

journal.window.backup.response.tool.package.mismatch = การติดตั้ง journal ไม่ตรงกัน หากเพิ่งอัปเดต ให้เริ่ม journal ใหม่ หากไม่ได้เพิ่งอัปเดต ให้ติดตั้งใหม่

journal.window.backup.response.tool.restart.update = เริ่ม journal ใหม่เพื่อให้อัปเดตเสร็จสมบูรณ์

journal.window.backup.response.tool.screen.ocr.unavailable = การอ่านข้อความบนหน้าจอใช้ไม่ได้บนคอมพิวเตอร์เครื่องนี้

journal.window.backup.response.tool.unsafe.path = การติดตั้ง journal บางส่วนผิดปกติ ติดตั้ง journal ใหม่

journal.window.backup.response.tool.unsupported.location = journal ชุดนี้ไม่ได้ทำงานจากแพ็กเกจที่ติดตั้ง จึงตรวจไฟล์ไม่ได้

journal.window.backup.response.tool.wrong.product = สิ่งที่ติดตั้งที่นี่ไม่ใช่ journal ติดตั้ง journal ใหม่

journal.window.backup.response.tool.wrong.target = journal ของคุณสร้างมาสำหรับคอมพิวเตอร์ชนิดอื่น ติดตั้งรุ่นสำหรับเครื่องนี้

journal.window.backup.status.activity.active.label = { $operation_kind ->
    [setup] กำลังตั้งค่าการสำรองข้อมูล
    [rotate] กำลังเปลี่ยนคีย์กู้คืน
    [stop] กำลังปิดการสำรองข้อมูล
    [restore] กำลังกู้คืน
    [prepare] กำลังเตรียมสำเนา
   *[approve] กำลังอนุมัติไฟล์เก็บถาวร
    }

journal.window.backup.status.activity.active.sentence = { $operation_kind ->
    [setup] กำลังตั้งค่าการสำรองข้อมูล
    [rotate] กำลังเปลี่ยนคีย์กู้คืน
    [stop] กำลังปิดการสำรองข้อมูล
    [restore] กำลังกู้คืน
    [prepare] กำลังเตรียมสำเนา
   *[approve] กำลังอนุมัติไฟล์เก็บถาวร
    }

journal.window.backup.status.activity.cancelled.label = { $operation_kind ->
    [setup] ยกเลิกการตั้งค่าการสำรองข้อมูลแล้ว
    [rotate] ยกเลิกการเปลี่ยนคีย์กู้คืนแล้ว
    [stop] ยกเลิกการปิดการสำรองข้อมูลแล้ว
    [restore] ยกเลิกการกู้คืนแล้ว
    [prepare] ยกเลิกการเตรียมสำเนาแล้ว
   *[approve] ยกเลิกการอนุมัติไฟล์เก็บถาวรแล้ว
    }

journal.window.backup.status.activity.cancelled.sentence = { $operation_kind ->
    [setup] ยกเลิกการตั้งค่าการสำรองข้อมูลแล้ว
    [rotate] ยกเลิกการเปลี่ยนคีย์กู้คืนแล้ว
    [stop] ยกเลิกการปิดการสำรองข้อมูลแล้ว
    [restore] ยกเลิกการกู้คืนแล้ว
    [prepare] ยกเลิกการเตรียมสำเนาแล้ว
   *[approve] ยกเลิกการอนุมัติไฟล์เก็บถาวรแล้ว
    }

journal.window.backup.status.activity.cancelling.label = { $operation_kind ->
    [setup] กำลังยกเลิกการตั้งค่าการสำรองข้อมูล
    [rotate] กำลังยกเลิกการเปลี่ยนคีย์กู้คืน
    [stop] กำลังยกเลิกการปิดการสำรองข้อมูล
    [restore] กำลังยกเลิกการกู้คืน
    [prepare] กำลังยกเลิกการเตรียมสำเนา
   *[approve] กำลังยกเลิกการอนุมัติไฟล์เก็บถาวร
    }

journal.window.backup.status.activity.cancelling.sentence = { $operation_kind ->
    [setup] กำลังยกเลิกการตั้งค่าการสำรองข้อมูล
    [rotate] กำลังยกเลิกการเปลี่ยนคีย์กู้คืน
    [stop] กำลังยกเลิกการปิดการสำรองข้อมูล
    [restore] กำลังยกเลิกการกู้คืน
    [prepare] กำลังยกเลิกการเตรียมสำเนา
   *[approve] กำลังยกเลิกการอนุมัติไฟล์เก็บถาวร
    }

journal.window.backup.status.activity.cleanup.label = { $operation_kind ->
    [setup] ตั้งค่าการสำรองข้อมูล: รอการล้างข้อมูล
    [rotate] เปลี่ยนคีย์กู้คืน: รอการล้างข้อมูล
    [stop] ปิดการสำรองข้อมูล: รอการล้างข้อมูล
    [restore] กู้คืน: รอการล้างข้อมูล
    [prepare] เตรียมสำเนา: รอการล้างข้อมูล
   *[approve] อนุมัติไฟล์เก็บถาวร: รอการล้างข้อมูล
    }

journal.window.backup.status.activity.cleanup.sentence = { $operation_kind ->
    [setup] ตั้งค่าการสำรองข้อมูล: รอการล้างข้อมูล
    [rotate] เปลี่ยนคีย์กู้คืน: รอการล้างข้อมูล
    [stop] ปิดการสำรองข้อมูล: รอการล้างข้อมูล
    [restore] กู้คืน: รอการล้างข้อมูล
    [prepare] เตรียมสำเนา: รอการล้างข้อมูล
   *[approve] อนุมัติไฟล์เก็บถาวร: รอการล้างข้อมูล
    }

journal.window.backup.status.activity.completed.label = { $operation_kind ->
    [setup] ตั้งค่าการสำรองข้อมูลเสร็จแล้ว
    [rotate] เปลี่ยนคีย์กู้คืนเสร็จแล้ว
    [stop] ปิดการสำรองข้อมูลเสร็จแล้ว
    [restore] กู้คืนเสร็จแล้ว
    [prepare] เตรียมสำเนาเสร็จแล้ว
   *[approve] อนุมัติไฟล์เก็บถาวรเสร็จแล้ว
    }

journal.window.backup.status.activity.degraded.label = { $operation_kind ->
    [setup] ตั้งค่าการสำรองข้อมูลเสร็จแล้ว แต่พบปัญหา
    [rotate] เปลี่ยนคีย์กู้คืนเสร็จแล้ว แต่พบปัญหา
    [stop] ปิดการสำรองข้อมูลเสร็จแล้ว แต่พบปัญหา
    [restore] กู้คืนเสร็จแล้ว แต่พบปัญหา
    [prepare] เตรียมสำเนาเสร็จแล้ว แต่พบปัญหา
   *[approve] อนุมัติไฟล์เก็บถาวรเสร็จแล้ว แต่พบปัญหา
    }

journal.window.backup.status.activity.degraded.sentence = { $operation_kind ->
    [setup] ตั้งค่าการสำรองข้อมูลเสร็จแล้ว แต่พบปัญหา
    [rotate] เปลี่ยนคีย์กู้คืนเสร็จแล้ว แต่พบปัญหา
    [stop] ปิดการสำรองข้อมูลเสร็จแล้ว แต่พบปัญหา
    [restore] กู้คืนเสร็จแล้ว แต่พบปัญหา
    [prepare] เตรียมสำเนาเสร็จแล้ว แต่พบปัญหา
   *[approve] อนุมัติไฟล์เก็บถาวรเสร็จแล้ว แต่พบปัญหา
    }

journal.window.backup.status.activity.failed.label = { $operation_kind ->
    [setup] ตั้งค่าการสำรองข้อมูลไม่เสร็จ
    [rotate] เปลี่ยนคีย์กู้คืนไม่เสร็จ
    [stop] ปิดการสำรองข้อมูลไม่เสร็จ
    [restore] กู้คืนไม่เสร็จ
    [prepare] เตรียมสำเนาไม่เสร็จ
   *[approve] อนุมัติไฟล์เก็บถาวรไม่เสร็จ
    }

journal.window.backup.status.activity.failed.sentence = { $operation_kind ->
    [setup] ตั้งค่าการสำรองข้อมูลไม่เสร็จ
    [rotate] เปลี่ยนคีย์กู้คืนไม่เสร็จ
    [stop] ปิดการสำรองข้อมูลไม่เสร็จ
    [restore] กู้คืนไม่เสร็จ
    [prepare] เตรียมสำเนาไม่เสร็จ
   *[approve] อนุมัติไฟล์เก็บถาวรไม่เสร็จ
    }

journal.window.backup.status.activity.refused.label = { $operation_kind ->
    [setup] เริ่มตั้งค่าการสำรองข้อมูลไม่ได้
    [rotate] เริ่มเปลี่ยนคีย์กู้คืนไม่ได้
    [stop] เริ่มปิดการสำรองข้อมูลไม่ได้
    [restore] เริ่มกู้คืนไม่ได้
    [prepare] เริ่มเตรียมสำเนาไม่ได้
   *[approve] เริ่มอนุมัติไฟล์เก็บถาวรไม่ได้
    }

journal.window.backup.status.activity.refused.sentence = { $operation_kind ->
    [setup] เริ่มตั้งค่าการสำรองข้อมูลไม่ได้
    [rotate] เริ่มเปลี่ยนคีย์กู้คืนไม่ได้
    [stop] เริ่มปิดการสำรองข้อมูลไม่ได้
    [restore] เริ่มกู้คืนไม่ได้
    [prepare] เริ่มเตรียมสำเนาไม่ได้
   *[approve] เริ่มอนุมัติไฟล์เก็บถาวรไม่ได้
    }

journal.window.backup.status.activity.subscription.label = { $operation_kind ->
    [setup] ตั้งค่าการสำรองข้อมูล: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
    [rotate] เปลี่ยนคีย์กู้คืน: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
    [stop] ปิดการสำรองข้อมูล: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
    [restore] กู้คืน: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
    [prepare] เตรียมสำเนา: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
   *[approve] อนุมัติไฟล์เก็บถาวร: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
    }

journal.window.backup.status.activity.subscription.sentence = { $operation_kind ->
    [setup] ตั้งค่าการสำรองข้อมูล: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
    [rotate] เปลี่ยนคีย์กู้คืน: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
    [stop] ปิดการสำรองข้อมูล: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
    [restore] กู้คืน: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
    [prepare] เตรียมสำเนา: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
   *[approve] อนุมัติไฟล์เก็บถาวร: รอให้ดำเนินการต่อจนเสร็จในหน้าบริการ
    }

journal.window.backup.status.attempt.earlier.setup = การสำรองข้อมูลครั้งล่าสุดที่บันทึกไว้ใช้ปลายทางหรือข้อมูลยืนยันตัวตนชุดอื่น

journal.window.backup.status.backup.off = ปิดการสำรองข้อมูลอยู่

journal.window.backup.status.backup.off.superseded = ปิดการสำรองข้อมูลอยู่ journal ของคุณอีกชุดรับหน้าที่สำรองข้อมูลแบบเข้ารหัสแล้ว

journal.window.backup.status.check.result.date.known.label = { $outcome ->
    [completed] เสร็จแล้ว · { $recorded_at }
    [failed] ไม่สำเร็จ · { $recorded_at }
    [never-recorded] ไม่มีประวัติการทำงานจนเสร็จ · { $recorded_at }
   *[could-not-run] เริ่มไม่ได้ · { $recorded_at }
    }

journal.window.backup.status.check.result.date.known.sentence = { $outcome ->
    [completed] เสร็จแล้ว · { $recorded_at }
    [failed] ไม่สำเร็จ · { $recorded_at }
    [never-recorded] ไม่มีประวัติการทำงานจนเสร็จ · { $recorded_at }
   *[could-not-run] เริ่มไม่ได้ · { $recorded_at }
    }

journal.window.backup.status.check.result.date.unknown.label = { $outcome ->
    [completed] เสร็จแล้ว ไม่ทราบวันที่
    [failed] ไม่สำเร็จ ไม่ทราบวันที่
    [never-recorded] ไม่มีประวัติการทำงานจนเสร็จ ไม่ทราบวันที่
   *[could-not-run] เริ่มไม่ได้ ไม่ทราบวันที่
    }

journal.window.backup.status.check.result.date.unknown.sentence = { $outcome ->
    [completed] เสร็จแล้ว ไม่ทราบวันที่
    [failed] ไม่สำเร็จ ไม่ทราบวันที่
    [never-recorded] ไม่มีประวัติการทำงานจนเสร็จ ไม่ทราบวันที่
   *[could-not-run] เริ่มไม่ได้ ไม่ทราบวันที่
    }

journal.window.backup.status.copy.setup = { $state ->
    [current] สำเนานี้ใช้ปลายทางและข้อมูลยืนยันตัวตนสำหรับสำรองข้อมูลชุดปัจจุบัน
    [earlier] สำเนานี้ใช้ปลายทางหรือข้อมูลยืนยันตัวตนสำหรับสำรองข้อมูลชุดอื่น
   *[unknown] journal ระบุไม่ได้ว่าสำเนานี้ใช้ปลายทางและข้อมูลยืนยันตัวตนชุดปัจจุบันหรือไม่
    }

journal.window.backup.status.fact.last.check = การสุ่มตรวจครั้งล่าสุด

journal.window.backup.status.fact.last.success = สำเนาล่าสุดที่สำรองสำเร็จ

journal.window.backup.status.fact.latest.attempt = การดำเนินการครั้งล่าสุด

journal.window.backup.status.fact.name = การสำรองข้อมูล

journal.window.backup.status.fact.off = ปิด

journal.window.backup.status.fact.on = เปิด

journal.window.backup.status.fact.operation = การดำเนินการ

journal.window.backup.status.last.attempt.completed.date = การสำรองข้อมูลครั้งล่าสุดเสร็จเมื่อ { $completed_at }

journal.window.backup.status.outcome.unknown = ไม่ทราบ

journal.window.backup.status.paused.label.date = คุณพักไว้เมื่อ { $paused_at }

journal.window.backup.status.paused.on.date = คุณพักการสำรองข้อมูลเมื่อ { $paused_at }

journal.window.backup.status.schedule.configuration = { $state ->
    [scheduled] ตั้งเวลาสำรองข้อมูลอัตโนมัติไว้แล้ว
    [off] ไม่ได้ตั้งเวลาสำรองข้อมูลอัตโนมัติ
   *[unknown] ไม่ทราบกำหนดการสำรองข้อมูลอัตโนมัติ
    }

journal.window.backup.status.visible.text.technical.details = รายละเอียดทางเทคนิค

journal.window.backup.status.window.explanation.another.copy.of.your.journal.took = journal ของคุณอีกชุดรับหน้าที่สำรองข้อมูลแบบเข้ารหัสแล้ว

journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt = เปิดการสำรองข้อมูลอยู่ ไม่ทราบผลการสำรองข้อมูลครั้งล่าสุด

journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now = ตอนนี้ไม่มีข้อมูลสถานะการสำรองข้อมูล

journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage = ข้อมูลสำรองที่เข้ารหัสเชื่อมต่อกับพื้นที่จัดเก็บจากคอมพิวเตอร์ของ journal ของคุณไม่ได้

journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on = สำรองข้อมูลแบบเข้ารหัสบนคอมพิวเตอร์ของ journal ของคุณไม่ได้

journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached = เชื่อมต่อกับข้อมูลสำรองที่เข้ารหัสไม่ได้

journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable = journal ของคุณรับการตั้งค่าที่จำเป็นสำหรับการสำรองข้อมูลไม่ได้

journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on = ยังไม่ได้เปิดข้อมูลสำรองที่เข้ารหัสในหน้าบริการ

journal.window.backup.status.window.explanation.it.ran.out.of.time = หมดเวลารอ

journal.window.backup.status.window.explanation.paused.by.you.date.isn.t = คุณพักไว้ ไม่ทราบวันที่

journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t = อ่าน journal ของคุณบางส่วนไม่ได้ สำเนาที่เก็บไว้จึงไม่ครบ

journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open = คีย์สำรองข้อมูลเปิดปลายทางไม่ได้

journal.window.backup.status.window.explanation.the.backup.lock.was.already.held = ข้อมูลสำรองล็อกอยู่จากงานสำรองข้อมูลอื่น หรืองานที่หยุดกลางคัน

journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a = เครื่องมือสำรองข้อมูลหยุดโดยไม่ระบุสาเหตุ

journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an = เครื่องมือสำรองข้อมูลหยุดทำงานเพราะข้อผิดพลาด

journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check = การสุ่มตรวจข้อมูลสำรองครั้งล่าสุดที่บันทึกไว้ไม่สำเร็จ

journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed = การสำรองข้อมูลครั้งล่าสุดที่บันทึกไว้ไม่สำเร็จ

journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is = สำเนาข้อมูลสำรองล่าสุดที่บันทึกไว้ไม่ครบ

journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded = ไม่ได้บันทึกสาเหตุ

journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings = ที่เก็บในการตั้งค่าสำรองข้อมูลของคุณไม่ได้ขึ้นต้นด้วย { $slot1 } หรือ { $slot2 } ให้ตรงกับประเภทพื้นที่จัดเก็บ การสำรองข้อมูลจึงหยุด เปลี่ยนปลายทางเป็นที่เก็บที่ขึ้นต้นด้วย { $slot3 } หรือ { $slot4 }

journal.window.backup.status.window.explanation.these.are.recorded.results.they.don = นี่คือผลที่ journal บันทึกไว้ ไม่ใช่การตรวจสอบข้อมูลสำรองครั้งใหม่

journal.window.backup.status.window.explanation.this.computer.can.t.set.up = คอมพิวเตอร์ของ journal ของคุณตั้งค่าหรือกู้คืนข้อมูลสำรองที่เข้ารหัสไม่ได้

journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted = การเชื่อมโยง journal ของคุณกับข้อมูลสำรองที่เข้ารหัสถูกปฏิเสธ

journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn = คุณพักการสำรองข้อมูลไว้ ไม่ทราบวันที่

journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be = ไม่พบปลายทางข้อมูลสำรองของคุณ

journal.window.backup.storage.user.backend = พื้นที่จัดเก็บของคุณเอง · { $storage_backend }

journal.window.backup.verification.parts.checked = { $parts_quantity ->
       *[other] ตรวจสอบข้อมูลสำรองแล้ว 1 จาก { $parts } ส่วน
    }

journal.window.backup.verification.parts.checked.all = ตรวจสอบข้อมูลสำรองทั้งหมดแล้วในสัปดาห์นี้

journal.window.backup.visible.text.checking.backup.status = กำลังตรวจสอบสถานะการสำรองข้อมูล…

journal.window.backup.visible.text.loading.backup.settings = กำลังโหลดการตั้งค่าข้อมูลสำรอง…

journal.window.backup.visible.text.need.a.one.time.portable.zip = ต้องการไฟล์ ZIP แบบพกพาครั้งเดียวแทนการสำรองข้อมูลต่อเนื่องไหม?

journal.window.backup.visible.text.older.files.moved.off.this.computer = ไฟล์เก่าถูกย้ายออกจากคอมพิวเตอร์ของ journal คุณแล้ว ข้อมูลสำรองแบบเต็มรวมไฟล์ที่ยังอยู่ที่นั่นด้วย

journal.window.backup.window.explanation.a.backup.waits.until.this.finishes = การสำรองข้อมูลจะรอจนกว่างานนี้เสร็จ คุณออกจากหน้านี้ได้

journal.window.export.action.prepare.full = เตรียมสำเนาแบบเต็ม

journal.window.export.action.prepare.light = เตรียมสำเนาที่ไม่รวมสื่อที่ประมวลผลแล้ว

journal.window.export.breakdown.always.excluded = ไม่รวมบันทึกการประมวลผล ดัชนีการค้นหาที่สร้างใหม่ได้ แคช ไฟล์ล็อก และไฟล์ชั่วคราว

journal.window.export.breakdown.col.category = หมวดหมู่

journal.window.export.breakdown.col.size = ขนาด

journal.window.export.breakdown.col.status = ในสำเนานี้

journal.window.export.breakdown.counting = กำลังนับ…

journal.window.export.breakdown.external.note = แหล่งข้อมูลที่คุณเลือกไม่เก็บไฟล์ต้นฉบับจะมีสิ่งที่ journal ดึงออกมาพร้อมรายการอ้างอิง

journal.window.export.breakdown.intro = เว้นไฟล์ที่บันทึกไว้ได้ก็ต่อเมื่อ journal ของคุณมีข้อความถอดเสียงหรือคำอธิบายของไฟล์นั้น หรือยืนยันแล้วว่าไฟล์ว่างเปล่า

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = ไม่ได้เก็บใน journal นี้ บันทึกการย้ายสื่อออกจากเครื่องและการตั้งค่าข้อมูลสำรองยังอยู่ในไฟล์ ZIP

journal.window.export.breakdown.offloaded.title = อยู่ในข้อมูลสำรองเท่านั้นแล้ว

journal.window.export.breakdown.processed.note = { $files } รวมเสียงที่นำเข้า · เก็บข้อความถอดเสียงและคำอธิบายไว้

journal.window.export.breakdown.processed.title = เสียงและวิดีโอที่ประมวลผลแล้ว

journal.window.export.breakdown.rest.note = { $files } · ข้อความถอดเสียง สรุป รูปภาพ ไฟล์ต้นฉบับนำเข้าที่เก็บไว้ การตั้งค่า ข้อมูลยืนยันตัวตน

journal.window.export.breakdown.rest.title = รายการอื่นทั้งหมด

journal.window.export.breakdown.status.backup = อยู่ในข้อมูลสำรองเท่านั้น

journal.window.export.breakdown.status.included = รวมอยู่แล้ว

journal.window.export.breakdown.status.none = ไม่มี

journal.window.export.breakdown.status.omitted = เว้นไว้แล้ว

journal.window.export.breakdown.status.unreadable = อ่านบันทึกไม่ได้

journal.window.export.breakdown.summary = สิ่งที่รวมและเว้นไว้

journal.window.export.breakdown.unknown = ไม่ทราบ

journal.window.export.breakdown.unprocessed.note = { $files } · ยังไม่ได้ประมวลผล ประมวลผลไม่สำเร็จ หรือ journal ตรวจสอบแล้วให้เก็บไว้

journal.window.export.breakdown.unprocessed.title = เสียงและวิดีโออื่น

journal.window.export.browser.hint = ที่เก็บสำเนานี้ต้องมีพื้นที่ว่างประมาณ { $size }

journal.window.export.browser.started.body = เบราว์เซอร์หรือแอปของคุณจัดการตำแหน่งบันทึกและการดาวน์โหลดจนเสร็จ หากหยุด ให้ทำต่อที่นั่นหรือเลือก "ดาวน์โหลดสำเนา" อีกครั้งขณะที่สำเนานี้ยังพร้อม

journal.window.export.browser.started.title = เริ่มดาวน์โหลดแล้ว

journal.window.export.busy.other = อุปกรณ์อีกเครื่องกำลังเตรียมหรือดาวน์โหลดสำเนา journal ของคุณ ลองอีกครั้งเมื่อเครื่องนั้นทำเสร็จ

journal.window.export.cancelled.body = นำสำเนาที่ไม่สมบูรณ์ออกแล้วและคืนพื้นที่บน { $drive }

journal.window.export.cancelled.title = ยกเลิกการเตรียมแล้ว

journal.window.export.check.again = ตรวจสอบอีกครั้ง

journal.window.export.days.count = { $count ->
       *[other] { $count } วัน
    }

journal.window.export.days.formatted = { $quantity ->
       *[other] { $count } วัน
    }

journal.window.export.disambig.backup = การสำรองข้อมูล: ทำสำเนาที่เข้ารหัสต่อเนื่องตามกำหนด ตั้งค่าหรือกู้คืนในหน้าสำรองข้อมูล

journal.window.export.disambig.export = การส่งออก: ไฟล์ ZIP แบบพกพาที่สร้างครั้งเดียวจาก journal นี้ รวมการตั้งค่าและข้อมูลยืนยันตัวตน

journal.window.export.disambig.merge = การรวม: รวมวัน เอนทิตี facet และรายการนำเข้าจาก journal อื่นเข้ากับ journal นี้ โดยไม่เปลี่ยนการตั้งค่าและการเชื่อมต่อของ journal นี้ เริ่มที่หน้านำเข้า

journal.window.export.disambig.summary = ส่งออก สำรองข้อมูล หรือรวม?

journal.window.export.drive.journal = ไดรฟ์ของ journal ของคุณ

journal.window.export.drive.label.journal = ไดรฟ์ของ journal

journal.window.export.drive.label.temp = ไดรฟ์ชั่วคราวของ journal

journal.window.export.drive.temp = ไดรฟ์ชั่วคราวของ journal ของคุณ

journal.window.export.err.checksum.action = ลองบันทึกอีกครั้ง

journal.window.export.err.checksum.body = ไฟล์ที่ดาวน์โหลดไม่ผ่านการตรวจสอบ จึงไม่ได้เปลี่ยนแปลงไฟล์เดิมที่ตำแหน่งนั้น ลองบันทึกอีกครั้ง

journal.window.export.err.checksum.title = ไฟล์ที่บันทึกไม่ตรงกับ journal ของคุณ

journal.window.export.err.copy.unconfirmed.action = ตรวจสอบสำเนาปัจจุบัน

journal.window.export.err.copy.unconfirmed.body = ยืนยันไม่ได้ว่ายังเป็นสำเนาที่เตรียมไว้ชุดเดิม จึงล้างการบันทึกที่ไม่เสร็จและไม่ได้เปลี่ยนแปลงไฟล์เดิมที่ตำแหน่งนั้น ตรวจสอบสำเนาปัจจุบันก่อนบันทึกอีกครั้ง

journal.window.export.err.copy.unconfirmed.title = ยืนยันสำเนาที่เตรียมไว้นี้ไม่ได้

journal.window.export.err.dest.write.body = ไดรฟ์หลุดการเชื่อมต่อหรือปฏิเสธการเขียน เชื่อมต่ออีกครั้งแล้วบันทึกที่เดิม หรือเลือกตำแหน่งอื่น

journal.window.export.err.dest.write.title = เขียนลงไดรฟ์ที่เลือกไม่เสร็จ

journal.window.export.err.erased.body = มีการลบรายการจากถังขยะอย่างถาวร จึงนำสำเนาที่เตรียมไว้ก่อนหน้าออก เตรียมสำเนาใหม่ได้เมื่อพร้อม

journal.window.export.err.erased.title = นำสำเนาที่เตรียมไว้ออกหลังลบรายการจากถังขยะอย่างถาวร

journal.window.export.err.expired.action = เตรียมสำเนาใหม่

journal.window.export.err.expired.body = สำเนานี้ไม่ได้ใช้งานเป็นเวลา 24 ชั่วโมง จึงถูกนำออกเพื่อคืนพื้นที่ เตรียมสำเนาใหม่ได้เมื่อพร้อม

journal.window.export.err.expired.title = สำเนาที่เตรียมไว้หมดอายุแล้ว

journal.window.export.err.generic.body = มีบางอย่างขัดจังหวะการเตรียม จึงไม่ได้เก็บไฟล์ ZIP ที่ไม่สมบูรณ์ไว้ ลองอีกครั้ง หากหยุดอีกครั้ง ให้ขอความช่วยเหลือ

journal.window.export.err.generic.title = เตรียมสำเนานี้ไม่ได้

journal.window.export.err.no.space.action = เลือกแบบไม่รวมสื่อที่ประมวลผลแล้ว

journal.window.export.err.no.space.macos = นำสำเนาที่ไม่สมบูรณ์ออกและคืนพื้นที่แล้ว ลองใช้สำเนาที่ไม่รวมสื่อที่ประมวลผลแล้ว หรือส่งออกตรงไปยังไดรฟ์ภายนอกจากเทอร์มินัลสำหรับจัดการ journal ที่เปิดจากแอป journal บน mac

journal.window.export.err.no.space.macos.light = นำสำเนาที่ไม่สมบูรณ์ออกและคืนพื้นที่แล้ว เพิ่มพื้นที่ว่างใน { $drive } หรือส่งออกตรงไปยังไดรฟ์ภายนอกจากเทอร์มินัลสำหรับจัดการ journal ที่เปิดจากแอป journal บน mac

journal.window.export.err.no.space.other = นำสำเนาที่ไม่สมบูรณ์ออกและคืนพื้นที่แล้ว ลองใช้สำเนาที่ไม่รวมสื่อที่ประมวลผลแล้ว หรือส่งออกตรงไปยังไดรฟ์ภายนอกจากเทอร์มินัลบนเครื่องที่ใช้ journal

journal.window.export.err.no.space.other.light = นำสำเนาที่ไม่สมบูรณ์ออกและคืนพื้นที่แล้ว เพิ่มพื้นที่ว่างใน { $drive } หรือส่งออกตรงไปยังไดรฟ์ภายนอกจากเทอร์มินัลบนเครื่องที่ใช้ journal

journal.window.export.err.no.space.title = พื้นที่ใน { $drive } ไม่พอ

journal.window.export.err.revoked.body = journal หยุดยอมรับอุปกรณ์นี้ การถ่ายโอนจึงหยุดและนำสำเนาที่เตรียมไว้ออกแล้ว จับคู่อุปกรณ์นี้ใหม่ แล้วเตรียมสำเนาใหม่

journal.window.export.err.revoked.title = อุปกรณ์นี้เชื่อมต่อกับ journal ของคุณไม่ได้

journal.window.export.err.source.changed.action = เตรียมอีกครั้ง

journal.window.export.err.source.changed.body = มีบางอย่างใน journal เปลี่ยนก่อนจัดไฟล์เสร็จ จึงไม่ได้เก็บไฟล์ ZIP ที่ไม่สมบูรณ์ ลองเตรียมอีกครั้ง

journal.window.export.err.source.changed.title = journal ของคุณเปลี่ยนระหว่างจัดไฟล์

journal.window.export.files.count = { $count ->
       *[other] ไฟล์ { $count } ไฟล์
    }

journal.window.export.files.formatted = { $quantity ->
       *[other] ไฟล์ { $count } ไฟล์
    }

journal.window.export.measuring.initial = กำลังนับขนาด journal ของคุณ หากข้อมูลมีขนาดใหญ่อาจใช้เวลาสักครู่

journal.window.export.mode.full.label = สำเนาแบบเต็ม

journal.window.export.mode.full.restore = การกู้คืนสำเนานี้จะนำ journal กลับมาในสภาพปัจจุบัน รวมถึงการเล่นและประมวลผลไฟล์ที่บันทึกไว้ใน journal นี้อีกครั้ง

journal.window.export.mode.full.summary = ทุกอย่างที่อยู่ใน journal ตอนนี้: วัน สรุป เอนทิตี facet ข้อความถอดเสียง เสียงและวิดีโอต้นฉบับ รูปภาพ รายการนำเข้า การตั้งค่า และข้อมูลยืนยันตัวตน

journal.window.export.mode.group.label = รูปแบบสำเนา

journal.window.export.mode.light.label = ไม่รวมสื่อที่ประมวลผลแล้ว

journal.window.export.mode.light.restore = คุณเล่นหรือประมวลผลสิ่งที่เว้นไว้อีกครั้งไม่ได้ เว้นแต่จะมีอยู่ในข้อมูลสำรองด้วย

journal.window.export.mode.light.summary = เว้นเสียงและวิดีโอที่ journal ของคุณประมวลผลแล้ว รายการอื่นทั้งหมดยังอยู่ครบ รวมถึงการตั้งค่าและข้อมูลยืนยันตัวตนของคุณ

journal.window.export.mode.needs.space = ต้องการพื้นที่เพิ่ม

journal.window.export.mode.savings = ไม่รวมเสียงและวิดีโอที่ประมวลผลแล้วขนาด { $size }

journal.window.export.move.step1 = บันทึกหรือดาวน์โหลดสำเนานี้และตรวจว่าเสร็จแล้ว (แอป solstone รุ่นล่าสุดตรวจสอบให้เมื่อใช้ "บันทึกสำเนา" หากไม่ได้ใช้ ให้ตรวจเช็กซัม SHA-256)

journal.window.export.move.step2 = หยุด journal เดิมก่อนเริ่ม journal ใหม่ อย่าเปิดทั้งสองชุดพร้อมกัน

journal.window.export.move.step3 = แตกไฟล์ ZIP บนเครื่องใหม่ เลือกโฟลเดอร์นั้นเมื่อตั้งค่า journal แล้วตรวจดูข้อมูลล่าสุดสักสองสามวัน พร้อมตรวจสถานะเครือข่ายและการสำรองข้อมูล

journal.window.export.move.step4 = เมื่อ journal ใหม่ทำงานได้ปกติแล้ว ให้ลบไฟล์ ZIP ชั่วคราวและเลิกใช้สำเนาเดิม

journal.window.export.move.summary = กำลังย้าย journal ไปเครื่องใหม่ไหม?

journal.window.export.offload.degraded.body = ไฟล์เก่าที่บันทึกไว้บางรายการอาจอยู่ในข้อมูลสำรองเท่านั้นและไม่อยู่ในไฟล์ ZIP นี้ เก็บข้อมูลสำรองไว้ และขอความช่วยเหลือก่อนเลิกใช้ journal นี้

journal.window.export.offload.degraded.title = อ่านบันทึกได้ไม่ครบว่าการย้ายสื่อออกจากเครื่องย้ายอะไรไปบ้าง

journal.window.export.offload.healthy.body = ไฟล์ที่ย้ายออกขนาด { $size } ไม่ได้อยู่ใน journal นี้และจะไม่อยู่ในไฟล์ ZIP นี้ สำเนารวมการตั้งค่าข้อมูลสำรองและบันทึกการย้ายสื่อออกจากเครื่องไว้แล้ว journal ที่กู้คืนจึงยังดึงวันเหล่านั้นกลับมาได้หากคุณมีข้อมูลสำรองและคีย์กู้คืน

journal.window.export.offload.healthy.link = กู้คืนวันต่าง ๆ จากข้อมูลสำรองก่อน

journal.window.export.offload.healthy.title = ไฟล์เก่าที่บันทึกไว้ในช่วง { $days } อยู่ในข้อมูลสำรองเท่านั้น

journal.window.export.offload.paused.body = ไฟล์ที่ย้ายออกขนาด { $size } ไม่ได้อยู่ใน journal นี้และจะไม่อยู่ในไฟล์ ZIP นี้ ขณะนี้พักการสำรองข้อมูลอยู่ ให้สำรองข้อมูลต่อหรือตรวจสอบข้อมูลสำรองก่อนเลิกใช้ journal นี้

journal.window.export.offload.paused.title = ไฟล์เก่าที่บันทึกไว้ในช่วง { $days } อยู่ในข้อมูลสำรองที่พักไว้เท่านั้น

journal.window.export.offload.unreachable.body = ไฟล์ที่ย้ายออกขนาด { $size } ไม่ได้อยู่ใน journal นี้และจะไม่อยู่ในไฟล์ ZIP นี้ ขณะนี้เชื่อมต่อกับข้อมูลสำรองไม่ได้ ให้ตรวจสอบข้อมูลสำรองก่อนเลิกใช้ journal นี้

journal.window.export.offload.unreachable.title = ไฟล์เก่าที่บันทึกไว้ในช่วง { $days } อยู่ในข้อมูลสำรองที่เชื่อมต่อไม่ได้เท่านั้น

journal.window.export.open.backup = เปิดหน้าสำรองข้อมูล

journal.window.export.preparing.background = journal ของคุณเตรียมสำเนาในเบื้องหลัง คุณปิดหน้าต่างนี้หรือออกจากหน้านี้แล้วกลับมาเมื่อพร้อมได้

journal.window.export.preparing.cancel = ยกเลิกการเตรียม

journal.window.export.preparing.cancelling = กำลังยกเลิกและคืนพื้นที่…

journal.window.export.preparing.full = กำลังเตรียมสำเนาแบบเต็ม

journal.window.export.preparing.light = กำลังเตรียมสำเนาที่ไม่รวมสื่อที่ประมวลผลแล้ว

journal.window.export.preparing.progress = จัดไฟล์แล้ว { $done } จาก { $total } · { $files_done } จาก { $files_total }

journal.window.export.preparing.scanning = กำลังตรวจสอบ journal ก่อนจัดไฟล์…

journal.window.export.preparing.verifying = กำลังตรวจสอบสำเนาที่เตรียมไว้…

journal.window.export.ready.changed.body = คุณยังดาวน์โหลดสำเนานี้ได้ หรือทิ้งสำเนานี้เพื่อเตรียมสำเนาใหม่

journal.window.export.ready.changed.title = journal ของคุณเปลี่ยนไปหลังจากเตรียมสำเนานี้

journal.window.export.ready.checksum.copied = คัดลอกแล้ว

journal.window.export.ready.checksum.copy = คัดลอกเช็กซัม

journal.window.export.ready.contents.full = รวม: { $days } { $files } เสียงและวิดีโอต้นฉบับใน journal นี้ รูปภาพ รายการนำเข้าที่เก็บไว้ การตั้งค่า และข้อมูลยืนยันตัวตน

journal.window.export.ready.contents.light = รวม: { $days } { $files } ข้อความถอดเสียง สรุป รูปภาพ รายการนำเข้าที่เก็บไว้ สื่อที่ยังไม่ประมวลผล การตั้งค่า และข้อมูลยืนยันตัวตน เว้นไว้: เสียงและวิดีโอที่ประมวลผลแล้วขนาด { $omitted_size } ({ $omitted_files })

journal.window.export.ready.contents.summary = ดูสิ่งที่อยู่ในสำเนานี้

journal.window.export.ready.credentials = สำเนานี้มีการตั้งค่าและข้อมูลยืนยันตัวตนของคุณ ดูแลไฟล์ที่บันทึกเหมือนคีย์ส่วนตัว และทิ้งสำเนาที่เตรียมไว้หลังบันทึกแล้ว หากไม่มีการใช้งานเป็นเวลา 24 ชั่วโมง ระบบจะนำสำเนานั้นออกโดยอัตโนมัติ

journal.window.export.ready.discard = ทิ้งสำเนา

journal.window.export.ready.discard.active = กำลังดาวน์โหลดอยู่ หยุดการถ่ายโอนก่อนหรือรอให้เสร็จแล้วจึงทิ้งสำเนา

journal.window.export.ready.discard.keep = เก็บไว้

journal.window.export.ready.discard.prompt = ทิ้งสำเนาที่เตรียมไว้นี้และคืนพื้นที่ { $size } บน { $drive } ไหม?

journal.window.export.ready.discarded.body = คืนพื้นที่ { $size } บน { $drive } แล้ว

journal.window.export.ready.discarded.title = ทิ้งสำเนาที่เตรียมไว้แล้ว

journal.window.export.ready.download = ดาวน์โหลดสำเนา

journal.window.export.ready.meta = { $mode } · { $size } · เตรียมเมื่อ { $when }

journal.window.export.ready.save = บันทึกสำเนา…

journal.window.export.ready.title = สำเนาพร้อมแล้ว

journal.window.export.space.both.macos = { $drive } มีพื้นที่ว่าง { $free } แม้แต่สำเนาขนาดเล็กก็ต้องใช้ประมาณ { $light } เพิ่มพื้นที่ว่างบน { $drive } หรือส่งออกตรงไปยังไดรฟ์ภายนอกจากเทอร์มินัลสำหรับจัดการ journal ที่เปิดจากแอป journal บน mac

journal.window.export.space.both.other = { $drive } มีพื้นที่ว่าง { $free } แม้แต่สำเนาขนาดเล็กก็ต้องใช้ประมาณ { $light } เพิ่มพื้นที่ว่างบน { $drive } หรือส่งออกตรงไปยังไดรฟ์ภายนอกจากเทอร์มินัลบนเครื่องที่ใช้ journal

journal.window.export.space.both.title = พื้นที่ว่างบน { $drive } ไม่พอ

journal.window.export.space.choose.another = เลือกตำแหน่งอื่น

journal.window.export.space.cli.macos = ในเมนู journal ของแอป journal บนเครื่อง mac ที่ใช้ journal ให้เลือก "เปิดเทอร์มินัลสำหรับจัดการ journal" แล้วเรียกใช้คำสั่งนี้ (ระบบจะเขียนตรงไปยังไดรฟ์ภายนอกโดยไม่เตรียมสำเนาอีกชุดบนเครื่องที่ใช้ journal):

journal.window.export.space.cli.other = เรียกใช้คำสั่งนี้จากเทอร์มินัลบนเครื่องที่ใช้ journal (ระบบจะเขียนตรงไปยังไดรฟ์ภายนอกโดยไม่เตรียมสำเนาอีกชุดบนเครื่องที่ใช้ journal):

journal.window.export.space.cli.summary = ส่งออกตรงไปยังไดรฟ์ภายนอก

journal.window.export.space.device.desktop.body = สำเนานี้มีขนาด { $needed } ไดรฟ์นั้นมีพื้นที่ว่าง { $free } เลือกไดรฟ์อื่นหรือเตรียมสำเนาที่ไม่รวมสื่อที่ประมวลผลแล้ว ({ $light })

journal.window.export.space.device.desktop.body.light = สำเนานี้มีขนาด { $needed } ไดรฟ์นั้นมีพื้นที่ว่าง { $free } เลือกไดรฟ์อื่นที่มีพื้นที่ว่างมากกว่า

journal.window.export.space.device.desktop.title = พื้นที่ว่างบนไดรฟ์ที่เลือกไม่พอ

journal.window.export.space.device.mobile.body = สำเนานี้มีขนาด { $needed } อุปกรณ์นี้มีพื้นที่ว่าง { $free } เลือกสำเนาที่ไม่รวมสื่อที่ประมวลผลแล้ว ({ $light }) บันทึกลงไดรฟ์ภายนอก หรือดาวน์โหลดจากคอมพิวเตอร์

journal.window.export.space.device.mobile.body.light = สำเนานี้มีขนาด { $needed } อุปกรณ์นี้มีพื้นที่ว่าง { $free } เพิ่มพื้นที่ว่าง บันทึกลงไดรฟ์ภายนอก หรือดาวน์โหลดจากคอมพิวเตอร์

journal.window.export.space.device.mobile.title = พื้นที่ว่างบนอุปกรณ์นี้ไม่พอ

journal.window.export.space.ok = { $drive }: พื้นที่ว่าง { $free } · ต้องใช้ประมาณ { $needed } เพื่อเตรียมสำเนานี้

journal.window.export.space.switch.light = เปลี่ยนเป็นแบบไม่รวมสื่อที่ประมวลผลแล้ว

journal.window.export.space.tight.macos = การเตรียมสำเนาแบบเต็มต้องใช้ประมาณ { $needed } บน { $drive } ซึ่งมีพื้นที่ว่าง { $free } คุณเตรียมสำเนาที่ไม่รวมสื่อที่ประมวลผลแล้ว ({ $light }) ที่นี่ หรือเขียนสำเนาแบบเต็มตรงไปยังไดรฟ์ภายนอกจากเทอร์มินัลสำหรับจัดการ journal ที่เปิดจากแอป journal บน mac ได้

journal.window.export.space.tight.other = การเตรียมสำเนาแบบเต็มต้องใช้ประมาณ { $needed } บน { $drive } ซึ่งมีพื้นที่ว่าง { $free } คุณเตรียมสำเนาที่ไม่รวมสื่อที่ประมวลผลแล้ว ({ $light }) ที่นี่ หรือเขียนสำเนาแบบเต็มตรงไปยังไดรฟ์ภายนอกจากเทอร์มินัลบนเครื่องที่ใช้ journal ได้

journal.window.export.space.tight.title = พื้นที่ว่างบน { $drive } ไม่พอสำหรับสำเนาแบบเต็ม

journal.window.export.subtitle = เตรียม journal เป็นไฟล์ ZIP แบบพกพาเพื่อเก็บไว้หรือย้ายไปยังเครื่องอื่น

journal.window.export.title = ส่งออก

journal.window.export.transfer.awake = กำลังป้องกันไม่ให้เครื่องนี้พักระหว่างบันทึก

journal.window.export.transfer.cancel = ยกเลิกการบันทึก

journal.window.export.transfer.cleanup.body = ตรวจสอบสำเนาที่บันทึกแล้ว การนำสำเนาที่เตรียมไว้ออกจะคืนพื้นที่ในดิสก์และนำสำเนาข้อมูลยืนยันตัวตนส่วนเกินออก

journal.window.export.transfer.cleanup.discard = ทิ้งสำเนาที่เตรียมไว้

journal.window.export.transfer.cleanup.keep = เก็บไว้ 24 ชั่วโมง

journal.window.export.transfer.cleanup.title = คืนพื้นที่ { $size } บน { $drive } ตอนนี้ไหม?

journal.window.export.transfer.destination = ปลายทาง: { $dest }

journal.window.export.transfer.handed.body = ตรวจสอบในแอปไฟล์ว่าบันทึกเสร็จแล้ว จากนั้นทิ้งสำเนาที่เตรียมไว้ที่นี่เพื่อคืนพื้นที่

journal.window.export.transfer.handed.provider.body = ตรวจสอบที่ตำแหน่งนั้นว่าบันทึกเสร็จแล้ว จากนั้นทิ้งสำเนาที่เตรียมไว้ที่นี่เพื่อคืนพื้นที่

journal.window.export.transfer.handed.provider.title = ส่งสำเนาไปยังตำแหน่งที่คุณเลือกแล้ว

journal.window.export.transfer.handed.title = ส่งสำเนาให้แอปไฟล์แล้ว

journal.window.export.transfer.mobile.keep.open = เปิดแอป solstone ไว้ระหว่างการถ่ายโอนขนาดใหญ่ หรือพักแล้วทำต่อภายหลัง

journal.window.export.transfer.pause = พัก

journal.window.export.transfer.paused.body = บันทึกแล้ว { $done } จาก { $total } อุปกรณ์นี้เก็บความคืบหน้าไว้และจะทำต่อจากจุดที่หยุด

journal.window.export.transfer.paused.disconnected = การเชื่อมต่อกับ journal ขาดหาย เมื่อเชื่อมต่อได้อีกครั้ง ให้เลือก "ถ่ายโอนต่อ"

journal.window.export.transfer.paused.relay = เปลี่ยนไปใช้รีเลย์แล้ว การถ่ายโอนขนาดใหญ่ใช้เวลานานขึ้นเมื่ออยู่นอกเครือข่ายภายใน

journal.window.export.transfer.paused.title = พักการถ่ายโอนแล้ว

journal.window.export.transfer.progress.lan = { $done } จาก { $total } · { $rate } · ผ่านเครือข่ายภายใน

journal.window.export.transfer.progress.plain = { $done } จาก { $total }

journal.window.export.transfer.progress.relay = { $done } จาก { $total } · { $rate } · ผ่านรีเลย์

journal.window.export.transfer.resume = ถ่ายโอนต่อ

journal.window.export.transfer.reveal.explorer = แสดงใน File Explorer

journal.window.export.transfer.reveal.files = แสดงใน Files

journal.window.export.transfer.reveal.finder = แสดงใน Finder

journal.window.export.transfer.rolling = สำเนานี้จะยังพร้อมใช้งานขณะถ่ายโอน

journal.window.export.transfer.saved.body = บันทึก { $size } แล้วและตรวจเทียบกับเช็กซัมของ journal แล้ว

journal.window.export.transfer.saved.title = บันทึกและตรวจสอบสำเนาแล้ว

journal.window.export.transfer.saving.computer = กำลังบันทึกลงเครื่องนี้

journal.window.export.transfer.saving.device = กำลังบันทึกลงอุปกรณ์นี้

journal.window.export.transfer.saving.mac = กำลังบันทึกลง mac เครื่องนี้

journal.window.export.transfer.verifying = กำลังตรวจสอบไฟล์ที่บันทึก…

journal.window.handoff.sme.already.enabled.detail = เปิด solstone.me อยู่แล้ว

journal.window.handoff.sme.consent.link.prepare.failed.detail = เริ่มเปิดใช้ solstone.me ไม่ได้ ลองอีกครั้ง

journal.window.handoff.sme.outcome.guidance.expired = คำขอไม่ได้รับอนุญาตภายในเวลาประมาณ 15 นาที เปิด solstone.me อีกครั้งเมื่อพร้อม

journal.window.handoff.sme.outcome.guidance.local.error = เครื่องนี้เปิด solstone.me ไม่เสร็จ ลองอีกครั้ง

journal.window.handoff.sme.outcome.guidance.malformed = services.solstone.app ตอบกลับในรูปแบบที่เครื่องนี้ไม่คาดไว้ ลองอีกครั้งในอีกสักครู่

journal.window.handoff.sme.outcome.guidance.needs.subscription = เปิดใช้ให้เสร็จในหน้าบริการ จากนั้นกลับมาเปิด solstone.me อีกครั้ง

journal.window.handoff.sme.outcome.guidance.network.error = เชื่อมต่อกับ services.solstone.app ไม่ได้ ตรวจสอบการเชื่อมต่อของเครื่องนี้แล้วลองอีกครั้ง

journal.window.handoff.sme.outcome.guidance.revoked = ลองอีกครั้งเมื่อพร้อม

journal.window.handoff.spl.outcome.guidance.expired = ลิงก์เปิดใช้งานนี้ใช้ไม่ได้แล้ว เริ่มขั้นตอนเปิดใช้งานใหม่

journal.window.handoff.spl.outcome.guidance.local.error = บันทึกสถานะบริการบนเครื่องไม่ได้ ตรวจสอบสิทธิ์ของ journal แล้วลองอีกครั้ง

journal.window.handoff.spl.outcome.guidance.malformed = อ่านการตอบกลับของบริการไม่ได้ อัปเดต solstone แล้วลองอีกครั้ง

journal.window.handoff.spl.outcome.guidance.network.error = เชื่อมต่อกับบริการไม่ได้ ตรวจสอบการเข้าถึงเครือข่ายแล้วลองอีกครั้ง

journal.window.handoff.spl.outcome.guidance.pending = เปิดหน้าอนุมัติค้างไว้ระหว่างที่คำขอดำเนินการจนเสร็จ

journal.window.handoff.spl.outcome.guidance.relay.identity.conflict = journal นี้ตั้งค่าภายใต้ข้อมูลระบุตัวตนอื่นแล้ว ติดต่อฝ่ายช่วยเหลือเพื่อรีเซ็ต แล้วลองอีกครั้ง

journal.window.handoff.spl.outcome.guidance.relay.rotation.unsupported = คีย์ความปลอดภัยของ journal เปลี่ยนไปและยังลงทะเบียนใหม่โดยอัตโนมัติไม่ได้ ติดต่อฝ่ายช่วยเหลือ

journal.window.handoff.spl.outcome.guidance.relay.unavailable = บริการเครือข่ายส่วนตัวใช้งานไม่ได้ในขณะนี้ ลองอีกครั้งในอีกสักครู่

journal.window.handoff.spl.outcome.guidance.revoked = ไม่ได้รับความยินยอม เริ่มการตั้งค่าใหม่เมื่อพร้อม

journal.window.handoff.spl.private.link.already.enabled.detail = เปิดเครือข่ายส่วนตัวของคุณอยู่แล้ว

journal.window.handoff.spl.private.link.consent.link.prepare.failed.detail = เตรียมลิงก์ให้ความยินยอมไม่ได้

journal.window.handoff.spl.relay.rejected.with.status = รีเลย์ตั้งค่าเครือข่ายส่วนตัวของคุณไม่เสร็จ (ข้อผิดพลาด { $http_status })

journal.window.handoff.spp.expired = ยังไม่ได้เปิด confidential processing ลิงก์เปิดใช้งานหมดอายุก่อนที่คุณจะทำเสร็จในเบราว์เซอร์ เปิดอีกครั้งเพื่อเริ่มใหม่

journal.window.handoff.spp.local.error = ยังไม่ได้เปิด confidential processing journal ของคุณบันทึกการตั้งค่าไม่ได้ เปิดอีกครั้ง

journal.window.handoff.spp.malformed = ยังไม่ได้เปิด confidential processing หน้าบริการส่งคำตอบที่ journal ของคุณอ่านไม่ได้ เปิดอีกครั้ง หากยังเกิดขึ้นอีก ให้อัปเดต journal

journal.window.handoff.spp.network.error = ยังไม่ได้เปิด confidential processing journal ของคุณเชื่อมต่อกับหน้าบริการไม่ได้ ตรวจสอบการเชื่อมต่อบนเครื่องที่ใช้ journal แล้วเปิดอีกครั้ง

journal.window.handoff.spp.not.verified = ยังไม่ได้ตรวจสอบการรับรองโดยฮาร์ดแวร์ การคิดจะยังเริ่มไม่ได้จนกว่าจะตรวจสอบเสร็จ

journal.window.handoff.spp.pending = เปิดใช้งานให้เสร็จในเบราว์เซอร์

journal.window.handoff.spp.revoked = ยังไม่ได้เปิด confidential processing เปิดอีกครั้งเมื่อพร้อม

journal.window.import.accessible.label.notebook = สมุดบันทึก

journal.window.import.accessible.name.choose.file.to.upload = เลือกไฟล์ที่จะอัปโหลด

journal.window.import.accessible.name.close = ปิด

journal.window.import.accessible.name.filter.by.month = กรองตามเดือน

journal.window.import.answer.yes = ใช่

journal.window.import.apple.export.too.large = ไฟล์ส่งออกนี้มีขนาดเกิน 4.3 { $slot1 } ซึ่งเป็นขีดจำกัดการอัปโหลดของหน้านี้ ให้เรียกใช้คำสั่งนี้แทน: { $slot2 }

journal.window.import.apple.words.cancel.cancel = ยกเลิก

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = งานนี้จะทำต่อแม้ปิดหน้านี้ ประวัติที่ยาวอาจใช้เวลา 1 ชั่วโมงขึ้นไป

journal.window.import.apple.words.reading.reading.your.export = กำลังอ่านไฟล์ส่งออกของคุณ…

journal.window.import.body.facet.apple.ask.make.body = สร้าง facet ร่างกายสำหรับการออกกำลังกาย การนอนหลับ และข้อมูลร่างกายอื่น ๆ ไหม?

journal.window.import.body.facet.apple.ask.named = จัดข้อมูลการออกกำลังกาย การนอนหลับ และข้อมูลร่างกายอื่น ๆ ไว้ใน facet ที่คุณตั้งชื่อว่า { $facet_name } ไหม?

journal.window.import.body.facet.apple.ask.unmute = facet ร่างกายของคุณปิดเสียงอยู่ เปิดอีกครั้งสำหรับการออกกำลังกาย การนอนหลับ และข้อมูลร่างกายอื่น ๆ ไหม?

journal.window.import.body.facet.apple.files.named = การนำเข้านี้จะจัดทุกอย่างในไฟล์ส่งออกนี้ไว้ใน { $facet_name } รวมถึงรายการที่แสดงอยู่ในหน้ากิจกรรมแล้ว ตัวอย่างจะแสดงจำนวนรายการเหล่านั้นที่อาจย้ายได้มากที่สุด

journal.window.import.body.facet.apple.no.means = หากตอบไม่ การออกกำลังกายและการนอนหลับใหม่จะไม่แสดงในหน้ากิจกรรม และเอเจนต์ที่จำกัดเฉพาะบาง facet จะไม่เห็นรายการเหล่านี้ แต่ค้นหาและหน้าร่างกายยังแสดงอยู่

journal.window.import.body.facet.apple.none.hint = การออกกำลังกายและการนอนหลับใหม่ในการนำเข้านี้จะไม่แสดงในหน้ากิจกรรม และเอเจนต์ที่จำกัดเฉพาะบาง facet จะไม่เห็นรายการเหล่านี้ แต่ค้นหาและหน้าร่างกายยังแสดงอยู่

journal.window.import.body.facet.shared.answer.failed = บันทึกคำตอบไม่ได้ ลองอีกครั้ง

journal.window.import.body.facet.shared.ask.make.body = สร้าง facet ร่างกายสำหรับการออกกำลังกายไหม?

journal.window.import.body.facet.shared.ask.named = จัดข้อมูลการออกกำลังกายไว้ใน facet ที่คุณตั้งชื่อว่า { $facet_name } ไหม?

journal.window.import.body.facet.shared.ask.unmute = facet ร่างกายของคุณปิดเสียงอยู่ เปิดอีกครั้งสำหรับการออกกำลังกายไหม?

journal.window.import.body.facet.shared.files.named = การนำเข้านี้จะจัดข้อมูลการออกกำลังกายทั้งหมดในไฟล์ที่ดาวน์โหลดนี้ไว้ใน { $facet_name } รวมถึงรายการที่แสดงในหน้ากิจกรรมแล้ว ตัวอย่างจะแสดงว่ารายการเหล่านั้นจะย้ายกี่รายการ

journal.window.import.body.facet.shared.heading = facet

journal.window.import.body.facet.shared.no = ไม่

journal.window.import.body.facet.shared.no.means = หากตอบไม่ การออกกำลังกายใหม่จะไม่แสดงในหน้ากิจกรรม จะไม่มีข้อมูลผู้คนหรือสิ่งของจากรายการเหล่านี้ และเอเจนต์ที่จำกัดเฉพาะบาง facet จะไม่เห็น แต่ค้นหาและหน้าร่างกายยังแสดงอยู่

journal.window.import.body.facet.shared.none.hint = การออกกำลังกายใหม่ในการนำเข้านี้จะไม่แสดงในหน้ากิจกรรม จะไม่มีข้อมูลผู้คนหรือสิ่งของจากข้อมูลนี้ และเอเจนต์ที่จำกัดเฉพาะบาง facet จะไม่เห็น แต่ค้นหาและหน้าร่างกายยังแสดงอยู่

journal.window.import.body.facet.shared.none.option = ไม่มี facet

journal.window.import.body.facet.shared.offer.changed = คำถามเกี่ยวกับ facet เปลี่ยนไปหลังจากที่คุณเห็น จึงไม่ได้บันทึกคำตอบ การ์ดแสดงสถานะปัจจุบันแล้ว

journal.window.import.body.facet.shared.this.import = facet สำหรับการนำเข้านี้

journal.window.import.body.facet.shared.unanswered = ตอบคำถามเกี่ยวกับ facet ก่อน แล้วดูตัวอย่างอีกครั้ง

journal.window.import.body.facet.shared.yes = ใช่

journal.window.import.body.history.busy = { $reason }{ $slot1 }เมื่อเสร็จแล้ว ให้นำเข้าไฟล์ส่งออกอีกครั้ง

journal.window.import.body.history.carried = หยุดก่อนเสร็จ การนำเข้าเมื่อ{ $slot1 }{ $time }ทำต่อจากจุดที่หยุด

journal.window.import.body.history.carried.running = หยุดก่อนเสร็จ การนำเข้าเมื่อ{ $slot1 }{ $time }กำลังทำต่อ

journal.window.import.body.history.followed.done = หยุดก่อนเสร็จ หลังจากนั้นการนำเข้าเมื่อ{ $slot1 }{ $time }{ $slot2 }ได้ทำงาน

journal.window.import.body.history.followed.running = หยุดก่อนเสร็จ การนำเข้าเมื่อ{ $slot1 }{ $time }{ $slot2 }กำลังทำงาน

journal.window.import.body.history.partly.saved.many = บันทึกข้อมูลใน journal ไม่เสร็จ { $count }{ $slot1 }ส่วน การนำเข้าไฟล์ส่งออกจาก { $slot2 } อีกครั้งจะลองบันทึกส่วนเหล่านั้น

journal.window.import.body.history.partly.saved.one = บันทึกข้อมูลใน journal ไม่เสร็จ 1 ส่วน การนำเข้าไฟล์ส่งออกจาก { $slot1 } อีกครั้งจะลองบันทึกส่วนนั้น

journal.window.import.body.history.partly.saved.unknown = บันทึกข้อมูลใน journal บางส่วนไม่เสร็จ การนำเข้าไฟล์ส่งออกจาก { $slot1 } อีกครั้งจะลองบันทึกส่วนเหล่านั้น

journal.window.import.body.history.stopped.default = งานหยุดก่อนเสร็จ นำเข้าไฟล์ส่งออกอีกครั้งเพื่อทำให้เสร็จ

journal.window.import.body.history.time.label = { $day }{ $slot1 }{ $month }{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = ไม่ได้เริ่ม

journal.window.import.body.label.failed = ไม่ได้นำเข้า

journal.window.import.body.label.partly.saved = บันทึกได้บางส่วน

journal.window.import.body.label.saved = เก็บแล้ว

journal.window.import.body.label.stopped = หยุดแล้ว

journal.window.import.body.phase.words.place.sorting.what.it.read = กำลังจัดเรียงข้อมูลที่อ่านได้

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = กำลังตรวจสอบข้อมูลที่เหลือจากการนำเข้าครั้งก่อน

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = กำลังลองบันทึกส่วนที่ยังไม่ได้บันทึกอีกครั้ง

journal.window.import.body.phase.words.scan.reading.your.export = กำลังอ่านไฟล์ส่งออกของคุณ

journal.window.import.body.phase.words.write.saving = กำลังบันทึก

journal.window.import.body.status.reason.busy = มีการนำเข้าจาก { $slot1 } อีกรายการกำลังทำงาน รายการนี้จึงไม่ได้เริ่ม

journal.window.import.body.status.reason.disk.full = ดิสก์บนเครื่องที่ใช้ journal เต็มก่อนทำงานเสร็จ

journal.window.import.body.status.reason.export.incomplete = ดูเหมือนไฟล์ส่งออกนี้ไม่ครบ จึงไม่ได้บันทึกอะไร ส่งออกจาก { $slot1 } อีกครั้งแล้วนำเข้าสำเนาใหม่

journal.window.import.body.status.reason.export.too.large = เมื่อแตกไฟล์ส่งออกนี้แล้วจะมีขนาดเกิน 68.7 { $slot1 } ซึ่งเป็นขีดจำกัดต่อการนำเข้าหนึ่งครั้ง

journal.window.import.body.status.reason.export.unreadable = อ่านไฟล์ส่งออกนี้ไม่ได้ ส่งออกจาก { $slot1 } อีกครั้งแล้วนำเข้าสำเนาใหม่

journal.window.import.body.status.reason.facet = facet ที่เลือกไว้ปิดเสียงอยู่หรือไม่มีแล้ว จึงไม่ได้นำเข้าอะไร

journal.window.import.body.status.reason.go.ahead = ยังไม่ได้รับอนุญาตจากคุณ จึงไม่ได้นำเข้าอะไร

journal.window.import.body.status.reason.no.room = พื้นที่บนเครื่องที่ใช้ journal ไม่พอให้เริ่มงาน จึงไม่ได้นำเข้าอะไร เพิ่มพื้นที่ว่าง แล้วนำเข้าไฟล์ส่งออกอีกครั้ง

journal.window.import.body.status.reason.not.started = ไม่ได้เริ่มงาน จึงไม่ได้นำเข้าอะไร

journal.window.import.body.status.reason.not.this.import = การนำเข้านี้ไม่มีไฟล์ส่งออกดังกล่าว จึงไม่ได้นำเข้าอะไร

journal.window.import.body.status.reason.other = งานหยุดก่อนเสร็จ

journal.window.import.body.status.reason.permission = journal ไม่ได้รับอนุญาตให้เปิดไฟล์ส่งออก

journal.window.import.body.status.reason.preview.again = facet เขตเวลา หรือไฟล์ส่งออกเปลี่ยนไปหลังดูตัวอย่าง จึงไม่ได้นำเข้าอะไร นำเข้าไฟล์ส่งออกอีกครั้งจากการ์ด { $slot1 }

journal.window.import.body.status.reason.whole.export = การนำเข้าจาก { $slot1 } จะอ่านไฟล์ส่งออกทั้งหมดเสมอ จึงไม่ได้นำเข้าอะไร

journal.window.import.body.status.reason.windows.not.saving = บันทึกข้อมูลใน journal ไม่ได้หลายส่วนติดต่อกัน งานจึงหยุด

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }เพิ่มพื้นที่ว่าง แล้วนำเข้าไฟล์ส่งออกอีกครั้ง

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }นำเข้าไฟล์ส่งออกอีกครั้งเพื่อทำให้เสร็จ

journal.window.import.body.status.upload.limit.mac = ไฟล์ส่งออกนี้มีขนาดเกิน 4.3 { $slot1 } ซึ่งเป็นขีดจำกัดการอัปโหลดของหน้านี้ ให้เปิดเมนู journal ในแอป journal เลือก "เปิดเทอร์มินัลสำหรับจัดการ journal" แล้วเรียกใช้คำสั่งนี้แทน: { $slot2 }

journal.window.import.body.status.upload.limit.other = ไฟล์ส่งออกนี้มีขนาดเกิน 4.3 { $slot1 } ซึ่งเป็นขีดจำกัดการอัปโหลดของหน้านี้ ให้เรียกใช้คำสั่งนี้จากเทอร์มินัลบนเครื่องที่ใช้ journal แทน: { $slot2 }

journal.window.import.bulk.keep.file = เก็บสำเนาของไฟล์นี้ไว้

journal.window.import.bulk.keep.zip = เก็บสำเนาของ { $slot1 } ทั้งหมด

journal.window.import.bulk.paused = พักการประมวลผลวันเก่าไว้แล้ว วันเหล่านั้นจะรอจนกว่าคุณจะทำต่อ

journal.window.import.bulk.thoughts.zero = งานคิด 0 งาน

journal.window.import.button.label.check.status = ตรวจสอบสถานะ

journal.window.import.button.label.choose.folder = เลือกโฟลเดอร์

journal.window.import.button.label.next = ถัดไป

journal.window.import.button.label.prev = ก่อนหน้า

journal.window.import.button.label.preview.import = ดูตัวอย่างการนำเข้า

journal.window.import.button.label.validate = ตรวจสอบความถูกต้อง

journal.window.import.catalog.empty = ไม่มีตัวนำเข้าที่ตรงกับ "{ $query }"

journal.window.import.catalog.facets.aria = กรองตัวนำเข้าตามหมวดหมู่

journal.window.import.catalog.heading = นำเข้าจากแอปหรือไฟล์ส่งออก

journal.window.import.catalog.reset = แสดงตัวนำเข้าทั้งหมด

journal.window.import.catalog.search.aria = ค้นหาตัวนำเข้า

journal.window.import.catalog.search.clear = ล้างการค้นหา

journal.window.import.catalog.search.placeholder = ค้นหาแอปหรือรูปแบบไฟล์…

journal.window.import.column.heading.entries = รายการ

journal.window.import.column.heading.file = ไฟล์

journal.window.import.column.heading.imported.at = เวลาที่นำเข้า

journal.window.import.column.heading.imported.to = นำเข้าไปยัง

journal.window.import.column.heading.source = แหล่งข้อมูล

journal.window.import.column.heading.status = สถานะ

journal.window.import.consent.import.removal.erasenow.erase.now = ลบถาวรตอนนี้

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = ระบบจะลบการอ้างอิงจากเอนทิตีที่ตรวจพบด้วย และนำตัวอย่างเสียงจากการนำเข้านี้ออกจากเสียงที่รู้จัก เอนทิตีที่คุณดูแลยังอยู่ และข้อความที่ journal เขียนถึงเอนทิตีเหล่านั้นอาจยังกล่าวถึงการนำเข้านี้

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = ระบบจะลบการอ้างอิงจากเอนทิตีที่ตรวจพบด้วย และนำตัวอย่างเสียงจากการนำเข้านี้ออกจากเสียงที่รู้จัก เอนทิตีที่คุณดูแลจะไม่ถูกลบถาวร และข้อความที่ journal เขียนถึงเอนทิตีเหล่านั้นอาจยังกล่าวถึงการนำเข้านี้

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = ระบบจะลบการอ้างอิงจากเอนทิตีที่ตรวจพบด้วย และนำตัวอย่างเสียงจากการนำเข้าเหล่านี้ออกจากเสียงที่รู้จัก เอนทิตีที่คุณดูแลยังอยู่ และข้อความที่ journal เขียนถึงเอนทิตีเหล่านั้นอาจยังกล่าวถึงการนำเข้าเหล่านี้

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = ระบบจะลบการอ้างอิงจากเอนทิตีที่ตรวจพบด้วย และนำตัวอย่างเสียงจากการนำเข้าเหล่านี้ออกจากเสียงที่รู้จัก เอนทิตีที่คุณดูแลจะไม่ถูกลบถาวร และข้อความที่ journal เขียนถึงเอนทิตีเหล่านั้นอาจยังกล่าวถึงการนำเข้าเหล่านี้

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = รายการของการนำเข้านี้ที่จะถูกลบถาวร:

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = รายการของการนำเข้านี้ที่จะถูกย้าย:

journal.window.import.consent.import.removal.movetotrash.move.to.trash = ย้ายไปถังขยะ

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = การดำเนินการนี้จะลบถาวรทั้งช่วงของการนำเข้าแต่ละรายการ ไฟล์ต้นฉบับที่เก็บไว้ และแถวในประวัติการนำเข้าของคุณ

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = การดำเนินการนี้จะย้ายช่วงของการนำเข้าแต่ละรายการ ไฟล์ต้นฉบับที่เก็บไว้ และแถวในประวัติการนำเข้าของคุณ

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = รายการนี้จะออกจาก journal ของคุณทันทีและกู้คืนไม่ได้

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = รายการนี้จะออกจาก journal ของคุณทันทีและอยู่ในถังขยะจนกว่าจะถูกลบถาวร คุณกู้คืนได้ก่อนถึงเวลานั้น

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = รายการเหล่านี้จะออกจาก journal ของคุณทันทีและกู้คืนไม่ได้

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = รายการเหล่านี้จะออกจาก journal ของคุณทันทีและอยู่ในถังขยะก่อนถูกลบถาวร คุณกู้คืนแต่ละรายการได้ก่อนถึงตอนนั้น

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = ข้อมูลบางส่วนอาจยังอยู่ เพราะมีการนำเข้าใน journal ก่อนหน้านี้ที่นำข้อมูลนั้นเข้ามาก่อน ข้อมูลนั้นเป็นของการนำเข้าครั้งก่อน

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = ข้อมูลบางส่วนอาจยังอยู่และไม่ถูกลบถาวร เพราะมีการนำเข้าใน journal ก่อนหน้านี้ที่นำข้อมูลนั้นเข้ามาก่อน ข้อมูลนั้นเป็นของการนำเข้าครั้งก่อน

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = ข้อมูลบางส่วนอาจยังอยู่ เพราะมีการนำเข้าใน journal ก่อนหน้านี้ที่นำข้อมูลนั้นเข้ามาก่อน ข้อมูลนั้นเป็นของการนำเข้าครั้งก่อน

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = ข้อมูลบางส่วนอาจยังอยู่และไม่ถูกลบถาวร เพราะมีการนำเข้าใน journal ก่อนหน้านี้ที่นำข้อมูลนั้นเข้ามาก่อน ข้อมูลนั้นเป็นของการนำเข้าครั้งก่อน

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = ระบบจะนำข้อมูลนี้ออกจากกิจกรรมที่สร้างจากข้อมูลนี้ทันที และนำสรุปรายวันและรายสัปดาห์ที่เกี่ยวข้องออกจากการค้นหา จากนั้น journal จะเขียนสรุปใหม่จากข้อมูลที่เหลือด้วยการคิดที่คุณเลือก

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = กิจกรรม สรุป และเอนทิตีที่สร้างจากข้อมูลนี้ในส่วนอื่นของ journal ของคุณจะไม่ถูกลบถาวร และอาจยังกล่าวถึงข้อมูลนี้

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = กิจกรรม สรุป และเอนทิตีที่สร้างจากข้อมูลนี้ในส่วนอื่นของ journal ของคุณจะยังอยู่ที่เดิม และอาจยังกล่าวถึงข้อมูลนี้

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = กิจกรรม สรุป และเอนทิตีที่สร้างจากข้อมูลเหล่านี้ในส่วนอื่นของ journal จะไม่ถูกลบถาวร และอาจยังกล่าวถึงข้อมูลเหล่านี้

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = กิจกรรม สรุป และเอนทิตีที่สร้างจากข้อมูลเหล่านี้ในส่วนอื่นของ journal จะยังอยู่ที่เดิม และอาจยังกล่าวถึงข้อมูลเหล่านี้

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = ระบบจะนำข้อมูลเหล่านี้ออกจากกิจกรรมที่สร้างจากข้อมูลเหล่านี้ทันที และนำสรุปรายวันและรายสัปดาห์ที่เกี่ยวข้องออกจากการค้นหา จากนั้น journal ของคุณจะเขียนสรุปใหม่จากสิ่งที่เหลือด้วยการคิดที่คุณเลือก

journal.window.import.consent.import.removal.title.delete.this.import = ลบการนำเข้านี้ไหม?

journal.window.import.consent.import.removal.title.erase.this.import.now = ลบการนำเข้านี้ถาวรตอนนี้ไหม?

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = ข้อมูลที่นำเข้ามาทั้งหมดจะยังอยู่และไม่ถูกลบถาวร เพราะมีการนำเข้าใน journal ก่อนหน้านี้ที่นำข้อมูลนั้นเข้ามาก่อน ข้อมูลนั้นเป็นของการนำเข้าครั้งก่อน

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = ข้อมูลที่นำเข้ามาทั้งหมดจะยังอยู่ เพราะมีการนำเข้าใน journal ก่อนหน้านี้ที่นำข้อมูลนั้นเข้ามาก่อน ข้อมูลนั้นเป็นของการนำเข้าครั้งก่อน

journal.window.import.consent.removal.again.apple.health.erase = ไฟล์ส่งออกจาก Apple Health แต่ละไฟล์มีประวัติทั้งหมดของคุณ การนำเข้าอีกครั้งจึงนำข้อมูลที่ลบถาวรกลับมา

journal.window.import.consent.removal.again.apple.health.move = ไฟล์ส่งออกจาก Apple Health แต่ละไฟล์มีประวัติทั้งหมดของคุณ การนำเข้าอีกครั้งจึงนำข้อมูลที่ลบกลับมา

journal.window.import.consent.removal.again.oura.erase = การซิงก์ Oura จะเว้นข้อมูลที่ลบถาวร หากขอซิงก์วันที่การนำเข้านี้ครอบคลุม ข้อมูลนั้นจะกลับมา

journal.window.import.consent.removal.again.oura.move = การซิงก์ Oura จะเว้นข้อมูลที่ลบ หากขอซิงก์วันที่การนำเข้านี้ครอบคลุม ข้อมูลนั้นจะกลับมา

journal.window.import.consent.removal.again.strava.erase = การนำเข้าไฟล์ดาวน์โหลดจาก Strava อีกครั้งจะนำการออกกำลังกายที่ลบถาวรกลับมา

journal.window.import.consent.removal.again.strava.move = การนำเข้าไฟล์ดาวน์โหลดจาก Strava อีกครั้งจะนำการออกกำลังกายที่ลบกลับมา

journal.window.import.consent.removal.multiple.erase = { $quantity ->
       *[other] ลบการนำเข้า { $import_count } รายการถาวรตอนนี้ไหม?
    }

journal.window.import.consent.removal.multiple.move = { $quantity ->
       *[other] ลบการนำเข้า { $import_count } รายการไหม?
    }

journal.window.import.consent.removal.storage.total = ขนาดรวม: { $storage }

journal.window.import.content.fallback.activity.numbered = กิจกรรม { $number }

journal.window.import.content.fallback.audio = การนำเข้าเสียง

journal.window.import.content.fallback.conversation.numbered = บทสนทนา { $number }

journal.window.import.content.fallback.conversation.segment = ช่วงบทสนทนา

journal.window.import.content.fallback.event.untitled = เหตุการณ์ไม่มีชื่อ

journal.window.import.content.fallback.image = การนำเข้ารูปภาพ

journal.window.import.content.fallback.note = โน้ต

journal.window.import.content.month.heading.count = { $quantity ->
       *[other] { $month } { $year } · { $count } รายการ
    }

journal.window.import.content.speaker.assistant = ผู้ช่วย

journal.window.import.content.speaker.human = มนุษย์

journal.window.import.content.speaker.unknown = ไม่ทราบ

journal.window.import.content.speaker.you = คุณ

journal.window.import.content.type.audio = เสียง

journal.window.import.content.type.conversation = แชต

journal.window.import.content.type.document = เอกสาร

journal.window.import.content.type.event = กิจกรรม

journal.window.import.content.type.highlight.group = ไฮไลต์

journal.window.import.content.type.image = รูปภาพ

journal.window.import.content.type.note = โน้ต

journal.window.import.content.type.pdf = pdf

journal.window.import.day.one.conflicts = รายการที่มีเวอร์ชันขัดแย้งกัน

journal.window.import.day.one.damaged = ไฟล์แนบที่อ่านไม่ได้

journal.window.import.day.one.files = journal ของคุณอ่านไฟล์ใน { $slot2 } นี้ไม่ได้ ลองส่งออกจาก { $slot1 } ใหม่อีกครั้ง

journal.window.import.day.one.future = รายการที่ลงวันที่หลังวันนี้

journal.window.import.day.one.identity = รายการที่ไม่มี { $slot1 } ID

journal.window.import.day.one.invalid = journal ของคุณอ่านรายการในไฟล์ส่งออกนี้ไม่ได้ ลองส่งออกจาก { $slot1 } ใหม่อีกครั้ง

journal.window.import.day.one.matched = รายการที่อยู่ใน journal ของคุณแล้ว

journal.window.import.day.one.missing = ไฟล์แนบที่ขาดไปจากไฟล์ส่งออก

journal.window.import.day.one.removed = รายการที่คุณนำออกไว้ก่อนหน้านี้

journal.window.import.day.one.saved = journal ของคุณระบุไม่ได้ว่าบันทึกรายการของ { $slot1 } ไว้ที่ใด

journal.window.import.day.one.size = ไฟล์ส่งออกนี้ใหญ่เกินกว่าจะอ่านได้ ลองส่งออกจาก { $slot1 } ด้วยขนาดที่เล็กลง

journal.window.import.day.one.unlinked = ไฟล์ที่ไม่มีรายการตรงกัน

journal.window.import.day.one.unplaced = รายการที่ไม่มีวันที่ที่ใช้ได้

journal.window.import.day.one.unsupported = ไฟล์แนบในรูปแบบที่ journal ของคุณอ่านไม่ได้

journal.window.import.day.one.verify = journal ของคุณตรวจสอบไฟล์แนบหนึ่งในไฟล์ส่งออกนี้ไม่ได้

journal.window.import.day.one.version = journal ของคุณอ่านไฟล์ส่งออก { $slot1 } { $slot2 } ในรูปแบบเวอร์ชัน 1.0 ได้

journal.window.import.daylio.added = { $count ->
       *[other] เพิ่มแล้ว { $count } รายการ
    }

journal.window.import.daylio.choice.add = เพิ่ม { $sample } เป็นรายการแยกต่างหาก

journal.window.import.daylio.choice.edit = อัปเดต { $sample } ด้วยรายการ Daylio นี้

journal.window.import.daylio.choice.include = นำเข้า { $sample }

journal.window.import.daylio.choice.keep = เก็บรายการที่มีอยู่ใน journal ของคุณสำหรับ { $sample } ไว้ตามเดิม

journal.window.import.daylio.choice.keep.on = เก็บรายการนี้ไว้ในวันที่ { $when }

journal.window.import.daylio.choice.move.to = ย้ายรายการนี้ไปวันที่ { $when }

journal.window.import.daylio.choice.omit = เว้น { $sample } ไว้

journal.window.import.daylio.choice.replace = ย้าย { $sample } ไปยังเวลาที่แสดงในตัวอย่างนี้

journal.window.import.daylio.conflict = วันเหล่านั้นมีการเปลี่ยนแปลง จึงไม่ได้บันทึกอะไร

journal.window.import.daylio.days = { $count ->
       *[other] { $count } วัน
    }

journal.window.import.daylio.edited = { $count ->
       *[other] อัปเดตแล้ว { $count } รายการ
    }

journal.window.import.daylio.fold.ask = { $when } เกิดขึ้นสองครั้ง คุณหมายถึงเวลาไหน?

journal.window.import.daylio.fold.earlier = ครั้งที่มาก่อน

journal.window.import.daylio.fold.later = ครั้งที่มาทีหลัง

journal.window.import.daylio.interrupted = การนำเข้าหยุดก่อนเสร็จสิ้น ไฟล์ยังคงอยู่ที่นี่เพื่อให้ลองอีกครั้ง

journal.window.import.daylio.kept = ไฟล์ต้นฉบับยังอยู่ใน journal ของคุณ

journal.window.import.daylio.moved = { $count ->
       *[other] ย้ายแล้ว { $count } รายการ
    }

journal.window.import.daylio.page = หน้า

journal.window.import.daylio.review.add = { $count ->
       *[other] รายการที่จะเพิ่ม { $count } รายการ
    }

journal.window.import.daylio.review.move = { $count ->
       *[other] รายการที่จะย้าย { $count } รายการ
    }

journal.window.import.daylio.review.omit = { $count ->
       *[other] รายการที่จะเว้นไว้ { $count } รายการ
    }

journal.window.import.daylio.review.update = { $count ->
       *[other] รายการที่จะอัปเดต { $count } รายการ
    }

journal.window.import.daylio.row.date = อ่านวันที่ในรายการ { $record } ไม่ได้

journal.window.import.daylio.row.fields = รายการ { $record } มีจำนวนคอลัมน์ไม่ตรงกับส่วนหัว CSV

journal.window.import.daylio.row.gap = นาฬิกาข้ามเวลาในรายการ { $record } สำหรับเขตเวลาที่เลือก

journal.window.import.daylio.row.time = อ่านเวลาในรายการ { $record } ไม่ได้

journal.window.import.daylio.selection = ตัวเลือกการนำเข้าอย่างหนึ่งใช้ไม่ได้แล้ว ตรวจทานตัวเลือกของคุณแล้วลองอีกครั้ง

journal.window.import.daylio.skipped = { $count ->
       *[other] เว้นไว้แล้ว { $count } รายการ
    }

journal.window.import.daylio.stale = ตัวอย่างนี้ไม่ตรงกับ journal ของคุณแล้ว ตรวจทานการนำเข้าอีกครั้ง

journal.window.import.daylio.unchanged = ไม่มีรายการใหม่ที่เพิ่มเข้ามา

journal.window.import.daylio.zone = เขตเวลา

journal.window.import.daylio.zone.unknown = ไม่รู้จักเขตเวลา { $zone }

journal.window.import.detail.content.attendees = { $quantity ->
       *[other] ผู้เข้าร่วม { $count } คน
    }

journal.window.import.detail.content.duration.minutes = { $minutes } นาที

journal.window.import.detail.content.highlights = { $quantity ->
       *[other] ไฮไลต์ { $count } รายการ
    }

journal.window.import.detail.content.messages = { $quantity ->
       *[other] ข้อความ { $count } ข้อความ
    }

journal.window.import.detail.content.summary.count = { $quantity ->
       *[other] { $source_name } · { $count } รายการ
    }

journal.window.import.detail.count.entities = { $quantity ->
       *[other] เอนทิตี { $count } รายการ
    }

journal.window.import.detail.count.entries = { $quantity ->
       *[other] { $count } รายการ
    }

journal.window.import.detail.count.files = { $quantity ->
       *[other] ไฟล์ { $count } ไฟล์
    }

journal.window.import.detail.duration.completed.day = { $quantity ->
       *[other] เสร็จใน { $count } วัน
    }

journal.window.import.detail.duration.completed.hour = { $quantity ->
       *[other] เสร็จใน { $count } ชั่วโมง
    }

journal.window.import.detail.duration.completed.minute = { $quantity ->
       *[other] เสร็จใน { $count } นาที
    }

journal.window.import.detail.duration.completed.short = เสร็จภายในเวลาไม่ถึง 1 นาที

journal.window.import.detail.duration.elapsed.day = { $quantity ->
       *[other] { $count } วัน
    }

journal.window.import.detail.duration.elapsed.hour = { $quantity ->
       *[other] { $count } ชั่วโมง
    }

journal.window.import.detail.duration.elapsed.minute = { $quantity ->
       *[other] { $count } นาที
    }

journal.window.import.detail.duration.elapsed.short = ไม่ถึง 1 นาที

journal.window.import.detail.heading.timestamp = การนำเข้า: { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
    *[other] ข้อมูลร่างกาย { $count } วันซ่อนอยู่ในไฟล์เก็บถาวร จึงซ่อนอยู่ใน journal นี้ด้วย
    }

journal.window.import.detail.merge.clock.hours = { $quantity ->
       *[other] ข้อมูลจาก { $source } ช่วง { $count } ชั่วโมงอาจแสดงผิดเวลา เพราะบันทึกในเขตเวลาที่ต่างจากเขตเวลาที่ journal นี้เก็บไว้สำหรับ { $source }
    }

journal.window.import.detail.merge.clock.under.hour = ข้อมูลจาก { $source } ช่วงไม่ถึง 1 ชั่วโมงอาจแสดงผิดเวลา เพราะบันทึกในเขตเวลาที่ต่างจากเขตเวลาที่ journal นี้เก็บไว้สำหรับ { $source }

journal.window.import.detail.merge.copied = { $quantity ->
       *[other] คัดลอกแล้ว { $count } รายการ
    }

journal.window.import.detail.merge.errored = { $quantity ->
       *[other] เกิดข้อผิดพลาด { $count } รายการ
    }

journal.window.import.detail.merge.links.left.out = { $quantity ->
       *[other] เว้นลิงก์เอนทิตีไว้ { $count } รายการ
    }

journal.window.import.detail.merge.owner.collision = journal นี้เป็นของ { $journal_owner } ส่วน journal ที่นำเข้าระบุว่า { $archive_owner } เป็นเจ้าของ เจ้าของ journal นี้ยังเป็นคนเดิม ส่วนอีกคนเข้ามาเป็นเอนทิตีทั่วไป

journal.window.import.detail.merge.owner.collision.staged = journal นี้เป็นของ { $journal_owner } ส่วน journal ที่นำเข้าระบุว่า { $archive_owner } เป็นเจ้าของ เจ้าของ journal นี้ยังเป็นคนเดิม ข้อมูลของอีกคนถูกพักไว้และไม่ได้เพิ่มลงใน journal นี้

journal.window.import.detail.merge.skipped = { $quantity ->
       *[other] ข้ามแล้ว { $count } รายการ
    }

journal.window.import.detail.merge.staged = { $quantity ->
       *[other] พักไว้ { $count } รายการ ไม่ได้เพิ่ม
    }

journal.window.import.detail.merge.staged.omitted = { $quantity ->
       *[other] พักไว้อีก { $count } รายการ
    }

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable = { $quantity ->
       *[other] ดึงข้อมูลไม่ได้ { $count } หน้า
    }

journal.window.import.detail.preview.recordings = { $recording_quantity ->
   *[other] { $day_quantity ->
       *[other] { $recordings } ช่วงใน { $days } วัน
    }
    }

journal.window.import.detail.provenance.importer = ตัวนำเข้า { $source_type }

journal.window.import.detail.provenance.processed = ประมวลผลแล้วเมื่อ { $finished_at }

journal.window.import.drop.already.imported = อยู่ใน journal ของคุณแล้ว

journal.window.import.drop.analyzing = กำลังตรวจสอบ { $filename }…

journal.window.import.drop.aria = วางไฟล์เพื่อนำเข้า

journal.window.import.drop.choose = เลือกไฟล์…

journal.window.import.drop.clear = ล้าง

journal.window.import.drop.confirm.cta = ยืนยันรายละเอียด

journal.window.import.drop.continue.cta = ดำเนินการต่อด้วย { $source }

journal.window.import.drop.error.generic = อ่านไฟล์นี้ไม่ได้ ลองอีกครั้ง

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = วางไฟล์ที่นี่

journal.window.import.drop.open.existing = เปิดการนำเข้าที่มีอยู่

journal.window.import.drop.override.error = สลับตัวนำเข้าไม่ได้ ลองอีกครั้ง

journal.window.import.drop.override.label = ตัวนำเข้าไม่ตรงหรือ?

journal.window.import.drop.override.saving = กำลังสลับตัวนำเข้า…

journal.window.import.drop.paste = วางข้อความ

journal.window.import.drop.recognized = พบว่าเป็น { $source } · { $filename }

journal.window.import.drop.review.cta = ตรวจทานก่อนนำเข้า

journal.window.import.drop.subtitle = Day One, Google Takeout, ChatGPT, PDF, เสียง หรือรูปภาพ journal ของคุณจะระบุประเภทให้เอง

journal.window.import.drop.sync.prompt.ics.body = คุณนำเข้ากิจกรรมในปฏิทินแบบต่อเนื่องจากแอป solstone บน iphone, ipad หรือ android หรือจะนำเข้าไฟล์นี้ครั้งเดียวก็ได้

journal.window.import.drop.sync.prompt.ics.heading = นำเข้ากิจกรรมปฏิทินแบบต่อเนื่อง หรือนำเข้าไฟล์นี้ครั้งเดียว?

journal.window.import.drop.sync.prompt.ics.once = นำเข้าไฟล์นี้ครั้งเดียว

journal.window.import.drop.sync.prompt.ics.sync = ดูปฏิทินในแหล่งข้อมูล

journal.window.import.field.label.context = บริบท

journal.window.import.field.label.date = วันที่

journal.window.import.field.label.keep.originals = เก็บไฟล์ต้นฉบับ

journal.window.import.field.label.manifest.filename = ชื่อไฟล์แมนิเฟสต์

journal.window.import.field.label.source = แหล่งข้อมูล

journal.window.import.field.label.time.zone.in.recording.filenames = เขตเวลาในชื่อไฟล์ที่บันทึกไว้

journal.window.import.field.placeholder.e.g.paste.from.notes.app = เช่น วางจากแอปโน้ต

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = เช่น Rae กินมื้อกลางวันกับ Joe

journal.window.import.field.placeholder.e.g.weekly.planning = เช่น วางแผนรายสัปดาห์

journal.window.import.field.placeholder.paste.text.here = วางข้อความที่นี่…

journal.window.import.field.placeholder.search.items = ค้นหารายการ…

journal.window.import.guide.apple.health.line1 = รับไฟล์ส่งออกจาก { $slot1 }

journal.window.import.guide.apple.health.line11 = ก่อนนำเข้า

journal.window.import.guide.apple.health.line13 = การนำเข้านี้อ่านการออกกำลังกาย การนอนหลับ เวลาฝึกสติ อัตราการเต้นของหัวใจและค่าที่วัดอื่น ๆ ยอดรวมรายวัน เช่น จำนวนก้าวและระยะทาง รวมถึงรายการที่บันทึก เช่น อาหารและอาการ ข้อมูลอื่นในไฟล์ส่งออกจะถูกเว้นไว้ สรุปจะระบุประเภทข้อมูลอื่นที่ข้าม ข้อมูลที่นำเข้าจะเก็บในโฟลเดอร์ journal จึงไปกับทุกสำเนาของโฟลเดอร์ และรวมอยู่ในข้อมูลสำรองที่เข้ารหัสหากคุณใช้ ระบบจะไม่เก็บไฟล์ส่งออกหลังนำเข้า

journal.window.import.guide.apple.health.line15 = การนำเข้าไฟล์ส่งออกเดิมอีกครั้งจะนำกลับมาเฉพาะสิ่งที่คุณลบ ส่วนไฟล์ส่งออกที่ใหม่กว่าจะเพิ่มข้อมูลใหม่ด้วย วันที่คุณซ่อนในหน้าร่างกายจะยังซ่อนอยู่

journal.window.import.guide.apple.health.line3.v2 = เปิดแอป **สุขภาพ** บน iphone ของคุณ

journal.window.import.guide.apple.health.line4.v2 = แตะ **สรุป** แล้วแตะรูปของคุณหรืออักษรย่อที่มุมขวาบน

journal.window.import.guide.apple.health.line5.v2 = แตะ **ส่งออกข้อมูลสุขภาพทั้งหมด** แล้วแตะ **ส่งออก** ประวัติที่ยาวอาจใช้เวลาสักพัก เปิดแอปไว้จนกว่าจะเสร็จ

journal.window.import.guide.apple.health.line6 = ส่ง { $slot1 } ไปยังอุปกรณ์ที่คุณกำลังอัปโหลด ใช้ { $slot2 } ส่งไปยัง mac หรือบันทึกลงแอปไฟล์แล้วคัดลอกข้ามมาก็ได้

journal.window.import.guide.apple.health.line7 = อัปโหลดที่นี่

journal.window.import.guide.apple.health.line9 = หากส่งออกเสร็จแทบจะทันทีและไฟล์เล็กมาก การส่งออกไม่สำเร็จ ให้ส่งออกอีกครั้ง

journal.window.import.guide.apple.journal.line1 = รับไฟล์ส่งออกจาก { $slot1 }

journal.window.import.guide.apple.journal.line11 = การนำเข้าไฟล์ส่งออกเดิมอีกครั้งจะข้ามรายการ รูปภาพ และเสียงบันทึก ที่มีอยู่ที่นี่แล้ว ส่วนไฟล์ส่งออกใหม่จะเพิ่มสิ่งที่เปลี่ยนไปหรือสิ่งใหม่ จะไม่เก็บไฟล์ส่งออกไว้หลังนำเข้าเสร็จ

journal.window.import.guide.apple.journal.line3.v2 = บน iphone หรือ ipad เปิด **การตั้งค่า** แตะ **แอป** แตะแอป **บันทึก** จากนั้นแตะ **ส่งออกรายการบันทึกทั้งหมด** แล้วบันทึกโฟลเดอร์ { $slot1 } ลงในแอป **ไฟล์**

journal.window.import.guide.apple.journal.line4.v2 = บน mac เปิดแอป **บันทึก** เลือก **ไฟล์ > ส่งออก** แล้วบันทึกโฟลเดอร์ { $slot1 }

journal.window.import.guide.apple.journal.line5 = บีบอัดโฟลเดอร์ { $slot1 } เป็น .zip เพื่ออัปโหลดที่นี่ หรือนำเข้าโฟลเดอร์ผ่านแอป solstone บน iphone ipad หรือ mac ของคุณ

journal.window.import.guide.apple.journal.line7 = ก่อนนำเข้า

journal.window.import.guide.apple.journal.line9 = การนำเข้านี้อ่านรายการ ข้อความแจ้ง อารมณ์ สถานที่ การ์ดออกกำลังกาย รูปภาพ และไฟล์เสียงที่บันทึกไว้ โดยจะถอดเสียงในเบื้องหลัง หากต้องการรวมรูปภาพ HEIC ให้นำเข้าโฟลเดอร์ผ่านแอป solstone บน iphone ipad หรือ mac ของคุณ ซึ่งจะแปลงเป็น JPEG ก่อนรูปเข้า journal ของคุณ การอัปโหลดไฟล์ .zip โดยตรงจะข้ามรูปภาพ HEIC และแจ้งจำนวนที่เว้นไว้แล้ว

journal.window.import.guide.chatgpt.line1 = ส่งออกประวัติจาก { $slot1 }

journal.window.import.guide.chatgpt.line3 = เปิด [{ $slot1 }]({ $slot2 })

journal.window.import.guide.chatgpt.line4 = คลิกไอคอนโปรไฟล์ที่มุมซ้ายล่าง

journal.window.import.guide.chatgpt.line5 = เลือก { $slot1 }

journal.window.import.guide.chatgpt.line6 = ไปที่ { $slot1 }

journal.window.import.guide.chatgpt.line7 = คลิก { $slot1 }

journal.window.import.guide.chatgpt.line8 = คุณจะได้รับอีเมลพร้อมลิงก์ดาวน์โหลด ซึ่งอาจใช้เวลาสองสามนาที

journal.window.import.guide.chatgpt.line9 = ดาวน์โหลดไฟล์ { $slot1 } จากอีเมล

journal.window.import.guide.claude.line1 = ส่งออกประวัติจาก { $slot1 }

journal.window.import.guide.claude.line3 = เปิด [{ $slot1 }]({ $slot2 })

journal.window.import.guide.claude.line4 = คลิกไอคอนโปรไฟล์ที่มุมซ้ายล่าง

journal.window.import.guide.claude.line5 = เลือก { $slot1 }

journal.window.import.guide.claude.line6 = เลือก { $slot1 } ในแถบด้านข้าง แล้วเลื่อนไปที่ส่วน { $slot2 }

journal.window.import.guide.claude.line7 = คลิก { $slot1 }

journal.window.import.guide.claude.line8 = คุณจะได้รับอีเมลพร้อมลิงก์ดาวน์โหลด

journal.window.import.guide.claude.line9 = ดาวน์โหลดไฟล์ { $slot1 } จากอีเมล

journal.window.import.guide.day.one.copy = การเก็บไฟล์ต้นฉบับจะบันทึก { $slot1 } ทั้งไฟล์ รวมทั้งรายการนอกช่วงวันที่ที่คุณเลือก

journal.window.import.guide.day.one.export = ใน { $slot1 } ให้ส่งออก journal ของคุณเป็น { $slot2 } และรวมสื่อที่ต้องการนำเข้า เก็บไฟล์ส่งออกไว้เป็นไฟล์ ZIP

journal.window.import.guide.day.one.review = เมื่อ journal ตรวจสอบ { $slot1 } แล้ว เลือกช่วงวันที่เพื่อดูว่าการนำเข้าจะเปลี่ยนกี่วัน

journal.window.import.guide.daylio.export = ใน { $slot1 } เปิด { $slot2 } จากนั้น { $slot3 } แล้วเลือก { $slot4 }

journal.window.import.guide.daylio.media = รูปภาพและบันทึกเสียงจะยังอยู่ใน { $slot1 } ส่วน { $slot2 } จะมีรายการของคุณเป็นข้อความ

journal.window.import.guide.daylio.share = แชร์ไฟล์ไปยังแอป solstone หรือเลือกที่นี่

journal.window.import.guide.daylio.title = รับไฟล์ส่งออกจาก { $slot1 }

journal.window.import.guide.facebook.download = { $slot1 } จะแจ้งให้คุณทราบเมื่อไฟล์พร้อม ดาวน์โหลดโดยเร็ว เพราะลิงก์มีวันหมดอายุ

journal.window.import.guide.facebook.encrypted = แชท { $slot1 } ที่เข้ารหัสจากต้นทางถึงปลายทางจะมาในไฟล์ดาวน์โหลดแยก การนำเข้านี้ไม่รองรับ { $slot2 } นั้น

journal.window.import.guide.facebook.format = เลือก { $slot1 } เป็นรูปแบบ และเลือกช่วงวันที่เป็นทั้งหมด ค่าที่ตั้งไว้อาจเป็นอย่างอื่น

journal.window.import.guide.facebook.left = journal ของคุณเก็บสำเนาขนาดเล็กของรูปภาพในโพสต์และอัลบั้ม และในแชทด้วยหากคุณเลือก การนำเข้านี้ไม่รวมวิดีโอ ข้อความเสียงของ { $slot1 } หรือรูปภาพขนาดเต็ม

journal.window.import.guide.facebook.open = ใน { $slot1 } เปิดการตั้งค่าแล้วมองหาตัวเลือกสำหรับส่งออกข้อมูลของคุณ เลือกส่งออกไปยังอุปกรณ์ของคุณ

journal.window.import.guide.facebook.several = หากได้รับ { $slot1 } มากกว่าหนึ่งไฟล์ ให้เริ่มจากไฟล์ที่มีโพสต์หรือแชทของคุณ คุณเพิ่มไฟล์ที่มีแค่รูปภาพและวิดีโอเข้าไปได้ก่อนเริ่มนำเข้า

journal.window.import.guide.facebook.sign.in = journal ของคุณไม่เก็บ { $slot1 } ไว้หลังนำเข้า ไฟล์ที่คุณดาวน์โหลดอาจมีข้อมูลการลงชื่อเข้าใช้ { $slot2 } ที่บันทึกไว้ จึงควรลบเมื่อเสร็จแล้ว

journal.window.import.guide.gemini.line1 = ส่งออกประวัติจาก { $slot1 }

journal.window.import.guide.gemini.line10 = ดาวน์โหลดไฟล์ { $slot1 } เมื่อพร้อม

journal.window.import.guide.gemini.line3 = ไปที่ [{ $slot1 }]({ $slot2 })

journal.window.import.guide.gemini.line4 = คลิก { $slot1 }

journal.window.import.guide.gemini.line5 = เลื่อนลงแล้วเลือกเฉพาะ { $slot1 }

journal.window.import.guide.gemini.line6 = คลิก { $slot1 } แล้วเลิกเลือกทุกอย่างยกเว้น { $slot2 }

journal.window.import.guide.gemini.line7 = คลิก { $slot1 } จากนั้นเลื่อนลงแล้วคลิก { $slot2 }

journal.window.import.guide.gemini.line8 = เลือก { $slot1 } ประเภทไฟล์ { $slot2 } และขนาดที่ต้องการ

journal.window.import.guide.gemini.line9 = คลิก { $slot1 } อาจใช้เวลาตั้งแต่ไม่กี่นาทีถึงหลายชั่วโมงตามความยาวของประวัติ

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = เลือกปฏิทินที่ต้องการส่งออกในแถบด้านข้าง

journal.window.import.guide.ics.line11 = ไปที่ { $slot1 }

journal.window.import.guide.ics.line12 = บันทึกไฟล์ { $slot1 }

journal.window.import.guide.ics.line13 = อัปโหลดที่นี่

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = เปิด [ปฏิทิน { $slot1 }]({ $slot2 })

journal.window.import.guide.ics.line18 = ไปที่ { $slot1 }

journal.window.import.guide.ics.line19 = เลือก { $slot1 }

journal.window.import.guide.ics.line20 = ใน { $slot1 } ให้เลือกปฏิทินแล้วเลือก { $slot2 }

journal.window.import.guide.ics.line21 = คลิกลิงก์ { $slot1 } เพื่อดาวน์โหลด

journal.window.import.guide.ics.line22 = อัปโหลดไฟล์ { $slot1 } ที่นี่

journal.window.import.guide.ics.line3 = เปิด [การตั้งค่า { $slot1 }]({ $slot2 })

journal.window.import.guide.ics.line4 = คลิก { $slot1 } เพื่อดาวน์โหลดไฟล์ { $slot2 } ที่มีไฟล์ { $slot3 } ของแต่ละปฏิทิน

journal.window.import.guide.ics.line5 = อัปโหลดไฟล์ { $slot1 } ที่นี่

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = เปิดแอป { $slot1 } บน Mac ของคุณ

journal.window.import.guide.journal.archive.line1 = การย้าย journal

journal.window.import.guide.journal.archive.line3 = เปิดหน้านำเข้าใน journal ที่ต้องการย้าย

journal.window.import.guide.journal.archive.line4 = เลือก { $slot1 } แล้วเลือก { $slot2 }

journal.window.import.guide.journal.archive.line5 = นำ { $slot1 } ที่ดาวน์โหลดมาไว้ใน journal นี้

journal.window.import.guide.journal.archive.line6 = อัปโหลด { $slot1 } ที่นี่ เลือก { $slot2 } เพื่อตรวจดูวันที่อยู่ในไฟล์ แล้วเลือก { $slot3 } เพื่อรวม

journal.window.import.guide.journal.archive.line8 = หาก journal อื่นอยู่บนเครื่องอื่น ให้ดาวน์โหลด { $slot1 } จากหน้านำเข้าของ journal นั้นก่อน แล้วอัปโหลดที่นี่

journal.window.import.guide.journal.archive.v2.heading = รวมไฟล์ส่งออกของ journal อื่น

journal.window.import.guide.journal.archive.v2.intro = การรวมจะเพิ่มข้อมูลลงใน journal นี้และย้อนกลับไม่ได้

journal.window.import.guide.journal.archive.v2.note = ไฟล์ .zip เป็นสำเนา journal ที่อ่านได้ นำออกจากรายการดาวน์โหลดเมื่อรวมเสร็จ

journal.window.import.guide.journal.archive.v2.step1 = เปิดหน้าส่งออกใน journal อีกชุดเพื่อเตรียมสำเนา .zip แบบเต็ม

journal.window.import.guide.journal.archive.v2.step2 = นำไฟล์ .zip นั้นมายังเครื่องนี้และอัปโหลดด้านล่าง

journal.window.import.guide.journal.archive.v2.step3 = เลือก "ดูตัวอย่าง" เพื่อตรวจดูข้อมูล แล้วจึงยืนยันเพื่อรวมเข้ากับ journal นี้

journal.window.import.guide.linkedin.also = การนำเข้านี้ยังนำเข้าบทความ คำแนะนำ และโปรไฟล์ของคุณ รวมถึงแชตที่คุณเขียนด้วย

journal.window.import.guide.linkedin.choose = เลือกไฟล์เก็บถาวรข้อมูลชุดที่ใหญ่กว่า แล้วส่งคำขอ ตัวเลือกที่เล็กกว่าไม่รวมโพสต์ ความคิดเห็น และการแสดงความรู้สึกของคุณ

journal.window.import.guide.linkedin.discard = journal ของคุณไม่เก็บ { $slot1 } ไว้หลังนำเข้า ไฟล์ที่คุณดาวน์โหลดอาจยังมีข้อความและรายละเอียดบัญชีของคุณอยู่ จึงควรลบเมื่อเสร็จแล้ว

journal.window.import.guide.linkedin.download = ดาวน์โหลด { $slot1 } โดยเร็วหลังได้รับอีเมลฉบับนั้น ลิงก์จะใช้ไม่ได้หลังจาก 72 ชั่วโมง

journal.window.import.guide.linkedin.left = การนำเข้านี้ไม่รวมรูปภาพ วิดีโอ หรือไฟล์ที่ส่งในข้อความ

journal.window.import.guide.linkedin.open = บนคอมพิวเตอร์ เปิดการตั้งค่าความเป็นส่วนตัวของข้อมูลบน { $slot1 } แล้วมองหาตัวเลือกสำหรับรับสำเนาข้อมูลของคุณ

journal.window.import.guide.linkedin.wait = { $slot1 } อาจส่งอีเมลฉบับหนึ่งภายในไม่กี่นาที และอีกฉบับภายในไม่เกิน 2 วันหลังจากนั้น รอฉบับที่สอง ซึ่งมีข้อมูลครบทั้งหมด

journal.window.import.guide.mem.open = ใน { $slot1 } บนคอมพิวเตอร์ เปิดการตั้งค่า เลือก "{ $slot2 }" แล้วเลือก "{ $slot3 }"

journal.window.import.guide.mem.choose = เลือก "{ $slot1 }" แล้วเริ่มการส่งออก

journal.window.import.guide.mem.download = เมื่อพร้อมแล้ว ดาวน์โหลด { $slot1 } แล้วนำเข้าตามเดิม ไม่ต้องแตกไฟล์

journal.window.import.guide.mem.also = โน้ตแต่ละรายการจะอยู่ในวันที่คุณสร้างใน { $slot1 } พร้อมชื่อคอลเลกชันของโน้ตนั้น รูปภาพของโน้ตจะอยู่ในวันเดียวกัน บทถอดเสียงการประชุมจะนำเข้าเมื่ออยู่ในโน้ต หรืออยู่ในไฟล์ข้อความที่โน้ตลิงก์ถึง

journal.window.import.guide.mem.left = ยังนำเข้าไฟล์บันทึกเสียง PDF และไฟล์อื่นไม่ได้ หากต้องการเก็บไฟล์บันทึกเสียงไว้ ให้ส่งออกอีกครั้งโดยเลือกไฟล์บันทึกเสียงด้วย แล้วเก็บ { $slot1 } นั้นไว้

journal.window.import.guide.mem.discard = journal ของคุณจะลบสำเนา { $slot1 } หลังนำเข้า เก็บไฟล์ที่คุณดาวน์โหลดไว้ { $slot2 } จะปิดตัวในวันที่ 15 มกราคม 2027 และหลังจากนั้นคุณจะส่งออกอีกไม่ได้

journal.window.import.guide.step.number = ขั้นตอนที่ { $step_number }

journal.window.import.guide.strava.line1 = รับไฟล์ดาวน์โหลดจาก { $slot1 }

journal.window.import.guide.strava.line10 = ไฟล์ดาวน์โหลดอาจมีขนาดใหญ่เพราะมีรูปภาพและข้อมูลอื่น ๆ การนำเข้านี้เปิดเฉพาะรายการการออกกำลังกายในไฟล์ { $slot1 } หากไม่ต้องการอัปโหลดส่วนที่เหลือ ให้แตกไฟล์แล้วอัปโหลดเฉพาะไฟล์นั้น

journal.window.import.guide.strava.line12 = ก่อนนำเข้า

journal.window.import.guide.strava.line14 = ข้อมูลการออกกำลังกายนี้จะเก็บในโฟลเดอร์ journal จึงไปกับทุกสำเนาของโฟลเดอร์ และรวมอยู่ในข้อมูลสำรองที่เข้ารหัสหากคุณใช้ ระบบจะไม่เก็บไฟล์ดาวน์โหลดจาก { $slot1 } หลังนำเข้า

journal.window.import.guide.strava.line3 = ลงชื่อเข้าใช้ที่ strava.com บนคอมพิวเตอร์ { $slot1 } ให้ดาวน์โหลดผ่านเว็บไซต์เท่านั้น แอปไม่มีตัวเลือกนี้

journal.window.import.guide.strava.line4 = วางตัวชี้บนชื่อคุณที่มุมขวาบนแล้วเลือก { $slot1 }

journal.window.import.guide.strava.line5 = เลือก { $slot1 } แล้วเลือก { $slot2 } ใต้ { $slot3 }

journal.window.import.guide.strava.line6 = เลือก { $slot1 }

journal.window.import.guide.strava.line7 = { $slot1 } จะส่งลิงก์ทางอีเมล ซึ่งอาจใช้เวลาหลายชั่วโมง ดาวน์โหลดไฟล์ { $slot2 }

journal.window.import.guide.strava.line8 = อัปโหลดที่นี่

journal.window.import.handoff.busy = แอปยังเพิ่มไฟล์อยู่ ลองอีกครั้งในอีกสักครู่

journal.window.import.handoff.cancelled = ไม่ได้เลือกไฟล์

journal.window.import.handoff.date = เลือกวันที่หรือเว้นว่างไว้ให้ journal เลือก

journal.window.import.handoff.delivered = { $name } ส่งถึง journal ของคุณแล้ว

journal.window.import.handoff.device = จาก { $device }

journal.window.import.handoff.health.expiry = ตรวจทานไฟล์ส่งออกนี้ภายใน 1 ชั่วโมง ก่อนที่ journal จะนำสำเนาที่รออยู่ออก

journal.window.import.handoff.health.review = ตรวจทานการนำเข้าจาก Apple Health

journal.window.import.handoff.health.unavailable = เปิดไฟล์ส่งออกนี้ไม่ได้ เลือกอีกครั้งเพื่อตรวจทาน

journal.window.import.handoff.notebook = ชื่อสมุดบันทึก (ไม่บังคับ)

journal.window.import.handoff.origin.android = จากแอป solstone สำหรับ android

journal.window.import.handoff.origin.browser = จากเบราว์เซอร์ของคุณ

journal.window.import.handoff.origin.cli = จากบรรทัดคำสั่ง

journal.window.import.handoff.origin.desktop = จากคอมพิวเตอร์

journal.window.import.handoff.origin.ios = จากแอป solstone สำหรับ iphone และ ipad

journal.window.import.handoff.origin.linux = จากแอป solstone สำหรับ linux

journal.window.import.handoff.origin.macos = จากแอป solstone สำหรับ mac

journal.window.import.handoff.origin.mobile = จากอุปกรณ์เคลื่อนที่

journal.window.import.handoff.origin.windows = จากแอป solstone สำหรับ windows

journal.window.import.handoff.refused = แอปเพิ่มไฟล์นี้ไม่ได้ ลองอีกครั้ง

journal.window.import.handoff.sending = กำลังส่ง { $name }

journal.window.import.handoff.waiting = รอส่ง { $name }

journal.window.import.history.archive.left.out = { $quantity ->
       *[other] เว้นไฟล์ในคลังไว้ { $count } ไฟล์
    }

journal.window.import.history.archive.processing = { $quantity ->
       *[other] รอประมวลผล { $count } รายการ
    }

journal.window.import.history.archive.rejected = { $quantity ->
       *[other] ถูกปฏิเสธ { $count } ส่วน
    }

journal.window.import.history.archive.remaining = { $quantity ->
       *[other] เหลือให้บันทึก { $count } รายการ
    }

journal.window.import.history.archive.saved = { $quantity ->
       *[other] บันทึกแล้ว { $count } ส่วน
    }

journal.window.import.history.archive.unavailable = { $quantity ->
       *[other] ใช้งานไม่ได้ { $count } รายการ
    }

journal.window.import.history.count.entries.unknown = { $import_quantity ->
    *[other] การนำเข้า { $imports } รายการ ไม่มีข้อมูลจำนวน
}

journal.window.import.history.count.summary = { $import_quantity ->
   *[other] { $entry_quantity ->
       *[other] การนำเข้า { $imports } รายการ · ข้อมูล { $entries } รายการ
    }
    }

journal.window.import.history.load.more.count = { $total_quantity ->
   *[other] { $shown_quantity ->
       *[other] โหลดเพิ่ม (แสดง { $shown_count } จาก { $total_count })
    }
    }

journal.window.import.history.stalled.import = ค้าง: ไม่มีความคืบหน้าเป็นเวลา 10 นาที รหัสการนำเข้า: { $import_id }

journal.window.import.import.delete.copy.back.back = ย้อนกลับ

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = ข้อมูลร่างกายที่นำเข้ามา

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = กำลังย้ายหรือลบรายการนี้ถาวรอยู่แล้ว โหลดใหม่ในอีก 1 นาทีเพื่อตรวจสอบ

journal.window.import.import.delete.copy.cancel.cancel = ยกเลิก

journal.window.import.import.delete.copy.delete.delete = ลบ

journal.window.import.import.delete.copy.done.done = เสร็จสิ้น

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = รายการนี้ยังไม่ถูกลบถาวร เพราะกำลังนำเข้า ลองอีกครั้งเมื่อนำเข้าเสร็จ

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = รายการนี้ยังไม่ถูกลบถาวร ลองอีกครั้ง

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = วันที่คุณซ่อนในหน้าร่างกายจะยังซ่อนอยู่เมื่อนำเข้าหรือซิงก์อีกครั้ง

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = รายการนี้ยังไม่ได้ย้าย เพราะกำลังนำเข้า ลองอีกครั้งเมื่อนำเข้าเสร็จ

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = รายการนี้อาจกลับมาอยู่ใน journal ของคุณแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = รายการนี้อาจถูกลบถาวรแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = รายการนี้อาจอยู่ในถังขยะแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = รายการนี้กลับมาอยู่ใน journal ของคุณแล้ว

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = รายการนี้อยู่ในถังขยะ คุณลองอีกครั้งจากถังขยะได้

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = รายการนี้ยังอยู่ในถังขยะ คุณลองอีกครั้งจากถังขยะได้

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = รายการนี้ยังอยู่ใน journal ของคุณ

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = รายการเหล่านี้อาจกลับมาอยู่ใน journal ของคุณแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = รายการเหล่านี้อาจถูกลบถาวรแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = รายการเหล่านี้อาจอยู่ในถังขยะแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = รายการเหล่านี้กลับมาอยู่ใน journal ของคุณแล้ว

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = รายการเหล่านี้ยังอยู่ในถังขยะ คุณลองอีกครั้งจากถังขยะได้

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = ช่วงของการนำเข้านี้ที่อยู่ในถังขยะแยกกันจะถูกลบถาวรไปด้วย

journal.window.import.import.delete.copy.opentrash.open.trash = เปิดถังขยะ

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = ไฟล์ต้นฉบับที่เก็บไว้

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = รายการนี้ยังไม่ได้ย้าย ลองอีกครั้ง

journal.window.import.import.delete.copy.recover.recover = กู้คืน

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = แถวของรายการนี้ในประวัติการนำเข้าของคุณ

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = ช่วงที่นำเข้ามา

journal.window.import.import.delete.copy.select.select = เลือก

journal.window.import.import.delete.copy.selectall.select.all = เลือกทั้งหมด

journal.window.import.import.delete.copy.title.couldn.t.erase.those = ลบรายการเหล่านั้นถาวรไม่ได้

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = ย้ายรายการนั้นไปถังขยะไม่ได้

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = ย้ายรายการเหล่านั้นไปถังขยะไม่ได้

journal.window.import.import.delete.copy.title.couldn.t.recover.those = กู้คืนรายการเหล่านั้นไม่ได้

journal.window.import.import.delete.copy.title.moved.to.the.trash = ย้ายไปถังขยะแล้ว

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = journal ของคุณไม่ตอบกลับ

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = การออกกำลังกายที่นำเข้ามา

journal.window.import.import.source.names.audio.archive.audio.archive = คลังไฟล์เสียง

journal.window.import.import.source.names.audio.audio.folder = โฟลเดอร์เสียง

journal.window.import.import.source.names.document.document = เอกสาร

journal.window.import.import.source.names.ics.calendar = ปฏิทิน

journal.window.import.import.source.names.image.image = รูปภาพ

journal.window.import.import.source.names.journal.archive.journal = journal

journal.window.import.import.source.names.quick.quick.import = นำเข้าด่วน

journal.window.import.import.source.names.recording.meeting.audio = เสียงการประชุม

journal.window.import.import.source.names.text.text = ข้อความ

journal.window.import.import.view.choose.the.time.zone.in.the = เลือกเขตเวลาที่ใช้ในชื่อไฟล์ที่บันทึกไว้ หรือป้อนชื่อไฟล์แมนิเฟสต์

journal.window.import.import.view.could.not.read.the.archive.size = อ่านขนาดไฟล์เก็บถาวรไม่ได้

journal.window.import.import.view.could.not.read.the.import.size = อ่านขนาดการนำเข้าไม่ได้

journal.window.import.import.view.import.failed = นำเข้าไม่สำเร็จ

journal.window.import.import.view.import.status.unavailable = ไม่มีข้อมูลสถานะการนำเข้า

journal.window.import.import.view.import.unconfirmed = ยังไม่ได้ยืนยันการนำเข้า

journal.window.import.import.view.nothing.new = ไม่มีข้อมูลใหม่

journal.window.import.import.view.path.not.found = ไม่พบพาธ

journal.window.import.import.view.please.enter.the.path.to.your = ป้อนพาธไปยังโฟลเดอร์ของคุณ

journal.window.import.import.view.please.select.a.file.to.import = เลือกไฟล์ที่จะนำเข้า

journal.window.import.import.view.recordings.saved = บันทึกการนำเข้าแล้ว

journal.window.import.import.view.recordings.saved.processing.continues = บันทึกไฟล์แล้ว กำลังประมวลผลต่อ

journal.window.import.import.view.validation.failed = ตรวจสอบความถูกต้องไม่สำเร็จ

journal.window.import.journal.archive.confirm.action = รวมเข้า journal

journal.window.import.journal.archive.confirm.body.days = { $days_quantity ->
       *[other] การรวมจะเพิ่มข้อมูล { $days } วัน ผู้คน facet และรายการนำเข้าใน journal นี้ การรวมนี้ย้อนกลับหรือนำออกเป็นการนำเข้ารายการเดียวไม่ได้ การตั้งค่า การเชื่อมต่อ และข้อมูลสำรองของ journal นี้จะยังเหมือนเดิม
    }

journal.window.import.journal.archive.confirm.body.generic = การรวมจะเพิ่มข้อมูลรายวัน ผู้คน facet และรายการนำเข้าใน journal นี้ การรวมนี้ย้อนกลับหรือนำออกเป็นการนำเข้ารายการเดียวไม่ได้ การตั้งค่า การเชื่อมต่อ และข้อมูลสำรองของ journal นี้จะยังเหมือนเดิม

journal.window.import.journal.archive.confirm.cancel = เก็บแยกไว้

journal.window.import.journal.archive.confirm.title = รวมไฟล์ส่งออกนี้เข้ากับ journal ของคุณไหม?

journal.window.import.journal.archive.start.merge = เริ่มการรวม

journal.window.import.keep.description = นำเข้าโน้ต เช็กลิสต์ และไฟล์แนบของ Google Keep รวมถึงบล็อก Blogger จากข้อมูลส่งออกของ Google Takeout

journal.window.import.keep.guide = ใน Google Takeout เลือก Keep หรือ Blogger หรือทั้งสองอย่าง แล้วส่งออกเป็น ZIP จากนั้นเลือกไฟล์ ZIP ที่นี่ คุณตรวจทานได้ว่าจะนำเข้าข้อมูลใดบ้าง และสำหรับโน้ต Keep ยังเลือกได้ว่าจะเก็บสำเนาไฟล์แนบหรือไม่

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = เลือก ZIP ของ Google Takeout

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.link.label.back.to.imports = ← กลับไปยังการนำเข้า

journal.window.import.link.label.back.to.sources = ← กลับไปยังแหล่งข้อมูล

journal.window.import.link.label.browse.by.kind = เลือกดูตามประเภท

journal.window.import.link.label.browse.what.was.imported = เรียกดูข้อมูลที่นำเข้าแล้ว →

journal.window.import.link.label.choose.a.source = เลือกแหล่งข้อมูล →

journal.window.import.link.label.download.this.journal = ดาวน์โหลด journal นี้

journal.window.import.link.label.import.another.source = นำเข้าจากแหล่งข้อมูลอื่น

journal.window.import.link.label.open.export = เปิดหน้าส่งออก

journal.window.import.link.label.see.it.in.the.body.app = ดูในหน้าร่างกาย →

journal.window.import.link.label.see.when.your.devices.last.added.something = ดูว่าอุปกรณ์เพิ่มข้อมูลครั้งล่าสุดเมื่อใด →

journal.window.import.link.label.view.imported.content = ดูเนื้อหาที่นำเข้า

journal.window.import.option.label.all.months = ทุกเดือน

journal.window.import.option.label.all.sources = ทุกแหล่งข้อมูล

journal.window.import.option.label.choose.a.time.zone = เลือกเขตเวลา

journal.window.import.owner.desc.import.from.any.source.above = นำเข้าจากแหล่งข้อมูลใดก็ได้ด้านบน

journal.window.import.owner.heading.couldn.t.load.your.import.history = โหลดประวัติการนำเข้าของคุณไม่ได้

journal.window.import.owner.heading.no.imports.match.this.filter = ไม่มีการนำเข้าที่ตรงกับตัวกรองนี้

journal.window.import.owner.heading.no.imports.yet = ยังไม่มีการนำเข้า

journal.window.import.owner.message.check.your.import.history.before.trying = ตรวจสอบประวัติการนำเข้าก่อนลองอีกครั้ง

journal.window.import.owner.title.upload.interrupted = การอัปโหลดถูกขัดจังหวะ

journal.window.import.ox.detail.add.zip.adding = กำลังเพิ่มรูปภาพจาก { $slot1 } นั้น…

journal.window.import.ox.detail.add.zip.button = เพิ่ม { $slot1 } อีกไฟล์

journal.window.import.ox.detail.add.zip.done = คุณเพิ่ม { $slot1 } รูปภาพในการนำเข้านี้แล้ว

journal.window.import.ox.detail.add.zip.hint = { $slot2 } อาจแบ่งไฟล์ส่งออกหนึ่งชุดเป็นหลาย { $slot1 } เพิ่มไฟล์ที่มีแค่รูปภาพและวิดีโอที่นี่ก่อนเริ่มนำเข้า

journal.window.import.ox.detail.back.to.imports = กลับไปยังการนำเข้า

journal.window.import.ox.detail.checking = กำลังตรวจสอบข้อมูลใน { $name }…

journal.window.import.ox.detail.context.hint = โน้ตสั้น ๆ ว่าสิ่งนี้คืออะไร เพื่อให้ค้นหาได้ง่ายขึ้นภายหลัง

journal.window.import.ox.detail.context.label = บริบท (ไม่บังคับ)

journal.window.import.ox.detail.discard.body = การดำเนินการนี้จะนำไฟล์ที่ยังไม่ได้เริ่มออกจาก journal ของคุณ ยังไม่มีข้อมูลที่นำเข้า

journal.window.import.ox.detail.discard.button = ทิ้งสำเนาที่รออยู่

journal.window.import.ox.detail.discard.cancel = ยกเลิก

journal.window.import.ox.detail.discard.confirm = ทิ้ง

journal.window.import.ox.detail.discard.title = ทิ้งสำเนาที่รออยู่นี้ไหม?

journal.window.import.ox.detail.expired.badge = หมดอายุ

journal.window.import.ox.detail.expired.body = ระบบนำสำเนาที่รออยู่ออกแล้ว เพราะไม่ได้เริ่มภายใน 1 ชั่วโมง

journal.window.import.ox.detail.expired.recovery = หากเพิ่มจากแอป solstone ให้เปิดหน้านำเข้าในแอปเพื่อส่งอีกครั้ง หรือกลับไปยังหน้านำเข้าเพื่อเลือกไฟล์อีกครั้ง

journal.window.import.ox.detail.expiry.note = หากออกโดยไม่เริ่มนำเข้า journal จะนำสำเนาที่รออยู่ออกหลังผ่านไป 1 ชั่วโมง

journal.window.import.ox.detail.facet.label = จัดรายการเหล่านี้ไว้ใน facet ใด?

journal.window.import.ox.detail.found.heading = สิ่งที่ journal ของคุณพบ

journal.window.import.ox.detail.keep.originals.hint = ใช้กับการนำเข้าครั้งนี้และครั้งต่อ ๆ ไปที่เป็นประเภทเดียวกัน เมื่อปิด ระบบจะนำสำเนาที่อัปโหลดออกจาก journal หลังอ่านเสร็จ การนำเข้าก่อนหน้านี้จะยังเหมือนเดิม

journal.window.import.ox.detail.no.facet = ไม่มี facet

journal.window.import.ox.detail.nothing.new = ไม่มีข้อมูลใหม่ที่จะนำเข้าจากไฟล์นี้

journal.window.import.ox.detail.space.available = ต้องใช้ประมาณ { $need } · ตำแหน่งที่เก็บ journal มีพื้นที่ว่าง { $free }

journal.window.import.ox.detail.space.insufficient = ตำแหน่งที่เก็บ journal มีพื้นที่ไม่พอสำหรับนำเข้ารายการนี้ เพิ่มพื้นที่ว่างที่นั่นแล้วลองอีกครั้ง

journal.window.import.ox.detail.try.preview.again = ลองดูตัวอย่างอีกครั้ง

journal.window.import.ox.discard.already.started = เริ่มนำเข้าหรือประมวลผลแล้ว

journal.window.import.ox.discard.import.active = กำลังนำเข้าอยู่

journal.window.import.ox.discard.import.locked = การนำเข้าถูกล็อก

journal.window.import.ox.discard.journal.busy = journal กำลังทำงานอยู่

journal.window.import.ox.discard.metadata.unverified = ตรวจสอบข้อมูลกำกับการนำเข้าไม่ได้

journal.window.import.ox.discard.not.waiting = การนำเข้าไม่ได้อยู่ในสถานะรอเริ่มแล้ว

journal.window.import.ox.history.review.link = ตรวจทานและยืนยัน

journal.window.import.ox.status.ready.to.review = พร้อมให้ตรวจทาน

journal.window.import.ox.tray.attention.badge = ต้องตรวจสอบ

journal.window.import.ox.tray.attention.remove = เปิดหน้านำเข้าในแอป solstone เพื่อนำรายการออก

journal.window.import.ox.tray.attention.retryable = เปิดหน้านำเข้าในแอป solstone เพื่อลองอีกครั้งหรือนำรายการออก

journal.window.import.ox.tray.completed.summary = เสร็จแล้ว · { $summary }

journal.window.import.ox.tray.heading = จากอุปกรณ์นี้

journal.window.import.ox.tray.in.journal = อยู่ใน journal ของคุณ

journal.window.import.ox.tray.in.journal.stage = อยู่ใน journal ของคุณ · { $stage }

journal.window.import.ox.tray.review.action = ตรวจทานและยืนยัน

journal.window.import.ox.tray.review.detail = เก็บไว้ใน journal ของคุณแล้ว ดูตัวอย่างและยืนยันเพื่อเริ่ม

journal.window.import.ox.tray.review.heading = รอให้คุณตรวจทาน

journal.window.import.ox.tray.sending.device = กำลังส่งจาก { $device } ของคุณ…

journal.window.import.ox.tray.sending.generic = กำลังส่งเข้า journal ของคุณ…

journal.window.import.ox.tray.view.import = ดูการนำเข้า

journal.window.import.ox.tray.waiting = กำลังรอในแอป solstone

journal.window.import.preview.apple.daily.totals = { $quantity ->
       *[other] ยอดรวมรายวัน { $count } รายการ
    }

journal.window.import.preview.apple.daily.totals.label = { $quantity ->
       *[other] ยอดรวมรายวัน
    }

journal.window.import.preview.apple.left.out = { $quantity ->
       *[other] เว้นข้อมูลประเภทอื่นไว้ { $count } ประเภท ระบุไว้ในสรุป
    }

journal.window.import.preview.apple.logged = { $quantity ->
       *[other] บันทึก { $count } รายการ
    }

journal.window.import.preview.apple.logged.label = { $quantity ->
       *[other] บันทึก
    }

journal.window.import.preview.apple.mindful = { $quantity ->
       *[other] การฝึกสติ { $count } ครั้ง
    }

journal.window.import.preview.apple.mindful.label = { $quantity ->
       *[other] การฝึกสติ
    }

journal.window.import.preview.apple.move.listed = { $quantity ->
    *[other] การตอบใช่อาจย้ายรายการข้อมูลที่แสดงในหน้ากิจกรรมแล้วได้สูงสุด { $count } รายการ ไปยัง facet ของการนำเข้านี้
}

journal.window.import.preview.apple.nights = { $quantity ->
       *[other] รวมข้อมูลจากระยะการนอนหลับได้ { $count } คืน
    }

journal.window.import.preview.apple.nights.label = { $quantity ->
       *[other] คืนที่รวมจากระยะการนอนหลับ
    }

journal.window.import.preview.apple.readings = { $quantity ->
    *[other] ค่าที่วัดได้ { $count } ค่า
    }

journal.window.import.preview.apple.readings.label = { $quantity ->
       *[other] ค่าที่วัดได้
    }

journal.window.import.preview.apple.workouts = { $quantity ->
       *[other] การออกกำลังกาย { $count } ครั้ง
    }

journal.window.import.preview.apple.workouts.label = { $quantity ->
       *[other] การออกกำลังกาย
    }

journal.window.import.preview.archive.days = { $quantity ->
       *[other] { $count } วัน
    }

journal.window.import.preview.archive.left.out = { $quantity ->
       *[other] เว้นไว้ { $count } รายการ
    }

journal.window.import.preview.archive.recording.bytes = { $quantity ->
       *[other] ข้อมูลที่บันทึกไว้ { $count } ไบต์
    }

journal.window.import.preview.archive.saved = { $quantity ->
       *[other] บันทึกเสียงแล้ว { $count } ส่วน
    }

journal.window.import.preview.archive.source.files = { $quantity ->
       *[other] ไฟล์ต้นทาง { $count } ไฟล์
    }

journal.window.import.preview.date.range = { $first_date } ถึง { $last_date }

journal.window.import.preview.skipped = { $quantity ->
       *[other] ข้ามแล้ว { $count } รายการ
    }

journal.window.import.preview.storage.available = ต้องการพื้นที่ว่างประมาณ { $needed } ขณะนี้มีพื้นที่ว่าง { $free }

journal.window.import.preview.workouts.move.listed = { $quantity ->
    *[other] การออกกำลังกาย { $count } ครั้งที่แสดงในหน้ากิจกรรมแล้วจะย้ายจาก { $sources } ไปยัง facet ของการนำเข้านี้
}

journal.window.import.progress.archive.left.out = { $quantity ->
       *[other] เว้นไว้ { $count } รายการ
    }

journal.window.import.progress.archive.processed = { $quantity ->
       *[other] ประมวลผลแล้ว { $count } รายการ
    }

journal.window.import.progress.archive.processing = { $quantity ->
       *[other] รอประมวลผล { $count } รายการ
    }

journal.window.import.progress.archive.remaining = { $quantity ->
       *[other] เหลือให้บันทึกอีก { $count } รายการ
    }

journal.window.import.progress.archive.saved = { $quantity ->
       *[other] บันทึกเสียงแล้ว { $count } ส่วน
    }

journal.window.import.progress.body.days = วันที่ { $days_done } จาก { $days_total } วัน

journal.window.import.progress.completed.pages = { $quantity ->
       *[other] ดึงข้อมูลได้บางส่วน (เข้าถึงไม่ได้ { $count } หน้า)
    }

journal.window.import.progress.completed.time = ใช้เวลา { $elapsed_time }

journal.window.import.progress.count.entities = { $quantity ->
       *[other] เอนทิตี { $count } รายการ
    }

journal.window.import.progress.count.entities.found = { $quantity ->
       *[other] พบเอนทิตี { $count } รายการ
    }

journal.window.import.progress.count.entries = { $quantity ->
       *[other] { $count } รายการ
    }

journal.window.import.progress.date.end = ถึง { $last_date }

journal.window.import.progress.date.start = จาก { $first_date }

journal.window.import.progress.items.ratio = { $total_quantity ->
       *[other] { $processed }/{ $total } รายการ
    }

journal.window.import.progress.reading.source = กำลังอ่าน { $source }…

journal.window.import.progress.repeat.document = นำเข้าเอกสารอื่น

journal.window.import.progress.repeat.image = นำเข้ารูปภาพอื่น

journal.window.import.progress.stage.saving = กำลังบันทึก…

journal.window.import.progress.thinking.held = { $quantity ->
    *[other] พักไว้ { $count } รายการ · { $health_link_start }ตรวจทานในสถานะ{ $health_link_end }
}

journal.window.import.progress.thinking.held.status = { $quantity ->
       *[other] พักไว้ { $count } รายการ · { $health_link_start }ตรวจทานในสถานะ{ $health_link_end }
    }

journal.window.import.progress.thinking.ready = { $total_quantity ->
       *[other] ค้นหาได้แล้ว { $ready } จาก { $total } ช่วง
    }

journal.window.import.progress.thinking.unreadable = { $quantity ->
       *[other] ตรวจสอบไม่ได้ { $count } รายการ
    }

journal.window.import.progress.thinking.waiting = { $quantity ->
       *[other] รออยู่ { $count } รายการ
    }

journal.window.import.progress.time.elapsed = ผ่านไป { $elapsed_time }

journal.window.import.progress.time.hours.minutes = { $hours } ชม. { $minutes } นาที

journal.window.import.progress.time.minutes.seconds = { $minutes } นาที { $seconds } วินาที

journal.window.import.progress.time.seconds = { $seconds } วินาที

journal.window.import.progress.time.stage.total = { $stage_time } (รวม { $total_time })

journal.window.import.removal.date.imported = นำเข้า { $day }

journal.window.import.removal.items.body.day = ข้อมูลร่างกายจาก { $day }

journal.window.import.removal.items.body.span = ข้อมูลร่างกายจาก { $first_day } ถึง { $last_day }

journal.window.import.removal.items.originals = { $quantity ->
       *[other] ไฟล์ต้นฉบับที่เก็บไว้ { $original_count } ไฟล์
    }

journal.window.import.removal.items.segment.day = { $quantity ->
       *[other] { $segment_count } ช่วงจาก { $day }
    }

journal.window.import.removal.items.segment.span = { $quantity ->
       *[other] { $segment_count } ช่วงจาก { $first_day } ถึง { $last_day }
    }

journal.window.import.removal.items.workout.day = { $quantity ->
       *[other] การออกกำลังกาย { $workout_count } ครั้งจาก { $day }
    }

journal.window.import.removal.items.workout.span = { $quantity ->
       *[other] การออกกำลังกาย { $workout_count } ครั้งจาก { $first_day } ถึง { $last_day }
    }

journal.window.import.removal.receipt.erased.import = ลบการนำเข้าออกจาก journal ของคุณถาวรแล้ว

journal.window.import.removal.receipt.erased.imports = { $quantity ->
       *[other] ลบการนำเข้า { $import_count } รายการออกจาก journal ของคุณถาวรแล้ว
    }

journal.window.import.removal.receipt.gone.more = { $quantity ->
       *[other] ไม่แสดงอีก { $no_longer_listed } รายการแล้ว
    }

journal.window.import.removal.receipt.import.erase.failed = ลบการนำเข้านั้นถาวรไม่ได้

journal.window.import.removal.receipt.import.recover.failed = กู้คืนการนำเข้านั้นไม่ได้

journal.window.import.removal.receipt.marked = { $quantity ->
       *[other] ย้ายไม่ได้ { $marked_count } รายการ ทำเครื่องหมายไว้ด้านล่างแล้ว
    }

journal.window.import.removal.receipt.moved.imports = { $quantity ->
       *[other] ย้ายการนำเข้า { $import_count } รายการไปถังขยะแล้ว
    }

journal.window.import.removal.receipt.none.erased.note = { $quantity ->
       *[other] ดูรายการด้านล่างหรือในถังขยะ
    }

journal.window.import.removal.receipt.none.gone = { $quantity ->
       *[other] รายการไม่แสดงที่นี่แล้ว
    }

journal.window.import.removal.receipt.none.still = { $quantity ->
       *[other] ยังอยู่ใน journal ของคุณ { $still_listed } รายการ ทำเครื่องหมายไว้ด้านล่างแล้ว
    }

journal.window.import.removal.receipt.others.gone = { $quantity ->
       *[other] รายการที่เหลือไม่แสดงที่นี่แล้ว
    }

journal.window.import.removal.receipt.part.erased.note = { $quantity ->
       *[other] รายการที่เหลือยังไม่ได้ลบถาวร ดูด้านล่างหรือในถังขยะ
    }

journal.window.import.removal.receipt.part.recovered.note = { $quantity ->
       *[other] รายการที่เหลือยังอยู่ในถังขยะ คุณลองอีกครั้งจากที่นั่นได้
    }

journal.window.import.removal.receipt.partial.erase = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] ลบถาวรแล้ว { $completed_count } จาก { $import_count } รายการ
    }
    }

journal.window.import.removal.receipt.partial.move = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] ย้ายไปถังขยะแล้ว { $completed_count } จาก { $import_count } รายการ
    }
    }

journal.window.import.removal.receipt.partial.recover = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] กู้คืนแล้ว { $completed_count } จาก { $import_count } รายการ
    }
    }

journal.window.import.removal.receipt.recovered.import = กู้คืนการนำเข้าแล้ว

journal.window.import.removal.receipt.recovered.imports = { $quantity ->
       *[other] กู้คืนการนำเข้าแล้ว { $import_count } รายการ
    }

journal.window.import.removal.receipt.still = { $quantity ->
       *[other] ย้ายไม่ได้ { $still_listed } รายการ ยังคงอยู่ใน journal ของคุณและทำเครื่องหมายไว้ด้านล่างแล้ว
    }

journal.window.import.removal.shared.erase = { $quantity ->
       *[other] ข้อมูลบางส่วนของ { $shared_days } วันจะยังอยู่และไม่ถูกลบถาวร เพราะมีการนำเข้าใน journal ก่อนหน้านี้ที่นำข้อมูลนั้นเข้ามาก่อน ข้อมูลนั้นเป็นของการนำเข้าครั้งก่อน
    }

journal.window.import.removal.shared.move = { $quantity ->
       *[other] ข้อมูลบางส่วนของ { $shared_days } วันจะยังอยู่ เพราะมีการนำเข้าใน journal ก่อนหน้านี้ที่นำข้อมูลนั้นเข้ามาก่อน ข้อมูลนั้นเป็นของการนำเข้าครั้งก่อน
    }

journal.window.import.removal.waiting.many.imports = { $quantity ->
       *[other] ช่วงของการนำเข้าเหล่านั้นที่อยู่ในถังขยะแยกกัน { $waiting_segments } ช่วงจะถูกลบถาวรไปด้วย
    }

journal.window.import.removal.waiting.one.import = { $quantity ->
       *[other] ช่วงของการนำเข้านี้ที่อยู่ในถังขยะแยกกัน { $waiting_segments } ช่วงจะถูกลบถาวรไปด้วย
    }

journal.window.import.response.apple.insufficient.space = ต้องใช้พื้นที่ว่างประมาณ{ $slot1 }{ $need }{ $slot2 }ระบบรายงานว่าดิสก์ว่าง{ $slot3 }{ $free }{ $slot4 }เพิ่มพื้นที่ว่างประมาณ{ $slot5 }{ $difference } แล้วเริ่มนำเข้า

journal.window.import.response.apple.journal.heic.skipped = { $quantity ->
    *[other] เว้นรูปภาพ HEIC ไว้ { $count } รูป นำเข้าโฟลเดอร์ผ่านแอป solstone บน iphone ipad หรือ mac ของคุณเพื่อรวมรูปภาพ HEIC
}

journal.window.import.response.error.a.required.field.is.missing = ขาดช่องที่จำเป็น

journal.window.import.response.error.add.already.there = รูปภาพใน { $slot1 } นั้นถูกเพิ่มไว้แล้ว

journal.window.import.response.error.add.encrypted.chats = { $slot1 } นั้นคือไฟล์ดาวน์โหลดแยกของแชทที่เข้ารหัสของคุณ ซึ่งยังนำเข้าไม่ได้

journal.window.import.response.error.add.holds.records = { $slot1 } นั้นมีโพสต์ แชท หรือกิจกรรมอื่นอยู่ จึงต้องนำเข้าแยกต่างหาก หากในนั้นมีรูปภาพที่เกี่ยวข้องกับการนำเข้าครั้งนี้ ก็จะเพิ่มรูปภาพเหล่านั้นไม่ได้

journal.window.import.response.error.add.no.space = คอมพิวเตอร์ที่ใช้รันเจอร์นัลของคุณมีพื้นที่ว่างไม่พอสำหรับเพิ่ม { $slot1 } นั้น เพิ่มพื้นที่ว่างก่อน แล้วเพิ่มไฟล์นั้นอีกครั้ง

journal.window.import.response.error.add.none.wanted = ไม่มีรูปภาพใดใน { $slot1 } นั้นที่เป็นของโพสต์และแชทที่คุณเลือกนำเข้า

journal.window.import.response.error.add.not.waiting = ไม่ได้เพิ่ม { $slot1 } นั้น เพราะมีการเริ่ม ลบ หรือแก้ไขการนำเข้านี้จากที่อื่นแล้ว กลับไปที่รายการนำเข้าของคุณเพื่อดูสถานะล่าสุด

journal.window.import.response.error.add.several.folders = { $slot1 } นั้นมีไฟล์ดาวน์โหลดมากกว่าหนึ่งชุด จึงไม่ได้เพิ่มอะไร เพิ่ม { $slot1 } แต่ละไฟล์ตามที่ได้รับจาก { $slot2 }

journal.window.import.response.error.add.too.large = หากเพิ่ม { $slot1 } นั้น ข้อมูลที่จะนำเข้าครั้งนี้จะมีขนาดใหญ่เกินไป เลือกช่วงวันที่ให้สั้นลงที่นี่แล้วเพิ่ม { $slot1 } นั้นอีกครั้ง หรือเริ่มนำเข้าด้วยข้อมูลที่มีอยู่ที่นี่

journal.window.import.response.error.add.unreadable = อ่าน { $slot1 } นั้นหรือรูปภาพที่ต้องใช้จากไฟล์นั้นไม่ได้ ดาวน์โหลดใหม่อีกครั้ง แล้วเพิ่มที่นี่

journal.window.import.response.error.could.not.read.progress = อ่านความคืบหน้าการนำเข้าไม่ได้

journal.window.import.response.error.one.of.those.values.couldn.t = มีค่าหนึ่งที่ใช้ไม่ได้

journal.window.import.response.error.something.changed.so.choose.the.source = มีบางอย่างเปลี่ยนไป เลือกแหล่งข้อมูลอีกครั้ง

journal.window.import.response.error.that.action.isn.t.available.in = ทำรายการนั้นไม่ได้ในสถานะปัจจุบัน

journal.window.import.response.error.that.archive.couldn.t.be.previewed = แสดงตัวอย่างไฟล์เก็บถาวรนั้นไม่ได้

journal.window.import.response.error.that.delete.couldn.t.be.read = อ่านคำขอลบนั้นไม่ได้ จึงไม่มีข้อมูลถูกลบ

journal.window.import.response.error.that.file.is.too.large.to = ไฟล์นั้นใหญ่เกินกว่าจะนำเข้า

journal.window.import.response.error.that.file.isn.t.available = ไฟล์นั้นใช้งานไม่ได้

journal.window.import.response.error.that.import.couldn.t.be.moved = ย้ายการนำเข้านั้นไม่ได้ จึงไม่ได้ลบอะไร

journal.window.import.response.error.that.import.couldn.t.be.started = เริ่มการนำเข้านั้นไม่ได้เพราะมีอยู่แล้ว

journal.window.import.response.error.that.import.isn.t.in.your = การนำเข้านั้นไม่ได้อยู่ใน journal ของคุณ

journal.window.import.response.error.that.import.metadata.couldn.t.be = อัปเดตข้อมูลกำกับของการนำเข้านั้นไม่ได้

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = อ่านข้อมูลกำกับของการนำเข้านั้นไม่ได้

journal.window.import.response.error.that.imported.content.couldn.t.be = อ่านเนื้อหาที่นำเข้านั้นไม่ได้

journal.window.import.response.error.the.import.could.not.be.prepared = เตรียมการนำเข้าไม่ได้

journal.window.import.response.error.there.are.no.files.to.bring = ไม่มีไฟล์ให้นำเข้า

journal.window.import.response.error.there.is.nothing.new.in.this = ไม่มีข้อมูลใหม่ในแหล่งนี้ให้นำเข้า

journal.window.import.response.error.there.s.nothing.to.browse.for = ไม่มีข้อมูลให้เรียกดูสำหรับการนำเข้านี้

journal.window.import.response.error.this.export.is.over.gb.in = ไฟล์ส่งออกนี้ใหญ่กว่า 2 { $slot1 } ให้ส่งออกอีกครั้งใน { $slot2 } โดยแบ่งเป็นไฟล์เล็กลง

journal.window.import.response.error.this.import.can.t.be.deleted = ลบการนำเข้านี้จากที่นี่ไม่ได้

journal.window.import.response.error.this.import.has.already.started = เริ่มการนำเข้านี้ไปแล้ว

journal.window.import.response.error.this.import.or.its.source.wasn = ไม่พบการนำเข้านี้หรือแหล่งข้อมูลของรายการนี้ เลือกแหล่งข้อมูลอีกครั้ง

journal.window.import.response.error.this.import.s.source.or.date = แหล่งข้อมูลหรือวันที่ของการนำเข้านี้ไม่ถูกต้อง

journal.window.import.response.error.this.journal.couldn.t.be.exported = ส่งออก journal นี้ไม่ได้

journal.window.import.response.error.this.looks.like.a.strava.download = ดูเหมือนเป็นไฟล์ดาวน์โหลดจาก { $slot1 } journal จึงไม่ได้เก็บไว้ ใช้การ์ด { $slot2 } เพื่อให้อ่านเฉพาะการออกกำลังกาย

journal.window.import.response.error.your.journal.can.t.open.heic = journal ของคุณเปิดรูปภาพ { $slot1 } หรือ { $slot2 } โดยตรงไม่ได้ เพิ่มผ่านแอป solstone บนโทรศัพท์หรือคอมพิวเตอร์ หรือแปลงเป็น { $slot3 } ก่อน

journal.window.import.response.error.your.journal.couldn.t.finish.that = journal ของคุณลบรายการนั้นไม่เสร็จ โหลดใหม่เพื่อตรวจสอบ

journal.window.import.response.error.your.journal.couldn.t.move.that = journal ของคุณย้ายรายการนั้นไปถังขยะไม่ได้ จึงไม่มีข้อมูลถูกลบ

journal.window.import.response.error.your.journal.s.background.service.isn = บริการเบื้องหลังของ journal ไม่ทำงาน เริ่มบริการแล้วลองอีกครั้ง

journal.window.import.response.evernote.count.attachment = { $quantity ->
       *[other] ไฟล์แนบ { $count } ไฟล์
    }

journal.window.import.response.evernote.count.note = { $quantity ->
       *[other] โน้ต { $count } รายการ
    }

journal.window.import.response.evernote.empty = ไฟล์ส่งออกนี้ไม่มีโน้ต

journal.window.import.response.evernote.ended.empty = ไฟล์ส่งออกนี้จบก่อนกำหนด นำเข้าโน้ต 0 รายการ

journal.window.import.response.evernote.finish.already.in.journal = โน้ตเหล่านี้อยู่ใน journal ของคุณแล้ว

journal.window.import.response.evernote.finish.attachments = { $quantity ->
       *[other] นำเข้าไฟล์แนบ { $count } ไฟล์ด้วย
    }

journal.window.import.response.evernote.finish.attachments.single.note = { $quantity ->
       *[other] นำเข้าไฟล์แนบ { $count } ไฟล์ด้วย
    }

journal.window.import.response.evernote.finish.brought.in = { $quantity ->
       *[other] นำเข้าโน้ตแล้ว { $count } รายการ
    }

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed = { $quantity ->
       *[other] นำเข้าการเปลี่ยนแปลงของโน้ตที่มีอยู่แล้ว { $count } รายการ
    }

journal.window.import.response.evernote.finish.dated.after.today = { $quantity ->
       *[other] มีโน้ตลงวันที่หลังวันนี้ { $count } รายการและถูกเว้นไว้
    }

journal.window.import.response.evernote.finish.ended.early = { $quantity ->
       *[other] ไฟล์ส่งออกนี้จบก่อนกำหนด นำเข้าโน้ต { $count } รายการ
    }

journal.window.import.response.evernote.finish.no.date = { $quantity ->
       *[other] เว้นโน้ตที่ไม่มีวันที่ไว้ { $count } รายการ
    }

journal.window.import.response.evernote.notebook = โน้ตที่ใช้ชื่อเดียวกันจะอยู่ด้วยกัน

journal.window.import.response.evernote.preview.dated = { $notes } ตั้งแต่ { $first } ถึง { $last } · { $attachments }

journal.window.import.response.evernote.preview.encrypted = { $quantity ->
       *[other] โน้ต { $count } รายการมีส่วนที่เข้ารหัสซึ่งจะถูกเว้นไว้
    }

journal.window.import.response.evernote.preview.undated = { $notes } · { $attachments }

journal.window.import.response.evernote.type = ไฟล์นี้ไม่ใช่ไฟล์ส่งออกจาก { $slot1 }

journal.window.import.response.originals.read = โหลดตัวเลือกนี้ไม่ได้

journal.window.import.response.originals.unknown.source = ไม่ทราบแหล่งข้อมูลที่นำเข้า

journal.window.import.response.originals.write = บันทึกตัวเลือกนี้ไม่ได้ ลองอีกครั้ง

journal.window.import.response.preview.apple.go.ahead = ต้องได้รับอนุญาตจากคุณก่อนบันทึกไฟล์ส่งออกจาก { $slot1 } จึงยังไม่ได้นำเข้าอะไร{ $slot2 }{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = รายการข้อมูลจาก { $slot1 }

journal.window.import.response.preview.archive.other.files = ไฟล์อื่นในไฟล์เก็บถาวร

journal.window.import.response.preview.embedded.body = การนำเข้าไฟล์ส่งออกจาก { $slot1 } และข้อมูล { $slot2 } ต้องใช้ journal บนคอมพิวเตอร์ จึงไม่ได้นำเข้าอะไร

journal.window.import.response.preview.force.day = หมายเหตุ: ไฟล์นี้ลงวันที่{ $slot1 }{ $fileday } ครั้งก่อนใช้วันที่{ $slot2 }{ $previous } การนำเข้าด้วย { $slot3 } จะใช้วันที่{ $slot4 }{ $planned } และจะไม่ย้ายช่วงที่มีอยู่{ $slot5 }

journal.window.import.response.removal.set.failed = journal ของคุณย้ายรายการนั้นไปถังขยะไม่ได้

journal.window.import.response.removal.set.held = { $reason }

journal.window.import.response.removal.set.not.allowed = ลบการนำเข้านี้จากที่นี่ไม่ได้

journal.window.import.response.removal.set.unreadable = อ่านข้อมูลบางส่วนของการนำเข้านี้ไม่ได้ จึงไม่ได้ลบอะไรจากรายการนี้

journal.window.import.scope.audio.video = เสียงหรือวิดีโอ

journal.window.import.scope.blog.export = ไฟล์ส่งออกจากบล็อก

journal.window.import.scope.calendar.file = ไฟล์ปฏิทิน

journal.window.import.scope.desktop.export.zip = ส่งออก ZIP · เหมาะกับคอมพิวเตอร์ที่สุด

journal.window.import.scope.document.file = เอกสาร

journal.window.import.scope.export.csv = ส่งออก CSV

journal.window.import.scope.export.zip = ส่งออก ZIP

journal.window.import.scope.export.zip.csv = ส่งออก ZIP หรือ CSV

journal.window.import.scope.export.zip.json = ส่งออก ZIP หรือ JSON

journal.window.import.scope.image.file = รูปภาพ

journal.window.import.scope.local.folder = โฟลเดอร์บนเครื่อง

journal.window.import.scope.notebook.file = ไฟล์สมุดบันทึก

journal.window.import.scope.paste.text = ข้อความที่วาง

journal.window.import.section.heading.confirm.import.details = ยืนยันรายละเอียดการนำเข้า

journal.window.import.section.heading.import.history = ประวัติการนำเข้า

journal.window.import.section.heading.quick.import = นำเข้าด่วน

journal.window.import.section.heading.sync.sources = แหล่งข้อมูลที่ซิงก์

journal.window.import.selection.additional = { $quantity ->
       *[other] และอีก { $additional_count } รายการ
    }

journal.window.import.selection.count = { $quantity ->
       *[other] เลือกแล้ว { $selected_count } รายการ
    }

journal.window.import.selection.file.name = เลือก { $file_name }

journal.window.import.source.apple.health.description = นำเข้าการออกกำลังกาย การนอนหลับ และค่าที่วัดได้จากไฟล์ส่งออกของ { $slot1 }

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = อัปโหลด export.zip จากแอปสุขภาพบน iphone

journal.window.import.source.apple.journal.description = นำเข้ารายการ รูปภาพ และเสียงบันทึกจากไฟล์ส่งออก { $slot1 }

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = อัปโหลด { $slot1 } จาก iphone, ipad หรือ mac ของคุณ

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = นำเข้าไฟล์ { $slot1 } พร้อมเวลาที่บันทึกไว้เดิม

journal.window.import.source.audio.archive.name = คลังไฟล์เสียง

journal.window.import.source.audio.archive.upload.prompt = วางพาธแบบเต็มของโฟลเดอร์ไฟล์ที่บันทึกไว้

journal.window.import.source.blog.description = นำเข้าโพสต์และความคิดเห็นจากบล็อกเก่าเข้าสู่ journal ของคุณ

journal.window.import.source.blog.name = บล็อกเก่า

journal.window.import.source.blog.upload.prompt = เลือกไฟล์ส่งออกจากบล็อกของคุณ

journal.window.import.source.chatgpt.description = นำเข้าประวัติบทสนทนาจาก { $slot1 }

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = อัปโหลดไฟล์ส่งออก { $slot2 } จาก { $slot1 }

journal.window.import.source.claude.description = นำเข้าประวัติบทสนทนาจาก { $slot1 }

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = อัปโหลดไฟล์ส่งออก { $slot2 } จาก { $slot1 }

journal.window.import.source.day.one.description = รายการและไฟล์แนบจาก journal { $slot1 }

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = เลือก { $slot3 } จากไฟล์ส่งออก { $slot1 } { $slot2 }

journal.window.import.source.daylio.choose = เลือกไฟล์ { $slot2 } ของ { $slot1 }

journal.window.import.source.daylio.description = นำเข้าอารมณ์ กิจกรรม และโน้ตที่คุณบันทึกไว้ใน { $slot1 }

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = นำเข้าเอกสาร { $slot1 }

journal.window.import.source.document.name = เอกสาร

journal.window.import.source.document.upload.prompt = อัปโหลดไฟล์ { $slot1 }

journal.window.import.source.evernote.description = นำเข้าโน้ตจากไฟล์ส่งออกของ { $slot1 }

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = อัปโหลดไฟล์ส่งออกจาก { $slot1 }

journal.window.import.source.facebook.description = โพสต์ ความคิดเห็น งานกิจกรรม และแชทจากไฟล์ส่งออกของ { $slot1 }

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = เลือก { $slot2 } จากไฟล์ส่งออก { $slot1 } ของคุณ

journal.window.import.source.gemini.description = นำเข้าประวัติกิจกรรมจาก Google { $slot1 }

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = อัปโหลดไฟล์ { $slot2 } จาก { $slot1 }

journal.window.import.source.ics.description = นำเข้ากิจกรรมจาก { $slot1 }, { $slot2 } หรือ { $slot3 }

journal.window.import.source.ics.name = ปฏิทิน

journal.window.import.source.ics.upload.prompt = อัปโหลดไฟล์ { $slot1 } หรือไฟล์ส่งออก { $slot2 }

journal.window.import.source.image.description = เพิ่มภาพถ่ายหรือภาพหน้าจอ แล้วให้โมเดลอธิบายสิ่งที่อยู่ในภาพ

journal.window.import.source.image.name = รูปภาพ

journal.window.import.source.image.upload.prompt = อัปโหลดรูปภาพ ({ $slot1 }, { $slot2 }, { $slot3 }, { $slot4 })

journal.window.import.source.journal.archive.description = นำเข้าไฟล์ส่งออกแบบเต็มจาก journal อื่น

journal.window.import.source.journal.archive.name = journal

journal.window.import.source.journal.archive.upload.prompt = อัปโหลดไฟล์ส่งออก { $slot1 } ของ journal

journal.window.import.source.linkedin.description = โพสต์ ความคิดเห็น คนรู้จัก งานกิจกรรม และข้อความจากไฟล์ส่งออกของ { $slot1 }

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = เลือก { $slot1 } จากไฟล์ส่งออก { $slot2 } ของคุณ

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.description = โน้ตและรูปภาพจากไฟล์ส่งออกของ { $slot1 }

journal.window.import.source.mem.upload.prompt = เลือก { $slot1 } จากไฟล์ส่งออก { $slot2 } ของคุณ

journal.window.import.source.quick.description = วางข้อความหรือวางไฟล์ใดก็ได้เพื่อนำเข้าด่วน

journal.window.import.source.quick.name = นำเข้าด่วน

journal.window.import.source.quick.upload.prompt = วางข้อความ หรือลากไฟล์มาวาง

journal.window.import.source.recording.description = นำเข้าเสียงจากการประชุมหรือบทสนทนา

journal.window.import.source.recording.name = เสียงการประชุม

journal.window.import.source.recording.upload.prompt = อัปโหลดไฟล์เสียง วิดีโอ หรือรูปภาพ

journal.window.import.source.strava.description = นำเข้าการออกกำลังกายจากไฟล์ดาวน์โหลดของ { $slot1 }

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = อัปโหลดไฟล์ดาวน์โหลด { $slot2 } จาก { $slot1 } หรือเฉพาะ { $slot3 } ที่อยู่ในนั้น

journal.window.import.stage.names.audio.segmenting.splitting.audio = กำลังแยกเสียงเป็นช่วง…

journal.window.import.stage.names.cleanup.finishing.up = กำลังดำเนินการขั้นสุดท้าย…

journal.window.import.stage.names.detection.detecting.content.type = กำลังตรวจหาประเภทเนื้อหา…

journal.window.import.stage.names.entities.merging.entities = กำลังรวมเอนทิตี…

journal.window.import.stage.names.execution.reading.the.import = กำลังอ่านข้อมูลนำเข้า…

journal.window.import.stage.names.facets.merging.facets = กำลังรวม facet…

journal.window.import.stage.names.importing.reading.the.import = กำลังอ่านข้อมูลนำเข้า…

journal.window.import.stage.names.imports.copying.prior.imports = กำลังคัดลอกรายการนำเข้าก่อนหน้า…

journal.window.import.stage.names.indexing.building.search.index = กำลังสร้างดัชนีการค้นหา…

journal.window.import.stage.names.initialization.preparing = กำลังเตรียม…

journal.window.import.stage.names.processing.processing.entries = กำลังประมวลผลรายการ…

journal.window.import.stage.names.segmenting.preparing.segments = กำลังเตรียมช่วง…

journal.window.import.stage.names.segments.merging.segments = กำลังรวมช่วง…

journal.window.import.stage.names.transcribing.transcribing.audio = กำลังถอดเสียง…

journal.window.import.stage.names.transcription.transcribing.audio = กำลังถอดเสียง…

journal.window.import.stage.names.writing.writing.to.journal = กำลังเขียนลง journal…

journal.window.import.status.completed = เสร็จแล้ว

journal.window.import.status.conflict.already.imported = คุณนำเข้าไฟล์นี้แล้ว หากลบบางส่วน ให้กู้คืนส่วนนั้นจากถังขยะ หรือลบการนำเข้าทั้งรายการแล้วนำเข้าไฟล์อีกครั้ง

journal.window.import.status.conflict.already.started = เริ่มการนำเข้านี้แล้ว ตรวจสอบความคืบหน้าในรายการนำเข้าของคุณ

journal.window.import.status.conflict.changed = การนำเข้านี้เปลี่ยนไป โหลดหน้าใหม่แล้วลองอีกครั้ง

journal.window.import.status.error.failed = นำเข้าไม่สำเร็จ

journal.window.import.status.error.never.completed = การนำเข้าไม่เคยเสร็จ

journal.window.import.status.error.unavailable = ไม่มีข้อมูลสถานะการนำเข้า

journal.window.import.status.error.unconfirmed = ยืนยันไม่ได้ว่าการนำเข้านี้เสร็จแล้ว

journal.window.import.status.error.with.stage = { $error } ({ $stage })

journal.window.import.status.failed = ไม่สำเร็จ

journal.window.import.status.pending = รอดำเนินการ

journal.window.import.status.running = กำลังทำงาน

journal.window.import.status.stage.execution = ประมวลผลไฟล์

journal.window.import.status.stage.finalization = ขั้นตอนสุดท้าย

journal.window.import.status.stage.interrupted = ถูกขัดจังหวะ

journal.window.import.status.stage.publication = บันทึกลงใน journal ของคุณ

journal.window.import.status.stage.storage = ตรวจสอบสถานะที่บันทึกไว้

journal.window.import.status.stage.timeout = หมดเวลารอ

journal.window.import.status.status.unavailable = ไม่มีข้อมูลสถานะ

journal.window.import.status.stopped = หยุดแล้ว

journal.window.import.status.text.any.supported.file = ไฟล์ใดก็ได้ที่รองรับ

journal.window.import.status.text.failed = ไม่สำเร็จ

journal.window.import.status.text.paste.the.full.path.to.your = วางพาธแบบเต็มของโฟลเดอร์

journal.window.import.status.text.please.provide.a.file.or.paste = เลือกไฟล์หรือวางข้อความ

journal.window.import.status.text.select.a.file.to.import = เลือกไฟล์ที่จะนำเข้า

journal.window.import.status.text.the.date.is.required.before.starting = ต้องระบุวันที่ก่อนเริ่มนำเข้า

journal.window.import.status.text.unknown.error = ข้อผิดพลาดที่ไม่ทราบสาเหตุ

journal.window.import.status.text.validation.failed = ตรวจสอบความถูกต้องไม่สำเร็จ

journal.window.import.status.unconfirmed = ยังไม่ได้ยืนยัน

journal.window.import.strings.activities.activities = กิจกรรม

journal.window.import.strings.artifact.paths.artifact.paths = พาธของไฟล์ผลลัพธ์

journal.window.import.strings.body.didnt.start.didn.t.start = ไม่ได้เริ่ม

journal.window.import.strings.body.failed.not.brought.in = ไม่ได้นำเข้า

journal.window.import.strings.body.partly.saved.partly.saved = บันทึกได้บางส่วน

journal.window.import.strings.body.stopped.stopped = หยุดแล้ว

journal.window.import.strings.check.status.check.status = ตรวจสอบสถานะ

journal.window.import.strings.checking.status.checking.status = กำลังตรวจสอบสถานะ…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = ข้อมูลระบุตัวเจ้าของของ journal แต่ละชุดต่างกัน

journal.window.import.strings.completed.at.completed.at = เสร็จเมื่อ

journal.window.import.strings.completed.completed = เสร็จแล้ว

journal.window.import.strings.created.files.created.files = ไฟล์ที่สร้าง

journal.window.import.strings.date.range.date.range = ช่วงวันที่

journal.window.import.strings.date.source.date.source = ที่มาของวันที่

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = เวลานำเข้า (รูปภาพไม่มีวันที่)

journal.window.import.strings.date.source.owner.chosen.by.you = คุณเป็นผู้เลือก

journal.window.import.strings.date.source.photo.from.photo = จากรูปภาพ

journal.window.import.strings.decisions.decisions = การตัดสินใจ

journal.window.import.strings.delete.import.delete.this.import = ลบการนำเข้านี้

journal.window.import.strings.detected.time.detected.time = เวลาที่ตรวจพบ

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = ส่วนแสดงแผงรายละเอียดใช้งานไม่ได้

journal.window.import.strings.entities.entities = เอนทิตี

journal.window.import.strings.entries.entries = รายการ

journal.window.import.strings.error.error = ข้อผิดพลาด

journal.window.import.strings.facets.facets = facet

journal.window.import.strings.failed.at.failed.at = ไม่สำเร็จเมื่อ

journal.window.import.strings.failed.failed = ไม่สำเร็จ

journal.window.import.strings.failed.line.failed.while.processing = ไม่สำเร็จระหว่างประมวลผล

journal.window.import.strings.failed.stage.failed.stage = ขั้นตอนที่ไม่สำเร็จ

journal.window.import.strings.file.file = ไฟล์

journal.window.import.strings.file.size.file.size = ขนาดไฟล์

journal.window.import.strings.files.created.files.created = ไฟล์ที่สร้าง

journal.window.import.strings.files.files = ไฟล์

journal.window.import.strings.has.gaps.contains.gaps = มีช่วงที่ขาดหาย

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = บันทึกรูปภาพโดยไม่มีคำอธิบายภาพ

journal.window.import.strings.import.time.import.time = เวลานำเข้า

journal.window.import.strings.imports.imports = การนำเข้า

journal.window.import.strings.merge.highlights.merge.highlights = ไฮไลต์การรวม

journal.window.import.strings.merge.summary.merge.summary = สรุปการรวม

journal.window.import.strings.mime.type.mime.type = ประเภท MIME

journal.window.import.strings.not.started.not.started = ยังไม่เริ่ม

journal.window.import.strings.nothing.to.import.nothing.to.import = ไม่มีข้อมูลให้นำเข้า

journal.window.import.strings.original.file.original.file = ไฟล์ต้นฉบับ

journal.window.import.strings.pending.pending = รอดำเนินการ

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = รูปภาพไม่มีวันที่ · ใช้เวลานำเข้า

journal.window.import.strings.preparing.preview.preparing.preview = กำลังเตรียมตัวอย่าง…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = เตรียมตัวอย่างไม่ได้ ลองอีกครั้ง

journal.window.import.strings.preview.import.preview.import = ดูตัวอย่างการนำเข้า

journal.window.import.strings.processing.facts.processing.facts = ข้อมูลการประมวลผล

journal.window.import.strings.processing.processing = กำลังประมวลผล…

journal.window.import.strings.profile.link.review.profile.settings = ตรวจทานการตั้งค่าโปรไฟล์

journal.window.import.strings.raw.payload.raw.payload = ส่วนข้อมูลดิบที่ส่ง

journal.window.import.strings.running.running = กำลังทำงาน

journal.window.import.strings.saved.saved = เก็บแล้ว

journal.window.import.strings.segments.segments = ช่วง

journal.window.import.strings.setting.setting = บริบท

journal.window.import.strings.source.source = แหล่งข้อมูล

journal.window.import.strings.staged.entities.staged.entities = เอนทิตีที่พักไว้และไม่ได้เพิ่ม

journal.window.import.strings.staging.staging = กำลังเตรียมไว้

journal.window.import.strings.start.import.start.import = เริ่มนำเข้า

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = ยืนยันไม่ได้ว่าการนำเข้าเริ่มแล้วหรือไม่ ตรวจสอบสถานะก่อนดำเนินการอื่น

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = บันทึกไฟล์นี้แล้ว แต่ประวัติไม่ยืนยันว่าเริ่มนำเข้าหรือยัง

journal.window.import.strings.start.unknown.start.status.unknown = ไม่ทราบว่าเริ่มแล้วหรือยัง

journal.window.import.strings.starting.starting = กำลังเริ่ม…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = โหลดสถานะการนำเข้าไม่ได้ ตรวจสอบอีกครั้ง

journal.window.import.strings.status.unavailable.import.status.unavailable = ไม่มีข้อมูลสถานะการนำเข้า

journal.window.import.strings.summary.errors.summary.errors = ข้อผิดพลาดในสรุป

journal.window.import.strings.target.day.target.day = วันที่เป้าหมาย

journal.window.import.strings.unavailable.pages.unavailable.pages = หน้าที่เข้าถึงไม่ได้

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = ยืนยันไม่ได้ว่าการนำเข้านี้เสร็จแล้ว

journal.window.import.strings.unconfirmed.import.unconfirmed = ยังไม่ได้ยืนยันการนำเข้า

journal.window.import.strings.untimed.transcript = ไม่พบเวลาของแต่ละช่วงที่พูดในไฟล์นี้ จึงนำเข้าเป็นช่วงเดียวตามเวลาเริ่มนำเข้า โดยเก็บทุกบรรทัดตามที่เขียนไว้ หากข้อความถอดเสียงระบุเวลาด้วยรูปแบบที่ journal ยังอ่านไม่ได้ { $ask_start }ขอให้เราเพิ่มรูปแบบนั้น{ $ask_end }

journal.window.import.strings.upload.facts.upload.facts = ข้อมูลการอัปโหลด

journal.window.import.strings.uploaded.at.uploaded.at = อัปโหลดเมื่อ

journal.window.import.strings.view.day.view.that.day = ดูวันนั้น

journal.window.import.switcher.lede = ไฟล์และข้อมูลส่งออกที่คุณเลือกนำเข้า

journal.window.import.switcher.review.sr = (พร้อมให้ตรวจทาน { $count } รายการ)

journal.window.import.transfer.action.cancel = ยกเลิก

journal.window.import.transfer.browser.note = เปิดหน้านี้ไว้จนกว่าจะเสร็จ หากหยุด ให้เลือกไฟล์เดิมอีกครั้งในเบราว์เซอร์นี้เพื่อทำต่อจากจุดที่หยุด

journal.window.import.transfer.checking = { $filename } · กำลังตรวจสอบไฟล์ทั้งไฟล์

journal.window.import.transfer.detail.progress = { $filename } · { $sent } จาก { $total } ({ $percent }%)

journal.window.import.transfer.discard.action = ทิ้งการอัปโหลด

journal.window.import.transfer.discard.body.device = การดำเนินการนี้จะทิ้งข้อมูล { $sent } ที่อัปโหลดไปยัง journal แล้ว คุณจึงต้องเริ่มอัปโหลดใหม่ ข้อมูลใน { $device } ของคุณจะไม่เปลี่ยนแปลง

journal.window.import.transfer.discard.body.empty = การดำเนินการนี้จะหยุดการอัปโหลด คุณจึงต้องเริ่มอัปโหลดใหม่ ข้อมูลในอุปกรณ์ของคุณจะไม่เปลี่ยนแปลง

journal.window.import.transfer.discard.body.generic = การดำเนินการนี้จะทิ้งข้อมูล { $sent } ที่อัปโหลดไปยัง journal แล้ว คุณจึงต้องเริ่มอัปโหลดใหม่ ข้อมูลในอุปกรณ์ของคุณจะไม่เปลี่ยนแปลง

journal.window.import.transfer.discard.keep.paused = เก็บการอัปโหลดที่พักไว้

journal.window.import.transfer.discard.keep.uploading = อัปโหลดต่อ

journal.window.import.transfer.discard.title = ทิ้งการอัปโหลดนี้ไหม?

journal.window.import.transfer.error.expired = การนำเข้าที่ยังไม่เสร็จนี้ปิดไปแล้ว ลองอีกครั้งเพื่อเริ่มใหม่

journal.window.import.transfer.error.integrity = ไฟล์ที่ได้รับไม่สมบูรณ์ ลองส่งอีกครั้ง

journal.window.import.transfer.error.no.space = ตอนนี้พื้นที่ไม่พอสำหรับไฟล์ขนาด { $total } เพิ่มพื้นที่ว่างในที่จัดเก็บ journal ของคุณหรือยกเลิกรายการนำเข้าที่ยังไม่เสร็จ แล้วลองอีกครั้ง

journal.window.import.transfer.paused.device.detail = { $filename } · { $sent } จาก { $total } · จะทำต่อจากจุดนี้เมื่อ { $device } ของคุณส่งต่อ

journal.window.import.transfer.paused.device.heading = พักไว้ · จาก { $device } ของคุณ

journal.window.import.transfer.paused.generic.detail = { $filename } · { $sent } จาก { $total } · จะทำต่อจากจุดนี้เมื่อเริ่มส่งต่อ

journal.window.import.transfer.paused.generic.heading = พักไว้ · จากอุปกรณ์ที่จับคู่แล้ว

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $sent } จาก { $total } · เลือกไฟล์เดิมอีกครั้งในเบราว์เซอร์นั้นเพื่อทำต่อจากจุดนี้

journal.window.import.transfer.paused.other.browser.heading = พักไว้ · จากเบราว์เซอร์

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $sent } จาก { $total } · จะลองต่อไปตราบใดที่หน้านี้ยังเปิดอยู่

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $sent } จาก { $total } · เลือกไฟล์เดิมอีกครั้งในเบราว์เซอร์นี้เพื่อทำต่อจากจุดนี้

journal.window.import.transfer.paused.this.browser.heading = พักไว้ · จากเบราว์เซอร์นี้

journal.window.import.transfer.receiving.browser = กำลังรับจากเบราว์เซอร์

journal.window.import.transfer.receiving.device = กำลังรับจาก { $device } ของคุณ

journal.window.import.transfer.receiving.generic = กำลังรับจากอุปกรณ์ที่จับคู่แล้ว

journal.window.import.transfer.sending.this.browser = กำลังส่งจากเบราว์เซอร์นี้

journal.window.import.unit.record = รายการ

journal.window.import.unit.records = รายการ

journal.window.import.upload.accepted.formats = รองรับ { $formats }

journal.window.import.upload.duplicate.running = การนำเข้านี้กำลังดำเนินการอยู่แล้ว

journal.window.import.upload.duplicate.running.named = การนำเข้านี้กำลังดำเนินการอยู่แล้วในรายการ { $import_id }

journal.window.import.upload.duplicate.saved = เตรียมไฟล์นี้ไว้แล้ว

journal.window.import.upload.duplicate.saved.named = เตรียมไฟล์นี้ไว้แล้วในรายการ { $import_id }

journal.window.import.upload.saved.named = { $name }: บันทึกแล้ว

journal.window.import.upload.saved.setup.unconfirmed = { $name }: บันทึกแล้ว แต่ยืนยันการตั้งค่าการนำเข้าไม่ได้ ตรวจสอบรายการนำเข้าก่อนเลือกอีกครั้ง

journal.window.import.visible.text.a.short.note.about.what.this = โน้ตสั้น ๆ ว่าสิ่งนี้คืออะไร เพื่อให้ค้นหาได้ง่ายขึ้นภายหลัง

journal.window.import.visible.text.checking.import = กำลังตรวจสอบการนำเข้า…

journal.window.import.visible.text.completed = เสร็จแล้ว

journal.window.import.visible.text.configure.and.start = ตัวเลือก

journal.window.import.visible.text.contains.gaps = มีช่วงที่ขาดหาย

journal.window.import.visible.text.content = เนื้อหา

journal.window.import.visible.text.couldn.t.check.status.reload.to = ตรวจสอบสถานะไม่ได้ โหลดใหม่เพื่อลองอีกครั้ง

journal.window.import.visible.text.couldn.t.load.import.details = โหลดรายละเอียดการนำเข้าไม่ได้

journal.window.import.visible.text.couldn.t.load.more.imports = โหลดรายการนำเข้าเพิ่มเติมไม่ได้

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = โหลดตัวเลือกนี้ไม่ได้ เปิดการนำเข้าอีกครั้งเพื่อลองใหม่

journal.window.import.visible.text.couldn.t.save.this.choice.try = บันทึกตัวเลือกนี้ไม่ได้ ลองอีกครั้ง

journal.window.import.visible.text.date.range = ช่วงวันที่:

journal.window.import.visible.text.drop.a.file.here.or.choose = ลากไฟล์มาวางที่นี่หรือเลือกไฟล์

journal.window.import.visible.text.duration = ระยะเวลา:

journal.window.import.visible.text.entities.seeded = เอนทิตีที่สร้างขึ้น:

journal.window.import.visible.text.entries.written = รายการที่เขียนแล้ว:

journal.window.import.visible.text.error = ข้อผิดพลาด:

journal.window.import.visible.text.error.loading.content = โหลดเนื้อหาไม่สำเร็จ

journal.window.import.visible.text.error.loading.content.variant2 = โหลดเนื้อหาไม่สำเร็จ

journal.window.import.visible.text.folder.saved.but.import.setup.could = บันทึกโฟลเดอร์แล้ว แต่ยืนยันการตั้งค่าการนำเข้าไม่ได้ ตรวจสอบรายการนำเข้าก่อนเลือกอีกครั้ง

journal.window.import.visible.text.import.id = รหัสการนำเข้า:

journal.window.import.visible.text.leave.this.empty.to.use.recording = เว้นว่างเพื่อใช้ชื่อไฟล์ที่บันทึกไว้ แมนิเฟสต์และไฟล์ที่บันทึกไว้ต้องอยู่ด้วยกันในโฟลเดอร์ที่เลือก แมนิเฟสต์ระบุเวลาเองได้

journal.window.import.visible.text.loading = กำลังโหลด…

journal.window.import.visible.text.loading.content = กำลังโหลดเนื้อหา…

journal.window.import.visible.text.loading.imports = กำลังโหลดรายการนำเข้า…

journal.window.import.visible.text.no.content.available = ไม่มีเนื้อหา

journal.window.import.visible.text.no.creation.date.was.found.in = ไม่พบวันที่สร้างในไฟล์นี้ เลือกวันที่ของไฟล์หรือใช้วันที่อัปโหลด

journal.window.import.visible.text.no.items.found = ไม่พบรายการ

journal.window.import.visible.text.optional = (ไม่บังคับ)

journal.window.import.visible.text.original.saved.description.unavailable = บันทึกไฟล์ต้นฉบับแล้ว (ไม่มีคำอธิบาย)

journal.window.import.visible.text.overview = ภาพรวม

journal.window.import.visible.text.overview.unavailable = ไม่มีข้อมูลภาพรวม

journal.window.import.visible.text.paste.text.or.drop.a.file = วางข้อความหรือวางไฟล์ คุณจะได้ยืนยันวันที่ก่อนนำเข้า

journal.window.import.visible.text.preparing.preview = กำลังเตรียมตัวอย่าง…

journal.window.import.visible.text.preview.import = ดูตัวอย่างการนำเข้า

journal.window.import.visible.text.preview.then.merge.your.archive = ดูตัวอย่าง แล้วรวมไฟล์เก็บถาวร

journal.window.import.visible.text.preview.your.recordings = ดูตัวอย่างไฟล์ที่บันทึกไว้

journal.window.import.visible.text.progress = ความคืบหน้า

journal.window.import.visible.text.ready.to.sync.recordings.into.your = พร้อมซิงก์ไฟล์ที่บันทึกไว้เข้า journal ของคุณ

journal.window.import.visible.text.saving.folder.this.can.take.a = กำลังบันทึกโฟลเดอร์… โฟลเดอร์ขนาดใหญ่อาจใช้เวลาสักพัก

journal.window.import.visible.text.select.this.tab.to.browse.imported = เลือกแท็บนี้เพื่อเรียกดูเนื้อหาที่นำเข้า

journal.window.import.visible.text.stalled = ค้าง

journal.window.import.visible.text.stalled.no.updates.in.minutes = ค้าง: ไม่มีความคืบหน้าเป็นเวลา 10 นาที

journal.window.import.visible.text.start.import = เริ่มนำเข้า

journal.window.import.visible.text.starting = กำลังเริ่ม

journal.window.import.visible.text.status.unavailable = ไม่มีข้อมูลสถานะ

journal.window.import.visible.text.still.working = ยังคงทำงานอยู่…

journal.window.import.visible.text.the.zip.includes.your.settings.and = ไฟล์ ZIP รวมการตั้งค่าและข้อมูลยืนยันตัวตนของคุณ ไม่รวมบันทึกการประมวลผล ดัชนีและแคชที่สร้างใหม่ได้ ไฟล์ล็อก และไฟล์ชั่วคราว การรวมจะคงการตั้งค่าและการเชื่อมต่อของ journal ที่รับข้อมูลไว้

journal.window.import.visible.text.this.import.could.not.be.confirmed = ยืนยันการนำเข้านี้ไม่ได้ ตรวจสอบรายการนำเข้าก่อนเลือกอีกครั้ง

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = ยืนยันไม่ได้ว่าการนำเข้านี้เสร็จแล้ว

journal.window.import.visible.text.this.pdf.uses.its.own.dates = { $slot1 } นี้มีวันที่ของตัวเอง คุณเลือกวันที่สำหรับไฟล์นี้ได้

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = หากต้องการนำสำเนาออกจาก journal นี้ ให้เตรียมสำเนาในหน้าส่งออก

journal.window.import.visible.text.turn.this.on.if.you.want = ใช้กับการนำเข้าครั้งนี้และครั้งต่อ ๆ ไปที่เป็นประเภทเดียวกัน เมื่อปิด ระบบจะนำสำเนาที่อัปโหลดออกจาก journal หลังอ่านเสร็จ การนำเข้าก่อนหน้านี้จะยังเหมือนเดิม

journal.window.import.visible.text.unconfirmed = ยังไม่ได้ยืนยัน

journal.window.import.visible.text.unknown.import.source = ไม่ทราบแหล่งข้อมูลที่นำเข้า

journal.window.import.visible.text.upload.your.file = อัปโหลดไฟล์ของคุณ

journal.window.import.visible.text.uploading.your.file.keep.this.page = กำลังอัปโหลดไฟล์… เปิดหน้านี้ไว้จนกว่าจะเสร็จ

journal.window.import.visible.text.validate = ตรวจสอบความถูกต้อง

journal.window.import.visible.text.validating = กำลังตรวจสอบความถูกต้อง

journal.window.import.waiting.heading = รอให้คุณตรวจทาน

journal.window.import.waiting.review = ตรวจทาน

journal.window.import.window.explanation.could.not.preview.this.import = แสดงตัวอย่างการนำเข้านี้ไม่ได้

journal.window.import.window.explanation.failed.to.save.import = บันทึกการนำเข้าไม่สำเร็จ

journal.window.import.window.explanation.failed.to.save.import.settings = บันทึกการตั้งค่าการนำเข้าไม่สำเร็จ

journal.window.import.window.explanation.failed.to.start.import = เริ่มนำเข้าไม่สำเร็จ

journal.window.import.window.explanation.malformed.import.history.response = การตอบกลับประวัติการนำเข้ามีรูปแบบไม่ถูกต้อง

journal.window.import.window.explanation.stalled.no.updates.in.minutes = ค้าง: ไม่มีความคืบหน้าเป็นเวลา 10 นาที

journal.window.import.window.explanation.thinking.progress.is.unavailable = ไม่มีข้อมูลความคืบหน้าของการคิด

journal.window.ingest.notice.app.newer = แอป solstone บนอุปกรณ์นั้นใหม่กว่า journal ของคุณ อัปเดต journal

journal.window.ingest.notice.app.older = แอป solstone บนอุปกรณ์นั้นเก่าเกินไปสำหรับ journal ของคุณ อัปเดตแอป solstone บนอุปกรณ์นั้น

journal.window.ingest.notice.cleared.named = journal ของคุณกลับมารับไฟล์อัปโหลดจาก { $device_name } แล้ว

journal.window.ingest.notice.cleared.unnamed = journal ของคุณกลับมารับไฟล์อัปโหลดจากอุปกรณ์ของคุณเครื่องหนึ่งแล้ว

journal.window.ingest.notice.raised.named = journal ของคุณกำลังปฏิเสธไฟล์อัปโหลดจาก { $device_name }

journal.window.ingest.notice.raised.unnamed = journal ของคุณกำลังปฏิเสธไฟล์อัปโหลดจากอุปกรณ์ของคุณเครื่องหนึ่ง

journal.window.ingest.notice.tmux.newer = solstone สำหรับ tmux บนอุปกรณ์นั้นใหม่กว่า journal ของคุณ อัปเดต journal

journal.window.ingest.notice.tmux.older = solstone สำหรับ tmux บนอุปกรณ์นั้นเก่าเกินไปสำหรับ journal ของคุณ อัปเดต solstone สำหรับ tmux

journal.window.link.absent = รายการนี้ไม่ได้อยู่ใน journal ของคุณ

journal.window.link.back = ← กลับ

journal.window.link.heading = เปิดแหล่งข้อมูลนี้ไม่ได้

journal.window.link.invalid = journal ของคุณจะไม่เปิดลิงก์นี้

journal.window.link.open.journal = เปิด journal ของคุณ

journal.window.link.read.error = journal ของคุณตรวจสอบแหล่งข้อมูลนี้ไม่ได้

journal.window.link.try.again = ลองอีกครั้ง

journal.window.link.unsupported = journal ของคุณแสดงแหล่งข้อมูลประเภทนี้ไม่ได้

journal.window.link.wrong.journal.detail = ลิงก์นี้อาจเป็นของ journal อื่น หรืออาจเปลี่ยนไปแล้ว

journal.window.link.wrong.journal.heading = เปิดลิงก์นี้จากที่นี่ไม่ได้

journal.window.stored.attachment.entry.numbered.audio = { $title } (ไฟล์เสียง { $index })

journal.window.stored.attachment.entry.numbered.pdf = { $title } (PDF { $index })

journal.window.stored.attachment.entry.numbered.video = { $title } (วิดีโอ { $index })

journal.window.stored.body.summary.activities.no.facet = { $quantity ->
    *[other] การออกกำลังกาย การนอนหลับ หรือการฝึกสติรวม { $count } รายการไม่แสดงในหน้ากิจกรรม เพราะส่วนนั้นของ journal ของคุณไม่มี facet
}

journal.window.stored.body.summary.activities.refreshed = { $quantity ->
       *[other] การออกกำลังกาย คืนที่นอนหลับ หรือการฝึกสติรวม { $count } รายการเปลี่ยนเวลาหรือประเภทในการนำเข้าครั้งนี้และแสดงค่าที่เปลี่ยนแล้ว
    }

journal.window.stored.body.summary.activities.refused = การออกกำลังกาย คืนที่นอนหลับ หรือการฝึกสติบางรายการแสดงใต้ { $facets } ไม่ได้ การนำเข้าครั้งถัดไปจะลองอีกครั้ง

journal.window.stored.body.summary.activities.shown = { $quantity ->
       *[other] การออกกำลังกาย คืนที่นอนหลับ หรือการฝึกสติรวม { $count } รายการแสดงในวันที่เกี่ยวข้องแล้ว
    }

journal.window.stored.body.summary.counts.base = เขียนแล้ว { $written } รายการ ไม่เปลี่ยนแปลง { $unchanged } รายการ และอ่านไม่ได้จึงเว้นไว้ { $unreadable } รายการ

journal.window.stored.body.summary.counts.stayed = เขียนแล้ว { $written } รายการ ไม่เปลี่ยนแปลง { $unchanged } รายการ ยังคงถูกลบไว้ { $stayed_deleted } รายการ และอ่านไม่ได้จึงเว้นไว้ { $unreadable } รายการ

journal.window.stored.body.summary.deferred = { $quantity ->
       *[other] { $source } ย้าย { $count } รายการข้ามเที่ยงคืน journal ของคุณเก็บเวลาที่บันทึกไว้ครั้งแรก
    }

journal.window.stored.body.summary.earlier.waiting = { $quantity ->
       *[other] ยังอัปเดตการออกกำลังกายจาก Strava ก่อนหน้านี้ { $count } รายการไม่ได้ จึงอาจแสดงซ้ำคู่กับข้อมูลที่เพิ่มจากการนำเข้านี้จนกว่าจะอัปเดตได้
    }

journal.window.stored.body.summary.entries.stayed.deleted = { $quantity ->
       *[other] ไม่ได้เพิ่ม { $count } รายการ เพราะคุณลบส่วนของ journal ที่รายการเหล่านั้นอยู่
    }

journal.window.stored.body.summary.facet.chosen = รายการใหม่จัดไว้ใน facet { $facet }

journal.window.stored.body.summary.facet.none = ไม่ได้เลือก facet สำหรับการนำเข้านี้ เอเจนต์ที่อ่าน journal ของคุณได้ทั้งหมดจะอ่านรายการที่ไม่มี facet ได้ ส่วนเอเจนต์ที่อ่านได้เฉพาะ facet ที่เลือกจะอ่านไม่ได้

journal.window.stored.body.summary.facets.another = facet อื่น

journal.window.stored.body.summary.facets.earlier.only = การจัดไว้ก่อนหน้านี้

journal.window.stored.body.summary.facets.many = facet { $rest } และ { $last } ของคุณ

journal.window.stored.body.summary.facets.one = facet { $facet } ของคุณ

journal.window.stored.body.summary.facets.with.earlier = { $named } และการจัดไว้ก่อนหน้านี้

journal.window.stored.body.summary.heading = # การนำเข้าจาก { $source }

journal.window.stored.body.summary.held.back.reading = { $quantity ->
       *[other] ไม่ได้เพิ่มค่าที่วัดได้ { $count } รายการ เพราะอ่านส่วนของ journal ที่รายการเหล่านั้นอยู่ไม่ได้
    }

journal.window.stored.body.summary.hole.converging = - { $endpoint }, { $place }: มีการเปลี่ยนแปลงใน Oura และ journal ยังย้ายไปเวลาใหม่ไม่เสร็จ การนำเข้าที่ขอข้อมูลวันนั้นอีกครั้งจะย้ายให้เสร็จ

journal.window.stored.body.summary.hole.deferred = - { $endpoint }, { $place }: Oura ย้ายรายการนี้ข้ามเที่ยงคืน journal ของคุณเก็บเวลาที่บันทึกไว้ครั้งแรก

journal.window.stored.body.summary.hole.held.back = - { $endpoint }, { $place }: ยังไม่ได้เพิ่ม เพราะอาจอยู่ในส่วนของ journal ที่อ่านไม่ได้ การนำเข้าที่ขอข้อมูลวันนั้นอีกครั้งจะลองใหม่

journal.window.stored.body.summary.hole.moved.far = - { $endpoint }, { $place }: Oura ย้ายรายการนี้ไปมากกว่า 1 วัน journal ของคุณเก็บไว้ที่เดิมตามที่บันทึกครั้งแรก

journal.window.stored.body.summary.hole.record.refused = - { $endpoint }, { $place }: แสดงในวันของรายการไม่ได้ การนำเข้าที่ขอข้อมูลวันนั้นอีกครั้งจะลองใหม่

journal.window.stored.body.summary.hole.unreadable = - { $endpoint }, { $place }: อ่านส่วนของ journal ที่รายการนี้ควรอยู่ไม่ได้ การนำเข้าที่ขอข้อมูลวันนั้นอีกครั้งจะลองใหม่

journal.window.stored.body.summary.joined.hidden = { $quantity ->
       *[other] รายการข้อมูล { $count } รายการถูกรวมกับการออกกำลังกายที่คุณซ่อนไว้ จึงถูกซ่อนด้วย
    }

journal.window.stored.body.summary.kept.facet = { $quantity ->
       *[other] ข้อมูลใน journal ของคุณ { $count } ส่วนมี facet จากการนำเข้าก่อนหน้านี้อยู่แล้ว ข้อมูลที่เพิ่มจากการนำเข้านี้จึงอ่านได้ใน facet นั้นด้วย
    }

journal.window.stored.body.summary.kept.unfiled = รายการก่อนหน้านี้บางส่วนยังไม่มี facet มีเพียงเอเจนต์ที่อ่าน journal ของคุณได้ทั้งหมดเท่านั้นที่อ่านรายการเหล่านี้ได้

journal.window.stored.body.summary.listed.moved = { $quantity ->
    *[other] รายการข้อมูล { $count } รายการที่แสดงในหน้ากิจกรรมอยู่แล้วย้ายจาก { $facets } ไปยัง facet ของการนำเข้านี้
}

journal.window.stored.body.summary.listed.over.none.none.shown = { $quantity ->
       *[other] ไม่มีการย้ายข้อมูลที่แสดงอยู่แล้ว เดิมจะย้าย { $count } รายการ แต่ไม่ได้แสดงรายการใดให้คุณเห็น
    }

journal.window.stored.body.summary.listed.over.none.shown = { $quantity ->
       *[other] ไม่มีการย้ายข้อมูลที่แสดงอยู่แล้ว เดิมจะย้าย { $count } รายการ แต่แจ้งคุณไว้ { $shown } รายการ
    }

journal.window.stored.body.summary.listed.over.some.none.shown = { $quantity ->
       *[other] ข้อมูลที่แสดงอยู่แล้วส่วนที่เหลือยังอยู่ที่เดิม เดิมจะย้ายทั้งหมด { $count } รายการ แต่ไม่ได้แสดงรายการใดให้คุณเห็น
    }

journal.window.stored.body.summary.listed.over.some.shown = { $quantity ->
       *[other] ข้อมูลที่แสดงอยู่แล้วส่วนที่เหลือยังอยู่ที่เดิม เดิมจะย้ายทั้งหมด { $count } รายการ แต่แจ้งคุณไว้ { $shown } รายการ
    }

journal.window.stored.body.summary.metric.daily.activity = กิจกรรมรายวัน

journal.window.stored.body.summary.metric.daily.cardiovascular.age = อายุหัวใจและหลอดเลือด

journal.window.stored.body.summary.metric.daily.readiness = ความพร้อม

journal.window.stored.body.summary.metric.daily.resilience = ความสามารถในการฟื้นตัว

journal.window.stored.body.summary.metric.daily.sleep = คะแนนการนอนหลับ

journal.window.stored.body.summary.metric.daily.spo2 = ออกซิเจนในเลือด

journal.window.stored.body.summary.metric.daily.stress = ความเครียด

journal.window.stored.body.summary.metric.heartrate = อัตราการเต้นของหัวใจ

journal.window.stored.body.summary.metric.rest.mode.period = ช่วงพัก

journal.window.stored.body.summary.metric.ring.configuration = รายละเอียดแหวน

journal.window.stored.body.summary.metric.session = เซสชัน

journal.window.stored.body.summary.metric.sleep.time = เวลาเข้านอนที่แนะนำ

journal.window.stored.body.summary.metric.tags = แท็ก

journal.window.stored.body.summary.metric.vo2.max = VO2 max

journal.window.stored.body.summary.metric.workout = การออกกำลังกาย

journal.window.stored.body.summary.moved = { $quantity ->
       *[other] หลังจากนั้น { $source } เปลี่ยนเวลาของ { $count } รายการ ตอนนี้ journal แสดงตามเวลาใหม่
    }

journal.window.stored.body.summary.moved.far = { $quantity ->
       *[other] { $source } ย้าย { $count } รายการไปมากกว่า 1 วัน journal ของคุณเก็บไว้ที่เดิมตามที่บันทึกครั้งแรก
    }

journal.window.stored.body.summary.oura.days.heartrate = { $from } ถึง { $to }

journal.window.stored.body.summary.oura.days.other = วันที่ของ Oura ตั้งแต่ { $from } ถึง { $to }

journal.window.stored.body.summary.oura.empty = - { $endpoint }: ว่าง ไม่มีข้อมูลสำหรับ { $days }

journal.window.stored.body.summary.oura.failed = - { $endpoint }: ไม่สำเร็จ: { $error }

journal.window.stored.body.summary.oura.failed.part.way = - { $endpoint }: ไม่สำเร็จระหว่างอ่าน อ่านครบถึง { $through } จากนั้นพบ { $error }

journal.window.stored.body.summary.oura.read.entries = { $quantity ->
       *[other] - { $endpoint }: อ่านได้ { $count } รายการสำหรับ { $days }
    }

journal.window.stored.body.summary.oura.read.heartrate = { $quantity ->
       *[other] - { $endpoint }: อ่านค่าที่วัดได้ { $count } รายการสำหรับ { $days }
    }

journal.window.stored.body.summary.oura.refusal.documented = ต้องใช้สิทธิ์ "{ $scope }" หากต้องการนำเข้า ให้เชื่อมต่อ Oura อีกครั้งและอนุญาต

journal.window.stored.body.summary.oura.refusal.named = Oura ระบุว่าต้องใช้สิทธิ์ { $scopes } หากต้องการนำเข้า ให้เชื่อมต่อ Oura อีกครั้งและอนุญาต

journal.window.stored.body.summary.oura.refusal.not.named = Oura ไม่ได้ระบุว่าต้องใช้สิทธิ์ใด

journal.window.stored.body.summary.oura.refusal.said = Oura แจ้งว่า: { $detail }

journal.window.stored.body.summary.oura.refused = - { $endpoint }: ถูกปฏิเสธ: { $why }

journal.window.stored.body.summary.oura.refused.part.way = - { $endpoint }: ถูกปฏิเสธระหว่างอ่าน อ่านครบถึง { $through } จากนั้นพบ { $why }

journal.window.stored.body.summary.oura.through.day = วันที่ { $day } ของ Oura

journal.window.stored.body.summary.overlapping.nights = ข้อมูลการนอนจาก Oura ในการนำเข้านี้ { $count } คืนซ้อนกับคืนอื่น journal เก็บแต่ละคืนตามที่ Oura ส่งมา หาก Oura บันทึกคืนที่แก้ไขเป็นคืนใหม่ ข้อมูลจะแสดงทั้งสองคืน

journal.window.stored.body.summary.placed.zone = จัดวันและเวลาตามเขตเวลา { $zone }

journal.window.stored.body.summary.refiled = { $quantity ->
       *[other] ข้อมูลใน journal ของคุณ { $count } ส่วนมีรายการอยู่แล้ว ตอนนี้รายการเหล่านั้นจัดไว้ใน facet นี้แทน facet เดิม
    }

journal.window.stored.body.summary.replaced = การนำเข้านี้ถูกแทนที่ด้วยการนำเข้าภายหลังก่อนที่จะเสร็จ

journal.window.stored.body.summary.retained.revisions = { $quantity ->
       *[other] รายการที่อัปเดตแล้ว { $count } รายการยังอยู่ใน { $facets } ตามที่จัดไว้เดิม
    }

journal.window.stored.body.summary.section.couldnt.be.read = ## อ่านไม่ได้

journal.window.stored.body.summary.section.from.oura = ## จาก Oura

journal.window.stored.body.summary.section.held.back = ## พักไว้

journal.window.stored.body.summary.section.held.back.intro = ยังไม่ได้เพิ่ม เพราะแต่ละรายการอาจอยู่ในส่วนของ journal ที่อ่านไม่ได้ การนำเข้าครั้งถัดไปจะลองอีกครั้ง

journal.window.stored.body.summary.section.not.read = ## ยังไม่ได้อ่าน

journal.window.stored.body.summary.section.not.saved.yet = ## ยังไม่ได้บันทึก

journal.window.stored.body.summary.section.not.written.in.full = ## เขียนไม่ครบ

journal.window.stored.body.summary.section.not.written.in.full.intro = Oura ส่งข้อมูลสำหรับรายการเหล่านี้กลับมา แต่ journal เขียนได้ไม่ครบ

journal.window.stored.body.summary.section.read = ## อ่านแล้ว

journal.window.stored.body.summary.split.rows = { $quantity ->
       *[other] บันทึกรายการใหม่ { $count } รายการแยกจากรายการก่อนหน้าในช่วงเวลาเดียวกัน เพื่อให้แต่ละรายการเก็บ facet ของตัวเองไว้
    }

journal.window.stored.body.summary.stage.end.before.start = จบก่อนเวลาเริ่ม

journal.window.stored.body.summary.stage.row.too.large = ใหญ่เกินกว่าจะเก็บไว้

journal.window.stored.body.summary.stage.span.too.long = ครอบคลุมช่วงเวลาที่ยาวเกินไป

journal.window.stored.body.summary.stage.time = ไม่มีเวลาที่ journal อ่านได้

journal.window.stored.body.summary.stage.type = ไม่มีประเภทที่ journal อ่านได้

journal.window.stored.body.summary.strava.added.and.updated = { $quantity ->
       *[other] { $added } และอัปเดตการออกกำลังกาย { $updated } รายการที่เปลี่ยนไปตั้งแต่การนำเข้าครั้งก่อน
    }

journal.window.stored.body.summary.strava.added.count = { $quantity ->
       *[other] เพิ่มการออกกำลังกาย { $count } รายการ
    }

journal.window.stored.body.summary.strava.added.none = ไม่มีการออกกำลังกายใหม่

journal.window.stored.body.summary.strava.added.only = { $quantity ->
       *[other] เพิ่มการออกกำลังกาย { $count } รายการ
    }

journal.window.stored.body.summary.strava.conversion.moves.open = { $quantity ->
       *[other] ยังย้ายไม่เสร็จ { $count } รายการ journal จะลองอีกครั้งเมื่อเริ่มทำงานครั้งถัดไป จากนั้นคุณจึงแก้ไขได้
    }

journal.window.stored.body.summary.strava.conversion.no.workout = { $quantity ->
       *[other] ข้อมูลก่อนหน้า { $count } รายการยังเหมือนเดิม เพราะ journal ยืนยันไม่ได้ว่าเป็นของการออกกำลังกายรายการใด
    }

journal.window.stored.body.summary.strava.conversion.waiting = ยังอัปเดตการออกกำลังกายบางรายการก่อนหน้านี้ไม่ได้ journal จะลองอีกครั้งเมื่อเริ่มทำงานครั้งถัดไป

journal.window.stored.body.summary.strava.facet.chosen = คุณเลือก facet { $facet } สำหรับการนำเข้านี้

journal.window.stored.body.summary.strava.facet.chosen.none = คุณเลือกไม่ใช้ facet สำหรับการนำเข้านี้ การออกกำลังกายที่ไม่มี facet จะไม่แสดงในหน้ากิจกรรม จะไม่มีข้อมูลผู้คนหรือสิ่งของจากรายการนั้น และเอเจนต์ที่จำกัดเฉพาะบาง facet จะไม่เห็น แต่ค้นหาและหน้าร่างกายยังแสดงอยู่

journal.window.stored.body.summary.strava.facet.default = การออกกำลังกายใหม่จัดไว้ใน facet { $facet } ที่คุณเลือกสำหรับการนำเข้าจาก Strava

journal.window.stored.body.summary.strava.facet.unset = การออกกำลังกายใหม่ไม่มี facet เพราะไม่ได้เลือกสำหรับการนำเข้านี้ และไม่ได้ตั้งค่าไว้สำหรับการนำเข้า Strava หรือ facet ที่ตั้งไว้ปิดเสียงอยู่หรือไม่มีแล้ว การออกกำลังกายที่ไม่มี facet จะไม่แสดงในหน้ากิจกรรม จะไม่มีข้อมูลผู้คนหรือสิ่งของจากรายการนั้น และเอเจนต์ที่จำกัดเฉพาะบาง facet จะไม่เห็น แต่ค้นหาและหน้าร่างกายยังแสดงอยู่

journal.window.stored.body.summary.strava.filed = { $quantity ->
       *[other] จัดข้อมูลการออกกำลังกาย { $count } รายการไว้ใน facet { $facet } แล้ว
    }

journal.window.stored.body.summary.strava.filed.one.moved = จัดข้อมูลการออกกำลังกาย 1 รายการไว้ใน facet { $facet } แล้ว โดยย้ายมาจาก facet อื่น

journal.window.stored.body.summary.strava.filed.some.moved = { $quantity ->
       *[other] จัดข้อมูลการออกกำลังกาย { $count } รายการไว้ใน facet { $facet } แล้ว ในจำนวนนี้ { $moved } รายการย้ายมาจาก facet อื่น
    }

journal.window.stored.body.summary.strava.kept.filed = { $quantity ->
       *[other] การออกกำลังกาย { $count } รายการยังอยู่ใน facet { $facet } ตามที่จัดไว้เดิม
    }

journal.window.stored.body.summary.strava.kept.sensed = { $quantity ->
    *[other] การออกกำลังกาย { $count } ครั้งยังอยู่ที่เดิม เพราะแสดงในหน้ากิจกรรมอยู่แล้ว
}

journal.window.stored.body.summary.strava.kept.unreadable = { $quantity ->
    *[other] การออกกำลังกาย { $count } ครั้งยังอยู่ที่เดิม เพราะ journal ของคุณอ่านข้อมูลที่แสดงในหน้ากิจกรรมของวันนั้นไม่ได้ การนำเข้าอีกครั้งจะลองใหม่
}

journal.window.stored.body.summary.strava.listed.moved = { $quantity ->
       *[other] ย้ายการออกกำลังกาย { $count } รายการจาก { $facets } ไปยัง facet ของการนำเข้านี้แล้ว
    }

journal.window.stored.body.summary.strava.listed.over.none.shown = { $quantity ->
       *[other] ไม่มีการย้ายการออกกำลังกายที่จัดไว้แล้ว เดิมจะย้าย { $count } รายการ แต่ไม่ได้แสดงรายการใดให้คุณเห็น
    }

journal.window.stored.body.summary.strava.listed.over.shown = { $quantity ->
       *[other] ไม่มีการย้ายการออกกำลังกายที่จัดไว้แล้ว เดิมจะย้าย { $count } รายการ แต่แจ้งคุณไว้ { $shown } รายการ
    }

journal.window.stored.body.summary.strava.names.cached = { $quantity ->
       *[other] อ่านข้อความของการออกกำลังกาย { $count } รายการในการนำเข้าครั้งก่อนแล้ว
    }

journal.window.stored.body.summary.strava.names.created = { $quantity ->
       *[other] เพิ่มบุคคลและสิ่งของ { $count } รายการจากการออกกำลังกายของคุณ
    }

journal.window.stored.body.summary.strava.names.elsewhere = { $quantity ->
       *[other] ยังไม่ได้อ่านข้อความของการออกกำลังกาย { $count } รายการ เพราะการนำเข้าอื่นกำลังอ่านข้อความของการออกกำลังกายอยู่ ระบบจะอ่านเมื่อนำเข้าอีกครั้ง
    }

journal.window.stored.body.summary.strava.names.failed = { $quantity ->
       *[other] อ่านการออกกำลังกาย { $count } รายการไม่ได้ การนำเข้าอีกครั้งจะลองใหม่
    }

journal.window.stored.body.summary.strava.names.none.created = ครั้งนี้ไม่ได้เพิ่มบุคคลหรือสิ่งของ

journal.window.stored.body.summary.strava.names.promotion.unavailable = ครั้งนี้เพิ่มบุคคลหรือสิ่งของไม่ได้ เพราะ journal อ่าน facet ของคุณไม่ได้ การนำเข้าอีกครั้งจะลองใหม่

journal.window.stored.body.summary.strava.names.read = { $quantity ->
       *[other] อ่านข้อความของการออกกำลังกาย { $count } รายการเพื่อหาบุคคลและอุปกรณ์ที่ระบุไว้
    }

journal.window.stored.body.summary.strava.names.set.aside = { $quantity ->
       *[other] ยังไม่ได้อ่านข้อความของการออกกำลังกาย { $count } รายการ เพราะอยู่ใน facet ที่ปิดเสียงหรือไม่มีแล้ว ระบบจะอ่านเมื่อเปิด facet นั้นอีกครั้งหรือเมื่อการนำเข้าจัดรายการไว้ใน facet อื่น
    }

journal.window.stored.body.summary.strava.names.store.unavailable = journal เปิดหรือบันทึกสิ่งที่จดไว้จากการออกกำลังกายไม่ได้ จึงยังอ่านหรือเพิ่มบุคคลหรืออุปกรณ์ในข้อมูลนั้นได้ไม่ครบ การนำเข้าอีกครั้งจะลองใหม่

journal.window.stored.body.summary.strava.names.waiting.lane = { $quantity ->
       *[other] ครั้งนี้ยังไม่ได้อ่านข้อความของการออกกำลังกาย { $count } รายการ เพราะยังไม่ได้ตั้งค่าการคิดที่อนุญาตให้อ่าน ระบบจะอ่านเมื่อตั้งค่าแล้วและคุณนำเข้าอีกครั้ง
    }

journal.window.stored.body.summary.strava.names.waiting.no.condition = { $quantity ->
       *[other] ครั้งนี้ยังไม่ได้อ่านข้อความของการออกกำลังกาย { $count } รายการ เพราะ journal รอช่วงเวลาประมวลผลที่ยังไม่ได้ตั้งค่า ระบบจะอ่านเมื่อตั้งค่าแล้วและคุณนำเข้าอีกครั้ง
    }

journal.window.stored.body.summary.strava.names.waiting.settings = { $quantity ->
       *[other] ครั้งนี้ยังไม่ได้อ่านข้อความของการออกกำลังกาย { $count } รายการ เพราะอ่านการตั้งค่าของ journal ไม่ได้ ระบบจะอ่านเมื่อนำเข้าอีกครั้ง
    }

journal.window.stored.body.summary.strava.names.waiting.stopped = { $quantity ->
       *[other] ครั้งนี้ยังไม่ได้อ่านข้อความของการออกกำลังกาย { $count } รายการ ระบบจะอ่านเมื่อนำเข้าอีกครั้ง
    }

journal.window.stored.body.summary.strava.names.waiting.window = { $quantity ->
       *[other] ครั้งนี้ยังไม่ได้อ่านข้อความของการออกกำลังกาย { $count } รายการ ระบบจะอ่านเมื่อคุณนำเข้าระหว่างช่วงเวลาประมวลผล
    }

journal.window.stored.body.summary.strava.records.no.facet = { $quantity ->
    *[other] การออกกำลังกาย { $count } ครั้งไม่มี facet จึงไม่แสดงในหน้ากิจกรรม
}

journal.window.stored.body.summary.strava.records.refused = ครั้งนี้แสดงการออกกำลังกายในหน้ากิจกรรมได้ไม่ครบ การนำเข้าอีกครั้งจะลองใหม่

journal.window.stored.body.summary.strava.records.written = { $quantity ->
    *[other] การออกกำลังกาย { $count } ครั้งแสดงในหน้ากิจกรรมของวันที่เกี่ยวข้องแล้ว
}

journal.window.stored.body.summary.strava.replaced = { $quantity ->
       *[other] จัดข้อมูลการออกกำลังกาย { $count } รายการใหม่ให้ตรงเวลาแล้ว เพราะ journal รุ่นก่อนจัดไว้ผิดเวลา
    }

journal.window.stored.body.summary.strava.section.activities = ## กิจกรรม

journal.window.stored.body.summary.strava.section.facet = ## facet

journal.window.stored.body.summary.strava.section.people.and.gear = ## บุคคลและอุปกรณ์

journal.window.stored.body.summary.strava.updated.only = { $quantity ->
       *[other] ไม่มีการออกกำลังกายใหม่ และอัปเดตการออกกำลังกาย { $updated } รายการที่เปลี่ยนไปตั้งแต่การนำเข้าครั้งก่อน
    }

journal.window.stored.body.summary.took.facet = { $quantity ->
       *[other] ข้อมูลใน journal ของคุณ { $count } ส่วนรับ facet ของรายการที่ Oura ย้ายเข้ามา ข้อมูลภายในส่วนนั้นจึงอ่านได้ใน facet ดังกล่าว
    }

journal.window.stored.body.summary.unsure.bullet = { $quantity ->
       *[other] - { $endpoint }: ไม่ได้เพิ่ม { $count } รายการ journal ระบุไม่ได้ว่ารายการเหล่านี้อยู่ในข้อมูลที่คุณลบจาก { $days } หรือไม่
    }

journal.window.stored.body.summary.windows.count = { $quantity ->
       *[other] ข้อมูลใน journal ของคุณ { $count } ส่วน
    }

journal.window.stored.daylio.activities.line = กิจกรรมใน { $daylio } · { $activities }

journal.window.stored.daylio.field = { $name }: { $value }

journal.window.stored.daylio.mood.line = อารมณ์ใน { $daylio } · { $mood }

journal.window.stored.document.calls.count = { $quantity ->
       *[other] เรียกใช้โมเดล { $count } ครั้ง
    }

journal.window.stored.document.date = **วันที่:** { $date } ({ $source })

journal.window.stored.document.engine.unknown = ไม่ทราบ

journal.window.stored.document.extraction = **การดึงข้อมูล:** { $engine } — จากชั้นข้อความ { $text_layer } หน้า โมเดลดึงได้ { $model_extracted } หน้า เข้าถึงไม่ได้ { $unavailable } จาก { $pages } มีคำอธิบายภาพ { $image_described } หน้า · { $model_calls }

journal.window.stored.document.extraction.recognized = **การดึงข้อมูล:** { $engine } — จากชั้นข้อความ { $text_layer } หน้า อ่านข้อความจากภาพได้ { $recognized } หน้า โมเดลดึงได้ { $model_extracted } หน้า เข้าถึงไม่ได้ { $unavailable } จาก { $pages } มีคำอธิบายภาพ { $image_described } หน้า · { $model_calls }

journal.window.stored.document.marker.image.description = > [คำอธิบายภาพ — สร้างโดยโมเดล]

journal.window.stored.document.marker.image.description.raster = > [คำอธิบายภาพ — สร้างโดยโมเดล; ต้นฉบับ: { $path }]

journal.window.stored.document.marker.image.description.unavailable.no.raster = > [ไม่มีคำอธิบายภาพ — { $reason }; สร้างภาพของหน้าไม่ได้]

journal.window.stored.document.marker.image.description.unavailable.raster = > [ไม่มีคำอธิบายภาพ — { $reason }; เก็บภาพของหน้าไว้ที่ { $path }]

journal.window.stored.document.marker.image.description.unavailable.stripped = > [ไม่มีคำอธิบายภาพ — { $reason }]

journal.window.stored.document.marker.model.extracted = > [โมเดลดึงข้อความจากภาพของหน้า — อาจมีข้อผิดพลาด]

journal.window.stored.document.marker.model.extracted.raster = > [โมเดลดึงข้อความจากภาพของหน้า — อาจมีข้อผิดพลาด; ต้นฉบับ: { $path }]

journal.window.stored.document.marker.page.text.unavailable.no.raster = > [ไม่มีข้อความของหน้า — { $reason }; สร้างภาพของหน้าไม่ได้]

journal.window.stored.document.marker.page.text.unavailable.raster = > [ไม่มีข้อความของหน้า — { $reason }; เก็บภาพของหน้าไว้ที่ { $path }]

journal.window.stored.document.marker.page.text.unavailable.stripped = > [ไม่มีข้อความของหน้า — { $reason }]

journal.window.stored.document.page.heading = ## หน้า { $page }

journal.window.stored.document.pages = **จำนวนหน้า:** { $count }

journal.window.stored.document.pages.count = { $quantity ->
       *[other] { $count } หน้า
    }

journal.window.stored.document.type = **ประเภท:** เอกสาร

journal.window.stored.document.worker.warnings = **คำเตือนจากตัวประมวลผล:**

journal.window.stored.event.all.day.multi = { $quantity ->
       *[other] **{ $date }** ({ $days } วัน)
    }

journal.window.stored.event.all.day.single = **{ $date }** (ตลอดวัน)

journal.window.stored.event.preview.all.day = ตลอดวัน

journal.window.stored.event.preview.days = { $quantity ->
       *[other] { $days } วัน
    }

journal.window.stored.event.repeats = ทำซ้ำ: { $rule }

journal.window.stored.event.rrule.count = { $quantity ->
       *[other] { $base } · { $count } ครั้ง
    }

journal.window.stored.event.rrule.daily = รายวัน

journal.window.stored.event.rrule.every.days = ทุก { $interval } วัน

journal.window.stored.event.rrule.every.months = ทุก { $interval } เดือน

journal.window.stored.event.rrule.every.weeks = ทุก { $interval } สัปดาห์

journal.window.stored.event.rrule.every.years = ทุก { $interval } ปี

journal.window.stored.event.rrule.in.months = { $base } ในเดือน { $months }

journal.window.stored.event.rrule.month.apr = เม.ย.

journal.window.stored.event.rrule.month.aug = ส.ค.

journal.window.stored.event.rrule.month.dec = ธ.ค.

journal.window.stored.event.rrule.month.feb = ก.พ.

journal.window.stored.event.rrule.month.jan = ม.ค.

journal.window.stored.event.rrule.month.jul = ก.ค.

journal.window.stored.event.rrule.month.jun = มิ.ย.

journal.window.stored.event.rrule.month.mar = มี.ค.

journal.window.stored.event.rrule.month.may = พ.ค.

journal.window.stored.event.rrule.month.nov = พ.ย.

journal.window.stored.event.rrule.month.oct = ต.ค.

journal.window.stored.event.rrule.month.sep = ก.ย.

journal.window.stored.event.rrule.monthly = รายเดือน

journal.window.stored.event.rrule.on.days = { $base } ในวัน { $days }

journal.window.stored.event.rrule.on.monthday = { $base } ในวันที่ { $days }

journal.window.stored.event.rrule.until = { $base } จนถึง { $until }

journal.window.stored.event.rrule.weekday.fri = ศ.

journal.window.stored.event.rrule.weekday.mon = จ.

journal.window.stored.event.rrule.weekday.sat = ส.

journal.window.stored.event.rrule.weekday.sun = อา.

journal.window.stored.event.rrule.weekday.thu = พฤ.

journal.window.stored.event.rrule.weekday.tue = อ.

journal.window.stored.event.rrule.weekday.wed = พ.

journal.window.stored.event.rrule.weekly = รายสัปดาห์

journal.window.stored.event.rrule.yearly = รายปี

journal.window.stored.event.timed.duration = **{ $when }** ({ $minutes } นาที)

journal.window.stored.event.where = สถานที่: { $location }

journal.window.stored.event.with = ผู้เข้าร่วม: { $names }

journal.window.stored.evernote.attachment.missing = มีไฟล์แนบหายไปจากไฟล์ส่งออกนี้

journal.window.stored.evernote.attachment.oversized = ไฟล์แนบมีขนาดเกิน 25 MB จึงถูกเว้นไว้

journal.window.stored.evernote.attachment.unmatched = มีไฟล์แนบที่ไม่ตรงกับโน้ตนี้ จึงถูกเว้นไว้

journal.window.stored.evernote.author = ผู้เขียน: { $author }

journal.window.stored.evernote.encrypted = โน้ตนี้บางส่วนเข้ารหัสใน Evernote จึงไม่ได้นำเข้าส่วนนั้น

journal.window.stored.evernote.tags = แท็ก: { $tags }

journal.window.stored.evernote.task.due = { $title } ครบกำหนด { $due }

journal.window.stored.evernote.url = URL: { $url }

journal.window.stored.image.caption = **คำบรรยาย:**

journal.window.stored.image.date = **วันที่:** { $date }

journal.window.stored.image.description.header = > [คำอธิบายภาพ — มาจากโมเดล]

journal.window.stored.image.description.unavailable = > ไม่มีข้อมูล — { $reason }

journal.window.stored.image.dimensions = **ขนาด:** { $width }×{ $height }

journal.window.stored.image.entry.numbered = { $title } (รูปภาพ { $index })

journal.window.stored.image.entry.untitled = { $source } · { $date }

journal.window.stored.image.format = **รูปแบบ:** { $format }

journal.window.stored.image.type = **ประเภท:** รูปภาพ

journal.window.import.takeoutphotos.action.cancel = ยกเลิกการนำเข้า
journal.window.import.takeoutphotos.action.confirm = { $quantity ->
   *[other] นำเข้ารูปภาพ { $display } รูป
}
journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
   *[other] นำเข้ารูปภาพที่เหลือ { $display } รูป
}
journal.window.import.takeoutphotos.action.finish = นำเข้าให้เสร็จสิ้น
journal.window.import.takeoutphotos.action.tryagain = ลองอีกครั้ง
journal.window.import.takeoutphotos.action.viewimport = ดูการนำเข้านี้
journal.window.import.takeoutphotos.back = กลับไปยังการนำเข้า
journal.window.import.takeoutphotos.cancelled.heading = ยกเลิกการนำเข้าแล้ว
journal.window.import.takeoutphotos.cancelled.nomore = จะไม่มีรูปภาพเข้ามาเพิ่มอีก ไฟล์ส่งออกของคุณยังอยู่ที่เดิม
journal.window.import.takeoutphotos.cancelled.none = ไม่ได้เพิ่มอะไรลงใน journal ของคุณ ไฟล์ส่งออกของคุณยังอยู่ที่เดิม
journal.window.import.takeoutphotos.checked = { $quantity ->
   *[other] ตรวจสอบรูปภาพในตำแหน่งเดิมแล้ว { $display } รูป
}
journal.window.import.takeoutphotos.confirmed.body = ยืนยันแล้ว ตอนนี้แอป solstone บนคอมพิวเตอร์ของคุณนำเข้ารูปภาพที่เลือกได้แล้ว กลับไปที่แอป solstone เพื่อดูความคืบหน้า ไฟล์ส่งออกของคุณยังอยู่ที่เดิมเป็นสำเนาหลัก
journal.window.import.takeoutphotos.confirmed.bodydevice = ยืนยันแล้ว ตอนนี้แอป solstone บน { $device } นำเข้ารูปภาพที่เลือกได้แล้ว กลับไปที่แอป solstone เพื่อดูความคืบหน้า ไฟล์ส่งออกของคุณยังอยู่ที่เดิมเป็นสำเนาหลัก
journal.window.import.takeoutphotos.confirmed.heading = กำลังนำเข้ารูปภาพจาก Google Takeout ของคุณ
journal.window.import.takeoutphotos.confirmed.waitingclaim = กำลังรอให้แอป solstone เริ่มนำเข้ารูปภาพ
journal.window.import.takeoutphotos.fromdevice = จาก { $device }
journal.window.import.takeoutphotos.heading = ตรวจทานรูปภาพจาก Google Takeout
journal.window.import.takeoutphotos.heading.finish = นำเข้ารูปภาพจาก Google Takeout ให้เสร็จสิ้น
journal.window.import.takeoutphotos.heading.resuming = ยืนยันรูปภาพที่เหลือจาก Google Takeout
journal.window.import.takeoutphotos.idle.body = เริ่มสแกนจากหน้า "นำเข้า" ในแอป solstone บนคอมพิวเตอร์ของคุณ แล้วเปิดลิงก์ตรวจทานจากที่นั่น
journal.window.import.takeoutphotos.idle.heading = ไม่มีรูปภาพจาก Google Takeout ที่รอตรวจทาน
journal.window.import.takeoutphotos.leftout.ambiguous = วันที่หรือการจับคู่ไม่ชัดเจน
journal.window.import.takeoutphotos.leftout.busymoments = รูปที่ถ่ายเพิ่มในช่วงที่มีหลายอย่างเกิดขึ้น
journal.window.import.takeoutphotos.leftout.footer = ระบบไม่เก็บเนื้อหารูปภาพของรายการใดที่เว้นไว้ ไฟล์ส่งออกของคุณไม่มีการเปลี่ยนแปลง
journal.window.import.takeoutphotos.leftout.localdups = สำเนาที่ซ้ำกันในไฟล์ส่งออกนี้
journal.window.import.takeoutphotos.leftout.localdupsnote = ยุบรวมรายการที่เป็นสำเนาส่วนเกินในไฟล์ส่งออกขณะประมวลผลบนเครื่อง
journal.window.import.takeoutphotos.leftout.neardups = รูปที่เกือบซ้ำกัน
journal.window.import.takeoutphotos.leftout.noise = รูปภาพอื่นที่เว้นไว้
journal.window.import.takeoutphotos.leftout.other = รายการอื่นที่เว้นไว้
journal.window.import.takeoutphotos.leftout.outsiderange = อยู่นอกช่วงวันที่ที่เลือก
journal.window.import.takeoutphotos.leftout.rejected = อยู่ในถังขยะหรือเว้นไว้
journal.window.import.takeoutphotos.leftout.screenshots = ภาพหน้าจอ
journal.window.import.takeoutphotos.leftout.shared = รูปภาพที่แชร์
journal.window.import.takeoutphotos.leftout.sharednote = รูปภาพที่แชร์หรือรูปจากพาร์ตเนอร์ เฉพาะรูปที่คุณไม่ได้ทำเครื่องหมายเป็นรายการโปรด
journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
   *[other] เว้นไว้ { $display } รายการ
}
journal.window.import.takeoutphotos.leftout.uncertain = ที่มาหรือรายละเอียดไม่แน่ชัด
journal.window.import.takeoutphotos.leftout.undated = ไม่มีวันที่ถ่าย
journal.window.import.takeoutphotos.leftout.undatednote = รายการที่ไม่มีวันที่ถ่ายที่เชื่อถือได้จะเว้นไว้
journal.window.import.takeoutphotos.leftout.unreadable = รายการที่อ่านไม่ได้
journal.window.import.takeoutphotos.leftout.unsupportedformat = รูปภาพในรูปแบบที่ไม่รองรับ
journal.window.import.takeoutphotos.leftout.unsupportedformatnote = รูปแบบอื่นที่ไม่ใช่ JPEG และ PNG เช่น HEIC
journal.window.import.takeoutphotos.leftout.videos = วิดีโอ
journal.window.import.takeoutphotos.localdups = { $quantity ->
   *[other] ยุบรวมรายการที่เป็นสำเนาซ้ำในไฟล์ส่งออกนี้แล้ว { $display } รายการ โดยประมวลผลบนเครื่อง
}
journal.window.import.takeoutphotos.pinnedrange = ใช้ช่วงวันที่เดิมจากที่คุณเลือกไว้ก่อนหน้านี้: { $range }
journal.window.import.takeoutphotos.range.all = ทั้งหมด
journal.window.import.takeoutphotos.range.allsince = ทั้งหมด (ตั้งแต่ { $earliest })
journal.window.import.takeoutphotos.range.empty = ไม่มีรูปภาพที่เลือกในช่วงวันที่นี้ เลือกช่วงที่กว้างขึ้นเพื่อนำเข้ารูปภาพ
journal.window.import.takeoutphotos.range.heading = เลือกช่วงวันที่ที่จะนำเข้า
journal.window.import.takeoutphotos.range.oneyear = ปีที่ผ่านมา
journal.window.import.takeoutphotos.range.sixmonths = 6 เดือนที่ผ่านมา
journal.window.import.takeoutphotos.range.thirtydays = 30 วันที่ผ่านมา
journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
   *[other] รูปภาพที่เลือก { $display } รูปเคยเว้นไว้ใน journal ของคุณก่อนหน้านี้ และยังคงเว้นไว้
}
journal.window.import.takeoutphotos.recap.matched = { $quantity ->
   *[other] รูปภาพที่เลือก { $display } รูปตรงกับรูปที่มีอยู่ใน journal ของคุณแล้ว และยังคงเชื่อมโยงไว้
}
journal.window.import.takeoutphotos.recap.received = { $quantity ->
   *[other] รูปภาพ { $display } รูปมาถึง journal ของคุณแล้ว และยังคงอยู่ที่นั่น
}
journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
   *[other] รูปภาพที่เลือก { $display } รูปเคยนำออกจาก journal ของคุณก่อนหน้านี้ และยังคงเว้นไว้
}
journal.window.import.takeoutphotos.resuming.lostack = journal ของคุณจัดการรูปภาพที่เลือกทั้งหมดครบแล้ว ยืนยันเพื่อดำเนินการนำเข้านี้ให้เสร็จสิ้นโดยไม่ส่งรูปภาพเพิ่มอีก
journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
   *[other] เหลือรูปภาพที่ต้องนำเข้าอีก { $display } รูป
}
journal.window.import.takeoutphotos.stale.body = การตรวจทานนี้อาจเสร็จสิ้น ยกเลิกแล้ว หรือหมดอายุแล้ว เริ่มสแกนหรือสแกนอีกครั้งจากหน้า "นำเข้า" ในแอป solstone บนคอมพิวเตอร์ของคุณ
journal.window.import.takeoutphotos.stale.heading = ลิงก์ตรวจทานนี้ใช้งานไม่ได้แล้ว
journal.window.import.takeoutphotos.stalenotice = การตรวจทานนี้เปลี่ยนแปลงแล้ว จึงแสดงจำนวนล่าสุดด้านล่าง
journal.window.import.takeoutphotos.summary.plain = { $quantity ->
   *[other] journal ของคุณเลือกรูปภาพที่น่าจดจำ { $display } รูป
}
journal.window.import.takeoutphotos.summary.single = { $quantity ->
   *[other] journal ของคุณเลือกรูปภาพที่น่าจดจำ { $display } รูป ({ $date })
}
journal.window.import.takeoutphotos.summary.span = journal ของคุณเลือกรูปภาพที่น่าจดจำ { $display } รูป ({ $earliest } ถึง { $latest })
journal.window.import.takeoutphotos.tgznote = หลังจากที่คุณยืนยัน ระบบต้องอ่านไฟล์เก็บถาวร TGZ บนคอมพิวเตอร์ของคุณอีกรอบ
journal.window.import.takeoutphotos.thinkingnotsetup = ยังไม่ได้ตั้งค่าการคิด แต่ตอนนี้ยังนำเข้ารูปภาพเหล่านี้ไว้รอการสร้างคำอธิบายได้
journal.window.import.takeoutphotos.unavailable.body = journal ของคุณยังไม่รองรับการตรวจทานรูปภาพจาก Google Takeout อัปเดต journal แล้วเริ่มสแกนจากหน้า "นำเข้า" ในแอป solstone บนคอมพิวเตอร์ของคุณ
journal.window.import.takeoutphotos.unavailable.heading = อัปเดต journal ของคุณเพื่อตรวจทานรูปภาพจาก Google Takeout
journal.window.import.takeoutphotos.units.days = { $quantity ->
   *[other] { $display } วัน
}
journal.window.import.takeoutphotos.units.gloss = ระบบอธิบายรูปภาพใหม่แต่ละรูปครั้งเดียวเพื่อให้คุณค้นหารูปนั้นได้ เมื่อ journal ของคุณพบว่ามีสำเนาที่ตรงกันทุกประการอยู่แล้ว จะเชื่อมโยงรูปนั้นเมื่อมาถึงโดยไม่เพิ่มสำเนาซ้ำ ระบบประมวลผลข้อมูลช่วงล่าสุดก่อน แล้วจึงประมวลผลข้อมูลของวันก่อนหน้านั้นเรียงจากใหม่ไปเก่า ไฟล์ส่งออกของคุณยังอยู่ที่เดิมเป็นสำเนาหลัก
journal.window.import.takeoutphotos.units.heading = สิ่งที่การนำเข้านี้จะประมวลผล
journal.window.import.takeoutphotos.units.photos = { $quantity ->
   *[other] รูปภาพ { $display } รูป
}
journal.window.import.takeoutphotos.units.segments = { $quantity ->
   *[other] ประมาณ { $display } ช่วง
}
journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
   *[other] งานคิดประมาณ { $display } งาน
}
journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
   *[other] ข้ามรายการที่อ่านไม่ได้ { $display } รายการระหว่างสแกน
}
journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
   *[other] ข้ามรูปภาพในรูปแบบที่ไม่รองรับ { $display } รูประหว่างสแกน
}
journal.window.import.takeoutphotos.updateerror = เชื่อมต่อกับ journal ของคุณเพื่ออัปเดตการตรวจทานนี้ไม่ได้ ลองอีกครั้ง
journal.window.import.status.stage.detect = ตรวจสอบไฟล์
journal.window.import.status.stage.unknown = ประมวลผล
journal.window.import.strings.stage.stage = ขั้นตอน
journal.window.import.status.failed.line.execution = ไม่สำเร็จระหว่างประมวลผลไฟล์
journal.window.import.status.failed.line.publication = ไม่สำเร็จระหว่างบันทึกลงใน journal ของคุณ
journal.window.import.status.unconfirmed.line.publication = ยืนยันไม่ได้ว่าบันทึกลงใน journal ของคุณแล้ว
journal.window.import.status.unconfirmed.line.finalization = ยืนยันไม่ได้ว่าเสร็จแล้ว
journal.window.import.status.failed.line.timeout = หมดเวลารอก่อนเสร็จสิ้น
journal.window.import.status.unconfirmed.line.timeout = หมดเวลารอโดยยังไม่ยืนยัน
journal.window.import.status.unconfirmed.line.interrupted = ถูกขัดจังหวะก่อนเสร็จสิ้น
journal.window.import.status.unavailable.line.storage = ตรวจสอบสถานะที่บันทึกไว้ไม่ได้
journal.window.import.status.failed.line.detect = ไม่สำเร็จระหว่างตรวจสอบไฟล์
journal.window.import.detail.failed.lead.execution = การนำเข้านี้ไม่สำเร็จระหว่างประมวลผลไฟล์
journal.window.import.detail.failed.lead.publication = การนำเข้านี้ไม่สำเร็จระหว่างบันทึกลงใน journal ของคุณ
journal.window.import.detail.unconfirmed.lead.publication = journal ของคุณยืนยันไม่ได้ว่าการนำเข้านี้บันทึกเสร็จแล้ว
journal.window.import.detail.unconfirmed.lead.finalization = journal ของคุณยืนยันไม่ได้ว่าการนำเข้านี้เสร็จแล้ว
journal.window.import.detail.failed.lead.timeout = การนำเข้านี้หมดเวลารอก่อนจะเสร็จสิ้น
journal.window.import.detail.unconfirmed.lead.timeout = การนำเข้านี้หมดเวลารอก่อนที่ journal ของคุณจะยืนยันได้ว่าเสร็จแล้ว
journal.window.import.detail.unconfirmed.lead.interrupted = การนำเข้านี้ถูกขัดจังหวะก่อนจะเสร็จสิ้น
journal.window.import.detail.unavailable.lead.storage = journal ของคุณตรวจสอบสถานะที่บันทึกไว้ของการนำเข้านี้ไม่ได้
journal.window.import.detail.failed.lead.detect = การนำเข้านี้ไม่สำเร็จระหว่างตรวจสอบไฟล์
journal.window.import.detail.failed.lead.generic = การนำเข้านี้ไม่สำเร็จระหว่างประมวลผล
journal.window.import.detail.outcome.next.execution = ตรวจสอบว่าไฟล์เปิดได้ตามปกติและเป็นรูปแบบที่รองรับ และตรวจสอบ journal ของคุณก่อนนำเข้าอีกครั้ง
journal.window.import.detail.outcome.next.detect = ตรวจสอบว่าไฟล์เปิดได้ตามปกติและเป็นรูปแบบที่รองรับ แล้วลองนำเข้าอีกครั้ง
journal.window.import.detail.outcome.next.publication.failed = ตรวจสอบว่า journal ของคุณมีพื้นที่ว่าง และตรวจสอบว่ามีข้อมูลจากไฟล์นี้อยู่แล้วหรือไม่ก่อนนำเข้าอีกครั้ง
journal.window.import.detail.outcome.next.check.before.reimport = ตรวจสอบใน journal ของคุณว่ามีข้อมูลจากไฟล์นี้อยู่แล้วหรือไม่ก่อนนำเข้าอีกครั้ง
journal.window.import.detail.outcome.next.timeout = ตรวจสอบใน journal ของคุณว่ามีข้อมูลจากไฟล์นี้อยู่แล้วหรือไม่ก่อนลองอีกครั้ง
journal.window.import.detail.outcome.next.interrupted = journal ของคุณอาจเริ่มทำงานใหม่ระหว่างการนำเข้านี้ ตรวจสอบว่ามีข้อมูลจากไฟล์นี้อยู่แล้วหรือไม่ก่อนนำเข้าอีกครั้ง
journal.window.import.detail.outcome.next.reload.or.check = โหลดหน้านี้ใหม่ หรือตรวจสอบใน journal ของคุณว่ามีข้อมูลจากไฟล์นี้อยู่แล้วหรือไม่
journal.window.import.detail.outcome.next.failed.generic = ตรวจสอบไฟล์และ journal ของคุณ แล้วลองนำเข้าอีกครั้ง
journal.window.import.link.label.view.import.details = ดูรายละเอียดการนำเข้า
journal.window.backup.history.details = เกี่ยวกับข้อมูลสำรองนี้
journal.window.backup.verification.passed = ไม่พบปัญหาในข้อมูลที่ตรวจสอบ

journal.window.import.history.label.added = เพิ่มเมื่อ

journal.window.backup.copy.operation.reason.labels.backup.running = มีงานสำรองข้อมูลกำลังทำงานอยู่ จึงยังไม่ได้ปิดหรือลบสิ่งใด รอให้งานเสร็จแล้วลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.teardown.not.started = เริ่มปิดและลบข้อมูลสำรองไม่ได้ ไม่มีการเปลี่ยนแปลงข้อมูลสำรอง ลองอีกครั้ง หากยังเริ่มไม่ได้ ให้ขอความช่วยเหลือ

journal.window.backup.copy.operation.reason.labels.teardown.partial = การปิดและลบข้อมูลสำรองหยุดกลางคัน ข้อมูลสำรองบางส่วนหรือทั้งหมดอาจถูกลบไปแล้ว หากการสำรองข้อมูลยังเปิดอยู่ ให้ลองอีกครั้งเพื่อทำให้เสร็จ หากหยุดอีกครั้ง ให้ขอความช่วยเหลือ

journal.window.import.detail.merge.entities.created = { $quantity ->
   *[other] สร้างแล้ว { $count } รายการ
    }

journal.window.import.detail.merge.entities.merged = { $quantity ->
   *[other] รวมแล้ว { $count } รายการ
    }

journal.window.import.detail.merge.facets.created = { $quantity ->
   *[other] สร้างแล้ว { $count } รายการ
    }

journal.window.import.detail.merge.facets.merged = { $quantity ->
   *[other] รวมแล้ว { $count } รายการ
    }

journal.window.import.detail.merge.imports.copied = { $quantity ->
   *[other] คัดลอกแล้ว { $count } รายการ
    }

journal.window.import.detail.merge.imports.skipped = { $quantity ->
   *[other] ข้ามแล้ว { $count } รายการ
    }

journal.window.stored.body.summary.retained.unfiled = { $quantity ->
   *[other] รายการที่อัปเดต { $count } รายการยังไม่มี facet
    }

journal.window.stored.body.summary.strava.kept.unfiled = { $quantity ->
   *[other] การออกกำลังกาย { $count } รายการยังไม่มี facet
    }

journal.window.stored.event.rrule.nth.fri = { $position ->
    [first] วันศุกร์แรก
    [second] วันศุกร์ที่สอง
    [third] วันศุกร์ที่สาม
    [fourth] วันศุกร์ที่สี่
    [fifth] วันศุกร์ที่ห้า
   *[last] วันศุกร์สุดท้าย
    }

journal.window.stored.event.rrule.nth.mon = { $position ->
    [first] วันจันทร์แรก
    [second] วันจันทร์ที่สอง
    [third] วันจันทร์ที่สาม
    [fourth] วันจันทร์ที่สี่
    [fifth] วันจันทร์ที่ห้า
   *[last] วันจันทร์สุดท้าย
    }

journal.window.stored.event.rrule.nth.sat = { $position ->
    [first] วันเสาร์แรก
    [second] วันเสาร์ที่สอง
    [third] วันเสาร์ที่สาม
    [fourth] วันเสาร์ที่สี่
    [fifth] วันเสาร์ที่ห้า
   *[last] วันเสาร์สุดท้าย
    }

journal.window.stored.event.rrule.nth.sun = { $position ->
    [first] วันอาทิตย์แรก
    [second] วันอาทิตย์ที่สอง
    [third] วันอาทิตย์ที่สาม
    [fourth] วันอาทิตย์ที่สี่
    [fifth] วันอาทิตย์ที่ห้า
   *[last] วันอาทิตย์สุดท้าย
    }

journal.window.stored.event.rrule.nth.thu = { $position ->
    [first] วันพฤหัสบดีแรก
    [second] วันพฤหัสบดีที่สอง
    [third] วันพฤหัสบดีที่สาม
    [fourth] วันพฤหัสบดีที่สี่
    [fifth] วันพฤหัสบดีที่ห้า
   *[last] วันพฤหัสบดีสุดท้าย
    }

journal.window.stored.event.rrule.nth.tue = { $position ->
    [first] วันอังคารแรก
    [second] วันอังคารที่สอง
    [third] วันอังคารที่สาม
    [fourth] วันอังคารที่สี่
    [fifth] วันอังคารที่ห้า
   *[last] วันอังคารสุดท้าย
    }

journal.window.stored.event.rrule.nth.wed = { $position ->
    [first] วันพุธแรก
    [second] วันพุธที่สอง
    [third] วันพุธที่สาม
    [fourth] วันพุธที่สี่
    [fifth] วันพุธที่ห้า
   *[last] วันพุธสุดท้าย
    }

journal.window.stored.event.rrule.on.nth = { $base } ใน{ $days }

journal.window.backup.copy.destination.edit.refusals.setup.cut.short = การตั้งค่าก่อนหน้านี้ถูกขัดจังหวะและทำต่อให้เสร็จไม่ได้ จึงไม่ได้บันทึกสิ่งใด ให้ใช้โฟลเดอร์ว่างในบักเก็ตของคุณ

journal.window.backup.copy.destination.existing.action = ใช้ข้อมูลสำรองนี้

journal.window.backup.copy.destination.existing.back = ป้อนปลายทางอื่น

journal.window.backup.copy.destination.existing.lead = journal ของคุณมีข้อมูลสำรองอยู่ที่นั่นแล้ว หากเลือกใช้ สำเนาใหม่จะเพิ่มรวมเข้าไปในชุดเดิม

journal.window.backup.copy.destination.existing.saved = บันทึกแล้ว journal มีข้อมูลสำรองอยู่ที่นั่นแล้ว จึงจะถามคุณเมื่อเปิดการสำรองข้อมูล

journal.window.backup.copy.destination.existing.shared = หากสำเนาของ journal ของคุณบนคอมพิวเตอร์อีกเครื่องสำรองข้อมูลไปที่นั่นด้วย ทั้งสองเครื่องจะใช้ข้อมูลสำรองร่วมกัน การปิดและลบข้อมูลสำรองจากเครื่องใดเครื่องหนึ่งจะลบให้ทั้งสองเครื่อง

journal.window.backup.copy.destination.existing.title = ใช้ข้อมูลสำรองที่มีอยู่แล้วไหม?

journal.window.backup.copy.destination.in.use.saved = การเปิดสำรองข้อมูลจะใช้ปลายทางที่คุณบันทึกไว้:

journal.window.backup.copy.destination.in.use.unsaved = บันทึกปลายทางนี้ก่อนเปิดสำรองข้อมูล หรือล้างช่องเหล่านี้เพื่อใช้ปลายทางที่บันทึกไว้:

journal.window.backup.copy.destination.in.use.unsaved.first = บันทึกปลายทางนี้ก่อนเปิดการสำรองข้อมูล

journal.window.backup.copy.destination.reason.labels.repository.key.refused = มีข้อมูลสำรองอยู่ที่นั่นแล้วซึ่งคีย์กู้คืนของคุณเปิดไม่ได้ เลือกปลายทางอื่น

journal.window.backup.copy.destination.reason.labels.setup.cut.short = การตั้งค่าก่อนหน้านี้ถูกขัดจังหวะและทำต่อให้เสร็จไม่ได้ ให้ใช้โฟลเดอร์ว่างในบักเก็ตของคุณ

journal.window.backup.copy.operation.reason.labels.backup.changed = ข้อมูลสำรองหรือ journal ของคุณเปลี่ยนไปขณะกำลังดำเนินการ การลองครั้งนี้จึงไม่ได้ลบสิ่งใด ลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.backup.unread = journal ระบุจากบันทึกของตัวเองไม่ได้ว่าย้ายสื่อใดเข้าข้อมูลสำรองบ้าง และอ่านตรวจดูข้อมูลสำรองไม่ได้ การลองครั้งนี้จึงไม่ได้ลบสิ่งใด ลองอีกครั้ง หากยังหยุดอยู่ ให้ตรวจสอบการเชื่อมต่อและพื้นที่จัดเก็บข้อมูลสำรอง

journal.window.backup.copy.operation.reason.labels.portal.error = หน้าบริการส่งคำตอบที่ journal ใช้ไม่ได้กลับมา ลองอีกครั้งในอีกสักครู่

journal.window.backup.copy.operation.reason.labels.restored.unconfirmed = กู้คืน journal ของคุณแล้ว แต่ยืนยันการตั้งค่าข้อมูลสำรองไม่ได้ ตรวจสอบว่าข้อมูลสำรองที่เข้ารหัสเปิดอยู่

journal.window.backup.offload.restore.unreadable.file = อ่านจากข้อมูลสำรองไม่ได้

journal.window.backup.offload.restore.unreadable.files = { $files_quantity ->
   *[other] อ่านไฟล์ { $files } ไฟล์จากข้อมูลสำรองไม่ได้
    }

journal.window.backup.offload.restore.unreadable.heading = กู้คืนได้ไม่ครบทั้งหมด

journal.window.backup.offload.restore.unreadable.step = เลือก "กู้คืนวันนั้น" เพื่อลองอีกครั้ง หากยังกู้กลับมาไม่ครบ ให้ขอความช่วยเหลือ และคงข้อมูลสำรองไว้ตามเดิมจนกว่าจะครบ อย่าปิดการสำรองข้อมูลหรือเปลี่ยนปลายทาง เพราะอาจเป็นสำเนาเดียวของส่วนที่ยังไม่กลับมา

journal.window.backup.response.backup.refusal.your.destination.changed.since = ปลายทางข้อมูลสำรองของคุณเปลี่ยนไปหลังจากที่คุณเห็นคำถาม จึงไม่ได้เปิดใช้หรือบันทึกสิ่งใด

journal.window.backup.response.destination.result.message.saved.without.being.checked = บันทึกแล้ว แต่ยังไม่ได้ตรวจสอบ เพราะโปรแกรมสำรองข้อมูลไม่เริ่มทำงาน

journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup = journal ของคุณมีข้อมูลสำรองอยู่ที่นั่นแล้ว

journal.window.backup.status.check.unfinished.date.known = ตรวจสอบไม่เสร็จ · { $recorded_at }

journal.window.backup.status.check.unfinished.date.unknown = ตรวจสอบไม่เสร็จ ไม่ทราบวันที่

journal.window.backup.status.check.unfinished.weekly.date.known = ตรวจสอบไม่เสร็จ · { $recorded_at } journal จะตรวจสอบอีกครั้งทุกสัปดาห์

journal.window.backup.status.check.unfinished.weekly.date.unknown = ตรวจสอบไม่เสร็จ ไม่ทราบวันที่ journal จะตรวจสอบอีกครั้งทุกสัปดาห์

journal.window.backup.status.last.attempt.completed.next.due = { $state ->
    [passed] การสำรองข้อมูลครั้งล่าสุดเสร็จเมื่อ { $completed_at } ครั้งถัดไปมีกำหนดเมื่อ { $due_at } และยังไม่เสร็จ
   *[ahead] การสำรองข้อมูลครั้งล่าสุดเสร็จเมื่อ { $completed_at } ครั้งถัดไปมีกำหนดเมื่อ { $due_at }
    }

journal.window.backup.status.no.message = ไม่ได้บันทึกข้อความข้อผิดพลาดไว้สำหรับรายการนี้

journal.window.backup.status.schedule.next.due = { $state ->
    [passed] การสำรองข้อมูลครั้งถัดไปมีกำหนดเมื่อ { $due_at } และยังไม่เสร็จ
   *[ahead] การสำรองข้อมูลครั้งถัดไปมีกำหนดเมื่อ { $due_at }
    }

journal.window.backup.status.step.check.cannot.finish = การตรวจสอบยังทำให้เสร็จไม่ได้ นั่นไม่ได้หมายความว่าข้อมูลสำรองเสียหาย แต่ให้ขอความช่วยเหลือสำหรับปัญหานี้

journal.window.backup.status.step.check.computer.online = ตรวจสอบว่าคอมพิวเตอร์ของ journal ออนไลน์อยู่หรือไม่ หากออนไลน์อยู่ ให้ขอความช่วยเหลือ

journal.window.backup.status.step.check.not.explained = journal รุ่นเก่าไม่ได้บันทึกสาเหตุที่การสุ่มตรวจนี้ไม่สำเร็จ จึงบอกไม่ได้ว่าข้อมูลสำรองเสียหายหรือไม่ หากการสุ่มตรวจสัปดาห์ถัดไปผ่าน คำเตือนนี้จะหายไป หากยังอยู่หลังตรวจสอบแล้ว ให้ขอความช่วยเหลือ

journal.window.backup.status.step.check.storage = หากพื้นที่จัดเก็บหรือข้อมูลยืนยันตัวตนเปลี่ยนไป ให้เลือก "เปลี่ยนปลายทาง" ในหน้าสำรองข้อมูล หากเป็นเรื่องอื่น ให้ขอความช่วยเหลือ

journal.window.backup.status.step.find.storage = ตรวจสอบว่าบักเก็ตและโฟลเดอร์ยังอยู่หรือไม่ หากย้ายไปแล้ว ให้เลือก "เปลี่ยนปลายทาง" ในหน้าสำรองข้อมูล หากหายไปแล้ว ให้ขอความช่วยเหลือก่อนตั้งค่าใหม่

journal.window.backup.status.step.get.help = ขอความช่วยเหลือสำหรับปัญหานี้

journal.window.backup.status.step.key.is.kept = journal เก็บคีย์นี้ไว้เอง ไม่ใช่คีย์กู้คืนของคุณ จึงไม่มีอะไรให้คุณตรวจสอบหรือเปลี่ยน ขอความช่วยเหลือสำหรับปัญหานี้

journal.window.backup.status.step.leave.damaged = การสุ่มตรวจพบความเสียหายในสำเนาข้อมูลสำรอง ขอความช่วยเหลือสำหรับปัญหานี้ และคงข้อมูลสำรองไว้ตามเดิมระหว่างนั้น อย่าปิดการสำรองข้อมูลหรือเปลี่ยนปลายทาง หากต้องการสำเนาแยกของสิ่งที่ยังอยู่ใน journal ให้ส่งออกข้อมูล

journal.window.backup.status.step.leave.replaced.storage = การสุ่มตรวจนี้เป็นของพื้นที่จัดเก็บที่คุณใช้ก่อนหน้า ไฟล์ต้นฉบับเก่าบางส่วนอาจอยู่ที่นั่นเท่านั้น ให้คงพื้นที่จัดเก็บนั้นไว้ตามเดิม และขอความช่วยเหลือสำหรับปัญหานี้

journal.window.backup.status.step.link.again = หากนี่เป็นสำเนาเก่าของ journal ของคุณ ให้หยุดการทำงานของสำเนานั้นและอย่าเชื่อมโยง หากไม่ใช่ ให้เปิดหน้าสำรองข้อมูลแล้วเลือก "ตั้งค่าการสำรองข้อมูล" เพื่อเชื่อมโยงอีกครั้ง หาก sol pbc ไม่ได้เก็บข้อมูลสำรองเก่าไว้แล้ว จะเริ่มชุดใหม่ หากการเชื่อมโยงถูกปฏิเสธอีก ให้ขอความช่วยเหลือ

journal.window.backup.status.step.moved.computer = หากคุณย้าย journal ไปคอมพิวเตอร์เครื่องอื่นแล้ว ไม่ต้องทำอะไรที่นี่ หากต้องการสำรองข้อมูลจากเครื่องนี้หรือไม่ทราบว่ามีสำเนาอื่น ให้ขอความช่วยเหลือก่อนตั้งค่าข้อมูลสำรองอีกครั้ง

journal.window.backup.status.step.reload = โหลดหน้านี้ใหม่เพื่อลองอีกครั้ง หากยังเป็นอยู่ ให้ขอความช่วยเหลือ

journal.window.backup.status.step.restart.computer = เริ่มคอมพิวเตอร์ของ journal ใหม่ หากยังเป็นอยู่ ให้ขอความช่วยเหลือ

journal.window.backup.status.step.stay.online = เปิด journal ให้เชื่อมต่ออินเทอร์เน็ตไว้จนกว่าการสำรองข้อมูลจะเสร็จ หากยังหมดเวลารออีก ให้ขอความช่วยเหลือ

journal.window.backup.status.step.try.by.hand = เลือก "สำรองข้อมูลตอนนี้" ในหน้าสำรองข้อมูลเพื่อลองอีกครั้ง หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.backup.status.step.turn.on.in.portal = เปิดใช้ที่นั่น แล้วการสำรองข้อมูลจะทำงานต่อเอง หลังจากการสำรองข้อมูลที่เข้ารหัสหยุดลง 30 วัน sol pbc จะลบข้อมูลสำรองที่เก็บไว้

journal.window.backup.status.step.turn.on.in.portal.then.try = เปิดใช้ที่นั่น แล้วเลือก "สำรองข้อมูลตอนนี้" ในหน้าสำรองข้อมูล หลังจากการสำรองข้อมูลที่เข้ารหัสหยุดลง 30 วัน sol pbc จะลบข้อมูลสำรองที่เก็บไว้

journal.window.backup.status.step.wait = journal จะลองอีกครั้งเอง หากยังเป็นอยู่ ให้ขอความช่วยเหลือ

journal.window.backup.teardown.question.again = สิ่งที่ journal พบไม่ตรงกับที่คุณยืนยันไว้ จึงให้ตรวจสอบอีกครั้ง บางส่วนในข้อมูลสำรองอาจไม่มีอยู่ที่อื่นอีกเลย การลองครั้งนี้ไม่ได้ลบสิ่งใด

journal.window.backup.teardown.question.copies = { $files_quantity ->
   *[other] การย้ายสื่อออกจากเครื่องได้คัดลอกไฟล์ต้นฉบับเก่า { $files } ไฟล์ ({ $details }) ไปยังข้อมูลสำรอง และ journal จับคู่ไฟล์เหล่านั้นกับไฟล์ที่บันทึกไว้ซึ่งยังมีอยู่ไม่ได้
    }

journal.window.backup.teardown.question.details.day = { $size } อัปโหลดเมื่อ { $date }

journal.window.backup.teardown.question.details.range = { $size } อัปโหลดตั้งแต่ { $first } ถึง { $last }

journal.window.backup.teardown.question.details.undated = { $size } ไม่ทราบวันที่อัปโหลด

journal.window.backup.teardown.question.keep = การลบข้อมูลสำรองจะลบทั้งหมดนี้ไปด้วย journal กู้คืนสิ่งเหล่านี้จากข้อมูลสำรองไม่ได้ ดังนั้นการกู้คืนทั้งหมดก่อนจึงช่วยไม่ได้ หากต้องการเก็บไว้ ให้คงข้อมูลสำรองไว้ หากต้องการหยุดการสำรองใหม่โดยไม่ลบอะไร ให้พักการสำรองข้อมูลแทน

journal.window.backup.teardown.question.lead = บางส่วนในข้อมูลสำรองอาจไม่มีอยู่ที่อื่นอีกเลย journal จึงหยุดถามคุณก่อน การลองครั้งนี้ไม่ได้ลบสิ่งใด

journal.window.backup.teardown.question.others = { $backups_quantity ->
   *[other] พื้นที่จัดเก็บข้อมูลสำรองยังมีข้อมูลสำรองอีก { $backups } ชุด ({ $details }) ที่ journal ไม่รู้จัก
    }

journal.window.backup.teardown.question.size.unknown = ไม่ทราบขนาด

journal.window.backup.teardown.question.unlooked = journal ตรวจดูข้อมูลสำรองทั้งหมดไม่ได้ จึงอาจมีสิ่งอื่นที่ journal ไม่ทราบอยู่ข้างใน

journal.window.export.offload.unconfirmed.body = ไฟล์ที่บันทึกไว้ขนาด { $size } ซึ่งย้ายออกจากเครื่องแล้ว ไม่ได้อยู่ใน journal นี้และจะไม่อยู่ในไฟล์ ZIP นี้ journal ยืนยันไม่ได้ว่าข้อมูลสำรองจะกู้คืนไฟล์เหล่านี้ได้หรือไม่ ก่อนเลิกใช้ journal นี้ ให้เปิดหน้าสำรองข้อมูลและลองกู้คืนไฟล์เหล่านี้

journal.window.export.offload.unconfirmed.title = ยืนยันไม่ได้ว่ากู้คืนไฟล์เก่าที่บันทึกไว้ในช่วง { $days } ได้

journal.window.export.ready.meta.dated = { $mode } · { $size } · เตรียมเมื่อ { $day } เวลา { $time }

journal.window.export.sized.counting.again = นับเมื่อ { $measured_at } · { $days } · { $files } กำลังนับใหม่อีกครั้ง

journal.window.export.sized.on.date = นับเมื่อ { $measured_at } · { $days } · { $files }

journal.window.import.removal.receipt.erase.when.many = { $when ->
    [today] รายการเหล่านี้จะลบถาวรวันนี้หากคุณไม่กู้คืน
    [tomorrow] รายการเหล่านี้จะลบถาวรพรุ่งนี้หากคุณไม่กู้คืน
   *[date] รายการเหล่านี้จะลบถาวรวัน{ $erase_day } หากคุณไม่กู้คืน
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
    [today] จะลบถาวรวันนี้หากคุณไม่กู้คืน
    [tomorrow] จะลบถาวรพรุ่งนี้หากคุณไม่กู้คืน
   *[date] จะลบถาวรวัน{ $erase_day } หากคุณไม่กู้คืน
    }

journal.window.backup.copy.destination.edit.refusals.access = พื้นที่จัดเก็บปฏิเสธการเข้าถึง จึงไม่ได้บันทึกสิ่งใด ตรวจสอบชื่อบักเก็ต และตรวจสอบว่าข้อมูลยืนยันตัวตนนี้ใช้อ่าน เขียน และลบที่นั่นได้

journal.window.backup.copy.destination.edit.refusals.backup.key.refused = พื้นที่จัดเก็บยอมรับข้อมูลยืนยันตัวตนนี้ แต่คีย์ของ journal เองเปิดข้อมูลสำรองที่นั่นไม่ได้ จึงไม่ได้บันทึกสิ่งใด ให้ขอความช่วยเหลือสำหรับปัญหานี้

journal.window.backup.copy.destination.reason.labels.access = พื้นที่จัดเก็บปฏิเสธการเข้าถึง ตรวจสอบชื่อบักเก็ต และตรวจสอบว่าข้อมูลยืนยันตัวตนนี้ใช้อ่าน เขียน และลบที่นั่นได้

journal.window.backup.copy.destination.reason.labels.credentials.refused = ปลายทางปฏิเสธข้อมูลยืนยันตัวตน ตรวจสอบแล้วลองอีกครั้ง

journal.window.backup.copy.management.rotate.failed.changing = เปลี่ยนเป็นคีย์กู้คืนใหม่ไม่เสร็จ เลือก "ดูคีย์กู้คืน" แล้วบันทึกคีย์ใหม่ โดยเก็บคีย์เก่าไว้ด้วย เปลี่ยนคีย์อีกครั้งเพื่อทำขั้นตอนให้เสร็จด้วยคีย์ใหม่เดิม หากยังไม่ได้ผล ให้ขอความช่วยเหลือ

journal.window.backup.copy.management.rotate.failed.replaced = เลือก "ดูคีย์กู้คืน" แล้วบันทึกคีย์ที่แสดง คีย์นั้นคือคีย์กู้คืนของคุณในตอนนี้ และจะใช้กู้คืนได้เมื่อการสำรองข้อมูลที่ใช้คีย์นั้นเสร็จ

journal.window.backup.copy.management.rotate.failed.unchanged = ยังไม่ได้เปลี่ยนคีย์กู้คืนของคุณ เก็บคีย์ที่คุณบันทึกไว้ตามเดิม

journal.window.backup.copy.management.status.labels.last.prune.failed = ไม่เสร็จ

journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed = journal ของคุณเปิดข้อมูลสำรองไม่ได้

journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive = ยังไม่ได้เปิดใช้ข้อมูลสำรองที่เข้ารหัสในหน้าบริการ การกู้คืนสื่อจึงหยุดลง

journal.window.backup.copy.offload.restore.reason.labels.segment.identity = journal ของคุณจับคู่ไฟล์บางส่วนกับไฟล์ที่บันทึกไว้รายการใดรายการหนึ่งไม่ได้ จึงไม่ได้กู้คืนไฟล์เหล่านั้น

journal.window.backup.copy.operation.reason.labels.backup.setup.changed = การตั้งค่าข้อมูลสำรองเปลี่ยนไปก่อนการเปลี่ยนเป็นคีย์กู้คืนใหม่จะเสร็จ การเปลี่ยนคีย์อีกครั้งจึงทำให้เสร็จไม่ได้ เลือก "ดูคีย์กู้คืน" แล้วบันทึกคีย์ใหม่ โดยเก็บคีย์เก่าไว้ด้วย จากนั้นขอความช่วยเหลือ

journal.window.backup.copy.operation.reason.labels.destination.changed = การตั้งค่าข้อมูลสำรองเปลี่ยนไประหว่างที่รายการนี้กำลังทำงาน จึงหยุดลง ลองอีกครั้ง

journal.window.backup.copy.operation.reason.labels.journal.busy = มีการเปลี่ยนแปลงอื่นใน journal ของคุณกำลังทำงานอยู่ ลองอีกครั้งในอีกสักครู่

journal.window.backup.copy.operation.reason.labels.pds.recovery.bound = เปลี่ยนคีย์กู้คืนไม่ได้ เพราะเซิร์ฟเวอร์ข้อมูลส่วนตัวของ journal ของคุณต้องใช้คีย์นี้

journal.window.backup.copy.operation.reason.labels.recovery.key.refused = คีย์กู้คืนที่ journal ของคุณมีอยู่เปิดข้อมูลสำรองนี้ไม่ได้ จึงเปลี่ยนคีย์ที่นี่ไม่ได้ ให้ขอความช่วยเหลือสำหรับปัญหานี้

journal.window.backup.copy.operation.reason.labels.teardown.unknown = journal ของคุณระบุไม่ได้ว่าการปิดการสำรองข้อมูลคืบหน้าไปถึงไหน ข้อมูลสำรองบางส่วนหรือทั้งหมดอาจถูกลบไปแล้ว ให้เริ่ม journal ใหม่แล้วเปิดหน้าสำรองข้อมูลอีกครั้ง หากการสำรองข้อมูลยังเปิดอยู่ ให้ลองอีกครั้งเพื่อทำให้เสร็จ

journal.window.backup.offload.restore.step.again = ไม่มีการนำสิ่งใดออกจากข้อมูลสำรองของคุณ ลองอีกครั้ง หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.backup.offload.restore.step.conflict = หากไฟล์ใน journal ของคุณไม่ใช่ไฟล์ที่ต้องการ ให้ขอความช่วยเหลือ ระหว่างนั้นให้คงข้อมูลสำรองไว้ตามเดิม

journal.window.backup.offload.restore.step.keep = ขอความช่วยเหลือสำหรับปัญหานี้ ระหว่างนั้นให้คงข้อมูลสำรองไว้ตามเดิม อย่าปิดการสำรองข้อมูลหรือเปลี่ยนปลายทาง เพราะอาจเก็บสำเนาเดียวของสิ่งที่ไม่กลับมาไว้

journal.window.backup.offload.restore.step.online = ไม่มีการนำสิ่งใดออกจากข้อมูลสำรองของคุณ ตรวจสอบว่าคอมพิวเตอร์ของ journal ของคุณออนไลน์อยู่ แล้วลองอีกครั้ง หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.backup.offload.restore.step.portal = เปิดใช้ที่นั่นแล้วลองอีกครั้ง หลังจากการสำรองข้อมูลที่เข้ารหัสหยุดลง 30 วัน sol pbc จะลบข้อมูลสำรองที่เก็บไว้

journal.window.backup.offload.restore.step.restart = ไม่มีการนำสิ่งใดออกจากข้อมูลสำรองของคุณ ให้เริ่ม journal ใหม่แล้วลองอีกครั้ง หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.backup.offload.restore.step.space = ไม่มีการนำสิ่งใดออกจากข้อมูลสำรองของคุณ เพิ่มพื้นที่ว่างบนคอมพิวเตอร์ของ journal ของคุณ แล้วลองอีกครั้ง หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.backup.offload.stopped.step.daily = ระบบจะไม่นำไฟล์ต้นฉบับออกจนกว่าจะตรวจสอบสำเนาในข้อมูลสำรองแล้ว และจะลองอีกครั้งทุกวัน หากยังเป็นอยู่ ให้ขอความช่วยเหลือ

journal.window.backup.offload.stopped.step.once = ระบบจะไม่นำไฟล์ต้นฉบับออกจนกว่าจะตรวจสอบสำเนาในข้อมูลสำรองแล้ว หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.backup.response.destination.result.message.the.destination.refused.access = ปลายทางปฏิเสธการเข้าถึง

journal.window.backup.restored.aside = { $files_quantity ->
   *[other] การกู้คืน journal ได้แยกไฟล์ { $files } ไฟล์ไว้ต่างหาก ซึ่งจับคู่กับไฟล์ที่บันทึกไว้ไม่ได้ ไฟล์เหล่านี้อาจเป็นไฟล์ที่บันทึกไว้ที่คุณต้องการนำกลับมา หรือสำเนาของสิ่งที่คุณลบถาวรไปแล้ว
    }

journal.window.backup.restored.aside.step = { $files_quantity ->
   *[other] ขอความช่วยเหลือเพื่อนำกลับเข้าที่หรือนำออก
    }

journal.window.backup.restored.aside.stored = { $files_quantity ->
   *[other] พื้นที่จัดเก็บข้อมูลสำรองของคุณอาจยังเก็บสำเนาไว้อยู่ด้วย
    }

journal.window.backup.restored.hide = ซ่อนรายการนี้

journal.window.backup.restored.untold = { $files_quantity ->
   *[other] เมื่อกู้คืน journal ของคุณ มีไฟล์ { $files } ไฟล์ที่ไม่กลับมา และ journal ของคุณระบุไม่ได้ว่าไฟล์เหล่านั้นถูกนำออกโดยตั้งใจหรือไม่ ขอความช่วยเหลือเพื่อค้นหาไฟล์เหล่านี้ และเก็บพื้นที่จัดเก็บข้อมูลสำรองไว้จนกว่าคุณจะค้นหาเสร็จ เพราะไฟล์เหล่านี้อาจยังอยู่ที่นั่น
    }

journal.window.backup.restored.untold.unknown = เมื่อกู้คืน journal ของคุณ ตรวจสอบไม่ได้ว่ามีไฟล์ใดขาดหายไปหรือไม่ ขอความช่วยเหลือเพื่อค้นหาไฟล์ที่อาจหายไป และเก็บพื้นที่จัดเก็บข้อมูลสำรองไว้จนกว่าคุณจะค้นหาเสร็จ เพราะไฟล์ที่หายไปอาจยังอยู่ที่นั่น

journal.window.export.err.busy.body = กำลังเตรียมหรือดาวน์โหลดสำเนาอื่นอยู่ ลองอีกครั้งเมื่อเสร็จแล้ว

journal.window.export.err.busy.title = กำลังดำเนินการสำเนาอื่นอยู่

journal.window.export.err.download.body = ไฟล์ ZIP ที่เตรียมไว้หายไปหรืออ่านไม่ได้ เตรียมสำเนาใหม่ หากเกิดซ้ำอีก ให้ขอความช่วยเหลือ

journal.window.export.err.download.title = ดาวน์โหลดสำเนานี้ไม่ได้

journal.window.import.consent.removal.never.started.many = รายการเหล่านี้ยังไม่เคยเริ่ม จึงไม่ได้นำสิ่งใดเข้าสู่ journal ของคุณ

journal.window.import.consent.removal.never.started.one = รายการนี้ยังไม่เคยเริ่ม จึงไม่ได้นำสิ่งใดเข้าสู่ journal ของคุณ

journal.window.import.consent.removal.never.started.own.erase = การดำเนินการนี้จะลบไฟล์ต้นฉบับใด ๆ ที่แต่ละรายการนำเข้าเก็บไว้ รวมถึงแถวในประวัติการนำเข้าของคุณอย่างถาวร

journal.window.import.consent.removal.never.started.own.move = การดำเนินการนี้จะย้ายไฟล์ต้นฉบับใด ๆ ที่แต่ละรายการนำเข้าเก็บไว้ และแถวในประวัติการนำเข้าของคุณไปถังขยะ

journal.window.import.detail.audio.gap.part = ช่วงเวลา { $start } ถึง { $end } ของไฟล์ที่บันทึกไว้

journal.window.import.detail.audio.gap.recording = ช่วงเวลา { $start } ถึง { $end } ของไฟล์ที่บันทึกไว้เมื่อ { $recorded }

journal.window.import.detail.audio.gap.said = { $quantity ->
   *[other] อ่านบางส่วนของไฟล์ที่บันทึกไว้ { $count } ไฟล์ไม่ได้ จึงไม่ได้อยู่ใน journal ของคุณ ส่วนที่เหลือยังอยู่
    }

journal.window.import.detail.audio.gap.step.app = หากไฟล์ต้นฉบับยังอยู่ใน { $app } ให้เปิดเล่นที่นั่นเพื่อตรวจดูส่วนที่ขาดหาย journal จะไม่ลองอีกครั้ง

journal.window.import.detail.audio.gap.step.file = หากยังมีไฟล์ต้นฉบับอยู่ ให้เปิดเล่นเพื่อตรวจดูส่วนที่ขาดหาย journal จะไม่ลองอีกครั้ง

journal.window.import.detail.details.label = รายละเอียด

journal.window.import.history.count.imports = { $import_quantity ->
   *[other] รายการนำเข้า { $imports } รายการ
    }

journal.window.import.import.delete.copy.waits.erase = ยังไม่ได้ลบถาวรรายการนี้ เพราะมีการนำเข้าหรือการลบอื่นกำลังทำงานอยู่ ลองอีกครั้งเมื่อเสร็จแล้ว

journal.window.import.import.delete.copy.waits.move = ยังไม่ได้ย้ายรายการนี้ เพราะมีการนำเข้าหรือการลบอื่นกำลังทำงานอยู่ ลองอีกครั้งเมื่อเสร็จแล้ว

journal.window.import.removal.date.added = เพิ่มเมื่อ { $day }

journal.window.import.import.delete.copy.originals.go.many = สื่อต้นฉบับจากช่วงของการนำเข้าเหล่านี้ที่อยู่ในถังขยะจะถูกลบถาวรไปด้วย

journal.window.import.import.delete.copy.originals.go.one = สื่อต้นฉบับจากช่วงของการนำเข้านี้ที่อยู่ในถังขยะจะถูกลบถาวรไปด้วย

journal.window.import.import.delete.copy.originals.stay.many = ไฟล์ต้นฉบับที่เสียหายจากช่วงของการนำเข้าเหล่านี้จะอยู่ในถังขยะจนถึงวันที่ลบถาวร เมื่อลบการนำเข้าเหล่านี้ถาวรแล้ว คุณจะกู้คืนไฟล์เหล่านั้นไม่ได้

journal.window.import.import.delete.copy.originals.stay.one = ไฟล์ต้นฉบับที่เสียหายจากช่วงของการนำเข้านี้จะอยู่ในถังขยะจนถึงวันที่ลบถาวร เมื่อลบการนำเข้านี้ถาวรแล้ว คุณจะกู้คืนไฟล์เหล่านั้นไม่ได้

journal.window.import.import.delete.copy.shared.note = รายการนี้ยังอยู่เพราะข้อมูลรายการเวลา { $time } ของ { $day } ของการนำเข้านี้ใน journal เสียหาย รายการดังกล่าวที่แชร์กับอีกการนำเข้าอาจเป็นสำเนาเดียวที่เหลือ ลบรายการนั้นในหน้าความทรงจำแล้วลองอีกครั้ง

journal.window.import.leave.file.question = ไฟล์ที่เลือกยังไม่ได้นำเข้า หากออกตอนนี้จะต้องเลือกใหม่ ต้องการออกเลยไหม?

journal.window.backup.offload.storage.elsewhere = journal ของคุณสำรองไฟล์ที่บันทึกไว้บางรายการจาก { $dates } ไว้ในพื้นที่จัดเก็บก่อนหน้านี้ เก็บพื้นที่จัดเก็บนั้นไว้ หากสลับกลับไปใช้ได้ คุณลองกู้คืนไฟล์เหล่านั้นจากที่นั่นได้

journal.window.backup.offload.storage.restore = journal ของคุณจะลองกู้คืนไฟล์ที่บันทึกไว้ในข้อมูลสำรองที่ใช้อยู่ตอนนี้

journal.window.backup.offload.storage.skipped = ไฟล์ที่บันทึกไว้บางรายการที่ journal ของคุณสำรองไว้ในพื้นที่จัดเก็บก่อนหน้านี้ไม่ได้กลับมา

journal.window.backup.offload.storage.unknown = journal ของคุณบอกไม่ได้ว่าข้อมูลสำรองใดเก็บไฟล์ที่บันทึกไว้บางรายการจาก { $dates } เก็บพื้นที่จัดเก็บข้อมูลสำรองก่อนหน้านี้ใด ๆ ไว้จนกว่าคุณจะทราบ

journal.window.backup.offload.storage.elsewhere.days = { $days_quantity ->
   *[other] journal ของคุณสำรองไฟล์ที่บันทึกไว้บางรายการจากวันต่าง ๆ { $days } วันไว้ในพื้นที่จัดเก็บก่อนหน้านี้ เก็บพื้นที่จัดเก็บนั้นไว้ หากสลับกลับไปใช้ได้ คุณลองกู้คืนไฟล์เหล่านั้นจากที่นั่นได้
}

journal.window.backup.offload.storage.unknown.days = { $days_quantity ->
   *[other] journal ของคุณบอกไม่ได้ว่าข้อมูลสำรองใดเก็บไฟล์ที่บันทึกไว้บางรายการจากวันต่าง ๆ { $days } วัน เก็บพื้นที่จัดเก็บข้อมูลสำรองก่อนหน้านี้ใด ๆ ไว้จนกว่าคุณจะทราบ
}

journal.window.import.ox.detail.document.choice = ไฟล์นี้ไม่ใช่ไฟล์ส่งออกที่ journal ของคุณรู้จัก แต่คุณยังนำเข้ามาเป็นเอกสารเพื่ออ่านและค้นหาได้

journal.window.backup.linked.chronicle = การสำรองข้อมูลหยุดลง เพราะ chronicle เป็นโฟลเดอร์ที่ลิงก์ไว้ การสำรองข้อมูลรวมเนื้อหาภายในไม่ได้

journal.window.backup.linked.folders = การสำรองข้อมูลครั้งล่าสุดเก็บลิงก์ไปยังโฟลเดอร์เหล่านี้ แต่เว้นเนื้อหาภายในไว้: { $folders }

journal.window.import.detail.merge.choices.hidden = สถานที่หรือชื่อที่คุณซ่อนไว้ในไฟล์เก็บถาวร ซ่อนไว้ที่นี่ด้วย

journal.window.backup.copy.action.labels.confirm.key = ยืนยันคีย์

journal.window.backup.copy.management.rotate.confirm.leak = ผู้ที่เคยเปิดหรือคัดลอกข้อมูลสำรองของคุณไปแล้วจะยังอ่านสิ่งที่คัดลอกไว้ได้ หากบุคคลนั้นเข้าถึงพื้นที่จัดเก็บข้อมูลสำรองได้ด้วย ก็จะอ่านส่วนที่เหลือและข้อมูลสำรองชุดใหม่กว่าทั้งหมดได้ รวมถึงอาจลบข้อมูลสำรองทั้งหมดได้

journal.window.backup.copy.management.rotate.confirm.leak.hosted = ผู้ใดก็ตามที่ลงชื่อเข้าใช้หน้าบริการในชื่อของคุณได้จะเข้าถึงพื้นที่จัดเก็บข้อมูลสำรองได้ หากมีผู้อื่นทำเช่นนั้นได้ ให้ปิดการเข้าถึงของบุคคลนั้นในหน้าบริการก่อนเปลี่ยนคีย์ ตรวจสอบให้แน่ใจว่ามีเพียงคุณที่เปิดอีเมลได้ เพราะรหัสลงชื่อเข้าใช้จะส่งไปที่นั่น จากนั้นนำอีเมลหรือพาสคีย์ที่ไม่ใช่ของคุณออกจากหน้าบริการ และลงชื่อออกจากอุปกรณ์อื่นทั้งหมด หากนำรายการใดออกไม่ได้ ให้เปลี่ยนคีย์อยู่ดีแล้วขอความช่วยเหลือ ตอนนี้ให้เปลี่ยนคีย์ แม้คุณจะเคยเปลี่ยนไปแล้วก่อนทำขั้นตอนเหล่านี้ ผู้ที่เคยเปิดข้อมูลสำรองไปแล้วอาจยังเข้าถึงพื้นที่จัดเก็บได้อีกไม่เกิน 3 วัน และอาจพบคีย์ใหม่ในข้อมูลสำรองครั้งถัดไป หากอาจมีผู้เปิดข้อมูลสำรองไปแล้ว ให้เปลี่ยนคีย์อีกครั้งหลังผ่านไป 3 วัน

journal.window.backup.copy.management.rotate.confirm.leak.own = เพื่อกันไม่ให้บุคคลนั้นเข้าถึงพื้นที่จัดเก็บของคุณ ให้เปลี่ยนคีย์ให้เสร็จและบันทึกคีย์ใหม่ก่อน จากนั้นสร้างข้อมูลยืนยันตัวตนใหม่ที่ผู้ให้บริการพื้นที่จัดเก็บ นำมากรอกที่นี่ผ่าน "เปลี่ยนปลายทาง" แล้วลบข้อมูลยืนยันตัวตนเดิมที่นั่นทันที

journal.window.backup.copy.management.rotate.confirm.leak.title = หากผู้อื่นอาจมีคีย์เดิมของคุณ การเปลี่ยนคีย์อาจไม่เพียงพอ

journal.window.backup.copy.management.rotate.confirm.leak.wait = ทำขั้นตอนนี้ให้เสร็จก่อน เมื่อเสร็จแล้ว คุณจะอ่านวิธีกันไม่ให้ผู้อื่นเข้าถึงพื้นที่จัดเก็บของคุณได้ที่นี่

journal.window.backup.copy.management.rotate.failed.left = ไม่ได้เปลี่ยนคีย์กู้คืนของคุณ เพราะการตั้งค่าข้อมูลสำรองเปลี่ยนไปหรือตรวจสอบไม่ได้ เลือก "เปลี่ยนคีย์กู้คืน" อีกครั้งแล้วอ่านข้อความที่แสดงก่อน หากเกิดขึ้นอีก ให้ขอความช่วยเหลือ

journal.window.backup.copy.management.rotate.left.at = การเปลี่ยนคีย์ยังไม่เสร็จที่พื้นที่จัดเก็บเดิมของคุณ "{ $where }"

journal.window.backup.copy.management.rotate.left.body = คุณเปลี่ยนคีย์ที่นี่ได้ หากข้อมูลสำรองเดิมยังอยู่ เมื่อเปลี่ยนคีย์แล้ว journal ของคุณจะเลิกใช้ข้อมูลสำรองนั้น: จะใช้ข้อมูลสำรองนั้นอีกไม่ได้ คีย์ใหม่จะเปิดไม่ได้ และผู้ที่มีคีย์เดิมยังเปิดได้ หากอาจยังต้องใช้ข้อมูลสำรองเดิม ให้ขอความช่วยเหลือก่อน

journal.window.backup.copy.management.rotate.left.earlier = การเปลี่ยนคีย์ยังไม่เสร็จที่พื้นที่จัดเก็บเดิมของคุณ

journal.window.backup.copy.management.rotate.left.hosted = การเปลี่ยนคีย์ยังไม่เสร็จในข้อมูลสำรองที่เข้ารหัสชุดเดิมของคุณ ซึ่งดำเนินการโดย sol pbc

journal.window.backup.copy.management.rotate.left.refused = journal ของคุณสำรองข้อมูลไปยังพื้นที่จัดเก็บนี้ไม่ได้ จึงไม่ได้บันทึกอะไรไว้ พื้นที่นี้อาจมีข้อมูลสำรองที่ต้องใช้คีย์กู้คืนชุดเดิม หรือตรวจสอบไม่ได้ ลองอีกครั้ง หรือเลือกบักเก็ตหรือโฟลเดอร์อื่น หากไม่ได้ผล ให้ขอความช่วยเหลือ

journal.window.backup.copy.management.rotate.left.refused.enable = journal ของคุณสำรองข้อมูลไปยังพื้นที่จัดเก็บนี้ไม่ได้ เพราะมีข้อมูลสำรองที่ journal เลิกใช้ไปแล้วตอนที่คุณเปลี่ยนคีย์กู้คืน เลือกบักเก็ตหรือโฟลเดอร์อื่น

journal.window.backup.copy.management.rotate.left.refused.hosted = journal ของคุณกลับไปใช้ข้อมูลสำรองที่เข้ารหัสชุดเดิมที่ดำเนินการโดย sol pbc ไม่ได้ หรือตรวจสอบไม่ได้ ลองอีกครั้ง และหากไม่ได้ผล ให้ขอความช่วยเหลือ
