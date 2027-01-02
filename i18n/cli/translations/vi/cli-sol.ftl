journal.cli.backup.config.canonical.recovery.characters = khóa khôi phục dạng chuẩn có ký tự { $Crockford } không hợp lệ

journal.cli.backup.config.canonical.recovery.length = khóa khôi phục dạng chuẩn phải có đúng 64 ký tự

journal.cli.backup.config.entropy = không tạo được khóa sao lưu.

journal.cli.backup.config.hosted.delete = không xóa được thông tin đã lưu của bản sao lưu được mã hóa.

journal.cli.backup.config.hosted.read = không đọc được thông tin đã lưu của bản sao lưu được mã hóa.

journal.cli.backup.config.hosted.write = không lưu được thông tin của bản sao lưu được mã hóa.

journal.cli.backup.config.invalid.destination.shape = đích sao lưu phải là một đối tượng { $JSON }

journal.cli.backup.config.invalid.mode = chế độ sao lưu phải là { $byo } hoặc { $operated }

journal.cli.backup.config.invalid.offload.bytes = giá trị byte khi chuyển sang bản sao lưu phải là số nguyên dương hoặc null

journal.cli.backup.config.invalid.offload.enabled = giá trị bật chuyển sang bản sao lưu phải là boolean

journal.cli.backup.config.invalid.offload.shape = cấu hình chuyển sang bản sao lưu phải gồm { $enabled }, { $budget_bytes }, { $floor_bytes }

journal.cli.backup.config.invalid.offload.status = trạng thái chuyển sang bản sao lưu phải là { $ok_value }, { $skipped_value }, { $stalled_value } hoặc { $error_value }

journal.cli.backup.config.invalid.restore.counters = bộ đếm khôi phục sao lưu phải là số nguyên không âm

journal.cli.backup.config.invalid.restore.scope = phạm vi khôi phục sao lưu phải là { $day_value }, { $all_value } hoặc { $journal_value }

journal.cli.backup.config.invalid.restore.status = trạng thái khôi phục sao lưu phải là { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value } hoặc { $error_value }

journal.cli.backup.config.invalid.retention.shape = cấu hình thời gian giữ bản sao lưu phải gồm { $hourly }, { $daily }, { $weekly }, { $monthly }

journal.cli.backup.config.invalid.retention.value = giá trị thời gian giữ bản sao lưu phải là số nguyên không âm

journal.cli.backup.config.invalid.verification.status = trạng thái xác minh bản sao lưu phải là { $ok_value }, { $skipped_value } hoặc { $error_value }

journal.cli.backup.config.lock.timeout = không lấy được khóa cho { $path } trong { $seconds } giây

journal.cli.backup.config.missing.credential = thiếu thông tin xác thực sao lưu: { $key }

journal.cli.backup.config.recovery.parse = khóa khôi phục phải có đúng 64 ký tự { $Crockford } sau khi dọn ký tự thừa

journal.cli.backup.config.stored.keys = khóa sao lưu phải là chuỗi nếu có

journal.cli.backup.config.teardown.recovery.corrupt = bản ghi về lần tắt và xóa bản sao lưu bị hỏng hoặc không hợp lệ.

journal.cli.backup.config.teardown.recovery.delete = không xóa được bản ghi về lần tắt và xóa bản sao lưu.

journal.cli.backup.config.teardown.recovery.read = không đọc được bản ghi về lần tắt và xóa bản sao lưu.

journal.cli.backup.config.teardown.recovery.write = không lưu được bản ghi về lần tắt và xóa bản sao lưu.

journal.cli.backup.config.unsupported.backend = loại nơi lưu trữ sao lưu không được hỗ trợ

journal.cli.backup.destination.backend.prefix = kho sao lưu phải bắt đầu bằng { $backend }: (ví dụ { $example }).

journal.cli.backup.destination.hosted = { $company } vận hành nơi lưu trữ bản sao lưu của bạn nên không có đích để đổi ở đây. hãy quản lý trong trang quản lý dịch vụ.

journal.cli.backup.destination.refused.access = nơi lưu trữ của bạn đã từ chối quyền truy cập. kiểm tra tên bucket và bảo đảm thông tin xác thực này có quyền đọc, ghi và xóa ở đó. chưa lưu gì.

journal.cli.backup.destination.refused.auth.failed = đích đã từ chối thông tin xác thực. chưa lưu gì.

journal.cli.backup.destination.refused.backup.key.refused = nơi lưu trữ chấp nhận thông tin xác thực này, nhưng khóa riêng của nhật ký không mở được bản sao lưu ở đó nên chưa lưu gì. hãy tìm trợ giúp cho lỗi này.

journal.cli.backup.destination.refused.bucket.not.found = thông tin xác thực này không mở được bucket có tên đó. kiểm tra tên bucket trong kho sao lưu. chưa lưu gì.

journal.cli.backup.destination.refused.locked = bản sao lưu ở đó đang bận. thử lại sau ít phút. chưa lưu gì.

journal.cli.backup.destination.refused.other = không mở được đích. kiểm tra kho sao lưu và thông tin xác thực, rồi thử lại. chưa lưu gì.

journal.cli.backup.destination.refused.repo.missing = không tìm thấy bản sao lưu nào ở đó với thông tin xác thực này. chưa lưu gì.

journal.cli.backup.destination.refused.repository.key.refused = đã có một bản sao lưu ở đó nhưng khóa khôi phục của bạn không mở được. chọn đích khác. chưa lưu gì.

journal.cli.backup.destination.refused.setup.cut.short = một lần thiết lập trước ở đó bị ngắt giữa chừng và không hoàn tất được. dùng một thư mục trống trong bucket của bạn. chưa lưu gì.

journal.cli.backup.destination.refused.timeout = đích không phản hồi kịp. kiểm tra kho sao lưu và thông tin xác thực, rồi thử lại. chưa lưu gì.

journal.cli.backup.destination.setup.failed = không thiết lập được bản sao lưu ở đó ({ $reason }). chưa lưu gì.

journal.cli.backup.destination.switch.confirm = để chuyển sang nơi khác, chạy lại với { $confirm_new_repository_flag }.

journal.cli.backup.destination.switch.lead = đó là một kho sao lưu khác. bản sao lưu hiện có của bạn vẫn nằm yên ở chỗ cũ, không thay đổi, và nhật ký của bạn sẽ không còn sao lưu vào hay khôi phục từ bản sao lưu cũ đó.

journal.cli.backup.enable.complete = đã bật sao lưu.

journal.cli.backup.enable.complete.key = đã bật sao lưu. khóa khôi phục của bạn:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = khóa khôi phục của bạn (viết ra và cất giữ, đây là cách duy nhất để khôi phục):{ $line_break }{ $key_grid }{ $line_break }xác nhận bằng cách truyền lại khóa qua pipe: { $command_enable }

journal.cli.backup.enable.destination.required = đặt đích trước: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = khóa khôi phục không khớp.

journal.cli.backup.enable.refused.access = nơi lưu trữ của bạn đã từ chối quyền truy cập. kiểm tra tên bucket và bảo đảm thông tin xác thực này có quyền đọc, ghi và xóa ở đó. chưa bật gì.

journal.cli.backup.enable.refused.auth.failed = đích đã từ chối thông tin xác thực. chưa bật gì.

journal.cli.backup.enable.refused.bucket.not.found = thông tin xác thực này không mở được bucket có tên đó. kiểm tra tên bucket trong kho sao lưu. chưa bật gì.

journal.cli.backup.enable.refused.locked = bản sao lưu ở đó đang bận. thử lại sau ít phút. chưa bật gì.

journal.cli.backup.enable.refused.other = không mở được đích. kiểm tra kho sao lưu và thông tin xác thực, rồi thử lại. chưa bật gì.

journal.cli.backup.enable.refused.repository.key.refused = đã có một bản sao lưu ở đó nhưng khóa khôi phục của bạn không mở được. chọn đích khác. chưa bật gì.

journal.cli.backup.enable.refused.setup.cut.short = một lần thiết lập trước ở đó bị ngắt giữa chừng và không hoàn tất được. dùng một thư mục trống trong bucket của bạn. chưa bật gì.

journal.cli.backup.enable.refused.timeout = đích không phản hồi kịp. kiểm tra kho sao lưu và thông tin xác thực, rồi thử lại. chưa bật gì.

journal.cli.backup.enable.repository.missing = không tìm thấy kho sao lưu; hãy khởi tạo trước hoặc đặt { $recovery_setting } trong cấu hình.

journal.cli.backup.error = lỗi: { $message }

journal.cli.backup.existing.enable = sao lưu vẫn đang tắt. để dùng bản sao lưu đó, chạy { $command_enable } { $use_existing_backup_flag }.

journal.cli.backup.existing.lead = nhật ký của bạn đã có bản sao lưu ở đó. nếu dùng bản này, bản sao mới sẽ thêm vào các bản đang có. nếu một bản sao khác của nhật ký trên máy tính khác cũng sao lưu vào đó, cả hai máy dùng chung một bản sao lưu: tắt và xóa bản sao lưu trên một máy sẽ xóa bản sao lưu của cả hai.

journal.cli.backup.existing.switch = chưa lưu gì. để dùng bản sao lưu đó, chạy lại với { $confirm_new_repository_flag } { $use_existing_backup_flag }.

journal.cli.backup.help.destination = cách dùng: { $syntax }

journal.cli.backup.help.offload = cách dùng: { $syntax }

journal.cli.backup.help.recovery.key = cách dùng: { $syntax }

journal.cli.backup.help.root = cách dùng: { $syntax }

journal.cli.backup.hosted.field = thiếu { $name }.

journal.cli.backup.init.code = không khởi tạo được kho sao lưu ({ $code_field }{ $returncode }).

journal.cli.backup.init.failed = không khởi tạo được kho sao lưu.

journal.cli.backup.init.retained = không khởi tạo được kho sao lưu; cần xem lại trạng thái thao tác được giữ lại.

journal.cli.backup.input.io = lỗi I/O trên { $stdin_stream }.

journal.cli.backup.input.json = { $json_format } không hợp lệ trên { $stdin_stream }: { $error }

journal.cli.backup.input.limit = yêu cầu trên { $stdin_stream } vượt quá giới hạn đầu vào { $json_format }.

journal.cli.backup.input.object = cần một đối tượng { $json_format } trên { $stdin_stream }.

journal.cli.backup.offload.media.byte.overflow = tổng số byte tệp phương tiện bị tràn số

journal.cli.backup.offload.media.file.overflow = tổng số tệp phương tiện bị tràn số

journal.cli.backup.offload.preview.held = hiện không xem trước được (chỉ đọc) việc chuyển tệp phương tiện sang bản sao lưu. chưa bắt đầu chuyển gì.

journal.cli.backup.offload.restore.day.invalid = ngày không hợp lệ.

journal.cli.backup.offload.restore.day.or.all = chỉ dùng một ngày hoặc { $all_flag }, không dùng cả hai.

journal.cli.backup.offload.restore.day.required = cung cấp một ngày hoặc { $all_flag }.

journal.cli.backup.offload.restore.heading = khôi phục tệp phương tiện đã chuyển sang bản sao lưu:

journal.cli.backup.offload.restore.reason.archive.unbound = nhật ký của bạn không xác định được một số tệp nằm trong bản sao lưu nào nên chưa khôi phục những tệp đó

journal.cli.backup.offload.restore.reason.auth.failed = khóa mà nhật ký của bạn dùng không mở được bản sao lưu

journal.cli.backup.offload.restore.reason.backup.not.ready = bản sao lưu chưa được thiết lập nên chưa lấy lại được tệp đã chuyển sang bản sao lưu

journal.cli.backup.offload.restore.reason.destination.admission.failed = nhật ký của bạn không mở được bản sao lưu

journal.cli.backup.offload.restore.reason.failed = quá trình khôi phục đã dừng trước khi hoàn tất

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
   *[other] không đọc được { $count } tệp từ bản sao lưu của bạn
}

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = sao lưu được mã hóa chưa bật trong trang quản lý dịch vụ nên quá trình khôi phục đã dừng

journal.cli.backup.offload.restore.reason.insufficient.free.space = máy tính này không còn đủ dung lượng trống để đưa tệp về lại

journal.cli.backup.offload.restore.reason.ledger.degraded = không đọc được một phần sổ chuyển dữ liệu về nội dung trong bản sao lưu nên nhật ký không rõ cần khôi phục gì

journal.cli.backup.offload.restore.reason.legacy.read.failed = không đọc được bản sao lưu của tệp phương tiện do phiên bản nhật ký cũ chuyển đi nên chưa khôi phục

journal.cli.backup.offload.restore.reason.legacy.review.held = không đối chiếu được tệp phương tiện do phiên bản nhật ký cũ chuyển đi với bản sao lưu nên chưa khôi phục

journal.cli.backup.offload.restore.reason.legacy.verification.failed = bản sao lưu của tệp phương tiện do phiên bản nhật ký cũ chuyển đi không khớp với bản ghi nên chưa khôi phục

journal.cli.backup.offload.restore.reason.locked = nhật ký hoặc bản sao lưu đang bận nên quá trình khôi phục đã dừng. thử lại sau vài phút, nếu còn lặp lại thì hãy tìm trợ giúp

journal.cli.backup.offload.restore.reason.missing.file.after.restore = một tệp lẽ ra phải quay lại sau khi khôi phục đang bị thiếu

journal.cli.backup.offload.restore.reason.nothing.to.restore = không có gì đã chuyển sang bản sao lưu để khôi phục

journal.cli.backup.offload.restore.reason.rclone.unavailable = chương trình { $rclone_program } không có sẵn

journal.cli.backup.offload.restore.reason.repo.missing = nhật ký của bạn không tìm thấy bản sao lưu tại đích

journal.cli.backup.offload.restore.reason.restic.unavailable = chương trình sao lưu { $restic_program } không có sẵn

journal.cli.backup.offload.restore.reason.restore.conflict = một tệp khác đã nằm tại chỗ của ít nhất một trong các tệp này, nên giữ nguyên tệp đang có và không khôi phục bản từ sao lưu

journal.cli.backup.offload.restore.reason.restore.held = nhật ký của bạn chưa tiếp tục khôi phục được

journal.cli.backup.offload.restore.reason.restore.not.published = ít nhất một tệp chưa đưa về lại được nhật ký của bạn lần này và không có gì được đặt vào chỗ đó, thử lại sau

journal.cli.backup.offload.restore.reason.segment.identity = nhật ký của bạn không ghép khớp được một số tệp với bản ghi âm hoặc màn hình nào nên chưa khôi phục những tệp đó

journal.cli.backup.offload.restore.reason.segment.missing = bản ghi âm hoặc màn hình chứa một số tệp không còn trong nhật ký của bạn nữa nên chưa khôi phục những tệp đó

journal.cli.backup.offload.restore.reason.stream.marker.failed = đã khôi phục tệp, nhưng không cập nhật được bản ghi của nhật ký sau đó

journal.cli.backup.offload.restore.reason.timeout = bản sao lưu phản hồi quá lâu nên quá trình khôi phục đã dừng

journal.cli.backup.offload.restore.reason.unknown.code = đã dừng không rõ lý do ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = một tệp đã khôi phục không khớp với nội dung lẽ ra phải có, nên có thể bị hỏng

journal.cli.backup.offload.restore.step.unreadable = chạy lại đúng lệnh khôi phục đó. nếu vẫn chưa lấy lại đủ, hãy tìm trợ giúp. cho đến khi mọi thứ trở về đủ, để nguyên bản sao lưu như hiện tại: không tắt và không đổi nơi lưu trữ. đó có thể là bản duy nhất của phần chưa lấy lại được.

journal.cli.backup.offload.restore.storage.elsewhere = nhật ký của bạn đã sao lưu một số bản ghi âm và bản ghi màn hình từ { $dates } vào nơi lưu trữ trước đó. giữ nguyên nơi lưu trữ đó. nếu chuyển về lại được, bạn có thể thử khôi phục ở đó.

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
   *[other] nhật ký của bạn đã sao lưu một số bản ghi âm và bản ghi màn hình từ { $days } ngày khác nhau vào nơi lưu trữ trước đó. giữ nguyên nơi lưu trữ đó. nếu chuyển về lại được, bạn có thể thử khôi phục ở đó.
}

journal.cli.backup.offload.restore.storage.skipped = một số bản ghi âm và bản ghi màn hình mà nhật ký của bạn đã sao lưu vào nơi lưu trữ trước đó chưa quay về.

journal.cli.backup.offload.restore.storage.unknown = nhật ký của bạn không rõ bản sao lưu nào giữ một số bản ghi âm và bản ghi màn hình từ { $dates }. giữ nguyên mọi nơi lưu trữ sao lưu trước đó cho đến khi bạn biết rõ.

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
   *[other] nhật ký của bạn không rõ bản sao lưu nào giữ một số bản ghi âm và bản ghi màn hình từ { $days } ngày khác nhau. giữ nguyên mọi nơi lưu trữ sao lưu trước đó cho đến khi bạn biết rõ.
}

journal.cli.backup.offload.restore.unfinished = quá trình khôi phục kết thúc chưa trọn vẹn, thử lại sau.

journal.cli.backup.offload.status.heading = chuyển tệp phương tiện sang bản sao lưu:

journal.cli.backup.offload.status.invalid = trạng thái chuyển tệp phương tiện sang bản sao lưu không hợp lệ.

journal.cli.backup.offload.status.overflow = tổng trạng thái tệp phương tiện bị tràn số

journal.cli.backup.offload.use.installed = chạy `{ $command_offload_run }` bằng lệnh { $program } đã cài.

journal.cli.backup.output.json = không xuất được đầu ra { $json_format }.

journal.cli.backup.pause.already = sao lưu đã tạm dừng rồi.

journal.cli.backup.pause.complete = đã tạm dừng sao lưu. chạy `{ $command_resume }` để tiếp tục.

journal.cli.backup.pause.off = sao lưu đang tắt nên không có gì để tạm dừng.

journal.cli.backup.paused = sao lưu đang tạm dừng nên không chạy. chạy `{ $resume }` để bắt đầu lại.

journal.cli.backup.payload.backend = thiếu loại nơi lưu trữ.

journal.cli.backup.payload.credential = thiếu thông tin xác thực: { $key }.

journal.cli.backup.payload.credentials = thiếu thông tin xác thực.

journal.cli.backup.payload.recovery.key = thiếu { $key_field }.

journal.cli.backup.payload.repository = thiếu kho sao lưu.

journal.cli.backup.payload.unsupported = loại nơi lưu trữ không được hỗ trợ.

journal.cli.backup.prune.busy = một lượt kiểm tra bản sao lưu hoặc một lượt dọn bớt khác đang chạy nên lệnh này chưa chạy. thử lại sau.

journal.cli.backup.prune.complete = đã dọn bớt bản chụp theo thời gian giữ.

journal.cli.backup.prune.damaged = lượt kiểm tra thấy bản sao lưu của bạn bị hỏng nên tạm hoãn việc dọn bớt. hãy tìm trợ giúp cho lỗi này và để nguyên bản sao lưu như hiện tại cho đến lúc đó: không tắt và không đổi nơi lưu trữ.

journal.cli.backup.prune.detail.failure.rclone.unavailable = không dọn bớt được: chương trình { $rclone_program } không có sẵn. { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = không dọn bớt được: chương trình sao lưu { $restic_program } không có sẵn. { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = không dọn bớt được: đích đã từ chối quyền ghi này.

journal.cli.backup.prune.failure.auth.failed = không dọn bớt được: khóa sao lưu không mở được đích.

journal.cli.backup.prune.failure.binding.invalid = không dọn bớt được: kết nối của nhật ký tới sao lưu được mã hóa bị từ chối.

journal.cli.backup.prune.failure.binding.superseded = không dọn bớt được: một bản sao khác của nhật ký đã tiếp quản sao lưu được mã hóa.

journal.cli.backup.prune.failure.broker.error = không dọn bớt được: dịch vụ sao lưu do { $company } vận hành không hoàn tất được yêu cầu.

journal.cli.backup.prune.failure.broker.unreachable = không dọn bớt được: không kết nối được tới dịch vụ sao lưu do { $company } vận hành.

journal.cli.backup.prune.failure.bucket.not.found = không dọn bớt được: thông tin xác thực không mở được bucket ghi trong kho sao lưu.

journal.cli.backup.prune.failure.failed = không dọn bớt được: đã dừng vì lỗi.

journal.cli.backup.prune.failure.journal.path.unresolved = không dọn bớt được: không tìm thấy nhật ký của bạn.

journal.cli.backup.prune.failure.locked = không dọn bớt được: bản sao lưu ở đích đang bị khóa, thường do một lần chạy chưa xong hoặc bị gián đoạn.

journal.cli.backup.prune.failure.not.turned.on.in.portal = không dọn bớt được: sao lưu được mã hóa chưa bật trong trang quản lý dịch vụ.

journal.cli.backup.prune.failure.rclone.unavailable = không dọn bớt được: chương trình { $rclone_program } không có sẵn.

journal.cli.backup.prune.failure.repo.exists = không dọn bớt được: đã có bản sao lưu ở đó.

journal.cli.backup.prune.failure.repo.missing = không dọn bớt được: không tìm thấy đích sao lưu.

journal.cli.backup.prune.failure.repository.unsupported = không dọn bớt được: kho sao lưu trong cài đặt sao lưu không bắt đầu bằng { $s3_backend } hoặc { $b2_backend } cho khớp với loại nơi lưu trữ.

journal.cli.backup.prune.failure.restic.unavailable = không dọn bớt được: chương trình sao lưu { $restic_program } không có sẵn.

journal.cli.backup.prune.failure.timeout = không dọn bớt được: chạy quá lâu nên đã dừng.

journal.cli.backup.prune.failure.unknown.code = không dọn bớt được: đã dừng không rõ lý do ({ $code }).

journal.cli.backup.prune.failure.unreachable = không dọn bớt được: không kết nối được tới đích.

journal.cli.backup.prune.skipped = bỏ qua dọn bớt (chưa bật hoặc chưa cấu hình).

journal.cli.backup.recovery.key.missing = chưa đặt khóa khôi phục.

journal.cli.backup.restore.already.set.up = không bắt đầu khôi phục được: nhật ký của bạn đã thiết lập xong nên không thể khôi phục đè lên. để dùng bản sao lưu, hãy tạo nhật ký mới rồi chọn khôi phục khi thiết lập ban đầu.

journal.cli.backup.restore.begun.backup.not.found = không khôi phục được: một lần khôi phục trước đó dừng giữa chừng và bản sao lưu mà lần đó đang chép không có ở nơi lưu trữ bạn nhập. nếu lần đầu bạn có nhập thông tin lưu trữ thì hãy nhập lại đúng như vậy. nếu không, chạy `solstone journal recovery retry`. hoặc tạo nhật ký mới rồi chọn khôi phục khi thiết lập ban đầu.

journal.cli.backup.restore.complete = khôi phục xong: { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }.

journal.cli.backup.restore.degraded.integrity.failed = khôi phục xong nhưng có sự cố: { $counters }; bản sao lưu không đạt kiểm tra tính toàn vẹn và có thể đã hỏng, nên nhật ký chưa dùng bản sao lưu này ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.integrity.unverified = khôi phục xong nhưng có sự cố: { $counters }; lượt kiểm tra sau đó không xác nhận được bản sao lưu còn nguyên vẹn nên nhật ký chưa dùng bản sao lưu này ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.other = khôi phục xong nhưng có sự cố: { $counters }; bằng chứng sau khi khôi phục không đầy đủ ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.restore.summary.missing = khôi phục xong nhưng có sự cố: { $counters }; bản tóm tắt khôi phục bị thiếu hoặc sai định dạng ({ $reason_field }{ $code }).

journal.cli.backup.restore.failed.counters = không khôi phục được: { $counters }.

journal.cli.backup.restore.failure.access = không khôi phục được: đích từ chối quyền truy cập với thông tin xác thực này; { $counters }.

journal.cli.backup.restore.failure.auth.failed = không khôi phục được: khóa khôi phục bạn nhập không mở được bản sao lưu này; { $counters }.

journal.cli.backup.restore.failure.body.rebuild.failed = không khôi phục được: không dựng lại được nhật ký của bạn từ các tệp đã khôi phục; { $counters }.

journal.cli.backup.restore.failure.bucket.not.found = không khôi phục được: thông tin xác thực này không mở được bucket ghi trong kho sao lưu; { $counters }.

journal.cli.backup.restore.failure.credentials.refused = không khôi phục được: đích từ chối thông tin xác thực; { $counters }.

journal.cli.backup.restore.failure.destination.admission.failed = không khôi phục được: không kết nối được tới đích sao lưu; { $counters }.

journal.cli.backup.restore.failure.destination.invalid = không khôi phục được: đích sao lưu không hợp lệ; { $counters }.

journal.cli.backup.restore.failure.destination.publish.failed = không khôi phục được: không lưu được nhật ký đã khôi phục vào đích; { $counters }.

journal.cli.backup.restore.failure.full.scan.failed = không khôi phục được: lượt quét toàn bộ nhật ký đã khôi phục không thành công; { $counters }.

journal.cli.backup.restore.failure.insufficient.free.space = không khôi phục được: không đủ dung lượng trống cho lần khôi phục này nên chưa thay đổi gì; { $counters }.

journal.cli.backup.restore.failure.integrity.check.io.failed = không khôi phục được: không kiểm tra được các tệp đã khôi phục; { $counters }.

journal.cli.backup.restore.failure.integrity.failed = không khôi phục được: bản sao lưu không đạt kiểm tra tính toàn vẹn và có thể đã hỏng, nên nhật ký chưa dùng bản sao lưu này; { $counters }.

journal.cli.backup.restore.failure.integrity.unverified = không khôi phục được: lượt kiểm tra sau đó không xác nhận được bản sao lưu còn nguyên vẹn nên nhật ký chưa sẵn sàng để dùng; { $counters }. chạy lại đúng lệnh khôi phục đó, hoặc tạo nhật ký mới.

journal.cli.backup.restore.failure.invalid.key = không khôi phục được: khóa khôi phục bạn nhập không khớp với bản sao lưu này; { $counters }.

journal.cli.backup.restore.failure.journal.already.set.up = không khôi phục được: nhật ký của bạn đã thiết lập xong nên không thể khôi phục đè lên. để dùng bản sao lưu, hãy tạo nhật ký mới rồi chọn khôi phục khi thiết lập ban đầu; { $counters }.

journal.cli.backup.restore.failure.journal.snapshot.not.found = không khôi phục được: không tìm thấy bản sao lưu nào của nhật ký; { $counters }.

journal.cli.backup.restore.failure.locked = không khôi phục được: bản sao lưu tại đích đang bận; { $counters }.

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = không khôi phục được: không lưu được xác nhận khôi phục; { $counters }.

journal.cli.backup.restore.failure.recovery.key.publish.failed = không khôi phục được: không lưu được khóa khôi phục; { $counters }.

journal.cli.backup.restore.failure.repo.missing = không khôi phục được: không có bản sao lưu nào tại đích; { $counters }.

journal.cli.backup.restore.failure.restic.unavailable = không khôi phục được: chương trình sao lưu { $restic_program } không có sẵn; { $counters }.

journal.cli.backup.restore.failure.restore.failed = không khôi phục được: quá trình khôi phục không hoàn tất; { $counters }.

journal.cli.backup.restore.failure.restore.io.failed = không khôi phục được: không ghi được tệp trong lúc khôi phục; { $counters }.

journal.cli.backup.restore.failure.restore.record.failed = không khôi phục được: không lưu được kết quả khôi phục; { $counters }.

journal.cli.backup.restore.failure.restore.summary.missing = không khôi phục được: đã khôi phục xong nhưng thiếu bản tóm tắt; { $counters }.

journal.cli.backup.restore.failure.snapshot.catalog.invalid = không khôi phục được: danh sách bản sao lưu không hợp lệ; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.failed = không khôi phục được: không lấy được danh sách bản sao lưu; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.io.failed = không khôi phục được: không đọc được danh sách bản sao lưu; { $counters }.

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = không khôi phục được: có nhiều hơn một bản sao lưu khớp nên không tự chọn được; { $counters }.

journal.cli.backup.restore.failure.timeout = không khôi phục được: chạy quá lâu nên đã dừng; { $counters }.

journal.cli.backup.restore.failure.unknown.code = không khôi phục được: đã dừng không rõ lý do ({ $code }); { $counters }.

journal.cli.backup.restore.hosted.choose.ambiguous = bản chụp '{ $snapshot }' khớp với nhiều hơn một bản sao lưu nên không chọn được để khôi phục.

journal.cli.backup.restore.hosted.choose.cancelled = đã hủy khôi phục trước khi chọn bản sao lưu.

journal.cli.backup.restore.hosted.choose.empty = không tìm thấy bản sao lưu nào cho lần khôi phục này.

journal.cli.backup.restore.hosted.choose.heading = bản sao lưu có sẵn:

journal.cli.backup.restore.hosted.choose.invalid = nhập số thứ tự trong danh sách, mã bản chụp hoặc { $quit } để hủy.

journal.cli.backup.restore.hosted.choose.missing = không tìm thấy bản sao lưu khớp với bản chụp '{ $snapshot }'.

journal.cli.backup.restore.hosted.choose.noninteractive = có nhiều bản sao lưu. chạy lại với { $flag } để chọn một bản.

journal.cli.backup.restore.hosted.choose.prompt = nhập số thứ tự bản sao lưu hoặc mã bản chụp (hoặc { $quit } để hủy):

journal.cli.backup.restore.hosted.done = khôi phục xong.

journal.cli.backup.restore.hosted.done.snapshot = đã khôi phục bản sao lưu { $snapshot }.

journal.cli.backup.restore.hosted.error.capability = nhật ký của bạn không mở được phiên khôi phục.

journal.cli.backup.restore.hosted.error.degraded = khôi phục xong nhưng có sự cố cần bạn xem.

journal.cli.backup.restore.hosted.error.failed = không khôi phục được.

journal.cli.backup.restore.hosted.error.operation.missing = quá trình khôi phục ngừng báo trạng thái trước khi hoàn tất.

journal.cli.backup.restore.hosted.error.portal.url = nhật ký của bạn trả về liên kết phê duyệt bị thiếu hoặc không an toàn.

journal.cli.backup.restore.hosted.error.recovery.mismatch = bản chụp hoặc cây con đã yêu cầu không khớp với lần khôi phục đang chờ ({ $snapshot }, { $subtree }).

journal.cli.backup.restore.hosted.error.recovery.not.hosted = nhật ký của bạn đang tạm dừng khi khôi phục từ nơi lưu trữ của riêng bạn, không phải từ sao lưu được mã hóa do { $company } vận hành. hãy chạy { $cmd }.

journal.cli.backup.restore.hosted.error.recovery.state = nhật ký của bạn đang tạm dừng trong quá trình khôi phục ({ $state }) nên chưa bắt đầu khôi phục bản sao lưu được mã hóa do { $company } vận hành được. chạy { $cmd } để kiểm tra.

journal.cli.backup.restore.hosted.error.refused = lệnh khôi phục đã bị từ chối.

journal.cli.backup.restore.hosted.error.subscription = sao lưu được mã hóa chưa bật. hãy bật xong trong trang quản lý dịch vụ, rồi thử khôi phục lại.

journal.cli.backup.restore.hosted.error.timeout = hết thời gian chờ phê duyệt khôi phục.

journal.cli.backup.restore.hosted.help = cách dùng: { $cmd }{ $line_break }{ $line_break }khôi phục bản sao lưu được mã hóa do { $company } vận hành khi thiết lập ban đầu hoặc khi khôi phục bị tạm dừng, qua kết nối cục bộ của nhật ký đang chạy.{ $line_break }{ $line_break }tùy chọn:{ $line_break }  { $flag_file }  đọc khóa khôi phục từ tệp{ $line_break }  { $flag_stdin }        đọc khóa khôi phục từ đầu vào chuẩn{ $line_break }  { $flag_snap }           mã bản chụp cần khôi phục (hoặc xác minh khi khôi phục){ $line_break }  { $flag_sub }       xác minh cây con dự kiến{ $line_break }  { $flag_wait }       số giây chờ phê duyệt trong trang quản lý dịch vụ (mặc định 900){ $line_break }  { $flag_poll }      số giây giữa các lần kiểm tra trạng thái (mặc định 2){ $line_break }  { $flag_no_qr }                     không in mã QR trên terminal{ $line_break }  { $flag_ascii }                  vẽ mã QR trên terminal bằng ASCII thuần{ $line_break }  { $flag_json }                      in một kết quả JSON (liên kết phê duyệt in ra stderr)

journal.cli.backup.restore.hosted.portal = phê duyệt lần khôi phục trong trang quản lý dịch vụ (bằng bất kỳ trình duyệt nào): { $url }

journal.cli.backup.restore.hosted.prompt.key = khóa khôi phục:

journal.cli.backup.restore.hosted.usage.missing.value = thiếu giá trị cho { $flag }.

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } phải là số nguyên dương tính bằng giây.

journal.cli.backup.restore.hosted.usage.unknown = tùy chọn hoặc đối số không rõ cho { $cmd }: { $arg }

journal.cli.backup.restore.hosted.waiting = đang chờ phê duyệt trong trang quản lý dịch vụ…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = cũng không lưu được kết quả: không dựng lại được nhật ký của bạn từ các tệp đã khôi phục.

journal.cli.backup.restore.recording.failure.destination.admission.failed = cũng không lưu được kết quả: không kết nối được tới đích sao lưu.

journal.cli.backup.restore.recording.failure.destination.invalid = cũng không lưu được kết quả: đích sao lưu không hợp lệ.

journal.cli.backup.restore.recording.failure.destination.publish.failed = cũng không lưu được kết quả: không lưu được nhật ký đã khôi phục vào đích.

journal.cli.backup.restore.recording.failure.full.scan.failed = cũng không lưu được kết quả: lượt quét toàn bộ nhật ký đã khôi phục không thành công.

journal.cli.backup.restore.recording.failure.insufficient.free.space = cũng không lưu được kết quả: không đủ dung lượng trống cho lần khôi phục này nên chưa thay đổi gì.

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = cũng không lưu được kết quả: không kiểm tra được các tệp đã khôi phục.

journal.cli.backup.restore.recording.failure.integrity.failed = cũng không lưu được kết quả: bản sao lưu không đạt kiểm tra tính toàn vẹn và có thể đã hỏng, nên nhật ký chưa dùng bản sao lưu này.

journal.cli.backup.restore.recording.failure.integrity.unverified = cũng không lưu được kết quả: lượt kiểm tra sau đó không xác nhận được bản sao lưu còn nguyên vẹn nên nhật ký chưa sẵn sàng để dùng.

journal.cli.backup.restore.recording.failure.invalid.key = cũng không lưu được kết quả: khóa khôi phục bạn nhập không khớp với bản sao lưu này.

journal.cli.backup.restore.recording.failure.journal.already.set.up = cũng không lưu được kết quả: nhật ký của bạn đã thiết lập xong nên không thể khôi phục đè lên. để dùng bản sao lưu, hãy tạo nhật ký mới rồi chọn khôi phục khi thiết lập ban đầu.

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = cũng không lưu được kết quả: không tìm thấy bản sao lưu nào của nhật ký.

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = cũng không lưu được kết quả: không lưu được xác nhận khôi phục.

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = cũng không lưu được kết quả: không lưu được khóa khôi phục.

journal.cli.backup.restore.recording.failure.restic.unavailable = cũng không lưu được kết quả: chương trình sao lưu { $restic_program } không có sẵn.

journal.cli.backup.restore.recording.failure.restore.failed = cũng không lưu được kết quả: quá trình khôi phục không hoàn tất.

journal.cli.backup.restore.recording.failure.restore.io.failed = cũng không lưu được kết quả: không ghi được tệp trong lúc khôi phục.

journal.cli.backup.restore.recording.failure.restore.record.failed = cũng không lưu được kết quả: không lưu được kết quả khôi phục.

journal.cli.backup.restore.recording.failure.restore.summary.missing = cũng không lưu được kết quả: đã khôi phục xong nhưng thiếu bản tóm tắt.

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = cũng không lưu được kết quả: danh sách bản sao lưu không hợp lệ.

journal.cli.backup.restore.recording.failure.snapshot.list.failed = cũng không lưu được kết quả: không lấy được danh sách bản sao lưu.

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = cũng không lưu được kết quả: không đọc được danh sách bản sao lưu.

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = cũng không lưu được kết quả: có nhiều hơn một bản sao lưu khớp nên không tự chọn được.

journal.cli.backup.restore.recording.failure.unknown.code = cũng không lưu được kết quả: đã dừng không rõ lý do ({ $code }).

journal.cli.backup.restore.unrecorded = khôi phục xong nhưng không lưu được kết quả: { $counters } ({ $reason_field }{ $restore_record }).

journal.cli.backup.resume.complete = đã tiếp tục sao lưu. lần sao lưu tiếp theo sẽ chạy theo lịch thường lệ.

journal.cli.backup.resume.not.paused = sao lưu không bị tạm dừng.

journal.cli.backup.rotation.failed = không đổi được khóa mới: thất bại.

journal.cli.backup.rotation.failure.access = không đổi được khóa mới: đích đã từ chối quyền ghi này.

journal.cli.backup.rotation.failure.auth.failed = không đổi được khóa mới: khóa sao lưu không mở được đích.

journal.cli.backup.rotation.failure.backup.setup.changed = thiết lập sao lưu của bạn đã thay đổi trước khi hoàn tất việc đổi sang khóa khôi phục mới, nên đổi khóa thêm lần nữa cũng không hoàn tất được. chạy `{ $command_show }` để lưu khóa mới và giữ lại cả khóa cũ. sau đó hãy tìm trợ giúp.

journal.cli.backup.rotation.failure.binding.invalid = không đổi được khóa mới: kết nối của nhật ký tới sao lưu được mã hóa bị từ chối.

journal.cli.backup.rotation.failure.binding.superseded = không đổi được khóa mới: một bản sao khác của nhật ký đã tiếp quản sao lưu được mã hóa.

journal.cli.backup.rotation.failure.broker.error = không đổi được khóa mới: dịch vụ sao lưu do { $company } vận hành không hoàn tất được yêu cầu.

journal.cli.backup.rotation.failure.broker.unreachable = không đổi được khóa mới: không kết nối được tới dịch vụ sao lưu do { $company } vận hành.

journal.cli.backup.rotation.failure.bucket.not.found = không đổi được khóa mới: thông tin xác thực không mở được bucket ghi trong kho sao lưu.

journal.cli.backup.rotation.failure.credentials.refused = không đổi được khóa mới: đích đã từ chối thông tin xác thực.

journal.cli.backup.rotation.failure.failed = không đổi được khóa mới: đã dừng vì lỗi.

journal.cli.backup.rotation.failure.journal.busy = một thay đổi khác trên nhật ký của bạn vẫn đang chạy. thử lại sau ít phút.

journal.cli.backup.rotation.failure.journal.path.unresolved = không đổi được khóa mới: không tìm thấy nhật ký của bạn.

journal.cli.backup.rotation.failure.locked = không đổi được khóa mới: bản sao lưu tại đích đang bị khóa, thường do một lần chạy chưa xong hoặc bị gián đoạn.

journal.cli.backup.rotation.failure.not.turned.on.in.portal = không đổi được khóa mới: sao lưu được mã hóa chưa bật trong trang quản lý dịch vụ.

journal.cli.backup.rotation.failure.pds.recovery.bound = không thay thế được khóa khôi phục vì máy chủ dữ liệu cá nhân của nhật ký phụ thuộc vào khóa đó.

journal.cli.backup.rotation.failure.rclone.unavailable = không đổi được khóa mới: chương trình { $rclone_program } không có sẵn.

journal.cli.backup.rotation.failure.recovery.key.refused = khóa khôi phục mà nhật ký đang giữ không mở được bản sao lưu này nên không thay thế khóa ở đây được. hãy tìm trợ giúp cho lỗi này.

journal.cli.backup.rotation.failure.repo.exists = không đổi được khóa mới: đã có bản sao lưu ở đó.

journal.cli.backup.rotation.failure.repo.missing = không đổi được khóa mới: không tìm thấy đích sao lưu.

journal.cli.backup.rotation.failure.repository.unsupported = không đổi được khóa mới: kho sao lưu trong cài đặt sao lưu không bắt đầu bằng { $s3_backend } hoặc { $b2_backend } cho khớp với loại nơi lưu trữ.

journal.cli.backup.rotation.failure.restic.unavailable = không đổi được khóa mới: chương trình sao lưu { $restic_program } không có sẵn.

journal.cli.backup.rotation.failure.timeout = không đổi được khóa mới: chạy quá lâu nên đã dừng.

journal.cli.backup.rotation.failure.unknown.code = không đổi được khóa mới: đã dừng không rõ lý do ({ $code }).

journal.cli.backup.rotation.failure.unreachable = không đổi được khóa mới: không kết nối được tới đích.

journal.cli.backup.rotation.key = khóa khôi phục mới (viết ra và cất giữ):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.keys.changing = việc đổi sang khóa khôi phục mới chưa hoàn tất. chạy `{ $command_show }` để lưu khóa mới và giữ lại cả khóa cũ. đổi khóa mới lần nữa để hoàn tất với cùng khóa mới đó. nếu vẫn không xong, hãy tìm trợ giúp.

journal.cli.backup.rotation.keys.replaced = chạy `{ $command_show }` và lưu khóa hiện ra. đó là khóa mở bản sao lưu của bạn lúc này.

journal.cli.backup.rotation.keys.unchanged = khóa khôi phục của bạn chưa bị thay thế. giữ nguyên khóa bạn đã lưu.

journal.cli.backup.rotation.skipped = bỏ qua đổi khóa khôi phục (chưa cấu hình sao lưu).

journal.cli.backup.run.complete = sao lưu xong (bản chụp { $snapshot }).

journal.cli.backup.run.failure.access = không sao lưu được: đích đã từ chối quyền ghi này.

journal.cli.backup.run.failure.auth.failed = không sao lưu được: khóa sao lưu không mở được đích.

journal.cli.backup.run.failure.binding.invalid = không sao lưu được: kết nối của nhật ký tới sao lưu được mã hóa bị từ chối.

journal.cli.backup.run.failure.binding.superseded = không sao lưu được: một bản sao khác của nhật ký đã tiếp quản sao lưu được mã hóa.

journal.cli.backup.run.failure.broker.error = không sao lưu được: dịch vụ sao lưu do { $company } vận hành không hoàn tất được yêu cầu.

journal.cli.backup.run.failure.broker.unreachable = không sao lưu được: không kết nối được tới dịch vụ sao lưu do { $company } vận hành.

journal.cli.backup.run.failure.bucket.not.found = không sao lưu được: thông tin xác thực không mở được bucket ghi trong kho sao lưu.

journal.cli.backup.run.failure.failed = không sao lưu được: đã dừng vì lỗi.

journal.cli.backup.run.failure.journal.path.unresolved = không sao lưu được: không tìm thấy nhật ký của bạn.

journal.cli.backup.run.failure.locked = không sao lưu được: bản sao lưu tại đích đang bị khóa, thường do một lần chạy chưa xong hoặc bị gián đoạn.

journal.cli.backup.run.failure.not.turned.on.in.portal = không sao lưu được: sao lưu được mã hóa chưa bật trong trang quản lý dịch vụ.

journal.cli.backup.run.failure.rclone.unavailable = không sao lưu được: chương trình { $rclone_program } không có sẵn.

journal.cli.backup.run.failure.repo.exists = không sao lưu được: đã có bản sao lưu ở đó.

journal.cli.backup.run.failure.repo.missing = không sao lưu được: không tìm thấy đích sao lưu.

journal.cli.backup.run.failure.repository.unsupported = không sao lưu được: kho sao lưu trong cài đặt sao lưu không bắt đầu bằng { $s3_backend } hoặc { $b2_backend } cho khớp với loại nơi lưu trữ.

journal.cli.backup.run.failure.restic.unavailable = không sao lưu được: chương trình sao lưu { $restic_program } không có sẵn.

journal.cli.backup.run.failure.timeout = không sao lưu được: chạy quá lâu nên đã dừng.

journal.cli.backup.run.failure.unknown.code = không sao lưu được: đã dừng không rõ lý do ({ $code }).

journal.cli.backup.run.failure.unreachable = không sao lưu được: không kết nối được tới đích.

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
   *[other] sao lưu được một phần (bản chụp { $snapshot }). không đọc được { $count } tệp nên không đưa vào bản chụp. sau khi sửa xong, chạy lại `{ $command }`.
}

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
   *[other] sao lưu được một phần (bản chụp { $snapshot }). không đọc được { $count } tệp nên không đưa vào bản chụp. lỗi đầu tiên: { $reason }. sau khi sửa xong, chạy lại `{ $command }`.
}

journal.cli.backup.run.partial.snapshot.unmeasured = sao lưu được một phần (bản chụp { $snapshot }). không đọc được một số tệp nên không đưa vào bản chụp. sau khi sửa xong, chạy lại `{ $command_run }`.

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
   *[other] sao lưu được một phần. không đọc được { $count } tệp nên không đưa vào bản chụp, và không xác nhận được bản chụp. sau khi sửa xong, chạy lại `{ $command }`.
}

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
   *[other] sao lưu được một phần. không đọc được { $count } tệp nên không đưa vào bản chụp, và không xác nhận được bản chụp. lỗi đầu tiên: { $reason }. sau khi sửa xong, chạy lại `{ $command }`.
}

journal.cli.backup.run.partial.unconfirmed.unmeasured = sao lưu được một phần. không đọc được một số tệp nên không đưa vào bản chụp, và không xác nhận được bản chụp. sau khi sửa xong, chạy lại `{ $command_run }`.

journal.cli.backup.run.skipped = bỏ qua sao lưu (chưa bật hoặc chưa cấu hình).

journal.cli.backup.run.taken.over = không sao lưu được: một bản sao khác của nhật ký đã tiếp quản sao lưu được mã hóa nên tính năng này đang tắt ở đây.

journal.cli.backup.skipped.turning.off = bản sao lưu đang được tắt và xóa nên lệnh này chưa chạy.

journal.cli.backup.step.check.storage = nếu nơi lưu trữ hoặc thông tin xác thực đã đổi, chọn "đổi nơi lưu trữ" trong nhật ký của bạn. với vấn đề khác, hãy tìm trợ giúp.

journal.cli.backup.step.find.storage = kiểm tra bucket và thư mục vẫn còn ở đó. nếu đã di chuyển, chọn "đổi nơi lưu trữ" trong nhật ký của bạn. nếu đã mất, hãy tìm trợ giúp trước khi thiết lập nơi mới.

journal.cli.backup.step.guide = khi sao lưu không chạy được: { $guide_link }

journal.cli.backup.step.if.this.stays = nếu lỗi vẫn còn, hãy tìm trợ giúp.

journal.cli.backup.step.link.again = nếu đây là bản sao cũ của nhật ký, dừng bản đó và đừng kết nối. nếu không, mở sao lưu trong nhật ký và chọn "thiết lập sao lưu" để kết nối lại. nếu sol pbc không còn giữ bản sao lưu cũ, thao tác này sẽ tạo bản mới. nếu kết nối vẫn bị từ chối, hãy nhờ trợ giúp.

journal.cli.backup.step.support = tìm trợ giúp: { $support_link }

journal.cli.backup.step.try.by.hand = chạy `{ $command_run }` để thử lại. nếu còn lặp lại, hãy tìm trợ giúp.

journal.cli.backup.step.turn.on.in.portal.then.try = bật ở đó, rồi chọn "sao lưu ngay" trong nhật ký của bạn. 30 ngày sau khi sao lưu được mã hóa dừng, sol pbc xóa bản sao lưu đang giữ.

journal.cli.backup.teardown.already.off = sao lưu đã tắt rồi nên không có gì để tắt.

journal.cli.backup.teardown.backup.only.held = bản sao lưu đang giữ bản duy nhất của một số tệp phương tiện nên chưa thay đổi gì. hãy khôi phục hết từ trang sao lưu trước, rồi thử lại.

journal.cli.backup.teardown.confirm = từ chối tắt và xóa bản sao lưu khi thiếu { $yes_flag }. thao tác này sẽ quên toàn bộ bản chụp.

journal.cli.backup.teardown.prelaunch.held = tính năng tắt và xóa bản sao lưu chưa có sẵn ở đây. chưa thay đổi gì.

journal.cli.backup.teardown.question.command = để tắt bản sao lưu và xóa toàn bộ phần này luôn, chạy: { $command }

journal.cli.backup.usage.destination = { $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: lỗi: thiếu các đối số bắt buộc: { $required }

journal.cli.backup.usage.missing.offload = { $command }: lỗi: thiếu các đối số bắt buộc: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: lỗi: thiếu các đối số bắt buộc: { $required }

journal.cli.backup.usage.missing.root = { $command }: lỗi: thiếu các đối số bắt buộc: { $required }

journal.cli.backup.usage.offload = { $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.backup.usage.root = { $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.brain.arguments.invalid = { $command }: lỗi: đối số không hợp lệ

journal.cli.brain.busy = suy nghĩ đang bận: một lượt kiểm tra đang chạy rồi

journal.cli.brain.check.config = không kiểm tra được suy nghĩ: không đọc được cấu hình nhật ký: { $detail }

journal.cli.brain.check.failure = không kiểm tra được suy nghĩ: { $detail }

journal.cli.brain.check.fingerprint.options = mã nhận diện đang hoạt động dự kiến và trạng thái vắng mặt dự kiến không thể dùng cùng nhau

journal.cli.brain.check.key.missing = nhà cung cấp cần khóa, và nhật ký của bạn không xác nhận được là đã lưu kết quả.

journal.cli.brain.check.key.rejected = nhà cung cấp đã từ chối khóa này, và nhật ký của bạn không xác nhận được là đã lưu kết quả.

journal.cli.brain.check.open.directory = không mở được thư mục con dạng phẳng cho { $path }: { $reason }

journal.cli.brain.check.random = không tạo được byte ngẫu nhiên an toàn

journal.cli.brain.heading.blocked = suy nghĩ bị chặn: { $reason }

journal.cli.brain.heading.blocked.component = suy nghĩ bị chặn: { $reason } ({ $component })

journal.cli.brain.heading.checking = đang kiểm tra suy nghĩ: { $reason }

journal.cli.brain.heading.checking.component = đang kiểm tra suy nghĩ: { $reason } ({ $component })

journal.cli.brain.heading.other = suy nghĩ ({ $state }): { $reason }

journal.cli.brain.heading.other.component = suy nghĩ ({ $state }): { $reason } ({ $component })

journal.cli.brain.heading.unhealthy = suy nghĩ không hoạt động: { $reason }

journal.cli.brain.heading.unhealthy.component = suy nghĩ không hoạt động: { $reason } ({ $component })

journal.cli.brain.heading.unknown = suy nghĩ không rõ trạng thái: { $reason }

journal.cli.brain.heading.unknown.component = suy nghĩ không rõ trạng thái: { $reason } ({ $component })

journal.cli.brain.help.refresh = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }hiển thị trợ giúp này rồi thoát{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }xuất { $json_format } thay vì dạng văn bản thường{ $line_break }{ $syntax_continuation_7 }{ $line_break }{ $syntax_continuation_8 }{ $line_break }{ $syntax_continuation_9 }

journal.cli.brain.help.renew = cách dùng: { $syntax }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }hiển thị trợ giúp này rồi thoát

journal.cli.brain.help.root = cách dùng: { $syntax }{ $line_break }{ $line_break }công cụ dòng lệnh xem trạng thái bộ não đang hoạt động và làm mới có giới hạn.{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $status }hiển thị trạng thái bộ não đang hoạt động{ $line_break }    { $refresh }chạy một lượt kiểm tra có giới hạn cho bộ não đang hoạt động{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_10 }hiển thị trợ giúp này rồi thoát

journal.cli.brain.help.status = cách dùng: { $syntax }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }hiển thị trợ giúp này rồi thoát{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }xuất { $json_format } thay vì dạng văn bản thường

journal.cli.brain.hold.capacity = không còn chỗ cho tạm giữ thông tin xác thực

journal.cli.brain.hold.invalid.provider = nhà cung cấp không được hỗ trợ cho tạm giữ thông tin xác thực

journal.cli.brain.hold.root.changed = thư mục gốc được chấp nhận của nhật ký đã thay đổi

journal.cli.brain.hold.superseded = lượt kiểm tra hợp lệ thông tin xác thực đã bị thay thế

journal.cli.brain.hold.unavailable = trạng thái tạm giữ thông tin xác thực không có sẵn

journal.cli.brain.ready.byo = suy nghĩ sẵn sàng: mô hình của riêng bạn

journal.cli.brain.ready.byo.checked = suy nghĩ sẵn sàng: mô hình của riêng bạn, đã kiểm tra { $age } trước

journal.cli.brain.ready.byo.model = suy nghĩ sẵn sàng: mô hình của riêng bạn { $model }

journal.cli.brain.ready.byo.model.checked = suy nghĩ sẵn sàng: mô hình của riêng bạn { $model }, đã kiểm tra { $age } trước

journal.cli.brain.ready.local = suy nghĩ sẵn sàng: suy nghĩ trên máy

journal.cli.brain.ready.local.checked = suy nghĩ sẵn sàng: suy nghĩ trên máy, đã kiểm tra { $age } trước

journal.cli.brain.ready.local.model = suy nghĩ sẵn sàng: suy nghĩ trên máy { $model }

journal.cli.brain.ready.local.model.checked = suy nghĩ sẵn sàng: suy nghĩ trên máy { $model }, đã kiểm tra { $age } trước

journal.cli.brain.ready.other = suy nghĩ sẵn sàng: { $lane }

journal.cli.brain.ready.other.checked = suy nghĩ sẵn sàng: { $lane }, đã kiểm tra { $age } trước

journal.cli.brain.ready.other.model = suy nghĩ sẵn sàng: { $lane } { $model }

journal.cli.brain.ready.other.model.checked = suy nghĩ sẵn sàng: { $lane } { $model }, đã kiểm tra { $age } trước

journal.cli.brain.ready.spp = suy nghĩ sẵn sàng: xử lý bảo mật

journal.cli.brain.ready.spp.checked = suy nghĩ sẵn sàng: xử lý bảo mật, đã kiểm tra mức sẵn sàng { $age } trước

journal.cli.brain.ready.spp.model = suy nghĩ sẵn sàng: xử lý bảo mật { $model }

journal.cli.brain.ready.spp.model.checked = suy nghĩ sẵn sàng: xử lý bảo mật { $model }, đã kiểm tra mức sẵn sàng { $age } trước

journal.cli.brain.ready.unknown = suy nghĩ sẵn sàng: không rõ

journal.cli.brain.ready.unknown.checked = suy nghĩ sẵn sàng: không rõ, đã kiểm tra { $age } trước

journal.cli.brain.ready.unknown.model = suy nghĩ sẵn sàng: không rõ { $model }

journal.cli.brain.ready.unknown.model.checked = suy nghĩ sẵn sàng: không rõ { $model }, đã kiểm tra { $age } trước

journal.cli.brain.settlement.fingerprint.changed = khóa mã nhận diện được bảo vệ đã thay đổi sau khi kiểm tra hợp lệ

journal.cli.brain.settlement.publication.changed = kết quả kiểm tra hợp lệ thông tin xác thực đã thay đổi sau khi đặt vào vị trí

journal.cli.brain.settlement.root.changed = đường dẫn được chấp nhận của nhật ký đã thay đổi

journal.cli.brain.settlement.selection.changed = lựa chọn thông tin xác thực đã thay đổi khi làm mới

journal.cli.brain.settlement.unconfirmed = chưa xác nhận được việc đặt kết quả kiểm tra hợp lệ thông tin xác thực vào vị trí

journal.cli.brain.settlement.validation.changed = kết quả kiểm tra hợp lệ thông tin xác thực đã thay đổi sau khi làm mới

journal.cli.brain.usage = cách dùng: { $syntax }

journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker = trạng thái tổng hợp đang kiểm tra cần có tệp đánh dấu đang kiểm tra tương ứng

journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence = lý do đang kiểm tra không phải bằng chứng hợp lệ cho thành phần

journal.cli.brain.validation.component.status.does.not.match.reason.aggregate = trạng thái thành phần không khớp với trạng thái tổng hợp của lý do

journal.cli.brain.validation.detail = { $field }: { $reason }

journal.cli.brain.validation.diagnostic.enum.value.not.allowed = không cho phép giá trị enum chẩn đoán này

journal.cli.brain.validation.diagnostic.key.not.allowed = không cho phép khóa chẩn đoán này

journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string = giá trị chẩn đoán phải là chuỗi enum

journal.cli.brain.validation.does.not.match.aggregate.state = không khớp với { $token_aggregate_state }

journal.cli.brain.validation.expected.sha256.hex.string = cần chuỗi hex { $token_sha_256 }

journal.cli.brain.validation.is.required.when.status.is.ok = bắt buộc khi trạng thái là ok

journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause = thiếu bằng chứng áp dụng cho luồng khi không có nguyên nhân ưu tiên cao hơn

journal.cli.brain.validation.must.be.a.non.negative.integer = phải là số nguyên không âm

journal.cli.brain.validation.must.be.a.sha256.hex.digest = phải là mã băm hex { $token_sha_256 }

journal.cli.brain.validation.must.be.a.string = phải là chuỗi

journal.cli.brain.validation.must.be.a.string.or.null = phải là chuỗi hoặc null

journal.cli.brain.validation.must.be.an.integer = phải là số nguyên

journal.cli.brain.validation.must.be.an.iso8601.timestamp = phải là dấu thời gian { $token_iso_8601 }

journal.cli.brain.validation.must.be.an.object = phải là đối tượng

journal.cli.brain.validation.must.be.evidence.recordable = phải ghi nhận được làm bằng chứng

journal.cli.brain.validation.must.be.non.empty = không được để trống

journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready = phải là null khi { $token_aggregate_state } là ready

journal.cli.brain.validation.must.be.provider.key.invalid = phải là { $token_provider_key_invalid }

journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready = phải được đặt khi { $token_aggregate_state } khác ready

journal.cli.brain.validation.non.ok.evidence.requires.reason = bằng chứng khác ok cần có lý do

journal.cli.brain.validation.not.attempted.is.only.valid.for.generate = { $token_not_attempted } chỉ hợp lệ cho generate

journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason = lý do { $token_not_attempted } phải lặp lại lý do của điều kiện tiên quyết gây ra nó

journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite = { $token_not_attempted } cần một điều kiện tiên quyết khác ok

journal.cli.brain.validation.ok.evidence.requires.null.reason = bằng chứng ok cần lý do là null

journal.cli.brain.validation.prerequisite.renewal.requires.ok.or.declared.failure = việc gia hạn điều kiện tiên quyết cần kết quả ok hoặc lỗi đã khai báo

journal.cli.brain.validation.reason.not.allowed.for.evidence.component = không cho phép lý do này cho thành phần bằng chứng

journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence = giá trị tổng hợp/lý do trong bản ghi không khớp với bằng chứng

journal.cli.brain.validation.unknown.field = trường không rõ

journal.cli.brain.validation.unknown.top.level.field = trường cấp cao nhất không rõ

journal.cli.brain.validation.unknown.value = giá trị không rõ

journal.cli.brain.validation.unsupported.binding.version = phiên bản liên kết không được hỗ trợ

journal.cli.brain.validation.unsupported.schema.version = phiên bản lược đồ không được hỗ trợ

journal.cli.brain.writer.active.brain.fingerprint.is.unavailable = mã nhận diện bộ não đang hoạt động không có sẵn

journal.cli.brain.writer.brain.abandon.reason.is.not.recordable.evidence = lý do bỏ lượt bộ não không ghi nhận được làm bằng chứng

journal.cli.brain.writer.brain.fingerprint.changed = mã nhận diện bộ não đã thay đổi

journal.cli.brain.writer.brain.fingerprint.key.is.unavailable = khóa mã nhận diện bộ não không có sẵn

journal.cli.brain.writer.brain.lane.changed = luồng bộ não đã thay đổi

journal.cli.brain.writer.brain.prerequisite.evidence.is.unsafe = bằng chứng điều kiện tiên quyết của bộ não không an toàn

journal.cli.brain.writer.brain.record.changed.during.inspection = bản ghi bộ não đã thay đổi khi đang kiểm tra

journal.cli.brain.writer.brain.refresh.checking.marker.is.absent = thiếu tệp đánh dấu đang kiểm tra khi làm mới bộ não

journal.cli.brain.writer.brain.refresh.permit.expired = giấy phép làm mới bộ não đã hết hạn

journal.cli.brain.writer.brain.refresh.record.revision.changed = bản sửa đổi của bản ghi làm mới bộ não đã thay đổi

journal.cli.brain.writer.brain.refresh.revision.changed = bản sửa đổi khi làm mới bộ não đã thay đổi

journal.cli.brain.writer.brain.refresh.run.id.changed = mã lần chạy làm mới bộ não đã thay đổi

journal.cli.brain.writer.brain.runtime.failure.marker.changed = tệp đánh dấu lỗi môi trường chạy bộ não đã thay đổi

journal.cli.brain.writer.configuration.rejection.changed.after.publication = lần từ chối cấu hình đã thay đổi sau khi đặt vào vị trí

journal.cli.brain.writer.credential.authority.changed.during.inspection = nơi quản lý thông tin xác thực đã thay đổi khi đang kiểm tra

journal.cli.brain.writer.credential.authority.changed.during.observation = nơi quản lý thông tin xác thực đã thay đổi khi đang ghi nhận

journal.cli.brain.writer.credential.authority.is.not.an.object = nơi quản lý thông tin xác thực không phải đối tượng

journal.cli.brain.writer.credential.authority.is.unreadable = không đọc được nơi quản lý thông tin xác thực

journal.cli.brain.writer.credential.binding.authority.could.not.be.read.error = không đọc được nơi quản lý liên kết thông tin xác thực: { $error }

journal.cli.brain.writer.credential.hold.authority.changed = nơi quản lý tạm giữ thông tin xác thực đã thay đổi

journal.cli.brain.writer.credential.hold.authority.is.not.an.object = nơi quản lý tạm giữ thông tin xác thực không phải đối tượng

journal.cli.brain.writer.credential.hold.authority.is.unreadable.error = không đọc được nơi quản lý tạm giữ thông tin xác thực: { $error }

journal.cli.brain.writer.credential.observation.authority.is.not.an.object = nơi quản lý ghi nhận thông tin xác thực không phải đối tượng

journal.cli.brain.writer.credential.observation.authority.is.unreadable = không đọc được nơi quản lý ghi nhận thông tin xác thực

journal.cli.brain.writer.credential.observation.changed.during.refresh = ghi nhận thông tin xác thực đã thay đổi khi làm mới

journal.cli.brain.writer.credential.observation.changed.during.work = ghi nhận thông tin xác thực đã thay đổi khi đang xử lý

journal.cli.brain.writer.credential.observation.identity.is.invalid = danh tính ghi nhận thông tin xác thực không hợp lệ

journal.cli.brain.writer.credential.observation.lacks.original.binding = ghi nhận thông tin xác thực thiếu liên kết gốc

journal.cli.brain.writer.credential.observations.are.not.an.object = các ghi nhận thông tin xác thực không phải đối tượng

journal.cli.brain.writer.credential.process.state.changed.during.inspection = trạng thái tiến trình thông tin xác thực đã thay đổi khi đang kiểm tra

journal.cli.brain.writer.credential.publication.reservation.is.absent = thiếu phần giữ chỗ để đặt thông tin xác thực vào vị trí

journal.cli.brain.writer.credential.rejection.changed.after.publication = lần từ chối thông tin xác thực đã thay đổi sau khi đặt vào vị trí

journal.cli.brain.writer.credential.rejection.changed.during.refresh = lần từ chối thông tin xác thực đã thay đổi khi làm mới

journal.cli.brain.writer.credential.rejection.changed.during.validation = lần từ chối thông tin xác thực đã thay đổi khi kiểm tra hợp lệ

journal.cli.brain.writer.field.must.be.an.object = { $field } phải là đối tượng

journal.cli.brain.writer.protected.fingerprint.key.changed.after.rejection = khóa mã nhận diện được bảo vệ đã thay đổi sau lần từ chối

journal.cli.brain.writer.protected.fingerprint.key.changed.during.admission = khóa mã nhận diện được bảo vệ đã thay đổi trong lúc xét chấp nhận

journal.cli.brain.writer.protected.fingerprint.key.changed.during.inspection = khóa mã nhận diện được bảo vệ đã thay đổi khi đang kiểm tra

journal.cli.brain.writer.protected.fingerprint.key.changed.during.validation = khóa mã nhận diện được bảo vệ đã thay đổi khi kiểm tra hợp lệ

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.a.credential.binding.exists = thiếu khóa mã nhận diện được bảo vệ khi vẫn còn liên kết thông tin xác thực

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.credential.authority.exists = thiếu khóa mã nhận diện được bảo vệ khi vẫn còn nơi quản lý thông tin xác thực

journal.cli.brain.writer.protected.fingerprint.key.is.unavailable = khóa mã nhận diện được bảo vệ không có sẵn

journal.cli.brain.writer.reason.is.not.recordable.evidence = lý do không ghi nhận được làm bằng chứng

journal.cli.brain.writer.rejected.refresh.receipt.does.not.match.its.probe = xác nhận làm mới bị từ chối không khớp với lần kiểm tra thử tương ứng

journal.cli.brain.writer.rejection.receipt.root.provider.changed = thư mục gốc/nhà cung cấp trong xác nhận từ chối đã thay đổi

journal.cli.brain.writer.settled.credential.observation.changed.during.work = ghi nhận thông tin xác thực đã chốt đã thay đổi khi đang xử lý

journal.cli.brain.writer.validation.result.does.not.match.its.credential = kết quả kiểm tra hợp lệ không khớp với thông tin xác thực tương ứng

journal.cli.brain.writer.validation.result.is.not.an.object = kết quả kiểm tra hợp lệ không phải đối tượng

journal.cli.offload.guidance.changed.retry = việc chuyển sang bản sao lưu đã dừng vì nhật ký thay đổi khi đang chạy. chưa gỡ gì khỏi máy tính này. hãy chạy lại.

journal.cli.offload.guidance.changed.review = việc chuyển sang bản sao lưu đã dừng vì nhật ký thay đổi khi đang chạy. chưa gỡ gì khỏi máy tính này. hãy tìm trợ giúp cho lỗi này.

journal.cli.offload.guidance.clock = không xác nhận được đồng hồ thao tác.

journal.cli.offload.guidance.journal = không xác nhận được thư mục của nhật ký nên việc chuyển sang bản sao lưu đã dừng. hãy chạy lại, nếu vẫn dừng thì tìm trợ giúp.

journal.cli.offload.guidance.platform = không hỗ trợ chạy chuyển sang bản sao lưu trên nền tảng này.

journal.cli.offload.guidance.start = việc chuyển sang bản sao lưu đã không bắt đầu.

journal.cli.offload.guidance.tool = dùng lệnh { $solstone } đã cài, cùng công cụ sao lưu đi kèm lệnh đó.

journal.cli.offload.guidance.unfinished = việc chuyển sang bản sao lưu đã dừng trước khi hoàn tất. nhật ký sẽ không gỡ bản gốc cho đến khi kiểm tra xong bản sao trong bản sao lưu. hãy chạy lại, nếu vẫn dừng thì tìm trợ giúp.

journal.cli.offload.stopped.archive.activity.busy = đã dừng chuyển sang bản sao lưu: một thao tác sao lưu hoặc khôi phục khác đang chạy.

journal.cli.offload.stopped.archive.activity.unavailable = đã dừng chuyển sang bản sao lưu: không chuẩn bị được tác vụ sao lưu hoặc khôi phục.

journal.cli.offload.stopped.archive.cancelled = đã dừng chuyển sang bản sao lưu: thao tác lưu trữ đã bị hủy.

journal.cli.offload.stopped.archive.clock.changed = đã dừng chuyển sang bản sao lưu: đồng hồ lưu trữ bị lùi.

journal.cli.offload.stopped.archive.configuration.changed = đã dừng chuyển sang bản sao lưu: cấu hình lưu trữ đã thay đổi.

journal.cli.offload.stopped.archive.configuration.unavailable = đã dừng chuyển sang bản sao lưu: không đọc được cấu hình lưu trữ.

journal.cli.offload.stopped.archive.credentials.expired = đã dừng chuyển sang bản sao lưu: thông tin xác thực lưu trữ đã hết hạn.

journal.cli.offload.stopped.archive.deadline.exceeded = đã dừng chuyển sang bản sao lưu: đã hết thời hạn thao tác lưu trữ.

journal.cli.offload.stopped.archive.invalid.credential.expiry = đã dừng chuyển sang bản sao lưu: hạn dùng thông tin xác thực lưu trữ không hợp lệ.

journal.cli.offload.stopped.archive.invalid.selection = đã dừng chuyển sang bản sao lưu: nguồn lưu trữ phải là danh sách không rỗng gồm các đường dẫn tuyệt đối.

journal.cli.offload.stopped.archive.journal.identity.changed = đã dừng chuyển sang bản sao lưu: không xác nhận được nhật ký của bạn.

journal.cli.offload.stopped.archive.not.configured = đã dừng chuyển sang bản sao lưu: chưa cấu hình sao lưu kho lưu trữ.

journal.cli.offload.stopped.archive.repository.identity.changed = đã dừng chuyển sang bản sao lưu: bản sao lưu không còn khớp.

journal.cli.offload.stopped.archive.repository.identity.invalid = đã dừng chuyển sang bản sao lưu: không xác định được bản sao lưu.

journal.cli.offload.stopped.archive.snapshot.identity.invalid = đã dừng chuyển sang bản sao lưu: bản lưu trữ không trả về mã định danh bản chụp đầy đủ.

journal.cli.offload.stopped.archive.source.unavailable = đã dừng chuyển sang bản sao lưu: không xác nhận được các tệp lưu trữ đã chuẩn bị.

journal.cli.offload.stopped.archive.tool.unavailable = đã dừng chuyển sang bản sao lưu: công cụ lưu trữ không có sẵn.

journal.cli.offload.stopped.archive.unresolved.activity = đã dừng chuyển sang bản sao lưu: nhật ký của bạn vẫn còn tác vụ sao lưu hoặc khôi phục chưa xong.

journal.cli.offload.stopped.binding.invalid = đã dừng chuyển sang bản sao lưu: kết nối của nhật ký tới sao lưu được mã hóa bị từ chối.

journal.cli.offload.stopped.binding.superseded = đã dừng chuyển sang bản sao lưu: một bản sao khác của nhật ký đã tiếp quản sao lưu được mã hóa.

journal.cli.offload.stopped.broker.error = đã dừng chuyển sang bản sao lưu: dịch vụ sao lưu do { $company } vận hành không hoàn tất được yêu cầu.

journal.cli.offload.stopped.broker.unreachable = đã dừng chuyển sang bản sao lưu: không kết nối được tới dịch vụ sao lưu do { $company } vận hành.

journal.cli.offload.stopped.creation = đã dừng chuyển sang bản sao lưu: không tạo xong các đề xuất.

journal.cli.offload.stopped.hosted.entitlement.inactive.v2 = đã dừng chuyển sang bản sao lưu: sao lưu được mã hóa chưa bật trong trang quản lý dịch vụ.

journal.cli.offload.stopped.inputs.io = đã dừng chuyển sang bản sao lưu: không mở hoặc đọc được một tệp trong nhật ký của bạn.

journal.cli.offload.stopped.inputs.space = đã dừng chuyển sang bản sao lưu: không đủ dung lượng trống trên máy tính này ({ $available } trống, cần { $required }).

journal.cli.offload.stopped.native.start = đã dừng chuyển sang bản sao lưu: khởi chạy lưu trữ bị từ chối (trạng thái { $status }).

journal.cli.offload.stopped.plan.incomplete = đã dừng chuyển sang bản sao lưu: không chuẩn bị xong các đề xuất.

journal.cli.offload.stopped.planning = đã dừng chuyển sang bản sao lưu: không chuẩn bị được các đề xuất.

journal.cli.offload.stopped.readback = đã dừng chuyển sang bản sao lưu: không đọc lại được bản sao từ bản sao lưu của bạn.

journal.cli.offload.stopped.readback.credentials.unavailable = đã dừng chuyển sang bản sao lưu: thông tin xác thực đọc bản lưu trữ không có sẵn.

journal.cli.offload.stopped.readback.incomplete.discovery = đã dừng chuyển sang bản sao lưu: lượt duyệt bản lưu trữ chưa kiểm đếm đủ mọi nút.

journal.cli.offload.stopped.readback.invalid.selection = đã dừng chuyển sang bản sao lưu: tệp lưu trữ đã chọn không hợp lệ.

journal.cli.offload.stopped.readback.native.failure = đã dừng chuyển sang bản sao lưu: không chuẩn bị được tệp lưu trữ.

journal.cli.offload.stopped.readback.not.configured = đã dừng chuyển sang bản sao lưu: chưa cấu hình đọc tệp lưu trữ.

journal.cli.offload.stopped.readback.snapshot.node.unavailable = đã dừng chuyển sang bản sao lưu: không xác nhận được tệp lưu trữ.

journal.cli.offload.stopped.readback.target.root.changed = đã dừng chuyển sang bản sao lưu: không chuẩn bị được tệp trong nhật ký của bạn.

journal.cli.offload.stopped.readback.tool.changed = đã dừng chuyển sang bản sao lưu: công cụ lưu trữ đã cài bị thay đổi; hãy thử lại.

journal.cli.offload.stopped.readback.tool.failed = đã dừng chuyển sang bản sao lưu: lệnh đọc bản lưu trữ không thành công.

journal.cli.offload.stopped.readback.tool.unavailable = đã dừng chuyển sang bản sao lưu: công cụ lưu trữ đã cài không có sẵn.

journal.cli.offload.stopped.readback.unsupported = đã dừng chuyển sang bản sao lưu: không hỗ trợ đọc tệp lưu trữ trên nền tảng này.

journal.cli.offload.stopped.readback.unsupported.backend = đã dừng chuyển sang bản sao lưu: đích sao lưu này không hỗ trợ đọc tệp lưu trữ.

journal.cli.offload.stopped.readback.unsupported.tool.version = đã dừng chuyển sang bản sao lưu: phiên bản công cụ lưu trữ đã cài không được hỗ trợ.

journal.cli.offload.stopped.record = đã dừng chuyển sang bản sao lưu: không lưu được bản ghi chuyển sang bản sao lưu.

journal.cli.offload.stopped.selection = đã dừng chuyển sang bản sao lưu: không xác nhận được các bản ghi âm và bản ghi màn hình đã chọn.

journal.cli.offload.stopped.temporary.copy = đã dừng chuyển sang bản sao lưu: không tạo được bản sao tạm.

journal.cli.offload.stopped.unfinished.work = đã dừng chuyển sang bản sao lưu: nhật ký của bạn vẫn còn việc chưa xong.

journal.cli.retention.proposal.eligible = điều kiện theo chính sách: Eligible { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.proposal.forever = điều kiện theo chính sách: KeptForever

journal.cli.retention.proposal.no.anchor = điều kiện theo chính sách: AnchorMissing { $open_brace } anchor: { $anchor } { $close_brace }

journal.cli.retention.proposal.unrecorded = lệnh gỡ không thành công trước khi lưu đề xuất

journal.cli.retention.proposal.young = điều kiện theo chính sách: TooYoung { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.recovery.activity.binding = không kiểm tra được nhật ký của bạn nên lệnh xóa đã dừng

journal.cli.retention.recovery.activity.busy = nhật ký của bạn đang bận với một tác vụ khác

journal.cli.retention.recovery.activity.hold = một thao tác khác trên nhật ký cần bạn xem trước khi tiếp tục gỡ

journal.cli.retention.recovery.activity.reserved = vị trí này được giữ riêng cho một thao tác của nhật ký nên không thể gỡ

journal.cli.retention.recovery.path.directory = có một thư mục ở chỗ lẽ ra là bản ghi âm hoặc bản ghi màn hình

journal.cli.retention.recovery.path.invalid = vị trí này không trỏ tới một tệp bên trong nhật ký của bạn

journal.cli.retention.recovery.path.outside = mục này nằm ngoài nhật ký của bạn nên đã để nguyên

journal.cli.retention.recovery.path.permission = không đọc hoặc gỡ được tệp, thường do lỗi quyền truy cập

journal.cli.retention.recovery.path.unavailable = không gỡ được tệp; nhật ký của bạn được giữ nguyên

journal.cli.retention.recovery.record.prepare = không chuẩn bị được bản ghi về lần gỡ này

journal.cli.retention.recovery.record.write = không lưu được bản ghi về lần gỡ này

journal.cli.retention.recovery.segment.busy = một tiến trình khác đang xử lý đoạn này

journal.cli.retention.recovery.segment.gone = đoạn này đã được gỡ rồi

journal.cli.retention.recovery.segment.live.occupied = có dữ liệu mới được ghi vào chỗ cũ của đoạn này, nên đã để riêng thay vì ghi đè

journal.cli.retention.recovery.segment.missing = không có đoạn đó trong nhật ký của bạn

journal.cli.retention.recovery.segment.staged = đoạn này đang gỡ dở và đã để riêng; đoạn này sẽ không hiện cùng các đoạn khác cho đến khi hoàn tất

journal.cli.retention.recovery.segment.unconfirmed = không xác nhận được đã gỡ hẳn mục này nên chưa báo là đã gỡ

journal.cli.retention.recovery.segment.unfinished = một lần gỡ đoạn này trước đó chưa xong; cần xem lại trước khi thử lại

journal.cli.retention.removal.uncertain = không hoàn tất hoặc xác nhận được việc xóa. cần khôi phục.

journal.cli.segment.argument.missing = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: thiếu các đối số bắt buộc: { $input }

journal.cli.segment.argument.unknown = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.segment.check.backward = chuỗi ngược

journal.cli.segment.check.chain.no.day = { $prev_segment_key } được đặt mà thiếu { $prev_day_key }

journal.cli.segment.check.chain.no.successor = không thấy đoạn tiếp theo, không phải cuối luồng dữ liệu

journal.cli.segment.check.chain.previous = đã thấy đoạn trước đó

journal.cli.segment.check.chain.start = không có đoạn trước đó

journal.cli.segment.check.chain.tail = cuối luồng dữ liệu

journal.cli.segment.check.content.empty = không có { $audio_file }, { $screen_file } hay { $browser_files }

journal.cli.segment.check.content.present = có tệp nội dung

journal.cli.segment.check.directory.absent = thiếu thư mục đoạn

journal.cli.segment.check.directory.exists = thư mục có tồn tại

journal.cli.segment.check.directory.missing = thiếu thư mục

journal.cli.segment.check.forward = chuỗi xuôi

journal.cli.segment.check.index = có mặt trong chỉ mục

journal.cli.segment.check.index.absent = chỉ mục nhật ký không có sẵn

journal.cli.segment.check.index.error = lỗi chỉ mục nhật ký: { $error } (chạy: { $index_command })

journal.cli.segment.check.index.missing = đoạn chưa được lập chỉ mục

journal.cli.segment.check.index.present = đoạn đã lập chỉ mục

journal.cli.segment.check.marker.exists = { $stream_file } có tồn tại

journal.cli.segment.check.marker.invalid = { $stream_file } sai định dạng { $json_format }

journal.cli.segment.check.marker.missing = thiếu { $stream_file }

journal.cli.segment.check.marker.no.stream = { $stream_file } thiếu trường stream

journal.cli.segment.check.marker.valid = { $stream_file } hợp lệ

journal.cli.segment.check.next = đoạn tiếp theo { $path }

journal.cli.segment.check.previous.missing = thiếu đoạn trước đó { $path }

journal.cli.segment.day.empty = không tìm thấy đoạn nào cho { $day }

journal.cli.segment.guard.activity = một thao tác khác trên nhật ký cần bạn xem trước khi tiếp tục thay đổi này

journal.cli.segment.guard.binding = không kiểm tra được nhật ký nên tạm hoãn thay đổi này

journal.cli.segment.guard.reserved = vị trí này được giữ riêng cho một thao tác của nhật ký nên không thể thay đổi

journal.cli.segment.help.inspect = cách dùng: { $syntax }{ $break }{ $break }đối số theo vị trí:{ $break }{ $option_3 }đường dẫn đoạn: { $example_path } (ví dụ{ $break }{ $syntax_line_4 }{ $break }{ $break }tùy chọn:{ $break }{ $option_7 }hiển thị trợ giúp này rồi thoát{ $break }{ $option_8 }xuất dạng { $json_format }

journal.cli.segment.help.list = cách dùng: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $break }đối số theo vị trí:{ $break }{ $option_5 }ngày theo định dạng { $day_format }{ $break }{ $break }tùy chọn:{ $break }{ $option_8 }hiển thị trợ giúp này rồi thoát{ $break }{ $option_9 }lọc theo một luồng dữ liệu cụ thể{ $break }{ $option_10 }xuất dạng { $json_format }

journal.cli.segment.help.move = cách dùng: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $syntax_line_3 }{ $break }{ $break }đối số theo vị trí:{ $break }{ $option_6 }đường dẫn đoạn: { $example_path } (ví dụ{ $break }{ $syntax_line_7 }{ $break }{ $break }tùy chọn:{ $break }{ $option_10 }hiển thị trợ giúp này rồi thoát{ $break }{ $option_11 }ngày đích ({ $day_format }){ $break }{ $option_12 }giờ mới ({ $time_format }), giữ nguyên thời lượng gốc{ $break }{ $option_13 }chỉ hiện kế hoạch, không thay đổi gì{ $break }{ $option_14 }hiển thị tiến độ chi tiết

journal.cli.segment.help.move.limits = bản ghi âm hoặc bản ghi màn hình có bản gốc đã chuyển sang bản sao lưu sẽ chưa chuyển chỗ được cho đến khi lấy lại: chạy `{ $command }` kèm ngày của bản đó trước. một glow không thể chuyển sang chỗ mới, chỉ chuyển về đúng chỗ ban đầu.

journal.cli.segment.help.top = cách dùng: { $syntax }{ $break }{ $break }kiểm tra và quản lý các đoạn trong nhật ký{ $break }{ $break }đối số theo vị trí:{ $break }{ $syntax_line_5 }{ $break }{ $option_6 }liệt kê các đoạn của một ngày{ $break }{ $option_7 }hiển thị siêu dữ liệu đoạn{ $break }{ $option_8 }xác minh tính toàn vẹn của đoạn{ $break }{ $option_9 }chuyển đoạn sang ngày/giờ khác{ $break }{ $break }tùy chọn:{ $break }{ $option_12 }hiển thị trợ giúp này rồi thoát{ $break }{ $option_13 }bật đầu ra chi tiết{ $break }{ $option_14 }bật log gỡ lỗi

journal.cli.segment.help.verify = cách dùng: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $break }đối số theo vị trí:{ $break }{ $option_4 }đường dẫn đoạn: { $example_path }{ $break }{ $break }tùy chọn:{ $break }{ $option_7 }hiển thị trợ giúp này rồi thoát{ $break }{ $option_8 }xác minh mọi đoạn của một ngày{ $break }{ $option_9 }xuất dạng { $json_format }

journal.cli.segment.identity.default = đã từ chối liệt kê đoạn: thư mục luồng dữ liệu có tên "{ $default_stream }" không biểu diễn được làm mã định danh bản ghi: { $path }

journal.cli.segment.identity.duplicate = đã từ chối liệt kê đoạn: nhiều đoạn dùng chung luồng dữ liệu { $stream } và khóa { $key }

journal.cli.segment.identity.encoding = đã từ chối liệt kê đoạn: đường dẫn đoạn không biểu diễn được bằng { $encoding }: { $path }

journal.cli.segment.identity.refused = đã từ chối liệt kê đoạn: { $detail }

journal.cli.segment.inspect.chain = chuỗi:

journal.cli.segment.inspect.events = { $quantity ->
   *[other] sự kiện: { $entries } mục
}

journal.cli.segment.inspect.events.tracts = { $quantity ->
   *[other] sự kiện: { $entries } mục ({ $tracts })
}

journal.cli.segment.inspect.files = tệp ({ $count }):

journal.cli.segment.inspect.index.error = chỉ mục: lỗi ({ $error }), chạy: { $index_command }

journal.cli.segment.inspect.index.missing = chỉ mục: chưa lập chỉ mục

journal.cli.segment.inspect.index.unavailable = chỉ mục: không có sẵn

journal.cli.segment.inspect.indexed = { $quantity ->
   *[other] chỉ mục: đã lập chỉ mục ({ $chunks } phần)
}

journal.cli.segment.inspect.next = tiếp: { $next }

journal.cli.segment.inspect.next.none = tiếp: (không có)

journal.cli.segment.inspect.next.tail = tiếp: (cuối)

journal.cli.segment.inspect.path = đoạn: { $path }

journal.cli.segment.inspect.prev = trước: { $previous }

journal.cli.segment.inspect.prev.missing = trước: { $path } [THIẾU]

journal.cli.segment.inspect.prev.none = trước: (không có)

journal.cli.segment.inspect.size = kích thước: { $size }

journal.cli.segment.inspect.stream = luồng:   { $stream }

journal.cli.segment.inspect.stream.seq = luồng:   { $stream } (số thứ tự { $sequence })

journal.cli.segment.inspect.talents = mô-đun xử lý ({ $count }):

journal.cli.segment.inspect.time = giờ:     { $range } ({ $seconds } giây)

journal.cli.segment.list.heading.dur = THỜI LƯỢNG

journal.cli.segment.list.heading.files = TỆP

journal.cli.segment.list.heading.segment = ĐOẠN

journal.cli.segment.list.heading.size = KÍCH THƯỚC

journal.cli.segment.list.heading.stream = LUỒNG

journal.cli.segment.list.heading.talents = MÔ-ĐUN

journal.cli.segment.list.heading.time = GIỜ

journal.cli.segment.missing = không tìm thấy đoạn: { $path }

journal.cli.segment.move.day.format = định dạng { $to_day_flag } không hợp lệ: { $to_day } (cần { $date_format })

journal.cli.segment.move.directory.created = đã tạo thư mục: { $path }

journal.cli.segment.move.directory.exists = đích { $destination } đã tồn tại; chưa thay đổi gì

journal.cli.segment.move.directory.failed = bước 1 chuyển thư mục không thành công: { $error }; nguồn và chỉ mục vẫn là bản chuẩn

journal.cli.segment.move.directory.moved = đã chuyển thư mục: { $source } -> { $destination }

journal.cli.segment.move.dry = [chạy thử] chưa thay đổi gì

journal.cli.segment.move.events.none = không có { $event_file } để viết lại

journal.cli.segment.move.events.rewritten = { $quantity ->
   *[other] đã viết lại { $count } dòng { $event_file } (ngày: { $source_day }->{ $destination_day }, đoạn: { $source }->{ $destination })
}

journal.cli.segment.move.exists = đoạn { $segment } đã có vào { $day }/{ $stream }. dùng { $to_time_flag } để chọn giờ khác.

journal.cli.segment.move.fail.ambiguous = { $quantity ->
   *[other] bước 3 vá đoạn tiếp theo không đồng nhất sau khi chuyển: chuỗi chưa rõ ràng: còn { $count } đoạn tiếp theo chưa được vá
}

journal.cli.segment.move.fail.events = bước 2 viết lại tệp sự kiện không đồng nhất sau khi chuyển: { $detail }

journal.cli.segment.move.fail.health.marker = bước 6 cập nhật tệp đánh dấu tình trạng không đồng nhất sau khi chuyển: { $detail }

journal.cli.segment.move.fail.search = bước 5 cập nhật tìm kiếm không đồng nhất sau khi chuyển: không xếp hàng được lượt cập nhật tìm kiếm: { $error }

journal.cli.segment.move.fail.successor = bước 3 vá đoạn tiếp theo không đồng nhất sau khi chuyển: { $detail }

journal.cli.segment.move.fail.tail.locked = bước 4 sửa cuối luồng dữ liệu không đồng nhất sau khi chuyển: không khóa được bản ghi luồng dữ liệu

journal.cli.segment.move.fail.tail.malformed = bước 4 sửa cuối luồng dữ liệu không đồng nhất sau khi chuyển: bản ghi luồng dữ liệu sai định dạng

journal.cli.segment.move.fail.tail.no.record = bước 4 sửa cuối luồng dữ liệu không đồng nhất sau khi chuyển: không có bản ghi luồng dữ liệu; danh tính chưa được tạo lại

journal.cli.segment.move.fail.tail.write = bước 4 sửa cuối luồng dữ liệu không đồng nhất sau khi chuyển: không đặt được vào vị trí trong một bước

journal.cli.segment.move.held.changed = một bản ghi âm hoặc bản ghi màn hình khác đến sau bản này trong lúc bắt đầu chuyển, hoặc bản tiếp theo đã đổi chỗ. chưa thay đổi gì. chạy lại đúng lệnh đó.

journal.cli.segment.move.held.destination = bản sao lưu vẫn đang giữ bản gốc đã chuyển đi từ một bản ghi âm hoặc bản ghi màn hình tại { $path } nên không chuyển vào đó được. chưa thay đổi gì. chọn ngày hoặc giờ khác. nếu bạn đang chuyển một bản như vậy về lại đây, hãy tìm trợ giúp trước và để nguyên bản sao lưu như hiện tại cho đến lúc đó: không tắt và không đổi nơi lưu trữ.

journal.cli.segment.move.held.source = một số bản gốc của { $path } đã được chuyển sang bản sao lưu, nên nếu chuyển, đoạn này sẽ mất liên kết với các bản gốc đó. chưa thay đổi gì. để lấy lại bản gốc của ngày đó, chạy `{ $command } { $day }`, rồi mới chuyển đoạn.

journal.cli.segment.move.held.unknown = một phần bản ghi về nội dung trong bản sao lưu của ngày { $day } bị thiếu hoặc không đọc được, nên nhật ký không biết chuyển đoạn này có an toàn không. chưa thay đổi gì. hãy tìm trợ giúp cho lỗi này và để nguyên bản sao lưu như hiện tại cho đến lúc đó: không tắt và không đổi nơi lưu trữ.

journal.cli.segment.move.markers.touched = đã cập nhật tệp đánh dấu tình trạng: { $days }

journal.cli.segment.move.no.duration = khóa đoạn nguồn không có thời lượng

journal.cli.segment.move.no.marker = không có { $stream_file } trong đoạn nguồn

journal.cli.segment.move.no.slot = không còn chỗ trống cho đoạn gần { $destination_segment } vào ngày { $to_day }

journal.cli.segment.move.plan = chuyển: { $source } -> { $destination }

journal.cli.segment.move.plan.ambiguous = { $quantity ->
   *[other] đoạn tiếp theo cần vá: (chưa rõ ràng: { $count } đoạn tiếp theo)
}

journal.cli.segment.move.plan.events = số dòng { $event_file }: { $count }

journal.cli.segment.move.plan.index = số phần trong chỉ mục: { $chunks }

journal.cli.segment.move.plan.index.error = lỗi đọc chỉ mục: { $error } (sẽ thử xóa và lập lại chỉ mục; chạy: { $index_command })

journal.cli.segment.move.plan.markers = tệp đánh dấu tình trạng: { $source_day }, { $destination_day }

journal.cli.segment.move.plan.successor = đoạn tiếp theo cần vá: { $path }

journal.cli.segment.move.plan.tail = đoạn tiếp theo cần vá: (không có, cuối luồng dữ liệu)

journal.cli.segment.move.running = đang thực hiện chuyển…

journal.cli.segment.move.same = nguồn và đích trùng nhau

journal.cli.segment.move.search.queued = đã xếp hàng cập nhật tìm kiếm

journal.cli.segment.move.stream.mismatch = luồng dữ liệu không khớp: đường dẫn là '{ $path_stream }' nhưng { $stream_file } là '{ $marker_stream }'

journal.cli.segment.move.stream.rebuilt = đã dựng lại trạng thái luồng dữ liệu: { $stream }

journal.cli.segment.move.successor.none = không có đoạn tiếp theo để vá (cuối luồng dữ liệu)

journal.cli.segment.move.successor.patched = đã vá đoạn tiếp theo { $path }

journal.cli.segment.move.talents = { $command } sẽ chạy lại các mô-đun xử lý hàng ngày cho những ngày bị ảnh hưởng

journal.cli.segment.move.time.format = định dạng { $to_time_flag } không hợp lệ: { $time } (cần { $time_format })

journal.cli.segment.path.syntax = đường dẫn đoạn phải có dạng { $path_form } (ví dụ { $example })

journal.cli.segment.relocation.deleted = đoạn đã bị chủ của nhật ký xóa

journal.cli.segment.relocation.glow = đây là một glow, và glow không thể chuyển sang chỗ mới, chỉ chuyển về đúng chỗ ban đầu. chưa thay đổi gì.

journal.cli.segment.relocation.location = vị trí đoạn không khớp với kế hoạch chuyển

journal.cli.segment.relocation.marker = không đọc được tệp đánh dấu

journal.cli.segment.relocation.successor = bản ghi âm hoặc bản ghi màn hình tiếp theo không còn nối tiếp bản này nữa nên đã để nguyên bản tiếp theo

journal.cli.segment.status.pass = ĐẠT

journal.cli.segment.verify.day.result = { $quantity ->
   *[other] tóm tắt: đạt { $passed }/{ $total } bước kiểm tra
}

journal.cli.segment.verify.input = { $verb } cần đường dẫn đoạn hoặc { $day_flag }

journal.cli.segment.verify.result = { $quantity ->
   *[other] đạt { $passed }/{ $total } bước kiểm tra
}

journal.cli.sol.call.activities.day.invalid = lỗi: ngày không hợp lệ '{ $value }'

journal.cli.sol.call.activities.day.missing = lỗi: cần có ngày (truyền làm đối số hoặc đặt { $literal_1 }).

journal.cli.sol.call.activities.empty = không tìm thấy hoạt động nào.

journal.cli.sol.call.activities.exists = lỗi: hoạt động đã tồn tại: { $detail }

journal.cli.sol.call.activities.facet.missing = lỗi: cần có khía cạnh (truyền làm đối số hoặc đặt { $literal_1 }).

journal.cli.sol.call.activities.facet.unknown = lỗi: hoạt động không rõ cho khía cạnh '{ $facet }': { $activity_type }

journal.cli.sol.call.activities.kind.option = lỗi: cần có { $literal_1 }.

journal.cli.sol.call.activities.kind.required = lỗi: cần có hoạt động.

journal.cli.sol.call.activities.participation.array = lỗi: { $literal_1 } phải là mảng

journal.cli.sol.call.activities.participation.confidence = lỗi: { $literal_1 }[{ $index }] '{ $literal_2 }' phải là số

journal.cli.sol.call.activities.participation.context = lỗi: { $literal_1 }[{ $index }] '{ $literal_2 }' phải là chuỗi

journal.cli.sol.call.activities.participation.name = lỗi: { $literal_1 }[{ $index }] cần một chuỗi không rỗng '{ $literal_2 }'

journal.cli.sol.call.activities.participation.object = lỗi: { $literal_1 }[{ $index }] phải là đối tượng

journal.cli.sol.call.activities.participation.role = lỗi: { $literal_1 }[{ $index }] có vai trò không hợp lệ '{ $role }' (phải thuộc ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }'])

journal.cli.sol.call.activities.participation.source = lỗi: { $literal_1 }[{ $index }] có nguồn không hợp lệ '{ $source }' (phải thuộc ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }', '{ $literal_6 }'])

journal.cli.sol.call.activities.patch.disallowed = lỗi: các trường cập nhật không được phép: { $fields }

journal.cli.sol.call.activities.patch.empty = lỗi: dữ liệu gửi kèm để cập nhật phải có ít nhất một trường sửa được.

journal.cli.sol.call.activities.range.options = lỗi: { $literal_1 } không tương thích với { $literal_2 }/{ $literal_3 }.

journal.cli.sol.call.activities.range.reversed = lỗi: { $literal_1 } ({ $end_day }) không được trước { $literal_2 } ({ $start_day })

journal.cli.sol.call.activities.segment.invalid = lỗi: { $literal_1 } không hợp lệ '{ $segment }' (cần { $literal_2 })

journal.cli.sol.call.activities.source.create = lỗi: { $literal_1 } phải là '{ $literal_2 }'.

journal.cli.sol.call.activities.source.list = lỗi: { $literal_1 } phải là '{ $literal_2 }' hoặc '{ $literal_3 }'.

journal.cli.sol.call.activities.span.absent = không tìm thấy hoạt động: { $span_id }

journal.cli.sol.call.activities.span.missing = lỗi: thiếu đối số '{ $literal_1 }'.

journal.cli.sol.call.activities.stdin.json = lỗi: { $literal_1 } không hợp lệ trên stdin: { $error }

journal.cli.sol.call.activities.stdin.object = lỗi: cần một đối tượng { $literal_1 } trên stdin.

journal.cli.sol.call.activities.title.option = lỗi: cần có { $literal_1 }.

journal.cli.sol.call.activities.title.required = lỗi: cần có tiêu đề.

journal.cli.sol.call.body.coverage = phạm vi dữ liệu: { $start } đến { $end }

journal.cli.sol.call.body.day = ngày: { $day }

journal.cli.sol.call.body.days = số ngày: { $days }

journal.cli.sol.call.body.entries = số mục: { $count }

journal.cli.sol.call.body.imports = bản nhập: { $imported }

journal.cli.sol.call.body.range = khung giờ: { $start } đến { $end }

journal.cli.sol.call.body.sources = nguồn: { $sources }

journal.cli.sol.call.body.unreadable = không đọc được phản hồi từ ứng dụng cơ thể.

journal.cli.sol.call.facets.accepted = đã chấp nhận đề xuất khía cạnh '{ $name_key }' thành '{ $facet }'.

journal.cli.sol.call.facets.action = kết quả { $action } cho '{ $name_key }': { $result }

journal.cli.sol.call.facets.already.accepted = đã chấp nhận đề xuất khía cạnh '{ $name_key }' rồi.

journal.cli.sol.call.facets.already.dismissed = đã bỏ qua đề xuất khía cạnh '{ $name_key }' rồi.

journal.cli.sol.call.facets.candidate = { $name }  [{ $status }]  count={ $count }  last={ $day }

journal.cli.sol.call.facets.dismissed = đã bỏ qua đề xuất khía cạnh '{ $name_key }'.

journal.cli.sol.call.facets.empty = không tìm thấy đề xuất khía cạnh nào.

journal.cli.sol.call.thinking.attestation.expires = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.observed = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.reason = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.state = { $field_key }: { $value }

journal.cli.sol.call.thinking.continuing = thao tác tiếp tục trên máy chủ; { $literal_1 } cho xem tiến độ.

journal.cli.sol.call.thinking.enabled = { $field_key }: { $value }

journal.cli.sol.call.thinking.ended = thao tác đã kết thúc mà chưa bật xử lý bảo mật; kiểm tra { $literal_1 }.

journal.cli.sol.call.thinking.key.set = đã đặt khóa

journal.cli.sol.call.thinking.lane = luồng đang hoạt động: { $lane }

journal.cli.sol.call.thinking.next = tiếp theo: { $literal_1 }

journal.cli.sol.call.thinking.not.ready = chưa sẵn sàng

journal.cli.sol.call.thinking.operation = thao tác: { $operation_phase }

journal.cli.sol.call.thinking.portal = tiếp tục trong trình duyệt { $arrow } { $url }

journal.cli.sol.call.thinking.provenance = { $field_key }: { $value }

journal.cli.sol.call.thinking.ready = sẵn sàng

journal.cli.sol.call.thinking.subscribe = { $field_key }: { $url }

journal.cli.sol.call.transcripts.actionable = { $marker } cần xử lý: { $literal_1 }

journal.cli.sol.call.transcripts.day.totals = { $day }  transcripts:{ $n_transcripts } percepts:{ $n_percepts }

journal.cli.sol.call.transcripts.full.raw = lỗi: không dùng được { $literal_1 } cùng { $literal_2 }.

journal.cli.sol.call.transcripts.heading.percepts = percept:

journal.cli.sol.call.transcripts.heading.transcripts = bản chép lời:

journal.cli.sol.call.transcripts.length.integer = lỗi: tùy chọn { $literal_1 } cần một số nguyên.

journal.cli.sol.call.transcripts.max.integer = lỗi: tùy chọn { $literal_1 } cần một số nguyên.

journal.cli.sol.call.transcripts.month.empty = không có dữ liệu cho { $month }.

journal.cli.sol.call.transcripts.none = (không có)

journal.cli.sol.call.transcripts.pending = { $count ->
   *[other] { $indent }{ $start } - { $end } ({ $display_count } đoạn đang chờ lúc { $starts })
}

journal.cli.sol.call.transcripts.range.flags = lỗi: không dùng lẫn { $literal_1 }, { $literal_2 } và { $literal_3 }/{ $literal_4 }.

journal.cli.sol.call.transcripts.segments.empty = không có đoạn nào.

journal.cli.sol.call.transcripts.source.flags = lỗi: không dùng lẫn { $literal_1 }/{ $literal_2 } với các cờ nguồn riêng lẻ.

journal.cli.sol.call.transcripts.speakers.heading = người nói cho { $day }/{ $stream }/{ $segment }:

journal.cli.sol.call.transcripts.start.invalid = lỗi: giờ bắt đầu phải là { $literal_1 }.

journal.cli.sol.call.transcripts.tag.owner = { $marker } không cần xử lý: { $literal_1 }

journal.cli.sol.call.transcripts.total.days = { $count ->
   *[other] tổng cộng: { $display_count } ngày có dữ liệu
}

journal.cli.sol.call.transcripts.truncated = [đã cắt bớt: tổng { $total } byte, { $literal_1 } { $maximum }]

journal.cli.sol.call.transcripts.unknown.voice = giọng nói không rõ

journal.cli.sol.call.typer.error = lỗi

journal.cli.sol.call.typer.missing.argument = thiếu đối số '{ $name }'.

journal.cli.sol.call.typer.missing.option = thiếu tùy chọn '{ $option }'.

journal.cli.sol.call.typer.try = thử '{ $command } { $literal_1 }' để xem trợ giúp.

journal.cli.sol.dispatch.unsupported.command = lệnh không được hỗ trợ.

journal.cli.sol.entities.accept.merge.candidate.accept.result.for = kết quả chấp nhận cho { $source_slug } -> { $target_slug }: { $status }

journal.cli.sol.entities.accept.merge.candidate.accepted.merge.candidate = đã chấp nhận đề xuất gộp: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.candidate.already.accepted = đã chấp nhận đề xuất gộp này rồi: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.is.permanent = lần gộp { $merge_id } là vĩnh viễn.

journal.cli.sol.entities.aka.added.alias.to = đã thêm tên khác '{ $aka_value }' cho '{ $resolved_name }'.

journal.cli.sol.entities.aka.alias.already.exists.for = tên khác '{ $aka_value }' đã có cho '{ $resolved_name }'.

journal.cli.sol.entities.aka.alias.is.the.first.word = tên khác '{ $aka_value }' là từ đầu tiên của '{ $resolved_name }' (đã bỏ qua).

journal.cli.sol.entities.ambiguities.error.status.must.be.open = lỗi: { $option_status } phải là open hoặc resolved.

journal.cli.sol.entities.ambiguities.from = { $spacing_2 }từ: { $sources }

journal.cli.sol.entities.ambiguities.no.entity.ambiguities.found = không tìm thấy mục chưa rõ nghĩa nào về thực thể.

journal.cli.sol.entities.ambiguities.scope.tier = { $ambiguity_id }{ $spacing_2 }{ $name }{ $spacing_2 }[{ $status }]{ $spacing_2 }scope={ $scope }{ $spacing_2 }tier={ $tier }

journal.cli.sol.entities.ambiguities.score = { $spacing_2 }- { $candidate } score={ $score }

journal.cli.sol.entities.attach.entity.already.attached = đã gắn thực thể '{ $entity }' rồi.

journal.cli.sol.entities.attach.entity.attached = đã gắn thực thể '{ $entity }'.

journal.cli.sol.entities.busy = không cập nhật được thực thể đó ngay lúc này vì đang bận. thử lại sau một lát.

journal.cli.sol.entities.delete.approval = xóa sẽ chuyển thực thể cùng các liên kết khía cạnh vào thùng rác; { $option_erase } sẽ xóa hẳn. sau khi chủ của nhật ký phê duyệt, chạy lại kèm { $option_yes }.

journal.cli.sol.entities.delete.entity.erased = đã xóa hẳn '{ $entity_id }'.

journal.cli.sol.entities.delete.entity.error.wasn.t.deleted = lỗi: chưa xóa '{ $entity_id }': { $reason }.

journal.cli.sol.entities.delete.failed.without.reason.error.wasn.t.deleted.it = lỗi: chưa xóa '{ $entity_id }'.

journal.cli.sol.entities.detect.entity.detected.for = đã nhận diện thực thể '{ $entity_name }' cho ngày { $day }.

journal.cli.sol.entities.dismiss.merge.candidate.dismiss.result.for = kết quả bỏ qua cho { $source_slug } -> { $target_slug }: { $status }

journal.cli.sol.entities.dismiss.merge.candidate.dismissed.merge.candidate = đã bỏ qua đề xuất gộp: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.dismiss.merge.candidate.merge.candidate.already.dismissed = đã bỏ qua đề xuất gộp này rồi: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found = lỗi: không tìm thấy thực thể '{ $query }'.

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found.did = lỗi: không tìm thấy thực thể '{ $query }'. có phải ý bạn là: { $labels }

journal.cli.sol.entities.edge.resolution.without.query.empty.error.entity.entity.not.found = lỗi: không tìm thấy thực thể 'entity'.

journal.cli.sol.entities.edge.resolution.without.query.suggestions.error.entity.entity.not.found = lỗi: không tìm thấy thực thể 'entity'. có phải ý bạn là: { $labels }

journal.cli.sol.entities.edges.unavailable = kết nối hiện không có sẵn.

journal.cli.sol.entities.entity.error.error.entity.is.hidden = lỗi: thực thể '{ $name }' đang ẩn.

journal.cli.sol.entities.entity.error.error.entity.not.found = lỗi: không tìm thấy thực thể '{ $name }'.

journal.cli.sol.entities.entity.error.error.invalid.entity.type = lỗi: loại thực thể không hợp lệ '{ $entity_type }'.

journal.cli.sol.entities.entity.versions.merge = { $spacing_2 }merge={ $merge_id } ({ $description })

journal.cli.sol.entities.entity.versions.no.identity.history.for = không có lịch sử danh tính cho { $entity }.

journal.cli.sol.entities.entity.versions.unknown.no.identity.history.for.entity = không có lịch sử danh tính cho thực thể.

journal.cli.sol.entities.error.without.name.hidden.error.entity.entity.is.hidden = lỗi: thực thể 'entity' đang ẩn.

journal.cli.sol.entities.evidence.default.day.unknown.day = unknown-day

journal.cli.sol.entities.evidence.kind.missing.unknown = không rõ

journal.cli.sol.entities.history.all.evidence.rows.for = { $quantity ->
   *[other] { $total } dòng bằng chứng cho { $entity_id } <-> { $peer }:
}

journal.cli.sol.entities.history.no.recorded.connection.history.between = không có lịch sử kết nối nào được ghi nhận giữa { $entity_id } và { $peer }.

journal.cli.sol.entities.history.no.visible.rows = { $quantity ->
   *[other] { $total } dòng bằng chứng cho { $entity_id } <-> { $peer } (đang hiện 0):
}

journal.cli.sol.entities.history.range.evidence.rows.for.showing = { $quantity ->
   *[other] { $total } dòng bằng chứng cho { $entity_id } <-> { $peer } (đang hiện { $first }-{ $last }):
}

journal.cli.sol.entities.list.attached.attached.entities = { $quantity ->
   *[other] { $count } thực thể đã gắn:
}

journal.cli.sol.entities.list.detected.detected.for.entities = { $quantity ->
   *[other] { $count } thực thể đã nhận diện cho ngày { $day }:
}

journal.cli.sol.entities.list.hidden.hidden = { $spacing_2 }- { $name } đã ẩn ({ $entity_type }): { $description }

journal.cli.sol.entities.list.no.entities.found = không tìm thấy thực thể nào.

journal.cli.sol.entities.list.visible.row = { $spacing_2 }- { $name } ({ $entity_type }): { $description }

journal.cli.sol.entities.merge.approval = không thể hoàn tác lần gộp. chạy không kèm { $option_commit } để xem trước, rồi sau khi chủ của nhật ký phê duyệt thì chạy lại kèm { $option_commit } { $option_yes }.

journal.cli.sol.entities.merge.candidates.facet.detections.needs.last = { $source } -> { $target }{ $spacing_2 }[{ $status }]{ $spacing_2 }facet={ $facet }{ $spacing_2 }detections={ $detections }{ $spacing_2 }needs={ $needs }{ $spacing_2 }last={ $last }

journal.cli.sol.entities.merge.candidates.no.merge.candidates.found = không tìm thấy đề xuất gộp nào.

journal.cli.sol.entities.merge.failure.default.error.operation.failed = lỗi: thao tác không thành công

journal.cli.sol.entities.merge.preview.aliases.added = { $spacing_2 }tên khác sẽ thêm: { $aliases }

journal.cli.sol.entities.merge.preview.emails.added = { $spacing_2 }email sẽ thêm: { $emails }

journal.cli.sol.entities.merge.preview.facet.links.moved.merged = { $spacing_2 }liên kết khía cạnh: { $moved } đã chuyển, { $merged } đã gộp

journal.cli.sol.entities.merge.preview.merge.preview = xem trước lần gộp:

journal.cli.sol.entities.merge.preview.observations.moved = { $spacing_2 }ghi nhận sẽ chuyển: { $observations }

journal.cli.sol.entities.merge.preview.segment.update.errors = { $spacing_2 }lỗi cập nhật đoạn: { $errors }

journal.cli.sol.entities.merge.preview.speaker.labels.updated.labels.corrections = { $quantity ->
   *[other] { $corrections_quantity ->
        *[other] { $spacing_2 }nhãn người nói đã cập nhật: { $labels } nhãn, { $corrections } bản sửa
    }
}

journal.cli.sol.entities.merge.preview.this.preview.covers.alias.and = { $spacing_2 }bản xem trước này gồm tên khác và email được thêm; lần gộp cũng có thể thay đổi liên kết khía cạnh, ghi chú, nhãn người nói và mẫu giọng nói.

journal.cli.sol.entities.merge.preview.voice.samples.moved.added.total = { $spacing_2 }mẫu giọng nói sẽ chuyển: thêm { $added }, tổng { $total }

journal.cli.sol.entities.move.entity.error.facet.from.does.not = lỗi: khía cạnh '{ $from_facet }' ({ $option_from }) không tồn tại.

journal.cli.sol.entities.move.entity.error.facet.to.does.not = lỗi: khía cạnh '{ $to_facet }' ({ $option_to }) không tồn tại.

journal.cli.sol.entities.move.entity.moved.entity.from.to = đã chuyển thực thể '{ $entity_name }' từ '{ $from_facet }' sang '{ $to_facet }'.

journal.cli.sol.entities.neighbor.count = count={ $count }

journal.cli.sol.entities.neighbor.kinds = kinds={ $kinds }

journal.cli.sol.entities.neighbor.score = score={ $score }

journal.cli.sol.entities.network.all.recorded.connections.for = { $quantity ->
   *[other] { $total } kết nối có ghi nhận cho { $entity_id }:
}

journal.cli.sol.entities.network.directed.both.directed.out.in = directed=out:{ $out_count }, in:{ $in_count }

journal.cli.sol.entities.network.directed.in.directed.in = directed=in:{ $in_count }

journal.cli.sol.entities.network.directed.out.directed.out = directed=out:{ $out_count }

journal.cli.sol.entities.network.limited.recorded.connections.for.showing = { $quantity ->
   *[other] { $total } kết nối có ghi nhận cho { $entity_id } (đang hiện { $shown }):
}

journal.cli.sol.entities.network.no.recorded.connections.for = không có kết nối nào được ghi nhận cho { $entity_id }.

journal.cli.sol.entities.network.seen.range.seen = seen={ $first }..{ $last }

journal.cli.sol.entities.network.seen.seen = seen={ $day }

journal.cli.sol.entities.observation.error.couldn.t.read.the.moments = không đọc được các khoảnh khắc đã lưu cho '{ $name }': dòng { $line_str } của tệp không hợp lệ. chưa thay đổi gì.

journal.cli.sol.entities.observations.newest.moments.for.in.newest.first = { $quantity ->
   *[other] { $total } khoảnh khắc cho '{ $name }' trong '{ $facet }', mới nhất trước:
}

journal.cli.sol.entities.observations.nothing.with.yet = chưa có gì với { $resolved_name }.

journal.cli.sol.entities.observations.oldest.moments.for.in.oldest.first = { $quantity ->
   *[other] { $total } khoảnh khắc cho '{ $name }' trong '{ $facet }', cũ nhất trước:
}

journal.cli.sol.entities.observations.partial.most.recent.showing.the.most.recent.of = đang hiện { $shown } khoảnh khắc gần nhất trong tổng số { $total } cho '{ $name }'. thêm { $option_all } để xem tất cả.

journal.cli.sol.entities.observations.partial.oldest.showing.the.oldest.of.moments = đang hiện { $shown } khoảnh khắc cũ nhất trong tổng số { $total } cho '{ $name }'. thêm { $option_all } để xem tất cả.

journal.cli.sol.entities.observe.added.added.moments.for.in = { $quantity ->
   *[other] đã thêm. { $count } khoảnh khắc cho '{ $name }' trong '{ $facet }'.
}

journal.cli.sol.entities.observe.your.journal.already.holds.that = nhật ký của bạn đã giữ khoảnh khắc đó cho '{ $resolved_name }'. chưa thêm gì.

journal.cli.sol.entities.overview.all.network.overview.edges.across.entities = { $quantity ->
   *[other] { $entities_quantity ->
        *[other] tổng quan mạng: { $edges } cạnh trên { $entities } thực thể:
    }
}

journal.cli.sol.entities.overview.kinds = loại: { $kinds }

journal.cli.sol.entities.overview.limited.network.overview.edges.across.entities = { $quantity ->
   *[other] { $entities_quantity ->
        *[other] tổng quan mạng: { $edges } cạnh trên { $entities } thực thể (đang hiện { $shown }):
    }
}

journal.cli.sol.entities.overview.no.recorded.connections.in.the = không có kết nối nào được ghi nhận trong chỉ mục cạnh.

journal.cli.sol.entities.overview.type = type={ $entity_type }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.recorded = đã ghi nhận đề xuất gộp: { $source } -> { $target }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.updated.status = đã cập nhật đề xuất gộp: { $source } -> { $target } (trạng thái: { $status })

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.member = lỗi: thiếu tùy chọn bắt buộc { $option_member_id }

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.revision = lỗi: thiếu tùy chọn bắt buộc { $option_revision }

journal.cli.sol.entities.resolve.ambiguity.group.refusing.to.resolve.this.ambiguity = từ chối giải quyết nhóm chưa rõ nghĩa này khi thiếu { $option_yes }.

journal.cli.sol.entities.resolve.ambiguity.group.resolved.ambiguities.to = { $quantity ->
   *[other] đã giải quyết { $count } mục chưa rõ nghĩa thành { $entity_id }.
}

journal.cli.sol.entities.resolve.ambiguity.refusing.to.resolve.this.ambiguity = từ chối giải quyết mục chưa rõ nghĩa này khi thiếu { $option_yes }.

journal.cli.sol.entities.resolve.ambiguity.resolved.to.at = đã giải quyết { $ambiguity_id } thành { $entity_id } lúc { $resolved_at }.

journal.cli.sol.entities.resolve.day.error.day.is.required.pass = lỗi: cần có ngày (truyền làm đối số hoặc đặt { $literal_sol_day }).

journal.cli.sol.entities.resolve.error.error.entity.is.hidden = lỗi: thực thể '{ $blocked_name }' đang ẩn.

journal.cli.sol.entities.resolve.error.error.entity.not.found.did = lỗi: không tìm thấy thực thể '{ $entity }'. có phải ý bạn là: { $names }

journal.cli.sol.entities.resolve.error.error.entity.not.found.in = lỗi: không tìm thấy thực thể '{ $entity }' trong khía cạnh '{ $facet }'.

journal.cli.sol.entities.resolve.facet.error.facet.is.required.pass = lỗi: cần có khía cạnh (truyền làm đối số hoặc đặt { $literal_sol_facet }).

journal.cli.sol.entities.restore.review.error.missing.required.option.ambiguity = lỗi: thiếu tùy chọn bắt buộc { $option_ambiguity_id }

journal.cli.sol.entities.restore.review.error.missing.required.option.facet = lỗi: thiếu tùy chọn bắt buộc { $option_facet }

journal.cli.sol.entities.restore.review.error.missing.required.option.source = lỗi: thiếu tùy chọn bắt buộc { $option_source_slug }

journal.cli.sol.entities.restore.review.error.missing.required.option.target = lỗi: thiếu tùy chọn bắt buộc { $option_target_slug }

journal.cli.sol.entities.restore.review.error.target.must.be.ambiguity = lỗi: { $literal_target } phải là ambiguity hoặc merge_candidate

journal.cli.sol.entities.restore.review.refusing.to.restore.review.item = từ chối khôi phục mục cần xem lại khi thiếu { $option_yes }.

journal.cli.sol.entities.restore.review.restored.review.item = đã khôi phục mục cần xem lại { $target }.

journal.cli.sol.entities.restore.version.refusing.to.restore.this.identity = từ chối khôi phục phiên bản danh tính này khi thiếu { $option_yes }.

journal.cli.sol.entities.restore.version.restored.from.new.history.version = đã khôi phục { $entity_id } từ { $version_id }; phiên bản lịch sử mới { $version }.

journal.cli.sol.entities.review.review.items.ambiguity.card.s = { $quantity ->
   *[other] { $ambiguities_quantity ->
        *[other] { $candidates_quantity ->
            *[other] mục cần xem lại: { $cards } thẻ chưa rõ nghĩa, { $ambiguities } mục chưa rõ nghĩa đã để riêng, { $candidates } đề xuất gộp đã để riêng.
        }
    }
}

journal.cli.sol.entities.search.activity.unreadable = không đọc được hoạt động thực thể đã nhận diện. chạy `{ $command }`, sửa bản ghi được báo rồi thử lại.

journal.cli.sol.entities.search.entities = { $quantity ->
   *[other] { $count } thực thể:
}

journal.cli.sol.entities.search.facets = { $spacing_4 }khía cạnh: { $facets }

journal.cli.sol.entities.search.index.busy = tìm kiếm thực thể tạm không dùng được khi đang lập chỉ mục. thử lại khi xong.

journal.cli.sol.entities.search.index.stale = chỉ mục tìm kiếm thực thể đã cũ. chạy `{ $command }` rồi thử lại.

journal.cli.sol.entities.search.index.unavailable = chỉ mục tìm kiếm thực thể không có sẵn. chạy `{ $command }` rồi thử lại.

journal.cli.sol.entities.sweep.review.completed.entity.review.sweep = đã hoàn tất lượt rà soát thực thể.

journal.cli.sol.entities.sweep.review.refusing.to.run.review.sweep = từ chối chạy lượt rà soát khi thiếu { $option_yes }.

journal.cli.sol.entities.update.entity.updated = đã cập nhật thực thể '{ $resolved_name }'.

journal.cli.sol.entities.update.entity.updated.for = đã cập nhật thực thể '{ $entity }' cho ngày { $day }.

journal.cli.sol.health.activities.count = { $space_2 }{ $activities_count }: { $value }

journal.cli.sol.health.activities.user.edited = { $space_2 }{ $activities_user_edited }: { $value }

journal.cli.sol.health.activities.with.participation = { $space_2 }{ $activities_with_participation }: { $value }

journal.cli.sol.health.activities.with.story = { $space_2 }{ $activities_with_story }: { $value }

journal.cli.sol.health.argument.unexpected = lỗi: đối số không mong đợi { $token }.

journal.cli.sol.health.backlog.days = { $days_quantity ->
   *[other] { $space_3 }trên { $days } ngày
}

journal.cli.sol.health.backlog.days.incomplete = { $days_quantity ->
   *[other] { $space_3 }trên { $days } ngày (trạng thái chưa hoàn chỉnh)
}

journal.cli.sol.health.backlog.media.days = { $media_quantity ->
   *[other] { $days_quantity ->
        *[other] { $space_2 }{ $media } đoạn đang chờ xử lý tệp phương tiện trên { $days } ngày
    }
}

journal.cli.sol.health.backlog.media.days.incomplete = { $media_quantity ->
   *[other] { $days_quantity ->
        *[other] { $space_2 }ít nhất { $media } đoạn đang chờ xử lý tệp phương tiện trên { $days } ngày (trạng thái chưa hoàn chỉnh)
    }
}

journal.cli.sol.health.backlog.thinking.days = { $thinking_quantity ->
   *[other] { $days_quantity ->
        *[other] { $space_2 }{ $thinking } đoạn đang chờ suy nghĩ trên { $days } ngày
    }
}

journal.cli.sol.health.backlog.thinking.days.incomplete = { $thinking_quantity ->
   *[other] { $days_quantity ->
        *[other] { $space_2 }ít nhất { $thinking } đoạn đang chờ suy nghĩ trên { $days } ngày (trạng thái chưa hoàn chỉnh)
    }
}

journal.cli.sol.health.backlog.thinking.media.days = { $thinking_quantity ->
   *[other] { $media_quantity ->
        *[other] { $days_quantity ->
            *[other] { $space_2 }{ $thinking } đoạn đang chờ suy nghĩ, { $media } đoạn đang chờ xử lý tệp phương tiện trên { $days } ngày
        }
    }
}

journal.cli.sol.health.backlog.thinking.media.days.incomplete = { $thinking_quantity ->
   *[other] { $media_quantity ->
        *[other] { $days_quantity ->
            *[other] { $space_2 }ít nhất { $thinking } đoạn đang chờ suy nghĩ, ít nhất { $media } đoạn đang chờ xử lý tệp phương tiện trên { $days } ngày (trạng thái chưa hoàn chỉnh)
        }
    }
}

journal.cli.sol.health.backlog.unavailable = { $space_2 }trạng thái phân tích đoạn không có sẵn

journal.cli.sol.health.consumer = tín hiệu của bên nhận

journal.cli.sol.health.coverage.ratio = { $space_2 }{ $coverage_ratio }: { $value }

journal.cli.sol.health.facets.silent.past.day = { $space_2 }{ $facets_silent_24h }: { $value }

journal.cli.sol.health.facets.with.recent.capture = { $space_2 }{ $facets_with_recent_capture }: { $value }

journal.cli.sol.health.hours.total = { $space_2 }{ $hours_total }: { $value }

journal.cli.sol.health.hours.with.capture = { $space_2 }{ $hours_with_capture }: { $value }

journal.cli.sol.health.index = { $space_2 }search_index: { $state } (cũ { $stale }, thiếu { $missing }, không thuộc mục nào { $orphaned }, thất bại { $failed })

journal.cli.sol.health.index.activity.at = { $space_2 }{ $index_activity_at }: { $value }

journal.cli.sol.health.intake = việc tiếp nhận

journal.cli.sol.health.last.segment.at = { $space_2 }{ $last_segment_at }: { $value }

journal.cli.sol.health.none = { $space_2 }không có

journal.cli.sol.health.notes = ghi chú

journal.cli.sol.health.profile.entities.total = { $space_2 }{ $profile_entities_total }: { $value }

journal.cli.sol.health.range = khoảng: { $start } -> { $end }

journal.cli.sol.health.silent = chi tiết khía cạnh im lặng

journal.cli.sol.health.synthesis = tổng hợp

journal.cli.sol.health.talent.degraded.outputs.past.day = { $space_2 }{ $talent_degraded_outputs_24h }: { $value }

journal.cli.sol.health.talent.run.failures.past.day = { $space_2 }{ $talent_run_failures_24h }: { $value }

journal.cli.sol.help.apps = ứng dụng ({ $invocation }):

journal.cli.sol.help.authority = nguồn chuẩn: { $path }

journal.cli.sol.help.command.activities.create = tạo bản ghi hoạt động tổng hợp mới từ cờ { $argv } hoặc { $json } trên { $stdin }.

journal.cli.sol.help.command.activities.get = lấy một bản ghi hoạt động theo mã định danh.

journal.cli.sol.help.command.activities.list = liệt kê các mục hoạt động cho một ngày hoặc khoảng ngày gồm cả hai đầu.

journal.cli.sol.help.command.activities.mute = ẩn một bản ghi hoạt động mà không xóa.

journal.cli.sol.help.command.activities.unmute = hiện lại một bản ghi hoạt động đã ẩn trước đó.

journal.cli.sol.help.command.activities.update = cập nhật một bản ghi hoạt động bằng cờ { $argv } hoặc bản vá { $json } trên { $stdin }.

journal.cli.sol.help.command.awareness.imports = đọc hoặc cập nhật trạng thái nhập.

journal.cli.sol.help.command.awareness.log = thêm một mục vào log awareness hàng ngày.

journal.cli.sol.help.command.awareness.log.read = đọc các mục từ log awareness hàng ngày.

journal.cli.sol.help.command.awareness.status = hiển thị trạng thái awareness hiện tại.

journal.cli.sol.help.command.body.day = hiển thị một ngày dữ liệu cơ thể đã nhập.

journal.cli.sol.help.command.body.status = hiển thị trạng thái dữ liệu cơ thể đã nhập.

journal.cli.sol.help.command.body.window = hiển thị bối cảnh cơ thể đã nhập cho một khung thời gian.

journal.cli.sol.help.command.entities.accept.merge.candidate = xem trước hoặc chấp nhận một đề xuất gộp thực thể đã ghi nhận.

journal.cli.sol.help.command.entities.aka = thêm tên khác cho một thực thể đã gắn.

journal.cli.sol.help.command.entities.ambiguities = liệt kê các mục chưa rõ nghĩa khi phân giải thực thể cần xem lại.

journal.cli.sol.help.command.entities.attach = gắn cố định một thực thể vào một khía cạnh.

journal.cli.sol.help.command.entities.delete = chuyển thực thể cùng các liên kết khía cạnh vào thùng rác; { $erase_flag } xóa hẳn ngay. kèm { $erase_flag }, { $from_backups_flag } cũng gỡ khỏi bản sao lưu của bạn và { $not_from_backups_flag } giữ lại ở đó. nếu không chọn cờ nào, cài đặt thùng rác sẽ quyết định.

journal.cli.sol.help.command.entities.detect = ghi nhận một thực thể đã nhận diện cho một ngày trong khía cạnh.

journal.cli.sol.help.command.entities.dismiss.merge.candidate = bỏ qua một đề xuất gộp thực thể đã ghi nhận.

journal.cli.sol.help.command.entities.entity.history = hiển thị các phiên bản danh tính bền vững (không phải lịch sử quan hệ).

journal.cli.sol.help.command.entities.history = hiển thị bằng chứng kết nối có ghi nhận cho một cặp thực thể.

journal.cli.sol.help.command.entities.list = liệt kê thực thể của một khía cạnh.

journal.cli.sol.help.command.entities.merge = lập kế hoạch hoặc thực hiện gộp thực thể trong nhật ký.

journal.cli.sol.help.command.entities.merge.candidates = liệt kê các đề xuất gộp thực thể đã ghi nhận.

journal.cli.sol.help.command.entities.move = chuyển thực thể từ khía cạnh này sang khía cạnh khác.

journal.cli.sol.help.command.entities.network = hiển thị các kết nối có ghi nhận bậc một cho một thực thể.

journal.cli.sol.help.command.entities.observations = liệt kê các ghi nhận cho một thực thể đã gắn.

journal.cli.sol.help.command.entities.observe = thêm một ghi nhận cho một thực thể đã gắn.

journal.cli.sol.help.command.entities.overview = hiển thị tổng quan các kết nối có ghi nhận trên cả nhật ký.

journal.cli.sol.help.command.entities.record.merge.candidate = ghi nhận đề xuất gộp thực thể (biến thể nguồn -> đích chuẩn).

journal.cli.sol.help.command.entities.resolve.ambiguity = giải quyết hoặc thay thế một lựa chọn chưa rõ nghĩa đã lưu.

journal.cli.sol.help.command.entities.resolve.ambiguity.group = giải quyết một nhóm thẻ chưa rõ nghĩa cho đề xuất thực thể.

journal.cli.sol.help.command.entities.restore.review = khôi phục một mục cần xem lại đã để riêng hoặc hoàn tác một lựa chọn tự động.

journal.cli.sol.help.command.entities.restore.version = khôi phục một phiên bản danh tính thông thường.

journal.cli.sol.help.command.entities.review = liệt kê các thẻ xem lại thực thể đã nhóm và mục đã để riêng.

journal.cli.sol.help.command.entities.search = tìm kiếm thực thể theo văn bản, loại, khía cạnh hoặc hoạt động.

journal.cli.sol.help.command.entities.sweep.review = chạy lượt rà soát thực thể theo chính sách xem lại.

journal.cli.sol.help.command.entities.update = cập nhật mô tả thực thể.

journal.cli.sol.help.command.facets.accept = chấp nhận một đề xuất xem lại khía cạnh.

journal.cli.sol.help.command.facets.dismiss = bỏ qua một đề xuất xem lại khía cạnh.

journal.cli.sol.help.command.facets.list.candidates = liệt kê các đề xuất xem lại khía cạnh đã ghi nhận.

journal.cli.sol.help.command.health.for.range = xuất báo cáo tin cậy về dữ liệu nhật ký cho khoảng ngày gồm cả hai đầu.

journal.cli.sol.help.command.health.full = xuất báo cáo tin cậy về dữ liệu nhật ký đầy đủ cho một ngày.

journal.cli.sol.help.command.health.pipeline = lớp bọc mỏng quanh { $pipeline_module }. để kiểm tra độ tin cậy dữ liệu nhật ký, dùng `{ $summary_verb }` / `{ $full_verb }` / `{ $for_range_verb }`.

journal.cli.sol.help.command.health.summary = tóm tắt tín hiệu tin cậy về dữ liệu nhật ký cho một ngày.

journal.cli.sol.help.command.import.top.level = nhập tệp phương tiện qua nhật ký

journal.cli.sol.help.command.journal.agents = liệt kê đầu ra của tác nhân AI có sẵn cho một ngày.

journal.cli.sol.help.command.journal.facet.create = tạo khía cạnh mới.{ $line_break }{ $line_break }{ $consent_flag } ghi nhận vào log kiểm tra của khía cạnh rằng chủ của nhật ký đã phê duyệt.{ $line_break }tác nhân AI truyền cờ này sau khi chủ của nhật ký phê duyệt thay đổi do tác nhân đề xuất,{ $line_break }không dùng cho thay đổi do chính người chủ yêu cầu. cờ này không thay đổi nội dung được tạo.

journal.cli.sol.help.command.journal.facet.delete = chuyển một khía cạnh cùng mọi thứ bên trong vào thùng rác, nơi vẫn khôi phục được trước khi xóa hẳn.{ $line_break }{ $line_break }cần có { $yes_flag }; thiếu thì lệnh sẽ từ chối. mọi lần xóa đều được ghi nhận trong{ $line_break }log thao tác của nhật ký là do chủ của nhật ký phê duyệt, và { $consent_flag } được chấp nhận nhưng không{ $line_break }thay đổi gì.

journal.cli.sol.help.command.journal.facet.mute = tắt tiếng một khía cạnh (ẩn khỏi danh sách mặc định).

journal.cli.sol.help.command.journal.facet.rename = đổi tên một khía cạnh.{ $line_break }{ $line_break }{ $consent_flag } ghi nhận vào log kiểm tra của khía cạnh rằng chủ của nhật ký đã phê duyệt.{ $line_break }tác nhân AI truyền cờ này sau khi chủ của nhật ký phê duyệt thay đổi do tác nhân đề xuất,{ $line_break }không dùng cho thay đổi do chính người chủ yêu cầu. cờ này không thay đổi việc đổi tên.

journal.cli.sol.help.command.journal.facet.show = hiển thị bản tóm tắt khía cạnh.

journal.cli.sol.help.command.journal.facet.unmute = bật tiếng một khía cạnh (hiện lại trong danh sách mặc định).

journal.cli.sol.help.command.journal.facet.update = cập nhật cấu hình khía cạnh.

journal.cli.sol.help.command.journal.facets = liệt kê khía cạnh.

journal.cli.sol.help.command.journal.import = hiển thị toàn bộ siêu dữ liệu cho một bản nhập.

journal.cli.sol.help.command.journal.imports = liệt kê các bản nhập gần đây kèm siêu dữ liệu.

journal.cli.sol.help.command.journal.read = đọc toàn bộ nội dung một đầu ra của tác nhân AI.

journal.cli.sol.help.command.journal.retention.config = hiển thị hoặc cập nhật cấu hình thời gian giữ.

journal.cli.sol.help.command.journal.retention.list = liệt kê tệp phương tiện gốc sẵn sàng gỡ.

journal.cli.sol.help.command.journal.search = tìm trong chỉ mục nhật ký.{ $line_break }{ $line_break }dùng 2 đến 4 từ nội dung thay vì câu hỏi tự nhiên; từ hỏi{ $line_break }như { $example_terms } gây nhiễu trong chỉ mục từ khóa/{ $bm25 } này. cú pháp: { $or_operator } để{ $line_break }khớp từ bất kỳ, cụm từ trong ngoặc kép để khớp chính xác, và { $wildcard } để khớp tiền tố.{ $line_break }{ $n_flag }/{ $limit_flag } là số kết quả tối đa mỗi ngày. kết quả nhóm theo ngày,{ $line_break }mới nhất trước, tối đa 20 ngày mỗi trang. { $offset_flag } bỏ qua ngày. { $d_flag }/{ $day_flag } là đúng{ $line_break }một ngày và không dùng chung với { $day_from_flag } hoặc { $day_to_flag }. khi không có gì{ $line_break }khớp mọi từ trong các bộ lọc khác (khía cạnh, tác nhân, luồng dữ liệu, khung{ $line_break }giờ) trên cả nhật ký, phản hồi sẽ đánh dấu { $relaxed } và các{ $line_break }kết quả đó khớp yếu hơn; đánh giá này diễn ra trước khi lọc ngày nên một{ $line_break }ngày hoặc khoảng ngày trống không có nghĩa khoảng đó không nhắc tới từ khóa. nới rộng{ $line_break }bằng cách bỏ bớt từ, rồi { $or_operator }, rồi { $wildcard }. { $json_flag } không đổi đầu ra{ $line_break }vì đằng nào cũng là { $json }.{ $line_break }đọc một kết quả theo bản đã lập chỉ mục gần nhất bằng `{ $command }`. sao chép đủ cả ba trường từ cùng một kết quả; không dùng id hiển thị làm đường dẫn tệp.

journal.cli.sol.help.command.journal.storage.summary = hiển thị tóm tắt dung lượng lưu trữ nhật ký.

journal.cli.sol.help.command.link.authorized.clients = liệt kê mọi chứng chỉ máy khách được phép: mã nhận diện, nhãn, lần cuối kết nối (dạng phẳng).

journal.cli.sol.help.command.link.confirm = xác nhận dấu nhận biết của nhật ký cho liên kết đang chờ

journal.cli.sol.help.command.link.join = tham gia { $solstone } bằng mã ngắn hoặc liên kết ghép nối

journal.cli.sol.help.command.link.list = in mọi thiết bị đã ghép nối kèm thời gian lần cuối kết nối.

journal.cli.sol.help.command.link.local.network.close = đóng nhật ký của bạn với các thiết bị trên mạng cục bộ.

journal.cli.sol.help.command.link.local.network.open = mở nhật ký của bạn cho các thiết bị trên mạng cục bộ.

journal.cli.sol.help.command.link.local.network.status = hiển thị nhật ký của bạn có đang mở cho các thiết bị trên mạng cục bộ không.

journal.cli.sol.help.command.link.observer.pause = tạm dừng thiết bị đã liên kết (chưa có sẵn).

journal.cli.sol.help.command.link.open = mở nhật ký đang phục vụ trong trình duyệt của bạn

journal.cli.sol.help.command.link.pair = bắt đầu liên kết ghép nối, in thông tin xác thực sẵn sàng tham gia, có thể chờ.

journal.cli.sol.help.command.link.private.link.disable = tắt mạng riêng.

journal.cli.sol.help.command.link.private.link.setup = thiết lập mạng riêng.

journal.cli.sol.help.command.link.private.link.status = hiển thị trạng thái mạng riêng.

journal.cli.sol.help.command.link.serve = phục vụ nhật ký đã ghép nối qua cầu nối liên kết cục bộ

journal.cli.sol.help.command.link.set.label = đặt hoặc xóa nhãn do chủ của nhật ký gắn cho thiết bị đã ghép nối.

journal.cli.sol.help.command.link.status = báo trạng thái đăng ký thiết bị, trạng thái { $listen_ws }, số đường hầm đang mở và điểm cuối máy chủ chuyển tiếp.

journal.cli.sol.help.command.link.top.level.status = hiển thị trạng thái liên kết và phiên bản nhật ký từ xa đã ghi nhận

journal.cli.sol.help.command.link.unpair = thu hồi một thiết bị đã ghép nối. lần kết nối lại tiếp theo từ thiết bị đó sẽ lỗi ở bước bắt tay { $tls }.

journal.cli.sol.help.command.moved.navigate = đã chuyển sang `{ $command }`.

journal.cli.sol.help.command.settings.convey.status = hiển thị trạng thái mạng và URL trang tổng quan của { $convey }.

journal.cli.sol.help.command.settings.identity.set = cập nhật danh tính chủ của nhật ký.

journal.cli.sol.help.command.settings.identity.show = hiển thị cấu hình danh tính nhật ký.

journal.cli.sol.help.command.settings.keys.clear = xóa khóa API khỏi cấu hình nhật ký.

journal.cli.sol.help.command.settings.keys.set = đặt khóa API trong cấu hình nhật ký.

journal.cli.sol.help.command.settings.keys.show = hiển thị trạng thái khóa API đã cấu hình.

journal.cli.sol.help.command.settings.keys.validate = kiểm tra hợp lệ mọi khóa API đã cấu hình mà mặc định không lưu kết quả.

journal.cli.sol.help.command.settings.processing.set = đặt chế độ xử lý sau và thời gian xả.

journal.cli.sol.help.command.settings.processing.show = hiển thị cài đặt xử lý sau đang áp dụng.

journal.cli.sol.help.command.settings.show = hiển thị tóm tắt cài đặt nhật ký.

journal.cli.sol.help.command.settings.transcribe.set.backend = đặt backend chép lời.

journal.cli.sol.help.command.settings.transcribe.show = hiển thị cấu hình backend chép lời.

journal.cli.sol.help.command.speakers.attribute.segment = chạy gán người nói (lớp 1 đến 3) trên một đoạn.{ $line_break }{ $line_break }phân loại từng câu dựa trên nhận diện chủ của nhật ký, quy tắc cấu trúc,{ $line_break }và khớp mẫu giọng nói. có thể ghi { $labels_file }{ $line_break }và tích lũy mẫu giọng nói có độ tin cậy cao.

journal.cli.sol.help.command.speakers.backfill = chạy gán người nói trên mọi đoạn có vectơ nhúng.{ $line_break }{ $line_break }xử lý đoạn từ cũ nhất đến mới nhất để dựng dần mẫu giọng nói.{ $line_break }bỏ qua đoạn đã có { $labels_file } (chạy lại an toàn).

journal.cli.sol.help.command.speakers.backfill.last.seen = xử lý bù { $last_seen_field } trên các dòng siêu dữ liệu mẫu giọng nói hiện có.

journal.cli.sol.help.command.speakers.backfill.resume = tiếp tục một lượt xử lý bù gán người nói bị gián đoạn hoặc không thành công.

journal.cli.sol.help.command.speakers.backfill.status = hiển thị trạng thái của lượt xử lý bù gán người nói.

journal.cli.sol.help.command.speakers.bootstrap = khởi tạo mẫu giọng nói từ các đoạn một người nói.{ $line_break }{ $line_break }quét toàn bộ nhật ký tìm đoạn mà { $speakers_file } liệt kê đúng{ $line_break }một người nói. trong các đoạn đó, mọi vectơ nhúng không phải của chủ của nhật ký thuộc về{ $line_break }người nói đó. lưu làm mẫu giọng nói dùng tâm cụm chủ của nhật ký để{ $line_break }trừ giọng chủ.

journal.cli.sol.help.command.speakers.build.from.tags = dựng tâm cụm giọng nói của chủ của nhật ký từ các thẻ chủ được gắn thủ công và đã kiểm tra hợp lệ.

journal.cli.sol.help.command.speakers.confirm.owner = xác nhận đề xuất giọng nói của chủ của nhật ký trong trình duyệt.{ $line_break }{ $line_break }lệnh gốc { $confirm_verb } không lưu tâm cụm. xem lại và xác nhận đề xuất trong trình duyệt tại { $speakers_page }.

journal.cli.sol.help.command.speakers.correct = sửa ngay một lượt gán người nói.

journal.cli.sol.help.command.speakers.day.segments = liệt kê các đoạn cần xem lại người nói cho một ngày.

journal.cli.sol.help.command.speakers.detect = chạy nhận diện đề xuất giọng nói của chủ của nhật ký.

journal.cli.sol.help.command.speakers.discover = tìm các người nói chưa rõ lặp lại qua nhiều đoạn.

journal.cli.sol.help.command.speakers.dismiss.cluster = bỏ qua một cụm tìm được hiện tại khỏi danh sách hiển thị.

journal.cli.sol.help.command.speakers.dismissals = liệt kê kết quả đã gộp của các lượt bỏ qua cụm người nói.

journal.cli.sol.help.command.speakers.identify = xác định một cụm người nói chưa rõ đã tìm được.

journal.cli.sol.help.command.speakers.identify.operation = hiển thị một thao tác xác định người nói đã che nội dung.

journal.cli.sol.help.command.speakers.identify.operations = liệt kê các thao tác xác định người nói đã che nội dung.

journal.cli.sol.help.command.speakers.identify.undo = hoàn tác một thao tác xác định người nói đã ghi xong.

journal.cli.sol.help.command.speakers.keep.separate.list = liệt kê kết quả đã gộp của các khai báo giữ riêng người nói.

journal.cli.sol.help.command.speakers.link.import = liên kết tên người tham dự từ bản nhập làm tên khác cho thực thể hiện có.

journal.cli.sol.help.command.speakers.merge.names = gộp một biến thể tên người nói vào thực thể chuẩn.

journal.cli.sol.help.command.speakers.owner.ready = kiểm tra việc nhận diện giọng nói của chủ của nhật ký đã sẵn sàng hiển thị chưa.

journal.cli.sol.help.command.speakers.presence = hiển thị ai có mặt quanh một cụm giọng nói chưa rõ đã tìm được.

journal.cli.sol.help.command.speakers.propagate.correction = xem trước hoặc áp dụng nhân rộng bản sửa theo phạm vi.{ $line_break }{ $line_break }để đảo ngược, dùng cùng lệnh với hai mã người nói đổi chỗ cho nhau.

journal.cli.sol.help.command.speakers.rebuild.owner = dựng lại tâm cụm giọng nói của chủ của nhật ký từ các thẻ chủ được gắn thủ công hiện tại.

journal.cli.sol.help.command.speakers.reject.owner = từ chối bản đề xuất giọng nói của chủ của nhật ký đang hiển thị.

journal.cli.sol.help.command.speakers.repair = sửa tình trạng lẫn giọng nói ngoài { $person_type } mà không học lại từ phần đó.{ $line_break }{ $line_break }rà soát danh tính và mẫu giọng nói, gỡ phần mẫu giọng nói bị lẫn ngoài { $person_type },{ $line_break }và cập nhật nhãn đoạn bằng lượt gán mới theo trạng thái hiện tại.

journal.cli.sol.help.command.speakers.repair.resume = tiếp tục một thao tác sửa người nói bị gián đoạn hoặc không thành công.

journal.cli.sol.help.command.speakers.repair.status = hiển thị trạng thái thao tác sửa người nói.

journal.cli.sol.help.command.speakers.resolve.names = phân giải biến thể tên người nói bằng độ tương đồng mẫu giọng nói.{ $line_break }{ $line_break }so sánh tâm cụm mẫu giọng nói giữa mọi thực thể. các cặp có độ tương đồng{ $line_break }cosine > 0,90 được đánh dấu là cùng một người. các biến thể rõ ràng{ $line_break }(tên ngắn là từ đầu tiên của tên đầy đủ) sẽ tự gộp bằng cách thêm{ $line_break }tên ngắn làm tên khác cho thực thể chuẩn.

journal.cli.sol.help.command.speakers.seed.from.imports = tạo mẫu giọng nói ban đầu từ các đoạn nhập có bản chép lời đã gán người nói.{ $line_break }{ $line_break }quét các luồng nhập tìm đoạn có cả { $transcript_file }{ $line_break }(kèm nhãn người nói) lẫn vectơ nhúng âm thanh. khớp mỗi vectơ nhúng với một người nói{ $line_break }theo căn chỉnh thời gian, đối chiếu người nói với thực thể hiện có, và lưu{ $line_break }vectơ nhúng làm mẫu giọng nói kèm chốt kiểm tra lẫn giọng chủ của nhật ký.

journal.cli.sol.help.command.speakers.sentences = liệt kê mã câu cho một nguồn xem lại người nói.

journal.cli.sol.help.command.speakers.status = hiển thị trạng thái phân hệ người nói dạng { $json }.

journal.cli.sol.help.command.speakers.suggest = đề xuất cơ hội chọn lọc người nói.

journal.cli.sol.help.command.speakers.tag.owner = gắn thẻ một câu là giọng nói của chủ của nhật ký.

journal.cli.sol.help.command.speakers.wipe = chuyển mọi tệp giọng nói người nói trong nhật ký vào thùng rác.{ $line_break }{ $line_break }khi thiếu { $commit_flag }, lệnh in báo cáo những gì sẽ chuyển. với{ $line_break }{ $commit_flag }, lệnh chuyển tệp NPZ vectơ nhúng đoạn, nhãn/bản sửa người nói,{ $line_break }mẫu giọng nói theo thực thể, tâm cụm chủ của nhật ký, bản chụp đề xuất chủ của nhật ký{ $line_break }và nhóm đề xuất vào thùng rác, nơi vẫn khôi phục được trước khi{ $line_break }xóa hẳn. { $erase_flag } sẽ xóa hẳn ngay.{ $line_break }{ $line_break }kèm { $erase_flag }, { $from_backups_flag } cũng gỡ khỏi bản sao lưu của bạn và{ $line_break }{ $not_from_backups_flag } giữ lại ở đó. nếu không chọn cờ nào, cài đặt thùng rác{ $line_break }sẽ quyết định.

journal.cli.sol.help.command.status.top.level = hiển thị trạng thái mạng của nhật ký.

journal.cli.sol.help.command.thinking.clear.local.endpoint = xóa điểm cuối nhà cung cấp trên máy của riêng bạn.

journal.cli.sol.help.command.thinking.confidential.disable = tắt xử lý bảo mật.

journal.cli.sol.help.command.thinking.confidential.enable = bật xử lý bảo mật.

journal.cli.sol.help.command.thinking.confidential.recheck = kiểm tra lại xử lý bảo mật.

journal.cli.sol.help.command.thinking.confidential.status = hiển thị trạng thái xử lý bảo mật.

journal.cli.sol.help.command.thinking.keys.clear = xóa khóa AI khỏi cấu hình nhật ký.

journal.cli.sol.help.command.thinking.keys.set = đặt khóa AI trong cấu hình nhật ký.

journal.cli.sol.help.command.thinking.keys.show = hiển thị trạng thái khóa AI đã cấu hình.

journal.cli.sol.help.command.thinking.keys.validate = kiểm tra hợp lệ các khóa AI đã cấu hình.

journal.cli.sol.help.command.thinking.local.availability = hiển thị mô hình trên máy có sẵn hay không.

journal.cli.sol.help.command.thinking.local.bootstrap = bắt đầu thiết lập mô hình trên máy.

journal.cli.sol.help.command.thinking.local.bootstrap.cancel = hủy thiết lập mô hình trên máy.

journal.cli.sol.help.command.thinking.local.bootstrap.status = hiển thị trạng thái thiết lập trên máy.

journal.cli.sol.help.command.thinking.local.models = liệt kê các mô hình trên máy.

journal.cli.sol.help.command.thinking.local.readiness = hiển thị mức sẵn sàng của nhà cung cấp trên máy.

journal.cli.sol.help.command.thinking.local.status = hiển thị trạng thái nhà cung cấp trên máy.

journal.cli.sol.help.command.thinking.providers.set.active = đặt nhà cung cấp và mô hình dùng cho mọi lượt suy nghĩ.

journal.cli.sol.help.command.thinking.providers.show = hiển thị cấu hình nhà cung cấp.

journal.cli.sol.help.command.thinking.set.local.endpoint = đặt điểm cuối nhà cung cấp trên máy của riêng bạn.

journal.cli.sol.help.command.transcripts.read = đọc nội dung bản chép lời cho một ngày, đoạn hoặc khung giờ.

journal.cli.sol.help.command.transcripts.scan = liệt kê các khoảng phạm vi bản chép lời cho một ngày.

journal.cli.sol.help.command.transcripts.segments = liệt kê các đoạn của một ngày.

journal.cli.sol.help.command.transcripts.speakers = liệt kê các dòng sửa người nói cho một đoạn bản chép lời.

journal.cli.sol.help.command.transcripts.stats = hiển thị số lượng phạm vi bản chép lời hàng ngày cho một tháng.

journal.cli.sol.help.command.usage = Cách dùng: { $syntax }

journal.cli.sol.help.computer = máy tính này

journal.cli.sol.help.desc.about = hiển thị phiên bản và thông tin bản dựng nhật ký

journal.cli.sol.help.desc.call = gọi { $api_term } của ứng dụng journal (cho tập lệnh và quản trị)

journal.cli.sol.help.desc.import = nhập tệp hoặc tệp nén vào nhật ký của bạn

journal.cli.sol.help.desc.journal = khởi động, dừng, mở hoặc kiểm tra nhật ký trên máy tính này

journal.cli.sol.help.desc.link = ghép nối máy tính này làm thiết bị với nhật ký trên máy tính khác

journal.cli.sol.help.desc.mcp = kết nối tác nhân lập trình ({ $claude_code }, { $codex }, { $gemini_cli }) với nhật ký của bạn

journal.cli.sol.help.desc.skills = quản lý tệp skill tác nhân lập trình trên máy

journal.cli.sol.help.desc.status = hiển thị trạng thái mạng và ghép nối của nhật ký

journal.cli.sol.help.desc.update = kiểm tra và cài bản cập nhật { $solstone_name }

journal.cli.sol.help.journal = nhật ký của bạn

journal.cli.sol.help.operation = thao tác: { $operation }

journal.cli.sol.help.parameter = { $shape ->
   *[count] { $syntax } [đếm]
    [multiple] { $syntax } [nhiều giá trị]
    [multiple_count] { $syntax } [nhiều giá trị, đếm]
    [required] { $syntax } [bắt buộc]
    [required_count] { $syntax } [bắt buộc, đếm]
    [required_multiple] { $syntax } [bắt buộc, nhiều giá trị]
    [required_multiple_count] { $syntax } [bắt buộc, nhiều giá trị, đếm]
}

journal.cli.sol.help.parameter.default = { $shape ->
   *[plain] { $syntax } [mặc định: { $default_value }]
    [count] { $syntax } [mặc định: { $default_value }, đếm]
    [multiple] { $syntax } [mặc định: { $default_value }, nhiều giá trị]
    [multiple_count] { $syntax } [mặc định: { $default_value }, nhiều giá trị, đếm]
    [required] { $syntax } [bắt buộc, mặc định: { $default_value }]
    [required_count] { $syntax } [bắt buộc, mặc định: { $default_value }, đếm]
    [required_multiple] { $syntax } [bắt buộc, mặc định: { $default_value }, nhiều giá trị]
    [required_multiple_count] { $syntax } [bắt buộc, mặc định: { $default_value }, nhiều giá trị, đếm]
}

journal.cli.sol.help.parameter.default.flag = { $shape ->
   *[plain] { $syntax } [mặc định: { $default_value }, giá trị cờ: { $flag_value }]
    [count] { $syntax } [mặc định: { $default_value }, giá trị cờ: { $flag_value }, đếm]
    [multiple] { $syntax } [mặc định: { $default_value }, giá trị cờ: { $flag_value }, nhiều giá trị]
    [multiple_count] { $syntax } [mặc định: { $default_value }, giá trị cờ: { $flag_value }, nhiều giá trị, đếm]
    [required] { $syntax } [bắt buộc, mặc định: { $default_value }, giá trị cờ: { $flag_value }]
    [required_count] { $syntax } [bắt buộc, mặc định: { $default_value }, giá trị cờ: { $flag_value }, đếm]
    [required_multiple] { $syntax } [bắt buộc, mặc định: { $default_value }, giá trị cờ: { $flag_value }, nhiều giá trị]
    [required_multiple_count] { $syntax } [bắt buộc, mặc định: { $default_value }, giá trị cờ: { $flag_value }, nhiều giá trị, đếm]
}

journal.cli.sol.help.parameter.flag = { $shape ->
   *[plain] { $syntax } [giá trị cờ: { $flag_value }]
    [count] { $syntax } [giá trị cờ: { $flag_value }, đếm]
    [multiple] { $syntax } [giá trị cờ: { $flag_value }, nhiều giá trị]
    [multiple_count] { $syntax } [giá trị cờ: { $flag_value }, nhiều giá trị, đếm]
    [required] { $syntax } [bắt buộc, giá trị cờ: { $flag_value }]
    [required_count] { $syntax } [bắt buộc, giá trị cờ: { $flag_value }, đếm]
    [required_multiple] { $syntax } [bắt buộc, giá trị cờ: { $flag_value }, nhiều giá trị]
    [required_multiple_count] { $syntax } [bắt buộc, giá trị cờ: { $flag_value }, nhiều giá trị, đếm]
}

journal.cli.sol.help.section.arguments = đối số:

journal.cli.sol.help.section.commands = lệnh:

journal.cli.sol.help.section.options = tùy chọn:

journal.cli.sol.help.title = { $solstone_name }: nhật ký của bạn, từ dòng lệnh

journal.cli.sol.help.tools = công cụ

journal.cli.sol.import.already.started = đã bắt đầu rồi{ $line_break }

journal.cli.sol.import.argument.media = thiếu các đối số bắt buộc: media

journal.cli.sol.import.argument.unexpected = đối số không mong đợi: { $arguments }

journal.cli.sol.import.argument.unknown = đối số không nhận diện được: { $token }

journal.cli.sol.import.duplicate.entries = { $entries_quantity ->
   *[other] { $solstone_import }: đã nhập vào ngày { $date } ({ $entries } mục); bỏ qua
}

journal.cli.sol.import.duplicate.entries.literal = { $solstone_import }: đã nhập vào ngày { $date } ({ $entries } mục); bỏ qua{ $line_break }

journal.cli.sol.import.duplicate.entries.literal.unknown = { $solstone_import }: đã nhập vào ngày không rõ ({ $entries } mục); bỏ qua{ $line_break }

journal.cli.sol.import.duplicate.entries.unknown = { $entries_quantity ->
   *[other] { $solstone_import }: đã nhập vào ngày không rõ ({ $entries } mục); bỏ qua
}

journal.cli.sol.import.duplicate.imported = { $solstone_import }: đã nhập vào ngày { $date }; bỏ qua{ $line_break }

journal.cli.sol.import.duplicate.imported.unknown = { $solstone_import }: đã nhập vào ngày không rõ; bỏ qua{ $line_break }

journal.cli.sol.import.duplicate.skipping = { $solstone_import }: bản nhập trùng; bỏ qua{ $line_break }

journal.cli.sol.import.duplicate.staged = { $solstone_import }: đã chuẩn bị với mã { $import_id }; bỏ qua{ $line_break }

journal.cli.sol.import.duplicate.staged.unknown = { $solstone_import }: đã chuẩn bị với mã không rõ; bỏ qua{ $line_break }

journal.cli.sol.import.help = cách dùng: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }nhập tệp phương tiện qua nhật ký{ $line_break }

journal.cli.sol.import.host.guidance.v2 = `{ $auto } { $guidance }` không được hỗ trợ. hãy dùng `{ $timestamp }`.

journal.cli.sol.import.host.option = `{ $option }` chỉ dùng được với `{ $solstone_journal_importer }` trên thiết bị chứa nhật ký của bạn.

journal.cli.sol.import.journal.unreachable = { $solstone_import }: không kết nối được tới nhật ký. khởi động bằng '{ $solstone_journal_up }' rồi thử lại.{ $line_break }

journal.cli.sol.import.notice.failed = không hiện được lưu ý ngày nhập: { $error }

journal.cli.sol.import.queued = đã xếp hàng xử lý{ $line_break }

journal.cli.sol.import.response.malformed = { $solstone_import }: không đọc được phản hồi của nhật ký{ $line_break }

journal.cli.sol.import.size.failed = không hiện được kích thước bản nhập: { $error }

journal.cli.sol.import.size.skipped = bỏ qua { $skipped }{ $line_break }

journal.cli.sol.import.size.total = { $recordings_quantity ->
   *[other] { $recordings } bản ghi âm/hình trên { $days_quantity ->
        *[other] { $days } ngày
    }
}

journal.cli.sol.import.stage.failed = { $solstone_import }: không chuẩn bị được bản nhập: { $error }{ $line_break }

journal.cli.sol.import.staged.failed = { $solstone_import }: đã chuẩn bị { $staged_path } nhưng chưa xếp hàng xử lý: { $error }{ $line_break }

journal.cli.sol.import.staged.malformed = { $solstone_import }: đã chuẩn bị { $staged_path } nhưng chưa xếp hàng xử lý: không đọc được phản hồi của nhật ký{ $line_break }

journal.cli.sol.import.staged.path = đã chuẩn bị { $path }{ $line_break }

journal.cli.sol.import.staged.timestamp = dấu thời gian { $timestamp }{ $line_break }

journal.cli.sol.import.staged.unreachable = { $solstone_import }: đã chuẩn bị { $staged_path } nhưng chưa xếp hàng xử lý: không kết nối được tới nhật ký{ $line_break }

journal.cli.sol.import.task.queued = đã xếp hàng tác vụ xử lý { $task_id }{ $line_break }

journal.cli.sol.import.task.started = đã bắt đầu là tác vụ { $task_id }{ $line_break }

journal.cli.sol.import.usage.error = cách dùng: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }nhập tệp phương tiện qua nhật ký{ $line_break }{ $solstone_import }: lỗi: { $error }{ $line_break }

journal.cli.sol.journal.facet.delete.yes = lỗi: cần có { $yes } để xóa một khía cạnh.

journal.cli.sol.journal.retention.older = nhật ký đang chạy của bạn cũ hơn lệnh này nên chưa thay đổi gì. khởi động lại nhật ký trên máy tính chạy nhật ký đó rồi thử lại. nếu vẫn thấy thông báo này, phiên bản trên máy đó cũng cũ nên hãy cập nhật { $brand } ở đó và khởi động lại nhật ký một lần nữa.

journal.cli.sol.launcher.cycle.mac = { $solstone_name }: gặp vòng lặp liên kết tượng trưng của trình khởi chạy gốc. hãy cài lại ứng dụng journal.

journal.cli.sol.launcher.cycle.unix = { $solstone_name }: gặp vòng lặp liên kết tượng trưng của trình khởi chạy gốc. hãy cài lại { $solstone_name } và { $sibling }.

journal.cli.sol.launcher.dangling.mac = { $solstone_name }: liên kết tượng trưng của trình khởi chạy gốc bị đứt: { $path }. hãy cài lại ứng dụng journal.

journal.cli.sol.launcher.dangling.unix = { $solstone_name }: liên kết tượng trưng của trình khởi chạy gốc bị đứt: { $path }. hãy cài lại { $solstone_name } và { $sibling }.

journal.cli.sol.launcher.executable.mac = { $solstone_name }: tệp cùng cấp gốc { $sibling } không có quyền chạy: { $path }. hãy cài lại ứng dụng journal.

journal.cli.sol.launcher.executable.unix = { $solstone_name }: tệp cùng cấp gốc { $sibling } không có quyền chạy: { $path }. hãy cài lại { $solstone_name } và { $sibling }.

journal.cli.sol.launcher.missing.mac = { $solstone_name }: thiếu tệp cùng cấp gốc { $sibling }: { $path }. hãy cài lại ứng dụng journal.

journal.cli.sol.launcher.missing.unix = { $solstone_name }: thiếu tệp cùng cấp gốc { $sibling }: { $path }. hãy cài lại { $solstone_name } và { $sibling }.

journal.cli.sol.link.argument.expected = đối số { $option }: cần một đối số

journal.cli.sol.link.argument.unrecognized = đối số không nhận diện được: { $unknown }

journal.cli.sol.link.bundle.chain.empty = { $chain_pem } không chứa chứng chỉ nào

journal.cli.sol.link.bundle.chain.incomplete = { $chain_pem } chứa một chứng chỉ chưa hoàn chỉnh

journal.cli.sol.link.bundle.endpoint.ip = điểm cuối { $lan } thiếu ip

journal.cli.sol.link.bundle.endpoint.port = điểm cuối { $lan } có cổng không hợp lệ

journal.cli.sol.link.bundle.endpoints.list = { $local_endpoints } trong { $peer_json } phải là danh sách

journal.cli.sol.link.bundle.endpoints.objects = các mục { $local_endpoints } trong { $peer_json } phải là đối tượng

journal.cli.sol.link.bundle.exists = đường dẫn thông tin xác thực đã tồn tại: { $path }. gỡ bỏ rồi chạy lại nếu đang ghép nối lại.

journal.cli.sol.link.bundle.exists.spent = đường dẫn thông tin xác thực đã tồn tại: { $path }. mã ghép nối đã được dùng rồi; tạo mã mới rồi chạy lại sau khi gỡ bỏ đường dẫn đó.

journal.cli.sol.link.bundle.files.incomplete = bộ tệp gói thông tin xác thực chưa đầy đủ

journal.cli.sol.link.bundle.files.missing = thiếu tệp gói { $pl }: { $paths }

journal.cli.sol.link.bundle.home.missing = không phân giải được thư mục chính cho thông tin xác thực ghép nối của thiết bị này.

journal.cli.sol.link.bundle.invalid = gói ghép nối không hợp lệ cho nhãn '{ $label }' tại { $path }: { $error }. chạy `{ $solstone_link_join }` để ghép nối thiết bị này.

journal.cli.sol.link.bundle.multiple = tìm thấy nhiều gói ghép nối: { $labels }. truyền { $label } để chọn một gói.

journal.cli.sol.link.bundle.none = không tìm thấy gói ghép nối nào dưới { $path }. chạy `{ $solstone_link_join }` để ghép nối thiết bị này.

journal.cli.sol.link.bundle.path.missing = không tìm thấy gói { $pl }: { $path }

journal.cli.sol.link.bundle.peer.invalid = { $peer_json } không hợp lệ trong { $path }: { $error }

journal.cli.sol.link.confirm.done = dấu nhận biết của nhật ký đã được xác nhận rồi. không cần làm gì thêm.{ $line_break }

journal.cli.sol.link.confirm.error = { $solstone_link_confirm }: lỗi: { $error }{ $line_break }

journal.cli.sol.link.confirm.help = cách dùng: { $solstone_link_confirm_h_label_ }{ $line_break }{ $line_break }xác nhận dấu nhận biết của nhật ký cho liên kết đang chờ.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $h_help }{ $space_5 }hiển thị trợ giúp này rồi thoát{ $line_break }{ $label_label }{ $space_2 }nhãn gói ghép nối (mặc định là liên kết duy nhất đã ghép nối){ $line_break }{ $mark_mark }{ $space_4 }hai từ của dấu nhận biết hiện trên trang kết nối mạng của nhật ký.{ $line_break }{ $space_17 }cần dùng khi không có terminal để hỏi bạn.{ $line_break }

journal.cli.sol.link.confirm.success = đã ghép nối.{ $line_break }

journal.cli.sol.link.confirm.usage.error = cách dùng: { $solstone_link_confirm_h_label_ }{ $line_break }{ $solstone_link_confirm }: lỗi: { $error }{ $line_break }

journal.cli.sol.link.held = đang chờ bạn xác nhận dấu nhận biết của nhật ký. những gì đang chờ sẽ không đi vào nhật ký cho đến khi bạn xác nhận.{ $line_break }khi sẵn sàng, chạy: { $solstone_link_confirm } { $label_1 } { $label }{ $line_break }

journal.cli.sol.link.join.code.insecure = liên kết này dùng địa chỉ máy chủ chuyển tiếp không có HTTPS. lấy liên kết ghép nối mới từ nhật ký của bạn.

journal.cli.sol.link.join.code.invalid = mã ghép nối không đúng định dạng chấp nhận được. dùng liên kết ghép nối dạng { $https_go_solstone_app_p }... từ '{ $solstone_call_link_pair }'.

journal.cli.sol.link.join.code.malformed = liên kết ghép nối sai định dạng. dùng đầy đủ giá trị { $https_go_solstone_app_p }... từ đầu ra ghép nối.

journal.cli.sol.link.join.code.nonlocal = liên kết ghép nối trỏ tới địa chỉ bên ngoài mạng cục bộ mà bên tham gia này sẽ gọi kết nối.

journal.cli.sol.link.join.help = cách dùng: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $h_help }{ $space_5 }hiển thị trợ giúp này rồi thoát{ $line_break }{ $home_home }{ $space_4 }{ $url } gốc của bên nhận{ $line_break }{ $code_code }{ $space_4 }{ $url } liên kết ghép nối{ $line_break }{ $as_as_role }{ $space_3 }thẻ không bắt buộc khi tham gia{ $line_break }{ $label_label }{ $space_2 }nhãn thông tin xác thực trên máy (mặc định là tên máy này){ $line_break }{ $mark_mark }{ $space_4 }hai từ của dấu nhận biết hiện trên trang kết nối mạng của nhật ký.{ $line_break }{ $space_17 }cần dùng khi không có terminal để hỏi bạn.{ $line_break }

journal.cli.sol.link.join.invalid.role = vai trò không hợp lệ; cần một trong các giá trị: { $phone }, { $observer }{ $line_break }

journal.cli.sol.link.join.lock.error = { $solstone_link_join }: lỗi: { $err }{ $line_break }

journal.cli.sol.link.join.paired = đã ghép nối.{ $line_break }thông tin xác thực: { $path }{ $line_break }

journal.cli.sol.link.join.pairing.unavailable = điểm nối ghép nối không có sẵn.{ $line_break }

journal.cli.sol.link.join.required.code = thiếu các đối số bắt buộc: { $code }

journal.cli.sol.link.join.response.large = phản hồi ghép nối { $local_endpoints } quá lớn.{ $line_break }

journal.cli.sol.link.join.scope = { $join } và { $confirm } chỉ dùng kết nối kiểu cũ. hãy dùng liên kết ghép nối cho ứng dụng cũ từ nhật ký của bạn.

journal.cli.sol.link.join.target.host = đích liên kết ghép nối thiếu tên máy chủ.

journal.cli.sol.link.join.target.port = đích liên kết ghép nối thiếu cổng cụ thể.

journal.cli.sol.link.join.usage.error = cách dùng: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $solstone_link_join }: lỗi: { $error }{ $line_break }

journal.cli.sol.link.label.character = { $label } chỉ được gồm chữ cái, số, '-', '_' và '.'

journal.cli.sol.link.label.empty = { $label } không được để trống

journal.cli.sol.link.label.length = { $label } phải tối đa 80 ký tự

journal.cli.sol.link.label.separator = { $label } không được chứa dấu phân cách đường dẫn

journal.cli.sol.link.label.start = { $label } không được bắt đầu bằng '.'

journal.cli.sol.link.label.traversal = { $label } không được chứa '..'

journal.cli.sol.link.mark.ask.identified = có khớp với nhật ký của bạn không? gõ { $yes } hoặc { $no }:

journal.cli.sol.link.mark.ask.unavailable = gõ { $continue } để vẫn ghép nối, hoặc { $cancel } để dừng:

journal.cli.sol.link.mark.confirm.cancel = đã hủy ghép nối. lấy liên kết ghép nối mới từ nhật ký của bạn và chạy lại { $solstone_link_join } khi sẵn sàng.{ $line_break }

journal.cli.sol.link.mark.confirm.mismatch = chưa ghép nối.{ $line_break }bạn báo dấu nhận biết này không khớp với dấu nhận biết trên nhật ký nên máy tính này chưa được ghép nối. có thể bạn đã dán nhầm liên kết, hoặc có gì đó chưa đúng. lấy liên kết ghép nối mới từ nhật ký và chạy lại { $solstone_link_join }, hoặc gửi email tới { $support_solstone_app } để sol pbc hỗ trợ.{ $line_break }

journal.cli.sol.link.mark.confirm.terminal = { $solstone_link_confirm } không hỏi bạn về dấu nhận biết của nhật ký ở đây được. hãy chạy trong terminal, hoặc truyền hai từ của dấu nhận biết bằng { $mark_word_word }.{ $line_break }

journal.cli.sol.link.mark.confirm.unavailable = máy tính này không tính ra được dấu nhận biết của nhật ký nên không đối chiếu được hai từ bạn nhập. đang chờ bạn xác nhận dấu nhận biết của nhật ký. những gì đang chờ sẽ không đi vào nhật ký cho đến khi bạn xác nhận. chạy { $solstone_link_confirm } trong terminal để tự quyết định.{ $line_break }

journal.cli.sol.link.mark.confirm.wrong = chưa ghép nối.{ $line_break }hai từ của dấu nhận biết mà bạn nhập không khớp với dấu nhận biết của nhật ký nên máy tính này chưa được ghép nối. kiểm tra lại hai từ, lấy liên kết ghép nối mới từ nhật ký và chạy lại { $solstone_link_join }.{ $line_break }

journal.cli.sol.link.mark.join.cancel = đã hủy ghép nối. chưa có gì mà máy tính này đang giữ bị gửi tới nhật ký đó qua liên kết này. lấy liên kết ghép nối mới từ nhật ký và chạy lại { $solstone_link_join } khi sẵn sàng.{ $line_break }

journal.cli.sol.link.mark.join.mismatch = chưa ghép nối.{ $line_break }bạn báo dấu nhận biết này không khớp với dấu nhận biết trên nhật ký nên máy tính này chưa được ghép nối, và chưa có gì mà máy tính này đang giữ bị gửi tới nhật ký đó qua liên kết này. có thể bạn đã dán nhầm liên kết, hoặc có gì đó chưa đúng. lấy liên kết ghép nối mới từ nhật ký và chạy lại { $solstone_link_join }, hoặc gửi email tới { $support_solstone_app } để sol pbc hỗ trợ.{ $line_break }

journal.cli.sol.link.mark.join.unverifiable = không xác minh được.{ $line_break }máy tính này không tính ra được dấu nhận biết của nhật ký nên không đối chiếu được hai từ bạn nhập. máy tính này chưa được ghép nối, và chưa có gì mà máy tính này đang giữ bị gửi tới nhật ký đó qua liên kết này. lấy liên kết ghép nối mới từ nhật ký và chạy { $solstone_link_join } trong terminal để tự quyết định.{ $line_break }

journal.cli.sol.link.mark.join.wrong = chưa ghép nối.{ $line_break }hai từ của dấu nhận biết mà bạn nhập không khớp với dấu nhận biết của nhật ký nên máy tính này chưa được ghép nối, và chưa có gì mà máy tính này đang giữ bị gửi tới nhật ký đó qua liên kết này. kiểm tra lại hai từ, lấy liên kết ghép nối mới từ nhật ký và chạy lại { $solstone_link_join }.{ $line_break }

journal.cli.sol.link.mark.prompt.identified = còn một bước nữa: kiểm tra dấu nhận biết của nhật ký.{ $line_break }{ $line_break }{ $space_2 }dấu nhận biết của nhật ký: { $spoken }{ $line_break }{ $line_break }nhật ký của bạn hiển thị đúng dấu nhận biết này trên trang kết nối mạng. cả hai phải khớp hoàn toàn.{ $line_break }có khớp với nhật ký của bạn không? gõ { $yes } hoặc { $no }:{ $line_break }

journal.cli.sol.link.mark.prompt.unavailable = còn một bước nữa: kiểm tra dấu nhận biết của nhật ký.{ $line_break }{ $line_break }{ $space_2 }dấu nhận biết của nhật ký: hiện không có sẵn{ $line_break }{ $line_break }không xác minh được.{ $line_break }máy tính này không tính ra được dấu nhận biết của nhật ký nên không có gì để đối chiếu. chỉ gõ { $continue } nếu bạn chắc chắn liên kết đến từ nhật ký của bạn.{ $line_break }gõ { $continue } để vẫn ghép nối, hoặc { $cancel } để dừng:{ $line_break }

journal.cli.sol.link.mark.terminal.required = { $solstone_link_join } không hỏi bạn về dấu nhận biết của nhật ký ở đây được. hãy chạy trong terminal, hoặc truyền hai từ của dấu nhận biết bằng { $mark_word_word }.{ $line_break }

journal.cli.sol.link.mark.usage = nhập hai từ trong dấu nhận biết của nhật ký, ví dụ { $mark_bramble_quokka }.{ $line_break }

journal.cli.sol.link.open.error = { $solstone_link_open }: lỗi: { $error }{ $line_break }

journal.cli.sol.link.open.failed = không lấy được liên kết trình duyệt từ { $solstone_link_serve }. thử lại.{ $line_break }

journal.cli.sol.link.open.help = cách dùng: { $solstone_link_open_usage }{ $line_break }{ $line_break }mở nhật ký đang phục vụ trong trình duyệt của bạn.{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $path_arg }{ $space_13 }trang cần mở (mặc định: { $slash }){ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $h_help }{ $space_5 }hiển thị trợ giúp này rồi thoát{ $line_break }{ $label_label }{ $space_2 }nhãn gói ghép nối (mặc định là liên kết duy nhất đã ghép nối){ $line_break }

journal.cli.sol.link.open.manual = mở liên kết này trong trình duyệt trong vòng 30 giây. liên kết chỉ dùng một lần:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.manual.open = mở liên kết này trong trình duyệt:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.old.serve = liên kết này đang do một phiên bản cũ hơn phục vụ. khởi động lại { $solstone_link_serve }, rồi thử lại.{ $line_break }

journal.cli.sol.link.open.opened = đã mở nhật ký trong trình duyệt của bạn.{ $line_break }

journal.cli.sol.link.open.path.invalid = { $path } phải bắt đầu bằng { $slash }

journal.cli.sol.link.open.stopped = liên kết này chưa được phục vụ. khởi động bằng { $solstone_link_serve }, rồi thử lại.{ $line_break }

journal.cli.sol.link.open.unverified = không xác nhận được tài khoản của bạn đang phục vụ liên kết này nên chưa yêu cầu liên kết trình duyệt.{ $line_break }

journal.cli.sol.link.open.usage.error = cách dùng: { $solstone_link_open_usage }{ $line_break }{ $solstone_link_open }: lỗi: { $error }{ $line_break }

journal.cli.sol.link.pair.closed = không ghép nối được: hiện không có mã ghép nối nào còn hiệu lực. tạo mã ghép nối mới rồi thử lại.

journal.cli.sol.link.pair.enrollment = máy chủ chuyển tiếp đã từ chối đăng ký thiết bị ({ $endpoint } { $http } { $status }).

journal.cli.sol.link.pair.failed = không ghép nối được ({ $code }). tạo mã ghép nối mới rồi thử lại.

journal.cli.sol.link.pair.listener = không kết nối được tới cổng chờ kết nối ghép nối.

journal.cli.sol.link.pair.rejected = không ghép nối được ({ $http } { $status }): hiện không có mã ghép nối nào còn hiệu lực hoặc mã đã được dùng.

journal.cli.sol.link.relay.abnormal = kết nối máy chủ chuyển tiếp đã đóng bất thường. thử lại hoặc dùng { $direct } trên { $lan_vpn }.

journal.cli.sol.link.relay.closed = hiện không có mã ghép nối nào còn hiệu lực trên máy chủ chuyển tiếp. chạy lại { $solstone_link_join } bằng mã mới.

journal.cli.sol.link.relay.offline = máy chủ chuyển tiếp báo nhật ký của bạn đang ngoại tuyến. khởi động nhật ký hoặc dùng { $direct } trên lan/vpn.

journal.cli.sol.link.relay.overflow = máy chủ chuyển tiếp tạm thời quá tải. thử lại hoặc dùng { $direct } trên { $lan_vpn }.

journal.cli.sol.link.relay.stalled = kết nối máy chủ chuyển tiếp bị đứng. thử lại hoặc dùng { $direct } trên { $lan_vpn }.

journal.cli.sol.link.relay.unauthorized = máy chủ chuyển tiếp đã từ chối token thiết bị này. chạy lại { $solstone_link_join } cho thiết bị này.

journal.cli.sol.link.relay.unknown = máy chủ chuyển tiếp không biết nhật ký này. chạy lại { $solstone_link_join }.

journal.cli.sol.link.relay.unpaid = máy chủ chuyển tiếp đã từ chối kết nối. nếu kết nối trực tiếp được tới nhật ký của bạn, chuyển sang { $direct }.

journal.cli.sol.link.relay.upgrade = máy chủ chuyển tiếp đã từ chối nâng cấp WebSocket. kiểm tra { $relay_url } rồi thử lại.

journal.cli.sol.link.response.attestation = phản hồi ghép nối thiếu { $home_attestation }

journal.cli.sol.link.response.cert = phản hồi ghép nối thiếu { $client_cert }

journal.cli.sol.link.response.chain = phản hồi ghép nối thiếu { $ca_chain }

journal.cli.sol.link.response.endpoints = { $local_endpoints } trong phản hồi ghép nối phải là mảng.

journal.cli.sol.link.response.instance = phản hồi ghép nối thiếu { $instance_id }

journal.cli.sol.link.response.key = phản hồi ghép nối thiếu khóa máy khách đã tạo

journal.cli.sol.link.serve.bind.failed = không gắn cổng được { $value_127_0_0_1 }{ $port }: lỗi gắn cổng

journal.cli.sol.link.serve.bind.in.use = không gắn cổng được { $value_127_0_0_1 }{ $port }: địa chỉ đang được dùng. có thể một lệnh `{ $solstone_link_serve }` khác hoặc Convey đang dùng cổng đó.

journal.cli.sol.link.serve.bridge.failed = không thiết lập được cầu nối liên kết gốc trước khi phục vụ. hãy cài lại { $solstone_core } rồi thử lại.

journal.cli.sol.link.serve.credentials.invalid = thông tin xác thực liên kết không hợp lệ. chạy { $solstone_link_join } trước { $solstone_link_serve }.

journal.cli.sol.link.serve.endpoint.failed = không tạo được điểm cuối riêng cho liên kết này nên { $solstone_link_serve } chưa khởi động. thử lại sau một lát.

journal.cli.sol.link.serve.endpoint.in.use = một { $solstone_link_serve } khác đang chạy cho liên kết này rồi. dừng lại, rồi thử lại.

journal.cli.sol.link.serve.forward.direct = đang chuyển tiếp { $value_127_0_0_1 }{ $port } -> { $mark } qua kết nối trực tiếp{ $line_break }

journal.cli.sol.link.serve.forward.direct.unnamed = đang chuyển tiếp { $value_127_0_0_1 }{ $port } -> nhật ký của bạn qua kết nối trực tiếp{ $line_break }

journal.cli.sol.link.serve.forward.either = đang chuyển tiếp { $value_127_0_0_1 }{ $port } -> { $mark } qua kết nối trực tiếp hoặc máy chủ chuyển tiếp{ $line_break }

journal.cli.sol.link.serve.forward.either.unnamed = đang chuyển tiếp { $value_127_0_0_1 }{ $port } -> nhật ký của bạn qua kết nối trực tiếp hoặc máy chủ chuyển tiếp{ $line_break }

journal.cli.sol.link.serve.forward.relay = đang chuyển tiếp { $value_127_0_0_1 }{ $port } -> { $mark } chỉ qua máy chủ chuyển tiếp{ $line_break }

journal.cli.sol.link.serve.forward.relay.unnamed = đang chuyển tiếp { $value_127_0_0_1 }{ $port } -> nhật ký của bạn chỉ qua máy chủ chuyển tiếp{ $line_break }

journal.cli.sol.link.serve.help.access = cách dùng: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $open_usage }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $h_help }{ $space_12 }hiển thị trợ giúp này rồi thoát{ $line_break }{ $label_label }{ $space_9 }nhãn gói ghép nối{ $line_break }{ $port_port }{ $space_11 }cổng loopback để phục vụ (mặc định: 5015){ $line_break }{ $relay_url_relay_url }{ $line_break }{ $space_24 }ghi đè { $url } máy chủ chuyển tiếp{ $line_break }{ $direct }{ $space_14 }chỉ trực tiếp: kết nối tới nhật ký qua kết nối{ $line_break }{ $space_24 }trực tiếp, không qua máy chủ chuyển tiếp. dùng khi{ $line_break }{ $space_24 }kết nối trực tiếp được (cùng mạng/vpn) để khỏi{ $line_break }{ $space_24 }phụ thuộc máy chủ chuyển tiếp.{ $line_break }{ $relay_only }{ $space_10 }chỉ qua máy chủ chuyển tiếp: kết nối tới nhật ký qua{ $line_break }{ $space_24 }máy chủ chuyển tiếp, không bao giờ thử trực tiếp.{ $line_break }{ $space_24 }dùng khi không được thử kết nối trực tiếp, dù nhật ký{ $line_break }{ $space_24 }kết nối được trên mạng cục bộ.{ $line_break }{ $open }{ $space_16 }mở quyền truy cập: mọi tài khoản trên máy tính này{ $line_break }{ $space_24 }đều dùng được cổng. khi không dùng cờ này, { $solstone_link_serve }{ $line_break }{ $space_24 }chỉ trả lời tài khoản của bạn: lệnh { $solstone }{ $line_break }{ $space_24 }qua điểm cuối riêng, và trình duyệt{ $line_break }{ $space_24 }qua { $solstone_link_open }.{ $line_break }

journal.cli.sol.link.serve.mark.unnamed = gói ghép nối này không có mã định danh nhật ký nên không đặt tên được. chạy lại { $solstone_link_join }.{ $line_break }

journal.cli.sol.link.serve.policy.conflict = đối số { $direct }: không được dùng cùng đối số { $relay_only }

journal.cli.sol.link.serve.port.invalid = đối số { $port }: giá trị số nguyên không hợp lệ: '{ $value }'

journal.cli.sol.link.serve.port.range = { $port } phải nằm trong khoảng 1 đến 65535

journal.cli.sol.link.serve.private = cổng này chỉ trả lời tài khoản của bạn. để mở nhật ký trong trình duyệt, chạy { $solstone_link_open }.

journal.cli.sol.link.serve.runtime.unavailable = môi trường chạy liên kết gốc không có sẵn. hãy cài lại { $solstone_core } rồi thử lại.

journal.cli.sol.link.serve.unavailable = điểm nối phục vụ liên kết không có sẵn.{ $line_break }

journal.cli.sol.link.serve.usage.error = cách dùng: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $line_break }{ $solstone_link_serve }: lỗi: { $error }{ $line_break }

journal.cli.sol.link.serve.warning = cảnh báo: chỉ dùng khi phát triển trên hệ thống tin cậy.{ $line_break }cầu nối này cấp cho bên gọi cục bộ toàn bộ quyền { $api } nhật ký của chủ của nhật ký đã ghép nối.{ $line_break }chỉ chạy khi bạn tin cậy mọi phần mềm đang chạy trên hệ thống này.

journal.cli.sol.link.sighting.certainty = { $line_break }{ $line_break }cách này kém chắc chắn hơn kết nối trực tiếp.

journal.cli.sol.link.sighting.claim.unshown = nơi phản hồi:    { $space_2 }không hiển thị được danh tính tự khai (tự khai, chưa xác minh)

journal.cli.sol.link.sighting.claimed = nơi phản hồi:    { $space_2 }{ $spoken } (tự khai, chưa xác minh)

journal.cli.sol.link.sighting.direct = gặp nhật ký không rõ tại { $addr }:

journal.cli.sol.link.sighting.journal = nhật ký của bạn:{ $space_3 }{ $spoken }

journal.cli.sol.link.sighting.no.identity = nơi phản hồi:    { $space_2 }không trình danh tính

journal.cli.sol.link.sighting.relay = gặp nhật ký không rõ qua máy chủ chuyển tiếp:

journal.cli.sol.link.sighting.reset = { $line_break }{ $line_break }nếu gần đây bạn đã đặt lại nhật ký, hãy ghép nối lại thiết bị này.

journal.cli.sol.link.status.access.open = quyền truy cập: mọi tài khoản trên máy tính này; điểm cuối riêng tại { $endpoint }{ $line_break }

journal.cli.sol.link.status.access.private = quyền truy cập: chỉ tài khoản của bạn, tại { $endpoint }{ $line_break }

journal.cli.sol.link.status.error = { $solstone_link_status }: lỗi: { $error }{ $line_break }

journal.cli.sol.link.status.help = cách dùng: { $solstone_link_status_h_label_l }{ $line_break }{ $line_break }hiển thị trạng thái liên kết và phiên bản nhật ký từ xa đã ghi nhận.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $h_help }{ $space_5 }hiển thị trợ giúp này rồi thoát{ $line_break }{ $label_label }{ $space_2 }nhãn gói ghép nối (mặc định là liên kết duy nhất đã ghép nối){ $line_break }

journal.cli.sol.link.status.label = nhãn: { $label }{ $line_break }

journal.cli.sol.link.status.live = trạng thái: { $state }{ $line_break }

journal.cli.sol.link.status.persist.warning = cảnh báo: có thể chưa lưu được các thay đổi kết nối. giữ nguyên thông tin xác thực; trạng thái trước đó có thể vẫn còn trên ổ đĩa.{ $line_break }

journal.cli.sol.link.status.stopped = trạng thái: đã dừng{ $line_break }

journal.cli.sol.link.status.unverified = trạng thái: chưa xác minh: có tiến trình ở điểm cuối riêng nhưng không xác nhận được là của bạn{ $line_break }

journal.cli.sol.link.status.usage.error = cách dùng: { $solstone_link_status_h_label_l }{ $line_break }{ $solstone_link_status }: lỗi: { $error }{ $line_break }

journal.cli.sol.link.status.version.fresh = phiên bản nhật ký: { $version }{ $line_break }

journal.cli.sol.link.status.version.last = phiên bản nhật ký: { $version } (lần cuối được biết){ $line_break }

journal.cli.sol.link.status.version.unknown = phiên bản nhật ký: không rõ{ $line_break }

journal.cli.sol.link.transport.credential = thông tin xác thực liên kết không hợp lệ. chạy lại { $solstone_link_join } cho thiết bị này.

journal.cli.sol.link.transport.enroll.rejected = máy chủ chuyển tiếp từ chối đăng ký thiết bị với { $http } { $status }. chạy lại { $solstone_link_join } nếu chứng thực của gói ghép nối đã cũ.

journal.cli.sol.link.transport.enrollment = không dùng được thông tin xác thực liên kết hoặc không đăng ký được thiết bị với máy chủ chuyển tiếp. chạy lại { $solstone_link_join } nếu thử lại không khắc phục được.

journal.cli.sol.link.transport.framing = không đóng khung được luồng { $spl } khi phục vụ. thử lại; nếu còn lặp lại thì ghép nối lại.

journal.cli.sol.link.transport.http = không phân tích cú pháp được phản hồi nhật ký qua liên kết. cập nhật cả hai bên hoặc thử lại.

journal.cli.sol.link.transport.io = lỗi I/O truyền tải liên kết khi phục vụ. kiểm tra nhật ký có kết nối được qua { $lan_vpn } hoặc máy chủ chuyển tiếp không, rồi thử lại.

journal.cli.sol.link.transport.json = không phân tích cú pháp được { $json } của máy chủ chuyển tiếp hoặc cầu nối. kiểm tra { $url } máy chủ chuyển tiếp rồi thử lại.

journal.cli.sol.link.transport.no.endpoint = không có điểm cuối nhật ký nào khả dụng. chạy lại { $solstone_link_join } hoặc truyền { $relay_url } trừ khi cố ý dùng { $direct }.

journal.cli.sol.link.transport.not.paired = thiếu thông tin xác thực liên kết. chạy { $solstone_link_join } trước { $solstone_link_serve }.

journal.cli.sol.link.transport.offset = không tra cứu được độ lệch cục bộ. kiểm tra đồng hồ hệ thống rồi thử lại.

journal.cli.sol.link.transport.pair.data = dữ liệu ghép nối đã lưu không hợp lệ. chạy lại { $solstone_link_join } cho thiết bị này.

journal.cli.sol.link.transport.refresh.rejected = làm mới token máy chủ chuyển tiếp bị từ chối với { $http } { $status }. chạy lại { $solstone_link_join } cho thiết bị này.

journal.cli.sol.link.transport.rejected = nhật ký đã ghép nối đã từ chối yêu cầu liên kết với { $http } { $status }.

journal.cli.sol.link.transport.tls = không bắt tay được liên kết bảo mật. chạy lại { $solstone_link_join } nếu chứng chỉ nhật ký hoặc việc ghép nối đã đổi.

journal.cli.sol.link.unpaired.instructions = thiết bị này không kết nối được tới nhật ký của bạn bằng bản ghép nối đã lưu. để ghép nối lại, dừng '{ $solstone_link_serve }', gỡ thư mục { $path }, chạy '{ $solstone_link_join_code_new_pa }', rồi khởi động lại '{ $solstone_link_serve }'.{ $line_break }

journal.cli.sol.moved = '{ $command }' đã chuyển sang '{ $journal_command } { $command }'; hãy chạy lệnh đó.{ $line_break }(các lệnh chạy nhật ký trên máy tính này nằm dưới '{ $journal_command }'; xem '{ $journal_help }'.)

journal.cli.sol.moved.navigate = đã chuyển sang `{ $solstone_journal_navigate }`, hãy chạy lệnh đó.{ $line_break }

journal.cli.sol.profile.cadence = nhịp liên lạc:

journal.cli.sol.profile.description = mô tả: { $value }

journal.cli.sol.profile.detached = khía cạnh đã tách: { $detached_label }

journal.cli.sol.profile.entity.id = mã định danh thực thể: { $value }

journal.cli.sol.profile.full.interactions = { $space_2 }số lần tương tác 30 ngày qua: { $value }

journal.cli.sol.profile.full.interval = { $space_2 }khoảng cách trung bình (ngày): { $value }

journal.cli.sol.profile.full.last.seen = { $space_2 }lần gần nhất xuất hiện: { $value }

journal.cli.sol.profile.full.quiet = { $space_2 }số ngày kể từ lần liên lạc gần nhất: { $value }

journal.cli.sol.profile.identity = { $name } · { $kind } · facets={ $facets } · self={ $self_value } · hidden={ $hidden }

journal.cli.sol.profile.interactions = số lần tương tác 30 ngày qua: { $value }

journal.cli.sol.profile.interval = khoảng cách trung bình (ngày): { $value }

journal.cli.sol.profile.last.seen = lần gần nhất xuất hiện: { $value }

journal.cli.sol.profile.name = tên: { $value }

journal.cli.sol.profile.not.found = không tìm thấy hồ sơ: { $name }

journal.cli.sol.profile.quiet = số ngày kể từ lần liên lạc gần nhất: { $value }

journal.cli.sol.profile.type = loại: { $value }

journal.cli.sol.resident.platform = tín hiệu tắt tiến trình không có sẵn trên nền tảng này

journal.cli.sol.resident.signal = không thiết lập được tín hiệu thường trú gốc của { $solstone_name }: { $error }

journal.cli.sol.resident.startup = không ghi hết được xuống đĩa khi khởi động thường trú gốc của { $solstone_name }: { $error }

journal.cli.sol.root.inspect = lệnh gốc { $solstone_name }: không phân giải được thư mục gốc của dự án: không kiểm tra được tệp chạy hiện tại: { $error }

journal.cli.sol.root.package = lệnh gốc { $solstone_name }: không phân giải được thư mục gốc của dự án: không tìm thấy bản mã nguồn hoặc gói { $solstone_name } đã cài từ { $path }

journal.cli.sol.skills.agent.invalid = { $skill_command }: lỗi: không hỗ trợ { $agent_flag } { $agent }

journal.cli.sol.skills.agent.required = { $skill_command }: lỗi: { $agent_flag } cần có giá trị

journal.cli.sol.skills.argument.invalid = { $skill_command }: lỗi: đối số không nhận diện được { $argument }

journal.cli.sol.skills.bundle.linked = skill đi kèm chứa các mục liên kết hoặc đặc biệt

journal.cli.sol.skills.cleanup.failed = làm mới skill của người dùng: đã cài { $path }; không dọn được skill cũ tại { $backup }: { $error }

journal.cli.sol.skills.config.decode = lỗi giải mã cấu hình nhật ký: { $kind }

journal.cli.sol.skills.config.not.directory = { $path } không phải thư mục

journal.cli.sol.skills.copy.special = không cho phép tệp đặc biệt trong cây skill của người dùng

journal.cli.sol.skills.copy.symlink = không cho phép liên kết tượng trưng trong cây skill của người dùng

journal.cli.sol.skills.cwd.failed = { $solstone }: thư mục làm việc hiện tại của skill gốc không có sẵn: { $error }. chạy lệnh này từ thư mục truy cập được.

journal.cli.sol.skills.exe.current = không xác định được tệp chạy hiện tại: { $error }

journal.cli.sol.skills.exe.parent = tệp chạy hiện tại không có thư mục cha

journal.cli.sol.skills.file.utf = { $skill_file } không phải { $encoding } hợp lệ: { $error }

journal.cli.sol.skills.home.absolute = thư mục chính phải là đường dẫn tuyệt đối

journal.cli.sol.skills.home.missing = { $solstone }: thư mục chính của skill gốc không có sẵn. đặt { $home } trỏ tới thư mục chính của bạn.

journal.cli.sol.skills.identity.census = không đọc được bản kiểm đếm: { $detail }

journal.cli.sol.skills.identity.home.must.be.absolute = thư mục chính phải là đường dẫn tuyệt đối

journal.cli.sol.skills.identity.installation.identity.is.unsupported.for.android = không hỗ trợ danh tính bản cài cho Android

journal.cli.sol.skills.identity.io.clone.namespace.directory = nhân bản thư mục không gian tên: { $error }

journal.cli.sol.skills.identity.io.clone.namespace.registry = nhân bản sổ không gian tên: { $error }

journal.cli.sol.skills.identity.io.open.home.directory = mở thư mục chính: { $error }

journal.cli.sol.skills.identity.io.open.namespace.directory = mở thư mục không gian tên: { $error }

journal.cli.sol.skills.identity.io.open.namespace.registry = mở sổ không gian tên: { $error }

journal.cli.sol.skills.identity.io.read.namespace.registry = đọc sổ không gian tên: { $error }

journal.cli.sol.skills.identity.io.stat.storage.directory = đọc thông tin thư mục lưu trữ: { $error }

journal.cli.sol.skills.identity.io.stat.storage.file = đọc thông tin tệp lưu trữ: { $error }

journal.cli.sol.skills.identity.namespace.entry.is.not.lowercase.hex = mục trong sổ không gian tên không phải hex chữ thường

journal.cli.sol.skills.identity.namespace.registry.entries.limit = sổ không gian tên vượt quá 1.024 mục

journal.cli.sol.skills.identity.namespace.registry.size.limit = sổ không gian tên vượt quá 16 MiB

journal.cli.sol.skills.identity.path.escapes.its.absolute.root = đường dẫn thoát ra khỏi thư mục gốc tuyệt đối

journal.cli.sol.skills.identity.path.must.be.absolute.and.nul.free = đường dẫn phải là tuyệt đối và không chứa NUL

journal.cli.sol.skills.identity.root = không tính ra được token thư mục gốc từ { $path }: { $detail }

journal.cli.sol.skills.identity.storage.directory.does.not.have.private.mode = thư mục lưu trữ không có chế độ { $mode }

journal.cli.sol.skills.identity.storage.directory.is.not.owned.by.the.current.user = không dùng được bản cài này từ tài khoản máy tính này.

journal.cli.sol.skills.identity.storage.file.does.not.have.private.mode = tệp lưu trữ không có chế độ { $mode }

journal.cli.sol.skills.identity.storage.file.is.not.owned.by.the.current.user = không dùng được bản cài này từ tài khoản máy tính này.

journal.cli.sol.skills.install.done = đã cài { $agent } { $skill } -> { $path }

journal.cli.sol.skills.journal.absolute = nhật ký đã chọn phải là đường dẫn tuyệt đối

journal.cli.sol.skills.journal.resolved = đường dẫn nhật ký đã phân giải không phải đường dẫn tuyệt đối

journal.cli.sol.skills.operation.error = lỗi: { $operation } { $path }: { $detail }

journal.cli.sol.skills.owner.base = không dùng được { $path } làm thư mục chính của bạn: { $detail }

journal.cli.sol.skills.path.absolute = đường dẫn phải là tuyệt đối

journal.cli.sol.skills.path.ancestor.absent = không tìm thấy thư mục cấp cha nào tồn tại cho { $path }

journal.cli.sol.skills.path.canonical = không chuẩn hóa được thư mục cấp cha { $path }: { $error }

journal.cli.sol.skills.path.inspect = không kiểm tra được thư mục cấp cha { $path }: { $error }

journal.cli.sol.skills.path.overlap = đường dẫn { $path } chồng lên nhật ký được bảo vệ

journal.cli.sol.skills.path.resolved.overlap = đường dẫn cấp cha đã phân giải { $path } chồng lên nhật ký được bảo vệ

journal.cli.sol.skills.payload.failed = { $solstone }: thư mục gốc dữ liệu đi kèm của skill gốc không có sẵn: { $detail }. hãy cài lại { $solstone } và { $core }.

journal.cli.sol.skills.payload.project = lỗi: cần skill dự án tại { $path }

journal.cli.sol.skills.payload.umbrella = lỗi: cần skill tổng đi kèm tại { $skill_file } ({ $path })

journal.cli.sol.skills.project.agent = lỗi: không hỗ trợ { $agent_flag } { $agent } với { $project_flag }; hãy dùng { $all_option } hoặc { $claude_option }

journal.cli.sol.skills.project.agent.v2 = lỗi: không hỗ trợ { $agent_flag } { $agent } với { $project_flag }; hãy dùng { $all_option }, { $claude_option } hoặc { $agents_option }

journal.cli.sol.skills.project.missing = cần skill dự án tại { $path }

journal.cli.sol.skills.publish.rollback = không đặt được skill vào vị trí: { $error }; không khôi phục được: { $restore }; đường dẫn bản sao lưu: { $path }

journal.cli.sol.skills.registry.unknown = sổ đăng ký bản cài không rõ

journal.cli.sol.skills.remove.directory = từ chối gỡ mục không phải thư mục

journal.cli.sol.skills.remove.done = đã gỡ { $agent } { $skill } -> { $path }

journal.cli.sol.skills.remove.retired = đã gỡ { $agent } { $skill } (skill sản phẩm đã ngừng dùng) -> { $path }

journal.cli.sol.skills.remove.stale = đã gỡ { $agent } { $skill } (đã cũ) -> { $path }

journal.cli.sol.skills.remove.symlink = từ chối gỡ mục không phải liên kết tượng trưng

journal.cli.sol.skills.replace.done = đã thay thế { $agent } { $skill } -> { $path }

journal.cli.sol.skills.setup.warning.fix = chuyển { $paths } sang chỗ khác nếu bạn muốn bản của { $brand } ở đó, rồi chạy { $command }

journal.cli.sol.skills.setup.warning.message = đã giữ nguyên những gì có sẵn tại { $paths }

journal.cli.sol.skills.skip.absent = đã bỏ qua { $agent } { $skill } (không có gì để gỡ)

journal.cli.sol.skills.skip.all = không tìm thấy thư mục cấu hình tác nhân lập trình AI nào, bỏ qua việc đăng ký skill

journal.cli.sol.skills.skip.config = đã bỏ qua { $agent } (không có thư mục cấu hình tại { $path })

journal.cli.sol.skills.status.absent = { $agent } { $skill } chưa cài

journal.cli.sol.skills.status.conflict = { $agent } { $skill } xung đột

journal.cli.sol.skills.status.header = tác nhân   skill                trạng thái

journal.cli.sol.skills.status.installed = { $agent } { $skill } đã cài

journal.cli.sol.skills.status.outdated = { $agent } { $skill } đã cũ

journal.cli.sol.skills.subcommand.invalid = { $skill_command }: lỗi: lệnh con không rõ { $command_name }

journal.cli.sol.skills.subcommand.missing = { $skill_command }: lỗi: thiếu lệnh con

journal.cli.sol.skills.symlink.unsupported = không hỗ trợ tạo liên kết tượng trưng

journal.cli.sol.skills.target.ineligible = đích không đủ điều kiện để cài

journal.cli.sol.skills.target.parent = đích không có thư mục cha

journal.cli.sol.skills.target.preserved = đường dẫn đích chồng lên nhật ký được bảo vệ hoặc đang được giữ lại

journal.cli.sol.skills.tree.directory = cây skill cần một thư mục thường

journal.cli.sol.skills.tree.linked = không cho phép mục liên kết trong cây skill của người dùng

journal.cli.sol.skills.tree.reference = tài liệu tham chiếu skill đi kèm cần thư mục có tệp thường { $skill_file }

journal.cli.sol.skills.tree.special = không cho phép mục đặc biệt trong cây skill của người dùng

journal.cli.sol.skills.usage = Cách dùng: { $syntax }

journal.cli.sol.skills.warning.conflict = cảnh báo { $agent } { $skill } -> { $path } (đã giữ liên kết hiện có; chuyển { $path } sang chỗ khác nếu bạn muốn bản của { $brand }, rồi chạy { $command })

journal.cli.sol.skills.warning.existing = cảnh báo { $agent } { $skill } -> { $path } (đã giữ nội dung hiện có tại đích)

journal.cli.sol.skills.warning.retired = cảnh báo { $agent } { $skill } -> { $path } (không khớp với skill { $retired_skill } đã ngừng dùng; đã giữ nội dung hiện có tại { $path })

journal.cli.sol.skills.warning.stale = cảnh báo { $agent } { $skill } -> { $path } (đã giữ nội dung hiện có tại đích cũ)

journal.cli.sol.skills.warning.uninstall.conflict = cảnh báo { $agent } { $skill } -> { $path } (trỏ sang chỗ khác; đã giữ)

journal.cli.sol.skills.warnings = cảnh báo:

journal.cli.sol.speakers.attribute.segment.accumulated.voiceprints = { $line_break }mẫu giọng nói đã tích lũy:

journal.cli.sol.speakers.attribute.segment.by.method = { $line_break }theo phương pháp:

journal.cli.sol.speakers.attribute.segment.embeddings = { $quantity ->
   *[other] { $spacing_2 }{ $entity_id }: { $embeddings } vectơ nhúng
}

journal.cli.sol.speakers.attribute.segment.resolved = đã phân giải:{ $spacing_2 }{ $resolved }

journal.cli.sol.speakers.attribute.segment.sentences = số câu:        { $count }

journal.cli.sol.speakers.attribute.segment.unmatched = chưa khớp:     { $count }

journal.cli.sol.speakers.attribute.segment.wrote = { $line_break }đã lưu: { $path }

journal.cli.sol.speakers.backfill.completed.count = số đã xong:         { $spacing_11 }{ $count }

journal.cli.sol.speakers.backfill.elapsed.s = đã chạy:    { $spacing_19 }{ $elapsed } giây

journal.cli.sol.speakers.backfill.error.count = số lỗi:         { $spacing_15 }{ $count }

journal.cli.sol.speakers.backfill.errors.and.more = { $spacing_2 }… và { $count } mục nữa

journal.cli.sol.speakers.backfill.failure.detail = chi tiết lỗi:      { $spacing_12 }{ $detail }

journal.cli.sol.speakers.backfill.failure.stage = giai đoạn lỗi:    { $spacing_13 }{ $stage }

journal.cli.sol.speakers.backfill.last.seen.entities.seen = thực thể đã gặp: { $spacing_12 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.pending.by.entity = { $line_break }đang chờ theo thực thể:

journal.cli.sol.speakers.backfill.last.seen.rows.pending = dòng đang chờ:  { $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.rows.written = dòng đã ghi:    { $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.speaker.label.files.read = tệp nhãn người nói đã đọc:   { $count }

journal.cli.sol.speakers.backfill.last.seen.voiceprint.rows.scanned = dòng mẫu giọng nói đã quét:{ $spacing_2 }{ $count }

journal.cli.sol.speakers.backfill.note.backfill.operation.has.immutable = lưu ý: thao tác xử lý bù { $id } có các cờ không đổi được.{ $line_break }để tiếp tục với cài đặt tương thích, thử:{ $line_break }{ $spacing_2 }{ $command } { $option_operation_id } { $id } { $option_commit }{ $line_break }

journal.cli.sol.speakers.backfill.operation.id = mã thao tác:     { $spacing_14 }{ $op_id }

journal.cli.sol.speakers.backfill.pending.count = số đang chờ:      { $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.protected.skipped = được bảo vệ (bỏ qua):   { $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.selected.for.backfill = được chọn để xử lý bù:    { $spacing_5 }{ $count }

journal.cli.sol.speakers.backfill.starting.speaker.attribution.backfill = đang bắt đầu xử lý bù gán người nói…

journal.cli.sol.speakers.backfill.status = trạng thái:{ $spacing_20 }{ $status }

journal.cli.sol.speakers.backfill.total.planned.count = tổng số dự kiến:        { $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.total.segments.scanned = tổng đoạn đã quét:         { $spacing_4 }{ $count }

journal.cli.sol.speakers.bootstrap.bootstrapping.voiceprints.from.single.speaker = đang khởi tạo mẫu giọng nói từ các đoạn một người nói…

journal.cli.sol.speakers.bootstrap.stats.embeddings.saved = vectơ nhúng đã lưu: { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.duplicate = vectơ nhúng bỏ qua (trùng): { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.owner = vectơ nhúng bỏ qua (chủ của nhật ký): { $count }

journal.cli.sol.speakers.bootstrap.stats.entities.created = thực thể đã tạo: { $count }

journal.cli.sol.speakers.bootstrap.stats.segments.scanned = đoạn đã quét: { $count }

journal.cli.sol.speakers.bootstrap.stats.single.speaker.segments = đoạn một người nói: { $count }

journal.cli.sol.speakers.bootstrap.stats.top.speakers.by.embedding.count = người nói đứng đầu theo số vectơ nhúng:

journal.cli.sol.speakers.bootstrap.stats.unique.speakers = số người nói khác nhau: { $count }

journal.cli.sol.speakers.build.from.tags.guidance = hướng dẫn: { $guidance }

journal.cli.sol.speakers.build.from.tags.manual.tags = thẻ thủ công: { $tags }

journal.cli.sol.speakers.build.from.tags.next.step = bước tiếp theo: { $step }

journal.cli.sol.speakers.build.from.tags.observed = đã ghi nhận: { $observed }

journal.cli.sol.speakers.build.from.tags.owner.centroid.already.confirmed = tâm cụm chủ của nhật ký đã được xác nhận rồi.

journal.cli.sol.speakers.build.from.tags.owner.centroid.confirmed.from.manual = đã xác nhận tâm cụm chủ của nhật ký từ thẻ thủ công (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.build.from.tags.owner.manual.tags.are.not = thẻ thủ công của chủ của nhật ký chưa sẵn sàng.

journal.cli.sol.speakers.build.from.tags.reason = lý do: { $reason }

journal.cli.sol.speakers.build.from.tags.threshold = ngưỡng: { $threshold }

journal.cli.sol.speakers.confirm.owner.review.error.owner.voice.candidates.must = lỗi: cần xác nhận đề xuất giọng nói của chủ của nhật ký trong trình duyệt.{ $line_break }xem lại và xác nhận tại { $review_entry }

journal.cli.sol.speakers.correct.line.corrected = đã sửa { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }: { $new_speaker }

journal.cli.sol.speakers.day.segments.showing.of.segments.limit = { $quantity ->
   *[other] đang hiện { $shown } trên { $total } đoạn (giới hạn { $limit })
}

journal.cli.sol.speakers.discover.cluster.samples.across.segments = { $quantity ->
   *[other] { $segments_quantity ->
        *[other] { $spacing_2 }cụm { $cluster }: { $samples } mẫu trên { $segments } đoạn
    }
}

journal.cli.sol.speakers.discover.found.unknown.speaker.cluster.s = { $quantity ->
   *[other] tìm thấy { $clusters } cụm người nói chưa rõ:{ $line_break }
}

journal.cli.sol.speakers.discover.no.recurring.unknown.speakers.found = không tìm thấy người nói chưa rõ lặp lại nào.

journal.cli.sol.speakers.discover.sid = { $spacing_4 }- { $day }/{ $stream }/{ $segment } sid={ $sentence_id }: { $text }

journal.cli.sol.speakers.discovery.error.try.again = thử lại

journal.cli.sol.speakers.discovery.warnings.warning = cảnh báo: { $reason_code }: { $message }

journal.cli.sol.speakers.discovery.warnings.warning.count = cảnh báo: { $reason_code }: { $message } count={ $count }

journal.cli.sol.speakers.errors.errors = { $line_break }lỗi ({ $count }):

journal.cli.sol.speakers.follow.backfill.backfill.in.progress.status.completed = đang xử lý bù: status={ $status_kind }, completed={ $completed }/{ $total }, pending={ $pending }

journal.cli.sol.speakers.follow.backfill.backfill.not.completed.status.to = { $line_break }xử lý bù chưa xong (trạng thái: { $status_kind }).{ $line_break }để kiểm tra trạng thái:{ $line_break }{ $spacing_2 }{ $command_1 } { $operation_id }{ $line_break }để tiếp tục:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.follow.repair.start.repair.in.progress.segments.repaired = đang sửa: số đoạn đã sửa tới lúc này: { $count }

journal.cli.sol.speakers.follow.repair.start.repair.running = lượt sửa đang chạy: { $operation_id }

journal.cli.sol.speakers.identify.error.inspect.operations.with.solstone.call = kiểm tra các thao tác bằng: { $command }

journal.cli.sol.speakers.identify.error.inspect.this.operation.with.solstone = kiểm tra thao tác này bằng: { $command } { $operation_id }

journal.cli.sol.speakers.identify.error.retry.with.the.same.request = thử lại với cùng { $option_request_id } { $request_id }.

journal.cli.sol.speakers.identify.name.required.usage = Cách dùng: { $command } { $syntax }{ $line_break }thử '{ $help_command }' để xem trợ giúp.{ $line_break }{ $box_left } lỗi { $box_top }{ $line_break }{ $box_edge } giá trị không hợp lệ: cần tên hoặc { $entity_option }{ $box_padding }{ $box_edge }{ $line_break }{ $box_bottom }{ $line_break }

journal.cli.sol.speakers.parse.stream.layout.option.error.invalid.value.for.stream = lỗi: giá trị không hợp lệ cho { $option_stream_layout }

journal.cli.sol.speakers.presence.candidate.meeting.unvoiced.screen.meeting.days.voice.no = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.meeting.voiced.screen.meeting.days.voice.yes = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.candidate.mention.unvoiced.setting.speakers.voice.no = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.mention.voiced.setting.speakers.voice.yes = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.cluster.statements.segments.conversations = { $quantity ->
   *[other] { $segments_quantity ->
        *[other] { $conversations_quantity ->
            *[other] cụm { $cluster }: { $statements } câu nói, { $segments } đoạn, { $conversations } cuộc trò chuyện
        }
    }
}

journal.cli.sol.speakers.presence.cluster.was.not.found.run = không tìm thấy cụm { $cluster_id }.{ $line_break }chạy '{ $command }' để lấy mã cụm hợp lệ.{ $line_break }

journal.cli.sol.speakers.presence.co.presence = { $line_break }cùng có mặt:

journal.cli.sol.speakers.presence.evidence.complete = bằng chứng: đầy đủ

journal.cli.sol.speakers.presence.evidence.gap.s = { $quantity ->
   *[other] bằng chứng: { $gaps } khoảng trống
}

journal.cli.sol.speakers.presence.mentions = { $line_break }lần nhắc đến:

journal.cli.sol.speakers.presence.no.candidate.entities.found = không tìm thấy thực thể đề xuất nào.

journal.cli.sol.speakers.propagate.applied.applied.statements.in.segments = { $quantity ->
   *[other] { $segment_count_quantity ->
        *[other] đã áp dụng: { $statement_count } câu nói trong { $segment_count } đoạn
    }
}

journal.cli.sol.speakers.propagate.errors = { $line_break }lỗi:

journal.cli.sol.speakers.propagate.nothing.else.would.change = không có gì khác sẽ thay đổi.

journal.cli.sol.speakers.propagate.reverse.with.solstone.call.commit = đảo ngược bằng: { $command } { $operation } { $old_speaker } { $new_speaker } { $option_commit }

journal.cli.sol.speakers.propagate.would.change.would.change.statements.in.segments = { $quantity ->
   *[other] { $segment_count_quantity ->
        *[other] sẽ thay đổi: { $statement_count } câu nói trong { $segment_count } đoạn
    }
}

journal.cli.sol.speakers.rebuild.owner.guidance = hướng dẫn: { $step }

journal.cli.sol.speakers.rebuild.owner.next.step = bước tiếp theo: { $next_step }

journal.cli.sol.speakers.rebuild.owner.override.applied.true = đã áp dụng ghi đè: true

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuild.did.not = lượt dựng lại tâm cụm chủ của nhật ký không ghi gì.

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuilt.principal.cluster = đã dựng lại tâm cụm chủ của nhật ký (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.rebuild.owner.owner.centroid.unchanged.evidence.already = tâm cụm chủ của nhật ký không đổi; bằng chứng đã khớp rồi.

journal.cli.sol.speakers.reject.owner.error.version.is.required = lỗi: cần có { $option_version }.

journal.cli.sol.speakers.repair.check.status.advice.to.check.status.solstone.call = { $line_break }để kiểm tra trạng thái:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.dry.run.complete = hoàn tất:    { $spacing_2 }{ $complete }

journal.cli.sol.speakers.repair.dry.run.entities.with.voiceprints.to.remove = { $line_break }thực thể có mẫu giọng nói cần gỡ: { $entities }

journal.cli.sol.speakers.repair.dry.run.gaps.detected = { $line_break }khoảng trống tìm thấy ({ $gaps }):

journal.cli.sol.speakers.repair.dry.run.mode.dry.run = chế độ:  { $spacing_6 }chạy thử

journal.cli.sol.speakers.repair.dry.run.rows = { $quantity ->
   *[other] { $spacing_2 }- { $id } ({ $rows } dòng)
}

journal.cli.sol.speakers.repair.dry.run.segments.to.repair = { $line_break }đoạn cần sửa: { $segments }

journal.cli.sol.speakers.repair.in.progress.status.advice = { $line_break }lượt sửa có thể vẫn đang chạy trong nhật ký. đừng chạy thêm lượt khác.{ $line_break }để kiểm tra trạng thái:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.refused.run.again = khi sửa xong, hãy chạy lại lượt sửa.

journal.cli.sol.speakers.repair.starting.speaker.contamination.repair = đang bắt đầu sửa lẫn giọng người nói…

journal.cli.sol.speakers.repair.status.clean = sạch:     { $spacing_5 }{ $clean }

journal.cli.sol.speakers.repair.status.last.failure = lỗi gần nhất: { $stage } ({ $code })

journal.cli.sol.speakers.repair.status.left.older.transcript = { $quantity ->
   *[other] để nguyên: { $count } đoạn mà câu trả lời của bạn về người nói thuộc về bản chép lời cũ hơn
}

journal.cli.sol.speakers.repair.status.left.recording.unusable = { $quantity ->
   *[other] để nguyên: { $count } đoạn có một tệp, hoặc một lựa chọn trước đó về việc một tên chỉ ai, không dùng được
}

journal.cli.sol.speakers.repair.status.left.rerun = chạy lại lượt sửa sẽ không đổi các mục này. log của nhật ký nêu tên từng mục và lý do.

journal.cli.sol.speakers.repair.status.left.samples.unusable = { $quantity ->
   *[other] để nguyên: { $count } tệp mẫu giọng nói mà lượt sửa không sửa được
}

journal.cli.sol.speakers.repair.status.segments.repaired = đoạn đã sửa: { $count }

journal.cli.sol.speakers.repair.status.status = trạng thái:{ $spacing_4 }{ $status }

journal.cli.sol.speakers.repair.stopped.advice.to.resume.solstone.call.speakers = { $line_break }để tiếp tục:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.report.only = CHỈ BÁO CÁO: truyền { $option_commit } để lưu.{ $line_break }

journal.cli.sol.speakers.resolve.names.ambiguous = { $line_break }chưa rõ nghĩa ({ $count }):

journal.cli.sol.speakers.resolve.names.auto.merged = { $line_break }tự gộp ({ $count }):

journal.cli.sol.speakers.resolve.names.entities.with.voiceprints = thực thể có mẫu giọng nói: { $count }

journal.cli.sol.speakers.resolve.names.high.similarity.pairs = cặp có độ tương đồng cao: { $count }

journal.cli.sol.speakers.resolve.names.kept.separate = { $line_break }bỏ qua vì bạn đã chọn giữ riêng ({ $count }):

journal.cli.sol.speakers.resolve.names.merging.name.variants.can.t = không thể hoàn tác việc gộp biến thể tên. chạy không kèm { $option_commit } để xem báo cáo, rồi sau khi chủ của nhật ký phê duyệt thì chạy lại kèm { $option_commit } { $option_yes }.

journal.cli.sol.speakers.resolve.names.pairs.compared = cặp đã so sánh: { $count }

journal.cli.sol.speakers.resolve.names.resolving.speaker.name.variants = đang phân giải biến thể tên người nói…

journal.cli.sol.speakers.seed.from.imports.seeding.voiceprints.from.import.segments = đang tạo mẫu giọng nói ban đầu từ các đoạn nhập…

journal.cli.sol.speakers.seed.from.imports.segments.with.speakers = đoạn có người nói: { $count }

journal.cli.sol.speakers.seed.from.imports.speakers.by.embedding.count = người nói theo số vectơ nhúng:

journal.cli.sol.speakers.seed.from.imports.unmatched.speakers = { $line_break }người nói chưa khớp ({ $count }):

journal.cli.sol.speakers.sentences.sentences.for = các câu cho { $day }/{ $stream }/{ $segment }/{ $source }:

journal.cli.sol.speakers.tag.owner.owner.sentence.already.tagged = đã gắn thẻ câu của chủ của nhật ký rồi: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.tagged.owner.sentence = đã gắn thẻ câu của chủ của nhật ký: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.voice.saved.updating = đã lưu giọng nói của bạn. nhật ký đang gắn nhãn lại các cuộc trò chuyện cũ trên mọi tháng ngay bây giờ.

journal.cli.sol.speakers.tag.owner.voice.saved.waiting = đã lưu giọng nói của bạn. các cuộc trò chuyện cũ sẽ cập nhật trong vòng một ngày.

journal.cli.sol.speakers.tag.owner.voice.unsaved = chưa lưu giọng nói của bạn. chạy { $command } để xem lý do.

journal.cli.sol.speakers.wipe.couldn.t.erase.now.it = chưa xóa hẳn được lúc này; mục vẫn nằm trong thùng rác

journal.cli.sol.speakers.wipe.erase.needs.commit = { $option_erase } cần có { $option_commit }

journal.cli.sol.speakers.wipe.erased.erased = đã xóa hẳn

journal.cli.sol.speakers.wipe.files.b = { $quantity ->
   *[other] { $label }: { $files } tệp ({ $bytes } B)
}

journal.cli.sol.speakers.wipe.in.the.trash = trong thùng rác

journal.cli.sol.speakers.wipe.in.the.trash.erases = trong thùng rác; sẽ xóa hẳn vào ngày { $day }

journal.cli.sol.speakers.wipe.total.files.b = { $quantity ->
   *[other] tổng{ $spacing_14 }: { $files } tệp ({ $bytes } B)
}

journal.cli.sol.unsupported = lệnh gốc của { $solstone_name } không được hỗ trợ.

journal.cli.sol.update.argument.automatic.conflict = { $automatic_flag } và { $unattended_flag } chỉ dùng chung được với { $json_flag }

journal.cli.sol.update.argument.automatic.missing = { $automatic_flag } cần có { $automatic_values }

journal.cli.sol.update.argument.automatic.value = { $automatic_flag } nhận { $automatic_values }, không nhận '{ $value }'

journal.cli.sol.update.argument.lane.missing = { $lane_flag } cần có giá trị

journal.cli.sol.update.argument.lane.utf8 = { $lane_flag } phải là { $encoding } hợp lệ

journal.cli.sol.update.argument.lane.value = luồng phát hành không hợp lệ '{ $lane }'; chọn { $lane_values }

journal.cli.sol.update.argument.mode.conflict.v2 = chỉ chọn một trong { $check_flag }, { $hold_flag } hoặc { $unhold_flag }

journal.cli.sol.update.argument.unknown = cờ không rõ: { $flag }

journal.cli.sol.update.argument.utf8 = các đối số phải là { $encoding } hợp lệ

journal.cli.sol.update.argument.version.conflict = không dùng chung được { $version_flag } với { $check_flag }, { $hold_flag } hoặc { $unhold_flag }

journal.cli.sol.update.argument.version.format = định dạng phiên bản không hợp lệ '{ $version }'; phải là { $version_format } hoặc { $revision_format }

journal.cli.sol.update.argument.version.missing = { $version_flag } cần có giá trị

journal.cli.sol.update.argument.version.numeric = định dạng phiên bản không hợp lệ '{ $version }'; các thành phần phải là số

journal.cli.sol.update.argument.version.revision = bản sửa đổi nền tảng không hợp lệ trong '{ $version }'; bản sửa đổi phải gồm chữ số

journal.cli.sol.update.argument.version.utf8 = { $version_flag } phải là { $encoding } hợp lệ

journal.cli.sol.update.argument.yes.conflict = không dùng chung được { $yes_flag } với { $check_flag }, { $hold_flag } hoặc { $unhold_flag }

journal.cli.sol.update.automatic.choice = không lưu được lựa chọn của bạn.

journal.cli.sol.update.automatic.home = không tìm thấy thư mục dữ liệu của bạn.

journal.cli.sol.update.automatic.ineligible = bản cài này không tự cập nhật được. cập nhật tự động chạy trên bản cài từ { $install_url }.

journal.cli.sol.update.automatic.ineligible.generic = bản cài này không tự cập nhật được.

journal.cli.sol.update.automatic.linux = { $automatic_command } chạy trên linux.

journal.cli.sol.update.automatic.mixed = cập nhật tự động không khả dụng khi chỉ một phần của { $brand } được cài bằng gói hệ thống. để cập nhật, chạy { $update_command }.

journal.cli.sol.update.automatic.off = cập nhật tự động đang tắt. để cập nhật, chạy { $update_command }.

journal.cli.sol.update.automatic.on = cập nhật tự động đang bật. nhật ký của bạn không bao giờ tự khởi động lại; phiên bản mới bắt đầu chạy ở lần khởi động tiếp theo.

journal.cli.sol.update.automatic.package.add = đã cài từ gói. để nhận bản cập nhật qua trình cập nhật của hệ thống, thêm kho gói { $brand }: { $package_url }

journal.cli.sol.update.automatic.prefix = tên thư mục bản cài không dùng được trong tệp dịch vụ.

journal.cli.sol.update.automatic.run = { $result ->
    [up-to-date] cập nhật tự động: đã là bản mới nhất
    [installed] cập nhật tự động: đã cài phiên bản mới
    [off] cập nhật tự động: cập nhật tự động đang tắt
    [paused] cập nhật tự động: đã dừng sau hai lần thử không được
    [held] cập nhật tự động: bản cập nhật đang tạm giữ
    [hold-unknown] cập nhật tự động: không đọc được tệp tạm giữ cập nhật
    [offline] cập nhật tự động: không kết nối được tới dịch vụ cập nhật
    [metered] cập nhật tự động: đang chờ kết nối không giới hạn dữ liệu
    [waiting-for-signed-installer] cập nhật tự động: đang chờ bản phát hành tiếp theo
    [busy] cập nhật tự động: một lượt cập nhật khác đang chạy
    [not-eligible] cập nhật tự động: bản cài này không tự cập nhật được
    *[failed] cập nhật tự động: cập nhật không được ({ $code })
}

journal.cli.sol.update.automatic.session = không thiết lập được lượt kiểm tra cập nhật hàng ngày. phiên systemd của người dùng có thể chưa chạy.

journal.cli.sol.update.automatic.status = { $choice ->
    [on] cập nhật tự động: đang bật
    [off] cập nhật tự động: đang tắt
    [unasked] cập nhật tự động: chưa bật
    *[paused] cập nhật tự động: đã dừng sau hai lần thử không được
}

journal.cli.sol.update.automatic.status.checked = { $choice ->
    [on] cập nhật tự động: đang bật · kiểm tra lần cuối { $date }
    [off] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date }
    [unasked] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date }
    *[paused] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date }
}

journal.cli.sol.update.automatic.status.off.result = { $result ->
    [up-to-date] cập nhật tự động: đang tắt · đã là bản mới nhất
    [installed] cập nhật tự động: đang tắt · đã cài phiên bản mới
    [off] cập nhật tự động: đang tắt · cập nhật tự động đang tắt
    [paused] cập nhật tự động: đang tắt · đã dừng sau hai lần thử không được
    [held] cập nhật tự động: đang tắt · bản cập nhật đang tạm giữ
    [hold-unknown] cập nhật tự động: đang tắt · không đọc được tệp tạm giữ cập nhật
    [offline] cập nhật tự động: đang tắt · không kết nối được tới dịch vụ cập nhật
    [metered] cập nhật tự động: đang tắt · đang chờ kết nối không giới hạn dữ liệu
    [waiting-for-signed-installer] cập nhật tự động: đang tắt · đang chờ bản phát hành tiếp theo
    [busy] cập nhật tự động: đang tắt · một lượt cập nhật khác đang chạy
    [not-eligible] cập nhật tự động: đang tắt · bản cài này không tự cập nhật được
    *[failed] cập nhật tự động: đang tắt · cập nhật không được ({ $code })
}

journal.cli.sol.update.automatic.status.off.result.checked = { $result ->
    [up-to-date] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · đã là bản mới nhất
    [installed] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · đã cài phiên bản mới
    [off] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · cập nhật tự động đang tắt
    [paused] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · đã dừng sau hai lần thử không được
    [held] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · bản cập nhật đang tạm giữ
    [hold-unknown] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · không đọc được tệp tạm giữ cập nhật
    [offline] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · không kết nối được tới dịch vụ cập nhật
    [metered] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · đang chờ kết nối không giới hạn dữ liệu
    [waiting-for-signed-installer] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · đang chờ bản phát hành tiếp theo
    [busy] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · một lượt cập nhật khác đang chạy
    [not-eligible] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · bản cài này không tự cập nhật được
    *[failed] cập nhật tự động: đang tắt · kiểm tra lần cuối { $date } · cập nhật không được ({ $code })
}

journal.cli.sol.update.automatic.status.on.result = { $result ->
    [up-to-date] cập nhật tự động: đang bật · đã là bản mới nhất
    [installed] cập nhật tự động: đang bật · đã cài phiên bản mới
    [off] cập nhật tự động: đang bật · cập nhật tự động đang tắt
    [paused] cập nhật tự động: đang bật · đã dừng sau hai lần thử không được
    [held] cập nhật tự động: đang bật · bản cập nhật đang tạm giữ
    [hold-unknown] cập nhật tự động: đang bật · không đọc được tệp tạm giữ cập nhật
    [offline] cập nhật tự động: đang bật · không kết nối được tới dịch vụ cập nhật
    [metered] cập nhật tự động: đang bật · đang chờ kết nối không giới hạn dữ liệu
    [waiting-for-signed-installer] cập nhật tự động: đang bật · đang chờ bản phát hành tiếp theo
    [busy] cập nhật tự động: đang bật · một lượt cập nhật khác đang chạy
    [not-eligible] cập nhật tự động: đang bật · bản cài này không tự cập nhật được
    *[failed] cập nhật tự động: đang bật · cập nhật không được ({ $code })
}

journal.cli.sol.update.automatic.status.on.result.checked = { $result ->
    [up-to-date] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · đã là bản mới nhất
    [installed] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · đã cài phiên bản mới
    [off] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · cập nhật tự động đang tắt
    [paused] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · đã dừng sau hai lần thử không được
    [held] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · bản cập nhật đang tạm giữ
    [hold-unknown] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · không đọc được tệp tạm giữ cập nhật
    [offline] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · không kết nối được tới dịch vụ cập nhật
    [metered] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · đang chờ kết nối không giới hạn dữ liệu
    [waiting-for-signed-installer] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · đang chờ bản phát hành tiếp theo
    [busy] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · một lượt cập nhật khác đang chạy
    [not-eligible] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · bản cài này không tự cập nhật được
    *[failed] cập nhật tự động: đang bật · kiểm tra lần cuối { $date } · cập nhật không được ({ $code })
}

journal.cli.sol.update.automatic.status.paused.result = { $result ->
    [up-to-date] cập nhật tự động: đã dừng sau hai lần thử không được · đã là bản mới nhất
    [installed] cập nhật tự động: đã dừng sau hai lần thử không được · đã cài phiên bản mới
    [off] cập nhật tự động: đã dừng sau hai lần thử không được · cập nhật tự động đang tắt
    [paused] cập nhật tự động: đã dừng sau hai lần thử không được · đã dừng sau hai lần thử không được
    [held] cập nhật tự động: đã dừng sau hai lần thử không được · bản cập nhật đang tạm giữ
    [hold-unknown] cập nhật tự động: đã dừng sau hai lần thử không được · không đọc được tệp tạm giữ cập nhật
    [offline] cập nhật tự động: đã dừng sau hai lần thử không được · không kết nối được tới dịch vụ cập nhật
    [metered] cập nhật tự động: đã dừng sau hai lần thử không được · đang chờ kết nối không giới hạn dữ liệu
    [waiting-for-signed-installer] cập nhật tự động: đã dừng sau hai lần thử không được · đang chờ bản phát hành tiếp theo
    [busy] cập nhật tự động: đã dừng sau hai lần thử không được · một lượt cập nhật khác đang chạy
    [not-eligible] cập nhật tự động: đã dừng sau hai lần thử không được · bản cài này không tự cập nhật được
    *[failed] cập nhật tự động: đã dừng sau hai lần thử không được · cập nhật không được ({ $code })
}

journal.cli.sol.update.automatic.status.paused.result.checked = { $result ->
    [up-to-date] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · đã là bản mới nhất
    [installed] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · đã cài phiên bản mới
    [off] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · cập nhật tự động đang tắt
    [paused] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · đã dừng sau hai lần thử không được
    [held] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · bản cập nhật đang tạm giữ
    [hold-unknown] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · không đọc được tệp tạm giữ cập nhật
    [offline] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · không kết nối được tới dịch vụ cập nhật
    [metered] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · đang chờ kết nối không giới hạn dữ liệu
    [waiting-for-signed-installer] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · đang chờ bản phát hành tiếp theo
    [busy] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · một lượt cập nhật khác đang chạy
    [not-eligible] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · bản cài này không tự cập nhật được
    *[failed] cập nhật tự động: đã dừng sau hai lần thử không được · kiểm tra lần cuối { $date } · cập nhật không được ({ $code })
}

journal.cli.sol.update.automatic.status.unasked.result = { $result ->
    [up-to-date] cập nhật tự động: chưa bật · đã là bản mới nhất
    [installed] cập nhật tự động: chưa bật · đã cài phiên bản mới
    [off] cập nhật tự động: chưa bật · cập nhật tự động đang tắt
    [paused] cập nhật tự động: chưa bật · đã dừng sau hai lần thử không được
    [held] cập nhật tự động: chưa bật · bản cập nhật đang tạm giữ
    [hold-unknown] cập nhật tự động: chưa bật · không đọc được tệp tạm giữ cập nhật
    [offline] cập nhật tự động: chưa bật · không kết nối được tới dịch vụ cập nhật
    [metered] cập nhật tự động: chưa bật · đang chờ kết nối không giới hạn dữ liệu
    [waiting-for-signed-installer] cập nhật tự động: chưa bật · đang chờ bản phát hành tiếp theo
    [busy] cập nhật tự động: chưa bật · một lượt cập nhật khác đang chạy
    [not-eligible] cập nhật tự động: chưa bật · bản cài này không tự cập nhật được
    *[failed] cập nhật tự động: chưa bật · cập nhật không được ({ $code })
}

journal.cli.sol.update.automatic.status.unasked.result.checked = { $result ->
    [up-to-date] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · đã là bản mới nhất
    [installed] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · đã cài phiên bản mới
    [off] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · cập nhật tự động đang tắt
    [paused] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · đã dừng sau hai lần thử không được
    [held] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · bản cập nhật đang tạm giữ
    [hold-unknown] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · không đọc được tệp tạm giữ cập nhật
    [offline] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · không kết nối được tới dịch vụ cập nhật
    [metered] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · đang chờ kết nối không giới hạn dữ liệu
    [waiting-for-signed-installer] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · đang chờ bản phát hành tiếp theo
    [busy] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · một lượt cập nhật khác đang chạy
    [not-eligible] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · bản cài này không tự cập nhật được
    *[failed] cập nhật tự động: chưa bật · kiểm tra lần cuối { $date } · cập nhật không được ({ $code })
}

journal.cli.sol.update.catalogue.download = không lấy được danh mục phát hành.

journal.cli.sol.update.catalogue.key = không đọc được khóa phát hành trong bản dựng này.

journal.cli.sol.update.catalogue.lane = luồng phát hành không rõ: { $lane }

journal.cli.sol.update.catalogue.latest = tệp đánh dấu bản phát hành mới nhất sai định dạng.

journal.cli.sol.update.catalogue.pin = danh mục phát hành nêu một khóa phát hành khác.

journal.cli.sol.update.catalogue.release = danh mục phát hành không khớp với bản phát hành đã yêu cầu.

journal.cli.sol.update.catalogue.schema.bad.catalogue.revision = danh mục phát hành không hợp lệ: bản sửa đổi danh mục sai.

journal.cli.sol.update.catalogue.schema.bad.desktop.version = danh mục phát hành không hợp lệ: phiên bản cho máy tính sai.

journal.cli.sol.update.catalogue.schema.bad.installer = danh mục phát hành không hợp lệ: trình cài đặt sai.

journal.cli.sol.update.catalogue.schema.bad.version = danh mục phát hành không hợp lệ: phiên bản sai.

journal.cli.sol.update.catalogue.schema.installer.in.an.unsupported.schema = danh mục phát hành không hợp lệ: trình cài đặt trong lược đồ không được hỗ trợ.

journal.cli.sol.update.catalogue.schema.key.id = danh mục phát hành không hợp lệ: mã khóa (key id).

journal.cli.sol.update.catalogue.schema.no.journal.version = danh mục phát hành không hợp lệ: thiếu phiên bản nhật ký.

journal.cli.sol.update.catalogue.schema.no.version = danh mục phát hành không hợp lệ: thiếu phiên bản.

journal.cli.sol.update.catalogue.schema.not.json = danh mục phát hành không hợp lệ: không phải json.

journal.cli.sol.update.catalogue.schema.unsupported.protocol = danh mục phát hành không hợp lệ: giao thức không được hỗ trợ.

journal.cli.sol.update.catalogue.schema.unsupported.schema = danh mục phát hành không hợp lệ: lược đồ không được hỗ trợ.

journal.cli.sol.update.catalogue.signature = danh mục phát hành không đạt kiểm tra chữ ký.

journal.cli.sol.update.catalogue.version = phiên bản nền tảng đã yêu cầu không hợp lệ.

journal.cli.sol.update.help.v2 = cách dùng: { $syntax }{ $line_break }{ $line_break }cập nhật nhật ký và các ứng dụng { $brand } đã cài.{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $check_option }{ $gap_6 }kiểm tra có bản cập nhật mới không mà không thay đổi gì{ $line_break }{ $indent_2 }{ $json_option }{ $gap_7 }xuất đầu ra dạng JSON{ $line_break }{ $indent_2 }{ $lane_option }{ $gap_7 }luồng phát hành cần theo dõi ({ $lane_values }){ $line_break }{ $indent_2 }{ $version_option }{ $gap_4 }phiên bản đích cụ thể để cài{ $line_break }{ $indent_2 }{ $hold_option }{ $gap_7 }tạm giữ cập nhật để lần cập nhật sau không cài{ $line_break }{ $indent_2 }{ $unhold_option }{ $gap_5 }nhả tạm giữ cập nhật{ $line_break }{ $indent_2 }{ $yes_option }{ $gap_8 }chấp nhận các câu hỏi khi cập nhật không giám sát{ $line_break }{ $indent_2 }{ $automatic_option }{ $gap_2 }{ $automatic_values }: nhật ký có tự cập nhật mỗi ngày một lần không{ $line_break }{ $indent_2 }{ $help_option }{ $gap_7 }hiển thị trợ giúp này

journal.cli.sol.update.receipt.claimed.twice = cả xác nhận cài theo cây và xác nhận gói đều ghi thành phần { $component }

journal.cli.sol.update.receipt.duplicate.roles = có ghi nhận cả thành phần nhật ký và cli

journal.cli.sol.update.receipt.incomplete = xác nhận cài chưa đầy đủ hoặc không được hỗ trợ. dùng trình cài đặt gốc để khôi phục.

journal.cli.sol.update.receipt.key.duplicate = khóa trùng { $key }

journal.cli.sol.update.receipt.key.outside = khóa nằm ngoài mục

journal.cli.sol.update.receipt.line.invalid = dòng sai định dạng: { $line }

journal.cli.sol.update.receipt.line.pair = không phải dạng key=value

journal.cli.sol.update.receipt.native.file = { $receipt_file } gốc không phải tệp thường

journal.cli.sol.update.receipt.native.malformed = { $receipt_file } gốc sai định dạng: { $detail }

journal.cli.sol.update.receipt.native.route = tuyến xác nhận gốc phải là tree

journal.cli.sol.update.receipt.native.schema = { $schema_field } của xác nhận gốc phải là 1

journal.cli.sol.update.receipt.native.version = phiên bản đã cài không khớp với { $journal_field } trong xác nhận

journal.cli.sol.update.receipt.package.file = { $config_file } gói không phải tệp thường

journal.cli.sol.update.receipt.package.malformed = { $config_file } gói sai định dạng: { $detail }

journal.cli.sol.update.receipt.section.duplicate = mục trùng [{ $section }]

journal.cli.sol.update.receipt.section.key.duplicate = khóa trùng { $key } trong mục [{ $section }]

journal.cli.sol.update.receipt.section.unclosed = header mục chưa đóng

journal.cli.sol.update.receipt.section.unknown = mục không rõ trong { $config_file }: { $section }

journal.cli.sol.update.receipt.unrecorded = nhật ký này được cài từ gói mà không dùng trình cài đặt { $brand }, nên { $update_command } chưa cập nhật được. chạy { $install_command } một lần. lệnh này kiểm tra các tệp đã cài với bản phát hành đã ký, và sau đó { $update_command } sẽ cập nhật được.

journal.cli.sol.update.receipt.user.file = { $config_file } của người dùng không phải tệp thường

journal.cli.sol.update.receipt.user.malformed = { $config_file } của người dùng sai định dạng: { $detail }

journal.cli.sol.update.report.available = có bản cập nhật mới.

journal.cli.sol.update.report.available.package.add = có bản cập nhật mới. đã cài từ gói. để nhận bản cập nhật qua trình cập nhật của hệ thống, thêm kho gói { $brand }: { $package_url }

journal.cli.sol.update.report.available.package.configured = có bản cập nhật mới. đã cài từ gói. bản cập nhật đi qua trình cập nhật của hệ thống.

journal.cli.sol.update.report.catalogue.invalid = siêu dữ liệu của bản phát hành đã chọn không hợp lệ.

journal.cli.sol.update.report.checkout = bản sao này là bản mã nguồn. cài bản phát hành của nhật ký để cập nhật.

journal.cli.sol.update.report.current = nhật ký của bạn đã là bản mới nhất.

journal.cli.sol.update.report.current.package.add = nhật ký của bạn đã là bản mới nhất. đã cài từ gói. để nhận bản cập nhật qua trình cập nhật của hệ thống, thêm kho gói { $brand }: { $package_url }

journal.cli.sol.update.report.current.package.configured = nhật ký của bạn đã là bản mới nhất. đã cài từ gói. bản cập nhật đi qua trình cập nhật của hệ thống.

journal.cli.sol.update.report.held = bản cập nhật đang tạm giữ. chạy { $unhold_command } để nhả tạm giữ.

journal.cli.sol.update.report.hold.changed = không đọc được tệp tạm giữ cập nhật. chưa thay đổi gì.

journal.cli.sol.update.report.hold.off = bản cập nhật không còn tạm giữ.

journal.cli.sol.update.report.hold.on = bản cập nhật đang tạm giữ.

journal.cli.sol.update.report.hold.save = không lưu được tệp tạm giữ cập nhật. kiểm tra quyền thư mục dữ liệu của bạn.

journal.cli.sol.update.report.hold.unreadable = không đọc được tệp tạm giữ cập nhật.

journal.cli.sol.update.report.install.directory = không xác định được thư mục bản cài.

journal.cli.sol.update.report.installer.arguments = đối số trình cài đặt không hợp lệ.

journal.cli.sol.update.report.installer.failed = cài không thành công. dùng trình cài đặt gốc để khôi phục.

journal.cli.sol.update.report.installer.fetch = không lấy được trình cài đặt.

journal.cli.sol.update.report.installer.run = không chạy được trình cài đặt.

journal.cli.sol.update.report.installer.tookover = đã cập nhật nhật ký của bạn. giờ nhật ký cập nhật bằng trình cài đặt { $brand }, ngay từ vị trí hiện tại.

journal.cli.sol.update.report.installer.updated = đã cập nhật nhật ký của bạn.

journal.cli.sol.update.report.linux = { $update_command } có sẵn trên linux.

journal.cli.sol.update.report.mode = chế độ này không phải lượt cập nhật.

journal.cli.sol.update.report.owner.unknown = không xác định được cách bản sao { $brand } này được cài. dùng đúng trình cài đặt đã cài bản này để cập nhật.

journal.cli.sol.update.report.unknown = trạng thái cập nhật không rõ.

journal.cli.sol.update.summary.failure = { $code }: { $message }

journal.cli.sol.update.summary.hold.held = tạm giữ: đang tạm giữ

journal.cli.sol.update.summary.hold.unheld = tạm giữ: không

journal.cli.sol.update.summary.hold.unknown = tạm giữ: không rõ

journal.cli.sol.update.summary.journal = nhật ký: { $value }

journal.cli.sol.update.summary.lane = luồng: { $value }

journal.cli.sol.update.summary.platform = nền tảng: { $value }

journal.cli.sol.update.summary.route = tuyến: { $value }

journal.cli.sol.update.summary.target = có sẵn: { $available } (nhật ký { $journal })

journal.cli.sol.usage = Cách dùng: { $syntax }

journal.cli.top.crashed.attempts = { $name } (lần thử: { $attempts })

journal.cli.top.crashed.crashed = { $name } (đã gặp sự cố và dừng; lần thử: { $attempts })

journal.cli.top.crashed.heading.attention = dịch vụ cần bạn xem:

journal.cli.top.crashed.heading.crashed = đã gặp sự cố và dừng:

journal.cli.top.crashed.retrying = { $name } (đang thử lại; lần thử: { $attempts })

journal.cli.top.error.apply = không áp dụng được chế độ terminal: { $detail }

journal.cli.top.error.journal.config = cấu hình nhật ký: { $detail }

journal.cli.top.error.screen = không vào được màn hình terminal: { $detail }

journal.cli.top.error.stdin.not.tty = stdin không phải terminal

journal.cli.top.error.stdout.not.tty = stdout không phải terminal

journal.cli.top.error.terminal = lỗi terminal: { $detail }

journal.cli.top.error.transport = lỗi truyền tải: { $detail }

journal.cli.top.error.width = không lấy được chiều rộng terminal: { $detail }

journal.cli.top.error.width.unavailable = không có chiều rộng terminal

journal.cli.top.footer.empty = q: thoát

journal.cli.top.footer.multi = ↑/↓: di chuyển  q: thoát

journal.cli.top.header.last.log = log cuối

journal.cli.top.header.mb = MB

journal.cli.top.header.percent = %

journal.cli.top.header.pid = PID

journal.cli.top.header.runtime = thời gian chạy

journal.cli.top.header.service = dịch vụ

journal.cli.top.header.task = tác vụ

journal.cli.top.header.uptime = đã chạy

journal.cli.top.malformed.events = sự kiện sai định dạng: { $count } ({ $reason })

journal.cli.top.observe.describe = mô tả

journal.cli.top.observe.idle = [ĐANG CHỜ]

journal.cli.top.observe.idle.locked = [ĐANG CHỜ] đã khóa

journal.cli.top.observe.live.badge = [TRỰC TIẾP]

journal.cli.top.observe.recent = gần đây: { $segments }

journal.cli.top.observe.screencast = ghi màn hình { $elapsed }

journal.cli.top.observe.tmux.badge = [TMUX]

journal.cli.top.observe.tmux.captures = { $quantity ->
   *[other] { $count } khung hình
}

journal.cli.top.observe.transcribe = chép lời

journal.cli.top.observe.voice = giọng nói { $hits }

journal.cli.top.queued = đang xếp hàng: { $commands }

journal.cli.top.reconnecting = (đang kết nối lại)

journal.cli.top.section.observe = đang tiếp nhận

journal.cli.top.section.think = suy nghĩ

journal.cli.top.section.thinking.health = trạng thái suy nghĩ

journal.cli.top.task.status.failed = thất bại

journal.cli.top.task.status.gone = không còn

journal.cli.top.task.status.ok = ổn

journal.cli.top.think.agents = { $total_quantity ->
   *[other] { $completed }/{ $total } lần chạy
}

journal.cli.top.think.last.failed = { $failed } thất bại

journal.cli.top.think.last.prefix = gần nhất: { $success } ok

journal.cli.top.think.segments = đoạn { $completed }/{ $total }

journal.cli.top.thinking.checking = (đang kiểm tra)

journal.cli.top.thinking.unavailable = (không có trạng thái)

journal.cli.top.title = trình quản lý hoạt động solstone

journal.cli.top.unknown = không rõ

journal.cli.top.waiting.services = (đang chờ dịch vụ)

journal.cli.top.waiting.status = (đang chờ trạng thái)

journal.cli.top.waiting.think = (đang chờ suy nghĩ)

journal.cli.backup.destination.concurrent = sao lưu đã được bật trong lúc kiểm tra nên không lưu nơi lưu trữ này. { $error }

journal.cli.backup.destination.saved.unchecked = đã lưu nơi lưu trữ bản sao lưu của bạn, nhưng nhật ký không kiểm tra được. { $error }

journal.cli.signin.store.locked = chùm chìa khóa trên máy tính đang chạy nhật ký của bạn đang bị khóa. mở khóa rồi thử lại.

journal.cli.signin.store.unavailable = nhật ký của bạn hiện không mở được kho khóa trên máy tính đang chạy nhật ký. thử lại sau một lát.

journal.cli.sol.health.backlog.checking = đang kiểm tra đoạn nào vẫn cần xử lý…

journal.cli.sol.health.backlog.refresh = lần kiểm tra đoạn gần nhất bắt đầu { $age }. đang kiểm tra lại…

journal.cli.sol.health.index.checking = đang kiểm tra tìm kiếm…

journal.cli.sol.health.index.refresh = lần kiểm tra tìm kiếm gần nhất bắt đầu { $age }. đang kiểm tra lại…

journal.cli.sol.speakers.voice.changed = giọng nói này đã thay đổi. chạy lại `solstone call speakers presence { $cluster_id }`.

journal.cli.sol.speakers.voice.code = mã giọng nói

journal.cli.sol.speakers.voice.empty = không có mẫu nào cho giọng nói này.

journal.cli.sol.speakers.voice.required = chạy `solstone call speakers presence { $cluster_id }`. rồi thử lại thao tác đặt tên hoặc bỏ qua giọng nói kèm `--lines-digest CODE`.

journal.cli.sol.settings.region.help = dùng { $flag } với mã quốc gia ISO gồm hai chữ cái, chẳng hạn { $example } hoặc { $kosovo }. dùng { $reset } để theo lại cài đặt của máy chạy nhật ký.

journal.cli.sol.settings.region.unconfirmed = không xác nhận được quốc gia. kiểm tra bằng { $command }. nếu quốc gia không thay đổi, cập nhật nhật ký của bạn rồi thử lại riêng phần thay đổi quốc gia.
