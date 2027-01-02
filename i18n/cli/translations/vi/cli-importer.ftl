journal.cli.doctor.backlog.backfill.consolidation.failed = không cập nhật được thực thể từ lịch sử cũ: { $error }

journal.cli.doctor.backlog.backfill.consolidation.fix = sửa nguyên nhân lỗi trên, gỡ { $path } nếu có, rồi khởi động lại nhật ký để thử lại

journal.cli.doctor.backlog.backfill.consolidation.unreadable = không đọc được trạng thái cập nhật thực thể từ lịch sử cũ: { $error }

journal.cli.doctor.backlog.band = { $recording_count ->
    *[other] nhóm { $band }: { $recordings } đoạn sẵn sàng / còn { $recordings_left }, { $outputs } { $output_count ->
        *[other] kết quả hàng ngày
    } sẵn sàng / còn { $outputs_left }, còn { $activities } { $activity_count ->
        *[other] hoạt động
    }, { $requests } { $request_count ->
        *[other] yêu cầu của chủ của nhật ký
    }, { $permission } đang chờ quyền, { $prerequisites } đang chờ điều kiện tiên quyết
}

journal.cli.doctor.backlog.caught = đã xử lý xong

journal.cli.doctor.backlog.caught.capped = { $day_count ->
    *[other] đã xử lý xong; { $days } ngày hoàn tất với { $unit_count ->
        *[other] đơn vị xử lý hàng ngày đạt giới hạn
    }
}

journal.cli.doctor.backlog.change.recorded = { $name } đã ghi nhận thay đổi ở { $location }; hãy giải quyết thay đổi đó trước khi làm lại ngày đó

journal.cli.doctor.backlog.change.started = { $name } có thể đã bắt đầu thay đổi nhưng chưa xác nhận hoàn tất ở { $location }; hãy giải quyết thay đổi đang dở trước khi xử lý lại

journal.cli.doctor.backlog.checked = đã kiểm tra công việc gần đây

journal.cli.doctor.backlog.checked.capped = { $day_count ->
    *[other] đã kiểm tra công việc gần đây; { $days } ngày hoàn tất với { $unit_count ->
        *[other] đơn vị xử lý hàng ngày đạt giới hạn
    }
}

journal.cli.doctor.backlog.deferred = { $name } đã dừng ở { $location }; có thể thử lại ở lượt sau khi sang ngày mới trên máy

journal.cli.doctor.backlog.deferred.reason = { $name } đã dừng ở { $location } với lý do { $reason }; có thể thử lại ở lượt sau khi sang ngày mới trên máy

journal.cli.doctor.backlog.eligible = { $name } đã dừng ở { $location }; có thể thử lại ở lượt đủ điều kiện tiếp theo

journal.cli.doctor.backlog.eligible.reason = { $name } đã dừng ở { $location } với lý do { $reason }; có thể thử lại ở lượt đủ điều kiện tiếp theo

journal.cli.doctor.backlog.empty.date = không có

journal.cli.doctor.backlog.exhausted = { $name } đã dừng ở { $location } sau lần tự thử lại; chạy { $command }

journal.cli.doctor.backlog.exhausted.reason = { $name } đã dừng ở { $location } với lý do { $reason } sau lần tự thử lại; chạy { $command }

journal.cli.doctor.backlog.hold.retry = { $day }: { $reason } (thử lại { $unit })

journal.cli.doctor.backlog.inventory.partial.current = { $quantity ->
    *[other] đã kiểm tra { $inspected } trên { $total } ngày, từ { $oldest } đến { $newest }, tính đến { $as_of }; { $bands }; kiểm tra chưa đầy đủ; đã để riêng: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.current.clear = { $quantity ->
    *[other] đã kiểm tra { $inspected } trên { $total } ngày, từ { $oldest } đến { $newest }, tính đến { $as_of }; { $bands }; kiểm tra chưa đầy đủ
}

journal.cli.doctor.backlog.inventory.partial.last = { $quantity ->
    *[other] đã kiểm tra { $inspected } trên { $total } ngày, từ { $oldest } đến { $newest }, tính đến { $as_of }; { $bands }; kiểm tra chưa đầy đủ; tiến độ gần nhất đã biết; đã để riêng: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.last.clear = { $quantity ->
    *[other] đã kiểm tra { $inspected } trên { $total } ngày, từ { $oldest } đến { $newest }, tính đến { $as_of }; { $bands }; kiểm tra chưa đầy đủ; tiến độ gần nhất đã biết
}

journal.cli.doctor.backlog.inventory.whole.current = { $quantity ->
    *[other] đã kiểm tra { $inspected } trên { $total } ngày, từ { $oldest } đến { $newest }, tính đến { $as_of }; { $bands }; kiểm tra toàn bộ nhật ký; đã để riêng: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.current.clear = { $quantity ->
    *[other] đã kiểm tra { $inspected } trên { $total } ngày, từ { $oldest } đến { $newest }, tính đến { $as_of }; { $bands }; kiểm tra toàn bộ nhật ký
}

journal.cli.doctor.backlog.inventory.whole.last = { $quantity ->
    *[other] đã kiểm tra { $inspected } trên { $total } ngày, từ { $oldest } đến { $newest }, tính đến { $as_of }; { $bands }; kiểm tra toàn bộ nhật ký; tiến độ gần nhất đã biết; đã để riêng: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.last.clear = { $quantity ->
    *[other] đã kiểm tra { $inspected } trên { $total } ngày, từ { $oldest } đến { $newest }, tính đến { $as_of }; { $bands }; kiểm tra toàn bộ nhật ký; tiến độ gần nhất đã biết
}

journal.cli.doctor.backlog.pending = đang chờ: { $days }

journal.cli.doctor.backlog.pending.counts = { $pending_count ->
    *[other] { $pending } ngày đang chờ, { $stuck } { $stuck_count ->
        *[other] ngày
    } bị kẹt
}

journal.cli.doctor.backlog.pending.oldest = { $pending_count ->
    *[other] { $pending } ngày đang chờ, { $stuck } { $stuck_count ->
        *[other] ngày
    } bị kẹt; ngày chưa xong cũ nhất: { $day }
}

journal.cli.doctor.backlog.resolve = { $name } đã dừng ở { $location }; giải quyết xung đột trước khi xử lý lại ngày cũ

journal.cli.doctor.backlog.resolve.reason = { $name } đã dừng ở { $location } với lý do { $reason }; giải quyết xung đột trước khi xử lý lại ngày cũ

journal.cli.doctor.backlog.retry = { $name } đã dừng ở { $location }; chạy { $command }

journal.cli.doctor.backlog.retry.reason = { $name } đã dừng ở { $location } với lý do { $reason }; chạy { $command }

journal.cli.doctor.backlog.review.started = { $name } có thể đã bắt đầu thay đổi trong lượt xem lại thực thể nhưng chưa xác nhận hoàn tất ở { $location }; giải quyết thay đổi đang dở trước khi xử lý lại

journal.cli.doctor.backlog.stuck = bị kẹt: { $days }

journal.cli.doctor.backlog.unfinished = { $activity_count ->
    *[other] { $activities } hoạt động thuộc { $days } { $day_count ->
        *[other] ngày đã qua
    } không xử lý xong được
}

journal.cli.doctor.backlog.unknown = không rõ: { $days }

journal.cli.doctor.backlog.unknown.count = { $quantity ->
    *[other] không xác định đầy đủ được; { $days } ngày không rõ
}

journal.cli.doctor.backup.association = { $association ->
    [unbound] không rõ thiết lập đi kèm; chỉ là lịch sử
    [unknown] không xác định được liên kết với thiết lập hiện tại
    [superseded] thiết lập đã bị thay thế; chỉ là lịch sử
    [current] khớp với thiết lập đã chọn
   *[invalid] không xác định được liên kết với thiết lập đã ghi nhận
}

journal.cli.doctor.backup.attempt.incomplete = { $outcome ->
    [success] sao lưu đang bật; lần thử gần nhất đã ghi nhận: sao chép xong lúc { $date }; một số tệp chưa được sao chép; { $history }; { $association }
    [incomplete] sao lưu đang bật; lần thử gần nhất đã ghi nhận: bản sao chưa đầy đủ lúc { $date }; một số tệp chưa được sao chép; { $history }; { $association }
   *[failed] sao lưu đang bật; lần thử gần nhất đã ghi nhận: thất bại lúc { $date }; một số tệp chưa được sao chép; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.locked = { $outcome ->
    [success] sao lưu đang bật; lần thử gần nhất đã ghi nhận: sao chép xong lúc { $date }; kho sao lưu bị khóa; { $history }; { $association }
    [incomplete] sao lưu đang bật; lần thử gần nhất đã ghi nhận: bản sao chưa đầy đủ lúc { $date }; kho sao lưu bị khóa; { $history }; { $association }
   *[failed] sao lưu đang bật; lần thử gần nhất đã ghi nhận: thất bại lúc { $date }; kho sao lưu bị khóa; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.ordinary = { $outcome ->
    [success] sao lưu đang bật; lần thử gần nhất đã ghi nhận: sao chép xong lúc { $date }; { $history }; { $association }
    [incomplete] sao lưu đang bật; lần thử gần nhất đã ghi nhận: bản sao chưa đầy đủ lúc { $date }; { $history }; { $association }
   *[failed] sao lưu đang bật; lần thử gần nhất đã ghi nhận: thất bại lúc { $date }; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.refused = { $outcome ->
    [success] sao lưu đang bật; lần thử gần nhất đã ghi nhận: sao chép xong lúc { $date }; khóa sao lưu bị từ chối; { $history }; { $association }
    [incomplete] sao lưu đang bật; lần thử gần nhất đã ghi nhận: bản sao chưa đầy đủ lúc { $date }; khóa sao lưu bị từ chối; { $history }; { $association }
   *[failed] sao lưu đang bật; lần thử gần nhất đã ghi nhận: thất bại lúc { $date }; khóa sao lưu bị từ chối; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.timeout = { $outcome ->
    [success] sao lưu đang bật; lần thử gần nhất đã ghi nhận: sao chép xong lúc { $date }; hết thời gian chờ; { $history }; { $association }
    [incomplete] sao lưu đang bật; lần thử gần nhất đã ghi nhận: bản sao chưa đầy đủ lúc { $date }; hết thời gian chờ; { $history }; { $association }
   *[failed] sao lưu đang bật; lần thử gần nhất đã ghi nhận: thất bại lúc { $date }; hết thời gian chờ; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.unknown = { $outcome ->
    [success] sao lưu đang bật; lần thử gần nhất đã ghi nhận: sao chép xong lúc { $date }; không rõ nguyên nhân; { $history }; { $association }
    [incomplete] sao lưu đang bật; lần thử gần nhất đã ghi nhận: bản sao chưa đầy đủ lúc { $date }; không rõ nguyên nhân; { $history }; { $association }
   *[failed] sao lưu đang bật; lần thử gần nhất đã ghi nhận: thất bại lúc { $date }; không rõ nguyên nhân; { $history }; { $association }
}

journal.cli.doctor.backup.check.failed = { $found ->
    [damage] sao lưu đang bật; lượt kiểm tra ngẫu nhiên gần nhất đã ghi nhận: không đạt lúc { $date }; phát hiện hỏng dữ liệu
    [refused] sao lưu đang bật; lượt kiểm tra ngẫu nhiên gần nhất đã ghi nhận: không đạt lúc { $date }; khóa sao lưu bị từ chối
    [missing] sao lưu đang bật; lượt kiểm tra ngẫu nhiên gần nhất đã ghi nhận: không đạt lúc { $date }; không có bản sao lưu ở nơi lưu đích
   *[unrecorded] sao lưu đang bật; lượt kiểm tra ngẫu nhiên gần nhất đã ghi nhận: không đạt lúc { $date }
}

journal.cli.doctor.backup.check.failed.elsewhere = { $found ->
    [damage] sao lưu đang bật; lượt kiểm tra ngẫu nhiên gần nhất đã ghi nhận: không đạt lúc { $date }; phát hiện hỏng dữ liệu; thiết lập đã bị thay thế, có thể đã giữ bản sao duy nhất của tệp phương tiện đã chuyển sang bản sao lưu
    [refused] sao lưu đang bật; lượt kiểm tra ngẫu nhiên gần nhất đã ghi nhận: không đạt lúc { $date }; khóa sao lưu bị từ chối; thiết lập đã bị thay thế, có thể đã giữ bản sao duy nhất của tệp phương tiện đã chuyển sang bản sao lưu
   *[missing] sao lưu đang bật; lượt kiểm tra ngẫu nhiên gần nhất đã ghi nhận: không đạt lúc { $date }; không có bản sao lưu ở nơi lưu đích; thiết lập đã bị thay thế, có thể đã giữ bản sao duy nhất của tệp phương tiện đã chuyển sang bản sao lưu
}

journal.cli.doctor.backup.date.unknown = không rõ ngày

journal.cli.doctor.backup.history.incomplete.dated = { $quantity ->
    *[other] bản sao thành công gần nhất (lịch sử): bản chụp { $snapshot } lúc { $date }, đã qua { $seconds } giây; bản sao chưa đầy đủ, một số tệp chưa được sao chép; chưa rõ phạm vi và trạng thái xác minh hiện tại
}

journal.cli.doctor.backup.history.incomplete.undated = bản sao thành công gần nhất (lịch sử): bản chụp { $snapshot } lúc { $date }, không rõ đã cũ bao lâu; bản sao chưa đầy đủ, một số tệp chưa được sao chép; chưa rõ phạm vi và trạng thái xác minh hiện tại

journal.cli.doctor.backup.history.success.dated = { $quantity ->
    *[other] bản sao thành công gần nhất (lịch sử): bản chụp { $snapshot } lúc { $date }, đã qua { $seconds } giây; chưa rõ phạm vi và trạng thái xác minh hiện tại
}

journal.cli.doctor.backup.history.success.undated = bản sao thành công gần nhất (lịch sử): bản chụp { $snapshot } lúc { $date }, không rõ đã cũ bao lâu; chưa rõ phạm vi và trạng thái xác minh hiện tại

journal.cli.doctor.backup.history.unknown = không rõ lần sao chép thành công gần nhất

journal.cli.doctor.backup.invalid.history = sao lưu đang bật; không có trạng thái đã ghi nhận; { $history }

journal.cli.doctor.backup.paused.history = bạn đã tạm dừng sao lưu từ { $date }; { $history }

journal.cli.doctor.backup.see.status = chạy `{ $command_status }` để xem lỗi

journal.cli.doctor.backup.snapshot.unknown = không rõ

journal.cli.doctor.backup.status.invalid.pause = không có trạng thái sao lưu: cài đặt tạm dừng không hợp lệ

journal.cli.doctor.backup.status.invalid.settings = không có trạng thái sao lưu: cài đặt sao lưu không hợp lệ

journal.cli.doctor.backup.status.invalid.switch = không có trạng thái sao lưu: cài đặt bật/tắt không hợp lệ

journal.cli.doctor.backup.status.no.attempt = sao lưu đang bật; chưa có lần thử nào được ghi nhận

journal.cli.doctor.backup.status.off = sao lưu đang tắt

journal.cli.doctor.backup.status.taken.over = sao lưu đang tắt; một bản sao khác của nhật ký đã tiếp quản sao lưu được mã hóa

journal.cli.doctor.backup.status.unavailable.journal = không có trạng thái sao lưu: không đọc được nhật ký

journal.cli.doctor.backup.status.unavailable.settings = không có trạng thái sao lưu: không đọc được cài đặt

journal.cli.doctor.backup.status.unconfigured = chưa cấu hình sao lưu

journal.cli.doctor.brain.age.unknown = không rõ

journal.cli.doctor.brain.no.component = không có

journal.cli.doctor.brain.report = { $headline }; { $state_key }={ $state }; { $reason_key }={ $reason }; { $component_key }={ $component }; { $age_key }={ $age }

journal.cli.doctor.brain.unknown = không rõ: không có trạng thái bộ não

journal.cli.doctor.brain.unknown.reason = không rõ: { $reason }

journal.cli.doctor.capture.health.active = { $rollup }; ứng dụng { $brand } trên mọi thiết bị đã từng thêm vào nhật ký của bạn đều đang theo kịp

journal.cli.doctor.capture.health.data.unavailable = { $rollup }; không có dữ liệu hoạt động của thiết bị

journal.cli.doctor.capture.health.inspect = mở { $health_path } để kiểm tra từng thiết bị

journal.cli.doctor.capture.health.no.senders = { $rollup }; ứng dụng { $brand } chưa thêm gì vào nhật ký của bạn

journal.cli.doctor.capture.health.quiet = { $rollup }; không ghi nhận tệp tải lên nào bị từ chối; xem danh sách thiết bị để biết thời điểm gửi gần nhất

journal.cli.doctor.capture.health.registry.unavailable = { $rollup }; không có danh sách thiết bị

journal.cli.doctor.capture.recent = ứng dụng { $brand } trên { $client } thêm lần cuối { $hours } giờ trước

journal.cli.doctor.capture.recent.sources = { $quantity ->
    *[other] ứng dụng { $brand } trên { $client } thêm lần cuối { $hours } giờ trước ({ $sources } cần bạn xem)
}

journal.cli.doctor.capture.rollup = { $rollup }; { $devices }

journal.cli.doctor.capture.sources = ứng dụng { $brand } trên { $client } đang gặp khó khăn khi thêm { $sources }

journal.cli.doctor.capture.trouble = ứng dụng { $brand } trên { $client } đang gặp khó khăn khi thêm

journal.cli.doctor.capture.trouble.sources = { $quantity ->
    *[other] ứng dụng { $brand } trên { $client } đang gặp khó khăn khi thêm ({ $sources } cần bạn xem)
}

journal.cli.doctor.client.binding.active = máy khách đang hoạt động: records={ $records }; unbound=0; liên kết { $certificate_term } là chuẩn

journal.cli.doctor.client.delivery.stall.activity.unavailable = không có dữ liệu hoạt động của thiết bị

journal.cli.doctor.client.delivery.stall.inspect = mở { $health_path } để kiểm tra tệp tải lên bị từ chối

journal.cli.doctor.client.delivery.stall.list.unavailable = không có danh sách thiết bị

journal.cli.doctor.client.delivery.stall.no.senders = ứng dụng { $brand } chưa thêm gì vào nhật ký của bạn

journal.cli.doctor.client.delivery.stall.quiet = không ghi nhận tệp tải lên nào bị từ chối; xem danh sách thiết bị để biết thời điểm gửi gần nhất

journal.cli.doctor.client.ingest.health.healthy = không có thiết bị nào gặp lỗi khi nạp vào

journal.cli.doctor.client.ingest.health.rejection = thiết bị { $device } không nạp vào được: { $reason }, { $attempts } lần từ { $since }

journal.cli.doctor.client.ingest.health.repair = cập nhật hoặc khởi động lại thiết bị, rồi kiểm tra xem một lượt tải lên hợp lệ có xóa được lỗi từ chối không

journal.cli.doctor.client.transport.refusal.healthy = không có thiết bị nào bị từ chối yêu cầu trong 7 ngày qua

journal.cli.doctor.client.transport.refusal.repair = đây là kết nối đang bận, không phải mất kết nối; báo sự cố nếu còn tiếp diễn

journal.cli.doctor.clients.ledger.unavailable = không có sổ máy khách đã cấp quyền: { $reason }

journal.cli.doctor.config.dir.readable.config.unwritable = không ghi được thư mục cấu hình dịch vụ: { $path }

journal.cli.doctor.config.dir.readable.config.will.create = thư mục chính ghi được; trình cài sẽ tạo { $path }

journal.cli.doctor.config.dir.readable.config.writable = thư mục chính và thư mục cấu hình dịch vụ đều ghi được ({ $path })

journal.cli.doctor.config.dir.readable.home.missing = thư mục chính không tồn tại: { $path }

journal.cli.doctor.config.dir.readable.home.unusable = không đọc và ghi được thư mục chính: { $path }

journal.cli.doctor.config.dir.readable.owner.unavailable = không tìm thấy thư mục chính của bạn: { $error }

journal.cli.doctor.config.dir.readable.owner.windows = chỉ đọc được thư mục chính của Windows trên Windows

journal.cli.doctor.config.restore = sửa hoặc khôi phục { $config_file } từ bản sao lưu

journal.cli.doctor.context.failed = doctor không phân giải được ngữ cảnh: { $error }

journal.cli.doctor.default.stt.ready.backend = backend đã cấu hình là { $backend }; không áp dụng kiểm tra mức sẵn sàng của parakeet

journal.cli.doctor.default.stt.ready.download = chưa tải xuống mô hình parakeet { $coreml }; hãy tải bằng: { $models_command }

journal.cli.doctor.default.stt.ready.other.model.ready = mô hình parakeet đã sẵn sàng tại { $path }

journal.cli.doctor.default.stt.ready.unsupported = parakeet không được hỗ trợ trên nền tảng này

journal.cli.doctor.delivery.rejected = nhật ký đã từ chối một tệp tải lên từ { $client }

journal.cli.doctor.delivery.rejected.sources = { $quantity ->
    *[other] nhật ký đã từ chối một tệp tải lên từ { $client } ({ $sources } cần bạn xem)
}

journal.cli.doctor.device.day.listing.chronicle.error = không có luồng dữ liệu thiết bị: không đọc được chronicle: { $error }

journal.cli.doctor.device.day.listing.continuity.error = không có luồng dữ liệu thiết bị: không đọc được tính liên tục của luồng: { $error }

journal.cli.doctor.device.day.listing.continuity.malformed = không có luồng dữ liệu thiết bị: không đọc được tính liên tục của luồng: bản ghi sai định dạng hoặc không được hỗ trợ

journal.cli.doctor.device.day.listing.fault = ngày { $day } luồng dữ liệu { $stream } thiết bị { $device }: { $reason }

journal.cli.doctor.device.day.listing.readable = nhật ký đọc được { $days } ngày qua cho mọi thiết bị đã gắn

journal.cli.doctor.device.day.listing.record.line = không có luồng dữ liệu thiết bị: không đọc được sổ luồng dữ liệu: bản ghi luồng { $record } sai định dạng: dữ liệu sai định dạng trong { $path } ở dòng { $line }

journal.cli.doctor.device.day.listing.record.malformed = không có luồng dữ liệu thiết bị: không đọc được sổ luồng dữ liệu: bản ghi luồng { $record } sai định dạng: dữ liệu sai định dạng trong { $path }

journal.cli.doctor.device.day.listing.registry.error = không có luồng dữ liệu thiết bị: không đọc được sổ luồng dữ liệu: { $error }

journal.cli.doctor.device.day.listing.repair = thiết bị đồng bộ ngày đó sẽ được báo rằng nhật ký không đọc được ngày đó; ứng dụng { $brand } cũ hơn bản sửa 2026-09 hiển thị trạng thái đó là ngoại tuyến; hãy kiểm tra các đoạn trong thư mục luồng dữ liệu đã nêu và tệp { $events_file }

journal.cli.doctor.device.day.listing.streams.unbound = chưa có luồng dữ liệu thiết bị nào được gắn

journal.cli.doctor.device.refusal.count = { $quantity ->
    *[other] thiết bị { $device } đã bị từ chối yêu cầu: { $reason }, { $attempts } lần tính đến { $last_seen }
}

journal.cli.doctor.devices.absent = chưa có thiết bị nào được đăng ký

journal.cli.doctor.devices.more = { $devices }{ $separator }+{ $extra } nữa

journal.cli.doctor.devices.unavailable = không có bản ghi thiết bị: { $error }

journal.cli.doctor.disk.space.layout.unsupported = thư mục gốc bản cài đã phân giải không phải cây bản cài theo bố cục chuẩn

journal.cli.doctor.disk.space.package.install = bản cài theo gói được thay thế tại chỗ khi cập nhật nên không cần bản sao thứ hai

journal.cli.doctor.disk.space.root.unresolved = không phân giải được thư mục gốc của bản cài từ thư mục bin của bản cài: { $path }

journal.cli.doctor.disk.space.size.overflow = tràn số khi tính kích thước cây bản cài tại { $path }

journal.cli.doctor.disk.space.size.unreadable = không đo được cây bản cài tại { $path }: { $error }

journal.cli.doctor.disk.space.space.available = còn { $free_gib } { $gib } trống trên hệ thống tệp chứa { $path } ({ $required_gib } { $gib } cho bản sao thứ hai của bản cài này và chỗ dự phòng)

journal.cli.doctor.disk.space.space.inspect = không kiểm tra được dung lượng trống tại { $path }: { $error }

journal.cli.doctor.disk.space.space.low = chỉ còn { $free_gib } { $gib } trống trên hệ thống tệp chứa { $path }; cần { $required_gib } { $gib } cho bản sao thứ hai của bản cài này và chỗ dự phòng

journal.cli.doctor.disk.space.space.unreadable = không đọc được dung lượng trống tại { $path }

journal.cli.doctor.durability.action.recovered = không cần thao tác: bản ghi đã khôi phục nằm cạnh bản gốc và được liệt kê ở đây

journal.cli.doctor.durability.action.refused = nhật ký sẽ không khởi động cho đến khi lỗi này hết; từng dòng trên cho biết lỗi tự hết sau khi khởi động lại máy tính hay cần trợ giúp

journal.cli.doctor.durability.action.restored.v2 = nhận trợ giúp để đưa lại hoặc gỡ các tệp mà lần khôi phục không khớp được với bản ghi âm hay bản ghi màn hình nào: { $support_link }

journal.cli.doctor.durability.action.unreadable = kiểm tra các đường dẫn dưới mục "không kiểm tra được"; mọi bản ghi đã khôi phục nằm cạnh bản gốc và được liệt kê ở đây

journal.cli.doctor.durability.admission.helper = { $finding ->
    [exited] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: trình trợ giúp { $identity }, đã thoát
    [escalated] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: trình trợ giúp { $identity }, đã ngừng (escalated: true)
    [retired] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: trình trợ giúp { $identity }, đã ngừng
    [unacknowledged] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: trình trợ giúp { $identity }, chưa từng xác nhận
    [spawn] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: trình trợ giúp { $identity }, không khởi chạy được
    [unidentified] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: trình trợ giúp { $identity }, không xác định được
    [rejected] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: trình trợ giúp { $identity }, đã từ chối và dọn tiến trình
   *[reused] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: trình trợ giúp { $identity }, PID đã được người dùng khác dùng lại
}

journal.cli.doctor.durability.admission.service = { $finding ->
    [exited] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: dịch vụ { $identity }, đã thoát
    [escalated] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: dịch vụ { $identity }, đã ngừng (escalated: true)
    [retired] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: dịch vụ { $identity }, đã ngừng
    [unacknowledged] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: dịch vụ { $identity }, chưa từng xác nhận
    [spawn] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: dịch vụ { $identity }, không khởi chạy được
    [unidentified] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: dịch vụ { $identity }, không xác định được
    [rejected] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: dịch vụ { $identity }, đã từ chối và dọn tiến trình
   *[reused] lần chạy nhật ký { $generation } chương trình được cho chạy { $admission }: dịch vụ { $identity }, PID đã được người dùng khác dùng lại
}

journal.cli.doctor.durability.clean = không có lần khôi phục nào cần báo cáo

journal.cli.doctor.durability.clean.outstanding = { $quantity ->
    *[other] không có lần khôi phục nào cần báo cáo; lần chạy mới nhất (lần chạy nhật ký { $generation }) còn { $launches } lần khởi chạy phải làm
}

journal.cli.doctor.durability.closed = { $quantity ->
    *[other] lần chạy nhật ký { $generation } đã được đóng bởi lần khởi động trở thành lần chạy nhật ký { $successor } ({ $time }): { $total } chương trình được cho chạy, { $exited } đã thoát trước đó, { $retired } bị nhật ký dừng, { $never } chưa bao giờ được cho chạy
}

journal.cli.doctor.durability.closed.restarted = { $quantity ->
    *[other] lần chạy nhật ký { $generation } đã được đóng bởi lần khởi động trở thành lần chạy nhật ký { $successor } ({ $time }): { $total } chương trình được cho chạy, { $exited } đã thoát trước đó, { $retired } bị nhật ký dừng, { $never } chưa bao giờ được cho chạy; máy tính đã khởi động lại sau đó
}

journal.cli.doctor.durability.heading.aside = tệp nội bộ đã để riêng ({ $count }):

journal.cli.doctor.durability.heading.closed = các lần chạy đã được lần khởi động sau đóng lại ({ $count }):

journal.cli.doctor.durability.heading.refused = các lần khởi động bị từ chối ({ $count }):

journal.cli.doctor.durability.heading.restored = tệp mà lần khôi phục không khớp được với bản ghi âm hay bản ghi màn hình nào ({ $count }):

journal.cli.doctor.durability.heading.unreadable = không kiểm tra được ({ $count }):

journal.cli.doctor.durability.heading.unresolved = các lần chạy không dừng sạch ({ $count }):

journal.cli.doctor.durability.more = ... và { $count } mục nữa

journal.cli.doctor.durability.outstanding = { $quantity ->
    *[other] lần chạy mới nhất (lần chạy nhật ký { $generation }) còn { $launches } lần khởi chạy phải làm
}

journal.cli.doctor.durability.refusal.restart = lần chạy nhật ký { $generation }: đã mất bản ghi các tiến trình do lần ngừng tạo ra nên nhật ký sẽ không khởi động; sẽ hết sau khi khởi động lại máy tính

journal.cli.doctor.durability.refusal.support = lần chạy nhật ký { $generation }: đã mất bản ghi các tiến trình do lần ngừng tạo ra nên nhật ký sẽ không khởi động; không tự hết và cần hỗ trợ

journal.cli.doctor.durability.unresolved = lần chạy nhật ký { $generation }: { $reason }

journal.cli.doctor.executable.directory = không xác định được thư mục chứa tệp chạy: { $path }

journal.cli.doctor.execution.error = không chạy được mục kiểm tra: { $kind }

journal.cli.doctor.execution.error.detail = không chạy được mục kiểm tra: { $kind }: { $error }

journal.cli.doctor.facet.fix = { $unrouted_quantity ->
    *[other] các đoạn đó đang thiếu trong danh sách hoạt động; kiểm tra khai báo khía cạnh bằng `{ $doctor_command }` và các lần chạy sense gần đây bằng `{ $logs_command }`
}

journal.cli.doctor.facet.no.active = không có đoạn đang hoạt động trong những ngày gần nhất

journal.cli.doctor.facet.routed = { $active_quantity ->
    *[other] { $routed } trên { $active } đoạn đang hoạt động từ { $since } đã được xếp vào một khía cạnh
}

journal.cli.doctor.facet.unrouted = { $active_quantity ->
    *[other] { $unrouted } trên { $active } đoạn đang hoạt động từ { $since } { $unrouted_quantity ->
        *[other] chưa được xếp vào khía cạnh nào
    }
}

journal.cli.doctor.help = cách dùng: { $syntax }{ $line_break }{ $line_break }chạy chẩn đoán { $brand }.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent }{ $help_option }{ $help_gap }hiện trợ giúp này rồi thoát{ $line_break }{ $indent }{ $verbose_option }{ $verbose_gap }in kết quả từng mục kiểm tra{ $line_break }{ $indent }{ $json_option }{ $json_gap }xuất JSON thay cho văn bản{ $line_break }{ $indent }{ $jsonl_option }{ $jsonl_gap }xuất sự kiện JSON mỗi dòng một mục{ $line_break }{ $indent }{ $port_option }{ $port_gap }cổng kiểm tra thử (mặc định: { $port }){ $line_break }{ $indent }{ $readiness_option }{ $readiness_gap }chạy bộ kiểm tra mức sẵn sàng thiết lập{ $line_break }{ $line_break }nếu '{ $command }' không có sẵn, dựng doctor gốc từ bản mã nguồn này:{ $line_break }{ $build_command }

journal.cli.doctor.holds.partition = phân vùng đang bị giữ { $partition }

journal.cli.doctor.holds.partition.stopped = phân vùng { $partition } đang chạy khi nhật ký dừng; nhật ký sẽ giữ phân vùng này lại ở lần khởi động tới cho đến khi các tiến trình của phân vùng kết thúc

journal.cli.doctor.holds.record.empty = tệp bản ghi rỗng

journal.cli.doctor.holds.record.filename = tên tệp phân vùng không hợp lệ trong thư mục phạm vi; nhật ký vẫn đọc như bản ghi tác vụ

journal.cli.doctor.holds.record.invalid = không phân tích cú pháp được bản ghi: { $error }

journal.cli.doctor.holds.record.stray = có mục không phải bản ghi trong thư mục phạm vi

journal.cli.doctor.holds.record.unreadable = không đọc được bản ghi: { $error }

journal.cli.doctor.holds.remove = gỡ { $path }: tệp không giữ gì

journal.cli.doctor.holds.scope.unknown = không nhận diện được định dạng thư mục phạm vi; nhật ký vẫn giữ mọi tác vụ đã ghi trong đó

journal.cli.doctor.holds.scope.unreadable = không liệt kê được thư mục phạm vi: { $error }

journal.cli.doctor.holds.stray = có mục lạc không phải thư mục trong đường dẫn tác vụ đang chạy

journal.cli.doctor.holds.unreadable = không liệt kê được thư mục tác vụ đang giữ: { $error }

journal.cli.doctor.index.fix.checking = tìm kiếm đang tự kiểm tra và sẽ dựng lại nếu xác nhận bị hỏng; chạy { $command } để xem chi tiết

journal.cli.doctor.index.fix.deletions = tìm kiếm vẫn đang thử lại các lần gỡ này; chạy { $command } để xem chi tiết

journal.cli.doctor.index.fix.errors = chạy { $command } và kiểm tra lỗi

journal.cli.doctor.index.fix.failed.files = tìm kiếm sẽ thử lại các cập nhật này ở lượt kiểm tra hàng ngày; chạy { $command } để xem chi tiết

journal.cli.doctor.index.fix.failed.work = tìm kiếm sẽ thử lại tác vụ này mỗi giờ; chạy { $command } để xem chi tiết

journal.cli.doctor.index.fix.full = chạy { $command }

journal.cli.doctor.index.fix.rebuild = tìm kiếm sẽ dựng lại chỉ mục từ nhật ký của bạn khi xác nhận bị hỏng; nếu còn tiếp diễn, chạy { $command }

journal.cli.doctor.index.fix.reset = chạy { $command }

journal.cli.doctor.index.fix.upgrade = cập nhật { $brand } lên phiên bản mới nhất

journal.cli.doctor.index.fix.warnings = chạy { $command } và kiểm tra cảnh báo

journal.cli.doctor.journal.absent = không có nhật ký trên máy

journal.cli.doctor.journal.caught.up.backlog.unavailable = không xác định đầy đủ được; không đọc được phần còn chờ: { $error }

journal.cli.doctor.journal.caught.up.chronicle.entry.unavailable = không xác định đầy đủ được; không đọc được mục chronicle: { $error }

journal.cli.doctor.journal.caught.up.chronicle.unavailable = không xác định đầy đủ được; không đọc được chronicle: { $error }

journal.cli.doctor.journal.caught.up.configs.unavailable = không xác định đầy đủ được; không đọc được cấu hình hàng ngày: { $error }

journal.cli.doctor.journal.caught.up.coverage.unavailable = không xác định được phạm vi đơn vị xử lý hàng ngày vào { $day }: { $error }

journal.cli.doctor.journal.caught.up.definitions.unavailable = không xác định đầy đủ được; không tìm thấy định nghĩa xử lý hàng ngày: { $error }

journal.cli.doctor.journal.caught.up.facets.day.unavailable = không xác định đầy đủ được; không kiểm tra được khía cạnh đang hoạt động cho { $day }: { $error }

journal.cli.doctor.journal.caught.up.facets.unavailable = không xác định đầy đủ được; không đọc được khía cạnh: { $error }

journal.cli.doctor.journal.caught.up.inspect = mở trang trạng thái để xem việc đang chờ và các xác nhận chi tiêu nếu có; xử lý lại một ngày cũ để ưu tiên ngay sau hôm nay

journal.cli.doctor.journal.caught.up.inventory.fix = mở trang trạng thái để xem việc đang chờ và bước tiếp theo

journal.cli.doctor.journal.caught.up.inventory.unavailable = không có kết quả kiểm tra toàn bộ nhật ký: { $error }

journal.cli.doctor.journal.caught.up.inventory.waiting = lượt kiểm tra toàn bộ nhật ký chưa có báo cáo

journal.cli.doctor.journal.caught.up.outside.backlog = có đơn vị xử lý hàng ngày ngoài phần còn chờ gần đây vào { $day }

journal.cli.doctor.journal.caught.up.repair = chạy lại { $doctor_command }; nếu còn tiếp diễn, kiểm tra log của nhật ký

journal.cli.doctor.journal.caught.up.unit.identity = không đọc được tệp đơn vị xử lý hàng ngày { $file_name } vào ngày { $day }: mã định danh bản ghi không khớp đường dẫn

journal.cli.doctor.journal.caught.up.unit.invalid = không xác định đầy đủ được; tệp đơn vị xử lý hàng ngày { $file_name } sai định dạng vào ngày { $day }: { $source }

journal.cli.doctor.journal.caught.up.unit.unreadable = không xác định đầy đủ được; không đọc được tệp đơn vị xử lý hàng ngày { $file_name } vào ngày { $day }: { $source }

journal.cli.doctor.journal.caught.up.unit.version = không đọc được tệp đơn vị xử lý hàng ngày { $file_name } vào ngày { $day }: phiên bản bản ghi { $version } không được hỗ trợ

journal.cli.doctor.journal.caught.up.units.entry.unavailable = không xác định đầy đủ được; không đọc được mục đơn vị xử lý hàng ngày cho { $day }: { $error }

journal.cli.doctor.journal.caught.up.units.unavailable = không xác định đầy đủ được; không đọc được thư mục đơn vị xử lý hàng ngày cho { $day }: { $error }

journal.cli.doctor.journal.dir.writable.move = chuyển hoặc gỡ { $path }, rồi chạy lại

journal.cli.doctor.journal.dir.writable.not.directory = đường dẫn nhật ký tồn tại nhưng không phải thư mục: { $path }

journal.cli.doctor.journal.dir.writable.parent.unwritable = chưa có thư mục nhật ký; thư mục cấp cha gần nhất đang có không ghi được: { $path }

journal.cli.doctor.journal.dir.writable.parent.writable = chưa có thư mục nhật ký; thư mục cha { $path } ghi được

journal.cli.doctor.journal.dir.writable.unwritable = không ghi được thư mục nhật ký: { $path }

journal.cli.doctor.journal.dir.writable.writable = thư mục nhật ký ghi được: { $path }

journal.cli.doctor.journal.disk.space.available = còn { $free } trống ở nơi chứa nhật ký của bạn ({ $path }; cảnh báo dưới { $floor })

journal.cli.doctor.journal.disk.space.low = chỉ còn { $free } trống ở nơi chứa nhật ký của bạn ({ $path }; đã dùng { $used }%; cảnh báo dưới { $floor })

journal.cli.doctor.journal.disk.space.low.fix = giải phóng dung lượng trên ổ đĩa chứa nhật ký của bạn

journal.cli.doctor.journal.disk.space.unknown = không kiểm tra được dung lượng trống ở nơi chứa nhật ký của bạn ({ $path })

journal.cli.doctor.journal.disk.space.unknown.error = không kiểm tra được dung lượng trống ở nơi chứa nhật ký của bạn ({ $path }): { $error }

journal.cli.doctor.journal.disk.space.unknown.fix = đảm bảo truy cập được { $path } và tự kiểm tra dung lượng trống trên ổ đĩa đó

journal.cli.doctor.journal.sources.readable.healthy = lượt quét gần nhất không thấy ngày nào không đọc được

journal.cli.doctor.journal.sources.readable.inspect.folders = kiểm tra các thư mục ngày nêu trên: tên không phải ngày theo lịch thì nhật ký không xử lý được

journal.cli.doctor.journal.sources.readable.repair.files = sửa tệp nêu trên, rồi chạy { $reprocess_command } cho từng ngày trong danh sách đã kết thúc

journal.cli.doctor.journal.sources.readable.reprocess = chạy { $reprocess_command } cho từng ngày trong danh sách đã kết thúc

journal.cli.doctor.journal.sources.readable.stats.invalid = không kiểm tra được: không đọc được số liệu thống kê

journal.cli.doctor.journal.sources.readable.stats.missing = không kiểm tra được: chưa có số liệu thống kê để đọc

journal.cli.doctor.journal.sources.readable.stats.predates = không kiểm tra được: số liệu thống kê cũ hơn phiên bản này

journal.cli.doctor.launchd.stale.plist.absent = không có plist launchd

journal.cli.doctor.launchd.stale.plist.arguments.missing = plist thiếu { $plist_argument }

journal.cli.doctor.launchd.stale.plist.invalid = không phân tích cú pháp được plist: { $plist_error }: { $error }

journal.cli.doctor.launchd.stale.plist.repair.managed = chạy { $uninstall_command } để gỡ plist cũ này, rồi mở ứng dụng journal

journal.cli.doctor.launchd.stale.plist.repair.manual = kiểm tra { $path } và giữ nguyên nếu bạn không chắc thứ gì đã tạo ra; { $uninstall_command } chỉ gỡ các plist XML thường đúng định dạng mong đợi

journal.cli.doctor.launchd.stale.plist.target.exists = đích của plist launchd tồn tại ({ $path })

journal.cli.doctor.launchd.stale.plist.target.missing = plist trỏ tới tệp chạy không tồn tại: { $path }

journal.cli.doctor.local.bin.solstone.reachable.file.invalid = { $path } không phải tệp

journal.cli.doctor.local.bin.solstone.reachable.file.missing = thiếu { $path }

journal.cli.doctor.local.bin.solstone.reachable.path.absent = { $brand } không có trên { $path_variable }

journal.cli.doctor.local.bin.solstone.reachable.path.mismatch = { $brand } trên { $path_variable } phân giải tới { $resolved }, nhưng cần { $expected }

journal.cli.doctor.local.bin.solstone.reachable.path.ready = { $wrapper_path } có trên { $path_variable } tại { $path }

journal.cli.doctor.local.bin.solstone.reachable.path.repair = đặt { $bin_dir } lên trước trên { $path_variable }, hoặc chạy { $setup_command } để trỏ lại tệp lệnh bao được quản lý

journal.cli.doctor.local.bin.solstone.reachable.symlink.ready = { $wrapper_path } là liên kết tượng trưng tới { $brand } trên { $path_variable } tại { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.path.priority = đặt { $install_dir } trước { $other_dir } trên { $path_variable } của bạn

journal.cli.doctor.local.bin.solstone.reachable.windows.ready = { $brand } có trên { $path_variable } tại { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.repair = cài lại nhật ký để khôi phục { $executable }

journal.cli.doctor.local.bin.solstone.reachable.windows.terminal = mở cửa sổ terminal mới rồi thử lại; nếu vẫn không tìm thấy { $brand }, hãy cài lại nhật ký

journal.cli.doctor.local.bin.solstone.reachable.wrapper.install = chạy { $setup_command } để cài tệp lệnh bao { $brand } được quản lý

journal.cli.doctor.orphan.pdf.found = { $quantity ->
    *[other] { $count } bản gốc PDF chưa có bản chép lời tài liệu đọc được: { $paths }
}

journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable = không có thư mục chronicle

journal.cli.doctor.orphan.segment.pdf.clear = mọi bản gốc PDF đều có bản chép lời tài liệu đọc được

journal.cli.doctor.orphan.segment.pdf.repair = thêm { $transcript_file } đọc được cạnh bản gốc PDF, rồi chạy lại { $doctor_command }

journal.cli.doctor.package.executable.parent = tệp chạy không có thư mục cha

journal.cli.doctor.package.layout = không tìm thấy thư mục gốc mô-đun xử lý đóng gói từ thư mục tệp chạy { $directory }{ $newline }cấp cha đã duyệt { $ancestor }{ $newline }đề xuất site-packages: { $site }{ $newline }đề xuất bản mã nguồn ({ $pyproject } + { $git_dir }): { $checkout }{ $newline }mỏ neo chia sẻ bố cục { $bundle }, { $layout }, { $template }: { $install }{ $newline }đề xuất gói Apple { $journal_payload }: { $embedded }

journal.cli.doctor.package.missing = thư mục gốc bản cài { $root } thiếu thư mục { $path }

journal.cli.doctor.package.none = không có

journal.cli.doctor.package.target = { $newline }thư mục đích Cargo { $target } nằm ngoài mọi bản mã nguồn: tệp nhị phân dựng tại đó không tìm được dữ liệu gửi kèm, nên hãy giữ { $target_env } trong bản mã nguồn

journal.cli.doctor.package.unavailable = không tìm thấy thư mục gốc mô-đun xử lý đóng gói từ thư mục tệp chạy { $directory }

journal.cli.doctor.parakeet.coreml.configured = kiểm tra parakeet không đạt: bộ nhớ đệm đã cài { $installed } không khớp cấu hình { $configured }

journal.cli.doctor.parakeet.coreml.digest = kiểm tra parakeet không đạt: mã băm tài nguyên không khớp cho { $file }: cần { $expected }, thấy { $found }

journal.cli.doctor.parakeet.coreml.failed = kiểm tra parakeet không đạt: { $error }

journal.cli.doctor.parakeet.coreml.missing = kiểm tra parakeet không đạt: thiếu tài nguyên: { $file }

journal.cli.doctor.parakeet.coreml.missing.error = kiểm tra parakeet không đạt: thiếu tài nguyên: { $file }: { $error }

journal.cli.doctor.parakeet.coreml.sentinel = kiểm tra parakeet không đạt: tệp báo hiệu chưa sẵn sàng tại { $path }

journal.cli.doctor.parakeet.coreml.size = kiểm tra parakeet không đạt: kích thước tài nguyên không khớp cho { $file }: cần { $expected }, thấy { $found }

journal.cli.doctor.parakeet.coreml.unreadable = kiểm tra parakeet không đạt: không đọc được { $file }: { $error }

journal.cli.doctor.parakeet.cpp.executable = kiểm tra { $parakeet_cpp } không đạt: { $name } không chạy được tại { $path }

journal.cli.doctor.parakeet.cpp.missing = kiểm tra { $parakeet_cpp } không đạt: thiếu { $name } tại { $path }

journal.cli.doctor.parakeet.cpp.model = kiểm tra { $parakeet_cpp } không đạt: thiếu mô hình tại { $path }

journal.cli.doctor.parakeet.cpp.pin = tệp ghim { $parakeet_cpp } thiếu { $key }

journal.cli.doctor.parakeet.cpp.platform = { $parakeet_cpp } không được hỗ trợ trên { $os }/{ $arch }

journal.cli.doctor.parakeet.cpp.stt.ready.backend.not.selected = backend đã cấu hình không phải { $backend_name }; không áp dụng kiểm tra

journal.cli.doctor.parakeet.cpp.stt.ready.binary.unavailable = không khởi động được tệp nhị phân { $backend_name }

journal.cli.doctor.parakeet.cpp.stt.ready.install = { $backend_name } chưa sẵn sàng: tải xuống mô hình lời nói bằng { $provider_command }, hoặc cài lại nhật ký nếu thiếu trình trợ giúp đi kèm

journal.cli.doctor.parakeet.cpp.stt.ready.online = { $backend_name } sẵn sàng (trình trợ giúp và mô hình khớp gói đã ký, kết nối được tới trình trợ giúp)

journal.cli.doctor.parakeet.cpp.stt.ready.ready = { $backend_name } sẵn sàng (có trình trợ giúp đi kèm, đã cài mô hình, kết nối được tới trình trợ giúp)

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.install = cài môi trường chạy { $openmp } hệ thống cung cấp { $runtime_file }, rồi chạy lại { $doctor_command }

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.unavailable = không khởi động được { $backend_name }: không có môi trường chạy { $openmp } ({ $runtime_file })

journal.cli.doctor.parakeet.cpp.stt.ready.unsupported = { $backend_name } chỉ được hỗ trợ trên linux và windows

journal.cli.doctor.parakeet.helper.missing = không kết nối được tới trình trợ giúp { $parakeet }: nhật ký của bạn đang chạy nhưng trình trợ giúp thì không

journal.cli.doctor.parakeet.helper.offline = không kết nối được tới trình trợ giúp { $parakeet }: nhật ký của bạn không chạy

journal.cli.doctor.parakeet.helper.phase = không kết nối được tới trình trợ giúp { $parakeet }: nhật ký báo trạng thái là { $phase }

journal.cli.doctor.parakeet.helper.phase.checking = không kết nối được tới trình trợ giúp { $parakeet }: nhật ký báo trạng thái là đang kiểm tra

journal.cli.doctor.parakeet.helper.start = không kết nối được tới trình trợ giúp { $parakeet }; khởi động nhật ký của bạn: { $start_command }

journal.cli.doctor.parakeet.helper.status.unreachable = { $cause ->
    [absent] không kết nối được tới trình trợ giúp { $parakeet }: chưa có tiến trình chờ kết nối
    [unknown] không kết nối được tới trình trợ giúp { $parakeet }: không rõ có tiến trình chờ kết nối không
    [runtime] không kết nối được tới trình trợ giúp { $parakeet }: không có phản hồi
    [timeout] không kết nối được tới trình trợ giúp { $parakeet }: chờ phản hồi quá lâu
   *[transport] không kết nối được tới trình trợ giúp { $parakeet }: mất kết nối
}

journal.cli.doctor.parakeet.helper.unreachable = không kết nối được tới trình trợ giúp { $parakeet }: { $error }

journal.cli.doctor.parakeet.reinstall = cài lại nhật ký

journal.cli.doctor.path.repair = sửa chủ sở hữu và quyền của { $path }

journal.cli.doctor.platform.unsupported = không được hỗ trợ trên { $platform }

journal.cli.doctor.progress.check = đang kiểm tra { $name } ({ $seconds } giây)

journal.cli.doctor.progress.hash = đang xác minh { $member } ({ $seconds } giây): { $hashed } trên { $total } { $megabytes }

journal.cli.doctor.search.log.finished = không đọc được lượt kiểm tra tìm kiếm đã hoàn tất gần nhất: { $error }

journal.cli.doctor.search.log.unavailable = không có trạng thái chỉ mục tìm kiếm: { $error }

journal.cli.doctor.search.log.work = không đọc được danh sách tác vụ tìm kiếm: { $error }

journal.cli.doctor.sense.dispatch.capped.reason = ít nhất 99 lỗi gửi tác vụ Sense kể từ lần đồng bộ trình xử lý thành công gần nhất; lý do gần nhất: { $reason }

journal.cli.doctor.sense.dispatch.capped.unknown = ít nhất 99 lỗi gửi tác vụ Sense kể từ lần đồng bộ trình xử lý thành công gần nhất; không có lý do gần nhất

journal.cli.doctor.sense.dispatch.clear = không có lỗi gửi tác vụ Sense nào kể từ lần đồng bộ trình xử lý thành công gần nhất

journal.cli.doctor.sense.dispatch.count.invalid = trạng thái Sense chưa đầy đủ: không có số lỗi gửi tác vụ không âm hợp lệ

journal.cli.doctor.sense.dispatch.count.out.of.range = trạng thái Sense chưa đầy đủ: số lỗi gửi tác vụ vượt ngoài phạm vi hỗ trợ

journal.cli.doctor.sense.dispatch.errors.reason = { $quantity ->
    *[other] { $count } lỗi gửi tác vụ Sense kể từ lần đồng bộ trình xử lý thành công gần nhất; lý do gần nhất: { $reason }
}

journal.cli.doctor.sense.dispatch.errors.unknown = { $quantity ->
    *[other] { $count } lỗi gửi tác vụ Sense kể từ lần đồng bộ trình xử lý thành công gần nhất; không có lý do gần nhất
}

journal.cli.doctor.sense.dispatch.unreachable = { $cause ->
    [absent] không xác nhận được trạng thái gửi tác vụ Sense: chưa có tiến trình chờ kết nối
    [unknown] không xác nhận được trạng thái gửi tác vụ Sense: không rõ có tiến trình chờ kết nối không
    [runtime] không xác nhận được trạng thái gửi tác vụ Sense: không có phản hồi
    [timeout] không xác nhận được trạng thái gửi tác vụ Sense: chờ phản hồi quá lâu
   *[transport] không xác nhận được trạng thái gửi tác vụ Sense: mất kết nối
}

journal.cli.doctor.service.absent = không có dịch vụ nhật ký trên máy

journal.cli.doctor.service.conflict.warning = giải quyết cảnh báo xung đột trình giám sát macos trước khi thay đổi nhật ký của bạn

journal.cli.doctor.service.crash.list = liên tục khởi động lại vì lỗi: { $services }

journal.cli.doctor.service.identity.repair = chạy { $setup_command } để cài lại dịch vụ

journal.cli.doctor.service.identity.repair.force = chạy { $setup_command } từ bản cài này để làm mới dịch vụ

journal.cli.doctor.service.identity.target.absent = đơn vị dịch vụ sai định dạng: không có đích tệp chạy trong { $path }

journal.cli.doctor.service.identity.target.current = đích dịch vụ khớp bản cài hiện tại: { $raw } -> { $path }

journal.cli.doctor.service.identity.target.mismatch = đích dịch vụ không khớp: { $raw } phân giải tới { $resolved }, nhưng cần { $expected }

journal.cli.doctor.service.identity.windows.current = đích dịch vụ khớp bản cài hiện tại: { $command }

journal.cli.doctor.service.identity.windows.mismatch = đích dịch vụ không khớp: { $mismatch }

journal.cli.doctor.service.registration.unreadable = không đọc được đăng ký dịch vụ của nhật ký: { $reason }

journal.cli.doctor.service.restart.attempts = { $quantity ->
    *[other] { $name } ({ $attempts } lần thử khởi động lại)
}

journal.cli.doctor.service.running.logs = chạy { $logs_command }

journal.cli.doctor.service.running.pid.invalid = PID tiến trình con kiểm tra thử không vừa mã nhóm tiến trình

journal.cli.doctor.service.running.registration.no.reader = không có trình đọc đăng ký dịch vụ

journal.cli.doctor.service.running.restart = chạy { $restart_command }; nếu còn tiếp diễn, chạy { $logs_command }

journal.cli.doctor.service.running.running = dịch vụ nhật ký đang chạy

journal.cli.doctor.service.running.start = chạy { $start_command }

journal.cli.doctor.service.running.stopped = đã cài dịch vụ nhưng không chạy

journal.cli.doctor.service.running.unit.failed = đơn vị dịch vụ nhật ký bị lỗi

journal.cli.doctor.service.running.unreachable = { $cause ->
    [absent] không lấy được trạng thái: chưa có tiến trình chờ kết nối
    [unknown] không lấy được trạng thái: không rõ có tiến trình chờ kết nối không
    [runtime] không lấy được trạng thái: không có phản hồi
    [timeout] không lấy được trạng thái: chờ phản hồi quá lâu
   *[transport] không lấy được trạng thái: mất kết nối
}

journal.cli.doctor.skill.state.checkout.required = trạng thái skill điều hướng chỉ có từ bản mã nguồn

journal.cli.doctor.skill.state.conflict.fix = chuyển { $paths } sang chỗ khác nếu bạn muốn đặt bản của { $brand } ở đó, rồi chạy { $command }

journal.cli.doctor.skill.state.directories.missing = không có thư mục skill điều hướng

journal.cli.doctor.skill.state.install = chạy { $skills_command }

journal.cli.doctor.skill.state.install.project = chạy { $command }

journal.cli.doctor.skill.state.link.foreign = { $skill } trỏ tới nơi khác tại { $path }

journal.cli.doctor.skill.state.link.missing = thiếu { $skill } tại { $path }

journal.cli.doctor.skill.state.link.outdated = { $skill } đã cũ tại { $path }

journal.cli.doctor.skill.state.link.stale = liên kết skill điều hướng đã cũ tại { $path }

journal.cli.doctor.skill.state.links.ready = skill điều hướng { $brand }, journal đã cài và là bản mới nhất

journal.cli.doctor.skill.state.mixed.fix = chạy { $command } để cập nhật phần còn lại; chuyển { $paths } sang chỗ khác trước nếu bạn muốn đặt bản của { $brand } ở đó

journal.cli.doctor.source.default = mặc định

journal.cli.doctor.sources.days.more = { $days }, và { $more } ngày nữa

journal.cli.doctor.sources.fold.failed = { $quantity ->
    *[other] { $count } ngày xử lý không hoàn tất ({ $days })
}

journal.cli.doctor.sources.statistics.refresh = chạy { $command }; nếu còn tiếp diễn, kiểm tra log của nhật ký

journal.cli.doctor.sources.statistics.stale = không kiểm tra được: số liệu thống kê đã cũ { $hours } giờ

journal.cli.doctor.sources.unreadable = { $quantity ->
    *[other] không quét được { $count } ngày ({ $days })
}

journal.cli.doctor.sources.unreadable.cause = { $quantity ->
    *[other] không quét được { $count } ngày ({ $days }): { $day }: { $cause }
}

journal.cli.doctor.sources.unreadable.undated = { $quantity ->
    *[other] không quét được { $count } ngày ({ $days }): ngày đó: { $cause }
}

journal.cli.doctor.speakers.installation.app = bản cài { $speakers_name } chưa đầy đủ ({ $detail }). cách sửa: cài lại ứng dụng journal.

journal.cli.doctor.speakers.installation.journal = bản cài { $speakers_name } chưa đầy đủ ({ $detail }). cách sửa: cài lại nhật ký.

journal.cli.doctor.speakers.ready = bản cài { $command } đã sẵn sàng

journal.cli.doctor.speakers.reinstall.app = cài lại ứng dụng journal

journal.cli.doctor.speakers.unavailable = không có bản cài { $command }

journal.cli.doctor.status.error = LỖI

journal.cli.doctor.status.fail = KHÔNG ĐẠT

journal.cli.doctor.status.ok = OK

journal.cli.doctor.status.skip = BỎ QUA

journal.cli.doctor.status.warn = CẢNH BÁO

journal.cli.doctor.storage.inspection.log = quyền riêng tư bộ lưu trữ: { $error }

journal.cli.doctor.storage.privacy.choice = các tài khoản khác trên máy tính này có thể đọc nhật ký của bạn. không đặt được thư mục thành riêng tư trên ổ đĩa này. bạn có thể giữ ở ổ đĩa này hoặc chuyển sang ổ đĩa giữ thư mục riêng tư. để giữ ở đây, chọn tùy chọn đó trên trang trạng thái của nhật ký.

journal.cli.doctor.summary = { $total_quantity ->
    *[other] doctor: { $total } mục kiểm tra, { $failed } không đạt, { $warnings } { $warning_quantity ->
        *[other] cảnh báo
    }, { $skipped } bỏ qua, { $errors } { $error_quantity ->
        *[other] lỗi
    }
}

journal.cli.doctor.supervisor.conflict.clear = không có xung đột trình giám sát macOS (kiểm tra gốc: chỉ quét trình khởi chạy lạ; không thấy trình khởi chạy KeepAlive cạnh tranh)

journal.cli.doctor.supervisor.conflict.repair = { $quantity ->
    *[other] gỡ trình khởi chạy lạ trỏ tới { $app_path }: { $commands }; rồi chạy lại { $doctor_command }
}

journal.cli.doctor.supervisor.conflict.report = { $quantity ->
    *[other] xung đột trình giám sát macOS: { $count } trình khởi chạy { $keep_alive } lạ trỏ tới { $app_path }
}

journal.cli.doctor.supervisor.conflict.resolve = { $quantity ->
    *[other] giải quyết xung đột trình giám sát macOS trước: gỡ trình khởi chạy lạ trỏ tới { $app_path }: { $commands }; rồi chạy lại { $doctor_command }
}

journal.cli.doctor.supervisor.conflict.unsupported = không được hỗ trợ trên windows

journal.cli.doctor.sync.directory.required = mục con trong thư mục phẳng không phải thư mục: { $path }

journal.cli.doctor.sync.entry.changed = mục đã thay đổi trong lúc ghi nhận: { $reason }

journal.cli.doctor.sync.entry.invalid = mục không hợp lệ trong thư mục phẳng { $entry }: { $reason }

journal.cli.doctor.sync.entry.replaced = đã thay đổi hoặc biến mất trong lúc kiểm tra

journal.cli.doctor.sync.entry.unsafe = bản cài: cần bạn xem{ $newline }nhật ký của bạn chứa một mục không kiểm tra an toàn được.{ $newline }chuyển mục nêu dưới phần chi tiết ra khỏi thư mục `{ $sync_folder }` của nhật ký, rồi thử lại.{ $newline }{ $newline }chi tiết:{ $newline }đường dẫn: { $path }{ $newline }loại: { $entry_type }{ $newline }lý do: { $reason }

journal.cli.doctor.sync.entry.unsafe.bytes = bản cài: cần bạn xem{ $newline }nhật ký của bạn chứa một mục không kiểm tra an toàn được.{ $newline }chuyển mục nêu dưới phần chi tiết ra khỏi thư mục `{ $sync_folder }` của nhật ký, rồi thử lại.{ $newline }{ $newline }chi tiết:{ $newline }đường dẫn: { $path }{ $newline }loại: { $entry_type }{ $newline }lý do: { $reason }{ $newline }số byte của tên: { $bytes }

journal.cli.doctor.sync.entry.vanished = mục trong thư mục phẳng biến mất khi đang liệt kê: { $path }

journal.cli.doctor.sync.file.required = mục trong thư mục phẳng không phải tệp thường: { $path }

journal.cli.doctor.sync.folder.full = bản cài: cần bạn xem{ $newline }nhật ký của bạn có quá nhiều mục để kiểm tra an toàn.{ $newline }xem lại các mục trong thư mục `{ $sync_folder }` của nhật ký. chỉ chuyển các mục bạn biết không thuộc nơi đó cho đến khi còn tối đa 256 mục, rồi thử lại.{ $newline }{ $newline }chi tiết:{ $newline }thư mục: { $folder }{ $newline }số mục tìm thấy: hơn 256{ $newline }kiểm tra tối đa: 256

journal.cli.doctor.sync.folder.unsafe = bản cài: cần bạn xem{ $newline }một phần nhật ký của bạn không kiểm tra an toàn được.{ $newline }kiểm tra đường dẫn nêu dưới phần chi tiết. đó phải là thư mục thường bên trong nhật ký mà bạn mở được trước khi thử lại.{ $newline }{ $newline }chi tiết:{ $newline }đường dẫn: { $path }{ $newline }lý do: { $reason }

journal.cli.doctor.sync.heartbeat = bản cài: cần bạn xem{ $newline }có tín hiệu định kỳ gần đây từ một lần chạy khác.{ $newline }chờ một lát, rồi thử lại.

journal.cli.doctor.sync.identity.changed = danh tính thư mục phẳng đã thay đổi: { $path }

journal.cli.doctor.sync.io = không thực hiện được { $operation } cho { $path }: { $reason }

journal.cli.doctor.sync.kind.blockdevice = thiết bị khối

journal.cli.doctor.sync.kind.characterdevice = thiết bị ký tự

journal.cli.doctor.sync.kind.directory = thư mục

journal.cli.doctor.sync.kind.fifo = pipe có tên

journal.cli.doctor.sync.kind.other = đối tượng hệ thống tệp khác

journal.cli.doctor.sync.kind.regularfile = tệp thường

journal.cli.doctor.sync.kind.socket = socket Unix

journal.cli.doctor.sync.kind.symlink = liên kết tượng trưng

journal.cli.doctor.sync.local = chỉ trên máy tính này ({ $host })

journal.cli.doctor.sync.path.invalid = đường dẫn thư mục phẳng không hợp lệ { $path }: { $reason }

journal.cli.doctor.sync.peer.legacy = chỉ trên máy tính này ({ $host }){ $newline }  trình ghi khác gần nhất: { $writer } (máy cũ { $prefix }...)

journal.cli.doctor.sync.peer.unknown = chỉ trên máy tính này ({ $host }){ $newline }  trình ghi khác gần nhất: { $writer } (tín hiệu định kỳ không xác định)

journal.cli.doctor.sync.peer.writer = chỉ trên máy tính này ({ $host }){ $newline }  trình ghi khác gần nhất: { $writer } (trình ghi { $prefix }... lần chạy { $run })

journal.cli.doctor.sync.reason.disappeared = mục biến mất trong lúc ghi nhận

journal.cli.doctor.sync.reason.nonregular = không phải tệp thường ({ $kind })

journal.cli.doctor.sync.reason.oversized = tệp thường nặng { $size } byte, giới hạn là { $limit }

journal.cli.doctor.sync.reason.read = không đọc được tệp đã ghi nhận

journal.cli.doctor.sync.size = quá lớn để kiểm tra: { $path } ({ $kind }) nặng { $size } byte, vượt giới hạn { $limit }

journal.cli.doctor.sync.symlink = mục con trong thư mục phẳng là liên kết tượng trưng: { $path }

journal.cli.doctor.sync.unsupported = bản cài: cần bạn xem{ $newline }nền tảng này không hỗ trợ quét lại đồng bộ.

journal.cli.doctor.sync.unverifiable = bản cài: cần bạn xem{ $newline }không xác minh được trạng thái khởi động.{ $newline }chờ một lát, rồi thử lại.

journal.cli.doctor.sync.waiting = bản cài: đang chờ{ $newline }tìm thấy tín hiệu định kỳ gần đây từ một lần chạy khác.{ $newline }ứng dụng { $brand } đang chờ để kiểm tra xem hoạt động đó có tiếp tục không. ứng dụng sẽ kiểm tra lại sớm.

journal.cli.doctor.task.pace.about.cap = có tác vụ đang chạy lâu; tác vụ sẽ tự dừng nếu vượt hạn mức, không cần làm gì trừ khi còn tiếp diễn

journal.cli.doctor.task.pace.healthy = các tác vụ chạy đúng nhịp

journal.cli.doctor.task.pace.retry.wait = suy nghĩ không thành công vài lần. nhật ký của bạn đang chờ vài phút trước khi thử lại.

journal.cli.doctor.task.pace.status.unavailable = không có trạng thái trình giám sát

journal.cli.doctor.task.queue.holds.absent = không có bản ghi phân vùng tác vụ đang chạy hoặc đang giữ

journal.cli.doctor.task.queue.holds.clear = mọi bản ghi phân vùng tác vụ đều sạch

journal.cli.doctor.tasks.duration = { $task } ({ $seconds } giây trên hạn mức { $limit } giây)

journal.cli.doctor.tasks.long = đang chạy lâu: { $tasks }

journal.cli.doctor.transcription.unretryable = { $quantity ->
    *[other] { $count } bản ghi âm mà nhật ký sẽ không tự thử lại ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
}

journal.cli.doctor.unretryable.transcribe.input.clear = 0 bản ghi âm mà nhật ký sẽ không tự thử lại (trình xử lý: { $handler }, { $reason_key }: { $reason_code })

journal.cli.doctor.unretryable.transcribe.input.days.unreadable = không đọc được các ngày chronicle: { $error }

journal.cli.doctor.unretryable.transcribe.input.directory.unreadable = không đọc được thư mục đoạn { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.entry.unreadable = không đọc được mục đoạn trong { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.handler.missing = bản ghi xử lý trong { $path } thiếu trường handler

journal.cli.doctor.unretryable.transcribe.input.identity.invalid = mã định danh đoạn không hợp lệ trong { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.open = không mở được { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.read = không đọc được { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.encoding = hàng đầu tiên trong { $path } không phải utf-8 hợp lệ: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.json = hàng đầu tiên trong { $path } không phải json hợp lệ: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.large = hàng đầu tiên trong { $path } vượt giới hạn byte

journal.cli.doctor.unretryable.transcribe.input.row.unavailable = không xác định được hàng đầu tiên trong { $path } hoặc hàng vượt giới hạn byte

journal.cli.doctor.unretryable.transcribe.input.scan.failed = không xác định được số bản ghi âm mà nhật ký sẽ không tự thử lại ({ $reason })

journal.cli.doctor.unretryable.transcribe.input.segments.unreadable = không liệt kê được các đoạn cho ngày { $day }: { $error }

journal.cli.doctor.usage.argument = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: đối số không mong đợi

journal.cli.doctor.usage.formats = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: không dùng chung được { $json_flag } và { $jsonl_flag }

journal.cli.doctor.usage.port = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $port_flag } cần một số nguyên

journal.cli.doctor.vad.contract = trình trợ giúp { $vad } đã chạy nhưng không báo quy ước giao tiếp closed-stdin (mã thoát { $exit_code }): { $stderr }

journal.cli.doctor.vad.executable = không xác định được tệp chạy hiện tại cho trình trợ giúp { $vad }: { $error }

journal.cli.doctor.vad.layout = việc tra cứu trình trợ giúp { $vad } nằm ngoài dữ liệu gửi kèm đã ký của ứng dụng đang chạy

journal.cli.doctor.vad.loader = trình trợ giúp { $vad } không tải được { $library }

journal.cli.doctor.vad.missing = thiếu tệp nhị phân trình trợ giúp { $vad }: { $path }

journal.cli.doctor.vad.parent = tệp chạy hiện tại không có thư mục cha để tra cứu trình trợ giúp { $vad }

journal.cli.doctor.vad.probe.log = không kiểm tra thử được trình trợ giúp { $vad }: { $error }

journal.cli.doctor.vad.ready = trình trợ giúp { $vad } khởi chạy được (quy ước giao tiếp closed-stdin)

journal.cli.doctor.vad.repair.install = cài lại nhật ký, rồi chạy lại { $doctor_command }

journal.cli.doctor.vad.repair.install.app = cài lại ứng dụng journal, rồi chạy lại { $doctor_command }

journal.cli.doctor.vad.repair.restart = khởi động lại nhật ký, rồi chạy lại { $doctor_command }; nếu vẫn hết thời gian chờ, cài lại nhật ký

journal.cli.doctor.vad.repair.restart.app = khởi động lại ứng dụng journal, rồi chạy lại { $doctor_command }; nếu vẫn hết thời gian chờ, cài lại ứng dụng journal

journal.cli.doctor.vad.spawn = không chạy được trình trợ giúp { $vad }: { $cause }

journal.cli.doctor.vad.timeout = trình trợ giúp { $vad } không thoát trong { $timeout }

journal.cli.doctor.vad.unresolved = không phân giải được đường dẫn trình trợ giúp { $vad }: { $cause }

journal.cli.doctor.windows.onnx.helper = trình trợ giúp { $onnx } không phải thành viên đã khai báo của dữ liệu gửi kèm đã ký của ứng dụng

journal.cli.doctor.windows.onnx.member = dữ liệu gửi kèm đã ký của ứng dụng { $onnx } từ chối { $member }: { $error }

journal.cli.doctor.windows.onnx.platform = việc xác minh gói { $onnx } trên { $windows } cần môi trường chạy { $windows }

journal.cli.doctor.windows.onnx.verification = không xác minh được dữ liệu gửi kèm đã ký của ứng dụng { $onnx }: { $error }

journal.cli.doctor.windows.parakeet.executable = không xác định được tệp chạy journal đang chạy: { $error }

journal.cli.doctor.windows.parakeet.layout = tệp chạy journal đang chạy không nằm trong thư mục bin của gói: { $path }

journal.cli.doctor.windows.parakeet.member = dữ liệu gửi kèm đã ký của ứng dụng { $parakeet_name } từ chối { $member }: { $error }

journal.cli.doctor.windows.parakeet.parent = tệp chạy journal đang chạy không có thư mục chứa: { $path }

journal.cli.doctor.windows.parakeet.platform = việc xác minh gói { $parakeet_name } trên Windows cần môi trường chạy Windows

journal.cli.doctor.windows.parakeet.root = thư mục bin của gói không có thư mục gốc gói: { $path }

journal.cli.doctor.windows.parakeet.verification = không xác minh được dữ liệu gửi kèm đã ký của ứng dụng { $parakeet_name }: { $error }

journal.cli.importer.arg.archive.conflict.commands = đối số không nhận diện được: các lệnh kho âm thanh cũ xung đột nhau

journal.cli.importer.arg.archive.conflict.flags = đối số không nhận diện được: các cờ kho âm thanh cũ xung đột nhau

journal.cli.importer.arg.archive.identity.scope = --archive-identity chỉ hợp lệ khi dùng với --audio-archive

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity phải là mã định danh SHA-256

journal.cli.importer.arg.error = solstone journal importer: lỗi: { $detail }

journal.cli.importer.arg.expected.one = đối số { $argument }: cần một đối số

journal.cli.importer.arg.facet.scope = --facet chỉ hợp lệ khi nhập một tệp âm thanh hoặc văn bản, hoặc bản nhập dữ liệu cơ thể

journal.cli.importer.arg.invalid.int = đối số { $flag }: giá trị số nguyên không hợp lệ: '{ $value }'

journal.cli.importer.arg.media.required = thiếu đối số bắt buộc: media

journal.cli.importer.arg.offset.limit.scope = đối số không nhận diện được: --offset/--limit chỉ hợp lệ khi dùng với --audio-archive-members

journal.cli.importer.arg.resume.scope = đối số không nhận diện được: --resume chỉ hợp lệ khi dùng với --audio-archive

journal.cli.importer.arg.source.zone.scope = đối số không nhận diện được: --source-zone chỉ hợp lệ khi dùng với --audio-archive

journal.cli.importer.arg.unrecognized = đối số không nhận diện được: { $arguments }

journal.cli.importer.arg.usage = cách dùng: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = tệp nén { $run_id }: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.changed = tệp nén đã thay đổi sau khi xem trước; hãy xem trước lại

journal.cli.importer.audio.archive.complete.line2 = đã lưu { $parts } vào { $tiles }; { $pending } đang chờ xử lý, { $processed } đã xử lý, { $unavailable } không có sẵn, { $rejected } bị từ chối

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] lần chạy kho âm thanh cũ mới: { $run_id }
    [resume] đã tiếp tục lần chạy kho âm thanh cũ: { $run_id }
   *[unchanged] lần chạy kho âm thanh cũ, không còn gì để lưu: { $run_id }
}

journal.cli.importer.audio.archive.dry.run.resume = dùng --audio-archive-status để kiểm tra lần chạy đã được chấp nhận

journal.cli.importer.audio.archive.failed = không xử lý được kho âm thanh cũ: { $error }

journal.cli.importer.audio.archive.folder.needs.zone = thư mục cần --source-zone

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.header = không đưa vào:

journal.cli.importer.audio.archive.left.out.inline = không đưa vào: { $counts }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] không dùng được tệp
    [unreadable] không đọc được tệp
    [unsupported] bị hỏng hoặc không phải loại tệp nhập được
    [changed] tệp đã thay đổi sau khi đọc lần đầu
    [bad_duration] bản ghi âm rỗng
    [unsettled_time] chưa rõ giờ bắt đầu
    [nonexistent_local_time] giờ bắt đầu bị nhảy qua khi đổi giờ
    [conflicting_evidence] các mốc giờ bắt đầu không khớp
    [interval_conflict] trùng với bản ghi âm khác
    [held_by_existing_run] đã nằm trong lần chạy khác
    [duplicate_member] bản ghi âm giống vậy đã có trong lần chạy này
    [published_tile] đã có nội dung lưu cho thời điểm đó
   *[other] lý do khác
}

journal.cli.importer.audio.archive.members.failed = không liệt kê được tệp thành viên của kho âm thanh cũ: { $error }

journal.cli.importer.audio.archive.members.included = đã đưa vào

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes } byte, { $duration } ms): { $state }

journal.cli.importer.audio.archive.members.summary = tệp thành viên kho âm thanh cũ: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = xem trước kho âm thanh cũ: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.progress.saved = đã lưu { $saved } trên { $total } ({ $tiles })

journal.cli.importer.audio.archive.span.line = khoảng: { $span }

journal.cli.importer.audio.archive.span.none = không có

journal.cli.importer.audio.archive.span.range = từ { $first } đến { $last }

journal.cli.importer.audio.archive.status.failed = không lấy được trạng thái kho âm thanh cũ: { $error }

journal.cli.importer.audio.archive.status.summary = trạng thái kho âm thanh cũ: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = múi giờ đã thay đổi sau khi xem trước; hãy xem trước lại

journal.cli.importer.audio.complete = nhập âm thanh thường hoàn tất: { $outcome }

journal.cli.importer.audio.dropped.notice = không nhập được một phần bản ghi âm này: { $ranges } tính từ đầu bản ghi âm. các phần khác đã nằm trong nhật ký của bạn, và nhập lại tệp này sẽ thêm các phần đó lần thứ hai.

journal.cli.importer.audio.dropped.range = từ { $start } đến { $end }

journal.cli.importer.audio.failed = không nhập được âm thanh: { $error }

journal.cli.importer.audio.manifest.failed = đã lưu bản nhập âm thanh vào nhật ký của bạn, nhưng không đánh dấu được tệp này đã nhập, nên nhập lại sẽ thêm lần thứ hai: { $error }

journal.cli.importer.audio.processing.failed = không xử lý được bản nhập âm thanh: { $segments }

journal.cli.importer.audio.processing.stalled = bản nhập âm thanh vẫn đang xử lý khi trình nhập hết chờ: { $segments }

journal.cli.importer.audio.runtime.failed = môi trường chạy nhập âm thanh gặp lỗi: { $error }

journal.cli.importer.backends.header = backend có thể đồng bộ:

journal.cli.importer.blog.by = của { $value }

journal.cli.importer.blog.choose = chọn…

journal.cli.importer.blog.clock = khi đồng hồ lùi giờ, các bài này dùng lần nào của mốc giờ đó?

journal.cli.importer.blog.comments = gồm bình luận kèm tác giả

journal.cli.importer.blog.conflict = thêm phiên bản này của { $value } vào nhật ký của bạn nữa?

journal.cli.importer.blog.current.mood = tâm trạng đã ghi nhận: { $value }

journal.cli.importer.blog.current.music = nhạc: { $value }

journal.cli.importer.blog.description = đưa bài đăng và bình luận từ blog cũ vào nhật ký của bạn

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = lần đầu tiên

journal.cli.importer.blog.future = bài có ngày trong tương lai

journal.cli.importer.blog.kept = nhật ký của bạn đã giữ bản sao bản xuất blog

journal.cli.importer.blog.later = lần thứ hai

journal.cli.importer.blog.links = tham chiếu tệp phương tiện giữ dạng liên kết: { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = bài không có ngày dùng được

journal.cli.importer.blog.missingid = bài không có id

journal.cli.importer.blog.name = tên blog này (dùng cùng tên cho các bản xuất khác của blog)

journal.cli.importer.blog.no = không

journal.cli.importer.blog.on = trả lời bài { $value }

journal.cli.importer.blog.originals = giữ bản sao tệp phương tiện đính kèm

journal.cli.importer.blog.orphans = phản hồi không có bài tương ứng trong bản xuất này: { $value }

journal.cli.importer.blog.other = trang blog khác

journal.cli.importer.blog.partial = tiếp tục mà không có các mục liệt kê ở trên?

journal.cli.importer.blog.platform = blog này đến từ đâu?

journal.cli.importer.blog.reply = trả lời

journal.cli.importer.blog.revised = phiên bản khác của bài này

journal.cli.importer.blog.revision = thêm phiên bản này

journal.cli.importer.blog.skip = bỏ qua phiên bản này

journal.cli.importer.blog.skipped = bài đã bỏ qua: { $value }

journal.cli.importer.blog.undated = chưa rõ ngày trả lời, hiển thị ở ngày của bài

journal.cli.importer.blog.unplacedmedia = tệp phương tiện không có bài tương ứng

journal.cli.importer.blog.untitled = bài chưa đặt tên

journal.cli.importer.blog.yes = có

journal.cli.importer.blog.zone = múi giờ blog đã dùng

journal.cli.importer.body.apple.already.ran = bản nhập này đã chạy rồi nên chưa đưa gì vào. bắt đầu bản nhập mới từ thẻ Apple Health.

journal.cli.importer.body.apple.card.only = --import-id chỉ dùng khi lưu bản xuất Apple Health từ thẻ của Apple Health, nên chưa đưa gì vào.

journal.cli.importer.body.apple.preview.intro = đây có vẻ là bản xuất Apple Health. khi lưu sẽ đọc { $head }, và { $tail }.

journal.cli.importer.body.apple.preview.moves = { $quantity ->
    *[other] nếu chọn có, tối đa { $count } bản ghi đã có trong danh sách dưới khía cạnh khác có thể được chuyển.
}

journal.cli.importer.body.apple.preview.span = phạm vi từ { $first } đến { $last }: { $workouts }, { $nights } ghép từ các giai đoạn ngủ, { $mindful }, { $readings }, { $daily } và { $logged }.

journal.cli.importer.body.apple.reads.daily = tổng trong ngày như số bước và quãng đường

journal.cli.importer.body.apple.reads.logged = mục ghi chép như thức ăn và triệu chứng

journal.cli.importer.body.apple.reads.mindful = thời gian chú tâm

journal.cli.importer.body.apple.reads.readings = nhịp tim và các số đo khác

journal.cli.importer.body.apple.reads.sleep = giấc ngủ

journal.cli.importer.body.apple.reads.workouts = buổi tập

journal.cli.importer.body.apple.unknown.import = --import-id không trỏ tới bản nhập nào nên chưa đưa gì vào.

journal.cli.importer.body.apple.whole = bản nhập Apple Health luôn đọc toàn bộ tệp xuất nên không nhận --date-from, --date-to hay --force. không lưu gì; chạy lại mà không có các cờ đó.

journal.cli.importer.body.apple.wrong.export = bản nhập đó không chứa tệp xuất này nên chưa đưa gì vào.

journal.cli.importer.body.days.hidden = { $quantity ->
    *[other] { $count } ngày dữ liệu cơ thể đã được ẩn trong bản xuất, nên cũng được ẩn trong nhật ký này.
}

journal.cli.importer.body.facet.ask.existing = xếp buổi tập, giấc ngủ và dữ liệu cơ thể khác vào khía cạnh bạn đặt tên { $facet }?

journal.cli.importer.body.facet.ask.make.body = tạo khía cạnh cơ thể cho buổi tập, giấc ngủ và dữ liệu cơ thể khác?

journal.cli.importer.body.facet.ask.unmute = khía cạnh cơ thể đang tắt tiếng. bật tiếng lại cho buổi tập, giấc ngủ và dữ liệu cơ thể khác?

journal.cli.importer.body.facet.moves.body = { $quantity ->
    *[other] nếu chọn có, tối đa { $count } bản ghi đã có trong danh sách trên màn hình hoạt động có thể được chuyển khỏi { $from }.
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
    *[other] nếu chọn có, { $count } buổi tập đã xếp sẽ được chuyển khỏi { $from }.
}

journal.cli.importer.body.facet.no.means.body = nếu bạn chọn không, buổi tập và giấc ngủ mới không hiện trên màn hình hoạt động, và tác nhân AI bị giới hạn ở một số khía cạnh sẽ không thấy. tìm kiếm và màn hình cơ thể vẫn hiển thị.

journal.cli.importer.body.facet.no.means.strava = nếu bạn chọn không, buổi tập mới không hiện trên màn hình hoạt động, không trích xuất người hay vật từ buổi tập đó, và tác nhân AI bị giới hạn ở một số khía cạnh sẽ không thấy. tìm kiếm và màn hình cơ thể vẫn hiển thị.

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = không lưu được câu trả lời của bạn: { $error }

journal.cli.importer.body.oura.bad.date = { $flag } nhận ngày dạng 2026-01-31, nhưng { $text } không đúng dạng đó. chưa đọc gì.

journal.cli.importer.body.oura.date.to.needs.from = --date-to cần đi kèm --date-from. chưa đọc gì.

journal.cli.importer.body.oura.range.future = khoảng ngày đó vượt qua hôm nay, mà Oura chưa có dữ liệu ở đó. chưa đọc gì.

journal.cli.importer.body.oura.window.conflict = chỉ dùng --window-days hoặc ngày, không dùng cả hai. chưa đọc gì.

journal.cli.importer.body.oura.window.zero = --window-days cần ít nhất một ngày. chưa đọc gì.

journal.cli.importer.body.zones.hours = { $quantity ->
    *[other] { $count } giờ dữ liệu { $source } có thể hiển thị sai thời gian: dữ liệu được lưu ở múi giờ khác với múi giờ nhật ký này đang giữ cho { $source }.
}

journal.cli.importer.body.zones.under.hour = dưới một giờ dữ liệu { $source } có thể hiển thị sai thời gian: dữ liệu được lưu ở múi giờ khác với múi giờ nhật ký này đang giữ cho { $source }.

journal.cli.importer.connect.available = backend kết nối được: oura, plaud

journal.cli.importer.connect.oura.both.required = Oura cần cả client id và client secret nên không lưu gì.

journal.cli.importer.connect.oura.done = đã kết nối Oura, và kết nối đã được lưu trong cài đặt của nhật ký này.

journal.cli.importer.connect.oura.scopes = quyền được yêu cầu: { $scopes }

journal.cli.importer.connect.unknown.backend = không rõ backend kết nối: { $backend }

journal.cli.importer.count.attendee = { $quantity ->
    *[other] { $count } người tham dự riêng biệt
}

journal.cli.importer.count.calendar.event = { $quantity ->
    *[other] { $count } sự kiện trên lịch
}

journal.cli.importer.count.conversation = { $quantity ->
    *[other] { $count } cuộc trò chuyện
}

journal.cli.importer.count.daily.total = { $quantity ->
    *[other] { $count } tổng trong ngày
}

journal.cli.importer.count.day = { $quantity ->
    *[other] { $count } ngày
}

journal.cli.importer.count.entity = { $quantity ->
    *[other] { $count } thực thể
}

journal.cli.importer.count.event = { $quantity ->
    *[other] { $count } sự kiện
}

journal.cli.importer.count.facet = { $quantity ->
    *[other] { $count } khía cạnh
}

journal.cli.importer.count.logged.entry = { $quantity ->
    *[other] { $count } mục ghi chép
}

journal.cli.importer.count.member = { $quantity ->
    *[other] { $count } tệp thành viên
}

journal.cli.importer.count.message = { $quantity ->
    *[other] { $count } tin nhắn
}

journal.cli.importer.count.mindful.session = { $quantity ->
    *[other] { $count } phiên chú tâm
}

journal.cli.importer.count.night = { $quantity ->
    *[other] { $count } đêm
}

journal.cli.importer.count.part = { $quantity ->
    *[other] { $count } phần
}

journal.cli.importer.count.pdf.document = { $quantity ->
    *[other] { $count } tài liệu
}

journal.cli.importer.count.reading = { $quantity ->
    *[other] { $count } số đo
}

journal.cli.importer.count.recording = { $quantity ->
    *[other] { $count } bản ghi âm
}

journal.cli.importer.count.segment = { $quantity ->
    *[other] { $count } đoạn
}

journal.cli.importer.count.source.byte = { $quantity ->
    *[other] { $count } byte nguồn
}

journal.cli.importer.count.tile = { $quantity ->
    *[other] { $count } mảnh âm thanh
}

journal.cli.importer.count.total.page = { $quantity ->
    *[other] { $count } trang (tổng cộng)
}

journal.cli.importer.count.warning = { $quantity ->
    *[other] { $count } cảnh báo
}

journal.cli.importer.count.workout = { $quantity ->
    *[other] { $count } buổi tập
}

journal.cli.importer.desktop.exe.no.parent = tệp chạy hiện tại không có thư mục cha

journal.cli.importer.desktop.missing.sibling = thiếu tệp chạy cùng cấp { $path }

journal.cli.importer.embedded.body.refusal = bản xuất Apple Health và dữ liệu Oura được đưa vào từ nhật ký trên máy tính, nên chưa đưa gì vào.

journal.cli.importer.error.apple.inspect = không kiểm tra được bản xuất Apple Health; thử lại bằng bản xuất hợp lệ

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" không phải khía cạnh chưa tắt tiếng của bạn nên chưa nhập gì. các khía cạnh chưa tắt tiếng: { $enabled }

journal.cli.importer.error.facet.scope = --facet chỉ áp dụng cho tệp âm thanh, tệp văn bản thường hoặc bản nhập dữ liệu cơ thể nên chưa nhập gì; hãy nhập mục này không kèm cờ đó

journal.cli.importer.error.facets.unreadable = không đọc được các khía cạnh của bạn nên chưa nhập gì: { $error }

journal.cli.importer.error.no.facet.conflict = đối số --no-facet: không dùng chung được với đối số --facet

journal.cli.importer.error.no.facet.scope = --no-facet chỉ áp dụng cho bản nhập dữ liệu cơ thể nên chưa nhập gì; hãy nhập mục này không kèm cờ đó

journal.cli.importer.error.preview.failed = không xem trước được bản nhập: { $error }

journal.cli.importer.error.stopped = đã dừng nhập

journal.cli.importer.error.timestamp.format = dấu thời gian phải theo dạng YYYYMMDD_HHMMSS

journal.cli.importer.error.timestamp.format.offset = dấu thời gian phải có dạng YYYYMMDD_HHMMSS, hoặc ngày giờ kèm độ lệch múi giờ như 2025-11-02T01:30:00-07:00

journal.cli.importer.error.unknown.source = không rõ nguồn nhập: { $source }

journal.cli.importer.error.zone.changed.preview = múi giờ đã thay đổi sau khi xem trước; hãy xem trước lại trước khi nhập

journal.cli.importer.facebook.added = mục đã thêm: { $value }

journal.cli.importer.facebook.album = ảnh thêm lên Facebook

journal.cli.importer.facebook.albumpicturesadded = ảnh chỉ có trong album của bạn được đưa vào, mỗi ảnh theo ngày được thêm lên Facebook: { $value }

journal.cli.importer.facebook.albumpicturesleft = ảnh trong album không đưa vào vì nhật ký không xác định được ảnh nào cũng có trên bài đăng: { $value }

journal.cli.importer.facebook.already = đã đưa vào trước đó: { $value }

journal.cli.importer.facebook.archived = bài đăng Facebook đã lưu trữ

journal.cli.importer.facebook.chatpicturesadded = ảnh kèm trò chuyện của bạn: { $value }

journal.cli.importer.facebook.chatpicturesheld = ảnh trong trò chuyện không thêm vì ảnh hoặc tin nhắn đã được đưa vào trước đó: { $value }

journal.cli.importer.facebook.chatpicturesleft = ảnh trong trò chuyện không đưa vào vì nhật ký không chắc ảnh thuộc trò chuyện hay tin nhắn nào: { $value }

journal.cli.importer.facebook.chatpicturesover = ảnh không đưa vào vì mỗi 5 phút trò chuyện chỉ nhận tối đa 20 ảnh: { $value }

journal.cli.importer.facebook.chats = trò chuyện Messenger, chưa đưa vào: { $value }

journal.cli.importer.facebook.comment = bình luận Facebook

journal.cli.importer.facebook.dated = ngày bạn đặt: { $value }

journal.cli.importer.facebook.description = đưa bài đăng, bình luận, sự kiện và trò chuyện Messenger từ bản xuất Facebook vào

journal.cli.importer.facebook.edited = đã sửa từ khi bạn đưa vào lần đầu, giữ nguyên như cũ: { $value }

journal.cli.importer.facebook.event = sự kiện Facebook

journal.cli.importer.facebook.friend = bạn mới trên Facebook

journal.cli.importer.facebook.going = bạn đã báo sẽ tham gia

journal.cli.importer.facebook.group = nhóm: { $value }

journal.cli.importer.facebook.groupcomment = bình luận nhóm Facebook

journal.cli.importer.facebook.groupjoin = đã tham gia nhóm Facebook

journal.cli.importer.facebook.grouppost = bài đăng nhóm Facebook

journal.cli.importer.facebook.held = đây là trò chuyện bạn đã đưa vào trước đó, hay là trò chuyện khác trong bản xuất này? { $value }

journal.cli.importer.facebook.heldchoose = chưa trả lời, không đưa vào

journal.cli.importer.facebook.heldlater = còn trò chuyện cần hỏi bạn, tạm không đưa vào: { $value }. nhập lại bản xuất này để trả lời.

journal.cli.importer.facebook.heldseparate = không, là trò chuyện riêng

journal.cli.importer.facebook.heldthat = đúng, chính là trò chuyện { $value }

journal.cli.importer.facebook.heldwaiting = trò chuyện không đưa vào cho đến khi bạn trả lời: { $value }

journal.cli.importer.facebook.hosted = bạn đã tổ chức sự kiện này

journal.cli.importer.facebook.html = bản xuất này ở định dạng HTML. hãy xuất lại thông tin của bạn và chọn định dạng JSON.

journal.cli.importer.facebook.inalbum = album: { $value }

journal.cli.importer.facebook.media = ảnh, video và tệp âm thanh, chưa đưa vào: { $value }

journal.cli.importer.facebook.mediaonly = tệp ZIP này chỉ có ảnh và video. trên màn hình nhập, mở tệp ZIP có bài đăng hoặc trò chuyện trước, rồi thêm tệp này trước khi nhập.

journal.cli.importer.facebook.messages = tin nhắn cần thêm: { $value }

journal.cli.importer.facebook.messagesadded = tin nhắn đã thêm: { $value }

journal.cli.importer.facebook.messagesalready = tin nhắn đã đưa vào trước đó: { $value }

journal.cli.importer.facebook.messagesedited = tin nhắn đã sửa từ khi bạn đưa vào lần đầu, giữ nguyên như cũ: { $value }

journal.cli.importer.facebook.messagesundated = tin nhắn không đưa vào vì không có ngày dùng được: { $value }

journal.cli.importer.facebook.newchats = trò chuyện Messenger có tin nhắn để thêm: { $value }

journal.cli.importer.facebook.nothing = không có bài đăng, bình luận, sự kiện hay trò chuyện nào để đưa vào từ bản xuất này.

journal.cli.importer.facebook.notyours = trò chuyện bạn chưa từng nhắn, không đưa vào: { $value }

journal.cli.importer.facebook.otherpage = bài đăng Facebook trên trang hoặc hồ sơ khác

journal.cli.importer.facebook.otherpeople = bài đăng người khác viết trên dòng thời gian của bạn, không đưa vào: { $value }

journal.cli.importer.facebook.partial = tiếp tục mà không có các tệp không đọc được

journal.cli.importer.facebook.picturechoice = ảnh trên bài đăng và trong album của bạn

journal.cli.importer.facebook.picturechoicechats = ảnh trong bản xuất này

journal.cli.importer.facebook.pictures = ảnh và video chưa đưa vào: { $value }

journal.cli.importer.facebook.picturesadded = ảnh kèm bài đăng của bạn: { $value }

journal.cli.importer.facebook.pictureselsewhere = ảnh không tìm thấy nhưng có thể nằm trong tệp ZIP khác của bản xuất này: { $value }

journal.cli.importer.facebook.picturesheld = ảnh không thêm vì bài đăng đã được đưa vào trước đó: { $value }

journal.cli.importer.facebook.picturesinchats = đưa bản sao nhỏ từ bài đăng, album và các trò chuyện bạn đưa vào

journal.cli.importer.facebook.picturesmissing = ảnh không đưa vào vì không tìm thấy: { $value }

journal.cli.importer.facebook.picturesnone = không đưa vào

journal.cli.importer.facebook.picturesnoroom = máy tính chạy nhật ký không đủ dung lượng trống cho các ảnh này. hãy giải phóng dung lượng hoặc không đưa ảnh vào.

journal.cli.importer.facebook.picturesonposts = đưa bản sao nhỏ từ bài đăng và album của bạn vào

journal.cli.importer.facebook.picturesover = ảnh không đưa vào vì mỗi 5 phút bài đăng chỉ nhận tối đa 20 ảnh: { $value }

journal.cli.importer.facebook.picturesposts = đưa bản sao nhỏ vào

journal.cli.importer.facebook.picturesunusable = ảnh không đưa vào vì quá lớn, là ảnh động hoặc không đọc được: { $value }

journal.cli.importer.facebook.place = địa điểm: { $value }

journal.cli.importer.facebook.post = bài đăng Facebook

journal.cli.importer.facebook.reach = lùi lại bao xa khi đưa trò chuyện Messenger vào

journal.cli.importer.facebook.reachall = tất cả

journal.cli.importer.facebook.reachchoose = chọn lùi lại bao xa

journal.cli.importer.facebook.reachfive = 5 năm qua

journal.cli.importer.facebook.reachnone = không đưa trò chuyện vào

journal.cli.importer.facebook.reachone = năm qua

journal.cli.importer.facebook.reachthree = 3 năm qua

journal.cli.importer.facebook.reaction = cảm xúc Facebook

journal.cli.importer.facebook.reel = reel Facebook

journal.cli.importer.facebook.several = tệp ZIP này chứa nhiều hơn một bản xuất Facebook. hãy nhập riêng từng bản xuất.

journal.cli.importer.facebook.small = gồm cảm xúc, bạn bè mới và nhóm đã tham gia

journal.cli.importer.facebook.smallfound = cảm xúc, bạn bè mới và nhóm đã tham gia, không đưa vào: { $value }

journal.cli.importer.facebook.span = ngày trong bản xuất này: { $value }

journal.cli.importer.facebook.story = tin Facebook

journal.cli.importer.facebook.trash = bài đăng trong thùng rác Facebook, không đưa vào: { $value }

journal.cli.importer.facebook.twoyou = trò chuyện không đưa vào vì có hai người trùng tên bạn: { $value }

journal.cli.importer.facebook.undated = mục không đưa vào vì không có ngày dùng được: { $value }

journal.cli.importer.facebook.unnamed = trò chuyện không có tên

journal.cli.importer.facebook.unreadable = không đọc được các tệp này: { $value }

journal.cli.importer.facebook.unrecognized = mục không đưa vào vì nhật ký chưa đọc được: { $value }

journal.cli.importer.facebook.unsent = tin nhắn đã thu hồi, không đưa vào: { $value }

journal.cli.importer.facebook.upcoming = sự kiện chưa diễn ra, không đưa vào: { $value }. nhập bản xuất sau để thêm.

journal.cli.importer.facebook.who = tên nào là của bạn trong các trò chuyện này?

journal.cli.importer.facebook.whochoose = chọn tên của bạn

journal.cli.importer.facebook.whosure = { $value } (trong mọi trò chuyện)

journal.cli.importer.facebook.with = gắn thẻ: { $value }

journal.cli.importer.facebook.wordless = tin nhắn không có chữ, như ảnh và nhãn dán, không đưa vào: { $value }

journal.cli.importer.facebook.yourname = tên của bạn trong các trò chuyện này: { $value }

journal.cli.importer.force.day.notice = lưu ý: tệp này có ngày { $fresh }, còn lần nhập trước dùng ngày { $stored }. lần nhập --force này sẽ dùng { $planned }. các đoạn đã có không bị di chuyển.

journal.cli.importer.force.pdf.day.notice = lưu ý: tên tệp này có ngày { $fresh }, còn lần nhập trước dùng ngày { $stored }. ngày trong chính PDF có thể chọn một ngày khác. dùng --timestamp để đặt ngày. các đoạn đã có không bị di chuyển.

journal.cli.importer.generic.text.complete = nhập văn bản thường hoàn tất: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = không tìm thấy thời gian từng lượt nói trong tệp này nên được đưa vào thành một đoạn ở thời điểm bắt đầu nhập, giữ nguyên từng dòng.

journal.cli.importer.generic.text.untimed.line2 = nếu bản chép lời của bạn đánh dấu thời gian theo cách nhật ký chưa đọc được, hãy báo sol pbc thêm định dạng đó: { $url }

journal.cli.importer.help.opt.archive.members = { $indent }liệt kê tệp thành viên của một lần chạy kho âm thanh cũ (dùng với --offset và --limit)

journal.cli.importer.help.opt.archive.status = { $indent }in trạng thái gọn của một lần chạy kho âm thanh cũ

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  nhập thư mục bản ghi âm Ogg Opus hoặc tệp kê khai JSON

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }thư mục: cần tên tệp kiểu Limitless và --source-zone.

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }tệp kê khai: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }hoặc dùng local_civil và source_zone cho thời gian của tệp thành viên.

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }đường dẫn là tuyệt đối hoặc tương đối theo tệp kê khai.

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }thời gian ghi rõ trong tệp kê khai được ưu tiên hơn tên tệp.

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }hỗ trợ Ogg Opus một luồng mono/stereo; bỏ qua các định dạng chứa khác.

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }hiện dung lượng trước khi lưu; --dry-run không lưu gì.

journal.cli.importer.help.opt.auto = { $indent }--auto                dùng dấu thời gian tự nhận diện được

journal.cli.importer.help.opt.backends = { $indent }--backends            liệt kê các backend nhập có thể đồng bộ

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   xác nhận lần chạy này được lưu đầu ra nhập dữ liệu cơ thể nhạy cảm

journal.cli.importer.help.opt.debug = { $indent }-d, --debug           bật log gỡ lỗi

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  khi không đọc được ngày từ tệp, bỏ qua tệp (mã thoát 0)

journal.cli.importer.help.opt.deterministic.line2 = { $indent }thay vì báo lỗi

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             xem trước những gì sẽ được nhập mà không ghi vào nhật ký

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         xếp tệp âm thanh/văn bản hoặc bản nhập dữ liệu cơ thể này vào FACET,

journal.cli.importer.help.opt.facet.line2 = { $indent }một trong các khía cạnh chưa tắt tiếng của bạn, thay vì để nhật ký tự chọn

journal.cli.importer.help.opt.facet.line3 = { $indent }(với bản nhập dữ liệu cơ thể: khía cạnh đã nhớ, hoặc không có)

journal.cli.importer.help.opt.force = { $indent }--force               nhập lại. đoạn cũ của bản ghi âm vẫn giữ nên sẽ lưu hai lần; nguồn dữ liệu cơ thể tạo bản nhập riêng

journal.cli.importer.help.opt.help = { $indent }-h, --help            hiện thông báo trợ giúp này rồi thoát

journal.cli.importer.help.opt.json.line1 = { $indent }--json                xuất kết quả dạng JSON; khi lưu kho âm thanh cũ sẽ xuất đối tượng tiến độ

journal.cli.importer.help.opt.json.line2 = { $indent }và kết quả cuối cùng, mỗi dòng một đối tượng JSON.

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         số tệp thành viên liệt kê tối đa (mặc định 100, tối đa 1000)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      liệt kê các trình nhập tệp có sẵn

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            không xếp bản nhập dữ liệu cơ thể này vào khía cạnh nào, bất kể

journal.cli.importer.help.opt.no.facet.line2 = { $indent }mặc định đã nhớ là gì

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       vị trí bắt đầu khi liệt kê tệp thành viên

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    điền các phần chưa lưu trong kế hoạch cố định của kho âm thanh cũ

journal.cli.importer.help.opt.save = { $indent }--save                với --sync: tải xuống và nhập tệp mới (mặc định là chạy thử)

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       bắt buộc với định dạng phân loại (ics, bản xuất trò chuyện, ảnh, PDF)

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    múi giờ cho kho âm thanh cũ theo thư mục hoặc giờ địa phương (vd. America/New_York)

journal.cli.importer.help.opt.timestamp = { $indent }tệp văn bản thường .txt/.md dùng cờ này, hoặc --auto để nhận dấu thời gian phát hiện được (--timestamp YYYYMMDD_HHMMSS, hoặc ngày giờ kèm độ lệch múi giờ như 2025-11-02T01:30:00-07:00)

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         bật đầu ra chi tiết

journal.cli.importer.help.options.header = tùy chọn:

journal.cli.importer.help.positional.header = đối số theo vị trí:

journal.cli.importer.help.positional.media = { $indent }media                 đường dẫn tới tệp âm thanh hoặc văn bản

journal.cli.importer.help.summary = nhập một tệp phương tiện vào nhật ký

journal.cli.importer.help.usage = cách dùng: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.instagram.archived = bài đăng Instagram đã lưu trữ

journal.cli.importer.instagram.chats = trò chuyện Instagram không đưa vào: { $value }

journal.cli.importer.instagram.comment = bình luận Instagram

journal.cli.importer.instagram.left = tệp khác trong bản xuất này chưa mở: { $value }

journal.cli.importer.instagram.mediaonly = chọn tệp ZIP chứa hoạt động Instagram ở định dạng JSON.

journal.cli.importer.instagram.newchats = trò chuyện Instagram có tin nhắn để thêm: { $value }

journal.cli.importer.instagram.nothing = không tìm thấy bài đăng, tin, reel, bình luận hay trò chuyện Instagram nào. chọn tệp ZIP chứa hoạt động Instagram ở định dạng JSON.

journal.cli.importer.instagram.omitted = phần tin nhắn không đưa vào, như cảm xúc hoặc nhãn dán: { $value }

journal.cli.importer.instagram.picturechoice = ảnh trên bài đăng và tin của bạn

journal.cli.importer.instagram.picturesinchats = đưa bản sao nhỏ từ bài đăng, tin và trò chuyện bạn đưa vào

journal.cli.importer.instagram.picturesonposts = đưa bản sao nhỏ từ bài đăng và tin vào

journal.cli.importer.instagram.post = bài đăng Instagram

journal.cli.importer.instagram.reach = lùi lại bao xa khi đưa trò chuyện Instagram vào

journal.cli.importer.instagram.reaction = lượt thích Instagram

journal.cli.importer.instagram.reel = reel Instagram

journal.cli.importer.instagram.several = tệp ZIP này chứa nhiều hơn một bản xuất Instagram. chọn từng bản xuất một.

journal.cli.importer.instagram.small = gồm lượt thích

journal.cli.importer.instagram.smallfound = lượt thích không đưa vào: { $value }

journal.cli.importer.instagram.story = tin Instagram

journal.cli.importer.instagram.videos = video và âm thanh không đưa vào từ bài đăng, tin và reel: { $value }

journal.cli.importer.keep.added = ghi chú và mục đã thêm: { $value }

journal.cli.importer.keep.additional = chi tiết khác trong các ghi chú này: { $value }

journal.cli.importer.keep.already = ghi chú đã có trong nhật ký của bạn: { $value }

journal.cli.importer.keep.archived = gồm ghi chú đã lưu trữ

journal.cli.importer.keep.calendar = để đưa lịch vào, chọn nhập lịch.

journal.cli.importer.keep.description = đưa ghi chú Google Keep từ tệp ZIP Google Takeout vào

journal.cli.importer.keep.keep.attachments = giữ bản sao tệp đính kèm

journal.cli.importer.keep.labels = nhãn trong bản xuất này: { $value }

journal.cli.importer.keep.match = muốn nhật ký thêm { $value } theo cách nào?

journal.cli.importer.keep.media.failed = không đọc được { $value }. tệp tải lên của bạn vẫn còn.

journal.cli.importer.keep.missing = không đưa vào được các tệp này: { $value }

journal.cli.importer.keep.no = không

journal.cli.importer.keep.other = thư mục khác không đưa vào bản nhập này: { $value }

journal.cli.importer.keep.partial = tiếp tục với ghi chú và tệp đính kèm có sẵn

journal.cli.importer.keep.pending = một bản nhập trước vẫn đang hoàn tất. thử lại khi xong.

journal.cli.importer.keep.product = gồm Google Keep

journal.cli.importer.keep.retained = bản gốc tệp đính kèm đã giữ: { $value }

journal.cli.importer.keep.retention = lựa chọn này áp dụng cho tệp đính kèm trong các ghi chú thuộc bản nhập này. nhật ký bỏ qua các tệp khác trong ZIP.

journal.cli.importer.keep.revision.of = thêm làm bản sửa cho { $value }

journal.cli.importer.keep.separate = thêm thành ghi chú riêng

journal.cli.importer.keep.stale = bản nhập đã thay đổi. xem lại trước khi bắt đầu.

journal.cli.importer.keep.trash = gồm ghi chú trong thùng rác

journal.cli.importer.keep.untitled = ghi chú chưa đặt tên

journal.cli.importer.keep.yes = có

journal.cli.importer.linkedin.added = mục đã thêm: { $value }

journal.cli.importer.linkedin.already = đã đưa vào trước đó: { $value }

journal.cli.importer.linkedin.article = bài viết LinkedIn

journal.cli.importer.linkedin.articleundated = bản xuất không ghi bài viết này đăng khi nào

journal.cli.importer.linkedin.badrows = mục không đưa vào vì không đọc được: { $value }

journal.cli.importer.linkedin.basic = bản xuất này không có bài đăng, bình luận hay cảm xúc. nếu bạn yêu cầu kho dữ liệu đầy đủ hơn, LinkedIn sẽ gửi những phần đó trong email thứ hai, chậm nhất là hai ngày sau. hãy nhập thêm tệp ZIP đó, chỉ phần mới được thêm vào.

journal.cli.importer.linkedin.career = hồ sơ LinkedIn của bạn

journal.cli.importer.linkedin.careernote = những gì hồ sơ của bạn liệt kê tính đến { $value }, không phải việc xảy ra ngày hôm đó

journal.cli.importer.linkedin.chats = trò chuyện LinkedIn, chưa đưa vào: { $value }

journal.cli.importer.linkedin.comment = bình luận LinkedIn

journal.cli.importer.linkedin.companyfollow = lượt theo dõi công ty trên LinkedIn

journal.cli.importer.linkedin.connectedwith = đã kết nối trên LinkedIn với { $value }

journal.cli.importer.linkedin.connections = kết nối LinkedIn mới: { $value }

journal.cli.importer.linkedin.course = khóa học LinkedIn Learning đã hoàn tất

journal.cli.importer.linkedin.description = đưa bài đăng, bình luận, kết nối, sự kiện và tin nhắn từ bản xuất LinkedIn vào

journal.cli.importer.linkedin.drafts = bản nháp bài viết, không đưa vào: { $value }

journal.cli.importer.linkedin.edited = đã sửa từ khi bạn đưa vào lần đầu, giữ nguyên như cũ: { $value }

journal.cli.importer.linkedin.endorsementgiven = chứng thực kỹ năng LinkedIn bạn đã trao

journal.cli.importer.linkedin.endorsementreceived = chứng thực kỹ năng LinkedIn bạn đã nhận

journal.cli.importer.linkedin.event = sự kiện LinkedIn

journal.cli.importer.linkedin.eventnote = có trong danh sách sự kiện LinkedIn của bạn. bản xuất không ghi bạn có tham gia không.

journal.cli.importer.linkedin.facts = trên trang của mọi người, hiện thời điểm bạn kết nối và công việc LinkedIn ghi nếu bản xuất có

journal.cli.importer.linkedin.jobapplication = đơn ứng tuyển LinkedIn

journal.cli.importer.linkedin.jobs = gồm việc làm bạn đã ứng tuyển hoặc đã lưu

journal.cli.importer.linkedin.jobsfound = việc làm bạn đã ứng tuyển hoặc đã lưu, không đưa vào: { $value }

journal.cli.importer.linkedin.left = tệp khác trong bản xuất này, chưa mở: { $value }

journal.cli.importer.linkedin.listedthen = LinkedIn liệt kê { $value } tính đến { $day }

journal.cli.importer.linkedin.matched = người trong nhật ký của bạn trùng họ tên đầy đủ với một kết nối: { $value }. con số này thay đổi khi người trong nhật ký thay đổi.

journal.cli.importer.linkedin.media = ảnh hoặc video đi kèm không được đưa vào

journal.cli.importer.linkedin.memberfollow = lượt theo dõi trên LinkedIn

journal.cli.importer.linkedin.messagedrafts = bản nháp tin nhắn, không đưa vào: { $value }

journal.cli.importer.linkedin.messagesadded = tin nhắn đã thêm: { $value }

journal.cli.importer.linkedin.namelessnotes = ghi chú lời mời không đưa vào vì bản xuất không ghi thuộc trò chuyện nào: { $value }

journal.cli.importer.linkedin.newchats = trò chuyện LinkedIn có tin nhắn để thêm: { $value }

journal.cli.importer.linkedin.nothing = tệp này không giống kho dữ liệu đầy đủ hơn của LinkedIn. hãy yêu cầu bản đó rồi nhập tệp ZIP.

journal.cli.importer.linkedin.partial = tiếp tục mà không có các tệp không đọc được

journal.cli.importer.linkedin.post = bài đăng LinkedIn

journal.cli.importer.linkedin.reach = lùi lại bao xa khi đưa tin nhắn LinkedIn vào

journal.cli.importer.linkedin.reaction = cảm xúc LinkedIn

journal.cli.importer.linkedin.reactioncelebrate = cảm xúc: chúc mừng

journal.cli.importer.linkedin.reactioncurious = cảm xúc: tò mò

journal.cli.importer.linkedin.reactionfunny = cảm xúc: hài hước

journal.cli.importer.linkedin.reactioninsightful = cảm xúc: sâu sắc

journal.cli.importer.linkedin.reactionlike = cảm xúc: thích

journal.cli.importer.linkedin.reactionlove = cảm xúc: yêu thích

journal.cli.importer.linkedin.reactionsupport = cảm xúc: ủng hộ

journal.cli.importer.linkedin.receivedfrom = { $value } viết về bạn:

journal.cli.importer.linkedin.recommendationgiven = giới thiệu LinkedIn bạn đã viết

journal.cli.importer.linkedin.recommendationreceived = giới thiệu LinkedIn về bạn

journal.cli.importer.linkedin.repost = lượt đăng lại trên LinkedIn

journal.cli.importer.linkedin.savedjob = việc làm LinkedIn đã lưu

journal.cli.importer.linkedin.sectioncertification = chứng chỉ

journal.cli.importer.linkedin.sectioneducation = học vấn

journal.cli.importer.linkedin.sectionheadline = tiêu đề

journal.cli.importer.linkedin.sectionposition = vị trí công việc

journal.cli.importer.linkedin.sectionproject = dự án

journal.cli.importer.linkedin.sectionpublication = ấn phẩm

journal.cli.importer.linkedin.sectionskill = kỹ năng

journal.cli.importer.linkedin.sectionsummary = tóm tắt

journal.cli.importer.linkedin.several = tệp ZIP này chứa nhiều hơn một bản xuất LinkedIn. hãy nhập riêng từng bản xuất.

journal.cli.importer.linkedin.small = gồm cảm xúc, lượt bình chọn, theo dõi, chứng thực và khóa học đã xong

journal.cli.importer.linkedin.smallfound = cảm xúc, lượt bình chọn, theo dõi, chứng thực và khóa học đã xong, không đưa vào: { $value }

journal.cli.importer.linkedin.span = ngày trong bản xuất này: { $value }

journal.cli.importer.linkedin.twoyou = trò chuyện không đưa vào vì có hai hồ sơ có thể là của bạn: { $value }

journal.cli.importer.linkedin.undated = mục không đưa vào vì không có ngày dùng được: { $value }

journal.cli.importer.linkedin.unfollowed = đã bỏ theo dõi sau đó

journal.cli.importer.linkedin.unnamed = kết nối không đưa vào vì bản xuất không ghi tên: { $value }

journal.cli.importer.linkedin.unplaced = bài đăng, bình luận, cảm xúc, lượt bình chọn và lượt đăng lại không đưa vào vì thời gian không tin cậy được: { $value }

journal.cli.importer.linkedin.unplacedmessages = tin nhắn không đưa vào vì bản xuất không ghi thuộc trò chuyện nào: { $value }

journal.cli.importer.linkedin.unreadable = không đọc được các tệp này: { $value }

journal.cli.importer.linkedin.upcoming = sự kiện chưa diễn ra, không đưa vào: { $value }. nhập bản xuất sau để thêm.

journal.cli.importer.linkedin.vote = lượt bình chọn LinkedIn

journal.cli.importer.list.desc.apple.health = xem trước dữ liệu export.xml của Apple Health mà không ghi vào nhật ký

journal.cli.importer.list.desc.apple.journal = mục từ bản xuất ứng dụng Nhật ký của Apple

journal.cli.importer.list.desc.chatgpt = nhập cuộc trò chuyện từ bản xuất ChatGPT

journal.cli.importer.list.desc.claude = nhập cuộc trò chuyện từ bản xuất trò chuyện Claude

journal.cli.importer.list.desc.day.one = mục và tệp đính kèm từ bản xuất { $slot1 } { $slot2 }

journal.cli.importer.list.desc.daylio = tâm trạng, hoạt động và ghi chú từ bản xuất { $slot1 } { $slot2 }

journal.cli.importer.list.desc.document = nhập tài liệu với bước trích xuất văn bản và ảnh raster bằng tiến trình xử lý

journal.cli.importer.list.desc.evernote = ghi chú từ bản xuất Evernote

journal.cli.importer.list.desc.gemini = nhập cuộc trò chuyện từ bản xuất Gemini hoặc Bard của Google Takeout

journal.cli.importer.list.desc.ics = nhập sự kiện từ tệp lịch ICS hoặc tệp ZIP xuất từ Google Calendar

journal.cli.importer.list.desc.image = nhập một hình ảnh và mô tả nội dung bằng đọc hình ảnh

journal.cli.importer.list.desc.journal.archive = gộp bản xuất nhật ký vào nhật ký hiện tại

journal.cli.importer.list.desc.oura = xem trước tài liệu JSON Oura API v2 (mẫu tổng hợp; phần lưu là giai đoạn sau có chốt kiểm tra)

journal.cli.importer.list.desc.strava = buổi tập từ tệp tải xuống Strava (chỉ đọc activities.csv)

journal.cli.importer.list.header = trình nhập tệp:

journal.cli.importer.mem.absent = tệp mà ghi chú của bạn liên kết tới nhưng không có trong ZIP: { $value }

journal.cli.importer.mem.added = ghi chú đã thêm: { $value }

journal.cli.importer.mem.already = ghi chú đã có trong nhật ký của bạn: { $value }

journal.cli.importer.mem.collections = bộ sưu tập: { $value }

journal.cli.importer.mem.description = đưa ghi chú và ảnh từ bản xuất Mem vào

journal.cli.importer.mem.files = tệp khác không đưa vào: { $value }

journal.cli.importer.mem.incomplete = Mem không đưa hết được mọi thứ vào bản xuất này. nếu tệp ZIP có export-report.md, tệp đó liệt kê phần còn thiếu.

journal.cli.importer.mem.linked = từ tệp liên kết { $value }:

journal.cli.importer.mem.nothing = tệp này không giống tệp ZIP Mem tạo khi bạn xuất về máy tính. trong Mem, hãy bắt đầu bản xuất mới, chọn "My Computer", rồi đưa nguyên tệp ZIP đó vào.

journal.cli.importer.mem.recordings = bản ghi âm và video không đưa vào: { $value }

journal.cli.importer.mem.span = ngày của các ghi chú này: { $value }

journal.cli.importer.mem.texts = tệp văn bản mà không ghi chú nào liên kết tới, không đưa vào: { $value }

journal.cli.importer.mem.undated = ghi chú không đưa vào vì không có ngày dùng được: { $value }

journal.cli.importer.mem.unread = ghi chú không đưa vào vì không đọc được: { $value }

journal.cli.importer.mem.untitled = ghi chú chưa đặt tên

journal.cli.importer.notes.folder.retired = tính năng nhập thư mục ghi chú đã ngừng dùng; vault Obsidian sẽ vào nhật ký của bạn khi bạn bật trong ứng dụng solstone trên máy tính chứa vault đó

journal.cli.importer.oura.app.needed = nhật ký này chưa kết nối với ứng dụng bạn đã đăng ký với Oura. hãy đăng ký một ứng dụng, rồi chạy `solstone journal importer --connect oura` trong terminal và dán client id cùng client secret. cách làm: { $how }

journal.cli.importer.oura.app.prompt.client.id = client id:

journal.cli.importer.oura.app.prompt.client.secret = client secret:

journal.cli.importer.oura.app.prompt.intro = nhật ký này chưa kết nối với ứng dụng bạn đã đăng ký với Oura. để kết nối:

journal.cli.importer.oura.app.prompt.note = hai khóa này được giữ trong cài đặt của nhật ký và chỉ dùng để kết nối với Oura. không lưu gì cho đến khi Oura đồng ý. cách làm: { $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. đăng nhập tại https://developer.ouraring.com và tạo một ứng dụng

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. thêm redirect URI http://localhost:8765/callback

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. dán client id và client secret của ứng dụng bên dưới

journal.cli.importer.oura.connect.failed.browser = không mở được trình duyệt ở đây. hãy chạy lệnh này trên máy tính chạy nhật ký, không qua phiên từ xa.

journal.cli.importer.oura.connect.failed.callback = việc đăng nhập Oura quay về máy tính này qua cổng 8765 nhưng có chương trình khác đang dùng cổng đó. đóng chương trình đó rồi chạy lại.

journal.cli.importer.oura.connect.failed.declined = Oura không kết nối nên không lưu gì.

journal.cli.importer.oura.connect.failed.exchange = Oura không chấp nhận kết nối nên không lưu gì. kiểm tra client secret trên trang ứng dụng của bạn tại Oura rồi chạy lại.

journal.cli.importer.oura.connect.failed.timeout = việc đăng nhập Oura không hoàn tất trong năm phút nên không lưu gì. chạy lại để thử lại.

journal.cli.importer.plaud.begin.invalid.redirect = redirect URI phản hồi Plaud không hợp lệ

journal.cli.importer.plaud.begin.loopback.bind = không gắn được cổng chờ kết nối phản hồi trên máy

journal.cli.importer.plaud.begin.random.failed = không tạo được mã định danh đăng nhập

journal.cli.importer.plaud.connect.detail.busy = đang có một lần đăng nhập hoặc đồng bộ khác chạy

journal.cli.importer.plaud.connect.detail.callback.invalid = địa chỉ đăng nhập không hợp lệ

journal.cli.importer.plaud.connect.detail.cancelled = đã hủy đăng nhập

journal.cli.importer.plaud.connect.detail.denied = việc đăng nhập không được phê duyệt

journal.cli.importer.plaud.connect.detail.exchange.failed = không hoàn tất được việc đăng nhập

journal.cli.importer.plaud.connect.detail.expired = lần đăng nhập đã hết thời gian chờ

journal.cli.importer.plaud.connect.detail.storage = không lưu được phiên đăng nhập trong nhật ký này

journal.cli.importer.plaud.connect.done = đã kết nối { $provider }, và phiên đăng nhập đã được lưu trong nhật ký này.

journal.cli.importer.plaud.connect.done.account = đã kết nối { $provider } với tài khoản { $account }, và phiên đăng nhập đã được lưu trong nhật ký này.

journal.cli.importer.plaud.connect.failed = không kết nối được { $provider }: { $detail }

journal.cli.importer.plaud.connect.next = chạy { $command } để đưa bản ghi âm vào ngay, hoặc bật đồng bộ hàng giờ trong cài đặt.

journal.cli.importer.plaud.connect.open = mở liên kết này để đăng nhập bằng { $provider }:

journal.cli.importer.plaud.connect.retry.url = đó không phải địa chỉ đăng nhập từ { $provider }. dán địa chỉ đầy đủ từ thanh địa chỉ trình duyệt, hoặc hoàn tất trên trình duyệt.

journal.cli.importer.plaud.connect.waiting = đang chờ { $provider } hoàn tất đăng nhập. nếu trình duyệt ở thiết bị khác, dán địa chỉ cuối cùng trên thanh địa chỉ trình duyệt rồi nhấn enter:

journal.cli.importer.plaud.failure.audio.not.ready = liên kết tải âm thanh chưa sẵn sàng; sẽ thử lại ở lần đồng bộ sau

journal.cli.importer.plaud.failure.catalogue = không lấy được danh mục

journal.cli.importer.plaud.failure.download = không tải xuống được

journal.cli.importer.plaud.failure.manifest = không đối chiếu được bản nhập

journal.cli.importer.plaud.failure.pipeline = không nhập được

journal.cli.importer.plaud.failure.temporary.url = không lấy được URL tải xuống

journal.cli.importer.plaud.failure.token.refused = phiên đăng nhập đã hết hạn hoặc bị thu hồi; hãy đăng nhập lại trong cài đặt

journal.cli.importer.plaud.preview.complete = xem trước đồng bộ Plaud hoàn tất: files={ $files }

journal.cli.importer.plaud.sync.busy = nhật ký của bạn đang kiểm tra { $provider } rồi. thử lại sau khi xong.

journal.cli.importer.plaud.sync.missing.credential = chưa cấu hình thông tin xác thực Plaud

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = không lưu được trạng thái đồng bộ Plaud: { $message }

journal.cli.importer.preview.chatgpt = { $messages } từ bản xuất ChatGPT

journal.cli.importer.preview.claude = { $messages } từ bản xuất trò chuyện Claude

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.none = không tìm thấy tài liệu

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages }; { $unreadable } không đọc được ({ $failures })

journal.cli.importer.preview.gemini = { $messages } từ bản xuất Gemini

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.preview.ics.no.events = không tìm thấy sự kiện trong dữ liệu ICS

journal.cli.importer.preview.ics.none = không tìm thấy dữ liệu ICS

journal.cli.importer.preview.image.one = 1 hình ảnh ({ $format }, { $width }×{ $height })

journal.cli.importer.registry.archive.error.and.record.failed = không nhập được { $source }: { $error }; không ghi nhận được lần thử: { $record_error }

journal.cli.importer.registry.archive.missing.facts = không nhập được { $source }: thiếu dữ kiện lần thử cho { $attempt }

journal.cli.importer.registry.archive.missing.provenance = không nhập được { $source }: thiếu nguồn gốc cho lần thử { $attempt }

journal.cli.importer.registry.archive.record.attempt.failed = không nhập được { $source }: không ghi nhận được lần thử: { $error }

journal.cli.importer.registry.archive.record.completed.failed = không nhập được { $source }: không ghi nhận được lần thử đã hoàn tất: { $error }

journal.cli.importer.registry.archive.record.merge.failed = không nhập được { $source }: không ghi nhận được kết quả gộp: { $error }

journal.cli.importer.registry.attempt.superseded = không nhập được { $source }: lần thử { $import_id }:{ $generation } đã bị thay thế

journal.cli.importer.registry.evernote.attachments.failed = không nhập được Evernote. { $error }

journal.cli.importer.registry.found.nothing = không nhập được { $source }: không tìm thấy gì để nhập

journal.cli.importer.registry.gemini.folder.unreadable = không nhập được Gemini. không đọc được thư mục bản xuất đã lưu.

journal.cli.importer.registry.originals.choice.unreadable = không đọc được lựa chọn giữ bản gốc. mở lại bản nhập để thử lại.

journal.cli.importer.registry.originals.cleanup.failed = đã lưu vào nhật ký của bạn. không gỡ được bản sao thừa.

journal.cli.importer.registry.originals.keep.failed = không giữ được bản sao của bản gốc. thử lại.

journal.cli.importer.registry.preview.failed = không xem trước được bản nhập: { $error }

journal.cli.importer.registry.strava.discard.failed = không gỡ được tệp tải xuống Strava đã chuẩn bị: { $error }

journal.cli.importer.registry.strava.filing.failed = không nhập được { $source }: không xếp được các buổi tập: { $error }

journal.cli.importer.registry.strava.release.failed = không gỡ được các buổi tập xếp sai thời điểm

journal.cli.importer.registry.summary.image = đã nhập 1 hình ảnh

journal.cli.importer.registry.summary.pdf = đã nhập { $documents }

journal.cli.importer.registry.unconfirmed = đã lưu bản nhập { $source } vào nhật ký của bạn, nhưng không xác nhận được các mục đã sẵn sàng để tìm kiếm; hãy chạy lại

journal.cli.importer.size.listed.moves = { $quantity ->
    *[other] { $count } buổi tập đã có trong danh sách trên màn hình hoạt động sẽ chuyển từ { $from } sang khía cạnh của bản nhập này
}

journal.cli.importer.size.recordings.across = { $recordings } trên { $days }

journal.cli.importer.size.skipped = đã bỏ qua { $count }

journal.cli.importer.skipped.already = đã bỏ qua lần nhập: tệp này đã được nhập rồi; dùng --force để nhập lại

journal.cli.importer.skipped.confirm.date = đã bỏ qua lần nhập: cần xác nhận ngày của tệp; chạy lại với --timestamp hoặc --auto

journal.cli.importer.skipped.no.date = đã bỏ qua lần nhập: không đọc được ngày từ tệp; ghi rõ bằng --timestamp YYYYMMDD_HHMMSS

journal.cli.importer.source.archive.already.present = lần nhập { $source } không gộp gì: nội dung bản xuất đã có sẵn

journal.cli.importer.source.archive.complete = nhập { $source } hoàn tất: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = lần nhập { $source } chưa hoàn tất: { $detail }

journal.cli.importer.source.complete = nhập { $source } hoàn tất: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = không nhập được { $source }: { $detail }

journal.cli.importer.source.preview = xem trước { $source }: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = bản xuất nhật ký: { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.summary.conversations = đã nhập { $messages } từ { $conversations } trên { $days }

journal.cli.importer.summary.document = đã nhập { $documents } trên { $days } vào { $segments }

journal.cli.importer.summary.ics.base = đã nhập { $events } trên { $days }

journal.cli.importer.summary.ics.over.limit = ; { $count } không liệt kê theo ngày diễn ra vì vượt quá { $limit } ngày mỗi lần nhập

journal.cli.importer.summary.ics.reason.invalid = { $count } không đọc được

journal.cli.importer.summary.ics.reason.no.change = { $count } không có thời điểm thay đổi

journal.cli.importer.summary.ics.reason.unknown.zone = { $count } ở múi giờ không rõ

journal.cli.importer.summary.ics.skipped = ; { $skipped } không liệt kê theo ngày diễn ra ({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
    *[other] ; { $count } chuỗi lặp chỉ liệt kê { $limit } ngày gần nhất
}

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
    *[other] ; { $count } chuỗi lặp chỉ liệt kê ngày đầu tiên
}

journal.cli.importer.summary.image.none = không tìm thấy hình ảnh đọc được

journal.cli.importer.sync.available = backend có sẵn: { $backends }

journal.cli.importer.sync.complete = đồng bộ { $backend } hoàn tất: saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = không rõ backend đồng bộ: { $backend }

journal.cli.importer.telegram.actions = thông báo từ Telegram, như ai đó tham gia nhóm, không đưa vào: { $value }

journal.cli.importer.telegram.edits = khi cùng một tin nhắn có nội dung khác nhau, nhật ký giữ cả hai phiên bản.

journal.cli.importer.telegram.extra = chi tiết khác mà nhật ký không nhận diện được: { $value }

journal.cli.importer.telegram.format = trong Telegram Desktop, xuất trò chuyện dạng JSON. chọn result.json, hoặc nén thư mục bản xuất thành ZIP rồi chọn tệp ZIP để gồm cả ảnh.

journal.cli.importer.telegram.limits = Telegram bỏ qua trò chuyện bí mật. một số nhóm và kênh có thể chỉ hiện tin nhắn của bạn.

journal.cli.importer.telegram.local = tin nhắn không có múi giờ, đặt ngày theo múi giờ của nhật ký: { $value }

journal.cli.importer.telegram.loose = để gồm cả ảnh, nén thư mục chứa result.json thành ZIP rồi chọn tệp ZIP.

journal.cli.importer.telegram.media = video, tin nhắn thoại, nhãn dán và tệp khác không đưa vào: { $value }

journal.cli.importer.telegram.missingowner = tệp này không có người gửi nào để bạn chọn làm tên của bạn. hãy thử xuất trò chuyện kèm thông tin tài khoản.

journal.cli.importer.telegram.omitted = ảnh không đưa vào theo lựa chọn: { $value }

journal.cli.importer.telegram.oneside = nhóm và kênh mà tệp chỉ hiện tin nhắn của bạn: { $value }

journal.cli.importer.telegram.other = mục và tệp khác không đưa vào: { $value }

journal.cli.importer.telegram.outside = tin nhắn ngoài khoảng ngày bạn đưa vào: { $value }

journal.cli.importer.telegram.pictures = đưa bản sao nhỏ của ảnh trong các trò chuyện này vào

journal.cli.importer.telegram.reach = lùi lại bao xa khi đưa trò chuyện Telegram vào

journal.cli.importer.telegram.reactions = tin nhắn có cảm xúc không hiện trong văn bản: { $value }

journal.cli.importer.telegram.unread = trò chuyện hoặc tin nhắn mà nhật ký không đọc được: { $value }

journal.cli.importer.telegram.unwritten = trò chuyện không đưa vào vì không có tin nhắn nào của bạn trong tệp này hoặc lần nhập trước: { $value }

journal.cli.importer.text.failed = không nhập được văn bản: { $error }

journal.cli.importer.text.unconfirmed = đã lưu bản nhập văn bản vào nhật ký của bạn, nhưng không xác nhận được các mục đã sẵn sàng để tìm kiếm; hãy chạy lại

journal.cli.importer.tiktok.activity = bình luận và liên kết cần thêm: { $value }

journal.cli.importer.tiktok.chats = trò chuyện TikTok không đưa vào: { $value }

journal.cli.importer.tiktok.comment = bình luận của bạn

journal.cli.importer.tiktok.favorites = đưa liên kết video yêu thích vào: { $value }

journal.cli.importer.tiktok.fields = trường mà nhật ký không đưa vào: { $value }

journal.cli.importer.tiktok.files = tệp khác không đưa vào, gồm cả ảnh và video: { $value }

journal.cli.importer.tiktok.json = chọn tệp JSON từ TikTok hoặc tệp ZIP chứa tệp đó. nếu bạn có tệp văn bản, yêu cầu TikTok cấp lại dữ liệu và chọn JSON.

journal.cli.importer.tiktok.liked = video bạn đã thích

journal.cli.importer.tiktok.likes = đưa liên kết video bạn đã thích vào: { $value }

journal.cli.importer.tiktok.newchats = trò chuyện TikTok có tin nhắn để thêm: { $value }

journal.cli.importer.tiktok.outside = mục sau hôm nay, không đưa vào: { $value }

journal.cli.importer.tiktok.post = video bạn đã đăng

journal.cli.importer.tiktok.reach = lùi lại bao xa khi đưa trò chuyện TikTok vào

journal.cli.importer.tiktok.saved = mục yêu thích

journal.cli.importer.tiktok.sections = mục lớn mà nhật ký không đưa vào: { $value }

journal.cli.importer.tiktok.several = tệp ZIP này chứa nhiều hơn một bản xuất TikTok. chọn từng tệp JSON một.

journal.cli.importer.tiktok.unreadable = mục mà nhật ký không đọc được: { $value }

journal.cli.importer.tiktok.watch = đưa lịch sử xem vào: { $value }

journal.cli.importer.tiktok.watched = video bạn đã xem

journal.cli.importer.tiktok.zone = một số mốc thời gian không có múi giờ. nhật ký coi đó là UTC, nên vài mục có thể rơi vào ngày khác.

journal.cli.importer.timestamp.confirm = nhận diện được dấu thời gian { $timestamp }; chạy lại với --timestamp { $timestamp } hoặc --auto

journal.cli.importer.whatsapp.dates = ngày trong trò chuyện này viết theo cách nào?

journal.cli.importer.whatsapp.held = bạn đã đưa trò chuyện này vào nhật ký trước đó chưa? { $value }

journal.cli.importer.whatsapp.invalid = chọn một trò chuyện xuất từ WhatsApp dạng tệp văn bản hoặc tệp ZIP chứa một trò chuyện.

journal.cli.importer.whatsapp.legacy = đây có phải trò chuyện bạn đã đưa vào dạng văn bản không? nếu phải, các tin nhắn khớp sẽ ở nguyên vị trí hiện tại, không có giờ gửi gốc.

journal.cli.importer.whatsapp.mixed = một số ngày tháng ghi ngày trước tháng, số khác ghi tháng trước ngày. chọn một thứ tự cho mọi ngày tháng. tin nhắn có ngày không khớp sẽ không được đưa vào.

journal.cli.importer.whatsapp.notices = thông báo trò chuyện không đưa vào: { $value }

journal.cli.importer.whatsapp.omitted = tin nhắn thiếu tệp phương tiện trong bản xuất: { $value }

journal.cli.importer.whatsapp.partial = chỉ đưa vào được các tin nhắn trong tệp này. các tin nhắn trước đó có thể bị thiếu.

journal.cli.importer.whatsapp.photos = ảnh kèm trò chuyện này: { $value }

journal.cli.importer.whatsapp.skipped = tin nhắn ngoài khoảng ngày bạn chọn hoặc sau hôm nay: { $value }

journal.cli.importer.whatsapp.untimed = tin nhắn đã có trong nhật ký nhưng thiếu giờ gửi gốc: { $value }

journal.cli.importer.whatsapp.who = tên nào là của bạn trong trò chuyện này?

journal.cli.importer.whatsapp.zone = tệp này không có múi giờ. nhật ký của bạn sẽ dùng { $value }.

journal.cli.setup.after.logout.keeps.running = nhật ký của bạn vẫn chạy sau khi bạn đăng xuất, và tự chạy khi máy tính khởi động. vì vậy, thiết lập đã bật lingering cho tài khoản của bạn, nên các dịch vụ nền khác cũng tiếp tục chạy, gồm cả ứng dụng solstone. để tắt lingering: { $command }

journal.cli.setup.after.logout.stops = nhật ký của bạn sẽ dừng khi bạn đăng xuất khỏi máy tính này, và sau khi khởi động lại sẽ vẫn tắt cho đến khi bạn đăng nhập. để giữ nhật ký chạy: { $command }

journal.cli.setup.clean.changed.during.service = bản cài đã thay đổi khi đang gỡ dịch vụ

journal.cli.setup.clean.child.exited = gỡ cài đặt dịch vụ thoát với mã { $code }

journal.cli.setup.clean.child.exited.detail = gỡ cài đặt dịch vụ thoát với mã { $code }: { $detail }

journal.cli.setup.clean.child.timed.out = gỡ cài đặt dịch vụ thoát với mã { $code } (hết thời gian chờ)

journal.cli.setup.clean.child.timed.out.detail = gỡ cài đặt dịch vụ thoát với mã { $code } (hết thời gian chờ): { $detail }

journal.cli.setup.clean.config.invalid.toml = cấu hình không phải TOML hợp lệ

journal.cli.setup.clean.config.io = không đọc được cấu hình: { $error }

journal.cli.setup.clean.config.missing.journal = cấu hình thiếu khóa journal

journal.cli.setup.clean.config.not.absolute = đường dẫn journal trong cấu hình không phải đường dẫn tuyệt đối

journal.cli.setup.clean.config.not.string = giá trị journal trong cấu hình không phải chuỗi

journal.cli.setup.clean.confirm.detail.clear.if.present = xóa nếu có

journal.cli.setup.clean.confirm.detail.service.check = kiểm tra và dừng dịch vụ đang chạy

journal.cli.setup.clean.confirm.detail.service.linux = dừng và tắt dịch vụ

journal.cli.setup.clean.confirm.detail.service.macos = hủy nạp dịch vụ nếu đang nạp và gỡ tệp plist

journal.cli.setup.clean.confirm.detail.updates.off = tắt cập nhật tự động

journal.cli.setup.clean.confirm.detail.windows.task = dừng và xóa tác vụ

journal.cli.setup.clean.confirm.header.none = { $command } không tìm thấy mục nào để gỡ cho bản cài này; mọi mục bên dưới đã không còn hoặc đánh dấu [{ $keep_marker }].

journal.cli.setup.clean.confirm.header.remove = { $command } dự định gỡ các mục đánh dấu [{ $remove_marker }] dưới đây, và giữ các mục đánh dấu [{ $keep_marker }].

journal.cli.setup.clean.confirm.keep.header = sẽ không gỡ:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- nhật ký của bạn: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- quyền micrô hoặc ghi màn hình trên macos

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/, trừ phần đã đánh dấu gỡ ở trên

journal.cli.setup.clean.confirm.keep.python = { $indent }- bản cài journal cũ từ pip, uv hoặc pipx

journal.cli.setup.clean.confirm.label.agent.skill = skill tác nhân

journal.cli.setup.clean.confirm.label.config = cấu hình

journal.cli.setup.clean.confirm.label.launcher = trình khởi chạy lệnh

journal.cli.setup.clean.confirm.label.launcher.older = trình khởi chạy lệnh cũ hơn

journal.cli.setup.clean.confirm.label.package.receipt = xác nhận cài gói

journal.cli.setup.clean.confirm.label.rclone.cache = bộ nhớ đệm { $tool }

journal.cli.setup.clean.confirm.label.service = dịch vụ nền

journal.cli.setup.clean.confirm.label.setup.backups = bản sao lưu trình khởi chạy thiết lập

journal.cli.setup.clean.confirm.label.setup.state = trạng thái thiết lập nhật ký

journal.cli.setup.clean.confirm.label.skills.lock = khóa skill

journal.cli.setup.clean.confirm.label.skills.state = trạng thái skill

journal.cli.setup.clean.confirm.label.update.service = dịch vụ cập nhật tự động

journal.cli.setup.clean.confirm.label.update.timer = bộ hẹn giờ cập nhật tự động

journal.cli.setup.clean.confirm.label.windows.app.icon = biểu tượng ứng dụng journal

journal.cli.setup.clean.confirm.label.windows.app.settings = cài đặt ứng dụng journal

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = cài đặt tạm của ứng dụng journal

journal.cli.setup.clean.confirm.label.windows.app.window = dữ liệu cửa sổ ứng dụng journal

journal.cli.setup.clean.confirm.label.windows.resume.entry = mục tiếp tục khi đăng nhập

journal.cli.setup.clean.confirm.label.windows.resume.script = tập lệnh tiếp tục khi đăng nhập

journal.cli.setup.clean.confirm.label.windows.task = tác vụ theo lịch

journal.cli.setup.clean.confirm.label.windows.task.xml = định nghĩa tác vụ nền

journal.cli.setup.clean.confirm.label.windows.update.receipt = xác nhận cập nhật

journal.cli.setup.clean.confirm.marker.absent = không có

journal.cli.setup.clean.confirm.marker.keep = giữ

journal.cli.setup.clean.confirm.marker.remove = gỡ

journal.cli.setup.clean.confirm.note.none = bản thân nhật ký của bạn không bị đụng tới. nếu có bước nào không thành công, việc dọn dẹp sẽ dừng và các bước sau bị bỏ qua; nếu mọi bước đều xong, bản cài này sẽ được đánh dấu đã gỡ cài đặt.

journal.cli.setup.clean.confirm.note.remove = bản thân nhật ký của bạn không bị đụng tới. nếu có bước nào không thành công, việc dọn dẹp sẽ dừng và các bước sau bị bỏ qua.

journal.cli.setup.clean.confirm.reason.journal = thuộc nhật ký của bạn

journal.cli.setup.clean.confirm.reason.launcher.other = không phải trình khởi chạy của bản cài này

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = bỏ qua cùng trình khởi chạy lệnh

journal.cli.setup.clean.confirm.reason.mismatch = kiểm tra bản cài không khớp

journal.cli.setup.clean.confirm.reason.not.file = cần một tệp ở đây

journal.cli.setup.clean.confirm.reason.not.folder = không phải thư mục thường

journal.cli.setup.clean.confirm.reason.other.install = bản cài khác vẫn đang dùng

journal.cli.setup.clean.confirm.reason.other.install.unknown = không kiểm tra được các bản cài khác

journal.cli.setup.clean.confirm.reason.service.step.skipped = bỏ qua cùng dịch vụ nền

journal.cli.setup.clean.confirm.reason.skill.modified = khác với skill của bản cài này

journal.cli.setup.clean.confirm.reason.skill.other = không phải skill của bản cài này

journal.cli.setup.clean.confirm.reason.unverified = không xác minh được mục này; bước này có thể không thành công

journal.cli.setup.clean.confirm.reason.worktree = bỏ qua trong git worktree

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.service.unavailable = { $indent }không có vị trí dịch vụ: { $error }

journal.cli.setup.clean.confirm.target.windows.task = tác vụ nền windows

journal.cli.setup.clean.journal.line = nhật ký: { $path }

journal.cli.setup.clean.no.binding = từ chối gỡ cài đặt hoàn toàn: không có danh tính bản cài đã tiếp quản

journal.cli.setup.clean.no.owned.path = không có đường dẫn thuộc quyền sở hữu

journal.cli.setup.clean.outcome.already.complete = đã gỡ cài đặt hoàn toàn từ trước

journal.cli.setup.clean.outcome.cancelled = đã hủy

journal.cli.setup.clean.outcome.complete = gỡ cài đặt hoàn toàn xong: đã gỡ { $removed }, đã không còn từ trước { $already_absent }, được giữ lại { $preserved }, bỏ qua { $skipped }, thất bại { $failed }

journal.cli.setup.clean.outcome.no.eligible = không có tệp thiết lập phù hợp nào để gỡ

journal.cli.setup.clean.outcome.not.tty = không phải tty; chạy lại với --yes để chạy không tương tác (đã hủy)

journal.cli.setup.clean.outcome.service.unavailable = không có vị trí dịch vụ: { $error }

journal.cli.setup.clean.outcome.stopped.failed = đã dừng gỡ cài đặt hoàn toàn sau khi một bước không thành công

journal.cli.setup.clean.preflight.census.error = không đọc được bản kiểm đếm danh tính bản cài: { $error }

journal.cli.setup.clean.preflight.census.unreadable = không đọc được bản kiểm đếm danh tính bản cài

journal.cli.setup.clean.preflight.config.mismatch = cấu hình journal không khớp danh tính bản cài

journal.cli.setup.clean.preflight.failed = không kiểm tra được trước khi gỡ cài đặt hoàn toàn: { $error }

journal.cli.setup.clean.preflight.overlap = bộ lưu trữ danh tính trùng với nhật ký được bảo vệ

journal.cli.setup.clean.preflight.prepared = danh tính bản cài mới ở trạng thái chuẩn bị

journal.cli.setup.clean.readmit.failed = không cho phép chạy lại bản cài sau khi gỡ dịch vụ: { $error }

journal.cli.setup.clean.reason.manifest.preserved = tệp kê khai nhật ký được giữ lại

journal.cli.setup.clean.reason.no.owned.path.known = không biết đường dẫn nào thuộc quyền sở hữu

journal.cli.setup.clean.reason.no.owned.path.platform = không có đường dẫn thuộc quyền sở hữu trên nền tảng này

journal.cli.setup.clean.reason.preserved.mark = được giữ lại: { $mark }

journal.cli.setup.clean.reason.preserved.non.dir = đích không phải thư mục được giữ lại

journal.cli.setup.clean.reason.preserved.symlink = liên kết tượng trưng được giữ lại

journal.cli.setup.clean.reason.service.guard.mismatch = chốt kiểm tra dịch vụ hoặc tệp lệnh bao không khớp bản cài này, không gỡ

journal.cli.setup.clean.reason.skill.foreign = đích liên kết tượng trưng là của bên ngoài

journal.cli.setup.clean.reason.skill.preserved = nội dung skill riêng của bạn được giữ lại

journal.cli.setup.clean.reason.skipped.after.failure = bước này không chạy sau lỗi trước đó

journal.cli.setup.clean.reason.wrapper.cross.repo = bí danh trỏ tới { $target }, không gỡ

journal.cli.setup.clean.reason.wrapper.dangling = bí danh bị treo (thiếu đích { $target }), không gỡ

journal.cli.setup.clean.reason.wrapper.foreign = bí danh không phải liên kết tượng trưng được quản lý, không gỡ

journal.cli.setup.clean.reason.wrapper.guard.mismatch = chốt kiểm tra tệp lệnh bao không khớp bản cài này, không gỡ

journal.cli.setup.clean.reason.wrapper.unexpected = trạng thái bí danh không mong đợi: { $state }

journal.cli.setup.clean.reason.wrapper.unknown = không rõ

journal.cli.setup.clean.reason.wrapper.worktree = từ chối thực hiện từ git worktree

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall không dùng chung được với { $flags }

journal.cli.setup.clean.refusal.jsonl = phiên bản này không hỗ trợ đầu ra JSONL cho --clean-uninstall.

journal.cli.setup.clean.refused = từ chối gỡ cài đặt hoàn toàn: { $reason }

journal.cli.setup.clean.step.running = [bước { $step }/{ $total }] đang gỡ cài đặt { $name }...

journal.cli.setup.error.home.dir = thiết lập không xác định được thư mục chính của bạn

journal.cli.setup.error.refused.before.mutation = solstone journal setup: bị từ chối trước khi thay đổi: { $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-in chỉ có trên Windows

journal.cli.setup.host.journal.binding.changed = bản cài đã lưu của nhật ký đã thay đổi

journal.cli.setup.host.packaged.speech.unavailable = không có bằng chứng cho phần lời nói đóng gói

journal.cli.setup.identity.adopted.no.marker = bản ghi đã tiếp quản không có tệp đánh dấu tiếp quản

journal.cli.setup.identity.changed.retry = bản cài đã thay đổi khi đang đổi thư mục nhật ký; thử lại

journal.cli.setup.identity.executable.unavailable = không có tệp chạy hiện tại

journal.cli.setup.identity.finish.recovery.first = hoàn tất thiết lập hoặc khôi phục trước khi đổi thư mục nhật ký

journal.cli.setup.identity.finish.setup.first = hoàn tất thiết lập nhật ký trước khi đổi thư mục

journal.cli.setup.identity.foreign.artifacts = tệp lệnh bao hoặc dịch vụ hiện có gắn với bản cài khác

journal.cli.setup.identity.generation.decimal = số lần cài không phải số thập phân dạng chuẩn

journal.cli.setup.identity.generation.nonzero = số lần cài phải khác 0

journal.cli.setup.identity.generation.overflow = số lần cài bị tràn

journal.cli.setup.identity.generation.range = số lần cài nằm ngoài phạm vi

journal.cli.setup.identity.guard.duplicate = trùng trường chốt kiểm tra danh tính { $field }

journal.cli.setup.identity.guard.incomplete = chốt kiểm tra tệp được tạo chưa phải danh tính khớp đầy đủ

journal.cli.setup.identity.guard.invalid = trường chốt kiểm tra danh tính không hợp lệ { $field }

journal.cli.setup.identity.guard.mismatch = chốt kiểm tra tệp được tạo không khớp danh tính

journal.cli.setup.identity.guard.missing = các trường chốt kiểm tra danh tính chưa đầy đủ

journal.cli.setup.identity.guard.root.mismatch = chốt kiểm tra tệp được tạo không khớp thư mục gốc được chấp nhận

journal.cli.setup.identity.guarded.no.record = tệp lệnh bao hoặc dịch vụ hiện có có chốt kiểm tra nhưng không tìm thấy bản ghi về bản cài khớp trong bộ lưu trữ danh tính

journal.cli.setup.identity.home.unset = chưa đặt HOME

journal.cli.setup.identity.io.create.home = không tạo được thư mục chính cho thiết lập: { $error }

journal.cli.setup.identity.legacy.manifest.invalid = bằng chứng tệp kê khai cũ sai định dạng hoặc không đọc được

journal.cli.setup.identity.legacy.needs.manifest = tệp được tạo cũ cần tệp kê khai lược đồ v1 không có nhà cung cấp hợp lệ

journal.cli.setup.identity.namespace.mismatch = bản ghi không gian tên không khớp với không gian tên gốc

journal.cli.setup.identity.no.bootstrap.evidence = tệp được tạo hiện có không có bằng chứng khởi tạo hợp lệ

journal.cli.setup.identity.not.found = không tồn tại danh tính bản cài

journal.cli.setup.identity.owner.root.changed = thư mục gốc được chấp nhận của chủ của nhật ký đã thay đổi khi giữ khóa

journal.cli.setup.identity.path.outside = PATH phân giải ra ngoài bản cài V2

journal.cli.setup.identity.prepared.uninstall = không gỡ cài đặt được danh tính mới chuẩn bị

journal.cli.setup.identity.provider.app.dir = cơ sở nhà cung cấp bản cài không có thư mục ứng dụng

journal.cli.setup.identity.provider.parent = cơ sở nhà cung cấp bản cài không có thư mục cha

journal.cli.setup.identity.record.stage.malformed = giai đoạn bản ghi sai định dạng

journal.cli.setup.identity.record.stage.stale = giai đoạn bản ghi đã cũ không khớp tên

journal.cli.setup.identity.root.unavailable = không có thư mục gốc bản cài

journal.cli.setup.identity.tombstoned.no.marker = bản ghi đã đánh dấu xóa không có tệp đánh dấu tiếp quản

journal.cli.setup.identity.uncertain.artifacts = liên kết tệp được tạo sai định dạng hoặc không rõ ràng

journal.cli.setup.identity.windows.path.odd = đường dẫn Windows có số byte lẻ

journal.cli.setup.identity.windows.platform.mismatch = nền tảng của người chủ không khớp bản dựng Windows này

journal.cli.setup.identity.wrapper.journal.unsafe = đường dẫn nhật ký thực tế không biểu diễn an toàn được trong tệp lệnh bao được quản lý

journal.cli.setup.narrate.artifacts.header = tệp được tạo:

journal.cli.setup.narrate.artifacts.none = { $indent }không có

journal.cli.setup.narrate.close.finish.unix = hoàn tất thiết lập: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = hoàn tất thiết lập: { $url }/init

journal.cli.setup.narrate.close.open.unix = mở nhật ký của bạn: solstone journal open

journal.cli.setup.narrate.close.open.url = mở nhật ký của bạn: { $url }

journal.cli.setup.narrate.close.skip.service.unix = khi nhật ký đang chạy, mở bằng: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = khi nhật ký đang chạy, mở tại { $url }

journal.cli.setup.narrate.complete.counts = đã xong từ trước { $skipped } trên { $total } bước; đã chạy { $ran }

journal.cli.setup.narrate.complete.installed = solstone đã cài xong.

journal.cli.setup.narrate.complete.set.up = solstone đã thiết lập xong.

journal.cli.setup.narrate.model.recovery.direct = việc cài mô hình không hoàn tất. chạy { $journal } install-models --variant { $variant }, rồi { $journal } setup.

journal.cli.setup.narrate.model.recovery.installer = việc cài mô hình không hoàn tất. chạy { $journal } install-models --variant { $variant }.

journal.cli.setup.narrate.prior.clean.force = solstone journal setup chạy xong không lỗi lần gần nhất vào { $completed_at }; chạy lại mọi bước (--force).

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup chạy xong không lỗi lần gần nhất vào { $completed_at }; đang xác minh trạng thái hiện tại.

journal.cli.setup.narrate.prior.force.hint = dùng --force để chạy lại mọi bước vô điều kiện.

journal.cli.setup.narrate.prior.incomplete.header = lần chạy solstone journal setup gần nhất vào { $started_at } còn các bước chưa xong sau:

journal.cli.setup.narrate.prior.incomplete.hint = chạy lại sẽ xác minh trạng thái và chạy lại các bước chưa xong.

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (thất bại)

journal.cli.setup.narrate.sol.keeps.journal = solstone trên máy Mac này đã giữ nhật ký này rồi nên thiết lập không cài trình khởi chạy nền.{ $line_break }chạy solstone journal doctor nếu thấy bất thường.

journal.cli.setup.narrate.step.failed = solstone journal setup: bước { $name } không thành công: { $message }

journal.cli.setup.narrate.step.running = [bước { $index }/{ $total }] đang chạy { $name }...

journal.cli.setup.narrate.step.running.command = [bước { $index }/{ $total }] đang chạy { $name }: { $command }

journal.cli.setup.narrate.step.skipped = [bước { $index }/{ $total }] đã bỏ qua { $name }: { $reason }

journal.cli.setup.narrate.step.warning = solstone journal setup: cảnh báo { $name }: { $message }

journal.cli.setup.parser.cwd = không xác định được thư mục hiện tại: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } không được để trống

journal.cli.setup.parser.path.encoding = không phân giải được { $journal_flag }: đường dẫn không phải { $encoding }

journal.cli.setup.parser.path.resolve = không phân giải được { $journal_flag }: { $error }

journal.cli.setup.parser.port = { $port_flag } phải nằm trong { $range } (nhận { $value })

journal.cli.setup.parser.sign.in.encoding = đối số { $sign_in_flag }: cần { $on_value } hoặc { $off_value }

journal.cli.setup.parser.sign.in.invalid = đối số { $sign_in_flag }: lựa chọn không hợp lệ: { $value } (chọn từ { $choices })

journal.cli.setup.parser.sign.in.repeated = đối số { $sign_in_flag }: không được lặp lại

journal.cli.setup.parser.timeout = đối số { $timeout_flag }: giá trị số nguyên không hợp lệ

journal.cli.setup.parser.unknown = đối số không nhận diện được

journal.cli.setup.parser.variant = đối số { $variant_flag }: lựa chọn không hợp lệ: { $value } (chọn từ { $choices })

journal.cli.setup.path.added = đường dẫn: đã thêm ~/.local/bin vào PATH của shell

journal.cli.setup.path.added.restart = đường dẫn: đã thêm ~/.local/bin vào PATH của shell. khởi động lại shell hoặc chạy 'exec $SHELL -l' để áp dụng

journal.cli.setup.path.already = đường dẫn: ~/.local/bin đã có trên PATH

journal.cli.setup.path.manual = đường dẫn: không tự thêm được ~/.local/bin vào PATH. hãy thêm dòng này vào tệp shell rc: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = gói Windows cung cấp trực tiếp solstone; không cài tệp lệnh bao PATH POSIX.

journal.cli.setup.plan.brain = sẽ đặt luồng nhà cung cấp trên máy nếu máy tính này chạy được mô hình trên máy, và khởi tạo nếu không có gì chặn

journal.cli.setup.plan.doctor = sẽ chạy: { $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = chạy thử thiết lập:

journal.cli.setup.plan.heading.explain = kế hoạch thiết lập:

journal.cli.setup.plan.identity.admission = chấp nhận danh tính: sẽ chạy trước các bước thiết lập có thay đổi

journal.cli.setup.plan.install.models = sẽ chạy: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }nhật ký: { $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }chế độ: { $mode }

journal.cli.setup.plan.model.download.default = { $indent }tải xuống mô hình: không giới hạn thời gian thiết lập (mặc định)

journal.cli.setup.plan.port = { $indent }cổng: { $value } ({ $source })

journal.cli.setup.plan.service = sẽ cài và khởi động dịch vụ nhật ký

journal.cli.setup.plan.skills.journal = sẽ chạy: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = sẽ chạy: { $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }bản mã nguồn: không

journal.cli.setup.plan.source.checkout.true = { $indent }bản mã nguồn: có

journal.cli.setup.plan.step.header = [bước { $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }biến thể: { $value } ({ $source })

journal.cli.setup.plan.wrapper.unix = sẽ chuẩn bị tệp lệnh bao solstone và journal được quản lý ngay trong tiến trình

journal.cli.setup.plan.wrapper.windows = sẽ bỏ qua chuẩn bị tệp lệnh bao POSIX; gói Windows cung cấp trực tiếp các lệnh

journal.cli.setup.plan.write.config = sẽ ghi: { $path }

journal.cli.setup.prompt.existing.journal = { $path } đã có dữ liệu nhật ký; tiếp tục? [y/N]:

journal.cli.setup.prompt.proceed = tiếp tục? [y/N]:

journal.cli.setup.retarget.config.unreadable = không đọc được cài đặt nhật ký đã lưu: { $error }

journal.cli.setup.retarget.rollback.failed = không thiết lập được và cũng không khôi phục được bản cài đã lưu trước đó của nhật ký: { $error }

journal.cli.setup.service.restart.exited = khởi động lại dịch vụ thoát với mã { $code }

journal.cli.setup.warning.launcher.ownership = cảnh báo: không kiểm tra được quyền sở hữu trình khởi chạy solstone: { $error }

journal.cli.setup.warning.manifest = cảnh báo: không ghi được tệp kê khai thiết lập: { $error }

journal.cli.setup.warning.package.receipt = solstone journal setup: cảnh báo: chưa ghi được xác nhận gói: { $error }

journal.cli.setup.wrapper.retired.note = đã gỡ công cụ dòng lệnh của phiên bản cũ hơn; bản sao lưu nằm trong ~/.local/share/solstone/setup-backups

journal.cli.setup.wrapper.skip.path = giữ nguyên tệp khởi động shell vì đã chọn --skip-path

journal.cli.speakers.backfill.error.flags.mismatch = cờ xử lý bù bất biến không khớp cho thao tác { $operation_id }: cần commit={ $expected_commit } reattribute={ $expected_reattribute } accumulation={ $expected_accumulation }, nhận commit={ $got_commit } reattribute={ $got_reattribute } accumulation={ $got_accumulation }

journal.cli.speakers.backfill.error.invalid.flags = cờ xử lý bù không hợp lệ: { $detail }

journal.cli.speakers.backfill.error.journal.root = không chấp nhận được thư mục gốc của nhật ký: { $error }

journal.cli.speakers.backfill.error.ledger = không thực hiện được thao tác trên sổ: { $error }

journal.cli.speakers.backfill.error.lock = không lấy được khóa thực thi xử lý bù: { $error }

journal.cli.speakers.backfill.error.not.found = không tìm thấy thao tác xử lý bù: { $id }

journal.cli.speakers.backfill.error.scan = không quét được để xử lý bù: { $error }

journal.cli.speakers.owner.voice.error.identity.invalid = danh tính chủ của nhật ký đã cấu hình không được chấp nhận

journal.cli.speakers.owner.voice.error.no.candidate = không có mẫu giọng nói được đề xuất

journal.cli.speakers.owner.voice.error.no.saved.voice = chưa lưu giọng nói của chủ của nhật ký

journal.cli.speakers.owner.voice.error.stale.candidate = phiên bản mẫu giọng nói được đề xuất không khớp hoặc mẫu được đề xuất đã cũ

journal.cli.speakers.pool.error.centroid.width = độ rộng tâm cụm của nhóm đề xuất không khớp

journal.cli.speakers.pool.error.lock = không khóa được nhóm đề xuất: { $error }

journal.cli.speakers.pool.error.read = không đọc được nhóm đề xuất: { $error }

journal.cli.speakers.pool.error.write = không ghi được nhóm đề xuất: { $error }

journal.cli.speakers.pool.refusal.days.unreadable = đã từ chối xử lý bù danh sách giọng nói: không liệt kê được các ngày trong nhật ký

journal.cli.speakers.pool.refusal.format.unsupported = đã từ chối xử lý bù danh sách giọng nói: danh sách giọng nói ở định dạng phiên bản này chưa thêm vào được

journal.cli.speakers.pool.refusal.lock.timeout = đã từ chối xử lý bù danh sách giọng nói: khóa danh sách giọng nói hết thời gian chờ

journal.cli.speakers.pool.refusal.lock.timeout.kept = đã từ chối xử lý bù danh sách giọng nói: khóa danh sách giọng nói hết thời gian chờ; phần đã thêm vẫn được giữ

journal.cli.speakers.pool.refusal.pool.unreadable = đã từ chối xử lý bù danh sách giọng nói: không đọc được danh sách giọng nói

journal.cli.speakers.pool.refusal.pool.write.failed = đã từ chối xử lý bù danh sách giọng nói: không ghi được danh sách giọng nói

journal.cli.speakers.pool.refusal.pool.write.failed.kept = đã từ chối xử lý bù danh sách giọng nói: không ghi được danh sách giọng nói; phần đã thêm vẫn được giữ

journal.cli.speakers.pool.refusal.progress.invalid = đã từ chối xử lý bù danh sách giọng nói: tệp tiến độ xử lý bù không hợp lệ; gỡ awareness/speaker_candidates_backfill.json khỏi nhật ký để khởi động lại an toàn

journal.cli.speakers.pool.refusal.progress.unreadable = đã từ chối xử lý bù danh sách giọng nói: không đọc được tệp tiến độ xử lý bù; kiểm tra xem thư mục awareness của nhật ký có đọc được không

journal.cli.speakers.pool.refusal.progress.write.failed = đã từ chối xử lý bù danh sách giọng nói: không ghi được tệp tiến độ xử lý bù

journal.cli.speakers.pool.refusal.progress.write.failed.kept = đã từ chối xử lý bù danh sách giọng nói: không ghi được tệp tiến độ xử lý bù; phần đã thêm vẫn được giữ

journal.cli.think.activity.blocked = hoạt động bị chặn

journal.cli.think.activity.body.data = hoạt động này đến từ buổi tập { $provider }, là dữ liệu cơ thể; không xử lý thêm gì trên đó.

journal.cli.think.activity.day.missing = thiếu tệp ngày hoạt động: { $path }

journal.cli.think.activity.fingerprint.failed = không tạo được mã nhận diện cho đầu vào hoạt động

journal.cli.think.activity.malformed = khai báo khía cạnh sai định dạng. sửa lại, rồi thử lại bằng { $reactivate_flag }.

journal.cli.think.activity.missing = thiếu khía cạnh đích. sau khi khôi phục khai báo, thử lại bằng { $reactivate_flag }; nếu không, hãy phân loại lại đoạn nguồn.

journal.cli.think.activity.muted.blocked = khía cạnh đích đang tắt tiếng. bật tiếng lại, rồi thử lại hoạt động bị chặn bằng { $reactivate_flag }.

journal.cli.think.activity.muted.retry = khía cạnh đích đang tắt tiếng. bật tiếng lại để tiếp tục xử lý hoạt động dang dở.

journal.cli.think.activity.owner.field.held = kết quả hoạt động do người chủ giữ lại

journal.cli.think.activity.pending = đang chờ thử lại hoạt động

journal.cli.think.activity.read.blocked = không đọc được khai báo khía cạnh. sau khi khôi phục quyền truy cập, thử lại hoạt động bị chặn bằng { $reactivate_flag }.

journal.cli.think.activity.read.retry = không đọc được khai báo khía cạnh. hoạt động dang dở sẽ tự thử lại.

journal.cli.think.activity.record.missing = không có bản ghi hoạt động cho phân loại này. sau khi sửa khai báo, xử lý lại đoạn nguồn.

journal.cli.think.activity.repair.required = cần sửa

journal.cli.think.activity.replaced = khía cạnh đích đã bị thay thế. phân loại lại đoạn nguồn; không thể áp dụng kết quả cũ cho khía cạnh thay thế.

journal.cli.think.activity.retry.identity = mã định danh tác vụ hoạt động không khớp

journal.cli.think.activity.retry.kind = không phải tác vụ hoạt động

journal.cli.think.activity.retry.muted = khía cạnh của hoạt động đang tắt tiếng

journal.cli.think.activity.routing = sửa khai báo, rồi xử lý lại đoạn nguồn này.

journal.cli.think.activity.row.missing = thiếu hàng hoạt động: { $path }

journal.cli.think.activity.settled = { $facet }/{ $activity } đã xong: hoạt động này đến từ buổi tập { $provider }, là dữ liệu cơ thể; không xử lý thêm gì trên đó.

journal.cli.think.activity.state = chưa lưu được trạng thái hoạt động: { $error }

journal.cli.think.activity.state.segment = { $segment }: chưa lưu được trạng thái hoạt động: { $error }

journal.cli.think.activity.work.malformed = tác vụ hoạt động sai định dạng: { $path }

journal.cli.think.activity.work.pending = tác vụ hoạt động đang chờ: { $failures }

journal.cli.think.activity.work.running = đầu vào hoạt động trước vẫn đang chạy

journal.cli.think.activity.work.unreadable = không đọc được tác vụ hoạt động { $path }: { $error }

journal.cli.think.activity.work.version = phiên bản tác vụ hoạt động không được hỗ trợ

journal.cli.think.argument.integer = đối số { $option }: giá trị số nguyên không hợp lệ

journal.cli.think.argument.unknown = đối số không nhận diện được: { $argument }

journal.cli.think.argument.value = đối số { $option }: cần một đối số

journal.cli.think.cancelled = đã hủy suy nghĩ

journal.cli.think.daily.blockers.more = { $names }, +{ $count } nữa

journal.cli.think.daily.incomplete = { $units ->
    *[other] { $blockers ->
        *[other] { $phase } ({ $units } đơn vị xử lý hàng ngày chưa kết thúc; còn { $blockers } điểm chặn đoạn{ $details })
    }
}

journal.cli.think.daily.incomplete.record = { $phase } ({ $units } đơn vị xử lý hàng ngày chưa kết thúc; còn { $blockers } điểm chặn đoạn{ $details })

journal.cli.think.daily.inputs.changed = đầu vào gốc đã thay đổi khi đang xử lý cả ngày

journal.cli.think.daily.location.packet = việc dùng lại vị trí hàng ngày không có gói đã lưu

journal.cli.think.daily.location.read = không đọc được vị trí hàng ngày

journal.cli.think.daily.snapshot.changed = bằng chứng hàng ngày đã thay đổi trước khi chuẩn bị

journal.cli.think.daily.snapshot.changed.after = bằng chứng hàng ngày hoặc quy ước giao tiếp đã thay đổi khi đang chuẩn bị

journal.cli.think.daily.snapshot.freeze = không chuẩn bị được đầu vào hàng ngày: { $error }

journal.cli.think.daily.snapshot.parent = thư mục gốc mô-đun xử lý không có thư mục cha

journal.cli.think.daily.snapshot.removed = mô-đun xử lý hàng ngày bị gỡ khi đang chuẩn bị

journal.cli.think.error = { $command }: { $message }

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.health.day.invalid = ngày không hợp lệ { $day }; cần { $date_format }

journal.cli.think.health.directory = không đọc được thư mục { $path }: { $detail }

journal.cli.think.health.marker = lỗi tệp đánh dấu tình trạng: { $detail }

journal.cli.think.health.marker.atomic = không đặt được tệp đánh dấu tình trạng vào vị trí: { $error }

journal.cli.think.health.marker.fingerprint = không đọc được mã nhận diện tệp đánh dấu tình trạng: { $detail }

journal.cli.think.health.marker.io = lỗi I/O tệp đánh dấu tình trạng tại { $path }: { $error }

journal.cli.think.health.marker.lock = không khóa được tệp đánh dấu tình trạng: { $error }

journal.cli.think.health.marker.malformed = tệp đánh dấu tình trạng sai định dạng: { $path }

journal.cli.think.health.marker.stream = tệp đánh dấu tình trạng luồng sai định dạng

journal.cli.think.health.metadata = không đọc được siêu dữ liệu tệp { $path }: { $detail }

journal.cli.think.health.progress.unreadable = tiến độ đoạn chứa bản ghi không đọc được

journal.cli.think.health.read = lỗi I/O nhật ký: { $detail }

journal.cli.think.health.source = lỗi nguồn log tình trạng: { $detail }

journal.cli.think.help = cách dùng: { $syntax }

journal.cli.think.host.sense.missing = trình thực thi Sense do chương trình đang chạy lệnh cung cấp không có sẵn

journal.cli.think.intent.gone = yêu cầu làm lại từ đầu không còn đang chờ

journal.cli.think.log.activity.join = { $command }: đoạn muộn { $day }/{ $segment } đã vào hoạt động đang mở của luồng

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } không đẩy tiếp trạng thái hoạt động trực tiếp

journal.cli.think.log.activity.replay = { $command }: đoạn muộn { $day }/{ $segment } được chạy lại cùng ngày của luồng

journal.cli.think.log.activity.turn = đẩy tiếp trạng thái hoạt động { $stream } không có lượt giữ khóa: { $error }

journal.cli.think.log.budget = kết quả suy nghĩ vượt hạn mức bản ghi log vận hành

journal.cli.think.log.cadence.read = không tải được trạng thái nhịp chạy: { $error }

journal.cli.think.log.cadence.set.aside = không tải được trạng thái nhịp chạy: đã để riêng tệp hỏng

journal.cli.think.log.daily.search = không kiểm tra được tác vụ tìm kiếm trước khi suy nghĩ hàng ngày: { $error }

journal.cli.think.log.day.format = ngày phải theo dạng { $date_format }

journal.cli.think.log.day.local = ngày theo giờ địa phương không hợp lệ

journal.cli.think.log.display.metadata = không lưu được siêu dữ liệu hiển thị cho { $path }: { $error }

journal.cli.think.log.failed = log lượt chạy suy nghĩ { $path } gặp lỗi: { $detail }

journal.cli.think.log.failure.lock = khóa lỗi log lượt chạy suy nghĩ đã hỏng

journal.cli.think.log.held.release = không nhả được { $name } đang giữ cho { $segment }: { $error }

journal.cli.think.log.lock = khóa log lượt chạy suy nghĩ đã hỏng

journal.cli.think.log.name.answers = câu trả lời về tên: { $answers } thay đổi, { $judged } hoạt động được xét lại, { $changed } thay đổi, { $waiting } đang chờ

journal.cli.think.log.provider = { $left ->
    *[other] không có nhà cung cấp suy nghĩ; { $left } đoạn chờ lượt chạy tiếp theo
}

journal.cli.think.log.provider.record = không có nhà cung cấp suy nghĩ; { $left } đoạn chờ lượt chạy tiếp theo

journal.cli.think.log.reconciliation = không đối chiếu được các lần thử lại: { $error }

journal.cli.think.log.segment.turn = suy nghĩ { $day }/{ $segment } không có lượt giữ khóa: { $error }

journal.cli.think.log.work.discovery = tìm việc: lượt quét { $inspected } trên { $days } ngày mất { $elapsed } ms; đã xếp hạng { $handed } tác vụ cho hàng chờ

journal.cli.think.markdown.entities = thực thể Sense

journal.cli.think.markdown.entity = { $kind }: { $name } (role={ $role }, source={ $source }): { $context }

journal.cli.think.markdown.object.both = { $frames ->
    *[other] { $photos ->
        *[other] { $class }: trong { $frames } khung hình và { $photos } ảnh
    }
}

journal.cli.think.markdown.object.both.maximum = { $frames ->
    *[other] { $photos ->
        *[other] { $class }: trong { $frames } khung hình và { $photos } ảnh, tối đa { $most } cùng lúc
    }
}

journal.cli.think.markdown.object.frames = { $frames ->
    *[other] { $class }: trong { $frames } khung hình
}

journal.cli.think.markdown.object.frames.maximum = { $frames ->
    *[other] { $class }: trong { $frames } khung hình, tối đa { $most } cùng lúc
}

journal.cli.think.markdown.object.photos = { $photos ->
    *[other] { $class }: trong { $photos } ảnh
}

journal.cli.think.markdown.object.photos.maximum = { $photos ->
    *[other] { $class }: trong { $photos } ảnh, tối đa { $most } cùng lúc
}

journal.cli.think.markdown.objects = đối tượng

journal.cli.think.markdown.partial.counts = đã bỏ bớt: { $details }

journal.cli.think.markdown.partial.input = đã bỏ bớt: một phần đầu vào không vừa. kết quả này được viết từ một phần đầu vào.

journal.cli.think.markdown.partial.story = câu chuyện này, cùng mọi thứ được lưu kèm, được viết từ một phần hoạt động chứ không phải toàn bộ.

journal.cli.think.markdown.quotes = trích dẫn

journal.cli.think.markdown.sense.entities = ### thực thể

journal.cli.think.markdown.sense.facets = ### khía cạnh

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **người nói:** { $names }

journal.cli.think.markdown.speaker = người nói { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · terminal

journal.cli.think.markdown.terminal.notice = chữ trong terminal. chỉ cho biết điều nhìn thấy, không phải điều bạn đọc, gõ hay làm. việc che mật khẩu và thông tin bí mật khác chỉ là cố gắng hết sức, không bảo đảm che được hết; phần bạn bỏ khỏi mô tả màn hình không bị gỡ khỏi chữ này.

journal.cli.think.markdown.topics = chủ đề

journal.cli.think.outcome.completed = { $command }: { $count } đã hoàn tất

journal.cli.think.outcome.failed = { $command }: { $count } thất bại

journal.cli.think.phase.daily.prerequisites = tác vụ hàng ngày đang chờ điều kiện tiên quyết của đoạn

journal.cli.think.phase.exit = thoát { $code }

journal.cli.think.phase.segment.prerequisites = điều kiện tiên quyết của đoạn đã thay đổi

journal.cli.think.plan.activity.count = đoạn: { $segments }

journal.cli.think.plan.activity.empty = không có tác nhân nào khớp loại hoạt động '{ $kind }'

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] ngày { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (làm mới)
   *[ordinary] ngày { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
}

journal.cli.think.plan.activity.missing = không tìm thấy hoạt động: { $activity } trong khía cạnh '{ $facet }' vào ngày { $day }

journal.cli.think.plan.activity.type = loại:     { $kind }

journal.cli.think.plan.cadence = ngày { $day }: các tác nhân theo nhịp chạy

journal.cli.think.plan.cadence.fire = { $segments ->
    *[other] { $activities ->
        *[other] chạy  { $name }: khung { $segments } đoạn, { $activities } hoạt động
    }
}

journal.cli.think.plan.cadence.fire.record = chạy  { $name }: khung { $segments } đoạn, { $activities } hoạt động

journal.cli.think.plan.cadence.idle = bỏ qua (no-op) { $name }: không có việc mới kể từ lượt chạy theo nhịp gần nhất

journal.cli.think.plan.cadence.skip = bỏ qua  { $name }: chưa hết khoảng thời gian ({ $seconds } giây < { $minutes } phút)

journal.cli.think.plan.day = ngày { $day }

journal.cli.think.plan.day.refresh = ngày { $day } (làm mới)

journal.cli.think.plan.day.segment = ngày { $day } đoạn { $segment }

journal.cli.think.plan.day.segment.refresh = ngày { $day } đoạn { $segment } (làm mới)

journal.cli.think.plan.empty.cadence = không có câu lệnh nào cho lịch chạy: { $cadence }

journal.cli.think.plan.empty.weekly = không có câu lệnh nào cho lịch chạy: { $weekly }

journal.cli.think.plan.flush = ngày { $day } { $flush_flag } đoạn { $segment }

journal.cli.think.plan.flush.empty = không có tác nhân nào đủ điều kiện flush

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] tạo  { $name }
   *[agent] tác nhân  { $name }
}

journal.cli.think.plan.idle = đoạn không có hoạt động: chỉ ghi bản giữ chỗ (trừ khi dùng { $refresh_flag })

journal.cli.think.plan.orchestrator = bộ điều phối Sense (tuyến tính):

journal.cli.think.plan.post.indexer = giai đoạn sau: { $command }

journal.cli.think.plan.post.stats = giai đoạn sau: { $command }

journal.cli.think.plan.pre = giai đoạn trước:  { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = mức ưu tiên { $priority }:

journal.cli.think.plan.reprocess = { $count ->
    *[other] ngày { $day }: xử lý lại { $count } đoạn
}

journal.cli.think.plan.reprocess.record = ngày { $day }: xử lý lại { $count } đoạn

journal.cli.think.plan.schedule.empty = không có câu lệnh nào cho lịch chạy: { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = bỏ qua { $name }: không có hoạt động: { $facets }

journal.cli.think.plan.state = máy trạng thái hoạt động: cập nhật theo từng đoạn

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (đã có): luôn chạy cho đoạn có hoạt động
    [new] { $step }. { $name } ({ $kind }/{ $format }) (mới): luôn chạy cho đoạn có hoạt động
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): luôn chạy cho đoạn có hoạt động
}

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (đã có): nếu có bản chép lời nói (không bao giờ chặn đoạn)
    [new] { $step }. { $name } ({ $kind }/{ $format }) (mới): nếu có bản chép lời nói (không bao giờ chặn đoạn)
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): nếu có bản chép lời nói (không bao giờ chặn đoạn)
}

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (đã có): nếu { $recommend_screen_record }
    [new] { $step }. { $name } ({ $kind }/{ $format }) (mới): nếu { $recommend_screen_record }
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): nếu { $recommend_screen_record }
}

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (đã có): bắt buộc
    [new] { $step }. { $name } ({ $kind }/{ $format }) (mới): bắt buộc
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): bắt buộc
}

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (đã có), nếu có vectơ nhúng âm thanh
    [new] { $step }. { $name } ({ $kind }/{ $format }) (mới), nếu có vectơ nhúng âm thanh
   *[plain] { $step }. { $name } ({ $kind }/{ $format }), nếu có vectơ nhúng âm thanh
}

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] tạo  { $name }/{ $facet } (đã có)
    [generator_new] tạo  { $name }/{ $facet } (mới)
    [generator_plain] tạo  { $name }/{ $facet }
    [agent_existing] tác nhân  { $name }/{ $facet } (đã có)
    [agent_new] tác nhân  { $name }/{ $facet } (mới)
   *[agent_plain] tác nhân  { $name }/{ $facet }
}

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] tạo  { $name } (đã có)
    [generator_new] tạo  { $name } (mới)
    [generator_plain] tạo  { $name }
    [agent_existing] tác nhân  { $name } (đã có)
    [agent_new] tác nhân  { $name } (mới)
   *[agent_plain] tác nhân  { $name }
}

journal.cli.think.plan.total = { $total ->
    *[other] tổng: { $total } tác nhân
}

journal.cli.think.plan.total.record = tổng: { $total } tác nhân

journal.cli.think.plan.weekly = ngày { $day }: các tác nhân hàng tuần

journal.cli.think.preflight.disk = nhật ký của bạn đã hết dung lượng trên ổ đĩa ({ $detail }). cách sửa: giải phóng dung lượng trên ổ đĩa đó, rồi khởi động lại nhật ký.

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }; hãy chạy qua trình giám sát hoặc dừng sạch tiến trình đó

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }; hãy chạy qua trình giám sát hoặc dừng sạch tiến trình hiện tại

journal.cli.think.priority.environment = mức ưu tiên công việc không hợp lệ: { $error }

journal.cli.think.priority.syntax = mức ưu tiên công việc không hợp lệ; cần nhóm 1–6 và thời điểm nguồn

journal.cli.think.repair.segment.missing = thiếu đoạn cần sửa

journal.cli.think.reprocess.record = không ghi nhận được kết quả xử lý lại: { $error }

journal.cli.think.retry.activity.changed = quyền thử lại hoạt động đã thay đổi

journal.cli.think.retry.activity.released = hoạt động không còn bị để riêng

journal.cli.think.retry.daily.changed = quyền thử lại hàng ngày đã thay đổi

journal.cli.think.retry.daily.missing = thiếu quyền thử lại hàng ngày

journal.cli.think.retry.daily.released = đơn vị xử lý hàng ngày không còn bị giữ

journal.cli.think.retry.daily.terminal.missing = thiếu bản ghi kết thúc hàng ngày

journal.cli.think.retry.daily.unresolved = lần thử lại hàng ngày vẫn chưa giải quyết

journal.cli.think.retry.daily.unused = trình ghi hàng ngày chưa dùng quyền thử lại

journal.cli.think.retry.day.mismatch = ngày thử lại không khớp

journal.cli.think.retry.evidence.missing = thiếu bằng chứng thử lại

journal.cli.think.retry.permission.changed = quyền thử lại đã thay đổi

journal.cli.think.retry.raw.coordinate.invalid = tọa độ thử lại gốc không hợp lệ

journal.cli.think.retry.raw.coordinate.utf8 = tọa độ thử lại không phải UTF-8

journal.cli.think.retry.raw.fingerprint.invalid = mã nhận diện đầu vào của lỗi gốc sai định dạng

journal.cli.think.retry.raw.handler.missing = lỗi gốc không có trình xử lý

journal.cli.think.retry.raw.header.incomplete = header xử lý gốc chưa đầy đủ

journal.cli.think.retry.raw.header.kind = header xử lý gốc không phải đối tượng

journal.cli.think.retry.raw.kind = không phải phân tích gốc

journal.cli.think.retry.raw.parent.missing = kết quả gốc không có cấp cha

journal.cli.think.retry.raw.permission.unused = trình ghi gốc chưa dùng quyền thử lại

journal.cli.think.retry.raw.receipt.changed = xác nhận kết thúc gốc đã thay đổi

journal.cli.think.retry.raw.receipt.missing = thiếu xác nhận kết thúc gốc

journal.cli.think.retry.raw.receipt.unpublished = trình ghi gốc chưa đặt xác nhận kết thúc của lượt thử lại này vào vị trí

journal.cli.think.retry.raw.receipt.unreadable = không đọc được xác nhận kết thúc gốc

journal.cli.think.retry.raw.record.malformed = bản ghi xử lý gốc sai định dạng

journal.cli.think.retry.raw.released = kết quả gốc không còn bị giữ

journal.cli.think.retry.raw.schema.unknown = không nhận diện được lược đồ xử lý gốc

journal.cli.think.retry.raw.source.invalid = lỗi gốc không có tên tệp nguồn an toàn

journal.cli.think.retry.raw.source.mismatch = nguồn lỗi gốc không khớp kết quả

journal.cli.think.retry.segment.changed = quyền thử lại đoạn đã thay đổi

journal.cli.think.retry.talent.disabled = mô-đun xử lý đang giữ không còn được bật

journal.cli.think.retry.talent.dispatch = không gửi được mô-đun xử lý đang giữ

journal.cli.think.retry.talent.segment.missing = đoạn không còn tồn tại

journal.cli.think.retry.talent.skipped = không thử lại được mô-đun xử lý đang giữ

journal.cli.think.routing.log.malformed = không đọc được thông tin khôi phục tuyến từ log tình trạng sai định dạng

journal.cli.think.routing.source.invalid = nguồn tuyến được giữ lại không hợp lệ

journal.cli.think.segment.ambiguous = { $count ->
    *[other] đoạn { $day }/{ $segment } bị trùng tên: { $count } luồng dữ liệu dùng chung tên này
}

journal.cli.think.sense.complete = đã hoàn tất xử lý lô

journal.cli.think.sense.config.concurrency = sense: { $handler }.{ $setting } không hợp lệ; dùng mặc định 1

journal.cli.think.sense.config.read = sense: không có cấu hình nhật ký: { $error }

journal.cli.think.sense.config.runtime = sense: { $handler }.{ $setting } không hợp lệ; dùng mặc định { $seconds } giây

journal.cli.think.sense.conflict = { $sense_batch_flag } không dùng chung được với { $options }

journal.cli.think.sense.day = { $sense_batch_flag } cần { $day_flag }

journal.cli.think.sense.day.missing = không tìm thấy thư mục ngày: { $path }

journal.cli.think.sense.deferred = { $quantity ->
    *[other] đã để việc xử lý lô lại sau: { $deferred } trên { $ran } trình xử lý đang chờ; các tệp chưa xong sẽ thử lại
}

journal.cli.think.sense.dry.empty = không tìm thấy tệp chưa xử lý

journal.cli.think.sense.dry.would.process = { $quantity ->
    *[other] sẽ xử lý { $count } tệp ({ $breakdown }):
}

journal.cli.think.sense.error.delete = không xóa được { $path }: { $error }

journal.cli.think.sense.error.deleted.dirty = xử lý lại đã gỡ { $path }, nhưng không đánh dấu bền được ngày { $day } là cần làm lại: { $detail }

journal.cli.think.sense.error.failed = { $failed } thất bại trên { $ran } đã chạy

journal.cli.think.sense.error.held = quyền giữ tạm xử lý lô sense cho ngày { $day } đang do tiến trình khác giữ

journal.cli.think.sense.error.join = tiến trình xử lý Sense không dừng sạch

journal.cli.think.sense.error.lease = lỗi quyền giữ tạm xử lý lô sense: { $error }

journal.cli.think.sense.error.runtime = không có môi trường chạy batch callosum

journal.cli.think.sense.error.scan = không quét được { $path }: { $error }

journal.cli.think.sense.error.timeout = xử lý lô sense hết thời gian chờ sau { $duration }

journal.cli.think.sense.files = { $quantity ->
    *[other] tìm thấy { $count } tệp chưa xử lý cần xử lý ({ $extensions })
}

journal.cli.think.sense.interrupted.write = không ghi nhận được sự kiện { $event } vào { $path }: { $error }

journal.cli.think.sense.lease.skip = quyền giữ tạm xử lý lô Sense cho ngày { $day } đang bị giữ; bỏ qua lượt quét

journal.cli.think.sense.nothing = không tìm thấy tệp chưa xử lý trong { $path }

journal.cli.think.sense.priority.encoding = { $variable } chứa UTF-8 không hợp lệ

journal.cli.think.sense.processing.day = { $quantity ->
    *[other] đang xử lý tệp từ ngày { $day } với { $jobs } tác vụ đồng thời
}

journal.cli.think.sense.processing.segment = { $quantity ->
    *[other] đang xử lý tệp từ ngày { $day } (đoạn: { $segment }) với { $jobs } tác vụ đồng thời
}

journal.cli.think.sense.refused = từ chối xử lý lô sense: { $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
    *[other] đã xóa { $count } tệp đầu ra
}

journal.cli.think.sense.reprocess.deleted.file = đã xóa: { $path }

journal.cli.think.sense.reprocess.dry.empty = không có tệp nào để xóa

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
    *[other] sẽ xóa { $count } tệp đầu ra:
}

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
    *[other] đã giữ { $count } bản chép lời tạo trước khi bật "bỏ qua giọng nói của người khác": hãy tắt tùy chọn đó để xử lý lại
}

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
    *[other] đã giữ { $count } tệp đầu ra mà lần chạy này sẽ không tạo lại
}

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
    *[other] đã giữ { $count } tệp đầu ra tạo khi bật "bỏ qua giọng nói của người khác": không xử lý lại
}

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
    *[other] đã giữ { $count } bản chép lời chưa chép lại được. cài đặt chép lời cho biết đang chờ gì. chạy lại khi sẵn sàng
}

journal.cli.think.sense.retry.changed = đầu vào thử lại gốc đã thay đổi

journal.cli.think.sense.retry.handler = không rõ trình xử lý thử lại gốc

journal.cli.think.sense.retry.kind = lượt thử lại không phải phân tích gốc

journal.cli.think.sense.retry.mismatch = trình xử lý lỗi gốc không khớp nguồn

journal.cli.think.sense.worker.authority = quyền khởi chạy { $handler } không do hệ thống quản lý

journal.cli.think.sense.worker.deferred = để lại sau (mã thoát { $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } thoát với mã { $code }

journal.cli.think.sense.worker.failed = thất bại (mã thoát { $code })

journal.cli.think.sense.worker.launch = không khởi chạy được { $handler }

journal.cli.think.sense.worker.launch.failed = sense: không khởi chạy được { $handler }: { $error }

journal.cli.think.sense.worker.log.tail = sense: chẩn đoán trình xử lý log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: không đọc được chẩn đoán trình xử lý log={ $log }: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } thoát với mã 0 nhưng kết quả chưa xong (kết quả phân tích chưa đầy đủ): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } thoát với mã 0 nhưng không có kết quả là tệp thường: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } thoát với mã 0 nhưng kết quả chưa xong ({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } thoát với mã 0 nhưng không đọc được kết quả { $path }: { $error }

journal.cli.think.sense.worker.pool = không có nhóm xử lý { $handler }

journal.cli.think.sense.worker.program.executable = không lấy được current_exe của bộ điều phối { $handler }: { $error }

journal.cli.think.sense.worker.program.missing = thiếu bộ điều phối { $handler }: { $path }

journal.cli.think.sense.worker.program.nonexecutable = bộ điều phối { $handler } không chạy được: { $path }

journal.cli.think.sense.worker.program.nonregular = bộ điều phối { $handler } không phải tệp: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: chưa dọn xong cây tiến trình handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: dừng có quản lý không thành công handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler } hết thời gian chờ watchdog_timeout sau { $seconds } giây

journal.cli.think.sense.worker.watchdog = trình canh tiến trình hoặc lệnh chờ tiến trình gặp lỗi

journal.cli.think.settle.save = chưa lưu được trạng thái hoàn tất hoạt động: { $error }

journal.cli.think.updated.capability = nền tảng này không có khả năng xử lý phần còn chờ

journal.cli.think.updated.conflict = { $updated_flag } không dùng chung được với { $options }

journal.cli.think.updated.io = lỗi I/O xử lý phần còn chờ tại { $path }: { $error }

journal.cli.think.updated.marker = lỗi tệp đánh dấu xử lý phần còn chờ: { $error }

journal.cli.think.updated.path = lỗi đường dẫn nhật ký khi xử lý phần còn chờ: { $error }

journal.cli.think.updated.state = trạng thái xử lý phần còn chờ sai định dạng: { $detail }

journal.cli.think.usage.error = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } không dùng chung được với { $segment_flag }, { $segments_flag } và { $flush_flag }

journal.cli.think.validation.activity.requires.day = { $activity_flag } cần { $day_flag }

journal.cli.think.validation.activity.requires.facet = { $activity_flag } cần { $facet_flag }

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } không dùng chung được với { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag } và { $weekly_flag }

journal.cli.think.validation.daily.only = { $daily_only_flag } cần { $day_flag } và không kết hợp được với chế độ suy nghĩ khác

journal.cli.think.validation.facet.requires.activity = { $facet_flag } cần { $activity_flag }

journal.cli.think.validation.flush.incompatible = { $flush_flag } không dùng chung được với { $segments_flag } và { $refresh_flag }

journal.cli.think.validation.flush.requires.segment = { $flush_flag } cần { $segment_flag }

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0 không dùng chung được với { $segments_flag } nhiều tiến trình xử lý; đặt { $jobs_flag } thành giá trị dương hoặc { $segment_workers_flag } 1

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } không kết hợp được với { $activity_flag }

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } không dùng chung được với { $refresh_flag }

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } cần { $activity_flag }

journal.cli.think.validation.repair.segment = { $repair_segment_flag } cần { $day_flag } và { $segment_flag } và không kết hợp được với chế độ suy nghĩ khác

journal.cli.think.validation.retry.unit = { $retry_unit_flag } cần { $day_flag } và { $retry_cause_flag } và không kèm chế độ suy nghĩ khác

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } phải từ 1 đến 32

journal.cli.think.validation.segments.incompatible = { $segments_flag } không dùng chung được với { $segment_flag } và { $facet_flag }

journal.cli.think.validation.settle.incompatible = { $settle_flag } không dùng chung được với { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag } và { $cadence_flag }

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } không dùng chung được với { $segment_flag }, { $segments_flag }, { $activity_flag } và { $flush_flag }

journal.cli.think.validation.work.intent = { $work_intent_flag } cần yêu cầu hàng ngày làm lại từ đầu

journal.cli.think.wait.cortex = chờ cortex không thành công: { $error }

journal.cli.think.wait.failed = chờ không thành công: { $error }

journal.cli.importer.body.apple.space.estimate = lần nhập này có thể cần khoảng { $need } dung lượng trống. ổ đĩa còn { $free } dung lượng trống. lần nhập vẫn sẽ chạy.

journal.cli.think.plan.muted = bỏ qua { $name } vì khía cạnh đã tắt tiếng: { $facets }

journal.cli.think.plan.no.active = bỏ qua { $name } vì không có khía cạnh nào đang hoạt động

journal.cli.doctor.parakeet.not.used = nhật ký này không dùng Parakeet trên máy tính này

journal.cli.setup.clean.confirm.label.recognition.files = tệp nhận dạng lời nói và nhận dạng văn bản

journal.cli.setup.clean.reason.journal.running = nhật ký của bạn vẫn đang chạy. thoát ứng dụng journal, hoặc dừng nhật ký nếu bạn đã khởi chạy trong terminal, rồi chạy lại lệnh này
