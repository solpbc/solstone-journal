journal.setup.heading = nhật ký của bạn

journal.setup.refusal.action.is.required = cần có action

journal.setup.refusal.attempt.id.is.required = cần có { $attempt_id_value }

journal.setup.refusal.bad.request = yêu cầu không hợp lệ

journal.setup.refusal.choice.is.required = cần có lựa chọn

journal.setup.refusal.choose.local.thinking.before.starting.its.download = chọn suy nghĩ trên máy trước khi bắt đầu tải xuống

journal.setup.refusal.choose.thinking.before.finishing.setup = chọn cách suy nghĩ trước khi hoàn tất thiết lập

journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model = xóa điểm cuối riêng trước để chạy mô hình đi kèm trên máy.

journal.setup.refusal.conflict = xung đột

journal.setup.refusal.forbidden = bị từ chối truy cập

journal.setup.refusal.identity.proposal.conflict = xung đột đề xuất danh tính

journal.setup.refusal.internal.server.error = lỗi máy chủ nội bộ

journal.setup.refusal.invalid.timezone = múi giờ không hợp lệ

journal.setup.refusal.journal.id.already.locked = id nhật ký đã được khóa

journal.setup.refusal.journal.id.must.be.locked.before.setup.can.finish = phải khóa id nhật ký trước khi hoàn tất thiết lập

journal.setup.refusal.lane.must.be.one.of.byo.confidential.local = luồng phải là một trong các giá trị: { $byo_value }, confidential, local

journal.setup.refusal.local.thinking.is.not.available.on.your.journal.s.computer = suy nghĩ trên máy không có sẵn trên máy tính chạy nhật ký

journal.setup.refusal.malformed.json.request = yêu cầu json sai định dạng

journal.setup.refusal.malformed.lock.request = yêu cầu khóa sai định dạng

journal.setup.refusal.not.found = không tìm thấy

journal.setup.refusal.owner.identity.failed = không lưu được hồ sơ chủ của nhật ký

journal.setup.refusal.proposal.id.is.required = cần có { $proposal_id_value }

journal.setup.refusal.retention.days.must.be.a.positive.integer = retention_days phải là số nguyên dương

journal.setup.refusal.retry.continues.the.same.backup.restore = thử lại sẽ tiếp tục đúng lần khôi phục bản sao lưu đó.

journal.setup.refusal.service.unavailable = dịch vụ không có sẵn

journal.setup.refusal.settings.lock.unavailable = khóa cài đặt không có sẵn

journal.setup.refusal.settings.read.failed = không đọc được cài đặt

journal.setup.refusal.settings.write.failed = không lưu được cài đặt

journal.setup.refusal.setup.routes.require.a.localhost.connection = các tuyến thiết lập cần kết nối localhost

journal.setup.refusal.setup.target.use.was.refused = việc dùng đích thiết lập bị từ chối

journal.setup.refusal.speech.recognition.needs.repair = nhận dạng lời nói cần được sửa

journal.setup.refusal.the.restore.didn.t.complete = lần khôi phục không hoàn tất

journal.setup.refusal.thinking.choice.is.required.before.setup.can.finish = cần chọn cách suy nghĩ trước khi hoàn tất thiết lập

journal.setup.refusal.thinking.download.could.not.start = không bắt đầu tải xuống mô hình suy nghĩ được

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.finish.setup = nhật ký này vẫn đang được khôi phục nên chưa sẵn sàng hoàn tất thiết lập.

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.use = nhật ký này vẫn đang được khôi phục nên chưa sẵn sàng để dùng.

journal.setup.refusal.this.journal.isn.t.ready.to.use = nhật ký này chưa sẵn sàng để dùng.

journal.setup.refusal.unknown.action = action không rõ

journal.setup.refusal.unknown.thinking.choice = lựa chọn suy nghĩ không rõ

journal.setup.refusal.whole.journal.restore.is.pending = đang chờ khôi phục toàn bộ nhật ký

journal.setup.refusal.your.journal.s.identity.couldn.t.be.set.up = không thiết lập được danh tính cho nhật ký của bạn.

journal.setup.refusal.your.journal.settings.could.not.be.read = không đọc được cài đặt nhật ký của bạn

journal.setup.refusal.your.thinking.choice.changed.review.it.before.trying.again = lựa chọn suy nghĩ đã thay đổi; xem lại trước khi thử lại

journal.setup.refusal.your.thinking.settings.changed.open.thinking.to.choose.what.to.use = cài đặt suy nghĩ đã thay đổi; mở trang suy nghĩ để chọn cách dùng

journal.setup.request.failed = không hoàn tất được bước đó. thử lại.

journal.setup.request.unanswered = không phản hồi

journal.window.body.accessible.name.body.views = các màn hình cơ thể

journal.window.body.accessible.name.close = đóng

journal.window.body.accessible.name.days.your.journal.holds.body.data = những ngày có dữ liệu cơ thể trong nhật ký của bạn

journal.window.body.accessible.name.empty.day = ngày trống

journal.window.body.button.label.delete = xóa

journal.window.body.count.day =
    { $quantity ->
        *[other] { $count } ngày
    }

journal.window.body.count.entry =
    { $quantity ->
        *[other] { $count } mục
    }

journal.window.body.count.interval =
    { $quantity ->
        *[other] { $count } khoảng
    }

journal.window.body.count.reading =
    { $quantity ->
        *[other] { $count } số đo
    }

journal.window.body.date.clock.afternoon = { $hour }:{ $minute } chiều

journal.window.body.date.clock.morning = { $hour }:{ $minute } sáng

journal.window.body.date.clock.range = { $first_clock }–{ $last_clock }

journal.window.body.date.full = {$day}{ $slot1 }{$month},{ $slot2 }{$year}

journal.window.body.date.month.year = {$month}{ $slot1 }năm {$year}

journal.window.body.date.time.before = {$date},{ $slot1 }{$time}

journal.window.body.date.with.clock = {$day}{ $slot1 }{$month},{ $slot2 }{$year},{ $slot3 }{$time}

journal.window.body.day.invalid = không dùng được ngày đó.

journal.window.body.day.invalid.detail = ngày không hợp lệ

journal.window.body.day.nearby.with.data = các ngày lân cận có dữ liệu: { $nearby_days }

journal.window.body.document.dated = cho ngày này: { $name } { $value }

journal.window.body.document.dated.list =
    { $quantity ->
        *[other] tài liệu hàng ngày của { $source } cho ngày này: { $leading } và { $last }
    }

journal.window.body.document.dated.one =
    { $quantity ->
        *[other] tài liệu hàng ngày của { $source } cho ngày này: { $last }
    }

journal.window.body.document.experience.continuing.generic = trải nghiệm đang tiếp diễn: { $name }, { $start } đến { $end }

journal.window.body.document.experience.continuing.generic.recorder = trải nghiệm đang tiếp diễn: { $name }, { $start } đến { $end } ({ $recorder })

journal.window.body.document.experience.continuing.named = { $kind } đang tiếp diễn: { $name }, { $start } đến { $end }

journal.window.body.document.experience.continuing.named.recorder = { $kind } đang tiếp diễn: { $name }, { $start } đến { $end } ({ $recorder })

journal.window.body.document.experience.generic = trải nghiệm: { $name }, { $start } đến { $end }

journal.window.body.document.experience.generic.recorder = trải nghiệm: { $name }, { $start } đến { $end } ({ $recorder })

journal.window.body.document.experience.generic.recorder.words = trải nghiệm: { $name }, { $start } đến { $end } ({ $recorder }): { $words }

journal.window.body.document.experience.generic.words = trải nghiệm: { $name }, { $start } đến { $end }: { $words }

journal.window.body.document.experience.named = { $kind }: { $name }, { $start } đến { $end }

journal.window.body.document.experience.named.recorder = { $kind }: { $name }, { $start } đến { $end } ({ $recorder })

journal.window.body.document.experience.named.recorder.words = { $kind }: { $name }, { $start } đến { $end } ({ $recorder }): { $words }

journal.window.body.document.experience.named.words = { $kind }: { $name }, { $start } đến { $end }: { $words }

journal.window.body.document.heading = cơ thể vào { $weekday }, { $day } { $month }, { $year }

journal.window.body.document.heading.raw = cơ thể vào { $day }

journal.window.body.document.tally.count.plain.at =
    { $quantity ->
        *[other] { $name }: { $count } khoảng, { $start }
    }

journal.window.body.document.tally.count.plain.count =
    { $quantity ->
        *[other] { $name }: { $count } khoảng
    }

journal.window.body.document.tally.count.plain.range =
    { $quantity ->
        *[other] { $name }: { $count } khoảng, { $start } đến { $end }
    }

journal.window.body.document.tally.count.recorder.at =
    { $quantity ->
        *[other] { $name }: { $count } khoảng, { $start } ({ $recorder })
    }

journal.window.body.document.tally.count.recorder.count =
    { $quantity ->
        *[other] { $name }: { $count } khoảng ({ $recorder })
    }

journal.window.body.document.tally.count.recorder.range =
    { $quantity ->
        *[other] { $name }: { $count } khoảng, { $start } đến { $end } ({ $recorder })
    }

journal.window.body.document.tally.count.value.plain.at =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } khoảng, { $start }
    }

journal.window.body.document.tally.count.value.plain.count =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } khoảng
    }

journal.window.body.document.tally.count.value.plain.range =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } khoảng, { $start } đến { $end }
    }

journal.window.body.document.tally.count.value.recorder.at =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } khoảng, { $start } ({ $recorder })
    }

journal.window.body.document.tally.count.value.recorder.count =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } khoảng ({ $recorder })
    }

journal.window.body.document.tally.count.value.recorder.range =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } khoảng, { $start } đến { $end } ({ $recorder })
    }

journal.window.body.document.tally.logged.owner.at =
    { $quantity ->
        *[other] { $name }: { $count } mục, { $start } (do chủ của nhật ký nhập)
    }

journal.window.body.document.tally.logged.owner.count =
    { $quantity ->
        *[other] { $name }: { $count } mục (do chủ của nhật ký nhập)
    }

journal.window.body.document.tally.logged.owner.range =
    { $quantity ->
        *[other] { $name }: { $count } mục, { $start } đến { $end } (do chủ của nhật ký nhập)
    }

journal.window.body.document.tally.logged.owner.recorder.at =
    { $quantity ->
        *[other] { $name }: { $count } mục, { $start } (do chủ của nhật ký nhập trong { $recorder })
    }

journal.window.body.document.tally.logged.owner.recorder.count =
    { $quantity ->
        *[other] { $name }: { $count } mục (do chủ của nhật ký nhập trong { $recorder })
    }

journal.window.body.document.tally.logged.owner.recorder.range =
    { $quantity ->
        *[other] { $name }: { $count } mục, { $start } đến { $end } (do chủ của nhật ký nhập trong { $recorder })
    }

journal.window.body.document.tally.logged.plain.at =
    { $quantity ->
        *[other] { $name }: { $count } mục, { $start }
    }

journal.window.body.document.tally.logged.plain.count =
    { $quantity ->
        *[other] { $name }: { $count } mục
    }

journal.window.body.document.tally.logged.plain.range =
    { $quantity ->
        *[other] { $name }: { $count } mục, { $start } đến { $end }
    }

journal.window.body.document.tally.logged.recorder.at =
    { $quantity ->
        *[other] { $name }: { $count } mục, { $start } (do { $recorder } ghi nhận)
    }

journal.window.body.document.tally.logged.recorder.count =
    { $quantity ->
        *[other] { $name }: { $count } mục (do { $recorder } ghi nhận)
    }

journal.window.body.document.tally.logged.recorder.range =
    { $quantity ->
        *[other] { $name }: { $count } mục, { $start } đến { $end } (do { $recorder } ghi nhận)
    }

journal.window.body.document.tally.reading.plain.at =
    { $quantity ->
        *[other] { $name }: { $count } số đo, { $start }
    }

journal.window.body.document.tally.reading.plain.count =
    { $quantity ->
        *[other] { $name }: { $count } số đo
    }

journal.window.body.document.tally.reading.plain.range =
    { $quantity ->
        *[other] { $name }: { $count } số đo, { $start } đến { $end }
    }

journal.window.body.document.tally.reading.recorder.at =
    { $quantity ->
        *[other] { $name }: { $count } số đo, { $start } ({ $recorder })
    }

journal.window.body.document.tally.reading.recorder.count =
    { $quantity ->
        *[other] { $name }: { $count } số đo ({ $recorder })
    }

journal.window.body.document.tally.reading.recorder.range =
    { $quantity ->
        *[other] { $name }: { $count } số đo, { $start } đến { $end } ({ $recorder })
    }

journal.window.body.document.tally.reading.value.plain.at =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } số đo, { $start }
    }

journal.window.body.document.tally.reading.value.plain.count =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } số đo
    }

journal.window.body.document.tally.reading.value.plain.range =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } số đo, { $start } đến { $end }
    }

journal.window.body.document.tally.reading.value.recorder.at =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } số đo, { $start } ({ $recorder })
    }

journal.window.body.document.tally.reading.value.recorder.count =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } số đo ({ $recorder })
    }

journal.window.body.document.tally.reading.value.recorder.range =
    { $quantity ->
        *[other] { $name }: { $value }, { $count } số đo, { $start } đến { $end } ({ $recorder })
    }

journal.window.body.document.tally.stage.plain.at =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $count } khoảng, { $start }
    }

journal.window.body.document.tally.stage.plain.count =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $count } khoảng
    }

journal.window.body.document.tally.stage.plain.range =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $count } khoảng, { $start } đến { $end }
    }

journal.window.body.document.tally.stage.recorder.at =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $count } khoảng, { $start } ({ $recorder })
    }

journal.window.body.document.tally.stage.recorder.count =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $count } khoảng ({ $recorder })
    }

journal.window.body.document.tally.stage.recorder.range =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $count } khoảng, { $start } đến { $end } ({ $recorder })
    }

journal.window.body.document.tally.stage.value.plain.at =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $value }, { $count } khoảng, { $start }
    }

journal.window.body.document.tally.stage.value.plain.count =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $value }, { $count } khoảng
    }

journal.window.body.document.tally.stage.value.plain.range =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $value }, { $count } khoảng, { $start } đến { $end }
    }

journal.window.body.document.tally.stage.value.recorder.at =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $value }, { $count } khoảng, { $start } ({ $recorder })
    }

journal.window.body.document.tally.stage.value.recorder.count =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $value }, { $count } khoảng ({ $recorder })
    }

journal.window.body.document.tally.stage.value.recorder.range =
    { $quantity ->
        *[other] giai đoạn ngủ { $name }: { $value }, { $count } khoảng, { $start } đến { $end } ({ $recorder })
    }

journal.window.body.document.words.owner = theo lời chủ của nhật ký: { $words }

journal.window.body.document.words.source = theo lời của nguồn: { $words }

journal.window.body.empty.choice.apple = nhập bản xuất Apple Health

journal.window.body.empty.choice.garmin = kết nối Garmin

journal.window.body.empty.choice.oura = kết nối Oura

journal.window.body.empty.choice.strava = nhập tệp tải xuống từ Strava

journal.window.body.empty.computer = Apple Health, Oura và Garmin cần nhật ký chạy trên máy tính.

journal.window.body.empty.lead = chưa có gì ở đây. đưa buổi tập và dữ liệu cơ thể khác vào nhật ký:

journal.window.body.empty.workouts.import.resources = nếu nhật ký chạy trên máy tính, bạn cũng có thể đưa bản xuất Apple Health vào từ màn hình nhập hoặc dữ liệu Oura từ dòng lệnh trên máy tính đó. { $docs_link_start }đọc về cách nhập dữ liệu cơ thể{ $docs_link_end }.

journal.window.body.error.day.detail = ngày không hợp lệ

journal.window.body.error.day.invalid = không dùng được ngày đó.

journal.window.body.error.hidden.body = nội dung yêu cầu phải là một đối tượng JSON

journal.window.body.error.hidden.days.empty = days phải nêu ít nhất một ngày

journal.window.body.error.hidden.days.list = days phải là một danh sách ngày

journal.window.body.error.hidden.hidden = hidden phải là true hoặc false

journal.window.body.error.hidden.unreadable = nhật ký của bạn không đọc được những ngày bạn đã ẩn.

journal.window.body.error.hidden.unreadable.detail = không đọc được những ngày cơ thể đã ẩn

journal.window.body.error.hidden.unsaved = không lưu được thay đổi đó.

journal.window.body.error.invalid.request = không dùng được một trong các giá trị đó.

journal.window.body.error.limit.integer = limit phải là số nguyên

journal.window.body.error.limit.minimum = limit phải từ 1 trở lên

journal.window.body.error.month.invalid = tháng không hợp lệ

journal.window.body.error.unreadable = màn hình cơ thể không đọc được nhật ký của bạn.

journal.window.body.error.window.bounds = khoảng thời gian cần dấu thời gian ISO hợp lệ cho from và to.

journal.window.body.error.window.order = thời điểm kết thúc của khoảng thời gian phải sau thời điểm bắt đầu.

journal.window.body.error.window.span =
    { $quantity ->
        *[other] khoảng thời gian không được dài quá { $maximum_days } ngày.
    }

journal.window.body.experience.continuing.generic = trải nghiệm đang tiếp diễn

journal.window.body.experience.continuing.named = { $experience_kind } đang tiếp diễn

journal.window.body.experience.fallback = trải nghiệm

journal.window.body.grid.empty = {$date}{ $slot1 }· chưa có gì

journal.window.body.grid.held = {$date}{ $slot1 }· giữ trong một bản nhập trước

journal.window.body.grid.held.month = {$date}{ $slot1 }· thuộc tháng do một bản nhập trước giữ

journal.window.body.grid.hidden = {$date}{ $slot1 }· bạn đã ẩn ngày này

journal.window.body.grid.source.all = { $date } · { $slot1 }, { $slot2 } và { $slot3 }

journal.window.body.grid.source.apple = { $date } · { $slot1 }

journal.window.body.grid.source.apple.oura = { $date } · { $slot1 } và { $slot2 }

journal.window.body.grid.source.apple.strava = { $date } · { $slot1 } và { $slot2 }

journal.window.body.grid.source.list = { $date } · { $sources }

journal.window.body.grid.source.oura = { $date } · { $slot1 }

journal.window.body.grid.source.oura.strava = { $date } · { $slot1 } và { $slot2 }

journal.window.body.grid.source.strava = { $date } · { $slot1 }

journal.window.body.hide.copy.check = kiểm tra

journal.window.body.hide.copy.grid.foot.striped.days.are.ones.you.hid = các ngày có sọc là ngày bạn đã ẩn.

journal.window.body.hide.copy.hide.failed.couldn.t.hide.this.day.nothing = không ẩn được ngày này. không có gì thay đổi.

journal.window.body.hide.copy.hide.hide.this.day = ẩn ngày này

journal.window.body.hide.copy.mark.head.you.hid.this.day.s.body = bạn đã ẩn dữ liệu cơ thể của ngày này

journal.window.body.hide.copy.mark.line1.it.s.still.in.your.journal = dữ liệu vẫn nằm trong nhật ký của bạn và sẽ tiếp tục ẩn khi bạn nhập hoặc đồng bộ lại.

journal.window.body.hide.copy.mark.line2.search.and.the.activities.page.leave = tìm kiếm và màn hình hoạt động sẽ bỏ qua ngày này, và các tác nhân đã kết nối không thể truy cập. đêm ngủ bắt đầu vào ngày này cũng được ẩn theo, kể cả phần sau nửa đêm.

journal.window.body.hide.copy.mark.unhide.unhide.this.day = hiện lại ngày này

journal.window.body.hide.copy.no.answer.hide.day = dữ liệu cơ thể của { $day } có thể đã được ẩn rồi.

journal.window.body.hide.copy.no.answer.unhide.day = dữ liệu cơ thể của { $day } có thể đã được hiện lại rồi.

journal.window.body.hide.copy.no.answer.your.journal.didn.t.answer = nhật ký của bạn không phản hồi

journal.window.body.hide.copy.receipt.message.it.stays.hidden.when.you.import = dữ liệu sẽ tiếp tục ẩn khi bạn nhập hoặc đồng bộ lại.

journal.window.body.hide.copy.receipt.no.search.search.and.connected.agents.may.still = tìm kiếm và các tác nhân đã kết nối vẫn có thể tìm thấy.

journal.window.body.hide.copy.try.again.try.again = thử lại

journal.window.body.hide.copy.unhide.failed.couldn.t.unhide.this.day.nothing = không hiện lại được ngày này. không có gì thay đổi.

journal.window.body.hide.copy.unhide.unhide = hiện lại

journal.window.body.hide.copy.unreadable.your.journal.can.t.read.which = nhật ký của bạn không đọc được những ngày bạn đã ẩn, nên mọi ngày đều hiển thị ở đây và bạn không thể ẩn hay hiện lại ngày nào. cho đến khi đọc được, tìm kiếm và các tác nhân đã kết nối sẽ bỏ qua toàn bộ dữ liệu cơ thể của bạn.

journal.window.body.hide.data.from.day = ẩn dữ liệu cơ thể của { $day }

journal.window.body.hide.data.not.hidden = dữ liệu cơ thể của { $day } không bị ẩn.

journal.window.body.hide.data.receipt = đã ẩn dữ liệu cơ thể của { $day }.

journal.window.body.hide.previous.day.carryover = phần còn lại của đêm ngủ hoặc buổi tập từ { $hidden_day_link }, một ngày bạn đã ẩn, cũng được ẩn ở đây.

journal.window.body.import.again.apple.health = nhập lại từ bản xuất Apple Health mới để đưa dữ liệu vào.

journal.window.body.import.again.dexcom = hiện không có trình nhập cho Dexcom Clarity nên dữ liệu vẫn giữ nguyên.

journal.window.body.import.again.oura = nhập lại từ tài khoản Oura của bạn để đưa dữ liệu vào.

journal.window.body.import.old.day = một bản nhập{ $slot1 }{$source}{ $slot2 }trước đó giữ dữ liệu cơ thể của ngày này, được lưu giữ nhưng không đọc ở đây.{ $slot3 }{$action}

journal.window.body.import.old.listing = {$source}{ $slot1 }từ{ $slot2 }{$span}, được lưu giữ nhưng không đọc ở đây.{ $slot3 }{$action}

journal.window.body.import.old.month = một bản nhập{ $slot1 }{$source}{ $slot2 }trước đó giữ dữ liệu cơ thể cho{ $slot3 }{$month}, được lưu giữ nhưng không đọc ở đây nên không hiện trên trang này.{ $slot4 }{$action}

journal.window.body.import.progress.running.days =
    { $total_quantity ->
        *[other] { $done_quantity ->
            *[other] đang chạy: đã xong { $done_days } trong { $total_days } ngày.
        }
    }

journal.window.body.import.progress.running.empty = đang chạy, chưa lưu được gì.

journal.window.body.import.progress.running.entries =
    { $quantity ->
        *[other] đang chạy: đã đọc { $entry_count } mục đến lúc này.
    }

journal.window.body.import.progress.stopped.days =
    { $total_quantity ->
        *[other] { $done_quantity ->
            *[other] đã dừng giữa chừng: đã xong { $done_days } trong { $total_days } ngày.
        }
    }

journal.window.body.import.progress.stopped.empty = đã dừng giữa chừng, chưa lưu được gì.

journal.window.body.import.progress.stopped.entries =
    { $quantity ->
        *[other] đã dừng giữa chừng: đã đọc { $entry_count } mục đến lúc này.
    }

journal.window.body.import.span.counted.days =
    { $quantity ->
        *[other] { $first } đến { $last }, { $count } ngày
    }

journal.window.body.import.span.counted.months =
    { $quantity ->
        *[other] { $first } đến { $last } ({ $count } tháng)
    }

journal.window.body.import.span.month = {$month}{ $slot1 }(theo tháng)

journal.window.body.import.span.unknown = khoảng thời gian không rõ

journal.window.body.label.late.nap = giấc ngủ ngắn muộn

journal.window.body.label.long.sleep = giấc ngủ dài

journal.window.body.label.nap = giấc ngủ ngắn

journal.window.body.label.night = đêm ngủ

journal.window.body.label.session = phiên

journal.window.body.label.workout = buổi tập

journal.window.body.link.label.body.overview = tổng quan cơ thể →

journal.window.body.link.label.body.overview.variant2 = ← tổng quan cơ thể

journal.window.body.link.label.body.overview.variant3 = tổng quan cơ thể

journal.window.body.logged.who.by = bạn, trong{ $slot1 }{$source}

journal.window.body.logged.who.you = bạn

journal.window.body.message.it.may.already.be.back.in = mục này có thể đã về lại nhật ký của bạn. tải lại để kiểm tra.

journal.window.body.message.it.may.already.be.erased.reload = mục này có thể đã bị xóa hẳn. tải lại để kiểm tra.

journal.window.body.message.it.may.already.be.in.the = mục này có thể đã vào thùng rác. tải lại để kiểm tra.

journal.window.body.message.it.s.back.in.your.journal = mục này đã về lại nhật ký của bạn.

journal.window.body.message.it.s.in.the.trash.you = mục này đang ở trong thùng rác. bạn có thể thử lại từ đó.

journal.window.body.message.it.s.still.in.the.trash = mục này vẫn ở trong thùng rác. bạn có thể thử lại từ đó.

journal.window.body.message.it.s.still.in.your.journal = mục này vẫn ở trong nhật ký của bạn.

journal.window.body.metric.basal.body.temperature = nhiệt độ cơ thể cơ bản

journal.window.body.metric.blood.glucose = đường huyết

journal.window.body.metric.blood.pressure.diastolic = huyết áp tâm trương

journal.window.body.metric.blood.pressure.systolic = huyết áp tâm thu

journal.window.body.metric.body.fat.percentage = tỷ lệ mỡ cơ thể

journal.window.body.metric.body.mass = khối lượng cơ thể

journal.window.body.metric.body.temperature = nhiệt độ cơ thể

journal.window.body.metric.cardiovascular.age = tuổi tim mạch

journal.window.body.metric.daily.movement = vận động hàng ngày

journal.window.body.metric.daily.readiness = mức sẵn sàng hàng ngày

journal.window.body.metric.daily.resilience = khả năng phục hồi hàng ngày

journal.window.body.metric.daily.sleep = giấc ngủ hàng ngày

journal.window.body.metric.daily.spo2 = SpO2 hàng ngày

journal.window.body.metric.daily.stress = mức căng thẳng hàng ngày

journal.window.body.metric.daily.summary = tóm tắt hàng ngày

journal.window.body.metric.dietary.caffeine = caffeine nạp vào

journal.window.body.metric.dietary.energy.consumed = năng lượng nạp vào

journal.window.body.metric.dietary.water = nước uống

journal.window.body.metric.distance.cycling = quãng đường đạp xe

journal.window.body.metric.distance.swimming = quãng đường bơi

journal.window.body.metric.distance.walking.running = quãng đường đi bộ và chạy

journal.window.body.metric.fitness.age = tuổi thể chất

journal.window.body.metric.flights.climbed = số tầng đã leo

journal.window.body.metric.headache = đau đầu

journal.window.body.metric.heart.rate = nhịp tim

journal.window.body.metric.hrv = HRV

journal.window.body.metric.hrv.sdnn = biến thiên nhịp tim SDNN

journal.window.body.metric.hydration = lượng nước

journal.window.body.metric.menstrual.cycle.day = ngày trong chu kỳ kinh nguyệt

journal.window.body.metric.menstrual.cycle.summary = tóm tắt chu kỳ kinh nguyệt

journal.window.body.metric.nutrition = dinh dưỡng

journal.window.body.metric.overnight.hrv = HRV ban đêm

journal.window.body.metric.oxygen.saturation = độ bão hòa oxy

journal.window.body.metric.respiratory.rate = nhịp thở

journal.window.body.metric.resting.heart.rate = nhịp tim nghỉ

journal.window.body.metric.sleep.scores = điểm giấc ngủ

journal.window.body.metric.spo2 = SpO2

journal.window.body.metric.step.count = số bước

journal.window.body.metric.vo2.max = VO2 max

journal.window.body.metric.walking.heart.rate.average = nhịp tim đi bộ trung bình

journal.window.body.metric.weight = cân nặng

journal.window.body.section.heading.counts = số lượng

journal.window.body.section.heading.earlier.imports.kept.but.not.read = các bản nhập trước đó, được giữ lại nhưng không đọc ở đây

journal.window.body.section.heading.every.day.held = mọi ngày được giữ

journal.window.body.section.heading.for.this.date = cho ngày này

journal.window.body.section.heading.imports = các bản nhập

journal.window.body.section.heading.logged = đã tự ghi nhận

journal.window.body.section.heading.readings = số đo

journal.window.body.section.heading.sources.held = nguồn được giữ

journal.window.body.section.heading.strava = Strava

journal.window.body.sleep.stage = giai đoạn ngủ{ $slot1 }{$stage}

journal.window.body.stage.asleep = đang ngủ

journal.window.body.stage.asleep.core = ngủ nông

journal.window.body.stage.asleep.deep = ngủ sâu

journal.window.body.stage.asleep.light = ngủ nhẹ

journal.window.body.stage.asleep.rem = ngủ REM

journal.window.body.stage.asleep.unspecified = ngủ không rõ giai đoạn

journal.window.body.stage.awake = đang thức

journal.window.body.stage.in.bed = ở trên giường

journal.window.body.status.text.couldn.t.load.body.day = không tải được dữ liệu cơ thể của ngày này

journal.window.body.status.text.couldn.t.load.your.body.data = không tải được dữ liệu cơ thể của bạn

journal.window.body.strava.commute = đi làm

journal.window.body.strava.distance = {$distance}{ $slot1 }km

journal.window.body.strava.duration.hours = {$hours}{ $slot1 }giờ

journal.window.body.strava.duration.minutes = {$minutes}{ $slot1 }phút

journal.window.body.strava.duration.time = {$hours}{ $slot1 }giờ{ $slot2 }{$minutes}{ $slot3 }phút

journal.window.body.strava.elevation = độ cao đã leo{ $slot1 }{$metres}{ $slot2 }m

journal.window.body.strava.energy = {$value}{ $slot1 }kcal

journal.window.body.strava.heart = nhịp tim trung bình{ $slot1 }{$average}, tối đa{ $slot2 }{$maximum}{ $slot3 }bpm

journal.window.body.strava.heart.average = nhịp tim trung bình{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.heart.maximum = nhịp tim tối đa{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.manual = nhập thủ công

journal.window.body.strava.moving.hours = di chuyển { $hours } giờ

journal.window.body.strava.moving.minutes = di chuyển { $minutes } phút

journal.window.body.strava.moving.time = di chuyển { $hours } giờ { $minutes } phút

journal.window.body.strava.power = công suất trung bình{ $slot1 }{$average}{ $slot2 }W, có trọng số{ $slot3 }{$weighted}{ $slot4 }W

journal.window.body.strava.power.average = công suất trung bình{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.power.weighted = công suất có trọng số{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.workout = buổi tập

journal.window.body.title.couldn.t.erase.that.workout = không xóa hẳn được buổi tập đó

journal.window.body.title.couldn.t.move.that.to.the = không chuyển được mục đó vào thùng rác

journal.window.body.title.couldn.t.recover.that.workout = không lấy lại được buổi tập đó

journal.window.body.title.delete.this.workout = xóa buổi tập này?

journal.window.body.title.erase.this.workout.now = xóa hẳn buổi tập này ngay?

journal.window.body.title.moved.to.the.trash = đã chuyển vào thùng rác

journal.window.body.title.workout.erased.from.your.journal = đã xóa hẳn buổi tập khỏi nhật ký của bạn

journal.window.body.title.workout.recovered = đã lấy lại buổi tập

journal.window.body.title.your.journal.didn.t.answer = nhật ký của bạn không phản hồi

journal.window.body.visible.text.nothing.for.this.day = không có gì cho ngày này.

journal.window.body.visible.text.part.of.this.day.couldn.t = không đọc được một phần của ngày này.

journal.window.body.visible.text.strava = · Strava

journal.window.body.visible.text.strava.variant2 = Strava

journal.window.body.window.explanation.your.body.brought.into.your.journal = dữ liệu cơ thể của bạn, được đưa vào nhật ký.

journal.window.body.window.state.text.loading.body.data = đang tải dữ liệu cơ thể…

journal.window.body.window.state.text.loading.body.day = đang tải dữ liệu cơ thể của ngày…

journal.window.body.workout.copy.again.importing.a.strava.download.again.brings = nhập lại tệp tải xuống từ Strava sẽ đưa buổi tập này về lại. ngày bạn đã ẩn vẫn tiếp tục ẩn khi nhập lại.

journal.window.body.workout.copy.back.back = quay lại

journal.window.body.workout.copy.cancel.cancel = hủy

journal.window.body.workout.copy.erase.now.erase.now = xóa hẳn ngay

journal.window.body.workout.copy.move.to.trash.move.to.trash = chuyển vào thùng rác

journal.window.body.workout.copy.open.trash.open.trash = mở thùng rác

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and = buổi tập được gỡ khỏi nhật ký của bạn ngay và không thể lấy lại.

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and.variant2 = buổi tập được gỡ khỏi nhật ký của bạn ngay và chờ trong thùng rác, sau đó bị xóa hẳn. bạn có thể lấy lại trước lúc đó.

journal.window.body.workout.copy.recover.recover = lấy lại

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from = các hoạt động, bản tóm tắt và thực thể được tạo từ buổi tập này ở nơi khác trong nhật ký không bị xóa hẳn và vẫn có thể nhắc tới buổi tập.

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from.variant2 = các hoạt động, bản tóm tắt và thực thể được tạo từ buổi tập này ở nơi khác trong nhật ký vẫn giữ nguyên và vẫn có thể nhắc tới buổi tập.

journal.window.body.workout.delete.name = xóa { $workout_name }

journal.window.body.workout.strava.additional.count =
    { $quantity ->
        *[other] thêm từ Strava · { $count }
    }

journal.window.body.workout.strava.figures = số liệu từ Strava: { $figures }

journal.window.body.workout.trash.recovers.until.when =
    { $when ->
        [today] sẽ bị xóa hẳn hôm nay nếu bạn không lấy lại.
        [tomorrow] sẽ bị xóa hẳn ngày mai nếu bạn không lấy lại.
       *[date] sẽ bị xóa hẳn vào { $erase_day } nếu bạn không lấy lại.
    }

journal.window.import.accessible.label.notebook = sổ tay

journal.window.import.accessible.name.choose.file.to.upload = chọn tệp để tải lên

journal.window.import.accessible.name.close = đóng

journal.window.import.accessible.name.filter.by.month = lọc theo tháng

journal.window.import.answer.yes = có

journal.window.import.apple.export.too.large = bản xuất này lớn hơn 4,3 { $slot1 }, giới hạn tải lên của trang này. thay vào đó, chạy: { $slot2 }

journal.window.import.apple.words.cancel.cancel = hủy

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = việc nhập vẫn tiếp tục chạy nếu bạn đóng trang này. lịch sử dài có thể mất một giờ hoặc hơn.

journal.window.import.apple.words.reading.reading.your.export = đang đọc bản xuất của bạn…

journal.window.import.body.facet.apple.ask.make.body = tạo khía cạnh cơ thể cho các buổi tập, giấc ngủ và dữ liệu cơ thể khác của bạn?

journal.window.import.body.facet.apple.ask.named = xếp các buổi tập, giấc ngủ và dữ liệu cơ thể khác vào khía cạnh bạn đặt tên { $facet_name }?

journal.window.import.body.facet.apple.ask.unmute = khía cạnh cơ thể của bạn đang tắt tiếng. bật lại cho các buổi tập, giấc ngủ và dữ liệu cơ thể khác?

journal.window.import.body.facet.apple.files.named = thao tác này xếp mọi thứ trong bản xuất này vào { $facet_name }, kể cả những mục đã có trên màn hình hoạt động. bản xem trước cho biết tối đa bao nhiêu mục có thể được chuyển.

journal.window.import.body.facet.apple.no.means = nếu chọn không, các buổi tập và giấc ngủ mới không hiện trên màn hình hoạt động, và các tác nhân giới hạn theo một số khía cạnh sẽ không thấy. tìm kiếm và màn hình cơ thể vẫn hiển thị.

journal.window.import.body.facet.apple.none.hint = các buổi tập và giấc ngủ mới trong bản nhập này không hiện trên màn hình hoạt động, và các tác nhân giới hạn theo một số khía cạnh sẽ không thấy. tìm kiếm và màn hình cơ thể vẫn hiển thị.

journal.window.import.body.facet.shared.answer.failed = không lưu được câu trả lời của bạn. thử lại.

journal.window.import.body.facet.shared.ask.make.body = tạo khía cạnh cơ thể cho các buổi tập của bạn?

journal.window.import.body.facet.shared.ask.named = xếp các buổi tập vào khía cạnh bạn đặt tên { $facet_name }?

journal.window.import.body.facet.shared.ask.unmute = khía cạnh cơ thể của bạn đang tắt tiếng. bật lại cho các buổi tập của bạn?

journal.window.import.body.facet.shared.files.named = thao tác này xếp mọi buổi tập trong tệp tải xuống này vào { $facet_name }, kể cả buổi tập đã có trên màn hình hoạt động. bản xem trước cho biết bao nhiêu mục sẽ được chuyển.

journal.window.import.body.facet.shared.heading = khía cạnh

journal.window.import.body.facet.shared.no = không

journal.window.import.body.facet.shared.no.means = nếu chọn không, các buổi tập mới không hiện trên màn hình hoạt động, không có người hay thứ gì được rút ra từ đó, và các tác nhân giới hạn theo một số khía cạnh sẽ không thấy. tìm kiếm và màn hình cơ thể vẫn hiển thị.

journal.window.import.body.facet.shared.none.hint = các buổi tập mới trong bản nhập này không hiện trên màn hình hoạt động, không có người hay thứ gì được rút ra từ đó, và các tác nhân giới hạn theo một số khía cạnh sẽ không thấy. tìm kiếm và màn hình cơ thể vẫn hiển thị.

journal.window.import.body.facet.shared.none.option = không có khía cạnh

journal.window.import.body.facet.shared.offer.changed = câu hỏi về khía cạnh đã thay đổi sau khi bạn xem, nên câu trả lời chưa được lưu. thẻ hiện đang hiển thị trạng thái mới nhất.

journal.window.import.body.facet.shared.this.import = khía cạnh cho bản nhập này

journal.window.import.body.facet.shared.unanswered = trả lời câu hỏi về khía cạnh trước, rồi xem trước lại.

journal.window.import.body.facet.shared.yes = có

journal.window.import.body.history.busy = { $reason }{ $slot1 }khi bản nhập đó xong, nhập lại bản xuất.

journal.window.import.body.history.carried = đã dừng trước khi xong. được tiếp tục bởi bản nhập lúc{ $slot1 }{ $time }.

journal.window.import.body.history.carried.running = đã dừng trước khi xong. được tiếp tục bởi bản nhập lúc{ $slot1 }{ $time }, hiện đang chạy.

journal.window.import.body.history.followed.done = đã dừng trước khi xong. bản nhập lúc{ $slot1 }{ $time }{ $slot2 }đã chạy sau đó.

journal.window.import.body.history.followed.running = đã dừng trước khi xong. bản nhập lúc{ $slot1 }{ $time }{ $slot2 }hiện đang chạy.

journal.window.import.body.history.partly.saved.many = { $count }{ $slot1 }phần của nhật ký chưa lưu xong. nhập lại bất kỳ bản xuất { $slot2 } nào để thử lại.

journal.window.import.body.history.partly.saved.one = 1 phần của nhật ký chưa lưu xong. nhập lại bất kỳ bản xuất { $slot1 } nào để thử lại.

journal.window.import.body.history.partly.saved.unknown = một số phần của nhật ký chưa lưu xong. nhập lại bất kỳ bản xuất { $slot1 } nào để thử lại.

journal.window.import.body.history.stopped.default = bản nhập đã dừng trước khi xong. nhập lại bản xuất để hoàn tất.

journal.window.import.body.history.time.label = { $day }{ $slot1 }{ $month },{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = chưa bắt đầu

journal.window.import.body.label.failed = chưa đưa vào được

journal.window.import.body.label.partly.saved = đã lưu một phần

journal.window.import.body.label.saved = đã lưu

journal.window.import.body.label.stopped = đã dừng

journal.window.import.body.phase.words.place.sorting.what.it.read = đang sắp xếp những gì đã đọc

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = đang kiểm tra phần bản nhập trước để lại

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = đang thử lại phần chưa lưu được

journal.window.import.body.phase.words.scan.reading.your.export = đang đọc bản xuất của bạn

journal.window.import.body.phase.words.write.saving = đang lưu

journal.window.import.body.status.reason.busy = một bản nhập { $slot1 } khác đang chạy nên bản nhập này chưa bắt đầu.

journal.window.import.body.status.reason.disk.full = ổ đĩa trên máy tính chạy nhật ký đã đầy trước khi bản nhập xong.

journal.window.import.body.status.reason.export.incomplete = bản xuất này có vẻ chưa đầy đủ nên chưa lưu gì. xuất lại từ { $slot1 } rồi nhập bản sao mới.

journal.window.import.body.status.reason.export.too.large = bản xuất này khi giải nén lớn hơn 68,7 { $slot1 }, giới hạn tối đa cho một lần nhập.

journal.window.import.body.status.reason.export.unreadable = không đọc được bản xuất này. xuất lại từ { $slot1 } rồi nhập bản sao mới.

journal.window.import.body.status.reason.facet = khía cạnh đã chọn đang bị tắt tiếng hoặc không còn nữa nên chưa đưa gì vào.

journal.window.import.body.status.reason.go.ahead = chưa có sự đồng ý của bạn nên chưa đưa gì vào.

journal.window.import.body.status.reason.no.room = không còn đủ chỗ trên máy tính chạy nhật ký để bắt đầu nên chưa đưa gì vào. giải phóng dung lượng rồi nhập lại bản xuất.

journal.window.import.body.status.reason.not.started = bản nhập chưa bắt đầu nên chưa đưa gì vào.

journal.window.import.body.status.reason.not.this.import = bản nhập này không chứa bản xuất đó nên chưa đưa gì vào.

journal.window.import.body.status.reason.other = bản nhập đã dừng trước khi xong.

journal.window.import.body.status.reason.permission = nhật ký không được phép mở bản xuất.

journal.window.import.body.status.reason.preview.again = khía cạnh, múi giờ hoặc bản xuất đã thay đổi sau khi xem trước nên chưa đưa gì vào. nhập lại bản xuất từ thẻ { $slot1 }.

journal.window.import.body.status.reason.whole.export = một bản nhập { $slot1 } luôn đọc toàn bộ bản xuất nên chưa đưa gì vào.

journal.window.import.body.status.reason.windows.not.saving = quá nhiều phần liên tiếp của nhật ký không lưu được nên bản nhập đã dừng.

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }giải phóng dung lượng rồi nhập lại bản xuất.

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }nhập lại bản xuất để hoàn tất.

journal.window.import.body.status.upload.limit.mac = bản xuất này lớn hơn 4,3 { $slot1 }, giới hạn tải lên của trang này. thay vào đó, trong menu journal của ứng dụng journal, chọn mở terminal quyền quản trị rồi chạy: { $slot2 }

journal.window.import.body.status.upload.limit.other = bản xuất này lớn hơn 4,3 { $slot1 }, giới hạn tải lên của trang này. thay vào đó, từ terminal trên máy tính chạy nhật ký, chạy: { $slot2 }

journal.window.import.bulk.keep.file = giữ một bản sao của tệp này

journal.window.import.bulk.keep.zip = giữ một bản sao của toàn bộ tệp { $slot1 }

journal.window.import.bulk.paused = việc xử lý những ngày cũ hơn đang tạm dừng. những ngày đó sẽ chờ cho đến khi bạn tiếp tục.

journal.window.import.bulk.thoughts.zero = 0 lượt suy nghĩ

journal.window.import.button.label.check.status = kiểm tra trạng thái

journal.window.import.button.label.choose.folder = chọn thư mục

journal.window.import.button.label.next = tiếp

journal.window.import.button.label.prev = trước

journal.window.import.button.label.preview.import = xem trước bản nhập

journal.window.import.button.label.validate = kiểm tra hợp lệ

journal.window.import.catalog.empty = không có trình nhập nào khớp "{ $query }".

journal.window.import.catalog.facets.aria = lọc trình nhập theo danh mục

journal.window.import.catalog.heading = nhập từ ứng dụng hoặc bản xuất

journal.window.import.catalog.reset = hiện mọi trình nhập

journal.window.import.catalog.search.aria = tìm trình nhập

journal.window.import.catalog.search.clear = xóa tìm kiếm

journal.window.import.catalog.search.placeholder = tìm ứng dụng hoặc định dạng…

journal.window.import.column.heading.entries = mục

journal.window.import.column.heading.file = tệp

journal.window.import.column.heading.imported.at = nhập lúc

journal.window.import.column.heading.imported.to = nhập vào

journal.window.import.column.heading.source = nguồn

journal.window.import.column.heading.status = trạng thái

journal.window.import.consent.import.removal.erasenow.erase.now = xóa hẳn ngay

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = các thực thể được nhận diện cũng bỏ bản nhập này, và mọi mẫu giọng nói từ bản nhập này sẽ được gỡ khỏi danh sách giọng nói đã biết. các thực thể bạn đang chăm sóc vẫn giữ nguyên, và những gì nhật ký đã viết về các thực thể đó vẫn có thể nhắc tới bản nhập này.

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = các thực thể được nhận diện cũng bỏ bản nhập này, và mọi mẫu giọng nói từ bản nhập này sẽ được gỡ khỏi danh sách giọng nói đã biết. các thực thể bạn đang chăm sóc không bị xóa hẳn, và những gì nhật ký đã viết về các thực thể đó vẫn có thể nhắc tới bản nhập này.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = các thực thể được nhận diện cũng bỏ các bản nhập này, và mọi mẫu giọng nói từ các bản nhập đó sẽ được gỡ khỏi danh sách giọng nói đã biết. các thực thể bạn đang chăm sóc vẫn giữ nguyên, và những gì nhật ký đã viết về các thực thể đó vẫn có thể nhắc tới các bản nhập này.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = các thực thể được nhận diện cũng bỏ các bản nhập này, và mọi mẫu giọng nói từ các bản nhập đó sẽ được gỡ khỏi danh sách giọng nói đã biết. các thực thể bạn đang chăm sóc không bị xóa hẳn, và những gì nhật ký đã viết về các thực thể đó vẫn có thể nhắc tới các bản nhập này.

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = thao tác này xóa hẳn phần riêng của bản nhập:

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = thao tác này chuyển phần riêng của bản nhập:

journal.window.import.consent.import.removal.movetotrash.move.to.trash = chuyển vào thùng rác

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = thao tác này xóa hẳn các đoạn riêng của từng bản nhập, mọi tệp gốc đã giữ và dòng của bản nhập đó trong lịch sử nhập.

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = thao tác này chuyển các đoạn riêng của từng bản nhập, mọi tệp gốc đã giữ và dòng của bản nhập đó trong lịch sử nhập vào thùng rác.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = bản nhập được gỡ khỏi nhật ký của bạn ngay và không thể lấy lại.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = bản nhập được gỡ khỏi nhật ký của bạn ngay và chờ trong thùng rác, sau đó bị xóa hẳn. bạn có thể lấy lại trước lúc đó.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = các bản nhập được gỡ khỏi nhật ký của bạn ngay và không thể lấy lại.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = các bản nhập được gỡ khỏi nhật ký của bạn ngay và chờ trong thùng rác, sau đó bị xóa hẳn. bạn có thể lấy lại từng bản trước lúc đó.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = một phần dữ liệu từ các bản nhập này có thể ở lại vì một bản nhập trước trong nhật ký của bạn đã đưa dữ liệu đó vào trước. phần đó sẽ đi cùng bản nhập trước.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = một phần dữ liệu từ các bản nhập này có thể ở lại và không bị xóa hẳn vì một bản nhập trước trong nhật ký của bạn đã đưa dữ liệu đó vào trước. phần đó sẽ đi cùng bản nhập trước.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = một phần dữ liệu từ bản nhập này có thể ở lại vì một bản nhập trước trong nhật ký của bạn đã đưa dữ liệu đó vào trước. phần đó sẽ đi cùng bản nhập trước.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = một phần dữ liệu từ bản nhập này có thể ở lại và không bị xóa hẳn vì một bản nhập trước trong nhật ký của bạn đã đưa dữ liệu đó vào trước. phần đó sẽ đi cùng bản nhập trước.

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = các hoạt động được tạo từ bản nhập này sẽ bỏ bản nhập ngay, và các bài tổng hợp theo ngày và tuần liên quan rời khỏi tìm kiếm. sau đó nhật ký của bạn sẽ viết lại các bài đó từ phần còn lại, bằng chế độ suy nghĩ bạn đã chọn.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = các hoạt động, bản tóm tắt và thực thể được tạo từ bản nhập này ở nơi khác trong nhật ký không bị xóa hẳn và vẫn có thể nhắc tới bản nhập.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = các hoạt động, bản tóm tắt và thực thể được tạo từ bản nhập này ở nơi khác trong nhật ký vẫn giữ nguyên và vẫn có thể nhắc tới bản nhập.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = các hoạt động, bản tóm tắt và thực thể được tạo từ các bản nhập này ở nơi khác trong nhật ký không bị xóa hẳn và vẫn có thể nhắc tới các bản nhập đó.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = các hoạt động, bản tóm tắt và thực thể được tạo từ các bản nhập này ở nơi khác trong nhật ký vẫn giữ nguyên và vẫn có thể nhắc tới các bản nhập đó.

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = các hoạt động được tạo từ các bản nhập này sẽ bỏ các bản nhập đó ngay, và các bài tổng hợp theo ngày và tuần liên quan rời khỏi tìm kiếm. sau đó nhật ký của bạn sẽ viết lại các bài đó từ phần còn lại, bằng chế độ suy nghĩ bạn đã chọn.

journal.window.import.consent.import.removal.title.delete.this.import = xóa bản nhập này?

journal.window.import.consent.import.removal.title.erase.this.import.now = xóa hẳn bản nhập này ngay?

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = mọi dữ liệu từ bản nhập này vẫn ở lại và không bị xóa hẳn vì một bản nhập trước trong nhật ký của bạn đã đưa vào trước. phần đó sẽ đi cùng bản nhập trước.

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = mọi dữ liệu từ bản nhập này vẫn ở lại vì một bản nhập trước trong nhật ký của bạn đã đưa vào trước. phần đó sẽ đi cùng bản nhập trước.

journal.window.import.consent.removal.again.apple.health.erase = mỗi bản xuất Apple Health chứa toàn bộ lịch sử của bạn, nên nhập lại sẽ đưa về những gì thao tác này xóa hẳn.

journal.window.import.consent.removal.again.apple.health.move = mỗi bản xuất Apple Health chứa toàn bộ lịch sử của bạn, nên nhập lại sẽ đưa về những gì thao tác này xóa.

journal.window.import.consent.removal.again.oura.erase = lượt đồng bộ Oura bình thường sẽ bỏ qua những gì thao tác này xóa hẳn. lượt đồng bộ bạn yêu cầu đúng các ngày đó sẽ đưa dữ liệu về lại.

journal.window.import.consent.removal.again.oura.move = lượt đồng bộ Oura bình thường sẽ bỏ qua những gì thao tác này xóa. lượt đồng bộ bạn yêu cầu đúng các ngày đó sẽ đưa dữ liệu về lại.

journal.window.import.consent.removal.again.strava.erase = nhập lại tệp tải xuống từ Strava sẽ đưa về các buổi tập mà thao tác này xóa hẳn.

journal.window.import.consent.removal.again.strava.move = nhập lại tệp tải xuống từ Strava sẽ đưa về các buổi tập mà thao tác này xóa.

journal.window.import.consent.removal.multiple.erase =
    { $quantity ->
        *[other] xóa hẳn { $import_count } bản nhập ngay?
    }

journal.window.import.consent.removal.multiple.move =
    { $quantity ->
        *[other] xóa { $import_count } bản nhập?
    }

journal.window.import.consent.removal.never.started.many = các bản nhập này chưa từng bắt đầu nên không đưa gì vào nhật ký của bạn.

journal.window.import.consent.removal.never.started.one = bản nhập này chưa từng bắt đầu nên không đưa gì vào nhật ký của bạn.

journal.window.import.consent.removal.never.started.own.erase = thao tác này xóa hẳn mọi tệp gốc mà từng bản nhập đã giữ, cùng dòng của bản nhập đó trong lịch sử nhập.

journal.window.import.consent.removal.never.started.own.move = thao tác này chuyển mọi tệp gốc mà từng bản nhập đã giữ vào thùng rác, cùng dòng của bản nhập đó trong lịch sử nhập.

journal.window.import.consent.removal.storage.total = tổng dung lượng: { $storage }

journal.window.import.content.fallback.activity.numbered = hoạt động { $number }

journal.window.import.content.fallback.audio = bản nhập âm thanh

journal.window.import.content.fallback.conversation.numbered = cuộc trò chuyện { $number }

journal.window.import.content.fallback.conversation.segment = đoạn trò chuyện

journal.window.import.content.fallback.event.untitled = sự kiện chưa có tiêu đề

journal.window.import.content.fallback.image = bản nhập ảnh

journal.window.import.content.fallback.note = ghi chú

journal.window.import.content.month.heading.count =
    { $quantity ->
        *[other] { $month } năm { $year }, { $count } mục
    }

journal.window.import.content.speaker.assistant = trợ lý

journal.window.import.content.speaker.human = con người

journal.window.import.content.speaker.unknown = không rõ

journal.window.import.content.speaker.you = bạn

journal.window.import.content.type.audio = âm thanh

journal.window.import.content.type.conversation = cuộc trò chuyện

journal.window.import.content.type.document = tài liệu

journal.window.import.content.type.event = sự kiện

journal.window.import.content.type.highlight.group = phần được đánh dấu

journal.window.import.content.type.image = hình ảnh

journal.window.import.content.type.note = ghi chú

journal.window.import.content.type.pdf = pdf

journal.window.import.day.one.conflicts = các mục có phiên bản xung đột

journal.window.import.day.one.damaged = tệp đính kèm không đọc được

journal.window.import.day.one.files = nhật ký của bạn không đọc được các tệp trong tệp { $slot2 } này. thử bản xuất { $slot1 } mới.

journal.window.import.day.one.future = các mục có ngày sau hôm nay

journal.window.import.day.one.identity = các mục không có ID { $slot1 }

journal.window.import.day.one.invalid = nhật ký của bạn không đọc được các mục trong bản xuất này. thử bản xuất { $slot1 } mới.

journal.window.import.day.one.matched = các mục đã có trong nhật ký của bạn

journal.window.import.day.one.missing = tệp đính kèm bị thiếu trong bản xuất

journal.window.import.day.one.removed = các mục bạn đã gỡ trước đó

journal.window.import.day.one.saved = nhật ký của bạn không xác định được đã lưu mục { $slot1 } ở đâu.

journal.window.import.day.one.size = bản xuất này quá lớn để đọc. thử bản xuất { $slot1 } nhỏ hơn.

journal.window.import.day.one.unlinked = tệp không có mục tương ứng

journal.window.import.day.one.unplaced = các mục không có ngày dùng được

journal.window.import.day.one.unsupported = tệp đính kèm ở định dạng nhật ký không đọc được

journal.window.import.day.one.verify = nhật ký của bạn không xác minh được một tệp đính kèm trong bản xuất này.

journal.window.import.day.one.version = nhật ký của bạn đọc được bản xuất { $slot2 } của { $slot1 } phiên bản định dạng 1.0.

journal.window.import.daylio.added =
    { $count ->
        *[other] đã thêm { $count } mục.
    }

journal.window.import.daylio.choice.add = thêm { $sample } thành mục riêng

journal.window.import.daylio.choice.edit = cập nhật { $sample } bằng mục Daylio này

journal.window.import.daylio.choice.include = đưa { $sample } vào

journal.window.import.daylio.choice.keep = giữ mục đã có trong nhật ký cho { $sample }

journal.window.import.daylio.choice.keep.on = giữ mục này vào { $when }

journal.window.import.daylio.choice.move.to = chuyển mục này sang { $when }

journal.window.import.daylio.choice.omit = bỏ qua { $sample }

journal.window.import.daylio.choice.replace = chuyển { $sample } sang thời điểm hiển thị trong bản xem trước này.

journal.window.import.daylio.conflict = các ngày đó đã thay đổi. chưa lưu gì mới.

journal.window.import.daylio.days =
    { $count ->
        *[other] { $count } ngày.
    }

journal.window.import.daylio.edited =
    { $count ->
        *[other] đã cập nhật { $count } mục.
    }

journal.window.import.daylio.fold.ask = { $when } diễn ra hai lần. bạn muốn chọn lần nào?

journal.window.import.daylio.fold.earlier = lần đầu

journal.window.import.daylio.fold.later = lần thứ hai

journal.window.import.daylio.interrupted = bản nhập đã dừng trước khi xong. tệp vẫn ở đây để thử lại.

journal.window.import.daylio.kept = tệp gốc vẫn ở lại trong nhật ký của bạn.

journal.window.import.daylio.moved =
    { $count ->
        *[other] đã chuyển { $count } mục.
    }

journal.window.import.daylio.page = trang

journal.window.import.daylio.review.add =
    { $count ->
        *[other] { $count } mục sẽ thêm.
    }

journal.window.import.daylio.review.move =
    { $count ->
        *[other] { $count } mục sẽ chuyển.
    }

journal.window.import.daylio.review.omit =
    { $count ->
        *[other] { $count } mục sẽ bỏ qua.
    }

journal.window.import.daylio.review.update =
    { $count ->
        *[other] { $count } mục sẽ cập nhật.
    }

journal.window.import.daylio.row.date = không đọc được ngày trong mục { $record }.

journal.window.import.daylio.row.fields = mục { $record } có số cột khác với tiêu đề CSV.

journal.window.import.daylio.row.gap = giờ đổi mùa đã bỏ qua thời điểm trong mục { $record } ở múi giờ đã chọn.

journal.window.import.daylio.row.time = không đọc được giờ trong mục { $record }.

journal.window.import.daylio.selection = một trong các lựa chọn nhập không còn khả dụng. xem lại các lựa chọn rồi thử lại.

journal.window.import.daylio.skipped =
    { $count ->
        *[other] đã bỏ qua { $count } mục.
    }

journal.window.import.daylio.stale = bản xem trước này không còn khớp với nhật ký của bạn. xem lại bản nhập một lần nữa.

journal.window.import.daylio.unchanged = chưa thêm mục mới nào.

journal.window.import.daylio.zone = múi giờ

journal.window.import.daylio.zone.unknown = không nhận diện được múi giờ { $zone }.

journal.window.import.detail.audio.gap.part = từ { $start } đến { $end } trong bản ghi âm

journal.window.import.detail.audio.gap.recording = từ { $start } đến { $end } trong bản ghi âm lúc { $recorded }

journal.window.import.detail.audio.gap.said =
    { $quantity ->
        *[other] không đọc được một phần trong { $count } bản ghi âm nên phần đó không có trong nhật ký của bạn. phần còn lại của từng bản ghi âm vẫn có.
    }

journal.window.import.detail.audio.gap.step.app = nếu bản gốc còn trong { $app }, phát thử ở đó để kiểm tra phần bị thiếu. nhật ký sẽ không thử lại.

journal.window.import.detail.audio.gap.step.file = nếu bạn còn giữ bản gốc, phát thử để kiểm tra phần bị thiếu. nhật ký sẽ không thử lại.

journal.window.import.detail.content.attendees =
    { $quantity ->
        *[other] { $count } người tham dự
    }

journal.window.import.detail.content.duration.minutes = { $minutes } phút

journal.window.import.detail.content.highlights =
    { $quantity ->
        *[other] { $count } phần được đánh dấu
    }

journal.window.import.detail.content.messages =
    { $quantity ->
        *[other] { $count } tin nhắn
    }

journal.window.import.detail.content.summary.count =
    { $quantity ->
        *[other] { $source_name }, { $count } mục
    }

journal.window.import.detail.count.entities =
    { $quantity ->
        *[other] { $count } thực thể
    }

journal.window.import.detail.count.entries =
    { $quantity ->
        *[other] { $count } mục
    }

journal.window.import.detail.count.files =
    { $quantity ->
        *[other] { $count } tệp
    }

journal.window.import.detail.details.label = chi tiết

journal.window.import.detail.duration.completed.day =
    { $quantity ->
        *[other] đã hoàn tất trong { $count } ngày
    }

journal.window.import.detail.duration.completed.hour =
    { $quantity ->
        *[other] đã hoàn tất trong { $count } giờ
    }

journal.window.import.detail.duration.completed.minute =
    { $quantity ->
        *[other] đã hoàn tất trong { $count } phút
    }

journal.window.import.detail.duration.completed.short = đã hoàn tất trong chưa đầy 1 phút

journal.window.import.detail.duration.elapsed.day =
    { $quantity ->
        *[other] { $count } ngày
    }

journal.window.import.detail.duration.elapsed.hour =
    { $quantity ->
        *[other] { $count } giờ
    }

journal.window.import.detail.duration.elapsed.minute =
    { $quantity ->
        *[other] { $count } phút
    }

journal.window.import.detail.duration.elapsed.short = chưa đầy 1 phút

journal.window.import.detail.failed.lead.detect = bản nhập này gặp lỗi khi kiểm tra tệp.

journal.window.import.detail.failed.lead.execution = bản nhập này gặp lỗi khi xử lý tệp.

journal.window.import.detail.failed.lead.generic = bản nhập này gặp lỗi khi xử lý.

journal.window.import.detail.failed.lead.publication = bản nhập này gặp lỗi khi lưu vào nhật ký của bạn.

journal.window.import.detail.failed.lead.timeout = bản nhập này đã hết thời gian chờ trước khi hoàn tất.

journal.window.import.detail.heading.timestamp = bản nhập: { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden =
    { $quantity ->
        *[other] { $count } ngày dữ liệu cơ thể đã được ẩn trong tệp nén nên cũng được ẩn trong nhật ký này.
    }

journal.window.import.detail.merge.clock.hours =
    { $quantity ->
        *[other] { $count } giờ dữ liệu { $source } có thể hiển thị sai thời gian vì được lưu ở múi giờ khác với múi giờ nhật ký này dùng cho { $source }.
    }

journal.window.import.detail.merge.clock.under.hour = chưa đến 1 giờ dữ liệu { $source } có thể hiển thị sai thời gian vì được lưu ở múi giờ khác với múi giờ nhật ký này dùng cho { $source }.

journal.window.import.detail.merge.copied =
    { $quantity ->
        *[other] đã sao chép { $count }
    }

journal.window.import.detail.merge.entities.created =
    { $quantity ->
        *[other] đã tạo { $count }
    }

journal.window.import.detail.merge.entities.merged =
    { $quantity ->
        *[other] đã gộp { $count }
    }

journal.window.import.detail.merge.errored =
    { $quantity ->
        *[other] lỗi { $count }
    }

journal.window.import.detail.merge.facets.created =
    { $quantity ->
        *[other] đã tạo { $count }
    }

journal.window.import.detail.merge.facets.merged =
    { $quantity ->
        *[other] đã gộp { $count }
    }

journal.window.import.detail.merge.imports.copied =
    { $quantity ->
        *[other] đã sao chép { $count }
    }

journal.window.import.detail.merge.imports.skipped =
    { $quantity ->
        *[other] đã bỏ qua { $count }
    }

journal.window.import.detail.merge.links.left.out =
    { $quantity ->
        *[other] bỏ qua { $count } liên kết thực thể
    }

journal.window.import.detail.merge.owner.collision = nhật ký này thuộc về { $journal_owner }, còn nhật ký được nhập đánh dấu { $archive_owner } là chủ của nhật ký. chủ của nhật ký này giữ nguyên; người kia được đưa vào như một thực thể thông thường.

journal.window.import.detail.merge.owner.collision.staged = nhật ký này thuộc về { $journal_owner }, còn nhật ký được nhập đánh dấu { $archive_owner } là chủ của nhật ký. chủ của nhật ký này giữ nguyên; thông tin của người kia được giữ lại và chưa được thêm vào.

journal.window.import.detail.merge.skipped =
    { $quantity ->
        *[other] đã bỏ qua { $count }
    }

journal.window.import.detail.merge.staged =
    { $quantity ->
        *[other] giữ lại { $count }, chưa thêm
    }

journal.window.import.detail.merge.staged.omitted =
    { $quantity ->
        *[other] còn { $count } mục nữa được giữ lại
    }

journal.window.import.detail.outcome.next.check.before.reimport = kiểm tra nhật ký xem đã có dữ liệu nào từ tệp này chưa trước khi nhập lại.

journal.window.import.detail.outcome.next.detect = kiểm tra xem tệp có mở bình thường và thuộc định dạng được hỗ trợ không, rồi thử nhập lại.

journal.window.import.detail.outcome.next.execution = kiểm tra xem tệp có mở bình thường và thuộc định dạng được hỗ trợ không, rồi kiểm tra nhật ký của bạn trước khi nhập lại.

journal.window.import.detail.outcome.next.failed.generic = kiểm tra tệp và nhật ký của bạn, rồi thử nhập lại.

journal.window.import.detail.outcome.next.interrupted = nhật ký có thể đã khởi động lại khi bản nhập đang chạy. kiểm tra xem đã có dữ liệu nào từ tệp này chưa trước khi nhập lại.

journal.window.import.detail.outcome.next.publication.failed = kiểm tra xem nhật ký có đủ dung lượng trống không, và xem đã có dữ liệu nào từ tệp này chưa trước khi nhập lại.

journal.window.import.detail.outcome.next.reload.or.check = tải lại trang này, hoặc kiểm tra nhật ký xem đã có dữ liệu nào từ tệp này chưa.

journal.window.import.detail.outcome.next.timeout = kiểm tra nhật ký xem đã có dữ liệu nào từ tệp này chưa trước khi thử lại.

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable =
    { $quantity ->
        *[other] không trích xuất được { $count } trang
    }

journal.window.import.detail.preview.recordings =
    { $recording_quantity ->
        *[other] { $day_quantity ->
            *[other] { $recordings } đoạn trong { $days } ngày
        }
    }

journal.window.import.detail.provenance.importer = trình nhập { $source_type }

journal.window.import.detail.provenance.processed = đã xử lý { $finished_at }

journal.window.import.detail.unavailable.lead.storage = nhật ký của bạn không kiểm tra được trạng thái đã lưu của bản nhập này.

journal.window.import.detail.unconfirmed.lead.finalization = nhật ký của bạn chưa xác nhận được bản nhập này đã hoàn tất.

journal.window.import.detail.unconfirmed.lead.interrupted = bản nhập này bị gián đoạn trước khi hoàn tất.

journal.window.import.detail.unconfirmed.lead.publication = nhật ký của bạn chưa xác nhận được bản nhập này đã lưu xong.

journal.window.import.detail.unconfirmed.lead.timeout = bản nhập này đã hết thời gian chờ trước khi nhật ký xác nhận được là đã hoàn tất.

journal.window.import.drop.already.imported = đã có trong nhật ký của bạn.

journal.window.import.drop.analyzing = đang kiểm tra { $filename }…

journal.window.import.drop.aria = thả tệp để nhập

journal.window.import.drop.choose = chọn tệp…

journal.window.import.drop.clear = bỏ

journal.window.import.drop.confirm.cta = xác nhận chi tiết

journal.window.import.drop.continue.cta = tiếp tục với { $source }

journal.window.import.drop.error.generic = không đọc được tệp này. thử lại.

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = thả tệp vào đây

journal.window.import.drop.open.existing = mở bản nhập hiện có

journal.window.import.drop.override.error = không đổi được trình nhập. thử lại.

journal.window.import.drop.override.label = sai trình nhập?

journal.window.import.drop.override.saving = đang đổi trình nhập…

journal.window.import.drop.paste = dán văn bản

journal.window.import.drop.recognized = đã nhận diện { $source } · { $filename }

journal.window.import.drop.review.cta = xem lại trước khi nhập

journal.window.import.drop.subtitle = Day One, Google Takeout, ChatGPT, PDF, âm thanh hoặc hình ảnh. nhật ký của bạn sẽ tự nhận ra loại tệp.

journal.window.import.drop.sync.prompt.ics.body = bạn có thể đưa sự kiện lịch vào liên tục từ ứng dụng solstone trên iphone, ipad hoặc android, hoặc chỉ nhập tệp này một lần.

journal.window.import.drop.sync.prompt.ics.heading = đưa sự kiện lịch vào liên tục, hay chỉ nhập tệp này một lần?

journal.window.import.drop.sync.prompt.ics.once = nhập tệp này một lần

journal.window.import.drop.sync.prompt.ics.sync = xem lịch ở mục nguồn

journal.window.import.field.label.context = ngữ cảnh

journal.window.import.field.label.date = ngày

journal.window.import.field.label.keep.originals = giữ bản gốc

journal.window.import.field.label.manifest.filename = tên tệp kê khai

journal.window.import.field.label.source = nguồn

journal.window.import.field.label.time.zone.in.recording.filenames = múi giờ trong tên tệp bản ghi âm

journal.window.import.field.placeholder.e.g.paste.from.notes.app = vd: dán từ ứng dụng ghi chú

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = vd: ăn trưa cùng Minh

journal.window.import.field.placeholder.e.g.weekly.planning = vd: lập kế hoạch tuần

journal.window.import.field.placeholder.paste.text.here = dán văn bản vào đây…

journal.window.import.field.placeholder.search.items = tìm mục…

journal.window.import.guide.apple.health.line1 = lấy bản xuất { $slot1 } của bạn

journal.window.import.guide.apple.health.line11 = trước khi bạn nhập

journal.window.import.guide.apple.health.line13 = bản nhập này đọc các buổi tập, giấc ngủ, thời gian chú tâm, nhịp tim và các số đo khác, tổng trong ngày như số bước và quãng đường, cùng các mục đã tự ghi nhận như đồ ăn và triệu chứng. mọi thứ khác trong bản xuất được bỏ qua, và bản tóm tắt nêu tên các loại bản ghi khác đã bỏ qua. dữ liệu được giữ trong thư mục nhật ký của bạn nên sẽ đi cùng thư mục đó khi sao chép, và bản sao lưu được mã hóa cũng bao gồm dữ liệu này nếu bạn dùng. bản xuất gốc không được giữ lại sau khi nhập.

journal.window.import.guide.apple.health.line15 = nhập lại cùng bản xuất chỉ đưa về những gì bạn đã xóa, còn bản xuất mới hơn sẽ thêm cả dữ liệu mới. ngày bạn đã ẩn trên màn hình cơ thể vẫn tiếp tục ẩn.

journal.window.import.guide.apple.health.line3.v2 = trên iphone của bạn, mở ứng dụng **Sức khỏe**

journal.window.import.guide.apple.health.line4.v2 = nhấn **Tóm tắt**, rồi nhấn ảnh hoặc chữ viết tắt của bạn ở góc trên bên phải

journal.window.import.guide.apple.health.line5.v2 = nhấn **Xuất tất cả dữ liệu sức khỏe**, rồi nhấn **Xuất**. lịch sử dài có thể mất một lúc, nên để ứng dụng mở cho đến khi xong

journal.window.import.guide.apple.health.line6 = gửi { $slot1 } sang thiết bị bạn dùng để tải lên. { $slot2 } sang máy mac, hoặc lưu vào Tệp rồi chép qua, đều được

journal.window.import.guide.apple.health.line7 = tải lên ở đây

journal.window.import.guide.apple.health.line9 = nếu quá trình xuất kết thúc gần như ngay lập tức và tệp rất nhỏ thì xuất chưa thành công. xuất lại.

journal.window.import.guide.apple.journal.line1 = lấy bản xuất { $slot1 } của bạn

journal.window.import.guide.apple.journal.line11 = nhập lại cùng bản xuất sẽ bỏ qua các mục, ảnh và bản ghi âm đã có, còn bản xuất mới hơn sẽ thêm phần thay đổi hoặc mới. bản xuất gốc không được giữ lại sau khi nhập.

journal.window.import.guide.apple.journal.line3.v2 = trên iphone hoặc ipad của bạn, mở **Cài đặt**, nhấn **Ứng dụng**, nhấn **Nhật ký**, rồi nhấn **Xuất tất cả các mục nhật ký** và lưu thư mục { $slot1 } vào **Tệp**.

journal.window.import.guide.apple.journal.line4.v2 = trên mac của bạn, mở **Nhật ký**, chọn **Tệp > Xuất**, và lưu thư mục { $slot1 }.

journal.window.import.guide.apple.journal.line5 = nén thư mục { $slot1 } thành tệp .zip để tải lên ở đây, hoặc nhập thư mục qua ứng dụng solstone trên iphone, ipad hoặc mac của bạn.

journal.window.import.guide.apple.journal.line7 = trước khi bạn nhập

journal.window.import.guide.apple.journal.line9 = bản nhập này đọc các mục, câu gợi ý, tâm trạng, địa điểm, thẻ buổi tập, ảnh và bản ghi âm giọng nói của bạn. bản ghi âm giọng nói được chép lời trong nền. để đưa cả ảnh HEIC vào, nhập thư mục qua ứng dụng solstone trên iphone, ipad hoặc mac của bạn; ứng dụng chuyển ảnh sang JPEG trước khi đưa vào nhật ký. tải trực tiếp tệp .zip sẽ bỏ qua ảnh HEIC và báo có bao nhiêu ảnh bị bỏ qua.

journal.window.import.guide.chatgpt.line1 = xuất lịch sử { $slot1 } của bạn

journal.window.import.guide.chatgpt.line3 = mở [{ $slot1 }]({ $slot2 })

journal.window.import.guide.chatgpt.line4 = nhấp biểu tượng hồ sơ của bạn ở góc dưới bên trái

journal.window.import.guide.chatgpt.line5 = chọn { $slot1 }

journal.window.import.guide.chatgpt.line6 = mở { $slot1 }

journal.window.import.guide.chatgpt.line7 = nhấp { $slot1 }

journal.window.import.guide.chatgpt.line8 = bạn sẽ nhận email có liên kết tải xuống. việc này có thể mất vài phút

journal.window.import.guide.chatgpt.line9 = tải tệp { $slot1 } từ email xuống

journal.window.import.guide.claude.line1 = xuất lịch sử { $slot1 } của bạn

journal.window.import.guide.claude.line3 = mở [{ $slot1 }]({ $slot2 })

journal.window.import.guide.claude.line4 = nhấp biểu tượng hồ sơ của bạn ở góc dưới bên trái

journal.window.import.guide.claude.line5 = chọn { $slot1 }

journal.window.import.guide.claude.line6 = chọn { $slot1 } ở thanh bên, rồi cuộn đến mục { $slot2 }

journal.window.import.guide.claude.line7 = nhấp { $slot1 }

journal.window.import.guide.claude.line8 = bạn sẽ nhận email có liên kết tải xuống

journal.window.import.guide.claude.line9 = tải tệp { $slot1 } từ email xuống

journal.window.import.guide.day.one.copy = giữ bản gốc sẽ lưu toàn bộ tệp { $slot1 }, kể cả các mục nằm ngoài ngày bạn chọn.

journal.window.import.guide.day.one.export = trong { $slot1 }, xuất nhật ký của bạn dưới dạng { $slot2 } và kèm theo tệp phương tiện bạn muốn đưa vào. giữ nguyên tệp nén.

journal.window.import.guide.day.one.review = sau khi nhật ký kiểm tra xong tệp { $slot1 }, chọn khoảng ngày để xem bản nhập sẽ thay đổi bao nhiêu ngày.

journal.window.import.guide.daylio.export = trong { $slot1 }, mở { $slot2 }, rồi { $slot3 }, và chọn { $slot4 }.

journal.window.import.guide.daylio.media = ảnh và bản ghi âm giọng nói vẫn ở lại { $slot1 }. tệp { $slot2 } chứa các mục của bạn dạng văn bản.

journal.window.import.guide.daylio.share = chia sẻ tệp với ứng dụng solstone hoặc chọn tại đây.

journal.window.import.guide.daylio.title = lấy bản xuất { $slot1 } của bạn

journal.window.import.guide.facebook.download = { $slot1 } sẽ báo khi tệp của bạn sẵn sàng. tải xuống sớm vì các liên kết sẽ hết hạn.

journal.window.import.guide.facebook.encrypted = các cuộc trò chuyện { $slot1 } được mã hóa đầu cuối nằm trong một tệp tải xuống riêng. bản nhập này không thể đưa tệp { $slot2 } đó vào.

journal.window.import.guide.facebook.format = chọn { $slot1 } làm định dạng và toàn bộ thời gian làm khoảng ngày. hai mục này có thể đang đặt khác.

journal.window.import.guide.facebook.left = nhật ký giữ bản sao nhỏ của ảnh trên bài đăng, trong album và trong cuộc trò chuyện nếu bạn chọn. bản nhập này không đưa video, tin nhắn thoại { $slot1 } hoặc ảnh kích thước đầy đủ vào.

journal.window.import.guide.facebook.open = trên { $slot1 }, mở cài đặt và tìm tùy chọn xuất thông tin của bạn. chọn xuất về thiết bị của bạn.

journal.window.import.guide.facebook.several = nếu bạn nhận được nhiều tệp { $slot1 }, bắt đầu bằng tệp có bài đăng hoặc cuộc trò chuyện. bạn có thể thêm các tệp chỉ có ảnh và video vào bản nhập đó trước khi bắt đầu nhập.

journal.window.import.guide.facebook.sign.in = nhật ký của bạn không giữ tệp { $slot1 } sau khi nhập. tệp bạn tải xuống có thể chứa thông tin đăng nhập { $slot2 } đã lưu, nên xóa tệp đó khi xong.

journal.window.import.guide.gemini.line1 = xuất lịch sử { $slot1 } của bạn

journal.window.import.guide.gemini.line10 = tải tệp { $slot1 } xuống khi sẵn sàng

journal.window.import.guide.gemini.line3 = truy cập [{ $slot1 }]({ $slot2 })

journal.window.import.guide.gemini.line4 = nhấp { $slot1 }

journal.window.import.guide.gemini.line5 = cuộn xuống và chỉ chọn { $slot1 }

journal.window.import.guide.gemini.line6 = nhấp { $slot1 }, rồi bỏ chọn mọi mục trừ { $slot2 }

journal.window.import.guide.gemini.line7 = nhấp { $slot1 }, rồi cuộn xuống và nhấp { $slot2 }

journal.window.import.guide.gemini.line8 = chọn { $slot1 }, loại tệp { $slot2 } và dung lượng bạn muốn

journal.window.import.guide.gemini.line9 = nhấp { $slot1 }. việc này có thể mất từ vài phút đến vài giờ tùy lịch sử của bạn

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = chọn lịch bạn muốn xuất ở thanh bên

journal.window.import.guide.ics.line11 = chọn { $slot1 }

journal.window.import.guide.ics.line12 = lưu tệp { $slot1 }

journal.window.import.guide.ics.line13 = tải lên ở đây

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = mở [{ $slot1 } Calendar]({ $slot2 })

journal.window.import.guide.ics.line18 = chọn { $slot1 }

journal.window.import.guide.ics.line19 = chọn { $slot1 }

journal.window.import.guide.ics.line20 = ở mục { $slot1 }, chọn lịch và chọn { $slot2 }

journal.window.import.guide.ics.line21 = nhấp liên kết { $slot1 } để tải xuống

journal.window.import.guide.ics.line22 = tải tệp { $slot1 } lên ở đây

journal.window.import.guide.ics.line3 = mở [{ $slot1 } Settings]({ $slot2 })

journal.window.import.guide.ics.line4 = nhấp { $slot1 }. thao tác này tải xuống tệp { $slot2 } chứa các tệp { $slot3 } cho từng lịch

journal.window.import.guide.ics.line5 = tải tệp { $slot1 } lên ở đây

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = mở ứng dụng { $slot1 } trên máy Mac của bạn

journal.window.import.guide.journal.archive.line1 = chuyển nhật ký

journal.window.import.guide.journal.archive.line3 = trên nhật ký bạn muốn chuyển, mở màn hình nhập.

journal.window.import.guide.journal.archive.line4 = chọn { $slot1 } và chọn { $slot2 }.

journal.window.import.guide.journal.archive.line5 = đưa tệp { $slot1 } đã tải xuống sang nhật ký này.

journal.window.import.guide.journal.archive.line6 = tải { $slot1 } lên ở đây, chọn { $slot2 } để kiểm tra những ngày có bên trong, rồi chọn { $slot3 } để gộp.

journal.window.import.guide.journal.archive.line8 = nếu nhật ký kia nằm trên máy khác, tải tệp { $slot1 } từ màn hình nhập của nhật ký đó trước, rồi tải lên ở đây.

journal.window.import.guide.journal.archive.v2.heading = gộp bản xuất từ nhật ký khác

journal.window.import.guide.journal.archive.v2.intro = việc gộp sẽ thêm dữ liệu vào nhật ký này và không thể hoàn tác.

journal.window.import.guide.journal.archive.v2.note = tệp .zip là bản sao có thể đọc được của nhật ký. gỡ tệp đó khỏi thư mục tải xuống sau khi gộp xong.

journal.window.import.guide.journal.archive.v2.step1 = trên nhật ký kia, mở mục xuất để chuẩn bị bản sao .zip đầy đủ.

journal.window.import.guide.journal.archive.v2.step2 = đưa tệp .zip đó sang máy tính này và tải lên bên dưới.

journal.window.import.guide.journal.archive.v2.step3 = chọn xem trước để kiểm tra nội dung bên trong, rồi xác nhận để gộp vào nhật ký này.

journal.window.import.guide.linkedin.also = bản nhập này cũng đưa các bài viết, giới thiệu, hồ sơ và các cuộc trò chuyện bạn đã viết vào.

journal.window.import.guide.linkedin.choose = chọn tệp nén dữ liệu lớn hơn rồi yêu cầu. các lựa chọn nhỏ hơn sẽ bỏ qua bài đăng, bình luận và cảm xúc của bạn.

journal.window.import.guide.linkedin.discard = nhật ký của bạn không giữ tệp { $slot1 } sau khi nhập. tệp bạn tải xuống có thể vẫn chứa tin nhắn và thông tin tài khoản của bạn, nên xóa tệp đó khi xong.

journal.window.import.guide.linkedin.download = tải tệp { $slot1 } xuống ngay sau email đó. liên kết sẽ ngừng hoạt động sau 72 giờ.

journal.window.import.guide.linkedin.left = bản nhập không đưa ảnh, video hoặc tệp gửi kèm trong tin nhắn vào.

journal.window.import.guide.linkedin.open = trên máy tính, mở cài đặt quyền riêng tư dữ liệu trên { $slot1 } và tìm tùy chọn lấy bản sao dữ liệu của bạn.

journal.window.import.guide.linkedin.wait = { $slot1 } có thể gửi một email trong vài phút và email thứ hai sau tối đa hai ngày. chờ email thứ hai vì email đó có đầy đủ dữ liệu.

journal.window.import.guide.mem.also = mỗi ghi chú vào đúng ngày bạn tạo trong { $slot1 }, cùng tên bộ sưu tập. ảnh của ghi chú vào cùng ngày. bản chép lời cuộc họp sẽ vào nếu nằm trong ghi chú hoặc trong tệp văn bản được ghi chú liên kết tới.

journal.window.import.guide.mem.choose = chọn "{ $slot1 }" rồi bắt đầu xuất.

journal.window.import.guide.mem.discard = nhật ký của bạn xóa bản sao tệp { $slot1 } sau khi nhập. giữ lại tệp bạn đã tải xuống. { $slot2 } đóng cửa vào ngày 15 tháng 1 năm 2027 và sau ngày đó bạn không thể xuất lại được.

journal.window.import.guide.mem.download = khi sẵn sàng, tải tệp { $slot1 } xuống và đưa vào nguyên vẹn. không giải nén.

journal.window.import.guide.mem.left = bản ghi âm, PDF và các tệp khác chưa đưa vào được. để giữ lại bản ghi âm, tạo bản xuất thứ hai có chọn bản ghi âm và giữ tệp { $slot1 } đó.

journal.window.import.guide.mem.open = trong { $slot1 } trên máy tính, mở cài đặt, chọn "{ $slot2 }", rồi "{ $slot3 }".

journal.window.import.guide.step.number = bước { $step_number }

journal.window.import.guide.strava.line1 = lấy tệp tải xuống { $slot1 } của bạn

journal.window.import.guide.strava.line10 = tệp tải xuống có thể lớn vì chứa cả ảnh và nhiều thứ khác. bản nhập này chỉ mở danh sách buổi tập bên trong, tức { $slot1 }. nếu không muốn tải lên phần còn lại, giải nén và chỉ tải lên tệp đó.

journal.window.import.guide.strava.line12 = trước khi bạn nhập

journal.window.import.guide.strava.line14 = các buổi tập này được giữ trong thư mục nhật ký của bạn nên sẽ đi cùng thư mục đó khi sao chép, và bản sao lưu được mã hóa cũng bao gồm nếu bạn dùng. tệp tải xuống { $slot1 } gốc không được giữ lại sau khi nhập.

journal.window.import.guide.strava.line3 = đăng nhập tại strava.com trên máy tính. { $slot1 } chỉ cho tải xuống trên trang web, không có trong ứng dụng

journal.window.import.guide.strava.line4 = di chuột lên tên của bạn ở góc trên bên phải và chọn { $slot1 }

journal.window.import.guide.strava.line5 = chọn { $slot1 }, rồi chọn { $slot2 } ở mục { $slot3 }

journal.window.import.guide.strava.line6 = chọn { $slot1 }

journal.window.import.guide.strava.line7 = { $slot1 } sẽ gửi email chứa liên kết cho bạn. việc này có thể mất vài giờ. tải tệp { $slot2 } xuống

journal.window.import.guide.strava.line8 = tải lên ở đây

journal.window.import.handoff.busy = ứng dụng vẫn đang thêm tệp. thử lại sau một lát.

journal.window.import.handoff.cancelled = chưa chọn tệp nào

journal.window.import.handoff.date = chọn ngày, hoặc để trống để nhật ký tự chọn.

journal.window.import.handoff.delivered = { $name } đã tới nhật ký của bạn

journal.window.import.handoff.device = từ { $device }

journal.window.import.handoff.health.expiry = xem lại bản xuất này trong vòng một giờ, trước khi nhật ký gỡ bản đang chờ.

journal.window.import.handoff.health.review = xem lại bản nhập Apple Health

journal.window.import.handoff.health.unavailable = không mở được bản xuất này. chọn lại để xem lại.

journal.window.import.handoff.notebook = tên sổ tay (không bắt buộc)

journal.window.import.handoff.origin.android = từ ứng dụng solstone cho android

journal.window.import.handoff.origin.browser = từ trình duyệt của bạn

journal.window.import.handoff.origin.cli = từ dòng lệnh

journal.window.import.handoff.origin.desktop = từ máy tính

journal.window.import.handoff.origin.ios = từ ứng dụng solstone cho iphone và ipad

journal.window.import.handoff.origin.linux = từ ứng dụng solstone cho linux

journal.window.import.handoff.origin.macos = từ ứng dụng solstone cho mac

journal.window.import.handoff.origin.mobile = từ thiết bị di động

journal.window.import.handoff.origin.windows = từ ứng dụng solstone cho windows

journal.window.import.handoff.refused = ứng dụng không thêm được tệp này. thử lại.

journal.window.import.handoff.sending = đang gửi { $name }

journal.window.import.handoff.waiting = đang chờ gửi { $name }

journal.window.import.history.archive.left.out =
    { $quantity ->
        *[other] đã bỏ qua { $count } tệp con
    }

journal.window.import.history.archive.processing =
    { $quantity ->
        *[other] { $count } đang chờ xử lý
    }

journal.window.import.history.archive.rejected =
    { $quantity ->
        *[other] đã từ chối { $count } phần
    }

journal.window.import.history.archive.remaining =
    { $quantity ->
        *[other] còn { $count } chưa lưu
    }

journal.window.import.history.archive.saved =
    { $quantity ->
        *[other] đã lưu { $count } phần
    }

journal.window.import.history.archive.unavailable =
    { $quantity ->
        *[other] { $count } không có sẵn
    }

journal.window.import.history.count.entries.unknown =
    { $import_quantity ->
        *[other] { $imports } lần nhập, chưa có số lượng.
    }

journal.window.import.history.count.imports =
    { $import_quantity ->
        *[other] { $imports } lần nhập
    }

journal.window.import.history.count.summary =
    { $import_quantity ->
        *[other] { $entry_quantity ->
            *[other] { $imports } lần nhập, { $entries } mục.
        }
    }

journal.window.import.history.label.added = đã thêm

journal.window.import.history.load.more.count =
    { $total_quantity ->
        *[other] { $shown_quantity ->
            *[other] tải thêm (đang hiện { $shown_count } trong { $total_count })
        }
    }

journal.window.import.history.stalled.import = bị đứng: không có cập nhật trong 10 phút. id bản nhập: { $import_id }.

journal.window.import.import.delete.copy.back.back = quay lại

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = dữ liệu cơ thể mà bản nhập này đưa vào

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = mục này đang được chuyển hoặc xóa hẳn rồi. tải lại sau một phút để kiểm tra.

journal.window.import.import.delete.copy.cancel.cancel = hủy

journal.window.import.import.delete.copy.delete.delete = xóa

journal.window.import.import.delete.copy.done.done = xong

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = bản nhập này chưa bị xóa hẳn vì vẫn đang nhập. thử lại khi xong.

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = bản nhập này chưa bị xóa hẳn. thử lại.

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = ngày bạn đã ẩn trên màn hình cơ thể vẫn tiếp tục ẩn khi bạn nhập hoặc đồng bộ lại.

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = bản nhập này chưa được chuyển vì vẫn đang nhập. thử lại khi xong.

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = bản nhập này có thể đã về lại nhật ký của bạn. tải lại để kiểm tra.

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = bản nhập này có thể đã bị xóa hẳn. tải lại để kiểm tra.

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = bản nhập này có thể đã vào thùng rác. tải lại để kiểm tra.

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = bản nhập này đã về lại nhật ký của bạn.

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = bản nhập này đang ở trong thùng rác. bạn có thể thử lại từ đó.

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = bản nhập này vẫn ở trong thùng rác. bạn có thể thử lại từ đó.

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = bản nhập này vẫn ở trong nhật ký của bạn.

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = các bản nhập này có thể đã về lại nhật ký của bạn. tải lại để kiểm tra.

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = các bản nhập này có thể đã bị xóa hẳn. tải lại để kiểm tra.

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = các bản nhập này có thể đã vào thùng rác. tải lại để kiểm tra.

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = các bản nhập này đã về lại nhật ký của bạn.

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = các bản nhập này vẫn ở trong thùng rác. bạn có thể thử lại từ đó.

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = mọi đoạn từ bản nhập này đang nằm riêng trong thùng rác sẽ bị xóa hẳn cùng lúc.

journal.window.import.import.delete.copy.opentrash.open.trash = mở thùng rác

journal.window.import.import.delete.copy.originals.go.many = tệp phương tiện gốc trong thùng rác của các đoạn thuộc các bản nhập này sẽ bị xóa hẳn cùng lúc.

journal.window.import.import.delete.copy.originals.go.one = tệp phương tiện gốc trong thùng rác của các đoạn thuộc bản nhập này sẽ bị xóa hẳn cùng lúc.

journal.window.import.import.delete.copy.originals.stay.many = các bản gốc bị hỏng của các đoạn thuộc các bản nhập này vẫn ở trong thùng rác đến ngày xóa hẳn. sau khi xóa hẳn các bản nhập đó, bạn không thể lấy lại các bản gốc này.

journal.window.import.import.delete.copy.originals.stay.one = các bản gốc bị hỏng của các đoạn thuộc bản nhập này vẫn ở trong thùng rác đến ngày xóa hẳn. sau khi xóa hẳn bản nhập này, bạn không thể lấy lại các bản gốc đó.

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = mọi tệp gốc mà bản nhập này đã giữ

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = bản nhập này chưa được chuyển. thử lại.

journal.window.import.import.delete.copy.recover.recover = lấy lại

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = dòng của bản nhập này trong lịch sử nhập

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = các đoạn mà bản nhập này đưa vào

journal.window.import.import.delete.copy.select.select = chọn

journal.window.import.import.delete.copy.selectall.select.all = chọn tất cả

journal.window.import.import.delete.copy.shared.note = bản nhập này được giữ lại vì bản ghi trong nhật ký cho mục lúc { $time } của { $day } bị hỏng. mục đó dùng chung với một bản nhập khác nên có thể là bản sao duy nhất còn lại. xóa mục đó trên màn hình ký ức rồi thử lại.

journal.window.import.import.delete.copy.title.couldn.t.erase.those = không xóa hẳn được các mục đó

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = không chuyển được mục đó vào thùng rác

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = không chuyển được các mục đó vào thùng rác

journal.window.import.import.delete.copy.title.couldn.t.recover.those = không lấy lại được các mục đó

journal.window.import.import.delete.copy.title.moved.to.the.trash = đã chuyển vào thùng rác

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = nhật ký của bạn không phản hồi

journal.window.import.import.delete.copy.waits.erase = bản nhập này chưa bị xóa hẳn vì một bản nhập hoặc thao tác xóa khác đang chạy. thử lại khi xong.

journal.window.import.import.delete.copy.waits.move = bản nhập này chưa được chuyển vì một bản nhập hoặc thao tác xóa khác đang chạy. thử lại khi xong.

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = các buổi tập mà bản nhập này đưa vào

journal.window.import.import.source.names.audio.archive.audio.archive = kho âm thanh cũ

journal.window.import.import.source.names.audio.audio.folder = thư mục âm thanh

journal.window.import.import.source.names.document.document = tài liệu

journal.window.import.import.source.names.ics.calendar = lịch

journal.window.import.import.source.names.image.image = hình ảnh

journal.window.import.import.source.names.journal.archive.journal = nhật ký

journal.window.import.import.source.names.quick.quick.import = nhập nhanh

journal.window.import.import.source.names.recording.meeting.audio = âm thanh cuộc họp

journal.window.import.import.source.names.text.text = văn bản

journal.window.import.import.view.choose.the.time.zone.in.the = chọn múi giờ trong tên tệp bản ghi âm, hoặc nhập tên tệp kê khai.

journal.window.import.import.view.could.not.read.the.archive.size = không đọc được dung lượng tệp nén

journal.window.import.import.view.could.not.read.the.import.size = không đọc được dung lượng bản nhập

journal.window.import.import.view.import.failed = không nhập được

journal.window.import.import.view.import.status.unavailable = trạng thái bản nhập không có sẵn

journal.window.import.import.view.import.unconfirmed = bản nhập chưa được xác nhận

journal.window.import.import.view.nothing.new = không có gì mới

journal.window.import.import.view.path.not.found = không tìm thấy đường dẫn

journal.window.import.import.view.please.enter.the.path.to.your = nhập đường dẫn đến thư mục của bạn.

journal.window.import.import.view.please.select.a.file.to.import = chọn tệp để nhập.

journal.window.import.import.view.recordings.saved = đã lưu bản nhập

journal.window.import.import.view.recordings.saved.processing.continues = đã lưu các bản ghi âm; quá trình xử lý vẫn tiếp tục

journal.window.import.import.view.validation.failed = kiểm tra hợp lệ không đạt

journal.window.import.journal.archive.confirm.action = gộp vào nhật ký

journal.window.import.journal.archive.confirm.body.days =
    { $days_quantity ->
        *[other] thêm { $days } ngày, cùng những người, khía cạnh và các lần nhập vào nhật ký này. lần gộp này không thể hoàn tác hoặc gỡ như một lần nhập riêng lẻ. cài đặt, kết nối và bản sao lưu của nhật ký này vẫn giữ nguyên.
    }

journal.window.import.journal.archive.confirm.body.generic = thêm các ngày, những người, khía cạnh và các lần nhập vào nhật ký này. lần gộp này không thể hoàn tác hoặc gỡ như một lần nhập riêng lẻ. cài đặt, kết nối và bản sao lưu của nhật ký này vẫn giữ nguyên.

journal.window.import.journal.archive.confirm.cancel = giữ riêng

journal.window.import.journal.archive.confirm.title = gộp bản xuất này vào nhật ký của bạn?

journal.window.import.journal.archive.start.merge = bắt đầu gộp

journal.window.import.keep.description = đưa ghi chú, danh sách kiểm tra, tệp đính kèm Google Keep và blog Blogger từ bản xuất Google Takeout vào

journal.window.import.keep.guide = trong Google Takeout, chọn Keep, Blogger hoặc cả hai rồi xuất dưới dạng tệp ZIP. chọn tệp ZIP ở đây để xem lại những gì sẽ đưa vào. với ghi chú Keep, bạn cũng có thể chọn có giữ bản sao tệp đính kèm hay không.

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = chọn tệp ZIP Google Takeout của bạn

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.leave.file.question = tệp bạn chọn chưa được nhập. nếu rời đi bây giờ, bạn sẽ cần chọn lại tệp đó. vẫn rời đi?

journal.window.import.link.label.back.to.imports = ← quay lại các bản nhập

journal.window.import.link.label.back.to.sources = ← quay lại nguồn

journal.window.import.link.label.browse.by.kind = xem theo loại

journal.window.import.link.label.browse.what.was.imported = xem những gì đã nhập →

journal.window.import.link.label.choose.a.source = chọn nguồn →

journal.window.import.link.label.download.this.journal = tải xuống nhật ký này

journal.window.import.link.label.import.another.source = nhập nguồn khác

journal.window.import.link.label.open.export = mở trang xuất

journal.window.import.link.label.see.it.in.the.body.app = xem trong màn hình cơ thể →

journal.window.import.link.label.see.when.your.devices.last.added.something = xem các thiết bị thêm dữ liệu lần cuối khi nào →

journal.window.import.link.label.view.import.details = xem chi tiết bản nhập

journal.window.import.link.label.view.imported.content = xem nội dung đã nhập

journal.window.import.option.label.all.months = mọi tháng

journal.window.import.option.label.all.sources = mọi nguồn

journal.window.import.option.label.choose.a.time.zone = chọn múi giờ

journal.window.import.owner.desc.import.from.any.source.above = nhập từ bất kỳ nguồn nào ở trên.

journal.window.import.owner.heading.couldn.t.load.your.import.history = không tải được lịch sử nhập của bạn

journal.window.import.owner.heading.no.imports.match.this.filter = không có bản nhập nào khớp bộ lọc này

journal.window.import.owner.heading.no.imports.yet = chưa có bản nhập nào

journal.window.import.owner.message.check.your.import.history.before.trying = kiểm tra lịch sử nhập của bạn trước khi thử lại.

journal.window.import.owner.title.upload.interrupted = lượt tải lên bị gián đoạn

journal.window.import.ox.detail.add.zip.adding = đang thêm ảnh từ tệp { $slot1 } đó…

journal.window.import.ox.detail.add.zip.button = thêm tệp { $slot1 } khác

journal.window.import.ox.detail.add.zip.done = bạn đã thêm một tệp { $slot1 } ảnh vào bản nhập này.

journal.window.import.ox.detail.add.zip.hint = { $slot2 } có thể tách một bản xuất thành nhiều tệp { $slot1 }. thêm các tệp chỉ có ảnh và video vào đây trước khi bắt đầu nhập.

journal.window.import.ox.detail.back.to.imports = quay lại các bản nhập

journal.window.import.ox.detail.checking = đang kiểm tra nội dung trong { $name }…

journal.window.import.ox.detail.context.hint = ghi chú ngắn về nội dung này để dễ tìm lại sau

journal.window.import.ox.detail.context.label = ngữ cảnh (không bắt buộc)

journal.window.import.ox.detail.discard.body = thao tác này gỡ tệp chưa bắt đầu khỏi nhật ký của bạn. chưa có gì được nhập.

journal.window.import.ox.detail.discard.button = bỏ bản đang chờ

journal.window.import.ox.detail.discard.cancel = hủy

journal.window.import.ox.detail.discard.confirm = bỏ

journal.window.import.ox.detail.discard.title = bỏ bản đang chờ này?

journal.window.import.ox.detail.document.choice = tệp này không phải bản xuất mà nhật ký của bạn nhận ra. bạn vẫn có thể đưa tệp vào làm tài liệu để đọc và tìm kiếm.

journal.window.import.ox.detail.expired.badge = đã hết hạn

journal.window.import.ox.detail.expired.body = bản đang chờ này đã được gỡ sau một giờ không bắt đầu.

journal.window.import.ox.detail.expired.recovery = nếu bạn thêm tệp từ ứng dụng solstone, mở mục nhập ở đó để gửi lại, hoặc quay lại các bản nhập để chọn lại tệp.

journal.window.import.ox.detail.expiry.note = nếu bạn rời đi mà chưa bắt đầu, nhật ký sẽ gỡ bản đang chờ sau một giờ.

journal.window.import.ox.detail.facet.label = xếp các mục này vào khía cạnh nào?

journal.window.import.ox.detail.found.heading = những gì nhật ký tìm thấy

journal.window.import.ox.detail.keep.originals.hint = áp dụng cho bản nhập này và các bản nhập cùng loại sau này. khi tắt, bản đã tải lên sẽ được gỡ khỏi nhật ký của bạn sau khi đọc xong; các bản nhập trước đó vẫn giữ nguyên.

journal.window.import.ox.detail.no.facet = không có khía cạnh

journal.window.import.ox.detail.nothing.new = không có gì mới để đưa vào từ tệp này.

journal.window.import.ox.detail.space.available = cần khoảng { $need } · còn trống { $free } ở nơi giữ nhật ký của bạn

journal.window.import.ox.detail.space.insufficient = không đủ dung lượng trống ở nơi giữ nhật ký của bạn để đưa tệp này vào. giải phóng dung lượng ở đó rồi thử lại.

journal.window.import.ox.detail.try.preview.again = thử xem trước lại

journal.window.import.ox.discard.already.started = bản nhập đã bắt đầu hoặc đã xử lý

journal.window.import.ox.discard.import.active = bản nhập hiện đang chạy

journal.window.import.ox.discard.import.locked = bản nhập đang bị khóa

journal.window.import.ox.discard.journal.busy = nhật ký đang bận

journal.window.import.ox.discard.metadata.unverified = không xác minh được siêu dữ liệu bản nhập

journal.window.import.ox.discard.not.waiting = bản nhập không còn ở trạng thái chờ bắt đầu

journal.window.import.ox.history.review.link = xem lại và xác nhận

journal.window.import.ox.status.ready.to.review = sẵn sàng để xem lại

journal.window.import.ox.tray.attention.badge = cần bạn xem

journal.window.import.ox.tray.attention.remove = mở mục nhập trong ứng dụng solstone để gỡ.

journal.window.import.ox.tray.attention.retryable = mở mục nhập trong ứng dụng solstone để thử lại hoặc gỡ.

journal.window.import.ox.tray.completed.summary = đã hoàn tất · { $summary }

journal.window.import.ox.tray.heading = từ thiết bị này

journal.window.import.ox.tray.in.journal = trong nhật ký của bạn

journal.window.import.ox.tray.in.journal.stage = trong nhật ký của bạn · { $stage }

journal.window.import.ox.tray.review.action = xem lại và xác nhận

journal.window.import.ox.tray.review.detail = đã lưu trong nhật ký của bạn. xem trước và xác nhận để bắt đầu.

journal.window.import.ox.tray.review.heading = đang chờ bạn xem lại

journal.window.import.ox.tray.sending.device = đang gửi từ { $device } của bạn…

journal.window.import.ox.tray.sending.generic = đang gửi đến nhật ký của bạn…

journal.window.import.ox.tray.view.import = xem bản nhập

journal.window.import.ox.tray.waiting = đang chờ trong ứng dụng solstone

journal.window.import.preview.apple.daily.totals =
    { $quantity ->
        *[other] { $count } tổng trong ngày
    }

journal.window.import.preview.apple.daily.totals.label =
    { $quantity ->
        *[other] tổng trong ngày
    }

journal.window.import.preview.apple.left.out =
    { $quantity ->
        *[other] bỏ qua { $count } loại khác, được nêu tên trong bản tóm tắt
    }

journal.window.import.preview.apple.logged =
    { $quantity ->
        *[other] { $count } mục đã tự ghi nhận
    }

journal.window.import.preview.apple.logged.label =
    { $quantity ->
        *[other] mục đã tự ghi nhận
    }

journal.window.import.preview.apple.mindful =
    { $quantity ->
        *[other] { $count } phiên chú tâm
    }

journal.window.import.preview.apple.mindful.label =
    { $quantity ->
        *[other] phiên chú tâm
    }

journal.window.import.preview.apple.move.listed =
    { $quantity ->
        *[other] nếu chọn có, tối đa { $count } bản ghi đã có trên màn hình hoạt động có thể chuyển sang khía cạnh của lần nhập này
    }

journal.window.import.preview.apple.nights =
    { $quantity ->
        *[other] { $count } đêm được ghép từ các giai đoạn ngủ
    }

journal.window.import.preview.apple.nights.label =
    { $quantity ->
        *[other] đêm được ghép từ các giai đoạn ngủ
    }

journal.window.import.preview.apple.readings =
    { $quantity ->
        *[other] { $count } số đo
    }

journal.window.import.preview.apple.readings.label =
    { $quantity ->
        *[other] số đo
    }

journal.window.import.preview.apple.workouts =
    { $quantity ->
        *[other] { $count } buổi tập
    }

journal.window.import.preview.apple.workouts.label =
    { $quantity ->
        *[other] buổi tập
    }

journal.window.import.preview.archive.days =
    { $quantity ->
        *[other] { $count } ngày
    }

journal.window.import.preview.archive.left.out =
    { $quantity ->
        *[other] đã bỏ qua { $count }
    }

journal.window.import.preview.archive.recording.bytes =
    { $quantity ->
        *[other] { $count } byte bản ghi âm
    }

journal.window.import.preview.archive.saved =
    { $quantity ->
        *[other] đã lưu sẵn { $count } phần âm thanh
    }

journal.window.import.preview.archive.source.files =
    { $quantity ->
        *[other] { $count } tệp nguồn
    }

journal.window.import.preview.date.range = { $first_date } đến { $last_date }

journal.window.import.preview.skipped =
    { $quantity ->
        *[other] đã bỏ qua { $count }
    }

journal.window.import.preview.storage.available = cần trống khoảng { $needed }, hiện còn trống { $free }

journal.window.import.preview.workouts.move.listed =
    { $quantity ->
        *[other] { $count } buổi tập đã có trên màn hình hoạt động sẽ chuyển từ { $sources } sang khía cạnh của lần nhập này
    }

journal.window.import.progress.archive.left.out =
    { $quantity ->
        *[other] đã bỏ qua { $count }
    }

journal.window.import.progress.archive.processed =
    { $quantity ->
        *[other] đã xử lý { $count }
    }

journal.window.import.progress.archive.processing =
    { $quantity ->
        *[other] { $count } đang chờ xử lý
    }

journal.window.import.progress.archive.remaining =
    { $quantity ->
        *[other] còn { $count } chưa lưu
    }

journal.window.import.progress.archive.saved =
    { $quantity ->
        *[other] đã lưu { $count } phần âm thanh
    }

journal.window.import.progress.body.days = ngày { $days_done } trong { $days_total }

journal.window.import.progress.completed.pages =
    { $quantity ->
        *[other] đã trích xuất một phần ({ $count } trang không có sẵn)
    }

journal.window.import.progress.completed.time = mất { $elapsed_time }

journal.window.import.progress.count.entities =
    { $quantity ->
        *[other] { $count } thực thể
    }

journal.window.import.progress.count.entities.found =
    { $quantity ->
        *[other] tìm thấy { $count } thực thể
    }

journal.window.import.progress.count.entries =
    { $quantity ->
        *[other] { $count } mục
    }

journal.window.import.progress.date.end = đến { $last_date }

journal.window.import.progress.date.start = từ { $first_date }

journal.window.import.progress.items.ratio =
    { $total_quantity ->
        *[other] { $processed }/{ $total } mục
    }

journal.window.import.progress.reading.source = đang đọc { $source }…

journal.window.import.progress.repeat.document = nhập tài liệu khác

journal.window.import.progress.repeat.image = nhập hình ảnh khác

journal.window.import.progress.stage.saving = đang lưu…

journal.window.import.progress.thinking.held =
    { $quantity ->
        *[other] { $count } đang chờ xem lại · { $health_link_start }xem trong mục trạng thái{ $health_link_end }
    }

journal.window.import.progress.thinking.held.status =
    { $quantity ->
        *[other] { $count } đang chờ xem lại · { $health_link_start }xem trong mục trạng thái{ $health_link_end }
    }

journal.window.import.progress.thinking.ready =
    { $total_quantity ->
        *[other] { $ready } trong { $total } đoạn sẵn sàng để tìm
    }

journal.window.import.progress.thinking.unreadable =
    { $quantity ->
        *[other] không kiểm tra được { $count } đoạn
    }

journal.window.import.progress.thinking.waiting =
    { $quantity ->
        *[other] { $count } đang chờ
    }

journal.window.import.progress.time.elapsed = đã chạy { $elapsed_time }

journal.window.import.progress.time.hours.minutes = { $hours } giờ { $minutes } phút

journal.window.import.progress.time.minutes.seconds = { $minutes } phút { $seconds } giây

journal.window.import.progress.time.seconds = { $seconds } giây

journal.window.import.progress.time.stage.total = { $stage_time } (tổng cộng { $total_time })

journal.window.import.removal.date.added = đã thêm { $day }

journal.window.import.removal.date.imported = đã nhập { $day }

journal.window.import.removal.items.body.day = dữ liệu cơ thể của { $day }

journal.window.import.removal.items.body.span = dữ liệu cơ thể từ { $first_day } đến { $last_day }

journal.window.import.removal.items.originals =
    { $quantity ->
        *[other] { $original_count } tệp gốc đã giữ
    }

journal.window.import.removal.items.segment.day =
    { $quantity ->
        *[other] { $segment_count } đoạn của { $day }
    }

journal.window.import.removal.items.segment.span =
    { $quantity ->
        *[other] { $segment_count } đoạn từ { $first_day } đến { $last_day }
    }

journal.window.import.removal.items.workout.day =
    { $quantity ->
        *[other] { $workout_count } buổi tập của { $day }
    }

journal.window.import.removal.items.workout.span =
    { $quantity ->
        *[other] { $workout_count } buổi tập từ { $first_day } đến { $last_day }
    }

journal.window.import.removal.receipt.erase.when.many =
    { $when ->
        [today] sẽ bị xóa hẳn hôm nay nếu bạn không lấy lại.
        [tomorrow] sẽ bị xóa hẳn ngày mai nếu bạn không lấy lại.
       *[date] sẽ bị xóa hẳn vào { $erase_day } nếu bạn không lấy lại.
    }

journal.window.import.removal.receipt.erase.when.one =
    { $when ->
        [today] sẽ bị xóa hẳn hôm nay nếu bạn không lấy lại.
        [tomorrow] sẽ bị xóa hẳn ngày mai nếu bạn không lấy lại.
       *[date] sẽ bị xóa hẳn vào { $erase_day } nếu bạn không lấy lại.
    }

journal.window.import.removal.receipt.erased.import = đã xóa hẳn bản nhập khỏi nhật ký của bạn

journal.window.import.removal.receipt.erased.imports =
    { $quantity ->
        *[other] đã xóa hẳn { $import_count } bản nhập khỏi nhật ký của bạn
    }

journal.window.import.removal.receipt.gone.more =
    { $quantity ->
        *[other] { $no_longer_listed } mục nữa không còn trong danh sách.
    }

journal.window.import.removal.receipt.import.erase.failed = không xóa hẳn được bản nhập đó

journal.window.import.removal.receipt.import.recover.failed = không lấy lại được bản nhập đó

journal.window.import.removal.receipt.marked =
    { $quantity ->
        *[other] không chuyển được { $marked_count } mục và đã đánh dấu bên dưới.
    }

journal.window.import.removal.receipt.moved.imports =
    { $quantity ->
        *[other] đã chuyển { $import_count } bản nhập vào thùng rác
    }

journal.window.import.removal.receipt.none.erased.note =
    { $quantity ->
        *[other] tìm bên dưới hoặc trong thùng rác.
    }

journal.window.import.removal.receipt.none.gone =
    { $quantity ->
        *[other] không còn trong danh sách ở đây.
    }

journal.window.import.removal.receipt.none.still =
    { $quantity ->
        *[other] { $still_listed } mục vẫn còn trong nhật ký của bạn, đã đánh dấu bên dưới.
    }

journal.window.import.removal.receipt.others.gone =
    { $quantity ->
        *[other] phần còn lại không còn trong danh sách ở đây.
    }

journal.window.import.removal.receipt.part.erased.note =
    { $quantity ->
        *[other] phần còn lại chưa bị xóa hẳn. tìm bên dưới hoặc trong thùng rác.
    }

journal.window.import.removal.receipt.part.recovered.note =
    { $quantity ->
        *[other] phần còn lại vẫn ở trong thùng rác. bạn có thể thử lại từ đó.
    }

journal.window.import.removal.receipt.partial.erase =
    { $quantity ->
        *[other] { $completed_quantity ->
            *[other] đã xóa hẳn { $completed_count } trong { $import_count }
        }
    }

journal.window.import.removal.receipt.partial.move =
    { $quantity ->
        *[other] { $completed_quantity ->
            *[other] đã chuyển { $completed_count } trong { $import_count } vào thùng rác
        }
    }

journal.window.import.removal.receipt.partial.recover =
    { $quantity ->
        *[other] { $completed_quantity ->
            *[other] đã lấy lại { $completed_count } trong { $import_count }
        }
    }

journal.window.import.removal.receipt.recovered.import = đã lấy lại bản nhập

journal.window.import.removal.receipt.recovered.imports =
    { $quantity ->
        *[other] đã lấy lại { $import_count } bản nhập
    }

journal.window.import.removal.receipt.still =
    { $quantity ->
        *[other] không chuyển được { $still_listed } mục nên vẫn còn trong nhật ký của bạn, đã đánh dấu bên dưới.
    }

journal.window.import.removal.shared.erase =
    { $quantity ->
        *[other] có { $shared_days } ngày mà một phần dữ liệu từ bản nhập này vẫn ở lại và không bị xóa hẳn, vì một bản nhập trước trong nhật ký của bạn đã đưa dữ liệu đó vào trước. phần đó sẽ đi cùng bản nhập trước.
    }

journal.window.import.removal.shared.move =
    { $quantity ->
        *[other] có { $shared_days } ngày mà một phần dữ liệu từ bản nhập này vẫn ở lại, vì một bản nhập trước trong nhật ký của bạn đã đưa dữ liệu đó vào trước. phần đó sẽ đi cùng bản nhập trước.
    }

journal.window.import.removal.waiting.many.imports =
    { $quantity ->
        *[other] { $waiting_segments } đoạn từ các bản nhập này đang nằm riêng trong thùng rác sẽ bị xóa hẳn cùng lúc.
    }

journal.window.import.removal.waiting.one.import =
    { $quantity ->
        *[other] { $waiting_segments } đoạn từ bản nhập này đang nằm riêng trong thùng rác sẽ bị xóa hẳn cùng lúc.
    }

journal.window.import.response.apple.insufficient.space = bản nhập này cần trống khoảng{ $slot1 }{ $need }{ $slot2 }, nhưng ổ đĩa này chỉ còn trống{ $slot3 }{ $free }{ $slot4 }theo báo cáo của hệ thống. giải phóng khoảng{ $slot5 }{ $difference }, rồi bắt đầu lại.

journal.window.import.response.apple.journal.heic.skipped =
    { $quantity ->
        *[other] đã bỏ qua { $count } ảnh HEIC. nhập thư mục qua ứng dụng solstone trên iphone, ipad hoặc mac của bạn để đưa ảnh HEIC vào.
    }

journal.window.import.response.error.a.required.field.is.missing = thiếu một trường bắt buộc.

journal.window.import.response.error.add.already.there = các ảnh trong tệp { $slot1 } đó đã được thêm rồi.

journal.window.import.response.error.add.encrypted.chats = tệp { $slot1 } đó là tệp tải xuống riêng của các cuộc trò chuyện được mã hóa, hiện chưa đưa vào được.

journal.window.import.response.error.add.holds.records = tệp { $slot1 } đó chứa bài đăng, cuộc trò chuyện hoặc hoạt động khác nên phải là một bản nhập riêng. mọi ảnh bên trong đi kèm bản nhập này đều không thêm được.

journal.window.import.response.error.add.no.space = không đủ dung lượng trống trên máy tính chạy nhật ký để thêm tệp { $slot1 } đó. giải phóng dung lượng rồi thêm lại.

journal.window.import.response.error.add.none.wanted = không có ảnh nào trong tệp { $slot1 } đó khớp với các bài đăng và cuộc trò chuyện bạn đã chọn đưa vào.

journal.window.import.response.error.add.not.waiting = tệp { $slot1 } đó chưa được thêm vì bản nhập này đã bắt đầu, đã bỏ hoặc đã thay đổi ở nơi khác. quay lại các bản nhập để xem trạng thái hiện tại.

journal.window.import.response.error.add.several.folders = tệp { $slot1 } đó chứa nhiều hơn một tệp tải xuống nên chưa thêm gì. thêm từng tệp { $slot1 } đúng như { $slot2 } đã xuất cho bạn.

journal.window.import.response.error.add.too.large = nếu thêm tệp { $slot1 } đó, bản nhập này sẽ quá lớn. chọn khoảng ngày ngắn hơn ở đây rồi thêm lại { $slot1 }, hoặc bắt đầu với những gì đang có.

journal.window.import.response.error.add.unreadable = không đọc được tệp { $slot1 } đó hoặc các ảnh cần dùng bên trong. tải xuống lại rồi thêm vào đây.

journal.window.import.response.error.could.not.read.progress = không đọc được tiến độ nhập

journal.window.import.response.error.one.of.those.values.couldn.t = không dùng được một trong các giá trị đó.

journal.window.import.response.error.something.changed.so.choose.the.source = có thay đổi nên hãy chọn lại nguồn.

journal.window.import.response.error.that.action.isn.t.available.in = thao tác đó không dùng được ở trạng thái hiện tại.

journal.window.import.response.error.that.archive.couldn.t.be.previewed = không xem trước được tệp nén đó.

journal.window.import.response.error.that.delete.couldn.t.be.read = không đọc được yêu cầu xóa đó nên chưa có gì bị xóa.

journal.window.import.response.error.that.file.is.too.large.to = tệp đó quá lớn để đưa vào.

journal.window.import.response.error.that.file.isn.t.available = tệp đó không có sẵn.

journal.window.import.response.error.that.import.couldn.t.be.moved = không chuyển được bản nhập đó nên chưa có gì bị xóa.

journal.window.import.response.error.that.import.couldn.t.be.started = không bắt đầu được bản nhập đó vì bản nhập đã tồn tại.

journal.window.import.response.error.that.import.isn.t.in.your = bản nhập đó không có trong nhật ký của bạn.

journal.window.import.response.error.that.import.metadata.couldn.t.be = không cập nhật được siêu dữ liệu của bản nhập đó.

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = không đọc được siêu dữ liệu của bản nhập đó.

journal.window.import.response.error.that.imported.content.couldn.t.be = không đọc được nội dung đã nhập đó.

journal.window.import.response.error.the.import.could.not.be.prepared = không chuẩn bị được bản nhập.

journal.window.import.response.error.there.are.no.files.to.bring = không có tệp nào để đưa vào.

journal.window.import.response.error.there.is.nothing.new.in.this = không có gì mới trong nguồn này để nhập.

journal.window.import.response.error.there.s.nothing.to.browse.for = không có nội dung nào để xem cho bản nhập này.

journal.window.import.response.error.this.export.is.over.gb.in = bản xuất này lớn hơn 2 { $slot1 }. trong { $slot2 }, xuất lại thành nhiều phần nhỏ hơn.

journal.window.import.response.error.this.import.can.t.be.deleted = không xóa được bản nhập này ở đây.

journal.window.import.response.error.this.import.has.already.started = bản nhập này đã bắt đầu rồi.

journal.window.import.response.error.this.import.or.its.source.wasn = không tìm thấy bản nhập này hoặc nguồn của bản nhập đó. chọn lại nguồn.

journal.window.import.response.error.this.import.s.source.or.date = nguồn hoặc ngày của bản nhập này không hợp lệ.

journal.window.import.response.error.this.journal.couldn.t.be.exported = không xuất được nhật ký này.

journal.window.import.response.error.this.looks.like.a.strava.download = tệp này trông giống tệp tải xuống { $slot1 } nên nhật ký không giữ lại. dùng thẻ { $slot2 } để chỉ đọc các buổi tập của bạn.

journal.window.import.response.error.your.journal.can.t.open.heic = nhật ký của bạn không mở trực tiếp được ảnh { $slot1 } hoặc { $slot2 }. thêm qua ứng dụng solstone trên điện thoại hoặc máy tính, hoặc chuyển đổi sang { $slot3 } trước.

journal.window.import.response.error.your.journal.couldn.t.finish.that = nhật ký của bạn chưa xóa xong. tải lại để kiểm tra.

journal.window.import.response.error.your.journal.couldn.t.move.that = nhật ký của bạn không chuyển được mục đó vào thùng rác nên chưa có gì bị xóa.

journal.window.import.response.error.your.journal.s.background.service.isn = dịch vụ chạy nền của nhật ký chưa chạy. khởi động rồi thử lại.

journal.window.import.response.evernote.count.attachment =
    { $quantity ->
        *[other] { $count } tệp đính kèm
    }

journal.window.import.response.evernote.count.note =
    { $quantity ->
        *[other] { $count } ghi chú
    }

journal.window.import.response.evernote.empty = bản xuất này không có ghi chú nào.

journal.window.import.response.evernote.ended.empty = bản xuất này kết thúc sớm. 0 ghi chú được đưa vào.

journal.window.import.response.evernote.finish.already.in.journal = các ghi chú này đã có trong nhật ký của bạn.

journal.window.import.response.evernote.finish.attachments =
    { $quantity ->
        *[other] có { $count } tệp đính kèm đi cùng.
    }

journal.window.import.response.evernote.finish.attachments.single.note =
    { $quantity ->
        *[other] có { $count } tệp đính kèm đi cùng.
    }

journal.window.import.response.evernote.finish.brought.in =
    { $quantity ->
        *[other] đã đưa vào { $count } ghi chú.
    }

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed =
    { $quantity ->
        *[other] đã đưa thay đổi vào { $count } ghi chú đã có ở đây.
    }

journal.window.import.response.evernote.finish.dated.after.today =
    { $quantity ->
        *[other] { $count } ghi chú có ngày sau hôm nay nên đã bị bỏ qua.
    }

journal.window.import.response.evernote.finish.ended.early =
    { $quantity ->
        *[other] bản xuất này kết thúc sớm. đã đưa vào { $count } ghi chú.
    }

journal.window.import.response.evernote.finish.no.date =
    { $quantity ->
        *[other] { $count } ghi chú không có ngày nên đã bị bỏ qua.
    }

journal.window.import.response.evernote.notebook = các ghi chú có cùng tên này được giữ cùng nhau.

journal.window.import.response.evernote.preview.dated = { $notes }, từ { $first } đến { $last }. { $attachments }.

journal.window.import.response.evernote.preview.encrypted =
    { $quantity ->
        *[other] { $count } ghi chú có một phần được mã hóa; phần đó sẽ bị bỏ qua.
    }

journal.window.import.response.evernote.preview.undated = { $notes }. { $attachments }.

journal.window.import.response.evernote.type = tệp này không phải bản xuất { $slot1 }.

journal.window.import.response.originals.read = không tải được lựa chọn này.

journal.window.import.response.originals.unknown.source = nguồn nhập không rõ

journal.window.import.response.originals.write = không lưu được lựa chọn này. thử lại.

journal.window.import.response.preview.apple.go.ahead = cần có sự đồng ý của bạn để lưu bản xuất { $slot1 }, nên chưa đưa gì từ bản xuất này vào.{ $slot2 }{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = bản ghi { $slot1 }

journal.window.import.response.preview.archive.other.files = tệp khác trong tệp nén

journal.window.import.response.preview.embedded.body = bản xuất { $slot1 } và dữ liệu { $slot2 } do nhật ký trên máy tính đưa vào, nên chưa đưa gì vào.

journal.window.import.response.preview.force.day = lưu ý: tệp này có ngày{ $slot1 }{ $fileday }, còn một bản nhập trước dùng{ $slot2 }{ $previous }. bản nhập { $slot3 } này sẽ dùng{ $slot4 }{ $planned }. các đoạn hiện có không bị di chuyển.{ $slot5 }

journal.window.import.response.removal.set.failed = nhật ký của bạn không chuyển được bản nhập vào thùng rác.

journal.window.import.response.removal.set.held = { $reason }.

journal.window.import.response.removal.set.not.allowed = không xóa được bản nhập này ở đây.

journal.window.import.response.removal.set.unreadable = không đọc được một phần của bản nhập này nên chưa có gì bị xóa

journal.window.import.scope.audio.video = âm thanh hoặc video

journal.window.import.scope.blog.export = bản xuất blog

journal.window.import.scope.calendar.file = tệp lịch

journal.window.import.scope.desktop.export.zip = bản xuất ZIP · nên dùng máy tính

journal.window.import.scope.document.file = tài liệu

journal.window.import.scope.export.csv = bản xuất CSV

journal.window.import.scope.export.zip = bản xuất ZIP

journal.window.import.scope.export.zip.csv = bản xuất ZIP hoặc CSV

journal.window.import.scope.export.zip.json = bản xuất ZIP hoặc JSON

journal.window.import.scope.image.file = hình ảnh

journal.window.import.scope.local.folder = thư mục trên máy

journal.window.import.scope.notebook.file = tệp sổ tay

journal.window.import.scope.paste.text = văn bản đã dán

journal.window.import.section.heading.confirm.import.details = xác nhận chi tiết bản nhập

journal.window.import.section.heading.import.history = lịch sử nhập

journal.window.import.section.heading.quick.import = nhập nhanh

journal.window.import.section.heading.sync.sources = nguồn đồng bộ

journal.window.import.selection.additional =
    { $quantity ->
        *[other] và { $additional_count } mục khác
    }

journal.window.import.selection.count =
    { $quantity ->
        *[other] đã chọn { $selected_count }
    }

journal.window.import.selection.file.name = chọn { $file_name }

journal.window.import.source.apple.health.description = nhập các buổi tập, giấc ngủ và số đo từ bản xuất { $slot1 }

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = tải lên export.zip từ ứng dụng Sức khỏe trên iphone của bạn

journal.window.import.source.apple.journal.description = đưa các mục, ảnh và bản ghi âm giọng nói từ bản xuất { $slot1 } vào

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = tải lên { $slot1 } từ iphone, ipad hoặc mac của bạn

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = đưa các bản ghi âm { $slot1 } vào kèm thời điểm ghi âm gốc

journal.window.import.source.audio.archive.name = kho âm thanh cũ

journal.window.import.source.audio.archive.upload.prompt = dán đường dẫn đầy đủ đến thư mục bản ghi âm của bạn

journal.window.import.source.blog.description = đưa bài đăng và bình luận từ một blog cũ vào nhật ký của bạn

journal.window.import.source.blog.name = blog cũ

journal.window.import.source.blog.upload.prompt = chọn bản xuất blog của bạn

journal.window.import.source.chatgpt.description = nhập lịch sử trò chuyện từ { $slot1 }

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = tải tệp { $slot2 } xuất từ { $slot1 } lên

journal.window.import.source.claude.description = nhập lịch sử trò chuyện từ { $slot1 }

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = tải tệp { $slot2 } xuất từ { $slot1 } lên

journal.window.import.source.day.one.description = các mục và tệp đính kèm từ nhật ký { $slot1 }

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = chọn tệp { $slot3 } từ bản xuất { $slot2 } của { $slot1 }

journal.window.import.source.daylio.choose = chọn tệp { $slot2 } của { $slot1 }

journal.window.import.source.daylio.description = đưa tâm trạng, hoạt động và ghi chú bạn đã lưu trong { $slot1 } vào

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = nhập tài liệu { $slot1 }

journal.window.import.source.document.name = tài liệu

journal.window.import.source.document.upload.prompt = tải tệp { $slot1 } lên

journal.window.import.source.evernote.description = đưa ghi chú từ bản xuất { $slot1 } vào

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = tải lên bản xuất { $slot1 }

journal.window.import.source.facebook.description = bài đăng, bình luận, sự kiện và cuộc trò chuyện từ bản xuất { $slot1 }

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = chọn tệp { $slot2 } từ bản xuất { $slot1 } của bạn

journal.window.import.source.gemini.description = nhập lịch sử hoạt động từ Google { $slot1 }

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = tải tệp { $slot1 } { $slot2 } lên

journal.window.import.source.ics.description = nhập sự kiện từ { $slot1 }, { $slot2 } hoặc { $slot3 }

journal.window.import.source.ics.name = lịch

journal.window.import.source.ics.upload.prompt = tải tệp { $slot1 } hoặc bản xuất { $slot2 } lên

journal.window.import.source.image.description = thêm ảnh hoặc ảnh chụp màn hình để mô hình mô tả nội dung bên trong

journal.window.import.source.image.name = hình ảnh

journal.window.import.source.image.upload.prompt = tải ảnh lên ({ $slot1 }, { $slot2 }, { $slot3 }, { $slot4 })

journal.window.import.source.journal.archive.description = nhập bản xuất đầy đủ từ một nhật ký khác

journal.window.import.source.journal.archive.name = nhật ký

journal.window.import.source.journal.archive.upload.prompt = tải lên tệp { $slot1 } xuất từ nhật ký

journal.window.import.source.linkedin.description = bài đăng, bình luận, kết nối, sự kiện và tin nhắn từ bản xuất { $slot1 }

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = chọn tệp { $slot1 } từ bản xuất { $slot2 } của bạn

journal.window.import.source.mem.description = ghi chú và ảnh từ bản xuất { $slot1 }

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.upload.prompt = chọn tệp { $slot1 } từ bản xuất { $slot2 } của bạn

journal.window.import.source.quick.description = dán văn bản hoặc thả bất kỳ tệp nào để nhập nhanh

journal.window.import.source.quick.name = nhập nhanh

journal.window.import.source.quick.upload.prompt = dán văn bản hoặc kéo và thả tệp

journal.window.import.source.recording.description = nhập âm thanh từ các cuộc họp hoặc cuộc trò chuyện

journal.window.import.source.recording.name = âm thanh cuộc họp

journal.window.import.source.recording.upload.prompt = tải lên tệp âm thanh, video hoặc hình ảnh

journal.window.import.source.strava.description = nhập các buổi tập từ tệp tải xuống { $slot1 }

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = tải lên tệp { $slot2 } tải xuống từ { $slot1 }, hoặc chỉ tệp { $slot3 } bên trong

journal.window.import.stage.names.audio.segmenting.splitting.audio = đang chia âm thanh…

journal.window.import.stage.names.cleanup.finishing.up = đang hoàn tất…

journal.window.import.stage.names.detection.detecting.content.type = đang nhận diện loại nội dung…

journal.window.import.stage.names.entities.merging.entities = đang gộp thực thể…

journal.window.import.stage.names.execution.reading.the.import = đang đọc bản nhập…

journal.window.import.stage.names.facets.merging.facets = đang gộp khía cạnh…

journal.window.import.stage.names.importing.reading.the.import = đang đọc bản nhập…

journal.window.import.stage.names.imports.copying.prior.imports = đang sao chép các bản nhập trước…

journal.window.import.stage.names.indexing.building.search.index = đang dựng chỉ mục tìm kiếm…

journal.window.import.stage.names.initialization.preparing = đang chuẩn bị…

journal.window.import.stage.names.processing.processing.entries = đang xử lý các mục…

journal.window.import.stage.names.segmenting.preparing.segments = đang chuẩn bị các đoạn…

journal.window.import.stage.names.segments.merging.segments = đang gộp các đoạn…

journal.window.import.stage.names.transcribing.transcribing.audio = đang chép lời âm thanh…

journal.window.import.stage.names.transcription.transcribing.audio = đang chép lời âm thanh…

journal.window.import.stage.names.writing.writing.to.journal = đang lưu vào nhật ký…

journal.window.import.status.completed = đã hoàn tất

journal.window.import.status.conflict.already.imported = bạn đã nhập tệp này rồi. nếu đã xóa một phần, lấy lại từ thùng rác, hoặc xóa cả bản nhập rồi nhập lại tệp.

journal.window.import.status.conflict.already.started = bản nhập này đã bắt đầu. kiểm tra tiến độ trong các bản nhập của bạn.

journal.window.import.status.conflict.changed = bản nhập này đã thay đổi. làm mới trang rồi thử lại.

journal.window.import.status.error.failed = không nhập được

journal.window.import.status.error.never.completed = bản nhập chưa bao giờ hoàn tất

journal.window.import.status.error.unavailable = trạng thái bản nhập không có sẵn

journal.window.import.status.error.unconfirmed = chưa xác nhận được bản nhập này đã hoàn tất.

journal.window.import.status.error.with.stage = { $error } ({ $stage })

journal.window.import.status.failed = thất bại

journal.window.import.status.failed.line.detect = lỗi khi kiểm tra tệp

journal.window.import.status.failed.line.execution = lỗi khi xử lý tệp

journal.window.import.status.failed.line.publication = lỗi khi lưu vào nhật ký của bạn

journal.window.import.status.failed.line.timeout = hết thời gian chờ trước khi hoàn tất

journal.window.import.status.pending = đang chờ

journal.window.import.status.running = đang chạy

journal.window.import.status.stage.detect = đang kiểm tra tệp

journal.window.import.status.stage.execution = đang xử lý tệp

journal.window.import.status.stage.finalization = đang hoàn tất

journal.window.import.status.stage.interrupted = bị gián đoạn

journal.window.import.status.stage.publication = đang lưu vào nhật ký của bạn

journal.window.import.status.stage.storage = đang kiểm tra trạng thái đã lưu

journal.window.import.status.stage.timeout = hết thời gian chờ

journal.window.import.status.stage.unknown = đang xử lý

journal.window.import.status.status.unavailable = trạng thái không có sẵn

journal.window.import.status.stopped = đã dừng

journal.window.import.status.text.any.supported.file = bất kỳ tệp nào được hỗ trợ

journal.window.import.status.text.failed = thất bại

journal.window.import.status.text.paste.the.full.path.to.your = dán đường dẫn đầy đủ đến thư mục của bạn

journal.window.import.status.text.please.provide.a.file.or.paste = chọn tệp hoặc dán văn bản

journal.window.import.status.text.select.a.file.to.import = chọn tệp để nhập

journal.window.import.status.text.the.date.is.required.before.starting = cần chọn ngày trước khi bắt đầu nhập.

journal.window.import.status.text.unknown.error = lỗi không rõ

journal.window.import.status.text.validation.failed = kiểm tra hợp lệ không đạt

journal.window.import.status.unavailable.line.storage = không kiểm tra được trạng thái đã lưu

journal.window.import.status.unconfirmed = chưa được xác nhận

journal.window.import.status.unconfirmed.line.finalization = chưa xác nhận được đã hoàn tất

journal.window.import.status.unconfirmed.line.interrupted = bị gián đoạn trước khi hoàn tất

journal.window.import.status.unconfirmed.line.publication = chưa xác nhận được đã lưu vào nhật ký của bạn

journal.window.import.status.unconfirmed.line.timeout = hết thời gian chờ mà chưa xác nhận được

journal.window.import.strings.activities.activities = hoạt động

journal.window.import.strings.artifact.paths.artifact.paths = đường dẫn tệp được tạo

journal.window.import.strings.body.didnt.start.didn.t.start = chưa bắt đầu

journal.window.import.strings.body.failed.not.brought.in = chưa đưa vào được

journal.window.import.strings.body.partly.saved.partly.saved = đã lưu một phần

journal.window.import.strings.body.stopped.stopped = đã dừng

journal.window.import.strings.check.status.check.status = kiểm tra trạng thái

journal.window.import.strings.checking.status.checking.status = đang kiểm tra trạng thái…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = danh tính chủ của nhật ký khác nhau giữa hai nhật ký

journal.window.import.strings.completed.at.completed.at = hoàn tất lúc

journal.window.import.strings.completed.completed = đã hoàn tất

journal.window.import.strings.created.files.created.files = tệp đã tạo

journal.window.import.strings.date.range.date.range = khoảng ngày

journal.window.import.strings.date.source.date.source = nguồn ngày

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = thời gian nhập (không có ngày trong ảnh)

journal.window.import.strings.date.source.owner.chosen.by.you = do bạn chọn

journal.window.import.strings.date.source.photo.from.photo = từ ảnh

journal.window.import.strings.decisions.decisions = các quyết định

journal.window.import.strings.delete.import.delete.this.import = xóa bản nhập này

journal.window.import.strings.detected.time.detected.time = thời gian nhận diện được

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = không có sẵn trình hiển thị ngăn kéo

journal.window.import.strings.entities.entities = thực thể

journal.window.import.strings.entries.entries = mục

journal.window.import.strings.error.error = lỗi

journal.window.import.strings.facets.facets = khía cạnh

journal.window.import.strings.failed.at.failed.at = thất bại lúc

journal.window.import.strings.failed.failed = thất bại

journal.window.import.strings.failed.line.failed.while.processing = lỗi trong khi xử lý

journal.window.import.strings.failed.stage.failed.stage = giai đoạn gặp lỗi

journal.window.import.strings.file.file = tệp

journal.window.import.strings.file.size.file.size = dung lượng tệp

journal.window.import.strings.files.created.files.created = tệp đã tạo

journal.window.import.strings.files.files = tệp

journal.window.import.strings.has.gaps.contains.gaps = có khoảng trống

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = đã lưu ảnh nhưng chưa có mô tả hình ảnh

journal.window.import.strings.import.time.import.time = thời gian nhập

journal.window.import.strings.imports.imports = các bản nhập

journal.window.import.strings.merge.highlights.merge.highlights = điểm đáng chú ý khi gộp

journal.window.import.strings.merge.summary.merge.summary = tóm tắt gộp

journal.window.import.strings.mime.type.mime.type = loại MIME

journal.window.import.strings.not.started.not.started = chưa bắt đầu

journal.window.import.strings.nothing.to.import.nothing.to.import = không có gì để nhập

journal.window.import.strings.original.file.original.file = tệp gốc

journal.window.import.strings.pending.pending = đang chờ

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = không có ngày trong ảnh · xếp vào thời gian nhập

journal.window.import.strings.preparing.preview.preparing.preview = đang chuẩn bị xem trước…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = không chuẩn bị được bản xem trước. thử lại.

journal.window.import.strings.preview.import.preview.import = xem trước bản nhập

journal.window.import.strings.processing.facts.processing.facts = thông tin xử lý

journal.window.import.strings.processing.processing = đang xử lý…

journal.window.import.strings.profile.link.review.profile.settings = xem lại cài đặt hồ sơ

journal.window.import.strings.raw.payload.raw.payload = dữ liệu gửi kèm gốc

journal.window.import.strings.running.running = đang chạy

journal.window.import.strings.saved.saved = đã lưu

journal.window.import.strings.segments.segments = đoạn

journal.window.import.strings.setting.setting = cài đặt

journal.window.import.strings.source.source = nguồn

journal.window.import.strings.stage.stage = giai đoạn

journal.window.import.strings.staged.entities.staged.entities = các thực thể được giữ lại, chưa thêm

journal.window.import.strings.staging.staging = khu vực chuẩn bị

journal.window.import.strings.start.import.start.import = bắt đầu nhập

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = chưa xác nhận được bản nhập đã bắt đầu hay chưa. kiểm tra trạng thái trước khi làm gì khác.

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = tệp này đã lưu, nhưng lịch sử không xác nhận được bản nhập đã bắt đầu hay chưa.

journal.window.import.strings.start.unknown.start.status.unknown = chưa rõ trạng thái bắt đầu

journal.window.import.strings.starting.starting = đang khởi động…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = không tải được trạng thái bản nhập. kiểm tra lại.

journal.window.import.strings.status.unavailable.import.status.unavailable = trạng thái bản nhập không có sẵn

journal.window.import.strings.summary.errors.summary.errors = lỗi tóm tắt

journal.window.import.strings.target.day.target.day = ngày đích

journal.window.import.strings.unavailable.pages.unavailable.pages = các trang không có sẵn

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = chưa xác nhận được bản nhập này đã hoàn tất.

journal.window.import.strings.unconfirmed.import.unconfirmed = bản nhập chưa được xác nhận

journal.window.import.strings.untimed.transcript = không tìm thấy thời gian từng lượt nói trong tệp này nên tệp được đưa vào thành một đoạn tại thời điểm bắt đầu nhập, giữ nguyên từng dòng. nếu bản chép lời của bạn đánh dấu thời gian theo cách nhật ký chưa đọc được, { $ask_start }nhờ sol pbc thêm vào{ $ask_end }.

journal.window.import.strings.upload.facts.upload.facts = thông tin tải lên

journal.window.import.strings.uploaded.at.uploaded.at = tải lên lúc

journal.window.import.strings.view.day.view.that.day = xem ngày đó

journal.window.import.switcher.lede = các tệp và bản xuất bạn chọn đưa vào.

journal.window.import.switcher.review.sr = ({ $count } sẵn sàng để xem lại)

journal.window.import.takeoutphotos.action.cancel = hủy nhập

journal.window.import.takeoutphotos.action.confirm =
    { $quantity ->
        *[other] đưa { $display } ảnh vào
    }

journal.window.import.takeoutphotos.action.confirmremaining =
    { $quantity ->
        *[other] đưa { $display } ảnh còn lại vào
    }

journal.window.import.takeoutphotos.action.finish = hoàn tất nhập

journal.window.import.takeoutphotos.action.tryagain = thử lại

journal.window.import.takeoutphotos.action.viewimport = xem bản nhập này

journal.window.import.takeoutphotos.back = quay lại các bản nhập

journal.window.import.takeoutphotos.cancelled.heading = đã hủy nhập

journal.window.import.takeoutphotos.cancelled.nomore = sẽ không đưa thêm ảnh nào vào. bản xuất của bạn vẫn ở nguyên chỗ cũ.

journal.window.import.takeoutphotos.cancelled.none = chưa thêm gì vào nhật ký của bạn. bản xuất của bạn vẫn ở nguyên chỗ cũ.

journal.window.import.takeoutphotos.checked =
    { $quantity ->
        *[other] đã kiểm tra tại chỗ { $display } ảnh.
    }

journal.window.import.takeoutphotos.confirmed.body = đã xác nhận. ứng dụng solstone trên máy tính của bạn giờ có thể đưa các ảnh đã chọn vào. quay lại ứng dụng solstone để xem tiến độ. bản xuất của bạn vẫn ở nguyên chỗ cũ làm bản chính.

journal.window.import.takeoutphotos.confirmed.bodydevice = đã xác nhận. ứng dụng solstone trên { $device } giờ có thể đưa các ảnh đã chọn vào. quay lại ứng dụng solstone để xem tiến độ. bản xuất của bạn vẫn ở nguyên chỗ cũ làm bản chính.

journal.window.import.takeoutphotos.confirmed.heading = đang đưa ảnh Google Takeout của bạn vào

journal.window.import.takeoutphotos.confirmed.waitingclaim = đang chờ ứng dụng solstone bắt đầu đưa ảnh vào.

journal.window.import.takeoutphotos.fromdevice = từ { $device }

journal.window.import.takeoutphotos.heading = xem lại ảnh Google Takeout

journal.window.import.takeoutphotos.heading.finish = hoàn tất nhập ảnh Google Takeout

journal.window.import.takeoutphotos.heading.resuming = xác nhận ảnh Google Takeout còn lại

journal.window.import.takeoutphotos.idle.body = bắt đầu quét từ mục nhập trong ứng dụng solstone trên máy tính của bạn, rồi mở liên kết xem lại từ đó.

journal.window.import.takeoutphotos.idle.heading = không có ảnh Google Takeout nào đang chờ xem lại

journal.window.import.takeoutphotos.leftout.ambiguous = ngày hoặc kết quả khớp chưa rõ

journal.window.import.takeoutphotos.leftout.busymoments = ảnh thừa trong những lúc chụp dồn dập

journal.window.import.takeoutphotos.leftout.footer = không giữ lại nội dung ảnh nào cho những mục đã bỏ qua. bản xuất của bạn không bị thay đổi.

journal.window.import.takeoutphotos.leftout.localdups = bản trùng trong bản xuất này

journal.window.import.takeoutphotos.leftout.localdupsnote = các bản sao thừa trong bản xuất đã được gộp tại chỗ

journal.window.import.takeoutphotos.leftout.neardups = ảnh gần giống nhau

journal.window.import.takeoutphotos.leftout.noise = ảnh khác đã bỏ qua

journal.window.import.takeoutphotos.leftout.other = mục khác đã bỏ qua

journal.window.import.takeoutphotos.leftout.outsiderange = ngoài khoảng ngày đã chọn

journal.window.import.takeoutphotos.leftout.rejected = trong thùng rác hoặc bị loại trừ

journal.window.import.takeoutphotos.leftout.screenshots = ảnh chụp màn hình

journal.window.import.takeoutphotos.leftout.shared = ảnh được chia sẻ

journal.window.import.takeoutphotos.leftout.sharednote = ảnh được chia sẻ hoặc ảnh do đối tác chia sẻ mà bạn không đánh dấu yêu thích

journal.window.import.takeoutphotos.leftout.trigger =
    { $quantity ->
        *[other] { $display } mục đã bỏ qua
    }

journal.window.import.takeoutphotos.leftout.uncertain = nguồn gốc hoặc chi tiết chưa rõ

journal.window.import.takeoutphotos.leftout.undated = không có ngày chụp

journal.window.import.takeoutphotos.leftout.undatednote = các mục không có ngày chụp đáng tin cậy sẽ bị bỏ qua

journal.window.import.takeoutphotos.leftout.unreadable = mục không đọc được

journal.window.import.takeoutphotos.leftout.unsupportedformat = ảnh ở định dạng không được hỗ trợ

journal.window.import.takeoutphotos.leftout.unsupportedformatnote = định dạng khác JPEG và PNG, chẳng hạn HEIC

journal.window.import.takeoutphotos.leftout.videos = video

journal.window.import.takeoutphotos.localdups =
    { $quantity ->
        *[other] đã gộp tại chỗ { $display } bản trùng trong bản xuất này.
    }

journal.window.import.takeoutphotos.pinnedrange = khoảng ngày giữ từ lựa chọn trước của bạn: { $range }.

journal.window.import.takeoutphotos.range.all = tất cả

journal.window.import.takeoutphotos.range.allsince = tất cả (từ { $earliest })

journal.window.import.takeoutphotos.range.empty = không có ảnh nào được chọn trong khoảng ngày này. chọn khoảng rộng hơn để đưa ảnh vào.

journal.window.import.takeoutphotos.range.heading = chọn ngày muốn đưa vào

journal.window.import.takeoutphotos.range.oneyear = 1 năm qua

journal.window.import.takeoutphotos.range.sixmonths = 6 tháng qua

journal.window.import.takeoutphotos.range.thirtydays = 30 ngày qua

journal.window.import.takeoutphotos.recap.leftout =
    { $quantity ->
        *[other] { $display } ảnh đã chọn từng bị bỏ qua trong nhật ký nên vẫn để ở ngoài.
    }

journal.window.import.takeoutphotos.recap.matched =
    { $quantity ->
        *[other] { $display } ảnh đã chọn khớp với ảnh đã có trong nhật ký nên vẫn được liên kết.
    }

journal.window.import.takeoutphotos.recap.received =
    { $quantity ->
        *[other] { $display } ảnh đã đến nhật ký của bạn và vẫn ở đó.
    }

journal.window.import.takeoutphotos.recap.suppressed =
    { $quantity ->
        *[other] { $display } ảnh đã chọn từng bị gỡ khỏi nhật ký nên vẫn để ở ngoài.
    }

journal.window.import.takeoutphotos.resuming.lostack = tất cả ảnh đã chọn đều đã được ghi nhận trong nhật ký. xác nhận để hoàn tất bản nhập này mà không gửi thêm ảnh.

journal.window.import.takeoutphotos.resuming.remaining =
    { $quantity ->
        *[other] còn { $display } ảnh để đưa vào.
    }

journal.window.import.takeoutphotos.stale.body = lượt xem lại này có thể đã xong, đã bị hủy hoặc đã hết hạn. bắt đầu quét hoặc quét lại từ mục nhập trong ứng dụng solstone trên máy tính của bạn.

journal.window.import.takeoutphotos.stale.heading = liên kết xem lại này không còn hiệu lực

journal.window.import.takeoutphotos.stalenotice = lượt xem lại này đã thay đổi nên số lượng mới nhất được hiện bên dưới.

journal.window.import.takeoutphotos.summary.plain =
    { $quantity ->
        *[other] nhật ký của bạn đã chọn { $display } ảnh đáng nhớ.
    }

journal.window.import.takeoutphotos.summary.single =
    { $quantity ->
        *[other] nhật ký của bạn đã chọn { $display } ảnh đáng nhớ ({ $date }).
    }

journal.window.import.takeoutphotos.summary.span = nhật ký của bạn đã chọn { $display } ảnh đáng nhớ ({ $earliest } đến { $latest }).

journal.window.import.takeoutphotos.tgznote = tệp nén TGZ cần đọc lại thêm một lượt trên máy tính của bạn sau khi bạn xác nhận.

journal.window.import.takeoutphotos.thinkingnotsetup = chưa thiết lập suy nghĩ. các ảnh này vẫn có thể đưa vào ngay và chờ được mô tả sau.

journal.window.import.takeoutphotos.unavailable.body = nhật ký của bạn chưa hỗ trợ xem lại ảnh Google Takeout. cập nhật nhật ký, rồi bắt đầu quét từ mục nhập trong ứng dụng solstone trên máy tính của bạn.

journal.window.import.takeoutphotos.unavailable.heading = cập nhật nhật ký để xem lại ảnh Google Takeout

journal.window.import.takeoutphotos.units.days =
    { $quantity ->
        *[other] { $display } ngày
    }

journal.window.import.takeoutphotos.units.gloss = mỗi ảnh mới được mô tả một lần để bạn tìm được. khi nhật ký khớp với một bản sao giống hệt đã có sẵn, nhật ký liên kết ngay khi nhận mà không thêm bản sao khác. những ngày cũ hơn được xử lý mới nhất trước, sau những ngày gần đây. bản xuất của bạn vẫn ở nguyên chỗ cũ làm bản chính.

journal.window.import.takeoutphotos.units.heading = những gì bản nhập này sẽ xử lý

journal.window.import.takeoutphotos.units.photos =
    { $quantity ->
        *[other] { $display } ảnh
    }

journal.window.import.takeoutphotos.units.segments =
    { $quantity ->
        *[other] ~{ $display } đoạn
    }

journal.window.import.takeoutphotos.units.thoughts =
    { $quantity ->
        *[other] ~{ $display } lượt suy nghĩ
    }

journal.window.import.takeoutphotos.unreadableskipped =
    { $quantity ->
        *[other] không đọc được { $display } mục khi quét nên đã bỏ qua.
    }

journal.window.import.takeoutphotos.unsupportedskipped =
    { $quantity ->
        *[other] đã bỏ qua { $display } ảnh ở định dạng không được hỗ trợ khi quét.
    }

journal.window.import.takeoutphotos.updateerror = không kết nối được tới nhật ký của bạn để cập nhật lượt xem lại này. thử lại.

journal.window.import.transfer.action.cancel = hủy

journal.window.import.transfer.browser.note = giữ trang này mở cho đến khi xong. nếu bị dừng, chọn lại cùng tệp đó trong trình duyệt này để tiếp tục từ chỗ đã dừng.

journal.window.import.transfer.checking = { $filename } · đang kiểm tra toàn bộ tệp

journal.window.import.transfer.detail.progress = { $filename } · { $sent } trên { $total } ({ $percent }%)

journal.window.import.transfer.discard.action = bỏ tệp tải lên

journal.window.import.transfer.discard.body.device = bỏ { $sent } đã tải lên nhật ký đến lúc này nên bạn sẽ cần tải lên lại từ đầu. không có gì thay đổi trên { $device } của bạn.

journal.window.import.transfer.discard.body.empty = dừng lượt tải lên này nên bạn sẽ cần bắt đầu lại. không có gì thay đổi trên thiết bị của bạn.

journal.window.import.transfer.discard.body.generic = bỏ { $sent } đã tải lên nhật ký đến lúc này nên bạn sẽ cần tải lên lại từ đầu. không có gì thay đổi trên thiết bị của bạn.

journal.window.import.transfer.discard.keep.paused = giữ tệp tải lên đang tạm dừng

journal.window.import.transfer.discard.keep.uploading = tiếp tục tải lên

journal.window.import.transfer.discard.title = bỏ tệp tải lên này?

journal.window.import.transfer.error.expired = bản nhập chưa xong này không còn mở nữa. thử lại để bắt đầu lại.

journal.window.import.transfer.error.integrity = tệp không đến nơi nguyên vẹn. thử gửi lại.

journal.window.import.transfer.error.no.space = hiện không đủ chỗ cho tệp { $total } này. giải phóng dung lượng ở nơi giữ nhật ký hoặc hủy các bản nhập chưa xong rồi thử lại.

journal.window.import.transfer.paused.device.detail = { $filename } · { $sent } trên { $total } · sẽ tiếp tục từ đây khi { $device } của bạn gửi tiếp

journal.window.import.transfer.paused.device.heading = đã tạm dừng · từ { $device } của bạn

journal.window.import.transfer.paused.generic.detail = { $filename } · { $sent } trên { $total } · sẽ tiếp tục từ đây khi việc gửi tiếp tục

journal.window.import.transfer.paused.generic.heading = đã tạm dừng · từ thiết bị đã ghép nối

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $sent } trên { $total } · chọn lại cùng tệp đó trong trình duyệt đó để tiếp tục từ đây

journal.window.import.transfer.paused.other.browser.heading = đã tạm dừng · từ một trình duyệt

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $sent } trên { $total } · sẽ tiếp tục thử trong lúc trang này còn mở

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $sent } trên { $total } · chọn lại cùng tệp đó trong trình duyệt này để tiếp tục từ đây

journal.window.import.transfer.paused.this.browser.heading = đã tạm dừng · từ trình duyệt này

journal.window.import.transfer.receiving.browser = đang nhận từ một trình duyệt

journal.window.import.transfer.receiving.device = đang nhận từ { $device } của bạn

journal.window.import.transfer.receiving.generic = đang nhận từ thiết bị đã ghép nối

journal.window.import.transfer.sending.this.browser = đang gửi từ trình duyệt này

journal.window.import.unit.record = bản ghi

journal.window.import.unit.records = bản ghi

journal.window.import.upload.accepted.formats = chấp nhận { $formats }

journal.window.import.upload.duplicate.running = bản nhập này đang được thực hiện.

journal.window.import.upload.duplicate.running.named = bản nhập này đang được thực hiện với id { $import_id }.

journal.window.import.upload.duplicate.saved = tệp này đã được chuẩn bị sẵn.

journal.window.import.upload.duplicate.saved.named = tệp này đã được chuẩn bị sẵn với id { $import_id }.

journal.window.import.upload.saved.named = { $name }: đã lưu

journal.window.import.upload.saved.setup.unconfirmed = { $name }: đã lưu, nhưng chưa xác nhận được việc thiết lập bản nhập. kiểm tra các bản nhập của bạn trước khi chọn lại.

journal.window.import.visible.text.a.short.note.about.what.this = ghi chú ngắn về nội dung này để dễ tìm lại sau

journal.window.import.visible.text.checking.import = đang kiểm tra bản nhập…

journal.window.import.visible.text.completed = đã hoàn tất

journal.window.import.visible.text.configure.and.start = tùy chọn

journal.window.import.visible.text.contains.gaps = có khoảng trống

journal.window.import.visible.text.content = nội dung

journal.window.import.visible.text.couldn.t.check.status.reload.to = không kiểm tra được trạng thái. tải lại để thử lại.

journal.window.import.visible.text.couldn.t.load.import.details = không tải được chi tiết bản nhập.

journal.window.import.visible.text.couldn.t.load.more.imports = không tải thêm được các bản nhập.

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = không tải được lựa chọn này. mở lại bản nhập để thử lại.

journal.window.import.visible.text.couldn.t.save.this.choice.try = không lưu được lựa chọn này. thử lại.

journal.window.import.visible.text.date.range = khoảng ngày:

journal.window.import.visible.text.drop.a.file.here.or.choose = thả tệp vào đây hoặc chọn tệp

journal.window.import.visible.text.duration = thời lượng:

journal.window.import.visible.text.entities.seeded = thực thể đã tạo sẵn:

journal.window.import.visible.text.entries.written = mục đã tạo:

journal.window.import.visible.text.error = lỗi:

journal.window.import.visible.text.error.loading.content = lỗi tải nội dung

journal.window.import.visible.text.error.loading.content.variant2 = lỗi tải nội dung

journal.window.import.visible.text.folder.saved.but.import.setup.could = đã lưu thư mục, nhưng chưa xác nhận được việc thiết lập bản nhập. kiểm tra các bản nhập của bạn trước khi chọn lại.

journal.window.import.visible.text.import.id = id bản nhập:

journal.window.import.visible.text.leave.this.empty.to.use.recording = để trống để dùng tên tệp bản ghi âm. tệp kê khai và các bản ghi âm tương ứng phải nằm cùng thư mục đã chọn. tệp kê khai có thể chỉ định thời gian riêng.

journal.window.import.visible.text.loading = đang tải…

journal.window.import.visible.text.loading.content = đang tải nội dung…

journal.window.import.visible.text.loading.imports = đang tải các bản nhập…

journal.window.import.visible.text.no.content.available = không có nội dung

journal.window.import.visible.text.no.creation.date.was.found.in = không tìm thấy ngày tạo trong tệp này. chọn ngày cho tệp hoặc giữ ngày tải lên.

journal.window.import.visible.text.no.items.found = không tìm thấy mục nào

journal.window.import.visible.text.optional = (không bắt buộc)

journal.window.import.visible.text.original.saved.description.unavailable = đã lưu bản gốc (mô tả không có sẵn)

journal.window.import.visible.text.overview = tổng quan

journal.window.import.visible.text.overview.unavailable = tổng quan không có sẵn

journal.window.import.visible.text.paste.text.or.drop.a.file = dán văn bản hoặc thả tệp. bạn sẽ xác nhận ngày trước khi đưa vào.

journal.window.import.visible.text.preparing.preview = đang chuẩn bị xem trước…

journal.window.import.visible.text.preview.import = xem trước bản nhập

journal.window.import.visible.text.preview.then.merge.your.archive = xem trước rồi gộp tệp nén của bạn

journal.window.import.visible.text.preview.your.recordings = xem trước các bản ghi âm của bạn

journal.window.import.visible.text.progress = tiến độ

journal.window.import.visible.text.ready.to.sync.recordings.into.your = sẵn sàng đồng bộ các bản ghi âm vào nhật ký của bạn.

journal.window.import.visible.text.saving.folder.this.can.take.a = đang lưu thư mục… việc này có thể mất một lúc với thư mục lớn.

journal.window.import.visible.text.select.this.tab.to.browse.imported = chọn tab này để xem nội dung đã nhập

journal.window.import.visible.text.stalled = bị đứng

journal.window.import.visible.text.stalled.no.updates.in.minutes = bị đứng: không có cập nhật trong 10 phút.

journal.window.import.visible.text.start.import = bắt đầu nhập

journal.window.import.visible.text.starting = đang khởi động

journal.window.import.visible.text.status.unavailable = trạng thái không có sẵn

journal.window.import.visible.text.still.working = vẫn đang chạy…

journal.window.import.visible.text.the.zip.includes.your.settings.and = tệp ZIP bao gồm cài đặt và thông tin xác thực của bạn. log xử lý, chỉ mục và bộ nhớ đệm có thể dựng lại, khóa tệp và tệp tạm được bỏ qua. khi gộp, cài đặt và kết nối của nhật ký nhận vẫn giữ nguyên.

journal.window.import.visible.text.this.import.could.not.be.confirmed = chưa xác nhận được bản nhập này. kiểm tra các bản nhập của bạn trước khi chọn lại.

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = chưa xác nhận được bản nhập này đã hoàn tất.

journal.window.import.visible.text.this.pdf.uses.its.own.dates = tệp { $slot1 } này dùng ngày riêng bên trong. bạn có thể chọn một ngày cho tệp này.

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = để lấy một bản sao ra khỏi nhật ký này, chuẩn bị trên trang xuất.

journal.window.import.visible.text.turn.this.on.if.you.want = áp dụng cho bản nhập này và các bản nhập cùng loại sau này. khi tắt, bản đã tải lên sẽ được gỡ khỏi nhật ký của bạn sau khi đọc xong; các bản nhập trước đó vẫn giữ nguyên.

journal.window.import.visible.text.unconfirmed = chưa được xác nhận

journal.window.import.visible.text.unknown.import.source = nguồn nhập không rõ

journal.window.import.visible.text.upload.your.file = tải tệp của bạn lên

journal.window.import.visible.text.uploading.your.file.keep.this.page = đang tải tệp lên… giữ trang này mở cho đến khi xong.

journal.window.import.visible.text.validate = kiểm tra hợp lệ

journal.window.import.visible.text.validating = đang kiểm tra hợp lệ

journal.window.import.waiting.heading = đang chờ bạn xem lại

journal.window.import.waiting.review = xem lại

journal.window.import.window.explanation.could.not.preview.this.import = không xem trước được bản nhập này

journal.window.import.window.explanation.failed.to.save.import = không lưu được bản nhập

journal.window.import.window.explanation.failed.to.save.import.settings = không lưu được cài đặt nhập

journal.window.import.window.explanation.failed.to.start.import = không bắt đầu được bản nhập

journal.window.import.window.explanation.malformed.import.history.response = phản hồi lịch sử nhập sai định dạng

journal.window.import.window.explanation.stalled.no.updates.in.minutes = bị đứng: không có cập nhật trong 10 phút

journal.window.import.window.explanation.thinking.progress.is.unavailable = tiến độ suy nghĩ không có sẵn

journal.window.ingest.notice.app.newer = ứng dụng solstone trên thiết bị đó mới hơn nhật ký của bạn. cập nhật nhật ký.

journal.window.ingest.notice.app.older = ứng dụng solstone trên thiết bị đó quá cũ so với nhật ký của bạn. cập nhật ứng dụng solstone trên thiết bị đó.

journal.window.ingest.notice.cleared.named = nhật ký của bạn đang nhận lại dữ liệu tải lên từ { $device_name }

journal.window.ingest.notice.cleared.unnamed = nhật ký của bạn đang nhận lại dữ liệu tải lên từ một thiết bị của bạn

journal.window.ingest.notice.raised.named = nhật ký của bạn đang từ chối dữ liệu tải lên từ { $device_name }

journal.window.ingest.notice.raised.unnamed = nhật ký của bạn đang từ chối dữ liệu tải lên từ một thiết bị của bạn

journal.window.ingest.notice.tmux.newer = solstone cho tmux trên thiết bị đó mới hơn nhật ký của bạn. cập nhật nhật ký.

journal.window.ingest.notice.tmux.older = solstone cho tmux trên thiết bị đó quá cũ so với nhật ký của bạn. cập nhật solstone cho tmux.

journal.window.loading.activities = đang tải hoạt động…

journal.window.loading.agents = đang tải tác nhân…

journal.window.loading.backup = đang tải bản sao lưu…

journal.window.loading.day = đang tải ngày…

journal.window.loading.entities = đang tải thực thể…

journal.window.loading.facets = đang tải khía cạnh…

journal.window.loading.health = đang tải trạng thái…

journal.window.loading.home = đang tải ngày của bạn…

journal.window.loading.import = đang tải các bản nhập…

journal.window.loading.map = đang tải bản đồ…

journal.window.loading.memories = đang tải ký ức…

journal.window.loading.more = đang tải thêm…

journal.window.loading.network = đang tải thiết bị…

journal.window.loading.profile = đang tải hồ sơ…

journal.window.loading.records = đang tải bản ghi…

journal.window.loading.search = đang tải tìm kiếm…

journal.window.loading.settings = đang tải cài đặt…

journal.window.loading.sources = đang tải nguồn…

journal.window.loading.speakers = đang tải người nói…

journal.window.loading.stats = đang tải thống kê…

journal.window.loading.status = đang tải trạng thái…

journal.window.loading.support = đang tải hỗ trợ…

journal.window.loading.thinking = đang tải cài đặt suy nghĩ…

journal.window.loading.threads = đang tải mạch…

journal.window.loading.transcripts = đang tải bản chép lời…

journal.window.loading.year = đang tải năm…

journal.window.local.access.consent.needed = mở truy cập trên máy chạy nhật ký sẽ cho phép mọi tài khoản trên máy đó, và mọi chương trình đang chạy ở đó, mở nhật ký của bạn mà không cần hỏi. xác nhận để bật.

journal.window.local.access.heading = mở nhật ký của bạn

journal.window.local.access.instruction.other = mở nhật ký của bạn từ ứng dụng journal trên máy mac, hoặc chạy { $open_command } trong terminal.

journal.window.local.access.instruction.windows = nếu nhật ký này là của bạn, mở từ ứng dụng journal, hoặc chạy { $open_command } trong terminal.

journal.window.local.access.invalid.open = nêu rõ truy cập trên máy chạy nhật ký có mở hay không: { $slot1 } hoặc { $slot2 }.

journal.window.local.access.link.expired = liên kết này đã được dùng hoặc đã hết hạn.

journal.window.local.access.save.failed = không lưu được lựa chọn của bạn. thử lại.

journal.window.local.access.unavailable = lựa chọn này cần kết nối riêng của nhật ký, hiện chưa chạy trên máy tính chạy nhật ký của bạn. truy cập trên máy chạy nhật ký vẫn mở cho đến khi kết nối đó chạy lại.

journal.window.not.found.detail = không tìm thấy URL được yêu cầu trên máy chủ. nếu bạn tự nhập URL, kiểm tra lại chính tả rồi thử lại.

journal.window.not.found.heading = không tìm thấy

journal.window.not.found.title = 404 không tìm thấy

journal.window.notifications.back = thông báo

journal.window.notifications.device.mac.update.named.body = mở ứng dụng solstone trên { $device_name } để kiểm tra. có thể vẫn cần tải xuống.

journal.window.notifications.device.mac.update.named.title = đã có bản cập nhật solstone trên { $device_name }

journal.window.notifications.device.mac.update.unnamed.body = mở ứng dụng solstone trên máy mac đó để kiểm tra. có thể vẫn cần tải xuống.

journal.window.notifications.device.mac.update.unnamed.title = đã có bản cập nhật solstone trên một máy mac của bạn

journal.window.notifications.device.windows.offline.named.body = nhật ký của bạn tạm không kết nối được từ { $device_name }. các mục vẫn được lưu trên PC đó trong lúc không kết nối được. mở ứng dụng solstone trên { $device_name } để kiểm tra kết nối.

journal.window.notifications.device.windows.offline.named.title = { $device_name } không kết nối được tới nhật ký của bạn

journal.window.notifications.device.windows.offline.resolved.named.body = nhật ký của bạn từng không kết nối được từ { $device_name } và sau đó đã kết nối lại được. mở ứng dụng solstone trên { $device_name } nếu bạn muốn kiểm tra kết nối.

journal.window.notifications.device.windows.offline.resolved.unnamed.body = nhật ký của bạn từng không kết nối được từ PC đó và sau đó đã kết nối lại được. mở ứng dụng solstone ở đó nếu bạn muốn kiểm tra kết nối.

journal.window.notifications.device.windows.offline.unnamed.body = nhật ký của bạn tạm không kết nối được từ PC đó. các mục vẫn được lưu trên PC đó trong lúc không kết nối được. mở ứng dụng solstone ở đó để kiểm tra kết nối.

journal.window.notifications.device.windows.offline.unnamed.title = một PC windows của bạn không kết nối được tới nhật ký

journal.window.notifications.device.windows.permission.named.body = một nguồn trên { $device_name } cần cấp quyền trong windows. mở ứng dụng solstone trên { $device_name } để kiểm tra các nguồn.

journal.window.notifications.device.windows.permission.named.title = một nguồn trên { $device_name } cần quyền của bạn

journal.window.notifications.device.windows.permission.resolved.named.body = một nguồn trên { $device_name } từng cần cấp quyền trong windows và đã được giải quyết sau đó. mở ứng dụng solstone trên { $device_name } nếu bạn muốn kiểm tra các nguồn.

journal.window.notifications.device.windows.permission.resolved.unnamed.body = một nguồn trên PC đó từng cần cấp quyền trong windows và đã được giải quyết sau đó. mở ứng dụng solstone trên PC đó nếu bạn muốn kiểm tra các nguồn.

journal.window.notifications.device.windows.permission.unnamed.body = một nguồn trên PC đó cần cấp quyền trong windows. mở ứng dụng solstone trên PC đó để kiểm tra các nguồn.

journal.window.notifications.device.windows.permission.unnamed.title = một nguồn trên một PC windows của bạn cần quyền của bạn

journal.window.notifications.device.windows.stopped.named.body = việc tiếp nhận trên { $device_name } gặp sự cố. mở ứng dụng solstone trên { $device_name } để kiểm tra chuyện gì đã xảy ra.

journal.window.notifications.device.windows.stopped.named.title = việc tiếp nhận gặp sự cố trên { $device_name }

journal.window.notifications.device.windows.stopped.resolved.named.body = việc tiếp nhận trên { $device_name } từng gặp sự cố và đã hết sau đó. mở ứng dụng solstone trên { $device_name } nếu bạn muốn kiểm tra.

journal.window.notifications.device.windows.stopped.resolved.unnamed.body = việc tiếp nhận trên PC đó từng gặp sự cố và đã hết sau đó. mở ứng dụng solstone trên PC đó nếu bạn muốn kiểm tra.

journal.window.notifications.device.windows.stopped.unnamed.body = việc tiếp nhận trên PC đó gặp sự cố. mở ứng dụng solstone trên PC đó để kiểm tra chuyện gì đã xảy ra.

journal.window.notifications.device.windows.stopped.unnamed.title = việc tiếp nhận gặp sự cố trên một PC windows của bạn

journal.window.notifications.devices.empty = chưa có thiết bị nào bật cảnh báo

journal.window.notifications.devices.failed = không tải được danh sách thiết bị này

journal.window.notifications.door.count =
    { $count ->
        *[other] { $count } thông báo chưa đọc trong nhật ký của bạn
    }

journal.window.notifications.door.cta = mở thông báo

journal.window.notifications.door.unknown = thông báo gần đây

journal.window.notifications.door.zero = không còn thông báo nào chưa đọc

journal.window.notifications.empty = chưa có thông báo nào

journal.window.notifications.failed = không mở được thông báo này

journal.window.notifications.filter.all = tất cả

journal.window.notifications.filter.unread =
    { $count ->
        *[other] chưa đọc ({ $count })
    }

journal.window.notifications.group.earlier = trước đó

journal.window.notifications.group.today = hôm nay

journal.window.notifications.group.yesterday = hôm qua

journal.window.notifications.kind.security = bảo mật

journal.window.notifications.loading = đang tải thông báo…

journal.window.notifications.locked = nhật ký này đã khóa

journal.window.notifications.mark.all =
    { $count ->
        *[other] đánh dấu tất cả là đã đọc ({ $count })
    }

journal.window.notifications.mark.read = đánh dấu đã đọc

journal.window.notifications.mark.shown =
    { $count ->
        *[other] đánh dấu { $count } mục đang hiện là đã đọc
    }

journal.window.notifications.mark.unread = đánh dấu chưa đọc

journal.window.notifications.more = tải thông báo cũ hơn

journal.window.notifications.notice.unread = chưa đọc

journal.window.notifications.offline = hiện không kết nối được tới nhật ký của bạn

journal.window.notifications.old = nhật ký này chưa lưu lịch sử thông báo

journal.window.notifications.open = mở

journal.window.notifications.open.agents = mở tác nhân

journal.window.notifications.open.backup = mở bản sao lưu

journal.window.notifications.open.device = kiểm tra thiết bị này

journal.window.notifications.open.network = mở mạng

journal.window.notifications.open.status = mở trang trạng thái

journal.window.notifications.open.storage = mở cài đặt lưu trữ

journal.window.notifications.open.thinking = mở suy nghĩ

journal.window.notifications.page.lede = đã lưu trong nhật ký của bạn. đọc ở đây sẽ đóng cảnh báo tương ứng trong trình duyệt của bạn.

journal.window.notifications.page.title = thông báo

journal.window.notifications.permission.allow = cho phép cảnh báo

journal.window.notifications.permission.allowed = đã cho phép cảnh báo

journal.window.notifications.permission.blocked = đã chặn cảnh báo

journal.window.notifications.placeholder.body = bạn cũng có thể đánh dấu thông báo là đã đọc mà không cần mở.

journal.window.notifications.placeholder.title = chọn thông báo

journal.window.notifications.read = đã đọc

journal.window.notifications.registration = các thiết bị này có thể hiện cảnh báo. thông báo vẫn nằm trong danh sách này dù bật hay tắt.

journal.window.notifications.rejected = nhật ký của bạn không lưu thay đổi đó

journal.window.notifications.remote.sync = đã cập nhật từ thiết bị khác.

journal.window.notifications.remove = gỡ

journal.window.notifications.remove.confirm.body = thao tác này xóa thông báo khỏi lịch sử thông báo trên mọi thiết bị.

journal.window.notifications.remove.confirm.cancel = hủy

journal.window.notifications.remove.confirm.ok = gỡ

journal.window.notifications.remove.confirm.title = gỡ thông báo này khỏi danh sách của bạn?

journal.window.notifications.remove.note = thao tác này chỉ gỡ khỏi danh sách này, không giải quyết sự cố.

journal.window.notifications.remove.short = gỡ

journal.window.notifications.remove.warning = thao tác này chỉ gỡ thông báo khỏi danh sách của bạn. cảnh báo vẫn hoạt động cho đến khi được sửa.

journal.window.notifications.retry = thử lại

journal.window.notifications.security.original = thông báo ban đầu: { $title }

journal.window.notifications.security.resolved = đã giải quyết thông báo cập nhật bảo mật

journal.window.notifications.security.resolved.device = đã giải quyết thông báo cập nhật bảo mật cho "{ $device_name }"

journal.window.notifications.security.withdrawn = đã rút lại thông báo cập nhật bảo mật

journal.window.notifications.security.withdrawn.device = đã rút lại thông báo cập nhật bảo mật cho "{ $device_name }"

journal.window.notifications.settings.browser.default = hiện biểu ngữ của hệ thống khi có tab nhật ký mở trong trình duyệt này.

journal.window.notifications.settings.browser.denied = trình duyệt này đã chặn thông báo cho địa chỉ này. cho phép thông báo cho trang này trong cài đặt trình duyệt rồi tải lại màn hình này.

journal.window.notifications.settings.browser.embedded = khi nhật ký mở bên trong ứng dụng solstone, ứng dụng đó sẽ xử lý cảnh báo cho thiết bị này.

journal.window.notifications.settings.browser.granted = cảnh báo đang bật trong trình duyệt này.

journal.window.notifications.settings.browser.test = gửi cảnh báo thử

journal.window.notifications.settings.browser.test.failed = nhật ký không xác nhận được lần thử.

journal.window.notifications.settings.browser.test.saved = đã lưu trong lịch sử thông báo.

journal.window.notifications.settings.browser.title = cảnh báo trong trình duyệt này

journal.window.notifications.settings.browser.turn.on = bật cảnh báo trên trình duyệt

journal.window.notifications.settings.browser.unsupported = trình duyệt này không hỗ trợ biểu ngữ thông báo của hệ thống. bạn vẫn đọc được mọi thứ trong lịch sử thông báo.

journal.window.notifications.settings.devices.ambiguous = không thể tạm dừng từ đây

journal.window.notifications.settings.devices.ambiguous.note = không khớp được lần đăng ký cảnh báo này với một thiết bị cụ thể ở đây. thay đổi cảnh báo trực tiếp trên thiết bị đó.

journal.window.notifications.settings.devices.empty = chưa có thiết bị đã ghép nối nào đăng ký nhận cảnh báo. bật cảnh báo trong ứng dụng solstone trên điện thoại hoặc máy tính của bạn.

journal.window.notifications.settings.devices.failed = không tải được danh sách thiết bị đã ghép nối.

journal.window.notifications.settings.devices.lede = lần cuối mỗi thiết bị đăng ký nhận cảnh báo. tạm dừng sẽ dừng cảnh báo mới trên thiết bị đó mà không hủy ghép nối.

journal.window.notifications.settings.devices.network = mở mạng

journal.window.notifications.settings.devices.pause = tạm dừng cảnh báo

journal.window.notifications.settings.devices.paused = đã tạm dừng cảnh báo

journal.window.notifications.settings.devices.paused.note = thao tác tiếp tục chỉ bỏ tạm dừng cảnh báo từ nhật ký. cảnh báo vẫn cần được bật trong cài đặt của thiết bị đó.

journal.window.notifications.settings.devices.registered = đăng ký nhận lần cuối { $time }

journal.window.notifications.settings.devices.resume = tiếp tục cảnh báo

journal.window.notifications.settings.devices.this = thiết bị này

journal.window.notifications.settings.devices.title = thiết bị nhận cảnh báo

journal.window.notifications.settings.devices.unpair = để hủy ghép nối thiết bị khỏi nhật ký của bạn, mở mạng.

journal.window.notifications.settings.history.body = đọc mọi thông báo đã lưu trong nhật ký của bạn, kể cả khi đã tắt cảnh báo.

journal.window.notifications.settings.history.title = lịch sử thông báo

journal.window.notifications.settled = không còn việc gì cần làm ở đây.

journal.window.notifications.settled.day = không còn việc gì cần làm ở đây. việc này đã được giải quyết vào { $day }.

journal.window.notifications.stale = số lượng có thể đã cũ

journal.window.notifications.stale.saved = đang hiển thị thông báo đã lưu từ { $time }. số thông báo chưa đọc có thể đã cũ.

journal.window.notifications.state.resolved = đã giải quyết

journal.window.notifications.state.withdrawn = đã rút lại

journal.window.notifications.today = chuyển đến hôm nay

journal.window.notifications.today.count =
    { $count ->
        *[other] thông báo · { $count }
    }

journal.window.notifications.today.stale = thông báo · số lượng có thể đã cũ

journal.window.notifications.today.unknown = thông báo

journal.window.notifications.today.zero = thông báo

journal.window.notifications.undo.action = hoàn tác

journal.window.notifications.undo.text =
    { $count ->
        *[other] đã đánh dấu { $count } thông báo là đã đọc. thông báo mới đến vẫn chưa đọc.
    }

journal.window.notifications.unread = chưa đọc

journal.window.notifications.unread.count =
    { $count ->
        *[other] { $count } chưa đọc
    }

journal.window.notifications.unread.empty = không có thông báo chưa đọc

journal.window.notifications.week.deleted.body = bản nhìn lại hàng tuần đó đã bị xóa nên bản tóm tắt đã được gỡ khỏi thông báo này.

journal.window.notifications.week.deleted.title = tuần này không còn trong nhật ký của bạn

journal.window.notifications.week.failed.body = thông báo này vẫn chưa đọc cho đến khi tuần tải lên trên màn hình.

journal.window.notifications.week.failed.title = không tải được tuần này

journal.window.notifications.week.loading = đang tải tuần này từ nhật ký của bạn…

journal.window.notifications.week.open = mở trang tuần

journal.window.security.notice.device.body = ứng dụng solstone ở đó đang thiếu bản vá bảo mật. cập nhật lên { $version } trở lên.

journal.window.security.notice.device.named.title = có bản cập nhật bảo mật cho ứng dụng solstone trên "{ $device_name }"

journal.window.security.notice.device.unnamed.title = có bản cập nhật bảo mật cho ứng dụng solstone trên một thiết bị của bạn

journal.window.security.notice.journal.title = có bản cập nhật bảo mật cho nhật ký của bạn

journal.window.security.notice.restart.title = khởi động lại để hoàn tất bản cập nhật bảo mật

journal.window.import.detail.merge.choices.hidden = địa điểm hoặc tên mà bạn đã ẩn trong tệp nén cũng được ẩn ở đây.
