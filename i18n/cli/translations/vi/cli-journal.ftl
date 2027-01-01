journal.cli.about.os.release.unavailable = giới thiệu: không có { $release_file }: { $error }

journal.cli.about.resource.unavailable = không đọc được thông tin giới thiệu của nhật ký. kiểm tra xem nhật ký có đang chạy không, rồi thử lại.

journal.cli.about.usage.journal = cách dùng: { $syntax }

journal.cli.about.usage.remote = cách dùng: { $syntax }

journal.cli.client.date.short = { $weekday }, { $day } { $month }

journal.cli.client.date.short.year = { $weekday }, { $day } { $month }, { $year }

journal.cli.client.erase.backups.conflict = lỗi: chọn { $from_backups } hoặc { $skip_backups }, không chọn cả hai.

journal.cli.client.erase.backups.missing = lỗi: chưa thiết lập sao lưu nên không có bản sao lưu nào để gỡ.

journal.cli.client.erase.backups.next = tiếp theo sẽ gỡ khỏi bản sao lưu của bạn.

journal.cli.client.erase.backups.resume = sẽ gỡ khỏi bản sao lưu của bạn khi tiếp tục sao lưu.

journal.cli.client.erase.backups.unavailable.here = lỗi: nhật ký của bạn không gỡ được mục khỏi bản sao lưu. hãy truyền { $skip_backups } để chỉ xóa hẳn khỏi nhật ký của bạn.

journal.cli.client.erase.backups.unchecked = lỗi: lúc này nhật ký của bạn chưa kiểm tra được bản sao lưu. thử lại, hoặc truyền { $skip_backups } để xóa hẳn mà không gỡ khỏi bản sao lưu.

journal.cli.client.error.detail = lỗi: { $detail }

journal.cli.client.error.malformed = không đọc được phản hồi từ nhật ký.

journal.cli.client.error.not.set.up = nhật ký của bạn chưa thiết lập xong. hoàn tất thiết lập ban đầu, rồi thử lại.

journal.cli.client.error.port.closed = quyền truy cập trên máy qua cổng này đang đóng. hãy dùng tài khoản chạy nhật ký của bạn, kiểm tra xem đã chọn đúng nhật ký chưa và thử lại mà không đặt { $variable }.

journal.cli.client.error.target.unavailable = không kết nối được tới nhật ký đã chọn. kiểm tra xem nhật ký có đang chạy và socket hoặc cổng có thuộc về nhật ký đó không. để chọn cổng TCP, đặt { $variable }.

journal.cli.client.error.target.unavailable.v2 = không kết nối được tới nhật ký đã chọn. hãy kiểm tra xem nhật ký có đang chạy không (chạy { $up_cmd }, mở ứng dụng journal hoặc kiểm tra { $doctor_cmd }), hoặc đặt { $variable } để chọn cổng TCP. để kết nối tác nhân lập trình, chạy { $mcp_cmd }.

journal.cli.client.error.timeout = nhật ký không phản hồi kịp thời gian.

journal.cli.client.error.unreachable = không kết nối được tới nhật ký của bạn qua { $http }.

journal.cli.client.error.unreachable.v2 = không kết nối được tới nhật ký của bạn qua { $http }. hãy kiểm tra xem nhật ký có đang chạy không (chạy { $up_cmd }, mở ứng dụng journal hoặc kiểm tra { $doctor_cmd }). để kết nối tác nhân lập trình, chạy { $mcp_cmd }.

journal.cli.client.error.unreadable = nhật ký trả về lỗi không đọc được.

journal.cli.client.lock.acquire = không lấy được khóa tệp đi kèm: { $error }

journal.cli.client.lock.open = không mở được tệp khóa: { $error }

journal.cli.client.missing.argument = lỗi: thiếu đối số { $argument }

journal.cli.client.network.cli.pair.join.hint = liên kết thiết bị này bằng:

journal.cli.client.network.cli.pair.local.network.closed = không bắt đầu ghép nối được. nhật ký của bạn đang đóng với các thiết bị trên mạng cục bộ. chạy `{ $call_open }` để ghép nối thiết bị khác qua mạng cục bộ, hoặc bật mạng riêng để ghép nối qua máy chủ chuyển tiếp.

journal.cli.client.network.cli.pair.no.lan.address = không bắt đầu ghép nối được. nhật ký của bạn chưa kết nối được qua địa chỉ mạng nào. bật mạng riêng để ghép nối từ bất cứ đâu, hoặc kết nối thiết bị này với mạng ở nhà.

journal.cli.client.network.clients.empty = không có máy khách nào được phép.

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  lần cuối kết nối { $when }

journal.cli.client.network.device.fingerprint.absent = không có thiết bị đã ghép nối nào có mã nhận diện { $fingerprint }

journal.cli.client.network.device.label.absent = không có thiết bị đã ghép nối nào có nhãn { $label }

journal.cli.client.network.device.label.cleared = nhãn thiết bị đặt thành: (đã xóa)

journal.cli.client.network.device.label.set = nhãn thiết bị đặt thành: { $label }

journal.cli.client.network.devices.empty = chưa liên kết thiết bị nào.

journal.cli.client.network.devices.seen = - { $label } · đã thêm { $added } · lần cuối kết nối { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = thiết bị đã ghép nối: { $total }

journal.cli.client.network.journal.id = id nhật ký:              { $id }

journal.cli.client.network.label.options = lỗi: chỉ định { $label } hoặc { $clear }

journal.cli.client.network.linked.systems.heading = hệ thống đã liên kết:

journal.cli.client.network.listen.state = trạng thái { $protocol }: (truy vấn { $convey } { $path } để xem trạng thái trực tiếp)

journal.cli.client.network.local.network.open = nhật ký của bạn đang mở với thiết bị trên mạng cục bộ. thiết bị cùng mạng có thể ghép nối trực tiếp.

journal.cli.client.network.local.network.this.pc = nhật ký của bạn đang đóng với thiết bị trên mạng cục bộ. ứng dụng { $brand } trên máy tính này vẫn ghép nối được, và thiết bị qua máy chủ chuyển tiếp cũng vậy khi mạng riêng đang bật.

journal.cli.client.network.local.network.windows.asks = windows có thể hỏi xem journal có được dùng mạng của bạn không. trên tài khoản thường, quản trị viên phải cho phép. nếu windows không hỏi mà thiết bị vẫn không kết nối được tới nhật ký của bạn, có thể một lựa chọn trước đó trong windows đang chặn journal. quản trị viên có thể cho phép trong { $security }, tại { $firewall }.

journal.cli.client.network.mark.none = danh tính nhật ký được tạo khi dấu nhận biết được khóa lại trong lúc thiết lập ban đầu.

journal.cli.client.network.mark.unavailable = dấu nhận biết của nhật ký: hiện không có sẵn

journal.cli.client.network.observer.pause = { $verb } hiện chưa có.

journal.cli.client.network.operation = thao tác: { $phase }

journal.cli.client.network.option.float = lỗi: tùy chọn cần giá trị số thực.

journal.cli.client.network.pair.complete = yêu cầu ghép nối đã hoàn tất; thiết bị sẽ hiện trong `{ $command }`.

journal.cli.client.network.pair.device = thiết bị: { $device }

journal.cli.client.network.pair.expired = hết thời gian chờ. mã ghép nối đã hết hạn.

journal.cli.client.network.pair.fingerprint = mã nhận diện { $ca }: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = dấu nhận biết: { $mark }

journal.cli.client.network.pair.paired = đã ghép nối: { $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent }   { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }mã nhận diện:  { $fingerprint }

journal.cli.client.network.pair.wait = đang chờ hệ thống liên kết…

journal.cli.client.network.portal.approve = tiếp tục để phê duyệt → { $url }

journal.cli.client.network.posture.direct = cách kết nối: trực tiếp

journal.cli.client.network.posture.private = cách kết nối: mạng riêng

journal.cli.client.network.private.enrolled = đã đăng ký thiết bị: có

journal.cli.client.network.private.link.needs.subscription = mạng riêng của bạn chưa bật. đã lưu sự đồng ý của bạn. bật xong trong trang quản lý dịch vụ, rồi bật lại ở đây:

journal.cli.client.network.private.link.setting.up = đang thiết lập mạng riêng của bạn...

journal.cli.client.network.private.link.subscribing = mạng riêng của bạn chưa bật. đã lưu sự đồng ý của bạn. bật xong trong trang quản lý dịch vụ trong vòng một giờ, rồi nhật ký của bạn sẽ tự nhận ra:

journal.cli.client.network.private.state.enabled = trạng thái: đang bật

journal.cli.client.network.private.state.inconsistent = trạng thái: cần sửa

journal.cli.client.network.private.state.not.enabled = trạng thái: đang tắt

journal.cli.client.network.private.state.other = trạng thái: { $state }

journal.cli.client.network.private.state.unknown = trạng thái: không rõ

journal.cli.client.network.private.unenrolled = đã đăng ký thiết bị: không

journal.cli.client.network.reach.direct = cách kết nối tới nhật ký: trực tiếp

journal.cli.client.network.reach.private = cách kết nối tới nhật ký: mạng riêng

journal.cli.client.network.relay.url = URL máy chủ chuyển tiếp: { $url }

journal.cli.client.network.role.invalid = vai trò không hợp lệ; cần một trong: { $phone }, { $observer }

journal.cli.client.network.status.enrolled = đã đăng ký thiết bị:     có

journal.cli.client.network.status.network.enabled = mạng riêng:              đang bật

journal.cli.client.network.status.network.inconsistent = mạng riêng:              cần sửa

journal.cli.client.network.status.network.not.enabled = mạng riêng:              đang tắt

journal.cli.client.network.status.network.other = mạng riêng:              { $state }

journal.cli.client.network.status.network.unknown = mạng riêng:              không rõ

journal.cli.client.network.status.relay = URL máy chủ chuyển tiếp: { $url }

journal.cli.client.network.status.relay.absent = URL máy chủ chuyển tiếp: không có

journal.cli.client.network.status.unenrolled = đã đăng ký thiết bị:     không

journal.cli.client.network.time.day = { $quantity ->
    *[other] { $quantity } ngày trước
}

journal.cli.client.network.time.hour = { $quantity ->
    *[other] { $quantity } giờ trước
}

journal.cli.client.network.time.minute = { $quantity ->
    *[other] { $quantity } phút trước
}

journal.cli.client.network.time.month = { $quantity ->
    *[other] { $quantity } tháng trước
}

journal.cli.client.network.time.second = { $quantity ->
    *[other] { $quantity } giây trước
}

journal.cli.client.network.time.week = { $quantity ->
    *[other] { $quantity } tuần trước
}

journal.cli.client.network.timeout.integer = lỗi: tùy chọn { $flag } cần số nguyên.

journal.cli.client.network.unpaired = đã hủy ghép nối.

journal.cli.client.option.required = lỗi: cần tùy chọn { $option }.

journal.cli.client.option.unknown = lỗi: tùy chọn không rõ { $option }.

journal.cli.client.option.value = lỗi: tùy chọn { $option } cần đối số.

journal.cli.client.port.invalid = { $variable } phải là số nguyên từ 1 đến 65535.

journal.cli.client.qr.too.large = liên kết quá dài để hiện dưới dạng mã { $qr } trên terminal; hãy sao chép liên kết ở trên.

journal.cli.client.stdin.read = không đọc được { $input } của { $brand } gốc: { $error }

journal.cli.client.transport.timeout = { $method } { $path } vượt quá thời gian chờ { $service } trên máy (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } vượt quá thời gian chờ { $service } trên máy (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = đã chuyển '{ $name }' vào thùng rác.

journal.cli.client.trash.moved.day = đã chuyển '{ $name }' vào thùng rác. mục sẽ bị xóa hẳn vào { $day } nếu không được lấy lại.

journal.cli.client.trash.moved.failed = đã chuyển '{ $name }' vào thùng rác. chưa xóa hẳn được lúc này.

journal.cli.client.trash.moved.failed.day = đã chuyển '{ $name }' vào thùng rác. chưa xóa hẳn được lúc này. mục sẽ bị xóa hẳn vào { $day } nếu không được lấy lại.

journal.cli.grab.alternatives.days = các ngày có sẵn (5 ngày gần nhất):

journal.cli.grab.alternatives.screens = các màn hình có sẵn trong { $day }/{ $stream }/{ $segment }:

journal.cli.grab.alternatives.segments = các đoạn có sẵn trong { $day }/{ $stream }:

journal.cli.grab.alternatives.streams = các luồng dữ liệu có sẵn trong { $day }:

journal.cli.grab.error.captured.not.analyzed = màn hình { $screen } trong { $segment } có video nhưng không có phần phân tích

journal.cli.grab.error.day.not.found = không tìm thấy ngày { $day }

journal.cli.grab.error.decode.failed.ids = không giải mã được frame id: { $ids }

journal.cli.grab.error.decode.invalid.rgb = không giải mã được video: khung RGB không hợp lệ

journal.cli.grab.error.decode.no.video = không giải mã được video: không có luồng video

journal.cli.grab.error.decode.video = không giải mã được video: { $error }

journal.cli.grab.error.decoder.init = không khởi tạo được bộ giải mã video: { $error }

journal.cli.grab.error.force.requires.out = { $force_flag } cần { $out_flag }

journal.cli.grab.error.frame.id.positive = frame id phải là số nguyên dương: nhận được '{ $token }'

journal.cli.grab.error.frame.id.unique = frame id phải là duy nhất: { $frame_id }

journal.cli.grab.error.frame.not.found = không tìm thấy frame id { $frame_id } trong { $screen } cho { $segment }

journal.cli.grab.error.invalid.frame.id = frame id không hợp lệ

journal.cli.grab.error.invalid.level4 = dữ liệu đầu ra cấp 4 không hợp lệ

journal.cli.grab.error.invalid.level5a = dữ liệu đầu ra cấp 5a không hợp lệ

journal.cli.grab.error.invalid.render.payload = dữ liệu kết xuất không hợp lệ

journal.cli.grab.error.invalid.segment.key = đoạn { $segment } không phải khóa { $format } hợp lệ

journal.cli.grab.error.io = không truy cập được { $path }: { $error }

journal.cli.grab.error.legacy.schema = tệp màn hình dùng lược đồ trước frame_id; không chọn được khung hình

journal.cli.grab.error.multiple.ids.require.out = nhiều frame id cần { $out_flag }

journal.cli.grab.error.out.exists = đường dẫn đầu ra đã tồn tại (dùng { $force_flag }): { $paths }

journal.cli.grab.error.out.extension = { $out_flag } phải kết thúc bằng { $extensions }

journal.cli.grab.error.out.filename = đường dẫn đầu ra không có tên tệp hợp lệ

journal.cli.grab.error.out.requires.five.tokens = { $out_flag } cần day stream segment screen và frame-id

journal.cli.grab.error.save.image = không lưu được hình ảnh: { $error }

journal.cli.grab.error.screen.not.found = không tìm thấy màn hình { $screen } trong { $day }/{ $stream }/{ $segment }

journal.cli.grab.error.segment.not.found = không tìm thấy đoạn { $segment } trong { $day }/{ $stream }

journal.cli.grab.error.segment.two.folders = đoạn { $segment } có hai thư mục trong { $day }, và cả hai đều có bản ghi màn hình. grab không biết bạn muốn mở thư mục nào, nên hãy mở trực tiếp một thư mục:

journal.cli.grab.error.stream.not.found = không tìm thấy luồng dữ liệu { $stream } trong { $day }

journal.cli.grab.error.timestamp.finite = dấu thời gian phải hữu hạn

journal.cli.grab.error.timestamp.invalid = dấu thời gian không hợp lệ

journal.cli.grab.error.timestamp.range = dấu thời gian nằm ngoài phạm vi

journal.cli.grab.error.too.many.tokens = grab nhận tối đa 5 đối số theo vị trí: day stream segment screen frame-id

journal.cli.grab.error.unsupported.level = cấp độ đầu ra không được hỗ trợ

journal.cli.grab.error.unsupported.level.named = cấp độ đầu ra không được hỗ trợ: { $level }

journal.cli.grab.error.video.missing = không tìm thấy video gốc cho màn hình { $screen } trong { $segment }

journal.cli.grab.error.video.missing.with.reason = { $reason }; chỉ còn truy cập được siêu dữ liệu qua: { $command }

journal.cli.grab.frame.note.error = lỗi: { $text }

journal.cli.grab.header.abs.time = abs_time

journal.cli.grab.header.connector = cổng kết nối

journal.cli.grab.header.day = ngày

journal.cli.grab.header.end = kết thúc

journal.cli.grab.header.frame.id = frame_id

journal.cli.grab.header.frames.analyzed = frames_analyzed

journal.cli.grab.header.notes = ghi chú

journal.cli.grab.header.position = vị trí

journal.cli.grab.header.primary = chính

journal.cli.grab.header.screen = màn hình

journal.cli.grab.header.screens = màn hình

journal.cli.grab.header.segment = đoạn

journal.cli.grab.header.segments = đoạn

journal.cli.grab.header.start = bắt đầu

journal.cli.grab.header.status = trạng thái

journal.cli.grab.header.stream = luồng dữ liệu

journal.cli.grab.header.streams = luồng dữ liệu

journal.cli.grab.header.timestamp = dấu thời gian

journal.cli.grab.level4.empty = không có khung hình đủ điều kiện trong phần phân tích màn hình này.

journal.cli.grab.level4.footer = kiểm tra:      { $inspect_command }{ $line_break }lưu một khung: { $save_one_command }{ $line_break }lưu nhiều:     { $save_many_command }{ $line_break }{ $line_break }cách grab trích xuất khung hình:{ $line_break }  để lưu khung hình, grab giải mã video từ đầu đến frame_id cao nhất{ $line_break }  bạn yêu cầu. khi lưu 7,12,23 trong một lần, số khung hình phải giải mã{ $line_break }  bằng với khi chỉ lưu 23. yêu cầu khung hình từ cùng màn hình trong một lần.{ $line_break }  dùng tên tệp hình ảnh cho PATH, kể cả khi lưu nhiều khung hình.

journal.cli.grab.level4.legacy = không có khung hình nào được phân tích: tệp dùng lược đồ trước frame_id

journal.cli.grab.level4.missing.video = không dùng được chế độ lưu: { $reason }.{ $line_break }siêu dữ liệu khung hình ở trên vẫn đọc được.{ $line_break }{ $line_break }kiểm tra: { $command }

journal.cli.grab.level5a.footer = lưu: { $save_command }{ $line_break }theo lô: { $batch_command }

journal.cli.grab.level5a.frame = khung hình: { $value }

journal.cli.grab.level5a.jsonl = JSONL: { $value }

journal.cli.grab.level5a.notes = ghi chú: { $value }

journal.cli.grab.level5a.screen = màn hình: { $value }

journal.cli.grab.level5a.time = thời gian: { $value }

journal.cli.grab.level5a.video = video: { $value }

journal.cli.grab.missing.reason.offload = bạn đã xóa video gốc sau khi bản sao lưu đã sao chép video đó

journal.cli.grab.missing.reason.owner = bạn đã xóa video gốc

journal.cli.grab.missing.reason.policy = bạn đã xóa video gốc sau khi cài đặt thời gian giữ đánh dấu video đó

journal.cli.grab.missing.reason.trash = video gốc đang trong thùng rác; bạn có thể lấy lại trong cài đặt

journal.cli.grab.missing.reason.unknown = video gốc không còn trong nhật ký của bạn

journal.cli.grab.next = tiếp theo: { $command }

journal.cli.grab.saved = đã lưu { $path }

journal.cli.grab.status.analyzed = đã phân tích

journal.cli.grab.status.captured = đã lưu video, không có phần phân tích

journal.cli.grab.status.missing.offload = đã phân tích; bạn đã xóa video gốc sau khi bản sao lưu đã sao chép video đó

journal.cli.grab.status.missing.owner = đã phân tích; bạn đã xóa video gốc

journal.cli.grab.status.missing.policy = đã phân tích; bạn đã xóa video gốc sau khi cài đặt thời gian giữ đánh dấu video đó

journal.cli.grab.status.missing.trash = đã phân tích; video gốc đang trong thùng rác

journal.cli.grab.status.missing.unknown = đã phân tích; video gốc không còn trong nhật ký của bạn

journal.cli.install.archive.binary = thiếu { $binary_name } trong tệp nén

journal.cli.install.archive.digest = { $algorithm } không khớp: cần { $expected }, nhận được { $actual }

journal.cli.install.archive.download = không tải xuống được: { $message }

journal.cli.install.archive.host = máy chủ tải xuống bị từ chối: { $host }

journal.cli.install.archive.origin = nguồn tải xuống không có sẵn tại { $host }: { $message }

journal.cli.install.archive.path = thành phần tệp nén thoát ra ngoài thư mục đích: { $path }

journal.cli.install.archive.redirect = vượt quá giới hạn chặng chuyển hướng khi tải xuống: { $limit }

journal.cli.install.archive.scheme = giao thức tải xuống bị từ chối cho { $host }: { $scheme }

journal.cli.install.archive.size = { $quantity ->
    *[other] kích thước tải xuống không khớp: cần { $expected } byte, nhận được { $actual }
}

journal.cli.install.archive.userinfo = phần authority của URL tải xuống không được chứa userinfo: { $authority }

journal.cli.install.backend.metal = backend phải là "metal" nếu được cung cấp

journal.cli.install.backend.unavailable = backend trên máy đã yêu cầu không có trên nền tảng này

journal.cli.install.component.packaged = lỗi bản dựng: thành phần này đi kèm trong gói, thử lại cũng không có tác dụng

journal.cli.install.component.unfetched = lỗi bản dựng: bản dựng này không tải xuống thành phần này, thử lại cũng không có tác dụng

journal.cli.install.coreml.asset.digest = mã băm tài nguyên parakeet { $coreml } không khớp cho { $file }: cần { $expected }, tìm thấy { $found }

journal.cli.install.coreml.asset.incomplete = tài nguyên mô hình lời nói chưa đầy đủ

journal.cli.install.coreml.asset.missing = thiếu tài nguyên parakeet { $coreml }: { $file }; cài bằng lệnh: { $install_command }

journal.cli.install.coreml.asset.read = không đọc được { $file }: { $error }

journal.cli.install.coreml.asset.size = kích thước tài nguyên parakeet { $coreml } không khớp cho { $file }: cần { $expected }, tìm thấy { $found }

journal.cli.install.coreml.attempt.changed = lần thử cài mô hình lời nói đã thay đổi.

journal.cli.install.coreml.cache.directory = thư mục bộ nhớ đệm tệp báo hiệu parakeet { $coreml } ({ $installed }) không khớp với cấu hình ({ $configured })

journal.cli.install.coreml.catalog.conflict = các hàng trong danh mục { $artifact } có phiên bản xung đột

journal.cli.install.coreml.catalog.empty = không tìm thấy hàng nào trong danh mục { $artifact }

journal.cli.install.coreml.catalog.mismatch = phiên bản danh mục parakeet { $coreml } không khớp: tìm thấy { $found }, cần { $expected }

journal.cli.install.coreml.platform = parakeet { $coreml } chỉ được hỗ trợ trên { $host }, không hỗ trợ trên { $os_name }/{ $arch }

journal.cli.install.coreml.publication.lock = không lấy được khóa đặt vào vị trí: { $error }

journal.cli.install.coreml.publish.restore = { $error }; không khôi phục được: { $restore }

journal.cli.install.coreml.sentinel.not.ready = tệp báo hiệu parakeet { $coreml } chưa sẵn sàng: { $path }; cài bằng lệnh: { $install_command }

journal.cli.install.coreml.sentinel.removed = tệp báo hiệu hiện có đã bị gỡ trước khi đặt vào vị trí

journal.cli.install.cuda.integrity = lỗi tính toàn vẹn môi trường chạy cuda

journal.cli.install.disk.insufficient = không đủ dung lượng để tải xong mô hình

journal.cli.install.fingerprint.artifact = thiếu { $field }

journal.cli.install.fingerprint.backend = thiếu backend

journal.cli.install.fingerprint.missing = thiếu mã nhận diện lần thử

journal.cli.install.fingerprint.runtime = thiếu khóa tệp được tạo của môi trường chạy

journal.cli.install.fit.artifact.local = tệp được tạo của nhà cung cấp trên máy

journal.cli.install.fit.artifact.parakeet = mô hình lời nói parakeet.cpp

journal.cli.install.fit.artifact.rfdetr = tệp được tạo của rf-detr.cpp

journal.cli.install.fit.check.disk = ổ đĩa

journal.cli.install.fit.check.gpu = gpu

journal.cli.install.fit.check.platform = nền tảng

journal.cli.install.fit.check.ram = ram

journal.cli.install.fit.disk.insufficient = không đủ dung lượng ổ đĩa cho { $requirement } (cần { $required } GB, còn trống { $available } GB)

journal.cli.install.fit.disk.insufficient.named = không đủ dung lượng ổ đĩa cho { $requirement } (cần { $required } GB, còn trống { $available } GB): { $known }

journal.cli.install.fit.disk.insufficient.named.unknown = không đủ dung lượng ổ đĩa cho { $requirement } (cần { $required } GB, còn trống { $available } GB): { $known }; không rõ kích thước tải xuống cho { $unknown }

journal.cli.install.fit.disk.insufficient.unknown = không đủ dung lượng ổ đĩa cho { $requirement } (cần { $required } GB, còn trống { $available } GB); không rõ kích thước tải xuống cho { $unknown }

journal.cli.install.fit.disk.item.cuda.tarball = CUDA llama-server tarball

journal.cli.install.fit.disk.item.gguf.model = mô hình GGUF

journal.cli.install.fit.disk.item.llama.tarball = llama-server tarball

journal.cli.install.fit.disk.item.mlx.model = mô hình MLX

journal.cli.install.fit.disk.item.mmproj = mmproj

journal.cli.install.fit.disk.item.parakeet.model = mô hình parakeet GGUF

journal.cli.install.fit.disk.item.rfdetr.cli = tệp nhị phân rf-detr CLI

journal.cli.install.fit.disk.item.rfdetr.model = mô hình rf-detr GGUF

journal.cli.install.fit.disk.ok = còn trống { $available } GB cho { $required } GB ({ $requirement })

journal.cli.install.fit.disk.ok.unknown = còn trống { $available } GB; { $requirement } cần { $required } GB; không rõ kích thước tải xuống cho { $unknown }

journal.cli.install.fit.disk.overflow = tràn số dung lượng ổ đĩa trống

journal.cli.install.fit.disk.requirement.bundled = cài tài nguyên đi kèm

journal.cli.install.fit.disk.requirement.downloads = các tệp tải xuống đã biết

journal.cli.install.fit.disk.unavailable = không xác minh được dung lượng ổ đĩa trống tại { $path }: { $error }

journal.cli.install.fit.disk.unavailable.unknown = không xác minh được dung lượng ổ đĩa trống tại { $path }: { $error }; không rõ kích thước tải xuống cho { $unknown }

journal.cli.install.fit.disk.unsupported = không hỗ trợ kiểm tra dung lượng ổ đĩa trên nền tảng này

journal.cli.install.fit.gpu.cuda.memory.unknown = backend đã chọn là { $backend }: { $reason }; không rõ bộ nhớ GPU

journal.cli.install.fit.gpu.cuda.ok = đã chọn backend CUDA: { $reason }

journal.cli.install.fit.gpu.cuda.ok.cpu = đã chọn backend CUDA: { $reason }; mô hình chạy trên GPU; chép lời chạy trên CPU của máy này

journal.cli.install.fit.gpu.cuda.ok.unified = đã chọn backend CUDA: { $reason }; bộ nhớ phân tầng GPU dùng MemAvailable của hệ thống

journal.cli.install.fit.gpu.cuda.ok.unified.cpu = đã chọn backend CUDA: { $reason }; bộ nhớ phân tầng GPU dùng MemAvailable của hệ thống; mô hình chạy trên GPU; chép lời chạy trên CPU của máy này

journal.cli.install.fit.gpu.cuda.probe.unavailable = không kiểm tra thử được GPU NVIDIA; backend đã chọn là { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar = GPU { $name } có { $available } GB; các mô hình đi kèm trên máy cần ít nhất 6 GB; backend đã chọn là { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar.cpu = GPU { $name } có { $available } GB; các mô hình đi kèm trên máy cần ít nhất 6 GB; backend đã chọn là { $backend }: { $reason }; mô hình chạy trên GPU; chép lời chạy trên CPU của máy này

journal.cli.install.fit.gpu.vulkan.eligible = đã chọn GPU Vulkan: { $name }; backend đã chọn là { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.eligible.cpu = đã chọn GPU Vulkan: { $name }; backend đã chọn là { $backend }: { $reason }; mô hình chạy trên GPU; chép lời chạy trên CPU của máy này

journal.cli.install.fit.gpu.vulkan.memory.unknown = không đọc được bộ nhớ GPU; backend đã chọn là { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.no.hardware = không chọn được GPU Vulkan phần cứng nào; backend đã chọn là { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.probe.incomplete = lượt kiểm tra thử GPU Vulkan chưa hoàn tất; backend đã chọn là { $backend }: { $reason }

journal.cli.install.fit.header = kiểm tra độ phù hợp { $artifact }: { $overall }

journal.cli.install.fit.platform.embedded.blocked = ứng dụng journal không cung cấp môi trường chạy trên máy này

journal.cli.install.fit.platform.embedded.ok = môi trường chạy trên máy đã đi kèm trong ứng dụng journal

journal.cli.install.fit.platform.llama.blocked = không có tệp được tạo đã ghim của llama-server cho nền tảng { $key }

journal.cli.install.fit.platform.llama.ok = tệp được tạo đã ghim của llama-server có sẵn cho { $key }

journal.cli.install.fit.platform.mlx.blocked = MLX cần macos trên Apple silicon; nhận được { $os }/{ $arch }

journal.cli.install.fit.platform.mlx.ok = môi trường chạy MLX đã đi kèm với ứng dụng journal

journal.cli.install.fit.platform.parakeet.ok = mô hình lời nói parakeet.cpp đã ghim có sẵn cho { $key }

journal.cli.install.fit.platform.rfdetr.blocked = rf-detr.cpp cần darwin/arm64, linux/x86_64 hoặc linux/arm64; nhận được { $os }/{ $arch }

journal.cli.install.fit.platform.rfdetr.ok = tệp được tạo đã ghim của rf-detr.cpp có sẵn cho { $key }

journal.cli.install.fit.platform.rfdetr.windows.ok = dữ liệu gói rf-detr.cpp đã ký được hỗ trợ cho { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.blocked = llama-server cần kiến trúc windows được hỗ trợ; nhận được { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.ok = dữ liệu gói llama-server đã ký được hỗ trợ cho windows/{ $arch }

journal.cli.install.fit.ram.insufficient = không đủ RAM cho { $model } (cần { $required } GB khả dụng, đang có { $available } GB khả dụng)

journal.cli.install.fit.ram.ok = { $available } GB bộ nhớ khả dụng đáp ứng yêu cầu { $required } GB cho { $model }

journal.cli.install.fit.ram.unknown = không xác minh được bộ nhớ khả dụng cho { $model }

journal.cli.install.fit.row = [{ $severity }] { $name }: { $detail }

journal.cli.install.fit.severity.blocked = bị chặn

journal.cli.install.fit.severity.ok = ổn

journal.cli.install.fit.severity.unknown = không rõ

journal.cli.install.fit.severity.warning = cảnh báo

journal.cli.install.hardware.apple.memory = suy nghĩ trên máy cần ít nhất { $minimum } bộ nhớ

journal.cli.install.hardware.memory.minimum = { $available_bytes ->
    *[other] { $vram } riêng của thiết bị dưới mức tối thiểu { $minimum }: { $available_bytes } byte
}

journal.cli.install.hardware.memory.unknown = kiểm tra thử { $vulkan } không báo được bộ nhớ

journal.cli.install.hardware.no.hardware = không tìm thấy GPU { $vulkan } phần cứng

journal.cli.install.hardware.probe.required = cần ghi nhận GPU { $vulkan } trên Windows

journal.cli.install.lease.held = khóa trình cài đặt của { $provider } đang bị giữ

journal.cli.install.lease.regular = khóa trình cài đặt không phải tệp thường

journal.cli.install.member.cuda.arch = không hỗ trợ kiến trúc cuda { $arch }

journal.cli.install.member.cuda.arch.key = không hỗ trợ khóa kiến trúc cuda { $artifact_key }

journal.cli.install.member.cuda.missing = thiếu thành phần cuda bắt buộc: { $name }

journal.cli.install.member.cuda.regular = thành phần cuda bắt buộc không phải tệp thường: { $name }

journal.cli.install.member.link.broken = liên kết bị gãy trong chuỗi cho { $name }

journal.cli.install.member.link.cycle = phát hiện vòng lặp liên kết cho { $name }

journal.cli.install.member.link.missing = thiếu thành phần liên kết bắt buộc: { $name }

journal.cli.install.member.link.read = không đọc được liên kết { $name }: { $error }

journal.cli.install.member.link.regular = liên kết { $name } không phân giải thành tệp thường

journal.cli.install.member.link.target = đích liên kết { $name } không khớp: cần { $target }, tìm thấy { $found }

journal.cli.install.member.link.type = thành phần liên kết bắt buộc không phải liên kết tượng trưng: { $name }

journal.cli.install.member.link.unreadable = không đọc được liên kết trong chuỗi cho { $name }

journal.cli.install.member.regular.missing = thiếu thành phần thường bắt buộc: { $name }

journal.cli.install.member.regular.type = thành phần thường bắt buộc không phải tệp thường: { $name }

journal.cli.install.metal.platform = không hỗ trợ suy luận trên máy bằng { $metal } trên { $key }

journal.cli.install.mlx.digest.read = { $function } không chạy được cho { $file }: { $error }

journal.cli.install.mlx.directory.explicit = thư mục mô hình { $mlx } chỉ định không tồn tại: { $path }

journal.cli.install.mlx.directory.invalid = thư mục mô hình không phải thư mục: { $path }

journal.cli.install.mlx.directory.override = { $env } không tồn tại: { $path }

journal.cli.install.mlx.directory.read = không đọc được thư mục mô hình: { $error }

journal.cli.install.mlx.directory.unset = { $env } chưa đặt hoặc không phải thư mục

journal.cli.install.mlx.entry.read = không đọc được mục: { $error }

journal.cli.install.mlx.file.digest = sha256 không khớp cho { $file }: cần { $expected }, nhận được { $actual }

journal.cli.install.mlx.file.missing = thiếu tệp bắt buộc: { $file }

journal.cli.install.mlx.file.regular = không phải tệp thường: { $file }

journal.cli.install.mlx.file.size = kích thước không khớp cho { $file }: cần { $expected }, nhận được { $actual }

journal.cli.install.mlx.helper.explicit = trình trợ giúp { $mlx } chỉ định không hợp lệ hoặc thiếu { $library }: { $path }

journal.cli.install.mlx.helper.invalid = tệp nhị phân trình trợ giúp không hợp lệ: { $path }

journal.cli.install.mlx.helper.missing = không tìm thấy tệp chạy { $helper } kèm gói tài nguyên { $library }

journal.cli.install.mlx.helper.override = { $env } không hợp lệ hoặc thiếu { $library }: { $path }

journal.cli.install.mlx.input.extra = dư đầu vào mô hình chưa xác minh: { $file }

journal.cli.install.mlx.metadata.read = không đọc được siêu dữ liệu cho { $file }: { $error }

journal.cli.install.mlx.override.failed = không xác minh được ghi đè { $mlx }

journal.cli.install.mlx.pins.empty = danh sách ghim rỗng

journal.cli.install.mlx.pins.missing = chưa cung cấp ghim nào

journal.cli.install.mlx.platform = { $mlx } cần { $os }

journal.cli.install.mlx.type.read = không đọc được loại tệp: { $error }

journal.cli.install.pdfium.windows.executable.location = tệp chạy journal đang chạy không nằm trong thư mục bin của gói: { $path }

journal.cli.install.pdfium.windows.executable.parent = tệp chạy journal đang chạy không có thư mục chứa: { $path }

journal.cli.install.pdfium.windows.executable.read = không xác định được tệp chạy journal đang chạy: { $error }

journal.cli.install.pdfium.windows.package.root = thư mục bin của gói không có thư mục gốc gói: { $path }

journal.cli.install.pdfium.windows.payload.refuses = dữ liệu ứng dụng PDF đã ký từ chối { $member }: { $error }

journal.cli.install.pdfium.windows.payload.verify = không xác minh được dữ liệu ứng dụng PDF đã ký: { $error }

journal.cli.install.pdfium.windows.runtime = xác minh gói PDF trên Windows cần môi trường chạy Windows

journal.cli.install.pin.missing = không có ghim cho { $key }

journal.cli.install.registry.artifact.ambiguous = danh mục có nhiều tệp được tạo { $unit } cùng khớp

journal.cli.install.registry.artifact.missing = danh mục không có tệp được tạo { $unit } nào khớp

journal.cli.install.registry.platform = không có ánh xạ nền tảng trong danh mục cho { $key }

journal.cli.install.rfdetr.asset.missing = thiếu tài nguyên rf-detr: { $label }

journal.cli.install.rfdetr.binary.missing = tệp nén đã giải nén không có { $binary }

journal.cli.install.rfdetr.bundled.missing = thiếu tài nguyên rf-detr đi kèm: { $filename }; hãy cài lại gói journal

journal.cli.install.rfdetr.contract.missing = thiếu quy ước giao tiếp phân phối rf-detr biên dịch sẵn

journal.cli.install.rfdetr.contract.slot = chỗ { $actual } trong quy ước giao tiếp phân phối rf-detr biên dịch sẵn không khớp { $expected }

journal.cli.install.rfdetr.member.mismatch = thành phần rf-detr { $actual } không khớp { $expected }

journal.cli.install.rfdetr.member.outside = đường dẫn thành phần rf-detr nằm ngoài thư mục gốc giải nén: { $error }

journal.cli.install.rfdetr.probe.failed = không kiểm tra thử được bộ máy xử lý rf-detr: { $result }

journal.cli.install.rfdetr.sha256.mismatch = sha256 không khớp cho { $label }

journal.cli.install.rfdetr.sidecar.invalid = tệp đi kèm rf-detr không hợp lệ: { $path }: { $error }

journal.cli.install.rfdetr.sidecar.mismatch = tệp đi kèm rf-detr không khớp tệp được tạo đã ghim

journal.cli.install.rfdetr.sidecar.missing = thiếu tệp đi kèm rf-detr: { $path }

journal.cli.install.rfdetr.size.mismatch = kích thước không khớp cho { $label }: cần { $expected }, nhận được { $actual }

journal.cli.install.rfdetr.windows.detect.failed = rfdetr-cli detect không chạy được

journal.cli.install.rfdetr.windows.executable.location = tệp chạy journal đang chạy không nằm trong thư mục bin của gói: { $path }

journal.cli.install.rfdetr.windows.executable.parent = tệp chạy journal đang chạy không có thư mục chứa

journal.cli.install.rfdetr.windows.executable.read = không xác định được tệp chạy journal đang chạy: { $error }

journal.cli.install.rfdetr.windows.package.root = thư mục bin của gói không có thư mục gốc gói

journal.cli.install.rfdetr.windows.result.limit = kết quả RF-DETR vượt quá giới hạn byte

journal.cli.install.rfdetr.windows.runtime = xác minh gói RF-DETR trên Windows cần môi trường chạy Windows

journal.cli.install.rfdetr.windows.verify.failed = không xác minh được gói RF-DETR trên Windows: { $error }

journal.cli.install.runtime.unavailable = ứng dụng journal không cung cấp môi trường chạy trên máy này

journal.cli.install.speech.platform = { $program } không được hỗ trợ trên { $os_name }/{ $arch }

journal.cli.install.staging.binary.parent = tệp nhị phân không có thư mục cha

journal.cli.install.staging.bundle.occupied = đích gói đã tồn tại: { $path }

journal.cli.install.staging.target.name = đích không có tên tệp

journal.cli.install.staging.target.parent = đích không có thư mục cha

journal.cli.install.status.conflict.different.attempt.while.install.in.flight = xung đột trạng thái cài: có lần thử khác trong khi đang cài

journal.cli.install.status.conflict.illegal.install.status.transition = xung đột trạng thái cài: chuyển trạng thái cài không hợp lệ

journal.cli.install.status.conflict.install.attempt.id.changed = xung đột trạng thái cài: mã định danh lần thử cài đã thay đổi

journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight = xung đột trạng thái cài: lần thử cài không còn đang chạy

journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for = xung đột trạng thái cài: chỉ tăng được tiến độ cài khi đang chạy

journal.cli.install.status.conflict.install.target.fingerprint.changed = xung đột trạng thái cài: mã nhận diện đích cài đã thay đổi

journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match = xung đột trạng thái cài: mã định danh lần thử bị gián đoạn không khớp

journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match = xung đột trạng thái cài: mã nhận diện đích bị gián đoạn không khớp

journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id = xung đột trạng thái cài: lần thử mới đang chạy dùng lại mã định danh của lần thử cũ

journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id = xung đột trạng thái cài: trạng thái cài chưa rảnh cần có mã định danh lần thử

journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted = xung đột trạng thái cài: chỉ làm gián đoạn được lần cài đang chạy

journal.cli.install.status.conflict.stale.install.status.revision = xung đột trạng thái cài: phiên bản trạng thái cài đã cũ

journal.cli.install.status.interrupted = lượt tải xuống đã bị gián đoạn

journal.cli.install.status.lock = lỗi khóa trạng thái: { $error }

journal.cli.install.status.malformed.file = trạng thái cài sai định dạng: { $path }

journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in = trạng thái cài sai định dạng: trạng thái ban đầu của lần thử cài phải là đang chạy

journal.cli.install.status.malformed.invalid.provider = trạng thái cài sai định dạng: trạng thái không hợp lệ cho { $provider }

journal.cli.install.status.malformed.owner.must.be.an.object.or.null = trạng thái cài sai định dạng: owner phải là đối tượng hoặc null

journal.cli.install.status.malformed.providers = trạng thái cài sai định dạng: trạng thái cài nhà cung cấp phải là một trong: [{ $listed }]

journal.cli.install.status.malformed.state = trạng thái cài sai định dạng: trạng thái cài không rõ: { $state }

journal.cli.install.terminal.write = không hoàn tất được lần cài gốc và không ghi được trạng thái

journal.cli.install.windows.digest.absent = tệp kê khai dữ liệu gửi kèm đã ký không khai báo mã băm cho { $path }

journal.cli.install.windows.executable.location = tệp chạy journal đang chạy không nằm trong thư mục bin của gói: { $path }

journal.cli.install.windows.executable.parent = tệp chạy journal đang chạy không có thư mục chứa

journal.cli.install.windows.executable.read = không xác định được tệp chạy journal đang chạy: { $error }

journal.cli.install.windows.package.root = thư mục bin của gói không có thư mục gốc gói

journal.cli.install.windows.package.runtime = xác minh gói suy nghĩ trên máy của Windows cần môi trường chạy Windows

journal.cli.install.windows.payload.bytes = bytes{ $line_break }  { $detail }

journal.cli.install.windows.payload.case.collision = case-collision{ $line_break }  { $detail }

journal.cli.install.windows.payload.digest = digest{ $line_break }  { $detail }

journal.cli.install.windows.payload.empty = empty{ $line_break }  { $detail }

journal.cli.install.windows.payload.lock.digest = cargo-lock-sha256{ $line_break }  { $detail }

journal.cli.install.windows.payload.manifest = manifest{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing = missing{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing.member = missing-member{ $line_break }  { $detail }

journal.cli.install.windows.payload.not.regular = not-regular{ $line_break }  { $detail }

journal.cli.install.windows.payload.reparse.or.symlink = reparse-or-symlink{ $line_break }  { $detail }

journal.cli.install.windows.payload.schema = schema{ $line_break }  { $detail }

journal.cli.install.windows.payload.signature = signature{ $line_break }  { $detail }

journal.cli.install.windows.payload.source.commit = source-commit{ $line_break }  { $detail }

journal.cli.install.windows.payload.target = target{ $line_break }  { $detail }

journal.cli.install.windows.payload.unexpected.member = unexpected-member{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsafe.path = unsafe-path{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsorted.or.duplicate = unsorted-or-duplicate{ $line_break }  { $detail }

journal.cli.install.windows.platform = nền tảng Windows không được hỗ trợ: { $key }

journal.cli.install.windows.target.different = đích dữ liệu gửi kèm đã ký khác với { $key }

journal.cli.install.windows.target.unsupported = đích dữ liệu gửi kèm đã ký không được hỗ trợ

journal.cli.journal.archive.argument = đối số ngoài dự kiến

journal.cli.journal.archive.day.exclusive = không thể kết hợp { $day_flag } với { $from_flag } hoặc { $to_flag }

journal.cli.journal.archive.day.invalid = { $token_day } phải là ngày { $token_yyyymmdd } có thật

journal.cli.journal.archive.day.required = { $day_flag } cần { $token_yyyymmdd }

journal.cli.journal.archive.encode.finish.body = hoàn tất phần nội dung tệp nén: { $detail }

journal.cli.journal.archive.encode.finish.finalize = hoàn tất tệp nén: { $detail }

journal.cli.journal.archive.encode.member = ghi { $member } vào tệp nén: { $detail }

journal.cli.journal.archive.encode.metadata = siêu dữ liệu tệp nén không hợp lệ { $field } { $value }: { $reason }

journal.cli.journal.archive.encode.source = nguồn tệp nén: { $detail }

journal.cli.journal.archive.encode.write = ghi tệp nén: { $detail }

journal.cli.journal.archive.encode.writer = trình ghi tệp nén không hợp lệ: { $reason }

journal.cli.journal.archive.export.help = Cách dùng: { $syntax }{ $line_break }{ $line_break }tạo tệp { $token_zip } của nhật ký, gồm cả cài đặt và thông tin xác thực.{ $line_break }log xử lý, chỉ mục và bộ nhớ đệm dựng lại được, khóa và tệp tạm không đưa vào.{ $line_break }khi có bộ lọc ngày, chỉ đưa vào những ngày đã chọn.

journal.cli.journal.archive.export.help.v2 = Cách dùng: { $syntax }{ $line_break }{ $line_break }tạo tệp { $token_zip } mang theo được của nhật ký, gồm cả cài đặt và thông tin xác thực.{ $line_break }log xử lý, chỉ mục tìm kiếm dựng lại được, bộ nhớ đệm, tệp khóa và tệp tạm không đưa vào.{ $line_break }với { $flag_without_processed_media }, âm thanh và video đã xử lý (gồm âm thanh đã nhập) không đưa vào, còn bản chép lời, bản tóm tắt, ảnh, bản nhập không phải tệp phương tiện, bản gốc đã nhập được giữ lại và tệp phương tiện chưa xử lý hoặc lỗi thì vẫn đưa vào.{ $line_break }khi có bộ lọc ngày, chỉ đưa vào những ngày đã chọn (không gồm cài đặt, thông tin xác thực, thực thể, khía cạnh hay bản nhập).

journal.cli.journal.archive.exports.unsafe = thư mục xuất không an toàn: { $path }

journal.cli.journal.archive.fact.archive.output.contains.a.null.byte = đầu ra tệp nén chứa byte null

journal.cli.journal.archive.fact.archive.output.ends.with.a.separator = đầu ra tệp nén kết thúc bằng dấu phân cách

journal.cli.journal.archive.fact.archive.output.has.no.file.name = đầu ra tệp nén không có tên tệp

journal.cli.journal.archive.fact.archive.output.has.no.parent = đầu ra tệp nén không có thư mục cha

journal.cli.journal.archive.fact.archive.output.must.be.one.file.name = đầu ra tệp nén phải là một tên tệp

journal.cli.journal.archive.fact.archive.output.parent.is.missing.or.unsafe = thư mục cha của đầu ra tệp nén thiếu hoặc không an toàn

journal.cli.journal.archive.fact.archive.output.path.is.not.valid.utf8 = đường dẫn đầu ra tệp nén không phải { $token_utf_8 } hợp lệ

journal.cli.journal.archive.fact.archive.output.uses.an.unsupported.prefix = đầu ra tệp nén dùng tiền tố không được hỗ trợ

journal.cli.journal.archive.fact.archive.parent.component.is.invalid = thành phần cha của tệp nén không hợp lệ

journal.cli.journal.archive.fact.block.device = thiết bị khối

journal.cli.journal.archive.fact.character.device = thiết bị ký tự

journal.cli.journal.archive.fact.could.not.determine.writer.position = không xác định được vị trí trình ghi

journal.cli.journal.archive.fact.could.not.read.writer.flags = không đọc được cờ của trình ghi

journal.cli.journal.archive.fact.could.not.stat.writer = không đọc được thông tin trình ghi

journal.cli.journal.archive.fact.directory = thư mục

journal.cli.journal.archive.fact.fifo = fifo

journal.cli.journal.archive.fact.filesystem.root.is.not.a.directory = thư mục gốc hệ thống tệp không phải thư mục

journal.cli.journal.archive.fact.has.no.parent.directory = không có thư mục cha

journal.cli.journal.archive.fact.must.be.a.regular.file = phải là tệp thường

journal.cli.journal.archive.fact.must.be.empty = phải rỗng

journal.cli.journal.archive.fact.must.be.opened.for.writing = phải mở để ghi

journal.cli.journal.archive.fact.must.be.positioned.at.the.start = phải đặt ở vị trí bắt đầu

journal.cli.journal.archive.fact.must.be.valid.utf8 = phải là { $token_utf_8 } hợp lệ

journal.cli.journal.archive.fact.must.name.one.normal.file.leaf = phải nêu tên một tệp thường duy nhất

journal.cli.journal.archive.fact.must.not.be.opened.in.append.mode = không được mở ở chế độ ghi nối thêm

journal.cli.journal.archive.fact.must.resolve.to.an.absolute.path = phải phân giải thành đường dẫn tuyệt đối

journal.cli.journal.archive.fact.other = khác

journal.cli.journal.archive.fact.regular.file = tệp thường

journal.cli.journal.archive.fact.relative.archive.output.requires.an.absolute.cwd = đầu ra tệp nén tương đối cần thư mục làm việc hiện tại tuyệt đối

journal.cli.journal.archive.fact.socket = socket

journal.cli.journal.archive.fact.symlink = liên kết tượng trưng

journal.cli.journal.archive.fact.utf8.member.path.exceeds.zip.u16.byte.limit = đường dẫn thành phần { $token_utf_8 } vượt quá giới hạn byte { $token_zip } { $token_u16 }

journal.cli.journal.archive.from.invalid = { $token_from } phải là ngày { $token_yyyymmdd } có thật

journal.cli.journal.archive.from.required = { $from_flag } cần { $token_yyyymmdd }

journal.cli.journal.archive.import.ambiguities = không đúng loại tại { $token_entities_ambiguities_jsonl }

journal.cli.journal.archive.import.appeared = { $relative } xuất hiện khi đang nhập

journal.cli.journal.archive.import.busy = khóa gộp tệp nén đang bận tại { $path }: { $detail }

journal.cli.journal.archive.import.cleanup = không dọn dẹp được khu vực giải nén { $path }: { $detail }

journal.cli.journal.archive.import.compressed = { $count ->
    *[other] tệp nén { $path } có kích thước { $bytes } byte; tối đa là { $maximum }
}

journal.cli.journal.archive.import.coordinate = tọa độ đoạn đã lập không hợp lệ

journal.cli.journal.archive.import.directory.remains = còn thư mục

journal.cli.journal.archive.import.encrypted.extraction = mục được mã hóa trong tệp nén khi đang giải nén: { $entry }

journal.cli.journal.archive.import.encrypted.validation = mục được mã hóa trong tệp nén khi đang kiểm tra hợp lệ: { $entry }

journal.cli.journal.archive.import.entity = không gộp được thực thể { $entity_id }: { $detail }

journal.cli.journal.archive.import.expanded = { $count ->
    *[other] tệp nén giải nén ra { $bytes } byte; tối đa là { $maximum }
}

journal.cli.journal.archive.import.extract = không giải nén được { $archive } vào { $dir }: { $detail }

journal.cli.journal.archive.import.facet = không gộp được khía cạnh { $facet }: { $detail }

journal.cli.journal.archive.import.handling = khi xử lý { $path }: { $detail }

journal.cli.journal.archive.import.hidden.archive = không đọc được những ngày dữ liệu cơ thể đã ẩn trong tệp nén nên không nhập được tệp nén này

journal.cli.journal.archive.import.hidden.details = { $detail }; { $warning }

journal.cli.journal.archive.import.hidden.target = nhật ký này không đọc được những ngày dữ liệu cơ thể bạn đã ẩn nên không nhập được tệp nén này

journal.cli.journal.archive.import.hidden.warning = { $days ->
    *[other] { $days } ngày dữ liệu cơ thể đã ẩn trong tệp nén nên cũng ẩn trong nhật ký này; bạn có thể hiện lại trên trang cơ thể.
}

journal.cli.journal.archive.import.invalid = tệp nén không hợp lệ { $path }: { $detail }

journal.cli.journal.archive.import.kind = không đúng loại tại { $relative }

journal.cli.journal.archive.import.legacy = không hỗ trợ tệp nén { $token_tgz } hoặc { $token_tar_gz }. nếu là tệp nén chuyển dữ liệu cũ, hãy xuất lại ngày đó dưới dạng { $token_zip } từ nhật ký nguồn rồi gộp bản đó, hoặc gộp tệp này vào nhật ký trống mới trên bản phát hành { $token_2_x } cũ hơn, xuất nhật ký đó thành { $token_zip }, rồi gộp { $token_zip } đó vào nhật ký của bạn

journal.cli.journal.archive.import.lock = không khóa được khi gộp tệp nén tại { $path }: { $detail }

journal.cli.journal.archive.import.log = không ghi được log quyết định tại { $path }: { $detail }

journal.cli.journal.archive.import.magic = chữ ký tệp nén không nhận diện được

journal.cli.journal.archive.import.marker = nội dung tệp nén đã vào nhật ký, nhưng sau đó không cập nhật được bản ghi của nhật ký: { $detail }

journal.cli.journal.archive.import.marker.day = { $day }: { $detail }

journal.cli.journal.archive.import.merge = không gộp được bản nhập tại { $path }: { $detail }

journal.cli.journal.archive.import.missing = không tìm thấy tệp nén: { $path }

journal.cli.journal.archive.import.name = tên đường dẫn không phải { $token_utf_8 } hoặc bị thiếu

journal.cli.journal.archive.import.owner = chờ bên giữ khóa, hoặc kiểm tra siêu dữ liệu của bên giữ khóa tại { $path } và chỉ gỡ khi đã xác minh là đã cũ

journal.cli.journal.archive.import.path.encoding = { $path } không phải { $token_utf_8 }

journal.cli.journal.archive.import.path.outside = { $path } nằm ngoài nhật ký

journal.cli.journal.archive.import.publish = không hoàn tất được lượt gộp tệp nén: { $detail }

journal.cli.journal.archive.import.redirect.entity = nhật ký này đã gộp '{ $source_id }' vào '{ $survivor }' và không thể hoàn tác việc gộp, nên không nhập được tệp nén này

journal.cli.journal.archive.import.redirect.facet = nhật ký này từng có khía cạnh tên '{ $facet }' đã được gộp hoặc đổi tên sang khía cạnh khác, và tên đó nay dẫn tới khía cạnh kia, nên không nhập được tệp nén này

journal.cli.journal.archive.import.segment = không gộp được đoạn tại { $path }: { $detail }

journal.cli.journal.archive.import.segment.appeared = một đoạn xuất hiện trong nhật ký khi đang nhập

journal.cli.journal.archive.import.segment.changed = một đoạn thay đổi khi đang nhập

journal.cli.journal.archive.import.segment.symlink = có liên kết tượng trưng trong đoạn

journal.cli.journal.archive.import.space = không đủ dung lượng trống tại { $path }: còn { $available }, cần { $required }

journal.cli.journal.archive.import.stage = không ghi được vào khu vực chuẩn bị tại { $path }: { $detail }

journal.cli.journal.archive.import.stage.changed = thư mục cha của khu vực chuẩn bị tệp nén đã thay đổi

journal.cli.journal.archive.import.stopped = đã dừng nhập

journal.cli.journal.archive.import.symlink = liên kết tượng trưng

journal.cli.journal.archive.import.traversal = đường dẫn tuyệt đối hoặc đi ngược thư mục

journal.cli.journal.archive.import.unambiguous = tệp nén không có thư mục gốc nhật ký rõ ràng

journal.cli.journal.archive.import.undo = { $detail }; hoàn tác chưa xong: { $failures }

journal.cli.journal.archive.import.undo.coordinate = tọa độ { $relative }: { $detail }

journal.cli.journal.archive.import.undo.restore = khôi phục { $relative }: { $detail }

journal.cli.journal.archive.import.undo.rewrite = viết lại bản đồ định danh: { $detail }

journal.cli.journal.archive.import.undo.unlink = bỏ liên kết { $relative }: { $detail }

journal.cli.journal.archive.import.unimplemented = import-sources: chưa được hỗ trợ: { $module }

journal.cli.journal.archive.import.unsafe.extraction = mục không an toàn trong tệp nén khi giải nén: { $entry }: { $detail }

journal.cli.journal.archive.import.unsafe.validation = mục không an toàn trong tệp nén khi kiểm tra hợp lệ: { $entry }: { $detail }

journal.cli.journal.archive.incomplete = { $committed } đã ghi xong, { $skipped } đã bỏ qua, { $failed } thất bại

journal.cli.journal.archive.ios = không có trên { $token_ios }

journal.cli.journal.archive.merge.help = Cách dùng: { $syntax }

journal.cli.journal.archive.metadata.reason.invalid.calendar.date.or.time = ngày hoặc giờ theo lịch không hợp lệ

journal.cli.journal.archive.metadata.reason.invalid.day = ngày không hợp lệ

journal.cli.journal.archive.metadata.reason.invalid.hour = giờ không hợp lệ

journal.cli.journal.archive.metadata.reason.invalid.minute = phút không hợp lệ

journal.cli.journal.archive.metadata.reason.invalid.month = tháng không hợp lệ

journal.cli.journal.archive.metadata.reason.invalid.second = giây không hợp lệ

journal.cli.journal.archive.metadata.reason.must.contain.digits.in.numeric.positions = phải chứa chữ số ở các vị trí số

journal.cli.journal.archive.metadata.reason.must.not.be.empty = không được để trống

journal.cli.journal.archive.metadata.reason.must.not.contain.ascii.control.characters = không được chứa ký tự điều khiển ASCII

journal.cli.journal.archive.metadata.reason.must.use.yyyy.mm.ddthh.mm.ssz = phải dùng dạng YYYY-MM-DDTHH:MM:SSZ

journal.cli.journal.archive.metadata.reason.second.must.be.in.seconds = giây phải trong khoảng 0..=59

journal.cli.journal.archive.metadata.reason.year.must.be.in.years = năm phải trong khoảng 1980..=2107

journal.cli.journal.archive.negative.identity = mã định danh nguồn bị âm

journal.cli.journal.archive.negative.size = kích thước tệp thường bị âm

journal.cli.journal.archive.offload.degraded = cảnh báo: không đọc được đầy đủ bản ghi về những tệp phương tiện đã được chuyển sang bản sao lưu. một số bản ghi âm và ghi màn hình cũ hơn có thể chỉ nằm trong bản sao lưu mà không có trong tệp { $token_zip } này. hãy giữ bản sao lưu và tìm trợ giúp trước khi ngừng dùng nhật ký này.

journal.cli.journal.archive.offload.note =
    { $days ->
        *[other] lưu ý: { $days } ngày ({ $size }) bản ghi âm và ghi màn hình cũ hơn đã được chuyển sang bản sao lưu nên không có trong tệp { $token_zip } này. mở sao lưu trong nhật ký để kiểm tra hoặc khôi phục.
    }

journal.cli.journal.archive.omitted.media =
    { $files ->
        *[other] đã bỏ qua { $size } âm thanh và video đã xử lý ({ $files } tệp)
    }

journal.cli.journal.archive.out.required = { $out_flag } cần { $token_path }

journal.cli.journal.archive.output.parent = đầu ra tệp nén không có thư mục cha

journal.cli.journal.archive.output.tree = đầu ra nằm trong cây { $family } đã xuất

journal.cli.journal.archive.preview = gộp tệp nén (ngày: { $days }): 0 đã ghi xong, { $skipped } đã bỏ qua, 0 thất bại.

journal.cli.journal.archive.publish.cleanup = dọn tệp tạm của tệp nén: { $detail }

journal.cli.journal.archive.publish.createtemp = tạo tệp tạm của tệp nén: { $detail }

journal.cli.journal.archive.publish.publish = lưu tệp nén tại nơi đã chọn: { $detail }

journal.cli.journal.archive.publish.syncdirectory = đồng bộ thư mục tệp nén: { $detail }

journal.cli.journal.archive.publish.synctemp = đồng bộ tệp tạm của tệp nén: { $detail }

journal.cli.journal.archive.range = { $from_flag } không được sau { $to_flag }

journal.cli.journal.archive.root.name = thư mục gốc của nhật ký không có tên tệp

journal.cli.journal.archive.root.parent = thư mục gốc của nhật ký không có thư mục cha

journal.cli.journal.archive.scratch.name = không tạo được tên tệp nháp độc quyền cho tệp nén

journal.cli.journal.archive.skipped = { $token_solstone_journal_archive_export }: đã bỏ qua các mục cấp cao nhất: { $skipped }

journal.cli.journal.archive.skipped.symlinks =
    { $count ->
        *[other] lưu ý: đã bỏ qua { $count } liên kết tượng trưng ({ $paths }); lượt xuất không đi theo liên kết tượng trưng.
    }

journal.cli.journal.archive.skipped.symlinks.more =
    { $more ->
        *[other] lưu ý: đã bỏ qua { $count } liên kết tượng trưng ({ $paths }, và còn { $more } liên kết nữa); lượt xuất không đi theo liên kết tượng trưng.
    }

journal.cli.journal.archive.source.budget = thư mục gốc của nhật ký không được hỗ trợ { $path }: nguồn tệp nén vượt quá hạn mức kiểm kê

journal.cli.journal.archive.source.changed = nguồn nhật ký đã thay đổi tại { $member }

journal.cli.journal.archive.source.io.list.journal.directory = liệt kê thư mục nhật ký: { $detail }

journal.cli.journal.archive.source.io.list.journal.directory.member = liệt kê thư mục nhật ký { $member }: { $detail }

journal.cli.journal.archive.source.io.member = { $operation } { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing = mở thư mục nhật ký để liệt kê: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing.member = mở thư mục nhật ký để liệt kê { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.member = mở thư mục nhật ký { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.file = mở tệp trong nhật ký: { $detail }

journal.cli.journal.archive.source.io.open.journal.file.member = mở tệp trong nhật ký { $member }: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root = mở thư mục gốc nhật ký đang giữ: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root.member = mở thư mục gốc nhật ký đang giữ { $member }: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file = đọc tệp đã kiểm kê: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file.member = đọc tệp đã kiểm kê { $member }: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size = đọc kích thước tệp thường: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size.member = đọc kích thước tệp thường { $member }: { $detail }

journal.cli.journal.archive.source.io.read.source.file.identity.member = đọc mã định danh tệp nguồn { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory = đọc thông tin thư mục đã kiểm kê: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory.member = đọc thông tin thư mục đã kiểm kê { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file = đọc thông tin tệp đã kiểm kê: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file.member = đọc thông tin tệp đã kiểm kê { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry = đọc thông tin mục nhật ký: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry.member = đọc thông tin mục nhật ký { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory = đọc thông tin thư mục đã kiểm kê vừa mở: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory.member = đọc thông tin thư mục đã kiểm kê vừa mở { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file = đọc thông tin tệp đã kiểm kê vừa mở: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file.member = đọc thông tin tệp đã kiểm kê vừa mở { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory = đọc thông tin thư mục nhật ký vừa mở: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory.member = đọc thông tin thư mục nhật ký vừa mở { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file = đọc thông tin tệp trong nhật ký vừa mở: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file.member = đọc thông tin tệp trong nhật ký vừa mở { $member }: { $detail }

journal.cli.journal.archive.source.missing = không tìm thấy { $token_source }: { $path }

journal.cli.journal.archive.source.regular = { $token_source } phải là tệp thường

journal.cli.journal.archive.source.required = cần { $token_source }

journal.cli.journal.archive.source.unsafe = mục nhật ký không an toàn { $member }: { $kind }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness = bật nhân chứng không gian tên đệ quy: { $detail }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness.member = bật nhân chứng không gian tên đệ quy { $member }: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root = mượn thư mục gốc nhật ký đã chấp nhận: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.member = mượn thư mục gốc nhật ký đã chấp nhận { $member }: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch = mượn trình canh không gian tên của thư mục gốc nhật ký đã chấp nhận: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch.member = mượn trình canh không gian tên của thư mục gốc nhật ký đã chấp nhận { $member }: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness = hủy nhân chứng không gian tên đệ quy: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness.member = hủy nhân chứng không gian tên đệ quy { $member }: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness = kiểm tra nhân chứng không gian tên đệ quy: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness.member = kiểm tra nhân chứng không gian tên đệ quy { $member }: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event = tạo sự kiện nhân chứng không gian tên đệ quy: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event.member = tạo sự kiện nhân chứng không gian tên đệ quy { $member }: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness = xả hết nhân chứng không gian tên đệ quy: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness.member = xả hết nhân chứng không gian tên đệ quy { $member }: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory = liệt kê thư mục đang giữ: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory.member = liệt kê thư mục đang giữ { $member }: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry = mở mục tương đối đang giữ: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry.member = mở mục tương đối đang giữ { $member }: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing = phân tích cú pháp danh sách thư mục đang giữ: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing.member = phân tích cú pháp danh sách thư mục đang giữ { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes = truy vấn thuộc tính mục đang giữ: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes.member = truy vấn thuộc tính mục đang giữ { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity = truy vấn mã định danh mục đang giữ: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity.member = truy vấn mã định danh mục đang giữ { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata = truy vấn siêu dữ liệu mục đang giữ: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata.member = truy vấn siêu dữ liệu mục đang giữ { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type = truy vấn loại mục đang giữ: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type.member = truy vấn loại mục đang giữ { $member }: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file = đọc tệp đã ghi nhận: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file.member = đọc tệp đã ghi nhận { $member }: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity = xác minh lại mã định danh thư mục tương đối đang giữ: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity.member = xác minh lại mã định danh thư mục tương đối đang giữ { $member }: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer = định cỡ bộ đệm đọc có kiểm tra: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer.member = định cỡ bộ đệm đọc có kiểm tra { $member }: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open = theo dấu bước mở danh sách thư mục tương đối đang giữ: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open.member = theo dấu bước mở danh sách thư mục tương đối đang giữ { $member }: { $detail }

journal.cli.journal.archive.source.windows.unsupported.arm.recursive.namespace.witness = thư mục gốc nhật ký không được hỗ trợ { $path }: bật nhân chứng không gian tên đệ quy

journal.cli.journal.archive.source.windows.unsupported.cancel.recursive.namespace.witness = thư mục gốc nhật ký không được hỗ trợ { $path }: hủy nhân chứng không gian tên đệ quy

journal.cli.journal.archive.source.windows.unsupported.check.recursive.namespace.witness = thư mục gốc nhật ký không được hỗ trợ { $path }: kiểm tra nhân chứng không gian tên đệ quy

journal.cli.journal.archive.source.windows.unsupported.drain.recursive.namespace.witness = thư mục gốc nhật ký không được hỗ trợ { $path }: xả hết nhân chứng không gian tên đệ quy

journal.cli.journal.archive.source.windows.unsupported.wait.for.recursive.namespace.witness = thư mục gốc nhật ký không được hỗ trợ { $path }: chờ nhân chứng không gian tên đệ quy

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness = chờ nhân chứng không gian tên đệ quy: { $detail }

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness.member = chờ nhân chứng không gian tên đệ quy { $member }: { $detail }

journal.cli.journal.archive.space.overflow = tràn số dung lượng ổ đĩa trống

journal.cli.journal.archive.space.platform = không hỗ trợ kiểm tra dung lượng ổ đĩa trên nền tảng này

journal.cli.journal.archive.stopped.try.again = thử lại, và nếu vẫn dừng thì hãy tìm trợ giúp.

journal.cli.journal.archive.summary = gộp tệp nén: { $committed } đã ghi xong, { $skipped } đã bỏ qua, { $failed } thất bại.

journal.cli.journal.archive.target.changed = tuyến đầu ra tệp nén đã thay đổi khi đang xuất: { $path }

journal.cli.journal.archive.target.collision = đầu ra tệp nén đã tồn tại: { $path }

journal.cli.journal.archive.target.invalid = đầu ra tệp nén không hợp lệ { $path }: { $reason }

journal.cli.journal.archive.target.io = không thực hiện được { $operation } cho { $path }: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.filesystem.root = không mở được gốc hệ thống tệp của đầu ra tệp nén cho { $path }: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.parent = không mở được thư mục cha của đầu ra tệp nén cho { $path }: { $detail }

journal.cli.journal.archive.target.io.retain.admitted.archive.output.parent = không giữ được thư mục cha đầu ra tệp nén đã chấp nhận cho { $path }: { $detail }

journal.cli.journal.archive.target.io.revalidate.admitted.archive.output.parent = không xác minh lại được thư mục cha đầu ra tệp nén đã chấp nhận cho { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.admitted.archive.output.parent = không đọc được thông tin thư mục cha đầu ra tệp nén đã chấp nhận cho { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.filesystem.root = không đọc được thông tin gốc hệ thống tệp của đầu ra tệp nén cho { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.final.name = không đọc được thông tin tên cuối của đầu ra tệp nén cho { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.parent = không đọc được thông tin thư mục cha của đầu ra tệp nén cho { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.opened.archive.output.parent = không đọc được thông tin thư mục cha vừa mở của đầu ra tệp nén cho { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.retained.archive.output.parent = không đọc được thông tin thư mục cha đang giữ của đầu ra tệp nén cho { $path }: { $detail }

journal.cli.journal.archive.target.unsafe = đầu ra tệp nén là { $kind } không an toàn: { $path }

journal.cli.journal.archive.target.windows.changed = đầu ra tệp nén đã thay đổi: { $path }

journal.cli.journal.archive.target.windows.io = đầu ra tệp nén { $path }: { $detail }

journal.cli.journal.archive.target.windows.unsafe = đầu ra tệp nén không an toàn { $path }: { $reason }

journal.cli.journal.archive.temp.name = không tạo được tên tạm duy nhất cho tệp nén

journal.cli.journal.archive.to.invalid = { $token_to } phải là ngày { $token_yyyymmdd } có thật

journal.cli.journal.archive.to.required = { $to_flag } cần { $token_yyyymmdd }

journal.cli.journal.archive.zero.write = trình ghi tệp nén trả về 0 byte khi ghi dữ liệu khác rỗng

journal.cli.journal.facet.argument.ios = không có trên { $platform }

journal.cli.journal.facet.argument.unexpected = đối số ngoài dự kiến

journal.cli.journal.facet.content.unsafe = nội dung khía cạnh không an toàn: { $path }

journal.cli.journal.facet.doctor.adopted.heading = khía cạnh chưa khai báo đã đăng ký

journal.cli.journal.facet.doctor.adoption.failed = { $destination } (không đăng ký được: { $error })

journal.cli.journal.facet.doctor.adoption.unmerged = { $folders_remaining ->
    *[other] { $destination } (không đăng ký được: { $error }; chưa gộp { $unmerged })
}

journal.cli.journal.facet.doctor.argument.merge = { $merge_flag } cần { $adopt_flag }

journal.cli.journal.facet.doctor.collision.heading = trùng tên tệp thường

journal.cli.journal.facet.doctor.empty = chưa có gì để báo cáo.

journal.cli.journal.facet.doctor.failed.heading = khía cạnh chưa khai báo bị lỗi

journal.cli.journal.facet.doctor.fix.ios = { $fix_flag } không có trên { $platform }

journal.cli.journal.facet.doctor.folders.hidden = thư mục có tên bắt đầu bằng dấu chấm không bao giờ là khía cạnh, nên các khai báo khía cạnh này bị bỏ qua: { $folders }

journal.cli.journal.facet.doctor.group.ambiguous = { $members }: có tên giống { $facets }; đổi tên thư mục cho khớp một khía cạnh, rồi chạy với { $adopt_flag } { $merge_flag }

journal.cli.journal.facet.doctor.group.damaged = { $members }: có tên giống { $facets }, nhưng { $declaration } của khía cạnh đó cần sửa trước

journal.cli.journal.facet.doctor.help = Cách dùng: { $syntax }{ $line_break }{ $retire_syntax }

journal.cli.journal.facet.doctor.history.failed = không quét được log thao tác: { $error }

journal.cli.journal.facet.doctor.history.merged = { $name } đã gộp vào { $destination }

journal.cli.journal.facet.doctor.history.recorded = đã ghi nhận các tên khía cạnh đã ngừng dùng từ log thao tác:

journal.cli.journal.facet.doctor.history.renamed = { $name } đã đổi tên thành { $destination }

journal.cli.journal.facet.doctor.history.reused = những khía cạnh này đã đổi tên hoặc gộp đi trước đó rồi tên lại được dùng cho khía cạnh mới, nên không phân biệt được nội dung cũ nhắc đến tên đó. không có gì thay đổi: { $names }

journal.cli.journal.facet.doctor.history.unknown = log thao tác có nhắc đến những tên này nhưng không ghi rõ đích đến: { $names }. nếu còn nội dung nhắc đến, hãy ghi nhận bằng { $retire_arguments } hoặc { $deleted_flag }.

journal.cli.journal.facet.doctor.history.unrecorded = tên khía cạnh mà log thao tác cho thấy đã ngừng dùng nhưng chưa được ghi nhận (chạy với { $fix_flag } để ghi nhận):

journal.cli.journal.facet.doctor.leftovers.failed = không đọc được phần còn lại từ lượt gộp: { $error }

journal.cli.journal.facet.doctor.leftovers.kept = thư mục còn lại từ một lượt gộp khía cạnh có thể đang giữ bản sao duy nhất của vài tệp. đừng xóa; chạy với { $fix_flag } để chuyển vào thùng rác: { $folders }

journal.cli.journal.facet.doctor.leftovers.moved = đã chuyển các thư mục còn lại từ lượt gộp khía cạnh vào thùng rác nguyên trạng: { $folders }

journal.cli.journal.facet.doctor.leftovers.safe = thư mục còn lại từ một lượt gộp khía cạnh bị gián đoạn, an toàn để xóa khi không còn lượt gộp nào đang chạy: { $folders }

journal.cli.journal.facet.doctor.link.duplicate.open = { $facet }: '{ $id }' được liên kết từ nhiều thư mục ({ $folders })

journal.cli.journal.facet.doctor.link.duplicate.repaired = { $facet }: '{ $id }' từng được liên kết từ nhiều thư mục ({ $folders })

journal.cli.journal.facet.doctor.link.merged.open = { $folder_count ->
    *[other] { $facet }: '{ $id }' đã gộp vào '{ $successor }', và thư mục { $folders } vẫn liên kết tới mục đó
}

journal.cli.journal.facet.doctor.link.merged.repaired = { $folder_count ->
    *[other] { $facet }: '{ $id }' đã gộp vào '{ $successor }', và thư mục { $folders } từng liên kết tới mục đó
}

journal.cli.journal.facet.doctor.link.misnamed.open = { $facet }: '{ $id }' được liên kết từ thư mục { $folders }, không phải thư mục tên '{ $id }'

journal.cli.journal.facet.doctor.link.misnamed.repaired = { $facet }: '{ $id }' từng được liên kết từ thư mục { $folders }, không phải thư mục tên '{ $id }'

journal.cli.journal.facet.doctor.link.unreadable = { $facet }: thư mục { $folders } có liên kết không đọc hoặc không dùng được

journal.cli.journal.facet.doctor.link.unreadable.check = { $facet }: thư mục { $folders } có liên kết không đọc hoặc không dùng được; { $fix_flag } giữ nguyên như vậy

journal.cli.journal.facet.doctor.link.unreadable.undecided = { $facet }: thư mục { $folders } có liên kết không đọc hoặc không dùng được ({ $fix_flag } không xác định được liên kết tới thực thể nào nên giữ nguyên)

journal.cli.journal.facet.doctor.links.check = liên kết thực thể cần sửa (chạy với { $fix_flag } để sửa các mục sửa được):

journal.cli.journal.facet.doctor.links.check.failed = không kiểm tra được liên kết thực thể: { $error }

journal.cli.journal.facet.doctor.links.left = liên kết thực thể được giữ nguyên:

journal.cli.journal.facet.doctor.links.repair.failed = không sửa được liên kết thực thể: { $error }

journal.cli.journal.facet.doctor.links.repaired = liên kết thực thể đã sửa:

journal.cli.journal.facet.doctor.links.rescan = chạy '{ $rescan_command }' để làm mới chỉ mục.

journal.cli.journal.facet.doctor.lock.failed = không lấy được khóa khía cạnh: { $error }

journal.cli.journal.facet.doctor.maintenance.heading = lỗi bảo trì sau khi ghi gộp

journal.cli.journal.facet.doctor.merge.collision = { $source } -> { $destination }: { $path } (đã giữ { $retained })

journal.cli.journal.facet.doctor.merge.failed = { $source } -> { $destination } (không gộp được trước khi ghi: { $error })

journal.cli.journal.facet.doctor.merge.ios = không hỗ trợ gộp khía cạnh trên { $platform }

journal.cli.journal.facet.doctor.merged.heading = khía cạnh chưa khai báo đã gộp

journal.cli.journal.facet.doctor.merged.none = không có khía cạnh chưa khai báo nào được đăng ký hoặc gộp.

journal.cli.journal.facet.doctor.merges.incomplete = một hoặc nhiều lượt gộp khía cạnh chưa khai báo đã ghi nhưng có lỗi bảo trì

journal.cli.journal.facet.doctor.orphans.count = { $count ->
    *[other] tìm thấy { $count } khía cạnh chưa khai báo. chạy với { $adopt_flag } để đăng ký.
}

journal.cli.journal.facet.doctor.orphans.heading = khía cạnh chưa khai báo:

journal.cli.journal.facet.doctor.orphans.held = log thao tác cho thấy những tên khía cạnh này đã ngừng dùng nên thư mục không được đăng ký; chạy với { $fix_flag } để ghi nhận: { $folders }

journal.cli.journal.facet.doctor.orphans.none = không tìm thấy khía cạnh chưa khai báo nào.

journal.cli.journal.facet.doctor.orphans.retired = những thư mục này chứa nội dung dưới tên khía cạnh đã gộp hoặc đổi tên sang khía cạnh khác, nên không được đăng ký làm khía cạnh; tệp được giữ nguyên tại chỗ: { $folders }

journal.cli.journal.facet.doctor.queue.failed = đã sửa xong nhưng không xếp hàng được lượt cập nhật tìm kiếm: { $error }

journal.cli.journal.facet.doctor.reference = - { $name }: { $count } ({ $first } đến { $last })

journal.cli.journal.facet.doctor.references.command = để truy cập lại, chạy: { $retire_command }

journal.cli.journal.facet.doctor.references.failed = không quét được tham chiếu: { $error }

journal.cli.journal.facet.doctor.references.missing = các đoạn có nêu tên những khía cạnh này, nhưng khía cạnh không tồn tại và chưa được ghi nhận là đã ngừng dùng. tác nhân AI bị giới hạn trong các khía cạnh đã chọn không thể xem nội dung đó; mọi phần khác vẫn xem được:

journal.cli.journal.facet.doctor.registered.none = không có khía cạnh chưa khai báo nào được đăng ký.

journal.cli.journal.facet.doctor.registration.failed = đã đăng ký { $slug }, nhưng không ghi được bản ghi: { $error }

journal.cli.journal.facet.doctor.repair.failed = không sửa được các tên khía cạnh đã ngừng dùng: { $error }

journal.cli.journal.facet.doctor.repaired.count = { $repaired ->
    *[other] đã sửa { $repaired } khía cạnh chưa khai báo. tìm kiếm đang xử lý phần còn chờ.
}

journal.cli.journal.facet.doctor.repaired.heading = khía cạnh chưa khai báo đã sửa:

journal.cli.journal.facet.doctor.repairs.failed = không sửa được một hoặc nhiều khía cạnh chưa khai báo

journal.cli.journal.facet.doctor.repairs.failed.count = { $repaired ->
    *[other] { $failed_orphans ->
        *[other] đã sửa { $repaired } khía cạnh chưa khai báo; không sửa được { $failed_orphans } khía cạnh chưa khai báo. chạy '{ $rescan_command }' để làm mới chỉ mục.
    }
}

journal.cli.journal.facet.doctor.repairs.maintenance.count = { $repaired ->
    *[other] { $merges ->
        *[other] đã sửa { $repaired } khía cạnh chưa khai báo; { $merges } lượt gộp đã ghi nhưng báo lỗi bảo trì sau khi ghi. xem "lỗi bảo trì sau khi ghi gộp" ở trên. chạy '{ $rescan_command }' để làm mới chỉ mục.
    }
}

journal.cli.journal.facet.doctor.retired.malformed = { $retired_path } không phân tích cú pháp được ({ $detail }). chạy với { $fix_flag } để dựng lại; các tên mà tệp này giữ chỗ vẫn không được giải phóng.

journal.cli.journal.facet.doctor.retired.rebuilt = { $retired_path } không phân tích cú pháp được ({ $detail }); đã chuyển sang { $path } và dựng lại.

journal.cli.journal.facet.doctor.retired.reserved = không lần ra được nguồn gốc các tên này nên đã ghi nhận là đã xóa: { $names }.

journal.cli.journal.facet.doctor.retired.unreadable = không đọc được { $retired_path } ({ $detail }). kiểm tra quyền truy cập; tệp được giữ nguyên.

journal.cli.journal.facet.doctor.search.failed = không xếp hàng được lượt cập nhật tìm kiếm: { $error }

journal.cli.journal.facet.doctor.search.queued = tìm kiếm đang xử lý phần còn chờ theo các thay đổi khía cạnh.

journal.cli.journal.facet.doctor.search.skipped = chưa cập nhật tìm kiếm vì chưa dùng được { $retired_path }.

journal.cli.journal.facet.doctor.twins.heading = thư mục có tên giống một khía cạnh bạn đã có:

journal.cli.journal.facet.doctor.twins.merge = những thư mục này không bao giờ được đăng ký bên cạnh khía cạnh đó. chạy với { $adopt_flag } { $merge_flag } để gộp vào; việc gộp là vĩnh viễn, và tệp có ở cả hai nơi sẽ giữ bản của khía cạnh.

journal.cli.journal.facet.doctor.twins.preview = để xem trước những gì sẽ đưa vào: { $merge_command } { $source } { $into_flag } { $destination } { $dry_run_flag }

journal.cli.journal.facet.doctor.unclear.heading = thư mục giữ nguyên

journal.cli.journal.facet.doctor.variants.heading = nhóm biến thể tên:

journal.cli.journal.facet.doctor.variants.merge = các nhóm này chưa được đăng ký. chạy với { $adopt_flag } { $merge_flag } để gộp thành một.

journal.cli.journal.facet.doctor.variants.register = chạy với { $adopt_flag } { $merge_flag } để gộp các biến thể tên trước khi đăng ký.

journal.cli.journal.facet.entry.unsafe = mục khía cạnh không an toàn: { $path }

journal.cli.journal.facet.hidden.damaged = không đọc được danh sách tên đã ẩn tại { $path }, nên không có gì thay đổi: { $detail }

journal.cli.journal.facet.hidden.empty = chưa nhập tên

journal.cli.journal.facet.hidden.field.text = { $key } không phải văn bản

journal.cli.journal.facet.hidden.field.unknown = trường không rõ { $key }

journal.cli.journal.facet.hidden.names.list = { $names_field } không phải danh sách

journal.cli.journal.facet.hidden.row.empty = tên bị trống

journal.cli.journal.facet.hidden.row.error = tên { $index }: { $detail }

journal.cli.journal.facet.hidden.row.object = không phải đối tượng

journal.cli.journal.facet.json.object = { $path } không phải đối tượng { $json_format }

journal.cli.journal.facet.link.conflict = { $path } có nội dung khác nhau trong các thư mục đang gộp, nên không gộp gì cả

journal.cli.journal.facet.link.file.encoding = { $path } không phải văn bản { $encoding }

journal.cli.journal.facet.link.ids.exhausted = ghi chú đã hết số id

journal.cli.journal.facet.link.invalid.name = không dùng được '{ $name }' làm id thực thể

journal.cli.journal.facet.link.not.file = { $path } là thư mục hoặc liên kết, không phải tệp, nên không gộp gì cả

journal.cli.journal.facet.link.observation.corrupt = ghi nhận bị hỏng trong { $source }: { $detail }

journal.cli.journal.facet.link.observation.malformed = ghi nhận sai định dạng trong { $source } tại dòng { $line }: { $reason }

journal.cli.journal.facet.link.occupied = thư mục '{ $id }' chứa thực thể khác hoặc không đọc được

journal.cli.journal.facet.link.repair.destination = thư mục cho '{ $id }' trong khía cạnh sắp gộp vào đang chứa thực thể khác hoặc không đọc được, nên không có gì thay đổi; chạy '{ $doctor_command }' để xem cần sửa gì

journal.cli.journal.facet.link.repair.named = thư mục cho '{ $id }' trong khía cạnh '{ $facet }' đang chứa thực thể khác hoặc không đọc được, nên không có gì thay đổi; chạy '{ $doctor_command }' để xem cần sửa gì

journal.cli.journal.facet.link.successor.missing = không tìm thấy thực thể đã gộp vào

journal.cli.journal.facet.log.action.queue = không xếp hàng được lượt cập nhật tìm kiếm log thao tác: { $error }

journal.cli.journal.facet.log.detections.queue = chưa xếp hàng nhận diện khía cạnh cho tìm kiếm facet={ $facet } cause={ $error }

journal.cli.journal.facet.log.trash.unfinished = mục thùng rác { $id }: đã chuyển, sẽ hoàn tất sau: { $error }

journal.cli.journal.facet.merge.argument.confirm = lượt gộp là vĩnh viễn và không thể hoàn tác; hãy xem lại với { $dry_run_flag }, rồi chạy lại với { $yes_flag }

journal.cli.journal.facet.merge.argument.dest = { $into_flag } cần { $destination_argument }

journal.cli.journal.facet.merge.argument.into = cần { $into_dest }

journal.cli.journal.facet.merge.argument.invalid = { $source_argument } hoặc { $destination_argument } không hợp lệ

journal.cli.journal.facet.merge.argument.source = cần { $source_argument }

journal.cli.journal.facet.merge.cleanup.failed = đã gộp xong nhưng không gỡ được thư mục còn lại: { $error }; chạy '{ $repair_command }' để dọn

journal.cli.journal.facet.merge.collisions.kept = cả hai khía cạnh đều có những tệp này. '{ $destination }' giữ bản của khía cạnh đó; bản trong '{ $source }' vẫn được giữ, và '{ $repair_command }' sẽ chuyển bản đó vào thùng rác:

journal.cli.journal.facet.merge.collisions.trashed = cả hai khía cạnh đều có những tệp này. '{ $destination }' giữ bản của khía cạnh đó; bản trong '{ $source }' đã vào thùng rác:

journal.cli.journal.facet.merge.complete = đã gộp '{ $source }' vào '{ $destination }'. đã dựng lại chỉ mục.

journal.cli.journal.facet.merge.destination.absent = '{ $destination }' không phải khía cạnh

journal.cli.journal.facet.merge.destination.id = '{ $destination }' chưa có mã định danh cố định; chạy '{ $backfill_command }' trước

journal.cli.journal.facet.merge.destination.retired = '{ $destination }' đã được ghi nhận là tên khía cạnh đã ngừng dùng; chạy '{ $doctor_command }' để xem chi tiết

journal.cli.journal.facet.merge.detections.failed = chưa xếp hàng phần nhận diện

journal.cli.journal.facet.merge.failed = không gộp được khía cạnh

journal.cli.journal.facet.merge.help = Cách dùng: { $syntax }

journal.cli.journal.facet.merge.preview.empty = không có gì.

journal.cli.journal.facet.merge.preview.entities = { $count ->
    *[other] { $count } thực thể được liên kết ở cả hai khía cạnh; sau khi gộp, mỗi thực thể còn một liên kết và giữ mọi ghi chú.
}

journal.cli.journal.facet.merge.preview.fields = trường của thực thể mà '{ $destination }' sẽ giữ giá trị riêng, khác với bản kia:

journal.cli.journal.facet.merge.preview.files = tệp cả hai khía cạnh đều có và không kết hợp được. '{ $destination }' sẽ giữ bản của khía cạnh đó, còn bản trong '{ $source }' sẽ vào thùng rác:

journal.cli.journal.facet.merge.preview.heading = chạy thử, không có gì thay đổi. gộp '{ $source }' vào '{ $destination }' sẽ làm mất:

journal.cli.journal.facet.merge.preview.notes = { $count ->
    *[other] { $count } ghi chú sẽ nhận số mới, sau các ghi chú đã có.
}

journal.cli.journal.facet.merge.preview.records = bản ghi sẽ bị bỏ vì giữ lại bản ghi khác có cùng id (giữ bản ghi đầu tiên của mỗi id, đọc '{ $destination }' trước):

journal.cli.journal.facet.merge.preview.settings = các cài đặt trong { $declaration } của '{ $source }' sẽ không được chuyển sang.

journal.cli.journal.facet.merge.queue.failed = đã sửa xong nhưng không xếp hàng được lượt cập nhật tìm kiếm: { $error }

journal.cli.journal.facet.merge.scratch.failed = lượt chạy thử không gỡ được bản nháp { $path }: { $error }; không có gì khác thay đổi, và có thể xóa thư mục đó

journal.cli.journal.facet.merge.source.absent = '{ $source }' không phải khía cạnh

journal.cli.journal.facet.merge.source.declared = '{ $source }' là khía cạnh đã khai báo, không phải thư mục chưa khai báo

journal.cli.journal.facet.merge.source.only = '{ $source }' là khía cạnh duy nhất chưa tắt tiếng, mà nhật ký giữ ít nhất một; hãy bật tiếng '{ $destination }' trước

journal.cli.journal.facet.merge.source.retired = '{ $source }' là tên khía cạnh đã ngừng dùng

journal.cli.journal.facet.merge.trash.failed = đã gộp xong nhưng không chuyển được tệp đã thay thế vào thùng rác: { $error }; các tệp được giữ lại, và '{ $repair_command }' sẽ chuyển vào thùng rác

journal.cli.journal.facet.name.encoding = tên khía cạnh không phải { $encoding }

journal.cli.journal.facet.name.unsafe = khai báo khía cạnh không an toàn cho { $slug }

journal.cli.journal.facet.notify.queue = không xếp hàng được lượt cập nhật tìm kiếm: { $error }

journal.cli.journal.facet.notify.search = chưa cập nhật tìm kiếm: { $reason }

journal.cli.journal.facet.path.encoding = { $path } không phải { $encoding }

journal.cli.journal.facet.path.plain = { $path } không phải đường dẫn thường

journal.cli.journal.facet.record.declaration.damaged = khai báo khía cạnh bị hỏng: { $detail }

journal.cli.journal.facet.record.declaration.exists = khai báo khía cạnh đã tồn tại: { $path }

journal.cli.journal.facet.record.declaration.invalid = khai báo khía cạnh không phải đối tượng: { $path }

journal.cli.journal.facet.record.declaration.missing = thiếu khai báo khía cạnh: { $path }

journal.cli.journal.facet.record.declaration.unreadable = không đọc được khai báo khía cạnh: { $detail }

journal.cli.journal.facet.record.id.duplicate = đã có mã định danh khía cạnh đúng định dạng trên ổ đĩa: { $id }

journal.cli.journal.facet.record.id.entropy = không lấy được byte ngẫu nhiên cho mã định danh: { $error }

journal.cli.journal.facet.record.id.exhausted = đã hết số lần thử tạo mã định danh khía cạnh duy nhất

journal.cli.journal.facet.record.link.invalid = liên kết thực thể của khía cạnh không phải đối tượng: { $path }

journal.cli.journal.facet.record.malformed.activity = không đọc được định nghĩa hoạt động tại { $path } dòng { $line }: { $reason }

journal.cli.journal.facet.record.malformed.observation = ghi nhận sai định dạng trong { $source } tại dòng { $line }: { $reason }

journal.cli.journal.facet.record.marker.invalid = tệp đánh dấu hoàn tất sửa liên kết thực thể của khía cạnh bị trống hoặc sai định dạng: { $path }

journal.cli.journal.facet.record.minimum = khía cạnh '{ $facet }' là khía cạnh duy nhất đang bật; nhật ký giữ ít nhất một

journal.cli.journal.facet.record.missing.names = thiếu đối tượng { $names_field }

journal.cli.journal.facet.record.name.retired = tên khía cạnh '{ $name }' từng thuộc về khía cạnh đã gộp hoặc đổi tên, và nay dẫn tới khía cạnh đó

journal.cli.journal.facet.record.not.object = không phải đối tượng { $json_format }

journal.cli.journal.facet.record.reason.content = cần một đối tượng có chuỗi nội dung không trống

journal.cli.journal.facet.record.reason.history = trường { $history_field } không hợp lệ

journal.cli.journal.facet.record.reason.id = { $id_field } phải là số nguyên không dấu

journal.cli.journal.facet.record.reason.json = { $json_format } không hợp lệ

journal.cli.journal.facet.record.reason.object = cần một đối tượng

journal.cli.journal.facet.record.reason.relation = cần một đối tượng có chuỗi nội dung hoặc quan hệ không trống

journal.cli.journal.facet.record.reason.retired = trường { $retired_field } không hợp lệ

journal.cli.journal.facet.record.retired.conflict = tên khía cạnh '{ $name }' đã được ghi nhận là đã ngừng dùng với kết quả khác

journal.cli.journal.facet.record.retired.damaged = không đọc được { $retired_path } ({ $detail }); chạy '{ $repair_command }'

journal.cli.journal.facet.record.source.snapshot = bản chụp

journal.cli.journal.facet.retire.argument = { $retire_flag } cần { $name_argument } rồi tới { $into_facet } hoặc { $deleted_flag }

journal.cli.journal.facet.retire.deleted = đã ghi nhận '{ $name }' là đã xóa. tìm kiếm đang xử lý phần còn chờ.

journal.cli.journal.facet.retire.encoding = tên phải là { $encoding }

journal.cli.journal.facet.retire.folder = '{ $name }' là thư mục trong nhật ký này; chỉ có thể ngừng dùng tên không còn tồn tại

journal.cli.journal.facet.retire.merged = đã ghi nhận '{ $name }' là đã gộp vào '{ $target }'. tìm kiếm đang xử lý phần còn chờ.

journal.cli.journal.facet.retire.name = '{ $name }' không phải tên khía cạnh

journal.cli.journal.facet.retire.target = '{ $target }' không phải khía cạnh có mã định danh cố định; chạy '{ $backfill_command }' trước

journal.cli.journal.facet.retire.trashed = '{ $name }' đang ở trong thùng rác; hãy lấy lại trong cài đặt, hoặc xóa hẳn trước để ngừng dùng tên này

journal.cli.journal.facet.transaction.exists = đường dẫn giao dịch đã tồn tại: { $path }

journal.cli.journal.facet.transaction.rollback = không thực hiện được giao dịch và đã quay lại trạng thái trước: { $primary }

journal.cli.journal.facet.transaction.rollback.failed = không thực hiện được giao dịch ({ $primary }); cũng không quay lại được trạng thái trước ({ $rollback_error })

journal.cli.journal.facet.trash.absent = mục đó không còn trong thùng rác

journal.cli.journal.facet.trash.busy = mục đó đang được lấy lại hoặc xóa hẳn

journal.cli.journal.facet.trash.io = không thay đổi được thùng rác của bạn: { $error }

journal.cli.journal.facet.trash.missing = không có { $item } đó trong nhật ký của bạn

journal.cli.journal.facet.trash.unfinished = mục đang ở trong thùng rác và sẽ hoàn tất việc cất vào

journal.cli.journal.facet.trash.unknown = bản dựng này không lấy lại được mục đó

journal.cli.journal.help.desc.doctor = kiểm tra tình trạng nhật ký và các yêu cầu trên máy

journal.cli.journal.help.desc.down = dừng nhật ký của bạn

journal.cli.journal.help.desc.mcp = kết nối tác nhân lập trình và kiểm tra các tuyến { $term } cục bộ hoặc từ xa

journal.cli.journal.help.desc.open = mở nhật ký của bạn trên trình duyệt (ví dụ: { $example_cmd })

journal.cli.journal.help.desc.setup = thiết lập nhật ký trên máy tính này

journal.cli.journal.help.desc.status = cho biết nhật ký có tồn tại không và đang giữ bao nhiêu ngày

journal.cli.journal.help.desc.up = khởi động nhật ký và chờ đến khi sẵn sàng

journal.cli.journal.help.overview = { $invocation } - nhật ký trên máy tính này{ $line_break }{ $line_break }Cách dùng: { $syntax }{ $line_break }{ $line_break }{ $old_command } đã chuyển sang '{ $invocation }'; hãy dùng lệnh đó cho thao tác nhật ký trên máy.{ $line_break }{ $line_break }lệnh cục bộ:{ $line_break }{ $commands }{ $line_break }{ $line_break }lệnh tiến trình:{ $line_break }{ $processes }{ $line_break }{ $line_break }lệnh tại nhật ký:{ $line_break }{ $local }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }hiện trợ giúp này{ $line_break }{ $syntax_continuation_17 }{ $line_break }{ $syntax_continuation_18 }

journal.cli.journal.help.overview.v3 = { $invocation } - nhật ký trên máy tính này{ $line_break }{ $line_break }cách dùng: { $syntax }{ $line_break }{ $line_break }lệnh thường dùng:{ $line_break }{ $common }{ $line_break }{ $line_break }lệnh tại máy và bảo trì:{ $line_break }{ $local }{ $line_break }{ $line_break }lệnh tiến trình và luồng xử lý:{ $line_break }{ $processes }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }hiện trợ giúp này{ $line_break }{ $indent_2 }{ $version_option }{ $gap_1 }hiện phiên bản{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_1 }bật đầu ra chi tiết

journal.cli.journal.help.path = cách dùng: { $syntax }{ $line_break }{ $line_break }in ra đường dẫn nhật ký đã phân giải.

journal.cli.journal.help.root = cách dùng: { $syntax }{ $line_break }{ $line_break }in ra thư mục gốc của dự án.

journal.cli.journal.help.setup.copy = cách dùng: { $syntax }

journal.cli.journal.help.status = cách dùng: { $syntax }{ $line_break }{ $line_break }cho biết nhật ký có tồn tại không và có bao nhiêu ngày.

journal.cli.journal.help.usage = Cách dùng: { $syntax }

journal.cli.journal.helper.inspect = { $code }: không kiểm tra được tệp chạy gốc của nhật ký: { $error }

journal.cli.journal.helper.missing.mac = { $code }: { $path }. hãy cài lại ứng dụng journal.

journal.cli.journal.helper.missing.other = { $code }: { $path }. hãy cài lại { $package }.

journal.cli.journal.helper.mode.mac = { $code }: { $path }. hãy cài lại ứng dụng journal.

journal.cli.journal.helper.mode.other = { $code }: { $path }. hãy cài lại { $package }.

journal.cli.journal.host.path.utf8 = không phân giải được đường dẫn nhật ký gốc: đường dẫn đã phân giải không phải UTF-8 hợp lệ

journal.cli.journal.host.status.absent = nhật ký: { $path }{ $line_break }nguồn: { $source }{ $line_break }tồn tại: không{ $line_break }số ngày: { $days }

journal.cli.journal.host.status.directory = không đọc được trạng thái nhật ký gốc: thư mục gốc của nhật ký không phải thư mục: { $path }

journal.cli.journal.host.status.exists = nhật ký: { $path }{ $line_break }nguồn: { $source }{ $line_break }tồn tại: có{ $line_break }số ngày: { $days }

journal.cli.journal.host.status.inspect = không đọc được trạng thái nhật ký gốc: không kiểm tra được { $path }: { $error }

journal.cli.journal.host.status.mark = dấu nhận biết: { $mark }

journal.cli.journal.host.status.mark.unavailable = hiện không có sẵn

journal.cli.journal.host.status.utf8 = không đọc được trạng thái nhật ký gốc: đường dẫn đã phân giải không phải UTF-8 hợp lệ

journal.cli.journal.indexer.argument.argument = đối số ngoài dự kiến

journal.cli.journal.indexer.argument.budget = { $budget_seconds_flag } cần số dương

journal.cli.journal.indexer.argument.drain = { $drain_flag } cần { $apply_flag }

journal.cli.journal.indexer.argument.duplicate = đối số ngoài dự kiến hoặc bị trùng

journal.cli.journal.indexer.argument.file = { $rescan_file_flag } cần { $path }

journal.cli.journal.indexer.argument.ios = không có trên { $ios }

journal.cli.journal.indexer.argument.missing.agent = { $agent_flag } cần { $agent }

journal.cli.journal.indexer.argument.missing.day = { $day_flag } cần { $day }

journal.cli.journal.indexer.argument.missing.day.from = { $day_from_flag } cần { $day }

journal.cli.journal.indexer.argument.missing.day.to = { $day_to_flag } cần { $day }

journal.cli.journal.indexer.argument.missing.facet = { $facet_flag } cần { $facet }

journal.cli.journal.indexer.argument.missing.limit = { $limit_flag } cần số nguyên không âm

journal.cli.journal.indexer.argument.missing.offset = { $offset_flag } cần số nguyên không âm

journal.cli.journal.indexer.argument.missing.stream = { $stream_flag } cần { $stream }

journal.cli.journal.indexer.argument.missing.top = { $top_flag } cần số nguyên không âm

journal.cli.journal.indexer.argument.rescan.conflict = không thể kết hợp { $rescan_file_flag } với { $rescan_flag } hoặc { $rescan_full_flag }

journal.cli.journal.indexer.argument.unsupported = tệp không được hỗ trợ

journal.cli.journal.indexer.build.building = bản dựng: đang dựng

journal.cli.journal.indexer.build.complete = bản dựng: đã hoàn tất

journal.cli.journal.indexer.build.unknown = bản dựng: không rõ

journal.cli.journal.indexer.calendar.at = dòng { $line }: { $reason }

journal.cli.journal.indexer.calendar.import = đã bỏ qua ghi chú lịch trong { $rel }: { $error }

journal.cli.journal.indexer.calendar.line.repeat = dòng ghi chú lịch { $line } lặp lại một sự kiện

journal.cli.journal.indexer.calendar.line.skip = đã bỏ qua dòng ghi chú lịch { $line }: { $reason }

journal.cli.journal.indexer.calendar.segment = đã bỏ qua ghi chú lịch: { $rel } không nằm trong đoạn nào

journal.cli.journal.indexer.calendar.settings = sự kiện trên lịch trong { $path } sẽ được liệt kê khi đọc được tệp cài đặt: { $error }

journal.cli.journal.indexer.calendar.source = ghi chú lịch chỉ được đọc từ luồng dữ liệu lịch và bản nhập lịch: { $rel }

journal.cli.journal.indexer.calendar.unlisted = không liệt kê ghi chú lịch trong { $path }: { $reason }

journal.cli.journal.indexer.calendar.validation.account.must.be.a.string.or.null = { $account_field } phải là chuỗi hoặc { $null_key }

journal.cli.journal.indexer.calendar.validation.all.day.must.be.true.or.false = { $all_day_field } phải là { $true_key } hoặc { $false_key }

journal.cli.journal.indexer.calendar.validation.attendee.status.must.be.a.string.or.null = người tham dự { $status_field } phải là chuỗi hoặc { $null_key }

journal.cli.journal.indexer.calendar.validation.attendee.you.must.be.true.or.false = người tham dự { $you_field } phải là { $true_key } hoặc { $false_key }

journal.cli.journal.indexer.calendar.validation.attendees.must.be.an.array = { $attendees_field } phải là mảng

journal.cli.journal.indexer.calendar.validation.change.must.be.added.changed.or.removed = { $change_field } phải là { $added_changed_or_removed_key }

journal.cli.journal.indexer.calendar.validation.changed.at.falls.outside.the.segment.window = { $changed_at_field } nằm ngoài khung giờ của đoạn

journal.cli.journal.indexer.calendar.validation.changed.at.must.be.a.time.with.an.offset = { $changed_at_field } phải là thời điểm có độ lệch múi giờ

journal.cli.journal.indexer.calendar.validation.each.attendee.must.be.an.object = mỗi người tham dự phải là đối tượng

journal.cli.journal.indexer.calendar.validation.end.cannot.be.read.as.a.date.or.time = không đọc được { $end_field } dưới dạng ngày hoặc giờ

journal.cli.journal.indexer.calendar.validation.end.is.before.start = { $end_field } nằm trước start

journal.cli.journal.indexer.calendar.validation.end.must.be.a.string.or.null = { $end_field } phải là chuỗi hoặc { $null_key }

journal.cli.journal.indexer.calendar.validation.event.and.occurrence.repeat.an.earlier.line = { $event_field } và occurrence lặp lại dòng trước đó

journal.cli.journal.indexer.calendar.validation.event.must.be.a.non.empty.string = { $event_field } phải là chuỗi không rỗng

journal.cli.journal.indexer.calendar.validation.expanded.must.be.true.when.present = { $expanded_field } phải là { $true_key } nếu có

journal.cli.journal.indexer.calendar.validation.field.missing = thiếu { $key }

journal.cli.journal.indexer.calendar.validation.field.type = { $key } phải là chuỗi hoặc { $null_input }

journal.cli.journal.indexer.calendar.validation.file.encoding = tệp không phải { $encoding }

journal.cli.journal.indexer.calendar.validation.file.holds.no.notes = tệp không có ghi chú nào

journal.cli.journal.indexer.calendar.validation.file.lines = tệp có hơn 5.000 ghi chú

journal.cli.journal.indexer.calendar.validation.file.size = tệp có hơn 8 { $unit }

journal.cli.journal.indexer.calendar.validation.filename = tên tệp phải là { $prefix } theo sau là 64 chữ số hex thường và { $suffix }

journal.cli.journal.indexer.calendar.validation.import.must.be.a.non.empty.string = { $import_field } phải là chuỗi không rỗng

journal.cli.journal.indexer.calendar.validation.imported.at.must.be.a.time.with.an.offset = { $imported_at_key } phải là thời điểm có độ lệch múi giờ

journal.cli.journal.indexer.calendar.validation.line.is.empty = dòng bị trống

journal.cli.journal.indexer.calendar.validation.line.is.not.a.json.object = dòng không phải đối tượng { $json_key }

journal.cli.journal.indexer.calendar.validation.occurrence.cannot.be.read.as.a.date.or.time = không đọc được { $occurrence_field } dưới dạng ngày hoặc giờ

journal.cli.journal.indexer.calendar.validation.occurrence.must.be.a.string.or.null = { $occurrence_field } phải là chuỗi hoặc { $null_key }

journal.cli.journal.indexer.calendar.validation.organizer.must.be.an.object.or.null = { $organizer_field } phải là đối tượng hoặc { $null_key }

journal.cli.journal.indexer.calendar.validation.person.field = { $what } { $key } phải là chuỗi hoặc { $null_input }

journal.cli.journal.indexer.calendar.validation.segment.grid = đoạn phải nêu tên một khung 300 giây trên lưới của nhật ký

journal.cli.journal.indexer.calendar.validation.segment.must.name.a.span.on.its.day = đoạn phải nêu tên một khoảng trên đúng ngày đó

journal.cli.journal.indexer.calendar.validation.start.and.end.must.be.dates.exactly.when.all.day.is.true = { $start_field } và { $end_field } phải là ngày khi và chỉ khi { $all_day_field } là { $true_key }

journal.cli.journal.indexer.calendar.validation.start.and.end.must.both.carry.an.offset.or.both.have.none = { $start_field } và { $end_field } phải cùng có độ lệch múi giờ hoặc cùng không có

journal.cli.journal.indexer.calendar.validation.start.cannot.be.read.as.a.date.or.time = không đọc được { $start_field } dưới dạng ngày hoặc giờ

journal.cli.journal.indexer.calendar.validation.start.is.missing = thiếu { $start_field }

journal.cli.journal.indexer.calendar.validation.version = { $v_field } phải là 1

journal.cli.journal.indexer.chunker.activity = phiên bản hoạt động trên máy tính không được hỗ trợ

journal.cli.journal.indexer.chunker.calendar = đã bỏ qua ghi chú lịch: { $reason }

journal.cli.journal.indexer.chunker.lines = { $collapsed ->
    *[other] đã thu gọn khoảng trắng trên { $collapsed } dòng markdown quá dài khi lập chỉ mục
}

journal.cli.journal.indexer.classification.absent = phân loại: không có cơ sở dữ liệu

journal.cli.journal.indexer.classification.complete = phân loại: đã hoàn tất (đã xử lý { $processed }, chưa phân loại { $unclassified })

journal.cli.journal.indexer.classification.incomplete = phân loại: tệp đi kèm chưa đầy đủ tại con trỏ '{ $cursor }' (chạy '{ $repair }')

journal.cli.journal.indexer.classification.mismatch = phân loại: phạm vi dữ liệu không khớp tại con trỏ '{ $cursor }' (đã xử lý { $processed }, còn lại { $remaining }, thiếu { $missing }, chưa phân loại { $unclassified })

journal.cli.journal.indexer.classification.missing = { $missing ->
    *[other] phạm vi phân loại phần không khớp: thiếu { $missing } hàng
}

journal.cli.journal.indexer.classification.progress = phân loại: đang thực hiện tại con trỏ '{ $cursor }' (đã xử lý { $processed }, còn lại { $remaining }, thiếu { $missing }, chưa phân loại { $unclassified })

journal.cli.journal.indexer.classification.stall = xử lý bù phân loại phần bị đứng: { $err }

journal.cli.journal.indexer.classification.stalled = phân loại: bị đứng tại '{ $path }' (đã xử lý { $processed }, còn lại { $remaining }, thiếu { $missing }, chưa phân loại { $unclassified })

journal.cli.journal.indexer.classification.unready = phân loại: chưa sẵn sàng tại con trỏ '{ $cursor }' (chạy '{ $repair_command }')

journal.cli.journal.indexer.database.absent = chỉ mục: không có

journal.cli.journal.indexer.database.files = tệp: { $discovered } trên ổ đĩa, { $indexed } đã lập chỉ mục, { $current } mới nhất, { $stale } đã cũ, { $missing } thiếu, { $failed } thất bại, { $orphaned } không thuộc mục nào, { $retained } giữ lại đến khi quét lại toàn bộ, { $ineligible_rows } không còn lập chỉ mục được nhưng vẫn có trong tìm kiếm, { $unreadable } không đọc được, { $ineligible } không lập chỉ mục được

journal.cli.journal.indexer.database.present = chỉ mục: có

journal.cli.journal.indexer.database.sqlite = không phải cơ sở dữ liệu { $sqlite }

journal.cli.journal.indexer.database.unreadable = chỉ mục: không đọc được ({ $reason })

journal.cli.journal.indexer.discovery.listing = không duyệt được mẫu glob: khi đọc `{ $path }` gặp lỗi: { $error }

journal.cli.journal.indexer.discovery.pattern = mẫu glob không hợp lệ: { $error }

journal.cli.journal.indexer.discovery.prefix = đường dẫn tìm thấy { $path } không nằm dưới thư mục gốc { $root }

journal.cli.journal.indexer.discovery.relative = đường dẫn tìm thấy không phải { $encoding } hợp lệ: { $path }

journal.cli.journal.indexer.discovery.root = thư mục gốc glob không phải { $encoding } hợp lệ: { $path }

journal.cli.journal.indexer.drain.result = { $processed ->
    *[other] { $remaining ->
        *[other] đã áp dụng { $processed } lượt cập nhật tìm kiếm; { $failed } thất bại; còn { $remaining } mục đang xếp hàng.
    }
}

journal.cli.journal.indexer.edge.blob = hàng cạnh chứa khối dữ liệu không được hỗ trợ

journal.cli.journal.indexer.edge.day = ngày cạnh không hợp lệ: { $day }

journal.cli.journal.indexer.edge.dst = hàng cạnh cần chuỗi { $dst_field } không rỗng

journal.cli.journal.indexer.edge.event = dấu thời gian sự kiện nằm ngoài phạm vi { $integer }

journal.cli.journal.indexer.edge.integer = trường số nguyên của cạnh { $field } nằm ngoài phạm vi { $integer }

journal.cli.journal.indexer.edge.json = không phân tích cú pháp được { $json } nguồn cạnh cho { $path }: { $error }

journal.cli.journal.indexer.edge.kind = loại cạnh không rõ: { $kind }

journal.cli.journal.indexer.edge.path = đường dẫn ghi nhận không hợp lệ: { $path }

journal.cli.journal.indexer.edge.payload = dữ liệu gửi kèm { $source } phải là đối tượng { $json }, nhận được { $value_type }

journal.cli.journal.indexer.edge.refresh = bỏ qua làm mới cạnh cho { $rel }: { $error }

journal.cli.journal.indexer.edge.relation = quan hệ ghi nhận thiếu { $kind_field }

journal.cli.journal.indexer.edge.segment.day = ngày đoạn không hợp lệ: { $day }

journal.cli.journal.indexer.edge.segment.key = khóa đoạn không hợp lệ: { $segment }

journal.cli.journal.indexer.edge.segment.time = dấu thời gian đoạn nằm ngoài phạm vi { $integer }

journal.cli.journal.indexer.edge.src = hàng cạnh cần chuỗi { $src_field } không rỗng

journal.cli.journal.indexer.edge.string = không tái tạo được { $python } cho giá trị { $field } thuộc loại { $value_type }

journal.cli.journal.indexer.edge.target = quan hệ ghi nhận { $target_field } phải là chuỗi không rỗng

journal.cli.journal.indexer.edge.type = loại cạnh cho { $source } phải là chuỗi, nhận được { $value_type }

journal.cli.journal.indexer.edge.unsupported = trường cạnh { $field } không hỗ trợ { $value_type }

journal.cli.journal.indexer.error.file = rescan-file không chạy được: { $detail }

journal.cli.journal.indexer.error.rebuild = không dựng lại được cạnh: { $detail }

journal.cli.journal.indexer.error.reset = không đặt lại được: { $detail }

journal.cli.journal.indexer.error.scan = không quét được: { $detail }

journal.cli.journal.indexer.files.activity.membership.insert = không chèn được thành viên hoạt động cho { $rel }: { $error }

journal.cli.journal.indexer.files.activity.provenance.insert = không chèn được nguồn gốc hoạt động cho { $rel }: { $error }

journal.cli.journal.indexer.files.calendar.listing = không liệt kê được ghi chú lịch cho { $rel }: { $error }

journal.cli.journal.indexer.files.calendar.note.insert = không chèn được ghi chú lịch cho { $rel }: { $error }

journal.cli.journal.indexer.files.chunk.group.offset.insert = không chèn được độ lệch nhóm phần cho { $rel }: { $error }

journal.cli.journal.indexer.files.chunk.insert = không chèn được phần cho { $rel }: { $error }

journal.cli.journal.indexer.files.chunk.source.mapping = không ánh xạ được nguồn phần cho { $rel }: { $error }

journal.cli.journal.indexer.files.classification.insert = không chèn được phân loại cho { $rel }: { $error }

journal.cli.journal.indexer.files.content.read = không đọc được nội dung cho { $rel }: { $error }

journal.cli.journal.indexer.files.facet = không quét được khai báo khía cạnh cho { $rel }: { $error }

journal.cli.journal.indexer.files.hidden = { $rel } tạm thời chưa được đưa vào tìm kiếm: { $cause }

journal.cli.journal.indexer.files.memory.chain.serialization = không tuần tự hóa được chuỗi ký ức cho { $rel }: { $error }

journal.cli.journal.indexer.files.memory.missing = thiếu bản gốc ký ức đã xác minh cho { $rel }

journal.cli.journal.indexer.files.memory.origin.serialization = không tuần tự hóa được nguồn gốc ký ức cho { $rel }: { $error }

journal.cli.journal.indexer.files.memory.original.insert = không chèn được bản gốc ký ức cho { $rel }: { $error }

journal.cli.journal.indexer.files.memory.utf = bản gốc ký ức không phải { $utf } cho { $rel }: { $error }

journal.cli.journal.indexer.files.partial = một phần của { $rel } tạm thời chưa được đưa vào tìm kiếm: { $cause }

journal.cli.journal.indexer.files.screen.text.source.insert = không chèn được nguồn chữ trên màn hình cho { $rel }: { $error }

journal.cli.journal.indexer.generation.locked = phiên bản định dạng chỉ mục: { $generation } (phiên bản này đọc tối đa { $known }; ghi được: không)

journal.cli.journal.indexer.generation.writable = phiên bản định dạng chỉ mục: { $generation } (phiên bản này đọc tối đa { $known }; ghi được: có)

journal.cli.journal.indexer.help.drain = Cách dùng: { $syntax }{ $line_break }áp dụng các lượt cập nhật tìm kiếm đang xếp hàng. { $force_flag } gồm cả các lần thử lại chưa đến hạn.{ $line_break }{ $budget_seconds_flag } dừng lượt xả sau N giây. lượt cập nhật toàn bộ nhật ký sẽ không bắt đầu khi còn dưới 300 giây và vẫn nằm trong hàng chờ.

journal.cli.journal.indexer.help.main = Cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $syntax_continuation_4 }

journal.cli.journal.indexer.help.path = Cách dùng: { $syntax }

journal.cli.journal.indexer.help.status = Cách dùng: { $syntax }

journal.cli.journal.indexer.hidden.activity = không xác định được hoạt động này có bị ẩn hay không: không đọc được { $rel }: { $error }

journal.cli.journal.indexer.hidden.damaged = không xác định được hoạt động này có bị ẩn hay không: { $path } có dòng không phải bản ghi

journal.cli.journal.indexer.hidden.days = không xác định được những ngày dữ liệu cơ thể nào đang bị ẩn: không đọc được { $path }

journal.cli.journal.indexer.hidden.trash = không xác định được nhật ký đang dựng lại gì: { $error }

journal.cli.journal.indexer.hidden.week = không xác định được những gì bị bỏ khỏi trang tuần này: không đọc được { $path }

journal.cli.journal.indexer.hidden.weeks = không xác định được những gì bị bỏ khỏi các trang tuần: không đọc được { $path }

journal.cli.journal.indexer.merge.commit = chỉ mục vẫn đúng, chỉ chưa nén gọn: không ghi được lượt gộp { $fts }: { $error }

journal.cli.journal.indexer.merge.failed = chỉ mục vẫn đúng, chỉ chưa nén gọn: không gộp được { $fts }: { $error }

journal.cli.journal.indexer.merge.start = chỉ mục vẫn đúng, chỉ chưa nén gọn: không bắt đầu được giao dịch gộp { $fts }: { $error }

journal.cli.journal.indexer.migration.child = giữ lại { $rel_segment } khi di chuyển bản tổng hợp đoạn: tệp con chưa mới nhất: { $rel }

journal.cli.journal.indexer.migration.discovery = giữ lại { $rel_segment } khi di chuyển bản tổng hợp đoạn: không tìm thấy mô-đun xử lý: { $error }

journal.cli.journal.indexer.migration.files = còn tệp chỉ mục sau khi di chuyển: { $paths }

journal.cli.journal.indexer.migration.mtime = giữ lại { $rel_segment } khi di chuyển bản tổng hợp đoạn: không đọc được mtime cho { $rel }: { $error }

journal.cli.journal.indexer.migration.retained = giữ lại { $rel } khi di chuyển bản tổng hợp đoạn: { $error }

journal.cli.journal.indexer.migration.unclassified = giữ lại { $rel_segment } khi di chuyển bản tổng hợp đoạn: markdown mô-đun xử lý chưa phân loại { $rel }

journal.cli.journal.indexer.original.incomplete = bản gốc ký ức chưa đầy đủ cho { $rel }: { $state }

journal.cli.journal.indexer.original.retained = không kiểm tra được bản gốc ký ức cho { $rel }; giữ lại chỉ mục đệm: { $state }

journal.cli.journal.indexer.original.state.absent = không có

journal.cli.journal.indexer.original.state.corrupt = bị hỏng

journal.cli.journal.indexer.original.state.deleted = đã xóa

journal.cli.journal.indexer.original.state.ready = sẵn sàng

journal.cli.journal.indexer.original.state.staged = đã chuẩn bị

journal.cli.journal.indexer.original.state.unavailable = không có sẵn ({ $detail })

journal.cli.journal.indexer.original.state.unready = chưa sẵn sàng

journal.cli.journal.indexer.path.ready = tra cứu đường dẫn: sẵn sàng

journal.cli.journal.indexer.path.unready = tra cứu đường dẫn: chưa sẵn sàng

journal.cli.journal.indexer.progress.absent = phân loại: không có

journal.cli.journal.indexer.progress.complete = phân loại: đã hoàn tất

journal.cli.journal.indexer.progress.incomplete = phân loại: chưa đầy đủ

journal.cli.journal.indexer.progress.stalled = phân loại: bị đứng tại { $path }

journal.cli.journal.indexer.progress.unknown = phân loại: bị đứng tại đường dẫn không rõ

journal.cli.journal.indexer.query.absent = chưa có chỉ mục nhật ký: { $path }

journal.cli.journal.indexer.query.column.agent = tác nhân

journal.cli.journal.indexer.query.column.day = ngày

journal.cli.journal.indexer.query.column.facet = khía cạnh

journal.cli.journal.indexer.query.empty = chỉ mục nhật ký trống: { $path }

journal.cli.journal.indexer.query.error = { $command }: { $detail }

journal.cli.journal.indexer.query.input = không đọc được stdin: { $error }

journal.cli.journal.indexer.query.locked = chỉ mục nhật ký đang khóa ({ $path }): { $detail }

journal.cli.journal.indexer.query.more = ... còn +{ $remaining }

journal.cli.journal.indexer.query.none = không tìm thấy kết quả nào

journal.cli.journal.indexer.query.output = không ghi được stdout: { $error }

journal.cli.journal.indexer.query.owner = truy vấn kết nối cần chủ của nhật ký

journal.cli.journal.indexer.query.prompt = tìm>

journal.cli.journal.indexer.query.showing = { $total ->
    *[other] đang hiện { $first }-{ $last } trên { $total } kết quả
}

journal.cli.journal.indexer.query.total = { $total ->
    *[other] tổng: { $total } phần
}

journal.cli.journal.indexer.query.unreadable = không đọc được chỉ mục nhật ký ({ $path }): { $detail }

journal.cli.journal.indexer.receipt.absent = lần quét cuối: chưa có ghi nhận

journal.cli.journal.indexer.receipt.full.finished = lần quét cuối: quét toàn bộ lúc { $time }, đã lập chỉ mục { $indexed }, đã gỡ { $removed }, thất bại { $failed }

journal.cli.journal.indexer.receipt.full.stopped = lần quét cuối: quét toàn bộ lúc { $time } đã dừng: { $error }

journal.cli.journal.indexer.receipt.light.finished = lần quét cuối: quét nhanh lúc { $time }, đã lập chỉ mục { $indexed }, đã gỡ { $removed }, thất bại { $failed }

journal.cli.journal.indexer.receipt.light.stopped = lần quét cuối: quét nhanh lúc { $time } đã dừng: { $error }

journal.cli.journal.indexer.rel.absolute = { $rel } phải tương đối theo nhật ký ({ $rel }ative)

journal.cli.journal.indexer.rel.backslash = { $rel } phải dùng dấu phân cách { $posix }

journal.cli.journal.indexer.rel.empty = { $rel } không được để trống

journal.cli.journal.indexer.rel.invalidcomponent = { $rel } không được chứa thành phần rỗng, { $current_component } hoặc { $parent_component }

journal.cli.journal.indexer.rel.trash = { $rel } không được trỏ vào thùng rác

journal.cli.journal.indexer.scan.calendar.invites = chưa liên kết lời mời lịch: { $error }

journal.cli.journal.indexer.scan.connections = không có kết nối mới nào được thêm trong lần quét lại này. chạy { $rebuild_command } để cập nhật ngay các kết nối đang chờ.

journal.cli.journal.indexer.scan.connections.failed = chưa kiểm tra kết nối theo thay đổi thực thể: { $error }

journal.cli.journal.indexer.scan.deferred = một lượt quét tìm kiếm toàn bộ đang xử lý các thay đổi này nên lượt kiểm tra này để lại cho lượt đó. chạy { $status_command } để xem chi tiết.

journal.cli.journal.indexer.scan.edge.skip = bỏ qua trích xuất cạnh cho { $rel }: { $error }

journal.cli.journal.indexer.scan.failed = { $indexed ->
    *[other] đã lập chỉ mục { $indexed } tệp, đã gỡ { $removed }, đã bỏ qua { $skipped }, thất bại { $failed }
}

journal.cli.journal.indexer.scan.failure = { $failed ->
    *[other] { $command }: không lập chỉ mục được { $failed } mục cập nhật; xem cảnh báo ở trên
}

journal.cli.journal.indexer.scan.invalid.segment = bỏ qua trích xuất cạnh cho { $rel }: khóa đoạn không hợp lệ { $segment }

journal.cli.journal.indexer.scan.mtime = không đọc được mtime cho { $rel }: { $error }

journal.cli.journal.indexer.scan.retained = { $count ->
    *[other] lượt quét nhanh giữ lại { $count } hàng đã cũ cho ngày { $day }: không tìm thấy tệp nào cho ngày đó; chạy lại với { $full_flag } để gỡ
}

journal.cli.journal.indexer.scan.summary = { $indexed ->
    *[other] đã lập chỉ mục { $indexed } tệp, đã gỡ { $removed }, đã bỏ qua { $skipped }
}

journal.cli.journal.indexer.speaker.duplicate = cạnh người nói trong bản chép lời trùng { $field } { $sentence } cho { $composite_id }

journal.cli.journal.indexer.speaker.missing = thiếu cạnh người nói trong bản chép lời cho { $composite_id }

journal.cli.journal.indexer.speaker.unresolved = chưa phân giải được cạnh người nói trong bản chép lời cho { $composite_id }

journal.cli.journal.indexer.status.check = lần kiểm tra tìm kiếm cuối: lúc { $time }, đã lập chỉ mục { $indexed }, đã gỡ { $removed }

journal.cli.journal.indexer.status.check.absent = lần kiểm tra tìm kiếm cuối: chưa có ghi nhận

journal.cli.journal.indexer.status.check.overdue = lần kiểm tra tìm kiếm cuối: quá hạn, đã chạy từ lúc đó nhưng chưa xong

journal.cli.journal.indexer.status.failure = lỗi: { $reason }

journal.cli.journal.indexer.status.health = trạng thái: { $state } ({ $description })

journal.cli.journal.indexer.status.queued = đang xếp hàng: { $queued }

journal.cli.journal.indexer.status.removals = mục gỡ còn chờ: { $removals }

journal.cli.journal.indexer.status.wait.days = mục xếp hàng lâu nhất: đã chờ { $days } ngày { $hours } giờ

journal.cli.journal.indexer.status.wait.hours = mục xếp hàng lâu nhất: đã chờ { $hours } giờ { $minutes } phút

journal.cli.journal.indexer.status.wait.minutes = mục xếp hàng lâu nhất: đã chờ { $minutes } phút

journal.cli.journal.indexer.status.wait.seconds = mục xếp hàng lâu nhất: đã chờ { $seconds } giây

journal.cli.journal.indexer.store.admission = không cho phép trình ghi chỉ mục chạy cho { $operation }: { $cause }

journal.cli.journal.indexer.store.busy = trình ghi chỉ mục đang bận cho { $operation }: { $cause }

journal.cli.journal.indexer.store.encoding = đường dẫn không phải { $encoding } hợp lệ: { $path }

journal.cli.journal.indexer.store.generation = chỉ mục tìm kiếm được ghi bởi phiên bản { $brand } mới hơn (phiên bản định dạng chỉ mục { $found }; phiên bản này đọc tối đa { $known }), nên phiên bản này giữ nguyên

journal.cli.journal.indexer.store.lookup.cause = { $lookup_command }: { $cause }

journal.cli.journal.indexer.store.missing = không tìm thấy tệp: { $path }

journal.cli.journal.indexer.store.original = không kiểm tra được bản gốc ký ức tại { $path }; giữ lại chỉ mục đệm; thử lại khi nguồn đọc được: { $detail }

journal.cli.journal.indexer.store.outside = tệp nằm ngoài thư mục nhật ký: { $path }

journal.cli.journal.indexer.stream.json = lỗi { $syntax } tệp đánh dấu luồng dữ liệu cho { $path }: { $error }

journal.cli.journal.indexer.stream.path = lỗi đường dẫn tệp đánh dấu luồng dữ liệu cho { $rel_segment }: { $error }

journal.cli.journal.indexer.stream.read = không đọc được tệp đánh dấu luồng dữ liệu cho { $path }: { $error }

journal.cli.journal.indexer.warning = cảnh báo: { $warning }

journal.cli.journal.init.already.done = nhật ký của bạn đã được thiết lập. chạy { $cmd } để kiểm tra.

journal.cli.journal.init.cancelled = đã hủy thiết lập.

journal.cli.journal.init.error.request = yêu cầu thiết lập không thực hiện được: { $message }

journal.cli.journal.init.error.utf8 = đối số truyền cho { $cmd } phải là UTF-8 hợp lệ.

journal.cli.journal.init.finalized = đã hoàn tất thiết lập ban đầu.

journal.cli.journal.init.help = cách dùng: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }thiết lập nhật ký mới từ terminal mà không cần mở trình duyệt.{ $line_break }{ $line_break }lệnh con:{ $line_break }  { $sub_status }    hiện tiến độ thiết lập và dấu nhận biết hiện tại{ $line_break }  { $sub_mark }      hiện hoặc tạo lại đề xuất dấu nhận biết{ $line_break }  { $sub_lock }      khóa vĩnh viễn dấu nhận biết đã đề xuất{ $line_break }  { $sub_thinking }  lưu lựa chọn suy nghĩ ({ $choices }){ $line_break }  { $sub_finalize }  hoàn tất thiết lập (không bắt buộc { $flag_tz }){ $line_break }{ $line_break }lựa chọn suy nghĩ:{ $line_break }  { $tok_local }         chạy mô hình trên máy tính này{ $line_break }  { $tok_byo }           dùng mô hình của riêng bạn{ $line_break }  { $tok_conf }  dùng xử lý bảo mật{ $line_break }  { $tok_later }         chọn sau{ $line_break }{ $line_break }tùy chọn:{ $line_break }  { $flag_accept }      khóa đề xuất dấu nhận biết hiện tại hoặc vừa tạo{ $line_break }  { $flag_prop }  khóa một mã đề xuất cụ thể{ $line_break }  { $flag_think }     chọn suy nghĩ ({ $choices }){ $line_break }  { $flag_tz }     đặt tên múi giờ IANA{ $line_break }  { $flag_json }             in đầu ra máy đọc được

journal.cli.journal.init.help.v2 = cách dùng: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }thiết lập nhật ký mới từ terminal mà không cần mở trình duyệt.{ $line_break }{ $line_break }lệnh con:{ $line_break }  { $sub_status }    hiện tiến độ thiết lập, tên và dấu nhận biết hiện tại{ $line_break }  { $sub_name }      lưu tên nhật ký dùng để gọi bạn{ $line_break }  { $sub_mark }      hiện hoặc tạo lại đề xuất dấu nhận biết{ $line_break }  { $sub_lock }      khóa vĩnh viễn dấu nhận biết đã đề xuất{ $line_break }  { $sub_thinking }  lưu lựa chọn suy nghĩ ({ $choices }){ $line_break }  { $sub_finalize }  hoàn tất thiết lập (không bắt buộc { $flag_name }, { $flag_tz }){ $line_break }{ $line_break }lựa chọn suy nghĩ:{ $line_break }  { $tok_local }         chạy mô hình trên máy tính này{ $line_break }  { $tok_byo }           dùng mô hình của riêng bạn{ $line_break }  { $tok_conf }  dùng xử lý bảo mật{ $line_break }  { $tok_later }         chọn sau{ $line_break }{ $line_break }tùy chọn:{ $line_break }  { $flag_name }          đặt tên nhật ký dùng để gọi bạn{ $line_break }  { $flag_accept }      khóa đề xuất dấu nhận biết hiện tại hoặc vừa tạo{ $line_break }  { $flag_prop }  khóa một mã đề xuất cụ thể{ $line_break }  { $flag_think }     chọn suy nghĩ ({ $choices }){ $line_break }  { $flag_tz }     đặt tên múi giờ IANA{ $line_break }  { $flag_json }             in đầu ra máy đọc được

journal.cli.journal.init.mark.already.locked = dấu nhận biết của nhật ký đã khóa và không tạo lại được.

journal.cli.journal.init.mark.conflict = đề xuất dấu nhận biết đó không còn là bản mới nhất. chạy { $cmd } để xem mã đề xuất hiện tại.

journal.cli.journal.init.mark.locked = đã khóa dấu nhận biết: { $mark }

journal.cli.journal.init.mark.locked.mismatch = dấu nhận biết của nhật ký đã khóa với mã khác ({ $current }).

journal.cli.journal.init.name.error.invalid = nhập tên của bạn dưới dạng văn bản thuần.

journal.cli.journal.init.name.error.path = nhập tên, không nhập đường dẫn tệp.

journal.cli.journal.init.name.error.placeholder = nhập tên bạn thường dùng, đừng nhập nhãn chung. nhật ký dùng tên này để phân biệt bạn với người khác.

journal.cli.journal.init.name.error.required = nhập tên bạn muốn nhật ký dùng.

journal.cli.journal.init.name.saved = đã lưu tên: { $name }

journal.cli.journal.init.noninteractive.mark = dấu nhận biết của nhật ký chưa được khóa. truyền { $flag_a } hoặc { $flag_b }, hoặc chạy { $cmd } trước.

journal.cli.journal.init.noninteractive.name = chưa xác nhận tên nào. truyền { $flag } hoặc chạy { $cmd } trước.

journal.cli.journal.init.noninteractive.thinking = chưa lưu tùy chọn suy nghĩ nào. truyền { $flag }.

journal.cli.journal.init.partial.mark.locked = lưu ý: dấu nhận biết của nhật ký đã bị khóa vĩnh viễn ({ $mark }).

journal.cli.journal.init.prompt.mark = khóa dấu nhận biết này, tạo dấu mới hay thoát? { $keys }:

journal.cli.journal.init.prompt.mark.invalid = nhập { $lock } để khóa, { $regen } để tạo lại hoặc { $quit } để thoát.

journal.cli.journal.init.prompt.name.default = tên của bạn [{ $default }] (nhấn Enter để giữ):

journal.cli.journal.init.prompt.name.required = tên của bạn (tên hoặc tên thường gọi):

journal.cli.journal.init.prompt.thinking = chọn suy nghĩ ({ $tok_local }, { $tok_byo }, { $tok_conf }, { $tok_later }):

journal.cli.journal.init.prompt.timezone = múi giờ (tên IANA, nhấn Enter để giữ hiện tại):

journal.cli.journal.init.recovery.paused = nhật ký của bạn đang tạm dừng để khôi phục. chạy { $cmd } để kiểm tra.

journal.cli.journal.init.status.done = thiết lập: đã hoàn tất

journal.cli.journal.init.status.mark.locked = dấu nhận biết (đã khóa): { $mark }

journal.cli.journal.init.status.mark.proposed = dấu nhận biết (đề xuất): { $mark }

journal.cli.journal.init.status.mark.unavailable = dấu nhận biết: hiện không có sẵn

journal.cli.journal.init.status.mark.uncommitted = dấu nhận biết: chưa thiết lập

journal.cli.journal.init.status.name.confirmed = tên: { $name }

journal.cli.journal.init.status.name.suggested = tên: chưa xác nhận (đề xuất: { $name })

journal.cli.journal.init.status.name.unset = tên: chưa đặt

journal.cli.journal.init.status.pending = thiết lập: chưa hoàn tất

journal.cli.journal.init.status.proposal = mã đề xuất: { $id }

journal.cli.journal.init.status.recovery = thiết lập: đang tạm dừng để khôi phục ({ $state })

journal.cli.journal.init.status.thinking.saved = suy nghĩ: { $choice }

journal.cli.journal.init.status.thinking.unset = suy nghĩ: chưa chọn

journal.cli.journal.init.thinking.download.failed = đã lưu lựa chọn suy nghĩ { $local }, nhưng không bắt đầu tải xuống mô hình được: { $detail }

journal.cli.journal.init.thinking.label.byo = mô hình của riêng bạn

journal.cli.journal.init.thinking.label.confidential = xử lý bảo mật

journal.cli.journal.init.thinking.local.unavailable = máy tính này không chạy được suy nghĩ trên máy. hãy chọn một trong: { $tok_byo } (mô hình của riêng bạn), { $tok_conf } (xử lý bảo mật) hoặc { $tok_later }.

journal.cli.journal.init.thinking.saved = đã lưu lựa chọn suy nghĩ: { $choice }

journal.cli.journal.init.usage.flags.conflict = chọn { $flag_a } hoặc { $flag_b }, không chọn cả hai.

journal.cli.journal.init.usage.invalid.thinking = tùy chọn suy nghĩ không rõ '{ $choice }'. các tùy chọn hợp lệ: { $tok_local }, { $tok_byo } (mô hình của riêng bạn), { $tok_conf } (xử lý bảo mật) hoặc { $tok_later }.

journal.cli.journal.init.usage.missing.name = truyền tên sau { $cmd } (ví dụ: { $example }).

journal.cli.journal.init.usage.missing.proposal = truyền mã đề xuất từ { $cmd }.

journal.cli.journal.init.usage.missing.thinking = chọn một tùy chọn suy nghĩ: { $tok_local }, { $tok_byo } (mô hình của riêng bạn), { $tok_conf } (xử lý bảo mật) hoặc { $tok_later }.

journal.cli.journal.init.usage.missing.value = thiếu giá trị cho { $flag }.

journal.cli.journal.init.usage.unknown = tùy chọn hoặc đối số không rõ cho { $cmd }: { $arg }

journal.cli.journal.local.directory = không phải thư mục thật: { $path }

journal.cli.journal.local.failure = { $invocation } { $token }: { $message }

journal.cli.journal.local.resolution.config = không phân giải được nhật ký: không giải mã được cấu hình

journal.cli.journal.local.resolution.home = không phân giải được nhật ký: không có thư mục chính

journal.cli.journal.local.unknown = thao tác cục bộ không rõ

journal.cli.journal.lock.argument = đối số ngoài dự kiến

journal.cli.journal.lock.failed = không gỡ được mã PIN trang tổng quan. thử lại.

journal.cli.journal.lock.help = Cách dùng: { $syntax }{ $line_break }{ $line_break }gỡ mã PIN trang tổng quan của nhật ký này.

journal.cli.journal.lock.off = mã PIN trang tổng quan đang tắt.

journal.cli.journal.notify.error.facet = { $invocation }: lỗi: không còn hỗ trợ { $option }. hãy đặt lựa chọn khía cạnh trong { $action_flag }; ví dụ { $action_flag } { $example }.

journal.cli.journal.notify.error.integer = { $invocation }: lỗi: đối số { $auto_dismiss_flag }: giá trị số nguyên không hợp lệ: '{ $value }'

journal.cli.journal.notify.error.message = { $invocation }: lỗi: thiếu các đối số bắt buộc: { $positional }

journal.cli.journal.notify.error.unknown = { $invocation }: lỗi: đối số không nhận diện được: { $token }

journal.cli.journal.notify.error.value = { $invocation }: lỗi: đối số { $option }: cần một đối số

journal.cli.journal.notify.failed = không gửi được thông báo ({ $channel } có đang chạy không?)

journal.cli.journal.notify.help = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                  { $message_options }{ $line_break }{ $line_break }gửi thông báo qua { $channel }{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $positional }văn bản tin nhắn thông báo{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $indent_2 }{ $title_option }{ $gap_9 }tiêu đề thông báo{ $line_break }{ $indent_2 }{ $icon_option }{ $gap_11 }tên biểu tượng { $icon_set } (mặc định: { $mailbox }){ $line_break }{ $indent_2 }{ $event_option }{ $gap_9 }tên sự kiện (mặc định: { $default_show }{ $line_break }{ $indent_2 }{ $action_option }{ $gap_7 }đường dẫn URL mở khi nhấp{ $line_break }{ $indent_2 }{ $app_option }{ $gap_13 }tên ứng dụng nguồn{ $line_break }{ $indent_2 }{ $badge_option }{ $gap_9 }văn bản hoặc số huy hiệu{ $line_break }{ $syntax_continuation_18 }{ $line_break }                        tự biến mất sau N mili giây{ $line_break }{ $indent_2 }{ $no_dismiss_option }{ $gap_10 }giữ thông báo không cho bỏ qua{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }bật đầu ra chi tiết{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }bật log gỡ lỗi

journal.cli.journal.notify.sent = đã gửi thông báo

journal.cli.journal.notify.utf8 = không gửi được thông báo gốc: đối số của người chủ không phải UTF-8 hợp lệ

journal.cli.journal.process.admission = không cho phép tiến trình nhật ký chạy: { $detail }

journal.cli.journal.process.body = không khởi chạy được tiến trình nhật ký gốc: không có phần thân gốc cho { $token }

journal.cli.journal.process.launch = không khởi chạy được tiến trình nhật ký gốc: { $error }

journal.cli.journal.recovery.error.creds.field = trường '{ $field }' trong tệp thông tin xác thực bộ lưu trữ bị thiếu hoặc không hợp lệ.

journal.cli.journal.recovery.error.creds.json = không đọc được tệp thông tin xác thực bộ lưu trữ dưới dạng đối tượng { $json }.

journal.cli.journal.recovery.error.creds.read = không đọc được tệp thông tin xác thực bộ lưu trữ ({ $reason }).

journal.cli.journal.recovery.error.key.cancelled = đã hủy nhập khóa khôi phục.

journal.cli.journal.recovery.error.key.empty = khóa khôi phục không được để trống.

journal.cli.journal.recovery.error.key.large = đầu vào khóa khôi phục quá lớn.

journal.cli.journal.recovery.error.key.read = không đọc được khóa khôi phục ({ $reason }).

journal.cli.journal.recovery.error.key.tty = không có terminal tương tác để nhập ẩn khóa khôi phục. truyền { $flag_a } hoặc { $flag_b }.

journal.cli.journal.recovery.error.request = yêu cầu khôi phục không thực hiện được: { $message }

journal.cli.journal.recovery.error.utf8 = đối số truyền cho { $cmd } phải là UTF-8 hợp lệ.

journal.cli.journal.recovery.help = cách dùng: { $cmd }{ $line_break }{ $line_break }kiểm tra, thử lại hoặc dừng lượt khôi phục nhật ký đang tạm dừng trên máy tính này mà không cần thiết bị đã ghép nối.{ $line_break }{ $line_break }lệnh con:{ $line_break }  { $sub_status }  cho biết nhật ký có đang tạm dừng để khôi phục không{ $line_break }  { $sub_retry }   thử lại lượt khôi phục đang chờ{ $line_break }  { $sub_stop }    dừng lượt khôi phục đang chạy{ $line_break }{ $line_break }tùy chọn thử lại:{ $line_break }  { $flag_file }     đọc khóa khôi phục từ tệp{ $line_break }  { $flag_stdin }           đọc khóa khôi phục từ đầu vào chuẩn{ $line_break }  { $flag_snap }              xác minh mã bản chụp dự kiến{ $line_break }  { $flag_sub }          xác minh cây con dự kiến{ $line_break }  { $flag_byo }  đọc thông tin xác thực bộ lưu trữ của riêng bạn từ tệp{ $line_break }  { $flag_broker }       xác nhận URL trang quản lý dịch vụ để làm mới thông tin xác thực sao lưu đã lưu{ $line_break }  { $flag_json }                         in đầu ra máy đọc được

journal.cli.journal.recovery.not.paused = nhật ký của bạn không tạm dừng để khôi phục.

journal.cli.journal.recovery.retry.accepted = đã hoàn tất khôi phục.

journal.cli.journal.recovery.retry.prompt = khóa khôi phục:

journal.cli.journal.recovery.retry.storage.needed = lượt khôi phục này sao chép từ bộ lưu trữ của riêng bạn, và nhật ký không có thông tin xác thực bộ lưu trữ. hãy mở nhật ký trong trình duyệt để nhập, hoặc đặt thông tin lưu trữ ban đầu vào tệp JSON có `repository`, `backend` và `credentials`, rồi chạy lại với `--byo-credentials-file` và đường dẫn tệp.

journal.cli.journal.recovery.status.active.no = đang thực hiện: không

journal.cli.journal.recovery.status.active.unknown = đang thực hiện: không rõ

journal.cli.journal.recovery.status.active.yes = đang thực hiện: có

journal.cli.journal.recovery.status.snapshot = bản chụp: { $snapshot }

journal.cli.journal.recovery.status.source.byo = nguồn: bộ lưu trữ của riêng bạn ({ $backend }, { $repository })

journal.cli.journal.recovery.status.source.hosted = nguồn: sao lưu được mã hóa (do { $company } vận hành)

journal.cli.journal.recovery.status.state = khôi phục: { $state }

journal.cli.journal.recovery.status.subtree = cây con: { $subtree }

journal.cli.journal.recovery.stop.done = đã dừng khôi phục.

journal.cli.journal.recovery.usage.key.argv = truyền khóa khôi phục bằng { $flag_a }, { $flag_b } hoặc nhập ẩn khi được hỏi, thay vì trên dòng lệnh.

journal.cli.journal.recovery.usage.key.conflict = chọn { $flag_a } hoặc { $flag_b }, không chọn cả hai.

journal.cli.journal.recovery.usage.missing.value = thiếu giá trị cho { $flag }.

journal.cli.journal.recovery.usage.unknown = tùy chọn hoặc đối số không rõ cho { $cmd }: { $arg }

journal.cli.journal.resolution.config = không phân giải được nhật ký gốc: không giải mã được cấu hình

journal.cli.journal.resolution.home = không phân giải được nhật ký gốc: không có thư mục chính

journal.cli.journal.root.inspect = không phân giải được thư mục gốc dự án của nhật ký: không kiểm tra được tệp chạy hiện tại: { $error }

journal.cli.journal.root.package = không phân giải được thư mục gốc dự án của nhật ký: không tìm thấy bản mã nguồn hoặc gói { $product } đã cài từ { $path }

journal.cli.oauth.callback.failure = đăng nhập không hoàn tất. quay lại nhật ký và thử lại

journal.cli.oauth.callback.success = đã đăng nhập. bạn có thể đóng tab này và quay lại nhật ký

journal.cli.oauth.oura.callback.allowed = bạn đã cho phép tại Oura. bạn có thể đóng tab này; terminal sẽ báo khi đã kết nối.

journal.cli.oauth.oura.callback.declined = chưa kết nối Oura. bạn có thể đóng tab này.

journal.cli.oauth.oura.callback.rejected = yêu cầu cấp quyền Oura bị từ chối.

journal.cli.path.create = không tạo được thư mục nhật ký ({ $source }): { $path }: { $error }

journal.cli.path.home = journal-path không chạy được: không xác định được thư mục chính

journal.cli.path.utf8 = journal-path không chạy được: cấu hình không phải { $encoding } hợp lệ

journal.cli.social.failed = không hoàn tất được: { $detail }

journal.cli.social.follow.done = đang theo dõi không gian { $sharer } chia sẻ với bạn.

journal.cli.social.receive.added = { $activity_quantity ->
    *[other] { $sharer } đã chia sẻ { $activities } hoạt động mới với bạn.
}

journal.cli.social.receive.failed = không đọc được không gian { $sharer } chia sẻ với bạn: { $detail }

journal.cli.social.receive.none = chưa có gì mới từ { $sharer }.

journal.cli.social.receive.nothing = bạn chưa theo dõi không gian nào.

journal.cli.social.receive.removed = { $activity_quantity ->
    *[other] { $sharer } đã ngừng chia sẻ { $activities } hoạt động, nên hoạt động đó không còn trong nhật ký của bạn.
}

journal.cli.social.receive.updated = { $activity_quantity ->
    *[other] { $sharer } đã cập nhật { $activities } hoạt động đã chia sẻ với bạn.
}

journal.cli.social.resolve.done = { $account } là { $did }, do { $host } lưu trữ.

journal.cli.social.share.done = đã chia sẻ "{ $title }". gửi địa chỉ không gian này cho những ai bạn đã chia sẻ cùng, để nhật ký của họ theo dõi:{ $line_break }{ $space }

journal.cli.social.signed.out = bạn chưa đăng nhập. hãy bắt đầu với { $sign_in }

journal.cli.social.signin.declined = đã từ chối đăng nhập nên không có gì thay đổi.

journal.cli.social.signin.done = đã đăng nhập bằng { $account }.

journal.cli.social.signin.expired = chưa đăng nhập xong kịp hạn. chạy lại để bắt đầu lại.

journal.cli.social.signin.open = để đăng nhập, mở địa chỉ này trên trình duyệt:{ $line_break }{ $address }

journal.cli.social.status.account = đã đăng nhập bằng { $account } trên { $host }.

journal.cli.social.status.memories = { $memory_quantity ->
    *[other] đang giữ { $memories } hoạt động được chia sẻ với bạn.
}

journal.cli.social.status.shares = { $share_quantity ->
    *[other] đang chia sẻ { $shares } hoạt động.
}

journal.cli.social.status.spaces = { $space_quantity ->
    *[other] đang theo dõi { $spaces } không gian.
}

journal.cli.social.sync.current = mọi hoạt động được chia sẻ đã là bản mới nhất.

journal.cli.social.sync.removed = { $activity_quantity ->
    *[other] đã gỡ { $activities } hoạt động được chia sẻ không còn trong nhật ký của bạn.
}

journal.cli.social.sync.updated = { $activity_quantity ->
    *[other] đã cập nhật { $activities } hoạt động được chia sẻ.
}

journal.cli.social.unshare.done = đã ngừng chia sẻ hoạt động đó, và hoạt động đó không còn trong bất kỳ không gian nào bạn từng chia sẻ vào.

journal.cli.social.unshare.unknown = hoạt động đó chưa được chia sẻ.

journal.cli.social.usage = cách dùng: { $syntax }{ $line_break }{ $line_break }chia sẻ một hoạt động trong nhật ký với những người bạn chọn, qua một không gian trên tài khoản Atmosphere của riêng bạn, và theo dõi không gian người khác chia sẻ với bạn. nhật ký giữ phần họ chia sẻ tách biệt với ký ức của riêng bạn.

journal.cli.stats.arguments = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: đối số không nhận diện được: { $argument }

journal.cli.stats.cause.facet = lỗi kho khía cạnh: { $detail }

journal.cli.stats.cause.invalid.day = ngày không hợp lệ { $day }; cần ngày theo lịch dạng { $date_format }

journal.cli.stats.cause.io = không truy cập được { $path }: { $detail }

journal.cli.stats.cause.path = lỗi đường dẫn nhật ký: { $detail }

journal.cli.stats.cause.read = lỗi đọc nhật ký: { $detail }

journal.cli.stats.cause.schema = số liệu thống kê không qua được kiểm tra hợp lệ: { $schema } là { $actual }, cần { $expected }

journal.cli.stats.cause.timestamp = số liệu thống kê không qua được kiểm tra hợp lệ: { $timestamp } không được để trống

journal.cli.stats.cause.validation = số liệu thống kê không qua được kiểm tra hợp lệ: { $detail }

journal.cli.stats.cause.write = lỗi khi nhật ký ghi trong một bước: { $detail }

journal.cli.stats.configuration = lỗi tải cấu hình hàng ngày của nhật ký: { $error }

journal.cli.stats.day.cache = không lưu được bộ nhớ đệm ngày { $day }: { $error }

journal.cli.stats.enumerate = lỗi liệt kê các ngày trong nhật ký: { $error }

journal.cli.stats.help = cách dùng: { $syntax }{ $line_break }{ $line_break }quét nhật ký { $brand } và tạo số liệu thống kê{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $indent_2 }{ $no_cache_option }{ $gap_5 }tắt bộ nhớ đệm theo ngày (buộc quét lại mọi ngày){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }bật đầu ra chi tiết{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }bật log gỡ lỗi

journal.cli.stats.overrides = không kiểm tra hợp lệ được số liệu thống kê: không đọc được bản ghi đè mô-đun xử lý từ { $path }

journal.cli.stats.publication.durable = đã đặt vào vị trí; chưa chắc đã ghi bền: { $source }

journal.cli.stats.publication.observed = đã đặt vào vị trí; chưa chắc đã ghi nhận: { $source }

journal.cli.stats.roots = journal-stats không chạy được: { $error }

journal.cli.stats.saved = đã lưu số liệu thống kê vào { $path }

journal.cli.stats.tokens.directory = không đọc được thư mục token: { $path }

journal.cli.stats.tokens.json = token { $json_format } không hợp lệ trong { $path }: { $error }

journal.cli.stats.tokens.load = không tải được bộ nhớ đệm token cho { $path }: { $error }

journal.cli.stats.tokens.read = không đọc được token: { $path }: { $error }

journal.cli.stats.tokens.save = không lưu được bộ nhớ đệm token cho { $path }: { $error }

journal.cli.stats.validate = lỗi kiểm tra hợp lệ { $filename }: { $error }

journal.cli.stats.write = lỗi ghi { $filename }: { $error }

journal.cli.stats.written = { $days ->
    *[other] đã ghi số liệu thống kê cho { $days } ngày vào { $path }
}

journal.cli.transcribe.audio.directory = tệp âm thanh phải nằm trong thư mục đoạn ({ $pattern }), nhưng thư mục cha là: { $parent }

journal.cli.transcribe.audio.format = định dạng âm thanh không được hỗ trợ: { $extension }. định dạng hỗ trợ: { $formats }

journal.cli.transcribe.audio.missing = không tìm thấy tệp âm thanh.{ $line_break }  đã thử đường dẫn tuyệt đối:    { $absolute }{ $line_break }  đã thử đường dẫn theo nhật ký: { $relative }

journal.cli.transcribe.backend.choice = đối số { $backend_flag }: lựa chọn không hợp lệ: '{ $backend }' (chọn từ { $choices })

journal.cli.transcribe.backend.duplicate = đối số { $backend_flag }: chỉ được chỉ định một lần

journal.cli.transcribe.batch.day = { $count ->
    *[other] { $verb }: không đọc được { $count } ngày
}

journal.cli.transcribe.batch.day.record = { $verb }: không đọc được { $count } ngày

journal.cli.transcribe.batch.failed = chép lời: { $failed } lỗi

journal.cli.transcribe.claim.input.cancelled = đã hủy xác minh đầu vào xử lý

journal.cli.transcribe.claim.input.changed.commit = đầu vào xử lý đã thay đổi trước khi đặt vào vị trí

journal.cli.transcribe.claim.input.changed.open = đầu vào xử lý đã thay đổi khi đang mở

journal.cli.transcribe.claim.input.changed.read = đầu vào xử lý đã thay đổi khi đang đọc

journal.cli.transcribe.claim.input.no.attempt = đầu vào chưa có lần thử đầu ra nào

journal.cli.transcribe.claim.input.not.file = đầu vào xử lý không phải tệp thường

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] mục khóa lưu trên đĩa phải là tệp thường, nhưng lại là thư mục: { $path }
    [symlink] mục khóa lưu trên đĩa phải là tệp thường, nhưng lại là liên kết tượng trưng: { $path }
    [fifo] mục khóa lưu trên đĩa phải là tệp thường, nhưng lại là pipe có tên: { $path }
    [socket] mục khóa lưu trên đĩa phải là tệp thường, nhưng lại là socket: { $path }
    [reparse_point] mục khóa lưu trên đĩa phải là tệp thường, nhưng lại là điểm phân tích lại (reparse point): { $path }
   *[other] mục khóa lưu trên đĩa không phải tệp thường: { $path }
}

journal.cli.transcribe.claim.lock.invalid = mục khóa lưu trên đĩa không hợp lệ: { $name }

journal.cli.transcribe.claim.lock.missing = thiếu thư mục cha của khóa lưu trên đĩa: { $path }

journal.cli.transcribe.claim.lock.mode = mục khóa lưu trên đĩa có quyền { $mode }, cần 600: { $path }

journal.cli.transcribe.claim.lock.namespace = mục khóa lưu trên đĩa đã thay đổi khi lấy khóa: { $path }

journal.cli.transcribe.claim.lock.parent.changed = thư mục cha của khóa lưu trên đĩa đã thay đổi khi lấy khóa: { $path }

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] thư mục cha của khóa lưu trên đĩa phải là thư mục, nhưng lại là tệp thường: { $path }
    [symlink] thư mục cha của khóa lưu trên đĩa phải là thư mục, nhưng lại là liên kết tượng trưng: { $path }
    [fifo] thư mục cha của khóa lưu trên đĩa phải là thư mục, nhưng lại là pipe có tên: { $path }
    [socket] thư mục cha của khóa lưu trên đĩa phải là thư mục, nhưng lại là socket: { $path }
    [reparse_point] thư mục cha của khóa lưu trên đĩa phải là thư mục, nhưng lại là điểm phân tích lại (reparse point): { $path }
   *[other] thư mục cha của khóa lưu trên đĩa không phải thư mục: { $path }
}

journal.cli.transcribe.claim.parent.missing = thiếu thư mục cha

journal.cli.transcribe.claim.root.absent = thư mục gốc của nhật ký không tồn tại

journal.cli.transcribe.claim.root.absolute = thư mục gốc của nhật ký phải là đường dẫn tuyệt đối

journal.cli.transcribe.claim.root.ancestor = thư mục gốc chuẩn của nhật ký có cấp cha không phải UTF-8

journal.cli.transcribe.claim.root.canonical.absolute = thư mục gốc chuẩn của nhật ký không phải đường dẫn tuyệt đối

journal.cli.transcribe.claim.root.changed = nguồn nhật ký đã thay đổi khi lấy khóa

journal.cli.transcribe.claim.root.component = thư mục gốc chuẩn của nhật ký không có thành phần cuối

journal.cli.transcribe.claim.root.directory = thư mục gốc của nhật ký không phải thư mục

journal.cli.transcribe.claim.root.invalid = thư mục gốc của nhật ký không hợp lệ { $path }: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = thư mục gốc của nhật ký không được hỗ trợ { $path }: { $detail }

journal.cli.transcribe.claim.segment.not.covered = đoạn không nằm trong phạm vi các lần thử đầu ra này

journal.cli.transcribe.claim.target.name = thiếu tên đích của khóa

journal.cli.transcribe.config.backend = { $key } không hợp lệ trong cấu hình nhật ký; chọn một trong: { $backends }

journal.cli.transcribe.error.asset.absent = không tìm thấy tài nguyên mô hình không rỗng { $asset }; đã tìm trong { $paths }

journal.cli.transcribe.error.asset.digest = tài nguyên mô hình { $asset } tại { $path } có { $code_sha256 } là { $actual }, cần { $expected }

journal.cli.transcribe.error.asset.executable = không xác định được tệp chạy hiện tại: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } không cung cấp tài nguyên mô hình không rỗng { $asset }

journal.cli.transcribe.error.audio.budget = vượt quá hạn mức mẫu giải mã { $limit } cho { $path }

journal.cli.transcribe.error.audio.corrupt = đầu vào âm thanh bị hỏng { $path }: { $detail }

journal.cli.transcribe.error.audio.empty = đầu vào âm thanh rỗng: { $path }

journal.cli.transcribe.error.audio.ffmpeg = lỗi { $code_ffmpeg } cho { $path }: { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
    *[other] { $flushed ->
        *[other] bộ đổi tần số mẫu chưa hội tụ cho { $path } sau { $iterations } lượt (đã xả { $flushed } mẫu; còn trễ { $remaining } mẫu)
    }
}

journal.cli.transcribe.error.audio.io = lỗi { $code_i_o } cho { $path }: { $error }

journal.cli.transcribe.error.audio.sample.rate = tần số mẫu { $code_wav } không hợp lệ: { $rate }

journal.cli.transcribe.error.audio.samples = không giải mã được mẫu âm thanh nào từ { $path }

journal.cli.transcribe.error.audio.sidecar.create = không tạo được tệp đi kèm { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = không đồng bộ được tệp đi kèm { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.sidecar.write = không ghi được tệp đi kèm { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.stream = không có luồng âm thanh trong { $path }

journal.cli.transcribe.error.audio.wav.size = { $samples ->
    *[other] dữ liệu WAV quá lớn cho trường { $riff_u32 }: { $samples } mẫu
}

journal.cli.transcribe.error.backend.memory = không có backend { $code_stt } khả dụng (bộ nhớ trống: { $available }, mức tối thiểu trên máy: { $floor })

journal.cli.transcribe.error.backend.platform = backend { $code_stt } không có trên nền tảng máy chủ này: { $backend }

journal.cli.transcribe.error.cancelled = đã hủy chép lời tích hợp trước khi đặt vào vị trí

journal.cli.transcribe.error.claim = không giữ được quyền chép lời cho { $path }: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = đã tắt xử lý âm thanh bảo mật

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = luồng xử lý bảo mật chặn backend { $code_stt } { $backend }; âm thanh gốc phải ở lại trên máy này

journal.cli.transcribe.error.confidential.failure = chép lời xử lý bảo mật { $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = { $code_stt } từ xa trả về { $code_http } { $status }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = { $code_stt } từ xa trả về { $code_http } 401

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = không kiểm tra thử được việc cho phép chạy luồng xử lý bảo mật

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = kênh chứng thực phần cứng của luồng xử lý bảo mật chưa sẵn sàng

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = điểm cuối xử lý bảo mật chưa có thông tin xác thực

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = luồng xử lý bảo mật không có điểm cuối { $code_byo } bảo mật

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = luồng xử lý bảo mật không còn hoạt động

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = một mục từ bị trống

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = một mục từ thiếu khóa bắt buộc

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = một mục từ thiếu `end`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = một mục từ thiếu `start`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = một mục từ thiếu `word`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = một mục từ không phải đối tượng

journal.cli.transcribe.error.confidential.word.contract = phản hồi { $code_stt } từ xa vi phạm quy ước giao tiếp { $code_json } chi tiết: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = phản hồi không có mảng words

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = phản hồi có văn bản nhưng không có thời gian từng từ

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = phản hồi không phải đối tượng

journal.cli.transcribe.error.confidential.word.response.was.not.json = phản hồi không phải { $code_json }

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = từ `{ $key }` không phải số hữu hạn (tìm thấy { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = trình trợ giúp { $code_json } không phải đối tượng

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = phản hồi của trình trợ giúp có { $key } không hợp lệ

journal.cli.transcribe.error.coreml.helper.response.missing.key = phản hồi của trình trợ giúp thiếu { $key }

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = phản hồi của trình trợ giúp thiếu { $code_token_timings }

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = trình trợ giúp trả về bản chép lời nhưng không có thời gian từng token

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = thời gian từng token của trình trợ giúp thu gọn về rỗng

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = phiên bản { $code_json } của trình trợ giúp không phải đối tượng

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = phiên bản trong phản hồi của trình trợ giúp thiếu { $field }

journal.cli.transcribe.error.coreml.missing.stderr.pipe = thiếu pipe { $code_stderr }

journal.cli.transcribe.error.coreml.missing.stdout.pipe = thiếu pipe { $code_stdout }

journal.cli.transcribe.error.coreml.name.reader.panicked = trình đọc { $name } gặp panic

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = chưa cài mô hình { $code_parakeet } { $code_coreml }: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = trình trợ giúp { $code_parakeet } đã thoát với { $status }

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = thiếu trình trợ giúp { $code_parakeet }: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = trình trợ giúp { $code_parakeet } không phải tệp: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = trình trợ giúp { $code_parakeet } không thể chạy: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = trình trợ giúp { $code_parakeet } hết thời gian chờ

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = trình trợ giúp { $code_parakeet } hết thời gian chờ sau { $seconds } giây

journal.cli.transcribe.error.coreml.publication.busy = khóa đặt vào vị trí của { $code_parakeet } { $code_coreml } đang bận

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = thời gian từng token phải là đối tượng

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = thiết bị phải là một trong: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } chỉ được hỗ trợ trên linux và windows

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = trình trợ giúp { $code_parakeet } chưa sẵn sàng.

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = phản hồi có văn bản nhưng không có thời gian từng từ

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = thời gian từng từ chứa giá trị số không hợp lệ

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = văn bản của thời gian từng từ bị trống

journal.cli.transcribe.error.input.inspect = không kiểm tra được đầu vào { $path }: { $detail }

journal.cli.transcribe.error.orphan = không gỡ được tệp { $code_npz } không thuộc mục nào { $path }: { $detail }

journal.cli.transcribe.error.payload.parent = đích của bản chép lời không có thư mục cha

journal.cli.transcribe.error.process.admission = không cho phép khởi chạy được: { $reason }

journal.cli.transcribe.error.process.capability = khả năng của máy chủ không có sẵn: { $needed }

journal.cli.transcribe.error.process.command = không khởi chạy được lệnh trống

journal.cli.transcribe.error.process.confirm = không xác nhận được sau khi khởi chạy cho pid { $pid }: { $error }

journal.cli.transcribe.error.process.explicit = quyền quyết định này không ở trạng thái không chủ rõ ràng

journal.cli.transcribe.error.process.identity = không lấy được danh tính gắn với lúc khởi chạy cho pid { $pid }

journal.cli.transcribe.error.process.log = không chuẩn bị được log vận hành: { $error }

journal.cli.transcribe.error.process.output = không có đầu ra của tiến trình con

journal.cli.transcribe.error.process.spawn = không khởi chạy được tiến trình con: { $error }

journal.cli.transcribe.error.process.terminate = không dừng được tiến trình con: { $error }

journal.cli.transcribe.error.process.unowned.reason = lý do { $code_explicitlyunowned } không được để trống

journal.cli.transcribe.error.speaker.analysis = không phân tích được người nói: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = câu nói trong bản chép lời đầy đủ không có { $field } hợp lệ

journal.cli.transcribe.error.terminal.payload = không chuẩn bị được dữ liệu kết thúc: { $detail }

journal.cli.transcribe.error.terminal.payload.path = không chuẩn bị hoặc gỡ được dữ liệu kết thúc { $path }: { $detail }

journal.cli.transcribe.error.terminal.request = không tuần tự hóa được yêu cầu trình ghi kết thúc: { $detail }

journal.cli.transcribe.error.transcript.payload = không chuẩn bị được dữ liệu bản chép lời: { $detail }

journal.cli.transcribe.error.transcript.payload.path = không chuẩn bị hoặc gỡ được dữ liệu bản chép lời { $path }: { $detail }

journal.cli.transcribe.error.transcript.request = không tuần tự hóa được yêu cầu trình ghi bản chép lời: { $detail }

journal.cli.transcribe.error.vad.contract.exit = lỗi quy ước giao tiếp của trình trợ giúp { $code_vad } (mã thoát { $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = lỗi quy ước giao tiếp của trình trợ giúp { $code_vad } (mã thoát { $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = lỗi quy ước giao tiếp của trình trợ giúp { $code_vad } (không có mã thoát): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = lỗi quy ước giao tiếp của trình trợ giúp { $code_vad } (không có mã thoát): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = không tạo được thư mục đầu vào { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = không gỡ được thư mục đầu vào { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = không gỡ được thư mục đầu vào { $code_vad }: đầu vào vẫn đang dùng

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = không gửi được yêu cầu { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = không tuần tự hóa được yêu cầu { $code_vad }: { $error }

journal.cli.transcribe.error.vad.error.empty = phản hồi lỗi { $code_vad } rỗng

journal.cli.transcribe.error.vad.error.many = phản hồi lỗi { $code_vad } có nhiều hơn một dòng

journal.cli.transcribe.error.vad.error.utf8 = phản hồi lỗi { $code_vad } không phải { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.helper = trình trợ giúp { $code_vad } { $reason } (mã thoát { $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = không khởi chạy được trình trợ giúp { $code_vad } { $path }: { $detail }

journal.cli.transcribe.error.vad.response.empty = phản hồi { $code_vad } rỗng

journal.cli.transcribe.error.vad.response.many = phản hồi { $code_vad } có nhiều hơn một dòng

journal.cli.transcribe.error.vad.response.utf8 = phản hồi { $code_vad } không phải { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = phản hồi lỗi { $code_vad } thiếu lược đồ, lý do hoặc chi tiết

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = phản hồi lỗi { $code_vad } phải là đối tượng

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = phản hồi lỗi { $code_vad } vi phạm lược đồ

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = phản hồi lỗi { $code_vad } không phải { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = không có { $code_stdin } của trình trợ giúp { $code_vad }

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = trình trợ giúp { $code_vad } dừng mà không có mã thoát

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = phản hồi { $code_vad } có lược đồ không rõ

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = phản hồi { $code_vad } không có giá trị boolean { $code_has_speech }

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = phản hồi { $code_vad } không có { $field } khác rỗng

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = phản hồi { $code_vad } không có { $field } là số hữu hạn không âm

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = phản hồi { $code_vad } không có mảng speech

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = phản hồi { $code_vad } phải là đối tượng

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = phản hồi { $code_vad } không phải { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = mục speech của { $code_vad } kết thúc trước khi bắt đầu

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = mục speech của { $code_vad } không có chỉ số mẫu { $field } hợp lệ

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = mục speech của { $code_vad } phải là đối tượng

journal.cli.transcribe.error.vad.wait.failed = không chờ được trình trợ giúp { $code_vad }: { $detail }

journal.cli.transcribe.error.vad.write = không ghi được đầu vào { $code_vad }: { $detail }

journal.cli.transcribe.error.voice.wait = chép lời chỉ giữ giọng nói của bạn đang chờ: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = việc cho phép chạy trình trợ giúp có giới hạn không hoàn tất kịp hạn

journal.cli.transcribe.error.windows.blocked = { $detail }; việc dọn dẹp trình trợ giúp trước đó đang chặn cho phép chạy: { $blockers }

journal.cli.transcribe.error.windows.cancelled = đã hủy trình trợ giúp có giới hạn

journal.cli.transcribe.error.windows.cleanup = { $detail }; dọn dẹp chưa xong khi trả về: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }; dọn dẹp chưa xong khi trả về: { $cleanup }; việc dọn dẹp trình trợ giúp trước đó đang chặn cho phép chạy: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = việc cho phép dọn dẹp trình trợ giúp có giới hạn đang tranh chấp

journal.cli.transcribe.error.windows.cleanup.pending = việc dọn dẹp trình trợ giúp có giới hạn trước đó đang chặn cho phép chạy

journal.cli.transcribe.error.windows.current.directory.not.directory = thư mục hiện tại của trình trợ giúp có giới hạn không phải thư mục

journal.cli.transcribe.error.windows.current.directory.outside.package = thư mục hiện tại của trình trợ giúp có giới hạn nằm ngoài thư mục gốc gói

journal.cli.transcribe.error.windows.current.directory.unavailable = không chuẩn hóa được thư mục hiện tại của trình trợ giúp có giới hạn

journal.cli.transcribe.error.windows.deadline.exceeded = trình trợ giúp có giới hạn không hoàn tất kịp hạn

journal.cli.transcribe.error.windows.executable.not.file = tệp chạy của trình trợ giúp có giới hạn không phải tệp thường

journal.cli.transcribe.error.windows.executable.outside.package = tệp chạy của trình trợ giúp có giới hạn nằm ngoài thư mục gốc gói

journal.cli.transcribe.error.windows.executable.unavailable = không chuẩn hóa được tệp chạy của trình trợ giúp có giới hạn

journal.cli.transcribe.error.windows.input.limit.exceeded = đầu vào của trình trợ giúp có giới hạn vượt quá giới hạn byte đã khai báo

journal.cli.transcribe.error.windows.input.write.failed = trình ghi đầu vào của trình trợ giúp có giới hạn gặp lỗi

journal.cli.transcribe.error.windows.io.worker.start.failed = tiến trình xử lý { $code_i_o } của { $stream } cho trình trợ giúp có giới hạn không khởi động được

journal.cli.transcribe.error.windows.job.not.quiescent = khi trình trợ giúp có giới hạn hoàn tất, Job chưa ở trạng thái nghỉ hoàn toàn

journal.cli.transcribe.error.windows.launch.failed = trình trợ giúp có giới hạn gặp lỗi trước khi có danh tính tiến trình con thuộc sở hữu

journal.cli.transcribe.error.windows.launch.finalization.failed = không hoàn tất được khởi chạy gốc của hệ điều hành: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = môi trường của trình trợ giúp có giới hạn phải có { $code_systemroot } khác rỗng

journal.cli.transcribe.error.windows.output.limit.exceeded = đầu ra { $stream } của trình trợ giúp có giới hạn vượt quá giới hạn byte đã khai báo

journal.cli.transcribe.error.windows.output.read.failed = trình đọc đầu ra { $stream } của trình trợ giúp có giới hạn gặp lỗi

journal.cli.transcribe.error.windows.package.root.unavailable = không chuẩn hóa được thư mục gốc gói của trình trợ giúp có giới hạn

journal.cli.transcribe.error.windows.path.environment.refused = môi trường của trình trợ giúp có giới hạn không được chứa { $code_path }

journal.cli.transcribe.error.windows.path.not.representable = ranh giới lệnh Windows do hệ thống quản lý không biểu diễn được đường dẫn trình trợ giúp có giới hạn

journal.cli.transcribe.error.windows.process.observation.failed = không ghi nhận được tiến trình của trình trợ giúp có giới hạn

journal.cli.transcribe.error.windows.zero.limit = giới hạn byte { $stream } của trình trợ giúp có giới hạn phải khác không

journal.cli.transcribe.error.windows.zero.timeout = thời gian chờ của trình trợ giúp có giới hạn phải khác không

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } nằm ngoài phạm vi một ngày

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } không khớp với kích thước mảng

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } quá lớn

journal.cli.transcribe.error.writer.cancelled = đã hủy đặt bản chép lời vào vị trí trước khi cho chạy

journal.cli.transcribe.error.writer.destination = đích đã tồn tại: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } phải là { $code_float32_le }

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = phải cung cấp cả duration và noisy cùng nhau

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = số lượng { $code_durations_s } không khớp với kích thước mảng

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } phải là các giá trị { $code_f32 } hữu hạn

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = bộ mã hóa không được để trống

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } phải là boolean

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } phải là số hữu hạn

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } phải là chuỗi

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } phải là mảng

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } phải là số nguyên

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } phải là số nguyên không dấu

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = các số trong header phải hữu hạn

journal.cli.transcribe.error.writer.id.range = id phải nằm trong { $code_1_i32_max }

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = phần dữ liệu gửi kèm { $code_f32 } không hợp lệ

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } và { $code_npz_path } phải là hai tệp cùng cấp có chung tên gốc

journal.cli.transcribe.error.writer.missing.required.field.key = thiếu trường bắt buộc { $key }

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = cần có { $code_noisy_s } khi có { $code_noisy_rms }

journal.cli.transcribe.error.writer.npz.cancelled = đã hủy

journal.cli.transcribe.error.writer.npz.count = { $code_npz } có số lượng thành phần ngoài dự kiến

journal.cli.transcribe.error.writer.npz.members = các thành phần { $code_npz } không khớp quy ước giao tiếp của tệp đi kèm bản chép lời

journal.cli.transcribe.error.writer.npz.missing = thiếu thành phần { $name } của { $code_npz }

journal.cli.transcribe.error.writer.npz.parent = đích npz không có thư mục cha

journal.cli.transcribe.error.writer.npz.readback = thành phần { $name } của { $code_npz } không khớp khi đọc lại

journal.cli.transcribe.error.writer.output.path.has.no.parent = đường dẫn đầu ra không có thư mục cha

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = đường dẫn đầu ra không được để trống

journal.cli.transcribe.error.writer.payload.finite = dữ liệu vectơ nhúng không hữu hạn tại hàng { $row }, cột { $column }

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } phải là { $code_raw_f32le_row_major_v1 }

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = kích thước dữ liệu gửi kèm không khớp với { $code_byte_count }

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = thiếu bản chụp jsonl trước đó

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = thiếu bản chụp npz trước đó

journal.cli.transcribe.error.writer.prior.restore.refused = từ chối khôi phục bản trước đó

journal.cli.transcribe.error.writer.private.stage.is.missing = thiếu khu vực chuẩn bị nội bộ

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = bản sao bản chép lời nội bộ không khớp tệp đã chuẩn bị

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = thiếu tệp jsonl bản chép lời nội bộ

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = số đã làm tròn trong header không biểu diễn được bằng { $code_json }

journal.cli.transcribe.error.writer.schema = lược đồ không rõ: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } phải là đối tượng

journal.cli.transcribe.error.writer.shape.byte.count.overflows = số byte của kích thước mảng bị tràn

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = kích thước mảng phải là { $code_row_count_256 }

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = số hàng của kích thước mảng quá lớn

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = cần có { $code_speaker_evidence_multi_fraction } khi có { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = cần có { $code_speaker_evidence_version } khi có { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker phải là chuỗi, số nguyên, null hoặc không có

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = cần có { $code_speech_loud_windows } khi { $code_loud_windows } lớn hơn 0

journal.cli.transcribe.error.writer.stage.path.already.exists = đường dẫn khu vực chuẩn bị đã tồn tại

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = đường dẫn khu vực chuẩn bị là liên kết tượng trưng

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = đường dẫn khu vực chuẩn bị không phải thư mục nội bộ

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = từ chối xóa liên kết npz đã cũ

journal.cli.transcribe.error.writer.statement = câu nói { $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = câu nói { $index } trùng id { $id }

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = id câu nói không phải mã định danh câu nói trong bản chép lời

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = id câu nói nằm ngoài phạm vi { $code_i32 }

journal.cli.transcribe.error.writer.statement.id.missing = câu nói { $index } thiếu id

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = số lượng { $code_statement_ids } không khớp với kích thước mảng

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = các id câu nói phải là duy nhất

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = văn bản câu nói kết thúc trước độ dài đã cắt khoảng trắng

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = văn bản câu nói không phải { $code_utf_8 } hợp lệ

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = văn bản phải là chuỗi không rỗng

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } phải không âm

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } phải là true nếu có

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = cần phiên bản { $expected }, nhận được { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = thiếu { $field }

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } phải hữu hạn

journal.cli.transcribe.error.writer.turn.invalid = { $code_speaker_turn_evidence } không hợp lệ: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = khoảng { $index } có { $code_end_s } là { $end_s } vượt quá { $code_audio_duration_s } là { $audio_duration_s }

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = khoảng { $index } có khóa ngoài dự kiến

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = khoảng { $index } trùng hoàn toàn

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = khoảng { $index } bị ngược: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = khoảng { $index } phải là đối tượng

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = khoảng { $index } có { $code_start_s } phải không âm

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = ranges phải là mảng

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = các khoảng phải được sắp xếp: khoảng { $index } sai thứ tự

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = bằng chứng lượt người nói có khóa ngoài dự kiến

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = bằng chứng lượt người nói phải là đối tượng

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = version phải là chuỗi

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = trường mở rộng thư mục trung tâm tại { $extra_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = header thư mục trung tâm tại { $central_header_start }: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = tên thư mục trung tâm tại { $name_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = bản ghi thư mục trung tâm vượt ra ngoài tệp nén

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = chữ ký thư mục trung tâm tại { $central_header_start }

journal.cli.transcribe.error.writer.zip.cp437.scalar = giá trị vô hướng { $code_cp437 }

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = tên được gắn cờ không phải { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = header cục bộ tại { $header_start }: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = chữ ký cục bộ tại { $header_start }

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = tập mục trung tâm gốc và tập mục trung tâm hiển thị không khớp

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = một thành phần trung tâm gốc bị mất khỏi chỉ mục ZIP

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = tọa độ mục trung tâm hiển thị bị lặp

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = crc trường mở rộng đường dẫn unicode không khớp

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = trường mở rộng đường dẫn unicode không phải { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = trường mở rộng đường dẫn unicode quá nhỏ

journal.cli.transcribe.error.writer.zip.unproved = chưa chứng minh được tên thành phần zip { $index }: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = không đọc được tệp nén zip: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = tên thành phần zip bị trùng: { $name }

journal.cli.transcribe.feed.failure = không đưa được dữ liệu của { $path } vào nhóm đề xuất người nói: { $detail }

journal.cli.transcribe.feed.parse = không phân tích cú pháp được bản chép lời: { $detail }

journal.cli.transcribe.feed.pool.lock = không khóa được nhóm đề xuất: { $detail }

journal.cli.transcribe.feed.pool.read = không đọc được nhóm đề xuất: { $detail }

journal.cli.transcribe.feed.pool.width = độ rộng tâm cụm của nhóm đề xuất không khớp

journal.cli.transcribe.feed.pool.write = không ghi được nhóm đề xuất: { $detail }

journal.cli.transcribe.feed.read = không đọc được bản chép lời: { $detail }

journal.cli.transcribe.feed.unreadable = không đọc được bản chép lời hoàn tất hoặc vectơ nhúng

journal.cli.transcribe.file.failed = { $file }: không chép lời được ({ $reason }); chi tiết: { $output }

journal.cli.transcribe.help = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }chép lời tệp âm thanh bằng { $stt } có thể thay đổi và tính năng phân tích người nói gốc của hệ điều hành{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }  { $input }            đường dẫn tới tệp âm thanh trong thư mục đoạn của nhật ký, ví dụ{ $line_break }                        { $sample }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }chép lời hàng loạt mọi đoạn âm thanh chưa xử lý trong{ $line_break }                        nhật ký{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }xử lý lại tệp, ghi đè đầu ra đã có{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        backend { $stt } sẽ dùng (ghi đè cấu hình và lựa chọn tự động{ $line_break }                        mặc định theo tài nguyên){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }bật đầu ra chi tiết{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }bật log gỡ lỗi

journal.cli.transcribe.installation.capability.mismatch = quyền thực thi của bản cài phân tích người nói không khớp bản cài hiện tại

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: nền tảng không được hỗ trợ

journal.cli.transcribe.installation.grant.kind = loại quyền cấp cho bản cài phân tích người nói không đúng dự kiến

journal.cli.transcribe.installation.grant.required = thiếu hoặc bị trùng quyền cấp đã xác thực cho bản cài phân tích người nói

journal.cli.transcribe.installation.helper.parent = { $helper }: tệp chạy hiện tại không có thư mục cha

journal.cli.transcribe.installation.id.encoding = id bản cài phân tích người nói không phải { $unicode }

journal.cli.transcribe.installation.lock.kind = khóa bản cài phân tích người nói không phải tệp thường

journal.cli.transcribe.installation.metadata.malformed = siêu dữ liệu của bản cài phân tích người nói sai định dạng

journal.cli.transcribe.installation.metadata.partial = siêu dữ liệu của bản cài phân tích người nói không đầy đủ

journal.cli.transcribe.installation.metadata.required = thiếu siêu dữ liệu của bản cài phân tích người nói

journal.cli.transcribe.installation.metadata.unverified = siêu dữ liệu của bản cài phân tích người nói chưa có quyền khởi chạy đã xác thực

journal.cli.transcribe.installation.obsolete = tệp đánh dấu mô tả { $windows } kiểu cũ của bản cài phân tích người nói

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = nguồn gốc khởi chạy của bản cài phân tích người nói không khớp thư mục gốc này

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = token của bản cài phân tích người nói không phải { $unicode }

journal.cli.transcribe.owner.running = nhật ký của bạn đang chạy và tự chép lời bản ghi âm. hãy đưa bản ghi âm vào bằng '{ $import }'.

journal.cli.transcribe.owner.stopped = nhật ký của bạn đang dừng. khởi động bằng '{ $up }', rồi đưa bản ghi âm vào bằng '{ $import }'; nhật ký sẽ tự chép lời.

journal.cli.transcribe.selection.conflict = không dùng { $all_flag } cùng { $input }

journal.cli.transcribe.selection.missing = cung cấp { $input } hoặc { $all_flag }

journal.cli.transcribe.sound.all.windows.failed = không gắn nhãn âm thanh được cho khung thời gian nào: { $detail }

journal.cli.transcribe.sound.engine.absent = chưa cài bộ máy xử lý ced

journal.cli.transcribe.sound.failed = không gắn nhãn âm thanh được: { $error }

journal.cli.transcribe.sound.helper.executable = tệp nhị phân của trình trợ giúp ced không chạy được: { $path }

journal.cli.transcribe.sound.helper.exit.code = trình trợ giúp ced đã thoát với mã { $code }: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = trình trợ giúp ced đã bị dừng trước khi xong: { $stderr }

journal.cli.transcribe.sound.helper.io = lỗi I/O của trình trợ giúp ced: { $detail }

journal.cli.transcribe.sound.helper.large = phản hồi của ced vượt quá 64 MiB

journal.cli.transcribe.sound.helper.missing = thiếu tệp nhị phân của trình trợ giúp ced: { $path }

journal.cli.transcribe.sound.helper.parent = tệp chạy hiện tại không có thư mục cha

journal.cli.transcribe.sound.helper.response = phản hồi của trình trợ giúp ced không phải JSON hợp lệ: { $detail }

journal.cli.transcribe.sound.helper.spawn = không khởi chạy được trình trợ giúp ced: { $detail }

journal.cli.transcribe.sound.helper.timeout.seconds = trình trợ giúp ced không thoát trong { $seconds } giây

journal.cli.transcribe.sound.helper.unresolved = chưa phân giải được trình trợ giúp ced: { $detail }

journal.cli.transcribe.sound.helper.windows = CED cần trình gọi từ máy chủ Windows

journal.cli.transcribe.sound.package.platform = nền tảng CED không được hỗ trợ { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = xác minh gói CED cho Windows cần môi trường chạy Windows

journal.cli.transcribe.sound.prepare = trình gắn nhãn âm thanh không chuẩn bị được âm thanh: { $error }

journal.cli.transcribe.sound.probe.helper.exit.code = trình trợ giúp kiểm tra thử ced đã thoát với mã { $code }: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = trình trợ giúp kiểm tra thử ced đã bị dừng trước khi xong: { $stderr }

journal.cli.transcribe.sound.probe.helper.unexpected = trình trợ giúp kiểm tra thử ced trả về phản hồi ngoài dự kiến: { $response }

journal.cli.transcribe.sound.probe.unexpected = kiểm tra thử ced trả về phản hồi ngoài dự kiến: { $response }

journal.cli.transcribe.sound.schema = gắn nhãn âm thanh trả về lược đồ phản hồi ngoài dự kiến

journal.cli.transcribe.sound.unsupported = đã tắt trình gắn nhãn âm thanh: không hỗ trợ tài nguyên ced trên { $os }/{ $arch }

journal.cli.transcribe.sound.window.count = gắn nhãn âm thanh trả về số khung thời gian ngoài dự kiến

journal.cli.transcribe.sound.window.ok = gắn nhãn âm thanh trả về một khung thời gian thiếu trường { $field }

journal.cli.transcribe.sound.windows.launch = không khởi chạy được trình trợ giúp CED: { $error }

journal.cli.transcribe.sound.windows.library = thư viện yêu cầu CED không khớp gói đã ký

journal.cli.transcribe.sound.windows.package.bin = tệp chạy đang chạy không nằm trong thư mục bin của gói

journal.cli.transcribe.sound.windows.package.member = dữ liệu ứng dụng CED đã ký từ chối { $member }: { $error }

journal.cli.transcribe.sound.windows.package.parent = tệp chạy đang chạy không có thư mục chứa

journal.cli.transcribe.sound.windows.package.root = thư mục bin của gói không có thư mục gốc gói

journal.cli.transcribe.sound.windows.probe = trình trợ giúp CED trả về phản hồi kiểm tra thử không hợp lệ

journal.cli.transcribe.sound.windows.root = chưa đặt { $variable }

journal.cli.transcribe.sound.windows.signed = CED trên Windows cần trình trợ giúp trong gói đã ký và lệnh đã khai báo của gói

journal.cli.transcribe.stage.confidential.cap = âm thanh dài { $seconds } giây và sẽ gửi { $bytes } byte; STT xử lý bảo mật chỉ nhận tối đa { $limit } byte

journal.cli.transcribe.stage.confidential.verification.clear = chưa xóa được ghi nhận xác minh chép lời xử lý bảo mật cho { $path }: { $error }

journal.cli.transcribe.stage.confidential.verification.record = chưa ghi nhận được việc xác minh chép lời xử lý bảo mật cho { $path }: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = lượt nhận diện không có hàng chờ ghi bản nháp

journal.cli.transcribe.stage.embedded.range.missing = thiếu khoảng lượt nói đã gộp

journal.cli.transcribe.stage.embedded.scratch = không tạo được vùng nháp tích hợp: { $error }

journal.cli.transcribe.stage.output.parent = đường dẫn bản chép lời không có thư mục cha

journal.cli.transcribe.stage.owner.deleted.unrecorded = đã xóa bản gốc của bản ghi âm chỉ giữ giọng nói của bạn nhưng chưa ghi nhận sự kiện xóa

journal.cli.transcribe.stage.owner.helper.outdated = trình trợ giúp phân tích người nói cũ hơn bản hỗ trợ khoảng chồng lấp hoặc lượt nói

journal.cli.transcribe.stage.owner.not.deleted = lúc này chưa xóa bản gốc của bản ghi âm chỉ giữ giọng nói của bạn: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = lưu giọng nói trong trang người nói, hoặc tắt { $setting }

journal.cli.transcribe.stage.owner.save.to.finish = lưu giọng nói trong trang người nói để hoàn tất bản ghi âm đã lọc này

journal.cli.transcribe.summary = { $processed } đã xử lý, { $skipped } đã bỏ qua (đã chép lời)

journal.cli.transcribe.summary.deferred = { $processed } đã xử lý, { $skipped } đã bỏ qua (đã chép lời), { $deferred } để lại sau (nhà cung cấp chưa sẵn sàng, sẽ thử lại)

journal.cli.transcribe.summary.deferred.failed = { $processed } đã xử lý, { $skipped } đã bỏ qua (đã chép lời), { $deferred } để lại sau (nhà cung cấp chưa sẵn sàng, sẽ thử lại), { $failed } thất bại

journal.cli.transcribe.summary.failed = { $processed } đã xử lý, { $skipped } đã bỏ qua (đã chép lời), { $failed } thất bại

journal.cli.transcribe.usage.error = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: lỗi: { $message }

journal.cli.journal.archive.import.hidden.choices = địa điểm hoặc tên mà bạn đã ẩn trong tệp nén cũng được ẩn ở đây.

journal.cli.journal.archive.import.hidden.partial = một số địa điểm hoặc tên từ tệp nén hiện đã được ẩn ở đây.

journal.cli.journal.archive.space.floor = bản sao này có thể để lại quá ít dung lượng cho nhật ký của bạn. lần xuất vẫn sẽ chạy.

journal.cli.journal.archive.space.short = ổ đĩa bạn đã chọn có thể không đủ chỗ cho bản sao này. lần xuất vẫn sẽ chạy.

journal.cli.transcribe.parakeet.not.installed = tệp nhận dạng lời nói của Parakeet không có trên máy tính này. tải xuống bằng { $command }, rồi chạy lại lệnh này.
