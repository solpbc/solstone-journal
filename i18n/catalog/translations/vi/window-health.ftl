journal.setup.doctor.blocked = kiểm tra bắt buộc của doctor không đạt

journal.setup.doctor.failed.status = doctor đã hoàn tất với trạng thái { $status }

journal.setup.doctor.incomplete = luồng JSONL của doctor kết thúc mà không có { $event }

journal.setup.doctor.silent = doctor không báo tiến độ trong { $seconds } giây

journal.setup.doctor.timeout = doctor đã hết thời gian chờ sau { $seconds } giây

journal.setup.doctor.unreadable = không phân tích cú pháp được JSON của doctor

journal.setup.mark.error = không tải được dấu nhận biết của nhật ký. thử lại.

journal.setup.mark.help = dấu nhận biết riêng cho nhật ký của bạn. điện thoại hoặc máy tính khác bạn ghép nối cũng hiện dấu này để bạn kiểm tra.

journal.setup.mark.permanence = tiếp tục thì đây sẽ là dấu nhận biết vĩnh viễn cho nhật ký của bạn.

journal.setup.mark.title = dấu nhận biết của nhật ký

journal.setup.mark.try.another = thử dấu khác

journal.window.activity.type.ai.conversation = cuộc trò chuyện AI

journal.window.activity.type.browsing = duyệt web

journal.window.activity.type.coding = lập trình

journal.window.activity.type.design = thiết kế

journal.window.activity.type.email = email

journal.window.activity.type.gaming = chơi game

journal.window.activity.type.idle = đang rảnh

journal.window.activity.type.media = nghe nhìn

journal.window.activity.type.meeting = cuộc họp

journal.window.activity.type.messaging = nhắn tin

journal.window.activity.type.mindfulness = chú tâm

journal.window.activity.type.music = âm nhạc

journal.window.activity.type.nap = ngủ ngắn

journal.window.activity.type.planning = lập kế hoạch

journal.window.activity.type.productivity = làm việc văn phòng

journal.window.activity.type.reading = đọc

journal.window.activity.type.sleep = giấc ngủ

journal.window.activity.type.social = mạng xã hội

journal.window.activity.type.terminal = terminal

journal.window.activity.type.video = video

journal.window.activity.type.workout = buổi tập

journal.window.activity.type.writing = viết

journal.window.calendar.note.added = đã thêm sự kiện vào lịch

journal.window.calendar.note.added.titled = đã thêm sự kiện vào lịch: { $title }

journal.window.calendar.note.attendee.owner = { $name }, bạn

journal.window.calendar.note.attendee.pair = { $attendees }; { $attendee }

journal.window.calendar.note.attendee.status = { $name } ({ $status })

journal.window.calendar.note.calendar = lịch: { $calendar }

journal.window.calendar.note.calendar.account = lịch: { $calendar } ({ $account })

journal.window.calendar.note.changed = đã thay đổi sự kiện trên lịch

journal.window.calendar.note.changed.titled = đã thay đổi sự kiện trên lịch: { $title }

journal.window.calendar.note.date = { $weekday }, ngày { $day } { $month }, { $year }

journal.window.calendar.note.invited = đã mời: { $attendees }

journal.window.calendar.note.invited.more = { $remaining ->
   *[other] đã mời: { $attendees }; và còn { $remaining } người nữa
}

journal.window.calendar.note.notes = ghi chú: { $notes }

journal.window.calendar.note.recorded = đã ghi nhận: { $date }, { $time } ({ $offset })

journal.window.calendar.note.removed = đã gỡ sự kiện khỏi lịch

journal.window.calendar.note.removed.titled = đã gỡ sự kiện khỏi lịch: { $title }

journal.window.calendar.note.repeats = lặp lại: { $repeats }

journal.window.calendar.note.when.across.days = thời gian: từ { $start_date }, { $start_time } đến { $end_date }, { $end_time }

journal.window.calendar.note.when.across.days.zoned = thời gian: từ { $start_date }, { $start_time } đến { $end_date }, { $end_time } ({ $zone })

journal.window.calendar.note.when.all.day = thời gian: { $date }, cả ngày

journal.window.calendar.note.when.all.days = thời gian: { $start_date } đến { $end_date }, cả ngày

journal.window.calendar.note.when.same.day = thời gian: { $date }, từ { $start_time } đến { $end_time }

journal.window.calendar.note.when.same.day.zoned = thời gian: { $date }, từ { $start_time } đến { $end_time } ({ $zone })

journal.window.calendar.note.when.time = thời gian: { $date }, { $time }

journal.window.calendar.note.when.time.zoned = thời gian: { $date }, { $time } ({ $zone })

journal.window.calendar.note.where = địa điểm: { $location }

journal.window.day.speech.waits = { $count ->
   *[other] { $count } mục có bản ghi âm đang chờ chép lời { $language }. nội dung đã nói sẽ được thêm vào ngày này khi chép lời xong.
}

journal.window.export.action.prepare.full = chuẩn bị bản sao đầy đủ

journal.window.export.action.prepare.light = chuẩn bị bản sao không kèm tệp phương tiện đã xử lý

journal.window.export.breakdown.always.excluded = log xử lý, chỉ mục tìm kiếm có thể dựng lại, bộ nhớ đệm, tệp khóa và tệp tạm không được đưa vào.

journal.window.export.breakdown.col.category = loại

journal.window.export.breakdown.col.size = dung lượng

journal.window.export.breakdown.col.status = trong bản sao này

journal.window.export.breakdown.counting = đang đếm…

journal.window.export.breakdown.external.note = các nguồn bạn chọn không giữ bản gốc sẽ có phần nội dung nhật ký đã trích xuất cùng các tham chiếu.

journal.window.export.breakdown.intro = chỉ có thể bỏ qua một bản ghi âm hoặc video khi nhật ký của bạn đã có bản chép lời hoặc mô tả cho bản đó, hoặc đã xác nhận bản đó trống.

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = không lưu trong nhật ký này; sổ chuyển dữ liệu và cài đặt sao lưu vẫn nằm trong tệp ZIP

journal.window.export.breakdown.offloaded.title = chỉ có trong bản sao lưu

journal.window.export.breakdown.processed.note = { $files }, gồm cả âm thanh đã nhập · giữ lại bản chép lời và mô tả

journal.window.export.breakdown.processed.title = âm thanh và video đã xử lý

journal.window.export.breakdown.rest.note = { $files } · bản chép lời, bản tóm tắt, ảnh, bản gốc đã nhập bạn giữ lại, cài đặt và thông tin xác thực

journal.window.export.breakdown.rest.title = phần còn lại

journal.window.export.breakdown.status.backup = chỉ có trong bản sao lưu

journal.window.export.breakdown.status.included = được đưa vào

journal.window.export.breakdown.status.none = không có

journal.window.export.breakdown.status.omitted = không đưa vào

journal.window.export.breakdown.status.unreadable = không đọc được bản ghi

journal.window.export.breakdown.summary = những gì được đưa vào và không đưa vào

journal.window.export.breakdown.unknown = không rõ

journal.window.export.breakdown.unprocessed.note = { $files } · chưa xử lý, bị lỗi, hoặc được giữ lại theo kiểm tra của nhật ký

journal.window.export.breakdown.unprocessed.title = âm thanh và video khác

journal.window.export.browser.hint = bạn sẽ cần khoảng { $size } trống ở nơi bạn lưu bản sao này.

journal.window.export.browser.started.body = trình duyệt hoặc ứng dụng của bạn quyết định nơi lưu tệp và khi nào xong. nếu bị dừng, hãy tiếp tục ở đó hoặc chọn lại "tải xuống bản sao" khi bản này còn sẵn sàng.

journal.window.export.browser.started.title = đã bắt đầu tải xuống

journal.window.export.busy.other = một thiết bị khác đang chuẩn bị hoặc tải xuống bản sao nhật ký của bạn. thử lại khi xong.

journal.window.export.cancelled.body = đã gỡ bản sao chưa xong và giải phóng dung lượng trên { $drive }.

journal.window.export.cancelled.title = đã hủy việc chuẩn bị

journal.window.export.check.again = kiểm tra lại

journal.window.export.days.count = { $count ->
   *[other] { $count } ngày
}

journal.window.export.days.formatted = { $quantity ->
   *[other] { $count } ngày
}

journal.window.export.disambig.backup = sao lưu: các bản sao được mã hóa, tạo định kỳ. thiết lập hoặc khôi phục tại trang sao lưu.

journal.window.export.disambig.export = xuất: một tệp ZIP mang theo được, tạo một lần từ nhật ký này, gồm cả cài đặt và thông tin xác thực của bạn.

journal.window.export.disambig.merge = gộp: kết hợp các ngày, thực thể, khía cạnh và bản nhập từ nhật ký khác vào nhật ký này mà không đổi cài đặt và kết nối ở đây. bắt đầu tại màn hình nhập.

journal.window.export.disambig.summary = xuất, sao lưu hay gộp?

journal.window.export.drive.journal = ổ đĩa của nhật ký

journal.window.export.drive.label.journal = ổ đĩa nhật ký

journal.window.export.drive.label.temp = ổ đĩa tạm của nhật ký

journal.window.export.drive.temp = ổ đĩa tạm của nhật ký

journal.window.export.err.busy.body = một bản sao khác đang được chuẩn bị hoặc tải xuống. thử lại khi xong.

journal.window.export.err.busy.title = đang xử lý bản sao khác

journal.window.export.err.checksum.action = thử lưu lại

journal.window.export.err.checksum.body = tệp tải xuống không xác minh được nên tệp sẵn có tại vị trí đó được giữ nguyên. thử lưu lại.

journal.window.export.err.checksum.title = tệp đã lưu không khớp với nhật ký của bạn

journal.window.export.err.copy.unconfirmed.action = kiểm tra bản sao hiện tại

journal.window.export.err.copy.unconfirmed.body = không xác nhận được đây vẫn là đúng bản sao đã chuẩn bị nên lượt lưu chưa xong đã bị xóa và tệp sẵn có tại vị trí đó được giữ nguyên. kiểm tra bản sao hiện tại trước khi lưu lại.

journal.window.export.err.copy.unconfirmed.title = không xác nhận được bản sao đã chuẩn bị này

journal.window.export.err.dest.write.body = ổ đĩa đã ngắt kết nối hoặc từ chối ghi nên không lưu được tiến độ ở đó. kết nối lại ổ đĩa hoặc chọn vị trí khác.

journal.window.export.err.dest.write.title = không ghi xong vào ổ đĩa đã chọn

journal.window.export.err.download.body = tệp ZIP đã chuẩn bị không còn hoặc không đọc được. chuẩn bị bản sao mới, và nếu lỗi lại xảy ra, hãy tìm trợ giúp.

journal.window.export.err.download.title = không tải xuống được bản sao này

journal.window.export.err.erased.body = các mục đã bị xóa hẳn khỏi thùng rác nên bản sao chuẩn bị trước đó đã được gỡ. chuẩn bị bản sao mới khi bạn sẵn sàng.

journal.window.export.err.erased.title = đã gỡ bản sao đã chuẩn bị sau khi xóa hẳn khỏi thùng rác

journal.window.export.err.expired.action = chuẩn bị bản sao mới

journal.window.export.err.expired.body = bản sao này không được dùng trong 24 giờ nên đã được gỡ để lấy lại dung lượng. chuẩn bị bản sao mới khi bạn sẵn sàng.

journal.window.export.err.expired.title = bản sao đã chuẩn bị đã hết hạn

journal.window.export.err.generic.body = có sự cố làm gián đoạn việc chuẩn bị nên không giữ tệp ZIP dang dở. thử lại, và nếu lại dừng, hãy tìm trợ giúp.

journal.window.export.err.generic.title = không chuẩn bị được bản sao này

journal.window.export.err.no.space.action = chọn bản không kèm tệp phương tiện đã xử lý

journal.window.export.err.no.space.macos = đã gỡ bản sao chưa xong và giải phóng dung lượng. thử bản sao không kèm tệp phương tiện đã xử lý, hoặc xuất trực tiếp ra ổ đĩa ngoài từ terminal quyền quản trị của ứng dụng journal trên máy mac của bạn.

journal.window.export.err.no.space.macos.light = đã gỡ bản sao chưa xong và giải phóng dung lượng. giải phóng dung lượng trên { $drive }, hoặc xuất trực tiếp ra ổ đĩa ngoài từ terminal quyền quản trị của ứng dụng journal trên máy mac của bạn.

journal.window.export.err.no.space.other = đã gỡ bản sao chưa xong và giải phóng dung lượng. thử bản sao không kèm tệp phương tiện đã xử lý, hoặc xuất trực tiếp ra ổ đĩa ngoài từ terminal trên máy tính chạy nhật ký của bạn.

journal.window.export.err.no.space.other.light = đã gỡ bản sao chưa xong và giải phóng dung lượng. giải phóng dung lượng trên { $drive }, hoặc xuất trực tiếp ra ổ đĩa ngoài từ terminal trên máy tính chạy nhật ký của bạn.

journal.window.export.err.no.space.title = { $drive } đã hết dung lượng

journal.window.export.err.revoked.body = nhật ký đã ngừng chấp nhận thiết bị này nên việc truyền dữ liệu dừng lại và bản sao đã chuẩn bị đã được gỡ. ghép nối lại thiết bị này rồi chuẩn bị bản sao mới.

journal.window.export.err.revoked.title = thiết bị này không kết nối được tới nhật ký của bạn

journal.window.export.err.source.changed.action = chuẩn bị lại

journal.window.export.err.source.changed.body = có thay đổi trong nhật ký trước khi đóng gói xong nên không giữ tệp ZIP dang dở. thử chuẩn bị lại.

journal.window.export.err.source.changed.title = nhật ký đã thay đổi trong lúc đóng gói

journal.window.export.files.count = { $count ->
   *[other] { $count } tệp
}

journal.window.export.files.formatted = { $quantity ->
   *[other] { $count } tệp
}

journal.window.export.measuring.initial = đang đếm nội dung trong nhật ký của bạn. nhật ký lớn có thể mất khá lâu.

journal.window.export.mode.full.label = bản sao đầy đủ

journal.window.export.mode.full.restore = khôi phục bản sao này sẽ đưa nhật ký của bạn về đúng trạng thái hiện tại, gồm cả phát lại và xử lý lại các bản ghi âm và video trong nhật ký này.

journal.window.export.mode.full.summary = mọi thứ đang có trong nhật ký này: các ngày, bản tóm tắt, thực thể, khía cạnh, bản chép lời, âm thanh và video gốc, ảnh, bản nhập, cài đặt và thông tin xác thực.

journal.window.export.mode.group.label = chế độ sao chép

journal.window.export.mode.light.label = không kèm tệp phương tiện đã xử lý

journal.window.export.mode.light.restore = bạn không thể phát hoặc xử lý lại phần không đưa vào trừ khi phần đó cũng có trong bản sao lưu.

journal.window.export.mode.light.summary = không đưa vào âm thanh và video mà nhật ký đã xử lý. mọi thứ khác vẫn giữ lại, gồm cả cài đặt và thông tin xác thực.

journal.window.export.mode.needs.space = cần thêm dung lượng

journal.window.export.mode.savings = không đưa vào { $size } âm thanh và video đã xử lý

journal.window.export.move.step1 = lưu hoặc tải xuống bản sao này và xác nhận đã xong (các ứng dụng solstone bản mới sẽ tự xác minh khi bạn dùng "lưu bản sao…"; nếu không, hãy đối chiếu mã kiểm tra SHA-256).

journal.window.export.move.step2 = dừng nhật ký cũ trước khi khởi động nhật ký mới. đừng chạy cả hai cùng lúc.

journal.window.export.move.step3 = giải nén tệp ZIP trên máy tính mới, chọn thư mục đó khi thiết lập nhật ký, và kiểm tra vài ngày gần đây cùng trạng thái mạng và sao lưu.

journal.window.export.move.step4 = khi nhật ký mới chạy ổn định, hãy xóa tệp ZIP tạm và ngừng dùng bản sao cũ.

journal.window.export.move.summary = chuyển nhật ký sang máy tính mới?

journal.window.export.offload.degraded.body = một số bản ghi âm và video cũ hơn có thể chỉ còn trong bản sao lưu và không có trong tệp ZIP này. hãy giữ bản sao lưu và tìm trợ giúp trước khi ngừng dùng nhật ký này.

journal.window.export.offload.degraded.title = không đọc được toàn bộ sổ chuyển tệp phương tiện sang bản sao lưu

journal.window.export.offload.healthy.body = { $size } bản ghi âm và video đã chuyển sang bản sao lưu không có trong nhật ký này và sẽ không có trong tệp ZIP này. cài đặt sao lưu và sổ chuyển dữ liệu vẫn được đưa vào, nên nhật ký sau khi khôi phục vẫn lấy lại được những ngày đó nếu bạn có bản sao lưu và khóa khôi phục.

journal.window.export.offload.healthy.link = khôi phục các ngày từ bản sao lưu trước

journal.window.export.offload.healthy.title = bản sao lưu của bạn là nơi duy nhất còn giữ bản ghi âm và video cũ hơn của { $days }

journal.window.export.offload.paused.body = { $size } bản ghi âm và video đã chuyển sang bản sao lưu không có trong nhật ký này và sẽ không có trong tệp ZIP này. sao lưu hiện đang tạm dừng, nên hãy tiếp tục sao lưu hoặc kiểm tra bản sao lưu trước khi ngừng dùng nhật ký này.

journal.window.export.offload.paused.title = bản sao lưu đang tạm dừng là nơi duy nhất còn giữ bản ghi âm và video cũ hơn của { $days }

journal.window.export.offload.unconfirmed.body = { $size } bản ghi âm và video đã chuyển sang bản sao lưu không có trong nhật ký này và sẽ không có trong tệp ZIP này. nhật ký không xác nhận được bản sao lưu có khôi phục được những bản đó hay không. trước khi ngừng dùng nhật ký này, hãy mở sao lưu và thử khôi phục.

journal.window.export.offload.unconfirmed.title = không xác nhận được có thể khôi phục bản ghi âm và video cũ hơn của { $days } hay không

journal.window.export.offload.unreachable.body = { $size } bản ghi âm và video đã chuyển sang bản sao lưu không có trong nhật ký này và sẽ không có trong tệp ZIP này. vì hiện không kết nối được bản sao lưu, hãy kiểm tra bản sao lưu trước khi ngừng dùng nhật ký này.

journal.window.export.offload.unreachable.title = bản sao lưu đang không kết nối được là nơi duy nhất còn giữ bản ghi âm và video cũ hơn của { $days }

journal.window.export.open.backup = mở sao lưu

journal.window.export.preparing.background = nhật ký đang chuẩn bị bản sao này trong nền. bạn có thể đóng cửa sổ hoặc rời trang này rồi quay lại khi xong.

journal.window.export.preparing.cancel = hủy chuẩn bị

journal.window.export.preparing.cancelling = đang hủy và giải phóng dung lượng…

journal.window.export.preparing.full = đang chuẩn bị bản sao đầy đủ

journal.window.export.preparing.light = đang chuẩn bị bản sao không kèm tệp phương tiện đã xử lý

journal.window.export.preparing.progress = đã đóng gói { $done } / { $total } · { $files_done } / { $files_total }

journal.window.export.preparing.scanning = đang kiểm tra nhật ký trước khi đóng gói…

journal.window.export.preparing.verifying = đang kiểm tra bản sao đã chuẩn bị…

journal.window.export.ready.changed.body = bạn vẫn có thể tải xuống bản sao này, hoặc bỏ bản này để chuẩn bị bản mới.

journal.window.export.ready.changed.title = nhật ký đã thay đổi kể từ khi chuẩn bị bản sao này

journal.window.export.ready.checksum.copied = đã sao chép

journal.window.export.ready.checksum.copy = sao chép mã kiểm tra

journal.window.export.ready.contents.full = gồm: { $days }, { $files }, âm thanh và video gốc trong nhật ký này, ảnh, bản nhập đã giữ, cài đặt và thông tin xác thực.

journal.window.export.ready.contents.light = gồm: { $days }, { $files }, bản chép lời, bản tóm tắt, ảnh, bản nhập đã giữ, tệp phương tiện chưa xử lý, cài đặt và thông tin xác thực. không đưa vào: { $omitted_size } âm thanh và video đã xử lý ({ $omitted_files }).

journal.window.export.ready.contents.summary = kiểm tra nội dung bản sao này

journal.window.export.ready.credentials = bản sao này gồm cài đặt và thông tin xác thực của bạn. hãy giữ tệp đã lưu như khóa riêng, và bỏ bản sao đã chuẩn bị sau khi lưu xong. bản sao không dùng sẽ tự được gỡ sau 24 giờ.

journal.window.export.ready.discard = bỏ bản sao

journal.window.export.ready.discard.active = đang tải xuống. dừng việc truyền dữ liệu trước, hoặc chờ xong rồi mới bỏ.

journal.window.export.ready.discard.keep = giữ

journal.window.export.ready.discard.prompt = bỏ bản sao đã chuẩn bị này và giải phóng { $size } trên { $drive }?

journal.window.export.ready.discarded.body = đã giải phóng { $size } trên { $drive }.

journal.window.export.ready.discarded.title = đã bỏ bản sao đã chuẩn bị

journal.window.export.ready.download = tải xuống bản sao

journal.window.export.ready.meta = { $mode } · { $size } · chuẩn bị lúc { $when }

journal.window.export.ready.meta.dated = { $mode } · { $size } · chuẩn bị { $day } lúc { $time }

journal.window.export.ready.save = lưu bản sao…

journal.window.export.ready.title = bản sao đã sẵn sàng

journal.window.export.sized.counting.again = đã đếm lúc { $measured_at } · { $days } · { $files }. đang đếm lại.

journal.window.export.sized.on.date = đã đếm lúc { $measured_at } · { $days } · { $files }

journal.window.export.space.both.macos = { $drive } còn { $free } trống. ngay cả bản sao nhỏ hơn cũng cần khoảng { $light }. giải phóng dung lượng trên { $drive }, hoặc xuất trực tiếp ra ổ đĩa ngoài từ terminal quyền quản trị của ứng dụng journal trên máy mac của bạn.

journal.window.export.space.both.other = { $drive } còn { $free } trống. ngay cả bản sao nhỏ hơn cũng cần khoảng { $light }. giải phóng dung lượng trên { $drive }, hoặc xuất trực tiếp ra ổ đĩa ngoài từ terminal trên máy tính chạy nhật ký của bạn.

journal.window.export.space.both.title = không đủ dung lượng trống trên { $drive }

journal.window.export.space.choose.another = chọn vị trí khác

journal.window.export.space.cli.macos = trong menu journal của ứng dụng journal trên máy mac chạy nhật ký của bạn, chọn "mở terminal quyền quản trị" rồi chạy (lệnh này ghi trực tiếp ra ổ đĩa ngoài mà không chuẩn bị bản sao thứ hai trên máy tính chạy nhật ký):

journal.window.export.space.cli.other = từ terminal trên máy tính chạy nhật ký của bạn, chạy (lệnh này ghi trực tiếp ra ổ đĩa ngoài mà không chuẩn bị bản sao thứ hai trên máy tính chạy nhật ký):

journal.window.export.space.cli.summary = xuất trực tiếp ra ổ đĩa ngoài

journal.window.export.space.device.desktop.body = bản sao này có dung lượng { $needed }, và ổ đĩa đó còn { $free } trống. chọn ổ đĩa khác, hoặc chuẩn bị bản sao không kèm tệp phương tiện đã xử lý ({ $light }).

journal.window.export.space.device.desktop.body.light = bản sao này có dung lượng { $needed }, và ổ đĩa đó còn { $free } trống. chọn ổ đĩa khác có nhiều dung lượng trống hơn.

journal.window.export.space.device.desktop.title = không đủ dung lượng trống trên ổ đĩa đã chọn

journal.window.export.space.device.mobile.body = bản sao này có dung lượng { $needed }, và thiết bị này còn { $free } trống. chọn bản sao không kèm tệp phương tiện đã xử lý ({ $light }), lưu ra ổ đĩa ngoài, hoặc tải xuống từ máy tính.

journal.window.export.space.device.mobile.body.light = bản sao này có dung lượng { $needed }, và thiết bị này còn { $free } trống. giải phóng dung lượng, lưu ra ổ đĩa ngoài, hoặc tải xuống từ máy tính.

journal.window.export.space.device.mobile.title = không đủ dung lượng trống trên thiết bị này

journal.window.export.space.ok = { $drive }: còn { $free } trống · cần khoảng { $needed } để chuẩn bị bản sao này

journal.window.export.space.switch.light = chuyển sang bản không kèm tệp phương tiện đã xử lý

journal.window.export.space.tight.macos = chuẩn bị bản sao đầy đủ cần khoảng { $needed } trên { $drive }, và đang còn { $free } trống. bạn có thể chuẩn bị bản sao không kèm tệp phương tiện đã xử lý ({ $light }) tại đây, hoặc ghi bản sao đầy đủ trực tiếp ra ổ đĩa ngoài từ terminal quyền quản trị của ứng dụng journal trên máy mac của bạn.

journal.window.export.space.tight.other = chuẩn bị bản sao đầy đủ cần khoảng { $needed } trên { $drive }, và đang còn { $free } trống. bạn có thể chuẩn bị bản sao không kèm tệp phương tiện đã xử lý ({ $light }) tại đây, hoặc ghi bản sao đầy đủ trực tiếp ra ổ đĩa ngoài từ terminal trên máy tính chạy nhật ký của bạn.

journal.window.export.space.tight.title = không đủ dung lượng trống trên { $drive } cho bản sao đầy đủ

journal.window.export.subtitle = chuẩn bị một tệp ZIP mang theo được của nhật ký để giữ hoặc chuyển sang máy tính khác.

journal.window.export.title = xuất

journal.window.export.transfer.awake = đang giữ máy tính này không ngủ trong lúc lưu.

journal.window.export.transfer.cancel = hủy lưu

journal.window.export.transfer.cleanup.body = bản sao đã lưu đã được xác minh. gỡ bản sao đã chuẩn bị sẽ giải phóng dung lượng ổ đĩa và gỡ bản sao phụ của thông tin xác thực.

journal.window.export.transfer.cleanup.discard = bỏ bản sao đã chuẩn bị

journal.window.export.transfer.cleanup.keep = giữ trong 24 giờ

journal.window.export.transfer.cleanup.title = giải phóng { $size } trên { $drive } ngay?

journal.window.export.transfer.destination = đích: { $dest }

journal.window.export.transfer.handed.body = kiểm tra ứng dụng Tệp để xác nhận đã lưu xong, rồi bỏ bản sao đã chuẩn bị tại đây để lấy lại dung lượng.

journal.window.export.transfer.handed.provider.body = kiểm tra vị trí đó để xác nhận đã lưu xong, rồi bỏ bản sao đã chuẩn bị tại đây để lấy lại dung lượng.

journal.window.export.transfer.handed.provider.title = đã chuyển bản sao đến vị trí bạn chọn

journal.window.export.transfer.handed.title = đã chuyển bản sao sang Tệp

journal.window.export.transfer.mobile.keep.open = giữ ứng dụng solstone mở trong lúc truyền dữ liệu lớn, hoặc tạm dừng rồi tiếp tục sau.

journal.window.export.transfer.pause = tạm dừng

journal.window.export.transfer.paused.body = đã lưu { $done } / { $total }. tiến độ được giữ trên thiết bị này và sẽ tiếp tục từ chỗ đã dừng.

journal.window.export.transfer.paused.disconnected = đã mất kết nối tới nhật ký. khi kết nối lại, chọn "tiếp tục truyền".

journal.window.export.transfer.paused.relay = đã chuyển sang máy chủ chuyển tiếp. truyền dữ liệu lớn sẽ lâu hơn khi ở ngoài mạng cục bộ.

journal.window.export.transfer.paused.title = đã tạm dừng truyền

journal.window.export.transfer.progress.lan = { $done } / { $total } · { $rate } · qua mạng cục bộ

journal.window.export.transfer.progress.plain = { $done } / { $total }

journal.window.export.transfer.progress.relay = { $done } / { $total } · { $rate } · qua máy chủ chuyển tiếp

journal.window.export.transfer.resume = tiếp tục truyền

journal.window.export.transfer.reveal.explorer = hiện trong File Explorer

journal.window.export.transfer.reveal.files = hiện trong Tập tin

journal.window.export.transfer.reveal.finder = hiện trong Finder

journal.window.export.transfer.rolling = bản sao này vẫn sẵn sàng trong lúc đang truyền.

journal.window.export.transfer.saved.body = đã lưu { $size } và xác minh theo mã kiểm tra của nhật ký.

journal.window.export.transfer.saved.title = đã lưu và xác minh bản sao

journal.window.export.transfer.saving.computer = đang lưu vào máy tính này

journal.window.export.transfer.saving.device = đang lưu vào thiết bị này

journal.window.export.transfer.saving.mac = đang lưu vào máy mac này

journal.window.export.transfer.verifying = đang kiểm tra tệp đã lưu…

journal.window.health.accessible.label.active = đang hoạt động

journal.window.health.accessible.label.none = không có

journal.window.health.accessible.label.services.all.running = dịch vụ: tất cả đang chạy

journal.window.health.accessible.label.services.need.attention = dịch vụ: cần bạn xem

journal.window.health.accessible.label.services.status.unavailable = dịch vụ: không có sẵn trạng thái

journal.window.health.accessible.label.services.warning = dịch vụ: cảnh báo

journal.window.health.accessible.label.stale = đã cũ

journal.window.health.accessible.label.stale.not.responding = đã cũ, không phản hồi

journal.window.health.accessible.name.health.loading = trạng thái: đang tải

journal.window.health.accessible.name.health.summary.metrics = số liệu tóm tắt trạng thái

journal.window.health.accessible.name.queues.loading = hàng chờ: đang tải

journal.window.health.accessible.name.schedules.loading = lịch chạy: đang tải

journal.window.health.accessible.name.services.loading = dịch vụ: đang tải

journal.window.health.accessible.name.set.aside.work.pages = trang công việc đã để riêng

journal.window.health.accessible.name.status.loading = trạng thái: đang tải

journal.window.health.accessible.name.status.summary.metrics = số liệu tóm tắt trạng thái

journal.window.health.accessible.name.tasks.loading = tác vụ: đang tải

journal.window.health.accessible.name.thinking.loading = suy nghĩ: đang tải

journal.window.health.action.a.required.field.is.missing = thiếu trường bắt buộc.

journal.window.health.action.import.retry.from.stage.stage.will.be.available.in = tính năng thử nhập lại từ giai đoạn{ $slot1 }{ $stage }{ $slot2 }sẽ có trong bản cập nhật sau

journal.window.health.action.import.retry.will.be.available.in.a.future.update = tính năng thử nhập lại sẽ có trong bản cập nhật sau

journal.window.health.action.missing.day = thiếu { $slot1 }

journal.window.health.action.missing.import.id = thiếu { $slot1 }

journal.window.health.action.missing.unit = thiếu { $slot1 }

journal.window.health.action.no.model.is.chosen.yet.choose.one.in.thinking = chưa chọn mô hình nào. chọn trong màn hình suy nghĩ, rồi thử lại.

journal.window.health.action.one.of.those.values.couldn.t.be.used = không dùng được một trong các giá trị đó.

journal.window.health.action.pause.backfill.save.failed = hiện không lưu được cài đặt đó.

journal.window.health.action.reprocess.failed.cause = không xử lý lại được:{ $slot1 }{ $cause }

journal.window.health.action.retry.identity.invalid = mã định danh thử lại không hợp lệ

journal.window.health.action.retry.record.unrecognized = bản ghi thử lại không nhận diện được

journal.window.health.action.saved.request.could.not.be.read = không đọc được yêu cầu đã lưu

journal.window.health.action.that.day.couldn.t.be.used = không dùng được ngày đó.

journal.window.health.action.that.work.has.changed.since.this.list.was.checked = công việc đó đã thay đổi kể từ lần kiểm tra danh sách này. đang làm mới trạng thái.

journal.window.health.action.that.work.is.no.longer.set.aside = công việc đó không còn được để riêng

journal.window.health.action.the.background.service.could.not.be.reached.the.safety = không kết nối được dịch vụ nền. vẫn đang tạm giữ để an toàn.

journal.window.health.action.the.retry.could.not.be.checked = không kiểm tra được lần thử lại.

journal.window.health.action.the.safety.hold.is.still.in.place.checking.the = vẫn đang tạm giữ để an toàn. đang kiểm tra lại trạng thái nhật ký.

journal.window.health.action.the.source.still.cannot.be.read.as.usable.media = vẫn không đọc được tệp phương tiện dùng được từ nguồn này. thay nguồn trước khi thử lại

journal.window.health.action.this.work.is.still.held.after.checking.its.source = công việc này vẫn đang bị tạm giữ sau khi kiểm tra nguồn

journal.window.health.action.unknown.reprocess.flavor = loại xử lý lại không rõ

journal.window.health.action.you.can.only.reprocess.past.days.today.and.future = bạn chỉ có thể xử lý lại những ngày đã qua. hôm nay và những ngày sắp tới chưa sẵn sàng.

journal.window.health.action.your.request.is.saved.it.will.run.when.your = đã lưu yêu cầu. yêu cầu sẽ chạy khi dịch vụ nền của nhật ký khởi động.

journal.window.health.action.your.retry.request.is.saved.the.journal.will.check = đã lưu yêu cầu thử lại. nhật ký sẽ kiểm tra công việc này trước khi thử lại.

journal.window.health.agent.errors.many = lỗi hôm nay

journal.window.health.agent.errors.one = lỗi hôm nay

journal.window.health.backlog.action.process.now = ưu tiên ngày này

journal.window.health.backlog.action.redo.scratch = làm lại bài tổng hợp

journal.window.health.backlog.bucket.description = những ngày này không tự xong được. mỗi ngày đều cho biết trạng thái hiện tại.

journal.window.health.backlog.bucket.heading = những ngày cần giúp

journal.window.health.backlog.catching.up.day = { $day } vẫn đang xử lý phần còn chờ →

journal.window.health.backlog.confirm.redo.scratch = làm lại cả ngày này từ đầu? thao tác này làm lại cả những phần đã xong nên sẽ mất nhiều thời gian hơn.

journal.window.health.backlog.day.badge = bị kẹt

journal.window.health.backlog.media.error = hiện không kiểm tra được tệp phương tiện đang chờ.

journal.window.health.backlog.media.segments = { $quantity ->
   *[other] { $count } đoạn đang chờ xử lý tệp phương tiện
}

journal.window.health.backlog.queued.feedback = đã lưu yêu cầu; việc hôm nay được ưu tiên trước

journal.window.health.backlog.scope = những ngày gần đây

journal.window.health.backlog.search.edges.failed = không hoàn tất được việc cập nhật kết nối cho tìm kiếm sau nhiều lần thử.

journal.window.health.backlog.search.prune.guarded = { $quantity ->
   *[other] { $gone } / { $indexed } ngày đã lập chỉ mục hiện không có trong nhật ký của bạn, và tìm kiếm vẫn giữ các mục của những ngày đó.
}

journal.window.health.backlog.search.prune.guarded.generic = tìm kiếm vẫn giữ các mục cho những ngày hiện không có trong nhật ký của bạn.

journal.window.health.backlog.search.review.integrity = xem lại trong phần tính toàn vẹn của nhật ký

journal.window.health.backlog.verdict.scoped = { $scope }: { $verdict }

journal.window.health.backlog.verdict.with.waiting.link = { $verdict } { $waiting_link_start }xem phần đang chờ →{ $waiting_link_end }

journal.window.health.brain.brain.record.unavailable = không có sẵn bản ghi bộ não

journal.window.health.brain.check.again = kiểm tra lại

journal.window.health.brain.thinking.status.unavailable = trạng thái suy nghĩ không có sẵn

journal.window.health.brain.unknown = không rõ

journal.window.health.button.label.allow.older.work = cho phép xử lý việc cũ hơn

journal.window.health.button.label.back.to.dashboard = ← quay lại trang tổng quan

journal.window.health.button.label.check.again = kiểm tra lại

journal.window.health.button.label.clear = xóa

journal.window.health.button.label.export = xuất

journal.window.health.button.label.follow = theo dòng mới nhất

journal.window.health.button.label.next = tiếp

journal.window.health.button.label.previous = trước

journal.window.health.button.label.try.again = thử lại

journal.window.health.capture.audio.quiet = yên lặng

journal.window.health.capture.audio.sounds = { $quantity ->
   *[other] đã ghi nhận { $count } âm thanh
}

journal.window.health.capture.audio.sounds.saving = { $quantity ->
   *[other] đã ghi nhận { $count } âm thanh · đang lưu
}

journal.window.health.capture.screen.displays = { $quantity ->
   *[other] đang nhận { $count } màn hình, ~{ $minute_quantity ->
       *[other] { $minutes } phút
    }
}

journal.window.health.capture.terminal.snapshots = { $quantity ->
   *[other] đang thêm { $count } bản chụp, ~{ $minute_quantity ->
       *[other] { $minutes } phút
    }
}

journal.window.health.device.activity.last.added = thêm lần cuối { $age }

journal.window.health.device.activity.last.reported = báo về lần cuối { $age }

journal.window.health.device.activity.paired = đã ghép nối { $age }

journal.window.health.device.capture.idle = { $seconds_quantity ->
   *[other] đang rảnh: { $seconds } giây
}

journal.window.health.device.capture.offline.adding = { $device } đang thêm vào nhật ký của bạn.

journal.window.health.device.capture.offline.last.added = { $device } thêm vào nhật ký của bạn lần cuối { $age }.

journal.window.health.device.delivery.last.known = gần nhất biết được: { $status }

journal.window.health.device.delivery.unavailable = không kiểm tra được trạng thái gửi.

journal.window.health.device.delivery.unavailable.checked = không kiểm tra được trạng thái gửi. lần kiểm tra thành công gần nhất: { $checked_at }.

journal.window.health.device.delivery.unavailable.checked.rows = không kiểm tra được trạng thái gửi. lần kiểm tra thành công gần nhất: { $checked_at }. các hàng bên dưới hiện lần kiểm tra đó.

journal.window.health.device.delivery.unavailable.rows = không kiểm tra được trạng thái gửi. các hàng bên dưới hiện lần kiểm tra đó.

journal.window.health.device.processing.queued = { $queue_quantity ->
   *[other] đang xếp hàng: { $queued }
}

journal.window.health.device.processing.running.and.queued = { $running_quantity ->
   *[other] đang chạy ({ $running }, +{ $queue_quantity ->
       *[other] { $queued } đang xếp hàng
    })
}

journal.window.health.device.processing.running.count = { $running_quantity ->
   *[other] đang chạy ({ $running })
}

journal.window.health.device.processing.running.with.queue = { $queue_quantity ->
   *[other] đang chạy (+{ $queued } đang xếp hàng)
}

journal.window.health.device.source.technical.details = chi tiết kỹ thuật: { $source }

journal.window.health.device.upload.count = { $quantity ->
   *[other] { $count } tệp tải lên bị từ chối
}

journal.window.health.device.upload.count.since = { $quantity ->
   *[other] { $count } tệp tải lên bị từ chối từ { $day }
}

journal.window.health.device.upload.count.source = { $quantity ->
   *[other] { $source }: { $count } tệp tải lên bị từ chối
}

journal.window.health.device.upload.count.source.since = { $quantity ->
   *[other] { $source }: { $count } tệp tải lên bị từ chối từ { $day }
}

journal.window.health.device.upload.reason.code = mã lý do: { $code }

journal.window.health.device.upload.unknown = một tệp tải lên bị từ chối

journal.window.health.device.upload.unknown.since = một tệp tải lên bị từ chối từ { $day }

journal.window.health.device.upload.unknown.source = { $source }: một tệp tải lên bị từ chối

journal.window.health.device.upload.unknown.source.since = { $source }: một tệp tải lên bị từ chối từ { $day }

journal.window.health.devices.recently.quiet = yên ắng gần đây

journal.window.health.disclosure.label.inspection.details = chi tiết kiểm tra

journal.window.health.disclosure.label.review.items.on.hold = xem lại mục đã để riêng

journal.window.health.errors.advice.import = không nhập được. kiểm tra tệp nguồn rồi thử lại, hoặc { $log_link_start }xem log trình nhập tệp{ $log_link_end }.

journal.window.health.errors.advice.import.stage = không nhập được tại { $stage }. kiểm tra tệp nguồn rồi thử lại, hoặc { $log_link_start }xem log trình nhập tệp{ $log_link_end }.

journal.window.health.errors.advice.service = đã ghi nhận lỗi dịch vụ. { $log_link_start }xem log trình quản lý hệ thống{ $log_link_end } để biết chi tiết.

journal.window.health.errors.advice.thinking = lỗi suy nghĩ thường tự hết ở lần chạy sau. { $log_link_start }xem log môi trường chạy mô hình{ $log_link_end } để biết chi tiết.

journal.window.health.errors.filter.day = đang hiện lỗi ngày { $day }

journal.window.health.errors.filter.day.talent = đang hiện lỗi ngày { $day } cho { $talent }

journal.window.health.errors.filter.today = đang hiện lỗi hôm nay

journal.window.health.errors.filter.today.talent = đang hiện lỗi hôm nay cho { $talent }

journal.window.health.glance.catching.up = { $quantity ->
   *[other] đang xử lý phần còn chờ cho { $count } tác vụ trong nền. cập nhật lần cuối { $age }.
}

journal.window.health.glance.checkin.stale = một lần chạy nhật ký trên { $run } đã ngừng báo về cho nhật ký của bạn.

journal.window.health.glance.checkins.stale = { $quantity ->
   *[other] { $count } lần chạy nhật ký đã ngừng báo về cho nhật ký của bạn: { $runs }.
}

journal.window.health.glance.device.failing = nhật ký không chấp nhận được tệp tải lên từ { $device }.

journal.window.health.glance.device.security = ứng dụng solstone trên { $device } cần bản cập nhật bảo mật.

journal.window.health.glance.device.silent = { $device } chưa thêm gì vào nhật ký của bạn trong { $age }.

journal.window.health.glance.device.silent.no.age = { $device } gần đây chưa thêm gì vào nhật ký của bạn.

journal.window.health.glance.devices.count.many = { $quantity ->
   *[other] { $count } thiết bị đang thêm vào nhật ký của bạn.
}

journal.window.health.glance.devices.empty.no.devices.are.paired.yet = chưa ghép nối thiết bị nào.

journal.window.health.glance.devices.failing = { $quantity ->
   *[other] nhật ký không chấp nhận được tệp tải lên từ { $count } thiết bị: { $devices }.
}

journal.window.health.glance.devices.inspect = kiểm tra thiết bị

journal.window.health.glance.devices.manage.manage.in.network = quản lý trong trang kết nối mạng →

journal.window.health.glance.devices.not.adding.recently = cần bạn xem

journal.window.health.glance.devices.pair.pair.a.device = ghép nối thiết bị →

journal.window.health.glance.devices.security = { $quantity ->
   *[other] ứng dụng solstone trên { $count } thiết bị cần bản cập nhật bảo mật: { $devices }.
}

journal.window.health.glance.devices.see.see.your.devices.in.network = xem thiết bị của bạn trong trang kết nối mạng →

journal.window.health.glance.devices.silent = { $quantity ->
   *[other] { $count } thiết bị gần đây chưa thêm gì vào nhật ký của bạn: { $devices }.
}

journal.window.health.glance.glance.checking.checking.where.your.journal.stands = đang kiểm tra tình trạng nhật ký của bạn…

journal.window.health.glance.glance.client.one.of.your.devices.hasn.t = một trong các thiết bị của bạn gần đây chưa kết nối tới nhật ký.

journal.window.health.glance.glance.devices.delivery.from.some.of.your.devices = hiện không rõ tình trạng gửi từ một số thiết bị của bạn.

journal.window.health.glance.glance.devices.your.devices.delivery.status.is.unavailable = hiện không có sẵn trạng thái gửi của thiết bị.

journal.window.health.glance.glance.services.the.journal.s.services.couldn.t = không kết nối được các dịch vụ của nhật ký. kiểm tra xem nhật ký có đang chạy không.

journal.window.health.glance.glance.work.queued.work.status.is.unavailable.right = hiện không có sẵn trạng thái công việc đang xếp hàng.

journal.window.health.glance.glance.work.some.queued.work.is.on.hold = một số công việc đang xếp hàng bị tạm giữ để kiểm tra an toàn.

journal.window.health.glance.integrity.action = xem lại tính toàn vẹn

journal.window.health.glance.integrity.attention = { $quantity ->
   *[other] { $count } sự cố toàn vẹn của nhật ký cần bạn xem.
}

journal.window.health.glance.integrity.incomplete = lần kiểm tra tính toàn vẹn gần nhất không hoàn tất.

journal.window.health.glance.integrity.unavailable = không đọc được kết quả kiểm tra tính toàn vẹn gần nhất.

journal.window.health.glance.observe.local.your.journal.s.computer.isn.t = máy tính chạy nhật ký của bạn chưa báo về.

journal.window.health.glance.observe.unknown.can.t.identify.your.journal.s = chưa xác định được máy tính chạy nhật ký của bạn.

journal.window.health.glance.service.attention = 1 dịch vụ cần bạn xem: { $services }.

journal.window.health.glance.services.attention = { $quantity ->
   *[other] { $count } dịch vụ cần bạn xem: { $services }.
}

journal.window.health.glance.work.retry = { $quantity ->
   *[other] có thể thử lại { $count } mục đã để riêng.
}

journal.window.health.heading.checking.device.activity = đang kiểm tra hoạt động thiết bị…

journal.window.health.heading.device.activity.is.unavailable.right.now = hiện không có sẵn thông tin về hoạt động của thiết bị.

journal.window.health.heading.health.state.couldn.t.be.loaded = không tải được tình trạng

journal.window.health.heading.no.device.is.reporting.live.activity = hiện không có thiết bị nào báo hoạt động trực tiếp.

journal.window.health.heading.no.devices.are.linked.to.your = chưa có thiết bị nào liên kết với nhật ký của bạn.

journal.window.health.heading.status.state.couldn.t.be.loaded = không tải được trạng thái

journal.window.health.history.caught.up.since = lịch sử đã xử lý xong, ngược về đến { $day }

journal.window.health.history.cost.consent = hoàn tất { $recordings } đoạn cũ hơn, { $day_outputs } kết quả theo ngày và { $activities } hoạt động sẽ dùng mô hình bạn đã chọn và có thể phát sinh phí từ nhà cung cấp của bạn. việc hôm nay được ưu tiên trước.

journal.window.health.history.left.excluded = những con số này không gồm bản nhập, mục đã để riêng và tuần qua.

journal.window.health.history.left.outputs = { $quantity ->
   *[other] còn { $count } kết quả theo ngày
}

journal.window.health.history.left.segments = { $quantity ->
   *[other] còn { $count } đoạn
}

journal.window.health.history.rate.hourly = khoảng { $rate } mỗi giờ

journal.window.health.history.summary.current = các ngày đến { $through_day }: { $metrics }.

journal.window.health.history.summary.stale = ở lần kiểm tra gần nhất, các ngày đến { $through_day }: { $metrics }.

journal.window.health.importer.open.import = mở bản nhập

journal.window.health.integrity.action.check.from.start = kiểm tra từ đầu

journal.window.health.integrity.action.check.now = kiểm tra ngay

journal.window.health.integrity.action.checking = đang kiểm tra…

journal.window.health.integrity.action.failed = hiện không hoàn tất được thao tác đó. thử lại.

journal.window.health.integrity.action.finish.check = kiểm tra tiếp

journal.window.health.integrity.action.run.check.now = chạy kiểm tra ngay

journal.window.health.integrity.action.verify.originals = xác minh tệp gốc

journal.window.health.integrity.action.verifying.originals = đang xác minh tệp gốc…

journal.window.health.integrity.action.working = đang xử lý…

journal.window.health.integrity.badge.incomplete = chưa hoàn tất

journal.window.health.integrity.badge.maintenance = bảo trì

journal.window.health.integrity.badge.needs.attention = cần bạn xem

journal.window.health.integrity.badge.not.checked = chưa kiểm tra

journal.window.health.integrity.badge.ok = ok

journal.window.health.integrity.badge.unavailable = không có sẵn

journal.window.health.integrity.check.failed = hiện không chạy được kiểm tra tính toàn vẹn. thử lại.

journal.window.health.integrity.coverage.body = kiểm tra cài đặt, bản ghi thực thể và khía cạnh đã ngừng dùng, định nghĩa khía cạnh, từng dòng của tệp bản chép lời và log đã lưu, trạng thái chỉ mục tìm kiếm, tệp đến đã để riêng, dung lượng ổ đĩa, và xem các tệp gốc dự kiến có còn đó và không trống hay không. chạy "xác minh tệp gốc" để đối chiếu mã kiểm tra đã lưu trên ổ đĩa.

journal.window.health.integrity.coverage.trigger = kiểm tra này bao gồm những gì

journal.window.health.integrity.details.trigger = chi tiết

journal.window.health.integrity.facets.activities = { $quantity ->
   *[other] { $count } hoạt động
}

journal.window.health.integrity.facets.body = thêm một khía cạnh sẽ đưa khía cạnh đó trở lại các màn hình của bạn. chuyển vào thùng rác sẽ chuyển cả mọi thứ lưu bên trong, và bạn có thể lấy lại từ thùng rác cho đến ngày xóa hẳn.

journal.window.health.integrity.facets.files = { $quantity ->
   *[other] { $count } tệp
}

journal.window.health.integrity.facets.fold = { $quantity ->
   *[other] { $count } thư mục khía cạnh còn sót lại
}

journal.window.health.integrity.facets.leftover.body = { $quantity ->
   *[other] nhật ký đã tạo thư mục này khi không xếp được hoạt động vào khía cạnh nào của bạn. bạn có thể giữ nguyên. chuyển vào thùng rác sẽ chuyển cả mọi thứ bên trong, và bạn có thể lấy lại từ thùng rác cho đến ngày xóa hẳn.
}

journal.window.health.integrity.facets.leftover.confirm.body = thao tác này sẽ chuyển thư mục "{ $facet }" cùng mọi thứ bên trong vào thùng rác. bản chép lời hàng ngày và tệp gốc của bạn vẫn còn nguyên vẹn, và bạn có thể lấy lại thư mục này cho đến ngày xóa hẳn.

journal.window.health.integrity.facets.leftover.move.all = { $quantity ->
   *[other] cả { $count } hoạt động
}

journal.window.health.integrity.facets.leftover.move.changed = "{ $facet }" đã thay đổi hoặc đã tắt tiếng nên chưa chuyển gì cả. hãy chọn lại khía cạnh.

journal.window.health.integrity.facets.leftover.move.confirm.action = chuyển đến "{ $facet }"

journal.window.health.integrity.facets.leftover.move.confirm.body = thư mục và các tệp khác trong đó vẫn nằm nguyên chỗ cũ. tác nhân nào được phép đọc "{ $facet }" sẽ đọc được những gì bạn chuyển đến đó. tác nhân không nhận thêm quyền truy cập mới vào bản chép lời của bạn. sau này bạn không thể chuyển các hoạt động này sang khía cạnh khác.

journal.window.health.integrity.facets.leftover.move.confirm.cancel = giữ nguyên

journal.window.health.integrity.facets.leftover.move.confirm.title = { $quantity ->
   *[other] chuyển { $count } hoạt động đến "{ $facet }"?
}

journal.window.health.integrity.facets.leftover.move.conflicts = { $quantity ->
   *[other] { $count } hoạt động vẫn ở lại trong thư mục, thường vì "{ $facet }" đã có hoạt động cùng loại vào cùng thời điểm. bạn có thể để lại đó.
}

journal.window.health.integrity.facets.leftover.move.done = { $quantity ->
   *[other] đã chuyển { $count } hoạt động đến "{ $facet }". thư mục và các tệp khác vẫn còn ở đây.
}

journal.window.health.integrity.facets.leftover.move.facet.choose = chọn khía cạnh

journal.window.health.integrity.facets.leftover.move.facet.label = chuyển đến

journal.window.health.integrity.facets.leftover.move.facet.missing = chọn khía cạnh trước.

journal.window.health.integrity.facets.leftover.move.facet.none = chưa có khía cạnh nào nhận được hoạt động. thêm hoặc bật tiếng một khía cạnh trong cài đặt.

journal.window.health.integrity.facets.leftover.move.gone = thư mục này đã thay đổi sau lần kiểm tra trước. kiểm tra lại để xem hiện có gì bên trong.

journal.window.health.integrity.facets.leftover.move.hidden = { $day } · đã ẩn

journal.window.health.integrity.facets.leftover.move.like = chuyển hoạt động đến "{ $facet }"

journal.window.health.integrity.facets.leftover.move.load.failed = không liệt kê được hoạt động trong thư mục này. thử lại, và nếu lỗi vẫn tiếp diễn, hãy tìm trợ giúp.

journal.window.health.integrity.facets.leftover.move.none.chosen = chọn ít nhất một hoạt động trước.

journal.window.health.integrity.facets.leftover.move.none.left = không còn hoạt động nào trong thư mục này.

journal.window.health.integrity.facets.leftover.move.open = chuyển hoạt động đến khía cạnh

journal.window.health.integrity.facets.leftover.move.submit = chuyển hoạt động

journal.window.health.integrity.facets.leftover.move.unfinished = không chuyển xong, và một số hoạt động có thể nằm ở cả hai nơi. chuyển phần còn lại đến "{ $facet }" lần nữa. nếu lỗi vẫn tiếp diễn, hãy tìm trợ giúp.

journal.window.health.integrity.facets.leftover.move.unread = { $quantity ->
   *[other] { $count } ngày trong thư mục này có bản ghi bị hỏng nên không chuyển được hoạt động của ngày đó.
}

journal.window.health.integrity.facets.leftover.name = thư mục "{ $folder }"

journal.window.health.integrity.facets.leftover.title = { $quantity ->
   *[other] { $count } thư mục do nhật ký tạo
}

journal.window.health.integrity.facets.like = có tên giống khía cạnh "{ $facet }" của bạn

journal.window.health.integrity.facets.like.muted = có tên giống khía cạnh đang tắt tiếng "{ $facet }" của bạn

journal.window.health.integrity.facets.newest = mới nhất { $day }

journal.window.health.integrity.facets.title = { $quantity ->
   *[other] { $count } khía cạnh trong nhật ký chưa có trong cài đặt
}

journal.window.health.integrity.finding.checksum.mismatch.body.import = tệp nhập được giữ này không còn khớp với mã kiểm tra đã lưu khi đưa vào. khôi phục một bản sao từ bản sao lưu hoặc nhập lại tệp nguồn.

journal.window.health.integrity.finding.checksum.mismatch.body.segment = tệp gốc này không còn khớp với mã kiểm tra đã lưu khi đưa vào. khôi phục một bản sao từ bản sao lưu nếu có, hoặc chuyển tệp đã đổi vào thùng rác và vẫn giữ nguyên bản chép lời hay văn bản đã lưu.

journal.window.health.integrity.finding.checksum.mismatch.title = tệp gốc đã thay đổi trên ổ đĩa

journal.window.health.integrity.finding.damaged.core.body.config = không đọc được trọn vẹn tệp cài đặt chính của nhật ký. khôi phục từ bản sao lưu nếu có.

journal.window.health.integrity.finding.damaged.core.body.entities.retired = không đọc được trọn vẹn bản ghi các thực thể đã gộp và đã xóa. khôi phục từ bản sao lưu nếu có.

journal.window.health.integrity.finding.damaged.core.body.facet = không đọc được trọn vẹn tệp định nghĩa khía cạnh. khôi phục từ bản sao lưu hoặc xem lại khía cạnh trong cài đặt.

journal.window.health.integrity.finding.damaged.core.body.facets.retired = không đọc được trọn vẹn bản ghi các khía cạnh đã gộp và đã đổi tên. khôi phục từ bản sao lưu nếu có.

journal.window.health.integrity.finding.damaged.core.body.other = không đọc được trọn vẹn một bản ghi của nhật ký. khôi phục từ bản sao lưu nếu có.

journal.window.health.integrity.finding.damaged.core.title = không đọc được tệp bản ghi của nhật ký

journal.window.health.integrity.finding.damaged.transcript.action = { $quantity ->
   *[other] để riêng dòng bị hỏng
}

journal.window.health.integrity.finding.damaged.transcript.body.kept = { $valid_quantity ->
   *[other] { $valid } dòng đọc được vẫn còn nguyên vẹn.
}

journal.window.health.integrity.finding.damaged.transcript.body.kept.tail = { $valid_quantity ->
   *[other] bị hỏng ở cuối tệp. { $valid } dòng đọc được vẫn còn nguyên vẹn.
}

journal.window.health.integrity.finding.damaged.transcript.body.none = không tìm thấy dòng nào đọc được trong tệp này.

journal.window.health.integrity.finding.damaged.transcript.confirm.action = để riêng

journal.window.health.integrity.finding.damaged.transcript.confirm.body = { $quantity ->
   *[other] nhật ký sẽ chuyển dòng bị hỏng vào một tệp đi kèm trong cùng thư mục và giữ nguyên mọi dòng hợp lệ. không có gì bị xóa.
}

journal.window.health.integrity.finding.damaged.transcript.confirm.title = { $quantity ->
   *[other] để riêng { $count } dòng bị hỏng?
}

journal.window.health.integrity.finding.damaged.transcript.detail = { $path } · { $damaged } bị hỏng · { $valid } hợp lệ

journal.window.health.integrity.finding.damaged.transcript.done = { $quantity ->
   *[other] đã chuyển dòng bị hỏng vào tệp đi kèm.
}

journal.window.health.integrity.finding.damaged.transcript.title = { $quantity ->
   *[other] { $count } dòng bị hỏng trong tệp bản chép lời hoặc log đã lưu
}

journal.window.health.integrity.finding.heal.recurrence.body = phải sửa lặp đi lặp lại có thể là dấu hiệu ổ đĩa chứa nhật ký đang lỗi hoặc một chương trình khác đang đồng bộ cùng thư mục. hãy kiểm tra lỗi ổ đĩa và đảm bảo thư mục nhật ký không nằm trong thư mục đồng bộ đám mây.

journal.window.health.integrity.finding.heal.recurrence.title = nhật ký phải tự sửa nhiều hơn một lần trong tuần này

journal.window.health.integrity.finding.low.disk.body = { $free } trống (đã dùng { $used }%). bản ghi âm và video mới, cùng cập nhật tìm kiếm, có thể bị đứng nếu ổ đĩa đầy.

journal.window.health.integrity.finding.low.disk.body.short = bản ghi âm và video mới, cùng cập nhật tìm kiếm, có thể bị đứng nếu ổ đĩa đầy.

journal.window.health.integrity.finding.low.disk.title = ổ đĩa chứa nhật ký sắp hết dung lượng

journal.window.health.integrity.finding.missing.original.action = ghi nhận là thiếu

journal.window.health.integrity.finding.missing.original.body = tệp gốc này không có trên ổ đĩa và không có ghi nhận gỡ nào. bản chép lời hay văn bản đã lưu vẫn còn nguyên vẹn.

journal.window.health.integrity.finding.missing.original.confirm.action = ghi nhận là thiếu

journal.window.health.integrity.finding.missing.original.confirm.body = thao tác này sẽ bỏ cảnh báo cho mục này và ghi nhận tệp gốc bị thiếu trên ổ đĩa. bản chép lời hay văn bản đã lưu vẫn còn nguyên vẹn, và phần lưu trữ vẫn tính tệp là thiếu mà không có bản ghi xóa.

journal.window.health.integrity.finding.missing.original.confirm.title = ghi nhận tệp gốc này là thiếu?

journal.window.health.integrity.finding.missing.original.done = đã ghi nhận tệp gốc là thiếu.

journal.window.health.integrity.finding.missing.original.title = tệp gốc bị thiếu mà không có bản ghi xóa

journal.window.health.integrity.finding.quarantined.ingest.body = nhật ký đã để riêng tệp đến này vì không xếp tự động được. tải xuống bản sao để kiểm tra, hoặc chuyển vào thùng rác.

journal.window.health.integrity.finding.quarantined.ingest.confirm.body = thao tác này sẽ chuyển { $file } vào thùng rác, nơi bạn có thể lấy lại cho đến ngày xóa hẳn.

journal.window.health.integrity.finding.quarantined.ingest.confirm.title = chuyển tệp đã để riêng vào thùng rác?

journal.window.health.integrity.finding.quarantined.ingest.done = đã chuyển tệp đã để riêng vào thùng rác.

journal.window.health.integrity.finding.quarantined.ingest.download = tải xuống bản sao

journal.window.health.integrity.finding.quarantined.ingest.title = tệp đến đã để riêng

journal.window.health.integrity.finding.quarantined.ingest.trash = chuyển vào thùng rác

journal.window.health.integrity.finding.search.action.clear.removed = xóa các mục tìm kiếm đã gỡ

journal.window.health.integrity.finding.search.action.rebuild = dựng lại tìm kiếm

journal.window.health.integrity.finding.search.action.update = cập nhật tìm kiếm ngay

journal.window.health.integrity.finding.search.body.check.overdue = chạy cập nhật tìm kiếm để tìm kiếm luôn theo kịp các thay đổi và lần gỡ gần đây.

journal.window.health.integrity.finding.search.body.edges.failed = tìm kiếm toàn văn vẫn hoạt động, nhưng không cập nhật được kết nối sau nhiều lần thử.

journal.window.health.integrity.finding.search.body.newer.generation = cập nhật nhật ký để tìm kiếm tiếp tục cập nhật chỉ mục này.

journal.window.health.integrity.finding.search.body.prune.guarded = nhiều ngày biến mất cùng lúc nên tìm kiếm vẫn giữ các mục của những ngày đó phòng khi ổ đĩa chưa kết nối. hãy xóa các mục đó khi bạn chắc chắn những ngày đó đã được gỡ có chủ ý.

journal.window.health.integrity.finding.search.body.rebuild = dựng lại tìm kiếm từ nhật ký trong nền. tìm kiếm sẽ chưa đầy đủ cho đến khi xong, và không có gì trong nhật ký thay đổi.

journal.window.health.integrity.finding.search.body.repeated.rebuild = phải dựng lại lặp đi lặp lại có thể là dấu hiệu ổ đĩa chứa nhật ký đang lỗi hoặc một chương trình khác đang đồng bộ cùng thư mục. hãy kiểm tra lỗi ổ đĩa và đảm bảo thư mục nhật ký không nằm trong thư mục đồng bộ đám mây.

journal.window.health.integrity.finding.search.queued = đã xếp hàng cập nhật tìm kiếm trong nền. bạn có thể rời màn hình này.

journal.window.health.integrity.finding.search.running = đang có một lượt cập nhật tìm kiếm chạy.

journal.window.health.integrity.finding.search.title.check.overdue = lượt kiểm tra tìm kiếm hàng ngày gần đây chưa xong

journal.window.health.integrity.finding.search.title.edges.failed = không hoàn tất được cập nhật kết nối cho tìm kiếm

journal.window.health.integrity.finding.search.title.newer.generation = chỉ mục tìm kiếm do một phiên bản mới hơn của nhật ký ghi

journal.window.health.integrity.finding.search.title.prune.guarded = tìm kiếm vẫn giữ các mục cho những ngày đã gỡ

journal.window.health.integrity.finding.search.title.rebuild = không cập nhật xong tìm kiếm

journal.window.health.integrity.finding.search.title.repeated.rebuild = tìm kiếm phải tự dựng lại nhiều hơn một lần trong tuần này

journal.window.health.integrity.finding.trash.original.action = chuyển tệp gốc vào thùng rác

journal.window.health.integrity.finding.trash.original.confirm.action = chuyển vào thùng rác

journal.window.health.integrity.finding.trash.original.confirm.body = thao tác này sẽ chuyển { $file } vào thùng rác, nơi bạn có thể lấy lại cho đến ngày xóa hẳn. bản chép lời hay văn bản đã lưu vẫn còn nguyên vẹn.

journal.window.health.integrity.finding.trash.original.confirm.title = chuyển tệp gốc vào thùng rác?

journal.window.health.integrity.finding.trash.original.done = đã chuyển tệp gốc vào thùng rác.

journal.window.health.integrity.finding.trash.original.not.damaged = chưa chuyển gì cả. nhật ký đã kiểm tra lại { $file } và không xác nhận được tệp bị hỏng.

journal.window.health.integrity.finding.trash.original.not.damaged.unlisted = chưa chuyển gì cả. nhật ký đã kiểm tra lại { $file } và không xác nhận được tệp bị hỏng, nên đã bỏ khỏi danh sách này.

journal.window.health.integrity.finding.undeclared.facet.action.add = thêm vào cài đặt

journal.window.health.integrity.finding.undeclared.facet.action.trash = chuyển vào thùng rác

journal.window.health.integrity.finding.undeclared.facet.added = đã thêm "{ $facet }" vào cài đặt.

journal.window.health.integrity.finding.undeclared.facet.confirm.body = thao tác này sẽ chuyển khía cạnh "{ $facet }" cùng mọi thứ lưu bên trong vào thùng rác. bản chép lời hàng ngày và tệp gốc của bạn vẫn còn nguyên vẹn, và bạn có thể lấy lại từ thùng rác cho đến ngày xóa hẳn.

journal.window.health.integrity.finding.undeclared.facet.confirm.title = chuyển "{ $facet }" vào thùng rác?

journal.window.health.integrity.finding.undeclared.facet.trashed = đã chuyển "{ $facet }" vào thùng rác.

journal.window.health.integrity.finding.zero.byte.body = tệp gốc này có 0 byte trên ổ đĩa nên không có gì để mở. khôi phục một bản sao từ bản sao lưu nếu có, hoặc chuyển vào thùng rác. bản chép lời hay văn bản đã lưu vẫn còn nguyên vẹn.

journal.window.health.integrity.finding.zero.byte.body.stays = tệp này có 0 byte trên ổ đĩa nên không có gì để mở. tệp này không phải bản gốc nhật ký giữ cho đoạn này nên không chuyển vào thùng rác từ đây được. khôi phục một bản sao từ bản sao lưu nếu có.

journal.window.health.integrity.finding.zero.byte.title = tệp trống

journal.window.health.integrity.heading = tính toàn vẹn của nhật ký

journal.window.health.integrity.headline.incomplete = lượt kiểm tra tính toàn vẹn không hoàn tất.

journal.window.health.integrity.headline.maintenance = { $quantity ->
   *[other] { $count } mục bảo trì cần xem lại.
}

journal.window.health.integrity.headline.needs.attention = { $quantity ->
   *[other] { $count } sự cố toàn vẹn cần bạn xem.
}

journal.window.health.integrity.headline.needs.attention.incomplete = { $quantity ->
   *[other] đến giờ tìm thấy { $count } sự cố toàn vẹn. { $total_quantity ->
       *[other] kiểm tra dừng ở { $checked } / { $total } ngày.
    }
}

journal.window.health.integrity.headline.needs.attention.unreadable = { $quantity ->
   *[other] tìm thấy { $count } sự cố toàn vẹn, và không đọc được { $unreadable_quantity ->
       *[other] { $unreadable } ngày.
    }
}

journal.window.health.integrity.headline.not.checked = chưa chạy lần kiểm tra tính toàn vẹn nào.

journal.window.health.integrity.headline.ok.checksums.full = các bản ghi của nhật ký có vẻ nguyên vẹn, và các bản gốc đã xác minh đều khớp.

journal.window.health.integrity.headline.ok.checksums.partial = các bản ghi của nhật ký có vẻ nguyên vẹn, và các bản gốc đã xác minh đều khớp.

journal.window.health.integrity.headline.ok.routine = các bản ghi của nhật ký có vẻ nguyên vẹn.

journal.window.health.integrity.headline.unavailable = không đọc được kết quả kiểm tra tính toàn vẹn gần nhất.

journal.window.health.integrity.link.open.backup = mở trạng thái sao lưu

journal.window.health.integrity.link.open.day = mở { $day }

journal.window.health.integrity.link.open.facets = mở cài đặt khía cạnh

journal.window.health.integrity.link.open.import = mở bản nhập

journal.window.health.integrity.link.open.storage = mở cài đặt lưu trữ

journal.window.health.integrity.loading = đang kiểm tra tính toàn vẹn của nhật ký…

journal.window.health.integrity.maintenance.heading = bảo trì

journal.window.health.integrity.maintenance.show.more = { $quantity ->
   *[other] hiện thêm { $count } mục bảo trì
}

journal.window.health.integrity.meta.checked.days = { $quantity ->
   *[other] đã kiểm tra { $checked } / { $total } ngày · { $when }.
}

journal.window.health.integrity.meta.checked.none = chưa có ngày nào để kiểm tra · { $when }.

journal.window.health.integrity.meta.disk.live = kiểm tra ổ đĩa trực tiếp báo sắp hết dung lượng; chưa có kết quả kiểm tra tính toàn vẹn.

journal.window.health.integrity.meta.incomplete.both = { $total_quantity ->
   *[other] đã kiểm tra { $checked } / { $total } ngày trước khi dừng, và không đọc được { $quantity ->
       *[other] { $unreadable } ngày vì lỗi ổ đĩa hoặc lỗi quyền.
    }
}

journal.window.health.integrity.meta.incomplete.budget = { $total_quantity ->
   *[other] đã kiểm tra { $checked } / { $total } ngày trước khi hết thời gian cho phép. { $quantity ->
       *[other] { $remaining } ngày chưa được kiểm tra.
    }
}

journal.window.health.integrity.meta.incomplete.unreadable = { $total_quantity ->
   *[other] đã kiểm tra { $checked } / { $total } ngày. không đọc được { $quantity ->
       *[other] { $unreadable } ngày vì lỗi ổ đĩa hoặc lỗi quyền.
    }
}

journal.window.health.integrity.older.missing.bulk.action = ghi nhận tất cả là thiếu

journal.window.health.integrity.older.missing.bulk.confirm.body = thao tác này ghi nhận những bản gốc cũ bị thiếu này để không hiện trong danh sách nữa. bản chép lời hay văn bản đã lưu vẫn còn nguyên vẹn, và phần lưu trữ vẫn tính là thiếu mà không có bản ghi xóa.

journal.window.health.integrity.older.missing.bulk.confirm.title = { $quantity ->
   *[other] ghi nhận cả { $count } bản gốc cũ hơn là thiếu?
}

journal.window.health.integrity.older.missing.bulk.done = đã ghi nhận các bản gốc cũ hơn bị thiếu.

journal.window.health.integrity.older.missing.one.confirm.body = thao tác này ghi nhận bản gốc cũ bị thiếu này để không hiện trong danh sách nữa. bản chép lời hay văn bản đã lưu vẫn còn nguyên vẹn, và phần lưu trữ vẫn tính là thiếu mà không có bản ghi xóa.

journal.window.health.integrity.older.missing.summary = { $quantity ->
   *[other] { $count } mục cũ hơn bị thiếu tệp gốc từ trước khi bắt đầu giữ bản ghi xóa.
}

journal.window.health.integrity.older.missing.trigger = xem lại danh sách cũ hơn

journal.window.health.integrity.scope.checksums.full = { $quantity ->
   *[other] đã xác minh mã kiểm tra đã lưu của { $verified } bản gốc đang giữ · { $when }.
}

journal.window.health.integrity.scope.checksums.incomplete = { $total_quantity ->
   *[other] đã xác minh { $verified } / { $total } bản gốc đang giữ trước khi dừng · { $when }. không kiểm tra xong toàn bộ bản gốc đang giữ trong một lượt.
}

journal.window.health.integrity.scope.checksums.mismatches = { $total_quantity ->
   *[other] { $verified } / { $total } bản gốc đang giữ khớp với mã kiểm tra đã lưu · { $when }.
}

journal.window.health.integrity.scope.checksums.none = không có bản gốc đang giữ nào để xác minh · { $when }.

journal.window.health.integrity.scope.checksums.partial = { $total_quantity ->
   *[other] đã xác minh { $verified } / { $total } bản gốc đang giữ · { $when }. { $quantity ->
       *[other] { $older } tệp cũ hơn không có mã kiểm tra đã lưu nên chưa được xác minh.
    }
}

journal.window.health.integrity.scope.not.checked = nhật ký tự kiểm tra các bản ghi mỗi ngày một lần, hoặc bạn có thể chạy ngay bây giờ.

journal.window.health.integrity.scope.routine = lần kiểm tra này đọc cấu trúc bản ghi, tham chiếu, và xem các tệp gốc dự kiến có còn đó và không trống hay không. kiểm tra này không đọc lại nội dung tệp gốc.

journal.window.health.integrity.scope.unavailable = không mở được bản ghi kiểm tra đã lưu nên nhật ký hiện không xác nhận được các bản ghi có còn nguyên vẹn hay không.

journal.window.health.integrity.scope.unreadable.guidance = kiểm tra quyền thư mục nơi chứa nhật ký, rồi chạy lại kiểm tra.

journal.window.health.integrity.verify.failed = hiện không xác minh được tệp gốc. thử lại.

journal.window.health.label.review.folder.privacy = xem lại quyền riêng tư thư mục

journal.window.health.label.view.backup.details = xem chi tiết sao lưu

journal.window.health.label.view.devices = xem thiết bị

journal.window.health.label.view.queued.work = xem công việc đang xếp hàng

journal.window.health.label.view.set.aside = xem mục đã để riêng

journal.window.health.link.label.get.help = tìm trợ giúp →

journal.window.health.link.label.manage.backup = quản lý sao lưu →

journal.window.health.link.label.view.devices = xem thiết bị →

journal.window.health.local.program.requests = { $quantity ->
   *[other] { $program } · { $count } yêu cầu · { $last_seen }
}

journal.window.health.logs.a.required.field.is.missing = thiếu trường bắt buộc.

journal.window.health.logs.errors.count = { $quantity ->
   *[other] { $count } lỗi
}

journal.window.health.logs.failed.to.read.log.file = không đọc được tệp log

journal.window.health.logs.invalid.path = đường dẫn không hợp lệ

journal.window.health.logs.labels.logs.level.filter.level = mức

journal.window.health.logs.labels.logs.level.option.all.levels = mọi mức

journal.window.health.logs.labels.logs.level.option.errors.only = chỉ lỗi

journal.window.health.logs.labels.logs.level.option.info.above = info trở lên

journal.window.health.logs.labels.logs.level.option.warnings.errors = cảnh báo và lỗi

journal.window.health.logs.labels.logs.service.filter.service = dịch vụ

journal.window.health.logs.labels.logs.stream.filter.stream = luồng dữ liệu

journal.window.health.logs.lines.count = { $quantity ->
   *[other] { $count } dòng
}

journal.window.health.logs.log.file.not.found = không tìm thấy tệp log

journal.window.health.logs.missing.path.parameter = thiếu tham số { $slot1 }

journal.window.health.logs.service.collapsed = { $line_quantity ->
   *[other] ── { $service } ── ({ $lines } dòng, ★ { $error_quantity ->
       *[other] { $errors } lỗi
    })
}

journal.window.health.logs.that.file.couldn.t.be.read = không đọc được tệp đó.

journal.window.health.logs.that.file.isn.t.available = tệp đó không có sẵn.

journal.window.health.logs.that.path.couldn.t.be.used = không dùng được đường dẫn đó.

journal.window.health.observe.local.reporting = máy tính chạy nhật ký chưa báo về. đang hiện { $stream }.

journal.window.health.observe.unknown.reporting = chưa xác định được máy tính chạy nhật ký. đang hiện { $stream }.

journal.window.health.ocr.packs.explanation.failed = mở cài đặt hồ sơ để thử lại.

journal.window.health.ocr.packs.explanation.low.disk = máy tính chạy nhật ký cần khoảng { $required } trống (hiện còn { $free } trống). giải phóng dung lượng ở đó, rồi thử lại trong cài đặt hồ sơ.

journal.window.health.ocr.packs.explanation.low.disk.unknown.free = không kiểm tra được dung lượng trống trên máy tính chạy nhật ký; cần khoảng { $required } trống. kiểm tra dung lượng trống ở đó, rồi thử lại trong cài đặt hồ sơ.

journal.window.health.ocr.packs.explanation.offline = máy tính chạy nhật ký không kết nối được updates.solstone.app. đã lưu { $saved }; sẽ tự thử lại.

journal.window.health.ocr.packs.explanation.offline.manual = đã lưu { $saved }. mở cài đặt hồ sơ để thử lại khi máy tính chạy nhật ký có mạng trở lại.

journal.window.health.ocr.packs.explanation.offline.manual.zero.saved = mở cài đặt hồ sơ để thử lại khi máy tính chạy nhật ký có mạng trở lại.

journal.window.health.ocr.packs.explanation.offline.zero.saved = máy tính chạy nhật ký không kết nối được updates.solstone.app. sẽ tự thử lại.

journal.window.health.ocr.packs.explanation.unknown = hiện không đọc được trạng thái trên máy cho { $language }.

journal.window.health.ocr.packs.explanation.waiting.metered = tự động tải xuống sẽ tạm dừng khi máy tính chạy nhật ký dùng kết nối có giới hạn dữ liệu. kết nối vào mạng không giới hạn dữ liệu rồi bắt đầu tải xuống trong cài đặt hồ sơ, hoặc chọn "vẫn tải xuống" tại đó.

journal.window.health.ocr.packs.open.settings = mở cài đặt hồ sơ

journal.window.health.ocr.packs.row.title = tệp chữ trên màn hình và trong PDF { $language }

journal.window.health.ocr.packs.state.downloading = đang tải xuống tệp chữ trên màn hình và trong PDF { $language }

journal.window.health.ocr.packs.state.downloading.received.only = đang tải xuống tệp chữ trên màn hình và trong PDF { $language } (đã tải { $received })

journal.window.health.ocr.packs.state.failed = không tải xong tệp chữ trên màn hình và trong PDF { $language }

journal.window.health.ocr.packs.state.low.disk = không đủ dung lượng trống cho tệp chữ trên màn hình và trong PDF { $language }

journal.window.health.ocr.packs.state.offline = đang chờ thử tải lại tệp chữ { $language }

journal.window.health.ocr.packs.state.offline.manual = không kết nối được updates.solstone.app để tải tệp chữ { $language }

journal.window.health.ocr.packs.state.unknown = không kiểm tra được tệp chữ trên màn hình và trong PDF { $language }

journal.window.health.ocr.packs.state.verifying = đang kiểm tra tệp chữ trên màn hình và trong PDF { $language }

journal.window.health.ocr.packs.state.waiting.metered = đã tạm dừng tải tệp chữ { $language } trên mạng có giới hạn dữ liệu

journal.window.health.option.label.all.services = mọi dịch vụ

journal.window.health.option.label.all.streams = mọi luồng dữ liệu

journal.window.health.option.label.log = log

journal.window.health.option.label.stderr = stderr

journal.window.health.option.label.stdout = stdout

journal.window.health.report.failed = không tạo được báo cáo tình trạng

journal.window.health.report.invalid = giá trị yêu cầu không hợp lệ

journal.window.health.report.missing = thiếu trường bắt buộc

journal.window.health.report.unavailable = không có sẵn báo cáo tình trạng

journal.window.health.schedule.names.brain.processing.check = kiểm tra xử lý

journal.window.health.schedule.names.cadence.processing.schedule = lịch chạy xử lý

journal.window.health.schedule.names.facet.candidates.facet.suggestions = đề xuất khía cạnh

journal.window.health.schedule.names.heartbeat.journal.review = xem lại nhật ký

journal.window.health.schedule.names.maintenance.backup.offload.original.media.cleanup = dọn dẹp tệp phương tiện gốc

journal.window.health.schedule.names.maintenance.backup.prune.backup.cleanup = dọn dẹp bản sao lưu

journal.window.health.schedule.names.maintenance.backup.run.backup = sao lưu

journal.window.health.schedule.names.maintenance.backup.verify.backup.check = kiểm tra ngẫu nhiên sao lưu

journal.window.health.schedule.names.maintenance.health.mark.raw.original.media.review = xem lại tệp phương tiện gốc

journal.window.health.schedule.names.maintenance.health.prune.logs.log.cleanup = dọn dẹp log

journal.window.health.schedule.names.maintenance.retention.owner.voice.audio.deletion.catch.up = xử lý phần còn chờ: xóa âm thanh

journal.window.health.schedule.names.maintenance.speakers.backfill.labels.speaker.naming.catch.up = xử lý phần còn chờ: đặt tên người nói

journal.window.health.schedule.names.maintenance.speakers.backfill.pool.voice.list.catch.up = xử lý phần còn chờ: danh sách giọng nói

journal.window.health.schedule.names.maintenance.speakers.candidate.pair.speaker.suggestions = đề xuất người nói

journal.window.health.schedule.names.maintenance.speakers.consolidate.pool.speaker.cleanup = dọn dẹp người nói

journal.window.health.schedule.names.maintenance.speakers.discover.voices.voice.discovery = tìm giọng nói mới

journal.window.health.schedule.names.maintenance.speakers.name.variants.speaker.name.suggestions = đề xuất tên người nói

journal.window.health.schedule.names.maintenance.trash.erase.trash.erase = xóa hẳn mục hết hạn trong thùng rác

journal.window.health.schedule.next.duration = sau { $duration }

journal.window.health.schedule.next.named = tiếp theo: { $name } { $when }

journal.window.health.schedule.next.unnamed = lần chạy theo lịch tiếp theo { $when }

journal.window.health.schedule.summary.due = { $due_quantity ->
   *[other] { $scheduled_quantity ->
       *[other] { $count } tác vụ theo lịch
    } · { $due } đến hạn ngay
}

journal.window.health.schedule.summary.idle = { $quantity ->
   *[other] { $count } tác vụ theo lịch
}

journal.window.health.schedule.summary.next = { $quantity ->
   *[other] { $count } tác vụ theo lịch · tiếp theo { $when }
}

journal.window.health.search.checked.elapsed = { $quantity ->
   *[other] kiểm tra lần cuối { $count } giờ trước
}

journal.window.health.search.checked.recent = kiểm tra lần cuối chưa đầy một giờ trước

journal.window.health.search.checked.removed = { $quantity ->
   *[other] đã gỡ { $count } mục khỏi tìm kiếm
}

journal.window.health.search.checked.updated = { $quantity ->
   *[other] đã cập nhật { $count } mục trong tìm kiếm
}

journal.window.health.search.queued = { $quantity ->
   *[other] { $count } lượt cập nhật đang xếp hàng
}

journal.window.health.search.removals = { $quantity ->
   *[other] { $count } lượt gỡ còn đang chờ
}

journal.window.health.search.summary.details = { $status } { $details }.

journal.window.health.section.heading.backup = sao lưu

journal.window.health.section.heading.checking.device.activity = đang kiểm tra hoạt động thiết bị…

journal.window.health.section.heading.journal.status.details = chi tiết trạng thái nhật ký

journal.window.health.section.heading.processing = đang xử lý

journal.window.health.section.heading.programs.using.the.older.local.connection = các chương trình đang dùng kết nối cục bộ cũ hơn

journal.window.health.section.heading.right.now = ngay lúc này

journal.window.health.section.heading.set.aside.work = công việc đã để riêng

journal.window.health.section.heading.work.in.your.journal = công việc trong nhật ký của bạn

journal.window.health.service.names.convey.web.interface = giao diện web

journal.window.health.service.names.cortex.model.runtime = môi trường chạy mô hình

journal.window.health.service.names.importer.file.importer = trình nhập tệp

journal.window.health.service.names.mcp = máy chủ chuyển tiếp solstone.me

journal.window.health.service.names.mcp.local.door = kết nối tác nhân trực tiếp

journal.window.health.service.names.observe.screen.audio = màn hình & âm thanh

journal.window.health.service.names.parakeet.transcription = chép lời

journal.window.health.service.names.schedule.task.scheduler = trình chạy lịch

journal.window.health.service.names.sense.media.processor = trình xử lý tệp phương tiện

journal.window.health.service.names.spl.private.network = mạng riêng

journal.window.health.service.names.supervisor.system.manager = trình quản lý hệ thống

journal.window.health.service.names.think.background.analysis = phân tích nền

journal.window.health.speech.packs.explanation.failed = mở cài đặt chép lời để thử lại.

journal.window.health.speech.packs.explanation.hosted.unavailable.can.local = âm thanh đang chờ vẫn nằm trong nhật ký của bạn và không bị gửi ra ngoài. để chép lời { $language } trên máy tính chạy nhật ký, hãy tắt "chép lời âm thanh trên dịch vụ" trong màn hình suy nghĩ.

journal.window.health.speech.packs.explanation.hosted.unavailable.no.local = âm thanh đang chờ vẫn nằm trong nhật ký của bạn và không bị gửi ra ngoài.

journal.window.health.speech.packs.explanation.low.disk = cần khoảng { $required } trống trên máy tính chạy nhật ký (hiện còn { $free } trống). giải phóng dung lượng ở đó, rồi thử lại trong cài đặt chép lời.

journal.window.health.speech.packs.explanation.manual = tính năng tự tải gói nhận dạng lời nói đang tắt cho nhật ký này. cài { $language } trong cài đặt chép lời.

journal.window.health.speech.packs.explanation.metered = tự động tải xuống sẽ tạm dừng trên kết nối có giới hạn dữ liệu. máy tính chạy nhật ký sẽ tải tệp nhận dạng lời nói { $language } cho các bản ghi âm đang chờ hoặc bản ghi âm mới đặt là { $language } khi vào mạng không giới hạn dữ liệu, hoặc bạn có thể bắt đầu tải xuống trong cài đặt chép lời.

journal.window.health.speech.packs.explanation.not.offered.yet = nhật ký sẽ giữ các bản ghi âm và tự động chép lời khi tính năng chép lời { $language } sẵn sàng cho nhật ký của bạn.

journal.window.health.speech.packs.explanation.offline = máy tính chạy nhật ký không kết nối được updates.solstone.app. đã lưu { $saved }; sẽ tự thử lại.

journal.window.health.speech.packs.explanation.offline.zero.saved = máy tính chạy nhật ký không kết nối được updates.solstone.app. sẽ tự thử lại.

journal.window.health.speech.packs.explanation.suppressed = { $language } đã bị gỡ hoặc hủy cho nhật ký này. cài trong cài đặt chép lời, hoặc đổi ngôn ngữ của các bản ghi âm đang chờ trong màn hình ký ức.

journal.window.health.speech.packs.explanation.unknown = hiện không đọc được trạng thái trên máy cho { $language }.

journal.window.health.speech.packs.explanation.unknown.generic = hiện không đọc được trạng thái tệp nhận dạng lời nói trên máy.

journal.window.health.speech.packs.explanation.unsupported.language = bản phát hành này không có tính năng chép lời { $language }. các bản ghi âm đang chờ vẫn nằm trong nhật ký của bạn.

journal.window.health.speech.packs.explanation.update.failed = tệp nhận dạng lời nói { $language } đã cài vẫn chép lời bình thường. mở cài đặt chép lời để thử cập nhật lại.

journal.window.health.speech.packs.explanation.update.metered = tệp nhận dạng lời nói { $language } đã cài vẫn chép lời bình thường. mở cài đặt chép lời để tải bản cập nhật qua mạng có giới hạn dữ liệu, hoặc chờ mạng không giới hạn dữ liệu.

journal.window.health.speech.packs.open.settings = mở cài đặt chép lời

journal.window.health.speech.packs.open.thinking = mở trang suy nghĩ

journal.window.health.speech.packs.open.transcripts = xem trong màn hình ký ức

journal.window.health.speech.packs.row.title = tệp nhận dạng lời nói { $language }

journal.window.health.speech.packs.state.downloading = đang tải xuống tệp nhận dạng lời nói { $language }

journal.window.health.speech.packs.state.downloading.received.only = đang tải xuống tệp nhận dạng lời nói { $language } (đã tải { $received })

journal.window.health.speech.packs.state.failed = không thiết lập xong nhận dạng lời nói { $language }

journal.window.health.speech.packs.state.hosted.unavailable = xử lý bảo mật không chép lời { $language }

journal.window.health.speech.packs.state.low.disk = không đủ dung lượng ổ đĩa cho tệp nhận dạng lời nói { $language }

journal.window.health.speech.packs.state.manual = chưa cài tệp nhận dạng lời nói { $language }

journal.window.health.speech.packs.state.metered = đã tạm dừng tải { $language } trên mạng có giới hạn dữ liệu

journal.window.health.speech.packs.state.offline = đang chờ thử tải lại { $language }

journal.window.health.speech.packs.state.suppressed = đã tắt tệp nhận dạng lời nói { $language } cho nhật ký này

journal.window.health.speech.packs.state.target.unsupported = máy tính chạy nhật ký không chạy được tính năng chép lời { $language } trên máy

journal.window.health.speech.packs.state.unknown = không kiểm tra được tệp nhận dạng lời nói { $language }

journal.window.health.speech.packs.state.unknown.generic = không kiểm tra được tệp nhận dạng lời nói

journal.window.health.speech.packs.state.unsupported.language = không có chép lời { $language }

journal.window.health.speech.packs.state.update.failed = tệp nhận dạng lời nói { $language } vẫn đang hoạt động (không cập nhật xong)

journal.window.health.speech.packs.state.update.metered = tệp nhận dạng lời nói { $language } vẫn đang hoạt động (đã tạm dừng cập nhật trên mạng có giới hạn dữ liệu)

journal.window.health.speech.packs.state.verifying = đang kiểm tra tệp nhận dạng lời nói { $language }

journal.window.health.speech.packs.waiting = { $count ->
   *[other] { $count } bản ghi âm đang chờ
}

journal.window.health.speech.setup.copy.explanation.automatic.setup.is.waiting.to.try = thiết lập tự động đang chờ thử lại.

journal.window.health.speech.setup.copy.explanation.local.speech.recognition.isn.t.ready = nhận dạng lời nói trên máy chưa sẵn sàng.

journal.window.health.speech.setup.copy.explanation.setup.hasn.t.started.yet = chưa bắt đầu thiết lập.

journal.window.health.speech.setup.copy.explanation.setup.was.cancelled = đã hủy thiết lập.

journal.window.health.speech.setup.copy.explanation.speech.recognition.setup.couldn.t.be = không kiểm tra được thiết lập nhận dạng lời nói.

journal.window.health.speech.setup.copy.state.checking.the.download = đang kiểm tra tệp tải xuống

journal.window.health.speech.setup.copy.state.downloading = đang tải xuống

journal.window.health.speech.setup.copy.state.installing = đang cài

journal.window.health.speech.setup.copy.state.setup.couldn.t.finish = không thiết lập xong

journal.window.health.speech.setup.copy.state.setup.needs.attention = thiết lập cần bạn xem

journal.window.health.speech.setup.copy.state.setup.paused = đã tạm dừng thiết lập

journal.window.health.speech.setup.copy.state.status.unavailable = trạng thái không có sẵn

journal.window.health.speech.setup.copy.state.waiting.for.setup = đang chờ thiết lập

journal.window.health.speech.setup.copy.summary.setup.details = chi tiết thiết lập

journal.window.health.speech.setup.copy.summary.show.recovery.steps = hiện các bước khắc phục

journal.window.health.speech.setup.download.bytes = { $received } / { $total }

journal.window.health.status.active = đang hoạt động

journal.window.health.status.activity.processing = xử lý hoạt động

journal.window.health.status.adding = đang thêm

journal.window.health.status.all.queued.work = mọi công việc đang xếp hàng

journal.window.health.status.an.unnamed.device = thiết bị chưa đặt tên

journal.window.health.status.audio.muted = đã tắt tiếng âm thanh

journal.window.health.status.checking = đang kiểm tra

journal.window.health.status.crashed = đã gặp sự cố và dừng

journal.window.health.status.daily.processing = xử lý hàng ngày

journal.window.health.status.day = ngày

journal.window.health.status.default = mặc định

journal.window.health.status.delivery.unknown = không rõ tình trạng gửi

journal.window.health.status.didn.t.finish = không hoàn tất

journal.window.health.status.didn.t.finish.importing = không nhập xong

journal.window.health.status.due.now = đến hạn ngay

journal.window.health.status.facet = khía cạnh

journal.window.health.status.finishing.activities = đang hoàn tất hoạt động

journal.window.health.status.finishing.older.days = đang hoàn tất các ngày cũ hơn

journal.window.health.status.idle = đang rảnh

journal.window.health.status.import = bản nhập

journal.window.health.status.imports = bản nhập

journal.window.health.status.just.now = vừa xong

journal.window.health.status.loading = đang tải

journal.window.health.status.loading.variant2 = đang tải…

journal.window.health.status.mode = chế độ

journal.window.health.status.never.reported = chưa từng báo về

journal.window.health.status.no.devices = không có thiết bị

journal.window.health.status.no.recorded.days = chưa có ngày nào

journal.window.health.status.not.adding = không thêm gì

journal.window.health.status.ok = ok

journal.window.health.status.organizing.segments = đang sắp xếp đoạn…

journal.window.health.status.power.saving = tiết kiệm pin

journal.window.health.status.processing = đang xử lý…

journal.window.health.status.queued.processing = xử lý đang xếp hàng

journal.window.health.status.quiet = yên ắng

journal.window.health.status.recent.days = những ngày gần đây

journal.window.health.status.retrying = đang thử lại

journal.window.health.status.running.variant2 = đang chạy…

journal.window.health.status.screen.locked = đã khóa màn hình

journal.window.health.status.search.updates = cập nhật tìm kiếm

journal.window.health.status.segment = đoạn

journal.window.health.status.segment.processing = xử lý đoạn

journal.window.health.status.setup.details = chi tiết thiết lập

journal.window.health.status.starting = đang khởi động…

journal.window.health.status.today = hôm nay

journal.window.health.status.transcribing.audio = đang chép lời âm thanh…

journal.window.health.status.unavailable = không có sẵn

journal.window.health.status.under.a.minute = chưa đến một phút

journal.window.health.status.unknown = không rõ

journal.window.health.status.unnamed = chưa đặt tên

journal.window.health.status.updating.older.days = đang cập nhật các ngày cũ hơn

journal.window.health.status.uploads.rejected = tệp tải lên bị từ chối

journal.window.health.status.warning.services.retrying = cảnh báo, các dịch vụ đang thử lại

journal.window.health.status.weekly.reflection = nhìn lại hàng tuần

journal.window.health.status.working = đang xử lý…

journal.window.health.storage.privacy.accept = giữ trên ổ đĩa này

journal.window.health.storage.privacy.accepted = bạn đã chọn giữ nhật ký trên ổ đĩa này, nơi các tài khoản khác trên máy tính chạy nhật ký có thể đọc được.

journal.window.health.storage.privacy.changed = nơi lưu trữ nhật ký đã thay đổi. tải lại trang này trước khi chọn.

journal.window.health.storage.privacy.heading = quyền riêng tư thư mục nhật ký

journal.window.health.storage.privacy.private = thư mục nhật ký của bạn ở chế độ riêng tư, dành riêng cho tài khoản của bạn trên máy tính đó.

journal.window.health.storage.privacy.save.failed = không lưu được lựa chọn của bạn. thử lại.

journal.window.health.storage.privacy.unavailable = không kiểm tra được quyền riêng tư thư mục nhật ký của bạn.

journal.window.health.storage.privacy.warning = các tài khoản khác trên máy tính chạy nhật ký có thể đọc được nhật ký của bạn. không đặt được thư mục này thành riêng tư trên ổ đĩa này. bạn có thể giữ trên ổ đĩa này hoặc chuyển sang ổ đĩa giữ được thư mục ở chế độ riêng tư.

journal.window.health.talent.names.entities.detection.entity.detection = nhận diện thực thể

journal.window.health.talent.names.entities.entity.observer.entity.facts = thông tin thực thể

journal.window.health.talent.names.entities.possible.names.possible.names = tên đề xuất

journal.window.health.talent.names.screen.screen.descriptions = mô tả màn hình

journal.window.health.text.checking.backup.status = đang kiểm tra trạng thái sao lưu…

journal.window.health.thinking.brain.checked = { $lane }, đã kiểm tra { $age }

journal.window.health.thinking.brain.reason = { $lane }: { $reason }

journal.window.health.thinking.check.progress.runs = lần chạy: { $completed } / { $total }

journal.window.health.thinking.check.progress.segments = đoạn: { $completed } / { $total }

journal.window.health.thinking.check.running = đang chạy: { $agents }

journal.window.health.thinking.last.run.finished = lần chạy gần nhất xong { $age }

journal.window.health.thinking.recent.errors = { $quantity ->
   *[other] { $count } lỗi gần đây
}

journal.window.health.thinking.tokens.today = { $quantity ->
   *[other] đã dùng { $count } token hôm nay
}

journal.window.health.visible.text.active.imports = lần nhập đang chạy

journal.window.health.visible.text.active.runs = lần chạy đang hoạt động

journal.window.health.visible.text.all.services.running = mọi dịch vụ đang chạy

journal.window.health.visible.text.audio = âm thanh

journal.window.health.visible.text.audio.transcription = chép lời âm thanh

journal.window.health.visible.text.background.analysis = phân tích nền

journal.window.health.visible.text.check.again = kiểm tra lại

journal.window.health.visible.text.checking.backup.status = đang kiểm tra trạng thái sao lưu…

journal.window.health.visible.text.checking.journal.backlog = đang kiểm tra phần còn chờ của nhật ký…

journal.window.health.visible.text.checking.processing = đang kiểm tra quá trình xử lý…

journal.window.health.visible.text.checking.this.work = đang kiểm tra công việc này…

journal.window.health.visible.text.checking.what.is.left = đang kiểm tra phần còn lại…

journal.window.health.visible.text.clear = bỏ lọc

journal.window.health.visible.text.clock.skew = lệch giờ

journal.window.health.visible.text.couldn.t.check.thinking.errors.today = không kiểm tra được lỗi suy nghĩ hôm nay.

journal.window.health.visible.text.default = mặc định

journal.window.health.visible.text.dismiss = bỏ qua

journal.window.health.visible.text.error = lỗi

journal.window.health.visible.text.error.today = lỗi hôm nay

journal.window.health.visible.text.errors.today = lỗi hôm nay

journal.window.health.visible.text.everything.is.idle = mọi thứ đang rảnh

journal.window.health.visible.text.finishing.older.recordings.and.day.updates = hoàn tất các đoạn cũ hơn và cập nhật theo ngày sẽ dùng mô hình bạn đã chọn và có thể phát sinh phí từ nhà cung cấp của bạn. việc hôm nay được ưu tiên trước.

journal.window.health.visible.text.health = trạng thái

journal.window.health.visible.text.hide = ▼ ẩn

journal.window.health.visible.text.idle = đang rảnh

journal.window.health.visible.text.journal.source = nguồn nhật ký

journal.window.health.visible.text.local.speech.recognition = nhận dạng lời nói trên máy

journal.window.health.visible.text.log.file = tệp log

journal.window.health.visible.text.log.updates.may.be.delayed = cập nhật log có thể bị trễ

journal.window.health.visible.text.no.matching.recent.errors.yet = chưa có lỗi gần đây nào khớp.

journal.window.health.visible.text.no.recent.errors = không có lỗi gần đây

journal.window.health.visible.text.no.recent.errors.variant2 = không có lỗi gần đây.

journal.window.health.visible.text.none.since.this.journal.started = chưa có chương trình nào kể từ khi nhật ký này khởi động.

journal.window.health.visible.text.ok = ok

journal.window.health.visible.text.older.work.is.allowed.to.use = công việc cũ hơn được phép dùng mô hình bạn đã chọn, có thể phát sinh phí từ nhà cung cấp của bạn. việc hôm nay được ưu tiên trước.

journal.window.health.visible.text.on.the.computer.running.your.journal = trên máy tính chạy nhật ký:

journal.window.health.visible.text.processing.details = chi tiết xử lý

journal.window.health.visible.text.processing.status.unavailable = không có sẵn trạng thái xử lý.

journal.window.health.visible.text.programs.that.reach.your.journal.without = các chương trình kết nối tới nhật ký không qua trình duyệt, kể từ khi nhật ký khởi động. danh sách này ở lại trên máy tính chạy nhật ký.

journal.window.health.visible.text.queued.work.status.is.unavailable = không có sẵn trạng thái công việc đang xếp hàng.

journal.window.health.visible.text.queues = hàng chờ

journal.window.health.visible.text.recent.errors = lỗi gần đây

journal.window.health.visible.text.retry = thử lại

journal.window.health.visible.text.retry.failed = không thử lại được

journal.window.health.visible.text.retry.sent = đã gửi yêu cầu thử lại

journal.window.health.visible.text.retrying = đang thử lại…

journal.window.health.visible.text.run.id = id lần chạy

journal.window.health.visible.text.running = đang chạy

journal.window.health.visible.text.saving.your.choice = đang lưu lựa chọn của bạn…

journal.window.health.visible.text.scene.analysis = phân tích cảnh

journal.window.health.visible.text.schedules = lịch chạy

journal.window.health.visible.text.screen = màn hình

journal.window.health.visible.text.service.logs = log dịch vụ

journal.window.health.visible.text.service.status.unavailable = không có sẵn trạng thái dịch vụ

journal.window.health.visible.text.services = dịch vụ

journal.window.health.visible.text.services.need.attention = dịch vụ cần bạn xem

journal.window.health.visible.text.services.retrying = các dịch vụ đang thử lại

journal.window.health.visible.text.show = ▶ hiện

journal.window.health.visible.text.some.services.slow.to.respond = một số dịch vụ phản hồi chậm

journal.window.health.visible.text.sources.adding.to.your.journal = các nguồn đang thêm vào nhật ký của bạn

journal.window.health.visible.text.stale = đã cũ

journal.window.health.visible.text.status = trạng thái

journal.window.health.visible.text.system.activity = hoạt động hệ thống

journal.window.health.visible.text.system.vitals = chỉ số hệ thống

journal.window.health.visible.text.taking.in.your.screen = đang nhận màn hình của bạn

journal.window.health.visible.text.tasks.variant2 = tác vụ

journal.window.health.visible.text.technical.details = chi tiết kỹ thuật

journal.window.health.visible.text.terminal.sessions = phiên terminal

journal.window.health.visible.text.the.journal.has.not.finished.checking = nhật ký chưa kiểm tra xong công việc. giữ nhật ký chạy để xem tiến độ tại đây.

journal.window.health.visible.text.the.retry.could.not.be.saved = không lưu được lần thử lại. thử lại.

journal.window.health.visible.text.thinking = suy nghĩ

journal.window.health.visible.text.this.list.could.not.be.read = không đọc được danh sách này. thử lại sau giây lát.

journal.window.health.visible.text.this.work.could.not.be.retried = không thử lại được công việc này.

journal.window.health.visible.text.try.again = thử lại

journal.window.health.visible.text.unavailable = không có sẵn

journal.window.health.visible.text.unknown = không rõ

journal.window.health.visible.text.unnamed.device = thiết bị chưa đặt tên

journal.window.health.visible.text.updates.are.slow = cập nhật chậm

journal.window.health.visible.text.view.logs = xem log

journal.window.health.visible.text.waiting = đang chờ…

journal.window.health.visible.text.waiting.for.live.updates = đang chờ cập nhật trực tiếp

journal.window.health.visible.text.warning = cảnh báo

journal.window.health.visible.text.what.s.going.into.your.journal = những gì đang vào nhật ký của bạn

journal.window.health.visible.text.your.choice.could.not.be.saved = không lưu được lựa chọn của bạn. thử lại.

journal.window.health.visible.text.your.choice.could.not.be.saved.variant2 = không lưu được lựa chọn của bạn. thử lại.

journal.window.health.visible.text.your.devices = thiết bị của bạn

journal.window.health.visible.text.your.request.is.saved = đã lưu yêu cầu.

journal.window.health.vitals.connection.quiet.since = không có cập nhật trong { $duration }

journal.window.health.vitals.connection.updated = đã cập nhật { $age }

journal.window.health.vitals.health.accessible = trạng thái: { $status }

journal.window.health.vitals.heartbeat.stopped = { $quantity ->
   *[other] { $warning_start }{ $count } lần chạy nhật ký đã ngừng báo về:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
}

journal.window.health.vitals.heartbeat.warning = { $quantity ->
   *[other] cảnh báo, { $count } lần chạy nhật ký đã ngừng báo về
}

journal.window.health.vitals.queues.accessible = hàng chờ: { $status }

journal.window.health.vitals.schedules.accessible = lịch chạy: { $status }

journal.window.health.vitals.schedules.count = { $quantity ->
   *[other] { $count } tác vụ theo lịch
}

journal.window.health.vitals.service.active = { $service }: đang hoạt động

journal.window.health.vitals.service.crashed = { $service }: đã gặp sự cố và dừng

journal.window.health.vitals.service.retrying = { $service }: đang thử lại (đang thử lại)

journal.window.health.vitals.service.retrying.label = { $service } (đang thử lại)

journal.window.health.vitals.services.accessible = dịch vụ: { $status }

journal.window.health.vitals.services.active = { $quantity ->
   *[other] { $count } đang hoạt động
}

journal.window.health.vitals.services.attention = { $quantity ->
   *[other] { $count } cần bạn xem
}

journal.window.health.vitals.services.retrying = { $quantity ->
   *[other] { $count } đang thử lại
}

journal.window.health.vitals.status.accessible = trạng thái: { $status }

journal.window.health.vitals.tasks.accessible = tác vụ: { $status }

journal.window.health.vitals.tasks.active = { $quantity ->
   *[other] { $count } đang hoạt động
}

journal.window.health.vitals.thinking.accessible = suy nghĩ: { $status }

journal.window.health.vitals.thinking.running = { $quantity ->
   *[other] { $count } đang chạy
}

journal.window.health.window.explanation.analysis.has.failed.repeatedly = không phân tích được sau nhiều lần thử.

journal.window.health.window.explanation.choose.a.model.in.thinking.before = chọn mô hình trong màn hình suy nghĩ trước khi chạy công việc này.

journal.window.health.window.explanation.error.services.need.attention = lỗi, dịch vụ cần bạn xem

journal.window.health.window.explanation.in.under.a.minute = trong chưa đầy một phút

journal.window.health.window.explanation.last.added.from.future = lần thêm gần nhất nằm ở tương lai

journal.window.health.window.explanation.last.seen.from.future = lần cuối kết nối nằm ở tương lai

journal.window.health.window.explanation.network.error.loading.log.file = lỗi mạng khi tải tệp log

journal.window.health.window.explanation.no.older.history.to.check = không có lịch sử cũ hơn để kiểm tra

journal.window.health.window.explanation.older.history.is.still.catching.up = lịch sử cũ hơn vẫn đang xử lý phần còn chờ

journal.window.health.window.explanation.ran.into.a.problem = đã gặp sự cố

journal.window.health.window.explanation.reload.to.try.again = tải lại để thử lại.

journal.window.health.window.explanation.the.model.repeatedly.returned.an.unusable = mô hình nhiều lần trả về kết quả không dùng được.

journal.window.health.window.explanation.the.recording.could.not.be.read = không đọc được bản ghi âm hoặc video. thay thế nguồn trước khi thử lại.

journal.window.health.window.explanation.the.recording.has.no.audio.stream = bản ghi âm hoặc video này không có luồng âm thanh.

journal.window.health.window.explanation.this.processing.step.has.been.set = bước xử lý này đã được để riêng.

journal.window.health.window.explanation.this.recording.exceeds.the.audio.processing = bản ghi âm này vượt giới hạn xử lý âm thanh trên thiết bị này. bản gốc vẫn được giữ lại. dùng bản ghi ngắn hơn, giảm số rãnh âm thanh, hoặc xử lý trên máy tính.

journal.window.health.window.explanation.this.recording.is.larger.than.the = bản ghi âm này lớn hơn giới hạn 16 mib trên thiết bị này. bản gốc vẫn được giữ lại. dùng bản ghi âm nhỏ hơn hoặc xử lý trên máy tính.

journal.window.health.window.explanation.waiting.before.another.attempt = đang chờ trước lần thử tiếp theo.

journal.window.health.window.explanation.waiting.for.permission.to.process.older = đang chờ quyền để xử lý công việc cũ hơn.

journal.window.health.window.explanation.waiting.for.the.recordings.on.this = đang chờ các đoạn của ngày này.

journal.window.health.window.explanation.your.requests.and.yesterday = yêu cầu của bạn và hôm qua

journal.window.health.work.allow.confirm.body.counted = { $recording_quantity ->
   *[other] xử lý { $recordings } đoạn cũ hơn và { $output_quantity ->
       *[other] { $day_outputs } bài tổng hợp hàng ngày bằng mô hình bạn đã chọn, có thể phát sinh phí từ nhà cung cấp của bạn. việc hôm nay được ưu tiên trước. bạn sẽ không được hỏi lại.
    }
}

journal.window.health.work.allow.confirm.body.generic = xử lý các đoạn cũ hơn và bài tổng hợp hàng ngày bằng mô hình bạn đã chọn, có thể phát sinh phí từ nhà cung cấp của bạn. việc hôm nay được ưu tiên trước. bạn sẽ không được hỏi lại.

journal.window.health.work.allow.confirm.cancel = tiếp tục chờ

journal.window.health.work.allow.confirm.title = cho phép mô hình bạn đã chọn xử lý công việc cũ hơn?

journal.window.health.work.backfill.heading = bản nhập và lịch sử cũ hơn

journal.window.health.work.backfill.pause = tạm dừng

journal.window.health.work.backfill.paused = { $quantity ->
   *[other] đã tạm dừng ở { $done } / { $total } mục. những ngày gần đây vẫn tiếp tục.
}

journal.window.health.work.backfill.paused.empty = đã tạm dừng. những ngày gần đây vẫn tiếp tục.

journal.window.health.work.backfill.progress = { $quantity ->
   *[other] đã xong { $done } / { $total } mục. những ngày gần đây được ưu tiên trước.
}

journal.window.health.work.backfill.resume = tiếp tục

journal.window.health.work.backfill.wait.battery = máy tính chạy nhật ký đang dùng pin nên đã tạm dừng xử lý.

journal.window.health.work.backfill.wait.daily = một số mục đang chờ bài tổng hợp của ngày.

journal.window.health.work.backfill.wait.email = nhật ký sẽ kiểm tra tệp trong các cuộc trao đổi email cũ khi đồng bộ email.

journal.window.health.work.backfill.wait.emailaction = mở nguồn email để xem phần cần bạn xem.

journal.window.health.work.backfill.wait.model = chọn mô hình trong màn hình suy nghĩ để tiếp tục xử lý.

journal.window.health.work.backfill.wait.offhours = các mục cũ hơn đang chờ xử lý ngoài giờ.

journal.window.health.work.backfill.wait.restore = quá trình xử lý đang chờ nhật ký khôi phục xong.

journal.window.health.work.backfill.wait.retry = nhật ký sẽ thử lại một số mục sau ít phút.

journal.window.health.work.backfill.wait.schedule = chọn thời điểm nhật ký có thể xử lý các mục cũ hơn.

journal.window.health.work.backfill.wait.sleep = quá trình xử lý đang chờ máy tính chạy nhật ký thức dậy.

journal.window.health.work.backfill.wait.unreadable = nhật ký không đọc được cài đặt xử lý.

journal.window.health.work.band.activities = { $quantity ->
   *[other] còn { $count } hoạt động
}

journal.window.health.work.band.owner.requests = { $quantity ->
   *[other] { $count } yêu cầu làm lại một ngày
}

journal.window.health.work.band.paused = đã tạm dừng

journal.window.health.work.band.permission = { $quantity ->
   *[other] { $count } mục đang chờ quyền
}

journal.window.health.work.band.progress = { $recordings_ready_quantity ->
   *[other] { $band }: { $recordings_ready } đoạn đã xong, { $recordings_left_quantity ->
       *[other] còn { $recordings_left }
    }; { $outputs_ready_quantity ->
       *[other] { $outputs_ready } kết quả theo ngày đã xong
    }, { $outputs_left_quantity ->
       *[other] còn { $outputs_left }
    }.
}

journal.window.health.work.band.progress.details = { $recordings_ready_quantity ->
   *[other] { $band }: { $recordings_ready } đoạn đã xong, { $recordings_left_quantity ->
       *[other] còn { $recordings_left }
    }; { $outputs_ready_quantity ->
       *[other] { $outputs_ready } kết quả theo ngày đã xong
    }, { $outputs_left_quantity ->
       *[other] còn { $outputs_left }
    }; { $details }.
}

journal.window.health.work.band.recordings = { $quantity ->
   *[other] { $count } mục đang chờ đoạn
}

journal.window.health.work.done = nhật ký của bạn đã xử lý xong, ngược về đến { $day }.

journal.window.health.work.done.aside = nhật ký của bạn đã xử lý xong, ngược về đến { $day }, trừ các mục đã để riêng bên dưới.

journal.window.health.work.hold.allow.older.work = cho phép xử lý việc cũ hơn →

journal.window.health.work.hold.backfill.consolidation.failed = một số cập nhật chưa xong.

journal.window.health.work.hold.backfill.consolidation.label = thực thể trong lịch sử cũ hơn

journal.window.health.work.hold.backfill.consolidation.unreadable = không đọc được trạng thái cập nhật.

journal.window.health.work.hold.day.count = { $quantity ->
   *[other] { $day }: { $count } bước chưa xong.
}

journal.window.health.work.hold.day.steps = { $quantity ->
   *[other] { $day }: { $count } bước chưa xong ({ $steps }).
}

journal.window.health.work.hold.files.aside = { $quantity ->
   *[other] { $days_quantity ->
       *[other] { $count } tệp từ { $days } ngày không xử lý được, và thử lại cũng không giúp ích.
    }
}

journal.window.health.work.hold.open.transcripts = mở trong màn hình ký ức

journal.window.health.work.hold.page = trang { $page } / { $pages }

journal.window.health.work.hold.reason = { $item }: { $reason }

journal.window.health.work.hold.reason.count = { $quantity ->
   *[other] { $item } · { $count } mục: { $reason }
}

journal.window.health.work.hold.retry.all.body = { $quantity ->
   *[other] sẽ thử lại { $count } mục đã để riêng. mục nào vẫn không chạy được thì vẫn để riêng.
}

journal.window.health.work.hold.retry.all.cancel = giữ để riêng

journal.window.health.work.hold.retry.all.charge = nhà cung cấp của bạn có thể tính phí cho mỗi mục chạy lại.

journal.window.health.work.hold.retry.all.confirm = { $quantity ->
   *[other] thử lại { $count } mục
}

journal.window.health.work.hold.retry.all.open = { $quantity ->
   *[other] thử lại cả { $count } mục
}

journal.window.health.work.hold.retry.all.progress = { $quantity ->
   *[other] đang kiểm tra { $done } / { $total }…
}

journal.window.health.work.hold.retry.all.result = { $total_quantity ->
   *[other] { $saved_quantity ->
       *[other] đã lưu { $saved } / { $total } để thử lại.
    }
}

journal.window.health.work.hold.see.what.went.wrong = xem chuyện gì đã xảy ra →

journal.window.health.work.hold.silent.files = { $quantity ->
   *[other] { $day }: { $count } tệp không có rãnh âm thanh nên thử lại cũng không giúp ích.
}

journal.window.health.work.hold.stale = công việc đã để riêng được kiểm tra lần cuối { $checked_at }. đang kiểm tra lại trạng thái.

journal.window.health.work.hold.summary.all = { $quantity ->
   *[other] { $total } mục đang tạm giữ trên toàn bộ nhật ký.
}

journal.window.health.work.hold.summary.aside = { $quantity ->
   *[other] { $total } mục đã để riêng trên toàn bộ nhật ký.
}

journal.window.health.work.hold.summary.retryable = { $total_quantity ->
   *[other] { $total } mục đã để riêng trên toàn bộ nhật ký · có thể thử lại { $retryable }.
}

journal.window.health.work.hold.tasks.current = { $quantity ->
   *[other] { $scope }: { $count } tác vụ đang tạm giữ để kiểm tra an toàn.
}

journal.window.health.work.hold.tasks.last.check = { $quantity ->
   *[other] { $scope }: { $count } tác vụ đang tạm giữ ở lần kiểm tra trước.
}

journal.window.health.work.hold.unavailable = không có sẵn trạng thái công việc đang xếp hàng. trạng thái gần nhất biết được, kiểm tra { $checked_at }.

journal.window.health.work.hold.unreadable.files = { $quantity ->
   *[other] { $day }: không đọc được { $count } tệp, và thử lại cũng không giúp ích.
}

journal.window.health.work.inspection.complete = { $quantity ->
   *[other] đã kiểm tra { $checked_quantity ->
       *[other] { $checked }
    } / { $total } ngày ({ $range }). lượt kiểm tra bao gồm toàn bộ nhật ký.
}

journal.window.health.work.inspection.incomplete = { $quantity ->
   *[other] đã kiểm tra { $checked_quantity ->
       *[other] { $checked }
    } / { $total } ngày ({ $range }). lượt kiểm tra chưa hoàn tất.
}

journal.window.health.work.inspection.incomplete.days = { $quantity ->
   *[other] đã kiểm tra { $checked } / { $total } ngày ({ $range }).
}

journal.window.health.work.inspection.stale = { $quantity ->
   *[other] đã kiểm tra { $checked_quantity ->
       *[other] { $checked }
    } / { $total } ngày ({ $range }). tiến độ gần nhất biết được, kiểm tra { $checked_at }.
}

journal.window.health.work.inspection.unreadable = { $quantity ->
   *[other] đã kiểm tra { $checked } / { $total } ngày ({ $range }). { $unreadable_quantity ->
       *[other] không đọc được { $unreadable } mục.
    }
}

journal.window.health.work.retry.wait = suy nghĩ đã vài lần không chạy được. nhật ký đang chờ vài phút trước khi thử lại.

journal.window.health.work.unchecked.days = không kiểm tra được { $days }.

journal.window.health.work.unchecked.more = { $quantity ->
   *[other] không kiểm tra được { $days } và { $count } ngày khác.
}

journal.window.home.accessible.name.days.of.the.week = các ngày trong tuần

journal.window.home.accessible.name.originals.pages = trang bản gốc

journal.window.home.accessible.name.which.day = ngày nào

journal.window.home.account.tab.today = hôm nay

journal.window.home.account.tab.yesterday = hôm qua

journal.window.home.action.all.of.todays.activities = mọi hoạt động hôm nay →

journal.window.home.action.all.of.yesterdays.activities = mọi hoạt động hôm qua

journal.window.home.action.check.status = kiểm tra trạng thái

journal.window.home.action.copy = sao chép

journal.window.home.action.how.this.was.written = bài này được viết ra sao →

journal.window.home.action.open.experiences = mở trải nghiệm

journal.window.home.action.open.it = mở mục này →

journal.window.home.action.open.your.week = mở tuần của bạn →

journal.window.home.action.see.health = xem trạng thái →

journal.window.home.action.see.status = xem trạng thái →

journal.window.home.action.see.the.run = xem lần chạy →

journal.window.home.action.undo = hoàn tác

journal.window.home.action.what.it.fixes = bản này sửa gì ↗

journal.window.home.activity.source.browser = từ trình duyệt của bạn

journal.window.home.activity.source.browser.named = từ trình duyệt của bạn ({ $device })

journal.window.home.activity.source.computer = từ máy tính của bạn

journal.window.home.activity.source.computer.named = từ máy tính của bạn ({ $device })

journal.window.home.activity.source.ipad = từ ipad của bạn

journal.window.home.activity.source.ipad.named = từ ipad của bạn ({ $device })

journal.window.home.activity.source.iphone = từ iphone của bạn

journal.window.home.activity.source.iphone.named = từ iphone của bạn ({ $device })

journal.window.home.activity.source.mac = từ máy mac của bạn

journal.window.home.activity.source.mac.named = từ máy mac của bạn ({ $device })

journal.window.home.activity.source.phone = từ điện thoại của bạn

journal.window.home.activity.source.phone.named = từ điện thoại của bạn ({ $device })

journal.window.home.activity.source.phrase = từ{ $slot1 }{ $kind } của bạn

journal.window.home.activity.source.phrase.named = từ{ $slot1 }{ $kind } của bạn{ $slot2 }({ $device })

journal.window.home.activity.source.tablet = từ máy tính bảng của bạn

journal.window.home.activity.source.tablet.named = từ máy tính bảng của bạn ({ $device })

journal.window.home.activity.source.terminal = từ terminal của bạn

journal.window.home.activity.source.terminal.named = từ terminal của bạn ({ $device })

journal.window.home.activity.source.watch = từ đồng hồ của bạn

journal.window.home.activity.source.watch.named = từ đồng hồ của bạn ({ $device })

journal.window.home.activity.title.fallback = hoạt động chưa đặt tên

journal.window.home.attention.agent.errors.count = { $quantity ->
   *[other] { $count } lỗi tác nhân hôm nay. hỏi xem chuyện gì đã xảy ra
}

journal.window.home.attention.heading = đang chờ bạn

journal.window.home.attention.import.complete = đã nhập xong.

journal.window.home.body.account.mindfulness = chú tâm

journal.window.home.body.account.sleep = giấc ngủ

journal.window.home.body.activity.line = { $arrangement ->
   *[untimed-no-distance-no-source-intact] { $activity }.
    [untimed-no-distance-no-source-part-removed] { $activity }, đã gỡ một phần.
    [untimed-no-distance-logged-intact] { $activity }, bạn đã ghi nhận.
    [untimed-no-distance-logged-part-removed] { $activity }, bạn đã ghi nhận, đã gỡ một phần.
    [untimed-no-distance-recorded-intact] { $activity }, từ { $source_names }.
    [untimed-no-distance-recorded-part-removed] { $activity }, từ { $source_names }, đã gỡ một phần.
    [untimed-distance-no-source-intact] { $activity }, { $distance }.
    [untimed-distance-no-source-part-removed] { $activity }, { $distance }, đã gỡ một phần.
    [untimed-distance-logged-intact] { $activity }, { $distance }, bạn đã ghi nhận.
    [untimed-distance-logged-part-removed] { $activity }, { $distance }, bạn đã ghi nhận, đã gỡ một phần.
    [untimed-distance-recorded-intact] { $activity }, { $distance }, từ { $source_names }.
    [untimed-distance-recorded-part-removed] { $activity }, { $distance }, từ { $source_names }, đã gỡ một phần.
    [start-no-distance-no-source-intact] { $activity }, từ { $started_at }.
    [start-no-distance-no-source-part-removed] { $activity }, từ { $started_at }, đã gỡ một phần.
    [start-no-distance-logged-intact] { $activity }, từ { $started_at }, bạn đã ghi nhận.
    [start-no-distance-logged-part-removed] { $activity }, từ { $started_at }, bạn đã ghi nhận, đã gỡ một phần.
    [start-no-distance-recorded-intact] { $activity }, từ { $started_at }, từ { $source_names }.
    [start-no-distance-recorded-part-removed] { $activity }, từ { $started_at }, từ { $source_names }, đã gỡ một phần.
    [start-distance-no-source-intact] { $activity }, từ { $started_at }, { $distance }.
    [start-distance-no-source-part-removed] { $activity }, từ { $started_at }, { $distance }, đã gỡ một phần.
    [start-distance-logged-intact] { $activity }, từ { $started_at }, { $distance }, bạn đã ghi nhận.
    [start-distance-logged-part-removed] { $activity }, từ { $started_at }, { $distance }, bạn đã ghi nhận, đã gỡ một phần.
    [start-distance-recorded-intact] { $activity }, từ { $started_at }, { $distance }, từ { $source_names }.
    [start-distance-recorded-part-removed] { $activity }, từ { $started_at }, { $distance }, từ { $source_names }, đã gỡ một phần.
    [range-no-distance-no-source-intact] { $activity }, { $started_at } đến { $ended_at }.
    [range-no-distance-no-source-part-removed] { $activity }, { $started_at } đến { $ended_at }, đã gỡ một phần.
    [range-no-distance-logged-intact] { $activity }, { $started_at } đến { $ended_at }, bạn đã ghi nhận.
    [range-no-distance-logged-part-removed] { $activity }, { $started_at } đến { $ended_at }, bạn đã ghi nhận, đã gỡ một phần.
    [range-no-distance-recorded-intact] { $activity }, { $started_at } đến { $ended_at }, từ { $source_names }.
    [range-no-distance-recorded-part-removed] { $activity }, { $started_at } đến { $ended_at }, từ { $source_names }, đã gỡ một phần.
    [range-distance-no-source-intact] { $activity }, { $started_at } đến { $ended_at }, { $distance }.
    [range-distance-no-source-part-removed] { $activity }, { $started_at } đến { $ended_at }, { $distance }, đã gỡ một phần.
    [range-distance-logged-intact] { $activity }, { $started_at } đến { $ended_at }, { $distance }, bạn đã ghi nhận.
    [range-distance-logged-part-removed] { $activity }, { $started_at } đến { $ended_at }, { $distance }, bạn đã ghi nhận, đã gỡ một phần.
    [range-distance-recorded-intact] { $activity }, { $started_at } đến { $ended_at }, { $distance }, từ { $source_names }.
    [range-distance-recorded-part-removed] { $activity }, { $started_at } đến { $ended_at }, { $distance }, từ { $source_names }, đã gỡ một phần.
}

journal.window.home.body.time.with.day = { $time }{ $slot1 }vào{ $slot2 }{ $day }

journal.window.home.briefing.expected.time = bài tổng hợp hôm qua thường xong trước 10:00.

journal.window.home.briefing.late.hour.count = { $quantity ->
   *[other] trễ { $hours } giờ.
}

journal.window.home.briefing.written.timestamp = viết lúc { $written_at }

journal.window.home.button.label.show.all = hiện tất cả →

journal.window.home.button.label.try.again = thử lại

journal.window.home.connections.events.count = { $quantity ->
   *[other] { $count } sự kiện
}

journal.window.home.connections.evidence.transcription = chép lời là "{ $label }"

journal.window.home.connections.horizon.day = các kết nối từ thời gian ở cùng địa điểm chỉ lùi đến { $day }.

journal.window.home.connections.horizon.earlier.days = { $quantity ->
   *[other] { $earlier_days } ngày trước đó vẫn còn trong nhật ký của bạn; các kết nối đó chưa được tạo.
}

journal.window.home.connections.mentions.count = { $quantity ->
   *[other] { $count } tên được nhắc trong nhật ký của bạn
}

journal.window.home.connections.moments.count = { $quantity ->
   *[other] { $count } khoảnh khắc
}

journal.window.home.connections.moments.recent.count = { $quantity ->
   *[other] { $count } khoảnh khắc · gần nhất { $day }
}

journal.window.home.device.last.added.day = { $quantity ->
   *[other] ứng dụng solstone trên { $name } thêm vào nhật ký của bạn lần cuối { $count } ngày trước.
}

journal.window.home.device.last.added.hour = { $quantity ->
   *[other] ứng dụng solstone trên { $name } thêm vào nhật ký của bạn lần cuối { $count } giờ trước.
}

journal.window.home.device.last.added.minute = { $quantity ->
   *[other] ứng dụng solstone trên { $name } thêm vào nhật ký của bạn lần cuối { $count } phút trước.
}

journal.window.home.device.last.added.month = { $quantity ->
   *[other] ứng dụng solstone trên { $name } thêm vào nhật ký của bạn lần cuối { $count } tháng trước.
}

journal.window.home.device.last.added.second = { $quantity ->
   *[other] ứng dụng solstone trên { $name } thêm vào nhật ký của bạn lần cuối { $count } giây trước.
}

journal.window.home.device.last.added.week = { $quantity ->
   *[other] ứng dụng solstone trên { $name } thêm vào nhật ký của bạn lần cuối { $count } tuần trước.
}

journal.window.home.device.paired = ứng dụng solstone trên{ $slot1 }{ $name }{ $slot2 }đã được ghép nối.

journal.window.home.device.paired.awaiting = ứng dụng solstone trên{ $slot1 }{ $name }{ $slot2 }đã được ghép nối. những gì bạn chia sẻ với ứng dụng sẽ vào nhật ký của bạn khoảng mỗi 5 phút.

journal.window.home.disclosure.label.what.this.summary.covers = bản tóm tắt này bao gồm những gì

journal.window.home.download.speech.progress = đang tải xuống mô hình nhận dạng lời nói · { $downloaded_gb } GB / { $total_gb } GB

journal.window.home.download.thinking.progress = đang tải xuống mô hình trên máy · { $downloaded_gb } GB / { $total_gb } GB

journal.window.home.first.segment.arrived = đoạn đầu tiên của bạn, từ{ $slot1 }{ $time }, đã tới.

journal.window.home.first.segment.pending = đoạn đầu tiên của bạn, từ{ $slot1 }{ $time }, đã tới. phần suy nghĩ chưa xử lý đến đoạn này.

journal.window.home.first.segment.read = đoạn đầu tiên của bạn, từ{ $slot1 }{ $time }, đã tới, và phần suy nghĩ đã đọc.

journal.window.home.health.age.just.now = vừa xong

journal.window.home.health.attention.count = { $quantity ->
   *[other] { $count } mục cần bạn xem
}

journal.window.home.health.awaiting.first.headline = ứng dụng solstone trên một thiết bị của bạn chưa thêm gì vào nhật ký.

journal.window.home.health.backlog.day.needs.help = một ngày trong nhật ký cần giúp.

journal.window.home.health.device.age = { $device } ({ $age })

journal.window.home.health.device.setup = thiết lập thiết bị →

journal.window.home.health.device.sources = { $device } ({ $sources })

journal.window.home.health.devices.view = xem thiết bị →

journal.window.home.health.empty.registry.headline = chưa có thiết bị nào chạy ứng dụng solstone. thiết lập một thiết bị để bắt đầu nhật ký của bạn.

journal.window.home.health.no.eligible.headline = chưa có thiết bị nào của bạn thiết lập ứng dụng solstone để thêm vào nhật ký.

journal.window.home.health.not.yet.active.headline = ứng dụng solstone đang thêm vào nhật ký của bạn.

journal.window.home.health.quiet.devices = { $quantity ->
   *[other] { $count } thiết bị gần đây chưa thêm gì vào nhật ký của bạn: { $devices }.
}

journal.window.home.health.quiet.elapsed.day = { $quantity ->
   *[other] { $device } chưa thêm gì vào nhật ký của bạn trong { $count } ngày.
}

journal.window.home.health.quiet.elapsed.hour = { $quantity ->
   *[other] { $device } chưa thêm gì vào nhật ký của bạn trong { $count } giờ.
}

journal.window.home.health.quiet.elapsed.just.now = { $device } vừa thêm vào nhật ký của bạn.

journal.window.home.health.quiet.elapsed.minute = { $quantity ->
   *[other] { $device } chưa thêm gì vào nhật ký của bạn trong { $count } phút.
}

journal.window.home.health.quiet.elapsed.month = { $quantity ->
   *[other] { $device } chưa thêm gì vào nhật ký của bạn trong { $count } tháng.
}

journal.window.home.health.quiet.elapsed.second = { $quantity ->
   *[other] { $device } chưa thêm gì vào nhật ký của bạn trong { $count } giây.
}

journal.window.home.health.quiet.elapsed.week = { $quantity ->
   *[other] { $device } chưa thêm gì vào nhật ký của bạn trong { $count } tuần.
}

journal.window.home.health.quiet.one.unknown = { $device }{ $slot1 }gần đây chưa thêm gì vào nhật ký của bạn.

journal.window.home.health.ready = mọi thứ đang hoạt động

journal.window.home.health.residue.headline = hiện không có gì cần bạn xem.

journal.window.home.health.unavailable.headline = hiện chưa rõ trạng thái các thiết bị của bạn.

journal.window.home.health.unnamed.idle.issue = ứng dụng solstone trên một thiết bị của bạn gần đây chưa thêm gì vào nhật ký.

journal.window.home.health.upload.devices = { $quantity ->
   *[other] nhật ký không chấp nhận được tệp tải lên từ { $count } thiết bị: { $devices }.
}

journal.window.home.held.activity.safety.check = xử lý hoạt động đang tạm giữ để kiểm tra an toàn.

journal.window.home.held.all.safety.check = mọi công việc đang xếp hàng đều đang tạm giữ để kiểm tra an toàn.

journal.window.home.held.daily.safety.check = xử lý hàng ngày đang tạm giữ để kiểm tra an toàn.

journal.window.home.held.flush.safety.check = việc hoàn tất hoạt động đang tạm giữ để kiểm tra an toàn.

journal.window.home.held.queued.safety.check = xử lý đang xếp hàng đang tạm giữ để kiểm tra an toàn.

journal.window.home.held.search.safety.check = cập nhật tìm kiếm đang tạm giữ để kiểm tra an toàn.

journal.window.home.held.segment.safety.check = xử lý đoạn đang tạm giữ để kiểm tra an toàn.

journal.window.home.held.weekly.safety.check = phần nhìn lại hàng tuần đang tạm giữ để kiểm tra an toàn.

journal.window.home.integrity.incomplete.days = { $quantity ->
   *[other] kiểm tra tính toàn vẹn dừng ở { $checked } / { $total } ngày.
}

journal.window.home.integrity.incomplete.unreadable = { $quantity ->
   *[other] không đọc được { $count } ngày khi kiểm tra tính toàn vẹn.
}

journal.window.home.integrity.issue.checksum.mismatch = { $quantity ->
   *[other] { $count } tệp gốc đã thay đổi trên ổ đĩa.
}

journal.window.home.integrity.issue.damaged.core = { $quantity ->
   *[other] không đọc được { $count } tệp bản ghi của nhật ký.
}

journal.window.home.integrity.issue.damaged.transcript = { $quantity ->
   *[other] { $count } tệp bản chép lời hoặc log đã lưu có dòng bị hỏng.
}

journal.window.home.integrity.issue.heal.recurrence = nhật ký phải tự sửa nhiều hơn một lần trong tuần này.

journal.window.home.integrity.issue.low.disk = ổ đĩa chứa nhật ký sắp hết dung lượng.

journal.window.home.integrity.issue.missing.original = { $quantity ->
   *[other] { $count } đoạn bị thiếu tệp gốc mà không có bản ghi xóa.
}

journal.window.home.integrity.issue.quarantined.ingest = { $quantity ->
   *[other] đã để riêng { $count } tệp đến.
}

journal.window.home.integrity.issue.search = không cập nhật xong tìm kiếm.

journal.window.home.integrity.issue.search.check.overdue = lượt kiểm tra tìm kiếm hàng ngày gần đây chưa xong.

journal.window.home.integrity.issue.search.edges.failed = không hoàn tất được cập nhật kết nối cho tìm kiếm.

journal.window.home.integrity.issue.search.newer.generation = tìm kiếm cần phiên bản mới hơn của nhật ký để cập nhật.

journal.window.home.integrity.issue.search.prune.guarded = tìm kiếm vẫn giữ các mục cho những ngày đã gỡ.

journal.window.home.integrity.issue.search.repeated.rebuild = tìm kiếm phải tự dựng lại nhiều hơn một lần trong tuần này.

journal.window.home.integrity.issue.zero.byte = { $quantity ->
   *[other] { $count } tệp gốc đang trống trên ổ đĩa.
}

journal.window.home.integrity.not.checked.yet = chưa chạy lần kiểm tra tính toàn vẹn nào.

journal.window.home.integrity.unavailable = không đọc được kết quả kiểm tra tính toàn vẹn gần nhất.

journal.window.home.languages.hosted.unavailable.action = mở trang suy nghĩ

journal.window.home.languages.hosted.unavailable.body = âm thanh đặt là { $language } sẽ chờ trong nhật ký và không bị gửi ra ngoài. để chép lời trên máy tính chạy nhật ký, hãy tắt "chép lời âm thanh trên dịch vụ" trong màn hình suy nghĩ.

journal.window.home.languages.hosted.unavailable.heading = nhận dạng lời nói { $language } chưa có trên xử lý bảo mật

journal.window.home.languages.hosted.unavailable.tell = sol pbc muốn nghe điều gì hiệu quả với bạn và điều gì chưa. cho sol pbc biết bất cứ lúc nào bằng "tạo báo cáo" trong hỗ trợ.

journal.window.home.languages.unsupported.body = sol pbc quan tâm đến { $language } và đang hoàn thiện để hỗ trợ đầy đủ. các nút và menu ở đây không đổi theo cài đặt ngôn ngữ của nhật ký; các nút và menu này đi theo ngôn ngữ máy tính của bạn khi bạn mở màn hình này từ ứng dụng journal hoặc, trên linux, bằng lệnh "solstone journal open". tính năng chuyển lời nói { $language } thành văn bản chưa sẵn sàng nên bản chép lời sẽ không đọc được.

journal.window.home.languages.unsupported.heading = solstone mới hỗ trợ { $language }

journal.window.home.languages.unsupported.tell = sol pbc muốn nghe điều gì hiệu quả với bạn và điều gì chưa. cho sol pbc biết bất cứ lúc nào bằng "tạo báo cáo" trong hỗ trợ.

journal.window.home.languages.waits.body = sol pbc quan tâm đến { $language } và đang hoàn thiện để hỗ trợ đầy đủ. các nút và menu ở đây không đổi theo cài đặt ngôn ngữ của nhật ký; các nút và menu này đi theo ngôn ngữ máy tính của bạn khi bạn mở màn hình này từ ứng dụng journal hoặc, trên linux, bằng lệnh "solstone journal open". tính năng chuyển lời nói { $language } thành văn bản chưa sẵn sàng nên bản ghi âm mới sẽ chờ trong nhật ký, rồi tự động được chép lời khi sẵn sàng cho nhật ký của bạn.

journal.window.home.link.label.all.connections = mọi thực thể →

journal.window.home.link.label.cancel.on.the.thinking.page = hủy trên trang suy nghĩ →

journal.window.home.link.label.check.journal.status = kiểm tra trạng thái nhật ký →

journal.window.home.link.label.check.system.health = kiểm tra trạng thái hệ thống →

journal.window.home.link.label.health = trạng thái →

journal.window.home.link.label.name.voices.in.speakers = đặt tên giọng nói trong trang người nói →

journal.window.home.link.label.other.agents.and.pairing.codes = tác nhân khác và mã ghép nối →

journal.window.home.link.label.pair.a.device = ghép nối thiết bị →

journal.window.home.link.label.try.again.on.the.thinking.page = thử lại trên trang suy nghĩ →

journal.window.home.narrative.coverage.batch.counts = { $segment_quantity ->
   *[other] bao gồm { $processed_segments } / { $batch_segments } mục và { $processed_activities } / { $batch_activities } { $activity_quantity ->
       *[other] hoạt động
    } từ bản cập nhật này.
}

journal.window.home.narrative.coverage.clock = đây là thời điểm nhật ký xử lý, không phải lúc sự việc xảy ra.

journal.window.home.narrative.coverage.day = { $activity_quantity ->
   *[other] viết từ { $count } hoạt động hôm nay.
}

journal.window.home.narrative.coverage.day.part = { $activity_quantity ->
   *[other] viết từ { $count } hoạt động dài nhất và mới nhất trong tổng số { $total } hoạt động hôm nay.
}

journal.window.home.narrative.coverage.day.part.since = { $activity_quantity ->
   *[other] viết từ { $count } hoạt động dài nhất và mới nhất trong tổng số { $total } hoạt động hôm nay, cùng những gì nhật ký của bạn đã xử lý kể từ { $start_time }.
}

journal.window.home.narrative.coverage.day.since = { $activity_quantity ->
   *[other] viết từ { $count } hoạt động hôm nay và những gì nhật ký của bạn đã xử lý kể từ { $start_time }.
}

journal.window.home.narrative.coverage.overlap = các mục có thể trùng nhau; đây không phải bản tóm tắt cả ngày.

journal.window.home.narrative.coverage.started = gồm các mục đã xử lý từ { $start_time }.

journal.window.home.narrative.updated.timestamp = cập nhật lúc { $updated_at }

journal.window.home.needs.device.one = { $name }{ $slot1 }không kết nối được tới nhật ký.

journal.window.home.needs.devices.named = { $quantity ->
   *[other] { $count } thiết bị không kết nối được tới nhật ký: { $names }.
}

journal.window.home.needs.devices.unnamed = { $quantity ->
   *[other] { $count } thiết bị không kết nối được tới nhật ký.
}

journal.window.home.needs.devices.unnamed.count = { $quantity ->
   *[other] { $count } thiết bị chưa đặt tên
}

journal.window.home.needs.sources.failing = ứng dụng solstone trên một thiết bị đang gặp khó khăn khi thêm{ $slot1 }{ $sources }{ $slot2 }vào nhật ký.

journal.window.home.needs.voice.candidate.ready = nhật ký có thể đã tìm thấy giọng nói của bạn. phát vài mẫu và cho biết có phải bạn không.

journal.window.home.needs.voice.damaged = không đọc được giọng nói đã lưu của bạn. gỡ trên trang người nói rồi dạy lại.

journal.window.home.needs.voice.declined.template = giọng nói của bạn chưa được thiết lập. nhật ký sẽ kiểm tra lại sau{ $slot1 }{ $date }, hoặc bạn có thể dạy ngay.

journal.window.home.needs.voice.needs.more.audio = giọng nói của bạn chưa được thiết lập. nhật ký sẽ tìm mỗi ngày, hoặc bạn có thể dạy ngay.

journal.window.home.needs.voice.next.look.date = { $weekday }{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.home.needs.voice.too.short.or.mixed = giọng nói của bạn chưa được thiết lập. đến giờ câu nói của bạn chủ yếu còn ngắn hoặc lẫn giọng nói khác nên tự dạy sẽ hiệu quả nhất.

journal.window.home.needs.voice.unusable = không thiết lập được giọng nói của bạn từ dữ liệu hiện có. hãy dạy trên trang người nói.

journal.window.home.night.briefing.not.written = hôm qua chưa có bài tổng hợp.

journal.window.home.night.gap.additional = { $quantity ->
   *[other] …và { $count } mục nữa không hoàn tất.
}

journal.window.home.night.gap.runs.failed = { $quantity ->
   *[other] { $count } lần chạy { $label } không hoàn tất.
}

journal.window.home.night.gap.runs.failed.briefing = { $quantity ->
   *[other] { $count } lần chạy bản tóm tắt hàng ngày không hoàn tất.
}

journal.window.home.night.gap.runs.failed.documents = { $quantity ->
   *[other] { $count } lần chạy tài liệu không hoàn tất.
}

journal.window.home.night.gap.runs.lost = { $quantity ->
   *[other] { $count } lần chạy { $label } không khởi động được.
}

journal.window.home.night.gap.runs.lost.briefing = { $quantity ->
   *[other] { $count } lần chạy bản tóm tắt hàng ngày không khởi động được.
}

journal.window.home.night.gap.runs.lost.documents = { $quantity ->
   *[other] { $count } lần chạy tài liệu không khởi động được.
}

journal.window.home.night.notes.not.written = chưa viết hết ghi chú hôm qua.

journal.window.home.night.processing.did.not.finish = một số phần xử lý trong đêm không hoàn tất.

journal.window.home.night.review.did.not.finish = lượt rà soát trong đêm không hoàn tất.

journal.window.home.night.status.unavailable = không có sẵn trạng thái xử lý hôm qua.

journal.window.home.night.work.did.not.finish = một số việc trong đêm không hoàn tất.

journal.window.home.originals.back.today = quay lại hôm nay

journal.window.home.originals.bulk.limit = chọn tối đa { $selection_limit } mục mỗi lần. chưa có gì bị xóa.

journal.window.home.originals.bulk.selection.count = { $quantity ->
   *[other] đã chọn { $selected_count }
}

journal.window.home.originals.bulk.selection.over.cap = đã chọn { $selected_count }. một thao tác chỉ gồm tối đa { $selection_limit }.

journal.window.home.originals.card.items.total = { $quantity ->
   *[other] { $total_count } mục đang chờ
}

journal.window.home.originals.card.page.total = { $quantity ->
   *[other] trên trang này: { $original_count } bản gốc · { $size }
}

journal.window.home.originals.confirm.bulk.delete.first = thao tác này sẽ xóa { $original_count } bản gốc.

journal.window.home.originals.confirm.bulk.delete.third = không có mục nào khác bị xóa theo.

journal.window.home.originals.confirm.bulk.trash.third = các mục sẽ chờ trong thùng rác, rồi thùng rác xóa hẳn và trả lại dung lượng.

journal.window.home.originals.confirm.bulk.trash.until.erase.first = thao tác này sẽ chuyển { $original_count } bản gốc vào thùng rác.

journal.window.home.originals.confirm.bulk.trash.until.erase.fourth = bạn có thể lấy lại cho đến lúc đó.

journal.window.home.originals.confirm.bulk.trash.until.erase.third = { $days_quantity ->
   *[other] thùng rác sẽ xóa hẳn sau { $retention_days } ngày và trả lại dung lượng khi đó.
}

journal.window.home.originals.confirm.delete.action = { $quantity ->
   *[other] xóa
}

journal.window.home.originals.confirm.delete.default.stream.first = { $quantity ->
   *[other] thao tác này sẽ xóa { $original_count } bản gốc từ { $date_and_time }.
}

journal.window.home.originals.confirm.delete.heading = { $quantity ->
   *[other] xóa bản gốc này?
}

journal.window.home.originals.confirm.delete.named.stream.first = { $quantity ->
   *[other] thao tác này sẽ xóa { $original_count } bản gốc từ { $date_and_time } · { $stream_name }.
}

journal.window.home.originals.confirm.delete.named.stream.fourth = không thể hoàn tác.

journal.window.home.originals.confirm.delete.named.stream.second = trong bản sao lưu của bạn có một bản sao, nhưng từ đây không kiểm tra được.

journal.window.home.originals.confirm.delete.named.stream.third = { $quantity ->
   *[other] không có mục nào khác bị xóa theo.
}

journal.window.home.originals.confirm.mixed.delete.first = { $quantity ->
   *[other] bản gốc bị xóa đã được bản sao lưu chép ra khỏi thiết bị của bạn.
}

journal.window.home.originals.confirm.mixed.delete.third = { $quantity ->
   *[other] đã xóa thì không thể hoàn tác.
}

journal.window.home.originals.confirm.mixed.summary = thao tác này sẽ xóa { $deleted_count } bản gốc và chuyển { $trashed_count } bản gốc vào thùng rác. không có mục nào khác bị ảnh hưởng.

journal.window.home.originals.confirm.mixed.trash.first = { $quantity ->
   *[other] bản gốc chuyển vào thùng rác sẽ chờ ở đó, rồi thùng rác xóa hẳn và trả lại dung lượng.
}

journal.window.home.originals.confirm.mixed.trash.until.erase.first = { $quantity ->
   *[other] bản gốc chuyển vào thùng rác sẽ bị xóa hẳn sau { $days_quantity ->
       *[other] { $retention_days } ngày
    } và trả lại dung lượng khi đó.
}

journal.window.home.originals.confirm.trash.named.stream.third = { $quantity ->
   *[other] bản gốc sẽ chờ trong thùng rác, rồi thùng rác xóa hẳn và trả lại dung lượng.
}

journal.window.home.originals.confirm.trash.until.erase.default.stream.first = { $quantity ->
   *[other] thao tác này sẽ chuyển { $original_count } bản gốc từ { $date_and_time } vào thùng rác.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.first = { $quantity ->
   *[other] thao tác này sẽ chuyển { $original_count } bản gốc từ { $date_and_time } · { $stream_name } vào thùng rác.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth = { $quantity ->
   *[other] bạn có thể lấy lại cho đến lúc đó.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.third = { $quantity ->
   *[other] thùng rác sẽ xóa hẳn sau { $days_quantity ->
       *[other] { $retention_days } ngày
    } và trả lại dung lượng khi đó.
}

journal.window.home.originals.copy.bulk.clear = bỏ chọn

journal.window.home.originals.copy.bulk.delete = xóa mục đã chọn

journal.window.home.originals.copy.bulk.keep = giữ mục đã chọn

journal.window.home.originals.copy.bulk.select.all = chọn trang này

journal.window.home.originals.copy.card.empty = không có gì đang chờ bạn.

journal.window.home.originals.copy.card.loading = đang tải bản gốc…

journal.window.home.originals.copy.card.subhead = âm thanh và video gốc đã đánh dấu để xóa, cùng những lượt xóa bị dừng giữa chừng. những mục được đánh dấu ở đây chỉ bị xóa khi bạn xác nhận.

journal.window.home.originals.copy.card.subhead.retention = { $settings_start }cài đặt thời gian giữ{ $settings_end } của bạn đã đánh dấu âm thanh và video gốc này để xóa. những lượt xóa bị dừng giữa chừng cũng có trong danh sách. những mục được đánh dấu ở đây chỉ bị xóa khi bạn xác nhận.

journal.window.home.originals.copy.card.support = liên hệ hỗ trợ để được giúp

journal.window.home.originals.copy.card.too.large = chi tiết xóa của mục này quá lớn để xem lại tại đây.

journal.window.home.originals.copy.card.unavailable = không tải được danh sách.

journal.window.home.originals.copy.confirm.cancel = hủy

journal.window.home.originals.copy.confirm.go.trash = chuyển vào thùng rác

journal.window.home.originals.copy.confirm.recover.body = thao tác này hoàn tất mọi lượt xóa đã dừng giữa chừng. bản gốc chưa bị xóa sẽ quay lại đoạn tương ứng. phần còn lại vẫn bị xóa, và những mục do cài đặt thời gian giữ đánh dấu sẽ nằm trong thùng rác.

journal.window.home.originals.copy.confirm.recover.go = hoàn tất các lượt xóa

journal.window.home.originals.copy.confirm.recover.heading = hoàn tất các lượt xóa đã dừng?

journal.window.home.originals.copy.done.clause.halted = thao tác đã dừng ở đó.

journal.window.home.originals.copy.done.clause.nothing.deleted = chưa có gì bị xóa.

journal.window.home.originals.copy.done.declined.failed = không gỡ được khỏi danh sách nên vẫn giữ nguyên. chưa có gì bị xóa.

journal.window.home.originals.copy.done.declined.gone = mục bạn chọn không còn trong danh sách. có thể đã bị xóa hoặc giữ lại.

journal.window.home.originals.copy.done.declined.gone.some = một số mục bạn chọn không còn trong danh sách nên chưa thay đổi gì. chọn lại trong phần còn lại.

journal.window.home.originals.copy.done.declined.unknown = chưa có gì bị xóa. không rõ mục đó còn trong danh sách hay không.

journal.window.home.originals.copy.done.kept.offload = giữ lại lúc này. mục này sẽ quay lại sau lần sao lưu tiếp theo.

journal.window.home.originals.copy.done.kept.policy = giữ lại lúc này. mục này sẽ quay lại khi phần danh sách này được dựng lại lần tới.

journal.window.home.originals.copy.done.open.trash = mở thùng rác

journal.window.home.originals.copy.done.recover.failed = không hoàn tất được. phần còn lại vẫn còn đó.

journal.window.home.originals.copy.done.recover.unknown = việc hoàn tất dừng trước khi xác nhận được kết quả. không rõ phần nào đã xong.

journal.window.home.originals.copy.done.recovered = đã hoàn tất các lượt xóa bị dừng.

journal.window.home.originals.copy.done.recovered.leftover = đã hoàn tất một phần. còn ít nhất một lượt xóa bị dừng đang chờ.

journal.window.home.originals.copy.done.recovered.none = không còn gì để hoàn tất.

journal.window.home.originals.copy.done.unknown = việc xóa dừng trước khi xác nhận được kết quả. không rõ phần nào đã xóa và phần nào chưa.

journal.window.home.originals.copy.failed.badge = không hoàn tất

journal.window.home.originals.copy.failed.body = một lượt xóa bạn bắt đầu đã dừng giữa chừng. hoàn tất sẽ trả lại bản gốc chưa bị xóa, và phần còn lại vẫn bị xóa.

journal.window.home.originals.copy.failed.finish = hoàn tất lượt xóa

journal.window.home.originals.copy.operation.completed = đã xóa xong.

journal.window.home.originals.copy.operation.held = việc xóa chưa hoàn tất hẳn.

journal.window.home.originals.copy.operation.record.unavailable = không có sẵn bản ghi xóa.

journal.window.home.originals.copy.operation.refused = lượt xóa không bắt đầu.

journal.window.home.originals.copy.operation.running = đang xóa.

journal.window.home.originals.copy.operation.stop = dừng xóa

journal.window.home.originals.copy.operation.stop.pending = đang yêu cầu dừng.

journal.window.home.originals.copy.operation.stopping = đã yêu cầu dừng. đang chờ công việc kết thúc.

journal.window.home.originals.copy.operation.submitting = đang gửi yêu cầu xóa.

journal.window.home.originals.copy.operation.unavailable = không kiểm tra được kết quả hiện tại.

journal.window.home.originals.copy.operation.unknown = không rõ phần nào đã xóa và phần nào chưa.

journal.window.home.originals.copy.page.selection = lựa chọn chỉ áp dụng cho trang này và sẽ mất khi bạn đổi trang.

journal.window.home.originals.copy.row.delete = xóa bản gốc

journal.window.home.originals.copy.row.keep = giữ lại lúc này

journal.window.home.originals.group.delete.heading = xóa các bản gốc từ { $group_name }?

journal.window.home.originals.group.delete.permanent = { $quantity ->
   *[other] { $original_count } bản gốc ({ $size }) sẽ bị xóa ngay, không chuyển vào thùng rác.
}

journal.window.home.originals.group.delete.rest = văn bản, ghi chú và mọi thứ khác vẫn giữ lại.

journal.window.home.originals.group.delete.trash = { $quantity ->
   *[other] { $original_count } bản gốc ({ $size }) sẽ chuyển vào thùng rác.
}

journal.window.home.originals.group.heading = theo tháng và thiết bị

journal.window.home.originals.group.keep.backup = những bản đã được bản sao lưu chép sẽ quay lại danh sách này sau lần sao lưu tiếp theo.

journal.window.home.originals.group.keep.count = { $quantity ->
   *[other] { $original_count } bản gốc ({ $size }) vẫn nằm nguyên chỗ cũ.
}

journal.window.home.originals.group.keep.heading = tạm giữ các bản gốc từ { $group_name }?

journal.window.home.originals.group.keep.retention = những bản được cài đặt thời gian giữ đánh dấu sẽ quay lại danh sách này ở lần dựng lại tiếp theo, tức mỗi ngày một lần.

journal.window.home.originals.group.left.count = { $quantity ->
    *[other] còn lại { $original_count } bản gốc.
    }

journal.window.home.originals.group.left.none = không còn mục nào cần quyết định ở đây.

journal.window.home.originals.group.left.out = { $quantity ->
    *[other] { $recording_count } bản ghi âm hoặc bản ghi màn hình không nằm trong mục này. hãy xem lại từng mục một.
    }

journal.window.home.originals.group.nothing.done = chưa có gì bị xóa hoặc gỡ khỏi danh sách.

journal.window.home.originals.group.one.by.one = từng mục một

journal.window.home.originals.group.open = chỉ hiện những mục này

journal.window.home.originals.group.progress.delete = { $quantity ->
    *[other] đang xóa: đã xong { $done_count } trên { $original_count } bản gốc.
    }

journal.window.home.originals.group.progress.keep = { $quantity ->
    *[other] đang giữ: đã xong { $done_count } trên { $original_count } bản gốc.
    }

journal.window.home.originals.group.show.all = hiện tất cả bản gốc

journal.window.home.originals.group.show.more = hiện thêm { $group_count }

journal.window.home.originals.group.stay.open = giữ trang này mở trên màn hình cho đến khi xong. thao tác sẽ dừng nếu bạn rời trang hoặc chuyển sang chỗ khác.

journal.window.home.originals.group.stop = dừng

journal.window.home.originals.group.stopped.changed = đã dừng vì một trong các mục này đã thay đổi kể từ lúc bạn trả lời.

journal.window.home.originals.group.stopped.days = đã dừng vì số ngày bản gốc nằm trong thùng rác đã thay đổi kể từ lúc bạn trả lời.

journal.window.home.originals.group.stopped.hidden = đã dừng vì trang này không còn ở trên màn hình.

journal.window.home.originals.group.stopped.left = { $group_name }: đã dừng khi bạn rời trang này. có thể đã xử lý xong những bản gốc đang làm dở. danh sách ở đây là phần còn lại.

journal.window.home.originals.group.stopped.look = xem lại riêng mục này:

journal.window.home.originals.group.stopped.notkept = đã dừng vì không gỡ được một số mục khỏi danh sách.

journal.window.home.originals.group.stopped.owner = bạn đã dừng thao tác này.

journal.window.home.originals.group.stopped.partial = đã dừng vì một trong các mục này không chạy đúng như dự kiến.

journal.window.home.originals.group.stopped.refused = không bắt đầu được đợt bản gốc tiếp theo. có thể có thứ khác đang dùng các bản gốc này, chẳng hạn như một lượt sao lưu đang chạy hoặc nhật ký của bạn đang mở ở cửa sổ khác.

journal.window.home.originals.group.stopped.unknown = đã dừng vì không rõ điều gì đã xảy ra với các mục vừa xử lý.

journal.window.home.originals.group.stopped.unread = đã dừng vì không đọc được các mục tiếp theo.

journal.window.home.originals.group.stopping = đang dừng. chờ hoàn tất các mục đang xử lý dở.

journal.window.home.originals.group.unfinished = { $quantity ->
    *[other] chưa xóa xong { $recording_count } bản ghi âm hoặc bản ghi màn hình. bạn có thể hoàn tất từ danh sách bên dưới.
    }

journal.window.home.originals.group.unread = không đọc được các bản gốc này. chưa có gì bị xóa.

journal.window.home.originals.group.wait = đang có lượt xóa chạy. bạn có thể xóa hoặc giữ thêm sau khi lượt này xong.

journal.window.home.originals.heading.count = { $quantity ->
    *[other] bản gốc · { $count } mục
    }

journal.window.home.originals.page.item.range = mục { $first_item } đến { $last_item } trên { $total_items }

journal.window.home.originals.page.title = bản gốc cần xem lại

journal.window.home.originals.receipt.deleted = { $quantity ->
    *[other] đã xóa { $original_count } bản gốc.
    }

journal.window.home.originals.receipt.kept = { $quantity ->
    *[other] đã tạm giữ { $original_count } mục.
    }

journal.window.home.originals.receipt.moved.to.trash = { $quantity ->
    *[other] đã chuyển { $original_count } bản gốc vào thùng rác.
    }

journal.window.home.originals.receipt.none.deleted = { $quantity ->
    *[other] không xóa được bản gốc nào. chưa có gì bị xóa.
    }

journal.window.home.originals.receipt.not.kept = { $quantity ->
    *[other] không gỡ được thêm { $remaining_count } mục khỏi danh sách nên vẫn ở lại.
    }

journal.window.home.originals.receipt.not.removed = { $quantity ->
    *[other] không xóa được thêm { $remaining_count } mục.
    }

journal.window.home.originals.receipt.placed.unknown = { $quantity ->
    *[other] { $original_count } bản gốc đã bị xóa hoặc chuyển vào thùng rác. không đọc được thùng rác nên không rõ là trường hợp nào.
    }

journal.window.home.originals.receipt.refused.named = { $original_name }: { $reason }

journal.window.home.originals.receipt.refused.reason = { $reason }

journal.window.home.originals.receipt.space.after.erase = { $quantity ->
    *[other] bản gốc sẽ bị xóa hẳn vào { $erase_day }, và dung lượng được trả lại khi đó. bạn có thể xóa hẳn sớm hơn từ thùng rác.
    }

journal.window.home.originals.receipt.space.without.erase.day = { $quantity ->
    *[other] dung lượng được trả lại khi xóa hẳn bản gốc khỏi thùng rác.
    }

journal.window.home.originals.row.contents.count = { $quantity ->
    *[other] { $original_count } bản gốc · { $size }
    }

journal.window.home.originals.row.copied.by.backup = { $quantity ->
    *[other] { $original_count } bản gốc đã được bản sao lưu chép ra khỏi thiết bị của bạn.
    }

journal.window.home.originals.row.copied.by.backup.detail = { $quantity ->
    *[other] không có cách nào kiểm tra xem bản gốc còn ở đó hay không.
    }

journal.window.home.originals.row.identity.stream = { $date_and_time } · { $stream_name }

journal.window.home.originals.row.marked.by.retention = { $quantity ->
    *[other] { $original_count } bản gốc bị cài đặt thời gian giữ đánh dấu.
    }

journal.window.home.originals.row.marked.by.retention.detail = phần này của danh sách được dựng lại hàng ngày.

journal.window.home.originals.row.nothing.else.goes = { $quantity ->
    *[other] không có mục nào khác bị xóa theo.
    }

journal.window.home.originals.row.preview = xem khoảnh khắc này

journal.window.home.originals.row.says.described = mô tả: { $words }

journal.window.home.originals.row.says.heard = lời nói nghe được: "{ $words }"

journal.window.home.originals.row.says.not.read = chưa được đọc nên chưa có chữ để hiện.

journal.window.home.originals.row.says.nothing.heard = không tìm thấy lời nói.

journal.window.home.originals.row.says.nothing.shown = không tìm thấy chữ trên màn hình.

journal.window.home.originals.row.says.private = bạn đã chọn bỏ qua mục này nên không có chữ để hiện.

journal.window.home.originals.row.says.shown = trên màn hình: "{ $words }"

journal.window.home.originals.row.says.unreadable = không đọc được chữ.

journal.window.home.originals.selection.label = { $checkbox } chọn mục này

journal.window.home.response.briefing.invalid = trang này không đọc được phản hồi về ngày hôm qua.

journal.window.home.response.pulse.failed = không tải được màn hình "hôm nay".

journal.window.home.response.pulse.invalid = trang này không đọc được những gì nhật ký của bạn đã gửi.

journal.window.home.response.yesterday.failed = không tải được ngày hôm qua.

journal.window.home.section.heading.connections = kết nối

journal.window.home.section.heading.getting.started = bắt đầu

journal.window.home.section.heading.next = tiếp theo

journal.window.home.section.heading.your.week = tuần của bạn

journal.window.home.security.device = ứng dụng solstone trên{ $slot1 }{ $device }{ $slot2 }đang thiếu một bản vá bảo mật. hãy cập nhật lên{ $slot3 }{ $version }{ $slot4 }hoặc mới hơn.

journal.window.home.security.journal = nhật ký của bạn đang thiếu một bản vá bảo mật. hãy cập nhật lên{ $slot1 }{ $version }{ $slot2 }hoặc mới hơn.

journal.window.home.security.unnamed.device = ứng dụng solstone trên một thiết bị của bạn đang thiếu một bản vá bảo mật. hãy cập nhật lên { $version } hoặc mới hơn.

journal.window.home.setup.action.choose = chọn →

journal.window.home.setup.action.finish = hoàn tất →

journal.window.home.setup.agent.choose.connector = trong{ $slot1 }{ $agent }, hãy chọn

journal.window.home.setup.agent.description = cho phép{ $slot1 }{ $agent }{ $slot2 }hoặc tác nhân AI khác đọc nhật ký của bạn.

journal.window.home.setup.phone.download = tải solstone cho điện thoại tại{ $slot1 }{ $site }, rồi ghép nối với nhật ký của bạn.

journal.window.home.setup.speech.package.repair = sửa hoặc cài lại ứng dụng journal, rồi khởi động lại nhật ký của bạn.

journal.window.home.shape.duplicates.count = { $quantity ->
    *[other] { $count } mục có thể trùng nhau
    }

journal.window.home.shape.heading = sẵn sàng để định hình

journal.window.home.shape.originals.count = { $quantity ->
    *[other] { $count } bản gốc cần xem lại
    }

journal.window.home.shape.suggestions.count = { $quantity ->
    *[other] { $count } đề xuất cần xem lại
    }

journal.window.home.shape.suggestions.review = đề xuất cần xem lại

journal.window.home.shape.voice.candidate = kiểm tra xem đây có phải giọng nói của bạn không

journal.window.home.shape.voice.teach = dạy nhận giọng nói của bạn

journal.window.home.status.backup.attention = sao lưu được mã hóa cần bạn xem.

journal.window.home.status.backup.auth.failed = khóa sao lưu không mở được nơi lưu bản sao lưu của bạn. kiểm tra sao lưu trong mục trạng thái.

journal.window.home.status.device.active = { $device } · { $relative }

journal.window.home.status.device.awaiting = { $device } · chưa thêm gì

journal.window.home.status.device.quiet = { $device } · im ắng suốt { $age }

journal.window.home.status.device.turned.away = { $device } · tệp tải lên bị từ chối

journal.window.home.status.devices.awaiting.count = { $quantity ->
    *[other] { $count } thiết bị chưa thêm gì
    }

journal.window.home.status.devices.none = chưa ghép nối thiết bị nào.

journal.window.home.status.devices.pair = ghép nối thiết bị

journal.window.home.status.headline.quiet = hiện mọi thứ đều yên ắng

journal.window.home.status.headline.ready.empty = nhật ký của bạn đã sẵn sàng

journal.window.home.status.headline.uncertain = hiện không xác nhận được mọi thứ

journal.window.home.status.import.action = xem lại và xác nhận

journal.window.home.status.import.more.count = { $quantity ->
    *[other] thêm { $count } mục
    }

journal.window.home.status.import.ready = { $source } · sẵn sàng để xem lại

journal.window.home.status.import.swept.note = nhật ký của bạn sẽ gỡ bản đang chờ một giờ sau khi đến.

journal.window.home.status.import.waiting.note = sẵn sàng để xem lại trước khi bắt đầu.

journal.window.home.status.search.attention = tìm kiếm cần bạn xem.

journal.window.home.status.service.restarting = { $service } liên tục dừng rồi khởi động lại.

journal.window.home.status.service.stopped = { $service } đã dừng và không tự khởi động lại.

journal.window.home.status.transcripts.today = xem hôm nay trong màn hình ký ức

journal.window.home.text.backup.status.is.unavailable = không có sẵn trạng thái sao lưu.

journal.window.home.text.no.time.measured = chưa đo thời gian

journal.window.home.text.originals.the.list.couldn.t.be = bản gốc · không tải được danh sách.

journal.window.home.text.queued.work.status.is.unavailable = không có sẵn trạng thái công việc đang xếp hàng.

journal.window.home.text.service.status.is.unavailable = không có sẵn trạng thái dịch vụ.

journal.window.home.text.the.backup.key.couldn.t.open = khóa sao lưu không mở được nơi lưu bản sao lưu của bạn. kiểm tra sao lưu trong mục trạng thái.

journal.window.home.time.ago.day = { $quantity ->
    *[other] { $count } ngày trước
    }

journal.window.home.time.ago.hour = { $quantity ->
    *[other] { $count } giờ trước
    }

journal.window.home.time.ago.minute = { $quantity ->
    *[other] { $count } phút trước
    }

journal.window.home.time.ago.month = { $quantity ->
    *[other] { $count } tháng trước
    }

journal.window.home.time.ago.second = { $quantity ->
    *[other] { $count } giây trước
    }

journal.window.home.time.ago.week = { $quantity ->
    *[other] { $count } tuần trước
    }

journal.window.home.today.activity.count = { $quantity ->
    *[other] { $activity_count } hoạt động
    }

journal.window.home.today.activity.preview.count = { $quantity ->
    *[other] { $preview_count } trên { $activity_count } hoạt động
    }

journal.window.home.today.duration.hour.and.minute.count = { $quantity ->
    *[other] { $hours } giờ { $minute_quantity ->
        *[other] { $minutes } phút
        }
    }

journal.window.home.today.duration.hour.count = { $quantity ->
    *[other] { $hours } giờ
    }

journal.window.home.today.duration.minute.count = { $quantity ->
    *[other] { $minutes } phút
    }

journal.window.home.today.experiences.note = trải nghiệm của hôm nay được gom lại sau khi ngày kết thúc.

journal.window.home.today.facets.measured.count = { $quantity ->
    *[other] thời gian theo từng khía cạnh · đã đo cho { $measured_count } trên { $activity_count } hoạt động
    }

journal.window.home.today.nothing.written.yet = chưa có bài tổng hợp nào cho hôm nay. nhật ký của bạn sẽ thêm vào đây trong ngày.

journal.window.home.today.summary.not.written.yet = chưa viết bản tóm tắt hôm nay.

journal.window.home.visible.text.add.your.phone = thêm điện thoại

journal.window.home.visible.text.and.authenticate = và xác thực.

journal.window.home.visible.text.choose.another.way.when.you.re = chọn cách khác khi bạn sẵn sàng. nhật ký của bạn giữ mọi thứ cho đến lúc đó.

journal.window.home.visible.text.connect.an.agent = kết nối tác nhân AI

journal.window.home.visible.text.connections.are.unavailable.right.now = hiện không có sẵn phần kết nối.

journal.window.home.visible.text.connections.found.in.your.journal = các kết nối tìm thấy trong nhật ký của bạn

journal.window.home.visible.text.couldn.t.be.written.out = không viết ra được.

journal.window.home.visible.text.downloading.the.local.model = đang tải mô hình trên máy

journal.window.home.visible.text.downloading.the.speech.model = đang tải mô hình lời nói

journal.window.home.visible.text.from = từ

journal.window.home.visible.text.from.your.devices.and.apps = từ thiết bị và ứng dụng của bạn

journal.window.home.visible.text.hasn.t.been.written.out.yet = chưa được viết ra.

journal.window.home.visible.text.it.appears.here.as.text = sẽ hiện ở đây dưới dạng chữ.

journal.window.home.visible.text.leave.out.of.this.week = bỏ khỏi tuần này

journal.window.home.visible.text.left.out.of.this.week = đã bỏ khỏi tuần này ·

journal.window.home.visible.text.loading.your.week = đang tải tuần của bạn…

journal.window.home.visible.text.next = tiếp

journal.window.home.visible.text.no.direct.connections.yet = chưa có kết nối trực tiếp nào.

journal.window.home.visible.text.no.named.connections.yet = chưa có kết nối có tên nào.

journal.window.home.visible.text.no.speech.was.found.in.the = không tìm thấy lời nói trong đoạn từ

journal.window.home.visible.text.nothing.from.yesterday.to.write.up = ngày hôm qua không có gì để tổng hợp.

journal.window.home.visible.text.nothing.from.yesterday.was.written.up = ngày hôm qua chưa có gì được tổng hợp.

journal.window.home.visible.text.nothing.with.sound.has.reached.your = chưa có nội dung có âm thanh nào vào nhật ký của bạn. hãy bật micrô trong ứng dụng solstone để thử.

journal.window.home.visible.text.often.around.events.only = thường ở gần, chỉ có sự kiện

journal.window.home.visible.text.on.your.calendar.only = chỉ trên lịch của bạn

journal.window.home.visible.text.on.your.journal.s.computer.run = trên máy tính chạy nhật ký của bạn, hãy chạy:

journal.window.home.visible.text.only.this.week.changes.the.memory = chỉ tuần này thay đổi. ký ức vẫn ở lại trong nhật ký của bạn.

journal.window.home.visible.text.opens.where.it.came.from.so = mở nguồn gốc để bạn kiểm tra.

journal.window.home.visible.text.previous = trước

journal.window.home.visible.text.say.a.sentence.out.loud = nói to một câu

journal.window.home.visible.text.say.something.next = . hãy nói điều gì đó, và lời nói sẽ hiện ở đoạn tiếp theo.

journal.window.home.visible.text.some.source.material.was.unavailable = một số nội dung nguồn không có sẵn:

journal.window.home.visible.text.speech.from = lời nói từ

journal.window.home.visible.text.the.local.model.didn.t.finish = không tải xong mô hình trên máy.

journal.window.home.visible.text.the.segment.from = đoạn từ

journal.window.home.visible.text.the.speech.model.didn.t.finish = không tải xong mô hình lời nói.

journal.window.home.visible.text.then.type = rồi gõ

journal.window.home.visible.text.this.isn.t.right = chưa đúng

journal.window.home.visible.text.try.again = thử lại

journal.window.home.visible.text.waiting.for.the.next.segment.this = đang chờ đoạn tiếp theo. việc này có thể mất vài phút.

journal.window.home.visible.text.was.written.out = đã được viết ra.

journal.window.home.visible.text.what.this.summary.covers.wasn.t = không lưu kèm thông tin về những gì bản tóm tắt này bao gồm.

journal.window.home.visible.text.yesterday.is.being.written.up = đang viết bài tổng hợp hôm qua…

journal.window.home.visible.text.your.journal.keeps.everything.until.you = nhật ký của bạn giữ mọi thứ cho đến khi bạn làm vậy.

journal.window.home.vitals.last.check.timestamp = lần kiểm tra cuối: { $checked_at }.

journal.window.home.vitals.last.known = lần gần nhất biết được:{ $slot1 }{ $issue }

journal.window.home.vitals.last.reached.timestamp = lần cuối kết nối tới nhật ký { $last_reached_at }

journal.window.home.week.card.empty = chưa có gì từ tuần này để hiện.

journal.window.home.week.card.first.choose = tuần đầu tiên sẽ có sau khi bạn chọn nơi suy nghĩ diễn ra.

journal.window.home.week.card.first.due.friday = tuần đầu tiên của bạn sẽ có vào thứ sáu.

journal.window.home.week.card.first.due.monday = tuần đầu tiên của bạn sẽ có vào thứ hai.

journal.window.home.week.card.first.due.saturday = tuần đầu tiên của bạn sẽ có vào thứ bảy.

journal.window.home.week.card.first.due.sunday = tuần đầu tiên của bạn sẽ có vào chủ nhật.

journal.window.home.week.card.first.due.thursday = tuần đầu tiên của bạn sẽ có vào thứ năm.

journal.window.home.week.card.first.due.tuesday = tuần đầu tiên của bạn sẽ có vào thứ ba.

journal.window.home.week.card.first.due.wednesday = tuần đầu tiên của bạn sẽ có vào thứ tư.

journal.window.home.week.card.next.choose = tuần tiếp theo sẽ có sau khi bạn chọn nơi suy nghĩ diễn ra.

journal.window.home.week.card.next.due.friday = tuần tiếp theo của bạn sẽ có vào thứ sáu.

journal.window.home.week.card.next.due.monday = tuần tiếp theo của bạn sẽ có vào thứ hai.

journal.window.home.week.card.next.due.saturday = tuần tiếp theo của bạn sẽ có vào thứ bảy.

journal.window.home.week.card.next.due.sunday = tuần tiếp theo của bạn sẽ có vào chủ nhật.

journal.window.home.week.card.next.due.thursday = tuần tiếp theo của bạn sẽ có vào thứ năm.

journal.window.home.week.card.next.due.tuesday = tuần tiếp theo của bạn sẽ có vào thứ ba.

journal.window.home.week.card.next.due.wednesday = tuần tiếp theo của bạn sẽ có vào thứ tư.

journal.window.home.week.card.unchecked = không kiểm tra được tuần của bạn.

journal.window.home.week.cell.accessible.left.out = { $weekday } { $day }, trong nhật ký của bạn, không có ký ức trên trang này

journal.window.home.week.cell.accessible.memory = { $weekday } { $day }, có ký ức từ ngày này

journal.window.home.week.cell.accessible.not.ready = { $weekday } { $day }, chưa kịp sẵn sàng

journal.window.home.week.cell.accessible.nothing.shared = { $weekday } { $day }, chưa có gì trong nhật ký của bạn

journal.window.home.week.cell.accessible.unknown = { $weekday } { $day },{ $legacy_space }

journal.window.home.week.cell.accessible.unreadable = { $weekday } { $day }, không đọc được

journal.window.home.week.day.activities.summary = { $quantity ->
    *[other] hoạt động trong ngày ({ $count })
    }

journal.window.home.week.day.long.friday = thứ sáu

journal.window.home.week.day.long.monday = thứ hai

journal.window.home.week.day.long.saturday = thứ bảy

journal.window.home.week.day.long.sunday = chủ nhật

journal.window.home.week.day.long.thursday = thứ năm

journal.window.home.week.day.long.tuesday = thứ ba

journal.window.home.week.day.long.wednesday = thứ tư

journal.window.home.week.day.open.activities = mở trong trang hoạt động

journal.window.home.week.day.short.fri = T6

journal.window.home.week.day.short.mon = T2

journal.window.home.week.day.short.sat = T7

journal.window.home.week.day.short.sun = CN

journal.window.home.week.day.short.thu = T5

journal.window.home.week.day.short.tue = T3

journal.window.home.week.day.short.wed = T4

journal.window.home.week.day.short.with.number = { $weekday }{ $slot1 }{ $day }

journal.window.home.week.days.heading = từng ngày một

journal.window.home.week.days.no.memory = không có ký ức ở đây từ { $days }.

journal.window.home.week.days.nothing.shared = không có gì trong nhật ký của bạn từ { $days }.

journal.window.home.week.days.unreadable = có nội dung từ{ $slot1 }{ $days }{ $slot2 }không đọc được.

journal.window.home.week.days.unready = { $quantity ->
    *[other] { $days } chưa kịp sẵn sàng.
    }

journal.window.home.week.end = hết tuần.

journal.window.home.week.intro.empty = chưa có gì từ tuần này trên trang này.

journal.window.home.week.intro.memories = { $quantity ->
    *[other] tuần của bạn, mỗi ngày một ký ức trong { $count } ngày.
    }

journal.window.home.week.leave.out.apply.failed = không bỏ mục này ra ngoài được. không có gì thay đổi.

journal.window.home.week.leave.out.undo.failed = không đưa mục này quay lại được. không có gì thay đổi.

journal.window.home.week.left.out.unreadable = không kiểm tra được các ký ức đã bỏ ra ngoài nên mọi thứ đều đang hiện.

journal.window.home.week.load.failed = không tải được tuần này. tải lại để thử lại.

journal.window.home.week.menu.accessible.name = thêm tùy chọn cho{ $slot1 }{ $day }

journal.window.home.week.month.april = tháng 4

journal.window.home.week.month.august = tháng 8

journal.window.home.week.month.december = tháng 12

journal.window.home.week.month.february = tháng 2

journal.window.home.week.month.january = tháng 1

journal.window.home.week.month.july = tháng 7

journal.window.home.week.month.june = tháng 6

journal.window.home.week.month.march = tháng 3

journal.window.home.week.month.may = tháng 5

journal.window.home.week.month.november = tháng 11

journal.window.home.week.month.october = tháng 10

journal.window.home.week.month.september = tháng 9

journal.window.home.week.navigation.next = { $week } →

journal.window.home.week.navigation.previous = ← { $week }

journal.window.home.week.navigation.today = hôm nay

journal.window.home.week.peek.briefing = từ bản tóm tắt hàng ngày cho{ $slot1 }{ $day }

journal.window.home.week.peek.moment = mở khoảnh khắc đó →

journal.window.home.week.peek.open.briefing = mở bản tóm tắt →

journal.window.home.week.peek.open.briefing.accessible.name = mở bản tóm tắt cho { $day }

journal.window.home.week.peek.thinking = mở trong trang suy nghĩ →

journal.window.home.week.said.heading = điều bạn đã nói

journal.window.home.week.said.leave.out.scope = chỉ tuần này thay đổi. điều bạn đã nói vẫn ở lại trong nhật ký của bạn.

journal.window.home.week.said.open = mở nơi bạn đã nói →

journal.window.home.week.said.unreadable = không đọc được danh sách "điều bạn đã nói".

journal.window.home.week.source.link = nguồn

journal.window.home.week.title.current = tuần từ{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.home.week.title.with.year = tuần từ{ $slot1 }{ $day }{ $slot2 }{ $month },{ $slot3 }{ $year }

journal.window.home.week.unreadable.current = tuần từ{ $slot1 }{ $day }{ $slot2 }{ $month }{ $slot3 }không đọc được.

journal.window.home.week.unreadable.with.year = tuần từ{ $slot1 }{ $day }{ $slot2 }{ $month },{ $slot3 }{ $year }, không đọc được.

journal.window.home.welcome.first.week.framing = phần lớn những gì nhật ký của bạn giữ sẽ hữu ích sau khoảng một tuần, khi đã có đủ các ngày của bạn để hiện ra các quy luật. trước mắt, đây là những gì đang diễn ra:

journal.window.home.window.explanation.backup.status.is.unavailable.right.now = hiện không có sẵn trạng thái sao lưu.

journal.window.home.window.explanation.choose.where.the.thinking.happens = chọn nơi suy nghĩ diễn ra

journal.window.home.window.explanation.couldn.t.bring.this.back.nothing = không đưa mục này quay lại được. không có gì thay đổi.

journal.window.home.window.explanation.couldn.t.leave.this.out.nothing = không bỏ mục này ra ngoài được. không có gì thay đổi.

journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last = không làm mới được phần kể lại. đang hiện trạng thái gần nhất biết được.

journal.window.home.window.explanation.couldn.t.refresh.service.status.showing = không làm mới được trạng thái dịch vụ. đang hiện trạng thái gần nhất biết được.

journal.window.home.window.explanation.finish.setting.up.confidential.processing = hoàn tất thiết lập xử lý bảo mật

journal.window.home.window.explanation.finish.setting.up.local.thinking = hoàn tất thiết lập suy nghĩ trên máy

journal.window.home.window.explanation.finish.setting.up.your.own.model = hoàn tất thiết lập mô hình của riêng bạn

journal.window.home.window.explanation.queued.work.status.is.unavailable.right = hiện không có sẵn trạng thái công việc đang xếp hàng.

journal.window.home.window.explanation.reload.to.try.again = tải lại để thử lại.

journal.window.home.window.explanation.service.status.is.unavailable.right.now = hiện không có sẵn trạng thái dịch vụ.

journal.window.home.window.explanation.this.is.where.your.day.comes = đây là nơi ghép lại một ngày của bạn: chuyện gì đã xảy ra, viết thành bài tổng hợp, cùng con người và sự việc liên quan. các mục sẽ hiện ở đây khi những gì bạn chia sẻ với ứng dụng solstone đi vào nhật ký của bạn.

journal.window.home.window.explanation.time.in.each.facet = thời gian theo từng khía cạnh

journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing = ngày hôm qua sẽ hiện ở đây sau khi thiết lập xong xử lý bảo mật.

journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking = ngày hôm qua sẽ hiện ở đây sau khi thiết lập xong suy nghĩ trên máy.

journal.window.home.window.explanation.yesterday.shows.here.once.you.choose = ngày hôm qua sẽ hiện ở đây sau khi bạn chọn nơi suy nghĩ diễn ra.

journal.window.home.window.explanation.yesterday.shows.here.once.your.own = ngày hôm qua sẽ hiện ở đây sau khi thiết lập xong mô hình của riêng bạn.

journal.window.home.window.explanation.yesterday.shows.here.the.morning.after = ngày hôm qua sẽ hiện ở đây vào buổi sáng sau ngày có nội dung đi vào nhật ký của bạn.

journal.window.home.window.explanation.your.first.day.shows.here.by = ngày đầu tiên sẽ hiện ở đây trước 10:00, sau đêm đầu tiên của nhật ký.

journal.window.home.window.explanation.your.journal.s.computer.can.t = máy tính chạy nhật ký của bạn không chạy được suy nghĩ trên máy

journal.window.home.yesterday.activities.heading = hoạt động

journal.window.home.yesterday.experiences.heading = trải nghiệm

journal.window.sol.link.capability.runtime.unavailable = ứng dụng journal không cung cấp môi trường chạy trên máy này

journal.window.sol.link.fit.blocked.gpu.absent = máy tính này không có GPU được hỗ trợ cho suy nghĩ trên máy, nên mô hình của riêng bạn đã được chọn sẵn ở đây.

journal.window.sol.link.fit.blocked.gpu.memory = máy tính này có { $gb } GB bộ nhớ GPU. suy nghĩ trên máy cần GPU có ít nhất 6 GB, nên mô hình của riêng bạn đã được chọn sẵn ở đây.

journal.window.sol.link.fit.blocked.mac.memory = máy mac này có { $gb } GB bộ nhớ. suy nghĩ trên máy cần ít nhất 16 GB, nên mô hình của riêng bạn đã được chọn sẵn ở đây.

journal.window.sol.link.fit.blocked.platform = suy nghĩ trên máy không có trên máy tính này, nên mô hình của riêng bạn đã được chọn sẵn ở đây.

journal.window.sol.link.fit.tight.cpu.transcription = suy nghĩ trên máy chạy được ở đây, nhưng việc chép lời nói sẽ chạy song song trên CPU của bạn. mô hình của riêng bạn được chọn sẵn để máy tính nhẹ hơn, hoặc bạn có thể chọn suy nghĩ trên máy và đặt lịch xử lý ngoài giờ trong trang suy nghĩ.

journal.window.sol.link.fit.tight.gpu.vram = máy tính này có { $gb } GB bộ nhớ GPU. suy nghĩ trên máy chạy được ở đây, nhưng dùng vài GB bộ nhớ khi đang chạy. mô hình của riêng bạn được chọn sẵn để máy tính nhẹ hơn, hoặc bạn có thể chọn suy nghĩ trên máy và đặt lịch xử lý ngoài giờ trong trang suy nghĩ.

journal.window.sol.link.fit.tight.low.ram = máy tính này có { $gb } GB bộ nhớ. suy nghĩ trên máy dùng vài GB bộ nhớ khi đang chạy. mô hình của riêng bạn được chọn sẵn để máy tính nhẹ hơn, hoặc bạn có thể chọn suy nghĩ trên máy và đặt lịch xử lý ngoài giờ trong trang suy nghĩ.

journal.window.sol.link.fit.tight.mac.available = máy mac này hiện còn trống { $gb } GB bộ nhớ. suy nghĩ trên máy dùng vài GB bộ nhớ khi đang chạy. mô hình của riêng bạn được chọn sẵn để máy tính nhẹ hơn, hoặc bạn có thể chọn suy nghĩ trên máy và đặt lịch xử lý ngoài giờ trong trang suy nghĩ.

journal.window.sol.link.fit.tight.mac.gb = máy mac này có { $gb } GB bộ nhớ. suy nghĩ trên máy chạy được ở đây, nhưng dùng vài GB bộ nhớ khi đang chạy. mô hình của riêng bạn được chọn sẵn để máy tính nhẹ hơn, hoặc bạn có thể chọn suy nghĩ trên máy và đặt lịch xử lý ngoài giờ trong trang suy nghĩ.

journal.window.support.report.automatic.disclosure = nhật ký không tự gửi báo cáo hay tự đăng ký bạn với bộ phận hỗ trợ.

journal.window.support.report.open = tạo báo cáo

journal.window.support.report.open.failed = không mở được báo cáo. thử lại.

journal.window.support.report.review.disclosure = tạo báo cáo tại đây. bạn sẽ xem lại mọi thứ trước khi nhật ký mở trang web hỗ trợ.

journal.window.support.requests.link = theo dõi yêu cầu

journal.window.view.activities.date.count = { $quantity ->
    *[other] { $count } hoạt động
    }

journal.window.view.activities.date.none = không có hoạt động

journal.window.view.activities.date.one = hoạt động

journal.window.view.activities.date.other = hoạt động

journal.window.view.activities.description = những gì bạn làm mỗi ngày, theo thứ tự

journal.window.view.activities.keywords = ngày, lịch, khía cạnh, đã làm, cuộc họp, hoạt động

journal.window.view.activities.label = hoạt động

journal.window.view.activities.source = do nhật ký của bạn tổng hợp từ những gì bạn chia sẻ

journal.window.view.agents.description = kết nối tác nhân AI để đọc và tìm trong nhật ký của bạn, trong phạm vi bạn chọn

journal.window.view.agents.keywords = claude, chatgpt, mcp, kết nối, solstone.me, ai, trợ lý, quyền truy cập, quyền riêng tư, tác nhân

journal.window.view.agents.label = tác nhân

journal.window.view.agents.source = các tác nhân bạn kết nối

journal.window.view.atmosphere.description = dùng nhật ký làm máy chủ dữ liệu cá nhân Atmosphere của bạn, hoặc kết nối một tài khoản có sẵn.

journal.window.view.atmosphere.keywords = Bluesky, PDS, AT Protocol, tên handle, solstone.me, Spaces

journal.window.view.atmosphere.label = Atmosphere

journal.window.view.atmosphere.source = nhật ký của bạn và các danh bạ Atmosphere công khai

journal.window.view.backup.description = bản sao lưu được mã hóa của nhật ký mà chỉ bạn đọc được

journal.window.view.backup.keywords = khôi phục, khóa, mã hóa, bản sao, sao lưu, đám mây

journal.window.view.backup.label = sao lưu

journal.window.view.backup.source = nơi lưu trữ của riêng bạn, hoặc nơi lưu trữ do { $slot1 } vận hành

journal.window.view.body.date.count = { $quantity ->
    *[other] { $count } chỉ số
    }

journal.window.view.body.date.none = không có chỉ số

journal.window.view.body.date.one = chỉ số

journal.window.view.body.date.other = chỉ số

journal.window.view.body.description = giấc ngủ, buổi tập và chỉ số nhịp tim

journal.window.view.body.keywords = sức khỏe, giấc ngủ, buổi tập, strava, oura, apple, nhịp tim, bước chân, cân nặng, thể chất, cơ thể

journal.window.view.body.label = cơ thể

journal.window.view.body.source = từ các nguồn và bản nhập bạn đã kết nối

journal.window.view.curation.description = các thay đổi nhật ký đề xuất, để bạn chấp nhận hoặc bỏ qua

journal.window.view.curation.keywords = chọn lọc, xem lại, đề xuất, trùng nhau, gộp

journal.window.view.curation.label = đề xuất

journal.window.view.curation.source = do nhật ký đề xuất trong lúc hoạt động

journal.window.view.entities.description = mọi người, tổ chức, dự án, công cụ và địa điểm nhật ký của bạn giữ, để chỉnh sửa, gộp hoặc ẩn

journal.window.view.entities.keywords = mọi người, tên, tổ chức, công ty, dự án, công cụ, danh bạ, địa điểm, thực thể

journal.window.view.entities.label = thực thể

journal.window.view.entities.source = những tên mà nhật ký của bạn tìm thấy trong nội dung đang giữ

journal.window.view.experiences.date.count = { $quantity ->
    *[other] { $count } trải nghiệm
    }

journal.window.view.experiences.description = những chuyện và khoảnh khắc đáng nhớ được gom từ hoạt động của bạn

journal.window.view.experiences.keywords = chuyện, câu chuyện, điểm nổi bật, khoảnh khắc, ngày, hoạt động, trải nghiệm

journal.window.view.experiences.label = trải nghiệm

journal.window.view.experiences.source = do nhật ký gom từ hoạt động của bạn, hoặc do bạn tạo

journal.window.view.export.description = chuẩn bị tệp ZIP mang theo được chứa nhật ký của bạn để lưu giữ hoặc chuyển sang máy tính khác

journal.window.view.export.keywords = xuất, zip, tải xuống, chuyển, mang theo được, bản sao

journal.window.view.export.label = xuất

journal.window.view.export.source = mọi thứ hiện có trong nhật ký này

journal.window.view.health.description = xem nhật ký của bạn có theo kịp không: xử lý, thiết bị, lỗi

journal.window.view.health.keywords = trạng thái, tình trạng, lỗi, xử lý, hoạt động, sự cố, hỏng, chậm, cập nhật, phiên bản

journal.window.view.health.label = trạng thái

journal.window.view.health.source = các kiểm tra của chính nhật ký

journal.window.view.home.description = bài tổng hợp hôm nay và hôm qua, cùng bất cứ điều gì nhật ký cần ở bạn

journal.window.view.home.keywords = hôm nay, trang chính, hôm qua, bản tóm tắt, tuần

journal.window.view.home.label = hôm nay

journal.window.view.home.source = do nhật ký viết từ mọi thứ bên trong

journal.window.view.import.description = đưa cuộc trò chuyện, lịch, ghi chú, âm thanh và buổi tập vào nhật ký

journal.window.view.import.keywords = tải lên, chatgpt, claude, gemini, lịch, ghi chú, strava, tệp, thêm, nhập

journal.window.view.import.label = nhập

journal.window.view.import.source = những tệp bạn đưa vào

journal.window.view.items.description = tài liệu, ghi chú, bản chép lời, ảnh và ảnh chụp màn hình trong toàn bộ nhật ký của bạn

journal.window.view.items.keywords = tài liệu, ghi chú, pdf, ảnh, ảnh chụp màn hình, bản chép lời, thư mục, bản nhập, tệp, hình ảnh, mục

journal.window.view.items.label = mục

journal.window.view.items.source = từ thư mục, bản nhập và thiết bị của bạn

journal.window.view.map.date.count = { $quantity ->
    *[other] { $count } bản ghi
    }

journal.window.view.map.date.none = không có vị trí

journal.window.view.map.date.one = bản ghi

journal.window.view.map.date.other = bản ghi

journal.window.view.map.description = những nơi bạn đã ở, từng ngày một, cùng những địa điểm bạn đặt tên

journal.window.view.map.keywords = vị trí, địa điểm, ở đâu, gps, du lịch, chuyến đi, bản đồ

journal.window.view.map.label = bản đồ

journal.window.view.map.source = từ ứng dụng solstone trên điện thoại của bạn, sau khi bật vị trí ở đó

journal.window.view.memories.date.holds = có mục

journal.window.view.memories.description = ảnh, cuộc trò chuyện và địa điểm từ một ngày trong nhật ký của bạn

journal.window.view.memories.keywords = bản chép lời, ngày, dòng thời gian, ảnh, cuộc trò chuyện, địa điểm, âm thanh, màn hình, bản ghi âm, đã nói, nghe

journal.window.view.memories.label = ký ức

journal.window.view.memories.source = từ thiết bị và bản nhập của bạn

journal.window.view.more.label = thêm

journal.window.view.network.description = ghép nối điện thoại hoặc máy tính, và cách các thiết bị kết nối tới nhật ký của bạn

journal.window.view.network.keywords = thiết bị, ghép nối, điện thoại, máy tính, riêng tư, liên kết, mã qr, wifi, wi-fi, internet, kết nối, máy tính bảng, mạng

journal.window.view.network.label = kết nối mạng

journal.window.view.network.source = thiết bị của bạn

journal.window.view.notifications.description = đọc phần nhìn lại hàng tuần, thông báo quyền truy cập và cảnh báo lưu trong nhật ký của bạn.

journal.window.view.notifications.keywords = thông báo, cảnh báo, lịch sử

journal.window.view.notifications.label = thông báo

journal.window.view.notifications.source = từ nhật ký của bạn, kể cả khi đã tắt cảnh báo

journal.window.view.search.description = tìm từ và cụm từ ở bất cứ đâu trong nhật ký của bạn

journal.window.view.search.keywords = tìm, tra cứu, tìm kiếm

journal.window.view.search.label = tìm kiếm

journal.window.view.search.source = mọi thứ nhật ký của bạn giữ

journal.window.view.settings.description = hồ sơ, khóa, chép lời, dung lượng lưu trữ và khía cạnh của bạn

journal.window.view.settings.keywords = hồ sơ, khía cạnh, khóa, lưu trữ, thời gian giữ, chép lời, mật khẩu, đăng nhập, ngôn ngữ, múi giờ, quyền riêng tư, xóa, thùng rác, log, cài đặt

journal.window.view.settings.label = cài đặt

journal.window.view.sources.description = thời điểm thiết bị của bạn lần cuối thêm nội dung vào nhật ký.

journal.window.view.sources.keywords = nguồn, thiết bị, âm thanh, màn hình, đã thêm, micrô, camera, email, trình duyệt, điện thoại, quyền riêng tư

journal.window.view.sources.label = nguồn

journal.window.view.sources.source = các thiết bị đã ghép nối của bạn

journal.window.view.speakers.date.count = { $quantity ->
    *[other] { $count } đoạn
    }

journal.window.view.speakers.date.none = không có đoạn

journal.window.view.speakers.date.one = đoạn

journal.window.view.speakers.date.other = đoạn

journal.window.view.speakers.description = giọng nói trong âm thanh của bạn: dạy nhận giọng của bạn, đặt tên người khác, sửa lại ai đã nói gì

journal.window.view.speakers.keywords = giọng nói, người nói, ai, đã nói

journal.window.view.speakers.label = người nói

journal.window.view.speakers.source = các giọng nói trong âm thanh bạn chia sẻ

journal.window.view.stats.description = lượng dữ liệu nhật ký đang giữ và lượng xử lý đã chạy

journal.window.view.stats.keywords = mức dùng, token, ổ đĩa, giờ, con số, lưu trữ, thống kê

journal.window.view.stats.label = thống kê

journal.window.view.stats.source = số liệu đếm của chính nhật ký

journal.window.view.status.label = trạng thái

journal.window.view.support.description = tạo báo cáo hoặc theo dõi báo cáo bạn đã tạo

journal.window.view.support.keywords = trợ giúp, báo cáo, lỗi, sự cố, liên hệ, câu hỏi, hỗ trợ

journal.window.view.support.label = hỗ trợ

journal.window.view.thinking.description = nơi suy nghĩ diễn ra, và mọi lần chạy

journal.window.view.thinking.keywords = mô hình, ai, xử lý, trên máy, claude, gemini, gpt, lần chạy, chatgpt, khóa api, quyền riêng tư, suy nghĩ

journal.window.view.thinking.label = suy nghĩ

journal.window.view.thinking.source = trên máy tính chạy nhật ký của bạn, trên xử lý bảo mật do { $slot1 } vận hành, hoặc bằng mô hình của riêng bạn

journal.window.view.tiles.description = xem, thêm và quản lý các ô trong nhật ký của bạn

journal.window.view.tiles.keywords = ô, web tiles, màn hình, ứng dụng, dasl

journal.window.view.tiles.label = ô

journal.window.view.tiles.source = xây dựng trên Web Tiles, một chuẩn mở

journal.window.view.transcripts.date.count = { $quantity ->
    *[other] { $count } đoạn
    }

journal.window.view.transcripts.date.none = không có đoạn

journal.window.view.transcripts.date.one = đoạn

journal.window.view.transcripts.date.other = đoạn

journal.window.view.transcripts.description = những gì đã nói và hiện trên màn hình, từng khoảnh khắc, kèm âm thanh

journal.window.view.transcripts.label = bản chép lời

journal.window.view.transcripts.source = từ micrô và màn hình của bạn qua ứng dụng solstone, và từ các bản nhập

journal.window.view.year.description = cả một năm cùng lúc: từng ngày, cùng từng địa điểm và tên theo tuần

journal.window.view.year.keywords = năm, lịch, địa điểm, mọi người, tên, tuần

journal.window.view.year.label = năm

journal.window.view.year.source = được đếm từ những gì nhật ký của bạn giữ
