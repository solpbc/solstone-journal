journal.cli.about.os.release.unavailable = about: { $release_file } ใช้งานไม่ได้: { $error }

journal.cli.about.resource.unavailable = อ่านข้อมูลเกี่ยวกับ journal ไม่ได้ ตรวจสอบว่า journal ของคุณกำลังทำงาน แล้วลองอีกครั้ง

journal.cli.about.usage.journal = usage: { $syntax }

journal.cli.about.usage.remote = usage: { $syntax }

journal.cli.check.disk.error = ตรวจสอบพื้นที่ว่างที่ { $path } ไม่ได้: { $message }

journal.cli.check.disk.free = พื้นที่ว่าง { $gb } GB ที่ { $path } (ต้องมี 20 GB)

journal.cli.check.disk.low = journal และโมเดลบนเครื่องต้องใช้พื้นที่ว่างอย่างน้อย 20 GB แต่ { $path } มี { $gb } GB

journal.cli.check.disk.overflow = ค่าพื้นที่ว่างเกินช่วงที่รองรับ

journal.cli.check.feedback = ผลตรวจไม่ตรงกับเครื่องของคุณใช่ไหม? เรายินดีรับแพตช์ที่ { $url }

journal.cli.check.gpu.absent = ไม่พบ GPU ที่ใช้งานได้ โมเดลบนเครื่องที่มาพร้อมกันต้องใช้ GPU จริง

journal.cli.check.gpu.absent.linux = ไม่พบ GPU ที่ใช้งานได้ โมเดลบนเครื่องที่มาพร้อมกันต้องใช้ GPU จริงที่มีหน่วยความจำอย่างน้อย 6 GB

journal.cli.check.gpu.cuda.integrity = สภาพแวดล้อมรันไทม์ CUDA ไม่ผ่านการตรวจสอบความสมบูรณ์

journal.cli.check.gpu.low.linux = GPU { $gpu } มี { $gb } GB โมเดลบนเครื่องที่มาพร้อมกันต้องใช้อย่างน้อย 6 GB

journal.cli.check.gpu.low.windows = GPU { $gpu } มี { $gb } GB โมเดลบนเครื่องที่มาพร้อมกันต้องใช้อย่างน้อย 6 GB

journal.cli.check.gpu.nvidia = NVIDIA GPU ที่มี { $gb } GB

journal.cli.check.gpu.nvidia.cpu = NVIDIA GPU ที่มี { $gb } GB บนเครื่องนี้โมเดลทำงานบน GPU ของคุณ ส่วนการถอดเสียงทำงานบน CPU

journal.cli.check.gpu.nvidia.low = NVIDIA GPU มี { $gb } GB โมเดลบนเครื่องที่มาพร้อมกันต้องใช้อย่างน้อย 6 GB

journal.cli.check.gpu.nvidia.unknown = พบ NVIDIA GPU แต่อ่านค่าหน่วยความจำไม่ได้ จึงไม่ทราบความพร้อมของ GPU

journal.cli.check.gpu.readiness.unknown = ระบุความพร้อมของ GPU ไม่ได้: { $error }

journal.cli.check.gpu.render.permission = มีโหนดเรนเดอร์ของ GPU ใน { $path } แต่บัญชีนี้เปิดไม่ได้ เพิ่มบัญชีของคุณเข้ากลุ่ม render ด้วย `{ $repair }` จากนั้นลงชื่อออกและลงชื่อเข้าใช้อีกครั้ง แล้วรัน `{ $command }` ใหม่

journal.cli.check.gpu.unified = NVIDIA GPU ที่มี { $gb } GB (หน่วยความจำรวม)

journal.cli.check.gpu.unified.cpu = NVIDIA GPU ที่มี { $gb } GB (หน่วยความจำรวม) บนเครื่องนี้โมเดลทำงานบน GPU ของคุณ ส่วนการถอดเสียงทำงานบน CPU

journal.cli.check.gpu.unknown = อ่านหน่วยความจำ GPU ไม่ได้ การคิดบนเครื่องต้องใช้อย่างน้อย 6 GB

journal.cli.check.gpu.vulkan = Vulkan GPU { $gpu } ที่มี { $gb } GB

journal.cli.check.gpu.vulkan.cpu = Vulkan GPU { $gpu } ที่มี { $gb } GB บนเครื่องนี้โมเดลทำงานบน GPU ของคุณ ส่วนการถอดเสียงทำงานบน CPU

journal.cli.check.gpu.vulkan.incomplete = ไม่พบ NVIDIA GPU และการตรวจสอบ Vulkan ยังไม่เสร็จ จึงไม่ทราบความพร้อมของ GPU

journal.cli.check.label.ced = ced

journal.cli.check.label.disk = ดิสก์

journal.cli.check.label.gpu = gpu

journal.cli.check.label.memory = หน่วยความจำ

journal.cli.check.label.platform = แพลตฟอร์ม

journal.cli.check.label.ram = ram

journal.cli.check.label.rfdetr = rfdetr

journal.cli.check.marker.blocked = [ถูกบล็อก]

journal.cli.check.marker.ok = [ok]

journal.cli.check.marker.unknown = [ไม่ทราบ]

journal.cli.check.marker.warn = [คำเตือน]

journal.cli.check.memory.available = หน่วยความจำรวมเพียงพอ แต่ตอนนี้เหลือเพียง { $gb } GB ปิดแอปบางส่วนก่อนโหลดโมเดลบนเครื่อง

journal.cli.check.memory.eligible = หน่วยความจำ { $gb } GB ผ่านเกณฑ์ขั้นต่ำ 16 GB

journal.cli.check.memory.minimum = Apple Silicon ต้องมีหน่วยความจำอย่างน้อย 16 GB สำหรับโมเดลบนเครื่องที่มาพร้อมกัน (Mac เครื่องนี้มี { $gb } GB)

journal.cli.check.memory.unknown = ตรวจสอบหน่วยความจำที่ว่างอยู่ไม่ได้

journal.cli.check.overall.blocked = ยังไม่พร้อม คอมพิวเตอร์เครื่องนี้ยังรันโมเดลบนเครื่องที่มาพร้อมกันไม่ได้

journal.cli.check.overall.ready = พร้อมแล้ว ติดตั้ง journal ต่อได้ตาม { $file }

journal.cli.check.overall.warning = เกือบพร้อมแล้ว (ดูคำเตือนด้านบน) คุณติดตั้ง journal ได้ตาม { $file }

journal.cli.check.platform.apple = Apple Silicon macOS (arm64)

journal.cli.check.platform.intel = ไม่รองรับ Mac ที่ใช้ Intel ใช้ Mac ที่ใช้ Apple Silicon หรือรัน journal บน Linux ที่รองรับ

journal.cli.check.platform.linux = Linux ({ $arch })

journal.cli.check.platform.unsupported = { $os }/{ $arch } ยังรันโมเดลบนเครื่องที่มาพร้อมกันไม่ได้ รองรับ apple silicon macos, x86_64/aarch64 linux และ x86_64/aarch64 windows

journal.cli.check.platform.windows = Windows ({ $arch })

journal.cli.check.ram.low = หน่วยความจำระบบ { $gb } GB ค่อนข้างน้อย แนะนำ 8 GB ขึ้นไป

journal.cli.check.ram.total = หน่วยความจำระบบ { $gb } GB

journal.cli.check.ram.unknown = ตรวจสอบหน่วยความจำระบบไม่ได้

journal.cli.check.title = { $command } — คอมพิวเตอร์เครื่องนี้รัน journal กับโมเดลบนเครื่องที่มาพร้อมกันได้ไหม?

journal.cli.doctor.backlog.backfill.consolidation.failed = อัปเดตเอนทิตีจากประวัติเก่าไม่สำเร็จ: { $error }

journal.cli.doctor.backlog.backfill.consolidation.fix = แก้สาเหตุของข้อผิดพลาดข้างต้น นำ { $path } ออกถ้ามี แล้วเริ่ม journal ของคุณใหม่เพื่อลองอีกครั้ง

journal.cli.doctor.backlog.backfill.consolidation.unreadable = อ่านสถานะการอัปเดตเอนทิตีจากประวัติเก่าไม่ได้: { $error }

journal.cli.doctor.backlog.band = { $recording_count ->
   *[other] กลุ่ม { $band }: ช่วงพร้อม { $recordings } / เหลือ { $recordings_left }, { $output_count ->
       *[other] ผลลัพธ์รายวันพร้อม { $outputs }
    } / เหลือ { $outputs_left }, { $activity_count ->
       *[other] กิจกรรมที่เหลือ { $activities }
    }, { $request_count ->
       *[other] คำขอของเจ้าของ { $requests }
    }, รอสิทธิ์ { $permission }, รอให้ครบเงื่อนไขเบื้องต้น { $prerequisites }
}

journal.cli.doctor.backlog.caught = ตามทันแล้ว

journal.cli.doctor.backlog.caught.capped = { $day_count ->
   *[other] ตามทันแล้ว เสร็จ { $days } วันโดยมี { $unit_count ->
       *[other] งานรายวันที่ถึงขีดจำกัด
    }
}

journal.cli.doctor.backlog.change.recorded = { $name } บันทึกการเปลี่ยนแปลงที่ { $location } แล้ว จัดการการเปลี่ยนแปลงที่บันทึกไว้ก่อนทำวันนั้นใหม่

journal.cli.doctor.backlog.change.started = { $name } อาจเริ่มเปลี่ยนแปลงแล้ว แต่ไม่ได้ยืนยันว่าเสร็จที่ { $location } จัดการการเปลี่ยนแปลงที่ค้างอยู่ก่อนประมวลผลใหม่

journal.cli.doctor.backlog.checked = ตรวจสอบงานล่าสุดแล้ว

journal.cli.doctor.backlog.checked.capped = { $day_count ->
   *[other] ตรวจสอบงานล่าสุดแล้ว เสร็จ { $days } วันโดยมี { $unit_count ->
       *[other] งานรายวันที่ถึงขีดจำกัด
    }
}

journal.cli.doctor.backlog.deferred = { $name } หยุดที่ { $location } ลองใหม่ในรอบหลังจากวันที่บนเครื่องเปลี่ยนได้

journal.cli.doctor.backlog.deferred.reason = { $name } หยุดที่ { $location } ด้วยเหตุผล { $reason } ลองใหม่ในรอบหลังจากวันที่บนเครื่องเปลี่ยนได้

journal.cli.doctor.backlog.eligible = { $name } หยุดที่ { $location } ลองใหม่ในรอบถัดไปที่เข้าเงื่อนไขได้

journal.cli.doctor.backlog.eligible.reason = { $name } หยุดที่ { $location } ด้วยเหตุผล { $reason } ลองใหม่ในรอบถัดไปที่เข้าเงื่อนไขได้

journal.cli.doctor.backlog.empty.date = ไม่มี

journal.cli.doctor.backlog.exhausted = { $name } หยุดที่ { $location } หลังลองใหม่โดยอัตโนมัติ ให้รัน { $command }

journal.cli.doctor.backlog.exhausted.reason = { $name } หยุดที่ { $location } ด้วยเหตุผล { $reason } หลังลองใหม่โดยอัตโนมัติ ให้รัน { $command }

journal.cli.doctor.backlog.hold.retry = { $day }: { $reason } (ลอง { $unit } อีกครั้ง)

journal.cli.doctor.backlog.inventory.partial.current = { $quantity ->
   *[other] ตรวจแล้ว { $inspected } จาก { $total } วัน ตั้งแต่ { $oldest } ถึง { $newest } ณ { $as_of }; { $bands }; ตรวจไม่ครบ; เว้นไว้: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.current.clear = { $quantity ->
   *[other] ตรวจแล้ว { $inspected } จาก { $total } วัน ตั้งแต่ { $oldest } ถึง { $newest } ณ { $as_of }; { $bands }; ตรวจไม่ครบ
}

journal.cli.doctor.backlog.inventory.partial.last = { $quantity ->
   *[other] ตรวจแล้ว { $inspected } จาก { $total } วัน ตั้งแต่ { $oldest } ถึง { $newest } ณ { $as_of }; { $bands }; ตรวจไม่ครบ; ความคืบหน้าล่าสุดที่ทราบ; เว้นไว้: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.last.clear = { $quantity ->
   *[other] ตรวจแล้ว { $inspected } จาก { $total } วัน ตั้งแต่ { $oldest } ถึง { $newest } ณ { $as_of }; { $bands }; ตรวจไม่ครบ; ความคืบหน้าล่าสุดที่ทราบ
}

journal.cli.doctor.backlog.inventory.whole.current = { $quantity ->
   *[other] ตรวจแล้ว { $inspected } จาก { $total } วัน ตั้งแต่ { $oldest } ถึง { $newest } ณ { $as_of }; { $bands }; ตรวจสอบทั้ง journal; เว้นไว้: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.current.clear = { $quantity ->
   *[other] ตรวจแล้ว { $inspected } จาก { $total } วัน ตั้งแต่ { $oldest } ถึง { $newest } ณ { $as_of }; { $bands }; ตรวจสอบทั้ง journal
}

journal.cli.doctor.backlog.inventory.whole.last = { $quantity ->
   *[other] ตรวจแล้ว { $inspected } จาก { $total } วัน ตั้งแต่ { $oldest } ถึง { $newest } ณ { $as_of }; { $bands }; ตรวจสอบทั้ง journal; ความคืบหน้าล่าสุดที่ทราบ; เว้นไว้: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.last.clear = { $quantity ->
   *[other] ตรวจแล้ว { $inspected } จาก { $total } วัน ตั้งแต่ { $oldest } ถึง { $newest } ณ { $as_of }; { $bands }; ตรวจสอบทั้ง journal; ความคืบหน้าล่าสุดที่ทราบ
}

journal.cli.doctor.backlog.pending = รอดำเนินการ: { $days }

journal.cli.doctor.backlog.pending.counts = { $pending_count ->
   *[other] รอดำเนินการ { $pending } วัน ค้างอยู่ { $stuck } { $stuck_count ->
       *[other] วัน
    }
}

journal.cli.doctor.backlog.pending.oldest = { $pending_count ->
   *[other] รอดำเนินการ { $pending } วัน ค้างอยู่ { $stuck } { $stuck_count ->
       *[other] วัน
    }; วันที่เก่าสุดที่ยังไม่เสร็จ { $day }
}

journal.cli.doctor.backlog.resolve = { $name } หยุดที่ { $location } แก้ข้อขัดแย้งก่อนประมวลผลวันก่อนหน้าใหม่

journal.cli.doctor.backlog.resolve.reason = { $name } หยุดที่ { $location } ด้วยเหตุผล { $reason } แก้ข้อขัดแย้งก่อนประมวลผลวันก่อนหน้าใหม่

journal.cli.doctor.backlog.retry = { $name } หยุดที่ { $location } ให้รัน { $command }

journal.cli.doctor.backlog.retry.reason = { $name } หยุดที่ { $location } ด้วยเหตุผล { $reason } ให้รัน { $command }

journal.cli.doctor.backlog.review.started = { $name } อาจเริ่มเปลี่ยนผลการตรวจทานเอนทิตีแล้ว แต่ไม่ได้ยืนยันว่าเสร็จที่ { $location } จัดการการเปลี่ยนแปลงที่ค้างอยู่ก่อนประมวลผลใหม่

journal.cli.doctor.backlog.stuck = ค้างอยู่: { $days }

journal.cli.doctor.backlog.unfinished = { $activity_count ->
   *[other] ประมวลผลกิจกรรม { $activities } รายการใน { $days } { $day_count ->
       *[other] วันที่ทำเสร็จแล้ว
    } ไม่สำเร็จ
}

journal.cli.doctor.backlog.unknown = ไม่ทราบ: { $days }

journal.cli.doctor.backlog.unknown.count = { $quantity ->
   *[other] ระบุได้ไม่ครบ ไม่ทราบสถานะ { $days } วัน
}

journal.cli.doctor.backup.association = { $association ->
    [unbound] ไม่ทราบว่าเชื่อมกับการตั้งค่าใด เป็นประวัติเท่านั้น
    [unknown] ไม่มีข้อมูลการเชื่อมโยงกับการตั้งค่าปัจจุบัน
    [superseded] มีการตั้งค่าใหม่แทนแล้ว เป็นประวัติเท่านั้น
    [current] ตรงกับการตั้งค่าที่เลือก
   *[invalid] ไม่มีข้อมูลการเชื่อมโยงกับการตั้งค่าที่บันทึกไว้
}

journal.cli.doctor.backup.attempt.incomplete = { $outcome ->
    [success] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกสำเร็จเมื่อ { $date }; ไม่ได้คัดลอกบางไฟล์; { $history }; { $association }
    [incomplete] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกไม่ครบเมื่อ { $date }; ไม่ได้คัดลอกบางไฟล์; { $history }; { $association }
   *[failed] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: ไม่สำเร็จเมื่อ { $date }; ไม่ได้คัดลอกบางไฟล์; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.locked = { $outcome ->
    [success] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกสำเร็จเมื่อ { $date }; คลังข้อมูลถูกล็อก; { $history }; { $association }
    [incomplete] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกไม่ครบเมื่อ { $date }; คลังข้อมูลถูกล็อก; { $history }; { $association }
   *[failed] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: ไม่สำเร็จเมื่อ { $date }; คลังข้อมูลถูกล็อก; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.ordinary = { $outcome ->
    [success] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกสำเร็จเมื่อ { $date }; { $history }; { $association }
    [incomplete] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกไม่ครบเมื่อ { $date }; { $history }; { $association }
   *[failed] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: ไม่สำเร็จเมื่อ { $date }; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.refused = { $outcome ->
    [success] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกสำเร็จเมื่อ { $date }; คีย์สำรองข้อมูลถูกปฏิเสธ; { $history }; { $association }
    [incomplete] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกไม่ครบเมื่อ { $date }; คีย์สำรองข้อมูลถูกปฏิเสธ; { $history }; { $association }
   *[failed] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: ไม่สำเร็จเมื่อ { $date }; คีย์สำรองข้อมูลถูกปฏิเสธ; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.timeout = { $outcome ->
    [success] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกสำเร็จเมื่อ { $date }; หมดเวลา; { $history }; { $association }
    [incomplete] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกไม่ครบเมื่อ { $date }; หมดเวลา; { $history }; { $association }
   *[failed] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: ไม่สำเร็จเมื่อ { $date }; หมดเวลา; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.unknown = { $outcome ->
    [success] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกสำเร็จเมื่อ { $date }; ไม่ทราบสาเหตุ; { $history }; { $association }
    [incomplete] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: คัดลอกไม่ครบเมื่อ { $date }; ไม่ทราบสาเหตุ; { $history }; { $association }
   *[failed] เปิดการสำรองข้อมูลอยู่ ครั้งล่าสุดที่บันทึก: ไม่สำเร็จเมื่อ { $date }; ไม่ทราบสาเหตุ; { $history }; { $association }
}

journal.cli.doctor.backup.date.unknown = ไม่ทราบวันที่

journal.cli.doctor.backup.details = เปิดการสำรองข้อมูลหรือสถานะใน journal ของคุณเพื่อดูรายละเอียด

journal.cli.doctor.backup.history.incomplete.dated = { $quantity ->
   *[other] คัดลอกสำเร็จล่าสุด (ประวัติ): สแนปช็อต { $snapshot } เมื่อ { $date } ผ่านมา { $seconds } วินาที; คัดลอกไม่ครบ ไม่ได้คัดลอกบางไฟล์; ไม่ทราบความครอบคลุมและผลการตรวจยืนยันปัจจุบัน
}

journal.cli.doctor.backup.history.incomplete.undated = คัดลอกสำเร็จล่าสุด (ประวัติ): สแนปช็อต { $snapshot } เมื่อ { $date } ไม่ทราบเวลาที่ผ่านไป; คัดลอกไม่ครบ ไม่ได้คัดลอกบางไฟล์; ไม่ทราบความครอบคลุมและผลการตรวจยืนยันปัจจุบัน

journal.cli.doctor.backup.history.success.dated = { $quantity ->
   *[other] คัดลอกสำเร็จล่าสุด (ประวัติ): สแนปช็อต { $snapshot } เมื่อ { $date } ผ่านมา { $seconds } วินาที; ไม่ทราบความครอบคลุมและผลการตรวจยืนยันปัจจุบัน
}

journal.cli.doctor.backup.history.success.undated = คัดลอกสำเร็จล่าสุด (ประวัติ): สแนปช็อต { $snapshot } เมื่อ { $date } ไม่ทราบเวลาที่ผ่านไป; ไม่ทราบความครอบคลุมและผลการตรวจยืนยันปัจจุบัน

journal.cli.doctor.backup.history.unknown = ไม่ทราบว่าคัดลอกสำเร็จล่าสุดเมื่อใด

journal.cli.doctor.backup.invalid.history = เปิดการสำรองข้อมูลอยู่ ไม่มีข้อมูลสถานะที่บันทึกไว้; { $history }

journal.cli.doctor.backup.paused.history = คุณพักการสำรองข้อมูลไว้ตั้งแต่ { $date }; { $history }

journal.cli.doctor.backup.snapshot.unknown = ไม่ทราบ

journal.cli.doctor.backup.status.invalid.pause = ไม่มีข้อมูลสถานะการสำรองข้อมูล: การตั้งค่าการพักไม่ถูกต้อง

journal.cli.doctor.backup.status.invalid.settings = ไม่มีข้อมูลสถานะการสำรองข้อมูล: การตั้งค่าการสำรองข้อมูลไม่ถูกต้อง

journal.cli.doctor.backup.status.invalid.switch = ไม่มีข้อมูลสถานะการสำรองข้อมูล: การตั้งค่าเปิด/ปิดไม่ถูกต้อง

journal.cli.doctor.backup.status.no.attempt = เปิดการสำรองข้อมูลอยู่ ยังไม่มีบันทึกการสำรอง

journal.cli.doctor.backup.status.off = ปิดการสำรองข้อมูลอยู่

journal.cli.doctor.backup.status.unavailable.journal = ไม่มีข้อมูลสถานะการสำรองข้อมูล: อ่าน journal ไม่ได้

journal.cli.doctor.backup.status.unavailable.settings = ไม่มีข้อมูลสถานะการสำรองข้อมูล: อ่านการตั้งค่าไม่ได้

journal.cli.doctor.backup.status.unconfigured = ยังไม่ได้ตั้งค่าการสำรองข้อมูล

journal.cli.doctor.brain.age.unknown = ไม่ทราบ

journal.cli.doctor.brain.no.component = ไม่มี

journal.cli.doctor.brain.report = { $headline }; { $state_key }={ $state }; { $reason_key }={ $reason }; { $component_key }={ $component }; { $age_key }={ $age }

journal.cli.doctor.brain.unknown = ไม่ทราบ: ไม่มีข้อมูลสถานะ brain

journal.cli.doctor.brain.unknown.reason = ไม่ทราบ: { $reason }

journal.cli.doctor.capture.health.active = { $rollup }; แอป { $brand } บนอุปกรณ์ทุกเครื่องที่เพิ่มข้อมูลลงใน journal ของคุณเป็นเวอร์ชันล่าสุด

journal.cli.doctor.capture.health.data.unavailable = { $rollup }; ไม่มีข้อมูลกิจกรรมของอุปกรณ์

journal.cli.doctor.capture.health.inspect = เปิด { $health_path } เพื่อตรวจสอบอุปกรณ์แต่ละเครื่อง

journal.cli.doctor.capture.health.no.senders = { $rollup }; แอป { $brand } ยังไม่ได้เพิ่มข้อมูลลงใน journal ของคุณ

journal.cli.doctor.capture.health.quiet = { $rollup }; ไม่มีบันทึกการปฏิเสธการอัปโหลด ดูเวลาที่ส่งถึงล่าสุดในรายการอุปกรณ์

journal.cli.doctor.capture.health.registry.unavailable = { $rollup }; ไม่มีรายการอุปกรณ์

journal.cli.doctor.capture.recent = แอป { $brand } บน { $client } เพิ่มข้อมูลล่าสุดเมื่อ { $hours } ชม. ที่แล้ว

journal.cli.doctor.capture.recent.sources = { $quantity ->
   *[other] แอป { $brand } บน { $client } เพิ่มข้อมูลล่าสุดเมื่อ { $hours } ชม. ที่แล้ว ({ $sources } ต้องตรวจสอบ)
}

journal.cli.doctor.capture.rollup = { $rollup }; { $devices }

journal.cli.doctor.capture.sources = แอป { $brand } บน { $client } มีปัญหาในการเพิ่ม { $sources }

journal.cli.doctor.capture.trouble = แอป { $brand } บน { $client } มีปัญหาในการเพิ่มข้อมูล

journal.cli.doctor.capture.trouble.sources = { $quantity ->
   *[other] แอป { $brand } บน { $client } มีปัญหาในการเพิ่มข้อมูล ({ $sources } ต้องตรวจสอบ)
}

journal.cli.doctor.check.deferred = ชุดการตรวจสอบที่เลื่อนออกไป: { $set }

journal.cli.doctor.client.binding.active = ข้อมูลไคลเอนต์ที่ใช้งานอยู่ { $records } รายการ; ไม่ได้ผูก 0 รายการ; ยึดการผูก { $certificate_term } เป็นหลัก

journal.cli.doctor.client.delivery.stall.activity.unavailable = ไม่มีข้อมูลกิจกรรมของอุปกรณ์

journal.cli.doctor.client.delivery.stall.inspect = เปิด { $health_path } เพื่อตรวจสอบการอัปโหลดที่ถูกปฏิเสธ

journal.cli.doctor.client.delivery.stall.list.unavailable = ไม่มีรายการอุปกรณ์

journal.cli.doctor.client.delivery.stall.no.senders = แอป { $brand } ยังไม่ได้เพิ่มข้อมูลลงใน journal ของคุณ

journal.cli.doctor.client.delivery.stall.quiet = ไม่มีบันทึกการปฏิเสธการอัปโหลด ดูเวลาที่ส่งถึงล่าสุดในรายการอุปกรณ์

journal.cli.doctor.client.ingest.health.healthy = ไม่มีอุปกรณ์ที่รับข้อมูลไม่สำเร็จ

journal.cli.doctor.client.ingest.health.rejection = รับข้อมูลจากอุปกรณ์ { $device } ไม่สำเร็จ: { $reason }, { $attempts }x ตั้งแต่ { $since }

journal.cli.doctor.client.ingest.health.repair = อัปเดตหรือเริ่มอุปกรณ์ใหม่ แล้วยืนยันว่าการอัปโหลดที่ถูกต้องล้างสถานะการปฏิเสธ

journal.cli.doctor.client.transport.refusal.healthy = ไม่มีคำขอจากอุปกรณ์ที่ถูกปฏิเสธใน 7 วันที่ผ่านมา

journal.cli.doctor.client.transport.refusal.repair = การเชื่อมต่อกำลังรับงานเต็ม ยังไม่หลุด หากเกิดซ้ำให้รายงาน

journal.cli.doctor.clients.ledger.unavailable = ไม่มีข้อมูลทะเบียนไคลเอนต์ที่ได้รับอนุญาต: { $reason }

journal.cli.doctor.config.dir.readable.config.unwritable = เขียนไปยังไดเรกทอรีการกำหนดค่าบริการไม่ได้: { $path }

journal.cli.doctor.config.dir.readable.config.will.create = เขียนโฮมไดเรกทอรีได้ การติดตั้งจะสร้าง { $path }

journal.cli.doctor.config.dir.readable.config.writable = เขียนได้ทั้งโฮมไดเรกทอรีและไดเรกทอรีการกำหนดค่าบริการ ({ $path })

journal.cli.doctor.config.dir.readable.home.missing = ไม่มีโฮมไดเรกทอรี: { $path }

journal.cli.doctor.config.dir.readable.home.unusable = โฮมไดเรกทอรีอ่านและเขียนไม่ได้: { $path }

journal.cli.doctor.config.dir.readable.owner.unavailable = ไม่พบไดเรกทอรีฐานของเจ้าของ: { $error }

journal.cli.doctor.config.dir.readable.owner.windows = อ่านไดเรกทอรีฐานของเจ้าของบน Windows ได้จาก Windows เท่านั้น

journal.cli.doctor.config.restore = ซ่อมแซมหรือกู้คืน { $config_file } จากข้อมูลสำรอง

journal.cli.doctor.context.failed = doctor ระบุบริบทไม่ได้: { $error }

journal.cli.doctor.default.stt.ready.backend = ตั้งค่าแบ็กเอนด์เป็น { $backend } จึงไม่ต้องตรวจความพร้อมของ parakeet

journal.cli.doctor.default.stt.ready.download = ยังไม่ได้ดาวน์โหลดโมเดล parakeet { $coreml } ใช้คำสั่งนี้เพื่อดาวน์โหลด: { $models_command }

journal.cli.doctor.default.stt.ready.other.model.ready = โมเดล parakeet พร้อมใช้งานที่ { $path }

journal.cli.doctor.default.stt.ready.unsupported = แพลตฟอร์มนี้ไม่รองรับ parakeet

journal.cli.doctor.delivery.rejected = journal ปฏิเสธการอัปโหลดจาก { $client }

journal.cli.doctor.delivery.rejected.sources = { $quantity ->
   *[other] journal ปฏิเสธการอัปโหลดจาก { $client } ({ $sources } ต้องตรวจสอบ)
}

journal.cli.doctor.device.day.listing.chronicle.error = ไม่มีข้อมูลสตรีมข้อมูลของอุปกรณ์: อ่าน chronicle ไม่ได้: { $error }

journal.cli.doctor.device.day.listing.continuity.error = ไม่มีข้อมูลสตรีมข้อมูลของอุปกรณ์: อ่านข้อมูลความต่อเนื่องของสตรีมไม่ได้: { $error }

journal.cli.doctor.device.day.listing.continuity.malformed = ไม่มีข้อมูลสตรีมข้อมูลของอุปกรณ์: อ่านข้อมูลความต่อเนื่องของสตรีมไม่ได้ เพราะรายการมีรูปแบบผิดหรือไม่รองรับ

journal.cli.doctor.device.day.listing.fault = วันที่ { $day } สตรีมข้อมูล { $stream } อุปกรณ์ { $device }: { $reason }

journal.cli.doctor.device.day.listing.readable = journal อ่านข้อมูล { $days } วันล่าสุดของอุปกรณ์ที่ผูกไว้ทุกเครื่องได้

journal.cli.doctor.device.day.listing.record.line = ไม่มีข้อมูลสตรีมข้อมูลของอุปกรณ์: อ่านทะเบียนสตรีมไม่ได้: รายการสตรีม { $record } มีรูปแบบผิด: ข้อมูลใน { $path } บรรทัด { $line } มีรูปแบบผิด

journal.cli.doctor.device.day.listing.record.malformed = ไม่มีข้อมูลสตรีมข้อมูลของอุปกรณ์: อ่านทะเบียนสตรีมไม่ได้: รายการสตรีม { $record } มีรูปแบบผิด: ข้อมูลใน { $path } มีรูปแบบผิด

journal.cli.doctor.device.day.listing.registry.error = ไม่มีข้อมูลสตรีมข้อมูลของอุปกรณ์: อ่านทะเบียนสตรีมไม่ได้: { $error }

journal.cli.doctor.device.day.listing.repair = อุปกรณ์ที่ซิงก์ข้อมูลวันนั้นได้รับแจ้งว่า journal อ่านข้อมูลไม่ได้ แอป { $brand } ที่เก่ากว่ารุ่นแก้ไข 2026-09 จะแสดงว่าออฟไลน์ ตรวจสอบช่วงข้อมูลและ { $events_file } ของแต่ละช่วงในไดเรกทอรีสตรีมข้อมูลที่ระบุ

journal.cli.doctor.device.day.listing.streams.unbound = ไม่มีสตรีมข้อมูลของอุปกรณ์ที่ผูกไว้

journal.cli.doctor.device.refusal.count = { $quantity ->
   *[other] คำขอจากอุปกรณ์ { $device } ถูกปฏิเสธ: { $reason }, { $attempts }x จนถึง { $last_seen }
}

journal.cli.doctor.devices.absent = ไม่มีอุปกรณ์ที่ลงทะเบียน

journal.cli.doctor.devices.more = { $devices }{ $separator }+อีก { $extra }

journal.cli.doctor.devices.unavailable = ไม่มีข้อมูลอุปกรณ์: { $error }

journal.cli.doctor.disk.space.layout.unsupported = รากการติดตั้งที่พบไม่ใช่โครงสร้างไดเรกทอรีการติดตั้งตามรูปแบบ

journal.cli.doctor.disk.space.package.install = การอัปเดตจะแทนที่แพ็กเกจที่ติดตั้งไว้ที่เดิม จึงไม่ต้องใช้สำเนาที่สอง

journal.cli.doctor.disk.space.root.unresolved = ระบุรากการติดตั้งจากไดเรกทอรี bin ของการติดตั้งไม่ได้: { $path }

journal.cli.doctor.disk.space.size.overflow = ขนาดโครงสร้างการติดตั้งที่ { $path } เกินช่วงที่รองรับ

journal.cli.doctor.disk.space.size.unreadable = วัดขนาดโครงสร้างการติดตั้งที่ { $path } ไม่ได้: { $error }

journal.cli.doctor.disk.space.space.available = พื้นที่ว่าง { $free_gib } { $gib } ในระบบไฟล์ที่เก็บ { $path } (ต้องมี { $required_gib } { $gib } สำหรับสำเนาที่สองของการติดตั้งนี้และพื้นที่เผื่อ)

journal.cli.doctor.disk.space.space.inspect = ตรวจสอบพื้นที่ว่างที่ { $path } ไม่ได้: { $error }

journal.cli.doctor.disk.space.space.low = พื้นที่ว่างเพียง { $free_gib } { $gib } ในระบบไฟล์ที่เก็บ { $path }; ต้องมี { $required_gib } { $gib } สำหรับสำเนาที่สองของการติดตั้งนี้และพื้นที่เผื่อ

journal.cli.doctor.disk.space.space.unreadable = อ่านค่าพื้นที่ว่างที่ { $path } ไม่ได้

journal.cli.doctor.durability.action.recovered = ไม่ต้องดำเนินการใด ๆ รายการที่กู้คืนอยู่ข้างต้นฉบับและแสดงไว้ที่นี่

journal.cli.doctor.durability.action.refused = journal จะไม่เริ่มทำงานจนกว่าจะจัดการปัญหานี้ แต่ละบรรทัดด้านบนระบุว่าปัญหาจะหายหลังเริ่มคอมพิวเตอร์ใหม่หรือต้องขอความช่วยเหลือ

journal.cli.doctor.durability.action.unreadable = ตรวจสอบพาธใต้ "ตรวจสอบไม่ได้" รายการใดที่กู้คืนแล้วจะอยู่ข้างต้นฉบับและแสดงไว้ที่นี่

journal.cli.doctor.durability.admission.helper = { $finding ->
    [exited] รุ่น { $generation } รายการรับเข้า { $admission }: โปรแกรมช่วย { $identity } ออกจากการทำงานแล้ว
    [escalated] รุ่น { $generation } รายการรับเข้า { $admission }: โปรแกรมช่วย { $identity } ถูกยุติ (ยกระดับเป็นบังคับยุติ)
    [retired] รุ่น { $generation } รายการรับเข้า { $admission }: โปรแกรมช่วย { $identity } ถูกยุติ
    [unacknowledged] รุ่น { $generation } รายการรับเข้า { $admission }: โปรแกรมช่วย { $identity } ไม่เคยตอบรับ
    [spawn] รุ่น { $generation } รายการรับเข้า { $admission }: เริ่มโปรแกรมช่วย { $identity } ไม่สำเร็จ
    [unidentified] รุ่น { $generation } รายการรับเข้า { $admission }: ไม่ทราบตัวตนของโปรแกรมช่วย { $identity }
    [rejected] รุ่น { $generation } รายการรับเข้า { $admission }: ปฏิเสธและเก็บสถานะสิ้นสุดของโปรแกรมช่วย { $identity } แล้ว
   *[reused] รุ่น { $generation } รายการรับเข้า { $admission }: บัญชีอื่นนำ PID ของโปรแกรมช่วย { $identity } ไปใช้แล้ว
}

journal.cli.doctor.durability.admission.service = { $finding ->
    [exited] รุ่น { $generation } รายการรับเข้า { $admission }: บริการ { $identity } ออกจากการทำงานแล้ว
    [escalated] รุ่น { $generation } รายการรับเข้า { $admission }: บริการ { $identity } ถูกยุติ (ยกระดับเป็นบังคับยุติ)
    [retired] รุ่น { $generation } รายการรับเข้า { $admission }: บริการ { $identity } ถูกยุติ
    [unacknowledged] รุ่น { $generation } รายการรับเข้า { $admission }: บริการ { $identity } ไม่เคยตอบรับ
    [spawn] รุ่น { $generation } รายการรับเข้า { $admission }: เริ่มบริการ { $identity } ไม่สำเร็จ
    [unidentified] รุ่น { $generation } รายการรับเข้า { $admission }: ไม่ทราบตัวตนของบริการ { $identity }
    [rejected] รุ่น { $generation } รายการรับเข้า { $admission }: ปฏิเสธและเก็บสถานะสิ้นสุดของบริการ { $identity } แล้ว
   *[reused] รุ่น { $generation } รายการรับเข้า { $admission }: บัญชีอื่นนำ PID ของบริการ { $identity } ไปใช้แล้ว
}

journal.cli.doctor.durability.clean = ไม่มีบันทึกการกู้คืนให้รายงาน

journal.cli.doctor.durability.clean.outstanding = { $quantity ->
   *[other] ไม่มีบันทึกการกู้คืนให้รายงาน รอบล่าสุด (รุ่น { $generation }) ยังมีการเริ่มโปรเซสค้างอยู่ { $launches } ครั้ง
}

journal.cli.doctor.durability.closed = { $quantity ->
   *[other] รอบที่เริ่มเป็นรุ่น { $successor } (unix { $time }) ปิดรุ่น { $generation } แล้ว: รายการรับเข้า { $total } รายการ ออกจากการทำงานแล้ว { $exited } รายการ journal หยุด { $retired } รายการ ไม่เคยได้รับอนุญาต { $never } รายการ
}

journal.cli.doctor.durability.closed.restarted = { $quantity ->
   *[other] รอบที่เริ่มเป็นรุ่น { $successor } (unix { $time }) ปิดรุ่น { $generation } แล้ว: รายการรับเข้า { $total } รายการ ออกจากการทำงานแล้ว { $exited } รายการ journal หยุด { $retired } รายการ ไม่เคยได้รับอนุญาต { $never } รายการ; คอมพิวเตอร์เริ่มทำงานใหม่แล้วหลังจากนั้น
}

journal.cli.doctor.durability.heading.aside = รายการบันทึกที่เว้นไว้ ({ $count }):

journal.cli.doctor.durability.heading.closed = รอบที่ปิดด้วยการเริ่มในภายหลัง ({ $count }):

journal.cli.doctor.durability.heading.refused = รอบที่ถูกปฏิเสธการเริ่ม ({ $count }):

journal.cli.doctor.durability.heading.unreadable = ตรวจสอบไม่ได้ ({ $count }):

journal.cli.doctor.durability.heading.unresolved = รอบที่หยุดไม่สมบูรณ์ ({ $count }):

journal.cli.doctor.durability.more = ... และอีก { $count } รายการ

journal.cli.doctor.durability.outstanding = { $quantity ->
   *[other] รอบล่าสุด (รุ่น { $generation }) ยังมีการเริ่มโปรเซสค้างอยู่ { $launches } ครั้ง
}

journal.cli.doctor.durability.refusal.restart = รุ่น { $generation }: บันทึกโปรเซสที่เริ่มโดยการยุติสูญหาย journal จึงจะไม่เริ่มทำงาน ปัญหาจะหายหลังเริ่มคอมพิวเตอร์ใหม่

journal.cli.doctor.durability.refusal.support = รุ่น { $generation }: บันทึกโปรเซสที่เริ่มโดยการยุติสูญหาย journal จึงจะไม่เริ่มทำงาน ปัญหาจะไม่หายเอง ต้องขอความช่วยเหลือจากฝ่ายช่วยเหลือ

journal.cli.doctor.durability.unresolved = รุ่น { $generation }: { $reason }

journal.cli.doctor.executable.directory = ระบุไดเรกทอรีของไฟล์ปฏิบัติการไม่ได้: { $path }

journal.cli.doctor.execution.error = ดำเนินการตรวจสอบไม่สำเร็จ: { $kind }

journal.cli.doctor.execution.error.detail = ดำเนินการตรวจสอบไม่สำเร็จ: { $kind }: { $error }

journal.cli.doctor.facet.fix = { $unrouted_quantity ->
   *[other] ไม่พบช่วงดังกล่าวในรายการกิจกรรม ตรวจสอบการกำหนด facet ด้วย `{ $doctor_command }` และรอบการทำงานล่าสุดของ sense ด้วย `{ $logs_command }`
}

journal.cli.doctor.facet.no.active = ไม่มีช่วงที่ใช้งานอยู่ในกลุ่มวันล่าสุด

journal.cli.doctor.facet.routed = { $active_quantity ->
   *[other] ช่วงที่ใช้งานอยู่ตั้งแต่ { $since } ถูกจัดเข้า facet { $routed } จาก { $active } ช่วง
}

journal.cli.doctor.facet.unrouted = { $active_quantity ->
   *[other] ช่วงที่ใช้งานอยู่ตั้งแต่ { $since } จำนวน { $unrouted } จาก { $active } ช่วง { $unrouted_quantity ->
       *[other] ยังไม่ได้จัดเข้า facet ใด
    }
}

journal.cli.doctor.help = usage: { $syntax }{ $line_break }{ $line_break }เรียกใช้การวินิจฉัย { $brand }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent }{ $help_option }{ $help_gap }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $indent }{ $verbose_option }{ $verbose_gap }แสดงผลการตรวจสอบทุกรายการ{ $line_break }{ $indent }{ $json_option }{ $json_gap }แสดงผลเป็น JSON แทนข้อความ{ $line_break }{ $indent }{ $jsonl_option }{ $jsonl_gap }แสดงเหตุการณ์เป็น JSON หนึ่งรายการต่อบรรทัดแทนข้อความ{ $line_break }{ $indent }{ $port_option }{ $port_gap }พอร์ตที่จะตรวจสอบ (ค่าเริ่มต้น: { $port }){ $line_break }{ $indent }{ $readiness_option }{ $readiness_gap }รันชุดตรวจความพร้อมก่อนตั้งค่า{ $line_break }{ $line_break }หากใช้ "{ $command }" ไม่ได้ ให้สร้าง doctor แบบเนทีฟจากชุดซอร์สที่เช็กเอาต์นี้:{ $line_break }{ $build_command }

journal.cli.doctor.holds.partition = พาร์ทิชัน { $partition } ถูกพักไว้

journal.cli.doctor.holds.partition.stopped = พาร์ทิชัน { $partition } กำลังทำงานเมื่อ journal หยุด เมื่อเริ่มครั้งถัดไป journal จะพักพาร์ทิชันนี้ไว้จนกว่าโปรเซสของพาร์ทิชันจะสิ้นสุด

journal.cli.doctor.holds.record.empty = ไฟล์รายการว่างเปล่า

journal.cli.doctor.holds.record.filename = ชื่อไฟล์พาร์ทิชันในไดเรกทอรีขอบเขตไม่ถูกต้อง journal ยังคงอ่านไฟล์เป็นรายการงาน

journal.cli.doctor.holds.record.invalid = แยกวิเคราะห์รายการไม่ได้: { $error }

journal.cli.doctor.holds.record.stray = พบรายการที่ไม่ใช่ไฟล์รายการข้อมูลในไดเรกทอรีขอบเขต

journal.cli.doctor.holds.record.unreadable = อ่านรายการไม่ได้: { $error }

journal.cli.doctor.holds.remove = นำ { $path } ออก: ไม่ได้พักข้อมูลใดไว้

journal.cli.doctor.holds.scope.unknown = ไม่รู้จักรูปแบบไดเรกทอรีขอบเขต journal ยังคงพักงานทั้งหมดที่บันทึกไว้ในนั้น

journal.cli.doctor.holds.scope.unreadable = แสดงรายการในไดเรกทอรีขอบเขตไม่ได้: { $error }

journal.cli.doctor.holds.stray = พบรายการที่ไม่ใช่ไดเรกทอรีในพาธของงานระหว่างดำเนินการในคิว

journal.cli.doctor.holds.unreadable = แสดงรายการในไดเรกทอรีของงานที่พักระหว่างดำเนินการไม่ได้: { $error }

journal.cli.doctor.index.fix.checking = ระบบค้นหากำลังตรวจสอบเอง และจะสร้างดัชนีใหม่หากยืนยันว่าดัชนีเสียหาย รัน { $command } เพื่อดูรายละเอียด

journal.cli.doctor.index.fix.deletions = ระบบค้นหาจะลองนำรายการเหล่านี้ออกต่อไป รัน { $command } เพื่อดูรายละเอียด

journal.cli.doctor.index.fix.errors = รัน { $command } แล้วตรวจสอบข้อผิดพลาด

journal.cli.doctor.index.fix.failed.files = ระบบค้นหาจะลองอัปเดตเหล่านี้อีกครั้งในการตรวจสอบประจำวัน รัน { $command } เพื่อดูรายละเอียด

journal.cli.doctor.index.fix.failed.work = ระบบค้นหาจะลองทำงานนี้อีกครั้งทุกชั่วโมง รัน { $command } เพื่อดูรายละเอียด

journal.cli.doctor.index.fix.full = รัน { $command }

journal.cli.doctor.index.fix.rebuild = ระบบค้นหาจะสร้างดัชนีใหม่จาก journal ของคุณเมื่อยืนยันว่าดัชนีเสียหาย หากปัญหายังอยู่ ให้รัน { $command }

journal.cli.doctor.index.fix.reset = รัน { $command }

journal.cli.doctor.index.fix.upgrade = อัปเดต { $brand } เป็นเวอร์ชันล่าสุด

journal.cli.doctor.index.fix.warnings = รัน { $command } แล้วตรวจสอบคำเตือน

journal.cli.doctor.journal.absent = ไม่มี journal บนเครื่อง

journal.cli.doctor.journal.caught.up.backlog.unavailable = ระบุได้ไม่ครบ อ่านงานค้างไม่ได้: { $error }

journal.cli.doctor.journal.caught.up.chronicle.entry.unavailable = ระบุได้ไม่ครบ อ่านรายการ chronicle ไม่ได้: { $error }

journal.cli.doctor.journal.caught.up.chronicle.unavailable = ระบุได้ไม่ครบ อ่าน chronicle ไม่ได้: { $error }

journal.cli.doctor.journal.caught.up.configs.unavailable = ระบุได้ไม่ครบ อ่านการกำหนดค่ารายวันไม่ได้: { $error }

journal.cli.doctor.journal.caught.up.coverage.unavailable = ระบุความครอบคลุมของงานรายวันใน { $day } ไม่ได้: { $error }

journal.cli.doctor.journal.caught.up.definitions.unavailable = ระบุได้ไม่ครบ ไม่พบข้อกำหนดการประมวลผลรายวัน: { $error }

journal.cli.doctor.journal.caught.up.facets.day.unavailable = ระบุได้ไม่ครบ ตรวจสอบ facet ที่ใช้งานอยู่สำหรับ { $day } ไม่ได้: { $error }

journal.cli.doctor.journal.caught.up.facets.unavailable = ระบุได้ไม่ครบ อ่าน facet ไม่ได้: { $error }

journal.cli.doctor.journal.caught.up.inspect = เปิดสถานะเพื่อดูงานที่รอและการยืนยันค่าใช้จ่าย (ถ้ามี) ประมวลผลวันก่อนหน้าอีกครั้งเพื่อให้ทำก่อนงานอื่นหลังจากวันนี้

journal.cli.doctor.journal.caught.up.inventory.fix = เปิดสถานะเพื่อดูงานที่รอและขั้นตอนถัดไป

journal.cli.doctor.journal.caught.up.inventory.unavailable = ไม่มีผลการตรวจสอบทั้ง journal: { $error }

journal.cli.doctor.journal.caught.up.inventory.waiting = การตรวจสอบทั้ง journal ยังไม่รายงานผล

journal.cli.doctor.journal.caught.up.outside.backlog = งานรายวันที่อยู่นอกงานค้างช่วงล่าสุดเมื่อ { $day }

journal.cli.doctor.journal.caught.up.repair = รัน { $doctor_command } อีกครั้ง หากปัญหายังอยู่ ให้ตรวจสอบบันทึกระบบของ journal

journal.cli.doctor.journal.caught.up.unit.identity = อ่านไฟล์งานรายวัน { $file_name } ของวันที่ { $day } ไม่ได้: ตัวระบุของรายการไม่ตรงกับพาธ

journal.cli.doctor.journal.caught.up.unit.invalid = ระบุได้ไม่ครบ ไฟล์งานรายวัน { $file_name } ของวันที่ { $day } มีรูปแบบผิด: { $source }

journal.cli.doctor.journal.caught.up.unit.unreadable = ระบุได้ไม่ครบ อ่านไฟล์งานรายวัน { $file_name } ของวันที่ { $day } ไม่ได้: { $source }

journal.cli.doctor.journal.caught.up.unit.version = อ่านไฟล์งานรายวัน { $file_name } ของวันที่ { $day } ไม่ได้: ไม่รองรับเวอร์ชันรายการ { $version }

journal.cli.doctor.journal.caught.up.units.entry.unavailable = ระบุได้ไม่ครบ อ่านรายการงานรายวันของ { $day } ไม่ได้: { $error }

journal.cli.doctor.journal.caught.up.units.unavailable = ระบุได้ไม่ครบ อ่านไดเรกทอรีงานรายวันของ { $day } ไม่ได้: { $error }

journal.cli.doctor.journal.dir.writable.move = ย้ายหรือนำ { $path } ออก แล้วรันอีกครั้ง

journal.cli.doctor.journal.dir.writable.not.directory = พาธของ journal มีอยู่แล้วแต่ไม่ใช่ไดเรกทอรี: { $path }

journal.cli.doctor.journal.dir.writable.parent.unwritable = ไม่มีไดเรกทอรี journal และเขียนไดเรกทอรีระดับบนที่มีอยู่ใกล้ที่สุดไม่ได้: { $path }

journal.cli.doctor.journal.dir.writable.parent.writable = ไม่มีไดเรกทอรี journal แต่เขียนไดเรกทอรีแม่ { $path } ได้

journal.cli.doctor.journal.dir.writable.unwritable = เขียนไดเรกทอรี journal ไม่ได้: { $path }

journal.cli.doctor.journal.dir.writable.writable = เขียนไดเรกทอรี journal ได้: { $path }

journal.cli.doctor.journal.sources.readable.healthy = การสแกนล่าสุดไม่พบวันที่อ่านไม่ได้

journal.cli.doctor.journal.sources.readable.inspect.folders = ตรวจสอบโฟลเดอร์วันที่ที่ระบุด้านบน journal ประมวลผลเฉพาะวันที่มีชื่อตรงกับวันที่ในปฏิทิน

journal.cli.doctor.journal.sources.readable.repair.files = ซ่อมไฟล์ที่ระบุด้านบน แล้วรัน { $reprocess_command } สำหรับแต่ละวันที่ระบุซึ่งผ่านไปแล้ว

journal.cli.doctor.journal.sources.readable.reprocess = รัน { $reprocess_command } สำหรับแต่ละวันที่ระบุซึ่งผ่านไปแล้ว

journal.cli.doctor.journal.sources.readable.stats.invalid = ตรวจสอบไม่ได้ เพราะอ่านสถิติไม่ได้

journal.cli.doctor.journal.sources.readable.stats.missing = ตรวจสอบไม่ได้ เพราะไม่มีสถิติให้อ่าน

journal.cli.doctor.journal.sources.readable.stats.predates = ตรวจสอบไม่ได้ เพราะสถิติมาจากก่อนเวอร์ชันนี้

journal.cli.doctor.launchd.stale.plist.absent = ไม่มีไฟล์ plist ของ launchd

journal.cli.doctor.launchd.stale.plist.arguments.missing = ไฟล์ plist ไม่มี { $plist_argument }

journal.cli.doctor.launchd.stale.plist.invalid = แยกวิเคราะห์ไฟล์ plist ไม่ได้: { $plist_error }: { $error }

journal.cli.doctor.launchd.stale.plist.repair.managed = รัน { $uninstall_command } เพื่อลบ plist ที่ล้าสมัยนี้ แล้วเปิดแอป journal

journal.cli.doctor.launchd.stale.plist.repair.manual = ตรวจสอบ { $path } และปล่อยไว้ตามเดิมหากไม่แน่ใจว่าอะไรเป็นตัวสร้าง { $uninstall_command } จะลบเฉพาะไฟล์ XML plist ทั่วไปที่ตรงกับรูปแบบที่กำหนดเท่านั้น

journal.cli.doctor.launchd.stale.plist.target.exists = ปลายทางของไฟล์ plist ของ launchd มีอยู่ ({ $path })

journal.cli.doctor.launchd.stale.plist.target.missing = ไฟล์ plist ชี้ไปยังไฟล์ปฏิบัติการที่ไม่มีอยู่: { $path }

journal.cli.doctor.local.bin.solstone.reachable.file.invalid = { $path } ไม่ใช่ไฟล์

journal.cli.doctor.local.bin.solstone.reachable.file.missing = ไม่พบ { $path }

journal.cli.doctor.local.bin.solstone.reachable.path.absent = ไม่พบ { $brand } ใน { $path_variable }

journal.cli.doctor.local.bin.solstone.reachable.path.mismatch = { $path_variable } พบ { $brand } ที่ { $resolved } แต่คาดไว้ที่ { $expected }

journal.cli.doctor.local.bin.solstone.reachable.path.ready = พบ { $wrapper_path } ใน { $path_variable } ที่ { $path }

journal.cli.doctor.local.bin.solstone.reachable.path.repair = เลื่อน { $bin_dir } ให้มาก่อนใน { $path_variable } หรือรัน { $setup_command } เพื่อเปลี่ยนปลายทางตัวครอบคำสั่งที่จัดการให้

journal.cli.doctor.local.bin.solstone.reachable.symlink.ready = { $wrapper_path } เป็นลิงก์สัญลักษณ์ไปยัง { $brand } ใน { $path_variable } ที่ { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.path.priority = วาง { $install_dir } ไว้ก่อน { $other_dir } ใน { $path_variable } ของคุณ

journal.cli.doctor.local.bin.solstone.reachable.windows.ready = พบ { $brand } ใน { $path_variable } ที่ { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.repair = ติดตั้ง journal ใหม่เพื่อกู้คืน { $executable }

journal.cli.doctor.local.bin.solstone.reachable.windows.terminal = เปิดหน้าต่างเทอร์มินัลใหม่แล้วลองอีกครั้ง หากยังไม่พบ { $brand } ให้ติดตั้ง journal ใหม่

journal.cli.doctor.local.bin.solstone.reachable.wrapper.install = รัน { $setup_command } เพื่อติดตั้งตัวครอบคำสั่ง { $brand } ที่จัดการให้

journal.cli.doctor.orphan.pdf.found = { $quantity ->
   *[other] ไฟล์ PDF ต้นฉบับ { $count } ไฟล์ไม่มีข้อความถอดจากเอกสารที่อ่านได้: { $paths }
}

journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable = เข้าใช้ไดเรกทอรี chronicle ไม่ได้

journal.cli.doctor.orphan.segment.pdf.clear = ไฟล์ PDF ต้นฉบับทุกไฟล์มีข้อความถอดจากเอกสารที่อ่านได้

journal.cli.doctor.orphan.segment.pdf.repair = เพิ่ม { $transcript_file } ที่อ่านได้ไว้ข้างไฟล์ PDF ต้นฉบับ แล้วรัน { $doctor_command } อีกครั้ง

journal.cli.doctor.package.executable.parent = ไฟล์ปฏิบัติการไม่มีไดเรกทอรีแม่

journal.cli.doctor.package.layout = หาไดเรกทอรีรากของ talent ในแพ็กเกจจากไดเรกทอรีไฟล์ปฏิบัติการ { $directory } ไม่ได้{ $newline }ตรวจไดเรกทอรีระดับบน { $ancestor } แล้ว{ $newline }ตำแหน่ง site-packages ที่อาจใช้ได้: { $site }{ $newline }ชุดซอร์สที่เช็กเอาต์ที่อาจใช้ได้ ({ $pyproject } + { $git_dir }): { $checkout }{ $newline }ตำแหน่งอ้างอิงของ share ในโครงสร้างการติดตั้ง { $bundle }, { $layout }, { $template }: { $install }{ $newline }ตำแหน่ง { $journal_payload } ในบันเดิล Apple ที่อาจใช้ได้: { $embedded }

journal.cli.doctor.package.missing = รากการติดตั้ง { $root } ไม่มีไดเรกทอรี { $path }

journal.cli.doctor.package.none = ไม่มี

journal.cli.doctor.package.target = { $newline }ไดเรกทอรีเป้าหมายของ Cargo { $target } อยู่นอกทุกชุดซอร์สที่เช็กเอาต์ ไฟล์ไบนารีที่สร้างที่นั่นจะหาชุดไฟล์ประกอบไม่พบ ให้เก็บ { $target_env } ไว้ในชุดซอร์ส

journal.cli.doctor.package.unavailable = หาไดเรกทอรีรากของ talent ในแพ็กเกจจากไดเรกทอรีไฟล์ปฏิบัติการ { $directory } ไม่ได้

journal.cli.doctor.parakeet.coreml.configured = ตรวจสอบ parakeet ไม่สำเร็จ: แคชที่ติดตั้ง { $installed } ไม่ตรงกับที่ตั้งค่าไว้ { $configured }

journal.cli.doctor.parakeet.coreml.digest = ตรวจสอบ parakeet ไม่สำเร็จ: ค่าแฮชของไฟล์ทรัพยากร { $file } ไม่ตรงกัน คาดไว้ { $expected } พบ { $found }

journal.cli.doctor.parakeet.coreml.failed = ตรวจสอบ parakeet ไม่สำเร็จ: { $error }

journal.cli.doctor.parakeet.coreml.missing = ตรวจสอบ parakeet ไม่สำเร็จ: ไม่พบไฟล์ทรัพยากร { $file }

journal.cli.doctor.parakeet.coreml.missing.error = ตรวจสอบ parakeet ไม่สำเร็จ: ไม่พบไฟล์ทรัพยากร { $file }: { $error }

journal.cli.doctor.parakeet.coreml.sentinel = ตรวจสอบ parakeet ไม่สำเร็จ: ตัวบ่งชี้ความพร้อมที่ { $path } ยังไม่พร้อม

journal.cli.doctor.parakeet.coreml.size = ตรวจสอบ parakeet ไม่สำเร็จ: ขนาดไฟล์ทรัพยากร { $file } ไม่ตรงกัน คาดไว้ { $expected } พบ { $found }

journal.cli.doctor.parakeet.coreml.unreadable = ตรวจสอบ parakeet ไม่สำเร็จ: อ่าน { $file } ไม่ได้: { $error }

journal.cli.doctor.parakeet.cpp.executable = ตรวจสอบ { $parakeet_cpp } ไม่สำเร็จ: เรียกใช้ { $name } ที่ { $path } ไม่ได้

journal.cli.doctor.parakeet.cpp.missing = ตรวจสอบ { $parakeet_cpp } ไม่สำเร็จ: ไม่พบ { $name } ที่ { $path }

journal.cli.doctor.parakeet.cpp.model = ตรวจสอบ { $parakeet_cpp } ไม่สำเร็จ: ไม่พบโมเดลที่ { $path }

journal.cli.doctor.parakeet.cpp.pin = ข้อมูลการตรึงเวอร์ชันของ { $parakeet_cpp } ไม่มี { $key }

journal.cli.doctor.parakeet.cpp.platform = ไม่รองรับ { $parakeet_cpp } บน { $os }/{ $arch }

journal.cli.doctor.parakeet.cpp.stt.ready.backend.not.selected = แบ็กเอนด์ที่ตั้งค่าไว้ไม่ใช่ { $backend_name } จึงไม่ต้องตรวจสอบ

journal.cli.doctor.parakeet.cpp.stt.ready.binary.unavailable = เริ่มไฟล์ไบนารี { $backend_name } ไม่ได้

journal.cli.doctor.parakeet.cpp.stt.ready.install = { $backend_name } ยังไม่พร้อม: ดาวน์โหลดโมเดลเสียงพูดด้วย { $provider_command } หรือติดตั้ง journal ใหม่หากไม่พบโปรแกรมช่วยที่มาพร้อม journal

journal.cli.doctor.parakeet.cpp.stt.ready.online = { $backend_name } พร้อมใช้งาน (โปรแกรมช่วยและโมเดลตรงกับแพ็กเกจที่ลงลายเซ็น และเชื่อมต่อโปรแกรมช่วยได้)

journal.cli.doctor.parakeet.cpp.stt.ready.ready = { $backend_name } พร้อมใช้งาน (มีโปรแกรมช่วยที่มาพร้อม journal ติดตั้งโมเดลแล้ว และเชื่อมต่อโปรแกรมช่วยได้)

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.install = ติดตั้งรันไทม์ { $openmp } ของระบบที่มี { $runtime_file } แล้วรัน { $doctor_command } อีกครั้ง

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.unavailable = เริ่ม { $backend_name } ไม่ได้: รันไทม์ { $openmp } ใช้งานไม่ได้ ({ $runtime_file })

journal.cli.doctor.parakeet.cpp.stt.ready.unsupported = รองรับ { $backend_name } บน linux และ windows เท่านั้น

journal.cli.doctor.parakeet.helper.missing = เชื่อมต่อโปรแกรมช่วย { $parakeet } ไม่ได้: journal ของคุณทำงานอยู่ แต่โปรแกรมช่วยไม่ได้ทำงานอยู่

journal.cli.doctor.parakeet.helper.offline = เชื่อมต่อโปรแกรมช่วย { $parakeet } ไม่ได้: journal ของคุณไม่ได้ทำงานอยู่

journal.cli.doctor.parakeet.helper.phase = เชื่อมต่อโปรแกรมช่วย { $parakeet } ไม่ได้: journal ของคุณรายงานสถานะว่า { $phase }

journal.cli.doctor.parakeet.helper.phase.checking = เชื่อมต่อโปรแกรมช่วย { $parakeet } ไม่ได้: journal ของคุณรายงานสถานะว่ากำลังตรวจสอบ

journal.cli.doctor.parakeet.helper.start = เชื่อมต่อโปรแกรมช่วย { $parakeet } ไม่ได้ เปิด journal ของคุณด้วยคำสั่ง: { $start_command }

journal.cli.doctor.parakeet.helper.status.unreachable = { $cause ->
    [absent] เชื่อมต่อโปรแกรมช่วย { $parakeet } ไม่ได้: ไม่มีบริการเปิดรับ
    [unknown] เชื่อมต่อโปรแกรมช่วย { $parakeet } ไม่ได้: ตรวจบริการเปิดรับไม่ได้
    [runtime] เชื่อมต่อโปรแกรมช่วย { $parakeet } ไม่ได้: ไม่ตอบกลับ
    [timeout] เชื่อมต่อโปรแกรมช่วย { $parakeet } ไม่ได้: รอตอบกลับนานเกินไป
   *[transport] เชื่อมต่อโปรแกรมช่วย { $parakeet } ไม่ได้: การเชื่อมต่อหลุด
}

journal.cli.doctor.parakeet.helper.unreachable = เชื่อมต่อโปรแกรมช่วย { $parakeet } ไม่ได้: { $error }

journal.cli.doctor.parakeet.reinstall = ติดตั้ง journal ใหม่

journal.cli.doctor.path.repair = แก้ไขเจ้าของหรือสิทธิ์ของ { $path }

journal.cli.doctor.platform.unsupported = ไม่รองรับบน { $platform }

journal.cli.doctor.progress.check = { $seconds } วินาที กำลังตรวจสอบ { $name }

journal.cli.doctor.progress.hash = { $seconds } วินาที กำลังตรวจยืนยัน { $member }: { $hashed } จาก { $total } { $megabytes }

journal.cli.doctor.search.log.finished = อ่านผลการตรวจสอบระบบค้นหาที่เสร็จล่าสุดไม่ได้: { $error }

journal.cli.doctor.search.log.unavailable = ไม่มีข้อมูลสถานะดัชนีค้นหา: { $error }

journal.cli.doctor.search.log.work = อ่านรายการงานค้นหาไม่ได้: { $error }

journal.cli.doctor.sense.dispatch.capped.reason = การส่งงานของ Sense ผิดพลาดอย่างน้อย 99 ครั้งนับจากการซิงก์ตัวจัดการที่สำเร็จล่าสุด เหตุผลล่าสุด: { $reason }

journal.cli.doctor.sense.dispatch.capped.unknown = การส่งงานของ Sense ผิดพลาดอย่างน้อย 99 ครั้งนับจากการซิงก์ตัวจัดการที่สำเร็จล่าสุด ไม่ทราบเหตุผลล่าสุด

journal.cli.doctor.sense.dispatch.clear = ไม่พบข้อผิดพลาดในการส่งงานของ Sense นับจากการซิงก์ตัวจัดการที่สำเร็จล่าสุด

journal.cli.doctor.sense.dispatch.count.invalid = สถานะ Sense ไม่ครบ: ไม่มีจำนวนข้อผิดพลาดในการส่งงานที่ถูกต้องและไม่ติดลบ

journal.cli.doctor.sense.dispatch.count.out.of.range = สถานะ Sense ไม่ครบ: จำนวนข้อผิดพลาดในการส่งงานอยู่นอกช่วงที่รองรับ

journal.cli.doctor.sense.dispatch.errors.reason = { $quantity ->
   *[other] การส่งงานของ Sense ผิดพลาด { $count } ครั้งนับจากการซิงก์ตัวจัดการที่สำเร็จล่าสุด เหตุผลล่าสุด: { $reason }
}

journal.cli.doctor.sense.dispatch.errors.unknown = { $quantity ->
   *[other] การส่งงานของ Sense ผิดพลาด { $count } ครั้งนับจากการซิงก์ตัวจัดการที่สำเร็จล่าสุด ไม่ทราบเหตุผลล่าสุด
}

journal.cli.doctor.sense.dispatch.unreachable = { $cause ->
    [absent] ยืนยันสถานะการส่งงานของ Sense ไม่ได้: ไม่มีโปรเซสรอรับการเชื่อมต่อ
    [unknown] ยืนยันสถานะการส่งงานของ Sense ไม่ได้: ระบุไม่ได้ว่ามีโปรเซสรอรับการเชื่อมต่อหรือไม่
    [runtime] ยืนยันสถานะการส่งงานของ Sense ไม่ได้: ไม่มีการตอบกลับ
    [timeout] ยืนยันสถานะการส่งงานของ Sense ไม่ได้: รอการตอบกลับนานเกินไป
   *[transport] ยืนยันสถานะการส่งงานของ Sense ไม่ได้: การเชื่อมต่อหลุด
}

journal.cli.doctor.service.absent = ไม่มีบริการ journal บนเครื่อง

journal.cli.doctor.service.conflict.warning = แก้ไขคำเตือนเรื่องตัวควบคุมบน macos ที่ขัดแย้งกันก่อนเปลี่ยน journal ของคุณ

journal.cli.doctor.service.crash.list = หยุดทำงานซ้ำ: { $services }

journal.cli.doctor.service.identity.repair = รัน { $setup_command } เพื่อติดตั้งบริการใหม่

journal.cli.doctor.service.identity.repair.force = รัน { $setup_command } จากการติดตั้งนี้เพื่ออัปเดตบริการ

journal.cli.doctor.service.identity.target.absent = ยูนิตบริการมีรูปแบบผิด ไม่ได้ระบุไฟล์ปฏิบัติการปลายทางใน { $path }

journal.cli.doctor.service.identity.target.current = ปลายทางบริการตรงกับการติดตั้งปัจจุบัน: { $raw } -> { $path }

journal.cli.doctor.service.identity.target.mismatch = ปลายทางบริการไม่ตรงกัน: { $raw } ชี้ไปยัง { $resolved } แต่คาดไว้ที่ { $expected }

journal.cli.doctor.service.identity.windows.current = ปลายทางบริการตรงกับการติดตั้งปัจจุบัน: { $command }

journal.cli.doctor.service.identity.windows.mismatch = ปลายทางบริการไม่ตรงกัน: { $mismatch }

journal.cli.doctor.service.registration.unreadable = อ่านข้อมูลการลงทะเบียนบริการของ journal ไม่ได้: { $reason }

journal.cli.doctor.service.restart.attempts = { $quantity ->
   *[other] { $name } (ลองเริ่มใหม่ { $attempts } ครั้ง)
}

journal.cli.doctor.service.running.logs = รัน { $logs_command }

journal.cli.doctor.service.running.pid.invalid = PID ของโปรเซสลูกที่ใช้ตรวจสอบอยู่นอกช่วง ID ของกลุ่มโปรเซส

journal.cli.doctor.service.running.registration.no.reader = ไม่มีตัวอ่านข้อมูลการลงทะเบียนบริการ

journal.cli.doctor.service.running.restart = รัน { $restart_command } หากปัญหายังอยู่ ให้รัน { $logs_command }

journal.cli.doctor.service.running.running = บริการ journal กำลังทำงาน

journal.cli.doctor.service.running.start = รัน { $start_command }

journal.cli.doctor.service.running.stopped = ติดตั้งบริการแล้ว แต่ยังไม่ทำงาน

journal.cli.doctor.service.running.unit.failed = ยูนิตบริการ journal อยู่ในสถานะล้มเหลว

journal.cli.doctor.service.running.unreachable = { $cause ->
    [absent] อ่านสถานะไม่ได้: ไม่มีโปรเซสรอรับการเชื่อมต่อ
    [unknown] อ่านสถานะไม่ได้: ระบุไม่ได้ว่ามีโปรเซสรอรับการเชื่อมต่อหรือไม่
    [runtime] อ่านสถานะไม่ได้: ไม่มีการตอบกลับ
    [timeout] อ่านสถานะไม่ได้: รอการตอบกลับนานเกินไป
   *[transport] อ่านสถานะไม่ได้: การเชื่อมต่อหลุด
}

journal.cli.doctor.skill.state.checkout.required = ดูสถานะ skill กำหนดเส้นทางคำสั่งได้จากชุดซอร์สที่เช็กเอาต์เท่านั้น

journal.cli.doctor.skill.state.directories.missing = เข้าใช้ไดเรกทอรี skill กำหนดเส้นทางคำสั่งไม่ได้

journal.cli.doctor.skill.state.install = รัน { $skills_command }

journal.cli.doctor.skill.state.link.foreign = { $skill } ชี้ไปยังตำแหน่งอื่นที่ { $path }

journal.cli.doctor.skill.state.link.missing = ไม่พบ { $skill } ที่ { $path }

journal.cli.doctor.skill.state.link.stale = ลิงก์ skill กำหนดเส้นทางคำสั่งที่ { $path } ล้าสมัย

journal.cli.doctor.skill.state.links.ready = ติดตั้ง skill กำหนดเส้นทางคำสั่ง { $brand }, journal แล้วและเป็นเวอร์ชันล่าสุด

journal.cli.doctor.source.default = ค่าเริ่มต้น

journal.cli.doctor.sources.days.more = { $days } และอีก { $more }

journal.cli.doctor.sources.fold.failed = { $quantity ->
   *[other] ประมวลผลไม่เสร็จ { $count } วัน ({ $days })
}

journal.cli.doctor.sources.statistics.refresh = รัน { $command } หากปัญหายังอยู่ ให้ตรวจสอบบันทึกระบบของ journal

journal.cli.doctor.sources.statistics.stale = ตรวจสอบไม่ได้ เพราะสถิติเป็นข้อมูลจาก { $hours } ชั่วโมงที่แล้ว

journal.cli.doctor.sources.unreadable = { $quantity ->
   *[other] สแกนไม่ได้ { $count } วัน ({ $days })
}

journal.cli.doctor.sources.unreadable.cause = { $quantity ->
   *[other] สแกนไม่ได้ { $count } วัน ({ $days }): { $day }: { $cause }
}

journal.cli.doctor.sources.unreadable.undated = { $quantity ->
   *[other] สแกนไม่ได้ { $count } วัน ({ $days }): วันดังกล่าว: { $cause }
}

journal.cli.doctor.speakers.installation.app = ติดตั้ง { $speakers_name } ไม่ครบ ({ $detail }) วิธีแก้: ติดตั้งแอป journal ใหม่

journal.cli.doctor.speakers.installation.journal = ติดตั้ง { $speakers_name } ไม่ครบ ({ $detail }) วิธีแก้: ติดตั้ง journal ใหม่

journal.cli.doctor.speakers.ready = การติดตั้ง { $command } พร้อมใช้งาน

journal.cli.doctor.speakers.reinstall.app = ติดตั้งแอป journal ใหม่

journal.cli.doctor.speakers.unavailable = การติดตั้ง { $command } ใช้งานไม่ได้

journal.cli.doctor.status.error = ERROR

journal.cli.doctor.status.fail = FAIL

journal.cli.doctor.status.ok = OK

journal.cli.doctor.status.skip = SKIP

journal.cli.doctor.status.warn = WARN

journal.cli.doctor.storage.inspection.log = ความเป็นส่วนตัวของที่จัดเก็บ: { $error }

journal.cli.doctor.storage.privacy.choice = บัญชีอื่นในคอมพิวเตอร์เครื่องนี้อาจอ่าน journal ของคุณได้ ตั้งโฟลเดอร์ของ journal ให้เป็นส่วนตัวบนไดรฟ์นี้ไม่ได้ คุณเลือกเก็บไว้บนไดรฟ์นี้หรือย้ายไปยังไดรฟ์ที่ตั้งโฟลเดอร์ให้เป็นส่วนตัวได้ หากจะเก็บไว้บนไดรฟ์นี้ ให้เลือกตัวเลือกนั้นในหน้าสถานะของ journal

journal.cli.doctor.summary = { $total_quantity ->
   *[other] doctor: ตรวจสอบ { $total } รายการ ไม่ผ่าน { $failed } รายการ { $warnings } { $warning_quantity ->
       *[other] คำเตือน
    } ข้าม { $skipped } รายการ { $errors } { $error_quantity ->
       *[other] ข้อผิดพลาด
    }
}

journal.cli.doctor.supervisor.conflict.clear = ไม่พบตัวควบคุมบน macOS ที่ขัดแย้งกัน (ตรวจแบบเนทีฟเฉพาะตัวเรียกใช้งานจากที่อื่น ไม่พบตัวเรียกใช้งาน KeepAlive ที่ทำงานแข่งกัน)

journal.cli.doctor.supervisor.conflict.repair = { $quantity ->
   *[other] นำตัวเรียกใช้งานจากที่อื่นที่ชี้ไปยัง { $app_path } ออก: { $commands }; แล้วรัน { $doctor_command } อีกครั้ง
}

journal.cli.doctor.supervisor.conflict.report = { $quantity ->
   *[other] ตัวควบคุมบน macOS ขัดแย้งกัน: ตัวเรียกใช้งาน { $keep_alive } จากที่อื่น { $count } ตัวชี้ไปยัง { $app_path }
}

journal.cli.doctor.supervisor.conflict.resolve = { $quantity ->
   *[other] แก้ปัญหาตัวควบคุมบน macOS ที่ขัดแย้งกันก่อน: นำตัวเรียกใช้งานจากที่อื่นที่ชี้ไปยัง { $app_path } ออก: { $commands }; แล้วรัน { $doctor_command } อีกครั้ง
}

journal.cli.doctor.supervisor.conflict.unsupported = ไม่รองรับบน windows

journal.cli.doctor.sync.directory.required = รายการภายในไดเรกทอรีแบบแบนไม่ใช่ไดเรกทอรี: { $path }

journal.cli.doctor.sync.entry.changed = รายการเปลี่ยนไประหว่างการสังเกต: { $reason }

journal.cli.doctor.sync.entry.invalid = รายการ { $entry } ในไดเรกทอรีแบบแบนไม่ถูกต้อง: { $reason }

journal.cli.doctor.sync.entry.replaced = เปลี่ยนไปหรือหายไประหว่างการตรวจสอบ

journal.cli.doctor.sync.entry.unsafe = การติดตั้ง: ต้องตรวจสอบ{ $newline }journal ของคุณมีรายการที่ตรวจสอบอย่างปลอดภัยไม่ได้{ $newline }ย้ายรายการที่ระบุในรายละเอียดออกจากโฟลเดอร์ `{ $sync_folder }` ของ journal แล้วลองอีกครั้ง{ $newline }{ $newline }รายละเอียด:{ $newline }พาธ: { $path }{ $newline }ประเภท: { $entry_type }{ $newline }เหตุผล: { $reason }

journal.cli.doctor.sync.entry.unsafe.bytes = การติดตั้ง: ต้องตรวจสอบ{ $newline }journal ของคุณมีรายการที่ตรวจสอบอย่างปลอดภัยไม่ได้{ $newline }ย้ายรายการที่ระบุในรายละเอียดออกจากโฟลเดอร์ `{ $sync_folder }` ของ journal แล้วลองอีกครั้ง{ $newline }{ $newline }รายละเอียด:{ $newline }พาธ: { $path }{ $newline }ประเภท: { $entry_type }{ $newline }เหตุผล: { $reason }{ $newline }ไบต์ของชื่อ: { $bytes }

journal.cli.doctor.sync.entry.vanished = รายการในไดเรกทอรีแบบแบนหายไประหว่างการแสดงรายการ: { $path }

journal.cli.doctor.sync.file.required = รายการในไดเรกทอรีแบบแบนไม่ใช่ไฟล์ปกติ: { $path }

journal.cli.doctor.sync.folder.full = การติดตั้ง: ต้องตรวจสอบ{ $newline }journal ของคุณมีรายการมากเกินกว่าจะตรวจสอบอย่างปลอดภัย{ $newline }ตรวจทานรายการในโฟลเดอร์ `{ $sync_folder }` ของ journal ย้ายเฉพาะรายการที่คุณแน่ใจว่าไม่ควรอยู่ที่นั่นจนเหลือไม่เกิน 256 รายการ แล้วลองอีกครั้ง{ $newline }{ $newline }รายละเอียด:{ $newline }โฟลเดอร์: { $folder }{ $newline }พบรายการ: มากกว่า 256{ $newline }ตรวจสอบได้สูงสุด: 256

journal.cli.doctor.sync.folder.unsafe = การติดตั้ง: ต้องตรวจสอบ{ $newline }ตรวจสอบบางส่วนของ journal ของคุณอย่างปลอดภัยไม่ได้{ $newline }ตรวจสอบพาธที่ระบุในรายละเอียด ต้องเป็นโฟลเดอร์ปกติภายใน journal ที่คุณเปิดได้ก่อนลองอีกครั้ง{ $newline }{ $newline }รายละเอียด:{ $newline }พาธ: { $path }{ $newline }เหตุผล: { $reason }

journal.cli.doctor.sync.heartbeat = การติดตั้ง: ต้องตรวจสอบ{ $newline }พบการส่งสถานะล่าสุดจากการรันอีกรอบหนึ่ง{ $newline }รอสักครู่แล้วลองอีกครั้ง

journal.cli.doctor.sync.identity.changed = ตัวระบุของไดเรกทอรีแบบแบนเปลี่ยนไป: { $path }

journal.cli.doctor.sync.io = { $operation } สำหรับ { $path } ไม่สำเร็จ: { $reason }

journal.cli.doctor.sync.kind.blockdevice = อุปกรณ์แบบบล็อก

journal.cli.doctor.sync.kind.characterdevice = อุปกรณ์แบบอักขระ

journal.cli.doctor.sync.kind.directory = ไดเรกทอรี

journal.cli.doctor.sync.kind.fifo = ไปป์ที่มีชื่อ

journal.cli.doctor.sync.kind.other = ออบเจ็กต์อื่นในระบบไฟล์

journal.cli.doctor.sync.kind.regularfile = ไฟล์ปกติ

journal.cli.doctor.sync.kind.socket = ซ็อกเก็ต Unix

journal.cli.doctor.sync.kind.symlink = ลิงก์สัญลักษณ์

journal.cli.doctor.sync.local = คอมพิวเตอร์เครื่องนี้เท่านั้น ({ $host })

journal.cli.doctor.sync.path.invalid = พาธ { $path } ของไดเรกทอรีแบบแบนไม่ถูกต้อง: { $reason }

journal.cli.doctor.sync.peer.legacy = คอมพิวเตอร์เครื่องนี้เท่านั้น ({ $host }){ $newline }  ตัวเขียนข้อมูลตัวอื่นล่าสุด: { $writer } (เครื่องรุ่นเดิม { $prefix }...)

journal.cli.doctor.sync.peer.unknown = คอมพิวเตอร์เครื่องนี้เท่านั้น ({ $host }){ $newline }  ตัวเขียนข้อมูลตัวอื่นล่าสุด: { $writer } (ไม่ทราบที่มาของการส่งสถานะ)

journal.cli.doctor.sync.peer.writer = คอมพิวเตอร์เครื่องนี้เท่านั้น ({ $host }){ $newline }  ตัวเขียนข้อมูลตัวอื่นล่าสุด: { $writer } (ตัวเขียน { $prefix }... การรัน { $run })

journal.cli.doctor.sync.reason.disappeared = รายการหายไประหว่างการสังเกต

journal.cli.doctor.sync.reason.nonregular = ไม่ใช่ไฟล์ปกติ ({ $kind })

journal.cli.doctor.sync.reason.oversized = ไฟล์ปกติมีขนาด { $size } ไบต์ ขีดจำกัดคือ { $limit }

journal.cli.doctor.sync.reason.read = อ่านไฟล์ที่สังเกตไม่ได้

journal.cli.doctor.sync.size = รายการในไดเรกทอรีแบบแบนเกินขีดจำกัดการอ่านระหว่างการสังเกต: { $path } เป็น { $kind } ขนาด { $size } ไบต์เกิน { $limit }

journal.cli.doctor.sync.symlink = รายการภายในไดเรกทอรีแบบแบนเป็นลิงก์สัญลักษณ์: { $path }

journal.cli.doctor.sync.unsupported = การติดตั้ง: ต้องตรวจสอบ{ $newline }แพลตฟอร์มนี้สแกนข้อมูลซิงก์ซ้ำไม่ได้

journal.cli.doctor.sync.unverifiable = การติดตั้ง: ต้องตรวจสอบ{ $newline }ยืนยันสถานะการเริ่มทำงานไม่ได้{ $newline }รอสักครู่แล้วลองอีกครั้ง

journal.cli.doctor.sync.waiting = การติดตั้ง: กำลังรอ{ $newline }พบการส่งสถานะล่าสุดจากการรันอีกรอบหนึ่ง{ $newline }แอป { $brand } กำลังรอเพื่อตรวจสอบว่าการทำงานนั้นยังดำเนินอยู่หรือไม่ แอปจะตรวจอีกครั้งในอีกสักครู่

journal.cli.doctor.task.pace.about.cap = มีงานใช้เวลานาน ระบบจะหยุดงานโดยอัตโนมัติหากเกินเวลาที่กำหนด ไม่ต้องดำเนินการใด ๆ เว้นแต่ปัญหาจะยังอยู่

journal.cli.doctor.task.pace.healthy = งานดำเนินตามเวลาที่คาดไว้

journal.cli.doctor.task.pace.status.unavailable = ไม่มีข้อมูลสถานะตัวควบคุม

journal.cli.doctor.task.queue.holds.absent = ไม่มีรายการพาร์ทิชันงานที่กำลังดำเนินการหรือถูกพักไว้

journal.cli.doctor.task.queue.holds.clear = รายการพาร์ทิชันงานทั้งหมดอยู่ในสภาพปกติ

journal.cli.doctor.tasks.duration = { $task } ({ $seconds } วินาที จากขีดจำกัด { $limit } วินาที)

journal.cli.doctor.tasks.long = ใช้เวลานาน: { $tasks }

journal.cli.doctor.transcription.unretryable = { $quantity ->
   *[other] รายการเสียง { $count } รายการที่ journal จะไม่ลองถอดเสียงใหม่เอง ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
}

journal.cli.doctor.unretryable.transcribe.input.clear = รายการเสียง 0 รายการที่ journal จะไม่ลองถอดเสียงใหม่เอง (handler: { $handler }, { $reason_key }: { $reason_code })

journal.cli.doctor.unretryable.transcribe.input.days.unreadable = อ่านวันที่ใน chronicle ไม่สำเร็จ: { $error }

journal.cli.doctor.unretryable.transcribe.input.directory.unreadable = อ่านไดเรกทอรีช่วง { $path } ไม่ได้: { $error }

journal.cli.doctor.unretryable.transcribe.input.entry.unreadable = อ่านรายการช่วงใน { $path } ไม่ได้: { $error }

journal.cli.doctor.unretryable.transcribe.input.handler.missing = รายการประมวลผลใน { $path } ไม่มีฟิลด์ handler

journal.cli.doctor.unretryable.transcribe.input.identity.invalid = ตัวระบุช่วงใน { $path } ไม่ถูกต้อง: { $error }

journal.cli.doctor.unretryable.transcribe.input.open = เปิด { $path } ไม่ได้: { $error }

journal.cli.doctor.unretryable.transcribe.input.read = อ่าน { $path } ไม่ได้: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.encoding = แถวแรกใน { $path } ไม่ใช่ utf-8 ที่ถูกต้อง: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.json = แถวแรกใน { $path } ไม่ใช่ json ที่ถูกต้อง: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.large = แถวแรกใน { $path } มีขนาดเกินขีดจำกัดไบต์

journal.cli.doctor.unretryable.transcribe.input.row.unavailable = ระบุแถวแรกใน { $path } ไม่ได้ หรือแถวแรกมีขนาดเกินขีดจำกัดไบต์

journal.cli.doctor.unretryable.transcribe.input.scan.failed = ระบุจำนวนรายการเสียงที่ journal จะไม่ลองถอดเสียงใหม่เองไม่ได้ ({ $reason })

journal.cli.doctor.unretryable.transcribe.input.segments.unreadable = แสดงรายการช่วงของวันที่ { $day } ไม่สำเร็จ: { $error }

journal.cli.doctor.usage.argument = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: พบอาร์กิวเมนต์ที่ไม่คาดไว้

journal.cli.doctor.usage.formats = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: ใช้ { $json_flag } กับ { $jsonl_flag } พร้อมกันไม่ได้

journal.cli.doctor.usage.port = usage: { $syntax }{ $line_break }{ $command }: ข้อผิดพลาด: { $port_flag } ต้องใช้จำนวนเต็ม

journal.cli.doctor.vad.contract = โปรแกรมช่วย { $vad } ทำงานแล้ว แต่ไม่ได้รายงานรูปแบบการใช้งานตามข้อตกลงเมื่อปิด stdin (รหัสออก { $exit_code }): { $stderr }

journal.cli.doctor.vad.executable = ระบุไฟล์ปฏิบัติการปัจจุบันสำหรับโปรแกรมช่วย { $vad } ไม่ได้: { $error }

journal.cli.doctor.vad.layout = ตำแหน่งค้นหาโปรแกรมช่วย { $vad } อยู่นอกชุดไฟล์ประกอบของแอปที่ลงลายเซ็นและกำลังทำงาน

journal.cli.doctor.vad.loader = โปรแกรมช่วย { $vad } โหลด { $library } ไม่ได้

journal.cli.doctor.vad.missing = ไม่พบไฟล์ไบนารีของโปรแกรมช่วย { $vad }: { $path }

journal.cli.doctor.vad.parent = ไฟล์ปฏิบัติการปัจจุบันไม่มีไดเรกทอรีแม่ให้ค้นหาโปรแกรมช่วย { $vad }

journal.cli.doctor.vad.probe.log = ตรวจสอบโปรแกรมช่วย { $vad } ไม่สำเร็จ: { $error }

journal.cli.doctor.vad.ready = เรียกใช้โปรแกรมช่วย { $vad } ได้ (ตามข้อตกลงการใช้งานเมื่อปิด stdin)

journal.cli.doctor.vad.repair.install = ติดตั้ง journal ใหม่ แล้วรัน { $doctor_command } อีกครั้ง

journal.cli.doctor.vad.repair.install.app = ติดตั้งแอป journal ใหม่ แล้วรัน { $doctor_command } อีกครั้ง

journal.cli.doctor.vad.repair.restart = เริ่ม journal ใหม่ แล้วรัน { $doctor_command } อีกครั้ง หากยังหมดเวลาให้ติดตั้ง journal ใหม่

journal.cli.doctor.vad.repair.restart.app = เริ่มแอป journal ใหม่ แล้วรัน { $doctor_command } อีกครั้ง หากยังหมดเวลาให้ติดตั้งแอป journal ใหม่

journal.cli.doctor.vad.spawn = เรียกใช้โปรแกรมช่วย { $vad } ไม่ได้: { $cause }

journal.cli.doctor.vad.timeout = โปรแกรมช่วย { $vad } ไม่จบการทำงานภายใน { $timeout }

journal.cli.doctor.vad.unresolved = ระบุพาธของโปรแกรมช่วย { $vad } ไม่ได้: { $cause }

journal.cli.doctor.windows.onnx.helper = โปรแกรมช่วย { $onnx } ไม่ใช่ไฟล์ที่ระบุไว้ในชุดไฟล์ประกอบของแอปที่ลงลายเซ็น

journal.cli.doctor.windows.onnx.member = ชุดไฟล์ประกอบของแอป { $onnx } ที่ลงลายเซ็นปฏิเสธ { $member }: { $error }

journal.cli.doctor.windows.onnx.platform = การตรวจยืนยันแพ็กเกจ { $onnx } สำหรับ { $windows } ต้องใช้รันไทม์ { $windows }

journal.cli.doctor.windows.onnx.verification = ตรวจยืนยันชุดไฟล์ประกอบของแอป { $onnx } ที่ลงลายเซ็นไม่ได้: { $error }

journal.cli.doctor.windows.parakeet.executable = ระบุไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่ได้: { $error }

journal.cli.doctor.windows.parakeet.layout = ไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่ได้อยู่ในไดเรกทอรี bin ของแพ็กเกจ: { $path }

journal.cli.doctor.windows.parakeet.member = ชุดไฟล์ประกอบของแอป { $parakeet_name } ที่ลงลายเซ็นปฏิเสธ { $member }: { $error }

journal.cli.doctor.windows.parakeet.parent = ไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่มีไดเรกทอรีที่เก็บไฟล์: { $path }

journal.cli.doctor.windows.parakeet.platform = การตรวจยืนยันแพ็กเกจ { $parakeet_name } สำหรับ Windows ต้องใช้รันไทม์ Windows

journal.cli.doctor.windows.parakeet.root = ไดเรกทอรี bin ของแพ็กเกจไม่มีไดเรกทอรีรากของแพ็กเกจ: { $path }

journal.cli.doctor.windows.parakeet.verification = ตรวจยืนยันชุดไฟล์ประกอบของแอป { $parakeet_name } ที่ลงลายเซ็นไม่ได้: { $error }

journal.cli.host.arguments.invalid = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ไม่ถูกต้อง

journal.cli.host.backfill.facet.ids.help = usage: { $syntax }{ $line_break }{ $line_break }เติมตัวระบุ { $term } ที่ขาดในข้อกำหนด facet ทั้งหมด{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_4 }เขียน ID ของ facet ที่เติมลงดิสก์ (ค่าเริ่มต้นคือจำลองการทำงาน){ $line_break }

journal.cli.host.backfill.facet.ids.solstone.journal.backfill.facet.ids.error = { $command_solstone_journal_backfill_facet_ids }: ข้อผิดพลาด: { $error }

journal.cli.host.backfill.facet.ids.usage = usage: { $syntax }{ $line_break }

journal.cli.host.backfill.facets.applied = { $scanned_quantity ->
   *[other] { $backfilled_quantity ->
       *[other] ตรวจสอบ facet { $scanned } รายการ เติม ID ให้ facet { $backfilled } รายการ
    }
}

journal.cli.host.backfill.facets.dry = { $scanned_quantity ->
   *[other] { $backfilled_quantity ->
       *[other] จำลองการทำงาน: ตรวจสอบ facet { $scanned } รายการ มี facet { $backfilled } รายการที่ต้องเติม ID (ระบุ { $literal_commit } เพื่อใช้การเปลี่ยนแปลง)
    }
}

journal.cli.host.check.help = usage: { $syntax }{ $line_break }{ $line_break }ผลตรวจความพร้อมของโมเดลบนเครื่องที่มาพร้อม journal{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }แสดงผลตรวจความพร้อมเป็น { $term } สำหรับเอเจนต์{ $line_break }

journal.cli.host.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.config.admit.rewrite.identity.admission = solstone journal config: ปฏิเสธการรับรองข้อมูลระบุตัว: { $error }

journal.cli.host.config.admit.rewrite.identity.owner = solstone journal config: ปฏิเสธเจ้าของตามข้อมูลระบุตัว: { $error }

journal.cli.host.config.admit.rewrite.identity.root = solstone journal config: ปฏิเสธรากตามข้อมูลระบุตัว: { $error }

journal.cli.host.config.admit.rewrite.path = solstone journal config: ปฏิเสธพาธของ journal: { $error }

journal.cli.host.config.corrupt.settings.file.at.path.couldn = อ่านไฟล์การตั้งค่าของคุณที่ { $path } ไม่ได้ การตั้งค่าของคุณยังไม่ได้เปลี่ยน ซ่อมไฟล์หรือกู้คืน { $literal_1 } จากข้อมูลสำรอง แล้วลองอีกครั้ง

journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem = solstone journal config: ถูกปฏิเสธ: ย้ายข้ามระบบไฟล์ไม่ได้ (ID ระบบไฟล์ { $source_device } และ { $target_device }) หยุด journal ของคุณด้วย "{ $literal_1 }" คัดลอกโฟลเดอร์ journal ไปยังพาธใหม่ ใช้ { $literal_3 } แล้วเริ่มใหม่ด้วย "{ $literal_2 }"

journal.cli.host.config.decide.move.requires.not.active.target = solstone journal config: ถูกปฏิเสธ: { $literal_3 } ต้องใช้ปลายทางที่ไม่ได้ใช้งาน ปัจจุบันมีสถานะ { $current_state } และปลายทางมีสถานะ { $target_state }; แฟล็กที่ใช้ได้: { $literal_1 }, { $literal_2 }

journal.cli.host.config.execute.already.set.path = solstone journal config: ตั้งค่า journal เป็น { $path } อยู่แล้ว

journal.cli.host.config.execute.before.mutation = solstone journal config: ถูกปฏิเสธก่อนเปลี่ยนข้อมูล: { $error }

journal.cli.host.config.execute.warning.force.bypasses.confirmation.and = solstone journal config: คำเตือน: { $literal_1 } ข้ามการยืนยันและการตรวจว่าปลายทางกำลังใช้งานอยู่หรือไม่

journal.cli.host.config.existing.target.move.target.already.exists.path = solstone journal config: ถูกปฏิเสธ: ปลายทางที่จะย้ายไปมีอยู่แล้ว: { $path }

journal.cli.host.config.help = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_10 }แสดงพาธของ journal ที่กำหนดไว้และที่มาของพาธ{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_2 }เปลี่ยนพาธของ journal ที่การติดตั้งนี้ใช้{ $line_break }

journal.cli.host.config.identity.root.from.current.executable = solstone journal config: { $error }

journal.cli.host.config.journal.path.contains.shell.active.character = solstone journal config: ถูกปฏิเสธ: พาธของ journal มีอักขระพิเศษที่มีผลต่อการทำงานของเชลล์: { $path }

journal.cli.host.config.journal.path.source.tree.fallback.path = solstone journal config: ถูกปฏิเสธ: { $path } เป็นพาธสำรองภายในซอร์ส แต่ตำแหน่งนี้ไม่ใช่ชุดซอร์สที่เช็กเอาต์

journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at = เริ่มบริการที่โฟลเดอร์เดิมของ journal ใหม่ไม่ได้

journal.cli.host.config.missing.current.move.source.does.not.exist = solstone journal config: ถูกปฏิเสธ: ไม่มีต้นทางที่จะย้าย: { $path }

journal.cli.host.config.missing.parent.move.target.parent.does.not = solstone journal config: ถูกปฏิเสธ: ไม่มีไดเรกทอรีแม่ของปลายทางที่จะย้ายไป: { $directory }

journal.cli.host.config.overlap = solstone journal config: ถูกปฏิเสธ: { $target } ทับซ้อนกับโฟลเดอร์ journal ปัจจุบัน { $current }

journal.cli.host.config.plan.action.action = การดำเนินการ:  { $action }

journal.cli.host.config.plan.current.left.intact.re.adopt = journal ปัจจุบันจะอยู่ครบตามเดิม หากต้องการกลับมาใช้ภายหลัง: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.plan.current.path.state = ปัจจุบัน: { $path } ({ $state })

journal.cli.host.config.plan.dry.run.yes.nothing.will = จำลองการทำงาน: ใช่ จะไม่มีการเปลี่ยนแปลง

journal.cli.host.config.plan.filesystem.different.devices = ระบบไฟล์: คนละอุปกรณ์

journal.cli.host.config.plan.filesystem.same.device = ระบบไฟล์: อุปกรณ์เดียวกัน

journal.cli.host.config.plan.move = ย้าย

journal.cli.host.config.plan.plan.summary = { $literal_1 } - สรุปแผน

journal.cli.host.config.plan.proceed = ดำเนินการต่อ

journal.cli.host.config.plan.re.run.with.yes.proceed = รันอีกครั้งพร้อม { $literal_1 } เพื่อดำเนินการต่อ

journal.cli.host.config.plan.switch = สลับ

journal.cli.host.config.plan.target.path.state = ปลายทาง:  { $path } ({ $state })

journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or = ไม่รู้จักตำแหน่ง journal ที่บันทึกไว้หรืออ่านตำแหน่งนั้นไม่ได้ การตั้งค่ายังไม่ได้เปลี่ยน

journal.cli.host.config.preflight.coordinates.settings.could.not.be.read = อ่านการตั้งค่าของคุณไม่ได้ การตั้งค่ายังไม่ได้เปลี่ยน: { $error }

journal.cli.host.config.prepare.folder.relocation.requires.managed.posix = การย้ายตำแหน่งโฟลเดอร์ journal ต้องใช้การติดตั้ง { $literal_1 } แบบที่มีการจัดการ

journal.cli.host.config.read.wrapper.targets.cannot.read.path.e = solstone journal config: ถูกปฏิเสธ: อ่าน { $path } ไม่ได้: { $e }

journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command = ตำแหน่ง journal เปลี่ยนไประหว่างที่คำสั่งนี้รอ ลองเปลี่ยนโฟลเดอร์อีกครั้ง

journal.cli.host.config.refusal.current.current.state.and.target = solstone journal config: ถูกปฏิเสธ: ปัจจุบันมีสถานะ { $current_state } และปลายทางมีสถานะ { $target_state }; แฟล็กที่ใช้ได้: { $flags }

journal.cli.host.config.rewrite.preflighted.with.path.not.utf8 = พาธของ journal ไม่ใช่ { $literal_1 }

journal.cli.host.config.run.move.could.not.stop.service.before = solstone journal config: หยุดบริการก่อนย้ายไม่ได้ ({ $error })

journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move = solstone journal config: หยุดบริการก่อนย้ายไม่ได้

journal.cli.host.config.run.move.move.failed.e = solstone journal config: ย้ายไม่สำเร็จ: { $e }

journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted = ย้าย journal อัปเดตตัวครอบคำสั่ง และเริ่มบริการใหม่แล้ว

journal.cli.host.config.run.move.remains.at.target.could.not = journal ยังอยู่ที่ { $target } บันทึกตำแหน่งใหม่ไม่สำเร็จ: { $e }; ลองอีกครั้ง: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.remains.at.target.retry.path = journal ยังอยู่ที่ { $target }; ลองอีกครั้ง: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.service.installed.but.not.running = ติดตั้งบริการแล้ว แต่ยังไม่ทำงาน ย้าย journal และอัปเดตตัวครอบคำสั่งแล้ว

journal.cli.host.config.run.move.service.not.installed.moved.wrapper = ยังไม่ได้ติดตั้งบริการ ย้าย journal และอัปเดตตัวครอบคำสั่งแล้ว

journal.cli.host.config.run.move.wrapper.updated.target.but.service = อัปเดตตัวครอบคำสั่งให้ใช้ { $target } แล้ว แต่เริ่มบริการไม่สำเร็จ ให้เริ่มใหม่ด้วยตนเอง

journal.cli.host.config.run.switch.cannot.create.path.e = solstone journal config: ถูกปฏิเสธ: สร้าง { $path } ไม่ได้: { $e }

journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers = solstone journal config: ถูกปฏิเสธ: ตรวจสอบตัวครอบคำสั่งที่จัดการให้ไม่ได้: { $error }

journal.cli.host.config.run.switch.cannot.lock.managed.wrappers = solstone journal config: ถูกปฏิเสธ: ล็อกตัวครอบคำสั่งที่จัดการให้ไม่ได้: { $error }

journal.cli.host.config.run.switch.could.not.finish.saving.new = บันทึกตำแหน่งใหม่ของ journal ไม่สำเร็จ: { $message }; ลองอีกครั้ง: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes = บันทึกตำแหน่งใหม่ของ journal ไม่สำเร็จ: { $e }; ลองอีกครั้ง: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.stop.service.before = หยุดบริการก่อนเปลี่ยนโฟลเดอร์ journal ไม่ได้

journal.cli.host.config.run.switch.now.at.target.could.not = ตอนนี้ journal ของคุณอยู่ที่ { $target } แต่อัปเดตบริการไม่ได้: { $error }; ลองอีกครั้ง: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.service.installed.but.not.running = ติดตั้งบริการแล้ว แต่ยังไม่ทำงาน อัปเดตตัวครอบคำสั่งแล้ว

journal.cli.host.config.run.switch.service.not.installed.wrapper.updated = ยังไม่ได้ติดตั้งบริการ อัปเดตตัวครอบคำสั่งแล้ว

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service = solstone journal config: เขียนตัวครอบคำสั่งใหม่ให้ใช้ { $target } แล้ว แต่รันการเริ่มบริการ journal ใหม่ไม่ได้ ({ $error }) ให้เริ่มใหม่ด้วยตนเอง

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually = solstone journal config: เขียนตัวครอบคำสั่งใหม่ให้ใช้ { $target } แล้ว แต่ "{ $literal_1 }" จบด้วยรหัส { $code } ตรวจสอบแล้วเริ่มใหม่ด้วยตนเอง

journal.cli.host.config.run.switch.wrapper.updated.service.restarted = อัปเดตตัวครอบคำสั่งและเริ่มบริการใหม่แล้ว

journal.cli.host.config.run.unsupported.folder.service.action = ไม่รองรับการดำเนินการกับบริการสำหรับโฟลเดอร์ journal นี้

journal.cli.host.config.service.summary.service.installed.and.running.will = บริการ: ติดตั้งและกำลังทำงาน จะหยุดบริการ ย้าย เขียนตัวครอบคำสั่งใหม่ แล้วเริ่มบริการใหม่

journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart = บริการ: ติดตั้งและกำลังทำงาน จะเขียนตัวครอบคำสั่งใหม่แล้วเริ่มบริการใหม่

journal.cli.host.config.service.summary.service.installed.but.not.running = บริการ: ติดตั้งแล้วแต่ไม่ทำงาน จะย้ายและเขียนตัวครอบคำสั่งใหม่

journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper = บริการ: ติดตั้งแล้วแต่ไม่ทำงาน จะเขียนตัวครอบคำสั่งใหม่

journal.cli.host.config.service.summary.service.not.installed.will.move = บริการ: ยังไม่ได้ติดตั้ง จะย้ายและเขียนตัวครอบคำสั่งใหม่

journal.cli.host.config.service.summary.service.not.installed.will.rewrite = บริการ: ยังไม่ได้ติดตั้ง จะเขียนตัวครอบคำสั่งใหม่

journal.cli.host.config.show.next.next = ถัดไป: { $next }

journal.cli.host.config.show.source.built.in.default = ค่าเริ่มต้นในตัว ({ $literal_1 })

journal.cli.host.config.show.source.source.tree.fallback = ตำแหน่งสำรองภายในซอร์ส

journal.cli.host.config.show.source.user.toml = การกำหนดค่าของคุณ ({ $literal_1 })

journal.cli.host.config.state.active = ใช้งานอยู่

journal.cli.host.config.state.not.active = ไม่ได้ใช้งาน

journal.cli.host.config.usage = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }

journal.cli.host.config.wrapper.next.move.path.aside.then.run = ย้าย { $path } ออกไปไว้ที่อื่น แล้วรัน "{ $literal_1 }"

journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run = solstone journal config: ถูกปฏิเสธ: { $wrapper } ไม่ใช่ตัวครอบคำสั่งที่จัดการให้ (รัน "{ $literal_1 }" เพื่อติดตั้งตัวครอบคำสั่งก่อน)

journal.cli.host.contract.build.bundle.browser.schema.bytes.diverged.from = contract: ไบต์ของสคีมาเบราว์เซอร์ไม่ตรงกับ { $literal_1 }

journal.cli.host.contract.build.bundle.cannot.read.browser.schema.path = contract: อ่านสคีมาเบราว์เซอร์ { $path } ไม่ได้: { $error }

journal.cli.host.contract.build.bundle.invalid.json.schema.path = contract: สคีมา { $literal_1 } ที่ { $path } ไม่ถูกต้อง: { $error }

journal.cli.host.contract.build.bundle.missing.required.schema.sources.sources = contract: ไม่มีต้นทางสคีมาที่จำเป็น: { $sources }

journal.cli.host.contract.build.bundle.path.duplicate.format.id.format = contract: { $path }: ID รูปแบบตามข้อกำหนดของ journal ซ้ำกัน "{ $format_id }"

journal.cli.host.contract.build.bundle.path.format.id.must.be = contract: { $path }: { $literal_1 } ต้องเป็นสตริง

journal.cli.host.contract.build.bundle.schema.must.be.json.object = contract: สคีมาต้องเป็นออบเจ็กต์ { $literal_1 }: { $path }

journal.cli.host.contract.build.help = usage: { $syntax }{ $line_break }{ $line_break }สร้างชุดข้อกำหนดของ journal{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_15 }ตรวจว่าชุดข้อกำหนดเป็นเวอร์ชันล่าสุดโดยไม่เขียนข้อมูล{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }รากของชุดซอร์สข้อกำหนดที่เช็กเอาต์หรือแพ็กเกจที่ติดตั้ง{ $line_break }

journal.cli.host.contract.build.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.check.help = usage: { $syntax }{ $line_break }{ $line_break }ตรวจสอบชุดข้อกำหนดและไฟล์ journal กับสคีมาของแต่ละอย่าง{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }ราก journal เพิ่มเติมที่จะตรวจสอบ (ระบุซ้ำได้){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }รากของชุดซอร์สข้อกำหนดที่เช็กเอาต์หรือแพ็กเกจที่ติดตั้ง{ $line_break }

journal.cli.host.contract.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.classify.breaking.changes.bundle.malformed = ชุดข้อกำหนด solstone journal contract มีรูปแบบผิด

journal.cli.host.contract.classify.breaking.changes.format.removed.format = { $format }: นำรูปแบบออกแล้ว

journal.cli.host.contract.classify.breaking.changes.format.removed.key.field.field = { $format }: นำฟิลด์คีย์ "{ $field }" ออกแล้ว

journal.cli.host.contract.classify.breaking.changes.format.removed.producer.path.path = { $format }: นำพาธของตัวสร้าง "{ $path }" ออกแล้ว

journal.cli.host.contract.discover.schema.sources.path.missing.meta = contract: { $path }: ไม่พบ { $contract_meta }

journal.cli.host.contract.fixture.journal.fixture.missing.path = contract: ไม่พบ journal สำหรับทดสอบ: { $path }

journal.cli.host.contract.format.errors.invalid.json.schema = สคีมา { $literal_1 } ไม่ถูกต้อง: { $error }

journal.cli.host.contract.from.root.package.tree.not.found.path = contract: ไม่พบโครงสร้างแพ็กเกจ solstone: { $path }

journal.cli.host.contract.help = usage: { $syntax }{ $line_break }{ $line_break }สร้างและตรวจสอบชุดข้อกำหนดของ journal{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_15 }สร้างชุดข้อกำหนด{ $line_break }{ $spaces_4 }{ $subcommand_8 }{ $spaces_15 }ตรวจสอบชุดข้อกำหนดและไฟล์ journal{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.contract.load.json.invalid.json.in.path = contract: { $literal_1 } ใน { $path } ไม่ถูกต้อง: { $error }

journal.cli.host.contract.metadata.path.allowed.producers.must.be = contract: { $path }: { $literal_1 } ต้องเป็นรายการ

journal.cli.host.contract.metadata.path.key.fields.must.be = contract: { $path }: { $literal_1 } ต้องเป็นรายการ

journal.cli.host.contract.metadata.path.missing.metadata.key = contract: { $path }: ขาดข้อมูลกำกับข้อกำหนด: { $key }

journal.cli.host.contract.resolve.could.not.inspect.current.executable = contract: ตรวจสอบไฟล์ปฏิบัติการปัจจุบันไม่ได้: { $error }

journal.cli.host.contract.resolve.from.executable.could.not.locate.installed.package = contract: ไม่พบแพ็กเกจ solstone ที่ติดตั้งหรือชุดซอร์สที่เช็กเอาต์จาก { $path }

journal.cli.host.contract.run.build.cannot.create.bundle.directory = contract: สร้างไดเรกทอรีชุดข้อกำหนดไม่ได้: { $error }

journal.cli.host.contract.run.build.cannot.write.path = contract: เขียน { $path } ไม่ได้: { $error }

journal.cli.host.contract.run.build.path.stale.run.build = { $path } ล้าสมัย ให้รัน `{ $literal_1 }`

journal.cli.host.contract.run.build.wrote.path = เขียน { $path } แล้ว

journal.cli.host.contract.run.check.bundle.artifact.missing.path = contract: ไม่พบไฟล์ประกอบของชุดข้อกำหนด: { $path }

journal.cli.host.contract.run.check.no.covered.files.found.under = contract: ไม่พบไฟล์ที่อยู่ภายใต้ข้อกำหนดใน { $path }

journal.cli.host.contract.run.check.tree.not.found.path.expected = contract: ไม่พบโครงสร้าง journal: { $path } (คาดไว้ที่ { $expected })

journal.cli.host.contract.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.validate.contract.file.unsupported.file.kind.kind = ไม่รองรับชนิดไฟล์ตามข้อกำหนดนี้: { $kind }

journal.cli.host.contract.validate.headered.jsonl.headered.jsonl.requires.header.line = { $literal_1 } ต้องมีบรรทัดส่วนหัว

journal.cli.host.contract.validate.headered.jsonl.invalid.utf8 = { $literal_1 } ไม่ถูกต้อง: { $error }

journal.cli.host.contract.validate.headered.jsonl.line.must.be.json.object = บรรทัดต้องเป็นออบเจ็กต์ { $literal_1 }

journal.cli.host.contract.validate.headered.jsonl.missing.schema.definition = ไม่พบคำจำกัดความของสคีมา

journal.cli.host.contract.validate.json.invalid.json = { $literal_1 } ไม่ถูกต้อง: { $error }

journal.cli.host.contract.validated = { $quantity ->
   *[other] ตรวจสอบไฟล์ที่อยู่ภายใต้ข้อกำหนด { $display_count } ไฟล์ใน { $root } แล้ว
}

journal.cli.host.contract.walk.four.levels.cannot.read.entry = contract: อ่านรายการ journal ไม่ได้: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.path = contract: อ่าน { $path } ไม่ได้: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.schema.entry = contract: อ่านรายการสคีมาไม่ได้: { $error }

journal.cli.host.convey.help = usage: { $syntax }{ $line_break }{ $line_break }อินเทอร์เฟซเว็บ { $term }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }พอร์ตสำหรับให้บริการ{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_2 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_4 }เปิดบันทึกระบบสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.cortex.help = usage: { $syntax }{ $line_break }{ $line_break }ตัวจัดการ talent { $term } { $term_4 }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_2 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_4 }เปิดบันทึกระบบสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.cortex.service.cortex.service.failed = บริการ cortex ทำงานไม่สำเร็จ: { $error }

journal.cli.host.cortex.usage = usage: { $syntax }{ $line_break }

journal.cli.host.down.help = usage: { $syntax }{ $line_break }{ $line_break }หยุดบริการ journal{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.facet.candidates.help = usage: { $syntax }{ $line_break }{ $line_break }บันทึก facet ที่เข้าข่ายให้ตรวจทานซ้ำ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }เปิดบันทึกระบบสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.facet.candidates.recorded = { $quantity ->
   *[other] บันทึกหรืออัปเดต facet ที่เข้าข่าย { $display_count } รายการแล้ว
}

journal.cli.host.facet.candidates.run.facet.candidates = solstone journal facet-candidates: ข้อผิดพลาด: { $error }

journal.cli.host.facet.candidates.run.facet.candidates.root.path.not = solstone journal facet-candidates: ข้อผิดพลาด: ราก journal { $path } ไม่ใช่ไดเรกทอรี

journal.cli.host.facet.candidates.usage = usage: { $syntax }{ $line_break }

journal.cli.host.grab.help = usage: { $syntax }{ $line_break }{ $line_break }ไล่ดูเฟรมภาพหน้าจอที่พบ และเลือกเขียนภาพของเฟรมได้{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_11 }โทเค็นพาธ: { $path_tokens }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_6 }เขียนภาพของเฟรมที่เลือกไว้ที่นี่ ({ $extension }, { $extension_12 }, { $extension_13 } หรือ{ $line_break }{ $spaces_17 }{ $extension_15 }){ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_8 }แทนที่พาธผลลัพธ์ที่มีอยู่{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_9 }แสดงผลเป็น { $term } แทนตารางหรือข้อความธรรมดา{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_2 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_4 }เปิดบันทึกระบบสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.grab.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.callosum.clients = { $quantity ->
   *[other] Callosum: ไคลเอนต์ { $clients } ราย
}

journal.cli.host.health.ced.ready = เอนจินและโมเดลติดแท็กเสียง ced.cpp พร้อมใช้งาน

journal.cli.host.health.ced.unsupported = การติดตั้ง ced: ไม่รองรับแพลตฟอร์ม { $os }/{ $arch } จึงข้ามไฟล์ทรัพยากรติดแท็กเสียงของ ced

journal.cli.host.health.crash.attempts = { $quantity ->
   *[other] { $space_2 }{ $name } ลองเริ่มใหม่ { $attempts } ครั้ง
}

journal.cli.host.health.crash.reason = { $quantity ->
   *[other] { $space_2 }{ $name } ลองเริ่มใหม่ { $attempts } ครั้ง{ $space_2 }{ $reason }
}

journal.cli.host.health.crashed = { $line_break }หยุดทำงานกะทันหัน:{ $line_break }

journal.cli.host.health.heartbeat.ok = การส่งสถานะ: ปกติ{ $line_break }

journal.cli.host.health.heartbeat.stale = { $line_break }การส่งสถานะ: เก่าเกินกำหนด ({ $stale })

journal.cli.host.health.held = { $space_2 }พัก { $partition } ไว้ { $reason }

journal.cli.host.health.help = usage: { $syntax }{ $line_break }{ $line_break }แสดงสถานะบริการที่ตัวควบคุมเก็บไว้{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }เปิดการแสดงผลสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.health.logs.help = usage: { $syntax }{ $line_break }{ $line_break }ดูบันทึกการทำงานของบริการ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_18 }จำนวนบรรทัดที่จะแสดง (ค่าเริ่มต้น: 5){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_20 }แสดงบันทึกระบบที่เข้ามาอย่างต่อเนื่อง{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }แสดงแถวตั้งแต่ { $argument } เป็นต้นไป{ $line_break }{ $spaces_2 }{ $option_13 }{ $spaces_8 }แสดงแถวของบริการเดียว{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }แสดงแถวที่ตรงกับ { $argument_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }เปิดการแสดงผลสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.health.logs.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.media.absent = ตัวประมวลผลสื่อ: ไม่รายงานสถานะ

journal.cli.host.health.media.depth.stale = ตัวประมวลผลสื่อ: รอดำเนินการ { $depth } รายการ (ข้อมูลเก่าเกินกำหนด ผ่านมา { $seconds } วินาทีจากสัญญาณล่าสุด)

journal.cli.host.health.media.idle = ตัวประมวลผลสื่อ: ว่าง

journal.cli.host.health.media.pending = ตัวประมวลผลสื่อ: รอดำเนินการ { $depth } รายการ

journal.cli.host.health.media.stale = ตัวประมวลผลสื่อ: ข้อมูลเก่าเกินกำหนด (ผ่านไป { $seconds } วินาทีจากสัญญาณล่าสุด)

journal.cli.host.health.not.running = เชื่อมต่อไม่ได้: journal ของคุณไม่ได้ทำงาน{ $line_break }

journal.cli.host.health.queue = { $space_2 }ในคิว { $name } { $count }

journal.cli.host.health.queue.hold = { $space_2 }พักคิว { $reason } { $details }

journal.cli.host.health.rfdetr.assets = การตรวจจับวัตถุทำงานได้ไม่เต็มที่เพราะใช้ไฟล์ทรัพยากร RF-DETR ไม่ได้ ระบบจะสร้างคำอธิบายหน้าจอต่อไป ใช้ `{ $command }` เพื่อตรวจสอบหรือซ่อมไฟล์ทรัพยากร RF-DETR

journal.cli.host.health.rfdetr.package = การตรวจจับวัตถุใช้งานไม่ได้ ซ่อมแซมหรือติดตั้ง journal ของคุณใหม่

journal.cli.host.health.rfdetr.ready = เอนจินและโมเดลตรวจจับวัตถุ rf-detr.cpp พร้อมใช้งาน

journal.cli.host.health.rfdetr.unsupported = การติดตั้ง rf-detr: ไม่รองรับแพลตฟอร์ม { $os }/{ $arch } จึงข้ามไฟล์ทรัพยากรตรวจจับวัตถุของ rf-detr

journal.cli.host.health.runtime = เชื่อมต่อไม่ได้: รันไทม์ตรวจสถานะระบบใช้งานไม่ได้: { $message }{ $line_break }

journal.cli.host.health.service.days = { $space_2 }{ $name } pid { $pid }{ $space_2 }ทำงานมา { $days } วัน

journal.cli.host.health.service.days.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }ทำงานมา { $days } วัน { $hours } ชม.

journal.cli.host.health.service.days.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }ทำงานมา { $days } วัน { $hours } ชม. { $minutes } นาที

journal.cli.host.health.service.days.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }ทำงานมา { $days } วัน { $minutes } นาที

journal.cli.host.health.service.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }ทำงานมา { $hours } ชม.

journal.cli.host.health.service.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }ทำงานมา { $hours } ชม. { $minutes } นาที

journal.cli.host.health.service.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }ทำงานมา { $minutes } นาที

journal.cli.host.health.service.seconds = { $space_2 }{ $name } pid { $pid }{ $space_2 }ทำงานมา { $seconds } วินาที

journal.cli.host.health.services = บริการ:{ $line_break }

journal.cli.host.health.socket.encoding = เชื่อมต่อไม่ได้: พาธซ็อกเก็ต callosum ไม่ใช่ UTF-8 ที่ถูกต้อง{ $line_break }

journal.cli.host.health.socket.inspect = เชื่อมต่อไม่ได้: ตรวจสอบซ็อกเก็ต callosum ไม่ได้: { $reason }{ $line_break }

journal.cli.host.health.socket.missing = เชื่อมต่อไม่ได้: ไม่พบซ็อกเก็ต callosum ที่ { $path }{ $line_break }

journal.cli.host.health.socket.type = พาธไม่ใช่ซ็อกเก็ต Unix

journal.cli.host.health.status.error = เชื่อมต่อไม่ได้: ข้อผิดพลาดสถานะตัวควบคุม: { $service }: { $reason }{ $line_break }

journal.cli.host.health.status.invalid = เชื่อมต่อไม่ได้: ตัวควบคุมส่งชุดข้อมูลสถานะที่ไม่ถูกต้องที่ { $path }

journal.cli.host.health.task.running = { $space_2 }{ $name } { $duration } วินาที

journal.cli.host.health.task.slow = { $space_2 }{ $name } { $duration } วินาที{ $space_2 }ช้า (ขีดจำกัด { $limit } วินาที)

journal.cli.host.health.task.stuck = { $space_2 }{ $name } { $duration } วินาที{ $space_2 }ค้าง (ขีดจำกัด { $limit } วินาที)

journal.cli.host.health.tasks = งาน:{ $line_break }

journal.cli.host.health.tasks.empty = งาน: ไม่มี{ $line_break }

journal.cli.host.health.timeout = หมดเวลารอสถานะจากตัวควบคุม (10 วินาที){ $line_break }

journal.cli.host.health.timeout.malformed.frames = { $quantity ->
   *[other] หมดเวลารอสถานะจากตัวควบคุม (10 วินาที; ทิ้งเฟรมที่มีรูปแบบผิด { $count } เฟรม){ $line_break }
}

journal.cli.host.health.usage = usage: { $syntax }{ $line_break }

journal.cli.host.heartbeat.error = { $command }: { $detail }

journal.cli.host.heartbeat.help = usage: { $syntax }{ $line_break }{ $line_break }รันการซ่อมสถานะระบบแบบให้ผลแน่นอน{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_5 }ตรวจสอบทั้งหมดโดยไม่สนว่าตรวจล่าสุดเมื่อใด{ $line_break }

journal.cli.host.heartbeat.oplog = สร้าง oplog ของการส่งสถานะไม่สำเร็จ: { $detail }

journal.cli.host.heartbeat.usage = usage: { $syntax }{ $line_break }

journal.cli.host.hosted.service.hosted.service.admission.refused = ปฏิเสธการอนุญาตให้บริการ { $service } ที่โฮสต์ทำงาน: { $error }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.day = แสดงข้อความแจ้งวันที่นำเข้าไม่ได้: { $error }{ $line_break }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.size = แสดงขนาดข้อมูลที่จะนำเข้าไม่ได้: { $error }{ $line_break }

journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt = ไฟล์ทรัพยากร parakeet: กำลังดาวน์โหลดโมเดล { $model } { $literal_4 } ({ $literal_3 }) จาก { $literal_2 } ดู { $literal_1 }

journal.cli.host.install.models.help.v2 = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }{ $line_break }ติดตั้งและตรวจยืนยันโมเดล { $argument } ที่มาพร้อม { $term } ({ $argument_8 } บนเครื่องและ{ $line_break }ไฟล์ทรัพยากร { $term_9 }{ $path } ที่มาพร้อมกัน) ค่าเริ่มต้นจะตรวจไฟล์ประกอบ { $argument_8 } บนเครื่อง{ $line_break }และดาวน์โหลดหากไม่มี; { $flag } ดาวน์โหลดใหม่; { $flag_12 } ตรวจยืนยันอย่างเดียวและจบด้วย{ $line_break }รหัสที่ไม่ใช่ศูนย์หากมีปัญหา{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_15 }ตรวจยืนยันไฟล์ทรัพยากรที่มาพร้อมกันและไฟล์ประกอบ { $argument_8 } บนเครื่อง{ $line_break }{ $spaces_24 }โดยไม่ดาวน์โหลด{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_15 }ข้ามสถานะความพร้อม แล้วดาวน์โหลดใหม่และตรวจยืนยัน{ $line_break }{ $spaces_24 }ไฟล์ประกอบ { $argument_8 } บนเครื่อง{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_7 }ติดตั้งหรือตรวจยืนยันเฉพาะโมเดลที่จำเป็นต่อความพร้อมของ journal{ $line_break }{ $spaces_24 }โดยไม่ดาวน์โหลดผู้ให้บริการเสริม{ $line_break }{ $spaces_2 }{ $flag_23 } { $choices }{ $line_break }{ $spaces_24 }รุ่นของ journal ที่จะติดตั้งหรือตรวจยืนยัน { $literal } ใช้ค่า{ $line_break }{ $spaces_24 }{ $argument_26 } บน { $literal_27 }{ $path_28 } แล้วจึงตรวจหาแบบ { $literal }{ $line_break }

journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform = การติดตั้ง { $literal_1 }: ไม่รองรับแพลตฟอร์ม { $os }/{ $arch } จึงข้ามไฟล์ทรัพยากรตรวจจับวัตถุของ { $literal_1 }

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent = โมเดล parakeet { $model_name }: { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying = โมเดล parakeet { $model_name }: กำลังตรวจยืนยันการดาวน์โหลด

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting = การตั้งค่า parakeet: กำลังเริ่มดาวน์โหลด

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files = การตั้งค่า parakeet: กำลังดาวน์โหลดไฟล์ที่จำเป็น { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model = กำลังเตรียมโมเดลเสียงพูด parakeet: { $model_name }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model = ตรวจสอบ { $literal_1 } ไม่สำเร็จ: ไม่พบโมเดลที่ { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name = ตรวจสอบ { $literal_1 } ไม่สำเร็จ: ไม่พบ { $name } ที่ { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name.not.executable.at.path = ตรวจสอบ { $literal_1 } ไม่สำเร็จ: เรียกใช้ { $name } ที่ { $path } ไม่ได้

journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing = ไม่มีพาธของโมเดล parakeet

journal.cli.host.install.models.parakeet.ready.parakeet.path.missing = ไม่มีพาธ parakeet

journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os = การติดตั้ง parakeet: ไม่รองรับแพลตฟอร์ม { $os }/{ $arch }; รองรับ { $literal_1 }, { $literal_2 }

journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside = parakeet: ระบบรู้จำเสียงพูดมาพร้อมแอป journal บน windows จึงไม่ต้องดาวน์โหลด

journal.cli.host.install.models.ready.line.model.ready.path = โมเดลพร้อมใช้งาน: { $path }

journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu = { $literal_1 }={ $literal_2 } ไม่ถูกต้อง ใช้ { $literal_3 } บน { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu = { $literal_1 }='{ $value }' ไม่ถูกต้อง ใช้ { $literal_3 } หรือ { $literal_2 }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on = ไม่รองรับรุ่น { $literal_1 } บน { $os }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch = ไม่รองรับรุ่น { $literal_1 } บน { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on = ไม่รองรับรุ่น { $literal_1 } บน { $os }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch = ไม่รองรับรุ่น { $literal_1 } บน { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on = ไม่รองรับรุ่น { $literal_1 } บน { $os }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch = ไม่รองรับรุ่น { $literal_1 } บน { $os }/{ $arch }

journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled = ไฟล์ทรัพยากร rf-detr: กำลังตรวจยืนยันเอนจิน { $literal_2 } { $version } ({ $literal_3 }) และค่าน้ำหนัก { $literal_4 } nano { $literal_5 } ({ $literal_3 }) ที่มาพร้อมกัน ดู { $literal_1 }

journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or = การตรวจจับวัตถุใช้งานไม่ได้ ซ่อมแซมหรือติดตั้ง journal ของคุณใหม่ { $error }

journal.cli.host.install.models.run.inner.speech.install.already.running.wait = กำลังติดตั้งระบบเสียงพูดอยู่ รอให้เสร็จ

journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed = ตรวจยืนยันไฟล์ทรัพยากรที่มาพร้อมกันไม่สำเร็จ: { $error }

journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix = กำลังดูสถานะการติดตั้ง parakeet: { $state }{ $suffix }

journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for = กำลังติดตั้ง parakeet สำหรับปลายทางอื่นอยู่แล้ว

journal.cli.host.install.models.run.inner.with.parakeet.install.failed = ติดตั้ง parakeet ไม่สำเร็จ

journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install = หมดเวลาขณะดูสถานะการติดตั้ง parakeet

journal.cli.host.install.models.usage = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }

journal.cli.host.install.provider.dispatch.message.provider.install.failed = ติดตั้ง { $provider } ไม่สำเร็จ

journal.cli.host.install.provider.global.local.model.assets.downloading.llama = ไฟล์ทรัพยากรของโมเดลบนเครื่อง: กำลังดาวน์โหลดรันไทม์ { $literal_4 } ({ $literal_7 }; บิลด์ { $literal_6 } ยังมีส่วนประกอบรันไทม์ภายใต้ใบอนุญาต { $literal_5 }) และโมเดล ({ $literal_3 }) จาก { $literal_2 } ดู { $literal_1 }

journal.cli.host.install.provider.global.local.thinking.downloads.model.and = การคิดบนเครื่องจะดาวน์โหลดโมเดลและตัวฉายข้อมูลภาพ ({ $literal_3 }) จาก { $literal_2 } เมื่อจำเป็น รันไทม์มาพร้อม journal ดู { $literal_1 }

journal.cli.host.install.provider.global.local.thinking.downloads.model.apache = การคิดบนเครื่องดาวน์โหลดโมเดล ({ $literal_3 }) จาก { $literal_2 } รันไทม์ { $literal_4 } มาพร้อม journal ดู { $literal_1 }

journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech = { $literal_2 } และโมเดลเสียงพูดมาพร้อม journal บน windows จึงไม่ต้องติดตั้งอะไร ดู { $literal_1 }

journal.cli.host.install.provider.global.parakeet.cpp.can.t.run = { $literal_1 } ทำงานบน mac ไม่ได้ mac ใช้โมเดล { $literal_2 } ถอดเสียงแทน

journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model = { $literal_3 } มาพร้อม journal ก่อนจะทำงานได้ journal ของคุณจะดึงโมเดลเสียงพูด ({ $literal_4 }) จาก { $literal_2 } มาเก็บในแคชผู้ให้บริการของ journal นี้ ดู { $literal_1 }

journal.cli.host.install.provider.help = usage: { $syntax }{ $line_break }{ $line_break }ติดตั้งรันไทม์ของผู้ให้บริการหรือลองติดตั้งอีกครั้ง{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }ผู้ให้บริการที่จะติดตั้ง: "{ $literal }" หรือ "{ $literal_7 }"{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target = การส่งลายนิ้วมือของ local ไม่มี target_fingerprint_sha256

journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for = กำลังติดตั้ง { $provider } สำหรับปลายทางอื่นอยู่แล้ว

journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install = หมดเวลาขณะดูสถานะการติดตั้ง { $provider }

journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix = กำลังดูสถานะการติดตั้ง { $provider }: { $state }{ $suffix }

journal.cli.host.install.provider.run.inner.with.parakeet.already.installed = ติดตั้ง parakeet แล้ว

journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local = ไม่รองรับผู้ให้บริการ { $provider }; รองรับ: { $literal_1 }

journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed = ติดตั้ง local แล้ว

journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider = อ่านสถานะการติดตั้ง { $provider } ที่บันทึกไว้ไม่ได้: { $error }

journal.cli.host.install.provider.usage = usage: { $syntax }{ $line_break }

journal.cli.host.installation.executable = ระบุพาธของไฟล์ปฏิบัติการปัจจุบันไม่ได้: { $error }

journal.cli.host.installation.executable.parent = ไม่พบไดเรกทอรีที่เก็บไฟล์ปฏิบัติการปัจจุบัน

journal.cli.host.installation.recovery = ตรวจยืนยันการติดตั้งนี้ไม่ได้{ $line_break }รัน `{ $setup }` เพื่อตรวจสอบ หากตั้งค่าสำเร็จให้ลองอีกครั้ง{ $line_break }รายละเอียด: { $detail }

journal.cli.host.installation.root = ระบุรากของข้อมูลระบุตัวการติดตั้งจาก { $directory } ไม่ได้

journal.cli.host.logs.count = จำนวนไม่ถูกต้อง: { $detail }

journal.cli.host.logs.follow.descriptor = ทำรายการ { $path } ไม่สำเร็จ: ตัวอธิบาย oplog เปลี่ยนระหว่างติดตามบันทึกระบบ

journal.cli.host.logs.follow.empty = ไม่พบไฟล์บันทึกระบบ

journal.cli.host.logs.follow.failed = { $operation } สำหรับ { $path } ไม่สำเร็จ

journal.cli.host.logs.follow.root = ทำรายการ { $path } ไม่สำเร็จ: ใช้ราก journal ไม่ได้

journal.cli.host.logs.follow.source = { $operation } สำหรับ { $path } ไม่สำเร็จ: { $source }

journal.cli.host.logs.grep.compile = คอมไพล์รูปแบบนิพจน์ทั่วไปไม่ได้

journal.cli.host.logs.grep.invalid = รูปแบบนิพจน์ทั่วไปไม่ถูกต้องที่ตำแหน่งไบต์ { $offset }

journal.cli.host.logs.grep.unsupported = ไม่รองรับคุณสมบัตินิพจน์ทั่วไป "{ $family }" ที่ตำแหน่งไบต์ { $offset }

journal.cli.host.logs.health.error = health logs: { $detail }

journal.cli.host.logs.health.usage = { $command }: ข้อผิดพลาด: { $detail }

journal.cli.host.logs.service.empty = === บันทึกระบบของบริการ === (ไม่มีไฟล์ปลายทางของ oplog)

journal.cli.host.logs.service.error = service logs: { $detail }

journal.cli.host.logs.service.heading = === บันทึกระบบของบริการ ===

journal.cli.host.logs.service.operation = { $operation } ไม่สำเร็จ: { $source }

journal.cli.host.logs.service.unsupported = ข้อผิดพลาด: ไม่รองรับแพลตฟอร์ม "{ $platform }"

journal.cli.host.logs.since.invalid = เวลาไม่ถูกต้อง: "{ $input }" ตัวอย่างค่าที่ใช้ได้: { $examples }

journal.cli.host.logs.since.overflow = ค่า Python int ใหญ่เกินกว่าจะแปลงเป็น C int ได้

journal.cli.host.main.windows.service.admission.failed = อนุญาตให้บริการ windows ทำงานไม่สำเร็จ: { $error }

journal.cli.host.malformed.jsonl.warning.solstone.observe.utils.invalid.json.at.line.in = { $literal_warning_solstone_observe_utils }:{ $literal_json } ไม่ถูกต้องที่บรรทัด { $line } ใน { $path }: { $error }

journal.cli.host.mcp.activity.activity = { $command_solstone_journal_mcp_activity }: { $error }

journal.cli.host.mcp.activity.activity.is.not.compiled.into.this.build = บิลด์นี้ไม่มี { $command_solstone_journal_mcp_activity }

journal.cli.host.mcp.activity.activity.unknown.outcome = { $command_solstone_journal_mcp_activity }: ไม่รู้จักผลลัพธ์ { $value }

journal.cli.host.mcp.activity.activity.unknown.tool = { $command_solstone_journal_mcp_activity }: ไม่รู้จักเครื่องมือ { $value }

journal.cli.host.mcp.activity.bytes = { $space_4 }ไบต์:{ $space_3 }{ $byte_count }

journal.cli.host.mcp.activity.created = { $space_4 }สร้างเมื่อ: { $created }

journal.cli.host.mcp.activity.help = usage: { $syntax }{ $line_break }{ $spaces_37 }{ $syntax_4 }{ $line_break }{ $spaces_37 }{ $syntax_5 }{ $line_break }{ $line_break }แสดงว่าแต่ละการเชื่อมต่อขออะไรและคำขอจบลงอย่างไร{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }เฉพาะการเชื่อมต่อด้วยโทเค็น Bearer ตามป้ายกำกับ{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }เฉพาะการเชื่อมต่อ { $term } ตาม ID ไคลเอนต์{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }เมื่อใช้ { $flag } ให้ระบุสิทธิ์ที่ให้รายการใด หาก ID ไคลเอนต์นั้นมีหลายรายการ{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_10 }เฉพาะคำขอที่ส่งถึงเครื่องมือนี้{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_4 }เฉพาะคำขอที่จบด้วยผลนี้{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_2 }ตั้งแต่วันที่นี้{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_4 }จนถึงวันที่นี้ (รวมวันดังกล่าว){ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_12 }แสดงไม่เกิน N คำขอ ตั้งแต่ 1 ถึง 1000 (ค่าเริ่มต้น: 20){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_15 }แสดง { $term_25 }{ $line_break }

journal.cli.host.mcp.activity.no.match = { $examined_quantity ->
   *[other] ไม่พบรายการที่ตรงกันจาก { $examined } รายการที่ตรวจสอบ อาจมีรายการที่เก่ากว่านี้
}

journal.cli.host.mcp.activity.no.recorded.mcp.activity.matches = ไม่พบกิจกรรม { $literal_mcp } ที่ตรงกันในบันทึก

journal.cli.host.mcp.activity.origin = { $space_4 }ที่มา:{ $space_2 }{ $origin }

journal.cli.host.mcp.activity.raise.limit.or.narrow.day.from.day.to.to.see = เพิ่ม { $literal_limit } หรือจำกัดช่วง { $literal_day_from }/{ $literal_day_to } ให้แคบลงเพื่อดูเพิ่ม

journal.cli.host.mcp.activity.reason = { $space_4 }เหตุผล:{ $space_2 }{ $reason }

journal.cli.host.mcp.activity.record = { $space_4 }รายการ:{ $space_2 }{ $day }/{ $segment }

journal.cli.host.mcp.activity.request = { $space_4 }คำขอ: { $rendered }

journal.cli.host.mcp.activity.request.arguments.exceeded.the.record.bound.and.were.not.stored = { $space_4 }คำขอ: (อาร์กิวเมนต์เกินขีดจำกัดของรายการ จึงไม่ได้จัดเก็บ)

journal.cli.host.mcp.activity.request.legacy = { $space_4 }คำขอ: (สคีมา 1: ไม่ได้บันทึก)

journal.cli.host.mcp.activity.result = { $count_quantity ->
   *[other] { $space_4 }ผลลัพธ์:{ $space_2 }{ $count } รายการ ค่าแฮช { $digest }
}

journal.cli.host.mcp.activity.result.targets = { $count_quantity ->
   *[other] { $space_4 }ผลลัพธ์:{ $space_2 }{ $count } รายการ ค่าแฮช { $digest } เป้าหมาย { $targets }
}

journal.cli.host.mcp.activity.result.truncated = { $count_quantity ->
   *[other] { $space_4 }ผลลัพธ์:{ $space_2 }{ $count } รายการ ค่าแฮช { $digest } เป้าหมาย { $targets }, ...
}

journal.cli.host.mcp.activity.schema.connection = (สคีมา 1: ไม่ได้บันทึกการเชื่อมต่อ)

journal.cli.host.mcp.activity.shown.complete = { $shown_quantity ->
   *[other] แสดง { $shown } จาก { $examined } รายการที่ตรวจสอบ { $counts }
}

journal.cli.host.mcp.activity.shown.partial = { $shown_quantity ->
   *[other] แสดง { $shown } จาก { $examined } รายการที่ตรวจสอบ (อาจมีรายการก่อนหน้านี้) { $counts }
}

journal.cli.host.mcp.activity.unreadable = { $count_quantity ->
   *[other] แยกวิเคราะห์ { $count } รายการในช่วงที่ระบุไม่ได้ จึงไม่นับรวมด้านบน
}

journal.cli.host.mcp.connect.clients.footer = เมื่อมีข้อความแจ้ง ให้ป้อนรหัสจับคู่และเลือกสิทธิ์ในเบราว์เซอร์ของคุณ

journal.cli.host.mcp.connect.clients.heading = เชื่อมต่อเอเจนต์เขียนโค้ดบนคอมพิวเตอร์เครื่องนี้:

journal.cli.host.mcp.connect.help = usage: { $syntax }{ $line_break }{ $line_break }แสดงวิธีเชื่อมต่อเอเจนต์เขียนโค้ดบนเครื่องและตรวจสอบความพร้อมของ { $term } ภายในเครื่อง{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $json_option }{ $spaces_8 }แสดงผลเป็น { $json_term } ที่เครื่องอ่านได้{ $line_break }

journal.cli.host.mcp.connect.local.config.error = { $term } ภายในเครื่อง: { $url } (อ่านการกำหนดค่า journal ไม่ได้)

journal.cli.host.mcp.connect.local.disabled = { $term } ภายในเครื่อง: { $url } (ปิดอยู่ในมุมมองเอเจนต์)

journal.cli.host.mcp.connect.local.listening = { $term } ภายในเครื่อง: { $url } (รอรับการเชื่อมต่อ)

journal.cli.host.mcp.connect.local.not.running = { $term } ภายในเครื่อง: { $url } (ไม่ได้ทำงาน ให้เริ่มการทำงานของ journal ของคุณด้วย { $up_cmd } หรือเปิดแอป journal)

journal.cli.host.mcp.connect.local.port.in.use = { $term } ภายในเครื่อง: { $url } (พอร์ต { $port } มีโปรแกรมอื่นใช้งานอยู่)

journal.cli.host.mcp.connect.local.unreachable = { $term } ภายในเครื่อง: { $url } (รายงานว่ากำลังทำงาน แต่ไม่ตอบกลับ)

journal.cli.host.mcp.connect.not.compiled = บิลด์นี้ไม่มี { $cmd }

journal.cli.host.mcp.connect.pairing.closed = ช่วงเวลาที่จับคู่ได้: ปิดอยู่ เปิดมุมมองเอเจนต์ของ journal ของคุณเพื่อรับรหัสจับคู่:

journal.cli.host.mcp.connect.pairing.locked = ช่วงเวลาที่จับคู่ได้: ล็อกอยู่หลังจากพยายามหลายครั้งเกินไป เปิดมุมมองเอเจนต์ของ journal ของคุณเพื่อรับรหัสจับคู่ใหม่:

journal.cli.host.mcp.connect.pairing.open = ช่วงเวลาที่จับคู่ได้: เปิดอยู่ (หมดอายุเมื่อ { $expires_at })

journal.cli.host.mcp.connect.pairing.other.door = ช่วงเวลาที่จับคู่ได้: รหัสจับคู่ปัจจุบันใช้สำหรับช่องทางเชื่อมต่ออื่น เปิดมุมมองเอเจนต์ของ journal ของคุณเพื่อรับรหัสจับคู่สำหรับภายในเครื่อง:

journal.cli.host.mcp.connect.pairing.unavailable = ช่วงเวลาที่จับคู่ได้: ไม่มีข้อมูล (อ่านที่เก็บ { $oauth_term } ไม่ได้)

journal.cli.host.mcp.connect.remote.heading = ช่องทางเชื่อมต่อ { $term } อื่นที่ใช้งานอยู่:

journal.cli.host.mcp.connect.uninitialized = ยังไม่ได้ตั้งค่า journal ของคุณบนคอมพิวเตอร์เครื่องนี้ ให้รัน { $setup_cmd } ก่อน

journal.cli.host.mcp.help = usage: { $syntax }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $line_break }คำสั่งย่อย:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }เปิดเอนด์พอยต์ { $term }{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }เปิดช่องทางเชื่อมต่อสำหรับเอเจนต์บนคอมพิวเตอร์เครื่องนี้{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }แสดงสถานะเอนด์พอยต์ { $term }{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }จัดการโทเค็น Bearer ของ { $term }{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }จัดการรหัสจับคู่สำหรับเอเจนต์{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }จัดการไคลเอนต์ { $term_16 } ที่ลงทะเบียนไว้{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }จัดการสิทธิ์ของการเชื่อมต่อ{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }แสดงว่าแต่ละการเชื่อมต่อขออะไรและคำขอจบลงอย่างไร{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }เรียกอ่านผ่าน { $term } หนึ่งครั้งโดยไม่เปิดพอร์ต{ $line_break }

journal.cli.host.mcp.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $line_break }คำสั่งย่อย:{ $line_break }{ $spaces_2 }{ $subcommand_0 }{ $spaces_15 }แสดงวิธีเชื่อมต่อเอเจนต์เขียนโค้ดบนเครื่องและตรวจสอบความพร้อมของ { $term } ภายในเครื่อง{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }เปิดเอนด์พอยต์ { $term }{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }เปิดช่องทางเชื่อมต่อสำหรับเอเจนต์บนคอมพิวเตอร์เครื่องนี้{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }แสดงสถานะเอนด์พอยต์ { $term }{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }จัดการโทเค็น Bearer ของ { $term }{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }จัดการรหัสจับคู่สำหรับเอเจนต์{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }จัดการไคลเอนต์ { $term_16 } ที่ลงทะเบียนไว้{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }จัดการสิทธิ์ของการเชื่อมต่อ{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }แสดงว่าแต่ละการเชื่อมต่อขออะไรและคำขอจบลงอย่างไร{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }เรียกอ่านผ่าน { $term } หนึ่งครั้งโดยไม่เปิดพอร์ต{ $line_break }

journal.cli.host.mcp.local.door.help = usage: { $syntax }{ $line_break }{ $line_break }เปิดช่องทางเชื่อมต่อสำหรับเอเจนต์บนคอมพิวเตอร์เครื่องนี้{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.mcp.local.door.local.door.is.not.compiled.into.this.build = บิลด์นี้ไม่มี { $command_solstone_journal_mcp_local_door }

journal.cli.host.mcp.local.door.mcp.local.door.failed = mcp local-door ทำงานไม่สำเร็จ: { $class }

journal.cli.host.mcp.oauth.error.detail = { $command_solstone_journal_mcp } { $command } { $operation }: { $error }

journal.cli.host.mcp.oauth.help = usage: { $syntax }{ $line_break }{ $line_break }จัดการไคลเอนต์ { $term } ที่ลงทะเบียนไว้{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $line_break }คำสั่งย่อย:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }แสดงรายชื่อไคลเอนต์ { $term } ที่ลงทะเบียนไว้{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_6 }เพิกถอนสิทธิ์ไคลเอนต์ { $term } ที่ลงทะเบียนไว้{ $line_break }

journal.cli.host.mcp.oauth.list.help = usage: { $syntax }{ $line_break }{ $line_break }แสดงรายชื่อไคลเอนต์ { $term } ที่ลงทะเบียนไว้{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.mcp.oauth.oauth.is.not.compiled.into.this.build = บิลด์นี้ไม่มี { $command_solstone_journal_mcp_oauth }

journal.cli.host.mcp.oauth.oauth.revoke.no.such.oauth.client = { $command_solstone_journal_mcp_oauth_revoke }: ไม่มีไคลเอนต์ { $literal_oauth } ดังกล่าว

journal.cli.host.mcp.oauth.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }เพิกถอนสิทธิ์ไคลเอนต์ { $term } ที่ลงทะเบียนไว้{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_13 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_2 }ไคลเอนต์ที่จะเพิกถอนสิทธิ์{ $line_break }

journal.cli.host.mcp.oauth.revoked.oauth.client = เพิกถอนสิทธิ์ไคลเอนต์ { $literal_oauth } { $client_id } แล้ว

journal.cli.host.mcp.pairing.at.expires.at = หมดอายุเมื่อ { $expires_at }

journal.cli.host.mcp.pairing.at.it.works.only.at.your.own.domain = ใช้ได้เฉพาะที่โดเมนของคุณเอง

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer = ใช้ได้เฉพาะกับเอเจนต์บนคอมพิวเตอร์เครื่องนี้

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer.to = ใช้ได้เฉพาะกับเอเจนต์บนคอมพิวเตอร์เครื่องนี้ หากต้องการเชื่อมต่อเอเจนต์ทางอื่น ให้ใช้ { $literal_door } lan, { $literal_solstone_me } หรือ hostname

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.your.network = ใช้ได้เฉพาะกับเอเจนต์บนเครือข่ายของคุณ

journal.cli.host.mcp.pairing.at.it.works.only.through.solstone.me = ใช้ได้ผ่าน { $literal_solstone_me } เท่านั้น

journal.cli.host.mcp.pairing.at.pairing.generate.no.hostname.is.set.up.for.this.journal = { $command_solstone_journal_mcp_pairing_generate }: ยังไม่ได้ตั้งค่า hostname สำหรับ journal นี้ ให้ตั้งค่าในหน้าเอเจนต์ก่อน

journal.cli.host.mcp.pairing.at.pairing.generate.this.journal.s.config.could.not.be.read = { $command_solstone_journal_mcp_pairing_generate }: อ่านการกำหนดค่าของ journal นี้ไม่ได้

journal.cli.host.mcp.pairing.at.pairing.revoke.no.active.pairing.code.to.revoke = { $command_solstone_journal_mcp_pairing_revoke }: ไม่มีรหัสจับคู่ที่ใช้งานอยู่ให้เพิกถอน

journal.cli.host.mcp.pairing.at.revoked.the.active.pairing.code = เพิกถอนรหัสจับคู่ที่ใช้งานอยู่แล้ว

journal.cli.host.mcp.pairing.at.save.this.now.it.will.not.be.shown.again.and = บันทึกค่านี้ทันที ระบบจะแสดงครั้งนี้ครั้งเดียวและกู้คืนไม่ได้:

journal.cli.host.mcp.pairing.generate.help = usage: { $syntax }{ $line_break }{ $line_break }สร้างรหัสจับคู่สำหรับเอเจนต์ รหัสใช้ได้ครั้งเดียวภายใน 10 นาที และจะแสดงเพียงครั้งเดียว{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $flag } { $choices }{ $line_break }{ $spaces_24 }ช่องทางที่ใช้รหัสได้ (ค่าเริ่มต้น: { $literal } สำหรับเอเจนต์บนคอมพิวเตอร์เครื่องนี้){ $line_break }

journal.cli.host.mcp.pairing.generated = สร้างรหัสจับคู่แล้ว ใช้ได้ครั้งเดียวภายใน 10 นาที

journal.cli.host.mcp.pairing.help = usage: { $syntax }{ $line_break }{ $line_break }จัดการรหัสจับคู่สำหรับเอเจนต์{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $line_break }คำสั่งย่อย:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_4 }สร้างรหัสจับคู่{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_6 }เพิกถอนรหัสจับคู่ปัจจุบัน{ $line_break }

journal.cli.host.mcp.pairing.pairing.is.not.compiled.into.this.build = บิลด์นี้ไม่มี { $command_solstone_journal_mcp_pairing }

journal.cli.host.mcp.pairing.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }เพิกถอนรหัสจับคู่ปัจจุบัน{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.mcp.permission.categories = หมวดหมู่: { $categories }

journal.cli.host.mcp.permission.clear.help = usage: { $syntax }{ $line_break }{ $line_break }ล้างสิทธิ์ของการเชื่อมต่อหนึ่งรายการ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }การเชื่อมต่อด้วยโทเค็น Bearer ตามป้ายกำกับ{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }การเชื่อมต่อ { $term } ตาม ID ไคลเอนต์{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }เมื่อใช้ { $flag } ให้ระบุสิทธิ์ที่ให้รายการใด หาก ID ไคลเอนต์นั้นมีหลายรายการ{ $line_break }

journal.cli.host.mcp.permission.cleared.permission.for.connection = ล้างสิทธิ์ของการเชื่อมต่อ { $connection } แล้ว

journal.cli.host.mcp.permission.connection = การเชื่อมต่อ: { $connection }

journal.cli.host.mcp.permission.evaluation = ผลประเมิน: { $evaluation }

journal.cli.host.mcp.permission.generation = รุ่น: { $generation }

journal.cli.host.mcp.permission.help = usage: { $syntax }{ $line_break }{ $line_break }จัดการสิทธิ์ของการเชื่อมต่อ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $line_break }คำสั่งย่อย:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }แสดงสิทธิ์ของทุกการเชื่อมต่อหรือรายการเดียว{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_9 }กำหนดสิทธิ์ของการเชื่อมต่อหนึ่งรายการ{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_7 }ล้างสิทธิ์ของการเชื่อมต่อหนึ่งรายการ{ $line_break }

journal.cli.host.mcp.permission.list.facets = { $connection }{ $tab }รุ่น: { $generation }{ $tab }ผลประเมิน: { $evaluation }{ $tab }อ่าน: facet ({ $facets })

journal.cli.host.mcp.permission.list.none = { $connection }{ $tab }รุ่น: { $generation }{ $tab }ผลประเมิน: { $evaluation }{ $tab }ไม่มีสิทธิ์อ่าน

journal.cli.host.mcp.permission.list.whole = { $connection }{ $tab }รุ่น: { $generation }{ $tab }ผลประเมิน: { $evaluation }{ $tab }อ่าน: { $literal_whole_journal }

journal.cli.host.mcp.permission.no.mcp.connection.permissions.configured = ยังไม่ได้กำหนดสิทธิ์ของการเชื่อมต่อ { $literal_mcp } ไว้

journal.cli.host.mcp.permission.no.permission.was.configured.for.connection = ยังไม่ได้กำหนดสิทธิ์ของการเชื่อมต่อ { $connection } ไว้

journal.cli.host.mcp.permission.permission.clear = { $command_solstone_journal_mcp_permission_clear }: { $error }

journal.cli.host.mcp.permission.permission.management.is.not.compiled.into.this.build = บิลด์นี้ไม่มีส่วนจัดการ { $command_solstone_journal_mcp_permission }

journal.cli.host.mcp.permission.permission.no.permission.configured = สิทธิ์: ยังไม่ได้กำหนดสิทธิ์

journal.cli.host.mcp.permission.permission.set = { $command_solstone_journal_mcp_permission_set }: { $error }

journal.cli.host.mcp.permission.permission.set.choose.a.category.from = { $command_solstone_journal_mcp_permission_set }: เลือกหมวดหมู่จาก { $categories }

journal.cli.host.mcp.permission.permission.set.choose.places.precision = { $command_solstone_journal_mcp_permission_set }: เลือกระดับรายละเอียดของสถานที่จาก { $levels }

journal.cli.host.mcp.permission.permission.set.places.precision.requires.places = { $command_solstone_journal_mcp_permission_set }: { $flag } ต้องใช้ { $category_flag }

journal.cli.host.mcp.permission.permission.show = { $command_solstone_journal_mcp_permission_show }: { $error }

journal.cli.host.mcp.permission.places.precision = รายละเอียดสถานที่: { $precision }

journal.cli.host.mcp.permission.read.no.read.permission.configured = อ่าน:{ $space_7 }ยังไม่ได้กำหนดสิทธิ์อ่าน

journal.cli.host.mcp.permission.scope.facets = ขอบเขตการอ่าน: facet ({ $facets })

journal.cli.host.mcp.permission.scope.whole = ขอบเขตการอ่าน: { $literal_whole_journal }

journal.cli.host.mcp.permission.set.help.places.precision = { $spaces_2 }{ $option }{ $spaces_2 }รายละเอียดตำแหน่งเมื่อระบุ { $flag }: { $values } (ค่าเริ่มต้น: { $default }){ $line_break }

journal.cli.host.mcp.permission.set.help.v3 = usage: { $syntax }{ $line_break }{ $spaces_43 }{ $syntax_4 }{ $line_break }{ $spaces_43 }{ $syntax_5 }{ $line_break }{ $line_break }กำหนดสิทธิ์ของการเชื่อมต่อหนึ่งรายการ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }การเชื่อมต่อด้วยโทเค็น Bearer ตามป้ายกำกับ{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }การเชื่อมต่อ { $term } ตาม ID ไคลเอนต์{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }เมื่อใช้ { $flag } ให้ระบุสิทธิ์ที่ให้รายการใด หาก ID ไคลเอนต์นั้นมีหลายรายการ{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_2 }ประเภทข้อมูลที่การเชื่อมต่อนี้อ่านได้ (ระบุซ้ำสำหรับแต่ละประเภท){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_8 }สำหรับการอ่าน journal ให้ใช้เฉพาะ facet ที่ระบุชื่อ (ระบุซ้ำเพื่อเพิ่ม ค่าเริ่มต้น: ทั้ง journal){ $line_break }

journal.cli.host.mcp.permission.set.mcp.read.permission.for.connection.generation = กำหนดสิทธิ์อ่าน { $literal_mcp } ให้การเชื่อมต่อ { $connection } แล้ว (รุ่น { $generation })

journal.cli.host.mcp.permission.show.help = usage: { $syntax }{ $line_break }{ $line_break }แสดงสิทธิ์ของทุกการเชื่อมต่อหรือรายการเดียว{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }การเชื่อมต่อด้วยโทเค็น Bearer ตามป้ายกำกับ{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }การเชื่อมต่อ { $term } ตาม ID ไคลเอนต์{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }เมื่อใช้ { $flag } ให้ระบุสิทธิ์ที่ให้รายการใด หาก ID ไคลเอนต์นั้นมีหลายรายการ{ $line_break }

journal.cli.host.mcp.probe.help = usage: { $syntax }{ $line_break }{ $spaces_34 }{ $flag } { $argument } { $flag_6 } { $term }{ $line_break }{ $line_break }เรียกอ่านผ่าน { $term_8 } หนึ่งครั้งในนามการเชื่อมต่อ โดยไม่เปิดพอร์ต{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_8 }การเชื่อมต่อด้วยโทเค็น Bearer ตามป้ายกำกับ{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_4 }การเชื่อมต่อ { $term_16 } ตาม ID ไคลเอนต์{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_2 }เมื่อใช้ { $flag_18 } ให้ระบุสิทธิ์ที่ให้รายการใด หาก ID ไคลเอนต์นั้นมีหลายรายการ{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_10 }เครื่องมือที่จะเรียก{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_5 }อาร์กิวเมนต์ของเครื่องมือในรูปออบเจ็กต์ { $term }{ $line_break }

journal.cli.host.mcp.service.help = usage: { $syntax }{ $line_break }{ $line_break }เปิดเอนด์พอยต์ { $term }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.mcp.service.mcp.service.failed = mcp service ทำงานไม่สำเร็จ: { $class }

journal.cli.host.mcp.service.service.is.not.compiled.into.this.build = บิลด์นี้ไม่มี { $command_solstone_journal_mcp_service }

journal.cli.host.mcp.status.capability.compiled.in.true = มีความสามารถนี้ในบิลด์: true

journal.cli.host.mcp.status.capability.disabled = ความสามารถ: ปิดใช้งาน

journal.cli.host.mcp.status.capability.enabled = ความสามารถ: เปิดใช้งาน

journal.cli.host.mcp.status.capability.error = ความสามารถ: ข้อผิดพลาด

journal.cli.host.mcp.status.help = usage: { $syntax }{ $line_break }{ $line_break }แสดงสถานะเอนด์พอยต์ { $term }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.mcp.status.lan.disabled = ช่องทางผ่าน lan: ปิดที่พอร์ต { $port }

journal.cli.host.mcp.status.lan.enabled = ช่องทางผ่าน lan: เปิดใช้งานที่พอร์ต { $port }

journal.cli.host.mcp.status.local.disabled = ช่องทางภายในเครื่อง: ไม่ได้เปิดใช้งานที่ { $resource }

journal.cli.host.mcp.status.local.enabled = ช่องทางภายในเครื่อง: เปิดใช้งานที่ { $resource }

journal.cli.host.mcp.status.mcp.capability.config.status.only.this.does.not.report.service = แสดงเฉพาะสถานะความสามารถและการกำหนดค่า { $literal_mcp } จึงระบุไม่ได้ว่าบริการกำลังทำงานอยู่หรือไม่

journal.cli.host.mcp.status.status.could.not.read.bearer.token.ledger = { $command_solstone_journal_mcp_status }: อ่านทะเบียนโทเค็น Bearer ไม่ได้: { $error }

journal.cli.host.mcp.status.status.could.not.read.mcp.capability.configuration = { $command_solstone_journal_mcp_status }: อ่านการกำหนดค่าความสามารถ { $literal_mcp } ไม่ได้: { $error }

journal.cli.host.mcp.status.status.is.not.compiled.into.this.build = บิลด์นี้ไม่มี { $command_solstone_journal_mcp_status }

journal.cli.host.mcp.status.status.mcp.capability.configuration.is.invalid = { $command_solstone_journal_mcp_status }: การกำหนดค่าความสามารถ { $literal_mcp } ไม่ถูกต้อง: { $error }

journal.cli.host.mcp.status.token.count = จำนวนโทเค็น: { $count }

journal.cli.host.mcp.status.token.unavailable = จำนวนโทเค็น: ไม่มีข้อมูล

journal.cli.host.mcp.token.create.help = usage: { $syntax }{ $line_break }{ $line_break }สร้างโทเค็น Bearer สำหรับการเชื่อมต่อ ระบบจะแสดงโทเค็นเพียงครั้งเดียว{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }ชื่อการเชื่อมต่อที่จะใช้โทเค็น{ $line_break }

journal.cli.host.mcp.token.created.bearer.token.for.label = สร้างโทเค็น Bearer สำหรับป้ายกำกับ { $label } แล้ว

journal.cli.host.mcp.token.grant.before.the.agent.connects.an.agent.that.connected.first = ให้สิทธิ์ก่อนที่เอเจนต์จะเชื่อมต่อ เอเจนต์ที่เชื่อมต่อไปแล้วจะยังเห็นรายการเครื่องมือเดิมจนกว่าจะเชื่อมต่อใหม่

journal.cli.host.mcp.token.help = usage: { $syntax }{ $line_break }{ $line_break }จัดการโทเค็น Bearer ของ { $term }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $line_break }คำสั่งย่อย:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_6 }สร้างโทเค็น Bearer สำหรับการเชื่อมต่อ{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_8 }แสดงรายการโทเค็น{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_6 }เพิกถอนโทเค็น{ $line_break }

journal.cli.host.mcp.token.list.help = usage: { $syntax }{ $line_break }{ $line_break }แสดงป้ายกำกับและเวลาที่สร้างของแต่ละโทเค็น{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.mcp.token.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }เพิกถอนโทเค็น Bearer ตามป้ายกำกับ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }ป้ายกำกับของโทเค็นที่จะเพิกถอน{ $line_break }

journal.cli.host.mcp.token.revoked.bearer.token.for.label = เพิกถอนโทเค็น Bearer สำหรับป้ายกำกับ { $label } แล้ว

journal.cli.host.mcp.token.save.this.token.now.it.will.not.be.shown.again = บันทึกโทเค็นนี้ทันที ระบบจะแสดงครั้งนี้ครั้งเดียวและกู้คืนไม่ได้:

journal.cli.host.mcp.token.token.management.is.not.compiled.into.this.build = บิลด์นี้ไม่มีส่วนจัดการ { $command_solstone_journal_mcp_token }

journal.cli.host.mcp.token.until.you.grant.it.read.access.an.agent.using.this = จนกว่าคุณจะกำหนดสิทธิ์ให้ เอเจนต์ที่ใช้โทเค็นนี้จะเห็นเฉพาะ { $literal_save_memory } และ { $literal_recall_memory } หากต้องการใช้พรีเซ็ต everyday สำหรับการอ่าน journal รวมถึงการอ่านและแนะนำไทล์เมื่อพร้อมใช้งาน (เพิ่ม { $literal_facet } NAME เพื่อจำกัดการอ่าน journal เฉพาะ facet นั้น; ไทล์ยังคงครอบคลุมทั้ง journal):

journal.cli.host.mcp.usage = usage: { $syntax }{ $line_break }

journal.cli.host.mcp.usage.v2 = usage: { $syntax }{ $line_break }

journal.cli.host.navigate.error.is.no.longer.supported.put.facet.selection.in.the.destination.url.for = { $command }: ข้อผิดพลาด: ไม่รองรับ { $option } แล้ว ระบุ facet ใน { $term } ปลายทาง ตัวอย่างเช่น { $path }

journal.cli.host.navigate.help = usage: { $syntax }{ $line_break }{ $line_break }เปิดพาธในเบราว์เซอร์{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_18 }พาธ { $term } ที่จะเปิด{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.navigate.print.navigation.navigate.path = เปิดพาธ: { $path }

journal.cli.host.navigate.run.navigate.callosum.socket.unavailable.path = solstone journal navigate: ข้อผิดพลาด: ซ็อกเก็ต { $literal_1 } ใช้งานไม่ได้: { $path }

journal.cli.host.navigate.run.navigate.failed.encode.callosum.request = solstone journal navigate: ข้อผิดพลาด: เข้ารหัสคำขอ { $literal_1 } ไม่สำเร็จ: { $error }

journal.cli.host.navigate.usage = usage: { $syntax }{ $line_break }

journal.cli.host.open.help = usage: { $syntax }{ $line_break }{ $line_break }เปิด journal ของคุณในเบราว์เซอร์ด้วยลิงก์ที่ใช้ได้ครั้งเดียว{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_10 }หน้าที่จะเปิด (ค่าเริ่มต้น: /){ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_3 }แสดงลิงก์ที่ใช้ได้ครั้งเดียวแทนการเปิดเบราว์เซอร์{ $line_break }

journal.cli.host.open.mint.could.not.make.link = journal ของคุณสร้างลิงก์ไม่ได้: { $error }

journal.cli.host.open.mint.could.not.make.link.try = journal ของคุณสร้างลิงก์ไม่ได้ ลองอีกครั้ง

journal.cli.host.open.mint.response.from.could.not.be = อ่านการตอบกลับจาก journal ของคุณไม่ได้ ลองอีกครั้ง

journal.cli.host.open.run.browser.could.not.be.opened = เปิดเบราว์เซอร์ที่นี่ไม่ได้ รันคำสั่งนี้อีกครั้งพร้อม { $literal_1 } แล้วเปิดลิงก์ที่แสดงภายใน 1 นาที

journal.cli.host.open.run.open.it.from.another.computer = หากต้องการเปิดจากคอมพิวเตอร์อีกเครื่อง ให้ส่งต่อพอร์ตของ journal ผ่าน { $literal_1 } ก่อน และเปิดเทอร์มินัลนั้นค้างไว้:

journal.cli.host.open.run.open.url.path = เปิด journal ของคุณ: { $url }{ $path }

journal.cli.host.open.socket.linux.down.isn.t.running.for.this = journal ของคุณไม่ได้ทำงานสำหรับบัญชีนี้บนคอมพิวเตอร์เครื่องนี้ จึงไม่มีอะไรให้เปิด เริ่มด้วย { $literal_1 }

journal.cli.host.open.socket.linux.old.running.older.than.this.command = journal ที่กำลังทำงานเป็นเวอร์ชันเก่ากว่าคำสั่งนี้ เริ่มใหม่ด้วย { $literal_1 } แล้วตามด้วย { $literal_2 } จากนั้นลองอีกครั้ง

journal.cli.host.open.socket.mac.down.isn.t.running.for.this = journal ของคุณไม่ได้ทำงานสำหรับบัญชีนี้บนคอมพิวเตอร์เครื่องนี้ จึงไม่มีอะไรให้เปิด เปิดแอป journal เพื่อเริ่มทำงาน

journal.cli.host.open.socket.mac.old.running.older.than.this.command = journal ที่กำลังทำงานเป็นเวอร์ชันเก่ากว่าคำสั่งนี้ ออกจากแอป journal แล้วเปิดใหม่ จากนั้นลองอีกครั้ง

journal.cli.host.open.socket.windows.down.isn.t.running.for.this = journal ของคุณไม่ได้ทำงานสำหรับบัญชีนี้บนคอมพิวเตอร์เครื่องนี้ จึงไม่มีอะไรให้เปิด เริ่มจากแอป journal แล้วลองอีกครั้ง

journal.cli.host.open.socket.windows.old.running.older.than.this.command = journal ที่กำลังทำงานเป็นเวอร์ชันเก่ากว่าคำสั่งนี้ เริ่มใหม่จากแอป journal แล้วลองอีกครั้ง

journal.cli.host.open.usage = usage: { $syntax }{ $line_break }

journal.cli.host.parser.convey.argument.journal.expected.one.argument = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ต้องระบุค่า 1 ค่า

journal.cli.host.parser.convey.argument.port.expected.one.argument = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ต้องระบุค่า 1 ค่า

journal.cli.host.parser.convey.argument.port.invalid.int.value = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ค่าจำนวนเต็มไม่ถูกต้อง

journal.cli.host.parser.convey.argument.port.invalid.int.value.value = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ค่าจำนวนเต็มไม่ถูกต้อง: "{ $value }"

journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535 = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ต้องอยู่ระหว่าง 1 ถึง 65535

journal.cli.host.parser.convey.the.following.arguments.are.required.port = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $flag }

journal.cli.host.parser.convey.unrecognized.arguments.arguments = { $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์: { $arguments }

journal.cli.host.parser.cortex.unrecognized.arguments.arguments = { $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์: { $arguments }

journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ค่าจำนวนเต็มไม่ถูกต้อง: "{ $value }"

journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535 = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ต้องอยู่ระหว่าง 1 ถึง 65535

journal.cli.host.parser.grab.argument.out.expected.one.argument = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ต้องระบุค่า 1 ค่า

journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode = { $command }: ข้อผิดพลาด: โทเค็นพาธต้องเป็น Unicode ที่ถูกต้อง

journal.cli.host.parser.grab.unrecognized.arguments.arguments = { $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์: { $arguments }

journal.cli.host.parser.mcp.activity.expected.argument.after.name = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์หลัง { $name }

journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000 = { $command }: ข้อผิดพลาด: { $flag } ต้องอยู่ระหว่าง 1 ถึง 1000

journal.cli.host.parser.mcp.activity.must.be.nonempty.name = { $command }: ข้อผิดพลาด: { $name } ต้องไม่ว่าง

journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other = { $command }: ข้อผิดพลาด: ไม่รู้จักตัวเลือก { $other }; ใช้ได้: { $flag }, { $flag_2 }, { $flag_3 }, { $flag_4 }, { $flag_5 }, { $flag_6 }, { $flag_7 }, { $flag_8 }, { $flag_9 }

journal.cli.host.parser.mcp.connect.unexpected.arg = { $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์สำหรับ { $subcommand }: { $value }

journal.cli.host.parser.mcp.invalid.mcp.command.value = { $command }: ข้อผิดพลาด: คำสั่ง { $term } ไม่ถูกต้อง: { $value }

journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: ข้อผิดพลาด: client-id ต้องเป็น { $term } ที่ถูกต้องและไม่ว่าง

journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ { $flag } { $argument } เพียง 1 ครั้ง

journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value = { $command }: ข้อผิดพลาด: คำสั่ง { $term } oauth ไม่ถูกต้อง: { $value }

journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument = { $command }: ข้อผิดพลาด: ใช้อาร์กิวเมนต์เสริมได้ในรูป { $syntax }

journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value = { $command }: ข้อผิดพลาด: คำสั่ง { $term } pairing ไม่ถูกต้อง: { $value }

journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname = { $command }: ข้อผิดพลาด: ไม่รู้จักช่องทางเชื่อมต่อ เลือกจาก { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }

journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value = { $command }: ข้อผิดพลาด: คำสั่ง { $term } permission ไม่ถูกต้อง: { $value }

journal.cli.host.parser.mcp.permission.set.at.least.one.category.is.required = { $command }: ข้อผิดพลาด: ต้องระบุ { $flag } อย่างน้อย 1 ครั้ง

journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty = { $command }: ข้อผิดพลาด: หมวดหมู่ต้องไม่ว่าง

journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty = { $command }: ข้อผิดพลาด: หมวดหมู่ต้องเป็น { $term } ที่ถูกต้องและไม่ว่าง

journal.cli.host.parser.mcp.permission.set.expected.argument.after.category = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์หลัง { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์หลัง { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์หลัง { $flag }

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty = { $command }: ข้อผิดพลาด: ชื่อ facet ต้องไม่ว่าง

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty = { $command }: ข้อผิดพลาด: ชื่อ facet ต้องเป็น { $term } ที่ถูกต้องและไม่ว่าง

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty = { $command }: ข้อผิดพลาด: ระดับรายละเอียดของสถานที่ต้องไม่ว่าง

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty = { $command }: ข้อผิดพลาด: ระดับรายละเอียดของสถานที่ต้องเป็น { $term } ที่ถูกต้องและไม่ว่าง

journal.cli.host.parser.mcp.permission.set.places.precision.repeated = { $command }: ข้อผิดพลาด: ระบุ { $flag } ได้เพียง 1 ครั้ง

journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.mcp.probe.arguments.is.required = { $command }: ข้อผิดพลาด: ต้องระบุ { $flag }

journal.cli.host.parser.mcp.probe.expected.argument.after.arguments = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์หลัง { $flag }

journal.cli.host.parser.mcp.probe.expected.argument.after.tool = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์หลัง { $flag }

journal.cli.host.parser.mcp.probe.tool.is.required = { $command }: ข้อผิดพลาด: ต้องระบุ { $flag }

journal.cli.host.parser.mcp.required.v2 = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $literal_0 }, { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token = { $command }: ข้อผิดพลาด: ใช้ { $flag } กับ { $flag_2 } พร้อมกันไม่ได้

journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty = { $command }: ข้อผิดพลาด: เวลาที่สร้างต้องไม่ว่าง

journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty = { $command }: ข้อผิดพลาด: เวลาที่สร้างต้องเป็น { $term } ที่ถูกต้องและไม่ว่าง

journal.cli.host.parser.mcp.target.expected.argument.after.created = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์หลัง { $flag }

journal.cli.host.parser.mcp.target.expected.argument.after.oauth = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์หลัง { $flag }

journal.cli.host.parser.mcp.target.expected.argument.after.token = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์หลัง { $flag }

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty = { $command }: ข้อผิดพลาด: client-id ของ oauth ต้องไม่ว่าง

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: ข้อผิดพลาด: client-id ของ oauth ต้องเป็น { $term } ที่ถูกต้องและไม่ว่าง

journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required = { $command }: ข้อผิดพลาด: ต้องระบุ { $flag } หรือ { $flag_2 } อย่างใดอย่างหนึ่ง

journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both = { $command }: ข้อผิดพลาด: ระบุ { $flag } หรือ { $flag_2 } เพียงอย่างเดียว

journal.cli.host.parser.mcp.target.token.label.must.be.nonempty = { $command }: ข้อผิดพลาด: ป้ายกำกับโทเค็นต้องไม่ว่าง

journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty = { $command }: ข้อผิดพลาด: ป้ายกำกับโทเค็นต้องเป็น { $term } ที่ถูกต้องและไม่ว่าง

journal.cli.host.parser.mcp.target.unexpected.argument.option = { $command }: ข้อผิดพลาด: พบอาร์กิวเมนต์ที่ไม่คาดไว้: { $option }

journal.cli.host.parser.mcp.the.following.arguments.are.required.service.local.door.status.token.pairing.oauth.permission.activity.probe = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value = { $command }: ข้อผิดพลาด: คำสั่ง { $term } token ไม่ถูกต้อง: { $value }

journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ { $flag } { $argument } เพียง 1 ครั้ง

journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty = { $command }: ข้อผิดพลาด: ป้ายกำกับต้องเป็น { $term } ที่ถูกต้องและไม่ว่าง

journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $flag } { $argument }

journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.schedule.unrecognized.arguments.arguments = { $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์: { $arguments }

journal.cli.host.parser.spl.invalid.choice.choose.from.service.value = { $command }: ข้อผิดพลาด: ตัวเลือกไม่ถูกต้อง: { $value } (เลือกจาก { $literal })

journal.cli.host.parser.spl.the.following.arguments.are.required.service = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $literal }

journal.cli.host.parser.spl.unrecognized.arguments.arguments = { $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์: { $arguments }

journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ระบุซ้ำไม่ได้

journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ต้องระบุค่า 1 ค่า

journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $flag }: ค่าจำนวนเต็มไม่ถูกต้อง

journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value = { $command }: ข้อผิดพลาด: วันที่ต้องเป็นตัวเลข 8 หลัก ({ $argument }) แต่ได้รับ { $value }

journal.cli.host.process.admission = การรับเข้าโปรเซส journal ไม่สำเร็จ: { $error }

journal.cli.host.read.error.error.solstone.observe.utils.error.reading = { $literal_error_solstone_observe_utils }:อ่าน { $path } ไม่ได้: { $error }

journal.cli.host.render.oauth.store.error.no.active.pairing.code = { $command_solstone_journal_mcp } { $command } { $operation }: ไม่มีรหัสจับคู่ที่ใช้งานอยู่

journal.cli.host.render.oauth.store.error.no.such.oauth.client = { $command_solstone_journal_mcp } { $command } { $operation }: ไม่มีไคลเอนต์ { $literal_oauth } ดังกล่าว

journal.cli.host.render.supervisor.host.outcome.supervisor.failed.to.boot = ตัวควบคุมเริ่มทำงานไม่สำเร็จ: { $reason }

journal.cli.host.render.supervisor.host.outcome.supervisor.lifecycle.shutdown.failed.cause.readiness.self.heartbeat.identity = การปิดตัวควบคุมไม่สำเร็จ: cause={ $cause }, readiness={ $readiness }, self_heartbeat={ $self_heartbeat }, identity={ $identity }

journal.cli.host.render.token.store.error.token = { $command_solstone_journal_mcp_token } { $operation }: { $error }

journal.cli.host.render.token.store.error.token.a.bearer.token.already.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: มีโทเค็น Bearer สำหรับป้ายกำกับ { $label } อยู่แล้ว

journal.cli.host.render.token.store.error.token.invalid.label = { $command_solstone_journal_mcp_token } { $operation }: ป้ายกำกับไม่ถูกต้อง: { $error }

journal.cli.host.render.token.store.error.token.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: ไม่มีโทเค็น Bearer สำหรับป้ายกำกับ { $label }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.oauth.store = { $command_solstone_journal_mcp }: สืบค้นที่เก็บ oauth ไม่สำเร็จ: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.token.store = { $command_solstone_journal_mcp }: สืบค้นที่เก็บโทเค็นไม่สำเร็จ: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.multiple.oauth.grants.matched.client.id.specify = { $command_solstone_journal_mcp }: มีสิทธิ์ที่ให้ผ่าน { $literal_oauth } หลายรายการตรงกับ { $literal_client_id } { $client_id }; ระบุ { $literal_created } { $timestamp_arg }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp }: ไม่มีโทเค็น Bearer สำหรับป้ายกำกับ { $label }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.oauth.grant.found.matching.client.id = { $command_solstone_journal_mcp }: ไม่พบสิทธิ์ที่ให้ผ่าน { $literal_oauth } ที่ตรงกับ { $literal_client_id } { $client_id }

journal.cli.host.schedule.help = usage: { $syntax }{ $line_break }{ $line_break }แสดงงานที่กำหนดเวลาไว้{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }เปิดบันทึกระบบสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.schedule.usage = usage: { $syntax }{ $line_break }

journal.cli.host.sense.help = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }{ $line_break }ตัวประมวลผลไฟล์ observe แบบรวม{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_13 }ประมวลผลไฟล์ของวันที่ระบุ (รูปแบบ { $argument }) แทนการรอไฟล์ใหม่{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_2 }จำนวนงานสร้างคำอธิบายหน้าจอพร้อมกันสูงสุดเมื่อใช้ { $flag } (ค่าเริ่มต้น: 1){ $line_break }{ $spaces_2 }{ $flag_14 } { $choices }{ $line_break }{ $spaces_24 }ลบผลลัพธ์หน้าจอหรือเสียงเดิมแล้วประมวลผลใหม่ (ต้องใช้ { $flag }){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_5 }กรองเฉพาะช่วงที่ระบุ (รูปแบบ { $argument_19 } ต้องใช้ { $flag }){ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_7 }กรองเฉพาะสตรีมข้อมูลที่ระบุ (ต้องใช้ { $flag }){ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_13 }แสดงสิ่งที่จะประมวลผล (หรือจะลบเมื่อใช้ { $flag_14 }) โดยไม่เปลี่ยนแปลงข้อมูล{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_9 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_11 }เปิดบันทึกระบบสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.sense.sense.batch.failed = sense ประมวลผลชุดงานไม่สำเร็จ: { $error }

journal.cli.host.sense.sense.parent.loss.admission.failed = การรับเข้าของ sense สำหรับการติดตามโปรเซสแม่หายไปไม่สำเร็จ: { $error }

journal.cli.host.sense.service.sense.service.failed = บริการ sense ทำงานไม่สำเร็จ: { $class }

journal.cli.host.sense.usage = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }

journal.cli.host.service.argument.port = ข้อผิดพลาด: พบอาร์กิวเมนต์ "{ $text }" ที่ไม่คาดไว้ ระบุพอร์ตในรูป { $flag } { $port }

journal.cli.host.service.argument.range = ข้อผิดพลาด: พบอาร์กิวเมนต์ "{ $text }" ที่ไม่คาดไว้ ระบุพอร์ตระหว่าง 1 ถึง 65535 ในรูป { $flag } { $argument }

journal.cli.host.service.argument.unexpected = ข้อผิดพลาด: พบอาร์กิวเมนต์ "{ $text }" ที่ไม่คาดไว้ ระบุพอร์ตในรูป { $flag } { $argument }

journal.cli.host.service.conflicting.absent.systemd.state = สถานะไม่พบรายการใน { $systemd } ขัดแย้งกัน

journal.cli.host.service.could.not.clear.the.service.s.ready.state = ล้างสถานะพร้อมใช้งานของบริการไม่ได้: { $error }

journal.cli.host.service.could.not.find.the.solstone.installation.from = ไม่พบการติดตั้ง { $solstone } จาก { $path }

journal.cli.host.service.could.not.resolve.journal = ระบุตำแหน่ง journal ไม่ได้

journal.cli.host.service.could.not.resolve.the.solstone.executable = ระบุไฟล์ปฏิบัติการ { $solstone } ไม่ได้: { $error }

journal.cli.host.service.could.not.verify.the.saved.installation = ตรวจยืนยันการติดตั้งที่บันทึกไว้ไม่ได้: { $error }

journal.cli.host.service.could.not.verify.the.solstone.installation = ตรวจยืนยันการติดตั้ง { $solstone } ไม่ได้: { $error }

journal.cli.host.service.could.not.verify.the.solstone.setup.storage = ตรวจยืนยันพื้นที่จัดเก็บสำหรับการตั้งค่า { $solstone } ไม่ได้: { $error }

journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal = ยืนยันไม่ได้ว่าบริการใช้ journal นี้ รัน "{ $setup }" เพื่ออัปเดตตำแหน่งที่บันทึกไว้

journal.cli.host.service.create.service.directory = สร้างไดเรกทอรีบริการ: { $source }

journal.cli.host.service.create.service.health.directory = สร้างไดเรกทอรีสถานะระบบของบริการ: { $source }

journal.cli.host.service.duplicate.systemd.property = พร็อพเพอร์ตี { $systemd } ซ้ำกัน: { $key }

journal.cli.host.service.entry.is.not.a.regular.file = รายการนี้ไม่ใช่ไฟล์ปกติ

journal.cli.host.service.error.details = ข้อผิดพลาด: { $detail }

journal.cli.host.service.executable.parent = ไฟล์ปฏิบัติการของบริการไม่มีไดเรกทอรีแม่

journal.cli.host.service.file.absent = { $operation ->
    [change-journal-folder] การเปลี่ยนโฟลเดอร์ journal ของบริการปฏิเสธ { $path }: ไม่พบไฟล์
    [install] การติดตั้งบริการปฏิเสธ { $path }: ไม่พบไฟล์
    [operate] การดำเนินการกับบริการปฏิเสธ { $path }: ไม่พบไฟล์
    [restart] การเริ่มบริการใหม่ปฏิเสธ { $path }: ไม่พบไฟล์
    [route-repair] การซ่อมเส้นทางบริการปฏิเสธ { $path }: ไม่พบไฟล์
    [status] การตรวจสถานะบริการปฏิเสธ { $path }: ไม่พบไฟล์
    [stop] การหยุดบริการปฏิเสธ { $path }: ไม่พบไฟล์
   *[uninstall] การถอนการติดตั้งบริการปฏิเสธ { $path }: ไม่พบไฟล์
}

journal.cli.host.service.file.foreign = { $operation ->
    [change-journal-folder] การเปลี่ยนโฟลเดอร์ journal ของบริการปฏิเสธ { $path }: ไม่รู้จักว่าเป็นไฟล์บริการที่ journal สร้าง
    [install] การติดตั้งบริการปฏิเสธ { $path }: ไม่รู้จักว่าเป็นไฟล์บริการที่ journal สร้าง
    [operate] การดำเนินการกับบริการปฏิเสธ { $path }: ไม่รู้จักว่าเป็นไฟล์บริการที่ journal สร้าง
    [restart] การเริ่มบริการใหม่ปฏิเสธ { $path }: ไม่รู้จักว่าเป็นไฟล์บริการที่ journal สร้าง
    [route-repair] การซ่อมเส้นทางบริการปฏิเสธ { $path }: ไม่รู้จักว่าเป็นไฟล์บริการที่ journal สร้าง
    [status] การตรวจสถานะบริการปฏิเสธ { $path }: ไม่รู้จักว่าเป็นไฟล์บริการที่ journal สร้าง
    [stop] การหยุดบริการปฏิเสธ { $path }: ไม่รู้จักว่าเป็นไฟล์บริการที่ journal สร้าง
   *[uninstall] การถอนการติดตั้งบริการปฏิเสธ { $path }: ไม่รู้จักว่าเป็นไฟล์บริการที่ journal สร้าง
}

journal.cli.host.service.file.managed = { $operation ->
    [change-journal-folder] การเปลี่ยนโฟลเดอร์ journal ของบริการปฏิเสธ { $path }: เป็นไฟล์ที่มีการจัดการ
    [install] การติดตั้งบริการปฏิเสธ { $path }: เป็นไฟล์ที่มีการจัดการ
    [operate] การดำเนินการกับบริการปฏิเสธ { $path }: เป็นไฟล์ที่มีการจัดการ
    [restart] การเริ่มบริการใหม่ปฏิเสธ { $path }: เป็นไฟล์ที่มีการจัดการ
    [route-repair] การซ่อมเส้นทางบริการปฏิเสธ { $path }: เป็นไฟล์ที่มีการจัดการ
    [status] การตรวจสถานะบริการปฏิเสธ { $path }: เป็นไฟล์ที่มีการจัดการ
    [stop] การหยุดบริการปฏิเสธ { $path }: เป็นไฟล์ที่มีการจัดการ
   *[uninstall] การถอนการติดตั้งบริการปฏิเสธ { $path }: เป็นไฟล์ที่มีการจัดการ
}

journal.cli.host.service.file.unknown = { $operation ->
    [change-journal-folder] การเปลี่ยนโฟลเดอร์ journal ของบริการปฏิเสธ { $path }: ตรวจยืนยันไฟล์บริการไม่ได้: { $cause }
    [install] การติดตั้งบริการปฏิเสธ { $path }: ตรวจยืนยันไฟล์บริการไม่ได้: { $cause }
    [operate] การดำเนินการกับบริการปฏิเสธ { $path }: ตรวจยืนยันไฟล์บริการไม่ได้: { $cause }
    [restart] การเริ่มบริการใหม่ปฏิเสธ { $path }: ตรวจยืนยันไฟล์บริการไม่ได้: { $cause }
    [route-repair] การซ่อมเส้นทางบริการปฏิเสธ { $path }: ตรวจยืนยันไฟล์บริการไม่ได้: { $cause }
    [status] การตรวจสถานะบริการปฏิเสธ { $path }: ตรวจยืนยันไฟล์บริการไม่ได้: { $cause }
    [stop] การหยุดบริการปฏิเสธ { $path }: ตรวจยืนยันไฟล์บริการไม่ได้: { $cause }
   *[uninstall] การถอนการติดตั้งบริการปฏิเสธ { $path }: ตรวจยืนยันไฟล์บริการไม่ได้: { $cause }
}

journal.cli.host.service.incomplete.systemd.property.set = ชุดพร็อพเพอร์ตี { $systemd } ไม่ครบ

journal.cli.host.service.inspect.launchd.directory = ตรวจสอบไดเรกทอรี { $launchd }: { $error }

journal.cli.host.service.inspect.service.directory = ตรวจสอบไดเรกทอรีบริการ: { $error }

journal.cli.host.service.inspect.service.health.directory = ตรวจสอบไดเรกทอรีสถานะระบบของบริการ: { $error }

journal.cli.host.service.inspect.service.journal.root = ตรวจสอบราก journal ของบริการ: { $error }

journal.cli.host.service.inspect.stale.launchd.unit = ตรวจสอบยูนิต { $launchd } ที่ล้าสมัย: { $error }

journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder = การติดตั้งเปลี่ยนไประหว่างรอโฟลเดอร์ journal ใหม่

journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is = { $launchd } รับคำขอยกเลิกการโหลดแล้ว แต่บริการยังอยู่

journal.cli.host.service.launchd.directory.is.not.a.real.directory = ไดเรกทอรี { $launchd } ไม่ใช่ไดเรกทอรีจริง

journal.cli.host.service.launchd.observation.was.not.utf = ข้อมูลที่ตรวจพบจาก { $launchd } ไม่ใช่ UTF-8

journal.cli.host.service.launchd.omitted.or.malformed.arguments = { $launchd } ไม่ได้ระบุอาร์กิวเมนต์หรือระบุด้วยรูปแบบที่ผิด

journal.cli.host.service.launchd.omitted.the.runtime.state = { $launchd } ไม่ได้ระบุสถานะขณะทำงาน

journal.cli.host.service.malformed.systemd.property = พร็อพเพอร์ตี { $systemd } มีรูปแบบผิด

journal.cli.host.service.manager.disable.service = ปิดใช้งานบริการไม่สำเร็จ: { $result }

journal.cli.host.service.manager.disable.stale.service = ปิดใช้งานบริการที่ล้าสมัยไม่สำเร็จ: { $result }

journal.cli.host.service.manager.enable.service = เปิดใช้งานบริการไม่สำเร็จ: { $result }

journal.cli.host.service.manager.load.installed.service = โหลดบริการที่ติดตั้งแล้วไม่สำเร็จ: { $result }

journal.cli.host.service.manager.load.service = โหลดบริการไม่สำเร็จ: { $result }

journal.cli.host.service.manager.load.service.after.changing.journal.folder = โหลดบริการหลังเปลี่ยนโฟลเดอร์ journal ไม่สำเร็จ: { $result }

journal.cli.host.service.manager.reload.service.after.changing.journal.folder = โหลดบริการใหม่หลังเปลี่ยนโฟลเดอร์ journal ไม่สำเร็จ: { $result }

journal.cli.host.service.manager.reload.systemd = โหลด systemd ใหม่ไม่สำเร็จ: { $result }

journal.cli.host.service.manager.reload.systemd.for.route.repair = โหลด systemd ใหม่เพื่อซ่อมเส้นทางบริการไม่สำเร็จ: { $result }

journal.cli.host.service.manager.request.launchd.unload = ขอให้ launchd ยกเลิกการโหลดไม่สำเร็จ: { $result }

journal.cli.host.service.manager.restart.service = เริ่มบริการใหม่ไม่สำเร็จ: { $result }

journal.cli.host.service.manager.restart.service.for.route.repair = เริ่มบริการใหม่เพื่อซ่อมเส้นทางไม่สำเร็จ: { $result }

journal.cli.host.service.manager.start.after.changing.journal.folder = เริ่มทำงานหลังเปลี่ยนโฟลเดอร์ journal ไม่สำเร็จ: { $result }

journal.cli.host.service.manager.start.service = เริ่มบริการไม่สำเร็จ: { $result }

journal.cli.host.service.manager.stop.service = หยุดบริการไม่สำเร็จ: { $result }

journal.cli.host.service.manager.stop.service.before.changing.journal.folder = หยุดบริการก่อนเปลี่ยนโฟลเดอร์ journal ไม่สำเร็จ: { $result }

journal.cli.host.service.manager.stop.service.before.restart = หยุดบริการก่อนเริ่มใหม่ไม่สำเร็จ: { $result }

journal.cli.host.service.manager.stop.stale.service = หยุดบริการที่ล้าสมัยไม่สำเร็จ: { $result }

journal.cli.host.service.manager.unload.stale.launchd.service = ยกเลิกการโหลดบริการ launchd ที่ล้าสมัยไม่สำเร็จ: { $result }

journal.cli.host.service.manager.unload.stale.service = ยกเลิกการโหลดบริการที่ล้าสมัยไม่สำเร็จ: { $result }

journal.cli.host.service.metadata = ข้อมูลกำกับ: { $error }

journal.cli.host.service.open.your.journal = เปิด journal ของคุณ: { $url }

journal.cli.host.service.open.your.journal.solstone.journal.open = เปิด journal ของคุณ: { $open }

journal.cli.host.service.parse.stale.launchd.unit = แยกวิเคราะห์ยูนิต { $launchd } ที่ล้าสมัย: { $error }

journal.cli.host.service.port.invalid = ข้อผิดพลาด: พอร์ต "{ $value }" ไม่ถูกต้อง

journal.cli.host.service.preserved.service.unit = เก็บยูนิตบริการ { $path } ไว้แล้ว

journal.cli.host.service.read = อ่าน: { $error }

journal.cli.host.service.ready.timeout = บริการไม่เข้าสู่สถานะพร้อมภายใน 120 วินาที

journal.cli.host.service.recheck.stale.launchd.unit = ตรวจสอบยูนิต { $launchd } ที่ล้าสมัยอีกครั้ง: { $error }

journal.cli.host.service.registration.a.different.unit.answers.to.this.name = { $operation ->
    [change-journal-folder] ปฏิเสธการเปลี่ยนโฟลเดอร์ journal: มียูนิตอื่นใช้ชื่อนี้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [clean-stale-launchd-service] ปฏิเสธการล้างบริการ launchd ที่ล้าสมัย: มียูนิตอื่นใช้ชื่อนี้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ล้างบริการ launchd ที่ล้าสมัยให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [install] ปฏิเสธการติดตั้งบริการ: มียูนิตอื่นใช้ชื่อนี้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [operate] ปฏิเสธการดำเนินการกับบริการ: มียูนิตอื่นใช้ชื่อนี้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ดำเนินการกับบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [start-after-changing-journal-folder] ปฏิเสธการเริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal: มียูนิตอื่นใช้ชื่อนี้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [status] ปฏิเสธการตรวจสถานะบริการ: มียูนิตอื่นใช้ชื่อนี้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจสถานะบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [stop] ปฏิเสธการหยุดบริการ: มียูนิตอื่นใช้ชื่อนี้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้หยุดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [uninstall] ปฏิเสธการถอนการติดตั้งบริการ: มียูนิตอื่นใช้ชื่อนี้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ถอนการติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [up] ปฏิเสธการเปิดบริการ: มียูนิตอื่นใช้ชื่อนี้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปิดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [verify-service-stop] ปฏิเสธการตรวจยืนยันว่าบริการหยุดแล้ว: มียูนิตอื่นใช้ชื่อนี้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันว่าบริการหยุดแล้วให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
   *[verify-unload] ปฏิเสธการตรวจยืนยันการยกเลิกการโหลด: มียูนิตอื่นใช้ชื่อนี้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันการยกเลิกการโหลดให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
}

journal.cli.host.service.registration.the.launch.agent.is.not.the.one.journal.manages = { $operation ->
    [change-journal-folder] ปฏิเสธการเปลี่ยนโฟลเดอร์ journal: เอเจนต์เริ่มงานนี้ไม่ใช่ตัวที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [clean-stale-launchd-service] ปฏิเสธการล้างบริการ launchd ที่ล้าสมัย: เอเจนต์เริ่มงานนี้ไม่ใช่ตัวที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ล้างบริการ launchd ที่ล้าสมัยให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [install] ปฏิเสธการติดตั้งบริการ: เอเจนต์เริ่มงานนี้ไม่ใช่ตัวที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [operate] ปฏิเสธการดำเนินการกับบริการ: เอเจนต์เริ่มงานนี้ไม่ใช่ตัวที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ดำเนินการกับบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [start-after-changing-journal-folder] ปฏิเสธการเริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal: เอเจนต์เริ่มงานนี้ไม่ใช่ตัวที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [status] ปฏิเสธการตรวจสถานะบริการ: เอเจนต์เริ่มงานนี้ไม่ใช่ตัวที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจสถานะบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [stop] ปฏิเสธการหยุดบริการ: เอเจนต์เริ่มงานนี้ไม่ใช่ตัวที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้หยุดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [uninstall] ปฏิเสธการถอนการติดตั้งบริการ: เอเจนต์เริ่มงานนี้ไม่ใช่ตัวที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ถอนการติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [up] ปฏิเสธการเปิดบริการ: เอเจนต์เริ่มงานนี้ไม่ใช่ตัวที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปิดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [verify-service-stop] ปฏิเสธการตรวจยืนยันว่าบริการหยุดแล้ว: เอเจนต์เริ่มงานนี้ไม่ใช่ตัวที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันว่าบริการหยุดแล้วให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
   *[verify-unload] ปฏิเสธการตรวจยืนยันการยกเลิกการโหลด: เอเจนต์เริ่มงานนี้ไม่ใช่ตัวที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันการยกเลิกการโหลดให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
}

journal.cli.host.service.registration.the.launch.agent.s.program.is.not.a.journal = { $operation ->
    [change-journal-folder] ปฏิเสธการเปลี่ยนโฟลเดอร์ journal: โปรแกรมของเอเจนต์เริ่มงานนี้ไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [clean-stale-launchd-service] ปฏิเสธการล้างบริการ launchd ที่ล้าสมัย: โปรแกรมของเอเจนต์เริ่มงานนี้ไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ล้างบริการ launchd ที่ล้าสมัยให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [install] ปฏิเสธการติดตั้งบริการ: โปรแกรมของเอเจนต์เริ่มงานนี้ไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [operate] ปฏิเสธการดำเนินการกับบริการ: โปรแกรมของเอเจนต์เริ่มงานนี้ไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ดำเนินการกับบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [start-after-changing-journal-folder] ปฏิเสธการเริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal: โปรแกรมของเอเจนต์เริ่มงานนี้ไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [status] ปฏิเสธการตรวจสถานะบริการ: โปรแกรมของเอเจนต์เริ่มงานนี้ไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจสถานะบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [stop] ปฏิเสธการหยุดบริการ: โปรแกรมของเอเจนต์เริ่มงานนี้ไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้หยุดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [uninstall] ปฏิเสธการถอนการติดตั้งบริการ: โปรแกรมของเอเจนต์เริ่มงานนี้ไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ถอนการติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [up] ปฏิเสธการเปิดบริการ: โปรแกรมของเอเจนต์เริ่มงานนี้ไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปิดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [verify-service-stop] ปฏิเสธการตรวจยืนยันว่าบริการหยุดแล้ว: โปรแกรมของเอเจนต์เริ่มงานนี้ไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันว่าบริการหยุดแล้วให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
   *[verify-unload] ปฏิเสธการตรวจยืนยันการยกเลิกการโหลด: โปรแกรมของเอเจนต์เริ่มงานนี้ไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันการยกเลิกการโหลดให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
}

journal.cli.host.service.registration.the.unit.carries.a.drop.in.journal.did.not = { $operation ->
    [change-journal-folder] ปฏิเสธการเปลี่ยนโฟลเดอร์ journal: ยูนิตมีไฟล์ drop-in ที่ journal ไม่ได้เขียน journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [clean-stale-launchd-service] ปฏิเสธการล้างบริการ launchd ที่ล้าสมัย: ยูนิตมีไฟล์ drop-in ที่ journal ไม่ได้เขียน journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ล้างบริการ launchd ที่ล้าสมัยให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [install] ปฏิเสธการติดตั้งบริการ: ยูนิตมีไฟล์ drop-in ที่ journal ไม่ได้เขียน journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [operate] ปฏิเสธการดำเนินการกับบริการ: ยูนิตมีไฟล์ drop-in ที่ journal ไม่ได้เขียน journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ดำเนินการกับบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [start-after-changing-journal-folder] ปฏิเสธการเริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal: ยูนิตมีไฟล์ drop-in ที่ journal ไม่ได้เขียน journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [status] ปฏิเสธการตรวจสถานะบริการ: ยูนิตมีไฟล์ drop-in ที่ journal ไม่ได้เขียน journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจสถานะบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [stop] ปฏิเสธการหยุดบริการ: ยูนิตมีไฟล์ drop-in ที่ journal ไม่ได้เขียน journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้หยุดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [uninstall] ปฏิเสธการถอนการติดตั้งบริการ: ยูนิตมีไฟล์ drop-in ที่ journal ไม่ได้เขียน journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ถอนการติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [up] ปฏิเสธการเปิดบริการ: ยูนิตมีไฟล์ drop-in ที่ journal ไม่ได้เขียน journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปิดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [verify-service-stop] ปฏิเสธการตรวจยืนยันว่าบริการหยุดแล้ว: ยูนิตมีไฟล์ drop-in ที่ journal ไม่ได้เขียน journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันว่าบริการหยุดแล้วให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
   *[verify-unload] ปฏิเสธการตรวจยืนยันการยกเลิกการโหลด: ยูนิตมีไฟล์ drop-in ที่ journal ไม่ได้เขียน journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันการยกเลิกการโหลดให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
}

journal.cli.host.service.registration.the.unit.file.is.not.the.one.journal.manages = { $operation ->
    [change-journal-folder] ปฏิเสธการเปลี่ยนโฟลเดอร์ journal: ไฟล์ยูนิตนี้ไม่ใช่ไฟล์ที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [clean-stale-launchd-service] ปฏิเสธการล้างบริการ launchd ที่ล้าสมัย: ไฟล์ยูนิตนี้ไม่ใช่ไฟล์ที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ล้างบริการ launchd ที่ล้าสมัยให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [install] ปฏิเสธการติดตั้งบริการ: ไฟล์ยูนิตนี้ไม่ใช่ไฟล์ที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [operate] ปฏิเสธการดำเนินการกับบริการ: ไฟล์ยูนิตนี้ไม่ใช่ไฟล์ที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ดำเนินการกับบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [start-after-changing-journal-folder] ปฏิเสธการเริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal: ไฟล์ยูนิตนี้ไม่ใช่ไฟล์ที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [status] ปฏิเสธการตรวจสถานะบริการ: ไฟล์ยูนิตนี้ไม่ใช่ไฟล์ที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจสถานะบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [stop] ปฏิเสธการหยุดบริการ: ไฟล์ยูนิตนี้ไม่ใช่ไฟล์ที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้หยุดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [uninstall] ปฏิเสธการถอนการติดตั้งบริการ: ไฟล์ยูนิตนี้ไม่ใช่ไฟล์ที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ถอนการติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [up] ปฏิเสธการเปิดบริการ: ไฟล์ยูนิตนี้ไม่ใช่ไฟล์ที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปิดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [verify-service-stop] ปฏิเสธการตรวจยืนยันว่าบริการหยุดแล้ว: ไฟล์ยูนิตนี้ไม่ใช่ไฟล์ที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันว่าบริการหยุดแล้วให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
   *[verify-unload] ปฏิเสธการตรวจยืนยันการยกเลิกการโหลด: ไฟล์ยูนิตนี้ไม่ใช่ไฟล์ที่ journal จัดการ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันการยกเลิกการโหลดให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
}

journal.cli.host.service.registration.the.unit.is.in.an.unexpected.state = { $operation ->
    [change-journal-folder] ปฏิเสธการเปลี่ยนโฟลเดอร์ journal: ยูนิตอยู่ในสถานะที่ไม่คาดไว้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [clean-stale-launchd-service] ปฏิเสธการล้างบริการ launchd ที่ล้าสมัย: ยูนิตอยู่ในสถานะที่ไม่คาดไว้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ล้างบริการ launchd ที่ล้าสมัยให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [install] ปฏิเสธการติดตั้งบริการ: ยูนิตอยู่ในสถานะที่ไม่คาดไว้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [operate] ปฏิเสธการดำเนินการกับบริการ: ยูนิตอยู่ในสถานะที่ไม่คาดไว้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ดำเนินการกับบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [start-after-changing-journal-folder] ปฏิเสธการเริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal: ยูนิตอยู่ในสถานะที่ไม่คาดไว้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [status] ปฏิเสธการตรวจสถานะบริการ: ยูนิตอยู่ในสถานะที่ไม่คาดไว้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจสถานะบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [stop] ปฏิเสธการหยุดบริการ: ยูนิตอยู่ในสถานะที่ไม่คาดไว้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้หยุดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [uninstall] ปฏิเสธการถอนการติดตั้งบริการ: ยูนิตอยู่ในสถานะที่ไม่คาดไว้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ถอนการติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [up] ปฏิเสธการเปิดบริการ: ยูนิตอยู่ในสถานะที่ไม่คาดไว้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปิดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [verify-service-stop] ปฏิเสธการตรวจยืนยันว่าบริการหยุดแล้ว: ยูนิตอยู่ในสถานะที่ไม่คาดไว้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันว่าบริการหยุดแล้วให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
   *[verify-unload] ปฏิเสธการตรวจยืนยันการยกเลิกการโหลด: ยูนิตอยู่ในสถานะที่ไม่คาดไว้ journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันการยกเลิกการโหลดให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
}

journal.cli.host.service.registration.the.unit.s.execstart.is.not.a.journal.launcher = { $operation ->
    [change-journal-folder] ปฏิเสธการเปลี่ยนโฟลเดอร์ journal: ExecStart ของยูนิตไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [clean-stale-launchd-service] ปฏิเสธการล้างบริการ launchd ที่ล้าสมัย: ExecStart ของยูนิตไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ล้างบริการ launchd ที่ล้าสมัยให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [install] ปฏิเสธการติดตั้งบริการ: ExecStart ของยูนิตไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [operate] ปฏิเสธการดำเนินการกับบริการ: ExecStart ของยูนิตไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ดำเนินการกับบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [start-after-changing-journal-folder] ปฏิเสธการเริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal: ExecStart ของยูนิตไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal ให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [status] ปฏิเสธการตรวจสถานะบริการ: ExecStart ของยูนิตไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจสถานะบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [stop] ปฏิเสธการหยุดบริการ: ExecStart ของยูนิตไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้หยุดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [uninstall] ปฏิเสธการถอนการติดตั้งบริการ: ExecStart ของยูนิตไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ถอนการติดตั้งบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [up] ปฏิเสธการเปิดบริการ: ExecStart ของยูนิตไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้เปิดบริการให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
    [verify-service-stop] ปฏิเสธการตรวจยืนยันว่าบริการหยุดแล้ว: ExecStart ของยูนิตไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันว่าบริการหยุดแล้วให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
   *[verify-unload] ปฏิเสธการตรวจยืนยันการยกเลิกการโหลด: ExecStart ของยูนิตไม่ใช่ตัวเรียกใช้งาน journal journal จะไม่เขียนทับ หากตั้งใจให้เป็นเช่นนี้ ให้ตรวจยืนยันการยกเลิกการโหลดให้เสร็จด้วยตนเอง บน Linux ใช้ `{ $restart_command }` แล้วตรวจยืนยันบิลด์ที่กำลังทำงานด้วย `{ $inspect_command }`
}

journal.cli.host.service.registration.unknown = { $operation ->
    [change-journal-folder] เปลี่ยนโฟลเดอร์ journal: ตรวจสอบการลงทะเบียนบริการไม่ได้: { $cause }
    [clean-stale-launchd-service] ล้างบริการ launchd ที่ล้าสมัย: ตรวจสอบการลงทะเบียนบริการไม่ได้: { $cause }
    [install] ติดตั้งบริการ: ตรวจสอบการลงทะเบียนบริการไม่ได้: { $cause }
    [operate] ดำเนินการกับบริการ: ตรวจสอบการลงทะเบียนบริการไม่ได้: { $cause }
    [start-after-changing-journal-folder] เริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal: ตรวจสอบการลงทะเบียนบริการไม่ได้: { $cause }
    [status] ตรวจสถานะบริการ: ตรวจสอบการลงทะเบียนบริการไม่ได้: { $cause }
    [stop] หยุดบริการ: ตรวจสอบการลงทะเบียนบริการไม่ได้: { $cause }
    [uninstall] ถอนการติดตั้งบริการ: ตรวจสอบการลงทะเบียนบริการไม่ได้: { $cause }
    [up] เปิดบริการ: ตรวจสอบการลงทะเบียนบริการไม่ได้: { $cause }
    [verify-service-stop] ตรวจยืนยันว่าบริการหยุดแล้ว: ตรวจสอบการลงทะเบียนบริการไม่ได้: { $cause }
   *[verify-unload] ตรวจยืนยันการยกเลิกการโหลด: ตรวจสอบการลงทะเบียนบริการไม่ได้: { $cause }
}

journal.cli.host.service.remove.service.unit = นำยูนิตบริการออก: { $error }

journal.cli.host.service.remove.stale.launchd.unit = นำยูนิต { $launchd } ที่ล้าสมัยออก: { $error }

journal.cli.host.service.removed = นำ { $path } ออกแล้ว

journal.cli.host.service.removed.stale.launchd.plist = นำไฟล์ plist ของ { $launchd } ที่ล้าสมัย { $path } ออกแล้ว

journal.cli.host.service.removed.stale.service.registration = นำข้อมูลการลงทะเบียนบริการที่ล้าสมัยออกแล้ว

journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular = ตัวเรียกใช้งานสำหรับซ่อมเส้นทางบริการไม่ใช่ไฟล์ปกติที่เรียกใช้ได้

journal.cli.host.service.route.repair.service.launcher.is.unavailable = ตัวเรียกใช้งานสำหรับซ่อมเส้นทางบริการใช้งานไม่ได้: { $error }

journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail = ส่วนท้ายของคำสั่งในยูนิตสำหรับซ่อมเส้นทางบริการไม่ถูกต้อง

journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart = { $exec_start } ในยูนิตสำหรับซ่อมเส้นทางบริการไม่ถูกต้อง

journal.cli.host.service.route.repair.service.unit.has.no.execstart = ยูนิตสำหรับซ่อมเส้นทางบริการไม่มี { $exec_start }

journal.cli.host.service.route.repair.service.unit.is.not.utf = ยูนิตสำหรับซ่อมเส้นทางบริการไม่ใช่ UTF-8

journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install = รัน "{ $setup }" หรือ "{ $install }" เพื่อติดตั้ง

journal.cli.host.service.scan.launchd.directory = สแกนไดเรกทอรี { $launchd }: { $error }

journal.cli.host.service.scan.launchd.entry = สแกนรายการ { $launchd }: { $error }

journal.cli.host.service.service.became.active.during.the.journal.folder.change = บริการเริ่มทำงานระหว่างเปลี่ยนโฟลเดอร์ journal

journal.cli.host.service.service.command.output.exceeded.kib = ผลลัพธ์ของคำสั่งบริการมีขนาดเกิน 256 KiB

journal.cli.host.service.service.command.output.failed = อ่านผลลัพธ์ของคำสั่งบริการไม่สำเร็จ: { $error }

journal.cli.host.service.service.command.spawn.failed = เรียกใช้คำสั่งบริการไม่สำเร็จ: { $error }

journal.cli.host.service.service.command.timed.out = คำสั่งบริการหมดเวลา

journal.cli.host.service.service.command.wait.failed = รอคำสั่งบริการไม่สำเร็จ: { $error }

journal.cli.host.service.service.directory.contains.unsafe.component = ไดเรกทอรีของบริการมีส่วนประกอบที่ไม่ปลอดภัย

journal.cli.host.service.service.directory.escaped.home = ไดเรกทอรีของบริการอยู่นอกโฮมไดเรกทอรี

journal.cli.host.service.service.enabled = เปิดใช้งานบริการแล้ว

journal.cli.host.service.service.health.path.is.not.a.real.directory = พาธสถานะระบบของบริการไม่ใช่ไดเรกทอรีจริง

journal.cli.host.service.service.home = โฮมไดเรกทอรีของบริการ: { $error }

journal.cli.host.service.service.install.could.not.resolve.journal = service install: ระบุตำแหน่ง journal ไม่ได้

journal.cli.host.service.service.install.current.executable.has.no.directory = service install: ไฟล์ปฏิบัติการปัจจุบันไม่มีไดเรกทอรี

journal.cli.host.service.service.install.invalid.installation.identity.arguments = service install: อาร์กิวเมนต์ข้อมูลระบุตัวการติดตั้งไม่ถูกต้อง: { $error }

journal.cli.host.service.service.install.requires.installation.identity.arguments = service install ต้องใช้อาร์กิวเมนต์ข้อมูลระบุตัวการติดตั้ง

journal.cli.host.service.service.installed = บริการ: ติดตั้งแล้ว

journal.cli.host.service.service.journal.root.is.not.a.real.directory = ราก journal ของบริการไม่ใช่ไดเรกทอรีจริง

journal.cli.host.service.service.launcher.is.not.an.executable.regular.file = ตัวเรียกใช้งานบริการไม่ใช่ไฟล์ปกติที่เรียกใช้ได้

journal.cli.host.service.service.launcher.is.unavailable = ตัวเรียกใช้งานบริการใช้งานไม่ได้: { $error }

journal.cli.host.service.service.loaded.into.launchd = โหลดบริการเข้า { $launchd } แล้ว

journal.cli.host.service.service.lock = ล็อกบริการ: { $error }

journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac = รองรับการจัดการบริการบน linux และ mac เท่านั้น

journal.cli.host.service.service.not.installed = บริการ: ยังไม่ได้ติดตั้ง

journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first = ยังไม่ได้ติดตั้งบริการ ให้รัน "{ $install }" ก่อน

journal.cli.host.service.service.path.is.not.utf = พาธบริการไม่ใช่ UTF-8

journal.cli.host.service.service.registration.has.no.matching.managed.file = การลงทะเบียนบริการไม่มีไฟล์ที่จัดการให้ซึ่งตรงกัน

journal.cli.host.service.service.registration.has.no.valid.port = การลงทะเบียนบริการไม่มีพอร์ตที่ถูกต้อง

journal.cli.host.service.service.restarted = เริ่มบริการใหม่แล้ว

journal.cli.host.service.service.runtime.state.was.unexpected = { $operation ->
    [change-journal-folder] เปลี่ยนโฟลเดอร์ journal: พบสถานะขณะทำงานที่ไม่คาดไว้
    [clean-stale-launchd-service] ล้างบริการ launchd ที่ล้าสมัย: พบสถานะขณะทำงานที่ไม่คาดไว้
    [install] ติดตั้งบริการ: พบสถานะขณะทำงานที่ไม่คาดไว้
    [operate] ดำเนินการกับบริการ: พบสถานะขณะทำงานที่ไม่คาดไว้
    [start-after-changing-journal-folder] เริ่มบริการหลังเปลี่ยนโฟลเดอร์ journal: พบสถานะขณะทำงานที่ไม่คาดไว้
    [status] ตรวจสถานะบริการ: พบสถานะขณะทำงานที่ไม่คาดไว้
    [stop] หยุดบริการ: พบสถานะขณะทำงานที่ไม่คาดไว้
    [uninstall] ถอนการติดตั้งบริการ: พบสถานะขณะทำงานที่ไม่คาดไว้
    [up] เปิดบริการ: พบสถานะขณะทำงานที่ไม่คาดไว้
    [verify-service-stop] ตรวจยืนยันว่าบริการหยุดแล้ว: พบสถานะขณะทำงานที่ไม่คาดไว้
   *[verify-unload] ตรวจยืนยันการยกเลิกการโหลด: พบสถานะขณะทำงานที่ไม่คาดไว้
}

journal.cli.host.service.service.started = เริ่มบริการแล้ว

journal.cli.host.service.service.stderr.reader.panicked = ตัวอ่าน stderr ของบริการหยุดด้วยข้อผิดพลาดภายใน

journal.cli.host.service.service.stderr.unavailable = ใช้ stderr ของบริการไม่ได้

journal.cli.host.service.service.stdout.reader.panicked = ตัวอ่าน stdout ของบริการหยุดด้วยข้อผิดพลาดภายใน

journal.cli.host.service.service.stdout.unavailable = ใช้ stdout ของบริการไม่ได้

journal.cli.host.service.service.stopped = หยุดบริการแล้ว

journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be = หยุดบริการแล้ว แต่ล้างสถานะพร้อมใช้งานไม่ได้: { $error }

journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written = ยูนิตบริการเปลี่ยนก่อนบันทึก จึงไม่ได้เขียนอะไร

journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement = ยูนิตบริการเปลี่ยนระหว่างดำเนินการ จึงเก็บยูนิตที่มาแทนไว้

journal.cli.host.service.service.unit.has.no.parent = ยูนิตบริการไม่มีไดเรกทอรีแม่

journal.cli.host.service.service.unit.has.no.trusted.home.ancestor = ยูนิตบริการไม่มีโฮมไดเรกทอรีที่เชื่อถือได้ในระดับบน

journal.cli.host.service.service.unit.publication.failed = บันทึกยูนิตบริการไม่สำเร็จ: { $error }

journal.cli.host.service.service.unit.published.with.uncertain.durability = บันทึกยูนิตบริการแล้ว แต่ยังไม่แน่ว่าจะคงอยู่บนดิสก์: { $other }

journal.cli.host.service.service.was.not.installed = ยังไม่ได้ติดตั้งบริการ

journal.cli.host.service.sign.in.invalid = ข้อผิดพลาด: { $flag } ต้องใช้ { $literal } หรือ { $literal_3 }

journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved = ไฟล์ plist ของ { $launchd } ที่ล้าสมัยเปลี่ยนระหว่างล้าง จึงเก็บ { $path } ไว้

journal.cli.host.service.stale.launchd.unit.has.a.foreign.label = ยูนิต { $launchd } ที่ล้าสมัยมีป้ายกำกับจากที่อื่น

journal.cli.host.service.stale.launchd.unit.has.conflicting.program.fields = ยูนิต { $launchd } ที่ล้าสมัยมีฟิลด์โปรแกรมที่ขัดแย้งกัน

journal.cli.host.service.stale.launchd.unit.has.no.label = ยูนิต { $launchd } ที่ล้าสมัยไม่มีป้ายกำกับ

journal.cli.host.service.stale.launchd.unit.has.no.launcher = ยูนิต { $launchd } ที่ล้าสมัยไม่มีตัวเรียกใช้งาน

journal.cli.host.service.stale.launchd.unit.is.foreign.or.unrecognized = ยูนิต { $launchd } ที่ล้าสมัยมาจากที่อื่นหรือไม่รู้จัก

journal.cli.host.service.stale.launchd.unit.is.not.a.dictionary = ยูนิต { $launchd } ที่ล้าสมัยไม่ใช่ดิกชันนารี

journal.cli.host.service.state.running = สถานะ: กำลังทำงาน ({ $manager })

journal.cli.host.service.state.stopped = สถานะ: หยุดแล้ว

journal.cli.host.service.subcommand.unknown = ไม่รู้จักคำสั่งย่อย: { $value }; ใช้ได้: { $literal }

journal.cli.host.service.systemd.observation.was.not.utf = ข้อมูลที่ตรวจพบจาก { $systemd } ไม่ใช่ UTF-8

journal.cli.host.service.the.previous.service.did.not.stop.before.replacement = บริการก่อนหน้าไม่ได้หยุดก่อนถูกแทนที่

journal.cli.host.service.the.solstone.executable.has.no.containing.directory = ไฟล์ปฏิบัติการ { $solstone } ไม่มีไดเรกทอรีที่เก็บไฟล์

journal.cli.host.service.unit.exceeds.mib = ยูนิตมีขนาดเกิน 1 MiB

journal.cli.host.service.unit.path.has.no.trusted.home.ancestor = พาธของยูนิตไม่มีโฮมไดเรกทอรีที่เชื่อถือได้ในระดับบน

journal.cli.host.service.unrecognized.systemd.active.substate.pair = ไม่รู้จักคู่ active/substate ของ { $systemd }

journal.cli.host.service.unsafe.service.directory = ไดเรกทอรีของบริการไม่ปลอดภัย: { $path }

journal.cli.host.service.usage = Usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $spaces_2 }(ค่าเริ่มต้น: 5015; เฉพาะ { $term }){ $line_break }{ $spaces_7 }{ $syntax_7 }{ $spaces_2 }(เริ่มใหม่; { $flag } จะไม่ทำอะไรหากยังไม่ได้ติดตั้ง){ $line_break }{ $spaces_7 }{ $syntax_9 }{ $spaces_29 }(เริ่มและแสดงสถานะ; ต้องติดตั้งบริการแล้ว){ $line_break }{ $spaces_7 }{ $syntax_11 }{ $spaces_27 }(หยุด){ $line_break }

journal.cli.host.service.windows.only = คำสั่งบริการนี้ใช้ได้บน Windows เท่านั้น

journal.cli.host.service.wrote = เขียน { $path } แล้ว

journal.cli.host.settings.bind = convey{ $line_break }{ $space_2 }ที่อยู่ที่ใช้รับการเชื่อมต่อ:{ $space_14 }{ $address }

journal.cli.host.settings.convey.error.argument.convey.command.invalid.choice.choose.from.status = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $literal }: ตัวเลือก "{ $value }" ไม่ถูกต้อง (เลือกจาก { $literal_3 })

journal.cli.host.settings.convey.help = usage: { $syntax }{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_4 }แสดงสถานะที่อยู่รับการเชื่อมต่อของ convey และ { $term } ของแดชบอร์ด{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.settings.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.settings.error.argument.section.invalid.choice.choose.from.convey = { $command }: ข้อผิดพลาด: อาร์กิวเมนต์ { $literal }: ตัวเลือก "{ $value }" ไม่ถูกต้อง (เลือกจาก { $literal_3 })

journal.cli.host.settings.error.unrecognized.arguments = { $command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์: { $value }

journal.cli.host.settings.help = usage: { $syntax }{ $line_break }{ $line_break }จัดการการตั้งค่า journal บนเครื่อง{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_7 }จัดการการตั้งค่า convey{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_2 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }เปิดบันทึกระบบสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.settings.open = เปิดด้วย:{ $space_6 }{ $command }

journal.cli.host.settings.port.read = ข้อผิดพลาด: { $path }: { $detail }

journal.cli.host.settings.status.help = usage: { $syntax }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }แสดงสถานะในรูปแบบที่โปรแกรมอ่านได้{ $line_break }

journal.cli.host.settings.url = URL ของแดชบอร์ด:{ $space_5 }{ $url }

journal.cli.host.settings.usage = usage: { $syntax }{ $line_break }

journal.cli.host.setup.error = { $literal }: ข้อผิดพลาด: { $detail }

journal.cli.host.setup.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $spaces_21 }{ $syntax_8 }{ $line_break }{ $spaces_21 }{ $syntax_9 } (เฉพาะ { $term }){ $line_break }

journal.cli.host.spl.help = usage: { $syntax }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }เปิดบันทึกระบบสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.spl.service.spl.service.failed = บริการ spl ทำงานไม่สำเร็จ: { $class }

journal.cli.host.spl.usage = usage: { $syntax }{ $line_break }

journal.cli.host.start.help = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $line_break }ตรวจสถานะระบบของ journal อย่างต่อเนื่อง{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }พอร์ต { $term } (0 = เลือกพอร์ตที่ว่างโดยอัตโนมัติ){ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }ปิดการประมวลผลรายวันตอนเที่ยงคืน{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }ไม่เริ่มเซิร์ฟเวอร์ { $term_17 } (ให้รันเองเพื่อ{ $line_break }{ $spaces_21 }แก้จุดบกพร่อง){ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_11 }ไม่เริ่มรีเลย์เครือข่ายส่วนตัว{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_8 }ไม่เริ่มเว็บแอป { $term }{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_6 }ไม่เตรียมหรือรันเอนจินกำหนดเวลา{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_4 }กำหนดให้โปรเซสแม่โดยตรงต้องทำงานอยู่ต่อไป{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_2 }ใช้พาธนี้เป็นราก journal แทนการค้นหา{ $line_break }{ $spaces_21 }ตำแหน่ง journal ตามปกติ{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }พอร์ตช่องทางเชื่อมต่ออุปกรณ์ที่จับคู่ (ค่าเริ่มต้น: 7657){ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_6 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_29 }{ $spaces_8 }เปิดบันทึกระบบสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.start.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.admission.wait.active = การเริ่ม { $brand } อีกรอบกำลังรอหลังพบกิจกรรมล่าสุดของ journal{ $break_line }การเริ่มรอบนี้ไม่ได้ดำเนินต่อระหว่างที่อีกรอบยังรออยู่{ $break_line }รอสักครู่แล้วลองอีกครั้ง

journal.cli.host.supervisor.admission.wait.terminal = พบการส่งสถานะล่าสุดจากการรันอีกรอบหนึ่ง{ $break_line }แอป solstone ไม่เริ่มทำงานขณะที่ยังพบการส่งสถานะนั้น{ $break_line }รอสักครู่แล้วลองอีกครั้ง

journal.cli.host.supervisor.admission.wait.unverifiable = ยืนยันสถานะการเริ่มทำงานไม่ได้{ $break_line }รอสักครู่แล้วลองอีกครั้ง

journal.cli.host.supervisor.already.running = journal ของคุณกำลังทำงานอยู่แล้ว{ $break_line }{ $break_line }การเริ่มรอบนี้หยุดไว้เพื่อไม่รบกวน journal ที่กำลังทำงาน คุณไม่ต้องดำเนินการใด ๆ{ $break_line }

journal.cli.host.supervisor.binding.home = โฮมไดเรกทอรี: { $error }

journal.cli.host.supervisor.binding.installation.root = รากการติดตั้ง: { $error }

journal.cli.host.supervisor.binding.journal.token = โทเค็น journal: { $error }

journal.cli.host.supervisor.binding.owner.storage = ที่จัดเก็บของเจ้าของ: { $error }

journal.cli.host.supervisor.binding.root.token = โทเค็นราก: { $error }

journal.cli.host.supervisor.binding.saved.binding = ข้อมูลการผูกที่บันทึกไว้: { $error }

journal.cli.host.supervisor.binding.unreadable = โหลดข้อมูลการผูกการติดตั้งที่บันทึกไว้ไม่ได้

journal.cli.host.supervisor.help = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }{ $line_break }ตรวจสถานะระบบของ journal อย่างต่อเนื่อง{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }พอร์ต { $term } (0 = เลือกพอร์ตที่ว่างโดยอัตโนมัติ){ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }ปิดการประมวลผลรายวันตอนเที่ยงคืน{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }ไม่เริ่มเซิร์ฟเวอร์ { $term_17 } (ให้รันเองเพื่อ{ $line_break }{ $spaces_21 }แก้จุดบกพร่อง){ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }ไม่เริ่มรีเลย์เครือข่ายส่วนตัว{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_8 }ไม่เริ่มเว็บแอป { $term }{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_6 }ไม่เตรียมหรือรันเอนจินกำหนดเวลา{ $line_break }{ $spaces_2 }{ $option_24 }{ $spaces_2 }ใช้พาธนี้เป็นราก journal แทนการค้นหา{ $line_break }{ $spaces_21 }ตำแหน่ง journal ตามปกติ{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }พอร์ตช่องทางเชื่อมต่ออุปกรณ์ที่จับคู่ (ค่าเริ่มต้น: 7657){ $line_break }{ $spaces_2 }{ $option_27 }{ $spaces_6 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_8 }เปิดบันทึกระบบสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.supervisor.journal.program.folder = การติดตั้งใหม่หรือถอนการติดตั้งจะลบโฟลเดอร์โปรแกรมนี้ เลือกตำแหน่ง journal นอกโฟลเดอร์นี้ หาก journal ของคุณอยู่ในโฟลเดอร์นี้แล้ว ให้ออกจากแอป journal หากตั้งค่าเสร็จแล้ว ให้รัน `{ $stop }` แล้วรัน `{ $uninstall }` และรอจนสำเร็จ ย้ายโฟลเดอร์ journal ทั้งหมดออกจากโฟลเดอร์โปรแกรมก่อนติดตั้งใหม่หรือถอนการติดตั้ง จากนั้นเลือกตำแหน่งใหม่ด้วย `{ $setup }` โดยแทน { $path } ด้วยตำแหน่งใหม่

journal.cli.host.supervisor.journal.token.mismatch = ตรวจยืนยันการติดตั้งนี้ไม่ได้{ $line_break }รัน `{ $setup }` เพื่อตรวจสอบ หากตั้งค่าสำเร็จให้ลองอีกครั้ง{ $line_break }รายละเอียด: ข้อมูลการผูกการติดตั้งที่บันทึกไว้เป็นของ journal อื่น

journal.cli.host.supervisor.lifecycle.redirect = { $supervisor } เป็นคำสั่งเริ่มเซิร์ฟเวอร์ (รับค่าพอร์ต) สำหรับการจัดการวงจรการทำงาน ให้ใช้ { $service_verb } คุณหมายถึง { $requested } ไหม?

journal.cli.host.supervisor.recovery.closing = การเริ่มรอบนี้ดำเนินต่อไม่ได้{ $line_break }{ $line_break }การรันรอบล่าสุดยังปิดตัวอยู่ รอสักครู่แล้วลองอีกครั้ง{ $line_break }{ $line_break }ความทรงจำของคุณยังอยู่ตามเดิม{ $line_break }

journal.cli.host.supervisor.recovery.coordinator.retirement.unverified = รายละเอียด: ยืนยันไม่ได้ว่าโปรเซสช่วยหยุดแล้ว

journal.cli.host.supervisor.recovery.coordinator.stopped.before.ready = รายละเอียด: โปรเซสช่วยหยุดก่อนพร้อมใช้งาน

journal.cli.host.supervisor.recovery.identity.establishment = รายละเอียด: ระบุตัวตนของโปรเซสช่วยไม่ได้

journal.cli.host.supervisor.recovery.initial.admission.handshake = รายละเอียด: โปรเซสช่วยไม่ตอบภายในเวลาที่กำหนด

journal.cli.host.supervisor.recovery.launch = รายละเอียด: เริ่มโปรเซสช่วยไม่ได้

journal.cli.host.supervisor.recovery.retry = การเริ่มรอบนี้ดำเนินต่อไม่ได้{ $line_break }{ $line_break }รอสักครู่แล้วลองอีกครั้ง{ $line_break }{ $line_break }ความทรงจำของคุณยังอยู่ตามเดิม{ $line_break }

journal.cli.host.supervisor.supervisor.runtime.unavailable = รันไทม์ตัวควบคุมใช้งานไม่ได้: { $error }

journal.cli.host.supervisor.supervisor.service.capture.unavailable = ระบบจับเอาต์พุตบริการของตัวควบคุมใช้งานไม่ได้: { $error }

journal.cli.host.supervisor.usage = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.your.journal.can.t.start.because.another.account.on.this = journal ของคุณเริ่มทำงานไม่ได้ เพราะอีกบัญชีบนคอมพิวเตอร์เครื่องนี้กำลังรัน journal ของบัญชีนั้น เครื่องหนึ่งรัน journal ได้ครั้งละหนึ่งรายการ ของคุณจึงจะเริ่มได้เมื่ออีกบัญชีหยุด journal หรือลงชื่อออก

journal.cli.host.supervisor.your.journal.can.t.start.because.port.on.this.computer = journal ของคุณเริ่มทำงานไม่ได้ เพราะพอร์ต { $port } บนคอมพิวเตอร์เครื่องนี้มีการใช้งานอยู่แล้ว โดยทั่วไปเป็น journal ที่รันจากบัญชีอื่น คอมพิวเตอร์เครื่องนี้รัน journal ได้ครั้งละหนึ่งรายการ

journal.cli.host.thinking.chatgpt.help = usage: { $syntax }{ $line_break }{ $line_break }จัดการการลงชื่อเข้าใช้ โทเค็น และแค็ตตาล็อกโมเดล { $term }{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_14 }ลงชื่อเข้าใช้ { $term } ในเบราว์เซอร์ผ่าน { $term_9 }{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_13 }ลงชื่อออกและเพิกถอนข้อมูลยืนยันตัวตน { $term } ที่ใช้งานอยู่{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_15 }แสดงสถานะการยืนยันตัวตน { $term } ปัจจุบัน{ $line_break }{ $spaces_4 }{ $subcommand_14 }{ $spaces_15 }แสดงรายการโมเดล { $term } ที่ใช้ได้{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.thinking.chatgpt.models.help = usage: { $syntax }{ $line_break }{ $line_break }แสดงรายการโมเดล { $term } ที่ใช้ได้{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }รากของ journal{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }แสดง { $term_11 } ที่โปรแกรมอ่านได้{ $line_break }

journal.cli.host.thinking.chatgpt.models.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.help = usage: { $syntax }{ $line_break }{ $line_break }ลงชื่อเข้าใช้ { $term } ในเบราว์เซอร์ผ่าน { $term_4 }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_8 }รากของ journal{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }ไม่เปิดเบราว์เซอร์เริ่มต้นโดยอัตโนมัติ{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.help = usage: { $syntax }{ $line_break }{ $line_break }ลงชื่อออกและเพิกถอนข้อมูลยืนยันตัวตน { $term } ที่ใช้งานอยู่{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }รากของ journal{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_14 }นำไฟล์ข้อมูลยืนยันตัวตนที่เก็บไว้และข้อมูลการลงทะเบียนออก{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.status.help = usage: { $syntax }{ $line_break }{ $line_break }แสดงสถานะการยืนยันตัวตน { $term } ปัจจุบัน{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }รากของ journal{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }แสดง { $term_11 } ที่โปรแกรมอ่านได้{ $line_break }

journal.cli.host.thinking.chatgpt.status.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.credential.chatgpt.auth.server.temporarily.unavailable = เซิร์ฟเวอร์ยืนยันตัวตน { $literal_1 } ใช้งานไม่ได้ชั่วคราว (429 หรือ 5xx)

journal.cli.host.thinking.credential.chatgpt.credential.store.busy = ที่เก็บข้อมูลยืนยันตัวตน { $literal_1 } กำลังถูกใช้งาน

journal.cli.host.thinking.credential.chatgpt.request.was.by.auth = เซิร์ฟเวอร์ยืนยันตัวตนปฏิเสธคำขอ { $literal_1 }

journal.cli.host.thinking.credential.chatgpt.request.was.code = คำขอ { $literal_1 } ถูกปฏิเสธ: { $code }

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload = เซิร์ฟเวอร์ { $literal_1 } ส่งชุดข้อมูลรูปแบบผิดกลับมา ({ $field } ขาดหายหรือไม่ถูกต้อง)

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload.server.returned.malformed.payload = เซิร์ฟเวอร์ { $literal_1 } ส่งชุดข้อมูลรูปแบบผิดกลับมา

journal.cli.host.thinking.credential.chatgpt.token.grant.was.received = ได้รับโทเค็นที่เซิร์ฟเวอร์ { $literal_1 } ออกให้ แต่บันทึกลงดิสก์ไม่ได้

journal.cli.host.thinking.credential.i.o.during.credential.operation = ข้อผิดพลาด I/O ระหว่างดำเนินการกับข้อมูลยืนยันตัวตน: { $msg }

journal.cli.host.thinking.credential.network.communicating.with.chatgpt.auth = ข้อผิดพลาดเครือข่ายขณะสื่อสารกับเซิร์ฟเวอร์ยืนยันตัวตน { $literal_1 }

journal.cli.host.thinking.credential.path.credential.storage.unreadable.or = { $path }: อ่านที่เก็บข้อมูลยืนยันตัวตนไม่ได้หรือที่เก็บเสียหาย ให้รัน "{ $literal_1 }"

journal.cli.host.thinking.credential.this.chatgpt.account.isn.t = บัญชี { $literal_1 } นี้ไม่เข้าเกณฑ์

journal.cli.host.thinking.help = usage: { $syntax }{ $line_break }{ $line_break }เลือกวิธีการคิดของ journal หรือจัดการการยืนยันตัวตน { $term }{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_13 }กำหนดวิธีการคิด ({ $literal }, { $literal_10 } หรือ { $literal_11 }){ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_14 }จัดการการลงชื่อเข้าใช้และโทเค็น { $term }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.thinking.run.chatgpt.sign.in.account.mismatch.run.thinking.chatgpt = บัญชีไม่ตรงกัน ให้รัน "{ $literal_1 }"

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.failed.outcome = ลงชื่อเข้าใช้ { $literal_1 } ไม่สำเร็จ: { $outcome }

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.required.run = ต้องลงชื่อเข้าใช้ { $literal_2 } ให้รัน "{ $literal_1 }"

journal.cli.host.thinking.run.chatgpt.sign.in.signed.in.chatgpt.successfully = ลงชื่อเข้าใช้ { $literal_1 } สำเร็จแล้ว

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt = ลงชื่อออกจาก { $literal_1 } แล้ว

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt.complete.sign = ลงชื่อออกจาก { $literal_1 } แล้ว{ $line_break }เพื่อให้การลงชื่อออกเสร็จสมบูรณ์ ให้เลิกเชื่อมต่อ solstone ในการตั้งค่าบัญชี { $literal_1 } ของคุณ

journal.cli.host.thinking.run.chatgpt.status.plan.usage.declined = การใช้แพ็กเกจ: ถูกปฏิเสธ

journal.cli.host.thinking.run.chatgpt.status.status.not.signed.in = สถานะ: ยังไม่ได้ลงชื่อเข้าใช้

journal.cli.host.thinking.run.chatgpt.status.status.signed.in = สถานะ: ลงชื่อเข้าใช้แล้ว

journal.cli.host.thinking.set.lane.help = usage: { $syntax }{ $line_break }{ $line_break }กำหนดวิธีการคิดที่ { $literal } ใช้{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_24 }วิธีการคิดที่จะเปิดใช้{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_3 }ผู้ให้บริการ { $argument }: { $literal_12 }, { $literal_13 }, { $literal_14 }, { $literal_15 } หรือ { $literal_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }ชื่อโมเดล { $argument } บนคลาวด์{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_8 }รากของ journal{ $line_break }

journal.cli.host.thinking.set.lane.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.usage = usage: { $syntax }{ $line_break }

journal.cli.host.top.failure = { $command_solstone_journal } top: { $error }

journal.cli.host.top.help = usage: { $syntax }{ $line_break }{ $line_break }แสดงกิจกรรมของบริการ การรับข้อมูล งาน และ brain แบบโต้ตอบ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }เปิดการแสดงผลแบบละเอียด{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }เปิดการแสดงผลสำหรับแก้จุดบกพร่อง{ $line_break }

journal.cli.host.top.usage = usage: { $syntax }{ $line_break }

journal.cli.host.up.help = usage: { $syntax }{ $line_break }{ $line_break }เริ่มบริการ journal ที่ติดตั้งไว้หากยังไม่ทำงาน แล้วรอจนพร้อมใช้งาน{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }แสดงวิธีใช้นี้แล้วออก{ $line_break }

journal.cli.host.usage.commands = Usage:{ $line_break }{ $commands }

journal.cli.host.warm.development = GAP หมายถึงโปรแกรมข้างเคียงในโครงสร้างสำหรับพัฒนาที่ยังไม่ได้บิลด์ จึงไม่ได้ทดสอบ ระบบแสดงชื่อไว้ แต่ไม่ได้ทำให้ warm ไม่ผ่าน

journal.cli.host.warm.inventory = warm ตรวจไฟล์ไบนารีแบบเนทีฟ { $count } ไฟล์ที่ระบุในรายการแพ็กเกจ { $bindings } ของ maturin สำหรับโฮสต์

journal.cli.host.warm.linux.dynamic = บน Linux { $solstone_core_speakers_analyze } และ { $solstone_core_vad_analyze } โหลด { $onnx } ที่มาพร้อมกันแบบไดนามิก ส่วน { $solstone_core_vulkan_probe } โหลดตัวโหลด { $vulkan } ของโฮสต์แบบไดนามิก warm ตรวจว่าหาตัวโหลดได้และเริ่มทำงานได้ ที่นี่ไม่ได้กำหนดว่า { $solstone_core_describe } ต้องลิงก์แบบสแตติกหรือไดนามิก การตรวจ wheel ห้ามเฉพาะ { $ffmpeg } ที่ลิงก์แบบไดนามิก

journal.cli.host.warm.linux.static = บน Linux { $solstone_core }, { $solstone_core_journal }, { $solstone_retention }, { $solstone_core_sol } และ { $solstone_core_depict } ลิงก์กับ musl แบบสแตติก warm ตรวจว่าโปรแกรมเริ่มทำงานและเข้าถึงโค้ดของตัวเองได้ จึงไม่มีตัวโหลดไดนามิกให้ตรวจสอบ

journal.cli.host.warm.mac = บน macOS ไฟล์ Mach-O ทุกไฟล์ลิงก์กับ { $library } พร็อพเพอร์ตีนี้ไม่ว่าง แต่ต่างจาก Linux ตรงที่ warm แสดงปัญหาลายเซ็น การกักกัน และ { $dyld }

journal.cli.host.warm.platforms = แถว warm ที่จำกัดแพลตฟอร์ม: { $rows } แสดง NOT APPLICABLE เมื่อโฮสต์นี้อยู่นอกขอบเขต และไม่ทำให้ warm ไม่ผ่าน

journal.cli.host.warm.repair.development = { $space_2 }วิธีแก้: บิลด์เครตนี้ในสภาพแวดล้อมการพัฒนาที่ตั้งค่าแล้ว

journal.cli.host.warm.repair.execution = { $space_2 }วิธีแก้: แก้ข้อผิดพลาดในการเรียกใช้บนโฮสต์ตามที่รายงาน แล้วติดตั้งเครื่องมือโฮสต์ที่เป็นเจ้าของใหม่หากจำเป็น

journal.cli.host.warm.repair.missing = { $space_2 }วิธีแก้: ติดตั้งใหม่หรืออัปเกรดเครื่องมือโฮสต์ที่เป็นเจ้าของด้วยตัวติดตั้งตระกูลเดียวกับที่สร้างสภาพแวดล้อมนี้

journal.cli.host.warm.repair.platform = { $space_2 }วิธีแก้: ไม่ต้องซ่อมแซมบนแพลตฟอร์มนี้

journal.cli.host.warm.row.development = GAP { $binary }: ไม่พบ { $path } ข้างไฟล์ปฏิบัติการสำหรับพัฒนา

journal.cli.host.warm.row.executable = CANNOT LOAD { $binary }: ระบุไฟล์ปฏิบัติการปัจจุบันไม่ได้: { $error }

journal.cli.host.warm.row.exit = RAN { $binary }: จบด้วยรหัส { $code }

journal.cli.host.warm.row.library = CANNOT LOAD { $binary }: โหลดไลบรารีที่ใช้ร่วมกัน { $library } ไม่ได้

journal.cli.host.warm.row.missing = MISSING { $binary }: ไม่พบ { $path } ข้างไฟล์ปฏิบัติการที่กำลังทำงาน

journal.cli.host.warm.row.no.code = CANNOT LOAD { $binary }: สิ้นสุดโดยไม่มีรหัสออก

journal.cli.host.warm.row.platform = NOT APPLICABLE { $binary }: ไฟล์ไบนารีสำหรับ Linux เท่านั้น ใช้กับแพลตฟอร์มนี้ไม่ได้

journal.cli.host.warm.row.signal = CANNOT LOAD { $binary }: สิ้นสุดด้วยสัญญาณ { $signal }

journal.cli.host.warm.row.spawn = CANNOT LOAD { $binary }: เรียกใช้ { $path } ไม่สำเร็จ: { $error }

journal.cli.host.warm.summary = { $quantity ->
   *[other] สรุป: รันแล้ว { $ran } รายการ ไม่พบ { $missing } รายการ โหลดไม่ได้ { $cannot_load } รายการ ขาดจากบิลด์ { $gaps } รายการ ไม่เกี่ยวข้อง { $not_applicable } รายการ
}

journal.cli.host.warm.unresolved = { $space_2 }ไม่พบไลบรารี: { $library }

journal.cli.host.windows.service.adopted.installation.has.no.journal.path = การติดตั้งที่รับมาใช้ไม่มีพาธของ journal

journal.cli.host.windows.service.background.service.is.not.installed = ยังไม่ได้ติดตั้งบริการเบื้องหลัง

journal.cli.host.windows.service.background.service.stopped = บริการเบื้องหลังหยุดแล้ว

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.changed.run = เปลี่ยนการทำงานเบื้องหลังของ journal ของคุณไม่ได้{ $break_line }รัน `{ $command_solstone_journal_service_status }` เพื่อตรวจสอบ{ $break_line }รายละเอียด: { $reason }

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.checked.try = ตรวจสอบการทำงานเบื้องหลังของ journal ของคุณไม่ได้{ $break_line }รอสักครู่แล้วลองอีกครั้ง หากยังไม่สำเร็จให้แนบรายละเอียดด้านล่างในคำขอความช่วยเหลือ{ $break_line }รายละเอียด: { $reason }

journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range = กำหนดเวลาก่อนถอนการติดตั้งอยู่นอกช่วงที่รองรับ

journal.cli.host.windows.service.cannot.identify.one.running.service.task = ระบุงานที่กำหนดเวลาของบริการที่กำลังทำงานเป็นรายการเดียวไม่ได้

journal.cli.host.windows.service.cannot.resolve.task.artifact.directory = ระบุไดเรกทอรีไฟล์ประกอบของงานที่กำหนดเวลาไม่ได้

journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity = การถอนการติดตั้งแบบล้างทั้งหมดต้องใช้ข้อมูลระบุตัวของการติดตั้งที่รับมาใช้

journal.cli.host.windows.service.could.not.clear.prior.update.intent = ล้างคำขออัปเดตก่อนหน้าไม่ได้: { $error }

journal.cli.host.windows.service.could.not.clear.windows.sign.in.resume = ล้างการกลับมาทำงานเมื่อลงชื่อเข้าใช้ { $literal_windows } ไม่ได้: { $error }

journal.cli.host.windows.service.could.not.consume.update.intent = ใช้คำขออัปเดตไม่ได้: { $error }

journal.cli.host.windows.service.could.not.inspect.current.executable = ตรวจสอบไฟล์ปฏิบัติการปัจจุบันไม่ได้: { $error }

journal.cli.host.windows.service.could.not.load.installation.binding = โหลดข้อมูลการผูกการติดตั้งไม่ได้: { $error }

journal.cli.host.windows.service.could.not.locate.owner.base = ไม่พบไดเรกทอรีฐานของเจ้าของ: { $error }

journal.cli.host.windows.service.could.not.prepare.windows.sign.in.resume = เตรียมการกลับมาทำงานเมื่อลงชื่อเข้าใช้ { $literal_windows } ไม่ได้: { $error }

journal.cli.host.windows.service.could.not.read.update.intent.record = อ่านรายการคำขออัปเดตไม่ได้: { $error }

journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory = ระบุรากข้อมูลระบุตัวจากไดเรกทอรีไฟล์ปฏิบัติการไม่ได้

journal.cli.host.windows.service.could.not.resolve.root.token = ระบุโทเค็นรากไม่ได้: { $error }

journal.cli.host.windows.service.could.not.resolve.uninstall.root = ระบุรากการถอนการติดตั้งไม่ได้

journal.cli.host.windows.service.could.not.retrieve.user.sid = อ่าน { $literal_sid } ของบัญชีไม่ได้: { $error }

journal.cli.host.windows.service.could.not.write.update.intent.record = เขียนรายการคำขออัปเดตไม่ได้: { $error }

journal.cli.host.windows.service.direct.worker.stop.request.direct.worker.observation = คำขอหยุด direct-worker: { $termination }; ผลการตรวจ direct-worker: { $observed }

journal.cli.host.windows.service.error.invalid.port = ข้อผิดพลาด: พอร์ต "{ $port }" ไม่ถูกต้อง

journal.cli.host.windows.service.installation.identity.census.is.unreadable = อ่านรายการข้อมูลระบุตัวของการติดตั้งไม่ได้

journal.cli.host.windows.service.installation.provider.location.is.unavailable = ใช้ตำแหน่งผู้ให้บริการของการติดตั้งไม่ได้

journal.cli.host.windows.service.installed.command.contains.invalid.text = คำสั่งที่ติดตั้งมีข้อความที่ไม่ถูกต้อง

journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback = การดำเนินการของงานที่ติดตั้งไม่ตรงกับค่าที่อ่านกลับมา

journal.cli.host.windows.service.is.registered.expected = ลงทะเบียน { $registered } ไว้ แต่คาดไว้เป็น { $expected }

journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal = เป็นของ journal อีกชุดหนึ่งที่ติดตั้งไว้

journal.cli.host.windows.service.it.is.registered.to.another.account = ลงทะเบียนไว้กับอีกบัญชีหนึ่ง

journal.cli.host.windows.service.it.runs.the.journal.at.expected = รัน journal ที่ { $registered } แต่คาดไว้ที่ { $journal }

journal.cli.host.windows.service.journal = journal: { $error }

journal.cli.host.windows.service.journal.path.contains.invalid.text = พาธของ journal มีข้อความที่ไม่ถูกต้อง

journal.cli.host.windows.service.native.process.birth.changed = เวลาเริ่มโปรเซสแบบเนทีฟเปลี่ยนไป

journal.cli.host.windows.service.native.process.birth.is.missing = ไม่พบเวลาเริ่มโปรเซสแบบเนทีฟ

journal.cli.host.windows.service.native.process.pid.is.invalid = PID ของโปรเซสแบบเนทีฟไม่ถูกต้อง

journal.cli.host.windows.service.native.windows.directory.is.unavailable = ใช้ไดเรกทอรี { $literal_windows } แบบเนทีฟไม่ได้

journal.cli.host.windows.service.no.reason = windows ไม่ได้ระบุเหตุผล

journal.cli.host.windows.service.scheduler.returned.no.task.run.instance = ตัวกำหนดเวลาไม่ส่งอินสแตนซ์ของการรันงานกลับมา

journal.cli.host.windows.service.scheduler.rpc.may.have.changed.state.re.inspection.required = { $reason }; { $observation }; RPC ของตัวกำหนดเวลาอาจเปลี่ยนสถานะไปแล้ว ต้องตรวจสอบอีกครั้ง

journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding = journal ที่เลือกไม่ตรงกับข้อมูลการผูกการติดตั้งที่บันทึกไว้

journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified = บริการสิ้นสุดผิดปกติ ยังไม่ได้ยืนยันการล้างข้อมูล

journal.cli.host.windows.service.service.forwarder.admission.is.invalid = ข้อมูลการรับเข้าตัวส่งต่อของบริการไม่ถูกต้อง

journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding = ตัวป้องกันการติดตั้งบริการไม่ตรงกับข้อมูลการผูกที่บันทึกไว้

journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity = ข้อมูลความพร้อมของบริการไม่มีข้อมูลระบุตัวแบบเนทีฟที่แน่นอน

journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission = ข้อมูลความพร้อมของบริการไม่มีข้อมูลการรับเข้าตัวส่งต่อที่ติดตั้งไว้

journal.cli.host.windows.service.service.readiness.identity.changed = ข้อมูลระบุตัวในสถานะความพร้อมของบริการเปลี่ยนไป

journal.cli.host.windows.service.service.run.exited.during.admission = รอบการทำงานของบริการสิ้นสุดระหว่างการรับเข้า

journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder = อินสแตนซ์งานของบริการในตัวกำหนดเวลาไม่ตรงกับตัวส่งต่อที่รับเข้า

journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified = พ้นกำหนดเวลาหยุดบริการแล้ว ยังไม่ได้ยืนยันการล้างข้อมูล

journal.cli.host.windows.service.service.task.changed.during.run.admission = งานที่กำหนดเวลาของบริการเปลี่ยนไประหว่างการรับเข้ารอบการทำงาน

journal.cli.host.windows.service.service.task.changed.during.start = งานที่กำหนดเวลาของบริการเปลี่ยนไประหว่างเริ่มทำงาน

journal.cli.host.windows.service.service.task.changed.during.stop = งานที่กำหนดเวลาของบริการเปลี่ยนไประหว่างหยุดทำงาน

journal.cli.host.windows.service.service.task.changed.while.recording.its.state = งานที่กำหนดเวลาของบริการเปลี่ยนไประหว่างบันทึกสถานะ

journal.cli.host.windows.service.service.task.deletion.was.not.observed = ไม่พบหลักฐานว่างานที่กำหนดเวลาของบริการถูกลบ

journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding = งานที่กำหนดเวลาของบริการไม่ตรงกับข้อมูลการผูกการติดตั้งปัจจุบัน

journal.cli.host.windows.service.service.task.instance.changed.during.stop = อินสแตนซ์งานที่กำหนดเวลาของบริการเปลี่ยนไประหว่างหยุดทำงาน

journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles = อินสแตนซ์งานที่กำหนดเวลาของบริการเปลี่ยนไประหว่างเก็บแฮนเดิลแบบเนทีฟ

journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be = ไม่พบงานที่กำหนดเวลาของบริการและตรวจยืนยันการล้างตัวส่งต่อไม่ได้

journal.cli.host.windows.service.service.task.is.not.installed = ยังไม่ได้ติดตั้งงานที่กำหนดเวลาของบริการ

journal.cli.host.windows.service.stop.before.switching = หยุด journal ของคุณก่อนสลับไปยังโฟลเดอร์อื่น

journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you = หยุดแล้ว: การทำงานเบื้องหลังของ journal ของคุณจะเริ่มอีกครั้งเมื่อคุณลงชื่อเข้าใช้ครั้งถัดไป

journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you = หยุดแล้ว: การทำงานเบื้องหลังของ journal ของคุณจะยังปิดอยู่จนกว่าคุณจะเริ่มบริการหรือเปิดแอป journal

journal.cli.host.windows.service.supervisor.readiness.not.ready = ความพร้อมของตัวควบคุม: ยังไม่พร้อม

journal.cli.host.windows.service.supervisor.readiness.ready = ความพร้อมของตัวควบคุม: พร้อม

journal.cli.host.windows.service.switch.config.unreadable = อ่านการตั้งค่า journal ที่บันทึกไว้ไม่ได้: { $error }

journal.cli.host.windows.service.switch.folder.missing = ไม่พบโฟลเดอร์ journal นั้น

journal.cli.host.windows.service.switch.rollback.failed = ยืนยันไม่ได้ว่า journal ของคุณใช้โฟลเดอร์ไหน ({ $error })

journal.cli.host.windows.service.switch.folder.unwritable = windows ไม่ให้คุณบันทึกไฟล์ใน { $path } journal จึงทำงานที่นั่นไม่ได้ คุณยังใช้ journal ของคุณใน { $current } อยู่ ขอสิทธิ์บันทึกไฟล์ในโฟลเดอร์นั้น แล้วลองอีกครั้ง

journal.cli.host.windows.service.switch.returned.not.started = journal ใน { $target } ไม่เริ่มทำงาน คุณจึงกลับมาใช้ journal ใน { $previous } แต่ journal นั้นก็ไม่เริ่มทำงานเช่นกัน รอหนึ่งนาที แล้วเริ่ม journal ของคุณ

journal.cli.host.windows.service.switch.returned.running = journal ใน { $target } ไม่เริ่มทำงาน คุณจึงกลับมาใช้ journal ใน { $previous } และ journal นั้นกำลังทำงานอยู่

journal.cli.host.windows.service.switch.returned.stopped = journal ใน { $target } ไม่เริ่มทำงาน คุณจึงกลับมาใช้ journal ใน { $previous } ซึ่งยังหยุดอยู่เหมือนก่อนที่คุณจะสลับ

journal.cli.host.windows.service.switch.stayed = journal ของคุณยังตั้งไว้ที่ { $target } ถ้าต้องการกลับไปใช้ { $previous } ให้รอสักสองสามนาที แล้วลองสลับกลับอีกครั้ง

journal.cli.host.windows.service.switch.restart = journal ใน { $target } ยังไม่หยุดทำงาน รีสตาร์ทคอมพิวเตอร์ก่อนสลับโฟลเดอร์

journal.cli.host.windows.service.switch.check.folder = ยืนยันไม่ได้ว่าสลับจาก { $previous } ไปยัง { $target } แล้วหรือยัง ตรวจสอบว่าต้องการใช้โฟลเดอร์ไหน แล้วลองเลือกโฟลเดอร์นั้นอีกครั้ง ถ้าเลือกไม่ได้ ให้ติดต่อฝ่ายช่วยเหลือ
journal.cli.host.windows.service.switch.changed = การตั้งค่าโฟลเดอร์ของ journal ของคุณเปลี่ยนไประหว่างที่สลับโฟลเดอร์ ตรวจสอบว่าต้องการใช้โฟลเดอร์ไหนก่อนลองอีกครั้ง

journal.cli.host.windows.service.systemroot.is.unavailable = SystemRoot ใช้งานไม่ได้

journal.cli.host.windows.service.task = งานที่กำหนดเวลา: { $task }

journal.cli.host.windows.service.task.control.deadline.elapsed.before.spawn = พ้นกำหนดเวลาควบคุมงานก่อนเรียกใช้โปรเซส

journal.cli.host.windows.service.task.control.exchange.failed = แลกเปลี่ยนข้อมูลควบคุมงานไม่สำเร็จ: { $error }

journal.cli.host.windows.service.task.control.exchange.failed.worker.channel.closed = แลกเปลี่ยนข้อมูลควบคุมงานไม่สำเร็จ: ช่องทางของโปรเซสทำงานปิดแล้ว

journal.cli.host.windows.service.task.control.exchange.timed.out = หมดเวลาแลกเปลี่ยนข้อมูลควบคุมงาน

journal.cli.host.windows.service.task.control.input.exceeds.its.byte.limit = ข้อมูลเข้าของการควบคุมงานเกินขีดจำกัดไบต์

journal.cli.host.windows.service.task.control.output.exceeds.its.byte.limit = ข้อมูลออกของการควบคุมงานเกินขีดจำกัดไบต์

journal.cli.host.windows.service.task.control.spawn.failed = เรียกใช้โปรเซสควบคุมงานไม่สำเร็จ: { $error }

journal.cli.host.windows.service.task.control.stdio.missing = ไม่พบ stdio สำหรับการควบคุมงาน

journal.cli.host.windows.service.task.control.worker.exited = โปรเซสควบคุมงานสิ้นสุดแล้ว

journal.cli.host.windows.service.task.operation.returned.inconsistent.evidence = การดำเนินการกับงานส่งหลักฐานที่ไม่สอดคล้องกันกลับมา

journal.cli.host.windows.service.task.operation.returned.invalid.json = การดำเนินการกับงานส่ง { $literal_json } ที่ไม่ถูกต้องกลับมา

journal.cli.host.windows.service.task.profile.unconfirmed = ยืนยันโปรไฟล์งานที่กำหนดเวลาของบริการที่บันทึกไว้ไม่ได้

journal.cli.host.windows.service.task.request.is.not.a.json.object = คำขอเกี่ยวกับงานไม่ใช่ออบเจ็กต์ { $literal_json }

journal.cli.host.windows.service.task.xml.readback.missing = ไม่พบข้อมูล XML ของงานที่อ่านกลับมา

journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable = ใช้ตัวเรียกใช้งานหลัก solstone.exe ที่ติดตั้งไว้ไม่ได้

journal.cli.host.windows.service.the.registered.task.has.no.readable.definition = งานที่ลงทะเบียนไม่มีข้อกำหนดที่อ่านได้

journal.cli.host.windows.service.update.intent.record.is.invalid = รายการคำขออัปเดตไม่ถูกต้อง

journal.cli.host.windows.service.windows.run.key.was.not.opened = ไม่ได้เปิดคีย์ Run ของ { $literal_windows }

journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text = การดำเนินการของบริการ windows มีข้อความที่ไม่ใช่ Unicode

journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding = การดำเนินการของบริการ windows ไม่ตรงกับข้อมูลการผูกฉบับเต็มที่บันทึกไว้

journal.cli.host.windows.service.windows.service.binding.unavailable = ใช้ข้อมูลการผูกบริการ windows ไม่ได้

journal.cli.host.windows.service.windows.sign.in.resume.command.exceeds.the.run.key.limit = คำสั่งให้กลับมาทำงานเมื่อลงชื่อเข้าใช้ { $literal_windows } เกินขีดจำกัดของคีย์ Run หรือมีพาธที่ไม่ถูกต้อง

journal.cli.host.windows.service.windows.sign.in.resume.failed.windows.error = { $action } สำหรับการกลับมาทำงานเมื่อลงชื่อเข้าใช้ { $literal_windows } ไม่สำเร็จ (ข้อผิดพลาด { $literal_windows } { $code })

journal.cli.host.windows.service.windows.sign.in.resume.registry.readback.differed = ค่าที่อ่านกลับจากรีจิสทรีสำหรับการกลับมาทำงานเมื่อลงชื่อเข้าใช้ { $literal_windows } ไม่ตรงกัน

journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can = journal ของคุณไม่ได้รายงานว่าพร้อม จึงยืนยันการเริ่มไม่ได้ รัน `{ $command_solstone_journal_service } logs` เพื่อดูเหตุผล

journal.cli.host.windows.service.your.journal.is.ready = journal ของคุณพร้อมแล้ว

journal.cli.install.archive.binary = ไม่พบ { $binary_name } ในไฟล์เก็บถาวร

journal.cli.install.archive.digest = ค่า { $algorithm } ไม่ตรงกัน: คาดไว้ { $expected } ได้รับ { $actual }

journal.cli.install.archive.download = ดาวน์โหลดไม่สำเร็จ: { $message }

journal.cli.install.archive.host = ปฏิเสธโฮสต์ดาวน์โหลด: { $host }

journal.cli.install.archive.origin = ใช้ต้นทางดาวน์โหลดที่ { $host } ไม่ได้: { $message }

journal.cli.install.archive.path = รายการในไฟล์เก็บถาวรชี้ออกนอกปลายทาง: { $path }

journal.cli.install.archive.redirect = จำนวนครั้งที่เปลี่ยนเส้นทางการดาวน์โหลดเกินขีดจำกัด: { $limit }

journal.cli.install.archive.scheme = ปฏิเสธสคีมการดาวน์โหลดสำหรับ { $host }: { $scheme }

journal.cli.install.archive.size = { $quantity ->
   *[other] ขนาดดาวน์โหลดไม่ตรงกัน: คาดไว้ { $expected } ไบต์ ได้รับ { $actual }
}

journal.cli.install.archive.userinfo = ส่วน authority ของ URL ดาวน์โหลดต้องไม่มี userinfo: { $authority }

journal.cli.install.backend.metal = หากระบุแบ็กเอนด์ ต้องใช้ "metal"

journal.cli.install.backend.unavailable = ใช้แบ็กเอนด์บนเครื่องที่ร้องขอบนแพลตฟอร์มนี้ไม่ได้

journal.cli.install.component.packaged = ข้อบกพร่องของบิลด์: ส่วนประกอบนี้มาพร้อมแพ็กเกจ การลองอีกครั้งจะไม่ช่วย

journal.cli.install.component.unfetched = ข้อบกพร่องของบิลด์: บิลด์นี้ไม่ได้ดาวน์โหลดส่วนประกอบนี้ การลองอีกครั้งจะไม่ช่วย

journal.cli.install.coreml.asset.digest = ค่าแฮชของไฟล์ทรัพยากร parakeet { $coreml } ที่ { $file } ไม่ตรงกัน: คาดไว้ { $expected } พบ { $found }

journal.cli.install.coreml.asset.incomplete = ไฟล์ทรัพยากรโมเดลเสียงพูดไม่สมบูรณ์

journal.cli.install.coreml.asset.missing = ไม่พบไฟล์ทรัพยากร parakeet { $coreml }: { $file }; ติดตั้งด้วย: { $install_command }

journal.cli.install.coreml.asset.read = อ่าน { $file } ไม่สำเร็จ: { $error }

journal.cli.install.coreml.asset.size = ขนาดไฟล์ทรัพยากร parakeet { $coreml } ที่ { $file } ไม่ตรงกัน: คาดไว้ { $expected } พบ { $found }

journal.cli.install.coreml.attempt.changed = การลองติดตั้งระบบเสียงพูดเปลี่ยนไป

journal.cli.install.coreml.cache.directory = ไดเรกทอรีแคชที่ระบุในตัวบ่งชี้ความพร้อมของ parakeet { $coreml } ({ $installed }) ไม่ตรงกับที่ตั้งค่าไว้ ({ $configured })

journal.cli.install.coreml.catalog.conflict = แถวแค็ตตาล็อก { $artifact } มีเวอร์ชันที่ขัดแย้งกัน

journal.cli.install.coreml.catalog.empty = ไม่พบแถวแค็ตตาล็อก { $artifact }

journal.cli.install.coreml.catalog.mismatch = เวอร์ชันแค็ตตาล็อก parakeet { $coreml } ไม่ตรงกัน: พบ { $found } คาดไว้ { $expected }

journal.cli.install.coreml.platform = รองรับ parakeet { $coreml } บน { $host } เท่านั้น ใช้บน { $os_name }/{ $arch } ไม่ได้

journal.cli.install.coreml.publication.lock = ล็อกเพื่อเผยแพร่ไม่สำเร็จ: { $error }

journal.cli.install.coreml.publish.restore = { $error }; กู้คืนไม่สำเร็จ: { $restore }

journal.cli.install.coreml.sentinel.not.ready = ตัวบ่งชี้ความพร้อมของ parakeet { $coreml } ยังไม่พร้อม: { $path }; ติดตั้งด้วย: { $install_command }

journal.cli.install.coreml.sentinel.removed = ตัวบ่งชี้ความพร้อมเดิมถูกนำออกก่อนเผยแพร่

journal.cli.install.cuda.integrity = รันไทม์ cuda ไม่ผ่านการตรวจสอบความสมบูรณ์

journal.cli.install.disk.insufficient = พื้นที่ไม่พอให้ดาวน์โหลดโมเดลจนเสร็จ

journal.cli.install.fingerprint.artifact = ไม่มี { $field }

journal.cli.install.fingerprint.backend = ไม่มีแบ็กเอนด์

journal.cli.install.fingerprint.missing = ไม่มีลายนิ้วมือของการลองติดตั้ง

journal.cli.install.fingerprint.runtime = ไม่มีคีย์ไฟล์ประกอบรันไทม์

journal.cli.install.fit.artifact.local = ไฟล์ประกอบของผู้ให้บริการ local

journal.cli.install.fit.artifact.parakeet = โมเดลเสียงพูด parakeet.cpp

journal.cli.install.fit.artifact.rfdetr = ไฟล์ประกอบ rf-detr.cpp

journal.cli.install.fit.check.disk = ดิสก์

journal.cli.install.fit.check.gpu = gpu

journal.cli.install.fit.check.platform = แพลตฟอร์ม

journal.cli.install.fit.check.ram = ram

journal.cli.install.fit.disk.insufficient = พื้นที่ดิสก์ไม่พอสำหรับ { $requirement } (ต้องการ { $required } GB มีว่าง { $available } GB)

journal.cli.install.fit.disk.insufficient.named = พื้นที่ดิสก์ไม่พอสำหรับ { $requirement } (ต้องการ { $required } GB มีว่าง { $available } GB): { $known }

journal.cli.install.fit.disk.insufficient.named.unknown = พื้นที่ดิสก์ไม่พอสำหรับ { $requirement } (ต้องการ { $required } GB มีว่าง { $available } GB): { $known }; ไม่ทราบขนาดดาวน์โหลดของ { $unknown }

journal.cli.install.fit.disk.insufficient.unknown = พื้นที่ดิสก์ไม่พอสำหรับ { $requirement } (ต้องการ { $required } GB มีว่าง { $available } GB); ไม่ทราบขนาดดาวน์โหลดของ { $unknown }

journal.cli.install.fit.disk.item.cuda.tarball = ไฟล์เก็บถาวร llama-server สำหรับ CUDA

journal.cli.install.fit.disk.item.gguf.model = โมเดล GGUF

journal.cli.install.fit.disk.item.llama.tarball = ไฟล์เก็บถาวร llama-server

journal.cli.install.fit.disk.item.mlx.model = โมเดล MLX

journal.cli.install.fit.disk.item.mmproj = mmproj

journal.cli.install.fit.disk.item.parakeet.model = โมเดล GGUF ของ parakeet

journal.cli.install.fit.disk.item.rfdetr.cli = ไฟล์ไบนารี CLI ของ rf-detr

journal.cli.install.fit.disk.item.rfdetr.model = โมเดล GGUF ของ rf-detr

journal.cli.install.fit.disk.ok = มีพื้นที่ว่าง { $available } GB สำหรับ { $requirement } ที่ต้องใช้ { $required } GB

journal.cli.install.fit.disk.ok.unknown = มีพื้นที่ว่าง { $available } GB; { $requirement } ต้องใช้ { $required } GB; ไม่ทราบขนาดดาวน์โหลดของ { $unknown }

journal.cli.install.fit.disk.overflow = ค่าพื้นที่ว่างบนดิสก์เกินช่วงที่รองรับ

journal.cli.install.fit.disk.requirement.bundled = การติดตั้งไฟล์ทรัพยากรที่มาพร้อมกัน

journal.cli.install.fit.disk.requirement.downloads = รายการดาวน์โหลดที่ทราบขนาด

journal.cli.install.fit.disk.unavailable = ตรวจสอบพื้นที่ดิสก์ว่างที่ { $path } ไม่ได้: { $error }

journal.cli.install.fit.disk.unavailable.unknown = ตรวจสอบพื้นที่ดิสก์ว่างที่ { $path } ไม่ได้: { $error }; ไม่ทราบขนาดดาวน์โหลดของ { $unknown }

journal.cli.install.fit.disk.unsupported = แพลตฟอร์มนี้ไม่รองรับการตรวจสอบพื้นที่ดิสก์

journal.cli.install.fit.gpu.cuda.memory.unknown = แบ็กเอนด์ที่เลือกคือ { $backend }: { $reason }; ไม่ทราบหน่วยความจำ GPU

journal.cli.install.fit.gpu.cuda.ok = เลือกแบ็กเอนด์ CUDA แล้ว: { $reason }

journal.cli.install.fit.gpu.cuda.ok.cpu = เลือกแบ็กเอนด์ CUDA แล้ว: { $reason }; บนเครื่องนี้โมเดลทำงานบน GPU ของคุณ ส่วนการถอดเสียงทำงานบน CPU

journal.cli.install.fit.gpu.cuda.ok.unified = เลือกแบ็กเอนด์ CUDA แล้ว: { $reason }; การจัดระดับ GPU ใช้ค่าหน่วยความจำ MemAvailable ของระบบ

journal.cli.install.fit.gpu.cuda.ok.unified.cpu = เลือกแบ็กเอนด์ CUDA แล้ว: { $reason }; การจัดระดับ GPU ใช้ค่าหน่วยความจำ MemAvailable ของระบบ บนเครื่องนี้โมเดลทำงานบน GPU ของคุณ ส่วนการถอดเสียงทำงานบน CPU

journal.cli.install.fit.gpu.cuda.probe.unavailable = ใช้การตรวจสอบ NVIDIA GPU ไม่ได้; แบ็กเอนด์ที่เลือกคือ { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar = GPU { $name } มี { $available } GB โมเดลบนเครื่องที่มาพร้อมกันต้องใช้อย่างน้อย 6 GB; แบ็กเอนด์ที่เลือกคือ { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar.cpu = GPU { $name } มี { $available } GB โมเดลบนเครื่องที่มาพร้อมกันต้องใช้อย่างน้อย 6 GB; แบ็กเอนด์ที่เลือกคือ { $backend }: { $reason }; บนเครื่องนี้โมเดลทำงานบน GPU ของคุณ ส่วนการถอดเสียงทำงานบน CPU

journal.cli.install.fit.gpu.vulkan.eligible = เลือก Vulkan GPU แล้ว: { $name }; แบ็กเอนด์ที่เลือกคือ { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.eligible.cpu = เลือก Vulkan GPU แล้ว: { $name }; แบ็กเอนด์ที่เลือกคือ { $backend }: { $reason }; บนเครื่องนี้โมเดลทำงานบน GPU ของคุณ ส่วนการถอดเสียงทำงานบน CPU

journal.cli.install.fit.gpu.vulkan.memory.unknown = อ่านหน่วยความจำ GPU ไม่ได้; แบ็กเอนด์ที่เลือกคือ { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.no.hardware = ไม่ได้เลือก Vulkan GPU ที่เป็นฮาร์ดแวร์; แบ็กเอนด์ที่เลือกคือ { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.probe.incomplete = การตรวจสอบ Vulkan GPU ไม่เสร็จ; แบ็กเอนด์ที่เลือกคือ { $backend }: { $reason }

journal.cli.install.fit.header = ตรวจความเข้ากันได้ของ { $artifact }: { $overall }

journal.cli.install.fit.platform.embedded.blocked = แอป journal ไม่มีรันไทม์บนเครื่องนี้ให้ใช้

journal.cli.install.fit.platform.embedded.ok = รันไทม์บนเครื่องมาพร้อมแอป journal

journal.cli.install.fit.platform.llama.blocked = ไม่มีไฟล์ประกอบ llama-server ที่ตรึงเวอร์ชันไว้สำหรับแพลตฟอร์ม { $key }

journal.cli.install.fit.platform.llama.ok = มีไฟล์ประกอบ llama-server ที่ตรึงเวอร์ชันไว้สำหรับ { $key }

journal.cli.install.fit.platform.mlx.blocked = MLX ต้องใช้ macos บน Apple silicon แต่ได้รับ { $os }/{ $arch }

journal.cli.install.fit.platform.mlx.ok = รันไทม์ MLX มาพร้อม journal

journal.cli.install.fit.platform.parakeet.ok = มีโมเดลเสียงพูด parakeet.cpp ที่ตรึงเวอร์ชันไว้สำหรับ { $key }

journal.cli.install.fit.platform.rfdetr.blocked = rf-detr.cpp ต้องใช้ darwin/arm64, linux/x86_64 หรือ linux/arm64 แต่ได้รับ { $os }/{ $arch }

journal.cli.install.fit.platform.rfdetr.ok = มีไฟล์ประกอบ rf-detr.cpp ที่ตรึงเวอร์ชันไว้สำหรับ { $key }

journal.cli.install.fit.platform.rfdetr.windows.ok = รองรับชุดไฟล์ประกอบแพ็กเกจ rf-detr.cpp ที่ลงลายเซ็นสำหรับ { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.blocked = llama-server ต้องใช้สถาปัตยกรรม windows ที่รองรับ แต่ได้รับ { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.ok = รองรับชุดไฟล์ประกอบแพ็กเกจ llama-server ที่ลงลายเซ็นสำหรับ windows/{ $arch }

journal.cli.install.fit.ram.insufficient = RAM ไม่พอสำหรับ { $model } (ต้องมีว่าง { $required } GB แต่มีว่าง { $available } GB)

journal.cli.install.fit.ram.ok = หน่วยความจำว่าง { $available } GB ตรงตามข้อกำหนด { $required } GB สำหรับ { $model }

journal.cli.install.fit.ram.unknown = ตรวจสอบหน่วยความจำว่างสำหรับ { $model } ไม่ได้

journal.cli.install.fit.row = [{ $severity }] { $name }: { $detail }

journal.cli.install.fit.severity.blocked = ถูกบล็อก

journal.cli.install.fit.severity.ok = ok

journal.cli.install.fit.severity.unknown = ไม่ทราบ

journal.cli.install.fit.severity.warning = คำเตือน

journal.cli.install.hardware.apple.memory = การคิดบนเครื่องต้องใช้หน่วยความจำอย่างน้อย { $minimum }

journal.cli.install.hardware.memory.minimum = { $available_bytes ->
   *[other] { $vram } บนอุปกรณ์ต่ำกว่าเกณฑ์ขั้นต่ำ { $minimum }: { $available_bytes } ไบต์
}

journal.cli.install.hardware.memory.unknown = การตรวจสอบ { $vulkan } ไม่รายงานหน่วยความจำ

journal.cli.install.hardware.no.hardware = ไม่พบ GPU { $vulkan } ที่เป็นฮาร์ดแวร์

journal.cli.install.hardware.probe.required = ต้องมีผลตรวจ GPU { $vulkan } บน Windows

journal.cli.install.lease.held = มีการล็อกการติดตั้ง { $provider } อยู่

journal.cli.install.lease.regular = ล็อกการติดตั้งไม่ใช่ไฟล์ปกติ

journal.cli.install.member.cuda.arch = ไม่รองรับสถาปัตยกรรม cuda { $arch }

journal.cli.install.member.cuda.arch.key = ไม่รองรับคีย์สถาปัตยกรรม cuda { $artifact_key }

journal.cli.install.member.cuda.missing = ไม่พบไฟล์ cuda ที่จำเป็น: { $name }

journal.cli.install.member.cuda.regular = ไฟล์ cuda ที่จำเป็นไม่ใช่ไฟล์ปกติ: { $name }

journal.cli.install.member.link.broken = มีลิงก์เสียในสายลิงก์ของ { $name }

journal.cli.install.member.link.cycle = พบลิงก์วนซ้ำสำหรับ { $name }

journal.cli.install.member.link.missing = ไม่พบรายการลิงก์ที่จำเป็น: { $name }

journal.cli.install.member.link.read = อ่านลิงก์ { $name } ไม่ได้: { $error }

journal.cli.install.member.link.regular = ลิงก์ { $name } ไม่ได้ชี้ไปยังไฟล์ปกติ

journal.cli.install.member.link.target = ปลายทางของลิงก์ { $name } ไม่ตรงกัน: คาดไว้ { $target } ได้รับ { $found }

journal.cli.install.member.link.type = รายการลิงก์ที่จำเป็นไม่ใช่ลิงก์สัญลักษณ์: { $name }

journal.cli.install.member.link.unreadable = อ่านลิงก์ในสายลิงก์ของ { $name } ไม่ได้

journal.cli.install.member.regular.missing = ไม่พบไฟล์ปกติที่จำเป็น: { $name }

journal.cli.install.member.regular.type = รายการที่ต้องเป็นไฟล์ปกติไม่ใช่ไฟล์ปกติ: { $name }

journal.cli.install.metal.platform = ไม่รองรับการอนุมานบนเครื่องด้วย { $metal } บน { $key }

journal.cli.install.mlx.digest.read = { $function } สำหรับ { $file } ไม่สำเร็จ: { $error }

journal.cli.install.mlx.directory.explicit = ไม่มีไดเรกทอรีโมเดล { $mlx } ที่ระบุโดยตรง: { $path }

journal.cli.install.mlx.directory.invalid = พาธไดเรกทอรีโมเดลไม่ใช่ไดเรกทอรี: { $path }

journal.cli.install.mlx.directory.override = ไม่พบ { $env }: { $path }

journal.cli.install.mlx.directory.read = อ่านไดเรกทอรีโมเดลไม่ได้: { $error }

journal.cli.install.mlx.directory.unset = ไม่ได้ตั้งค่า { $env } หรือค่าไม่ใช่ไดเรกทอรี

journal.cli.install.mlx.entry.read = อ่านรายการไม่สำเร็จ: { $error }

journal.cli.install.mlx.file.digest = sha256 ของ { $file } ไม่ตรงกัน: คาดไว้ { $expected } ได้รับ { $actual }

journal.cli.install.mlx.file.missing = ไม่พบไฟล์ที่จำเป็น: { $file }

journal.cli.install.mlx.file.regular = ไม่ใช่ไฟล์ปกติ: { $file }

journal.cli.install.mlx.file.size = ขนาดของ { $file } ไม่ตรงกัน: คาดไว้ { $expected } ได้รับ { $actual }

journal.cli.install.mlx.helper.explicit = โปรแกรมช่วย { $mlx } ที่ระบุโดยตรงไม่ถูกต้องหรือขาด { $library }: { $path }

journal.cli.install.mlx.helper.invalid = ไฟล์ไบนารีของโปรแกรมช่วยไม่ถูกต้อง: { $path }

journal.cli.install.mlx.helper.missing = ไม่พบไฟล์ปฏิบัติการ { $helper } พร้อมชุดทรัพยากร { $library }

journal.cli.install.mlx.helper.override = { $env } ไม่ถูกต้องหรือขาด { $library }: { $path }

journal.cli.install.mlx.input.extra = ข้อมูลเข้าโมเดลเพิ่มเติมที่ไม่ได้ตรวจยืนยัน: { $file }

journal.cli.install.mlx.metadata.read = อ่านข้อมูลกำกับของ { $file } ไม่ได้: { $error }

journal.cli.install.mlx.override.failed = ตรวจยืนยันค่าที่ใช้แทนของ { $mlx } ไม่สำเร็จ

journal.cli.install.mlx.pins.empty = รายการตรึงเวอร์ชันว่างเปล่า

journal.cli.install.mlx.pins.missing = ไม่ได้ระบุรายการตรึงเวอร์ชัน

journal.cli.install.mlx.platform = { $mlx } ต้องใช้ { $os }

journal.cli.install.mlx.type.read = อ่านชนิดไฟล์ไม่สำเร็จ: { $error }

journal.cli.install.pdfium.windows.executable.location = ไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่ได้อยู่ในไดเรกทอรี bin ของแพ็กเกจ: { $path }

journal.cli.install.pdfium.windows.executable.parent = ไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่มีไดเรกทอรีที่เก็บไฟล์: { $path }

journal.cli.install.pdfium.windows.executable.read = ระบุไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่ได้: { $error }

journal.cli.install.pdfium.windows.package.root = ไดเรกทอรี bin ของแพ็กเกจไม่มีไดเรกทอรีรากของแพ็กเกจ: { $path }

journal.cli.install.pdfium.windows.payload.refuses = ชุดไฟล์ประกอบของแอป PDF ที่ลงลายเซ็นปฏิเสธ { $member }: { $error }

journal.cli.install.pdfium.windows.payload.verify = ตรวจยืนยันชุดไฟล์ประกอบของแอป PDF ที่ลงลายเซ็นไม่ได้: { $error }

journal.cli.install.pdfium.windows.runtime = การตรวจยืนยันแพ็กเกจ PDF สำหรับ Windows ต้องใช้รันไทม์ Windows

journal.cli.install.pin.missing = ไม่มีรายการตรึงเวอร์ชันสำหรับ { $key }

journal.cli.install.registry.artifact.ambiguous = แค็ตตาล็อกมีไฟล์ประกอบ { $unit } ที่ตรงกันหลายรายการ

journal.cli.install.registry.artifact.missing = แค็ตตาล็อกไม่มีไฟล์ประกอบ { $unit } ที่ตรงกัน

journal.cli.install.registry.platform = แค็ตตาล็อกไม่มีการจับคู่แพลตฟอร์มสำหรับ { $key }

journal.cli.install.rfdetr.asset.missing = ไม่พบไฟล์ทรัพยากร rf-detr: { $label }

journal.cli.install.rfdetr.binary.missing = ไฟล์เก็บถาวรที่แตกออกมาไม่มี { $binary }

journal.cli.install.rfdetr.bundled.missing = ไม่พบไฟล์ทรัพยากร rf-detr ที่มาพร้อมกัน: { $filename }; ติดตั้งแพ็กเกจ journal ใหม่

journal.cli.install.rfdetr.contract.missing = ไม่พบข้อกำหนดการส่งมอบ rf-detr ที่คอมไพล์ไว้

journal.cli.install.rfdetr.contract.slot = ช่อง { $actual } ในข้อกำหนดการส่งมอบ rf-detr ที่คอมไพล์ไว้ไม่ตรงกับ { $expected }

journal.cli.install.rfdetr.member.mismatch = รายการไฟล์ไบนารี rf-detr { $actual } ไม่ตรงกับ { $expected }

journal.cli.install.rfdetr.member.outside = ไฟล์ไบนารี rf-detr อยู่นอกรากที่ใช้แตกไฟล์: { $error }

journal.cli.install.rfdetr.probe.failed = ตรวจสอบเอนจิน rf-detr ไม่สำเร็จ: { $result }

journal.cli.install.rfdetr.sha256.mismatch = sha256 ของ { $label } ไม่ตรงกัน

journal.cli.install.rfdetr.sidecar.invalid = ไฟล์กำกับ rf-detr ไม่ถูกต้อง: { $path }: { $error }

journal.cli.install.rfdetr.sidecar.mismatch = ไฟล์กำกับ rf-detr ไม่ตรงกับไฟล์ประกอบที่ตรึงเวอร์ชันไว้

journal.cli.install.rfdetr.sidecar.missing = ไม่พบไฟล์กำกับ rf-detr: { $path }

journal.cli.install.rfdetr.size.mismatch = ขนาดของ { $label } ไม่ตรงกัน: คาดไว้ { $expected } ได้รับ { $actual }

journal.cli.install.rfdetr.windows.detect.failed = rfdetr-cli detect ทำงานไม่สำเร็จ

journal.cli.install.rfdetr.windows.executable.location = ไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่ได้อยู่ในไดเรกทอรี bin ของแพ็กเกจ: { $path }

journal.cli.install.rfdetr.windows.executable.parent = ไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่มีไดเรกทอรีที่เก็บไฟล์

journal.cli.install.rfdetr.windows.executable.read = ระบุไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่ได้: { $error }

journal.cli.install.rfdetr.windows.package.root = หาไดเรกทอรีรากของแพ็กเกจจากไดเรกทอรี bin ไม่ได้

journal.cli.install.rfdetr.windows.result.limit = ผลลัพธ์ RF-DETR เกินขีดจำกัดไบต์

journal.cli.install.rfdetr.windows.runtime = การตรวจยืนยันแพ็กเกจ RF-DETR สำหรับ Windows ต้องใช้รันไทม์ Windows

journal.cli.install.rfdetr.windows.verify.failed = ตรวจยืนยันแพ็กเกจ RF-DETR สำหรับ Windows ไม่สำเร็จ: { $error }

journal.cli.install.runtime.unavailable = แอป journal ไม่มีรันไทม์บนเครื่องนี้ให้ใช้

journal.cli.install.speech.platform = ไม่รองรับ { $program } บน { $os_name }/{ $arch }

journal.cli.install.staging.binary.parent = ไฟล์ไบนารีไม่มีไดเรกทอรีแม่

journal.cli.install.staging.bundle.occupied = ปลายทางของบันเดิลมีอยู่แล้ว: { $path }

journal.cli.install.staging.target.name = ปลายทางไม่มีชื่อไฟล์

journal.cli.install.staging.target.parent = ปลายทางไม่มีไดเรกทอรีแม่

journal.cli.install.status.conflict.different.attempt.while.install.in.flight = สถานะการติดตั้งขัดแย้งกัน: พบการลองติดตั้งคนละครั้งขณะที่กำลังติดตั้งอยู่

journal.cli.install.status.conflict.illegal.install.status.transition = สถานะการติดตั้งขัดแย้งกัน: ไม่อนุญาตให้เปลี่ยนสถานะการติดตั้งเช่นนี้

journal.cli.install.status.conflict.install.attempt.id.changed = สถานะการติดตั้งขัดแย้งกัน: ID การลองติดตั้งเปลี่ยนไป

journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight = สถานะการติดตั้งขัดแย้งกัน: การลองติดตั้งไม่ได้ดำเนินอยู่แล้ว

journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for = สถานะการติดตั้งขัดแย้งกัน: เพิ่มความคืบหน้าได้เฉพาะสถานะที่กำลังติดตั้ง

journal.cli.install.status.conflict.install.target.fingerprint.changed = สถานะการติดตั้งขัดแย้งกัน: ลายนิ้วมือของปลายทางการติดตั้งเปลี่ยนไป

journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match = สถานะการติดตั้งขัดแย้งกัน: ID การลองติดตั้งที่ถูกขัดจังหวะไม่ตรงกัน

journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match = สถานะการติดตั้งขัดแย้งกัน: ลายนิ้วมือของปลายทางที่ถูกขัดจังหวะไม่ตรงกัน

journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id = สถานะการติดตั้งขัดแย้งกัน: การลองติดตั้งใหม่ที่กำลังดำเนินอยู่ใช้ ID เดิมซ้ำ

journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id = สถานะการติดตั้งขัดแย้งกัน: สถานะที่ไม่ใช่ idle ต้องมี ID การลองติดตั้ง

journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted = สถานะการติดตั้งขัดแย้งกัน: ขัดจังหวะได้เฉพาะการติดตั้งที่กำลังดำเนินอยู่

journal.cli.install.status.conflict.stale.install.status.revision = สถานะการติดตั้งขัดแย้งกัน: ฉบับของสถานะการติดตั้งล้าสมัย

journal.cli.install.status.interrupted = การดาวน์โหลดถูกขัดจังหวะ

journal.cli.install.status.lock = ข้อผิดพลาดในการล็อกสถานะ: { $error }

journal.cli.install.status.malformed.file = สถานะการติดตั้งมีรูปแบบผิด: { $path }

journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in = สถานะการติดตั้งมีรูปแบบผิด: สถานะแรกของการลองติดตั้งต้องเป็นกำลังดำเนินการ

journal.cli.install.status.malformed.invalid.provider = สถานะการติดตั้งมีรูปแบบผิด: สถานะของ { $provider } ไม่ถูกต้อง

journal.cli.install.status.malformed.owner.must.be.an.object.or.null = สถานะการติดตั้งมีรูปแบบผิด: owner ต้องเป็นออบเจ็กต์หรือ null

journal.cli.install.status.malformed.providers = สถานะการติดตั้งมีรูปแบบผิด: สถานะการติดตั้งผู้ให้บริการต้องเป็นค่าใดค่าหนึ่งต่อไปนี้: [{ $listed }]

journal.cli.install.status.malformed.state = สถานะการติดตั้งมีรูปแบบผิด: ไม่รู้จักสถานะ { $state }

journal.cli.install.terminal.write = ติดตั้งแบบเนทีฟไม่สำเร็จและเขียนสถานะไม่ได้

journal.cli.install.windows.digest.absent = ไฟล์รายการชุดไฟล์ประกอบที่ลงลายเซ็นไม่ได้ระบุค่าแฮชของ { $path }

journal.cli.install.windows.executable.location = ไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่ได้อยู่ในไดเรกทอรี bin ของแพ็กเกจ: { $path }

journal.cli.install.windows.executable.parent = ไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่มีไดเรกทอรีที่เก็บไฟล์

journal.cli.install.windows.executable.read = ระบุไฟล์ปฏิบัติการของ journal ที่กำลังทำงานไม่ได้: { $error }

journal.cli.install.windows.package.root = หาไดเรกทอรีรากของแพ็กเกจจากไดเรกทอรี bin ไม่ได้

journal.cli.install.windows.package.runtime = การตรวจยืนยันแพ็กเกจการคิดบนเครื่องสำหรับ Windows ต้องใช้รันไทม์ Windows

journal.cli.install.windows.payload.bytes = ขนาดไบต์ไม่ตรง{ $line_break }  { $detail }

journal.cli.install.windows.payload.case.collision = พาธซ้ำกันเมื่อไม่แยกตัวพิมพ์เล็ก-ใหญ่{ $line_break }  { $detail }

journal.cli.install.windows.payload.digest = ค่าแฮชไม่ตรง{ $line_break }  { $detail }

journal.cli.install.windows.payload.empty = รายการไฟล์ว่างเปล่า{ $line_break }  { $detail }

journal.cli.install.windows.payload.lock.digest = ค่าแฮช cargo-lock-sha256 ไม่ถูกต้อง{ $line_break }  { $detail }

journal.cli.install.windows.payload.manifest = ข้อผิดพลาดไฟล์รายการแพ็กเกจ{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing = ไม่พบไฟล์หรือรายการแพ็กเกจ{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing.member = ไม่พบไฟล์ที่ระบุในแพ็กเกจ{ $line_break }  { $detail }

journal.cli.install.windows.payload.not.regular = พาธไม่ใช่ไฟล์ทั่วไป{ $line_break }  { $detail }

journal.cli.install.windows.payload.reparse.or.symlink = reparse point หรือซิมลิงก์{ $line_break }  { $detail }

journal.cli.install.windows.payload.schema = ไม่รองรับสคีมาของรายการแพ็กเกจ{ $line_break }  { $detail }

journal.cli.install.windows.payload.signature = ยืนยันลายเซ็นไม่สำเร็จ{ $line_break }  { $detail }

journal.cli.install.windows.payload.source.commit = คอมมิตต้นทางไม่ถูกต้อง{ $line_break }  { $detail }

journal.cli.install.windows.payload.target = เป้าหมายของรายการแพ็กเกจไม่ตรงกัน{ $line_break }  { $detail }

journal.cli.install.windows.payload.unexpected.member = พบไฟล์ที่ไม่คาดไว้ในแพ็กเกจ{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsafe.path = ปฏิเสธพาธที่ไม่ปลอดภัย{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsorted.or.duplicate = รายการไม่เรียงลำดับหรือซ้ำกัน{ $line_break }  { $detail }

journal.cli.install.windows.platform = ไม่รองรับแพลตฟอร์ม Windows: { $key }

journal.cli.install.windows.target.different = เป้าหมายของชุดไฟล์ประกอบที่ลงลายเซ็นต่างจาก { $key }

journal.cli.install.windows.target.unsupported = ไม่รองรับเป้าหมายของชุดไฟล์ประกอบที่ลงลายเซ็น

journal.cli.path.create = สร้างไดเรกทอรี journal ไม่ได้ ({ $source }): { $path }: { $error }

journal.cli.path.home = journal-path ไม่สำเร็จ: ระบุโฮมไดเรกทอรีไม่ได้

journal.cli.path.utf8 = journal-path ไม่สำเร็จ: การกำหนดค่าไม่ใช่ { $encoding } ที่ถูกต้อง

journal.cli.host.mcp.permission.set.help.tiles = { $spaces_2 }{ $opt_preset }{ $spaces_5 }ใช้ { $val_everyday } หรือ { $val_everything } (รวมไทล์เมื่อพร้อมใช้งาน){ $line_break }{ $spaces_2 }{ $opt_tiles }{ $spaces_13 }อนุญาตให้อ่านไฟล์ไทล์และแนะนำไทล์ (ปิดอยู่เว้นแต่จะระบุ { $flag_preset } หรือ { $opt_tiles }; การใช้ { $sub_set } ทุกครั้งจะแทนที่สิทธิ์ที่มีอยู่){ $line_break }{ $spaces_2 }{ $opt_no_tiles }{ $spaces_10 }ปิดไทล์เมื่อใช้ { $flag_preset } หรือ { $flag_category } (ใช้ { $sub_clear } เพื่อลบสิทธิ์ทั้งหมด){ $line_break }

journal.cli.host.mcp.permission.set.tiles.only = กำหนดสิทธิ์ไทล์ { $literal_mcp } ให้การเชื่อมต่อ { $connection } แล้ว

journal.cli.host.mcp.permission.tiles.on = ไทล์: เปิด (อ่านและแนะนำ)

journal.cli.host.mcp.permission.tiles.off = ไทล์: ปิด

journal.cli.host.mcp.permission.tiles.unreadable = ไทล์: อ่านไม่ได้ (ถือว่าปิดอยู่)

journal.cli.host.mcp.permission.list.tiles.on = ไทล์: เปิด

journal.cli.host.mcp.permission.list.tiles.off = ไทล์: ปิด

journal.cli.host.mcp.permission.list.tiles.unreadable = ไทล์: อ่านไม่ได้

journal.cli.host.mcp.permission.list.tiles.only = { $connection }{ $tab }ไทล์: เปิด (อ่านและแนะนำ)

journal.cli.host.mcp.permission.list.tiles.only.unreadable = { $connection }{ $tab }ไทล์: อ่านไม่ได้

journal.cli.host.mcp.permission.set.tiles.unavailable = { $command_solstone_journal_mcp_permission_set }: บิลด์นี้ไม่ได้คอมไพล์สิทธิ์ไทล์ไว้

journal.cli.host.mcp.permission.set.preset.invalid = { $command_solstone_journal_mcp_permission_set }: เลือกค่าที่ตั้งไว้ล่วงหน้าจาก { $values }

journal.cli.host.mcp.permission.set.preset.conflict = { $command_solstone_journal_mcp_permission_set }: ไม่สามารถใช้ { $flag_preset } ร่วมกับ { $flag_category } หรือ { $flag_places_precision } ได้

journal.cli.host.mcp.permission.set.facet.requires.category = { $command_solstone_journal_mcp_permission_set }: { $flag_facet } ต้องใช้ { $flag_preset } หรือ { $flag_category } อย่างน้อย 1 ครั้ง

journal.cli.host.parser.mcp.permission.set.tiles.conflict = { $command }: ข้อผิดพลาด: ไม่สามารถใช้ { $flag_tiles } ร่วมกับ { $flag_no_tiles } ได้

journal.cli.host.parser.mcp.permission.set.notiles.alone = { $command }: ข้อผิดพลาด: { $flag_no_tiles } ต้องใช้ { $flag_preset } หรือ { $flag_category } อย่างน้อย 1 ครั้ง ใช้ { $sub_clear } เพื่อลบสิทธิ์ทั้งหมด

journal.cli.host.parser.mcp.permission.set.choice.required = { $command }: ข้อผิดพลาด: ระบุ { $flag_preset }, { $flag_category } อย่างน้อย 1 ครั้ง หรือ { $flag_tiles }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset = { $command }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์หลัง { $flag }

journal.cli.host.parser.mcp.permission.set.preset.nonempty = { $command }: ข้อผิดพลาด: ค่าที่ตั้งไว้ล่วงหน้าต้องเป็น { $term } ที่ถูกต้องและไม่ว่าง

journal.cli.host.parser.mcp.permission.set.preset.repeated = { $command }: ข้อผิดพลาด: ระบุ { $flag } ได้เพียง 1 ครั้ง
journal.cli.doctor.task.pace.retry.wait = การคิดไม่สำเร็จหลายครั้ง journal ของคุณกำลังรออีกไม่กี่นาทีก่อนลองอีกครั้ง
