journal.cli.journal.archive.argument = พบอาร์กิวเมนต์ที่ไม่คาดไว้

journal.cli.journal.archive.day.exclusive = ใช้ { $day_flag } ร่วมกับ { $from_flag } หรือ { $to_flag } ไม่ได้

journal.cli.journal.archive.day.invalid = { $token_day } ต้องเป็นวันที่จริงในรูปแบบ { $token_yyyymmdd }

journal.cli.journal.archive.day.required = { $day_flag } ต้องระบุ { $token_yyyymmdd }

journal.cli.journal.archive.encode.finish.body = ปิดส่วนข้อมูลของไฟล์เก็บถาวร: { $detail }

journal.cli.journal.archive.encode.finish.finalize = ปิดไฟล์เก็บถาวรขั้นสุดท้าย: { $detail }

journal.cli.journal.archive.encode.member = เขียน { $member } ลงไฟล์เก็บถาวร: { $detail }

journal.cli.journal.archive.encode.metadata = เมทาดาทาของไฟล์เก็บถาวรไม่ถูกต้อง { $field } { $value }: { $reason }

journal.cli.journal.archive.encode.source = ต้นทางของไฟล์เก็บถาวร: { $detail }

journal.cli.journal.archive.encode.write = เขียนไฟล์เก็บถาวร: { $detail }

journal.cli.journal.archive.encode.writer = ตัวเขียนไฟล์เก็บถาวรไม่ถูกต้อง: { $reason }

journal.cli.journal.archive.export.help = Usage: { $syntax }{ $line_break }{ $line_break }สร้างไฟล์ { $token_zip } ของ journal ของคุณ รวมการตั้งค่าและข้อมูลยืนยันตัวตน{ $line_break }ไม่รวมบันทึกการประมวลผล ดัชนีและแคชที่สร้างใหม่ได้ ล็อก และไฟล์ชั่วคราว{ $line_break }เมื่อกรองตามวันที่ จะรวมเฉพาะวันที่เลือก

journal.cli.journal.archive.export.help.v2 = Usage: { $syntax }{ $line_break }{ $line_break }สร้างไฟล์ { $token_zip } ของ journal ของคุณเพื่อนำไปใช้ที่อื่น โดยรวมการตั้งค่าและข้อมูลยืนยันตัวตน{ $line_break }ไม่รวมบันทึกการประมวลผล ดัชนีการค้นหาที่สร้างใหม่ได้ แคช ไฟล์ล็อก และไฟล์ชั่วคราว{ $line_break }เมื่อใช้ { $flag_without_processed_media } จะไม่รวมเสียงและวิดีโอที่ประมวลผลแล้ว รวมถึงเสียงที่นำเข้า และยังคงรวมข้อความถอดเสียง สรุป รูปภาพ ข้อมูลนำเข้าที่ไม่ใช่สื่อ ไฟล์ต้นฉบับนำเข้าที่เก็บไว้ และสื่อที่ยังไม่ผ่านการประมวลผลหรือประมวลผลไม่สำเร็จ{ $line_break }เมื่อกรองตามวันที่ จะรวมเฉพาะวันที่เลือก โดยไม่รวมการตั้งค่า ข้อมูลยืนยันตัวตน เอนทิตี facet หรือข้อมูลนำเข้า

journal.cli.journal.archive.exports.unsafe = ไดเรกทอรีส่งออกไม่ปลอดภัย: { $path }

journal.cli.journal.archive.fact.archive.output.contains.a.null.byte = พาธเอาต์พุตของไฟล์เก็บถาวรมีไบต์ null

journal.cli.journal.archive.fact.archive.output.ends.with.a.separator = พาธเอาต์พุตของไฟล์เก็บถาวรลงท้ายด้วยตัวคั่น

journal.cli.journal.archive.fact.archive.output.has.no.file.name = เอาต์พุตของไฟล์เก็บถาวรไม่มีชื่อไฟล์

journal.cli.journal.archive.fact.archive.output.has.no.parent = เอาต์พุตของไฟล์เก็บถาวรไม่มีไดเรกทอรีแม่

journal.cli.journal.archive.fact.archive.output.must.be.one.file.name = เอาต์พุตของไฟล์เก็บถาวรต้องเป็นชื่อไฟล์เดียว

journal.cli.journal.archive.fact.archive.output.parent.is.missing.or.unsafe = ไดเรกทอรีแม่ของเอาต์พุตหายไปหรือไม่ปลอดภัย

journal.cli.journal.archive.fact.archive.output.path.is.not.valid.utf8 = พาธเอาต์พุตของไฟล์เก็บถาวรไม่ใช่ { $token_utf_8 } ที่ถูกต้อง

journal.cli.journal.archive.fact.archive.output.uses.an.unsupported.prefix = พาธเอาต์พุตของไฟล์เก็บถาวรใช้คำนำหน้าที่ไม่รองรับ

journal.cli.journal.archive.fact.archive.parent.component.is.invalid = ส่วนประกอบของพาธแม่ของไฟล์เก็บถาวรไม่ถูกต้อง

journal.cli.journal.archive.fact.block.device = อุปกรณ์แบบบล็อก

journal.cli.journal.archive.fact.character.device = อุปกรณ์แบบอักขระ

journal.cli.journal.archive.fact.could.not.determine.writer.position = ระบุตำแหน่งของตัวเขียนไม่ได้

journal.cli.journal.archive.fact.could.not.read.writer.flags = อ่านแฟล็กของตัวเขียนไม่ได้

journal.cli.journal.archive.fact.could.not.stat.writer = อ่านสถานะของตัวเขียนด้วย stat ไม่ได้

journal.cli.journal.archive.fact.directory = ไดเรกทอรี

journal.cli.journal.archive.fact.fifo = FIFO

journal.cli.journal.archive.fact.filesystem.root.is.not.a.directory = รากของระบบไฟล์ไม่ใช่ไดเรกทอรี

journal.cli.journal.archive.fact.has.no.parent.directory = ไม่มีไดเรกทอรีแม่

journal.cli.journal.archive.fact.must.be.a.regular.file = ต้องเป็นไฟล์ปกติ

journal.cli.journal.archive.fact.must.be.empty = ต้องว่าง

journal.cli.journal.archive.fact.must.be.opened.for.writing = ต้องเปิดในโหมดเขียน

journal.cli.journal.archive.fact.must.be.positioned.at.the.start = ต้องอยู่ที่ตำแหน่งเริ่มต้น

journal.cli.journal.archive.fact.must.be.valid.utf8 = ต้องเป็น { $token_utf_8 } ที่ถูกต้อง

journal.cli.journal.archive.fact.must.name.one.normal.file.leaf = ต้องระบุชื่อไฟล์ปกติหนึ่งชื่อโดยไม่มีไดเรกทอรี

journal.cli.journal.archive.fact.must.not.be.opened.in.append.mode = ต้องไม่เปิดในโหมดเขียนต่อท้าย

journal.cli.journal.archive.fact.must.resolve.to.an.absolute.path = ต้องแปลงเป็นพาธสัมบูรณ์ได้

journal.cli.journal.archive.fact.other = อื่น ๆ

journal.cli.journal.archive.fact.regular.file = ไฟล์ปกติ

journal.cli.journal.archive.fact.relative.archive.output.requires.an.absolute.cwd = พาธเอาต์พุตแบบสัมพัทธ์ต้องใช้ cwd แบบสัมบูรณ์

journal.cli.journal.archive.fact.socket = ซ็อกเก็ต

journal.cli.journal.archive.fact.symlink = ลิงก์สัญลักษณ์

journal.cli.journal.archive.fact.utf8.member.path.exceeds.zip.u16.byte.limit = พาธของสมาชิกแบบ { $token_utf_8 } ยาวเกินขีดจำกัดจำนวนไบต์ { $token_u16 } ของ { $token_zip }

journal.cli.journal.archive.from.invalid = { $token_from } ต้องเป็นวันที่จริงในรูปแบบ { $token_yyyymmdd }

journal.cli.journal.archive.from.required = { $from_flag } ต้องระบุ { $token_yyyymmdd }

journal.cli.journal.archive.import.ambiguities = ชนิดไม่ตรงกันที่ { $token_entities_ambiguities_jsonl }

journal.cli.journal.archive.import.appeared = พบ { $relative } เพิ่มขึ้นระหว่างนำเข้า

journal.cli.journal.archive.import.busy = ล็อกสำหรับรวมไฟล์เก็บถาวรกำลังถูกใช้ที่ { $path }: { $detail }

journal.cli.journal.archive.import.cleanup = ล้างไฟล์ที่แตกไว้ใน { $path } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.import.compressed = { $count ->
    *[other] ไฟล์เก็บถาวร { $path } มีขนาด { $bytes } ไบต์ ขนาดสูงสุดคือ { $maximum }
    }

journal.cli.journal.archive.import.coordinate = พิกัดของช่วงที่วางแผนไว้ไม่ถูกต้อง

journal.cli.journal.archive.import.directory.remains = ยังมีไดเรกทอรีอยู่

journal.cli.journal.archive.import.encrypted.extraction = พบรายการที่เข้ารหัสขณะแตกไฟล์เก็บถาวร: { $entry }

journal.cli.journal.archive.import.encrypted.validation = พบรายการที่เข้ารหัสขณะตรวจสอบไฟล์เก็บถาวร: { $entry }

journal.cli.journal.archive.import.entity = รวมเอนทิตี { $entity_id } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.import.expanded = { $count ->
    *[other] เมื่อแตกไฟล์เก็บถาวรจะได้ { $bytes } ไบต์ ขนาดสูงสุดคือ { $maximum }
    }

journal.cli.journal.archive.import.extract = แตก { $archive } ลงใน { $dir } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.import.facet = รวม facet { $facet } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.import.handling = ขณะจัดการ { $path }: { $detail }

journal.cli.journal.archive.import.hidden.archive = อ่านวันที่ซ่อนข้อมูลร่างกายในไฟล์เก็บถาวรนี้ไม่ได้ จึงนำเข้าไฟล์นี้ไม่ได้

journal.cli.journal.archive.import.hidden.details = { $detail }; { $warning }

journal.cli.journal.archive.import.hidden.target = journal นี้อ่านไม่ได้ว่าคุณซ่อนข้อมูลร่างกายของวันใด จึงนำเข้าไฟล์เก็บถาวรนี้ไม่ได้

journal.cli.journal.archive.import.hidden.warning = { $days ->
    *[other] ข้อมูลร่างกาย { $days } วันซ่อนอยู่ในไฟล์เก็บถาวร จึงซ่อนอยู่ใน journal นี้ด้วย คุณเลิกซ่อนได้ที่หน้าร่างกาย
    }

journal.cli.journal.archive.import.invalid = ไฟล์เก็บถาวร { $path } ไม่ถูกต้อง: { $detail }

journal.cli.journal.archive.import.kind = ชนิดไม่ตรงกันที่ { $relative }

journal.cli.journal.archive.import.legacy = ไม่รองรับไฟล์เก็บถาวร { $token_tgz } หรือ { $token_tar_gz } หากเป็นไฟล์เก่าสำหรับถ่ายโอน ให้ส่งออกวันนั้นเป็น { $token_zip } อีกครั้งจาก journal ต้นทางแล้วนำมารวมกัน หรือรวมไฟล์นี้กับ journal ใหม่ที่ว่างในรุ่น { $token_2_x } ก่อนหน้า จากนั้นส่งออก journal นั้นเป็น { $token_zip } แล้วรวม { $token_zip } นั้นกับ journal ของคุณ

journal.cli.journal.archive.import.lock = ล็อกสำหรับรวมไฟล์เก็บถาวรที่ { $path } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.import.log = เขียนบันทึกการตัดสินใจที่ { $path } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.import.magic = ไม่รู้จักไบต์ระบุรูปแบบของไฟล์เก็บถาวร

journal.cli.journal.archive.import.marker = เนื้อหาจากไฟล์เก็บถาวรอยู่ใน journal แล้ว แต่หลังจากนั้นอัปเดตรายการข้อมูลภายในของ journal ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.import.marker.day = { $day }: { $detail }

journal.cli.journal.archive.import.merge = รวมข้อมูลนำเข้าที่ { $path } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.import.missing = ไม่พบไฟล์เก็บถาวร: { $path }

journal.cli.journal.archive.import.name = ชื่อพาธไม่ใช่ { $token_utf_8 } หรือไม่มีชื่อพาธ

journal.cli.journal.archive.import.owner = รอให้ผู้ถือล็อกทำงานเสร็จ หรือตรวจสอบหรือลบเฉพาะเมทาดาทาของผู้ถือที่ยืนยันแล้วว่าค้างเก่าที่ { $path }

journal.cli.journal.archive.import.path.encoding = { $path } ไม่ใช่ { $token_utf_8 }

journal.cli.journal.archive.import.path.outside = { $path } อยู่นอก journal

journal.cli.journal.archive.import.publish = การรวมไฟล์เก็บถาวรไม่เสร็จสิ้น: { $detail }

journal.cli.journal.archive.import.redirect.entity = journal นี้รวม "{ $source_id }" เข้าใน "{ $survivor }" แล้ว การรวมย้อนกลับไม่ได้ จึงนำเข้าไฟล์เก็บถาวรนี้ไม่ได้

journal.cli.journal.archive.import.redirect.facet = journal นี้เคยมี facet ชื่อ "{ $facet }" ที่ถูกรวมหรือเปลี่ยนชื่อเป็น facet อื่น ตอนนี้ชื่อเดิมชี้ไปที่ facet นั้น จึงนำเข้าไฟล์เก็บถาวรนี้ไม่ได้

journal.cli.journal.archive.import.segment = รวมช่วงที่ { $path } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.import.segment.appeared = มีช่วงหนึ่งปรากฏใน journal ระหว่างการนำเข้า

journal.cli.journal.archive.import.segment.changed = มีช่วงหนึ่งเปลี่ยนไประหว่างการนำเข้า

journal.cli.journal.archive.import.segment.symlink = พบลิงก์สัญลักษณ์ในช่วง

journal.cli.journal.archive.import.space = พื้นที่ว่างที่ { $path } ไม่พอ: เหลือ { $available } ต้องใช้ { $required }

journal.cli.journal.archive.import.stage = เขียนไฟล์เตรียมการที่ { $path } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.import.stage.changed = ไดเรกทอรีแม่ของพื้นที่พักไฟล์เก็บถาวรเปลี่ยนไป

journal.cli.journal.archive.import.stopped = หยุดการนำเข้าแล้ว

journal.cli.journal.archive.import.symlink = ลิงก์สัญลักษณ์

journal.cli.journal.archive.import.traversal = พาธสัมบูรณ์หรือพาธที่ไล่ข้ามไดเรกทอรี

journal.cli.journal.archive.import.unambiguous = ระบุรากของ journal ในไฟล์เก็บถาวรได้ไม่ชัดเจน

journal.cli.journal.archive.import.undo = { $detail } ยกเลิกการเปลี่ยนแปลงได้ไม่ครบ: { $failures }

journal.cli.journal.archive.import.undo.coordinate = พิกัด { $relative }: { $detail }

journal.cli.journal.archive.import.undo.restore = กู้คืน { $relative }: { $detail }

journal.cli.journal.archive.import.undo.rewrite = เขียนผังจับคู่รหัสระบุตัวตนใหม่: { $detail }

journal.cli.journal.archive.import.undo.unlink = ตัดลิงก์ { $relative }: { $detail }

journal.cli.journal.archive.import.unimplemented = import-sources: ยังไม่ได้ติดตั้งการทำงานของ { $module }

journal.cli.journal.archive.import.unsafe.extraction = พบรายการที่ไม่ปลอดภัยขณะแตกไฟล์เก็บถาวร: { $entry }: { $detail }

journal.cli.journal.archive.import.unsafe.validation = พบรายการที่ไม่ปลอดภัยขณะตรวจสอบไฟล์เก็บถาวร: { $entry }: { $detail }

journal.cli.journal.archive.incomplete = บันทึกแล้ว { $committed } ข้าม { $skipped } ไม่สำเร็จ { $failed }

journal.cli.journal.archive.ios = ใช้ไม่ได้บน { $token_ios }

journal.cli.journal.archive.merge.help = Usage: { $syntax }

journal.cli.journal.archive.metadata.reason.invalid.calendar.date.or.time = วันที่หรือเวลาในปฏิทินไม่ถูกต้อง

journal.cli.journal.archive.metadata.reason.invalid.day = วันไม่ถูกต้อง

journal.cli.journal.archive.metadata.reason.invalid.hour = ชั่วโมงไม่ถูกต้อง

journal.cli.journal.archive.metadata.reason.invalid.minute = นาทีไม่ถูกต้อง

journal.cli.journal.archive.metadata.reason.invalid.month = เดือนไม่ถูกต้อง

journal.cli.journal.archive.metadata.reason.invalid.second = วินาทีไม่ถูกต้อง

journal.cli.journal.archive.metadata.reason.must.contain.digits.in.numeric.positions = ตำแหน่งที่ต้องเป็นตัวเลขต้องมีตัวเลข

journal.cli.journal.archive.metadata.reason.must.not.be.empty = ต้องไม่ว่าง

journal.cli.journal.archive.metadata.reason.must.not.contain.ascii.control.characters = ต้องไม่มีอักขระควบคุม ASCII

journal.cli.journal.archive.metadata.reason.must.use.yyyy.mm.ddthh.mm.ssz = ต้องใช้ YYYY-MM-DDTHH:MM:SSZ

journal.cli.journal.archive.metadata.reason.second.must.be.in.seconds = วินาทีต้องอยู่ในช่วง 0..=59

journal.cli.journal.archive.metadata.reason.year.must.be.in.years = ปีต้องอยู่ในช่วง 1980..=2107

journal.cli.journal.archive.negative.identity = รหัสระบุต้นทางมีค่าติดลบ

journal.cli.journal.archive.negative.size = ขนาดของไฟล์ปกติมีค่าติดลบ

journal.cli.journal.archive.offload.degraded = คำเตือน: อ่านบันทึกว่าการย้ายสื่อออกจากเครื่องย้ายอะไรไปบ้างได้ไม่ครบ ไฟล์ที่บันทึกไว้เก่าบางรายการอาจอยู่ในข้อมูลสำรองเท่านั้นและไม่อยู่ในไฟล์ { $token_zip } นี้ เก็บข้อมูลสำรองไว้ และขอความช่วยเหลือก่อนเลิกใช้ journal นี้

journal.cli.journal.archive.offload.note = { $days ->
   *[other] หมายเหตุ: ระบบย้ายไฟล์เก่าที่บันทึกไว้ของ { $days } วัน ({ $size }) ไปยังข้อมูลสำรองแล้ว จึงไม่อยู่ในไฟล์ { $token_zip } นี้ เปิดหน้าสำรองข้อมูลใน journal เพื่อตรวจสอบหรือกู้คืน
    }

journal.cli.journal.archive.omitted.media = { $files ->
    *[other] ไม่รวมเสียงและวิดีโอที่ประมวลผลแล้วขนาด { $size } ({ $files } ไฟล์)
    }

journal.cli.journal.archive.out.required = { $out_flag } ต้องระบุ { $token_path }

journal.cli.journal.archive.output.parent = เอาต์พุตของไฟล์เก็บถาวรไม่มีไดเรกทอรีแม่

journal.cli.journal.archive.output.tree = เอาต์พุตอยู่ภายในโครงสร้าง { $family } ที่ส่งออก

journal.cli.journal.archive.preview = รวมไฟล์เก็บถาวร (วัน: { $days }): บันทึกแล้ว 0 ข้าม { $skipped } ไม่สำเร็จ 0

journal.cli.journal.archive.publish.cleanup = ล้างไฟล์เก็บถาวรชั่วคราว: { $detail }

journal.cli.journal.archive.publish.createtemp = สร้างไฟล์เก็บถาวรชั่วคราว: { $detail }

journal.cli.journal.archive.publish.publish = บันทึกไฟล์เก็บถาวรที่ปลายทาง: { $detail }

journal.cli.journal.archive.publish.syncdirectory = ซิงก์ไดเรกทอรีของไฟล์เก็บถาวร: { $detail }

journal.cli.journal.archive.publish.synctemp = ซิงก์ไฟล์เก็บถาวรชั่วคราว: { $detail }

journal.cli.journal.archive.range = { $from_flag } ต้องไม่อยู่หลัง { $to_flag }

journal.cli.journal.archive.root.name = รากของ journal ไม่มีชื่อไฟล์

journal.cli.journal.archive.root.parent = รากของ journal ไม่มีไดเรกทอรีแม่

journal.cli.journal.archive.scratch.name = จองไฟล์พักเฉพาะที่ยังไม่ซ้ำสำหรับสร้างไฟล์เก็บถาวรไม่ได้

journal.cli.journal.archive.skipped = { $token_solstone_journal_archive_export }: ข้ามรายการระดับบนสุด: { $skipped }

journal.cli.journal.archive.skipped.symlinks = { $count ->
    *[other] หมายเหตุ: ข้ามลิงก์สัญลักษณ์ { $count } รายการ ({ $paths }) การส่งออกไม่ตามลิงก์สัญลักษณ์
    }

journal.cli.journal.archive.skipped.symlinks.more = { $more ->
    *[other] หมายเหตุ: ข้ามลิงก์สัญลักษณ์ { $count } รายการ ({ $paths } และอีก { $more } รายการ) การส่งออกไม่ตามลิงก์สัญลักษณ์
    }

journal.cli.journal.archive.source.budget = ไม่รองรับรากของ journal ที่ { $path }: จำนวนรายการต้นทางของไฟล์เก็บถาวรเกินขีดจำกัดที่รองรับ

journal.cli.journal.archive.source.changed = ต้นทางของ journal เปลี่ยนที่ { $member }

journal.cli.journal.archive.source.io.list.journal.directory = แสดงรายการในไดเรกทอรีของ journal: { $detail }

journal.cli.journal.archive.source.io.list.journal.directory.member = แสดงรายการในไดเรกทอรี { $member } ของ journal: { $detail }

journal.cli.journal.archive.source.io.member = { $operation } { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing = เปิดไดเรกทอรีของ journal เพื่อแสดงรายการ: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing.member = เปิดไดเรกทอรี { $member } ของ journal เพื่อแสดงรายการ: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.member = เปิดไดเรกทอรี { $member } ของ journal: { $detail }

journal.cli.journal.archive.source.io.open.journal.file = เปิดไฟล์ของ journal: { $detail }

journal.cli.journal.archive.source.io.open.journal.file.member = เปิดไฟล์ { $member } ของ journal: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root = เปิดรากของ journal ที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root.member = เปิดราก { $member } ของ journal ที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file = อ่านไฟล์ที่ลงรายการไว้: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file.member = อ่านไฟล์ { $member } ที่ลงรายการไว้: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size = อ่านขนาดของไฟล์ปกติ: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size.member = อ่านขนาดของไฟล์ปกติ { $member }: { $detail }

journal.cli.journal.archive.source.io.read.source.file.identity.member = อ่านรหัสระบุไฟล์ต้นทาง { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory = อ่านสถานะของไดเรกทอรีที่ลงรายการไว้ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory.member = อ่านสถานะของไดเรกทอรี { $member } ที่ลงรายการไว้ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file = อ่านสถานะของไฟล์ที่ลงรายการไว้ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file.member = อ่านสถานะของไฟล์ { $member } ที่ลงรายการไว้ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry = อ่านสถานะของรายการใน journal ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry.member = อ่านสถานะของรายการ { $member } ใน journal ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory = อ่านสถานะของไดเรกทอรีที่ลงรายการไว้และเปิดอยู่ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory.member = อ่านสถานะของไดเรกทอรี { $member } ที่ลงรายการไว้และเปิดอยู่ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file = อ่านสถานะของไฟล์ที่ลงรายการไว้และเปิดอยู่ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file.member = อ่านสถานะของไฟล์ { $member } ที่ลงรายการไว้และเปิดอยู่ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory = อ่านสถานะของไดเรกทอรี journal ที่เปิดอยู่ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory.member = อ่านสถานะของไดเรกทอรี journal { $member } ที่เปิดอยู่ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file = อ่านสถานะของไฟล์ journal ที่เปิดอยู่ด้วย stat: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file.member = อ่านสถานะของไฟล์ journal { $member } ที่เปิดอยู่ด้วย stat: { $detail }

journal.cli.journal.archive.source.missing = ไม่มี { $token_source }: { $path }

journal.cli.journal.archive.source.regular = { $token_source } ต้องเป็นไฟล์ปกติ

journal.cli.journal.archive.source.required = ต้องระบุ { $token_source }

journal.cli.journal.archive.source.unsafe = รายการ { $member } ใน journal ไม่ปลอดภัย: { $kind }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness = เริ่มการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับ: { $detail }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness.member = เริ่มการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับสำหรับ { $member }: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root = ใช้รากของ journal ที่ผ่านเกณฑ์ชั่วคราว: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.member = ใช้ราก { $member } ของ journal ที่ผ่านเกณฑ์ชั่วคราว: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch = ใช้ตัวเฝ้าดูเนมสเปซของราก journal ที่ผ่านเกณฑ์ชั่วคราว: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch.member = ใช้ตัวเฝ้าดูเนมสเปซของราก journal { $member } ที่ผ่านเกณฑ์ชั่วคราว: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness = ยกเลิกการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับ: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness.member = ยกเลิกการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับสำหรับ { $member }: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness = ตรวจผลการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับ: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness.member = ตรวจผลการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับสำหรับ { $member }: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event = สร้างเหตุการณ์สำหรับการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับ: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event.member = สร้างเหตุการณ์สำหรับการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับสำหรับ { $member }: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness = อ่านผลที่ค้างจากการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับ: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness.member = อ่านผลที่ค้างจากการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับสำหรับ { $member }: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory = แสดงรายการในไดเรกทอรีที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory.member = แสดงรายการในไดเรกทอรี { $member } ที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry = เปิดรายการที่เก็บไว้ผ่านพาธสัมพัทธ์: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry.member = เปิดรายการ { $member } ที่เก็บไว้ผ่านพาธสัมพัทธ์: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing = แยกวิเคราะห์รายการในไดเรกทอรีที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing.member = แยกวิเคราะห์รายการในไดเรกทอรี { $member } ที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes = อ่านแอตทริบิวต์ของรายการที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes.member = อ่านแอตทริบิวต์ของรายการ { $member } ที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity = อ่านรหัสระบุรายการที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity.member = อ่านรหัสระบุรายการ { $member } ที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata = อ่านเมทาดาทาของรายการที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata.member = อ่านเมทาดาทาของรายการ { $member } ที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type = อ่านชนิดของรายการที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type.member = อ่านชนิดของรายการ { $member } ที่เก็บไว้: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file = อ่านไฟล์ที่ตรวจพบ: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file.member = อ่านไฟล์ { $member } ที่ตรวจพบ: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity = ตรวจรหัสระบุไดเรกทอรีที่เก็บไว้ผ่านพาธสัมพัทธ์อีกครั้ง: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity.member = ตรวจรหัสระบุไดเรกทอรี { $member } ที่เก็บไว้ผ่านพาธสัมพัทธ์อีกครั้ง: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer = กำหนดขนาดบัฟเฟอร์สำหรับการอ่านแบบตรวจสอบ: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer.member = กำหนดขนาดบัฟเฟอร์สำหรับการอ่าน { $member } แบบตรวจสอบ: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open = ติดตามการเปิดไดเรกทอรีที่เก็บไว้ผ่านพาธสัมพัทธ์เพื่อแสดงรายการ: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open.member = ติดตามการเปิดไดเรกทอรี { $member } ที่เก็บไว้ผ่านพาธสัมพัทธ์เพื่อแสดงรายการ: { $detail }

journal.cli.journal.archive.source.windows.unsupported.arm.recursive.namespace.witness = ไม่รองรับรากของ journal ที่ { $path }: เริ่มการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับ

journal.cli.journal.archive.source.windows.unsupported.cancel.recursive.namespace.witness = ไม่รองรับรากของ journal ที่ { $path }: ยกเลิกการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับ

journal.cli.journal.archive.source.windows.unsupported.check.recursive.namespace.witness = ไม่รองรับรากของ journal ที่ { $path }: ตรวจผลการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับ

journal.cli.journal.archive.source.windows.unsupported.drain.recursive.namespace.witness = ไม่รองรับรากของ journal ที่ { $path }: อ่านผลที่ค้างจากการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับ

journal.cli.journal.archive.source.windows.unsupported.wait.for.recursive.namespace.witness = ไม่รองรับรากของ journal ที่ { $path }: รอผลการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับ

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness = รอผลการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับ: { $detail }

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness.member = รอผลการตรวจการเปลี่ยนแปลงชื่อในเนมสเปซทุกระดับสำหรับ { $member }: { $detail }

journal.cli.journal.archive.space.overflow = ค่าพื้นที่ว่างบนดิสก์เกินช่วงที่รองรับ

journal.cli.journal.archive.space.platform = แพลตฟอร์มนี้ไม่รองรับการตรวจสอบพื้นที่ดิสก์

journal.cli.journal.archive.summary = รวมไฟล์เก็บถาวร: บันทึกแล้ว { $committed } ข้าม { $skipped } ไม่สำเร็จ { $failed }

journal.cli.journal.archive.target.changed = พาธเอาต์พุตของไฟล์เก็บถาวรเปลี่ยนระหว่างส่งออก: { $path }

journal.cli.journal.archive.target.collision = เอาต์พุตของไฟล์เก็บถาวรมีอยู่แล้ว: { $path }

journal.cli.journal.archive.target.invalid = เอาต์พุตของไฟล์เก็บถาวร { $path } ไม่ถูกต้อง: { $reason }

journal.cli.journal.archive.target.io = { $operation } สำหรับ { $path } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.filesystem.root = เปิดรากระบบไฟล์ของเอาต์พุตที่ { $path } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.parent = เปิดไดเรกทอรีแม่ของเอาต์พุตที่ { $path } ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.target.io.retain.admitted.archive.output.parent = เก็บไดเรกทอรีแม่ของเอาต์พุตที่ผ่านเกณฑ์ที่ { $path } ไว้ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.target.io.revalidate.admitted.archive.output.parent = ตรวจไดเรกทอรีแม่ของเอาต์พุตที่ผ่านเกณฑ์ที่ { $path } ซ้ำไม่สำเร็จ: { $detail }

journal.cli.journal.archive.target.io.stat.admitted.archive.output.parent = อ่านสถานะของไดเรกทอรีแม่ของเอาต์พุตที่ผ่านเกณฑ์ที่ { $path } ด้วย stat ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.filesystem.root = อ่านสถานะของรากระบบไฟล์ของเอาต์พุตที่ { $path } ด้วย stat ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.final.name = อ่านสถานะของชื่อปลายทางของเอาต์พุตที่ { $path } ด้วย stat ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.parent = อ่านสถานะของไดเรกทอรีแม่ของเอาต์พุตที่ { $path } ด้วย stat ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.target.io.stat.opened.archive.output.parent = อ่านสถานะของไดเรกทอรีแม่ของเอาต์พุตที่เปิดอยู่ที่ { $path } ด้วย stat ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.target.io.stat.retained.archive.output.parent = อ่านสถานะของไดเรกทอรีแม่ของเอาต์พุตที่เก็บไว้ที่ { $path } ด้วย stat ไม่สำเร็จ: { $detail }

journal.cli.journal.archive.target.unsafe = เอาต์พุตของไฟล์เก็บถาวรเป็น { $kind } ที่ไม่ปลอดภัย: { $path }

journal.cli.journal.archive.target.windows.changed = เอาต์พุตของไฟล์เก็บถาวรเปลี่ยนไป: { $path }

journal.cli.journal.archive.target.windows.io = เอาต์พุตของไฟล์เก็บถาวร { $path }: { $detail }

journal.cli.journal.archive.target.windows.unsafe = เอาต์พุตของไฟล์เก็บถาวร { $path } ไม่ปลอดภัย: { $reason }

journal.cli.journal.archive.temp.name = จองชื่อชั่วคราวที่ไม่ซ้ำสำหรับไฟล์เก็บถาวรไม่ได้

journal.cli.journal.archive.to.invalid = { $token_to } ต้องเป็นวันที่จริงในรูปแบบ { $token_yyyymmdd }

journal.cli.journal.archive.to.required = { $to_flag } ต้องระบุ { $token_yyyymmdd }

journal.cli.journal.archive.zero.write = ตัวเขียนไฟล์เก็บถาวรคืนค่า 0 ไบต์ทั้งที่มีข้อมูลให้เขียน

journal.cli.journal.facet.argument.ios = ใช้ไม่ได้บน { $platform }

journal.cli.journal.facet.argument.unexpected = พบอาร์กิวเมนต์ที่ไม่คาดไว้

journal.cli.journal.facet.content.unsafe = เนื้อหาของ facet ไม่ปลอดภัย: { $path }

journal.cli.journal.facet.doctor.adopted.heading = facet ที่ไม่มีรายการกำกับและรับเข้ามาแล้ว

journal.cli.journal.facet.doctor.adoption.failed = { $destination } (รับเข้ามาไม่สำเร็จ: { $error })

journal.cli.journal.facet.doctor.adoption.unmerged = { $folders_remaining ->
    *[other] { $destination } (รับเข้ามาไม่สำเร็จ: { $error } ไม่ได้รวม { $unmerged })
    }

journal.cli.journal.facet.doctor.argument.merge = { $merge_flag } ต้องใช้ร่วมกับ { $adopt_flag }

journal.cli.journal.facet.doctor.collision.heading = ไฟล์ปกติที่ชนกัน

journal.cli.journal.facet.doctor.empty = ไม่มีรายการให้รายงาน

journal.cli.journal.facet.doctor.failed.heading = facet ที่ไม่มีรายการกำกับและจัดการไม่สำเร็จ

journal.cli.journal.facet.doctor.fix.ios = ใช้ { $fix_flag } บน { $platform } ไม่ได้

journal.cli.journal.facet.doctor.folders.hidden = โฟลเดอร์ที่ชื่อขึ้นต้นด้วยจุดจะไม่เป็น facet ระบบจึงข้ามการประกาศ facet เหล่านี้: { $folders }

journal.cli.journal.facet.doctor.group.ambiguous = { $members }: ชื่อคล้าย { $facets } ให้เปลี่ยนชื่อโฟลเดอร์ให้ตรงกับชื่อใดชื่อหนึ่ง แล้วรันด้วย { $adopt_flag } { $merge_flag }

journal.cli.journal.facet.doctor.group.damaged = { $members }: ชื่อคล้าย { $facets } ซึ่งต้องซ่อม { $declaration } ก่อน

journal.cli.journal.facet.doctor.help = Usage: { $syntax }{ $line_break }{ $retire_syntax }

journal.cli.journal.facet.doctor.history.failed = ตรวจบันทึกการดำเนินการไม่สำเร็จ: { $error }

journal.cli.journal.facet.doctor.history.merged = รวม { $name } เข้าใน { $destination } แล้ว

journal.cli.journal.facet.doctor.history.recorded = บันทึกชื่อ facet ที่เลิกใช้จากบันทึกการดำเนินการแล้ว:

journal.cli.journal.facet.doctor.history.renamed = เปลี่ยนชื่อ { $name } เป็น { $destination } แล้ว

journal.cli.journal.facet.doctor.history.reused = facet เหล่านี้เคยเปลี่ยนชื่อหรือถูกรวม แล้วมี facet ใหม่ใช้ชื่อเดิม ข้อมูลเก่าที่อ้างชื่อนั้นจึงแยกไม่ออกว่าเป็นของ facet ใด ไม่มีการเปลี่ยนแปลง: { $names }

journal.cli.journal.facet.doctor.history.unknown = บันทึกการดำเนินการระบุชื่อเหล่านี้แต่ไม่ระบุว่าชื่อย้ายไปที่ใด: { $names } หากยังมีข้อมูลที่อ้างชื่อใด ให้บันทึกชื่อนั้นด้วย { $retire_arguments } หรือ { $deleted_flag }

journal.cli.journal.facet.doctor.history.unrecorded = ชื่อ facet ที่บันทึกการดำเนินการระบุว่าเลิกใช้แล้ว แต่ยังไม่ได้บันทึกไว้ (รันด้วย { $fix_flag } เพื่อบันทึก):

journal.cli.journal.facet.doctor.leftovers.failed = อ่านสิ่งที่เหลือจากการรวมไม่ได้: { $error }

journal.cli.journal.facet.doctor.leftovers.kept = โฟลเดอร์ที่เหลือจากการรวม facet อาจมีไฟล์บางไฟล์เพียงสำเนาเดียว อย่าลบ ให้รันด้วย { $fix_flag } เพื่อย้ายไปถังขยะ: { $folders }

journal.cli.journal.facet.doctor.leftovers.moved = ย้ายโฟลเดอร์ที่เหลือจากการรวม facet ไปถังขยะตามสภาพเดิมแล้ว: { $folders }

journal.cli.journal.facet.doctor.leftovers.safe = โฟลเดอร์ที่เหลือจากการรวม facet ที่ถูกขัดจังหวะ ลบได้อย่างปลอดภัยเมื่อไม่มีการรวมกำลังทำงาน: { $folders }

journal.cli.journal.facet.doctor.link.duplicate.open = { $facet }: มีลิงก์ไปยัง "{ $id }" จากมากกว่าหนึ่งโฟลเดอร์ ({ $folders })

journal.cli.journal.facet.doctor.link.duplicate.repaired = { $facet }: เคยมีลิงก์ไปยัง "{ $id }" จากมากกว่าหนึ่งโฟลเดอร์ ({ $folders })

journal.cli.journal.facet.doctor.link.merged.open = { $folder_count ->
    *[other] { $facet }: รวม "{ $id }" เข้าใน "{ $successor }" แล้ว แต่โฟลเดอร์ { $folders } ยังลิงก์ไปยังรายการเดิม
    }

journal.cli.journal.facet.doctor.link.merged.repaired = { $folder_count ->
    *[other] { $facet }: รวม "{ $id }" เข้าใน "{ $successor }" แล้ว และโฟลเดอร์ { $folders } เคยลิงก์ไปยังรายการเดิม
    }

journal.cli.journal.facet.doctor.link.misnamed.open = { $facet }: ลิงก์ไปยัง "{ $id }" อยู่ในโฟลเดอร์ { $folders } แทนโฟลเดอร์ชื่อ "{ $id }"

journal.cli.journal.facet.doctor.link.misnamed.repaired = { $facet }: ลิงก์ไปยัง "{ $id }" เคยอยู่ในโฟลเดอร์ { $folders } แทนโฟลเดอร์ชื่อ "{ $id }"

journal.cli.journal.facet.doctor.link.unreadable = { $facet }: โฟลเดอร์ { $folders } มีลิงก์ที่อ่านหรือใช้ไม่ได้

journal.cli.journal.facet.doctor.link.unreadable.check = { $facet }: โฟลเดอร์ { $folders } มีลิงก์ที่อ่านหรือใช้ไม่ได้ { $fix_flag } จะคงลิงก์ไว้ตามเดิม

journal.cli.journal.facet.doctor.link.unreadable.undecided = { $facet }: โฟลเดอร์ { $folders } มีลิงก์ที่อ่านหรือใช้ไม่ได้ ({ $fix_flag } ระบุไม่ได้ว่าลิงก์ชี้ไปยังเอนทิตีใด จึงคงไว้ตามเดิม)

journal.cli.journal.facet.doctor.links.check = ลิงก์เอนทิตีที่ต้องซ่อม (รันด้วย { $fix_flag } เพื่อซ่อมรายการที่ซ่อมได้):

journal.cli.journal.facet.doctor.links.check.failed = ตรวจลิงก์เอนทิตีไม่สำเร็จ: { $error }

journal.cli.journal.facet.doctor.links.left = ลิงก์เอนทิตีที่คงไว้ตามเดิม:

journal.cli.journal.facet.doctor.links.repair.failed = ซ่อมลิงก์เอนทิตีไม่สำเร็จ: { $error }

journal.cli.journal.facet.doctor.links.repaired = ลิงก์เอนทิตีที่ซ่อมแล้ว:

journal.cli.journal.facet.doctor.links.rescan = รัน "{ $rescan_command }" เพื่อรีเฟรชดัชนี

journal.cli.journal.facet.doctor.lock.failed = ล็อก facet ไม่สำเร็จ: { $error }

journal.cli.journal.facet.doctor.maintenance.heading = การบำรุงรักษาหลังบันทึกผลการรวมที่ไม่สำเร็จ

journal.cli.journal.facet.doctor.merge.collision = { $source } -> { $destination }: { $path } (เก็บ { $retained } ไว้)

journal.cli.journal.facet.doctor.merge.failed = { $source } -> { $destination } (รวมไม่สำเร็จก่อนบันทึกผล: { $error })

journal.cli.journal.facet.doctor.merge.ios = รวม facet บน { $platform } ไม่ได้

journal.cli.journal.facet.doctor.merged.heading = facet ที่ไม่มีรายการกำกับและรวมแล้ว

journal.cli.journal.facet.doctor.merged.none = ไม่มีการลงทะเบียนหรือรวม facet ที่ไม่มีรายการกำกับ

journal.cli.journal.facet.doctor.merges.incomplete = บันทึกผลการรวม facet ที่ไม่มีรายการกำกับอย่างน้อยหนึ่งรายการแล้ว แต่การบำรุงรักษาไม่สำเร็จ

journal.cli.journal.facet.doctor.orphans.count = { $count ->
    *[other] พบ facet ที่ไม่มีรายการกำกับ { $count } รายการ รันด้วย { $adopt_flag } เพื่อลงทะเบียน
    }

journal.cli.journal.facet.doctor.orphans.heading = facet ที่ไม่มีรายการกำกับ:

journal.cli.journal.facet.doctor.orphans.held = บันทึกการดำเนินการระบุว่าชื่อ facet เหล่านี้เลิกใช้แล้ว จึงไม่ได้ลงทะเบียนโฟลเดอร์ รันด้วย { $fix_flag } เพื่อบันทึกชื่อ: { $folders }

journal.cli.journal.facet.doctor.orphans.none = ไม่พบ facet ที่ไม่มีรายการกำกับ

journal.cli.journal.facet.doctor.orphans.retired = โฟลเดอร์เหล่านี้มีเนื้อหาภายใต้ชื่อ facet ที่ถูกรวมหรือเปลี่ยนชื่อเป็น facet อื่น จึงไม่ได้ลงทะเบียนเป็น facet ไฟล์ยังอยู่ที่เดิม: { $folders }

journal.cli.journal.facet.doctor.queue.failed = ซ่อมเสร็จแล้ว แต่จัดคิวอัปเดตการค้นหาไม่ได้: { $error }

journal.cli.journal.facet.doctor.reference = - { $name }: { $count } ({ $first } ถึง { $last })

journal.cli.journal.facet.doctor.references.command = หากต้องการให้เข้าถึงรายการใดได้อีก ให้รัน: { $retire_command }

journal.cli.journal.facet.doctor.references.failed = ตรวจการอ้างอิงไม่สำเร็จ: { $error }

journal.cli.journal.facet.doctor.references.missing = ช่วงต่าง ๆ อ้างถึง facet เหล่านี้ซึ่งไม่มีอยู่และไม่ได้บันทึกว่าเลิกใช้แล้ว เอเจนต์ที่จำกัดให้เข้าถึงเฉพาะ facet ที่เลือกจะไม่เห็นข้อมูลนั้น ส่วนที่เหลือยังเห็นได้:

journal.cli.journal.facet.doctor.registered.none = ไม่มีการลงทะเบียน facet ที่ไม่มีรายการกำกับ

journal.cli.journal.facet.doctor.registration.failed = ลงทะเบียน { $slug } แล้ว แต่เขียนบันทึกไม่ได้: { $error }

journal.cli.journal.facet.doctor.repair.failed = ซ่อมชื่อ facet ที่เลิกใช้แล้วไม่ได้: { $error }

journal.cli.journal.facet.doctor.repaired.count = { $repaired ->
    *[other] ซ่อม facet ที่ไม่มีรายการกำกับแล้ว { $repaired } รายการ ระบบกำลังอัปเดตการค้นหา
    }

journal.cli.journal.facet.doctor.repaired.heading = facet ที่ไม่มีรายการกำกับและซ่อมแล้ว:

journal.cli.journal.facet.doctor.repairs.failed = ซ่อม facet ที่ไม่มีรายการกำกับอย่างน้อยหนึ่งรายการไม่สำเร็จ

journal.cli.journal.facet.doctor.repairs.failed.count = { $repaired ->
    *[other] { $failed_orphans ->
            *[other] ซ่อม facet ที่ไม่มีรายการกำกับแล้ว { $repaired } รายการ ไม่สำเร็จ { $failed_orphans } รายการ รัน "{ $rescan_command }" เพื่อรีเฟรชดัชนี
        }
    }

journal.cli.journal.facet.doctor.repairs.maintenance.count = { $repaired ->
    *[other] { $merges ->
            *[other] ซ่อม facet ที่ไม่มีรายการกำกับแล้ว { $repaired } รายการ บันทึกผลการรวมแล้ว { $merges } รายการ แต่การบำรุงรักษาหลังบันทึกผลไม่สำเร็จ ดู "การบำรุงรักษาหลังบันทึกผลการรวมที่ไม่สำเร็จ" ด้านบน รัน "{ $rescan_command }" เพื่อรีเฟรชดัชนี
        }
    }

journal.cli.journal.facet.doctor.retired.malformed = แยกวิเคราะห์ { $retired_path } ไม่ได้ ({ $detail }) รันด้วย { $fix_flag } เพื่อสร้างใหม่ ชื่อที่สงวนไว้จะยังใช้ไม่ได้

journal.cli.journal.facet.doctor.retired.rebuilt = แยกวิเคราะห์ { $retired_path } ไม่ได้ ({ $detail }) จึงย้ายไปที่ { $path } แล้วสร้างใหม่

journal.cli.journal.facet.doctor.retired.reserved = ติดตามชื่อเหล่านี้ไม่ได้ จึงบันทึกว่าถูกลบแล้ว: { $names }

journal.cli.journal.facet.doctor.retired.unreadable = อ่าน { $retired_path } ไม่ได้ ({ $detail }) ตรวจสอบสิทธิ์ของไฟล์ ไฟล์ยังอยู่ตามเดิม

journal.cli.journal.facet.doctor.search.failed = จัดคิวอัปเดตการค้นหาไม่ได้: { $error }

journal.cli.journal.facet.doctor.search.queued = ระบบกำลังอัปเดตการค้นหาตามการเปลี่ยนแปลงของ facet

journal.cli.journal.facet.doctor.search.skipped = การค้นหายังไม่ได้อัปเดต เพราะยังใช้ { $retired_path } ไม่ได้

journal.cli.journal.facet.doctor.twins.heading = โฟลเดอร์ที่ชื่อคล้าย facet ที่คุณมี:

journal.cli.journal.facet.doctor.twins.merge = โฟลเดอร์เหล่านี้จะไม่ถูกลงทะเบียนแยกจาก facet เดิม รันด้วย { $adopt_flag } { $merge_flag } เพื่อรวมเข้าไป การรวมมีผลถาวร หากมีไฟล์เหมือนกันทั้งสองที่ จะเก็บสำเนาของ facet เดิม

journal.cli.journal.facet.doctor.twins.preview = หากต้องการดูว่าโฟลเดอร์จะเพิ่มอะไรบ้างก่อนรวม ให้รัน: { $merge_command } { $source } { $into_flag } { $destination } { $dry_run_flag }

journal.cli.journal.facet.doctor.unclear.heading = โฟลเดอร์ที่คงไว้ตามเดิม

journal.cli.journal.facet.doctor.variants.heading = กลุ่มชื่อที่เขียนต่างกัน:

journal.cli.journal.facet.doctor.variants.merge = ยังไม่ได้ลงทะเบียนรายการเหล่านี้ รันด้วย { $adopt_flag } { $merge_flag } เพื่อรวมให้เป็นรายการเดียว

journal.cli.journal.facet.doctor.variants.register = รันด้วย { $adopt_flag } { $merge_flag } เพื่อรวมชื่อที่เขียนต่างกันก่อนลงทะเบียน

journal.cli.journal.facet.entry.unsafe = รายการ facet ไม่ปลอดภัย: { $path }

journal.cli.journal.facet.hidden.damaged = อ่านชื่อที่ซ่อนไว้ใน { $path } ไม่ได้ จึงไม่มีการเปลี่ยนแปลง: { $detail }

journal.cli.journal.facet.hidden.empty = ไม่ได้ระบุชื่อ

journal.cli.journal.facet.hidden.field.text = { $key } ไม่ใช่ข้อความ

journal.cli.journal.facet.hidden.field.unknown = ไม่รู้จักฟิลด์ { $key }

journal.cli.journal.facet.hidden.names.list = { $names_field } ไม่ใช่รายการ

journal.cli.journal.facet.hidden.row.empty = ชื่อว่าง

journal.cli.journal.facet.hidden.row.error = ชื่อลำดับที่ { $index }: { $detail }

journal.cli.journal.facet.hidden.row.object = ไม่ใช่ออบเจ็กต์

journal.cli.journal.facet.json.object = { $path } ไม่ใช่ออบเจ็กต์ { $json_format }

journal.cli.journal.facet.link.conflict = เนื้อหาของ { $path } ในโฟลเดอร์ที่จะรวมกันต่างกัน จึงไม่ได้รวมอะไร

journal.cli.journal.facet.link.file.encoding = { $path } ไม่ใช่ข้อความแบบ { $encoding }

journal.cli.journal.facet.link.ids.exhausted = ไม่มีเลขรหัสเหลือสำหรับโน้ต

journal.cli.journal.facet.link.invalid.name = ใช้ "{ $name }" เป็นรหัสเอนทิตีไม่ได้

journal.cli.journal.facet.link.not.file = { $path } เป็นโฟลเดอร์หรือลิงก์ ไม่ใช่ไฟล์ จึงไม่มีการรวมข้อมูล

journal.cli.journal.facet.link.observation.corrupt = ข้อมูลที่พบใน { $source } เสียหาย: { $detail }

journal.cli.journal.facet.link.observation.malformed = ข้อมูลที่พบใน { $source } บรรทัดที่ { $line } ผิดรูปแบบ: { $reason }

journal.cli.journal.facet.link.occupied = โฟลเดอร์ "{ $id }" มีเอนทิตีอื่นอยู่หรืออ่านไม่ได้

journal.cli.journal.facet.link.repair.destination = โฟลเดอร์ของ "{ $id }" ใน facet ปลายทางมีเอนทิตีอื่นอยู่หรืออ่านไม่ได้ จึงไม่มีการเปลี่ยนแปลง รัน "{ $doctor_command }" เพื่อดูสิ่งที่ต้องซ่อม

journal.cli.journal.facet.link.repair.named = โฟลเดอร์ของ "{ $id }" ใน facet "{ $facet }" มีเอนทิตีอื่นอยู่หรืออ่านไม่ได้ จึงไม่มีการเปลี่ยนแปลง รัน "{ $doctor_command }" เพื่อดูสิ่งที่ต้องซ่อม

journal.cli.journal.facet.link.successor.missing = ไม่พบเอนทิตีที่ถูกรวมเข้าไป

journal.cli.journal.facet.log.action.queue = จัดคิวอัปเดตบันทึกการดำเนินการสำหรับการค้นหาไม่ได้: { $error }

journal.cli.journal.facet.log.detections.queue = ไม่ได้จัดคิวผลการตรวจพบใน facet สำหรับการค้นหา facet={ $facet } cause={ $error }

journal.cli.journal.facet.log.trash.unfinished = รายการในถังขยะ { $id }: ย้ายแล้ว จะทำให้เสร็จภายหลัง: { $error }

journal.cli.journal.facet.merge.argument.confirm = การรวมมีผลถาวรและย้อนกลับไม่ได้ ตรวจทานด้วย { $dry_run_flag } แล้วรันอีกครั้งด้วย { $yes_flag }

journal.cli.journal.facet.merge.argument.dest = { $into_flag } ต้องระบุ { $destination_argument }

journal.cli.journal.facet.merge.argument.into = ต้องระบุ { $into_dest }

journal.cli.journal.facet.merge.argument.invalid = { $source_argument } หรือ { $destination_argument } ไม่ถูกต้อง

journal.cli.journal.facet.merge.argument.source = ต้องระบุ { $source_argument }

journal.cli.journal.facet.merge.cleanup.failed = รวมเสร็จแล้ว แต่ลบโฟลเดอร์ที่เหลือไม่ได้: { $error } รัน "{ $repair_command }" เพื่อจัดการโฟลเดอร์เหล่านั้น

journal.cli.journal.facet.merge.collisions.kept = ทั้งสอง facet มีไฟล์เหล่านี้ "{ $destination }" เก็บสำเนาของตัวเองไว้ ส่วนสำเนาใน "{ $source }" ยังเก็บอยู่ และ "{ $repair_command }" จะย้ายสำเนานั้นไปถังขยะ:

journal.cli.journal.facet.merge.collisions.trashed = ทั้งสอง facet มีไฟล์เหล่านี้ "{ $destination }" เก็บสำเนาของตัวเองไว้ ส่วนสำเนาใน "{ $source }" อยู่ในถังขยะ:

journal.cli.journal.facet.merge.complete = รวม "{ $source }" เข้าใน "{ $destination }" แล้ว สร้างดัชนีใหม่เสร็จแล้ว

journal.cli.journal.facet.merge.destination.absent = "{ $destination }" ไม่ใช่ facet

journal.cli.journal.facet.merge.destination.id = "{ $destination }" ยังไม่มีรหัสถาวร ให้รัน "{ $backfill_command }" ก่อน

journal.cli.journal.facet.merge.destination.retired = "{ $destination }" ถูกบันทึกเป็นชื่อ facet ที่เลิกใช้แล้ว รัน "{ $doctor_command }" เพื่อดูรายละเอียด

journal.cli.journal.facet.merge.detections.failed = ไม่ได้จัดคิวผลการตรวจพบของ facet นี้

journal.cli.journal.facet.merge.failed = รวม facet ไม่สำเร็จ

journal.cli.journal.facet.merge.help = Usage: { $syntax }

journal.cli.journal.facet.merge.preview.empty = ไม่มี

journal.cli.journal.facet.merge.preview.entities = { $count ->
    *[other] มีลิงก์ไปยังเอนทิตี { $count } รายการในทั้งสอง facet แต่ละเอนทิตีจะเหลือหนึ่งลิงก์และเก็บโน้ตทั้งหมดไว้
    }

journal.cli.journal.facet.merge.preview.fields = ฟิลด์ของเอนทิตีที่ "{ $destination }" จะเก็บค่าของตัวเองซึ่งแตกต่างกัน:

journal.cli.journal.facet.merge.preview.files = ไฟล์ที่ทั้งสอง facet มีและรวมกันไม่ได้ "{ $destination }" จะเก็บสำเนาของตัวเองไว้ ส่วนสำเนาใน "{ $source }" จะถูกย้ายไปถังขยะ:

journal.cli.journal.facet.merge.preview.heading = จำลองการทำงาน ไม่มีการเปลี่ยนแปลง หากรวม "{ $source }" เข้าใน "{ $destination }" จะเสียรายการต่อไปนี้:

journal.cli.journal.facet.merge.preview.notes = { $count ->
    *[other] โน้ต { $count } รายการจะได้หมายเลขใหม่ต่อจากโน้ตที่มีอยู่
    }

journal.cli.journal.facet.merge.preview.records = รายการที่จะถูกตัดออกเพราะเก็บอีกรายการที่มีรหัสเดียวกันไว้ (เก็บรายการแรกของแต่ละรหัส โดยอ่าน "{ $destination }" ก่อน):

journal.cli.journal.facet.merge.preview.settings = การตั้งค่าใน { $declaration } ของ "{ $source }" จะไม่ถูกนำไปด้วย

journal.cli.journal.facet.merge.queue.failed = ซ่อมเสร็จแล้ว แต่จัดคิวอัปเดตการค้นหาไม่ได้: { $error }

journal.cli.journal.facet.merge.scratch.failed = การจำลองการทำงานลบสำเนาชั่วคราว { $path } ไม่ได้: { $error } ไม่มีการเปลี่ยนแปลงอื่น และลบโฟลเดอร์นั้นได้

journal.cli.journal.facet.merge.source.absent = "{ $source }" ไม่ใช่ facet

journal.cli.journal.facet.merge.source.declared = "{ $source }" เป็น facet ที่ประกาศไว้แล้ว ไม่ใช่โฟลเดอร์ที่ไม่มีรายการกำกับ

journal.cli.journal.facet.merge.source.only = "{ $source }" เป็น facet เดียวที่ไม่ได้ปิดเสียง และ journal ต้องมีอย่างน้อยหนึ่งรายการ ให้เลิกปิดเสียง "{ $destination }" ก่อน

journal.cli.journal.facet.merge.source.retired = "{ $source }" เป็นชื่อ facet ที่เลิกใช้แล้ว

journal.cli.journal.facet.merge.trash.failed = รวมเสร็จแล้ว แต่ย้ายไฟล์ที่ถูกแทนที่ไปถังขยะไม่ได้: { $error } ยังเก็บไฟล์ไว้ และ "{ $repair_command }" จะย้ายไฟล์ไปถังขยะ

journal.cli.journal.facet.name.encoding = ชื่อ facet ไม่ใช่ { $encoding }

journal.cli.journal.facet.name.unsafe = การประกาศ facet สำหรับ { $slug } ไม่ปลอดภัย

journal.cli.journal.facet.notify.queue = จัดคิวอัปเดตการค้นหาไม่ได้: { $error }

journal.cli.journal.facet.notify.search = ไม่ได้อัปเดตการค้นหา: { $reason }

journal.cli.journal.facet.path.encoding = { $path } ไม่ใช่ { $encoding }

journal.cli.journal.facet.path.plain = { $path } ไม่ใช่พาธแบบปกติ

journal.cli.journal.facet.record.declaration.damaged = การประกาศ facet เสียหาย: { $detail }

journal.cli.journal.facet.record.declaration.exists = มีการประกาศ facet อยู่แล้ว: { $path }

journal.cli.journal.facet.record.declaration.invalid = การประกาศ facet ไม่ใช่ออบเจ็กต์: { $path }

journal.cli.journal.facet.record.declaration.missing = ไม่พบการประกาศ facet: { $path }

journal.cli.journal.facet.record.declaration.unreadable = อ่านการประกาศ facet ไม่ได้: { $detail }

journal.cli.journal.facet.record.id.duplicate = รหัส facet รูปแบบถูกต้องแต่ซ้ำกับรหัสที่มีอยู่บนดิสก์: { $id }

journal.cli.journal.facet.record.id.entropy = รับไบต์แบบสุ่มเพื่อสร้างรหัสไม่ได้: { $error }

journal.cli.journal.facet.record.id.exhausted = ลองสร้างรหัส facet ที่ไม่ซ้ำจนครบจำนวนครั้งแล้ว

journal.cli.journal.facet.record.link.invalid = ลิงก์เอนทิตีของ facet ไม่ใช่ออบเจ็กต์: { $path }

journal.cli.journal.facet.record.malformed.activity = อ่านคำจำกัดความของกิจกรรมใน { $path } บรรทัดที่ { $line } ไม่ได้: { $reason }

journal.cli.journal.facet.record.malformed.observation = ข้อมูลที่พบใน { $source } บรรทัดที่ { $line } ผิดรูปแบบ: { $reason }

journal.cli.journal.facet.record.marker.invalid = ตัวระบุว่าซ่อมลิงก์เอนทิตีของ facet เสร็จแล้วว่างหรือผิดรูปแบบ: { $path }

journal.cli.journal.facet.record.minimum = facet "{ $facet }" เป็น facet เดียวที่เปิดใช้ journal ต้องมีอย่างน้อยหนึ่งรายการ

journal.cli.journal.facet.record.missing.names = ไม่พบออบเจ็กต์ { $names_field }

journal.cli.journal.facet.record.name.retired = ชื่อ facet "{ $name }" เคยเป็นของ facet ที่ถูกรวมหรือเปลี่ยนชื่อ ตอนนี้ชื่อเดิมชี้ไปที่ facet นั้น

journal.cli.journal.facet.record.not.object = ไม่ใช่ออบเจ็กต์ { $json_format }

journal.cli.journal.facet.record.reason.content = ต้องเป็นออบเจ็กต์ที่มีข้อความเนื้อหาที่ไม่ว่าง

journal.cli.journal.facet.record.reason.history = ฟิลด์ { $history_field } ไม่ถูกต้อง

journal.cli.journal.facet.record.reason.id = { $id_field } ต้องเป็นจำนวนเต็มไม่มีเครื่องหมาย

journal.cli.journal.facet.record.reason.json = { $json_format } ไม่ถูกต้อง

journal.cli.journal.facet.record.reason.object = ต้องเป็นออบเจ็กต์

journal.cli.journal.facet.record.reason.relation = ต้องเป็นออบเจ็กต์ที่มีข้อความเนื้อหาหรือความสัมพันธ์ที่ไม่ว่าง

journal.cli.journal.facet.record.reason.retired = ฟิลด์ { $retired_field } ไม่ถูกต้อง

journal.cli.journal.facet.record.retired.conflict = ชื่อ facet "{ $name }" ถูกบันทึกว่าเลิกใช้แล้วโดยมีผลลัพธ์ต่างกัน

journal.cli.journal.facet.record.retired.damaged = อ่าน { $retired_path } ไม่ได้ ({ $detail }) ให้รัน "{ $repair_command }"

journal.cli.journal.facet.record.source.snapshot = สแนปช็อต

journal.cli.journal.facet.retire.argument = { $retire_flag } ต้องระบุ { $name_argument } แล้วตามด้วย { $into_facet } หรือ { $deleted_flag }

journal.cli.journal.facet.retire.deleted = บันทึกว่า "{ $name }" ถูกลบแล้ว ระบบกำลังอัปเดตการค้นหา

journal.cli.journal.facet.retire.encoding = ชื่อต้องเป็น { $encoding }

journal.cli.journal.facet.retire.folder = "{ $name }" เป็นโฟลเดอร์ใน journal นี้ จึงเลิกใช้ได้เฉพาะชื่อที่ไม่มีอยู่แล้ว

journal.cli.journal.facet.retire.merged = บันทึกว่ารวม "{ $name }" เข้าใน "{ $target }" แล้ว ระบบกำลังอัปเดตการค้นหา

journal.cli.journal.facet.retire.name = "{ $name }" ไม่ใช่ชื่อ facet

journal.cli.journal.facet.retire.target = "{ $target }" ไม่ใช่ facet ที่มีรหัสถาวร ให้รัน "{ $backfill_command }" ก่อน

journal.cli.journal.facet.transaction.exists = มีพาธของธุรกรรมอยู่แล้ว: { $path }

journal.cli.journal.facet.transaction.rollback = ธุรกรรมไม่สำเร็จและย้อนกลับแล้ว: { $primary }

journal.cli.journal.facet.transaction.rollback.failed = ธุรกรรมไม่สำเร็จ ({ $primary }) และย้อนกลับไม่สำเร็จด้วย ({ $rollback_error })

journal.cli.journal.facet.trash.absent = รายการนั้นไม่อยู่ในถังขยะแล้ว

journal.cli.journal.facet.trash.busy = กำลังกู้คืนหรือลบรายการนั้นถาวรอยู่แล้ว

journal.cli.journal.facet.trash.io = เปลี่ยนถังขยะของคุณไม่ได้: { $error }

journal.cli.journal.facet.trash.missing = ไม่มี { $item } ดังกล่าวใน journal ของคุณ

journal.cli.journal.facet.trash.unfinished = รายการนี้อยู่ในถังขยะ ระบบจะย้ายให้เสร็จ

journal.cli.journal.facet.trash.unknown = รุ่นนี้กู้คืนรายการนั้นไม่ได้

journal.cli.journal.help.desc.doctor = ตรวจสอบสถานะของ journal และข้อกำหนดเบื้องต้นบนเครื่อง

journal.cli.journal.help.desc.down = หยุดการทำงานของ journal ของคุณ

journal.cli.journal.help.desc.mcp = เชื่อมต่อเอเจนต์เขียนโค้ดและตรวจดูช่องทางเชื่อมต่อ { $term } ภายในเครื่องหรือระยะไกล

journal.cli.journal.help.desc.open = เปิด journal ของคุณในเบราว์เซอร์ (เช่น { $example_cmd })

journal.cli.journal.help.desc.setup = ตั้งค่า journal ของคุณบนเครื่องนี้

journal.cli.journal.help.desc.status = แสดงว่ามี journal ของคุณอยู่หรือไม่และเก็บข้อมูลของกี่วันไว้

journal.cli.journal.help.desc.up = เริ่มการทำงานของ journal ของคุณและรอจนกว่าจะพร้อม

journal.cli.journal.help.overview = { $invocation } - journal บนเครื่องนี้{ $line_break }{ $line_break }Usage: { $syntax }{ $line_break }{ $line_break }{ $old_command } ย้ายไปที่ "{ $invocation }" แล้ว ใช้คำสั่งนั้นเพื่อทำงานกับ journal บนเครื่อง{ $line_break }{ $line_break }คำสั่งภายในเครื่อง:{ $line_break }{ $commands }{ $line_break }{ $line_break }คำสั่งสำหรับโปรเซส:{ $line_break }{ $processes }{ $line_break }{ $line_break }คำสั่งสำหรับ journal บนเครื่อง:{ $line_break }{ $local }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }แสดงวิธีใช้นี้{ $line_break }{ $syntax_continuation_17 }{ $line_break }{ $syntax_continuation_18 }

journal.cli.journal.help.path = usage: { $syntax }{ $line_break }{ $line_break }แสดงพาธ journal ที่ระบบระบุได้

journal.cli.journal.help.root = usage: { $syntax }{ $line_break }{ $line_break }แสดงรากของโปรเจกต์

journal.cli.journal.help.setup.copy = usage: { $syntax }

journal.cli.journal.help.status = usage: { $syntax }{ $line_break }{ $line_break }แสดงว่ามี journal อยู่หรือไม่และมีข้อมูลกี่วัน

journal.cli.journal.help.usage = Usage: { $syntax }

journal.cli.journal.helper.inspect = { $code }: ตรวจไฟล์ปฏิบัติการของ journal แบบเนทีฟไม่ได้: { $error }

journal.cli.journal.helper.missing.mac = { $code }: { $path } ให้ติดตั้งแอป journal ใหม่

journal.cli.journal.helper.missing.other = { $code }: { $path } ให้ติดตั้ง { $package } ใหม่

journal.cli.journal.helper.mode.mac = { $code }: { $path } ให้ติดตั้งแอป journal ใหม่

journal.cli.journal.helper.mode.other = { $code }: { $path } ให้ติดตั้ง { $package } ใหม่

journal.cli.journal.host.path.utf8 = ระบุพาธ journal แบบเนทีฟไม่สำเร็จ: พาธ journal ที่ได้ไม่ใช่ UTF-8 ที่ถูกต้อง

journal.cli.journal.host.status.absent = journal: { $path }{ $line_break }แหล่งที่มา: { $source }{ $line_break }มีอยู่: ไม่{ $line_break }วัน: { $days }

journal.cli.journal.host.status.directory = อ่านสถานะ journal แบบเนทีฟไม่สำเร็จ: รากของ journal ไม่ใช่ไดเรกทอรี: { $path }

journal.cli.journal.host.status.exists = journal: { $path }{ $line_break }แหล่งที่มา: { $source }{ $line_break }มีอยู่: ใช่{ $line_break }วัน: { $days }

journal.cli.journal.host.status.inspect = อ่านสถานะ journal แบบเนทีฟไม่สำเร็จ: ตรวจ { $path } ไม่ได้: { $error }

journal.cli.journal.host.status.mark = เครื่องหมาย: { $mark }

journal.cli.journal.host.status.mark.unavailable = ใช้งานไม่ได้ตอนนี้

journal.cli.journal.host.status.utf8 = อ่านสถานะ journal แบบเนทีฟไม่สำเร็จ: พาธ journal ที่ได้ไม่ใช่ UTF-8 ที่ถูกต้อง

journal.cli.journal.indexer.argument.argument = พบอาร์กิวเมนต์ที่ไม่คาดไว้

journal.cli.journal.indexer.argument.budget = { $budget_seconds_flag } ต้องระบุจำนวนบวก

journal.cli.journal.indexer.argument.drain = { $drain_flag } ต้องใช้ร่วมกับ { $apply_flag }

journal.cli.journal.indexer.argument.duplicate = พบอาร์กิวเมนต์ที่ไม่คาดไว้หรือซ้ำ

journal.cli.journal.indexer.argument.file = { $rescan_file_flag } ต้องระบุ { $path }

journal.cli.journal.indexer.argument.ios = ใช้ไม่ได้บน { $ios }

journal.cli.journal.indexer.argument.missing.agent = { $agent_flag } ต้องระบุ { $agent }

journal.cli.journal.indexer.argument.missing.day = { $day_flag } ต้องระบุ { $day }

journal.cli.journal.indexer.argument.missing.day.from = { $day_from_flag } ต้องระบุ { $day }

journal.cli.journal.indexer.argument.missing.day.to = { $day_to_flag } ต้องระบุ { $day }

journal.cli.journal.indexer.argument.missing.facet = { $facet_flag } ต้องระบุ { $facet }

journal.cli.journal.indexer.argument.missing.limit = { $limit_flag } ต้องระบุจำนวนเต็มไม่ติดลบ

journal.cli.journal.indexer.argument.missing.offset = { $offset_flag } ต้องระบุจำนวนเต็มไม่ติดลบ

journal.cli.journal.indexer.argument.missing.stream = { $stream_flag } ต้องระบุ { $stream }

journal.cli.journal.indexer.argument.missing.top = { $top_flag } ต้องระบุจำนวนเต็มไม่ติดลบ

journal.cli.journal.indexer.argument.rescan.conflict = ใช้ { $rescan_file_flag } ร่วมกับ { $rescan_flag } หรือ { $rescan_full_flag } ไม่ได้

journal.cli.journal.indexer.argument.unsupported = ไม่รองรับไฟล์นี้

journal.cli.journal.indexer.build.building = การสร้างดัชนี: กำลังสร้าง

journal.cli.journal.indexer.build.complete = การสร้างดัชนี: เสร็จแล้ว

journal.cli.journal.indexer.build.unknown = การสร้างดัชนี: ไม่ทราบสถานะ

journal.cli.journal.indexer.calendar.at = บรรทัดที่ { $line }: { $reason }

journal.cli.journal.indexer.calendar.import = ข้ามโน้ตปฏิทินใน { $rel }: { $error }

journal.cli.journal.indexer.calendar.line.repeat = โน้ตปฏิทินบรรทัดที่ { $line } มีเหตุการณ์ซ้ำ

journal.cli.journal.indexer.calendar.line.skip = ข้ามโน้ตปฏิทินบรรทัดที่ { $line }: { $reason }

journal.cli.journal.indexer.calendar.segment = ข้ามโน้ตปฏิทิน: { $rel } ไม่อยู่ในช่วงใด

journal.cli.journal.indexer.calendar.settings = จะแสดงเหตุการณ์ปฏิทินใน { $path } เมื่ออ่านไฟล์การตั้งค่าได้: { $error }

journal.cli.journal.indexer.calendar.source = อ่านโน้ตปฏิทินจากสตรีมข้อมูลปฏิทินและข้อมูลนำเข้าจากปฏิทินเท่านั้น: { $rel }

journal.cli.journal.indexer.calendar.unlisted = ไม่แสดงโน้ตปฏิทินใน { $path }: { $reason }

journal.cli.journal.indexer.calendar.validation.account.must.be.a.string.or.null = { $account_field } ต้องเป็นสตริงหรือ { $null_key }

journal.cli.journal.indexer.calendar.validation.all.day.must.be.true.or.false = { $all_day_field } ต้องเป็น { $true_key } หรือ { $false_key }

journal.cli.journal.indexer.calendar.validation.attendee.status.must.be.a.string.or.null = { $status_field } ของผู้เข้าร่วมต้องเป็นสตริงหรือ { $null_key }

journal.cli.journal.indexer.calendar.validation.attendee.you.must.be.true.or.false = { $you_field } ของผู้เข้าร่วมต้องเป็น { $true_key } หรือ { $false_key }

journal.cli.journal.indexer.calendar.validation.attendees.must.be.an.array = { $attendees_field } ต้องเป็นอาร์เรย์

journal.cli.journal.indexer.calendar.validation.change.must.be.added.changed.or.removed = { $change_field } ต้องเป็น { $added_changed_or_removed_key }

journal.cli.journal.indexer.calendar.validation.changed.at.falls.outside.the.segment.window = { $changed_at_field } อยู่นอกกรอบเวลาของช่วง

journal.cli.journal.indexer.calendar.validation.changed.at.must.be.a.time.with.an.offset = { $changed_at_field } ต้องเป็นเวลาที่ระบุค่าชดเชย

journal.cli.journal.indexer.calendar.validation.each.attendee.must.be.an.object = ผู้เข้าร่วมแต่ละรายต้องเป็นออบเจ็กต์

journal.cli.journal.indexer.calendar.validation.end.cannot.be.read.as.a.date.or.time = อ่าน { $end_field } เป็นวันที่หรือเวลาไม่ได้

journal.cli.journal.indexer.calendar.validation.end.is.before.start = { $end_field } อยู่ก่อนเวลาเริ่ม

journal.cli.journal.indexer.calendar.validation.end.must.be.a.string.or.null = { $end_field } ต้องเป็นสตริงหรือ { $null_key }

journal.cli.journal.indexer.calendar.validation.event.and.occurrence.repeat.an.earlier.line = { $event_field } และครั้งที่เกิดซ้ำกันกับบรรทัดก่อนหน้า

journal.cli.journal.indexer.calendar.validation.event.must.be.a.non.empty.string = { $event_field } ต้องเป็นสตริงที่ไม่ว่าง

journal.cli.journal.indexer.calendar.validation.expanded.must.be.true.when.present = หากมี { $expanded_field } ค่าต้องเป็น { $true_key }

journal.cli.journal.indexer.calendar.validation.field.missing = ไม่พบ { $key }

journal.cli.journal.indexer.calendar.validation.field.type = { $key } ต้องเป็นสตริงหรือ { $null_input }

journal.cli.journal.indexer.calendar.validation.file.encoding = ไฟล์ไม่ใช่ { $encoding }

journal.cli.journal.indexer.calendar.validation.file.holds.no.notes = ไฟล์ไม่มีโน้ต

journal.cli.journal.indexer.calendar.validation.file.lines = ไฟล์มีโน้ตมากกว่า 5,000 รายการ

journal.cli.journal.indexer.calendar.validation.file.size = ไฟล์มีขนาดเกิน 8 { $unit }

journal.cli.journal.indexer.calendar.validation.filename = ชื่อไฟล์ต้องเป็น { $prefix } ตามด้วยเลขฐานสิบหกตัวพิมพ์เล็ก 64 หลักและ { $suffix }

journal.cli.journal.indexer.calendar.validation.import.must.be.a.non.empty.string = { $import_field } ต้องเป็นสตริงที่ไม่ว่าง

journal.cli.journal.indexer.calendar.validation.imported.at.must.be.a.time.with.an.offset = { $imported_at_key } ต้องเป็นเวลาที่ระบุค่าชดเชย

journal.cli.journal.indexer.calendar.validation.line.is.empty = บรรทัดว่าง

journal.cli.journal.indexer.calendar.validation.line.is.not.a.json.object = บรรทัดนี้ไม่ใช่ออบเจ็กต์ { $json_key }

journal.cli.journal.indexer.calendar.validation.occurrence.cannot.be.read.as.a.date.or.time = อ่าน { $occurrence_field } เป็นวันที่หรือเวลาไม่ได้

journal.cli.journal.indexer.calendar.validation.occurrence.must.be.a.string.or.null = { $occurrence_field } ต้องเป็นสตริงหรือ { $null_key }

journal.cli.journal.indexer.calendar.validation.organizer.must.be.an.object.or.null = { $organizer_field } ต้องเป็นออบเจ็กต์หรือ { $null_key }

journal.cli.journal.indexer.calendar.validation.person.field = { $what } { $key } ต้องเป็นสตริงหรือ { $null_input }

journal.cli.journal.indexer.calendar.validation.segment.grid = ช่วงต้องระบุหน้าต่างเวลา 300 วินาทีหนึ่งช่วงตามตารางเวลาของ journal

journal.cli.journal.indexer.calendar.validation.segment.must.name.a.span.on.its.day = ช่วงต้องระบุช่วงเวลาภายในวันนั้น

journal.cli.journal.indexer.calendar.validation.start.and.end.must.be.dates.exactly.when.all.day.is.true = { $start_field } และ { $end_field } ต้องเป็นวันที่ก็ต่อเมื่อ { $all_day_field } เป็น { $true_key }

journal.cli.journal.indexer.calendar.validation.start.and.end.must.both.carry.an.offset.or.both.have.none = { $start_field } และ { $end_field } ต้องระบุค่าชดเชยทั้งคู่ หรือไม่ระบุทั้งคู่

journal.cli.journal.indexer.calendar.validation.start.cannot.be.read.as.a.date.or.time = อ่าน { $start_field } เป็นวันที่หรือเวลาไม่ได้

journal.cli.journal.indexer.calendar.validation.start.is.missing = ไม่พบ { $start_field }

journal.cli.journal.indexer.calendar.validation.version = { $v_field } ต้องเป็น 1

journal.cli.journal.indexer.chunker.activity = ไม่รองรับรุ่นของข้อมูลกิจกรรมเดสก์ท็อป

journal.cli.journal.indexer.chunker.calendar = ข้ามโน้ตปฏิทิน: { $reason }

journal.cli.journal.indexer.chunker.lines = { $collapsed ->
    *[other] ยุบช่องว่างในบรรทัด Markdown ที่ยาวเกินไป { $collapsed } บรรทัดระหว่างสร้างดัชนี
    }

journal.cli.journal.indexer.classification.absent = การจัดหมวดหมู่: ไม่มีฐานข้อมูล

journal.cli.journal.indexer.classification.complete = การจัดหมวดหมู่: เสร็จแล้ว (ประมวลผล { $processed } ยังไม่ได้จัดหมวดหมู่ { $unclassified })

journal.cli.journal.indexer.classification.incomplete = การจัดหมวดหมู่: ไฟล์ประกอบไม่สมบูรณ์ที่ตำแหน่ง "{ $cursor }" (รัน "{ $repair }")

journal.cli.journal.indexer.classification.mismatch = การจัดหมวดหมู่: จำนวนรายการที่ครอบคลุมไม่ตรงกันที่ตำแหน่ง "{ $cursor }" (ประมวลผล { $processed } เหลือ { $remaining } ขาด { $missing } ยังไม่ได้จัดหมวดหมู่ { $unclassified })

journal.cli.journal.indexer.classification.missing = { $missing ->
    *[other] จำนวนส่วนข้อมูลที่จัดหมวดหมู่ไม่ตรงกัน: ขาด { $missing } แถว
    }

journal.cli.journal.indexer.classification.progress = การจัดหมวดหมู่: กำลังทำงานที่ตำแหน่ง "{ $cursor }" (ประมวลผล { $processed } เหลือ { $remaining } ขาด { $missing } ยังไม่ได้จัดหมวดหมู่ { $unclassified })

journal.cli.journal.indexer.classification.stall = การเติมหมวดหมู่ของส่วนข้อมูลย้อนหลังหยุดค้าง: { $err }

journal.cli.journal.indexer.classification.stalled = การจัดหมวดหมู่: ค้างที่ "{ $path }" (ประมวลผล { $processed } เหลือ { $remaining } ขาด { $missing } ยังไม่ได้จัดหมวดหมู่ { $unclassified })

journal.cli.journal.indexer.classification.unready = การจัดหมวดหมู่: ยังไม่พร้อมที่ตำแหน่ง "{ $cursor }" (รัน "{ $repair_command }")

journal.cli.journal.indexer.database.absent = ดัชนี: ไม่มี

journal.cli.journal.indexer.database.files = ไฟล์: อยู่บนดิสก์ { $discovered } ทำดัชนีแล้ว { $indexed } เป็นปัจจุบัน { $current } ล้าสมัย { $stale } หายไป { $missing } ไม่สำเร็จ { $failed } ไม่มีรายการกำกับ { $orphaned } เก็บไว้จนกว่าจะสแกนใหม่ทั้งหมด { $retained } ทำดัชนีไม่ได้แล้วแต่ยังอยู่ในการค้นหา { $ineligible_rows } อ่านไม่ได้ { $unreadable } ทำดัชนีไม่ได้ { $ineligible }

journal.cli.journal.indexer.database.present = ดัชนี: มีอยู่

journal.cli.journal.indexer.database.sqlite = ไม่ใช่ฐานข้อมูล { $sqlite }

journal.cli.journal.indexer.database.unreadable = ดัชนี: อ่านไม่ได้ ({ $reason })

journal.cli.journal.indexer.discovery.listing = ไล่ดูพาธตามรูปแบบ glob ไม่สำเร็จ: อ่าน "{ $path }" แล้วเกิดข้อผิดพลาด: { $error }

journal.cli.journal.indexer.discovery.pattern = รูปแบบ glob ไม่ถูกต้อง: { $error }

journal.cli.journal.indexer.discovery.prefix = พาธที่พบ { $path } ไม่อยู่ใต้ราก { $root }

journal.cli.journal.indexer.discovery.relative = พาธที่พบไม่ใช่ { $encoding } ที่ถูกต้อง: { $path }

journal.cli.journal.indexer.discovery.root = รากของ glob ไม่ใช่ { $encoding } ที่ถูกต้อง: { $path }

journal.cli.journal.indexer.drain.result = { $processed ->
    *[other] อัปเดตการค้นหาแล้ว { $processed } รายการ ไม่สำเร็จ { $failed } รายการ { $remaining } { $remaining ->
            *[other] รายการยังอยู่ในคิว
        }
    }

journal.cli.journal.indexer.edge.blob = แถวของเส้นเชื่อมมีค่า blob ที่ไม่รองรับ

journal.cli.journal.indexer.edge.day = วันที่ของเส้นเชื่อมไม่ถูกต้อง: { $day }

journal.cli.journal.indexer.edge.dst = แถวของเส้นเชื่อมต้องมีสตริง { $dst_field } ที่ไม่ว่าง

journal.cli.journal.indexer.edge.event = เวลาของเหตุการณ์อยู่นอกช่วง { $integer }

journal.cli.journal.indexer.edge.integer = ฟิลด์จำนวนเต็ม { $field } ของเส้นเชื่อมอยู่นอกช่วง { $integer }

journal.cli.journal.indexer.edge.json = แยกวิเคราะห์ { $json } ต้นทางของเส้นเชื่อมที่ { $path } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.edge.kind = ไม่รู้จักชนิดของเส้นเชื่อม: { $kind }

journal.cli.journal.indexer.edge.path = พาธของข้อมูลที่พบไม่ถูกต้อง: { $path }

journal.cli.journal.indexer.edge.payload = เพย์โหลด { $source } ต้องเป็นออบเจ็กต์ { $json } แต่ได้ { $value_type }

journal.cli.journal.indexer.edge.refresh = ข้ามการรีเฟรชเส้นเชื่อมของ { $rel }: { $error }

journal.cli.journal.indexer.edge.relation = ความสัมพันธ์ของข้อมูลที่พบไม่มี { $kind_field }

journal.cli.journal.indexer.edge.segment.day = วันที่ของช่วงไม่ถูกต้อง: { $day }

journal.cli.journal.indexer.edge.segment.key = คีย์ของช่วงไม่ถูกต้อง: { $segment }

journal.cli.journal.indexer.edge.segment.time = เวลาของช่วงอยู่นอกช่วง { $integer }

journal.cli.journal.indexer.edge.src = แถวของเส้นเชื่อมต้องมีสตริง { $src_field } ที่ไม่ว่าง

journal.cli.journal.indexer.edge.string = ให้ผลแบบ { $python } สำหรับค่า { $field } ชนิด { $value_type } ไม่ได้

journal.cli.journal.indexer.edge.target = { $target_field } ของความสัมพันธ์ในข้อมูลที่พบต้องเป็นสตริงที่ไม่ว่าง

journal.cli.journal.indexer.edge.type = ชนิดของเส้นเชื่อมสำหรับ { $source } ต้องเป็นสตริง แต่ได้ { $value_type }

journal.cli.journal.indexer.edge.unsupported = ฟิลด์ { $field } ของเส้นเชื่อมไม่รองรับ { $value_type }

journal.cli.journal.indexer.error.file = rescan-file ไม่สำเร็จ: { $detail }

journal.cli.journal.indexer.error.rebuild = สร้างเส้นเชื่อมใหม่ไม่สำเร็จ: { $detail }

journal.cli.journal.indexer.error.reset = รีเซ็ตไม่สำเร็จ: { $detail }

journal.cli.journal.indexer.error.scan = สแกนไม่สำเร็จ: { $detail }

journal.cli.journal.indexer.files.activity.membership.insert = เพิ่มความเป็นสมาชิกของกิจกรรมสำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.activity.provenance.insert = เพิ่มข้อมูลที่มาของกิจกรรมสำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.calendar.listing = แสดงรายการปฏิทินสำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.calendar.note.insert = เพิ่มโน้ตปฏิทินสำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.chunk.group.offset.insert = เพิ่มค่าชดเชยของกลุ่มส่วนข้อมูลสำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.chunk.insert = เพิ่มส่วนข้อมูลสำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.chunk.source.mapping = จับคู่ส่วนข้อมูลกับต้นทางสำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.classification.insert = เพิ่มหมวดหมู่สำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.content.read = อ่านเนื้อหาของ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.facet = สแกนการประกาศ facet สำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.hidden = งดแสดง { $rel } ในการค้นหาชั่วคราว: { $cause }

journal.cli.journal.indexer.files.memory.chain.serialization = แปลงลำดับความทรงจำเป็นข้อมูลสำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.memory.missing = ไม่พบต้นฉบับความทรงจำที่ตรวจสอบแล้วสำหรับ { $rel }

journal.cli.journal.indexer.files.memory.origin.serialization = แปลงที่มาของความทรงจำเป็นข้อมูลสำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.memory.original.insert = เพิ่มต้นฉบับความทรงจำสำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.files.memory.utf = ต้นฉบับความทรงจำสำหรับ { $rel } ไม่ใช่ { $utf }: { $error }

journal.cli.journal.indexer.files.partial = งดแสดงบางส่วนของ { $rel } ในการค้นหาชั่วคราว: { $cause }

journal.cli.journal.indexer.files.screen.text.source.insert = เพิ่มแหล่งข้อความบนหน้าจอสำหรับ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.generation.locked = รุ่น: { $generation } (รุ่นนี้อ่านได้ถึง { $known } เขียนไม่ได้)

journal.cli.journal.indexer.generation.writable = รุ่น: { $generation } (รุ่นนี้อ่านได้ถึง { $known } เขียนได้)

journal.cli.journal.indexer.help.drain = Usage: { $syntax }{ $line_break }ใช้การอัปเดตการค้นหาที่อยู่ในคิว { $force_flag } รวมรายการที่เลื่อนการลองใหม่ด้วย{ $line_break }{ $budget_seconds_flag } หยุดประมวลผลคิวหลัง N วินาที เมื่อเหลือเวลาน้อยกว่า 300 วินาที จะยังไม่เริ่มอัปเดตทั้ง journal และงานจะอยู่ในคิวต่อ

journal.cli.journal.indexer.help.main = Usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $syntax_continuation_4 }

journal.cli.journal.indexer.help.path = Usage: { $syntax }

journal.cli.journal.indexer.help.status = Usage: { $syntax }

journal.cli.journal.indexer.hidden.activity = ระบุไม่ได้ว่ากิจกรรมนี้ซ่อนอยู่หรือไม่: อ่าน { $rel } ไม่ได้: { $error }

journal.cli.journal.indexer.hidden.damaged = ระบุไม่ได้ว่ากิจกรรมนี้ซ่อนอยู่หรือไม่: { $path } มีบรรทัดที่ไม่ใช่รายการ

journal.cli.journal.indexer.hidden.days = ระบุไม่ได้ว่าซ่อนข้อมูลร่างกายวันใดไว้: อ่าน { $path } ไม่ได้

journal.cli.journal.indexer.hidden.trash = ระบุไม่ได้ว่า journal กำลังสร้างอะไรขึ้นใหม่: { $error }

journal.cli.journal.indexer.hidden.week = ระบุไม่ได้ว่าหน้าสัปดาห์นี้ละรายการใดไว้: อ่าน { $path } ไม่ได้

journal.cli.journal.indexer.hidden.weeks = ระบุไม่ได้ว่าหน้าสัปดาห์ละรายการใดไว้: อ่าน { $path } ไม่ได้

journal.cli.journal.indexer.merge.commit = ดัชนีถูกต้อง เพียงแต่ยังไม่ได้ย่อขนาด: บันทึกผลการรวมส่วนของดัชนี { $fts } ไม่ได้: { $error }

journal.cli.journal.indexer.merge.failed = ดัชนีถูกต้อง เพียงแต่ยังไม่ได้ย่อขนาด: รวมส่วนของดัชนี { $fts } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.merge.start = ดัชนีถูกต้อง เพียงแต่ยังไม่ได้ย่อขนาด: เริ่มธุรกรรมรวมส่วนของดัชนี { $fts } ไม่ได้: { $error }

journal.cli.journal.indexer.migration.child = การย้ายข้อมูลรวมของช่วงคง { $rel_segment } ไว้: ไฟล์ย่อยไม่เป็นปัจจุบัน: { $rel }

journal.cli.journal.indexer.migration.discovery = การย้ายข้อมูลรวมของช่วงคง { $rel_segment } ไว้: ค้นหา talent ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.migration.files = ยังมีไฟล์ดัชนีอยู่หลังย้ายข้อมูล: { $paths }

journal.cli.journal.indexer.migration.mtime = การย้ายข้อมูลรวมของช่วงคง { $rel_segment } ไว้: อ่าน mtime ของ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.migration.retained = การย้ายข้อมูลรวมของช่วงคง { $rel } ไว้: { $error }

journal.cli.journal.indexer.migration.unclassified = การย้ายข้อมูลรวมของช่วงคง { $rel_segment } ไว้: Markdown ของ talent ที่ยังไม่ได้จัดหมวดหมู่ { $rel }

journal.cli.journal.indexer.original.incomplete = ต้นฉบับความทรงจำของ { $rel } ไม่สมบูรณ์: { $state }

journal.cli.journal.indexer.original.retained = ตรวจต้นฉบับความทรงจำของ { $rel } ไม่ได้ จึงเก็บดัชนีในแคชไว้: { $state }

journal.cli.journal.indexer.original.state.absent = ไม่มี

journal.cli.journal.indexer.original.state.corrupt = เสียหาย

journal.cli.journal.indexer.original.state.deleted = ลบแล้ว

journal.cli.journal.indexer.original.state.ready = พร้อม

journal.cli.journal.indexer.original.state.staged = เตรียมไว้แล้ว

journal.cli.journal.indexer.original.state.unavailable = ใช้ไม่ได้ ({ $detail })

journal.cli.journal.indexer.original.state.unready = ยังไม่พร้อม

journal.cli.journal.indexer.path.ready = การค้นหาพาธ: พร้อม

journal.cli.journal.indexer.path.unready = การค้นหาพาธ: ยังไม่พร้อม

journal.cli.journal.indexer.progress.absent = การจัดหมวดหมู่: ไม่มี

journal.cli.journal.indexer.progress.complete = การจัดหมวดหมู่: เสร็จแล้ว

journal.cli.journal.indexer.progress.incomplete = การจัดหมวดหมู่: ไม่สมบูรณ์

journal.cli.journal.indexer.progress.stalled = การจัดหมวดหมู่: ค้างที่ { $path }

journal.cli.journal.indexer.progress.unknown = การจัดหมวดหมู่: ค้างที่พาธที่ไม่ทราบ

journal.cli.journal.indexer.query.absent = ไม่มีดัชนีของ journal: { $path }

journal.cli.journal.indexer.query.column.agent = เอเจนต์

journal.cli.journal.indexer.query.column.day = วัน

journal.cli.journal.indexer.query.column.facet = facet

journal.cli.journal.indexer.query.empty = ดัชนีของ journal ว่าง: { $path }

journal.cli.journal.indexer.query.error = { $command }: { $detail }

journal.cli.journal.indexer.query.input = อ่าน stdin ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.query.locked = ดัชนีของ journal ถูกล็อก ({ $path }): { $detail }

journal.cli.journal.indexer.query.more = ... อีก +{ $remaining } รายการ

journal.cli.journal.indexer.query.none = ไม่พบผลลัพธ์

journal.cli.journal.indexer.query.output = เขียน stdout ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.query.owner = การค้นหาความเชื่อมโยงต้องให้เจ้าของดำเนินการ

journal.cli.journal.indexer.query.prompt = ค้นหา>

journal.cli.journal.indexer.query.showing = { $total ->
    *[other] แสดงผลลัพธ์ { $first }-{ $last } จาก { $total } รายการ
    }

journal.cli.journal.indexer.query.total = { $total ->
   *[other] รวม: ส่วนข้อมูล { $total } รายการ
}

journal.cli.journal.indexer.query.unreadable = อ่านดัชนีของ journal ไม่ได้ ({ $path }): { $detail }

journal.cli.journal.indexer.receipt.absent = การสแกนล่าสุด: ไม่มีบันทึก

journal.cli.journal.indexer.receipt.full.finished = การสแกนล่าสุด: สแกนทั้งหมดเมื่อ { $time } ทำดัชนี { $indexed } นำออก { $removed } ไม่สำเร็จ { $failed }

journal.cli.journal.indexer.receipt.full.stopped = การสแกนล่าสุด: สแกนทั้งหมดเมื่อ { $time } หยุด: { $error }

journal.cli.journal.indexer.receipt.light.finished = การสแกนล่าสุด: สแกนแบบเบาเมื่อ { $time } ทำดัชนี { $indexed } นำออก { $removed } ไม่สำเร็จ { $failed }

journal.cli.journal.indexer.receipt.light.stopped = การสแกนล่าสุด: สแกนแบบเบาเมื่อ { $time } หยุด: { $error }

journal.cli.journal.indexer.rel.absolute = { $rel } ต้องเป็นพาธ { $rel } ที่อ้างอิงจาก journal

journal.cli.journal.indexer.rel.backslash = { $rel } ต้องใช้ตัวคั่นแบบ { $posix }

journal.cli.journal.indexer.rel.empty = { $rel } ต้องไม่ว่าง

journal.cli.journal.indexer.rel.invalidcomponent = { $rel } ต้องไม่มีส่วนประกอบที่ว่าง เป็น { $current_component } หรือเป็น { $parent_component }

journal.cli.journal.indexer.rel.trash = { $rel } ต้องไม่ชี้ไปที่ถังขยะ

journal.cli.journal.indexer.scan.calendar.invites = ยังไม่ได้เชื่อมคำเชิญในปฏิทิน: { $error }

journal.cli.journal.indexer.scan.connections = การสแกนใหม่นี้ไม่ได้เพิ่มความเชื่อมโยงใหม่ รัน { $rebuild_command } เพื่ออัปเดตรายการที่ยังรอตรวจ

journal.cli.journal.indexer.scan.connections.failed = ยังไม่ได้ตรวจความเชื่อมโยงเทียบกับการเปลี่ยนแปลงของเอนทิตี: { $error }

journal.cli.journal.indexer.scan.deferred = การตรวจค้นหาทั้งหมดกำลังจัดการการเปลี่ยนแปลงเหล่านี้อยู่ การตรวจครั้งนี้จึงปล่อยให้การตรวจนั้นทำต่อ รัน { $status_command } เพื่อดูรายละเอียด

journal.cli.journal.indexer.scan.edge.skip = ข้ามการดึงเส้นเชื่อมสำหรับ { $rel }: { $error }

journal.cli.journal.indexer.scan.failed = { $indexed ->
    *[other] ทำดัชนี { $indexed } ไฟล์ นำออก { $removed } ข้าม { $skipped } ไม่สำเร็จ { $failed }
    }

journal.cli.journal.indexer.scan.failure = { $failed ->
    *[other] { $command }: ทำดัชนีการอัปเดต { $failed } รายการไม่ได้ ดูคำเตือนด้านบน
    }

journal.cli.journal.indexer.scan.invalid.segment = ข้ามการดึงเส้นเชื่อมสำหรับ { $rel }: คีย์ของช่วง { $segment } ไม่ถูกต้อง

journal.cli.journal.indexer.scan.mtime = อ่าน mtime ของ { $rel } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.scan.retained = { $count ->
    *[other] การสแกนแบบเบาคงแถวที่ล้าสมัย { $count } แถวสำหรับวันที่ { $day } ไว้ เพราะไม่พบไฟล์ในวันนั้น รันอีกครั้งด้วย { $full_flag } เพื่อนำแถวเหล่านี้ออก
    }

journal.cli.journal.indexer.scan.summary = { $indexed ->
    *[other] ทำดัชนี { $indexed } ไฟล์ นำออก { $removed } ข้าม { $skipped }
    }

journal.cli.journal.indexer.speaker.duplicate = ข้อความถอดเสียงของเส้นเชื่อมผู้พูดมี { $field } { $sentence } ซ้ำสำหรับ { $composite_id }

journal.cli.journal.indexer.speaker.missing = ไม่พบข้อความถอดเสียงของเส้นเชื่อมผู้พูดสำหรับ { $composite_id }

journal.cli.journal.indexer.speaker.unresolved = ยังระบุข้อความถอดเสียงของเส้นเชื่อมผู้พูดสำหรับ { $composite_id } ไม่ได้

journal.cli.journal.indexer.status.check = การตรวจการค้นหาล่าสุด: เมื่อ { $time } ทำดัชนี { $indexed } นำออก { $removed }

journal.cli.journal.indexer.status.check.absent = การตรวจการค้นหาล่าสุด: ไม่มีบันทึก

journal.cli.journal.indexer.status.check.overdue = การตรวจการค้นหาล่าสุด: เกินกำหนด มีการตรวจอีกครั้งหลังจากนั้นแต่ยังไม่เสร็จ

journal.cli.journal.indexer.status.failure = ไม่สำเร็จ: { $reason }

journal.cli.journal.indexer.status.health = สถานะ: { $state } ({ $description })

journal.cli.journal.indexer.status.queued = อยู่ในคิว: { $queued }

journal.cli.journal.indexer.status.removals = การนำออกที่ยังรออยู่: { $removals }

journal.cli.journal.indexer.status.wait.days = รายการในคิวที่เก่าที่สุด: รอมา { $days } วัน { $hours } ชม.

journal.cli.journal.indexer.status.wait.hours = รายการในคิวที่เก่าที่สุด: รอมา { $hours } ชม. { $minutes } นาที

journal.cli.journal.indexer.status.wait.minutes = รายการในคิวที่เก่าที่สุด: รอมา { $minutes } นาที

journal.cli.journal.indexer.status.wait.seconds = รายการในคิวที่เก่าที่สุด: รอมา { $seconds } วินาที

journal.cli.journal.indexer.store.admission = ตัวเขียนดัชนีรับ { $operation } ไม่สำเร็จ: { $cause }

journal.cli.journal.indexer.store.busy = ตัวเขียนดัชนีไม่ว่างสำหรับ { $operation }: { $cause }

journal.cli.journal.indexer.store.encoding = พาธไม่ใช่ { $encoding } ที่ถูกต้อง: { $path }

journal.cli.journal.indexer.store.generation = ดัชนีการค้นหาถูกเขียนโดย { $brand } รุ่นใหม่กว่า (ดัชนีรุ่น { $found } ส่วนรุ่นนี้อ่านได้ถึง { $known }) รุ่นนี้จึงคงดัชนีไว้ตามเดิม

journal.cli.journal.indexer.store.lookup.cause = { $lookup_command }: { $cause }

journal.cli.journal.indexer.store.missing = ไม่พบไฟล์: { $path }

journal.cli.journal.indexer.store.original = ตรวจต้นฉบับความทรงจำที่ { $path } ไม่ได้ จึงเก็บดัชนีในแคชไว้ ลองอีกครั้งเมื่ออ่านต้นทางได้: { $detail }

journal.cli.journal.indexer.store.outside = ไฟล์อยู่นอกไดเรกทอรี journal: { $path }

journal.cli.journal.indexer.stream.json = จัดการตัวระบุสตรีมข้อมูลแบบ { $syntax } สำหรับ { $path } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.stream.path = จัดการพาธตัวระบุสตรีมข้อมูลสำหรับ { $rel_segment } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.stream.read = อ่านตัวระบุสตรีมข้อมูลสำหรับ { $path } ไม่สำเร็จ: { $error }

journal.cli.journal.indexer.warning = คำเตือน: { $warning }

journal.cli.journal.init.already.done = journal ของคุณตั้งค่าเสร็จแล้ว รัน { $cmd } เพื่อตรวจสอบ

journal.cli.journal.init.cancelled = ยกเลิกการตั้งค่าแล้ว

journal.cli.journal.init.error.request = คำขอตั้งค่าไม่สำเร็จ: { $message }

journal.cli.journal.init.error.utf8 = อาร์กิวเมนต์ของ { $cmd } ต้องเป็น UTF-8 ที่ถูกต้อง

journal.cli.journal.init.finalized = ตั้งค่าเสร็จสมบูรณ์แล้ว

journal.cli.journal.init.help = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }ตั้งค่า journal ใหม่จากเทอร์มินัลโดยไม่ต้องเปิดเบราว์เซอร์{ $line_break }{ $line_break }คำสั่งย่อย:{ $line_break }  { $sub_status }    แสดงความคืบหน้าการตั้งค่าปัจจุบันและเครื่องหมาย{ $line_break }  { $sub_mark }      แสดงหรือสร้างเครื่องหมายที่เสนอใหม่{ $line_break }  { $sub_lock }      ล็อกเครื่องหมายที่เสนออย่างถาวร{ $line_break }  { $sub_thinking }  บันทึกตัวเลือกการคิด ({ $choices }){ $line_break }  { $sub_finalize }  เสร็จสิ้นการตั้งค่า (ไม่บังคับ { $flag_tz }){ $line_break }{ $line_break }ตัวเลือกการคิด:{ $line_break }  { $tok_local }         รันโมเดลบนคอมพิวเตอร์เครื่องนี้{ $line_break }  { $tok_byo }           ใช้โมเดลของคุณเอง{ $line_break }  { $tok_conf }  ใช้ confidential processing{ $line_break }  { $tok_later }         เลือกภายหลัง{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }  { $flag_accept }      ล็อกเครื่องหมายที่เสนอในปัจจุบันหรือที่สร้างใหม่{ $line_break }  { $flag_prop }  ล็อกรหัสข้อเสนอที่ระบุ{ $line_break }  { $flag_think }     เลือกการคิด ({ $choices }){ $line_break }  { $flag_tz }     กำหนดชื่อเขตเวลาแบบ IANA{ $line_break }  { $flag_json }             แสดงผลเป็นข้อมูลที่เครื่องอ่านได้

journal.cli.journal.init.mark.already.locked = เครื่องหมายของ journal ของคุณถูกล็อกแล้ว จึงสร้างใหม่ไม่ได้

journal.cli.journal.init.mark.conflict = ข้อเสนอเครื่องหมายนั้นไม่เป็นปัจจุบันแล้ว รัน { $cmd } เพื่อดูรหัสข้อเสนอปัจจุบัน

journal.cli.journal.init.mark.locked = ล็อกเครื่องหมายแล้ว: { $mark }

journal.cli.journal.init.mark.locked.mismatch = เครื่องหมายของ journal ของคุณถูกล็อกไว้กับรหัสอื่นแล้ว ({ $current })

journal.cli.journal.init.noninteractive.mark = เครื่องหมายของ journal ของคุณยังไม่ถูกล็อก ส่ง { $flag_a } หรือ { $flag_b } หรือรัน { $cmd } ก่อน

journal.cli.journal.init.noninteractive.thinking = ยังไม่มีตัวเลือกการคิดที่บันทึกไว้ ส่ง { $flag }

journal.cli.journal.init.partial.mark.locked = หมายเหตุ: เครื่องหมายของ journal ของคุณถูกล็อกถาวรแล้ว ({ $mark })

journal.cli.journal.init.prompt.mark = ล็อกเครื่องหมายนี้ สร้างใหม่ หรือออก? { $keys }:

journal.cli.journal.init.prompt.mark.invalid = ป้อน { $lock } เพื่อล็อก { $regen } เพื่อสร้างใหม่ หรือ { $quit } เพื่อออก

journal.cli.journal.init.prompt.thinking = เลือกการคิด ({ $tok_local }, { $tok_byo }, { $tok_conf }, { $tok_later }):

journal.cli.journal.init.prompt.timezone = เขตเวลา (ชื่อแบบ IANA กด Enter เพื่อใช้ค่าปัจจุบัน):

journal.cli.journal.init.recovery.paused = journal ของคุณพักอยู่ระหว่างการกู้คืน รัน { $cmd } เพื่อตรวจสอบ

journal.cli.journal.init.status.done = การตั้งค่า: เสร็จสมบูรณ์

journal.cli.journal.init.status.mark.locked = เครื่องหมาย (ล็อกแล้ว): { $mark }

journal.cli.journal.init.status.mark.proposed = เครื่องหมาย (เสนอไว้): { $mark }

journal.cli.journal.init.status.mark.unavailable = เครื่องหมาย: ใช้งานไม่ได้ตอนนี้

journal.cli.journal.init.status.mark.uncommitted = เครื่องหมาย: ยังไม่ได้ตั้งค่า

journal.cli.journal.init.status.pending = การตั้งค่า: ยังไม่เสร็จ

journal.cli.journal.init.status.proposal = รหัสข้อเสนอ: { $id }

journal.cli.journal.init.status.recovery = การตั้งค่า: พักอยู่ระหว่างการกู้คืน ({ $state })

journal.cli.journal.init.status.thinking.saved = การคิด: { $choice }

journal.cli.journal.init.status.thinking.unset = การคิด: ยังไม่ได้เลือก

journal.cli.journal.init.thinking.download.failed = บันทึกตัวเลือกการคิด { $local } แล้ว แต่การดาวน์โหลดโมเดลไม่เริ่มทำงาน: { $detail }

journal.cli.journal.init.thinking.label.byo = โมเดลของคุณเอง

journal.cli.journal.init.thinking.label.confidential = confidential processing

journal.cli.journal.init.thinking.local.unavailable = การคิดบนเครื่องใช้บนคอมพิวเตอร์เครื่องนี้ไม่ได้ เลือกอย่างใดอย่างหนึ่งจาก: { $tok_byo } (โมเดลของคุณเอง) { $tok_conf } (confidential processing) หรือ { $tok_later }

journal.cli.journal.init.thinking.saved = บันทึกตัวเลือกการคิดแล้ว: { $choice }

journal.cli.journal.init.usage.flags.conflict = เลือกใช้ { $flag_a } หรือ { $flag_b } อย่างใดอย่างหนึ่ง ห้ามใช้ทั้งคู่

journal.cli.journal.init.usage.invalid.thinking = ไม่รู้จักตัวเลือกการคิด "{ $choice }" ตัวเลือกที่ใช้ได้: { $tok_local }, { $tok_byo } (โมเดลของคุณเอง) { $tok_conf } (confidential processing) หรือ { $tok_later }

journal.cli.journal.init.usage.missing.proposal = ส่งรหัสข้อเสนอจาก { $cmd }

journal.cli.journal.init.usage.missing.thinking = เลือกตัวเลือกการคิด: { $tok_local }, { $tok_byo } (โมเดลของคุณเอง) { $tok_conf } (confidential processing) หรือ { $tok_later }

journal.cli.journal.init.usage.missing.value = ไม่ได้ระบุค่าสำหรับ { $flag }

journal.cli.journal.init.usage.unknown = ไม่รู้จักตัวเลือกหรืออาร์กิวเมนต์สำหรับ { $cmd }: { $arg }

journal.cli.journal.local.directory = ไม่ใช่ไดเรกทอรีจริง: { $path }

journal.cli.journal.local.failure = { $invocation } { $token }: { $message }

journal.cli.journal.local.resolution.config = ระบุ journal ไม่สำเร็จ: ถอดรหัสการกำหนดค่าไม่ได้

journal.cli.journal.local.resolution.home = ระบุ journal ไม่สำเร็จ: ใช้โฮมไดเรกทอรีไม่ได้

journal.cli.journal.local.unknown = ไม่รู้จักการทำงานภายในเครื่องนี้

journal.cli.journal.lock.argument = พบอาร์กิวเมนต์ที่ไม่คาดไว้

journal.cli.journal.lock.failed = ล้าง PIN แดชบอร์ดไม่ได้ ลองอีกครั้ง

journal.cli.journal.lock.help = Usage: { $syntax }{ $line_break }{ $line_break }ล้าง PIN แดชบอร์ดของ journal นี้

journal.cli.journal.lock.off = PIN แดชบอร์ดปิดอยู่

journal.cli.journal.notify.error.facet = { $invocation }: ข้อผิดพลาด: ไม่รองรับ { $option } แล้ว ให้ระบุ facet ใน { $action_flag } เช่น { $action_flag } { $example }

journal.cli.journal.notify.error.integer = { $invocation }: ข้อผิดพลาด: อาร์กิวเมนต์ { $auto_dismiss_flag } มีค่าจำนวนเต็มไม่ถูกต้อง: "{ $value }"

journal.cli.journal.notify.error.message = { $invocation }: ข้อผิดพลาด: ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $positional }

journal.cli.journal.notify.error.unknown = { $invocation }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์: { $token }

journal.cli.journal.notify.error.value = { $invocation }: ข้อผิดพลาด: { $option } ต้องมีอาร์กิวเมนต์หนึ่งค่า

journal.cli.journal.notify.failed = ส่งการแจ้งเตือนไม่สำเร็จ ({ $channel } กำลังทำงานอยู่?)

journal.cli.journal.notify.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                  { $message_options }{ $line_break }{ $line_break }ส่งการแจ้งเตือนผ่าน { $channel }{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $positional }ข้อความแจ้งเตือน{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $indent_2 }{ $title_option }{ $gap_9 }ชื่อเรื่องการแจ้งเตือน{ $line_break }{ $indent_2 }{ $icon_option }{ $gap_11 }ชื่อไอคอน { $icon_set } (ค่าเริ่มต้น: { $mailbox }){ $line_break }{ $indent_2 }{ $event_option }{ $gap_9 }ชื่อเหตุการณ์ (ค่าเริ่มต้น: { $default_show }{ $line_break }{ $indent_2 }{ $action_option }{ $gap_7 }พาธ URL ที่จะเปิดเมื่อคลิก{ $line_break }{ $indent_2 }{ $app_option }{ $gap_13 }ชื่อแอปต้นทาง{ $line_break }{ $indent_2 }{ $badge_option }{ $gap_9 }ข้อความหรือตัวเลขบนป้าย{ $line_break }{ $syntax_continuation_18 }{ $line_break }                        ปิดการแจ้งเตือนเองหลัง N มิลลิวินาที{ $line_break }{ $indent_2 }{ $no_dismiss_option }{ $gap_10 }ไม่ให้ปิดการแจ้งเตือน{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }แสดงเอาต์พุตแบบละเอียด{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }เปิดบันทึกดีบัก

journal.cli.journal.notify.sent = ส่งการแจ้งเตือนแล้ว

journal.cli.journal.notify.utf8 = journal notify แบบเนทีฟไม่สำเร็จ: อาร์กิวเมนต์ของเจ้าของไม่ใช่ UTF-8 ที่ถูกต้อง

journal.cli.journal.process.admission = อนุญาตให้กระบวนการ journal ทำงานไม่สำเร็จ: { $detail }

journal.cli.journal.process.body = เริ่มโปรเซส journal แบบเนทีฟไม่สำเร็จ: ไม่มีส่วนทำงานแบบเนทีฟสำหรับ { $token }

journal.cli.journal.process.launch = เริ่มโปรเซส journal แบบเนทีฟไม่สำเร็จ: { $error }

journal.cli.journal.recovery.error.creds.field = ไฟล์ข้อมูลยืนยันตัวตนของพื้นที่จัดเก็บขาดฟิลด์ "{ $field }" หรือค่าไม่ถูกต้อง

journal.cli.journal.recovery.error.creds.json = อ่านไฟล์ข้อมูลยืนยันตัวตนของพื้นที่จัดเก็บเป็นอ็อบเจกต์ { $json } ไม่ได้

journal.cli.journal.recovery.error.creds.read = อ่านไฟล์ข้อมูลยืนยันตัวตนของพื้นที่จัดเก็บไม่ได้ ({ $reason })

journal.cli.journal.recovery.error.key.cancelled = ยกเลิกการป้อนคีย์กู้คืนแล้ว

journal.cli.journal.recovery.error.key.empty = คีย์กู้คืนว่างเปล่าไม่ได้

journal.cli.journal.recovery.error.key.large = ข้อมูลคีย์กู้คืนมีขนาดใหญ่เกินไป

journal.cli.journal.recovery.error.key.read = อ่านคีย์กู้คืนไม่ได้ ({ $reason })

journal.cli.journal.recovery.error.key.tty = ไม่มีเทอร์มินัลแบบโต้ตอบสำหรับพร้อมต์ป้อนคีย์กู้คืนแบบซ่อน ส่ง { $flag_a } หรือ { $flag_b }

journal.cli.journal.recovery.error.request = คำขอกู้คืนไม่สำเร็จ: { $message }

journal.cli.journal.recovery.error.utf8 = อาร์กิวเมนต์ของ { $cmd } ต้องเป็น UTF-8 ที่ถูกต้อง

journal.cli.journal.recovery.help = usage: { $cmd }{ $line_break }{ $line_break }ตรวจสอบ ลองใหม่ หรือหยุดการกู้คืน journal ที่พักอยู่บนคอมพิวเตอร์เครื่องนี้โดยไม่ต้องใช้อุปกรณ์ที่จับคู่ไว้{ $line_break }{ $line_break }คำสั่งย่อย:{ $line_break }  { $sub_status }  แสดงว่า journal ของคุณพักอยู่ระหว่างการกู้คืนหรือไม่{ $line_break }  { $sub_retry }   ลองกู้คืนข้อมูลที่ค้างอยู่อีกครั้ง{ $line_break }  { $sub_stop }    หยุดการกู้คืนข้อมูลที่กำลังทำงาน{ $line_break }{ $line_break }ตัวเลือกของ retry:{ $line_break }  { $flag_file }     อ่านคีย์กู้คืนจากไฟล์{ $line_break }  { $flag_stdin }           อ่านคีย์กู้คืนจากมาตรฐานอินพุต{ $line_break }  { $flag_snap }              ตรวจสอบรหัสสแนปช็อตที่คาดไว้{ $line_break }  { $flag_sub }          ตรวจสอบพาธย่อยที่คาดไว้{ $line_break }  { $flag_byo }  อ่านข้อมูลยืนยันตัวตนของพื้นที่จัดเก็บของคุณเองจากไฟล์{ $line_break }  { $flag_broker }       ยืนยัน URL ของหน้าบริการเพื่อรีเฟรชข้อมูลยืนยันตัวตนของข้อมูลสำรองที่บันทึกไว้{ $line_break }  { $flag_json }                         แสดงผลเป็นข้อมูลที่เครื่องอ่านได้

journal.cli.journal.recovery.not.paused = journal ของคุณไม่ได้พักอยู่ระหว่างการกู้คืน

journal.cli.journal.recovery.retry.accepted = การกู้คืนข้อมูลเสร็จสิ้นแล้ว

journal.cli.journal.recovery.retry.prompt = คีย์กู้คืน:

journal.cli.journal.recovery.status.active.no = กำลังดำเนินการ: ไม่

journal.cli.journal.recovery.status.active.unknown = กำลังดำเนินการ: ไม่ทราบ

journal.cli.journal.recovery.status.active.yes = กำลังดำเนินการ: ใช่

journal.cli.journal.recovery.status.snapshot = สแนปช็อต: { $snapshot }

journal.cli.journal.recovery.status.source.byo = แหล่งที่มา: พื้นที่จัดเก็บของคุณเอง ({ $backend }, { $repository })

journal.cli.journal.recovery.status.source.hosted = แหล่งที่มา: ข้อมูลสำรองที่เข้ารหัส (ดำเนินการโดย { $company })

journal.cli.journal.recovery.status.state = การกู้คืน: { $state }

journal.cli.journal.recovery.status.subtree = พาธย่อย: { $subtree }

journal.cli.journal.recovery.stop.done = หยุดการกู้คืนแล้ว

journal.cli.journal.recovery.usage.key.argv = ส่งคีย์กู้คืนผ่าน { $flag_a }, { $flag_b } หรือพร้อมต์แบบซ่อน แทนการส่งบนบรรทัดคำสั่ง

journal.cli.journal.recovery.usage.key.conflict = เลือกใช้ { $flag_a } หรือ { $flag_b } อย่างใดอย่างหนึ่ง ห้ามใช้ทั้งคู่

journal.cli.journal.recovery.usage.missing.value = ไม่ได้ระบุค่าสำหรับ { $flag }

journal.cli.journal.recovery.usage.unknown = ไม่รู้จักตัวเลือกหรืออาร์กิวเมนต์สำหรับ { $cmd }: { $arg }

journal.cli.journal.resolution.config = ระบุ journal แบบเนทีฟไม่สำเร็จ: ถอดรหัสการกำหนดค่าไม่ได้

journal.cli.journal.resolution.home = ระบุ journal แบบเนทีฟไม่สำเร็จ: ใช้โฮมไดเรกทอรีไม่ได้

journal.cli.journal.root.inspect = ระบุรากโปรเจกต์ journal แบบเนทีฟไม่สำเร็จ: ตรวจไฟล์ปฏิบัติการปัจจุบันไม่ได้: { $error }

journal.cli.journal.root.package = ระบุรากโปรเจกต์ journal แบบเนทีฟไม่สำเร็จ: หาชุดซอร์สที่เช็กเอาต์จาก Git หรือแพ็กเกจ { $product } ที่ติดตั้งไว้จาก { $path } ไม่ได้

journal.cli.sol.call.activities.day.invalid = ข้อผิดพลาด: วันที่ "{ $value }" ไม่ถูกต้อง

journal.cli.sol.call.activities.day.missing = ข้อผิดพลาด: ต้องระบุวัน (ส่งเป็นอาร์กิวเมนต์หรือตั้งค่า { $literal_1 })

journal.cli.sol.call.activities.empty = ไม่พบกิจกรรม

journal.cli.sol.call.activities.exists = ข้อผิดพลาด: มีกิจกรรมอยู่แล้ว: { $detail }

journal.cli.sol.call.activities.facet.missing = ข้อผิดพลาด: ต้องระบุ facet (ส่งเป็นอาร์กิวเมนต์หรือตั้งค่า { $literal_1 })

journal.cli.sol.call.activities.facet.unknown = ข้อผิดพลาด: ไม่รู้จักกิจกรรมของ facet "{ $facet }": { $activity_type }

journal.cli.sol.call.activities.kind.option = ข้อผิดพลาด: ต้องระบุ { $literal_1 }

journal.cli.sol.call.activities.kind.required = ข้อผิดพลาด: ต้องระบุกิจกรรม

journal.cli.sol.call.activities.participation.array = ข้อผิดพลาด: { $literal_1 } ต้องเป็นอาร์เรย์

journal.cli.sol.call.activities.participation.confidence = ข้อผิดพลาด: "{ $literal_2 }" ใน { $literal_1 }[{ $index }] ต้องเป็นตัวเลข

journal.cli.sol.call.activities.participation.context = ข้อผิดพลาด: "{ $literal_2 }" ใน { $literal_1 }[{ $index }] ต้องเป็นสตริง

journal.cli.sol.call.activities.participation.name = ข้อผิดพลาด: { $literal_1 }[{ $index }] ต้องมีสตริง "{ $literal_2 }" ที่ไม่ว่าง

journal.cli.sol.call.activities.participation.object = ข้อผิดพลาด: { $literal_1 }[{ $index }] ต้องเป็นออบเจ็กต์

journal.cli.sol.call.activities.participation.role = ข้อผิดพลาด: { $literal_1 }[{ $index }] มีบทบาท "{ $role }" ที่ไม่ถูกต้อง (ต้องเป็นค่าใดค่าหนึ่งใน ["{ $literal_2 }", "{ $literal_3 }", "{ $literal_4 }", "{ $literal_5 }"])

journal.cli.sol.call.activities.participation.source = ข้อผิดพลาด: { $literal_1 }[{ $index }] มีแหล่งที่มา "{ $source }" ที่ไม่ถูกต้อง (ต้องเป็นค่าใดค่าหนึ่งใน ["{ $literal_2 }", "{ $literal_3 }", "{ $literal_4 }", "{ $literal_5 }", "{ $literal_6 }"])

journal.cli.sol.call.activities.patch.disallowed = ข้อผิดพลาด: ฟิลด์ที่อัปเดตไม่ได้: { $fields }

journal.cli.sol.call.activities.patch.empty = ข้อผิดพลาด: เพย์โหลดอัปเดตต้องมีอย่างน้อยหนึ่งฟิลด์ที่แก้ไขได้

journal.cli.sol.call.activities.range.options = ข้อผิดพลาด: ใช้ { $literal_1 } ร่วมกับ { $literal_2 }/{ $literal_3 } ไม่ได้

journal.cli.sol.call.activities.range.reversed = ข้อผิดพลาด: { $literal_1 } ({ $end_day }) ต้องไม่อยู่ก่อน { $literal_2 } ({ $start_day })

journal.cli.sol.call.activities.segment.invalid = ข้อผิดพลาด: { $literal_1 } "{ $segment }" ไม่ถูกต้อง (ต้องเป็น { $literal_2 })

journal.cli.sol.call.activities.source.create = ข้อผิดพลาด: { $literal_1 } ต้องเป็น "{ $literal_2 }"

journal.cli.sol.call.activities.source.list = ข้อผิดพลาด: { $literal_1 } ต้องเป็น "{ $literal_2 }" หรือ "{ $literal_3 }"

journal.cli.sol.call.activities.span.absent = ไม่พบกิจกรรม: { $span_id }

journal.cli.sol.call.activities.span.missing = ข้อผิดพลาด: ไม่ได้ระบุอาร์กิวเมนต์ "{ $literal_1 }"

journal.cli.sol.call.activities.stdin.json = ข้อผิดพลาด: { $literal_1 } บน stdin ไม่ถูกต้อง: { $error }

journal.cli.sol.call.activities.stdin.object = ข้อผิดพลาด: ต้องมีออบเจ็กต์ { $literal_1 } บน stdin

journal.cli.sol.call.activities.title.option = ข้อผิดพลาด: ต้องระบุ { $literal_1 }

journal.cli.sol.call.activities.title.required = ข้อผิดพลาด: ต้องระบุชื่อเรื่อง

journal.cli.sol.call.body.coverage = ครอบคลุม: { $start } ถึง { $end }

journal.cli.sol.call.body.day = วัน: { $day }

journal.cli.sol.call.body.days = วัน: { $days }

journal.cli.sol.call.body.entries = รายการ: { $count }

journal.cli.sol.call.body.imports = ข้อมูลนำเข้า: { $imported }

journal.cli.sol.call.body.range = ช่วงเวลา: { $start } ถึง { $end }

journal.cli.sol.call.body.sources = แหล่งข้อมูล: { $sources }

journal.cli.sol.call.body.unreadable = อ่านการตอบกลับจากแอปร่างกายไม่ได้

journal.cli.sol.call.facets.accepted = ยอมรับ facet ที่เสนอ "{ $name_key }" เป็น "{ $facet }" แล้ว

journal.cli.sol.call.facets.action = ผลของ { $action } สำหรับ "{ $name_key }": { $result }

journal.cli.sol.call.facets.already.accepted = ยอมรับ facet ที่เสนอ "{ $name_key }" ไปแล้ว

journal.cli.sol.call.facets.already.dismissed = ปิด facet ที่เสนอ "{ $name_key }" ไปแล้ว

journal.cli.sol.call.facets.candidate = { $name }  [{ $status }]  count={ $count }  last={ $day }

journal.cli.sol.call.facets.dismissed = ปิด facet ที่เสนอ "{ $name_key }" แล้ว

journal.cli.sol.call.facets.empty = ไม่พบ facet ที่เสนอ

journal.cli.sol.call.thinking.attestation.expires = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.observed = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.reason = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.state = { $field_key }: { $value }

journal.cli.sol.call.thinking.continuing = การทำงานดำเนินต่อบนเซิร์ฟเวอร์ ดูความคืบหน้าด้วย { $literal_1 }

journal.cli.sol.call.thinking.enabled = { $field_key }: { $value }

journal.cli.sol.call.thinking.ended = การทำงานสิ้นสุดโดยยังไม่ได้เปิด confidential processing ตรวจสอบด้วย { $literal_1 }

journal.cli.sol.call.thinking.lane = ช่องทางที่ใช้งานอยู่: { $lane }

journal.cli.sol.call.thinking.next = ขั้นตอนถัดไป: { $literal_1 }

journal.cli.sol.call.thinking.not.ready = ยังไม่พร้อม

journal.cli.sol.call.thinking.operation = การทำงาน: { $operation_phase }

journal.cli.sol.call.thinking.portal = ทำต่อในเบราว์เซอร์ { $arrow } { $url }

journal.cli.sol.call.thinking.provenance = { $field_key }: { $value }

journal.cli.sol.call.thinking.ready = พร้อม

journal.cli.sol.call.thinking.subscribe = { $field_key }: { $url }

journal.cli.sol.call.transcripts.actionable = { $marker } ดำเนินการได้: { $literal_1 }

journal.cli.sol.call.transcripts.day.totals = { $day }  transcripts:{ $n_transcripts } percepts:{ $n_percepts }

journal.cli.sol.call.transcripts.full.raw = ข้อผิดพลาด: ใช้ { $literal_1 } กับ { $literal_2 } พร้อมกันไม่ได้

journal.cli.sol.call.transcripts.heading.percepts = ข้อมูลที่รับรู้:

journal.cli.sol.call.transcripts.heading.transcripts = ข้อความถอดเสียง:

journal.cli.sol.call.transcripts.length.integer = ข้อผิดพลาด: ตัวเลือก { $literal_1 } ต้องระบุจำนวนเต็ม

journal.cli.sol.call.transcripts.max.integer = ข้อผิดพลาด: ตัวเลือก { $literal_1 } ต้องระบุจำนวนเต็ม

journal.cli.sol.call.transcripts.month.empty = ไม่มีข้อมูลสำหรับ { $month }

journal.cli.sol.call.transcripts.none = (ไม่มี)

journal.cli.sol.call.transcripts.pending = { $count ->
    *[other] { $indent }{ $start } - { $end } (ช่วงที่รอดำเนินการ { $display_count } ช่วง ณ { $starts })
    }

journal.cli.sol.call.transcripts.range.flags = ข้อผิดพลาด: ใช้ { $literal_1 }, { $literal_2 } และ { $literal_3 }/{ $literal_4 } ร่วมกันไม่ได้

journal.cli.sol.call.transcripts.segments.empty = ไม่มีช่วง

journal.cli.sol.call.transcripts.source.flags = ข้อผิดพลาด: ใช้ { $literal_1 }/{ $literal_2 } ร่วมกับแฟล็กของแหล่งข้อมูลแต่ละรายการไม่ได้

journal.cli.sol.call.transcripts.speakers.heading = ผู้พูดใน { $day }/{ $stream }/{ $segment }:

journal.cli.sol.call.transcripts.start.invalid = ข้อผิดพลาด: เวลาเริ่มต้องอยู่ในรูปแบบ { $literal_1 }

journal.cli.sol.call.transcripts.tag.owner = { $marker } ดำเนินการไม่ได้: { $literal_1 }

journal.cli.sol.call.transcripts.total.days = { $count ->
    *[other] รวม: มีข้อมูล { $display_count } วัน
    }

journal.cli.sol.call.transcripts.truncated = [ตัดทอน: ทั้งหมด { $total } ไบต์, { $literal_1 } { $maximum }]

journal.cli.sol.call.transcripts.unknown.voice = ไม่รู้จักเสียงนี้

journal.cli.sol.call.typer.error = ข้อผิดพลาด

journal.cli.sol.call.typer.missing.argument = ไม่ได้ระบุอาร์กิวเมนต์ "{ $name }"

journal.cli.sol.call.typer.missing.option = ไม่ได้ระบุตัวเลือก "{ $option }"

journal.cli.sol.call.typer.try = ลอง "{ $command } { $literal_1 }" เพื่อดูวิธีใช้

journal.cli.sol.dispatch.unsupported.command = คำสั่งที่ยังไม่รองรับ

journal.cli.sol.entities.accept.merge.candidate.accept.result.for = ผลการยอมรับ { $source_slug } -> { $target_slug }: { $status }

journal.cli.sol.entities.accept.merge.candidate.accepted.merge.candidate = ยอมรับรายการที่เสนอให้รวมแล้ว: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.candidate.already.accepted = ยอมรับรายการที่เสนอให้รวมนี้ไปแล้ว: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.is.permanent = การรวม { $merge_id } มีผลถาวร

journal.cli.sol.entities.aka.added.alias.to = เพิ่มชื่ออื่น "{ $aka_value }" ให้ "{ $resolved_name }" แล้ว

journal.cli.sol.entities.aka.alias.already.exists.for = "{ $resolved_name }" มีชื่ออื่น "{ $aka_value }" อยู่แล้ว

journal.cli.sol.entities.aka.alias.is.the.first.word = ชื่ออื่น "{ $aka_value }" เป็นคำแรกของ "{ $resolved_name }" อยู่แล้ว (ข้าม)

journal.cli.sol.entities.ambiguities.error.status.must.be.open = ข้อผิดพลาด: { $option_status } ต้องเป็น open หรือ resolved

journal.cli.sol.entities.ambiguities.from = { $spacing_2 }จาก: { $sources }

journal.cli.sol.entities.ambiguities.no.entity.ambiguities.found = ไม่พบการจับคู่เอนทิตีที่ยังไม่ชัดเจน

journal.cli.sol.entities.ambiguities.scope.tier = { $ambiguity_id }{ $spacing_2 }{ $name }{ $spacing_2 }[{ $status }]{ $spacing_2 }scope={ $scope }{ $spacing_2 }tier={ $tier }

journal.cli.sol.entities.ambiguities.score = { $spacing_2 }- { $candidate } score={ $score }

journal.cli.sol.entities.attach.entity.already.attached = เชื่อมโยงเอนทิตี "{ $entity }" ไว้แล้ว

journal.cli.sol.entities.attach.entity.attached = เชื่อมโยงเอนทิตี "{ $entity }" แล้ว

journal.cli.sol.entities.busy = อัปเดตเอนทิตีนี้ตอนนี้ไม่ได้เพราะกำลังใช้งานอยู่ ลองอีกครั้งในอีกสักครู่

journal.cli.sol.entities.delete.approval = การลบจะย้ายเอนทิตีและลิงก์ของเอนทิตีนั้นกับ facet ไปถังขยะ ส่วน { $option_erase } จะลบเอนทิตีถาวร เมื่อเจ้าของอนุมัติแล้ว ให้รันอีกครั้งด้วย { $option_yes }

journal.cli.sol.entities.delete.entity.erased = ลบ "{ $entity_id }" ถาวรแล้ว

journal.cli.sol.entities.delete.entity.error.wasn.t.deleted = ข้อผิดพลาด: ไม่ได้ลบ "{ $entity_id }": { $reason }

journal.cli.sol.entities.delete.failed.without.reason.error.wasn.t.deleted.it = ข้อผิดพลาด: ไม่ได้ลบ "{ $entity_id }"

journal.cli.sol.entities.detect.entity.detected.for = ตรวจพบเอนทิตี "{ $entity_name }" สำหรับวันที่ { $day }

journal.cli.sol.entities.dismiss.merge.candidate.dismiss.result.for = ผลการปิดรายการ { $source_slug } -> { $target_slug }: { $status }

journal.cli.sol.entities.dismiss.merge.candidate.dismissed.merge.candidate = ปิดรายการที่เสนอให้รวมแล้ว: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.dismiss.merge.candidate.merge.candidate.already.dismissed = ปิดรายการที่เสนอให้รวมนี้ไปแล้ว: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found = ข้อผิดพลาด: ไม่พบเอนทิตี "{ $query }"

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found.did = ข้อผิดพลาด: ไม่พบเอนทิตี "{ $query }" คุณหมายถึง: { $labels }

journal.cli.sol.entities.edge.resolution.without.query.empty.error.entity.entity.not.found = ข้อผิดพลาด: ไม่พบเอนทิตี "entity"

journal.cli.sol.entities.edge.resolution.without.query.suggestions.error.entity.entity.not.found = ข้อผิดพลาด: ไม่พบเอนทิตี "entity" คุณหมายถึง: { $labels }

journal.cli.sol.entities.edges.unavailable = ดูความเชื่อมโยงตอนนี้ไม่ได้

journal.cli.sol.entities.entity.error.error.entity.is.hidden = ข้อผิดพลาด: เอนทิตี "{ $name }" ซ่อนอยู่

journal.cli.sol.entities.entity.error.error.entity.not.found = ข้อผิดพลาด: ไม่พบเอนทิตี "{ $name }"

journal.cli.sol.entities.entity.error.error.invalid.entity.type = ข้อผิดพลาด: ชนิดเอนทิตี "{ $entity_type }" ไม่ถูกต้อง

journal.cli.sol.entities.entity.versions.merge = { $spacing_2 }merge={ $merge_id } ({ $description })

journal.cli.sol.entities.entity.versions.no.identity.history.for = ไม่มีประวัติการระบุตัวตนสำหรับ { $entity }

journal.cli.sol.entities.entity.versions.unknown.no.identity.history.for.entity = ไม่มีประวัติการระบุตัวตนของเอนทิตี

journal.cli.sol.entities.error.without.name.hidden.error.entity.entity.is.hidden = ข้อผิดพลาด: เอนทิตี "entity" ซ่อนอยู่

journal.cli.sol.entities.evidence.default.day.unknown.day = ไม่ทราบวันที่

journal.cli.sol.entities.evidence.kind.missing.unknown = ไม่ทราบ

journal.cli.sol.entities.history.all.evidence.rows.for = { $quantity ->
    *[other] หลักฐาน { $total } แถวสำหรับ { $entity_id } <-> { $peer }:
    }

journal.cli.sol.entities.history.no.recorded.connection.history.between = ไม่มีบันทึกประวัติความเชื่อมโยงระหว่าง { $entity_id } กับ { $peer }

journal.cli.sol.entities.history.no.visible.rows = { $quantity ->
    *[other] หลักฐาน { $total } แถวสำหรับ { $entity_id } <-> { $peer } (แสดง 0):
    }

journal.cli.sol.entities.history.range.evidence.rows.for.showing = { $quantity ->
    *[other] หลักฐาน { $total } แถวสำหรับ { $entity_id } <-> { $peer } (แสดง { $first }-{ $last }):
    }

journal.cli.sol.entities.list.attached.attached.entities = { $quantity ->
    *[other] เอนทิตีที่เชื่อมโยงแล้ว { $count } รายการ:
    }

journal.cli.sol.entities.list.detected.detected.for.entities = { $quantity ->
    *[other] ตรวจพบเอนทิตี { $count } รายการสำหรับวันที่ { $day }:
    }

journal.cli.sol.entities.list.hidden.hidden = { $spacing_2 }- { $name } ซ่อนอยู่ ({ $entity_type }): { $description }

journal.cli.sol.entities.list.no.entities.found = ไม่พบเอนทิตี

journal.cli.sol.entities.list.visible.row = { $spacing_2 }- { $name } ({ $entity_type }): { $description }

journal.cli.sol.entities.merge.approval = การรวมย้อนกลับไม่ได้ ดูตัวอย่างโดยไม่ใช้ { $option_commit } จากนั้นเมื่อเจ้าของอนุมัติแล้ว ให้รันอีกครั้งด้วย { $option_commit } { $option_yes }

journal.cli.sol.entities.merge.candidates.facet.detections.needs.last = { $source } -> { $target }{ $spacing_2 }[{ $status }]{ $spacing_2 }facet={ $facet }{ $spacing_2 }detections={ $detections }{ $spacing_2 }needs={ $needs }{ $spacing_2 }last={ $last }

journal.cli.sol.entities.merge.candidates.no.merge.candidates.found = ไม่พบรายการที่เสนอให้รวม

journal.cli.sol.entities.merge.failure.default.error.operation.failed = ข้อผิดพลาด: การทำงานไม่สำเร็จ

journal.cli.sol.entities.merge.preview.aliases.added = { $spacing_2 }ชื่ออื่นที่เพิ่ม: { $aliases }

journal.cli.sol.entities.merge.preview.emails.added = { $spacing_2 }อีเมลที่เพิ่ม: { $emails }

journal.cli.sol.entities.merge.preview.facet.links.moved.merged = { $spacing_2 }ลิงก์ของ facet: ย้าย { $moved } รวม { $merged }

journal.cli.sol.entities.merge.preview.merge.preview = ตัวอย่างการรวม:

journal.cli.sol.entities.merge.preview.observations.moved = { $spacing_2 }ข้อมูลที่พบที่ย้ายแล้ว: { $observations }

journal.cli.sol.entities.merge.preview.segment.update.errors = { $spacing_2 }ข้อผิดพลาดในการอัปเดตช่วง: { $errors }

journal.cli.sol.entities.merge.preview.speaker.labels.updated.labels.corrections = { $quantity ->
    *[other] { $corrections_quantity ->
            *[other] { $spacing_2 }อัปเดตป้ายชื่อผู้พูด { $labels } ป้าย และการแก้ไข { $corrections } รายการ
        }
    }

journal.cli.sol.entities.merge.preview.this.preview.covers.alias.and = { $spacing_2 }ตัวอย่างนี้แสดงการเพิ่มชื่ออื่นและอีเมล การรวมอาจเปลี่ยนลิงก์ของ facet โน้ต ป้ายชื่อผู้พูด และตัวอย่างเสียงด้วย

journal.cli.sol.entities.merge.preview.voice.samples.moved.added.total = { $spacing_2 }ตัวอย่างเสียงที่ย้าย: เพิ่ม { $added } รวม { $total }

journal.cli.sol.entities.move.entity.error.facet.from.does.not = ข้อผิดพลาด: ไม่มี facet "{ $from_facet }" ({ $option_from })

journal.cli.sol.entities.move.entity.error.facet.to.does.not = ข้อผิดพลาด: ไม่มี facet "{ $to_facet }" ({ $option_to })

journal.cli.sol.entities.move.entity.moved.entity.from.to = ย้ายเอนทิตี "{ $entity_name }" จาก "{ $from_facet }" ไปยัง "{ $to_facet }" แล้ว

journal.cli.sol.entities.neighbor.count = count={ $count }

journal.cli.sol.entities.neighbor.kinds = kinds={ $kinds }

journal.cli.sol.entities.neighbor.score = score={ $score }

journal.cli.sol.entities.network.all.recorded.connections.for = { $quantity ->
    *[other] ความเชื่อมโยงที่บันทึกไว้ { $total } รายการสำหรับ { $entity_id }:
    }

journal.cli.sol.entities.network.directed.both.directed.out.in = directed=out:{ $out_count }, in:{ $in_count }

journal.cli.sol.entities.network.directed.in.directed.in = directed=in:{ $in_count }

journal.cli.sol.entities.network.directed.out.directed.out = directed=out:{ $out_count }

journal.cli.sol.entities.network.limited.recorded.connections.for.showing = { $quantity ->
    *[other] ความเชื่อมโยงที่บันทึกไว้ { $total } รายการสำหรับ { $entity_id } (แสดง { $shown }):
    }

journal.cli.sol.entities.network.no.recorded.connections.for = ไม่มีความเชื่อมโยงที่บันทึกไว้สำหรับ { $entity_id }

journal.cli.sol.entities.network.seen.range.seen = seen={ $first }..{ $last }

journal.cli.sol.entities.network.seen.seen = seen={ $day }

journal.cli.sol.entities.observation.error.couldn.t.read.the.moments = อ่านช่วงเวลาที่บันทึกไว้สำหรับ "{ $name }" ไม่ได้: บรรทัดที่ { $line_str } ของไฟล์ไม่ถูกต้อง ไม่มีการเปลี่ยนแปลง

journal.cli.sol.entities.observations.newest.moments.for.in.newest.first = { $quantity ->
    *[other] ช่วงเวลา { $total } รายการสำหรับ "{ $name }" ใน "{ $facet }" เรียงจากล่าสุด:
    }

journal.cli.sol.entities.observations.nothing.with.yet = ยังไม่มีรายการที่เกี่ยวข้องกับ { $resolved_name }

journal.cli.sol.entities.observations.oldest.moments.for.in.oldest.first = { $quantity ->
    *[other] ช่วงเวลา { $total } รายการสำหรับ "{ $name }" ใน "{ $facet }" เรียงจากเก่าสุด:
    }

journal.cli.sol.entities.observations.partial.most.recent.showing.the.most.recent.of = แสดง { $shown } รายการล่าสุดจากช่วงเวลา { $total } รายการของ "{ $name }" เพิ่ม { $option_all } เพื่อดูทั้งหมด

journal.cli.sol.entities.observations.partial.oldest.showing.the.oldest.of.moments = แสดง { $shown } รายการเก่าสุดจากช่วงเวลา { $total } รายการของ "{ $name }" เพิ่ม { $option_all } เพื่อดูทั้งหมด

journal.cli.sol.entities.observe.added.added.moments.for.in = { $quantity ->
    *[other] เพิ่มช่วงเวลา { $count } รายการสำหรับ "{ $name }" ใน "{ $facet }" แล้ว
    }

journal.cli.sol.entities.observe.your.journal.already.holds.that = journal ของคุณเก็บช่วงเวลานั้นของ "{ $resolved_name }" ไว้แล้ว จึงไม่ได้เพิ่มอะไร

journal.cli.sol.entities.overview.all.network.overview.edges.across.entities = { $quantity ->
    *[other] { $entities_quantity ->
            *[other] ภาพรวมเครือข่าย: เส้นเชื่อม { $edges } เส้นในเอนทิตี { $entities } รายการ:
        }
    }

journal.cli.sol.entities.overview.kinds = ชนิด: { $kinds }

journal.cli.sol.entities.overview.limited.network.overview.edges.across.entities = { $quantity ->
    *[other] { $entities_quantity ->
            *[other] ภาพรวมเครือข่าย: เส้นเชื่อม { $edges } เส้นในเอนทิตี { $entities } รายการ (แสดง { $shown }):
        }
    }

journal.cli.sol.entities.overview.no.recorded.connections.in.the = ไม่มีความเชื่อมโยงที่บันทึกไว้ในดัชนีเส้นเชื่อม

journal.cli.sol.entities.overview.type = type={ $entity_type }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.recorded = บันทึกรายการที่เสนอให้รวมแล้ว: { $source } -> { $target }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.updated.status = อัปเดตรายการที่เสนอให้รวมแล้ว: { $source } -> { $target } (สถานะ: { $status })

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.member = ข้อผิดพลาด: ต้องระบุตัวเลือก { $option_member_id }

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.revision = ข้อผิดพลาด: ต้องระบุตัวเลือก { $option_revision }

journal.cli.sol.entities.resolve.ambiguity.group.refusing.to.resolve.this.ambiguity = จะไม่แก้การจับคู่ที่ยังไม่ชัดเจนทั้งกลุ่มหากไม่มี { $option_yes }

journal.cli.sol.entities.resolve.ambiguity.group.resolved.ambiguities.to = { $quantity ->
    *[other] แก้การจับคู่ที่ยังไม่ชัดเจน { $count } รายการให้เป็น { $entity_id } แล้ว
    }

journal.cli.sol.entities.resolve.ambiguity.refusing.to.resolve.this.ambiguity = จะไม่แก้การจับคู่ที่ยังไม่ชัดเจนนี้หากไม่มี { $option_yes }

journal.cli.sol.entities.resolve.ambiguity.resolved.to.at = แก้ { $ambiguity_id } ให้เป็น { $entity_id } เมื่อ { $resolved_at } แล้ว

journal.cli.sol.entities.resolve.day.error.day.is.required.pass = ข้อผิดพลาด: ต้องระบุวัน (ส่งเป็นอาร์กิวเมนต์หรือตั้งค่า { $literal_sol_day })

journal.cli.sol.entities.resolve.error.error.entity.is.hidden = ข้อผิดพลาด: เอนทิตี "{ $blocked_name }" ซ่อนอยู่

journal.cli.sol.entities.resolve.error.error.entity.not.found.did = ข้อผิดพลาด: ไม่พบเอนทิตี "{ $entity }" คุณหมายถึง: { $names }

journal.cli.sol.entities.resolve.error.error.entity.not.found.in = ข้อผิดพลาด: ไม่พบเอนทิตี "{ $entity }" ใน facet "{ $facet }"

journal.cli.sol.entities.resolve.facet.error.facet.is.required.pass = ข้อผิดพลาด: ต้องระบุ facet (ส่งเป็นอาร์กิวเมนต์หรือตั้งค่า { $literal_sol_facet })

journal.cli.sol.entities.restore.review.error.missing.required.option.ambiguity = ข้อผิดพลาด: ต้องระบุตัวเลือก { $option_ambiguity_id }

journal.cli.sol.entities.restore.review.error.missing.required.option.facet = ข้อผิดพลาด: ต้องระบุตัวเลือก { $option_facet }

journal.cli.sol.entities.restore.review.error.missing.required.option.source = ข้อผิดพลาด: ต้องระบุตัวเลือก { $option_source_slug }

journal.cli.sol.entities.restore.review.error.missing.required.option.target = ข้อผิดพลาด: ต้องระบุตัวเลือก { $option_target_slug }

journal.cli.sol.entities.restore.review.error.target.must.be.ambiguity = ข้อผิดพลาด: { $literal_target } ต้องเป็น ambiguity หรือ merge_candidate

journal.cli.sol.entities.restore.review.refusing.to.restore.review.item = จะไม่กู้คืนรายการตรวจทานหากไม่มี { $option_yes }

journal.cli.sol.entities.restore.review.restored.review.item = กู้คืนรายการตรวจทาน { $target } แล้ว

journal.cli.sol.entities.restore.version.refusing.to.restore.this.identity = จะไม่กู้คืนข้อมูลระบุตัวตนรุ่นนี้หากไม่มี { $option_yes }

journal.cli.sol.entities.restore.version.restored.from.new.history.version = กู้คืน { $entity_id } จาก { $version_id } แล้ว ประวัติรุ่นใหม่คือ { $version }

journal.cli.sol.entities.review.review.items.ambiguity.card.s = { $quantity ->
    *[other] { $ambiguities_quantity ->
            *[other] { $candidates_quantity ->
                *[other] รายการตรวจทาน: การ์ดการจับคู่ที่ยังไม่ชัดเจน { $cards } ใบ การจับคู่ที่พักไว้ { $ambiguities } รายการ และรายการที่เสนอให้รวมที่พักไว้ { $candidates } รายการ
            }
        }
    }

journal.cli.sol.entities.search.activity.unreadable = อ่านกิจกรรมการตรวจพบเอนทิตีไม่ได้ รัน "{ $command }" ซ่อมรายการที่แจ้ง แล้วลองอีกครั้ง

journal.cli.sol.entities.search.entities = { $quantity ->
    *[other] เอนทิตี { $count } รายการ:
    }

journal.cli.sol.entities.search.facets = { $spacing_4 }facet: { $facets }

journal.cli.sol.entities.search.index.busy = ค้นหาเอนทิตีไม่ได้ขณะกำลังสร้างดัชนี ลองอีกครั้งเมื่อเสร็จ

journal.cli.sol.entities.search.index.stale = ดัชนีการค้นหาเอนทิตีล้าสมัย รัน "{ $command }" แล้วลองอีกครั้ง

journal.cli.sol.entities.search.index.unavailable = ใช้ดัชนีการค้นหาเอนทิตีไม่ได้ รัน "{ $command }" แล้วลองอีกครั้ง

journal.cli.sol.entities.sweep.review.completed.entity.review.sweep = ตรวจรายการเอนทิตีครบแล้ว

journal.cli.sol.entities.sweep.review.refusing.to.run.review.sweep = จะไม่ตรวจรายการทั้งหมดหากไม่มี { $option_yes }

journal.cli.sol.entities.update.entity.updated = อัปเดตเอนทิตี "{ $resolved_name }" แล้ว

journal.cli.sol.entities.update.entity.updated.for = อัปเดตเอนทิตี "{ $entity }" สำหรับวันที่ { $day } แล้ว

journal.cli.sol.health.activities.count = { $space_2 }{ $activities_count }: { $value }

journal.cli.sol.health.activities.user.edited = { $space_2 }{ $activities_user_edited }: { $value }

journal.cli.sol.health.activities.with.participation = { $space_2 }{ $activities_with_participation }: { $value }

journal.cli.sol.health.activities.with.story = { $space_2 }{ $activities_with_story }: { $value }

journal.cli.sol.health.argument.unexpected = ข้อผิดพลาด: พบอาร์กิวเมนต์ที่ไม่คาดไว้ { $token }

journal.cli.sol.health.backlog.days = { $days_quantity ->
    *[other] { $space_3 }รวม { $days } วัน
    }

journal.cli.sol.health.backlog.days.incomplete = { $days_quantity ->
    *[other] { $space_3 }รวม { $days } วัน (สถานะไม่สมบูรณ์)
    }

journal.cli.sol.health.backlog.media.days = { $media_quantity ->
    *[other] { $days_quantity ->
            *[other] { $space_2 }มี { $media } ช่วงรอประมวลผลสื่อ รวม { $days } วัน
        }
    }

journal.cli.sol.health.backlog.media.days.incomplete = { $media_quantity ->
    *[other] { $days_quantity ->
            *[other] { $space_2 }มีอย่างน้อย { $media } ช่วงรอประมวลผลสื่อ รวม { $days } วัน (สถานะไม่สมบูรณ์)
        }
    }

journal.cli.sol.health.backlog.thinking.days = { $thinking_quantity ->
    *[other] { $days_quantity ->
            *[other] { $space_2 }มี { $thinking } ช่วงรอการคิด รวม { $days } วัน
        }
    }

journal.cli.sol.health.backlog.thinking.days.incomplete = { $thinking_quantity ->
    *[other] { $days_quantity ->
            *[other] { $space_2 }มีอย่างน้อย { $thinking } ช่วงรอการคิด รวม { $days } วัน (สถานะไม่สมบูรณ์)
        }
    }

journal.cli.sol.health.backlog.thinking.media.days = { $thinking_quantity ->
    *[other] { $media_quantity ->
            *[other] { $days_quantity ->
                *[other] { $space_2 }มี { $thinking } ช่วงรอการคิด และ { $media } ช่วงรอประมวลผลสื่อ รวม { $days } วัน
            }
        }
    }

journal.cli.sol.health.backlog.thinking.media.days.incomplete = { $thinking_quantity ->
    *[other] { $media_quantity ->
            *[other] { $days_quantity ->
                *[other] { $space_2 }มีอย่างน้อย { $thinking } ช่วงรอการคิด และอย่างน้อย { $media } ช่วงรอประมวลผลสื่อ รวม { $days } วัน (สถานะไม่สมบูรณ์)
            }
        }
    }

journal.cli.sol.health.backlog.unavailable = { $space_2 }ดูสถานะการวิเคราะห์ช่วงไม่ได้

journal.cli.sol.health.consumer = สัญญาณจากส่วนที่ใช้ข้อมูล

journal.cli.sol.health.coverage.ratio = { $space_2 }{ $coverage_ratio }: { $value }

journal.cli.sol.health.facets.silent.past.day = { $space_2 }{ $facets_silent_24h }: { $value }

journal.cli.sol.health.facets.with.recent.capture = { $space_2 }{ $facets_with_recent_capture }: { $value }

journal.cli.sol.health.hours.total = { $space_2 }{ $hours_total }: { $value }

journal.cli.sol.health.hours.with.capture = { $space_2 }{ $hours_with_capture }: { $value }

journal.cli.sol.health.index = { $space_2 }search_index: { $state } (ล้าสมัย { $stale } หายไป { $missing } ไม่มีรายการกำกับ { $orphaned } ไม่สำเร็จ { $failed })

journal.cli.sol.health.index.activity.at = { $space_2 }{ $index_activity_at }: { $value }

journal.cli.sol.health.intake = การรับข้อมูล

journal.cli.sol.health.last.segment.at = { $space_2 }{ $last_segment_at }: { $value }

journal.cli.sol.health.none = { $space_2 }ไม่มี

journal.cli.sol.health.notes = โน้ต

journal.cli.sol.health.profile.entities.total = { $space_2 }{ $profile_entities_total }: { $value }

journal.cli.sol.health.range = ช่วง: { $start } -> { $end }

journal.cli.sol.health.silent = รายละเอียด facet ที่ไม่มีข้อมูลเข้ามา

journal.cli.sol.health.synthesis = การสังเคราะห์

journal.cli.sol.health.talent.degraded.outputs.past.day = { $space_2 }{ $talent_degraded_outputs_24h }: { $value }

journal.cli.sol.health.talent.run.failures.past.day = { $space_2 }{ $talent_run_failures_24h }: { $value }

journal.cli.sol.help.apps = แอป ({ $invocation }):

journal.cli.sol.help.authority = แหล่งกำหนดคำสั่ง: { $path }

journal.cli.sol.help.command.activities.create = สร้างรายการกิจกรรมสังเคราะห์จากแฟล็ก { $argv } หรือ { $json } บน { $stdin }

journal.cli.sol.help.command.activities.get = ดึงรายการกิจกรรมหนึ่งรายการตาม ID

journal.cli.sol.help.command.activities.list = แสดงรายการกิจกรรมสำหรับวันเดียวหรือช่วงวันที่รวมทั้งสองวันปลายช่วง

journal.cli.sol.help.command.activities.mute = ซ่อนรายการกิจกรรมโดยไม่ลบ

journal.cli.sol.help.command.activities.unmute = กู้คืนรายการกิจกรรมที่ซ่อนไว้ก่อนหน้านี้

journal.cli.sol.help.command.activities.update = ใช้แฟล็ก { $argv } หรือแพตช์ { $json } จาก { $stdin } กับรายการกิจกรรมหนึ่งรายการ

journal.cli.sol.help.command.awareness.imports = อ่านหรืออัปเดตสถานะการติดตามการนำเข้า

journal.cli.sol.help.command.awareness.log = เพิ่มรายการลงท้ายบันทึกการรับรู้ประจำวัน

journal.cli.sol.help.command.awareness.log.read = อ่านรายการจากบันทึกการรับรู้ประจำวัน

journal.cli.sol.help.command.awareness.status = แสดงสถานะการรับรู้ปัจจุบัน

journal.cli.sol.help.command.body.day = แสดงข้อมูลร่างกายที่นำเข้าของวันเดียว

journal.cli.sol.help.command.body.status = แสดงสถานะข้อมูลร่างกายที่นำเข้า

journal.cli.sol.help.command.body.window = แสดงบริบทข้อมูลร่างกายที่นำเข้าในช่วงเวลาหนึ่ง

journal.cli.sol.help.command.entities.accept.merge.candidate = ดูตัวอย่างหรือยอมรับข้อเสนอรวมเอนทิตีที่บันทึกไว้หนึ่งรายการ

journal.cli.sol.help.command.entities.aka = เพิ่มชื่ออื่นให้เอนทิตีที่เชื่อมโยงไว้

journal.cli.sol.help.command.entities.ambiguities = แสดงการจับคู่เอนทิตีที่ยังไม่ชัดเจนและตรวจทานได้

journal.cli.sol.help.command.entities.attach = เชื่อมโยงเอนทิตีกับ facet อย่างถาวร

journal.cli.sol.help.command.entities.delete = ย้ายเอนทิตีและลิงก์กับ facet ไปถังขยะ { $erase_flag } จะลบเอนทิตีถาวรทันที เมื่อใช้ { $erase_flag } ตัวเลือก { $from_backups_flag } จะลบจากข้อมูลสำรองของคุณด้วย ส่วน { $not_from_backups_flag } จะเก็บไว้ในข้อมูลสำรอง หากไม่ใช้ทั้งสองตัวเลือก จะใช้การตั้งค่าถังขยะ

journal.cli.sol.help.command.entities.detect = บันทึกเอนทิตีที่ตรวจพบของวันหนึ่งใน facet

journal.cli.sol.help.command.entities.dismiss.merge.candidate = ปิดข้อเสนอรวมเอนทิตีที่บันทึกไว้หนึ่งรายการ

journal.cli.sol.help.command.entities.entity.history = แสดงรุ่นของข้อมูลระบุตัวตนที่เก็บไว้ (ไม่รวมประวัติความสัมพันธ์)

journal.cli.sol.help.command.entities.history = แสดงหลักฐานความเชื่อมโยงที่บันทึกไว้ของเอนทิตีหนึ่งคู่

journal.cli.sol.help.command.entities.list = แสดงรายการเอนทิตีของ facet

journal.cli.sol.help.command.entities.merge = วางแผนหรือบันทึกผลการรวมเอนทิตีใน journal

journal.cli.sol.help.command.entities.merge.candidates = แสดงรายการที่เสนอให้รวมเอนทิตีที่บันทึกไว้

journal.cli.sol.help.command.entities.move = ย้ายเอนทิตีจาก facet หนึ่งไปยังอีก facet

journal.cli.sol.help.command.entities.network = แสดงความเชื่อมโยงที่บันทึกไว้โดยตรงของเอนทิตี

journal.cli.sol.help.command.entities.observations = แสดงข้อมูลที่พบของเอนทิตีที่เชื่อมโยงไว้

journal.cli.sol.help.command.entities.observe = เพิ่มข้อมูลที่พบให้เอนทิตีที่เชื่อมโยงไว้

journal.cli.sol.help.command.entities.overview = แสดงภาพรวมความเชื่อมโยงที่บันทึกไว้ทั้งหมด

journal.cli.sol.help.command.entities.record.merge.candidate = บันทึกข้อเสนอรวมเอนทิตี (รูปแบบต้นทาง -> เป้าหมายหลัก)

journal.cli.sol.help.command.entities.resolve.ambiguity = แก้หรือแทนที่ตัวเลือกการจับคู่ที่ยังไม่ชัดเจนที่เก็บไว้หนึ่งรายการ

journal.cli.sol.help.command.entities.resolve.ambiguity.group = แก้กลุ่มการ์ดการจับคู่ที่ยังไม่ชัดเจนของเอนทิตีที่เสนอ

journal.cli.sol.help.command.entities.restore.review = กู้คืนรายการตรวจทานที่พักไว้หนึ่งรายการ หรือยกเลิกตัวเลือกอัตโนมัติ

journal.cli.sol.help.command.entities.restore.version = กู้คืนข้อมูลระบุตัวตนรุ่นปกติหนึ่งรุ่น

journal.cli.sol.help.command.entities.review = แสดงการ์ดตรวจทานเอนทิตีแบบจัดกลุ่มและรายการที่พักไว้

journal.cli.sol.help.command.entities.search = ค้นหาเอนทิตีตามข้อความ ชนิด facet หรือกิจกรรม

journal.cli.sol.help.command.entities.sweep.review = ตรวจรายการเอนทิตีทั้งหมดตามนโยบายตรวจทาน

journal.cli.sol.help.command.entities.update = อัปเดตคำอธิบายเอนทิตี

journal.cli.sol.help.command.facets.accept = ยอมรับ facet ที่เสนอให้ตรวจทานหนึ่งรายการ

journal.cli.sol.help.command.facets.dismiss = ปิด facet ที่เสนอให้ตรวจทานหนึ่งรายการ

journal.cli.sol.help.command.facets.list.candidates = แสดง facet ที่เสนอให้ตรวจทานที่บันทึกไว้

journal.cli.sol.help.command.health.for.range = แสดงรายงานความน่าเชื่อถือของข้อมูล journal ในช่วงวันที่รวมทั้งสองวันปลายช่วง

journal.cli.sol.help.command.health.full = แสดงรายงานฉบับเต็มเรื่องความน่าเชื่อถือของข้อมูล journal สำหรับวันเดียว

journal.cli.sol.help.command.health.pipeline = ตัวครอบคำสั่งแบบบางสำหรับ { $pipeline_module } ใช้ "{ $summary_verb }" / "{ $full_verb }" / "{ $for_range_verb }" เพื่อตรวจความน่าเชื่อถือของข้อมูล journal

journal.cli.sol.help.command.health.summary = สรุปสัญญาณความน่าเชื่อถือของข้อมูล journal สำหรับวันเดียว

journal.cli.sol.help.command.import.top.level = นำเข้าสื่อผ่าน journal

journal.cli.sol.help.command.journal.agents = แสดงรายการผลลัพธ์เอเจนต์ที่มีในวันหนึ่ง

journal.cli.sol.help.command.journal.facet.create = สร้าง facet ใหม่{ $line_break }{ $line_break }{ $consent_flag } บันทึกในบันทึกการตรวจสอบของ facet ว่าเจ้าของอนุมัติแล้ว{ $line_break }เอเจนต์ส่งแฟล็กนี้เมื่อเจ้าของอนุมัติการเปลี่ยนแปลงที่เอเจนต์เสนอ{ $line_break }ไม่ใช้กับการเปลี่ยนแปลงที่เจ้าของขอเอง แฟล็กนี้ไม่เปลี่ยนสิ่งที่สร้าง

journal.cli.sol.help.command.journal.facet.delete = ย้าย facet และทุกอย่างในนั้นไปถังขยะ โดยกู้คืนได้จนกว่าจะลบถาวร{ $line_break }{ $line_break }ต้องใช้ { $yes_flag } หากไม่มี คำสั่งจะไม่ทำงาน การลบทุกครั้งจะถูกบันทึกใน{ $line_break }บันทึกการดำเนินการของ journal ว่าเจ้าของอนุมัติแล้ว คำสั่งรับ { $consent_flag }{ $line_break }แต่แฟล็กนี้ไม่มีผล

journal.cli.sol.help.command.journal.facet.mute = ปิดเสียง facet (ซ่อนจากรายการเริ่มต้น)

journal.cli.sol.help.command.journal.facet.rename = เปลี่ยนชื่อ facet{ $line_break }{ $line_break }{ $consent_flag } บันทึกในบันทึกการตรวจสอบของ facet ว่าเจ้าของอนุมัติแล้ว{ $line_break }เอเจนต์ส่งแฟล็กนี้เมื่อเจ้าของอนุมัติการเปลี่ยนแปลงที่เอเจนต์เสนอ{ $line_break }ไม่ใช้กับการเปลี่ยนแปลงที่เจ้าของขอเอง แฟล็กนี้ไม่มีผลต่อการเปลี่ยนชื่อ

journal.cli.sol.help.command.journal.facet.show = แสดงสรุป facet

journal.cli.sol.help.command.journal.facet.unmute = เลิกปิดเสียง facet (แสดงในรายการเริ่มต้น)

journal.cli.sol.help.command.journal.facet.update = อัปเดตการกำหนดค่า facet

journal.cli.sol.help.command.journal.facets = แสดงรายการ facet

journal.cli.sol.help.command.journal.import = แสดงเมทาดาทาทั้งหมดของข้อมูลนำเข้าหนึ่งรายการ

journal.cli.sol.help.command.journal.imports = แสดงข้อมูลนำเข้าล่าสุดพร้อมเมทาดาทา

journal.cli.sol.help.command.journal.read = อ่านเนื้อหาทั้งหมดของผลลัพธ์เอเจนต์หนึ่งรายการ

journal.cli.sol.help.command.journal.retention.config = แสดงหรืออัปเดตการกำหนดค่าการเก็บรักษา

journal.cli.sol.help.command.journal.retention.list = แสดงสื่อต้นฉบับที่พร้อมนำออก

journal.cli.sol.help.command.journal.search = ค้นหาในดัชนีของ journal{ $line_break }{ $line_break }ใช้คำสำคัญ 2-4 คำแทนคำถามภาษาธรรมชาติ คำถามอย่าง{ $line_break }{ $example_terms } ทำให้ผลค้นหาในดัชนีคำสำคัญ/{ $bm25 } คลาดเคลื่อน ไวยากรณ์: ใช้ { $or_operator }{ $line_break }เพื่อจับคู่คำใดก็ได้ ใช้เครื่องหมายคำพูดเพื่อจับคู่วลีตรงตัว และใช้ { $wildcard } เพื่อจับคู่คำนำหน้า{ $line_break }{ $n_flag }/{ $limit_flag } กำหนดผลลัพธ์สูงสุดต่อวัน ผลลัพธ์จัดกลุ่มตามวัน{ $line_break }เรียงจากล่าสุด สูงสุด 20 วันต่อหน้า { $offset_flag } ใช้ข้ามวัน { $d_flag }/{ $day_flag } ระบุ{ $line_break }วันเดียวและใช้ร่วมกับ { $day_from_flag } หรือ { $day_to_flag } ไม่ได้ หากไม่พบรายการ{ $line_break }ที่ตรงกับทุกคำภายใต้ตัวกรองอื่น (facet เอเจนต์ สตรีมข้อมูล และช่วงเวลา){ $line_break }ใน journal ทั้งหมด การตอบกลับจะมีป้าย { $relaxed } และผลจะตรงน้อยลง{ $line_break }การประเมินนี้เกิดก่อนกรองวันที่ ดังนั้นวันที่หรือช่วงว่าง{ $line_break }ไม่ได้แปลว่าช่วงนั้นไม่เคยกล่าวถึงคำค้น ขยายการค้นหาด้วยการตัดคำ{ $line_break }แล้วใช้ { $or_operator } จากนั้นใช้ { $wildcard } { $json_flag } ไม่มีผลต่อเอาต์พุต{ $line_break }เพราะทั้งสองแบบเป็น { $json }{ $line_break }อ่านผลลัพธ์หนึ่งรายการตามดัชนีล่าสุดด้วย "{ $command }" คัดลอกทั้งสามฟิลด์จากผลลัพธ์เดียวกัน อย่าใช้ ID ที่แสดงเป็นพาธไฟล์

journal.cli.sol.help.command.journal.storage.summary = แสดงสรุปพื้นที่จัดเก็บของ journal

journal.cli.sol.help.command.link.authorized.clients = แสดงใบรับรองไคลเอนต์ที่ได้รับอนุญาตทั้งหมด: ลายนิ้วมือ ป้ายชื่อ เวลาที่พบล่าสุด (รายการแบบไม่แบ่งกลุ่ม)

journal.cli.sol.help.command.link.confirm = ยืนยันเครื่องหมายของ journal สำหรับลิงก์ที่รอการยืนยัน

journal.cli.sol.help.command.link.join = เข้าร่วม { $solstone } ด้วยรหัสสั้นหรือลิงก์จับคู่

journal.cli.sol.help.command.link.list = แสดงอุปกรณ์ที่จับคู่ทั้งหมดพร้อมเวลาที่พบล่าสุด

journal.cli.sol.help.command.link.local.network.close = ปิดการเข้าถึง journal ของคุณจากอุปกรณ์บนเครือข่ายของคุณ

journal.cli.sol.help.command.link.local.network.open = เปิดให้เครื่องบนเครือข่ายของคุณเข้าถึง journal ของคุณ

journal.cli.sol.help.command.link.local.network.status = แสดงว่าอุปกรณ์บนเครือข่ายของคุณเข้าถึง journal ของคุณได้หรือไม่

journal.cli.sol.help.command.link.observer.pause = พักการทำงานของอุปกรณ์ที่เชื่อมโยง (ยังใช้ไม่ได้)

journal.cli.sol.help.command.link.pair = เริ่มลิงก์จับคู่ แสดงข้อมูลยืนยันตัวตนพร้อมใช้เพื่อเข้าร่วม และเลือกให้รอได้

journal.cli.sol.help.command.link.private.link.disable = ปิดเครือข่ายส่วนตัว

journal.cli.sol.help.command.link.private.link.setup = ตั้งค่าเครือข่ายส่วนตัว

journal.cli.sol.help.command.link.private.link.status = แสดงสถานะเครือข่ายส่วนตัว

journal.cli.sol.help.command.link.serve = ให้เข้าถึง journal ที่จับคู่แล้วผ่านบริดจ์ลิงก์ภายในเครื่อง

journal.cli.sol.help.command.link.set.label = ตั้งหรือล้างป้ายชื่อที่เจ้าของตั้งให้อุปกรณ์ที่จับคู่

journal.cli.sol.help.command.link.status = รายงานการลงทะเบียน สถานะ { $listen_ws } จำนวนทันเนลที่ใช้งาน และปลายทางรีเลย์

journal.cli.sol.help.command.link.top.level.status = แสดงสถานะลิงก์และรุ่นของ journal ปลายทางที่ตรวจพบ

journal.cli.sol.help.command.link.unpair = เพิกถอนอุปกรณ์ที่จับคู่ เมื่ออุปกรณ์นั้นเชื่อมต่อใหม่ จะไม่ผ่านการจับมือ { $tls }

journal.cli.sol.help.command.moved.navigate = ย้ายไปที่ "{ $command }" แล้ว

journal.cli.sol.help.command.settings.convey.status = แสดงสถานะเครือข่าย { $convey } และ URL ของแดชบอร์ด

journal.cli.sol.help.command.settings.identity.set = อัปเดตข้อมูลระบุตัวตนของเจ้าของ journal

journal.cli.sol.help.command.settings.identity.show = แสดงการกำหนดค่าข้อมูลระบุตัวตนของ journal

journal.cli.sol.help.command.settings.keys.clear = ล้างคีย์ API จากการกำหนดค่า journal

journal.cli.sol.help.command.settings.keys.set = ตั้งคีย์ API ในการกำหนดค่า journal

journal.cli.sol.help.command.settings.keys.show = แสดงสถานะคีย์ API ที่ตั้งไว้

journal.cli.sol.help.command.settings.keys.validate = ตรวจสอบคีย์ API ทั้งหมดที่ตั้งไว้ โดยค่าเริ่มต้นจะไม่บันทึกผลการตรวจสอบ

journal.cli.sol.help.command.settings.processing.set = ตั้งโหมดเลื่อนการประมวลผลและช่วงเวลาจัดการคิว

journal.cli.sol.help.command.settings.processing.show = แสดงการตั้งค่าการเลื่อนการประมวลผลที่มีผล

journal.cli.sol.help.command.settings.show = แสดงสรุปการตั้งค่า journal

journal.cli.sol.help.command.settings.transcribe.set.backend = ตั้งแบ็กเอนด์การถอดเสียง

journal.cli.sol.help.command.settings.transcribe.show = แสดงการกำหนดค่าแบ็กเอนด์การถอดเสียง

journal.cli.sol.help.command.speakers.attribute.segment = ระบุผู้พูด (ชั้น 1-3) ในช่วงเดียว{ $line_break }{ $line_break }จัดประเภทแต่ละประโยคโดยตรวจหาเจ้าของ ใช้เกณฑ์จากโครงสร้าง{ $line_break }และจับคู่ลายพิมพ์เสียง อาจเลือกให้เขียน { $labels_file }{ $line_break }และสะสมลายพิมพ์เสียงที่มีความมั่นใจสูง

journal.cli.sol.help.command.speakers.backfill = ระบุผู้พูดในทุกช่วงที่มีเวกเตอร์ฝังตัว{ $line_break }{ $line_break }ประมวลผลช่วงจากเก่าไปใหม่เพื่อสร้างลายพิมพ์เสียงทีละขั้น{ $line_break }ข้ามช่วงที่มี { $labels_file } อยู่แล้ว (รันซ้ำได้)

journal.cli.sol.help.command.speakers.backfill.last.seen = เติม { $last_seen_field } ย้อนหลังในแถวเมทาดาทาลายพิมพ์เสียงที่มีอยู่

journal.cli.sol.help.command.speakers.backfill.resume = ทำงานเติมข้อมูลการระบุผู้พูดย้อนหลังที่หยุดกลางคันหรือไม่สำเร็จต่อ

journal.cli.sol.help.command.speakers.backfill.status = แสดงสถานะงานเติมข้อมูลการระบุผู้พูดย้อนหลัง

journal.cli.sol.help.command.speakers.bootstrap = สร้างลายพิมพ์เสียงตั้งต้นจากช่วงที่มีผู้พูดคนเดียว{ $line_break }{ $line_break }สแกน journal ทั้งหมดเพื่อหาช่วงที่ { $speakers_file } ระบุผู้พูดไว้{ $line_break }เพียงคนเดียว ในช่วงเหล่านี้ เวกเตอร์ฝังตัวทั้งหมดที่ไม่ใช่ของเจ้าของ{ $line_break }เป็นของผู้พูดคนนั้น บันทึกเป็นลายพิมพ์เสียงโดยใช้จุดศูนย์กลางเสียงเจ้าของ{ $line_break }เพื่อลบส่วนของเสียงเจ้าของออก

journal.cli.sol.help.command.speakers.build.from.tags = สร้างจุดศูนย์กลางเสียงเจ้าของจากแท็กเจ้าของที่ติดด้วยตนเองและผ่านการตรวจสอบ

journal.cli.sol.help.command.speakers.confirm.owner = ยืนยันเสียงที่เสนอว่าเป็นของเจ้าของในเบราว์เซอร์{ $line_break }{ $line_break }คำสั่ง { $confirm_verb } แบบเนทีฟจะไม่บันทึกจุดศูนย์กลาง ตรวจทานและยืนยันเสียงที่เสนอในเบราว์เซอร์ที่ { $speakers_page }

journal.cli.sol.help.command.speakers.correct = แก้การระบุผู้พูดหนึ่งรายการทันที

journal.cli.sol.help.command.speakers.day.segments = แสดงรายการช่วงให้ตรวจทานผู้พูดสำหรับวันหนึ่ง

journal.cli.sol.help.command.speakers.detect = ตรวจหาเสียงที่อาจเป็นของเจ้าของ

journal.cli.sol.help.command.speakers.discover = ค้นหาผู้พูดที่ยังไม่รู้จักและพบซ้ำในหลายช่วง

journal.cli.sol.help.command.speakers.dismiss.cluster = เอากลุ่มที่ตรวจพบในปัจจุบันออกจากหน้ารายการ

journal.cli.sol.help.command.speakers.dismissals = แสดงรายการปิดกลุ่มผู้พูดที่รวมผลแล้ว

journal.cli.sol.help.command.speakers.identify = ระบุตัวตนให้กลุ่มผู้พูดที่ยังไม่รู้จักที่ตรวจพบ

journal.cli.sol.help.command.speakers.identify.operation = แสดงการระบุตัวตนผู้พูดหนึ่งรายการโดยปิดบังข้อมูล

journal.cli.sol.help.command.speakers.identify.operations = แสดงรายการระบุตัวตนผู้พูดโดยปิดบังข้อมูล

journal.cli.sol.help.command.speakers.identify.undo = ย้อนกลับการระบุตัวตนผู้พูดที่บันทึกผลแล้ว

journal.cli.sol.help.command.speakers.keep.separate.list = แสดงรายการคำยืนยันที่รวมผลแล้วสำหรับแยกผู้พูด

journal.cli.sol.help.command.speakers.link.import = เชื่อมชื่อผู้เข้าร่วมจากข้อมูลนำเข้าเป็นชื่ออื่นของเอนทิตีที่มีอยู่

journal.cli.sol.help.command.speakers.merge.names = รวมชื่อผู้พูดที่เขียนต่างกันเข้าในเอนทิตีหลัก

journal.cli.sol.help.command.speakers.owner.ready = ตรวจสอบว่าการตรวจพบเสียงเจ้าของพร้อมแสดงหรือยัง

journal.cli.sol.help.command.speakers.presence = แสดงว่าใครอยู่ใกล้กลุ่มเสียงที่ยังไม่รู้จักที่ตรวจพบ

journal.cli.sol.help.command.speakers.propagate.correction = ดูตัวอย่างหรือกระจายการแก้ไขภายในขอบเขตที่ระบุ{ $line_break }{ $line_break }หากต้องการย้อนกลับ ให้ใช้คำสั่งย่อยเดิมโดยสลับรหัสผู้พูดทั้งสอง

journal.cli.sol.help.command.speakers.rebuild.owner = สร้างจุดศูนย์กลางเสียงเจ้าของใหม่จากแท็กเจ้าของที่ติดด้วยตนเองในปัจจุบัน

journal.cli.sol.help.command.speakers.reject.owner = ปฏิเสธผลตรวจหาเสียงเจ้าของรุ่นที่แสดงอยู่

journal.cli.sol.help.command.speakers.repair = แก้ข้อมูลผู้พูดที่ปะปนจากชนิดอื่นนอกเหนือจาก { $person_type } โดยไม่เรียนรู้จากข้อมูลนั้นซ้ำ{ $line_break }{ $line_break }ตรวจข้อมูลระบุตัวตนและลายพิมพ์เสียง นำลายพิมพ์เสียงที่ปะปนจากชนิดอื่นนอกเหนือจาก { $person_type } ออก{ $line_break }แล้วอัปเดตป้ายช่วงด้วยการระบุผู้พูดใหม่ตามสถานะปัจจุบัน

journal.cli.sol.help.command.speakers.repair.resume = ทำงานซ่อมข้อมูลผู้พูดที่หยุดกลางคันหรือไม่สำเร็จต่อ

journal.cli.sol.help.command.speakers.repair.status = แสดงสถานะงานซ่อมข้อมูลผู้พูด

journal.cli.sol.help.command.speakers.resolve.names = จับคู่ชื่อผู้พูดที่เขียนต่างกันด้วยความคล้ายของลายพิมพ์เสียง{ $line_break }{ $line_break }เปรียบเทียบจุดศูนย์กลางลายพิมพ์เสียงระหว่างเอนทิตีทั้งหมด คู่ที่มีความคล้ายเชิงโคไซน์{ $line_break }> 0.90 จะถูกระบุว่าเป็นคนเดียวกัน ชื่อที่จับคู่ได้ชัดเจน{ $line_break }(ชื่อสั้นเป็นคำแรกของชื่อเต็ม) จะถูกรวมอัตโนมัติด้วยการเพิ่ม{ $line_break }ชื่อสั้นเป็นชื่ออื่นของเอนทิตีหลัก

journal.cli.sol.help.command.speakers.seed.from.imports = สร้างลายพิมพ์เสียงตั้งต้นจากช่วงนำเข้าที่มีข้อความถอดเสียงระบุผู้พูดแล้ว{ $line_break }{ $line_break }สแกนสตรีมข้อมูลนำเข้าเพื่อหาช่วงที่มีทั้ง { $transcript_file }{ $line_break }(พร้อมป้ายชื่อผู้พูด) และเวกเตอร์ฝังตัวของเสียง จับคู่เวกเตอร์ฝังตัวแต่ละรายการกับผู้พูด{ $line_break }ตามเวลา จับคู่ผู้พูดกับเอนทิตีที่มีอยู่ และบันทึกเวกเตอร์ฝังตัว{ $line_break }เป็นลายพิมพ์เสียงโดยป้องกันเสียงเจ้าของปะปน

journal.cli.sol.help.command.speakers.sentences = แสดงรหัสประโยคของแหล่งข้อมูลเดียวสำหรับตรวจทานผู้พูด

journal.cli.sol.help.command.speakers.status = แสดงสถานะระบบย่อยผู้พูดเป็น { $json }

journal.cli.sol.help.command.speakers.suggest = เสนอรายการผู้พูดที่ควรตรวจทาน

journal.cli.sol.help.command.speakers.tag.owner = ติดแท็กว่าหนึ่งประโยคเป็นเสียงเจ้าของ

journal.cli.sol.help.command.speakers.wipe = ย้ายไฟล์เสียงของผู้พูดทั้งหมดใน journal ไปถังขยะ{ $line_break }{ $line_break }เมื่อไม่ใช้ { $commit_flag } จะแสดงรายงานสิ่งที่จะย้าย เมื่อใช้{ $line_break }{ $commit_flag } จะย้ายไฟล์ NPZ ของเวกเตอร์ฝังตัวในช่วง ป้ายชื่อและรายการแก้ไขผู้พูด{ $line_break }ลายพิมพ์เสียงรายเอนทิตี จุดศูนย์กลางเสียงเจ้าของ สแนปช็อตเสียงที่เสนอว่าเป็นของเจ้าของ{ $line_break }และกลุ่มเสียงที่เสนอไปถังขยะ โดยกู้คืนได้จนกว่า{ $line_break }จะถูกลบถาวร ส่วน { $erase_flag } จะลบถาวรทันที{ $line_break }{ $line_break }เมื่อใช้ { $erase_flag } ตัวเลือก { $from_backups_flag } จะลบจากข้อมูลสำรองของคุณด้วย และ{ $line_break }{ $not_from_backups_flag } จะเก็บไว้ในข้อมูลสำรอง หากไม่ใช้ทั้งสองตัวเลือก จะใช้{ $line_break }การตั้งค่าถังขยะ

journal.cli.sol.help.command.status.top.level = แสดงสถานะเครือข่ายของ journal

journal.cli.sol.help.command.thinking.clear.local.endpoint = ล้างปลายทางผู้ให้บริการภายในเครื่องที่คุณกำหนดเอง

journal.cli.sol.help.command.thinking.confidential.disable = ปิด confidential processing

journal.cli.sol.help.command.thinking.confidential.enable = เปิด confidential processing

journal.cli.sol.help.command.thinking.confidential.recheck = ตรวจสอบ confidential processing อีกครั้ง

journal.cli.sol.help.command.thinking.confidential.status = แสดงสถานะ confidential processing

journal.cli.sol.help.command.thinking.keys.clear = ล้างคีย์ AI จากการกำหนดค่า journal

journal.cli.sol.help.command.thinking.keys.set = ตั้งคีย์ AI ในการกำหนดค่า journal

journal.cli.sol.help.command.thinking.keys.show = แสดงสถานะคีย์ AI ที่ตั้งไว้

journal.cli.sol.help.command.thinking.keys.validate = ตรวจสอบคีย์ AI ที่ตั้งไว้

journal.cli.sol.help.command.thinking.local.availability = แสดงว่าโมเดลบนเครื่องพร้อมใช้หรือไม่

journal.cli.sol.help.command.thinking.local.bootstrap = เริ่มตั้งค่าโมเดลบนเครื่อง

journal.cli.sol.help.command.thinking.local.bootstrap.cancel = ยกเลิกการตั้งค่าโมเดลบนเครื่อง

journal.cli.sol.help.command.thinking.local.bootstrap.status = แสดงสถานะการตั้งค่าบนเครื่อง

journal.cli.sol.help.command.thinking.local.models = แสดงรายการโมเดลบนเครื่อง

journal.cli.sol.help.command.thinking.local.readiness = แสดงความพร้อมของผู้ให้บริการบนเครื่อง

journal.cli.sol.help.command.thinking.local.status = แสดงสถานะผู้ให้บริการบนเครื่อง

journal.cli.sol.help.command.thinking.providers.set.active = ตั้งผู้ให้บริการและโมเดลที่ใช้สำหรับการคิดทั้งหมด

journal.cli.sol.help.command.thinking.providers.show = แสดงการกำหนดค่าผู้ให้บริการ

journal.cli.sol.help.command.thinking.set.local.endpoint = ตั้งปลายทางผู้ให้บริการภายในเครื่องที่คุณกำหนดเอง

journal.cli.sol.help.command.transcripts.read = อ่านข้อความถอดเสียงของวัน ช่วง หรือช่วงเวลา

journal.cli.sol.help.command.transcripts.scan = แสดงช่วงเวลาที่มีข้อความถอดเสียงในวันหนึ่ง

journal.cli.sol.help.command.transcripts.segments = แสดงรายการช่วงของวันหนึ่ง

journal.cli.sol.help.command.transcripts.speakers = แสดงรายการแก้ไขผู้พูดของข้อความถอดเสียงหนึ่งช่วง

journal.cli.sol.help.command.transcripts.stats = แสดงจำนวนข้อความถอดเสียงแยกตามวันสำหรับหนึ่งเดือน

journal.cli.sol.help.command.usage = Usage: { $syntax }

journal.cli.sol.help.computer = เครื่องนี้

journal.cli.sol.help.desc.about = แสดงเวอร์ชันและข้อมูลบิลด์ของ journal

journal.cli.sol.help.desc.call = เรียกใช้ { $api_term } ของแอป journal (สำหรับสคริปต์และงานดูแลระบบ)

journal.cli.sol.help.desc.import = นำเข้าไฟล์หรือไฟล์เก็บถาวรลงใน journal ของคุณ

journal.cli.sol.help.desc.journal = เริ่ม หยุด เปิด หรือตรวจดู journal บนเครื่องนี้

journal.cli.sol.help.desc.link = จับคู่คอมพิวเตอร์เครื่องนี้ในฐานะอุปกรณ์กับ journal บนคอมพิวเตอร์อีกเครื่อง

journal.cli.sol.help.desc.mcp = เชื่อมต่อเอเจนต์เขียนโค้ด ({ $claude_code }, { $codex }, { $gemini_cli }) กับ journal ของคุณ

journal.cli.sol.help.desc.skills = จัดการไฟล์ skill ของเอเจนต์เขียนโค้ดบนเครื่อง

journal.cli.sol.help.desc.status = แสดงสถานะเครือข่ายและการจับคู่ของ journal

journal.cli.sol.help.desc.update = ตรวจสอบและติดตั้งรายการอัปเดตของ { $solstone_name }

journal.cli.sol.help.journal = journal ของคุณ

journal.cli.sol.help.operation = การทำงาน: { $operation }

journal.cli.sol.help.parameter = { $shape ->
    *[count] { $syntax } [นับจำนวน]
    [multiple] { $syntax } [ระบุได้หลายค่า]
    [multiple_count] { $syntax } [ระบุได้หลายค่า, นับจำนวน]
    [required] { $syntax } [ต้องระบุ]
    [required_count] { $syntax } [ต้องระบุ, นับจำนวน]
    [required_multiple] { $syntax } [ต้องระบุ, ระบุได้หลายค่า]
    [required_multiple_count] { $syntax } [ต้องระบุ, ระบุได้หลายค่า, นับจำนวน]
    }

journal.cli.sol.help.parameter.default = { $shape ->
    *[plain] { $syntax } [ค่าเริ่มต้น: { $default_value }]
    [count] { $syntax } [ค่าเริ่มต้น: { $default_value }, นับจำนวน]
    [multiple] { $syntax } [ค่าเริ่มต้น: { $default_value }, ระบุได้หลายค่า]
    [multiple_count] { $syntax } [ค่าเริ่มต้น: { $default_value }, ระบุได้หลายค่า, นับจำนวน]
    [required] { $syntax } [ต้องระบุ, ค่าเริ่มต้น: { $default_value }]
    [required_count] { $syntax } [ต้องระบุ, ค่าเริ่มต้น: { $default_value }, นับจำนวน]
    [required_multiple] { $syntax } [ต้องระบุ, ค่าเริ่มต้น: { $default_value }, ระบุได้หลายค่า]
    [required_multiple_count] { $syntax } [ต้องระบุ, ค่าเริ่มต้น: { $default_value }, ระบุได้หลายค่า, นับจำนวน]
    }

journal.cli.sol.help.parameter.default.flag = { $shape ->
    *[plain] { $syntax } [ค่าเริ่มต้น: { $default_value }, ค่าแฟล็ก: { $flag_value }]
    [count] { $syntax } [ค่าเริ่มต้น: { $default_value }, ค่าแฟล็ก: { $flag_value }, นับจำนวน]
    [multiple] { $syntax } [ค่าเริ่มต้น: { $default_value }, ค่าแฟล็ก: { $flag_value }, ระบุได้หลายค่า]
    [multiple_count] { $syntax } [ค่าเริ่มต้น: { $default_value }, ค่าแฟล็ก: { $flag_value }, ระบุได้หลายค่า, นับจำนวน]
    [required] { $syntax } [ต้องระบุ, ค่าเริ่มต้น: { $default_value }, ค่าแฟล็ก: { $flag_value }]
    [required_count] { $syntax } [ต้องระบุ, ค่าเริ่มต้น: { $default_value }, ค่าแฟล็ก: { $flag_value }, นับจำนวน]
    [required_multiple] { $syntax } [ต้องระบุ, ค่าเริ่มต้น: { $default_value }, ค่าแฟล็ก: { $flag_value }, ระบุได้หลายค่า]
    [required_multiple_count] { $syntax } [ต้องระบุ, ค่าเริ่มต้น: { $default_value }, ค่าแฟล็ก: { $flag_value }, ระบุได้หลายค่า, นับจำนวน]
    }

journal.cli.sol.help.parameter.flag = { $shape ->
    *[plain] { $syntax } [ค่าแฟล็ก: { $flag_value }]
    [count] { $syntax } [ค่าแฟล็ก: { $flag_value }, นับจำนวน]
    [multiple] { $syntax } [ค่าแฟล็ก: { $flag_value }, ระบุได้หลายค่า]
    [multiple_count] { $syntax } [ค่าแฟล็ก: { $flag_value }, ระบุได้หลายค่า, นับจำนวน]
    [required] { $syntax } [ต้องระบุ, ค่าแฟล็ก: { $flag_value }]
    [required_count] { $syntax } [ต้องระบุ, ค่าแฟล็ก: { $flag_value }, นับจำนวน]
    [required_multiple] { $syntax } [ต้องระบุ, ค่าแฟล็ก: { $flag_value }, ระบุได้หลายค่า]
    [required_multiple_count] { $syntax } [ต้องระบุ, ค่าแฟล็ก: { $flag_value }, ระบุได้หลายค่า, นับจำนวน]
    }

journal.cli.sol.help.section.arguments = อาร์กิวเมนต์:

journal.cli.sol.help.section.commands = คำสั่ง:

journal.cli.sol.help.section.options = ตัวเลือก:

journal.cli.sol.help.title = { $solstone_name } - ใช้ journal ของคุณจากบรรทัดคำสั่ง

journal.cli.sol.help.tools = เครื่องมือ

journal.cli.sol.import.already.started = เริ่มแล้ว{ $line_break }

journal.cli.sol.import.argument.media = ต้องระบุอาร์กิวเมนต์ต่อไปนี้: media

journal.cli.sol.import.argument.unexpected = พบอาร์กิวเมนต์ที่ไม่คาดไว้: { $arguments }

journal.cli.sol.import.argument.unknown = ไม่รู้จักอาร์กิวเมนต์: { $token }

journal.cli.sol.import.duplicate.entries = { $entries_quantity ->
    *[other] { $solstone_import }: นำเข้าเมื่อ { $date } แล้ว ({ $entries } รายการ) จึงข้าม
    }

journal.cli.sol.import.duplicate.entries.literal = { $solstone_import }: นำเข้าเมื่อ { $date } แล้ว ({ $entries } รายการ) จึงข้าม{ $line_break }

journal.cli.sol.import.duplicate.entries.literal.unknown = { $solstone_import }: นำเข้าแล้วแต่ไม่ทราบวันที่ ({ $entries } รายการ) จึงข้าม{ $line_break }

journal.cli.sol.import.duplicate.entries.unknown = { $entries_quantity ->
    *[other] { $solstone_import }: นำเข้าแล้วแต่ไม่ทราบวันที่ ({ $entries } รายการ) จึงข้าม
    }

journal.cli.sol.import.duplicate.imported = { $solstone_import }: นำเข้าเมื่อ { $date } แล้ว จึงข้าม{ $line_break }

journal.cli.sol.import.duplicate.imported.unknown = { $solstone_import }: นำเข้าแล้วแต่ไม่ทราบวันที่ จึงข้าม{ $line_break }

journal.cli.sol.import.duplicate.skipping = { $solstone_import }: ข้อมูลนำเข้าซ้ำ จึงข้าม{ $line_break }

journal.cli.sol.import.duplicate.staged = { $solstone_import }: เตรียมไว้เป็น { $import_id } แล้ว จึงข้าม{ $line_break }

journal.cli.sol.import.duplicate.staged.unknown = { $solstone_import }: เตรียมไว้แล้วแต่ไม่ทราบรหัส จึงข้าม{ $line_break }

journal.cli.sol.import.help = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }นำเข้าสื่อผ่าน journal{ $line_break }

journal.cli.sol.import.host.option = "{ $option }" ใช้ได้เฉพาะกับ "{ $solstone_journal_importer }" บนเครื่องที่เก็บ journal ของคุณ

journal.cli.sol.import.journal.unreachable = { $solstone_import }: เชื่อมต่อกับ journal ไม่ได้ ให้เริ่มด้วย "{ $solstone_journal_up }" แล้วลองอีกครั้ง{ $line_break }

journal.cli.sol.import.notice.failed = แสดงการแจ้งเตือนวันนำเข้าไม่ได้: { $error }

journal.cli.sol.import.queued = จัดคิวประมวลผลแล้ว{ $line_break }

journal.cli.sol.import.response.malformed = { $solstone_import }: อ่านการตอบกลับจาก journal ไม่ได้{ $line_break }

journal.cli.sol.import.size.failed = แสดงขนาดข้อมูลนำเข้าไม่ได้: { $error }

journal.cli.sol.import.size.skipped = ข้าม { $skipped }{ $line_break }

journal.cli.sol.import.size.total = { $recordings_quantity ->
    *[other] บันทึก { $recordings } รายการใน { $days_quantity ->
            *[other] { $days } วัน
        }
    }

journal.cli.sol.import.stage.failed = { $solstone_import }: เตรียมข้อมูลนำเข้าไม่สำเร็จ: { $error }{ $line_break }

journal.cli.sol.import.staged.failed = { $solstone_import }: เตรียม { $staged_path } แล้ว แต่ยังไม่ได้จัดคิวประมวลผล: { $error }{ $line_break }

journal.cli.sol.import.staged.malformed = { $solstone_import }: เตรียม { $staged_path } แล้ว แต่ยังไม่ได้จัดคิวประมวลผล เพราะอ่านการตอบกลับจาก journal ไม่ได้{ $line_break }

journal.cli.sol.import.staged.path = เตรียม { $path } แล้ว{ $line_break }

journal.cli.sol.import.staged.timestamp = วันและเวลา { $timestamp }{ $line_break }

journal.cli.sol.import.staged.unreachable = { $solstone_import }: เตรียม { $staged_path } แล้ว แต่ยังไม่ได้จัดคิวประมวลผล เพราะเชื่อมต่อกับ journal ไม่ได้{ $line_break }

journal.cli.sol.import.task.queued = จัดคิวงานประมวลผล { $task_id } แล้ว{ $line_break }

journal.cli.sol.import.task.started = เริ่มเป็นงาน { $task_id } แล้ว{ $line_break }

journal.cli.sol.import.usage.error = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }นำเข้าสื่อผ่าน journal{ $line_break }{ $solstone_import }: ข้อผิดพลาด: { $error }{ $line_break }

journal.cli.sol.journal.facet.delete.yes = ข้อผิดพลาด: ต้องใช้ { $yes } เพื่อลบ facet

journal.cli.sol.launcher.cycle.mac = { $solstone_name }: พบวงวนในลิงก์สัญลักษณ์ของตัวเรียกใช้แบบเนทีฟ ให้ติดตั้งแอป journal ใหม่

journal.cli.sol.launcher.cycle.unix = { $solstone_name }: พบวงวนในลิงก์สัญลักษณ์ของตัวเรียกใช้แบบเนทีฟ ให้ติดตั้ง { $solstone_name } และ { $sibling } ใหม่

journal.cli.sol.launcher.dangling.mac = { $solstone_name }: ลิงก์สัญลักษณ์ของตัวเรียกใช้แบบเนทีฟไม่มีปลายทาง: { $path } ให้ติดตั้งแอป journal ใหม่

journal.cli.sol.launcher.dangling.unix = { $solstone_name }: ลิงก์สัญลักษณ์ของตัวเรียกใช้แบบเนทีฟไม่มีปลายทาง: { $path } ให้ติดตั้ง { $solstone_name } และ { $sibling } ใหม่

journal.cli.sol.launcher.executable.mac = { $solstone_name }: เรียกใช้โปรแกรม { $sibling } แบบเนทีฟไม่ได้: { $path } ให้ติดตั้งแอป journal ใหม่

journal.cli.sol.launcher.executable.unix = { $solstone_name }: เรียกใช้โปรแกรม { $sibling } แบบเนทีฟไม่ได้: { $path } ให้ติดตั้ง { $solstone_name } และ { $sibling } ใหม่

journal.cli.sol.launcher.missing.mac = { $solstone_name }: ไม่พบโปรแกรม { $sibling } แบบเนทีฟ: { $path } ให้ติดตั้งแอป journal ใหม่

journal.cli.sol.launcher.missing.unix = { $solstone_name }: ไม่พบโปรแกรม { $sibling } แบบเนทีฟ: { $path } ให้ติดตั้ง { $solstone_name } และ { $sibling } ใหม่

journal.cli.sol.link.argument.expected = อาร์กิวเมนต์ { $option }: ต้องระบุหนึ่งค่า

journal.cli.sol.link.argument.unrecognized = ไม่รู้จักอาร์กิวเมนต์: { $unknown }

journal.cli.sol.link.bundle.chain.empty = { $chain_pem } ไม่มีใบรับรอง

journal.cli.sol.link.bundle.chain.incomplete = { $chain_pem } มีใบรับรองที่ไม่สมบูรณ์

journal.cli.sol.link.bundle.endpoint.ip = ปลายทาง { $lan } ไม่มี IP

journal.cli.sol.link.bundle.endpoint.port = ปลายทาง { $lan } มีพอร์ตที่ไม่ถูกต้อง

journal.cli.sol.link.bundle.endpoints.list = { $local_endpoints } ใน { $peer_json } ต้องเป็นรายการ

journal.cli.sol.link.bundle.endpoints.objects = รายการใน { $local_endpoints } ของ { $peer_json } ต้องเป็นออบเจ็กต์

journal.cli.sol.link.bundle.exists = มีพาธข้อมูลยืนยันตัวตนอยู่แล้ว: { $path } หากจะจับคู่ใหม่ ให้ลบพาธนั้นแล้วรันอีกครั้ง

journal.cli.sol.link.bundle.exists.spent = มีพาธข้อมูลยืนยันตัวตนอยู่แล้ว: { $path } รหัสจับคู่ใช้ไปแล้ว ให้สร้างรหัสใหม่แล้วรันอีกครั้งหลังลบพาธนั้น

journal.cli.sol.link.bundle.files.incomplete = ชุดไฟล์ข้อมูลยืนยันตัวตนไม่ครบ

journal.cli.sol.link.bundle.files.missing = ไม่พบไฟล์ของชุด { $pl }: { $paths }

journal.cli.sol.link.bundle.home.missing = ระบุโฮมไดเรกทอรีสำหรับข้อมูลยืนยันตัวตนที่ใช้จับคู่อุปกรณ์นี้ไม่ได้

journal.cli.sol.link.bundle.invalid = ชุดข้อมูลลิงก์สำหรับป้ายชื่อ "{ $label }" ที่ { $path } ไม่ถูกต้อง: { $error } รัน "{ $solstone_link_join }" เพื่อจับคู่อุปกรณ์นี้

journal.cli.sol.link.bundle.multiple = พบชุดข้อมูลลิงก์หลายชุด: { $labels } ใช้ { $label } เพื่อเลือกชุดหนึ่ง

journal.cli.sol.link.bundle.none = ไม่พบชุดข้อมูลลิงก์ใน { $path } รัน "{ $solstone_link_join }" เพื่อจับคู่อุปกรณ์นี้

journal.cli.sol.link.bundle.path.missing = ไม่พบชุดข้อมูล { $pl }: { $path }

journal.cli.sol.link.bundle.peer.invalid = { $peer_json } ใน { $path } ไม่ถูกต้อง: { $error }

journal.cli.sol.link.confirm.done = ยืนยันเครื่องหมายของ journal ของคุณแล้ว ไม่ต้องทำอะไรเพิ่ม{ $line_break }

journal.cli.sol.link.confirm.error = { $solstone_link_confirm }: ข้อผิดพลาด: { $error }{ $line_break }

journal.cli.sol.link.confirm.help = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $line_break }ยืนยันเครื่องหมายของ journal สำหรับลิงก์ที่รอการยืนยัน{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $h_help }{ $space_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $label_label }{ $space_2 }ป้ายชื่อชุดข้อมูลลิงก์ (ค่าเริ่มต้นคือลิงก์เดียวที่จับคู่แล้ว){ $line_break }{ $mark_mark }{ $space_4 }คำสองคำของเครื่องหมายที่หน้าเครือข่ายใน journal ของคุณแสดง{ $line_break }{ $space_17 }ต้องระบุเมื่อไม่มีเทอร์มินัลให้ถามคุณ{ $line_break }

journal.cli.sol.link.confirm.success = จับคู่แล้ว{ $line_break }

journal.cli.sol.link.confirm.usage.error = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $solstone_link_confirm }: ข้อผิดพลาด: { $error }{ $line_break }

journal.cli.sol.link.held = รอให้คุณยืนยันเครื่องหมายของ journal ของคุณ สิ่งที่รออยู่จะยังไม่เข้าไปใน journal จนกว่าคุณจะยืนยัน{ $line_break }เมื่อพร้อม ให้รัน: { $solstone_link_confirm } { $label_1 } { $label }{ $line_break }

journal.cli.sol.link.join.code.invalid = รหัสจับคู่ไม่ตรงกับรูปแบบที่รองรับ ใช้ลิงก์จับคู่แบบ { $https_go_solstone_app_p }... จาก "{ $solstone_call_link_pair }"

journal.cli.sol.link.join.code.malformed = ลิงก์จับคู่ผิดรูปแบบ ใช้ค่า { $https_go_solstone_app_p }... แบบเต็มจากเอาต์พุตการจับคู่

journal.cli.sol.link.join.code.nonlocal = ลิงก์จับคู่ชี้ไปยังที่อยู่นอกเครือข่ายภายในที่เครื่องนี้จะใช้เชื่อมต่อ

journal.cli.sol.link.join.help = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $h_help }{ $space_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $home_home }{ $space_4 }{ $url } ฐานของตัวรับ{ $line_break }{ $code_code }{ $space_4 }{ $url } ของลิงก์จับคู่{ $line_break }{ $as_as_role }{ $space_3 }แท็กที่จะใช้เข้าร่วม (ไม่บังคับ){ $line_break }{ $label_label }{ $space_2 }ป้ายชื่อข้อมูลยืนยันตัวตนในเครื่อง (ค่าเริ่มต้นคือชื่อโฮสต์ของเครื่องนี้){ $line_break }{ $mark_mark }{ $space_4 }คำสองคำของเครื่องหมายที่หน้าเครือข่ายใน journal ของคุณแสดง{ $line_break }{ $space_17 }ต้องระบุเมื่อไม่มีเทอร์มินัลให้ถามคุณ{ $line_break }

journal.cli.sol.link.join.invalid.role = บทบาทไม่ถูกต้อง ต้องเป็นค่าใดค่าหนึ่ง: { $phone }, { $observer }{ $line_break }

journal.cli.sol.link.join.lock.error = { $solstone_link_join }: ข้อผิดพลาด: { $err }{ $line_break }

journal.cli.sol.link.join.paired = จับคู่แล้ว{ $line_break }ข้อมูลยืนยันตัวตน: { $path }{ $line_break }

journal.cli.sol.link.join.pairing.unavailable = ใช้ช่องทางจับคู่ลิงก์ไม่ได้{ $line_break }

journal.cli.sol.link.join.required.code = ต้องระบุอาร์กิวเมนต์ต่อไปนี้: { $code }

journal.cli.sol.link.join.response.large = { $local_endpoints } ในการตอบกลับการจับคู่มีขนาดใหญ่เกินไป{ $line_break }

journal.cli.sol.link.join.target.host = ปลายทางในลิงก์จับคู่ไม่มีโฮสต์

journal.cli.sol.link.join.target.port = ปลายทางในลิงก์จับคู่ไม่ได้ระบุพอร์ตอย่างชัดเจน

journal.cli.sol.link.join.usage.error = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $solstone_link_join }: ข้อผิดพลาด: { $error }{ $line_break }

journal.cli.sol.link.label.character = { $label } มีได้เฉพาะตัวอักษร ตัวเลข "-", "_" และ "."

journal.cli.sol.link.label.empty = { $label } ต้องไม่ว่าง

journal.cli.sol.link.label.length = { $label } ต้องมีไม่เกิน 80 อักขระ

journal.cli.sol.link.label.separator = { $label } ต้องไม่มีตัวคั่นพาธ

journal.cli.sol.link.label.start = { $label } ต้องไม่ขึ้นต้นด้วย "."

journal.cli.sol.link.label.traversal = { $label } ต้องไม่มี ".."

journal.cli.sol.link.mark.ask.identified = ตรงกับที่ journal ของคุณแสดงไหม? พิมพ์ { $yes } หรือ { $no }:

journal.cli.sol.link.mark.ask.unavailable = พิมพ์ { $continue } เพื่อจับคู่ต่อ หรือ { $cancel } เพื่อหยุด:

journal.cli.sol.link.mark.confirm.cancel = ยกเลิกการจับคู่แล้ว เมื่อพร้อม ให้รับลิงก์จับคู่ใหม่จาก journal ของคุณแล้วรัน { $solstone_link_join } อีกครั้ง{ $line_break }

journal.cli.sol.link.mark.confirm.mismatch = ยังไม่ได้จับคู่{ $line_break }คุณระบุว่าเครื่องหมายนี้ไม่ตรงกับที่ journal ของคุณแสดง จึงยังไม่ได้จับคู่เครื่องนี้ คุณอาจวางลิงก์ผิดหรือมีบางอย่างผิดปกติ รับลิงก์จับคู่ใหม่จาก journal ของคุณแล้วรัน { $solstone_link_join } อีกครั้ง หรือส่งอีเมลไปที่ { $support_solstone_app } เพื่อขอความช่วยเหลือ{ $line_break }

journal.cli.sol.link.mark.confirm.terminal = { $solstone_link_confirm } ถามคุณเรื่องเครื่องหมายของ journal ที่นี่ไม่ได้ ให้รันในเทอร์มินัลหรือระบุคำสองคำของเครื่องหมายด้วย { $mark_word_word }{ $line_break }

journal.cli.sol.link.mark.confirm.unavailable = เครื่องนี้ระบุเครื่องหมายของ journal ไม่ได้ จึงเปรียบเทียบคำที่คุณให้ไม่ได้ กำลังรอให้คุณยืนยันเครื่องหมายของ journal ของคุณ สิ่งที่รออยู่จะยังไม่เข้าไปใน journal จนกว่าคุณจะยืนยัน รัน { $solstone_link_confirm } ในเทอร์มินัลเพื่อตัดสินใจเอง{ $line_break }

journal.cli.sol.link.mark.confirm.wrong = ยังไม่ได้จับคู่{ $line_break }คำของเครื่องหมายที่คุณระบุไม่ตรงกับเครื่องหมายของ journal จึงยังไม่ได้จับคู่เครื่องนี้ ตรวจคำทั้งสอง รับลิงก์จับคู่ใหม่จาก journal ของคุณ แล้วรัน { $solstone_link_join } อีกครั้ง{ $line_break }

journal.cli.sol.link.mark.join.cancel = ยกเลิกการจับคู่แล้ว ข้อมูลที่เครื่องนี้เก็บไว้ไม่ได้ถูกส่งไปยัง journal นั้นผ่านลิงก์นี้ เมื่อพร้อม ให้รับลิงก์จับคู่ใหม่จาก journal ของคุณแล้วรัน { $solstone_link_join } อีกครั้ง{ $line_break }

journal.cli.sol.link.mark.join.mismatch = ยังไม่ได้จับคู่{ $line_break }คุณระบุว่าเครื่องหมายนี้ไม่ตรงกับที่ journal ของคุณแสดง จึงยังไม่ได้จับคู่เครื่องนี้ และข้อมูลที่เครื่องนี้เก็บไว้ไม่ได้ถูกส่งไปยัง journal นั้นผ่านลิงก์นี้ คุณอาจวางลิงก์ผิดหรือมีบางอย่างผิดปกติ รับลิงก์จับคู่ใหม่จาก journal ของคุณแล้วรัน { $solstone_link_join } อีกครั้ง หรือส่งอีเมลไปที่ { $support_solstone_app } เพื่อขอความช่วยเหลือ{ $line_break }

journal.cli.sol.link.mark.join.unverifiable = ตรวจสอบไม่ได้{ $line_break }เครื่องนี้ระบุเครื่องหมายของ journal ไม่ได้ จึงเปรียบเทียบคำที่คุณให้ไม่ได้ เครื่องนี้ยังไม่ได้จับคู่ และข้อมูลที่เก็บไว้ไม่ได้ถูกส่งไปยัง journal นั้นผ่านลิงก์นี้ รับลิงก์จับคู่ใหม่จาก journal ของคุณแล้วรัน { $solstone_link_join } ในเทอร์มินัลเพื่อตัดสินใจเอง{ $line_break }

journal.cli.sol.link.mark.join.wrong = ยังไม่ได้จับคู่{ $line_break }คำของเครื่องหมายที่คุณระบุไม่ตรงกับเครื่องหมายของ journal จึงยังไม่ได้จับคู่เครื่องนี้ และข้อมูลที่เครื่องนี้เก็บไว้ไม่ได้ถูกส่งไปยัง journal นั้นผ่านลิงก์นี้ ตรวจคำทั้งสอง รับลิงก์จับคู่ใหม่จาก journal ของคุณ แล้วรัน { $solstone_link_join } อีกครั้ง{ $line_break }

journal.cli.sol.link.mark.prompt.identified = อีกหนึ่งขั้นตอน: ตรวจเครื่องหมายของ journal ของคุณ{ $line_break }{ $line_break }{ $space_2 }เครื่องหมายของ journal: { $spoken }{ $line_break }{ $line_break }journal แสดงเครื่องหมายนี้ในหน้าเครือข่าย เครื่องหมายทั้งสองต้องตรงกันทุกคำ{ $line_break }ตรงกับที่ journal ของคุณแสดงไหม? พิมพ์ { $yes } หรือ { $no }:{ $line_break }

journal.cli.sol.link.mark.prompt.unavailable = อีกหนึ่งขั้นตอน: ตรวจเครื่องหมายของ journal ของคุณ{ $line_break }{ $line_break }{ $space_2 }เครื่องหมายของ journal ของคุณ: ยังดูไม่ได้ตอนนี้{ $line_break }{ $line_break }ตรวจสอบไม่ได้{ $line_break }เครื่องนี้ระบุเครื่องหมายของ journal ของคุณไม่ได้ จึงไม่มีเครื่องหมายให้เทียบ ใช้ { $continue } เฉพาะเมื่อแน่ใจว่าลิงก์มาจาก journal ของคุณ{ $line_break }พิมพ์ { $continue } เพื่อจับคู่ต่อ หรือ { $cancel } เพื่อหยุด:{ $line_break }

journal.cli.sol.link.mark.terminal.required = { $solstone_link_join } ถามคุณเรื่องเครื่องหมายของ journal ที่นี่ไม่ได้ ให้รันในเทอร์มินัลหรือระบุคำสองคำของเครื่องหมายด้วย { $mark_word_word }{ $line_break }

journal.cli.sol.link.mark.usage = ระบุคำสองคำของเครื่องหมายของ journal ของคุณ เช่น { $mark_bramble_quokka }{ $line_break }

journal.cli.sol.link.pair.closed = จับคู่ไม่สำเร็จ: ช่วงเวลาจับคู่ปิดหรือหมดอายุแล้ว สร้างรหัสจับคู่ใหม่แล้วลองอีกครั้ง

journal.cli.sol.link.pair.enrollment = รีเลย์ปฏิเสธการลงทะเบียนอุปกรณ์ ({ $endpoint } { $http } { $status })

journal.cli.sol.link.pair.failed = จับคู่ไม่สำเร็จ ({ $code }) สร้างรหัสจับคู่ใหม่แล้วลองอีกครั้ง

journal.cli.sol.link.pair.listener = เชื่อมต่อกับตัวรับการจับคู่ไม่ได้

journal.cli.sol.link.pair.rejected = จับคู่ไม่สำเร็จ ({ $http } { $status }): ช่วงเวลาจับคู่ปิดแล้วหรือรหัสถูกใช้ไปแล้ว

journal.cli.sol.link.relay.abnormal = การเชื่อมต่อรีเลย์ปิดผิดปกติ ลองอีกครั้งหรือใช้ { $direct } บน { $lan_vpn }

journal.cli.sol.link.relay.closed = ช่วงเวลาจับคู่ผ่านรีเลย์ปิดแล้ว รัน { $solstone_link_join } อีกครั้งด้วยรหัสใหม่

journal.cli.sol.link.relay.offline = รีเลย์รายงานว่า journal ของคุณออฟไลน์ ให้เริ่ม journal หรือใช้ { $direct } บน lan/vpn

journal.cli.sol.link.relay.overflow = รีเลย์รับงานมากเกินไปชั่วคราว ลองอีกครั้งหรือใช้ { $direct } บน { $lan_vpn }

journal.cli.sol.link.relay.stalled = การเชื่อมต่อรีเลย์ค้าง ลองอีกครั้งหรือใช้ { $direct } บน { $lan_vpn }

journal.cli.sol.link.relay.unauthorized = รีเลย์ปฏิเสธโทเค็นของอุปกรณ์นี้ รัน { $solstone_link_join } อีกครั้งสำหรับอุปกรณ์นี้

journal.cli.sol.link.relay.unknown = รีเลย์ไม่รู้จัก journal นี้ รัน { $solstone_link_join } อีกครั้ง

journal.cli.sol.link.relay.unpaid = รีเลย์ปฏิเสธการเชื่อมต่อ หากคุณเชื่อมต่อกับ journal ของคุณโดยตรงได้ ให้เปลี่ยนไปใช้ { $direct }

journal.cli.sol.link.relay.upgrade = รีเลย์ปฏิเสธการอัปเกรดเป็น WebSocket ตรวจ { $relay_url } แล้วลองอีกครั้ง

journal.cli.sol.link.response.attestation = การตอบกลับการจับคู่ไม่มี { $home_attestation }

journal.cli.sol.link.response.cert = การตอบกลับการจับคู่ไม่มี { $client_cert }

journal.cli.sol.link.response.chain = การตอบกลับการจับคู่ไม่มี { $ca_chain }

journal.cli.sol.link.response.endpoints = { $local_endpoints } ในการตอบกลับการจับคู่ต้องเป็นอาร์เรย์

journal.cli.sol.link.response.instance = การตอบกลับการจับคู่ไม่มี { $instance_id }

journal.cli.sol.link.response.key = การตอบกลับการจับคู่ไม่มีคีย์ไคลเอนต์ที่สร้างขึ้น

journal.cli.sol.link.serve.bind.failed = ผูกที่อยู่ { $value_127_0_0_1 }{ $port } ไม่ได้: ผูกที่อยู่ไม่สำเร็จ

journal.cli.sol.link.serve.bind.in.use = ผูกที่อยู่ { $value_127_0_0_1 }{ $port } ไม่ได้: มีการใช้ที่อยู่นี้อยู่แล้ว "{ $solstone_link_serve }" อีกรายการหรือ Convey อาจใช้พอร์ตนั้นอยู่

journal.cli.sol.link.serve.bridge.failed = ตั้งค่าบริดจ์ลิงก์แบบเนทีฟไม่สำเร็จก่อนเริ่มให้บริการ ติดตั้ง { $solstone_core } ใหม่แล้วลองอีกครั้ง

journal.cli.sol.link.serve.credentials.invalid = ข้อมูลยืนยันตัวตนของลิงก์ไม่ถูกต้อง รัน { $solstone_link_join } ก่อน { $solstone_link_serve }

journal.cli.sol.link.serve.forward.direct = กำลังส่งต่อ { $value_127_0_0_1 }{ $port } -> { $mark } ผ่านการเชื่อมต่อโดยตรง{ $line_break }

journal.cli.sol.link.serve.forward.direct.unnamed = กำลังส่งต่อ { $value_127_0_0_1 }{ $port } -> journal ของคุณผ่านการเชื่อมต่อโดยตรง{ $line_break }

journal.cli.sol.link.serve.forward.either = กำลังส่งต่อ { $value_127_0_0_1 }{ $port } -> { $mark } โดยตรงหรือผ่านรีเลย์{ $line_break }

journal.cli.sol.link.serve.forward.either.unnamed = กำลังส่งต่อ { $value_127_0_0_1 }{ $port } -> journal ของคุณโดยตรงหรือผ่านรีเลย์{ $line_break }

journal.cli.sol.link.serve.forward.relay = กำลังส่งต่อ { $value_127_0_0_1 }{ $port } -> { $mark } ผ่านรีเลย์เท่านั้น{ $line_break }

journal.cli.sol.link.serve.forward.relay.unnamed = กำลังส่งต่อ { $value_127_0_0_1 }{ $port } -> journal ของคุณผ่านรีเลย์เท่านั้น{ $line_break }

journal.cli.sol.link.serve.mark.unnamed = ชุดข้อมูลลิงก์นี้ไม่มีรหัส journal จึงระบุชื่อไม่ได้ รัน { $solstone_link_join } อีกครั้ง{ $line_break }

journal.cli.sol.link.serve.policy.conflict = อาร์กิวเมนต์ { $direct }: ใช้ร่วมกับ { $relay_only } ไม่ได้

journal.cli.sol.link.serve.port.invalid = อาร์กิวเมนต์ { $port }: ค่าจำนวนเต็มไม่ถูกต้อง "{ $value }"

journal.cli.sol.link.serve.port.range = { $port } ต้องอยู่ระหว่าง 1 ถึง 65535

journal.cli.sol.link.serve.runtime.unavailable = ใช้รันไทม์ลิงก์แบบเนทีฟไม่ได้ ติดตั้ง { $solstone_core } ใหม่แล้วลองอีกครั้ง

journal.cli.sol.link.serve.unavailable = ใช้ช่องทางให้บริการลิงก์ไม่ได้{ $line_break }

journal.cli.sol.link.serve.usage.error = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $line_break }{ $solstone_link_serve }: ข้อผิดพลาด: { $error }{ $line_break }

journal.cli.sol.link.serve.warning = คำเตือน: ใช้เพื่อการพัฒนาบนระบบที่เชื่อถือได้เท่านั้น{ $line_break }บริดจ์นี้ให้โปรแกรมที่เรียกจากภายในเครื่องใช้สิทธิ์ { $api } ของ journal ได้ทั้งหมดในฐานะเจ้าของที่จับคู่ไว้{ $line_break }รันเฉพาะบนระบบที่คุณเชื่อถือซอฟต์แวร์ทั้งหมดที่ทำงานอยู่

journal.cli.sol.link.sighting.certainty = { $line_break }{ $line_break }ผลนี้ยืนยันได้แน่นอนน้อยกว่าการเชื่อมต่อโดยตรง

journal.cli.sol.link.sighting.claim.unshown = สิ่งที่ตอบกลับ:{ $space_2 }แสดงข้อมูลระบุตัวตนที่อีกฝั่งแจ้งไม่ได้ (แจ้งมาแต่ยังไม่ได้ตรวจสอบ)

journal.cli.sol.link.sighting.claimed = สิ่งที่ตอบกลับ:{ $space_2 }{ $spoken } (แจ้งมาแต่ยังไม่ได้ตรวจสอบ)

journal.cli.sol.link.sighting.direct = พบ journal ที่ไม่รู้จักที่ { $addr }:

journal.cli.sol.link.sighting.journal = journal ของคุณ:{ $space_3 }{ $spoken }

journal.cli.sol.link.sighting.no.identity = สิ่งที่ตอบกลับ:{ $space_2 }ไม่ได้แสดงข้อมูลระบุตัวตน

journal.cli.sol.link.sighting.relay = พบ journal ที่ไม่รู้จักผ่านรีเลย์:

journal.cli.sol.link.sighting.reset = { $line_break }{ $line_break }หากเพิ่งรีเซ็ต journal ของคุณ ให้จับคู่อุปกรณ์นี้อีกครั้ง

journal.cli.sol.link.status.error = { $solstone_link_status }: ข้อผิดพลาด: { $error }{ $line_break }

journal.cli.sol.link.status.help = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $line_break }แสดงสถานะลิงก์และรุ่นของ journal ปลายทางที่ตรวจพบ{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $h_help }{ $space_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $label_label }{ $space_2 }ป้ายชื่อชุดข้อมูลลิงก์ (ค่าเริ่มต้นคือลิงก์เดียวที่จับคู่แล้ว){ $line_break }

journal.cli.sol.link.status.label = ป้ายชื่อ: { $label }{ $line_break }

journal.cli.sol.link.status.live = สถานะ: { $state }{ $line_break }

journal.cli.sol.link.status.persist.warning = คำเตือน: ระบบอาจยังไม่ได้บันทึกการเปลี่ยนแปลงการเชื่อมต่อ เก็บข้อมูลยืนยันตัวตนของคุณไว้ สถานะก่อนหน้าอาจยังอยู่บนดิสก์{ $line_break }

journal.cli.sol.link.status.stopped = สถานะ: หยุดแล้ว{ $line_break }

journal.cli.sol.link.status.usage.error = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $solstone_link_status }: ข้อผิดพลาด: { $error }{ $line_break }

journal.cli.sol.link.status.version.fresh = รุ่นของ journal: { $version }{ $line_break }

journal.cli.sol.link.status.version.last = รุ่นของ journal: { $version } (ล่าสุดที่ทราบ){ $line_break }

journal.cli.sol.link.status.version.unknown = รุ่นของ journal: ไม่ทราบ{ $line_break }

journal.cli.sol.link.transport.credential = ข้อมูลยืนยันตัวตนของลิงก์ไม่ถูกต้อง รัน { $solstone_link_join } อีกครั้งสำหรับอุปกรณ์นี้

journal.cli.sol.link.transport.enroll.rejected = การลงทะเบียนกับรีเลย์ถูกปฏิเสธด้วย { $http } { $status } รัน { $solstone_link_join } อีกครั้งหากการรับรองชุดข้อมูลล้าสมัย

journal.cli.sol.link.transport.enrollment = ใช้ข้อมูลยืนยันตัวตนของลิงก์หรือลงทะเบียนกับรีเลย์ไม่สำเร็จ รัน { $solstone_link_join } อีกครั้งหากลองใหม่แล้วยังมีปัญหา

journal.cli.sol.link.transport.framing = แบ่งเฟรมสตรีมข้อมูล { $spl } ระหว่างให้บริการไม่สำเร็จ ลองอีกครั้ง หากยังมีปัญหาให้จับคู่ใหม่

journal.cli.sol.link.transport.http = แยกวิเคราะห์การตอบกลับของ journal ผ่านลิงก์ไม่ได้ ให้อัปเดตทั้งสองฝั่งหรือลองอีกครั้ง

journal.cli.sol.link.transport.io = I/O ของการรับส่งข้อมูลผ่านลิงก์ระหว่างให้บริการไม่สำเร็จ ตรวจว่าเชื่อมต่อกับ journal ผ่าน { $lan_vpn } หรือรีเลย์ได้ แล้วลองอีกครั้ง

journal.cli.sol.link.transport.json = แยกวิเคราะห์ { $json } ของรีเลย์หรือบริดจ์ไม่ได้ ตรวจ { $url } ของรีเลย์แล้วลองอีกครั้ง

journal.cli.sol.link.transport.no.endpoint = ไม่มีที่อยู่ปลายทางของ journal ที่ใช้ได้ รัน { $solstone_link_join } อีกครั้งหรือระบุ { $relay_url } หากไม่ได้ตั้งใจใช้ { $direct }

journal.cli.sol.link.transport.not.paired = ไม่มีข้อมูลยืนยันตัวตนของลิงก์ รัน { $solstone_link_join } ก่อน { $solstone_link_serve }

journal.cli.sol.link.transport.offset = หาค่าชดเชยเวลาท้องถิ่นไม่สำเร็จ ตรวจนาฬิการะบบแล้วลองอีกครั้ง

journal.cli.sol.link.transport.pair.data = ข้อมูลการจับคู่ที่เก็บไว้ไม่ถูกต้อง รัน { $solstone_link_join } อีกครั้งสำหรับอุปกรณ์นี้

journal.cli.sol.link.transport.refresh.rejected = รีเลย์ปฏิเสธการต่ออายุโทเค็นด้วย { $http } { $status } รัน { $solstone_link_join } อีกครั้งสำหรับอุปกรณ์นี้

journal.cli.sol.link.transport.rejected = journal ที่จับคู่ปฏิเสธคำขอเชื่อมผ่านลิงก์ด้วย { $http } { $status }

journal.cli.sol.link.transport.tls = การจับมือเพื่อเชื่อมต่อแบบปลอดภัยไม่สำเร็จ รัน { $solstone_link_join } อีกครั้งหากใบรับรองของ journal หรือการจับคู่เปลี่ยนไป

journal.cli.sol.link.unpaired.instructions = อุปกรณ์นี้เชื่อมต่อกับ journal ของคุณด้วยการจับคู่ที่บันทึกไว้ไม่ได้ หากจะจับคู่ใหม่ ให้หยุด "{ $solstone_link_serve }" ลบโฟลเดอร์ { $path } รัน "{ $solstone_link_join_code_new_pa }" แล้วเริ่ม "{ $solstone_link_serve }" อีกครั้ง{ $line_break }

journal.cli.sol.moved = "{ $command }" ย้ายไปที่ "{ $journal_command } { $command }" แล้ว ให้รันคำสั่งนั้นแทน{ $line_break }(คำสั่งสำหรับรัน journal บนเครื่องนี้อยู่ภายใต้ "{ $journal_command }" ดู "{ $journal_help }")

journal.cli.sol.moved.navigate = ย้ายไปที่ "{ $solstone_journal_navigate }" แล้ว ให้รันคำสั่งนั้นแทน{ $line_break }

journal.cli.sol.profile.cadence = ความถี่การติดต่อ:

journal.cli.sol.profile.description = คำอธิบาย: { $value }

journal.cli.sol.profile.detached = facet ที่เลิกเชื่อมโยง: { $detached_label }

journal.cli.sol.profile.entity.id = รหัสเอนทิตี: { $value }

journal.cli.sol.profile.full.interactions = { $space_2 }จำนวนการติดต่อใน 30 วันล่าสุด: { $value }

journal.cli.sol.profile.full.interval = { $space_2 }ระยะห่างเฉลี่ย (วัน): { $value }

journal.cli.sol.profile.full.last.seen = { $space_2 }พบล่าสุด: { $value }

journal.cli.sol.profile.full.quiet = { $space_2 }จำนวนวันที่ขาดการติดต่อ: { $value }

journal.cli.sol.profile.identity = { $name } · { $kind } · facets={ $facets } · self={ $self_value } · hidden={ $hidden }

journal.cli.sol.profile.interactions = จำนวนการติดต่อใน 30 วันล่าสุด: { $value }

journal.cli.sol.profile.interval = ระยะห่างเฉลี่ย (วัน): { $value }

journal.cli.sol.profile.last.seen = พบล่าสุด: { $value }

journal.cli.sol.profile.name = ชื่อ: { $value }

journal.cli.sol.profile.not.found = ไม่พบโปรไฟล์: { $name }

journal.cli.sol.profile.quiet = จำนวนวันที่ขาดการติดต่อ: { $value }

journal.cli.sol.profile.type = type: { $value }

journal.cli.sol.resident.platform = ใช้สัญญาณให้หยุดทำงานบนแพลตฟอร์มนี้ไม่ได้

journal.cli.sol.resident.signal = ตั้งค่าสัญญาณของโปรเซส { $solstone_name } แบบเนทีฟที่ทำงานอยู่เบื้องหลังไม่สำเร็จ: { $error }

journal.cli.sol.resident.startup = ฟลัชเอาต์พุตขณะเริ่มโปรเซส { $solstone_name } แบบเนทีฟที่ทำงานอยู่เบื้องหลังไม่สำเร็จ: { $error }

journal.cli.sol.root.inspect = ระบุรากโปรเจกต์ { $solstone_name } แบบเนทีฟไม่สำเร็จ: ตรวจไฟล์ปฏิบัติการปัจจุบันไม่ได้: { $error }

journal.cli.sol.root.package = ระบุรากโปรเจกต์ { $solstone_name } แบบเนทีฟไม่สำเร็จ: หาชุดซอร์สที่เช็กเอาต์จาก Git หรือแพ็กเกจ { $solstone_name } ที่ติดตั้งไว้จาก { $path } ไม่ได้

journal.cli.sol.skills.agent.invalid = { $skill_command }: ข้อผิดพลาด: ไม่รองรับ { $agent_flag } { $agent }

journal.cli.sol.skills.agent.required = { $skill_command }: ข้อผิดพลาด: { $agent_flag } ต้องระบุค่า

journal.cli.sol.skills.argument.invalid = { $skill_command }: ข้อผิดพลาด: ไม่รู้จักอาร์กิวเมนต์ { $argument }

journal.cli.sol.skills.bundle.linked = skill ที่มาพร้อมโปรแกรมมีรายการที่เป็นลิงก์หรือรายการชนิดพิเศษ

journal.cli.sol.skills.cleanup.failed = รีเฟรช skill ของผู้ใช้: ติดตั้ง { $path } แล้ว ล้าง skill เก่าที่ { $backup } ไม่สำเร็จ: { $error }

journal.cli.sol.skills.config.decode = ถอดรหัส journal ในการกำหนดค่าไม่สำเร็จ: { $kind }

journal.cli.sol.skills.config.not.directory = { $path } ไม่ใช่ไดเรกทอรี

journal.cli.sol.skills.copy.special = ไม่อนุญาตไฟล์ชนิดพิเศษในโครงสร้าง skill ของผู้ใช้

journal.cli.sol.skills.copy.symlink = ไม่อนุญาตลิงก์สัญลักษณ์ในโครงสร้าง skill ของผู้ใช้

journal.cli.sol.skills.cwd.failed = { $solstone }: ใช้ไดเรกทอรีทำงานของ skill แบบเนทีฟไม่ได้: { $error } รันคำสั่งนี้จากไดเรกทอรีที่เข้าถึงได้

journal.cli.sol.skills.exe.current = ระบุไฟล์ปฏิบัติการปัจจุบันไม่ได้: { $error }

journal.cli.sol.skills.exe.parent = ไฟล์ปฏิบัติการปัจจุบันไม่มีไดเรกทอรีแม่

journal.cli.sol.skills.file.utf = { $skill_file } ไม่ใช่ { $encoding } ที่ถูกต้อง: { $error }

journal.cli.sol.skills.home.absolute = โฮมไดเรกทอรีต้องเป็นพาธสัมบูรณ์

journal.cli.sol.skills.home.missing = { $solstone }: ใช้โฮมไดเรกทอรีของ skill แบบเนทีฟไม่ได้ ตั้ง { $home } เป็นโฮมไดเรกทอรีของคุณ

journal.cli.sol.skills.identity.census = อ่านข้อมูลสำรวจรายการไม่สำเร็จ: { $detail }

journal.cli.sol.skills.identity.home.must.be.absolute = โฮมไดเรกทอรีต้องเป็นพาธสัมบูรณ์

journal.cli.sol.skills.identity.installation.identity.is.unsupported.for.android = Android ไม่รองรับข้อมูลระบุตัวตนของการติดตั้ง

journal.cli.sol.skills.identity.io.clone.namespace.directory = ทำสำเนาไดเรกทอรีเนมสเปซ: { $error }

journal.cli.sol.skills.identity.io.clone.namespace.registry = ทำสำเนาทะเบียนเนมสเปซ: { $error }

journal.cli.sol.skills.identity.io.open.home.directory = เปิดโฮมไดเรกทอรี: { $error }

journal.cli.sol.skills.identity.io.open.namespace.directory = เปิดไดเรกทอรีเนมสเปซ: { $error }

journal.cli.sol.skills.identity.io.open.namespace.registry = เปิดทะเบียนเนมสเปซ: { $error }

journal.cli.sol.skills.identity.io.read.namespace.registry = อ่านทะเบียนเนมสเปซ: { $error }

journal.cli.sol.skills.identity.io.stat.storage.directory = อ่านสถานะของไดเรกทอรีจัดเก็บด้วย stat: { $error }

journal.cli.sol.skills.identity.io.stat.storage.file = อ่านสถานะของไฟล์จัดเก็บด้วย stat: { $error }

journal.cli.sol.skills.identity.namespace.entry.is.not.lowercase.hex = รายการในเนมสเปซไม่ใช่เลขฐานสิบหกตัวพิมพ์เล็ก

journal.cli.sol.skills.identity.namespace.registry.entries.limit = ทะเบียนเนมสเปซมีเกิน 1024 รายการ

journal.cli.sol.skills.identity.namespace.registry.size.limit = ทะเบียนเนมสเปซมีขนาดเกิน 16 MiB

journal.cli.sol.skills.identity.path.escapes.its.absolute.root = พาธออกนอกพาธรากสัมบูรณ์

journal.cli.sol.skills.identity.path.must.be.absolute.and.nul.free = พาธต้องเป็นพาธสัมบูรณ์และไม่มี NUL

journal.cli.sol.skills.identity.root = สร้างโทเค็นรากจาก { $path } ไม่ได้: { $detail }

journal.cli.sol.skills.identity.storage.directory.does.not.have.private.mode = ไดเรกทอรีจัดเก็บไม่มีโหมด { $mode }

journal.cli.sol.skills.identity.storage.directory.is.not.owned.by.the.current.user = ใช้การติดตั้งนี้จากโปรไฟล์คอมพิวเตอร์นี้ไม่ได้

journal.cli.sol.skills.identity.storage.file.does.not.have.private.mode = ไฟล์จัดเก็บไม่มีโหมด { $mode }

journal.cli.sol.skills.identity.storage.file.is.not.owned.by.the.current.user = ใช้การติดตั้งนี้จากโปรไฟล์คอมพิวเตอร์นี้ไม่ได้

journal.cli.sol.skills.install.done = ติดตั้ง { $agent } { $skill } แล้ว -> { $path }

journal.cli.sol.skills.journal.absolute = journal ที่เลือกต้องเป็นพาธสัมบูรณ์

journal.cli.sol.skills.journal.resolved = พาธ journal ที่ระบบระบุได้ไม่ใช่พาธสัมบูรณ์

journal.cli.sol.skills.operation.error = ข้อผิดพลาด: { $operation } { $path }: { $detail }

journal.cli.sol.skills.owner.base = ใช้ { $path } เป็นโฮมไดเรกทอรีของคุณไม่ได้: { $detail }

journal.cli.sol.skills.path.absolute = พาธต้องเป็นพาธสัมบูรณ์

journal.cli.sol.skills.path.ancestor.absent = ไม่พบไดเรกทอรีระดับบนที่มีอยู่สำหรับ { $path }

journal.cli.sol.skills.path.canonical = แปลงไดเรกทอรีระดับบน { $path } เป็นพาธมาตรฐานไม่สำเร็จ: { $error }

journal.cli.sol.skills.path.inspect = ตรวจไดเรกทอรีระดับบน { $path } ไม่สำเร็จ: { $error }

journal.cli.sol.skills.path.overlap = พาธ { $path } ทับซ้อนกับ journal ที่ได้รับการป้องกัน

journal.cli.sol.skills.path.resolved.overlap = พาธไดเรกทอรีระดับบนที่ระบบระบุได้ { $path } ทับซ้อนกับ journal ที่ได้รับการป้องกัน

journal.cli.sol.skills.payload.failed = { $solstone }: ใช้รากไฟล์สำหรับ skill แบบเนทีฟไม่ได้: { $detail } ให้ติดตั้ง { $solstone } และ { $core } ใหม่

journal.cli.sol.skills.payload.project = ข้อผิดพลาด: ควรพบ skill ของโปรเจกต์ที่ { $path }

journal.cli.sol.skills.payload.umbrella = ข้อผิดพลาด: ควรพบ skill หลักที่มาพร้อมโปรแกรมที่ { $skill_file } ({ $path })

journal.cli.sol.skills.project.agent = ข้อผิดพลาด: { $agent_flag } { $agent } ใช้ร่วมกับ { $project_flag } ไม่ได้ ให้ใช้ { $all_option } หรือ { $claude_option }

journal.cli.sol.skills.project.agent.v2 = ข้อผิดพลาด: { $agent_flag } { $agent } ใช้ร่วมกับ { $project_flag } ไม่ได้ ให้ใช้ { $all_option }, { $claude_option } หรือ { $agents_option }

journal.cli.sol.skills.project.missing = ควรพบ skill ของโปรเจกต์ที่ { $path }

journal.cli.sol.skills.publish.rollback = เผยแพร่ skill ไม่สำเร็จ: { $error } กู้คืนไม่สำเร็จ: { $restore } พาธข้อมูลสำรอง: { $path }

journal.cli.sol.skills.registry.unknown = ไม่รู้จักทะเบียนการติดตั้ง

journal.cli.sol.skills.remove.directory = ปฏิเสธการลบสิ่งที่ไม่ใช่ไดเรกทอรี

journal.cli.sol.skills.remove.done = นำ { $agent } { $skill } ออกแล้ว -> { $path }

journal.cli.sol.skills.remove.retired = นำ { $agent } { $skill } ออกแล้ว (skill ของผลิตภัณฑ์ที่เลิกใช้) -> { $path }

journal.cli.sol.skills.remove.stale = นำ { $agent } { $skill } ออกแล้ว (ล้าสมัย) -> { $path }

journal.cli.sol.skills.remove.symlink = ปฏิเสธการลบสิ่งที่ไม่ใช่ลิงก์สัญลักษณ์

journal.cli.sol.skills.replace.done = แทนที่ { $agent } { $skill } แล้ว -> { $path }

journal.cli.sol.skills.skip.absent = ข้าม { $agent } { $skill } (ไม่มีสิ่งให้นำออก)

journal.cli.sol.skills.skip.all = ไม่พบไดเรกทอรีการกำหนดค่าของเอเจนต์เขียนโค้ด AI จึงข้ามการลงทะเบียน skill

journal.cli.sol.skills.skip.config = ข้าม { $agent } (ไม่พบไดเรกทอรีการกำหนดค่าที่ { $path })

journal.cli.sol.skills.status.absent = ยังไม่ได้ติดตั้ง { $agent } { $skill }

journal.cli.sol.skills.status.header = เอเจนต์      skill                สถานะ

journal.cli.sol.skills.status.installed = ติดตั้ง { $agent } { $skill } แล้ว

journal.cli.sol.skills.subcommand.invalid = { $skill_command }: ข้อผิดพลาด: ไม่รู้จักคำสั่งย่อย { $command_name }

journal.cli.sol.skills.subcommand.missing = { $skill_command }: ข้อผิดพลาด: ไม่ได้ระบุคำสั่งย่อย

journal.cli.sol.skills.symlink.unsupported = ไม่รองรับการสร้างลิงก์สัญลักษณ์

journal.cli.sol.skills.target.ineligible = ติดตั้งที่เป้าหมายนี้ไม่ได้

journal.cli.sol.skills.target.parent = เป้าหมายไม่มีไดเรกทอรีแม่

journal.cli.sol.skills.target.preserved = พาธเป้าหมายทับซ้อนกับ journal ที่ได้รับการป้องกันหรือถูกเก็บไว้

journal.cli.sol.skills.tree.directory = โครงสร้าง skill ต้องใช้ไดเรกทอรีปกติ

journal.cli.sol.skills.tree.linked = ไม่อนุญาตรายการที่เป็นลิงก์ในโครงสร้าง skill ของผู้ใช้

journal.cli.sol.skills.tree.reference = การอ้างอิง skill ที่มาพร้อมโปรแกรมต้องใช้ไดเรกทอรีที่มี { $skill_file } เป็นไฟล์ปกติ

journal.cli.sol.skills.tree.special = ไม่อนุญาตรายการชนิดพิเศษในโครงสร้าง skill ของผู้ใช้

journal.cli.sol.skills.usage = Usage: { $syntax }

journal.cli.sol.skills.warning.existing = คำเตือน { $agent } { $skill } -> { $path } (เก็บเนื้อหาเดิมที่เป้าหมายไว้)

journal.cli.sol.skills.warning.retired = คำเตือน { $agent } { $skill } -> { $path } (ไม่ตรงกับ skill { $retired_skill } ที่เลิกใช้แล้ว เก็บเนื้อหาเดิมที่ { $path } ไว้)

journal.cli.sol.skills.warning.stale = คำเตือน { $agent } { $skill } -> { $path } (เก็บเนื้อหาเดิมที่เป้าหมายที่ล้าสมัยไว้)

journal.cli.sol.skills.warnings = คำเตือน:

journal.cli.sol.speakers.attribute.segment.accumulated.voiceprints = { $line_break }ลายพิมพ์เสียงที่สะสม:

journal.cli.sol.speakers.attribute.segment.by.method = { $line_break }แยกตามวิธี:

journal.cli.sol.speakers.attribute.segment.embeddings = { $quantity ->
    *[other] { $spacing_2 }{ $entity_id }: เวกเตอร์ฝังตัว { $embeddings } รายการ
    }

journal.cli.sol.speakers.attribute.segment.resolved = ระบุได้:{ $spacing_2 }{ $resolved }

journal.cli.sol.speakers.attribute.segment.sentences = ประโยค: { $count }

journal.cli.sol.speakers.attribute.segment.unmatched = จับคู่ไม่ได้: { $count }

journal.cli.sol.speakers.attribute.segment.wrote = { $line_break }เขียนแล้ว: { $path }

journal.cli.sol.speakers.backfill.completed.count = จำนวนที่เสร็จแล้ว:{ $spacing_11 }{ $count }

journal.cli.sol.speakers.backfill.elapsed.s = เวลาที่ใช้:{ $spacing_19 }{ $elapsed }s

journal.cli.sol.speakers.backfill.error.count = จำนวนข้อผิดพลาด:{ $spacing_15 }{ $count }

journal.cli.sol.speakers.backfill.errors.and.more = { $spacing_2 }... และอีก { $count } รายการ

journal.cli.sol.speakers.backfill.failure.detail = รายละเอียดข้อผิดพลาด:{ $spacing_12 }{ $detail }

journal.cli.sol.speakers.backfill.failure.stage = ขั้นตอนที่ไม่สำเร็จ:{ $spacing_13 }{ $stage }

journal.cli.sol.speakers.backfill.last.seen.entities.seen = เอนทิตีที่พบ:{ $spacing_12 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.pending.by.entity = { $line_break }รายการที่รอ แยกตามเอนทิตี:

journal.cli.sol.speakers.backfill.last.seen.rows.pending = แถวที่รอ:{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.rows.written = แถวที่เขียนแล้ว:{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.speaker.label.files.read = ไฟล์ป้ายชื่อผู้พูดที่อ่านแล้ว: { $count }

journal.cli.sol.speakers.backfill.last.seen.voiceprint.rows.scanned = แถวลายพิมพ์เสียงที่สแกนแล้ว:{ $spacing_2 }{ $count }

journal.cli.sol.speakers.backfill.note.backfill.operation.has.immutable = หมายเหตุ: งานเติมข้อมูลย้อนหลัง { $id } มีแฟล็กที่แก้ไม่ได้{ $line_break }หากต้องการทำต่อด้วยการตั้งค่าที่เข้ากันได้ ให้ลอง:{ $line_break }{ $spacing_2 }{ $command } { $option_operation_id } { $id } { $option_commit }{ $line_break }

journal.cli.sol.speakers.backfill.operation.id = รหัสการทำงาน:{ $spacing_14 }{ $op_id }

journal.cli.sol.speakers.backfill.pending.count = จำนวนที่รอ:{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.protected.skipped = ได้รับการป้องกัน (ข้าม):{ $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.selected.for.backfill = เลือกให้เติมข้อมูลย้อนหลัง:{ $spacing_5 }{ $count }

journal.cli.sol.speakers.backfill.starting.speaker.attribution.backfill = กำลังเริ่มเติมข้อมูลการระบุผู้พูดย้อนหลัง...

journal.cli.sol.speakers.backfill.status = สถานะ:{ $spacing_20 }{ $status }

journal.cli.sol.speakers.backfill.total.planned.count = จำนวนที่วางแผนไว้ทั้งหมด:{ $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.total.segments.scanned = ช่วงที่สแกนทั้งหมด:{ $spacing_4 }{ $count }

journal.cli.sol.speakers.bootstrap.bootstrapping.voiceprints.from.single.speaker = กำลังสร้างลายพิมพ์เสียงตั้งต้นจากช่วงที่มีผู้พูดคนเดียว...

journal.cli.sol.speakers.bootstrap.stats.embeddings.saved = เวกเตอร์ฝังตัวที่บันทึกแล้ว: { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.duplicate = เวกเตอร์ฝังตัวที่ข้าม (ซ้ำ): { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.owner = เวกเตอร์ฝังตัวที่ข้าม (ของเจ้าของ): { $count }

journal.cli.sol.speakers.bootstrap.stats.entities.created = เอนทิตีที่สร้างแล้ว: { $count }

journal.cli.sol.speakers.bootstrap.stats.segments.scanned = ช่วงที่สแกนแล้ว: { $count }

journal.cli.sol.speakers.bootstrap.stats.single.speaker.segments = ช่วงที่มีผู้พูดคนเดียว: { $count }

journal.cli.sol.speakers.bootstrap.stats.top.speakers.by.embedding.count = ผู้พูดที่มีเวกเตอร์ฝังตัวมากที่สุด:

journal.cli.sol.speakers.bootstrap.stats.unique.speakers = ผู้พูดที่ไม่ซ้ำกัน: { $count }

journal.cli.sol.speakers.build.from.tags.guidance = คำแนะนำ: { $guidance }

journal.cli.sol.speakers.build.from.tags.manual.tags = แท็กที่ติดด้วยตนเอง: { $tags }

journal.cli.sol.speakers.build.from.tags.next.step = ขั้นตอนถัดไป: { $step }

journal.cli.sol.speakers.build.from.tags.observed = ตรวจพบ: { $observed }

journal.cli.sol.speakers.build.from.tags.owner.centroid.already.confirmed = ยืนยันจุดศูนย์กลางเสียงเจ้าของแล้ว

journal.cli.sol.speakers.build.from.tags.owner.centroid.confirmed.from.manual = ยืนยันจุดศูนย์กลางเสียงเจ้าของจากแท็กที่ติดด้วยตนเองแล้ว (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.build.from.tags.owner.manual.tags.are.not = แท็กเจ้าของที่ติดด้วยตนเองยังไม่พร้อม

journal.cli.sol.speakers.build.from.tags.reason = เหตุผล: { $reason }

journal.cli.sol.speakers.build.from.tags.threshold = ค่าเกณฑ์: { $threshold }

journal.cli.sol.speakers.confirm.owner.review.error.owner.voice.candidates.must = ข้อผิดพลาด: ต้องยืนยันเสียงที่เสนอว่าเป็นของเจ้าของในเบราว์เซอร์{ $line_break }ตรวจทานและยืนยันที่ { $review_entry }

journal.cli.sol.speakers.correct.line.corrected = แก้ไขแล้ว { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }: { $new_speaker }

journal.cli.sol.speakers.day.segments.showing.of.segments.limit = { $quantity ->
    *[other] แสดง { $shown } จาก { $total } ช่วง (ขีดจำกัด { $limit })
    }

journal.cli.sol.speakers.discover.cluster.samples.across.segments = { $quantity ->
    *[other] { $segments_quantity ->
            *[other] { $spacing_2 }กลุ่ม { $cluster }: ตัวอย่าง { $samples } รายการใน { $segments } ช่วง
        }
    }

journal.cli.sol.speakers.discover.found.unknown.speaker.cluster.s = { $quantity ->
    *[other] พบกลุ่มผู้พูดที่ยังไม่รู้จัก { $clusters } กลุ่ม:{ $line_break }
    }

journal.cli.sol.speakers.discover.no.recurring.unknown.speakers.found = ไม่พบผู้พูดที่ยังไม่รู้จักและพบซ้ำ

journal.cli.sol.speakers.discover.sid = { $spacing_4 }- { $day }/{ $stream }/{ $segment } sid={ $sentence_id }: { $text }

journal.cli.sol.speakers.discovery.error.try.again = ลองอีกครั้ง

journal.cli.sol.speakers.discovery.warnings.warning = คำเตือน: { $reason_code }: { $message }

journal.cli.sol.speakers.discovery.warnings.warning.count = คำเตือน: { $reason_code }: { $message } count={ $count }

journal.cli.sol.speakers.errors.errors = { $line_break }ข้อผิดพลาด ({ $count }):

journal.cli.sol.speakers.follow.backfill.backfill.in.progress.status.completed = กำลังเติมข้อมูลย้อนหลัง: status={ $status_kind }, completed={ $completed }/{ $total }, pending={ $pending }

journal.cli.sol.speakers.follow.backfill.backfill.not.completed.status.to = { $line_break }เติมข้อมูลย้อนหลังไม่เสร็จ (สถานะ: { $status_kind }){ $line_break }วิธีตรวจสถานะ:{ $line_break }{ $spacing_2 }{ $command_1 } { $operation_id }{ $line_break }วิธีทำต่อ:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.follow.repair.start.repair.in.progress.segments.repaired = กำลังซ่อม ซ่อมช่วงแล้ว: { $count }

journal.cli.sol.speakers.follow.repair.start.repair.running = กำลังซ่อม: { $operation_id }

journal.cli.sol.speakers.identify.error.inspect.operations.with.solstone.call = ตรวจการทำงานด้วย: { $command }

journal.cli.sol.speakers.identify.error.inspect.this.operation.with.solstone = ตรวจการทำงานนี้ด้วย: { $command } { $operation_id }

journal.cli.sol.speakers.identify.error.retry.with.the.same.request = ลองอีกครั้งด้วย { $option_request_id } { $request_id } เดิม

journal.cli.sol.speakers.identify.name.required.usage = Usage: { $command } { $syntax }{ $line_break }ลอง "{ $help_command }" เพื่อดูวิธีใช้{ $line_break }{ $box_left } ข้อผิดพลาด { $box_top }{ $line_break }{ $box_edge } ค่าไม่ถูกต้อง: ต้องระบุชื่อหรือ { $entity_option }{ $box_padding }{ $box_edge }{ $line_break }{ $box_bottom }{ $line_break }

journal.cli.sol.speakers.parse.stream.layout.option.error.invalid.value.for.stream = ข้อผิดพลาด: ค่าของ { $option_stream_layout } ไม่ถูกต้อง

journal.cli.sol.speakers.presence.candidate.meeting.unvoiced.screen.meeting.days.voice.no = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.meeting.voiced.screen.meeting.days.voice.yes = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.candidate.mention.unvoiced.setting.speakers.voice.no = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.mention.voiced.setting.speakers.voice.yes = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.cluster.statements.segments.conversations = { $quantity ->
    *[other] { $segments_quantity ->
            *[other] { $conversations_quantity ->
                *[other] กลุ่ม { $cluster }: ข้อความ { $statements } รายการ { $segments } ช่วง และการสนทนา { $conversations } รายการ
            }
        }
    }

journal.cli.sol.speakers.presence.cluster.was.not.found.run = ไม่พบกลุ่ม { $cluster_id }{ $line_break }รัน "{ $command }" เพื่อสร้างรหัสกลุ่มที่ใช้ได้{ $line_break }

journal.cli.sol.speakers.presence.co.presence = { $line_break }การปรากฏตัวร่วมกัน:

journal.cli.sol.speakers.presence.evidence.complete = หลักฐาน: ครบ

journal.cli.sol.speakers.presence.evidence.gap.s = { $quantity ->
    *[other] หลักฐาน: ขาด { $gaps } รายการ
    }

journal.cli.sol.speakers.presence.mentions = { $line_break }การกล่าวถึง:

journal.cli.sol.speakers.presence.no.candidate.entities.found = ไม่พบเอนทิตีที่เป็นไปได้

journal.cli.sol.speakers.propagate.applied.applied.statements.in.segments = { $quantity ->
    *[other] { $segment_count_quantity ->
            *[other] ใช้การแก้ไขแล้ว: ข้อความ { $statement_count } รายการใน { $segment_count } ช่วง
        }
    }

journal.cli.sol.speakers.propagate.errors = { $line_break }ข้อผิดพลาด:

journal.cli.sol.speakers.propagate.nothing.else.would.change = ไม่มีอย่างอื่นที่จะเปลี่ยน

journal.cli.sol.speakers.propagate.reverse.with.solstone.call.commit = ย้อนกลับด้วย: { $command } { $operation } { $old_speaker } { $new_speaker } { $option_commit }

journal.cli.sol.speakers.propagate.would.change.would.change.statements.in.segments = { $quantity ->
    *[other] { $segment_count_quantity ->
            *[other] จะเปลี่ยนข้อความ { $statement_count } รายการใน { $segment_count } ช่วง
        }
    }

journal.cli.sol.speakers.rebuild.owner.guidance = คำแนะนำ: { $step }

journal.cli.sol.speakers.rebuild.owner.next.step = ขั้นตอนถัดไป: { $next_step }

journal.cli.sol.speakers.rebuild.owner.override.applied.true = ใช้ค่าแทนแล้ว: true

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuild.did.not = การสร้างจุดศูนย์กลางเสียงเจ้าของใหม่ไม่ได้เขียนข้อมูล

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuilt.principal.cluster = สร้างจุดศูนย์กลางเสียงเจ้าของใหม่แล้ว (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.rebuild.owner.owner.centroid.unchanged.evidence.already = จุดศูนย์กลางเสียงเจ้าของยังเหมือนเดิม หลักฐานตรงกันอยู่แล้ว

journal.cli.sol.speakers.reject.owner.error.version.is.required = ข้อผิดพลาด: ต้องระบุ { $option_version }

journal.cli.sol.speakers.repair.check.status.advice.to.check.status.solstone.call = { $line_break }วิธีตรวจสถานะ:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.dry.run.complete = เสร็จแล้ว:{ $spacing_2 }{ $complete }

journal.cli.sol.speakers.repair.dry.run.entities.with.voiceprints.to.remove = { $line_break }เอนทิตีที่มีลายพิมพ์เสียงที่จะนำออก: { $entities }

journal.cli.sol.speakers.repair.dry.run.gaps.detected = { $line_break }พบข้อมูลที่ขาด ({ $gaps }):

journal.cli.sol.speakers.repair.dry.run.mode.dry.run = โหมด:{ $spacing_6 }dry-run

journal.cli.sol.speakers.repair.dry.run.rows = { $quantity ->
    *[other] { $spacing_2 }- { $id } ({ $rows } แถว)
    }

journal.cli.sol.speakers.repair.dry.run.segments.to.repair = { $line_break }ช่วงที่จะซ่อม: { $segments }

journal.cli.sol.speakers.repair.in.progress.status.advice = { $line_break }การซ่อมอาจยังทำงานใน journal อย่าเริ่มงานใหม่{ $line_break }วิธีตรวจสถานะ:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.refused.run.again = เมื่อแก้เรื่องนั้นแล้ว ให้ซ่อมอีกครั้ง

journal.cli.sol.speakers.repair.starting.speaker.contamination.repair = กำลังเริ่มซ่อมข้อมูลผู้พูดที่ปะปน...

journal.cli.sol.speakers.repair.status.clean = ไม่มีข้อมูลปะปน:{ $spacing_5 }{ $clean }

journal.cli.sol.speakers.repair.status.last.failure = ข้อผิดพลาดล่าสุด: { $stage } ({ $code })

journal.cli.sol.speakers.repair.status.left.older.transcript = { $quantity ->
   *[other] ปล่อยไว้ตามเดิม: { $count } ช่วงที่คำตอบของคุณว่าใครพูดเป็นของข้อความถอดเสียงก่อนหน้า
    }

journal.cli.sol.speakers.repair.status.left.recording.unusable = { $quantity ->
   *[other] ปล่อยไว้ตามเดิม: { $count } ช่วงที่ไฟล์หรือการเลือกก่อนหน้าว่าชื่อหมายถึงใคร ใช้ไม่ได้
    }

journal.cli.sol.speakers.repair.status.left.rerun = ซ่อมอีกครั้งก็จะไม่เปลี่ยนรายการเหล่านี้ บันทึกระบบของ journal ระบุแต่ละรายการพร้อมเหตุผล

journal.cli.sol.speakers.repair.status.left.samples.unusable = { $quantity ->
   *[other] ปล่อยไว้ตามเดิม: ไฟล์ลายพิมพ์เสียง { $count } ไฟล์ที่การซ่อมแก้ไขไม่ได้
    }

journal.cli.sol.speakers.repair.status.segments.repaired = ช่วงที่ซ่อมแล้ว: { $count }

journal.cli.sol.speakers.repair.status.status = สถานะ:{ $spacing_4 }{ $status }

journal.cli.sol.speakers.repair.stopped.advice.to.resume.solstone.call.speakers = { $line_break }วิธีทำต่อ:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.report.only = แสดงรายงานเท่านั้น ใช้ { $option_commit } เพื่อบันทึกผล{ $line_break }

journal.cli.sol.speakers.resolve.names.ambiguous = { $line_break }จับคู่ยังไม่ชัดเจน ({ $count }):

journal.cli.sol.speakers.resolve.names.auto.merged = { $line_break }รวมอัตโนมัติแล้ว ({ $count }):

journal.cli.sol.speakers.resolve.names.entities.with.voiceprints = เอนทิตีที่มีลายพิมพ์เสียง: { $count }

journal.cli.sol.speakers.resolve.names.high.similarity.pairs = คู่ที่คล้ายกันมาก: { $count }

journal.cli.sol.speakers.resolve.names.kept.separate = { $line_break }ข้ามไปเพราะคุณเลือกเก็บแยกไว้ ({ $count }):

journal.cli.sol.speakers.resolve.names.merging.name.variants.can.t = การรวมชื่อที่เขียนต่างกันย้อนกลับไม่ได้ ตรวจทานรายงานโดยไม่ใช้ { $option_commit } จากนั้นเมื่อเจ้าของอนุมัติแล้ว ให้รันอีกครั้งด้วย { $option_commit } { $option_yes }

journal.cli.sol.speakers.resolve.names.pairs.compared = คู่ที่เปรียบเทียบแล้ว: { $count }

journal.cli.sol.speakers.resolve.names.resolving.speaker.name.variants = กำลังจับคู่ชื่อผู้พูดที่เขียนต่างกัน...

journal.cli.sol.speakers.seed.from.imports.seeding.voiceprints.from.import.segments = กำลังสร้างลายพิมพ์เสียงตั้งต้นจากช่วงนำเข้า...

journal.cli.sol.speakers.seed.from.imports.segments.with.speakers = ช่วงที่มีผู้พูด: { $count }

journal.cli.sol.speakers.seed.from.imports.speakers.by.embedding.count = ผู้พูดแยกตามจำนวนเวกเตอร์ฝังตัว:

journal.cli.sol.speakers.seed.from.imports.unmatched.speakers = { $line_break }ผู้พูดที่จับคู่ไม่ได้ ({ $count }):

journal.cli.sol.speakers.sentences.sentences.for = ประโยคใน { $day }/{ $stream }/{ $segment }/{ $source }:

journal.cli.sol.speakers.tag.owner.owner.sentence.already.tagged = ติดแท็กประโยคเสียงเจ้าของแล้ว: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.tagged.owner.sentence = ติดแท็กว่าเป็นประโยคเสียงเจ้าของแล้ว: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.voice.saved.updating = บันทึกเสียงของคุณแล้ว journal ของคุณกำลังระบุผู้พูดใหม่ในบทสนทนาเก่าทุกเดือน

journal.cli.sol.speakers.tag.owner.voice.saved.waiting = บันทึกเสียงของคุณแล้ว บทสนทนาเก่าจะอัปเดตภายในหนึ่งวัน

journal.cli.sol.speakers.tag.owner.voice.unsaved = ยังไม่ได้บันทึกเสียงของคุณ เรียกใช้ { $command } เพื่อดูสาเหตุ

journal.cli.sol.speakers.wipe.couldn.t.erase.now.it = ลบถาวรตอนนี้ไม่ได้ รายการยังรออยู่ในถังขยะ

journal.cli.sol.speakers.wipe.erase.needs.commit = { $option_erase } ต้องใช้ร่วมกับ { $option_commit }

journal.cli.sol.speakers.wipe.erased.erased = ลบถาวรแล้ว

journal.cli.sol.speakers.wipe.files.b = { $quantity ->
    *[other] { $label }: { $files } ไฟล์ ({ $bytes } B)
    }

journal.cli.sol.speakers.wipe.in.the.trash = อยู่ในถังขยะ

journal.cli.sol.speakers.wipe.in.the.trash.erases = อยู่ในถังขยะ จะลบถาวรวันที่ { $day }

journal.cli.sol.speakers.wipe.total.files.b = { $quantity ->
    *[other] รวม{ $spacing_14 }: { $files } ไฟล์ ({ $bytes } B)
    }

journal.cli.sol.unsupported = ไม่รองรับคำสั่ง { $solstone_name } แบบเนทีฟนี้

journal.cli.sol.update.argument.automatic.conflict = ใช้ { $automatic_flag } และ { $unattended_flag } ร่วมกันได้เฉพาะเมื่อระบุ { $json_flag }

journal.cli.sol.update.argument.automatic.missing = { $automatic_flag } ต้องระบุ { $automatic_values }

journal.cli.sol.update.argument.automatic.value = { $automatic_flag } รับค่า { $automatic_values } เท่านั้น ไม่รองรับ "{ $value }"

journal.cli.sol.update.argument.lane.missing = { $lane_flag } ต้องระบุค่า

journal.cli.sol.update.argument.lane.utf8 = { $lane_flag } ต้องเป็น { $encoding } ที่ถูกต้อง

journal.cli.sol.update.argument.lane.value = ช่องทางเผยแพร่ "{ $lane }" ไม่ถูกต้อง เลือกได้จาก { $lane_values }

journal.cli.sol.update.argument.mode.conflict.v2 = เลือกใช้อย่างใดอย่างหนึ่งจาก { $check_flag }, { $hold_flag } หรือ { $unhold_flag }

journal.cli.sol.update.argument.unknown = ไม่รู้จักแฟล็ก: { $flag }

journal.cli.sol.update.argument.utf8 = อาร์กิวเมนต์ต้องเป็น { $encoding } ที่ถูกต้อง

journal.cli.sol.update.argument.version.conflict = ใช้ { $version_flag } ร่วมกับ { $check_flag }, { $hold_flag } หรือ { $unhold_flag } ไม่ได้

journal.cli.sol.update.argument.version.format = รูปแบบรุ่น "{ $version }" ไม่ถูกต้อง ต้องเป็น { $version_format } หรือ { $revision_format }

journal.cli.sol.update.argument.version.missing = { $version_flag } ต้องระบุค่า

journal.cli.sol.update.argument.version.numeric = รูปแบบรุ่น "{ $version }" ไม่ถูกต้อง ส่วนประกอบต้องเป็นตัวเลข

journal.cli.sol.update.argument.version.revision = หมายเลขแก้ไขของแพลตฟอร์มใน "{ $version }" ไม่ถูกต้อง ต้องเป็นตัวเลข

journal.cli.sol.update.argument.version.utf8 = { $version_flag } ต้องเป็น { $encoding } ที่ถูกต้อง

journal.cli.sol.update.argument.yes.conflict = ใช้ { $yes_flag } ร่วมกับ { $check_flag }, { $hold_flag } หรือ { $unhold_flag } ไม่ได้

journal.cli.sol.update.automatic.choice = บันทึกตัวเลือกของคุณไม่ได้

journal.cli.sol.update.automatic.home = ไม่พบไดเรกทอรีข้อมูลของคุณ

journal.cli.sol.update.automatic.ineligible = การติดตั้งนี้อัปเดตตัวเองไม่ได้ การอัปเดตอัตโนมัติใช้ได้เมื่อติดตั้งจาก { $install_url }

journal.cli.sol.update.automatic.ineligible.generic = การติดตั้งนี้อัปเดตตัวเองไม่ได้

journal.cli.sol.update.automatic.linux = { $automatic_command } ใช้ได้บน linux

journal.cli.sol.update.automatic.mixed = หากติดตั้ง { $brand } เพียงบางส่วนเป็นแพ็กเกจระบบ จะอัปเดตอัตโนมัติไม่ได้ หากต้องการอัปเดต ให้รัน { $update_command }

journal.cli.sol.update.automatic.off = ปิดการอัปเดตอัตโนมัติอยู่ หากต้องการอัปเดต ให้รัน { $update_command }

journal.cli.sol.update.automatic.on = เปิดการอัปเดตอัตโนมัติอยู่ journal ของคุณจะไม่เริ่มใหม่เอง รุ่นใหม่จะเริ่มทำงานเมื่อ journal เริ่มใหม่ครั้งถัดไป

journal.cli.sol.update.automatic.package.add = ติดตั้งจากแพ็กเกจ หากต้องการรับอัปเดตผ่านตัวอัปเดตของระบบ ให้เพิ่มคลังแพ็กเกจ { $brand }: { $package_url }

journal.cli.sol.update.automatic.prefix = ชื่อไดเรกทอรีที่ติดตั้งใช้ในไฟล์บริการไม่ได้

journal.cli.sol.update.automatic.run = { $result ->
    [up-to-date] การอัปเดตอัตโนมัติ: เป็นรุ่นล่าสุดแล้ว
    [installed] การอัปเดตอัตโนมัติ: ติดตั้งรุ่นใหม่แล้ว
    [off] การอัปเดตอัตโนมัติ: ปิดการอัปเดตอัตโนมัติอยู่
    [paused] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง
    [held] การอัปเดตอัตโนมัติ: พักการอัปเดตไว้
    [hold-unknown] การอัปเดตอัตโนมัติ: อ่านสถานะการพักการอัปเดตไม่ได้
    [offline] การอัปเดตอัตโนมัติ: เชื่อมต่อกับบริการอัปเดตไม่ได้
    [metered] การอัปเดตอัตโนมัติ: รอการเชื่อมต่อที่ไม่คิดค่าบริการตามปริมาณข้อมูล
    [waiting-for-signed-installer] การอัปเดตอัตโนมัติ: รอรุ่นถัดไป
    [busy] การอัปเดตอัตโนมัติ: มีการอัปเดตอื่นกำลังทำงาน
    [not-eligible] การอัปเดตอัตโนมัติ: การติดตั้งนี้อัปเดตตัวเองไม่ได้
    *[failed] การอัปเดตอัตโนมัติ: อัปเดตไม่สำเร็จ ({ $code })
    }

journal.cli.sol.update.automatic.session = ตั้งค่าการตรวจอัปเดตรายวันไม่ได้ เซสชันผู้ใช้ systemd ของคุณอาจไม่ได้ทำงานอยู่

journal.cli.sol.update.automatic.status = { $choice ->
    [on] การอัปเดตอัตโนมัติ: เปิด
    [off] การอัปเดตอัตโนมัติ: ปิด
    [unasked] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด
    *[paused] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง
    }

journal.cli.sol.update.automatic.status.checked = { $choice ->
    [on] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date }
    [off] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date }
    [unasked] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date }
    *[paused] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date }
    }

journal.cli.sol.update.automatic.status.off.result = { $result ->
    [up-to-date] การอัปเดตอัตโนมัติ: ปิด · เป็นรุ่นล่าสุดแล้ว
    [installed] การอัปเดตอัตโนมัติ: ปิด · ติดตั้งรุ่นใหม่แล้ว
    [off] การอัปเดตอัตโนมัติ: ปิด · ปิดการอัปเดตอัตโนมัติอยู่
    [paused] การอัปเดตอัตโนมัติ: ปิด · หยุดหลังลองแล้วไม่สำเร็จสองครั้ง
    [held] การอัปเดตอัตโนมัติ: ปิด · พักการอัปเดตไว้
    [hold-unknown] การอัปเดตอัตโนมัติ: ปิด · อ่านสถานะการพักการอัปเดตไม่ได้
    [offline] การอัปเดตอัตโนมัติ: ปิด · เชื่อมต่อกับบริการอัปเดตไม่ได้
    [metered] การอัปเดตอัตโนมัติ: ปิด · รอการเชื่อมต่อที่ไม่คิดค่าบริการตามปริมาณข้อมูล
    [waiting-for-signed-installer] การอัปเดตอัตโนมัติ: ปิด · รอรุ่นถัดไป
    [busy] การอัปเดตอัตโนมัติ: ปิด · มีการอัปเดตอื่นกำลังทำงาน
    [not-eligible] การอัปเดตอัตโนมัติ: ปิด · การติดตั้งนี้อัปเดตตัวเองไม่ได้
    *[failed] การอัปเดตอัตโนมัติ: ปิด · อัปเดตไม่สำเร็จ ({ $code })
    }

journal.cli.sol.update.automatic.status.off.result.checked = { $result ->
    [up-to-date] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · เป็นรุ่นล่าสุดแล้ว
    [installed] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · ติดตั้งรุ่นใหม่แล้ว
    [off] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · ปิดการอัปเดตอัตโนมัติอยู่
    [paused] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · หยุดหลังลองแล้วไม่สำเร็จสองครั้ง
    [held] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · พักการอัปเดตไว้
    [hold-unknown] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · อ่านสถานะการพักการอัปเดตไม่ได้
    [offline] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · เชื่อมต่อกับบริการอัปเดตไม่ได้
    [metered] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · รอการเชื่อมต่อที่ไม่คิดค่าบริการตามปริมาณข้อมูล
    [waiting-for-signed-installer] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · รอรุ่นถัดไป
    [busy] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · มีการอัปเดตอื่นกำลังทำงาน
    [not-eligible] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · การติดตั้งนี้อัปเดตตัวเองไม่ได้
    *[failed] การอัปเดตอัตโนมัติ: ปิด · ตรวจล่าสุด { $date } · อัปเดตไม่สำเร็จ ({ $code })
    }

journal.cli.sol.update.automatic.status.on.result = { $result ->
    [up-to-date] การอัปเดตอัตโนมัติ: เปิด · เป็นรุ่นล่าสุดแล้ว
    [installed] การอัปเดตอัตโนมัติ: เปิด · ติดตั้งรุ่นใหม่แล้ว
    [off] การอัปเดตอัตโนมัติ: เปิด · ปิดการอัปเดตอัตโนมัติอยู่
    [paused] การอัปเดตอัตโนมัติ: เปิด · หยุดหลังลองแล้วไม่สำเร็จสองครั้ง
    [held] การอัปเดตอัตโนมัติ: เปิด · พักการอัปเดตไว้
    [hold-unknown] การอัปเดตอัตโนมัติ: เปิด · อ่านสถานะการพักการอัปเดตไม่ได้
    [offline] การอัปเดตอัตโนมัติ: เปิด · เชื่อมต่อกับบริการอัปเดตไม่ได้
    [metered] การอัปเดตอัตโนมัติ: เปิด · รอการเชื่อมต่อที่ไม่คิดค่าบริการตามปริมาณข้อมูล
    [waiting-for-signed-installer] การอัปเดตอัตโนมัติ: เปิด · รอรุ่นถัดไป
    [busy] การอัปเดตอัตโนมัติ: เปิด · มีการอัปเดตอื่นกำลังทำงาน
    [not-eligible] การอัปเดตอัตโนมัติ: เปิด · การติดตั้งนี้อัปเดตตัวเองไม่ได้
    *[failed] การอัปเดตอัตโนมัติ: เปิด · อัปเดตไม่สำเร็จ ({ $code })
    }

journal.cli.sol.update.automatic.status.on.result.checked = { $result ->
    [up-to-date] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · เป็นรุ่นล่าสุดแล้ว
    [installed] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · ติดตั้งรุ่นใหม่แล้ว
    [off] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · ปิดการอัปเดตอัตโนมัติอยู่
    [paused] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · หยุดหลังลองแล้วไม่สำเร็จสองครั้ง
    [held] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · พักการอัปเดตไว้
    [hold-unknown] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · อ่านสถานะการพักการอัปเดตไม่ได้
    [offline] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · เชื่อมต่อกับบริการอัปเดตไม่ได้
    [metered] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · รอการเชื่อมต่อที่ไม่คิดค่าบริการตามปริมาณข้อมูล
    [waiting-for-signed-installer] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · รอรุ่นถัดไป
    [busy] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · มีการอัปเดตอื่นกำลังทำงาน
    [not-eligible] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · การติดตั้งนี้อัปเดตตัวเองไม่ได้
    *[failed] การอัปเดตอัตโนมัติ: เปิด · ตรวจล่าสุด { $date } · อัปเดตไม่สำเร็จ ({ $code })
    }

journal.cli.sol.update.automatic.status.paused.result = { $result ->
    [up-to-date] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · เป็นรุ่นล่าสุดแล้ว
    [installed] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ติดตั้งรุ่นใหม่แล้ว
    [off] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ปิดการอัปเดตอัตโนมัติอยู่
    [paused] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · หยุดหลังลองแล้วไม่สำเร็จสองครั้ง
    [held] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · พักการอัปเดตไว้
    [hold-unknown] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · อ่านสถานะการพักการอัปเดตไม่ได้
    [offline] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · เชื่อมต่อกับบริการอัปเดตไม่ได้
    [metered] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · รอการเชื่อมต่อที่ไม่คิดค่าบริการตามปริมาณข้อมูล
    [waiting-for-signed-installer] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · รอรุ่นถัดไป
    [busy] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · มีการอัปเดตอื่นกำลังทำงาน
    [not-eligible] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · การติดตั้งนี้อัปเดตตัวเองไม่ได้
    *[failed] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · อัปเดตไม่สำเร็จ ({ $code })
    }

journal.cli.sol.update.automatic.status.paused.result.checked = { $result ->
    [up-to-date] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · เป็นรุ่นล่าสุดแล้ว
    [installed] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · ติดตั้งรุ่นใหม่แล้ว
    [off] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · ปิดการอัปเดตอัตโนมัติอยู่
    [paused] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · หยุดหลังลองแล้วไม่สำเร็จสองครั้ง
    [held] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · พักการอัปเดตไว้
    [hold-unknown] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · อ่านสถานะการพักการอัปเดตไม่ได้
    [offline] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · เชื่อมต่อกับบริการอัปเดตไม่ได้
    [metered] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · รอการเชื่อมต่อที่ไม่คิดค่าบริการตามปริมาณข้อมูล
    [waiting-for-signed-installer] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · รอรุ่นถัดไป
    [busy] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · มีการอัปเดตอื่นกำลังทำงาน
    [not-eligible] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · การติดตั้งนี้อัปเดตตัวเองไม่ได้
    *[failed] การอัปเดตอัตโนมัติ: หยุดหลังลองแล้วไม่สำเร็จสองครั้ง · ตรวจล่าสุด { $date } · อัปเดตไม่สำเร็จ ({ $code })
    }

journal.cli.sol.update.automatic.status.unasked.result = { $result ->
    [up-to-date] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · เป็นรุ่นล่าสุดแล้ว
    [installed] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ติดตั้งรุ่นใหม่แล้ว
    [off] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ปิดการอัปเดตอัตโนมัติอยู่
    [paused] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · หยุดหลังลองแล้วไม่สำเร็จสองครั้ง
    [held] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · พักการอัปเดตไว้
    [hold-unknown] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · อ่านสถานะการพักการอัปเดตไม่ได้
    [offline] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · เชื่อมต่อกับบริการอัปเดตไม่ได้
    [metered] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · รอการเชื่อมต่อที่ไม่คิดค่าบริการตามปริมาณข้อมูล
    [waiting-for-signed-installer] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · รอรุ่นถัดไป
    [busy] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · มีการอัปเดตอื่นกำลังทำงาน
    [not-eligible] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · การติดตั้งนี้อัปเดตตัวเองไม่ได้
    *[failed] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · อัปเดตไม่สำเร็จ ({ $code })
    }

journal.cli.sol.update.automatic.status.unasked.result.checked = { $result ->
    [up-to-date] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · เป็นรุ่นล่าสุดแล้ว
    [installed] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · ติดตั้งรุ่นใหม่แล้ว
    [off] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · ปิดการอัปเดตอัตโนมัติอยู่
    [paused] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · หยุดหลังลองแล้วไม่สำเร็จสองครั้ง
    [held] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · พักการอัปเดตไว้
    [hold-unknown] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · อ่านสถานะการพักการอัปเดตไม่ได้
    [offline] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · เชื่อมต่อกับบริการอัปเดตไม่ได้
    [metered] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · รอการเชื่อมต่อที่ไม่คิดค่าบริการตามปริมาณข้อมูล
    [waiting-for-signed-installer] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · รอรุ่นถัดไป
    [busy] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · มีการอัปเดตอื่นกำลังทำงาน
    [not-eligible] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · การติดตั้งนี้อัปเดตตัวเองไม่ได้
    *[failed] การอัปเดตอัตโนมัติ: ยังไม่ได้เปิด · ตรวจล่าสุด { $date } · อัปเดตไม่สำเร็จ ({ $code })
    }

journal.cli.sol.update.catalogue.download = ดึงแคตตาล็อกรุ่นที่เผยแพร่ไม่ได้

journal.cli.sol.update.catalogue.key = อ่านคีย์ของรุ่นที่เผยแพร่ในบิลด์นี้ไม่ได้

journal.cli.sol.update.catalogue.lane = ไม่รู้จักช่องทางเผยแพร่: { $lane }

journal.cli.sol.update.catalogue.latest = ตัวระบุรุ่นล่าสุดที่เผยแพร่ผิดรูปแบบ

journal.cli.sol.update.catalogue.pin = แคตตาล็อกรุ่นที่เผยแพร่ระบุคีย์การเผยแพร่คนละคีย์

journal.cli.sol.update.catalogue.release = แคตตาล็อกรุ่นที่เผยแพร่ไม่ตรงกับรุ่นที่ขอ

journal.cli.sol.update.catalogue.schema.bad.catalogue.revision = แคตตาล็อกรุ่นที่เผยแพร่ไม่ถูกต้อง: ฉบับแก้ไขของแคตตาล็อกไม่ถูกต้อง

journal.cli.sol.update.catalogue.schema.bad.desktop.version = แคตตาล็อกรุ่นที่เผยแพร่ไม่ถูกต้อง: รุ่นเดสก์ท็อปไม่ถูกต้อง

journal.cli.sol.update.catalogue.schema.bad.installer = แคตตาล็อกรุ่นที่เผยแพร่ไม่ถูกต้อง: ตัวติดตั้งไม่ถูกต้อง

journal.cli.sol.update.catalogue.schema.bad.version = แคตตาล็อกรุ่นที่เผยแพร่ไม่ถูกต้อง: รุ่นไม่ถูกต้อง

journal.cli.sol.update.catalogue.schema.installer.in.an.unsupported.schema = แคตตาล็อกรุ่นที่เผยแพร่ไม่ถูกต้อง: ตัวติดตั้งอยู่ในสคีมาที่ไม่รองรับ

journal.cli.sol.update.catalogue.schema.key.id = แคตตาล็อกรุ่นที่เผยแพร่ไม่ถูกต้อง: รหัสคีย์

journal.cli.sol.update.catalogue.schema.no.journal.version = แคตตาล็อกรุ่นที่เผยแพร่ไม่ถูกต้อง: ไม่มีรุ่นของ journal

journal.cli.sol.update.catalogue.schema.no.version = แคตตาล็อกรุ่นที่เผยแพร่ไม่ถูกต้อง: ไม่มีรุ่น

journal.cli.sol.update.catalogue.schema.not.json = แคตตาล็อกรุ่นที่เผยแพร่ไม่ถูกต้อง: ไม่ใช่ json

journal.cli.sol.update.catalogue.schema.unsupported.protocol = แคตตาล็อกรุ่นที่เผยแพร่ไม่ถูกต้อง: ไม่รองรับโปรโตคอล

journal.cli.sol.update.catalogue.schema.unsupported.schema = แคตตาล็อกรุ่นที่เผยแพร่ไม่ถูกต้อง: ไม่รองรับสคีมา

journal.cli.sol.update.catalogue.signature = แคตตาล็อกรุ่นที่เผยแพร่ไม่ผ่านการตรวจลายเซ็น

journal.cli.sol.update.catalogue.version = รุ่นสำหรับแพลตฟอร์มที่ขอไม่ถูกต้อง

journal.cli.sol.update.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }อัปเดต { $brand } journal และแอปที่ติดตั้งไว้{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $check_option }{ $gap_6 }ตรวจสอบว่ามีอัปเดตหรือไม่โดยไม่เปลี่ยนแปลงสิ่งใด{ $line_break }{ $indent_2 }{ $json_option }{ $gap_7 }แสดงผลเป็น json{ $line_break }{ $indent_2 }{ $lane_option }{ $gap_7 }ช่องทางเผยแพร่ที่จะตรวจสอบ ({ $lane_values }){ $line_break }{ $indent_2 }{ $version_option }{ $gap_4 }รุ่นเป้าหมายเฉพาะที่ต้องการติดตั้ง{ $line_break }{ $indent_2 }{ $hold_option }{ $gap_7 }พักอัปเดตไว้เพื่อไม่ให้อัปเดตถัดไปติดตั้ง{ $line_break }{ $indent_2 }{ $unhold_option }{ $gap_5 }ยกเลิกการพักอัปเดต{ $line_break }{ $indent_2 }{ $yes_option }{ $gap_8 }ยืนยันพร้อมต์อัปเดตแบบอัตโนมัติ{ $line_break }{ $indent_2 }{ $automatic_option }{ $gap_2 }{ $automatic_values }: ตั้งให้ journal อัปเดตตัวเองวันละครั้งหรือไม่{ $line_break }{ $indent_2 }{ $help_option }{ $gap_7 }แสดงข้อความวิธีใช้นี้

journal.cli.sol.update.receipt.claimed.twice = หลักฐานจากทั้งผังการติดตั้งและแพ็กเกจต่างระบุว่าเป็นผู้ติดตั้งคอมโพเนนต์ { $component }

journal.cli.sol.update.receipt.duplicate.roles = มีบันทึกทั้งคอมโพเนนต์ journal และ cli

journal.cli.sol.update.receipt.incomplete = หลักฐานการติดตั้งไม่ครบหรือไม่รองรับ ใช้ตัวติดตั้งเดิมเพื่อกู้คืน

journal.cli.sol.update.receipt.key.duplicate = คีย์ { $key } ซ้ำ

journal.cli.sol.update.receipt.key.outside = คีย์อยู่นอกส่วน

journal.cli.sol.update.receipt.line.invalid = บรรทัดผิดรูปแบบ: { $line }

journal.cli.sol.update.receipt.line.pair = ไม่อยู่ในรูป key=value

journal.cli.sol.update.receipt.native.file = { $receipt_file } แบบเนทีฟไม่ใช่ไฟล์ปกติ

journal.cli.sol.update.receipt.native.malformed = { $receipt_file } แบบเนทีฟผิดรูปแบบ: { $detail }

journal.cli.sol.update.receipt.native.route = ช่องทางในหลักฐานการติดตั้งแบบเนทีฟต้องเป็น tree

journal.cli.sol.update.receipt.native.schema = { $schema_field } ในหลักฐานการติดตั้งแบบเนทีฟต้องเป็น 1

journal.cli.sol.update.receipt.native.version = รุ่นที่ติดตั้งไม่ตรงกับ { $journal_field } ในหลักฐานการติดตั้ง

journal.cli.sol.update.receipt.package.file = { $config_file } ของแพ็กเกจไม่ใช่ไฟล์ปกติ

journal.cli.sol.update.receipt.package.malformed = { $config_file } ของแพ็กเกจผิดรูปแบบ: { $detail }

journal.cli.sol.update.receipt.section.duplicate = ส่วน [{ $section }] ซ้ำ

journal.cli.sol.update.receipt.section.key.duplicate = คีย์ { $key } ซ้ำในส่วน [{ $section }]

journal.cli.sol.update.receipt.section.unclosed = หัวส่วนไม่ได้ปิด

journal.cli.sol.update.receipt.section.unknown = ไม่รู้จักส่วน { $section } ใน { $config_file }

journal.cli.sol.update.receipt.unrecorded = journal นี้ติดตั้งจากแพ็กเกจโดยไม่ผ่านตัวติดตั้ง { $brand } ดังนั้น { $update_command } ยังอัปเดตไม่ได้ ให้รัน { $install_command } หนึ่งครั้ง คำสั่งจะตรวจไฟล์ที่ติดตั้งเทียบกับรุ่นที่เผยแพร่ซึ่งลงลายเซ็นแล้ว จากนั้นอัปเดตได้ด้วย { $update_command }

journal.cli.sol.update.receipt.user.file = { $config_file } ของบัญชีนี้ไม่ใช่ไฟล์ปกติ

journal.cli.sol.update.receipt.user.malformed = { $config_file } ของบัญชีนี้ผิดรูปแบบ: { $detail }

journal.cli.sol.update.report.available = มีอัปเดต

journal.cli.sol.update.report.available.package.add = มีอัปเดต ติดตั้งจากแพ็กเกจ หากต้องการรับอัปเดตผ่านตัวอัปเดตของระบบ ให้เพิ่มคลังแพ็กเกจ { $brand }: { $package_url }

journal.cli.sol.update.report.available.package.configured = มีอัปเดต ติดตั้งจากแพ็กเกจ อัปเดตจะมาทางตัวอัปเดตของระบบ

journal.cli.sol.update.report.catalogue.invalid = เมทาดาทาของรุ่นที่เผยแพร่ที่เลือกไม่ถูกต้อง

journal.cli.sol.update.report.checkout = ชุดนี้เป็นชุดซอร์สที่เช็กเอาต์จาก Git ให้ติดตั้ง journal รุ่นที่เผยแพร่เพื่ออัปเดต

journal.cli.sol.update.report.current = journal ของคุณเป็นรุ่นล่าสุดแล้ว

journal.cli.sol.update.report.current.package.add = journal ของคุณเป็นรุ่นล่าสุดแล้ว ติดตั้งจากแพ็กเกจ หากต้องการรับอัปเดตผ่านตัวอัปเดตของระบบ ให้เพิ่มคลังแพ็กเกจ { $brand }: { $package_url }

journal.cli.sol.update.report.current.package.configured = journal ของคุณเป็นรุ่นล่าสุดแล้ว ติดตั้งจากแพ็กเกจ อัปเดตจะมาทางตัวอัปเดตของระบบ

journal.cli.sol.update.report.held = พักการอัปเดตไว้ รัน { $unhold_command } เพื่อยกเลิกการพัก

journal.cli.sol.update.report.hold.changed = อ่านสถานะการพักการอัปเดตไม่ได้ ไม่มีการเปลี่ยนแปลง

journal.cli.sol.update.report.hold.off = ยกเลิกการพักการอัปเดตแล้ว

journal.cli.sol.update.report.hold.on = พักการอัปเดตไว้

journal.cli.sol.update.report.hold.save = บันทึกการพักการอัปเดตไม่ได้ ตรวจสิทธิ์ของไดเรกทอรีข้อมูลของคุณ

journal.cli.sol.update.report.hold.unreadable = อ่านสถานะการพักการอัปเดตไม่ได้

journal.cli.sol.update.report.install.directory = ระบุไดเรกทอรีการติดตั้งไม่ได้

journal.cli.sol.update.report.installer.arguments = อาร์กิวเมนต์ของตัวติดตั้งไม่ถูกต้อง

journal.cli.sol.update.report.installer.failed = ติดตั้งไม่สำเร็จ ใช้ตัวติดตั้งเดิมเพื่อกู้คืน

journal.cli.sol.update.report.installer.fetch = ดึงตัวติดตั้งไม่ได้

journal.cli.sol.update.report.installer.run = รันตัวติดตั้งไม่ได้

journal.cli.sol.update.report.installer.tookover = อัปเดต journal ของคุณแล้ว ตอนนี้อัปเดตด้วยตัวติดตั้ง { $brand } ได้จากตำแหน่งเดิม

journal.cli.sol.update.report.installer.updated = อัปเดต journal ของคุณแล้ว

journal.cli.sol.update.report.linux = { $update_command } ใช้ได้บน linux

journal.cli.sol.update.report.mode = โหมดนี้ไม่ใช่โหมดอัปเดต

journal.cli.sol.update.report.owner.unknown = ระบุไม่ได้ว่าติดตั้ง { $brand } ชุดนี้ด้วยวิธีใด ให้ใช้ตัวติดตั้งเดิมเพื่ออัปเดต

journal.cli.sol.update.report.unknown = ไม่ทราบสถานะอัปเดต

journal.cli.sol.update.summary.failure = { $code }: { $message }

journal.cli.sol.update.summary.hold.held = การพักอัปเดต: พักไว้

journal.cli.sol.update.summary.hold.unheld = การพักอัปเดต: ไม่ได้พัก

journal.cli.sol.update.summary.hold.unknown = การพักอัปเดต: ไม่ทราบ

journal.cli.sol.update.summary.journal = journal: { $value }

journal.cli.sol.update.summary.lane = ช่องทางเผยแพร่: { $value }

journal.cli.sol.update.summary.platform = แพลตฟอร์ม: { $value }

journal.cli.sol.update.summary.route = วิธีติดตั้ง: { $value }

journal.cli.sol.update.summary.target = รุ่นที่มีให้ใช้: { $available } (journal { $journal })

journal.cli.sol.usage = Usage: { $syntax }

journal.cli.sol.link.join.code.insecure = ลิงก์นี้ใช้ที่อยู่รีเลย์ที่ไม่มี HTTPS รับลิงก์จับคู่ใหม่จาก journal ของคุณ

journal.cli.sol.link.join.scope = { $join } และ { $confirm } ใช้การเชื่อมต่อแบบเก่าเท่านั้น ใช้ลิงก์จับคู่สำหรับแอปเวอร์ชันเก่าจาก journal ของคุณ
journal.cli.journal.init.help.v2 = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }ตั้งค่า journal ใหม่จากเทอร์มินัลโดยไม่ต้องเปิดเบราว์เซอร์{ $line_break }{ $line_break }คำสั่งย่อย:{ $line_break }  { $sub_status }    แสดงความคืบหน้าการตั้งค่าปัจจุบัน ชื่อ และเครื่องหมาย{ $line_break }  { $sub_name }      บันทึกชื่อที่ journal ใช้เรียกคุณ{ $line_break }  { $sub_mark }      แสดงหรือสร้างเครื่องหมายที่เสนอใหม่{ $line_break }  { $sub_lock }      ล็อกเครื่องหมายที่เสนออย่างถาวร{ $line_break }  { $sub_thinking }  บันทึกตัวเลือกการคิด ({ $choices }){ $line_break }  { $sub_finalize }  เสร็จสิ้นการตั้งค่า (ไม่บังคับ { $flag_name } { $flag_tz }){ $line_break }{ $line_break }ตัวเลือกการคิด:{ $line_break }  { $tok_local }         รันโมเดลบนคอมพิวเตอร์เครื่องนี้{ $line_break }  { $tok_byo }           ใช้โมเดลของคุณเอง{ $line_break }  { $tok_conf }  ใช้ confidential processing{ $line_break }  { $tok_later }         เลือกภายหลัง{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }  { $flag_name }          กำหนดชื่อที่ journal ใช้เรียกคุณ{ $line_break }  { $flag_accept }      ล็อกเครื่องหมายที่เสนอในปัจจุบันหรือที่สร้างใหม่{ $line_break }  { $flag_prop }  ล็อกรหัสข้อเสนอที่ระบุ{ $line_break }  { $flag_think }     เลือกการคิด ({ $choices }){ $line_break }  { $flag_tz }     กำหนดชื่อเขตเวลาแบบ IANA{ $line_break }  { $flag_json }             แสดงผลเป็นข้อมูลที่เครื่องอ่านได้
journal.cli.journal.init.name.error.invalid = ป้อนชื่อของคุณเป็นข้อความธรรมดา
journal.cli.journal.init.name.error.path = ป้อนชื่อ ไม่ใช่พาธไฟล์
journal.cli.journal.init.name.error.placeholder = ป้อนชื่อที่คุณใช้เรียกตัว ไม่ใช่ป้ายกำกับทั่วไป journal ของคุณใช้ชื่อนี้เพื่อแยกคุณออกจากคนอื่น
journal.cli.journal.init.name.error.required = ป้อนชื่อที่คุณต้องการให้ journal ใช้
journal.cli.journal.init.name.saved = บันทึกชื่อแล้ว: { $name }
journal.cli.journal.init.noninteractive.name = ยังไม่ได้ยืนยันชื่อ ส่งค่า { $flag } หรือรัน { $cmd } ก่อน
journal.cli.journal.init.prompt.name.default = ชื่อของคุณ [{ $default }] (กด Enter เพื่อใช้ค่านี้):
journal.cli.journal.init.prompt.name.required = ชื่อของคุณ (ชื่อตัว หรือชื่อที่คุณใช้เรียก):
journal.cli.journal.init.status.name.confirmed = ชื่อ: { $name }
journal.cli.journal.init.status.name.suggested = ชื่อ: ยังไม่ได้ยืนยัน (แนะนำ: { $name })
journal.cli.journal.init.status.name.unset = ชื่อ: ยังไม่ได้ตั้งค่า
journal.cli.journal.init.usage.missing.name = ระบุชื่อต่อท้าย { $cmd } (เช่น: { $example })
journal.cli.sol.help.command.link.open = เปิด journal ที่ให้บริการอยู่ในเบราว์เซอร์ของคุณ
journal.cli.sol.link.open.error = { $solstone_link_open }: ข้อผิดพลาด: { $error }{ $line_break }
journal.cli.sol.link.open.failed = รับลิงก์เบราว์เซอร์จาก { $solstone_link_serve } ไม่ได้ ลองอีกครั้ง{ $line_break }
journal.cli.sol.link.open.help = usage: { $solstone_link_open_usage }{ $line_break }{ $line_break }เปิด journal ที่ให้บริการอยู่ในเบราว์เซอร์ของคุณ{ $line_break }{ $line_break }อาร์กิวเมนต์ตามตำแหน่ง:{ $line_break }{ $path_arg }{ $space_13 }หน้าที่จะเปิด (ค่าเริ่มต้น: { $slash }){ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $h_help }{ $space_5 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $label_label }{ $space_2 }ป้ายชื่อชุดลิงก์ (ค่าเริ่มต้นคือลิงก์เดียวที่จับคู่แล้ว){ $line_break }
journal.cli.sol.link.open.manual = เปิดลิงก์นี้ในเบราว์เซอร์ของคุณภายใน 30 วินาที ลิงก์นี้ใช้ได้ครั้งเดียว:{ $line_break }{ $url }{ $line_break }
journal.cli.sol.link.open.manual.open = เปิดลิงก์นี้ในเบราว์เซอร์ของคุณ:{ $line_break }{ $url }{ $line_break }
journal.cli.sol.link.open.old.serve = ลิงก์นี้ให้บริการโดยเวอร์ชันเก่ากว่า เริ่ม { $solstone_link_serve } ใหม่ แล้วลองอีกครั้ง{ $line_break }
journal.cli.sol.link.open.opened = เปิด journal ของคุณในเบราว์เซอร์แล้ว{ $line_break }
journal.cli.sol.link.open.path.invalid = { $path } ต้องขึ้นต้นด้วย { $slash }
journal.cli.sol.link.open.stopped = ยังไม่ได้เปิดให้บริการลิงก์นี้ เริ่มด้วย { $solstone_link_serve } แล้วลองอีกครั้ง{ $line_break }
journal.cli.sol.link.open.unverified = ยืนยันไม่ได้ว่าบัญชีของคุณกำลังให้บริการลิงก์นี้ จึงไม่ได้ร้องขอลิงก์เบราว์เซอร์{ $line_break }
journal.cli.sol.link.open.usage.error = usage: { $solstone_link_open_usage }{ $line_break }{ $solstone_link_open }: ข้อผิดพลาด: { $error }{ $line_break }
journal.cli.sol.link.serve.endpoint.failed = สร้างเอนด์พอยต์ส่วนตัวสำหรับลิงก์นี้ไม่ได้ จึงไม่ได้เริ่ม { $solstone_link_serve } ลองอีกครั้งในอีกสักครู่
journal.cli.sol.link.serve.endpoint.in.use = มี { $solstone_link_serve } อีกตัวทำงานอยู่สำหรับลิงก์นี้แล้ว หยุดตัวนั้น แล้วลองอีกครั้ง
journal.cli.sol.link.serve.help.access = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $open_usage }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $h_help }{ $space_12 }แสดงวิธีใช้นี้แล้วออก{ $line_break }{ $label_label }{ $space_9 }ป้ายชื่อชุดลิงก์{ $line_break }{ $port_port }{ $space_11 }พอร์ต loopback สำหรับให้บริการ (ค่าเริ่มต้น: 5015){ $line_break }{ $relay_url_relay_url }{ $line_break }{ $space_24 }ใช้ค่าแทน { $url } ของรีเลย์{ $line_break }{ $direct }{ $space_14 }โดยตรงเท่านั้น: เชื่อมต่อกับ journal ผ่านการเชื่อมต่อ{ $line_break }{ $space_24 }โดยตรง ไม่ผ่านรีเลย์ ใช้เมื่อเชื่อมต่อกับ journal{ $line_break }{ $space_24 }ได้โดยตรง (เครือข่ายเดียวกัน/vpn) เพื่อเลี่ยงการพึ่งพา{ $line_break }{ $space_24 }รีเลย์{ $line_break }{ $relay_only }{ $space_10 }รีเลย์เท่านั้น: เชื่อมต่อกับ journal ผ่านรีเลย์{ $line_break }{ $space_24 }ไม่ใช้การเชื่อมต่อโดยตรง ใช้เมื่อต้องไม่พยายามเชื่อมต่อ{ $line_break }{ $space_24 }โดยตรง แม้จะเชื่อมต่อกับ journal ภายในเครื่องได้{ $line_break }{ $space_24 }ก็ตาม{ $line_break }{ $open }{ $space_16 }เปิดการเข้าถึง: บัญชีใดก็ได้บนคอมพิวเตอร์เครื่องนี้{ $line_break }{ $space_24 }ใช้พอร์ตได้ หากไม่ระบุ { $solstone_link_serve }{ $line_break }{ $space_24 }จะตอบสนองเฉพาะบัญชีของคุณ: คำสั่ง { $solstone }{ $line_break }{ $space_24 }ผ่านเอนด์พอยต์ส่วนตัว และเบราว์เซอร์ของคุณ{ $line_break }{ $space_24 }ผ่าน { $solstone_link_open }{ $line_break }
journal.cli.sol.link.serve.private = พอร์ตนี้ตอบสนองเฉพาะบัญชีของคุณ หากต้องการเปิด journal ในเบราว์เซอร์ ให้รัน { $solstone_link_open }
journal.cli.sol.link.status.access.open = การเข้าถึง: บัญชีใดก็ได้บนคอมพิวเตอร์เครื่องนี้ เอนด์พอยต์ส่วนตัวที่ { $endpoint }{ $line_break }
journal.cli.sol.link.status.access.private = การเข้าถึง: เฉพาะบัญชีของคุณ ที่ { $endpoint }{ $line_break }
journal.cli.sol.link.status.unverified = สถานะ: ยังไม่ยืนยัน: มีบางอย่างอยู่ที่เอนด์พอยต์ส่วนตัว แต่ยืนยันไม่ได้ว่าเป็นของคุณ{ $line_break }

journal.cli.journal.recovery.retry.storage.needed = การกู้คืนนี้คัดลอกจากพื้นที่จัดเก็บของคุณเอง และ journal ของคุณไม่มีข้อมูลยืนยันตัวตนของพื้นที่จัดเก็บ เปิด journal ในเบราว์เซอร์แล้วป้อนข้อมูลที่นั่น หรือใส่รายละเอียดพื้นที่จัดเก็บที่คุณใช้ตอนเริ่มต้นลงในไฟล์ JSON โดยมี `repository`, `backend` และ `credentials` แล้วรันคำสั่งนี้อีกครั้งพร้อม `--byo-credentials-file` และพาธของไฟล์

journal.cli.journal.archive.stopped.try.again = ลองอีกครั้ง หากหยุดอีกครั้ง ให้ขอความช่วยเหลือ

journal.cli.sol.call.thinking.key.set = ตั้งค่าคีย์แล้ว

journal.cli.journal.help.overview.v3 = { $invocation } - journal บนเครื่องนี้{ $line_break }{ $line_break }usage: { $syntax }{ $line_break }{ $line_break }คำสั่งที่ใช้บ่อย:{ $line_break }{ $common }{ $line_break }{ $line_break }คำสั่งภายในเครื่องและการบำรุงรักษา:{ $line_break }{ $local }{ $line_break }{ $line_break }คำสั่งบริการและไปป์ไลน์:{ $line_break }{ $processes }{ $line_break }{ $line_break }ตัวเลือก:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }แสดงวิธีใช้นี้{ $line_break }{ $indent_2 }{ $version_option }{ $gap_1 }แสดงเวอร์ชัน{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_1 }เปิดโหมดแสดงรายละเอียด

journal.cli.journal.facet.retire.trashed = "{ $name }" อยู่ในถังขยะ กู้คืนในการตั้งค่า หรือลบถาวรก่อนจึงจะเลิกใช้ชื่อนี้ได้

journal.cli.sol.import.host.guidance.v2 = ไม่รองรับ "{ $auto } { $guidance }" ให้ใช้ "{ $timestamp }" แทน

journal.cli.sol.journal.retention.older = journal ที่ทำงานอยู่เป็นเวอร์ชันเก่ากว่าคำสั่งนี้ จึงไม่มีการเปลี่ยนแปลง รีสตาร์ต journal บนคอมพิวเตอร์ที่ journal ทำงานอยู่ แล้วลองอีกครั้ง หากยังพบข้อความนี้อีก แสดงว่าเวอร์ชันบนคอมพิวเตอร์เครื่องนั้นเก่ากว่าด้วย ให้อัปเดต { $brand } ที่นั่นแล้วรีสตาร์ต journal อีกครั้ง

journal.cli.sol.skills.setup.warning.fix = ย้าย { $paths } ออกไปก่อนหากต้องการใช้ของ { $brand } ที่นั่น แล้วรัน { $command }

journal.cli.sol.skills.setup.warning.message = เก็บเนื้อหาเดิมที่มีอยู่ที่ { $paths } ไว้

journal.cli.sol.skills.status.conflict = { $agent } { $skill } ขัดแย้ง

journal.cli.sol.skills.status.outdated = { $agent } { $skill } ล้าสมัย

journal.cli.sol.skills.warning.conflict = คำเตือน { $agent } { $skill } -> { $path } (เก็บลิงก์เดิมไว้ ย้าย { $path } ออกไปก่อนหากต้องการใช้ของ { $brand } แทน แล้วรัน { $command })

journal.cli.sol.skills.warning.uninstall.conflict = คำเตือน { $agent } { $skill } -> { $path } (ชี้ไปยังตำแหน่งอื่น เก็บไว้)

journal.cli.journal.archive.import.hidden.choices = สถานที่หรือชื่อที่คุณซ่อนไว้ในไฟล์เก็บถาวร ซ่อนไว้ที่นี่ด้วย

journal.cli.journal.archive.import.hidden.partial = สถานที่หรือชื่อบางส่วนจากไฟล์เก็บถาวรซ่อนไว้ที่นี่แล้ว

journal.cli.journal.archive.space.floor = สำเนานี้อาจทำให้ journal ของคุณเหลือพื้นที่ว่างน้อยเกินไป แต่การส่งออกจะยังทำงานต่อ

journal.cli.journal.archive.space.short = สำเนานี้อาจมีขนาดใหญ่เกินดิสก์ที่คุณเลือก แต่การส่งออกจะยังทำงานต่อ

journal.cli.sol.health.backlog.checking = กำลังตรวจสอบว่าช่วงใดยังต้องประมวลผล…

journal.cli.sol.health.backlog.refresh = การตรวจสอบช่วงครั้งล่าสุดเริ่มเมื่อ { $age } กำลังตรวจสอบอีกครั้ง…

journal.cli.sol.health.index.checking = กำลังตรวจสอบการค้นหา…

journal.cli.sol.health.index.refresh = การตรวจสอบการค้นหาครั้งล่าสุดเริ่มเมื่อ { $age } กำลังตรวจสอบอีกครั้ง…

journal.cli.sol.speakers.voice.changed = เสียงนี้เปลี่ยนแปลงแล้ว ให้รัน `solstone call speakers presence { $cluster_id }` อีกครั้ง

journal.cli.sol.speakers.voice.code = รหัสเสียง

journal.cli.sol.speakers.voice.empty = ไม่มีตัวอย่างสำหรับเสียงนี้

journal.cli.sol.speakers.voice.required = รัน `solstone call speakers presence { $cluster_id }` แล้วลองตั้งชื่อหรือละทิ้งเสียงนั้นอีกครั้งด้วย `--lines-digest CODE`

journal.cli.sol.settings.region.help = ใช้ { $flag } พร้อมรหัสประเทศ ISO 2 ตัวอักษร เช่น { $example } หรือ { $kosovo } ใช้ { $reset } เพื่อกลับไปใช้การตั้งค่าของคอมพิวเตอร์ที่ journal ทำงานอยู่

journal.cli.sol.settings.region.unconfirmed = ยืนยันประเทศไม่ได้ ตรวจสอบด้วย { $command } หากประเทศไม่เปลี่ยน ให้อัปเดต journal แล้วลองเปลี่ยนเฉพาะประเทศอีกครั้ง
