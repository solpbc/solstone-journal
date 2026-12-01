push.proof.count = { $count ->
   *[other] พร้อมแล้ว { $count } รายการ
}

push.proof.new = มีข้อความทดสอบใหม่พร้อมแล้ว

push.proof.state = { $state ->
    [ready] พร้อมทดสอบแล้ว
   *[waiting] กำลังรอการทดสอบ
}

push.test.body = การแจ้งเตือนทดสอบจาก journal ของคุณ

push.test.title = solstone
