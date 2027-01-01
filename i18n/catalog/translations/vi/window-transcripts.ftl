journal.setup.folder.change = đổi thư mục

journal.setup.folder.continue = tiếp tục

journal.setup.folder.help = nơi giữ nhật ký của bạn trên máy tính chạy nhật ký.

journal.setup.folder.title = thư mục nhật ký

journal.setup.help.text = đang vướng hay có câu hỏi?

journal.setup.identity.ca.invalid = CA cục bộ không hợp lệ: { $detail }

journal.setup.identity.ca.randomness.unavailable = không có nguồn tạo số ngẫu nhiên CSPRNG của hệ thống

journal.setup.identity.foreign = không xác minh được bản cài này.{ $paragraph }chi tiết: { $error }{ $paragraph }công cụ dòng lệnh hoặc hỗ trợ chạy nền trên máy tính này do một bản cài { $platform } khác thiết lập nên không có gì thay đổi.

journal.setup.identity.invalid = trạng thái liên kết cục bộ không hợp lệ: { $detail }

journal.setup.identity.io.error = { $path }: { $error }

journal.setup.identity.locations = không xác minh được bản cài này.{ $paragraph }chi tiết: { $error }{ $paragraph }không có sẵn các vị trí khôi phục thiết lập ban đầu: { $location_error }

journal.setup.identity.lock.timeout = không lấy được khóa cho { $path } trong { $seconds } giây

journal.setup.identity.mark.asset.invalid = tệp dấu nhận biết không hợp lệ: { $detail }

journal.setup.identity.mark.jid.invalid = id nhật ký không hợp lệ: { $detail }

journal.setup.identity.no.candidate = không có đề xuất danh tính liên kết nào đã chuẩn bị

journal.setup.identity.program.folder = cài lại hoặc gỡ cài đặt sẽ xóa thư mục chương trình này. chọn vị trí nhật ký ở ngoài thư mục đó. nếu nhật ký của bạn đã nằm ở đó, thoát ứng dụng journal. nếu đã thiết lập ban đầu xong, chạy `solstone journal service stop`, rồi `solstone journal service uninstall` và chờ lệnh chạy xong. chuyển toàn bộ thư mục nhật ký ra ngoài thư mục chương trình trước khi cài lại hoặc gỡ cài đặt, rồi chọn vị trí mới bằng `solstone journal setup --accept-existing-journal --journal "D:\journal"`, thay D:\journal bằng vị trí mới.

journal.setup.identity.recover = không xác minh được bản cài này.{ $paragraph }chi tiết: { $error }{ $paragraph }để khôi phục, dừng dịch vụ, gỡ các tệp đã tạo khi thiết lập ban đầu của bản cài này rồi chạy lại `{ $setup }`:{ $stop_service }{ $steps }{ $paragraph }nhật ký của bạn không bị đụng tới. không tệp nào trong số này giữ ký ức của bạn.

journal.setup.identity.spki.invalid = SPKI nhật ký không hợp lệ: { $detail }

journal.setup.identity.state.ca.bundle.is.not.a.directory = trạng thái liên kết cục bộ không hợp lệ: gói CA không phải thư mục

journal.setup.identity.state.candidate.ca.is.not.a.directory = trạng thái liên kết cục bộ không hợp lệ: CA đề xuất không phải thư mục

journal.setup.identity.state.candidate.cert.pem = trạng thái liên kết cục bộ không hợp lệ: { $candidate_cert }: { $error }

journal.setup.identity.state.candidate.directory = trạng thái liên kết cục bộ không hợp lệ: thư mục đề xuất: { $error }

journal.setup.identity.state.candidate.private.pem = trạng thái liên kết cục bộ không hợp lệ: { $candidate_key }: { $error }

journal.setup.identity.state.cert.pem = trạng thái liên kết cục bộ không hợp lệ: { $cert_file }: { $error }

journal.setup.identity.state.identity.directory = trạng thái liên kết cục bộ không hợp lệ: thư mục danh tính: { $error }

journal.setup.identity.state.private.pem = trạng thái liên kết cục bộ không hợp lệ: { $key_file }: { $error }

journal.setup.identity.state.state.instance.id.does.not.match.the.ca.public.key = trạng thái liên kết cục bộ không hợp lệ: { $identity_key } trong trạng thái không khớp với khóa công khai CA

journal.setup.identity.state.state.json = trạng thái liên kết cục bộ không hợp lệ: { $state_file }: { $error }

journal.setup.identity.state.state.json.instance.id.is.missing = trạng thái liên kết cục bộ không hợp lệ: thiếu { $identity_key } trong { $state_file }

journal.setup.identity.state.state.json.locked.at.is.missing = trạng thái liên kết cục bộ không hợp lệ: thiếu { $locked_key } trong { $state_file }

journal.setup.identity.state.state.json.must.be.an.object = trạng thái liên kết cục bộ không hợp lệ: { $state_file } phải là một đối tượng

journal.setup.identity.uncertain = không xác minh được bản cài này.{ $paragraph }chi tiết: { $error }{ $paragraph }quá trình thiết lập ban đầu không xác định được công cụ dòng lệnh hay hỗ trợ chạy nền thuộc về bản cài nào. giữ nguyên các mục đó và gửi kèm chi tiết này trong yêu cầu hỗ trợ.

journal.setup.identity.windows = không xác minh được bản cài này.{ $paragraph }chi tiết: { $error }{ $paragraph }để khôi phục, trước tiên chạy `{ $uninstall }`. nếu không chạy được, dừng tại đây và gửi kèm chi tiết này trong yêu cầu hỗ trợ. nếu chạy xong, chạy các lệnh sau trong { $shell }, rồi chạy lại `{ $setup }`:{ $commands }{ $paragraph }nhật ký của bạn không bị đụng tới. không tệp nào trong số này giữ ký ức của bạn.

journal.setup.thinking.change = thay đổi

journal.setup.thinking.check.unknown = không kiểm tra được thiết lập trên máy.

journal.setup.thinking.choose.later = chọn cách suy nghĩ khi bạn sẵn sàng. nhật ký của bạn sẽ giữ mọi thứ cho đến lúc đó.

journal.setup.thinking.default.line = trên máy tính chạy nhật ký của bạn · { $size }

journal.setup.thinking.later = quyết định sau

journal.setup.thinking.requirements = yêu cầu

journal.setup.thinking.size.unknown = không rõ dung lượng tải xuống

journal.window.dashboard.lock.delete = xóa

journal.window.dashboard.lock.demo = để đăng công khai trang tổng quan này, chuẩn bị một bản sao nhật ký riêng không có mã PIN.

journal.window.dashboard.lock.enter = nhập

journal.window.dashboard.lock.forgot = quên mã PIN?

journal.window.dashboard.lock.heading = trang tổng quan của nhật ký đã khóa

journal.window.dashboard.lock.import.hint = màn hình nhập sẽ mở sau khi bạn mở khóa.

journal.window.dashboard.lock.memories = ký ức của bạn vẫn ở trong nhật ký.

journal.window.dashboard.lock.now = khóa

journal.window.dashboard.lock.now.hint = khóa trang tổng quan ngay

journal.window.dashboard.lock.other = nhật ký vừa phản hồi có thể không phải của bạn. những gì bạn đang mở chỉ tạm ẩn, không mất. thử lại. nếu vẫn thấy thông báo này, chuyển đến hôm nay để bắt đầu mới trong nhật ký vừa phản hồi.

journal.window.dashboard.lock.prompt = nhập mã PIN nhật ký của bạn

journal.window.dashboard.lock.prompt.switched = nhập mã PIN của nhật ký này

journal.window.dashboard.lock.recover = trên thiết bị giữ nhật ký của bạn, chọn "gỡ mã PIN trang tổng quan" trong ứng dụng journal. nếu nhật ký của bạn chạy trên máy tính, bạn có thể chạy lệnh này ở đó.

journal.window.dashboard.lock.retry = thử lại

journal.window.dashboard.lock.retry.detail = kiểm tra kết nối tới nhật ký của bạn rồi thử lại.

journal.window.dashboard.lock.switched = đây không phải nhật ký lúc trước ở tab này. chỉ nhập mã PIN nếu bạn muốn mở nhật ký này.

journal.window.dashboard.lock.switched.check = kiểm tra xem đây là nhật ký nào trước khi nhập mã PIN.

journal.window.dashboard.lock.unavailable = không kết nối được tới nhật ký của bạn

journal.window.dashboard.lock.unsure = không rõ đây có phải nhật ký của bạn không

journal.window.dashboard.lock.wait = nhập sai quá nhiều lần. chờ một lát rồi thử lại.

journal.window.dashboard.lock.wrong = sai mã PIN. thử lại.

journal.window.devices.inspect.aria = kiểm tra { $device }

journal.window.devices.security.update.needed = cần cập nhật bảo mật

journal.window.devices.security.version.running = đang chạy { $installed } · cập nhật lên { $fixed_in } trở lên

journal.window.devices.security.version.target = cập nhật lên { $fixed_in } trở lên

journal.window.map.accessible.name.edit.this.place = sửa địa điểm này

journal.window.map.accessible.name.location.accuracy = độ chính xác vị trí

journal.window.map.accessible.name.map = bản đồ

journal.window.map.accessible.name.map.of.the.records.listed.here = bản đồ các bản ghi liệt kê ở đây, gồm thị trấn và ranh giới

journal.window.map.accessible.name.more.of.your.location = thêm thông tin về vị trí của bạn

journal.window.map.accessible.name.other.weeks.and.this.month = các tuần khác và tháng này

journal.window.map.accessible.name.the.day.in.order = ngày này, theo thứ tự

journal.window.map.accessible.name.the.stops.across.the.day.shown = các điểm dừng trong ngày, liệt kê bên dưới

journal.window.map.accessible.name.visits.and.stays.across.the.day = các lần ghé và lần ở lại trong ngày

journal.window.map.accessible.name.zoom = thu phóng

journal.window.map.accessible.name.zoom.in = phóng to

journal.window.map.accessible.name.zoom.out = thu nhỏ

journal.window.map.accuracy.download.button = tải xuống { $size }

journal.window.map.accuracy.download.explanation = dung lượng{ $slot1 }{ $size }{ $slot2 }từ { $slot3 }, cùng một tệp tải xuống cho mọi người nên việc tải không tiết lộ bạn đã đi đâu. tên địa điểm được tra cứu trên máy tính của bạn.

journal.window.map.accuracy.download.progress = đang tải xuống độ chính xác vị trí:{ $slot1 }{ $received }{ $slot2 }/{ $slot3 }{ $total }. bạn vẫn có thể tiếp tục dùng nhật ký khi đang tải xuống.

journal.window.map.accuracy.explanation.names = lần ghé mà điện thoại báo về được đặt tên theo các địa điểm nằm trong sai số của điện thoại: "gần { $slot1 }".

journal.window.map.accuracy.explanation.outlines = lần ghé mà điện thoại báo về được đặt tên theo tòa nhà, công viên hay khuôn viên chứa lần ghé đó, và theo các địa điểm nằm trong sai số của điện thoại: "tại { $slot1 }", "gần { $slot2 }".

journal.window.map.accuracy.offered.names = khi có độ chính xác vị trí, lần ghé mà điện thoại báo về được đặt tên theo các địa điểm nằm trong sai số của điện thoại: "gần { $slot1 }".

journal.window.map.accuracy.offered.outlines = khi có độ chính xác vị trí, lần ghé mà điện thoại báo về được đặt tên theo tòa nhà, công viên hay khuôn viên chứa lần ghé đó, và theo các địa điểm nằm trong sai số của điện thoại: "tại { $slot1 }", "gần { $slot2 }".

journal.window.map.accuracy.remove.effect = giải phóng { $storage }; tên địa điểm quay về tên thị trấn lân cận.

journal.window.map.accuracy.status.verification.unavailable = không xác minh được các gói độ chính xác đã cài

journal.window.map.accuracy.storage.insufficient = không đủ dung lượng trống: độ chính xác vị trí cần { $required_storage } trống, cộng thêm một chút khoảng trống dự phòng.

journal.window.map.accuracy.update.available = độ chính xác vị trí đang bật. đã có bản tải xuống mới hơn từ updates.solstone.app: { $size }.

journal.window.map.area.label.at.place = tại{ $slot1 }{ $name }

journal.window.map.area.label.inside = trong{ $slot1 }{ $place }

journal.window.map.area.label.inside.qualified = trong{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near = gần{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near.place = gần{ $slot1 }{ $name }

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = nơi không có thị trấn có tên gần đó

journal.window.map.attribution.base = towns from { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · borders from Natural Earth

journal.window.map.attribution.outlines = towns from { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · borders from Natural Earth · places and outlines from { $overture_start }Overture Maps{ $overture_end }

journal.window.map.attribution.places = towns from { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · borders from Natural Earth · places from { $overture_start }Overture Maps{ $overture_end }

journal.window.map.button.label.clear = bỏ chọn

journal.window.map.button.label.download.again = tải xuống lại

journal.window.map.button.label.fit = vừa khung

journal.window.map.button.label.remove.location.accuracy = gỡ độ chính xác vị trí

journal.window.map.button.label.save = lưu

journal.window.map.button.label.show.on.the.map = hiện trên bản đồ

journal.window.map.button.label.update = cập nhật

journal.window.map.calendar.day.name = { $state ->
    [stops] { $date }, có điểm dừng
    [elsewhere] { $date }, có điểm dừng ở nơi khác: { $places }
    [no-stops] { $date }, không có điểm dừng
    [no-location] { $date }, không giữ vị trí
    [unreadable] { $date }, không đọc được vị trí
    [kept] { $date }, có giữ vị trí
   *[unknown] { $date }, { $state_label }
}

journal.window.map.calendar.day.name.selected = { $state ->
    [stops] { $date }, có điểm dừng, có điểm dừng ở khu vực đã chọn
    [elsewhere] { $date }, có điểm dừng ở nơi khác: { $places }, có điểm dừng ở khu vực đã chọn
    [no-stops] { $date }, không có điểm dừng, có điểm dừng ở khu vực đã chọn
    [no-location] { $date }, không giữ vị trí, có điểm dừng ở khu vực đã chọn
    [unreadable] { $date }, không đọc được vị trí, có điểm dừng ở khu vực đã chọn
    [kept] { $date }, có giữ vị trí, có điểm dừng ở khu vực đã chọn
   *[unknown] { $date }, { $state_label }, có điểm dừng ở khu vực đã chọn
}

journal.window.map.calendar.group.accessible.name = các ngày trong{ $slot1 }{ $month }. dùng phím mũi tên để di chuyển giữa các ngày.

journal.window.map.calendar.location.kept = có giữ vị trí

journal.window.map.calendar.location.none = không giữ vị trí

journal.window.map.calendar.stops.elsewhere = có điểm dừng ở nơi khác

journal.window.map.calendar.stops.here = có điểm dừng ở đây

journal.window.map.calendar.stops.none = không có điểm dừng

journal.window.map.count.area = { $quantity ->
   *[other] { $count } khu vực
}

journal.window.map.count.day = { $quantity ->
   *[other] { $count } ngày
}

journal.window.map.count.night = { $quantity ->
   *[other] { $count } đêm
}

journal.window.map.count.photo = { $quantity ->
   *[other] { $count } ảnh
}

journal.window.map.count.photo.over = { $quantity ->
   *[other] { $count } ảnh trong { $duration }
}

journal.window.map.count.reading = { $quantity ->
   *[other] { $count } điểm vị trí
}

journal.window.map.count.spot = { $quantity ->
   *[other] { $count } điểm
}

journal.window.map.count.visit = { $quantity ->
   *[other] { $count } lần ghé
}

journal.window.map.date.long = { $weekday },{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.map.date.short = { $day }{ $slot1 }{ $month }

journal.window.map.date.short.weekday = { $weekday }{ $slot1 }{ $date }

journal.window.map.date.short.weekday.comma = { $weekday },{ $slot1 }{ $date }

journal.window.map.date.short.year = { $day }{ $slot1 }{ $month },{ $slot2 }{ $year }

journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $first }{ $slot1 }đến{ $slot2 }{ $last }

journal.window.map.day.location.none = nhật ký của bạn không có vị trí nào vào { $date }. vị trí có thể đã tạm dừng hoặc tắt, hoặc có thể điện thoại chưa kết nối được tới nhật ký của bạn. nhật ký không biết được là trường hợp nào.

journal.window.map.device.android.phone = điện thoại { $slot1 }

journal.window.map.device.android.tablet = máy tính bảng { $slot1 }

journal.window.map.device.detail.tier.balanced = mức chi tiết trong ứng dụng solstone: { $level_start }địa điểm + đi và về{ $level_end }.

journal.window.map.device.detail.tier.full = mức chi tiết trong ứng dụng solstone: { $level_start }bức tranh đầy đủ{ $level_end }.

journal.window.map.device.detail.tier.light = mức chi tiết trong ứng dụng solstone: { $level_start }chỉ địa điểm{ $level_end }.

journal.window.map.device.from = từ{ $slot1 }{ $device }

journal.window.map.device.from.android.phone = từ điện thoại android của bạn

journal.window.map.device.from.android.phone.named = từ điện thoại android của bạn ({ $device_name })

journal.window.map.device.from.android.tablet = từ máy tính bảng android của bạn

journal.window.map.device.from.android.tablet.named = từ máy tính bảng android của bạn ({ $device_name })

journal.window.map.device.from.checkin = { $quantity ->
   *[other] từ lượt check-in của bạn
}

journal.window.map.device.from.ipad = từ ipad của bạn

journal.window.map.device.from.ipad.named = từ ipad của bạn ({ $device_name })

journal.window.map.device.from.iphone = từ iphone của bạn

journal.window.map.device.from.iphone.named = từ iphone của bạn ({ $device_name })

journal.window.map.device.from.phone = từ điện thoại của bạn

journal.window.map.device.from.phone.named = từ điện thoại của bạn ({ $device_name })

journal.window.map.device.from.photo = { $quantity ->
   *[other] từ ảnh của bạn
}

journal.window.map.device.from.tablet = từ máy tính bảng của bạn

journal.window.map.device.from.tablet.named = từ máy tính bảng của bạn ({ $device_name })

journal.window.map.device.from.watch = từ đồng hồ của bạn

journal.window.map.device.from.watch.named = từ đồng hồ của bạn ({ $device_name })

journal.window.map.device.interrupted.android.phone = { $quantity ->
   *[other] điện thoại android của bạn báo vị trí bị gián đoạn { $count } lần trong ngày này.
}

journal.window.map.device.interrupted.android.phone.twice = điện thoại android của bạn báo vị trí bị gián đoạn hai lần trong ngày này.

journal.window.map.device.interrupted.android.tablet = { $quantity ->
   *[other] máy tính bảng android của bạn báo vị trí bị gián đoạn { $count } lần trong ngày này.
}

journal.window.map.device.interrupted.android.tablet.twice = máy tính bảng android của bạn báo vị trí bị gián đoạn hai lần trong ngày này.

journal.window.map.device.interrupted.ipad = { $quantity ->
   *[other] ipad của bạn báo vị trí bị gián đoạn { $count } lần trong ngày này.
}

journal.window.map.device.interrupted.ipad.twice = ipad của bạn báo vị trí bị gián đoạn hai lần trong ngày này.

journal.window.map.device.interrupted.iphone = { $quantity ->
   *[other] iphone của bạn báo vị trí bị gián đoạn { $count } lần trong ngày này.
}

journal.window.map.device.interrupted.iphone.twice = iphone của bạn báo vị trí bị gián đoạn hai lần trong ngày này.

journal.window.map.device.interrupted.phone = { $quantity ->
   *[other] điện thoại của bạn báo vị trí bị gián đoạn { $count } lần trong ngày này.
}

journal.window.map.device.interrupted.phone.twice = điện thoại của bạn báo vị trí bị gián đoạn hai lần trong ngày này.

journal.window.map.device.interrupted.tablet = { $quantity ->
   *[other] máy tính bảng của bạn báo vị trí bị gián đoạn { $count } lần trong ngày này.
}

journal.window.map.device.interrupted.tablet.twice = máy tính bảng của bạn báo vị trí bị gián đoạn hai lần trong ngày này.

journal.window.map.device.interrupted.unknown = { $quantity ->
   *[other] { $device } của bạn báo vị trí bị gián đoạn { $count } lần trong ngày này.
}

journal.window.map.device.interrupted.unknown.twice = { $device } của bạn báo vị trí bị gián đoạn hai lần trong ngày này.

journal.window.map.device.interrupted.watch = { $quantity ->
   *[other] đồng hồ của bạn báo vị trí bị gián đoạn { $count } lần trong ngày này.
}

journal.window.map.device.interrupted.watch.twice = đồng hồ của bạn báo vị trí bị gián đoạn hai lần trong ngày này.

journal.window.map.device.phone = điện thoại

journal.window.map.device.possessive = { $device }{ $slot1 }của bạn

journal.window.map.device.possessive.named = { $device }{ $slot1 }của bạn{ $slot2 }({ $name })

journal.window.map.device.precision.off = vị trí chính xác đang tắt cho solstone trên { $device } của bạn nên điểm vị trí chỉ nêu tên thị trấn, không nêu tòa nhà.

journal.window.map.device.precision.off.android.phone = vị trí chính xác đang tắt cho solstone trên điện thoại android của bạn nên điểm vị trí chỉ nêu tên thị trấn, không nêu tòa nhà.

journal.window.map.device.precision.off.android.tablet = vị trí chính xác đang tắt cho solstone trên máy tính bảng android của bạn nên điểm vị trí chỉ nêu tên thị trấn, không nêu tòa nhà.

journal.window.map.device.precision.off.ipad = vị trí chính xác đang tắt cho solstone trên ipad của bạn nên điểm vị trí chỉ nêu tên thị trấn, không nêu tòa nhà.

journal.window.map.device.precision.off.iphone = vị trí chính xác đang tắt cho solstone trên iphone của bạn nên điểm vị trí chỉ nêu tên thị trấn, không nêu tòa nhà.

journal.window.map.device.precision.off.phone = vị trí chính xác đang tắt cho solstone trên điện thoại của bạn nên điểm vị trí chỉ nêu tên thị trấn, không nêu tòa nhà.

journal.window.map.device.precision.off.tablet = vị trí chính xác đang tắt cho solstone trên máy tính bảng của bạn nên điểm vị trí chỉ nêu tên thị trấn, không nêu tòa nhà.

journal.window.map.device.precision.off.watch = vị trí chính xác đang tắt cho solstone trên đồng hồ của bạn nên điểm vị trí chỉ nêu tên thị trấn, không nêu tòa nhà.

journal.window.map.device.stay.android.phone = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của điện thoại android

journal.window.map.device.stay.android.phone.named = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của điện thoại android ({ $device_name })

journal.window.map.device.stay.android.tablet = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của máy tính bảng android

journal.window.map.device.stay.android.tablet.named = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của máy tính bảng android ({ $device_name })

journal.window.map.device.stay.ipad = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của ipad

journal.window.map.device.stay.ipad.named = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của ipad ({ $device_name })

journal.window.map.device.stay.iphone = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của iphone

journal.window.map.device.stay.iphone.named = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của iphone ({ $device_name })

journal.window.map.device.stay.phone = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của điện thoại

journal.window.map.device.stay.phone.named = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của điện thoại ({ $device_name })

journal.window.map.device.stay.tablet = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của máy tính bảng

journal.window.map.device.stay.tablet.named = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của máy tính bảng ({ $device_name })

journal.window.map.device.stay.watch = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của đồng hồ

journal.window.map.device.stay.watch.named = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của đồng hồ ({ $device_name })

journal.window.map.device.tablet = máy tính bảng

journal.window.map.device.visit.android.phone = lần ghé mà điện thoại android của bạn báo về

journal.window.map.device.visit.android.phone.named = lần ghé mà điện thoại android của bạn ({ $device_name }) báo về

journal.window.map.device.visit.android.tablet = lần ghé mà máy tính bảng android của bạn báo về

journal.window.map.device.visit.android.tablet.named = lần ghé mà máy tính bảng android của bạn ({ $device_name }) báo về

journal.window.map.device.visit.ipad = lần ghé mà ipad của bạn báo về

journal.window.map.device.visit.ipad.named = lần ghé mà ipad của bạn ({ $device_name }) báo về

journal.window.map.device.visit.iphone = lần ghé mà iphone của bạn báo về

journal.window.map.device.visit.iphone.named = lần ghé mà iphone của bạn ({ $device_name }) báo về

journal.window.map.device.visit.phone = lần ghé mà điện thoại của bạn báo về

journal.window.map.device.visit.phone.named = lần ghé mà điện thoại của bạn ({ $device_name }) báo về

journal.window.map.device.visit.tablet = lần ghé mà máy tính bảng của bạn báo về

journal.window.map.device.visit.tablet.named = lần ghé mà máy tính bảng của bạn ({ $device_name }) báo về

journal.window.map.device.visit.watch = lần ghé mà đồng hồ của bạn báo về

journal.window.map.device.visit.watch.named = lần ghé mà đồng hồ của bạn ({ $device_name }) báo về

journal.window.map.disclosure.label.how.nights.are.counted = cách đếm số đêm

journal.window.map.disclosure.label.how.places.are.worked.out = cách xác định địa điểm

journal.window.map.disclosure.label.how.the.month.is.drawn = cách vẽ bản đồ tháng

journal.window.map.disclosure.label.how.this.is.drawn = cách vẽ bản đồ này

journal.window.map.disclosure.label.licences = giấy phép

journal.window.map.disclosure.label.why.these.words = vì sao hiển thị như vậy

journal.window.map.entry.area.town.away.reason = { $town } là thị trấn đại diện phù hợp nhất cho khu vực này, cách { $distance }.

journal.window.map.entry.checkin.margin.too.wide = địa điểm của lượt check-in này có thể là cả thị trấn hoặc khu vực, quá rộng để nêu tên tòa nhà hay các địa điểm gần đó.

journal.window.map.entry.checkin.within = vị trí của lượt check-in, kèm sai số, nằm trong { $area }.

journal.window.map.entry.checkin.within.inside.place = vị trí của lượt check-in có sai số trong phạm vi { $margin }, và toàn bộ phạm vi đó nằm trong { $place }.

journal.window.map.entry.checkin.within.near.place = { $place } cách { $distance }; vị trí của lượt check-in có sai số trong phạm vi { $margin }.

journal.window.map.entry.checkin.within.near.place.category = { $place } ({ $category }) cách { $distance }; vị trí của lượt check-in có sai số trong phạm vi { $margin }.

journal.window.map.entry.lines.unreadable = { $quantity ->
   *[other] { $count } dòng mà nhật ký không đọc được
}

journal.window.map.entry.margin.within = toàn bộ khu vực đó nằm trong { $area }.

journal.window.map.entry.open.arrival = cho đến { $departure }, không rõ giờ đến

journal.window.map.entry.open.departure = từ { $arrival }, không báo giờ rời

journal.window.map.entry.photo.within = vị trí của ảnh, kèm sai số, nằm trong { $area }.

journal.window.map.entry.photo.within.inside.place = vị trí của ảnh có sai số trong phạm vi { $margin }, và toàn bộ phạm vi đó nằm trong { $place }.

journal.window.map.entry.photo.within.near.place = { $place } cách { $distance }; vị trí của ảnh có sai số trong phạm vi { $margin }.

journal.window.map.entry.photo.within.near.place.category = { $place } ({ $category }) cách { $distance }; vị trí của ảnh có sai số trong phạm vi { $margin }.

journal.window.map.entry.photo.within.too.wide = vị trí của ảnh có sai số trong phạm vi { $margin }, quá rộng để nêu tên tòa nhà hay các địa điểm gần đó.

journal.window.map.entry.precision.approximate = gần đúng

journal.window.map.entry.readings.rough = { $quantity ->
   *[other] { $count } điểm vị trí chỉ gần đúng, sai số từ { $distance } trở lên
}

journal.window.map.entry.readings.within = mọi điểm vị trí ở đây, kèm sai số, đều nằm trong { $area }.

journal.window.map.entry.reported.visit = lần ghé{ $slot1 }{ $device }{ $slot2 }báo về

journal.window.map.entry.stay.precise.within.reason = { $quantity ->
   *[other] nhật ký xác định lần ở lại này từ { $count } điểm vị trí chính xác không cách điểm đầu tiên quá { $distance } trong ít nhất năm phút. giờ bắt đầu và kết thúc lấy từ điểm đầu và điểm cuối.
}

journal.window.map.entry.stay.recorded.device = lần ở lại mà nhật ký của bạn xác định từ các điểm vị trí của { $device }

journal.window.map.entry.stay.within = các điểm vị trí này, kèm sai số, đều nằm trong { $area }.

journal.window.map.entry.stay.within.inside.place = các điểm vị trí này, kèm sai số, đều cách tâm không quá { $margin }, và toàn bộ phạm vi đó nằm trong { $place }.

journal.window.map.entry.stay.within.near.place = { $place } cách { $distance }; các điểm vị trí này, kèm sai số, đều cách tâm không quá { $margin }.

journal.window.map.entry.stay.within.near.place.category = { $place } ({ $category }) cách { $distance }; các điểm vị trí này, kèm sai số, đều cách tâm không quá { $margin }.

journal.window.map.entry.time.arrival = đến{ $slot1 }{ $time }

journal.window.map.entry.time.departure = rời{ $slot1 }{ $time }

journal.window.map.entry.time.missing.arrival = không rõ giờ đến

journal.window.map.entry.time.missing.departure = không báo giờ rời

journal.window.map.entry.transcripts.segments = { $quantity ->
   *[other] mở trong màn hình ký ức: { $count } đoạn
}

journal.window.map.entry.visit.within = vị trí thiết bị của bạn, kèm sai số, nằm trong { $area }.

journal.window.map.entry.visit.within.inside.place = thiết bị xác định vị trí của bạn trong phạm vi { $margin }, và toàn bộ phạm vi đó nằm trong { $place }.

journal.window.map.entry.visit.within.near.place = { $place } cách { $distance }; thiết bị xác định vị trí của bạn trong phạm vi { $margin }.

journal.window.map.entry.visit.within.near.place.category = { $place } ({ $category }) cách { $distance }; thiết bị xác định vị trí của bạn trong phạm vi { $margin }.

journal.window.map.entry.visit.within.too.wide = thiết bị xác định vị trí của bạn trong phạm vi { $margin }, quá rộng để nêu tên tòa nhà hay các địa điểm gần đó.

journal.window.map.field.label.call.it = gọi là

journal.window.map.field.label.hide.this.place = ẩn địa điểm này

journal.window.map.field.label.name = tên

journal.window.map.heading.couldn.t.open.this.day.s = không mở được vị trí của ngày này.

journal.window.map.heading.no.location.in.your.journal.yet = chưa có vị trí trong nhật ký của bạn

journal.window.map.heading.no.location.kept.for.this.day = không giữ vị trí cho ngày này

journal.window.map.label.about.distance = khoảng { $distance }

journal.window.map.leaflet.zoom.in = phóng to

journal.window.map.leaflet.zoom.out = thu nhỏ

journal.window.map.link.label.next.month = tháng sau

journal.window.map.link.label.open.in.transcripts = mở trong màn hình ký ức

journal.window.map.link.label.open.the.day = mở ngày này

journal.window.map.link.label.place = địa điểm

journal.window.map.link.label.places = địa điểm

journal.window.map.link.label.previous.month = tháng trước

journal.window.map.link.label.the.day = ngày

journal.window.map.link.label.the.week.after = tuần sau

journal.window.map.link.label.the.week.before = tuần trước

journal.window.map.link.label.this.month = tháng này

journal.window.map.link.label.this.week = tuần này

journal.window.map.month.area.around = quanh{ $slot1 }{ $name }

journal.window.map.month.area.clipped = chỉ tính phần nằm trong { $month }.

journal.window.map.month.area.days.in.month = { $quantity ->
   *[other] { $count } ngày trong tháng này
}

journal.window.map.month.area.days.ratio = { $days_with_stops }/{ $days_in_month }

journal.window.map.month.area.days.show.all = { $quantity ->
   *[other] hiện cả { $count } ngày
}

journal.window.map.month.area.distance.first = { $direction ->
   *[east] cách khu vực đầu tiên { $distance } về phía đông
    [north-east] cách khu vực đầu tiên { $distance } về phía đông bắc
    [north] cách khu vực đầu tiên { $distance } về phía bắc
    [north-west] cách khu vực đầu tiên { $distance } về phía tây bắc
    [west] cách khu vực đầu tiên { $distance } về phía tây
    [south-west] cách khu vực đầu tiên { $distance } về phía tây nam
    [south] cách khu vực đầu tiên { $distance } về phía nam
    [south-east] cách khu vực đầu tiên { $distance } về phía đông nam
}

journal.window.map.month.area.distance.month = { $direction ->
   *[east] cách khu vực có nhiều ngày nhất { $distance } về phía đông
    [north-east] cách khu vực có nhiều ngày nhất { $distance } về phía đông bắc
    [north] cách khu vực có nhiều ngày nhất { $distance } về phía bắc
    [north-west] cách khu vực có nhiều ngày nhất { $distance } về phía tây bắc
    [west] cách khu vực có nhiều ngày nhất { $distance } về phía tây
    [south-west] cách khu vực có nhiều ngày nhất { $distance } về phía tây nam
    [south] cách khu vực có nhiều ngày nhất { $distance } về phía nam
    [south-east] cách khu vực có nhiều ngày nhất { $distance } về phía đông nam
}

journal.window.map.month.area.distance.trip = { $direction ->
   *[east] cách khu vực có nhiều ngày nhất của chuyến đi này { $distance } về phía đông
    [north-east] cách khu vực có nhiều ngày nhất của chuyến đi này { $distance } về phía đông bắc
    [north] cách khu vực có nhiều ngày nhất của chuyến đi này { $distance } về phía bắc
    [north-west] cách khu vực có nhiều ngày nhất của chuyến đi này { $distance } về phía tây bắc
    [west] cách khu vực có nhiều ngày nhất của chuyến đi này { $distance } về phía tây
    [south-west] cách khu vực có nhiều ngày nhất của chuyến đi này { $distance } về phía tây nam
    [south] cách khu vực có nhiều ngày nhất của chuyến đi này { $distance } về phía nam
    [south-east] cách khu vực có nhiều ngày nhất của chuyến đi này { $distance } về phía đông nam
}

journal.window.map.month.area.live.days = { $quantity ->
   *[other] { $name }, { $count } ngày trong tháng này
}

journal.window.map.month.area.open.stops = { $quantity ->
   *[other] { $count } lần ghé thiếu giờ đến hoặc giờ rời nên thời gian của lần ghé không tính vào số giờ hay số đêm. ngày vẫn được tính.
}

journal.window.map.month.area.size = khu vực rộng { $size }

journal.window.map.month.areas.list.region = { $quantity ->
   *[other] { $count } khu vực { $area }, xếp từ nhiều ngày nhất.
}

journal.window.map.month.areas.list.region.home = { $quantity ->
   *[other] { $count } khu vực quanh { $area }, xếp từ nhiều ngày nhất.
}

journal.window.map.month.areas.list.region.shared = { $quantity ->
   *[other] { $count } khu vực { $area }, đều ở { $region }, xếp từ nhiều ngày nhất.
}

journal.window.map.month.areas.list.region.shared.home = { $quantity ->
   *[other] { $count } khu vực quanh { $area }, đều ở { $region }, xếp từ nhiều ngày nhất.
}

journal.window.map.month.areas.list.trip = { $quantity ->
   *[other] { $count } khu vực trong chuyến đi ({ $date }), xếp từ nhiều ngày nhất.
}

journal.window.map.month.areas.list.trip.shared = { $quantity ->
   *[other] { $count } khu vực trong chuyến đi ({ $date }), đều ở { $region }, xếp từ nhiều ngày nhất.
}

journal.window.map.month.areas.live.zoom = { $quantity ->
   *[other] đã phóng to vào { $count } khu vực
}

journal.window.map.month.areas.outlined = { $quantity ->
   *[other] đã viền { $count } khu vực
}

journal.window.map.month.areas.outside.show.all = { $quantity ->
   *[other] { $count } khu vực ngoài bản đồ · hiện tất cả
}

journal.window.map.month.areas.show.all = { $quantity ->
   *[other] hiện cả { $count } khu vực
}

journal.window.map.month.choice.trip.dates = trong chuyến đi ({ $date })

journal.window.map.month.day.location.none = nhật ký của bạn không có vị trí nào vào{ $slot1 }{ $date }. vị trí có thể đã tạm dừng hoặc tắt, hoặc có thể điện thoại chưa kết nối được tới nhật ký của bạn. nhật ký không biết được là trường hợp nào.

journal.window.map.month.day.stay.readings = { $quantity ->
   *[other] lần ở lại mà nhật ký của bạn xác định từ { $count } điểm vị trí của điện thoại
}

journal.window.map.month.days.show.fewer = hiện ít ngày hơn

journal.window.map.month.explanation.midnight = chỉ tính thời gian trong{ $slot1 }{ $month }.{ $slot2 }lần ghé bắt đầu vào ngày{ $slot3 }{ $day }{ $slot4 }{ $previous }{ $slot5 }được tính từ nửa đêm.

journal.window.map.month.heading = { $month }{ $slot1 }năm { $year }

journal.window.map.month.live.areas.all = đang hiện mọi khu vực

journal.window.map.month.live.choice.none = chưa chọn gì

journal.window.map.month.live.fit = đã căn vừa bản đồ

journal.window.map.month.live.showing.choice = đang hiện{ $slot1 }{ $name }

journal.window.map.month.live.showing.home = đang hiện vùng quanh { $area }

journal.window.map.month.live.zoomed.in = đã phóng to

journal.window.map.month.live.zoomed.out = đã thu nhỏ

journal.window.map.month.location.gaps = { $quantity ->
   *[other] không giữ vị trí vào { $count } ngày.
}

journal.window.map.month.map.area.summary = { $shaded_quantity ->
   *[other] bản đồ { $area }: { $shaded_areas } khu vực tô màu, mỗi khu vực rộng { $size }. khu vực đó cũng nằm trong mục khu vực tháng này.
}

journal.window.map.month.map.area.summary.home = { $shaded_quantity ->
   *[other] bản đồ vùng quanh { $area }: { $shaded_areas } khu vực tô màu, mỗi khu vực rộng { $size }. khu vực đó cũng nằm trong mục khu vực tháng này.
}

journal.window.map.month.map.group.summary = { $shaded_quantity ->
   *[other] { $area_quantity ->
       *[other] bản đồ { $area }: { $shaded_areas } khu vực tô màu, mỗi khu vực rộng { $size }. phần tô màu chứa { $areas } khu vực được liệt kê trong mục khu vực tháng này.
    }
}

journal.window.map.month.map.group.summary.home = { $shaded_quantity ->
   *[other] { $area_quantity ->
       *[other] bản đồ vùng quanh { $area }: { $shaded_areas } khu vực tô màu, mỗi khu vực rộng { $size }. phần tô màu chứa { $areas } khu vực được liệt kê trong mục khu vực tháng này.
    }
}

journal.window.map.month.map.nothing.drawn = không có gì được vẽ ở đây

journal.window.map.month.readings.undrawn = { $quantity ->
   *[other] không được vẽ: { $count } điểm vị trí.
}

journal.window.map.month.stops.calendar = { $stops_quantity ->
   *[other] { $days_with_stops }/{ $days_in_month } ngày có điểm dừng
}

journal.window.map.month.stops.glance = { $stops_quantity ->
   *[other] { $days_with_stops }/{ $days_in_month } ngày có điểm dừng.
}

journal.window.map.month.stops.glance.home.days = { $stops_quantity ->
   *[other] { $days_with_stops }/{ $days_in_month } ngày có điểm dừng: { $home_days } quanh { $home_area }.
}

journal.window.map.month.stops.glance.trips.far.days = { $trip_quantity ->
   *[other] { $days_with_stops }/{ $days_in_month } ngày { $stops_quantity ->
       *[other] có
    } điểm dừng: { $home_days } quanh { $home_area }, và { $trips } chuyến đi cách hơn { $distance }.
}

journal.window.map.month.stops.undrawn.hidden = { $quantity ->
   *[other] { $count } địa điểm bạn đã ẩn
}

journal.window.map.month.stops.undrawn.over.margin = { $quantity ->
   *[other] { $count } điểm dừng có sai số trên { $margin } hoặc không có báo cáo sai số
}

journal.window.map.month.strip.faded.bar = thanh mờ dần nghĩa là thiếu giờ đến hoặc giờ rời.

journal.window.map.month.strip.visits.and.stays = thanh đặc là điểm dừng đã báo về. thanh viền là lần ở lại do nhật ký xác định.

journal.window.map.month.time.all.day = cả ngày

journal.window.map.month.time.from = từ{ $slot1 }{ $time }

journal.window.map.month.time.until = cho đến{ $slot1 }{ $time }

journal.window.map.month.zoom.notice = đã phóng to.

journal.window.map.months.label.april = tháng 4

journal.window.map.months.label.august = tháng 8

journal.window.map.months.label.december = tháng 12

journal.window.map.months.label.february = tháng 2

journal.window.map.months.label.january = tháng 1

journal.window.map.months.label.july = tháng 7

journal.window.map.months.label.june = tháng 6

journal.window.map.months.label.march = tháng 3

journal.window.map.months.label.may = tháng 5

journal.window.map.months.label.november = tháng 11

journal.window.map.months.label.october = tháng 10

journal.window.map.months.label.september = tháng 9

journal.window.map.navigation.go.day = đi đến { $date }

journal.window.map.navigation.go.month = đi đến { $month } năm { $year }

journal.window.map.option.label.home = nhà

journal.window.map.option.label.nothing = không có

journal.window.map.option.label.work = nơi làm việc

journal.window.map.place.named.link = địa điểm bạn đặt tên là "{ $name }"

journal.window.map.place.named.reason = bạn đã đặt tên địa điểm này là "{ $name }".

journal.window.map.place.recorded.range = { $first } đến { $last }

journal.window.map.place.recorded.range.today = { $first } đến hôm nay

journal.window.map.place.reload = tải lại địa điểm này

journal.window.map.place.saved.unavailable = đã lưu. nhật ký không mở lại được địa điểm này.

journal.window.map.place.stays.show.more = hiện thêm (còn { $remaining })

journal.window.map.place.visibility.hidden = · đã ẩn

journal.window.map.response.accuracy.busy = độ chính xác vị trí đang tải xuống.

journal.window.map.response.accuracy.busy.detail = đang có một lượt tải xuống

journal.window.map.response.accuracy.download.failed = không tải xuống được độ chính xác vị trí.

journal.window.map.response.accuracy.not.offered = phiên bản nhật ký này không có tệp tải xuống độ chính xác vị trí.

journal.window.map.response.accuracy.not.offered.detail = không có gì để tải

journal.window.map.response.accuracy.remove.failed = không gỡ được độ chính xác vị trí.

journal.window.map.response.area.unavailable = không đọc được tên địa điểm đi kèm nhật ký của bạn.

journal.window.map.response.day.invalid = không dùng được ngày đó.

journal.window.map.response.day.invalid.detail = không tìm thấy ngày

journal.window.map.response.edit.alias = { $slot1 } phải là { $slot2 }, { $slot3 } hoặc { $slot4 }

journal.window.map.response.edit.body = nội dung phải là đối tượng { $slot1 }

journal.window.map.response.edit.failed = không lưu được thay đổi đó.

journal.window.map.response.edit.hidden = { $slot1 } phải là { $slot2 } hoặc { $slot3 }

journal.window.map.response.edit.invalid = không dùng được thay đổi đó.

journal.window.map.response.edit.name = { $slot1 } phải là chuỗi hoặc { $slot2 }

journal.window.map.response.month.invalid = không dùng được tháng đó.

journal.window.map.response.month.invalid.detail = tháng phải có dạng { $slot1 }

journal.window.map.response.place.unknown = địa điểm đó không có trong nhật ký của bạn.

journal.window.map.response.place.unknown.detail = không tìm thấy địa điểm

journal.window.map.response.places.unavailable = nhật ký không đọc được danh sách địa điểm nên bản đồ không biết bạn đã ẩn những địa điểm nào.

journal.window.map.section.heading.areas.this.month = khu vực tháng này

journal.window.map.section.heading.day.by.day = từng ngày

journal.window.map.section.heading.deleting.any.of.this = xóa các mục này

journal.window.map.section.heading.edit.this.place = sửa địa điểm này

journal.window.map.section.heading.location.accuracy = độ chính xác vị trí

journal.window.map.section.heading.the.day.in.order = ngày này, theo thứ tự

journal.window.map.section.heading.the.map = bản đồ

journal.window.map.section.heading.the.month.at.a.glance = tổng quan tháng

journal.window.map.section.heading.visits.and.stays.here = lần ghé và lần ở lại tại đây

journal.window.map.status.text.couldn.t.open.this.month.s = không mở được vị trí của tháng này.

journal.window.map.text.loading = đang tải…

journal.window.map.text.loading.this.day.s.location = đang tải vị trí của ngày này…

journal.window.map.text.loading.your.journal.s.location = đang tải vị trí trong nhật ký của bạn…

journal.window.map.time.since = từ { $start }

journal.window.map.time.since.day = từ { $start }

journal.window.map.time.until = cho đến { $end }

journal.window.map.time.until.day = cho đến { $end }

journal.window.map.visible.text.a.hidden.place.is.off.the = địa điểm đã ẩn sẽ không hiện trên bản đồ, và phần nhật ký tổng hợp về nơi bạn từng ở mỗi ngày cũng bỏ qua địa điểm đó: trong tìm kiếm, với các tác nhân đã kết nối và trong hoạt động. bản tóm tắt hàng ngày mới cũng bỏ qua.

journal.window.map.visible.text.a.night.counts = một đêm được tính khi lần ghé hoặc lần ở lại tại một địa điểm bao phủ ít nhất hai giờ trong khoảng từ { $from } đến { $to }.

journal.window.map.visible.text.a.place.is.a.spot.your = địa điểm là một điểm mà điện thoại của bạn báo lần ghé hoặc ở lại vào hai ngày khác nhau, đủ gần nhau để tính là cùng một điểm. vị trí gần đúng không bao giờ tạo thành địa điểm.

journal.window.map.visible.text.a.place.lasts.as.long.as = địa điểm tồn tại chừng nào còn đoạn tạo ra địa điểm đó. xóa các đoạn đó trong màn hình ký ức thì địa điểm và tên gọi cũng mất theo.

journal.window.map.visible.text.a.place.starts.from.visits.within = địa điểm bắt đầu từ các lần ghé hoặc lần ở lại vào hai ngày trở lên, cách nhau không quá { $near } và cách mọi địa điểm khác hơn { $apart }. những lần sau cách địa điểm đó không quá { $near } sẽ gộp vào. lần ghé hay lần ở lại có sai số trên { $near } không bao giờ tạo hay gộp vào địa điểm.

journal.window.map.visible.text.a.place.you.hid.isn.t = địa điểm bạn đã ẩn sẽ không được vẽ. các lần ghé vẫn hiện trong danh sách của từng ngày.

journal.window.map.visible.text.a.stay.is.worked.out.within = lần ở lại được xác định từ các điểm vị trí chính xác cách nhau không quá năm phút, nằm trong bán kính { $distance } tính từ điểm đầu tiên trong ít nhất năm phút. điểm vị trí gần đúng không bao giờ tạo thành lần ở lại. giờ bắt đầu và kết thúc lấy từ điểm đầu và điểm cuối.

journal.window.map.visible.text.a.stop.at.one.of.your.places = điểm dừng tại một địa điểm của bạn được vẽ đúng ở vị trí địa điểm đó để không bị chia đôi giữa hai khu vực. điểm dừng không có báo cáo sai số hoặc sai số trên { $margin } sẽ không được vẽ, và khoảng thời gian giữa các điểm dừng cũng vậy.

journal.window.map.visible.text.also.in.this.area = cũng ở khu vực này

journal.window.map.visible.text.checking.location.accuracy.before.using.it = đang kiểm tra độ chính xác vị trí trước khi dùng. bạn vẫn có thể tiếp tục dùng nhật ký.

journal.window.map.visible.text.days.here = số ngày ở đây

journal.window.map.visible.text.days.with.a.stop = số ngày có điểm dừng

journal.window.map.visible.text.each.area.is.about.across = mỗi khu vực rộng khoảng { $distance }, gồm các điểm dừng đã báo về và mọi lần ở lại do nhật ký xác định.

journal.window.map.visible.text.every.record.above.opens.in.transcripts = mọi bản ghi trên đều mở được trong màn hình ký ức, nơi bạn xóa các đoạn tương tự mọi đoạn khác. đoạn đã xóa sẽ không còn trong bản đồ và tìm kiếm.

journal.window.map.visible.text.filled.bars.are.visits.your.phone = thanh đặc là điểm dừng đã báo về. thanh viền là lần ở lại do nhật ký xác định. chọn một ngày để xem các điểm vị trí.

journal.window.map.visible.text.for.readings.the.times.are.the = với điểm vị trí, hai mốc giờ trong hàng là của điểm đầu và điểm cuối. các mốc đó không cho biết bạn đã ở nơi nào bao lâu.

journal.window.map.visible.text.hidden = đã ẩn

journal.window.map.visible.text.hours.are.shown.for.one.area = số giờ chỉ hiện cho từng khu vực một, và chỉ tính thời gian biết rõ cả giờ bắt đầu lẫn giờ kết thúc. không cộng dồn giữa các khu vực vì hai báo cáo có thể đặt cùng một giờ vào hai khu vực.

journal.window.map.visible.text.hours.with.both.ends.known = giờ biết rõ cả đầu và cuối

journal.window.map.visible.text.location.accuracy.is.on = độ chính xác vị trí đang bật.

journal.window.map.visible.text.location.accuracy.is.unavailable = độ chính xác vị trí không có sẵn.

journal.window.map.visible.text.location.may.have.been.paused.or = vị trí có thể đã tạm dừng hoặc tắt, hoặc có thể điện thoại chưa kết nối được tới nhật ký của bạn. nhật ký không biết được là trường hợp nào.

journal.window.map.visible.text.location.was.kept.this.day.but = ngày này có giữ vị trí, nhưng không có điểm dừng.

journal.window.map.visible.text.named.features.only.streets.not.shown = chỉ có địa danh có tên; không hiện đường phố.

journal.window.map.visible.text.nights = số đêm

journal.window.map.visible.text.no.location.kept.for.this.day = không giữ vị trí cho ngày này.

journal.window.map.visible.text.no.location.kept.for.this.month = không giữ vị trí cho tháng này.

journal.window.map.visible.text.no.places.yet = chưa có địa điểm.

journal.window.map.visible.text.no.stops.to.draw.this.month = không có điểm dừng để vẽ trong tháng này.

journal.window.map.visible.text.not.drawn.here = không vẽ ở đây:

journal.window.map.visible.text.nothing.drawn.here = · không có gì được vẽ ở đây

journal.window.map.visible.text.on.the.map.a.run.of = trên bản đồ, một chuỗi điểm vị trí chính xác chỉ hiện thành một chấm ở điểm giữa để một ngày không trông như tuyến đường. danh sách đếm mọi điểm vị trí.

journal.window.map.visible.text.one.stop.one.row = khi nhiều thiết bị của bạn cùng ở một điểm dừng, chỗ đó hiển thị thành một hàng. các điểm vị trí lấy lúc đó được tính chung vào hàng này.

journal.window.map.visible.text.saved = đã lưu.

journal.window.map.visible.text.shades.run.from.day.lightest.through = năm sắc độ cho biết số ngày bạn dừng chân tại đây. các mức là 1 ngày, 2 đến 3 ngày, 4 đến 7 ngày, 8 đến 14 ngày, và từ 15 ngày trở lên.

journal.window.map.visible.text.show.fewer = hiện ít hơn

journal.window.map.visible.text.stops = điểm dừng

journal.window.map.visible.text.stops.in.order = điểm dừng, theo thứ tự

journal.window.map.visible.text.that.change.couldn.t.be.saved = không lưu được thay đổi đó.

journal.window.map.visible.text.the.shade.counts.days.not.hours = sắc độ đếm theo ngày, không theo giờ. mỗi ngày chỉ tính một lần ở một khu vực dù có bao nhiêu báo cáo, và một lần ghé vẫn tính cho ngày đó dù không rõ giờ đến hay giờ rời.

journal.window.map.visible.text.the.stops.your.journal.holds.for = các điểm dừng mà nhật ký giữ cho tháng này. mỗi khu vực được tô đậm nhạt theo số ngày có điểm dừng.

journal.window.map.visible.text.there.s.no.street.map.a = không có bản đồ đường phố. bản đồ đường phố phải tải từng mảnh từ một dịch vụ bản đồ, và việc yêu cầu đúng mảnh đó sẽ tiết lộ cho dịch vụ biết bạn đã ở đâu.

journal.window.map.visible.text.there.s.no.street.map.the = không có bản đồ đường phố. tên địa điểm là các tên đi kèm nhật ký của bạn hoặc bạn đã tải xuống, không gửi yêu cầu tới dịch vụ bản đồ nào.

journal.window.map.visible.text.to.remove.a.visit.or.stay = để gỡ lần ghé hoặc lần ở lại, mở ngày đó và xóa các mục tương ứng trong màn hình ký ức. địa điểm tồn tại chừng nào còn lần ghé hay lần ở lại tại đó.

journal.window.map.visible.text.what.you.call.a.place.a = tên bạn gọi một địa điểm, tên riêng hoặc nhà hoặc nơi làm việc, được dùng trong tìm kiếm và khi nhật ký tự suy nghĩ; tác nhân AI được phép xem bản chép lời trên toàn bộ nhật ký của bạn có thể đọc tên đó.

journal.window.map.visible.text.where = ở đâu

journal.window.map.visible.text.where.starts.around.the.area.within = "ở đâu" bắt đầu quanh khu vực có nhiều ngày nhất: mọi điểm dừng cách đó không quá { $distance }. chuỗi ngày nào có điểm dừng xa hơn sẽ tính là một chuyến đi, gọi tên theo ngày.

journal.window.map.visible.text.with.location.accuracy.a.visit.can = khi có độ chính xác vị trí, lần ghé có thể hiển thị "gần" các địa điểm trong sai số của điện thoại. mỗi bản ghi đều nêu rõ vì sao hiển thị như vậy.

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = khi có độ chính xác vị trí, lần ghé có thể hiển thị "tại" một địa điểm khi toàn bộ sai số của điện thoại nằm trong đường viền địa điểm đó, và "gần" các địa điểm trong sai số đó. "trong" nghĩa là toàn bộ sai số nằm trong vùng lớn hơn như khu phố hay thị trấn. mỗi bản ghi đều nêu rõ vì sao hiển thị như vậy.

journal.window.map.visible.text.without.it.a.visit.is.named = nếu không có độ chính xác vị trí, lần ghé sẽ gọi theo thị trấn lân cận.

journal.window.map.visible.text.without.location.accuracy.each.reading.is = nếu không có độ chính xác vị trí, mỗi điểm vị trí gọi theo thị trấn đại diện phù hợp nhất cho khu vực, không phải lúc nào cũng là thị trấn bạn đã ở. vì vậy mới hiển thị "gần".

journal.window.map.visible.text.you.can.name.a.place.hiding.within = bạn có thể đặt tên cho địa điểm, gọi là nhà hay nơi làm việc, hoặc ẩn đi. khi ẩn, mọi thứ trong bán kính { $distance } từ đó không hiện trên bản đồ và bị bỏ qua trong phần nhật ký tổng hợp nơi bạn ở mỗi ngày. danh sách từng ngày ở đây vẫn hiện.

journal.window.map.visible.text.your.journal.couldn.t.read.the = nhật ký không đọc được vị trí đã giữ cho ngày này.

journal.window.map.visible.text.your.journal.draws.this.from.the = nhật ký vẽ phần này từ các điểm vị trí điện thoại đã gửi và tên địa điểm đi kèm nhật ký hoặc bạn đã tải xuống. không gửi yêu cầu tới dịch vụ bản đồ nào.

journal.window.map.visible.text.your.phone.often.reports.an.arrival = điện thoại thường báo lúc đến trước rồi mới báo cả lần ghé sau. hai báo cáo đó là một lần ghé.

journal.window.map.week.heading = tuần từ{ $slot1 }{ $date }

journal.window.map.week.readings.without.stops = { $quantity ->
   *[other] { $count } điểm vị trí, không có lần ghé hay lần ở lại
}

journal.window.map.window.explanation.a.place.in.your.journal = một địa điểm trong nhật ký của bạn

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = một đoạn nhật ký không đọc được

journal.window.map.window.explanation.a.stay.your.journal.worked.out = một lần ở lại do nhật ký xác định

journal.window.map.window.explanation.a.visit.your.device.reported = một lần ghé do thiết bị báo về

journal.window.map.window.explanation.a.visit.your.phone.reported = lần ghé mà điện thoại của bạn báo về

journal.window.map.window.explanation.approximate.location.each.reading.is.only = vị trí gần đúng: mỗi điểm vị trí chỉ chính xác trong vài kilômét, đủ để nêu tên thị trấn, không nêu tòa nhà.

journal.window.map.window.explanation.approximate.location.miles = vị trí gần đúng: mỗi điểm vị trí chỉ chính xác trong vài dặm, đủ để nêu tên thị trấn, không nêu tòa nhà.

journal.window.map.window.explanation.choose.a.day.in.the.calendar = chọn một ngày trong lịch.

journal.window.map.window.explanation.choose.an.area.on.the.map = chọn một khu vực trên bản đồ hoặc trong danh sách, hoặc chọn một ngày trong lịch.

journal.window.map.window.explanation.each.bar.is.a.visit.your = mỗi thanh là một điểm dừng đã báo về.

journal.window.map.window.explanation.from.a.checkin = từ lượt check-in

journal.window.map.window.explanation.from.a.photo = từ ảnh

journal.window.map.window.explanation.hidden.from.the.map = đã ẩn khỏi bản đồ

journal.window.map.window.explanation.in.the.chosen.area = trong khu vực đã chọn

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = không tải xuống được độ chính xác vị trí. thử lại sau ít phút.

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = không lưu được độ chính xác vị trí vào thư mục nhật ký của bạn.

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = độ chính xác vị trí không vượt qua kiểm tra tệp. tải xuống lại trước khi dùng.

journal.window.map.window.explanation.location.comes.from.the.solstone.app = vị trí đến từ ứng dụng solstone trên điện thoại của bạn, sau khi bạn bật ở đó. những gì ứng dụng nhận sẽ vào nhật ký của bạn và hiện ở đây, từng ngày một.

journal.window.map.window.explanation.location.couldn.t.be.read = không đọc được vị trí

journal.window.map.window.explanation.map.fitted.to.these.areas = bản đồ đã căn vừa các khu vực này

journal.window.map.window.explanation.margin.of.error.over.or = sai số trên { $margin } hoặc không có báo cáo

journal.window.map.window.explanation.no.named.town.nearby = không có thị trấn có tên gần đó

journal.window.map.window.explanation.open.it.in.transcripts.to.see = mở trong màn hình ký ức để xem hoặc xóa

journal.window.map.window.explanation.the.area.with.the.most.days = khu vực có nhiều ngày nhất

journal.window.map.window.explanation.this.trip.s.busiest.area = khu vực có nhiều ngày nhất của chuyến đi này

journal.window.map.window.explanation.this.version.of.your.journal.has = phiên bản nhật ký này không có tệp tải xuống độ chính xác vị trí.

journal.window.map.window.explanation.tied.for.the.most.days = cùng có nhiều ngày nhất

journal.window.map.window.explanation.where.two.reports.cover.the.same = khi hai báo cáo trùng thời gian, số giờ chỉ tính thời gian đó một lần.

journal.window.map.window.explanation.your.journal.couldn.t.read.part = nhật ký không đọc được một phần vị trí của ngày này.

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = đồng hồ của bạn chỉ cung cấp vị trí gần đúng nên điểm vị trí chỉ nêu tên thị trấn, không nêu tòa nhà.

journal.window.oauth.callback.failure = đăng nhập không hoàn tất. quay lại nhật ký của bạn rồi thử lại

journal.window.oauth.callback.success = đã đăng nhập. bạn có thể đóng tab này và quay lại nhật ký của bạn

journal.window.oauth.cancel.after.code = đổi ý? đóng tab này. chưa có gì được kết nối, và mã này sẽ không dùng được nữa.

journal.window.oauth.cancel.before.code = không phải bạn hoặc bạn không ngờ tới? đóng tab này. chưa có gì được kết nối, và mã này vẫn chưa dùng.

journal.window.oauth.cancel.reconnect = đổi ý? đóng tab này. không có gì thay đổi, và mã này sẽ không dùng được nữa.

journal.window.oauth.closed.continue = tiếp tục với mã của tôi

journal.window.oauth.closed.heading = tạo mã ghép nối trước.

journal.window.oauth.closed.instructions = nhật ký của bạn chỉ cho tác nhân AI kết nối khi đang có mã ghép nối dùng một lần còn hiệu lực.

journal.window.oauth.closed.open.app = mở ứng dụng solstone

journal.window.oauth.closed.step.one = mở nhật ký của bạn và vào tác nhân › kết nối tác nhân AI.

journal.window.oauth.closed.step.three = quay lại tab này rồi chọn "tiếp tục với mã của tôi".

journal.window.oauth.closed.step.two = chọn tác nhân của bạn để lấy mã ghép nối.

journal.window.oauth.code.explanation = chính việc bạn đang ở trước nhật ký để đọc mã chứng minh đó là bạn. không mật khẩu, không cần đăng nhập.

journal.window.oauth.code.heading = mã ghép nối

journal.window.oauth.code.label = nhập mã hiển thị trong nhật ký của bạn, tại tác nhân › kết nối tác nhân AI

journal.window.oauth.code.matched = mã khớp

journal.window.oauth.code.placeholder = XXXX XXXX

journal.window.oauth.connect.button = kết nối { $client_name }

journal.window.oauth.connect.heading = { $client_name } muốn kết nối tới nhật ký của bạn.

journal.window.oauth.connect.return = sau khi xong, trình duyệt sẽ quay về { $return_host }.

journal.window.oauth.connect.return.and.scope = sau khi xong, trình duyệt sẽ quay về { $return_host }. tác nhân có thể lưu và tìm lại ghi chú của riêng tác nhân. các lượt đọc khác trong nhật ký chỉ nằm trong phạm vi bạn chọn.

journal.window.oauth.connect.with.everyday = kết nối { $client_name } với mức truy cập hàng ngày

journal.window.oauth.connect.with.everything = kết nối { $client_name } với mức truy cập toàn bộ

journal.window.oauth.error.agent.code = mã tạo cho tác nhân này không còn hiệu lực nữa. tạo mã mới trong màn hình tác nhân rồi kết nối lại từ tác nhân của bạn.

journal.window.oauth.error.attempts = nhập sai mã quá nhiều lần cho yêu cầu này. kết nối lại từ tác nhân của bạn.

journal.window.oauth.error.code = mã ghép nối này không còn hiệu lực. tạo mã mới trong màn hình tác nhân rồi kết nối lại từ tác nhân của bạn.

journal.window.oauth.error.expired = yêu cầu này đã hết hạn hoặc không còn hợp lệ. kết nối lại từ tác nhân của bạn, dùng mã mới từ màn hình tác nhân nếu mã cũ không còn hiệu lực.

journal.window.oauth.error.facets = không xác minh được các khía cạnh đã chọn; quay lại nhật ký của bạn rồi thử lại

journal.window.oauth.error.form.size = yêu cầu cấp quyền vượt quá giới hạn kích thước

journal.window.oauth.error.locked = đã nhập sai mã quá nhiều lần. tạo mã mới trong màn hình tác nhân rồi kết nối lại từ tác nhân của bạn.

journal.window.oauth.error.locked.heading = mã ghép nối này đã khóa.

journal.window.oauth.error.no.code = không có mã ghép nối nào còn hiệu lực. tạo mã trong màn hình tác nhân rồi kết nối lại từ tác nhân của bạn.

journal.window.oauth.error.start = không bắt đầu được yêu cầu cấp quyền

journal.window.oauth.error.unavailable = tạm thời không cấp quyền được

journal.window.oauth.facets.all.detail = gồm toàn bộ nhật ký của bạn, kể cả các mục chưa xếp và các khía cạnh bạn thêm sau này. bỏ chọn để giới hạn tác nhân này ở những khía cạnh cụ thể.

journal.window.oauth.facets.choose.for = chọn những khía cạnh { $client_name } được xem

journal.window.oauth.facets.empty = nhật ký của bạn chưa có khía cạnh nào.

journal.window.oauth.facets.empty.hint = nhật ký của bạn chưa có khía cạnh nào. giữ chọn mọi khía cạnh của nhật ký cho đến khi bạn tạo khía cạnh.

journal.window.oauth.preset.custom = tùy chỉnh

journal.window.oauth.preset.everyday = hàng ngày

journal.window.oauth.preset.everything = toàn bộ

journal.window.oauth.preset.label = mức truy cập

journal.window.oauth.receipt.band.everyday = ngữ cảnh hàng ngày

journal.window.oauth.receipt.band.extras = tùy chọn bổ sung

journal.window.oauth.receipt.band.sensitive = cá nhân và nhạy cảm

journal.window.oauth.receipt.can.save = có thể lưu

journal.window.oauth.receipt.extra.audio = đoạn âm thanh

journal.window.oauth.receipt.extra.cycle = chu kỳ và thai kỳ

journal.window.oauth.receipt.extra.screenshots = ảnh chụp màn hình

journal.window.oauth.receipt.facets.all = mọi khía cạnh của nhật ký

journal.window.oauth.receipt.facets.note = gồm toàn bộ nhật ký của bạn, kể cả các mục chưa xếp và các khía cạnh bạn thêm sau này

journal.window.oauth.receipt.kinds = các loại nội dung

journal.window.oauth.receipt.kinds.count.all = gồm tất cả { $total }

journal.window.oauth.receipt.kinds.count.partial = gồm { $included }/{ $total } · không đưa vào { $excluded }

journal.window.oauth.receipt.own.notes = ghi chú của riêng tác nhân

journal.window.oauth.receipt.sr.included = đã gồm:

journal.window.oauth.receipt.sr.not.included = không gồm:

journal.window.oauth.receipt.status.included = đã gồm

journal.window.oauth.receipt.status.left.out = không đưa vào

journal.window.oauth.receipt.status.partial = gồm { $included }/{ $total }

journal.window.oauth.receipt.tiles.note = đề xuất chờ bạn xem lại ở màn hình ô

journal.window.oauth.reconnect.body = mã khớp. bạn tạo mã này trong nhật ký cho tác nhân này nên tác nhân sẽ kết nối lại với tên { $agent_name }.

journal.window.oauth.reconnect.body.live = mã khớp. bạn tạo mã này trong nhật ký cho tác nhân này nên tác nhân sẽ kết nối lại với tên { $agent_name }. kết nối đang hoạt động sẽ dừng lại.

journal.window.oauth.reconnect.body.live.memories = { $quantity ->
   *[other] mã khớp. bạn tạo mã này trong nhật ký cho tác nhân này nên tác nhân sẽ kết nối lại với tên { $agent_name } và có thể tìm lại { $memory_count } ký ức của tác nhân. kết nối đang hoạt động sẽ dừng lại.
}

journal.window.oauth.reconnect.body.memories = { $quantity ->
   *[other] mã khớp. bạn tạo mã này trong nhật ký cho tác nhân này nên tác nhân sẽ kết nối lại với tên { $agent_name } và có thể tìm lại { $memory_count } ký ức của tác nhân.
}

journal.window.oauth.reconnect.button = kết nối lại { $agent_name }

journal.window.oauth.reconnect.current.access = quyền truy cập hiện tại

journal.window.oauth.reconnect.edit.action = sửa quyền

journal.window.oauth.reconnect.edit.heading = thay đổi những gì { $agent_name } được xem

journal.window.oauth.reconnect.edit.heading.all = thay đổi quyền cho { $agent_name }

journal.window.oauth.reconnect.heading = kết nối lại { $agent_name }?

journal.window.oauth.reconnect.scope = chọn những gì { $agent_name } được xem.

journal.window.oauth.reconnect.scope.live = đây là những gì { $agent_name } được xem lúc này. thay đổi phạm vi đó tại đây, hoặc sau này trong màn hình tác nhân.

journal.window.oauth.scope.choose.detail = { $client_name } có thể lưu ghi chú của riêng tác nhân. mọi thứ khác chỉ nằm trong phạm vi bạn chọn.

journal.window.oauth.scope.choose.heading = kết nối { $client_name }?

journal.window.oauth.scope.facets = chỉ các khía cạnh bạn chọn

journal.window.oauth.scope.heading = những gì { $client_name } được xem

journal.window.oauth.scope.kinds = các loại nội dung

journal.window.oauth.scope.required.after.code = giữ chọn mọi khía cạnh của nhật ký hoặc chọn ít nhất một khía cạnh, và chọn ít nhất một loại nội dung.

journal.window.oauth.scope.required.after.code.tiles = chọn ít nhất một loại nội dung, hoặc chọn đọc và đề xuất ô. nếu bạn chọn các loại nội dung, giữ chọn mọi khía cạnh của nhật ký hoặc chọn ít nhất một khía cạnh.

journal.window.oauth.scope.required.before.code = chọn toàn bộ nhật ký hoặc chỉ các khía cạnh bạn chọn, cùng ít nhất một loại nội dung. mã chưa được dùng nên hãy nhập lại bên dưới.

journal.window.oauth.scope.whole = toàn bộ nhật ký

journal.window.oauth.scope.whole.detail = mọi thứ hiện có trong nhật ký và những gì thêm sau này, kể cả khía cạnh bạn tạo sau.

journal.window.oauth.step.one = bước 1/2

journal.window.oauth.step.two = bước 2/2

journal.window.oauth.step.two.reconnect = bước 2/2 · kết nối lại

journal.window.oauth.wrong.code = mã không khớp. nhập lại, hoặc tạo mã mới trong màn hình tác nhân rồi kết nối lại từ tác nhân của bạn.

journal.window.search.agent.action = thao tác

journal.window.search.agent.activity = hoạt động

journal.window.search.agent.audio = âm thanh

journal.window.search.agent.audio.transcript = bản chép lời âm thanh

journal.window.search.agent.body = cơ thể

journal.window.search.agent.brief = tóm tắt

journal.window.search.agent.browser = trình duyệt

journal.window.search.agent.calendar = lịch

journal.window.search.agent.conversation.transcript = bản chép lời cuộc trò chuyện

journal.window.search.agent.describe = mô tả

journal.window.search.agent.desktop.activity = hoạt động trên máy tính

journal.window.search.agent.document.transcript = bản chép lời tài liệu

journal.window.search.agent.documents = tài liệu

journal.window.search.agent.entity.attached = ghi chú

journal.window.search.agent.entity.detected = ghi chú

journal.window.search.agent.event = sự kiện

journal.window.search.agent.event.transcript = bản chép lời sự kiện

journal.window.search.agent.flow = luồng

journal.window.search.agent.granola = granola

journal.window.search.agent.image.transcript = bản chép lời hình ảnh

journal.window.search.agent.import = bản nhập

journal.window.search.agent.imported = đã nhập

journal.window.search.agent.location = vị trí

journal.window.search.agent.memory = ký ức

journal.window.search.agent.morning.briefing = bản tóm tắt hàng ngày

journal.window.search.agent.note.transcript = bản chép lời ghi chú

journal.window.search.agent.objects = vật thể

journal.window.search.agent.observation = ghi chú

journal.window.search.agent.possible.names = tên đề xuất

journal.window.search.agent.protected.video = video được bảo vệ

journal.window.search.agent.pulse = bản tóm tắt

journal.window.search.agent.reflection = nhìn lại hàng tuần

journal.window.search.agent.screen = màn hình

journal.window.search.agent.screen.text = chữ trên màn hình

journal.window.search.agent.screenshot.transcript = bản chép lời ảnh chụp màn hình

journal.window.search.agent.sense = phân tích đoạn

journal.window.search.agent.session.review = xem lại phiên

journal.window.search.agent.story = câu chuyện

journal.window.search.agent.topics = chủ đề

journal.window.search.banner.absent = nhật ký của bạn chưa tạo chỉ mục tìm kiếm.

journal.window.search.banner.absent.waiting = { $waiting_quantity ->
   *[other] nhật ký của bạn chưa tạo chỉ mục tìm kiếm ({ $waiting } mục đang chờ).
}

journal.window.search.banner.behind = tìm kiếm chưa cập nhật theo nhật ký của bạn nên một số kết quả có thể đã cũ.

journal.window.search.banner.behind.changes = { $changes_quantity ->
   *[other] tìm kiếm đang xử lý { $changes } thay đổi nên một số kết quả có thể chưa mới nhất.
}

journal.window.search.banner.build.action = tạo chỉ mục tìm kiếm

journal.window.search.banner.failing = chỉ mục tìm kiếm đang gặp sự cố nên kết quả có thể chưa đủ hoặc không có sẵn.

journal.window.search.banner.open.status = mở trang trạng thái

journal.window.search.banner.rebuilding = đang tạo chỉ mục tìm kiếm…

journal.window.search.banner.rebuilding.progress = đang tạo chỉ mục tìm kiếm… (đã đưa { $indexed }/{ $discovered } mục vào chỉ mục)

journal.window.search.banner.rebuilding.waiting = { $waiting_quantity ->
   *[other] đang tạo chỉ mục tìm kiếm… ({ $waiting } mục đang chờ)
}

journal.window.search.banner.unreadable = không đọc được chỉ mục tìm kiếm nên hiện không dùng được tìm kiếm.

journal.window.search.banner.update.action = cập nhật ngay

journal.window.search.banner.update.busy = đang cập nhật…

journal.window.search.banner.update.failed = không bắt đầu cập nhật chỉ mục tìm kiếm được. thử lại.

journal.window.search.count.results.across.days = { $match_quantity ->
   *[other] { $day_quantity ->
       *[other] { $match_count } kết quả trong { $day_count } ngày.
    }
}

journal.window.search.count.results.shown.for.day = { $match_quantity ->
   *[other] { $shown_quantity ->
       *[other] đang hiện { $shown_count } kết quả hàng đầu trong số { $match_count } kết quả của ngày này.
    }
}

journal.window.search.date.from = từ

journal.window.search.date.invalid = chọn ngày kết thúc từ ngày bắt đầu trở đi.

journal.window.search.date.range = khoảng ngày

journal.window.search.date.through = đến hết

journal.window.search.entry.close = đóng mục

journal.window.search.entry.loading = đang tải mục…

journal.window.search.entry.open = đọc thêm

journal.window.search.entry.reindexed = tệp này đã được lập chỉ mục lại sau lần tìm của bạn nên có thể không khớp kết quả

journal.window.search.entry.stored.record = bản ghi đã lưu

journal.window.search.glow.label = glow

journal.window.search.glow.modality.front = camera trước

journal.window.search.glow.modality.rear = camera sau

journal.window.search.glow.modality.tapped = đã nhấn

journal.window.search.glow.modality.typed = đã gõ

journal.window.search.glow.open = mở glow

journal.window.search.heading = tìm trong nhật ký của bạn

journal.window.search.hit.also = cũng vào lúc { $times }

journal.window.search.hit.also.matched = cũng khớp ở đây: { $kinds }

journal.window.search.hit.also.more = { $quantity ->
   *[other] thêm { $count } lần
}

journal.window.search.hit.names = tên

journal.window.search.link.agents = mở trong tác nhân

journal.window.search.link.day = mở ngày đó →

journal.window.search.link.entity = mở thực thể

journal.window.search.link.map = mở trên bản đồ

journal.window.search.link.transcript = mở trong màn hình ký ức

journal.window.search.link.week = mở tuần đó →

journal.window.search.message.assistant = trợ lý

journal.window.search.message.everyone = mọi người

journal.window.search.message.meta = { $sender } gửi cho { $recipients }

journal.window.search.message.meta.subject = { $base } · { $subject }

journal.window.search.message.sender.subject = { $sender } · { $subject }

journal.window.search.message.unknown = không rõ

journal.window.search.message.you = bạn

journal.window.search.paging.accessible.name = các trang kết quả tìm kiếm

journal.window.search.paging.day = thêm trong ngày này

journal.window.search.paging.first = quay về kết quả đầu

journal.window.search.paging.newer = ngày khớp mới hơn

journal.window.search.paging.older = ngày khớp cũ hơn

journal.window.search.query.label = từ hoặc cụm từ

journal.window.search.query.placeholder = bạn muốn tìm gì?

journal.window.search.query.submit = tìm kiếm

journal.window.search.response.agent.name = tên tác nhân không được để trống hoặc chứa đường dẫn

journal.window.search.response.date.format = { $field }{ $slot1 }phải có dạng { $slot2 }

journal.window.search.response.date.real = { $field }{ $slot1 }phải là một ngày có thật

journal.window.search.response.date.reverse = { $slot1 } phải <= { $slot2 }

journal.window.search.response.day.format = { $slot1 } phải có dạng { $slot2 }

journal.window.search.response.entry.absent = mục này không còn trong chỉ mục. tìm kiếm lại để làm mới kết quả.

journal.window.search.response.entry.invalid = tham chiếu mục không hợp lệ

journal.window.search.response.entry.large = mục này quá dài nên không hiện được ở đây.

journal.window.search.response.file.not.found = tệp đó không có sẵn.

journal.window.search.response.file.read.failed = không đọc được tệp đó.

journal.window.search.response.filter.agent = không có tác nhân nào tên{ $slot1 }{ $name }. tác nhân hiện có:{ $slot2 }{ $available }

journal.window.search.response.filter.facet = không có khía cạnh nào tên{ $slot1 }{ $name }. khía cạnh hiện có:{ $slot2 }{ $available }

journal.window.search.response.index.read.detail = không đọc được chỉ mục tìm kiếm. thử lại.

journal.window.search.response.invalid.day = không dùng được ngày đó.

journal.window.search.response.invalid.path = không dùng được đường dẫn đó.

journal.window.search.response.invalid.value = không dùng được một trong các giá trị đó.

journal.window.search.response.read.agent.absent = không tìm thấy đầu ra loại đó trong ngày đó

journal.window.search.response.read.bound = { $slot1 } phải là { $slot2 } đối với lượt đọc { $slot3 }

journal.window.search.response.read.entity = kết quả thực thể không có tệp để đọc

journal.window.search.response.read.entry.fields = mục đã lập chỉ mục cần có { $slot1 }, { $slot2 } và { $slot3 } từ cùng một kết quả tìm kiếm

journal.window.search.response.read.failed = không đọc được tệp trong nhật ký

journal.window.search.response.read.file.absent = không tìm thấy tệp trong nhật ký

journal.window.search.response.read.mixed.entry = mục đã lập chỉ mục không dùng chung được với { $slot1 }, { $slot2 } hoặc { $slot3 }

journal.window.search.response.read.mixed.file = { $slot1 } không dùng chung được với { $slot2 }, { $slot3 } hoặc { $slot4 }

journal.window.search.response.read.required = cần có { $slot1 } hoặc { $slot2 }

journal.window.search.response.read.suffix = bỏ hậu tố { $slot1 } của kết quả tìm kiếm trước khi đọc đường dẫn

journal.window.search.response.search.failed = hiện không tìm trong nhật ký của bạn được.

journal.window.search.response.segment.invalid = khóa đoạn không hợp lệ

journal.window.search.response.segment.several.folders = có nhiều đoạn khớp { $segment }: { $folders }. đọc tệp trong một đoạn bằng { $slot1 } của tệp.

journal.window.search.response.segment.several.streams = có nhiều đoạn khớp { $segment }: { $folders }. chọn một đoạn bằng { $slot1 } ({ $streams }), hoặc đọc tệp trong đó bằng { $slot2 }.

journal.window.search.response.stream.misplaced = { $slot1 } cần đi kèm { $slot2 } và không dùng chung được với { $slot3 }

journal.window.search.status.changed = kết quả này là cho "{ $query }". bạn đã đổi nội dung tìm sau đó nên hãy tìm lại.

journal.window.search.status.changed.no.words = bạn đã thay đổi tìm kiếm này sau khi chạy nên tìm kiếm lại.

journal.window.search.status.details = chi tiết

journal.window.search.status.empty.query = gõ từ hoặc cụm từ để tìm trong nhật ký của bạn.

journal.window.search.status.entry.failed = không mở được mục này.{ $slot1 }{ $detail }

journal.window.search.status.entry.failure.details = không mở được mục này. { $detail } { $diagnostic }

journal.window.search.status.entry.failure.retry = không mở được mục này. thử lại.

journal.window.search.status.entry.failure.retry.diagnostic = không mở được mục này. thử lại. { $diagnostic }

journal.window.search.status.failure.index.absent = không tìm trong nhật ký được: nhật ký của bạn chưa có chỉ mục tìm kiếm.

journal.window.search.status.failure.index.empty = không tìm trong nhật ký được: chưa có gì trong chỉ mục.

journal.window.search.status.failure.index.locked = không tìm trong nhật ký được: chỉ mục tìm kiếm đang bận.

journal.window.search.status.failure.index.unreadable = không tìm trong nhật ký được: không đọc được chỉ mục tìm kiếm.

journal.window.search.status.failure.retry = không tìm trong nhật ký được. thử lại.

journal.window.search.status.index.rebuilding = đang dựng lại tìm kiếm nên các ngày cũ hơn có thể tạm thiếu.

journal.window.search.status.initial = tìm trong toàn bộ nhật ký của bạn. đặt "cụm từ chính xác" trong ngoặc kép, hoặc chọn khoảng ngày bên trên để nhanh hơn.

journal.window.search.status.loading = đang tìm trong nhật ký của bạn…

journal.window.search.status.narrow = thêm từ để thu hẹp các kết quả này.

journal.window.search.status.none = không có kết quả khớp. thử ít từ hơn hoặc chọn khoảng ngày rộng hơn.

journal.window.search.status.none.transactions = không có giao dịch nào khớp.

journal.window.search.status.progress = vẫn đang tìm…{ $slot1 }{ $seconds }{ $slot2 }giây.

journal.window.search.status.progress.all.days = vẫn đang tìm…{ $slot1 }{ $seconds }{ $slot2 }giây. tìm một ngày riêng thường nhanh hơn nhiều.

journal.window.search.status.relaxed = không có kết quả khớp chính xác nên đây là các kết quả rộng hơn.

journal.window.search.status.retry = thử lại

journal.window.search.status.search.failed.other = không tìm trong nhật ký được.{ $slot1 }{ $detail }

journal.window.search.transactions.everything = tìm tất cả

journal.window.search.transactions.only = chỉ giao dịch

journal.window.transcripts.accessible.label.current.time = thời gian hiện tại

journal.window.transcripts.accessible.label.screenshot.viewer = trình xem ảnh chụp màn hình

journal.window.transcripts.accessible.name.body.context.events = sự kiện bối cảnh cơ thể

journal.window.transcripts.accessible.name.close = đóng

journal.window.transcripts.accessible.name.copy.stream.id = sao chép id luồng dữ liệu

journal.window.transcripts.accessible.name.day.timeline = dòng thời gian trong ngày

journal.window.transcripts.accessible.name.items = mục

journal.window.transcripts.also.at.this.time = cũng vào lúc này:

journal.window.transcripts.also.item = { $label }, { $span }

journal.window.transcripts.analysis.analyzing.audio = âm thanh · đang phân tích…

journal.window.transcripts.analysis.analyzing.image = ảnh · đang phân tích…

journal.window.transcripts.analysis.analyzing.other = { $modality } · đang phân tích…

journal.window.transcripts.analysis.analyzing.screen = màn hình · đang phân tích…

journal.window.transcripts.analysis.failed.audio = âm thanh · phân tích không thành công

journal.window.transcripts.analysis.failed.image = ảnh · phân tích không thành công

journal.window.transcripts.analysis.failed.other = { $modality } · phân tích không thành công

journal.window.transcripts.analysis.failed.screen = màn hình · phân tích không thành công

journal.window.transcripts.analysis.pending.audio = âm thanh · đang chờ phân tích

journal.window.transcripts.analysis.pending.image = ảnh · đang chờ phân tích

journal.window.transcripts.analysis.pending.other = { $modality } · đang chờ phân tích

journal.window.transcripts.analysis.pending.screen = màn hình · đang chờ phân tích

journal.window.transcripts.analysis.request.failed = yêu cầu phân tích không thành công

journal.window.transcripts.analysis.state.analyzing = đang phân tích

journal.window.transcripts.analysis.state.empty.image = không thấy chi tiết ảnh

journal.window.transcripts.analysis.state.empty.no.audio = bản ghi âm trống · không có âm thanh

journal.window.transcripts.analysis.state.empty.no.frames = tệp phương tiện màn hình trống · không có khung hình

journal.window.transcripts.analysis.state.empty.no.speech = không tìm thấy lời nói

journal.window.transcripts.analysis.state.empty.other = không tìm thấy gì

journal.window.transcripts.analysis.state.empty.screen = không có gì để mô tả

journal.window.transcripts.analysis.state.failed.audio = không chép lời được bản ghi âm này

journal.window.transcripts.analysis.state.failed.final = không đọc được tệp này

journal.window.transcripts.analysis.state.failed.other = không xử lý được đoạn này

journal.window.transcripts.analysis.state.failed.screen = không mô tả được tệp phương tiện màn hình này

journal.window.transcripts.analysis.state.pending = đang chờ

journal.window.transcripts.analysis.state.purged = bản gốc không có sẵn

journal.window.transcripts.analysis.state.waiting.language = đang chờ chép lời

journal.window.transcripts.analyzing.label.label.analyzing = đang phân tích…

journal.window.transcripts.attachment.sender = từ { $sender }

journal.window.transcripts.audio.warning.capture = âm thanh có thể chưa đầy đủ cho đoạn này.{ $slot1 }{ $stage }:{ $slot2 }{ $domain }{ $slot3 }({ $code })

journal.window.transcripts.audio.warning.history = một lần thử sao chép âm thanh trước đó gặp sự cố. bản sao gần nhất đã hoàn tất.

journal.window.transcripts.audio.warning.incomplete = âm thanh có thể chưa đầy đủ cho đoạn này.

journal.window.transcripts.audio.warning.remix = âm thanh có thể chưa đầy đủ cho đoạn này.{ $slot1 }{ $stage }:{ $slot2 }{ $state }

journal.window.transcripts.awaiting.thinking.label.label.awaiting.thinking = đang chờ suy nghĩ

journal.window.transcripts.body.context = bối cảnh cơ thể

journal.window.transcripts.body.entries.held = { $entries_quantity ->
   *[other] có { $entries } mục
}

journal.window.transcripts.body.entry.count = { $entries_quantity ->
   *[other] { $entries } mục
}

journal.window.transcripts.body.full.day = cả ngày

journal.window.transcripts.body.hidden.copy.hidden.you.hid.this.day.s.body = bạn đã ẩn dữ liệu cơ thể của ngày này.

journal.window.transcripts.body.hour = giờ

journal.window.transcripts.body.hour.with.data = { $hour } · { $summary }

journal.window.transcripts.body.hour.without.data = { $hour } · không có dữ liệu cơ thể

journal.window.transcripts.body.hours.remaining = { $hours_quantity ->
   *[other] và thêm { $hours } giờ
}

journal.window.transcripts.body.panel.more.count = { $quantity ->
   *[other] +{ $count } mục nữa trong phần cơ thể
}

journal.window.transcripts.body.section.brief = tóm tắt

journal.window.transcripts.body.section.events = sự kiện

journal.window.transcripts.body.section.sources = nguồn

journal.window.transcripts.body.sleep.count = { $sessions_quantity ->
   *[other] { $sessions } giấc ngủ
}

journal.window.transcripts.body.workout.count = { $workouts_quantity ->
   *[other] { $workouts } buổi tập
}

journal.window.transcripts.browse.absent = không có gì từ nguồn này trong ngày này

journal.window.transcripts.browse.after = dòng sau

journal.window.transcripts.browse.all = mọi nguồn

journal.window.transcripts.browse.at = lúc { $time }

journal.window.transcripts.browse.back = quay lại ngày

journal.window.transcripts.browse.before = dòng trước

journal.window.transcripts.browse.body = cơ thể

journal.window.transcripts.browse.choose = chọn thời gian

journal.window.transcripts.browse.close = đóng

journal.window.transcripts.browse.compareerror = không so sánh được các ngày này

journal.window.transcripts.browse.day = cả ngày

journal.window.transcripts.browse.dayerror = không tải được ngày này.

journal.window.transcripts.browse.dayerror.remedy = thử lại. nếu vẫn lỗi, hãy xem trợ giúp.

journal.window.transcripts.browse.earlier = khung giờ trước

journal.window.transcripts.browse.entries = mục

journal.window.transcripts.browse.entries.count = { $quantity ->
   *[other] { $count } mục
}

journal.window.transcripts.browse.entry.absent = mục mà liên kết này trỏ đến không có trong nhật ký của bạn.

journal.window.transcripts.browse.entry.ambiguous = liên kết này có thể trỏ đến một mục không đọc được nên không được mở.

journal.window.transcripts.browse.entry.error = không tải được mục này.

journal.window.transcripts.browse.entry.loading = đang tải mục…

journal.window.transcripts.browse.entry.unreadable = không đọc được mục mà liên kết này trỏ đến.

journal.window.transcripts.browse.filtered = không có gì từ nguồn này ở đây

journal.window.transcripts.browse.four = 4 giờ

journal.window.transcripts.browse.future = tiếp theo lúc { $time }

journal.window.transcripts.browse.gap = không có mục nào trong khung giờ này

journal.window.transcripts.browse.generated = mô tả được tạo tự động

journal.window.transcripts.browse.go = đi

journal.window.transcripts.browse.half = 30 phút

journal.window.transcripts.browse.hour = 1 giờ

journal.window.transcripts.browse.hours = giờ

journal.window.transcripts.browse.later = khung giờ sau

journal.window.transcripts.browse.line = dòng xem trước { $line }/{ $total }

journal.window.transcripts.browse.list = danh sách

journal.window.transcripts.browse.loading = đang tải bản xem trước

journal.window.transcripts.browse.locationerror = không tải được vị trí

journal.window.transcripts.browse.minute = nhảy đến một phút

journal.window.transcripts.browse.missing = không có bản xem trước

journal.window.transcripts.browse.more = hiện thêm

journal.window.transcripts.browse.nearby = các mục khác vào lúc này

journal.window.transcripts.browse.next = mục tiếp

journal.window.transcripts.browse.none = không có mục nào

journal.window.transcripts.browse.overview = tổng quan ngày

journal.window.transcripts.browse.partial = { $quantity ->
   *[other] không đọc được { $count } mục trong ngày này nên ngày này chưa đầy đủ. kiểm tra quyền thư mục hoặc quyền truy cập ổ đĩa trên máy tính chạy nhật ký của bạn, rồi thử lại. nếu vẫn lỗi, mở trợ giúp.
}

journal.window.transcripts.browse.partial.heading = không đọc được một phần ngày này.

journal.window.transcripts.browse.partial.region = cảnh báo ngày chưa đầy đủ

journal.window.transcripts.browse.partial.resolved = đã tải hết các mục của ngày này.

journal.window.transcripts.browse.past = trước đó lúc { $time }

journal.window.transcripts.browse.photos = ảnh

journal.window.transcripts.browse.position = mục { $current }/{ $total }

journal.window.transcripts.browse.prev = mục trước

journal.window.transcripts.browse.previews = bản xem trước

journal.window.transcripts.browse.previewserror = không tải được bản xem trước

journal.window.transcripts.browse.prompt = chọn một mục để đọc ở đây.

journal.window.transcripts.browse.quarter = 15 phút

journal.window.transcripts.browse.retry = thử lại

journal.window.transcripts.browse.screen = chữ trên màn hình

journal.window.transcripts.browse.sources = nguồn

journal.window.transcripts.browse.start.heading = chưa có gì ở đây.

journal.window.transcripts.browse.start.invite = thiết lập ứng dụng solstone trên một thiết bị và ứng dụng sẽ nhận những gì bạn chia sẻ với ứng dụng. tất cả sẽ đi vào nhật ký của bạn.

journal.window.transcripts.browse.start.waiting = đã ghép nối ứng dụng solstone. những gì ứng dụng nhận sẽ đi vào nhật ký của bạn và hiện ở đây.

journal.window.transcripts.browse.time = đi đến giờ

journal.window.transcripts.browse.unknown = không rõ nguồn

journal.window.transcripts.browse.untimed = không ghi nhận thời gian

journal.window.transcripts.browse.week = cùng giờ cả tuần

journal.window.transcripts.browse.window = khung giờ

journal.window.transcripts.btn.label.failed.label.try.again = thử lại

journal.window.transcripts.btn.label.pending.label.analyze.now = phân tích ngay

journal.window.transcripts.btn.title.audio.transcribe.this.segment.s.audio.and = chép lời âm thanh của đoạn này và thêm vào nhật ký của bạn.

journal.window.transcripts.btn.title.image.describe.this.segment.s.photos.and = mô tả ảnh của đoạn này và thêm mô tả vào nhật ký của bạn.

journal.window.transcripts.btn.title.label.process.this.segment.and.add.the = xử lý đoạn này và thêm kết quả vào nhật ký của bạn.

journal.window.transcripts.btn.title.screen.describe.this.segment.s.screen.and = mô tả màn hình của đoạn này và thêm mô tả vào nhật ký của bạn.

journal.window.transcripts.button.label.close = đóng

journal.window.transcripts.button.label.open.details = mở chi tiết

journal.window.transcripts.consent.stretch.content.kinds = gồm { $content_kinds }.

journal.window.transcripts.consent.stretch.copy.arriving.anything.still.arriving.from.a.device = mọi thứ còn đang đến từ thiết bị

journal.window.transcripts.consent.stretch.copy.audio.audio = âm thanh

journal.window.transcripts.consent.stretch.copy.body.body.data = dữ liệu cơ thể

journal.window.transcripts.consent.stretch.copy.import.running.anything.from.an.import.that.s = mọi thứ từ lần nhập còn đang chạy

journal.window.transcripts.consent.stretch.copy.imported.things.you.imported = những gì bạn đã nhập

journal.window.transcripts.consent.stretch.copy.in.trash.any.other.segments.from.then.that = các đoạn khác từ khoảng thời gian đó đang nằm trong thùng rác chờ đến ngày xóa hẳn

journal.window.transcripts.consent.stretch.copy.inflight.to.move.those.delete.this.stretch = để chuyển các mục đó, xóa lại khoảng thời gian này sau khi các mục đó được xử lý xong.

journal.window.transcripts.consent.stretch.copy.location.location = vị trí

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and = các thực thể bạn đang chăm sóc và những gì nhật ký viết về các thực thể đó, có thể vẫn nhắc đến khoảng thời gian này

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and.variant2 = các thực thể bạn đang chăm sóc và những gì nhật ký viết về các thực thể đó, sẽ không bị xóa hẳn và có thể vẫn nhắc đến khoảng thời gian này

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from = hoạt động, bản tóm tắt và thực thể được tạo từ dữ liệu này, có thể vẫn nhắc đến dữ liệu đó

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from.variant2 = hoạt động, bản tóm tắt và thực thể được tạo từ dữ liệu này, sẽ không bị xóa hẳn và có thể vẫn nhắc đến dữ liệu đó

journal.window.transcripts.consent.stretch.copy.madechanges.activities.made.from.it.drop.it = hoạt động tạo từ khoảng thời gian này sẽ bỏ phần đó ngay, và các bài tổng hợp theo ngày và tuần liên quan sẽ rời khỏi tìm kiếm. nhật ký sau đó sẽ viết lại các bài đó từ phần còn lại bằng chế độ suy nghĩ bạn đã chọn. các thực thể được nhận diện cũng bỏ phần đó, và mọi mẫu giọng nói từ đó được gỡ khỏi danh sách giọng nói đã biết của bạn.

journal.window.transcripts.consent.stretch.copy.memories.memories.your.agents.saved.about.that = ký ức các tác nhân của bạn đã lưu về khoảng thời gian đó

journal.window.transcripts.consent.stretch.copy.other.other.things.in.your.journal = những thứ khác trong nhật ký của bạn

journal.window.transcripts.consent.stretch.copy.processing.anything.your.journal.is.still.working = mọi thứ nhật ký của bạn còn đang xử lý

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now = tất cả sẽ được gỡ khỏi nhật ký của bạn ngay và không lấy lại được.

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now.variant2 = tất cả sẽ được gỡ khỏi nhật ký của bạn ngay và nằm chung một mục trong thùng rác trước khi bị xóa hẳn. bạn có thể lấy lại cho đến lúc đó.

journal.window.transcripts.consent.stretch.copy.screen.screen = màn hình

journal.window.transcripts.consent.stretch.copy.stayslead.these.stay.in.your.journal = những thứ này vẫn ở trong nhật ký của bạn:

journal.window.transcripts.consent.stretch.copy.title.delete.a.stretch.of.time = xóa một khoảng thời gian?

journal.window.transcripts.consent.stretch.copy.title.erase.this.stretch.of.time.now = xóa hẳn khoảng thời gian này ngay?

journal.window.transcripts.consent.stretch.copy.whole.day.whole.day.body.data.like.a = dữ liệu cơ thể cả ngày, như điểm giấc ngủ hay điểm sẵn sàng của một ngày mà khoảng thời gian này không bao phủ hết

journal.window.transcripts.consent.stretch.erase.range = thao tác này sẽ xóa hẳn mọi thứ trong nhật ký của bạn từ { $start_time } đến { $end_time }.

journal.window.transcripts.consent.stretch.journal.zone = giờ theo múi giờ nhật ký của bạn, { $journal_zone }.

journal.window.transcripts.consent.stretch.move.range = thao tác này sẽ chuyển mọi thứ trong nhật ký của bạn từ { $start_time } đến { $end_time }.

journal.window.transcripts.consent.trash.copy.analysis.analysis.stored.with.it = phần phân tích đi kèm

journal.window.transcripts.consent.trash.copy.audio.audio = âm thanh

journal.window.transcripts.consent.trash.copy.conversation.conversation = cuộc trò chuyện

journal.window.transcripts.consent.trash.copy.erase.if.it.s.the.last.segment = nếu đây là đoạn cuối cùng từ bản nhập đó, bản nhập, mọi tệp giữ lại và mọi đoạn của bản nhập trong thùng rác đều bị xóa hẳn theo.

journal.window.transcripts.consent.trash.copy.erase.if.these.include.the.last.segments = nếu trong đây có các đoạn cuối cùng từ một bản nhập, bản nhập đó, mọi tệp giữ lại và mọi đoạn của bản nhập trong thùng rác đều bị xóa hẳn theo.

journal.window.transcripts.consent.trash.copy.erasefound.detected.entities.drop.them.too.and = các thực thể được nhận diện cũng bỏ các đoạn này, và mọi mẫu giọng nói từ đó được gỡ khỏi danh sách giọng nói đã biết của bạn. các thực thể bạn đang chăm sóc không bị xóa hẳn, và những gì nhật ký viết về các thực thể đó có thể vẫn nhắc đến các đoạn này.

journal.window.transcripts.consent.trash.copy.eraselead.this.erases.each.segment.s.own = thao tác này xóa hẳn phần riêng của từng đoạn:

journal.window.transcripts.consent.trash.copy.erasenow.erase.now = xóa hẳn ngay

journal.window.transcripts.consent.trash.copy.erasereach.they.leave.your.journal.now.and = các đoạn sẽ được gỡ khỏi nhật ký của bạn ngay và không lấy lại được.

journal.window.transcripts.consent.trash.copy.erasestays.activities.made.from.them.drop.them = hoạt động tạo từ các đoạn này sẽ bỏ các đoạn này ngay, và các bài tổng hợp theo ngày và tuần liên quan sẽ rời khỏi tìm kiếm. nhật ký sau đó sẽ viết lại các bài đó từ phần còn lại bằng chế độ suy nghĩ bạn đã chọn.

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and = các thực thể được nhận diện cũng bỏ đoạn này, và mọi mẫu giọng nói từ đó được gỡ khỏi danh sách giọng nói đã biết của bạn. các thực thể bạn đang chăm sóc vẫn còn, và những gì nhật ký viết về các thực thể đó có thể vẫn nhắc đến đoạn này.

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and.variant2 = các thực thể được nhận diện cũng bỏ đoạn này, và mọi mẫu giọng nói từ đó được gỡ khỏi danh sách giọng nói đã biết của bạn. các thực thể bạn đang chăm sóc không bị xóa hẳn, và những gì nhật ký viết về các thực thể đó có thể vẫn nhắc đến đoạn này.

journal.window.transcripts.consent.trash.copy.imported.content = nội dung đã nhập

journal.window.transcripts.consent.trash.copy.lead.this.erases.the.segment.s.own = thao tác này xóa hẳn phần riêng của đoạn:

journal.window.transcripts.consent.trash.copy.lead.this.moves.the.segment.s.own = thao tác này chuyển phần riêng của đoạn:

journal.window.transcripts.consent.trash.copy.location.location = vị trí

journal.window.transcripts.consent.trash.copy.many.the.files.its.import.kept.stay = các tệp do bản nhập giữ lại vẫn ở trong nhật ký của bạn vì vẫn còn đoạn khác đến từ đó. để gỡ các tệp này, xóa bản nhập.

journal.window.transcripts.consent.trash.copy.manyone.other.segment.from.those.imports.in = 1 đoạn khác từ các bản nhập đó trong thùng rác cũng bị xóa hẳn theo.

journal.window.transcripts.consent.trash.copy.messages.message = tin nhắn

journal.window.transcripts.consent.trash.copy.messages.messages = tin nhắn

journal.window.transcripts.consent.trash.copy.move.if.it.s.the.last.segment = nếu đây là đoạn cuối cùng từ bản nhập đó, bản nhập và mọi tệp giữ lại sẽ vào thùng rác theo.

journal.window.transcripts.consent.trash.copy.move.if.these.include.the.last.segments = nếu trong đây có các đoạn cuối cùng từ một bản nhập, bản nhập đó và mọi tệp giữ lại sẽ vào thùng rác theo.

journal.window.transcripts.consent.trash.copy.movefound.detected.entities.drop.them.too.and = các thực thể được nhận diện cũng bỏ các đoạn này, và mọi mẫu giọng nói từ đó được gỡ khỏi danh sách giọng nói đã biết của bạn. các thực thể bạn đang chăm sóc vẫn còn, và những gì nhật ký viết về các thực thể đó có thể vẫn nhắc đến các đoạn này.

journal.window.transcripts.consent.trash.copy.movelead.this.moves.each.segment.s.own = thao tác này chuyển phần riêng của từng đoạn:

journal.window.transcripts.consent.trash.copy.movereach.they.leave.your.journal.now.and = các đoạn sẽ được gỡ khỏi nhật ký của bạn ngay và chờ trong thùng rác trước khi bị xóa hẳn. bạn có thể lấy lại từng đoạn cho đến lúc đó.

journal.window.transcripts.consent.trash.copy.movestays.activities.made.from.them.drop.them = hoạt động tạo từ các đoạn này sẽ bỏ các đoạn này ngay, và các bài tổng hợp theo ngày và tuần liên quan sẽ rời khỏi tìm kiếm. nhật ký sau đó sẽ viết lại các bài đó từ phần còn lại bằng chế độ suy nghĩ bạn đã chọn.

journal.window.transcripts.consent.trash.copy.movetotrash.move.to.trash = chuyển vào thùng rác

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from = đây là đoạn cuối cùng từ bản nhập đó nên hàng trong lịch sử nhập cũng bị xóa hẳn theo.

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from.variant2 = đây là đoạn cuối cùng từ bản nhập đó nên hàng trong lịch sử nhập sẽ vào thùng rác theo.

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from = đây là đoạn cuối cùng từ bản nhập đó nên tệp giữ lại và hàng trong lịch sử nhập cũng bị xóa hẳn theo.

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from.variant2 = đây là đoạn cuối cùng từ bản nhập đó nên tệp giữ lại và hàng trong lịch sử nhập sẽ vào thùng rác theo.

journal.window.transcripts.consent.trash.copy.one.the.file.import.kept.stays.in = tệp do 1 bản nhập giữ lại vẫn ở trong nhật ký của bạn vì vẫn còn đoạn khác đến từ đó. để gỡ tệp, xóa bản nhập trên màn hình nhập.

journal.window.transcripts.consent.trash.copy.one.the.file.it.came.from.stays = tệp nguồn vẫn ở trong nhật ký của bạn vì vẫn còn đoạn khác đến từ đó. để gỡ tệp, xóa bản nhập.

journal.window.transcripts.consent.trash.copy.one.the.import.s.other.segment.in = đoạn khác của bản nhập trong thùng rác cũng bị xóa hẳn theo.

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the = trong đây có các đoạn cuối cùng từ 1 bản nhập nên tệp giữ lại và hàng trong lịch sử nhập cũng bị xóa hẳn theo.

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the.variant2 = trong đây có các đoạn cuối cùng từ 1 bản nhập nên tệp giữ lại và hàng trong lịch sử nhập sẽ vào thùng rác theo.

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the = trong đây có các đoạn cuối cùng từ 1 bản nhập nên hàng trong lịch sử nhập cũng bị xóa hẳn theo.

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the.variant2 = trong đây có các đoạn cuối cùng từ 1 bản nhập nên hàng trong lịch sử nhập sẽ vào thùng rác theo.

journal.window.transcripts.consent.trash.copy.oneone.other.segment.from.that.import.in = 1 đoạn khác từ bản nhập đó trong thùng rác cũng bị xóa hẳn theo.

journal.window.transcripts.consent.trash.copy.openimport.open.the.import = mở bản nhập

journal.window.transcripts.consent.trash.copy.photo.photo = ảnh

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and = đoạn sẽ được gỡ khỏi nhật ký của bạn ngay và không lấy lại được.

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and.variant2 = đoạn sẽ được gỡ khỏi nhật ký của bạn ngay và chờ trong thùng rác trước khi bị xóa hẳn. bạn có thể lấy lại cho đến lúc đó.

journal.window.transcripts.consent.trash.copy.screen.screen.frames = khung hình màn hình

journal.window.transcripts.consent.trash.copy.screenshot.screenshot = ảnh chụp màn hình

journal.window.transcripts.consent.trash.copy.stays.activities.made.from.it.drop.it = hoạt động tạo từ đoạn này sẽ bỏ đoạn đó ngay, và các bài tổng hợp theo ngày và tuần liên quan sẽ rời khỏi tìm kiếm. nhật ký sau đó sẽ viết lại các bài đó từ phần còn lại bằng chế độ suy nghĩ bạn đã chọn.

journal.window.transcripts.consent.trash.copy.title.delete.segment = xóa đoạn?

journal.window.transcripts.consent.trash.copy.title.erase.this.segment.now = xóa hẳn đoạn này ngay?

journal.window.transcripts.consent.trash.copy.transcript.transcript = bản chép lời

journal.window.transcripts.consent.trash.copy.unknown.any.file.its.import.kept.stays = mọi tệp do bản nhập giữ lại vẫn ở trong nhật ký của bạn vì vẫn còn đoạn khác đến từ đó. để gỡ, xóa bản nhập.

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from = đây là đoạn cuối cùng từ bản nhập đó nên mọi tệp giữ lại và hàng trong lịch sử nhập cũng bị xóa hẳn theo.

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from.variant2 = đây là đoạn cuối cùng từ bản nhập đó nên mọi tệp giữ lại và hàng trong lịch sử nhập sẽ vào thùng rác theo.

journal.window.transcripts.consent.trash.import.erase.files.count = { $retained_files_quantity ->
   *[other] đây là đoạn cuối cùng từ bản nhập đó nên { $retained_files } tệp giữ lại và hàng trong lịch sử nhập cũng bị xóa hẳn theo.
}

journal.window.transcripts.consent.trash.import.erase.named = đây là đoạn cuối cùng từ { $import_name } nên tệp đó và hàng trong lịch sử nhập cũng bị xóa hẳn theo.

journal.window.transcripts.consent.trash.import.move.files.count = { $retained_files_quantity ->
   *[other] đây là đoạn cuối cùng từ bản nhập đó nên { $retained_files } tệp giữ lại và hàng trong lịch sử nhập sẽ vào thùng rác theo.
}

journal.window.transcripts.consent.trash.import.move.named = đây là đoạn cuối cùng từ { $import_name } nên tệp đó và hàng trong lịch sử nhập sẽ vào thùng rác theo.

journal.window.transcripts.consent.trash.import.pending.count = { $waiting_segments_quantity ->
   *[other] { $waiting_segments } đoạn khác của bản nhập trong thùng rác cũng bị xóa hẳn theo.
}

journal.window.transcripts.consent.trash.import.set.erase.named = trong đây có các đoạn cuối cùng từ { $import_name } nên tệp đó và hàng trong lịch sử nhập cũng bị xóa hẳn theo.

journal.window.transcripts.consent.trash.import.set.move.named = trong đây có các đoạn cuối cùng từ { $import_name } nên tệp đó và hàng trong lịch sử nhập sẽ vào thùng rác theo.

journal.window.transcripts.consent.trash.import.set.pending.count = { $waiting_segments_quantity ->
   *[other] { $waiting_segments } đoạn khác từ bản nhập đó trong thùng rác cũng bị xóa hẳn theo.
}

journal.window.transcripts.consent.trash.import.stay.named = { $import_name }, tệp nguồn, vẫn ở trong nhật ký của bạn vì vẫn còn đoạn khác đến từ đó. để gỡ tệp, xóa bản nhập.

journal.window.transcripts.consent.trash.imports.set.erase.count = { $imports_quantity ->
   *[other] trong đây có các đoạn cuối cùng từ { $imports } bản nhập nên các tệp giữ lại và hàng trong lịch sử nhập cũng bị xóa hẳn theo.
}

journal.window.transcripts.consent.trash.imports.set.erase.without.files.count = { $imports_quantity ->
   *[other] trong đây có các đoạn cuối cùng từ { $imports } bản nhập nên các hàng trong lịch sử nhập cũng bị xóa hẳn theo.
}

journal.window.transcripts.consent.trash.imports.set.move.count = { $imports_quantity ->
   *[other] trong đây có các đoạn cuối cùng từ { $imports } bản nhập nên các tệp giữ lại và hàng trong lịch sử nhập sẽ vào thùng rác theo.
}

journal.window.transcripts.consent.trash.imports.set.move.without.files.count = { $imports_quantity ->
   *[other] trong đây có các đoạn cuối cùng từ { $imports } bản nhập nên các hàng trong lịch sử nhập sẽ vào thùng rác theo.
}

journal.window.transcripts.consent.trash.imports.set.pending.count = { $waiting_segments_quantity ->
   *[other] { $waiting_segments } đoạn khác từ các bản nhập đó trong thùng rác cũng bị xóa hẳn theo.
}

journal.window.transcripts.consent.trash.imports.stay.count = { $imports_quantity ->
   *[other] các tệp do { $imports } bản nhập giữ lại vẫn ở trong nhật ký của bạn vì vẫn còn đoạn khác đến từ đó. để gỡ tệp, xóa bản nhập trên màn hình nhập.
}

journal.window.transcripts.consent.trash.imports.stay.named = { $import_name } vẫn ở trong nhật ký của bạn vì vẫn còn đoạn khác đến từ đó. để gỡ tệp, xóa bản nhập trên màn hình nhập.

journal.window.transcripts.consent.trash.media.size = kích thước tệp phương tiện gốc hiện tại: { $media_size }

journal.window.transcripts.consent.trash.photo.library.stays = không có gì thay đổi trong thư viện ảnh của bạn. ảnh đã xóa không quay lại khi đồng bộ sau.

journal.window.transcripts.consent.trash.selection.erase.title = { $segments_quantity ->
   *[other] xóa hẳn { $segments } đoạn ngay?
}

journal.window.transcripts.consent.trash.selection.more = { $segments_quantity ->
   *[other] và thêm { $segments } đoạn
}

journal.window.transcripts.consent.trash.selection.move.title = { $segments_quantity ->
   *[other] xóa { $segments } đoạn?
}

journal.window.transcripts.conversation.reason.insufficient.evidence = tệp nguồn không cho thấy cuộc trò chuyện là nói hay viết.

journal.window.transcripts.conversation.reason.origin.unknown = nhật ký không xác định được tệp nguồn.

journal.window.transcripts.conversation.reason.original.missing = tệp nguồn không có trong nhật ký của bạn.

journal.window.transcripts.conversation.unresolved = nhật ký không biết cuộc trò chuyện này là nói hay viết.

journal.window.transcripts.conversation.why = tại sao

journal.window.transcripts.damaged.body.kept = { $valid_quantity ->
   *[other] nhật ký đã giữ { $valid } dòng hợp lệ. { $damaged_quantity ->
       *[other] dòng bị hỏng không được tải.
    }
}

journal.window.transcripts.damaged.body.kept.tail = { $valid_quantity ->
   *[other] nhật ký đã giữ { $valid } dòng hợp lệ. { $damaged_quantity ->
       *[other] dòng bị hỏng ở cuối không được tải.
    }
}

journal.window.transcripts.damaged.body.none = { $damaged_quantity ->
   *[other] dòng bị hỏng không được tải.
}

journal.window.transcripts.damaged.body.none.tail = { $damaged_quantity ->
   *[other] dòng bị hỏng ở cuối không được tải.
}

journal.window.transcripts.damaged.details.row = { $damaged_quantity ->
   *[other] { $file } · { $damaged } dòng bị hỏng · { $valid_quantity ->
       *[other] giữ { $valid } dòng hợp lệ
    }
}

journal.window.transcripts.damaged.details.row.tail = { $damaged_quantity ->
   *[other] { $file } · { $damaged } dòng bị hỏng ở cuối · { $valid_quantity ->
       *[other] giữ { $valid } dòng hợp lệ
    }
}

journal.window.transcripts.damaged.details.trigger = chi tiết kỹ thuật

journal.window.transcripts.damaged.headline = { $damaged_quantity ->
   *[other] không đọc được { $damaged } dòng bị hỏng
}

journal.window.transcripts.damaged.set.aside.action = { $damaged_quantity ->
   *[other] để riêng dòng bị hỏng
}

journal.window.transcripts.damaged.set.aside.busy = đang để riêng…

journal.window.transcripts.damaged.set.aside.confirm.action = để riêng

journal.window.transcripts.damaged.set.aside.confirm.body = { $damaged_quantity ->
   *[other] nhật ký sẽ chuyển dòng bị hỏng vào tệp đi kèm trong cùng thư mục và giữ lại mọi dòng hợp lệ. không có gì bị xóa.
}

journal.window.transcripts.damaged.set.aside.confirm.title = { $damaged_quantity ->
   *[other] để riêng { $damaged } dòng bị hỏng?
}

journal.window.transcripts.damaged.set.aside.failed = không để riêng được. thử lại.

journal.window.transcripts.date.last.weekday = { $weekday }{ $slot1 }trước

journal.window.transcripts.date.narrow.friday = T6

journal.window.transcripts.date.narrow.monday = T2

journal.window.transcripts.date.narrow.saturday = T7

journal.window.transcripts.date.narrow.sunday = CN

journal.window.transcripts.date.narrow.thursday = T5

journal.window.transcripts.date.narrow.tuesday = T3

journal.window.transcripts.date.narrow.wednesday = T4

journal.window.transcripts.date.next.week = tuần sau

journal.window.transcripts.date.previous.week = tuần trước

journal.window.transcripts.date.today = hôm nay

journal.window.transcripts.date.today.narrow = HN

journal.window.transcripts.date.years = năm

journal.window.transcripts.date.yesterday = hôm qua

journal.window.transcripts.day.latest = mới nhất từ { $device } lúc { $time }

journal.window.transcripts.day.load.error.status = lỗi dữ liệu ngày:{ $slot1 }{ $status }

journal.window.transcripts.day.load.retry = thử lại

journal.window.transcripts.desktop.active = đang dùng máy tính

journal.window.transcripts.desktop.idle = máy tính đang rảnh

journal.window.transcripts.desktop.locked = máy tính đã khóa

journal.window.transcripts.desktop.terminal = terminal

journal.window.transcripts.desktop.unavailable = không đọc được một phần hoạt động trên máy tính

journal.window.transcripts.disclosure.label.recent.raw.signal.rows = các dòng tín hiệu gốc gần đây

journal.window.transcripts.entries.quantity = { $items_quantity ->
   *[other] mục trong bản chép lời, { $items } mục
}

journal.window.transcripts.entries.show.remaining = { $remaining_quantity ->
   *[other] hiện phần còn lại của khối này (còn { $remaining }) →
}

journal.window.transcripts.entries.shown = { $shown_quantity ->
   *[other] mục trong bản chép lời, đang hiện { $shown }/{ $total_quantity ->
       *[other] { $total }
    }
}

journal.window.transcripts.entry.play.from.time = phát từ { $time }

journal.window.transcripts.entry.possible.name = (tên có thể là: { $entity_name })

journal.window.transcripts.field.label.segments.in.this.range = các đoạn trong khoảng thời gian này

journal.window.transcripts.folder.activity.heading = hoạt động thư mục

journal.window.transcripts.folder.delete.part = hoạt động thư mục

journal.window.transcripts.folder.delete.reassurance = không có gì thay đổi trong thư mục của bạn.

journal.window.transcripts.folder.details.only = chỉ có thông tin chi tiết

journal.window.transcripts.folder.group.all = tất cả { $extensions }

journal.window.transcripts.folder.group.files = { $files_quantity ->
   *[other] { $files } tệp
}

journal.window.transcripts.folder.group.mostly = phần lớn { $extensions }

journal.window.transcripts.folder.group.moved = { $files_quantity ->
   *[other] { $files } tệp từ { $from } sang { $folder }
}

journal.window.transcripts.folder.group.place = { $files_quantity ->
   *[other] { $files } tệp trong { $folder }
}

journal.window.transcripts.folder.group.show = hiện tệp

journal.window.transcripts.folder.group.subfolders = { $more_quantity ->
   *[other] { $folders } và { $more } thư mục khác
}

journal.window.transcripts.folder.origin = từ { $domain }

journal.window.transcripts.folder.rail.label = thư mục

journal.window.transcripts.folder.revision = bản chỉnh sửa

journal.window.transcripts.folder.summary.all.content = { $count } tệp · tất cả có nội dung

journal.window.transcripts.folder.summary.all.details = { $count } tệp · chỉ có thông tin chi tiết

journal.window.transcripts.folder.summary.mixed = { $count } tệp · { $content } có nội dung · { $details } chỉ có thông tin chi tiết

journal.window.transcripts.folder.summary.one.content = 1 tệp · có nội dung

journal.window.transcripts.folder.summary.one.details = 1 tệp · chỉ có thông tin chi tiết

journal.window.transcripts.folder.verb.added = đã thêm

journal.window.transcripts.folder.verb.edited = đã sửa

journal.window.transcripts.folder.verb.lastchanged = sửa lần cuối

journal.window.transcripts.folder.verb.moved = đã chuyển

journal.window.transcripts.folder.verb.removed = đã gỡ

journal.window.transcripts.folder.verb.renamed = đã đổi tên

journal.window.transcripts.folder.verb.revised = đã chỉnh sửa

journal.window.transcripts.glow.audio.clip.at = đoạn giọng nói · { $time }

journal.window.transcripts.glow.audio.expired = âm thanh gốc không có sẵn

journal.window.transcripts.glow.delete.erase.learning.note.both = xóa hẳn glow này cũng gỡ những gì glow đã dạy nhật ký về giọng nói và khuôn mặt của bạn.

journal.window.transcripts.glow.delete.erase.learning.note.face = xóa hẳn glow này cũng gỡ những gì glow đã dạy nhật ký về khuôn mặt của bạn.

journal.window.transcripts.glow.delete.erase.learning.note.voice = xóa hẳn glow này cũng gỡ những gì glow đã dạy nhật ký về giọng nói của bạn.

journal.window.transcripts.glow.delete.erase.title = xóa hẳn glow này ngay

journal.window.transcripts.glow.delete.learning.note.both = chuyển glow này vào thùng rác cũng gỡ những gì glow đã dạy nhật ký về giọng nói và khuôn mặt của bạn. khôi phục sẽ đưa mọi thứ trở lại.

journal.window.transcripts.glow.delete.learning.note.face = chuyển glow này vào thùng rác cũng gỡ những gì glow đã dạy nhật ký về khuôn mặt của bạn. khôi phục sẽ đưa mọi thứ trở lại.

journal.window.transcripts.glow.delete.learning.note.voice = chuyển glow này vào thùng rác cũng gỡ những gì glow đã dạy nhật ký về giọng nói của bạn. khôi phục sẽ đưa mọi thứ trở lại.

journal.window.transcripts.glow.delete.part.frames = khung hình camera

journal.window.transcripts.glow.delete.part.tapped = ghi chú đã nhấn

journal.window.transcripts.glow.delete.part.typed = chữ đã gõ

journal.window.transcripts.glow.delete.title = xóa glow

journal.window.transcripts.glow.frame.empty = không có chi tiết nào được mô tả cho khung hình này

journal.window.transcripts.glow.frame.failed = không mô tả được khung hình camera này

journal.window.transcripts.glow.frame.front = camera trước

journal.window.transcripts.glow.frame.group = { $frames_quantity ->
   *[other] { $lens } · { $frames } khung hình
}

journal.window.transcripts.glow.frame.group.both = { $frames_quantity ->
   *[other] camera trước và sau · { $frames } khung hình
}

journal.window.transcripts.glow.frame.pending = khung hình camera chưa được mô tả

journal.window.transcripts.glow.frame.rear = camera sau

journal.window.transcripts.glow.frame.viewer.label = trình xem khung hình camera

journal.window.transcripts.glow.frames.expired = { $frames_quantity ->
   *[other] khung hình camera gốc không có sẵn
}

journal.window.transcripts.glow.heading = glow · { $device }

journal.window.transcripts.glow.label = glow

journal.window.transcripts.glow.speaker.you = bạn

journal.window.transcripts.glow.tab.frames = khung hình camera

journal.window.transcripts.glow.tapped.label = đã nhấn

journal.window.transcripts.glow.typed.label = đã gõ

journal.window.transcripts.glow.voice.empty = không tìm thấy lời nói trong đoạn này

journal.window.transcripts.glow.voice.failed = không chép lời được đoạn này

journal.window.transcripts.glow.voice.pending = đoạn giọng nói chưa được chép lời

journal.window.transcripts.granola.copy.attendees.attendees = người tham dự

journal.window.transcripts.granola.copy.calendar.calendar.event = sự kiện trên lịch

journal.window.transcripts.granola.copy.heading.granola.s.notes.on.this.meeting = ghi chú của { $slot1 } về cuộc họp này

journal.window.transcripts.granola.copy.notranscript.granola.has.no.transcript.for.this = { $slot1 } không có bản chép lời cho cuộc họp này.

journal.window.transcripts.granola.copy.open.open.in.granola = mở trong { $slot1 }

journal.window.transcripts.granola.copy.privatenotes.your.notes = ghi chú của bạn

journal.window.transcripts.granola.copy.speakerassistive.as.granola.labelled.the.speaker = theo nhãn người nói của { $slot1 }

journal.window.transcripts.granola.copy.summary.summary = bản tóm tắt

journal.window.transcripts.kind.audio.and.screen = âm thanh và màn hình

journal.window.transcripts.kind.audio.plus.screen = âm thanh + màn hình

journal.window.transcripts.kind.desktop.activity = hoạt động trên máy tính

journal.window.transcripts.kind.location = vị trí

journal.window.transcripts.kind.pages = trang

journal.window.transcripts.kind.photos = ảnh

journal.window.transcripts.legend.failed = không xử lý được

journal.window.transcripts.link.label.open.full.body.day = mở cả ngày dữ liệu cơ thể

journal.window.transcripts.link.label.open.in.map = mở trên bản đồ

journal.window.transcripts.location.only.readings = { $readings_quantity ->
   *[other] đoạn này chỉ giữ vị trí: { $readings } điểm vị trí.
}

journal.window.transcripts.location.show.count = { $segments_quantity ->
   *[other] hiện { $segments } đoạn vị trí
}

journal.window.transcripts.media.audio.duration = âm thanh của đoạn ·{ $slot1 }{ $duration }

journal.window.transcripts.media.audio.format.unsupported = không hỗ trợ định dạng

journal.window.transcripts.media.audio.label = âm thanh của đoạn

journal.window.transcripts.media.frame.count = { $frames_quantity ->
   *[other] { $frames } khung hình
}

journal.window.transcripts.media.frames.decoding = { $decoded_quantity ->
   *[other] đang giải mã khung hình chính { $decoded }/{ $total_quantity ->
       *[other] { $total }
    } ({ $percent }%)…
}

journal.window.transcripts.media.original.audio = âm thanh gốc của đoạn này

journal.window.transcripts.media.original.audio.waiting = âm thanh gốc của đoạn này đang ở thùng rác

journal.window.transcripts.media.original.screen = tệp phương tiện màn hình gốc của đoạn này

journal.window.transcripts.media.original.screen.waiting = tệp phương tiện màn hình gốc của đoạn này đang ở thùng rác

journal.window.transcripts.media.pending.duration = thời lượng{ $slot1 }{ $value }

journal.window.transcripts.media.pending.raw.media = tệp phương tiện gốc{ $slot1 }{ $value }

journal.window.transcripts.media.removal.import = bản ghi âm không được giữ khi bạn nhập

journal.window.transcripts.media.removal.missing.unrecorded.audio = âm thanh gốc của đoạn này bị thiếu và không có bản ghi việc xóa.

journal.window.transcripts.media.removal.missing.unrecorded.screen = tệp phương tiện màn hình gốc của đoạn này bị thiếu và không có bản ghi việc xóa.

journal.window.transcripts.media.removal.offload = bạn đã xóa{ $slot1 }{ $what }{ $slot2 }sau khi bản sao lưu đã sao chép

journal.window.transcripts.media.removal.owner = bạn đã xóa{ $slot1 }{ $what }

journal.window.transcripts.media.removal.owner.voice = nhật ký đã xóa{ $slot1 }{ $what }{ $slot2 }sau khi lưu lời nói của bạn

journal.window.transcripts.media.removal.policy = bạn đã xóa{ $slot1 }{ $what }{ $slot2 }theo cài đặt thời gian giữ của bạn

journal.window.transcripts.media.removal.unavailable = { $what }{ $slot1 }không còn trong nhật ký của bạn

journal.window.transcripts.media.screen.activity = hoạt động màn hình

journal.window.transcripts.media.screen.image = hình ảnh màn hình

journal.window.transcripts.media.size.audio = âm thanh{ $slot1 }{ $size }

journal.window.transcripts.media.size.photo = ảnh{ $slot1 }{ $size }

journal.window.transcripts.media.size.screen = màn hình{ $slot1 }{ $size }

journal.window.transcripts.media.trash.copy.desc.you.can.recover.it.there.until = bạn có thể lấy lại ở đó cho đến khi bị xóa hẳn.

journal.window.transcripts.media.trash.copy.link.open.trash = mở thùng rác

journal.window.transcripts.media.video.error.code = mã{ $slot1 }{ $code }

journal.window.transcripts.message.assistant = trợ lý

journal.window.transcripts.message.attached = đính kèm { $name }

journal.window.transcripts.message.cc.only = cc { $cc }

journal.window.transcripts.message.forwarded.from = chuyển tiếp từ { $author }

journal.window.transcripts.message.forwarded.heading = tin nhắn chuyển tiếp

journal.window.transcripts.message.open.document = mở tài liệu

journal.window.transcripts.message.possible.quote = có thể là trích dẫn

journal.window.transcripts.message.reply.to = trả lời { $author } · { $date }

journal.window.transcripts.message.reply.to.undated = trả lời { $author }

journal.window.transcripts.message.show.from.start = hiện từ đầu

journal.window.transcripts.message.to = gửi { $recipients }

journal.window.transcripts.message.to.cc = gửi { $recipients } · cc { $cc }

journal.window.transcripts.message.to.everyone = gửi mọi người

journal.window.transcripts.message.to.only = chỉ gửi { $recipient }

journal.window.transcripts.message.truncated = phần còn lại của tin nhắn này không được giữ lại.

journal.window.transcripts.message.truncated.chars = { $chars_quantity ->
   *[other] phần còn lại của tin nhắn này không được giữ lại (đã cắt { $chars } ký tự).
}

journal.window.transcripts.message.unknown = không rõ

journal.window.transcripts.message.words.before = { $words_quantity ->
   *[other] { $words } từ trước đoạn văn này
}

journal.window.transcripts.message.you = bạn

journal.window.transcripts.moment.nav.label = mục vào lúc này

journal.window.transcripts.moment.nav.position = { $current }/{ $total }

journal.window.transcripts.moment.stack.accessible = { $summary }, { $details }

journal.window.transcripts.moment.stack.items = { $count_quantity ->
   *[other] { $count } mục
}

journal.window.transcripts.moment.stack.photos = { $count_quantity ->
   *[other] { $count } ảnh
}

journal.window.transcripts.moment.stack.screenshots = { $count_quantity ->
   *[other] { $count } ảnh chụp màn hình
}

journal.window.transcripts.notice.age.days = { $count } ngày

journal.window.transcripts.notice.age.hours = { $count } giờ

journal.window.transcripts.notice.age.minutes = { $count } phút

journal.window.transcripts.option.label.choose.a.segment = chọn đoạn

journal.window.transcripts.owner.desc.no.observations.were.found.for.this = không có ghi nhận nào cho ngày này

journal.window.transcripts.owner.desc.now.pick.a.block.in.the = chọn một khối ở cột chi tiết để đọc

journal.window.transcripts.owner.desc.pick.part.of.the.day.on = chọn một phần của ngày bên trái, rồi chọn một khối ở phần chi tiết để đọc

journal.window.transcripts.owner.desc.reload.to.try.again = tải lại để thử lại.

journal.window.transcripts.owner.desc.something.went.wrong.decoding.the.screen = đã xảy ra sự cố khi giải mã dữ liệu màn hình. thử chọn lại đoạn đó.

journal.window.transcripts.owner.desc.something.went.wrong.loading.the.transcript = đã xảy ra sự cố khi tải bản chép lời. thử chọn lại đoạn đó hoặc làm mới trang.

journal.window.transcripts.owner.desc.this.segment.has.no.audio.content = đoạn này không có nội dung âm thanh

journal.window.transcripts.owner.desc.this.segment.has.no.imported.mentra = đoạn này không có dữ liệu đo từ xa nhập từ { $slot1 }

journal.window.transcripts.owner.desc.this.segment.has.no.page.content = đoạn này không có nội dung trang

journal.window.transcripts.owner.desc.this.segment.has.no.photos = đoạn này không có ảnh

journal.window.transcripts.owner.desc.this.segment.has.no.screen.observations = đoạn này không có ghi nhận màn hình

journal.window.transcripts.owner.desc.this.segment.has.no.transcript.content = đoạn này không có nội dung bản chép lời

journal.window.transcripts.owner.desc.try.again.in.a.moment = thử lại sau một lát

journal.window.transcripts.owner.heading.couldn.t.load.body.context = không tải được bối cảnh cơ thể

journal.window.transcripts.owner.heading.couldn.t.load.screen.entries = không tải được mục màn hình

journal.window.transcripts.owner.heading.couldn.t.load.this.segment = không tải được đoạn này

journal.window.transcripts.owner.heading.no.audio.entries = không có mục âm thanh

journal.window.transcripts.owner.heading.no.page.entries = không có mục trang

journal.window.transcripts.owner.heading.no.photos = không có ảnh

journal.window.transcripts.owner.heading.no.screen.entries = không có mục màn hình

journal.window.transcripts.owner.heading.no.signal.context = không có bối cảnh tín hiệu

journal.window.transcripts.owner.heading.no.transcript.entries = không có mục bản chép lời

journal.window.transcripts.owner.heading.nothing.here = không có gì ở đây

journal.window.transcripts.owner.heading.transcripts.couldn.t.be.loaded = không tải được bản chép lời.

journal.window.transcripts.owner.heading.your.day.at.a.glance = tổng quan ngày của bạn

journal.window.transcripts.owner.status.or.action.couldn.t.copy.stream.id = không sao chép được id luồng dữ liệu

journal.window.transcripts.owner.status.or.action.stream.id.copied = đã sao chép id luồng dữ liệu

journal.window.transcripts.photo.copy.captionlabel.your.note = ghi chú của bạn

journal.window.transcripts.photo.copy.descriptionlabel.generated.description = mô tả được tạo tự động

journal.window.transcripts.photo.copy.label.photo = ảnh

journal.window.transcripts.photo.copy.noprocessing.thinking.isn.t.set.up.yet = chưa thiết lập suy nghĩ nên ảnh này chưa được mô tả.

journal.window.transcripts.photo.copy.noprocessingaction.set.up.thinking = thiết lập suy nghĩ

journal.window.transcripts.photo.copy.pending = ảnh này chưa được mô tả. ảnh hôm nay được xử lý trước, rồi đến ảnh cũ hơn.

journal.window.transcripts.photo.copy.unavailable.this.photo.couldn.t.be.described = không mô tả được ảnh này. ảnh vẫn ở trong nhật ký của bạn.

journal.window.transcripts.photo.copy.uploadfallback.no.date.in.photo.placed.at = không có ngày trong ảnh · xếp theo thời điểm nhập

journal.window.transcripts.photo.copy.viewerlabel.photo.viewer = trình xem ảnh

journal.window.transcripts.preview.unavailable = không mở được ký ức này. kiểm tra ngày đó để xem có gì.

journal.window.transcripts.raw.json.summary = { $json_label } gốc, { $summary }

journal.window.transcripts.response.detail.day.not.found = không tìm thấy ngày

journal.window.transcripts.response.detail.day.stream.and.segment.name.one = ngày, luồng dữ liệu và đoạn xác định một đoạn duy nhất

journal.window.transcripts.response.detail.failed.to.create.analysis.marker.detail = không tạo được tệp đánh dấu phân tích:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.failed.to.start.analysis.detail = không bắt đầu phân tích được:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.file.not.found = không tìm thấy tệp

journal.window.transcripts.response.detail.invalid.day.format = định dạng ngày không hợp lệ

journal.window.transcripts.response.detail.invalid.delete.body = nội dung yêu cầu xóa không hợp lệ

journal.window.transcripts.response.detail.invalid.month.format = định dạng tháng không hợp lệ

journal.window.transcripts.response.detail.invalid.segment.in.the.set = đoạn không hợp lệ trong danh sách

journal.window.transcripts.response.detail.invalid.segment.key.format = định dạng khóa đoạn không hợp lệ

journal.window.transcripts.response.detail.invalid.segment.path = đường dẫn đoạn không hợp lệ

journal.window.transcripts.response.detail.invalid.stream.format = định dạng luồng dữ liệu không hợp lệ

journal.window.transcripts.response.detail.invalid.stretch.body = nội dung yêu cầu khoảng thời gian không hợp lệ

journal.window.transcripts.response.detail.modality.must.be.audio.screen.or = loại dữ liệu phải là { $slot1 }

journal.window.transcripts.response.detail.raw.media.is.no.longer.available = tệp phương tiện gốc không còn sẵn

journal.window.transcripts.response.detail.saying.who.said.a.line.needs = xác định người nói cho một câu cần chủ của nhật ký

journal.window.transcripts.response.detail.segment.directory.not.found = không tìm thấy thư mục đoạn

journal.window.transcripts.response.detail.segment.modality.is.already.analyzed = loại dữ liệu này của đoạn đã được phân tích

journal.window.transcripts.response.detail.segment.not.found = không tìm thấy đoạn

journal.window.transcripts.response.detail.source.and.sentence.id.name.the = nguồn và { $slot1 } xác định câu nói

journal.window.transcripts.response.detail.speaker.is.kind.owner.kind.person = người nói là { $slot1 }, { $slot2 } hoặc { $slot3 }

journal.window.transcripts.response.detail.the.delete.task.stopped = tác vụ xóa đã dừng

journal.window.transcripts.response.detail.the.preview.task.stopped = tác vụ xem trước đã dừng

journal.window.transcripts.response.detail.the.stretch.holds.no.segment = khoảng thời gian này không có đoạn nào

journal.window.transcripts.response.detail.the.stretch.task.stopped = tác vụ xử lý khoảng thời gian đã dừng

journal.window.transcripts.response.detail.unregistered.media.extension = đuôi tệp phương tiện chưa được khai báo

journal.window.transcripts.response.detail.workout.not.found = không tìm thấy buổi tập

journal.window.transcripts.response.error.analysis.couldn.t.run.because.the = không chạy được phân tích vì tệp phương tiện gốc không còn sẵn.

journal.window.transcripts.response.error.choose.days.or.less = chọn tối đa 31 ngày.

journal.window.transcripts.response.error.nothing.from.that.time.could.go = không có gì từ khoảng thời gian đó chuyển vào thùng rác được.

journal.window.transcripts.response.error.one.of.those.values.couldn.t = không dùng được một trong các giá trị đó.

journal.window.transcripts.response.error.only.you.can.say.who.said = chỉ bạn mới xác định được ai nói một câu.

journal.window.transcripts.response.error.reason.nothing.was.deleted = { $reason }. không có gì bị xóa.

journal.window.transcripts.response.error.that.action.isn.t.available.in = thao tác đó không dùng được ở trạng thái hiện tại.

journal.window.transcripts.response.error.that.day.couldn.t.be.used = không dùng được ngày đó.

journal.window.transcripts.response.error.that.delete.couldn.t.be.read = không đọc được yêu cầu xóa đó nên không có gì bị xóa.

journal.window.transcripts.response.error.that.file.couldn.t.be.read = không đọc được tệp đó.

journal.window.transcripts.response.error.that.file.isn.t.available = tệp đó không có sẵn.

journal.window.transcripts.response.error.that.month.couldn.t.be.used = không dùng được tháng đó.

journal.window.transcripts.response.error.that.path.couldn.t.be.used = không dùng được đường dẫn đó.

journal.window.transcripts.response.error.that.request.didn.t.finish = yêu cầu đó không chạy xong.

journal.window.transcripts.response.error.that.segment.or.stream.couldn.t = không dùng được đoạn hoặc luồng dữ liệu đó.

journal.window.transcripts.response.error.that.stretch.couldn.t.be.read = không đọc được khoảng thời gian đó nên không có gì bị xóa.

journal.window.transcripts.response.error.that.workout.isn.t.in.your = buổi tập đó không có trong nhật ký của bạn.

journal.window.transcripts.response.error.the.end.has.to.be.after = giờ kết thúc phải sau giờ bắt đầu.

journal.window.transcripts.response.error.who.said.that.line.couldn.t = không lưu được người đã nói câu đó.

journal.window.transcripts.response.error.your.journal.couldn.t.finish.that = nhật ký không hoàn tất được thao tác xóa đó. tải lại để kiểm tra.

journal.window.transcripts.response.error.your.journal.couldn.t.move.that = nhật ký không chuyển mục đó vào thùng rác được nên không có gì bị xóa.

journal.window.transcripts.response.error.your.journal.couldn.t.move.that.variant2 = nhật ký không chuyển mục đó vào thùng rác được.

journal.window.transcripts.response.error.your.journal.couldn.t.read.what = nhật ký không đọc được thao tác xóa đó sẽ tác động đến gì.

journal.window.transcripts.response.set.member.failed = nhật ký không chuyển mục đó vào thùng rác được.

journal.window.transcripts.response.set.member.held = { $reason }.

journal.window.transcripts.response.set.member.missing = đoạn đó không có trong nhật ký của bạn.

journal.window.transcripts.screenshot.copy.j1.screenshot = ảnh chụp màn hình

journal.window.transcripts.screenshot.copy.j3.the.text.in.this.screenshot.isn = chữ trong ảnh chụp màn hình này chưa tìm kiếm được. ảnh hôm nay được xử lý trước, rồi đến ảnh cũ hơn.

journal.window.transcripts.screenshot.copy.j4.screenshots = ảnh chụp màn hình

journal.window.transcripts.screenshot.copy.j5.screenshot = ảnh chụp màn hình

journal.window.transcripts.screenshot.copy.j6.action.set.up.thinking = thiết lập suy nghĩ

journal.window.transcripts.screenshot.copy.j6.thinking.isn.t.set.up.yet = chưa thiết lập suy nghĩ nên chưa thể đưa chữ trong ảnh chụp màn hình này vào tìm kiếm.

journal.window.transcripts.screenshot.copy.j7.the.text.in.this.screenshot.couldn = không thể đưa chữ trong ảnh chụp màn hình này vào tìm kiếm. ảnh chụp màn hình vẫn ở trong nhật ký của bạn.

journal.window.transcripts.section.heading.body.context = bối cảnh cơ thể

journal.window.transcripts.section.heading.location = vị trí

journal.window.transcripts.section.heading.transcripts = bản chép lời

journal.window.transcripts.segment.range.entries = { $entries_quantity ->
   *[other] { $range } · { $entries } mục
}

journal.window.transcripts.show.everything = tất cả

journal.window.transcripts.show.label = hiển thị

journal.window.transcripts.show.left.out = { $conversations_quantity ->
   *[other] { $conversations } cuộc trò chuyện chỉ hiện trong { $everything_start }tất cả{ $everything_end }: nhật ký không biết cuộc trò chuyện là nói hay viết.
}

journal.window.transcripts.show.messages = tin nhắn

journal.window.transcripts.show.transcripts = bản chép lời

journal.window.transcripts.signals.calendar.hidden.count = { $quantity ->
   *[other] đã ẩn thêm { $count } sự kiện trên lịch sau khi lọc trùng ở chế độ xem gọn này
}

journal.window.transcripts.signals.calendar.repeated = { $visits_quantity ->
   *[other] { $range } · gặp { $visits } lần
}

journal.window.transcripts.signals.no = không

journal.window.transcripts.signals.row.accuracy = độ chính xác

journal.window.transcripts.signals.row.button = nút

journal.window.transcripts.signals.row.camera = camera

journal.window.transcripts.signals.row.camera.resolution = độ phân giải camera

journal.window.transcripts.signals.row.charging = đang sạc

journal.window.transcripts.signals.row.latest = mới nhất

journal.window.transcripts.signals.row.latitude = vĩ độ

journal.window.transcripts.signals.row.level = mức

journal.window.transcripts.signals.row.longitude = kinh độ

journal.window.transcripts.signals.row.microphone = micrô

journal.window.transcripts.signals.row.raw.rows = dòng gốc

journal.window.transcripts.signals.row.speaker = loa

journal.window.transcripts.signals.row.unique.events = sự kiện duy nhất

journal.window.transcripts.signals.row.updates = lượt cập nhật

journal.window.transcripts.signals.row.video.recording = quay video

journal.window.transcripts.signals.row.wifi = Wi-Fi

journal.window.transcripts.signals.section.calendar.snapshot = bản chụp lịch

journal.window.transcripts.signals.section.device.capabilities = khả năng của thiết bị

journal.window.transcripts.signals.section.glasses.battery = pin kính

journal.window.transcripts.signals.section.location = vị trí

journal.window.transcripts.signals.yes = có

journal.window.transcripts.social.alt.none = không có văn bản thay thế

journal.window.transcripts.social.alt.prefix = văn bản thay thế: { $alt }

journal.window.transcripts.social.article.meta.only = bản ghi công khai chỉ có tiêu đề và thông tin chi tiết của bài viết. không có toàn văn bài viết.

journal.window.transcripts.social.article.rich.unsupported = văn bản của bài viết này có định dạng mà nhật ký chưa đọc được; chỉ đưa vào tiêu đề và thông tin chi tiết.

journal.window.transcripts.social.att.missing = tệp đính kèm không có sẵn từ máy chủ tài khoản

journal.window.transcripts.social.att.pending = tệp đính kèm vẫn đang đến

journal.window.transcripts.social.att.unsupported = loại tệp đính kèm chưa được hỗ trợ

journal.window.transcripts.social.cw.hide = ẩn

journal.window.transcripts.social.cw.note = lưu ý nội dung: { $labels }

journal.window.transcripts.social.cw.show = hiện

journal.window.transcripts.social.edited = cập nhật { $when }

journal.window.transcripts.social.filter.all = tất cả

journal.window.transcripts.social.filter.label = Bluesky và Atmosphere

journal.window.transcripts.social.filter.reactions = tương tác

journal.window.transcripts.social.filter.writing = chỉ bài viết

journal.window.transcripts.social.kind.article = bài viết Standard.site

journal.window.transcripts.social.kind.like = đã thích

journal.window.transcripts.social.kind.post = bài đăng Bluesky

journal.window.transcripts.social.kind.quote = bài trích dẫn Bluesky

journal.window.transcripts.social.kind.reply = bài trả lời Bluesky

journal.window.transcripts.social.kind.repost = đã đăng lại

journal.window.transcripts.social.kind.whitewind.article = bài viết WhiteWind

journal.window.transcripts.social.liked.by = { $account } đã thích

journal.window.transcripts.social.no.text = không có nội dung chữ

journal.window.transcripts.social.open.article = mở bài viết gốc

journal.window.transcripts.social.open.bluesky = mở trên Bluesky

journal.window.transcripts.social.open.current = mở bài đăng hiện tại

journal.window.transcripts.social.open.local = xem trong nhật ký của bạn

journal.window.transcripts.social.open.original = mở bài gốc

journal.window.transcripts.social.open.parent = mở bài gốc trên Bluesky

journal.window.transcripts.social.originally.by = tác giả gốc: { $author }

journal.window.transcripts.social.parent.missing = đang trả lời một bài đăng không có trong nhật ký của bạn

journal.window.transcripts.social.published.by = do { $account } đăng

journal.window.transcripts.social.removed.upstream = bài gốc sau đó đã bị gỡ khỏi tài khoản của bạn; nhật ký đã giữ bản sao này.

journal.window.transcripts.social.reposted.by = { $account } đã đăng lại

journal.window.transcripts.social.row.like = bạn đã thích một bài đăng

journal.window.transcripts.social.row.like.author = bạn đã thích một bài đăng của { $author }

journal.window.transcripts.social.row.repost = bạn đã đăng lại một bài đăng

journal.window.transcripts.social.row.repost.author = bạn đã đăng lại một bài đăng của { $author }

journal.window.transcripts.social.target.newer = nhật ký của bạn có phiên bản mới hơn của bài đăng này; phiên bản gốc được nhắc tới ở đây không có sẵn.

journal.window.transcripts.social.target.redacted = bài đăng được nhắc tới không nằm trong màn hình này.

journal.window.transcripts.social.target.unavailable = bài đăng được nhắc tới không có trong nhật ký của bạn.

journal.window.transcripts.social.thread.heading = chuỗi bài ({ $count } bài đăng trong nhật ký của bạn)

journal.window.transcripts.social.trash.note = không có gì trên Bluesky hay tài khoản của bạn thay đổi. các mục đã gỡ sẽ không quay lại khi đồng bộ sau, kể cả sau khi bị xóa hẳn.

journal.window.transcripts.social.unliked.upstream = sau đó đã bỏ thích trên Bluesky; nhật ký đã giữ mục này.

journal.window.transcripts.social.unreposted.upstream = bài đăng lại sau đó đã bị gỡ trên Bluesky; nhật ký đã giữ mục này.

journal.window.transcripts.social.written.by = tác giả: { $byline }

journal.window.transcripts.speaker.chip.maybe.name = có thể là { $speaker_name }?

journal.window.transcripts.speaker.chip.maybe.owner = có thể là bạn?

journal.window.transcripts.speaker.chip.probable.name = có lẽ là { $speaker_name }

journal.window.transcripts.speaker.chip.probable.owner = có lẽ là bạn

journal.window.transcripts.speaker.chip.voice.number = giọng nói { $voice_number }

journal.window.transcripts.speaker.copy.action.unavailable = không đổi người nói được

journal.window.transcripts.speaker.copy.already.correct = đã đặt sẵn

journal.window.transcripts.speaker.copy.assign.label = thêm người nói

journal.window.transcripts.speaker.copy.change.label = đổi người nói

journal.window.transcripts.speaker.copy.confidence.high = độ tin cậy cao

journal.window.transcripts.speaker.copy.confidence.unknown = không có độ tin cậy

journal.window.transcripts.speaker.copy.correct.busy = tệp người nói đang bận

journal.window.transcripts.speaker.copy.correct.retry = thử đổi người nói lại

journal.window.transcripts.speaker.copy.hedge.maybe = có thể là { $slot1 }?

journal.window.transcripts.speaker.copy.hedge.probable = có lẽ là { $slot1 }

journal.window.transcripts.speaker.copy.line.changed = câu này đã thay đổi từ khi hiển thị. tải lại để xem bản mới nhất.

journal.window.transcripts.speaker.copy.line.only = chỉ câu này

journal.window.transcripts.speaker.copy.line.only.body = câu trả lời của bạn chỉ áp dụng cho câu này, không áp dụng cho giọng nói. để dạy nhật ký nhận một giọng nói hoặc dọn dẹp các giọng nói đã biết, vào { $slot1 }.

journal.window.transcripts.speaker.copy.line.only.link = người nói

journal.window.transcripts.speaker.copy.line.owner = nhật ký chưa biết người nào là bạn nên chưa thể gắn nhãn câu nói là của bạn.

journal.window.transcripts.speaker.copy.line.person = không chọn được người đó. chọn người khác, hoặc người bạn không biết.

journal.window.transcripts.speaker.copy.line.refused = không lưu được câu trả lời đó

journal.window.transcripts.speaker.copy.line.source = câu này không nhận câu trả lời về người nói

journal.window.transcripts.speaker.copy.line.unreadable = không đọc được các câu trả lời trước của bạn về người nói ở đây nên chưa lưu câu trả lời này

journal.window.transcripts.speaker.copy.margin.acoustic = gần khớp giọng nói

journal.window.transcripts.speaker.copy.margin.owner = gần khớp giọng của bạn

journal.window.transcripts.speaker.copy.no.embedding = không có mẫu giọng nói

journal.window.transcripts.speaker.copy.owner.identity.required = đặt danh tính của bạn trước khi gắn thẻ chính bạn

journal.window.transcripts.speaker.copy.owner.name = bạn

journal.window.transcripts.speaker.copy.owner.set = câu trả lời của bạn

journal.window.transcripts.speaker.copy.owner.too.close = giọng nói đó quá giống giọng của bạn nên không lưu được ở đó

journal.window.transcripts.speaker.copy.owner.unknown.chip = người bạn không biết

journal.window.transcripts.speaker.copy.picker.empty = chưa có ai trong nhật ký của bạn

journal.window.transcripts.speaker.copy.picker.guess = quay lại phỏng đoán của nhật ký

journal.window.transcripts.speaker.copy.picker.no.results = không có ai khớp

journal.window.transcripts.speaker.copy.picker.owner = tôi

journal.window.transcripts.speaker.copy.picker.search.placeholder = tìm một người

journal.window.transcripts.speaker.copy.picker.title = chọn người nói

journal.window.transcripts.speaker.copy.picker.unknown = người tôi không biết

journal.window.transcripts.speaker.copy.propagation.dismiss = bỏ qua

journal.window.transcripts.speaker.copy.someone.else = dạy nhận giọng nói này…

journal.window.transcripts.speaker.copy.unknown.chip = giọng nói không rõ

journal.window.transcripts.speaker.copy.voice.assistive = một giọng nói chưa đặt tên ở mọi nơi có số này

journal.window.transcripts.speaker.copy.voice.chip = giọng nói { $slot1 }

journal.window.transcripts.speaker.copy.voice.named.assistive = khớp giọng nói bạn đã đặt tên

journal.window.transcripts.speaker.copy.voice.named.count = { $slot1 } câu nói hiện hiển thị tên này

journal.window.transcripts.speaker.copy.voice.named.one = 1 câu nói hiện hiển thị tên này

journal.window.transcripts.speaker.copy.voice.scope = mọi nơi giọng nói này xuất hiện

journal.window.transcripts.speaker.copy.voice.scope.note = không hoàn tác được

journal.window.transcripts.speaker.line.only.help = câu trả lời của bạn chỉ áp dụng cho câu này, không áp dụng cho giọng nói. để dạy nhật ký nhận một giọng nói hoặc dọn dẹp các giọng nói đã biết, vào { $link_start }người nói{ $link_end }.

journal.window.transcripts.speaker.named.sentences = { $sentences_quantity ->
   *[other] { $sentences } câu nói hiện hiển thị tên này
}

journal.window.transcripts.speaker.offer.action.counted = đặt tên cả { $count } câu là "{ $person_name }"

journal.window.transcripts.speaker.offer.action.one = đặt tên câu này là "{ $person_name }"

journal.window.transcripts.speaker.offer.action.uncounted = đặt tên các câu khớp là "{ $person_name }"

journal.window.transcripts.speaker.offer.body.many.lines = { $recordings_quantity ->
   *[other] còn { $lines_count } câu chưa đặt tên khác trong { $recordings_count } bản ghi âm nghe giống giọng nói này. đặt tên tất cả sẽ không hoàn tác được và lưu giọng nói này cho các bản ghi âm sau.
}

journal.window.transcripts.speaker.offer.body.one.line = còn 1 câu chưa đặt tên nghe giống giọng nói này. đặt tên sẽ không hoàn tác được và lưu giọng nói này cho các bản ghi âm sau.

journal.window.transcripts.speaker.offer.body.uncounted = các câu chưa đặt tên khác trong nhật ký của bạn nghe giống giọng nói này. đặt tên tất cả sẽ không hoàn tác được và lưu giọng nói này cho các bản ghi âm sau.

journal.window.transcripts.speaker.offer.dismiss = chỉ câu này

journal.window.transcripts.speaker.offer.fold.body = các bài tổng hợp hoạt động từ hôm nay và 7 ngày qua sẽ cập nhật theo; bài cũ hơn giữ nguyên.

journal.window.transcripts.speaker.offer.fold.summary = chuyện gì xảy ra với các bài tổng hợp hoạt động

journal.window.transcripts.speaker.offer.title = đã gắn nhãn câu này là "{ $person_name }"

journal.window.transcripts.speaker.voice.named.receipt = { $quantity ->
   *[other] đã đặt tên { $count } câu là "{ $person_name }" và lưu giọng nói này. các hoạt động trong 7 ngày qua đang cập nhật.
}

journal.window.transcripts.speaker.voice.only.action.counted = { $quantity ->
   *[other] đặt tên { $count } câu
}

journal.window.transcripts.speaker.voice.only.action.uncounted = đặt tên các câu khớp

journal.window.transcripts.speaker.voice.only.body.counted = { $recordings_quantity ->
   *[other] không hoàn tác được. thao tác này gắn nhãn { $lines_count } câu chưa đặt tên trong { $recordings_count } bản ghi âm là "{ $person_name }" và lưu giọng nói này cho các bản ghi âm sau.
}

journal.window.transcripts.speaker.voice.only.body.one.line = không hoàn tác được. thao tác này gắn nhãn 1 câu chưa đặt tên là "{ $person_name }" và lưu giọng nói này cho các bản ghi âm sau.

journal.window.transcripts.speaker.voice.only.body.uncounted = không hoàn tác được. thao tác này gắn nhãn các câu chưa đặt tên khớp giọng nói này là "{ $person_name }" và lưu giọng nói này cho các bản ghi âm sau.

journal.window.transcripts.speaker.voice.only.cancel = hủy

journal.window.transcripts.speaker.voice.only.title.counted = { $quantity ->
   *[other] đặt tên { $count } câu khớp là "{ $person_name }"?
}

journal.window.transcripts.speaker.voice.only.title.uncounted = đặt tên các câu khớp là "{ $person_name }"?

journal.window.transcripts.speaker.warning.ambiguous = nguồn nhãn người nói chưa rõ nghĩa cho đoạn này

journal.window.transcripts.speaker.warning.unavailable = không có sẵn nhãn người nói cho đoạn này

journal.window.transcripts.speaker.warning.unreadable = không đọc được câu trả lời của bạn về người nói nên đoạn này không nêu tên ai

journal.window.transcripts.speech.bound.language = ngôn ngữ nói: { $language }

journal.window.transcripts.speech.origin.override = đã đổi cho bản ghi âm này

journal.window.transcripts.speech.provenance.hindi.script.note = các từ tiếng Anh trong lời nói bằng { $language } hiển thị bằng chữ Devanagari theo cách phát âm.

journal.window.transcripts.speech.provenance.language = ngôn ngữ nói: { $language }

journal.window.transcripts.speech.provenance.summary = chi tiết chép lời

journal.window.transcripts.speech.provenance.timing.segment = khi phát sẽ nhảy tới đầu bản ghi âm này.

journal.window.transcripts.speech.provenance.timing.token.starts = khi phát sẽ nhảy tới đầu mỗi câu nói.

journal.window.transcripts.speech.provenance.timing.word.bounds = khi phát sẽ nhảy tới từng câu nói, có lưu thời gian theo từng từ.

journal.window.transcripts.speech.retarget.cancel = giữ { $current_language }

journal.window.transcripts.speech.retarget.error.already.analyzed = bản ghi âm này đã chép lời xong trước khi thay đổi của bạn tới nơi nên bản chép lời giữ nguyên.

journal.window.transcripts.speech.retarget.error.changed = bản ghi âm này đã thay đổi khi bạn đang sửa. đã làm mới theo trạng thái mới nhất.

journal.window.transcripts.speech.retarget.error.missing.original = âm thanh gốc không còn sẵn nên không cập nhật được bản ghi âm này.

journal.window.transcripts.speech.retarget.error.refresh.failed = không làm mới được trạng thái mới nhất của bản ghi âm này. thử lại sau một lát.

journal.window.transcripts.speech.retarget.lane.confidential = việc chép lời âm thanh đang đặt sang xử lý bảo mật. âm thanh gốc vẫn có sẵn.

journal.window.transcripts.speech.retarget.lane.disabled = âm thanh gốc vẫn có sẵn. tính năng chép lời hiện không chạy nên bản ghi âm này sẽ chờ cho đến khi tính năng đó chạy.

journal.window.transcripts.speech.retarget.lane.local = việc chép lời âm thanh đang đặt trên máy tính chạy nhật ký của bạn. âm thanh gốc vẫn có sẵn.

journal.window.transcripts.speech.retarget.language.label = ngôn ngữ cho bản ghi âm này

journal.window.transcripts.speech.retarget.saved = đã cập nhật bản ghi âm này sang { $language }. mặc định của nhật ký không đổi.

journal.window.transcripts.speech.retarget.scope = chỉ đổi bản ghi âm này. mặc định của nhật ký vẫn là { $default_language }.

journal.window.transcripts.speech.retarget.scope.generic = chỉ đổi bản ghi âm này. mặc định của nhật ký không đổi.

journal.window.transcripts.speech.retarget.size.note.model.only = nếu chưa cài { $language } và được phép tự động tải xuống { $language }, máy tính chạy nhật ký của bạn sẽ tải khoảng { $model_size } tệp mô hình cộng với trình trợ giúp nhận dạng lời nói trên máy.

journal.window.transcripts.speech.retarget.size.note.total = nếu chưa cài { $language } và được phép tự động tải xuống { $language }, máy tính chạy nhật ký của bạn sẽ tải khoảng { $total_size } tệp nhận dạng lời nói.

journal.window.transcripts.speech.retarget.size.note.zero.extra = { $language } dùng tệp nhận dạng lời nói đã có sẵn trên máy tính chạy nhật ký của bạn, không cần tải thêm.

journal.window.transcripts.speech.retarget.source.label = nguồn âm thanh

journal.window.transcripts.speech.retarget.submit = dùng { $language } cho bản ghi âm này

journal.window.transcripts.speech.retarget.trigger = đổi ngôn ngữ cho bản ghi âm này

journal.window.transcripts.speech.wait.downloading.body = máy tính chạy nhật ký của bạn đang tải tệp nhận dạng lời nói { $language } ({ $received }/{ $total }). bản ghi âm có thể phát lại bên trên và sẽ tự động chép lời khi sẵn sàng.

journal.window.transcripts.speech.wait.downloading.heading = đang chờ tệp nhận dạng lời nói { $language }

journal.window.transcripts.speech.wait.downloading.preparing = máy tính chạy nhật ký của bạn đang chuẩn bị tệp nhận dạng lời nói { $language }. bản ghi âm có thể phát lại bên trên và sẽ tự động chép lời khi sẵn sàng.

journal.window.transcripts.speech.wait.downloading.received.only = máy tính chạy nhật ký của bạn đang tải tệp nhận dạng lời nói { $language } (đã tải { $received }). bản ghi âm có thể phát lại bên trên và sẽ tự động chép lời khi sẵn sàng.

journal.window.transcripts.speech.wait.failed.body = có sự cố đã làm dừng việc thiết lập { $language } trên máy tính chạy nhật ký của bạn. mở cài đặt chép lời để thử lại.

journal.window.transcripts.speech.wait.failed.heading = không chuẩn bị được tệp nhận dạng lời nói { $language }

journal.window.transcripts.speech.wait.hosted.unavailable.body.can.local = bản ghi âm này vẫn ở trong nhật ký của bạn và không được gửi ra ngoài. để chép lời { $language } trên máy tính chạy nhật ký của bạn, tắt "chép lời âm thanh trên dịch vụ" trong màn hình suy nghĩ.

journal.window.transcripts.speech.wait.hosted.unavailable.body.no.local = xử lý bảo mật không thể chép lời { $language } nên bản ghi âm này vẫn ở trong nhật ký của bạn và không được gửi ra ngoài.

journal.window.transcripts.speech.wait.hosted.unavailable.heading = xử lý bảo mật không chép lời { $language }

journal.window.transcripts.speech.wait.lane.disabled.body = bản ghi âm này vẫn ở trong nhật ký của bạn. kiểm tra cài đặt chép lời hoặc suy nghĩ để chọn cách chép lời âm thanh.

journal.window.transcripts.speech.wait.lane.disabled.heading = tính năng chép lời hiện không chạy

journal.window.transcripts.speech.wait.low.disk.body = cần khoảng { $required } trống để cài tệp nhận dạng lời nói { $language } (hiện còn { $free } trống). giải phóng dung lượng trên máy tính đó, rồi thử lại trong cài đặt chép lời.

journal.window.transcripts.speech.wait.low.disk.heading = không đủ dung lượng trên máy tính chạy nhật ký của bạn

journal.window.transcripts.speech.wait.manual.body = nhật ký này đã tắt tự động tải xuống gói nhận dạng lời nói. cài { $language } trong cài đặt chép lời để chép lời bản ghi âm này.

journal.window.transcripts.speech.wait.manual.heading = đang chờ tệp nhận dạng lời nói { $language }

journal.window.transcripts.speech.wait.metered.body = máy tính chạy nhật ký của bạn đang dùng kết nối có giới hạn dữ liệu nên việc tải { $language } đã tạm dừng. tải xuống sẽ tự chạy khi có mạng không giới hạn dữ liệu, hoặc bạn có thể bắt đầu trong cài đặt chép lời.

journal.window.transcripts.speech.wait.metered.heading = đang chờ kết nối không giới hạn dữ liệu

journal.window.transcripts.speech.wait.missing.original.purged = âm thanh gốc không có sẵn trong nhật ký của bạn nên không thể chép lời bản ghi âm này.

journal.window.transcripts.speech.wait.missing.original.purged.heading = âm thanh gốc không có sẵn

journal.window.transcripts.speech.wait.missing.original.trash = âm thanh gốc của bản ghi âm này đang ở thùng rác. lấy lại từ thùng rác trước khi chép lời.

journal.window.transcripts.speech.wait.missing.original.trash.heading = âm thanh gốc đang ở thùng rác

journal.window.transcripts.speech.wait.not.offered.yet.body = bản ghi âm này vẫn ở trong nhật ký của bạn. trong lúc chờ, bản ghi âm không được gửi ra ngoài để chép lời. khi tính năng chép lời { $language } sẵn sàng cho nhật ký của bạn, bản ghi âm sẽ tự động được chép lời. nếu trong đó nói ngôn ngữ khác, chọn ngôn ngữ đó bên dưới.

journal.window.transcripts.speech.wait.not.offered.yet.heading = đang chờ chép lời { $language }

journal.window.transcripts.speech.wait.offline.body = việc tải { $language } đã tạm dừng vì máy tính chạy nhật ký của bạn không kết nối được tới updates.solstone.app (đã lưu { $saved }). nhật ký sẽ tự động thử lại.

journal.window.transcripts.speech.wait.offline.body.zero.saved = việc tải { $language } đã tạm dừng vì máy tính chạy nhật ký của bạn không kết nối được tới updates.solstone.app. nhật ký sẽ tự động thử lại.

journal.window.transcripts.speech.wait.offline.heading = đang chờ thử tải lại { $language }

journal.window.transcripts.speech.wait.suppressed.body = đã gỡ hoặc hủy { $language } cho nhật ký này. cài trong cài đặt chép lời để chép lời bản ghi âm này, hoặc chọn ngôn ngữ khác cho bản ghi âm này bên dưới.

journal.window.transcripts.speech.wait.suppressed.heading = đã tắt tệp nhận dạng lời nói { $language } cho nhật ký này

journal.window.transcripts.speech.wait.target.unsupported.body = bản ghi âm này vẫn ở trong nhật ký của bạn. bạn có thể chọn ngôn ngữ khác cho bản ghi âm này bên dưới hoặc chuyển nhật ký sang máy tính được hỗ trợ.

journal.window.transcripts.speech.wait.target.unsupported.heading = máy tính chạy nhật ký của bạn không thể chép lời { $language } trên máy

journal.window.transcripts.speech.wait.unknown.body = hiện không đọc được trạng thái trên máy của { $language } trên máy tính chạy nhật ký của bạn. bản ghi âm này vẫn ở trong nhật ký cho đến khi kiểm tra được trạng thái.

journal.window.transcripts.speech.wait.unknown.heading = không kiểm tra được tệp nhận dạng lời nói { $language }

journal.window.transcripts.speech.wait.unsupported.language.body = bản ghi âm này vẫn ở trong nhật ký của bạn và không được gửi ra ngoài. bạn có thể chọn ngôn ngữ khác cho bản ghi âm này bên dưới.

journal.window.transcripts.speech.wait.unsupported.language.heading = không có chép lời { $language }

journal.window.transcripts.speech.wait.verifying.body = máy tính chạy nhật ký của bạn đang xác minh tệp tải xuống trước khi chép lời bản ghi âm này.

journal.window.transcripts.speech.wait.verifying.heading = đang kiểm tra tệp nhận dạng lời nói { $language }

journal.window.transcripts.state.action.move.to.trash = chuyển đoạn vào thùng rác

journal.window.transcripts.state.action.open.backup = mở trạng thái sao lưu

journal.window.transcripts.state.empty.image.desc = nhật ký đã kiểm tra ảnh này và không thấy chi tiết nào để thêm.

journal.window.transcripts.state.empty.no.audio.desc = tệp âm thanh này không có tiếng phát được nên thử lại cũng không có tác dụng.

journal.window.transcripts.state.empty.no.frames.desc = tệp phương tiện màn hình này không có khung hình đọc được nên thử lại cũng không có tác dụng.

journal.window.transcripts.state.empty.no.speech.desc = nhật ký đã kiểm tra bản ghi âm này và không thấy lời nói nào.

journal.window.transcripts.state.empty.other.desc = nhật ký đã kiểm tra đoạn này và không thấy gì để thêm.

journal.window.transcripts.state.empty.screen.desc = nhật ký đã kiểm tra tệp phương tiện màn hình này và không thấy gì để mô tả.

journal.window.transcripts.state.failed.final.audio.desc = tệp âm thanh bị hỏng nên thử lại cũng không có tác dụng.

journal.window.transcripts.state.failed.final.audio.part = không chuyển được một phần âm thanh của bản ghi âm này thành chữ. nhật ký sẽ không thử lại.

journal.window.transcripts.state.failed.final.exhausted.desc = không xử lý được đoạn này sau nhiều lần thử.

journal.window.transcripts.state.failed.final.no.audio.stream.desc = tệp này không có rãnh âm thanh nên thử lại cũng không có tác dụng.

journal.window.transcripts.state.failed.final.other.desc = tệp này bị hỏng nên thử lại cũng không có tác dụng.

journal.window.transcripts.state.failed.final.screen.desc = tệp phương tiện màn hình bị hỏng nên thử lại cũng không có tác dụng.

journal.window.transcripts.state.failed.final.screen.part = không mô tả được một phần nội dung trên màn hình trong bản ghi âm này. nhật ký sẽ không thử lại.

journal.window.transcripts.status.text.hide.location.segments = ẩn các đoạn vị trí

journal.window.transcripts.status.text.raw.json = { $slot1 } gốc

journal.window.transcripts.status.text.screen.image = hình ảnh màn hình

journal.window.transcripts.status.text.untitled.event = sự kiện chưa đặt tên

journal.window.transcripts.stretch.copy.backwards.the.end.has.to.be.after = giờ kết thúc phải sau giờ bắt đầu.

journal.window.transcripts.stretch.copy.button.delete.a.stretch.of.time = xóa một khoảng thời gian

journal.window.transcripts.stretch.copy.checking.checking.what.s.in.your.journal = đang kiểm tra những gì có trong nhật ký từ lúc đó…

journal.window.transcripts.stretch.copy.emptyleft.nothing.from.that.time.can.go = không có gì từ khoảng thời gian đó chuyển vào thùng rác được.

journal.window.transcripts.stretch.copy.emptynone.your.journal.has.nothing.from.that = nhật ký của bạn không có gì từ khoảng thời gian đó.

journal.window.transcripts.stretch.copy.failed.couldn.t.check.what.s.in = không kiểm tra được những gì có trong nhật ký từ lúc đó.

journal.window.transcripts.stretch.copy.from.from = từ

journal.window.transcripts.stretch.copy.heading.this.segment.is.in.the.trash = đoạn này đang ở thùng rác

journal.window.transcripts.stretch.copy.message.it.s.back.in.your.journal = đã quay lại nhật ký của bạn.

journal.window.transcripts.stretch.copy.message.it.s.still.moving.into.the = vẫn đang chuyển vào thùng rác. thử lại từ đó sau khi xong.

journal.window.transcripts.stretch.copy.message.nothing.from.that.time.could.go = không có gì từ khoảng thời gian đó chuyển vào thùng rác được.

journal.window.transcripts.stretch.copy.message.part.of.it.comes.from.an = một phần đến từ bản nhập đang ở thùng rác. lấy lại bản nhập đó trước.

journal.window.transcripts.stretch.copy.message.some.of.it.couldn.t.be = không chuyển được một phần nên vẫn còn trong nhật ký của bạn. xóa lại khoảng thời gian này để chuyển phần còn lại.

journal.window.transcripts.stretch.copy.retry.try.again = thử lại

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that = không lấy lại được

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that.yet = chưa lấy lại được

journal.window.transcripts.stretch.copy.title.nothing.was.moved = chưa chuyển mục nào

journal.window.transcripts.stretch.copy.to.to = đến

journal.window.transcripts.stretch.copy.toolong.choose.days.or.less = chọn tối đa 31 ngày.

journal.window.transcripts.stretch.copy.waits.rest = một phần vẫn còn trong nhật ký của bạn vì đang có bản nhập hoặc thao tác xóa khác chạy. xóa lại khoảng thời gian này sau khi xong.

journal.window.transcripts.stretch.delete.start.label = xóa một khoảng thời gian, bắt đầu từ { $day }

journal.window.transcripts.stretch.receipt.erase.range = đã xóa hẳn { $date_range } khỏi nhật ký của bạn

journal.window.transcripts.stretch.receipt.erase.when = { $when ->
    [today] sẽ bị xóa hẳn hôm nay nếu bạn không lấy lại.
    [tomorrow] sẽ bị xóa hẳn ngày mai nếu bạn không lấy lại.
   *[date] sẽ bị xóa hẳn vào { $erase_day } nếu bạn không lấy lại.
}

journal.window.transcripts.stretch.receipt.move.range = đã chuyển { $date_range } vào thùng rác

journal.window.transcripts.stretch.receipt.recover.range = đã lấy lại { $date_range }

journal.window.transcripts.stretch.removed.erase.when = { $when ->
    [today] sẽ bị xóa hẳn hôm nay nếu bạn không lấy lại.
    [tomorrow] sẽ bị xóa hẳn ngày mai nếu bạn không lấy lại.
   *[date] sẽ bị xóa hẳn vào { $erase_day } nếu bạn không lấy lại.
}

journal.window.transcripts.stretch.removed.range.and.when = { $when ->
    [today] đã chuyển cùng mọi thứ từ { $date_range }, và chỉ quay lại cùng toàn bộ khoảng đó. sẽ bị xóa hẳn hôm nay nếu bạn không lấy lại.
    [tomorrow] đã chuyển cùng mọi thứ từ { $date_range }, và chỉ quay lại cùng toàn bộ khoảng đó. sẽ bị xóa hẳn ngày mai nếu bạn không lấy lại.
   *[date] đã chuyển cùng mọi thứ từ { $date_range }, và chỉ quay lại cùng toàn bộ khoảng đó. sẽ bị xóa hẳn vào { $erase_day } nếu bạn không lấy lại.
}

journal.window.transcripts.tab.names = tên

journal.window.transcripts.tab.screen.text = chữ trên màn hình

journal.window.transcripts.tab.signals = tín hiệu

journal.window.transcripts.tab.transcript = bản chép lời

journal.window.transcripts.terminal.empty = mục terminal này không có văn bản.

journal.window.transcripts.text.loading.body.context = đang tải bối cảnh cơ thể…

journal.window.transcripts.text.loading.screen.entries = đang tải mục màn hình…

journal.window.transcripts.text.loading.segment = đang tải đoạn…

journal.window.transcripts.text.loading.this.day = đang tải ngày này…

journal.window.transcripts.timeline.day.range = dòng thời gian trong ngày ({ $start_time } đến { $end_time })

journal.window.transcripts.timeline.detail.range = dòng thời gian chi tiết ({ $start_time } đến { $end_time })

journal.window.transcripts.timeline.duration.minute = { $quantity ->
   *[other] { $minutes } phút
}

journal.window.transcripts.timeline.midnight = nửa đêm

journal.window.transcripts.timeline.segment.accessible = đoạn { $details }

journal.window.transcripts.timeline.segment.start = đoạn{ $slot1 }{ $time }

journal.window.transcripts.tooltip.close.esc = đóng (esc)

journal.window.transcripts.tooltip.delete.segment = xóa đoạn

journal.window.transcripts.tooltip.drag.to.adjust.end = kéo để chỉnh giờ kết thúc

journal.window.transcripts.tooltip.drag.to.adjust.start = kéo để chỉnh giờ bắt đầu

journal.window.transcripts.tooltip.next.frame.right.arrow = khung hình sau (mũi tên phải)

journal.window.transcripts.tooltip.previous.frame.left.arrow = khung hình trước (mũi tên trái)

journal.window.transcripts.transaction.failed = nhật ký không tóm tắt được các giao dịch này.

journal.window.transcripts.transaction.mixed = không rõ thời gian cho một số giao dịch

journal.window.transcripts.transaction.retry = không tải được các giao dịch này. đóng rồi mở lại chi tiết để thử lại.

journal.window.transcripts.transaction.rows = chi tiết giao dịch

journal.window.transcripts.transaction.source = Lunch Money

journal.window.transcripts.transaction.summary = bản tóm tắt được tạo tự động

journal.window.transcripts.transaction.waiting = nhật ký chưa tóm tắt các giao dịch này.

journal.window.transcripts.trash.copy.back.back = quay lại

journal.window.transcripts.trash.copy.busy.this.is.already.being.moved.or = mục này đang được chuyển hoặc xóa hẳn rồi. tải lại sau một phút để kiểm tra.

journal.window.transcripts.trash.copy.cancel.cancel = hủy

journal.window.transcripts.trash.copy.delete.delete = xóa

journal.window.transcripts.trash.copy.done.done = xong

journal.window.transcripts.trash.copy.eraseimporting.this.wasn.t.erased.because.it = không xóa hẳn được vì vẫn đang nhập. thử lại sau khi xong.

journal.window.transcripts.trash.copy.eraseother.this.wasn.t.erased.try.again = không xóa hẳn được. thử lại.

journal.window.transcripts.trash.copy.importing.this.wasn.t.moved.because.it = không chuyển được vì vẫn đang nhập. thử lại sau khi xong.

journal.window.transcripts.trash.copy.message.it.may.already.be.back.in = có thể đã quay lại nhật ký của bạn. tải lại để kiểm tra.

journal.window.transcripts.trash.copy.message.it.may.already.be.erased.reload = có thể đã bị xóa hẳn. tải lại để kiểm tra.

journal.window.transcripts.trash.copy.message.it.may.already.be.in.the = có thể đã ở trong thùng rác. tải lại để kiểm tra.

journal.window.transcripts.trash.copy.message.it.s.back.in.your.journal = đã quay lại nhật ký của bạn.

journal.window.transcripts.trash.copy.message.it.s.in.the.trash.you = đang ở trong thùng rác. bạn có thể thử lại từ đó.

journal.window.transcripts.trash.copy.message.it.s.still.in.the.trash = vẫn còn ở trong thùng rác. bạn có thể thử lại từ đó.

journal.window.transcripts.trash.copy.message.it.s.still.in.your.journal = vẫn còn trong nhật ký của bạn.

journal.window.transcripts.trash.copy.message.they.may.already.be.back.in = có thể đã quay lại nhật ký của bạn. tải lại để kiểm tra.

journal.window.transcripts.trash.copy.message.they.may.already.be.erased.reload = có thể đã bị xóa hẳn. tải lại để kiểm tra.

journal.window.transcripts.trash.copy.message.they.may.already.be.in.the = có thể đã ở trong thùng rác. tải lại để kiểm tra.

journal.window.transcripts.trash.copy.message.they.re.back.in.your.journal = đã quay lại nhật ký của bạn.

journal.window.transcripts.trash.copy.message.they.re.still.in.the.trash = vẫn còn ở trong thùng rác. bạn có thể thử lại từ đó.

journal.window.transcripts.trash.copy.opentrash.open.trash = mở thùng rác

journal.window.transcripts.trash.copy.other.this.wasn.t.moved.try.again = không chuyển được. thử lại.

journal.window.transcripts.trash.copy.recover.recover = lấy lại

journal.window.transcripts.trash.copy.select.select = chọn

journal.window.transcripts.trash.copy.selectall.select.all = chọn tất cả

journal.window.transcripts.trash.copy.title.couldn.t.erase.those = không xóa hẳn được các mục đó

journal.window.transcripts.trash.copy.title.couldn.t.move.that.to.the = không chuyển mục đó vào thùng rác được

journal.window.transcripts.trash.copy.title.couldn.t.move.those.to.the = không chuyển các mục đó vào thùng rác được

journal.window.transcripts.trash.copy.title.couldn.t.recover.those = không lấy lại được các mục đó

journal.window.transcripts.trash.copy.title.moved.to.the.trash = đã chuyển vào thùng rác

journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer = nhật ký không phản hồi

journal.window.transcripts.trash.copy.waits.erase = không xóa hẳn được vì đang có bản nhập hoặc thao tác xóa khác chạy. thử lại sau khi xong.

journal.window.transcripts.trash.copy.waits.move = không chuyển được vì đang có bản nhập hoặc thao tác xóa khác chạy. thử lại sau khi xong.

journal.window.transcripts.trash.receipt.erase.none.help = { $remaining_quantity ->
   *[other] tìm ở bên dưới hoặc trong thùng rác.
}

journal.window.transcripts.trash.receipt.erase.partial.help = { $remaining_quantity ->
   *[other] phần còn lại chưa bị xóa hẳn. tìm ở bên dưới hoặc trong thùng rác.
}

journal.window.transcripts.trash.receipt.keep.remaining = { $remaining_quantity ->
   *[other] { $remaining } vẫn còn trong nhật ký của bạn, đánh dấu bên dưới.
}

journal.window.transcripts.trash.receipt.marked.remaining = { $remaining_quantity ->
   *[other] không chuyển được { $remaining } nên vẫn còn trong nhật ký của bạn, đánh dấu bên dưới.
}

journal.window.transcripts.trash.receipt.partial.erase = { $processed_quantity ->
   *[other] đã xóa hẳn { $processed }/{ $segments_quantity ->
       *[other] { $segments }
    }
}

journal.window.transcripts.trash.receipt.partial.move = { $processed_quantity ->
   *[other] đã chuyển { $processed }/{ $segments_quantity ->
       *[other] { $segments }
    } vào thùng rác
}

journal.window.transcripts.trash.receipt.partial.recovery = { $processed_quantity ->
   *[other] đã lấy lại { $processed }/{ $segments_quantity ->
       *[other] { $segments }
    }
}

journal.window.transcripts.trash.receipt.recovery.partial.help = { $remaining_quantity ->
   *[other] phần còn lại vẫn ở trong thùng rác. bạn có thể thử lại từ đó.
}

journal.window.transcripts.trash.receipt.segment.erase.failed = không xóa hẳn được đoạn đó

journal.window.transcripts.trash.receipt.segment.erase.when = { $when ->
    [today] sẽ bị xóa hẳn hôm nay nếu bạn không lấy lại.
    [tomorrow] sẽ bị xóa hẳn ngày mai nếu bạn không lấy lại.
   *[date] sẽ bị xóa hẳn vào { $erase_day } nếu bạn không lấy lại.
}

journal.window.transcripts.trash.receipt.segment.erased = đã xóa hẳn đoạn khỏi nhật ký của bạn

journal.window.transcripts.trash.receipt.segment.recovered = đã lấy lại đoạn

journal.window.transcripts.trash.receipt.segment.recovery.failed = không lấy lại được đoạn đó

journal.window.transcripts.trash.receipt.segments.erase.when = { $when ->
    [today] sẽ bị xóa hẳn hôm nay nếu bạn không lấy lại.
    [tomorrow] sẽ bị xóa hẳn ngày mai nếu bạn không lấy lại.
   *[date] sẽ bị xóa hẳn vào { $erase_day } nếu bạn không lấy lại.
}

journal.window.transcripts.trash.receipt.segments.erased = { $segments_quantity ->
   *[other] đã xóa hẳn { $segments } đoạn khỏi nhật ký của bạn
}

journal.window.transcripts.trash.receipt.segments.moved = { $segments_quantity ->
   *[other] đã chuyển { $segments } đoạn vào thùng rác
}

journal.window.transcripts.trash.receipt.segments.recovered = { $segments_quantity ->
   *[other] đã lấy lại { $segments } đoạn
}

journal.window.transcripts.trash.selection.count = { $segments_quantity ->
   *[other] đã chọn { $segments }
}

journal.window.transcripts.trash.selection.range = { $start_time } đến { $end_time }

journal.window.transcripts.visible.text.an.earlier.audio.copy.attempt.had = một lần thử sao chép âm thanh trước đó gặp sự cố.

journal.window.transcripts.visible.text.analysis.errored.for.this.segment = phân tích gặp lỗi ở đoạn này

journal.window.transcripts.visible.text.analysis.request.failed = yêu cầu phân tích không thành công

journal.window.transcripts.visible.text.audio = âm thanh

journal.window.transcripts.visible.text.audio.may.be.incomplete.for.this = âm thanh có thể chưa đầy đủ cho đoạn này.

journal.window.transcripts.visible.text.audio.variant2 = âm thanh:

journal.window.transcripts.visible.text.body.context = bối cảnh cơ thể

journal.window.transcripts.visible.text.body.data.present = có dữ liệu cơ thể.

journal.window.transcripts.visible.text.day = ngày

journal.window.transcripts.visible.text.day.rhythm = nhịp trong ngày

journal.window.transcripts.visible.text.detail = chi tiết

journal.window.transcripts.visible.text.import = bản nhập

journal.window.transcripts.visible.text.loading.screen.entries = đang tải mục màn hình…

journal.window.transcripts.visible.text.loading.this.day = đang tải ngày này…

journal.window.transcripts.visible.text.location.for.this.day.couldn.t = không tải được vị trí của ngày này.

journal.window.transcripts.visible.text.no.body.context.in.this.window = không có bối cảnh cơ thể trong khung giờ này.

journal.window.transcripts.visible.text.nothing.in.this.range = không có gì trong khoảng này

journal.window.transcripts.visible.text.now = hiện tại

journal.window.transcripts.visible.text.pages = trang:

journal.window.transcripts.visible.text.rendering.screen.entries = đang hiển thị mục màn hình…

journal.window.transcripts.visible.text.screen = màn hình

journal.window.transcripts.visible.text.screen.variant2 = màn hình:

journal.window.transcripts.visible.text.show.fewer.entries = hiện ít mục hơn

journal.window.transcripts.visible.text.show.full.output = hiện toàn bộ đầu ra

journal.window.transcripts.visible.text.show.less.output = ẩn bớt đầu ra

journal.window.transcripts.visible.text.sleep = giấc ngủ

journal.window.transcripts.visible.text.still.working = vẫn đang chạy…

journal.window.transcripts.visible.text.transcripts = bản chép lời

journal.window.transcripts.visible.text.warning.details.unavailable = không có chi tiết cảnh báo

journal.window.transcripts.visible.text.workout = buổi tập

journal.window.transcripts.visible.text.your.browser.does.not.support.audio = trình duyệt của bạn không hỗ trợ âm thanh.

journal.window.transcripts.warning.audio.source = { $detail } nguồn: { $source_file }

journal.window.transcripts.warning.detail.label = cảnh báo

journal.window.transcripts.warning.file.unknown = tệp không rõ

journal.window.transcripts.warning.processing.count = { $warnings_quantity ->
   *[other] { $warnings } cảnh báo trong quá trình xử lý
}

journal.window.transcripts.warning.time.unknown = không rõ thời gian

journal.window.transcripts.window.explanation.audio.may.be.incomplete.for.this = âm thanh có thể chưa đầy đủ cho đoạn này.

journal.window.transcripts.window.explanation.body.context.unavailable.for.this.day = không có bối cảnh cơ thể cho khung ngày này.

journal.window.transcripts.window.explanation.body.data.present.for.this.day = có dữ liệu cơ thể cho ngày này.

journal.window.transcripts.window.explanation.body.during.this.hour = cơ thể trong giờ này

journal.window.transcripts.window.explanation.body.during.this.segment = cơ thể trong đoạn này

journal.window.transcripts.window.explanation.failed.to.fetch.ranges = không tải được các khoảng

journal.window.transcripts.window.explanation.no.compact.body.context.in.this = không có bối cảnh cơ thể rút gọn trong khung ngày này.

journal.window.transcripts.window.explanation.photos.and.button.presses = ảnh và lượt nhấn nút

journal.window.transcripts.window.explanation.this.segment.holds.location.only = đoạn này chỉ giữ vị trí.

journal.window.transcripts.browse.gap.source = không có gì từ nguồn này trong { $span }

journal.window.transcripts.browse.gap.span = không có gì trong { $span }

journal.window.map.search.unmatched = nhật ký của bạn không khớp được kết quả tìm kiếm đó với một điểm trên bản đồ. đây là cả ngày.
