journal.setup.installer.cleanup.failed = không dọn được việc cho phép trình cài đặt chạy: { $error }

journal.setup.installer.control.timed.out = hết thời gian chờ điều khiển trình cài đặt

journal.setup.installer.control.unavailable = điều khiển trình cài đặt không có sẵn

journal.setup.installer.directory.unavailable = thư mục trình cài đặt không có sẵn

journal.setup.installer.exited = trình cài đặt đã thoát trước khi được cho chạy ({ $code })

journal.setup.installer.identity.unavailable = danh tính trình cài đặt không có sẵn

journal.setup.installer.job.authority = quyền đối với Job của trình cài đặt không có sẵn

journal.setup.installer.job.cleanup = không dọn được Job của trình cài đặt: { $error }

journal.setup.installer.lease.busy = quyền giữ tạm của trình cài đặt đang bận

journal.setup.installer.process.identity.invalid = danh tính tiến trình của trình cài đặt không hợp lệ

journal.setup.installer.process.identity.unavailable = danh tính tiến trình của trình cài đặt không có sẵn

journal.setup.installer.process.observation.unavailable = ghi nhận tiến trình của trình cài đặt không có sẵn

journal.setup.installer.registry.unavailable = sổ đăng ký trình cài đặt không có sẵn

journal.setup.installer.still.running = trình cài đặt vẫn đang chạy

journal.setup.installer.stopped = trình cài đặt đã dừng

journal.setup.installer.timed.out = hết thời gian chờ cho phép trình cài đặt chạy

journal.setup.installer.tree.not.reaped = chưa dọn được cây tiến trình: { $reason }; survivors={ $survivors }

journal.setup.service.failed = không khởi động được dịch vụ (mã thoát { $status })

journal.setup.step.exit = bước { $step } đã thoát với mã { $status }

journal.setup.step.failed = bước không thành công

journal.setup.step.timeout = bước { $step } hết thời gian chờ sau { $seconds } giây

journal.setup.step.warning = cảnh báo ở bước thiết lập

journal.setup.welcome.body = ứng dụng { $platform_name } nhận những gì bạn chia sẻ với ứng dụng, và tất cả đi vào nhật ký của bạn.

journal.setup.welcome.speech.waits = chưa chuyển được lời nói { $language } thành văn bản nên các bản ghi âm của bạn đang chờ trong nhật ký. nhật ký sẽ tự động chép lời khi tính năng này sẵn sàng cho nhật ký của bạn.

journal.setup.welcome.title = chào mừng bạn đến với { $platform_name }.

journal.window.describe.notification.blocked.chatgpt.not.eligible = không dùng được tài khoản ChatGPT này để suy nghĩ. chọn nhà cung cấp khác trên trang suy nghĩ

journal.window.describe.notification.blocked.chatgpt.sign.in.required = đã đăng xuất khỏi ChatGPT. đăng nhập lại trên trang suy nghĩ

journal.window.describe.notification.blocked.confidential.access.ended = xử lý bảo mật không còn hoạt động cho nhật ký này. mở trang suy nghĩ để xem lý do

journal.window.describe.notification.blocked.provider.key.invalid = nhà cung cấp AI đã từ chối khóa của bạn. kiểm tra lại trên trang suy nghĩ

journal.window.describe.notification.blocked.provider.key.missing = nhà cung cấp AI của bạn cần có khóa. thêm khóa trên trang suy nghĩ

journal.window.describe.notification.blocked.title = đã tạm dừng mô tả màn hình

journal.window.location.day.area.unnamed = không có thị trấn có tên nào ở gần ({ $area })

journal.window.location.day.checkin = một lượt check-in { $location }, đăng { $time }.

journal.window.location.day.empty = đã giữ lại vị trí, nhưng không xác định được tên cho điểm vị trí nào.

journal.window.location.day.heading = vị trí ngày { $date }

journal.window.location.day.instant = lúc { $time }

journal.window.location.day.moment = { $date } lúc { $clock }

journal.window.location.day.nearby.list = gần { $leading } và { $last }

journal.window.location.day.place.context = { $specific }; { $broader }

journal.window.location.day.place.inside = tại { $place } ở { $inside }

journal.window.location.day.place.named = tại { $owner_name } (địa điểm bạn đã đặt tên); { $location }

journal.window.location.day.readings.area = { $quantity ->
   *[other] điểm vị trí { $area }, { $when }: { $count } điểm vị trí từ { $device }.
}

journal.window.location.day.readings.area.approximate = { $quantity ->
   *[other] điểm vị trí { $area }, { $when }: { $count } điểm vị trí gần đúng từ { $device }.
}

journal.window.location.day.readings.unlocated = { $quantity ->
   *[other] điểm vị trí, { $when }: { $count } điểm vị trí từ { $device }.
}

journal.window.location.day.readings.unlocated.approximate = { $quantity ->
   *[other] điểm vị trí, { $when }: { $count } điểm vị trí gần đúng từ { $device }.
}

journal.window.location.day.stay = một lần ở lại mà nhật ký của bạn tính ra từ { $count } điểm vị trí từ { $device } { $location }: điểm đầu { $first }, điểm cuối { $last }.

journal.window.location.day.visit = một lần ghé mà { $device } đã báo { $location }: { $arrival }, { $departure }.

journal.window.mcp.owner.diagnostic.activity.path = không đọc được log hoạt động: { $error }

journal.window.mcp.owner.diagnostic.facet.id = khía cạnh { $name } chưa có mã định danh cố định; chạy { $command_solstone_journal_backfill_facet_ids }

journal.window.mcp.owner.diagnostic.facet.read = không đọc được khía cạnh { $name }: { $error }

journal.window.mcp.owner.diagnostic.facet.unknown = không rõ khía cạnh { $name }

journal.window.mcp.owner.diagnostic.facets.list = không liệt kê được các khía cạnh đã khai báo: { $error }

journal.window.mcp.owner.diagnostic.label.ascii.control = không cho phép byte điều khiển { $literal_ascii }

journal.window.mcp.owner.diagnostic.label.boundary = nhãn phải bắt đầu và kết thúc bằng ký tự chữ hoặc số

journal.window.mcp.owner.diagnostic.label.disallowed.byte = chỉ cho phép chữ cái và chữ số { $literal_ascii }, dấu cách, ".", "_" và "-"

journal.window.mcp.owner.diagnostic.label.empty = nhãn không được để trống

journal.window.mcp.owner.diagnostic.label.too.long = nhãn tối đa 64 byte

journal.window.mcp.owner.diagnostic.oauth.binding.mismatch = yêu cầu { $literal_oauth } không khớp với giao dịch đã gắn

journal.window.mcp.owner.diagnostic.oauth.client.not.found = không tìm thấy máy khách { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.code.expired = mã cấp quyền { $literal_oauth } đã hết hạn

journal.window.mcp.owner.diagnostic.oauth.directory = không chuẩn bị được thư mục { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.entry.too.large = mục trong kho { $literal_oauth } vượt quá giới hạn kích thước

journal.window.mcp.owner.diagnostic.oauth.invalid.grant = quyền đã cấp { $literal_oauth } không hợp lệ

journal.window.mcp.owner.diagnostic.oauth.invalid.token = token { $literal_oauth } không hợp lệ

journal.window.mcp.owner.diagnostic.oauth.lock = không khóa được kho { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.malformed = kho { $literal_mcp } { $literal_oauth } sai định dạng

journal.window.mcp.owner.diagnostic.oauth.no.active.pairing = không có mã ghép nối nào đang hoạt động

journal.window.mcp.owner.diagnostic.oauth.pairing.locked = mã ghép nối đã bị khóa

journal.window.mcp.owner.diagnostic.oauth.pairing.mismatch = mã ghép nối không hợp lệ

journal.window.mcp.owner.diagnostic.oauth.permission = không lưu trữ được quyền đã chọn

journal.window.mcp.owner.diagnostic.oauth.quota = kho { $literal_oauth } đã đạt hạn mức

journal.window.mcp.owner.diagnostic.oauth.randomness = không lấy được đủ dữ liệu ngẫu nhiên { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.read = không đọc được kho { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.refresh.reused = token làm mới { $literal_oauth } đã được dùng lại

journal.window.mcp.owner.diagnostic.oauth.state.too.large = kho { $literal_oauth } vượt quá giới hạn kích thước

journal.window.mcp.owner.diagnostic.oauth.transaction.exhausted = giao dịch cấp quyền { $literal_oauth } đã hết lượt

journal.window.mcp.owner.diagnostic.oauth.transaction.expired = giao dịch cấp quyền { $literal_oauth } đã hết hạn

journal.window.mcp.owner.diagnostic.oauth.transaction.not.found = không tìm thấy giao dịch cấp quyền { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.unsupported.schema = kho { $literal_mcp } { $literal_oauth } có lược đồ không được hỗ trợ

journal.window.mcp.owner.diagnostic.oauth.write = không ghi được kho { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.permission.agent.state.fault = không xác định được trạng thái tạm dừng của tác nhân

journal.window.mcp.owner.diagnostic.permission.connection.not.found = không tìm thấy kết nối: { $key }

journal.window.mcp.owner.diagnostic.permission.directory = không chuẩn bị được thư mục quyền: { $error }

journal.window.mcp.owner.diagnostic.permission.invalid.connection.key = định dạng khóa kết nối không hợp lệ: { $key }

journal.window.mcp.owner.diagnostic.permission.lock = không khóa được kho quyền: { $error }

journal.window.mcp.owner.diagnostic.permission.malformed = quyền tại { $path } sai định dạng: { $reason }

journal.window.mcp.owner.diagnostic.permission.read = không đọc được quyền tại { $path }: { $error }

journal.window.mcp.owner.diagnostic.permission.unsupported.schema = phiên bản lược đồ { $schema } không được hỗ trợ tại { $path }

journal.window.mcp.owner.diagnostic.permission.write = không ghi được quyền: { $error }

journal.window.mcp.owner.diagnostic.token.directory = không chuẩn bị được thư mục token { $literal_mcp }: { $error }

journal.window.mcp.owner.diagnostic.token.duplicate.label = đã có bearer token cho nhãn { $label }

journal.window.mcp.owner.diagnostic.token.invalid.label = nhãn token không hợp lệ: { $error }

journal.window.mcp.owner.diagnostic.token.invalid.token = bearer token không hợp lệ

journal.window.mcp.owner.diagnostic.token.lock = không khóa được kho token { $literal_mcp }: { $error }

journal.window.mcp.owner.diagnostic.token.malformed = kho token { $literal_mcp } sai định dạng: { $path }

journal.window.mcp.owner.diagnostic.token.not.found = không có bearer token nào cho nhãn { $label }

journal.window.mcp.owner.diagnostic.token.randomness = không lấy được đủ dữ liệu ngẫu nhiên cho bearer token

journal.window.mcp.owner.diagnostic.token.read = không đọc được { $path }: { $error }

journal.window.mcp.owner.diagnostic.token.unsupported.schema = kho token { $literal_mcp } có lược đồ { $schema } không được hỗ trợ: { $path }

journal.window.mcp.owner.diagnostic.token.write = không ghi được kho token { $literal_mcp }: { $error }

journal.window.more.agents.count = { $quantity ->
   *[other] { $count } đã kết nối
}

journal.window.more.coverage.start = từ { $date }

journal.window.more.dock.pins = thanh dưới cùng hiện hai màn hình được ghim đầu tiên.

journal.window.more.entities.count = { $quantity ->
   *[other] { $count } đã giữ
}

journal.window.more.field.label.filter.views = lọc màn hình

journal.window.more.field.placeholder.type.to.filter.views = nhập để lọc màn hình

journal.window.more.group.runs = cách nhật ký chạy

journal.window.more.group.shape = những gì bạn định hình

journal.window.more.imports.count = { $quantity ->
   *[other] { $count } bản nhập
}

journal.window.more.items.count = { $quantity ->
   *[other] { $count } mục
}

journal.window.more.page.heading.more = thêm

journal.window.more.pin.status.action.pin = { $view ->
    [agents] ghim tác nhân lên thanh bên
    [activities] ghim hoạt động lên thanh bên
    [backup] ghim sao lưu lên thanh bên
    [body] ghim cơ thể lên thanh bên
    [curation] ghim đề xuất lên thanh bên
    [entities] ghim thực thể lên thanh bên
    [health] ghim trạng thái lên thanh bên
    [home] ghim mục "hôm nay" lên thanh bên
    [import] ghim mục "nhập" lên thanh bên
    [map] ghim bản đồ lên thanh bên
    [more] ghim mục "thêm" lên thanh bên
    [network] ghim kết nối mạng lên thanh bên
    [search] ghim tìm kiếm lên thanh bên
    [settings] ghim cài đặt lên thanh bên
    [sources] ghim nguồn lên thanh bên
    [speakers] ghim người nói lên thanh bên
    [stats] ghim thống kê lên thanh bên
    [support] ghim hỗ trợ lên thanh bên
    [thinking] ghim suy nghĩ lên thanh bên
    [transcripts] ghim bản chép lời lên thanh bên
    [year] ghim mục "năm" lên thanh bên
   *[other] ghim { $view_name } lên thanh bên
}

journal.window.more.pin.status.action.unpin = { $view ->
    [agents] bỏ ghim tác nhân khỏi thanh bên
    [activities] bỏ ghim hoạt động khỏi thanh bên
    [backup] bỏ ghim sao lưu khỏi thanh bên
    [body] bỏ ghim cơ thể khỏi thanh bên
    [curation] bỏ ghim đề xuất khỏi thanh bên
    [entities] bỏ ghim thực thể khỏi thanh bên
    [health] bỏ ghim trạng thái khỏi thanh bên
    [home] bỏ ghim mục "hôm nay" khỏi thanh bên
    [import] bỏ ghim mục "nhập" khỏi thanh bên
    [map] bỏ ghim bản đồ khỏi thanh bên
    [more] bỏ ghim mục "thêm" khỏi thanh bên
    [network] bỏ ghim kết nối mạng khỏi thanh bên
    [search] bỏ ghim tìm kiếm khỏi thanh bên
    [settings] bỏ ghim cài đặt khỏi thanh bên
    [sources] bỏ ghim nguồn khỏi thanh bên
    [speakers] bỏ ghim người nói khỏi thanh bên
    [stats] bỏ ghim thống kê khỏi thanh bên
    [support] bỏ ghim hỗ trợ khỏi thanh bên
    [thinking] bỏ ghim suy nghĩ khỏi thanh bên
    [transcripts] bỏ ghim bản chép lời khỏi thanh bên
    [year] bỏ ghim mục "năm" khỏi thanh bên
   *[other] bỏ ghim { $view_name } khỏi thanh bên
}

journal.window.more.review.count = { $quantity ->
   *[other] { $count } cần xem lại
}

journal.window.more.suggestions.pending = { $count }{ $slot1 }cần xem lại

journal.window.more.text.no.devices.yet = chưa có thiết bị

journal.window.more.text.none.yet = chưa có

journal.window.more.text.not.set.up.yet = chưa thiết lập

journal.window.more.text.nothing.to.review = không có gì cần xem lại

journal.window.more.text.nothing.yet = chưa có gì

journal.window.more.tiles.state.counts = { $quantity ->
   *[other] { $count } ô
}

journal.window.more.tiles.state.empty = chưa có

journal.window.more.tiles.state.suggested = { $quantity ->
   *[other] { $count } đang chờ
}

journal.window.more.tiles.state.updates = { $quantity ->
   *[other] { $count } bản cập nhật
}

journal.window.more.tooltip.always.in.the.side.rail = luôn có trên thanh bên

journal.window.more.unfinished.heading = tiếp tục chỗ đang làm dở

journal.window.more.unfinished.position = { $at } trên { $of }

journal.window.more.visible.text.couldn.t.save.that.try.again = không lưu được mục đó. thử lại.

journal.window.more.visible.text.every.view.your.journal.has.what = mọi màn hình trong nhật ký của bạn: mỗi màn hình hiện gì và nội dung đến từ đâu.

journal.window.more.visible.text.no.views.match.that = không có màn hình nào khớp.

journal.window.more.window.explanation.fix.and.tidy.what.it.keeps = sửa và sắp xếp lại những gì nhật ký giữ

journal.window.more.window.explanation.set.it.up.and.keep.it = thiết lập và giữ cho nhật ký chạy

journal.window.more.window.explanation.what.your.journal.keeps = những gì nhật ký của bạn giữ

journal.window.more.window.explanation.your.days.as.your.journal.holds = các ngày của bạn, theo cách nhật ký giữ

journal.window.speakers.accessible.name.apply.assignment = áp dụng việc gán người nói

journal.window.speakers.accessible.name.apply.correction = áp dụng sửa đổi

journal.window.speakers.accessible.name.assign.speaker = gán người nói

journal.window.speakers.accessible.name.correct.attribution = sửa người nói

journal.window.speakers.accessible.name.dismiss = bỏ qua

journal.window.speakers.accessible.name.find.a.voice.by.name = tìm giọng nói theo tên

journal.window.speakers.accessible.name.segments = đoạn

journal.window.speakers.accessible.name.sort.voices = sắp xếp giọng nói

journal.window.speakers.attribution.attribution.response.a.required.field.is.missing = thiếu trường bắt buộc.

journal.window.speakers.attribution.attribution.response.detail.attribution.is.not.medium.confidence = việc gán người nói không ở mức độ tin cậy trung bình

journal.window.speakers.attribution.attribution.response.detail.choose.two.different.speakers = chọn hai người nói khác nhau.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.hidden = thực thể "{ $speaker }" đã bị ẩn

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.not.a.person = thực thể "{ $speaker }" không phải là người. chọn một người có sẵn chưa bị ẩn.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.not.found = không tìm thấy thực thể "{ $speaker }"

journal.window.speakers.attribution.attribution.response.detail.invalid.day.format = định dạng ngày không hợp lệ

journal.window.speakers.attribution.attribution.response.detail.invalid.segment.key.or.stream = khóa đoạn hoặc luồng dữ liệu không hợp lệ

journal.window.speakers.attribution.attribution.response.detail.invalid.stream = luồng dữ liệu không hợp lệ

journal.window.speakers.attribution.attribution.response.detail.invalid.stream.layout = bố cục luồng dữ liệu không hợp lệ

journal.window.speakers.attribution.attribution.response.detail.missing.required.fields = thiếu trường bắt buộc

journal.window.speakers.attribution.attribution.response.detail.no.data.provided = không có dữ liệu gửi kèm

journal.window.speakers.attribution.attribution.response.detail.no.speaker.labels.found = không tìm thấy nhãn người nói

journal.window.speakers.attribution.attribution.response.detail.pick.a.different.sentence.with.an = chọn câu khác có vectơ nhúng.

journal.window.speakers.attribution.attribution.response.detail.pick.a.sentence.without.a.speaker = chọn câu chưa có người nói.

journal.window.speakers.attribution.attribution.response.detail.regex.input.was.not.a.string = đầu vào regex không phải là chuỗi

journal.window.speakers.attribution.attribution.response.detail.request.body.must.be.a.json = nội dung yêu cầu phải là đối tượng JSON

journal.window.speakers.attribution.attribution.response.detail.sentence.embedding.not.found = không tìm thấy vectơ nhúng của câu

journal.window.speakers.attribution.attribution.response.detail.sentence.has.no.speaker.assignment.yet = câu chưa được gán người nói

journal.window.speakers.attribution.attribution.response.detail.sentence.not.found.in.labels = không tìm thấy câu trong nhãn

journal.window.speakers.attribution.attribution.response.detail.source.was.not.a.string = nguồn không phải là chuỗi

journal.window.speakers.attribution.attribution.response.detail.unknown.owner.contamination.reason.reason = không rõ lý do có lẫn giọng nói của bạn:{ $slot1 }{ $reason }

journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and = chọn ngày, luồng dữ liệu và đoạn hợp lệ, rồi chọn một câu.

journal.window.speakers.attribution.attribution.response.detail.use.one.file.name.without.a = chỉ dùng một tên tệp, không kèm đường dẫn

journal.window.speakers.attribution.attribution.response.one.of.those.values.couldn.t = không dùng được một trong các giá trị đó.

journal.window.speakers.attribution.attribution.response.source.name.is.invalid = tên nguồn không hợp lệ.

journal.window.speakers.attribution.attribution.response.that.change.couldn.t.be.applied = không áp dụng được thay đổi đó vì câu không ở đúng trạng thái.

journal.window.speakers.attribution.attribution.response.that.day.couldn.t.be.used = không dùng được ngày đó.

journal.window.speakers.attribution.attribution.response.that.json.request.couldn.t.be = không đọc được yêu cầu JSON đó.

journal.window.speakers.attribution.attribution.response.that.request.didn.t.finish = yêu cầu đó không hoàn tất.

journal.window.speakers.attribution.attribution.response.that.request.had.no.data.in = yêu cầu đó không có dữ liệu.

journal.window.speakers.attribution.attribution.response.that.segment.or.stream.couldn.t = không dùng được đoạn hoặc luồng dữ liệu đó.

journal.window.speakers.attribution.attribution.response.that.sentence.couldn.t.be.found = không tìm thấy câu đó. thử tải lại trang.

journal.window.speakers.attribution.attribution.response.that.speaker.command.can.t.run = chưa chạy được lệnh người nói đó cho đến khi giọng nói của bạn được thiết lập.

journal.window.speakers.attribution.attribution.response.that.speaker.command.couldn.t.run = không chạy được lệnh người nói đó vì danh tính chủ của nhật ký cần bạn xem.

journal.window.speakers.attribution.attribution.response.that.speaker.command.didn.t.finish = lệnh người nói đó không hoàn tất.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.found = không tìm thấy người nói đó.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used = không dùng được người nói đó vì đã bị ẩn.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used.variant2 = không dùng được người nói đó vì không phải là người.

journal.window.speakers.attribution.attribution.response.that.speaker.review.couldn.t.be = không tải được lượt xem lại người nói đó.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved = không lưu được giọng nói đó vì quá giống giọng nói của bạn.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved.variant2 = không lưu được giọng nói đó vì mẫu giọng nói của bạn cần bạn xem.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.updated = không cập nhật được giọng nói đó lúc này vì đang bận. thử lại sau một lát.

journal.window.speakers.attribution.attribution.response.those.speaker.attributions.couldn.t.be = không cập nhật được các lượt gán người nói đó lúc này vì đang bận. thử lại sau một lát.

journal.window.speakers.button.label.all = tất cả

journal.window.speakers.button.label.confirm = xác nhận ✓

journal.window.speakers.button.label.corrections = chỉnh sửa

journal.window.speakers.button.label.load.more.segments = tải thêm đoạn

journal.window.speakers.button.label.look.for.new.voices = tìm giọng nói chưa đặt tên

journal.window.speakers.button.label.needs.review = cần xem lại

journal.window.speakers.button.label.show.sentences.and.details = hiện câu và chi tiết

journal.window.speakers.cli.owner.candidate.guidance = xác nhận mẫu giọng nói được đề xuất này nếu là giọng nói của bạn.

journal.window.speakers.cli.suggest.candidate.pair = cặp người nói được đề xuất: độ tương đồng { $similarity } ({ $source_intervals } so với { $target_intervals } khoảng)

journal.window.speakers.cli.suggest.empty = không tìm thấy đề xuất chọn lọc người nói nào.

journal.window.speakers.cli.suggest.import.linkable = { $meetings_quantity ->
   *[other]
        sẵn sàng liên kết: { $name } ({ $entity_id }), được nhắc đến trong { $meetings } cuộc họp
          ngày: { $days }
}

journal.window.speakers.cli.suggest.low.confidence = rà soát độ tin cậy thấp: { $day }/{ $segment_key }: { $medium } trên { $total } nhãn ở mức trung bình hoặc chưa giải quyết

journal.window.speakers.confidence.accessible = { $confidence ->
    [high] độ tin cậy cao
   *[medium] độ tin cậy trung bình
}

journal.window.speakers.confidence.label = { $confidence ->
    [high] cao
   *[medium] trung bình
}

journal.window.speakers.copy.action.not.now = để sau

journal.window.speakers.copy.action.retry = thử lại

journal.window.speakers.copy.action.set.aside = để riêng

journal.window.speakers.copy.action.who.is.this = đây là ai?

journal.window.speakers.copy.anchor = trong nhật ký của bạn

journal.window.speakers.copy.anchor.has.voice = trong nhật ký của bạn · đã có giọng nói

journal.window.speakers.copy.check.name.error = không kiểm tra được tên này. thử lại.

journal.window.speakers.copy.correct.scope = đã sửa dòng này.

journal.window.speakers.copy.discovery.error = không tìm được giọng nói chưa đặt tên lúc này.

journal.window.speakers.copy.exit.not.person = không phải người

journal.window.speakers.copy.exit.off.list = gỡ giọng nói này khỏi danh sách

journal.window.speakers.copy.filter.by.prefix = đang lọc theo:

journal.window.speakers.copy.filter.no.segments.today = không có đoạn nào cho người nói này trong ngày này

journal.window.speakers.copy.grid.activity.one = đoạn, không có gì cần xem lại

journal.window.speakers.copy.grid.activity.other = đoạn, không có gì cần xem lại

journal.window.speakers.copy.grid.body = những ngày còn dòng cần đặt tên hoặc xem lại

journal.window.speakers.copy.grid.title = đoạn cần xem lại

journal.window.speakers.copy.grid.unit.none = ngày yên ắng

journal.window.speakers.copy.grid.unit.one = đoạn cần xem lại

journal.window.speakers.copy.grid.unit.other = đoạn cần xem lại

journal.window.speakers.copy.keep.separate.confirm = đúng, người mới

journal.window.speakers.copy.load.error = không tải được giọng nói này. thử lại.

journal.window.speakers.copy.near.match.band = đã có trong nhật ký của bạn?

journal.window.speakers.copy.not.person.off.list.done = đã hiểu, không phải người. giọng nói này đã ra khỏi danh sách và sẽ quay lại nếu xuất hiện thêm nhiều lần.

journal.window.speakers.copy.off.list.done = giọng nói này đã ra khỏi danh sách và sẽ quay lại nếu xuất hiện thêm nhiều lần.

journal.window.speakers.copy.overview.card.last.heard.prefix = lần cuối có trong nhật ký

journal.window.speakers.copy.overview.card.samples.label = mẫu

journal.window.speakers.copy.overview.card.segments.label = đoạn

journal.window.speakers.copy.overview.card.streams.prefix = luồng

journal.window.speakers.copy.overview.cohesion.labels.item1 = đang học

journal.window.speakers.copy.overview.cohesion.labels.item2 = mới bắt đầu

journal.window.speakers.copy.overview.cohesion.labels.item3 = đang tốt lên

journal.window.speakers.copy.overview.cohesion.labels.item4 = tốt

journal.window.speakers.copy.overview.cohesion.labels.item5 = rất tốt

journal.window.speakers.copy.overview.cohesion.labels.item6 = ổn định

journal.window.speakers.copy.overview.cohesion.unmeasured = chưa đo

journal.window.speakers.copy.overview.known.voices.empty = chưa học được giọng nói nào của người khác. khi cùng một giọng nói xuất hiện qua vài đoạn, người đó sẽ hiện ở đây. bạn cũng có thể gắn nhãn giọng nói thủ công trong bất kỳ đoạn nào.

journal.window.speakers.copy.overview.known.voices.header = giọng nói đã biết

journal.window.speakers.copy.overview.known.voices.quality.hint = các chấm cho biết những mẫu đã lưu nghe giống nhau đến đâu.

journal.window.speakers.copy.overview.known.voices.sorts.item1 = gần đây

journal.window.speakers.copy.overview.known.voices.sorts.item2 = nhiều mẫu nhất

journal.window.speakers.copy.overview.known.voices.sorts.item3 = theo bảng chữ cái

journal.window.speakers.copy.overview.new.voices.header = giọng nói chưa đặt tên

journal.window.speakers.copy.overview.owner.build.from.tags.label = lưu giọng nói của tôi

journal.window.speakers.copy.overview.owner.built.prefix = đã tạo

journal.window.speakers.copy.overview.owner.built.unknown = không rõ

journal.window.speakers.copy.overview.owner.cohesion.label = độ nhất quán

journal.window.speakers.copy.overview.owner.help.label = dạy nhận giọng nói

journal.window.speakers.copy.overview.owner.progress.unknown = tiến độ học không có sẵn

journal.window.speakers.copy.overview.owner.refreshed.prefix = đã làm mới

journal.window.speakers.copy.overview.owner.samples.cap.suffix = (giới hạn số mẫu)

journal.window.speakers.copy.overview.owner.samples.label = mẫu giọng nói

journal.window.speakers.copy.overview.owner.status.error = không tải được trạng thái giọng nói

journal.window.speakers.copy.overview.owner.streams.label = nơi giọng nói này xuất hiện

journal.window.speakers.copy.overview.owner.streams.unknown = chưa xác định

journal.window.speakers.copy.overview.quality.error.heading = không tải được chất lượng giọng nói

journal.window.speakers.copy.overview.quality.header = chất lượng giọng nói

journal.window.speakers.copy.overview.quality.high.label = đã đặt tên

journal.window.speakers.copy.overview.quality.medium.label = tên đề xuất, cần xem lại

journal.window.speakers.copy.overview.quality.prebootstrap = giọng nói của bạn vẫn đang học

journal.window.speakers.copy.overview.quality.unlabeled.label = chưa có tên

journal.window.speakers.copy.overview.quality.unreadable.warning = không đọc được một số tệp người nói trên máy

journal.window.speakers.copy.overview.today.link.label = lượt xem lại hôm nay →

journal.window.speakers.copy.overview.your.voice.confirmed = đã xác nhận

journal.window.speakers.copy.overview.your.voice.header = giọng nói của bạn

journal.window.speakers.copy.overview.your.voice.learning = chưa xác nhận

journal.window.speakers.copy.owner.build.failed = không lưu được giọng nói của bạn. thử lại sau một lát.

journal.window.speakers.copy.owner.candidate.effect = nếu là bạn, các cuộc trò chuyện trước sẽ hiện lời của bạn là "bạn". người và lời kể trong các hoạt động từ hôm nay và 7 ngày qua sẽ được viết lại cho khớp; các hoạt động cũ hơn giữ nguyên như đã viết.

journal.window.speakers.copy.owner.candidate.title = đây có phải giọng nói của bạn?

journal.window.speakers.copy.owner.choose.heading = giọng nói đã lưu có chỗ chưa đúng?

journal.window.speakers.copy.owner.confirm.label = đúng, đó là tôi

journal.window.speakers.copy.owner.confirmed.summary = nhật ký của bạn dùng giọng nói đã lưu để gắn nhãn lời của bạn trong các cuộc trò chuyện trước và mới.

journal.window.speakers.copy.owner.identity.needed = thêm tên của bạn trong cài đặt để nhật ký biết giọng nói nào là của bạn.

journal.window.speakers.copy.owner.identity.needed.label = thêm tên của tôi

journal.window.speakers.copy.owner.not.ready.needs.more = nhật ký của bạn tìm giọng nói của bạn mỗi ngày và hỏi khi tìm thấy. bạn cũng có thể dạy ngay bây giờ.

journal.window.speakers.copy.owner.not.ready.short.or.mixed = đến nay các câu nói của bạn phần lớn còn ngắn hoặc lẫn giọng nói khác, nên dạy nhận giọng nói sẽ giúp ích nhất.

journal.window.speakers.copy.owner.redo.body = đánh dấu các câu nói dài hơn do bạn nói, rồi chọn "cập nhật giọng nói của tôi". giọng nói đã lưu chỉ đổi nếu các câu mới khớp đủ sát và qua kiểm tra chất lượng.

journal.window.speakers.copy.owner.redo.done = đã cập nhật giọng nói của bạn

journal.window.speakers.copy.owner.redo.label = dạy nhận lại giọng nói của tôi

journal.window.speakers.copy.owner.redo.not.enough = dạy thêm vài câu nói dài hơn, rồi cập nhật giọng nói của bạn.

journal.window.speakers.copy.owner.redo.refused = các câu bạn dạy chưa khớp đủ sát với giọng nói đã lưu nên nhật ký vẫn giữ nguyên bản cũ. nếu đã lưu nhầm giọng nói của người khác hoặc giọng nói của bạn thay đổi, gỡ giọng nói đã lưu trước rồi dạy lại.

journal.window.speakers.copy.owner.redo.refused.quality = các câu bạn dạy không đạt kiểm tra chất lượng để thay thế giọng nói đã lưu nên nhật ký vẫn giữ nguyên bản cũ. thử lại với nhiều câu dài hơn chỉ có mình bạn nói.

journal.window.speakers.copy.owner.redo.refused.title = giọng nói đã lưu không thay đổi

journal.window.speakers.copy.owner.redo.save.label = cập nhật giọng nói của tôi

journal.window.speakers.copy.owner.redo.title = dạy nhận lại giọng nói của bạn

journal.window.speakers.copy.owner.redo.unchanged = giọng nói của bạn đã khớp với những gì bạn dạy nên không có gì thay đổi.

journal.window.speakers.copy.owner.refine.desc = dạy lại giúp nhận giọng nói chính xác hơn. giọng nói đã lưu chỉ đổi nếu những gì bạn dạy khớp đủ sát và qua kiểm tra chất lượng.

journal.window.speakers.copy.owner.refine.title = giọng nói đã lưu đúng là bạn, chỉ hay bị sót

journal.window.speakers.copy.owner.reject.label = không, không phải tôi

journal.window.speakers.copy.owner.relabel.done = giờ các cuộc trò chuyện trước đã hiện rõ câu nào là của bạn.

journal.window.speakers.copy.owner.relabel.scope = người và lời kể trong các hoạt động từ hôm nay và 7 ngày qua sẽ được viết lại cho khớp; các hoạt động cũ hơn giữ nguyên như đã viết. từ giờ, các cuộc trò chuyện mới hiện lời của bạn là "bạn".

journal.window.speakers.copy.owner.relabel.started = đã lưu giọng nói của bạn. nhật ký đang gắn nhãn lại các cuộc trò chuyện trước qua mọi tháng, và bạn có thể rời trang này.

journal.window.speakers.copy.owner.relabel.waiting = các cuộc trò chuyện trước sẽ cập nhật trong vòng một ngày.

journal.window.speakers.copy.owner.replace.desc = gỡ giọng nói đã lưu trước, rồi dạy nhận giọng nói của bạn. nhãn người nói tự động sẽ tạm xóa cho đến khi bạn dạy nhận giọng nói mới.

journal.window.speakers.copy.owner.replace.title = đã lưu nhầm giọng nói người khác, hoặc muốn làm lại từ đầu

journal.window.speakers.copy.owner.reveal.close.label = tiếp tục

journal.window.speakers.copy.owner.reveal.title = đã xác nhận giọng nói của bạn

journal.window.speakers.copy.owner.teach.body = gắn nhãn các câu nói dài hơn do bạn nói. khi đạt kiểm tra chất lượng, giọng nói của bạn tự lưu và bắt đầu gắn nhãn lại các cuộc trò chuyện trước qua mọi tháng.

journal.window.speakers.copy.owner.teach.busy = đang bận cập nhật giọng nói; thử câu tiếp theo sau một lát

journal.window.speakers.copy.owner.teach.empty = chưa có câu nào từ hai tuần qua sẵn sàng để dạy

journal.window.speakers.copy.owner.teach.exhausted.title = tạm thế là hết

journal.window.speakers.copy.owner.teach.failed = không hoàn tất cập nhật giọng nói; thử câu khác sau một lát

journal.window.speakers.copy.owner.teach.instead.label = thay vào đó, dạy nhận giọng nói của tôi

journal.window.speakers.copy.owner.teach.loading = đang tìm các câu nói có thể dạy…

journal.window.speakers.copy.owner.teach.mine.label = đó là tôi

journal.window.speakers.copy.owner.teach.not.me.label = không phải tôi

journal.window.speakers.copy.owner.teach.not.me.response = ok, sang câu tiếp theo

journal.window.speakers.copy.owner.teach.partial = không đưa được một số bản ghi âm gần đây vào

journal.window.speakers.copy.owner.teach.pause.label = tạm dừng

journal.window.speakers.copy.owner.teach.paused = đã tạm dừng việc dạy

journal.window.speakers.copy.owner.teach.refused.title = chưa sẵn sàng

journal.window.speakers.copy.owner.teach.skip.label = bỏ qua lúc này

journal.window.speakers.copy.owner.teach.start.label = bắt đầu dạy

journal.window.speakers.copy.owner.teach.title = dạy nhận giọng nói của bạn

journal.window.speakers.copy.owner.undo.cancel.label = giữ giọng nói đã lưu

journal.window.speakers.copy.owner.undo.confirm.body = thao tác này gỡ vĩnh viễn giọng nói đã lưu và xóa nhãn người nói tự động trong các cuộc trò chuyện trước, kể cả của người khác, cho đến khi bạn dạy nhận giọng nói mới.

journal.window.speakers.copy.owner.undo.confirm.label = gỡ giọng nói đã lưu

journal.window.speakers.copy.owner.undo.confirm.safe = bản ghi âm, nhãn bạn tự đặt và giọng nói đã lưu của người khác vẫn còn nguyên vẹn. lần dạy nhận giọng nói tiếp theo sẽ tự động gắn nhãn lại các dòng khớp giọng nói qua mọi tháng.

journal.window.speakers.copy.owner.undo.confirm.title = gỡ giọng nói đã lưu của bạn?

journal.window.speakers.copy.owner.undo.done = đã gỡ giọng nói đã lưu. dạy nhận giọng nói ngay bây giờ để nhật ký tự động gắn nhãn lại các dòng khớp giọng nói qua mọi tháng.

journal.window.speakers.copy.owner.undo.failed = không gỡ được giọng nói của bạn. thử lại sau một lát.

journal.window.speakers.copy.owner.undo.fold.item1 = nhật ký sẽ không tự động đề xuất lại giọng nói đã gỡ.

journal.window.speakers.copy.owner.undo.fold.item2 = các tên đoán từ lời nói (không có giọng nói đã lưu) vẫn bị xóa, trừ khi bạn làm lại những ngày đó.

journal.window.speakers.copy.owner.undo.fold.item3 = bài tổng hợp hoạt động từ hôm nay và 7 ngày qua sẽ tự cập nhật; bài cũ hơn giữ nguyên như đã viết, trừ khi bạn làm lại những ngày đó.

journal.window.speakers.copy.owner.undo.fold.item4 = bạn không cần xuất trước: không có thao tác nào ở đây gỡ bản ghi âm hay bản chép lời, và nhập bản xuất chỉ thêm vào nhật ký chứ không quay lại bản cũ.

journal.window.speakers.copy.owner.undo.fold.summary = bài tổng hợp cũ hơn, tên đoán và bản xuất

journal.window.speakers.copy.owner.undo.hold.note = "dạy nhận giọng nói" sẽ sẵn sàng lại khi việc này xong, và bạn có thể rời trang trong lúc đang xóa nhãn.

journal.window.speakers.copy.owner.undo.label = gỡ giọng nói đã lưu

journal.window.speakers.copy.owner.undo.running.heading = đang xóa nhãn người nói tự động

journal.window.speakers.copy.play.from.here.label = phát từ đây

journal.window.speakers.copy.preview.back = quay lại

journal.window.speakers.copy.preview.body.fresh = ở mọi nơi giọng nói này xuất hiện, trong mọi cuộc trò chuyện, cả trước đây và từ giờ trở đi.

journal.window.speakers.copy.receipt.undo = hoàn tác

journal.window.speakers.copy.sample.unavailable = mẫu này không có sẵn

journal.window.speakers.copy.sample.unverified.evidence = bằng chứng chưa xác minh

journal.window.speakers.copy.search.error = không tìm được trong danh sách người. thử lại.

journal.window.speakers.copy.search.label = người khác

journal.window.speakers.copy.search.placeholder = tìm trong danh sách người

journal.window.speakers.copy.sheet.title = có giọng nói xuất hiện nhiều lần

journal.window.speakers.copy.shelf.candidates = những người này có mặt quanh giọng nói này:

journal.window.speakers.copy.shelf.mentions = cũng ở gần đây, từ các tên được nhắc quanh giọng nói này:

journal.window.speakers.copy.shelf.no.evidence = không có ai khác quanh giọng nói này. tìm trong danh sách người:

journal.window.speakers.copy.this.is.me = đây là tôi

journal.window.speakers.copy.this.is.me.guidance = bạn dạy nhận giọng nói của bạn trong thẻ "giọng nói của bạn" trên trang này, tách riêng với giọng nói của người khác.

journal.window.speakers.copy.this.is.me.jump = đi tới giọng nói của bạn

journal.window.speakers.copy.tr.not.in.new.voices = giọng nói này chưa nằm trong "giọng nói chưa đặt tên". giọng nói này cần xuất hiện thêm vài lần.

journal.window.speakers.copy.undo.done = đã hoàn tác. giọng nói này đã quay lại mục "giọng nói chưa đặt tên".

journal.window.speakers.copy.view.voice.samples = xem mẫu giọng nói

journal.window.speakers.day.discovery.more = { $count_quantity ->
   *[other] hiện thêm { $count }
}

journal.window.speakers.day.discovery.pattern.count = { $count_quantity ->
   *[other] có { $count } giọng nói lặp lại chưa khớp với ai bạn đã đặt tên. nghe vài mẫu rồi đặt tên.
}

journal.window.speakers.day.discovery.unnamed.count = { $count_quantity ->
   *[other] giọng nói chưa đặt tên trong nhật ký ({ $count })
}

journal.window.speakers.day.up = quay lại người nói

journal.window.speakers.disclosure.label.why.not.yet = vì sao chưa?

journal.window.speakers.discovery.invalid.embeddings = đã bỏ qua một số mẫu giọng nói vì không dùng được.

journal.window.speakers.discovery.labels.busy = không cập nhật được nhãn người nói vì đang có bản cập nhật khác chạy.

journal.window.speakers.discovery.not.ran = chưa lần nào tìm giọng nói chưa đặt tên. dùng "tìm giọng nói chưa đặt tên" ở trên để bắt đầu.

journal.window.speakers.discovery.owner.identity.invalid = không bắt đầu được việc tìm giọng nói chưa đặt tên vì danh tính chủ của nhật ký cần bạn xem.

journal.window.speakers.discovery.owner.voice.unavailable = cần thiết lập giọng nói của bạn trước khi bắt đầu tìm giọng nói chưa đặt tên.

journal.window.speakers.discovery.sample.count = { $count_quantity ->
   *[other] { $count } mẫu
}

journal.window.speakers.discovery.segment.count = { $count_quantity ->
   *[other] { $count } đoạn
}

journal.window.speakers.discovery.unlabeled.count = { $count_quantity ->
   *[other] { $count } giọng nói
}

journal.window.speakers.discovery.unused.samples = { $samples_quantity ->
   *[other] không dùng được mẫu giọng nói ({ $samples })
}

journal.window.speakers.discovery.voice.changed = giọng nói đó đã thay đổi từ khi tải trang. thử tải lại trang.

journal.window.speakers.discovery.voice.not.found = không tìm thấy giọng nói đó. thử tải lại trang.

journal.window.speakers.discovery.voice.owner.unavailable = cần thiết lập giọng nói của bạn trước, để không bị đặt nhầm tên thành người khác.

journal.window.speakers.discovery.voice.principal = giọng nói của bạn được thiết lập riêng, không phải ở đây.

journal.window.speakers.discovery.voiceprint.busy = không cập nhật được giọng nói đó vì đang có bản cập nhật khác chạy.

journal.window.speakers.error.attribution.owner.identity.invalid = không thay đổi được việc gán người nói đó vì danh tính chủ của nhật ký cần bạn xem.

journal.window.speakers.error.change.conflict = không chạy được thay đổi người nói đó lúc này.

journal.window.speakers.error.change.not.found = không tìm thấy thay đổi người nói đó.

journal.window.speakers.error.change.one.way = không thể hoàn tác việc đặt tên một giọng nói.

journal.window.speakers.error.change.recoverable = thay đổi người nói đó chưa hoàn tất. thử lại sau một lát.

journal.window.speakers.error.change.repair.required = thay đổi người nói đó dừng giữa chừng và chưa hoàn tất được.

journal.window.speakers.error.configured.owner.identity.is.not.admitted = danh tính chủ của nhật ký không được chấp nhận

journal.window.speakers.error.embedding.too.similar.to.owner.voice.cannot.save = vectơ nhúng quá giống giọng nói của chủ của nhật ký; không lưu được

journal.window.speakers.error.files.busy = các tệp người nói đang bận. thử lại sau một lát.

journal.window.speakers.error.invalid.day.format = định dạng ngày không hợp lệ

journal.window.speakers.error.invalid.limit.offset.parameter = tham số limit/offset không hợp lệ

journal.window.speakers.error.invalid.month.format.expected.yyyymm = định dạng tháng không hợp lệ, cần YYYYMM

journal.window.speakers.error.invalid.sort.parameter = tham số sắp xếp không hợp lệ

journal.window.speakers.error.invalid.speaker.parameter = tham số người nói không hợp lệ

journal.window.speakers.error.naming.needs.request.id = cần phiên bản solstone mới hơn trên máy tính bạn chạy lệnh này. cập nhật solstone ở máy đó, hoặc chạy lại lệnh với --request-id và một giá trị bạn chưa dùng.

journal.window.speakers.error.no.transcript.found = không tìm thấy bản chép lời

journal.window.speakers.error.one.of.those.values.couldn.t.be.used = không dùng được một trong các giá trị đó.

journal.window.speakers.error.owner.confirm.identity.invalid = không xác nhận được giọng nói của chủ của nhật ký vì danh tính chủ của nhật ký cần bạn xem.

journal.window.speakers.error.owner.confirm.review.required = xác nhận mẫu giọng nói được đề xuất này trên trang người nói trong trình duyệt.

journal.window.speakers.error.speaker.quality.couldn.t.be.loaded.because.your.configured.owner.identity = không tải được chất lượng người nói vì danh tính chủ của nhật ký cần bạn xem.

journal.window.speakers.error.status.owner.identity.invalid = không tải được trạng thái người nói vì danh tính chủ của nhật ký cần bạn xem.

journal.window.speakers.error.task.conflict = tác vụ người nói đó đang chạy với tùy chọn khác.

journal.window.speakers.error.task.not.found = không tìm thấy tác vụ người nói đó.

journal.window.speakers.error.that.day.couldn.t.be.used = không dùng được ngày đó.

journal.window.speakers.error.that.month.couldn.t.be.used = không dùng được tháng đó.

journal.window.speakers.error.that.request.couldn.t.be.used = không dùng được yêu cầu đó.

journal.window.speakers.error.that.request.didn.t.finish = yêu cầu đó không hoàn tất.

journal.window.speakers.error.that.speaker.command.didn.t.finish = lệnh người nói đó không hoàn tất.

journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded = không tải được lượt xem lại người nói đó.

journal.window.speakers.error.voice.sentence.id.must.be.an.integer = voice_sentence_id phải là số nguyên

journal.window.speakers.error.wipe.busy = nhật ký của bạn đang bận xử lý bản ghi âm; thử lại sau một lát.

journal.window.speakers.error.wipe.held = không xóa hẳn được giọng nói của bạn lúc này nên chưa có gì bị xóa hẳn.

journal.window.speakers.error.your.owner.voice.couldn.t.be.loaded.because.your.configured.owner.identity = không tải được giọng nói của bạn vì danh tính chủ của nhật ký cần bạn xem.

journal.window.speakers.field.placeholder.find.a.voice.by.name = tìm giọng nói theo tên

journal.window.speakers.filter.clear = hiện tất cả người nói

journal.window.speakers.grid.all.named.count = { $quantity ->
   *[other] { $count } đoạn, không có gì cần xem lại
}

journal.window.speakers.grid.to.name.count = { $quantity ->
   *[other] { $count } đoạn cần xem lại
}

journal.window.speakers.heading.couldn.t.load.review = không tải được lượt xem lại

journal.window.speakers.heading.couldn.t.load.segments = không tải được đoạn

journal.window.speakers.heading.couldn.t.load.speakers = không tải được người nói

journal.window.speakers.heading.named.here = đã đặt tên ở đây

journal.window.speakers.heading.no.audio.sources = không có nguồn âm thanh

journal.window.speakers.heading.no.sentences.to.review = không có câu nào cần xem lại

journal.window.speakers.known.all.samples = { $samples_quantity ->
   *[other] xem { $samples } mẫu
}

journal.window.speakers.known.close.player = đóng trình phát

journal.window.speakers.known.count.sample.one = { $count }{ $slot1 }mẫu

journal.window.speakers.known.count.sample.other = { $count }{ $slot1 }mẫu

journal.window.speakers.known.count.segment.one = { $count }{ $slot1 }đoạn

journal.window.speakers.known.count.segment.other = { $count }{ $slot1 }đoạn

journal.window.speakers.known.fix.lines = sửa ai nói câu nào

journal.window.speakers.known.inactive = không dùng để khớp giọng nói

journal.window.speakers.known.listen = nghe

journal.window.speakers.known.not.them.remove = không phải { $name }, gỡ

journal.window.speakers.known.not.them.remove.unnamed = không phải người này, gỡ

journal.window.speakers.known.open.recording = mở bản ghi âm

journal.window.speakers.known.placeholder.count = { $count_quantity ->
   *[other] giọng nói vẫn dùng tên giữ chỗ ({ $count })
}

journal.window.speakers.known.sample.counter = mẫu { $current } trên { $total }

journal.window.speakers.known.sample.counter.capped = mẫu { $current } trên { $shown } (đã lưu { $total })

journal.window.speakers.known.sample.next = tiếp

journal.window.speakers.known.sample.prev = trước

journal.window.speakers.known.samples.empty = không tìm thấy mẫu giọng nói đã lưu.

journal.window.speakers.known.samples.error = không tải được mẫu giọng nói.

journal.window.speakers.known.samples.loading = đang tải mẫu giọng nói…

journal.window.speakers.known.search.empty = không có giọng nói đã biết nào khớp "{ $query }"

journal.window.speakers.known.show.all.count = { $count_quantity ->
   *[other] hiện { $count } giọng nói
}

journal.window.speakers.line.picked = { $name }, chưa lưu

journal.window.speakers.line.search.hint = nhập tên để tìm người khác

journal.window.speakers.line.search.more = { $count_quantity ->
   *[other] còn { $count } kết quả khớp. nhập tiếp để thu hẹp.
}

journal.window.speakers.media.error.file.not.found = tệp đó không có sẵn.

journal.window.speakers.media.error.invalid.path = không dùng được đường dẫn đó.

journal.window.speakers.named.line.count = { $count_quantity ->
   *[other] { $count } dòng
}

journal.window.speakers.notice.couldn.t.load.voice.samples = không tải được mẫu giọng nói.

journal.window.speakers.option.label.assign = gán…

journal.window.speakers.option.label.correct = sửa…

journal.window.speakers.owner.cooldown.until.day = sẽ không đề xuất lại giọng nói đó. nhật ký của bạn sẽ tìm lại giọng nói của bạn sau { $retry_day }, hoặc bạn có thể dạy ngay bây giờ.

journal.window.speakers.owner.line.labels.error.entity.store.unreadable = không đọc được các thực thể của nhật ký: { $detail }

journal.window.speakers.owner.line.labels.error.file.unreadable = không đọc được nhãn dòng của chủ của nhật ký cho đoạn này: { $detail }

journal.window.speakers.owner.line.labels.error.line.id.mismatch = dòng { $sentence_id } của { $audio_source } đang lưu với mã câu { $stored }, không phải số dòng tương ứng

journal.window.speakers.owner.line.labels.error.line.not.found = dòng { $sentence_id } không phải là dòng của { $audio_source }

journal.window.speakers.owner.line.labels.error.lock = nhãn dòng của chủ của nhật ký đang bận: { $detail }

journal.window.speakers.owner.line.labels.error.merge.recovery.pending = đang chờ khôi phục một lần gộp thực thể bị gián đoạn

journal.window.speakers.owner.line.labels.error.no.lines = chưa nêu dòng nào

journal.window.speakers.owner.line.labels.error.not.a.person = { $id } không phải là người

journal.window.speakers.owner.line.labels.error.owner.not.admitted = danh tính chủ của nhật ký chưa được xác lập

journal.window.speakers.owner.line.labels.error.person.hidden = người { $id } đã bị ẩn

journal.window.speakers.owner.line.labels.error.person.merged = { $id } đã được gộp vào { $successor }

journal.window.speakers.owner.line.labels.error.person.not.found = không tìm thấy người { $id }

journal.window.speakers.owner.line.labels.error.segment.unavailable = đoạn này không nhận được nhãn dòng của chủ của nhật ký: { $detail }

journal.window.speakers.owner.line.labels.error.source.unsupported = các màn hình bản chép lời của đoạn này không khớp về một nguồn âm thanh (nhãn: { $labelled }, trang bản chép lời: { $transcript_page })

journal.window.speakers.owner.line.labels.error.write = không ghi được nhãn dòng của chủ của nhật ký: { $detail }

journal.window.speakers.owner.line.labels.error.wrong.source = không gắn nhãn được các dòng của { $requested }; nguồn đã gắn nhãn của đoạn này là { $labelled }

journal.window.speakers.owner.recordings.audio.count = { $recordings_quantity ->
   *[other] { $recordings } bản ghi âm có âm thanh tính đến nay
}

journal.window.speakers.owner.redo.progress.note = { $required_quantity ->
   *[other] khi có { $required } câu nói dài hơn, chọn "cập nhật giọng nói của tôi". giọng nói đã lưu chỉ đổi nếu các câu mới khớp đủ sát và qua kiểm tra chất lượng.
}

journal.window.speakers.owner.relabel.incomplete = { $count_quantity ->
   *[other] đã cập nhật các cuộc trò chuyện trước, trừ { $count } bản ghi âm không cập nhật được.
}

journal.window.speakers.owner.relabel.progress = { $completed_quantity ->
   *[other] đang cập nhật các cuộc trò chuyện trước: { $completed } trên { $total_quantity ->
      *[other] { $total } bản ghi âm
   }
}

journal.window.speakers.owner.relabel.undo.progress = { $completed_quantity ->
   *[other] đang xóa nhãn người nói tự động: { $completed } trên { $total_quantity ->
      *[other] { $total } bản ghi âm đã cập nhật
   }
}

journal.window.speakers.owner.reveal.evidence.standard = bằng chứng tiêu chuẩn

journal.window.speakers.owner.reveal.evidence.strong = bằng chứng mạnh

journal.window.speakers.owner.reveal.stream.count = { $streams_quantity ->
   *[other] xuất hiện ở { $streams } nơi
}

journal.window.speakers.owner.status.error = không tải được trạng thái chủ của nhật ký: { $detail }

journal.window.speakers.owner.teach.progress.note = { $required_quantity ->
   *[other] gắn nhãn { $required } câu nói dài hơn do bạn nói. khi đạt kiểm tra chất lượng, giọng nói của bạn tự lưu và bắt đầu gắn nhãn lại các cuộc trò chuyện trước qua mọi tháng.
}

journal.window.speakers.owner.teaching.exhausted.progress = { $statements_quantity ->
   *[other] đã dạy { $statements } trên { $required_quantity ->
      *[other] { $required } câu nói dài hơn
   }
}

journal.window.speakers.owner.teaching.progress = { $statements_quantity ->
   *[other] { $statements } trên { $required_quantity ->
      *[other] { $required } câu nói dài hơn
   }
}

journal.window.speakers.owner.teaching.statements = { $statements_quantity ->
   *[other] đã dạy { $statements } câu nói
}

journal.window.speakers.owner.voice.sample.count = { $statements_quantity ->
   *[other] giọng nói này có trong { $statements } câu nói trong nhật ký của bạn. nghe thử mẫu trước khi quyết định.
}

journal.window.speakers.owner.write.owner.voice.error.detail.audio.sha256.must.be.a.non = audio_sha256 phải là mã băm hex không rỗng

journal.window.speakers.owner.write.owner.voice.error.detail.awareness.state.is.not.candidate = trạng thái awareness không phải là đề xuất

journal.window.speakers.owner.write.owner.voice.error.detail.candidate.version.mismatch.or.stale.generation = phiên bản đề xuất không khớp hoặc đề xuất đã cũ

journal.window.speakers.owner.write.owner.voice.error.detail.configured.owner.identity.is.not.admitted = danh tính chủ của nhật ký không được chấp nhận

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.day.format = định dạng ngày không hợp lệ

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.segment.key = khóa đoạn không hợp lệ

journal.window.speakers.owner.write.owner.voice.error.detail.missing.required.fields = thiếu trường bắt buộc

journal.window.speakers.owner.write.owner.voice.error.detail.no.candidate.available = không có đề xuất nào

journal.window.speakers.owner.write.owner.voice.error.detail.no.data.provided = không có dữ liệu gửi kèm

journal.window.speakers.owner.write.owner.voice.error.detail.no.owner.voice.is.saved = chưa lưu giọng nói của chủ của nhật ký

journal.window.speakers.owner.write.owner.voice.error.detail.owner.build.failed = không tạo được giọng nói của chủ của nhật ký

journal.window.speakers.owner.write.owner.voice.error.detail.request.body.must.be.a.json = nội dung yêu cầu phải là đối tượng JSON

journal.window.speakers.owner.write.owner.voice.error.detail.sample.hash.verification.failed = không xác minh được mã băm của mẫu

journal.window.speakers.owner.write.owner.voice.error.detail.sample.not.found.in.active.candidate = không tìm thấy mẫu trong các mẫu đề xuất đang hoạt động

journal.window.speakers.owner.write.owner.voice.error.detail.use.one.file.name.without.a = chỉ dùng một tên tệp, không kèm đường dẫn

journal.window.speakers.owner.write.owner.voice.guidance.owner.centroid.already.exists.run.solstone = đã có tâm cụm của chủ của nhật ký. chạy { $slot1 } để làm mới từ các nhãn thủ công hiện tại.

journal.window.speakers.owner.write.owner.voice.response.a.required.field.is.missing = thiếu trường bắt buộc.

journal.window.speakers.owner.write.owner.voice.response.source.name.is.invalid = tên nguồn không hợp lệ.

journal.window.speakers.owner.write.owner.voice.response.that.day.couldn.t.be.used = không dùng được ngày đó.

journal.window.speakers.owner.write.owner.voice.response.that.json.request.couldn.t.be = không đọc được yêu cầu JSON đó.

journal.window.speakers.owner.write.owner.voice.response.that.person.couldn.t.be.found = không tìm thấy người đó.

journal.window.speakers.owner.write.owner.voice.response.that.request.had.no.data.in = yêu cầu đó không có dữ liệu.

journal.window.speakers.owner.write.owner.voice.response.that.segment.or.stream.couldn.t = không dùng được đoạn hoặc luồng dữ liệu đó.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.candidate.is.no.longer = đề xuất người nói đó đã cũ.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.couldn.t.run = không chạy được lệnh người nói đó vì danh tính chủ của nhật ký cần bạn xem.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.didn.t.finish = lệnh người nói đó không hoàn tất.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.review.couldn.t.be = không tải được lượt xem lại người nói đó.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.could.not.be = không xác minh được mẫu người nói đó với bằng chứng trên ổ đĩa.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.does.not.have = mẫu người nói đó không có mã băm bằng chứng hợp lệ.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.has.unverified.audio = mẫu người nói đó có bằng chứng âm thanh chưa xác minh.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.is.not.part = mẫu người nói đó không thuộc đề xuất đang hoạt động.

journal.window.speakers.owner.write.owner.voice.response.that.voice.couldn.t.be.updated = không cập nhật được giọng nói đó lúc này vì đang bận. thử lại sau một lát.

journal.window.speakers.owner.write.owner.voice.response.there.s.no.saved.voice.to = chưa có giọng nói đã lưu nào để hoàn tác.

journal.window.speakers.quality.details = chi tiết

journal.window.speakers.quality.progress.statements = { $count_quantity ->
   *[other] { $count } câu nói dài hơn
}

journal.window.speakers.quality.segments.aside = { $count_quantity ->
   *[other] { $count } đoạn đang được để riêng.
}

journal.window.speakers.quality.segments.unchecked = { $count_quantity ->
   *[other] { $count } đoạn chưa được kiểm tra tên.
}

journal.window.speakers.quality.sentence.named = { $named_quantity ->
   *[other] trong { $days_quantity ->
      *[other] { $days } ngày
   } qua, { $named } trên { $total_quantity ->
      *[other] { $total } dòng
   } đã có tên. không có tên đề xuất nào cần xem lại.
}

journal.window.speakers.quality.sentence.none = { $days_quantity ->
   *[other] không có dòng nào cần đặt tên trong { $days } ngày qua.
}

journal.window.speakers.quality.sentence.review = { $named_quantity ->
   *[other] trong { $days_quantity ->
      *[other] { $days } ngày
   } qua, { $named } trên { $total_quantity ->
      *[other] { $total } dòng
   } đã có tên và { $review_quantity ->
      *[other] { $review } cần xem lại
   }.
}

journal.window.speakers.sample.ordinal = mẫu { $sample_number }

journal.window.speakers.section.heading.ready.to.review = sẵn sàng để xem lại

journal.window.speakers.segment.lines.named = { $total_quantity ->
   *[other] { $named } trên { $total } dòng đã đặt tên
}

journal.window.speakers.segment.meeting.matching.prompt = { $count_quantity ->
   *[other] cuộc họp này có { $count } người nói đã đặt tên, nhưng chưa khớp được giọng nói. gán dù chỉ vài câu sẽ giúp khớp giọng nói tốt hơn cho các cuộc họp sau.
}

journal.window.speakers.segment.review.badge = { $quantity ->
   *[other] { $count } cần xem lại
}

journal.window.speakers.segment.speaker.count = { $count_quantity ->
   *[other] { $count } người nói
}

journal.window.speakers.segment.speakers = { $speakers_quantity ->
   *[other] { $start_time } đến { $end_time }, { $speakers } người nói
}

journal.window.speakers.segment.speakers.and.review = { $speakers_quantity ->
   *[other] { $start_time } đến { $end_time }, { $speakers } người nói, { $review_quantity ->
      *[other] { $needs_review } cần xem lại
   }
}

journal.window.speakers.segment.times = { $start_time } đến { $end_time }

journal.window.speakers.segment.visible.total = { $visible_quantity ->
   *[other] { $visible } trên { $total_quantity ->
      *[other] { $total }
   }
}

journal.window.speakers.segments.show.more = { $shown_quantity ->
   *[other] tải thêm đoạn ({ $shown } trên { $total_quantity ->
      *[other] { $total }
   })
}

journal.window.speakers.sentences.visible.range = { $shown_quantity ->
   *[other] câu ({ $shown } trên { $total_quantity ->
      *[other] { $total }
   })
}

journal.window.speakers.status.text.no.name.yet = chưa có tên

journal.window.speakers.status.text.no.transcript = (không có bản chép lời)

journal.window.speakers.status.text.not.yet.named = giọng nói chưa đặt tên

journal.window.speakers.status.text.play.from.here = phát từ đây

journal.window.speakers.status.text.set.aside = đã để riêng

journal.window.speakers.status.text.this.sample.isn.t.available = mẫu này không có sẵn

journal.window.speakers.status.text.try.again = thử lại

journal.window.speakers.status.text.unverified.evidence = bằng chứng chưa xác minh

journal.window.speakers.text.loading.known.voices = đang tải giọng nói đã biết…

journal.window.speakers.text.loading.voice.quality = đang tải chất lượng giọng nói…

journal.window.speakers.text.loading.your.voice = đang tải giọng nói của bạn…

journal.window.speakers.tooltip.back.s = lùi 5 giây

journal.window.speakers.tooltip.playback.speed = tốc độ phát

journal.window.speakers.visible.text.couldn.t.load.audio.the.file = không tải được âm thanh. tệp có thể bị thiếu hoặc ở định dạng không được hỗ trợ

journal.window.speakers.visible.text.couldn.t.load.this.audio = không tải được âm thanh này

journal.window.speakers.visible.text.loading = đang tải…

journal.window.speakers.visible.text.loading.new.voices = đang tải giọng nói chưa đặt tên…

journal.window.speakers.visible.text.needs.review = cần xem lại

journal.window.speakers.visible.text.no.audio.file.available = không có tệp âm thanh

journal.window.speakers.visible.text.no.sentences.match.this.filter = không có câu nào khớp bộ lọc này

journal.window.speakers.visible.text.not.yet.identified = chưa xác định

journal.window.speakers.visible.text.owner.voiceprint = mẫu giọng nói của bạn

journal.window.speakers.visible.text.select.a.segment.from.the.list = chọn một đoạn trong danh sách để xem lại việc gán người nói

journal.window.speakers.visible.text.speakers.haven.t.been.identified.yet = chưa xác định người nói nào. gán vài câu để giúp khớp giọng nói tốt hơn.

journal.window.speakers.visible.text.unassigned = chưa gán

journal.window.speakers.visible.text.unknown.speaker = giọng nói chưa đặt tên

journal.window.speakers.voice.analysis.error = không phân tích được mẫu giọng nói: { $detail }

journal.window.speakers.who.conversations = { $count_quantity ->
   *[other] giọng nói này xuất hiện trong { $count } cuộc trò chuyện. đặt tên sẽ giúp nhật ký của bạn nhận ra giọng nói này lần sau.
}

journal.window.speakers.who.create.named.person = thêm "{ $person_name }" là người mới

journal.window.speakers.who.evidence.meeting.notes = { $count_quantity ->
   *[other] trong ghi chú cuộc họp vào { $count } ngày trong số đó
}

journal.window.speakers.who.evidence.on.screen = { $count_quantity ->
   *[other] trên màn hình trong { $count } cuộc trò chuyện trong số này
}

journal.window.speakers.who.identify.confirm.first.name = đúng, đây là { $first_name }

journal.window.speakers.who.identify.preview.existing.voice = { $person_name } đã có giọng nói trong nhật ký của bạn. giọng nói này sẽ được giữ làm một kiểu giọng khác của { $person_name }.

journal.window.speakers.who.identify.preview.heading = giọng nói này trở thành { $person_name }

journal.window.speakers.who.identify.receipt.conversations = mọi cuộc trò chuyện có giọng nói này giờ hiện là { $person_name }.

journal.window.speakers.who.identify.receipt.heading = giọng nói của { $person_name } đã có trong nhật ký của bạn

journal.window.speakers.who.keep.separate.decline = không, đó là { $person_name }

journal.window.speakers.who.keep.separate.heading = khác với { $person_name }?

journal.window.speakers.who.keep.separate.reason = { $person_name } đã có trong nhật ký của bạn. nếu đây là người khác, hai người sẽ được giữ riêng và không bao giờ gộp chung.

journal.window.speakers.who.preview.fact.count = { $statements_quantity ->
   *[other] { $statements } câu nói trong { $conversations_quantity ->
      *[other] { $conversations } cuộc trò chuyện
   }, tất cả trong nhật ký của bạn. bạn có thể hoàn tác.
}

journal.window.speakers.who.search.no.person = không có ai trong nhật ký của bạn khớp "{ $query }"

journal.window.speakers.who.undo.partial.count = { $restored_quantity ->
   *[other] đã hoàn tác một phần giọng nói này. { $restored } đã đổi lại; { $skipped_quantity ->
      *[other] { $skipped }
   } giữ nguyên. thử lại.
}

journal.window.speakers.who.voice.changed = danh sách giọng nói đã thay đổi từ khi bạn mở giọng nói này. tìm lại trong mục "giọng nói chưa đặt tên".

journal.window.speakers.window.explanation.couldn.t.load.known.voices = không tải được giọng nói đã biết

journal.window.speakers.window.explanation.couldn.t.load.more.segments = không tải được thêm đoạn

journal.window.speakers.window.explanation.couldn.t.load.new.voices.right = không tải được giọng nói chưa đặt tên lúc này.

journal.window.speakers.window.explanation.couldn.t.refresh.review.showing.last = không làm mới được lượt xem lại. đang hiện trạng thái gần nhất.

journal.window.speakers.window.explanation.couldn.t.reload.segments.showing.the = không tải lại được các đoạn. đang hiện các đoạn đã tải gần nhất.

journal.window.speakers.window.explanation.look.for.new.voices = tìm giọng nói chưa đặt tên

journal.window.speakers.window.explanation.looking.for.new.voices.waits.until = việc tìm giọng nói chưa đặt tên sẽ chờ đến khi bạn xong với giọng nói đang mở.

journal.window.speakers.window.explanation.no.new.voices.are.waiting = không có giọng nói chưa đặt tên nào đang chờ.

journal.window.speakers.window.explanation.no.new.voices.are.waiting.check = không có giọng nói chưa đặt tên nào đang chờ. kiểm tra lại lúc nào cũng được.

journal.window.speakers.window.explanation.no.speaker.segments.found.for.this = chưa tìm thấy đoạn người nói nào cho ngày này

journal.window.speakers.window.explanation.no.speakers.discovered.today = không tìm thấy người nói nào trong ngày này

journal.window.speakers.window.explanation.nothing.has.looked.for.new.voices = chưa lần nào tìm giọng nói chưa đặt tên.

journal.window.speakers.window.explanation.something.went.wrong.try.again = đã xảy ra sự cố. thử lại

journal.window.speakers.window.explanation.that.speaker.review.couldn.t.be = không tải được lượt xem lại người nói đó.

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any = đoạn này không có âm thanh

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any.variant2 = đoạn này chưa có câu nào để xử lý

journal.window.speakers.window.state.text.attribution.confirmed = đã xác nhận người nói

journal.window.speakers.window.state.text.context.match = khớp ngữ cảnh

journal.window.speakers.window.state.text.just.now = vừa xong

journal.window.speakers.window.state.text.looking.for.new.voices = đang tìm giọng nói chưa đặt tên…

journal.window.speakers.window.state.text.only.speaker = người nói duy nhất

journal.window.speakers.window.state.text.setting.match = khớp bối cảnh

journal.window.speakers.window.state.text.voice.match = khớp giọng nói

journal.window.speakers.window.state.text.voice.profile.match = khớp hồ sơ giọng nói

journal.window.speakers.window.state.text.you.assigned = bạn đã gán

journal.window.speakers.window.state.text.you.confirmed = bạn đã xác nhận

journal.window.speakers.window.state.text.you.corrected = bạn đã sửa

journal.window.speakers.window.state.text.you.identified = bạn đã xác định

journal.window.speakers.wipe.error.not.utf8 = không đọc được một tên trong nhật ký của bạn: { $path }

journal.window.speakers.wipe.error.path = đường dẫn tệp được tạo bị lỗi: { $error }

journal.window.speakers.wipe.error.read = không đọc được thư mục tệp được tạo tại { $path }: { $source }

journal.window.stats.accessible.name.day.token.activity.rollup = bản tổng hợp hoạt động token 30 ngày

journal.window.stats.accessible.name.generate.and.cogitate.comparison = chi tiết hoạt động suy nghĩ

journal.window.stats.accessible.name.model.token.activity.table = bảng hoạt động token theo mô hình

journal.window.stats.accessible.name.provider.token.activity.table = bảng hoạt động token theo nhà cung cấp

journal.window.stats.accessible.name.selected.token.day = ngày token đã chọn

journal.window.stats.activities.accessible = số lượng hoạt động theo loại trong 30 ngày gần nhất có hoạt động

journal.window.stats.activities.empty = chưa có dữ liệu hoạt động

journal.window.stats.backlog.action.contrast = "xử lý ngay" hoàn tất công việc đang chờ; "làm lại bài tổng hợp" viết lại bản tóm tắt của ngày đó.

journal.window.stats.backlog.automatic = đang tự động xử lý tiếp, ngày mới nhất trước.

journal.window.stats.backlog.catching.up = đang xử lý phần còn chờ

journal.window.stats.backlog.caught.up = nhật ký của bạn đã xử lý xong tất cả.

journal.window.stats.backlog.details = chi tiết xử lý

journal.window.stats.backlog.older.audio.count = { $quantity ->
   *[other] { $count } đoạn âm thanh cũ hơn từ trước 30 ngày qua vẫn đang chờ chép lời.
}

journal.window.stats.backlog.older.waiting.count = { $quantity ->
   *[other] { $count } mục từ trước 30 ngày qua vẫn đang chờ viết bài tổng hợp.
}

journal.window.stats.backlog.process.now = xử lý ngay

journal.window.stats.backlog.queued = đã xếp hàng, đang xử lý ngay bây giờ

journal.window.stats.backlog.reason.context.window = bản tóm tắt quá dài để mô hình đọc một lần

journal.window.stats.backlog.reason.retry = không hoàn tất được, sẽ thử lại

journal.window.stats.backlog.reason.sensed = đã nhận, chưa suy nghĩ qua

journal.window.stats.backlog.reason.unattempted = chưa xem tới

journal.window.stats.backlog.redo.cancel = giữ nguyên

journal.window.stats.backlog.redo.confirm = làm lại bài tổng hợp cho ngày này? bản ghi âm, bản chép lời, nhãn người nói và các chỉnh sửa đã lưu vẫn giữ nguyên. thao tác này viết lại hoạt động, trải nghiệm, các bản tóm tắt khác và bản tóm tắt hàng ngày của ngày đó bằng mô hình bạn đã chọn.

journal.window.stats.backlog.redo.confirm.day = làm lại bài tổng hợp cho { $day }? bản ghi âm, bản chép lời, nhãn người nói và các chỉnh sửa đã lưu vẫn giữ nguyên. thao tác này viết lại hoạt động, trải nghiệm, các bản tóm tắt khác và bản tóm tắt hàng ngày của ngày đó bằng mô hình bạn đã chọn.

journal.window.stats.backlog.redo.confirm.day.own.key = làm lại bài tổng hợp cho { $day }? bản ghi âm, bản chép lời, nhãn người nói và các chỉnh sửa đã lưu vẫn giữ nguyên. thao tác này viết lại hoạt động, trải nghiệm, các bản tóm tắt khác và bản tóm tắt hàng ngày của ngày đó bằng mô hình bạn đã chọn, có thể phát sinh phí từ nhà cung cấp.

journal.window.stats.backlog.remaining.count = { $quantity ->
   *[other] còn { $count } bước
}

journal.window.stats.backlog.repair.fallback = một bước xử lý liên tục không chạy được. thử lại

journal.window.stats.backlog.scope = 30 ngày qua

journal.window.stats.backlog.stuck.badge = bị kẹt

journal.window.stats.backlog.stuck.description = những ngày này không tự xong được. mỗi ngày đều cho biết trạng thái hiện tại.

journal.window.stats.backlog.stuck.heading = những ngày cần giúp

journal.window.stats.backlog.unfinished.multiple.days = { $quantity ->
   *[other] { $count } hoạt động không xử lý xong được. cũ nhất: { $oldest_day } →
}

journal.window.stats.backlog.unfinished.one.day = { $quantity ->
   *[other] { $count } hoạt động ngày { $oldest_day } không xử lý xong được →
}

journal.window.stats.backlog.unknown = chưa rõ nhật ký của bạn hiện đã xử lý xong chưa.

journal.window.stats.backlog.waiting.count = { $quantity ->
   *[other] { $count } mục trong nhật ký của bạn vẫn đang chờ viết bài tổng hợp.
}

journal.window.stats.backlog.work.remaining = công việc còn lại

journal.window.stats.button.label.cached = lưu đệm

journal.window.stats.button.label.model = mô hình

journal.window.stats.button.label.provider = nhà cung cấp

journal.window.stats.button.label.requests = yêu cầu

journal.window.stats.button.label.token.share = tỷ lệ token

journal.window.stats.button.label.tokens = token

journal.window.stats.chart.categories.caption = { $day }: { $total } ({ $categories })

journal.window.stats.chart.category.value = { $name }: { $count }

journal.window.stats.chart.date = { $day } { $month }

journal.window.stats.chart.empty = chưa có dữ liệu

journal.window.stats.chart.hours.accessible = biểu đồ cột số giờ âm thanh và màn hình theo ngày

journal.window.stats.chart.hours.audio = âm thanh

journal.window.stats.chart.hours.caption = { $day }: { $total } giờ (âm thanh: { $audio } giờ, màn hình: { $screen } giờ)

journal.window.stats.chart.hours.caption.disk = { $day }: { $total } giờ (âm thanh: { $audio } giờ, màn hình: { $screen } giờ), ổ đĩa: { $storage }

journal.window.stats.chart.hours.empty.detail = chưa có hoạt động âm thanh hoặc màn hình

journal.window.stats.chart.hours.empty.heading = chưa có hoạt động

journal.window.stats.chart.hours.screen = màn hình

journal.window.stats.chart.hours.tip = { $day }: âm thanh { $audio } giờ, màn hình { $screen } giờ

journal.window.stats.chart.hours.tip.disk = { $day }: âm thanh { $audio } giờ, màn hình { $screen } giờ, ổ đĩa { $storage }

journal.window.stats.chart.hours.value = { $hours } giờ

journal.window.stats.chart.inspection.caption = ngày{ $slot1 }

journal.window.stats.chart.inspection.empty = { $day }: 0

journal.window.stats.chart.inspection.label = ngày

journal.window.stats.chart.other = khác

journal.window.stats.day.state.unknown = trạng thái không có sẵn

journal.window.stats.empty.processing.link = { $heading_start }chưa có thống kê. { $heading_end }kiểm tra việc xử lý trong { $health_start }trạng thái{ $health_end }.

journal.window.stats.empty.processing.status.link = { $heading_start }chưa có thống kê. { $heading_end }kiểm tra việc xử lý trong { $health_start }trạng thái{ $health_end }.

journal.window.stats.facets.accessible = số lượng hoạt động theo khía cạnh trong 30 ngày gần nhất có hoạt động

journal.window.stats.facets.empty = chưa có dữ liệu khía cạnh

journal.window.stats.facets.unassigned = chưa gán

journal.window.stats.heatmap.accessible = bản đồ nhiệt hoạt động theo ngày trong tuần và giờ

journal.window.stats.heatmap.cell = { $day }{ $slot1 }{ $hour }{ $slot2 }·{ $slot3 }{ $activity }

journal.window.stats.heatmap.cell.inactive = { $day } { $hour } · không có hoạt động

journal.window.stats.heatmap.hour.am = { $hour }{ $slot1 }giờ sáng

journal.window.stats.heatmap.hour.pm = { $hour }{ $slot1 }giờ chiều

journal.window.stats.heatmap.midnight = 00:00

journal.window.stats.heatmap.narrow.empty = chưa có hoạt động để vẽ biểu đồ.

journal.window.stats.heatmap.narrow.peak.both = giờ bận nhất của bạn là khoảng { $weekday_hour } vào ngày thường và khoảng { $weekend_hour } vào cuối tuần. lưới theo từng giờ cần màn hình rộng hơn.

journal.window.stats.heatmap.narrow.peak.weekday = giờ bận nhất của bạn là khoảng { $weekday_hour } vào ngày thường. lưới theo từng giờ cần màn hình rộng hơn.

journal.window.stats.heatmap.narrow.peak.weekend = giờ bận nhất của bạn là khoảng { $weekend_hour } vào cuối tuần. lưới theo từng giờ cần màn hình rộng hơn.

journal.window.stats.heatmap.noon = 12:00

journal.window.stats.heatmap.six.am = 06:00

journal.window.stats.heatmap.six.pm = 18:00

journal.window.stats.page.heading.stats = thống kê

journal.window.stats.pending.stats = thống kê chưa sẵn sàng. kiểm tra lại sau một lát.

journal.window.stats.progress.audio = xử lý âm thanh

journal.window.stats.progress.count.pending = { $quantity ->
   *[other] { $count } đang chờ
}

journal.window.stats.progress.count.processed = { $quantity ->
   *[other] { $count } đã xử lý
}

journal.window.stats.read.failure.retry = không tải được thống kê. thử lại để làm mới màn hình này. { $retry_start }thử lại{ $retry_end }

journal.window.stats.refresh = làm mới

journal.window.stats.refresh.checked = vừa kiểm tra

journal.window.stats.reprocess.saved = đã lưu yêu cầu.

journal.window.stats.reprocess.unconfirmed = không xác nhận được yêu cầu đó. thử lại.

journal.window.stats.response.invalid.day.detail = định dạng ngày không hợp lệ

journal.window.stats.response.invalid.day.error = không dùng được ngày đó.

journal.window.stats.response.invalid.month.detail = định dạng tháng không hợp lệ, cần { $slot1 }

journal.window.stats.response.invalid.month.error = không dùng được tháng đó.

journal.window.stats.response.read.failed.error = không đọc được tệp đó.

journal.window.stats.response.read.stats.detail = không đọc được dữ liệu thống kê

journal.window.stats.response.read.token.detail = không đọc được dữ liệu token

journal.window.stats.schema.regeneration.admin = các thống kê này được tạo theo định dạng cũ. mở terminal quyền quản trị từ menu journal của ứng dụng journal trên máy mac chạy nhật ký của bạn và chạy { $command } để dựng lại.

journal.window.stats.schema.regeneration.terminal = các thống kê này được tạo theo định dạng cũ. chạy { $command } để dựng lại.

journal.window.stats.section.heading.activities = hoạt động

journal.window.stats.section.heading.activity.heatmap.since.your.journal.began = bản đồ nhiệt hoạt động (từ khi nhật ký bắt đầu)

journal.window.stats.section.heading.audio.and.screen.hours.in.your = số giờ âm thanh và màn hình mỗi ngày, tính cả hai khi trùng nhau

journal.window.stats.section.heading.facets = khía cạnh

journal.window.stats.section.heading.selected.day = ngày đã chọn

journal.window.stats.section.heading.token.activity.last.days = hoạt động token (30 ngày qua)

journal.window.stats.tokens.cached.count = { $quantity ->
   *[other] { $count } lưu đệm
}

journal.window.stats.tokens.day.error = hoạt động token không có sẵn cho ngày này.

journal.window.stats.tokens.empty = không có hoạt động token trong ngày này.

journal.window.stats.tokens.exact.ids = mã định danh mô hình chính xác

journal.window.stats.tokens.index.error = lịch sử 30 ngày không có sẵn. ngày đã chọn vẫn xem được.

journal.window.stats.tokens.kind.cogitate = lần chạy suy nghĩ (định dạng cũ)

journal.window.stats.tokens.kind.generate = lần chạy suy nghĩ

journal.window.stats.tokens.model.single = một mô hình trong ngày này:{ $slot1 }{ $model }.

journal.window.stats.tokens.model.single.unnamed = một mô hình trong ngày này, chưa có tên.

journal.window.stats.tokens.model.single.with.provider = một mô hình trong ngày này:{ $slot1 }{ $model }, qua{ $slot2 }{ $provider }.

journal.window.stats.tokens.models.empty = không có mô hình nào trong ngày này.

journal.window.stats.tokens.provider.single = một nhà cung cấp trong ngày này:{ $slot1 }{ $provider }.

journal.window.stats.tokens.provider.single.unnamed = một nhà cung cấp trong ngày này, chưa có tên.

journal.window.stats.tokens.provider.unnamed = chưa nêu tên nhà cung cấp

journal.window.stats.tokens.providers.empty = không có nhà cung cấp nào trong ngày này.

journal.window.stats.tokens.request.count = { $quantity ->
   *[other] { $count } yêu cầu
}

journal.window.stats.tokens.rollup.count = { $quantity ->
   *[other] { $day }: { $count } token
}

journal.window.stats.tokens.rollup.peak = { $quantity ->
   *[other] cao nhất: { $count } token
}

journal.window.stats.tokens.share = { $percent }% số token trong ngày

journal.window.stats.tokens.token.count = { $quantity ->
   *[other] { $count } token
}

journal.window.stats.totals.audio = giờ âm thanh

journal.window.stats.totals.days = tổng số ngày

journal.window.stats.totals.days.unit = ngày

journal.window.stats.totals.disk = dung lượng các ngày

journal.window.stats.totals.disk.unit = trên ổ đĩa

journal.window.stats.totals.hours.unit = giờ

journal.window.stats.totals.screen = giờ màn hình

journal.window.stats.totals.tokens = tổng số token

journal.window.stats.totals.tokens.unit = token

journal.window.stats.try.again = thử lại

journal.window.stats.visible.text.loading.dashboard.data = đang tải dữ liệu trang tổng quan…

journal.window.stats.visible.text.loading.token.activity = đang tải hoạt động token…

journal.window.stats.visible.text.models = mô hình

journal.window.stats.visible.text.providers = nhà cung cấp

journal.window.stats.visible.text.since.your.journal.began = từ khi nhật ký bắt đầu

journal.window.stats.visible.text.the.chart.shows.the.daily.summary = biểu đồ hiện bản tóm tắt theo ngày. tổng của ngày đã chọn gồm cả các mục mới nhất nên có thể hơi khác biểu đồ một chút.

journal.window.stats.visible.text.the.last.days.split.two.ways = số lượng hoạt động trong 30 ngày gần nhất có hoạt động, trước theo khía cạnh, sau theo loại

journal.window.thinking.accessible.name.provider = nhà cung cấp

journal.window.thinking.accessible.name.provider.choices = các lựa chọn nhà cung cấp

journal.window.thinking.accessible.name.show.the.last = hiện khoảng gần đây

journal.window.thinking.accessible.name.thinking.options = tùy chọn suy nghĩ

journal.window.thinking.accessible.name.thoughts.per.hour.chart.use.the = biểu đồ lượt suy nghĩ mỗi giờ. dùng phím mũi tên để đọc từng cột.

journal.window.thinking.brain.action.local.setup = mở thiết lập trên máy

journal.window.thinking.brain.action.open.thinking = mở trang suy nghĩ

journal.window.thinking.brain.age.d = { $age } ngày

journal.window.thinking.brain.age.h = { $age } giờ

journal.window.thinking.brain.age.m = { $age } phút

journal.window.thinking.brain.age.s = { $age } giây

journal.window.thinking.brain.cant.run.local = máy tính chạy nhật ký không chạy được suy nghĩ trên máy

journal.window.thinking.brain.register.mismatch = số đo của dịch vụ{ $slot1 }{ $register }{ $slot2 }không khớp với giá trị đã công bố

journal.window.thinking.brain.unsupported = xử lý bảo mật chưa có trên windows

journal.window.thinking.budget.choice.tokens = { $token_budget } token

journal.window.thinking.budget.endpoint.current = chỗ trống để suy nghĩ { $token_budget }

journal.window.thinking.budget.key.current = hạn mức suy nghĩ { $token_budget }

journal.window.thinking.button.label.cancel = hủy

journal.window.thinking.button.label.check.again = kiểm tra lại

journal.window.thinking.button.label.check.setup = kiểm tra thiết lập →

journal.window.thinking.button.label.check.this.key = kiểm tra khóa này →

journal.window.thinking.button.label.choose.claude = chọn Claude

journal.window.thinking.button.label.choose.gemini = chọn Gemini

journal.window.thinking.button.label.choose.gpt = chọn GPT

journal.window.thinking.button.label.clear.endpoint = xóa điểm cuối

journal.window.thinking.button.label.clear.key = xóa khóa

journal.window.thinking.button.label.close = đóng

journal.window.thinking.button.label.days = 7 ngày

journal.window.thinking.button.label.days.variant2 = 30 ngày

journal.window.thinking.button.label.hours = 24 giờ

journal.window.thinking.button.label.instructions = chỉ dẫn

journal.window.thinking.button.label.output = đầu ra

journal.window.thinking.button.label.run.log = log lần chạy

journal.window.thinking.button.label.runs = lần chạy

journal.window.thinking.button.label.save.endpoint = lưu điểm cuối

journal.window.thinking.button.label.setup = thiết lập

journal.window.thinking.button.label.thinking = ‹ suy nghĩ

journal.window.thinking.button.label.thoughts.per.hour = lượt suy nghĩ mỗi giờ

journal.window.thinking.button.label.try.again = thử lại

journal.window.thinking.button.label.try.starting.local.again = thử khởi động lại trên máy

journal.window.thinking.button.label.turn.on.local = bật trên máy

journal.window.thinking.byo.clear.key.confirm.action = xóa khóa

journal.window.thinking.byo.clear.key.confirm.body = xóa hẳn khóa { $provider } đã lưu khỏi nhật ký của bạn và tạm dừng lượt suy nghĩ mới cho đến khi bạn thêm khóa hoặc chọn thiết lập khác. mọi thứ đã có trong nhật ký vẫn giữ nguyên, và thao tác này không thu hồi khóa tại { $provider }.

journal.window.thinking.byo.clear.key.confirm.cancel = giữ khóa

journal.window.thinking.byo.clear.key.confirm.title = xóa khóa { $provider }?

journal.window.thinking.chatgpt.account.signed.in = đã đăng nhập ChatGPT với { $account_email }

journal.window.thinking.chatgpt.model.lightness = mô hình nhỏ hơn, nhanh hơn phù hợp với bản tóm tắt nhật ký hàng ngày và dùng hạn mức tiết kiệm hơn. tùy chọn tinh chỉnh để mô hình suy nghĩ lâu hơn mặc định đang tắt.

journal.window.thinking.chatgpt.signout.confirm.action = đăng xuất

journal.window.thinking.chatgpt.signout.confirm.body = tạm dừng suy nghĩ cho đến khi bạn đăng nhập lại hoặc chọn thiết lập khác. liên kết ChatGPT vẫn sẵn sàng để đăng nhập lại, và mọi thứ đã có trong nhật ký vẫn giữ nguyên.

journal.window.thinking.chatgpt.signout.confirm.cancel = giữ đăng nhập

journal.window.thinking.chatgpt.signout.confirm.title = đăng xuất khỏi ChatGPT?

journal.window.thinking.chatgpt.store.unavailable = nhật ký của bạn hiện không mở được phiên đăng nhập ChatGPT. tải lại trang này để thử lại. nếu vẫn xảy ra, kiểm tra xem kho khóa trên máy tính chạy nhật ký (chẳng hạn chùm chìa khóa trên linux) có đang chạy và đã mở khóa không.

journal.window.thinking.chatgpt.training = trên gói ChatGPT cá nhân, OpenAI có thể dùng những gì nhật ký của bạn gửi để huấn luyện AI. bạn có thể tắt "Cải thiện mô hình cho mọi người" trong { $controls_start }Kiểm soát dữ liệu của ChatGPT{ $controls_end }, tuy OpenAI không nói rõ cài đặt đó có áp dụng cho các ứng dụng như ứng dụng này hay không.

journal.window.thinking.chatgpt.unlink.confirm.action = bỏ liên kết tài khoản

journal.window.thinking.chatgpt.unlink.confirm.body = tạm dừng suy nghĩ và bỏ liên kết tài khoản ChatGPT ngay lập tức, kể cả khi bạn dừng trước khi đăng nhập lại. dùng "đăng xuất" nếu muốn giữ liên kết để đăng nhập lại sau.

journal.window.thinking.chatgpt.unlink.confirm.body.inactive = bỏ liên kết tài khoản ChatGPT ngay lập tức, kể cả khi bạn dừng trước khi đăng nhập lại. dùng "đăng xuất" nếu muốn giữ liên kết để đăng nhập lại sau.

journal.window.thinking.chatgpt.unlink.confirm.body.signed.out = bỏ liên kết tài khoản ChatGPT ngay lập tức, kể cả khi bạn dừng trước khi đăng nhập lại.

journal.window.thinking.chatgpt.unlink.confirm.cancel = giữ liên kết

journal.window.thinking.chatgpt.unlink.confirm.title = bỏ liên kết tài khoản ChatGPT này?

journal.window.thinking.column.heading.hour = giờ

journal.window.thinking.column.heading.older.days = những ngày cũ hơn

journal.window.thinking.column.heading.recent.days = những ngày gần đây

journal.window.thinking.column.heading.thoughts = lượt suy nghĩ

journal.window.thinking.confidential.attestation.checked = xử lý bảo mật đã sẵn sàng · kết nối được { $checked_at }

journal.window.thinking.confidential.attestation.failed.detail.legacy = { $attestation_detail }

journal.window.thinking.confidential.off.body.chatgpt.local.speech = lượt suy nghĩ mới quay về tài khoản ChatGPT của bạn, và việc chép lời âm thanh quay về máy tính chạy nhật ký khi có nhận dạng lời nói trên máy. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.chatgpt.no.speech = lượt suy nghĩ mới quay về tài khoản ChatGPT của bạn. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.chatgpt.pause.speech = lượt suy nghĩ mới quay về tài khoản ChatGPT của bạn, và việc chép lời âm thanh tạm dừng cho đến khi bật lại xử lý bảo mật hoặc có nhận dạng lời nói trên máy. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.dynamic.chatgpt = lượt suy nghĩ mới quay về tài khoản ChatGPT của bạn. { $speech_clause } mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.dynamic.endpoint = lượt suy nghĩ mới quay về điểm cuối tùy chỉnh của bạn. { $speech_clause } mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.dynamic.key = lượt suy nghĩ mới quay về khóa { $provider } của bạn. { $speech_clause } mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.dynamic.local = lượt suy nghĩ mới quay về mô hình trên máy của bạn. { $speech_clause } mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.dynamic.pause = lượt suy nghĩ mới tạm dừng cho đến khi bạn chọn cách suy nghĩ khác. { $speech_clause } mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.endpoint.local.speech = lượt suy nghĩ mới quay về điểm cuối tùy chỉnh của bạn, và việc chép lời âm thanh quay về máy tính chạy nhật ký khi có nhận dạng lời nói trên máy. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.endpoint.no.speech = lượt suy nghĩ mới quay về điểm cuối tùy chỉnh của bạn. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.endpoint.pause.speech = lượt suy nghĩ mới quay về điểm cuối tùy chỉnh của bạn, và việc chép lời âm thanh tạm dừng cho đến khi bật lại xử lý bảo mật hoặc có nhận dạng lời nói trên máy. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.key.local.speech = lượt suy nghĩ mới quay về khóa { $provider } của bạn, và việc chép lời âm thanh quay về máy tính chạy nhật ký khi có nhận dạng lời nói trên máy. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.key.no.speech = lượt suy nghĩ mới quay về khóa { $provider } của bạn. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.key.pause.speech = lượt suy nghĩ mới quay về khóa { $provider } của bạn, và việc chép lời âm thanh tạm dừng cho đến khi bật lại xử lý bảo mật hoặc có nhận dạng lời nói trên máy. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.local.local.speech = lượt suy nghĩ mới quay về mô hình trên máy của bạn, và việc chép lời âm thanh quay về máy tính chạy nhật ký khi có nhận dạng lời nói trên máy. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.local.no.speech = lượt suy nghĩ mới quay về mô hình trên máy của bạn. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.local.pause.speech = lượt suy nghĩ mới quay về mô hình trên máy của bạn, và việc chép lời âm thanh tạm dừng cho đến khi bật lại xử lý bảo mật hoặc có nhận dạng lời nói trên máy. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.pause.local.speech = lượt suy nghĩ mới tạm dừng cho đến khi bạn chọn cách suy nghĩ khác, và việc chép lời âm thanh quay về máy tính chạy nhật ký khi có nhận dạng lời nói trên máy. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.pause.no.speech = lượt suy nghĩ mới tạm dừng cho đến khi bạn chọn cách suy nghĩ khác. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.body.pause.pause.speech = lượt suy nghĩ mới tạm dừng cho đến khi bạn chọn mô hình hoặc bật lại xử lý bảo mật, và việc chép lời âm thanh tạm dừng cho đến khi bật lại xử lý bảo mật hoặc có nhận dạng lời nói trên máy. mọi thứ đã có trong nhật ký vẫn giữ nguyên. tắt ở đây không thay đổi gì trong trang quản lý dịch vụ.

journal.window.thinking.confidential.off.confirm.action.endpoint = tắt và dùng điểm cuối tùy chỉnh

journal.window.thinking.confidential.off.confirm.action.local = tắt và dùng mô hình trên máy

journal.window.thinking.confidential.off.confirm.action.pause = tắt và tạm dừng suy nghĩ

journal.window.thinking.confidential.off.confirm.action.provider = tắt và dùng { $provider }

journal.window.thinking.confidential.off.confirm.keep = giữ bật

journal.window.thinking.confidential.off.confirm.title = tắt xử lý bảo mật?

journal.window.thinking.confidential.off.receipt.chatgpt = xử lý bảo mật đã tắt. lượt suy nghĩ mới dùng tài khoản ChatGPT của bạn.

journal.window.thinking.confidential.off.receipt.endpoint = xử lý bảo mật đã tắt. lượt suy nghĩ mới dùng điểm cuối tùy chỉnh của bạn.

journal.window.thinking.confidential.off.receipt.key = xử lý bảo mật đã tắt. lượt suy nghĩ mới dùng khóa { $provider } của bạn.

journal.window.thinking.confidential.off.receipt.local = xử lý bảo mật đã tắt. lượt suy nghĩ mới dùng mô hình trên máy của bạn.

journal.window.thinking.confidential.off.receipt.pause = xử lý bảo mật đã tắt. lượt suy nghĩ tạm dừng cho đến khi bạn chọn mô hình.

journal.window.thinking.confidential.off.speech.clause.manual = việc chép lời { $language } sẽ chờ cho đến khi bạn cài tệp nhận dạng lời nói { $language } trong cài đặt chép lời.

journal.window.thinking.confidential.off.speech.clause.metered = việc chép lời { $language } sẽ chờ trong khi máy tính chạy nhật ký đang dùng kết nối có giới hạn dữ liệu, hoặc bạn có thể bắt đầu tải xuống trong cài đặt chép lời.

journal.window.thinking.confidential.off.speech.clause.needs.setup = bản ghi âm đặt là { $language } sẽ chờ cho đến khi bạn thiết lập xong nhận dạng lời nói { $language } trong cài đặt chép lời.

journal.window.thinking.confidential.off.speech.clause.ready = việc chép lời âm thanh quay về máy tính chạy nhật ký của bạn.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor = việc chép lời âm thanh quay về máy tính chạy nhật ký của bạn với các tệp nhận dạng lời nói { $language } đã cài.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor.update.failed = việc chép lời âm thanh quay về máy tính chạy nhật ký của bạn với các tệp nhận dạng lời nói { $language } đã cài. một bản cập nhật không hoàn tất được; mở cài đặt chép lời để thử lại.

journal.window.thinking.confidential.off.speech.clause.suppressed = bản ghi âm đặt là { $language } sẽ chờ vì các tệp nhận dạng lời nói đó đã bị tắt cho nhật ký này.

journal.window.thinking.confidential.off.speech.clause.unknown = không xác nhận được các tệp nhận dạng lời nói { $language } có sẵn sàng trên máy tính chạy nhật ký hay không, nên bản ghi âm đặt là { $language } có thể chờ cho đến khi kiểm tra xong.

journal.window.thinking.confidential.off.speech.clause.unknown.generic = không xác nhận được các tệp nhận dạng lời nói có sẵn sàng trên máy tính chạy nhật ký hay không, nên bản ghi âm có thể chờ cho đến khi kiểm tra xong.

journal.window.thinking.confidential.off.speech.clause.unsupported.host = bản ghi âm đặt là { $language } sẽ chờ vì máy tính chạy nhật ký không chép lời { $language } trên máy được.

journal.window.thinking.confidential.off.speech.clause.unsupported.language = hiện không có nhận dạng lời nói { $language } nên bản ghi âm đặt là { $language } sẽ chờ.

journal.window.thinking.confidential.off.speech.clause.will.download.model.only = việc chép lời âm thanh quay về máy tính chạy nhật ký của bạn và sẽ tải khoảng { $model_size } tệp mô hình { $language } cùng trình trợ giúp lời nói trên máy cho bản ghi âm đang chờ hoặc bản ghi âm mới đặt là { $language }.

journal.window.thinking.confidential.off.speech.clause.will.download.total = việc chép lời âm thanh quay về máy tính chạy nhật ký của bạn và sẽ tải khoảng { $total_size } tệp nhận dạng lời nói { $language } cho bản ghi âm đang chờ hoặc bản ghi âm mới đặt là { $language }.

journal.window.thinking.confidential.off.speech.clause.will.use.installed = việc chép lời âm thanh quay về máy tính chạy nhật ký của bạn, và { $language } sẽ dùng các tệp nhận dạng lời nói đã có sẵn ở đó, không cần tải thêm.

journal.window.thinking.confidential.open.portal = mở trang quản lý dịch vụ

journal.window.thinking.confidential.setup.status.heading = trạng thái

journal.window.thinking.confidential.setup.trust.heading = cách xử lý dữ liệu của bạn

journal.window.thinking.confidential.status.unreachable = không kết nối được

journal.window.thinking.copy.a.chatgpt.usage.limit.was.reached = đã đạt giới hạn dùng ChatGPT. kiểm tra mức dùng và giới hạn ứng dụng trong cài đặt ChatGPT.

journal.window.thinking.copy.a.model.is.running.on.your = một mô hình đang chạy trên máy tính của nhật ký.

journal.window.thinking.copy.a.model.on.your.device = mô hình trên thiết bị của bạn

journal.window.thinking.copy.a.provider = nhà cung cấp

journal.window.thinking.copy.a.saved.key = khóa đã lưu

journal.window.thinking.copy.active = đang hoạt động

journal.window.thinking.copy.another.sign.in.finished.first = một lượt đăng nhập khác đã hoàn tất trước.

journal.window.thinking.copy.any.openai.compatible.url.your.server = bất kỳ URL nào tương thích với OpenAI. máy chủ của bạn, quy tắc của bạn.

journal.window.thinking.copy.available = có sẵn

journal.window.thinking.copy.bring.your.own.model.sol.pbc = dùng mô hình của riêng bạn. { $slot1 } không bao giờ nằm ở giữa. khóa hay phiên đăng nhập của bạn ở lại trong nhật ký.

journal.window.thinking.copy.can.t.reach.confidential.processing.right = hiện không kết nối được với xử lý bảo mật. không gửi gì cả.

journal.window.thinking.copy.can.t.verify = không xác minh được

journal.window.thinking.copy.cancel = hủy

journal.window.thinking.copy.changing = đang thay đổi

journal.window.thinking.copy.chatgpt.no.longer.accepts.this.journal = ChatGPT không còn chấp nhận lượt đăng nhập của nhật ký này. bắt đầu lại với ChatGPT.

journal.window.thinking.copy.chatgpt.opened.in.a.new.tab = đăng nhập bằng ChatGPT. trang này sẽ tự tiếp tục sau khi bạn đăng nhập.

journal.window.thinking.copy.check = kiểm tra

journal.window.thinking.copy.check.again = kiểm tra lại

journal.window.thinking.copy.check.again.before.changing.local.setup = kiểm tra lại trước khi thay đổi thiết lập trên máy.

journal.window.thinking.copy.check.this.key = kiểm tra khóa này →

journal.window.thinking.copy.checking = đang kiểm tra

journal.window.thinking.copy.checking.local.setup = đang kiểm tra thiết lập trên máy

journal.window.thinking.copy.checking.the.hardware = đang kiểm tra phần cứng…

journal.window.thinking.copy.checking.the.model.before.using.it = đang kiểm tra mô hình trước khi dùng.

journal.window.thinking.copy.checking.the.selected.model.and.your = đang kiểm tra mô hình đã chọn và máy tính của nhật ký.

journal.window.thinking.copy.claude.key = khóa Claude

journal.window.thinking.copy.clear.key = xóa khóa

journal.window.thinking.copy.confidential.processing = xử lý bảo mật

journal.window.thinking.copy.confidential.processing.is.available = xử lý bảo mật đã có sẵn.

journal.window.thinking.copy.confidential.processing.isn.t.active.for = xử lý bảo mật không còn hoạt động cho hồ sơ đăng nhập của bạn nữa nên nhật ký của bạn không gửi lượt suy nghĩ đến đó. trang quản lý dịch vụ hướng dẫn cách bật lại, và nhật ký của bạn sẽ tự nhận ra.

journal.window.thinking.copy.confidential.processing.isn.t.on.yet = xử lý bảo mật chưa bật. bật xong trong trang quản lý dịch vụ, rồi nhật ký của bạn sẽ tự hoàn tất trong lúc đang chờ.

journal.window.thinking.copy.continue.with.chatgpt = tiếp tục với ChatGPT

journal.window.thinking.copy.correct.the.local.file.access.problem = sửa lỗi truy cập tệp trên máy, rồi kiểm tra lại.

journal.window.thinking.copy.couldn.t.check = không kiểm tra được

journal.window.thinking.copy.couldn.t.check.gpu.memory = không kiểm tra được bộ nhớ GPU

journal.window.thinking.copy.couldn.t.check.gpu.memory.on = không kiểm tra được bộ nhớ GPU trên máy tính của nhật ký.

journal.window.thinking.copy.couldn.t.check.local.setup = không kiểm tra được thiết lập trên máy

journal.window.thinking.copy.couldn.t.check.your.chatgpt.sign = không kiểm tra được phiên đăng nhập ChatGPT của bạn. tải lại trang này để kiểm tra lại.

journal.window.thinking.copy.couldn.t.confirm.that.local.processing = không xác nhận được việc xử lý trên máy đã dừng chưa. nhật ký sẽ tiếp tục kiểm tra an toàn.

journal.window.thinking.copy.couldn.t.find.a.supported.gpu = không tìm thấy GPU được hỗ trợ cho suy nghĩ trên máy.

journal.window.thinking.copy.couldn.t.finish = không hoàn tất được

journal.window.thinking.copy.couldn.t.finish.the.download.for = không tải xong được mô hình cho suy nghĩ trên máy. thử lại.

journal.window.thinking.copy.couldn.t.load.your.chatgpt.models = không tải được các mô hình ChatGPT của bạn. tải lại trang này để thử lại.

journal.window.thinking.copy.couldn.t.reach.the.endpoint = không kết nối được với điểm cuối

journal.window.thinking.copy.couldn.t.reach.your.journal.just = không kết nối được với nhật ký của bạn vừa rồi. vẫn đang kiểm tra…

journal.window.thinking.copy.couldn.t.read.gpu.memory.on = không đọc được bộ nhớ GPU trên máy tính của nhật ký. thử kiểm tra lại sau một lát.

journal.window.thinking.copy.couldn.t.refresh.the.local.status = không làm mới được kiểm tra trạng thái trên máy. sẽ không khởi động bản thay thế cho đến khi kiểm tra xong.

journal.window.thinking.copy.couldn.t.save.that.choice.try = không lưu được lựa chọn đó. thử lại sau một lát.

journal.window.thinking.copy.couldn.t.sign.out.of.chatgpt = không đăng xuất được khỏi ChatGPT. thử lại sau một lát.

journal.window.thinking.copy.couldn.t.start.signing.in.try = không bắt đầu đăng nhập được. thử lại sau một lát.

journal.window.thinking.copy.couldn.t.tell.why.local.setup = không xác định được lý do thiết lập trên máy dừng lại. kiểm tra bảng chẩn đoán để xem chi tiết.

journal.window.thinking.copy.couldn.t.verify.the.service.nothing = không xác minh được dịch vụ. không gửi gì cả.

journal.window.thinking.copy.default = mặc định

journal.window.thinking.copy.downloading = đang tải xuống

journal.window.thinking.copy.finish.signing.in = hoàn tất đăng nhập

journal.window.thinking.copy.finish.signing.in.with.chatgpt = hoàn tất đăng nhập bằng ChatGPT

journal.window.thinking.copy.finish.turning.it.on.in.your = bật xong trong trình duyệt của bạn

journal.window.thinking.copy.finishing.the.local.change = đang hoàn tất thay đổi trên máy

journal.window.thinking.copy.gemini.key = khóa Gemini

journal.window.thinking.copy.get.a.key = lấy khóa ↗

journal.window.thinking.copy.gpt.key = khóa GPT

journal.window.thinking.copy.holding = đang giữ

journal.window.thinking.copy.how.it.works = cách hoạt động

journal.window.thinking.copy.if.it.keeps.failing.start.over = nếu vẫn lỗi, bắt đầu lại với ChatGPT.

journal.window.thinking.copy.install = cài

journal.window.thinking.copy.install.local.model = cài mô hình trên máy

journal.window.thinking.copy.installation.cancelled = đã hủy cài đặt

journal.window.thinking.copy.installation.stopped = đã dừng cài đặt

journal.window.thinking.copy.installing = đang cài

journal.window.thinking.copy.it.didn.t.accept.the.key = khóa không được chấp nhận

journal.window.thinking.copy.it.didn.t.answer.in.time = không phản hồi kịp

journal.window.thinking.copy.it.rejected.the.request = yêu cầu bị từ chối

journal.window.thinking.copy.it.sent.back.nothing.usable = phản hồi không có nội dung dùng được

journal.window.thinking.copy.it.will.start.when.your.journal = sẽ khởi động khi máy tính chạy nhật ký sẵn sàng.

journal.window.thinking.copy.leave.room.for.the.model.to = dành chỗ trống để mô hình suy nghĩ

journal.window.thinking.copy.let.the.model.think.longer.before = để mô hình suy nghĩ lâu hơn trước khi trả lời

journal.window.thinking.copy.loading = đang tải…

journal.window.thinking.copy.local = trên máy

journal.window.thinking.copy.local.couldn.t.finish.changing.state = không đổi xong trạng thái trên máy

journal.window.thinking.copy.local.setup.didn.t.finish = thiết lập trên máy không hoàn tất

journal.window.thinking.copy.local.setup.stopped.before.it.finished = thiết lập trên máy đã dừng trước khi hoàn tất.

journal.window.thinking.copy.local.status.can.t.be.confirmed = không xác nhận được trạng thái trên máy

journal.window.thinking.copy.local.status.can.t.be.read = không đọc được trạng thái trên máy

journal.window.thinking.copy.local.status.couldn.t.be.refreshed = không làm mới được trạng thái trên máy

journal.window.thinking.copy.local.thinking.couldn.t.start = không khởi động được suy nghĩ trên máy

journal.window.thinking.copy.local.thinking.is.ready = suy nghĩ trên máy đã sẵn sàng

journal.window.thinking.copy.local.thinking.is.recovering = suy nghĩ trên máy đang khôi phục

journal.window.thinking.copy.local.thinking.is.still.running = suy nghĩ trên máy vẫn đang chạy

journal.window.thinking.copy.local.thinking.is.waiting = suy nghĩ trên máy đang chờ

journal.window.thinking.copy.local.thinking.needs.a.compatible.gpu = suy nghĩ trên máy cần GPU tương thích với ít nhất 6 GB bộ nhớ GPU.

journal.window.thinking.copy.local.thinking.needs.supported.hardware.where = suy nghĩ trên máy cần phần cứng được hỗ trợ trên máy giữ nhật ký của bạn.

journal.window.thinking.copy.local.thinking.ran.out.of.memory = suy nghĩ trên máy bị hết bộ nhớ

journal.window.thinking.copy.local.thinking.will.stay.in.your = suy nghĩ trên máy sẽ ở lại trong nhật ký của bạn khi thiết lập xong.

journal.window.thinking.copy.local.variant2 = Trên máy

journal.window.thinking.copy.manage.chatgpt = quản lý ChatGPT

journal.window.thinking.copy.manage.usage = quản lý mức dùng

journal.window.thinking.copy.manage.usage.variant2 = quản lý mức dùng ↗

journal.window.thinking.copy.model.id = id mô hình

journal.window.thinking.copy.needs.attention = cần bạn xem

journal.window.thinking.copy.no.content.is.retained.no.human = không giữ lại nội dung · không có người xem lại · không dùng nội dung nào để huấn luyện

journal.window.thinking.copy.not.on.your.journal.s.computer = bạn không dùng máy tính chạy nhật ký?

journal.window.thinking.copy.not.ready = chưa sẵn sàng

journal.window.thinking.copy.not.thinking.yet = chưa suy nghĩ

journal.window.thinking.copy.now = hiện tại

journal.window.thinking.copy.on = đang bật

journal.window.thinking.copy.on.needs.a.check = đang bật, cần kiểm tra

journal.window.thinking.copy.open.the.chatgpt.tab.again = mở lại ChatGPT

journal.window.thinking.copy.open.the.services.portal = mở trang quản lý dịch vụ

journal.window.thinking.copy.openai.will.see.the.parts.of = OpenAI sẽ thấy những phần trong nhật ký của bạn mà quá trình xử lý dùng đến.

journal.window.thinking.copy.opening.your.browser.to.confirm = đang mở trình duyệt để xác nhận…

journal.window.thinking.copy.operated.by.sol.pbc = do { $slot1 } vận hành

journal.window.thinking.copy.pair.a.device = ghép nối thiết bị

journal.window.thinking.copy.pick.a.model.first = chọn mô hình trước.

journal.window.thinking.copy.pick.another.provider = chọn nhà cung cấp khác

journal.window.thinking.copy.pick.your.provider = chọn nhà cung cấp

journal.window.thinking.copy.point.processing.at.your.own.endpoint = trỏ việc xử lý đến điểm cuối của riêng bạn

journal.window.thinking.copy.processing.checks.the.endpoint.works.before = hệ thống kiểm tra điểm cuối hoạt động trước khi dựa vào đó. nếu không kết nối được, bạn sẽ thấy. hệ thống không bao giờ âm thầm chuyển sang nơi khác.

journal.window.thinking.copy.processing.runs.at.the.endpoint.you = việc xử lý chạy tại điểm cuối bạn đặt. máy chủ của bạn, quy tắc của bạn

journal.window.thinking.copy.processing.with = đang xử lý bằng

journal.window.thinking.copy.recovering = đang khôi phục

journal.window.thinking.copy.refresh = làm mới

journal.window.thinking.copy.remember.this.model = ghi nhớ mô hình này

journal.window.thinking.copy.resolving = đang phân giải

journal.window.thinking.copy.retrying = đang thử lại

journal.window.thinking.copy.runs.right.on.your.journal.s = chạy ngay trên máy tính chạy nhật ký. không có gì rời khỏi máy để xử lý

journal.window.thinking.copy.save.key = lưu khóa

journal.window.thinking.copy.saved = đã lưu

journal.window.thinking.copy.setting.up = đang thiết lập

journal.window.thinking.copy.sign.in.didn.t.finish.continue = đăng nhập không hoàn tất. tiếp tục với ChatGPT để thử lại.

journal.window.thinking.copy.sign.in.didn.t.finish.in = đăng nhập không hoàn tất kịp lúc. tiếp tục với ChatGPT để thử lại.

journal.window.thinking.copy.sign.in.finished.but.chatgpt.usage = đã đăng nhập xong, nhưng chưa cho phép solstone dùng ChatGPT. tiếp tục với ChatGPT lần nữa và cho phép khi ChatGPT hỏi.

journal.window.thinking.copy.sign.in.was.stopped.in.chatgpt = việc đăng nhập đã dừng trong ChatGPT. tiếp tục với ChatGPT để thử lại.

journal.window.thinking.copy.sign.out = đăng xuất

journal.window.thinking.copy.signed.in = đã đăng nhập

journal.window.thinking.copy.signed.in.to.chatgpt = đã đăng nhập ChatGPT

journal.window.thinking.copy.signed.out.of.chatgpt.continue.with = đã đăng xuất khỏi ChatGPT. tiếp tục với ChatGPT để đăng nhập lại.

journal.window.thinking.copy.signed.out.of.chatgpt.sign.in = đã đăng xuất khỏi ChatGPT · đăng nhập →

journal.window.thinking.copy.signed.out.on.this.journal.to = đã đăng xuất trên nhật ký này. để hoàn tất, ngắt kết nối solstone trong cài đặt ChatGPT của bạn.

journal.window.thinking.copy.sol.pbc.runs.the.model.itself = { $slot1 } tự chạy mô hình trên GPU bảo mật tại Microsoft Azure. ranh giới phần cứng giữ máy chủ đám mây ở ngoài những gì được xử lý. không có nhà cung cấp AI bên thứ ba nào trong luồng xử lý.

journal.window.thinking.copy.some.files.needed.for.local.thinking = thiếu một số tệp cần cho suy nghĩ trên máy. cập nhật nhật ký rồi thử thiết lập lại.

journal.window.thinking.copy.some.files.needed.for.local.thinking.variant2 = không xác minh được một số tệp cần cho suy nghĩ trên máy. cập nhật nhật ký rồi thử thiết lập lại.

journal.window.thinking.copy.something.went.wrong = đã xảy ra sự cố

journal.window.thinking.copy.speech.becomes.text.on.your.device = lời nói trở thành văn bản ngay trên thiết bị của bạn. âm thanh của bạn không rời khỏi máy.

journal.window.thinking.copy.start.over.with.chatgpt = bắt đầu lại với ChatGPT

journal.window.thinking.copy.starting = đang khởi động

journal.window.thinking.copy.starting.a.new.recovery.attempt = đang bắt đầu lần khôi phục mới.

journal.window.thinking.copy.starting.it.again.shortly = sẽ khởi động lại ngay.

journal.window.thinking.copy.starting.local.thinking = đang khởi động suy nghĩ trên máy

journal.window.thinking.copy.switch = chuyển

journal.window.thinking.copy.switch.how.processing.runs = đổi cách chạy xử lý?

journal.window.thinking.copy.switch.to = chuyển sang

journal.window.thinking.copy.terms = điều khoản ↗

journal.window.thinking.copy.that.address.isn.t.from.this = địa chỉ đó không phải từ lượt đăng nhập này, hoặc đã bị cắt. dán toàn bộ địa chỉ của trang cuối.

journal.window.thinking.copy.that.page.s.address = địa chỉ trang đó

journal.window.thinking.copy.that.s.a.different.chatgpt.account = đó là tài khoản ChatGPT khác với tài khoản đã đăng nhập trước đó. để đổi tài khoản, bắt đầu lại với ChatGPT.

journal.window.thinking.copy.the.downloaded.files.couldn.t.be = không xác minh được các tệp đã tải xuống. thử thiết lập lại.

journal.window.thinking.copy.the.gpu.didn.t.have.enough = GPU không còn đủ bộ nhớ trống để khởi động mô hình trên máy.

journal.window.thinking.copy.the.key.stays.in.your.journal = khóa ở lại trong nhật ký của bạn. { $slot1 } không bao giờ thiết lập hay thấy khóa. dán một lần; quá trình xử lý sẽ dùng từ đây.

journal.window.thinking.copy.the.local.model.stopped.before.it = mô hình trên máy đã dừng trước khi sẵn sàng.

journal.window.thinking.copy.the.selected.gpu.has.less.than = GPU đã chọn có ít hơn 6 GB bộ nhớ GPU cần cho suy nghĩ trên máy.

journal.window.thinking.copy.the.selected.gpu.needs.more.memory = GPU đã chọn cần thêm bộ nhớ

journal.window.thinking.copy.the.services.portal.no.longer.recognizes = trang quản lý dịch vụ không còn nhận ra nhật ký này cho xử lý bảo mật. tắt đi, rồi bật lại.

journal.window.thinking.copy.there.isn.t.enough.free.disk = không đủ dung lượng ổ đĩa trống cho suy nghĩ trên máy. dọn bớt dung lượng rồi thử lại.

journal.window.thinking.copy.these.are.the.models.your.chatgpt = đây là các mô hình mà tài khoản ChatGPT của bạn cung cấp. bạn có thể đổi lựa chọn lúc nào cũng được.

journal.window.thinking.copy.they.all.work.the.same.in = tất cả đều chạy giống nhau trong solstone. chọn nhà cung cấp bạn có khóa, hoặc đăng nhập bằng ChatGPT.

journal.window.thinking.copy.thinking = suy nghĩ

journal.window.thinking.copy.thinking.budget = hạn mức suy nghĩ

journal.window.thinking.copy.thinking.may.improve.results.and.it = cho suy nghĩ thêm có thể tốt hơn, nhưng tốn hạn mức ChatGPT nhanh hơn. quá trình xử lý đã tinh chỉnh để chạy tốt khi không bật.

journal.window.thinking.copy.thinking.may.improve.results.and.it.variant2 = cho suy nghĩ thêm có thể tốt hơn, nhưng tốn thêm phí với nhà cung cấp. quá trình xử lý đã tinh chỉnh để chạy tốt khi không bật.

journal.window.thinking.copy.thinking.room = chỗ trống để suy nghĩ

journal.window.thinking.copy.thinking.works.on.what.goes.into = phần suy nghĩ xử lý những gì đi vào nhật ký của bạn, và chưa có thiết bị nào được ghép nối để thêm vào.

journal.window.thinking.copy.this.chatgpt.account.can.t.be = không dùng được tài khoản ChatGPT này để xử lý. bắt đầu lại với ChatGPT để dùng tài khoản khác, hoặc chọn nhà cung cấp khác.

journal.window.thinking.copy.this.local.model.isn.t.supported = mô hình trên máy này không được hỗ trợ trên máy tính chạy nhật ký.

journal.window.thinking.copy.transcribe.audio.on.the.service = chép lời âm thanh trên dịch vụ

journal.window.thinking.copy.transcription.is.waiting.nothing.is.sent = việc chép lời đang chờ. không gửi gì cho đến khi nhật ký của bạn xác minh dịch vụ. âm thanh của bạn ở lại trên thiết bị và sẽ được chép lời sau khi kiểm tra đạt.

journal.window.thinking.copy.try.checking.again.in.a.moment = thử kiểm tra lại sau một lát.

journal.window.thinking.copy.try.setup.again = thử thiết lập lại

journal.window.thinking.copy.try.starting.local.again = thử khởi động lại trên máy

journal.window.thinking.copy.trying.local.thinking.again = đang thử lại suy nghĩ trên máy

journal.window.thinking.copy.tuning = tinh chỉnh

journal.window.thinking.copy.turn.it.off.any.time.it = tắt lúc nào cũng được. thay đổi có hiệu lực từ câu nói tiếp theo của bạn.

journal.window.thinking.copy.turn.off = tắt

journal.window.thinking.copy.turn.on.confidential.processing = bật xử lý bảo mật →

journal.window.thinking.copy.turning.it.on.didn.t.finish = việc bật không hoàn tất nên xử lý bảo mật chưa được bật. bật lại để bắt đầu lại.

journal.window.thinking.copy.unavailable = không có sẵn

journal.window.thinking.copy.usage.limit.reached = đã đạt giới hạn dùng

journal.window.thinking.copy.use.a.different.key = dùng khóa khác

journal.window.thinking.copy.use.this.lane = dùng luồng này

journal.window.thinking.copy.use.this.model = dùng mô hình này

journal.window.thinking.copy.use.your.chatgpt.plan.you.sign = dùng gói ChatGPT của bạn. bạn đăng nhập bằng ChatGPT nên không cần dán khóa.

journal.window.thinking.copy.using.chatgpt.manage = đang dùng ChatGPT · quản lý →

journal.window.thinking.copy.using.chatgpt.plan = đang dùng gói ChatGPT

journal.window.thinking.copy.validating = đang kiểm tra hợp lệ…

journal.window.thinking.copy.verifying = đang xác minh

journal.window.thinking.copy.waiting = đang chờ

journal.window.thinking.copy.waiting.for.chatgpt = đang chờ ChatGPT…

journal.window.thinking.copy.waiting.for.current.local.work.to = đang chờ công việc hiện tại trên máy hoàn tất.

journal.window.thinking.copy.waiting.on = đang chờ

journal.window.thinking.copy.what.leaves.your.device.the.text = những gì rời khỏi máy tính của nhật ký: văn bản và hình ảnh mà mô hình cần để xử lý, cùng âm thanh của bạn để chép lời. bản thân nhật ký của bạn không bao giờ rời đi.

journal.window.thinking.copy.what.leaves.your.device.the.text.variant2 = những gì rời khỏi máy tính của nhật ký: văn bản và hình ảnh mà mô hình cần để xử lý. âm thanh của bạn ở lại trên máy tính của nhật ký; lời nói trở thành văn bản ngay tại đó.

journal.window.thinking.copy.when.you.finish.there.the.last = khi làm xong ở đó, trang cuối sẽ báo không truy cập được. đó là điều bình thường. sao chép toàn bộ địa chỉ trang đó rồi dán vào đây.

journal.window.thinking.copy.which.model.should.processing.use = nên dùng mô hình nào để xử lý?

journal.window.thinking.copy.which.model.should.your.key.use = nên dùng mô hình nào với khóa của bạn?

journal.window.thinking.copy.while.this.is.off.processing.asks = khi mục này đang tắt, quá trình xử lý yêu cầu mô hình không suy nghĩ sâu, dù một số mô hình vẫn tự suy nghĩ. bật lên để mô hình được suy nghĩ, có đủ chỗ để hoàn tất. quá trình xử lý đã tinh chỉnh để chạy tốt khi không bật.

journal.window.thinking.copy.you.can.try.setup.again.when = bạn có thể thử thiết lập lại khi đã sẵn sàng.

journal.window.thinking.copy.your.audio.is.transcribed.on.the = âm thanh của bạn được chép lời trên dịch vụ: gửi qua kênh đã xác minh, xử lý, và không giữ lại. đang bật trong lúc dùng xử lý bảo mật.

journal.window.thinking.copy.your.browser.blocked.the.chatgpt.tab = trình duyệt của bạn đã chặn trang đăng nhập ChatGPT. cho phép cửa sổ bật lên cho trang này, rồi thử lại.

journal.window.thinking.copy.your.chatgpt.account.no.longer.offers = tài khoản ChatGPT của bạn không còn cung cấp mô hình bạn đã chọn. chọn mô hình khác.

journal.window.thinking.copy.your.endpoint = điểm cuối của bạn

journal.window.thinking.copy.your.journal.can.t.read.its = nhật ký của bạn không đọc được lượt đăng nhập ChatGPT. bắt đầu lại với ChatGPT.

journal.window.thinking.copy.your.journal.is.here.choose.how = nhật ký của bạn đã ở đây. chọn cách chạy xử lý ở bên dưới.

journal.window.thinking.copy.your.journal.must.verify.the.service = nhật ký của bạn phải xác minh dịch vụ trước khi gửi bất cứ thứ gì. nếu không xác minh được, nhật ký không gửi.

journal.window.thinking.copy.your.journal.needs.to.re.check = nhật ký của bạn cần kiểm tra lại dịch vụ trước khi gửi.

journal.window.thinking.copy.your.journal.s.computer.can.t = máy tính chạy nhật ký không chạy được mô hình trên máy này

journal.window.thinking.copy.your.journal.s.computer.doesn.t = máy tính chạy nhật ký không đủ bộ nhớ cho suy nghĩ trên máy.

journal.window.thinking.copy.your.journal.was.busy.try.again = nhật ký của bạn đang bận. thử lại sau một lát.

journal.window.thinking.copy.your.journal.was.busy.with.other = nhật ký của bạn đang bận việc khác

journal.window.thinking.copy.your.own.endpoint = điểm cuối của riêng bạn

journal.window.thinking.copy.your.own.model = mô hình của riêng bạn

journal.window.thinking.copy.your.sign.in.doesn.t.have = hồ sơ đăng nhập của bạn chưa có xử lý bảo mật. trang quản lý dịch vụ hướng dẫn cách bật.

journal.window.thinking.copy.your.sign.in.s.confidential.processing = xử lý bảo mật trong hồ sơ đăng nhập của bạn đã gồm một nhật ký khác, và chỉ gồm một nhật ký. để dùng ở đây, gỡ nhật ký kia trong trang quản lý dịch vụ, rồi bật lại ở đây.

journal.window.thinking.disclosure.label.current.template = mẫu hiện tại

journal.window.thinking.disclosure.label.exact.ids = mã định danh chính xác

journal.window.thinking.disclosure.label.processing.details = chi tiết xử lý

journal.window.thinking.disclosure.label.show.the.numbers = hiện các con số

journal.window.thinking.endpoint.clear.confirm.action = xóa điểm cuối

journal.window.thinking.endpoint.clear.confirm.body = gỡ thiết lập điểm cuối và chuyển suy nghĩ về mô hình trên máy, hoặc tạm dừng nếu chưa thiết lập mô hình trên máy. mọi thứ đã có trong nhật ký vẫn giữ nguyên.

journal.window.thinking.endpoint.clear.confirm.cancel = giữ điểm cuối

journal.window.thinking.endpoint.clear.confirm.title = xóa điểm cuối tùy chỉnh?

journal.window.thinking.endpoint.model.image.checking = đang kiểm tra xem { $model_name } có đọc hình ảnh không…

journal.window.thinking.endpoint.model.image.not.read = đã lưu điểm cuối, nhưng { $model_name } không nêu đúng màu của ảnh thử, nên mô tả màn hình và ảnh có thể lỗi hoặc sai. nếu cần mô hình đọc được hình ảnh, thử mô hình khác rồi lưu lại.

journal.window.thinking.endpoint.model.image.unchecked = { $reason ->
    [unreachable] đã lưu điểm cuối. không kiểm tra được xem { $model_name } có đọc hình ảnh không: không kết nối được với điểm cuối.
    [timeout] đã lưu điểm cuối. không kiểm tra được xem { $model_name } có đọc hình ảnh không: không phản hồi kịp.
    [busy] đã lưu điểm cuối. không kiểm tra được xem { $model_name } có đọc hình ảnh không: nhật ký của bạn đang bận việc khác.
    [key] đã lưu điểm cuối. không kiểm tra được xem { $model_name } có đọc hình ảnh không: khóa không được chấp nhận.
    [rejected] đã lưu điểm cuối. không kiểm tra được xem { $model_name } có đọc hình ảnh không: yêu cầu bị từ chối.
    [unusable] đã lưu điểm cuối. không kiểm tra được xem { $model_name } có đọc hình ảnh không: phản hồi không có nội dung dùng được.
   *[other] đã lưu điểm cuối. không kiểm tra được xem { $model_name } có đọc hình ảnh không: đã xảy ra sự cố.
}

journal.window.thinking.endpoint.model.image.unchecked.legacy = đã lưu điểm cuối. không kiểm tra được xem { $model_name } có đọc hình ảnh không: { $failure_reason }.

journal.window.thinking.endpoint.model.schema.not.followed = đã lưu điểm cuối, nhưng { $model_name } không trả lời theo dạng có cấu trúc mà quá trình xử lý yêu cầu, nên phần lớn việc xử lý sẽ không chạy được. một số máy chủ không làm được với mọi mô hình: thử mô hình hoặc máy chủ khác rồi lưu lại.

journal.window.thinking.error.confidential.platform = xử lý bảo mật chưa có trên máy giữ nhật ký của bạn.

journal.window.thinking.error.generic = đã xảy ra sự cố. thử lại, nếu vẫn xảy ra thì kiểm tra trạng thái nhật ký.

journal.window.thinking.error.save = không lưu được các cài đặt đó. thử lại, nếu vẫn xảy ra thì kiểm tra trạng thái nhật ký.

journal.window.thinking.error.status.generic = đã xảy ra sự cố. thử lại, nếu vẫn xảy ra thì kiểm tra trạng thái nhật ký.

journal.window.thinking.error.status.save = không lưu được các cài đặt đó. thử lại, nếu vẫn xảy ra thì kiểm tra trạng thái nhật ký.

journal.window.thinking.error.the.pace.read.stopped.before.it.finished = việc đọc tốc độ suy nghĩ đã dừng trước khi hoàn tất

journal.window.thinking.error.thoughts.per.hour.couldn.t.be.read = không đọc được lượt suy nghĩ mỗi giờ.

journal.window.thinking.field.label.credential = thông tin xác thực

journal.window.thinking.field.label.endpoint.url = URL điểm cuối

journal.window.thinking.field.label.facet = khía cạnh

journal.window.thinking.field.label.journal.day = ngày nhật ký

journal.window.thinking.field.label.key = khóa

journal.window.thinking.field.label.model = mô hình

journal.window.thinking.field.label.provider = nhà cung cấp

journal.window.thinking.field.label.served.model = mô hình đang phục vụ

journal.window.thinking.glance.byo.model = đang dùng { $model_name }. khóa bạn thêm ở lại trong nhật ký của bạn, không bao giờ bị chia sẻ

journal.window.thinking.glance.byo.provider = khóa của riêng bạn · { $provider_name }

journal.window.thinking.glance.lane.confirmed.elapsed = { $lane_label } · đã kiểm tra mức sẵn sàng { $elapsed } trước

journal.window.thinking.glance.lane.details = { $lane_label }: { $failure_detail }

journal.window.thinking.heading.couldn.t.load.thinking.settings = không tải được cài đặt suy nghĩ

journal.window.thinking.keys.checking.provider = đang kiểm tra khóa với { $provider_name }…

journal.window.thinking.keys.failed.by.reason.v2 = { $reason ->
    [rejected] khóa này không dùng được: { $provider_name } không chấp nhận. dán khóa khác, hoặc sửa bên { $provider_name } rồi kiểm tra lại.
    [quota] khóa này không dùng được: { $provider_name } báo hiện đã hết hạn mức. dán khóa khác, hoặc sửa bên { $provider_name } rồi kiểm tra lại.
    [network] khóa này không dùng được: không kết nối được với { $provider_name }. kiểm tra kết nối của bạn. dán khóa khác, hoặc sửa bên { $provider_name } rồi kiểm tra lại.
   *[other] khóa này không dùng được: không kiểm tra được { $provider_name }. dán khóa khác, hoặc sửa bên { $provider_name } rồi kiểm tra lại.
}

journal.window.thinking.keys.failed.legacy = khóa này không dùng được: { $failure_reason }. dán khóa khác, hoặc sửa bên { $provider_name } rồi kiểm tra lại.

journal.window.thinking.keys.google.free.use = với khóa Google miễn phí (chưa bật thanh toán API), Google có thể dùng những gì nhật ký của bạn gửi để cải thiện sản phẩm và huấn luyện AI, và có thể có người đọc. điều khoản của Google nói không được dùng khóa miễn phí cho thông tin cá nhân, bảo mật hoặc nhạy cảm, và nhật ký của bạn có thể giữ cả ba. sol pbc khuyên bật thanh toán API: khi đó Google nói không dùng những gì nhật ký của bạn gửi để cải thiện sản phẩm. tại EEA, Thụy Sĩ và Vương quốc Anh, Google cũng áp dụng điều này cho khóa miễn phí.

journal.window.thinking.keys.in.use.manage = đang dùng khóa { $provider_name } · quản lý →

journal.window.thinking.keys.label.provider = khóa { $provider_name } của bạn

journal.window.thinking.keys.manage.provider = quản lý khóa { $provider_name } →

journal.window.thinking.keys.model.absent = { $provider_name } không cung cấp "{ $model_name }" cho khóa này. kiểm tra chính tả, hoặc thử mã mô hình khác.

journal.window.thinking.keys.model.checking = đang kiểm tra { $model_name } với khóa của bạn…

journal.window.thinking.keys.model.failed.by.reason.v2 = { $reason ->
    [rejected] khóa của bạn hoạt động, nhưng { $model_name } không trả lời: { $provider_name } không chấp nhận.
    [quota] khóa của bạn hoạt động, nhưng { $model_name } không trả lời: { $provider_name } báo hiện đã hết hạn mức.
    [network] khóa của bạn hoạt động, nhưng { $model_name } không trả lời: không kết nối được với { $provider_name }. kiểm tra kết nối của bạn.
   *[other] khóa của bạn hoạt động, nhưng { $model_name } không trả lời: không kiểm tra được { $provider_name }.
}

journal.window.thinking.keys.model.provider.instructions = nhập mã mô hình chính xác như { $provider_name } liệt kê. nhật ký sẽ kiểm tra với { $provider_name } trước khi lưu, và bạn có thể đổi lúc nào cũng được.

journal.window.thinking.keys.model.restored = đã ghi nhớ { $model_name }. xử lý bảo mật vẫn đang bật.

journal.window.thinking.keys.model.unresponsive.legacy = khóa của bạn hoạt động, nhưng { $model_name } không trả lời: { $failure_reason }.

journal.window.thinking.keys.openai.endpoint.option = dùng khóa API OpenAI. cách này kết nối thẳng tới OpenAI. với nhà cung cấp tương thích với OpenAI khác, dùng { $endpoint_button }.

journal.window.thinking.keys.paste.provider = dán khóa { $provider_name }

journal.window.thinking.keys.provider.processing.terms = { $provider_name } sẽ thấy những phần trong nhật ký của bạn mà quá trình xử lý dùng đến, theo thỏa thuận riêng của bạn với nhà cung cấp này. { $terms_link }

journal.window.thinking.keys.provider.processing.terms.legacy = { $provider_name } sẽ thấy những phần trong nhật ký của bạn mà quá trình xử lý dùng đến, theo thỏa thuận riêng của bạn với nhà cung cấp này.

journal.window.thinking.keys.reason.network = không kết nối được với { $provider_name }. kiểm tra kết nối của bạn

journal.window.thinking.keys.reason.quota = { $provider_name } báo hiện đã hết hạn mức

journal.window.thinking.keys.reason.rejected = { $provider_name } không chấp nhận

journal.window.thinking.keys.reason.unknown = không kiểm tra được { $provider_name }

journal.window.thinking.keys.verified.provider = khóa { $provider_name } hoạt động, đã kiểm tra { $checked_at }

journal.window.thinking.keys.worked.date = khóa { $provider_name } hoạt động ngày { $checked_at }

journal.window.thinking.keys.worked.undated = khóa { $provider_name } hoạt động ở lần kiểm tra gần nhất. chưa rõ ngày.

journal.window.thinking.label.thinking.events = sự kiện suy nghĩ

journal.window.thinking.label.tool.calls = lần gọi công cụ

journal.window.thinking.lane.attestation.your.journal.must.verify.the.service = nhật ký của bạn phải xác minh dịch vụ trước khi gửi bất cứ thứ gì. nếu không xác minh được, nhật ký không gửi.

journal.window.thinking.lane.check.failed.keep.active = không kiểm tra được thiết lập trên máy. bạn vẫn dùng được { $active_lane }.

journal.window.thinking.lane.claims.no.content.is.retained.no.human = không giữ lại nội dung · không có người xem lại · không dùng nội dung nào để huấn luyện

journal.window.thinking.lane.current.can.continue = bạn vẫn dùng được { $active_lane }.

journal.window.thinking.lane.description.model.requests.stay.on.your.journal = các yêu cầu gửi tới mô hình ở lại trên máy tính của nhật ký.

journal.window.thinking.lane.description.sol.pbc.runs.the.model.on = { $slot1 } chạy mô hình trên GPU bảo mật.

journal.window.thinking.lane.description.your.journal.sends.model.requests.to = nhật ký của bạn gửi các yêu cầu tới mô hình đến nhà cung cấp hoặc điểm cuối bạn chọn. khóa nhà cung cấp ở lại trong nhật ký của bạn.

journal.window.thinking.lane.early.access.the.services.portal.shows.how.to = trang quản lý dịch vụ hướng dẫn cách bật.

journal.window.thinking.lane.egress.when.it.s.on.the.thinking = khi đang bật, lượt suy nghĩ rời khỏi thiết bị của bạn. bản thân nhật ký của bạn không bao giờ rời đi.

journal.window.thinking.lane.endpoint.check = kiểm tra điểm cuối trong { $active_lane }, rồi thử lại.

journal.window.thinking.lane.fact.byo.computer = không cần mô hình suy nghĩ trên máy · lời nói ở lại trên máy

journal.window.thinking.lane.fact.byo.where = nhà cung cấp hoặc điểm cuối bạn chọn

journal.window.thinking.lane.fact.computer.label = trên máy tính của nhật ký

journal.window.thinking.lane.fact.confidential.computer = không cần mô hình suy nghĩ trên máy

journal.window.thinking.lane.fact.confidential.where = GPU bảo mật do sol pbc vận hành

journal.window.thinking.lane.fact.local.computer = dùng vài GB bộ nhớ khi đang hoạt động · lời nói ở lại trên máy

journal.window.thinking.lane.fact.local.where = ở lại trên máy tính của nhật ký

journal.window.thinking.lane.fact.where.label = nơi suy nghĩ chạy

journal.window.thinking.lane.heading.confidential.processing = xử lý bảo mật

journal.window.thinking.lane.label.byo.short = tự chọn

journal.window.thinking.lane.label.confidential.processing = xử lý bảo mật

journal.window.thinking.lane.label.local = trên máy

journal.window.thinking.lane.label.your.own.model = mô hình của riêng bạn

journal.window.thinking.lane.languages.confidential = xử lý bảo mật dùng cùng mô hình đó, với cùng điểm mạnh ở mỗi ngôn ngữ.

journal.window.thinking.lane.languages.local = mô hình trên máy viết tốt nhất bằng tiếng Anh, tiếng Tây Ban Nha, tiếng Pháp, tiếng Ý và tiếng Trung. với các ngôn ngữ khác thì hay sai hơn, và tiếng Thái, tiếng Miến Điện thường bị sai. mô hình của riêng bạn có thế mạnh riêng.

journal.window.thinking.lane.mechanism.sol.pbc.runs.the.model.itself = { $slot1 } tự chạy mô hình trên GPU bảo mật tại Microsoft Azure. ranh giới phần cứng giữ máy chủ đám mây ở ngoài những gì được xử lý. không có nhà cung cấp AI bên thứ ba nào trong luồng xử lý.

journal.window.thinking.lane.retry.or.use.active = thử lại, hoặc dùng { $active_lane }.

journal.window.thinking.lane.schedule.display = ngoài giờ · khi màn hình ngủ

journal.window.thinking.lane.schedule.paused = ngoài giờ · đã tạm dừng

journal.window.thinking.lane.schedule.realtime = chạy ngay

journal.window.thinking.lane.schedule.window = ngoài giờ · { $start } đến { $end }

journal.window.thinking.lane.sub.on.your.journal.s.computer = trên máy tính của nhật ký

journal.window.thinking.lane.sub.operated.by.sol.pbc = do { $slot1 } vận hành

journal.window.thinking.lane.sub.your.key.or.your.own.endpoint = gói ChatGPT, khóa nhà cung cấp hoặc điểm cuối

journal.window.thinking.lane.switch.byo = quá trình xử lý sẽ dùng mô hình của riêng bạn. { $saved_setup } vẫn ở đây.

journal.window.thinking.lane.switch.keep.current = tiếp tục dùng { $current_setup }

journal.window.thinking.lane.switch.local = quá trình xử lý sẽ chạy ngay trên máy tính của nhật ký. thiết lập { $current_setup } của bạn vẫn được lưu. bạn có thể chuyển lại lúc nào cũng được.

journal.window.thinking.lane.switch.local.from.endpoint = quá trình xử lý sẽ chạy ngay trên máy tính của nhật ký. điểm cuối của bạn vẫn được lưu. bạn có thể chuyển lại lúc nào cũng được.

journal.window.thinking.lane.unsupported.keep.active = máy tính chạy nhật ký không có GPU được hỗ trợ, nên mô hình trên máy sẽ quá chậm. bạn vẫn dùng được { $active_lane }.

journal.window.thinking.link.label.minimum.requirements = yêu cầu tối thiểu ↗

journal.window.thinking.local.download.quantity = { $received }{ $slot1 }{ $slot2 } trên{ $slot3 }{ $total }{ $slot4 }{ $slot5 }

journal.window.thinking.local.hardware.gpu.required = máy tính chạy nhật ký chưa chạy được mô hình trên máy. máy cần GPU được hỗ trợ.

journal.window.thinking.local.install.button.sized = cài mô hình trên máy ({ $size })

journal.window.thinking.local.install.note.sized = tải xuống khoảng { $size } về máy tính chạy nhật ký. thao tác này không tự chuyển suy nghĩ sang mô hình đó, và không gỡ được mô hình từ bên trong nhật ký của bạn.

journal.window.thinking.local.install.note.unsized = tải mô hình trên máy về máy tính chạy nhật ký. thao tác này không tự chuyển suy nghĩ sang mô hình đó, và không gỡ được mô hình từ bên trong nhật ký của bạn.

journal.window.thinking.local.requirements.or.own.model = { $requirements_link } hoặc dùng { $own_model_button }

journal.window.thinking.local.standby.battery.pill = đang dùng pin

journal.window.thinking.local.standby.battery.reason = mô hình trên máy đã được gỡ khỏi bộ nhớ cho đến khi máy tính chạy nhật ký cắm nguồn.

journal.window.thinking.local.standby.battery.verdict = đã tạm dừng khi dùng pin

journal.window.thinking.local.standby.deferred.pill = ngoài giờ

journal.window.thinking.local.standby.deferred.reason = mô hình trên máy đã được gỡ khỏi bộ nhớ để chừa chỗ trống. mô hình tự tải lại khi bắt đầu ngoài giờ.

journal.window.thinking.local.standby.deferred.verdict = đang chờ ngoài giờ

journal.window.thinking.local.standby.idle.pill = đang chờ sẵn

journal.window.thinking.local.standby.idle.reason = mô hình trên máy đã giải phóng bộ nhớ khi xử lý xong. mô hình tự tải lại khi có việc mới.

journal.window.thinking.local.standby.idle.verdict = đã gỡ khỏi bộ nhớ khi rảnh

journal.window.thinking.local.standby.paused.pill = đã tạm dừng

journal.window.thinking.local.standby.paused.reason = bật ít nhất một quy tắc ngoài giờ bên dưới, nếu không quá trình xử lý sẽ tiếp tục tạm dừng.

journal.window.thinking.local.standby.paused.verdict = đã tạm dừng xử lý ngoài giờ

journal.window.thinking.local.status.endpoint = điểm cuối

journal.window.thinking.notice.check.again.after.the.local.service = kiểm tra lại sau khi dịch vụ trên máy ổn định.

journal.window.thinking.notice.choose.another.thinking.option = chọn tùy chọn suy nghĩ khác.

journal.window.thinking.notice.finish.local.setup.before.turning.on = hoàn tất thiết lập trên máy trước khi bật suy nghĩ trên máy.

journal.window.thinking.notice.local.thinking.will.stay.in.your = suy nghĩ trên máy sẽ ở lại trong nhật ký của bạn khi mô hình sẵn sàng.

journal.window.thinking.notice.try.checking.again.in.a.moment = thử kiểm tra lại sau một lát.

journal.window.thinking.notice.you.re.pointed.at.your.own = bạn đang trỏ tới điểm cuối riêng. xóa điểm cuối đó để chạy mô hình đi kèm

journal.window.thinking.option.label.all = tất cả

journal.window.thinking.option.label.claude = Claude

journal.window.thinking.option.label.gemini = Gemini

journal.window.thinking.option.label.gpt = GPT

journal.window.thinking.pace.counted.through = đã tính đến { $through_time }.

journal.window.thinking.pace.counted.through.with.thoughts = { $thoughts_quantity ->
   *[other] đã tính đến { $through_time }. giờ này đến hiện tại: { $thoughts_count } lượt suy nghĩ.
}

journal.window.thinking.pace.day.summary = { $day_quantity ->
   *[other] { $period }: { $day_count } lượt suy nghĩ mỗi giờ thường lệ, { $thoughts_quantity ->
      *[other] { $thoughts_count } lượt suy nghĩ
   } trong { $hours_quantity ->
      *[other] { $hours_count } giờ
   } suy nghĩ, { $older_share } về những ngày cũ hơn
}

journal.window.thinking.pace.first.hour.thoughts = { $thoughts_quantity ->
   *[other] nhật ký của bạn đang suy nghĩ: { $thoughts_count } lượt suy nghĩ từ đầu giờ đến nay. tốc độ sẽ hiện ở đây khi hết giờ này.
}

journal.window.thinking.pace.glance.typical.thoughts = { $thoughts_quantity ->
   *[other] { $thoughts_count } lượt suy nghĩ mỗi giờ thường lệ trong 24 giờ qua →
}

journal.window.thinking.pace.hour.summary = { $thoughts_quantity ->
   *[other] { $period }: { $thoughts_count } lượt suy nghĩ, { $older_quantity ->
      *[other] { $older_count }
   } về những ngày cũ hơn
}

journal.window.thinking.pace.none.finished.hours = { $hours_quantity ->
   *[other] chưa có lượt nào hoàn tất trong { $hours_count } giờ qua.
}

journal.window.thinking.pace.period.none.finished = { $period }: chưa có lượt nào hoàn tất

journal.window.thinking.pace.thinking.hours = { $hours_quantity ->
   *[other] mỗi giờ suy nghĩ thường lệ. nhật ký của bạn đã suy nghĩ xong trong { $finished_quantity ->
      *[other] { $finished_count }
   } trên { $hours_count } giờ qua.
}

journal.window.thinking.pace.typical.level = thường lệ { $level }

journal.window.thinking.pace.unfinished.share = { $share } số lượt nhật ký đã chạy

journal.window.thinking.pressure.dismiss = bỏ qua

journal.window.thinking.pressure.local.body = vài lượt suy nghĩ trên máy gần đây không hoàn tất. bạn có thể chuyển xử lý sang ngoài giờ, chuyển sang tùy chọn bên ngoài máy của bạn, hoặc chạy nhật ký trên máy tính không dùng đến.

journal.window.thinking.pressure.local.body.gpu = GPU không còn đủ bộ nhớ trống để khởi động mô hình trên máy. bạn có thể chuyển xử lý sang ngoài giờ, chuyển sang tùy chọn bên ngoài máy của bạn, hoặc chạy nhật ký trên máy tính không dùng đến.

journal.window.thinking.pressure.local.heading = suy nghĩ trên máy đang chạy nặng trên máy tính của nhật ký

journal.window.thinking.pressure.local.primary = đặt lịch ngoài giờ

journal.window.thinking.pressure.local.secondary = xem tùy chọn bên ngoài máy

journal.window.thinking.pressure.local.tertiary = tận dụng máy tính không dùng đến

journal.window.thinking.pressure.stt.body.fallback = việc nhận dạng lời nói trên máy đã tạm dừng để chờ bộ nhớ trống. bản ghi âm của bạn vẫn an toàn và sẽ được xử lý tiếp khi có thêm bộ nhớ, hoặc bạn có thể mở xử lý bảo mật để chép lời bên ngoài máy của bạn.

journal.window.thinking.pressure.stt.body.measured = việc nhận dạng lời nói trên máy đã tạm dừng vì bộ nhớ trống tụt xuống dưới { $floor } GB (còn { $available } GB trống). bản ghi âm của bạn vẫn an toàn và sẽ được xử lý tiếp khi có thêm bộ nhớ, hoặc bạn có thể mở xử lý bảo mật để chép lời bên ngoài máy của bạn.

journal.window.thinking.pressure.stt.heading = việc chép lời nói đang chờ bộ nhớ

journal.window.thinking.pressure.stt.primary = mở xử lý bảo mật

journal.window.thinking.pressure.stt.secondary = chuyển nhật ký sang máy tính không dùng đến

journal.window.thinking.provider.local = Trên máy

journal.window.thinking.response.error.confidential.off.status = không tắt được xử lý bảo mật. thử lại, nếu vẫn xảy ra thì kiểm tra trạng thái nhật ký.

journal.window.thinking.response.error.confidential.on.status = không bật được xử lý bảo mật. thử lại, nếu vẫn xảy ra thì kiểm tra trạng thái nhật ký.

journal.window.thinking.response.error.key.check.status = không kiểm tra được khóa của bạn. thử lại, nếu vẫn xảy ra thì kiểm tra trạng thái nhật ký.

journal.window.thinking.response.error.log.unconfirmed.status = đã lưu thay đổi, nhưng nhật ký không xác nhận được dòng log của thay đổi đó. kiểm tra trạng thái nhật ký.

journal.window.thinking.run.read.activities = { $quantity ->
   *[other] lần chạy này đã đọc { $count } hoạt động ngày { $day }.
}

journal.window.thinking.run.read.activities.since = { $quantity ->
   *[other] lần chạy này đã đọc { $count } hoạt động ngày { $day }, và những gì nhật ký xử lý từ { $start_time }.
}

journal.window.thinking.run.read.activities.stories = { $quantity ->
   *[other] lần chạy này đã đọc { $count } hoạt động ngày { $day }, cùng lời kể đầy đủ của { $stories } hoạt động trong số đó.
}

journal.window.thinking.run.read.entries = { $quantity ->
   *[other] lần chạy này đã đọc { $count } mục ngày { $day }.
}

journal.window.thinking.run.read.incomplete = lần chạy này không đọc được mọi thứ của ngày đó.

journal.window.thinking.runs.all.completed = { $runs_quantity ->
   *[other] mọi lần chạy trong ngày này ({ $runs_count }) đã hoàn tất.
}

journal.window.thinking.runs.all.day = lần chạy ngày { $day }

journal.window.thinking.runs.answer.truncated = mô hình đã chạm giới hạn trước khi trả lời xong.

journal.window.thinking.runs.column.facet = khía cạnh

journal.window.thinking.runs.column.model = mô hình

journal.window.thinking.runs.column.output = đầu ra

journal.window.thinking.runs.column.provider = nhà cung cấp

journal.window.thinking.runs.column.ran = bắt đầu

journal.window.thinking.runs.column.runtime = thời gian chạy

journal.window.thinking.runs.column.status = trạng thái

journal.window.thinking.runs.confirmation.time = xác nhận lần cuối { $confirmation_time }

journal.window.thinking.runs.day.none.in.facet = { $runs_quantity ->
   *[other] { $runs_count } lần chạy trong ngày này, không có lần nào ở { $facet_name }.
}

journal.window.thinking.runs.facet.all.completed = { $runs_quantity ->
   *[other] mọi lần chạy ở { $facet_name } trong ngày này ({ $runs_count }) đã hoàn tất.
}

journal.window.thinking.runs.failed.total = { $failed_quantity ->
   *[other] { $failed_count } thất bại
}

journal.window.thinking.runs.filter.failed.only = chỉ lần chạy thất bại

journal.window.thinking.runs.find.experiences = tìm trải nghiệm trong một khía cạnh

journal.window.thinking.runs.group.completed = { $runs_quantity ->
   *[other] đã hoàn tất { $runs_count } lần chạy { $talent_name }.
}

journal.window.thinking.runs.group.completed.duration = { $runs_quantity ->
   *[other] đã hoàn tất { $runs_count } lần chạy { $talent_name }, { $duration } mỗi lượt.
}

journal.window.thinking.runs.group.completed.model = { $runs_quantity ->
   *[other] đã hoàn tất { $runs_count } lần chạy { $talent_name } trên { $model_name }.
}

journal.window.thinking.runs.group.completed.model.duration = { $runs_quantity ->
   *[other] đã hoàn tất { $runs_count } lần chạy { $talent_name } trên { $model_name }, { $duration } mỗi lượt.
}

journal.window.thinking.runs.group.failed = { $runs_quantity ->
   *[other] { $runs_count } lần chạy { $talent_name } thất bại.
}

journal.window.thinking.runs.group.failed.duration = { $runs_quantity ->
   *[other] { $runs_count } lần chạy { $talent_name } thất bại, { $duration } mỗi lượt.
}

journal.window.thinking.runs.group.failed.model = { $runs_quantity ->
   *[other] { $runs_count } lần chạy { $talent_name } thất bại trên { $model_name }.
}

journal.window.thinking.runs.group.failed.model.duration = { $runs_quantity ->
   *[other] { $runs_count } lần chạy { $talent_name } thất bại trên { $model_name }, { $duration } mỗi lượt.
}

journal.window.thinking.runs.group.model.line = chạy trên { $model_name }.

journal.window.thinking.runs.group.running = { $runs_quantity ->
   *[other] { $runs_count } lần chạy { $talent_name } vẫn đang chạy.
}

journal.window.thinking.runs.group.running.model = { $runs_quantity ->
   *[other] { $runs_count } lần chạy { $talent_name } vẫn đang chạy trên { $model_name }.
}

journal.window.thinking.runs.group.summary.model = { $runs_quantity ->
   *[other] { $runs_count } lần chạy { $talent_name } trên { $model_name }.
}

journal.window.thinking.runs.group.summary.model.duration = { $runs_quantity ->
   *[other] { $runs_count } lần chạy { $talent_name } trên { $model_name }, { $duration } mỗi lượt.
}

journal.window.thinking.runs.group.total.and.failed = { $runs_quantity ->
   *[other] { $runs_count } lần chạy · { $failed_quantity ->
      *[other] { $failed_count }
   } thất bại
}

journal.window.thinking.runs.none.for.facet = không có lần chạy nào trong ngày này thuộc { $facet_name }.

journal.window.thinking.runs.quoted.task = "{ $task }"

journal.window.thinking.runs.review.experiences = kiểm tra trải nghiệm bị trùng

journal.window.thinking.runs.show.more = { $next_quantity ->
   *[other] hiện thêm { $next_count } lần chạy · còn { $remaining_quantity ->
      *[other] { $remaining_count }
   }
}

journal.window.thinking.runs.status.completed = đã hoàn tất

journal.window.thinking.runs.status.failed = thất bại

journal.window.thinking.runs.status.running = đang chạy

journal.window.thinking.runs.status.unknown = không rõ

journal.window.thinking.runs.suggest.facts = đề xuất thông tin về thực thể

journal.window.thinking.runs.talent.exact.id = mã định danh chính xác: { $talent_id }

journal.window.thinking.runs.total = { $runs_quantity ->
   *[other] { $runs_count } lần chạy
}

journal.window.thinking.runs.updated.days.reason = có nội dung được thêm hoặc thay đổi trong những ngày này sau lượt suy nghĩ hàng ngày gần nhất, hoặc lượt đó chưa hoàn tất.

journal.window.thinking.runs.updated.days.summary = { $quantity ->
   *[other] suy nghĩ chưa xử lý xong { $count } ngày
}

journal.window.thinking.runs.updated.days.year = { $quantity ->
   *[other] { $year } · { $count } ngày
}

journal.window.thinking.schedule.awake.mac.desktop = nhật ký của bạn chỉ xử lý trong khung giờ này khi máy mac đang thức. mở Cài đặt hệ thống, chọn Năng lượng, rồi bật "Không cho phép tự động ngủ khi màn hình tắt". nhật ký sẽ tạm giữ công việc của mô hình trong các lần thức ngắn chạy nền.

journal.window.thinking.schedule.awake.mac.laptop = nhật ký của bạn chỉ xử lý trong khung giờ này khi máy mac đang thức. mở Cài đặt hệ thống, chọn Pin, rồi Tùy chọn…, và bật "Khi sử dụng bộ tiếp hợp nguồn, không cho phép tự động ngủ khi màn hình tắt" (hoạt động khi cắm nguồn và mở nắp máy). nhật ký sẽ tạm giữ công việc của mô hình trong các lần thức ngắn chạy nền.

journal.window.thinking.schedule.awake.other = nhật ký của bạn chỉ xử lý trong khung giờ này khi máy tính chạy nhật ký vẫn thức.

journal.window.thinking.schedule.battery.label = tạm dừng xử lý khi dùng pin

journal.window.thinking.schedule.battery.note = tạm giữ suy nghĩ và gỡ mô hình trên máy khỏi bộ nhớ cho đến khi máy tính chạy nhật ký cắm nguồn.

journal.window.thinking.schedule.display.label = khi màn hình đang ngủ

journal.window.thinking.schedule.display.sub = chờ 2 phút sau khi màn hình tắt rồi mới bắt đầu.

journal.window.thinking.schedule.display.windows = tính năng nhận diện màn hình ngủ chưa có trên windows.

journal.window.thinking.schedule.heading = thời điểm nhật ký xử lý

journal.window.thinking.schedule.intro = giữ cho máy tính chạy nhật ký yên tĩnh ban ngày bằng cách chuyển xử lý sang ngoài giờ hoặc gỡ mô hình trên máy khỏi bộ nhớ khi xử lý xong.

journal.window.thinking.schedule.mode.deferred.label = chỉ ngoài giờ

journal.window.thinking.schedule.mode.deferred.sub = tạm giữ xử lý cho đến khi đáp ứng một trong các quy tắc bên dưới.

journal.window.thinking.schedule.mode.realtime.label = ngay lập tức

journal.window.thinking.schedule.mode.realtime.sub = xử lý bản ghi âm và màn hình mới ngay khi vào nhật ký.

journal.window.thinking.schedule.no.active.rule = bật ít nhất một quy tắc ngoài giờ, nếu không quá trình xử lý sẽ tiếp tục tạm dừng.

journal.window.thinking.schedule.save = lưu lịch chạy

journal.window.thinking.schedule.save.error = không lưu được lịch chạy. thử lại.

journal.window.thinking.schedule.saved = đã lưu lịch chạy.

journal.window.thinking.schedule.unload.label = gỡ mô hình trên máy khỏi bộ nhớ khi không suy nghĩ

journal.window.thinking.schedule.unload.note = giải phóng bộ nhớ của mô hình trên máy sau 10 phút rảnh hoặc ngoài giờ, và tự tải lại khi cần.

journal.window.thinking.schedule.window.from = từ

journal.window.thinking.schedule.window.label = trong khung giờ hàng ngày

journal.window.thinking.schedule.window.same.time = giờ bắt đầu và kết thúc phải khác nhau, nếu không khung giờ sẽ luôn đóng.

journal.window.thinking.schedule.window.to = đến

journal.window.thinking.section.heading.claude = Claude

journal.window.thinking.section.heading.gemini = Gemini

journal.window.thinking.section.heading.gpt = GPT

journal.window.thinking.section.heading.local = trên máy

journal.window.thinking.section.heading.run.instructions = chỉ dẫn lần chạy

journal.window.thinking.section.heading.runs = lần chạy

journal.window.thinking.section.heading.saved.request = yêu cầu đã lưu

journal.window.thinking.section.heading.thoughts.per.hour = lượt suy nghĩ mỗi giờ

journal.window.thinking.section.heading.where.the.thinking.happens = nơi suy nghĩ diễn ra

journal.window.thinking.section.heading.your.journal.s.computer.can.t = máy tính chạy nhật ký không chạy được suy nghĩ trên máy

journal.window.thinking.setup.spare.body = bạn cũng có thể chạy nhật ký trên máy tính để bàn không dùng đến hoặc máy luôn bật và kết nối từ máy này qua mạng của bạn. hoàn tất thiết lập ở đây trước, hoặc cài solstone trực tiếp trên máy kia.

journal.window.thinking.setup.spare.summary = thay vào đó, dành máy tính không dùng đến cho nhật ký?

journal.window.thinking.spare.footer.link = chạy nhật ký trên máy tính không dùng đến →

journal.window.thinking.spare.footer.prompt = muốn giữ máy tính dùng hàng ngày thật nhẹ?

journal.window.thinking.spare.heading = chạy nhật ký trên máy tính không dùng đến

journal.window.thinking.spare.intro = nhật ký của bạn có thể chạy trên máy tính để bàn cũ hoặc máy luôn bật ở nhà để máy dùng hàng ngày luôn nhẹ và kết nối qua mạng của bạn. nhật ký của bạn luôn riêng tư và chỉ là của bạn.

journal.window.thinking.spare.step1.action = mở sao lưu

journal.window.thinking.spare.step1.body = bật sao lưu được mã hóa và lưu khóa khôi phục để lịch sử của bạn chuyển đi nguyên vẹn.

journal.window.thinking.spare.step1.heading = 1. sao lưu nhật ký này

journal.window.thinking.spare.step2.action = mở hướng dẫn cài

journal.window.thinking.spare.step2.body = cài solstone trên máy tính không dùng đến và chọn "khôi phục từ bản sao lưu" khi thiết lập.

journal.window.thinking.spare.step2.heading = 2. cài solstone trên máy tính không dùng đến

journal.window.thinking.spare.step3.body = khi máy tính không dùng đến đã chạy, mở trang kết nối mạng trên máy đó để ghép nối máy tính dùng hàng ngày, giúp bạn đọc, tìm kiếm và chia sẻ với nhật ký qua mạng của bạn.

journal.window.thinking.spare.step3.heading = 3. ghép nối máy tính dùng hàng ngày

journal.window.thinking.status.active = đang hoạt động

journal.window.thinking.status.off = đang tắt

journal.window.thinking.status.text.about.older.days = về những ngày cũ hơn

journal.window.thinking.status.text.add.a.key.or.endpoint = hoặc dùng khóa / điểm cuối →

journal.window.thinking.status.text.continue.in.browser = tiếp tục trong trình duyệt →

journal.window.thinking.status.text.details = chi tiết →

journal.window.thinking.status.text.downloading.the.local.model = đang tải xuống mô hình trên máy.

journal.window.thinking.status.text.manage = quản lý →

journal.window.thinking.status.text.manage.endpoint = quản lý điểm cuối →

journal.window.thinking.status.text.no.busy.hour.yet = chưa có giờ bận

journal.window.thinking.status.text.not.available = không có sẵn

journal.window.thinking.status.text.not.in.use.while.confidential.processing = không dùng trong khi xử lý bảo mật đang bật.

journal.window.thinking.status.text.not.in.use.while.your.own = không dùng trong khi đang đặt điểm cuối riêng.

journal.window.thinking.status.text.of.the.thinking.was.about.older = số lượt suy nghĩ về những ngày cũ hơn

journal.window.thinking.status.text.older.days = những ngày cũ hơn

journal.window.thinking.status.text.one.at.a.time.the.one = mỗi lần một mục. mục có dấu chấm là mục đang hoạt động.

journal.window.thinking.status.text.pick.a.different.provider = ‹ chọn nhà cung cấp khác

journal.window.thinking.status.text.pick.one.of.these.or.choose = chọn một mục ở đây, hoặc chọn sau.

journal.window.thinking.status.text.pick.one.use.local.when.it = chọn một: chạy trên máy tính của nhật ký, dùng xử lý bảo mật, hoặc kết nối mô hình của riêng bạn.

journal.window.thinking.status.text.recent.days = những ngày gần đây

journal.window.thinking.status.text.right.now = ngay lúc này

journal.window.thinking.status.text.run.a.thinking.model.right.in = chạy mô hình suy nghĩ ngay trong nhật ký của bạn.

journal.window.thinking.status.text.set.up = thiết lập →

journal.window.thinking.status.text.set.up.the.bundled.model = thiết lập mô hình đi kèm →

journal.window.thinking.status.text.thinking = ‹ suy nghĩ

journal.window.thinking.status.text.thoughts.that.day = lượt suy nghĩ ngày đó

journal.window.thinking.status.text.turn.off.confidential.processing.first.then = tắt xử lý bảo mật trước, rồi chuyển sang mô hình đi kèm trên máy.

journal.window.thinking.status.text.turn.on.local = bật trên máy →

journal.window.thinking.status.text.typical.hour = giờ thường lệ

journal.window.thinking.status.text.use.a.google.ai.studio.key = dùng khóa Google AI Studio.

journal.window.thinking.status.text.using.endpoint.manage = đang dùng điểm cuối · quản lý →

journal.window.thinking.status.text.you.can.switch.back.anytime = bạn có thể chuyển lại lúc nào cũng được.

journal.window.thinking.status.text.you.re.pointed.at.your.own = bạn đang trỏ tới điểm cuối riêng. xóa điểm cuối đó để chạy mô hình đi kèm

journal.window.thinking.status.text.your.journal.hasn.t.finished.any = nhật ký của bạn chưa suy nghĩ xong lượt nào trong 30 ngày qua. khi có lượt hoàn tất, tốc độ sẽ hiện ở đây.

journal.window.thinking.sub.bundled.local.thinking.isn.t.available = suy nghĩ trên máy đi kèm chưa có trên máy giữ nhật ký của bạn.

journal.window.thinking.sub.checking.local.readiness = đang kiểm tra mức sẵn sàng trên máy.

journal.window.thinking.sub.couldn.t.check.local.setup = không kiểm tra được thiết lập trên máy

journal.window.thinking.sub.couldn.t.get.local.thinking.ready = không chuẩn bị được suy nghĩ trên máy

journal.window.thinking.sub.local.setup.is.not.finished.yet = chưa thiết lập xong trên máy

journal.window.thinking.sub.local.thinking.isn.t.ready.yet = suy nghĩ trên máy chưa sẵn sàng

journal.window.thinking.sub.setting.up.a.local.model = đang thiết lập mô hình trên máy…

journal.window.thinking.sub.starting.the.local.model = đang khởi động mô hình trên máy…

journal.window.thinking.sub.you.re.pointed.at.your.own = bạn đang trỏ tới điểm cuối riêng

journal.window.thinking.sub.your.journal.s.computer.can.run = máy tính chạy nhật ký có thể chạy mô hình trên máy

journal.window.thinking.sub.your.journal.s.computer.can.t = máy tính chạy nhật ký chưa chạy được mô hình trên máy

journal.window.thinking.sub.your.journal.s.computer.can.t.variant2 = máy tính chạy nhật ký không chạy được suy nghĩ trên máy

journal.window.thinking.sub.your.journal.s.computer.needs.more = máy tính chạy nhật ký cần thêm bộ nhớ cho suy nghĩ trên máy

journal.window.thinking.sub.your.own.endpoint.didn.t.answer = điểm cuối riêng của bạn không phản hồi

journal.window.thinking.text.loading.thinking.settings = đang tải cài đặt suy nghĩ…

journal.window.thinking.thinking.brain.headline.can.t.reach.confidential.processing.right = hiện không kết nối được với xử lý bảo mật

journal.window.thinking.thinking.brain.headline.checking.on.thinking = đang kiểm tra suy nghĩ

journal.window.thinking.thinking.brain.headline.confidential.processing.isn.t.active.for = xử lý bảo mật không hoạt động cho hồ sơ đăng nhập này

journal.window.thinking.thinking.brain.headline.local.thinking.isn.t.running = suy nghĩ trên máy không chạy

journal.window.thinking.thinking.brain.headline.setting.up.local.thinking = đang thiết lập suy nghĩ trên máy

journal.window.thinking.thinking.brain.headline.thinking.is.ready = suy nghĩ đã sẵn sàng

journal.window.thinking.thinking.brain.headline.thinking.isn.t.set.up.yet = chưa thiết lập suy nghĩ

journal.window.thinking.thinking.brain.headline.thinking.needs.attention = suy nghĩ cần bạn xem

journal.window.thinking.thinking.brain.headline.thinking.status.unavailable = trạng thái suy nghĩ không có sẵn

journal.window.thinking.thinking.brain.reason.a.check.is.already.running = đang có một lượt kiểm tra chạy

journal.window.thinking.thinking.brain.reason.chatgpt.usage.limit.reached = đã đạt giới hạn dùng ChatGPT

journal.window.thinking.thinking.brain.reason.checking.now = đang kiểm tra

journal.window.thinking.thinking.brain.reason.confidential.processing.isn.t.active.for = xử lý bảo mật không hoạt động cho hồ sơ đăng nhập này

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.model = không kết nối được với mô hình

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.provider = không kết nối được với nhà cung cấp

journal.window.thinking.thinking.brain.reason.couldn.t.reach.the.service.to = không kết nối được với dịch vụ để xác minh

journal.window.thinking.thinking.brain.reason.hardware.verification.is.unavailable = xác minh phần cứng không có sẵn

journal.window.thinking.thinking.brain.reason.it.needs.supported.hardware = cần phần cứng được hỗ trợ

journal.window.thinking.thinking.brain.reason.no.key.added.yet = chưa thêm khóa

journal.window.thinking.thinking.brain.reason.not.checked.yet = chưa kiểm tra

journal.window.thinking.thinking.brain.reason.nothing.chosen.yet = chưa chọn gì

journal.window.thinking.thinking.brain.reason.ok = ok

journal.window.thinking.thinking.brain.reason.signed.out.of.chatgpt = đã đăng xuất khỏi ChatGPT

journal.window.thinking.thinking.brain.reason.the.answer.couldn.t.be.read = không đọc được câu trả lời

journal.window.thinking.thinking.brain.reason.the.check.couldn.t.finish = lượt kiểm tra không hoàn tất được

journal.window.thinking.thinking.brain.reason.the.check.was.cut.short = lượt kiểm tra bị ngắt giữa chừng

journal.window.thinking.thinking.brain.reason.the.key.was.refused = khóa đã bị từ chối

journal.window.thinking.thinking.brain.reason.the.last.check.can.t.be = không đọc được lần kiểm tra gần nhất

journal.window.thinking.thinking.brain.reason.the.last.check.didn.t.finish = lần kiểm tra gần nhất không hoàn tất

journal.window.thinking.thinking.brain.reason.the.last.check.is.out.of = lần kiểm tra gần nhất đã cũ

journal.window.thinking.thinking.brain.reason.the.last.check.was.interrupted = lần kiểm tra gần nhất bị gián đoạn

journal.window.thinking.thinking.brain.reason.the.local.model.changed.since.it = mô hình trên máy đã thay đổi từ lần kiểm tra trước

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.installed = chưa cài mô hình trên máy

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.running = mô hình trên máy không chạy

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.can = không đọc được trạng thái mô hình trên máy

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.is = trạng thái mô hình trên máy đã cũ

journal.window.thinking.thinking.brain.reason.the.local.model.stopped.responding = mô hình trên máy ngừng phản hồi

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the = mô hình không trả lời lượt kiểm tra

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the.variant2 = mô hình không trả lời đúng dạng

journal.window.thinking.thinking.brain.reason.the.model.isn.t.available.right = mô hình hiện không có sẵn

journal.window.thinking.thinking.brain.reason.the.model.wasn.t.found = không tìm thấy mô hình

journal.window.thinking.thinking.brain.reason.the.provider.s.usage.limit.was = đã đạt giới hạn dùng của nhà cung cấp

journal.window.thinking.thinking.brain.reason.the.request.was.turned.down = yêu cầu đã bị từ chối

journal.window.thinking.thinking.brain.reason.the.service.didn.t.pass.verification = dịch vụ không vượt qua xác minh

journal.window.thinking.thinking.brain.reason.the.thinking.settings.need.fixing = cài đặt suy nghĩ cần sửa

journal.window.thinking.thinking.brain.reason.this.chatgpt.account.isn.t.eligible = tài khoản ChatGPT này không đủ điều kiện

journal.window.thinking.thinking.brain.reason.your.endpoint.isn.t.fully.set = chưa thiết lập xong điểm cuối của bạn

journal.window.thinking.thinking.brain.reason.your.journal.needs.to.verify.the = nhật ký của bạn cần xác minh lại dịch vụ

journal.window.thinking.thinking.component.status.unknown.unknown = không rõ

journal.window.thinking.thinking.response.error.or.detail.a.required.field.is.missing = thiếu trường bắt buộc.

journal.window.thinking.thinking.response.error.or.detail.attempt.id.is.required = cần attempt_id

journal.window.thinking.thinking.response.error.or.detail.byo.local.endpoint.is.active = điểm cuối trên máy tự chọn đang hoạt động

journal.window.thinking.thinking.response.error.or.detail.choose.which.model.to.use.with = chọn mô hình dùng với khóa của bạn trước.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned = không tắt được xử lý bảo mật. thử lại, nếu vẫn xảy ra thì kiểm tra trạng thái nhật ký.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned.variant2 = không bật được xử lý bảo mật. thử lại, nếu vẫn xảy ra thì kiểm tra trạng thái nhật ký.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.being.turned = đang bật xử lý bảo mật. bật xong trong trang quản lý dịch vụ.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.set.up = đã thiết lập xử lý bảo mật.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.not.active = xử lý bảo mật không hoạt động.

journal.window.thinking.thinking.response.error.or.detail.endpoint.url.must.be.an.http = endpoint_url phải là URL http hoặc https có máy chủ

journal.window.thinking.thinking.response.error.or.detail.local.status.can.t.be.changed = hiện không đổi được trạng thái trên máy; kiểm tra lại

journal.window.thinking.thinking.response.error.or.detail.local.status.changed.check.again = trạng thái trên máy đã đổi; kiểm tra lại

journal.window.thinking.thinking.response.error.or.detail.local.thinking.can.t.start.on = suy nghĩ trên máy không khởi động được trên máy tính chạy nhật ký.

journal.window.thinking.thinking.response.error.or.detail.model.must.be.a.non.empty = model phải là chuỗi không rỗng.

journal.window.thinking.thinking.response.error.or.detail.no.data.provided = không có dữ liệu gửi kèm

journal.window.thinking.thinking.response.error.or.detail.one.of.those.values.couldn.t = không dùng được một trong các giá trị đó.

journal.window.thinking.thinking.response.error.or.detail.operation.already.running = thao tác đang chạy

journal.window.thinking.thinking.response.error.or.detail.runtime.retry.requires.the.current.recovery = thử lại môi trường chạy cần trạng thái khôi phục hiện tại

journal.window.thinking.thinking.response.error.or.detail.that.request.had.no.data.in = yêu cầu đó không có dữ liệu.

journal.window.thinking.thinking.response.error.or.detail.that.setting.couldn.t.be.saved = không lưu được cài đặt đó vì có một giá trị không hợp lệ.

journal.window.thinking.thinking.response.error.or.detail.that.url.needs.to.start.with = URL đó cần bắt đầu bằng http:// hoặc https:// và nêu tên máy chủ.

journal.window.thinking.thinking.response.error.or.detail.those.settings.couldn.t.be.saved = không lưu được các cài đặt đó lúc này vì đang bận. thử lại sau một lát.

journal.window.thinking.thinking.response.error.or.detail.value.must.be.a.string = giá trị phải là chuỗi

journal.window.thinking.thinking.response.error.or.detail.value.must.not.be.empty = giá trị không được để trống

journal.window.thinking.thinking.response.error.or.detail.your.change.was.saved.but.your = đã lưu thay đổi, nhưng nhật ký không xác nhận được dòng log của thay đổi đó. kiểm tra trạng thái nhật ký.

journal.window.thinking.thinking.response.error.or.detail.your.key.couldn.t.be.checked = không kiểm tra được khóa của bạn. thử lại, nếu vẫn xảy ra thì kiểm tra trạng thái nhật ký.

journal.window.thinking.thinking.response.error.or.detail.your.settings.are.busy.try.again = cài đặt đang bận. thử lại.

journal.window.thinking.tooltip.this.run.left.no.log = lần chạy này không để lại log

journal.window.thinking.visible.text.active = đang hoạt động

journal.window.thinking.visible.text.all = tất cả

journal.window.thinking.visible.text.all.runs.for.this.day = mọi lần chạy trong ngày này

journal.window.thinking.visible.text.busiest.hour = giờ bận nhất

journal.window.thinking.visible.text.catching.up = đang xử lý phần còn chờ

journal.window.thinking.visible.text.check.back.soon = kiểm tra lại sau một lát.

journal.window.thinking.visible.text.checking = đang kiểm tra

journal.window.thinking.visible.text.checking.local.readiness = đang kiểm tra mức sẵn sàng trên máy

journal.window.thinking.visible.text.couldn.t.load.runs = không tải được các lần chạy

journal.window.thinking.visible.text.couldn.t.load.that.output = không tải được đầu ra đó

journal.window.thinking.visible.text.couldn.t.load.that.run = không tải được lần chạy đó

journal.window.thinking.visible.text.couldn.t.load.the.current.template = không tải được mẫu hiện tại

journal.window.thinking.visible.text.didn.t.finish = không hoàn tất

journal.window.thinking.visible.text.each.thought.is.one.run.your = mỗi lượt suy nghĩ là một lần chạy nhật ký đã hoàn tất, tính vào giờ hoàn tất.

journal.window.thinking.visible.text.it.needs.supported.hardware = cần phần cứng được hỗ trợ.

journal.window.thinking.visible.text.loading.current.template = đang tải mẫu hiện tại…

journal.window.thinking.visible.text.loading.output = đang tải đầu ra…

journal.window.thinking.visible.text.loading.run.details = đang tải chi tiết lần chạy…

journal.window.thinking.visible.text.loading.runs = đang tải các lần chạy…

journal.window.thinking.visible.text.loading.thinking.settings = đang tải cài đặt suy nghĩ…

journal.window.thinking.visible.text.loading.your.processing.setup = đang tải thiết lập xử lý…

journal.window.thinking.visible.text.minimum.requirements = yêu cầu tối thiểu ↗

journal.window.thinking.visible.text.no.failed.runs.match.this.view = không có lần chạy thất bại nào khớp màn hình này

journal.window.thinking.visible.text.no.request.text.was.saved.for = không có văn bản yêu cầu nào được lưu cho lần chạy này.

journal.window.thinking.visible.text.no.runs.in.this.facet.on = không có lần chạy nào thuộc khía cạnh này trong ngày này

journal.window.thinking.visible.text.no.runs.of.this.kind.on = không có lần chạy nào thuộc loại này trong ngày này

journal.window.thinking.visible.text.no.runs.on.this.day = không có lần chạy nào trong ngày này

journal.window.thinking.visible.text.no.runs.on.this.day.match = không có lần chạy nào trong ngày này khớp màn hình hiện tại. thử xem tất cả lần chạy hoặc ngày khác.

journal.window.thinking.visible.text.off = đang tắt

journal.window.thinking.visible.text.older.days = những ngày cũ hơn

journal.window.thinking.visible.text.one.at.a.time.the.one = mỗi lần một mục. mục có dấu chấm là mục đang hoạt động.

journal.window.thinking.visible.text.pick = chọn

journal.window.thinking.visible.text.reading.your.journal.s.thinking = đang đọc suy nghĩ của nhật ký…

journal.window.thinking.visible.text.recent.days = những ngày gần đây

journal.window.thinking.visible.text.run.a.thinking.model.right.in = chạy mô hình suy nghĩ ngay trong nhật ký của bạn.

journal.window.thinking.visible.text.run.log = log lần chạy

journal.window.thinking.visible.text.runs.appear.here.when.processing.takes = các lần chạy hiện ở đây khi quá trình xử lý diễn ra.

journal.window.thinking.visible.text.show.all.facets = hiện tất cả khía cạnh

journal.window.thinking.visible.text.show.all.runs = hiện tất cả lần chạy

journal.window.thinking.visible.text.still.working = vẫn đang chạy…

journal.window.thinking.visible.text.stored.text = văn bản đã lưu

journal.window.thinking.visible.text.thinking.hasn.t.caught.up.with = suy nghĩ chưa xử lý xong những ngày này:

journal.window.thinking.visible.text.this.run.doesn.t.have.a = lần chạy này không có đầu ra đã lưu.

journal.window.thinking.visible.text.this.run.is.still.in.progress = lần chạy này vẫn đang thực hiện.

journal.window.thinking.visible.text.this.uses.the.current.template.and = phần này dùng mẫu và cài đặt hiện tại, không phải toàn bộ chỉ dẫn của lần chạy này. phần giữ chỗ có thể chưa điền.

journal.window.thinking.visible.text.thoughts.per.hour = lượt suy nghĩ mỗi giờ

journal.window.thinking.visible.text.thoughts.per.hour.couldn.t.be = không đọc được lượt suy nghĩ mỗi giờ.

journal.window.thinking.visible.text.try.again = thử lại

journal.window.thinking.visible.text.typical.hour = giờ thường lệ

journal.window.thinking.visible.text.use.a.google.ai.studio.key = dùng khóa Google AI Studio.

journal.window.thinking.visible.text.use.an.anthropic.api.key = dùng khóa API Anthropic.

journal.window.thinking.visible.text.use.an.openai.api.key = dùng khóa API OpenAI.

journal.window.thinking.visible.text.you.re.pointed.at.your.own = bạn đang trỏ tới điểm cuối riêng. xóa điểm cuối đó để chạy mô hình đi kèm

journal.window.thinking.window.explanation.checking.whether.your.journal.s.computer = đang kiểm tra xem máy tính chạy nhật ký có chạy được mô hình trên máy không.

journal.window.thinking.window.explanation.choose.another.thinking.option.your.journal = chọn tùy chọn suy nghĩ khác. nhật ký của bạn giữ mọi thứ cho đến khi bạn chọn.

journal.window.thinking.window.explanation.choose.or.check.your.model.in = chọn hoặc kiểm tra mô hình trong phần thiết lập.

journal.window.thinking.window.explanation.choose.where.the.thinking.happens.your = chọn nơi suy nghĩ diễn ra. nhật ký của bạn giữ mọi thứ cho đến khi bạn chọn.

journal.window.thinking.window.explanation.couldn.t.check.local.setup = không kiểm tra được thiết lập trên máy.

journal.window.thinking.window.explanation.couldn.t.check.local.setup.check = không kiểm tra được thiết lập trên máy. kiểm tra lại sau một lát.

journal.window.thinking.window.explanation.couldn.t.finish.that.request = không hoàn tất được yêu cầu đó.

journal.window.thinking.window.explanation.couldn.t.get.local.thinking.ready = không chuẩn bị được suy nghĩ trên máy.

journal.window.thinking.window.explanation.couldn.t.tell.whether.your.journal = không xác định được máy tính chạy nhật ký có chạy được mô hình trên máy không.

journal.window.thinking.window.explanation.each.day.of.the.last.by = mỗi ngày trong 30 ngày qua, theo giờ thường lệ của ngày đó

journal.window.thinking.window.explanation.each.hour.of.the.last = từng giờ trong 24 giờ qua

journal.window.thinking.window.explanation.each.hour.of.the.last.days = từng giờ trong 7 ngày qua

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing = hoàn tất thiết lập xử lý bảo mật

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing.your = hoàn tất thiết lập xử lý bảo mật. nhật ký của bạn giữ mọi thứ cho đến khi bạn xong.

journal.window.thinking.window.explanation.finish.setting.up.local.thinking = hoàn tất thiết lập suy nghĩ trên máy

journal.window.thinking.window.explanation.finish.setting.up.local.thinking.your = hoàn tất thiết lập suy nghĩ trên máy. nhật ký của bạn giữ mọi thứ cho đến khi bạn xong.

journal.window.thinking.window.explanation.finish.setting.up.your.own.model = hoàn tất thiết lập mô hình của riêng bạn

journal.window.thinking.window.explanation.finish.setting.up.your.own.model.variant2 = hoàn tất thiết lập mô hình của riêng bạn. nhật ký của bạn giữ mọi thứ cho đến khi bạn xong.

journal.window.thinking.window.explanation.installed.but.it.won.t.start = đã cài, nhưng không khởi động được trên máy tính chạy nhật ký.

journal.window.thinking.window.explanation.installed.waiting.for.processing.to.confirm = đã cài. đang chờ xử lý xác nhận sẵn sàng.

journal.window.thinking.window.explanation.local.setup.couldn.t.be.cancelled = không hủy được thiết lập trên máy. kiểm tra lại sau một lát.

journal.window.thinking.window.explanation.local.setup.didn.t.start.check = không khởi động được thiết lập trên máy. kiểm tra lại sau một lát.

journal.window.thinking.window.explanation.local.setup.is.already.running.check = thiết lập trên máy đang chạy. kiểm tra lại sau một lát.

journal.window.thinking.window.explanation.local.thinking.couldn.t.be.turned = không bật được suy nghĩ trên máy. thử lại sau một lát.

journal.window.thinking.window.explanation.local.thinking.is.getting.ready.your = suy nghĩ trên máy đang được chuẩn bị. nhật ký của bạn giữ mọi thứ cho đến lúc đó.

journal.window.thinking.window.explanation.local.thinking.isn.t.available.where = suy nghĩ trên máy không có trên máy giữ nhật ký của bạn

journal.window.thinking.window.explanation.local.thinking.isn.t.ready.yet = suy nghĩ trên máy chưa sẵn sàng.

journal.window.thinking.window.explanation.no.detail.was.recorded.for.this = không có chi tiết nào được ghi nhận cho bước này

journal.window.thinking.window.explanation.not.set.up.on.your.journal = chưa thiết lập trên máy tính chạy nhật ký.

journal.window.thinking.window.explanation.point.at.a.bar.or.select = nhấn hoặc trỏ vào một cột, hoặc chọn biểu đồ rồi dùng phím mũi tên.

journal.window.thinking.window.explanation.qwen.b.local = Qwen 3.5 4B (trên máy)

journal.window.thinking.window.explanation.some.run.details.aren.t.available = một số chi tiết lần chạy hiện không có sẵn.

journal.window.thinking.window.explanation.that.run.isn.t.available = lần chạy đó không có sẵn.

journal.window.thinking.window.explanation.tool.call.did.not.complete = lần gọi công cụ không hoàn tất

journal.window.thinking.window.explanation.your.journal.s.computer.can.t = máy tính chạy nhật ký không chạy được suy nghĩ trên máy

journal.window.thinking.window.explanation.your.journal.s.computer.can.t.variant2 = máy tính chạy nhật ký không chạy được suy nghĩ trên máy. chọn tùy chọn khác khi sẵn sàng. nhật ký của bạn giữ mọi thứ cho đến lúc đó.

journal.window.thinking.window.explanation.your.model.is.ready.you.can = mô hình của bạn đã sẵn sàng. bạn có thể đổi trong phần thiết lập.

journal.window.thinking.window.explanation.your.own.endpoint.couldn.t.be = không xóa được điểm cuối riêng của bạn. thử lại sau một lát.

journal.window.thinking.window.state.text.a.saved.key = khóa đã lưu

journal.window.thinking.window.state.text.confidential.processing = xử lý bảo mật

journal.window.thinking.window.state.text.continue.in.browser = tiếp tục trong trình duyệt →

journal.window.thinking.window.state.text.couldn.t.check = không kiểm tra được

journal.window.thinking.window.state.text.did.not.complete = không hoàn tất

journal.window.thinking.window.state.text.endpoint.cleared = đã xóa điểm cuối

journal.window.thinking.window.state.text.endpoint.saved = đã lưu điểm cuối

journal.window.thinking.window.state.text.entity.detection = nhận diện thực thể

journal.window.thinking.window.state.text.entity.facts = thông tin thực thể

journal.window.thinking.window.state.text.just.now = vừa xong

journal.window.thinking.window.state.text.not.active = không hoạt động

journal.window.thinking.window.state.text.not.ready = chưa sẵn sàng

journal.window.thinking.window.state.text.not.yet = chưa

journal.window.thinking.window.state.text.possible.names = tên đề xuất

journal.window.thinking.window.state.text.run.log = log lần chạy

journal.window.thinking.window.state.text.screen.descriptions = mô tả màn hình

journal.window.thinking.window.state.text.setup.needed = cần thiết lập

journal.window.thinking.window.state.text.still.running = vẫn đang chạy

journal.window.thinking.window.state.text.thinking.events = sự kiện suy nghĩ

journal.window.thinking.window.state.text.tool.calls = lần gọi công cụ

journal.window.thinking.window.state.text.under = dưới 1%

journal.window.thinking.window.state.text.your.endpoint = điểm cuối của bạn

journal.window.speakers.source.system = âm thanh hệ thống

journal.window.speakers.source.imported = đã nhập

journal.window.speakers.error.voice.required = mở lại giọng nói này. trong terminal, chạy `solstone call speakers presence CLUSTER_ID`. rồi thử lại thao tác đặt tên hoặc bỏ qua giọng nói kèm `--lines-digest CODE`.

journal.window.speakers.error.voice.update = cập nhật solstone để đặt tên cho giọng nói này.

journal.window.speakers.line.confirm.refresh = đã xác nhận người nói. nhật ký sẽ cập nhật bản tóm tắt.

journal.window.speakers.line.correct.refresh = đã sửa câu nói. nhật ký sẽ cập nhật bản tóm tắt.
