journal.window.entities.accessible.label.dismiss = ปิด

journal.window.entities.accessible.name.close = ปิด

journal.window.entities.accessible.name.entity.folders = โฟลเดอร์เอนทิตี

journal.window.entities.accessible.name.search.detected.entities = ค้นหาเอนทิตีที่ตรวจพบ

journal.window.entities.accessible.name.search.entities = ค้นหาเอนทิตี

journal.window.entities.accessible.name.search.entity.cards = ค้นหาการ์ดเอนทิตี

journal.window.entities.accessible.name.sort.entities = จัดเรียงเอนทิตี

journal.window.entities.button.detail.reattach = เพิ่มกลับ

journal.window.entities.button.label.attach.to.facet = เชื่อมโยงกับ facet

journal.window.entities.button.label.cancel = ยกเลิก

journal.window.entities.button.label.detach = เว้นไว้

journal.window.entities.button.label.hide = ซ่อน

journal.window.entities.button.label.next = ถัดไป

journal.window.entities.button.label.previous = ก่อนหน้า

journal.window.entities.button.label.save.changes = บันทึกการเปลี่ยนแปลง

journal.window.entities.column.heading.description = คำอธิบาย

journal.window.entities.column.heading.name = ชื่อ

journal.window.entities.connections.calendar.last.day = { $day }

journal.window.entities.connections.evidence.show.more = { $shown_quantity ->
    *[other] แสดง { $shown } จาก { $total_quantity ->
        *[other] { $total }
    } ดูเพิ่มเติม
}

journal.window.entities.connections.row.attendance = { $total_quantity ->
    *[other] ร่วมเหตุการณ์ { $total } ครั้ง · { $day }
}

journal.window.entities.connections.row.direct = { $total_quantity ->
        *[other] { $total } รายการ · { $day }
    }

journal.window.entities.connections.summary = { $direct_quantity ->
    *[other] { $direct } มีหลักฐานโดยตรง · { $shared_quantity ->
        *[other] { $shared }
    } จากเหตุการณ์ที่เข้าร่วมด้วยกันเท่านั้น
}

journal.window.entities.connections.summary.with.calendar = { $direct_quantity ->
    *[other] { $direct } มีหลักฐานโดยตรง · { $shared_quantity ->
        *[other] { $shared }
    } จากเหตุการณ์ที่เข้าร่วมด้วยกันเท่านั้น · { $calendar_quantity ->
        *[other] { $calendar }
    } จากปฏิทินของคุณเท่านั้น
}

journal.window.entities.connections.you.calendar.latest = เฉพาะในปฏิทินของคุณ · ล่าสุด { $day }

journal.window.entities.copy.cards.empty = ยังไม่มีเอนทิตีใน facet นี้ ติดดาวรายการด้านล่างที่อยากเก็บไว้ หรือเพิ่มเอง

journal.window.entities.copy.conn.ambiguous = รายการนี้อาจตรงกับเอนทิตีมากกว่าหนึ่งรายการ

journal.window.entities.copy.conn.calendar.only = เฉพาะปฏิทิน

journal.window.entities.copy.conn.empty = ยังไม่มีการบันทึกความเชื่อมโยง ความเชื่อมโยงจะปรากฏเมื่อพบเอนทิตีนี้พร้อมกับบุคคลหรือสิ่งอื่น

journal.window.entities.copy.conn.events.only = เฉพาะเหตุการณ์

journal.window.entities.copy.conn.evidence.caption = รายการที่เกี่ยวข้อง: เป็นหลักฐาน ไม่ใช่ข้อสรุป

journal.window.entities.copy.conn.evidence.failed = โหลดรายการเหล่านี้ไม่ได้ ลองอีกครั้ง

journal.window.entities.copy.conn.evidence.more = แสดง { $slot1 } จาก { $slot2 } ดูเพิ่มเติม

journal.window.entities.copy.conn.evidence.view.entity = ดูเอนทิตี →

journal.window.entities.copy.conn.horizon = ความเชื่อมโยงจากการอยู่ที่เดียวกันย้อนหลังถึง { $slot1 } เท่านั้น ข้อมูลช่วง { $slot2 } วันก่อนหน้านั้นยังอยู่ใน journal ของคุณ แต่ยังไม่ได้สร้างความเชื่อมโยง

journal.window.entities.copy.conn.horizon.one = ความเชื่อมโยงจากการอยู่ที่เดียวกันย้อนหลังถึง { $slot1 } เท่านั้น ข้อมูลอีก 1 วันก่อนหน้านั้นยังอยู่ใน journal ของคุณ แต่ยังไม่ได้สร้างความเชื่อมโยง

journal.window.entities.copy.conn.index.action = ตรวจสอบสถานะระบบ →

journal.window.entities.copy.conn.index.status.action = ตรวจสอบสถานะของ journal →

journal.window.entities.copy.conn.index.unavailable = ตอนนี้ดูความเชื่อมโยงไม่ได้

journal.window.entities.copy.conn.kind.chip.words.mentioned = การกล่าวถึง

journal.window.entities.copy.conn.kind.words.attended.with = เหตุการณ์

journal.window.entities.copy.conn.kind.words.co.present = อยู่ที่เดียวกัน

journal.window.entities.copy.conn.kind.words.created = สร้าง

journal.window.entities.copy.conn.kind.words.family.of = ครอบครัว

journal.window.entities.copy.conn.kind.words.knows = รู้จัก

journal.window.entities.copy.conn.kind.words.mentioned = กล่าวถึง

journal.window.entities.copy.conn.kind.words.messaged.with = ส่งข้อความหากัน

journal.window.entities.copy.conn.kind.words.other = เกี่ยวข้อง

journal.window.entities.copy.conn.kind.words.party.of = เป็นฝ่ายที่เกี่ยวข้อง

journal.window.entities.copy.conn.kind.words.reports.to = ขึ้นตรงต่อ

journal.window.entities.copy.conn.kind.words.scheduled.with = มีนัดร่วมกัน

journal.window.entities.copy.conn.kind.words.spoke.with = คุยกัน

journal.window.entities.copy.conn.kind.words.uses = ใช้

journal.window.entities.copy.conn.kind.words.works.at = ทำงานที่

journal.window.entities.copy.conn.kind.words.works.with = ทำงานด้วย

journal.window.entities.copy.conn.label.fallbacks.co.present = ช่วงเวลาที่อยู่ที่เดียวกัน

journal.window.entities.copy.conn.label.fallbacks.mentioned = มีการพูดถึงในบทสนทนา

journal.window.entities.copy.conn.label.fallbacks.spoke.with = บทสนทนา

journal.window.entities.copy.conn.load.failed = โหลดความเชื่อมโยงไม่ได้ ลองอีกครั้ง

journal.window.entities.copy.conn.row.meta = { $slot1 } ช่วงเวลา · { $slot2 }

journal.window.entities.copy.conn.row.meta.attendance = ร่วมเหตุการณ์ { $slot1 } ครั้ง · { $slot2 }

journal.window.entities.copy.conn.row.meta.one = 1 ช่วงเวลา · { $slot1 }

journal.window.entities.copy.conn.row.meta.one.attendance = ร่วมเหตุการณ์ 1 ครั้ง · { $slot1 }

journal.window.entities.copy.conn.row.meta.scheduled = { $slot1 }

journal.window.entities.copy.conn.source.words.calendar = กิจกรรมในปฏิทิน

journal.window.entities.copy.conn.source.words.co.presence = ช่วงเวลาที่มีร่วมกัน

journal.window.entities.copy.conn.source.words.document = เอกสาร

journal.window.entities.copy.conn.source.words.event.legacy = กิจกรรมก่อนหน้าในปฏิทิน

journal.window.entities.copy.conn.source.words.mention = บทสนทนา

journal.window.entities.copy.conn.source.words.messaging = ข้อความ

journal.window.entities.copy.conn.source.words.participation = บันทึกกิจกรรม

journal.window.entities.copy.conn.source.words.speaker = บทสนทนา

journal.window.entities.copy.conn.summary = { $slot1 } มีหลักฐานโดยตรง · { $slot2 } จากเหตุการณ์ที่เข้าร่วมด้วยกันเท่านั้น

journal.window.entities.copy.conn.summary.calendar = { $slot1 } จากปฏิทินของคุณเท่านั้น

journal.window.entities.copy.conn.with.you.eyebrow = กับคุณ

journal.window.entities.copy.conn.with.you.failed = เมื่อสักครู่ตรวจสอบประวัติของคุณกับเอนทิตีนี้ไม่ได้

journal.window.entities.copy.conn.with.you.toggle = ดูรายการที่เกี่ยวข้อง ›

journal.window.entities.copy.detach.confirm = กัน { $slot1 } ออกจาก { $slot2 } ไหม? รายการยังอยู่ใน journal ของคุณ และเพิ่มกลับได้ทุกเมื่อ

journal.window.entities.copy.detach.done = กันออกจาก { $slot1 } แล้ว { $slot2 } ยังอยู่ใน journal ของคุณ

journal.window.entities.copy.detach.find.action = ค้นหาใน journal ของคุณ →

journal.window.entities.copy.detach.reattach.action = เพิ่มกลับ →

journal.window.entities.copy.detected.all.hidden = รายการที่ตรวจพบที่นี่เมื่อเร็ว ๆ นี้ถูกซ่อนไว้ทั้งหมด

journal.window.entities.copy.detected.empty = ยังไม่มีรายการ เมื่อเพิ่มข้อมูลใน journal ของคุณ ผู้คน สถานที่ และสิ่งต่าง ๆ จะปรากฏที่นี่

journal.window.entities.copy.detected.hidden.badge = ซ่อนอยู่

journal.window.entities.copy.detected.hidden.count = ซ่อน { $slot1 } ชื่อใน { $slot2 }

journal.window.entities.copy.detected.hidden.count.one = ซ่อน 1 ชื่อใน { $slot1 }

journal.window.entities.copy.detected.hidden.heading = ซ่อนอยู่ใน { $slot1 }

journal.window.entities.copy.detected.hidden.last = ตรวจพบล่าสุด { $slot1 }

journal.window.entities.copy.detected.hidden.lede = ชื่อที่ซ่อนยังอยู่ใน journal ของคุณ และจะยังซ่อนอยู่ไม่ว่าจะปรากฏอีกกี่ครั้ง ค้นหาข้อมูลที่พบของชื่อนี้ใน facet นี้ไม่ได้ เอเจนต์ที่เชื่อมต่อเข้าถึงไม่ได้ และ journal จะไม่เพิ่มชื่อนี้ใน facet นี้

journal.window.entities.copy.detected.hidden.show = แสดงรายการที่ซ่อน

journal.window.entities.copy.detected.hidden.stop.show = หยุดแสดงรายการที่ซ่อน

journal.window.entities.copy.detected.hide.action = ซ่อน { $slot1 } ใน { $slot2 }

journal.window.entities.copy.detected.hide.done = ซ่อน { $slot1 } ใน { $slot2 } แล้ว

journal.window.entities.copy.detected.hide.done.detail = ชื่อนี้จะยังซ่อนอยู่ไม่ว่าจะปรากฏอีกกี่ครั้ง

journal.window.entities.copy.detected.hide.failed = ซ่อน { $slot1 } ไม่ได้ ไม่มีการเปลี่ยนแปลง

journal.window.entities.copy.detected.hide.no.search = ข้อมูลที่พบของชื่อนี้ใน facet นี้อาจยังปรากฏในการค้นหา และเอเจนต์ที่เชื่อมต่ออาจยังเข้าถึงได้

journal.window.entities.copy.detected.hide.try.again = ลองอีกครั้ง

journal.window.entities.copy.detected.still.hidden = { $slot1 } ยังคงตรงกับ { $slot2 } ซึ่งเป็นเอนทิตีที่ซ่อนอยู่

journal.window.entities.copy.detected.still.hidden.open = เปิด { $slot1 }

journal.window.entities.copy.detected.unhide = เลิกซ่อน

journal.window.entities.copy.detected.unhide.failed = เลิกซ่อน { $slot1 } ไม่ได้ ไม่มีการเปลี่ยนแปลง

journal.window.entities.copy.detected.unreadable = แสดงรายการที่ตรวจพบไม่ได้ เพราะ journal ของคุณอ่านรายชื่อที่คุณซ่อนใน facet นี้ไม่ได้

journal.window.entities.copy.faces.busy = ตอนนี้ journal ของคุณกำลังจัดการข้อมูลใบหน้า จึงไม่มีการเปลี่ยนแปลง

journal.window.entities.copy.faces.change = เปลี่ยนรูปโปรไฟล์

journal.window.entities.copy.faces.changed = รายการนี้เปลี่ยนไปหลังจากโหลดหน้า จึงเลิกทำไม่ได้

journal.window.entities.copy.faces.chosen.alt = รูปโปรไฟล์ของ { $slot1 }

journal.window.entities.copy.faces.confirmed.lede = คุณเลือกรูปโปรไฟล์นี้ให้ { $slot1 }

journal.window.entities.copy.faces.disabled = ปิดคำแนะนำรูปโปรไฟล์อยู่ จึงไม่มีการเปลี่ยนแปลง

journal.window.entities.copy.faces.dismissed.lede = คุณเลือกไม่ใช้รูปโปรไฟล์ให้ { $slot1 } หากพบใบหน้าอื่นที่อาจเป็น { $slot2 } ใบหน้านั้นอาจปรากฏที่นี่

journal.window.entities.copy.faces.done.chosen = บันทึกรูปโปรไฟล์ให้ { $slot1 } แล้ว

journal.window.entities.copy.faces.done.dismissed = ไม่มีรูปโปรไฟล์ให้ { $slot1 }

journal.window.entities.copy.faces.done.rejected = ตกลง รูปนั้นไม่ใช่ { $slot1 }

journal.window.entities.copy.faces.face.alt = ใบหน้าจากการประชุมเมื่อ { $slot1 } ที่อาจเป็น { $slot2 }

journal.window.entities.copy.faces.facet.hint = เลือกรูปโปรไฟล์ให้ { $slot1 }

journal.window.entities.copy.faces.failed = บันทึกไม่สำเร็จ

journal.window.entities.copy.faces.from.day = จากการประชุมเมื่อ { $slot1 }

journal.window.entities.copy.faces.gone = ไม่มีใบหน้านั้นให้ดูแล้ว

journal.window.entities.copy.faces.heading = รูปโปรไฟล์

journal.window.entities.copy.faces.load.failed = โหลดใบหน้าเหล่านี้ไม่ได้

journal.window.entities.copy.faces.merge.reason = ใบหน้าจากการประชุมของคุณบ่งชี้ว่าทั้งสองอาจเป็นคนเดียวกัน

journal.window.entities.copy.faces.none = ไม่มีรูปไหนเลย

journal.window.entities.copy.faces.not.them = ไม่ใช่ { $slot1 }

journal.window.entities.copy.faces.possible.lede = ใบหน้าเหล่านี้จากการประชุมของคุณอาจเป็น { $slot1 } จะยังไม่ใช้รูปใดจนกว่าคุณจะเลือก

journal.window.entities.copy.faces.possible.title = เลือกรูปโปรไฟล์ให้ { $slot1 }

journal.window.entities.copy.faces.refresh = รีเฟรช

journal.window.entities.copy.faces.remove = ไม่ใช้รูปโปรไฟล์

journal.window.entities.copy.faces.retry = ลองอีกครั้ง

journal.window.entities.copy.faces.see.others = เลือกรูปอื่น

journal.window.entities.copy.faces.settings.link = เปิดในการตั้งค่า

journal.window.entities.copy.faces.show.again = เลิกทำ

journal.window.entities.copy.faces.source.anchored = ข้างชื่อของบุคคลนั้น

journal.window.entities.copy.faces.source.box = ในไทล์วิดีโอของบุคคลนั้น

journal.window.entities.copy.faces.stale = รายการนี้เปลี่ยนไปหลังจากโหลดหน้า จึงไม่ได้บันทึกอะไร

journal.window.entities.copy.faces.suggested.badge = แนะนำ

journal.window.entities.copy.faces.suggested.lede = journal ของคุณเลือกใบหน้านี้จากไฟล์บันทึกการประชุมของคุณ รูปนี้เป็นเพียงคำแนะนำจนกว่าคุณจะยืนยัน

journal.window.entities.copy.faces.suggested.lede.photos = journal ของคุณเลือกรูปโปรไฟล์นี้จากการประชุมของคุณ รูปนี้เป็นเพียงคำแนะนำจนกว่าคุณจะยืนยัน

journal.window.entities.copy.faces.suggested.title = นี่ใช่ { $slot1 } ไหม?

journal.window.entities.copy.faces.unconfirmed.alt = ใบหน้าจากการประชุมที่อาจเป็น { $slot1 } ยังไม่ได้ยืนยัน

journal.window.entities.copy.faces.unconfirmed.badge = ยังไม่ได้ยืนยัน

journal.window.entities.copy.faces.undo = เลิกทำ

journal.window.entities.copy.faces.undone = เลิกทำแล้ว

journal.window.entities.copy.faces.use = ใช้รูปโปรไฟล์นี้

journal.window.entities.copy.faces.yes = ใช่ ใช้รูปโปรไฟล์นี้

journal.window.entities.copy.grid.clear.range = ล้างช่วง

journal.window.entities.copy.grid.day.one = วัน

journal.window.entities.copy.grid.day.other = วัน

journal.window.entities.copy.grid.default.day = วันล่าสุด: { $slot1 }

journal.window.entities.copy.grid.lede = { $slot1 } { $slot2 } ในช่วง { $slot3 } { $slot4 }

journal.window.entities.copy.grid.range = { $slot1 } – { $slot2 }

journal.window.entities.copy.grid.show.all = แสดงทั้งหมด { $slot1 } { $slot2 }

journal.window.entities.copy.grid.title = โน้ตตามช่วงเวลา

journal.window.entities.copy.grid.unit.none = ยังไม่มี

journal.window.entities.copy.grid.unit.one = โน้ต

journal.window.entities.copy.grid.unit.other = โน้ต

journal.window.entities.copy.hide.pane.help = ย้ายเอนทิตีนี้ไปยังรายการที่ซ่อน ซึ่งคุณเลิกซ่อนได้ การค้นหาจะไม่แสดงโน้ตที่บันทึกไว้และข้อมูลที่พบของชื่อนี้ใน facet เอเจนต์ที่เชื่อมต่อก็เข้าถึงไม่ได้

journal.window.entities.copy.obs.disclosure = แสดงโน้ตล่าสุด { $slot1 } รายการจากทั้งหมด { $slot2 } รายการ

journal.window.entities.copy.obs.empty = ยังไม่มีรายการร่วมกับ { $slot1 }

journal.window.entities.copy.obs.heading = โน้ต

journal.window.entities.copy.obs.load.failed = โหลดโน้ตเหล่านี้ไม่ได้ ลองอีกครั้ง →

journal.window.entities.copy.obs.source.link.title = ดูวันนั้น

journal.window.entities.copy.scope.empty.action = แสดง journal ทั้งหมดของคุณ

journal.window.entities.copy.scope.empty.body = เอนทิตีจะปรากฏที่นี่เมื่อ journal ของคุณเก็บข้อมูลผู้คน สถานที่ และโครงการใน facet นี้

journal.window.entities.copy.scope.empty.title = ยังไม่มีรายการใน { $slot1 }

journal.window.entities.copy.scope.facet.missing = facet นั้นไม่อยู่ใน journal ของคุณแล้ว ตอนนี้จึงแสดง journal ของคุณทั้งหมด

journal.window.entities.copy.scope.showing = กำลังแสดง

journal.window.entities.copy.trust.action.failed = เปลี่ยนแปลงเอนทิตีไม่สำเร็จ

journal.window.entities.copy.trust.heading = การรวมและชื่ออื่น

journal.window.entities.copy.trust.history.change = { $slot1 } → { $slot2 }

journal.window.entities.copy.trust.history.empty = ยังไม่มีประวัติข้อมูลระบุตัว

journal.window.entities.copy.trust.history.heading = ประวัติเวอร์ชัน

journal.window.entities.copy.trust.history.suggested.by = แนะนำโดย { $slot1 }

journal.window.entities.copy.trust.history.summary = { $slot1 } · { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.identity.none = ไม่มีข้อมูลระบุตัวก่อนหน้า

journal.window.entities.copy.trust.identity.summary = { $slot1 } · { $slot2 } · ชื่ออื่น: { $slot3 }

journal.window.entities.copy.trust.load.failed = โหลดรายละเอียดการรวมไม่ได้ ลองอีกครั้ง

journal.window.entities.copy.trust.merge.action = ดูตัวอย่างก่อนรวม

journal.window.entities.copy.trust.merge.confirm = รวม { $slot1 } เข้าใน { $slot2 }? เมื่อรวมแล้วจะเลิกทำไม่ได้

journal.window.entities.copy.trust.merge.confirm.action = ยืนยันการรวม

journal.window.entities.copy.trust.merge.done = รวมแล้ว

journal.window.entities.copy.trust.merge.label = รวมเข้าใน

journal.window.entities.copy.trust.preview.counts = เพิ่มตัวอย่างเสียง: { $slot1 } · ตัวอย่างหลังรวม: { $slot2 } · โน้ตในชื่อที่จะรวม: { $slot3 } · เปลี่ยนป้ายกำกับผู้พูด: { $slot4 } · เปลี่ยนบันทึกกิจกรรม: { $slot5 }

journal.window.entities.copy.trust.preview.summary = ชื่ออื่นที่เพิ่ม: { $slot1 } · อีเมลที่เพิ่ม: { $slot2 }

journal.window.entities.copy.trust.restore.action = กู้คืนเวอร์ชันนี้

journal.window.entities.copy.trust.restore.confirm = กู้คืนข้อมูลระบุตัวจากเวอร์ชันนี้? ข้อมูลระบุตัวปัจจุบันจะยังอยู่ในประวัติ

journal.window.entities.copy.trust.suggestion.summary = { $slot1 } → { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.suggestions.empty = ไม่มีคำแนะนำการรวมที่รอจัดการสำหรับเอนทิตีนี้

journal.window.entities.copy.trust.suggestions.heading = คำแนะนำการรวมที่รอจัดการ

journal.window.entities.copy.voice.changed = ตัวอย่างนั้นเปลี่ยนไปแล้ว รีเฟรชรายการก่อนนำออก

journal.window.entities.copy.voice.empty = ไม่มีตัวอย่างเสียงที่บันทึกไว้สำหรับบุคคลนี้

journal.window.entities.copy.voice.error = อ่านหรือเปลี่ยนตัวอย่างเสียงเหล่านั้นไม่ได้ ลองอีกครั้ง

journal.window.entities.copy.voice.heading = ตัวอย่างเสียง

journal.window.entities.copy.voice.loading = กำลังโหลดตัวอย่างเสียง…

journal.window.entities.copy.voice.more = ดูเพิ่มเติม

journal.window.entities.copy.voice.open = เปิดไฟล์ที่บันทึกไว้

journal.window.entities.copy.voice.owner.notice = จัดการเสียงของคุณได้ในหน้าผู้พูด แยกจากตัวอย่างเสียงของคนอื่น

journal.window.entities.copy.voice.owner.open.speakers = เปิดหน้าผู้พูด

journal.window.entities.copy.voice.remove = นำออก

journal.window.entities.copy.voice.remove.cancel = เก็บตัวอย่างไว้

journal.window.entities.copy.voice.remove.confirm = นำตัวอย่างออก

journal.window.entities.copy.voice.remove.last.confirm = นำตัวอย่างสุดท้ายออก

journal.window.entities.copy.voice.remove.title = นำตัวอย่างเสียงนี้ออก?

journal.window.entities.copy.voice.retry = ลองอีกครั้ง

journal.window.entities.curation.browse.bridge.add = เพิ่มเบาะแส

journal.window.entities.curation.browse.bridge.empty = ยังไม่มีชื่อใน { $facet_name }

journal.window.entities.curation.browse.bridge.listed = { $quantity ->
    *[other] ชื่อเหล่านี้ { $count } ชื่อเป็นเบาะแสที่ช่วยจัดช่วงเวลาเข้าใน { $facet_name }
}

journal.window.entities.curation.browse.bridge.review = ตรวจทานเบาะแส

journal.window.entities.curation.browse.bridge.shared = ยังไม่มีการใช้ชื่อจาก { $facet_name } เป็นเบาะแส

journal.window.entities.curation.browse.bridge.why = ดูเหตุผล

journal.window.entities.curation.facets.add.back = เพิ่มกลับ

journal.window.entities.curation.facets.add.back.tip.none = เพิ่ม { $entity_name } กลับเข้า { $facet_name }

journal.window.entities.curation.facets.add.back.tip.notes = { $quantity ->
    *[other] กู้คืนโน้ตที่บันทึกไว้ { $count } รายการจาก { $facet_name }
}

journal.window.entities.curation.facets.add.context = เพิ่มบริบท

journal.window.entities.curation.facets.add.submit = เพิ่ม

journal.window.entities.curation.facets.add.trigger = + เพิ่มเข้า facet

journal.window.entities.curation.facets.clue.pill = เบาะแสของ { $facet_name }

journal.window.entities.curation.facets.clues.link = รายการเบาะแส

journal.window.entities.curation.facets.context.placeholder = โน้ตเกี่ยวกับความสัมพันธ์ของ { $entity_name } กับ facet นี้ (ไม่บังคับ)

journal.window.entities.curation.facets.edit.context = แก้ไขบริบท

journal.window.entities.curation.facets.keep.out = เว้นไว้

journal.window.entities.curation.facets.kept.out.label = เว้นไว้จาก:

journal.window.entities.curation.facets.move = ย้ายไปที่…

journal.window.entities.curation.facets.none.active = ตอนนี้ไม่ได้อยู่ใน facet ใด

journal.window.entities.curation.facets.subtitle = ดูว่า { $entity_name } อยู่ส่วนไหนใน journal ของคุณ หาก facet ใดใช้ { $entity_name } เป็นหนึ่งในเบาะแสหลัก 20 รายการ จะมีเครื่องหมายกำกับด้านล่าง

journal.window.entities.curation.lifecycle.delete.button = ลบ

journal.window.entities.curation.lifecycle.delete.desc = ย้าย { $entity_name } และโน้ตที่บันทึกไว้ไปถังขยะ คุณกู้คืนได้จนกว่าจะถูกลบถาวร หากชื่อนี้ปรากฏในวันหลัง journal ของคุณอาจตรวจพบอีกครั้ง หากต้องการหยุดเรื่องนั้น ให้ใช้การซ่อนแทน

journal.window.entities.curation.lifecycle.delete.hide.instead = ซ่อนแทน

journal.window.entities.curation.lifecycle.delete.title = ลบไปยังถังขยะ

journal.window.entities.curation.lifecycle.heading = ซ่อนหรือลบ

journal.window.entities.curation.lifecycle.hidden.banner = ซ่อน { $entity_name } อยู่ การค้นหา เบาะแส และเอเจนต์ที่เชื่อมต่อจะเข้าถึงโน้ตที่บันทึกไว้เกี่ยวกับ { $entity_name } และข้อมูลที่พบของชื่อนี้ใน facet ไม่ได้จนกว่าคุณจะเลิกซ่อน { $entity_name }

journal.window.entities.curation.lifecycle.hide.button = ซ่อน

journal.window.entities.curation.lifecycle.hide.desc = นำ { $entity_name } ออกจาก facet และเบาะแสทั้งหมด การค้นหาและเอเจนต์ที่เชื่อมต่อจะเข้าถึงโน้ตที่บันทึกไว้เกี่ยวกับ { $entity_name } และข้อมูลที่พบของชื่อนี้ใน facet ไม่ได้ และ journal ของคุณจะไม่นำชื่อนี้กลับมาหรือแสดงใน facet เหล่านั้น คุณเลิกซ่อน { $entity_name } ได้ทุกเมื่อจากรายการที่ซ่อน

journal.window.entities.curation.lifecycle.hide.title = ซ่อนจาก journal ของคุณ

journal.window.entities.curation.lifecycle.unhide.button = เลิกซ่อน

journal.window.entities.curation.notes.add.facet.label = ใน

journal.window.entities.curation.notes.add.placeholder = เขียนโน้ตเกี่ยวกับ { $entity_name } ให้ journal ของคุณจดจำ

journal.window.entities.curation.notes.add.submit = บันทึกโน้ต

journal.window.entities.curation.notes.add.trigger = + เพิ่มโน้ต

journal.window.entities.curation.notes.edit.cancel = ยกเลิก

journal.window.entities.curation.notes.edit.helper = การอัปเดตรายวันจะไม่เขียนทับโน้ตที่คุณแก้ไข และการอ่านข้อมูลวันเก่าอีกครั้งจะไม่นำข้อความเดิมกลับมา

journal.window.entities.curation.notes.edit.save = บันทึก

journal.window.entities.curation.notes.edited.tag = แก้ไขแล้ว

journal.window.entities.curation.notes.error.hide = ซ่อนโน้ตไม่ได้ ลองอีกครั้ง

journal.window.entities.curation.notes.error.move = ย้ายโน้ตไม่ได้ ลองอีกครั้ง

journal.window.entities.curation.notes.error.restore = กู้คืนโน้ตไม่ได้ ลองอีกครั้ง

journal.window.entities.curation.notes.error.save = บันทึกโน้ตไม่ได้ ลองอีกครั้ง

journal.window.entities.curation.notes.filter.all = ทั้งหมด ({ $count })

journal.window.entities.curation.notes.hidden.restore = กู้คืน

journal.window.entities.curation.notes.hidden.summary = { $quantity ->
    *[other] โน้ตที่ซ่อน { $count } รายการ
}

journal.window.entities.curation.notes.hide.toast = ซ่อนโน้ตจากรายการโน้ต การค้นหา และเบาะแสแล้ว

journal.window.entities.curation.notes.hide.undo = เลิกทำ

journal.window.entities.curation.notes.menu.edit = แก้ไข

journal.window.entities.curation.notes.menu.hide = ซ่อนโน้ต

journal.window.entities.curation.notes.menu.label = การดำเนินการกับโน้ต

journal.window.entities.curation.notes.menu.move = ย้ายไปที่…

journal.window.entities.curation.notes.move.effect = ย้ายโน้ตนี้ไปที่ { $to_facet } หาก { $entity_name } ยังไม่อยู่ใน { $to_facet } จะเพิ่มชื่อนี้เข้าไปด้วย

journal.window.entities.curation.notes.move.heading = ย้ายโน้ตนี้ไปที่

journal.window.entities.delete.all.items.gone = { $removed_quantity ->
    *[other] ไม่มีในรายการนี้แล้ว
}

journal.window.entities.delete.couldn.t.erase.that = ลบเอนทิตีนั้นถาวรไม่ได้

journal.window.entities.delete.couldn.t.recover.that = กู้คืนเอนทิตีนั้นไม่ได้

journal.window.entities.delete.detail.action.help = { $action_start }ลบ{ $action_end } { $description_start }จะย้ายเอนทิตีนี้ไปถังขยะ คุณกู้คืนได้จนกว่าจะถูกลบถาวร{ $description_end }

journal.window.entities.delete.erased.from.your.journal = { $total_quantity ->
    *[other] ลบเอนทิตี { $total } รายการจาก journal ของคุณถาวรแล้ว
}

journal.window.entities.delete.erased.of = { $processed_quantity ->
    *[other] ลบถาวรแล้ว { $processed } จาก { $total_quantity ->
        *[other] { $total }
    } รายการ
}

journal.window.entities.delete.facet.many.its.place.and.notes.in = { $facets_quantity ->
    *[other] ตำแหน่งและโน้ตใน facet { $facets } รายการ
}

journal.window.entities.delete.gone.more.many.more.are.no.longer.listed = { $gone_quantity ->
    *[other] ไม่มีอีก { $gone } รายการในรายการนี้แล้ว
}

journal.window.entities.delete.items.find.after.failed.erase = { $remaining_quantity ->
    *[other] ค้นหารายการด้านล่างหรือในถังขยะ
}

journal.window.entities.delete.many.delete.entities = { $total_quantity ->
    *[other] ลบเอนทิตี { $total } รายการ?
}

journal.window.entities.delete.many.erase.entities.now = { $total_quantity ->
    *[other] ลบเอนทิตี { $total } รายการถาวรตอนนี้?
}

journal.window.entities.delete.marked.many.couldn.t.be.moved.and = { $remaining_quantity ->
    *[other] ย้าย { $remaining } รายการไม่ได้ มีเครื่องหมายกำกับด้านล่าง
}

journal.window.entities.delete.more.and.more = { $more_quantity ->
    *[other] และอีก { $more } รายการ
}

journal.window.entities.delete.moved.of.to.the = { $processed_quantity ->
    *[other] ย้ายไปถังขยะแล้ว { $processed } จาก { $total_quantity ->
        *[other] { $total }
    } รายการ
}

journal.window.entities.delete.moved.to.the.trash = { $total_quantity ->
    *[other] ย้ายเอนทิตี { $total } รายการไปถังขยะแล้ว
}

journal.window.entities.delete.none.still.many.are.still.in.your.journal = { $remaining_quantity ->
    *[other] อีก { $remaining } รายการยังอยู่ใน journal ของคุณ มีเครื่องหมายกำกับด้านล่าง
}

journal.window.entities.delete.noun.erased.from.your.journal = ลบเอนทิตีออกจาก journal ของคุณถาวรแล้ว

journal.window.entities.delete.other.items.gone = { $other_quantity ->
    *[other] รายการที่เหลือไม่อยู่ในรายการนี้แล้ว
}

journal.window.entities.delete.partial.items.not.erased = { $remaining_quantity ->
    *[other] รายการที่เหลือยังไม่ถูกลบถาวร ค้นหาด้านล่างหรือในถังขยะ
}

journal.window.entities.delete.partial.items.not.recovered = { $remaining_quantity ->
    *[other] รายการที่เหลือยังอยู่ในถังขยะ คุณลองอีกครั้งจากที่นั่นได้
}

journal.window.entities.delete.pick.label.select.name = เลือก { $entity_name }

journal.window.entities.delete.recovered.count = { $total_quantity ->
    *[other] กู้คืนเอนทิตี { $total } รายการแล้ว
}

journal.window.entities.delete.recovered.of = { $processed_quantity ->
    *[other] กู้คืนแล้ว { $processed } จาก { $total_quantity ->
        *[other] { $total }
    } รายการ
}

journal.window.entities.delete.recovered.one = กู้คืนเอนทิตีแล้ว

journal.window.entities.delete.selected.selected = { $selected_quantity ->
    *[other] เลือกแล้ว { $selected } รายการ
}

journal.window.entities.delete.still.many.couldn.t.be.moved.and = { $remaining_quantity ->
    *[other] ย้าย { $remaining } รายการไม่ได้ จึงยังอยู่ใน journal ของคุณ มีเครื่องหมายกำกับด้านล่าง
}

journal.window.entities.detail.aliases.other.names = ชื่ออื่น: { $aliases }

journal.window.entities.detail.facets.count = { $facets_quantity ->
    *[other] facet { $facets } รายการ
}

journal.window.entities.detail.hero.clue.title = ชื่อนี้ช่วยคัดแยกช่วงเวลาเข้าใน { $facet }

journal.window.entities.detail.id.description = ชื่อนี้ดูเหมือน ID

journal.window.entities.detail.last.mentioned.date = กล่าวถึงล่าสุด: { $day }

journal.window.entities.detail.last.mentioned.full.day = กล่าวถึงล่าสุด: { $day }

journal.window.entities.detail.last.message.date = ส่งข้อความถึงกันล่าสุด: { $day }

journal.window.entities.detail.last.spoke.or.met.date = พูดคุยหรือพบกันล่าสุด: { $day }

journal.window.entities.detected.hidden.heading = ซ่อนอยู่ใน { $facet_name }

journal.window.entities.detected.hidden.in.facet = { $hidden_quantity ->
    *[other] ซ่อน { $hidden } ชื่อใน { $facet_name }
}

journal.window.entities.detected.hidden.last.detected = ตรวจพบล่าสุด { $day }

journal.window.entities.detected.hidden.reappeared = { $entity_name } ยังคงตรงกับ { $matched_name } ซึ่งเป็นเอนทิตีที่ซ่อนอยู่

journal.window.entities.detected.hidden.reappeared.open = เปิด { $matched_name }

journal.window.entities.detected.hide.action = ซ่อน { $entity_name } ใน { $facet_name }

journal.window.entities.detected.hide.done = ซ่อน { $entity_name } ใน { $facet_name } แล้ว

journal.window.entities.detected.hide.failed = ซ่อน { $entity_name } ไม่ได้ ไม่มีการเปลี่ยนแปลง

journal.window.entities.detected.page.range = { $total_quantity ->
    *[other] แสดงเอนทิตีที่ตรวจพบลำดับ { $first }–{ $last } จาก { $total } รายการ
}

journal.window.entities.detected.unhide.failed = เลิกซ่อน { $entity_name } ไม่ได้ ไม่มีการเปลี่ยนแปลง

journal.window.entities.edit.type.leave.person.warning = เมื่อเปลี่ยนจากชนิดบุคคล รายการนี้จะปิดการจับคู่ผู้พูดและการจับคู่ใบหน้าเพื่อใช้เป็นรูปโปรไฟล์แบบอัตโนมัติ ตัวอย่างที่บันทึกไว้ยังอยู่ใน journal ของคุณหากเปลี่ยนกลับ

journal.window.entities.entity.delete.copy.again.if.your.journal.finds.it.again = หาก journal ของคุณพบชื่อนี้อีกในภายหลัง ระบบจะเพิ่มเป็นเอนทิตีใหม่

journal.window.entities.entity.delete.copy.again.many.any.of.them.your.journal.finds = รายการใดที่ journal ของคุณพบอีกในภายหลัง ระบบจะเพิ่มเป็นเอนทิตีใหม่

journal.window.entities.entity.delete.copy.back.back = ย้อนกลับ

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.it.right = ตอนนี้มีอีกงานกำลังเปลี่ยนรายการนี้ ลองอีกครั้งในอีก 1 นาที

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right = ตอนนี้มีการเปลี่ยนแปลงรายการนี้จากที่อื่น จึงไม่ได้ย้าย ลองอีกครั้งในอีกสักครู่

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right.variant2 = ตอนนี้มีการเปลี่ยนแปลงรายการนี้จากที่อื่น จึงไม่ได้ลบถาวร ลองอีกครั้งในอีกสักครู่

journal.window.entities.entity.delete.copy.button.delete = ลบ

journal.window.entities.entity.delete.copy.cancel.cancel = ยกเลิก

journal.window.entities.entity.delete.copy.delete.delete = ลบ

journal.window.entities.entity.delete.copy.details.its.details.and.version.history = รายละเอียดและประวัติเวอร์ชัน

journal.window.entities.entity.delete.copy.done.done = เสร็จสิ้น

journal.window.entities.entity.delete.copy.erase.now.erase.now = ลบถาวรตอนนี้

journal.window.entities.entity.delete.copy.facet.one.its.place.and.notes.in.facet = ตำแหน่งและโน้ตใน facet 1 รายการ

journal.window.entities.entity.delete.copy.facet.unknown.its.place.and.notes.in.each = ตำแหน่งและโน้ตในแต่ละ facet

journal.window.entities.entity.delete.copy.gone.it.s.no.longer.in.your = รายการนี้ไม่อยู่ใน journal ของคุณแล้ว

journal.window.entities.entity.delete.copy.last.facet.your.journal.needs.at.least.one = journal ของคุณต้องมี facet ที่ไม่ได้ปิดเสียงอย่างน้อย 1 รายการ

journal.window.entities.entity.delete.copy.lead.this.erases.the.entity.s.own = การดำเนินการนี้จะลบข้อมูลของเอนทิตีต่อไปนี้ถาวร:

journal.window.entities.entity.delete.copy.lead.this.moves.the.entity.s.own = การดำเนินการนี้จะย้ายข้อมูลของเอนทิตีต่อไปนี้:

journal.window.entities.entity.delete.copy.move.to.trash.move.to.trash = ย้ายไปถังขยะ

journal.window.entities.entity.delete.copy.open.trash.open.trash = เปิดถังขยะ

journal.window.entities.entity.delete.copy.other.this.wasn.t.erased.try.again = รายการนี้ยังไม่ถูกลบถาวร ลองอีกครั้ง

journal.window.entities.entity.delete.copy.other.this.wasn.t.moved.try.again = รายการนี้ยังไม่ได้ย้าย ลองอีกครั้ง

journal.window.entities.entity.delete.copy.own.many.this.erases.each.one.s.own = การดำเนินการนี้จะลบข้อมูลต่อไปนี้ของแต่ละรายการถาวร: รายละเอียด ประวัติเวอร์ชัน ตำแหน่งและโน้ตในแต่ละ facet และสิ่งที่ journal ของคุณเก็บไว้เกี่ยวกับเสียงของรายการเหล่านั้น หากมี

journal.window.entities.entity.delete.copy.own.many.this.moves.each.one.s.own = การดำเนินการนี้จะย้ายข้อมูลต่อไปนี้ของแต่ละรายการ: รายละเอียด ประวัติเวอร์ชัน ตำแหน่งและโน้ตในแต่ละ facet และสิ่งที่ journal ของคุณเก็บไว้เกี่ยวกับเสียงของรายการเหล่านั้น หากมี

journal.window.entities.entity.delete.copy.principal.this.is.you.so.it.can = รายการนี้คือคุณ จึงลบเอนทิตีของคุณเองไม่ได้

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and = เอนทิตีนี้จะออกจาก journal ของคุณทันทีและกู้คืนไม่ได้

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and.variant2 = เอนทิตีนี้จะออกจาก journal ของคุณทันทีและอยู่ในถังขยะจนกว่าจะถูกลบถาวร คุณกู้คืนเอนทิตีนี้ได้ก่อนถึงเวลานั้น

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and = รายการเหล่านี้จะออกจาก journal ของคุณทันทีและกู้คืนไม่ได้

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and.variant2 = รายการเหล่านี้จะออกจาก journal ของคุณทันทีและอยู่ในถังขยะก่อนถูกลบถาวร คุณกู้คืนแต่ละรายการได้ก่อนถึงตอนนั้น

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its = journal ของคุณอัปเดตรายการเอนทิตีไม่ได้ จึงไม่ได้ย้ายรายการใด

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant2 = journal ของคุณอัปเดตรายการเอนทิตีไม่ได้ จึงไม่ได้ลบรายการใดถาวร

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant3 = journal ของคุณอัปเดตรายการเอนทิตีไม่ได้ จึงไม่ได้ย้ายรายการนี้

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant4 = journal ของคุณอัปเดตรายการเอนทิตีไม่ได้ จึงไม่ได้ลบรายการนี้ถาวร

journal.window.entities.entity.delete.copy.recover.recover = กู้คืน

journal.window.entities.entity.delete.copy.select.all.page.select.all.on.this.page = เลือกทั้งหมดในหน้านี้

journal.window.entities.entity.delete.copy.select.all.select.all = เลือกทั้งหมด

journal.window.entities.entity.delete.copy.select.select = เลือก

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in = ข้อความถอดเสียง สรุป และกิจกรรมในส่วนอื่นของ journal ของคุณจะไม่ถูกลบถาวร และอาจยังกล่าวถึงเอนทิตีเหล่านี้

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in.variant2 = ข้อความถอดเสียง สรุป และกิจกรรมในส่วนอื่นของ journal ของคุณจะยังอยู่ที่เดิม และอาจยังกล่าวถึงเอนทิตีเหล่านี้

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in = ข้อความถอดเสียง สรุป และกิจกรรมในส่วนอื่นของ journal ของคุณจะไม่ถูกลบถาวร และอาจยังกล่าวถึงชื่อนี้

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in.variant2 = ข้อความถอดเสียง สรุป และกิจกรรมในส่วนอื่นของ journal ของคุณจะยังอยู่ที่เดิม และอาจยังกล่าวถึงชื่อนี้

journal.window.entities.entity.delete.copy.voice.unknown.what.your.journal.keeps.about.its = ข้อมูลเสียงที่บันทึกไว้ หากมี

journal.window.entities.entity.delete.copy.voice.what.your.journal.keeps.about.its = ข้อมูลเสียงที่บันทึกไว้

journal.window.entities.faces.chosen.alt = รูปโปรไฟล์ของ { $entity_name }

journal.window.entities.faces.confirmed.lede = คุณเลือกรูปโปรไฟล์นี้ให้ { $entity_name }

journal.window.entities.faces.dismissed.lede = คุณเลือกไม่ใช้รูปโปรไฟล์ให้ { $entity_name } หากพบใบหน้าอื่นที่อาจเป็น { $entity_name } ใบหน้านั้นอาจปรากฏที่นี่

journal.window.entities.faces.done.chosen = บันทึกรูปโปรไฟล์ให้ { $entity_name } แล้ว

journal.window.entities.faces.done.dismissed = ไม่มีรูปโปรไฟล์ให้ { $entity_name }

journal.window.entities.faces.done.rejected = ตกลง รูปนั้นไม่ใช่ { $entity_name }

journal.window.entities.faces.face.alt = ใบหน้าจากการประชุมเมื่อ { $day } ที่อาจเป็น { $entity_name }

journal.window.entities.faces.facet.hint = เลือกรูปโปรไฟล์ให้ { $entity_name }

journal.window.entities.faces.from.day = จากการประชุมเมื่อ { $day }

journal.window.entities.faces.from.photo.day = จากรูปภาพเมื่อ { $day }

journal.window.entities.faces.meeting.alt.photos = รูปโปรไฟล์จากการประชุมเมื่อ { $day } ที่อาจเป็น { $entity_name }

journal.window.entities.faces.not.them = ไม่ใช่ { $entity_name }

journal.window.entities.faces.photo.alt = รูปโปรไฟล์จากรูปภาพเมื่อ { $day } ที่อาจเป็น { $entity_name }

journal.window.entities.faces.possible.lede = ใบหน้าเหล่านี้จากการประชุมของคุณอาจเป็น { $entity_name } จะยังไม่ใช้รูปใดจนกว่าคุณจะเลือก

journal.window.entities.faces.possible.lede.photos = รูปโปรไฟล์เหล่านี้จากการประชุมหรือรูปภาพของคุณอาจเป็น { $entity_name } จะยังไม่ใช้รูปใดจนกว่าคุณจะเลือก

journal.window.entities.faces.possible.title = เลือกรูปโปรไฟล์ให้ { $entity_name }

journal.window.entities.faces.suggested.title = นี่ใช่ { $entity_name } ไหม?

journal.window.entities.faces.unconfirmed.alt = ใบหน้าจากการประชุมที่อาจเป็น { $entity_name } ยังไม่ได้ยืนยัน

journal.window.entities.faces.unconfirmed.alt.photos = รูปโปรไฟล์จากการประชุมหรือรูปภาพที่อาจเป็น { $entity_name } ยังไม่ได้ยืนยัน

journal.window.entities.facet.detach.confirm = เว้น { $entity_name } ไว้จาก { $facet_name } หรือไม่? ไม่มีอะไรออกจาก journal ของคุณ และเพิ่ม { $entity_name } กลับได้ทุกเมื่อ

journal.window.entities.facet.detach.confirm.many =
    { $total_quantity ->
            *[other] เว้นเอนทิตี { $total } รายการไว้จาก { $facet_name } หรือไม่? ไม่มีอะไรออกจาก journal ของคุณ และเพิ่มกลับได้ทุกเมื่อ
        }

journal.window.entities.facet.detach.done = เว้นไว้จาก { $facet_name } แล้ว { $entity_name } ยังอยู่ใน journal ของคุณ

journal.window.entities.facet.detach.set.done = { $total_quantity ->
        *[other] เว้นเอนทิตี { $total } รายการไว้จาก { $facet_name } แล้ว ไม่มีอะไรออกจาก journal ของคุณ
    }

journal.window.entities.facet.detach.set.none = เว้นรายการใดไว้จาก { $facet_name } ไม่ได้

journal.window.entities.facet.detach.set.part = { $total_quantity ->
        *[other] เว้นเอนทิตีไว้จาก { $facet_name } แล้ว { $done } จาก { $total } รายการ
    }

journal.window.entities.facet.detach.set.still = { $remaining_quantity ->
        *[other] { $remaining } รายการไม่เปลี่ยนแปลงและยังเลือกอยู่ คุณลองอีกครั้งได้
    }

journal.window.entities.facet.empty.heading = ยังไม่มีรายการใน { $facet_name }

journal.window.entities.facet.membership.list = ใน { $leading_facets } และ { $final_facet }

journal.window.entities.facet.membership.single = ใน { $facet_name }

journal.window.entities.field.label.alternative.names.akas = ชื่ออื่น (AKAs)

journal.window.entities.field.label.description = คำอธิบาย

journal.window.entities.field.label.name = ชื่อ

journal.window.entities.field.label.type = ประเภท

journal.window.entities.field.placeholder.alias1.alias2.alias3 = ชื่ออื่น 1, ชื่ออื่น 2, ชื่ออื่น 3

journal.window.entities.field.placeholder.e.g.lead.engineer.on.the = เช่น หัวหน้าวิศวกรของโครงการ ผู้ติดต่อหลักฝ่ายขาย…

journal.window.entities.field.placeholder.enter.description = ป้อนคำอธิบาย…

journal.window.entities.field.placeholder.search.entities = ค้นหาเอนทิตี…

journal.window.entities.field.placeholder.type.a.name.to.find.it = พิมพ์ชื่อเพื่อค้นหา

journal.window.entities.folder.all = ทั้งหมด

journal.window.entities.folder.companies = องค์กร

journal.window.entities.folder.duplicates = รายการที่อาจซ้ำกัน

journal.window.entities.folder.hidden = ซ่อนอยู่

journal.window.entities.folder.other = อื่น ๆ

journal.window.entities.folder.people = ผู้คน

journal.window.entities.folder.projects = โครงการ

journal.window.entities.folder.places = สถานที่

journal.window.entities.places.folder.note = สถานที่ที่ปรากฏใน journal ของคุณ ไม่ว่าตอนนั้นคุณจะอยู่ที่นั่นหรือไม่

journal.window.entities.connections.came.up.word = ในรายการเดียวกัน

journal.window.entities.connections.came.up.you = ในรายการเดียวกับคุณ

journal.window.entities.connections.came.up.disclosure = { $names_quantity ->
   *[other] { $names } ชื่อที่ปรากฏในรายการเดียวกัน
}

journal.window.entities.folder.tools = เครื่องมือ

journal.window.entities.heading.couldn.t.load.entities = โหลดเอนทิตีไม่ได้

journal.window.entities.heading.that.search.couldn.t.be.run = ค้นหาด้วยคำนี้ไม่ได้

journal.window.entities.heading.this.entity.couldn.t.be.loaded = โหลดเอนทิตีนี้ไม่ได้

journal.window.entities.hide.already.absent.count = { $existing_quantity ->
    *[other] มี { $existing } รายการที่ซ่อนอยู่หรือหายไปแล้ว
}

journal.window.entities.hide.detail.action.help = { $action_start }ซ่อน{ $action_end } { $description_start }จะย้ายเอนทิตีนี้ไปยังรายการที่ซ่อน ซึ่งคุณเลิกซ่อนได้ การค้นหาจะไม่แสดงโน้ตที่บันทึกไว้และข้อมูลที่พบของชื่อนี้ใน facet เอเจนต์ที่เชื่อมต่อก็เข้าถึงไม่ได้{ $description_end }

journal.window.entities.hide.done.count = { $hidden_quantity ->
    *[other] ซ่อนเอนทิตี { $hidden } รายการแล้ว
}

journal.window.entities.hide.partial = { $remaining_quantity ->
    *[other] ซ่อนแล้ว { $hidden_quantity ->
        *[other] { $hidden }
    } จาก { $total_quantity ->
        *[other] { $total }
    } รายการ รายการที่เหลือไม่ได้ถูกซ่อน
}

journal.window.entities.hide.paused.records = { $records_quantity ->
    *[other] พักการซ่อนไว้ เพราะอ่านรายการข้อมูลใน journal ของคุณไม่ได้ { $records } รายการ ({ $paths })
}

journal.window.entities.hide.progress = { $done_quantity ->
    *[other] กำลังซ่อน… { $done } จาก { $total_quantity ->
        *[other] { $total }
    } รายการ
}

journal.window.entities.hide.record.error = ซ่อนรายการไม่ได้ เพราะอ่านรายการข้อมูลใน journal ของคุณไม่ได้ ({ $record_detail })

journal.window.entities.hide.selection.count = { $selected_quantity ->
    *[other] ซ่อน { $selected } รายการ
}

journal.window.entities.hide.selection.progress = { $done_quantity ->
    *[other] กำลังซ่อน… { $done } จาก { $total_quantity ->
        *[other] { $total }
    } รายการ
}

journal.window.entities.hide.undo.done = { $restored_quantity ->
    *[other] นำเอนทิตีกลับมาแล้ว { $restored } รายการ
}

journal.window.entities.hide.undo.partial = { $failed_quantity ->
    *[other] นำกลับมาแล้ว { $restored_quantity ->
        *[other] { $restored }
    } จาก { $total_quantity ->
        *[other] { $total }
    } รายการ นำกลับมาไม่ได้ { $failed } รายการ ซึ่งยังอยู่ในรายการที่ซ่อน
}

journal.window.entities.hide.undo.progress = { $restored_quantity ->
    *[other] กำลังนำกลับมา… { $restored } จาก { $total_quantity ->
        *[other] { $total }
    } รายการ
}

journal.window.entities.hide.undo.records.missing.one.entity = { $records_quantity ->
        *[other] facet บางรายการอาจไม่กลับมา เพราะอ่านรายการข้อมูลใน journal ของคุณไม่ได้ { $records } รายการ ({ $paths })
    }

journal.window.entities.hide.undo.records.missing.several.entities = { $records_quantity ->
    *[other] บางรายการอาจกลับมาโดยมี facet ไม่ครบ เพราะอ่านรายการข้อมูลใน journal ของคุณไม่ได้ { $records } รายการ ({ $paths })
}

journal.window.entities.hide.undo.stopped = { $restored_quantity ->
    *[other] หยุดเลิกทำหลังนำกลับมาแล้ว { $restored } จาก { $total_quantity ->
        *[other] { $total }
    } รายการ ที่เหลือยังอยู่ในรายการที่ซ่อน
}

journal.window.entities.link.label.back.to.entities = ← กลับไปที่เอนทิตี

journal.window.entities.link.label.edit = แก้ไข

journal.window.entities.link.label.in.all.facets = ในทุก facet →

journal.window.entities.list.heading.facet = เอนทิตีใน { $facet_name }

journal.window.entities.list.last.mentioned.short.day = กล่าวถึงล่าสุด { $day }

journal.window.entities.list.page.range = { $first }–{ $last } จาก { $total }

journal.window.entities.list.results.count = { $matched_quantity ->
    *[other] ตรงกัน { $matched } จาก { $total_quantity ->
        *[other] เอนทิตี { $total } รายการ
    }
}

journal.window.entities.list.select.all.count = { $total_quantity ->
    *[other] เลือกทั้งหมด { $total } รายการ
}

journal.window.entities.list.selected.count = { $selected_quantity ->
    *[other] เลือกแล้ว { $selected } จาก { $total_quantity ->
        *[other] { $total }
    } รายการ
}

journal.window.entities.list.sort.name = ตามชื่อ

journal.window.entities.list.sort.recent = ล่าสุด

journal.window.entities.list.sort.type = ตามชนิด

journal.window.entities.merge.confirm.none = รวม

journal.window.entities.merge.confirm.selection = { $selected_quantity ->
    *[other] รวม { $selected } รายการ
}

journal.window.entities.merge.evidence.meeting.photos = รูปภาพจากการประชุมบ่งชี้ว่าทั้งสองอาจเป็นคนเดียวกัน

journal.window.entities.merge.evidence.name.variant = ทั้งสองชื่อคล้ายกัน

journal.window.entities.merge.evidence.same.email = ทั้งคู่มีที่อยู่อีเมลเดียวกัน

journal.window.entities.merge.evidence.shared.alias = ทั้งคู่เป็นที่รู้จักในชื่อเดียวกัน

journal.window.entities.merge.keep.done = { $total_quantity ->
    *[other] คงไว้แยกกันแล้ว { $total } คู่
}

journal.window.entities.merge.keep.none = คงไว้แยกกัน

journal.window.entities.merge.keep.partial = { $failed_quantity ->
    *[other] คงไว้แยกกันแล้ว { $processed_quantity ->
        *[other] { $processed }
    } จาก { $total_quantity ->
        *[other] { $total } คู่
    } ยังมี { $failed } คู่ในรายการ
}

journal.window.entities.merge.keep.selection = { $selected_quantity ->
    *[other] คงไว้แยกกัน { $selected } คู่
}

journal.window.entities.merge.merge.done = { $total_quantity ->
    *[other] รวมแล้ว { $total } คู่
}

journal.window.entities.merge.merge.partial = { $failed_quantity ->
    *[other] รวมแล้ว { $processed_quantity ->
        *[other] { $processed }
    } จาก { $total_quantity ->
        *[other] { $total } คู่
    } รวมไม่ได้ { $failed } คู่
}

journal.window.entities.merge.pair.confirm.aria = { $pairs_quantity ->
    *[other] รวม { $pairs } คู่?
}

journal.window.entities.merge.pair.confirm.heading = { $pairs_quantity ->
    *[other] รวม { $pairs } คู่?
}

journal.window.entities.merge.preview.direction = รวม { $source_name } เข้าใน { $target_name }

journal.window.entities.merge.preview.direction.keep.aka = รวม { $source_name } เข้าใน { $target_name } · เก็บ "{ $source_name }" เป็นชื่ออื่น

journal.window.entities.merge.preview.failed = โหลดตัวอย่างการรวมไม่ได้ ไม่มีการเปลี่ยนแปลงใด ๆ

journal.window.entities.merge.progress = { $done_quantity ->
    *[other] กำลังรวม… { $done } จาก { $total_quantity ->
        *[other] { $total }
    } คู่
}

journal.window.entities.merge.progress.initial = { $total_quantity ->
    *[other] กำลังรวม… 0 จาก { $total } คู่
}

journal.window.entities.merge.unmerged.pair.count = { $pairs_quantity ->
    *[other] อีก { $pairs } คู่จะหายจากรายการโดยไม่ได้รวม เพราะแต่ละคู่มีเอนทิตีที่ถูกรวมเข้าในรายการอื่นด้านบน
}

journal.window.entities.message.it.may.already.be.back.in = รายการนี้อาจกลับมาอยู่ใน journal ของคุณแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.entities.message.it.may.already.be.erased.reload = รายการนี้อาจถูกลบถาวรแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.entities.message.it.may.already.be.in.the = รายการนี้อาจอยู่ในถังขยะแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.entities.message.it.s.back.in.your.journal = รายการนี้กลับมาอยู่ใน journal ของคุณแล้ว

journal.window.entities.message.it.s.in.the.trash.you = รายการนี้อยู่ในถังขยะ คุณลองอีกครั้งจากถังขยะได้

journal.window.entities.message.it.s.still.in.the.trash = รายการนี้ยังอยู่ในถังขยะ คุณลองอีกครั้งจากถังขยะได้

journal.window.entities.message.it.s.still.in.your.journal = รายการนี้ยังอยู่ใน journal ของคุณ

journal.window.entities.message.they.may.already.be.back.in = รายการเหล่านี้อาจกลับมาอยู่ใน journal ของคุณแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.entities.message.they.may.already.be.erased.reload = รายการเหล่านี้อาจถูกลบถาวรแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.entities.message.they.may.already.be.in.the = รายการเหล่านี้อาจอยู่ในถังขยะแล้ว โหลดใหม่เพื่อตรวจสอบ

journal.window.entities.message.they.re.back.in.your.journal = รายการเหล่านี้กลับมาอยู่ใน journal ของคุณแล้ว

journal.window.entities.message.they.re.still.in.the.trash = รายการเหล่านี้ยังอยู่ในถังขยะ คุณลองอีกครั้งจากถังขยะได้

journal.window.entities.notes.count = { $notes_quantity ->
    *[other] โน้ต { $notes } รายการ
}

journal.window.entities.notes.none = ไม่มีโน้ต

journal.window.entities.observation.coverage = { $observations_quantity ->
   *[other] โน้ต { $observations } รายการในช่วง { $days_quantity ->
       *[other] { $days } วัน
    }
    }

journal.window.entities.observation.disclosure = { $visible_quantity ->
   *[other] แสดงโน้ตล่าสุด { $visible } รายการจากทั้งหมด { $total_quantity ->
       *[other] { $total } รายการ
    }
    }

journal.window.entities.observation.grid.count = { $quantity ->
   *[other] โน้ต { $count } รายการ
    }

journal.window.entities.observation.latest.day = วันล่าสุด: { $day }

journal.window.entities.observation.none.with.entity = ยังไม่มีโน้ตเกี่ยวกับ { $entity_name } ที่นี่

journal.window.entities.observation.range = { $start_day } – { $end_day }

journal.window.entities.observation.show.all = { $observations_quantity ->
   *[other] แสดงโน้ตทั้งหมด { $observations } รายการ
    }

journal.window.entities.response.type.choices = เลือก { $choices } หรือ { $last }

journal.window.entities.response.alias.conflict = ชื่อแทน "{ $alias }" ขัดกับเอนทิตี "{ $conflicting_name }"

journal.window.entities.response.alias.conflict.rename = ชื่อแทน "{ $alias }" ขัดกับเอนทิตี "{ $conflicting_name }"

journal.window.entities.response.ambiguity.dismiss.status = ปิดการจับคู่ที่ยังไม่ชัดเจนซึ่งมีสถานะ { $ambiguity_status } ไม่ได้

journal.window.entities.response.ambiguity.file.corrupt = ไฟล์การจับคู่ที่ยังไม่ชัดเจน { $file_path } มีแถวที่เสียหาย

journal.window.entities.response.candidate.facet.already.exists = มี facet "{ $facet }" อยู่แล้ว

journal.window.entities.response.candidate.facet.candidate.accept.failed = ยอมรับรายการที่อาจตรงกันไม่สำเร็จ

journal.window.entities.response.candidate.facet.candidate.dismiss.failed = ปิดรายการที่อาจตรงกันไม่สำเร็จ

journal.window.entities.response.candidate.facet.candidate.read.failed = อ่านรายการที่อาจตรงกันไม่สำเร็จ

journal.window.entities.response.candidate.facet.facet.creation.failed = สร้าง facet ไม่สำเร็จ

journal.window.entities.response.candidate.facet.facet.lookup.failed = ค้นค่า facet ไม่สำเร็จ

journal.window.entities.response.candidate.facet.slug.invalid = ชื่อ facet "{ $facet }" ใช้ไม่ได้: ต้องใช้ตัวพิมพ์เล็กและขึ้นต้นด้วยตัวอักษร ใช้ได้เฉพาะตัวอักษร ตัวเลข ขีดกลาง หรือขีดล่าง

journal.window.entities.response.candidate.not.found = ไม่พบรายการที่อาจตรงกัน

journal.window.entities.response.candidate.record.missing = ไม่มีรายการข้อมูลที่ใช้งานอยู่ตรงกับรายการที่เสนอให้รวม

journal.window.entities.response.candidate.status.accept = ยอมรับรายการที่อาจตรงกันไม่ได้เมื่อมีสถานะ{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.dismiss = ปิดรายการที่อาจตรงกันไม่ได้เมื่อมีสถานะ{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.preview = ดูตัวอย่างรายการที่อาจตรงกันไม่ได้เมื่อมีสถานะ{ $slot1 }{ $status }

journal.window.entities.response.delete.refusal.ambiguities.unreadable = อ่านรายการการจับคู่ที่ยังไม่ชัดเจนของ journal ของคุณไม่ได้

journal.window.entities.response.delete.refusal.bad.request = อ่านคำขอลบรายการนั้นไม่ได้

journal.window.entities.response.delete.refusal.busy = journal ของคุณกำลังทำงานอื่น ลองอีกครั้งในอีกสักครู่

journal.window.entities.response.delete.refusal.failed = journal ของคุณย้ายรายการนี้ไปถังขยะไม่ได้

journal.window.entities.response.delete.refusal.gone = เอนทิตีนั้นไม่อยู่ใน journal ของคุณ

journal.window.entities.response.delete.refusal.link.unreadable = อ่านการเชื่อมโยงกับ facet ไม่ได้

journal.window.entities.response.delete.refusal.principal = ลบตัวคุณเองไม่ได้

journal.window.entities.response.delete.refusal.record.damaged = อัปเดตรายการเอนทิตีที่ลบของ journal ของคุณไม่ได้

journal.window.entities.response.detail.access.denied = ไม่ได้รับอนุญาตให้เข้าถึง

journal.window.entities.response.detail.after.id.and.offset.cannot.be.used.together = ใช้ { $slot1 } พร้อมกับ offset ไม่ได้

journal.window.entities.response.detail.after.id.must.be.a.non.negative.integer = { $slot1 } ต้องเป็นจำนวนเต็มที่ไม่ติดลบ

journal.window.entities.response.detail.aka.is.required = ต้องระบุ aka

journal.window.entities.response.detail.ambiguity.dismiss.failed = ปิดการจับคู่ที่ยังไม่ชัดเจนไม่สำเร็จ

journal.window.entities.response.detail.ambiguity.id.is.required = ต้องระบุ { $slot1 }

journal.window.entities.response.detail.ambiguity.not.found = ไม่พบการจับคู่ที่ยังไม่ชัดเจน

journal.window.entities.response.detail.ambiguity.read.failed = อ่านการจับคู่ที่ยังไม่ชัดเจนไม่สำเร็จ

journal.window.entities.response.detail.ambiguity.resolve.failed = แก้ไขการจับคู่ที่ยังไม่ชัดเจนไม่สำเร็จ

journal.window.entities.response.detail.batch.block.failed = บล็อกทั้งชุดไม่สำเร็จ

journal.window.entities.response.detail.batch.unblock.failed = เลิกบล็อกทั้งชุดไม่สำเร็จ

journal.window.entities.response.detail.body.is.not.valid.json = เนื้อหาคำขอมีรูปแบบ { $slot1 } ไม่ถูกต้อง

journal.window.entities.response.detail.body.must.be.a.json.object = เนื้อหาคำขอต้องเป็นออบเจ็กต์ { $slot1 }

journal.window.entities.response.detail.candidate.read.failed = อ่านรายการที่อาจตรงกันไม่สำเร็จ

journal.window.entities.response.detail.content.is.required = ต้องระบุ content

journal.window.entities.response.detail.couldn.t.hide.entity = ซ่อนเอนทิตีไม่ได้

journal.window.entities.response.detail.couldn.t.unhide.entity = เลิกซ่อนเอนทิตีไม่ได้

journal.window.entities.response.detail.day.is.required = ต้องระบุ day

journal.window.entities.response.detail.description.is.required = ต้องระบุ description

journal.window.entities.response.detail.detected.entity.activity.is.unavailable = ข้อมูลกิจกรรมของเอนทิตีที่ตรวจพบใช้งานไม่ได้

journal.window.entities.response.detail.detected.entity.not.found = ไม่พบเอนทิตีที่ตรวจพบ

journal.window.entities.response.detail.detected.entity.save.failed = บันทึกเอนทิตีที่ตรวจพบไม่สำเร็จ

journal.window.entities.response.detail.detected.entity.update.failed = อัปเดตเอนทิตีที่ตรวจพบไม่สำเร็จ

journal.window.entities.response.detail.detected.read.failed = อ่านรายการที่ตรวจพบไม่สำเร็จ

journal.window.entities.response.detail.detections.can.t.be.shown.here.which.names.are = แสดงรายการที่ตรวจพบที่นี่ไม่ได้ เพราะอ่านรายชื่อที่ซ่อนไม่ได้

journal.window.entities.response.detail.entity.alias.update.failed = อัปเดตชื่ออื่นของเอนทิตีไม่สำเร็จ

journal.window.entities.response.detail.entity.already.exists = มีเอนทิตีนี้อยู่แล้ว

journal.window.entities.response.detail.entity.already.exists.in.destination.facet.use.merge.to = มีเอนทิตีนี้ใน facet ปลายทางแล้ว ใช้ { $slot1 } เพื่อรวม

journal.window.entities.response.detail.entity.busy = กำลังดำเนินการกับเอนทิตีนี้อยู่

journal.window.entities.response.detail.entity.create.failed = สร้างเอนทิตีไม่สำเร็จ

journal.window.entities.response.detail.entity.data.directory.not.found.in.source.facet = ไม่พบไดเรกทอรีข้อมูลเอนทิตีใน facet ต้นทาง

journal.window.entities.response.detail.entity.description.update.failed = อัปเดตคำอธิบายเอนทิตีไม่สำเร็จ

journal.window.entities.response.detail.entity.detach.failed = เว้นเอนทิตีนี้ไว้ไม่ได้

journal.window.entities.response.detail.entity.hidden = ซ่อนเอนทิตีอยู่

journal.window.entities.response.detail.entity.id.is.required = ต้องระบุ { $slot1 }

journal.window.entities.response.detail.entity.is.required = ต้องระบุ entity

journal.window.entities.response.detail.entity.move.failed = ย้ายเอนทิตีไม่สำเร็จ

journal.window.entities.response.detail.entity.name.is.invalid = ชื่อเอนทิตีไม่ถูกต้อง

journal.window.entities.response.detail.entity.not.found = ไม่พบเอนทิตี

journal.window.entities.response.detail.entity.not.found.in.facet = ไม่พบเอนทิตีใน facet

journal.window.entities.response.detail.entity.not.found.variant2 = ไม่พบเอนทิตี

journal.window.entities.response.detail.entity.read.failed = อ่านเอนทิตีไม่สำเร็จ

journal.window.entities.response.detail.entity.restore.failed = กู้คืนเอนทิตีไม่สำเร็จ

journal.window.entities.response.detail.entity.search.index.is.busy = ดัชนีการค้นหาเอนทิตีกำลังทำงานอยู่

journal.window.entities.response.detail.entity.search.index.is.stale = ดัชนีการค้นหาเอนทิตีไม่เป็นปัจจุบัน

journal.window.entities.response.detail.entity.search.index.is.unavailable = ดัชนีการค้นหาเอนทิตีใช้งานไม่ได้

journal.window.entities.response.detail.entity.update.failed = อัปเดตเอนทิตีไม่สำเร็จ

journal.window.entities.response.detail.entity.with.this.name.already.exists.in.facet = มีเอนทิตีชื่อนี้ใน facet อยู่แล้ว

journal.window.entities.response.detail.evidence.is.required = ต้องระบุ evidence

journal.window.entities.response.detail.exclude.name.is.required = ต้องระบุ { $slot1 }

journal.window.entities.response.detail.facet.is.required = ต้องระบุ facet

journal.window.entities.response.detail.facet.not.found = ไม่พบ facet

journal.window.entities.response.detail.facet.read.failed = อ่าน facet ไม่สำเร็จ

journal.window.entities.response.detail.from.facet.is.required = ต้องระบุ { $slot1 }

journal.window.entities.response.detail.grid.read.failed = อ่านตารางกริดไม่สำเร็จ

journal.window.entities.response.detail.group.resolve.failed = แก้ไขกลุ่มไม่สำเร็จ

journal.window.entities.response.detail.hidden.must.be.include.exclude.or.only = { $slot1 } ต้องเป็น { $slot2 }, { $slot3 } หรือ { $slot4 }

journal.window.entities.response.detail.history.read.failed = อ่านประวัติไม่สำเร็จ

journal.window.entities.response.detail.history.version.was.not.found = ไม่พบเวอร์ชันในประวัติ

journal.window.entities.response.detail.ids.elements.must.be.strings = สมาชิกของ ids ต้องเป็นสตริง

journal.window.entities.response.detail.ids.is.required = ต้องระบุ ids

journal.window.entities.response.detail.ids.must.be.an.array = ids ต้องเป็นอาร์เรย์

journal.window.entities.response.detail.index.plate.task.failed = งานแผงดัชนีไม่สำเร็จ

journal.window.entities.response.detail.invalid.detected.entity = เอนทิตีที่ตรวจพบไม่ถูกต้อง

journal.window.entities.response.detail.invalid.target.kind = ชนิดเป้าหมายไม่ถูกต้อง

journal.window.entities.response.detail.journal.read.failed = อ่าน journal ไม่สำเร็จ

journal.window.entities.response.detail.limit.bounded.two.hundred = limit ต้องอยู่ระหว่าง 0 ถึง 200

journal.window.entities.response.detail.limit.is.required = ต้องระบุ limit

journal.window.entities.response.detail.limit.must.be.an.integer = limit ต้องเป็นจำนวนเต็ม

journal.window.entities.response.detail.member.ids.is.required = ต้องระบุ { $slot1 }

journal.window.entities.response.detail.member.ids.must.contain.only.strings = { $slot1 } ต้องมีเฉพาะสตริง

journal.window.entities.response.detail.member.ids.must.not.be.empty = { $slot1 } ต้องไม่ว่างเปล่า

journal.window.entities.response.detail.merge.candidate.accept.failed = ยอมรับรายการที่เสนอให้รวมไม่สำเร็จ

journal.window.entities.response.detail.merge.candidate.dismiss.failed = ปิดรายการที่เสนอให้รวมไม่สำเร็จ

journal.window.entities.response.detail.merge.candidate.record.failed = บันทึกรายการที่เสนอให้รวมไม่สำเร็จ

journal.window.entities.response.detail.merge.commit.failed = ดำเนินการรวมไม่สำเร็จ

journal.window.entities.response.detail.merge.preview.failed = แสดงตัวอย่างก่อนรวมไม่สำเร็จ

journal.window.entities.response.detail.missing.name.key = ไม่มี { $slot1 }

journal.window.entities.response.detail.name.is.required = ต้องระบุชื่อ

journal.window.entities.response.detail.no.data.provided = ไม่ได้ส่งข้อมูล

journal.window.entities.response.detail.observation.content.cannot.be.empty = เนื้อหาของข้อมูลที่พบต้องไม่ว่างเปล่า

journal.window.entities.response.detail.observation.entity.lookup.failed = ค้นค่าเอนทิตีของข้อมูลที่พบไม่สำเร็จ

journal.window.entities.response.detail.offset.must.be.a.non.negative.integer = offset ต้องเป็นจำนวนเต็มที่ไม่ติดลบ

journal.window.entities.response.detail.offset.must.not.be.negative = offset ต้องไม่ติดลบ

journal.window.entities.response.detail.old.name.and.new.name.are.required = ต้องระบุ { $slot1 } และ { $slot2 }

journal.window.entities.response.detail.operation.is.required = ต้องระบุ operation

journal.window.entities.response.detail.operation.must.be.a.string = operation ต้องเป็นสตริง

journal.window.entities.response.detail.recorded.entity.choice.is.absent.from.this.facet = ตัวเลือกเอนทิตีที่บันทึกไว้ไม่อยู่ใน facet นี้

journal.window.entities.response.detail.recorded.entity.choice.is.hidden = ตัวเลือกเอนทิตีที่บันทึกไว้ถูกซ่อนอยู่

journal.window.entities.response.detail.request.body.could.not.be.read = อ่านเนื้อหาคำขอไม่ได้

journal.window.entities.response.detail.resolution.task.failed = งานแก้ไขไม่สำเร็จ

journal.window.entities.response.detail.restore.is.not.available = กู้คืนไม่ได้

journal.window.entities.response.detail.review.item.not.found = ไม่พบรายการที่ต้องตรวจทาน

journal.window.entities.response.detail.review.read.failed = อ่านข้อมูลการตรวจทานไม่สำเร็จ

journal.window.entities.response.detail.review.restore.failed = กู้คืนรายการตรวจทานไม่สำเร็จ

journal.window.entities.response.detail.review.sweep.failed = ตรวจทานทั้งชุดไม่สำเร็จ

journal.window.entities.response.detail.revision.is.required = ต้องระบุ revision

journal.window.entities.response.detail.since.must.be.a.yyyymmdd.day = since ต้องเป็นวันที่ในรูปแบบ { $slot1 }

journal.window.entities.response.detail.sort.must.be.activity.or.name = { $slot1 } ต้องเป็น { $slot2 } หรือ { $slot3 }

journal.window.entities.response.detail.source.and.target.resolve.to.the.same.entity = ต้นทางและปลายทางตรงกับเอนทิตีเดียวกัน

journal.window.entities.response.detail.source.is.required = ต้องระบุ source

journal.window.entities.response.detail.source.slug.is.required = ต้องระบุ { $slot1 }

journal.window.entities.response.detail.status.must.be.open.or.resolved = { $slot1 } ต้องเป็น { $slot2 } หรือ { $slot3 }

journal.window.entities.response.detail.suggestions.are.busy.try.again = กำลังจัดการคำแนะนำอยู่ ลองอีกครั้ง

journal.window.entities.response.detail.target.is.required = ต้องระบุ target

journal.window.entities.response.detail.target.slug.is.required = ต้องระบุ { $slot1 }

journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed = เปลี่ยนชื่อไม่ได้ จึงไม่มีการเปลี่ยนแปลง

journal.window.entities.response.detail.the.names.hidden.in.this.facet.can.t.be = อ่านชื่อที่ซ่อนใน facet นี้ไม่ได้ จึงไม่มีการเปลี่ยนแปลง

journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t = ซ่อนเอนทิตีนี้อยู่ จึงเปลี่ยนชื่อไม่ได้จนกว่าจะเลิกซ่อน

journal.window.entities.response.detail.this.entity.is.hidden.unhide.it.in.the.entities = ซ่อนเอนทิตีนี้อยู่ เลิกซ่อนในหน้าเอนทิตีก่อน

journal.window.entities.response.detail.to.facet.is.required = ต้องระบุ { $slot1 }

journal.window.entities.response.detail.type.and.name.are.required = ต้องระบุ type และ name

journal.window.entities.response.detail.type.is.required = ต้องระบุ type

journal.window.entities.response.detail.type.must.be.a.canonical.entity.type.or.other = type ต้องเป็นชนิดเอนทิตีมาตรฐานหรือ other

journal.window.entities.response.detail.version.id.is.required = ต้องระบุ { $slot1 }

journal.window.entities.response.entity.exists = มีเอนทิตี "{ $entity_name }" อยู่แล้ว

journal.window.entities.response.entity.merged.permanent = รวม "{ $merged_id }" เข้าใน "{ $survivor_id }" แล้ว การรวมเลิกทำไม่ได้ จึงเพิ่มชื่อนั้นเป็นเอนทิตีใหม่ไม่ได้ ให้ใช้ "{ $survivor_id }" แทน

journal.window.entities.response.entity.missing = ไม่พบเอนทิตี "{ $entity_id }"

journal.window.entities.response.entity.type.invalid = ชนิดเอนทิตี { $entity_type } ไม่ถูกต้อง

journal.window.entities.response.entity.type.invalid.query = ชนิดเอนทิตีไม่ถูกต้อง: { $entity_type }

journal.window.entities.response.entity.type.invalid.write = ชนิดเอนทิตี "{ $entity_type }" ไม่ถูกต้อง

journal.window.entities.response.facet.entity.missing = "{ $entity_name }" ยังไม่อยู่ใน facet นี้ เพิ่มชื่อนี้ที่นี่ก่อนแล้วจึงเพิ่มโน้ต

journal.window.entities.response.ids.count.invalid = จำนวน ids ไม่ถูกต้อง: { $id_count }

journal.window.entities.response.merge.refusal.both.principal = รวมรายการเหล่านี้ไม่ได้ เพราะทั้งคู่ถูกระบุว่าเป็นคุณ

journal.window.entities.response.merge.refusal.person.place = รวมบุคคลกับสถานที่ไม่ได้

journal.window.entities.response.merge.refusal.person.type = รวมบุคคลเข้าในรายการที่ไม่ใช่บุคคลไม่ได้

journal.window.entities.response.merge.refusal.principal.type = รวมคุณเข้าในรายการที่ไม่ใช่บุคคลไม่ได้

journal.window.entities.response.merge.refusal.same.entity = ต้นทางและปลายทางต้องเป็นคนละเอนทิตี

journal.window.entities.response.merge.refusal.source.hidden = รวมรายการที่ซ่อนอยู่ไม่ได้ เลิกซ่อนก่อน

journal.window.entities.response.merge.refusal.source.missing = ไม่พบเอนทิตีต้นทาง:{ $slot1 }{ $id }

journal.window.entities.response.merge.refusal.target.hidden = รวมเข้าในรายการที่ซ่อนอยู่ไม่ได้ เลิกซ่อนก่อน

journal.window.entities.response.merge.refusal.target.missing = ไม่พบเอนทิตีปลายทาง:{ $slot1 }{ $id }

journal.window.entities.response.merge.repair = ติดต่อผู้ดูแลระบบเพื่อซ่อมแซมการรวมนี้

journal.window.entities.response.operation.already.undone = เลิกทำการดำเนินการ { $operation_id } แล้ว

journal.window.entities.response.operation.id.invalid = รหัสการดำเนินการไม่ถูกต้อง: { $operation_id }

journal.window.entities.response.operation.limit.invalid = ค่า limit ไม่ถูกต้อง: { $limit }

journal.window.entities.response.photo.entity.not.found = ไม่พบบุคคลนั้น

journal.window.entities.response.photo.face.action.changed = รายการนี้เปลี่ยนไปหลังจากโหลดหน้า รีเฟรชหน้าอีกครั้ง

journal.window.entities.response.photo.face.not.found = ไม่มีรูปภาพนั้นให้ดูแล้ว

journal.window.entities.response.photo.faces.busy = กำลังจัดการข้อมูลใบหน้าอยู่ ลองอีกครั้งในอีกสักครู่

journal.window.entities.response.photo.faces.disabled = เปิดคำแนะนำรูปโปรไฟล์ก่อนเปลี่ยนรูปโปรไฟล์

journal.window.entities.response.photo.faces.enabled = ปิดคำแนะนำรูปโปรไฟล์ก่อนลบข้อมูลใบหน้าถาวร

journal.window.entities.response.photo.faces.read.failed = อ่านรูปภาพเหล่านั้นไม่ได้ ลองอีกครั้ง

journal.window.entities.response.photo.request.invalid = อ่านคำขอรูปภาพนั้นไม่ได้

journal.window.entities.response.principal.protected = การดำเนินการนี้ใช้กับเอนทิตีเจ้าของไม่ได้: { $entity_id }

journal.window.entities.response.query.integer.bounded = { $parameter_name } ต้องอยู่ระหว่าง 0 ถึง { $maximum }

journal.window.entities.response.query.integer.required = { $parameter_name } ต้องเป็นจำนวนเต็ม

journal.window.entities.response.refused = คำขอเกี่ยวกับเอนทิตีถูกปฏิเสธ

journal.window.entities.response.summary.limit.bounded = limit ต้องอยู่ระหว่าง 0 ถึง { $maximum }

journal.window.entities.scope.showing.facet = กำลังแสดง { $facet_name }

journal.window.entities.search.finding.names = กำลังค้นหาเอนทิตีที่ตรงกับ "{ $query }"…

journal.window.entities.search.finding.type = กำลังค้นหาเอนทิตีชนิด { $entity_type }…

journal.window.entities.search.finding.type.and.names = กำลังค้นหาเอนทิตีชนิด { $entity_type } ที่ตรงกับ "{ $query }"…

journal.window.entities.search.none.match = ไม่มีเอนทิตีที่ตรงกับ "{ $query }"

journal.window.entities.search.placeholder.entity.count = { $total_quantity ->
    *[other] ค้นหาเอนทิตี { $total } รายการ
}

journal.window.entities.section.heading.detach = เว้นไว้จาก facet นี้

journal.window.entities.section.heading.no.entities.yet = ยังไม่มีเอนทิตี

journal.window.entities.state.edit.loading = กำลังโหลด…

journal.window.entities.state.edit.unavailable = ใช้งานไม่ได้

journal.window.entities.text.couldn.t.hide.them = ซ่อนรายการเหล่านี้ไม่ได้

journal.window.entities.text.hiding.stopped.partway.undo.puts.back = หยุดการซ่อนกลางคัน เลิกทำเพื่อนำรายการที่ซ่อนทั้งหมดกลับมา

journal.window.entities.text.loading = กำลังโหลด…

journal.window.entities.text.loading.entities = กำลังโหลดเอนทิตี…

journal.window.entities.text.undo.stopped.before.putting.any.back = หยุดการเลิกทำก่อนนำรายการกลับมา รายการเหล่านี้ยังอยู่ในรายการที่ซ่อน

journal.window.entities.tidy.duplicate.count = { $pairs_quantity ->
    *[other] รายการที่อาจซ้ำกัน { $pairs } คู่
}

journal.window.entities.tidy.group.load.error = โหลดกลุ่มนี้ไม่ได้

journal.window.entities.tidy.id.count = { $entities_quantity ->
    *[other] มี { $entities } ชื่อที่ดูเหมือน ID
}

journal.window.entities.title.couldn.t.erase.those = ลบรายการเหล่านั้นถาวรไม่ได้

journal.window.entities.title.couldn.t.move.that.to.the = ย้ายรายการนั้นไปถังขยะไม่ได้

journal.window.entities.title.couldn.t.move.those.to.the = ย้ายรายการเหล่านั้นไปถังขยะไม่ได้

journal.window.entities.title.couldn.t.recover.those = กู้คืนรายการเหล่านั้นไม่ได้

journal.window.entities.title.delete.this.entity = ลบเอนทิตีนี้?

journal.window.entities.title.erase.this.entity.now = ลบเอนทิตีนี้ถาวรตอนนี้?

journal.window.entities.title.moved.to.the.trash = ย้ายไปถังขยะแล้ว

journal.window.entities.title.your.journal.didn.t.answer = journal ของคุณไม่ตอบกลับ

journal.window.entities.tooltip.add.to.facet = เพิ่มเข้า facet

journal.window.entities.tooltip.cannot.hide.yourself = ซ่อนตัวคุณเองไม่ได้

journal.window.entities.tooltip.entity.is.hidden.and.detached.from = ซ่อนอยู่ และเว้นไว้จาก facet นี้

journal.window.entities.tooltip.entity.type = ชนิด: { $entity_type }

journal.window.entities.tooltip.facet.name = facet: { $facet_name }

journal.window.entities.tooltip.has.voiceprint = มีลายพิมพ์เสียง

journal.window.entities.tooltip.last.mentioned.full.day = กล่าวถึงล่าสุด: { $day }

journal.window.entities.tooltip.last.mentioned.short.day = กล่าวถึงล่าสุด { $day }

journal.window.entities.tooltip.mention.days = { $mentions_quantity ->
    *[other] ตรวจพบใน { $mentions } วันจาก 30 วันที่ผ่านมา
}

journal.window.entities.tooltip.this.entity.is.hidden = ซ่อนเอนทิตีนี้อยู่

journal.window.entities.tooltip.this.is.you = นี่คือคุณ

journal.window.entities.tooltip.this.is.your.entity.in.this = นี่คือเอนทิตีของคุณใน facet นี้

journal.window.entities.tooltip.unhide.this.entity = เลิกซ่อนเอนทิตีนี้

journal.window.entities.tooltip.view.in.facet = คลิกเพื่อดูใน { $facet_name }

journal.window.entities.trust.history.change = { $previous_identity } → { $updated_identity }

journal.window.entities.trust.history.event = { $event_kind } · { $event_time } · { $entity_name }

journal.window.entities.trust.history.suggested.by = แนะนำโดย { $agent_name }

journal.window.entities.trust.identity.details = { $entity_name } · { $entity_type } · ชื่ออื่น: { $aliases }

journal.window.entities.trust.merge.action.named = รวมเข้าใน "{ $target_name }"

journal.window.entities.trust.merge.cancel = เก็บแยกไว้

journal.window.entities.trust.merge.confirm = รวม { $source_name } เข้าใน { $target_name }? เมื่อรวมแล้วจะเลิกทำไม่ได้

journal.window.entities.trust.merge.confirm.v2 = รวม "{ $source_name }" เข้าใน "{ $target_name }"? เลิกทำไม่ได้ และจะใช้ "{ $target_name }" เป็นชื่อต่อไป โน้ต การเชื่อมโยงกับ facet ตัวอย่างเสียง และรูปภาพจะรวมอยู่ภายใต้ "{ $target_name }" ส่วน "{ $source_name }" จะเก็บไว้เป็นชื่ออื่น

journal.window.entities.trust.merge.preview.also.joins = โน้ต การเชื่อมโยงกับ facet ตัวอย่างเสียง และรูปภาพจะรวมอยู่ภายใต้ "{ $target_name }" ส่วน "{ $source_name }" จะเก็บไว้เป็นชื่ออื่น

journal.window.entities.trust.merge.preview.counts = { $voice_samples_quantity ->
    *[other] เพิ่มตัวอย่างเสียง: { $voice_samples } · ตัวอย่างหลังรวม: { $voice_total_quantity ->
        *[other] { $voice_total }
    } · โน้ตในชื่อที่จะรวม: { $notes_quantity ->
        *[other] { $notes }
    } · เปลี่ยนป้ายกำกับผู้พูด: { $speaker_labels_quantity ->
        *[other] { $speaker_labels }
    } · เปลี่ยนบันทึกกิจกรรม: { $activities_quantity ->
        *[other] { $activities }
    }
}

journal.window.entities.trust.merge.preview.item.activities = { $activities_quantity ->
       *[other] อัปเดตกิจกรรม { $activities } รายการ
    }

journal.window.entities.trust.merge.preview.item.aliases = { $aliases_quantity ->
       *[other] เพิ่มชื่ออื่น { $aliases } ชื่อ
    }

journal.window.entities.trust.merge.preview.item.emails = { $emails_quantity ->
       *[other] เพิ่มอีเมล { $emails } รายการ
    }

journal.window.entities.trust.merge.preview.item.notes = { $notes_quantity ->
       *[other] ย้ายโน้ต { $notes } รายการ
    }

journal.window.entities.trust.merge.preview.item.speakers = { $speaker_labels_quantity ->
       *[other] อัปเดตป้ายกำกับผู้พูด { $speaker_labels } รายการ
    }

journal.window.entities.trust.merge.preview.item.voice = { $voice_samples_quantity ->
       *[other] เพิ่มตัวอย่างเสียง { $voice_samples } รายการ (หลังรวมมี { $voice_total } รายการ)
    }

journal.window.entities.trust.merge.preview.no.counts = ไม่มีโน้ต ตัวอย่างเสียง ป้ายกำกับผู้พูด หรือกิจกรรมที่ต้องอัปเดต

journal.window.entities.trust.merge.preview.photo.conflict = ทั้งคู่มีรูปโปรไฟล์ที่เลือกไว้แล้ว จึงเก็บรูปของ "{ $target_name }" ไว้

journal.window.entities.trust.merge.preview.summary = { $aliases_quantity ->
    *[other] ชื่ออื่นที่เพิ่ม: { $aliases } · อีเมลที่เพิ่ม: { $emails_quantity ->
        *[other] { $emails }
    }
}

journal.window.entities.trust.merge.swap.direction = ใช้ "{ $source_name }" เป็นชื่อแทน

journal.window.entities.unhide.done = เลิกซ่อน { $entity_name } แล้ว

journal.window.entities.visible.text.attach.to = เชื่อมโยงกับ

journal.window.entities.visible.text.attach.to.facet = เชื่อมโยงกับ facet

journal.window.entities.visible.text.attaching = กำลังเชื่อมโยง…

journal.window.entities.visible.text.cancel = ยกเลิก

journal.window.entities.visible.text.clear.selection = ล้างการเลือก

journal.window.entities.visible.text.comma.separated.list.of.alternative.names = ชื่ออื่นสำหรับการถอดเสียง คั่นแต่ละชื่อด้วยจุลภาค

journal.window.entities.visible.text.connections = ความเชื่อมโยง

journal.window.entities.visible.text.couldn.t.load.that.page.of = โหลดเอนทิตีหน้านั้นไม่ได้

journal.window.entities.visible.text.description = คำอธิบาย

journal.window.entities.visible.text.detach = เว้นไว้

journal.window.entities.visible.text.detached = เว้นไว้แล้ว

journal.window.entities.visible.text.detected.entities = เอนทิตีที่ตรวจพบ

journal.window.entities.visible.text.dots.are.the.facets.a.name = จุดแสดง facet ที่มีชื่อนี้

journal.window.entities.visible.text.each.pair.below.becomes.one.entity = แต่ละคู่ด้านล่างจะกลายเป็นเอนทิตีเดียว เมื่อรวมแล้วจะเลิกทำไม่ได้

journal.window.entities.visible.text.edit.entity = แก้ไขเอนทิตี

journal.window.entities.visible.text.entities = เอนทิตี

journal.window.entities.visible.text.facets = facet

journal.window.entities.visible.text.failed.to.save.changes = บันทึกการเปลี่ยนแปลงไม่สำเร็จ

journal.window.entities.visible.text.found.by.ai.in.the.last = AI พบในช่วง 30 วันที่ผ่านมา ติดดาวเพื่อเพิ่มลงใน journal ของคุณ

journal.window.entities.visible.text.has.voiceprint = มีลายพิมพ์เสียง

journal.window.entities.visible.text.hidden = ซ่อนอยู่

journal.window.entities.visible.text.hide = ซ่อน

journal.window.entities.visible.text.hiding = กำลังซ่อน…

journal.window.entities.visible.text.how.does.this.entity.relate.to = (เอนทิตีนี้เกี่ยวข้องกับ facet นี้อย่างไร?)

journal.window.entities.visible.text.loading = กำลังโหลด…

journal.window.entities.visible.text.loading.entities = กำลังโหลดเอนทิตี…

journal.window.entities.visible.text.loading.this.entity = กำลังโหลดเอนทิตีนี้…

journal.window.entities.visible.text.more.about.hidden = ดูข้อมูลเพิ่มเติมเกี่ยวกับรายการที่ซ่อน

journal.window.entities.visible.text.name.is.required = ต้องระบุชื่อ

journal.window.entities.visible.text.names.shaped.like.codes.file.names = ชื่อที่คล้ายรหัส ชื่อไฟล์ หรือหมายเลขคำขอ ไม่มีชื่อใดมีโน้ต

journal.window.entities.visible.text.no.description.click.to.add = ไม่มีคำอธิบาย คลิกเพื่อเพิ่ม…

journal.window.entities.visible.text.no.entities.match.your.search = ไม่มีเอนทิตีที่ตรงกับการค้นหาของคุณ

journal.window.entities.visible.text.no.entity.matches.that.name = ไม่มีเอนทิตีที่ตรงกับชื่อนั้น

journal.window.entities.visible.text.not.attached = ไม่ได้เชื่อมโยง

journal.window.entities.visible.text.not.attached.to.any.facets.yet = ยังไม่ได้เชื่อมโยงกับ facet ใด

journal.window.entities.visible.text.not.now = ไว้ทีหลัง

journal.window.entities.visible.text.nothing.here = ไม่มีรายการที่นี่

journal.window.entities.visible.text.only.in.facets.you.muted = อยู่เฉพาะใน facet ที่คุณปิดเสียง

journal.window.entities.visible.text.pairs.that.might.be.the.same = คู่ที่อาจเป็นบุคคลหรือสิ่งเดียวกัน เมื่อรวมแล้วจะเลิกทำไม่ได้

journal.window.entities.visible.text.people.places.and.things.you.re = ผู้คน สถานที่ และสิ่งที่คุณดูแล

journal.window.entities.visible.text.review.the.group = ตรวจทานกลุ่ม

journal.window.entities.visible.text.save = บันทึก

journal.window.entities.visible.text.save.changes = บันทึกการเปลี่ยนแปลง

journal.window.entities.visible.text.saved = บันทึกแล้ว!

journal.window.entities.visible.text.saving = กำลังบันทึก…

journal.window.entities.visible.text.select.a.facet.to.add.entities = เลือก facet เพื่อเพิ่มเอนทิตีลงใน journal ของคุณ

journal.window.entities.visible.text.still.working = ยังคงทำงานอยู่…

journal.window.entities.visible.text.they.move.to.hidden.where.you = ระบบจะย้ายไปยังรายการที่ซ่อน ซึ่งคุณเลิกซ่อนได้ เอเจนต์ที่เชื่อมต่อเข้าถึงรายการเหล่านี้ไม่ได้ กลุ่มนี้จะไม่มีเอนทิตีของคุณเอง

journal.window.entities.visible.text.try.again = ลองอีกครั้ง

journal.window.entities.visible.text.undo = เลิกทำ

journal.window.entities.visible.text.unhide = เลิกซ่อน

journal.window.entities.visible.text.unhiding = กำลังเลิกซ่อน…

journal.window.entities.visible.text.unticked.ones.stay.as.they.are = รายการที่ไม่ได้เลือกจะคงเดิม

journal.window.entities.visible.text.worth.a.look = น่าดู

journal.window.entities.visible.text.you = คุณ

journal.window.entities.voice.heading.count = { $samples_quantity ->
    *[other] ตัวอย่างเสียง ({ $samples })
}

journal.window.entities.voice.invalid.key = คีย์ตัวอย่างเสียงไม่ถูกต้อง

journal.window.entities.voice.remove.body = นำตัวอย่างนี้ออกจากเสียงที่บันทึกไว้ของ { $name } อย่างถาวร ป้ายกำกับผู้พูดเดิมจะคงอยู่ ไฟล์ที่บันทึกต่อจากนี้จะไม่ใช้ตัวอย่างนี้จับคู่กับ { $name }

journal.window.entities.voice.remove.body.unnamed = นำตัวอย่างนี้ออกจากเสียงที่บันทึกไว้ของบุคคลนี้อย่างถาวร ป้ายกำกับผู้พูดเดิมจะคงอยู่ ไฟล์ที่บันทึกต่อจากนี้จะไม่ใช้ตัวอย่างนี้จับคู่กับบุคคลนี้

journal.window.entities.voice.remove.last.body = นำตัวอย่างเสียงสุดท้ายของ { $name } ออกอย่างถาวร การจับคู่เสียงอัตโนมัติของ { $name } จะหยุดจนกว่าคุณจะระบุชื่อให้เสียงนี้อีกครั้ง ป้ายกำกับผู้พูดเดิมจะคงอยู่

journal.window.entities.voice.remove.last.body.unnamed = นำตัวอย่างเสียงสุดท้ายของบุคคลนี้ออกอย่างถาวร การจับคู่เสียงอัตโนมัติของบุคคลนี้จะหยุดจนกว่าคุณจะระบุชื่อให้เสียงนี้อีกครั้ง ป้ายกำกับผู้พูดเดิมจะคงอยู่

journal.window.entities.voice.remove.last.title = นำตัวอย่างเสียงสุดท้ายของ { $name } ออก?

journal.window.entities.voice.remove.last.title.unnamed = นำตัวอย่างเสียงสุดท้ายของบุคคลนี้ออก?

journal.window.entities.window.explanation.couldn.t.keep.it.separate.it = คงรายการนี้ไว้แยกกันไม่ได้ ยังอยู่ในรายการ

journal.window.entities.window.explanation.couldn.t.keep.them.separate.they = คงรายการเหล่านี้ไว้แยกกันไม่ได้ ยังอยู่ในรายการ

journal.window.entities.window.explanation.couldn.t.merge.it.it.s = รวมรายการนี้ไม่ได้ ยังอยู่ในรายการ

journal.window.entities.window.explanation.couldn.t.merge.them.they.re = รวมรายการเหล่านี้ไม่ได้ ยังอยู่ในรายการ

journal.window.entities.window.explanation.couldn.t.search.for.a.merge = ค้นหาเป้าหมายที่จะรวมไม่ได้

journal.window.entities.window.explanation.failed.to.load.observations = โหลดโน้ตเหล่านี้ไม่ได้

journal.window.entities.window.explanation.look.like.an.id = ดูเหมือน ID

journal.window.entities.window.explanation.this.entity.couldn.t.be.loaded = โหลดเอนทิตีนี้ไม่ได้ จึงแก้ไขไม่ได้

journal.window.entities.window.state.text.couldn.t.attach.entity = เชื่อมโยงเอนทิตีไม่ได้

journal.window.entities.window.state.text.couldn.t.detach.entity = เว้นเอนทิตีนี้ไว้ไม่ได้

journal.window.entities.window.state.text.couldn.t.hide.entity = ซ่อนเอนทิตีไม่ได้

journal.window.entities.window.state.text.couldn.t.re.attach.entity = เพิ่มเอนทิตีนี้กลับไม่ได้

journal.window.entities.window.state.text.couldn.t.save.description = บันทึกคำอธิบายไม่ได้

journal.window.entities.window.state.text.couldn.t.unhide.entity = เลิกซ่อนเอนทิตีไม่ได้

journal.window.entities.window.state.text.failed.to.attach = เชื่อมโยงไม่สำเร็จ

journal.window.entities.window.state.text.failed.to.attach.variant2 = เชื่อมโยงไม่สำเร็จ

journal.window.entities.window.state.text.failed.to.detach = ยกเลิกการเชื่อมโยงไม่สำเร็จ

journal.window.entities.window.state.text.failed.to.re.attach = เชื่อมโยงอีกครั้งไม่สำเร็จ

journal.window.entities.window.state.text.failed.to.save = บันทึกไม่สำเร็จ

journal.window.entities.window.state.text.finding.entities = กำลังค้นหาเอนทิตี…

journal.window.entities.window.state.text.loading.this.entity = กำลังโหลดเอนทิตีนี้…

journal.window.entities.window.state.text.next.page = หน้าถัดไป

journal.window.entities.window.state.text.not.set = ยังไม่ได้ตั้งค่า

journal.window.entities.window.state.text.previous.page = หน้าก่อนหน้า

journal.window.entities.window.state.text.suggested.match = รายการที่แนะนำว่าตรงกัน

journal.window.entities.window.state.text.try.again = ลองอีกครั้ง

journal.window.facets.activities.calendar.scheduled.title = ในปฏิทินของคุณตอนนั้น: { $meeting_title }

journal.window.facets.activities.calendar.standalone.title = ในปฏิทินของคุณ: { $meeting_title }

journal.window.facets.activities.calendar.standalone.untitled = ในปฏิทินของคุณ

journal.window.facets.activities.copy.action.correct = ข้อมูลนี้ไม่ถูกต้อง

journal.window.facets.activities.copy.action.edit = แก้ไข

journal.window.facets.activities.copy.action.hide = ซ่อน

journal.window.facets.activities.copy.action.separate = แยก

journal.window.facets.activities.copy.action.separate.yes = แยกรายการนี้

journal.window.facets.activities.copy.action.unhide = เลิกซ่อน

journal.window.facets.activities.copy.back = ย้อนกลับ

journal.window.facets.activities.copy.cancel = ยกเลิก

journal.window.facets.activities.copy.correct.title = ข้อมูลนี้ไม่ถูกต้อง

journal.window.facets.activities.copy.correct.what = สิ่งที่เกิดขึ้นจริง

journal.window.facets.activities.copy.correct.who = ใครพูด

journal.window.facets.activities.copy.corrected.by.you = คุณแก้ไขให้ถูกต้องแล้ว

journal.window.facets.activities.copy.cue.edited = คุณแก้ไขแล้ว

journal.window.facets.activities.copy.empty.facet.show.all = แสดง facet ทั้งหมด

journal.window.facets.activities.copy.empty.today.heading = วันนี้ยังไม่มีรายการ

journal.window.facets.activities.copy.evidence.open = เปิดในความทรงจำ ›

journal.window.facets.activities.copy.heading.accounts = แหล่งที่บันทึกไว้

journal.window.facets.activities.copy.heading.description = คำอธิบาย

journal.window.facets.activities.copy.heading.history = ประวัติ

journal.window.facets.activities.copy.heading.summary = สรุป

journal.window.facets.activities.copy.hidden.outline = ซ่อนอยู่

journal.window.facets.activities.copy.history.remove = เลิกทำการแก้ไข

journal.window.facets.activities.copy.history.removed = นำออกแล้ว

journal.window.facets.activities.copy.history.you.hid = คุณซ่อนไว้

journal.window.facets.activities.copy.history.you.unhid = คุณเลิกซ่อนแล้ว

journal.window.facets.activities.copy.home.today.link = กิจกรรมทั้งหมดของวันนี้ →

journal.window.facets.activities.copy.label.description = คำอธิบาย

journal.window.facets.activities.copy.label.title = ชื่อเรื่อง

journal.window.facets.activities.copy.lines.loading = กำลังค้นหาประโยคที่พูด…

journal.window.facets.activities.copy.lines.only = เฉพาะประโยคเหล่านี้

journal.window.facets.activities.copy.lines.others = ประโยคอื่นที่พูด

journal.window.facets.activities.copy.load.error = โหลดกิจกรรมไม่ได้

journal.window.facets.activities.copy.loading = กำลังโหลดกิจกรรม…

journal.window.facets.activities.copy.now = ตอนนี้

journal.window.facets.activities.copy.people.loading = กำลังโหลดผู้คนใน journal ของคุณ…

journal.window.facets.activities.copy.person.search = ค้นหาบุคคล

journal.window.facets.activities.copy.reason.other = ซ่อนอยู่

journal.window.facets.activities.copy.reason.owner = คุณซ่อนรายการนี้

journal.window.facets.activities.copy.save = บันทึก

journal.window.facets.activities.copy.scope.all.option = ทุก facet

journal.window.facets.activities.copy.sheet.close = ปิด

journal.window.facets.activities.copy.show.hidden = แสดงรายการที่ซ่อน

journal.window.facets.activities.copy.speaker.me = ฉัน

journal.window.facets.activities.copy.speaker.person = บุคคลหนึ่ง

journal.window.facets.activities.copy.state.removed = นำออกแล้ว

journal.window.facets.activities.copy.state.removed.by.you = คุณนำออกแล้ว

journal.window.facets.activities.copy.stop.showing.hidden = หยุดแสดงรายการที่ซ่อน

journal.window.facets.activities.copy.unhide = เลิกซ่อน

journal.window.facets.activities.copy.untimed.heading = ไม่มีเวลา

journal.window.facets.activities.copy.updating = กำลังอัปเดต…

journal.window.facets.activities.edit.scope.helper = สิ่งที่คุณเขียนที่นี่จะคงตามที่คุณเขียน การบันทึกจะอัปเดตสรุปของวันนั้น "เรื่องที่คุณเล่าไว้" จะนำไปใช้กับกิจกรรมที่ทับซ้อนกันใน facet อื่นด้วย และจะอัปเดตสรุปของกิจกรรมเหล่านั้นให้ตรงกัน

journal.window.facets.activities.edit.scope.helper.body = สิ่งที่คุณเขียนที่นี่จะคงตามที่คุณเขียน

journal.window.facets.activities.empty.facet.day = วันนั้นไม่มีรายการใน { $facet_name }

journal.window.facets.activities.evidence.duration.minutes = { $quantity ->
    *[other] { $count } นาที
}

journal.window.facets.activities.evidence.segments.mixed = { $quantity ->
    *[other] { $count } ช่วงจากหลายแหล่งข้อมูล, { $time_range }
}

journal.window.facets.activities.evidence.segments.named = { $quantity ->
    *[other] { $count } ช่วงจาก { $stream_name }, { $time_range }
}

journal.window.facets.activities.evidence.segments.unknown = { $quantity ->
    *[other] { $count } ช่วงจากแหล่งข้อมูลที่ไม่ทราบ, { $time_range }
}

journal.window.facets.activities.evidence.show.all.count = { $quantity ->
    *[other] แสดงทั้งหมด { $count } ช่วง
}

journal.window.facets.activities.experiences.open = เปิดประสบการณ์

journal.window.facets.activities.experiences.part.of = เป็นส่วนหนึ่งของ: { $experience_title }

journal.window.facets.activities.experiences.start = เริ่มประสบการณ์จากกิจกรรมนี้

journal.window.facets.activities.hidden.footer.count = { $quantity ->
    *[other] ซ่อนไว้ { $count } รายการในวันนั้น
}

journal.window.facets.activities.hidden.showing.count = { $quantity ->
    *[other] กำลังแสดงรายการที่ซ่อน { $count } รายการ
}

journal.window.facets.activities.hide.group.confirm.action = ซ่อนทั้ง { $count } รายการ

journal.window.facets.activities.hide.group.confirm.body.multiday = { $others_quantity ->
    *[other] รายการนี้เชื่อมโยงกับอีก { $others } รายการในช่วง { $days } วัน เมื่อซ่อนรายการนี้ ทั้ง { $total } รายการจะไม่ปรากฏในมุมมอง การค้นหา และคำขอใหม่ของเอเจนต์ ข้อมูลการออกกำลังกายของคุณจะคงเดิม คุณเปิด "แสดงรายการที่ซ่อน" ได้ทุกเมื่อ
}

journal.window.facets.activities.hide.group.confirm.body.sameday = { $others_quantity ->
    *[other] รายการนี้เชื่อมโยงกับอีก { $others } รายการ เมื่อซ่อนรายการนี้ ทั้ง { $total } รายการจะไม่ปรากฏในมุมมอง การค้นหา และคำขอใหม่ของเอเจนต์ ข้อมูลการออกกำลังกายของคุณจะคงเดิม คุณเปิด "แสดงรายการที่ซ่อน" ได้ทุกเมื่อ
}

journal.window.facets.activities.hide.group.confirm.cancel = แสดงไว้

journal.window.facets.activities.hide.group.confirm.title = ซ่อนบันทึกการออกกำลังกายทั้ง { $count } รายการ?

journal.window.facets.activities.history.changed.fields = { $field_group ->
    *[title] คุณเปลี่ยนชื่อเรื่อง
     [description] คุณเปลี่ยนคำอธิบาย
     [details] คุณเปลี่ยนเรื่องที่คุณเล่าไว้
     [title-description] คุณเปลี่ยนชื่อเรื่องและคำอธิบาย
     [title-details] คุณเปลี่ยนชื่อเรื่องและเรื่องที่คุณเล่าไว้
     [description-details] คุณเปลี่ยนคำอธิบายและเรื่องที่คุณเล่าไว้
     [title-description-details] คุณเปลี่ยนชื่อเรื่อง คำอธิบาย และเรื่องที่คุณเล่าไว้
}

journal.window.facets.activities.history.changed.unclassified = คุณเปลี่ยน{ $slot1 }

journal.window.facets.activities.history.corrected.lines = { $quantity ->
    *[other] คุณแก้ข้อมูลผู้พูด { $count } บรรทัด
}

journal.window.facets.activities.history.found.stream = พบในช่วงจาก { $stream_name }

journal.window.facets.activities.history.remove.description = นำออก: { $recorded_change }

journal.window.facets.activities.history.suggested.agent = แนะนำโดย { $agent }

journal.window.facets.activities.history.undo.receipt = เลิกทำการแก้ไขแล้ว กำลังอัปเดตสรุปรายวันของวันนั้น

journal.window.facets.activities.history.undo.receipt.body = เลิกทำการแก้ไขแล้ว

journal.window.facets.activities.history.undo.subline = คืนค่ากิจกรรมที่ทับซ้อนกันด้วย

journal.window.facets.activities.line.correction.help = คำตอบนี้จะระบุผู้พูดเฉพาะในบรรทัดที่คุณเลือก โดยไม่เปลี่ยนข้อมูลเสียง หากต้องการสอนให้ journal ของคุณรู้จักเสียงหรือจัดการเสียงที่รู้จักแล้ว ให้ไปที่ { $speakers_start }ผู้พูด{ $speakers_end }

journal.window.facets.activities.line.drawer.count = { $quantity ->
    *[other] { $count } บรรทัด
}

journal.window.facets.activities.line.play.time = เล่นบรรทัดที่เวลา { $time }

journal.window.facets.activities.line.question.selected = { $quantity ->
    *[other] ใครพูดใน { $count } บรรทัดที่คุณเลือก?
}

journal.window.facets.activities.months.short.apr = เม.ย.

journal.window.facets.activities.months.short.aug = ส.ค.

journal.window.facets.activities.months.short.dec = ธ.ค.

journal.window.facets.activities.months.short.feb = ก.พ.

journal.window.facets.activities.months.short.jan = ม.ค.

journal.window.facets.activities.months.short.jul = ก.ค.

journal.window.facets.activities.months.short.jun = มิ.ย.

journal.window.facets.activities.months.short.mar = มี.ค.

journal.window.facets.activities.months.short.may = พ.ค.

journal.window.facets.activities.months.short.nov = พ.ย.

journal.window.facets.activities.months.short.oct = ต.ค.

journal.window.facets.activities.months.short.sep = ก.ย.

journal.window.facets.activities.people.recorded.more = { $quantity ->
    *[other] กับ { $first_person }, { $second_person } และอีก { $others } คน
}

journal.window.facets.activities.people.recorded.one = กับ { $person }

journal.window.facets.activities.people.recorded.two = กับ { $first_person } และ { $second_person }

journal.window.facets.activities.response.detail.disallowed.fields = แพตช์มีฟิลด์ที่แก้ไม่ได้: { $field_list }

journal.window.facets.activities.response.detail.previous.answer.unreadable = อ่านคำตอบที่การแก้ไขนี้แทนที่ไม่ได้: { $read_error }

journal.window.facets.activities.response.detail.segment.outside.activity = { $segment_path } ไม่ใช่ช่วงของกิจกรรมนี้

journal.window.facets.activities.response.error.detail.activities.couldn.t.be.updated.right = อัปเดตกิจกรรมตอนนี้ไม่ได้ เพราะกิจกรรมกำลังถูกใช้งาน ลองอีกครั้งในอีกสักครู่

journal.window.facets.activities.response.error.detail.day.must.not.be.after.today = day ต้องไม่อยู่หลังวันนี้

journal.window.facets.activities.response.error.detail.day.not.found = ไม่พบวันที่

journal.window.facets.activities.response.error.detail.each.line.names.its.stream.segment = แต่ละบรรทัดต้องระบุ stream, segment, source และ sentence_id

journal.window.facets.activities.response.error.detail.facet.must.not.be.empty = facet ต้องไม่ว่างเปล่า

journal.window.facets.activities.response.error.detail.invalid.month.format.expected.yyyymm = รูปแบบเดือนไม่ถูกต้อง ต้องใช้ { $slot1 }

journal.window.facets.activities.response.error.detail.lines.must.be.a.list.of = lines ต้องเป็นรายการบรรทัด

journal.window.facets.activities.response.error.detail.only.a.record.in.a.group = แยกได้เฉพาะรายการที่อยู่ในกลุ่มตั้งแต่ 2 รายการขึ้นไป

journal.window.facets.activities.response.error.detail.patch.must.be.a.non.empty = patch ต้องเป็นออบเจ็กต์ที่ไม่ว่างเปล่า

journal.window.facets.activities.response.error.detail.patch.must.not.be.empty = patch ต้องไม่ว่างเปล่า

journal.window.facets.activities.response.error.detail.playback.must.be.true.or.false = playback ต้องเป็น true หรือ false

journal.window.facets.activities.response.error.detail.position.timestamp.and.actor.name.the = position, timestamp และ actor ระบุการแก้ไขที่จะนำออก

journal.window.facets.activities.response.error.detail.removing.an.edit.needs.the.owner = เจ้าของเท่านั้นที่นำการแก้ไขออกได้

journal.window.facets.activities.response.error.detail.saying.who.said.a.line.needs = เจ้าของเท่านั้นที่ระบุได้ว่าใครพูดข้อความนี้

journal.window.facets.activities.response.error.detail.separating.a.group.needs.the.owner = เจ้าของเท่านั้นที่แยกกลุ่มได้

journal.window.facets.activities.response.error.detail.source.must.be.user = source ต้องเป็น { $slot1 }

journal.window.facets.activities.response.error.detail.speaker.is.kind.owner.kind.person = speaker ต้องเป็น { $slot1 }, { $slot2 } หรือ { $slot3 }

journal.window.facets.activities.response.error.detail.title.must.not.be.empty = title ต้องไม่ว่างเปล่า

journal.window.facets.activities.response.error.message.activities.couldn.t.be.updated.right = อัปเดตกิจกรรมตอนนี้ไม่ได้ เพราะกิจกรรมกำลังถูกใช้งาน ลองอีกครั้งในอีกสักครู่

journal.window.facets.activities.response.error.message.only.you.can.remove.a.correction = คุณเท่านั้นที่นำการแก้ไขออกได้

journal.window.facets.activities.response.error.message.only.you.can.say.who.said = คุณเท่านั้นที่ระบุได้ว่าใครพูดในบรรทัดเหล่านี้

journal.window.facets.activities.response.error.message.only.you.can.separate.a.group = คุณเท่านั้นที่แยกกลุ่มได้

journal.window.facets.activities.response.error.message.that.activity.couldn.t.be.created = สร้างกิจกรรมนั้นไม่ได้ เพราะมีอยู่แล้ว

journal.window.facets.activities.response.error.message.that.activity.isn.t.in.the = กิจกรรมนั้นไม่อยู่ใน facet

journal.window.facets.activities.response.error.message.that.activity.setting.couldn.t.be = ใช้การตั้งค่ากิจกรรมนั้นไม่ได้

journal.window.facets.activities.response.error.message.that.day.couldn.t.be.used = ใช้วันนั้นไม่ได้

journal.window.facets.activities.response.error.message.that.edit.couldn.t.be.removed = นำการแก้ไขนั้นออกไม่ได้

journal.window.facets.activities.response.error.message.that.month.couldn.t.be.used = ใช้เดือนนั้นไม่ได้

journal.window.facets.activities.response.error.message.that.request.didn.t.finish = ดำเนินการตามคำขอนั้นไม่เสร็จ

journal.window.facets.activities.response.error.message.this.isn.t.grouped.with.anything = รายการนี้ไม่ได้อยู่ในกลุ่มกับรายการอื่น

journal.window.facets.activities.response.error.message.this.record.is.being.moved.you = กำลังย้ายรายการนี้ คุณแก้ไขได้เมื่อย้ายเสร็จ

journal.window.facets.activities.response.error.message.who.said.those.lines.couldn.t = บันทึกไม่ได้ว่าใครพูดในบรรทัดเหล่านั้น

journal.window.facets.activities.scope.selected.facet = กำลังแสดง { $facet_name }

journal.window.facets.activities.timeline.item.hidden = { $time_range }, { $facet_name }, ซ่อนอยู่: { $activity_title }

journal.window.facets.activities.timeline.item.hidden.source = { $time_range }, { $facet_name }, { $stream_name }, ซ่อนอยู่: { $activity_title }

journal.window.facets.activities.timeline.item.visible = { $time_range }, { $facet_name }: { $activity_title }

journal.window.facets.activities.timeline.item.visible.source = { $time_range }, { $facet_name }, { $stream_name }: { $activity_title }

journal.window.facets.activities.tip.body = กิจกรรมคือช่วงเวลาที่แยกจากกันจากไฟล์ที่บันทึกไว้ หน้าจอ โน้ต และรูปภาพของคุณ แต่ละกิจกรรมอยู่ใน facet เดียว เมื่อกิจกรรมหนึ่งรายการขึ้นไปเป็นส่วนหนึ่งของเรื่องราวที่ใหญ่กว่า journal ของคุณจะจัดกลุ่มไว้ในประสบการณ์ด้วย

journal.window.facets.activities.tip.dismiss = เข้าใจแล้ว

journal.window.facets.activities.tip.heading = กิจกรรมคืออะไร

journal.window.facets.activities.tip.schematic.activity = หนึ่งกิจกรรม

journal.window.facets.activities.tip.schematic.activity.sub = ช่วงเวลาเฉพาะใน facet เดียว

journal.window.facets.activities.tip.schematic.experience = ประสบการณ์

journal.window.facets.activities.tip.schematic.experience.sub = จัดกลุ่มไว้ที่นี่เมื่อมีความสำคัญ

journal.window.facets.activities.tip.schematic.segments = ช่วง

journal.window.facets.activities.tip.schematic.segments.sub = ไฟล์ที่บันทึกไว้ หน้าจอ รูปภาพ

journal.window.facets.activities.window.explanation.a.line.shows.the.wrong.person = บรรทัดหนึ่งแสดงผู้พูดผิดคน

journal.window.facets.activities.window.explanation.activities.appear.here.a.little.while = กิจกรรมจะปรากฏที่นี่หลังจบไม่นาน และยังขยายได้เมื่อมีข้อมูลเพิ่ม

journal.window.facets.activities.window.explanation.added.with.the.solstone.command = เพิ่มด้วยคำสั่ง solstone

journal.window.facets.activities.window.explanation.as.the.day.goes.on.activities = ระหว่างวัน กิจกรรมจากสิ่งที่คุณแชร์จะปรากฏที่นี่

journal.window.facets.activities.window.explanation.can.t.be.read.right.now = ตอนนี้อ่านไม่ได้

journal.window.facets.activities.window.explanation.changed.with.the.solstone.command = เปลี่ยนด้วยคำสั่ง solstone

journal.window.facets.activities.window.explanation.couldn.t.load.the.people.in = โหลดผู้คนใน journal ของคุณไม่ได้

journal.window.facets.activities.window.explanation.couldn.t.remove.that.try.again = นำรายการนั้นออกไม่ได้ ลองอีกครั้งในอีกสักครู่

journal.window.facets.activities.window.explanation.couldn.t.save.that.try.again = บันทึกรายการนั้นไม่ได้ ลองอีกครั้งในอีกสักครู่

journal.window.facets.activities.window.explanation.couldn.t.save.your.changes.are = บันทึกไม่ได้ สิ่งที่คุณแก้ไขยังอยู่ที่นี่ คุณจึงลองอีกครั้งได้

journal.window.facets.activities.window.explanation.found.in.segments.from.an.unknown = พบในช่วงจากแหล่งข้อมูลที่ไม่ทราบ

journal.window.facets.activities.window.explanation.found.in.segments.from.more.than = พบในช่วงจากหลายแหล่งข้อมูล

journal.window.facets.activities.window.explanation.grew.as.more.of.it.came = ขยายขึ้นเมื่อมีข้อมูลเพิ่ม

journal.window.facets.activities.window.explanation.hidden.it.s.still.in.your = ซ่อนจากมุมมอง การค้นหา และคำขอใหม่จากเอเจนต์แล้ว แต่ยังอยู่ใน journal ของคุณ

journal.window.facets.activities.window.explanation.hidden.with.the.solstone.command = ซ่อนด้วยคำสั่ง solstone

journal.window.facets.activities.window.explanation.it.won.t.join.this.group = รายการนี้จะไม่กลับเข้ากลุ่มนี้อีก ไม่มีข้อมูลถูกลบ

journal.window.facets.activities.window.explanation.lines.your.journal.credits.to.you = บรรทัดที่ journal ของคุณระบุว่าคุณเป็นผู้พูด

journal.window.facets.activities.window.explanation.more.than.one.source = มีหลายแหล่งข้อมูล

journal.window.facets.activities.window.explanation.no.activities.on.this.day = ไม่มีกิจกรรมในวันนั้น

journal.window.facets.activities.window.explanation.no.longer.in.your.journal = ไม่อยู่ใน journal ของคุณแล้ว

journal.window.facets.activities.window.explanation.no.one.in.your.journal.matches = ไม่มีใครใน journal ของคุณตรงกับรายการนั้น

journal.window.facets.activities.window.explanation.on.your.calendar.then = ในปฏิทินของคุณตอนนั้น

journal.window.facets.activities.window.explanation.other.facets.have.activities.on.this = facet อื่นมีกิจกรรมในวันนั้น

journal.window.facets.activities.window.explanation.part.of.it.removed = นำบางส่วนออกแล้ว

journal.window.facets.activities.window.explanation.pick.an.activity.to.see.what = เลือกกิจกรรมเพื่อดูว่ามาจากข้อมูลใด

journal.window.facets.activities.window.explanation.say.it.the.way.you.d = เล่าเหมือนเล่าให้เพื่อนฟังว่าใครทำอะไร ตัดสินใจเรื่องอะไร และยังมีเรื่องใดค้างอยู่

journal.window.facets.activities.window.explanation.seen.as.cancelled.or.declined = พบว่าถูกยกเลิกหรือปฏิเสธ

journal.window.facets.activities.window.explanation.some.of.those.lines.aren.t = บางบรรทัดไม่ได้เป็นส่วนหนึ่งของกิจกรรมนี้

journal.window.facets.activities.window.explanation.someone.i.don.t.know = คนที่ฉันไม่รู้จัก

journal.window.facets.activities.window.explanation.tell.your.journal.in.your.own = เล่าให้ journal ของคุณฟังด้วยคำพูดของคุณเอง

journal.window.facets.activities.window.explanation.that.changed.since.it.was.shown = รายการนั้นเปลี่ยนไปหลังจากแสดง นี่คือสถานะตอนนี้

journal.window.facets.activities.window.explanation.that.person.can.t.be.chosen = เลือกบุคคลนั้นไม่ได้ เลือกคนอื่นหรือคนที่คุณไม่รู้จัก

journal.window.facets.activities.window.explanation.the.journal.adds.activities.as.it = journal เพิ่มกิจกรรมขณะประมวลผลสิ่งที่คุณแชร์

journal.window.facets.activities.window.explanation.these.lines.can.t.take.an = ระบุผู้พูดของบรรทัดเหล่านี้ไม่ได้ คุณเล่าให้ journal ของคุณฟังว่าเกิดอะไรขึ้นแทนได้

journal.window.facets.activities.window.explanation.these.lines.have.changed.since.they = บรรทัดเหล่านี้เปลี่ยนไปหลังจากแสดง ย้อนกลับแล้วเปิดอีกครั้ง

journal.window.facets.activities.window.explanation.this.was.a.recording.or.video = มีไฟล์บันทึกหรือวิดีโอกำลังเล่นอยู่

journal.window.facets.activities.window.explanation.tick.the.lines.you.want.to = เลือกบรรทัดที่ต้องการแก้ไขก่อน

journal.window.facets.activities.window.explanation.unhidden.with.the.solstone.command = เลิกซ่อนด้วยคำสั่ง solstone

journal.window.facets.activities.window.explanation.unhide.the.day.on.the.body = เลิกซ่อนวันนั้นในหน้าร่างกาย

journal.window.facets.activities.window.explanation.what.it.s.based.on = ข้อมูลที่ใช้เป็นหลัก

journal.window.facets.activities.window.explanation.who.said.the.lines.you.ticked = ใครพูดในบรรทัดที่คุณเลือก?

journal.window.facets.activities.window.explanation.yes.it.was.playing = ใช่ กำลังเล่นอยู่

journal.window.facets.activities.window.explanation.you.hid.this.day.s.body = คุณซ่อนข้อมูลร่างกายของวันนั้นแล้ว

journal.window.facets.activities.window.explanation.you.said.this.was.a.recording = คุณระบุว่ามีไฟล์บันทึกหรือวิดีโอกำลังเล่นอยู่

journal.window.facets.activities.window.explanation.you.told.your.journal.what.happened = คุณเล่าให้ journal ของคุณฟังว่าเกิดอะไรขึ้น

journal.window.facets.activities.window.explanation.your.account.of.it = เรื่องที่คุณเล่าไว้

journal.window.facets.activities.window.explanation.your.earlier.answers.about.who.spoke = อ่านคำตอบก่อนหน้าของคุณว่าใครพูดที่นี่ไม่ได้ จึงไม่ได้บันทึกคำตอบนี้

journal.window.facets.activities.window.explanation.your.journal.doesn.t.know.which = journal ของคุณยังไม่รู้ว่าคนไหนคือคุณ จึงยังระบุไม่ได้ว่าข้อความไหนเป็นของคุณ

journal.window.facets.activities.window.explanation.your.journal.will.think.this.through = journal ของคุณจะคิดทบทวนเรื่องนี้ใหม่ในฐานะสิ่งที่คุณดูหรือฟังโดยไม่มีผู้อื่นร่วมด้วย

journal.window.facets.awareness.response.detail.multiple.import.answers = ระบุเพียงค่าเดียวจาก { $slot1 } ค่าที่ได้รับคือ { $answer_list }

journal.window.facets.awareness.response.detail.unknown.section = ไม่มีส่วนข้อมูลที่รับรู้ชื่อ "{ $section_name }"

journal.window.facets.awareness.response.detail.unreadable.settings = อ่านไฟล์การตั้งค่าที่ { $settings_path } ไม่ได้ การตั้งค่าของคุณไม่เปลี่ยนแปลง ซ่อมแซมไฟล์หรือกู้คืน { $slot3 } จากข้อมูลสำรอง แล้วลองอีกครั้ง

journal.window.facets.awareness.response.error.detail.kind.is.required = ต้องระบุ kind

journal.window.facets.awareness.response.error.detail.no.request.body = ไม่มีเนื้อหาคำขอ

journal.window.facets.awareness.response.error.detail.request.body.must.be.a.json = เนื้อหาคำขอต้องเป็นออบเจ็กต์ { $slot1 }

journal.window.facets.awareness.response.error.message.a.required.field.is.missing = ขาดช่องที่จำเป็น

journal.window.facets.awareness.response.error.message.one.of.those.values.couldn.t = มีค่าหนึ่งที่ใช้ไม่ได้

journal.window.facets.awareness.response.error.message.that.json.request.couldn.t.be = อ่านคำขอ { $slot1 } นั้นไม่ได้

journal.window.facets.awareness.response.error.message.that.part.of.your.journal.couldn = ไม่พบส่วนนั้นใน journal ของคุณ

journal.window.facets.awareness.response.error.message.that.request.didn.t.finish = ดำเนินการตามคำขอนั้นไม่เสร็จ

journal.window.facets.awareness.response.error.message.that.request.had.no.data.in = คำขอนั้นไม่มีข้อมูล

journal.window.facets.awareness.response.error.message.the.awareness.operation.is.busy = กำลังดำเนินการกับข้อมูลที่รับรู้อยู่

journal.window.facets.awareness.response.error.message.your.settings.couldn.t.be.read = อ่านการตั้งค่าของคุณไม่ได้

journal.window.facets.awareness.response.imports.busy.detail = กำลังนำเข้าข้อมูลอยู่ ลองอีกครั้ง

journal.window.facets.awareness.response.one.import.answer = ระบุเพียงค่าเดียวจาก { $slot1 }

journal.window.facets.curation.ambiguity.question = รายการใดตรงกับ "{ $ambiguous_name }"?

journal.window.facets.curation.button.label.try.again = ลองอีกครั้ง

journal.window.facets.curation.disclosure.label.source.evidence = หลักฐานจากแหล่งข้อมูล

journal.window.facets.curation.disclosure.label.technical.details = รายละเอียดทางเทคนิค

journal.window.facets.curation.evidence.showing.partial = { $shown_quantity ->
    *[other] แสดง { $shown } จาก { $total_quantity ->
        *[other] { $total }
    } รายการ
}

journal.window.facets.curation.evidence.total.pieces = { $quantity ->
   *[other] { $count } ช่วงเวลา
    }

journal.window.facets.curation.facet.additional.names = พบในชื่อ { $alias_list } ด้วย

journal.window.facets.curation.facet.create.question = สร้าง facet "{ $facet_name }" ไหม?

journal.window.facets.curation.facet.create.scope = ข้อมูลบางส่วนใน journal ของคุณไม่ค่อยตรงกับ facet ที่มีอยู่ facet ใหม่จะเริ่มจากว่างเปล่าและค่อย ๆ เติมจากวันถัด ๆ ไป กิจกรรมที่ผ่านมาจะอยู่ที่เดิม และคุณสร้าง facet ใหม่ภายหลังได้ในการตั้งค่า

journal.window.facets.curation.facet.dismissed.receipt = ปิดคำแนะนำ "{ $facet_name }" แล้ว จะไม่แนะนำอีก

journal.window.facets.curation.list.items = { $preceding_items } และ { $last_item }

journal.window.facets.curation.pair.combined.receipt = รวมเป็นเสียงเดียวแล้ว

journal.window.facets.curation.pair.confirm.action = รวมเสียง

journal.window.facets.curation.pair.confirm.body = การดำเนินการนี้จะรวมตัวอย่างเสียงทั้งสองเป็นเสียงเดียวอย่างถาวร ตอนนี้ข้อความถอดเสียงและรายการผู้คนของคุณจะไม่เปลี่ยนแปลง

journal.window.facets.curation.pair.confirm.cancel = เก็บแยกไว้

journal.window.facets.curation.pair.confirm.title = รวมสองเสียงนี้?

journal.window.facets.curation.pair.listen = ฟัง

journal.window.facets.curation.placeholder.this.is.a.speaker.label.not = นี่คือป้ายกำกับผู้พูด ไม่ใช่ชื่อ

journal.window.facets.curation.preview.activities.count = { $quantity ->
    *[other] เปลี่ยนบันทึกกิจกรรม: { $count }
}

journal.window.facets.curation.preview.aliases = ชื่ออื่นที่เพิ่ม: { $aliases }

journal.window.facets.curation.preview.emails.count = { $quantity ->
    *[other] อีเมลที่เพิ่ม: { $count }
}

journal.window.facets.curation.preview.facet.links = { $moved_quantity ->
    *[other] การเชื่อมโยงกับ facet: ย้าย { $moved } รายการ รวม { $merged_quantity ->
        *[other] { $merged } รายการ
    }
}

journal.window.facets.curation.preview.notes.count = { $quantity ->
    *[other] โน้ตในชื่อที่จะรวม: { $count }
}

journal.window.facets.curation.preview.observations.count = { $quantity ->
    *[other] ย้ายโน้ต: { $count }
}

journal.window.facets.curation.preview.speaker.labels.count = { $quantity ->
    *[other] เปลี่ยนป้ายกำกับผู้พูด: { $count }
}

journal.window.facets.curation.preview.speaker.segments = { $labels_quantity ->
    *[other] อัปเดตป้ายกำกับผู้พูด: { $labels } ป้าย และการแก้ไข { $corrections_quantity ->
        *[other] { $corrections } รายการ
    }
}

journal.window.facets.curation.preview.voice.samples = { $added_quantity ->
    *[other] ย้ายตัวอย่างเสียง: เพิ่ม { $added } ตัวอย่าง รวม { $total_quantity ->
        *[other] { $total } ตัวอย่าง
    }
}

journal.window.facets.curation.response.batch.candidate.identity.missing = รายการที่อาจตรงกันขาด facet, source_slug หรือ target_slug

journal.window.facets.curation.response.candidate.absent = ไม่พบรายการที่อาจตรงกัน

journal.window.facets.curation.response.candidate.accept.status = ยอมรับรายการที่อาจตรงกันไม่ได้เมื่อมีสถานะ{ $slot1 }{ $status }

journal.window.facets.curation.response.candidate.dismiss.status = ปิดรายการที่อาจตรงกันไม่ได้เมื่อมีสถานะ{ $slot1 }{ $status }

journal.window.facets.curation.response.candidate.kept.name.missing = รวม "{ $name }" เข้าใน "{ $kept }" แล้วโดยไม่ได้เก็บชื่อไว้ เพิ่ม "{ $name }" เป็นชื่ออื่นของ "{ $kept }" ในหน้าเอนทิตี แล้วลองยอมรับอีกครั้ง

journal.window.facets.curation.response.candidate.preview.status = ดูตัวอย่างรายการที่อาจตรงกันไม่ได้เมื่อมีสถานะ{ $slot1 }{ $status }

journal.window.facets.curation.response.copy.action.failed = ทำรายการนั้นไม่สำเร็จ ลองอีกครั้ง

journal.window.facets.curation.response.copy.ambiguity.body = รายการใดตรงกับ "{ $slot1 }"?

journal.window.facets.curation.response.copy.ambiguity.choose.action = เลือก { $slot1 }

journal.window.facets.curation.response.copy.ambiguity.dismiss.action = ไม่มีรายการไหนเลย

journal.window.facets.curation.response.copy.ambiguity.origin.label = พบใน

journal.window.facets.curation.response.copy.empty.state = ตอนนี้ไม่มีรายการให้ตรวจทาน

journal.window.facets.curation.response.copy.entity.batch.confirm.dismiss.action = คงทั้งหมดไว้แยกกัน

journal.window.facets.curation.response.copy.entity.batch.confirm.merge.action = รวมทั้งหมด

journal.window.facets.curation.response.copy.entity.batch.dismiss.action = คงรายการที่เลือกไว้แยกกัน

journal.window.facets.curation.response.copy.entity.batch.dismiss.lead = จะคงคู่เหล่านี้ไว้แยกกัน:

journal.window.facets.curation.response.copy.entity.batch.dismiss.summary = คงไว้แยกกันแล้ว { $slot1 } จาก { $slot2 } คู่

journal.window.facets.curation.response.copy.entity.batch.failed.note = ยังต้องตรวจสอบ { $slot1 } รายการด้านล่าง

journal.window.facets.curation.response.copy.entity.batch.merge.action = รวมรายการที่เลือก

journal.window.facets.curation.response.copy.entity.batch.merge.lead = จะรวมคู่เหล่านี้ เมื่อรวมแล้วจะเลิกทำไม่ได้:

journal.window.facets.curation.response.copy.entity.batch.merge.summary = รวมแล้ว { $slot1 } จาก { $slot2 } คู่

journal.window.facets.curation.response.copy.entity.body = "{ $slot1 }" และ "{ $slot2 }" ดูเหมือนเอนทิตีเดียวกัน ต้องการรวมไหม?

journal.window.facets.curation.response.copy.entity.cancel.action = ยกเลิก

journal.window.facets.curation.response.copy.entity.confirm.action = ยืนยันการรวม

journal.window.facets.curation.response.copy.entity.dismiss.action = เก็บแยกไว้

journal.window.facets.curation.response.copy.entity.done.for.now.action = เสร็จสิ้นสำหรับตอนนี้

journal.window.facets.curation.response.copy.entity.facets.label = (ใน { $slot1 })

journal.window.facets.curation.response.copy.entity.group.lede = ทั้ง { $slot1 } คู่ดูคล้ายกัน การรวมจะช่วยให้ชื่อใน journal ของคุณไม่สับสน

journal.window.facets.curation.response.copy.entity.merge.action = รวม

journal.window.facets.curation.response.copy.entity.preview.empty = การรวมนี้ไม่ต้องเปลี่ยนแปลงข้อมูลใน journal

journal.window.facets.curation.response.copy.entity.preview.errors = อาจต้องตรวจสอบการอัปเดตบางช่วง

journal.window.facets.curation.response.copy.entity.preview.lead = ดูสิ่งที่จะเปลี่ยนแปลงก่อนรวม เมื่อรวมแล้วจะเลิกทำไม่ได้

journal.window.facets.curation.response.copy.entity.progress.label = ตรวจทานแล้ว { $slot1 } · เหลือ { $slot2 }

journal.window.facets.curation.response.copy.entity.select.all.action = เลือกทั้งหมด

journal.window.facets.curation.response.copy.entity.show.rest.action = แสดงที่เหลือ ({ $slot1 })

journal.window.facets.curation.response.copy.facet.body = กิจกรรมใน journal ไม่ค่อยตรงกับ facet ของคุณ สร้าง facet "{ $slot1 }" ไหม?

journal.window.facets.curation.response.copy.facet.create.action = สร้าง facet

journal.window.facets.curation.response.copy.facet.dismiss.action = ไม่ต้องแนะนำอีก

journal.window.facets.curation.response.copy.heading = ข้อเสนอแนะ

journal.window.facets.curation.response.copy.preview.activities = เปลี่ยนบันทึกกิจกรรม

journal.window.facets.curation.response.copy.preview.akas.label = ชื่ออื่นที่เพิ่ม

journal.window.facets.curation.response.copy.preview.emails.label = อีเมลที่เพิ่ม

journal.window.facets.curation.response.copy.preview.facets.label = การเชื่อมโยงกับ facet

journal.window.facets.curation.response.copy.preview.labels = เปลี่ยนป้ายกำกับผู้พูด

journal.window.facets.curation.response.copy.preview.notes.source = โน้ตในชื่อที่จะรวม

journal.window.facets.curation.response.copy.preview.observations.label = ย้ายโน้ต

journal.window.facets.curation.response.copy.preview.partial = การรวมจะรวมการเชื่อมโยงกับ facet และรูปภาพด้วย

journal.window.facets.curation.response.copy.preview.segments.label = อัปเดตป้ายกำกับผู้พูด

journal.window.facets.curation.response.copy.preview.voiceprints.label = ย้ายตัวอย่างเสียง

journal.window.facets.curation.response.copy.repair.required = { $slot1 } { $slot2 }

journal.window.facets.curation.response.copy.review.restore.action = กู้คืนเพื่อให้ตรวจทานอีกครั้ง

journal.window.facets.curation.response.copy.speaker.body = "{ $slot1 }" และ "{ $slot2 }" อาจเป็นผู้พูดคนเดียวกัน ต้องการรวมไหม?

journal.window.facets.curation.response.copy.speaker.candidate.pair.body = เสียงสองเสียงใน journal ของคุณฟังคล้ายกัน รวมเข้าด้วยกันไหม?

journal.window.facets.curation.response.copy.speaker.candidate.pair.dismiss.action = เก็บแยกไว้

journal.window.facets.curation.response.copy.speaker.candidate.pair.intervals.label = ช่วงเวลา

journal.window.facets.curation.response.copy.speaker.candidate.pair.merge.action = รวมเสียง

journal.window.facets.curation.response.copy.speaker.candidate.pair.similarity.label = โคไซน์

journal.window.facets.curation.response.copy.speaker.candidate.pair.source.label = เสียง 1

journal.window.facets.curation.response.copy.speaker.candidate.pair.target.label = เสียง 2

journal.window.facets.curation.response.copy.speaker.dismiss.action = เก็บแยกไว้

journal.window.facets.curation.response.copy.speaker.merge.action = ตรวจทานการรวม

journal.window.facets.curation.response.detail.missing.field = ไม่มี { $field_name }

journal.window.facets.curation.response.detail.unknown.group = ไม่รู้จักกลุ่มการคัดสรร { $group }

journal.window.facets.curation.response.detail.unreadable.settings = อ่านไฟล์การตั้งค่าที่ { $settings_path } ไม่ได้ การตั้งค่าของคุณไม่เปลี่ยนแปลง ซ่อมแซมไฟล์หรือกู้คืน { $slot3 } จากข้อมูลสำรอง แล้วลองอีกครั้ง

journal.window.facets.curation.response.entity.busy.detail = กำลังจัดการรายการที่เสนอให้รวมเอนทิตีอยู่ ลองอีกครั้ง

journal.window.facets.curation.response.error.detail.key.does.not.match.anchor.a = คีย์ไม่ตรงกับ { $slot1 }

journal.window.facets.curation.response.error.detail.key.does.not.match.source.id = คีย์ไม่ตรงกับ { $slot1 }

journal.window.facets.curation.response.error.message.a.required.field.is.missing = ขาดช่องที่จำเป็น

journal.window.facets.curation.response.error.message.one.of.those.values.couldn.t = มีค่าหนึ่งที่ใช้ไม่ได้

journal.window.facets.curation.response.error.message.that.entity.operation.couldn.t.be = ดำเนินการกับเอนทิตีนั้นไม่สำเร็จ

journal.window.facets.curation.response.error.message.that.list.isn.t.one.curation = รายการนั้นไม่รองรับการแบ่งหน้าในมุมมองการคัดสรร

journal.window.facets.curation.response.error.message.the.entity.operation.is.busy = กำลังดำเนินการกับเอนทิตีอยู่

journal.window.facets.curation.response.error.message.your.settings.couldn.t.be.read = อ่านการตั้งค่าของคุณไม่ได้

journal.window.facets.curation.response.pair.already.confirmed = รวมรายการที่ยืนยันแล้วทั้งสองไม่ได้

journal.window.facets.curation.response.pair.already.merged = รวมคู่ที่อาจตรงกันนี้แล้ว

journal.window.facets.curation.response.pair.anchor.absent = ไม่พบจุดอ้างอิงของรายการที่อาจตรงกัน

journal.window.facets.curation.response.pair.below.threshold = คู่ที่อาจตรงกันมีค่าต่ำกว่าเกณฑ์ตรวจทาน

journal.window.facets.curation.response.pair.rejected = รวมรายการที่ถูกปฏิเสธไม่ได้

journal.window.facets.curation.response.speaker.busy.detail = กำลังจัดการคำแนะนำผู้พูดอยู่ ลองอีกครั้ง

journal.window.facets.curation.speaker.merge.question = "{ $source_name }" และ "{ $target_name }" อาจเป็นผู้พูดคนเดียวกัน ต้องการรวมไหม?

journal.window.facets.curation.status.text.restore.to.review = กู้คืนเพื่อให้ตรวจทานอีกครั้ง

journal.window.facets.curation.suggestion.display.text.another.change.is.in.progress.try = กำลังดำเนินการเปลี่ยนแปลงอื่นอยู่ ลองอีกครั้งในอีกสักครู่

journal.window.facets.curation.suggestion.display.text.automatic.review = การตรวจทานอัตโนมัติ

journal.window.facets.curation.suggestion.display.text.couldn.t.apply.that.choice.refresh = ใช้ตัวเลือกนั้นไม่ได้ รีเฟรชคำแนะนำแล้วลองอีกครั้ง

journal.window.facets.curation.suggestion.display.text.couldn.t.save.that.change.try = บันทึกการเปลี่ยนแปลงนั้นไม่ได้ ลองอีกครั้ง

journal.window.facets.curation.suggestion.display.text.facet.suggestions = ข้อเสนอแนะสำหรับ facet

journal.window.facets.curation.suggestion.display.text.names.to.clarify = ชื่อที่ต้องระบุให้ชัด

journal.window.facets.curation.suggestion.display.text.possible.duplicate.voices = เสียงที่อาจซ้ำกัน

journal.window.facets.curation.suggestion.display.text.show.more = ดูเพิ่มเติม

journal.window.facets.curation.suggestion.display.text.this.suggestion.or.one.of.its = คำแนะนำนี้หรือหนึ่งในรายการที่ตรงกันไม่พร้อมใช้งานแล้ว รีเฟรชคำแนะนำ

journal.window.facets.curation.suggestions.accept = ยอมรับ

journal.window.facets.curation.suggestions.account.attributed.agent = เรื่องที่คุณเล่าไว้ตามที่ { $agent_name } เขียน

journal.window.facets.curation.suggestions.basis.agent.journal.shows = { $agent_name } ระบุว่าพบเรื่องนี้ใน journal ของคุณ

journal.window.facets.curation.suggestions.basis.agent.my.own.work = { $agent_name } ระบุว่ารู้เรื่องนี้โดยตรง

journal.window.facets.curation.suggestions.basis.agent.outside.source = { $agent_name } ระบุว่าพบเรื่องนี้จากนอก journal ของคุณ

journal.window.facets.curation.suggestions.basis.agent.owner.said = { $agent_name } ระบุว่าคุณบอกเอเจนต์

journal.window.facets.curation.suggestions.cancel = ยกเลิก

journal.window.facets.curation.suggestions.dismiss = ปิด

journal.window.facets.curation.suggestions.earlier.accepted = คุณยอมรับแล้ว

journal.window.facets.curation.suggestions.earlier.agent = เอเจนต์ก่อนหน้า

journal.window.facets.curation.suggestions.earlier.dismissed = คุณปิดคำแนะนำแล้ว

journal.window.facets.curation.suggestions.earlier.in.duplicates = ในรายการที่อาจซ้ำกัน

journal.window.facets.curation.suggestions.earlier.not.accepted = ไม่ได้ยอมรับ

journal.window.facets.curation.suggestions.earlier.stale = เปลี่ยนแล้ว

journal.window.facets.curation.suggestions.edit = แก้ไข

journal.window.facets.curation.suggestions.edit.name.label = ชื่อ

journal.window.facets.curation.suggestions.filter.empty.agent = ไม่มีรายการจาก { $agent_name } ที่รออยู่

journal.window.facets.curation.suggestions.filter.only.agent = เฉพาะจาก { $agent_name }

journal.window.facets.curation.suggestions.group = จากเอเจนต์ของคุณ

journal.window.facets.curation.suggestions.keep.name = ชื่อที่จะใช้

journal.window.facets.curation.suggestions.kind.name = ชื่อ

journal.window.facets.curation.suggestions.kind.same.person = บุคคลเดียวกัน

journal.window.facets.curation.suggestions.kind.what.happened = สิ่งที่เกิดขึ้นจริง

journal.window.facets.curation.suggestions.kind.who.said.it = ใครพูด

journal.window.facets.curation.suggestions.lines.assigned.named = { $quantity ->
    *[other] ผู้พูดทั้ง { $count } บรรทัดนี้คือ { $speaker }
}

journal.window.facets.curation.suggestions.lines.assigned.owner = { $quantity ->
    *[other] ผู้พูดทั้ง { $count } บรรทัดนี้คือ { $speaker_start }คุณ{ $speaker_end }
}

journal.window.facets.curation.suggestions.lines.assigned.unknown = { $quantity ->
    *[other] ผู้พูดทั้ง { $count } บรรทัดนี้คือ { $speaker_start }คนที่คุณไม่รู้จัก{ $speaker_end }
}

journal.window.facets.curation.suggestions.name.alias = { $former_name } หรือที่รู้จักในชื่อ { $new_name }

journal.window.facets.curation.suggestions.name.change = { $former_name } → { $new_name }

journal.window.facets.curation.suggestions.now = journal ของคุณระบุว่า

journal.window.facets.curation.suggestions.now.people = journal ของคุณมี

journal.window.facets.curation.suggestions.ok = ผ่าน

journal.window.facets.curation.suggestions.open = เปิด

journal.window.facets.curation.suggestions.open.activity = เปิดกิจกรรม

journal.window.facets.curation.suggestions.open.duplicates = เปิดรายการที่อาจซ้ำกัน

journal.window.facets.curation.suggestions.open.lines = เปิดบรรทัดเหล่านี้

journal.window.facets.curation.suggestions.open.person.name = เปิด { $person_name }

journal.window.facets.curation.suggestions.person.facet.membership = ใน { $facet_list }

journal.window.facets.curation.suggestions.person.notes.count = { $quantity ->
    *[other] โน้ต { $count } รายการ
}

journal.window.facets.curation.suggestions.person.voice.samples.count = { $quantity ->
    *[other] ตัวอย่างเสียง { $count } ตัวอย่าง
}

journal.window.facets.curation.suggestions.receipt.accepted.alias = ยอมรับคำแนะนำของ { $agent_name } แล้ว ตอนนี้ { $former_name } มีอีกชื่อว่า { $new_name }

journal.window.facets.curation.suggestions.receipt.accepted.ask = ยอมรับคำแนะนำของ { $agent_name } แล้ว journal ของคุณจะคิดทบทวนเรื่องนี้อีกครั้ง

journal.window.facets.curation.suggestions.receipt.accepted.ask.unconfirmed = ยอมรับและบันทึกคำแนะนำของ { $agent_name } แล้ว แต่ journal ของคุณยืนยันไม่ได้ว่าจะคิดทบทวนเรื่องนี้อีกครั้ง

journal.window.facets.curation.suggestions.receipt.accepted.merged.people = ยอมรับคำแนะนำของ { $agent_name } แล้ว ตอนนี้ { $merged_name } และ { $kept_name } เป็นบุคคลเดียวกัน ใช้ชื่อ { $kept_name }

journal.window.facets.curation.suggestions.receipt.accepted.partial = ยอมรับคำแนะนำของ { $agent_name } สำหรับกิจกรรมนี้แล้ว อัปเดตกิจกรรมอื่นบางรายการไม่ได้

journal.window.facets.curation.suggestions.receipt.accepted.rename = ยอมรับคำแนะนำของ { $agent_name } แล้ว ตอนนี้ { $former_name } ใช้ชื่อ { $new_name }

journal.window.facets.curation.suggestions.receipt.accepted.simple = ยอมรับคำแนะนำของ { $agent_name } แล้ว

journal.window.facets.curation.suggestions.receipt.dismissed.agent = ปิดคำแนะนำแล้ว หาก { $agent_name } แนะนำเรื่องนี้อีก ระบบจะแจ้ง { $agent_name } ว่าคุณปฏิเสธไปแล้ว

journal.window.facets.curation.suggestions.receipt.undone.alias = เลิกทำแล้ว { $new_name } ไม่ใช่ชื่ออื่นของ { $former_name } อีกต่อไป

journal.window.facets.curation.suggestions.receipt.undone.rename = เลิกทำแล้ว { $new_name } กลับไปใช้ชื่อ { $former_name } อีกครั้ง

journal.window.facets.curation.suggestions.retry = ลองอีกครั้ง

journal.window.facets.curation.suggestions.same.person.merge.action = รวมเข้าใน "{ $kept_name }"

journal.window.facets.curation.suggestions.show.all = แสดงเอเจนต์ทุกตัว

journal.window.facets.curation.suggestions.show.more = ดูเพิ่มเติม

journal.window.facets.curation.suggestions.stale.changed.after.agent = รายการนี้เปลี่ยนไปหลังจาก { $agent_name } แนะนำ จึงไม่มีรายการให้ยอมรับ นี่คือสถานะตอนนี้:

journal.window.facets.curation.suggestions.stale.chip = เปลี่ยนแล้ว

journal.window.facets.curation.suggestions.stale.pair.changed.after.agent = { $first_name } หรือ { $second_name } เปลี่ยนไปหลังจาก { $agent_name } แนะนำ จึงไม่มีรายการให้ยอมรับ

journal.window.facets.curation.suggestions.stale.pair.journal.candidate = journal ของคุณกำลังถามอยู่แล้วว่า { $first_name } กับ { $second_name } เป็นคนเดียวกันไหม คุณตอบได้ในรายการที่อาจซ้ำกัน

journal.window.facets.curation.suggestions.stale.pair.journal.question = journal ของคุณมีคำถามเกี่ยวกับ { $first_name } และ { $second_name } อยู่แล้ว จึงไม่มีรายการให้ยอมรับที่นี่

journal.window.facets.curation.suggestions.stale.pair.owner.answered = คุณเลือกให้ { $first_name } และ { $second_name } แยกกันแล้ว จึงไม่มีรายการให้ยอมรับ

journal.window.facets.curation.suggestions.suggested = แนะนำ

journal.window.facets.curation.suggestions.then = หากคุณยอมรับ

journal.window.facets.curation.suggestions.then.account.days = journal ของคุณจะคิดทบทวนกิจกรรมนี้อีกครั้งโดยใช้เรื่องที่คุณเล่าไว้ และจะคิดทบทวนเกี่ยวกับ { $affected_days } ด้วย

journal.window.facets.curation.suggestions.then.activities.days = { $quantity ->
    *[other] journal ของคุณจะคิดทบทวนกิจกรรมทั้ง { $count } รายการนี้อีกครั้ง และจะคิดทบทวนเกี่ยวกับ { $affected_days } ด้วย
}

journal.window.facets.curation.suggestions.then.alias.name = journal ของคุณจะเรียกบุคคลนี้ว่า { $new_name } ด้วย เวอร์ชันก่อนหน้าจะยังอยู่ในประวัติเวอร์ชัน ซึ่งคุณกู้คืนได้

journal.window.facets.curation.suggestions.then.merge.people = journal ของคุณจะเก็บไว้เป็นบุคคลเดียวชื่อ { $kept_name } หรือที่รู้จักในชื่อ { $merged_name } และย้ายทุกอย่างที่เชื่อมโยงกับ { $merged_name } ไปยังบุคคลนี้ เมื่อรวมแล้วจะเลิกทำไม่ได้

journal.window.facets.curation.suggestions.then.retain.previous.name = จากนี้ journal ของคุณจะเรียกบุคคลนี้ว่า { $new_name } ส่วน { $former_name } จะยังอยู่ในประวัติเวอร์ชัน ซึ่งคุณกู้คืนได้

journal.window.facets.curation.suggestions.undo = เลิกทำ

journal.window.facets.curation.suggestions.undone.plain = เลิกทำแล้ว

journal.window.facets.curation.suggestions.updating = กำลังอัปเดต…

journal.window.facets.curation.suggestions.why = เหตุผล

journal.window.facets.curation.text.loading.suggestions = กำลังโหลดคำแนะนำ…

journal.window.facets.curation.visible.text.cluster = กลุ่ม:

journal.window.facets.curation.visible.text.could.not.load.suggestions = โหลดคำแนะนำไม่ได้

journal.window.facets.curation.visible.text.day = วันที่:

journal.window.facets.curation.visible.text.loading.suggestions = กำลังโหลดคำแนะนำ…

journal.window.facets.curation.visible.text.segment = ช่วง:

journal.window.facets.curation.visible.text.source = แหล่งข้อมูล:

journal.window.facets.curation.visible.text.stream = สตรีมข้อมูล:

journal.window.facets.curation.window.explanation.a.close.spelling.match.was.chosen = เลือกชื่อที่สะกดใกล้เคียงกันโดยอัตโนมัติ

journal.window.facets.curation.window.explanation.couldn.t.accept.that.so.nothing = ยอมรับรายการนั้นไม่ได้ จึงไม่มีการเปลี่ยนแปลง ลองอีกครั้งในอีกสักครู่

journal.window.facets.curation.window.explanation.couldn.t.load.what.your.agents = โหลดสิ่งที่เอเจนต์ของคุณแนะนำไม่ได้

journal.window.facets.curation.window.explanation.couldn.t.undo.that.because.you = เลิกทำไม่ได้ เพราะคุณแก้ไขรายการนี้หลังจากนั้น การแก้ไขของคุณจะคงอยู่

journal.window.facets.curation.window.explanation.earlier.from.your.agents = คำแนะนำก่อนหน้าจากเอเจนต์ของคุณ

journal.window.facets.curation.window.explanation.merge.them.into.one.person = รวมให้เป็นบุคคลเดียว

journal.window.facets.curation.window.explanation.possible.duplicate.speaker.names = ชื่อผู้พูดที่อาจซ้ำกัน

journal.window.facets.curation.window.explanation.saved.for.some.activities = บันทึกให้กิจกรรมบางรายการแล้ว

journal.window.facets.curation.window.explanation.that.didn.t.go.through.try = ทำรายการนั้นไม่สำเร็จ ลองอีกครั้ง

journal.window.facets.curation.window.explanation.the.names.have.little.in.common = ชื่อเหล่านี้มีส่วนที่เหมือนกันน้อย

journal.window.facets.curation.window.explanation.the.suggested.entity.is.no.longer = เอนทิตีที่แนะนำไม่อยู่ที่นี่แล้ว

journal.window.facets.curation.window.explanation.the.suggested.entity.is.not.a = ไม่มีรายการที่แนะนำไว้ที่นี่ที่บันทึกไว้เป็นบุคคล หากรายการใดเป็นบุคคล ให้ตั้งประเภทเป็นบุคคลในหน้าเอนทิตี

journal.window.facets.curation.window.explanation.this.can.t.be.accepted.right = ตอนนี้ยอมรับรายการนี้ไม่ได้

journal.window.facets.curation.window.explanation.this.was.a.recording.or.video = มีไฟล์บันทึกหรือวิดีโอกำลังเล่นอยู่

journal.window.facets.curation.window.explanation.undone.but.your.journal.couldn.t = เลิกทำแล้ว แต่ journal ของคุณยืนยันไม่ได้ว่าจะคิดทบทวนเรื่องนี้อีกครั้ง

journal.window.facets.curation.window.explanation.undone.your.journal.will.think.about = เลิกทำแล้ว journal ของคุณจะคิดทบทวนเรื่องนี้อีกครั้งโดยไม่มีการแก้ไขนั้น

journal.window.facets.curation.window.explanation.what.you.accept.is.kept.as = สิ่งที่คุณยอมรับจะเก็บไว้เป็นเรื่องที่คุณเล่าเอง

journal.window.facets.curation.window.explanation.you.accepted.it.then.undid.it = คุณยอมรับแล้วจึงเลิกทำ

journal.window.facets.curation.window.explanation.you.kept.them.separate = คุณเลือกคงรายการเหล่านั้นไว้แยกกัน

journal.window.facets.curation.window.explanation.your.account.of.it = เรื่องที่คุณเล่าไว้

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so = journal ของคุณไม่ตอบกลับ รายการนี้อาจเสร็จแล้ว ลองอีกครั้งได้โดยไม่ดำเนินการซ้ำ

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so.variant2 = journal ของคุณไม่ตอบกลับ รายการนี้อาจได้รับการยอมรับแล้ว ลองอีกครั้งได้โดยไม่ยอมรับซ้ำ

journal.window.facets.curation.window.explanation.your.journal.will.think.this.through = journal ของคุณจะคิดทบทวนเรื่องนี้ใหม่ในฐานะสิ่งที่คุณดูหรือฟังโดยไม่มีผู้อื่นร่วมด้วย

journal.window.facets.experiences.action.add = เพิ่ม

journal.window.facets.experiences.action.back.to.list = กลับไปยังรายการ

journal.window.facets.experiences.action.cancel = ยกเลิก

journal.window.facets.experiences.action.done = เสร็จสิ้น

journal.window.facets.experiences.action.edit = แก้ไข

journal.window.facets.experiences.action.edit.activities = เพิ่มหรือนำกิจกรรมออก

journal.window.facets.experiences.action.hide = ซ่อน

journal.window.facets.experiences.action.load.more = โหลดประสบการณ์ก่อนหน้า

journal.window.facets.experiences.action.new = ประสบการณ์ใหม่

journal.window.facets.experiences.action.open.in.activities = เปิดในหน้ากิจกรรม

journal.window.facets.experiences.action.open.photo = เปิดรูปภาพ

journal.window.facets.experiences.action.open.transcripts = เปิดในความทรงจำ

journal.window.facets.experiences.action.remove = นำออก

journal.window.facets.experiences.action.save.changes = บันทึกการเปลี่ยนแปลง

journal.window.facets.experiences.action.share = แชร์

journal.window.facets.experiences.action.show.hidden = แสดงรายการที่ซ่อน

journal.window.facets.experiences.action.stop.showing.hidden = หยุดแสดงรายการที่ซ่อน

journal.window.facets.experiences.action.undo = เลิกทำ

journal.window.facets.experiences.action.unhide = เลิกซ่อน

journal.window.facets.experiences.activities.alike = กิจกรรมบางรายการดูเหมือนกัน คุณจึงนำออกที่นี่ไม่ได้ ตรวจดูวันนั้นเพื่อดูว่ามีอะไรอยู่

journal.window.facets.experiences.activities.cross.helper = แสดงกิจกรรมใกล้เคียงจาก facet อื่น ประสบการณ์นี้ยังอยู่ใน { $facet_name }

journal.window.facets.experiences.activities.cross.toggle = รวมกิจกรรมจาก facet อื่นด้วย

journal.window.facets.experiences.activities.heading = กิจกรรมในประสบการณ์นี้

journal.window.facets.experiences.activities.included = รวมอยู่แล้ว

journal.window.facets.experiences.activities.nearby.cross = กิจกรรมใกล้เคียงจากทุก facet ของคุณ

journal.window.facets.experiences.activities.nearby.empty.cross = ไม่มีกิจกรรมใกล้เคียงอื่นใน facet ของคุณ

journal.window.facets.experiences.activities.nearby.empty.facet = ไม่มีกิจกรรมใกล้เคียงอื่นใน { $facet_name }

journal.window.facets.experiences.activities.nearby.facet = กิจกรรมใกล้เคียงใน { $facet_name }

journal.window.facets.experiences.activities.remove.note = เมื่อนำกิจกรรมออก journal ของคุณจะไม่เพิ่มกิจกรรมนั้นกลับมาโดยอัตโนมัติ

journal.window.facets.experiences.detail.not.found = ไม่พบประสบการณ์นี้ใน journal ของคุณ คุณเลือกประสบการณ์อื่นจากรายการได้

journal.window.facets.experiences.activities.update.error = อัปเดตกิจกรรมไม่ได้ ไม่มีการเปลี่ยนแปลง

journal.window.facets.experiences.create.day = วัน

journal.window.facets.experiences.create.error = สร้างประสบการณ์นี้ไม่ได้ ไม่มีการเปลี่ยนแปลง

journal.window.facets.experiences.create.facet = facet

journal.window.facets.experiences.create.fold.summary = { $quantity ->
    *[other] กิจกรรม { $count } รายการจาก { $source } ตั้งแต่ { $start } ถึง { $end }
}

journal.window.facets.experiences.create.heading = ประสบการณ์ใหม่

journal.window.facets.experiences.create.no.activities = ไม่พบกิจกรรมในวันนั้น

journal.window.facets.experiences.create.optional.placeholder = เว้นว่างไว้เพื่อให้ journal ของคุณเขียนให้

journal.window.facets.experiences.create.pick.activities = เลือกกิจกรรมที่จะจัดกลุ่ม

journal.window.facets.experiences.create.submit = สร้างประสบการณ์

journal.window.facets.experiences.create.summary.optional = สรุป (ไม่บังคับ)

journal.window.facets.experiences.create.title.optional = ชื่อเรื่อง (ไม่บังคับ)

journal.window.facets.experiences.create.validation.pick = เลือกอย่างน้อยหนึ่งกิจกรรมเพื่อเริ่มประสบการณ์

journal.window.facets.experiences.cue.edited = คุณแก้ไขแล้ว

journal.window.facets.experiences.cue.hidden = ซ่อนอยู่

journal.window.facets.experiences.cue.shared.by = แชร์โดย { $name }

journal.window.facets.experiences.day.show.all = แสดงทุกวัน

journal.window.facets.experiences.detail.placeholder = เลือกประสบการณ์เพื่ออ่านช่วงเวลาและกิจกรรมที่ประกอบกัน

journal.window.facets.experiences.edit.helper = ฟิลด์ที่คุณแก้ไขจะคงตามที่เขียน ตราบใดที่กิจกรรมของฟิลด์เหล่านั้นยังอยู่ในประสบการณ์นี้

journal.window.facets.experiences.edit.save.error = บันทึกการเปลี่ยนแปลงของคุณไม่ได้ ไม่มีการเปลี่ยนแปลง

journal.window.facets.experiences.empty.all.body = journal ของคุณจะจัดกลุ่มเหตุการณ์สำคัญเมื่อจบวัน หรือคุณจะจัดกลุ่มกิจกรรมใดก็ได้เป็นประสบการณ์ด้วยตัวเอง

journal.window.facets.experiences.empty.all.heading = ยังไม่มีประสบการณ์

journal.window.facets.experiences.empty.day.create = สร้างจากกิจกรรมของวันนั้น

journal.window.facets.experiences.empty.day.heading = ไม่มีประสบการณ์จากวันนั้น

journal.window.facets.experiences.empty.day.none.body = เมื่อมีกิจกรรมของวันนั้น เหตุการณ์สำคัญจะปรากฏที่นี่

journal.window.facets.experiences.empty.day.none.heading = ไม่มีประสบการณ์หรือกิจกรรมในวันนั้น

journal.window.facets.experiences.empty.day.view.activities = ดูกิจกรรม

journal.window.facets.experiences.empty.day.with.activities = { $quantity ->
    *[other] กิจกรรม { $count } รายการยังอยู่ในหน้ากิจกรรม journal ของคุณจะจัดเฉพาะเหตุการณ์สำคัญเป็นประสบการณ์ หรือคุณจะเริ่มเองก็ได้
}

journal.window.facets.experiences.empty.facet.body = คุณเรียกดูประสบการณ์ใน facet อื่นได้

journal.window.facets.experiences.empty.facet.heading = ไม่มีประสบการณ์ใน { $facet_name }

journal.window.facets.experiences.empty.facet.show.all = แสดง facet ทั้งหมด

journal.window.facets.experiences.error.access.removed.confirm.shared.memories.came.out.group = นำสิทธิ์เข้าถึงของบุคคลนั้นออกแล้ว journal ของคุณยืนยันไม่ได้ว่านำความทรงจำที่บุคคลนั้นแชร์ออกจากกลุ่มแล้วหรือยัง เลือก "นำออก" อีกครั้งเพื่อให้เสร็จ

journal.window.facets.experiences.error.account.cant.make.change.space = บัญชีนี้เปลี่ยนแปลงพื้นที่นี้ตามที่ขอไม่ได้

journal.window.facets.experiences.error.account.host.returned.different.photo = journal ของคุณยืนยันรูปภาพกับโฮสต์บัญชี Atmosphere ของคุณไม่ได้

journal.window.facets.experiences.error.account.member.space = บัญชีของคุณไม่ได้เป็นสมาชิกของพื้นที่นี้

journal.window.facets.experiences.error.another.sharing.change.still.progress = กำลังดำเนินการเปลี่ยนแปลงการแชร์อีกรายการอยู่

journal.window.facets.experiences.error.check.experience.being.updated = journal ของคุณตรวจสอบไม่ได้ว่ากำลังอัปเดตประสบการณ์นี้อยู่หรือไม่

journal.window.facets.experiences.error.choose.between.one.people = เลือกตั้งแต่ 1 ถึง 100 คน

journal.window.facets.experiences.error.choose.group.name.characters.or.fewer = เลือกชื่อกลุ่มที่มีความยาวไม่เกิน 120 อักขระ

journal.window.facets.experiences.error.choose.much.experience.share = เลือกส่วนของประสบการณ์ที่ต้องการแชร์

journal.window.facets.experiences.error.choose.one.person.or.give.group.name = เลือกหนึ่งคนหรือตั้งชื่อกลุ่ม

journal.window.facets.experiences.error.choose.someone.other.than.own.account = เลือกบุคคลอื่นที่ไม่ใช่บัญชีของคุณเอง

journal.window.facets.experiences.error.choose.someone.remove = เลือกบุคคลที่จะนำออก

journal.window.facets.experiences.error.confirm.access.space = journal ของคุณยืนยันไม่ได้ว่าใครเข้าถึงพื้นที่นี้ได้

journal.window.facets.experiences.error.confirm.change.account.host = journal ของคุณยืนยันการเปลี่ยนแปลงกับโฮสต์บัญชีของคุณไม่ได้

journal.window.facets.experiences.error.confirm.photo.reached.account.host = journal ของคุณยืนยันไม่ได้ว่ารูปภาพส่งถึงโฮสต์บัญชีของคุณแล้ว

journal.window.facets.experiences.error.confirm.shared.memories.were.removed.link.still.here = journal ของคุณยืนยันไม่ได้ว่านำความทรงจำที่คุณแชร์ออกแล้ว ลิงก์ยังอยู่ที่นี่

journal.window.facets.experiences.error.confirm.space.created.try.again.finish.linking = journal ของคุณยืนยันไม่ได้ว่าสร้างพื้นที่แล้วหรือไม่ ลองอีกครั้งเพื่อให้การเชื่อมโยงเสร็จ

journal.window.facets.experiences.error.experience.changed.being.shared = ประสบการณ์เปลี่ยนไประหว่างที่กำลังแชร์

journal.window.facets.experiences.error.experience.no.visible.activities.share = ประสบการณ์นี้ไม่มีกิจกรรมที่มองเห็นได้ให้แชร์

journal.window.facets.experiences.error.find.account = journal ของคุณไม่พบบัญชีนั้น

journal.window.facets.experiences.error.find.experience = journal ของคุณไม่พบประสบการณ์นั้น

journal.window.facets.experiences.error.find.group.member = journal ของคุณไม่พบสมาชิกกลุ่มคนนั้น

journal.window.facets.experiences.error.find.link = journal ของคุณไม่พบลิงก์นั้น

journal.window.facets.experiences.error.find.shared.memory = journal ของคุณไม่พบความทรงจำที่แชร์นั้น

journal.window.facets.experiences.error.finish.request = journal ของคุณดำเนินการตามคำขอไม่สำเร็จ

journal.window.facets.experiences.error.finish.signing.out = journal ของคุณลงชื่อออกไม่สำเร็จ

journal.window.facets.experiences.error.forget.sign = journal ของคุณลืมข้อมูลการลงชื่อเข้าใช้ของคุณไม่ได้

journal.window.facets.experiences.error.group.choose.space = กลุ่มนี้ระบุพื้นที่ความทรงจำที่แชร์มากกว่า 1 แห่ง ใช้ลิงก์ของพื้นที่ที่คุณต้องการ

journal.window.facets.experiences.error.group.no.listing = กลุ่มนี้ยังไม่ได้ระบุพื้นที่ความทรงจำที่แชร์ไว้

journal.window.facets.experiences.error.group.sign.in = ลงชื่อเข้าใช้ Atmosphere อีกครั้งเพื่อให้ journal ของคุณตรวจสอบได้ว่าใครอ่านความทรงจำของกลุ่มนี้ได้

journal.window.facets.experiences.error.invalid.experience.time = เวลาของประสบการณ์ไม่ถูกต้อง

journal.window.facets.experiences.error.invalid.experience.time.range = ช่วงเวลาของประสบการณ์ไม่ถูกต้อง

journal.window.facets.experiences.error.invite.name.shared.memory.space = คำเชิญนี้ไม่ได้ระบุพื้นที่ความทรงจำที่แชร์

journal.window.facets.experiences.error.invite.valid.space.address = คำเชิญนี้ไม่มีที่อยู่พื้นที่ที่ถูกต้อง

journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again = รายการหนึ่งในประสบการณ์นี้เปลี่ยนไป เปิดเมนูแชร์อีกครั้ง

journal.window.facets.experiences.error.link.sharing.access = การเชื่อมโยงนี้ไม่มีสิทธิ์แชร์

journal.window.facets.experiences.error.only.person.started.group.change.members = เฉพาะบุคคลที่สร้างกลุ่มนี้เท่านั้นที่เปลี่ยนสมาชิกได้

journal.window.facets.experiences.error.open.connection = journal ของคุณเปิดการเชื่อมต่อไม่ได้

journal.window.facets.experiences.error.open.sharing.settings = journal ของคุณเปิดการตั้งค่าการแชร์ไม่ได้

journal.window.facets.experiences.error.open.sign.callback = เริ่มการลงชื่อเข้าใช้ไม่ได้ ลองลงชื่อเข้าใช้อีกครั้ง

journal.window.facets.experiences.error.page.shared.memories.no.longer.available = หน้าความทรงจำที่แชร์นี้ใช้งานไม่ได้แล้ว

journal.window.facets.experiences.error.photo.available = ไม่มีรูปภาพนี้ใน journal ของคุณให้ใช้งาน

journal.window.facets.experiences.error.prepare.photo.sharing = journal ของคุณเตรียมรูปภาพนี้เพื่อแชร์ไม่ได้

journal.window.facets.experiences.error.read.experience = journal ของคุณอ่านประสบการณ์นั้นไม่ได้

journal.window.facets.experiences.error.read.or.save.sharing.settings = journal ของคุณอ่านหรือบันทึกการตั้งค่าการแชร์ของคุณไม่ได้

journal.window.facets.experiences.error.read.received.memories = journal ของคุณอ่านความทรงจำที่ได้รับไม่ได้

journal.window.facets.experiences.error.read.selected.photo = journal ของคุณอ่านรูปภาพที่เลือกไม่ได้

journal.window.facets.experiences.error.read.share.date = journal ของคุณอ่านวันที่แชร์ไม่ได้

journal.window.facets.experiences.error.read.share.settings = journal ของคุณอ่านการตั้งค่าการแชร์ไม่ได้

journal.window.facets.experiences.error.read.sign = journal ของคุณอ่านข้อมูลการลงชื่อเข้าใช้ของคุณไม่ได้

journal.window.facets.experiences.error.received.photo.match.shared.memory = รูปภาพที่ได้รับไม่ตรงกับความทรงจำที่แชร์

journal.window.facets.experiences.error.remove.received.copy = journal ของคุณนำสำเนาที่ได้รับออกไม่ได้

journal.window.facets.experiences.error.renew.sign.account.host = journal ของคุณต่ออายุข้อมูลการลงชื่อเข้าใช้กับโฮสต์บัญชีของคุณไม่ได้

journal.window.facets.experiences.error.save.received.memory = journal ของคุณบันทึกความทรงจำที่ได้รับรายการหนึ่งไม่ได้

journal.window.facets.experiences.error.save.received.photo = journal ของคุณบันทึกรูปภาพที่ได้รับรูปหนึ่งไม่ได้

journal.window.facets.experiences.error.sign.account.you.used.link = ลงชื่อเข้าใช้บัญชีที่คุณใช้สำหรับการเชื่อมโยงนี้

journal.window.facets.experiences.error.sign.atmosphere.account.make.change = ลงชื่อเข้าใช้บัญชี Atmosphere ของคุณเพื่อทำการเปลี่ยนแปลงนี้

journal.window.facets.experiences.error.sign.atmosphere.account.you.used.link.so.finish.removing.shared.copy = ลงชื่อเข้าใช้บัญชี Atmosphere ที่คุณใช้สำหรับการเชื่อมโยงนี้ เพื่อให้ journal ของคุณนำสำเนาที่แชร์ออกให้เสร็จ

journal.window.facets.experiences.error.space.exists.confirm.access = มีพื้นที่นี้แล้ว แต่ journal ของคุณยืนยันไม่ได้ว่าใครเข้าถึงได้ ลองอีกครั้งกับบุคคลเดิมเพื่อให้การเชื่อมโยงเสร็จ

journal.window.facets.experiences.error.space.exists.confirm.group.name = มีพื้นที่นี้แล้ว แต่ journal ของคุณยืนยันชื่อกลุ่มไม่ได้ ลองอีกครั้งด้วยชื่อและบุคคลเดิมเพื่อตั้งค่ากลุ่มให้เสร็จ

journal.window.facets.experiences.error.space.host.different.access.settings = พื้นที่บนโฮสต์ของคุณมีการตั้งค่าสิทธิ์เข้าถึงต่างกัน

journal.window.facets.experiences.error.space.publish.access.settings = พื้นที่นี้ไม่เผยแพร่การตั้งค่าสิทธิ์เข้าถึง

journal.window.facets.experiences.error.start.sign = journal ของคุณเริ่มการลงชื่อเข้าใช้ไม่ได้

journal.window.facets.experiences.error.start.sign.account.host = journal ของคุณเริ่มการลงชื่อเข้าใช้กับโฮสต์บัญชีนั้นไม่ได้

journal.window.facets.experiences.error.verify.account = journal ของคุณยืนยันบัญชีนั้นไม่ได้

journal.window.facets.experiences.error.verify.member.space = journal ของคุณยืนยันสมาชิกคนหนึ่งของพื้นที่นี้ไม่ได้

journal.window.facets.experiences.error.verify.person.started.space = journal ของคุณยืนยันบุคคลที่สร้างพื้นที่นี้ไม่ได้

journal.window.facets.experiences.error.verify.read.space = journal ของคุณยืนยันไม่ได้ว่าใครอ่านพื้นที่นี้ได้

journal.window.facets.experiences.error.verify.senders.account.name = journal ของคุณยืนยันชื่อบัญชีของผู้ส่งไม่ได้

journal.window.facets.experiences.error.verify.shared.memory = journal ของคุณยืนยันไม่ได้ว่าใครแชร์ความทรงจำนี้

journal.window.facets.experiences.error.will.retry.confirm.shared.copy.removed = journal ของคุณยืนยันการนำออกไม่ได้ ระบบจะลองอีกครั้ง

journal.window.facets.experiences.field.moments = ช่วงเวลา

journal.window.facets.experiences.field.summary = สรุป

journal.window.facets.experiences.field.time = เวลา

journal.window.facets.experiences.field.time.end = เวลาสิ้นสุด

journal.window.facets.experiences.field.title = ชื่อเรื่อง

journal.window.facets.experiences.field.what.happened = สิ่งที่เกิดขึ้น

journal.window.facets.experiences.group.add = เพิ่มผู้คนด้วยแฮนเดิล Atmosphere

journal.window.facets.experiences.group.name = ชื่อกลุ่ม

journal.window.facets.experiences.group.name.help = ทุกคนในกลุ่มเห็นชื่อนี้

journal.window.facets.experiences.group.roster.note = ทุกคนในกลุ่มเห็นได้ว่ามีใครอยู่บ้าง และแชร์ประสบการณ์ของตนเองที่นี่ได้

journal.window.facets.experiences.group.submit = สร้างกลุ่ม

journal.window.facets.experiences.group.title = สร้างกลุ่ม

journal.window.facets.experiences.heading = ประสบการณ์

journal.window.facets.experiences.heading.moments = ช่วงเวลา

journal.window.facets.experiences.hidden.footer.count = { $quantity ->
    *[other] ซ่อนไว้ { $count } รายการ
}

journal.window.facets.experiences.hidden.showing.count = { $quantity ->
    *[other] กำลังแสดงรายการที่ซ่อน { $count } รายการ
}

journal.window.facets.experiences.hide.error = ซ่อนประสบการณ์นี้ไม่ได้ ไม่มีการเปลี่ยนแปลง

journal.window.facets.experiences.hold.kept = เก็บไว้ตามที่คุณเขียน

journal.window.facets.experiences.hold.release = ให้ journal ของคุณเขียนใหม่

journal.window.facets.experiences.hold.release.confirm.action.moment = เขียนช่วงเวลาที่บันทึกไว้ใหม่

journal.window.facets.experiences.hold.release.confirm.action.summary = เขียนสรุปที่บันทึกไว้ใหม่

journal.window.facets.experiences.hold.release.confirm.action.title = เขียนชื่อเรื่องที่บันทึกไว้ใหม่

journal.window.facets.experiences.hold.release.confirm.body.moment = การดำเนินการนี้จะแทนข้อความช่วงเวลาที่คุณบันทึกด้วยข้อความใหม่จาก journal ของคุณ คุณเลิกทำไม่ได้

journal.window.facets.experiences.hold.release.confirm.body.summary = การดำเนินการนี้จะแทนสรุปที่คุณบันทึกด้วยสรุปใหม่จาก journal ของคุณ คุณเลิกทำไม่ได้

journal.window.facets.experiences.hold.release.confirm.body.title = การดำเนินการนี้จะแทนชื่อเรื่องที่คุณบันทึกด้วยชื่อเรื่องใหม่จาก journal ของคุณ คุณเลิกทำไม่ได้

journal.window.facets.experiences.hold.release.confirm.cancel = เก็บข้อความของฉันไว้

journal.window.facets.experiences.hold.release.confirm.title.moment = ให้ journal ของคุณเขียนช่วงเวลานี้ใหม่?

journal.window.facets.experiences.hold.release.confirm.title.summary = ให้ journal ของคุณเขียนสรุปนี้ใหม่?

journal.window.facets.experiences.hold.release.confirm.title.title = ให้ journal ของคุณเขียนชื่อเรื่องนี้ใหม่?

journal.window.facets.experiences.hold.release.receipt.moment = จัดคิวเขียนช่วงเวลาใหม่แล้ว ระบบจะอัปเดตเบื้องหลัง

journal.window.facets.experiences.hold.release.receipt.summary = จัดคิวเขียนสรุปใหม่แล้ว ระบบจะอัปเดตเบื้องหลัง

journal.window.facets.experiences.hold.release.receipt.title = จัดคิวเขียนชื่อเรื่องใหม่แล้ว ระบบจะอัปเดตเบื้องหลัง

journal.window.facets.experiences.invite.back = กลับไปที่การแชร์ { $title }

journal.window.facets.experiences.invite.body = ส่งด้วยช่องทางที่คุณสองคนใช้คุยกันตามปกติ ลิงก์นี้เปิดได้ใน journal ของผู้รับหรือแอปใดก็ได้ที่อ่านความทรงจำที่แชร์

journal.window.facets.experiences.invite.copy = คัดลอกลิงก์

journal.window.facets.experiences.invite.heading = ส่งลิงก์นี้ให้ { $name }

journal.window.facets.experiences.invite.more = วิธีอื่นในการเปิด

journal.window.facets.experiences.invite.more.body = นี่คือที่อยู่ของพื้นที่นี้โดยตรง journal หรือแอปที่อ่านความทรงจำที่แชร์เปิดได้จากที่อยู่นี้

journal.window.facets.experiences.invite.privacy = ลิงก์จะเปิดหน้าบน solstone.app ส่วนที่ระบุพื้นที่ของคุณจะอยู่ในเบราว์เซอร์ของผู้รับ sol pbc จึงไม่เห็นข้อมูลส่วนนั้น

journal.window.facets.experiences.join.action = เข้าร่วม

journal.window.facets.experiences.join.body = คุณจะเห็นสิ่งที่ { $name } แชร์ใน "แชร์กับคุณ" การเข้าร่วมจะไม่แชร์ประสบการณ์ของคุณ

journal.window.facets.experiences.join.body.someone = คุณจะเห็นสิ่งที่ผู้ส่งแชร์ใน "แชร์กับคุณ" การเข้าร่วมจะไม่แชร์ประสบการณ์ของคุณ

journal.window.facets.experiences.join.done = เข้าร่วมแล้ว สิ่งที่ { $name } แชร์จะปรากฏใน "แชร์กับคุณ"

journal.window.facets.experiences.join.from = คำเชิญนี้มาจาก { $account }

journal.window.facets.experiences.join.later = ไว้ทีหลัง

journal.window.facets.experiences.join.open = เปิด "แชร์กับคุณ"

journal.window.facets.experiences.join.paste.help = วางสิ่งที่ได้รับมา: ลิงก์คำเชิญที่ขึ้นต้นด้วย { $invite_prefix } ที่อยู่พื้นที่ที่ขึ้นต้นด้วย { $space_prefix } หรือแฮนเดิลหรือ DID ของกลุ่ม

journal.window.facets.experiences.join.paste.invalid = รายการนั้นไม่ใช่ลิงก์คำเชิญ ที่อยู่พื้นที่ หรือแฮนเดิลหรือ DID ของกลุ่ม ตรวจสอบสิ่งที่ได้รับมา

journal.window.facets.experiences.join.paste.label = ลิงก์คำเชิญ ที่อยู่พื้นที่ หรือแฮนเดิลของกลุ่ม

journal.window.facets.experiences.join.paste.open = เปิดคำเชิญ

journal.window.facets.experiences.join.shareback = คุณแชร์ประสบการณ์ของคุณกับ { $name } ที่นี่ได้เช่นกันเมื่อคุณต้องการ

journal.window.facets.experiences.join.signin = ลงชื่อเข้าใช้ด้วยบัญชี Atmosphere ของคุณก่อนเข้าร่วม

journal.window.facets.experiences.join.title = { $name } ต้องการแชร์ประสบการณ์กับคุณ

journal.window.facets.experiences.join.title.someone = มีคนต้องการแชร์ประสบการณ์กับคุณ

journal.window.facets.experiences.join.who = ในพื้นที่นี้

journal.window.facets.experiences.link.close.group = ปิดกลุ่มนี้

journal.window.facets.experiences.link.close.group.body = สิ่งที่คุณแชร์ทั้งหมดจะถูกนำออกจากกลุ่ม และจะไม่มีใครเพิ่มข้อมูลในกลุ่มนี้ได้อีก สำเนาที่คนอื่นมีอยู่แล้วจะยังอยู่กับคนเหล่านั้น

journal.window.facets.experiences.link.handle = แฮนเดิล Atmosphere ของบุคคลนั้น

journal.window.facets.experiences.link.handle.help = ขอแฮนเดิลจากบุคคลนั้น รูปแบบคล้ายที่อยู่เว็บ

journal.window.facets.experiences.link.handle.placeholder = เช่น rosaline.verona.example

journal.window.facets.experiences.link.leave.group = ออกจากกลุ่มนี้

journal.window.facets.experiences.link.leave.group.body = ประสบการณ์ของคุณจะถูกนำออกจากกลุ่ม และคุณจะไม่ได้รับประสบการณ์ของสมาชิกอีก สำเนาที่คนอื่นมีอยู่แล้วจะยังอยู่กับคนเหล่านั้น

journal.window.facets.experiences.link.notfound = ไม่พบ { $handle } ตรวจสอบการสะกดกับบุคคลนั้น

journal.window.facets.experiences.link.shareback = ให้บุคคลนั้นแชร์ประสบการณ์ที่นี่ด้วย

journal.window.facets.experiences.link.shareback.help = journal หรือแอปของบุคคลนั้นเพิ่มข้อมูลในพื้นที่นี้ได้ คุณจึงเห็นสิ่งที่แชร์

journal.window.facets.experiences.link.shared.list = สิ่งที่คุณแชร์ที่นี่

journal.window.facets.experiences.link.shared.none = ยังไม่มีรายการ

journal.window.facets.experiences.link.title = เชื่อมโยงกับบุคคล

journal.window.facets.experiences.link.unlink = ยกเลิกการเชื่อมโยงกับ { $name }

journal.window.facets.experiences.link.unlink.body = สิ่งที่คุณแชร์กับ { $name } ทั้งหมดจะถูกนำออกจากพื้นที่ของคุณ สำเนาที่บุคคลนั้นมีอยู่แล้วจะยังอยู่กับบุคคลนั้น

journal.window.facets.experiences.load.error = โหลดประสบการณ์ไม่ได้ โหลดใหม่เพื่อลองอีกครั้ง

journal.window.facets.experiences.loading = กำลังโหลดประสบการณ์…

journal.window.facets.experiences.loading.more = กำลังโหลดประสบการณ์ก่อนหน้า…

journal.window.facets.experiences.media.photo.alt = รูปภาพจากช่วงเวลานี้

journal.window.facets.experiences.member.add = เพิ่มบุคคล

journal.window.facets.experiences.member.add.help = บุคคลที่คุณเพิ่มจะเห็นทุกอย่างที่แชร์ไว้แล้วที่นี่

journal.window.facets.experiences.member.can.see = ดูได้

journal.window.facets.experiences.member.can.share = ดูและแชร์ได้

journal.window.facets.experiences.member.heading = ในพื้นที่นี้

journal.window.facets.experiences.member.remove = นำออก

journal.window.facets.experiences.member.remove.body = บุคคลนั้นจะไม่ได้รับประสบการณ์ใหม่หรือที่อัปเดตจากกลุ่มนี้อีก สิ่งที่มีอยู่แล้วจะยังอยู่กับบุคคลนั้น

journal.window.facets.experiences.member.remove.title = นำ { $name } ออกจาก { $group }?

journal.window.facets.experiences.member.you = คุณ

journal.window.facets.experiences.meta.moments.count = { $quantity ->
    *[other] { $count } ช่วงเวลา
}

journal.window.facets.experiences.meta.photos.count = { $quantity ->
    *[other] รูปภาพ { $count } รูป
}

journal.window.facets.experiences.meta.about = เกี่ยวกับ { $names }

journal.window.facets.experiences.meta.with = กับ { $people }

journal.window.facets.experiences.moment.add = เพิ่มช่วงเวลา

journal.window.facets.experiences.moment.from = จาก { $activity }

journal.window.facets.experiences.moment.move.down = ย้ายช่วงเวลาลง

journal.window.facets.experiences.moment.move.up = ย้ายช่วงเวลาขึ้น

journal.window.facets.experiences.moment.photo.attach = แนบ

journal.window.facets.experiences.moment.photo.attached = แนบแล้ว

journal.window.facets.experiences.moment.photos.empty = ไม่มีรูปภาพที่แนบกับกิจกรรมของประสบการณ์นี้

journal.window.facets.experiences.moment.photos.label = รูปภาพในช่วงเวลานี้

journal.window.facets.experiences.moment.remove = นำช่วงเวลาออก

journal.window.facets.experiences.people.account = บัญชี Atmosphere ของคุณ

journal.window.facets.experiences.people.account.none = การแชร์ใช้บัญชี Atmosphere ของคุณ ลงชื่อเข้าใช้จากที่นี่ แล้ว journal ของคุณจะเก็บข้อมูลการลงชื่อเข้าใช้

journal.window.facets.experiences.people.account.renew = ลงชื่อเข้าใช้อีกครั้งภายใน { $date } เพื่อแชร์ต่อ

journal.window.facets.experiences.people.account.signed = ลงชื่อเข้าใช้เป็น { $handle } แล้ว

journal.window.facets.experiences.people.account.signin = ลงชื่อเข้าใช้ด้วย Atmosphere

journal.window.facets.experiences.people.account.signout = ลงชื่อออก

journal.window.facets.experiences.people.detail.placeholder = เลือกบุคคลหรือกลุ่มเพื่อดูสิ่งที่คุณแชร์ด้วย

journal.window.facets.experiences.people.empty.detail = เมื่อคุณเชื่อมโยงกับใครสักคนหรือสร้างกลุ่ม สิ่งที่คุณแชร์กับคนเหล่านั้นจะแสดงที่นี่

journal.window.facets.experiences.people.empty.groups = ยังไม่มีกลุ่ม

journal.window.facets.experiences.people.empty.people = ยังไม่ได้เชื่อมโยงกับใคร

journal.window.facets.experiences.people.groups = กลุ่ม

journal.window.facets.experiences.people.join.invite = เข้าร่วมจากคำเชิญ

journal.window.facets.experiences.people.link.person = เชื่อมโยงกับบุคคล

journal.window.facets.experiences.people.people = ผู้คน

journal.window.facets.experiences.people.row.invited = เชิญเมื่อ { $date }

journal.window.facets.experiences.people.start.group = สร้างกลุ่ม

journal.window.facets.experiences.people.unbuilt = รุ่นนี้ยังไม่มีผู้คนและกลุ่ม

journal.window.facets.experiences.preview.made.from = สร้างจาก

journal.window.facets.experiences.preview.parts = { $quantity ->
    *[other] { $count } ช่วง
}

journal.window.facets.experiences.preview.with = กับ { $names }

journal.window.facets.experiences.prov.parts.hide = { $quantity ->
    *[other] ซ่อนช่วงของกิจกรรม
}

journal.window.facets.experiences.prov.parts.show = { $quantity ->
    *[other] แสดง { $count } ช่วงของกิจกรรม
}

journal.window.facets.experiences.provenance.helper = เปิดกิจกรรมเพื่อดูรายละเอียดทั้งหมด หรือไปยังช่วงข้อความถอดเสียงโดยตรง

journal.window.facets.experiences.provenance.summary = { $quantity ->
    *[other] อ้างอิงจากกิจกรรม { $count } รายการ
}

journal.window.facets.experiences.receipt.copied = คัดลอกลิงก์แล้ว

journal.window.facets.experiences.receipt.linked = เชื่อมโยงกับ { $name } แล้ว ส่งลิงก์ให้บุคคลนั้นเพื่อให้พบสิ่งที่คุณแชร์

journal.window.facets.experiences.receipt.photos.omitted = { $count ->
    *[other] แชร์กับ { $name } แล้ว โดยเว้นรูปภาพที่คุณเลือกไว้ { $count } รูป
}

journal.window.facets.experiences.receipt.saved = บันทึกแล้ว { $name } จะได้รับเวอร์ชันใหม่

journal.window.facets.experiences.receipt.shared = แชร์กับ { $name } แล้ว เมื่อประสบการณ์นี้เปลี่ยนแปลง สำเนาของผู้รับจะอัปเดตด้วย

journal.window.facets.experiences.receipt.unshared = เลิกแชร์กับ { $name } แล้ว

journal.window.facets.experiences.received.empty.body = เมื่อบุคคลที่คุณเชื่อมโยงด้วยแชร์ประสบการณ์ รายการจะปรากฏที่นี่พร้อมชื่อผู้แชร์

journal.window.facets.experiences.received.empty.heading = ยังไม่มีรายการที่แชร์กับคุณ

journal.window.facets.experiences.received.footer = { $name } แชร์รายการนี้ รายการจะอัปเดตเมื่อผู้แชร์แก้ไข

journal.window.facets.experiences.received.from.group = ใน { $group }

journal.window.facets.experiences.received.lost = คุณไม่ได้อยู่ในพื้นที่ของ { $name } แล้ว สิ่งที่คุณได้รับก่อนหน้านี้ยังอยู่ที่นี่

journal.window.facets.experiences.received.made.from.help = { $name } แชร์เฉพาะเวลาที่รายการเหล่านี้เกิดขึ้น โดยไม่แชร์เนื้อหา

journal.window.facets.experiences.received.no.reshare = แชร์ต่อจาก journal ของคุณไม่ได้สำหรับประสบการณ์ที่ผู้อื่นแชร์กับคุณ

journal.window.facets.experiences.received.private = รายการนี้จะไม่รวมอยู่ในประสบการณ์ของคุณเอง

journal.window.facets.experiences.received.unbuilt = รุ่นนี้ยังไม่มีประสบการณ์ที่แชร์กับคุณ

journal.window.facets.experiences.review.activities = { $quantity ->
    *[other] กิจกรรม { $count } รายการ
}

journal.window.facets.experiences.scope.activities = { $quantity ->
    *[other] ชื่อกิจกรรมพร้อมเวลา { $count } รายการ
}

journal.window.facets.experiences.scope.all = ทุก facet

journal.window.facets.experiences.scope.facet = กำลังแสดง { $facet_name }

journal.window.facets.experiences.scope.moments = { $quantity ->
    *[other] { $count } ช่วงเวลา
}

journal.window.facets.experiences.scope.people = { $quantity ->
    *[other] { $count } คน
}

journal.window.facets.experiences.scope.photos = { $quantity ->
    *[other] รูปภาพ { $count } รูป
}

journal.window.facets.experiences.scope.places = { $quantity ->
    *[other] สถานที่ { $count } แห่ง
}

journal.window.facets.experiences.shared.action.another = แชร์กับคนอื่น

journal.window.facets.experiences.shared.action.change = เปลี่ยน

journal.window.facets.experiences.shared.action.review = ตรวจทาน

journal.window.facets.experiences.shared.action.unshare = เลิกแชร์

journal.window.facets.experiences.shared.heading = แชร์กับ

journal.window.facets.experiences.shared.left.out = { $quantity ->
    *[other] เว้นไว้ { $count } รายการ
}

journal.window.facets.experiences.shared.state.ok = เป็นปัจจุบัน

journal.window.facets.experiences.shared.state.review = รอให้คุณตรวจทาน

journal.window.facets.experiences.shared.state.review.body = บางส่วนของประสบการณ์นี้กำลังรออยู่: { $parts } จะไม่ส่งส่วนนั้นให้ { $name } จนกว่าคุณจะตรวจทาน

journal.window.facets.experiences.shared.state.signin = ลงชื่อเข้าใช้อีกครั้ง

journal.window.facets.experiences.shared.state.signin.body = ลงชื่อเข้าใช้บัญชี Atmosphere ที่คุณใช้เชื่อมโยงนี้ เพื่อให้การแชร์เสร็จ

journal.window.facets.experiences.shared.state.updating = กำลังอัปเดต

journal.window.facets.experiences.shared.state.updating.body = journal ของคุณกำลังเขียนบางส่วนของประสบการณ์นี้ใหม่ { $name } จะได้รับเวอร์ชันใหม่เมื่อเสร็จ

journal.window.facets.experiences.shared.state.waiting = รอส่ง

journal.window.facets.experiences.shared.state.waiting.body = บันทึกตัวเลือกของคุณแล้ว journal ของคุณจะลองอีกครั้ง

journal.window.facets.experiences.shared.tier.full = ภาพรวม ช่วงเวลา รูปภาพ และกิจกรรม

journal.window.facets.experiences.shared.tier.moments = ภาพรวม ช่วงเวลา และรูปภาพ

journal.window.facets.experiences.shared.tier.overview = เฉพาะภาพรวม

journal.window.facets.experiences.sheet.act.goes = ส่งให้ { $name }

journal.window.facets.experiences.sheet.act.goes.heading = ชื่อกิจกรรม "{ $title }"

journal.window.facets.experiences.sheet.act.goes.parts = { $quantity ->
    *[other] เวลาเริ่มและเวลาสิ้นสุดของแต่ละช่วงจากทั้งหมด { $count } ช่วง
}

journal.window.facets.experiences.sheet.act.goes.times = เวลาที่กิจกรรมเกิดขึ้น { $time }

journal.window.facets.experiences.sheet.act.hide = ซ่อนข้อมูลที่จะส่ง

journal.window.facets.experiences.sheet.act.show = แสดงข้อมูลที่จะส่ง

journal.window.facets.experiences.sheet.act.stays = อยู่ใน journal ของคุณ

journal.window.facets.experiences.sheet.action.retry = ลองอีกครั้ง

journal.window.facets.experiences.sheet.custody = รายการนี้จะส่งจาก journal ของคุณไปยังบัญชี Atmosphere ของคุณ ในพื้นที่สำหรับคนที่คุณให้สิทธิ์เข้าถึง sol pbc จะไม่เห็นข้อมูลนี้

journal.window.facets.experiences.sheet.custody.hosts = พื้นที่ไม่มีการเข้ารหัสแบบต้นทางถึงปลายทาง ผู้ที่ดูแลโฮสต์ของบัญชี Atmosphere ของคุณและโฮสต์ของคนที่คุณแชร์ด้วยอ่านข้อมูลที่เก็บไว้ที่นั่นได้ เช่นเดียวกับที่อ่านโพสต์ของคุณได้

journal.window.facets.experiences.sheet.custody.more = วิธีการทำงาน

journal.window.facets.experiences.sheet.custody.signed = journal ของคุณเขียนรายการข้อมูลเองโดยลงชื่อเข้าใช้เป็นคุณ ไม่มีข้อมูลผ่าน sol pbc ระหว่างทาง

journal.window.facets.experiences.sheet.custody.unshare = เมื่อเลิกแชร์ รายการข้อมูลจะถูกนำออกจากพื้นที่ และแอปของผู้รับจะนำออกในการตรวจสอบครั้งถัดไป สำเนาที่ผู้รับมีอยู่แล้วอาจยังอยู่กับผู้รับ

journal.window.facets.experiences.sheet.edit.words = ต้องการใช้ข้อความอื่นไหม? { $edit_start }แก้ไขประสบการณ์{ $edit_end } การเปลี่ยนแปลงจะส่งถึงทุกคนที่ได้รับการแชร์

journal.window.facets.experiences.sheet.error.send = ยืนยันไม่ได้ว่าการเปลี่ยนแปลงส่งถึงบัญชี Atmosphere ของคุณแล้วหรือไม่ ตัวเลือกของคุณยังอยู่ที่นี่ ลองอีกครั้ง

journal.window.facets.experiences.sheet.group.activities = กิจกรรม

journal.window.facets.experiences.sheet.group.members = { $quantity ->
    *[other] { $count } คน
}

journal.window.facets.experiences.sheet.group.moments = ช่วงเวลา

journal.window.facets.experiences.sheet.group.about = เกี่ยวกับ

journal.window.facets.experiences.sheet.group.people = ผู้คน

journal.window.facets.experiences.sheet.group.photos = รูปภาพ

journal.window.facets.experiences.sheet.group.places = สถานที่

journal.window.facets.experiences.sheet.named = ยังมีชื่อ { $first } ใน { $where }

journal.window.facets.experiences.sheet.named.fix.activity = หากต้องการกันชื่อนี้ออกจากกิจกรรม ให้เว้นกิจกรรมนั้นไว้

journal.window.facets.experiences.sheet.named.fix.words = หากต้องการเปลี่ยนข้อความ ให้แก้ไขประสบการณ์

journal.window.facets.experiences.sheet.pane.choose = เลือก

journal.window.facets.experiences.sheet.pane.preview = ตัวอย่าง

journal.window.facets.experiences.sheet.photo.help = ส่งรูปภาพโดยไม่รวมข้อมูลตำแหน่งหรือรายละเอียดกล้อง

journal.window.facets.experiences.sheet.place.help = ส่งเฉพาะชื่อสถานที่ โดยไม่ส่งจุดบนแผนที่

journal.window.facets.experiences.sheet.preview = สิ่งที่ { $name } จะเห็น

journal.window.facets.experiences.sheet.preview.help = นี่คือสิ่งที่จะส่งให้ { $name } รวมถึงรายละเอียดในรายการข้อมูลด้านล่าง เช่น ชื่อเต็ม เวลาที่แน่ชัด และเขตเวลาของคุณ แอปของผู้รับจะกำหนดวิธีแสดงผล

journal.window.facets.experiences.sheet.preview.none = สิ่งที่ผู้รับจะเห็น

journal.window.facets.experiences.sheet.preview.record = ดูรายการข้อมูลโดยตรง

journal.window.facets.experiences.sheet.review.heading = รอคุณตรวจทาน

journal.window.facets.experiences.sheet.review.help = เลือกสิ่งที่จะแชร์กับ { $name } รายการที่ไม่เลือกจะเว้นไว้

journal.window.facets.experiences.sheet.scope = ข้อมูลที่จะส่งให้ { $name }: ชื่อเรื่อง สรุป เวลาที่เกิดขึ้น และ { $parts }

journal.window.facets.experiences.sheet.scope.left = { $quantity ->
    *[other] เว้นไว้ { $count } รายการ
}

journal.window.facets.experiences.sheet.scope.only = ข้อมูลที่จะส่งให้ { $name }: ชื่อเรื่อง สรุป และเวลาที่เกิดขึ้น

journal.window.facets.experiences.sheet.signin.action = ลงชื่อเข้าใช้ด้วย Atmosphere

journal.window.facets.experiences.sheet.signin.body = ลงชื่อเข้าใช้ด้วยบัญชี Bluesky หรือบัญชี Atmosphere ที่เข้ากันได้เพื่อแชร์ประสบการณ์ journal ของคุณจะลงชื่อเข้าใช้โดยตรงและเก็บข้อมูลการลงชื่อเข้าใช้

journal.window.facets.experiences.sheet.signin.heading = ลงชื่อเข้าใช้เพื่อแชร์

journal.window.facets.experiences.sheet.submit = แชร์กับ { $name }

journal.window.facets.experiences.sheet.submit.none = แชร์

journal.window.facets.experiences.sheet.submit.update = บันทึกสำหรับ { $name }

journal.window.facets.experiences.sheet.them = ผู้รับ

journal.window.facets.experiences.sheet.tier = แชร์ส่วนไหนบ้าง

journal.window.facets.experiences.sheet.tier.full = ภาพรวม ช่วงเวลา รูปภาพ และกิจกรรม

journal.window.facets.experiences.sheet.tier.full.help.times = เพิ่มกิจกรรมที่เป็นที่มา โดยส่งชื่อกิจกรรมและเวลาเริ่มและเวลาสิ้นสุดของแต่ละกิจกรรมและแต่ละช่วง เนื้อหาจะยังอยู่ใน journal ของคุณ

journal.window.facets.experiences.sheet.tier.moments = ภาพรวม ช่วงเวลา และรูปภาพ

journal.window.facets.experiences.sheet.tier.moments.help = เพิ่มแต่ละช่วงเวลาและรูปภาพที่คุณเลือกไว้สำหรับช่วงนั้น

journal.window.facets.experiences.sheet.tier.overview = เฉพาะภาพรวม

journal.window.facets.experiences.sheet.tier.overview.help = ชื่อเรื่อง สรุป เวลาที่เกิดขึ้น รวมถึงผู้คนและสถานที่ที่คุณเลือกไว้

journal.window.facets.experiences.sheet.title = แชร์ประสบการณ์นี้

journal.window.facets.experiences.sheet.validation.pick = เลือกผู้รับก่อน

journal.window.facets.experiences.sheet.whats.in = ข้อมูลที่จะรวม

journal.window.facets.experiences.sheet.whats.in.help = รายการที่คุณเว้นไว้จะไม่ถูกส่ง แม้ประสบการณ์นี้จะอัปเดต

journal.window.facets.experiences.sheet.with = กับ

journal.window.facets.experiences.sheet.with.already = แชร์แล้ว

journal.window.facets.experiences.sheet.with.empty = คุณยังไม่ได้เชื่อมโยงกับใคร เชื่อมโยงกับบุคคลหรือสร้างกลุ่ม แล้วแชร์กับผู้รับที่นี่

journal.window.facets.experiences.sheet.with.link = เชื่อมโยงกับบุคคล

journal.window.facets.experiences.sheet.with.unbuilt = รุ่นนี้ยังเชื่อมโยงกับบุคคลและกลุ่มไม่ได้ คุณยังเลือกสิ่งที่จะส่งและดูตัวอย่างได้

journal.window.facets.experiences.signin.failed = ลงชื่อเข้าใช้ไม่สำเร็จ ลองอีกครั้งหรือตรวจสอบแฮนเดิลหรือโฮสต์ของคุณ

journal.window.facets.experiences.signin.open = เปิดหน้าลงชื่อเข้าใช้อีกครั้ง

journal.window.facets.experiences.signin.paste.body = หากเบราว์เซอร์อยู่บนคอมพิวเตอร์อีกเครื่อง ให้คัดลอกที่อยู่สุดท้ายหลังจากลงชื่อเข้าใช้ แม้หน้านั้นจะโหลดไม่ได้ แล้วนำมาวางที่นี่

journal.window.facets.experiences.signin.paste.label = ที่อยู่ที่ระบบส่งคุณกลับไป

journal.window.facets.experiences.signin.paste.more = เบราว์เซอร์ของคุณอยู่บนคอมพิวเตอร์อีกเครื่องใช่ไหม?

journal.window.facets.experiences.signin.paste.submit = ลงชื่อเข้าใช้ให้เสร็จ

journal.window.facets.experiences.signin.waiting = ลงชื่อเข้าใช้ให้เสร็จในหน้าที่เปิดขึ้น หน้าจอนี้จะดำเนินการต่อเองเมื่อคุณเสร็จ

journal.window.facets.experiences.signin.where.help = ไม่บังคับ เว้นว่างไว้เพื่อลงชื่อเข้าใช้ที่ { $default_host } หรือป้อนแฮนเดิลหรือที่อยู่เซิร์ฟเวอร์ส่วนตัวของคุณ

journal.window.facets.experiences.signin.where.label = แฮนเดิลหรือเซิร์ฟเวอร์ของคุณ

journal.window.facets.experiences.social.error = เชื่อมต่อกับบัญชี Atmosphere ของคุณไม่ได้ ลองอีกครั้งในอีกสักครู่

journal.window.facets.experiences.source.unknown = แหล่งข้อมูลที่ไม่ทราบ

journal.window.facets.experiences.tab.people = ผู้คนและกลุ่ม

journal.window.facets.experiences.tab.received = แชร์กับคุณ

journal.window.facets.experiences.tab.yours = ของคุณ

journal.window.facets.experiences.tip.body = ประสบการณ์รวมกิจกรรมหนึ่งรายการขึ้นไปจากบทสนทนา การออกไปข้างนอก หรือช่วงทำงานที่สำคัญ กิจกรรมอื่นยังอยู่ในหน้ากิจกรรม หรือคุณจะจัดกลุ่มเป็นประสบการณ์เองก็ได้

journal.window.facets.experiences.tip.dismiss = เข้าใจแล้ว

journal.window.facets.experiences.tip.heading = ประสบการณ์คืออะไร

journal.window.facets.experiences.tip.schematic.activities = กิจกรรม (แต่ละช่วงเวลาใน facet เดียว)

journal.window.facets.experiences.tip.schematic.ex1 = 17:40 · ไปซื้อของ

journal.window.facets.experiences.tip.schematic.ex2 = 19:15 · คุยกันระหว่างมื้อเย็น

journal.window.facets.experiences.tip.schematic.ex3 = 19:20 · ถ่ายรูปโต๊ะอาหาร

journal.window.facets.experiences.tip.schematic.exp.meta = 2 ช่วงเวลา · รูปภาพ 1 รูป

journal.window.facets.experiences.tip.schematic.exp.title = มื้อเย็นกับเพื่อนบ้าน

journal.window.facets.experiences.tip.schematic.experience = ประสบการณ์

journal.window.facets.experiences.unhide.error = เลิกซ่อนประสบการณ์นี้ไม่ได้ ไม่มีการเปลี่ยนแปลง

journal.window.facets.experiences.unshare.body = รายการจะถูกนำออกจากพื้นที่ของคุณ และแอปของผู้รับจะนำออกในการตรวจสอบครั้งถัดไป สำเนาที่ผู้รับมีอยู่แล้วอาจยังอยู่กับผู้รับ

journal.window.facets.experiences.unshare.confirm = เลิกแชร์

journal.window.facets.experiences.unshare.keep = แชร์ต่อไป

journal.window.facets.experiences.unshare.title = เลิกแชร์กับ { $name }?

journal.window.facets.experiences.updating.create = กำลังเขียนฉบับร่างแรกจากกิจกรรมที่คุณเลือก

journal.window.facets.experiences.updating.plain = กำลังอัปเดตประสบการณ์นี้จากกิจกรรมในนั้น

journal.window.facets.experiences.updating.with.holds = กำลังอัปเดตส่วนที่ยังไม่ได้แก้ไขจากกิจกรรมในนั้น สิ่งที่คุณแก้ไขจะคงอยู่ตราบใดที่กิจกรรมเหล่านั้นยังอยู่

journal.window.facets.experiences.where.activity = กิจกรรม

journal.window.facets.experiences.where.moment = ช่วงเวลา

journal.window.facets.experiences.where.summary = สรุป

journal.window.facets.experiences.where.title = ชื่อเรื่อง

journal.window.location.day.area.unnamed = ไม่มีเมืองที่มีชื่ออยู่ใกล้เคียง ({ $area })

journal.window.location.day.checkin = เช็คอิน { $location } โพสต์เมื่อ { $time }

journal.window.location.day.empty = เก็บข้อมูลตำแหน่งไว้แล้ว แต่ระบุชื่อสถานที่จากค่าที่วัดได้ไม่ได้

journal.window.location.day.heading = ตำแหน่ง { $date }

journal.window.location.day.instant = เวลา { $time }

journal.window.location.day.moment = { $date } เวลา { $clock }

journal.window.location.day.nearby.list = ใกล้ { $leading } และ { $last }

journal.window.location.day.place.context = { $specific }; { $broader }

journal.window.location.day.place.inside = ที่ { $place } ใน { $inside }

journal.window.location.day.place.named = ที่ { $owner_name } (สถานที่ที่คุณตั้งชื่อ); { $location }

journal.window.location.day.readings.area = { $quantity ->
    *[other] ค่าที่วัดได้ { $area }, { $when }: { $count } ค่าจาก { $device }
}

journal.window.location.day.readings.area.approximate = { $quantity ->
    *[other] ค่าที่วัดได้ { $area }, { $when }: ค่าที่วัดได้โดยประมาณ { $count } ค่าจาก { $device }
}

journal.window.location.day.readings.unlocated = { $quantity ->
    *[other] ค่าที่วัดได้ { $when }: { $count } ค่าจาก { $device }
}

journal.window.location.day.readings.unlocated.approximate = { $quantity ->
    *[other] ค่าที่วัดได้ { $when }: ค่าที่วัดได้โดยประมาณ { $count } ค่าจาก { $device }
}

journal.window.location.day.stay = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้ { $count } ค่าจาก { $device } { $location }: ค่าแรกเมื่อ { $first } ค่าสุดท้ายเมื่อ { $last }

journal.window.location.day.visit = การแวะที่ { $device } รายงาน { $location }: { $arrival }, { $departure }

journal.window.map.accessible.name.edit.this.place = แก้ไขสถานที่นี้

journal.window.map.accessible.name.location.accuracy = ความแม่นยำของตำแหน่ง

journal.window.map.accessible.name.map = แผนที่

journal.window.map.accessible.name.map.of.the.records.listed.here = แผนที่แสดงรายการข้อมูลที่ระบุไว้ที่นี่ พร้อมเมืองและเส้นเขตแดน

journal.window.map.accessible.name.more.of.your.location = ข้อมูลตำแหน่งเพิ่มเติมของคุณ

journal.window.map.accessible.name.other.weeks.and.this.month = สัปดาห์อื่นและเดือนนี้

journal.window.map.accessible.name.the.day.in.order = เหตุการณ์ตามลำดับของวัน

journal.window.map.accessible.name.the.stops.across.the.day.shown = จุดแวะระหว่างวัน แสดงในรายการด้านล่าง

journal.window.map.accessible.name.visits.and.stays.across.the.day = การแวะและจุดที่แวะพักระหว่างวัน

journal.window.map.accessible.name.zoom = ซูม

journal.window.map.accessible.name.zoom.in = ซูมเข้า

journal.window.map.accessible.name.zoom.out = ซูมออก

journal.window.map.accuracy.download.button = ดาวน์โหลด { $size }

journal.window.map.accuracy.download.explanation = ขนาด{ $slot1 }{ $size }{ $slot2 }จาก { $slot3 } ทุกคนดาวน์โหลดไฟล์เดียวกัน การดาวน์โหลดจึงไม่บอกว่าคุณเคยไปที่ไหน ระบบค้นหาชื่อบนคอมพิวเตอร์ของคุณ

journal.window.map.accuracy.download.progress = กำลังดาวน์โหลดข้อมูลความแม่นยำของตำแหน่ง:{ $slot1 }{ $received }{ $slot2 }จาก{ $slot3 }{ $total } คุณใช้ journal ต่อได้ระหว่างดาวน์โหลด

journal.window.map.accuracy.explanation.names = การแวะที่โทรศัพท์ของคุณรายงานจะตั้งชื่อตามสถานที่ในขอบเขตความคลาดเคลื่อนของโทรศัพท์ เช่น "ใกล้ { $slot1 }"

journal.window.map.accuracy.explanation.outlines = การแวะที่โทรศัพท์ของคุณรายงานจะตั้งชื่อตามอาคาร สวนสาธารณะ หรือวิทยาเขตที่อยู่ และตามสถานที่ในขอบเขตความคลาดเคลื่อนของโทรศัพท์ เช่น "ที่ { $slot1 }" หรือ "ใกล้ { $slot2 }"

journal.window.map.accuracy.offered.names = เมื่อใช้ความแม่นยำของตำแหน่ง การแวะที่โทรศัพท์ของคุณรายงานจะตั้งชื่อตามสถานที่ในขอบเขตความคลาดเคลื่อนของโทรศัพท์ เช่น "ใกล้ { $slot1 }"

journal.window.map.accuracy.offered.outlines = เมื่อใช้ความแม่นยำของตำแหน่ง การแวะที่โทรศัพท์ของคุณรายงานจะตั้งชื่อตามอาคาร สวนสาธารณะ หรือวิทยาเขตที่อยู่ และตามสถานที่ในขอบเขตความคลาดเคลื่อนของโทรศัพท์ เช่น "ที่ { $slot1 }" หรือ "ใกล้ { $slot2 }"

journal.window.map.accuracy.remove.effect = เพิ่มพื้นที่ว่าง { $storage } ชื่อจะกลับไปใช้ชื่อเมืองใกล้เคียง

journal.window.map.accuracy.status.verification.unavailable = ตรวจสอบชุดข้อมูลความแม่นยำที่ติดตั้งไว้ไม่ได้

journal.window.map.accuracy.storage.insufficient = พื้นที่ว่างไม่พอ ความแม่นยำของตำแหน่งต้องใช้พื้นที่ว่าง { $required_storage } และพื้นที่เผื่ออีกเล็กน้อย

journal.window.map.accuracy.update.available = เปิดความแม่นยำของตำแหน่งอยู่ มีข้อมูลรุ่นใหม่ให้ดาวน์โหลดจาก updates.solstone.app ขนาด { $size }

journal.window.map.area.label.at.place = ที่{ $slot1 }{ $name }

journal.window.map.area.label.inside = ใน{ $slot1 }{ $place }

journal.window.map.area.label.inside.qualified = ใน{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near = ใกล้{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near.place = ใกล้{ $slot1 }{ $name }

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = สถานที่ที่ไม่มีเมืองที่มีชื่ออยู่ใกล้เคียง

journal.window.map.attribution.base = เมืองจาก { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · เส้นเขตแดนจาก Natural Earth

journal.window.map.attribution.outlines = เมืองจาก { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · เส้นเขตแดนจาก Natural Earth · สถานที่และเส้นขอบเขตจาก { $overture_start }Overture Maps{ $overture_end }

journal.window.map.attribution.places = เมืองจาก { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · เส้นเขตแดนจาก Natural Earth · สถานที่จาก { $overture_start }Overture Maps{ $overture_end }

journal.window.map.button.label.clear = ล้าง

journal.window.map.button.label.download.again = ดาวน์โหลดอีกครั้ง

journal.window.map.button.label.fit = ปรับให้พอดี

journal.window.map.button.label.remove.location.accuracy = นำความแม่นยำของตำแหน่งออก

journal.window.map.button.label.save = บันทึก

journal.window.map.button.label.show.on.the.map = แสดงบนแผนที่

journal.window.map.button.label.update = อัปเดต

journal.window.map.calendar.day.name = { $state ->
     [stops] { $date }, มีจุดแวะ
     [elsewhere] { $date }, มีจุดแวะที่อื่น: { $places }
     [no-stops] { $date }, ไม่มีจุดแวะ
     [no-location] { $date }, ไม่ได้เก็บข้อมูลตำแหน่ง
     [unreadable] { $date }, อ่านข้อมูลตำแหน่งไม่ได้
     [kept] { $date }, เก็บข้อมูลตำแหน่งไว้แล้ว
    *[unknown] { $date }, { $state_label }
}

journal.window.map.calendar.day.name.selected = { $state ->
     [stops] { $date }, มีจุดแวะ, มีจุดแวะในพื้นที่ที่เลือก
     [elsewhere] { $date }, มีจุดแวะที่อื่น: { $places }, มีจุดแวะในพื้นที่ที่เลือก
     [no-stops] { $date }, ไม่มีจุดแวะ, มีจุดแวะในพื้นที่ที่เลือก
     [no-location] { $date }, ไม่ได้เก็บข้อมูลตำแหน่ง, มีจุดแวะในพื้นที่ที่เลือก
     [unreadable] { $date }, อ่านข้อมูลตำแหน่งไม่ได้, มีจุดแวะในพื้นที่ที่เลือก
     [kept] { $date }, เก็บข้อมูลตำแหน่งไว้แล้ว, มีจุดแวะในพื้นที่ที่เลือก
    *[unknown] { $date }, { $state_label }, มีจุดแวะในพื้นที่ที่เลือก
}

journal.window.map.calendar.group.accessible.name = วันที่ในเดือน{ $slot1 }{ $month } ใช้ปุ่มลูกศรเพื่อเลื่อนไปวันอื่น

journal.window.map.calendar.location.kept = เก็บข้อมูลตำแหน่งไว้แล้ว

journal.window.map.calendar.location.none = ไม่ได้เก็บข้อมูลตำแหน่ง

journal.window.map.calendar.stops.elsewhere = มีจุดแวะที่อื่น

journal.window.map.calendar.stops.here = มีจุดแวะที่นี่

journal.window.map.calendar.stops.none = ไม่มีจุดแวะ

journal.window.map.count.area = { $quantity ->
    *[other] { $count } พื้นที่
}

journal.window.map.count.day = { $quantity ->
    *[other] { $count } วัน
}

journal.window.map.count.night = { $quantity ->
    *[other] { $count } คืน
}

journal.window.map.count.reading = { $quantity ->
    *[other] ค่าที่วัดได้ { $count } ค่า
}

journal.window.map.count.spot = { $quantity ->
   *[other] { $count } จุด
}

journal.window.map.count.visit = { $quantity ->
    *[other] แวะ { $count } ครั้ง
}

journal.window.map.date.long = { $weekday }{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.map.date.short = { $day }{ $slot1 }{ $month }

journal.window.map.date.short.weekday = { $weekday }{ $slot1 }{ $date }

journal.window.map.date.short.weekday.comma = { $weekday }{ $slot1 }{ $date }

journal.window.map.date.short.year = { $day }{ $slot1 }{ $month }{ $slot2 }{ $year }
journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $first }{ $slot1 }ถึง{ $slot2 }{ $last }

journal.window.map.day.location.none = journal ของคุณไม่มีข้อมูลตำแหน่งของ{ $date } การระบุตำแหน่งอาจพักอยู่หรือปิดอยู่ หรือโทรศัพท์อาจเชื่อมต่อกับ journal ของคุณไม่ได้ journal ของคุณระบุไม่ได้ว่าเป็นกรณีใด

journal.window.map.device.android.phone = โทรศัพท์ { $slot1 }

journal.window.map.device.android.tablet = แท็บเล็ต { $slot1 }

journal.window.map.device.detail.tier.balanced = ระดับรายละเอียดในแอป solstone: { $level_start }สถานที่ + การเดินทาง{ $level_end }

journal.window.map.device.detail.tier.full = ระดับรายละเอียดในแอป solstone: { $level_start }ภาพรวมทั้งหมด{ $level_end }

journal.window.map.device.detail.tier.light = ระดับรายละเอียดในแอป solstone: { $level_start }เฉพาะสถานที่{ $level_end }

journal.window.map.device.from = จาก{ $slot1 }{ $device }

journal.window.map.device.from.android.phone = จากโทรศัพท์ android ของคุณ

journal.window.map.device.from.android.phone.named = จากโทรศัพท์ android ของคุณ ({ $device_name })

journal.window.map.device.from.android.tablet = จากแท็บเล็ต android ของคุณ

journal.window.map.device.from.android.tablet.named = จากแท็บเล็ต android ของคุณ ({ $device_name })

journal.window.map.device.from.checkin = { $quantity ->
       *[other] จากเช็คอินของคุณ
    }

journal.window.map.device.from.ipad = จาก ipad ของคุณ

journal.window.map.device.from.ipad.named = จาก ipad ของคุณ ({ $device_name })

journal.window.map.device.from.iphone = จาก iphone ของคุณ

journal.window.map.device.from.iphone.named = จาก iphone ของคุณ ({ $device_name })

journal.window.map.device.from.phone = จากโทรศัพท์ของคุณ

journal.window.map.device.from.phone.named = จากโทรศัพท์ของคุณ ({ $device_name })

journal.window.map.device.from.photo = { $quantity ->
       *[other] จากรูปภาพของคุณ
    }

journal.window.map.device.from.tablet = จากแท็บเล็ตของคุณ

journal.window.map.device.from.tablet.named = จากแท็บเล็ตของคุณ ({ $device_name })

journal.window.map.device.from.watch = จากนาฬิกาของคุณ

journal.window.map.device.from.watch.named = จากนาฬิกาของคุณ ({ $device_name })

journal.window.map.device.interrupted.android.phone = { $quantity ->
    *[other] โทรศัพท์ android ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ { $count } ครั้งในวันนั้น
}

journal.window.map.device.interrupted.android.phone.twice = โทรศัพท์ android ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ 2 ครั้งในวันนั้น

journal.window.map.device.interrupted.android.tablet = { $quantity ->
    *[other] แท็บเล็ต android ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ { $count } ครั้งในวันนั้น
}

journal.window.map.device.interrupted.android.tablet.twice = แท็บเล็ต android ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ 2 ครั้งในวันนั้น

journal.window.map.device.interrupted.ipad = { $quantity ->
    *[other] ipad ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ { $count } ครั้งในวันนั้น
}

journal.window.map.device.interrupted.ipad.twice = ipad ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ 2 ครั้งในวันนั้น

journal.window.map.device.interrupted.iphone = { $quantity ->
    *[other] iphone ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ { $count } ครั้งในวันนั้น
}

journal.window.map.device.interrupted.iphone.twice = iphone ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ 2 ครั้งในวันนั้น

journal.window.map.device.interrupted.phone = { $quantity ->
    *[other] โทรศัพท์ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ { $count } ครั้งในวันนั้น
}

journal.window.map.device.interrupted.phone.twice = โทรศัพท์ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ 2 ครั้งในวันนั้น

journal.window.map.device.interrupted.tablet = { $quantity ->
    *[other] แท็บเล็ตของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ { $count } ครั้งในวันนั้น
}

journal.window.map.device.interrupted.tablet.twice = แท็บเล็ตของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ 2 ครั้งในวันนั้น

journal.window.map.device.interrupted.unknown = { $quantity ->
    *[other] { $device } ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ { $count } ครั้งในวันนั้น
}

journal.window.map.device.interrupted.unknown.twice = { $device } ของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ 2 ครั้งในวันนั้น

journal.window.map.device.interrupted.watch = { $quantity ->
    *[other] นาฬิกาของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ { $count } ครั้งในวันนั้น
}

journal.window.map.device.interrupted.watch.twice = นาฬิกาของคุณรายงานว่าการระบุตำแหน่งถูกขัดจังหวะ 2 ครั้งในวันนั้น

journal.window.map.device.phone = โทรศัพท์

journal.window.map.device.possessive = { $device }{ $slot1 }ของคุณ

journal.window.map.device.possessive.named = { $device }{ $slot1 }ของคุณ{ $slot2 }({ $name })

journal.window.map.device.precision.off = ปิดตำแหน่งที่ตั้งจริงสำหรับ solstone บน { $device } ของคุณ ข้อมูลที่วัดได้จึงระบุชื่อเมืองโดยไม่ระบุอาคาร

journal.window.map.device.precision.off.android.phone = ปิดตำแหน่งที่ตั้งจริงสำหรับ solstone บนโทรศัพท์ android ของคุณ ข้อมูลที่วัดได้จึงระบุชื่อเมืองโดยไม่ระบุอาคาร

journal.window.map.device.precision.off.android.tablet = ปิดตำแหน่งที่ตั้งจริงสำหรับ solstone บนแท็บเล็ต android ของคุณ ข้อมูลที่วัดได้จึงระบุชื่อเมืองโดยไม่ระบุอาคาร

journal.window.map.device.precision.off.ipad = ปิดตำแหน่งที่ตั้งจริงสำหรับ solstone บน ipad ของคุณ ข้อมูลที่วัดได้จึงระบุชื่อเมืองโดยไม่ระบุอาคาร

journal.window.map.device.precision.off.iphone = ปิดตำแหน่งที่ตั้งจริงสำหรับ solstone บน iphone ของคุณ ข้อมูลที่วัดได้จึงระบุชื่อเมืองโดยไม่ระบุอาคาร

journal.window.map.device.precision.off.phone = ปิดตำแหน่งที่ตั้งจริงสำหรับ solstone บนโทรศัพท์ของคุณ ข้อมูลที่วัดได้จึงระบุชื่อเมืองโดยไม่ระบุอาคาร

journal.window.map.device.precision.off.tablet = ปิดตำแหน่งที่ตั้งจริงสำหรับ solstone บนแท็บเล็ตของคุณ ข้อมูลที่วัดได้จึงระบุชื่อเมืองโดยไม่ระบุอาคาร

journal.window.map.device.precision.off.watch = ปิดตำแหน่งที่ตั้งจริงสำหรับ solstone บนนาฬิกาของคุณ ข้อมูลที่วัดได้จึงระบุชื่อเมืองโดยไม่ระบุอาคาร

journal.window.map.device.stay.android.phone = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จากโทรศัพท์ android ของคุณ

journal.window.map.device.stay.android.phone.named = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จากโทรศัพท์ android ของคุณ ({ $device_name })

journal.window.map.device.stay.android.tablet = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จากแท็บเล็ต android ของคุณ

journal.window.map.device.stay.android.tablet.named = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จากแท็บเล็ต android ของคุณ ({ $device_name })

journal.window.map.device.stay.ipad = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จาก ipad ของคุณ

journal.window.map.device.stay.ipad.named = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จาก ipad ของคุณ ({ $device_name })

journal.window.map.device.stay.iphone = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จาก iphone ของคุณ

journal.window.map.device.stay.iphone.named = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จาก iphone ของคุณ ({ $device_name })

journal.window.map.device.stay.phone = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จากโทรศัพท์ของคุณ

journal.window.map.device.stay.phone.named = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จากโทรศัพท์ของคุณ ({ $device_name })

journal.window.map.device.stay.tablet = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จากแท็บเล็ตของคุณ

journal.window.map.device.stay.tablet.named = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จากแท็บเล็ตของคุณ ({ $device_name })

journal.window.map.device.stay.watch = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จากนาฬิกาของคุณ

journal.window.map.device.stay.watch.named = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จากนาฬิกาของคุณ ({ $device_name })

journal.window.map.device.tablet = แท็บเล็ต

journal.window.map.device.visit.android.phone = การแวะที่โทรศัพท์ android ของคุณรายงาน

journal.window.map.device.visit.android.phone.named = การแวะที่โทรศัพท์ android ของคุณ ({ $device_name }) รายงาน

journal.window.map.device.visit.android.tablet = การแวะที่แท็บเล็ต android ของคุณรายงาน

journal.window.map.device.visit.android.tablet.named = การแวะที่แท็บเล็ต android ของคุณ ({ $device_name }) รายงาน

journal.window.map.device.visit.ipad = การแวะที่ ipad ของคุณรายงาน

journal.window.map.device.visit.ipad.named = การแวะที่ ipad ของคุณ ({ $device_name }) รายงาน

journal.window.map.device.visit.iphone = การแวะที่ iphone ของคุณรายงาน

journal.window.map.device.visit.iphone.named = การแวะที่ iphone ของคุณ ({ $device_name }) รายงาน

journal.window.map.device.visit.phone = การแวะที่โทรศัพท์ของคุณรายงาน

journal.window.map.device.visit.phone.named = การแวะที่โทรศัพท์ของคุณ ({ $device_name }) รายงาน

journal.window.map.device.visit.tablet = การแวะที่แท็บเล็ตของคุณรายงาน

journal.window.map.device.visit.tablet.named = การแวะที่แท็บเล็ตของคุณ ({ $device_name }) รายงาน

journal.window.map.device.visit.watch = การแวะที่นาฬิกาของคุณรายงาน

journal.window.map.device.visit.watch.named = การแวะที่นาฬิกาของคุณ ({ $device_name }) รายงาน

journal.window.map.disclosure.label.how.places.are.worked.out = ระบบระบุสถานที่อย่างไร

journal.window.map.disclosure.label.how.the.month.is.drawn = ระบบวาดแผนที่รายเดือนอย่างไร

journal.window.map.disclosure.label.how.this.is.drawn = ระบบวาดรายการนี้อย่างไร

journal.window.map.disclosure.label.licences = สัญญาอนุญาต

journal.window.map.disclosure.label.why.these.words = เหตุผลที่ใช้คำเหล่านี้

journal.window.map.entry.area.town.away.reason = { $town } คือเมืองที่เป็นตัวแทนของพื้นที่นี้ได้ดีที่สุด อยู่ห่างออกไป { $distance }

journal.window.map.entry.checkin.within.inside.place = ตำแหน่งของเช็คอินอยู่ในระยะ { $margin } และระยะทั้งหมดนั้นอยู่ภายใน { $place }

journal.window.map.entry.checkin.within.near.place = { $place } อยู่ห่างออกไป { $distance } ส่วนตำแหน่งของเช็คอินอยู่ในระยะ { $margin }

journal.window.map.entry.checkin.within.near.place.category = { $place } ({ $category }) อยู่ห่างออกไป { $distance } ส่วนตำแหน่งของเช็คอินอยู่ในระยะ { $margin }

journal.window.map.entry.checkin.margin.too.wide = สถานที่ของเช็คอินนี้อาจเป็นทั้งเมืองหรือทั้งย่าน ซึ่งกว้างเกินกว่าจะระบุชื่ออาคารหรือสถานที่ใกล้เคียงได้

journal.window.map.entry.checkin.within = ตำแหน่งของเช็คอิน รวมถึงระยะคลาดเคลื่อน อยู่ภายใน { $area }

journal.window.map.entry.lines.unreadable = { $quantity ->
    *[other] มี { $count } บรรทัดที่ journal ของคุณอ่านไม่ได้
}

journal.window.map.entry.margin.within = พื้นที่ทั้งหมดนั้นอยู่ใน { $area }

journal.window.map.entry.open.arrival = จนถึง { $departure } ไม่ทราบเวลามาถึง

journal.window.map.entry.open.departure = ตั้งแต่ { $arrival } ไม่มีรายงานเวลาออก

journal.window.map.entry.photo.within.inside.place = ตำแหน่งของรูปภาพอยู่ในระยะ { $margin } และระยะทั้งหมดนั้นอยู่ภายใน { $place }

journal.window.map.entry.photo.within.near.place = { $place } อยู่ห่างออกไป { $distance } ส่วนตำแหน่งของรูปภาพอยู่ในระยะ { $margin }

journal.window.map.entry.photo.within.near.place.category = { $place } ({ $category }) อยู่ห่างออกไป { $distance } ส่วนตำแหน่งของรูปภาพอยู่ในระยะ { $margin }

journal.window.map.entry.photo.within.too.wide = ตำแหน่งของรูปภาพอยู่ในระยะ { $margin } ซึ่งกว้างเกินกว่าจะระบุชื่ออาคารหรือสถานที่ใกล้เคียงได้

journal.window.map.entry.photo.within = ตำแหน่งของรูปภาพ รวมถึงระยะคลาดเคลื่อน อยู่ภายใน { $area }

journal.window.map.entry.precision.approximate = โดยประมาณ

journal.window.map.entry.readings.rough = { $quantity ->
   *[other] { $count } ค่าไม่ค่อยแม่นยำ มีขอบเขตความคลาดเคลื่อน { $distance } ขึ้นไป
}

journal.window.map.entry.readings.within = ค่าที่วัดได้ที่นี่ทุกค่ารวมถึงขอบเขตความคลาดเคลื่อนอยู่ภายใน { $area }

journal.window.map.entry.reported.visit = การแวะที่{ $slot1 }{ $device }{ $slot2 }รายงาน

journal.window.map.entry.stay.within.inside.place = ค่าที่วัดได้เหล่านี้รวมถึงขอบเขตความคลาดเคลื่อนอยู่ในระยะ { $margin } จากจุดศูนย์กลาง และทั้งหมดอยู่ใน { $place }

journal.window.map.entry.stay.within.near.place = { $place } อยู่ห่าง { $distance } ค่าที่วัดได้เหล่านี้รวมถึงขอบเขตความคลาดเคลื่อนอยู่ในระยะ { $margin } จากจุดศูนย์กลาง

journal.window.map.entry.stay.within.near.place.category = { $place } ({ $category }) อยู่ห่าง { $distance } ค่าที่วัดได้เหล่านี้รวมถึงขอบเขตความคลาดเคลื่อนอยู่ในระยะ { $margin } จากจุดศูนย์กลาง

journal.window.map.entry.stay.precise.within.reason = { $quantity ->
    *[other] journal ของคุณระบุจุดที่แวะพักนี้จากตำแหน่งที่แม่นยำ { $count } ค่า ซึ่งอยู่ในระยะ { $distance } จากค่าแรกเป็นเวลาอย่างน้อย 5 นาที โดยใช้เวลาของค่าแรกและค่าสุดท้าย
}

journal.window.map.entry.stay.recorded.device = จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้จาก { $device }

journal.window.map.entry.stay.within = ค่าที่วัดได้เหล่านี้รวมถึงขอบเขตความคลาดเคลื่อนอยู่ภายใน { $area } ทั้งหมด

journal.window.map.entry.time.arrival = มาถึง{ $slot1 }{ $time }

journal.window.map.entry.time.departure = ออกเมื่อ{ $slot1 }{ $time }

journal.window.map.entry.time.missing.arrival = ไม่ทราบเวลามาถึง

journal.window.map.entry.time.missing.departure = ไม่มีรายงานเวลาออก

journal.window.map.entry.transcripts.segments = { $quantity ->
   *[other] เปิดในความทรงจำ: { $count } ช่วง
    }

journal.window.map.entry.visit.within.inside.place = อุปกรณ์ของคุณระบุตำแหน่งของคุณในระยะ { $margin } และขอบเขตทั้งหมดนั้นอยู่ใน { $place }

journal.window.map.entry.visit.within.near.place = { $place } อยู่ห่าง { $distance } อุปกรณ์ของคุณระบุตำแหน่งของคุณในระยะ { $margin }

journal.window.map.entry.visit.within.near.place.category = { $place } ({ $category }) อยู่ห่าง { $distance } อุปกรณ์ของคุณระบุตำแหน่งของคุณในระยะ { $margin }

journal.window.map.entry.visit.within.too.wide = อุปกรณ์ของคุณระบุตำแหน่งของคุณในระยะ { $margin } ซึ่งกว้างเกินกว่าจะระบุชื่ออาคารหรือสถานที่ใกล้เคียงได้

journal.window.map.entry.visit.within = ตำแหน่งจากอุปกรณ์ของคุณรวมถึงขอบเขตความคลาดเคลื่อนอยู่ใน { $area }

journal.window.map.field.label.call.it = ตั้งชื่อว่า

journal.window.map.field.label.hide.this.place = ซ่อนสถานที่นี้

journal.window.map.field.label.name = ชื่อ

journal.window.map.heading.couldn.t.open.this.day.s = เปิดข้อมูลตำแหน่งของวันนั้นไม่ได้

journal.window.map.heading.no.location.in.your.journal.yet = ยังไม่มีข้อมูลตำแหน่งใน journal ของคุณ

journal.window.map.heading.no.location.kept.for.this.day = ไม่ได้เก็บข้อมูลตำแหน่งของวันนั้น

journal.window.map.label.about.distance = ประมาณ { $distance }

journal.window.map.leaflet.zoom.in = ซูมเข้า

journal.window.map.leaflet.zoom.out = ซูมออก

journal.window.map.link.label.next.month = เดือนถัดไป

journal.window.map.link.label.open.in.transcripts = เปิดในความทรงจำ

journal.window.map.link.label.open.the.day = เปิดวันนั้น

journal.window.map.link.label.place = สถานที่

journal.window.map.link.label.places = สถานที่

journal.window.map.link.label.previous.month = เดือนก่อนหน้า

journal.window.map.link.label.the.day = วันนั้น

journal.window.map.link.label.the.week.after = สัปดาห์ถัดไป

journal.window.map.link.label.the.week.before = สัปดาห์ก่อนหน้า

journal.window.map.link.label.this.month = เดือนนี้

journal.window.map.link.label.this.week = สัปดาห์นี้

journal.window.map.month.area.around = รอบ{ $slot1 }{ $name }

journal.window.map.month.area.clipped = นับเฉพาะส่วนที่อยู่ในเดือน { $month }

journal.window.map.month.area.days.in.month = { $quantity ->
    *[other] { $count } วันในเดือนนี้
}

journal.window.map.month.area.days.ratio = { $days_with_stops } จาก { $days_in_month }

journal.window.map.month.area.days.show.all = { $quantity ->
    *[other] แสดงทั้ง { $count } วัน
}

journal.window.map.month.area.distance.first = { $direction ->
    *[east] อยู่ทางตะวันออกของพื้นที่แรกในรายการ { $distance }
     [north-east] อยู่ทางตะวันออกเฉียงเหนือของพื้นที่แรกในรายการ { $distance }
     [north] อยู่ทางเหนือของพื้นที่แรกในรายการ { $distance }
     [north-west] อยู่ทางตะวันตกเฉียงเหนือของพื้นที่แรกในรายการ { $distance }
     [west] อยู่ทางตะวันตกของพื้นที่แรกในรายการ { $distance }
     [south-west] อยู่ทางตะวันตกเฉียงใต้ของพื้นที่แรกในรายการ { $distance }
     [south] อยู่ทางใต้ของพื้นที่แรกในรายการ { $distance }
     [south-east] อยู่ทางตะวันออกเฉียงใต้ของพื้นที่แรกในรายการ { $distance }
}

journal.window.map.month.area.distance.month = { $direction ->
    *[east] อยู่ทางตะวันออกของพื้นที่ที่มีจุดแวะบ่อยที่สุด { $distance }
     [north-east] อยู่ทางตะวันออกเฉียงเหนือของพื้นที่ที่มีจุดแวะบ่อยที่สุด { $distance }
     [north] อยู่ทางเหนือของพื้นที่ที่มีจุดแวะบ่อยที่สุด { $distance }
     [north-west] อยู่ทางตะวันตกเฉียงเหนือของพื้นที่ที่มีจุดแวะบ่อยที่สุด { $distance }
     [west] อยู่ทางตะวันตกของพื้นที่ที่มีจุดแวะบ่อยที่สุด { $distance }
     [south-west] อยู่ทางตะวันตกเฉียงใต้ของพื้นที่ที่มีจุดแวะบ่อยที่สุด { $distance }
     [south] อยู่ทางใต้ของพื้นที่ที่มีจุดแวะบ่อยที่สุด { $distance }
     [south-east] อยู่ทางตะวันออกเฉียงใต้ของพื้นที่ที่มีจุดแวะบ่อยที่สุด { $distance }
}

journal.window.map.month.area.distance.trip = { $direction ->
    *[east] อยู่ทางตะวันออกของพื้นที่ที่มีจุดแวะบ่อยที่สุดในการเดินทางนี้ { $distance }
     [north-east] อยู่ทางตะวันออกเฉียงเหนือของพื้นที่ที่มีจุดแวะบ่อยที่สุดในการเดินทางนี้ { $distance }
     [north] อยู่ทางเหนือของพื้นที่ที่มีจุดแวะบ่อยที่สุดในการเดินทางนี้ { $distance }
     [north-west] อยู่ทางตะวันตกเฉียงเหนือของพื้นที่ที่มีจุดแวะบ่อยที่สุดในการเดินทางนี้ { $distance }
     [west] อยู่ทางตะวันตกของพื้นที่ที่มีจุดแวะบ่อยที่สุดในการเดินทางนี้ { $distance }
     [south-west] อยู่ทางตะวันตกเฉียงใต้ของพื้นที่ที่มีจุดแวะบ่อยที่สุดในการเดินทางนี้ { $distance }
     [south] อยู่ทางใต้ของพื้นที่ที่มีจุดแวะบ่อยที่สุดในการเดินทางนี้ { $distance }
     [south-east] อยู่ทางตะวันออกเฉียงใต้ของพื้นที่ที่มีจุดแวะบ่อยที่สุดในการเดินทางนี้ { $distance }
}

journal.window.map.month.area.live.days = { $quantity ->
    *[other] { $name }, { $count } วันในเดือนนี้
}

journal.window.map.month.area.open.stops = { $quantity ->
    *[other] การแวะ { $count } ครั้งไม่มีเวลามาถึงหรือเวลาออก จึงไม่นับเวลาในยอดชั่วโมงหรือคืน แต่ยังนับวันที่แวะ
}

journal.window.map.month.area.size = พื้นที่กว้าง { $size }

journal.window.map.month.areas.list.region = { $quantity ->
    *[other] { $count } พื้นที่ { $area } เรียงจากจำนวนวันมากที่สุด
}

journal.window.map.month.areas.list.region.home = { $quantity ->
    *[other] { $count } พื้นที่รอบ { $area } เรียงจากจำนวนวันมากที่สุด
}

journal.window.map.month.areas.list.region.shared = { $quantity ->
    *[other] { $count } พื้นที่ { $area } ทั้งหมดอยู่ใน { $region } เรียงจากจำนวนวันมากที่สุด
}

journal.window.map.month.areas.list.region.shared.home = { $quantity ->
    *[other] { $count } พื้นที่รอบ { $area } ทั้งหมดอยู่ใน { $region } เรียงจากจำนวนวันมากที่สุด
}

journal.window.map.month.areas.list.trip = { $quantity ->
    *[other] { $count } พื้นที่ในการเดินทางวันที่ { $date } เรียงจากจำนวนวันมากที่สุด
}

journal.window.map.month.areas.list.trip.shared = { $quantity ->
    *[other] { $count } พื้นที่ในการเดินทางวันที่ { $date } ทั้งหมดอยู่ใน { $region } เรียงจากจำนวนวันมากที่สุด
}

journal.window.map.month.areas.live.zoom = { $quantity ->
    *[other] ซูมเข้าไปที่ { $count } พื้นที่แล้ว
}

journal.window.map.month.areas.outlined = { $quantity ->
    *[other] ขีดเส้นขอบแล้ว { $count } พื้นที่
}

journal.window.map.month.areas.outside.show.all = { $quantity ->
    *[other] { $count } พื้นที่อยู่นอกแผนที่ · แสดงทั้งหมด
}

journal.window.map.month.areas.show.all = { $quantity ->
    *[other] แสดงทั้ง { $count } พื้นที่
}

journal.window.map.month.day.location.none = journal ของคุณไม่มีข้อมูลตำแหน่งของ{ $slot1 }{ $date } การระบุตำแหน่งอาจพักอยู่หรือปิดอยู่ หรือโทรศัพท์อาจเชื่อมต่อกับ journal ของคุณไม่ได้ journal ของคุณระบุไม่ได้ว่าเป็นกรณีใด

journal.window.map.month.day.stay.readings = { $quantity ->
    *[other] จุดที่แวะพักที่ journal ของคุณระบุจากค่าที่วัดได้ { $count } ค่าจากโทรศัพท์ของคุณ
}

journal.window.map.month.days.show.fewer = แสดงวันให้น้อยลง

journal.window.map.month.explanation.midnight = นับเฉพาะเวลาในเดือน{ $slot1 }{ $month }{ $slot2 }เท่านั้น การแวะที่เริ่มวันที่{ $slot3 }{ $day }{ $slot4 }{ $previous }{ $slot5 }นับจากเที่ยงคืน

journal.window.map.month.heading = { $month }{ $slot1 }{ $year }

journal.window.map.month.live.areas.all = กำลังแสดงทุกพื้นที่

journal.window.map.month.live.choice.none = ยังไม่ได้เลือก

journal.window.map.month.live.fit = ปรับแผนที่ให้พอดีแล้ว

journal.window.map.month.live.showing.choice = กำลังแสดง{ $slot1 }{ $name }

journal.window.map.month.live.showing.home = กำลังแสดงพื้นที่รอบ { $area }

journal.window.map.month.location.gaps = { $quantity ->
    *[other] ไม่ได้เก็บข้อมูลตำแหน่งเป็นเวลา { $count } วัน
}

journal.window.map.month.map.area.summary = { $shaded_quantity ->
    *[other] แผนที่ของ { $area }: แรเงา { $shaded_areas } พื้นที่ แต่ละพื้นที่กว้าง { $size } พื้นที่เดียวกันนี้อยู่ในรายการพื้นที่ของเดือนนี้
}

journal.window.map.month.map.area.summary.home = { $shaded_quantity ->
    *[other] แผนที่บริเวณรอบ { $area }: แรเงา { $shaded_areas } พื้นที่ แต่ละพื้นที่กว้าง { $size } พื้นที่เหล่านี้อยู่ในรายการพื้นที่ของเดือนนี้
}

journal.window.map.month.map.group.summary = { $shaded_quantity ->
    *[other] { $area_quantity ->
        *[other] แผนที่ของ { $area }: แรเงา { $shaded_areas } พื้นที่ แต่ละพื้นที่กว้าง { $size } ครอบคลุม { $areas } พื้นที่ในรายการพื้นที่ของเดือนนี้
    }
}

journal.window.map.month.map.group.summary.home = { $shaded_quantity ->
    *[other] { $area_quantity ->
        *[other] แผนที่บริเวณรอบ { $area }: แรเงา { $shaded_areas } พื้นที่ แต่ละพื้นที่กว้าง { $size } ครอบคลุม { $areas } พื้นที่ในรายการพื้นที่ของเดือนนี้
    }
}

journal.window.map.month.map.nothing.drawn = ไม่มีข้อมูลแสดงบนแผนที่ตรงนี้

journal.window.map.month.readings.undrawn = { $quantity ->
    *[other] ไม่ได้แสดงบนแผนที่: ค่าที่วัดได้ { $count } ค่า
}

journal.window.map.month.stops.calendar = { $stops_quantity ->
    *[other] มีจุดแวะ { $days_with_stops } วันจากทั้งหมด { $days_in_month } วัน
}

journal.window.map.month.stops.glance = { $stops_quantity ->
    *[other] มีจุดแวะ { $days_with_stops } วันจากทั้งหมด { $days_in_month } วัน
}

journal.window.map.month.stops.glance.home.days = { $stops_quantity ->
    *[other] มีจุดแวะ { $days_with_stops } วันจากทั้งหมด { $days_in_month } วัน โดยอยู่รอบ { $home_area } { $home_days } วัน
}

journal.window.map.month.stops.glance.trips.far.days = { $trip_quantity ->
    *[other] { $stops_quantity ->
        *[other] มี
    }จุดแวะ { $days_with_stops } วันจากทั้งหมด { $days_in_month } วัน โดยอยู่รอบ { $home_area } { $home_days } วัน และมีการเดินทางไกลกว่า { $distance } อีก { $trips } ครั้ง
}

journal.window.map.month.stops.undrawn.hidden = { $quantity ->
    *[other] สถานที่ที่คุณซ่อนไว้ { $count } แห่ง
}

journal.window.map.month.stops.undrawn.over.margin = { $quantity ->
    *[other] จุดแวะ { $count } จุดมีขอบเขตความคลาดเคลื่อนเกิน { $margin } หรือไม่มีรายงานขอบเขต
}

journal.window.map.month.strip.faded.bar = แถบที่ค่อย ๆ จางไม่มีเวลามาถึงหรือเวลาออก

journal.window.map.month.strip.visits.and.stays = แถบทึบแสดงจุดแวะที่รายงานไว้ แถบที่มีเฉพาะเส้นขอบแสดงจุดที่แวะพักที่ journal ของคุณระบุ

journal.window.map.month.time.all.day = ตลอดวัน

journal.window.map.month.time.from = ตั้งแต่{ $slot1 }{ $time }

journal.window.map.month.time.until = จนถึง{ $slot1 }{ $time }

journal.window.map.month.zoom.notice = ซูมเข้าแล้ว

journal.window.map.months.label.april = เมษายน

journal.window.map.months.label.august = สิงหาคม

journal.window.map.months.label.december = ธันวาคม

journal.window.map.months.label.february = กุมภาพันธ์

journal.window.map.months.label.january = มกราคม

journal.window.map.months.label.july = กรกฎาคม

journal.window.map.months.label.june = มิถุนายน

journal.window.map.months.label.march = มีนาคม

journal.window.map.months.label.may = พฤษภาคม

journal.window.map.months.label.november = พฤศจิกายน

journal.window.map.months.label.october = ตุลาคม

journal.window.map.months.label.september = กันยายน

journal.window.map.navigation.go.day = ไปที่ { $date }

journal.window.map.navigation.go.month = ไปที่ { $month } { $year }

journal.window.map.option.label.home = บ้าน

journal.window.map.option.label.nothing = ไม่มี

journal.window.map.option.label.work = ที่ทำงาน

journal.window.map.place.named.link = สถานที่ที่คุณตั้งชื่อว่า "{ $name }"

journal.window.map.place.named.reason = คุณตั้งชื่อสถานที่นี้ว่า "{ $name }"

journal.window.map.place.stays.show.more = แสดงเพิ่มเติม (เหลืออีก { $remaining } รายการ)

journal.window.map.place.visibility.hidden = · ซ่อนอยู่

journal.window.map.response.accuracy.busy = กำลังดาวน์โหลดข้อมูลความแม่นยำของตำแหน่งอยู่แล้ว

journal.window.map.response.accuracy.busy.detail = กำลังดาวน์โหลดอยู่

journal.window.map.response.accuracy.download.failed = ดาวน์โหลดข้อมูลความแม่นยำของตำแหน่งไม่ได้

journal.window.map.response.accuracy.not.offered = journal ของคุณรุ่นนี้ไม่มีข้อมูลความแม่นยำของตำแหน่งให้ดาวน์โหลด

journal.window.map.response.accuracy.not.offered.detail = ไม่มีรายการให้ดาวน์โหลด

journal.window.map.response.accuracy.remove.failed = นำข้อมูลความแม่นยำของตำแหน่งออกไม่ได้

journal.window.map.response.area.unavailable = อ่านชื่อสถานที่ที่มาพร้อมกับ journal ของคุณไม่ได้

journal.window.map.response.day.invalid = ใช้วันนั้นไม่ได้

journal.window.map.response.day.invalid.detail = ไม่พบวันที่

journal.window.map.response.edit.alias = { $slot1 } ต้องเป็น { $slot2 }, { $slot3 } หรือ { $slot4 }

journal.window.map.response.edit.body = เนื้อหาคำขอต้องเป็นออบเจ็กต์ { $slot1 }

journal.window.map.response.edit.failed = บันทึกการเปลี่ยนแปลงนั้นไม่ได้

journal.window.map.response.edit.hidden = { $slot1 } ต้องเป็น { $slot2 } หรือ { $slot3 }

journal.window.map.response.edit.invalid = ใช้การเปลี่ยนแปลงนั้นไม่ได้

journal.window.map.response.edit.name = { $slot1 } ต้องเป็นสตริงหรือ { $slot2 }

journal.window.map.response.month.invalid = ใช้เดือนนั้นไม่ได้

journal.window.map.response.month.invalid.detail = เดือนต้องอยู่ในรูปแบบ { $slot1 }

journal.window.map.response.place.unknown = สถานที่นั้นไม่อยู่ใน journal ของคุณ

journal.window.map.response.place.unknown.detail = ไม่พบสถานที่

journal.window.map.section.heading.areas.this.month = พื้นที่ในเดือนนี้

journal.window.map.section.heading.day.by.day = แต่ละวัน

journal.window.map.section.heading.deleting.any.of.this = การลบข้อมูลเหล่านี้

journal.window.map.section.heading.edit.this.place = แก้ไขสถานที่นี้

journal.window.map.section.heading.location.accuracy = ความแม่นยำของตำแหน่ง

journal.window.map.section.heading.the.day.in.order = เหตุการณ์ตามลำดับของวัน

journal.window.map.section.heading.the.map = แผนที่

journal.window.map.section.heading.the.month.at.a.glance = ภาพรวมเดือนนี้

journal.window.map.section.heading.visits.and.stays.here = การแวะและจุดที่แวะพักที่นี่

journal.window.map.status.text.couldn.t.open.this.month.s = เปิดข้อมูลตำแหน่งของเดือนนี้ไม่ได้

journal.window.map.text.loading = กำลังโหลด…

journal.window.map.text.loading.this.day.s.location = กำลังโหลดข้อมูลตำแหน่งของวันนั้น…

journal.window.map.text.loading.your.journal.s.location = กำลังโหลดข้อมูลตำแหน่งของ journal ของคุณ…

journal.window.map.time.since = ตั้งแต่ { $start }

journal.window.map.time.until = จนถึง { $end }

journal.window.map.visible.text.a.hidden.place.is.off.the = สถานที่ที่ซ่อนไว้จะไม่ปรากฏบนแผนที่ และ journal ของคุณจะไม่รวมไว้ในคำบรรยายสถานที่ที่คุณไปในแต่ละวัน ทั้งในการค้นหา สำหรับเอเจนต์ที่เชื่อมต่อ และในกิจกรรม สรุปรายวันใหม่ก็จะไม่รวมสถานที่นั้นด้วย

journal.window.map.visible.text.a.place.is.a.spot.your = สถานที่คือจุดที่โทรศัพท์ของคุณรายงานการแวะหรือแวะพักใน 2 วันต่างกัน และอยู่ใกล้พอที่จะถือเป็นจุดเดียวกัน ตำแหน่งโดยประมาณจะไม่สร้างสถานที่

journal.window.map.visible.text.a.place.lasts.as.long.as = สถานที่จะคงอยู่ตราบใดที่ยังมีช่วงต้นทางอยู่ เมื่อลบช่วงเหล่านั้นในหน้าความทรงจำ สถานที่และชื่อของสถานที่ก็จะหายไปด้วย

journal.window.map.visible.text.a.place.starts.from.visits.within = สถานที่เริ่มจากการแวะหรือแวะพักในอย่างน้อย 2 วัน จุดทั้งหมดอยู่ห่างกันไม่เกิน { $near } และห่างจากสถานที่อื่นเกิน { $apart } จุดที่พบภายหลังในระยะ { $near } จะรวมในสถานที่นั้น การแวะหรือแวะพักที่มีขอบเขตความคลาดเคลื่อนเกิน { $near } จะไม่สร้างหรือรวมในสถานที่

journal.window.map.visible.text.a.place.you.hid.isn.t = สถานที่ที่คุณซ่อนไว้จะไม่ปรากฏบนแผนที่ การแวะที่สถานที่นั้นยังแสดงในรายการของแต่ละวัน

journal.window.map.visible.text.a.stay.is.worked.out.within = ระบบระบุจุดที่แวะพักจากตำแหน่งที่แม่นยำแต่ละค่าห่างกันไม่เกิน 5 นาที และทั้งหมดอยู่ในระยะ { $distance } จากค่าแรกอย่างน้อย 5 นาที ตำแหน่งโดยประมาณจะไม่สร้างจุดที่แวะพัก ระบบใช้เวลาของค่าแรกและค่าสุดท้าย

journal.window.map.visible.text.a.stop.at.one.of.your.places = ระบบแสดงจุดแวะที่ตำแหน่งของสถานที่ของคุณ สถานที่จึงไม่ถูกแบ่งเป็นสองพื้นที่ ระบบจะไม่แสดงจุดแวะที่ไม่มีรายงานขอบเขตความคลาดเคลื่อนหรือมีขอบเขตเกิน { $margin } รวมถึงเวลาระหว่างจุดแวะ

journal.window.map.visible.text.also.in.this.area = อยู่ในพื้นที่นี้ด้วย

journal.window.map.visible.text.checking.location.accuracy.before.using.it = กำลังตรวจสอบความแม่นยำของตำแหน่งก่อนใช้ คุณยังใช้ journal ต่อได้

journal.window.map.visible.text.days.here = วันที่อยู่ที่นี่

journal.window.map.visible.text.days.with.a.stop = วันที่มีจุดแวะ

journal.window.map.visible.text.each.area.is.about.across = แต่ละพื้นที่กว้างประมาณ { $distance } และรวมจุดแวะที่รายงานไว้กับจุดที่แวะพักที่ journal ของคุณระบุ

journal.window.map.visible.text.every.record.above.opens.in.transcripts = รายการด้านบนทุกรายการเปิดในหน้าความทรงจำได้ คุณลบช่วงของรายการได้ตามปกติ ช่วงที่ลบจะออกจากหน้าแผนที่และการค้นหา

journal.window.map.visible.text.filled.bars.are.visits.your.phone = แถบทึบแสดงจุดแวะที่รายงานไว้ แถบที่มีเฉพาะเส้นขอบแสดงจุดที่แวะพักที่ journal ของคุณระบุ เลือกวันเพื่อดูค่าที่วัดได้ของวันนั้น

journal.window.map.visible.text.for.readings.the.times.are.the = สำหรับค่าที่วัดได้ เวลาที่แสดงคือเวลาของค่าแรกและค่าสุดท้ายในแถว ไม่ได้บอกว่าคุณอยู่ที่ใดนานเท่าไร

journal.window.map.visible.text.hidden = ซ่อนอยู่

journal.window.map.visible.text.hours.are.shown.for.one.area = จำนวนชั่วโมงแสดงทีละพื้นที่ และนับเฉพาะเวลาที่ทราบทั้งจุดเริ่มและจุดสิ้นสุด ระบบไม่รวมชั่วโมงข้ามพื้นที่ เพราะรายงานสองรายการอาจระบุชั่วโมงเดียวกันในสองพื้นที่

journal.window.map.visible.text.hours.with.both.ends.known = ชั่วโมงที่ทราบเวลาเริ่มและสิ้นสุด

journal.window.map.visible.text.location.accuracy.is.on = เปิดความแม่นยำของตำแหน่งอยู่

journal.window.map.visible.text.location.accuracy.is.unavailable = ใช้ความแม่นยำของตำแหน่งไม่ได้

journal.window.map.visible.text.location.may.have.been.paused.or = การระบุตำแหน่งอาจพักอยู่หรือปิดอยู่ หรือโทรศัพท์อาจเชื่อมต่อกับ journal ของคุณไม่ได้ journal ของคุณระบุไม่ได้ว่าเป็นกรณีใด

journal.window.map.visible.text.location.was.kept.this.day.but = เก็บข้อมูลตำแหน่งของวันนั้นไว้แล้ว แต่ไม่มีจุดแวะ

journal.window.map.visible.text.named.features.only.streets.not.shown = แสดงเฉพาะสิ่งที่มีชื่อ โดยไม่แสดงถนน

journal.window.map.visible.text.nights = คืน

journal.window.map.visible.text.no.location.kept.for.this.day = ไม่ได้เก็บข้อมูลตำแหน่งของวันนั้น

journal.window.map.visible.text.no.location.kept.for.this.month = ไม่ได้เก็บข้อมูลตำแหน่งของเดือนนี้

journal.window.map.visible.text.no.places.yet = ยังไม่มีสถานที่

journal.window.map.visible.text.no.stops.to.draw.this.month = เดือนนี้ไม่มีจุดแวะให้แสดงบนแผนที่

journal.window.map.visible.text.not.drawn.here = ไม่ได้แสดงบนแผนที่ตรงนี้:

journal.window.map.visible.text.nothing.drawn.here = · ไม่มีข้อมูลแสดงบนแผนที่ตรงนี้

journal.window.map.visible.text.on.the.map.a.run.of = ชุดตำแหน่งที่แม่นยำแสดงเป็นจุดเดียวบนแผนที่ โดยใช้ค่าตรงกลาง เพื่อให้แผนที่ของวันนั้นไม่ดูเหมือนเส้นทาง รายการจะนับทุกค่าที่วัดได้

journal.window.map.visible.text.saved = บันทึกแล้ว

journal.window.map.visible.text.shades.run.from.day.lightest.through = เฉดสีทั้ง 5 ระดับแสดงจำนวนวันที่คุณแวะที่นี่ ได้แก่ 1 วัน 2 ถึง 3 วัน 4 ถึง 7 วัน 8 ถึง 14 วัน และ 15 วันขึ้นไป

journal.window.map.visible.text.show.fewer = แสดงน้อยลง

journal.window.map.visible.text.stops = จุดแวะ

journal.window.map.visible.text.stops.in.order = จุดแวะตามลำดับ

journal.window.map.visible.text.that.change.couldn.t.be.saved = บันทึกการเปลี่ยนแปลงนั้นไม่ได้

journal.window.map.visible.text.the.shade.counts.days.not.hours = เฉดสีแสดงจำนวนวัน โดยไม่ใช้จำนวนชั่วโมง แต่ละวันนับครั้งเดียวในแต่ละพื้นที่ไม่ว่าจะมีรายงานกี่รายการ และการแวะจะนับในวันนั้นแม้ไม่ทราบเวลามาถึงหรือเวลาออก

journal.window.map.visible.text.the.stops.your.journal.holds.for = จุดแวะที่ journal ของคุณเก็บไว้สำหรับเดือนนี้ เฉดสีของแต่ละพื้นที่ขึ้นอยู่กับจำนวนวันที่มีจุดแวะ

journal.window.map.visible.text.there.s.no.street.map.a = ไม่มีแผนที่ถนน แผนที่ถนนโหลดข้อมูลทีละส่วนจากบริการแผนที่ การขอส่วนที่ตรงกับตำแหน่งจะบอกบริการว่าคุณเคยอยู่ที่ไหน

journal.window.map.visible.text.there.s.no.street.map.the = ไม่มีแผนที่ถนน ชื่อที่แสดงมาพร้อมกับ journal ของคุณหรือมาจากข้อมูลที่คุณดาวน์โหลด ระบบไม่ส่งคำขอไปยังบริการแผนที่

journal.window.map.visible.text.to.remove.a.visit.or.stay = หากต้องการนำการแวะหรือจุดที่แวะพักออก ให้เปิดวันนั้นแล้วลบรายการที่เกี่ยวข้องในหน้าความทรงจำ สถานที่จะคงอยู่ตราบใดที่ยังมีการแวะหรือจุดที่แวะพักที่สถานที่นั้นอยู่

journal.window.map.visible.text.what.you.call.a.place.a = ชื่อที่คุณตั้งให้สถานที่ เช่น ชื่อเฉพาะ บ้าน หรือที่ทำงาน ใช้ในการค้นหาและการคิดของ journal เอเจนต์ที่อ่านข้อความถอดเสียงใน journal ของคุณได้ทั้งหมดก็อ่านชื่อนั้นได้

journal.window.map.visible.text.where = สถานที่

journal.window.map.visible.text.where.starts.around.the.area.within = "สถานที่" เริ่มจากบริเวณรอบพื้นที่ที่มีจำนวนวันมากที่สุด รวมทุกจุดแวะในระยะ { $distance } จากพื้นที่นั้น วันต่อเนื่องที่มีจุดแวะไกลกว่านั้นจะนับเป็นการเดินทาง โดยตั้งชื่อตามวันที่

journal.window.map.visible.text.with.location.accuracy.a.visit.can = เมื่อใช้ความแม่นยำของตำแหน่ง การแวะอาจแสดงว่า "ใกล้" สถานที่ในขอบเขตความคลาดเคลื่อนของโทรศัพท์ แต่ละรายการอธิบายเหตุผลที่ใช้คำนั้น

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = เมื่อใช้ความแม่นยำของตำแหน่ง การแวะอาจแสดงว่า "ที่" สถานที่หนึ่งเมื่อขอบเขตความคลาดเคลื่อนของโทรศัพท์อยู่ในเส้นขอบของสถานที่นั้นทั้งหมด หรือ "ใกล้" สถานที่ในขอบเขตดังกล่าว "ใน" หมายถึงขอบเขตทั้งหมดอยู่ในพื้นที่ใหญ่กว่า เช่น ย่านหรือเมือง แต่ละรายการอธิบายเหตุผลที่ใช้คำนั้น

journal.window.map.visible.text.without.it.a.visit.is.named = เมื่อไม่ใช้ความแม่นยำของตำแหน่ง การแวะจะตั้งชื่อตามเมืองใกล้เคียง

journal.window.map.visible.text.without.location.accuracy.each.reading.is = เมื่อไม่ใช้ความแม่นยำของตำแหน่ง ค่าที่วัดได้แต่ละค่าจะตั้งชื่อตามเมืองที่เป็นตัวแทนของพื้นที่ได้ดีที่สุด ซึ่งอาจต่างจากเมืองที่คุณอยู่ จึงใช้คำว่า "ใกล้"

journal.window.map.visible.text.you.can.name.a.place.hiding.within = คุณตั้งชื่อสถานที่ ระบุว่าเป็นบ้านหรือที่ทำงาน หรือซ่อนไว้ได้ เมื่อซ่อน ทุกอย่างในระยะ { $distance } จะไม่ปรากฏบนแผนที่ และ journal ของคุณจะไม่รวมไว้ในคำบรรยายสถานที่ที่คุณไปในแต่ละวัน รายการของวันนั้นที่นี่ยังแสดงข้อมูลอยู่

journal.window.map.visible.text.your.journal.couldn.t.read.the = journal ของคุณอ่านข้อมูลตำแหน่งที่เก็บไว้สำหรับวันนั้นไม่ได้

journal.window.map.visible.text.your.journal.draws.this.from.the = journal ของคุณวาดแผนที่นี้จากค่าที่โทรศัพท์ส่งมาและชื่อที่มาพร้อมกับ journal หรือที่คุณดาวน์โหลด ระบบไม่ส่งคำขอไปยังบริการแผนที่

journal.window.map.visible.text.your.phone.often.reports.an.arrival = โทรศัพท์ของคุณมักรายงานเวลามาถึงก่อน แล้วจึงรายงานการแวะทั้งหมดภายหลัง รายงานทั้งสองเป็นการแวะครั้งเดียว

journal.window.map.week.heading = สัปดาห์ของ{ $slot1 }{ $date }

journal.window.map.week.readings.without.stops = { $quantity ->
    *[other] ค่าที่วัดได้ { $count } ค่า ไม่มีการแวะหรือแวะพัก
}

journal.window.map.window.explanation.a.place.in.your.journal = สถานที่ใน journal ของคุณ

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = ช่วงที่ journal ของคุณอ่านไม่ได้

journal.window.map.window.explanation.a.stay.your.journal.worked.out = จุดที่แวะพักที่ journal ของคุณระบุ

journal.window.map.window.explanation.a.visit.your.device.reported = การแวะพักที่อุปกรณ์ของคุณรายงาน

journal.window.map.window.explanation.a.visit.your.phone.reported = การแวะที่โทรศัพท์ของคุณรายงาน

journal.window.map.window.explanation.approximate.location.each.reading.is.only = ตำแหน่งโดยประมาณ: ค่าที่วัดได้แต่ละค่าแม่นยำในระยะไม่กี่กิโลเมตร พอระบุชื่อเมืองแต่ระบุอาคารไม่ได้

journal.window.map.window.explanation.approximate.location.miles = ตำแหน่งโดยประมาณ: ค่าที่วัดได้แต่ละค่าแม่นยำในระยะไม่กี่ไมล์ พอระบุชื่อเมืองแต่ระบุอาคารไม่ได้

journal.window.map.window.explanation.choose.a.day.in.the.calendar = เลือกวันในปฏิทิน

journal.window.map.window.explanation.choose.an.area.on.the.map = เลือกพื้นที่บนแผนที่หรือในรายการ หรือเลือกวันในปฏิทิน

journal.window.map.window.explanation.each.bar.is.a.visit.your = แต่ละแถบแสดงจุดแวะที่รายงานไว้

journal.window.map.window.explanation.from.a.checkin = จากเช็คอิน

journal.window.map.window.explanation.from.a.photo = จากรูปภาพ
journal.window.map.window.explanation.hidden.from.the.map = ซ่อนจากแผนที่

journal.window.map.window.explanation.in.the.chosen.area = ในพื้นที่ที่เลือก

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = ดาวน์โหลดข้อมูลความแม่นยำของตำแหน่งไม่ได้ ลองอีกครั้งในอีกสักครู่

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = บันทึกข้อมูลความแม่นยำของตำแหน่งในโฟลเดอร์ของ journal ไม่ได้

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = ไฟล์ข้อมูลความแม่นยำของตำแหน่งไม่ผ่านการตรวจสอบ ดาวน์โหลดอีกครั้งก่อนใช้งาน

journal.window.map.window.explanation.location.comes.from.the.solstone.app = ข้อมูลตำแหน่งมาจากแอป solstone บนโทรศัพท์เมื่อคุณเปิดใช้ที่นั่น สิ่งที่แอปรับจะไปอยู่ใน journal ของคุณและแสดงที่นี่แยกตามวัน

journal.window.map.window.explanation.location.couldn.t.be.read = อ่านข้อมูลตำแหน่งไม่ได้

journal.window.map.window.explanation.map.fitted.to.these.areas = ปรับแผนที่ให้พอดีกับพื้นที่เหล่านี้แล้ว

journal.window.map.window.explanation.margin.of.error.over.or = ขอบเขตความคลาดเคลื่อนเกิน { $margin } หรือไม่มีรายงาน

journal.window.map.window.explanation.no.named.town.nearby = ไม่มีเมืองที่มีชื่ออยู่ใกล้เคียง

journal.window.map.window.explanation.open.it.in.transcripts.to.see = เปิดในหน้าความทรงจำเพื่อดูหรือลบ

journal.window.map.window.explanation.the.area.with.the.most.days = พื้นที่ที่มีจำนวนวันมากที่สุด

journal.window.map.window.explanation.this.trip.s.busiest.area = พื้นที่ที่มีจุดแวะบ่อยที่สุดในการเดินทางนี้

journal.window.map.window.explanation.this.version.of.your.journal.has = journal ของคุณรุ่นนี้ไม่มีข้อมูลความแม่นยำของตำแหน่งให้ดาวน์โหลด

journal.window.map.window.explanation.tied.for.the.most.days = มีจำนวนวันมากที่สุดเท่ากัน

journal.window.map.window.explanation.where.two.reports.cover.the.same = หากรายงานสองรายการครอบคลุมเวลาเดียวกัน ระบบจะนับชั่วโมงในช่วงนั้นครั้งเดียว

journal.window.map.window.explanation.your.journal.couldn.t.read.part = journal ของคุณอ่านข้อมูลตำแหน่งของวันนั้นบางส่วนไม่ได้

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = นาฬิกาของคุณให้ข้อมูลตำแหน่งโดยประมาณเท่านั้น ค่าที่วัดได้จึงระบุชื่อเมืองโดยไม่ระบุอาคาร

journal.window.entities.detail.tabs.label = ส่วนต่าง ๆ ของรายการ

journal.window.entities.detail.tab.voice = เสียง

journal.window.entities.detail.tab.manage = จัดการ

journal.window.entities.detail.hero.clue.badge = เบาะแส facet

journal.window.entities.detail.hero.hidden.title = ซ่อน { $entity_name } อยู่

journal.window.entities.detail.hero.hidden.body = โน้ตที่บันทึกไว้และข้อมูลที่พบของชื่อนี้ใน facet จะไม่แสดงในการค้นหา และเอเจนต์ที่เชื่อมต่อจะเข้าถึงไม่ได้ การเลิกซ่อนจะนำกลับมา

journal.window.entities.detail.hero.id.title = ชื่อนี้ดูเหมือน ID

journal.window.entities.detail.hero.id.body = ยังไม่มีโน้ตที่นี่ ซ่อนชื่อนี้ไว้ หรือ

journal.window.entities.detail.hero.duplicate.title = อาจซ้ำกับ: { $other_name }

journal.window.entities.detail.hero.duplicate.review = ตรวจสอบการรวม

journal.window.entities.detail.loading.named = กำลังโหลด { $entity_name }…

journal.window.entities.detail.moments.hidden.notice = บันทึกจะถูกซ่อนไว้ตราบใดที่ { $entity_name } ยังถูกซ่อน เลิกซ่อนด้านบนเพื่อนำกลับมา

journal.window.entities.connections.direct.heading = หลักฐานโดยตรง ({ $count })

journal.window.entities.connections.calendar.heading = จากปฏิทินของคุณเท่านั้น ({ $count })

journal.window.entities.connections.events.disclosure = { $events_quantity ->
   *[other] { $events } จากเหตุการณ์ที่เข้าร่วมด้วยกันเท่านั้น
}

journal.window.entities.voice.subtitle = เสียงจะโหลดเมื่อคุณกดเล่นตัวอย่าง นำตัวอย่างที่ไม่ใช่ของ { $name } ออกได้เลย

journal.window.entities.voice.subtitle.unnamed = เสียงจะโหลดเมื่อคุณกดเล่นตัวอย่าง นำตัวอย่างที่ไม่เกี่ยวข้องออกได้เลย

journal.window.entities.voice.play = เล่นตัวอย่างเสียง

journal.window.entities.voice.stop = หยุดตัวอย่างเสียง

journal.window.entities.voice.playing = กำลังเล่นตัวอย่างเสียง…

journal.window.entities.voice.recording.removed = นำไฟล์ที่บันทึกไว้ออกจากบันทึกของคุณแล้ว

journal.window.entities.voice.audio.unavailable = ไม่สามารถเล่นตัวอย่างเสียงได้

journal.window.entities.voice.removed.done = นำตัวอย่างเสียงออกแล้ว

journal.window.entities.curation.notes.edit.helper.multi = อัปเดตโน้ตนี้ใน { $facets } การอัปเดตรายวันจะไม่เขียนทับโน้ตที่คุณแก้ไข และการอ่านข้อมูลวันเก่าอีกครั้งจะไม่นำข้อความเดิมกลับมา

journal.window.entities.curation.notes.hide.toast.multi = ซ่อนโน้ตจาก { $facets } แล้ว

journal.window.entities.curation.notes.keep.effect = เก็บโน้ตนี้ไว้ใน { $keep_facet } และซ่อนจาก { $other_facets }

journal.window.entities.curation.notes.keep.heading = เก็บโน้ตนี้ไว้ใน facet เดียว

journal.window.entities.curation.notes.keep.submit = เก็บไว้ใน { $keep_facet }

journal.window.entities.curation.notes.keep.toast = เก็บไว้ใน { $keep_facet } และซ่อนจาก { $other_facets } แล้ว

journal.window.entities.curation.notes.menu.keep = เก็บไว้ใน facet เดียว…

journal.window.facets.activities.media.action.move = ย้ายไปที่…

journal.window.facets.activities.media.action.move.label.photo = ย้ายไปที่กิจกรรมอื่น: รูปภาพ { $time }

journal.window.facets.activities.media.action.move.label.screenshot = ย้ายไปที่กิจกรรมอื่น: ภาพหน้าจอ { $time }

journal.window.facets.activities.media.action.remove = นำออก

journal.window.facets.activities.media.action.remove.label.photo = นำออก: รูปภาพ { $time } จากกิจกรรมนี้

journal.window.facets.activities.media.action.remove.label.screenshot = นำออก: ภาพหน้าจอ { $time } จากกิจกรรมนี้

journal.window.facets.activities.media.action.restore = กู้คืน

journal.window.facets.activities.media.action.restore.label.photo = กู้คืนรูปภาพ { $time } กลับเข้ากิจกรรมนี้

journal.window.facets.activities.media.action.restore.label.screenshot = กู้คืนภาพหน้าจอ { $time } กลับเข้ากิจกรรมนี้

journal.window.facets.activities.media.action.undo = เลิกทำ

journal.window.facets.activities.media.heading = รูปภาพ

journal.window.facets.activities.media.kind.photo = รูปภาพ

journal.window.facets.activities.media.kind.screenshot = ภาพหน้าจอ

journal.window.facets.activities.media.load.failed = โหลดภาพไม่ได้

journal.window.facets.activities.media.move.cancel = เก็บไว้ที่นี่

journal.window.facets.activities.media.move.current = ปัจจุบัน

journal.window.facets.activities.media.move.empty = ไม่มีกิจกรรมอื่นในช่วงเวลาใกล้เคียงให้ย้ายไป

journal.window.facets.activities.media.move.error = ย้ายภาพนั้นไม่ได้ ลองอีกครั้ง

journal.window.facets.activities.media.move.filter.empty = ไม่มีกิจกรรมที่ตรงกับการค้นหานั้น

journal.window.facets.activities.media.move.filter.label = กรองกิจกรรม

journal.window.facets.activities.media.move.filter.placeholder = ค้นหาตามชื่อกิจกรรม ตาม facet หรือตามเวลา

journal.window.facets.activities.media.move.group.nearby = ช่วงเวลาใกล้เคียง

journal.window.facets.activities.media.move.group.other = กิจกรรมอื่น

journal.window.facets.activities.media.move.heading.photo = ย้ายรูปภาพ ({ $time }) ไปยังกิจกรรมอื่น

journal.window.facets.activities.media.move.heading.screenshot = ย้ายภาพหน้าจอ ({ $time }) ไปยังกิจกรรมอื่น

journal.window.facets.activities.media.move.receipt = ย้ายไปที่ "{ $activity_title }" แล้ว

journal.window.facets.activities.media.open.image = แสดงขนาดเต็ม

journal.window.facets.activities.media.open.label.photo = เปิดรูปภาพ { $time }

journal.window.facets.activities.media.open.label.photo.described = เปิดรูปภาพ { $time }: { $description }

journal.window.facets.activities.media.open.label.screenshot = เปิดภาพหน้าจอ { $time }

journal.window.facets.activities.media.open.label.screenshot.described = เปิดภาพหน้าจอ { $time }: { $description }

journal.window.facets.activities.media.relation.earlier = จากช่วงเวลาก่อนหน้า

journal.window.facets.activities.media.relation.justafter = หลังจากนั้นเล็กน้อย

journal.window.facets.activities.media.relation.justbefore = ก่อนหน้านั้นเล็กน้อย

journal.window.facets.activities.media.relation.nearby = ช่วงเวลาใกล้เคียง

journal.window.facets.activities.media.relation.ownerpinned = คุณเพิ่มไว้

journal.window.facets.activities.media.remove.error = นำภาพนั้นออกไม่ได้ ลองอีกครั้ง

journal.window.facets.activities.media.remove.receipt.photo = นำออกจากกิจกรรมนี้แล้ว รูปภาพยังอยู่ใน journal ของคุณ

journal.window.facets.activities.media.remove.receipt.screenshot = นำออกจากกิจกรรมนี้แล้ว ภาพหน้าจอยังอยู่ใน journal ของคุณ

journal.window.facets.activities.media.removed.moved.to = ย้ายไปที่ "{ $activity_title }" แล้ว

journal.window.facets.activities.media.removed.note = ภาพที่นำออกจะยังอยู่ใน journal ของคุณและจะไม่กลับมาเชื่อมโยงที่นี่อีก เว้นแต่คุณจะกู้คืน

journal.window.facets.activities.media.removed.summary = { $quantity ->
   *[other] นำออกแล้ว { $count } ภาพ
    }

journal.window.facets.activities.media.restore.error = กู้คืนภาพนั้นไม่ได้ ลองอีกครั้ง

journal.window.facets.activities.media.restore.receipt = กู้คืนกลับเข้ากิจกรรมนี้แล้ว

journal.window.facets.activities.media.show.all = { $quantity ->
   *[other] แสดงทั้งหมด { $count } ภาพ
    }

journal.window.facets.activities.media.show.fewer = แสดงน้อยลง

journal.window.facets.activities.media.time.unknown = ไม่มีวันที่

journal.window.facets.activities.media.viewer.label.photo = ตัวดูรูปภาพ

journal.window.facets.activities.media.viewer.label.screenshot = ตัวดูภาพหน้าจอ

journal.window.entities.merge.keep.progress = { $total_quantity ->
       *[other] กำลังคงไว้แยกกัน { $total } คู่…
    }
journal.window.entities.observation.none.with.entity.shared = ยังไม่มีโน้ตเกี่ยวกับ { $entity_name } ที่นี่ ความเชื่อมโยงด้านบนมาจากเหตุการณ์ร่วมกัน
journal.window.facets.curation.ambiguity.resolved.partial = { $resolved_quantity ->
   *[other] บันทึกตัวเลือก { $resolved } รายการเป็น { $candidate_name } แล้ว { $remaining_quantity ->
       *[other] เหลืออีก { $remaining } รายการในกลุ่มนี้
    }
}
journal.window.facets.curation.ambiguity.resolved.receipt = { $resolved_quantity ->
   *[other] บันทึกตัวเลือก { $resolved } รายการเป็น { $candidate_name } แล้ว
}
journal.window.facets.curation.set.aside.subtitle = จัดการหรือพักไว้โดยอัตโนมัติ ไม่มีรายการรอคำตอบที่นี่

journal.window.entities.connections.showing.count = { $shown_quantity ->
    *[other] แสดง { $shown } จาก { $total_quantity ->
        *[other] { $total }
    }
}
journal.window.entities.list.select.page.count = { $total_quantity ->
    *[other] เลือก { $total } รายการในหน้านี้
}
journal.window.facets.experiences.people.signin.required = ลงชื่อเข้าใช้ด้วย Atmosphere ด้านบนเพื่อเชื่อมโยงบุคคลหรือเริ่มกลุ่ม

journal.window.entities.linkedin.connected = เชื่อมต่อกันบน LinkedIn เมื่อ { $day }

journal.window.entities.linkedin.failed = เปลี่ยนไม่ได้ ลองอีกครั้ง

journal.window.entities.linkedin.heading = จากการนำเข้า LinkedIn ของคุณ

journal.window.entities.linkedin.listed.both = LinkedIn ระบุ { $title } ที่ { $company } ณ { $day }

journal.window.entities.linkedin.listed.one = LinkedIn ระบุ { $value } ณ { $day }

journal.window.entities.linkedin.not.them = ไม่ใช่คนนี้

journal.window.entities.linkedin.open = เปิดวันที่คุณเชื่อมต่อกัน

journal.window.entities.linkedin.removed = คุณบอกไว้ว่าคนรู้จักบน LinkedIn ที่ใช้ชื่อนี้เป็นคนอื่น

journal.window.entities.linkedin.undo = เลิกทำ

journal.window.entities.detail.aliases.more = { $more_quantity ->
   *[other] และอีก { $more } ชื่อ
    }

journal.window.entities.detail.aliases.show.fewer = แสดงน้อยลง

journal.window.entities.merge.suggestion.facets = ใน { $facets }

journal.window.facets.activities.hide.failed = ซ่อนรายการนี้ไม่ได้ รายการยังแสดงอยู่ ลองอีกครั้ง

journal.window.facets.activities.title.show.all = แสดงชื่อเรื่องทั้งหมด

journal.window.facets.activities.title.show.less = แสดงน้อยลง

journal.window.facets.activities.unhide.failed = เลิกซ่อนรายการนี้ไม่ได้ รายการยังซ่อนอยู่ ลองอีกครั้ง

journal.window.facets.curation.pair.more = ไฟล์ที่บันทึกไว้เพิ่มเติมและรายละเอียด

journal.window.facets.experiences.empty.day.today = เหตุการณ์เด่นจากวันนี้จะแสดงขึ้นหลังจบวัน หรือคุณเริ่มสร้างเองได้

journal.window.facets.experiences.empty.day.today.heading = ยังไม่มีประสบการณ์จากวันนี้

journal.window.map.disclosure.label.how.nights.are.counted = วิธีนับจำนวนคืน

journal.window.map.place.recorded.range = { $first } ถึง { $last }

journal.window.map.place.recorded.range.today = { $first } ถึงวันนี้

journal.window.map.visible.text.a.night.counts = นับเป็น 1 คืนเมื่อการแวะหรือจุดที่แวะพักที่สถานที่หนึ่งครอบคลุมเวลาอย่างน้อย 2 ชั่วโมงระหว่าง { $from } ถึง { $to }

journal.window.map.visible.text.one.stop.one.row = หากมีอุปกรณ์ของคุณมากกว่า 1 เครื่องอยู่ที่จุดแวะเดียวกัน จะนับรวมเป็นแถวเดียว โดยรวมค่าที่วัดได้ในเวลานั้นไว้ด้วย

journal.window.entities.delete.erases.when = { $when ->
    [today] จะลบถาวรวันนี้หากคุณไม่กู้คืน
    [tomorrow] จะลบถาวรพรุ่งนี้หากคุณไม่กู้คืน
   *[date] จะลบถาวรวัน{ $erase_day } หากคุณไม่กู้คืน
    }

journal.window.entities.delete.they.erase.when = { $when ->
    [today] รายการเหล่านี้จะลบถาวรวันนี้หากคุณไม่กู้คืน
    [tomorrow] รายการเหล่านี้จะลบถาวรพรุ่งนี้หากคุณไม่กู้คืน
   *[date] รายการเหล่านี้จะลบถาวรวัน{ $erase_day } หากคุณไม่กู้คืน
    }

journal.window.entities.faces.self.chosen.alt = รูปโปรไฟล์ของคุณ

journal.window.entities.faces.self.confirmed.lede = คุณเลือกรูปนี้เป็นรูปโปรไฟล์ของคุณ

journal.window.entities.faces.self.dismissed.lede = คุณเลือกไม่ใช้รูปโปรไฟล์ให้ตัวเอง หากพบรูปโปรไฟล์อื่นที่อาจเป็นคุณ รูปนั้นอาจปรากฏที่นี่

journal.window.entities.faces.self.done.chosen = บันทึกรูปโปรไฟล์ของคุณแล้ว

journal.window.entities.faces.self.done.dismissed = ไม่ได้บันทึกรูปโปรไฟล์ให้คุณ

journal.window.entities.faces.self.done.rejected = ตกลง รูปนั้นไม่ใช่คุณ

journal.window.entities.faces.self.facet.hint = เลือกรูปโปรไฟล์ของคุณ

journal.window.entities.faces.self.meeting.alt = รูปโปรไฟล์จากการประชุมเมื่อ { $day } ที่อาจเป็นคุณ

journal.window.entities.faces.self.not.them = ไม่ใช่ฉัน

journal.window.entities.faces.self.photo.alt = รูปโปรไฟล์จากรูปภาพเมื่อ { $day } ที่อาจเป็นคุณ

journal.window.entities.faces.self.possible.lede = รูปโปรไฟล์เหล่านี้จากการประชุมของคุณอาจเป็นคุณ จะยังไม่ใช้รูปใดจนกว่าคุณจะเลือก

journal.window.entities.faces.self.possible.lede.photos = รูปโปรไฟล์เหล่านี้จากการประชุมหรือรูปภาพของคุณอาจเป็นคุณ จะยังไม่ใช้รูปใดจนกว่าคุณจะเลือก

journal.window.entities.faces.self.possible.lede.photos.only = รูปโปรไฟล์เหล่านี้จากรูปภาพของคุณอาจเป็นคุณ จะยังไม่ใช้รูปใดจนกว่าคุณจะเลือก

journal.window.entities.faces.self.possible.title = เลือกรูปโปรไฟล์ของคุณ

journal.window.entities.faces.self.source.anchored = ข้างชื่อของคุณ

journal.window.entities.faces.self.source.box = ในไทล์วิดีโอของคุณ

journal.window.entities.faces.self.suggested.title = นี่ใช่คุณไหม?

journal.window.facets.activities.place.device.then = ตอนนั้น { $device_name } อยู่ { $place }

journal.window.facets.experiences.hide.activities.link = { $quantity ->
   *[other] ดูกิจกรรม
    }

journal.window.facets.experiences.hide.activities.none = ซ่อนประสบการณ์นี้แล้ว

journal.window.facets.experiences.hide.activities.shown = { $quantity ->
   *[other] ซ่อนประสบการณ์นี้แล้ว แต่กิจกรรม { $count } รายการข้างในยังแสดงในการค้นหาและต่อเอเจนต์ที่เชื่อมต่ออยู่ คุณซ่อนรายการเหล่านั้นได้เช่นกัน
    }

journal.window.facets.experiences.people.row.counts.both = { $sent_quantity ->
    *[other] แชร์ { $sent } รายการ · { $got_quantity ->
        *[other] จากอีกฝ่าย { $got } รายการ
    }
}

journal.window.facets.experiences.people.row.counts.members = { $people_quantity ->
    *[other] { $people } คน · { $sent_quantity ->
        *[other] แชร์ { $sent } รายการ
    }
}

journal.window.facets.experiences.story.none = ไม่มีเรื่องราวที่นี่

journal.window.facets.experiences.story.waiting = journal ของคุณยังไม่ได้เขียนเรื่องราวนี้

journal.window.map.month.choice.trip.dates = ในทริป ({ $date })

journal.window.map.month.live.zoomed.in = ซูมเข้าแล้ว

journal.window.map.month.live.zoomed.out = ซูมออกแล้ว

journal.window.map.time.since.day = ตั้งแต่ { $start }

journal.window.map.time.until.day = จนถึง { $end }

journal.window.facets.curation.ambiguity.apply = บันทึก

journal.window.facets.curation.ambiguity.no = ไม่ใช่

journal.window.facets.curation.ambiguity.origins = ที่ที่พบชื่อเหล่านี้

journal.window.facets.curation.ambiguity.origins.one = ที่ที่พบชื่อนี้

journal.window.facets.curation.ambiguity.same = "{ $ambiguous_name }" กับ { $candidate_name } เป็นสิ่งเดียวกันไหม?

journal.window.facets.curation.ambiguity.same.person = "{ $ambiguous_name }" กับ { $candidate_name } เป็นคนเดียวกันไหม?

journal.window.facets.curation.ambiguity.unticked = หากเลือกบางรายการ ส่วนที่เหลือจะยังรออยู่ที่นี่ไว้ตอบภายหลัง

journal.window.facets.curation.ambiguity.which.names = ชื่อใดบ้างที่เป็น { $candidate_name }?

journal.window.facets.curation.ambiguity.which.ticked = รายการใดตรงกับชื่อที่คุณเลือก?

journal.window.facets.curation.ambiguity.yes = ใช่

journal.window.facets.curation.review.lead = ข้อเสนอแนะที่ journal มั่นใจที่สุดจะแสดงก่อน ส่วนที่เหลือรอได้ และไม่มีอะไรเสียหายหากคุณไม่ตอบเลย

journal.window.facets.activities.media.fit = พอดีหน้าต่าง
journal.window.facets.curation.answered.choice = คุณเลือก: { $choice }
journal.window.facets.curation.answered.merged = รวมเข้ากับ { $name } แล้ว
journal.window.map.count.photo = { $quantity ->
   *[other] รูปภาพ { $count } รูป
}
journal.window.map.count.photo.over = { $quantity ->
   *[other] รูปภาพ { $count } รูปในช่วง { $duration }
}

journal.window.entities.connections.you.entries = { $entries_quantity ->
        *[other] { $entries } รายการ · ล่าสุด { $day }
    }

journal.window.facets.curation.ambiguity.waiting = { $waiting_quantity ->
        *[other] ชื่อเหล่านี้ใกล้เคียงที่สุด ยังมีอีก { $waiting } ชื่อในรอบถัดไป
    }

journal.window.facets.experiences.edit.save.changed = ประสบการณ์นี้เปลี่ยนแปลงขณะที่คุณกำลังแก้ไข จึงบันทึกการเปลี่ยนแปลงไม่ได้ ข้อความที่คุณเขียนยังอยู่ที่นี่ คัดลอกสิ่งที่ต้องการเก็บไว้ จากนั้นเลือก "ยกเลิก" แล้วเลือก "แก้ไข" อีกครั้ง

journal.window.facets.experiences.review.headings = { $quantity ->
        *[other] หัวข้อกิจกรรม { $count } รายการ
    }

journal.window.facets.experiences.review.summary = สรุป

journal.window.facets.experiences.review.title = ชื่อเรื่อง

journal.window.facets.experiences.shared.state.review.sent = journal ของคุณเวอร์ชันก่อนหน้านี้อาจส่งบางส่วนของรายการนี้ให้ { $name } ไปแล้ว

journal.window.facets.experiences.sheet.named.fix.photo = หากต้องการกันชื่อนี้ออกจากคำอธิบายรูปภาพ ให้เว้นรูปภาพนั้นไว้

journal.window.facets.experiences.sheet.photo.text = รูปภาพแต่ละรูปจะส่งพร้อมคำอธิบายที่แสดงอยู่ข้าง ๆ หาก journal เปลี่ยนคำอธิบายภายหลัง รูปภาพจะส่งโดยไม่มีคำอธิบายนั้นจนกว่าคุณจะบันทึกที่นี่อีกครั้ง

journal.window.facets.experiences.sheet.review.headings = หัวข้อของกิจกรรมจะส่งให้ { $name } เมื่อคุณบันทึก หากต้องการเปลี่ยนก่อน ให้แก้ไขชื่อกิจกรรม หากไม่ต้องการส่ง ให้เว้นกิจกรรมนั้นไว้

journal.window.facets.experiences.sheet.review.words = ข้อความเหล่านี้จะส่งให้ { $name } เมื่อคุณบันทึก หากต้องการเปลี่ยนก่อน ให้แก้ไขประสบการณ์

journal.window.facets.experiences.where.photo = คำอธิบายรูปภาพ

journal.window.entities.folder.filter = ตัวกรอง: { $folder }

journal.window.entities.folder.filter.count = ตัวกรอง: { $folder } ({ $count })

journal.window.facets.activities.journal.now = ตอนนี้ใน journal ระบุว่า: { $text }

journal.window.facets.activities.left.words = ข้อความที่คุณพิมพ์ไว้

journal.window.facets.activities.linked.day = ดูวันนั้น

journal.window.facets.activities.linked.missing = ไม่พบกิจกรรมนี้ในวันนั้น กิจกรรมนี้อาจเปลี่ยนไปแล้ว

journal.window.facets.activities.linked.reason.facet = อยู่ใน { $facet } ไม่ใช่ facet ที่คุณกำลังดูอยู่

journal.window.facets.activities.linked.reason.muted = อยู่ใน { $facet } ซึ่งเป็น facet ที่คุณปิดเสียงไว้

journal.window.facets.activities.look.empty = ยังไม่มีรายละเอียดเพิ่มเติมเกี่ยวกับกิจกรรมนี้

journal.window.facets.curation.gone = ตอบรายการนี้แล้ว หรือไม่ได้แนะนำอีกต่อไป

journal.window.facets.curation.gone.typed = ข้อความที่คุณพิมพ์ไว้ที่นี่: { $text }

journal.window.facets.curation.look.person = เกี่ยวกับ { $person_name }

journal.window.facets.experiences.error.share.changed.review = การแชร์นี้เปลี่ยนไปแล้ว เปิดเมนูแชร์อีกครั้งเพื่อตรวจทาน

journal.window.facets.experiences.error.share.updated.page = อัปเดต journal ของคุณแล้ว โหลดหน้านี้ใหม่แล้วเลือกสิ่งที่ต้องการแชร์

journal.window.facets.experiences.shared.state.review.body.more = บางส่วนของประสบการณ์นี้กำลังรออยู่: { $parts } จะไม่ส่งข้อมูลเพิ่มเติมจากส่วนนี้ให้ { $name } จนกว่าคุณจะตรวจทาน

journal.window.facets.experiences.shared.state.review.deleted = บางส่วนของประสบการณ์นี้อาจมาจากสิ่งที่ถูกลบไป: { $parts } ตอนนี้ journal ของคุณจะเว้นส่วนนั้นออกจากสิ่งที่ { $name } ได้รับ จนกว่าจะเขียนประสบการณ์นี้ใหม่โดยไม่มีสิ่งที่ถูกลบ หรือจนกว่าคุณจะตรวจทาน

journal.window.facets.experiences.shared.state.review.deleted.unsent = บางส่วนของประสบการณ์นี้อาจมาจากสิ่งที่ถูกลบไป: { $parts } สำเนาที่ { $name } มีอยู่อาจยังรวมส่วนนั้นอยู่ จนกว่า journal ของคุณจะส่งได้อีกครั้ง

journal.window.facets.experiences.sheet.changed.meanwhile = ประสบการณ์นี้เปลี่ยนไประหว่างที่คุณเชื่อมโยงบุคคลอยู่ สิ่งที่เพิ่มใหม่หรือเรียบเรียงใหม่จะเริ่มแบบไม่เลือกไว้ ส่วนชื่อเรื่องและสรุปจะส่งไปเสมอ ให้อ่านอีกครั้ง

journal.window.facets.experiences.sheet.deleted.heading = อาจมาจากสิ่งที่ถูกลบ

journal.window.facets.experiences.sheet.deleted.title = ชื่อเรื่องจะส่งถึง { $name } เสมอเมื่อคุณบันทึก หากต้องการเก็บชื่อเรื่องนี้ไว้ไม่ส่ง ให้แก้ไขชื่อเรื่องของประสบการณ์ก่อน หรือปิดโดยไม่บันทึก

journal.window.facets.experiences.sheet.deleted.why = บางสิ่งที่เป็นที่มาของประสบการณ์นี้ถูกลบไป

journal.window.facets.experiences.sheet.scope.deleted = ชื่อเรื่องอาจมาจากสิ่งที่ถูกลบไป

journal.window.entities.field.label.label = ป้ายกำกับ

journal.window.entities.folder.labels.common = ป้ายกำกับที่ใช้ร่วมกัน

journal.window.entities.folder.labels.show.all = แสดงทั้งหมด { $count }

journal.window.entities.folder.labels.show.fewer = แสดงน้อยลง

journal.window.entities.response.label.too.long = ใช้ป้ายกำกับไม่เกิน { $maximum } อักขระ

journal.window.entities.visible.text.label.hint = คำหนึ่งหรือสองคำเพื่อบอกว่าเป็นใครหรืออะไร เช่น เพื่อน แมว หรือธนาคาร หากเว้นว่างไว้ journal ของคุณอาจเติมให้เอง แม้จะเป็นคำที่คุณเคยลบออกไปแล้วก็ตาม แต่ journal จะไม่เปลี่ยนคำที่คุณพิมพ์เอง

journal.window.map.place.reload = โหลดสถานที่นี้ใหม่

journal.window.map.place.saved.unavailable = บันทึกแล้ว แต่ journal ของคุณเปิดสถานที่นี้อีกครั้งไม่ได้

journal.window.map.response.places.unavailable = journal ของคุณอ่านรายการสถานที่ไม่ได้ แผนที่จึงบอกไม่ได้ว่าคุณซ่อนสถานที่ใดไว้

journal.window.entities.delete.rest.unanswered = journal ของคุณไม่ตอบเกี่ยวกับรายการที่เหลือ บางรายการจึงอาจอยู่ในถังขยะด้วย โหลดใหม่เพื่อตรวจสอบ

journal.window.entities.delete.rest.unanswered.erase = journal ของคุณไม่ตอบเกี่ยวกับรายการที่เหลือ บางรายการจึงอาจถูกลบถาวรไปแล้วด้วย โหลดใหม่เพื่อตรวจสอบ

journal.window.entities.merge.preview.direction.same.name = เอนทิตีชื่อ { $target_name } ทั้ง 2 รายการจะรวมเป็นหนึ่งเดียว

journal.window.entities.merge.preview.direction.same.name.linked = { $source_name } และ { $target_name } จะรวมเป็นหนึ่งเดียว โดยรายการที่สองจะเก็บรายละเอียดไว้

journal.window.entities.response.candidate.facet.candidate.restore.accepted = คุณยอมรับคำแนะนำนี้ไปแล้ว จึงกู้คืนไม่ได้

journal.window.entities.response.candidate.facet.candidate.restore.failed = กู้คืนคำแนะนำนี้ไม่ได้ ลองอีกครั้ง

journal.window.entities.response.detail.your.own.entity.is.a.person = นี่คือตัวคุณ และเอนทิตีของคุณเองเป็นบุคคลเสมอ

journal.window.entities.response.merge.refusal.name.missing = ไม่พบ { $name } หากหมายถึง { $other } ให้ใช้ ID { $id }

journal.window.entities.response.merge.refusal.no.type = หนึ่งในรายการเหล่านี้ยังไม่มีประเภท จึงนับเป็นบุคคล ตั้งค่าประเภทก่อน

journal.window.entities.response.name.shared = มีเอนทิตีชื่อ { $name } มากกว่า 1 รายการ เปิดรายการที่ต้องการหรือใช้ ID: { $ids }

journal.window.entities.trust.merge.action.same.name = รวมเป็นหนึ่งเดียว

journal.window.entities.trust.merge.confirm.same.name = รวมเอนทิตีชื่อ "{ $target_name }" ทั้ง 2 รายการเป็นหนึ่งเดียวไหม? เลิกทำไม่ได้ เอนทิตีที่เปิดอยู่จะเก็บรายละเอียดไว้ ส่วนชื่ออื่น อีเมล โน้ต การเชื่อมโยงกับ facet ตัวอย่างเสียง และรูปภาพของทั้งคู่จะรวมเข้าด้วยกัน

journal.window.entities.trust.merge.confirm.same.name.picked = รวมเอนทิตีชื่อ "{ $target_name }" ทั้ง 2 รายการเป็นหนึ่งเดียวไหม? เลิกทำไม่ได้ เอนทิตีที่เลือกจะเก็บรายละเอียดไว้ ส่วนชื่ออื่น อีเมล โน้ต การเชื่อมโยงกับ facet ตัวอย่างเสียง และรูปภาพของทั้งคู่จะรวมเข้าด้วยกัน

journal.window.entities.trust.merge.preview.also.joins.same.name = โน้ต การเชื่อมโยงกับ facet ตัวอย่างเสียง และรูปภาพของทั้งคู่จะรวมเข้าด้วยกัน

journal.window.entities.trust.merge.preview.photo.conflict.same.name = ทั้งคู่มีรูปโปรไฟล์ที่เลือกไว้แล้ว จึงเก็บรูปของเอนทิตีที่เปิดอยู่ไว้

journal.window.entities.trust.merge.preview.photo.conflict.same.name.picked = ทั้งคู่มีรูปโปรไฟล์ที่เลือกไว้แล้ว จึงเก็บรูปของเอนทิตีที่คุณเลือกไว้

journal.window.entities.trust.merge.swap.same.name = เก็บรายละเอียดของเอนทิตีนี้แทน

journal.window.entities.trust.merge.swap.same.name.picked = เก็บรายละเอียดของเอนทิตีที่เลือกแทน

journal.window.facets.activities.unnamed.voices = { $count_quantity ->
       *[other] เสียงที่ยังไม่มีชื่อ { $count } เสียง
    }

journal.window.map.search.unmatched = journal ของคุณจับคู่ผลการค้นหานั้นกับจุดใดจุดหนึ่งบนแผนที่ไม่ได้ จึงแสดงข้อมูลทั้งวัน
